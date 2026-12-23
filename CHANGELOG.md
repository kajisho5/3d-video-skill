# Changelog

## Unreleased

- The README says how many tokens a film took with the skill and without it, and shows both films side by side.
- `SKILL.md` says where to draw a film: one about the repository's own project on GitHub's machines, every other one on your own computer.
  GitHub's terms allow its machines for nothing else; the README says so too.
- `film.yml` can leave the film in a draft release (`draft`), where a Claude in the cloud can fetch it.

## 0.1.0 - 2026-12-23

The first version.

- The engine: follows light through a scene on the processor, with photographed light, scanned surfaces, blur of what moves and a denoiser.
- `still`, `sheet`, `check`, `render`, and `plan`, `pieces`, `join` for drawing on many machines.
- `beats`: the tempo of a song, where its bars begin and how strong each is.
- `tools/fonts.py`: any typeface for words and solid letters, Japanese too.
- A song made with Suno in the same conversation was tried; what else was tried, and what was not, is in the [README](https://github.com/kajisho5/3d-video-skill#what-has-been-tried).
- The example `films/hello`, and the skill itself: `SKILL.md` with `references/`.
- `films/no-gpu`: a film of 46 seconds with 33 shots, cut to a dubstep song (the song itself is not included).
- Workflows: tests on Linux and on a Mac with Apple silicon; `film` draws a film on many of GitHub's machines; `release` makes a release of each version.
