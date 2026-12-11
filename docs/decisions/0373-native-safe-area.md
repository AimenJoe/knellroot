# 0373. Android·iOS 앱도 안전 영역만큼 버튼과 HUD를 비킨다

- 날짜: 2026-12-11
- 상태: **구현**(`release/v0.10`, 합치면 `release/v0.11`에도)
- 사장: "3차도 전부 고쳐줘"(2026-12-11)
- 고치는 것: `screen::safe_insets`가 웹 밖에서 늘 0이던 것(2026-11-19 — 웹만 `viewport-fit=cover`)

## 문제(3차 QA)
네이티브 Android·iOS 앱은 안전 영역을 0으로 봐서, 터치 버튼과 HUD가 카메라 구멍·노치·다이내믹 아일랜드·홈 막대 밑에 놓였다.
Android는 몰입 모드(0046)라 시스템 막대 여백이 0이고, 대상 SDK 35+는 Android 15부터 컷아웃까지 그린다.

## 결정
nail-under-the-roots의 `safe_area.rs`(nail 0325)와 같은 길로 읽는다. 바탕은 그 밑까지 그리고, 이미 안전 영역을 쓰는 터치 버튼·HUD가
그만큼 비킨다(웹과 같은 자리).
- Android: 패치한 miniquad의 `MainActivity.onApplyWindowInsets`가 컷아웃 인셋에서 시스템 막대 여백(이미 비킨 것)을 뺀 기기 px를
  넘긴다(`QuadNative.surfaceOnSafeInsets` → `native::android::safe_insets`). 이 판의 Android 화면 단위가 기기 px라 나누지 않는다.
- iOS: 키 창의 `safeAreaInsets`(포인트 = 화면 단위, `native::ios_safe_insets`).
- 웹은 그대로, PC는 0.

nail의 "손에 드는 기기는 늘 16pt 띄우기"는 가져오지 않았다 — 그것은 이 이슈 밖의 새 배치다.

## 시험
플랫폼 값이라 단위 시험은 없다. clippy(Android · iOS)로 묶임을 보고, 수동 실행 빌드(Android APK · iOS)로 Java·Objective-C 쪽이 묶이는지 본다.

## 실기기
- 펀치홀 Android(네이티브 APK): 멈춤 버튼 · 오른쪽 버튼이 구멍에 겹치지 않는지, 양방향 가로 모두.
- 노치 · 다이내믹 아일랜드 iPhone, 양방향 가로: 버튼과 HUD가 가려지지 않는지.
