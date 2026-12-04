/* Patch: 18 Character Slots Counter Display (char_slots_14)
 * Config: [client] char_slots_14 = 1 (default: enabled)
 *
 * The client natively supports multi-page character select (6 models per
 * page, 3 pages = 18 slots) and reads the account slot limit from opcode
 * 2009. Only the "X / 6" counter formatter hardcodes `push 6`; patching it to
 * `push 18` updates the display to "X / 18".
 */
#include "patches.h"

void Patch_CharSlots_Install(void) {
    static const BYTE expected[] = {0x6A, 0x06}; /* push 6  */
    static const BYTE patched[]  = {0x6A, 0x12}; /* push 18 */

    if (!ConfigClientPatch("char_slots_14", 1)) {
        RawLog("[PATCH] char_slots_14 disabled");
        return;
    }
    ApplyBytePatch("char_slots_14", DB_CHAR_SLOTS_PUSH, expected, patched, sizeof(expected));
}
