#ifndef GUEST_IO_H
#define GUEST_IO_H

#include <stddef.h>
#include <stdint.h>
#include <string.h>

#define GUEST_IO_GAMEPORT_201 0x0201u

typedef enum {
    GUEST_IO_OK = 0,
    GUEST_IO_ERR_INVALID_ARGUMENT,
    GUEST_IO_ERR_UNSUPPORTED_PORT,
    GUEST_IO_ERR_READ_EXHAUSTED,
    GUEST_IO_ERR_UNEXPECTED_EVENT,
    GUEST_IO_ERR_EVENT_MISMATCH,
    GUEST_IO_ERR_EVENT_LOG_FULL,
    GUEST_IO_ERR_INCOMPLETE_SCRIPT
} GuestIoStatus;

typedef enum {
    GUEST_IO_EVENT_IN = 1,
    GUEST_IO_EVENT_OUT = 2
} GuestIoEventKind;

typedef struct {
    uint16_t port;
    uint8_t value;
    uint8_t kind;
} GuestIoEvent;

/*
 * Caller-owned scripted trace. No allocation, wall clock, host port access,
 * or assumed analog RC timing is performed by this component.
 */
typedef struct GuestIoState {
    const uint8_t *read_samples;
    size_t read_sample_count;
    size_t read_index;

    const GuestIoEvent *expected_events;
    size_t expected_event_count;
    size_t expected_event_index;
    uint8_t verify_events;

    GuestIoEvent *event_log;
    size_t event_log_capacity;
    size_t event_log_count;

    size_t input_count;
    size_t output_count;
    GuestIoStatus status;
} GuestIoState;

static inline GuestIoStatus guest_io_fail(GuestIoState *io, GuestIoStatus status) {
    if (io && io->status == GUEST_IO_OK) io->status = status;
    return io ? io->status : GUEST_IO_ERR_INVALID_ARGUMENT;
}

static inline GuestIoStatus guest_io_init_scripted(
    GuestIoState *io,
    const uint8_t *read_samples, size_t read_sample_count,
    const GuestIoEvent *expected_events, size_t expected_event_count,
    int verify_events,
    GuestIoEvent *event_log, size_t event_log_capacity) {
    if (!io) return GUEST_IO_ERR_INVALID_ARGUMENT;
    memset(io, 0, sizeof(*io));
    if ((read_sample_count != 0 && read_samples == NULL) ||
        (expected_event_count != 0 && expected_events == NULL) ||
        (event_log_capacity != 0 && event_log == NULL) ||
        (verify_events != 0 && verify_events != 1)) {
        io->status = GUEST_IO_ERR_INVALID_ARGUMENT;
        return io->status;
    }
    io->read_samples = read_samples;
    io->read_sample_count = read_sample_count;
    io->expected_events = expected_events;
    io->expected_event_count = expected_event_count;
    io->verify_events = (uint8_t)verify_events;
    io->event_log = event_log;
    io->event_log_capacity = event_log_capacity;
    io->status = GUEST_IO_OK;
    return GUEST_IO_OK;
}

static inline GuestIoStatus guest_io_record_event(GuestIoState *io,
                                                   GuestIoEvent event) {
    if (!io) return GUEST_IO_ERR_INVALID_ARGUMENT;
    if (io->status != GUEST_IO_OK) return io->status;

    if (io->verify_events) {
        const GuestIoEvent *expected;
        if (io->expected_event_index >= io->expected_event_count)
            return guest_io_fail(io, GUEST_IO_ERR_UNEXPECTED_EVENT);
        expected = &io->expected_events[io->expected_event_index];
        if (expected->kind != event.kind || expected->port != event.port ||
            expected->value != event.value)
            return guest_io_fail(io, GUEST_IO_ERR_EVENT_MISMATCH);
    }

    if (io->event_log_capacity != 0 &&
        io->event_log_count >= io->event_log_capacity)
        return guest_io_fail(io, GUEST_IO_ERR_EVENT_LOG_FULL);

    if (io->verify_events) io->expected_event_index++;
    if (io->event_log_capacity != 0)
        io->event_log[io->event_log_count++] = event;
    return GUEST_IO_OK;
}

/* Consume exactly one scripted sample for IN AL,DX / IN AL,imm8. */
static inline GuestIoStatus guest_io_in8(GuestIoState *io, uint16_t port,
                                         uint8_t *out_value) {
    uint8_t value;
    GuestIoEvent event;
    GuestIoStatus status;
    if (!io) return GUEST_IO_ERR_INVALID_ARGUMENT;
    if (io->status != GUEST_IO_OK) return io->status;
    if (!out_value) return guest_io_fail(io, GUEST_IO_ERR_INVALID_ARGUMENT);
    if (port != GUEST_IO_GAMEPORT_201)
        return guest_io_fail(io, GUEST_IO_ERR_UNSUPPORTED_PORT);
    if (io->read_index >= io->read_sample_count)
        return guest_io_fail(io, GUEST_IO_ERR_READ_EXHAUSTED);

    value = io->read_samples[io->read_index];
    event.port = port;
    event.value = value;
    event.kind = GUEST_IO_EVENT_IN;
    status = guest_io_record_event(io, event);
    if (status != GUEST_IO_OK) return status;

    io->read_index++;
    io->input_count++;
    *out_value = value;
    return GUEST_IO_OK;
}

/* Record OUT DX,AL; this profile does not guess latch/timer behavior. */
static inline GuestIoStatus guest_io_out8(GuestIoState *io, uint16_t port,
                                          uint8_t value) {
    GuestIoEvent event;
    GuestIoStatus status;
    if (!io) return GUEST_IO_ERR_INVALID_ARGUMENT;
    if (io->status != GUEST_IO_OK) return io->status;
    if (port != GUEST_IO_GAMEPORT_201)
        return guest_io_fail(io, GUEST_IO_ERR_UNSUPPORTED_PORT);

    event.port = port;
    event.value = value;
    event.kind = GUEST_IO_EVENT_OUT;
    status = guest_io_record_event(io, event);
    if (status != GUEST_IO_OK) return status;
    io->output_count++;
    return GUEST_IO_OK;
}

/* Require every supplied input sample and expected event to be consumed. */
static inline GuestIoStatus guest_io_script_complete(GuestIoState *io) {
    if (!io) return GUEST_IO_ERR_INVALID_ARGUMENT;
    if (io->status != GUEST_IO_OK) return io->status;
    if (io->read_index != io->read_sample_count ||
        (io->verify_events && io->expected_event_index != io->expected_event_count))
        return guest_io_fail(io, GUEST_IO_ERR_INCOMPLETE_SCRIPT);
    return GUEST_IO_OK;
}

#endif
