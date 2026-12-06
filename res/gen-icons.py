#!/usr/bin/env python3
"""Generate the full set of ManfenDesk platform icons from one SVG.

Usage:
    python3 res/gen-icons.py logo.svg [--mono mono.svg] [--ios-bg '#1F6FEB']
                             [--only res,windows,macos,ios,android,fastlane]
                             [--with-assets] [--dry-run] [--root DIR]

Dependencies
    - Python 3.8+ (standard library only).
    - An SVG rasteriser on PATH: `rsvg-convert` (recommended: `brew install librsvg`,
      `apt install librsvg2-bin`) or `inkscape` (1.x). ImageMagick / sips are NOT needed.
    - Apple's `iconutil` (macOS only) for the macOS group: the small ICNS entries use an
      RLE-compressed format that cannot be written by hand, so `iconutil` assembles the
      ICNS from an .iconset. Run `--only macos` on a Mac. The generated icons are
      committed, so CI never needs this script.

Input
    logo.svg     Full-colour icon, square viewBox. Should already contain its own
                 rounded-square background and margin (the docs/logo-候选 SVGs do).
    --mono       Optional single-colour silhouette SVG (transparent background) used for
                 the macOS menu-bar template icons and the Android status-bar icon.
                 If omitted, a white/black silhouette of the colour logo is derived with a
                 colour-matrix filter; that gives a solid blob for a rounded-square logo,
                 so supply --mono for a good result.
    --ios-bg     Background colour for iOS icons (iOS forbids transparency). Default #FFFFFF.

Output paths are listed in res/ICONS.md. The script overwrites files in place, so run it on
a branch. It never touches flutter/lib, src or libs; libs/portable/src/res/label.png (the
text label of the Windows portable packer) needs separate artwork and is not generated.
Files under flutter/assets (icon.svg) are only written with --with-assets, because that
directory belongs to the Flutter workstream.
"""
import argparse
import base64
import json
import os
import shutil
import struct
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
DEFAULT_ROOT = HERE.parent


# ---------------------------------------------------------------- rasteriser
class Rasteriser:
    def __init__(self):
        self.kind = None
        if shutil.which("rsvg-convert"):
            self.kind = "rsvg"
        elif shutil.which("inkscape"):
            self.kind = "inkscape"
        if not self.kind:
            sys.exit("error: need an SVG rasteriser: install `rsvg-convert` "
                     "(brew install librsvg / apt install librsvg2-bin) or inkscape")

    def render(self, svg_path, size, out_path, background=None):
        """Render svg_path to a size x size PNG. background=None keeps transparency."""
        size = int(size)
        if self.kind == "rsvg":
            cmd = ["rsvg-convert", "-w", str(size), "-h", str(size), "-f", "png",
                   "-o", str(out_path)]
            if background:
                cmd += ["-b", background]
            cmd.append(str(svg_path))
        else:
            cmd = ["inkscape", str(svg_path), "-w", str(size), "-h", str(size),
                   "--export-type=png", f"--export-filename={out_path}"]
            if background:
                cmd += [f"--export-background={background}", "--export-background-opacity=1"]
        subprocess.run(cmd, check=True, stdout=subprocess.DEVNULL)
        return Path(out_path)


# ---------------------------------------------------------------- SVG wrappers
def _data_uri(svg_path):
    b64 = base64.b64encode(Path(svg_path).read_bytes()).decode()
    return f"data:image/svg+xml;base64,{b64}"


def wrap_svg(src, canvas=512, scale=1.0, circle=False, silhouette=None):
    """Return SVG text embedding `src` centred at `scale`, optionally circle-clipped
    or turned into a single-colour silhouette ('#rrggbb')."""
    size = canvas * scale
    off = (canvas - size) / 2
    defs, attrs = "", ""
    if circle:
        defs += (f'<clipPath id="c"><circle cx="{canvas/2}" cy="{canvas/2}" '
                 f'r="{canvas/2}"/></clipPath>')
        attrs += ' clip-path="url(#c)"'
    if silhouette:
        r, g, b = (int(silhouette[i:i + 2], 16) / 255 for i in (1, 3, 5))
        defs += ('<filter id="s" color-interpolation-filters="sRGB">'
                 f'<feColorMatrix type="matrix" values="0 0 0 0 {r} 0 0 0 0 {g} '
                 f'0 0 0 0 {b} 0 0 0 1 0"/></filter>')
        attrs += ' filter="url(#s)"'
    return (f'<svg xmlns="http://www.w3.org/2000/svg" '
            f'xmlns:xlink="http://www.w3.org/1999/xlink" width="{canvas}" '
            f'height="{canvas}" viewBox="0 0 {canvas} {canvas}"><defs>{defs}</defs>'
            f'<g{attrs}><image x="{off}" y="{off}" width="{size}" height="{size}" '
            f'xlink:href="{_data_uri(src)}" href="{_data_uri(src)}"/></g></svg>')


# ---------------------------------------------------------------- containers
def write_ico(path, pngs):
    """pngs: list of (size, png_bytes). Writes a PNG-compressed ICO (Vista+)."""
    pngs = sorted(pngs)
    head = struct.pack("<HHH", 0, 1, len(pngs))
    offset = 6 + 16 * len(pngs)
    entries, blobs = b"", b""
    for size, data in pngs:
        dim = 0 if size >= 256 else size
        entries += struct.pack("<BBBBHHII", dim, dim, 0, 0, 1, 32, len(data), offset)
        blobs += data
        offset += len(data)
    Path(path).write_bytes(head + entries + blobs)


# ICNS cannot be assembled by hand correctly for the small sizes: `icp4`/`icp5`/`icp6`
# need JPEG 2000 payloads (storing PNG bytes there makes macOS decode them as JPEG 2000
# and render colour noise), and `ic04`/`ic05` are an RLE-compressed "ARGB" format, not a
# raw bitmap. So the ICNS is built by Apple's own `iconutil` from an .iconset, which
# encodes every entry the way macOS expects. The generated files are committed, so
# `iconutil` is only needed on the Mac that regenerates the icons, never in CI.
ICONSET_ENTRIES = [(16, 1), (16, 2), (32, 1), (32, 2), (128, 1), (128, 2),
                   (256, 1), (256, 2), (512, 1), (512, 2)]


def write_icns(path, png_by_size):
    if not shutil.which("iconutil"):
        sys.exit("error: building the macOS ICNS needs Apple's `iconutil` (macOS only). "
                 "Run with --only macos on a Mac, or skip the macos group elsewhere.")
    iconset = Path(path).parent / "App.iconset"
    shutil.rmtree(iconset, ignore_errors=True)
    iconset.mkdir(parents=True)
    for points, scale in ICONSET_ENTRIES:
        name = f"icon_{points}x{points}@2x.png" if scale == 2 else f"icon_{points}x{points}.png"
        (iconset / name).write_bytes(png_by_size[points * scale])
    subprocess.run(["iconutil", "-c", "icns", str(iconset), "-o", str(path)],
                   check=True, stdout=subprocess.DEVNULL)
    shutil.rmtree(iconset, ignore_errors=True)
    if not Path(path).exists():
        sys.exit("error: iconutil did not produce the ICNS file")


# ---------------------------------------------------------------- generator
class Gen:
    def __init__(self, args):
        self.a = args
        self.root = Path(args.root).resolve()
        self.svg = Path(args.svg).resolve()
        self.mono = Path(args.mono).resolve() if args.mono else None
        self.r = Rasteriser()
        self.tmp = Path(tempfile.mkdtemp(prefix="gen-icons-"))
        self.cache = {}
        self.written = []

    # -- helpers
    def png(self, size, key="color", src=None, background=None):
        ck = (key, size, background)
        if ck not in self.cache:
            out = self.tmp / f"{key}-{size}-{(background or 'a').strip('#')}.png"
            self.r.render(src or self.svg, size, out, background)
            self.cache[ck] = out.read_bytes()
        return self.cache[ck]

    def tmp_svg(self, name, text):
        p = self.tmp / name
        p.write_text(text, encoding="utf-8")
        return p

    def put(self, rel, data):
        dst = self.root / rel
        self.written.append(rel)
        if self.a.dry_run:
            return
        dst.parent.mkdir(parents=True, exist_ok=True)
        dst.write_bytes(data)

    def mono_src(self, colour):
        if self.mono:
            # recolour the user's mono SVG through the same filter for consistency
            return self.tmp_svg(f"mono-{colour[1:]}.svg",
                                wrap_svg(self.mono, silhouette=colour))
        return self.tmp_svg(f"sil-{colour[1:]}.svg",
                            wrap_svg(self.svg, silhouette=colour))

    # -- groups
    def g_res(self):
        for name, sz in [("32x32", 32), ("64x64", 64), ("128x128", 128),
                         ("128x128@2x", 256), ("icon", 1024), ("mac-icon", 1024)]:
            self.put(f"res/{name}.png", self.png(sz))
        self.put("res/scalable.svg", self.svg.read_bytes())
        ico = self.tmp / "icon.ico"
        write_ico(ico, [(s, self.png(s)) for s in (16, 32, 48, 128, 256)])
        self.put("res/icon.ico", ico.read_bytes())
        tray = self.tmp / "tray.ico"
        write_ico(tray, [(32, self.png(32))])
        self.put("res/tray-icon.ico", tray.read_bytes())
        # macOS menu-bar template images (shape only; macOS tints them)
        dark = self.mono_src("#000000")
        light = self.mono_src("#ffffff")
        self.put("res/mac-tray-dark-x2.png", self.png(60, "tray-dark", dark))
        self.put("res/mac-tray-light-x2.png", self.png(48, "tray-light", light))

    def g_windows(self):
        ico = self.tmp / "app_icon.ico"
        write_ico(ico, [(s, self.png(s)) for s in (16, 32, 48, 64, 128, 256)])
        self.put("flutter/windows/runner/resources/app_icon.ico", ico.read_bytes())

    def g_macos(self):
        icns = self.tmp / "AppIcon.icns"
        write_icns(icns, {points * scale: self.png(points * scale)
                          for points, scale in ICONSET_ENTRIES})
        self.put("flutter/macos/Runner/AppIcon.icns", icns.read_bytes())

    def g_ios(self):
        contents = self.root / "flutter/ios/Runner/Assets.xcassets/AppIcon.appiconset/Contents.json"
        images = json.loads(contents.read_text())["images"]
        seen = set()
        for im in images:
            fn = im.get("filename")
            if not fn or fn in seen:
                continue
            seen.add(fn)
            px = round(float(im["size"].split("x")[0]) * int(im["scale"].rstrip("x")))
            self.put(f"flutter/ios/Runner/Assets.xcassets/AppIcon.appiconset/{fn}",
                     self.png(px, "ios", background=self.a.ios_bg))

    def g_android(self):
        base = "flutter/android/app/src/main/res"
        dens = {"mdpi": 1, "hdpi": 1.5, "xhdpi": 2, "xxhdpi": 3, "xxxhdpi": 4}
        round_svg = self.tmp_svg("round.svg", wrap_svg(self.svg, circle=True))
        fg_svg = self.tmp_svg("fg.svg", wrap_svg(self.svg, scale=self.a.fg_scale))
        stat = self.mono_src("#ffffff")
        for d, f in dens.items():
            self.put(f"{base}/mipmap-{d}/ic_launcher.png", self.png(round(48 * f)))
            self.put(f"{base}/mipmap-{d}/ic_launcher_round.png",
                     self.png(round(48 * f), "round", round_svg))
            self.put(f"{base}/mipmap-{d}/ic_launcher_foreground.png",
                     self.png(round(108 * f), "fg", fg_svg))
            self.put(f"{base}/mipmap-{d}/ic_stat_logo.png",
                     self.png(round(24 * f), "stat", stat))

    def g_fastlane(self):
        self.put("fastlane/metadata/android/en-US/images/icon.png", self.png(256))

    def g_assets(self):
        # flutter/assets belongs to the Flutter workstream; only with --with-assets
        self.put("flutter/assets/icon.svg", self.svg.read_bytes())

    def run(self):
        groups = ["res", "windows", "macos", "ios", "android", "fastlane"]
        only = [g for g in self.a.only.split(",") if g] if self.a.only else groups
        if self.a.with_assets:
            only.append("assets")
        for g in only:
            if g not in groups + ["assets"]:
                sys.exit(f"unknown group: {g}")
            getattr(self, "g_" + g)()
        shutil.rmtree(self.tmp, ignore_errors=True)
        verb = "would write" if self.a.dry_run else "wrote"
        print(f"{verb} {len(self.written)} files")
        for w in self.written:
            print("  " + w)


def main():
    p = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    p.add_argument("svg", help="source SVG (square viewBox, full colour)")
    p.add_argument("--mono", help="optional single-colour silhouette SVG")
    p.add_argument("--ios-bg", default="#FFFFFF", help="iOS icon background (default #FFFFFF)")
    p.add_argument("--fg-scale", type=float, default=0.6,
                   help="Android adaptive foreground scale inside the 108dp canvas (default 0.6)")
    p.add_argument("--only", help="comma list: res,windows,macos,ios,android,fastlane")
    p.add_argument("--with-assets", action="store_true",
                   help="also write flutter/assets/icon.svg")
    p.add_argument("--dry-run", action="store_true")
    p.add_argument("--root", default=str(DEFAULT_ROOT), help="repository root")
    Gen(p.parse_args()).run()


if __name__ == "__main__":
    main()
