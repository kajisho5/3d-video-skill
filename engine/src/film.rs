//! The program a film becomes: pictures of it, a check of it, the whole film, or pieces of it for many machines.
use crate::{beats, kit::*, maps::Maps, post::*, rt::*, settle::*};
use std::collections::VecDeque;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{exit, Child, Command, Stdio};
use std::time::Instant;

/// One shot of the film: its name, how many seconds it lasts, and what there is to see `t` seconds after it began.
pub type Shot = (&'static str, f32, fn(&Kit, f32) -> Scene);

const HELP: &str = "\
still <seconds,...>    pictures of the film at these moments          out/still-003.50.png
sheet [each]           some moments of every shot on one picture (3)  out/sheet.png
check                  finds words that are too small, too short to read or outside the frame, and things that come or go inside a frame
render                 the film                                       out/film.mp4
plan <machines>        deals the film out to machines: JSON, for `pieces`
pieces <a-b> ...       those frames, each piece a file of its own     out/pieces/00000.mkv
join <folder>          one film from pieces                           out/film.mp4
beats <song>           how fast a song is, where its bars begin and how strong each is

-o <file or folder>    where to write
--size 1080x1080       how large the picture is
--fps 30               how many pictures a second
--rays 6               how much light is followed for each pixel: 3 for a draft, 6 to 12 for the film
--fine 1               0.5 follows it for every second pixel each way: four times as fast, and softer
--song <file>          the sound of the film
--from 0  --to <end>   only this part (seconds; for `render`)
--threads <all>
--bpm, --first <s>     for `beats`: the tempo, and where the first bar begins, if you know better
--count 4              for `beats`: beats in a bar";

/// How long the shutter stays open, in parts of a frame.
const SHUTTER: f32 = 0.55;
/// How many frames before and after a frame help it.
const NEAR: i32 = 2;
/// Frames in a piece, at most.
const PIECE: i32 = 40;

struct Options {
    size: (usize, usize),
    fps: f32,
    rays: u32,
    fine: f32,
    song: Option<String>,
    from: Option<f32>,
    to: Option<f32>,
    out: Option<PathBuf>,
    threads: usize,
    bpm: Option<f32>,
    first: Option<f32>,
    count: usize,
    words: Vec<String>,
}
fn options(args: impl Iterator<Item = String>) -> Result<Options, String> {
    let all = std::thread::available_parallelism().map_or(4, |n| n.get());
    let mut o =
        Options { size: (1080, 1080), fps: 30., rays: 6, fine: 1., song: None, from: None, to: None, out: None, threads: all, bpm: None, first: None, count: 4, words: vec![] };
    let mut args = args;
    fn read<T: std::str::FromStr>(name: &str, x: &str) -> Result<T, String> {
        x.parse().map_err(|_| format!("{name} {x}: a number was expected"))
    }
    while let Some(a) = args.next() {
        if !a.starts_with('-') {
            o.words.push(a);
            continue;
        }
        let x = args.next().ok_or(format!("{a} needs a value"))?;
        match a.as_str() {
            "-o" => o.out = Some(x.into()),
            "--size" => {
                let (w, h) = x.split_once('x').ok_or("--size is written like 1080x1080")?;
                o.size = (read(&a, w)?, read(&a, h)?);
                if o.size.0 % 2 + o.size.1 % 2 > 0 || o.size.0.min(o.size.1) < 16 {
                    return Err("--size: both sides must be even and at least 16".into());
                }
            }
            "--fps" => o.fps = read(&a, &x)?,
            "--rays" => o.rays = read::<u32>(&a, &x)?.max(1),
            "--fine" => o.fine = read::<f32>(&a, &x)?.clamp(0.1, 1.),
            "--song" => o.song = Some(x),
            "--from" => o.from = Some(read(&a, &x)?),
            "--to" => o.to = Some(read(&a, &x)?),
            "--threads" => o.threads = read::<usize>(&a, &x)?.max(1),
            "--bpm" => o.bpm = Some(read::<f32>(&a, &x)?.clamp(20., 400.)),
            "--first" => o.first = Some(read::<f32>(&a, &x)?.max(0.)),
            "--count" => o.count = read::<usize>(&a, &x)?.max(1),
            _ => return Err(format!("{a}: no such option")),
        }
    }
    Ok(o)
}

struct Film<'a> {
    kit: Kit,
    maps: Option<Maps>,
    clean: Option<Oidn>,
    shots: &'a [Shot],
    o: Options,
}
impl Film<'_> {
    fn frames(&self) -> i32 {
        (self.shots.iter().map(|s| s.1).sum::<f32>() * self.o.fps).round() as i32
    }
    /// which shot a frame belongs to, and how long that shot has been going on
    fn shot(&self, frame: i32) -> (usize, f32) {
        let t = frame as f32 / self.o.fps;
        let mut begins = 0.;
        for (i, s) in self.shots.iter().enumerate() {
            // (a frame on the beat can lie a hair before it)
            if t < begins + s.1 - 1e-4 || i + 1 == self.shots.len() {
                return (i, t - begins);
            }
            begins += s.1;
        }
        unreachable!("a film has shots")
    }
    /// the scene when the shutter opens and when it closes
    fn scenes(&self, frame: i32) -> (Scene, Scene) {
        let (i, t) = self.shot(frame);
        let draw = self.shots[i].2;
        (draw(&self.kit, t), draw(&self.kit, t + SHUTTER / self.o.fps))
    }
    /// follows the light of one frame
    fn draw(&self, frame: i32) -> Frame {
        let (open, mut shut) = self.scenes(frame);
        if !same_things(&open, &shut) {
            // (nothing to blur between: `check` tells the author)
            shut = open.clone();
        }
        let (w, h) = self.inner();
        let world = World::new(&open, &shut, &self.kit.meshes, &self.kit.prints, &self.kit.pics, self.maps.as_ref().unwrap(), (0., 0., w as f32, h as f32));
        let seed = frame as u32 * 7 + 11;
        let first = world.first(w, h, self.o.threads);
        let (light, _) = world.render(w, h, self.o.rays, 0.03, seed, self.o.threads, &World::edges(&first, w, h), 8);
        Frame::new(frame, self.shot(frame).0, light, first, open.look, open.labels.clone(), seed, self.o.threads)
    }
    /// how many pixels light is followed for
    fn inner(&self) -> (usize, usize) {
        let n = |x: usize| ((x as f32 * self.o.fine).round() as usize).max(8);
        (n(self.o.size.0), n(self.o.size.1))
    }
    /// turns the light of a frame into a picture, helped by the frames next to it
    fn finish(&self, frames: &[&Frame], i: usize) -> Vec<u8> {
        let (mut light, _) = settle(frames, i, self.o.threads);
        if let Some(c) = &self.clean {
            c.run(&mut light)
        }
        let f = frames[i];
        finish(&light, &f.look, &f.labels, &self.kit.fonts, self.o.size.0, self.o.size.1, f.seed, self.o.threads)
    }
    fn picture(&self, frame: i32) -> Vec<u8> {
        self.finish(&[&self.draw(frame)], 0)
    }
    /// draws frames a to b (without b) one after another
    fn range(&self, a: i32, b: i32, mut give: impl FnMut(i32, Vec<u8>)) {
        let mut near: VecDeque<Frame> = VecDeque::new();
        for f in a..b {
            for i in (f - NEAR).max(0)..=(f + NEAR).min(self.frames() - 1) {
                // (a frame of another shot is of no help)
                if self.shot(i).0 == self.shot(f).0 && !near.iter().any(|x| x.i == i) {
                    near.push_back(self.draw(i));
                }
            }
            while near.front().is_some_and(|x| x.i < f - NEAR) {
                near.pop_front();
            }
            let help: Vec<&Frame> = near.iter().filter(|x| (x.i - f).abs() <= NEAR).collect();
            let i = help.iter().position(|x| x.i == f).unwrap();
            give(f, self.finish(&help, i));
        }
    }
    fn song(&self, from: i32, frames: i32) -> Vec<String> {
        let Some(song) = &self.o.song else { return vec![] };
        let s = |f: i32| format!("{:.5}", f as f32 / self.o.fps);
        // (a song that ends before the film is followed by silence)
        ["-ss", &s(from), "-i", song, "-map", "0:v", "-map", "1:a", "-af", "apad", "-c:a", "aac", "-b:a", "256k", "-t", &s(frames)].map(String::from).into()
    }
}

/// whether both have the same shapes in the same order: only then is it known what moved where
fn same_things(a: &Scene, b: &Scene) -> bool {
    a.objs.len() == b.objs.len() && a.objs.iter().zip(&b.objs).all(|(a, b)| a.shape == b.shape) && a.lights.len() == b.lights.len()
}

/// H.264 as phones, browsers and X take it
const MP4: [&str; 22] = [
    "-vf",
    "scale=out_color_matrix=bt709:out_range=tv",
    "-c:v",
    "libx264",
    "-preset",
    "slow",
    "-crf",
    "14",
    "-profile:v",
    "high",
    "-pix_fmt",
    "yuv420p",
    "-color_primaries",
    "bt709",
    "-color_trc",
    "bt709",
    "-colorspace",
    "bt709",
    "-movflags",
    "+faststart",
    "-map_metadata",
    "-1",
];
/// nearly without loss, for pieces
const PIECES: [&str; 16] = [
    "-vf",
    "scale=out_color_matrix=bt709:out_range=tv",
    "-c:v",
    "libx264",
    "-preset",
    "fast",
    "-crf",
    "5",
    "-pix_fmt",
    "yuv444p10le",
    "-color_primaries",
    "bt709",
    "-color_trc",
    "bt709",
    "-colorspace",
    "bt709",
];

/// an ffmpeg that takes raw pictures and writes `to`
fn ffmpeg(size: (usize, usize), fps: f32, how: &[String], to: &Path) -> Child {
    if let Some(d) = to.parent() {
        std::fs::create_dir_all(d).unwrap_or_else(|e| fail(&format!("{}: {e}", d.display())));
    }
    let mut c = Command::new("ffmpeg");
    c.args(["-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", &format!("{}x{}", size.0, size.1), "-r", &fps.to_string(), "-i", "-"]);
    c.args(how).arg(to).stdin(Stdio::piped()).spawn().unwrap_or_else(|e| fail(&format!("ffmpeg could not be started ({e}): it must be installed")))
}
fn end(mut c: Child, to: &Path) {
    drop(c.stdin.take());
    if !c.wait().is_ok_and(|s| s.success()) {
        fail(&format!("ffmpeg could not write {}", to.display()))
    }
}
fn save(d: &[u8], size: (usize, usize), to: &Path) {
    let mut c = ffmpeg(size, 1., &["-frames:v".into(), "1".into()], to);
    c.stdin.as_mut().unwrap().write_all(d).unwrap_or_else(|e| fail(&format!("{}: {e}", to.display())));
    end(c, to);
    println!("{}", to.display());
}
fn fail(why: &str) -> ! {
    eprintln!("{why}");
    exit(1)
}
fn strings(a: &[&str]) -> Vec<String> {
    a.iter().map(|x| x.to_string()).collect()
}

/// How many seconds a line takes to read, as subtitles are timed: three words a second, or four characters
/// where words are not set apart (Japanese, Chinese).
fn reading(text: &str) -> f32 {
    let joined = |c: char| matches!(c, '\u{3005}'..='\u{3007}' | '\u{3040}'..='\u{30FF}' | '\u{3400}'..='\u{9FFF}' | '\u{F900}'..='\u{FAFF}' | '\u{20000}'..='\u{3FFFF}');
    let characters = text.chars().filter(|c| joined(*c)).count() as f32;
    let words = text.split(|c: char| c.is_whitespace() || joined(c)).filter(|w| w.contains(char::is_alphanumeric)).count() as f32;
    words / 3. + characters / 4.
}

/// What is wrong with a film, in words; empty if nothing is.
fn check(f: &Film) -> Vec<String> {
    let mut wrong = vec![];
    let mut frame = 0;
    for (n, shot) in f.shots.iter().enumerate() {
        // (each line of words: how many frames all of it is there, and where it was then)
        let mut lines: Vec<(Said, i32)> = vec![];
        let mut jumps = None;
        while frame < f.frames() && f.shot(frame).0 == n {
            let (a, b) = f.scenes(frame);
            let t = f.shot(frame).1;
            if jumps.is_none() && !same_things(&a, &b) {
                jumps = Some(t);
            }
            for s in a.said {
                match lines.iter_mut().find(|l| l.0.text == s.text) {
                    Some(l) if s.whole => *l = (s, l.1 + 1),
                    Some(_) => {}
                    None => lines.push((s.clone(), s.whole as i32)),
                }
            }
            frame += 1;
        }
        let name = shot.0;
        if let Some(t) = jumps {
            wrong.push(format!("{name}: a thing or a lamp comes or goes inside a frame at {t:.2} s, so that frame is not blurred. Keep it in the scene and move it out of sight"));
        }
        for (s, frames) in lines {
            let there = frames as f32 / f.o.fps;
            // (and half a second to find them)
            let needed = 0.5 + reading(&s.text);
            if there < needed {
                wrong.push(format!("{name}: {:?} is there for {there:.1} s; reading it takes {needed:.1} s", s.text));
            }
            // (on a phone the frame is about 390 points wide; 9 points is as small as capitals should get)
            let least = f.kit.wide * 9. / 390.;
            if s.size < least {
                wrong.push(format!("{name}: {:?} is {:.0} high; on a phone it needs {least:.0}", s.text, s.size));
            }
            if s.x0 < 30. || s.x1 > f.kit.wide - 30. || s.y > 1050. || s.y - s.size < 30. {
                wrong.push(format!("{name}: {:?} is at the edge of the frame or outside it", s.text));
            }
        }
    }
    wrong
}

/// `plan`: the frames in pieces, dealt out so that every machine gets some of every shot
fn plan(f: &Film, machines: usize) -> String {
    let (mut pieces, mut a) = (vec![], 0);
    while a < f.frames() {
        let mut b = a + 1;
        while b < f.frames() && f.shot(b).0 == f.shot(a).0 {
            b += 1;
        }
        let n = (b - a + PIECE - 1) / PIECE;
        pieces.extend((0..n).map(|i| (a + (b - a) * i / n, a + (b - a) * (i + 1) / n)));
        a = b;
    }
    let machines = machines.clamp(1, pieces.len());
    let list = |m: usize| pieces.iter().skip(m).step_by(machines).map(|p| format!("{}-{}", p.0, p.1)).collect::<Vec<_>>().join(" ");
    let jobs: Vec<String> = (0..machines).map(|m| format!("{{\"id\":{m},\"pieces\":\"{}\"}}", list(m))).collect();
    format!("[{}]", jobs.join(","))
}

/// Runs a film: `film::run!(kit, &SHOTS)` in its `main` calls this with the film's folder.
pub fn run(folder: &str, kit: fn(&mut Kit), shots: &[Shot]) {
    let folder = Path::new(folder);
    let o = options(std::env::args().skip(1)).unwrap_or_else(|e| fail(&e));
    let Some(what) = o.words.first().cloned() else { return println!("{HELP}") };
    if what == "beats" {
        let Some(song) = o.words.get(1) else { fail("beats: of which song?") };
        let found = beats::listen(song).and_then(|x| beats::analyse(&x, o.bpm, o.first, o.count).map_err(|e| format!("{song}: {e}")));
        return print!("{}", beats::tell(&found.unwrap_or_else(|e| fail(&e)), o.count));
    }
    let assets = std::env::var("FILM_ASSETS").map_or_else(|_| Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets"), PathBuf::from);
    let mut k = Kit::new(&assets, folder, 1080. * o.size.0 as f32 / o.size.1 as f32);
    kit(&mut k);
    let draws = matches!(what.as_str(), "still" | "sheet" | "render" | "pieces");
    let mut f = Film { kit: k, maps: None, clean: None, shots, o };
    if draws {
        f.maps = Some(Maps::load(&assets.to_string_lossy()));
        f.clean = Oidn::find(&assets.to_string_lossy(), f.o.threads as i32);
        if f.clean.is_none() {
            eprintln!("no denoiser was found: the picture will be grainy. Run ./setup.sh once");
        }
    }
    let to = |name: &str| f.o.out.clone().unwrap_or_else(|| folder.join("out").join(name));
    let last = f.frames() - 1;
    match what.as_str() {
        "still" => {
            let Some(list) = f.o.words.get(1) else { fail("still: at which seconds? For example: still 0.5,3.2") };
            for x in list.split(',') {
                let t: f32 = x.trim().parse().unwrap_or_else(|_| fail(&format!("still {x}: seconds were expected")));
                let frame = ((t * f.o.fps).round() as i32).clamp(0, last);
                let folder = f.o.out.clone().unwrap_or_else(|| folder.join("out"));
                save(&f.picture(frame), f.o.size, &folder.join(format!("still-{t:06.2}.png")));
            }
        }
        "sheet" => {
            let each: usize = f.o.words.get(1).map_or(3, |x| x.parse().unwrap_or_else(|_| fail("sheet: how many moments of each shot?"))).max(1);
            let ((w, h), gap) = (f.o.size, 6);
            let size = (each * (w + gap) - gap, shots.len() * (h + gap) - gap);
            let mut all = vec![64u8; size.0 * size.1 * 3];
            let mut begins = 0.;
            for (row, s) in shots.iter().enumerate() {
                eprintln!("row {}: {} ({begins:.2} to {:.2} s)", row + 1, s.0, begins + s.1);
                for column in 0..each {
                    let t = begins + s.1 * (column as f32 + 0.5) / each as f32;
                    let p = f.picture(((t * f.o.fps).round() as i32).min(last));
                    for y in 0..h {
                        let i = ((row * (h + gap) + y) * size.0 + column * (w + gap)) * 3;
                        all[i..i + w * 3].copy_from_slice(&p[y * w * 3..(y + 1) * w * 3]);
                    }
                }
                begins += s.1;
            }
            // (an odd side is fine for a picture)
            save(&all, size, &to("sheet.png"));
        }
        "check" => {
            let wrong = check(&f);
            for w in &wrong {
                println!("{w}");
            }
            println!(
                "{} shots, {} frames, {:.1} s: {}",
                shots.len(),
                last + 1,
                (last + 1) as f32 / f.o.fps,
                if wrong.is_empty() { "nothing wrong".into() } else { format!("{} to repair", wrong.len()) }
            );
            exit(!wrong.is_empty() as i32)
        }
        "render" => {
            let frame = |t: f32| ((t * f.o.fps).round() as i32).clamp(0, last + 1);
            let (a, b) = (frame(f.o.from.unwrap_or(0.)), f.o.to.map_or(last + 1, frame));
            if a >= b {
                fail("--from must lie before --to");
            }
            let to = to("film.mp4");
            let how = [f.song(a, b - a), strings(&MP4)].concat();
            let (mut c, begun) = (ffmpeg(f.o.size, f.o.fps, &how, &to), Instant::now());
            let mut told = Instant::now();
            f.range(a, b, |i, p| {
                c.stdin.as_mut().unwrap().write_all(&p).unwrap_or_else(|e| fail(&format!("ffmpeg stopped: {e}")));
                let done = i + 1 - a;
                if told.elapsed().as_secs() >= 10 || done == b - a {
                    let each = begun.elapsed().as_secs_f32() / done as f32;
                    eprintln!("{done} of {} frames, {each:.2} s each, {:.0} min left", b - a, each * (b - a - done) as f32 / 60.);
                    told = Instant::now();
                }
            });
            end(c, &to);
            println!("{}", to.display());
        }
        "plan" => println!("{}", plan(&f, f.o.words.get(1).and_then(|x| x.parse().ok()).unwrap_or_else(|| fail("plan: for how many machines?")))),
        "pieces" => {
            for p in &f.o.words[1..] {
                let Some((a, b)) = p.split_once('-').and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?))).filter(|(a, b)| 0 <= *a && a < b && *b <= last + 1) else {
                    fail(&format!("pieces {p}: frames like 0-40 were expected, up to {}", last + 1))
                };
                let file = to("pieces").join(format!("{a:05}.mkv"));
                let (mut c, begun) = (ffmpeg(f.o.size, f.o.fps, &strings(&PIECES), &file), Instant::now());
                f.range(a, b, |_, p| c.stdin.as_mut().unwrap().write_all(&p).unwrap_or_else(|e| fail(&format!("ffmpeg stopped: {e}"))));
                end(c, &file);
                println!("{} ({:.2} s a frame)", file.display(), begun.elapsed().as_secs_f32() / (b - a) as f32);
            }
        }
        "join" => {
            let Some(from) = f.o.words.get(1) else { fail("join: which folder are the pieces in?") };
            let mut files: Vec<PathBuf> = std::fs::read_dir(from)
                .unwrap_or_else(|e| fail(&format!("{from}: {e}")))
                .filter_map(|x| Some(x.ok()?.path()))
                .filter(|p| p.extension().is_some_and(|e| e == "mkv"))
                .collect();
            files.sort();
            if files.is_empty() {
                fail(&format!("{from}: no pieces (.mkv) are there"));
            }
            let (list, to) = (Path::new(from).join("list.txt"), to("film.mp4"));
            let lines: String = files.iter().map(|p| format!("file '{}'\n", p.file_name().unwrap().to_string_lossy())).collect();
            std::fs::write(&list, lines).unwrap_or_else(|e| fail(&format!("{}: {e}", list.display())));
            if let Some(d) = to.parent() {
                std::fs::create_dir_all(d).unwrap_or_else(|e| fail(&format!("{}: {e}", d.display())));
            }
            let ok = Command::new("ffmpeg")
                .args(["-v", "error", "-y", "-f", "concat", "-i"])
                .arg(&list)
                .args(f.song(0, last + 1))
                .args(MP4)
                .arg(&to)
                .status()
                .is_ok_and(|s| s.success());
            if !ok {
                fail("ffmpeg could not join the pieces");
            }
            println!("{}", to.display());
        }
        _ => fail(&format!("{what}: no such command\n\n{HELP}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{math::*, motion::*};
    fn shapes(k: &mut Kit) {
        k.words("A", BOLD, "A", 1., 0.3)
    }
    fn good(k: &Kit, t: f32) -> Scene {
        let mut s = Scene::new(camera(v(0.4 * t, 0.8, 3.), v(0., 0.5, 0.), 40.));
        s.lamps();
        k.put(&mut s, "A", v(0., fall(t, 0.1, 0.5), 0.), M3::ry(t), 1., enamel(colour(0xFF4A1A)));
        k.say(&mut s, t, Say { text: "Read me.", y: 900., ..SAY });
        s
    }
    fn bad(k: &Kit, t: f32) -> Scene {
        let mut s = good(k, t);
        if t > 0.5 {
            s.cube(V3::O, M3::I, V3::ONE, stone(0.2));
        }
        k.say(&mut s, t, Say { text: "Too many words to be read in so short a time.", y: 1070., size: 20., ..SAY });
        s
    }
    fn film<'a>(shots: &'a [Shot], args: &str) -> Film<'a> {
        let o = options(args.split_whitespace().map(String::from)).unwrap();
        let mut kit = Kit::new(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets"), Path::new("."), 1080. * o.size.0 as f32 / o.size.1 as f32);
        shapes(&mut kit);
        Film { kit, maps: Some(Maps::plain()), clean: None, shots, o }
    }
    #[test]
    fn a_film_without_faults_passes_the_check() {
        assert_eq!(check(&film(&[("good", 2., good)], "")), Vec::<String>::new());
    }
    #[test]
    fn the_check_finds_every_fault() {
        let wrong = check(&film(&[("good", 2., good), ("bad", 1.5, bad)], ""));
        for part in ["comes or goes inside a frame at 0.50 s", "reading it takes 4.2 s", "20 high; on a phone it needs 25", "outside it"] {
            assert_eq!(wrong.iter().filter(|w| w.starts_with("bad: ") && w.contains(part)).count(), 1, "{part}: {wrong:#?}");
        }
        assert_eq!(wrong.len(), 4, "{wrong:#?}");
    }
    #[test]
    fn reading_takes_as_long_in_japanese_as_it_does() {
        assert_eq!(reading("Read me."), 2. / 3.);
        assert_eq!(reading("Copy it - now."), 1.);
        assert_eq!(reading("光を一本ずつ追いかける。"), 11. / 4.);
        assert_eq!(reading("GPUなし、3D動画。"), 2. / 3. + 4. / 4.);
    }
    #[test]
    fn a_piece_has_the_same_frames_as_the_whole() {
        let shots: [Shot; 2] = [("one", 0.2, good), ("two", 0.2, good)];
        let f = film(&shots, "--size 48x32 --rays 2 --threads 3");
        let draw = |a, b| {
            let mut all = vec![];
            f.range(a, b, |i, p| all.push((i, p)));
            all
        };
        let whole = draw(0, f.frames());
        assert_eq!(whole.len(), 12);
        assert!(whole.iter().all(|(_, p)| p.len() == 48 * 32 * 3 && p.iter().any(|x| *x > 60)), "a frame is dark");
        assert!(draw(4, 9) == whole[4..9], "frames 4 to 8 look different");
    }
    #[test]
    fn a_single_ray_is_enough_to_draw() {
        let shots: [Shot; 1] = [("one", 0.1, good)];
        let mut seen = 0;
        film(&shots, "--size 32x32 --rays 1").range(0, 2, |_, p| seen += (p.len() == 32 * 32 * 3) as usize);
        assert_eq!(seen, 2);
    }
    #[test]
    fn the_plan_gives_every_frame_once() {
        let f = film(&[("one", 3.2, good), ("two", 0.5, good), ("three", 8., good)], "");
        let json = plan(&f, 4);
        let mut frames: Vec<i32> = vec![];
        for p in json.split(['"', ' ']).filter(|p| p.starts_with(|c: char| c.is_ascii_digit())) {
            let (a, b) = p.split_once('-').unwrap();
            let (a, b): (i32, i32) = (a.parse().unwrap(), b.parse().unwrap());
            assert!(b - a <= PIECE && f.shot(a).0 == f.shot(b - 1).0, "{p}");
            frames.extend(a..b);
        }
        frames.sort();
        assert_eq!(frames, (0..f.frames()).collect::<Vec<_>>());
        assert_eq!(json.matches("\"id\"").count(), 4);
    }
    #[test]
    fn options_are_read_and_wrong_ones_refused() {
        let read = |s: &str| options(s.split_whitespace().map(String::from));
        let o = read("render --size 1920x1080 --rays 9 --song a.wav --from 1.5").unwrap();
        assert_eq!((o.size, o.rays, o.song.as_deref(), o.from, o.words[0].as_str()), ((1920, 1080), 9, Some("a.wav"), Some(1.5), "render"));
        for s in ["--size 1080", "--size 1081x1080", "--size 8x8", "--rays many", "--colour red", "render --fps"] {
            assert!(read(s).is_err(), "{s}");
        }
    }
}
