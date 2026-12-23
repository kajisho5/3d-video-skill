//! The beat of a song, so that shots can begin with a bar and blows can fall on a beat.
//!
//! It is for songs that keep their tempo, as those made on a computer do, and says so when one does not. Where a beat is can be
//! measured; which of them begins a bar is a guess, as is whether 75 or 150 is counted.
use std::f32::consts::{FRAC_1_SQRT_2, TAU};
use std::process::{Command, Stdio};

/// samples of sound a second
const SOUND: usize = 24000;
/// how many times a second the strength of the sound is taken
const RATE: usize = 100;
/// the bands that are listened to: low (drums and bass), middle (voices), high (cymbals); and how much a blow in each counts for the beat
const WEIGHT: [f32; 3] = [2.0, 1.0, 0.7];

pub struct Bar {
    pub begins: f32,
    /// low, middle, high and all of it, in decibels: 0 is as loud as a file can be
    pub loud: [f32; 4],
}
pub struct Song {
    pub seconds: f32,
    pub bpm: f32,
    /// the length of a bar in seconds
    pub bar: f32,
    pub steady: bool,
    /// whether it is clear which beat begins a bar
    pub sure: bool,
    pub bars: Vec<Bar>,
}

/// The sound of any file ffmpeg reads, left and right together.
pub fn listen(song: &str) -> Result<Vec<f32>, String> {
    let o = Command::new("ffmpeg")
        .args(["-v", "error", "-i", song, "-map", "0:a:0", "-ac", "1", "-ar", &SOUND.to_string(), "-f", "f32le", "-"])
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("ffmpeg could not be started ({e}): it must be installed"))?;
    if !o.status.success() {
        return Err(format!("ffmpeg cannot read the sound of {song}: {}", String::from_utf8_lossy(&o.stderr).trim()));
    }
    Ok(o.stdout.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect())
}

/// What is left of a sound above or below a pitch: 12 decibels less for each octave beyond it.
fn beyond(x: &[f32], pitch: f32, above: bool) -> Vec<f32> {
    let (sin, cos) = (TAU * pitch / SOUND as f32).sin_cos();
    let slope = sin * FRAC_1_SQRT_2;
    let side = if above { 1. + cos } else { 1. - cos };
    let (b0, b1) = (side * 0.5, if above { -side } else { side });
    let k = 1. / (1. + slope);
    let (mut x1, mut x2, mut y1, mut y2) = (0., 0., 0., 0.);
    x.iter()
        .map(|&x0| {
            let y = (b0 * (x0 + x2) + b1 * x1 + 2. * cos * y1 - (1. - slope) * y2) * k;
            (x2, x1, y2, y1) = (x1, x0, y1, y);
            y
        })
        .collect()
}

/// How much louder each moment is than the two before it: where something is struck.
fn blows(energy: &[f32]) -> Vec<f32> {
    let mut sorted = energy.to_vec();
    sorted.sort_by(f32::total_cmp);
    let loud = sorted[sorted.len() * 95 / 100].max(1e-12);
    let level: Vec<f32> = energy.iter().map(|e| (300. * e / loud).ln_1p()).collect();
    let rise: Vec<f32> = (0..level.len()).map(|i| if i < 2 { 0. } else { (level[i] - level[i - 1].max(level[i - 2])).max(0.) }).collect();
    let mean = (rise.iter().sum::<f32>() / rise.len() as f32).max(1e-9);
    rise.iter().map(|r| r / mean).collect()
}

/// Beats a minute: the distance at which the blows repeat, then exactly.
fn tempo(blows: &[f32]) -> f32 {
    let n = blows.len();
    let mean = blows.iter().sum::<f32>() / n as f32;
    // (each blow a little wider: nobody plays to a hundredth of a second)
    let wide: Vec<f32> = (0..n).map(|i| blows[i] - mean + 0.5 * (blows[(i + n - 1) % n] + blows[(i + 1) % n] - 2. * mean)).collect();
    let again: Vec<f32> = (0..(n / 2).min(8 * RATE)).map(|lag| wide.iter().zip(&wide[lag..]).map(|(a, b)| a * b).sum::<f32>() / (n - lag) as f32).collect();
    let there = |x: f32| again.get(x as usize + 1).map_or(0., |next| again[x as usize] * (1. - x.fract()) + next * x.fract());
    // (a beat repeats after two, three and four beats too)
    let repeats = |lag: f32| there(lag) + 0.5 * there(2. * lag) + 0.25 * there(3. * lag) + 0.5 * there(4. * lag);
    // (of 75 and 150, both of which fit, the one people tend to count: near 125)
    let usual = |bpm: f32| (-0.5 * ((bpm / 125.).log2() / 0.7).powi(2)).exp();
    let score = |bpm: f32| repeats(60. * RATE as f32 / bpm).max(0.) * usual(bpm);
    let most = |tries: &mut dyn Iterator<Item = f32>, score: &dyn Fn(f32) -> f32| tries.map(|x| (score(x), x)).max_by(|a, b| a.0.total_cmp(&b.0)).unwrap().1;
    let mut best = most(&mut (0..=512).map(|i| 50. * 2f32.powf(i as f32 / 240.)), &score);
    // exactly: at the right tempo all blows of the song fall on the same moments of a beat
    let together = |bpm: f32| {
        let turn = std::f64::consts::TAU * bpm as f64 / 60. / RATE as f64;
        let one = |k: f64| {
            let (s, c) = blows.iter().enumerate().fold((0f64, 0f64), |m, (i, b)| {
                let (s, c) = (k * turn * i as f64).sin_cos();
                (m.0 + *b as f64 * s, m.1 + *b as f64 * c)
            });
            s.hypot(c)
        };
        (one(1.) + one(2.) + one(4.)) as f32
    };
    let mut step = best * 0.004;
    while step > 0.001 {
        best = most(&mut (-4..=4).map(|i| best + step * i as f32), &together);
        step /= 3.;
    }
    best
}

/// At which moment of a beat most blows fall, in seconds; `near`: only little more than a fifth of a beat round that moment is looked at.
fn fold(blows: &[f32], from: usize, beat: f32, near: Option<f32>) -> f32 {
    let slots = ((beat * RATE as f32 * 2.).round() as i32).max(8);
    let slot = |t: f32| ((t / beat).rem_euclid(1.) * slots as f32) as i32 % slots;
    let mut sums = vec![0f32; slots as usize];
    for (i, b) in blows.iter().enumerate() {
        sums[slot(((from + i) as f32 + 0.5) / RATE as f32) as usize] += b
    }
    let at = |k: i32| sums[k.rem_euclid(slots) as usize];
    let round = |k: i32| at(k - 1) + at(k) + at(k + 1) + 0.5 * (at(k - 2) + at(k + 2));
    let (a, b) = near.map_or((0, slots), |t| (slot(t) - slots * 22 / 100, slot(t) + slots * 22 / 100 + 1));
    let k = (a..b).max_by(|x, y| round(*x).total_cmp(&round(*y))).unwrap();
    let all = (-3..=3).map(|d| at(k + d)).sum::<f32>().max(1e-9);
    let middle = (-3..=3).map(|d| d as f32 * at(k + d)).sum::<f32>() / all;
    ((k as f32 + 0.5 + middle) / slots as f32 * beat).rem_euclid(beat)
}

/// Finds the beat. `bpm` and `first` (where the first bar begins, in seconds) are taken as they are when they are known; `count`: beats in a bar.
pub fn analyse(sound: &[f32], bpm: Option<f32>, first: Option<f32>, count: usize) -> Result<Song, String> {
    let bands = [beyond(&beyond(sound, 140., false), 140., false), beyond(&beyond(sound, 300., true), 2500., false), beyond(&beyond(sound, 5000., true), 5000., true)];
    let piece = SOUND / RATE;
    let energy = |x: &[f32]| -> Vec<f32> { x.chunks_exact(piece).map(|c| c.iter().map(|v| v * v).sum::<f32>() / piece as f32).collect() };
    let [low, mid, high] = bands.map(|b| energy(&b));
    let e = [low, mid, high, energy(sound)];
    let n = e[3].len();
    let seconds = n as f32 / RATE as f32;
    let loudest = e[3].iter().copied().fold(0., f32::max);
    if seconds < 5. || loudest < 1e-7 {
        return Err("at least 5 seconds of sound are needed".into());
    }
    let parts: Vec<Vec<f32>> = e[..3].iter().map(|x| blows(x)).collect();
    let all: Vec<f32> = (0..n).map(|i| (0..3).map(|k| WEIGHT[k] * parts[k][i]).sum()).collect();
    let bpm = bpm.unwrap_or_else(|| {
        let x = tempo(&all);
        // (a song made on a computer has a whole number of beats a minute: one that would be less than 0.03 s off at its end is meant)
        if (x - x.round()).abs() * seconds / x < 0.03 {
            x.round()
        } else {
            x
        }
    });
    let (beat, bar) = (60. / bpm, 60. / bpm * count as f32);
    let phase = fold(&all, 0, beat, None);
    // does the beat stay where it is? Eight beats at a time
    let eight = ((8. * beat * RATE as f32) as usize).clamp(1, n);
    let mut off: Vec<f32> =
        all.chunks_exact(eight).enumerate().map(|(i, c)| ((fold(c, i * eight, beat, Some(phase)) - phase + beat * 0.5).rem_euclid(beat) - beat * 0.5).abs()).collect();
    off.sort_by(f32::total_cmp);
    let steady = off[off.len() * 8 / 10] < 0.02;
    let mean = |x: &[f32], a: f32, b: f32| {
        let i = |t: f32| ((t * RATE as f32).round().max(0.) as usize).min(n);
        x[i(a)..i(b)].iter().sum::<f32>() / (i(b) - i(a)).max(1) as f32
    };
    let mut sure = true;
    let first = first.unwrap_or_else(|| {
        // the first beat of a bar is struck low, and what changes in a song changes there
        let fits: Vec<[f32; 2]> = (0..count)
            .map(|k| {
                let at: Vec<f32> = (0..).map(|i| phase + (k + i * count) as f32 * beat).take_while(|t| *t < seconds).collect();
                let struck = |t: f32| {
                    let i = (t * RATE as f32) as usize;
                    parts[0][i.saturating_sub(2)..(i + 3).min(n)].iter().copied().fold(0., f32::max)
                };
                let level = |x: &[f32], a: f32, b: f32| (mean(x, a, b) + 1e-6).log10();
                let turns: Vec<f32> =
                    at.iter().filter(|t| **t >= bar && **t + bar <= seconds).map(|&t| e[..3].iter().map(|x| (level(x, t, t + bar) - level(x, t - bar, t)).abs()).sum()).collect();
                [at.iter().map(|t| struck(*t)).sum::<f32>() / at.len().max(1) as f32, turns.iter().sum::<f32>() / turns.len().max(1) as f32]
            })
            .collect();
        let most = [0, 1].map(|i| fits.iter().map(|f| f[i]).fold(1e-9, f32::max));
        let mut points: Vec<(f32, usize)> = fits.iter().enumerate().map(|(k, f)| (f[0] / most[0] + 2. * f[1] / most[1], k)).collect();
        points.sort_by(|a, b| b.0.total_cmp(&a.0));
        sure = points.len() < 2 || points[0].0 - points[1].0 > 0.15;
        // the first bar that begins with the sound, not before it (a hundredth or two early is the same moment)
        let begins = e[3].iter().position(|x| *x > loudest * 1e-4).unwrap() as f32 / RATE as f32 - 0.03;
        let t = phase + points[0].1 as f32 * beat;
        (t + ((begins - t) / bar).ceil() * bar).max(0.)
    });
    let decibels = |x: &[f32], t: f32| 10. * mean(x, t, t + bar).max(1e-10).log10();
    let bars = (0..).map(|i| first + i as f32 * bar).take_while(|t| t + bar * 0.5 < seconds).map(|t| Bar { begins: t, loud: [0, 1, 2, 3].map(|k| decibels(&e[k], t)) }).collect();
    Ok(Song { seconds, bpm, bar, steady, sure, bars })
}

/// What was found, for a person to read.
pub fn tell(s: &Song, count: usize) -> String {
    let mut o = format!("{:.1} s, {} beats a minute: a beat is {:.4} s, a bar of {count} {:.4} s\n", s.seconds, (s.bpm * 100.).round() / 100., s.bar / count as f32, s.bar);
    if !s.steady {
        o += "it does not keep this tempo well, or has no clear beat: cut to it by ear\n"
    }
    let Some(first) = s.bars.first() else { return o };
    o += &format!("the first bar begins at {:.2} s{}\n\n", first.begins, if s.sure { "" } else { " (or a beat or two beside it: listen)" });
    o += " bar  begins    low    mid   high    all\n";
    let top = s.bars.iter().map(|b| b.loud[3]).fold(f32::MIN, f32::max);
    let mut before = first.loud[3];
    for (i, b) in s.bars.iter().enumerate() {
        let [low, mid, high, all] = b.loud;
        let turn = if all - before > 3. {
            "  louder"
        } else if before - all > 3. {
            "  quieter"
        } else {
            ""
        };
        o += &format!("{:4} {:7.2} {low:6.1} {mid:6.1} {high:6.1} {all:6.1}  {}{turn}\n", i + 1, b.begins, "#".repeat((30. + all - top).round().max(0.) as usize));
        before = all
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::hf2;
    /// Drums and bass whose beat is known. The first eight bars are quiet; after them all drums play. `sway`: how uneven the bars are.
    fn song(bpm: f32, first: f32, bars: usize, count: usize, sway: f32) -> Vec<f32> {
        let beat = 60. / bpm;
        let mut x: Vec<f32> = (0..((first + (bars * count) as f32 * beat + 0.5) * SOUND as f32) as u32).map(|i| (hf2(i, 1) - 0.5) * 0.002).collect();
        let mut add = |at: f32, long: f32, sound: &dyn Fn(f32, f32) -> f32| {
            let from = (at * SOUND as f32) as usize;
            for i in 0..(long * SOUND as f32) as usize {
                if let Some(x) = x.get_mut(from + i) {
                    *x += sound(i as f32 / SOUND as f32, hf2((from + i) as u32, 2) * 2. - 1.)
                }
            }
        };
        let mut t = first;
        for bar in 0..bars {
            let (full, note) = (bar >= 8, [55., 65.4, 73.4, 82.4][bar % 4]);
            for b in 0..count {
                if b == 0 || full && b % 2 == 0 {
                    add(t, 0.3, &|s, _| 0.4 * (TAU * 55. * s).sin() * (-s * 14.).exp())
                }
                if full && b % 2 == 1 {
                    add(t, 0.2, &|s, noise| 0.2 * noise * (-s * 22.).exp())
                }
                for half in [0., 0.5] {
                    add(t + half * beat, 0.05, &|s, noise| 0.08 * noise * (-s * 90.).exp())
                }
                add(t, beat * 0.9, &|s, _| if full { 0.12 } else { 0.04 } * (TAU * note * s).sin() * (s * 200.).min(1.));
                t += beat * (1. + sway * (bar as f32).sin())
            }
        }
        x
    }
    #[test]
    fn a_known_beat_is_found() {
        for (bpm, first, count) in [(150., 0., 4), (92.5, 0.37, 4), (128., 1.234, 4), (110., 0.8, 3)] {
            let s = analyse(&song(bpm, first, 20, count, 0.), None, None, count).unwrap();
            assert!((s.bpm - bpm).abs() < 0.05 && (s.bars[0].begins - first).abs() < 0.015, "{bpm} from {first}: {} from {}", s.bpm, s.bars[0].begins);
            assert!(s.steady && s.sure && s.bars.len() == 20, "{bpm}: {} {} {}", s.steady, s.sure, s.bars.len());
            // (all drums come in with bar 9, the only one much louder than the one before it)
            let louder: Vec<usize> = (1..20).filter(|&i| s.bars[i].loud[3] - s.bars[i - 1].loud[3] > 3.).map(|i| i + 1).collect();
            assert_eq!(louder, [9], "{bpm}");
        }
    }
    #[test]
    fn a_beat_that_sways_is_called_so() {
        assert!(!analyse(&song(120., 0.2, 24, 4, 0.02), None, None, 4).unwrap().steady);
    }
    #[test]
    fn what_is_known_better_is_taken() {
        let s = analyse(&song(120., 0.5, 12, 4, 0.), Some(60.), Some(1.5), 4).unwrap();
        assert_eq!((s.bpm, s.bar, s.bars[0].begins), (60., 4., 1.5));
    }
    #[test]
    fn silence_has_no_beat() {
        assert!(analyse(&vec![0.; SOUND * 9], None, None, 4).is_err() && analyse(&[0.5; 99], None, None, 4).is_err());
    }
}
