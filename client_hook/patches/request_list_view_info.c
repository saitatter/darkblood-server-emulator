/* Patch: Fix RequestList View Info Button (request_list_view_info)
 * Config: [client] request_list_view_info = 1 (default: enabled)
 *
 * In JAppPageRequestList::OnBtn_OtherInfo (0x0062C1D0), the client passes
 * list_type (0=party, 1=duel, 2=trade, 3=arena room, 4=arena team) directly
 * to GetRefWidget (0x00AD7C90) without adding 1, whereas the row add/remove
 * paths (0x0062BDA0 and 0x0063A440) use list_type + 1 because widget 0 is a
 * dummy offset element in page_requestlist.xml. As a result, clicking View
 * Info on Duel or Trade requests looked up the wrong list and never sent
 * opcode 6011 (RequestCharInfoReq).
 *
 * Detours 0x0062C1F5 (9 bytes: mov edx, [esp+0x54]; push 0x00CC9778) to add
 * `inc edx` before pushing the "_group_user" string.
 */
#include "patches.h"

static __declspec(naked) void Naked_FixRequestListIndex(void) {
    __asm {
        mov edx, dword ptr [esp + 0x54]
        inc edx
        push 0x00CC9778
        mov eax, 0x0062C1FE
        jmp eax
    }
}

void Patch_RequestListViewInfo_Install(void) {
    static const BYTE expected[] = {
        0x8B, 0x54, 0x24, 0x54,             /* mov edx, [esp+0x54] */
        0x68, 0x78, 0x97, 0xCC, 0x00,       /* push 0x00CC9778     */
    };
    BYTE patched[sizeof(expected)];
    DWORD rel;

    if (!ConfigClientPatch("request_list_view_info", 1)) {
        RawLog("[PATCH] request_list_view_info disabled");
        return;
    }

    rel = (DWORD)((BYTE*)&Naked_FixRequestListIndex - (BYTE*)0x0062C1FA);
    patched[0] = 0xE9; /* jmp rel32 */
    memcpy(patched + 1, &rel, 4);
    patched[5] = 0x90;
    patched[6] = 0x90;
    patched[7] = 0x90;
    patched[8] = 0x90;

    ApplyBytePatch("request_list_view_info", 0x0062C1F5, expected, patched, sizeof(expected));
}
