# 0375. Android 16에서도 뒤로는 게임의 뒤로다

- 날짜: 2026-12-11
- 상태: **구현**(`release/v0.10`, 합치면 `release/v0.11`에도)
- 사장: "3차도 전부 고쳐줘"(2026-12-11)

## 문제(3차 QA)
대상 SDK 36(`Cargo.toml`)인 네이티브 APK를 Android 16에서 돌리면, 시스템이 뒤로를 키(KEYCODE_BACK)로 넘기지 않고 예측 뒤로
콜백으로만 넘긴다. 콜백이 없어 뒤로(제스처 · 3버튼)가 게임의 뒤로(창 닫기 · 멈춤) 대신 앱을 닫았다.

## 결정
nail-under-the-roots 0389와 같은 길: 패치한 miniquad의 `MainActivity.onCreate`가 API 33+에서 `OnBackInvokedCallback`을 걸고, 콜백은
같은 뒤로 키를 눌렀다 뗀다(60ms) — 게임은 지금처럼 `KeyCode::Back`(`input/collect.rs`)으로 읽는다. 13~15는 매니페스트에
`enableOnBackInvokedCallback`이 없어 콜백이 불리지 않고 예전처럼 키로 온다(두 번 오지 않는다). 웹은 그대로.

## 시험
Java라 단위 시험은 없다. 수동 실행 빌드(Android APK)로 묶임을 본다.

## 실기기
- Android 16 네이티브 APK: 제스처 뒤로와 3버튼 뒤로를 해도 앱이 나가지 않고 창이 닫히거나 멈춤 창이 뜨는지.
- Android 13~15: 뒤로가 한 번만 먹는지(두 번 닫히지 않는지).
