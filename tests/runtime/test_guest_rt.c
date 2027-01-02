#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "guest_rt.h"

int main(void) {
    uint8_t mem[GUEST_MEM_MIN_SIZE];
    GuestState s;
    size_t p = 0;
    uint16_t v = 0;
    memset(mem, 0, sizeof(mem));
    guest_reset(&s);

    /* Keep the C GuestState ABI synchronized with the AArch64 emitter offsets. */
    assert(offsetof(GuestState, ax) == 0);
    assert(offsetof(GuestState, sp) == 14);
    assert(offsetof(GuestState, ip) == 16);
    assert(offsetof(GuestState, ds) == 20);
    assert(offsetof(GuestState, ss) == 24);
    assert(offsetof(GuestState, zf) == 26);
    assert(offsetof(GuestState, sf) == 27);
    assert(offsetof(GuestState, pf) == 28);
    assert(offsetof(GuestState, cf) == 29);
    assert(offsetof(GuestState, of) == 30);
    assert(offsetof(GuestState, af_defined) == 32);
    assert(offsetof(GuestState, halted) == 33);
    assert(offsetof(GuestState, error_code) == 34);
    assert(offsetof(GuestState, iflag) == 36);
    assert(offsetof(GuestState, irq_shadow) == 37);

    /* Distinct segment bases address distinct physical locations. */
    assert(guest_write16(mem, sizeof(mem), 0x1000, 0x0020, 0xBEEF));
    assert(guest_read16(mem, sizeof(mem), 0x1000, 0x0020, &v) && v == 0xBEEF);
    assert(guest_phys_addr(0x1000, 0x0020, sizeof(mem), &p) && p == 0x10020);

    /* 16-bit offset wraps for the high byte of a word access. */
    assert(guest_write8(mem, sizeof(mem), 0x2000, 0xFFFF, 0x34));
    assert(guest_write8(mem, sizeof(mem), 0x2000, 0x0000, 0x12));
    assert(guest_read16(mem, sizeof(mem), 0x2000, 0xFFFF, &v) && v == 0x1234);

    /* Real-mode physical address wraps at 1 MiB. */
    assert(guest_phys_addr(0xFFFF, 0x0010, sizeof(mem), &p) && p == 0);

    /* PUSH/POP use SS:SP and preserve 16-bit stack wrap semantics. */
    s.ss = 0x1000; s.sp = 0x0001;
    assert(guest_push16(&s, mem, sizeof(mem), 0xCAFE));
    assert(s.sp == 0xFFFF);
    assert(guest_pop16(&s, mem, sizeof(mem), &v) && v == 0xCAFE);
    assert(s.sp == 0x0001);

    /* RET near consumes one word from SS:SP. */
    s.ss = 0x1000; s.sp = 0x0100;
    assert(guest_write16(mem, sizeof(mem), s.ss, s.sp, 0x4567));
    assert(guest_ret_near(&s, mem, sizeof(mem)));
    assert(s.ip == 0x4567 && s.sp == 0x0102 && s.halted && s.error_code == 0);

    /* Out-of-range accesses fail explicitly and do not mutate SP. */
    guest_reset(&s); s.ss = 0xFFFF; s.sp = 0xFFF0;
    assert(!guest_pop16(&s, mem, 0x100, &v));
    assert(s.halted && s.error_code == 2 && s.sp == 0xFFF0);

    /* A word at the last physical byte wraps its high byte to physical 0. */
    mem[0xFFFFF] = 0x78;
    mem[0x00000] = 0x56;
    assert(guest_read16(mem, sizeof(mem), 0xFFFF, 0x000F, &v) && v == 0x5678);
    assert(guest_write16(mem, sizeof(mem), 0xFFFF, 0x000F, 0xABCD));
    assert(mem[0xFFFFF] == 0xCD && mem[0x00000] == 0xAB);

    /* RET near wraps SP from FFFF to 0001 and reads the word through SS:FFFF. */
    guest_reset(&s); s.ss = 0x1000; s.sp = 0xFFFF;
    assert(guest_write16(mem, sizeof(mem), s.ss, s.sp, 0xBEEF));
    assert(guest_ret_near(&s, mem, sizeof(mem)));
    assert(s.ip == 0xBEEF && s.sp == 0x0001 && s.halted && s.error_code == 0);

    /* RET near also wraps the physical 20-bit bus between its two bytes. */
    guest_reset(&s); s.ss = 0xFFFF; s.sp = 0x000F;
    mem[0xFFFFF] = 0x34; mem[0x00000] = 0x12;
    assert(guest_ret_near(&s, mem, sizeof(mem)));
    assert(s.ip == 0x1234 && s.sp == 0x0011 && s.halted && s.error_code == 0);

    puts("GUEST_RUNTIME_TESTS_PASS");
    return 0;
}
