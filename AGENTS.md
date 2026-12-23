# Rules for working on this repository

To make a film, read [SKILL.md](SKILL.md). This file is for changing the engine, the tools and the documents.

## Where things are

| | |
|---|---|
| `engine/` | the renderer, crate `film`: `bvh`, `rt` (light), `settle` (frames help one another), `post` (finish, words, denoiser), `maps` (light and surfaces), `font` (outlines and shapes), `motion`, `kit` (what a scene is made of), `beats`, `film` (commands) |
| `films/hello/` | the example every film is copied from |
| `brand/`, `docs/images/` | icon, wordmark, picture of the README: made by `tools/pictures.sh` and `tools/wordmark.py`. `compare.webp` is the record of one measurement and is not made again |
| `assets/fonts/` | outlines of typefaces, made by `tools/fonts.py`. The rest of `assets/` comes from `setup.sh` and stays out of git |
| `references/` | what SKILL.md points to |
| `docs/DESIGN.md` | what was decided and why, and ideas for what comes next. Read it before a new feature; nothing listed there is approved |

## Before a push

```bash
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test --release
cargo run --release -p hello -- check
```

After a change to what is drawn, look at `sheet` before and after. After a change to `tools/fonts.py`: `python3 -m unittest discover tools`.

## What stays as it is

- The engine uses Rust's standard library only. ffmpeg does all reading and writing of media, as a program of its own.
- The same film gives the same picture, bit for bit, with any number of threads. No clock and no chance but `hf2`.
- What is missing in `assets/` makes pictures plainer; it does not stop the program.
- An error says what to do about it, in one line.
- `README.md` and `README.ja.md` say the same. Change both.
- Write that something works only where it was tried. Times and sizes are measured, and say on what.
- Do not call the technique new: ray tracing and films from code are not.
- Comments, commit messages and documents are in English; only `README.ja.md` is in Japanese.
- Actions in workflows are pinned to a commit, with the version beside it.
- What comes from others goes into `THIRD_PARTY.md` with its licence. No names or logos of others in examples.
- A change that a user notices gets a line in `CHANGELOG.md`, under `## Unreleased`. To release, raise `version` in `Cargo.toml` and turn that heading into `## 1.2.3 - <date>`: `release.yml` does the rest after the merge.
