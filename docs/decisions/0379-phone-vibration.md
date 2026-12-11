# 0379. 폰은 맞을 때 묵직하게, 패링할 때 가볍게 떤다

- 날짜: 2026-12-11
- 상태: **구현**(`release/v0.10`, 합치면 `release/v0.11`에도)
- 사장: 3차 QA(`qa-round3`)의 물음 "폰 진동을 넣을까"에 "진동"(2026-12-11) — 설정에서 끌 수 있게
- 이전: Knellroot에는 진동이 없었다.

## 결정
1. **언제(`src/haptic.rs` `of`)**: 방랑자가 맞음(`Event::PlayerHurt`) · 막기가 깨짐(`GuardBreak`) = 묵직하게(45ms, 세기 220),
   패링 성공(`Parry`) = 가볍게(18ms, 세기 90). 내가 맞힌 것 · 휘두름 · 줍기는 떨지 않는다 — 자주 떨면 손이 지치고 신호가 묻힌다.
   한 프레임에 여럿이면 가장 센 것 하나(`strongest`).
2. **누구에게**: 터치로 할 때만(`input::device() == Touch`) — 패드 · 키보드를 붙인 폰은 떨지 않는다(패드의 럼블은 이번 범위 밖).
3. **끄기**: 설정 "진동"(기본 켬) — 터치 버튼 크기 바로 아래, 떨 수 있는 기기에서만 보인다(`haptic::available`).
   켤 때 한 번 가볍게 떨어 어떤 느낌인지 알린다. 저장은 prefs 칸 45(0 = 옛 저장 → 켬).
4. **기기마다**:
   - Android: 패치한 miniquad `native::vibrate(ms, amp)` → `MainActivity.vibrate` — API 31+ `VibratorManager`, 그 아래 `VIBRATOR_SERVICE`,
     `VibrationEffect.createOneShot`(세기를 못 고르는 기기는 기본 세기). 매니페스트에 `android.permission.VIBRATE`
     (설치 때 주는 보통 권한 — 묻는 창이 없다, `Cargo.toml`).
   - iOS: `native::ios::impact(heavy)` → `UIImpactFeedbackGenerator`(heavy / light). 권한 없음, 휴대폰의 "시스템 햅틱"을 끄면 울리지 않는다.
     miniquad의 그리기(`display`)는 주 스레드에서 돌아(`performSelectorOnMainThread … waitUntilDone:YES`) UIKit을 불러도 된다.
   - 웹: `navigator.vibrate(ms)`(`web/index.html` `knell_vibrate` · `knell_can_vibrate`) — Android Chrome 등. iOS Safari에는 없어 설정 줄도 숨긴다.
   - PC: 없다.

## 남긴 것
- 실기기에서 세기 · 길이가 알맞은지(Android 둘 · iPhone 하나, Android Chrome). 이 PR은 숫자를 `haptic::Buzz::feel` 한 곳에 둔다.
- 패드 럼블.
