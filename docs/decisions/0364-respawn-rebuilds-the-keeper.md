# 0364. 쓰러진 뒤의 문지기는 새로 세우고, 월드의 적 번호는 한 곳에서 당긴다

- 날짜: 2026-12-11
- 상태: **구현**(`release/v0.10`, 합치면 `release/v0.11`에도)
- 사장: 2차 QA 결과를 받고 "전부 고쳐줘"(2026-12-11)
- 고치는 것: 0032(쓰러져 다시 서기) · 0359(돌아가는 문지기) · #46(핵을 거둔 뒤 적 번호)

## 무엇이 문제였나
1. **문지기 재도전(2차 QA 높음 1)**: `respawn`이 문지기의 칸을 하나씩 되돌렸다(체력 · 상태 · 깸 · 화남 · 타입 상태 · 자리). 그 뒤에 생긴 칸
   — 권양지기의 사슬 끊음(`unchained`), 돌아가는 길의 제자리(`home`) · 끝없는 끈(`leash`) — 은 빠져, 3단계까지 간 뒤 쓰러지면 다시 선
   권양지기가 사슬 없이 빨리 쫓았다(재도전할 때마다 싸움이 달라졌다).
2. **적 번호(2차 QA 중간, #46 계열)**: `drop_keeper`가 엘리트 · 마당 · 물결 · 수레 · 락온은 당겼지만 월드의 다른 칸 — 걸어 둔 종(종 치기
   `Toll { on }`), 제비걸음의 첫 적(`hop_first`) · 이미 뛰어든 적(`hop_seen`), 그림자 습격의 적(`ambush_on`), 버팀이 받아낸 조각의 적
   (`brace_caught`), 이 틱에 쓰러진 적(`fallen`), 종 조각을 던진 적(`Shard::from`) — 은 그대로라 옆의 적을 가리켰다(종이 20m 옆에서 울었다).
3. **버프 잔류(2차 QA 낮음)**: 쓰러져 다시 서도 몰아치기 · 되울림 · 칼바람 · 흐르는 걸음의 남은 초가 남았다.

## 결정
- 다시 서는 문지기는 `Enemy::new(종, 제자리)` + 잠듦으로 **새로 세운다**(시작할 때와 같은 꼴, 번호는 그대로 0). 칸을 더해도 빠지지 않는다.
- 월드가 든 적 번호는 `World::reindex_enemies(moved)` **한 곳**에서 당긴다 — `drop_keeper`는 스테이지의 것(엘리트 · 마당 · 물결)만 당기고
  월드에 넘긴다. 지운 적을 가리키던 것은 비고, 지운 적이 던진 종 조각은 지운다. 월드에 적 번호 칸을 새로 만들면 여기에 한 줄.
  - 적에게 안정 id(세대 핸들)를 주는 길은 고르지 않았다 — 적 번호를 쓰는 곳이 월드 전체에 퍼져 있어 크게 바뀌고, 번호가 밀리는 곳은
    `drop_keeper` 하나뿐이다(다른 곳은 적을 지우지 않고 뒤에 붙인다).
- `SkillState::end_fight_buffs` — 쓰러져 다시 서면(`respawn` · `respawn_at_start`) 싸움의 덤을 끝낸다. 대기 · 게이지는 그대로.

## 시험
`a_fallen_wanderer_meets_the_keeper_back_in_its_first_phase` · `a_keeper_walking_home_rises_at_its_mark_with_the_usual_leash` ·
`a_bell_hung_on_a_foe_rings_on_that_foe_after_the_keeper_is_dropped` · `reindexing_the_world_moves_every_enemy_id_it_holds` ·
`a_fall_leaves_no_fight_buffs_on_the_risen_wanderer`(`stage/tests.rs` — 2차 QA의 재현 시험을 회귀 시험으로).

## 되돌릴 자리
`stage/mod.rs` `respawn` · `drop_keeper`, `world.rs` `reindex_enemies` · `end_fight_buffs`.
