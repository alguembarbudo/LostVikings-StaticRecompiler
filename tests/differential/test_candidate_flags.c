#include <stdint.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include "guest_rt.h"
#include "guest_irq.h"

void candidate_flags(GuestState* s, uint8_t* mem, size_t mem_len);

static int g_fail=0;
static void check(int c,const char*m){ if(!c){ printf("FAIL: %s\n",m); g_fail++; } }

int main(void){
    size_t MEM=GUEST_MEM_MIN_SIZE;
    uint8_t* mem=(uint8_t*)calloc(1,MEM);
    GuestState s; guest_reset(&s);
    s.ds=0; s.ss=0; s.sp=0xFFFE; s.cf=0; s.iflag=0; s.irq_shadow=0;
    guest_write16(mem,MEM,s.ss,s.sp,0x1234);
    candidate_flags(&s, mem, MEM);
    printf("CASE flags\n");
    check(s.halted==1, "halted");
    check(s.error_code==0, "err");
    check(s.cf==1, "cf set by STC");
    check(s.iflag==1, "iflag set by STI");
    check(s.irq_shadow==0, "irq shadow decremented by STI retirement + RET retirement");
    check(s.ip==0x1234, "ret ip");
    check(s.sp==0x0000, "ret sp");
    /* now test shadow behavior: STI then RET means next instruction after STI was RET */
    guest_reset(&s); s.ss=0; s.sp=0xFFFE; s.iflag=0; s.irq_shadow=0; s.cf=1;
    guest_write16(mem,MEM,s.ss,s.sp,0x5678);
    /* run again starting from state where cf was 1; CLC will clear it */
    candidate_flags(&s, mem, MEM);
    check(s.cf==1, "cf ends 1 after CLC then STC");
    check(guest_irq_maskable_allowed(&s)==1, "maskable allowed after shadow drained");
    free(mem);
    if(g_fail){ printf("FLAGS_FAIL %d\n",g_fail); return 1; }
    printf("FLAGS_PASS\n");
    return 0;
}
