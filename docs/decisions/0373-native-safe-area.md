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

## 창 · 메뉴 · HUD의 위아래(2026-12-15)
명진: "ipad 미니에서 pwa 로 설치해서 플레이 해봣는데, 일시정지 메뉴가 화면 위에 너무 붙어있음. 아니면 os 의 스테이터스 바를 숨겨야 알맞을듯."
- 원인: 웹 껍데기가 `black-translucent` + `viewport-fit=cover`라 캔버스가 상태 바 밑까지 그린다. 터치 버튼만 안전 영역을 비키고,
  창 · 메뉴 · HUD는 그린 화면(`Frame`)의 끝에서 쟀다 — 위는 상태 바 밑, 아래 안내 줄은 홈 막대 위에 겹쳤다.
- 상태 바 숨기기는 안 된다: iOS 홈 화면 앱은 `fullscreen`을 `standalone`으로 받아 상태 바를 늘 보인다.
- 고침: `Frame::safe`(= `inside`) — 그린 화면을 안전 영역 안으로 줄인 자리. `draw_layered`가 장면(창 · 메뉴 · 타이틀)과 HUD에 넘긴다.
  배율 `ui`도 줄인 높이에 맞춰 창의 짜임이 낮은 화면처럼 같은 비로 줄어든다. 깨어남 · 닿음 · 쓰러짐의 덮개와 잔상 테는 화면 전체 그대로.
  터치의 `hud_inset`은 화면 왼쪽 끝부터 잰 폭이라 줄인 자리의 왼쪽 끝만큼 뺀다.
- 시험: `ui_frame_stays_below_the_status_bar`(iPad mini 가로 1133×744, 위 24 · 아래 20).
- 실기기: iPad mini 홈 화면 앱에서 멈춤 창 · HUD 체력 막대가 상태 바와 떨어져 보이는지.
- 16차 QA(명진 "화살표도 고쳐줘"): 목표 화살표(화면 밖의 갈 곳)는 그린 화면 끝에서 재 iPhone 가로에서 노치 밑에 들 수 있었다.
  `hud::off_the_notch`가 안전 영역 끝에서도 같은 만큼 안쪽에 둔다(PC는 그대로). 시험 `the_goal_arrow_keeps_off_the_notch`.
- 17차 QA(명진 "겹침도 고쳐줘"): 휴대폰 가로에서 목표 화살표가 모서리로 가면 체력 줄 · Q 버튼과, 위로 가면 목표 글과 겹칠 수 있었다
  (16차 고침 전부터 있던 것). `hud::edge_keep_out`이 그리는 함수와 같은 셈(`corners`)으로 HUD 자리 — 왼쪽 위 몸 상태 묶음(체력 · 기력 ·
  등잔 · 원거리 칸 · 잔불), 오른쪽 위 목표 줄, 터치 버튼마다 둘레 네모 — 를 내고, `hud::off_the_hud`가 화살을 **붙은 끝을 따라**
  가까운 쪽으로 그 밖까지 민다(왼쪽 · 오른쪽 끝이면 위아래로, 위 · 아래 끝이면 좌우로, 띄움 `GOAL_ARROW_PAD` 12 UI px — 화살의 몸 반쯤).
  끝을 떠나지 않으니 화살이 가리키는 쪽은 그대로 읽힌다. 비킬 곳이 없으면 그대로. 시험 `the_goal_arrow_slides_along_its_edge_off_the_hud`.
  실기기: iPhone 가로에서 갈 곳을 왼쪽 위 · 오른쪽 위 · 오른쪽 아래(버튼 쪽) 화면 밖에 두고 화살이 HUD와 떨어져 보이는지.
- 18차 QA(명진 "둘 다 고쳐줘"): 17차 고침 뒤에도 둘이 남았다. (1) 줄지은 터치 버튼(위쪽 돌리기 둘 사이 · 오른쪽 끝 공격 · 잠금 곁)에서
  화살이 버튼 위에 남았다 — `off_the_hud`가 한 버튼 밖으로 민 자리가 이웃 버튼에 걸리는지 보지 않고, 되풀이하면 두 버튼 사이를 오갔다.
  이제 붙은 끝을 가로지르는 자리마다 막힌 구간을 모아 겹치거나 맞닿은 것을 하나로 잇고, 그 덩어리의 가까운 끝으로 한 번에 민다(떨어진
  버튼 사이의 틈은 그대로 쓴다). (2) 키보드 · 패드 화면 오른쪽 아래 스킬 칸(Q · E)이 비킬 자리에 빠져 작은 창(852×393)에서 화살이 Q 칸에
  겹쳤다 — `edge_keep_out`이 터치가 아닐 때 스킬 칸 묶음(부무기 · 방패 칸부터 구석까지, 위로는 큰 기술 게이지까지 — `draw_skills`와 같은 셈
  `skill_slots`)을 더한다. 시험 `the_goal_arrow_clears_a_whole_row_of_buttons` · `the_skill_slots_keep_the_goal_arrow_off`.
- 19차 QA(명진 "고쳐줘"): iPhone 가로 터치 화면에서 목표가 오른쪽 화면 밖이면 화살이 오른쪽 버튼(눈 · 잠금 · 공격) 위에 남았다 — 오른쪽 끝은
  버튼이 위에서 아래까지 이어져 막힌 구간을 이으면 끝 전체가 막히고, `off_the_hud`가 "비킬 곳이 없으면 그대로"로 빠졌다(실제 배치로 재면
  버튼 크기 115%에서 어느 폰이든 끝 전체가 막힌다 — 100%에선 눈과 잠금 사이에 틈이 남는다). 이제 끝 전체가 막히면 끝을 떠나 화면 안쪽으로
  걸린 자리의 안쪽 테 너머까지 들인다(들인 자리가 또 걸리면 그 너머로, 몇 번 — 호를 이룬 둘째 줄 버튼도 넘는다). 화살의 쪽은 그대로라
  가리키는 곳은 읽힌다. 시험 `the_goal_arrow_steps_inward_when_its_whole_edge_is_buttons` · 실제 배치(폰 넷 × 버튼 크기 넷)
  `the_goal_arrow_keeps_off_the_real_phone_buttons_on_the_right_edge`.
