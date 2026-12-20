/* SPDX-License-Identifier: GPL-2.0-or-later */
#ifndef UNICORN_BUILD_H
#define UNICORN_BUILD_H
#include <stdint.h>

/* Unicorn Overlord builds the port's code changes know: CUSA36381 (v01.04 and the Hong Kong
 * base game 01.00 master 1.05) and the Europe CUSA35792 v01.05 package. The addresses in
 * the unicorn_*.h headers are v01.04's (the 1.04 update; the fan English patch keeps its
 * eboot.bin). The Hong Kong base game 01.00 master 1.05 (param.sfo APP_VER 01.00, VERSION
 * 01.05; #33) has the same code moved: unicorn_address() moves a v01.04 address there. Every
 * patch still checks the bytes it changes, so a wrong range turns that feature off.
 *
 * The Hong Kong ranges come from tools/re/map_addresses.py (v01.04 and HK Ghidra ELFs):
 * each covers the patched addresses of one region, all of which moved by the same amount
 * there. The EU ranges come from the verified CUSA36381 v01.04 to CUSA35792 v01.05
 * function/address map (tools/re/eu_cusa35792_map.json). */
enum { UNICORN_V0104, UNICORN_HK0105, UNICORN_EU0105 };
static int unicorn_build = UNICORN_V0104;

typedef struct { uint32_t start, end; int32_t shift; } UnicornRange;

static const UnicornRange unicorn_hk0105_ranges[] = {
    {0x4c0, 0x4c7, 0},           /* fade to a color (Exit Game) */
    {0x9760, 0x9767, 0},         /* operator new (Exit Game) */
    {0x2b550, 0x2b5d1, 384},     /* FUN_0002b590, the text lookup */
    {0x2c590, 0x2c59c, 384},     /* FUN_0002c590, a text object's text */
    {0x32fc0, 0x33037, 384},     /* text: show, stop (Exit Game) */
    {0x3d9bd, 0x3e31d, 384},     /* render size getters */
    {0x3ede0, 0x3ede1, 400},     /* fill memory (native renderer hook) */
    {0x1fdf80, 0x1fe000, 944},   /* CRILAYLA decompressor */
    {0x20df20, 0x20df21, 944},   /* detile a surface region (native renderer hook) */
    {0x2146d0, 0x215b11, 944},   /* Gnmx: context state, draw, dispatch (native renderer hooks) */
    {0x218ae0, 0x21c1f1, 960},   /* Gnmx: LCUE resources, shaders, submit, viewport (same) */
    {0x233df4, 0x234d1b, 960},   /* text language, 2D ortho */
    {0x2377d0, 0x2379f0, 960},   /* battle map size limit */
    {0x280a50, 0x280db4, 992},   /* text: restart, set id (Exit Game) */
    {0x2e0d9a, 0x2e186b, 2544},  /* battle map camera clamp */
    {0x3860e1, 0x38692b, 3008},  /* fade, haze */
    {0x5ade78, 0x5adee0, 5248},  /* New Game difficulty list (True Zenoiran, #110) */
    {0x5c9d00, 0x5c9d08, 5248},  /* sound (Exit Game) */
    {0x735370, 0x73a01e, -9936}, /* Options screen */
    {0x77ec06, 0x7806fc, -10112}, /* world map menu: System (Exit Game) */
    {0x7827d0, 0x7827d6, -10096}, /* world map menu: builder */
    {0x7dc30d, 0x7de9e6, -9024}, /* battle map menu: System, builder */
    {0x940e39, 0x9458e8, -9616}, /* weather layer */
    {0x9e9900, 0x9ed29a, -8848}, /* widgets: leave a list, add, button (Exit Game) */
    {0xa27ad2, 0xa27bfe, -8848}, /* speech bubble text */
    {0xa4201b, 0xa4a728, -8736}, /* title menu, rodata: menu text color (Exit Game) */
    {0xaf1f50, 0xaf1fe0, -8672}, /* rodata: full-screen fill corners */
    {0xaf26f0, 0xaf26f8, -8672}, /* rodata: RENDERBUFFER heap size */
    {0xaf3164, 0xaf3390, -8624}, /* rodata: screen size floats, 9/16 */
    {0xd7c900, 0xd7cbec, -8384}, /* rodata: Options tables */
    {0x14fcd70, 0x14fcdf0, 0},   /* .data: slider table */
    {0x1600ca8, 0x1602b18, 0},   /* .data: post-processing quad and rectangle */
    {0x21d7500, 0x21d7508, 32},  /* .bss: the go-to-title request (Exit Game) */
};

static const UnicornRange unicorn_eu0105_ranges[] = {
    {0x4c0, 0x4c8, 0},
    {0x9760, 0x9768, 0},
    {0x2b550, 0x2b5d2, 0x180},
    {0x2c590, 0x2c59d, 0x180},
    {0x32fc0, 0x33038, 0x180},
    {0x3d9bd, 0x3e31e, 0x180},
    {0x3ede0, 0x3ede2, 0x190},
    {0x1fdfc0, 0x1fe000, 0x3b0},
    {0x20df20, 0x20df22, 0x3b0},
    {0x2146d0, 0x215b12, 0x3b0},
    {0x218ae0, 0x21c1f2, 0x3c0},
    {0x234cd0, 0x234cf0, 0x3b0},
    {0x2377d0, 0x2379f1, 0x3b0},
    {0x280a50, 0x280db5, 0x3d0},
    {0x2e0d9a, 0x2e186c, 0x9e0},
    {0x312680, 0x3126a0, 0xcc0},
    {0x3149b0, 0x3149d0, 0xcc0},
    {0x3860e1, 0x38692c, 0xbb0},
    {0x4ccec0, 0x4ccef0, 0xc10},
    {0x5ade78, 0x5adee1, 0x1470},
    {0x5c9d00, 0x5c9d09, 0x1470},
    {0x735370, 0x73a01f, -0x26e0},
    {0x77ec06, 0x7806fd, -0x2790},
    {0x7827d0, 0x7827d7, -0x2780},
    {0x7dc30d, 0x7de9e7, -0x2350},
    {0x940e39, 0x9458e9, -0x25a0},
    {0x98bc80, 0x98bca0, -0x25a0},
    {0x98f190, 0x98f1b0, -0x25a0},
    {0x98fef0, 0x98ff10, -0x25a0},
    {0x9e9900, 0x9ed29b, -0x22a0},
    {0xa27ad2, 0xa27bff, -0x22a0},
    {0xa4201b, 0xa455c0, -0x2230},
    {0xa4a720, 0xa4a729, -0x2220},
    {0xaf1f50, 0xaf1fe1, -0x21e0},
    {0xaf26f0, 0xaf26f9, -0x21e0},
    {0xaf3164, 0xaf3391, -0x21b0},
    {0xd7c900, 0xd7cbed, -0x20c0},
    {0x14fcd70, 0x14fcdf0, 0},
    {0x15012d0, 0x15012d8, 0},
    {0x1600ce8, 0x1602b18, 0},
    {0x21d7500, 0x21d7508, 0x20},
};

/* A v01.04 image offset in the running build; 0 (no patch matches there) when it is outside
 * the known ranges. */
static inline uint32_t unicorn_address(uint32_t v0104) {
    if (unicorn_build == UNICORN_V0104) return v0104;
    const UnicornRange *ranges = unicorn_build == UNICORN_EU0105 ? unicorn_eu0105_ranges : unicorn_hk0105_ranges;
    const unsigned count = unicorn_build == UNICORN_EU0105
        ? (unsigned)(sizeof(unicorn_eu0105_ranges) / sizeof(*unicorn_eu0105_ranges))
        : (unsigned)(sizeof(unicorn_hk0105_ranges) / sizeof(*unicorn_hk0105_ranges));
    for (unsigned i = 0; i < count; ++i)
        if (v0104 >= ranges[i].start && v0104 < ranges[i].end)
            return (uint32_t)((int32_t)v0104 + ranges[i].shift);
    return 0;
}

#endif
