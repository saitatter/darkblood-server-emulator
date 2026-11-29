/* Patch: Rune Slate Slot-to-Slot Swap (rune_slot_swap)
 * Config: [client] rune_slot_swap = 1 (default: enabled)
 *
 * In Lua_OnBtnDrop_EquipFrame (0x0055C5D0), the client checks:
 *   0x0055C5E8: mov ecx, [0x00F4C060]        ; picked widget
 *   0x0055C5F6: cmp dword ptr [0x00F4C064], 0 ; 1 = dragged from bag, 0 = from EquipFrame
 *   0x0055C5FD: je 0x0055C754                ; exits immediately when dragged from EquipFrame!
 *
 * Detours 0x0055C5F6 (7 bytes): when [0x00F4C064] != 0, resumes normal bag-to-equip
 * logic at 0x0055C603. When [0x00F4C064] == 0 (equipped item dragged onto an equip
 * slot), reads "ItemUID" (0x00C9320C) from the picked widget via 0x00AD6710, resolves
 * the target slot via 0x0070A840, and if it is a Rune Slate slot (23..30), sends
 * DragItemREQ (opcode 2036, 0x00795700) with container=-1 (EQUIPPED) and targetSlot.
 */
#include "patches.h"

typedef unsigned __int64 (__fastcall *GetExtraInt64Fn)(void* widget, void* edx, const char* key);
typedef int   (__fastcall *GetEquipSlotFn)(void* slot_map, void* edx, const char* ext_name);
typedef void* (__cdecl    *GetUserClientFn)(void);
typedef int   (__fastcall *DragItemReqFn)(void* client, void* edx, DWORD uid_lo, DWORD uid_hi,
                                          DWORD cont_lo, DWORD cont_hi, int slot);

static void __stdcall TrySwapEquippedRune(void* pickedWidget, void* page, const char* extName) {
    GetExtraInt64Fn getUid = (GetExtraInt64Fn)0x00AD6710;
    GetEquipSlotFn getSlot = (GetEquipSlotFn)0x0070A840;
    unsigned __int64 uid;
    int targetSlot;

    if (pickedWidget == NULL || page == NULL || extName == NULL) {
        return;
    }
    uid = getUid(pickedWidget, NULL, (const char*)0x00C9320C);
    if ((__int64)uid < 0) {
        return;
    }
    targetSlot = getSlot((BYTE*)page + 0xB0, NULL, extName);
    if (targetSlot >= 23 && targetSlot <= 30) {
        GetUserClientFn getClient = (GetUserClientFn)0x004065F0;
        void* client = getClient();
        if (client != NULL) {
            DragItemReqFn dragItem = (DragItemReqFn)0x00795700;
            dragItem(client, NULL, (DWORD)(uid & 0xFFFFFFFFu), (DWORD)(uid >> 32),
                     0xFFFFFFFFu, 0xFFFFFFFFu, targetSlot);
        }
    }
}

static __declspec(naked) void Naked_RuneSlotSwap(void) {
    __asm {
        cmp dword ptr ds:[0x00F4C064], 0
        jne normal_bag_drop

        /* Equipped item dropped on EquipFrame: ecx = pickedWidget, ebp = page, [esp+8] = extName */
        push dword ptr [esp + 8]
        push ebp
        push ecx
        call TrySwapEquippedRune

        mov eax, 0x0055C754
        jmp eax

    normal_bag_drop:
        mov eax, 0x0055C603
        jmp eax
    }
}

void Patch_RuneSlotSwap_Install(void) {
    static const BYTE expected[] = {
        0x83, 0x3D, 0x64, 0xC0, 0xF4, 0x00, 0x00, /* cmp dword ptr [0x00F4C064], 0 */
    };
    BYTE patched[sizeof(expected)];
    DWORD rel;

    if (!ConfigClientPatch("rune_slot_swap", 1)) {
        RawLog("[PATCH] rune_slot_swap disabled");
        return;
    }

    rel = (DWORD)((BYTE*)&Naked_RuneSlotSwap - (BYTE*)0x0055C5FB);
    patched[0] = 0xE9; /* jmp rel32 */
    memcpy(patched + 1, &rel, 4);
    patched[5] = 0x90;
    patched[6] = 0x90;

    ApplyBytePatch("rune_slot_swap", 0x0055C5F6, expected, patched, sizeof(expected));
}
