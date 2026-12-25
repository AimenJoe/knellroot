# Meshy 원본 — Knellroot

**AI 생성**: Meshy(meshy.ai) Image to 3D, 무료 플랜 → **CC BY 4.0**(출처 표기 필요, 상업 사용 가능 — https://www.meshy.ai/pricing, 2026-11-04 확인).
입력 그림은 Gemini(나노바나나) 원본 `../ai/knellroot/wanderer_v1_*.png`.

| 파일 | 받은 날 | 무엇 |
|---|---|---|
| `raccoon_v1.glb` | 2026-11-04 | 방랑자 v1(Meshy 이름 "Cozy Bell Raccoon"), 삼각형 101,304 · 2048 텍스처 셋 |
| `raccoon_v1_low.glb`(+ `_tex.png`) | 2026-11-04 | 위를 `meshy_convert.py ... 1.4 2800 512`로 줄인 것(0153 — 그전 1900·256: 꼬리 줄무늬·눈이 뭉개졌다) — `wanderer.py`가 읽는다(0038) |
| `warden_v2.glb` | 2026-11-05 | 문지기 v2(Meshy 이름 "Sleepy Stone Guardian", 사장이 Image to 3D로 받음 — 입력 `../ai/knellroot/warden_v2_front.png`), 삼각형 318,304 · 텍스처 셋(base color 포함). 무료 플랜(iOS 앱, Meshy 7.1, 텍스처 포함으로 받음) → CC BY 4.0 |
| `warden_v2_low.glb`(+ `_tex.png`) | 2026-11-05 | 위를 `meshy_convert.py ... 3.2 2200 256`으로 줄인 것(정점 2,192·삼각형 1,987) — `gatekeeper.py`가 읽는다. 31만 삼각형이라 변환에 30분 걸렸다 |
| `husk_v2.glb` | 2026-11-05 | 잔재 v2(Meshy 이름 "Crystal Gloom Bear", 사장이 웹에서 Meshy 6 Lite Image to 3D — 입력 `../ai/knellroot/husk_v1_front.png`), 삼각형 91,586 · 텍스처 셋. 무료 → CC BY 4.0 |
| `husk_v2_low.glb`(+ `_tex.png`) | 2026-11-05 | 위를 `meshy_convert.py ... 1.5 700 128`로 줄인 것(정점 656·삼각형 554, 3분) — `root_husk.py`가 읽는다 |
| `thorn_v2.glb` | 2026-11-05 | 가시짐승 v2(Meshy 이름 "Crystalback Piglet", 사장이 웹 Meshy 6 Lite — 입력 Gemini v2 그림), 삼각형 98,462 · 텍스처 셋. 무료 → CC BY 4.0 |
| `thorn_v2_low.glb`(+ `_tex.png`) | 2026-11-05 | 위를 `meshy_convert.py ... 1.3 700 128`로 줄인 것(정점 682·삼각형 614) — `thorn_beast.py`가 읽는다 |
| `shellback_v1.glb` | 2026-11-09 | 등딱지짐승 v1(Meshy 이름 "Crystalback Turtle", 사장이 Image to 3D — 입력 Gemini 그림 `../ai/knellroot/shellback_v2_*.png`, 프롬프트 `docs/art/gemini-prompts-0132.md`), 삼각형 196,104 · 텍스처 셋. 무료 → CC BY 4.0 |
| `shellback_v1_low.glb`(+ `_tex.png`) | 2026-11-09 | 위를 `meshy_convert.py ... 1.2 700 128`로 줄인 것(정점 642·삼각형 614, 15분) — `shellback.py`가 읽는다 |
| `pod_v1.glb` | 2026-11-09 | 꼬투리 v1(Meshy 이름 "Sproutback Frog", 사장이 Image to 3D — 입력 `../ai/knellroot/pod_v1_front.png`), 삼각형 169,354 · 텍스처 셋. 무료 → CC BY 4.0 |
| `pod_v1_low.glb`(+ `_tex.png`) | 2026-11-09 | 위를 `meshy_convert.py ... 0.9 700 128`로 줄인 것(정점 655·삼각형 564, 8분) — `pod.py`가 읽는다(꼬투리 부위는 텍스처 색으로 가른다) |
| `bellkeeper_v1.glb` | 2026-11-09 | 깨진 종지기 v1(Meshy 이름 "Hollow Lantern Bellringer", 사장이 Image to 3D — 입력 `../ai/knellroot/bellkeeper_v1_front.png`), 삼각형 164,932 · 텍스처 셋. 무료 → CC BY 4.0. 종은 왼손 앞에 놓였다 |
| `bellkeeper_v1_low.glb`(+ `_tex.png`) | 2026-11-09 | 위를 `meshy_convert.py ... 3.0 1500 256`으로 줄인 것(정점 1,498·삼각형 1,318, 7분) — `bellkeeper.py`가 읽는다(종·핵·눈은 텍스처 색으로 가른다) |
| `hearth_v1.glb` | 2026-11-09 | 불 지키는 주민 v1(Meshy 이름 "Little Apron Bandit", 사장이 Image to 3D — 입력 `../ai/knellroot/hearth_v1_front.png`), 텍스처 셋. 무료 → CC BY 4.0. Meshy가 짧은 꼬리를 더했다 |
| `hearth_v1_low.glb`(+ `_tex.png`) | 2026-11-09 | 위를 `meshy_convert.py ... 1.3 700 128`로 줄인 것(정점 612·삼각형 582, 5분) — `res_hearth.py`가 읽는다 |
| `water_v1.glb` | 2026-11-09 | 물 모으는 주민 v1(Meshy 이름 "Sleepy Blue Mole", 사장이 Image to 3D — 입력 `../ai/knellroot/water_v1_front.png`), 텍스처 셋. 무료 → CC BY 4.0 |
| `water_v1_low.glb`(+ `_tex.png`) | 2026-11-09 | 위를 `meshy_convert.py ... 1.35 700 128`로 줄인 것(정점 700·삼각형 622, 5분) — `res_water.py`가 읽는다 |
| `cloth_v1.glb` | 2026-11-09 | 꿰매는 주민 v1(Meshy 이름 "Patchwork Lamb", 사장이 Image to 3D — 입력 `../ai/knellroot/cloth_v2_front.png`), 텍스처 셋. 무료 → CC BY 4.0 |
| `cloth_v1_low.glb`(+ `_tex.png`) | 2026-11-09 | 위를 `meshy_convert.py ... 1.35 700 128`로 줄인 것(정점 659·삼각형 523, 5분) — `res_cloth.py`가 읽는다 |
| `raccoon_v2_rig.glb` | 2026-11-14 | 방랑자 v2의 **리깅·동작**: 사장이 Meshy Pro로 받은 GLB 넷(`…_animated_mixamo_All_animation.glb` 둘 + `…_2.glb`, 각 14~16 MB, 뼈 58 · 동작 13·20·20 + 2026-11-15 대기 `…_Idle_02.glb`)을 `meshy_rig.py`로 합친 것 — 줄인 스킨 몸(정점 2,814 · 텍스처 512) + 뼈 + 쓸 동작(2026-11-15 0196: 줍기 `Collect_Object`·활쏘기 `Archery_Shot`, 0197: 뒤로 뛰기 `Back_Jump`, 0198: 넷째 파일 `…_All_animation_3.glb`의 잽 둘·어퍼컷·앞차기·막기·마법 시전·싸움 뒷걸음 일곱, 0199: 모아 베기 `Charged_Slash`·방패 밀기 `Shield_Push_Left`, 0206: 도끼 내려찍기 `Charged_Axe_Chop`·올려 베기 `Charged_Upward_Slash`를 더함 — 동작 49 — 셋째 묶음 이름 없는 것은 `M01`~`M18`). 원본 셋은 레포에 넣지 않는다(사장의 Meshy 계정). `wanderer_skin.py`가 읽는다(0193) |

게임에 넣을 때: `blender -b -P tools/art/blender/meshy_convert.py -- <원본> <출력> 1.4 2300 256`(줄이기 + 새 UV + 색 굽기).
배포에 쓰면 `assets/LICENSES.md`에 "Meshy로 만든 모델(AI), CC BY 4.0"을 적는다.
| `raccoon_v3.glb`(+ `_low.glb`·`_low_tex.png`) | 2026-11-19 | 방랑자 v3(0247): 그림 `../ai/knellroot/wanderer_v3a_front.png`(나노바나나 pro) → Meshy Image to 3D **7.1**(`latest`, 30 크레딧, 리메시 3만 삼각형·빛 지움). `_low`는 `meshy_convert.py … 1.4 2800 512` |
| `raccoon_v3_rig.glb` | 2026-11-19 | 위에 Meshy Rigging API(`tools/art/meshy_rigging.py`, 템플릿 mixamo + 손가락, 5 크레딧) — 뼈 65(`mixamorig:*` 몸통 + 두건·망토·꼬리 `Bone_0xx`). 동작은 v2의 49개를 옮겨 쓴다(0247) |
| `raccoon_v3_rig_walking.glb`·`_running.glb`·`raccoon_v3_{front,left,back,right}.png` | 2026-11-19 | 리깅 작업이 함께 준 기본 걷기·달리기(게임은 v2 동작을 쓴다 — 견줄 원본) · Image to 3D의 네 방향 미리보기 |
| `raccoon_v3_rig_anim.glb` | 2026-11-19 | 게임이 쓰는 v3 몸(0247): `blender -b -P tools/art/blender/meshy_rig.py -- raccoon_v3_rig_anim.glb raccoon_v3_rig.glb --retarget raccoon_v2_rig.glb --target 2850` — 줄인 몸(glTF 정점 2,825·텍스처 512) + v2 동작 49개를 뼈 이름(`mixamorig:*` 29개)으로 옮겨 담음. 0 크레딧 |
| `raccoon_v3_moves.glb` | 2026-11-27 | 0283: Meshy API로 새로 받은 동작 아홉(뼈대만, 몸 없음) — `T_withdraw` · `T_plunge` · `T_boomerang` · `T_greatsword` · `T_spear` · `T_daggers` · `T_sickle` · `T_staff_cast`(Text to Motion prime) + `mage_soell_cast_7`(라이브러리 136). 리깅 작업 `01a21c41-0fe0-7694-966f-251862a77283`(v2 몸 원본 — v3 몸은 리깅이 실패했다, 5 크레딧) 위에 `tools/art/meshy_animation.py`로 받아 `blender -b -P tools/art/blender/meshy_moves.py -- raccoon_v3_moves.glb raccoon_v3_rig.glb <받은.glb>=retarget_clip:T_withdraw …`로 v3 뼈대에 옮김. 받은 GLB(각 12~14 MB)는 넣지 않는다 — 작업 번호 · 크레딧은 0283. 유료 플랜(API) 결과물 — 조건은 사장 확인 |
| `raccoon_v3_moves2.glb` | 2026-11-27 | 0285: Meshy API로 두 번째로 받은 동작 넷(뼈대만, 몸 없음, Text to Motion prime) — `T_spear_lunge`(창: 당겨 버티다 내질러 찌르기) · `T_dagger_lunge`(두 단검: 당겼다 내디디며 내지르기) · `T_greatsword_chop`(대검: 올려 베기 · 머리 위로 들어 내려찍기) · `T_scythe_dash`(낫: 내디디며 걸어 베기). 0283과 같은 리깅 작업 위에 받아 `meshy_moves.py`로 v3 뼈대에 옮김(먼저 받은 `raccoon_v3_moves.glb`는 그대로 — `wanderer_skin.py`가 둘 다 읽는다). 작업 번호 · 크레딧은 0285. 유료 플랜(API) 결과물 — 조건은 사장 확인 |
| `raccoon_v3_moves3.glb` | 2026-11-27 | 0286: Meshy API 동작 라이브러리에서 받은 몽크(맨손)의 동작 다섯(뼈대만, 몸 없음) — `Boxing_Guard_Prep_Straight_Punch`(210 — 손바닥 치기) · `Punch_Combo_1`(200 — 할퀴기) · `Rising_Flying_Kick`(422 — 날아 차기) · `Sweeping_Kick`(217 — 쓸어 차기) · `Punch_Combo_5`(205 — 천 개의 손바닥). 0283과 같은 리깅 작업 위에 한 번에 입혀(작업 `01a21e14-f218-71c4-bb97-b8fd841ab7ea`, 15 크레딧) `meshy_moves.py`로 v3 뼈대에 옮김(먼저 받은 둘은 그대로). 유료 플랜(API) 결과물 — 조건은 사장 확인 |
| `sporecap_v1.glb` | 2026-12-08 | 0348 포자 버섯: Meshy 6 Image to 3D API(작업 `01a25794-4baf-7021-95ce-3803179089b6`, 30 크레딧 — 입력 `../ai/knellroot/sporecap_v1_front.png`). 유료 플랜(API) 결과물 → 표기 유지 |
| `sporecap_v1_low.glb`(+ `_tex.png`) | 2026-12-08 | 위를 `meshy_convert.py ... 0.9 700 128`로 줄인 것 — `sporecap.py`가 읽는다 |
| `lampbearer_v1.glb` | 2026-12-08 | 0348 등잔 진 잔재: Meshy 6 Image to 3D API(작업 `01a25796-a744-7371-8ba0-ff1c3dd0445c`, 30 크레딧 — 입력 `../ai/knellroot/lampbearer_v1_front.png`) |
| `lampbearer_v1_low.glb`(+ `_tex.png`) | 2026-12-08 | 위를 `meshy_convert.py ... 1.9 1700 128`로 줄인 것(900 · 1300은 지게가 몸을 먹어 몸통이 깨졌다) — `lampbearer.py`가 읽는다 |
| `shrouded_v1.glb` | 2026-12-08 | 0348 천 쓴 것: Meshy 6 Image to 3D API(작업 `01a2579f-aac9-771d-a76b-47bebc212f07`, 30 크레딧 — 입력 `../ai/knellroot/shrouded_v1_front.png`) |
| `shrouded_v1_low.glb`(+ `_tex.png`) | 2026-12-08 | 위를 `meshy_convert.py ... 1.6 800 128`로 줄인 것 — `shrouded.py`가 **천만** 골라 잔재의 몸(`root_husk_v*_low.glb`) 위에 씌운다 |
| `hermit_v1.glb`(+ 네 방향 미리 보기 `hermit_v1_{front,right,back,left}.png`) | 2026-12-09 | 0349 집 진 집게: Meshy API v2 Image to 3D(메시 `meshy-t2` · 텍스처 `meshy-n1`, 삼각형 4,000, 작업 `01a258e3-ab5e-77d8-b671-fa6d438e30ad`, 15 크레딧 — 입력 `../ai/knellroot/hermit_v1_front.png`). 유료 플랜(API) 결과물 → 표기 유지 |
| `hermit_v1_low.glb`(+ `_tex.png`) | 2026-12-09 | 위를 `meshy_convert.py ... 2.6 4300 256`으로 줄인 것(삼각형 3,569 — 부위가 떨어진 덩이 93개로 와서 거의 그대로 남는다) — `hermit.py`가 덩이째 부위로 나눈다 |
| `seedroller_v1.glb`(+ 네 방향 미리 보기 `seedroller_v1_{front,right,back,left}.png`) | 2026-12-09 | 0351 씨앗 굴리기의 몸: Meshy API v2 Image to 3D(메시 `meshy-t2` · 텍스처 `meshy-n1`, 삼각형 3,000, 작업 `01a258e3-ab43-74d8-b60f-db886c12f034`, 15 크레딧 — 입력 `../ai/knellroot/seedroller_v1_front.png`). 유료 플랜(API) 결과물 → 표기 유지 |
| `seedroller_v1_low.glb`(+ `_tex.png`) | 2026-12-09 | 위를 `meshy_convert.py ... 1.7 3400 256`으로 줄인 것(삼각형 3,190 — 받은 그대로: 부위가 떨어진 덩어리 36개) — `seedroller.py`가 덩어리째 부위로 나눈다 |
| `seedball_v1.glb`(+ 네 방향 미리 보기 `seedball_v1_{front,right,back,left}.png`) | 2026-12-09 | 0351 씨앗 공: Meshy API v2 Image to 3D(메시 `meshy-t2.5` · 텍스처 `meshy-n1`, 삼각형 600, 작업 `01a258e3-aadf-77b6-b1a0-6751a75088dc`, 15 크레딧 — 입력 `../ai/knellroot/seedball_v1_front.png`). 유료 플랜(API) 결과물 → 표기 유지 |
| `seedball_v1_low.glb`(+ `_tex.png`) | 2026-12-09 | 위를 `meshy_convert.py ... 2.2 700 256`으로 줄인 것(삼각형 628 — 받은 그대로, 한 덩어리) — `seedball.py`가 읽는다 |
| `eel_v1.glb`(+ 네 방향 미리 보기 `eel_v1_{front,right,back,left}.png`) | 2026-12-09 | 0352 고인 물의 뱀장어: Meshy API v2 Image to 3D(메시 `meshy-t2.5` · 텍스처 `meshy-n1`, 삼각형 3,000, 작업 `01a258e3-ab6d-7061-ad55-643a6c069815`, 15 크레딧 — 입력 `../ai/knellroot/eel_v1_front.png`). 유료 플랜(API) 결과물 → 표기 유지 |
| `eel_v1_low.glb`(+ `_tex.png`) | 2026-12-09 | 위를 `meshy_convert.py ... 1.6 3000 256`으로 구운 것(삼각형 3,046 — 줄이지 않고 받은 그대로, 한 덩어리) — `eel.py`가 머리 · 굽이 · 꼬리로 잘라 다시 세운다 |
| `ropeholder_v1.glb`(+ 네 방향 미리 보기 `ropeholder_v1_{front,right,back,left}.png`) | 2026-12-14 | 0385 줄을 쥔 몸(울림이 머무는 곳의 문지기): Meshy API v2 Image to 3D(메시 `meshy-t2` · 텍스처 `meshy-n1`, 삼각형 3,500, 작업 `01a27493-712a-75c5-8356-22e87fbf2790`, 15 크레딧 — 입력 `../ai/knellroot/ropeholder_v1_front.png`). 유료 플랜(API) 결과물 → 표기 유지 |
| `ropeholder_v1_low.glb`(+ `_tex.png`) | 2026-12-14 | 위를 `meshy_convert.py ... 3.0 4200 256`으로 구운 것(삼각형 3,790 — 줄이지 않고 받은 그대로) — `ropeholder.py`가 덩어리와 자리로 부위를 나눈다 |
| `snail_v1.glb`(+ 네 방향 미리 보기 `snail_v1_{front,right,back,left}.png`) | 2026-12-14 | 0385 소리 삼키는 달팽이(필드 보스): Meshy API v2 Image to 3D(메시 `meshy-t2` · 텍스처 `meshy-n1`, 삼각형 3,500, 작업 `01a27493-7122-776f-94dc-db9a7adc9859`, 15 크레딧 — 입력 `../ai/knellroot/snail_v1_front.png`). 유료 플랜(API) 결과물 → 표기 유지 |
| `snail_v1_low.glb`(+ `_tex.png`) | 2026-12-14 | 위를 `meshy_convert.py ... 1.8 4200 256`으로 구운 것(삼각형 3,665 — 받은 그대로: 부위가 떨어진 덩어리 열둘) — `snail.py`가 덩어리째 부위로 나눈다 |
| `tremor_v1.glb` | 2026-12-14 | 0385 떨림벌레: 사장이 Meshy 웹 **Agent**로 만들어 올린 저폴리 메시(Meshy 이름 "Bell Pillbug Low Poly", 삼각형 1,458 · 텍스처 하나 — 입력 `../ai/knellroot/tremor_v1_front.png`). 유료 크레딧(사장 확인) → 유료 플랜 결과물, 표기 유지 |
| `tremor_v1_low.glb`(+ `_tex.png`) | 2026-12-14 | 위를 `meshy_convert.py ... 0.6 1500 256`으로 구운 것(삼각형 1,458 — 받은 그대로) — `tremor.py`가 덩어리 · 빛깔 · 높이로 부위를 나눈다 |
| `hanger_v1.glb` | 2026-12-14 | 0385 줄 매달이: 사장이 Meshy 웹 **Agent**로 만들어 올린 저폴리 메시(Meshy 이름 "Low Poly Slow Loris", 삼각형 1,391 · 텍스처 하나 — 입력 `../ai/knellroot/hanger_v1_front.png`). 유료 크레딧(사장 확인) → 유료 플랜 결과물, 표기 유지 |
| `hanger_v1_low.glb`(+ `_tex.png`) | 2026-12-14 | 위를 `meshy_convert.py ... 1.5 1600 256`으로 구운 것(삼각형 1,391 — 받은 그대로) — `hanger.py`가 덩어리 · 높이 · 옆으로 부위를 나눈다 |
| `grasp_v1.glb`(+ 네 방향 미리 보기 `grasp_v1_{front,right,back,left}.png`) | 2026-12-15 | 0387 쥔 것(뿌리의 안쪽의 문지기): Meshy API v2 Image to 3D(메시 `meshy-t2` · 텍스처 `meshy-n1`, 삼각형 3,500, 작업 `01a2787e-7d9b-72ee-bb92-b0667c4b086e`, 15 크레딧 — 입력 `../ai/knellroot/grasp_v1_front.png`). 유료 플랜(API) 결과물 → 표기 유지 |
| `grasp_v1_low.glb`(+ `_tex.png`) | 2026-12-15 | 위를 `meshy_convert.py ... 3.0 4200 256`으로 구운 것(삼각형 3,832 — 줄이지 않고 받은 그대로: 큰 덩어리 하나 + 마디의 잔가지) — `grasp.py`가 자리로 손바닥 · 손가락을 가르고 여섯째 손가락을 버린다 |
| `borer_v1.glb`(+ 네 방향 미리 보기 `borer_v1_{front,right,back,left}.png`) | 2026-12-15 | 0387 뿌리 뜯는 굴벌레(필드 보스): Meshy API v2 Image to 3D(메시 `meshy-t2` · 텍스처 `meshy-n1`, 삼각형 3,500, 작업 `01a2787e-7d30-77b0-b01a-32a7dc271045`, 15 크레딧 — 입력 `../ai/knellroot/borer_v1_front.png`). 유료 플랜(API) 결과물 → 표기 유지 |
| `borer_v1_low.glb`(+ `_tex.png`) | 2026-12-15 | 위를 `meshy_convert.py ... 1.7 4200 256`으로 구운 것(삼각형 3,619 — 받은 그대로: 부위가 떨어진 덩어리 스물여덟) — `borer.py`가 덩어리째 부위로 나눈다 |
| `knot_v1.glb`(+ 네 방향 미리 보기 `knot_v1_{front,right,back,left}.png`) | 2026-12-16 | 0389 다시 맺힌 매듭(빈 자리의 문지기): Meshy API v2 Image to 3D(메시 `meshy-t2` · 텍스처 `meshy-n1`, 삼각형 3,500, 작업 `01a27cb4-a2ce-713d-a4d9-85a258c72b3d`, 15 크레딧 — 입력 `../ai/knellroot/knot_v1_front.png`). 유료 플랜(API) 결과물 → 표기 유지 |
| `knot_v1_low.glb`(+ `_tex.png`) | 2026-12-16 | 위를 `meshy_convert.py ... 2.7 4200 256`으로 구운 것(삼각형 3,786 — 받은 그대로: 덩어리 스물하나) — `knot.py`가 덩어리 · 높이 · 빛깔로 부위를 나눈다 |
| `moth_v1.glb`(+ 네 방향 미리 보기 `moth_v1_{front,right,back,left}.png`) | 2026-12-16 | 0389 실 먹는 좀벌레(필드 보스): Meshy API v2 Image to 3D(메시 `meshy-t2` · 텍스처 `meshy-n1`, 삼각형 3,500, 작업 `01a27cb4-a2bb-7389-b036-6146f42833b0`, 15 크레딧 — 입력 `../ai/knellroot/moth_v1_front.png`). 유료 플랜(API) 결과물 → 표기 유지 |
| `moth_v1_low.glb`(+ `_tex.png`) | 2026-12-16 | 위를 `meshy_convert.py ... 1.4 4200 256`으로 구운 것(삼각형 3,528 — 받은 그대로: 덩어리 마흔둘) — `moth.py`가 덩어리째 · 자리로 부위를 나눈다 |
| `dust_husk_v1.glb` | 2026-12-22 | 0391 먼지 잔재: Meshy API v2 Image to 3D(메시 `meshy-t2` · 텍스처 `meshy-n1`, 삼각형 1,450, 작업 `01a29c31-f845-72d8-8b91-bfebc4fa16fb`, 15 크레딧 — 입력 `../ai/knellroot/dust_husk_v1_front.png`). 유료 플랜(API) 결과물 → 표기 유지 |
| `dust_husk_v1_low.glb`(+ `_tex.png`) | 2026-12-22 | 위를 `meshy_convert.py ... 1.5 1500 256`으로 구운 것(삼각형 1,460) — `dust_husk.py`가 부위를 나눈다 |
| `root_weevil_v1.glb` | 2026-12-22 | 0391 물 찾는 뿌리벌레: Meshy API v2 Image to 3D(메시 `meshy-t2` · 텍스처 `meshy-n1`, 삼각형 1,450, 작업 `01a29c31-f828-737d-814c-2f16bc44ae4c`, 15 크레딧 — 입력 `../ai/knellroot/root_weevil_v1_front.png`). 유료 플랜(API) 결과물 → 표기 유지 |
| `root_weevil_v1_low.glb`(+ `_tex.png`) | 2026-12-22 | 위를 `meshy_convert.py ... 1.1 1500 256`으로 구운 것(삼각형 1,392) — `root_weevil.py`가 부위를 나눈다 |
| `water_bearer_v1.glb` | 2026-12-22 | 0391 물 나르는 작은 것: Meshy API v2 Image to 3D(메시 `meshy-t2` · 텍스처 `meshy-n1`, 삼각형 1,450, 작업 `01a29c31-f766-73e9-8c90-236d511d8cb8`, 15 크레딧 — 입력 `../ai/knellroot/water_bearer_v1_front.png`). 유료 플랜(API) 결과물 → 표기 유지 |
| `water_bearer_v1_low.glb`(+ `_tex.png`) | 2026-12-22 | 위를 `meshy_convert.py ... 0.5 1500 256`으로 구운 것(삼각형 1,602) — `water_bearer.py`가 부위를 나눈다 |
| `wellkeeper_v1.glb` | 2026-12-22 | 0391 마른 우물지기: Meshy API v2 Image to 3D(메시 `meshy-t2` · 텍스처 `meshy-n1`, 작업 `01a29c6e-5095-7661-9a9e-29c161ba155a`, 15 크레딧 — 입력 `../ai/knellroot/wellkeeper_v1_b_front.png`). 유료 플랜(API) 결과물 → 표기 유지 |
| `wellkeeper_v1_low.glb`(+ `_tex.png`) | 2026-12-22 | 위를 `meshy_convert.py ... 3.0 3800 256`으로 구운 것(삼각형 3,323 — 게임 모델은 양동이에 든 것 60을 더해 3,383) — `wellkeeper.py`가 부위를 나눈다 |
| `sap_beetle_v1.glb` | 2026-12-22 | 0391 수액 찾는 사슴벌레: Meshy API v2 Image to 3D(메시 `meshy-t2` · 텍스처 `meshy-n1`, 작업 `01a29c6e-5084-74ce-b3fd-fcbe457699d6`, 15 크레딧 — 입력 `../ai/knellroot/sap_beetle_v1_front.png`). 유료 플랜(API) 결과물 → 표기 유지 |
| `sap_beetle_v1_low.glb`(+ `_tex.png`) | 2026-12-22 | 위를 `meshy_convert.py ... 2.6 3800 256`으로 구운 것(삼각형 3,760) — `sap_beetle.py`가 부위를 나눈다 |
| `holdfast_v1.glb`(+ 네 방향 미리 보기 `holdfast_v1_{front,right,back,left}.png`) | 2026-12-23 | 0393 놓지 못한 실(뿌리 아래의 문지기 — 안 B): Meshy API v2 Image to 3D(메시 `meshy-t2` · 텍스처 `meshy-n1`, 삼각형 3,500, 작업 `01a2a2fc-0940-7643-b84b-a87dae473dab`, 15 크레딧 — 입력 `../ai/knellroot/holdfast_v1_b_front.png`). 유료 플랜(API) 결과물 → 표기 유지 |
| `holdfast_v1_low.glb`(+ `_tex.png`) | 2026-12-23 | 위를 `meshy_convert.py ... 2.8 4200 256`으로 구운 것(삼각형 3,758 — 받은 그대로: 덩어리 마흔다섯) — `holdfast.py`가 머리 · 감긴 몸만 쓰고 기둥 · 다리 넷 · 눈썹 덩이는 버린다(삼각형 1,712). 두 팔 · 감은 눈 · 호박빛은 스크립트가 짓는다 |
| `holdfast_knot_v1.glb`(+ 네 방향 미리 보기 `holdfast_knot_v1_{front,right,back,left}.png`) | 2026-12-23 | 0393 바닥을 쥔 마디: Meshy API v2 Image to 3D(메시 `meshy-t2` · 텍스처 `meshy-n1`, 삼각형 1,500, 작업 `01a2a2fc-6be3-7035-b9d6-b59dff55c5a0`, 15 크레딧 — 입력 `../ai/knellroot/holdfast_knot_v1_front.png`). 유료 플랜(API) 결과물 → 표기 유지 |
| `holdfast_knot_v1_low.glb`(+ `_tex.png`) | 2026-12-23 | 위를 `meshy_convert.py ... 1.0 2000 256`으로 구운 것(삼각형 1,618 — 받은 그대로: 덩어리 열셋) — `holdfast_knot.py`가 덩어리째 덩어리 · 손가락 셋으로 나누고 빛깔을 몸의 보라로 맞춘다 |
