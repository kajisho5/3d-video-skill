# Everything a scene is made of

Contents: [The shape of a film](#the-shape-of-a-film) · [Space](#space) · [Shapes](#shapes) · [Materials](#materials) ·
[Light](#light) · [Camera](#camera) · [Movement](#movement) · [Words over the picture](#words-over-the-picture) ·
[Typefaces](#typefaces) · [Pictures and screens](#pictures-and-screens) · [The look](#the-look) · [Fields of a scene](#fields-of-a-scene)

The code is the last word: `engine/src/kit.rs` (shapes, materials, light, words), `motion.rs` (camera, movement), `math.rs`.

## The shape of a film

```rust
use film::prelude::*;

const BAR: f32 = 1.6; // 150 beats a minute
const BEAT: f32 = BAR / 4.;

fn main() {
    film::run!(kit, &[("drop", 2. * BAR, drop), ("end", 6. * BAR, end)])
}

/// Made once, before the first frame. Everything has a name.
fn kit(k: &mut Kit) {
    k.soft("42", "42", 1.0, 0.42);
}

/// A shot: what there is to see `t` seconds after it began.
fn drop(k: &Kit, t: f32) -> Scene {
    let mut s = Scene::new(camera(v(-0.9, 0.7, 5.4), v(0., 0.5, 0.), 34.));
    s.studio(WARM, 0.20, 1.6);
    s.lamps();
    k.put(&mut s, "42", v(0., fall(t, BEAT, 0.25), 0.), M3::ry(-0.16), 1.3, enamel(colour(0xFF4A1A)));
    k.say(&mut s, t, Say { text: "Things have weight.", y: 900., size: 72., from: BEAT, to: 2. * BAR - 0.05, ..SAY });
    s
}
```

A shot is called twice for each frame, when the shutter opens and when it closes; what moved between is blurred. So it must depend on
`t` alone and always put the same things in the same order.

## Space

`v(x, y, z)`: x to the right, y up, z towards the camera. The floor is y = 0, a big letter is about 1 high, angles are radians (`PI`, `TAU`).
Turns: `M3::I` (none), `M3::rx(a)`, `M3::ry(a)`, `M3::rz(a)`, `M3::rot(axis, a)`; `a.mm(&b)` turns by b, then by a.
`m.mul(p)` turns a point: a thing of several parts is put together as `at + m.mul(part)`, each part turned by `m`.

## Shapes

Made in `kit`, put into a scene with `k.put(&mut s, "name", at, turn, size, material)`:

| | |
|---|---|
| `k.soft("n", "42", 1.0, 0.42)` | big words or a number with wide soft edges: height of a capital, thickness. Always the typeface HEAVY |
| `k.words("n", BOLD, "text", 0.24, 0.10)` | words in any typeface. They stand on y = 0, their middle at x = 0 |
| `k.outline("n", &[outer, hole(inner)], 0.24, 0.05)` | any outline, thickness and roundness of the edge. Lies in the x-y plane round its own middle. Outer lines run against the clock, holes are turned round by `hole(...)` |
| `k.turned("n", &[[0., 0.], [0.3, 0.], ...])` | turned on a lathe: the line from the bottom to the top as [distance from the axis, height] |
| `k.ball("n")` | a ball of radius 1 |

Outlines: `circle(radius, points)`, `plate(width, height, corner)`, `arc(&mut line, x, y, radius, from, to, steps)`, or points of your own
(`Vec<[f32; 2]>`). `k.width("n")` is how wide words are: `let size = 2.6 / k.width("n");` makes them 2.6 wide.

Straight into a scene, without a name: `s.cube(at, turn, half, material)` (`half`: from the middle to the sides, `V3::ONE * 0.4`),
`s.round(at, turn, radius, half_thickness, hole, material)` (a coin or a disc that lies flat; `hole` in parts of the radius).

Thousands of cubes are fine: a scene with many things is hardly slower than one with few.

## Materials

| | |
|---|---|
| `enamel(colour(0xFF4A1A))` | baked paint under a clear coat, finely scratched: the best for the one colour of a film |
| `satin(colour(0xF2F0EA))` | paint with a softer shine |
| `brushed(0.55)` | brushed steel |
| `metal(colour(0xFFD27A), 0.2)` | gold; `metal(V3::ONE * 0.9, 0.03)` is a mirror. The last number: 0 is polished, 1 dull |
| `black_glass()` | black, sharp reflections. On the dark floor only its edges show |
| `stone(0.3)` | concrete, 0.1 dark to 0.4 light |
| `rust_to(colour(..), front)` | rust that becomes enamel: along the shape's own x axis all before `front` is enamel. Move `front` with time |
| `glow(colour(..), 4.)` | shines and is nothing else. It lights nothing by itself: put a `bulb` or a `lamp` there |
| `disc()` | the side of a CD that is read, for `s.round` |
| `plain(colour(..), 0.5)` | nothing but a colour. Looks like a computer's: use it for small things |

`colour(0x17D16A)` is for things and lamps, `ink(0x17D16A)` for words over the picture. A few words on every face of a box:
`k.print("n", "play", "")` in `kit`, then `s.cube(.., enamel(..).print(k.printed("n")))`.

## Light

- `s.studio(room, bright, turn)`: a photographed room that lights the scene and is mirrored in it, never seen itself. `ROUND` (a big round lamp
  and a tall one), `ROOF` (a cloth of light above), `WARM` (a warm roof and tubes), `SOFT` (from all sides). `bright`: 0.1 dark, 0.2 usual, 1 day.
  `turn`, in radians, decides where the reflections run over the edges: try some.
- `s.lamps()`: five soft lamps round the middle of the stage. Nearly always wanted.
- `s.lamp(at, to, wide, high, light)`: one more, that shines from `at` towards `to`; `light` like `v(20., 19., 18.)`. The larger, the softer its shadows
  and the more light. For a desk lamp or a spot from above too.
- `s.bulb(at, size, light)`: a small square light that is not seen itself. It shines to the front and to the back only, not down or sideways, and what it
  gives grows with the square of `size`: at 0.1 it takes a `light` in the hundreds to be a lamp.

`s.lights.clear()` and fewer lamps give a darker, harder picture.

## Camera

`camera(from, to, fov)`: `to` is what is sharp and in the middle, `fov` is how high it sees in degrees: 30 to 36 look like a photograph of
a thing, 20 flattens, 50 exaggerates. Its fields can be changed: `lens` (0.012; larger blurs what is not in focus), `focus`, `roll`.

- `from + hand(t)`: the small unrest of a hand; `from + jolt(t, land, 0.06, 21)`: shaken by a blow at `land` (strength, any number).
- `v(mix(-1.6, -0.7, on), 0.7, 5.)` with `on = out_cubic(t / length)`: a drive that comes to rest.
- `fit(cam, &points, x0, x1, k.wide)`: moves the camera until the points lie between two columns of the frame.
- `place(&cam, point, k.wide)`: where a point is seen, for words that belong to a thing: `Some((x, y, pixels_in_one_unit))`.

In a square picture a subject about 2.6 wide fills the frame at a distance of 5 with a `fov` of 34. Words need the lowest third: aim so that the
subject stands at two thirds of the height, as in the shot above, by looking at a point near its middle or lower.

## Movement

All are functions of `t`; `land`, `t0` are moments of the shot. Put them on beats.

| | |
|---|---|
| `fall(t, land, up)` | height of a thing that lands at `land` and bounces: `up` 0.2 for steel, 2 for a ball. It is 1.2 high half a second before it lands and 4.9 a whole one: if the shot begins later than that, the thing hangs in the picture at the cut. Then use `2.5 * fall(...)`, or let the shot begin earlier |
| `toss(i, from, speed, r, t - land)` | a small box thrown over the floor: gives (where, how turned). `i` makes each different. For cubes: a flat thing may come to rest on its edge |
| `hit(t, t0, k)` | 1 at `t0`, then dying away; `k` 4 slow, 14 quick. For flashes, glows, shakes |
| `key(t, &[(0., a), (0.8, b), (1.6, c)])` | a smooth way through points, at rest at both ends |
| `smooth(a, b, t)` | 0 before a, 1 after b, soft at both ends; `lin` is the same without softness |
| `out_cubic(x)`, `out_expo(x)`, `in_cubic(x)`, `in_out(x)`, `out_back(x, 1.7)` | the way from 0 to 1 for x from 0 to 1: slowing down, abruptly so, speeding up, both, a little too far and back |
| `mix(a, b, x)`, `mix3(a, b, x)` | from a to b, numbers and points |
| `hf2(i, seed)` | a number from 0 to 1 for thing `i`, always the same: chance that can be drawn again |
| `wob(t, seed)` | slow unrest from -1 to 1 |

A ball of radius `r` that rolls to `x` is turned by `M3::rz(-x / r)`.

## Words over the picture

`k.say(&mut s, t, Say { text: "No GPU.", y: 900., size: 84., from: 0.4, to: 3.1, ..SAY })`

The frame is 1080 high and `k.wide` wide (1080 for a square, 1920 for 16:9), whatever size is drawn. `x`, `y`: the left end of the foot of the
letters; `size`: height of a capital, made smaller if the line would not fit; `face`, `colour: ink(..)`, `align: Align::Centre` with
`x: k.wide * 0.5`, `track` (room between letters). Letters rise one after another from `from` and are gone at `to`.

`check` asks for: capitals at least 25 high in a square; half a second and then a second for every three words (Japanese and Chinese: four
characters), with all of the line there. Darken the picture behind words: `s.look.low = 0.9; s.look.lows = (0.66, 0.86); s.look.lowr = 0.;`

## Typefaces

Heavy, for big words: `NARROW`, `HEAVY`, `WIDE`. For lines: `BOLD`, `MEDIUM`, `TALL` (narrow). For what is typed: `MONO`, `MONO_BOLD`. They have the
Latin letters without accents, figures and common signs.

Any other typeface, Japanese for example, is made with `tools/fonts.py` from a font file and the characters the film needs:

```bash
uv run tools/fonts.py NotoSansJP.ttf films/my-film/jp.txt --text "光を1本ずつ追う" --axis wght=900
```

(Without [uv](https://docs.astral.sh/uv/): `python3 -m venv .venv && .venv/bin/pip install fonttools uharfbuzz skia-pathops brotli`, then
`.venv/bin/python tools/fonts.py ...`.) Then, in `kit`, where typefaces of your own are numbered from 8 on in the order they are loaded:

```rust
const JP: usize = 8;

fn kit(k: &mut Kit) {
    k.face("jp.txt");
    k.words("light", JP, "光を追う", 0.6, 0.2);
}
```

and `Say { text: "光を1本ずつ追う", face: JP, ..SAY }`. A letter that is missing stops the program and is named: add it to `--text` and run
the tool again. Japanese characters come out about a fifth higher than `size`. Use typefaces whose licence allows it, those of
[Google Fonts](https://fonts.google.com) for example, and keep the licence with the film.

## Pictures and screens

`k.picture("app", "app.png")` in `kit` reads a picture from the film's folder (a video: its first frame).
`k.screen(&mut s, "app", at, turn, wide, 0.6)` stands it on a plate of black glass; the last number is how much it shines.

## The look

`s.look.` and:

| | |
|---|---|
| `flash` | 0 to 1, a burst of light: `0.35 * hit(t, land, 14.)`; 0.9 for the last blow of a bright picture. Over a dark one it is a grey veil: 0.2 |
| `fade` | 1, down to 0 for black: `1. - smooth(5.4, 7.2, t)` at the end. Words over the picture are not darkened: let their `to` end with it |
| `low`, `lows`, `lowr` | how much darker the foot of the picture is, from where to where (0 top, 1 bottom), and how much of that is taken back at the right |
| `high`, `highs` | the same for the top |
| `exp` | brightness, 1 |
| `bloom`, `streak`, `halo` | light that spills round what is bright: 0.10, 0.05, 0.05 |
| `vig`, `grain`, `ca`, `sat`, `split`, `tint` | dark corners, film grain, colour fringes, strength of colour, cold darks and warm lights, a colour over all |
| `shaft` | rays from a point of the picture: `Some((0.5, 0.3, 0.6, 0.5))`: x, y, strength, length |

## Fields of a scene

`Scene::new(cam)` gives a dark stage with a polished floor. `s.floor = None` takes the floor away. `s.fog = (colour, amount)` and `s.vol` are the
air: `s.vol = 0.` for none, more for beams of light. `s.depth` is how often light may be thrown on (5); fewer is faster and darker.
