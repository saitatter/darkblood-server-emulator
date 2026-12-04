/* Patch: Skip Start-Up Logos (skip_logos)
 * Config: [client] skip_logos = 0 (default: disabled)
 *
 * Turns the conditional branch in the logo state's next-clip check into an
 * unconditional jump, so the logo queue is treated as empty and the logo
 * state ends immediately on startup.
 */
#include "patches.h"

void Patch_SkipLogos_Install(void) {
    static const BYTE expected[] = {0x74, 0x0D}; /* je +0x0D  */
    static const BYTE patched[]  = {0xEB, 0x0D}; /* jmp +0x0D */

    if (!ConfigClientPatch("skip_logos", 0)) {
        RawLog("[PATCH] skip_logos disabled");
        return;
    }
    ApplyBytePatch("skip_logos", DB_SKIP_LOGOS_BRANCH, expected, patched, sizeof(expected));
}
