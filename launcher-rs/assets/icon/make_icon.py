#!/usr/bin/env python3
"""Builds the launcher's original glass-and-gold 'Unicorn Crown' icon (SVG) and rasterizes it.
Usage: python make_launcher_icon.py [--svg-only]
Requires Microsoft Edge (headless) to rasterize the SVG; Pillow then masks the squircle corners
and writes icon PNGs + multi-size .ico.
"""
import math, os, subprocess, sys, tempfile
from pathlib import Path
from PIL import Image, ImageFilter
import numpy as np

ROOT = Path(__file__).resolve().parents[3]
OUT = Path(__file__).resolve().parent
OUT.mkdir(parents=True, exist_ok=True)
EDGE = Path(r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe")

# Geometry shared with the raster corner mask (tile rounded square).
TILE_X, TILE_Y, TILE_W, TILE_H, TILE_R = 36, 36, 952, 952, 214
CX, CY, RING_R = 512, 512, 276

# Spiral bands wrapped around the unicorn horn, generated along its centre line.
# centre(y) and half-width(y) follow the horn silhouette.
def horn_axis(t):
    y = 640 - 488 * t
    cx = 516 + 22 * (1 - t) ** 1.35 + 4 * math.sin(t * math.pi)
    hw = 39 * ((1 - t) ** 0.82) * (1 - 0.16 * t) + 2
    return cx, y, hw

spirals = []
for i in range(13):
    t = 0.045 + i * 0.073
    if t > 0.975:
        break
    cx, y, hw = horn_axis(t)
    skew = 0.16 * (1 - t) ** 0.7 + 0.02
    # Each spiral goes from the left edge, arches upward, and ends at the right edge.
    xl, xr = cx - hw - 6, cx + hw + 6
    y_top = y - 13 - 20 * (0.3 + 0.7 * (1 - t))
    w = max(3.0, 10.5 * (1 - 0.62 * t))
    c1x, c1y = cx - hw * 0.35, y_top - 5 - skew * 24
    c2x, c2y = cx + hw * 0.38, y_top - 10 - skew * 10
    spirals.append(
        f'<path d="M {xl:.1f} {y + 5:.1f} C {c1x:.1f} {c1y:.1f} {c2x:.1f} {c2y:.1f} {xr:.1f} {y - 4:.1f}" '
        f'fill="none" stroke="url(#spiralGold)" stroke-width="{w:.1f}" stroke-linecap="round" opacity="0.88"/>'
    )

def sparkle(cx, cy, r, col="#ffe6a8", op=0.85, thin=0.24):
    t = r * thin
    return (f'<path d="M {cx} {cy-r} Q {cx+t} {cy-t} {cx+r} {cy} Q {cx+t} {cy+t} {cx} {cy+r} '
            f'Q {cx-t} {cy+t} {cx-r} {cy} Q {cx-t} {cy-t} {cx} {cy-r} Z" fill="{col}" opacity="{op}"/>')

# Faint heraldic rays inside the glass tile.
rays = []
for i in range(28):
    a = i * (360 / 28) + 6
    rays.append(f'<rect x="{CX-4}" y="-420" width="8" height="840" fill="url(#ray)" transform="rotate({a:.2f} {CX} {CY})"/>')

# Ring ornament studs at left, right and bottom (top is pierced by the horn).
studs = []
for deg, col, rad in ((180, "#ffd97a", 15), (0, "#ffd97a", 15), (90, "#ff6f64", 17), (135, "#8fd3ff", 10), (45, "#8fd3ff", 10)):
    a = math.radians(deg)
    x, y = CX + math.cos(a) * RING_R, CY + math.sin(a) * RING_R
    studs.append(f'<circle cx="{x:.1f}" cy="{y:.1f}" r="{rad+5}" fill="#0b1324" opacity="0.9"/>'
                 f'<circle cx="{x:.1f}" cy="{y:.1f}" r="{rad}" fill="{col}" stroke="#fff2c4" stroke-width="2"/>'
                 f'<circle cx="{x-rad*0.32:.1f}" cy="{y-rad*0.34:.1f}" r="{rad*0.32:.1f}" fill="#ffffff" opacity="0.78"/>')

# Sparkling stars around the ring, inside the tile.
stars = []
for x, y, r, op in ((182, 236, 15, 0.78), (836, 252, 18, 0.72), (160, 640, 10, 0.55),
                    (858, 680, 12, 0.62), (288, 142, 9, 0.6), (760, 138, 8, 0.55),
                    (706, 860, 9, 0.55), (312, 856, 8, 0.5)):
    stars.append(sparkle(x, y, r, op=op))

# Crown jewels.
def jewel(x, y, rx, ry, col, hi):
    return (f'<ellipse cx="{x}" cy="{y}" rx="{rx+3.5}" ry="{ry+3.5}" fill="#6b4512"/>'
            f'<ellipse cx="{x}" cy="{y}" rx="{rx}" ry="{ry}" fill="{col}"/>'
            f'<ellipse cx="{x-rx*0.3:.1f}" cy="{y-ry*0.35:.1f}" rx="{rx*0.38:.1f}" ry="{ry*0.28:.1f}" fill="{hi}" opacity="0.85"/>')

jewels = "".join([
    jewel(512, 684, 17, 21, "#d63a3f", "#ffd4c7"),
    jewel(419, 673, 12, 15, "#3d8fe8", "#d7efff"),
    jewel(605, 673, 12, 15, "#3d8fe8", "#d7efff"),
    jewel(342, 660, 9, 12, "#3fb37a", "#d9ffe9"),
    jewel(682, 660, 9, 12, "#3fb37a", "#d9ffe9"),
])

svgns = "http://www.w3.org/2000/svg"
svg = f'''<svg xmlns="{svgns}" width="1024" height="1024" viewBox="0 0 1024 1024">
<defs>
  <clipPath id="tileClip"><rect x="{TILE_X}" y="{TILE_Y}" width="{TILE_W}" height="{TILE_H}" rx="{TILE_R}"/></clipPath>
  <radialGradient id="bg" cx="46%" cy="38%" r="78%">
    <stop offset="0" stop-color="#1b3a68"/>
    <stop offset="0.42" stop-color="#0e2142"/>
    <stop offset="0.78" stop-color="#071226"/>
    <stop offset="1" stop-color="#030711"/>
  </radialGradient>
  <radialGradient id="auraCyan" cx="50%" cy="50%" r="50%">
    <stop offset="0" stop-color="#56c8ff" stop-opacity="0.55"/>
    <stop offset="0.55" stop-color="#2b8cf0" stop-opacity="0.20"/>
    <stop offset="1" stop-color="#1a4fb0" stop-opacity="0"/>
  </radialGradient>
  <radialGradient id="auraViolet" cx="50%" cy="50%" r="50%">
    <stop offset="0" stop-color="#7c7cff" stop-opacity="0.42"/>
    <stop offset="1" stop-color="#3230a0" stop-opacity="0"/>
  </radialGradient>
  <radialGradient id="auraCrimson" cx="50%" cy="50%" r="50%">
    <stop offset="0" stop-color="#e85555" stop-opacity="0.36"/>
    <stop offset="1" stop-color="#7b1222" stop-opacity="0"/>
  </radialGradient>
  <linearGradient id="ray" x1="0" y1="0" x2="0" y2="1">
    <stop offset="0" stop-color="#b9e2ff" stop-opacity="0"/>
    <stop offset="0.45" stop-color="#b9e2ff" stop-opacity="0.55"/>
    <stop offset="1" stop-color="#b9e2ff" stop-opacity="0"/>
  </linearGradient>
  <linearGradient id="sheen" x1="0" y1="0" x2="1" y2="1">
    <stop offset="0" stop-color="#ffffff" stop-opacity="0.26"/>
    <stop offset="0.34" stop-color="#ffffff" stop-opacity="0.06"/>
    <stop offset="0.55" stop-color="#ffffff" stop-opacity="0"/>
  </linearGradient>
  <linearGradient id="gold" x1="0.08" y1="0" x2="0.92" y2="1">
    <stop offset="0" stop-color="#fff7c8"/>
    <stop offset="0.18" stop-color="#ffe185"/>
    <stop offset="0.42" stop-color="#e1a938"/>
    <stop offset="0.62" stop-color="#b6761c"/>
    <stop offset="0.80" stop-color="#f4c85e"/>
    <stop offset="1" stop-color="#8b5412"/>
  </linearGradient>
  <linearGradient id="goldBand" x1="0" y1="0" x2="1" y2="0.35">
    <stop offset="0" stop-color="#9c6517"/>
    <stop offset="0.16" stop-color="#f8d06a"/>
    <stop offset="0.36" stop-color="#fff2b6"/>
    <stop offset="0.55" stop-color="#d99d32"/>
    <stop offset="0.76" stop-color="#ffe391"/>
    <stop offset="0.92" stop-color="#b97a20"/>
    <stop offset="1" stop-color="#7d4d10"/>
  </linearGradient>
  <linearGradient id="ringGold" x1="0" y1="0" x2="1" y2="1">
    <stop offset="0" stop-color="#fff6c4"/>
    <stop offset="0.22" stop-color="#f5c95e"/>
    <stop offset="0.48" stop-color="#a86b17"/>
    <stop offset="0.70" stop-color="#e8b447"/>
    <stop offset="0.88" stop-color="#fff0ae"/>
    <stop offset="1" stop-color="#8e5912"/>
  </linearGradient>
  <linearGradient id="horn" x1="0" y1="0" x2="1" y2="0">
    <stop offset="0" stop-color="#faffff"/>
    <stop offset="0.26" stop-color="#d8eeff"/>
    <stop offset="0.52" stop-color="#94b8dc"/>
    <stop offset="0.74" stop-color="#e8f6ff"/>
    <stop offset="1" stop-color="#7698bf"/>
  </linearGradient>
  <linearGradient id="spiralGold" x1="0" y1="0" x2="1" y2="0">
    <stop offset="0" stop-color="#b77a22"/>
    <stop offset="0.45" stop-color="#fff1b4"/>
    <stop offset="1" stop-color="#b3741c"/>
  </linearGradient>
  <linearGradient id="crimson" x1="0" y1="0" x2="1" y2="0">
    <stop offset="0" stop-color="#4d1020"/>
    <stop offset="0.34" stop-color="#a52636"/>
    <stop offset="0.54" stop-color="#e25358"/>
    <stop offset="0.76" stop-color="#a02132"/>
    <stop offset="1" stop-color="#4a0f1d"/>
  </linearGradient>
  <linearGradient id="rim" x1="0" y1="0" x2="1" y2="1">
    <stop offset="0" stop-color="#fff4bd"/>
    <stop offset="0.25" stop-color="#f2c459"/>
    <stop offset="0.55" stop-color="#a36517"/>
    <stop offset="0.78" stop-color="#eebc4e"/>
    <stop offset="1" stop-color="#7c4b10"/>
  </linearGradient>
  <radialGradient id="ringInner" cx="50%" cy="44%" r="58%">
    <stop offset="0" stop-color="#2a5a9e" stop-opacity="0.72"/>
    <stop offset="0.55" stop-color="#122b55" stop-opacity="0.60"/>
    <stop offset="1" stop-color="#060f22" stop-opacity="0.42"/>
  </radialGradient>
  <radialGradient id="emblemGlow" cx="50%" cy="50%" r="50%">
    <stop offset="0" stop-color="#ffe6a8" stop-opacity="0.48"/>
    <stop offset="0.55" stop-color="#f1b64a" stop-opacity="0.16"/>
    <stop offset="1" stop-color="#f1b64a" stop-opacity="0"/>
  </radialGradient>
  <filter id="blur28" x="-40%" y="-40%" width="180%" height="180%"><feGaussianBlur stdDeviation="28"/></filter>
  <filter id="blur14" x="-40%" y="-40%" width="180%" height="180%"><feGaussianBlur stdDeviation="14"/></filter>
  <filter id="blur6" x="-40%" y="-40%" width="180%" height="180%"><feGaussianBlur stdDeviation="6"/></filter>
  <filter id="shadow" x="-30%" y="-30%" width="160%" height="170%">
    <feDropShadow dx="0" dy="14" stdDeviation="12" flood-color="#02050d" flood-opacity="0.72"/>
  </filter>
  <filter id="grain" x="0" y="0" width="100%" height="100%">
    <feTurbulence type="fractalNoise" baseFrequency="0.82" numOctaves="2" seed="7" result="n"/>
    <feColorMatrix in="n" type="matrix" values="0 0 0 0 0.8  0 0 0 0 0.9  0 0 0 0 1  0 0 0 0.055 0"/>
  </filter>
  <clipPath id="hornClip">
    <path d="M 474 646 C 476 562 490 470 510 382 C 524 318 538 232 546 148 C 557 226 560 318 559 386 C 560 474 558 566 552 646 Z"/>
  </clipPath>
</defs>

<g clip-path="url(#tileClip)">
  <rect x="0" y="0" width="1024" height="1024" fill="url(#bg)"/>
  <ellipse cx="250" cy="190" rx="470" ry="360" fill="url(#auraCyan)"/>
  <ellipse cx="790" cy="300" rx="330" ry="380" fill="url(#auraViolet)"/>
  <ellipse cx="760" cy="880" rx="380" ry="300" fill="url(#auraCrimson)"/>
  <g opacity="0.12" filter="url(#blur14)">{''.join(rays)}</g>
  <!-- Frosted light sweeps -->
  <path d="M 36 36 L 640 36 C 360 230 210 520 160 988 L 36 988 Z" fill="url(#sheen)" opacity="0.75"/>
  <ellipse cx="330" cy="130" rx="420" ry="130" fill="#ffffff" opacity="0.07" filter="url(#blur28)"/>
  <rect x="0" y="0" width="1024" height="1024" filter="url(#grain)" opacity="0.85"/>

  <!-- Glass plate inner border and halo behind the emblem -->
  <circle cx="{CX}" cy="{CY}" r="{RING_R}" fill="none" stroke="#ffd978" stroke-width="46" opacity="0.40" filter="url(#blur28)"/>
  <circle cx="{CX}" cy="{CY}" r="{RING_R-30}" fill="url(#ringInner)"/>
  <circle cx="{CX}" cy="{CY}" r="212" fill="none" stroke="#d8ecff" stroke-opacity="0.20" stroke-width="3" stroke-dasharray="3 17" stroke-linecap="round"/>
  <circle cx="{CX}" cy="{CY}" r="238" fill="none" stroke="#ffdf8f" stroke-opacity="0.18" stroke-width="2"/>

  <!-- Gold ring -->
  <circle cx="{CX}" cy="{CY}" r="{RING_R+14}" fill="none" stroke="#3a2408" stroke-width="38" opacity="0.55" filter="url(#blur6)"/>
  <circle cx="{CX}" cy="{CY}" r="{RING_R}" fill="none" stroke="#5b3b0d" stroke-width="38"/>
  <circle cx="{CX}" cy="{CY}" r="{RING_R}" fill="none" stroke="url(#ringGold)" stroke-width="27"/>
  <circle cx="{CX}" cy="{CY}" r="{RING_R+13}" fill="none" stroke="#fff3bd" stroke-opacity="0.72" stroke-width="2.5"/>
  <circle cx="{CX}" cy="{CY}" r="{RING_R-13}" fill="none" stroke="#7c4f13" stroke-opacity="0.85" stroke-width="3"/>
  <path d="M 296 298 A 300 300 0 0 1 650 232" fill="none" stroke="#fffbe2" stroke-opacity="0.58" stroke-width="7" stroke-linecap="round" filter="url(#blur6)"/>

  <!-- Emblem inner light -->
  <circle cx="{CX}" cy="{CY+10}" r="252" fill="url(#emblemGlow)"/>
  {''.join(stars)}

  <!-- Crowned unicorn-horn emblem -->
  <g filter="url(#shadow)">
    <!-- Crown body -->
    <path d="M 322 706 L 292 514 L 356 590 L 406 456 L 458 586 L 512 520 L 566 586 L 618 456 L 668 590 L 732 514 L 702 706 Q 512 760 322 706 Z"
          fill="url(#gold)" stroke="#7f4e14" stroke-width="9" stroke-linejoin="round"/>
    <path d="M 322 706 L 292 514 L 356 590 L 406 456 L 458 586 L 512 520 L 566 586 L 618 456 L 668 590 L 732 514 L 702 706"
          fill="none" stroke="#fff4bf" stroke-opacity="0.72" stroke-width="3.4" stroke-linejoin="round"/>
    <!-- Peak finials -->
    <g fill="url(#goldBand)" stroke="#7d4d12" stroke-width="4">
      <circle cx="292" cy="514" r="12"/><circle cx="406" cy="456" r="12"/><circle cx="512" cy="520" r="11"/>
      <circle cx="618" cy="456" r="12"/><circle cx="732" cy="514" r="12"/>
    </g>
    <g fill="#fff9dc" opacity="0.8">
      <circle cx="288" cy="509" r="3.5"/><circle cx="402" cy="451" r="3.5"/><circle cx="508" cy="515" r="3.2"/>
      <circle cx="614" cy="451" r="3.5"/><circle cx="728" cy="509" r="3.5"/>
    </g>
    <!-- Crown facets -->
    <path d="M 372 640 L 392 522 L 412 640 Z M 612 640 L 632 522 L 652 640 Z" fill="#fff0a8" opacity="0.25"/>
    <path d="M 322 670 Q 512 706 702 670" fill="none" stroke="#7a4a10" stroke-opacity="0.45" stroke-width="5"/>

    <!-- Horn (breaks out above the ring) -->
    <path d="M 474 646 C 476 562 490 470 510 382 C 524 318 538 232 546 148 C 557 226 560 318 559 386 C 560 474 558 566 552 646 Z"
          fill="url(#horn)" stroke="#6887aa" stroke-width="5" stroke-linejoin="round"/>
    <g clip-path="url(#hornClip)">
      <path d="M 493 640 C 496 520 516 330 543 160" fill="none" stroke="#ffffff" stroke-opacity="0.60" stroke-width="9" stroke-linecap="round" filter="url(#blur6)"/>
      {''.join(spirals)}
      <path d="M 553 640 C 558 520 556 350 547 170" fill="none" stroke="#56789e" stroke-opacity="0.38" stroke-width="12" stroke-linecap="round" filter="url(#blur6)"/>
    </g>

    <!-- Crown band over the horn base -->
    <path d="M 316 624 C 430 654 594 654 708 624 L 720 694 C 604 742 420 742 304 694 Z"
          fill="url(#goldBand)" stroke="#72450f" stroke-width="8" stroke-linejoin="round"/>
    <path d="M 322 638 C 432 666 592 666 702 638" fill="none" stroke="#fff6ca" stroke-opacity="0.82" stroke-width="5" stroke-linecap="round"/>
    <path d="M 318 702 C 430 736 594 736 706 702" fill="none" stroke="#6f4310" stroke-opacity="0.65" stroke-width="5" stroke-linecap="round"/>
    {jewels}
  </g>

  <!-- Ring studs -->
  {''.join(studs)}

  <!-- Ribbon flourish below the ring -->
  <g filter="url(#shadow)">
    <path d="M 356 846 Q 512 894 668 846 L 646 902 Q 512 946 378 902 Z" fill="url(#crimson)" stroke="url(#goldBand)" stroke-width="9" stroke-linejoin="round"/>
    <path d="M 372 857 Q 512 900 652 857" fill="none" stroke="#ffedb0" stroke-opacity="0.52" stroke-width="3"/>
    <path d="M 512 862 L 526 884 L 512 906 L 498 884 Z" fill="url(#goldBand)" stroke="#6f4310" stroke-width="3"/>
    <path d="M 474 884 L 484 895 L 474 906 L 464 895 Z M 550 884 L 560 895 L 550 906 L 540 895 Z" fill="#ffe69a" opacity="0.92" stroke="#7b4c11" stroke-width="2"/>
  </g>

  <!-- Glass plate rim: outer metallic border + bright bevel + dark inner edge -->
  <rect x="{TILE_X+10}" y="{TILE_Y+10}" width="{TILE_W-20}" height="{TILE_H-20}" rx="{TILE_R-10}" fill="none" stroke="#03060d" stroke-opacity="0.72" stroke-width="22"/>
  <rect x="{TILE_X+8}" y="{TILE_Y+8}" width="{TILE_W-16}" height="{TILE_H-16}" rx="{TILE_R-8}" fill="none" stroke="#6b4410" stroke-width="26"/>
  <rect x="{TILE_X+8}" y="{TILE_Y+8}" width="{TILE_W-16}" height="{TILE_H-16}" rx="{TILE_R-8}" fill="none" stroke="url(#rim)" stroke-width="16"/>
  <rect x="{TILE_X+27}" y="{TILE_Y+27}" width="{TILE_W-54}" height="{TILE_H-54}" rx="{TILE_R-27}" fill="none" stroke="#fff2ba" stroke-opacity="0.55" stroke-width="3"/>
  <rect x="{TILE_X+32}" y="{TILE_Y+32}" width="{TILE_W-64}" height="{TILE_H-64}" rx="{TILE_R-32}" fill="none" stroke="#050a15" stroke-opacity="0.65" stroke-width="7"/>
  <!-- Bright top-left glass rim arc -->
  <path d="M {TILE_X+42} {TILE_Y+250} L {TILE_X+42} {TILE_Y+220} Q {TILE_X+42} {TILE_Y+42} {TILE_X+240} {TILE_Y+42} L 700 {TILE_Y+42}"
        fill="none" stroke="#ffffff" stroke-opacity="0.42" stroke-width="7" stroke-linecap="round" filter="url(#blur6)"/>
  <path d="M {TILE_X+246} {TILE_Y+986} L 760 {TILE_Y+986}" fill="none" stroke="#ffdf96" stroke-opacity="0.20" stroke-width="8" stroke-linecap="round" filter="url(#blur6)" transform="translate(0 -20)"/>
</g>
</svg>
'''

svg_path = OUT / "launcher_icon.svg"
svg_path.write_text(svg, encoding="utf-8")
print("wrote", svg_path, len(svg), "bytes")
if "--svg-only" in sys.argv:
    sys.exit(0)

if not EDGE.is_file():
    raise SystemExit("Microsoft Edge not found; cannot rasterize SVG")

# Render with Edge headless at 1024x1024 on an opaque black background, then round the corners.
with tempfile.TemporaryDirectory(prefix="uo-icon-") as td:
    html = Path(td) / "icon.html"
    html.write_text(
        "<!doctype html><html><head><style>html,body{margin:0;padding:0;background:#000;overflow:hidden}"
        "svg{display:block;width:1024px;height:1024px}</style></head><body>" + svg + "</body></html>",
        encoding="utf-8",
    )
    shot = Path(td) / "shot.png"
    args = [str(EDGE), "--headless=new", "--disable-gpu", "--hide-scrollbars", "--force-device-scale-factor=1",
            "--window-size=1024,1024", f"--screenshot={shot}", html.as_uri()]
    r = subprocess.run(args, capture_output=True, text=True, timeout=90)
    if not shot.is_file():
        print(r.stdout, r.stderr)
        raise SystemExit("Edge screenshot failed")
    im = Image.open(shot).convert("RGBA")
    if im.size != (1024, 1024):
        im = im.resize((1024, 1024), Image.LANCZOS)

# Exact rounded-square alpha mask for the tile corners (antialiased).
S = 4
mask = Image.new("L", (1024 * S, 1024 * S), 0)
from PIL import ImageDraw
d = ImageDraw.Draw(mask)
d.rounded_rectangle([TILE_X * S, TILE_Y * S, (TILE_X + TILE_W) * S - 1, (TILE_Y + TILE_H) * S - 1], radius=TILE_R * S, fill=255)
mask = mask.resize((1024, 1024), Image.LANCZOS)
im.putalpha(mask)
im.save(OUT / "launcher_icon.png")
print("wrote", OUT / "launcher_icon.png")

# Multi-resolution Windows icon (PNG-compressed 256, classic frames below).
sizes = [16, 20, 24, 32, 40, 48, 64, 128, 256]
frames = []
for s in sizes:
    # Slight crispness boost at tiny sizes.
    small = im.resize((s, s), Image.LANCZOS)
    if s <= 32:
        small = small.filter(ImageFilter.UnsharpMask(radius=0.6, percent=70, threshold=2))
    frames.append(small)
frames[-1].save(OUT / "launcher.ico", format="ICO", sizes=[(s, s) for s in sizes], append_images=frames[:-1])
print("wrote", OUT / "launcher.ico")

# Previews for visual review.
for s in (256, 128, 64, 48, 32):
    out = ROOT / "logs" / "keyicon-research" / f"icon_preview_{s}.png"
    out.parent.mkdir(parents=True, exist_ok=True)
    im.resize((s, s), Image.LANCZOS).save(out)
    bg = Image.new("RGBA", (s * 3, s * 3), (24, 26, 34, 255))
    bg.alpha_composite(im.resize((s * 3, s * 3), Image.LANCZOS), (0, 0))
    bg.convert("RGB").save(ROOT / "logs" / "keyicon-research" / f"icon_preview_big_{s}.jpg", quality=93)
print("done")

