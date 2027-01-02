#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "guest_rt.h"
#include "guest_io.h"
#include "guest_irq.h"

static void test_scripted_port_trace(void) {
    static const uint8_t samples[] = {0xFE, 0xA5};
    static const GuestIoEvent expected[] = {
        {GUEST_IO_GAMEPORT_201, 0xFE, GUEST_IO_EVENT_IN},
        {GUEST_IO_GAMEPORT_201, 0x00, GUEST_IO_EVENT_OUT},
        {GUEST_IO_GAMEPORT_201, 0xA5, GUEST_IO_EVENT_IN}
    };
    GuestIoEvent log[3];
    GuestIoState io;
    uint8_t value = 0;

    assert(guest_io_init_scripted(&io, samples, 2, expected, 3, 1, log, 3) == GUEST_IO_OK);
    assert(guest_io_in8(&io, GUEST_IO_GAMEPORT_201, &value) == GUEST_IO_OK);
    assert(value == 0xFE);
    assert(guest_io_out8(&io, GUEST_IO_GAMEPORT_201, 0x00) == GUEST_IO_OK);
    assert(guest_io_in8(&io, GUEST_IO_GAMEPORT_201, &value) == GUEST_IO_OK);
    assert(value == 0xA5);
    assert(guest_io_script_complete(&io) == GUEST_IO_OK);
    assert(io.input_count == 2 && io.output_count == 1);
    assert(io.read_index == 2 && io.expected_event_index == 3);
    assert(io.event_log_count == 3);
    assert(memcmp(log, expected, sizeof(expected)) == 0);
}

static void test_invalid_configuration(void) {
    GuestIoState io;
    assert(guest_io_init_scripted(&io, NULL, 1, NULL, 0, 0, NULL, 0) ==
           GUEST_IO_ERR_INVALID_ARGUMENT);
    assert(io.status == GUEST_IO_ERR_INVALID_ARGUMENT);
    assert(guest_io_init_scripted(NULL, NULL, 0, NULL, 0, 0, NULL, 0) ==
           GUEST_IO_ERR_INVALID_ARGUMENT);
}

static void test_unsupported_port_is_fail_closed(void) {
    static const uint8_t samples[] = {0x12};
    GuestIoState io;
    uint8_t value = 0xCC;
    assert(guest_io_init_scripted(&io, samples, 1, NULL, 0, 0, NULL, 0) == GUEST_IO_OK);
    assert(guest_io_in8(&io, 0x0200, &value) == GUEST_IO_ERR_UNSUPPORTED_PORT);
    assert(io.read_index == 0 && io.input_count == 0 && value == 0xCC);
    assert(guest_io_in8(&io, GUEST_IO_GAMEPORT_201, &value) == GUEST_IO_ERR_UNSUPPORTED_PORT);
}

static void test_read_exhaustion_is_fail_closed(void) {
    GuestIoState io;
    uint8_t value = 0xCC;
    assert(guest_io_init_scripted(&io, NULL, 0, NULL, 0, 0, NULL, 0) == GUEST_IO_OK);
    assert(guest_io_in8(&io, GUEST_IO_GAMEPORT_201, &value) == GUEST_IO_ERR_READ_EXHAUSTED);
    assert(value == 0xCC && io.read_index == 0 && io.input_count == 0);
}

static void test_event_mismatch_does_not_consume_sample(void) {
    static const uint8_t samples[] = {0x10};
    static const GuestIoEvent expected[] = {
        {GUEST_IO_GAMEPORT_201, 0x11, GUEST_IO_EVENT_IN}
    };
    GuestIoEvent log[1];
    GuestIoState io;
    uint8_t value = 0xCC;
    assert(guest_io_init_scripted(&io, samples, 1, expected, 1, 1, log, 1) == GUEST_IO_OK);
    assert(guest_io_in8(&io, GUEST_IO_GAMEPORT_201, &value) == GUEST_IO_ERR_EVENT_MISMATCH);
    assert(value == 0xCC && io.read_index == 0 && io.event_log_count == 0);
}

static void test_output_value_mismatch_is_rejected(void) {
    static const GuestIoEvent expected[] = {
        {GUEST_IO_GAMEPORT_201, 0xFF, GUEST_IO_EVENT_OUT}
    };
    GuestIoEvent log[1];
    GuestIoState io;
    assert(guest_io_init_scripted(&io, NULL, 0, expected, 1, 1, log, 1) == GUEST_IO_OK);
    assert(guest_io_out8(&io, GUEST_IO_GAMEPORT_201, 0x00) == GUEST_IO_ERR_EVENT_MISMATCH);
    assert(io.output_count == 0 && io.expected_event_index == 0 && io.event_log_count == 0);
}

static void test_unexpected_output_and_log_overflow(void) {
    static const uint8_t samples[] = {0x11, 0x22};
    GuestIoEvent one_slot[1];
    GuestIoState io;
    uint8_t value = 0;

    assert(guest_io_init_scripted(&io, NULL, 0, NULL, 0, 1, NULL, 0) == GUEST_IO_OK);
    assert(guest_io_out8(&io, GUEST_IO_GAMEPORT_201, 0x00) == GUEST_IO_ERR_UNEXPECTED_EVENT);

    assert(guest_io_init_scripted(&io, samples, 2, NULL, 0, 0, one_slot, 1) == GUEST_IO_OK);
    assert(guest_io_in8(&io, GUEST_IO_GAMEPORT_201, &value) == GUEST_IO_OK && value == 0x11);
    assert(guest_io_in8(&io, GUEST_IO_GAMEPORT_201, &value) == GUEST_IO_ERR_EVENT_LOG_FULL);
    assert(io.read_index == 1 && io.event_log_count == 1);
}

static void test_incomplete_script(void) {
    static const uint8_t samples[] = {0x11, 0x22};
    GuestIoState io;
    uint8_t value;
    assert(guest_io_init_scripted(&io, samples, 2, NULL, 0, 0, NULL, 0) == GUEST_IO_OK);
    assert(guest_io_in8(&io, GUEST_IO_GAMEPORT_201, &value) == GUEST_IO_OK);
    assert(guest_io_script_complete(&io) == GUEST_IO_ERR_INCOMPLETE_SCRIPT);
}

static void test_cli_sti_interrupt_shadow(void) {
    GuestState state;
    guest_reset(&state);
    assert(state.iflag == 0 && state.irq_shadow == 0);
    assert(!guest_irq_maskable_allowed(&state));

    guest_irq_cli(&state);
    assert(state.iflag == 0);
    guest_irq_instruction_retired(&state);
    assert(!guest_irq_maskable_allowed(&state));

    /* 0x79FB: STI retires, then RET retires, then IRQ is eligible. */
    guest_irq_sti(&state);
    assert(state.iflag == 1 && state.irq_shadow == 2);
    guest_irq_instruction_retired(&state); /* STI itself */
    assert(state.irq_shadow == 1 && !guest_irq_maskable_allowed(&state));
    guest_irq_instruction_retired(&state); /* following RET */
    assert(state.irq_shadow == 0 && guest_irq_maskable_allowed(&state));

    /* CLI as the shadowed following instruction clears IF before IRQ eligibility. */
    guest_irq_sti(&state);
    guest_irq_instruction_retired(&state);
    guest_irq_cli(&state);
    guest_irq_instruction_retired(&state);
    assert(state.iflag == 0 && state.irq_shadow == 0);
    assert(!guest_irq_maskable_allowed(&state));
}

int main(void) {
    test_scripted_port_trace();
    test_invalid_configuration();
    test_unsupported_port_is_fail_closed();
    test_read_exhaustion_is_fail_closed();
    test_event_mismatch_does_not_consume_sample();
    test_output_value_mismatch_is_rejected();
    test_unexpected_output_and_log_overflow();
    test_incomplete_script();
    test_cli_sti_interrupt_shadow();
    puts("GUEST_IO_TESTS_PASS");
    return 0;
}
