#include <stdint.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include "guest_rt.h"
void cand_regs(GuestState* s, uint8_t* mem, size_t mem_len);
static int g_fail=0;
static void check(int c,const char*m){ if(!c){ printf("FAIL: %s\n",m); g_fail++; } }
int main(void){
 size_t MEM=GUEST_MEM_MIN_SIZE; uint8_t*mem=(uint8_t*)calloc(1,MEM); GuestState s; guest_reset(&s);
 s.ds=0x1000; s.ss=0x0000; s.sp=0xFFFE; s.ax=0x1111; s.bx=0x2222; s.cx=0x3333; s.dx=0x4444;
 guest_write16(mem,MEM,s.ss,s.sp,0xBEEF);
 guest_write16(mem,MEM,s.ds,0x00AA,0xCAFE);
 cand_regs(&s,mem,MEM);
 uint16_t v=0; guest_read16(mem,MEM,s.ds,0x00AC,&v);
 check(s.halted==1,"halted"); check(s.error_code==0,"err");
 check(s.ip==0xBEEF,"ip"); check(s.ax==0xCAFE,"ax"); check(s.bx==0xCAFE,"bx"); check(s.cx==0xCAFE,"cx"); check(s.dx==0x0201,"dx"); check(v==0xCAFE,"mem");
 free(mem);
 if(g_fail){ printf("REGS_FAIL %d\n",g_fail); return 1; }
 printf("REGS_PASS\n"); return 0;
}
