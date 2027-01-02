#include <ctype.h>
#include <errno.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "guest_rt.h"
#include "guest_io.h"

void discovered_entry(GuestState *s, uint8_t *mem, size_t mem_len);

#define EVENT_CAPACITY 4096u
static unsigned g_int_count;

static uint16_t u16le(const uint8_t *p) {
    return (uint16_t)((uint16_t)p[0] | ((uint16_t)p[1] << 8));
}
static void put_u16le(uint8_t *p, uint16_t value) {
    p[0] = (uint8_t)value;
    p[1] = (uint8_t)(value >> 8);
}
static int parse_number(const char *text, unsigned long *out) {
    char *end = NULL;
    unsigned long value;
    errno = 0;
    value = strtoul(text, &end, 0);
    if (errno || end == text || *end != '\0') return 0;
    *out = value;
    return 1;
}
static int parse_hex_samples(const char *text, uint8_t *out, size_t cap, size_t *count) {
    int high = -1;
    size_t n = 0;
    const unsigned char *p = (const unsigned char *)text;
    if (!text || strcmp(text, "-") == 0 || *text == '\0') {
        *count = 0;
        return 1;
    }
    for (; *p; ++p) {
        int digit;
        if (isspace(*p) || *p == ',' || *p == ':' || *p == '-') continue;
        if (*p >= '0' && *p <= '9') digit = *p - '0';
        else if (*p >= 'a' && *p <= 'f') digit = *p - 'a' + 10;
        else if (*p >= 'A' && *p <= 'F') digit = *p - 'A' + 10;
        else return 0;
        if (high < 0) high = digit;
        else {
            if (n >= cap) return 0;
            out[n++] = (uint8_t)((high << 4) | digit);
            high = -1;
        }
    }
    if (high >= 0) return 0;
    *count = n;
    return 1;
}
static FILE *g_files[32];
static char g_base_dir[1024];
static unsigned g_unhandled_int[256];
static unsigned g_unhandled_port_in;
static unsigned g_unhandled_port_out;

static void set_base_dir(const char *path) {
    size_t n = strlen(path);
    if (n >= sizeof(g_base_dir)) n = sizeof(g_base_dir)-1;
    memcpy(g_base_dir, path, n); g_base_dir[n] = 0;
    for (size_t i=n; i>0; i--) {
        if (g_base_dir[i-1]=='/' || g_base_dir[i-1]=='\\') { g_base_dir[i-1]=0; return; }
    }
    g_base_dir[0]='.'; g_base_dir[1]=0;
}

static int dos_open_readonly(const char *name) {
    char p1[1536];
    snprintf(p1, sizeof(p1), "%s/%.255s", g_base_dir[0]?g_base_dir:".", name);
    FILE *f = fopen(p1, "rb");
    if (!f) f = fopen(name, "rb");
    if (!f) return -1;
    for (int i = 3; i < 32; i++) { if (!g_files[i]) { g_files[i]=f; return i; } }
    fclose(f); return -1;
}

static void apply_dos_version_env(GuestState *s) {
    const char *v = getenv("LV1_DOS_VERSION");
    unsigned major = 5, minor = 0;
    if (v && *v) {
        char *end = NULL;
        unsigned long maj = strtoul(v, &end, 10);
        unsigned long minv = 0;
        if (end != v && maj <= 255 && (*end == '.' || *end == ',')) {
            char *end2 = NULL; minv = strtoul(end + 1, &end2, 10);
            if (end2 != end + 1 && *end2 == '\0' && minv <= 255) { major = (unsigned)maj; minor = (unsigned)minv; }
            else { fprintf(stderr, "WARN: invalid LV1_DOS_VERSION='%s' (use major.minor), using default 5.0\n", v); major = 5; minor = 0; v = NULL; }
        } else if (end != v && *end == '\0' && maj <= 255) { major = (unsigned)maj; minor = 0; }
        else { fprintf(stderr, "WARN: invalid LV1_DOS_VERSION='%s' (use major.minor), using default 5.0\n", v); major = 5; minor = 0; v = NULL; }
    }
    s->ax = (uint16_t)((minor << 8) | (major & 0xFF));
    s->bx = 0; s->cx = 0; s->cf = 0;
    printf("INT21 AH=30 version => %u.%u (AX=%04X source=%s)\n", major, minor, s->ax, (v && *v) ? "LV1_DOS_VERSION" : "default");
}

static void apply_disk_info_env(GuestState *s) {
    /* Defaults are minimal stubs only. Real values should come from DOSBox measurement. */
    uint16_t ax = 0x0040, bx = 0x00FF, cx = 0x0200, dx = 0x00FF;
    const char *src = "default";
    const char *v = getenv("LV1_DISK_INFO");
    if (v && *v) {
        /* Format: AX,BX,CX,DX (hex/dec). Measured in DOSBox, not derived from game code. */
        char buf[128]; char *save = NULL; char *tok; uint16_t vals[4]; int n = 0;
        strncpy(buf, v, sizeof(buf)-1); buf[sizeof(buf)-1] = 0;
        for (tok = strtok_r(buf, ",; ", &save); tok; tok = strtok_r(NULL, ",; ", &save)) {
            char *end = NULL; unsigned long x;
            if (n >= 4) { n = -1; break; }
            errno = 0; x = strtoul(tok, &end, 0);
            if (errno || end == tok || *end != '\0' || x > 0xFFFFul) { n = -1; break; }
            vals[n++] = (uint16_t)x;
        }
        if (n == 4) { ax = vals[0]; bx = vals[1]; cx = vals[2]; dx = vals[3]; src = "LV1_DISK_INFO"; }
        else fprintf(stderr, "WARN: invalid LV1_DISK_INFO='%s' (use AX,BX,CX,DX), using default stub\n", v);
    }
    s->ax = ax; s->bx = bx; s->cx = cx; s->dx = dx; s->cf = 0;
    printf("INT21 AH=36 diskfree => AX=%04X BX=%04X CX=%04X DX=%04X (source=%s)\n", s->ax, s->bx, s->cx, s->dx, src);
}

/* Strong overrides for the weak default hooks linked from generated C. */
int guest_int(GuestState *s, uint8_t *mem, uint32_t mem_len, uint8_t int_num) {
    uint8_t ah = s ? (uint8_t)(s->ax >> 8) : 0;
    uint8_t al = s ? (uint8_t)(s->ax & 0xFF) : 0;
    g_int_count++;
    if (s && int_num == 0x21 && ah == 0x4A) {
        printf("INT21 AH=4A resize ES=%04X BX=%04X => CF=0\n", s->es, s->bx);
        s->cf = 0; s->ax = s->bx;
        return 1;
    }
    if (s && int_num == 0x21 && ah == 0x35) {
        printf("INT21 AH=35 getvec AL=%02X => 0000:0000\n", al);
        s->es = 0; s->bx = 0; return 1;
    }
    if (s && int_num == 0x21 && ah == 0x25) {
        printf("INT21 AH=25 setvec AL=%02X DS:DX=%04X:%04X => ok\n", al, s->ds, s->dx);
        return 1;
    }
    if (s && int_num == 0x21 && ah == 0x2C) {
        printf("INT21 AH=2C get time => 00:00:00.00\n");
        s->cx = 0; s->dx = 0; return 1;
    }
    if (s && int_num == 0x21 && ah == 0x3D) {
        /* Open file DS:DX=ASCIIZ. Minimal read-only host-file shim. */
        char name[260]; size_t n = 0;
        for (; n < 259; n++) { uint8_t c=0; if(!guest_read8(mem, mem_len, s->ds, (uint16_t)(s->dx + (uint16_t)n), &c) || c==0) break; name[n]=(char)c; }
        name[n]=0;
        int h = dos_open_readonly(name);
        if (h < 0) { s->cf=1; s->ax=2; printf("INT21 AH=3D open '%s' => FAIL\n", name); }
        else { s->cf=0; s->ax=(uint16_t)h; printf("INT21 AH=3D open '%s' => handle %d\n", name, h); }
        return 1;
    }
    if (s && int_num == 0x21 && ah == 0x3E) {
        int h = s->bx;
        if (h>=0 && h<32 && g_files[h]) { fclose(g_files[h]); g_files[h]=NULL; s->cf=0; s->ax=0; printf("INT21 AH=3E close %d => ok\n", h); }
        else { s->cf=1; s->ax=6; printf("INT21 AH=3E close %d => FAIL\n", h); }
        return 1;
    }
    if (s && int_num == 0x21 && ah == 0x3F) {
        int h=s->bx; uint16_t count=s->cx; uint16_t dst=s->dx; uint16_t done=0;
        if (h<0||h>=32||!g_files[h]) { s->cf=1; s->ax=6; printf("INT21 AH=3F read h=%d => FAIL\n", h); return 1; }
        for (uint16_t i=0;i<count;i++) { int c=fgetc(g_files[h]); if(c==EOF) break; if(!guest_write8(mem,mem_len,s->ds,(uint16_t)(dst+i),(uint8_t)c)){ s->cf=1; s->ax=5; return 1; } done++; }
        s->cf=0; s->ax=done;
        printf("INT21 AH=3F read h=%d count=%u => %u bytes (dst=%04X:%04X)\n", h, (unsigned)count, (unsigned)done, s->ds, dst);
        for (uint16_t i=0;i<done && i<16;i++) { uint8_t b=0; guest_read8(mem,mem_len,s->ds,(uint16_t)(dst+i),&b); printf(" %02X", b); }
        if (done) printf("\n");
        return 1;
    }
    if (s && int_num == 0x21 && ah == 0x42) {
        int h=s->bx; long off = ((long)s->cx<<16) | s->dx; int wh = (al==0)?SEEK_SET:(al==1)?SEEK_CUR:SEEK_END;
        if (h<0||h>=32||!g_files[h]||fseek(g_files[h],off,wh)!=0) { s->cf=1; s->ax=1; printf("INT21 AH=42 seek h=%d off=%ld wh=%d => FAIL\n", h, off, al); return 1; }
        long pos=ftell(g_files[h]); s->dx=(uint16_t)((pos>>16)&0xFFFF); s->ax=(uint16_t)(pos&0xFFFF); s->cf=0;
        printf("INT21 AH=42 seek h=%d off=%ld wh=%d => %ld\n", h, off, al, pos);
        return 1;
    }
    if (s && int_num == 0x21 && ah == 0x36) {
        uint8_t dl_in = (uint8_t)(s->dx & 0xFF);
        printf("INT21 AH=36 diskfree DL=%02X (request)\n", (unsigned)dl_in);
        apply_disk_info_env(s);
        return 1;
    }
    if (s && int_num == 0x21 && ah == 0x30) {
        apply_dos_version_env(s);
        return 1;
    }
    if (s && int_num == 0x21 && ah == 0x09) {
        char buf[128]; size_t n=0;
        for(; n<127; n++){ uint8_t c=0; if(!guest_read8(mem,mem_len,s->ds,(uint16_t)(s->dx+(uint16_t)n),&c) || c=='$') break; buf[n]=(char)(c>=32&&c<127?c:'.'); }
        buf[n]=0;
        printf("INT21 AH=09 print DS:DX=%04X:%04X \"%s\"\n", s->ds, s->dx, buf);
        s->cf=0; s->ax=0x0924; return 1;
    }
    if (s && int_num == 0x21 && (ah == 0x4C || ah == 0x00)) {
        printf("INT21 AH=%02X terminate AL=%02X => clean exit shim\n", ah, al);
        s->halted = 1; s->error_code = 0; s->cf = 0;
        return 1;
    }
    if (s && int_num == 0x10) {
        printf("INT10 AX=%04X => ack\n", s->ax);
        if (ah == 0x0F) { s->ax = 0x5003; s->bx &= 0x00FF; } /* 80 cols, mode 3 */
        s->cf = 0; return 1;
    }
    if (s && int_num == 0x16 && ah == 0x01) { s->zf = 1; return 1; } /* no key */
    if (s && int_num == 0x1A && ah == 0x00) {
        static uint32_t tick; tick++;
        s->cx = (uint16_t)(tick >> 16); s->dx = (uint16_t)tick;
        s->ax &= 0xFF00; return 1;
    }
    if (s && int_num == 0x33 && s->ax == 0x0000) { s->bx = 0; return 1; } /* no mouse */
    if (s && (int_num == 0x16 || int_num == 0x1A || int_num == 0x33)) {
        printf("INT%02X AX=%04X => ack\n", int_num, s->ax);
        s->cf = 0; s->ax = 0; s->dx = 0; s->bx = 0; s->cx = 0; return 1;
    }
    g_unhandled_int[int_num]++;
    printf("INT num=0x%02X AH=%02X ip=0x%04X ax=0x%04X ds=0x%04X count=%u unhandled\n",
           int_num, ah, s ? s->ip : 0, s ? s->ax : 0, s ? s->ds : 0, g_int_count);
    fflush(stdout);
    return 0; /* Explicitly fail-closed; do not guess DOS/BIOS semantics. */
}

int guest_port_in8(GuestState *s, uint16_t port, uint8_t *out_value) {
    /* Prefer scripted 0x201 when attached (differential tests). */
    if (s && s->io && port == 0x0201) {
        int rc = (int)guest_io_in8(s->io, port, out_value);
        printf("PORT IN8 port=0x%04X value=0x%02X status=%d ip=0x%04X\n", port, (out_value && rc==GUEST_IO_OK)?*out_value:0, rc, s->ip);
        fflush(stdout); return rc;
    }
    if(out_value) *out_value = 0x00;
    if (port == 0x3DA) { static uint8_t t=0; if(out_value) *out_value = (t++ & 8) ? 8 : 0; return 0; }
    if ((port >= 0x3C0 && port <= 0x3DF) || (port >= 0x3B0 && port <= 0x3BF)) return 0;
    if (port == 0x21 || port == 0xA1 || port == 0x20 || port == 0xA0) return 0;
    if (port == 0x60 || port == 0x64 || port == 0x61) return 0;
    if (port == 0x40 || port == 0x41 || port == 0x42 || port == 0x43) return 0;
    g_unhandled_port_in++;
    printf("PORT IN8 port=0x%04X => UNHANDLED ip=0x%04X\n", port, s ? s->ip : 0);
    fflush(stdout);
    return (int)GUEST_IO_ERR_UNSUPPORTED_PORT;
}
int guest_port_out8(GuestState *s, uint16_t port, uint8_t value) {
    if (s && s->io && port == 0x0201) {
        int rc = (int)guest_io_out8(s->io, port, value);
        printf("PORT OUT8 port=0x%04X value=0x%02X status=%d ip=0x%04X\n", port, value, rc, s->ip);
        fflush(stdout); return rc;
    }
    if ((port >= 0x3C0 && port <= 0x3DF) || (port >= 0x3B0 && port <= 0x3BF)) return 0; /* VGA */
    if (port == 0x43 || port == 0x40 || port == 0x41 || port == 0x42) return 0; /* PIT */
    if (port == 0x20 || port == 0x21 || port == 0xA0 || port == 0xA1) return 0; /* PIC */
    if (port == 0x61) return 0; /* PC speaker */
    g_unhandled_port_out++;
    printf("PORT OUT8 port=0x%04X value=0x%02X => UNHANDLED ip=0x%04X\n", port, value, s ? s->ip : 0);
    fflush(stdout);
    return (int)GUEST_IO_ERR_UNSUPPORTED_PORT;
}
int main(int argc, char **argv) {
    const size_t mem_len = GUEST_MEM_MIN_SIZE;
    unsigned long load_segment_ul = 0x1000;
    const char *exe_path;
    const char *io_text = "-";
    FILE *file = NULL;
    uint8_t *file_bytes = NULL;
    uint8_t *mem = NULL;
    uint8_t samples[4096];
    size_t sample_count = 0;
    long file_size;
    size_t header_size;
    size_t image_size;
    uint16_t reloc_count, reloc_table_off;
    uint16_t mz_cs, mz_ip, mz_ss, mz_sp;
    uint32_t load_phys;
    uint32_t entry_linear;
    uint32_t psp_phys;
    GuestIoState io;
    GuestIoEvent event_log[EVENT_CAPACITY];
    GuestState s;
    unsigned i;
    int result = 2;

    if (argc < 2 || argc > 4) {
        fprintf(stderr, "usage: %s <VIKINGS.EXE> [load-segment] [io201-hex|-]\n", argv[0]);
        return 2;
    }
    exe_path = argv[1];
    set_base_dir(exe_path);
    if (argc >= 3 && !parse_number(argv[2], &load_segment_ul)) {
        fprintf(stderr, "invalid load segment: %s\n", argv[2]);
        return 2;
    }
    if (argc >= 4) io_text = argv[3];
    if (load_segment_ul < 0x10 || load_segment_ul > 0xE000) {
        fprintf(stderr, "load segment outside safe real-mode range: 0x%lX\n", load_segment_ul);
        return 2;
    }
    if (!parse_hex_samples(io_text, samples, sizeof(samples), &sample_count)) {
        fprintf(stderr, "invalid 0x201 sample list (use even hex digits, commas/spaces, or '-'): %s\n", io_text);
        return 2;
    }

    file = fopen(exe_path, "rb");
    if (!file || fseek(file, 0, SEEK_END) != 0 || (file_size = ftell(file)) < 0 ||
        fseek(file, 0, SEEK_SET) != 0) {
        fprintf(stderr, "cannot open/read EXE: %s\n", exe_path);
        if (file) fclose(file);
        return 2;
    }
    if ((unsigned long)file_size < 0x1C) {
        fprintf(stderr, "file too small for MZ header\n");
        fclose(file);
        return 2;
    }
    file_bytes = (uint8_t *)malloc((size_t)file_size);
    if (!file_bytes || fread(file_bytes, 1, (size_t)file_size, file) != (size_t)file_size) {
        fprintf(stderr, "failed to read EXE\n");
        fclose(file);
        free(file_bytes);
        return 2;
    }
    fclose(file);
    file = NULL;

    if (file_bytes[0] != 'M' || file_bytes[1] != 'Z') {
        fprintf(stderr, "input is not an MZ executable\n");
        goto cleanup;
    }
    header_size = (size_t)u16le(file_bytes + 8) * 16u;
    reloc_count = u16le(file_bytes + 6);
    reloc_table_off = u16le(file_bytes + 0x18);
    mz_ip = u16le(file_bytes + 0x14);
    mz_cs = u16le(file_bytes + 0x16);
    mz_sp = u16le(file_bytes + 0x10);
    mz_ss = u16le(file_bytes + 0x0E);
    if (header_size < 0x1C || header_size > (size_t)file_size ||
        (size_t)reloc_table_off + (size_t)reloc_count * 4u > header_size) {
        fprintf(stderr, "invalid MZ header/relocation table bounds\n");
        goto cleanup;
    }
    image_size = (size_t)file_size - header_size;
    load_phys = (uint32_t)load_segment_ul << 4;
    if (load_phys > mem_len || image_size > mem_len - load_phys) {
        fprintf(stderr, "load image does not fit guest 1 MiB memory at segment 0x%04lX\n", load_segment_ul);
        goto cleanup;
    }
    if (load_segment_ul + mz_cs > 0xFFFFu || load_segment_ul + mz_ss > 0xFFFFu) {
        fprintf(stderr, "initial segment relocation overflows 16 bits\n");
        goto cleanup;
    }
    entry_linear = (uint32_t)mz_cs * 16u + mz_ip;
    if (entry_linear > 0xFFFFu) {
        fprintf(stderr, "flattened MZ entry 0x%X is outside current discovered-entry range\n", entry_linear);
        goto cleanup;
    }

    mem = (uint8_t *)calloc(1, mem_len);
    if (!mem) {
        fprintf(stderr, "guest memory allocation failed\n");
        goto cleanup;
    }
    memcpy(mem + load_phys, file_bytes + header_size, image_size);

    /* DOS MZ relocation: add the chosen load segment to each relocated word. */
    for (i = 0; i < reloc_count; ++i) {
        const uint8_t *entry = file_bytes + reloc_table_off + (size_t)i * 4u;
        uint16_t off = u16le(entry);
        uint16_t seg = u16le(entry + 2);
        uint32_t target = (uint32_t)seg * 16u + off;
        uint16_t value;
        if (target + 2u > image_size) {
            fprintf(stderr, "relocation %u target 0x%X outside load image\n", i, target);
            goto cleanup;
        }
        value = u16le(mem + load_phys + target);
        put_u16le(mem + load_phys + target, (uint16_t)(value + (uint16_t)load_segment_ul));
    }

    /* Minimal PSP signature and end-of-allocation marker for startup probes. */
    psp_phys = (uint32_t)(load_segment_ul - 0x10u) << 4;
    if (psp_phys + 4u < mem_len) {
        mem[psp_phys] = 0xCD;
        mem[psp_phys + 1u] = 0x20;
        put_u16le(mem + psp_phys + 2u, (uint16_t)(load_segment_ul + (image_size + 15u) / 16u));
    }

    guest_reset(&s);
    s.cs = (uint16_t)(load_segment_ul + mz_cs);
    s.ip = (uint16_t)entry_linear; /* Generated labels use load-image-relative linear offsets. */
    s.ss = (uint16_t)(load_segment_ul + mz_ss);
    s.sp = mz_sp;
    s.ds = (uint16_t)(load_segment_ul - 0x10u); /* DOS enters with DS=ES=PSP. */
    s.es = s.ds;

    (void)guest_io_init_scripted(&io, sample_count ? samples : NULL, sample_count,
                                 NULL, 0, 0, event_log, EVENT_CAPACITY);
    s.io = &io;

    printf("START exe=%s load_segment=0x%04lX load_phys=0x%05X image_size=0x%zX\n",
           exe_path, load_segment_ul, load_phys, image_size);
    printf("MZ cs:ip=%04X:%04X ss:sp=%04X:%04X flattened_entry=0x%04X ds=es=0x%04X\n",
           mz_cs, mz_ip, mz_ss, mz_sp, s.ip, s.ds);
    printf("IO201 samples=%zu; empty sample list fails closed on IN 0x0201\n", sample_count);
    fflush(stdout);

    discovered_entry(&s, mem, mem_len);
    { int n; for(n=0;n<256;n++) if (g_unhandled_int[n]) printf("UNHANDLED INT %02Xh count=%u\n", n, g_unhandled_int[n]); }

    printf("HALT halted=%u error_code=0x%04X ip=0x%04X cs=0x%04X ds=0x%04X es=0x%04X ss=0x%04X fs=0x%04X gs=0x%04X\n",
           s.halted, s.error_code, s.ip, s.cs, s.ds, s.es, s.ss, s.fs, s.gs);
    printf("REGS AX=%04X BX=%04X CX=%04X DX=%04X SI=%04X DI=%04X BP=%04X SP=%04X FLAGS ZF=%u SF=%u PF=%u CF=%u OF=%u IF=%u IRQ_SHADOW=%u\n",
           s.ax, s.bx, s.cx, s.dx, s.si, s.di, s.bp, s.sp, s.zf, s.sf, s.pf, s.cf, s.of, s.iflag, s.irq_shadow);
    printf("COUNTS ints=%u port_in=%zu port_out=%zu port_events=%zu io_status=%d\n",
           g_int_count, io.input_count, io.output_count, io.event_log_count, (int)io.status);
    for (i = 0; i < io.event_log_count; ++i) {
        const GuestIoEvent *event = &io.event_log[i];
        printf("PORT_EVENT index=%u kind=%s port=0x%04X value=0x%02X\n", i,
               event->kind == GUEST_IO_EVENT_IN ? "IN" : "OUT", event->port, event->value);
    }
    fflush(stdout);
    result = (s.halted && s.error_code == 0) ? 0 : (s.halted ? 3 : 4);

cleanup:
    if (file) fclose(file);
    free(mem);
    free(file_bytes);
    return result;
}
