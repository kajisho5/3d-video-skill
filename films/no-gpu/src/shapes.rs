//! What is made once: letters, the things of the drops, and the cubes that are GPU first and CPU later.
use crate::*;
use film::font::{inside, Tris};
use film::rt::{xf, Mesh, Obj, Shape};
use std::sync::OnceLock;

/// shapes of this film's own, in the order `kit` makes them
pub const KNOT: u16 = 0;
pub const DRILL: u16 = 1;
pub const TORUS: u16 = 2;
pub fn own(s: &mut Scene, n: u16, at: V3, turn: M3, size: f32, m: Mat) {
    s.objs.push(Obj { shape: Shape::Mesh(n), x: xf(at, turn, V3::ONE * size), mat: m })
}

/// A skin over two numbers from 0 to 1. `round`: it closes on itself in the first one, in the second one.
fn skin(nu: usize, nv: usize, round: (bool, bool), out: f32, f: impl Fn(f32, f32) -> V3) -> Mesh {
    let mut t = Tris::default();
    let e = 1e-3;
    for i in 0..=nu {
        for j in 0..=nv {
            let (a, b) = (i as f32 / nu as f32, j as f32 / nv as f32);
            let (a0, a1) = if round.0 { (a - e, a + e) } else { ((a - e).max(0.), (a + e).min(1.)) };
            let (b0, b1) = if round.1 { (b - e, b + e) } else { ((b - e).max(0.), (b + e).min(1.)) };
            t.v.push(f(a, b));
            t.n.push(((f(a1, b) - f(a0, b)).cross(f(a, b1) - f(a, b0)) * out).norm());
        }
    }
    let at = |i: usize, j: usize| (i * (nv + 1) + j) as u32;
    for i in 0..nu {
        for j in 0..nv {
            let q = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
            let mut two = [[q[0], q[1], q[2]], [q[0], q[2], q[3]]];
            if out < 0. {
                two.iter_mut().for_each(|x| x.swap(1, 2))
            }
            t.i.extend(two)
        }
    }
    Mesh::new(&t)
}

/// The line of a knot on a ring: twice through the hole while it goes round three times.
pub fn knot(a: f32) -> V3 {
    let (p, q) = (2. * TAU * a, 3. * TAU * a);
    let r = 1.0 + 0.44 * q.cos();
    v(r * p.cos(), r * p.sin(), 0.44 * q.sin())
}
fn gear(teeth: usize, r: f32) -> Vec<Vec<P2>> {
    let mut o = vec![];
    let step = TAU / teeth as f32;
    let tall = TAU * r / teeth as f32 * 0.30;
    for i in 0..teeth {
        let a = i as f32 * step;
        for (at, up) in [(0.03, -1.), (0.17, -1.), (0.31, 1.), (0.63, 1.), (0.77, -1.)] {
            let (s, c) = (a + (at + 0.03) * step).sin_cos();
            o.push([(r + up * tall) * c, (r + up * tall) * s])
        }
    }
    let mut all = vec![o];
    let n = if teeth > 14 { 6 } else { 5 };
    for i in 0..n {
        let (s, c) = ((i as f32 + 0.5) / n as f32 * TAU).sin_cos();
        let at = r * 0.55;
        all.push(hole(circle(r * 0.185, 36).iter().map(|p| [p[0] + at * c, p[1] + at * s]).collect()))
    }
    all.push(hole(circle(r * 0.16, 36)));
    all
}
pub const TEETH: [usize; 3] = [24, 16, 10];

/// The places of the cubes: `gpu` where each stands first, `cpu` where it ends. A cube that has no place in the second is `None` there.
pub struct Cubes {
    pub gpu: Vec<V3>,
    pub cpu: Vec<Option<V3>>,
    pub half: f32,
}
static CUBES: OnceLock<Cubes> = OnceLock::new();
pub fn cubes() -> &'static Cubes {
    CUBES.get().expect("kit is made first")
}
fn grid(k: &Kit, text: &str, high: f32, cell: f32, deep: i32) -> Vec<Vec<V3>> {
    let f = &k.fonts[HEAVY];
    let u = high / f.cap;
    let (letters, wide) = f.layout(text, 0.05 * f.em);
    let rows = (high / cell).round() as i32;
    let of = |(c, x0): &(u32, f32)| {
        let lines = f.lines(*c, 3.);
        let mut o = vec![];
        for j in 0..rows {
            for i in -2..60 {
                let p = [(i as f32 + 0.5) * cell / u, (j as f32 + 0.5) * cell / u];
                if lines.iter().filter(|l| inside(l, p)).count() % 2 == 1 {
                    for d in 0..deep {
                        o.push(v((x0 - wide * 0.5) * u + p[0] * u, p[1] * u, (d as f32 - (deep - 1) as f32 * 0.5) * cell))
                    }
                }
            }
        }
        o
    };
    letters.iter().map(of).collect()
}

pub fn kit(k: &mut Kit) {
    // (these three first: their numbers are the constants above)
    let ring = |p: V3| (v(p.x, p.y, 0.)).norm();
    k.meshes.push(skin(420, 40, (true, true), 1., |a, b| {
        let p = knot(a);
        let ahead = (knot(a + 1e-3) - knot(a - 1e-3)).norm();
        let out = (p - ring(p)).norm();
        let out = (out - ahead * out.dot(ahead)).norm();
        let (s, c) = (b * TAU).sin_cos();
        p + (out * c + ahead.cross(out) * s) * 0.235
    }));
    k.meshes.push(skin(300, 72, (false, true), -1., |a, b| {
        // three flutes wound round a core, thin at the tip
        let y = a * 4.0;
        let thick = if a > 0.985 { 0. } else { 1. } * (0.10 + 0.90 * smooth(0., 1.9, y)) * smooth(0., 0.10, y + 0.02);
        let turn = b * TAU;
        let wave = 0.5 + 0.5 * (3. * turn).cos();
        let r = thick * (0.52 + 0.48 * wave.powf(0.7));
        let (s, c) = (turn + y * 2.3).sin_cos();
        v(r * c, y, r * s)
    }));
    k.meshes.push(skin(160, 40, (true, true), 1., |a, b| {
        let ((s, c), (t, d)) = ((a * TAU).sin_cos(), (b * TAU).sin_cos());
        v((1. + 0.16 * d) * c, 0.16 * t, (1. + 0.16 * d) * s)
    }));
    for (n, t) in [("NO", "NO"), ("G", "G"), ("P", "P"), ("U", "U"), ("3D", "3D"), ("4", "4")] {
        k.soft(n, t, 1.0, 0.42);
    }
    k.words("cores", WIDE, "CORES", 0.5, 0.26);
    k.words("VIDEO", HEAVY, "VIDEO", 1.0, 0.36);
    k.words("SKILL", HEAVY, "SKILL", 1.0, 0.36);
    k.words("follow", HEAVY, "FOLLOW", 0.62, 0.16);
    k.words("the light", HEAVY, "THE LIGHT", 0.62, 0.16);
    k.words("name", BOLD, "3d-video-skill", 0.24, 0.10);
    k.ball("ball");
    for (i, t) in TEETH.iter().enumerate() {
        k.outline(&format!("gear{i}"), &gear(*t, *t as f32 * 0.05), 0.30, 0.022);
    }
    k.outline("frame", &[plate(4.4, 4.4, 0.5), hole(plate(3.5, 3.5, 0.35))], 0.34, 0.04);
    // a loudspeaker, lying on its back: what stands still, and what moves
    k.turned("basket", &[[2.02, -0.40], [2.42, -0.40], [2.46, -0.34], [2.46, 0.06], [2.40, 0.12], [2.12, 0.12], [2.06, 0.06], [2.02, 0.00]]);
    k.turned("cone", &[[1.74, 0.01], [1.70, -0.02], [1.30, -0.22], [0.90, -0.40], [0.60, -0.52]]);
    k.turned("cap", &[[0.68, -0.50], [0.64, -0.36], [0.52, -0.25], [0.34, -0.17], [0.16, -0.135], [0., -0.13]]);
    k.picture("code", "code.png");
    let (high, cell, deep) = (1.0, 0.0527, 4);
    let (a, b) = (grid(k, "GPU", high, cell, deep), grid(k, "CPU", high, cell, deep));
    let mut c = Cubes { gpu: vec![], cpu: vec![], half: cell * 0.47 };
    for (a, b) in a.iter().zip(&b) {
        for i in 0..a.len().max(b.len()) {
            c.gpu.push(*a.get(i).unwrap_or(&a[i % a.len()]));
            c.cpu.push(b.get(i).copied())
        }
    }
    let _ = CUBES.set(c);
}
