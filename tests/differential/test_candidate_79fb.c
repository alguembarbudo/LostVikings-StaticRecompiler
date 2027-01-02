#include <stdint.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "guest_rt.h"
#include "guest_io.h"
void candidate_79fb(GuestState* s, uint8_t* mem, size_t mem_len);
static int g_fail=0;
static void check(int c,const char*m){ if(!c){ printf("FAIL: %s\n",m); g_fail++; } }
static void check_u16(uint16_t got,uint16_t exp,const char*m){ if(got!=exp){ printf("FAIL: %s got=0x%04X exp=0x%04X\n",m,got,exp); g_fail++; } }
static void check_u8(uint8_t got,uint8_t exp,const char*m){ if(got!=exp){ printf("FAIL: %s got=0x%02X exp=0x%02X\n",m,got,exp); g_fail++; } }

static void test_79fb_scripted_exit_path(void){
    size_t MEM=GUEST_MEM_MIN_SIZE; uint8_t*mem=(uint8_t*)calloc(1,MEM);
    GuestState s; guest_reset(&s);
    s.ds=0x1000; s.ss=0x2000; s.sp=0x0100; s.ax=0x00FF; s.cx=0xBEEF; s.bx=0xDEAD; s.dx=0x9999;
    guest_write16(mem,MEM,s.ss,s.sp,0xBEEF); /* return ip */
    guest_write16(mem,MEM,s.ds,0xA39E,5);    /* timeout budget */
    guest_write16(mem,MEM,s.ds,0xA3A2,0x1234);

    /* Script: OUT(0xFF), IN->S0, IN->S1(exit first loop), IN->S2(exit second loop) */
    static const uint8_t samples[] = { 0x00, 0xFD, 0xFE };
    GuestIoState io;
    check(guest_io_init_scripted(&io, samples, 3, NULL, 0, 0, NULL, 0) == GUEST_IO_OK, "init io");
    s.io = &io;

    candidate_79fb(&s, mem, MEM);
    printf("CASE 79fb_scripted_exit\n");
    check(s.halted==1, "halted"); check_u16(s.error_code,0,"error");
    check_u16(s.ip,0xBEEF,"ret ip");
    /* See manual trace: AX=CX(at end)=3, BX=[A3A2]=4, CX=3 */
    check_u16(s.ax,0x0003,"ax");
    check_u16(s.bx,0x0004,"bx");
    check_u16(s.cx,0x0003,"cx");
    check_u16(s.dx,0x0201,"dx");
    uint16_t stored=0; guest_read16(mem,MEM,s.ds,0xA3A2,&stored); check_u16(stored,0x0004,"A3A2 stored cx");
    check_u8(s.cf,0,"cf cleared");
    check_u8(s.zf,0,"zf from last TEST AH,0x01");
    check_u8(s.iflag,1,"iflag set by sti");
    check_u8(s.irq_shadow,0,"irq_shadow retired after sti+ret");
    check(io.read_index==3,"all reads consumed");
    check(io.input_count==3,"input count");
    check(io.output_count==1,"output count");
    check_u16(s.sp,0x0102,"sp after ret");
    free(mem);
}

static void test_79fb_timeout_jcxz(void){
    size_t MEM=GUEST_MEM_MIN_SIZE; uint8_t*mem=(uint8_t*)calloc(1,MEM);
    GuestState s; guest_reset(&s);
    s.ds=0x0000; s.ss=0; s.sp=0x200; s.ax=0x0000;
    guest_write16(mem,MEM,s.ss,s.sp,0xCAFE);
    guest_write16(mem,MEM,s.ds,0xA39E,1); /* budget 1 */
    guest_write16(mem,MEM,s.ds,0xA3A2,0x7777);
    /* OUT then IN(S0) then IN(S1=0xFF => NOT 0x00, TEST&3==0 => ZF=1), LOOPE decrements CX to 0 and branches? */
    /* CX=1: after LOOPE decrement CX becomes 0, condition requires CX!=0 so LOOPE will NOT branch; falls to JCXZ which sees CX==0 => timeout */
    static const uint8_t samples[] = { 0x00, 0xFF };
    GuestIoState io;
    check(guest_io_init_scripted(&io, samples, 2, NULL, 0, 0, NULL, 0) == GUEST_IO_OK, "init io2");
    s.io = &io;
    candidate_79fb(&s, mem, MEM);
    printf("CASE 79fb_timeout_jcxz\n");
    check(s.halted==1, "halted");
    check_u16(s.error_code,0,"error");
    check_u16(s.ip,0xCAFE,"ret ip");
    check_u8(s.cf,1,"cf set on timeout");
    check_u8(s.iflag,1,"sti executed");
    check_u8(s.irq_shadow,0,"irq shadow drained");
    check_u16(s.cx,0x0000,"cx zero");
    /* A3A2 should remain unchanged because timeout path skips store */
    uint16_t stored=0; guest_read16(mem,MEM,s.ds,0xA3A2,&stored); check_u16(stored,0x7777,"A3A2 unchanged on timeout");
    check(io.read_index==2,"reads consumed");
    check(io.output_count==1,"one out");
    free(mem);
}

int main(void){
    test_79fb_scripted_exit_path();
    test_79fb_timeout_jcxz();
    if(g_fail){ printf("79FB_FAIL %d\n",g_fail); return 1; }
    printf("79FB_PASS\n");
    return 0;
}
