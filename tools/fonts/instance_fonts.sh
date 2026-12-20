#!/usr/bin/env bash
# Cut the static Sora and Inter weights the UI uses from google/fonts' variable
# fonts into assets/fonts/. Needs: pip install fonttools, curl.
set -euo pipefail

BASE="https://raw.githubusercontent.com/google/fonts/main/ofl"
OUT="$(cd "$(dirname "$0")/../../assets/fonts" && pwd)"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

curl -fsSL "$BASE/sora/Sora%5Bwght%5D.ttf" -o "$TMP/Sora-VF.ttf"
curl -fsSL "$BASE/sora/OFL.txt" -o "$OUT/OFL-Sora.txt"
curl -fsSL "$BASE/inter/Inter%5Bopsz,wght%5D.ttf" -o "$TMP/Inter-VF.ttf"
curl -fsSL "$BASE/inter/OFL.txt" -o "$OUT/OFL-Inter.txt"

inst() { # src name axes...
  local src=$1 name=$2; shift 2
  python3 -m fontTools.varLib.instancer "$src" "$@" -o "$OUT/$name.ttf"
}

inst "$TMP/Sora-VF.ttf" Sora-SemiBold wght=600
inst "$TMP/Sora-VF.ttf" Sora-Bold wght=700
inst "$TMP/Sora-VF.ttf" Sora-ExtraBold wght=800
inst "$TMP/Inter-VF.ttf" Inter-Medium wght=500 opsz=14
inst "$TMP/Inter-VF.ttf" Inter-SemiBold wght=600 opsz=14
