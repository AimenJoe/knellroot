# 잡몹 셋의 새 몸 — 시험 (2026-12-26, 고르기 전)

사장 2026-12-26 "셋 다 새로 받아 봐". 무료 플랜(CC BY 4.0)으로 받은 가시짐승 · 등딱지짐승 · 꼬투리의 몸을 유료 플랜으로 새로 받아 본 것. **아직 게임에 넣지 않았다** — 이 갈래(`v015-mobs-paid-trial`)에만 있다. 비교는 `compare.png`(왼쪽 지금 · 오른쪽 새 몸, 칸마다 서기 · 공격 예비 동작 · 게임 화면).

| 몸 | 넣은 그림 | 받은 메시 | 크레딧 |
|---|---|---|---|
| 가시짐승 | `tools/art/sources/ai/knellroot/thorn_v3_front.png`(새 그림 — 옛 그림이 레포에 없다) | `thorn_v3.glb` | 그림 12 + 메시 30 |
| 등딱지짐승 | `shellback_v2_front.png`(있던 시트 `shellback_v2_sheet.png`의 한 칸) | `shellback_v2.glb` | 30 |
| 꼬투리 | `pod_v1_front.png`(그대로) | `pod_v2.glb` | 30 |

- 메시는 `meshy-7.5` · 텍스처 `meshy-7`, `meshy_convert.py`로 700 · 700 · 640정점까지 줄였다.
- 부위를 자르는 자리만 새 몸에 맞췄다 — 뼈 이름과 동작 이름 · 길이는 그대로라 규칙과 판정은 안 바뀐다.
- 등딱지짐승의 꼬리는 메시가 그림보다 길게 지어 스크립트에서 줄였다. 가시짐승과 꼬투리의 눈은 게임 거리에서 읽히게 키웠다(`common.swell`).
- 고르면: `assets/LICENSES.md`의 세 줄과 게임 안 크레딧의 CC BY 표기를 같이 고치고 옛 원본을 지운다. 안 바꾸는 몸은 그 줄을 그대로 둔다.

## 가시짐승 그림의 프롬프트

첫 장(입과 화난 눈썹이 나와 쓰지 않았다):

> Attached: a small enemy creature from the same game. Do NOT draw it again. Draw a DIFFERENT character in the same cute
style and proportion grammar: big head, big eyes, no mouth, chunky rounded body and stubby legs, soft simple shapes.

[PURPOSE] One reference image for an image-to-3D tool. The 3D model will be shown very small in a retro
low-resolution game (this creature is only 20 to 50 pixels tall on screen, rendered with pixel-art style toon
lighting and 1-pixel outlines added by the game). So design it to READ AT TINY SIZE.
Render ONE creature only, full body, centered, seen from a three-quarter front view (about 45 degrees), standing
still on all four legs, legs slightly apart and clearly separated, head forward. Nothing in its mouth or on its back
except what is described.
Style: a stylized low-poly 3D game model with a hand-painted texture. Few big simple forms, chunky and
exaggerated proportions, a strong clear silhouette. Details are PAINTED as large flat color areas, not sculpted.
Each material uses only 2 or 3 flat tones. No fur strands, no texture noise, no small patterns, no tiny accessories.
Lighting: flat, even and shadowless, like an unlit model; at most a very faint ambient occlusion. No highlights
except painted eye highlights. No outlines. NOT pixel art, NOT voxel, NOT Minecraft-like. No floor, no pedestal,
no text, no logo. Pure plain white background. Square image, the creature fills about 80% of the width.

[WORLD RULES] "Color is life." Living things are soft pastel and warm (lavender, mint, peach, cream, a little gold),
with smooth rounded forms. Things eaten by the purple roots have lost their color: faded ash-lavender grey, and the
dark purple roots growing out of them are the only sharp, angular, faceted shapes. Danger is the only red.
Cute proportions: big head, big eyes, NO mouth, short chubby legs.

[CHARACTER] The "thorn beast": a round, chubby little boar piglet, about as big as the raccoon cub's whole body,
eaten by the roots. A big round head with a short blunt rounded snout (two small nostril dots, no mouth, no tusks),
a round bean-shaped body, four very short stubby legs with round hooves, a tiny curly tail. All its color drained:
faded ash-lavender grey in 2 flat tones, one big painted crack on its side. One LARGE bright amber ember eye on each
side of the head, set low, the brightest spots on it. Along its back runs a tall mane of big angular dark-purple
thorn-roots — a row of 5 or 6 sharp spikes from the top of the head to the rump, the only sharp shapes, clearly
readable in silhouette. It charges in straight lines, so it leans slightly forward, but it still looks like a
lost, sad little piglet rather than a monster.

고친 장(쓴 것):

> Edit the attached image of a small grey boar piglet with purple crystal thorns. Keep the same creature, the same three-quarter view, pose, body shape, thorns, side crack, tail, flat painted colors and plain pure white background. Change only the face:
- Remove the mouth line completely: there is NO mouth, only the blunt round snout with two small nostril dots.
- Remove the eyebrow ridges, eyelids and forehead folds: the head is one smooth round ball.
- Make each eye much larger: a big simple round glowing amber eye with one small pale highlight and no dark pupil, set low on the side of the head.
- Add two small simple rounded triangular ears.
It should look like a lost, sad, cute little piglet, not an angry one. One creature only, no text, no floor.
