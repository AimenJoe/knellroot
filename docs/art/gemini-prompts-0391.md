# 나노바나나 → Meshy 참조 그림 프롬프트 — 0391(v0.14 "목마른 뿌리": 잡몹 둘 · 생명체, 문지기 · 필드 보스의 후보)

> 0390 9절 7. 흐름은 0389와 같다: **그림 한 장**(`tools/art/nanobanana.py --model nano-banana-2`, 6 크레딧) → **Meshy Image to 3D**
> (`tools/art/meshy_image3d.py --model meshy-t2 --polys 1450`, 15 크레딧) → 부위 · 뼈 · 동작(`tools/art/blender/dust_husk.py` · `root_weevil.py` ·
> `water_bearer.py`). 받은 그림은 `tools/art/sources/ai/knellroot/<이름>_v1_front.png`. AI로 그린 것은 숨기지 않는다(0064).
> 문지기(4 · 5)와 필드 보스(6)는 그림을 먼저 보이고 명진이 정한 뒤에 메시를 받았다 — 2026-12-22 "B로, 사슴벌레 그대로": 문지기는
> 안 B(5), 사슴벌레는 그림대로(6). 몸은 `wellkeeper.py` · `sap_beetle.py`.

## 규칙(0387 · 0389에서 그대로 + 이 지역)
- 귀여움 문법이 먼저(0036 · 0061) — 각지고 뾰족한 것은 뿌리만(0037). 빛은 그림에 굽지 않는다. 빨강은 예고 전용.
- 지역의 빛깔: 마른 흙 — **따뜻한 잿빛과 흙빛**. 여기서는 뿌리도 말라 보라가 아니라 옅은 잿빛 갈색이다.
- 살아 있는 것(물 나르는 작은 것)만 크림 · 복숭아빛. 물방울은 그리지 않는다(렌더가 얹는다).

## 첨부한 참조 그림(여섯 모두)
`docs/art/refs-0132/01_wanderer_front.png` · `docs/art/refs-0132/02_husk_front.png` · `tools/art/sources/ai/knellroot/hushed_stag_v1_front.png`

## 공통
```
[PURPOSE] One reference image for an image-to-3D tool. The 3D model will be shown small in a retro low-resolution
game (about 60 to 150 pixels on screen, seen from above, with pixel-art style toon lighting and 1-pixel outlines
added by the game). So design it to READ AT SMALL SIZE.
Render ONE creature only, full body, centered, seen from a 3/4 FRONT view (about 30 degrees, camera about 20 degrees
above), whole body and all limbs clearly visible and separated from the body.

Style: a stylized low-poly 3D game model with a hand-painted texture. Few big simple forms, chunky and
exaggerated proportions, a strong clear silhouette. Details are PAINTED as large flat color areas, not sculpted.
Each material uses only 2 or 3 flat tones. No fur strands, no texture noise, no small patterns, no tiny accessories.
Lighting: flat, even and shadowless, like an unlit model; at most a very faint ambient occlusion. No highlights
except painted eye highlights. No outlines. NOT pixel art, NOT voxel, NOT Minecraft-like, NOT made of boxes.
No floor, no pedestal, no text, no logo. Pure plain white background. Square image, the subject fills about 80%.

[WORLD RULES] "Color is life." Living things are soft pastel and warm, with smooth rounded forms. Things eaten by
the roots have lost their color. Danger is the only red (do not use red).
Cute proportions: big head, big eyes set LOW on the face and close together, NO mouth, short chubby limbs.
This region is a dried-up waterway deep underground where the thick roots ran out of water: warm, dark, cracked dry
earth. Bodies here are drained WARM ash grey and dusty clay brown-grey (low saturation), with a few big painted
cracks like dried mud. The roots growing out of them are the only sharp, angular, faceted shapes, and here they have
dried out too: pale ash grey-brown, NOT purple. No blue, no green, no lavender.
```

## 1. 먼지 잔재(잡몹)
```
[CHARACTER] "The Dust Husk": a small husk whose body has dried out until it is turning into earth. The same family as the
husk (big round head merged into a small body, short limbs, one glowing amber eye and one dark empty eye socket) but
THINNER in the middle, with a crumbling body of dry cracked clay: big flat painted mud-crack plates in warm ash grey
and dusty tan-grey. One round ear and one shoulder have crumbled away into a rough broken edge. Its feet and the
bottom of its body flare out into a soft, wide little heap of dust like a skirt. Two short BLUNT angular dried pale
grey-brown root stubs on the head instead of antlers. Fragile, dry, dazed. Cute.
```

## 2. 물 찾는 뿌리벌레(잡몹)
```
[CHARACTER] "The Water-Seeking Root Weevil": a small, light, thin-legged WEEVIL that ran out of water. Its most important
feature: ONE long thick soft curved SNOUT (a drinking straw) pointing forward and down, almost as long as its body,
with a rounded blunt tip. A small round body like a dried seed, wrinkled and a little shrunken, drained dusty
tan-grey with three big smooth painted bands across the back, two big round glowing amber eyes set at the base of the
snout, NO mouth, two short thick bent antennae on the snout, six short thick legs. One small angular dried pale root
splinter on its back. Quick, thirsty, nervous. Cute.
```

## 3. 물 나르는 작은 것(생명체)
```
[CHARACTER] "The little water carrier": a tiny, living, gentle baby SALAMANDER (newt) that walks upright on two short legs along
a stream and carries drops of water on its head. Unlike everything else here it is ALIVE: soft warm pastel cream and
pale peach, smooth and rounded, a slightly darker peach back. A big wide round head with a FLAT, slightly dented top
(where a drop will be placed later - do NOT draw any water), three tiny soft rounded frills on each side of the head,
two big round dark friendly eyes set LOW and wide apart, NO mouth. Both short arms are raised up beside the head to
steady the load. A short thick tail touching the ground. Busy, careful, calm. Very cute.
```

## 4. 마른 우물지기 — 안 A 두꺼비(문지기, 고르지 않음)
```
[CHARACTER] "The Dry Well Keeper": a very big, heavy, old TOAD standing upright on two short thick legs, stooped forward, who
has carried water from a well for so long that it no longer knows why. Its skin was wet once; now it is dry and
covered with a few big painted cracks like a dried mud pond, drained warm ash grey with a dusty clay-brown back and a
paler belly. A wide low head merged into a round hunched body, two big round sleepy glowing amber eyes sitting on top
of the head like a toad's, NO mouth line. Two LONG thick arms reaching almost to the ground with simple mitten hands.
In its RIGHT hand it holds a big EMPTY round wooden WELL BUCKET (old dark grey-brown wood, two dull bands, a thick
rope handle), held low beside the body, clearly separate from the leg. A thick coil of old pale rope lies over one
shoulder. A few short angular dried pale root pieces grow out of its back and one shoulder. A small amber glow shows
in one chest crack. It should feel patient, tired and heavy, a little sad. Cute.
```

## 5. 마른 우물지기 — 안 B 우물을 진 거북(문지기, 고른 안)
```
[CHARACTER] "The Dry Well Keeper": a very big, heavy, old land TORTOISE standing upright on two short thick legs, stooped
forward, who has carried water from a well for so long that it no longer knows why. Its round shell on the back looks
like the stone ring of an old well turned upside down (a few big rounded worn stone blocks in a ring, dusty
grey-brown), with a dark hollow in the middle. Drained warm ash grey wrinkled skin with a few big painted dry cracks,
a big round bowed head on a short thick neck, two big round sleepy glowing amber eyes set low, NO mouth. Two LONG
thick arms reaching almost to the ground with simple mitten hands. In its RIGHT hand it holds a big EMPTY round
wooden WELL BUCKET (old dark grey-brown wood, two dull bands, a thick rope handle), held low beside the body, clearly
separate from the leg. A few short angular dried pale root pieces grow out from between the shell stones. A small
amber glow shows in one chest crack. It should feel patient, tired and heavy, a little sad. Cute.
```

## 6. 수액 찾는 사슴벌레(필드 보스, 그림대로)
```
[CHARACTER] "The Sap-Seeking Stag Beetle": a big, chubby, heavy STAG BEETLE standing on six short stubby thick legs, low and
wide, that tears dry root pillars open looking for sap that ran out long ago. Its most important feature: two HUGE
thick curved MANDIBLES in front, as long as half its body, opened wide like a pair of tongs, simple smooth shapes
with ONE blunt tooth inside each, dark brown-grey. A small wide head with two big round glowing amber eyes set low
and close together, two short thick antennae, NO mouth. A big round domed back made of two smooth wing covers with a
clear line in the middle, drained dusty clay brown-grey, one flat lighter band on each, a few big painted dry cracks.
Between the wing covers and at the neck a little hardened old amber SAP is stuck like a dull resin drop (muted, not
bright). Two or three short angular dried pale root splinters are caught between its mandibles and on its back. It
should feel stubborn, hungry and strong, a little silly. Cute.
```
