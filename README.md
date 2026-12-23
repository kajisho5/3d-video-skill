<p align="center"><img src="brand/icon.png" width="128" alt="3d-video-skill icon"></p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="brand/wordmark-white.svg">
    <img src="brand/wordmark-black.svg" height="48" alt="3d-video-skill">
  </picture>
</p>

<p align="center"><b>Claude makes 3D films. No GPU, no cost.</b><br>
Claude writes the film as code; this program follows the light through it, ray by ray, on an ordinary processor.<br>
No Blender, no account, no API key.</p>

<p align="center">
  <a href="#getting-started"><b>Getting started</b></a> ·
  <a href="#how-to-ask">How to ask</a> ·
  <a href="#how-long-it-takes">How long it takes</a> ·
  <a href="#what-it-saves">What it saves</a> ·
  <a href="#what-it-cannot-do">What it cannot do</a> ·
  <a href="#what-has-been-tried">What has been tried</a> ·
  <a href="references/scenes.md">Scenes</a> ·
  <a href="README.ja.md">日本語</a>
</p>

<p align="center">
  <a href="https://github.com/kajisho5/3d-video-skill/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/kajisho5/3d-video-skill/actions/workflows/ci.yml/badge.svg"></a>
  <a href="LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-blue.svg"></a>
</p>

![A frame of the example film, drawn by this program](docs/images/hello.jpg)

<p align="center"><sub>One frame of the example, <a href="films/hello/src/main.rs">films/hello</a>, as the program drew it.</sub></p>

https://github.com/user-attachments/assets/8a1a1836-d524-4bbd-9de4-cb3c6d42224d

<p align="center"><sub>The whole example: 14 seconds, without sound.</sub></p>

## Getting started

You need [Claude Code](https://code.claude.com/docs), [Rust](https://rustup.rs) 1.88 or newer, ffmpeg, curl and unzip, on Linux (x86-64) or a Mac with
Apple silicon. On a Mac: `brew install ffmpeg tbb`.

```bash
git clone https://github.com/kajisho5/3d-video-skill ~/.claude/skills/3d-video-skill
cd ~/.claude/skills/3d-video-skill
./setup.sh
```

`setup.sh` fetches, once, 112 MB of photographed light, scanned surfaces and a denoiser. Then see whether it draws:

```bash
cargo run --release -p hello -- still 2.6
```

The picture is in `films/hello/out/`.

## How to ask

In Claude Code, say what the film is for, what must be in it, and which song it may use:

> Make a 15 second teaser for our open day on 12 May. The date falls in as heavy red letters, on the beat of `song.mp3`. Square, for X.

> A 3D opening for a talk, 16:9, 8 seconds, no sound. The title is "Light, slowly". Calm, steel and stone.

> Make a film of these three measured results. Take the numbers from `results.csv` and do not round them.

Claude finds the beat, writes a table of shots, writes them one by one and looks at its own pictures, shows you a coarse draft, and then draws the film.

## Commands

Every film is a small program; `hello` is the example. `cargo run --release -p hello -- <command>`:

| | |
|---|---|
| `still 2.6,6.05` | pictures at these seconds |
| `sheet` | some moments of every shot on one picture |
| `check` | are the words large enough, long enough and inside the frame? |
| `render --song song.mp3` | the film |
| `beats song.mp3` | how fast a song is, where its bars begin and how strong each is |
| `plan`, `pieces`, `join` | the film in parts, for many machines |

`--size 1920x1080 --fps 30 --rays 6` change the picture. Without a command the program prints all it can do.

Japanese and other typefaces: `tools/fonts.py` takes any font file and the characters you need ([how](references/scenes.md#typefaces)). Only this tool needs
Python.

## How long it takes

It is slow. Measured with the first shot of the example on one computer with 4 cores (Intel Xeon, 2.3 GHz):

| | one frame | a minute of film, 30 frames a second |
|---|---|---|
| 1080x1080, 6 rays (the film) | 4.9 s | about 2 h 30 min |
| 540x540, 3 rays (a draft) | 1.1 s | about 30 min |

Other shots take more or less, and the first frames of a run take longer. More cores help. So do [GitHub's machines](#drawing-on-githubs-machines): ten of them drew the
whole example (14.4 seconds, 1080x1080) in 12 minutes.

## What it saves

Drawing uses no tokens, however long the film is. Writing it does. The same request, a six second teaser in which a date falls in, went once to a Claude
with this skill and once to one without it. Both were the same model, new to the task, and stopped at a coarse draft of 540x540:

![The two drafts side by side: with the skill on the left, without it on the right](docs/images/compare.webp)

| | With the skill | Without it |
|---|---|---|
| Tokens written | 31,000 | 77,000 |
| Tokens read for the first time | 162,000 | 492,000 |
| Tokens read again, from the cache | 2.8 million | 3.2 million |
| Time | 12 min | 41 min |
| Code written | 123 lines | 403 lines, a renderer of its own among them |

It was one try each, so take this as a hint. While the second one worked, the computer was drawing another film too, which cost it time. Both films were good:
Claude can write a renderer by itself. The skill saves writing it again for each film.

## How it works

- Rays go from the camera into the scene and on from surface to surface until they find light. That gives the soft shadows, the reflections and the
  glow, without tricks.
- Neighbouring frames help one another: what a frame saw of a point is used again in the next. A few rays for each pixel are enough, and
  [Open Image Denoise](https://www.openimagedenoise.org) takes away what grain is left.
- The light is that of photographed studios, and scratches, fingerprints, rust and concrete are scanned from real ones.
- What moves is blurred as in a real camera, by drawing the shutter open.
- The same film gives the same picture, bit for bit, however many threads draw it.

None of these ideas is new. What is here is a small engine (Rust, no libraries but Rust's own) made so that Claude can write for it and check its own work.

## What it cannot do

- It is slow, as shown above.
- No people, animals or 3D models from elsewhere. Shapes are boxes, balls, discs, words, extruded outlines and things turned on a lathe.
- It makes no music itself. Bring a song you may use, or let Claude make one: see [Music](#music).
- The typefaces that come with it have Latin letters only.

## Music

A film is cut to a song, and there are two ways to get one:

- **A file you have.** Give it to Claude: WAV, MP3, M4A, FLAC and OGG have been tried.
- **Made in the same conversation.** Connect [Suno](https://suno.com) to Claude and ask for the song and the film together. Claude has the song made,
  measures where its bars and blows fall, and cuts the film to them. [films/no-gpu](films/no-gpu/src/main.rs) was made so. It uses credits of your
  Suno account, and whether you may publish the song is a matter of your plan there.

## What has been tried

Not tried does not mean that it fails: nobody has looked yet. If you do, [tell us](https://github.com/kajisho5/3d-video-skill/issues).

| | Tried | Not tried |
|---|---|---|
| Where you ask | Claude Code in the cloud, from the Claude app on a phone | The ordinary chat of the Claude app, and other agents that read a `SKILL.md`, such as Codex or Gemini CLI |
| Music | Suno, connected to Claude; song files | Other music services and music software, connected to Claude. A song exported from them comes in as a file |
| Computers | Linux on x86-64; Macs with Apple silicon (tests on GitHub's machines) | Windows, Macs with Intel processors, Linux on ARM |

## Drawing on GitHub's machines

Twenty machines drew 22 seconds of `films/no-gpu` (1080x1080) in 9 minutes. It works from a phone too, and is free in a public repository.

**Only for films about the project of the repository**, such as its introduction: GitHub's [terms](https://docs.github.com/en/site-policy/github-terms/github-terms-for-additional-products-and-features#actions)
do not allow its machines for anything else. Draw films for clients or events on your own computer.

1. Fork this repository, and switch Actions on in your fork (the **Actions** tab asks once).
2. Put your film into `films/`, or let Claude do it.
3. **Actions** → **film** → **Run workflow**: the film's name, how many machines, the size.
4. The film is at the end of that run's page, under **Artifacts**. With **draft** switched on it is also left in a draft release, which only
   you see: a Claude in the cloud fetches it from there, adds the sound and hands it to you.

Everything in a public repository can be seen by anyone, a song too. How to add the sound at home: [references/github.md](references/github.md).

## Licence

[MIT](LICENSE). What comes from others is listed in [THIRD_PARTY.md](THIRD_PARTY.md). The films you make are yours.
