"""Writes the letters the game is written in, `src/letters/*.rs`, from the fonts in
`scripts/letters`, which are free to use (OFL, their notes beside them).

    python scripts/letters.py

Needs `fonttools`, `shapely` and `uharfbuzz`. A letter is one closed outline in font
units, y down from the foot of the line: a hole, or a second piece such as the dot of an
i, is joined to the first by a line drawn there and back, which the winding rule fills
nothing for. Beside it is the same letter a little fatter, the shade it stands on over the
scene, in few points.
"""

import pathlib
import sys

import uharfbuzz as hb
from fontTools.pens.basePen import BasePen
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont
from shapely.geometry import MultiPolygon, Polygon
from shapely.geometry.polygon import orient
from shapely.ops import unary_union

ROOT = pathlib.Path(__file__).resolve().parent.parent
FONTS = ROOT / "scripts/letters"
OUT = ROOT / "src/letters"
# How far a line is from its curve at the most, in ems: a tenth of a pixel in a window of
# 1920 by 1080.
OFF = 0.002
# How much fatter the shade is, in ems: a pixel of the canvas.
FAT = 0.085

# The file, its font, the weight of one that has several, and what it is for.
FACES = [
    ("figtree_semi", "Figtree.ttf", 600),
    ("figtree_bold", "Figtree.ttf", 700),
    ("barlow", "BarlowSemiCondensed-SemiBold.ttf", None),
    ("barlow_title", "BarlowCondensed-Bold.ttf", None),
    ("courier", "CourierPrime-Bold.ttf", None),
]


class Outlines(BasePen):
    def __init__(self, glyphs, off):
        super().__init__(glyphs)
        self.done, self.off = [], off

    def _moveTo(self, p):
        self.done.append([p])

    def _lineTo(self, p):
        self.done[-1].append(p)

    def _curve(self, at):
        ends, mid = [at(0.0), at(1.0)], at(0.5)
        bend = max(abs(mid[i] - (ends[0][i] + ends[1][i]) / 2) for i in (0, 1))
        n = max(1, int((bend / self.off) ** 0.5 + 0.999))
        self.done[-1] += [at(k / n) for k in range(1, n + 1)]

    def _qCurveToOne(self, b, c):
        a = self._getCurrentPoint()
        self._curve(lambda t: tuple((1 - t) ** 2 * a[i] + 2 * t * (1 - t) * b[i] + t * t * c[i] for i in (0, 1)))

    def _curveToOne(self, b, c, d):
        a = self._getCurrentPoint()
        self._curve(
            lambda t: tuple(
                (1 - t) ** 3 * a[i] + 3 * t * (1 - t) ** 2 * b[i] + 3 * t * t * (1 - t) * c[i] + t**3 * d[i]
                for i in (0, 1)
            )
        )

    def _closePath(self):
        pass


def joined(pieces):
    """The pieces as one closed outline in whole units, y down."""
    rounded = []
    for piece in pieces:
        points = []
        for x, y in piece:
            p = (round(x), -round(y))
            if not points or points[-1] != p:
                points.append(p)
        while len(points) > 1 and points[0] == points[-1]:
            points.pop()
        if len(points) > 2:
            rounded.append(points)
    if not rounded:
        return []
    first, *rest = rounded
    out = list(first)
    if rest:
        out.append(first[0])
    for piece in rest:
        out += piece + [piece[0], first[0]]
    return out


def shade(pieces, em):
    """The letter fatter by `FAT`, its small holes closed."""
    # What is inside by the winding rule: the solid pieces less the holes.
    shapes = [Polygon(piece).buffer(0) for piece in pieces if len(piece) > 2]
    turns = [Polygon(piece).exterior.is_ccw for piece in pieces if len(piece) > 2]
    if not shapes:
        return []
    solid = turns[max(range(len(shapes)), key=lambda k: shapes[k].area)]
    ink = unary_union([shape for shape, turn in zip(shapes, turns) if turn == solid])
    for shape, turn in zip(shapes, turns):
        if turn != solid:
            ink = ink.difference(shape)
    fat = ink.buffer(FAT * em, quad_segs=3).simplify(0.012 * em)
    out = []
    for part in fat.geoms if isinstance(fat, MultiPolygon) else [fat]:
        part = orient(part)
        out.append(list(part.exterior.coords))
        out += [list(hole.coords) for hole in part.interiors if Polygon(hole).area > (0.12 * em) ** 2]
    return joined(out)


def face(name, file, weight):
    font = TTFont(FONTS / file)
    if weight:
        font = instantiateVariableFont(font, {"wght": weight})
    glyphs, names, em = font.getGlyphSet(), font.getBestCmap(), font["head"].unitsPerEm
    letters = []
    for code in range(32, 127):
        pen = Outlines(glyphs, OFF * em)
        glyphs[names[code]].draw(pen)
        letters.append((code, round(glyphs[names[code]].width), joined(pen.done), shade(pen.done, em)))
    # How much nearer two letters stand than their widths say.
    shaper = hb.Font(hb.Face((FONTS / file).read_bytes()))
    if weight:
        shaper.set_variations({"wght": weight})

    def wide(text):
        run = hb.Buffer()
        run.add_str(text)
        run.guess_segment_properties()
        hb.shape(shaper, run, {"liga": False, "calt": False, "kern": True})
        return sum(at.x_advance for at in run.glyph_positions)

    alone = {code: wide(chr(code)) for code in range(33, 127)}
    pairs = []
    for a in range(33, 127):
        for b in range(33, 127):
            by = wide(chr(a) + chr(b)) - alone[a] - alone[b]
            if abs(by) >= 0.012 * em:
                pairs.append((a, b, by))
    cap = -min(y for _, y in letters[ord("H") - 32][2])
    text = f"// Written by scripts/letters.py from {file} (OFL). Do not edit.\n\nuse super::{{Face, Letter}};\n\n"
    text += f"pub static FACE: Face = Face {{\n    em: {em},\n    cap: {cap},\n    letters: &[\n"
    listed = lambda points: ", ".join(f"({x}, {y})" for x, y in points)
    for code, wide_, ink, fat in letters:
        shown = chr(code) if code != 32 else "space"
        text += f"        // {shown}\n        Letter {{ wide: {wide_}, ink: &[{listed(ink)}], shade: &[{listed(fat)}] }},\n"
    text += "    ],\n    pairs: &[\n"
    for a, b, by in pairs:
        text += f"        ({a}, {b}, {by}),\n"
    text += "    ],\n};\n"
    (OUT / f"{name}.rs").write_text(text, encoding="utf-8", newline="\n")
    most = max(len(ink) for *_, ink, _ in letters)
    print(name, "em", em, "cap", cap, "points", sum(len(i) for *_, i, _ in letters), "+", sum(len(f) for *_, f in letters), "most", most, "pairs", len(pairs), len(text), "bytes")


for one in FACES:
    if len(sys.argv) < 2 or one[0] in sys.argv[1:]:
        face(*one)
