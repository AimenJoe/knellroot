# 나노바나나 → Meshy 참조 그림 프롬프트 — 0385(v0.11 "울림이 머무는 곳": 잡몹 둘 · 문지기 · 필드 보스의 제 몸)

> 사장 2026-12-14: "적·문지기·달팽이 생김새는 아직 다른 지역 것을 빌려 쓰고 있어요. 이 지역 생김새를 만들어 주세요. Meshy는 필요하면
> 써도 되고" — 0384 9절 7("몸: 처음엔 빌린 몸. 문지기 · 필드 보스의 생김새는 사장이 그림을 본 뒤 메시")을 사장이 메시까지 맡겼다
> (0353과 같은 꼴 — 그림과 메시를 먼저 받고 사장이 게임에서 본다. 다시면 그 몸만 다시 받는다).
> 흐름은 0343과 같다: **나노바나나 = 참조 그림 한 장** → 작은 크기로 평가(`tools/art/tiny_preview.py`) → **Meshy Image to 3D**(저폴리 전용
> `meshy-t2.5`/`meshy-t2` + `meshy-n1`, 15 크레딧) → 부위 · 뼈 · 동작(`tools/art/blender/<이름>.py`).
> 받는 길: `tools/art/nanobanana.py --model nano-banana-2`(Meshy Image to Image, 한 장 6 크레딧 — 세션의 Gemini 이미지 한도는 2026-12-14에도 0).
> 받은 그림은 `tools/art/sources/ai/knellroot/<이름>_v1_front.png`. AI로 그린 것은 숨기지 않는다(0064).

## 규칙(0132 · 0185 · 0234 · 0343에서 그대로)
- **캐릭터마다 새 대화**. 매번 [첨부 설명] + [PURPOSE] + 공통 Style / [WORLD RULES] + [CHARACTER]를 다 붙인다.
- **귀여움 문법이 먼저**(0036 · 0061): 큰 머리, 큰 눈 낮게, 입 없음, 둥근 실루엣 — 보스도. 각지고 뾰족한 것은 **뿌리만**(0037).
- 지금 게임의 빌린 모델 그림은 붙이지 않는다(0061).
- 들고 쓰는 단단한 소품은 그리지 않는다(0208 10절). **종줄은 그리지 않는다** — 천장에서 늘어진 줄은 게임이 그린다(`render/actors.rs`,
  쓰러지면 손을 놓고 줄만 남는다). 손은 비워 두고 쥐는 자세는 동작이 짓는다.
- 두 발로 서는 몸은 **정면 A-pose**, 여러 발 · 긴 몸은 **3/4 앞(약 45°)**.
- 빛은 그림에 굽지 않는다: 고르고 평평한 빛, 넓은 평면색, 재질마다 2~3톤.
- 지역의 빛깔(0384 8절): 갱도보다 어둡고 **푸른 잿빛**, 천장의 줄은 **삼베**(162-4). 해골 · 촉수 · 검은 연기 없음, 빨강은 예고 전용.

## 종을 고른 까닭(Claude가 정했다 — 바꾸셔도 된다)
| 게임 이름 | 몸의 바탕 | 까닭 |
|---|---|---|
| 떨림벌레(키 0.6 m) | **공벌레** — 등이 엎어 놓은 작은 종(소리 그릇) | 판 곁에 붙어 사는 납작한 벌레(0384 6절). 등의 종 = 판이 울면 같이 떤다. 더듬이 둘 = "듣는다" |
| 줄 매달이(키 1.5 m) | **긴팔 늘보원숭이(로리스)** — 아주 긴 팔, 짧은 다리, 아주 큰 눈 | 천장의 줄에 매달려 있다 내려온다(0384 6절). 큰 눈 = 귀여움 문법 그대로, 긴 팔 = 줄을 쥔 꼴 · 땅에 떨어진 뒤의 내려치기 |
| 줄을 쥔 몸(문지기, 키 3 m) | **늙은 큰 곰** — 삼베 두건과 어깨 망토, 손이 크다 | "아직 다 돌아오지 않은 이들을 기다리는 몸"(saga). 크고 무겁고 다정한 몸이 줄을 놓지 못한다. 쓰러질 때 손을 놓는다 |
| 소리 삼키는 달팽이(필드 보스, 높이 1.8 m) | **달팽이** — 껍질이 귓바퀴 · 달팽이관 같은 나선, 입구가 앞을 본다 | 판의 소리를 **삼킨다**(0384 7절). 나선 안쪽 깊이의 호박빛 = 삼킨 소리. 장신구 "고요한 나선"과 같은 꼴. 껍질에 숨지 않는다(집게와 겹치지 않게) |

## 첨부할 참조 그림
| 파일 | 붙이는 곳 |
|---|---|
| `docs/art/refs-0132/01_wanderer_front.png` 방랑자 — 귀여움 문법 · 비율 · 크기 기준 | **넷 다** |
| `docs/art/refs-0132/02_husk_front.png` 잔재 — 뿌리에 먹힌 것의 색 | **넷 다** |
| `tools/art/sources/ai/knellroot/hushed_stag_v1_front.png` 고요한 사슴 — 보스의 귀여운 무게감 · 몸의 금 사이 호박빛 | 문지기 · 달팽이 |

## 공통 — Style + [WORLD RULES] (0343과 같다 + 이 지역의 빛깔 한 줄)
```
Style: a stylized low-poly 3D game model with a hand-painted texture. Few big simple forms, chunky and
exaggerated proportions, a strong clear silhouette. Details are PAINTED as large flat color areas, not sculpted.
Each material uses only 2 or 3 flat tones. No fur strands, no texture noise, no small patterns, no tiny accessories.
Lighting: flat, even and shadowless, like an unlit model; at most a very faint ambient occlusion. No highlights
except painted eye highlights. No outlines. NOT pixel art, NOT voxel, NOT Minecraft-like, NOT made of boxes.
No floor, no pedestal, no text, no logo. Pure plain white background. Square image, the creature fills about 80%.

[WORLD RULES] "Color is life." Living things are soft pastel and warm, with smooth rounded forms. Things eaten by
the purple roots have lost their color: faded ash-lavender grey, and the dark purple roots growing out of them are
the only sharp, angular, faceted shapes. Danger is the only red (do not use red).
Cute proportions: big head, big eyes set LOW on the face and close together, NO mouth, short chubby limbs.
This region is a high, dim, blue-grey hall where an old bell once hung; ropes there are plain HEMP (pale straw).
```

## 1. 떨림벌레(Tremor bug, 키 0.6 m) — 새 대화
첨부: 방랑자 + 잔재
> 게임에서(0384 6절): 판 곁에 붙어 기어 다니다 **들리는 종소리에 맞춰 제 둘레를 친다**(원판 예고). 무리로 둔다.
> 실루엣에서 읽혀야 할 것: ① 낮고 둥근 몸 ② **등의 종**(엎어 놓은 그릇) ③ 앞으로 뻗은 더듬이 둘.
```
Attached: our player character (a raccoon cub) and a "root husk" enemy from the same game.
Do NOT draw either of them. Draw a DIFFERENT creature in the same cute style, proportion grammar and color rules:
use the husk ONLY for the drained ash-grey color, the dark purple roots and the amber ember eyes.

[PURPOSE] One reference image for an image-to-3D tool. The 3D model will be shown very small in a retro
low-resolution game (this creature is only 15 to 30 pixels on screen, rendered with pixel-art style toon
lighting and 1-pixel outlines added by the game). So design it to READ AT TINY SIZE.
Render ONE creature only, full body, centered, seen from a 3/4 FRONT view (about 45 degrees), standing on its
short legs, legs clearly separated from the body.
(paste the common Style / [WORLD RULES] block)

[CHARACTER] The "tremor bug": a small, low, round pill bug (woodlouse), about a third as tall as the raccoon cub and
a little longer than it is wide. Its whole BACK is one smooth, shallow, upturned little BELL — like a small bronze
singing bowl turned upside down — so that the silhouette reads as "a little bell that crawls": dull dark bronze with
a paler rim (2 flat tones), smooth, with one thin painted ring around it. Under the bell rim peeks a soft, round,
ash-lavender grey head with two big round glowing amber ember eyes set LOW and close together, wide and listening;
NO mouth. Two long, soft, slightly drooping ANTENNAE reach forward from the head (simple and thick enough to read).
Six very short stubby legs under the rim. Two or three thin angular dark-purple roots creep from under the back of
the rim (the only sharp shapes). Nervous, listening, trembling; cute like a beetle you would pick up.
```

## 2. 줄 매달이(Rope hanger, 키 1.5 m) — 새 대화
첨부: 방랑자 + 잔재
> 게임에서(0384 6절): 천장의 삼베 줄에 매달려 있다가 아래를 지나면 내려와 붙잡고 끌어올린다. 받아치면 줄이 끊겨 떨어지고, 그 뒤로는
> 걸어 쫓아 내려친다. **줄은 게임이 머리 위로 그린다** — 그림에는 그리지 않는다.
> 실루엣에서 읽혀야 할 것: ① **아주 긴 팔**(늘어뜨리면 발목까지) ② 아주 큰 둥근 눈 ③ 짧은 다리.
```
Attached: our player character (a raccoon cub) and a "root husk" enemy from the same game.
Do NOT draw either of them. Draw a DIFFERENT creature in the same cute style, proportion grammar and color rules:
use the husk ONLY for the drained ash-grey color, the dark purple roots and the amber ember eyes.

[PURPOSE] One reference image for an image-to-3D tool. The 3D model will be shown very small in a retro
low-resolution game (this creature is only 20 to 50 pixels tall on screen, rendered with pixel-art style toon
lighting and 1-pixel outlines added by the game). So design it to READ AT TINY SIZE.
Render ONE creature only, full body, centered, straight front view, standing upright on two short legs, legs
slightly apart and clearly separated. Both long arms hang down and slightly OUT from the body (A-pose), not
touching the body or the legs, hands EMPTY. Do NOT draw any rope.
(paste the common Style / [WORLD RULES] block)

[CHARACTER] The "rope hanger": a small slow loris, about as tall as the raccoon cub, that lived its whole life
hanging from the hemp bell-ropes of a high hall. Cute proportions: a big round head with HUGE round glowing amber
ember eyes set LOW and close together (the biggest thing on its face), small round ears, a tiny soft snout, NO
mouth. A short round body and very short legs. Its ARMS are VERY LONG and thin-but-soft, reaching almost to its
ankles when hanging, ending in big soft round hands with long fingers (good for gripping a rope). A few loops of
frayed pale-straw HEMP fibre are wound around its wrists, like it never let go of the rope. The whole creature is
drained ash-lavender grey (2 flat tones, paler face and belly), with a darker mask around the eyes. One or two thin
angular dark-purple roots wind around one long arm (the only sharp shapes). Sleepy, clingy and a little sad. Cute.
```

## 3. 줄을 쥔 몸(The Rope-holder, 문지기, 키 3 m) — 새 대화
첨부: 방랑자 + 잔재 + 고요한 사슴
> 게임에서(0384 7절): 싸움터 한가운데 천장에서 늘어진 종줄을 두 손으로 쥐고 있다. 줄을 당기면(몸을 뒤로 젖힌다) 고리가 퍼지고 판이 뜬다.
> 붙으면 줄을 휘감아 쓴다. 2단계에는 줄을 놓고 짧게 돌진했다가 돌아와 다시 쥔다. 이겨도 줄은 끝까지 당겨지지 않는다(손을 놓는다).
> **아직 다 돌아오지 않은 이들을 기다리는 몸**(saga). 줄은 그리지 않는다 — 손을 비운 A-pose로.
> 실루엣에서 읽혀야 할 것: ① 크고 둥근 몸에 두건 ② **큰 두 손** ③ 가슴 금 사이의 호박빛.
```
Attached: our player character (a raccoon cub), a "root husk" enemy and a field boss, the "hushed stag".
Do NOT draw any of them. Draw a DIFFERENT big creature in the same cute style and color rules, with the same
cute-but-heavy boss proportions as the stag. Use the husk and the stag ONLY for the drained ash-grey color, the
purple roots, the amber ember eyes and the small amber glow in a crack of the body.

[PURPOSE] One reference image for an image-to-3D tool. The 3D model will be shown small in a retro
low-resolution game (this boss is about 60 to 150 pixels on screen, rendered with pixel-art style toon lighting
and 1-pixel outlines added by the game). So design it to READ AT SMALL SIZE.
Render ONE creature only, full body, centered, straight front view, standing upright on two short thick legs,
legs slightly apart and clearly separated. Both arms hang down and OUT from the body (A-pose), clearly separated
from the body, hands EMPTY and open. Do NOT draw any rope or bell.
(paste the common Style / [WORLD RULES] block)

[CHARACTER] The "rope-holder": a big, old, round bear, about twice as tall as the raccoon cub and very wide, the
keeper of a bell that was rung only when everyone had come home. Cute-but-heavy boss proportions: a big round head
under a simple pulled-up HOOD of coarse pale-straw HEMP cloth, two big round glowing amber ember eyes set LOW and
close together, tired, patient and kind, half-lidded; small round ears poking through the hood; a short soft snout;
NO mouth. A huge round pear-shaped body, a short hemp SHOULDER CAPE over the shoulders (2 flat tones of faded straw),
short thick legs. Its HANDS are BIG, round and soft (mitten-like paws, bigger than its head is wide), the palms
worn and pale from holding a rope for a very long time. The fur is drained ash-lavender grey (2 flat tones, paler
belly). One long painted crack across the chest lets a small warm amber glow show from inside. Thick angular
dark-purple roots grow up from the ground around its feet and wind up one leg and over one shoulder (the only sharp
shapes). Heavy, still and loyal — it looks like it has been waiting in the same spot for a very long time.
Cute enough to feel sorry for.
```

## 4. 소리 삼키는 달팽이(The Sound-Eating Snail, 필드 보스, 높이 1.8 m · 길이 2.6 m) — 새 대화
첨부: 방랑자 + 잔재 + 고요한 사슴
> 게임에서(0384 7절): 울림판 위에 앉아 판이 뜨는 것을 **삼킨다** — 둘 차면 둘레로 고리를 내뱉는다. 껍질 쓸기 · 판에서 미끄러져 나오며
> 들이받기. **껍질에 숨지 않는다**(집 진 집게와 겹치지 않게).
> 실루엣에서 읽혀야 할 것: ① **크고 둥근 나선 껍질**(몸보다 크다) ② 눈자루 끝의 큰 눈 둘 ③ 나선 입구 안쪽의 호박빛.
```
Attached: our player character (a raccoon cub), a "root husk" enemy and a field boss, the "hushed stag".
Do NOT draw any of them. Draw a DIFFERENT big creature in the same cute style and color rules, with the same
cute-but-heavy boss proportions as the stag. Use the husk and the stag ONLY for the drained ash-grey color, the
purple roots, the amber ember eyes and the small amber glow in a crack of the body.

[PURPOSE] One reference image for an image-to-3D tool. The 3D model will be shown small in a retro
low-resolution game (this boss is about 60 to 150 pixels on screen, rendered with pixel-art style toon lighting
and 1-pixel outlines added by the game). So design it to READ AT SMALL SIZE.
Render ONE creature only, full body, centered, seen from a 3/4 FRONT view (about 45 degrees), resting on the
ground, the soft foot fully visible.
(paste the common Style / [WORLD RULES] block)

[CHARACTER] The "sound-eating snail": a big, round snail, about as tall as the raccoon cub is tall times one and a
half, and longer than it is tall. Its SHELL is the whole silhouette: one big, smooth, round SPIRAL shell, bigger than
the body, shaped like a huge EAR or an ear-trumpet — a wide coil whose round OPENING faces forward and to the side,
so you can look a little way down into the spiral. Deep inside the opening a soft warm amber GLOW shows, as if the
shell has swallowed a sound and it is still ringing inside. The shell is drained, dull, pale blue-grey with a darker
spiral band (2 or 3 flat tones), smooth, no ridges pattern. The soft body under the shell is drained ash-lavender
grey (2 flat tones), smooth and a little glossy-looking but painted flat. At the front, a big round soft head with
two short thick EYE STALKS, each ending in a big round glowing amber ember eye, set close together and drooping
sleepily; NO mouth. A few thick angular dark-purple roots grow out of the shell's coil on one side and down onto the
ground (the only sharp shapes). Quiet, heavy, calm and a little greedy, like something that has been sitting in one
spot listening for a very long time. Cute.
```

## 받은 뒤
1. `python3 tools/art/tiny_preview.py <그림>`으로 작은 크기에서 실루엣이 읽히는지 본다(종 · 긴 팔 · 두건과 큰 손 · 나선 껍질).
2. 좋으면 Meshy Image to 3D(`tools/art/meshy_image3d.py --model meshy-t2.5|meshy-t2 --polys …`, 15 크레딧) → 부위 · 뼈 · 동작.
3. 받은 그림 · 메시의 작업 번호와 크레딧은 0385와 `tools/art/sources/meshy/README.md`에.
