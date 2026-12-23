"""Tests of fonts.py: `python3 -m unittest discover tools`. Left out where fonttools is missing."""
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import fonts

try:
    import fontTools
    import pathops
    import uharfbuzz
except ImportError:
    fontTools = None

@unittest.skipIf(fontTools is None, 'fonttools, uharfbuzz and skia-pathops are not installed')
class Fonts(unittest.TestCase):
    def make(self, file, cubic):
        """A typeface with three letters: A is a square, B two squares that overlap, C a ring."""
        from fontTools.fontBuilder import FontBuilder
        from fontTools.pens.t2CharStringPen import T2CharStringPen
        from fontTools.pens.ttGlyphPen import TTGlyphPen

        def square(p, x, y, w):
            for i, at in enumerate(((x, y), (x, y + w), (x + w, y + w), (x + w, y))):
                p.lineTo(at) if i else p.moveTo(at)
            p.closePath()

        def ring(p, r, way):
            k = r * (0.5523 if cubic else 1)
            at = [((r, 0), (r, k), (k, r)), ((0, r), (-k, r), (-r, k)), ((-r, 0), (-r, -k), (-k, -r)), ((0, -r), (k, -r), (r, -k))]
            if way < 0:
                at = [((x, -y), (a, -b), (c, -d)) for (x, y), (a, b), (c, d) in at]
            move = lambda q: (q[0] + 350, q[1] + 350)
            p.moveTo(move(at[0][0]))
            for i in range(4):
                handles = [move(at[i][1]), move(at[i][2])] if cubic else [move(at[i][1])]
                (p.curveTo if cubic else p.qCurveTo)(*handles, move(at[(i + 1) % 4][0]))
            p.closePath()

        draw = {'.notdef': lambda p: None, 'A': lambda p: square(p, 0, 0, 700), 'B': lambda p: (square(p, 0, 0, 400), square(p, 300, 0, 400)), 'C': lambda p: (ring(p, 350, 1), ring(p, 200, -1))}
        fb = FontBuilder(1000, isTTF=not cubic)
        fb.setupGlyphOrder(list(draw))
        fb.setupCharacterMap({ord(c): c for c in 'ABC'} | {ord('光'): 'C'})
        glyphs = {}
        for name, shape in draw.items():
            pen = T2CharStringPen(750, None) if cubic else TTGlyphPen(None)
            shape(pen)
            glyphs[name] = pen.getCharString() if cubic else pen.glyph()
        if cubic:
            fb.setupCFF('Test', {}, glyphs, {})
        else:
            fb.setupGlyf(glyphs)
        fb.setupHorizontalMetrics({name: (750, 0) for name in draw})
        fb.setupHorizontalHeader(ascent=800, descent=-200)
        fb.setupNameTable({'familyName': 'Test', 'styleName': 'Regular'})
        fb.setupOS2(sCapHeight=700, sxHeight=500, version=4)
        fb.setupPost()
        fb.addOpenTypeFeatures('feature kern { pos A B -40; } kern;')
        fb.save(file)

    def test_letters_become_lines_and_bends(self):
        for cubic in (False, True):
            with self.subTest(cubic=cubic), tempfile.TemporaryDirectory() as d:
                self.make(f'{d}/font', cubic)
                self.assertEqual(fonts.convert(f'{d}/font', f'{d}/out.txt', '光'), (4, 1))
                rows = Path(d, 'out.txt').read_text().splitlines()
                self.assertEqual(rows[0], 'em 1000 700 500')
                self.assertIn('k 65 66 -40', rows)
                letter = {int(r.split()[1]): rows[i + 1 : i + 1 + int(r.split()[3])] for i, r in enumerate(rows) if r.startswith('g ')}
                self.assertEqual({chr(c): len(lines) for c, lines in letter.items()}, {'A': 1, 'B': 1, 'C': 2, '光': 2})
                # (only what the engine reads: a wrong word there is passed over in silence)
                self.assertLessEqual({w for lines in letter.values() for line in lines for w in line.split() if w.isalpha()}, {'M', 'L', 'Q'})
                self.assertGreaterEqual(sum(line.count('Q') for line in letter[67]), 8)

    def test_a_character_that_is_not_there_is_named(self):
        with tempfile.TemporaryDirectory() as d:
            self.make(f'{d}/font', False)
            with self.assertRaisesRegex(SystemExit, 'has no 影'):
                fonts.convert(f'{d}/font', f'{d}/out.txt', '光影')
            self.assertFalse(Path(d, 'out.txt').exists())


if __name__ == '__main__':
    unittest.main()
