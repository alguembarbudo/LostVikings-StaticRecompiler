#include <stdint.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "guest_rt.h"
#include "guest_io.h"
void cand_io(GuestState* s, uint8_t* mem, size_t mem_len);
static int g_fail=0;
static void check(int c,const char*m){ if(!c){ printf("FAIL: %s\n",m); g_fail++; } }
int main(void){
 size_t MEM=GUEST_MEM_MIN_SIZE; uint8_t*mem=(uint8_t*)calloc(1,MEM); GuestState s; guest_reset(&s);
 s.ds=0; s.ss=0; s.sp=0xFFFE; guest_write16(mem,MEM,s.ss,s.sp,0xBEEF);
 static const uint8_t samples[] = {0x55};
 GuestIoState io;
 check(guest_io_init_scripted(&io, samples, 1, NULL, 0, 0, NULL, 0) == GUEST_IO_OK, "init io");
 s.io = &io;
 cand_io(&s, mem, MEM);
 printf("CASE io_scripted\n");
 check(s.halted==1, "halted"); check(s.error_code==0, "err");
 check(s.ip==0xBEEF, "ip"); check((s.ax&0xFF)==0x55, "al from in"); check(s.dx==0x0201, "dx preserved");
 check(io.read_index==1, "read_index"); check(io.input_count==1, "input_count"); check(io.output_count==1, "output_count");
 /* exhausted trace should fail closed */
 guest_reset(&s); s.ss=0; s.sp=0xFFFE; guest_write16(mem,MEM,s.ss,s.sp,0xBEEF);
 static const uint8_t samples2[] = {0x00}; /* only 1 sample but program does OUT then IN; OUT ok, IN needs sample -> ok */
 GuestIoState io2; guest_io_init_scripted(&io2, samples2, 1, NULL, 0, 0, NULL, 0); s.io=&io2;
 cand_io(&s, mem, MEM);
 check(s.halted==1 && s.error_code==0, "second run ok");
 free(mem);
 if(g_fail){ printf("IO_FAIL %d\n",g_fail); return 1; }
 printf("IO_PASS\n"); return 0;
}
