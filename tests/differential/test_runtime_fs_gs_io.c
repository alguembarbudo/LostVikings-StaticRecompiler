#include <stdint.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include "guest_rt.h"
#include "guest_io.h"

void candidate_fs_gs_io(GuestState *s, uint8_t *mem, size_t mem_len);

static int failures;
static unsigned int int21_calls;

/* Test-owned strong hook: verify generated INT dispatch, without emulating DOS. */
int guest_int(GuestState *s, uint8_t *mem, uint32_t mem_len, uint8_t int_num) {
    (void)s;
    (void)mem;
    (void)mem_len;
    if (int_num != 0x21) return 0;
    int21_calls++;
    return 1;
}
static void check(int condition, const char *message) {
    if (!condition) {
        printf("FAIL: %s\n", message);
        failures++;
    }
}
static void check_u16(uint16_t got, uint16_t expected, const char *message) {
    if (got != expected) {
        printf("FAIL: %s got=0x%04X expected=0x%04X\n", message, got, expected);
        failures++;
    }
}

int main(void) {
    const size_t mem_len = GUEST_MEM_MIN_SIZE;
    uint8_t *mem = (uint8_t *)calloc(1, mem_len);
    GuestState s;
    GuestIoState io;
    GuestIoEvent log[8];
    const uint8_t samples[] = { 0x5A };
    const GuestIoEvent expected[] = {
        { GUEST_IO_GAMEPORT_201, 0xFF, GUEST_IO_EVENT_OUT },
        { GUEST_IO_GAMEPORT_201, 0x5A, GUEST_IO_EVENT_IN }
    };
    GuestState zeroed;

    if (!mem) {
        fprintf(stderr, "allocation failed\n");
        return 2;
    }

    guest_reset(&zeroed);
    check_u16(zeroed.fs, 0, "guest_reset clears FS");
    check_u16(zeroed.gs, 0, "guest_reset clears GS");

    guest_reset(&s);
    s.ds = 0x1000;
    s.ss = 0x2000;
    s.sp = 0x0100;
    check(guest_write16(mem, mem_len, s.ss, s.sp, 0xBEEF), "seed return address");

    check(guest_io_init_scripted(&io, samples, sizeof(samples),
                                 expected, sizeof(expected) / sizeof(expected[0]),
                                 1, log, sizeof(log) / sizeof(log[0])) == GUEST_IO_OK,
          "initialize verified 0x201 trace");
    s.io = &io;

    candidate_fs_gs_io(&s, mem, mem_len);

    printf("CASE fs_gs_segment_ops_plus_gameport_201\n");
    check(s.halted == 1, "candidate returned through RET");
    check_u16(s.error_code, 0, "no runtime error");
    check_u16(s.ip, 0xBEEF, "RET restored IP");
    check_u16(s.sp, 0x0102, "PUSH/POP and RET stack balance");
    check_u16(s.fs, 0x2000, "MOV/PUSH/POP FS");
    check_u16(s.gs, 0x3000, "MOV/PUSH/POP GS");
    check_u16(s.ax, 0x005A, "IN AL,DX updated AL");
    check_u16(s.dx, GUEST_IO_GAMEPORT_201, "DX remains port 0x201");
    check(int21_calls == 1, "generated INT 21h reached the test hook");

    {
        uint16_t value = 0;
        uint16_t override_segment;

        check(guest_read16(mem, mem_len, s.ds, 0x4000, &value),
              "read back MOV AX,FS result");
        check_u16(value, 0x2000, "MOV AX,FS value");
        check(guest_read16(mem, mem_len, s.ds, 0x4002, &value),
              "read back MOV AX,GS result");
        check_u16(value, 0x3000, "MOV AX,GS value");

        /* Exercise the same one-shot segment-selection expression emitted by ea_seg(). */
        s.seg_ovr = s.fs;
        s.seg_ovr_active = 1;
        override_segment = s.seg_ovr_active
            ? (s.seg_ovr_active = 0, s.seg_ovr) : s.ds;
        check(guest_write16(mem, mem_len, override_segment, 0x1234, 0xBEEF),
              "write through FS segment override");

        s.seg_ovr = s.gs;
        s.seg_ovr_active = 1;
        override_segment = s.seg_ovr_active
            ? (s.seg_ovr_active = 0, s.seg_ovr) : s.ds;
        check(guest_write16(mem, mem_len, override_segment, 0x1234, 0xA55A),
              "write through GS segment override");
        check(s.seg_ovr_active == 0, "segment override consumed once");

        check(guest_read16(mem, mem_len, s.fs, 0x1234, &value),
              "read back FS override address");
        check_u16(value, 0xBEEF, "FS override stored word");
        check(guest_read16(mem, mem_len, s.gs, 0x1234, &value),
              "read back GS override address");
        check_u16(value, 0xA55A, "GS override stored word");
    }

    check(io.status == GUEST_IO_OK, "scripted I/O status");
    check(io.read_index == 1 && io.input_count == 1, "one 0x201 IN consumed");
    check(io.output_count == 1, "one 0x201 OUT recorded");
    check(io.event_log_count == 2, "both 0x201 events logged");
    check(io.expected_event_index == 2, "expected event sequence consumed");
    check(guest_io_script_complete(&io) == GUEST_IO_OK, "I/O trace complete");

    free(mem);
    if (failures) {
        printf("FS_GS_IO_FAIL count=%d\n", failures);
        return 1;
    }
    printf("FS_GS_IO_PASS\n");
    return 0;
}
