#!/usr/bin/env python3
"""Draws the four run-control glyphs (record, pause, stop, reset) as 32x32 brand-orange PNGs.
Run from the repo root: python3 brand/make_control_icons.py"""
from PIL import Image, ImageDraw

ORANGE = (0xFF, 0x6A, 0x13, 255)
BIG, SMALL = 256, 32  # draw large, shrink for smooth edges


def glyph(name, draw):
    image = Image.new("RGBA", (BIG, BIG), (0, 0, 0, 0))
    draw(ImageDraw.Draw(image))
    image.resize((SMALL, SMALL), Image.LANCZOS).save(f"brand/png/handsfree_ctl_{name}_32.png")


glyph("record", lambda d: d.ellipse((40, 40, 216, 216), fill=ORANGE))
glyph("pause", lambda d: [d.rectangle((52, 40, 106, 216), fill=ORANGE), d.rectangle((150, 40, 204, 216), fill=ORANGE)])
glyph("stop", lambda d: d.rectangle((48, 48, 208, 208), fill=ORANGE))


def reset(d):
    d.arc((40, 40, 216, 216), start=40, end=320, fill=ORANGE, width=26)
    d.polygon([(168, 18), (168, 100), (226, 59)], fill=ORANGE)


glyph("reset", reset)
