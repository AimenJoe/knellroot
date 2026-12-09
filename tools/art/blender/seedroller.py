"""씨앗 굴리기(잔뿌리의 정원의 필드 보스, 0351 — 몸. 굴리는 씨앗은 따로 `seedball.py`).

Meshy 몸 — 잿빛 라벤더 둥근 등딱지(등 가운데가 앞뒤로 갈라져 있다), 그 금 밑에서 비치는 호박빛 속(`glow_crack`), 낮게 숙인 머리와
짧은 뿔, 호박빛 눈 둘(`glow_eyes`), 여섯 다리(뒷다리가 가장 굵다 — 걷어차는 다리), 등딱지 금에서 돋은 싹 둘(`sprout_geo`),
왼쪽 어깨를 타고 넘는 보라 뿌리(`root_geo`). 길이 1.8m(머리 끝 −0.88 ~ 꼬리 +0.93) · 폭 1.75m(뒷다리 · 뿌리까지) · 등 높이 1.46m(싹 끝 1.67).
원본 `tools/art/sources/meshy/seedroller_v1.glb`(Gemini 그림 `ai/knellroot/seedroller_v1_front.png` → Meshy v2, CC BY 4.0)
→ `meshy_convert.py ... 1.7 3400 256`(삼각형 3,190 — 받은 그대로, 줄이지 않았다 0350).

부위는 **자리로 자르지 않는다**: Meshy(v2 smart topology)가 부위마다 닫힌 껍데기로 따로 지어 왔다(이어진 덩어리 36개 — 등딱지 · 속 몸 ·
머리 · 뿔 · 눈 둘 · 넓적다리 여섯 · 종아리 일곱 · 뿌리 넷 · 싹 열넷 …). 덩어리를 통째로 부위에 넣으니 걸친 면도, 메울 구멍도 없다.
종아리가 일곱인 것은 Meshy의 덤(왼쪽 뒤에 하나 더) — 뒤쪽 것 하나만 남기고 버린다.

    blender --background --python tools/art/blender/seedroller.py
"""
import os
import sys

from mathutils import Matrix

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as C  # noqa: E402

NAME = "seedroller"

MESHY_LOW = os.path.join(C.REPO, "tools", "art", "sources", "meshy", "seedroller_v1_low.glb")
LEGS = ("fl", "fr", "ml", "mr", "bl", "br")
MESHY_PARTS = {"shell_geo": "shell", "belly_geo": "body", "glow_crack": "body", "head_geo": "head", "glow_eyes": "head",
               "sprout_geo": "sprouts", "root_geo": "roots", **{f"leg_{n}_geo": f"leg_{n}" for n in LEGS}}
# meshy_convert는 위 45%의 가운데를 원점에 둔다 — 왼쪽(+X)으로 뻗은 뿌리가 가운데를 끌어 몸이 −X로 0.115m 비껴 있다(머리 · 눈 · 뿔의
# 가운데가 x −0.115). 덩어리는 옮긴 자리(x + SHIFT_X)로 재고, 부위를 옮겨 몸의 가운데가 원점에 오게 한다.
SHIFT_X = 0.115
# 다리 줄(덩어리 가운데의 y): 이보다 앞 = 앞다리, MID_Y보다 뒤 = 뒷다리, 사이 = 가운뎃다리.
FRONT_Y = -0.12
MID_Y = 0.26
# 뒷다리를 굵게(걷어차는 다리가 한눈에 읽히게): 종아리 덩어리를 제 가운데 둘레로 옆 · 앞뒤만 키운다(길이는 그대로 — 발이 땅에 남는다).
HIND_FAT = 1.25
# 잿빛 라벤더(등딱지 · 머리 · 다리)를 어둡게 — 잔재 · 등딱지짐승과 같은 까닭, 등딱지는 같은 배율(`GREY_K`). 문턱에서 뚝 끊지 않고
# 채도를 따라 푼다(`GREY_SAT` 0.16 → 0.30에서 `GREY_K` → `LEG_K`): 이 몸의 머리 · 다리는 채도 0.19~0.28이라 0.18에서 끊으면 머리가 반만
# 어두워져 얼룩지고 다리만 환하게 남는다. 다리는 등딱지보다 조금 덜 어둡게 둔다 — 걸음이 몸 그늘 속에서도 읽히게.
# 보라 뿌리(0.36~)와 속 몸(0.5)은 문턱 위라 그대로. 싹(채도 0.2)은 빛깔로 뺀다: 푸른 보라(`GREY_HUE`)만 어둡게.
GREY_K = 0.6
LEG_K = 0.8
GREY_SAT = (0.16, 0.30)
GREY_HUE = (0.58, 0.92)

# 면 가운데 → 부위(`_survey`가 채운다) · 다리마다 엉덩이 관절 자리 · 뒷다리 종아리의 가운데.
PART_AT = {}
HIPS = {}
HIND_MID = {}


def _key(c):
    return (round(c[0] * 500), round(c[1] * 500), round(c[2] * 500))


def _put(table, c, v):
    table[_key(c)] = v


def _get(table, c):
    """자리 `c`(±2mm)에 적어 둔 값 — 가져올 때마다 생기는 부동소수 차이를 이웃 칸까지 봐서 넘긴다."""
    kx, ky, kz = _key(c)
    for dx in (0, -1, 1):
        for dy in (0, -1, 1):
            for dz in (0, -1, 1):
                v = table.get((kx + dx, ky + dy, kz + dz))
                if v is not None:
                    return v
    return None


def _islands():
    """줄인 메시의 이어진 덩어리마다 면 가운데 목록(가져온 자리 그대로)."""
    import bmesh
    import bpy
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=MESHY_LOW)
    new = [o for o in bpy.data.objects if o not in before]
    src = next(o for o in new if o.type == "MESH")
    bm = bmesh.new()
    bm.from_mesh(src.data)
    bm.transform(src.matrix_world)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-4)  # 이음매(UV 섬)에서 갈린 정점을 붙여야 덩어리가 이어진다
    bm.faces.ensure_lookup_table()
    seen, out = set(), []
    for f0 in bm.faces:
        if f0.index in seen:
            continue
        seen.add(f0.index)
        stack, isle = [f0], []
        while stack:
            f = stack.pop()
            isle.append(tuple(f.calc_center_median()))
            for v in f.verts:
                for g in v.link_faces:
                    if g.index not in seen:
                        seen.add(g.index)
                        stack.append(g)
        out.append(isle)
    bm.free()
    for o in new:
        bpy.data.objects.remove(o)
    return out


def _survey():
    """덩어리를 부위로: 색(호박빛 눈 · 풀빛 싹) → 크기(등딱지 · 속 몸) → 자리(뿌리 · 머리 · 다리 줄)."""
    hsv_at = {}
    for c, hsv in C.face_colors(MESHY_LOW):
        _put(hsv_at, c, hsv)
    PART_AT.clear()
    HIPS.clear()
    HIND_MID.clear()
    legs = {}
    for isle in _islands():
        xs = [c[0] + SHIFT_X for c in isle]
        ys = [c[1] for c in isle]
        zs = [c[2] for c in isle]
        mx, my = (min(xs) + max(xs)) / 2, (min(ys) + max(ys)) / 2
        z0, z1 = min(zs), max(zs)
        cols = sorted(_get(hsv_at, c) or (0.75, 0.2, 0.4) for c in isle)
        h = cols[len(cols) // 2][0]
        s = sum(q[1] for q in cols) / len(cols)
        if s > 0.6 and h < 0.12:
            part = "glow_eyes"
        elif z0 > 1.1 and 0.12 < h < 0.5:
            part = "sprout_geo"
        elif max(ys) - min(ys) > 1.2:
            part = "shell_geo" if s < 0.2 else "belly_geo"
        elif (z0 + z1) / 2 > 0.7 and mx > 0.3:
            part = "root_geo"
        elif my < -0.3 and z0 > 0.38 and abs(mx) < 0.3:
            part = "head_geo"  # 머리 · 뿔 · 턱 둘
        elif abs(mx) < 0.15:
            part = "belly_geo"  # 꼬리 돌기
        else:
            leg = ("f" if my < FRONT_Y else "m" if my < MID_Y else "b") + ("l" if mx > 0 else "r")
            part = f"leg_{leg}_geo"
            legs.setdefault(leg, []).append((abs(mx), isle))
        for c in isle:
            _put(PART_AT, c, part)
    for leg, isles in legs.items():
        # 몸 가운데 줄에 가장 가까운 덩어리 = 넓적다리, 나머지 = 종아리. 종아리가 둘이면(Meshy의 덤) 뒤쪽 것만 남긴다.
        isles.sort(key=lambda q: q[0])
        thigh = isles[0][1]
        shins = sorted((i for _, i in isles[1:]), key=lambda i: -sum(c[1] for c in i) / len(i))
        for extra in shins[1:]:
            for c in extra:
                _put(PART_AT, c, None)
        if leg[0] == "b":
            keep = shins[0]
            HIND_MID[leg] = tuple(sum(c[a] for c in keep) / len(keep) + (SHIFT_X if a == 0 else 0.0) for a in range(3))
        # 엉덩이 관절 = 넓적다리에서 몸 가운데 줄에 가장 가까운 끝(면 여덟의 가운데).
        fs = sorted(thigh, key=lambda c: abs(c[0] + SHIFT_X))[:8]
        HIPS[leg] = tuple(round(sum(c[a] for c in fs) / len(fs) + (SHIFT_X if a == 0 else 0.0), 3) for a in range(3))
    print("[seedroller] hips", HIPS)
    print("[seedroller] hind shins", HIND_MID)


def classify(c):
    """면 가운데 자리(가져온 그대로) → 부위(버리는 덤 종아리는 None)."""
    return _get(PART_AT, (c.x, c.y, c.z))


def _darken(img):
    """`C.darken_grey`와 같은 일(게임용 사본의 잿빛만 어둡게) + 채도를 따라 푸는 배율 + 빛깔 창(풀빛 싹 · 누런 줄기는 그대로)."""
    import numpy as np
    px = np.array(img.pixels[:], dtype=np.float32).reshape(-1, 4)
    rgb = px[:, :3]
    mx, mn = rgb.max(axis=1), rgb.min(axis=1)
    span = np.maximum(mx - mn, 1e-5)
    sat = np.where(mx > 1e-4, (mx - mn) / np.maximum(mx, 1e-4), 0.0)
    r, g, b = rgb[:, 0], rgb[:, 1], rgb[:, 2]
    hue = np.where(mx == r, ((g - b) / span) % 6.0, np.where(mx == g, (b - r) / span + 2.0, (r - g) / span + 4.0)) / 6.0
    pick = (sat < GREY_SAT[1]) & ((sat < 0.06) | ((hue > GREY_HUE[0]) & (hue < GREY_HUE[1])))
    u = np.clip((sat - GREY_SAT[0]) / (GREY_SAT[1] - GREY_SAT[0]), 0.0, 1.0)
    gain = GREY_K + (LEG_K - GREY_K) * u * u * (3.0 - 2.0 * u)
    rgb[pick] *= gain[pick, None]
    px[:, :3] = rgb
    img.pixels.foreach_set(px.ravel())
    img.update()


def make():
    m = C.Model(NAME)
    _survey()
    # 속 몸의 호박빛 면 = 등딱지 금 밑에서 비치는 빛.
    for c, (h, s, v) in C.face_colors(MESHY_LOW):
        if 0.03 < h < 0.15 and s > 0.3 and v > 0.3 and _get(PART_AT, c) == "belly_geo":
            _put(PART_AT, c, "glow_crack")
    m.bone("root", (0, 0, 0))
    m.bone("body", (0, 0.15, 0.55), "root")
    m.bone("shell", (0, 0.2, 0.75), "body")
    m.bone("head", (0, -0.42, 0.62), "body")
    m.bone("sprouts", (0, 0.05, 1.3), "shell")
    m.bone("roots", (0.5, 0.3, 1.0), "shell")
    for n in LEGS:
        m.bone(f"leg_{n}", HIPS[n], "body")
    objs = m.external(MESHY_LOW, classify, MESHY_PARTS)
    for o in objs.values():
        o.data.transform(Matrix.Translation((SHIFT_X, 0.0, 0.0)))
    for leg, mid in HIND_MID.items():
        me = objs[f"leg_{leg}_geo"].data
        fat = Matrix.Translation(mid) @ Matrix.Diagonal((HIND_FAT, HIND_FAT, 1.0, 1.0)) @ Matrix.Translation([-a for a in mid])
        for v in me.vertices:
            if v.co.z < 0.62 and abs(v.co.x) > abs(mid[0]) - 0.16:
                v.co = fat @ v.co
    _darken(m.ext_img)
    m.build()
    acts(m)
    return m


def k(*parts, **bones):
    out = {}
    for p in parts:
        out.update(p)
    out.update(bones)
    return out


def leg(n, fwd=0.0, lift=0.0, back=0.0, s=1.0):
    """다리 하나: `fwd` = 발을 앞으로(도), `lift` = 발을 옆으로 들기, `back` = 발을 뒤로 차올리기(엉덩이 둘레로 숙이기), `s` = 길이 배율.
    옆으로 벌린 다리라 앞뒤는 수직축(Z), 들기는 앞뒤축(Y) 둘레 — 왼쪽(+X)과 오른쪽은 부호가 반대다."""
    sx = 1.0 if n.endswith("l") else -1.0
    return {f"leg_{n}": {"r": (back, -sx * lift, -sx * fwd), "s": s}}


def legs(**kw):
    """legs(fl=(앞, 들기[, 차올리기[, 배율]]), …) — 안 적은 다리는 쉬는 자세."""
    out = {}
    for n in LEGS:
        out.update(leg(n, *kw.get(n, (0.0, 0.0))))
    return out


def tripod(a, b, front=1.0):
    """세 발씩 번갈아(왼앞 · 오른가운데 · 왼뒤 = a, 나머지 = b): a · b = (앞, 들기). 앞다리의 들기는 `front`배(공을 미는 발)."""
    fa, fb = (a[0], a[1] * front), (b[0], b[1] * front)
    return legs(fl=fa, mr=a, bl=a, fr=fb, ml=b, br=b)


def acts(m):
    # 숨: 등딱지가 조금 부풀고 머리가 느리게 기웃거린다. 싹이 흔들리고, 앞발 하나가 한 번 까딱인다.
    m.action("idle", 2.4, [
        (0.0, k(legs(), shell={"s": 1.0}, head={"r": (0, 0, -3)}, sprouts={"r": (0, -4, 0)})),
        (1.2, k(legs(), shell={"s": (1.012, 1.012, 1.025)}, head={"r": (4, 0, 4)}, sprouts={"r": (3, 5, 0)},
                roots={"r": (0, 1.5, 0)})),
        (1.7, k(legs(fl=(10, 16)), head={"r": (2, 0, 2)})),
        (1.95, k(legs(), head={"r": (1, 0, 0)})),
    ], loop=True)

    # 미는 걸음(0.6초 고리): 세 발씩 번갈아. 코를 숙이고(몸 +4° · 머리 +8°) 앞발은 높이 든다 — 공이 있을 때는 공을 밀고, 없을 때는
    # 그냥 종종걸음으로 읽힌다. 등딱지는 디딘 쪽으로 기우뚱, 싹은 걸음마다 뒤로 젖혀진다.
    nose = {"r": (4, 0, 0)}
    m.action("walk", 0.6, [
        (0.0, k(tripod((18, 0), (-18, 0)), body={"r": (4, -3, 0)}, head={"r": (8, 0, -4)}, sprouts={"r": (-6, 0, 0)})),
        (0.15, k(tripod((0, 0), (0, 16), front=1.6), root={"l": (0, 0, 0.025)}, body=nose, head={"r": (5, 0, 0)},
                 shell={"r": (0, 2, 0)}, sprouts={"r": (2, 0, 0)})),
        (0.3, k(tripod((-18, 0), (18, 0)), body={"r": (4, 3, 0)}, head={"r": (8, 0, 4)}, sprouts={"r": (-6, 0, 0)})),
        (0.45, k(tripod((0, 16), (0, 0), front=1.6), root={"l": (0, 0, 0.025)}, body=nose, head={"r": (5, 0, 0)},
                 shell={"r": (0, -2, 0)}, sprouts={"r": (2, 0, 0)})),
    ], loop=True)

    # 굴리기 예고(1.0초 = `charge_tele`, 렌더는 85%까지 들고 버티다 마지막 순간 끝까지): 뒤로 물러 웅크리고(0.25) 뒷발로 땅을
    # 긁어(0.55) 뿔을 낮추고 앞발을 공에 올린 채 버틴다(0.85) → 박차고 나간다(1.0).
    m.action("charge_windup", 1.0, [
        (0.0, k(legs())),
        (0.25, k(legs(bl=(14, 0), br=(14, 0)), root={"l": (0, 0.10, -0.03)}, body={"r": (-5, 0, 0)}, head={"r": (4, 0, 0)},
                 sprouts={"r": (8, 0, 0)})),
        (0.55, k(legs(bl=(-22, 16), br=(8, 0), fl=(10, 14), fr=(10, 14)), root={"l": (0, 0.20, -0.04)},
                 body={"r": (6, 2, 0)}, head={"r": (14, 0, 0)}, sprouts={"r": (-4, 0, 0)})),
        (0.7, k(legs(bl=(12, 0), br=(-22, 16), fl=(18, 22), fr=(18, 22)), root={"l": (0, 0.24, -0.05)},
                body={"r": (8, -2, 0)}, head={"r": (17, 0, 0)}, sprouts={"r": (4, 0, 0)})),
        (0.85, k(legs(bl=(22, -8), br=(22, -8), ml=(10, -4), mr=(10, -4), fl=(26, 32), fr=(26, 32)),
                 root={"l": (0, 0.27, -0.06)}, body={"r": (9, 0, 0)}, head={"r": (20, 0, 0)},
                 shell={"s": (1.03, 1.03, 0.96)}, sprouts={"r": (10, 0, 0)})),
        (1.0, k(legs(bl=(-32, 0), br=(-32, 0), ml=(-20, 0), mr=(-20, 0), fl=(12, 22), fr=(12, 22)),
                root={"l": (0, -0.18, -0.04)}, body={"r": (9, 0, 0)}, head={"r": (16, 0, 0)}, sprouts={"r": (-18, 0, 0)})),
    ], linear=(0.85,))

    # 굴리기(0.4초 고리, 렌더가 1.5배로 튼다): 뿔을 낮춘 채 큰 보폭의 종종걸음 — 등딱지가 덜컹이고 싹이 뒤로 눕는다.
    tilt = {"r": (9, 0, 0)}
    m.action("charge", 0.4, [
        (0.0, k(tripod((28, 0), (-28, 0)), root={"l": (0, 0, -0.03)}, body={"r": (9, -4, 0)}, head={"r": (16, 0, -3)},
                shell={"r": (0, 3, 0)}, sprouts={"r": (-18, 0, 0)})),
        (0.1, k(tripod((0, 0), (0, 22), front=1.4), root={"l": (0, 0, 0.03)}, body=tilt, head={"r": (13, 0, 0)},
                sprouts={"r": (-12, 0, 0)})),
        (0.2, k(tripod((-28, 0), (28, 0)), root={"l": (0, 0, -0.03)}, body={"r": (9, 4, 0)}, head={"r": (16, 0, 3)},
                shell={"r": (0, -3, 0)}, sprouts={"r": (-18, 0, 0)})),
        (0.3, k(tripod((0, 22), (0, 0), front=1.4), root={"l": (0, 0, 0.03)}, body=tilt, head={"r": (13, 0, 0)},
                sprouts={"r": (-12, 0, 0)})),
    ], loop=True)

    # 뒷발 차기(1.2초 — render STRIKE_KEYS ("seedroller", "slam", 0.9, 1.0)): 제자리에서 반 바퀴 돌아 꽁무니를 겨누고(0.75) 엉덩이를
    # 치켜든 채 뒷다리를 배 밑으로 당겨 버틴다(0.9 정점) → 두 뒷다리를 뒤로 뻗어 찬다(1.0 = 맞는 틱, 몸이 그쪽으로 밀린다) → 찬 힘으로
    # 남은 반 바퀴를 마저 돌아(1.2) 낮게 내려앉는다 — 휘두름(0.2초)이 끝나는 자세 = `recover`의 첫 자세.
    # 돌기 = root의 수직축(가운데 = 원점). 한 구간이 90° 안쪽이라 도는 쪽이 갈리지 않는다.
    # 뒷다리는 한 마디짜리라 돌리기만 해서는 꽁무니 밖으로 0.14m밖에 안 나온다 → 차는 순간 1.5배로 늘인다(당길 때는 0.9배로 움츠림).
    low = dict(root={"l": (0, 0, -0.08)}, body={"r": (3, 0, 0)}, head={"r": (12, 0, 0)}, shell={"s": (1.04, 1.04, 0.94)},
               sprouts={"r": (10, 0, 0)})
    splay = legs(fl=(0, -6), fr=(0, -6), ml=(0, -8), mr=(0, -8), bl=(0, -8), br=(0, -8))
    cock = legs(bl=(34, 26, 0, 0.9), br=(34, 26, 0, 0.9), ml=(-10, -6), mr=(-10, -6), fl=(-14, -4), fr=(-14, -4))
    kick = legs(bl=(-50, 52, 0, 1.5), br=(-50, 52, 0, 1.5), ml=(-16, -8), mr=(-16, -8), fl=(-20, 4), fr=(-20, 4))
    back = legs(bl=(-40, 40, 0, 1.3), br=(-40, 40, 0, 1.3), ml=(-12, -6), mr=(-12, -6), fl=(-14, 2), fr=(-14, 2))
    m.action("slam", 1.2, [
        (0.0, k(legs())),
        (0.2, k(tripod((0, 14), (0, 0)), root={"r": (0, 0, 40), "l": (0, 0, -0.04)}, body={"r": (0, -5, 0)},
                head={"r": (6, 0, 10)}, sprouts={"r": (0, 8, 0)})),
        (0.4, k(tripod((0, 0), (0, 14)), root={"r": (0, 0, 100), "l": (0, 0.03, -0.02)}, body={"r": (4, -6, 0)},
                head={"r": (8, 0, 12)}, sprouts={"r": (0, 12, 0)})),
        (0.6, k(tripod((0, 12), (0, 0)), root={"r": (0, 0, 160), "l": (0, 0.06, -0.02)}, body={"r": (6, -3, 0)},
                head={"r": (6, 0, 6)}, sprouts={"r": (4, 6, 0)})),
        (0.75, k(cock, root={"r": (0, 0, 180), "l": (0, 0.10, 0.0)}, body={"r": (10, 0, 0)}, head={"r": (-4, 0, 0)},
                 sprouts={"r": (8, 0, 0)})),
        (0.9, k(cock, root={"r": (0, 0, 180), "l": (0, 0.14, 0.02)}, body={"r": (13, 0, 0), "s": (1.03, 0.97, 1.0)},
                head={"r": (-6, 0, 0), "l": (0, 0.04, 0)}, shell={"s": (1.02, 1.02, 0.98)}, sprouts={"r": (12, 0, 0)})),
        (1.0, k(kick, root={"r": (0, 0, 180), "l": (0, -0.34, 0.10)}, body={"r": (17, 0, 0), "s": (0.98, 1.05, 1.0)},
                head={"r": (-8, 0, 0)}, sprouts={"r": (-20, 0, 0)})),
        (1.05, k(back, root={"r": (0, 0, 184), "l": (0, -0.36, 0.08)}, body={"r": (15, 0, 0)}, head={"r": (-6, 0, 0)},
                 sprouts={"r": (-10, 0, 0)})),
        (1.12, k(tripod((0, 10), (0, 10)), root={"r": (0, 0, 270), "l": (0, -0.14, 0.02)}, body={"r": (10, 6, 0)},
                 head={"r": (8, 0, -10)}, sprouts={"r": (0, -14, 0)})),
        (1.2, k(splay, root={"r": (0, 0, 360), "l": (0, 0, -0.08)}, **{b: v for b, v in low.items() if b != "root"})),
    ], linear=(0.9,))

    # 숨 고르기(0.9초 — 차기 · 굴리기 뒤): 낮게 내려앉아 있다가 등딱지를 한 번 털고 일어선다.
    m.action("recover", 0.9, [
        (0.0, k(splay, **low)),
        (0.3, k(splay, root={"l": (0, 0, -0.07)}, body={"r": (2, 0, 0)}, head={"r": (10, 0, 4)},
                shell={"r": (0, 0, 5), "s": (1.03, 1.03, 0.95)}, sprouts={"r": (6, 6, 0)})),
        (0.5, k(legs(), root={"l": (0, 0, -0.03)}, head={"r": (6, 0, -4)}, shell={"r": (0, 0, -4)}, sprouts={"r": (0, -6, 0)})),
        (0.9, k(legs(), head={"r": (0, 0, -3)}, sprouts={"r": (0, -4, 0)})),
    ])

    # 휘청(0.4초 — 렌더는 휘청이는 동안 30%(0.12초) 자세로 멈춘다): 뒤로 밀리며 코가 들리고 다리가 벌어진다.
    m.action("hurt", 0.4, [
        (0.0, k(legs())),
        (0.12, k(legs(fl=(10, 22), fr=(10, 22), ml=(0, 14), mr=(0, 14), bl=(-10, 6), br=(-10, 6)),
                 root={"l": (0, 0.14, 0.03)}, body={"r": (-11, 7, 0)}, head={"r": (-8, 0, 8), "l": (0, 0.05, 0)},
                 shell={"r": (0, 0, 5)}, sprouts={"r": (20, 0, 0)}, roots={"r": (0, 4, 0)})),
        (0.4, k(legs(), head={"r": (0, 0, -3)}, sprouts={"r": (0, -4, 0)})),
    ])

    # 나동그라짐(2.5초 = `SEED_SPILL` — 씨앗이 깨졌을 때): 오른쪽으로 굴러 등으로 눕고(0.32 — 뿌리 그루터기가 있는 왼쪽 어깨가 위로
    # 넘어간다) 여섯 다리를 허우적대며 등딱지로 까딱거리다(~1.9) 크게 한 번 반동을 주고(2.0) 굴러 온 길로 되넘어가 선다(2.4).
    # root는 원점 둘레로 돈다 → 몸 가운데(0, 0.1, 0.75)가 놓일 자리에서 거꾸로 셈한 만큼 옮긴다(누우면 등 꼭대기 1.46이 땅에 닿게).
    def lie(roll, x=-0.5, z=1.46):
        return {"r": (0, roll, 0), "l": (x, 0, z)}

    spill = [
        (0.0, k(legs())),
        (0.14, k(legs(fl=(0, 30), fr=(0, 30), ml=(0, 30), mr=(0, 30), bl=(0, 24), br=(0, 24)),
                 root={"r": (0, -100, 0), "l": (0.29, 0, 1.05)}, head={"r": (-10, 0, 0)}, sprouts={"r": (0, 20, 0)})),
        (0.32, k(tripod((20, 20), (-20, 0)), root=lie(-186), head={"r": (-16, 0, 6)}, shell={"s": (1.04, 1.04, 0.94)})),
        (0.42, k(tripod((-10, 0), (10, 20)), root=lie(-176, z=1.52), head={"r": (-12, 0, -4)})),
    ]
    t, flip = 0.55, 1.0
    while t < 1.9:
        a, b = ((24, 24), (-24, 0)) if flip > 0 else ((-24, 0), (24, 24))
        spill.append((round(t, 2), k(tripod(a, b), root=lie(-180 + 12 * flip), head={"r": (-14, 0, 9 * flip)},
                                    body={"r": (0, 0, 3 * flip)})))
        t += 0.15
        flip = -flip
    spill += [
        (1.9, k(tripod((26, 26), (26, 26)), root=lie(-150), head={"r": (-10, 0, -8)})),
        (2.02, k(tripod((-20, 0), (-20, 0)), root=lie(-205, x=-0.6), head={"r": (-18, 0, 8)})),
        (2.2, k(legs(fl=(0, 26), fr=(0, 26), ml=(0, 26), mr=(0, 26), bl=(0, 20), br=(0, 20)),
                root={"r": (0, -95, 0), "l": (0.30, 0, 0.98)}, head={"r": (-6, 0, 0)}, sprouts={"r": (0, 16, 0)})),
        (2.36, k(splay, root={"r": (0, 6, 0), "l": (0, 0, -0.07)}, body={"r": (3, 0, 0)}, head={"r": (10, 0, 0)},
                 shell={"s": (1.04, 1.04, 0.94)}, sprouts={"r": (0, -14, 0)})),
        (2.5, k(legs(), head={"r": (0, 0, -3)}, sprouts={"r": (0, -4, 0)})),
    ]
    m.action("spill", 2.5, spill)

    # 깨어남(2.4초 — 0 = 엎드려 잠든 자세, 필드 보스는 제 시계 `Enemy::stand`로 일어선다): 배를 땅에 대고 다리를 옆으로 접고,
    # 머리는 등딱지 밑으로, 싹은 앞으로 누워 있다 → 싹이 서고 머리가 나오고(0.9) 다리가 땅을 짚고(1.3) 밀어 일어나(1.9) 한 번 턴다.
    tucked = legs(fl=(0, 34), fr=(0, 34), ml=(0, 36), mr=(0, 36), bl=(8, 34), br=(8, 34))
    m.action("wake", 2.4, [
        (0.0, k(tucked, root={"l": (0, 0, -0.24)}, head={"r": (22, 0, 0), "l": (0, 0.07, -0.04)},
                shell={"s": (1.03, 1.03, 0.97)}, sprouts={"r": (34, 0, 0), "s": 0.85})),
        (0.5, k(tucked, root={"l": (0, 0, -0.24)}, head={"r": (22, 0, 0), "l": (0, 0.07, -0.04)},
                shell={"s": (1.03, 1.03, 0.97)}, sprouts={"r": (30, 0, 0), "s": 0.85})),
        (0.9, k(tucked, root={"l": (0, 0, -0.23)}, head={"r": (10, 0, 6), "l": (0, 0.02, -0.01)},
                shell={"s": (1.02, 1.02, 0.99)}, sprouts={"r": (8, 4, 0), "s": 1.0})),
        (1.3, k(legs(fl=(8, 22), fr=(8, 22), ml=(0, 24), mr=(0, 24), bl=(0, 24), br=(0, 24)), root={"l": (0, 0, -0.17)},
                body={"r": (0, 4, 0)}, head={"r": (4, 0, -6)}, sprouts={"r": (-4, -4, 0)})),
        (1.9, k(legs(fl=(0, -4), fr=(0, -4), ml=(0, -4), mr=(0, -4), bl=(0, -4), br=(0, -4)), root={"l": (0, 0, 0.03)},
                body={"r": (-3, 0, 0)}, head={"r": (-6, 0, 0)}, sprouts={"r": (-8, 0, 0)})),
        (2.1, k(legs(), shell={"r": (0, 0, 5)}, head={"r": (0, 0, 4)}, sprouts={"r": (0, 8, 0)})),
        (2.22, k(legs(), shell={"r": (0, 0, -4)}, head={"r": (0, 0, -5)}, sprouts={"r": (0, -8, 0)})),
        (2.4, k(legs(), head={"r": (0, 0, -3)}, sprouts={"r": (0, -4, 0)})),
    ])


PREVIEWS = [("idle", 0.0, ""), ("slam", 1.0, "_kick"), ("spill", 1.0, "_spill")]
CHECK = [("walk", 0.0), ("walk", 0.15), ("walk", 0.3), ("charge_windup", 0.55), ("charge_windup", 0.85), ("charge_windup", 1.0),
         ("charge", 0.0), ("charge", 0.1), ("slam", 0.4), ("slam", 0.9), ("slam", 1.0), ("slam", 1.12), ("slam", 1.2),
         ("recover", 0.3), ("hurt", 0.12), ("spill", 0.14), ("spill", 0.32), ("spill", 0.7), ("spill", 0.85), ("spill", 2.02),
         ("spill", 2.2), ("wake", 0.0), ("wake", 0.9), ("wake", 1.3), ("wake", 1.9)]
SIDE = [("idle", 0.0), ("slam", 0.9), ("slam", 1.0), ("charge_windup", 0.85), ("charge", 0.0), ("spill", 0.7),
        ("wake", 0.0), ("walk", 0.15), ("hurt", 0.12)]
VIEWS = ((0, 5, "front"), (-90, 5, "right"), (90, 5, "left"), (180, 10, "back"), (-40, 30, "q"), (0, 89, "top"))


def build(models_dir=C.MODELS_DIR, preview_dir=C.PREVIEW_DIR, check_dir=None):
    m = make()
    path = m.export(models_dir)
    for act, t, suffix in PREVIEWS:
        m.preview(os.path.join(preview_dir, f"{NAME}{suffix}.png"), act, t, yaw=-50)
    if check_dir:
        for yaw, elev, tag in VIEWS:
            m.preview(os.path.join(check_dir, f"{NAME}_view_{tag}.png"), "idle", 0.0, yaw=yaw, elev=elev, size=480)
        frame = m.preview(os.path.join(check_dir, f"{NAME}_frame.png"), "idle", 0.0, yaw=-60, elev=20)
        frame = (frame[0], frame[1] * 1.35)
        for act, t in CHECK:
            m.preview(os.path.join(check_dir, f"{NAME}_{act}_{int(round(t * 100)):03d}.png"), act, t, size=440, yaw=-60, elev=20,
                      frame=frame)
        for act, t in SIDE:
            m.preview(os.path.join(check_dir, f"{NAME}_side_{act}_{int(round(t * 100)):03d}.png"), act, t, size=440, yaw=-90, elev=4,
                      frame=frame)
    return path


if __name__ == "__main__":
    md, pd = C.out_dirs()
    build(md, pd, os.environ.get("KR_CHECK_DIR"))
