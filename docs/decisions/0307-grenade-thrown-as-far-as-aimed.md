# 0307 — 수류탄도 끈 만큼 멀리

- 날짜: 2026-12-05
- 상태: 채택 · 만듦(개발판 `release/v0.9` — v0.9.x 패치, 판정 전 · 체크리스트 153). 0178("수류탄은 발 앞에 떨군다")을 바꾼다 — 거리를
  고르지 않았을 때의 발 앞 `drop`은 남긴다. 0306의 `Far`를 수류탄에도.
- 바탕: 사장 2026-12-05(0306 보고의 "일부러 넣지 않은 것: 수류탄 거리"에)
  > 당연히 끄는 거리에 따라 멀리, 가까이가 정해져야지.

## 정한 것
1. **손이 거리를 고르면 터지는 자리가 그곳**(`World::grenade_to`): 0306의 `Far` 그대로 — 터치로 끈 몫 × `Grenade::reach`, 커서가 비춘 땅,
   락온 대상의 발밑, 숄더뷰의 크로스헤어 땅(적이면 발밑, 아니면 4° 아래). 많아야 `reach`(`GRENADE_REACH` 7m — 0051 자동 조준의 거리).
2. 수류탄은 땅에서 튕기니 **던질 자리가 아니라 터지는 자리**를 맞춘다: 같은 포물선 · 튕김을 돌려 보는 `grenade_lands`로 던질 거리를
   반씩 좁혀 찾는다(`GRENADE_AIM_STEPS` 12번). 튕김이 틱에 맞춰 끊기니 터지는 자리는 0.2~0.5m 계단으로 움직인다(반지름 2.2m에 비하면 작다).
   미리보기(`AimShow::Grenade`)가 같은 셈이라 보인 원 = 터진 자리.
3. **거리를 고르지 않으면 0178 그대로**: 터치의 톡(가까운 적 쪽) · 패드 스틱 · 키보드는 발 앞 `drop`(2m)에 떨군다 — 덫으로 쓰는 맛은 남는다.
4. 활의 뿌리 씨앗도 같은 칸(`Grenade` 표)이라 같이 바뀐다. 쇠 덫(맨손 `Bare::Snare`)은 튕기지 않으니 고른 자리에 바로 놓인다.
5. 설명 글: "겨눈 자리에 던지는 수류탄(그냥 누르면 발 앞)" / "Grenades thrown where you aim (or dropped at your feet)" — 뿌리 씨앗도.

## 버린 것
- 끈 자리를 "떨굴 자리"로(튕겨서 끈 자리보다 1.5배쯤 멀리 터진다): 손가락이 가리킨 곳에서 안 터지면 브롤스타즈 꼴이 아니다.
- 패드 스틱의 기울기로 거리: 0306의 버린 것과 같은 까닭 — 필요하면 따로.

## 안전망
- `weapon_fixture.txt`: 수류탄 두 줄에 `reach: 7.0`이 붙었다(칸이 늘었을 뿐 — 기록 키 아님). `golden_traces` · `scenario_traces` ·
  `fx_traces` · 사건 표는 그대로.
- 시험: `a_dragged_grenade_bursts_as_far_as_the_finger_went`(몫 0.15 · 0.4 · 0.7 · 1 → 몫 × 7m ± 0.5, 멀리 끌수록 가까워지지 않는다,
  미리보기 = 터진 자리), `a_grenade_bursts_where_the_cursor_points`(0178의 `a_grenade_drops_just_ahead_toward_the_cursor`를 바꿈).
  톡 · 스틱의 발 앞은 `a_grenade_follows_the_drag_and_a_tap_drops_toward_the_nearest` · `holding_the_grenade_still_drops_it_ahead` 그대로.

## 판정에서 볼 것 — 체크리스트 153
`docs/testing/v0-6-judgment-checklist.md` 153-1~5: 쿼터뷰 터치의 끈 거리(원 자리에서 터지나 · 끝 7m), 톡은 발 앞, 활의 뿌리 씨앗, 숄더뷰 · 락온 · 마우스, 설명 글.
