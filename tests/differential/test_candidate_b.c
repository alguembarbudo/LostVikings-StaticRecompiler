#include <stdint.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include "guest_rt.h"

void candidate_b(GuestState* s, uint8_t* mem, size_t mem_len);

static void ref_candidate_b(GuestState* s, uint8_t* mem, size_t mem_len) {
    uint16_t ret;
    if (!s || !mem || mem_len < GUEST_MEM_MIN_SIZE) { if (s) { s->halted=1; s->error_code=2; } return; }
    s->ip = 0x2CA3;
    if (!guest_write8 (mem, mem_len, s->ds, 0x032E, 0x00)) { s->halted=1; s->error_code=2; return; }
    s->ip = 0x2CA8;
    if (!guest_write8 (mem, mem_len, s->ds, 0x0028, 0x00)) { s->halted=1; s->error_code=2; return; }
    s->ip = 0x2CAD;
    if (!guest_write16(mem, mem_len, s->ds, 0x03D4, 0x0000)) { s->halted=1; s->error_code=2; return; }
    s->ip = 0x2CB3;
    if (!guest_write16(mem, mem_len, s->ds, 0x03CC, 0x0000)) { s->halted=1; s->error_code=2; return; }
    s->ip = 0x2CB9;
    if (!guest_write16(mem, mem_len, s->ds, 0x0336, 0x0000)) { s->halted=1; s->error_code=2; return; }
    s->ip = 0x2CBF;
    if (!guest_write16(mem, mem_len, s->ds, 0x034A, 0x0000)) { s->halted=1; s->error_code=2; return; }
    s->ip = 0x2CC5;
    if (!guest_write16(mem, mem_len, s->ds, 0x034C, 0x0000)) { s->halted=1; s->error_code=2; return; }
    s->ip = 0x2CCB;
    if (!guest_write16(mem, mem_len, s->ds, 0x0334, 0x0000)) { s->halted=1; s->error_code=2; return; }
    s->ip = 0x2CD1;
    if (!guest_write16(mem, mem_len, s->ds, 0x0331, 0x0000)) { s->halted=1; s->error_code=2; return; }
    s->ip = 0x2CD7;
    if (!guest_write16(mem, mem_len, s->ds, 0x25AF, 0xFFFF)) { s->halted=1; s->error_code=2; return; }
    s->ip = 0x2CDD;
    if (!guest_write16(mem, mem_len, s->ds, 0x03C2, 0xFFFF)) { s->halted=1; s->error_code=2; return; }
    s->ip = 0x2CE3;
    if (!guest_read16(mem, mem_len, s->ss, s->sp, &ret)) { s->halted=1; s->error_code=2; return; }
    s->sp = (uint16_t)(s->sp + 2);
    s->ip = ret;
    s->halted = 1;
    s->error_code = 0;
}

static int g_fail = 0;
static void check(int cond, const char* msg) { if (!cond) { printf("FAIL: %s\n", msg); g_fail++; } }
static void check_u16(uint16_t got, uint16_t exp, const char* msg) { if (got != exp) { printf("FAIL: %s got=0x%04X exp=0x%04X\n", msg, got, exp); g_fail++; } }
static void check_u8(uint8_t got, uint8_t exp, const char* msg) { if (got != exp) { printf("FAIL: %s got=0x%02X exp=0x%02X\n", msg, got, exp); g_fail++; } }

static void run_case(const char* name, uint16_t ds, uint16_t ss, uint16_t sp, uint16_t retaddr, uint16_t ax, uint8_t zf, uint8_t sf) {
    const size_t MEM = GUEST_MEM_MIN_SIZE;
    uint8_t *mem_aot = (uint8_t*)calloc(1, MEM);
    uint8_t *mem_ref = (uint8_t*)calloc(1, MEM);
    uint8_t *before = (uint8_t*)calloc(1, MEM);
    GuestState aot, ref;
    size_t changed = 0, i;
    guest_reset(&aot); aot.ds=ds; aot.ss=ss; aot.sp=sp; aot.ax=ax; aot.zf=zf; aot.sf=sf; aot.pf=1; aot.cf=1; aot.of=1; aot.af_defined=1;
    guest_reset(&ref); ref.ds=ds; ref.ss=ss; ref.sp=sp; ref.ax=ax; ref.zf=zf; ref.sf=sf; ref.pf=1; ref.cf=1; ref.of=1; ref.af_defined=1;
    /* poison target areas to prove writes happen */
    guest_write8(mem_aot, MEM, ds, 0x032E, 0xAA); guest_write8(mem_ref, MEM, ds, 0x032E, 0xAA);
    guest_write8(mem_aot, MEM, ds, 0x0028, 0xBB); guest_write8(mem_ref, MEM, ds, 0x0028, 0xBB);
    guest_write16(mem_aot, MEM, ds, 0x03D4, 0x1111); guest_write16(mem_ref, MEM, ds, 0x03D4, 0x1111);
    guest_write16(mem_aot, MEM, ds, 0x03CC, 0x2222); guest_write16(mem_ref, MEM, ds, 0x03CC, 0x2222);
    guest_write16(mem_aot, MEM, ds, 0x0336, 0x3333); guest_write16(mem_ref, MEM, ds, 0x0336, 0x3333);
    guest_write16(mem_aot, MEM, ds, 0x034A, 0x4444); guest_write16(mem_ref, MEM, ds, 0x034A, 0x4444);
    guest_write16(mem_aot, MEM, ds, 0x034C, 0x5555); guest_write16(mem_ref, MEM, ds, 0x034C, 0x5555);
    guest_write16(mem_aot, MEM, ds, 0x0334, 0x6666); guest_write16(mem_ref, MEM, ds, 0x0334, 0x6666);
    guest_write16(mem_aot, MEM, ds, 0x0331, 0x7777); guest_write16(mem_ref, MEM, ds, 0x0331, 0x7777);
    guest_write16(mem_aot, MEM, ds, 0x25AF, 0x8888); guest_write16(mem_ref, MEM, ds, 0x25AF, 0x8888);
    guest_write16(mem_aot, MEM, ds, 0x03C2, 0x9999); guest_write16(mem_ref, MEM, ds, 0x03C2, 0x9999);
    guest_write16(mem_aot, MEM, ss, sp, retaddr); guest_write16(mem_ref, MEM, ss, sp, retaddr);
    memcpy(before, mem_aot, MEM);

    candidate_b(&aot, mem_aot, MEM);
    ref_candidate_b(&ref, mem_ref, MEM);

    printf("CASE %s\n", name);
    check(aot.halted==1, "aot halted"); check(aot.error_code==0, "aot error");
    check(ref.halted==1, "ref halted"); check(ref.error_code==0, "ref error");
    check_u16(aot.ax, ax, "ax unchanged"); check_u16(ref.ax, ax, "ref ax unchanged");
    check(aot.zf==zf && aot.sf==sf && aot.pf==1 && aot.cf==1 && aot.of==1 && aot.af_defined==1, "flags unchanged");
    check_u16(aot.ip, retaddr, "ip ret"); check_u16(aot.sp, (uint16_t)(sp+2), "sp after ret");
    /* values */
    { uint8_t v; guest_read8(mem_aot,MEM,ds,0x032E,&v); check_u8(v,0x00,"032E"); }
    { uint8_t v; guest_read8(mem_aot,MEM,ds,0x0028,&v); check_u8(v,0x00,"0028"); }
    { uint16_t v; guest_read16(mem_aot,MEM,ds,0x03D4,&v); check_u16(v,0x0000,"03D4"); }
    { uint16_t v; guest_read16(mem_aot,MEM,ds,0x03CC,&v); check_u16(v,0x0000,"03CC"); }
    { uint16_t v; guest_read16(mem_aot,MEM,ds,0x0336,&v); check_u16(v,0x0000,"0336"); }
    { uint16_t v; guest_read16(mem_aot,MEM,ds,0x034A,&v); check_u16(v,0x0000,"034A"); }
    { uint16_t v; guest_read16(mem_aot,MEM,ds,0x034C,&v); check_u16(v,0x0000,"034C"); }
    { uint16_t v; guest_read16(mem_aot,MEM,ds,0x0334,&v); check_u16(v,0x0000,"0334"); }
    { uint16_t v; guest_read16(mem_aot,MEM,ds,0x0331,&v); check_u16(v,0x0000,"0331"); }
    { uint16_t v; guest_read16(mem_aot,MEM,ds,0x25AF,&v); check_u16(v,0xFFFF,"25AF"); }
    { uint16_t v; guest_read16(mem_aot,MEM,ds,0x03C2,&v); check_u16(v,0xFFFF,"03C2"); }
    /* differential */
    check_u16(aot.ax, ref.ax, "diff ax"); check_u16(aot.ip, ref.ip, "diff ip"); check_u16(aot.sp, ref.sp, "diff sp");
    check(aot.zf==ref.zf && aot.sf==ref.sf && aot.pf==ref.pf && aot.cf==ref.cf && aot.of==ref.of && aot.af_defined==ref.af_defined, "diff flags");
    for (i=0;i<MEM;i++) if (mem_aot[i]!=mem_ref[i]) { printf("FAIL: diff mem at 0x%zx\n", i); g_fail++; break; }
    /* exact write set: only the 11 targets (20 bytes) + return stack word already popped (unchanged) may differ */
    for (i=0;i<MEM;i++) {
        if (mem_aot[i] == before[i]) continue;
        uint32_t phys = (uint32_t)i;
        uint32_t base = ((uint32_t)ds << 4) & 0xFFFFFu;
        /* allow the 11 stored locations */
        uint32_t a032e = (base + 0x032E) & 0xFFFFFu;
        uint32_t a0028 = (base + 0x0028) & 0xFFFFFu;
        uint32_t a03d4 = (base + 0x03D4) & 0xFFFFFu; uint32_t a03d5=(base+0x03D5)&0xFFFFFu;
        uint32_t a03cc = (base + 0x03CC) & 0xFFFFFu; uint32_t a03cd=(base+0x03CD)&0xFFFFFu;
        uint32_t a0336 = (base + 0x0336) & 0xFFFFFu; uint32_t a0337=(base+0x0337)&0xFFFFFu;
        uint32_t a034a = (base + 0x034A) & 0xFFFFFu; uint32_t a034b=(base+0x034B)&0xFFFFFu;
        uint32_t a034c = (base + 0x034C) & 0xFFFFFu; uint32_t a034d=(base+0x034D)&0xFFFFFu;
        uint32_t a0334 = (base + 0x0334) & 0xFFFFFu; uint32_t a0335=(base+0x0335)&0xFFFFFu;
        uint32_t a0331 = (base + 0x0331) & 0xFFFFFu; uint32_t a0332=(base+0x0332)&0xFFFFFu;
        uint32_t a25af = (base + 0x25AF) & 0xFFFFFu; uint32_t a25b0=(base+0x25B0)&0xFFFFFu;
        uint32_t a03c2 = (base + 0x03C2) & 0xFFFFFu; uint32_t a03c3=(base+0x03C3)&0xFFFFFu;
        int ok = (phys==a032e||phys==a0028||phys==a03d4||phys==a03d5||phys==a03cc||phys==a03cd||phys==a0336||phys==a0337||phys==a034a||phys==a034b||phys==a034c||phys==a034d||phys==a0334||phys==a0335||phys==a0331||phys==a0332||phys==a25af||phys==a25b0||phys==a03c2||phys==a03c3);
        if (!ok) { printf("FAIL: unexpected write at phys 0x%05zX (ds=0x%04X)\n", (size_t)phys, ds); g_fail++; break; }
        changed++;
    }
    check(changed == 20, "exactly 20 bytes changed");
    free(mem_aot); free(mem_ref); free(before);
}

int main(void) {
    run_case("ds0000_ss0000", 0x0000, 0x0000, 0xFFFE, 0x1234, 0xBEEF, 0, 0);
    run_case("ds1000_ss2000", 0x1000, 0x2000, 0x0100, 0xABCD, 0x0000, 1, 1);
    run_case("ds0F00_ss0100", 0x0F00, 0x0100, 0x8000, 0x0000, 0xFFFF, 1, 0);
    /* DS wrap-sensitive: DS near top of 20-bit space, offsets small */
    run_case("dsFFFF_ss0000", 0xFFFF, 0x0000, 0x00FE, 0xBEEF, 0x1234, 0, 1);
    if (g_fail) { printf("CANDIDATE_B_FAIL count=%d\n", g_fail); return 1; }
    printf("CANDIDATE_B_PASS\n");
    return 0;
}
