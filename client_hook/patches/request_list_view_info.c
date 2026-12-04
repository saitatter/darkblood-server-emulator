/* Patch: Fix RequestList View Info Button (request_list_view_info)
 * Config: [client] request_list_view_info = 1 (default: enabled)
 *
 * The request list's View Info button passes list_type (0=party, 1=duel,
 * 2=trade, 3=arena room, 4=arena team) directly to the widget lookup without
 * adding 1, whereas the row add/remove paths use list_type + 1 because widget
 * 0 is a dummy offset element in page_requestlist.xml. As a result, clicking
 * View Info on Duel or Trade requests looked up the wrong list and never sent
 * opcode 6011 (RequestCharInfoReq).
 *
 * Detours the 9-byte `mov edx, [esp+0x54]; push "_group_user"` sequence to
 * add `inc edx` before pushing the string.
 */
#include "patches.h"

static __declspec(naked) void Naked_FixRequestListIndex(void) {
    __asm {
        mov edx, dword ptr [esp + 0x54]
        inc edx
        push DB_STR_GROUP_USER
        mov eax, DB_REQUEST_LIST_RESUME
        jmp eax
    }
}

void Patch_RequestListViewInfo_Install(void) {
    static const BYTE expected[] = {
        0x8B, 0x54, 0x24, 0x54,             /* mov edx, [esp+0x54] */
        0x68, DB_LE32(DB_STR_GROUP_USER),  /* push "_group_user"  */
    };
    BYTE patched[sizeof(expected)];
    DWORD rel;

    if (!ConfigClientPatch("request_list_view_info", 1)) {
        RawLog("[PATCH] request_list_view_info disabled");
        return;
    }

    rel = (DWORD)((BYTE*)&Naked_FixRequestListIndex - (BYTE*)DB_REQUEST_LIST_SITE_END);
    patched[0] = 0xE9; /* jmp rel32 */
    memcpy(patched + 1, &rel, 4);
    patched[5] = 0x90;
    patched[6] = 0x90;
    patched[7] = 0x90;
    patched[8] = 0x90;

    ApplyBytePatch("request_list_view_info", DB_REQUEST_LIST_SITE, expected, patched, sizeof(expected));
}
