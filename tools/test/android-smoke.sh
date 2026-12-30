#!/usr/bin/env bash
# Android 에뮬레이터에서 APK를 켜 보고 로그를 남긴다(2026-11-06 — 개발판이 폰에서 켜지지 않아 원인을 보려고:
# logcat "libdev.so not found" → 개발판 패키지 이름의 마지막 조각이 라이브러리 이름이 되던 것).
#   bash tools/test/android-smoke.sh <apk> <나갈 폴더> [패키지]
# 하는 일: 깔기 → 켜기(설치 화면의 "열기"처럼) → 20초 뒤 화면 → Enter 둘(시작하기 → 빈 슬롯 = 시작) → 15초 뒤 화면 →
#   홈에 나갔다 아이콘으로 돌아오기 → 켜 둔 채 기기의 설정 바꾸기(0407) → 화면 → logcat.
# 하나라도 꺼지거나 새로 켜지면 끝에 1로 나간다(어느 것인지는 alive.txt). 꺼지면 다시 켜고 나머지를 마저 본다.
# Rust 패닉은 logcat의 RustStdoutStderr·"panicked", 네이티브 크래시는 "Fatal signal"·"backtrace"로 남는다.
set -u
APK=$1
OUT=$2
PKG=${3:-io.github.aimenjoe.dev.knellroot}
mkdir -p "$OUT"
: > "$OUT/alive.txt"
bad=0
say() { echo "$*" | tee -a "$OUT/alive.txt"; }
sh_() { adb shell "$@" 2>&1 | tr -d '\r'; }
pid() { sh_ pidof "$PKG"; }
icon() { sh_ monkey -p "$PKG" -c android.intent.category.LAUNCHER 1 > /dev/null; }
front() { sh_ dumpsys activity activities | grep -E "ResumedActivity" | grep -q "$PKG"; }
shot() { adb exec-out screencap -p > "$OUT/$1.png"; }
# 앱이 처음 켜진 그 프로세스 그대로 앞에 있나. 아니면 적고, 다시 켜서 다음 것을 본다.
same() {
  local now; now=$(pid)
  if [ -n "$now" ] && [ "$now" = "$PID" ] && front; then say "ok    $1"; return; fi
  bad=$((bad + 1))
  if [ -z "$now" ]; then say "DEAD  $1"; elif [ "$now" != "$PID" ]; then say "NEW   $1 (꺼졌다 새로 켜졌다)"; else say "BACK  $1 (앞에 없다)"; fi
  icon; sleep 12; PID=$(pid)
}

adb install -r -g "$APK" > "$OUT/install.txt" 2>&1
cat "$OUT/install.txt"
# 고리 버퍼가 작으면 앞의 꺼짐이 밀려난다.
adb logcat -G 16M
adb logcat -c
sh_ am start -n "$PKG/.MainActivity"
sleep 20
shot 1-title
PID=$(pid)
same "켠 뒤"
for _ in 1 2; do sh_ input keyevent 66; sleep 2; done
sleep 15
shot 2-start
same "시작한 뒤"

# 설치 화면의 "열기"로 켠 것과 아이콘으로 켠 것은 다른 부름이다 — launchMode가 없으면 화면이 하나 더 겹친다(0407).
sh_ input keyevent 3
sleep 3
icon
sleep 5
same "홈에 나갔다 아이콘으로 돌아온 뒤"
shot 3-return

# 켜 둔 채 설정이 바뀐다(0407). configChanges에 없는 것이 바뀌면 Android가 화면을 다시 만들고, miniquad는 두 번 시작하지 못한다.
change() { sh_ "$2"; sleep 4; same "$1"; }
change "어두운 테마 켬" "cmd uimode night yes"
change "어두운 테마 끔" "cmd uimode night no"
change "글자 크기 1.3" "settings put system font_scale 1.3"
change "글자 크기 1.0" "settings put system font_scale 1.0"
change "글자 굵게" "settings put secure font_weight_adjustment 300"
change "글자 굵기 되돌림" "settings delete secure font_weight_adjustment"
old=$(sh_ wm density | sed -n 's/.*Physical density: //p')
new=$((old * 5 / 4))
change "화면 배율 $old → $new" "wm density $new"
shot 4-density
change "화면 배율 되돌림" "wm density reset"
if [ "$(sh_ getprop ro.build.version.sdk)" -ge 33 ]; then
  change "언어 한국어" "cmd locale set-app-locales $PKG --user 0 --locales ko-KR"
  change "언어 영어" "cmd locale set-app-locales $PKG --user 0 --locales en-US"
fi
shot 5-end

adb logcat -d > "$OUT/logcat.txt"
# 바뀐 밀도가 게임에 닿았나(MainActivity가 넘길 때 적는 줄, 160dpi = 1.0).
want=$(awk "BEGIN { printf \"%.2f\", $new / 160 }")
if grep -E "SAPP *: density " "$OUT/logcat.txt" | grep -qF "density $want"; then say "ok    바뀐 밀도 $want를 넘겼다"; else bad=$((bad + 1)); say "FAIL  바뀐 밀도 $want를 넘기지 않았다"; fi
grep -inE "panicked|RustStdoutStderr|Fatal signal|backtrace|SIGSEGV|SIGABRT|AndroidRuntime|knellroot" "$OUT/logcat.txt" | head -200 > "$OUT/crash.txt" || true
echo "----- crash lines -----"
cat "$OUT/crash.txt"
echo "----- $bad bad -----"
cat "$OUT/alive.txt"
[ "$bad" = 0 ]
