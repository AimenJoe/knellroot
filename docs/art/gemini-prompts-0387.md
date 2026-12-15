# 나노바나나 → Meshy 참조 그림 프롬프트 — 0387(v0.12 "뿌리의 안쪽": 문지기 · 필드 보스의 제 몸)

> 0386 9절 7("몸: 처음엔 빌린 몸. 문지기 · 필드 보스의 생김새는 그림 → 메시(0385와 같은 길, Meshy 크레딧을 알린다)").
> 흐름은 0385와 같다: **나노바나나 = 참조 그림 한 장** → **Meshy Image to 3D**(저폴리 전용 `meshy-t2` + `meshy-n1`, 삼각형 3,500, 15 크레딧) →
> 부위 · 뼈 · 동작(`tools/art/blender/grasp.py` · `borer.py`). 받는 길: `tools/art/nanobanana.py --model nano-banana-2`(Meshy Image to Image,
> 한 장 6 크레딧). 받은 그림은 `tools/art/sources/ai/knellroot/<이름>_v1_front.png`. AI로 그린 것은 숨기지 않는다(0064).

## 규칙(0385에서 그대로 + 이 지역)
- 귀여움 문법이 먼저(0036 · 0061) — 각지고 뾰족한 것은 뿌리만(0037). 지금 게임의 빌린 모델 그림은 붙이지 않는다.
- 빛은 그림에 굽지 않는다(고르고 평평한 빛, 넓은 평면색, 재질마다 2~3톤). 빨강은 예고 전용.
- 지역의 빛깔(0386 8절): 커다란 뿌리의 **따뜻하고 좁은 안쪽**, 보라 쪽 잿빛 — 뿌리는 끝으로 갈수록 가늘고 **실처럼 옅어진다**.
- **쥔 것은 무엇을 쥐었는지 그리지 않는다**(줄은 렌더가 바닥의 뿌리줄로 긋는다 — 0386 7절). 손가락은 다섯, 끝이 바닥을 움켜쥔다.
- **굴벌레는 굴에서 솟는 몸**: 원점이 바닥이라 앞몸이 서고 뒤가 눕는 꼴이 좋다(솟을 때 선 앞몸이 굴에서 나온다).

## 종을 고른 까닭(Claude가 정했다 — 바꾸셔도 된다)
| 게임 이름 | 몸의 바탕 | 까닭 |
|---|---|---|
| 쥔 것(문지기, 높이 3 m) | **뿌리로 된 큰 손** — 땋은 손목이 바닥에서 솟아 손등이 덮이고 손가락 다섯이 바닥을 움켜쥔다 | "놓지 못하는 손"(0386 7절). 손바닥(손등)은 튕기는 몸, 손가락은 노리는 것 — 실루엣에서 손가락 다섯이 따로 읽혀야 한다 |
| 뿌리 뜯는 굴벌레(필드 보스, 높이 1.7 m) | **나무좀 애벌레(굼벵이)** — 통통한 마디, 놋쇠빛 머리 껍질, 짧고 굵은 큰 턱 | 뿌리를 갉아 굴을 판다(0386 7절 · 9절 5). 큰 턱 = 물기 · 갉으며 돌진, 굵은 마디 = 굴에서 솟는 몸 |

## 첨부한 참조 그림(둘 다)
| 파일 | 까닭 |
|---|---|
| `docs/art/refs-0132/01_wanderer_front.png` 방랑자 | 귀여움 문법 · 비율 · 크기 기준 |
| `docs/art/refs-0132/02_husk_front.png` 잔재 | 뿌리에 먹힌 것의 색 |
| `tools/art/sources/ai/knellroot/hushed_stag_v1_front.png` 고요한 사슴 | 보스의 귀여운 무게감 · 몸의 금 사이 호박빛 |

## 공통 — Style + [WORLD RULES](0385와 같다 + 이 지역의 빛깔)
```
Style: a stylized low-poly 3D game model with a hand-painted texture. Few big simple forms, chunky and
exaggerated proportions, a strong clear silhouette. Details are PAINTED as large flat color areas, not sculpted.
Each material uses only 2 or 3 flat tones. No fur strands, no texture noise, no small patterns, no tiny accessories.
Lighting: flat, even and shadowless, like an unlit model; at most a very faint ambient occlusion. No highlights
except painted eye highlights. No outlines. NOT pixel art, NOT voxel, NOT Minecraft-like, NOT made of boxes.
No floor, no pedestal, no text, no logo. Pure plain white background. Square image, the subject fills about 80%.

[WORLD RULES] "Color is life." Living things are soft pastel and warm, with smooth rounded forms. Things eaten by
the purple roots have lost their color: faded ash-lavender grey, and the dark purple roots growing out of them are
the only sharp, angular, faceted shapes. Danger is the only red (do not use red).
Cute proportions: big head, big eyes set LOW on the face and close together, NO mouth, short chubby limbs.
This region is the warm, narrow INSIDE of a giant root, lit by a dim purple-ash glow; the purple roots here grow
thinner and turn paler, almost white like thread, toward their ends.
```

## 1. 쥔 것(The Grasp, 높이 3 m) — `grasp_v1_front.png`
> 실루엣에서 읽혀야 할 것: ① 땋은 손목 기둥 ② 둥근 손등 ③ 따로 떨어진 손가락 다섯, 끝이 같은 바닥 높이에 멀리 벌어져 있다.
> 받은 것: 손가락이 **여섯** 왔다 — `grasp.py`가 하나(가장 앞 가운데)를 버린다.
```
Attached: our player character (a raccoon cub), a "root husk" enemy and a field boss, the "hushed stag".
Do NOT draw any of them. Use the husk and the stag ONLY for the purple roots, the drained ash-grey color and the
small warm amber glow in a crack of the body. Draw something DIFFERENT, in the same style and color rules.

[PURPOSE] One reference image for an image-to-3D tool. The 3D model will be shown small in a retro
low-resolution game, seen from above at a high three-quarter angle (this boss is about 80 to 200 pixels wide on
screen, rendered with pixel-art style toon lighting and 1-pixel outlines added by the game). So design it to READ
AT SMALL SIZE: five clearly separated fingers, a big simple palm.
Render ONE object only, whole, centered, seen from a HIGH 3/4 FRONT view (camera about 40 degrees above, 45
degrees to the side), so that all five fingers are visible and clearly apart from each other.
Style: a stylized low-poly 3D game model with a hand-painted texture. Few big simple forms, chunky and
exaggerated proportions, a strong clear silhouette. Details are PAINTED as large flat color areas, not sculpted.
Each material uses only 2 or 3 flat tones. No fur strands, no texture noise, no small patterns, no tiny accessories.
Lighting: flat, even and shadowless, like an unlit model; at most a very faint ambient occlusion. No highlights
except painted eye highlights. No outlines. NOT pixel art, NOT voxel, NOT Minecraft-like, NOT made of boxes.
No floor, no pedestal, no text, no logo. Pure plain white background. Square image, the subject fills about 80%.

[WORLD RULES] "Color is life." Living things are soft pastel and warm, with smooth rounded forms. Things eaten by
the purple roots have lost their color: faded ash-lavender grey, and the dark purple roots growing out of them are
the only sharp, angular, faceted shapes. Danger is the only red (do not use red).
Cute proportions: big head, big eyes set LOW on the face and close together, NO mouth, short chubby limbs.
This region is the warm, narrow INSIDE of a giant root, lit by a dim purple-ash glow; the purple roots here grow
thinner and turn paler, almost white like thread, toward their ends.


[SUBJECT] "The Grasp": one huge HAND made entirely of thick braided purple roots, rising out of the ground. A short,
thick, round wrist comes straight up out of the floor (cut off flat at the bottom where it leaves the ground). On
top of it the hand bends over with its PALM FACING DOWN, and its FIVE long thick FINGERS spread wide all around and
arch outward and DOWN, so that the five fingertips rest on the same flat ground level, far apart, evenly around the
wrist — like a big crane-game claw gripping the floor, or a tree stump whose roots are fingers. The whole object
is about twice as wide as it is tall. Each finger has two big rounded KNUCKLE bulges (soft round knots of root).
The back of the hand is a big smooth dome of dark purple root, with a few big flat painted root strands and
ONE long crack across it showing a small warm amber glow inside. The roots are dark muted purple at the wrist and
the back of the hand and become thinner and PALER toward the fingertips, the last part of each finger almost
pale lavender-white like thread. Big rounded chunky forms for the palm and knuckles (cute, soft, heavy), and only
a few small angular root splinters at the knuckles. NO face, NO eyes, NO mouth, NO claws or nails, NO rope, NOTHING
held in the hand. It should feel like a hand that will not let go: still, heavy, patient and a little sad.
```

## 2. 뿌리 뜯는 굴벌레(The Root-Gnawing Borer, 높이 1.7 m) — `borer_v1_front.png`
> 실루엣에서 읽혀야 할 것: ① 통통한 마디 ② 놋쇠빛 머리 껍질과 큰 턱 둘 ③ 낮게 붙은 호박빛 눈 둘.
> 받은 것: 앞몸을 세우고 뒤가 누운 꼴(바라던 S자보다 곧다) — 굴에서 솟는 몸으로는 그쪽이 맞아 그대로 썼다.
```
Attached: our player character (a raccoon cub), a "root husk" enemy and a field boss, the "hushed stag".
Do NOT draw any of them. Draw a DIFFERENT big creature in the same cute style and color rules, with the same
cute-but-heavy boss proportions as the stag. Use the husk and the stag ONLY for the drained ash-grey color, the
purple roots and the amber ember eyes.

[PURPOSE] One reference image for an image-to-3D tool. The 3D model will be shown small in a retro
low-resolution game (this boss is about 60 to 150 pixels on screen, rendered with pixel-art style toon lighting
and 1-pixel outlines added by the game). So design it to READ AT SMALL SIZE.
Render ONE creature only, full body, centered, seen from a 3/4 FRONT view (about 45 degrees), lying on the
ground in a gentle S-curve, the front end lifted a little, the whole body and the tail end clearly visible.
(the common Style / [WORLD RULES] block follows)

[CHARACTER] "The root borer": a big, fat, soft BURROWING GRUB (like a wood-boring beetle larva), about three times
as long as it is tall, that tunnels through giant roots and gnaws them. Its body is made of five or six big round
plump SEGMENTS getting smaller toward the rounded tail, drained pale ash-lavender grey (2 flat tones, a paler belly
side), smooth, with clear soft grooves between segments, and NO legs or only tiny stubby nubs. At the front a big
round HEAD in a hard, smooth, dull dark-bronze shell cap (like a little helmet), with two big round glowing amber
ember eyes set LOW and close together, sleepy and hungry; NO mouth, but two short, very thick, rounded, hooked
MANDIBLES in front of the face (dull dark bronze, chunky, blunt rounded tips — like little pincers made for chewing
wood). A few thin angular dark-purple root splinters it has gnawed stick out of the gaps between its back segments
(the only sharp shapes), and some loose pale root fibres hang from its mandibles. Soft, heavy, greedy and a little
silly. Cute.
```
(뒤에 공통 블록이 붙는다 — 쥔 것과 같은 Style · [WORLD RULES].)
