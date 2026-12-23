//! NO GPU: 46 seconds for X, cut to a dubstep song of 150 beats a minute.
//! The song is not here. What the film needs of it is: `song.bands`, how strong 24 bands of it are, 100 times a second.
//! Letters fall, rust is blown to pieces and comes back as enamel, and everything that turns or shakes is driven by the bass.
mod acts;
mod drops;
mod shapes;
use film::prelude::*;
use film::rt::Light;

pub const BAR: f32 = 1.6;
pub const BEAT: f32 = 0.4;
/// The one colour of the film. Everything else is black, white, steel, gold, rust and stone.
pub const KEY: u32 = 0xFF4A1A;

const SHOTS: [Shot; 33] = [
    // the voice says it, with silence between: a letter for each
    ("no", 0.7, acts::no),
    ("g", 0.9, acts::g),
    ("p", 0.8, acts::p),
    ("u", 0.6, acts::u),
    // the first groove
    ("smash", 0.2 + 2. * BAR, acts::smash),
    ("cpu", 2. * BAR, acts::cpu),
    ("code", 2. * BAR, acts::code),
    ("dominoes", BAR, acts::dominoes),
    ("beam", BAR, acts::beam),
    // the drop
    ("speaker", BAR, drops::speaker),
    ("wave", BAR, drops::wave),
    ("knot", BAR, drops::knot),
    ("tunnel", BAR, drops::tunnel),
    // a blow on every beat, a material for each
    ("rust", BEAT, drops::matter::<0>),
    ("stone", BEAT, drops::matter::<1>),
    ("steel", BEAT, drops::matter::<2>),
    ("glass", BEAT, drops::matter::<3>),
    ("paint", BEAT, drops::matter::<4>),
    ("mirror", BEAT, drops::matter::<5>),
    ("gold", BEAT, drops::matter::<6>),
    ("enamel", BEAT, drops::matter::<7>),
    ("drill", BAR, drops::drill),
    ("shadows", BAR, acts::shadows),
    // the second drop
    ("cores", BAR, drops::cores),
    ("storm", BAR, drops::storm),
    ("city", BAR, drops::city),
    ("gears", BAR, drops::gears),
    ("discs", BAR, drops::discs),
    ("all", BAR, drops::all),
    // four blows, and the end
    ("3d", BEAT, acts::three),
    ("video", BEAT, acts::video),
    ("skill", 2. * BEAT, acts::skill),
    ("name", 4. * BAR, acts::name),
];

fn main() {
    film::run!(shapes::kit, &SHOTS)
}

static BANDS: &[u8] = include_bytes!("song.bands");
const OF: usize = 24;
/// How strong the bands `a..b` of the song are at a moment of the film, 0 to 1.
pub fn loud(a: usize, b: usize, t: f32) -> f32 {
    let x = (t * 100.).max(0.);
    let (i, k) = (x as usize, x.fract());
    let at = |i: usize| (a..b).map(|c| *BANDS.get(i * OF + c).unwrap_or(&0) as f32).sum::<f32>() / (255. * (b - a) as f32);
    mix(at(i), at(i + 1), k)
}
/// the lowest there is, the growl of the bass, and what hisses
pub fn sub(t: f32) -> f32 {
    loud(0, 3, t)
}
pub fn growl(t: f32) -> f32 {
    loud(6, 16, t)
}
/// How far a thing has turned at `t` that turns with the bass, from `t0` on: `still` when there is none, `fast` at its loudest.
pub fn wound(t0: f32, t: f32, still: f32, fast: f32) -> f32 {
    let n = ((t - t0).max(0.) * 100.) as usize;
    let speed = |x: f32| still + fast * loud(0, 12, x);
    let whole: f32 = (0..n).map(|i| speed(t0 + i as f32 * 0.01) * 0.01).sum();
    whole + speed(t) * ((t - t0) - n as f32 * 0.01)
}

/// The light all shots have in common.
pub fn stage(cam: Cam, bright: f32, turn: f32) -> Scene {
    let mut s = Scene::new(cam);
    s.studio(WARM, bright, turn);
    s.lamps();
    s
}
/// All light of a scene, less or more.
pub fn dim(s: &mut Scene, k: f32) {
    s.env.k *= k;
    s.env.top *= k;
    s.env.mid *= k;
    s.lights.iter_mut().for_each(|l| l.e *= k);
}
/// A light without a size to speak of, on both sides of a plane that faces `to`.
pub fn spark(s: &mut Scene, at: V3, to: V3, size: f32, light: V3) {
    let (u, w) = frame((to - at).norm());
    s.lights.push(Light { p: at, u: u * size, v: w * size, e: light, two: true, see: false, vol: 0., soft: 0. })
}
/// A straight thin rod from one point to another.
pub fn rod(s: &mut Scene, a: V3, b: V3, r: f32, m: Mat) {
    let d = b - a;
    let l = d.len().max(1e-4);
    let y = d * (1. / l);
    let (x, z) = frame(y);
    s.cube((a + b) * 0.5, M3 { a: x, b: y, c: z }, v(r, l * 0.5, r), m)
}
/// A thing thrown from `p` with the speed `u` that bounces on the floor: where it is after `t` seconds.
pub fn thrown(p: V3, u: V3, r: f32, t: f32) -> V3 {
    let (mut p, mut u, mut left) = (p, u, t.max(0.));
    for _ in 0..8 {
        let air = (u.y + (u.y * u.y + 19.6 * (p.y - r).max(0.)).sqrt()) / 9.8;
        if left < air || air < 0.02 {
            break;
        }
        let down = (u.y * u.y + 19.6 * (p.y - r).max(0.)).sqrt();
        p += u * air;
        p.y = r;
        u = v(u.x * 0.66, down * 0.40, u.z * 0.66);
        left -= air;
    }
    let y = p.y + u.y * left - 4.9 * left * left;
    v(p.x + u.x * left, y.max(r), p.z + u.z * left)
}
