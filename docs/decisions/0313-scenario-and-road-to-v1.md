# 0313 — 1.0까지: 일곱 지역 · 다섯 막의 시나리오와 마일스톤 차례(제안)

- 날짜: 2026-12-07
- 상태: **판정 받음**(2026-12-07 — 체크리스트 159, 설문 https://claude.ai/artifact/Meh88RbuqYu76VeZ5HFHrv) — 아홉 지역 · Stage 7의 자리는 0314로 고침
- 갈래: `release/v0.10`(문서만 — 게임은 바뀌지 않았다)
- 사장: 158-12 "게임볼륨이 작은 축에 속하니, 다양한 구역 및 적들, 보스 등 추가되어야 함." · 158-5 "더 많은 레벨 및 지역 추가되어야" · "다했어, 시나리오 및 개발 계획 세워줘."

## 왜
158에서 이야기의 큰 줄기(한 줄 · 뿌리의 개발자 답 · 떠난 마을 · 막 IV 뼈대)는 정해졌고, 방랑자 · 엔딩은 **지역을 더 만든 뒤**로 미뤄졌다.
지금 Knellroot는 지역 넷 · 잡몹 여섯 · 문지기 넷 · 필드 보스 하나다. 다섯 막 가운데 셋만 있고, 막 IV · V는 story-arc 5장에 이름만 있다.
그래서 (1) 남은 막을 지역으로 내리고, (2) 볼륨을 어디서 얼마나 늘릴지, (3) 무엇을 먼저 만들지를 한 장에 둔다.

## 정한 것(제안 — 계획 `docs/design/milestones/road-to-v1.md`)
1. **1.0 = 일곱 지역**(성소 · 떠난 마을 · 정원 · 갱도 + Stage 5 「울림이 머무는 곳」 150m · Stage 6 「뿌리의 안쪽」 190m · Stage 7 「마지막 자리」),
   잡몹 6 → 14 · 생명체 1 → 3 · 문지기 4 → 7 · 필드 보스 1 → 6 · 엘리트 성질 3 → 5 — 이름은 모두 가칭(계획 2 · 3절).
2. **차례(권함)**: v0.10.0 디테일링(+ K 여섯) → v0.11.0 "넓어진 길"(옛 지역에 잡몹 넷 · 필드 보스 셋 · 엘리트 성질 둘) → v0.12.0 Stage 5 →
   v0.13.0 Stage 6 → v0.14.0 엔딩 설문 → Stage 7 → v1.0.0 다듬기 · 판매 준비. 넓히기가 먼저인 까닭: 지도를 새로 짓지 않아 가장 싸게
   매 판이 두꺼워지고, 필드 보스 틀(0270 D)을 다듬어 두면 뒤가 싸진다.
3. **한 지역 = 한 마일스톤**, 넷째 지역(0208 → 0212 → 0216)과 같은 여섯 걸음 — 생김새는 그림 컨셉을 사장이 본 뒤(0157).
4. **판의 길이**는 물음(159-3) — 권하는 안은 깬 지역 사이를 뿌리 굴로 건너뛸 수 있게.
5. **158의 답을 옮겼다**: README · saga의 상태(뿌리의 개발자 답 · 떠난 마을 = CANON, 방랑자 · 엔딩 = OPEN), 고른 K 여섯은 v0.10.0에,
   nail 2장 대본 E-1에 N2(nail `release/v1.1` `6d86240`, 문서만).

## 하지 않은 것
- 지역 · 적 · 보스를 만들지 않았다. 마일스톤 차례는 사장이 정한다.
- 엔딩 · 방랑자의 답을 정하지 않았다 — Stage 7 마일스톤의 첫 설문.

## 출처
- 이 레포: `stage/`(지역 표 · `depth_m`), `species.rs`, `enemy::Affix`, 결정 0157 · 0208 · 0212 · 0216 · 0234(Meshy 크레딧 261) · 0270 D, `docs/lore/`.
- KB: `concepts/action-roguelite-for-solo-dev.md`(장기 프로젝트의 단계 — 콘텐츠는 마지막) · `roguelite-replay-axes.md`(옆으로 넓히기) ·
  `roguelite-room-variety.md` · `mob-damage-and-guarded-fronts.md` · `enemy-attack-rhythm.md` · `boss-second-phase.md`.
- 바깥(2차 출처, 방향의 잣대로만): Hades 첫 판의 보스 가짓수 비평과 Hades II 앞서 해 보기의 규모 — https://gamesradar.com/games/hades/hades-2-already-has-more-environments-foes-and-fully-voiced-characters-in-early-access-than-the-full-version-of-the-first-game ·
  https://pcgamer.com/games/action/hades-2s-surprise-early-access-release-already-has-more-stuff-in-it-than-the-first-game ·
  앞서 해 보기 중 지역을 하나씩 더한 갱신 — https://pcgamer.com/the-big-bad-update-for-hades-adds-a-new-biome-and-new-story-events ·
  상태 이상으로 싸게 가짓수를 늘리기(GDC 클립 요약) — https://gamedev.net/news/5264/
