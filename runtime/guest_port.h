#ifndef GUEST_PORT_H
#define GUEST_PORT_H
#include <stdint.h>
#include "guest_rt.h"
#include "guest_io.h"

/*
 * Optional port-I/O hook. Default: delegate 8-bit 0x201 to scripted guest_io when attached;
 * otherwise fail-closed. Strong symbol can override for video/PIT/keyboard/etc shims.
 * Return GUEST_IO_OK (0) on handled success, nonzero on unhandled/error.
 */
#ifndef GUEST_PORT_WEAK
#if defined(__GNUC__)
#define GUEST_PORT_WEAK __attribute__((weak))
#else
#define GUEST_PORT_WEAK
#endif
#endif

GUEST_PORT_WEAK int guest_port_in8(GuestState *s, uint16_t port, uint8_t *out_value) {
    if (s && s->io) return (int)guest_io_in8(s->io, port, out_value);
    return (int)GUEST_IO_ERR_UNSUPPORTED_PORT;
}
GUEST_PORT_WEAK int guest_port_out8(GuestState *s, uint16_t port, uint8_t value) {
    if (s && s->io) return (int)guest_io_out8(s->io, port, value);
    return (int)GUEST_IO_ERR_UNSUPPORTED_PORT;
}
GUEST_PORT_WEAK int guest_port_in16(GuestState *s, uint16_t port, uint16_t *out_value) {
    (void)s; (void)port; (void)out_value;
    return (int)GUEST_IO_ERR_UNSUPPORTED_PORT;
}
GUEST_PORT_WEAK int guest_port_out16(GuestState *s, uint16_t port, uint16_t value) {
    (void)s; (void)port; (void)value;
    return (int)GUEST_IO_ERR_UNSUPPORTED_PORT;
}
#endif
