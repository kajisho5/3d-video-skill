//! What is not said: machines, waves and storms, all of them driven by the bass.
use crate::shapes::*;
use crate::*;

/// Every bar of a drop has two blows: the kick on its first beat, the snare on its third.
const SNARE: f32 = 2. * BEAT;
const HOT: V3 = v(1., 0.30, 0.07);
fn white() -> Mat {
    satin(colour(0xF2F0EA))
}
fn gold() -> Mat {
    metal(colour(0xFFCF7A), 0.16)
}
fn key_() -> Mat {
    enamel(colour(KEY))
}
fn blows(s: &mut Scene, t: f32, strong: f32, seed: u32) {
    let j = jolt(t, 0., 0.11 * strong, seed) + jolt(t, SNARE, 0.08 * strong, seed + 3);
    s.cam.p += j;
    s.cam.at += j * 0.4;
    s.look.flash += 0.26 * hit(t, 0., 13.) + 0.18 * hit(t, SNARE, 13.);
}

/// A loudspeaker as large as a table, and what lies on it.
pub fn speaker(k: &Kit, t: f32) -> Scene {
    let at = 16. + t;
    let on = t / BAR;
    let turn = mix(-0.5, 0.35, on);
    let far = if t < SNARE { 5.6 } else { 4.3 };
    let mut s = stage(camera(v(turn.sin() * far, mix(2.5, 3.1, on), turn.cos() * far), v(0., 0.75, 0.), 42.), 0.26, 1.2 + 0.4 * t);
    let push = 0.10 * sub(at) * (at * TAU * 9.).sin() + 0.22 * (hit(t, 0., 16.) + hit(t, SNARE, 16.));
    let y = 0.42;
    k.put(&mut s, "basket", v(0., y, 0.), M3::I, 1., brushed(0.55));
    own(&mut s, TORUS, v(0., y + 0.02 + push * 0.5, 0.), M3::I, 1.86, plain(V3::ONE * 0.016, 0.42));
    k.put(&mut s, "cone", v(0., y + push, 0.), M3::I, 1., key_());
    k.put(&mut s, "cap", v(0., y + push, 0.), M3::I, 1., gold());
    for i in 0..18 {
        let a = i as f32 / 18. * TAU;
        k.put(&mut s, "ball", v(2.27 * a.cos(), y + 0.12, 2.27 * a.sin()), M3::I, 0.045, metal(V3::ONE * 0.8, 0.15));
    }
    for i in 0..420u32 {
        let h = |k: u32| hf2(i, k + 60);
        let (a, r) = (h(1) * TAU, 0.15 + 1.35 * h(2).sqrt());
        let size = 0.030 + 0.050 * h(3).powi(2);
        let lies = y - 0.50 + 0.46 * smooth(0.6, 1.7, r) + 0.30 * (1. - smooth(0.2, 0.7, r)) + size;
        let (n, d) = if t < SNARE { (0, t) } else { (1, t - SNARE) };
        let up = 2.0 + 1.85 * hf2(i, 70 + n);
        let p = v(r * a.cos(), lies + (up * d - 4.9 * d * d).max(0.), r * a.sin()) + v(h(4) - 0.5, 0., h(5) - 0.5) * (0.5 * t);
        let m = [key_(), white(), black_glass(), metal(V3::ONE * 0.8, 0.2)][(i % 4) as usize];
        s.cube(p, M3::rot(hv(i), h(6) * 6. + t * 9. * (h(7) - 0.5)), V3::ONE * size, m);
    }
    blows(&mut s, t, 1., 100);
    s
}

/// A field of posts: what the song did a moment ago runs outwards through it.
pub fn wave(_: &Kit, t: f32) -> Scene {
    let at = 17.6 + t;
    let turn = if t < SNARE { 0.5 + 0.8 * t } else { -0.9 + 0.8 * t };
    let far = mix(5.2, 4.2, t / BAR);
    let mut s = stage(camera(v(turn.sin() * far, if t < SNARE { 1.8 } else { 3.1 }, turn.cos() * far), v(0., 0.30, 0.), 44.), 0.22, 1.0 + 0.5 * t);
    let n = 27i32;
    for i in -n..=n {
        for j in -n..=n {
            let (x, z) = (i as f32 * 0.205, j as f32 * 0.205);
            let r = x.hypot(z);
            if r > 5.5 {
                continue;
            }
            let then = at - r * 0.105;
            // (a ring for each blow, and between them the ripple of the bass)
            let blow = loud(3, 9, then).powi(2);
            let ripple = (0.5 + 0.5 * (r * 7.0 - at * TAU * 2.5).cos()).powi(2) * loud(0, 12, then);
            let high = 0.05 + (1.15 * blow + 0.85 * ripple) * (1. - 0.12 * r);
            let k = smooth(0.12, 0.55, high);
            let m = enamel(mix3(V3::ONE * 0.018, colour(KEY), k));
            s.cube(v(x, high * 0.5, z), M3::I, v(0.088, high * 0.5, 0.088), m);
        }
    }
    blows(&mut s, t, 1., 110);
    s
}

/// A knot that turns with the bass; the snare changes what it is made of.
pub fn knot(k: &Kit, t: f32) -> Scene {
    let a = wound(19.2, 19.2 + t, 0.5, 4.2);
    let first = t < SNARE;
    let cam = if first { camera(v(-1.0, 1.0, 4.3), v(0., 1.62, 0.), 44.) } else { camera(v(1.3, 2.7, 3.7), v(0., 1.55, 0.), 46.) };
    let mut s = stage(cam, 0.23, 0.8 + 0.7 * t);
    let m = M3::ry(a).mm(&M3::rx(0.5 + 0.7 * a));
    let size = 1.0 + 0.10 * (hit(t, 0., 9.) + hit(t, SNARE, 9.));
    own(&mut s, KNOT, v(0., 1.62, 0.), m, size, if first { gold() } else { key_() });
    // (balls run along inside its bends)
    for i in 0..40 {
        let p = shapes::knot(i as f32 / 40. + 0.16 * a);
        // (round its tube while they go along)
        let (s1, c1) = (i as f32 * 1.7 + 3. * a).sin_cos();
        let q = i as f32 / 40. + 0.16 * a;
        let ahead = (shapes::knot(q + 1e-3) - shapes::knot(q - 1e-3)).norm();
        let (e, f) = frame(ahead);
        let p = (p + (e * c1 + f * s1) * 0.29) * size;
        k.put(&mut s, "ball", v(0., 1.62, 0.) + m.mul(p), M3::I, 0.055, if i % 4 == 0 { key_() } else { metal(V3::ONE * 0.86, 0.08) });
    }
    blows(&mut s, t, 1., 120);
    s
}

/// Through a gun of frames that turn against each other.
pub fn tunnel(k: &Kit, t: f32) -> Scene {
    let at = 20.8;
    let a = wound(at, at + t, 0.4, 2.2) + if t > SNARE { 1.6 * in_out(sat((t - SNARE) / 0.8)) } else { 0. };
    let far = 5.0 * t + 1.6 * (out_expo(sat(t / 0.5)) + out_expo(sat((t - SNARE) / 0.5)));
    let mut s = Scene::new(camera(v(0.25 * (a * 1.3).cos(), 0.25 * (a * 1.3).sin(), -far), v(0., 0., -far - 5.), 62.));
    s.cam.roll = -0.5 * a;
    s.cam.focus = 4.;
    s.floor = None;
    s.studio(WARM, 0.55, 1.0);
    s.fog = (v(0.030, 0.010, 0.005), 0.035);
    for i in 0..58 {
        let turn = 0.16 * i as f32 + a * if i % 2 == 0 { 1. } else { -0.7 };
        let m = if i % 5 == 0 {
            key_()
        } else if i % 2 == 0 {
            black_glass()
        } else {
            brushed(0.6)
        };
        k.put(&mut s, "frame", v(0., 0., 1.4 - 0.60 * i as f32), M3::rz(turn), 1., m);
    }
    k.put(&mut s, "ball", v(0., 0., -far - 13.), M3::I, 0.55, glow(HOT, 14. + 12. * (hit(t, 0., 6.) + hit(t, SNARE, 6.))));
    for z in [-3.2, -8.5] {
        spark(&mut s, v(0., 0., -far + z), v(0., 0., 99.), 0.35, v(1., 0.55, 0.30) * (42. + 40. * (hit(t, 0., 5.) + hit(t, SNARE, 5.))));
    }
    s.look.bloom = 0.16;
    blows(&mut s, t, 0.6, 130);
    s
}

/// One beat for each material.
pub fn matter<const I: usize>(k: &Kit, t: f32) -> Scene {
    // (where the camera stands: round it, how high, how far, how wide it sees; how the room is turned)
    const SEEN: [[f32; 5]; 8] = [
        [-0.55, 0.45, 4.2, 40., 1.6],
        [0.65, 1.90, 4.0, 40., 2.4],
        [-0.15, 0.30, 3.3, 52., 0.9],
        [0.40, 0.80, 3.9, 40., 2.9],
        [-0.55, 1.40, 4.3, 40., 1.2],
        [0.20, 0.55, 3.4, 48., 2.0],
        [0.75, 0.40, 3.9, 42., 0.4],
        [-0.30, 0.60, 3.6, 46., 1.6],
    ];
    let [turn, y, far, fov, room] = SEEN[I];
    let turn = turn + 0.25 * t * if I.is_multiple_of(2) { 1. } else { -1. };
    let far = far - 0.55 * out_cubic(sat(t / BEAT));
    let mut s = stage(camera(v(turn.sin() * far, y, turn.cos() * far) + jolt(t, 0., 0.12, 140 + I as u32), v(0., 0.72, 0.), fov), if I == 4 { 0.17 } else { 0.25 }, room + 0.5 * t);
    let m = match I {
        0 => rust_to(colour(KEY), -9.),
        1 => stone(0.34),
        2 => brushed(0.62),
        3 => black_glass(),
        4 => white(),
        5 => metal(V3::ONE * 0.92, 0.03),
        6 => gold(),
        _ => key_(),
    };
    if I == 4 {
        dim(&mut s, 0.5)
    }
    let size = 1.42 * (1. + 0.09 * hit(t, 0., 11.));
    k.put(&mut s, "3D", v(0., 0.02, 0.), M3::ry(0.06), size, m);
    for i in 0..90u32 {
        let h = |k: u32| hf2(i + 200 * I as u32, k + 90);
        let r = 0.012 + 0.03 * h(1).powi(2);
        let side = h(2) * 2. - 1.;
        let p = thrown(v(side * 1.2, 0.1 + 1.3 * h(3), 0.3), v(side * 3., 1. + 2.5 * h(4), 3.4 * h(5)), r, t + 0.05);
        s.cube(p, M3::rot(hv(i), t * 14. * (h(6) - 0.5) + 6. * h(7)), V3::ONE * r, m);
    }
    s.look.flash = 0.34 * hit(t, 0., 13.);
    s
}

/// The long rise: a drill that turns faster and faster, until it points at us and there is nothing else.
pub fn drill(_: &Kit, t: f32) -> Scene {
    let on = t / BAR;
    let a = 3. * t + 7. * t * t * t;
    // (its tip is in the middle; the camera goes from its side to its front, and in)
    let turn = mix(-1.12, -0.05, in_out(on));
    let far = mix(4.3, 0.95, in_cubic(on) * 0.55 + on * 0.45);
    let tip = v(0., 1.15, 0.);
    let shake = v(wob(t * 31., 7), wob(t * 28., 8), 0.) * (0.035 * on * on);
    let mut s =
        stage(camera(tip + v(turn.sin() * far, mix(0.35, 0.05, on), turn.cos() * far) + shake, tip + v(0., 0., mix(-1.15, 0., smooth(0.2, 0.9, on))), 44.), 0.26, 1.4 + 0.5 * t);
    s.cam.roll = -0.5 * on * on;
    s.cam.lens = 0.005;
    let m = M3::rx(-PI * 0.5).mm(&M3::ry(-a));
    own(&mut s, DRILL, tip, m, 1.0, metal(v(0.80, 0.81, 0.84), 0.17));
    // sparks from its tip
    for i in 0..320u32 {
        let h = |k: u32| hf2(i, k + 120);
        let life = 0.36 + 0.3 * h(1);
        let n = ((t + h(2) * life) / life).floor();
        let age = t + h(2) * life - n * life;
        let g = |k: u32| hf2(i + 777 * n as u32, k + 130);
        let round = g(1) * TAU;
        let fast = 1.4 + 3.0 * g(2);
        let p = tip + v(0., 0., 0.03) + v(round.cos() * fast, round.sin() * fast + 0.6, 0.9 * g(3) - 0.2) * age - V3::Y * (4.9 * age * age);
        let r = (0.0085 * (1. - age / life) + 0.0008) * mix(1., 0.45, on);
        s.cube(v(p.x, p.y.max(0.01), p.z), M3::rot(hv(i), 3. * h(5)), V3::ONE * r, glow(HOT + v(0., 0.2, 0.05), 16. * (1. - age / life)));
    }
    spark(&mut s, tip + v(0., 0., 0.30), tip, 0.10, v(1., 0.5, 0.2) * (60. + 50. * growl(25.6 + t)));
    s.look.flash = 0.30 * hit(t, 0., 12.);
    s.look.bloom = 0.16;
    s
}

/// What drew all this: two blows with a silence between.
pub fn cores(k: &Kit, t: f32) -> Scene {
    let cam = camera(v(mix(-0.75, -0.35, t / BAR), 0.62, 5.1), v(0., 0.98, 0.), 38.);
    let mut s = stage(cam, 0.26, 1.6 + 0.2 * t);
    k.put(&mut s, "4", v(0., 0.03 * hit(t, 0., 10.), -0.75), M3::ry(-0.10), 2.05, key_());
    let drop = if t < 0.5 { 8. } else { 1.8 * fall(t, SNARE, 0.25) };
    k.put(&mut s, "cores", v(0., drop, 0.45), M3::ry(0.05), 2.75 / k.width("cores"), white());
    for i in 0..260u32 {
        let h = |k: u32| hf2(i, k + 150);
        let second = i % 4 == 1;
        let r = 0.010 + 0.034 * h(1).powi(3);
        let side = h(2) * 2. - 1.;
        let p = thrown(
            v(side * if second { 1.4 } else { 0.8 }, 0.03, if second { 0.65 } else { -0.4 }),
            v(side * 2.6, 1. + 3.4 * h(3) * h(3), 0.6 + 2.6 * h(4)),
            r,
            if second { t - SNARE } else { t + 0.04 },
        );
        let hot = i % 5 == 0;
        s.cube(p, M3::rot(hv(i), 9. * t * (h(5) - 0.5) + 6. * h(6)), V3::ONE * r, if hot { glow(HOT, 5.) } else { black_glass() });
    }
    // (the music is silent here)
    let dark = smooth(0.50, 0.54, t) * (1. - smooth(0.785, 0.80, t));
    dim(&mut s, 1. - dark);
    blows(&mut s, t, 1.3, 160);
    s
}

/// Two thousand cubes round a thing that does not move.
pub fn storm(k: &Kit, t: f32) -> Scene {
    let at = 30.4;
    let a = wound(at, at + t, 0.6, 4.4);
    let first = t < SNARE;
    let cam = if first { camera(v(-1.5, 0.75, 5.2), v(0., 1.15, 0.), 44.) } else { camera(v(1.2, 3.6, 4.4), v(0., 0.95, 0.), 46.) };
    let mut s = stage(cam, 0.26, 1.2 + 0.5 * t);
    k.put(&mut s, "3D", v(0., 0., 0.), M3::ry(if first { -0.2 } else { 0.25 }), 1.45, key_());
    // (at the end of the bar the growl lets go of them)
    let go = out_cubic(sat((t - 1.2) / 0.4));
    for i in 0..2200u32 {
        let h = |k: u32| hf2(i, k + 170);
        let up = (h(1) + 0.10 * a * (0.3 + h(2))).fract();
        let r = (1.45 + 1.5 * h(3) + 0.7 * up) * (1. + 0.9 * go * h(4)) + 0.25 * (hit(t, 0., 6.) + hit(t, SNARE, 6.)) * h(4);
        let round = h(5) * TAU + a * (1.9 / r.max(0.8));
        let size = 0.018 + 0.045 * h(6).powi(2);
        let p = v(r * round.cos(), 0.08 + 3.6 * up, r * round.sin());
        let m = if i % 6 == 0 {
            key_()
        } else if i % 3 == 0 {
            white()
        } else if i % 2 == 0 {
            black_glass()
        } else {
            metal(V3::ONE * 0.8, 0.22)
        };
        s.cube(p, M3::rot(hv(i), h(7) * 6. + 3. * a), V3::ONE * (size * smooth(0., 0.06, up) * smooth(1., 0.94, up)).max(0.0005), m);
    }
    blows(&mut s, t, 1., 170);
    s
}

/// Low over a town whose towers are the bands of the song.
pub fn city(_: &Kit, t: f32) -> Scene {
    let at = 32. + t;
    let far = 5.2 * t + 1.5 * (out_expo(sat(t / 0.5)) + out_expo(sat((t - SNARE) / 0.5)));
    let bank = 0.30 * (t * 3.9).sin();
    let mut s = Scene::new(camera(v(0.35 * (t * 3.9).cos(), mix(1.15, 0.85, t / BAR), 3. - far), v(0., 0.80, -3. - far), 60.));
    s.cam.roll = bank;
    s.cam.focus = 7.;
    s.cam.lens = 0.004;
    s.studio(ROOF, 0.34, 0.6);
    s.fog = (v(0.012, 0.005, 0.003), 0.03);
    for j in 0..60i32 {
        for i in -9..=9i32 {
            if i == 0 {
                continue;
            }
            let n = ((j * 19 + i + 9) as u32, 190);
            let h = |k: u32| hf2(n.0, n.1 + k);
            let (x, z) = (i as f32 * 0.62 + if i > 0 { -0.02 } else { 0.02 }, 2.4 - 0.62 * j as f32);
            let band = (h(1) * 20.) as usize;
            let high = (0.25 + 1.5 * h(2).powi(2) + 0.10 * i.abs() as f32) * (0.62 + 0.85 * loud(band, band + 3, at));
            let half = 0.20 + 0.07 * h(3);
            let m = match (h(4) * 10.) as i32 {
                0 | 1 => key_(),
                2..=4 => brushed(0.6),
                5 | 6 => stone(0.22),
                _ => black_glass(),
            };
            s.cube(v(x, high * 0.5, z), M3::I, v(half, high * 0.5, half), m);
            // (a burning edge on the roof)
            if h(5) > 0.80 {
                s.cube(v(x, high + 0.012, z), M3::I, v(half * 0.96, 0.010, half * 0.96), glow(HOT, 3. + 9. * loud(band, band + 3, at)));
            }
        }
    }
    spark(&mut s, v(0., 2.4, -1.5 - far), v(0., 0., -4. - far), 0.7, v(20., 17., 15.) * (1. + hit(t, 0., 6.) + hit(t, SNARE, 6.)));
    s.look.bloom = 0.15;
    blows(&mut s, t, 0.7, 180);
    s
}

/// Wheels that really mesh, turned by the bass; the end of the bar turns them back.
pub fn gears(k: &Kit, t: f32) -> Scene {
    let at = 33.6;
    let a = 0.75 * wound(at, at + t, 0.3, 2.6) - 3.4 * in_cubic(sat((t - 1.15) / 0.45));
    let first = t < SNARE;
    let cam = if first { camera(v(-1.7, 1.0, 3.5), v(-0.15, 1.35, 0.), 48.) } else { camera(v(0.9, 1.7, 4.4), v(0.05, 1.42, 0.), 44.) };
    let mut s = stage(cam, 0.27, 2.2 + 0.5 * t);
    // (which wheel each one is driven by, in which direction it stands from it, its size, its place in depth)
    let plan: [(usize, f32, usize); 8] = [(0, 0., 0), (0, 0.62, 1), (0, -0.75, 2), (1, 2.05, 2), (0, 2.45, 2), (0, 3.75, 1), (2, 0.35, 1), (1, 0.75, 0)];
    let r = |g: usize| TEETH[g] as f32 * 0.05;
    let mut done: Vec<(V3, f32, usize)> = vec![];
    for (i, (from, way, g)) in plan.iter().enumerate() {
        let (p, turn) = if i == 0 {
            (v(-0.25, 1.38, 0.), a)
        } else {
            let (q, b, d) = done[*from];
            let (sd, sg) = (TAU / TEETH[d] as f32, TAU / TEETH[*g] as f32);
            let x = (way - b) / sd - 0.5;
            (q + v(way.cos(), way.sin(), 0.) * (r(d) + r(*g)), way + PI - sg * (1. - x))
        };
        done.push((p, turn, *g));
        let m = [gold(), brushed(0.62), key_(), key_(), white(), black_glass(), metal(V3::ONE * 0.85, 0.12), brushed(0.5)][i];
        k.put(&mut s, &format!("gear{g}"), p, M3::rz(turn), 1., m);
        k.put(&mut s, "ball", p, M3::I, r(*g) * 0.15, metal(V3::ONE * 0.8, 0.2));
    }
    blows(&mut s, t, 1., 190);
    s
}

/// Discs with the rainbow in their grooves. The music stops, and so do they.
pub fn discs(_: &Kit, t: f32) -> Scene {
    // time runs, stands, and runs again
    let w = 0.42 * out_expo(sat(t / 0.42)) + 0.03 * t + 0.26 * out_cubic(sat((t - SNARE) / 0.8));
    let mut s = Scene::new(camera(v(mix(-0.8, 0.9, t / BAR), 1.15, 4.9), v(0., 1.35, 0.), 46.));
    s.studio(ROUND, 0.34, 0.7 + 0.9 * w);
    s.lamps();
    for i in 0..34u32 {
        let h = |k: u32| hf2(i, k + 210);
        let round = i as f32 * 2.399;
        let out = 0.35 + (0.5 + 2.6 * h(1)) * w * 1.3;
        let p = v(round.cos() * out * 1.1, 1.35 + round.sin() * out, -1.2 + 3.4 * h(2) * w + 0.5 * h(3));
        let m = M3::rot(hv(i), h(4) * 1.2 + w * (3. + 5. * h(5))).mm(&M3::rx(PI * 0.5 + 0.5 * (h(6) - 0.5)));
        s.round(p, m, 0.60, 0.008, 0.125, disc());
    }
    blows(&mut s, t, 1., 200);
    s
}

/// Everything there was, on one stage, before the end.
pub fn all(k: &Kit, t: f32) -> Scene {
    let at = 36.8;
    let a = wound(at, at + t, 0.5, 3.6);
    let on = out_cubic(sat(t / 1.2));
    let back = in_cubic(sat((t - 1.2) / 0.4));
    let turn = mix(0.55, -0.25, on);
    let far = mix(3.4, 7.0, on) - 3.4 * back;
    let mut s = stage(camera(v(turn.sin() * far, mix(0.6, 2.0, on), turn.cos() * far), v(0., mix(0.7, 0.95, on), 0.), 42.), 0.27, 1.6 + 0.4 * t);
    k.put(&mut s, "3D", v(0., 0.03 * hit(t, 0., 9.), 0.2), M3::ry(-0.05), 1.35, key_());
    own(&mut s, KNOT, v(-1.75, 2.05, -1.2), M3::ry(a).mm(&M3::rx(0.6 * a)), 0.62, gold());
    own(&mut s, DRILL, v(1.85, 0.05, -1.3), M3::ry(2. * a), 0.72, metal(v(0.80, 0.81, 0.84), 0.17));
    for (i, (x, y, g)) in [(-2.2, 0.85, 1usize), (-3.05, 0.0, 2)].iter().enumerate() {
        k.put(
            &mut s,
            &format!("gear{g}"),
            v(*x, *y + if i == 1 { 0.55 } else { 0. }, -0.8),
            M3::rz(a * if i == 0 { 1. } else { -1.6 }),
            1.,
            if i == 0 { brushed(0.6) } else { white() },
        );
    }
    for i in 0..5 {
        let r = i as f32 * 0.35;
        s.round(v(2.35 - 0.35 * r, 0.61, 0.35 - r), M3::ry(-0.5).mm(&M3::rx(PI * 0.5)).mm(&M3::ry(a)), 0.60, 0.008, 0.125, disc());
    }
    for i in 0..1400u32 {
        let h = |k: u32| hf2(i, k + 230);
        let (x, z) = ((h(1) - 0.5) * 9., (h(2) - 0.6) * 7.);
        let size = 0.018 + 0.036 * h(3).powi(2);
        let y = 5.2 * h(4) + 1.6 - 2.4 * t - 4.9 * t * t * 0.4;
        let down = y < size;
        s.cube(
            v(x, y.max(size), z),
            if down { M3::ry(h(5) * 6.) } else { M3::rot(hv(i), 6. * h(6) + 7. * t * (h(7) - 0.5)) },
            V3::ONE * size,
            [key_(), white(), black_glass(), gold()][(i % 4) as usize],
        );
    }
    blows(&mut s, t, 1., 220);
    s.look.flash += 0.7 * smooth(1.48, 1.6, t);
    s
}
