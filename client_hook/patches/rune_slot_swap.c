/* Patch: Rune Slate Slot-to-Slot Swap (rune_slot_swap)
 * Config: [client] rune_slot_swap = 1 (default: enabled)
 *
 * The EquipFrame drop handler exits immediately when the dropped item was
 * dragged from the EquipFrame itself (its "dragged from bag" flag is 0), so an
 * equipped rune cannot move to another Rune Slate slot.
 *
 * Detours that 7-byte check. When the flag is set, normal bag-to-equip logic
 * resumes. Otherwise the hook reads "ItemUID" from the picked widget, resolves
 * the target slot and, for a Rune Slate slot (23..30), sends DragItemREQ
 * (opcode 2036) with container=-1 (EQUIPPED) and the target slot.
 */
#include "patches.h"

typedef unsigned __int64 (__fastcall *GetExtraInt64Fn)(void* widget, void* edx, const char* key);
typedef int   (__fastcall *GetEquipSlotFn)(void* slot_map, void* edx, const char* ext_name);
typedef void* (__cdecl    *GetUserClientFn)(void);
typedef int   (__fastcall *DragItemReqFn)(void* client, void* edx, DWORD uid_lo, DWORD uid_hi,
                                          DWORD cont_lo, DWORD cont_hi, int slot);

static void __stdcall TrySwapEquippedRune(void* pickedWidget, void* page, const char* extName) {
    GetExtraInt64Fn getUid = (GetExtraInt64Fn)DB_FN_WIDGET_GET_INT64;
    GetEquipSlotFn getSlot = (GetEquipSlotFn)DB_FN_EQUIP_SLOT_FOR_NAME;
    unsigned __int64 uid;
    int targetSlot;

    if (pickedWidget == NULL || page == NULL || extName == NULL) {
        return;
    }
    uid = getUid(pickedWidget, NULL, (const char*)DB_STR_ITEM_UID);
    if ((__int64)uid < 0) {
        return;
    }
    targetSlot = getSlot((BYTE*)page + 0xB0, NULL, extName);
    if (targetSlot >= 23 && targetSlot <= 30) {
        GetUserClientFn getClient = (GetUserClientFn)DB_FN_USER_CLIENT;
        void* client = getClient();
        if (client != NULL) {
            DragItemReqFn dragItem = (DragItemReqFn)DB_FN_DRAG_ITEM_REQ;
            dragItem(client, NULL, (DWORD)(uid & 0xFFFFFFFFu), (DWORD)(uid >> 32),
                     0xFFFFFFFFu, 0xFFFFFFFFu, targetSlot);
        }
    }
}

static __declspec(naked) void Naked_RuneSlotSwap(void) {
    __asm {
        cmp dword ptr ds:[DB_RUNE_DRAG_FROM_BAG], 0
        jne normal_bag_drop

        /* Equipped item dropped on EquipFrame: ecx = pickedWidget, ebp = page, [esp+8] = extName */
        push dword ptr [esp + 8]
        push ebp
        push ecx
        call TrySwapEquippedRune

        mov eax, DB_RUNE_DROP_EXIT
        jmp eax

    normal_bag_drop:
        mov eax, DB_RUNE_DROP_CONTINUE
        jmp eax
    }
}

void Patch_RuneSlotSwap_Install(void) {
    static const BYTE expected[] = {
        0x83, 0x3D, DB_LE32(DB_RUNE_DRAG_FROM_BAG), 0x00, /* cmp dword ptr [from_bag], 0 */
    };
    BYTE patched[sizeof(expected)];
    DWORD rel;

    if (!ConfigClientPatch("rune_slot_swap", 1)) {
        RawLog("[PATCH] rune_slot_swap disabled");
        return;
    }

    rel = (DWORD)((BYTE*)&Naked_RuneSlotSwap - (BYTE*)DB_RUNE_DROP_SITE_END);
    patched[0] = 0xE9; /* jmp rel32 */
    memcpy(patched + 1, &rel, 4);
    patched[5] = 0x90;
    patched[6] = 0x90;

    ApplyBytePatch("rune_slot_swap", DB_RUNE_DROP_SITE, expected, patched, sizeof(expected));
}
