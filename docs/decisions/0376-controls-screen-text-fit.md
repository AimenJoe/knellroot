# 0376. 조작 화면의 글도 `text_fit`이 잰다 — 설명은 두 줄, 버튼 칸은 한 줄

- 날짜: 2026-12-11
- 상태: **구현**(`release/v0.10`, 합치면 `release/v0.11`에도)
- 까닭: 3차 QA 2장 Knellroot 1·2번 — en 조작 화면 '원거리 공격' 설명의 셋째 줄이 창 밖 고정 키 안내와 겹치고,
  '궁극기' 패드 칸의 흐린 "LT+RT together"가 "LT+RT tog…"로 잘렸다.

## 결정
1. 조작 화면의 폭 셈을 `controls_screen::controls_room`(창 폭 · 버튼 칸 폭 · 설명 줄 폭) 한 곳에 두고, 그리기와 `text_fit`이 같이 쓴다.
2. `text_fit`에 `controls_window`를 더한다. 가장 좁은 16:9(480 너비)에서
   - 아래 설명 칸의 글(`ctl_*_d` · 붙이기 알림 셋)은 **두 줄** 안 — 셋째 줄은 창 아래 선 밖이라 고정 키 안내와 겹친다.
   - 붙인 것 없는 큰 기술의 흐린 칸("두 스킬 버튼 + 함께")은 붙일 수 있는 **어느 두 패드 버튼이든** 한 줄.
3. 글을 줄인다(칸과 시험은 그대로).
   - en `ctl_cast_d`: "Ranged attack by weapon: hand axe · holy light · magic bolt · javelin · stone. A ranged weapon shoots (hold: charged shot · bow draws)."
   - en `controls_both`: "together" → "both".
   - ko는 둘 다 이미 든다.
