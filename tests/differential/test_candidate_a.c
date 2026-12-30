#include <stdint.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>

/* Generated AOT function (compiled/linked together) */
typedef struct {
    uint16_t ax;
    uint16_t ip;
    uint16_t sp;
    uint8_t zf, sf, pf, cf, of;
    uint8_t af_defined;
    uint8_t af;
    uint8_t halted;
    uint16_t error_code;
} GuestState;
void candidate_a(GuestState* s, uint8_t* mem, size_t mem_len);

static uint16_t ref_rd16(const uint8_t* mem, uint16_t addr) {
    return (uint16_t)(mem[addr] | ((uint16_t)mem[(uint16_t)(addr + 1)] << 8));
}
static void ref_wr16(uint8_t* mem, uint16_t addr, uint16_t v) {
    mem[addr] = (uint8_t)(v & 0xFF);
    mem[(uint16_t)(addr + 1)] = (uint8_t)((v >> 8) & 0xFF);
}
static void ref_set_flags(GuestState* s, uint16_t v) {
    s->zf = (v == 0) ? 1 : 0;
    s->sf = ((v & 0x8000) != 0) ? 1 : 0;
    uint8_t p = (uint8_t)(v & 0xFF);
    p ^= p >> 4; p ^= p >> 2; p ^= p >> 1;
    s->pf = ((p & 1) == 0) ? 1 : 0;
    s->cf = 0; s->of = 0; s->af_defined = 0;
}

/* Independent reference for ZF=1 path only (no CALL). */
static void ref_candidate_a_zf1(GuestState* s, uint8_t* mem, size_t mem_len) {
    if (!s || !mem || mem_len < 0x10000) { if (s) { s->halted=1; s->error_code=2; } return; }
    uint16_t ax = 0;
    s->ip = 0x2352;
    /* TEST [86DA],FFFF */
    uint16_t tmp = ref_rd16(mem, 0x86DA) & 0xFFFF;
    ref_set_flags(s, tmp);
    s->ip = 0x235B;
    if (s->zf) {
        /* taken -> 0x2363 */
    } else {
        /* would CALL 0x2EF8 (blocked) */
        s->ax = ax; s->halted = 1; s->error_code = 1; return;
    }
    s->ip = 0x2363;
    ax = (uint16_t)(ax | ref_rd16(mem, 0x86DE)); ref_set_flags(s, ax);
    s->ip = 0x2367;
    ref_wr16(mem, 0x03B6, ax);
    s->ip = 0x236A;
    ax = ref_rd16(mem, 0x03B6);
    s->ip = 0x236D;
    ax = (uint16_t)(ax ^ ref_rd16(mem, 0x03BA)); ref_set_flags(s, ax);
    s->ip = 0x2371;
    ax = (uint16_t)(ax & ref_rd16(mem, 0x03B6)); ref_set_flags(s, ax);
    s->ip = 0x2375;
    ref_wr16(mem, 0x03B8, ax);
    s->ip = 0x2378;
    ax = ref_rd16(mem, 0x03B6);
    s->ip = 0x237B;
    ref_wr16(mem, 0x03BA, ax);
    s->ip = 0x237E;
    /* RET */
    { uint16_t ret = ref_rd16(mem, s->sp); s->sp = (uint16_t)(s->sp + 2); s->ip = ret; s->ax = ax; s->halted=1; s->error_code=0; }
}

static int g_fail = 0;
static void check(int cond, const char* msg) {
    if (!cond) { printf("FAIL: %s\n", msg); g_fail++; }
}
static void check_u16(uint16_t got, uint16_t exp, const char* msg) {
    if (got != exp) { printf("FAIL: %s got=0x%04X exp=0x%04X\n", msg, got, exp); g_fail++; }
}

static void run_case(const char* name, uint16_t mem86da, uint16_t mem86de, uint16_t mem03ba, uint16_t mem03b6_init,
                     uint16_t exp_ax, uint16_t exp_03b6, uint16_t exp_03b8, uint16_t exp_03ba,
                     uint8_t exp_zf, uint8_t exp_sf, uint8_t exp_pf, uint8_t exp_cf, uint8_t exp_of) {
    uint8_t mem_aot[0x10000]; uint8_t mem_ref[0x10000];
    memset(mem_aot, 0, sizeof(mem_aot)); memset(mem_ref, 0, sizeof(mem_ref));
    GuestState aot; memset(&aot,0,sizeof(aot)); aot.sp=0xFFFE;
    GuestState ref; memset(&ref,0,sizeof(ref)); ref.sp=0xFFFE;
    ref_wr16(mem_aot, aot.sp, 0x1234); ref_wr16(mem_ref, ref.sp, 0x1234);
    ref_wr16(mem_aot, 0x86DA, mem86da); ref_wr16(mem_ref, 0x86DA, mem86da);
    ref_wr16(mem_aot, 0x86DC, 0xDEAD); ref_wr16(mem_ref, 0x86DC, 0xDEAD);
    ref_wr16(mem_aot, 0x86DE, mem86de); ref_wr16(mem_ref, 0x86DE, mem86de);
    ref_wr16(mem_aot, 0x03BA, mem03ba); ref_wr16(mem_ref, 0x03BA, mem03ba);
    ref_wr16(mem_aot, 0x03B6, mem03b6_init); ref_wr16(mem_ref, 0x03B6, mem03b6_init);
    ref_wr16(mem_aot, 0x03B8, 0xBEEF); ref_wr16(mem_ref, 0x03B8, 0xBEEF);

    candidate_a(&aot, mem_aot, sizeof(mem_aot)); /* AOT-generated (with CALL stub blocked) */
    ref_candidate_a_zf1(&ref, mem_ref, sizeof(mem_ref));

    printf("CASE %s\n", name);
    check(aot.halted==1, "aot halted");
    check(aot.error_code==0, "aot error_code==0");
    check(ref.halted==1, "ref halted");
    check_u16(aot.ax, exp_ax, "ax");
    check_u16(ref_rd16(mem_aot,0x03B6), exp_03b6, "mem[03B6]");
    check_u16(ref_rd16(mem_aot,0x03B8), exp_03b8, "mem[03B8]");
    check_u16(ref_rd16(mem_aot,0x03BA), exp_03ba, "mem[03BA]");
    check_u16(aot.ip, 0x1234, "ip ret");
    check_u16(aot.sp, 0x0000, "sp after ret");
    check(aot.zf==exp_zf, "zf"); check(aot.sf==exp_sf, "sf"); check(aot.pf==exp_pf, "pf");
    check(aot.cf==exp_cf, "cf"); check(aot.of==exp_of, "of");
    /* differential: AOT vs reference */
    check_u16(aot.ax, ref.ax, "diff ax");
    check_u16(aot.ip, ref.ip, "diff ip");
    check_u16(aot.sp, ref.sp, "diff sp");
    check_u16(ref_rd16(mem_aot,0x03B6), ref_rd16(mem_ref,0x03B6), "diff mem03B6");
    check_u16(ref_rd16(mem_aot,0x03B8), ref_rd16(mem_ref,0x03B8), "diff mem03B8");
    check_u16(ref_rd16(mem_aot,0x03BA), ref_rd16(mem_ref,0x03BA), "diff mem03BA");
    check(aot.zf==ref.zf && aot.sf==ref.sf && aot.pf==ref.pf && aot.cf==ref.cf && aot.of==ref.of, "diff flags");
}

static void test_case4_blocked(void) {
    uint8_t mem[0x10000]; memset(mem,0,sizeof(mem));
    GuestState s; memset(&s,0,sizeof(s)); s.sp=0xFFFE;
    ref_wr16(mem, s.sp, 0x1234);
    ref_wr16(mem, 0x86DA, 0x0001); /* ZF=0 => would take CALL path */
    candidate_a(&s, mem, sizeof(mem));
    printf("CASE case4_zf0_blocked\n");
    check(s.halted==1, "halted");
    check(s.error_code==1, "error_code==1 blocked call");
    check_u16(s.ip, 0x235D, "ip at blocked call site");
}

int main(void) {
    run_case("case1_zf1", 0x0000,0x0000,0x0000,0xFFFF, 0x0000,0x0000,0x0000,0x0000, 1,0,1,0,0);
    run_case("case2_zf1", 0x0000,0x1234,0xFFFF,0x0000, 0x1234,0x1234,0x0000,0x1234, 1,0,1,0,0);
    run_case("case3_zf1", 0x0000,0xAAAA,0x5555,0x0000, 0xAAAA,0xAAAA,0xAAAA,0xAAAA, 0,1,1,0,0);
    test_case4_blocked();
    if (g_fail==0) { printf("ALL TESTS PASS\n"); return 0; }
    printf("FAILURES=%d\n", g_fail); return 1;
}


