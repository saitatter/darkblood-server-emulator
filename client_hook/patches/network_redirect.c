/* Patch: Network Redirect & Complete Offline Isolation
 *
 * 1. Redirects outgoing IPv4 connect(), WSAConnect(), and ConnectEx() calls to
 *    the configured server host and ports from darkblood_options.ini:
 *      [network]
 *      host = 127.0.0.1
 *      port = 9400        (rewrites game connections targeting port 9400)
 *      relay_port = 9401  (rewrites relay connections targeting port 9401)
 * 2. Blocks non-loopback IPv6 connections (AF_INET6).
 * 3. Blocks outbound UDP (sendto / WSASendTo) to destinations other than
 *    loopback or the configured server host.
 * 4. Sinkholes known ChangYou / JCRSoft telemetry & patcher hostnames
 *    (mon.changyou.com, account.changyou.com, darbloodzonelist.changyou.com,
 *    jcrsoft.co.kr) in gethostbyname() and getaddrinfo().
 *
 * Copies input sockaddr buffers before mutating so caller buffers remain intact,
 * and falls back to 127.0.0.1 if the configured host cannot be resolved.
 */
#include "patches.h"
#include <ws2tcpip.h>
#include <mswsock.h>

#define DEFAULT_GAME_PORT  9400
#define DEFAULT_RELAY_PORT 9401

typedef int (WSAAPI *connect_t)(SOCKET, const struct sockaddr*, int);
typedef int (WSAAPI *WSAConnect_t)(SOCKET, const struct sockaddr*, int, LPWSABUF, LPWSABUF, LPQOS, LPQOS);
typedef int (WSAAPI *sendto_t)(SOCKET, const char*, int, int, const struct sockaddr*, int);
typedef int (WSAAPI *WSASendTo_t)(SOCKET, LPWSABUF, DWORD, LPDWORD, DWORD, const struct sockaddr*, int, LPWSAOVERLAPPED, LPWSAOVERLAPPED_COMPLETION_ROUTINE);
typedef int (WSAAPI *WSAIoctl_t)(SOCKET, DWORD, LPVOID, DWORD, LPVOID, DWORD, LPDWORD, LPWSAOVERLAPPED, LPWSAOVERLAPPED_COMPLETION_ROUTINE);
typedef struct hostent* (WSAAPI *gethostbyname_t)(const char*);
typedef int (WSAAPI *getaddrinfo_t)(PCSTR, PCSTR, const ADDRINFOA*, PADDRINFOA*);

static connect_t       orig_connect       = NULL;
static WSAConnect_t    orig_WSAConnect    = NULL;
static sendto_t        orig_sendto        = NULL;
static WSASendTo_t     orig_WSASendTo     = NULL;
static WSAIoctl_t      orig_WSAIoctl      = NULL;
static gethostbyname_t orig_gethostbyname = NULL;
static getaddrinfo_t   orig_getaddrinfo   = NULL;
static LPFN_CONNECTEX  orig_ConnectEx     = NULL;

static char  g_targetHost[128] = "127.0.0.1";
static ULONG g_targetAddr      = 0;
static int   g_gamePort        = DEFAULT_GAME_PORT;
static int   g_relayPort       = DEFAULT_RELAY_PORT;

static int ContainsAsciiCI(const char* haystack, const char* needle) {
    const char* h;
    if (!haystack || !needle || !needle[0]) return 0;
    for (h = haystack; *h; h++) {
        const char* a = h;
        const char* b = needle;
        while (*a && *b) {
            char ca = (*a >= 'A' && *a <= 'Z') ? (char)(*a + 32) : *a;
            char cb = (*b >= 'A' && *b <= 'Z') ? (char)(*b + 32) : *b;
            if (ca != cb) break;
            a++;
            b++;
        }
        if (!*b) return 1;
    }
    return 0;
}

static int IsBlockedTelemetryHost(const char* name) {
    if (!name || !name[0]) return 0;
    if (g_targetHost[0] && lstrcmpiA(name, g_targetHost) == 0) return 0;
    return ContainsAsciiCI(name, "changyou.com")
        || ContainsAsciiCI(name, "jcrsoft.co.kr");
}

static int IsAllowedUdpDest(const struct sockaddr* to, int tolen) {
    if (!to) return 1;
    if (to->sa_family == AF_INET) {
        ULONG addr;
        if (tolen < (int)sizeof(struct sockaddr_in)) return 0;
        addr = ((const struct sockaddr_in*)to)->sin_addr.s_addr;
        /* Allow 127.x.x.x loopback or the configured target server IPv4. */
        if ((addr & 0xFF) == 127) return 1;
        if (g_targetAddr != 0 && addr == g_targetAddr) return 1;
        return 0;
    }
    if (to->sa_family == AF_INET6) {
        if (tolen < (int)sizeof(struct sockaddr_in6)) return 0;
        return IN6_IS_ADDR_LOOPBACK(&((const struct sockaddr_in6*)to)->sin6_addr) ? 1 : 0;
    }
    return 0;
}

static ULONG ResolveTargetHost(const char* host) {
    ULONG addr;
    struct hostent* he;
    if (!host || !host[0]) return inet_addr("127.0.0.1");
    addr = inet_addr(host);
    if (addr != INADDR_NONE) return addr;
    he = orig_gethostbyname ? orig_gethostbyname(host) : gethostbyname(host);
    if (he && he->h_addrtype == AF_INET && he->h_addr_list && he->h_addr_list[0]) {
        memcpy(&addr, he->h_addr_list[0], sizeof(addr));
        return addr;
    }
    RawLogFmt("[NET] Failed to resolve host '%s'; falling back to 127.0.0.1", host);
    return inet_addr("127.0.0.1");
}

static void FormatIpv4(ULONG addr, char* out, size_t outSize) {
    const unsigned char* b = (const unsigned char*)&addr;
    if (!out || outSize < 16) return;
    wsprintfA(out, "%u.%u.%u.%u", (unsigned)b[0], (unsigned)b[1], (unsigned)b[2], (unsigned)b[3]);
}

static int RedirectSockAddr(const char* apiName, const struct sockaddr* name, int namelen,
                            struct sockaddr_in* out) {
    char origIp[32], dstIp[32];
    int origPort, dstPort;

    if (namelen < (int)sizeof(struct sockaddr_in)) {
        WSASetLastError(WSAEINVAL);
        return -1;
    }
    *out = *(const struct sockaddr_in*)name;
    FormatIpv4(out->sin_addr.s_addr, origIp, sizeof(origIp));
    origPort = ntohs(out->sin_port);

    if (g_targetAddr == 0) {
        g_targetAddr = ResolveTargetHost(g_targetHost);
    }
    dstPort = origPort;
    if (origPort == DEFAULT_GAME_PORT && g_gamePort > 0 && g_gamePort <= 65535) {
        dstPort = g_gamePort;
    } else if (origPort == DEFAULT_RELAY_PORT && g_relayPort > 0 && g_relayPort <= 65535) {
        dstPort = g_relayPort;
    }

    out->sin_addr.s_addr = g_targetAddr;
    out->sin_port = htons((u_short)dstPort);

    FormatIpv4(g_targetAddr, dstIp, sizeof(dstIp));
    RawLogFmt("[NET] %s() -> %s:%d ==> %s:%d", apiName, origIp, origPort, dstIp, dstPort);
    return 1;
}

static int BlockNonLoopbackIpv6(const char* apiName, const struct sockaddr* name, int namelen) {
    if (namelen >= (int)sizeof(struct sockaddr_in6)) {
        const struct sockaddr_in6* in6 = (const struct sockaddr_in6*)name;
        if (IN6_IS_ADDR_LOOPBACK(&in6->sin6_addr)) return 0;
    }
    RawLogFmt("[NET] Blocked non-loopback IPv6 %s()", apiName);
    WSASetLastError(WSAECONNREFUSED);
    return 1;
}

static int WSAAPI Hook_connect(SOCKET s, const struct sockaddr* name, int namelen) {
    if (name && name->sa_family == AF_INET) {
        struct sockaddr_in redirected;
        if (RedirectSockAddr("connect", name, namelen, &redirected) < 0) return SOCKET_ERROR;
        return orig_connect ? orig_connect(s, (const struct sockaddr*)&redirected, sizeof(redirected))
                            : SOCKET_ERROR;
    }
    if (name && name->sa_family == AF_INET6) {
        if (BlockNonLoopbackIpv6("connect", name, namelen)) return SOCKET_ERROR;
    }
    return orig_connect ? orig_connect(s, name, namelen) : SOCKET_ERROR;
}

static int WSAAPI Hook_WSAConnect(SOCKET s, const struct sockaddr* name, int namelen,
                                  LPWSABUF lpCallerData, LPWSABUF lpCalleeData,
                                  LPQOS lpSQOS, LPQOS lpGQOS) {
    if (name && name->sa_family == AF_INET) {
        struct sockaddr_in redirected;
        if (RedirectSockAddr("WSAConnect", name, namelen, &redirected) < 0) return SOCKET_ERROR;
        return orig_WSAConnect ? orig_WSAConnect(s, (const struct sockaddr*)&redirected, sizeof(redirected),
                                                 lpCallerData, lpCalleeData, lpSQOS, lpGQOS)
                               : SOCKET_ERROR;
    }
    if (name && name->sa_family == AF_INET6) {
        if (BlockNonLoopbackIpv6("WSAConnect", name, namelen)) return SOCKET_ERROR;
    }
    return orig_WSAConnect ? orig_WSAConnect(s, name, namelen, lpCallerData, lpCalleeData, lpSQOS, lpGQOS)
                           : SOCKET_ERROR;
}

static BOOL PASCAL Hook_ConnectEx(SOCKET s, const struct sockaddr* name, int namelen,
                                  PVOID lpSendBuffer, DWORD dwSendDataLength,
                                  LPDWORD lpdwBytesSent, LPOVERLAPPED lpOverlapped) {
    if (!orig_ConnectEx) {
        WSASetLastError(WSAENETDOWN);
        return FALSE;
    }
    if (name && name->sa_family == AF_INET) {
        struct sockaddr_in redirected;
        if (RedirectSockAddr("ConnectEx", name, namelen, &redirected) < 0) return FALSE;
        return orig_ConnectEx(s, (const struct sockaddr*)&redirected, sizeof(redirected),
                              lpSendBuffer, dwSendDataLength, lpdwBytesSent, lpOverlapped);
    }
    if (name && name->sa_family == AF_INET6) {
        if (BlockNonLoopbackIpv6("ConnectEx", name, namelen)) return FALSE;
    }
    return orig_ConnectEx(s, name, namelen, lpSendBuffer, dwSendDataLength, lpdwBytesSent, lpOverlapped);
}

static int WSAAPI Hook_WSAIoctl(SOCKET s, DWORD dwIoControlCode, LPVOID lpvInBuffer, DWORD cbInBuffer,
                                LPVOID lpvOutBuffer, DWORD cbOutBuffer, LPDWORD lpcbBytesReturned,
                                LPWSAOVERLAPPED lpOverlapped, LPWSAOVERLAPPED_COMPLETION_ROUTINE lpCompletionRoutine) {
    int rc = orig_WSAIoctl
        ? orig_WSAIoctl(s, dwIoControlCode, lpvInBuffer, cbInBuffer,
                        lpvOutBuffer, cbOutBuffer, lpcbBytesReturned, lpOverlapped, lpCompletionRoutine)
        : SOCKET_ERROR;
    if (rc == 0 && dwIoControlCode == SIO_GET_EXTENSION_FUNCTION_POINTER
        && lpvInBuffer && cbInBuffer >= sizeof(GUID)
        && lpvOutBuffer && cbOutBuffer >= sizeof(LPFN_CONNECTEX)) {
        static const GUID kConnectExGuid = WSAID_CONNECTEX;
        if (memcmp(lpvInBuffer, &kConnectExGuid, sizeof(GUID)) == 0) {
            LPFN_CONNECTEX realFn = *(LPFN_CONNECTEX*)lpvOutBuffer;
            if (realFn && realFn != Hook_ConnectEx) {
                orig_ConnectEx = realFn;
                *(LPFN_CONNECTEX*)lpvOutBuffer = Hook_ConnectEx;
                RawLog("[NET] Intercepted WSAID_CONNECTEX via WSAIoctl");
            }
        }
    }
    return rc;
}

static int WSAAPI Hook_sendto(SOCKET s, const char* buf, int len, int flags,
                              const struct sockaddr* to, int tolen) {
    if (!IsAllowedUdpDest(to, tolen)) {
        RawLog("[NET] Blocked non-local UDP sendto()");
        WSASetLastError(WSAEACCES);
        return SOCKET_ERROR;
    }
    return orig_sendto ? orig_sendto(s, buf, len, flags, to, tolen) : SOCKET_ERROR;
}

static int WSAAPI Hook_WSASendTo(SOCKET s, LPWSABUF lpBuffers, DWORD dwBufferCount,
                                 LPDWORD lpNumberOfBytesSent, DWORD dwFlags,
                                 const struct sockaddr* lpTo, int iTolen,
                                 LPWSAOVERLAPPED lpOverlapped,
                                 LPWSAOVERLAPPED_COMPLETION_ROUTINE lpCompletionRoutine) {
    if (!IsAllowedUdpDest(lpTo, iTolen)) {
        RawLog("[NET] Blocked non-local UDP WSASendTo()");
        WSASetLastError(WSAEACCES);
        return SOCKET_ERROR;
    }
    return orig_WSASendTo
        ? orig_WSASendTo(s, lpBuffers, dwBufferCount, lpNumberOfBytesSent, dwFlags,
                         lpTo, iTolen, lpOverlapped, lpCompletionRoutine)
        : SOCKET_ERROR;
}

static struct hostent* WSAAPI Hook_gethostbyname(const char* name) {
    if (IsBlockedTelemetryHost(name)) {
        RawLogFmt("[NET] Sinkholed telemetry DNS gethostbyname('%s')", name);
        WSASetLastError(WSAHOST_NOT_FOUND);
        return NULL;
    }
    return orig_gethostbyname ? orig_gethostbyname(name) : NULL;
}

static int WSAAPI Hook_getaddrinfo(PCSTR pNodeName, PCSTR pServiceName,
                                   const ADDRINFOA* pHints, PADDRINFOA* ppResult) {
    if (IsBlockedTelemetryHost(pNodeName)) {
        RawLogFmt("[NET] Sinkholed telemetry DNS getaddrinfo('%s')", pNodeName);
        if (ppResult) *ppResult = NULL;
        return WSAHOST_NOT_FOUND;
    }
    return orig_getaddrinfo ? orig_getaddrinfo(pNodeName, pServiceName, pHints, ppResult)
                            : WSAHOST_NOT_FOUND;
}

void Patch_NetworkRedirect_Install(void) {
    HMODULE hWs2;
    if (orig_connect) return;

    ConfigStr("network", "host", "127.0.0.1", g_targetHost, sizeof(g_targetHost));
    g_gamePort  = ConfigInt("network", "port", DEFAULT_GAME_PORT);
    g_relayPort = ConfigInt("network", "relay_port", DEFAULT_RELAY_PORT);
    if (g_gamePort < 1 || g_gamePort > 65535)   g_gamePort = DEFAULT_GAME_PORT;
    if (g_relayPort < 1 || g_relayPort > 65535) g_relayPort = DEFAULT_RELAY_PORT;

    /* Defer DNS resolution until Winsock is initialized by the game, unless it is an IPv4 literal. */
    {
        ULONG literal = inet_addr(g_targetHost);
        g_targetAddr = (literal != INADDR_NONE) ? literal : 0;
    }

    RawLogFmt("[NET] Installing network isolation -> %s (game=%d, relay=%d)",
              g_targetHost, g_gamePort, g_relayPort);
    hWs2 = LoadLibraryA("ws2_32.dll");
    if (hWs2) {
        orig_connect = (connect_t)InstallInlineHook(
            (void*)GetProcAddress(hWs2, "connect"), (void*)Hook_connect);
        orig_WSAConnect = (WSAConnect_t)InstallInlineHook(
            (void*)GetProcAddress(hWs2, "WSAConnect"), (void*)Hook_WSAConnect);
        orig_WSAIoctl = (WSAIoctl_t)InstallInlineHook(
            (void*)GetProcAddress(hWs2, "WSAIoctl"), (void*)Hook_WSAIoctl);
        orig_sendto = (sendto_t)InstallInlineHook(
            (void*)GetProcAddress(hWs2, "sendto"), (void*)Hook_sendto);
        orig_WSASendTo = (WSASendTo_t)InstallInlineHook(
            (void*)GetProcAddress(hWs2, "WSASendTo"), (void*)Hook_WSASendTo);
        orig_gethostbyname = (gethostbyname_t)InstallInlineHook(
            (void*)GetProcAddress(hWs2, "gethostbyname"), (void*)Hook_gethostbyname);
        orig_getaddrinfo = (getaddrinfo_t)InstallInlineHook(
            (void*)GetProcAddress(hWs2, "getaddrinfo"), (void*)Hook_getaddrinfo);
    }
    RawLogFmt("[NET] Isolation hooks: connect=%s WSAConnect=%s WSAIoctl=%s sendto=%s WSASendTo=%s gethostbyname=%s getaddrinfo=%s",
              orig_connect ? "ok" : "fail",
              orig_WSAConnect ? "ok" : "skip",
              orig_WSAIoctl ? "ok" : "skip",
              orig_sendto ? "ok" : "skip",
              orig_WSASendTo ? "ok" : "skip",
              orig_gethostbyname ? "ok" : "skip",
              orig_getaddrinfo ? "ok" : "skip");
}
