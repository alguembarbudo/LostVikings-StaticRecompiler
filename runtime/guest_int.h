#ifndef GUEST_INT_H
#define GUEST_INT_H
#include <stdint.h>
#include "guest_rt.h"

/*
 * Optional INT hook. Default is fail-closed (unhandled).
 * A test/harness may provide a strong guest_int symbol to model specific
 * DOS/BIOS interrupts with explicit, evidenced semantics.
 * Return 1 if handled (state updated), 0 if unhandled.
 */
#ifndef GUEST_INT_WEAK
#if defined(__GNUC__)
#define GUEST_INT_WEAK __attribute__((weak))
#else
#define GUEST_INT_WEAK
#endif
#endif

GUEST_INT_WEAK int guest_int(GuestState *s, uint8_t *mem, uint32_t mem_len, uint8_t int_num) {
    (void)s; (void)mem; (void)mem_len; (void)int_num;
    return 0;
}
#endif
