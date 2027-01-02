#ifndef GUEST_RT_H
#define GUEST_RT_H
#include <stdint.h>
#include <stddef.h>

typedef struct GuestIoState GuestIoState;

/*
 * Explicit 8086 real-mode state and memory helpers.
 * Physical addresses use the original 20-bit bus (A20 wrap enabled/disabled
 * policy is intentionally fixed to 20-bit wrap here). Segment offsets wrap
 * at 16 bits for each byte of a word access.
 */
#define GUEST_PHYS_MASK 0x000FFFFFUL
#define GUEST_MEM_MIN_SIZE 0x00100000UL

typedef struct {
    uint16_t ax, bx, cx, dx, si, di, bp, sp, ip;
    uint16_t cs, ds, es, ss;
    uint8_t zf, sf, pf, cf, of, af;
    uint8_t af_defined;
    uint8_t halted;
    uint16_t error_code;
    /* Appended to preserve all existing C/AArch64 guest-state field offsets. */
    uint8_t iflag;
    uint8_t irq_shadow;
    /* Optional scripted I/O state for IN/OUT; NULL means no I/O attached. */
    GuestIoState *io;
    /* Direction flag for string ops (0=forward, 1=backward). Appended to preserve offsets. */
    uint8_t df;
    /* Segment override (appended). Active for next memory access only. */
    uint8_t seg_ovr_active;
    uint8_t _pad_seg_ovr;
    uint16_t seg_ovr;
    /* 386 segment regs (appended, preserve offsets). */
    uint16_t fs;
    uint16_t gs;
} GuestState;

static inline void guest_reset(GuestState *s) {
    if (!s) return;
    *s = (GuestState){0};
}

/* Return 0 on invalid memory/range, 1 on success. */
static inline int guest_phys_addr(uint16_t seg, uint16_t off,
                                  size_t mem_len, size_t *out) {
    uint32_t p = ((((uint32_t)seg << 4) + (uint32_t)off) & GUEST_PHYS_MASK);
    if (!out || (size_t)p >= mem_len) return 0;
    *out = (size_t)p;
    return 1;
}

static inline int guest_read8(const uint8_t *mem, size_t mem_len,
                              uint16_t seg, uint16_t off, uint8_t *out) {
    size_t p;
    if (!mem || !out || !guest_phys_addr(seg, off, mem_len, &p)) return 0;
    *out = mem[p];
    return 1;
}

static inline int guest_write8(uint8_t *mem, size_t mem_len,
                               uint16_t seg, uint16_t off, uint8_t value) {
    size_t p;
    if (!mem || !guest_phys_addr(seg, off, mem_len, &p)) return 0;
    mem[p] = value;
    return 1;
}

static inline int guest_read16(const uint8_t *mem, size_t mem_len,
                               uint16_t seg, uint16_t off, uint16_t *out) {
    uint8_t lo, hi;
    if (!out || !guest_read8(mem, mem_len, seg, off, &lo) ||
        !guest_read8(mem, mem_len, seg, (uint16_t)(off + 1u), &hi)) return 0;
    *out = (uint16_t)((uint16_t)lo | ((uint16_t)hi << 8));
    return 1;
}

static inline int guest_write16(uint8_t *mem, size_t mem_len,
                                uint16_t seg, uint16_t off, uint16_t value) {
    return guest_write8(mem, mem_len, seg, off, (uint8_t)value) &&
           guest_write8(mem, mem_len, seg, (uint16_t)(off + 1u),
                        (uint8_t)(value >> 8));
}

static inline int guest_push16(GuestState *s, uint8_t *mem, size_t mem_len,
                               uint16_t value) {
    uint16_t next;
    if (!s) return 0;
    next = (uint16_t)(s->sp - 2u);
    if (!guest_write16(mem, mem_len, s->ss, next, value)) {
        s->halted = 1; s->error_code = 2; return 0;
    }
    s->sp = next;
    return 1;
}

static inline int guest_pop16(GuestState *s, const uint8_t *mem, size_t mem_len,
                              uint16_t *value) {
    uint16_t result;
    if (!s || !guest_read16(mem, mem_len, s->ss, s->sp, &result)) {
        if (s) { s->halted = 1; s->error_code = 2; }
        return 0;
    }
    s->sp = (uint16_t)(s->sp + 2u);
    if (value) *value = result;
    return 1;
}

static inline int guest_ret_near(GuestState *s, const uint8_t *mem,
                                 size_t mem_len) {
    uint16_t target;
    if (!guest_pop16(s, mem, mem_len, &target)) return 0;
    s->ip = target;
    s->halted = 1;
    s->error_code = 0;
    return 1;
}

#endif
