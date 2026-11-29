/* Patch: Rune Slate Slot-to-Slot Swap (rune_slot_swap)
 * Config: [client] rune_slot_swap = 1 (default: enabled)
 *
 * Lua_OnBtnDrop_EquipFrame (0x0055C5D0) looks up the dragged item UID using
 * 0x00828BB0, which searches inventory bags only. Dragging an already-equipped
 * rune from one Rune Slate slot (23..30) onto another therefore returned NULL
 * and sent no packet to the server.
 *
 * Replaces the 5-byte call to 0x00828BB0 at 0x0055C642: if the item is found
 * in a bag, normal equip logic runs untouched. If not found in a bag and the
 * drop target widget resolves via 0x0070A840 to a Rune Slate slot (23..30),
 * forwards DragItemREQ (opcode 2036, 0x00795700) with container=-1 (EQUIPPED)
 * and target_slot so the server moves or swaps the equipped rune in place.
 */
#include "patches.h"

typedef void* (__fastcall *FindBagItemFn)(void* inv, void* edx, DWORD uid_lo, DWORD uid_hi);
typedef int   (__fastcall *GetEquipSlotFn)(void* slot_map, void* edx, void* widget);
typedef void* (__cdecl    *GetUserClientFn)(void);
typedef int   (__fastcall *DragItemReqFn)(void* client, void* edx, DWORD uid_lo, DWORD uid_hi,
                                          DWORD cont_lo, DWORD cont_hi, int slot);

static void* __stdcall LookupOrSwapRuneImpl(void* inv, void* page, void* widget,
                                            DWORD uid_lo, DWORD uid_hi) {
    FindBagItemFn findBag = (FindBagItemFn)0x00828BB0;
    void* item = findBag(inv, NULL, uid_lo, uid_hi);
    if (item != NULL) {
        return item;
    }
    if (page != NULL && widget != NULL) {
        GetEquipSlotFn getSlot = (GetEquipSlotFn)0x0070A840;
        int targetSlot = getSlot((BYTE*)page + 0xB0, NULL, widget);
        if (targetSlot >= 23 && targetSlot <= 30) {
            GetUserClientFn getClient = (GetUserClientFn)0x004065F0;
            void* client = getClient();
            if (client != NULL) {
                DragItemReqFn dragItem = (DragItemReqFn)0x00795700;
                dragItem(client, NULL, uid_lo, uid_hi, 0xFFFFFFFFu, 0xFFFFFFFFu, targetSlot);
            }
        }
    }
    return NULL;
}

static __declspec(naked) void Naked_LookupOrSwapRune(void) {
    __asm {
        push dword ptr [esp + 0x08]       /* uid_hi */
        push dword ptr [esp + 0x08]       /* uid_lo */
        push dword ptr [esp + 0x24]       /* widget (param_2 of 0x0055C5D0) */
        push ebp                          /* page (this of 0x0055C5D0) */
        push ecx                          /* inv */
        call LookupOrSwapRuneImpl
        ret 8
    }
}

void Patch_RuneSlotSwap_Install(void) {
    static const BYTE expected[] = {0xE8, 0x69, 0xC5, 0x2C, 0x00}; /* call 0x00828BB0 */
    BYTE patched[sizeof(expected)];
    DWORD rel;

    if (!ConfigClientPatch("rune_slot_swap", 1)) {
        RawLog("[PATCH] rune_slot_swap disabled");
        return;
    }

    rel = (DWORD)((BYTE*)&Naked_LookupOrSwapRune - (BYTE*)0x0055C647);
    patched[0] = 0xE8; /* call rel32 */
    memcpy(patched + 1, &rel, 4);

    ApplyBytePatch("rune_slot_swap", 0x0055C642, expected, patched, sizeof(expected));
}
