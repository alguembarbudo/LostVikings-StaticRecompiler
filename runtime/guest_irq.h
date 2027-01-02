#ifndef GUEST_IRQ_H
#define GUEST_IRQ_H

#include "guest_rt.h"

/* CLI: clear IF. This does not model or mask NMI/fault delivery. */
static inline void guest_irq_cli(GuestState *state) {
    if (state) state->iflag = 0;
}

/*
 * STI: set IF and arm a one-instruction interrupt shadow.
 * The counter starts at two so the retirement hook can be called once for
 * STI itself and once for the following instruction (RET in 0x79FB).
 */
static inline void guest_irq_sti(GuestState *state) {
    if (!state) return;
    state->iflag = 1;
    state->irq_shadow = 2;
}

/*
 * Call exactly once when an x86 instruction retires, including STI.
 * After STI retires the counter is 1; after the next instruction retires it
 * reaches 0 and a pending maskable IRQ may be recognized at that boundary.
 */
static inline void guest_irq_instruction_retired(GuestState *state) {
    if (state && state->irq_shadow != 0) state->irq_shadow--;
}

/* Eligibility query only; no PIC/APIC or IRQ delivery is modeled. */
static inline int guest_irq_maskable_allowed(const GuestState *state) {
    return state && state->iflag != 0 && state->irq_shadow == 0;
}

#endif
