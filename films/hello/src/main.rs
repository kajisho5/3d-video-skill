//! The example to start from: three shots, 14.4 seconds, cut for a song of 150 beats a minute (none is included).
//! Copy this folder, name the copy in its Cargo.toml, then change the words and the shots.
//!
//!     cargo run --release -p hello -- sheet --size 360x360 --rays 4      every shot at a glance
//!     cargo run --release -p hello -- check                              can everything be read?
//!     cargo run --release -p hello -- render --song song.wav             the film
use film::prelude::*;

/// One bar of the song, in seconds. Every shot begins with a bar, every blow falls on a beat, a quarter of it.
const BAR: f32 = 1.6;
const BEAT: f32 = BAR / 4.;
const SHOTS: [Shot; 3] = [("block", 2. * BAR, block), ("row", 2. * BAR, row), ("name", 5. * BAR, name)];
/// The one colour of the film. Everything else is black, white, steel and stone.
const KEY: u32 = 0xFF4A1A;

fn main() {
    film::run!(kit, &SHOTS)
}

/// What is made once.
fn kit(k: &mut Kit) {
    k.soft("3D", "3D", 1.0, 0.42);
    k.ball("ball");
    // a vase: its line from the foot to the lip, inside and out
    k.turned(
        "vase",
        &[
            [0., 0.],
            [0.30, 0.],
            [0.33, 0.02],
            [0.44, 0.22],
            [0.46, 0.40],
            [0.38, 0.62],
            [0.22, 0.80],
            [0.20, 0.90],
            [0.26, 1.0],
            [0.24, 1.01],
            [0.17, 0.90],
            [0.18, 0.80],
            [0.33, 0.62],
            [0.41, 0.40],
        ],
    );
    k.outline("ring", &[circle(0.5, 72), hole(circle(0.32, 60))], 0.24, 0.05);
    k.words("name", BOLD, "3d-video-skill", 0.24, 0.10);
}

/// The light all shots have in common.
fn stage(cam: Cam, bright: f32, turn: f32) -> Scene {
    let mut s = Scene::new(cam);
    s.studio(WARM, bright, turn);
    s.lamps();
    s
}

/// Two lines at the foot of the picture.
fn foot(k: &Kit, s: &mut Scene, t: f32, first: &str, second: &str, from: f32, to: f32) {
    k.say(s, t, Say { text: first, y: 900., size: 84., from, to, ..SAY });
    k.say(s, t, Say { text: second, face: MEDIUM, y: 972., size: 36., from: from + 0.1, to, colour: ink(0xC9C9CC), ..SAY });
    // (the picture gets darker behind them)
    s.look.low = 0.90;
    s.look.lows = (0.66, 0.86);
    s.look.lowr = 0.;
}

/// Two bars: a heavy thing falls onto black glass on the first beat, and what lies there flies up.
fn block(k: &Kit, t: f32) -> Scene {
    let land = BEAT;
    let on = out_cubic(t / (2. * BAR));
    let from = v(mix(-1.6, -0.7, on), 0.70, mix(6.0, 5.2, on)) + jolt(t, land, 0.06, 21) + hand(t);
    let mut s = stage(camera(from, v(0.02, 0.50, 0.), 34.), 0.20, 1.6 + 0.1 * t);
    k.put(&mut s, "3D", v(0., fall(t, land, 0.25), 0.), M3::ry(-0.16), 1.3, enamel(colour(KEY)));
    for i in 0..180 {
        let (round, fast) = (hf2(i, 4) * TAU, 0.6 + 2.6 * hf2(i, 5));
        let r = 0.006 + 0.022 * hf2(i, 6).powi(3);
        let begins = v(round.cos() * 0.8, 0.03, 0.2 + round.sin().abs() * 0.15);
        let speed = v(round.cos() * fast, 0.8 + 2.2 * hf2(i, 7), round.sin().abs() * fast);
        let (at, turn) = toss(i, begins, speed, r, t - land);
        s.cube(at, turn, V3::ONE * r, if i % 5 == 0 { enamel(colour(KEY)) } else { black_glass() });
    }
    s.look.flash = 0.35 * hit(t, land, 14.);
    foot(k, &mut s, t, "Written as code.", "Drawn by following light.", land, 2. * BAR - 0.05);
    s
}

/// Two bars: five things of five materials land one after another, each on half a beat.
fn row(k: &Kit, t: f32) -> Scene {
    let on = out_cubic(t / (2. * BAR));
    let land = |i: usize| (i + 1) as f32 * BEAT * 0.5;
    let shake = (0..5).map(|i| jolt(t, land(i), 0.018, 30 + i as u32)).fold(V3::O, |a, b| a + b);
    let mut s = stage(camera(v(mix(3.1, 2.3, on), 1.55, 5.9) + shake + hand(t), v(0.10, 0.34, 0.), 36.), 0.24, 2.4 + 0.1 * t);
    // (a row that runs away from the camera: the nearest on the left)
    let at = |i: usize, up: f32| v(-1.10 + 0.58 * i as f32, fall(t, land(i), up), 1.10 - 0.66 * i as f32);
    // rust that becomes enamel, from one side to the other
    let front = mix(-0.7, 0.7, smooth(1.4, 2.8, t));
    s.cube(at(0, 0.2) + V3::Y * 0.36, M3::ry(0.45), V3::ONE * 0.36, rust_to(colour(KEY), front));
    k.put(&mut s, "vase", at(1, 0.3), M3::I, 0.95, satin(colour(0xEDEBE6)));
    k.put(&mut s, "ring", at(2, 0.5) + V3::Y * 0.5, M3::ry(-0.1), 1.0, metal(colour(0xFFCF7A), 0.16));
    s.cube(at(3, 0.2) + V3::Y * 0.40, M3::ry(0.75), V3::ONE * 0.40, stone(0.30));
    k.put(&mut s, "ball", at(4, 0.9) + V3::Y * 0.46, M3::ry(0.4), 0.46, enamel(colour(KEY)));
    foot(k, &mut s, t, "No GPU.", "The processor does it all.", BEAT, 2. * BAR - 0.05);
    s
}

/// The end: the last blow, then eight seconds of rest, long enough to read everything twice, and a slow way into the dark.
fn name(k: &Kit, t: f32) -> Scene {
    let on = 1. - (-t * 0.3).exp();
    let mut s = stage(camera(v(mix(-0.5, 0.2, on), 1.35, mix(5.3, 4.8, on)) + jolt(t, 0., 0.08, 60) + hand(t) * 0.5, v(0., 0.20, 0.), 34.), 0.20, 1.6 + 0.05 * t);
    let size = 2.62 / k.width("name");
    k.put(&mut s, "name", v(0., 0.02 * hit(t, 0., 12.), 0.), M3::ry(0.04), size, satin(colour(0xF2F0EA)));
    // the ball of the shot before rolls in and comes to rest in front of it
    let x = mix(-3.2, 0.95, out_cubic(t / 1.6));
    k.put(&mut s, "ball", v(x, 0.13, 1.05), M3::rz(-x / 0.13), 0.13, enamel(colour(KEY)));
    s.look.flash = 0.9 * hit(t, 0., 9.);
    s.look.low = 0.92;
    s.look.lows = (0.64, 0.80);
    s.look.lowr = 0.;
    s.look.fade = (1. - smooth(5.4, 7.2, t)).powf(1.4);
    let centre = Say { x: k.wide * 0.5, align: Align::Centre, to: 6.6, ..SAY };
    k.say(&mut s, t, Say { text: "3D films from code. No GPU.", y: 850., size: 44., from: 0.5, ..centre });
    k.say(&mut s, t, Say { text: "github.com/kajisho5/3d-video-skill", face: MONO_BOLD, y: 930., size: 32., from: 0.9, colour: ink(0xFF8A5C), ..centre });
    s
}
