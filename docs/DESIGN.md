# Design

What this project is, what was decided and why, and what may come next. Rules for daily work are in [AGENTS.md](../AGENTS.md), how to make
a film in [SKILL.md](../SKILL.md).

## What it is for

Claude makes 3D films without a GPU and without cost. Claude writes the film as code; the engine follows light through it and draws every
frame on an ordinary processor.

What it saves is not something Claude could not do at all: a Claude without the skill wrote a renderer of its own and made a good film with
it. It took 2.5 times the written tokens and 3 times as long ([measured once each](../README.md#what-it-saves)). The skill saves doing that
again for each film.

## What was decided

| Decision | Why |
|---|---|
| The engine is Rust with its standard library only | Nothing to install or to break. It builds in one step wherever Rust runs |
| ffmpeg reads and writes all media, as a program of its own | No codec in the engine, and none of ffmpeg's licence in the code |
| The same film gives the same picture, bit for bit | A film can be dealt out to many machines, and one shot can be drawn again without a seam |
| A film is a small program, not a file of settings | Claude writes code well, and a shot can do anything code can |
| Light, surfaces and denoiser are fetched by `setup.sh`, not kept in git | 112 MB. Without them the pictures are plainer, and everything still runs |
| Rust for `beats` too, Python only for `tools/fonts.py` | Fewer things to install |
| English in the repository, Japanese in `README.ja.md` | |
| A song never goes into this repository | It is public, and a song has an owner. `films/no-gpu` keeps only how strong its bands are |
| MIT licence | |

## What may come next

Ideas of 23 December 2026, drawn from two films and the comparison above. **None of them is approved or begun.** Before one is built it gets
its own part of this document, with pictures of how it is to look, and waits for a yes. The numbers stay as they are, so that they can be
referred to. Effort (small, medium, large) is a guess.

### First choice

| | Idea | Why | How, and what to watch | Effort |
|---|---|---|---|---|
| 1 | **Places:** a room, a desk, a shelf, a window with sun | All light is that of dark studios. In the comparison the film without the skill had the better place | Surfaces of wood, cloth and wall (CC0, as those there are); a light as large as a window; a few ready rooms in `kit` | medium |
| 2 | **Sounds for blows:** thud, crash, whoosh | The example is silent. A scene knows when something lands, so the sound can be exact | Made by calculation, so no recordings and no licences. A shot must name its blows once, for picture and sound | medium |
| 3 | **A logo (SVG) as a solid thing** | Only words are easy to make solid, and most films are about a mark | Read paths, turn curves into outlines, then `font`'s way to solids. Holes and overlaps need care. Examples use made-up marks only | small |
| 4 | **A transparent background** | A 3D title over a camera in OBS or a switcher | Coverage beside colour, out as ProRes 4444 or PNG. Glow, blur and shadows on what is not there are the hard part | medium |
| 5 | **Faster drawing** | A film of 46 s takes about two hours and more on 4 cores | Rays only where grain is left; hold what stands still. It must stay the same bit for bit | large |

### Pictures

| | Idea | Why, and what to watch | Effort |
|---|---|---|---|
| 6 | Load 3D models (glTF, OBJ) | The greatest thing it cannot do. Reading them without libraries, their textures too, is much work | large |
| 7 | Falling, piling up and rolling by calculation | Each movement is worked out by hand now, as the dominoes of `no-gpu` were. Must give the same result on every machine | medium |
| 8 | A film that plays on a screen in the scene | `picture` takes the first frame only | small |
| 9 | Smoke, water, cloth | Each is a field of its own | large |
| 10 | Numbers and charts as solid things | Measured values only, never improved | small |

### Making films

| | Idea | Why, and what to watch | Effort |
|---|---|---|---|
| 11 | A box of parts: drill, gears, dominoes, knot, loudspeaker, cubes | They exist in `films/no-gpu` and would be written again | small |
| 12 | What moves with the bass, as a standard part | `song.bands` was made by a script that is not in the repository. Belongs into `beats` | small |
| 13 | `check` finds letters cut off, white that is burnt out, pictures that hardly move | All three were found by eye. Fewer pictures to look at means fewer tokens | medium |
| 14 | Patterns to begin from: logo, notice, countdown, before the doors open | | small |
| 15 | Square, upright and wide from one film | The camera must know what has to stay in the picture | medium |
| 16 | Show how far a film is: finished shots as one picture, time left | Two hours without a sign of life is too long | small |

### On site

| | Idea | Why, and what to watch | Effort |
|---|---|---|---|
| 17 | A background that loops without a seam | The first and last frames help their neighbours: that has to go round too | small |
| 18 | Unusual sizes such as wide LED walls, and 59.94 frames a second | `--fps 59.94` is passed on as that number, not as 60000/1001. No such size has been tried | small |
| 19 | A bold Japanese typeface that is there from the start | One command each time now. The licence (OFL) allows it; the size of the file has to be looked at | small |

### Spreading it

| | Idea | Why, and what to watch | Effort |
|---|---|---|---|
| 20 | From a phone: ask, 20 of GitHub's machines draw, the film comes back | Fetching works since `film.yml` can leave the film in a draft release; what is missing is one step from request to film. GitHub's terms allow this only for films about the repository's own project. A song must stay private | medium |
| 21 | A page to try it in the browser | The engine has no libraries, so WebAssembly is thinkable. Not tried; slow | large |
| 22 | A page of examples: this request gave this film | | small |
| 23 | Codex, Gemini CLI and others | They read `SKILL.md` by their documents. Not tried | medium |
| 24 | Windows; and the fetched files in a release of our own | Once ambientCG could not be reached from GitHub's machines. The surfaces are CC0 | medium |

### What to do first

- **For the look, `v0.2.0`:** 1, 2, 3, 11 and 12 together. They change most of what one sees and hears.
- **For work on site:** 4 and 17 first.
