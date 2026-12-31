#include <stdint.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include "guest_rt.h"

/* Generated AOT function */
void candidate_a(GuestState* s, uint8_t* mem, size_t mem_len);

static void ref_set_flags(GuestState* s, uint16_t v) {
    s->zf = (v == 0) ? 1 : 0;
    s->sf = ((v & 0x8000) != 0) ? 1 : 0;
    uint8_t p = (uint8_t)(v & 0xFF);
    p ^= p >> 4; p ^= p >> 2; p ^= p >> 1;
    s->pf = ((p & 1) == 0) ? 1 : 0;
    s->cf = 0; s->of = 0; s->af_defined = 0;
}

/* Independent reference for ZF=1 path only (no CALL). Uses same segmented memory model. */
static void ref_candidate_a_zf1(GuestState* s, uint8_t* mem, size_t mem_len) {
    uint16_t ax = 0;
    uint16_t tmp;
    if (!s || !mem || mem_len < GUEST_MEM_MIN_SIZE) { if (s) { s->halted=1; s->error_code=2; } return; }
    s->ip = 0x2352;
    if (!guest_read16(mem, mem_len, s->ds, 0x86DA, &tmp)) { s->halted=1; s->error_code=2; s->ax=ax; return; }
    tmp = (uint16_t)(tmp & 0xFFFF);
    ref_set_flags(s, tmp);
    s->ip = 0x235B;
    if (!s->zf) { s->ax=ax; s->halted=1; s->error_code=1; return; } /* would CALL 0x2EF8 */
    s->ip = 0x2363;
    { uint16_t v; if (!guest_read16(mem, mem_len, s->ds, 0x86DE, &v)) { s->halted=1; s->error_code=2; s->ax=ax; return; } ax=(uint16_t)(ax|v); ref_set_flags(s,ax); }
    s->ip=0x2367; if (!guest_write16(mem, mem_len, s->ds, 0x03B6, ax)) { s->halted=1; s->error_code=2; s->ax=ax; return; }
    s->ip=0x236A; if (!guest_read16(mem, mem_len, s->ds, 0x03B6, &ax)) { s->halted=1; s->error_code=2; s->ax=ax; return; }
    s->ip=0x236D; { uint16_t v; if (!guest_read16(mem, mem_len, s->ds, 0x03BA, &v)) { s->halted=1; s->error_code=2; s->ax=ax; return; } ax=(uint16_t)(ax^v); ref_set_flags(s,ax); }
    s->ip=0x2371; { uint16_t v; if (!guest_read16(mem, mem_len, s->ds, 0x03B6, &v)) { s->halted=1; s->error_code=2; s->ax=ax; return; } ax=(uint16_t)(ax&v); ref_set_flags(s,ax); }
    s->ip=0x2375; if (!guest_write16(mem, mem_len, s->ds, 0x03B8, ax)) { s->halted=1; s->error_code=2; s->ax=ax; return; }
    s->ip=0x2378; if (!guest_read16(mem, mem_len, s->ds, 0x03B6, &ax)) { s->halted=1; s->error_code=2; s->ax=ax; return; }
    s->ip=0x237B; if (!guest_write16(mem, mem_len, s->ds, 0x03BA, ax)) { s->halted=1; s->error_code=2; s->ax=ax; return; }
    s->ip=0x237E;
    { uint16_t ret; if (!guest_read16(mem, mem_len, s->ss, s->sp, &ret)) { s->halted=1; s->error_code=2; s->ax=ax; return; } s->sp=(uint16_t)(s->sp+2); s->ip=ret; s->ax=ax; s->halted=1; s->error_code=0; }
}

static int g_fail = 0;
static void check(int cond, const char* msg) { if (!cond) { printf("FAIL: %s\n", msg); g_fail++; } }
static void check_u16(uint16_t got, uint16_t exp, const char* msg) { if (got != exp) { printf("FAIL: %s got=0x%04X exp=0x%04X\n", msg, got, exp); g_fail++; } }

static void run_case(const char* name, uint16_t ds, uint16_t ss, uint16_t mem86da, uint16_t mem86de, uint16_t mem03ba, uint16_t mem03b6_init,
                     uint16_t exp_ax, uint16_t exp_03b6, uint16_t exp_03b8, uint16_t exp_03ba,
                     uint8_t exp_zf, uint8_t exp_sf, uint8_t exp_pf, uint8_t exp_cf, uint8_t exp_of) {
    uint8_t *mem_aot = (uint8_t*)calloc(1, GUEST_MEM_MIN_SIZE);
    uint8_t *mem_ref = (uint8_t*)calloc(1, GUEST_MEM_MIN_SIZE);
    GuestState aot; guest_reset(&aot); aot.ds=ds; aot.ss=ss; aot.sp=0xFFFE;
    GuestState ref; guest_reset(&ref); ref.ds=ds; ref.ss=ss; ref.sp=0xFFFE;
    guest_write16(mem_aot, GUEST_MEM_MIN_SIZE, aot.ss, aot.sp, 0x1234);
    guest_write16(mem_ref, GUEST_MEM_MIN_SIZE, ref.ss, ref.sp, 0x1234);
    guest_write16(mem_aot, GUEST_MEM_MIN_SIZE, aot.ds, 0x86DA, mem86da);
    guest_write16(mem_ref, GUEST_MEM_MIN_SIZE, ref.ds, 0x86DA, mem86da);
    guest_write16(mem_aot, GUEST_MEM_MIN_SIZE, aot.ds, 0x86DC, 0xDEAD);
    guest_write16(mem_ref, GUEST_MEM_MIN_SIZE, ref.ds, 0x86DC, 0xDEAD);
    guest_write16(mem_aot, GUEST_MEM_MIN_SIZE, aot.ds, 0x86DE, mem86de);
    guest_write16(mem_ref, GUEST_MEM_MIN_SIZE, ref.ds, 0x86DE, mem86de);
    guest_write16(mem_aot, GUEST_MEM_MIN_SIZE, aot.ds, 0x03BA, mem03ba);
    guest_write16(mem_ref, GUEST_MEM_MIN_SIZE, ref.ds, 0x03BA, mem03ba);
    guest_write16(mem_aot, GUEST_MEM_MIN_SIZE, aot.ds, 0x03B6, mem03b6_init);
    guest_write16(mem_ref, GUEST_MEM_MIN_SIZE, ref.ds, 0x03B6, mem03b6_init);
    guest_write16(mem_aot, GUEST_MEM_MIN_SIZE, aot.ds, 0x03B8, 0xBEEF);
    guest_write16(mem_ref, GUEST_MEM_MIN_SIZE, ref.ds, 0x03B8, 0xBEEF);

    candidate_a(&aot, mem_aot, GUEST_MEM_MIN_SIZE);
    ref_candidate_a_zf1(&ref, mem_ref, GUEST_MEM_MIN_SIZE);

    printf("CASE %s\n", name);
    check(aot.halted==1, "aot halted"); check(aot.error_code==0, "aot error_code==0"); check(ref.halted==1, "ref halted");
    check_u16(aot.ax, exp_ax, "ax");
    { uint16_t v; guest_read16(mem_aot,GUEST_MEM_MIN_SIZE,aot.ds,0x03B6,&v); check_u16(v, exp_03b6, "mem[03B6]"); }
    { uint16_t v; guest_read16(mem_aot,GUEST_MEM_MIN_SIZE,aot.ds,0x03B8,&v); check_u16(v, exp_03b8, "mem[03B8]"); }
    { uint16_t v; guest_read16(mem_aot,GUEST_MEM_MIN_SIZE,aot.ds,0x03BA,&v); check_u16(v, exp_03ba, "mem[03BA]"); }
    check_u16(aot.ip, 0x1234, "ip ret"); check_u16(aot.sp, 0x0000, "sp after ret");
    check(aot.zf==exp_zf, "zf"); check(aot.sf==exp_sf, "sf"); check(aot.pf==exp_pf, "pf"); check(aot.cf==exp_cf, "cf"); check(aot.of==exp_of, "of");
    /* differential */
    check_u16(aot.ax, ref.ax, "diff ax"); check_u16(aot.ip, ref.ip, "diff ip"); check_u16(aot.sp, ref.sp, "diff sp");
    { uint16_t va,vr; guest_read16(mem_aot,GUEST_MEM_MIN_SIZE,aot.ds,0x03B6,&va); guest_read16(mem_ref,GUEST_MEM_MIN_SIZE,ref.ds,0x03B6,&vr); check_u16(va,vr,"diff mem03B6"); }
    { uint16_t va,vr; guest_read16(mem_aot,GUEST_MEM_MIN_SIZE,aot.ds,0x03B8,&va); guest_read16(mem_ref,GUEST_MEM_MIN_SIZE,ref.ds,0x03B8,&vr); check_u16(va,vr,"diff mem03B8"); }
    { uint16_t va,vr; guest_read16(mem_aot,GUEST_MEM_MIN_SIZE,aot.ds,0x03BA,&va); guest_read16(mem_ref,GUEST_MEM_MIN_SIZE,ref.ds,0x03BA,&vr); check_u16(va,vr,"diff mem03BA"); }
    check(aot.zf==ref.zf && aot.sf==ref.sf && aot.pf==ref.pf && aot.cf==ref.cf && aot.of==ref.of, "diff flags");
    free(mem_aot); free(mem_ref);
}

static void test_case4_blocked(void) {
    uint8_t *mem = (uint8_t*)calloc(1, GUEST_MEM_MIN_SIZE);
    GuestState s; guest_reset(&s); s.ds=0; s.ss=0; s.sp=0xFFFE;
    guest_write16(mem, GUEST_MEM_MIN_SIZE, s.ss, s.sp, 0x1234);
    guest_write16(mem, GUEST_MEM_MIN_SIZE, s.ds, 0x86DA, 0x0001); /* ZF=0 => would take CALL path */
    candidate_a(&s, mem, GUEST_MEM_MIN_SIZE);
    printf("CASE case4_zf0_blocked\n");
    check(s.halted==1, "halted"); check(s.error_code==1, "error_code==1 blocked call"); check_u16(s.ip, 0x235D, "ip at blocked call site");
    free(mem);
}

/*
 * Contract test for the ZF==1 path:
 * - AX and all flags/registers not in the read set must not influence the result.
 * - Only DS:03B6..03BB may be written (exact write set).
 * - Unrelated memory (including DS:86DC) and the caller's stack word are untouched.
 * - Initial garbage flags must be fully replaced (AF marked undefined).
 */
static void test_entry_state_and_exact_write_set(void) {
    const size_t MEM = GUEST_MEM_MIN_SIZE;
    uint8_t *mem = (uint8_t*)calloc(1, MEM);
    uint8_t *before = (uint8_t*)calloc(1, MEM);
    GuestState s;
    const uint16_t ds = 0x1000, ss = 0x2000;
    size_t changed = 0;

    guest_reset(&s);
    s.ds = ds; s.ss = ss; s.sp = 0xFFFE;
    /* Garbage that must be ignored/overwritten. */
    s.ax = 0xBEEF; s.bx = 0x1111; s.cx = 0x2222; s.dx = 0x3333;
    s.si = 0x4444; s.di = 0x5555; s.bp = 0x6666; s.cs = 0x7777; s.es = 0x8888;
    s.zf = 1; s.sf = 1; s.pf = 0; s.cf = 1; s.of = 1; s.af = 1; s.af_defined = 1;

    guest_write16(mem, MEM, ss, s.sp, 0x1234);
    guest_write16(mem, MEM, ds, 0x86DA, 0x0000); /* ZF==1 */
    guest_write16(mem, MEM, ds, 0x86DC, 0xDEAD); /* not read on ZF==1 */
    guest_write16(mem, MEM, ds, 0x86DE, 0xAAAA);
    guest_write16(mem, MEM, ds, 0x03B6, 0x0000);
    guest_write16(mem, MEM, ds, 0x03B8, 0xBEEF);
    guest_write16(mem, MEM, ds, 0x03BA, 0x5555);
    memcpy(before, mem, MEM);

    candidate_a(&s, mem, MEM);

    printf("CASE entry_state_and_exact_write_set\n");
    check(s.halted == 1, "halted");
    check(s.error_code == 0, "error_code==0");
    check_u16(s.ax, 0xAAAA, "ax");
    check_u16(s.ip, 0x1234, "ip ret");
    check_u16(s.sp, 0x0000, "sp after ret");
    check_u16(s.bx, 0x1111, "bx preserved"); check_u16(s.cx, 0x2222, "cx preserved");
    check_u16(s.dx, 0x3333, "dx preserved"); check_u16(s.si, 0x4444, "si preserved");
    check_u16(s.di, 0x5555, "di preserved"); check_u16(s.bp, 0x6666, "bp preserved");
    check_u16(s.cs, 0x7777, "cs preserved"); check_u16(s.es, 0x8888, "es preserved");
    check_u16(s.ds, ds, "ds preserved"); check_u16(s.ss, ss, "ss preserved");
    check(s.zf == 0 && s.sf == 1 && s.pf == 1 && s.cf == 0 && s.of == 0, "final flags");
    check(s.af_defined == 0, "af must be marked undefined after logical ops");

    { uint16_t v;
      guest_read16(mem, MEM, ds, 0x03B6, &v); check_u16(v, 0xAAAA, "mem[03B6]");
      guest_read16(mem, MEM, ds, 0x03B8, &v); check_u16(v, 0xAAAA, "mem[03B8]");
      guest_read16(mem, MEM, ds, 0x03BA, &v); check_u16(v, 0xAAAA, "mem[03BA]");
      guest_read16(mem, MEM, ds, 0x86DC, &v); check_u16(v, 0xDEAD, "mem[86DC] untouched on ZF=1");
      guest_read16(mem, MEM, ds, 0x86DA, &v); check_u16(v, 0x0000, "mem[86DA] unchanged");
      guest_read16(mem, MEM, ds, 0x86DE, &v); check_u16(v, 0xAAAA, "mem[86DE] unchanged");
      guest_read16(mem, MEM, ss, 0xFFFE, &v); check_u16(v, 0x1234, "stack return word unchanged");
    }

    /* Exact write set: only DS:03B6..03BB (6 bytes). */
    for (size_t i = 0; i < MEM; i++) {
        if (mem[i] != before[i]) {
            size_t base = (size_t)((((uint32_t)ds << 4) + 0x03B6u) & 0x000FFFFFu);
            changed++;
            check(i >= base && i < base + 6, "write outside DS:03B6..03BB");
        }
    }
    check(changed == 6, "expected exactly 6 changed bytes");
    free(before);
    free(mem);
}

int main(void) {
    run_case("case1_zf1", 0x0000,0x0000, 0x0000,0x0000,0x0000,0xFFFF, 0x0000,0x0000,0x0000,0x0000, 1,0,1,0,0);
    run_case("case2_zf1", 0x0000,0x0000, 0x0000,0x1234,0xFFFF,0x0000, 0x1234,0x1234,0x0000,0x1234, 1,0,1,0,0);
    run_case("case3_zf1", 0x0000,0x0000, 0x0000,0xAAAA,0x5555,0x0000, 0xAAAA,0xAAAA,0xAAAA,0xAAAA, 0,1,1,0,0);
    run_case("case5_segmented_ds_ss", 0x1000,0x2000, 0x0000,0xAAAA,0x5555,0x0000,
             0xAAAA,0xAAAA,0xAAAA,0xAAAA, 0,1,1,0,0);
    test_case4_blocked();
    test_entry_state_and_exact_write_set();
    if (g_fail==0) { printf("ALL TESTS PASS\n"); return 0; }
    printf("FAILURES=%d\n", g_fail); return 1;
}

