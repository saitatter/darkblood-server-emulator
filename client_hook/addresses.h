/* Client locations used by the hook.
 *
 * The values are build-specific addresses inside the proprietary client and
 * are kept out of the public repository. Provide them in the gitignored
 * client_hook/addresses.local.h (see docs/CLIENT_HOOK.md). Release builds
 * write that file from the DARKBLOOD_HOOK_ADDRESSES repository secret.
 */
#ifndef DARKBLOOD_ADDRESSES_H
#define DARKBLOOD_ADDRESSES_H

#if defined(__has_include)
#  if __has_include("addresses.local.h")
#    include "addresses.local.h"
#  else
#    error "client_hook/addresses.local.h is missing; see docs/CLIENT_HOOK.md"
#  endif
#else
#  include "addresses.local.h"
#endif

/* Little-endian bytes of a 32-bit value, for expected instruction bytes. */
#define DB_LE32(value) \
    (BYTE)((value) & 0xFF), (BYTE)(((value) >> 8) & 0xFF), \
    (BYTE)(((value) >> 16) & 0xFF), (BYTE)(((value) >> 24) & 0xFF)

#endif
