//! What is said: the voice at the start, rust that becomes enamel, the code, the light, and the end.
use crate::shapes::*;
use crate::*;

fn rust() -> Mat {
    rust_to(colour(KEY), -9.)
}
/// rust for the cube `i`, each from another place of the plate; `front` as for `rust_to`
fn rusty(i: usize, front: f32) -> Mat {
    let own = 9. * hf2(i as u32, 26);
    rust_to(colour(KEY), front).par(v(front + own, 0., own))
}
/// Splinters round a thing that has just landed at (0, 0, z); every fourth one glows.
fn splinters(s: &mut Scene, n: u32, seed: u32, wide: f32, z: f32, t: f32, m: Mat) {
    for i in 0..n {
        let h = |k: u32| hf2(i + seed * 1000, k);
        let r = 0.007 + 0.030 * h(1).powi(3);
        let (side, near) = (h(2) * 2. - 1., h(3));
        let u = v(side * 2.6 + (h(4) - 0.5) * 2., 0.8 + 3.6 * h(5) * h(5), (0.3 + near) * 2.6);
        let at = thrown(v(side * wide, 0.03, z), u, r, t);
        let m = if i % 4 == 0 { glow(v(1., 0.30, 0.07), 9. * (-t.max(0.) * 1.6).exp() + 0.3) } else { m };
        s.cube(at, M3::rot(hv(i + seed), h(6) * 6. + t.max(0.) * (h(7) - 0.5) * 22.), V3::ONE * r, m);
    }
}

/// One cry of the voice: a letter comes down, and when the voice stops the light goes too.
fn cry(k: &Kit, t: f32, what: &str, high: f32, turn: f32, m: Mat, cam: (V3, V3, f32), land: f32, stop: f32, seed: u32) -> Scene {
    let push = 0.35 * out_cubic(sat(t / 0.8));
    let from = cam.0 + (cam.1 - cam.0).norm() * push;
    let mut s = stage(camera(from + jolt(t, land, 0.10, seed), cam.1 + jolt(t, land, 0.05, seed + 5), cam.2), 0.26, 1.6 + 0.4 * seed as f32 + 0.3 * t);
    s.cam.roll = 0.05 * wob(t * 3., seed) + 0.05 * hit(t, land, 6.);
    k.put(&mut s, what, v(0., fall(t, land, 0.35), 0.), M3::ry(turn), high, m);
    splinters(&mut s, 220, seed, k.width(what) * high * 0.45, high * 0.24, t - land + 0.05, black_glass());
    let on = 1. - smooth(stop - 0.015, stop + 0.035, t);
    dim(&mut s, on);
    s.look.flash = 0.30 * hit(t, land, 16.);
    s.look.bloom = 0.14;
    s
}
pub fn no(k: &Kit, t: f32) -> Scene {
    cry(k, t, "NO", 2.95 / k.width("NO"), -0.10, enamel(colour(KEY)), (v(-0.7, 0.55, 5.0), v(0.02, 0.72, 0.), 38.), 0., 0.51, 1)
}
pub fn g(k: &Kit, t: f32) -> Scene {
    cry(k, t, "G", 2.2, 0.42, rust(), (v(1.7, 0.35, 3.9), v(0.05, 1.08, 0.), 42.), 0.03, 0.64, 2)
}
pub fn p(k: &Kit, t: f32) -> Scene {
    cry(k, t, "P", 2.2, -0.45, rust(), (v(-1.8, 1.9, 3.7), v(0.0, 1.00, 0.), 43.), 0.02, 0.54, 3)
}
pub fn u(k: &Kit, t: f32) -> Scene {
    cry(k, t, "U", 2.2, 0.12, rust(), (v(0.3, 0.30, 3.8), v(0.0, 1.10, 0.), 43.), 0.02, 0.70, 4)
}

/// Time that lurches forward on every beat and nearly stands still between.
fn lurch(t: f32, first: f32, each: f32) -> f32 {
    let beats = (0..8).map(|i| (if i == 0 { first } else { each }) * out_expo(((t - i as f32 * BEAT) / 0.38).clamp(0., 1.)));
    beats.sum::<f32>() + 0.05 * t
}
/// Two bars: GPU stands there in rusty cubes, and on the first beat a ball comes through it from behind.
pub fn smash(k: &Kit, t: f32) -> Scene {
    // (the bar begins a fifth of a second into the shot)
    let before = (0.2 - t).max(0.);
    let t = t - 0.2;
    let on = in_out(sat((t + 0.2) / (0.2 + 2. * BAR)));
    let shake = (0..8).map(|i| jolt(t, i as f32 * BEAT, if i == 0 { 0.13 } else { 0.03 }, 60 + i)).fold(V3::O, |a, b| a + b);
    let from = v(mix(-1.1, 1.6, on), mix(0.42, 0.95, on), mix(5.0, 4.0, on));
    let mut s = stage(camera(from + shake, v(0., mix(0.56, 0.72, on), 0.), 38.), 0.24, 1.2 + 0.25 * t);
    let w = lurch(t.max(0.), 0.17, 0.062);
    let c = cubes();
    let blow = v(0.06, 0.48, -0.45);
    for (i, p) in c.gpu.iter().enumerate() {
        let h = |k: u32| hf2(i as u32, k);
        let d = *p - blow;
        let r = d.len();
        let since = w - 0.035 * (r - 0.45).max(0.);
        let u = d * (1. / r) * (4.6 / (0.55 + r * 0.75)) * (0.55 + 0.9 * h(1)) + v(h(2) - 0.5, 0.9 * h(3), h(4) * 1.2) * 1.5;
        let at = if since > 0. { thrown(*p, u, c.half, since) } else { *p };
        let turn = M3::rot(hv(i as u32), since.max(0.) * (5. + 13. * h(5)) * if h(6) > 0.5 { 1. } else { -1. });
        s.cube(at, turn, V3::ONE * c.half, rusty(i, -0.7));
    }
    let ball = blow + v(0.50, 0.36, 5.2) * (w * 1.05) - v(0.25, 0.1, 9.) * before;
    k.put(&mut s, "ball", ball, M3::rx(w * 7.), 0.36, enamel(colour(KEY)));
    s.look.flash = 0.24 * hit(t, 0., 12.) + 0.05 * (1..8).map(|i| hit(t, i as f32 * BEAT, 10.)).sum::<f32>();
    s
}

/// Two bars: the same cubes rise from the floor, lose their rust where they land, and stand there as CPU.
pub fn cpu(k: &Kit, t: f32) -> Scene {
    let on = out_cubic(sat(t / (2. * BAR)));
    let c = cubes();
    let blows = [1.6, 2.4];
    let shake = blows.iter().enumerate().map(|(i, b)| jolt(t, *b, 0.07, 80 + i as u32)).fold(V3::O, |a, b| a + b);
    let turn = mix(0.75, -0.16, on);
    let from = v(turn.sin() * 5.6, mix(1.7, 0.72, on), turn.cos() * mix(6.0, 5.75, on));
    let mut s = stage(camera(from + shake + hand(t), v(0., mix(0.35, 0.40, on), 0.), 34.), 0.22, 1.5 + 0.2 * t);
    for (i, to) in c.cpu.iter().enumerate() {
        let h = |k: u32| hf2(i as u32, k + 20);
        let (a, r) = (h(1) * TAU, 0.8 + 3.4 * h(2).sqrt());
        let lies = v(r * a.cos(), c.half, r * a.sin() * 0.85 + 0.2);
        let flat = M3::ry(h(3) * TAU);
        let Some(to) = *to else {
            s.cube(lies, flat, V3::ONE * c.half, rusty(i, -0.7));
            continue;
        };
        // (letter after letter, from its foot up; the last cube is there on the bar)
        let letter = c.gpu[i].x;
        let there = 0.66 + 0.34 * ((letter + 1.5) / 1.0).floor().clamp(0., 2.) + 0.20 * to.y + 0.10 * (h(4) - 0.5);
        let e = in_out(((t - there + 0.80) / 0.80).clamp(0., 1.));
        let spin = (1. - e) * 1.9 * e;
        let p = mix3(lies, to, e);
        let p = M3::ry(spin).mul(p) + V3::Y * (1.5 * (0.4 + h(5)) * (e * (1. - e)) * 2.);
        // (every blow opens it a little, and it closes again)
        let open = 0.14 * blows.iter().map(|b| hit(t, *b, 7.)).sum::<f32>();
        let p = p + v(to.x * 0.5, to.y - 0.25, to.z * 5.) * open * e;
        let m = M3::rot(hv(i as u32), (1. - e) * 9.).mm(&if e < 1. { flat.lerp(&M3::I, e) } else { M3::I });
        let front = mix(-0.7, 0.7, sat((t - there) / 0.16));
        s.cube(
            p,
            if e <= 0. {
                flat
            } else if e >= 1. {
                M3::I
            } else {
                m
            },
            V3::ONE * c.half,
            if front > 0.69 { enamel(colour(KEY)) } else { rusty(i, front) },
        );
    }
    s.look.flash = 0.40 * hit(t, 1.6, 12.) + 0.14 * hit(t, 2.4, 12.);
    k.say(&mut s, t, Say { text: "Just a CPU.", y: 930., size: 92., from: 1.34, to: 2. * BAR + 0.1, ..SAY });
    s.look.low = 0.92;
    s.look.lows = (0.68, 0.88);
    s.look.lowr = 0.;
    s
}

/// Two bars: the code of this very shot on a screen, and what it says comes down in front of it.
pub fn code(k: &Kit, t: f32) -> Scene {
    let on = in_out(sat(t / 1.7));
    let land = BAR;
    let from = mix3(v(-0.75, 1.95, 1.25), v(0.55, 1.0, 5.6), on) + jolt(t, land, 0.10, 90) + jolt(t, land + 0.8, 0.04, 95) + hand(t);
    let to = mix3(v(-0.35, 1.72, -1.), v(0., 0.95, 0.), on);
    let mut s = stage(camera(from, to, mix(44., 36., on)), 0.13, 1.9 + 0.12 * t);
    let beat = [0., 0.8, 1.6, 2.4].iter().map(|b| hit(t, *b, 6.)).sum::<f32>();
    k.screen(&mut s, "code", v(0., 1.38, -1.15), M3::rx(0.10), 3.9, 0.62 + 0.5 * beat);
    for (i, x) in [-1f32, 1.].iter().enumerate() {
        k.screen(&mut s, "code", v(x * 3.45, 1.38, 0.05), M3::ry(-x * 0.75), 3.2, 0.40 + 0.3 * beat + 0.1 * i as f32);
    }
    let drop = if t < land - 0.6 { 9. } else { fall(t, land, 0.3) * 1.6 };
    k.put(&mut s, "3D", v(0.05, drop, 0.55), M3::ry(-0.20), 0.98, enamel(colour(KEY)));
    splinters(&mut s, 150, 9, 0.8, 0.9, t - land, black_glass());
    s.look.flash = 0.30 * hit(t, land, 13.);
    k.say(&mut s, t, Say { text: "Claude writes the code.", y: 940., size: 92., from: 0.1, to: 2. * BAR - 0.02, ..SAY });
    s.look.low = 0.93;
    s.look.lows = (0.70, 0.88);
    s.look.lowr = 0.;
    s
}

/// One bar: the roll of the snare. Every stroke is a domino that meets the next, each larger than the one before; the last one falls on us.
pub fn dominoes(_: &Kit, t: f32) -> Scene {
    const MEET: [f32; 16] = [-0.03, 0.089, 0.154, 0.219, 0.284, 0.349, 0.414, 0.489, 0.559, 0.634, 0.719, 0.799, 0.999, 1.199, 1.399, 1.60];
    const N: usize = 15;
    let high = |i: usize| 0.34 * 1.115f32.powi(i as i32);
    let (thick, gap) = (0.15, 0.46);
    // (where the front edge of each stands, along x)
    let mut foot = [0f32; N];
    for i in 1..N {
        foot[i] = foot[i - 1] + high(i - 1) * gap + high(i) * thick;
    }
    let end = foot[N - 1];
    foot.iter_mut().for_each(|x| *x -= end);
    // how far each has fallen: the last freely, every other one as far as the next one lets it
    let mut lean = [0f32; N];
    for i in (0..N).rev() {
        let on = ((t - MEET[i]) / (MEET[i + 1] - MEET[i])).max(0.);
        if i == N - 1 {
            lean[i] = PI * 0.5 * on.min(1.).powf(2.2);
            continue;
        }
        let free = gap.asin() * on * on;
        let (b, th, h) = (lean[i + 1], high(i + 1) * thick, high(i));
        // (its upper edge must not go through the back of the next)
        let clear = |a: f32| (foot[i] + h * a.sin() - foot[i + 1]) * b.cos() - h * a.cos() * b.sin() < -th;
        let (mut lo, mut hi) = (0., PI * 0.5);
        for _ in 0..24 {
            let m = (lo + hi) * 0.5;
            if clear(m) {
                lo = m
            } else {
                hi = m
            }
        }
        lean[i] = free.min(lo);
    }
    // first along the row, then under the last one
    let cam = if t < 1.299 {
        let on = in_out(sat(t / 1.25));
        camera(v(mix(-1.7, 1.5, on), mix(0.80, 1.25, on), mix(3.0, 3.9, on)), v(mix(-3.9, -1.0, on), mix(0.20, 0.62, on), 0.), 46.)
    } else {
        camera(v(1.95, 0.24, 0.34), v(-0.2, 1.02, 0.02), 74.)
    };
    let shake = MEET.iter().enumerate().map(|(i, m)| jolt(t, *m, 0.006 + 0.0028 * i as f32, 300 + i as u32)).fold(V3::O, |a, b| a + b);
    let mut s = stage(cam, 0.24, 1.6 + 0.3 * t);
    s.cam.p += shake;
    s.cam.lens = 0.006;
    for i in 0..N {
        let h = high(i);
        let m = M3::rz(-lean[i]);
        let mid = v(foot[i], 0., 0.) + m.mul(v(-h * thick * 0.5, h * 0.5, 0.));
        let mat = if i == N - 1 { enamel(colour(KEY)) } else { [satin(colour(0xE2E0DA)), black_glass(), metal(colour(0xFFCF7A), 0.18)][i % 3] };
        s.cube(mid, m, v(h * thick * 0.5, h * 0.5, h * 0.30), mat);
    }
    s.look.fade = 1. - smooth(1.52, 1.585, t);
    s
}

/// One bar in the dark: a ray goes from thing to thing, shows each one for a moment, and comes to the eye.
pub fn beam(k: &Kit, t: f32) -> Scene {
    let from = v(0.15, 1.05, 5.0) + hand(t) * 1.5;
    let mut s = Scene::new(camera(from, v(0., 0.86, 0.), 36.));
    s.studio(WARM, 0.012 + 0.05 * hit(t, 1.5, 3.), 1.6);
    s.vol = 0.05;
    let things: [(V3, f32); 5] =
        [(v(-1.10, 0.42, 0.30), 0.42), (v(0.25, 1.62, -0.9), 0.36), (v(1.15, 0.46, 0.25), 0.46), (v(-0.15, 0.28, 1.15), 0.28), (v(-0.95, 1.75, -0.4), 0.30)];
    let mats = [metal(colour(0xFFCF7A), 0.12), brushed(0.6), enamel(colour(KEY)), satin(colour(0xF2F0EA)), metal(V3::ONE * 0.9, 0.04)];
    for ((p, r), m) in things.iter().zip(mats) {
        k.put(&mut s, "ball", *p, M3::ry(0.4), *r, m);
    }
    // (it meets each where a mirror would have to stand)
    let ends = [v(-3.4, 3.2, 1.0), from + v(0.02, -0.03, -0.25)];
    let mut way = vec![ends[0]];
    for i in 0..5 {
        let (p, r) = things[i];
        let next = if i < 4 { things[i + 1].0 } else { ends[1] };
        way.push(p + ((way[i] - p).norm() + (next - p).norm()).norm() * (r + 0.004));
    }
    way.push(ends[1]);
    let when = [0.02, 0.22, 0.42, 0.62, 0.84, 1.10, 1.56];
    for i in 0..6 {
        let a = sat((t - when[i]) / (when[i + 1] - when[i]));
        let there = mix3(way[i], way[i + 1], a);
        let m = glow(v(1., 0.52, 0.24), 16.);
        rod(&mut s, way[i], if a > 0. { there } else { way[i] + V3::Y * 1e-3 }, if a > 0. { 0.009 } else { 1e-5 }, m);
        if i < 5 {
            let p = way[i + 1];
            let out = (p - things[i].0).norm();
            let on = hit(t, when[i + 1], 2.2) * 1.6 + 0.0;
            spark(&mut s, p + out * 0.30, p, 0.11, v(1., 0.62, 0.36) * (190. * on));
        }
    }
    s.look.bloom = 0.22;
    s.look.halo = 0.10;
    s.look.flash = 0.8 * smooth(1.50, 1.60, t);
    k.say(&mut s, t, Say { text: "Follow the light.", y: 940., size: 92., from: -0.25, to: BAR + 0.1, ..SAY });
    s
}

/// One bar: the same words as things, and a light that goes along them. When the music stops, it is out.
pub fn shadows(k: &Kit, t: f32) -> Scene {
    let on = sat(t / 1.29);
    let mut s = Scene::new(camera(v(mix(0.7, -0.6, on), 0.72, 4.9) + hand(t), v(0., 0.72, 0.), 36.));
    let lit = 1. - smooth(1.285, 1.33, t);
    s.studio(WARM, 0.035, 1.6);
    let size = 2.75 / k.width("the light");
    k.put(&mut s, "the light", V3::O, M3::I, size, satin(colour(0xF2F0EA)));
    k.put(&mut s, "follow", v(0., 0.62 * size + 0.10, 0.), M3::I, 2.75 / k.width("follow"), satin(colour(0xF2F0EA)));
    // (over the first word, round its end, and back along the second)
    let way = [(0.0, v(-2.3, 1.35, 0.5)), (0.55, v(0.9, 1.10, 0.62)), (0.72, v(1.75, 0.72, 0.62)), (0.86, v(1.0, 0.30, 0.66)), (1.29, v(-1.35, 0.26, 0.72))];
    let p = key(t, &way);
    k.put(&mut s, "ball", p, M3::I, 0.055, glow(v(1., 0.55, 0.28), 30. * lit));
    for d in [V3::Z, V3::X, V3::Y] {
        spark(&mut s, p, p + d, 0.07, v(1., 0.62, 0.36) * (300. * lit));
    }
    s.vol = 0.04;
    s.look.bloom = 0.20;
    s.look.halo = 0.10;
    dim(&mut s, lit);
    s
}

fn slam(k: &Kit, t: f32, what: &str, m: Mat, turn: f32, cam: (V3, V3, f32), seed: u32) -> Scene {
    let high = (2.95 / k.width(what)).min(2.0);
    let mut s = stage(camera(cam.0 + jolt(t, 0., 0.14, seed) + (cam.1 - cam.0) * (0.10 * out_cubic(sat(t / 0.5))), cam.1, cam.2), 0.24, 1.3 + 0.5 * seed as f32);
    k.put(&mut s, what, v(0., 0.04 * hit(t, 0., 10.), 0.), M3::ry(turn), high, m);
    splinters(&mut s, 200, seed, 1.2, 0.3, t + 0.04, if seed.is_multiple_of(2) { black_glass() } else { enamel(colour(KEY)) });
    s.look.flash = 0.50 * hit(t, 0., 13.);
    s
}
pub fn three(k: &Kit, t: f32) -> Scene {
    slam(k, t, "3D", enamel(colour(KEY)), -0.25, (v(-1.2, 0.5, 4.9), v(0., 0.95, 0.), 38.), 30)
}
pub fn video(k: &Kit, t: f32) -> Scene {
    slam(k, t, "VIDEO", brushed(0.62), 0.28, (v(1.4, 0.4, 4.8), v(0., 0.52, 0.), 36.), 31)
}
pub fn skill(k: &Kit, t: f32) -> Scene {
    let mut s = slam(k, t, "SKILL", metal(colour(0xFFCF7A), 0.17), -0.16, (v(-0.8, 1.1, 5.0), v(0., 0.52, 0.), 36.), 32);
    // the last of the four blows
    let land = BEAT;
    s.cam.p += jolt(t, land, 0.14, 44);
    k.put(&mut s, "ball", v(0.25, 0.17 + if t < 0.1 { 6. } else { 2. * fall(t, land, 1.2) }, 1.95), M3::rz(0.5), 0.17, enamel(colour(KEY)));
    s.look.flash += 0.45 * hit(t, land, 12.);
    s
}

/// The end: the name, the voice once more with a light that follows it, and quiet.
pub fn name(k: &Kit, t: f32) -> Scene {
    let on = 1. - (-t * 0.35).exp();
    let mut s = stage(camera(v(mix(-0.70, 0.20, on), 1.62, mix(5.4, 4.95, on)) + hand(t) * 0.5, v(0., 0.40, 0.), 35.), 0.18, 1.6 + 0.05 * t);
    let size = 2.66 / k.width("name");
    k.put(&mut s, "3D", v(0., 0.03 * hit(t, 0., 9.), -1.75), M3::ry(-0.10), 1.78, enamel(colour(KEY)));
    k.put(&mut s, "name", V3::O, M3::ry(0.04), size, satin(colour(0xF2F0EA)));
    let x = mix(-3.2, 0.95, out_cubic(sat(t / 1.7)));
    k.put(&mut s, "ball", v(x, 0.13, 1.05), M3::rz(-x / 0.13), 0.13, enamel(colour(KEY)));
    // (the light goes along with "follow the light")
    let g = mix(-2.6, 2.8, smooth(0., 1.7, t));
    s.lamp(v(g, 1.5, 1.6), v(g * 0.8, 0.1, 0.), 0.5, 0.5, v(60., 40., 26.) * (1. - smooth(1.1, 2.2, t)));
    for i in 0..140u32 {
        let h = |k: u32| hf2(i, k + 40);
        let r = 0.004 + 0.009 * h(1).powi(2);
        let p = v((h(2) - 0.5) * 4.4, 0.2 + 2.2 * h(3) - 0.16 * t * (0.5 + h(4)), (h(5) - 0.35) * 2.6);
        s.cube(v(p.x + 0.05 * wob(t * 0.6, i), p.y.max(r), p.z), M3::rot(hv(i), h(6) * 6. + t * 0.8 * f32::from(u8::from(p.y > r))), V3::ONE * r, enamel(colour(KEY)));
    }
    s.look.flash = 0.35 * hit(t, 0., 7.);
    s.look.low = 0.92;
    s.look.lows = (0.64, 0.80);
    s.look.lowr = 0.;
    s.look.fade = (1. - smooth(4.6, 6.0, t)).powf(1.4);
    let centre = Say { x: k.wide * 0.5, align: Align::Centre, to: 5.7, ..SAY };
    k.say(&mut s, t, Say { text: "3D films from code. No GPU.", y: 850., size: 50., from: 0.3, ..centre });
    k.say(&mut s, t, Say { text: "github.com/kajisho5/3d-video-skill", face: MONO_BOLD, y: 932., size: 34., from: 0.7, colour: ink(0xFF8A5C), ..centre });
    s
}
