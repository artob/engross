#!/usr/bin/env python3
# This is free and unencumbered software released into the public domain.

"""Draws the Engross logo: a company seal with a handwritten "e" at its
center. It writes the SVGs, with their lettering as outlines of engross's
fonts, and renders them as PNGs. It takes fontTools (`pip install
fonttools`) and librsvg's `rsvg-convert`:

    python3 etc/logo/logo.py

It writes into its own directory, or the one that its argument names.
Angles are in degrees, clockwise from the top of the seal; lengths are in
pixels of the seal's 512-pixel square.
"""

import math
import subprocess
import sys
from pathlib import Path

from fontTools.misc.transform import Transform
from fontTools.pens.boundsPen import BoundsPen
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.ttLib import TTFont

HERE = Path(__file__).resolve().parent
FONTS = HERE.parent / "assets" / "fonts"

INK = "#122166"  # the ink of engross's signatures, rgb(7%, 13%, 40%)
PAPER = "#ffffff"
WHITE = "#ffffff"

SIZE = 512
CENTER = SIZE / 2

# The edge: a scallop every 7.5 degrees, between points at 0, 7.5, 15, ...
# on the inner radius, curving out toward control points halfway between
# them on the outer radius.
SCALLOPS = 48
EDGE_INNER, EDGE_OUTER = 226, 244
FACE = 206  # the radius of the paper inside the edge
RINGS = 194, 128  # around the band of text, and around the "e"
RING_WIDTH = 6

# The band of text between the rings: each line of text is centered on its
# angle, and spaced out to span the given angle on either side of it, on a
# baseline of the given radius. Across the top, the baseline is on the
# outside of the letters; across the bottom, on the inside.
TOP = dict(text="ENGROSS", size=50, radius=145, angle=0, span=57)
BOTTOM = dict(text="MARKDOWN \u00b7 PDF", size=30, radius=171, angle=180,
              span=57)
DOTS = dict(angles=(90, 270), radius=161, size=7)

# The "e", centered, nudged to balance its tail.
E = dict(height=150, dx=4, dy=2)

# The horizontal logo: the seal, and the name beside it in capitals.
HORIZONTAL = dict(height=200, gap=28, size=118, tracking=0.12)

PNG_SIZES = 32, 64, 128, 256, 512, 1024
PNG_HEIGHTS = 128, 256


def ntos(n):
    """A coordinate to 2 decimal places, without trailing zeros."""
    text = f"{n:.2f}".rstrip("0").rstrip(".")
    return "0" if text == "-0" else text


class Font:
    def __init__(self, name):
        self.font = TTFont(FONTS / name)
        self.glyphset = self.font.getGlyphSet()
        self.cmap = self.font.getBestCmap()
        self.upm = self.font["head"].unitsPerEm
        self.hmtx = self.font["hmtx"]
        self.cap_height = self.font["OS/2"].sCapHeight
        self.kern = {}
        if "kern" in self.font:
            for table in self.font["kern"].kernTables:
                self.kern.update(getattr(table, "kernTable", {}))

    def layout(self, text, size, tracking=0.0):
        """The glyphs of a line of text, with their offsets and advances, and
        the line's width."""
        scale = size / self.upm
        x, prev, glyphs = 0.0, None, []
        for char in text:
            glyph = self.cmap[ord(char)]
            if prev:
                x += self.kern.get((prev, glyph), 0) * scale
            glyphs.append((glyph, x, self.hmtx[glyph][0] * scale))
            x += self.hmtx[glyph][0] * scale + tracking
            prev = glyph
        return glyphs, x - tracking

    def outline(self, glyph, transform):
        pen = SVGPathPen(self.glyphset, ntos=ntos)
        self.glyphset[glyph].draw(TransformPen(pen, transform))
        return pen.getCommands()

    def bounds(self, glyph, transform):
        pen = BoundsPen(self.glyphset)
        self.glyphset[glyph].draw(TransformPen(pen, transform))
        return pen.bounds

    def text(self, text, size, x, y, tracking=0.0):
        """A path of a line of text on baseline y, and its ink's bounds."""
        scale = size / self.upm
        glyphs, _ = self.layout(text, size, tracking)
        parts, boxes = [], []
        for glyph, gx, _ in glyphs:
            transform = Transform(scale, 0, 0, -scale, x + gx, y)
            parts.append(self.outline(glyph, transform))
            if box := self.bounds(glyph, transform):
                boxes.append(box)
        box = (min(b[0] for b in boxes), min(b[1] for b in boxes),
               max(b[2] for b in boxes), max(b[3] for b in boxes))
        return " ".join(parts), box

    def fit(self, text, height, cx, cy):
        """A path of text scaled to the height of its ink, centered on a
        point."""
        _, (x0, y0, x1, y1) = self.text(text, 100, 0, 0)
        k = height / (y1 - y0)
        path, _ = self.text(text, 100 * k, cx - (x0 + x1) / 2 * k,
                            cy - (y0 + y1) / 2 * k)
        return path

    def arc(self, text, size, radius, angle, span):
        """A path of text along a circle around the seal's center, reading
        left to right, centered on an angle, and spaced out to span the
        angle `span` on either side of it."""
        scale = size / self.upm
        glyphs, width = self.layout(text, size)
        tracking = (2 * math.radians(span) * radius - width) / (len(glyphs) - 1)
        glyphs, width = self.layout(text, size, tracking)
        bottom = 90 < angle % 360 < 270
        parts = []
        for glyph, gx, adv in glyphs:
            along = (gx + adv / 2 - width / 2) / radius
            turn = math.radians(angle - 180) - along if bottom else \
                math.radians(angle) + along
            lift = -radius if not bottom else radius
            transform = (Transform().translate(CENTER, CENTER).rotate(turn)
                         .translate(-adv / 2, lift).scale(scale, -scale))
            parts.append(self.outline(glyph, transform))
        return " ".join(parts)


BOLD = Font("LiberationSerif-Bold.ttf")
HAND = Font("LaBelleAurore.ttf")


def polar(radius, angle):
    """The point at a radius and angle from the seal's center."""
    return (CENTER + radius * math.sin(math.radians(angle)),
            CENTER - radius * math.cos(math.radians(angle)))


def seal():
    step = 360 / SCALLOPS
    x, y = polar(EDGE_INNER, 0)
    edge = f"M{ntos(x)} {ntos(y)}"
    for i in range(SCALLOPS):
        cx, cy = polar(EDGE_OUTER, (i + 0.5) * step)
        x, y = polar(EDGE_INNER, (i + 1) * step)
        edge += f"Q{ntos(cx)} {ntos(cy)} {ntos(x)} {ntos(y)}"
    dots = "".join(
        f'<circle cx="{ntos(x)}" cy="{ntos(y)}" r="{DOTS["size"]}"/>'
        for x, y in (polar(DOTS["radius"], a) for a in DOTS["angles"]))
    text = f'{BOLD.arc(**TOP)} {BOLD.arc(**BOTTOM)}'
    e = HAND.fit("e", E["height"], CENTER + E["dx"], CENTER + E["dy"])
    rings = "".join(f'<circle cx="{CENTER:g}" cy="{CENTER:g}" r="{r}"/>'
                    for r in RINGS)
    return (f'<path d="{edge}Z" fill="{INK}"/>'
            f'<circle cx="{CENTER:g}" cy="{CENTER:g}" r="{FACE}" '
            f'fill="{PAPER}"/>'
            f'<g fill="none" stroke="{INK}" stroke-width="{RING_WIDTH}">'
            f'{rings}</g>'
            f'<g fill="{INK}">{dots}<path d="{text}"/><path d="{e}"/></g>')


def horizontal(name_fill):
    height, size = HORIZONTAL["height"], HORIZONTAL["size"]
    name, (_, _, x1, _) = BOLD.text("ENGROSS", size, 0, 0,
                                    tracking=size * HORIZONTAL["tracking"])
    # The name's capitals are centered on the seal's middle.
    x = height + HORIZONTAL["gap"]
    y = height / 2 + BOLD.cap_height * size / BOLD.upm / 2
    width = math.ceil(x + x1 + 4)
    body = (f'<g transform="scale({height / SIZE:g})">{seal()}</g>'
            f'<path transform="translate({ntos(x)} {ntos(y)})" d="{name}" '
            f'fill="{name_fill}"/>')
    return width, height, body


def svg(width, height, body):
    return (f'<svg xmlns="http://www.w3.org/2000/svg" '
            f'viewBox="0 0 {width:g} {height:g}" width="{width:g}" '
            f'height="{height:g}">\n<title>Engross</title>\n{body}\n</svg>\n')


def main(out):
    out.mkdir(parents=True, exist_ok=True)
    (out / "logo.svg").write_text(svg(SIZE, SIZE, seal()))
    (out / "logo-horizontal.svg").write_text(svg(*horizontal(INK)))
    (out / "logo-horizontal-white.svg").write_text(svg(*horizontal(WHITE)))
    for size in PNG_SIZES:
        subprocess.run(["rsvg-convert", "-w", str(size), "-h", str(size),
                        out / "logo.svg", "-o", out / f"logo-{size}.png"],
                       check=True)
    for name in "logo-horizontal", "logo-horizontal-white":
        for height in PNG_HEIGHTS:
            subprocess.run(["rsvg-convert", "-h", str(height),
                            out / f"{name}.svg",
                            "-o", out / f"{name}-{height}.png"], check=True)


if __name__ == "__main__":
    main(Path(sys.argv[1]) if len(sys.argv) > 1 else HERE)
