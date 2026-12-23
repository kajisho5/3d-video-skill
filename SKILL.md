---
name: 3d-video-skill
description: 'Makes 3D films from code with ray-traced light, on an ordinary computer: no GPU, no Blender, no account, no cost. Heavy letters, numbers and objects of enamel, steel, gold, glass, rust and stone that fall, land and roll, cut to the beat of a song and written to an MP4. Use whenever the user wants a 3D video, a teaser, trailer, launch or promo film, an opening title, a logo or number animation in 3D, or a product film for X, YouTube or a screen on stage, and also when they ask for a "cinematic" or "photorealistic" video made from code, or for a frame of one as a picture. Not for editing footage, for people or characters, or for showing existing 3D models.'
license: MIT
compatibility: Linux on x86-64, or a Mac with Apple silicon. Needs Rust, ffmpeg, curl and unzip; 120 MB are fetched once.
---

# 3d-video-skill

A film is a small Rust program: it makes its shapes once and gives, for any moment, the scene to be drawn. The engine follows
light through that scene, frame by frame, on the processor. You write the film; there is nothing to click.

All commands run in this skill's folder, `${CLAUDE_SKILL_DIR}`. If `assets/light/` has no `.hdr` files, run `./setup.sh` first: it
says what is missing. Without its light, surfaces and denoiser everything still runs, but looks plain and grainy.

## Say first what it cannot do

- It is slow: a second of film takes minutes on 4 cores (see [Time](#time)). Say how long the film will take before you draw it.
- Shapes are boxes, balls, discs, words, extruded outlines and things turned on a lathe. No people, no loaded 3D models, no cloth or water.
- It makes no music itself. Ask for a song the user may use, make one with a music service that is connected (Suno was tried, others were
  not), or make the film silent. For such a song ask for a steady tempo and say how many beats a minute, as `beats` needs one; ask the
  user before anything that uses up their credits; and keep the song out of a public repository.
- The typefaces that come with it have Latin letters only. Others, Japanese too, take one command: see "Typefaces" in
  [references/scenes.md](references/scenes.md).

## Steps

1. **Collect the facts.** What is the film for, where will it be shown, which words and numbers must be in it? Numbers are measured
   ones, from the user or their files. Do not invent, round up or decorate them. Ask only for what you cannot find out.
2. **Find the beat.** `cargo run --release -p hello -- beats song.mp3` prints the tempo, where bars begin and how strong each is.
   A shot belongs where the strength changes. Which beat begins a bar is a guess: if the numbers look a beat off, say so and let the
   user listen. Without a song choose a tempo all the same and cut to that: 150 beats a minute makes bars of 1.6 s. If the length is fixed, choose one whose
   bars fill it: 6 s are 3 bars at 120.
3. **Write a table of shots** before any code: bars and seconds, what is seen, the one surprise, the beat it falls on, the words. Every
   shot lasts whole bars. A thing of one shot should lead into the next: it rolls on, falls through, becomes something else.
4. **Copy the example:** `cp -r films/hello films/my-film && rm -rf films/my-film/out`, then set `name = "my-film"` in its `Cargo.toml`. From here on the film is
   `cargo run --release -p my-film -- <command>`. Read `films/hello/src/main.rs` (short, all you need to begin) and
   [references/scenes.md](references/scenes.md) (every shape, material, light, movement and setting).
5. **Write a shot, then look at it.** `still 2.6,3.1 --size 540x540 --rays 3` draws those moments of the film to `films/my-film/out/`.
   Open the pictures and look: is the subject large, is anything cut off or hidden, do dark things stand out from the floor, are the
   words clear of the subject? Repair, look again, go on to the next shot. `sheet --size 360x360 --rays 4` shows all shots on one picture.
6. **Run `check`** until it says "nothing wrong". It finds words that are too small for a phone, gone too soon or at the edge, and things
   that appear inside a frame. It cannot see whether a picture is good.
7. **Draw a draft:** `render --size 540x540 --rays 3 --song song.mp3` (without `--song` it is silent), in the background: 6 s take about 3 minutes. Look at several frames in a row round every blow
   (`still` with moments 0.03 s apart), as stills hide bad movement. Show the user the draft and say that it is coarse on purpose.
8. **Draw the film, and choose where before you begin.**
   - **A film about the project of its own repository** (its introduction, README, release) **and longer than about 10 s: GitHub's machines
     first.** Twenty drew 22 s of film in 9 minutes, free of charge in a public repository. You need a repository of the user's that you may
     push to and start workflows in. The film's code becomes public there, so ask once before the first push, and never push a song: the
     film is drawn silent and you add the sound afterwards. How: [references/github.md](references/github.md).
   - **Every other film** (for a client, an event, a private wish) **and short ones: here.** `render --song song.mp3`, in the background; it
     prints how many minutes are left. GitHub's terms allow its machines only for the software project of the repository
     ([terms](https://docs.github.com/en/site-policy/github-terms/github-terms-for-additional-products-and-features#actions)).
     Several computers of the user's own can share the work with `plan`, `pieces` and `join`.
9. **Check the file, not the plan:** length and size with `ffprobe`, and some frames taken from the MP4 itself, the last one too.

## What makes a film good

1. Things have weight. They fall, bounce, swing back and come to rest. Nothing moves at an even speed.
2. One surprise in a shot. Shots change with a bar, blows fall on a beat.
3. One colour. Everything else is black, white, steel and stone.
4. Only measured numbers, never improved. Give numbers that are compared more time.
5. Surfaces that hold up close to the camera: `enamel`, `stone`, `brushed`, not `plain` boxes.
6. Words a phone can show: few in a line, large ones a word or three.
7. Rest at the end: at least 8 seconds after the last blow, each line there long enough to be read twice, then slowly dark, and about a
   second of silent black. In a film of a few seconds give the rest a third of it and the black a few frames.
8. For X, a square (1080x1080) shows largest on a phone. Keep the bottom edge and the corners free: the player's buttons are there.
9. Look at every picture before you go on. Stopped anywhere, a film should be a poster, and its first frame
   above all: it is what stands there before the film plays. Words that begin at `from: -0.4` are all there in it.
10. No names or logos of others as if they were the user's.

## Commands

| | |
|---|---|
| `still <seconds,...>` | pictures at these moments of the film |
| `sheet [each]` | some moments of every shot on one picture (3 each) |
| `check` | what is wrong with words and movement; ends with 1 if anything is |
| `render` | the film; `--from` and `--to` for a part of it |
| `beats <song>` | tempo, bars and their strength |
| `plan`, `pieces`, `join` | the film in parts, for many machines |

`--size 1920x1080`, `--fps 30`, `--rays 6` (3 for a draft, up to 12 for a film), `--fine 0.5` (light for a quarter of the pixels: four times as
fast, softer), `--song <file>`, `-o <file or folder>`. Without a command the program prints all of this.

## Time

Measured with the first shot of the example on 4 cores of a 2.3 GHz Xeon:

| | one frame | a minute of film at 30 frames a second |
|---|---|---|
| 1080x1080, 6 rays | 4.9 s | about 2 h 30 min |
| 540x540, 3 rays (draft) | 1.1 s | about 30 min |

The first three frames of a run take as long as five or six later ones, and shots differ. Measure the film at hand before you promise a time: how much longer
`render --from 2 --to 2.5` takes than `render --from 2 --to 2.1` is the time of 12 frames.

## What goes wrong

- **A thing appears or vanishes inside a shot.** Both ends of the open shutter must hold the same things in the same order. Keep the thing
  in the scene from the start and move it out of sight (`v(0., -9., 0.)`).
- **A frame differs from one drawing to the next.** Shots are functions of time alone: no counters, no clock, no random numbers but `hf2(i, seed)`.
- **"the typeface has no ..."** The letter is missing. Make a typeface that has it with `tools/fonts.py`.
- **All is dark.** The scene has no `studio` and no `lamps`, or the subject is black on black: turn the room (`studio`'s last number) until an edge shines.
