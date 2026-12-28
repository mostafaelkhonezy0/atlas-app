"""Writes crates/rf-app/assets/atlas-wordmark.svg: Atlas's mark beside the name.

The mark is a peak with a horizon bar (atlas.svg). The name is set as outlines from Bricolage
Grotesque (SIL OFL 1.1, assets/fonts/OFL.txt), so the wordmark needs no font installed anywhere it is
drawn. Flat by design: no gradient, no gloss, no shadow. Usage: python tools/make_wordmark.py
"""
import os

from fontTools.misc.transform import Transform
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.ttLib import TTFont

ASSETS = os.path.join(os.path.dirname(__file__), "..", "crates", "rf-app", "assets")
FONT = os.path.join(ASSETS, "fonts", "BricolageGrotesque96pt-SemiBold.otf")
INK = "#1b1a1f"
ACCENT = "#f97316"
DARK = "#16161a"
NAME = "Atlas"

HEIGHT = 1000.0
MARK = 560.0
GAP = 120.0
SIZE = 620.0


def mark_paths(box, inset):
    """The peak and its bar, scaled to sit inside a `box` square with `inset` margin."""
    s = (box - 2 * inset) / 1024.0

    def pt(x, y):
        return f"{x * s + inset:.1f},{y * s + inset:.1f}"

    peak = (f"M {pt(512,186)} L {pt(896,812)} L {pt(700,812)} L {pt(512,470)} "
            f"L {pt(324,812)} L {pt(128,812)} Z")
    bar = f"M {pt(356,648)} L {pt(668,648)} L {pt(668,744)} L {pt(356,744)} Z"
    return peak, bar


def glyph_paths(word):
    font = TTFont(FONT)
    glyphs = font.getGlyphSet()
    cmap = font.getBestCmap()
    hmtx = font["hmtx"]
    scale = SIZE / font["head"].unitsPerEm
    x = 0.0
    parts = []
    for ch in word:
        name = cmap.get(ord(ch))
        if name is None:
            raise SystemExit(f"no glyph for {ch!r}")
        pen = SVGPathPen(glyphs)
        glyphs[name].draw(TransformPen(pen, Transform().translate(x, 0).scale(scale, -scale)))
        parts.append(pen.getCommands())
        x += hmtx[name][0] * scale
    return parts, x


def main():
    parts, width = glyph_paths(NAME)
    peak, bar = mark_paths(MARK, MARK * 0.07)
    top = (HEIGHT - MARK) / 2
    tx = MARK + GAP
    baseline = HEIGHT / 2 + SIZE * 0.355
    total = tx + width
    body = [
        f'  <rect x="0" y="{top:.1f}" width="{MARK:.0f}" height="{MARK:.0f}" '
        f'rx="{MARK * 0.226:.0f}" fill="{DARK}"/>',
        f'  <path d="{peak}" fill="#ffffff"/>',
        f'  <path d="{bar}" fill="{ACCENT}"/>',
        f'  <g transform="translate({tx:.1f},{baseline:.1f})">',
    ]
    body += [f'    <path d="{d}" fill="{INK}"/>' for d in parts]
    body.append("  </g>")
    out = (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {round(total)} {round(HEIGHT)}">\n'
           '<!-- Atlas wordmark: the mark and the name as outlines (Bricolage Grotesque, SIL OFL 1.1,\n'
           '     see assets/fonts/OFL.txt). Drawn for Atlas. -->\n'
           + "\n".join(body) + "\n</svg>\n")
    path = os.path.join(ASSETS, "atlas-wordmark.svg")
    open(path, "w", encoding="utf-8", newline="\n").write(out)
    print(f"{path}: {total:.0f} x {HEIGHT:.0f}")


if __name__ == "__main__":
    main()
