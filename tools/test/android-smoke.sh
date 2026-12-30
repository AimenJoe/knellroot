#!/usr/bin/env bash
# Android 에뮬레이터에서 APK를 켜 보고 로그를 남긴다(2026-11-06 — 개발판이 폰에서 켜지지 않아 원인을 보려고:
# logcat "libdev.so not found" → 개발판 패키지 이름의 마지막 조각이 라이브러리 이름이 되던 것).
#   bash tools/test/android-smoke.sh <apk> <나갈 폴더> [패키지]
# 하는 일: 깔기 → 켜기(설치 화면의 "열기"처럼) → 20초 뒤 화면 → Enter 둘(시작하기 → 빈 슬롯 = 시작) → 15초 뒤 화면 →
#   홈에 나갔다 아이콘으로 돌아오기 → 켜 둔 채 기기의 설정 바꾸기(0407) → 배경 화면 바꾸기(내려 둔 채 · 켜 둔 채) → 화면 → logcat.
# 설정은 바꾼 뒤 게임의 화면이 받은 값을 다시 읽는다 — 바뀌지 않았으면 MISS로 적고 실패다(안 바뀐 채 살아 있는 것은 통과가 아니다).
# 배경 화면은 ANDROID_HOME의 d8로 작은 도구(tools/test/wallpaper)를 지어 바꾼다.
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
# 깔리지 않으면 뒤의 걸음이 모두 "꺼졌다"로 보인다 — 여기서 까닭을 말하고 끝낸다(API 33 이미지는 ARM 앱을 깔지 못한다).
grep -q '^Success' "$OUT/install.txt" || { say "FAIL  깔지 못했다: $(tail -1 "$OUT/install.txt")"; exit 1; }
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

# 게임의 화면(Activity)이 마지막으로 받은 설정 한 줄(ActivityRecord mLastReportedConfigurations — 앱마다의 언어까지 든다).
conf() {
  sh_ dumpsys activity activities | awk -v p="$PKG/" '
    /\* Hist|ActivityRecord\{/ { if ($0 ~ /\* Hist/) mine = index($0, p) > 0 }
    /mLastReportedConfigurations/ { if (mine) take = 1; next }
    take && /mGlobalConfig=/ { g = $0; next }
    take && /mOverrideConfig=/ { print g " " $0; exit }' | sed 's/^ *//'
}
miss() { bad=$((bad + 1)); say "MISS  $1 — 바뀌지 않았다: $2"; }
# 켜 둔 채 설정이 바뀐다(0407). configChanges에 없는 것이 바뀌면 Android가 화면을 다시 만들고, miniquad는 두 번 시작하지 못한다.
# change 이름 명령 받은-설정에-있을-글(!로 시작하면 없어야 한다)
change() {
  local before after
  before=$(conf); sh_ "$2" > /dev/null; sleep 4; after=$(conf)
  echo "$1 | $after" >> "$OUT/conf.txt"
  if [ -z "$(pid)" ]; then : # 꺼졌다 — 아래 same이 적는다
  elif [ -z "$after" ]; then miss "$1" "받은 설정을 읽지 못했다"
  elif [ "$before" = "$after" ]; then miss "$1" "앞과 같다"
  elif [ "${3#!}" != "$3" ]; then ! grep -qE -- "${3#!}" <<< "$after" || miss "$1" "아직 ${3#!}"
  else grep -qE -- "$3" <<< "$after" || miss "$1" "$3 이 없다"; fi
  same "$1"
}
change "어두운 테마 켬" "cmd uimode night yes" " night[ }]"
change "어두운 테마 끔" "cmd uimode night no" "! night[ }]"
change "글자 크기 1.3" "settings put system font_scale 1.3" "Config=\{1\.3 "
change "글자 크기 1.0" "settings put system font_scale 1.0" "Config=\{1\.0 "
change "글자 굵게" "settings put secure font_weight_adjustment 300" "fontWeightAdjustment=300"
change "글자 굵기 되돌림" "settings put secure font_weight_adjustment 0" "!fontWeightAdjustment=300"
old=$(sh_ wm density | sed -n 's/.*Physical density: //p')
new=$((old * 5 / 4))
change "화면 배율 $old → $new" "wm density $new" " ${new}dpi "
shot 4-density
# 바뀐 밀도가 게임에 닿았나(MainActivity가 넘길 때 적는 줄, 160dpi = 1.0). 그 자리에서 그 줄만 읽는다 — 끝에 통째로 받는 로그는 길어서
# 가끔 앞만 오고 잘린다.
want=$(awk "BEGIN { printf \"%.2f\", $new / 160 }")
if sh_ logcat -d -s SAPP:I | grep -qF "density $want"; then say "ok    바뀐 밀도 $want를 넘겼다"; else bad=$((bad + 1)); say "FAIL  바뀐 밀도 $want를 넘기지 않았다"; fi
change "화면 배율 되돌림" "wm density reset" " ${old}dpi "
sdk=$(sh_ getprop ro.build.version.sdk)
if [ "$sdk" -ge 33 ]; then
  change "언어 한국어" "cmd locale set-app-locales $PKG --user 0 --locales ko-KR" "\[ko_KR"
  change "언어 영어" "cmd locale set-app-locales $PKG --user 0 --locales en-US" "\[en_US"
else
  say "SKIP  언어(앱마다의 언어 명령은 API 33부터 — 이 기기는 $sdk)"
fi

# 배경 화면(0407 보탬): Android 12부터 배경에서 뽑은 색이 시스템의 색이 되고, 그때 켜진 앱의 화면을 모두 다시 만든다.
# 정말 바뀌었는지는 시스템의 강조색을 다시 읽어 본다.
wall() {
  local tools jar; tools=$(ls -d "$ANDROID_HOME"/build-tools/* | sort -V | tail -1); jar=$(ls "$ANDROID_HOME"/platforms/android-*/android.jar | sort -V | tail -1)
  mkdir -p "$OUT/wall"
  javac -source 8 -target 8 -cp "$jar" -d "$OUT/wall" "$(dirname "$0")/wallpaper/Wall.java" && "$tools/d8" --lib "$jar" --output "$OUT/wall" "$OUT/wall/Wall.class" \
    && adb push "$OUT/wall/classes.dex" /data/local/tmp/wall.dex
}
accent() { sh_ cmd overlay lookup android android:color/system_accent1_500; }
paper() {
  local before after; before=$(accent)
  sh_ "su 1000 sh -c 'CLASSPATH=/data/local/tmp/wall.dex app_process /data/local/tmp Wall $2'" | tee -a "$OUT/wall.txt" | tail -3
  sleep 10; after=$(accent)
  # API 31 · 32의 에뮬레이터는 배경의 색을 시스템 색으로 뽑지 않는다(폰은 뽑는다). 시스템이 색을 입히는 그 명령(오버레이)을 바로 건다 —
  # 앱이 겪는 일은 같다.
  if [ "$before" = "$after" ] && [ "$sdk" -le 32 ]; then
    sh_ "cmd overlay fabricate --target android --name KnellAccent$2 android:color/system_accent1_500 0x1c 0xff$2; cmd overlay enable --user current com.android.shell:KnellAccent$2" | tee -a "$OUT/wall.txt"
    sleep 8; after=$(accent); say "NOTE  $1: 배경에서 색을 뽑지 않는 판이라 색을 바로 입혔다"
  fi
  echo "$1 | $before → $after" | tee -a "$OUT/wall.txt"
  [ "$before" != "$after" ] || miss "$1" "시스템 강조색이 $after 그대로"
}
wall > "$OUT/wall-build.txt" 2>&1 || { tail -5 "$OUT/wall-build.txt"; bad=$((bad + 1)); say "FAIL  배경 화면 도구를 짓지 못했다"; }
adb root > /dev/null; adb wait-for-device; sleep 2
sh_ input keyevent 3; sleep 3
paper "내려 둔 채 배경 화면 바꿈" c02020
icon; sleep 6
same "내려 둔 채 배경 화면을 바꾸고 돌아온 뒤"
shot 5-wallpaper
paper "켜 둔 채 배경 화면 바꿈" 2040c0
same "켜 둔 채 배경 화면을 바꾼 뒤"
shot 6-end

adb logcat -d > "$OUT/logcat.txt"
adb logcat -d -b crash > "$OUT/logcat-crash.txt"   # 위의 것이 잘려도 꺼진 까닭은 남는다
grep -inE "panicked|RustStdoutStderr|Fatal signal|backtrace|SIGSEGV|SIGABRT|AndroidRuntime|knellroot" "$OUT/logcat-crash.txt" "$OUT/logcat.txt" -h | head -200 > "$OUT/crash.txt" || true
echo "----- crash lines -----"
cat "$OUT/crash.txt"
echo "----- $bad bad -----"
cat "$OUT/alive.txt"
[ "$bad" = 0 ]
