# What comes from others

The code of this repository is under the [MIT licence](LICENSE). These parts are not ours.

## In this repository

| What | Whose | Licence |
|---|---|---|
| `assets/fonts/narrow.txt`, `heavy.txt`, `wide.txt`: outlines of **Anybody** (weight 900, width 70, 100, 150) | The Anybody Project Authors | [SIL OFL 1.1](assets/fonts/OFL-anybody.txt) |
| `assets/fonts/bold.txt`, `medium.txt`, `tall.txt`: outlines of **Archivo** (weight 900 and 500 at width 125, weight 800 at width 62) | The Archivo Project Authors | [SIL OFL 1.1](assets/fonts/OFL-archivo.txt) |
| `assets/fonts/mono.txt`, `mono-bold.txt`: outlines of **JetBrains Mono** (weight 500 and 800) | The JetBrains Mono Project Authors | [SIL OFL 1.1](assets/fonts/OFL-jetbrains-mono.txt) |

They were made with `tools/fonts.py` from the font files of [Fontsource](https://fontsource.org) 5.3.1. Films made with them carry no obligation; the
outline files themselves stay under the OFL.

## Fetched by `setup.sh`, not in this repository

| What | Whose | Licence |
|---|---|---|
| The light of four studios: wooden_studio_05, wooden_studio_17, wooden_studio_19, ferndale_studio_07 | [Poly Haven](https://polyhaven.com) | [CC0](https://creativecommons.org/publicdomain/zero/1.0/) |
| Seven surfaces: Fingerprints009, Scratches003, Metal009, Concrete030, Rust005, SurfaceImperfections003, SurfaceImperfections013 | [ambientCG](https://ambientcg.com) | [CC0](https://creativecommons.org/publicdomain/zero/1.0/) |
| Open Image Denoise 1.4.3 and, on Linux, TBB beside it | Intel; taken from the package [oidn](https://pypi.org/project/oidn/0.2.1/) 0.2.1 on PyPI, whose SHA-256 is checked | Apache-2.0 |

## Used as a formula

The curve that turns light into the brightness of a screen (`film` in `engine/src/post.rs`) uses the five numbers of the ACES approximation that
Krzysztof Narkowicz published.

## Needed on your computer

ffmpeg is started as a program of its own and is not part of this repository; its licence depends on how yours was built. `tools/fonts.py` uses
fontTools, uharfbuzz, skia-pathops and brotli, which it does not contain.
