# 0407 — Android: 켜 둔 채 설정이 바뀌어도 꺼지지 않는다

- 날짜: 2026-12-30
- 갈래: `android-stay-alive` → `release/v0.15`
- 바탕: 0022(Android APK) · 0252(화면 밀도) · fall-city 0020(같은 문제를 먼저 고쳤다)

## 왜
Android는 켜 둔 앱의 설정(어두운 테마 · 글자 크기 · 화면 배율 · 언어 …)이 바뀌면 화면(Activity)을 부수고 다시 만든다. 매니페스트의
`configChanges`에 적은 것만 앱에 알리고 그대로 둔다. cargo-quad-apk는 그 줄을 `orientation|keyboardHidden|screenSize` 셋으로 굳혀 두었고
`Cargo.toml`로는 바꿀 수 없다. miniquad는 `onCreate`마다 `quad_main`을 다시 부르는데 한 프로세스에서 두 번 시작하지 못한다 — 앱이 꺼지고
마지막 저장 뒤의 진행을 잃는다. 어두운 테마가 해 질 녘에 저절로 바뀌는 폰이면 놀던 중에 꺼진다.

설치 화면의 "열기"로 켠 뒤 홈에 나가 아이콘을 눌러도 같다. 두 부름이 달라 화면이 하나 더 겹치고, 그것이 두 번째 시작이다.

## 정한 것
1. **묶는 도구의 그 한 줄을 고쳐 짓는다**: `tools/android/quad_apk.sh`가 고정한 판을 받아 `configChanges`를 다 적은 줄로 바꾼다. 원본의 줄이
   달라졌으면 멈춘다. CI의 캐시 열쇠가 이 스크립트의 내용이라, 고치면 저절로 다시 짓는다.
2. **`launchMode` = `singleTask`**(`Cargo.toml` `activity_attributes`): 화면은 하나뿐이다.
3. **밀도를 다시 넘긴다**: 화면을 다시 만들지 않으니 `MainActivity.onConfigurationChanged`가 바뀐 밀도를 넘긴다. 게임은 `screen::dp()`를
   프레임마다 읽어 따로 할 일이 없다.
4. **묶은 뒤에 매니페스트를 본다**: `build-android.yml`이 APK의 `configChanges`와 `launchMode`를 읽어, 빠졌으면 빨갛다.
5. **켜 보기 시험**(`android-smoke.sh`): 홈에 다녀오기와 설정 바꾸기를 더했다. 같은 프로세스가 앞에 남아야 초록이다(전에는 늘 초록이었다).
   작업 갈래에서 묶은 APK도 수동 실행의 `build_run`으로 본다.

@RESULT@
