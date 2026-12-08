# 나노바나나 → Meshy 참조 그림 프롬프트 — 0343(v0.11 "넓어진 길": 옛 지역에 더하는 잡몹 셋 · 필드 보스 셋)

> 사장 2026-12-08: "개발 계획에 따라 나머지 개발 하자" → 계획(`docs/design/milestones/road-to-v1.md` 3절 넓히기 · 159-7 일곱 전부).
> 설계는 `docs/design/milestones/v0-11-newcomers.md`. 흐름은 0132 · 0185 · 0234와 같다: **나노바나나 = 참조 그림 한 장** → 작은 크기로
> 평가(`tools/art/tiny_preview.py`) → **Meshy Image to 3D** → 줄이기 · 색 굽기 · 부위 · 뼈 · 동작.
> 받는 길: `tools/art/nanobanana.py`(Meshy Image to Image의 `nano-banana-pro`, 한 장 9 크레딧 — 세션의 Gemini 이미지 한도는 2026-12-08에도 0).
> 받은 그림은 `tools/art/sources/ai/knellroot/<이름>_v1_front.png`. AI로 그린 것은 숨기지 않는다.
> **필드 보스 셋(집게 · 씨앗 굴리기 · 뱀장어)의 생김새는 그림 → 사장 확인 → 메시**(0157). 잡몹 셋은 평가가 좋으면 바로 Meshy로(크레딧은 알린다).
> 일곱째 "광차 탄 것"은 그림이 없다 — 레일 수레(코드 도형) + 되풀이꾼의 몸을 쓴다(설계 4절).

## 규칙(0132 · 0185 · 0234에서 그대로)
- **캐릭터마다 새 대화**. 매번 [첨부 설명] + [PURPOSE] + 공통 Style / [WORLD RULES] + [CHARACTER]를 다 붙인다.
- **귀여움 문법이 먼저**(0036 · 0061): 큰 머리, 큰 눈 낮게, 입 없음, 둥근 실루엣. 각지고 뾰족한 것은 **뿌리만**(0037).
- 지금 게임의 코드 모델 · 빌린 모델 그림은 붙이지 않는다(0061).
- 들고 쓰는 단단한 소품은 그리지 않는다(0208 10절). **몸의 일부인 짐**(등잔 틀 · 지붕)은 그린다 — 등짐꾼의 짐과 같은 꼴(따로 깨지는 부위).
  **씨앗 공은 그리지 않는다**(따로 체력을 가진 코드 도형 — 깨져야 한다).
- 두 발로 서는 몸은 **정면 A-pose**, 네 발 · 여러 발 · 긴 몸은 **3/4 앞(약 45°)**.
- 빛은 그림에 굽지 않는다: 고르고 평평한 빛, 넓은 평면색, 재질마다 2~3톤.

## 종을 고른 까닭(Claude의 제안 — 바꾸셔도 된다)
| 게임 이름(가칭) | 몸의 바탕 | 까닭 |
|---|---|---|
| 등잔 진 잔재(키 1.5 m) | **생쥐 순례자** — 두 발, 등에 키보다 높은 등잔 틀 | 성소를 돌던 순례자. 큰 둥근 귀 + 머리 위의 등잔이 잔재(귀 없는 둥근 머리)와 한눈에 갈린다. 등잔 안의 잔불 한 점 = 쓰러지면 남을 웅덩이의 복선 |
| 천 쓴 것(키 1.5 m) | **어린 양 + 조각보** — 천을 뒤집어쓴 꼴 | 마을의 꿰매는 주민(어린 양, 0132)과 같은 종 — "같은 종이 다른 자리에서 다른 것이 됐다"(ECO-10). 앞에서 보면 온통 천 = "앞은 막힌다"가 생김새로 읽힌다 |
| 포자 버섯(키 0.9 m) | **걷는 버섯** — 갓이 몸보다 크다 | 동물이 아닌 정원의 "자라는 것". 부푼 갓 = 터질 것 |
| 집 진 집게(필드 보스, 폭 2.6 m) | **소라게 + 무너진 집의 지붕** | 마을의 모티프(떠남 — 집은 남고 사는 이가 바뀌었다). 엎드리면 집만 보인다 |
| 씨앗 굴리기(필드 보스, 길이 1.8 m) | **쇠똥구리** — 뒷다리가 굵다, 등딱지의 금에 싹 | 정원의 모티프(씨앗). 공은 그리지 않는다 |
| 고인 물의 뱀장어(필드 보스, 길이 6 m) | **뱀장어** — 뭉툭한 큰 머리, 목의 관 고리 | 갱도의 모티프(기계 · 멈춘 펌프). 물 위로는 머리와 등의 굽이만 보인다 — 머리가 얼굴이다 |

## 첨부할 참조 그림
| 파일 | 붙이는 곳 |
|---|---|
| `docs/art/refs-0132/01_wanderer_front.png` 방랑자 — 귀여움 문법 · 비율 · 크기 기준 | **여섯 다** |
| `docs/art/refs-0132/02_husk_front.png` 잔재 — 뿌리에 먹힌 것의 색 | **여섯 다** |
| `tools/art/sources/ai/knellroot/hushed_stag_v1_front.png` 고요한 사슴 — 필드 보스의 귀여운 무게감 · 몸의 금 사이 호박빛 | 필드 보스 셋 |

## 공통 — Style + [WORLD RULES] (0132 적 공통과 같다)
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
```

## 1. 등잔 진 잔재(Lamp-bearer, 키 1.5 m) — 새 대화
첨부: 방랑자 + 잔재
> 게임에서(설계 1절): 잔재처럼 다가와 내려친다. **쓰러지면 등잔이 깨져 잔불 웅덩이가 남는다**(누구든 태운다).
> 실루엣에서 읽혀야 할 것: ① 둥근 귀의 작은 몸 ② **머리 위로 솟은 등잔**(머리만큼 크다) ③ 등잔 안의 호박빛 한 점.
```
Attached: our player character (a raccoon cub) and a "root husk" enemy from the same game.
Do NOT draw either of them. Draw a DIFFERENT creature in the same cute style, proportion grammar and color rules:
use the husk ONLY for the drained ash-grey color, the dark purple roots and the amber ember eyes.

[PURPOSE] One reference image for an image-to-3D tool. The 3D model will be shown very small in a retro
low-resolution game (this creature is only 20 to 50 pixels tall on screen, rendered with pixel-art style toon
lighting and 1-pixel outlines added by the game). So design it to READ AT TINY SIZE.
Render ONE creature only, full body, centered, straight front view, standing upright on two short legs, legs
slightly apart and clearly separated. Both arms hang down and slightly out from the body (A-pose), hands EMPTY.
(paste the common Style / [WORLD RULES] block)

[CHARACTER] The "lamp-bearer": a small mouse pilgrim, about as tall as the raccoon cub, that died on its way through
a silent sanctuary and still walks its round. Cute proportions: a big round head with two big ROUND mouse ears, a
short pear-shaped body, short legs. A tiny rounded snout, NO mouth. Two big round glowing amber ember eyes set LOW
and close together, half-lidded and tired. It wears a short, plain pilgrim's shawl over the shoulders (ash grey,
2 flat tones). The whole creature is drained ash-lavender grey.
On its BACK it carries a tall pilgrim's lantern frame that rises well ABOVE its head, so that the silhouette reads
as "a small round figure with a tall lantern standing over it": a simple wooden back-frame with one big, round,
old lantern hanging at the top, right above and behind the head. The lantern is dull dark bronze (2 flat tones) with
plain glass, and inside it ONE small warm amber ember still glows faintly — the brightest thing on it after the eyes.
The lantern is big: almost as big as the head. One or two thin angular dark-purple roots wind up the frame
(the only sharp shapes). It leans forward a little under the weight. Lonely, dutiful, cute enough to feel sorry for.
```

## 2. 천 쓴 것(Shrouded one, 키 1.5 m) — 새 대화
첨부: 방랑자 + 잔재
> 게임에서(설계 2절): 앞에서 친 평타는 천이 먹는다(자세만 깎인다) — 뒤를 치거나 두들겨 벗긴다.
> 실루엣에서 읽혀야 할 것: ① **앞이 온통 천**(종 모양) ② 큰 조각 대여섯과 굵은 바느질 ③ 눈구멍 둘의 호박빛.
```
Attached: our player character (a raccoon cub) and a "root husk" enemy from the same game.
Do NOT draw either of them. Draw a DIFFERENT creature in the same cute style, proportion grammar and color rules:
use the husk ONLY for the drained ash-grey color, the dark purple roots and the amber ember eyes.

[PURPOSE] One reference image for an image-to-3D tool. The 3D model will be shown very small in a retro
low-resolution game (this creature is only 20 to 50 pixels tall on screen, rendered with pixel-art style toon
lighting and 1-pixel outlines added by the game). So design it to READ AT TINY SIZE.
Render ONE creature only, full body, centered, straight front view, standing upright on two short legs.
The arms are hidden under the cloth; the cloth hangs straight down.
(paste the common Style / [WORLD RULES] block)

[CHARACTER] The "shrouded one": a small lamb, about as tall as the raccoon cub, that has pulled a big PATCHWORK
CLOTH over itself like a child playing ghost. The cloth is the whole silhouette: a rounded, bell-shaped drape that
covers the head and body and hangs LONG at the front, almost to the ground, with only two short grey hooves peeking
out at the bottom. The cloth is sewn from 5 or 6 BIG patches in faded, drained colors (dusty sage, dusty rose,
ash grey, pale straw) joined by a few large, visible running stitches — big simple patches, no small patterns.
Two round holes are cut in the cloth for the eyes, set LOW and close together, and through them glow two big round
amber ember eyes — the only bright thing. Two small bumps on top of the cloth hint at lamb ears underneath.
NO mouth. A few thin angular dark-purple roots creep out from under the hem at one side (the only sharp shapes).
Seen from the front it is ALL cloth: soft, heavy and muffling. Shy and a little sad, cute like a child in a sheet.
```

## 3. 포자 버섯(Spore cap, 키 0.9 m) — 새 대화
첨부: 방랑자 + 잔재
> 게임에서(설계 3절): 느리게 다가와 부풀었다 터진다 — 포자 구름 안에서는 락온이 풀린다.
> 실루엣에서 읽혀야 할 것: ① **몸보다 큰 둥근 갓** ② 갓 아래로 내다보는 눈 ③ 부푼 느낌.
```
Attached: our player character (a raccoon cub) and a "root husk" enemy from the same game.
Do NOT draw either of them. Draw a DIFFERENT creature in the same cute style, proportion grammar and color rules:
use the husk ONLY for the drained ash-grey color, the dark purple roots and the amber ember eyes.

[PURPOSE] One reference image for an image-to-3D tool. The 3D model will be shown very small in a retro
low-resolution game (this creature is only 20 to 50 pixels tall on screen, rendered with pixel-art style toon
lighting and 1-pixel outlines added by the game). So design it to READ AT TINY SIZE.
Render ONE creature only, full body, centered, straight front view, standing on two very short stubby legs,
legs slightly apart. No arms.
(paste the common Style / [WORLD RULES] block)

[CHARACTER] The "spore cap": a little walking mushroom, about HALF as tall as the raccoon cub. It is not an animal.
The CAP is the whole silhouette: one big, round, domed mushroom cap, much wider than the body, like a huge hat that
comes down low over the face. The cap is drained ash-lavender grey with 4 or 5 BIG round paler spots (large and few).
Under the cap, a short, fat, pale stem body with two tiny stubby feet. On the stem, just under the cap's rim, two
big round glowing amber ember eyes set LOW and close together, peeking out from under the cap. NO mouth, no arms.
Around the cap's rim, a soft frill of pale gills is just visible from the front. The cap looks slightly swollen and
puffy, as if it is full of spores and could burst. One or two thin angular dark-purple roots grow from the base of
the stem (the only sharp shapes). Round, sleepy, harmless-looking and very cute.
```

## 4. 집 진 집게(House-bearer, 필드 보스, 폭 2.6 m) — 새 대화
첨부: 방랑자 + 잔재 + 고요한 사슴
> 게임에서(설계 5절): 집게발 쓸기 · 지붕 조각 던지기(받아치면 되돌아간다) · 집 속에 숨기(자세로만 깬다).
> 실루엣에서 읽혀야 할 것: ① **걸어 다니는 작은 집**(박공지붕) ② 둥근 집게발 둘 ③ 박공 창의 호박빛.
```
Attached: our player character (a raccoon cub), a "root husk" enemy and a field boss, the "hushed stag".
Do NOT draw any of them. Draw a DIFFERENT big creature in the same cute style and color rules, with the same
cute-but-heavy boss proportions as the stag. Use the husk and the stag ONLY for the drained ash-grey color, the
purple roots, the amber ember eyes and the small amber glow in a crack of the body.

[PURPOSE] One reference image for an image-to-3D tool. The 3D model will be shown small in a retro
low-resolution game (this boss is about 60 to 150 pixels on screen, rendered with pixel-art style toon lighting
and 1-pixel outlines added by the game). So design it to READ AT SMALL SIZE.
Render ONE creature only, full body, centered, seen from a 3/4 FRONT view (about 45 degrees), standing on its
legs, both big claws resting on the ground in front, clearly separated from the body.
(paste the common Style / [WORLD RULES] block)

[CHARACTER] The "house-bearer": a big, round hermit crab that lives in a small RUINED HOUSE instead of a shell.
It is about twice as tall as the raccoon cub and wider than it is tall. The silhouette must read as "a little house
that walks": on its back sits the top of a small cottage — a simple steep GABLED ROOF with a few big clay roof
tiles still on it and several missing (showing dark rafters), one small round window in the gable, and a stubby
broken chimney. The house is drained, dull and old (faded clay and ash-grey plaster, 2 or 3 flat tones each).
From under the front of the house peeks the crab: a round, soft, ash-lavender grey body with two big round glowing
amber ember eyes on short thick stalks, set close together, sleepy and shy; NO mouth. Two BIG, ROUNDED, chunky claws
(one a little bigger than the other) and four short chubby walking legs. The claws are round like mittens, not sharp.
Thick angular dark-purple roots grow out through the broken roof and down one side of the house (the only sharp
shapes), and a small warm amber glow shows through the round gable window, like a lamp left on inside.
Heavy, slow and shy — it looks like it would rather hide in its house. Cute enough to feel sorry for.
```

## 5. 씨앗 굴리기(Seed-roller, 필드 보스, 길이 1.8 m) — 새 대화
첨부: 방랑자 + 잔재 + 고요한 사슴
> 게임에서(설계 6절): 씨앗 공을 앞세운 긴 돌진, 공이 깨지면 싹이 트고 이끼먹이가 모인다. **공은 코드 도형 — 그리지 않는다**.
> 실루엣에서 읽혀야 할 것: ① 둥근 등딱지(투구) ② 굵은 뒷다리 ③ 등의 금과 싹.
```
Attached: our player character (a raccoon cub), a "root husk" enemy and a field boss, the "hushed stag".
Do NOT draw any of them. Draw a DIFFERENT big creature in the same cute style and color rules, with the same
cute-but-heavy boss proportions as the stag. Use the husk and the stag ONLY for the drained ash-grey color, the
purple roots, the amber ember eyes and the small amber glow in a crack of the body.

[PURPOSE] One reference image for an image-to-3D tool. The 3D model will be shown small in a retro
low-resolution game (this boss is about 60 to 150 pixels on screen, rendered with pixel-art style toon lighting
and 1-pixel outlines added by the game). So design it to READ AT SMALL SIZE.
Render ONE creature only (do NOT draw any ball or seed), full body, centered, seen from a 3/4 FRONT view
(about 45 degrees), standing on all its legs, legs clearly separated from the body and from each other.
(paste the common Style / [WORLD RULES] block)

[CHARACTER] The "seed-roller": a big, round dung beetle, about one and a half times as tall as the raccoon cub and
longer than it is tall. Cute boss proportions: a small round head set low at the front of a BIG, smooth, domed
round shell, like a helmet with legs. On the head, two big round glowing amber ember eyes set LOW and close together,
half-lidded and stubborn; NO mouth; one short, thick, ROUNDED shovel-like horn on the forehead. Six short, chubby
legs; the two HIND legs are longer and thicker than the others (it pushes with them). The shell is drained
ash-lavender grey (2 flat tones) with ONE long painted crack down the middle, and through the crack a small warm
amber glow shows from inside. On top of the shell, a few small pale SPROUTS with two round leaves each have taken
root in the crack (soft, rounded, faded sage green — the only hint of life). Thick angular dark-purple roots grow
out along one side of the shell (the only sharp shapes).
Sturdy, patient and single-minded, like something that has been pushing the same thing for a very long time. Cute.
```

## 6. 고인 물의 뱀장어(Still-water eel, 필드 보스, 길이 6 m) — 새 대화
첨부: 방랑자 + 잔재 + 고요한 사슴
> 게임에서(설계 7절): 물속에 잠겨 있다 머리를 내밀어 문다(받아치면 물가에 얹힌다) · 꼬리 쓸기 · 물 뿜기.
> 실루엣에서 읽혀야 할 것: ① **뭉툭한 큰 머리**(물 위로 보이는 것은 머리다) ② 등의 리본 지느러미 ③ 목의 관 고리.
```
Attached: our player character (a raccoon cub), a "root husk" enemy and a field boss, the "hushed stag".
Do NOT draw any of them. Draw a DIFFERENT big creature in the same cute style and color rules, with the same
cute-but-heavy boss proportions as the stag. Use the husk and the stag ONLY for the drained ash-grey color, the
purple roots, the amber ember eyes and the small amber glow in a crack of the body.

[PURPOSE] One reference image for an image-to-3D tool. The 3D model will be shown small in a retro
low-resolution game (this boss is about 60 to 150 pixels on screen, rendered with pixel-art style toon lighting
and 1-pixel outlines added by the game). So design it to READ AT SMALL SIZE.
Render ONE creature only, whole body visible, centered, seen from a 3/4 FRONT view (about 45 degrees). The body
lies on the ground in ONE simple, open S-curve (no knots, no overlapping coils), with the head raised at the front.
(paste the common Style / [WORLD RULES] block)

[CHARACTER] The "still-water eel": a very long, fat, smooth eel that lives in the flooded pit under a stopped pump.
It is about six times as long as the raccoon cub is tall, and as thick as the raccoon cub's body. Cute boss
proportions: a big, round, blunt head, wider than the body, with two big round glowing amber ember eyes set LOW and
close together, sleepy and half-lidded; NO mouth line; two short soft whisker-barbels on the snout. A long, low,
soft fin runs along the back like a ribbon, and two small round side fins sit just behind the head. The body is
drained ash-lavender grey on top with a paler belly (2 flat tones), smooth, no scales pattern. Around its neck hangs
a short piece of old, dull bronze pipe-ring, like a collar it grew into. One long painted crack on its side lets a
small warm amber glow show from inside. A few thick angular dark-purple roots trail from the tail end (the only
sharp shapes). Slow, heavy and quiet, like deep still water. Cute enough to feel sorry for.
```

## 받은 뒤
1. `python3 tools/art/tiny_preview.py <그림>`으로 20 · 40 · 100px에서 실루엣이 읽히는지 본다(등잔 · 천 · 갓 · 집 · 등딱지 · 머리).
2. 잡몹 셋: 좋으면 Meshy Image to 3D(`tools/art/meshy_image3d.py`, 30 크레딧) → 줄이기 · 색 굽기 · 부위 · 뼈.
3. 필드 보스 셋: **사장이 본 뒤에**(0157). 고칠 말이 있으면 같은 프롬프트의 [CHARACTER]만 고쳐 다시 받는다.
