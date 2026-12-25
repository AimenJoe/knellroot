"""놓지 못한 실(뿌리 아래의 문지기 — 0392 5절, 이름은 가칭. 몸 0393).

Meshy 몸 — 곧은 뿌리를 끌어안고 잠든 실: 가장 짙은 보라의 굵은 실이 둥글게 감긴 몸, 그 위의 둥근 머리(뺨을 뿌리에 댄 채 — 감은 눈
둘은 옅은 라벤더 잿빛의 아래로 굽은 선), 뿌리를 감아 쥔 두 팔(왼팔이 위, 오른팔이 아래 — 뿌리를 한 바퀴 넘게 돈다), 가슴과 뿌리
사이의 호박빛(`glow_core`). 키 2.12 m. 원본 `tools/art/sources/meshy/holdfast_v1.glb`(나노바나나 그림
`tools/art/sources/ai/knellroot/holdfast_v1_b_front.png` — 설문 175-11의 안 B "안음" → Meshy API v2 `meshy-t2` + `meshy-n1`, 삼각형
3,500) → `meshy_convert.py ... 2.8 4200 256`(줄이지 않고 통과).

**곧은 뿌리는 이 몸에 없다**: 받은 메시의 기둥(비스듬히 선 잿빛 덩이)은 버린다. 뿌리는 `taproot.py`가 따로 깎고 렌더가 같은 자리에
세운다 — **이 모델의 원점이 뿌리의 축이다**(두 팔의 고리가 감싼 가운데). **마디 넷 · 가닥 넷도 이 몸에 없다**: 받은 메시의 다리 넷
(가닥 + 끝의 매듭 뭉치)은 버리고 몸을 바닥에 앉힌다 — 마디는 `holdfast_knot.py`의 모델을 렌더가 마디마다 세우고, 뿌리에서 마디로
가는 굵은 가닥은 렌더가 긋는다(높이 0.3 m 밑이면 아래팔의 고리 밑으로 나온다).

받은 메시는 덩이(45개)로 와서 덩이째 나눈다: 머리 = `head_geo`, 감긴 실 = `body_geo` · `coil_geo` · `ring_geo`(셋 다 뼈 `body`),
기둥 · 가닥 넷 · 매듭 뭉치 · 눈썹 덩이 = 버림. **두 팔은 새로 세운다**(`_build_arms`): 받은 메시의 팔은 감긴 실의 큰 덩이 둘이 기둥
바깥까지 돈 것이라 팔만 깨끗이 갈라지지 않았다(안쪽 면까지 한 덩이 — 자른 테가 톱니가 됐다). 그래서 그 덩이 둘은 뿌리 앞에서 곧게
잘라 뿌리 너머를 버리고(`_trim_coil`), 뿌리의 축을 가운데로 한 고리 둘을 **새 관으로 두른다**: 팔마다 위팔 `arm_*_geo` · 아래팔
`fore_*_geo`(여덟 모 관 — 손끝은 둥글게 오므리고, 팔꿈치에는 아래팔의 마디 공), 빛깔은 맨 밑의 고리(같은 실 · 같은 굵기)의 겉에서
정점마다 옮긴다(`_sampler`). 밑 고리를 그대로 잘라 쓰지 않는 까닭: 안쪽으로 말려 든 끝동과 열린 솔기가 호마다 딸려 와 메운 점이
뿌리 속에 찍혔다. **감은 눈**(`eyes_geo`)과 **호박빛**
(`glow_core`)은 스크립트로 깎는다 — 받은 256 px 텍스처의 눈은 흐린 줄 하나였고(60 px에서 안 읽혔다) 호박빛은 9면이 깊이 묻혀 있었다.

뼈: root(바닥) → body(감긴 몸의 밑 — 숨 쉬고 쏠린다) → head(목) · core(호박빛), root → arm_l → fore_l · arm_r → fore_r(어깨는 감긴
몸에 묻힌 자리, 팔은 몸이 아니라 **밑동에** 붙는다 — 몸이 쏠려도 팔은 뿌리를 쥐고 있다). 캐릭터의 왼쪽 = +X, 앞 = -Y. 렌더는 이
몸을 돌리지 않는다(`facing`을 쓰지 않는다 — 몸은 뿌리의 서쪽, 얼굴은 남쪽).

동작(**어느 수인지는 걸음 5 · 6이 정한다** — 길이는 첫 값, 이름은 `enemy_anim`이 고르는 것에 맞췄다):
- idle 4.8↻ 잠든 숨(아주 느리게) · wake 2.0(0 = 더 깊이 늘어져 잠든 것) · hurt 0.4(튕긴 타 — 움찔)
- wave 1.6 지나온 수의 고리(`Atk::Wave` — 예고 `HOLD_ACT_TELE` 1.0: 정점 1.0 · 맞음 1.12) · roots 1.6 솟는 줄(`Atk::Roots` — 같은 박자,
  서쪽으로 젖혔다 뿌리 쪽으로 누른다)
- pull_0 … pull_3 1.6 마디 k의 당김(0 … 1.0 = 예고 `HOLD_PULL_TELE`: 몸이 그 마디의 반대쪽으로 젖히며 조인다, 1.0 = 가닥이 뻗는 틱 —
  그 마디 쪽으로 쏠린다, 뒤는 되돌아옴). k = `Enemy::grip_knot_at`의 번호(0 남동 · 1 북동 · 2 북서 · 3 남서)
- rise 2.0 2단계의 조였다 풀리는 숨(`EState::Rise`가 고르는 이름 — 0 = 가장 조인 자세, 끝 = 쉬는 자세: 렌더가 앞 0.5초를 거꾸로 틀어
  조이고, `RISE_BURST`까지 버티다, 터지는 틱부터 앞으로 튼다 — 0.35에 한 번 크게 부풀었다 가라앉는다)
- release 3.2 두 팔이 펴진다(엔딩 — 마지막으로 한 번 조였다가, 천천히 벌어져 뿌리를 놓고, 끝에 늘어져 바닥에 놓인다. 끝 자세에서
  멈춘다) · rest 6.0↻ 놓인 뒤의 쉼(`release`의 끝 자세에서 더 느린 숨)
쓰러짐은 없다.

    blender --background --python tools/art/blender/holdfast.py
"""
import colorsys
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as C  # noqa: E402
import grasp as G  # noqa: E402  (자른 자리 메우기)
import hermit as H  # noqa: E402  (덩이 나누기 · GLB 삼각형 읽기를 같이 쓴다)
import taproot as T  # noqa: E402  (미리보기에 세울 곧은 뿌리)

NAME = "holdfast"

MESHY_LOW = os.path.join(C.REPO, "tools", "art", "sources", "meshy", "holdfast_v1_low.glb")
MESHY_PARTS = {"body_geo": "body", "coil_geo": "body", "ring_geo": "body", "head_geo": "head"}
# 원본 자리(줄인 메시 — 높이 2.8 m(기둥 끝), 블렌더 축): 기둥의 축은 팔 높이(z 1.3)에서 `AXIS`, 감긴 몸의 가운데(빈 속) `BODY`.
AXIS = (0.26, -0.35)
BODY = (-0.25, 0.22)
ARM_CUT = -0.04  # 큰 고리 둘은 몸 → 뿌리 쪽으로 뿌리의 축에서 이만큼(m) 지난 데서 자른다(몸의 둥근 테 바로 밖 — 그 너머는 버린다)
SIT = 0.63  # 원본의 맨 밑 고리가 떠 있던 높이(가닥 넷 위) — 이만큼 내려 바닥에 앉힌다
TURN = 25.0  # 뿌리의 축을 두고 돌린다(도, 위에서 보아 시계 반대) — 몸이 뿌리의 왼쪽(서)으로, 얼굴이 남쪽에서 뿌리 쪽으로 조금
SCALE = 1.15  # 받은 크기의 배 — 원본 기둥(반지름 0.28)이 `taproot.RADIUS`가 된다

# 두 팔(옮긴 뒤의 자리 — m · 도): 뿌리의 축을 가운데로 한 고리, 가운데 줄의 반지름 `ARM_R`(뿌리 0.32 + 실의 반지름 — 조금 묻힌다).
ARM_R = 0.5
ARM_TUBE = 0.17  # 팔의 실의 반지름(받은 밑 고리의 굵기 — 안쪽 테 0.33이 뿌리에 닿는다)
ARM_LINE = 0.535  # 받은 밑 고리(옮긴 뒤)의 가운데 줄의 반지름 — 빛깔을 옮겨 올 때 이것을 `ARM_R`에 맞춘다
ARM_SIDES, ARM_STEP = 8, 13.0  # 관의 모 수 · 한 마디의 각(도)
ARM_Z = (1.02, 0.68)  # 왼팔(위) · 오른팔(아래)의 높이
ARM_TILT = 5.0  # 고리를 조금 기울인다(몸 쪽 축으로)
ARM_FROM, ARM_ELBOW, ARM_TO = 38.0, 140.0, 238.0  # 몸 쪽에서 잰 각: 어깨 · 팔꿈치 · 손끝(뿌리 너머 180도를 지나 겹친다)

# 감은 눈(머리의 가운데에서 본 각 — 도): 얼굴이 보는 쪽에서 좌우로 `EYE_GAP`, 너비 `EYE_W`, 높이 `EYE_EL`, 가운데가 `EYE_SAG`만큼 처진다.
EYE_GAP, EYE_W, EYE_EL, EYE_SAG = 21.0, 26.0, 1.0, 8.0
EYE_R = (0.02, 0.036, 0.04, 0.036, 0.02)  # 선의 굵기(반지름 m) — 60 px로 줄여도 한 점은 남는다
EYE_MAT = "k_bone"
# 호박빛(옮긴 뒤의 자리): 가슴과 뿌리 사이, 왼팔의 어깨 위 · 턱 밑.
CORE_AT = (-0.34, -0.26, 1.2)
# 놓인 뒤 두 팔이 벌어지는 각(도 — 어깨 · 팔꿈치, 뿌리에서 풀리는 쪽)과 늘어지는 각(어깨가 높은 왼팔이 더 숙인다). 왼팔(뿌리의 앞을
# 돌던 팔)은 남서로, 오른팔(뿌리의 뒤를 돌던 팔)은 동쪽으로 펴져 눕는다 — 남쪽에서 보면 뿌리의 양옆으로 벌어진다.
OPEN = {"l": (80.0, 95.0), "r": (25.0, 67.0)}
DROOP = {"l": 35.0, "r": 19.0}
# 받은 텍스처의 옅은 칸(머리의 흐린 눈 줄 · 칠 안 된 면)을 몸의 보라로 덮는다: 밝기가 이보다 높고 호박빛이 아닌 칸.
PALE_V = 0.36
# 게임의 빛 아래에서 바닥에 묻히지 않게(0393 끼울 자리 — 받은 텍스처의 보라는 참조 그림보다 어두웠고, 모델의 화소는 텍스처보다 밝아질 수
# 없다: 정점 색이 1에서 잘린다) 게임용 사본의 보라를 밝기 `LIFT_V`배 · 채도 `LIFT_S`배로. 호박빛은 그대로.
LIFT_V, LIFT_S = 1.65, 0.8
# 마디 k 쪽(블렌더 x, y — `Enemy::grip_knot_at`: 0 남동 · 1 북동 · 2 북서 · 3 남서).
KNOT_DIRS = ((1, -1), (1, 1), (-1, 1), (-1, -1))

PIVOTS = {}  # 옮긴 뒤 재어 채운다
ARM_DIR = {}  # 어깨에서 팔의 가운데 쪽(수평 단위 벡터) — 늘어지는 축을 여기서 낸다
HEAD = {}  # 머리의 가운데 · 반지름 · 얼굴이 보는 쪽(옮긴 뒤)


def _unit(a, b):
    d = (b[0] - a[0], b[1] - a[1])
    n = math.hypot(*d)
    return d[0] / n, d[1] / n


HUG = _unit(BODY, AXIS)  # 몸 → 뿌리(원본 축)
SIDE = (-HUG[1], HUG[0])  # 그 왼편


def _build_lookup(path):
    tris = H._triangles(path)
    cols = C.face_colors(path)
    assert len(tris) == len(cols), (len(tris), len(cols))
    H.LOOKUP.clear()
    count = {}
    for isl in H._islands(tris):
        pts = [p for t in isl for p in tris[t]]
        lo = [min(p[a] for p in pts) for a in range(3)]
        hi = [max(p[a] for p in pts) for a in range(3)]
        rgb = [colorsys.hsv_to_rgb(*cols[t][1]) for t in isl]
        _, ss, vv = colorsys.rgb_to_hsv(*[sum(c) / len(rgb) for c in zip(*rgb)])
        n = len(isl)
        if ss < 0.15 and vv > 0.55:
            part = "drop"  # 기둥
        elif lo[2] > 1.45 and n > 400:
            part = "head_geo"
        elif lo[2] > 1.45 and n < 80:
            part = "drop"  # 눈썹 덩이(모난 조각 하나 — 눈은 `_eyes`가 깎는다)
        elif n < 46 and hi[2] < 0.45:
            part = "drop"  # 가닥 끝의 매듭 뭉치
        elif n < 150 and lo[2] < 0.2 and hi[2] - lo[2] > 0.6:
            part = "drop"  # 가닥 넷(렌더가 긋는다)
        elif n > 300:
            part = "coil_geo"  # 뿌리 바깥까지 도는 큰 고리 둘 — 뿌리 너머는 버리고 팔을 새로 세운다
        elif n > 200 and hi[2] < 1.1:
            part = "ring_geo"  # 맨 밑의 고리(판판한 고리 하나) — 팔의 본이 된다
        else:
            part = "body_geo"
        for t in isl:
            c = cols[t][0]
            H.LOOKUP.setdefault(H._key(c), []).append((c, part))
        count[part] = count.get(part, 0) + n
    return count


def _cap_cut(bm, on):
    """곧게 자른 자리만 메운다: 열린 모서리 가운데 두 끝이 다 자른 면 위(`on(점)`)인 것을 이어진 덩이마다 부채꼴로(가운데 점 하나).
    `grasp._close_cuts`는 열린 가장자리를 **이어진 대로** 한 덩이로 보는데, 받은 실의 관에는 길이를 따라 열린 솔기가 있어 호의 두 끝과
    솔기가 한 덩이가 됐다 — 가운데 점이 호의 안쪽 허공에 찍혀 막이 쳐졌다. 솔기는 받은 대로 둔다. 돌려주는 것 = 메운 자리의 수."""
    from mathutils import Vector
    uv = bm.loops.layers.uv.active
    bm.verts.index_update()
    edges = [e for e in bm.edges if e.is_boundary and on(e.verts[0].co) and on(e.verts[1].co)]
    left, n = set(edges), 0
    while left:
        # 집합의 차례는 돌릴 때마다 다르다 — 시작 모서리를 정점 번호로 못 박는다(같은 바이트).
        comp, stack = [], [min(left, key=lambda e: tuple(sorted(v.index for v in e.verts)))]
        while stack:
            e = stack.pop()
            if e not in left:
                continue
            left.discard(e)
            comp.append(e)
            stack.extend(sorted((x for v in e.verts for x in v.link_edges if x in left),
                                key=lambda x: tuple(sorted(v.index for v in x.verts))))
        ring = sorted({v for e in comp for v in e.verts}, key=lambda v: v.index)
        mid = bm.verts.new(sum((v.co for v in ring), Vector()) / len(ring))
        for e in comp:
            face = e.link_faces[0]
            a, b = e.verts
            la = next(lp for lp in face.loops if lp.vert == a)
            if la.link_loop_next.vert != b:  # 이웃 면은 a → b로 밟는다 — 새 면은 b → a
                a, b = b, a
                la = next(lp for lp in face.loops if lp.vert == a)
            lb = la.link_loop_next
            f = bm.faces.new((b, a, mid))
            f.smooth = False
            f.material_index = face.material_index
            ua, ub = la[uv].uv.copy(), lb[uv].uv.copy()
            for lp in f.loops:
                lp[uv].uv = ub if lp.vert == b else ua if lp.vert == a else (ua + ub) * 0.5
        n += 1
    return n


def _sampler(me):
    """본이 되는 메시의 겉에서 빛깔(UV)을 옮겨 오는 함수: 점 하나를 주면 본의 가장 가까운 자리의 UV. 정점마다 UV가 하나라 새 관의
    정점이 면마다 갈라지지 않는다(면마다 따로 찍으면 정점이 네 배가 된다)."""
    from mathutils.bvhtree import BVHTree
    from mathutils.geometry import barycentric_transform
    uvl = me.uv_layers.active.data
    tris = []
    for poly in me.polygons:
        ls = list(poly.loop_indices)
        for k in range(1, len(ls) - 1):
            tris.append(tuple((me.vertices[me.loops[x].vertex_index].co.copy(), uvl[x].uv.copy()) for x in (ls[0], ls[k], ls[k + 1])))
    verts = [p for tri in tris for p, _ in tri]
    bvh = BVHTree.FromPolygons(verts, [(3 * i, 3 * i + 1, 3 * i + 2) for i in range(len(tris))])

    def sample(q):
        at, _, idx, _ = bvh.find_nearest(q)
        (p0, u0), (p1, u1), (p2, u2) = tris[idx]
        uv = barycentric_transform(at, p0, p1, p2, u0.to_3d(), u1.to_3d(), u2.to_3d())
        return (uv.x, uv.y)

    return sample


def _unfold(me):
    """접힌 곳(면의 법선과 매끈한 정점 법선이 반대)의 면만 각지게 — `common.import_split`이 가져올 때 하는 일을, 자르고 메워 정점
    법선이 달라진 뒤에 한 번 더(검사 `check_glb`의 뒤집힌 면)."""
    for poly in me.polygons:
        if poly.use_smooth and any(poly.normal.dot(me.vertices[i].normal) < 0.0 for i in poly.vertices):
            poly.use_smooth = False


def _tube_arc(ring, name, a0, a1, tip, knuckle):
    """고리의 호 하나(각 a0 … a1도 — 고리의 가운데에서, +X에서 시계 반대)를 **새로 두른다**: 가운데 줄의 반지름 `ARM_R` · 실의 반지름
    `ARM_TUBE`의 여덟 모 관, 빛깔은 본이 되는 고리의 겉에서 옮긴다(`_sampler`). 받은 고리를 그대로 잘라 쓰지 않는 까닭: 고리의 안쪽에
    말려 든 끝동과 열린 솔기가 있어 자른 호마다 조각이 딸려 왔다. tip = 둥글게 오므릴 끝(0 = a0 쪽, 1 = a1 쪽 — 손끝), 다른 끝은
    판판히 막는다. knuckle = 그 끝에 둘 마디 공(팔꿈치 — 굽을 때 바깥에 틈이 벌어지지 않게)."""
    import bmesh
    import bpy
    from mathutils import Vector
    me = ring.data.copy()
    sample = _sampler(me)
    bm = bmesh.new()
    bm.from_mesh(me)
    bmesh.ops.delete(bm, geom=bm.verts[:], context="VERTS")
    uvl = bm.loops.layers.uv.active

    def face(vs, smooth):
        f = bm.faces.new(vs)
        f.smooth = smooth
        for lp in f.loops:
            lp[uvl].uv = sample(lp.vert.co)

    def hoop(deg, k=1.0):
        t = math.radians(deg)
        er = Vector((math.cos(t), math.sin(t), 0.0))
        c = er * ARM_R
        return c, [bm.verts.new(c + (er * math.cos(2 * math.pi * j / ARM_SIDES) + Vector((0.0, 0.0, math.sin(2 * math.pi * j / ARM_SIDES))))
                                * ARM_TUBE * k) for j in range(ARM_SIDES)]

    steps = max(2, round((a1 - a0) / ARM_STEP))
    hoops = [hoop(a0 + (a1 - a0) * i / steps) for i in range(steps + 1)]
    # 손끝: 한 걸음 더 나가며 오므린다.
    over = math.degrees(ARM_TUBE * 0.55 / ARM_R)
    if tip == 0:
        hoops.insert(0, hoop(a0 - over, 0.62))
    elif tip == 1:
        hoops.append(hoop(a1 + over, 0.62))
    for (_, a), (_, b) in zip(hoops, hoops[1:]):
        for j in range(ARM_SIDES):
            face((a[j], b[j], b[(j + 1) % ARM_SIDES], a[(j + 1) % ARM_SIDES]), True)
    for end, (c, h) in ((0, hoops[0]), (1, hoops[-1])):
        mid = bm.verts.new(sum((v.co for v in h), Vector()) / len(h))
        for j in range(ARM_SIDES):
            a, b = h[j], h[(j + 1) % ARM_SIDES]
            face((a, b, mid) if end == 0 else (b, a, mid), False)
    if knuckle is not None:
        t = math.radians(a0 if knuckle == 0 else a1)
        c = Vector((math.cos(t), math.sin(t), 0.0)) * ARM_R
        r = ARM_TUBE * 0.97
        rows = []
        for i in range(1, 4):
            lat = math.pi * (i / 4 - 0.5)
            rows.append([bm.verts.new(c + Vector((math.cos(lat) * math.cos(2 * math.pi * j / 8), math.cos(lat) * math.sin(2 * math.pi * j / 8),
                                                  math.sin(lat))) * r) for j in range(8)])
        south, north = bm.verts.new(c - Vector((0.0, 0.0, r))), bm.verts.new(c + Vector((0.0, 0.0, r)))
        for j in range(8):
            k = (j + 1) % 8
            face((south, rows[0][k], rows[0][j]), True)
            for lo, hi in zip(rows, rows[1:]):
                face((lo[j], lo[k], hi[k], hi[j]), True)
            face((rows[-1][j], rows[-1][k], north), True)
    bm.normal_update()
    bm.to_mesh(me)
    bm.free()
    out = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(out)
    return out


def _arm_ring(objs):
    """맨 밑의 고리(팔의 빛깔의 본): 가운데(경계 상자의 가운데 — 정점이 한쪽에 몰려 있어 평균은 치우친다)를 원점에 두고 가운데 줄의
    반지름을 `ARM_R`로 맞춘다."""
    import bpy
    from mathutils import Matrix, Vector
    src = objs["ring_geo"]
    me = src.data.copy()
    vs = [v.co for v in me.vertices]
    lo = Vector([min(v[a] for v in vs) for a in range(3)])
    hi = Vector([max(v[a] for v in vs) for a in range(3)])
    mid = (lo + hi) / 2
    rs = [math.hypot(v.x - mid.x, v.y - mid.y) for v in vs]
    k = ARM_R / ARM_LINE
    me.transform(Matrix.Scale(k, 4) @ Matrix.Translation(-mid))
    o = bpy.data.objects.new("_arm_ring", me)
    print(f"[holdfast] arm ring: {min(rs):.2f}..{max(rs):.2f} (line {ARM_LINE}) -> centre line {ARM_R}")
    return o


def _build_arms(m, objs):
    """두 팔을 세운다(옮긴 뒤의 자리에서): 뿌리의 축을 가운데로 한 고리 둘 — 왼팔이 위, 오른팔이 아래. 팔마다 위팔 · 아래팔 두 호,
    팔꿈치에는 아래팔의 마디 공. 어깨는 몸 쪽(감긴 실에 묻힌다), 손끝은 뿌리 너머를 지나 반대편(둥글게 오므린 끝)."""
    import bpy
    from mathutils import Matrix, Vector
    ring = _arm_ring(objs)
    body = Vector(PIVOTS["body"])
    to_body = math.degrees(math.atan2(body.y, body.x))  # 뿌리의 축에서 몸의 가운데 쪽(도)
    for side, sign, z, tilt in (("l", 1.0, ARM_Z[0], ARM_TILT), ("r", -1.0, ARM_Z[1], -ARM_TILT)):
        a = [to_body + sign * d for d in (ARM_FROM, ARM_ELBOW, ARM_TO)]
        seat = Matrix.Translation((0.0, 0.0, z)) @ Matrix.Rotation(math.radians(tilt), 4, Vector((body.x, body.y, 0.0)).normalized())
        # (부위, 각의 두 끝, 손끝의 끝, 마디 공의 끝) — 각은 늘 작은 쪽에서 큰 쪽으로 두른다(면의 감김).
        for part, b0, b1, tip, knuckle in (("arm", a[0], a[1], None, None), ("fore", a[1], a[2], 1, 0)):
            if sign < 0:
                b0, b1 = b1, b0
                tip, knuckle = (None if tip is None else 1 - tip), (None if knuckle is None else 1 - knuckle)
            o = _tube_arc(ring, f"{part}_{side}_geo", b0, b1, tip, knuckle)
            o.data.transform(seat)
            objs[f"{part}_{side}_geo"] = o
            m.ext.append((f"{part}_{side}_geo", f"{part}_{side}", o))
        for part, deg in (("arm", a[0]), ("fore", a[1])):
            r = math.radians(deg)
            p = seat @ Vector((math.cos(r) * ARM_R, math.sin(r) * ARM_R, 0.0))
            PIVOTS[f"{part}_{side}"] = (round(p.x, 3), round(p.y, 3), round(p.z, 3))
        r = math.radians(a[1])
        d = Vector((math.cos(r) * ARM_R, math.sin(r) * ARM_R, 0.0)) - Vector(PIVOTS[f"arm_{side}"][:2] + (0.0,))
        ARM_DIR[side] = Vector((d.x, d.y, 0.0)).normalized()
    bpy.data.meshes.remove(ring.data)


def _trim_coil(objs):
    """큰 고리 둘의 뿌리 너머(받은 메시에서 기둥을 돌던 호)를 곧게 잘라 버린다 — 팔은 `_build_arms`가 새로 세운다. 남은 끝 둘은
    뿌리에 묻힌다."""
    import bmesh
    from mathutils import Vector
    coil = objs["coil_geo"]
    axis = Vector((AXIS[0], AXIS[1], 0.0))
    hug = Vector((HUG[0], HUG[1], 0.0))
    bm = bmesh.new()
    bm.from_mesh(coil.data)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-5)
    bmesh.ops.bisect_plane(bm, geom=bm.verts[:] + bm.edges[:] + bm.faces[:], dist=1e-5, plane_co=axis + hug * ARM_CUT, plane_no=hug)
    bmesh.ops.delete(bm, geom=[f for f in bm.faces if (f.calc_center_median() - axis).dot(hug) > ARM_CUT], context="FACES")
    bmesh.ops.delete(bm, geom=[v for v in bm.verts if not v.link_faces], context="VERTS")
    caps = _cap_cut(bm, lambda co: abs((co - axis).dot(hug) - ARM_CUT) < 1e-4)
    print(f"[holdfast] coil_geo: capped {caps} ends")
    bm.to_mesh(coil.data)
    bm.free()
    _unfold(coil.data)


def _place(objs):
    """뿌리의 축을 원점으로 옮기고 돌리고 키워 바닥에 앉힌다. 뼈의 자리 · 머리의 자리를 잰다."""
    from mathutils import Matrix, Vector
    move = (Matrix.Translation((0.0, 0.0, -SIT * SCALE)) @ Matrix.Scale(SCALE, 4) @ Matrix.Rotation(math.radians(TURN), 4, "Z")
            @ Matrix.Translation((-AXIS[0], -AXIS[1], 0.0)))
    for o in objs.values():
        o.data.transform(move)
    body = move @ Vector((BODY[0], BODY[1], SIT))
    PIVOTS["body"] = (round(body.x, 3), round(body.y, 3), 0.0)
    vs = [v.co for v in objs["head_geo"].data.vertices]
    lo = Vector([min(v[a] for v in vs) for a in range(3)])
    hi = Vector([max(v[a] for v in vs) for a in range(3)])
    mid = (lo + hi) / 2
    HEAD["mid"] = mid
    HEAD["r"] = (hi.z - lo.z) / 2
    HEAD["face"] = (move.to_3x3() @ Vector((0.0, -1.0, 0.0))).normalized()
    PIVOTS["head"] = (round(mid.x, 3), round(mid.y, 3), round(lo.z + 0.12, 3))
    print("[holdfast] pivots", PIVOTS, "head", tuple(round(a, 2) for a in mid), round(HEAD["r"], 2),
          "top", round(hi.z, 2), "far", round(max(math.hypot(v.co.x, v.co.y) for o in objs.values() for v in o.data.vertices), 2))


def cover_pale(img, v_min):
    """바깥 텍스처의 옅은 칸(밝기 > v_min, 호박빛 빼고)을 그 텍스처의 보라(짙은 보라 칸들의 가운데 값)로 덮는다 — 원본 파일은 그대로,
    게임용 사본만. 받은 머리에는 흐린 눈 줄이, 덩이 사이에는 칠 안 된 옅은 면이 남아 있었다."""
    import numpy as np
    px = np.array(img.pixels[:], dtype=np.float32).reshape(-1, 4)
    rgb = px[:, :3]
    mx = rgb.max(axis=1)
    warm = (rgb[:, 0] > rgb[:, 2] * 1.25) & (mx > 0.3)
    purple = (rgb[:, 2] > rgb[:, 1] * 1.3) & (mx < v_min) & (mx > 0.12)
    ink = np.median(rgb[purple], axis=0)
    pick = (mx > v_min) & ~warm
    rgb[pick] = ink
    # 밝기 올리기(`LIFT_V` · `LIFT_S`): 호박빛이 아닌 칸의 밝기(가장 큰 채널)를 올리고, 가장 큰 채널과의 차를 줄여 물을 뺀다.
    cool = ~warm
    top = rgb[cool].max(axis=1, keepdims=True)
    rgb[cool] = np.clip((top - (top - rgb[cool]) * LIFT_S) * LIFT_V, 0.0, 1.0)
    px[:, :3] = rgb
    img.pixels.foreach_set(px.ravel())
    img.update()
    print(f"[holdfast] cover_pale: {int(pick.sum())} px -> {tuple(round(float(c), 3) for c in ink)}, lifted x{LIFT_V}")


def _reach(m):
    """놓인 끝 자세에서 두 팔의 가장 낮은 곳 · 가장 먼 곳(바닥에 닿았는지, 판정 밖으로 얼마나 나가는지)."""
    import bpy
    m.pose_at("release", 3.2)
    dg = bpy.context.evaluated_depsgraph_get()
    for o in bpy.data.objects:
        if o.name.startswith(("arm_", "fore_")) and o.type == "MESH":
            e = o.evaluated_get(dg)
            me = e.to_mesh()
            ws = [e.matrix_world @ v.co for v in me.vertices]
            print(f"[holdfast] {o.name} at release end: z {min(w.z for w in ws):.2f}..{max(w.z for w in ws):.2f} "
                  f"far {max(math.hypot(w.x, w.y) for w in ws):.2f}")
            e.to_mesh_clear()
    m.pose_at(None, 0.0)


def _eyes(m, head):
    """감은 눈 둘: 머리의 겉에 반쯤 묻힌 굽은 선(가운데가 처진 호 — 잠든 눈)."""
    from mathutils import Vector
    mid = HEAD["mid"]
    face = Vector((0.0, -1.0, 0.0))  # 눈은 곧게 남쪽을 본다(머리는 뿌리 쪽으로 돌아 있다 — 눈까지 돌리면 한쪽이 뿌리에 가린다)
    up = Vector((0.0, 0.0, 1.0))
    right = face.cross(up)
    vs = [v.co - mid for v in head.data.vertices]

    def skin(d):
        near = [v.dot(d) for v in vs if v.length > 1e-6 and v.normalized().dot(d) > math.cos(math.radians(16.0))]
        return max(near)

    g = m.geo("eyes_geo", "head")
    for sign in (-1.0, 1.0):
        pts = []
        for i in range(5):
            u = i / 4.0 - 0.5
            az = math.radians(sign * EYE_GAP + u * EYE_W)
            el = math.radians(EYE_EL - EYE_SAG * (1.0 - (2.0 * u) ** 2))
            d = (face * math.cos(az) + right * math.sin(az)) * math.cos(el) + up * math.sin(el)
            pts.append(mid + d * skin(d))
        g.limb(pts, EYE_R, EYE_MAT, sides=5, caps=(True, True))


def _core(m):
    """호박빛: 아래로 뾰족한 작은 결정 하나(겉은 호박빛, 남쪽 면에 밝은 속) — 가슴과 뿌리 사이."""
    g = m.geo("glow_core", "core")
    x, y, z = CORE_AT
    g.lathe((x, y, z), [(0.0, -0.15), (0.1, -0.03), (0.115, 0.04), (0.07, 0.1), (0.0, 0.12)], "k_amber", sides=6, squash=(1.0, 0.75),
            caps=(False, False))
    g.lathe((x + 0.02, y - 0.05, z), [(0.0, -0.08), (0.055, -0.01), (0.06, 0.03), (0.0, 0.07)], "k_core", sides=5, squash=(1.0, 0.7),
            caps=(False, False))
    PIVOTS["core"] = CORE_AT


def _euler(z, tilt=0.0, along=None):
    """도 단위 월드 오일러: 먼저 `along`(수평 단위 벡터) 쪽 끝이 `tilt`도 숙고, 그 뒤 Z로 `z`도 돈다."""
    from mathutils import Matrix, Vector
    r = Matrix.Rotation(math.radians(z), 3, "Z")
    if along is not None and tilt:
        r = r @ Matrix.Rotation(math.radians(tilt), 3, Vector((0.0, 0.0, 1.0)).cross(along))
    return tuple(round(math.degrees(a), 3) for a in r.to_euler("XYZ"))


def _lean(deg, to):
    """몸을 수평 방향 `to`(x, y) 쪽으로 `deg`도 기울이는 월드 오일러."""
    n = math.hypot(*to)
    return (-deg * to[1] / n, deg * to[0] / n, 0.0)


def _arms(k, droop=0.0):
    """두 팔의 자세: k = 풀린 몫(0 쥠 … 1 다 벌어짐, 음수 = 더 조임), droop = 늘어진 몫(0 … 1)."""
    out = {}
    for side, sign in (("l", -1.0), ("r", 1.0)):
        out[f"arm_{side}"] = {"r": _euler(sign * OPEN[side][0] * k, DROOP[side] * droop, ARM_DIR[side])}
        out[f"fore_{side}"] = {"r": (0.0, 0.0, sign * OPEN[side][1] * k)}
    return out


def _acts(m):
    west = (PIVOTS["body"][0], PIVOTS["body"][1])  # 뿌리에서 몸 쪽
    east = (-west[0], -west[1])
    face = (HEAD["face"].x, HEAD["face"].y)
    still = {"body": {}, "head": {}, "core": {}, **_arms(0.0)}

    def pose(body=None, s=1.0, head=None, core=1.0, arms=0.0, droop=0.0, sink=0.0):
        return {"body": {"r": body or (0, 0, 0), "s": s, "l": (0.0, 0.0, -sink)}, "head": {"r": head or (0, 0, 0)},
                "core": {"s": core}, **_arms(arms, droop)}

    m.action("idle", 4.8, [(0.0, still), (2.4, pose(s=1.02, head=_lean(1.5, face), core=1.2, arms=-0.012))], loop=True)
    # 깨어남: 더 깊이 늘어져 잠든 것에서(머리가 숙고 호박빛이 꺼질 듯) 숨이 돌아온다. 눈은 뜨지 않는다.
    m.action("wake", 2.0, [(0.0, pose(s=0.96, head=_lean(9.0, face), core=0.35, arms=0.03, sink=0.03)),
                           (1.3, pose(s=1.03, head=_lean(-2.0, face), core=1.35, arms=-0.03)), (2.0, still)])
    m.action("hurt", 0.4, [(0.0, still), (0.08, pose(body=_lean(2.5, west), s=0.98, head=_lean(4.0, west), core=1.4, arms=-0.03)),
                           (0.4, still)], linear=(0.0,))
    # 고리: 숨을 들이쉬며 부풀었다(정점 1.0) 팔을 조이며 눌러 낸다(맞음 1.12).
    m.action("wave", 1.6, [(0.0, still), (1.0, pose(s=1.06, head=_lean(-6.0, face), core=1.5, arms=0.03)),
                           (1.12, pose(s=0.94, head=_lean(7.0, face), core=0.8, arms=-0.05, sink=0.02)), (1.6, still)], linear=(1.0,))
    # 솟는 줄: 몸을 서쪽으로 젖혔다(정점 1.0) 뿌리 쪽으로 누른다(맞음 1.12).
    m.action("roots", 1.6, [(0.0, still), (1.0, pose(body=_lean(5.0, west), s=1.03, head=_lean(5.0, west), core=1.4, arms=0.02)),
                            (1.12, pose(body=_lean(4.0, east), s=0.96, head=_lean(6.0, east), core=0.8, arms=-0.05)), (1.6, still)],
             linear=(1.0,))
    # 당김: 그 마디의 반대쪽으로 젖히며 조이고(예고 1.0), 가닥이 뻗는 틱에 그 마디 쪽으로 쏠린다.
    for k, to in enumerate(KNOT_DIRS):
        away = (-to[0], -to[1])
        m.action(f"pull_{k}", 1.6, [(0.0, still), (1.0, pose(body=_lean(5.0, away), s=0.97, head=_lean(4.0, away), core=1.45, arms=-0.05)),
                                    (1.1, pose(body=_lean(4.0, to), s=1.03, head=_lean(5.0, to), core=1.0, arms=0.02)), (1.6, still)],
                 linear=(1.0,))
    # 2단계: 0 = 가장 조인 자세 → 0.35에 크게 부풀고 → 가라앉는다(렌더가 앞 0.5초를 거꾸로 튼다).
    m.action("rise", 2.0, [(0.0, pose(s=0.92, head=_lean(8.0, east), core=0.5, arms=-0.09, sink=0.03)),
                           (0.35, pose(s=1.08, head=_lean(-7.0, face), core=1.6, arms=0.05)),
                           (1.1, pose(s=0.99, head=_lean(2.0, face), core=1.2, arms=-0.02)), (2.0, still)])
    # 놓는다: 마지막으로 한 번 조였다가, 두 팔이 천천히 벌어져 뿌리를 놓고, 끝에 늘어져 바닥에 놓인다. 머리는 뿌리에 댄 채 가라앉는다.
    done = pose(s=0.97, head=_lean(5.0, face), core=1.15, arms=1.0, droop=1.0, sink=0.03)
    m.action("release", 3.2, [(0.0, still), (0.4, pose(s=0.98, core=1.3, arms=-0.05)),
                              (1.5, pose(s=1.01, head=_lean(1.0, face), core=1.4, arms=0.45, droop=0.08)),
                              (2.5, pose(s=0.99, head=_lean(3.0, face), core=1.25, arms=0.95, droop=0.55, sink=0.02)), (3.2, done)])
    mid = pose(s=0.99, head=_lean(6.0, face), core=1.4, arms=1.0, droop=1.0, sink=0.03)
    m.action("rest", 6.0, [(0.0, done), (3.0, mid)], loop=True)


def make():
    count = _build_lookup(MESHY_LOW)
    print("[holdfast] part tris", dict(sorted(count.items())))
    m = C.Model(NAME)
    objs = m.external(MESHY_LOW, H.classify, MESHY_PARTS)
    _trim_coil(objs)
    _place(objs)
    _build_arms(m, objs)
    print(f"[holdfast] head_geo closed {G._close_cuts(objs['head_geo'])} cuts")  # 목의 구멍 — 다른 덩이의 솔기는 받은 대로 둔다
    _eyes(m, objs["head_geo"])
    _core(m)
    m.bone("root", (0, 0, 0))
    m.bone("body", PIVOTS["body"], "root")
    m.bone("head", PIVOTS["head"], "body")
    m.bone("core", PIVOTS["core"], "body")
    for side in ("l", "r"):
        m.bone(f"arm_{side}", PIVOTS[f"arm_{side}"], "root")
        m.bone(f"fore_{side}", PIVOTS[f"fore_{side}"], f"arm_{side}")
    cover_pale(m.ext_img, PALE_V)
    m.build()
    _acts(m)
    _reach(m)
    return m


def _stand_in(m):
    """미리보기에만: 곧은 뿌리를 같은 자리에 세운다(내보낸 뒤 — GLB에는 없다)."""
    g = T.carve(C.Geo("preview_taproot"))
    return C.geo_object(g, m.mat)


PREVIEWS = [(None, 0.0, ""), ("release", 3.2, "_release")]
CHECK = [(None, 0.0), ("idle", 2.4), ("wake", 0.0), ("wave", 1.0), ("wave", 1.12), ("roots", 1.0), ("roots", 1.12), ("pull_0", 1.0),
         ("pull_0", 1.1), ("pull_2", 1.0), ("rise", 0.0), ("rise", 0.35), ("hurt", 0.08), ("release", 0.4), ("release", 1.5),
         ("release", 2.5), ("release", 3.2), ("rest", 3.0)]


def build(models_dir=C.MODELS_DIR, preview_dir=C.PREVIEW_DIR, check_dir=None):
    m = make()
    path = m.export(models_dir)
    _stand_in(m)
    for act, t, suffix in PREVIEWS:
        m.preview(os.path.join(preview_dir, f"{NAME}{suffix}.png"), act, t, yaw=-30)
    if check_dir:
        for act, t in CHECK:
            for yaw, elev in ((0, 45), (150, 30)):
                m.preview(os.path.join(check_dir, f"{NAME}_{act or 'rest'}_{int(round(t * 100)):03d}_{yaw}.png"), act, t, yaw=yaw, elev=elev)
        for name, yaw, elev in (("front", 0, 12), ("side", -90, 12), ("back", 180, 12), ("top", 0, 89), ("left", 90, 12)):
            m.preview(os.path.join(check_dir, f"{NAME}_{name}.png"), None, 0.0, yaw=yaw, elev=elev, size=512)
        for px in (60, 120, 180):
            m.preview(os.path.join(check_dir, f"{NAME}_small_{px}.png"), None, 0.0, yaw=0, elev=45, size=px)
    return path


if __name__ == "__main__":
    md, pd = C.out_dirs()
    build(md, pd, os.environ.get("KR_CHECK_DIR"))
