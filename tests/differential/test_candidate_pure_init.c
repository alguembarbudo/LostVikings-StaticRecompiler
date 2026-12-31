#include <stdint.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include "guest_rt.h"

void candidate_c(GuestState* s, uint8_t* mem, size_t mem_len);
void candidate_d(GuestState* s, uint8_t* mem, size_t mem_len);
void candidate_e(GuestState* s, uint8_t* mem, size_t mem_len);
void candidate_f(GuestState* s, uint8_t* mem, size_t mem_len);
void candidate_g(GuestState* s, uint8_t* mem, size_t mem_len);
void candidate_h(GuestState* s, uint8_t* mem, size_t mem_len);
void candidate_i(GuestState* s, uint8_t* mem, size_t mem_len);
void candidate_j(GuestState* s, uint8_t* mem, size_t mem_len);
void candidate_k(GuestState* s, uint8_t* mem, size_t mem_len);

static int g_fail = 0;
static void check(int cond, const char* msg) { if (!cond) { printf("FAIL: %s\n", msg); g_fail++; } }
static void check_u16(uint16_t got, uint16_t exp, const char* msg) { if (got != exp) { printf("FAIL: %s got=0x%04X exp=0x%04X\n", msg, got, exp); g_fail++; } }
static void check_u8(uint8_t got, uint8_t exp, const char* msg) { if (got != exp) { printf("FAIL: %s got=0x%02X exp=0x%02X\n", msg, got, exp); g_fail++; } }

static void run_c(void) {
    size_t MEM=GUEST_MEM_MIN_SIZE; uint8_t *mem=(uint8_t*)calloc(1,MEM); uint8_t *refm=(uint8_t*)calloc(1,MEM);
    GuestState s,r; guest_reset(&s); guest_reset(&r); s.ds=0x1000; s.ss=0x2000; s.sp=0x0100; r=s;
    guest_write16(mem,MEM,s.ss,s.sp,0xBEEF); guest_write16(refm,MEM,r.ss,r.sp,0xBEEF);
    candidate_c(&s,mem,MEM);
    /* reference */
    { struct {uint16_t a,v;} w[]={{0x0310,0x0053},{0x0312,0x0054},{0x0314,0x0052},{0x0316,0x0054},{0x927C,0x0800},{0x9282,0x0200},{0x9286,0x0100},{0x9284,0x0400},{0x928C,0x0400},{0x9226,0x0020},{0x927A,0x0020},{0x9290,0x0010},{0x927E,0x0010},{0x91EE,0x1000},{0x921E,0x1000},{0x9260,0x2000},{0x920A,0x2000},{0x922A,0x0080},{0x922E,0x8000},{0x925E,0x8000},{0x9224,0x8000},{0x9288,0x8000},{0x9210,0x0040},{0x922C,0x4000}};
      for(int i=0;i<24;i++) { guest_write16(refm,MEM,r.ds,w[i].a,w[i].v); }
      r.sp=(uint16_t)(r.sp+2); r.ip=0xBEEF; r.halted=1; r.error_code=0; }
    printf("CASE candidate_c\n");
    check(s.halted==1 && s.error_code==0,"c halted/err");
    check_u16(s.ip,0xBEEF,"c ip"); check_u16(s.sp,0x0102,"c sp");
    check(memcmp(mem,refm,MEM)==0,"c mem diff");
    check(s.ax==r.ax && s.zf==r.zf && s.sf==r.sf && s.cf==r.cf && s.of==r.of, "c state");
    free(mem); free(refm);
}

static void run_d(void) {
    size_t MEM=GUEST_MEM_MIN_SIZE; uint8_t *mem=(uint8_t*)calloc(1,MEM);
    GuestState s; guest_reset(&s); s.ds=0x0100; s.ss=0x0200; s.sp=0xFFFE; s.ax=0xAAAA; s.zf=1; s.cf=1;
    guest_write16(mem,MEM,s.ss,s.sp,0x1111);
    /* poison */
    for(int a=0x342;a<=0x349;a++) mem[(((uint32_t)s.ds<<4)+a)&0xFFFFF]=0xCC;
    candidate_d(&s,mem,MEM);
    printf("CASE candidate_d\n");
    check(s.halted==1 && s.error_code==0,"d halted");
    check_u16(s.ip,0x1111,"d ip"); check_u16(s.sp,0x0000,"d sp");
    check_u16(s.ax,0xAAAA,"d ax preserved"); check(s.zf==1 && s.cf==1,"d flags preserved");
    for(int a=0x342;a<=0x347;a++){ uint8_t v=0xFF; guest_read8(mem,MEM,s.ds,(uint16_t)a,&v); check_u8(v,0,"d byte"); }
    { uint16_t v; guest_read16(mem,MEM,s.ds,0x0348,&v); check_u16(v,0,"d word"); }
    free(mem);
}

static void run_e(void) {
    size_t MEM=GUEST_MEM_MIN_SIZE; uint8_t *mem=(uint8_t*)calloc(1,MEM);
    GuestState s; guest_reset(&s); s.ds=0x0F00; s.ss=0x0000; s.sp=0x8000;
    guest_write16(mem,MEM,s.ss,s.sp,0x2222);
    candidate_e(&s,mem,MEM);
    printf("CASE candidate_e\n");
    check(s.halted==1 && s.error_code==0,"e halted"); check_u16(s.ip,0x2222,"e ip");
    { uint16_t v; guest_read16(mem,MEM,s.ds,0x0423,&v); check_u16(v,6,"e 423"); }
    { uint16_t v; guest_read16(mem,MEM,s.ds,0x0425,&v); check_u16(v,6,"e 425"); }
    { uint16_t v; guest_read16(mem,MEM,s.ds,0x0427,&v); check_u16(v,6,"e 427"); }
    { uint16_t v; guest_read16(mem,MEM,s.ds,0x0429,&v); check_u16(v,0,"e 429"); }
    { uint16_t v; guest_read16(mem,MEM,s.ds,0x042B,&v); check_u16(v,0,"e 42B"); }
    { uint16_t v; guest_read16(mem,MEM,s.ds,0x042D,&v); check_u16(v,0,"e 42D"); }
    free(mem);
}

static void run_f(void) {
    size_t MEM=GUEST_MEM_MIN_SIZE; uint8_t *mem=(uint8_t*)calloc(1,MEM);
    GuestState s; guest_reset(&s); s.ds=0x1234; s.ss=0x5678; s.sp=0x00FE;
    guest_write16(mem,MEM,s.ss,s.sp,0x3333);
    candidate_f(&s,mem,MEM);
    printf("CASE candidate_f\n");
    check(s.halted==1 && s.error_code==0,"f halted"); check_u16(s.ip,0x3333,"f ip");
    { uint16_t v; guest_read16(mem,MEM,s.ds,0x0435,&v); check_u16(v,0xFFFF,"f 435"); }
    { uint16_t v; guest_read16(mem,MEM,s.ds,0x0437,&v); check_u16(v,0xFFFF,"f 437"); }
    { uint16_t v; guest_read16(mem,MEM,s.ds,0x0439,&v); check_u16(v,0xFFFF,"f 439"); }
    free(mem);
}

static void run_g(void) {
    size_t MEM=GUEST_MEM_MIN_SIZE; uint8_t *mem=(uint8_t*)calloc(1,MEM);
    GuestState s; guest_reset(&s); s.ds=0x00A0; s.ss=0x00B0; s.sp=0x0020; s.ax=0x5AA5; s.zf=1; s.sf=0; s.pf=1;
    guest_write16(mem,MEM,s.ss,s.sp,0x4444);
    candidate_g(&s,mem,MEM);
    printf("CASE candidate_g\n");
    check(s.halted==1 && s.error_code==0,"g halted"); check_u16(s.ip,0x4444,"g ip");
    check_u16(s.ax,0x5AA5,"g ax preserved"); check(s.zf==1,"g zf preserved");
    { uint16_t v; guest_read16(mem,MEM,s.ds,0x15B1,&v); check_u16(v,0x5AA5,"g stored ax"); }
    { uint16_t v; guest_read16(mem,MEM,s.ds,0x033C,&v); check_u16(v,0x0006,"g 33C"); }
    { uint16_t v; guest_read16(mem,MEM,s.ds,0x03C4,&v); check_u16(v,0xFFFF,"g 3C4"); }
    free(mem);
}

static void run_h(void) {
    size_t MEM=GUEST_MEM_MIN_SIZE; uint8_t *mem=(uint8_t*)calloc(1,MEM);
    GuestState s; guest_reset(&s); s.ds=0x0200; s.ss=0x0300; s.sp=0x00FE; s.ax=0xDEAD;
    guest_write16(mem,MEM,s.ss,s.sp,0x5555);
    guest_write16(mem,MEM,s.ds,0x0423,0x1111); guest_write16(mem,MEM,s.ds,0x0425,0x2222); guest_write16(mem,MEM,s.ds,0x0427,0x3333);
    candidate_h(&s,mem,MEM);
    printf("CASE candidate_h\n");
    check(s.halted==1 && s.error_code==0,"h halted"); check_u16(s.ip,0x5555,"h ip");
    { uint16_t v; guest_read16(mem,MEM,s.ds,0x15AD,&v); check_u16(v,0x1111,"h 15AD"); }
    { uint16_t v; guest_read16(mem,MEM,s.ds,0x15AF,&v); check_u16(v,0x2222,"h 15AF"); }
    { uint16_t v; guest_read16(mem,MEM,s.ds,0x15B1,&v); check_u16(v,0x3333,"h 15B1"); }
    { uint16_t v; guest_read16(mem,MEM,s.ds,0x033C,&v); check_u16(v,0x0006,"h 33C"); }
    { uint16_t v; guest_read16(mem,MEM,s.ds,0x03C4,&v); check_u16(v,0xFFFF,"h 3C4"); }
    check_u16(s.ax,0x3333,"h ax last load");
    free(mem);
}
static void run_i(void) {
    size_t MEM=GUEST_MEM_MIN_SIZE; uint8_t *mem=(uint8_t*)calloc(1,MEM);
    GuestState s; guest_reset(&s); s.ds=0x0000; s.ss=0x1000; s.sp=0x0020;
    guest_write16(mem,MEM,s.ss,s.sp,0x6666);
    guest_write16(mem,MEM,s.ds,0x0044,0x00AA); guest_write16(mem,MEM,s.ds,0x0046,0x00BB);
    guest_write16(mem,MEM,s.ds,0x257F,0xCCDD); guest_write16(mem,MEM,s.ds,0x2581,0xEEFF);
    candidate_i(&s,mem,MEM);
    printf("CASE candidate_i\n");
    check(s.halted==1 && s.error_code==0,"i halted"); check_u16(s.ip,0x6666,"i ip");
    { uint16_t v; guest_read16(mem,MEM,s.ds,0xA39C,&v); check_u16(v,0x0001,"i A39C"); }
    { uint16_t v; guest_read16(mem,MEM,s.ds,0x257B,&v); check_u16(v,0x00AA,"i 257B"); }
    { uint16_t v; guest_read16(mem,MEM,s.ds,0x257D,&v); check_u16(v,0x00BB,"i 257D"); }
    { uint16_t v; guest_read16(mem,MEM,s.ds,0x92EF,&v); check_u16(v,0xCCDD,"i 92EF"); }
    { uint16_t v; guest_read16(mem,MEM,s.ds,0x92F1,&v); check_u16(v,0xEEFF,"i 92F1"); }
    free(mem);
}
static void run_j(void) {
    size_t MEM=GUEST_MEM_MIN_SIZE; uint8_t *mem=(uint8_t*)calloc(1,MEM);
    GuestState s; guest_reset(&s); s.ds=0x00F0; s.ss=0x00E0; s.sp=0x1234;
    guest_write16(mem,MEM,s.ss,s.sp,0x7777);
    guest_write16(mem,MEM,s.ds,0x042D,0xB00B); guest_write16(mem,MEM,s.ds,0x15B1,0xCAFE);
    candidate_j(&s,mem,MEM);
    printf("CASE candidate_j\n");
    check(s.halted==1 && s.error_code==0,"j halted"); check_u16(s.ip,0x7777,"j ip");
    { uint16_t v; guest_read16(mem,MEM,s.ds,0x0433,&v); check_u16(v,0xB00B,"j 433"); }
    { uint16_t v; guest_read16(mem,MEM,s.ds,0x0427,&v); check_u16(v,0xCAFE,"j 427"); }
    free(mem);
}
static void run_k(void) {
    size_t MEM=GUEST_MEM_MIN_SIZE; uint8_t *mem=(uint8_t*)calloc(1,MEM);
    GuestState s; guest_reset(&s); s.ds=0x0500; s.ss=0x0600; s.sp=0xFFFE;
    guest_write16(mem,MEM,s.ss,s.sp,0x8888);
    guest_write16(mem,MEM,s.ds,0x03B6,0x1357);
    candidate_k(&s,mem,MEM);
    printf("CASE candidate_k\n");
    check(s.halted==1 && s.error_code==0,"k halted"); check_u16(s.ip,0x8888,"k ip");
    { uint16_t v; guest_read16(mem,MEM,s.ds,0x03D0,&v); check_u16(v,0x1357,"k 3D0"); }
    { uint16_t v; guest_read16(mem,MEM,s.ds,0x03CE,&v); check_u16(v,0x0001,"k 3CE"); }
    free(mem);
}

int main(void) {
    run_c(); run_d(); run_e(); run_f(); run_g(); run_h(); run_i(); run_j(); run_k();
    if (g_fail) { printf("PURE_INIT_FAIL count=%d\n", g_fail); return 1; }
    printf("PURE_INIT_PASS\n");
    return 0;
}
