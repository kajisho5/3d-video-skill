# 引き継ぎ書（完成したら消す）

`3d-video-skill` を、公開できるリポジトリに仕上げる作業の途中です。描く部分は動いています。残りは文書・スキルの説明・GitHubの自動処理です。

## 目的と、決まっていること

- 役割は **「GPUなし・無料で、Claudeに3D動画を作らせられる」**。Claudeが映像をコードで書き、このプログラムが光を1本ずつたどって全コマを描く。
- 「画期的な技術」とは書かない。光線追跡を動画に使うもの、コードから動画を作るものは、すでにある。
- 名前は `3d-video-skill`（`ffmpeg-skill` と同じ型。npm・crates.io とも空き。2026-12-23に確認）。
- ライセンスはMIT、名義は `kajisho5`（`ffmpeg-skill` と同じ文面。`LICENSE` は置いてある）。
- `README.md`（英語）と `README.ja.md`（日本語）は、いつも同じ内容にする。冒頭は `readme-hero` スキルの型。
- 持ち主への返事は日本語で、結論から短く。頼まれていない見本は送らない。確かめていないことは「できる」と書かない。確認の質問や、許可を求めるボタンはできるだけ出さず、任された範囲は最後まで進める。

## いまあるもの

| 場所 | 中身 |
|---|---|
| `engine/` | 描く部分（crate `film`）。Rustの標準ライブラリだけ。`bvh`・`rt`（光線追跡）、`settle`（前後のコマで助け合う）、`post`（仕上げと文字、ざらつき取りの呼び出し）、`maps`（光と質感の素材）、`font`（文字と形）、`motion`（動き）、`kit`（場面の部品）、`film`（コマンド） |
| `films/hello/` | 見本。3場面、14.4秒。新しい映像は、これをコピーして作る |
| `brand/` | アイコンとロゴ文字。アイコンはこのエンジンで描いた |
| `docs/images/hello.jpg` | READMEに載せる絵。見本の1コマ |
| `assets/fonts/` | 書体を輪郭にしたもの8つと、そのライセンス（OFL） |
| `setup.sh` | 光・質感・ざらつき取りの素材を1度だけ取り寄せる（gitには入れない） |
| `tools/pictures.sh`, `tools/wordmark.py` | READMEの絵とロゴを作り直す |
| `tools/fonts.py` | 書体を輪郭にする道具。**元の映像専用のまま**（下の6） |

```bash
./setup.sh
cargo test
cargo run --release -p hello -- check                              # 文字は読めるか、はみ出ていないか
cargo run --release -p hello -- sheet --size 360x360 --rays 4      # 全場面を1枚で見る
cargo run --release -p hello -- still 2.6,6.05                     # その秒の絵
cargo run --release -p hello -- render --song song.wav             # 全編
cargo run --release -p hello -- plan 10                            # 10台への割り振り（JSON）
```

場面の書き方は `films/hello/src/main.rs` と `engine/src/kit.rs`・`motion.rs` の説明文で分かる。

## 残っていること（この順で）

1. **リポジトリを作る。** `kajisho5/3d-video-skill` がまだなければ、作成の画面を持ち主に出す（押すのは持ち主だけ）。できたら、この中身を履歴ごと `main` に入れる。いまの置き場所は、`kajisho5/oncemore` の枝 `claude/3d-video-skill`。
2. **`README.md` と `README.ja.md`。** アイコン（`brand/icon.png`、幅128）→ ロゴ文字（`brand/wordmark-{black,white}.svg` を `<picture>` で切り替え）→ 一言と補足 → リンク → バッジ（CIとMITだけ）→ `docs/images/hello.jpg` → 使い始め → Claudeへの頼み方 → コマンド → かかる時間 → しくみ → できないこと → GitHubの計算機で描く方法 → ライセンス。
   - 入れ方は `git clone https://github.com/kajisho5/3d-video-skill ~/.claude/skills/3d-video-skill` のあと `./setup.sh`。
   - できないこと: 遅い。人物や外部の3Dモデルは使えない（形は箱・円盤・文字・輪郭の押し出し・ろくろ）。曲は作らない。付属の書体は英数字だけ。
3. **`SKILL.md`。** frontmatterは `name: 3d-video-skill` と `description`。手順は「事実を集める → 曲と拍 → 場面の表 → `still`／`sheet` を自分の目で見る → 粗い下書き → 本番」。下の「良い映像の決まり」を入れる。細かい部品の説明は `references/scenes.md` に分ける。
4. **`THIRD_PARTY.md`。** 下の表。
5. **`tools/beats.py`。** 曲の速さ・最初の拍・小節ごとの強さを出す。ffmpegとPython標準ライブラリだけで書ける（100分の1秒ごとの音の強さから拍を探す）。
6. **`tools/fonts.py` を一般向けに直す。** 好きなTrueTypeの書体と文字を渡せるようにする（日本語の文字はこれで使えるようになる）。`Kit::face("名前.txt")` が読み込む側。
7. **`.github/workflows/ci.yml`。** Linux と Apple シリコンの Mac で、`setup.sh`（`assets/` はキャッシュする）、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test --release`、`check`、小さい `sheet`。**Macではまだ1度も動かしていない。** 通るまで「Mac対応」と書かない。
8. **`.github/workflows/film.yml`。** 手動で始める。`plan <台数>` で割り振り、各台で `pieces`、最後に `join`。
9. **`CLAUDE.md`（短く）、`CHANGELOG.md`、GitHubの説明文とトピック。**
10. 新しくcloneした場所で、READMEのとおりに最初から動くか確かめる。この引き継ぎ書を消す。非公開で作ってあれば、公開への切り替えは持ち主に頼む。

手本になるもの：`kajisho5/oncemore` の枝 `claude/film-2` に、元の映像のファイルがある。5は `src/beats.py` と `src/onset.py`、6は `src/fonts.py`、8は `.github/workflows/film.yml`、場面づくりの考え方は `BRIEF.md`。

## 確かめたこと（2026-12-23、Linux x86_64）

- 新しくcloneした場所で `setup.sh`、組み立て、`check`、`still` が最初から通る。取り寄せる素材は全部で112MB。
- テスト11件と `cargo clippy --all-targets -- -D warnings`、`cargo fmt --check` が通る。
- 同じ絵は、何度描いても、何スレッドで描いても、1ビットも違わない。
- `plan`、`pieces`、`join`、曲を付けた `render` が動く。分担して描いてつないだ動画と、1台で描いた動画は同じになる（圧縮による差だけ）。
- 速い命令（AVX2）がない計算機では、同じ計算を普通の命令でする。`RUSTFLAGS="-C target-cpu=x86-64"` で組み立てて試したところ、テストは全部通り、絵の差は平均で255分の0.001未満だった。Appleシリコンではこの道を通る。

**まだ確かめていないこと：** Mac、Windows、Linuxのほかの機種。見本の全編を本番の大きさで描き切ること。

### かかる時間

Intel Xeon 2.10GHz、4コアの計算機1台で、`hello` の15コマを描いた実測。

| 大きさと光の本数 | 15コマ | 1コマあたり |
|---|---|---|
| 1080×1080、6本（既定。本番） | 1分56秒 | 7.6秒 |
| 540×540、3本（下書き） | 22秒 | 1.5秒 |

- 初めの1コマは、前後のコマも描くので遅い（本番で27秒）。そのあとは1コマ約6.3秒なので、見本の全編432コマは本番で45分ほどの見込み。
- GitHubの計算機に分ければ短くなる。元の映像（94.4秒、720×720、30コマ毎秒、5本）は、10台で29分だった。いちばん遅い台が21分。

## 直した不具合

- 文字や輪の正面に、穴をふさぐ三角形が張られることがあった。角を丸めた後の輪郭で面を分けるようにし、細い所では丸みを自動で細くした（`font.rs` の `room` と `folded`）。元の映像のプログラムには、まだこの直しが入っていない。
- `--rays 1` にすると落ちた。直して、テストを足した。

## 良い映像の決まり（SKILL.mdに入れる）

1. 物には重さがある。落ちる、跳ねる、揺れ戻す。等速で動くものを置かない。
2. 1場面に驚きは1つ。場面は小節の頭で変わり、衝撃は拍に置く。
3. 色は1色だけ決める。ほかは黒・白・鉄・石。
4. 数字は測った値だけを使う。盛らない。丸めて増やさない。比べる数字は長めに見せる。
5. 近くで見ても耐える質感にする。単色の箱を置かない。
6. 文字はスマホで読める大きさと長さにする（`check` が調べる）。大きな文字は1行に数語まで。
7. 最後の一撃のあと、8秒以上の余韻を残す。最後の画面の文は、どれも2回読める長さで出す。ゆっくり暗くし、無音の黒を1秒ほど置く。
8. Xへ出すなら正方形（1080×1080）が見やすい。下の端と角には、大事なものを置かない。
9. 必ず自分の目で絵を見てから次へ進む。どのコマで止めてもポスターになるか。
10. 粗い下書きを人に見せるときは「わざと粗くしてある」と言う。

## 使わせてもらっているもの（THIRD_PARTY.mdに入れる）

| もの | 出どころ | ライセンス | 配り方 |
|---|---|---|---|
| Anybody、Archivo、JetBrains Mono | fontsource 5.3.1 | SIL OFL 1.1 | 輪郭にして `assets/fonts/` に入れてある |
| 部屋の光4つ（wooden_studio_05・17・19、ferndale_studio_07） | [Poly Haven](https://polyhaven.com) | CC0 | `setup.sh` が取り寄せる |
| 質感7つ（Fingerprints009、Scratches003、Metal009、Concrete030、Rust005、SurfaceImperfections003・013） | [ambientCG](https://ambientcg.com) | CC0 | `setup.sh` が取り寄せる |
| Open Image Denoise 1.4.3（ざらつき取り） | Intel。PyPIの `oidn` 0.2.1 の中のもの | Apache-2.0 | `setup.sh` が取り寄せる。ファイルの指紋（SHA-256）を確かめる |
| 明るさの曲線の5つの数 | Krzysztof Narkowicz が公開した ACES の近似 | 数式だけ | `post.rs` の `film` |

商標（GitHub、Apple、X、Claudeなど）は、名前に使わない。
