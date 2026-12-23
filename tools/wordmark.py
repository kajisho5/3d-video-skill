"""Writes the name of this repository as outlines, for the README: brand/wordmark-{black,white}.svg (GitHub loads no fonts)."""
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
NAME = '3d-video-skill'


def main():
    rows = iter((ROOT / 'assets/fonts/bold.txt').read_text().splitlines())
    glyphs, kern, em, cap = {}, {}, 1000.0, 700.0
    for row in rows:
        w = row.split()
        if w[0] == 'em':
            em, cap = float(w[1]), float(w[2])
        elif w[0] == 'g':
            glyphs[chr(int(w[1]))] = (float(w[2]), [next(rows) for _ in range(int(w[3]))])
        elif w[0] == 'k':
            kern[chr(int(w[1])) + chr(int(w[2]))] = float(w[3])
    x, path = 0.0, []
    for i, c in enumerate(NAME):
        x += kern.get(NAME[i - 1:i + 1], 0.0) if i else 0.0
        for line in glyphs[c][1]:
            out, numbers = [], []
            for word in line.split():
                if word.isalpha():
                    out.append(word)
                    numbers = []
                else:
                    numbers.append(float(word))
                    # (a font's y goes up, a picture's down)
                    out.append(f'{numbers[-1] + x:.0f}' if len(numbers) % 2 else f'{cap - numbers[-1]:.0f}')
            path.append(' '.join(out) + ' Z')
        x += glyphs[c][0]
    top, bottom = -0.12 * cap, 1.12 * cap
    for name, colour in (('black', '#111113'), ('white', '#FFFFFF')):
        svg = f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 {top:.0f} {x:.0f} {bottom - top:.0f}" role="img" aria-label="{NAME}"><path fill="{colour}" d="{" ".join(path)}"/></svg>\n'
        (ROOT / f'brand/wordmark-{name}.svg').write_text(svg)
        print(f'brand/wordmark-{name}.svg')


if __name__ == '__main__':
    main()
