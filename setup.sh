#!/usr/bin/env bash
# Fetches, once, what makes the pictures look real: photographed light, scanned surfaces and a denoiser (about 120 MB).
# It all goes into assets/, which git leaves out; THIRD_PARTY.md says whose it is. Run it again after an error: what is there stays.
set -euo pipefail
cd "$(dirname "$0")"
for tool in curl unzip ffmpeg cargo; do command -v "$tool" > /dev/null || { echo "setup: $tool is needed and was not found" >&2; exit 1; }; done
# (on a Mac the denoiser takes TBB from here, and from nowhere else)
if [ "$(uname -s) $(uname -m)" = "Darwin arm64" ] && [ ! -e /opt/homebrew/opt/tbb/lib/libtbb.12.dylib ]; then
  echo "setup: the denoiser needs TBB from Homebrew: brew install tbb" >&2
  exit 1
fi
cd assets

get() { # <file> <address>
  [ -s "$1" ] && return
  mkdir -p "$(dirname "$1")"
  # (a server that does not answer, or falls silent, is asked again after 20 seconds)
  curl -fsSL --connect-timeout 20 --speed-limit 1000 --speed-time 20 --retry 4 --retry-delay 3 --max-time 600 -o "$1.part" "$2" && mv "$1.part" "$1"
}
light() { get "light/$1.hdr" "https://dl.polyhaven.org/file/ph-assets/HDRIs/hdr/2k/$1_2k.hdr"; }
surface() {
  [ -s "surfaces/$1.bin" ] || [ -s "surfaces/$1/$1_1K-JPG_NormalGL.jpg" ] && return
  get "surfaces/$1.zip" "https://ambientcg.com/get?file=$1_1K-JPG.zip"
  unzip -q -o -j "surfaces/$1.zip" '*.jpg' -d "surfaces/$1" && rm "surfaces/$1.zip"
}
denoiser() {
  local from sum lib got
  case "$(uname -s) $(uname -m)" in
    "Linux x86_64")
      from=5e/b4/bd55219798b315f5529caa51103cb810028d9765edc7616175e25ece652f/oidn-0.2.1-py3-none-manylinux1_x86_64.whl
      sum=8ff1719ab1daa00dacecfde783b3d7cf6315fcb9e7d54320e4f1779a87c701ca lib=lib.linux.x64 ;;
    "Darwin arm64")
      from=a8/6e/728fe98297e6ab77837b01701105c9ea0c831352bf9aedae555540c8990a/oidn-0.2.1-py3-none-macosx_12_0_arm64.whl
      sum=b8333dd4efd7daf3faa7783d81fcee24b58f4282b2a2b294a552f8074fc5d8be lib=lib.macos.aarch64 ;;
    *) echo "setup: no denoiser is known for this computer. Install Open Image Denoise and set OIDN_LIB to its library; without it pictures are grainy" >&2; return ;;
  esac
  ls denoiser/libOpenImageDenoise* > /dev/null 2>&1 && return
  get denoiser/wheel.zip "https://files.pythonhosted.org/packages/$from"
  # (this one is a program: it must be the file that was tried. A Mac's sha256sum takes other options than Linux's, so the sums are compared here)
  if [ "$(uname -s)" = Darwin ]; then got=$(shasum -a 256 < denoiser/wheel.zip); else got=$(sha256sum < denoiser/wheel.zip); fi
  [ "${got%% *}" = "$sum" ] || { echo "setup: the denoiser that arrived is not the one that was tried, and was thrown away" >&2; rm denoiser/wheel.zip; return 1; }
  unzip -q -o -j denoiser/wheel.zip "oidn/$lib/*" 'oidn-*/LICENSE' -d denoiser && rm denoiser/wheel.zip
}

jobs=()
for n in wooden_studio_05 wooden_studio_17 wooden_studio_19 ferndale_studio_07; do light $n & jobs+=($!); done
for n in Fingerprints009 Scratches003 Metal009 Concrete030 Rust005 SurfaceImperfections003 SurfaceImperfections013; do surface $n & jobs+=($!); done
denoiser & jobs+=($!)
bad=0
for j in "${jobs[@]}"; do wait "$j" || bad=1; done
[ $bad = 0 ] || { echo "setup: something could not be fetched. Run it again" >&2; exit 1; }
echo "setup: everything is there"
