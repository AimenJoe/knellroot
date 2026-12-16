# 나노바나나 → Meshy 참조 그림 프롬프트 — 0389(v0.13 "빈 자리": 문지기 · 필드 보스의 제 몸)

> 0388 9절 7("몸(모델): 처음엔 빌린 몸. 문지기 · 필드 보스의 생김새는 그림 → 메시(0385 · 0387과 같은 길, Meshy 크레딧을 알린다)").
> 흐름은 0387과 같다: **나노바나나 = 참조 그림 한 장** → **Meshy Image to 3D**(저폴리 전용 `meshy-t2` + `meshy-n1`, 삼각형 3,500, 15 크레딧) →
> 부위 · 뼈 · 동작(`tools/art/blender/knot.py` · `moth.py`). 받는 길: `tools/art/nanobanana.py --model nano-banana-2`(Meshy Image to Image,
> 한 장 6 크레딧). 받은 그림은 `tools/art/sources/ai/knellroot/<이름>_v1_front.png`. AI로 그린 것은 숨기지 않는다(0064).
> **빈 자리(돌자리)는 받지 않았다** — 앉음판 · 등받이의 깎은 돌 하나라 스크립트(`tools/art/blender/empty_seat.py`, 0139의 `stone`)로 깎았다.

## 규칙(0387에서 그대로 + 이 지역)
- 귀여움 문법이 먼저(0036 · 0061) — 각지고 뾰족한 것은 뿌리만(0037). 지금 게임의 빌린 모델 그림은 붙이지 않는다.
- 빛은 그림에 굽지 않는다(고르고 평평한 빛, 넓은 평면색, 재질마다 2~3톤). 빨강은 예고 전용.
- 지역의 빛깔(0388 8절 · 9절 6 `backdrop::SEAT`): 실이 모두 모인 끝 — **빛깔이 빠진 옅은 잿빛**(무채, 아주 조금 따뜻하게), 흰 실의 빛.
  남빛 · 보라 바탕을 쓰지 않는다(보라는 뿌리 조각만).
- **매듭은 무엇과 이어졌는지 그리지 않는다**(매듭 사이의 실 세 가닥 · 바닥의 띠는 렌더가 긋는다 — 0388 9절 4). 얼굴도 없다(빈 자리의
  것 — 누가 맸는지는 말하지 않는다). 가운데 한 점의 호박빛만 몸의 "핵"으로(예고 · 2단계에 밝아지는 `glow_core`).
- **좀벌레는 다리 위를 기는 몸**: 낮고 길다(다리의 띠 위에 얹혀 보이게), 머리만 조금 든다.

## 종을 고른 까닭(Claude가 정했다 — 바꾸셔도 된다)
| 게임 이름 | 몸의 바탕 | 까닭 |
|---|---|---|
| 다시 맺힌 매듭(문지기의 매듭 셋, 높이 2.7 m) | **바닥에서 솟은 굵은 실의 큰 매듭** — 밑이 실 가닥으로 퍼져 바닥을 움켜쥔다 | "끊긴 실이 다른 자리에서 다시 묶였다"(새긴 돌 `stone_s2`). 끊는 것이 규칙이라 고리 · 감긴 결이 실루엣에서 읽혀야 한다 |
| 실 먹는 좀벌레(필드 보스, 높이 1.7 m · 길이 3 m) | **좀(silverfish)** — 겹친 비늘판의 납작한 몸, 긴 더듬이 둘, 꼬리 털 셋 | 옷 · 실을 갉는 벌레(0388 7절). 굼벵이(굴벌레)와 갈리게 납작하고 길게, 비늘판의 은빛 잿빛 |

## 첨부한 참조 그림(둘 다)
| 파일 | 까닭 |
|---|---|
| `docs/art/refs-0132/01_wanderer_front.png` 방랑자 | 귀여움 문법 · 비율 · 크기 기준 |
| `docs/art/refs-0132/02_husk_front.png` 잔재 | 뿌리에 먹힌 것의 색 |
| `tools/art/sources/ai/knellroot/hushed_stag_v1_front.png` 고요한 사슴 | 보스의 귀여운 무게감 · 몸의 금 사이 호박빛 |

## 공통 — Style + [WORLD RULES](0387과 같다 + 이 지역의 빛깔)
```
Style: a stylized low-poly 3D game model with a hand-painted texture. Few big simple forms, chunky and
exaggerated proportions, a strong clear silhouette. Details are PAINTED as large flat color areas, not sculpted.
Each material uses only 2 or 3 flat tones. No fur strands, no texture noise, no small patterns, no tiny accessories.
Lighting: flat, even and shadowless, like an unlit model; at most a very faint ambient occlusion. No highlights
except painted eye highlights. No outlines. NOT pixel art, NOT voxel, NOT Minecraft-like, NOT made of boxes.
No floor, no pedestal, no text, no logo. Pure plain white background. Square image, the subject fills about 80%.

[WORLD RULES] "Color is life." Living things are soft pastel and warm, with smooth rounded forms. Things eaten by
the purple roots have lost their color: faded ash grey, and the dark purple roots growing out of them are
the only sharp, angular, faceted shapes. Danger is the only red (do not use red).
Cute proportions: big head, big eyes set LOW on the face and close together, NO mouth, short chubby limbs.
This region is the place where all the threads gathered: a wide, high, almost colorless hall of pale ash grey,
where pale white threads hang and gather. Keep the colors nearly colorless (pale warm grey and off-white) —
NOT blue, NOT lavender; dark purple only for the few root splinters.
```

## 1. 다시 맺힌 매듭(The Retied Knot, 높이 2.7 m) — `knot_v1_front.png`
> 실루엣에서 읽혀야 할 것: ① 굵은 실이 감겨 만든 둥근 매듭 덩어리와 그 위의 고리 ② 바닥으로 퍼지는 실 가닥의 밑동 ③ 감긴 결 사이의 호박빛 한 점.
```
Attached: our player character (a raccoon cub), a "root husk" enemy and a field boss, the "hushed stag".
Do NOT draw any of them. Use the husk and the stag ONLY for the drained ash-grey color, the purple roots and the
small warm amber glow in a crack of the body. Draw something DIFFERENT, in the same style and color rules.

[PURPOSE] One reference image for an image-to-3D tool. The 3D model will be shown small in a retro
low-resolution game, seen from above at a high three-quarter angle (it is about 60 to 150 pixels on screen,
rendered with pixel-art style toon lighting and 1-pixel outlines added by the game). So design it to READ AT
SMALL SIZE: a few big thick wraps of rope, one big simple rounded mass.
Render ONE object only, whole, centered, seen from a HIGH 3/4 FRONT view (camera about 35 degrees above, 45
degrees to the side).
(the common Style / [WORLD RULES] block follows)

[SUBJECT] "The Retied Knot": ONE huge, chunky KNOT tied out of a few VERY THICK, soft, rounded ropes of pale
thread, rising straight out of the ground. It is a big rounded lumpy mass about as wide as it is tall, made of
three or four fat rope wraps crossing over each other (like a giant tightly pulled overhand knot or a giant
pretzel knot), with ONE big round open LOOP sticking up on top, and two short thick loose rope ENDS poking out
sideways at mid height (cut off blunt). Its bottom spreads out into six or seven thinner thread strands that fan
out and grip the floor all around it, like the roots of a tree made of thread, cut off flat at the ground.
Deep in the middle, between the wraps, a small warm amber glow shows through a gap (a heart). Two or three thin
angular dark-purple root splinters are tangled into the rope (the only sharp shapes). Colors: almost colorless
pale ash grey and off-white thread (2 or 3 flat tones, slightly warm), the strands at the bottom a little darker
grey. Each rope has a few big painted twist-stripes (flat, simple). NO face, NO eyes, NO mouth, NOTHING tied to it.
It should feel heavy, patient and tightly pulled, a little sad — something that was cut and tied together again.
```

## 2. 실 먹는 좀벌레(The Thread-Eating Silverfish, 높이 1.7 m) — `moth_v1_front.png`
> 실루엣에서 읽혀야 할 것: ① 겹친 비늘판의 납작하고 긴 몸(굴벌레의 통통한 굼벵이와 갈린다) ② 조금 든 둥근 머리와 낮게 붙은 호박빛 눈 둘
> ③ 긴 더듬이 둘 · 꼬리 털 셋.
```
Attached: our player character (a raccoon cub), a "root husk" enemy and a field boss, the "hushed stag".
Do NOT draw any of them. Draw a DIFFERENT big creature in the same cute style and color rules, with the same
cute-but-heavy boss proportions as the stag. Use the husk and the stag ONLY for the drained ash-grey color, the
purple roots and the amber ember eyes.

[PURPOSE] One reference image for an image-to-3D tool. The 3D model will be shown small in a retro
low-resolution game (this boss is about 60 to 150 pixels on screen, rendered with pixel-art style toon lighting
and 1-pixel outlines added by the game). So design it to READ AT SMALL SIZE.
Render ONE creature only, full body, centered, seen from a 3/4 FRONT view (about 45 degrees, camera about 30
degrees above), crawling on flat ground, the whole body, legs, antennae and tail clearly visible.
(the common Style / [WORLD RULES] block follows)

[CHARACTER] "The thread-eating silverfish": a big, soft, chubby SILVERFISH-like insect that crawls along hanging
thread bridges and eats the thread. Its body is LOW and FLAT and about three times as long as it is wide,
tapering like a carrot from the big head to a thin tail. The back is covered with eight or nine big smooth
overlapping SCALE PLATES (like stacked roof tiles), drained pale silver ash grey with one flat lighter band on
each plate (a painted sheen), and a paler belly. The front of the body and the head are lifted a little off the
ground. A big round head with two big round glowing amber ember eyes set LOW and close together, sleepy and
hungry; NO mouth, only two tiny blunt rounded mandible nubs, with a few loose pale white threads hanging from
them (what it was eating). Two long, soft, FAIRLY THICK antennae curving up and back over its body, and three
short, thick, soft tail bristles at the end (one in the middle and two spread to the sides). Six short stubby
rounded legs. A few fluffy tufts of white thread lint are stuck on its back, and two or three thin angular dark
purple root splinters stick out between the back plates (the only sharp shapes). Sneaky, greedy, a little silly.
Cute.
```
(뒤에 공통 블록이 붙는다 — 매듭과 같은 Style · [WORLD RULES].)
