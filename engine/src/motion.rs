//! How things and cameras move. Nothing here goes at an even speed: things fall, land, swing back and come to rest.
//! Every one is a function of time alone, so any frame can be drawn on its own.
use crate::{math::*, rt::*};
use std::f32::consts::{FRAC_PI_2, TAU};

const G: f32 = 9.8;

/// A camera at `p` that looks at `at`, which is what is sharp; `fov` is how high it sees, in degrees.
pub fn camera(p: V3, at: V3, fov: f32) -> Cam {
    Cam { p, at, roll: 0., fov, lens: 0.012, focus: (at - p).len(), up: V3::Y }
}

/// Where a point lands on a frame `wide` x 1080, and how many pixels one unit has there. None: behind the camera.
pub fn place(c: &Cam, p: V3, wide: f32) -> Option<(f32, f32, f32)> {
    let ahead = (c.at - c.p).norm();
    let (r, u) = (ahead.cross(V3::Y).norm(), ahead.cross(V3::Y).norm().cross(ahead));
    let (s, k) = c.roll.sin_cos();
    let (right, up) = (r * k + u * s, u * k - r * s);
    let d = p - c.p;
    let far = d.dot(ahead);
    if far < 0.05 {
        return None;
    }
    let unit = 540. / ((c.fov.to_radians() * 0.5).tan() * far);
    Some((wide * 0.5 + d.dot(right) * unit, 540. - d.dot(up) * unit, unit))
}

/// Moves a camera back or nearer, and sideways, until the points lie between two columns of the frame.
pub fn fit(mut c: Cam, points: &[V3], x0: f32, x1: f32, wide: f32) -> Cam {
    for _ in 0..14 {
        let seen: Vec<_> = points.iter().filter_map(|p| place(&c, *p, wide)).collect();
        if seen.is_empty() {
            break;
        }
        let (a, b) = seen.iter().fold((f32::MAX, f32::MIN), |m, s| (m.0.min(s.0), m.1.max(s.0)));
        let unit = seen.iter().map(|s| s.2).sum::<f32>() / seen.len() as f32;
        let back = ((b - a) / (x1 - x0)).clamp(0.7, 1.4);
        let right = (c.at - c.p).norm().cross(V3::Y).norm();
        let side = right * (((a + b) - (x0 + x1)) * 0.5 / unit);
        c.p = c.at + (c.p - c.at) * back + side;
        c.at += side;
        c.p.y = c.p.y.max(0.14);
    }
    c.focus = (c.at - c.p).len();
    c
}

/// A smooth way through points in time, at rest at both ends.
pub fn key(t: f32, k: &[(f32, V3)]) -> V3 {
    let n = k.len();
    if t <= k[0].0 {
        return k[0].1;
    }
    if t >= k[n - 1].0 {
        return k[n - 1].1;
    }
    let i = (0..n - 1).find(|&i| t < k[i + 1].0).unwrap();
    let speed = |j: usize| if j == 0 || j == n - 1 { V3::O } else { (k[j + 1].1 - k[j - 1].1) / (k[j + 1].0 - k[j - 1].0) };
    let h = k[i + 1].0 - k[i].0;
    let s = (t - k[i].0) / h;
    let (s2, s3) = (s * s, s * s * s);
    k[i].1 * (2. * s3 - 3. * s2 + 1.) + speed(i) * (h * (s3 - 2. * s2 + s)) + k[i + 1].1 * (3. * s2 - 2. * s3) + speed(i + 1) * (h * (s3 - s2))
}

/// 1 at `t0`, then dying away, faster with a larger `k`: a flash, a shake, a glow. Nothing before it.
pub fn hit(t: f32, t0: f32, k: f32) -> f32 {
    // (a frame on the beat can lie a hair before it: 1248 / 30 - 41.6 is not quite 0)
    if t < t0 - 0.002 {
        0.
    } else {
        (-(t - t0).max(0.) * k).exp()
    }
}

/// How far a camera is shaken by a blow at `t0`: add it to where the camera is.
pub fn jolt(t: f32, t0: f32, strength: f32, seed: u32) -> V3 {
    v(wob(t * 27., seed), wob(t * 33., seed + 1), wob(t * 24., seed + 2)) * (strength * hit(t, t0, 8.5))
}

/// The small unrest of a camera held by hand: add it to where the camera is.
pub fn hand(t: f32) -> V3 {
    v(wob(t * 1.1, 41), wob(t * 0.9, 42), wob(t * 0.7, 43)) * 0.012
}

/// How high a thing is that lands at `land`: it falls under its own weight, bounces up at `up` units a second, and rests.
/// Heavy things hardly bounce: 0.2 for a block of steel, 2 for a ball.
pub fn fall(t: f32, land: f32, up: f32) -> f32 {
    let mut d = t - land;
    if d < 0. {
        return 0.5 * G * d * d;
    }
    let mut up = up;
    for _ in 0..4 {
        let air = 2. * up / G;
        if d < air {
            return up * d - 0.5 * G * d * d;
        }
        d -= air;
        up *= 0.35;
    }
    0.
}

/// A small box, `r` from its middle to its side, thrown from `p` with the speed `u` over the floor (y = 0):
/// where it is and how it is turned after `t` seconds. It bounces, slides and ends on a flat side.
pub fn toss(i: u32, p: V3, u: V3, r: f32, t: f32) -> (V3, M3) {
    let (mut p, mut u, mut left) = (p, u, t.max(0.));
    for _ in 0..7 {
        let down = (u.y * u.y + 2. * G * (p.y - r).max(0.)).sqrt();
        let air = (u.y + down) / G;
        if left < air {
            p = p + u * left - V3::Y * (0.5 * G * left * left);
            left = 0.;
            break;
        }
        p += u * air;
        p.y = r;
        u = v(u.x * 0.62, down * 0.36, u.z * 0.62);
        left -= air;
        if u.y < 0.12 {
            break;
        }
    }
    if left > 0. {
        p.y = r;
        p += v(u.x, 0., u.z) * (0.12 * (1. - (-left * 8.).exp()));
    }
    let turned = out_cubic((t / (0.55 + 0.75 * hf2(i, 71))).min(1.));
    let quarters = (2. + (hf2(i, 72) * 4.).floor()) * FRAC_PI_2 * if hf2(i, 73) > 0.5 { 1. } else { -1. };
    (p, M3::ry(hf2(i, 74) * TAU + 2.5 * turned).mm(&M3::rx(quarters * turned)))
}
