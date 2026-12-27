/* dct3-host: runs one Nokia DCT3 phone headless and talks over stdin/stdout.
 *
 * It compiles the engine's own browser shell (src/web/main.c of djr-747/nokia-dct3-emulator)
 * natively, so boot, keys and timing match the engine's web build exactly. This file only adds
 * firmware loading from WinTesla files and a line protocol. See README.md for the protocol.
 *
 * Licence: GPL-2.0, like the engine it is built from. RetroPhone (GPL-3.0-only) starts this
 * program as a separate process and never links it.
 */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "models/model.h"
#include "fiasco.h" /* engine tools/: WinTesla record loader */

static const ModelProfile *host_model_detect(const uint8_t *image, uint32_t size);
static FILE *host_fopen(const char *path, const char *mode);

/* The web shell loads "/fw.fls" (its in-memory file system) and detects the model itself.
 * Redirect both, without editing upstream code. */
#define model_detect host_model_detect
#define fopen host_fopen
#include "web/main.c"
#undef fopen
#undef model_detect

#define FLASH_SPACE 0x01000000u

static uint8_t *g_image;      /* flat flash image from flash base */
static size_t g_image_size;
static const ModelProfile *g_forced_model;

static FILE *host_fopen(const char *path, const char *mode) {
    if (strcmp(path, "/fw.fls") == 0) {
        FILE *f = tmpfile();
        if (!f || fwrite(g_image, 1, g_image_size, f) != g_image_size) return NULL;
        rewind(f);
        return f;
    }
    return fopen(path[0] == '/' ? path + 1 : path, mode);
}

static const ModelProfile *host_model_detect(const uint8_t *image, uint32_t size) {
    return g_forced_model ? g_forced_model : model_detect(image, size);
}

static uint8_t *read_file(const char *path, size_t *n) {
    FILE *f = fopen(path, "rb");
    if (!f) return NULL;
    fseek(f, 0, SEEK_END);
    long len = ftell(f);
    fseek(f, 0, SEEK_SET);
    uint8_t *b = len > 0 ? malloc((size_t)len) : NULL;
    if (!b || fread(b, 1, (size_t)len, f) != (size_t)len) { free(b); b = NULL; }
    fclose(f);
    *n = b ? (size_t)len : 0;
    return b;
}

/* Lays WinTesla files (MCU first) over an erased flash; a flat image is copied as is. */
static int load_parts(char **paths, int count) {
    static uint8_t space[FLASH_SPACE];
    const uint32_t base = 0x200000;
    uint32_t hi = base;
    memset(space, 0xff, sizeof space);
    for (int i = 0; i < count; ++i) {
        size_t n;
        uint8_t *b = read_file(paths[i], &n);
        if (!b) { printf("err cannot read %s\n", paths[i]); return -1; }
        if (n && b[0] == 0x0b) {
            FiascoSpan span;
            if (!fiasco_load(space, sizeof space, base, b, n, false, &span)) {
                free(b);
                printf("err bad WinTesla file %s\n", paths[i]);
                return -1;
            }
            if (span.hi > hi) hi = span.hi;
        } else {
            if (n > sizeof space - base) n = sizeof space - base;
            memcpy(space + base, b, n);
            if (base + n > hi) hi = base + (uint32_t)n;
        }
        free(b);
    }
    g_image = space + base;
    g_image_size = hi - base;
    return 0;
}

static void send_frame(void) {
    int w = dct3_web_lcd_w(), h = dct3_web_lcd_h();
    printf("frame %d %d %d %d %d %d\n", w, h, dct3_web_buzzer_on(), dct3_web_buzzer_div(),
           dct3_web_buzzer_vol(), dct3_web_powered_off());
    for (int y = 0; y < h; ++y)
        for (int x = 0; x < w; ++x) putchar(mad2_lcd_px(&g_mach.mad2.display, x, y) ? 1 : 0);
}

int main(void) {
    char line[4096];
    setvbuf(stdout, NULL, _IOFBF, 1 << 16);
    printf("dct3-host 1 %s\n", DCT3_VERSION);
    fflush(stdout);
    while (fgets(line, sizeof line, stdin)) {
        char *argv[8];
        int argc = 0;
        /* Tab-separated, so paths may contain spaces. */
        for (char *t = strtok(line, "\t\r\n"); t && argc < 8; t = strtok(NULL, "\t\r\n"))
            argv[argc++] = t;
        if (argc == 0) continue;
        if (!strcmp(argv[0], "boot") && argc >= 3) {
            g_forced_model = model_by_name(argv[1]);
            if (!g_forced_model) printf("err unknown model %s\n", argv[1]);
            else if (load_parts(argv + 2, argc - 2) == 0) {
                int rc = dct3_web_boot();
                if (rc) printf("err boot %d\n", rc);
                else printf("ok %s %d %d\n", dct3_web_model(), dct3_web_lcd_w(), dct3_web_lcd_h());
            }
        } else if (!strcmp(argv[0], "key") && argc == 3) {
            printf(dct3_web_key_logical_raw(atoi(argv[1]), atoi(argv[2])) ? "ok\n" : "err no such key\n");
        } else if (!strcmp(argv[0], "run") && argc == 2) {
            dct3_web_run_cycles(atoi(argv[1]));
            send_frame();
        } else if (!strcmp(argv[0], "quit")) {
            break;
        } else {
            printf("err unknown command\n");
        }
        fflush(stdout);
    }
    return 0;
}
