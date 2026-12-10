# 0353 — 필드 보스 셋의 제 몸: 집 진 집게 · 씨앗 굴리기(+ 씨앗 공) · 고인 물의 뱀장어(v0.11 "넓어진 길")

- 날짜: 2026-12-09
- 상태: **몸을 짓고 게임에 이었다**(Meshy 메시 넷 → 부위 · 뼈 · 동작 → 종 표 · 렌더) — 판정 전(생김새 설문 172 · 173은 사장이 해 본 뒤 답한다)
- 갈래: `release/v0.10`
- 바탕: 0343(`docs/design/milestones/v0-11-newcomers.md` — 그림 컨셉) · 0349(집게의 규칙) · 0351(씨앗 굴리기의 규칙) ·
  0352(뱀장어의 규칙) · 0350(Meshy API v2 — 저폴리 전용 모델) · 0348(잡몹 셋의 몸) · 0157(보스의 생김새는 사장 확인 뒤)
- 사장(2026-12-09): "공을 떼서 만들면 총 크레딧 얼마나 사용해야 할까? 지금 가지고 있는걸로 가능하다면, 진행해. 뱀장어까지 만들면 내가
  테스트 해보고 설문 응답할께."

## 왜
보스 셋은 규칙을 먼저 세우느라 **빌린 몸**(이끼 덮인 문지기 · 1.75배 키운 등딱지짐승 · 가시짐승)과 코드 도형(각진 공 · 물 위의 굽이)으로
서 있었다. 0157은 "보스의 생김새는 사장이 본 뒤에 메시"인데, 사장이 그림 컨셉을 본 자리에서 **메시까지 먼저 받아 게임에서 해 보고 답하겠다**고
했다 — 그래서 설문(172 · 173)의 답보다 메시가 먼저다. 답이 "다시"면 그 몸만 다시 받는다(한 몸 15 크레딧).

씨앗 굴리기의 그림은 쇠똥구리의 몸만 그렸다(등딱지가 씨앗 닮은 몸) — 규칙(0351)의 공은 **따로 체력을 가진 부위**라 처음부터 다른 것이다.
그래서 공은 그림 한 장(나노바나나)과 메시 하나를 따로 받았다.

## 쓴 크레딧(Meshy — `python3 tools/art/meshy_api.py balance`로 앞뒤를 읽었다)

| 무엇 | 모델 | 크레딧 |
|---|---|---|
| 씨앗 공의 그림(`seedball_v1_front.png`) | `nano-banana-2`(Image to Image) | 6 |
| 집 진 집게의 메시(삼각형 4,000) | `meshy-t2` + `meshy-n1` | 15 |
| 씨앗 굴리기의 몸(3,000) | `meshy-t2` + `meshy-n1` | 15 |
| 씨앗 공(600) | `meshy-t2.5` + `meshy-n1` | 15 |
| 고인 물의 뱀장어(3,000) | `meshy-t2.5` + `meshy-n1` | 15 |
| **합** | | **66**(122 → **56**) |

작업 번호는 `tools/art/sources/meshy/README.md`에. 공의 그림 프롬프트는 이 글 끝에.

## 지은 것

| 종 | 모델 | 정점(예산) | 부위(뼈) | 동작 |
|---|---|---|---|---|
| 집 진 집게 | `hermit.glb` | 4,344(4,500) | `crab`(몸 · 눈 `glow_eye` · 집게발 둘 · 다리 여섯) · `house`(`glow_window`) · `roof_off`(지붕 반쪽) · `roots` | `idle` · `walk` · `slam` · `throw` · `shell` · `spin` · `rise` · `hurt` · `wake` |
| 씨앗 굴리기 | `seedroller.glb` | 2,917(3,500) | `shell`(`glow_crack` · `sprouts` · `roots`) · `head`(`glow_eyes`) · 다리 여섯 | `idle` · `walk` · `charge_windup` · `charge` · `slam` · `recover` · `hurt` · `spill` · `wake` |
| 씨앗 공 | `seedball.glb` | 687(800) | `ball_geo`(가운데가 원점 · 반지름 1.1 m) · `crack_geo`(금 세 줄) | 없다(렌더가 굴린다) |
| 고인 물의 뱀장어 | `eel.glb` | 3,483(3,500) | `head`(`glow_eye` · 입 안) · `jaw` · `hump_a`(`glow_crack`) · `hump_b` · `tail` | `idle` · `walk` · `wake` · `rise` · `sink` · `slam` · `attack` · `plant` · `recover` · `hurt` |

견줄 수: 고요한 사슴 8,800 · 문지기 2,600. 넷 다 텍스처 한 장(256 px) · 재질 하나 — 다른 몸과 같은 그리기 길이고, 판에 하나뿐이다.

- **저폴리 전용 모델은 부위가 떨어진 덩이(섬)로 온다**(0350에서 본 그대로): 집게 93덩이 · 씨앗 굴리기 36덩이. 색 문턱 없이 덩이째 뼈에
  붙였다 — 줄이기(decimate)를 거의 하지 않아 얇은 다리 · 집게발이 몸에 먹히지 않았다.
- **뱀장어는 한 덩어리로 왔다**(물 위의 머리 · 굽이 · 꼬리가 그림에서 이어져 있다): 머리 · 턱 · 굽이 · 꼬리로 잘라 다시 세웠다. 굽이 둘은
  같은 반쪽을 세워 거울로 이은 것이다. 굽이는 **둘**이다(규칙의 수 `EEL_HUMPS`는 물 밑 자리를 말하는 코드 도형의 것).
- 동작은 모두 스크립트(`tools/art/blender/<이름>.py` — 리깅 · 동작 API는 쓰지 않았다: 단단한 부위의 몸이라 뼈에 붙이는 쪽이 싸고 고치기 쉽다).

## 게임에 이은 것
- 종 표: `HERMIT.model = "hermit"` · `ROLLER.model = "seedroller"` · `EEL.model = "eel"`.
- **집게**: 집째 돌기(`Atk::Smash`)는 제 동작 `spin`(후보의 맨 앞 — 다른 몸의 `attack`은 그대로), 숨기는 `shell`(2.5초에 다 숨고 버틴다),
  집째 돈 뒤의 쉼은 `rise`를 처음부터(내려앉은 집에서 다시 일어선다 — 쉼의 길이에 맞춘다, `Enemy::recover_dur`). **2단계에는 지붕 반쪽
  `roof_off`를 감춘다**(조각을 셋씩 던지는 까닭이 몸에 보인다). 숨은 모습을 따로 그리지 않는다 — 동작의 자세가 그것이다.
- **씨앗 굴리기**: 빌린 몸의 배율 `SEED_BODY_SCALE`을 지웠다(제 몸은 제 크기 — 길이 1.8 m). 공 뒤로 물리는 거리 `SEED_BODY_BACK` 0.9 → 1.3
  (머리가 공에 묻히지 않게 — 그림의 자리일 뿐 판정은 그대로다). 씨앗이 깨져 나동그라지는 휘청(`SEED_SPILL`)은 제 동작 `spill`을 처음부터
  끝까지(`Enemy::spilled`).
- **씨앗 공**: 코드 도형(`overlays::seed_balls`)을 걷고 `seedball.glb`를 몸 곁에 그린다(`render/actors.rs` — 구른 만큼 돌린다, 맞으면 몸과
  함께 번쩍인다). 금 `crack_geo`는 공의 체력이 60% 밑으로 닳았을 때만 보인다(체력 띠 없이 "거의 깼다"가 읽히게 — 옛 도형의 쪽마다
  어두워지던 것을 잇는다).
- **뱀장어**: 아래 "뱀장어의 그림".
- 시험: 렌더가 이름으로 찾는 부위 · 동작이 모델에 있는지(`stage_object_models_have_the_parts_the_renderer_asks_for`), 내리치는 열쇠의
  동작이 모델에 있는지(`STRIKE_KEYS` 시험), `check_glb.py`의 예산 · 동작 길이 · 부위 이름.

## 뱀장어의 그림
규칙(0352)은 머리 하나의 원이고 몸은 물 밑이다 — 그림도 그 선을 따른다.
- **잠긴 동안**(쫓는 동안 · 터로 돌아가는 동안 · 엎드려 기다리는 동안)은 몸을 그리지 않는다(`Enemy::unseen`). 수면의 물결 고리와,
  엎드려 기다리는 동안 천천히 오르내리는 등의 굽이만 코드 도형으로 남는다(`overlays::eel_backs` — 빛깔을 모델의 젖은 잿빛 보라에 맞췄다).
- **머리를 내민 동안**은 모델이다: 머리 · 굽이 둘 · 꼬리(원점이 수면 — 목 아래는 땅에 가린다). 머리 뒤에 줄 세우던 코드 굽이는 걷었다.
- **솟고 잠긴다**: 내민 첫 0.25초 동안 몸이 물 밑 2 m에서 솟고, 쉼 · 휘청의 끝 0.3초 동안 다시 잠긴다(`render/actors.rs` —
  `Enemy::aired`: 머리를 내민 뒤 지난 초, 월드가 `tick_eels`에서 센다. 그림만 읽는 칸이라 규칙 · 골든은 그대로다). 0352가 적어 둔
  "몸이 갑자기 나타나고 사라진다"를 이것으로 메웠다. 잠기는 0.3초 동안에도 머리는 맞는다(규칙은 상태로 가른다 — 그림이 조금 먼저
  내려갈 뿐이라 방랑자에게 손해는 없다).
- **엎드렸다 깨어날 때**는 모델의 `wake`(물 밑 → 머리가 솟는다)를 일어서는 만큼(`Enemy::stand`) 튼다.
- 수마다의 동작: 물기 `slam` · 꼬리 쓸기 `attack` · 물 뿜기 `plant` · 쉼 `recover` · 휘청 `hurt`(30% — 받아쳐 물가에 얹힌 머리) ·
  2단계 전환은 `rise`(잠겼다가 터지는 틱부터 솟는다 — 보스 공통의 전환 시간표 그대로).
- 모델의 굽이는 둘, 엎드린 동안의 코드 굽이는 셋(`EEL_HUMPS`)이다 — 엎드린 것은 "물에 뭔가 있다"는 신호라 수를 맞추지 않았다.

## 확인한 것 · 못 한 것
- **확인**
  - fmt · clippy 일곱 · `cargo test`(1364) · wasm 릴리스 빌드 · `check_glb.py`(45 파일, 문제 0) · 모델 시험(`stage_object_models_have_the_parts_the_renderer_asks_for`
    — 넷의 부위 · 동작 이름) · 예고 열쇠 시험(`STRIKE_KEYS`의 줄이 있는 동작을 가리킨다).
  - 고정값: 몸을 잇는 일로는 하나도 바뀌지 않았다(골든 · 시나리오 · 이펙트 · 큐 — 그림만 바꿨다. 0352의 규칙이 바꾼 줄은 0352에 적었다).
  - 헤드리스 `newcomers`(개발 마당의 세 줄 — 에러 없음)와 화면: 집게는 집을 진 게로 읽히고 숨으면 집이 내려앉는다 · 씨앗 굴리기는
    제 크기의 어두운 몸이 크림색 공 뒤에 선다(공은 산 것의 제 색 — 적의 잿빛 곱을 입히면 하얗게 날아가서 `WHITE`로 그린다) ·
    뱀장어는 마당과 **스테이지의 물 고인 방**(개발 줄 "… 갱도의 터에서") 둘 다에서 솟고 · 물고 · 쓸고 · 뿜고 · 잠기는 것을 프레임마다 봤다.
  - 개발 마당의 선: 바닥 아래로 내려간 몸(잠기는 뱀장어 · 물 밑의 굽이)의 화면 공간 선(0061)이 바닥을 뚫고 비쳤다 — 마당의 바닥이
    배치 밖(`draw_plane`)이라 법선 패스의 깊이에 없었다. 마당의 바닥 네모를 법선 패스에도 싣는다(`render/terrain.rs sandbox_floor`).
    스테이지는 지형이 배치에 있어 처음부터 가렸다(화면으로 확인).
- **보고 알게 된 것**
  - 스테이지에서는 셋 다 **잿빛으로 뜬다** — 침식된 적의 약속(0170 `enemy_tint` — "색을 잃은 것")이라 다른 적과 같다. 마당(색조 곱 없음)의
    남보라 몸이 메시의 제 색이다. 어두운 갱도의 물 위에서는 흰 몸이 잘 읽힌다 — 제 색을 더 남길지는 사장이 보고 말할 일이라 건드리지 않았다.
  - 헤드리스에서는 게임 시간이 실제 시간보다 훨씬 느리다(소프트웨어 GL의 느린 프레임 + 프레임마다의 틱 상한) — W를 1.5초 눌러도
    3 m쯤만 걸어 스테이지의 뱀장어가 "안 깨는" 것처럼 보였다(논리 시험으로는 9 m에서 깬다). 걷는 동안 프레임마다 찍으니 깨어났다 —
    왜 찍을 때 더 흐르는지는 캐지 않았다. 스테이지의 싸움은 임시 스크립트로 봤고 `newcomers`에는 넣지 않았다(마당의 줄만 돈다).
- **못 한 것**
  - 실기기의 프레임(뱀장어 3,483 · 집게 · 씨앗 굴리기 + 공 — 필드 보스는 한 번에 하나라 예산 안이지만 재지 않았다) · 숄더뷰에서의 크기와 가림.
  - 집게 2단계의 지붕 없는 집(`roof_off`) · 공의 금(`crack_geo` — 내구 60% 아래) · 공이 깨져 쏟아지는 `spill` · 집게의 `rise`가 화면에서
    제때 맞는지 — 시험은 이름과 갈래만 본다. 개발 줄 "… 2단계"로 볼 수 있다.
  - 동작의 박자를 손으로: 예고 열쇠(`STRIKE_KEYS`)는 동작의 고점 · 맞는 때를 Blender 스크립트의 키에서 옮겼다 — 몸이 닿는 순간과 판정이
    한두 프레임 어긋나는지는 해 봐야 안다.
  - 소리(귀로 판정하는 것은 사장이 해 보고 말한다) · 장신구 셋의 부위 그림(빌린 그림 그대로).

## 덧: 씨앗 공의 그림 프롬프트(나노바나나 — 첨부: `seedroller_v1_front.png`)

```
Attached: a field boss from our game, the "seed-roller" (a big dung beetle). Do NOT draw the beetle.
Draw ONLY the object it pushes: its giant SEED BALL, in the same style, color rules and painted look.

[PURPOSE] One reference image for an image-to-3D tool. The 3D model will be shown small in a retro
low-resolution game (about 60 to 120 pixels on screen, rendered with pixel-art style toon lighting and 1-pixel
outlines added by the game). So design it to READ AT SMALL SIZE.
Render ONE object only, centered, seen from a 3/4 front view, floating with nothing around it.

Style: a stylized low-poly 3D game model with a hand-painted texture. Few big simple forms, a strong clear
silhouette. Details are PAINTED as large flat color areas, not sculpted. Each material uses only 2 or 3 flat tones.
No texture noise, no small patterns. Lighting: flat, even and shadowless, like an unlit model; at most a very
faint ambient occlusion. No highlights. No outlines. NOT pixel art, NOT voxel, NOT made of boxes.
No floor, no pedestal, no text, no logo. Pure plain white background. Square image, the object fills about 80%.

[WORLD RULES] "Color is life." Living things are soft pastel and warm, with smooth rounded forms. Danger is the
only red (do not use red). No purple roots on this object: the seed is still alive.

[OBJECT] A giant round SEED, almost a perfect sphere, slightly faceted like a low-poly ball, a little taller at
one end like an acorn without its cap. Warm pale straw-tan husk (2 flat tones: pale cream-tan and a slightly darker
warm tan), with four or five broad painted ribs running from pole to pole like the segments of a seed pod. A few
dry scuffs of dust-grey near the bottom where it has rolled on the ground. One small painted hairline seam near the
top, with a faint soft sage-green tint around it (life waiting inside). No face, no eyes, no leaves, no sprout, no stem.
Smooth, heavy, dry and whole. It should clearly read as ONE big seed ball that could be rolled.
```
