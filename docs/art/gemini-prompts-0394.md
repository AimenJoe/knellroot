# 나노바나나 → Meshy 참조 그림 프롬프트 — 0394(회색 상자로 남아 있던 소품 열)

> 0394. 흐름은 0391과 같다: **그림 한 장**(`tools/art/nanobanana.py`, `nano-banana-2`, 6 크레딧) → **Meshy Image to 3D**(15 크레딧) →
> `meshy_convert.py` → `mesh_props.py`. 받은 그림은 `tools/art/sources/ai/knellroot/<이름>_v1_front.png`. AI로 그린 것은 숨기지 않는다(0064).

## 규칙
- 물건이지 생물이 아니다 — 0389의 "물건 하나" 틀(높은 3/4, 35도 위). 빛은 그림에 굽지 않고, 빨강은 예고 전용.
- **부위가 따로 움직이는 것은 그림에서부터 떼어 그린다**(수레의 바퀴 · 손잡이의 가로대) — 이런 것은 `meshy-t2`(부위마다 덩어리), 한 덩어리는
  `meshy-t2.5`(꼴이 그림에 가깝다).
- 얇은 것은 그리지 않는다(실벽도 굵은 밧줄 아홉).

## 공통(첨부 참조 그림의 붓질만 쓴다)
```
Attached: two creatures from our game. Do NOT draw them. Use them ONLY for the painting style: big flat areas of muted color, chunky soft low-poly forms.

[PURPOSE] One reference image for an image-to-3D tool. The 3D model will be shown small in a retro low-resolution game (about 40 to 120 pixels on screen, seen from above, with pixel-art style toon lighting and 1-pixel outlines added by the game). So design it to READ AT SMALL SIZE: a few big thick parts, nothing thin.
Render ONE object only, whole, centered, seen from a HIGH 3/4 FRONT view (camera about 35 degrees above, 35 degrees to the side).
Style: a stylized low-poly 3D game prop with a hand-painted texture. Few big simple forms, chunky and slightly exaggerated proportions, soft rounded corners, a strong clear silhouette. Details are PAINTED as large flat color areas, not sculpted. Each material uses only 2 or 3 flat tones. No texture noise, no small patterns, no tiny accessories.
Lighting: flat, even and shadowless, like an unlit model; at most a very faint ambient occlusion. No highlights. No outlines. NOT pixel art, NOT voxel, NOT Minecraft-like.
No floor, no ground, no pedestal, no text, no logo, no creature, no face. Pure plain white background. Square image, the object fills about 85%.
Colors are muted and medium-light (the game darkens them). No red.
```

## 1. 레일 수레 — `rail_cart`
```
[OBJECT] A small old MINE CART, EMPTY. A deep open tub of thick wooden planks, wider at the top than at the bottom, held by two thick rusty-brown iron bands around it and a thick rounded iron rim along the top edge. The inside is open, hollow and dark brown. Under the tub, a short thick dark frame and FOUR big chunky solid iron wheels, two on each side, clearly visible and separate from the tub. The tub is about 1.1 times as long as it is wide. Warm weathered brown wood (3 tones), dull rust-brown and dark grey iron. One plank is a paler replacement. Sturdy, worn, a little cute.
```

## 2. 수레의 짐(돌) — `cart_load`
```
[OBJECT] A low rounded HEAP OF QUARRY STONES, as it would sit piled inside a cart: about eight big chunky rounded grey stones of different sizes packed tightly together into one mound with a flat bottom, a little longer than wide, higher in the middle. Two or three stones are a paler warm grey, the rest are medium cool grey. No small pebbles, no loose stones lying apart.
```

## 3. 마른 우물의 테 — `well_ring`
```
[OBJECT] An old DRY WELL seen from above: a low, thick, round RING WALL of about ten big chunky rounded stones in two uneven courses, each stone clearly different in height, open at the top, and completely HOLLOW inside like a wide pipe (you can look down into the dark empty hole; no bottom, no lid). Its wall is thick, about a quarter of the outer radius. Around three times as wide as it is tall. Warm dusty grey-brown stone with big painted dry-mud cracks, the top faces a paler tan. One stone on the rim is missing, leaving a gap. No roof, no rope, no bucket, no water, no plants.
```

## 4. 수액 기둥(선 것) — `sap_pillar`
```
[OBJECT] One thick upright DRIED ROOT COLUMN, like a giant dead tree root standing straight as a pillar, about 2.3 times as tall as it is wide. It is thick at the bottom (with three or four stubby root feet spreading out) and thick at the top (cut off flat and slightly jagged), and its WAIST, a little below the middle, has been GNAWED thin all the way around by a big beetle: a clearly narrower band of pale tan inner wood with a few big bite notches. The bark above and below is warm ash grey-brown in a few big twisted vertical folds. No leaves, no branches.
```

## 5. 수액 기둥의 밑동 — `sap_stump`
```
[OBJECT] A low broken STUMP of a thick dried root, snapped off near the ground: much wider than it is tall (about 3 to 1), three or four stubby root feet spreading out, and a wide jagged top of pale tan inner wood with a few big blunt splinters around the edge. The bark is warm ash grey-brown in a few big folds. No leaves.
```

## 6. 수액 기둥의 토막 — `sap_chunk`
```
[OBJECT] One short thick CHUNK of a dried root lying on its side like a log: about 1.3 times as long as it is thick, both ends roughly snapped and showing pale tan inner wood with two or three big blunt splinters, and warm ash grey-brown bark in a few big folds around it. Chunky and heavy. No leaves, no branches.
```

## 7. 수문 손잡이 — `sluice_handle`
```
[OBJECT] The hand crank of an old WATER GATE: one thick short wooden post standing upright with a wide rounded base of two flat stones, and across its top ONE thick straight horizontal wooden HANDLEBAR (a T shape), like a big wooden tap handle. The bar is as wide as the post is tall, very thick, with rounded ends, and is a clearly PALER cream-tan wood than the post. One dull iron collar where the bar meets the post. The post is weathered warm grey-brown. No wheel, no rope, no chain, no water.
```

## 8. 모인 실의 매듭 — `seam_knot`
```
[OBJECT] One big tight round KNOT of very thick soft pale rope, lying on the ground: a fat ball made of only four or five very thick rounded rope wraps crossing over each other, slightly wider than tall, flat underneath, with two short thick rope ends tucked out at the sides. The rope is pale straw-cream and light warm grey (2 or 3 flat tones), each wrap has a few big painted twist-stripes. No thin strings, no loose threads.
```

## 9. 실벽의 줄 묶음 — `thread_wall`
```
[OBJECT] A flat WALL SECTION made of very thick soft pale ropes pulled tight straight UP AND DOWN side by side, like a dense rope curtain standing on its own: about nine fat vertical ropes packed closely together in two layers with no gaps to see through, forming one solid flat slab, twice as tall as it is wide, and about a quarter as thick as it is wide. At one third of its height and at two thirds, ONE fat horizontal rope wraps around the whole bundle and pinches it slightly. The top end is uneven: the ropes end at slightly different heights, rounded. The bottom is flat. The ropes are pale straw-cream and light warm grey (2 or 3 flat tones), each with a few big painted twist-stripes. No thin strings, no loose threads, no frame, no wood, no knots.
```

## 10. 지름길을 막은 흙 — `dirt_fall`
```
[OBJECT] A big HEAP OF COLLAPSED EARTH that blocks a tunnel: one tall steep mound of packed brown soil, about as tall as it is wide, rough and lumpy with a few very big soft clods, five or six big rounded grey stones half buried in it, and two thick short broken dark-brown roots sticking out. The bottom is wide and flat. Warm dark earth browns in 3 flat tones, stones muted grey. No grass, no plants, no small pebbles, no tools.
```
