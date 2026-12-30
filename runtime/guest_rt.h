#ifndef GUEST_RT_H
#define GUEST_RT_H
#include <stdint.h>
#include <stddef.h>

/*
 * Minimal guest runtime for AOT-translated x86-16 candidates.
 * - Memory is a flat 64KB image (DS/segment base unresolved; explicit limitation).
 * - Stack is modeled as words in the same 64KB image at guest SP.
 * - CALL to unresolved targets must fail fast (blocked), not silently stubbed.
 */
typedef struct {
    uint16_t ax;
    uint16_t ip;
    uint16_t sp;
    uint8_t zf, sf, pf, cf, of;
    uint8_t af_defined; /* 0 = undefined/not compared */
    uint8_t af;
    uint8_t halted;
    uint16_t error_code; /* 0=ok,1=unsupported_call,2=bad_state */
} GuestState;

static inline uint16_t guest_rd16(const uint8_t* mem, uint16_t addr) {
    return (uint16_t)(mem[addr] | ((uint16_t)mem[(uint16_t)(addr + 1)] << 8));
}
static inline void guest_wr16(uint8_t* mem, uint16_t addr, uint16_t v) {
    mem[addr] = (uint8_t)(v & 0xFF);
    mem[(uint16_t)(addr + 1)] = (uint8_t)((v >> 8) & 0xFF);
}
static inline void guest_set_zspf_cf_of(GuestState* s, uint16_t v) {
    s->zf = (v == 0) ? 1 : 0;
    s->sf = ((v & 0x8000) != 0) ? 1 : 0;
    uint8_t p = (uint8_t)(v & 0xFF);
    p ^= p >> 4; p ^= p >> 2; p ^= p >> 1;
    s->pf = ((p & 1) == 0) ? 1 : 0;
    s->cf = 0; s->of = 0; s->af_defined = 0;
}
static inline void guest_reset(GuestState* s) {
    s->ax=0; s->ip=0; s->sp=0; s->zf=0; s->sf=0; s->pf=0; s->cf=0; s->of=0;
    s->af_defined=0; s->af=0; s->halted=0; s->error_code=0;
}
#endif
