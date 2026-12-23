//! What a film is made of: shapes, typefaces and pictures, made once (`Kit`), and what they are made of (enamel, steel, stone ...).
//! A `Scene` is put together from them anew for every frame.
//!
//! Lengths: the floor is y = 0, the camera looks along -z, a big letter is about 1 high.
//! Words over the picture are placed on a frame 1080 high and `Kit::wide` wide, whatever size is drawn.
use crate::{font::*, math::*, post::*, rt::*};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The typefaces (assets/fonts). Heavy ones for big words and numbers, from narrow to wide:
pub const NARROW: usize = 0;
pub const HEAVY: usize = 1;
pub const WIDE: usize = 2;
/// quieter ones for lines of text:
pub const BOLD: usize = 3;
pub const MEDIUM: usize = 4;
pub const TALL: usize = 5;
/// and for what is typed:
pub const MONO: usize = 6;
pub const MONO_BOLD: usize = 7;
const FACES: [&str; 8] = ["narrow", "heavy", "wide", "bold", "medium", "tall", "mono", "mono-bold"];

/// A colour as it is written (0x17D16A), for things and lamps: as light.
pub fn colour(hex: u32) -> V3 {
    let c = ink(hex);
    let f = |x: f32| if x <= 0.04045 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) };
    v(f(c.x), f(c.y), f(c.z))
}
/// A colour as it is written, for words over the picture: as ink.
pub fn ink(hex: u32) -> V3 {
    v((hex >> 16 & 255) as f32, (hex >> 8 & 255) as f32, (hex & 255) as f32) * (1. / 255.)
}

/// An even surface: 0.1 is a polished one, 0.8 a dull one.
pub fn plain(colour: V3, rough: f32) -> Mat {
    mat(colour, 0., rough).bev(0.004)
}
/// Paint baked on metal under a clear coat, a little uneven, with fine scratches.
pub fn enamel(colour: V3) -> Mat {
    mat(colour, 0.12, 0.33).coat(1., 0.035).kind(4).gem(0.07, 0.010).emit(colour * 0.05)
}
/// Paint with a softer shine.
pub fn satin(colour: V3) -> Mat {
    mat(colour, 0., 0.32).coat(1., 0.06).kind(4)
}
/// Brushed metal; `light` is how much it throws back: 0.55 for steel.
pub fn brushed(light: f32) -> Mat {
    mat(v(light, light * 1.01, light * 1.03), 1., 0.36).kind(7).bev(0.005)
}
/// Any other metal: gold is `metal(colour(0xFFD27A), 0.2)`, a mirror `metal(V3::ONE * 0.9, 0.03)`.
pub fn metal(colour: V3, rough: f32) -> Mat {
    mat(colour, 1., rough).bev(0.004)
}
pub fn black_glass() -> Mat {
    mat(v(0.013, 0.013, 0.014), 0., 0.35).coat(1., 0.05).kind(6)
}
/// Concrete: 0.1 is dark, 0.4 is light.
pub fn stone(light: f32) -> Mat {
    mat(v(light, light, light * 1.03), 0., 0.7).kind(3).bev(0.006)
}
/// Rust that turns into enamel: along the shape's own x axis everything before `front` is enamel already. Move `front` to show it happen.
pub fn rust_to(colour: V3, front: f32) -> Mat {
    enamel(colour).kind(5).par(v(front, 0., 0.)).emit(colour * 6.)
}
/// Something that shines and is nothing else. To light what is near it, put a `Scene::bulb` there too.
pub fn glow(colour: V3, strength: f32) -> Mat {
    mat(V3::O, 0., 1.).emit(colour * strength).kind(2).noshade()
}
/// The side of a disc that is read, with its rainbow: for `Scene::round`.
pub fn disc() -> Mat {
    mat(v(0.86, 0.87, 0.90), 1., 0.13).kind(1)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Align {
    Left,
    Centre,
    Right,
}
/// A line of words over the picture, there from `from` to `to` (seconds of the shot). Change what you need: `Say { text: "No GPU.", y: 900., ..SAY }`.
#[derive(Clone, Copy, Debug)]
pub struct Say<'a> {
    pub text: &'a str,
    pub face: usize,
    /// where the line begins (or its middle, or its end: `align`), and the foot of its letters
    pub x: f32,
    pub y: f32,
    /// how high a capital is, at most: a line too long for the frame gets smaller
    pub size: f32,
    pub from: f32,
    pub to: f32,
    pub colour: V3,
    pub align: Align,
    /// more or less room between the letters, in parts of their size
    pub track: f32,
}
pub const SAY: Say<'static> = Say { text: "", face: BOLD, x: MARGIN, y: 952., size: 60., from: 0., to: f32::MAX, colour: v(0.96, 0.96, 0.94), align: Align::Left, track: 0. };
/// How far words stay from the sides of the frame.
pub const MARGIN: f32 = 64.;

pub struct Kit {
    /// how wide the frame is when it is 1080 high: 1080 for a square, 1920 for 16:9
    pub wide: f32,
    pub fonts: Vec<Font>,
    pub meshes: Vec<Mesh>,
    pub prints: Vec<Print>,
    pub pics: Vec<Pic>,
    shapes: HashMap<String, (u16, f32)>,
    printed: HashMap<String, usize>,
    pictures: HashMap<String, usize>,
    folder: PathBuf,
}
fn named<'a, T>(all: &'a HashMap<String, T>, what: &str, name: &str) -> &'a T {
    all.get(name).unwrap_or_else(|| {
        let mut have: Vec<_> = all.keys().map(String::as_str).collect();
        have.sort();
        panic!("no {what} is called {name:?}. Those made for this film: {}", have.join(", "))
    })
}

/// a letter the typeface does not have would be left out without a word
fn must_have(font: &Font, text: &str) {
    for c in text.chars() {
        assert!(font.g.contains_key(&(c as u32)), "the typeface has no {c:?} (in {text:?}): tools/fonts.py makes others");
    }
}

/// Making things, once, before the film begins.
impl Kit {
    pub fn new(assets: &Path, folder: &Path, wide: f32) -> Kit {
        let fonts = FACES.iter().map(|f| Font::load(&assets.join("fonts").join(format!("{f}.txt")).to_string_lossy())).collect();
        Kit { wide, fonts, meshes: vec![], prints: vec![], pics: vec![], shapes: HashMap::new(), printed: HashMap::new(), pictures: HashMap::new(), folder: folder.into() }
    }
    fn add(&mut self, name: &str, t: Tris, width: f32) {
        self.shapes.insert(name.into(), (self.meshes.len() as u16, width));
        self.meshes.push(Mesh::new(&t));
    }
    /// Another typeface: a file made by tools/fonts.py, in the film's folder. Gives its number.
    pub fn face(&mut self, file: &str) -> usize {
        self.fonts.push(Font::load(&self.folder.join(file).to_string_lossy()));
        self.fonts.len() - 1
    }
    /// Words as one solid: `high` is a capital's height, `deep` its thickness. They stand on y = 0, their middle at x = 0.
    pub fn words(&mut self, name: &str, face: usize, text: &str, high: f32, deep: f32) {
        must_have(&self.fonts[face], text);
        let mut t = Tris::default();
        let w = self.fonts[face].words(text, high, deep, high * 0.045, 0., &mut t);
        self.add(name, t, w)
    }
    /// Big words or a number with wide, soft edges that catch the light.
    pub fn soft(&mut self, name: &str, text: &str, high: f32, deep: f32) {
        must_have(&self.fonts[HEAVY], text);
        let mut t = Tris::default();
        let w = self.fonts[HEAVY].soft(text, high, deep, high * 0.097, high * 0.055, 0.005, &mut t);
        self.add(name, t, w)
    }
    /// Any outline (outer lines against the clock, holes with it: `hole`), `deep` thick, its edges rounded. See `plate`, `circle`, `arc`.
    pub fn outline(&mut self, name: &str, lines: &[Vec<P2>], deep: f32, edge: f32) {
        let mut t = Tris::default();
        extrude(lines, deep, edge, &mut t, 0.);
        self.add(name, t, 0.)
    }
    /// A shape turned round the y axis, as on a lathe: its line from the bottom to the top as [how far from the axis, how high].
    pub fn turned(&mut self, name: &str, line: &[P2]) {
        let mut t = Tris::default();
        lathe(line, 96, &mut t);
        self.add(name, t, 0.)
    }
    /// A ball, 1 from its middle to its skin.
    pub fn ball(&mut self, name: &str) {
        let line: Vec<P2> = (0..=48).map(|i| ((i as f32 / 48. - 0.5) * std::f32::consts::PI).sin_cos()).map(|(s, c)| [c.max(0.), s]).collect();
        self.turned(name, &line)
    }
    /// A picture for a `screen`: any file ffmpeg reads (of a video its first frame), in the film's folder.
    pub fn picture(&mut self, name: &str, file: &str) {
        let path = self.folder.join(file);
        let o = Command::new("ffmpeg").args(["-v", "error", "-i"]).arg(&path).args(["-frames:v", "1", "-f", "image2pipe", "-c:v", "ppm", "-"]).output().expect("ffmpeg is needed");
        assert!(o.status.success() && o.stdout.starts_with(b"P6"), "{}: {}", path.display(), String::from_utf8_lossy(&o.stderr));
        // (P6, width and height, 255, each on a line of its own)
        let mut lines = o.stdout.splitn(4, |c| *c == b'\n');
        let size: Vec<usize> = std::str::from_utf8(lines.nth(1).unwrap()).unwrap().split(' ').map(|x| x.parse().unwrap()).collect();
        self.pictures.insert(name.into(), self.pics.len());
        self.pics.push(Pic::new(size[0], size[1], lines.nth(1).unwrap()));
    }
    /// One or two words to be printed on the faces of a box: `mat.print(kit.printed("play"))`.
    pub fn print(&mut self, name: &str, first: &str, second: &str) {
        [first, second].iter().for_each(|text| must_have(&self.fonts[BOLD], text));
        self.printed.insert(name.into(), self.prints.len());
        let p = keycap(&self.fonts[BOLD], 512, first, second);
        self.prints.push(p);
    }
}

/// Using them, in every frame.
impl Kit {
    /// how wide words made with `words` or `soft` are
    pub fn width(&self, name: &str) -> f32 {
        named(&self.shapes, "shape", name).1
    }
    pub fn printed(&self, name: &str) -> usize {
        *named(&self.printed, "print", name)
    }
    /// Puts a shape made before into the scene.
    pub fn put(&self, s: &mut Scene, name: &str, at: V3, turn: M3, size: f32, mat: Mat) {
        let shape = Shape::Mesh(named(&self.shapes, "shape", name).0);
        s.objs.push(Obj { shape, x: xf(at, turn, V3::ONE * size), mat })
    }
    /// A plate of black glass with a picture on its front, `wide` in all; `bright` is how much the picture shines (1 is much).
    pub fn screen(&self, s: &mut Scene, picture: &str, at: V3, turn: M3, wide: f32, bright: f32) {
        let i = *named(&self.pictures, "picture", picture);
        let (w, h) = self.pics[i].size();
        let half = wide * 0.5;
        let glass = black_glass().kind(8).coat(0.22, 0.16).bev(0.006).par(v(0.010, 0., 0.)).print(i).emit(V3::ONE * bright);
        s.cube(at, turn, v(half, half * h as f32 / w as f32, 0.022), glass)
    }
    /// Words over the picture, letter after letter. `t` is the time in the shot.
    pub fn say(&self, s: &mut Scene, t: f32, w: Say) {
        let font = &self.fonts[w.face];
        must_have(font, w.text);
        let size = w.size.min((self.wide - 2. * MARGIN) / width(font, w.text, 1., w.track));
        let k = size / font.cap;
        let (letters, wide) = font.layout(w.text, w.track * font.em);
        let x0 = w.x - wide * k * [0., 0.5, 1.][w.align as usize];
        let mut whole = !letters.is_empty();
        for (i, (c, x)) in letters.iter().enumerate() {
            let begins = w.from + i as f32 * 0.011;
            let a = smooth(begins, begins + 0.07, t) * (1. - smooth(w.to - 0.10, w.to, t));
            whole &= a > 0.99;
            let rise = (1. - out_expo((t - begins) / 0.32)) * size * 0.7;
            s.labels.push(Label { f: w.face, s: char::from_u32(*c).unwrap().into(), x: x0 + x * k, y: w.y + rise, size, track: 0., col: w.colour, a, al: -1 })
        }
        s.said.push(Said { text: w.text.into(), x0, x1: x0 + wide * k, y: w.y, size, whole })
    }
}

impl Scene {
    /// An empty, dark stage with a polished floor. Give it light: `studio`, `lamps`.
    pub fn new(cam: Cam) -> Scene {
        let floor = Floor { y: 0., mat: mat(v(0.011, 0.011, 0.012), 0., 0.30).coat(1., 0.11), tile: 0., smudge: 0.7 };
        let env = Env { top: v(0.003, 0.0035, 0.005), mid: v(0.010, 0.009, 0.009), ..ENV };
        Scene {
            objs: vec![],
            lights: vec![],
            cam,
            env,
            floor: Some(floor),
            fog: (v(0.0042, 0.0045, 0.0049), 0.018),
            vol: 0.03,
            wind: V3::O,
            depth: 5,
            look: LOOK,
            labels: vec![],
            said: vec![],
        }
    }
    /// Stands the scene in a photographed room (`ROUND`, `ROOF`, `WARM`, `SOFT`), which lights it and is mirrored in it but never seen itself.
    /// 0.1 is dark, 0.2 usual, 1 as bright as day; `turn` turns the room round the scene (radians): try some.
    pub fn studio(&mut self, room: i8, bright: f32, turn: f32) {
        self.env.map = room;
        self.env.k = v(1., 1.02, 1.06) * bright;
        self.env.rot = turn;
    }
    /// Five soft lamps round the middle of the stage: in front, on the left, behind, and one at each side.
    pub fn lamps(&mut self) {
        let mut l = |p, u, w, e, vol| self.lights.push(Light { p, u, v: w, e, two: true, see: false, vol, soft: 0.75 });
        l(v(0.6, 3.6, 5.0), v(1.9, 0., 0.), v(0., 0.45, -0.65), v(27., 25.8, 24.), 0.);
        l(v(-2.8, 3.5, 0.6), v(1.0, 0., 0.5), v(0.1, 0.35, -0.6), v(17., 16.4, 15.4), 0.);
        l(v(0.4, 3.3, -3.3), v(3.8, 0., 0.), v(0., 0.16, 0.12), v(15., 16.4, 19.), 0.40);
        l(v(4.8, 1.5, 1.6), v(0.4, 0., -0.5), v(0., 1.1, 0.), v(12., 11.6, 11.), 0.);
        l(v(-4.9, 1.2, 0.), v(0.25, 0., 0.5), v(0., 0.9, 0.), v(9., 9.8, 11.), 0.);
    }
    /// One more soft lamp, `wide` x `high`, that faces the point `to`. The larger it is, the softer its shadows. It is not seen itself.
    pub fn lamp(&mut self, at: V3, to: V3, wide: f32, high: f32, light: V3) {
        let ahead = (to - at).norm();
        let (u, w) = frame(ahead);
        // (the wide side lies as level as it can; turned round, or the lamp would shine backwards)
        let flat = if u.y.abs() < w.y.abs() { (u, w) } else { (w, u * -1.) };
        self.lights.push(Light { p: at, u: flat.0 * (wide * 0.5), v: flat.1 * (high * 0.5), e: light, two: false, see: false, vol: 0., soft: 0.75 })
    }
    /// A small square light that is not seen itself, for what `glow`s: it shines to the front and to the back (along z), not to its sides, up or down.
    /// What it gives grows with `light` and with the square of `size`.
    pub fn bulb(&mut self, at: V3, size: f32, light: V3) {
        self.lights.push(Light { p: at, u: V3::X * size, v: V3::Y * size, e: light, two: true, see: false, vol: 0., soft: 0. })
    }
    /// A box, `half` from its middle to its sides.
    pub fn cube(&mut self, at: V3, turn: M3, half: V3, mat: Mat) {
        self.objs.push(Obj { shape: Shape::Box, x: xf(at, turn, half), mat })
    }
    /// A round plate or a coin, lying flat: `half` its thickness; `hole` is the hole in it, in parts of the radius (0: none).
    pub fn round(&mut self, at: V3, turn: M3, radius: f32, half: f32, hole: f32, mat: Mat) {
        self.objs.push(Obj { shape: Shape::Disc(hole), x: xf(at, turn, v(radius, half, radius)), mat })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn kit() -> Kit {
        Kit::new(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets"), Path::new("."), 1080.)
    }
    #[test]
    fn a_lamp_shines_where_it_is_pointed() {
        let mut s = Scene::new(crate::motion::camera(V3::Z, V3::O, 30.));
        for i in 0..500 {
            let to = if i == 0 { v(0., -1., 0.) } else { hv(i) };
            s.lamp(V3::O, to, 1., 0.5, V3::ONE);
            let l = s.lights.pop().unwrap();
            assert!(l.u.cross(l.v).norm().dot(to.norm()) > 0.999, "{to:?}");
        }
    }
    #[test]
    #[should_panic(expected = "the typeface has no 'う' (in \"う\")")]
    fn a_solid_word_does_not_lose_a_letter_in_silence() {
        kit().words("word", BOLD, "う", 1., 0.3);
    }
}
