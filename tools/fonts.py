#!/usr/bin/env python3
# /// script
# requires-python = ">=3.10"
# dependencies = ["fonttools", "uharfbuzz", "skia-pathops", "brotli"]
# ///
"""Turns a typeface into outlines a film can use: `k.face("name.txt")` reads the file this writes.

    python3 tools/fonts.py NotoSansJP.ttf films/my-film/jp.txt --text "光を1本ずつ" --axis wght=900

It takes a .ttf, .otf, .ttc or .woff2, fixed or variable. The file holds the Latin letters, figures and signs that the
typeface has, and every character of --text: Japanese and other large typefaces need that list, as all of their characters
would make a file of many megabytes. Run it again when the words change.

It needs fonttools, uharfbuzz, skia-pathops and brotli. `uv run tools/fonts.py ...` fetches them by itself; without uv:

    python3 -m venv .venv && .venv/bin/pip install fonttools uharfbuzz skia-pathops brotli

Outlines are a copy of the typeface: publish them only if its licence allows that (the SIL Open Font License does).
"""
import argparse
import io
import string
import sys
from pathlib import Path

LATIN = string.ascii_letters + string.digits + " .,:;!?+-×%/&()'\"=<>_#@→·—–[]{}*"


def one_font(file, number, axes, wanted):
    """The typeface with these characters only, at these values of its axes, no letter drawn over itself."""
    from fontTools import subset
    from fontTools.ttLib import TTFont, TTLibError
    from fontTools.ttLib.removeOverlaps import removeOverlaps
    from fontTools.varLib import instancer

    try:
        font = TTFont(file, fontNumber=number)
    except (OSError, TTLibError) as e:
        sys.exit(f'fonts: {file} cannot be read: {e}')
    options = subset.Options(layout_features=['kern'], notdef_outline=True, hinting=False)
    few = subset.Subsetter(options)
    few.populate(text=''.join(wanted))
    few.subset(font)
    if 'fvar' in font:
        have = {a.axisTag: a for a in font['fvar'].axes}
        for tag, value in axes.items():
            if tag not in have:
                sys.exit(f'fonts: {file} has no axis {tag}. It has {", ".join(have)}')
            if not have[tag].minValue <= value <= have[tag].maxValue:
                sys.exit(f'fonts: {tag} goes from {have[tag].minValue:g} to {have[tag].maxValue:g}')
        font = instancer.instantiateVariableFont(font, {t: axes.get(t, a.defaultValue) for t, a in have.items()})
    elif axes:
        sys.exit(f'fonts: {file} is not a variable typeface: --axis means nothing to it')
    removeOverlaps(font)
    font.flavor = None
    return font


def outline(glyphs, name, em):
    """A letter's lines, each a list of (what, x, y ...): M where it begins, L a straight piece, Q a bend."""
    from fontTools.pens.cu2quPen import Cu2QuPen
    from fontTools.pens.recordingPen import DecomposingRecordingPen

    pen = DecomposingRecordingPen(glyphs)
    # (.otf bends have two handles; the engine knows those with one)
    glyphs[name].draw(Cu2QuPen(pen, em * 0.0005))
    lines, line = [], []
    middle = lambda a, b: ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2)
    for what, points in pen.value:
        if what == 'moveTo':
            line = [('M', points[0])]
        elif what == 'lineTo':
            line.append(('L', points[0]))
        elif what == 'qCurveTo':
            points = list(points)
            if points[-1] is None:  # (a line that has no point of its own, only handles)
                start = middle(points[-2], points[0])
                line, points = [('M', start)], points[:-1] + [start]
            if len(points) == 1:
                line.append(('L', points[0]))
            for i in range(len(points) - 1):
                line.append(('Q', points[i], points[-1] if i == len(points) - 2 else middle(points[i], points[i + 1])))
        elif what in ('closePath', 'endPath'):
            lines.append(line)
    return lines


def kerning(font, have):
    """The pairs that stand nearer together or farther apart than their widths say."""
    import uharfbuzz as hb

    file = io.BytesIO()
    font.save(file)
    face = hb.Font(hb.Face(hb.Blob(file.getvalue())))

    def advance(s):
        b = hb.Buffer()
        b.add_str(s)
        b.guess_segment_properties()
        hb.shape(face, b, {'kern': True, 'liga': False, 'calt': False})
        return b.glyph_positions[0].x_advance

    for a in have:
        alone = advance(a)
        for b in have:
            if k := advance(a + b) - alone:
                yield a, b, k


def convert(file, out, text='', axes=None, number=0):
    wanted = list(dict.fromkeys(LATIN + ''.join(c for c in text if c.isprintable())))
    font = one_font(file, number, axes or {}, wanted)
    names, glyphs, em = font.getBestCmap(), font.getGlyphSet(), font['head'].unitsPerEm
    missing = [c for c in dict.fromkeys(text) if c.isprintable() and ord(c) not in names]
    if missing:
        sys.exit(f'fonts: {file} has no {" ".join(missing)}')
    have = [c for c in wanted if ord(c) in names]
    os2 = font['OS/2']
    cap, small = getattr(os2, 'sCapHeight', 0) or round(em * 0.7), getattr(os2, 'sxHeight', 0) or round(em * 0.5)
    rows = [f'em {em} {cap} {small}']
    for c in have:
        lines = outline(glyphs, names[ord(c)], em)
        rows.append(f'g {ord(c)} {glyphs[names[ord(c)]].width} {len(lines)}')
        rows += [' '.join(x[0] + ' ' + ' '.join(f'{n:.1f}' for p in x[1:] for n in p) for x in line) for line in lines]
    pairs = [f'k {ord(a)} {ord(b)} {k}' for a, b, k in kerning(font, have)]
    Path(out).write_text('\n'.join(rows + pairs) + '\n')
    return len(have), len(pairs)


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument('font', help='the typeface')
    p.add_argument('out', help='the file to write, in the folder of the film')
    p.add_argument('--text', default='', help='characters that must be there besides the Latin ones: paste all words of the film')
    p.add_argument('--axis', action='append', default=[], metavar='TAG=VALUE', help='of a variable typeface: wght=900, wdth=125 ...')
    p.add_argument('--number', type=int, default=0, help='which typeface of a .ttc (0: the first)')
    a = p.parse_args()
    try:
        axes = {t: float(x) for t, x in (one.split('=') for one in a.axis)}
    except ValueError:
        p.error('--axis is written like wght=900')
    try:
        letters, pairs = convert(a.font, a.out, a.text, axes, a.number)
    except ImportError as e:
        sys.exit(f'fonts: {e.name} is missing. Use `uv run tools/fonts.py ...`, or see --help')
    print(f'{a.out}: {letters} characters, {pairs} pairs')


if __name__ == '__main__':
    main()
