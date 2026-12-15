"""쥔 것(뿌리의 안쪽의 문지기 — 0386 7절, 몸 0387).

Meshy 몸 — 싸움터 가운데 바닥에서 솟은 큰 뿌리 손: 땋은 뿌리 기둥(손목 · 팔뚝)이 바닥에서 올라와 둥근 손등(손바닥 쪽은 바닥을 본다)으로
굽고, 손가락 다섯이 손등 둘레에서 바닥으로 내려와 끝(옅은 실빛)이 바닥을 움켜쥔다 — 손가락마다 줄을 하나씩 쥐고 놓지 않는 손.
무엇을 쥐었는지는 그리지 않는다(줄은 바닥의 뿌리줄 — 렌더가 마디에서 손가락 끝까지 긋는다). 손등의 금 안에 호박빛(`glow_core`).
높이 3.0m. 원본 `tools/art/sources/meshy/grasp_v1.glb`(나노바나나 그림 `tools/art/sources/ai/knellroot/grasp_v1_front.png` → Meshy API v2
`meshy-t2` + `meshy-n1`, 삼각형 3,500) → `meshy_convert.py ... 3.0 4200 256`(줄이지 않고 통과).

Meshy가 손가락을 여섯 개 냈다 — 하나(가장 앞 가운데의 것)를 버리고 다섯을 싸움터의 마디 쪽으로 돌려 앉힌다: 손가락 하나 = 줄 하나
(`stage/inner.rs` 마지막 구역의 뿌리줄 다섯 — 손에서 본 마디의 방위 `FINGER_BEARINGS`, 렌더의 `GRASP_FINGER_BEARINGS`와 같고 시험
`the_grasp_fingers_point_at_the_inner_knots`가 본다). 손목은 마디가 없는 남쪽(문 · 카메라 쪽)을 본다. 한 덩이로 와서 자리로 가른다:
손가락(손등 축에서 `FINGER_CUT`보다 멀고 손가락 끝 방위의 `FINGER_ARC` 안 — 손목 기둥은 빼고) · 손바닥(나머지 — 손등과 손목 기둥).
자른 자리는 부채꼴로 메운다(`_close_cuts` — 손가락이 펴지면 구멍이 보였다). 텍스처는 어둡게 누르지 않는다(손가락 끝의 실빛이 쥔 줄로
읽혀야 한다 — 몸은 이미 짙은 보라).

**손바닥은 튕기는 몸, 손가락은 노리는 것**(0386 7절): 손바닥 · 손목은 한 덩이로 움직이고 손가락은 저마다 제 마디(뿌리)에서 돈다.
펴지는 손가락은 부분 동작 `open_<k>`(그 손가락의 채널만 — 렌더가 마디의 닳음만큼 조금 들썩이다가 펴지면 끝까지 튼다): 손가락 끝이
바닥을 떠나 바깥으로 들려 쥔 줄을 놓는다. 다 펴지면(`Unclasp`) `release`: 빈 손이 손목째 바닥으로 가라앉아 손가락을 편 채 눕는다.

뼈: root → palm(손목 기둥의 밑 — 손째 젖히고 내리친다) → finger_0 … finger_4(손가락 밑동의 마디, 방위 차례: 동 · 남동 · 남서 ·
서 · 북). 캐릭터의 왼쪽 = +X, 앞(남) = -Y — 렌더는 쥔 것을 늘 같은 쪽으로 그린다(`facing`을 쓰지 않는다).

동작(길이는 `species::GRASP`의 수에 맞춘다): idle 2.0↻ · slam 1.5(`Atk::Smash` 손바닥 내려치기 — 정점 0.9 · 맞음 1.0, 손가락은 쥔 채
손등만 젖혔다 내리친다) · wave 1.6(`Atk::Wave` 2단계의 누르기 — 정점 1.0 · 맞음 1.12: 손등이 부풀었다 바닥을 눌러 뿌리 고리를 낸다) ·
recover 1.4 · hurt 0.4 · wake 2.0(0 = 손목이 바닥에 반쯤 묻혀 손등이 늘어진 것 — 2단계 전환은 렌더가 거꾸로 튼다) · release 1.2(펴진 손이
눕는다 — 끝 자세에서 멈춘다) · open_0 … open_4 0.5(부분).

    blender --background --python tools/art/blender/grasp.py
"""
import colorsys
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as C  # noqa: E402
import hermit as H  # noqa: E402  (덩이 나누기 · GLB 삼각형 읽기를 같이 쓴다)
import wanderer as W  # noqa: E402  (열린 가장자리 오므리기)

NAME = "grasp"

MESHY_LOW = os.path.join(C.REPO, "tools", "art", "sources", "meshy", "grasp_v1_low.glb")
FINGERS = 5
MESHY_PARTS = {"palm_geo": "palm", "glow_core": "palm",
               **{f"finger_{k}_geo": f"finger_{k}" for k in range(FINGERS)}}
# 원본 자리(줄인 메시 — 높이 3.0m, 블렌더 축): 손등 축 `AXIS`(손가락이 퍼지는 가운데), 손목 기둥의 가운데 `COLUMN`(손등 뒤 — +Y).
AXIS = (0.0, 0.2)
COLUMN = (0.1, 1.25)
COLUMN_R = 0.6
COLUMN_TOP = 2.1  # 이 밑의 기둥 = 손목(위는 손등으로 굽는다)
# 원본 손가락 끝(바닥에 닿은 옅은 끝) 여섯 — 방위(북 = +Y에서 시계 방향) 300 · 61 · 120 · 212 · 197 · 166.
TIPS = [(-1.75, 1.2), (1.65, 1.1), (1.55, -0.7), (-1.05, -1.5), (-0.65, -1.95), (0.55, -1.95)]
DROP = 4  # 버리는 손가락(가장 앞 가운데 — 셋째와 15° 붙어 있다)
FINGER_CUT = 1.1  # 손등 축에서 이보다 멀면 손가락(손등의 둘레 · 기둥은 손바닥에 남는다)
CRACK = (-0.4, 0.0, -0.75, -0.15, 2.35)  # 손등의 금(원본 x · y 범위, z 밑)
FINGER_ARC = 24.0  # 손가락 끝 방위에서 이 안(도)
TURN = 180.0  # 몸 전체를 돌린다 — 손목(원본 방위 5°)이 남쪽으로
# 손가락 k가 가리킬 마디의 방위(도 — 손에서 본 `stage/inner.rs` 마지막 구역의 마디: 동 (4, -1) · 남동 (5, 4) · 남서 (-5, 4) ·
# 서 (-4, -1) · 북 (-2, -7) m). 렌더의 `GRASP_FINGER_BEARINGS`와 같다.
FINGER_BEARINGS = (76.0, 128.7, 231.3, 284.0, 344.1)
# 원본 손가락(번호) → finger_k: 돌린 뒤 가장 가까운 마디(동 ← 3 · 남동 ← 0 · 남서 ← 1 · 서 ← 2 · 북 ← 5).
SOURCE = (3, 0, 1, 2, 5)
PALM_PIVOT = (0.0, -1.0, 0.0)  # 손목 기둥의 밑(돌린 뒤 — 바닥에서 손째 젖히고 내리친다: 손목과 손등을 가르면 젖힐 때 이음매가 벌어졌다)
OPEN_DROOP = 8.0  # 펴진 손가락이 바깥으로 수평에서 이만큼 처진다(도)
RELEASE_SINK = 1.7  # 놓인 손이 가라앉는 깊이(m) — 손가락 밑동이 바닥 가까이

PIVOTS = {}  # finger_k → 밑동(마디)의 자리(돌린 뒤)
ANGLES = {}  # finger_k → (편 각, 누운 각)(도 — 바깥쪽 위로 드는 각)


def _bearing(x, y):
    return math.degrees(math.atan2(x, y)) % 360.0


def _gap(a, b):
    return abs((a - b + 180.0) % 360.0 - 180.0)


def _ember(c, h, s):
    """손등의 금 안의 호박빛(원본 자리 · 색): 금 둘레의 따뜻한 칸."""
    x, y, z = c
    return CRACK[0] < x < CRACK[1] and CRACK[2] < y < CRACK[3] and z > CRACK[4] and (h < 0.07 or h > 0.93) and s > 0.3


TIP_BEARINGS = [_bearing(x - AXIS[0], y - AXIS[1]) for x, y in TIPS]


def _part_at(c):
    """원본 자리 → 부위(색은 뒤에): 손가락 i · 손바닥(손등 + 손목 기둥 — 한 덩이로 움직인다)."""
    x, y, z = c
    if math.hypot(x - COLUMN[0], y - COLUMN[1]) < COLUMN_R and z < COLUMN_TOP:
        return "palm"
    dx, dy = x - AXIS[0], y - AXIS[1]
    if math.hypot(dx, dy) > FINGER_CUT:
        b = _bearing(dx, dy)
        i = min(range(len(TIPS)), key=lambda k: _gap(b, TIP_BEARINGS[k]))
        if _gap(b, TIP_BEARINGS[i]) < FINGER_ARC:
            return i
    return "palm"


def _name(part):
    if part == "palm":
        return "palm_geo"
    if part == DROP:
        return "drop"
    return f"finger_{SOURCE.index(part)}_geo"


def _build_lookup(path):
    tris = H._triangles(path)
    cols = C.face_colors(path)
    assert len(tris) == len(cols), (len(tris), len(cols))
    H.LOOKUP.clear()
    count = {}
    for isl in H._islands(tris):
        pts = [p for t in isl for p in tris[t]]
        mid = [sum(p[a] for p in pts) / len(pts) for a in range(3)]
        whole = _part_at(mid) if len(isl) < 300 else None  # 떨어진 잔가지(마디의 뿌리 조각)는 덩이째
        for t in isl:
            c, (h, s, v) = cols[t]
            part = whole if whole is not None else _part_at(c)
            p = _name(part)
            if p == "palm_geo" and _ember(c, h, s):
                p = "glow_core"
            H.LOOKUP.setdefault(H._key(c), []).append((c, p))
            count[p] = count.get(p, 0) + 1
    return count


def _close_cuts(o):
    """부위의 자른 자리(열린 가장자리)마다 가운데에 점 하나를 두고 부채꼴로 메운다. 오므리기(`wanderer._pinch`)는 가장자리의 점을 한
    점으로 끌어 모아 큰 구멍(손등과 손가락 둘이 붙어 있던 자리 — 지름 1.3m)에서 손등의 테가 움푹 꺼졌다. 새 면은 이웃 면과 같은 감김
    (가장자리를 거꾸로 밟는다)이라 뒤집히지 않고, 색(UV)은 그 가장자리의 것을 그대로 쓴다."""
    import bmesh
    from mathutils import Vector
    bm = bmesh.new()
    bm.from_mesh(o.data)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-5)
    bm.verts.index_update()
    uv = bm.loops.layers.uv.active
    n = 0
    for edges, verts in W._boundary_loops(bm):
        ring = sorted(verts, key=lambda v: v.index)  # 집합의 차례는 돌릴 때마다 달라 가운데의 끝자리가 흔들렸다
        mid = bm.verts.new(sum((v.co for v in ring), Vector()) / len(ring))
        for e in edges:
            face = e.link_faces[0]
            a, b = e.verts
            la = next(lp for lp in face.loops if lp.vert == a)
            if la.link_loop_next.vert != b:  # 이웃 면은 a → b로 밟는다 — 새 면은 b → a
                a, b = b, a
                la = next(lp for lp in face.loops if lp.vert == a)
            lb = la.link_loop_next
            f = bm.faces.new((b, a, mid))
            f.smooth = face.smooth
            f.material_index = face.material_index
            ua, ub = la[uv].uv.copy(), lb[uv].uv.copy()
            for lp in f.loops:
                lp[uv].uv = ub if lp.vert == b else ua if lp.vert == a else (ua + ub) * 0.5
        n += 1
    bm.to_mesh(o.data)
    bm.free()
    W._flat_where_folded(o.data)
    return n


def _place(objs):
    """몸을 돌려 손등 축을 원점에, 손목을 남쪽으로 · 손가락을 저마다 제 마디 쪽으로. 밑동 · 각을 잰다."""
    from mathutils import Matrix, Vector
    centre = Matrix.Translation((-AXIS[0], -AXIS[1], 0.0))
    turn = Matrix.Rotation(math.radians(-TURN), 4, "Z")  # 블렌더의 +Z 돌림은 시계 반대 — 방위는 시계 방향
    for o in objs.values():
        o.data.transform(turn @ centre)
    for k in range(FINGERS):
        o = objs[f"finger_{k}_geo"]
        src = TIP_BEARINGS[SOURCE[k]] + TURN
        o.data.transform(Matrix.Rotation(math.radians(-(FINGER_BEARINGS[k] - src)), 4, "Z"))
        # 손으로 짚은 끝(`TIPS`)은 어림이다 — 돌린 뒤 실제 끝(축에서 가장 먼 점)의 방위를 재어 마저 맞춘다.
        far = max((v.co for v in o.data.vertices), key=lambda c: c.x * c.x + c.y * c.y)
        o.data.transform(Matrix.Rotation(math.radians(-(FINGER_BEARINGS[k] - _bearing(far.x, far.y))), 4, "Z"))
        vs = [v.co.copy() for v in o.data.vertices]
        rs = [math.hypot(v.x, v.y) for v in vs]
        r0 = min(rs)
        base = [v for v, r in zip(vs, rs) if r < r0 + 0.12]
        pivot = sum(base, Vector()) / len(base)
        tip = min(vs, key=lambda v: v.z)
        tip_r = math.hypot(tip.x, tip.y)
        piv_r = math.hypot(pivot.x, pivot.y)
        rest = math.degrees(math.atan2(tip.z - pivot.z, tip_r - piv_r))  # 밑동에서 끝으로(밑으로 굽어 음수)
        length = math.hypot(tip.z - pivot.z, tip_r - piv_r)
        lie_z = pivot.z - RELEASE_SINK
        lie = math.degrees(math.asin(max(-1.0, min(1.0, (0.03 - lie_z) / length))))
        PIVOTS[f"finger_{k}"] = tuple(pivot)
        ANGLES[f"finger_{k}"] = (-OPEN_DROOP - rest, lie - rest)
        far = max(vs, key=lambda c: c.x * c.x + c.y * c.y)
        print(f"[grasp] finger_{k} bearing {_bearing(far.x, far.y):.1f} far r {math.hypot(far.x, far.y):.2f} tip r {tip_r:.2f} pivot {tuple(round(a, 2) for a in pivot)}"
              f" rest {rest:.0f} open {ANGLES[f'finger_{k}'][0]:.0f} lie {ANGLES[f'finger_{k}'][1]:.0f}")


def lift(k, deg):
    """손가락 k를 제 밑동에서 바깥쪽 위로 `deg`도(음수 = 안으로 움켜쥔다) — 월드 축 오일러(도)."""
    from mathutils import Quaternion
    b = math.radians(FINGER_BEARINGS[k])
    axis = (math.cos(b), -math.sin(b), 0.0)  # 바깥(sin b, cos b) × 위
    e = Quaternion(axis, math.radians(deg)).to_euler("XYZ")
    return tuple(math.degrees(a) for a in e)


def fingers(*degs, rx=0.0):
    """손가락 다섯을 저마다 들고(degs — 하나면 다 같게), 손등의 젖힘 `rx`를 되돌려 손가락이 바닥을 쥔 채 남게 한다."""
    if len(degs) == 1:
        degs = degs * FINGERS
    out = {}
    from mathutils import Euler
    for k, d in enumerate(degs):
        e = Euler([math.radians(a) for a in lift(k, d)], "XYZ").to_quaternion()
        back = Euler((math.radians(-rx), 0.0, 0.0), "XYZ").to_quaternion()
        out[f"finger_{k}"] = {"r": tuple(math.degrees(a) for a in (back @ e).to_euler("XYZ"))}
    return out


def k(**bones):
    return bones


def with_(base, **more):
    out = dict(base)
    out.update(more)
    return out


REST = k(root={"l": (0, 0, 0)}, palm={"r": (0, 0, 0), "s": 1.0}, **fingers(0.0))


def palm(rx=0.0, rz=0.0, s=1.0, up=0.0, grip=0.0):
    """손등을 `rx`도 젖히고(+ = 앞(북)이 들린다) `rz`도 비틀고 `s`배로 부풀리고(고르게 — 손가락이 물려받아도 찌그러지지 않게) 몸째 `up`m 올린다. 손가락은 쥔 채 바닥에 남는다(`grip` =
    더 움켜쥐는 각)."""
    return with_(REST, root={"l": (0, 0, up)}, palm={"r": (rx, 0, rz), "s": s}, **fingers(-grip, rx=rx))


def acts(m):
    # 쉼 2.0↻: 손등이 숨처럼 부풀고, 손가락이 번갈아 조금씩 고쳐 쥔다(놓지 않는다).
    m.action("idle", 2.0, [
        (0.0, palm()),
        (0.7, with_(palm(rx=1.5, s=1.02), **fingers(-3, 0, -3, 0, -2, rx=1.5))),
        (1.4, with_(palm(rx=0.5, s=1.0), **fingers(0, -3, 0, -3, 0, rx=0.5))),
    ], loop=True)

    # 손바닥 내려치기 1.5(`Atk::Smash` — 둘레 원판, 정점 0.9 · 맞음 1.0): 손등을 높이 젖혀 들었다가(손가락은 쥔 채) 내리친다.
    rear = palm(rx=11, up=0.3, s=1.0, grip=6)
    m.action("slam", 1.5, [
        (0.0, palm()),
        (0.2, palm(rx=-2, up=-0.08, grip=4)),
        (0.7, rear),
        (0.9, palm(rx=13, up=0.38, s=1.0, grip=8)),
        (1.0, palm(rx=-4, up=-0.2, s=1.04, grip=-6)),
        (1.2, palm(rx=-2, up=-0.1, s=1.04, grip=-3)),
        (1.5, palm()),
    ], linear=(0.9,))

    # 누르기 1.6(`Atk::Wave` — 2단계, 정점 1.0 · 맞음 1.12): 손등이 부풀어 오르며 버티다가 손째 바닥을 눌러 뿌리 고리를 낸다.
    swell = palm(rx=3, up=0.3, s=1.05, grip=8)
    m.action("wave", 1.6, [
        (0.0, palm()),
        (0.6, swell),
        (1.0, palm(rx=4, up=0.38, s=1.07, grip=10)),
        (1.12, palm(rx=-2, up=-0.32, s=1.07, grip=-8)),
        (1.35, palm(rx=-1, up=-0.18, s=1.03, grip=-4)),
        (1.6, palm()),
    ], linear=(1.0,))

    # 쉼 1.4(`recover` — 내리친 뒤의 틈): 손등이 늘어졌다 천천히 돌아온다.
    m.action("recover", 1.4, [
        (0.0, palm(rx=-4, up=-0.2, s=1.04)),
        (0.4, palm(rx=-3, up=-0.14, s=1.04)),
        (1.0, palm(rx=-1, up=-0.03)),
        (1.4, palm()),
    ])

    # 맞음 0.4(손바닥에 튕긴 타 · 휘청): 손등이 움찔 비틀리고 손가락을 더 움켜쥔다.
    m.action("hurt", 0.4, [
        (0.0, palm()),
        (0.1, palm(rx=-3, rz=4, s=1.03, grip=8)),
        (0.4, palm()),
    ])

    # 깨어남 2.0(0 = 손목이 바닥에 반쯤 묻혀 손등이 앞으로 늘어진 것 — 손가락은 그래도 쥐고 있다) → 손목이 솟고 손등을 든다.
    m.action("wake", 2.0, [
        (0.0, palm(rx=-8, up=-0.9)),
        (0.6, palm(rx=-7, up=-0.8)),
        (1.3, palm(rx=2, up=0.12, grip=4)),
        (2.0, palm()),
    ])

    # 놓인 손 1.2(`Unclasp` — 다 펴진 뒤): 손가락을 편 채 손목째 바닥으로 가라앉아, 빈 손이 바닥에 엎드려 눕는다(끝 자세에서 멈춘다).
    def spread(i):  # 0 = 편 각, 1 = 누운 각
        return fingers(*[ANGLES[f"finger_{j}"][i] for j in range(FINGERS)])
    m.action("release", 1.2, [
        (0.0, with_(palm(), **spread(0))),
        (0.3, with_(palm(rx=2, up=0.08), **spread(0))),
        (0.9, with_(palm(rx=-1, up=-RELEASE_SINK * 0.9, s=1.04), **spread(1))),
        (1.2, with_(palm(up=-RELEASE_SINK, s=1.03), **spread(1))),
    ])

    # 펴지는 손가락 0.5(부분 — 그 손가락의 채널만): 바닥을 떠나 바깥으로 들린다.
    for j in range(FINGERS):
        a = ANGLES[f"finger_{j}"][0]
        m.action(f"open_{j}", 0.5, [
            (0.0, {f"finger_{j}": {"r": lift(j, 0.0)}}),
            (0.15, {f"finger_{j}": {"r": lift(j, a * 0.2)}}),
            (0.5, {f"finger_{j}": {"r": lift(j, a)}}),
        ])


def make():
    count = _build_lookup(MESHY_LOW)
    print("[grasp] part tris", dict(sorted(count.items())))
    m = C.Model(NAME)
    objs = m.external(MESHY_LOW, H.classify, MESHY_PARTS)
    _place(objs)
    for name, o in sorted(objs.items()):
        if name != "glow_core":
            print(f"[grasp] {name} closed {_close_cuts(o)} cuts")
    m.bone("root", (0, 0, 0))
    m.bone("palm", PALM_PIVOT, "root")
    for j in range(FINGERS):
        m.bone(f"finger_{j}", PIVOTS[f"finger_{j}"], "palm")
    m.build()
    acts(m)
    return m


PREVIEWS = [("idle", 0.0, ""), ("open_3", 0.5, "_open"), ("release", 1.2, "_release")]
CHECK = [("idle", 0.0), ("slam", 0.9), ("slam", 1.0), ("wave", 1.0), ("wave", 1.12), ("recover", 0.2), ("hurt", 0.1),
         ("wake", 0.0), ("wake", 1.3), ("release", 0.0), ("release", 0.6), ("release", 1.2)] + [(f"open_{j}", 0.5) for j in range(FINGERS)]


def build(models_dir=C.MODELS_DIR, preview_dir=C.PREVIEW_DIR, check_dir=None):
    m = make()
    path = m.export(models_dir)
    for act, t, suffix in PREVIEWS:
        m.preview(os.path.join(preview_dir, f"{NAME}{suffix}.png"), act, t, yaw=-30)
    if check_dir:
        for act, t in CHECK:
            for yaw in (-30, 150):
                m.preview(os.path.join(check_dir, f"{NAME}_{act}_{int(t * 100):03d}_{yaw}.png"), act, t, yaw=yaw, elev=30)
        for name, yaw, elev in (("front", 0, 12), ("side", -90, 12), ("back", 180, 12), ("top", 0, 89)):
            m.preview(os.path.join(check_dir, f"{NAME}_{name}.png"), None, 0.0, yaw=yaw, elev=elev)
    return path


if __name__ == "__main__":
    md, pd = C.out_dirs()
    build(md, pd, os.environ.get("KR_CHECK_DIR"))
