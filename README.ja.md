<p align="center"><img src="brand/icon.png" width="128" alt="3d-video-skill のアイコン"></p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="brand/wordmark-white.svg">
    <img src="brand/wordmark-black.svg" height="48" alt="3d-video-skill">
  </picture>
</p>

<p align="center"><b>GPUなし・無料で、Claudeに3D動画を作らせられる。</b><br>
Claudeが映像をコードで書き、このプログラムが光を1本ずつたどって、普通のCPUで全コマを描きます。<br>
Blenderもアカウント登録もAPIキーも要りません。</p>

<p align="center">
  <a href="#使い始め"><b>使い始め</b></a> ·
  <a href="#claudeへの頼み方">Claudeへの頼み方</a> ·
  <a href="#かかる時間">かかる時間</a> ·
  <a href="#どれだけ減るか">どれだけ減るか</a> ·
  <a href="#できないこと">できないこと</a> ·
  <a href="#試したこと試していないこと">試したこと・試していないこと</a> ·
  <a href="references/scenes.md">場面の書き方（英語）</a> ·
  <a href="README.md">English</a>
</p>

<p align="center">
  <a href="https://github.com/kajisho5/3d-video-skill/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/kajisho5/3d-video-skill/actions/workflows/ci.yml/badge.svg"></a>
  <a href="LICENSE"><img alt="ライセンス: MIT" src="https://img.shields.io/badge/license-MIT-blue.svg"></a>
</p>

![見本の動画の1コマ。このプログラムが描いたもの](docs/images/hello.jpg)

<p align="center"><sub>見本（<a href="films/hello/src/main.rs">films/hello</a>）の1コマ。プログラムが描いたままの絵です。</sub></p>

https://github.com/user-attachments/assets/8a1a1836-d524-4bbd-9de4-cb3c6d42224d

<p align="center"><sub>見本の全編。14秒、音はありません。</sub></p>

## 使い始め

必要なものは、[Claude Code](https://code.claude.com/docs)、[Rust](https://rustup.rs) 1.88以降、ffmpeg、curl、unzipです。Linux（x86-64）か、AppleシリコンのMacで動きます。
Macでは先に `brew install ffmpeg tbb` を実行します。

```bash
git clone https://github.com/kajisho5/3d-video-skill ~/.claude/skills/3d-video-skill
cd ~/.claude/skills/3d-video-skill
./setup.sh
```

`setup.sh` は、撮影された光、実物を取り込んだ質感、デノイザー（絵のざらつきを取るライブラリ）を、最初に1度だけダウンロードします（112MB）。次のコマンドで、描けるか確かめられます。

```bash
cargo run --release -p hello -- still 2.6
```

絵は `films/hello/out/` にできます。

## Claudeへの頼み方

Claude Codeで、何のための動画か、何を必ず入れるか、どの曲を使ってよいかを伝えます。

> 5月12日の見学会の予告動画を15秒で作って。日付が重い赤い文字になって、`song.mp3` の拍に合わせて落ちてくる。X用の正方形で。

> 講演のオープニングを3Dで。16:9、8秒、音なし。題名は「Light, slowly」。鉄と石の、静かな感じで。

> この3つの測定結果を動画にして。数字は `results.csv` から取って、丸めないで。

Claudeは、曲の拍を調べ、場面の表を作り、1場面ずつ書いては描いた絵を実際に見て確かめ、粗い下書きを見せてから、本番を描きます。

## コマンド

動画は、1本ごとに小さなプログラムになっています。`hello` は見本です。`cargo run --release -p hello -- <コマンド>` の形で使います。

| | |
|---|---|
| `still 2.6,6.05` | その秒の絵 |
| `sheet` | 全場面のいくつかの瞬間を、1枚に並べた絵 |
| `check` | 文字の大きさと表示時間は足りるか、画面からはみ出ていないか |
| `render --song song.mp3` | 動画 |
| `beats song.mp3` | 曲の速さ、小節の始まり、小節ごとの強さ |
| `plan`、`pieces`、`join` | 動画を分けて、何台ものマシンで描く |

絵の設定は `--size 1920x1080 --fps 30 --rays 6` で変えます。コマンドなしで実行すると、使い方を全部表示します。

日本語などの書体は、`tools/fonts.py` にフォントファイルと必要な文字を渡して作ります（[手順](references/scenes.md#typefaces)、英語）。Pythonが必要なのは、このツールだけです。

## かかる時間

遅いです。見本の動画の最初の場面を、4コアのマシン1台（Intel Xeon、2.3GHz）で測った値です。

| | 1コマ | 動画1分（毎秒30コマ） |
|---|---|---|
| 1080x1080、1画素に光線6本（本番） | 4.9秒 | 約2時間30分 |
| 540x540、1画素に光線3本（下書き） | 1.1秒 | 約30分 |

場面によって前後し、描き始めの数コマは長くかかります。コアが多いほど速くなります。[GitHub Actions](#github-actionsで描く)で何台にも分ける方法もあり、10台で見本の全編（14.4秒、1080x1080）が12分で描けました。

## どれだけ減るか

描画にはトークンを使いません。何分の動画でも同じです。使うのは、映像のコードを書くときです。「日付が落ちてくる6秒の予告動画」という同じ依頼を、このスキルを使うClaudeと、
使わないClaudeに1回ずつ出しました。モデルは同じで、どちらも白紙の状態から始め、540x540の粗い下書きができたところで終わりです。

![2本の下書きを左右に並べたもの。左がスキルあり、右がスキルなし](docs/images/compare.webp)

<p align="center"><sub>左がスキルあり、右がスキルなし。</sub></p>

| | スキルあり | スキルなし |
|---|---|---|
| 書いたトークン | 3.1万 | 7.7万 |
| 新しく読んだトークン | 16.2万 | 49.2万 |
| キャッシュから読み直したトークン | 約280万 | 約320万 |
| 時間 | 12分 | 41分 |
| 書いたコード | 123行 | 403行（描画プログラムも自作） |

1回ずつなので、目安です。スキルなしのときは、同じマシンで別の動画も描いていたため、その分遅くなっています。動画はどちらもよくできていました。
Claudeは描画プログラムを自力で書けます。このスキルで減るのは、それを動画のたびに書き直す手間です。

## しくみ

- カメラから場面へ光線を飛ばし、面から面へ、光に行き着くまでたどります。やわらかい影も、映り込みも、照り返しも、ごまかしなしで出ます。
- 前後のコマの計算結果を使い回します。そのため1画素あたり数本の光線で足り、残ったざらつきは [Open Image Denoise](https://www.openimagedenoise.org) が取ります。
- 光は撮影された本物のスタジオの光、傷・指紋・さび・コンクリートは本物を取り込んだものです。
- 動くものは、シャッターが開いている間を描くので、本物のカメラのようにぶれます。
- 同じ動画は、何スレッドで描いても、1ビットも違わない同じ絵になります。

どれも新しい考えではありません。ここにあるのは、Claudeが書きやすく、自分で確かめられるようにした小さな描画プログラムです（Rust製、標準ライブラリだけ）。

## できないこと

- 遅いです。上の表のとおりです。
- 人物や動物、よそで作った3Dモデルは出せません。形は、箱・球・円盤・文字・輪郭の押し出し・回転体（ろくろで回した形）です。
- このスキルだけでは曲は作れません。使ってよい曲を用意するか、Claudeに作らせます（[曲をつける](#曲をつける)）。
- 付属の書体は英数字だけです。

## 曲をつける

映像は曲に合わせて切り替わります。曲の用意には、2つの方法があります。

- **手元の曲ファイルを使う。** ファイルをClaudeに渡します。WAV・MP3・M4A・FLAC・OGGで試しました。
- **同じ会話の中で曲も作る。** Claudeに [Suno](https://suno.com) を連携して、「曲と動画を作って」と頼みます。Claudeが曲を作らせ、小節や衝撃の位置を測り、
  それに合わせて映像を作ります。[films/no-gpu](films/no-gpu/src/main.rs) はこの方法で作りました。Sunoのクレジットを使います。曲を公開してよいかは、Sunoの契約プランによります。

## 試したこと・試していないこと

「試していない」は「動かない」ではなく、まだ誰も確かめていないという意味です。試したら[教えてください](https://github.com/kajisho5/3d-video-skill/issues)。

| | 試した | 試していない |
|---|---|---|
| 頼む場所 | スマホのClaudeアプリから、クラウドのClaude Code | Claudeアプリの普通のチャット。CodexやGemini CLIなど、`SKILL.md` を読めるほかのAI |
| 曲 | Claudeに連携したSuno。曲のファイル | ほかの音楽サービスや音楽ソフトとの連携。書き出した曲は、ファイルとして使えます |
| パソコン | Linux（x86-64）。AppleシリコンのMac（GitHubのマシンでの自動テスト） | Windows、IntelのMac、ARMのLinux |

## GitHub Actionsで描く

`films/no-gpu` の22秒分（1080x1080）を、20台で9分で描けました。スマホだけでもでき、公開リポジトリなら無料です。

**使えるのは、紹介動画など、そのリポジトリのプロジェクトについての動画だけです。** GitHubの[利用規約](https://docs.github.com/en/site-policy/github-terms/github-terms-for-additional-products-and-features#actions)（英語）が、ほかの用途を認めていないためです。仕事の依頼やイベントの動画は、自分のパソコンで描いてください。

1. このリポジトリをForkし、自分のほうでActionsを有効にします（**Actions** タブで1度だけ聞かれます）。
2. 自分の動画を `films/` に入れます。Claudeに頼んでもかまいません。
3. **Actions** → **film** → **Run workflow** で、動画の名前・台数・大きさを入れて始めます。
4. できた動画は、その実行ページのいちばん下、**Artifacts** にあります。**draft** をオンにすると、自分だけに見える下書きリリースにも置かれます。クラウドのClaudeは、そこから受け取って曲を付け、渡してくれます。

公開リポジトリの中身は、曲も含めて誰でも見られます。手元で音を付ける方法は [references/github.md](references/github.md)（英語）にあります。

## ライセンス

[MIT](LICENSE) です。ほかの人が作ったものは [THIRD_PARTY.md](THIRD_PARTY.md) にまとめてあります。作った動画は、作った人のものです。
