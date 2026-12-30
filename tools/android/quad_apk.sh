#!/usr/bin/env bash
# APK를 묶는 cargo-quad-apk를 깐다(build-android.yml — 운영판 · 개발판이 같이 쓴다, 0407).
# 원본은 매니페스트의 configChanges를 셋으로 굳혀 두어, 켜 둔 채 어두운 테마 · 글자 크기 · 화면 배율 · 언어가 바뀌면 Android가 화면을
# 다시 만들고, miniquad는 한 프로세스에서 두 번 시작하지 못해 앱이 꺼진다. Cargo.toml로는 바꿀 수 없어 그 한 줄만 고쳐 짓는다.
# CI의 캐시 열쇠가 이 파일의 내용이라, 고치면 저절로 다시 짓는다.
set -euo pipefail
# not-fl3/cargo-quad-apk master, 2026-07-28(NDK 29 lib64 대응, API 36). 첫 게임 nail과 같은 커밋.
rev=d411c8fe1c08339e46d7dc6b40ac04ea5e3a01b6
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
git -C "$work" init -q
git -C "$work" fetch -q --depth 1 https://github.com/not-fl3/cargo-quad-apk "$rev"
git -C "$work" checkout -q FETCH_HEAD
python3 -I - "$work/src/ops/build.rs" <<'PY'
import sys
from pathlib import Path

file = Path(sys.argv[1])
text = file.read_text()
old = 'android:configChanges="orientation|keyboardHidden|screenSize"'
new = (
    'android:configChanges="mcc|mnc|locale|layoutDirection|touchscreen|keyboard|keyboardHidden|navigation|orientation'
    "|screenLayout|screenSize|smallestScreenSize|uiMode|density|fontScale|fontWeightAdjustment|colorMode"
    '|grammaticalGender|assetsPaths"'
)
if text.count(old) != 1:
    sys.exit("cargo-quad-apk의 configChanges 줄이 바뀌었다 — 이 스크립트를 다시 맞춘다")
file.write_text(text.replace(old, new))
PY
cargo install --locked --path "$work"
