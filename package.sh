#!/usr/bin/env bash
# Builds the files to share with classmates into dist/:
#   BurdenOver-Linux.zip  (the app, already marked executable)
#   burden-over-linux     (the bare Linux binary, which the in-app updater downloads)
#   BurdenOver-Windows.exe (Windows; needs: sudo pacman -S mingw-w64-gcc)
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p dist
cargo build --release
python3 - <<'PY'
import zipfile
with zipfile.ZipFile("dist/BurdenOver-Linux.zip", "w", zipfile.ZIP_DEFLATED) as z:
    info = zipfile.ZipInfo("BurdenOver")
    info.external_attr = 0o100755 << 16   # keep it executable after unzipping
    info.compress_type = zipfile.ZIP_DEFLATED
    z.writestr(info, open("target/release/burden-over", "rb").read())
PY
cp target/release/burden-over dist/burden-over-linux
if command -v x86_64-w64-mingw32-gcc >/dev/null; then
  cargo build --release --target x86_64-pc-windows-gnu
  cp "target/x86_64-pc-windows-gnu/release/burden-over.exe" "dist/BurdenOver-Windows.exe"
else
  echo "Skipping Windows: install mingw-w64-gcc first." >&2
fi
ls -la dist
