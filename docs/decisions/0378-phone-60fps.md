# 0378. 폰은 60 fps보다 자주 그리지 않는다

- 날짜: 2026-12-11
- 상태: **구현**(`release/v0.10`, 합치면 `release/v0.11`에도)
- 사장: 3차 QA 3장 7번(프레임 상한 없음, 120Hz 발열)에 "60" — 폰 60fps 상한을 넣는다(2026-12-11)

## 결정
- 로직은 원래 60Hz 누적기라 120번 그려도 움직임은 같다 — 그림만 두 배로 그려 열과 배터리를 쓴다.
- **Android 네이티브**: `MainActivity.surfaceCreated`가 Android 11+에서 `Surface.setFrameRate(60f, COMPATIBILITY_DEFAULT)`
  (Naïl 0389와 같은 방식). 힌트라 기기가 120에 남을 수 있다 — 실기기 확인 목록.
- **웹(폰 브라우저)**: `pointer: coarse` 기기에서 `web/index.html`의 rAF 고리가 다음 프레임 들머리를 1000/60 ms씩 밀고
  그보다 이른 rAF를 건너뛴다. 60Hz 화면은 매번, 120Hz는 하나 걸러, 90Hz는 셋에 둘. 늦은 프레임은 쌓지 않는다.
  쉬는 메뉴의 간격(0294)이 있으면 그쪽이 이긴다. PC 브라우저(마우스)는 그대로 — 144Hz 모니터는 사장이 고를 일이 아니었다.
- **iOS**: 바꾸지 않는다. iPhone은 Info.plist에 `CADisableMinimumFrameDurationOnPhone`이 없는 앱을 60에 묶는다(Metal 길은
  `setPreferredFramesPerSecond:60`도 있다).
- 앱 안의 Rust 잠(`app/pace.rs`)으로 60에 묶지 않는다 — 60Hz 화면에서 잠이 vblank를 놓치면 30으로 떨어진다(0294의 꼬리 셈).
