/* Patch: Always Allow Tutorial Skip (skip_tutorial_always)
 * Config: [client] skip_tutorial_always = 0 (default: disabled)
 *
 * The tutorial's Esc skip dialog is only allowed when the character list
 * (2009) already held a character of the class group, which prevents a new
 * account's first character from skipping. Replaces the `sete bl` of that
 * check with `mov bl, 1; nop`.
 */
#include "patches.h"

void Patch_SkipTutorialAlways_Install(void) {
    static const BYTE expected[] = {0x0F, 0x94, 0xC3}; /* sete bl       */
    static const BYTE patched[]  = {0xB3, 0x01, 0x90}; /* mov bl, 1;nop */

    if (!ConfigClientPatch("skip_tutorial_always", 0)) {
        RawLog("[PATCH] skip_tutorial_always disabled");
        return;
    }
    ApplyBytePatch("skip_tutorial_always", DB_SKIP_TUTORIAL_SETE, expected, patched, sizeof(expected));
}
