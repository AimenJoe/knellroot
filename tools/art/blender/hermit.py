"""집 진 집게(떠난 마을의 필드 보스, 0349).

Meshy 몸 — 등에 작은 벽돌집(갈색 기와 박공지붕 · 굴뚝 · 앞 박공의 호박빛 둥근 창 · 열린 앞문)을 진 큰 게: 바랜 잿빛 라벤더
껍데기, 앞으로 모은 둥근 집게발 둘, 뾰족한 다리 여섯, 집 둘레로 솟은 각진 보라 뿌리, 자루 끝의 반쯤 감은 호박빛 눈.
원본 `tools/art/sources/meshy/hermit_v1.glb`(나노바나나 그림 `tools/art/sources/ai/knellroot/hermit_v1_front.png` → Meshy API,
삼각형 4,000) → `meshy_convert.py ... 2.6 4300 256`. 부위가 저마다 떨어진 덩이(93개)로 와서 면을 평면으로 자르지 않고
**덩이째** 부위에 넣는다(`_islands` — 덩이의 자리 · 크기 · 색으로 고른다). 호박빛(눈 · 창)과 지붕 반쪽만 면마다 가른다.

뼈: root → body(껍데기 가운데 — 온몸의 출렁임 · 비틀기) → crab(집 안의 한 점 — 게의 몸 전체: 숨을 때 이 점으로 줄어 집 안에 든다)
→ eyes · claw_l → pinch_l · claw_r → pinch_r · legs → leg_l1..3 · leg_r1..3, 그리고 body → house(집의 밑 가운데) → roof_off · roots.
캐릭터의 왼쪽 = +X, 앞 = -Y.

- `crab`을 감추면 집(과 뿌리)만 남는다. 동작 `shell` · `wake`의 0초 · `spin`은 스스로 그 자세다(게가 집 안으로 줄어들고 집이 땅에
  앉는다) — 렌더가 따로 감추지 않아도 집만 보인다.
- `roof_off` = 지붕의 오른쪽 반(굴뚝 없는 쪽 — 기와 + 지붕 판): 2단계에 감춘다(설계 5절 — 지붕 반이 날아간다).
- `glow_eye`(눈) · `glow_window`(앞 박공의 창)는 스스로 빛난다.

동작(길이는 `species::HERMIT` · `tuning::HERMIT_*`에 맞춘다): idle 2.4↻ · walk 1.2↻ · slam 1.5(집게발 쓸기 — 감기 끝 0.9 ·
맞음 1.0) · throw 1.3(기와 조각 — 집게발을 지붕으로 올린 정점 0.6 · 던짐 0.7) · shell 3.0(숨기 — 0.25에 다 숨고 끝까지: 렌더의 정점 2.5 · 맞음 2.6) ·
spin 1.3(집째 돌기 — **숨은 자세에서 시작**: 감기 끝 1.0 · 맞음 1.1 · 한 바퀴의 끝 1.3) · rise 1.4(숨은 자세 → 선다: 돈 뒤의 쉼 ·
2단계 전환) · hurt 0.4 · wake 2.4(0 = 땅에 앉은 빈 집, 끝 = 선다).

    blender --background --python tools/art/blender/hermit.py
"""
import json
import math
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as C  # noqa: E402

NAME = "hermit"

MESHY_LOW = os.path.join(C.REPO, "tools", "art", "sources", "meshy", "hermit_v1_low.glb")
LEGS = [f"leg_{s}{i}" for s in "lr" for i in (1, 2, 3)]
MESHY_PARTS = {"body_geo": "crab", "eyes_geo": "eyes", "glow_eye": "eyes", "claw_l_geo": "claw_l", "claw_r_geo": "claw_r",
               "pinch_l_geo": "pinch_l", "pinch_r_geo": "pinch_r", **{f"{n}_geo": n for n in LEGS},
               "house_geo": "house", "glow_window": "house", "roof_off_geo": "roof_off", "roots_geo": "roots"}
# 치수(줄인 메시의 자리 — 키 2.6m, 앞 = -Y, 캐릭터 왼쪽 = +X). 껍데기 x ±1.0 · y -1.30…0.97, 집게발 끝 y -1.97, 집 z 0.85…2.6.
BODY_PIVOT = (0.0, -0.15, 0.75)
CRAB_PIVOT = (0.0, 0.05, 1.25)  # 집 안(벽 x ±0.54 · y -0.64…0.79)의 한 점 — 게가 이 점으로 줄어든다
EYES_PIVOT = (0.0, -1.15, 0.85)
SHOULDER = (0.6, -0.75, 0.62)  # 집게발 팔이 껍데기에서 나오는 자리(오른쪽은 x 반대)
PINCH = (0.72, -1.42, 0.42)  # 집게발 아랫가락의 경첩
LEG_ROOT = {1: (0.68, -0.5, 0.68), 2: (0.64, -0.1, 0.64), 3: (0.53, 0.2, 0.57)}  # 다리가 껍데기에서 나오는 자리
HOUSE_PIVOT = (0.0, 0.05, 1.03)  # 집의 밑 가운데(앞 기둥 밑 1.21 · 뒤 기둥 밑 0.85의 가운데 — 집은 껍데기의 비탈에 뒤로 누워 있다)
HOUSE_TILT = 15.0  # 그 기울기(도) — 숨을 때 펴서 땅에 반듯이 앉힌다
ROOF_PIVOT = (-0.4, 0.1, 2.0)
ROOTS_PIVOT = (0.0, 0.1, 1.0)
# 덩이를 가르는 선.
PURPLE_SAT = 0.4  # 이보다 짙은 덩이 = 보라 뿌리(나머지는 모두 채도 0.25 아래)
CLAW_Y, CLAW_TOP = -0.85, 0.9  # 집게발 · 팔: 덩이 가운데가 이 y보다 앞이고 꼭대기가 이 z 아래
PINCH_BOX = (-1.35, 0.6)  # 아랫가락: 집게발 덩이 가운데 가장 앞 아래의 작은 덩이(가운데 y < · 꼭대기 z <)
EYE_Y = -0.95  # 눈(자루 · 알): 이보다 앞에서 집게발보다 높은 작은 덩이
LEG_Z = 0.9  # 다리: 덩이 꼭대기가 이 아래(껍데기 옆 · 뒤)
LEG_SPLIT = (-0.3, 0.2)  # 다리 셋을 가르는 y(덩이 가운데)
ROOF_Z = 1.72  # 지붕 판 · 기와: 집 덩이 가운데 가운데가 이 위(벽 · 기둥 · 창은 따로 거른다)
RIDGE_X = 0.09  # 용마루 · 앞뒤 박공(가운데 걸친 것)은 남는 쪽에 둔다
GREY_K = 0.8  # 잿빛 라벤더 껍데기 · 벽돌을 조금 어둡게(문지기 0.75 · 사슴 0.64 꼴 — 집의 그늘이 이미 어두워 덜 누른다)
GREY_SAT = 0.2

LOOKUP = {}


def _amber(h, s, v):
    return 0.05 < h < 0.14 and s > 0.28 and v > 0.55


def _triangles(path):
    """GLB의 삼각형마다 세 꼭짓점 자리(블렌더 축) — `C.face_colors`와 같은 차례."""
    data = open(path, "rb").read()
    off, js, bn = 12, None, b""
    while off < len(data):
        n, kind = struct.unpack_from("<II", data, off)
        chunk = data[off + 8:off + 8 + n]
        if kind == 0x4E4F534A:
            js = json.loads(chunk)
        else:
            bn = chunk
        off += 8 + n

    def acc(i, fmt, k):
        a = js["accessors"][i]
        bv = js["bufferViews"][a["bufferView"]]
        base = bv.get("byteOffset", 0) + a.get("byteOffset", 0)
        size = struct.calcsize("<" + fmt)
        return [struct.unpack_from("<" + fmt * k, bn, base + j * size * k) for j in range(a["count"])]

    prim = js["meshes"][0]["primitives"][0]
    pos = [(x, -z, y) for x, y, z in acc(prim["attributes"]["POSITION"], "f", 3)]
    ifmt = {5123: "H", 5125: "I"}[js["accessors"][prim["indices"]]["componentType"]]
    idx = [i[0] for i in acc(prim["indices"], ifmt, 1)]
    return [[pos[i] for i in idx[t:t + 3]] for t in range(0, len(idx), 3)]


def _islands(tris):
    """모서리를 나눠 쓰는 삼각형끼리 한 덩이로: [삼각형 번호들]."""
    parent = list(range(len(tris)))

    def find(a):
        while parent[a] != a:
            parent[a] = parent[parent[a]]
            a = parent[a]
        return a

    edges = {}
    for t, tri in enumerate(tris):
        ks = [tuple(round(c, 4) for c in p) for p in tri]
        for a, b in ((0, 1), (1, 2), (2, 0)):
            e = (ks[a], ks[b]) if ks[a] < ks[b] else (ks[b], ks[a])
            if e in edges:
                parent[find(t)] = find(edges[e])
            else:
                edges[e] = t
    out = {}
    for t in range(len(tris)):
        out.setdefault(find(t), []).append(t)
    return list(out.values())


def _island_part(n, lo, hi, hsv):
    """덩이 하나(삼각형 수 · 경계 상자 · 평균 색) → 부위. 지붕 · 호박빛은 면마다 뒤에 다시 가른다."""
    cx, cy, cz = [(a + b) / 2 for a, b in zip(lo, hi)]
    side = "l" if cx > 0 else "r"
    if hsv[1] > PURPLE_SAT:
        return "roots_geo"
    if n > 400:
        return "body_geo"
    if cy < CLAW_Y and hi[2] < CLAW_TOP:
        small = n < 100 and cy < PINCH_BOX[0] and hi[2] < PINCH_BOX[1]
        return f"pinch_{side}_geo" if small else f"claw_{side}_geo"
    if cy < EYE_Y:
        return "eyes_geo"
    if hi[2] < LEG_Z:
        i = 1 if cy < LEG_SPLIT[0] else 2 if cy < LEG_SPLIT[1] else 3
        return f"leg_{side}{i}_geo"
    return "house_geo"


def _key(c):
    return (round(c[0] * 500), round(c[1] * 500), round(c[2] * 500))


def _build_lookup(path):
    """면 가운데 자리 → 부위(`LOOKUP`). 돌려주는 것 = 부위마다 삼각형 수."""
    import colorsys
    tris = _triangles(path)
    cols = C.face_colors(path)
    assert len(tris) == len(cols), (len(tris), len(cols))
    LOOKUP.clear()
    count = {}
    for isl in _islands(tris):
        pts = [p for t in isl for p in tris[t]]
        lo = [min(p[a] for p in pts) for a in range(3)]
        hi = [max(p[a] for p in pts) for a in range(3)]
        rgb = [colorsys.hsv_to_rgb(*cols[t][1]) for t in isl]
        hsv = colorsys.rgb_to_hsv(*[sum(c) / len(rgb) for c in zip(*rgb)])
        part = _island_part(len(isl), lo, hi, hsv)
        # 지붕(판 · 기와 · 용마루): 집 덩이 가운데 높이 있는 얇은 것 — 벽 상자(큰 것) · 굴뚝 · 창 · 기둥은 아니다.
        cz, tall = (lo[2] + hi[2]) / 2, hi[2] - lo[2]
        wide = hi[0] - lo[0]
        roof = part == "house_geo" and cz > ROOF_Z and (
            (wide > 1.0 and hi[1] - lo[1] > 1.0 and lo[2] > 1.4)  # 지붕 판
            or (len(isl) <= 12 and tall < 0.3 and (hsv[0] > 0.9 or hsv[0] < 0.05) and hsv[1] > 0.17))  # 기와
        for t in isl:
            c, (h, s, v) = cols[t]
            p = part
            if part in ("eyes_geo", "house_geo") and _amber(h, s, v):
                p = "glow_eye" if part == "eyes_geo" else "glow_window"
            elif roof and c[0] < -RIDGE_X:
                p = "roof_off_geo"
            LOOKUP.setdefault(_key(c), []).append((c, p))
            count[p] = count.get(p, 0) + 1
    return count


def classify(c):
    """면 가운데 자리 → 부위(덩이로 미리 정한 표에서 찾는다)."""
    p = (c.x, c.y, c.z)
    kx, ky, kz = _key(p)
    best, hit = 1e9, None
    for dx in (-1, 0, 1):
        for dy in (-1, 0, 1):
            for dz in (-1, 0, 1):
                for q, part in LOOKUP.get((kx + dx, ky + dy, kz + dz), ()):
                    d = sum((a - b) ** 2 for a, b in zip(p, q))
                    if d < best:
                        best, hit = d, part
    assert hit is not None and best < 1e-5, (p, best)
    return hit


def k(*dicts, **kw):
    out = {}
    for d in dicts:
        out.update(d)
    out.update(kw)
    return out


def claws(lx=0.0, lz=0.0, rx=0.0, rz=0.0, pinch=0.0):
    """집게발 둘: x = 들기(+ = 위로), z = 안팎(왼발 + = 바깥(왼쪽)으로, 오른발 + = 안(왼쪽)으로 — 같은 부호면 같은 쪽으로 쓴다),
    pinch = 아랫가락 벌리기(도)."""
    return {"claw_l": {"r": (-lx, 0, lz)}, "claw_r": {"r": (-rx, 0, rz)},
            "pinch_l": {"r": (pinch, 0, 0)}, "pinch_r": {"r": (pinch, 0, 0)}}


def legs_pose(fold=0.0, swing=None, lift=None):
    """다리 여섯: fold = 접기(도 — 발끝이 몸 밑으로), swing = 다리마다 앞뒤(도, + = 앞으로), lift = 다리마다 들기(도)."""
    out = {}
    for n in LEGS:
        sx = 1.0 if n[4] == "l" else -1.0
        sw = (swing or {}).get(n, 0.0)
        lf = (lift or {}).get(n, 0.0)
        out[n] = {"r": (0, sx * (fold - lf), -sx * sw)}
    return out


def tucked(spin=0.0, shake=0.0):
    """숨은 자세: 게가 집 안의 한 점으로 줄어들고(다리 · 집게발을 접은 채), 집이 기울기를 펴고 땅에 앉는다. spin = 집째 돈 각(도)."""
    down = BODY_PIVOT[2] - 0.5  # 배가 땅에(껍데기 밑 0.25)
    sit = HOUSE_PIVOT[2] - down
    return k(legs_pose(fold=55), claws(lx=-10, lz=-38, rx=-10, rz=38),
             root={"r": (0, 0, spin)}, body={"l": (0, 0, -down), "r": (0, shake, 0)},
             crab={"s": 0.22, "l": (0, 0, -0.15)}, eyes={"s": 0.6},
             house={"l": (0, 0.1, -sit + 0.02), "r": (HOUSE_TILT, 0, 0)}, roots={"s": (1.0, 1.0, 0.92)})


def acts(m):
    A = ("leg_l1", "leg_r2", "leg_l3")  # 세 발씩 번갈아 딛는다

    # 쉼: 숨에 몸이 살짝 오르내리고, 집은 한 박자 늦게 흔들리고, 집게발 아랫가락이 달각 · 눈자루가 좌우로.
    m.action("idle", 2.4, [
        (0.0, k(claws(), legs_pose())),
        (0.6, k(claws(lx=3, rx=1, lz=2, rz=-2, pinch=6), body={"l": (0, 0, 0.025), "r": (1.5, 0, 0)}, eyes={"r": (0, 0, 6)},
                house={"r": (-1.0, 0.6, 0)}, roots={"s": (1.02, 1.02, 1.0)})),
        (1.2, k(claws(lx=1, rx=3, pinch=0), body={"l": (0, 0, 0.04), "r": (2, 0, 0)}, eyes={"r": (0, 0, 0)},
                house={"r": (-1.6, 0, 0)}, roots={"s": 1.0})),
        (1.8, k(claws(lx=0, rx=2, lz=-2, rz=2, pinch=7), body={"l": (0, 0, 0.015), "r": (0.8, 0, 0)}, eyes={"r": (0, 0, -6)},
                house={"r": (-0.6, -0.6, 0)}, roots={"s": (1.02, 1.02, 1.0)})),
    ], loop=True)

    # 걸음: 다리가 세 발씩 번갈아 — 든 발은 앞으로, 디딘 발은 뒤로 민다. 몸은 디딘 쪽으로 기울고 집은 반대로 늦게 흔들린다.
    walk, n = [], 8
    for i in range(n):
        t = 1.2 * i / n
        swing, lift = {}, {}
        for leg in LEGS:
            p = (i / n + (0.0 if leg in A else 0.5)) % 1.0
            swing[leg] = 15 * math.cos(2 * math.pi * p)
            lift[leg] = 16 * max(0.0, -math.sin(2 * math.pi * p))
        roll = 2.5 * math.sin(2 * math.pi * i / n)
        bob = 0.03 * abs(math.sin(2 * math.pi * i / n))
        walk.append((t, k(legs_pose(swing=swing, lift=lift), claws(lx=4 + roll, rx=4 - roll, lz=roll, rz=roll),
                          body={"l": (0, 0, bob), "r": (1.5, roll, 0)}, house={"r": (-1.0, -roll * 0.7, 0)},
                          eyes={"r": (0, 0, roll)})))
    m.action("walk", 1.2, walk, loop=True)

    # 집게발 쓸기(앞 부채꼴 140°): 몸을 왼쪽으로 틀며 두 발을 왼쪽으로 감았다가(정점 0.9) 오른쪽으로 크게 쓴다(맞음 1.0).
    m.action("slam", 1.5, [
        (0.0, k(claws(), legs_pose())),
        (0.5, k(claws(lx=14, lz=30, rx=20, rz=34, pinch=14), root={"l": (0, 0.1, 0)}, body={"r": (-3, -4, 20), "l": (0, 0, -0.04)},
                house={"r": (2, 3, -5)}, eyes={"r": (0, 0, -14)})),
        (0.9, k(claws(lx=20, lz=40, rx=28, rz=46, pinch=20), root={"l": (0, 0.16, 0)}, body={"r": (-4, -6, 28), "l": (0, 0, -0.06)},
                house={"r": (3, 4, -7)}, eyes={"r": (0, 0, -18)})),
        (1.0, k(claws(lx=4, lz=-58, rx=2, rz=-52, pinch=4), root={"l": (0, -0.28, 0)}, body={"r": (4, 6, -34), "l": (0, 0, -0.1)},
                house={"r": (-3, -5, 10)}, eyes={"r": (0, 0, 16)})),
        (1.2, k(claws(lx=2, lz=-46, rx=2, rz=-40, pinch=8), root={"l": (0, -0.2, 0)}, body={"r": (3, 4, -26), "l": (0, 0, -0.07)},
                house={"r": (2, 3, -6)}, eyes={"r": (0, 0, 10)})),
        (1.5, k(claws(), legs_pose())),
    ], linear=(0.9,))

    # 기와 조각 던지기: 오른 집게발을 뒤로 넘겨 지붕에 대고(정점 0.6) 앞으로 뿌린다(던짐 0.7). 왼발은 땅을 짚는다.
    m.action("throw", 1.3, [
        (0.0, k(claws(), legs_pose())),
        (0.35, k(claws(lx=-4, lz=8, rx=70, rz=-10, pinch=18), body={"r": (-6, 3, -6), "l": (0, 0.05, 0)}, house={"r": (2, 0, 0)},
                 eyes={"r": (-10, 0, 0)})),
        (0.6, k(claws(lx=-6, lz=10, rx=112, rz=-16, pinch=24), body={"r": (-10, 4, -8), "l": (0, 0.1, 0)}, house={"r": (3, 0, 0)},
                eyes={"r": (-14, 0, 0)})),
        (0.7, k(claws(lx=4, lz=4, rx=-8, rz=8, pinch=30), body={"r": (8, -3, 6), "l": (0, -0.18, -0.05)}, house={"r": (-4, 0, 0)},
                eyes={"r": (6, 0, 0)})),
        (0.9, k(claws(lx=2, lz=2, rx=-4, rz=6, pinch=16), body={"r": (5, -2, 4), "l": (0, -0.12, -0.03)}, house={"r": (2, 0, 0)})),
        (1.3, k(claws(), legs_pose())),
    ], linear=(0.6,))

    # 숨기: 다리 · 집게발을 접어 집 안으로 들어가고 집이 땅에 앉는다.
    half = k(legs_pose(fold=40), claws(lx=-6, lz=-30, rx=-6, rz=30, pinch=0),
             body={"l": (0, 0, -0.2)}, crab={"s": 0.8}, house={"r": (4, 0, 0)}, eyes={"s": 0.8})
    # 렌더는 예고(숨는 3초 · 2단계 2초)의 60%에 걸쳐 정점까지 천천히 든다(`windup_clock`) — 정점을 뒤(2.5)에 두고 0.25에 다 숨어서
    # 게임에서는 0.3초쯤에 집만 남고, 그 뒤로 집이 이따금 덜컥거린다(안에 든 것이 있다).
    m.action("shell", 3.0, [
        (0.0, k(claws(), legs_pose())),
        (0.12, half),
        (0.25, tucked()),
        (0.32, tucked(shake=2)),
        (0.4, tucked()),
        (1.0, tucked()),
        (1.08, tucked(shake=-2.5)),
        (1.16, tucked(shake=2)),
        (1.24, tucked()),
        (1.9, tucked()),
        (1.98, tucked(shake=2.5)),
        (2.06, tucked(shake=-2)),
        (2.14, tucked()),
        (3.0, tucked()),
    ])

    # 집째 돌기(둘레 치기 — 숨기를 못 깼을 때): 숨은 자세에서 집이 반대로 감기며 떨다가(정점 1.0) 한 바퀴 휙 돈다(맞음 1.1 · 끝 1.3).
    m.action("spin", 1.3, [
        (0.0, tucked()),
        (0.5, tucked(spin=38, shake=-3)),
        (0.7, tucked(spin=46, shake=3)),
        (0.85, tucked(spin=50, shake=-3)),
        (1.0, tucked(spin=54, shake=2)),
        (1.1, tucked(spin=-84, shake=-5)),
        (1.2, tucked(spin=-222, shake=-5)),
        (1.3, tucked(spin=-360)),
    ], linear=(1.0, 1.1, 1.2))

    # 일어섬(돈 뒤의 쉼 · 2단계 전환): 숨은 자세에서 집을 밀어 올리며 다리를 편다.
    m.action("rise", 1.4, [
        (0.0, tucked()),
        (0.45, k(half, house={"r": (6, 0, 0)})),
        (0.9, k(legs_pose(fold=-8), claws(lx=10, lz=10, rx=10, rz=-10, pinch=14), body={"l": (0, 0, 0.08), "r": (-3, 0, 0)},
                house={"r": (-3, 0, 0)}, crab={"s": 1.0}, eyes={"s": 1.0})),
        (1.4, k(claws(), legs_pose())),
    ])

    # 맞음(휘청 — 렌더가 0.12초 자세로 버틴다): 몸이 뒤로 젖혀지고 집게발이 벌어져 들리고 집이 앞으로 쏠린다.
    reel = k(claws(lx=34, lz=22, rx=30, rz=-22, pinch=26), legs_pose(fold=-10), body={"r": (-11, 4, 0), "l": (0, 0.14, -0.05)},
             house={"r": (7, -4, 0)}, eyes={"r": (-16, 0, 0)})
    m.action("hurt", 0.4, [
        (0.0, k(claws(lx=16, lz=10, rx=14, rz=-10, pinch=12), body={"r": (-5, 2, 0), "l": (0, 0.06, 0)}, house={"r": (3, -2, 0)})),
        (0.12, reel),
        (0.4, k(claws(), legs_pose())),
    ])

    # 깨어남: 0초 = 땅에 앉은 빈 집(기다리는 모습 — "빈 집인 줄 알았다"). 집이 덜컥거리다 들리고, 게가 밀고 일어선다.
    m.action("wake", 2.4, [
        (0.0, tucked()),
        (0.8, tucked()),
        (1.0, tucked(shake=3)),
        (1.15, tucked(shake=-3)),
        (1.3, tucked(shake=2)),
        (1.7, k(half, house={"r": (7, 0, 0)})),
        (2.05, k(legs_pose(fold=-8), claws(lx=14, lz=12, rx=14, rz=-12, pinch=18), body={"l": (0, 0, 0.08), "r": (-4, 0, 0)},
                 house={"r": (-3, 0, 0)}, crab={"s": 1.0}, eyes={"s": 1.0})),
        (2.4, k(claws(), legs_pose())),
    ])


def make():
    count = _build_lookup(MESHY_LOW)
    print("[hermit] part tris", dict(sorted(count.items())))
    m = C.Model(NAME)
    m.bone("root", (0, 0, 0))
    m.bone("body", BODY_PIVOT, "root")
    m.bone("crab", CRAB_PIVOT, "body")
    m.bone("eyes", EYES_PIVOT, "crab")
    m.bone("legs", (0, 0, 0.6), "crab")
    for side, sx in (("l", 1.0), ("r", -1.0)):
        x, y, z = SHOULDER
        m.bone(f"claw_{side}", (sx * x, y, z), "crab")
        x, y, z = PINCH
        m.bone(f"pinch_{side}", (sx * x, y, z), f"claw_{side}")
        for i, (x, y, z) in LEG_ROOT.items():
            m.bone(f"leg_{side}{i}", (sx * x, y, z), "legs")
    m.bone("house", HOUSE_PIVOT, "body")
    x, y, z = ROOF_PIVOT
    m.bone("roof_off", (x, y, z), "house")
    m.bone("roots", ROOTS_PIVOT, "house")
    m.external(MESHY_LOW, classify, MESHY_PARTS)
    C.darken_grey(m.ext_img, GREY_K, GREY_SAT)
    m.build()
    acts(m)
    return m


PREVIEWS = [("idle", 0.0, ""), ("slam", 0.9, "_slam"), ("shell", 2.5, "_shell")]
CHECK = [("idle", 0.0), ("walk", 0.15), ("walk", 0.45), ("slam", 0.9), ("slam", 1.0), ("throw", 0.6), ("throw", 0.7),
         ("shell", 0.12), ("shell", 2.5), ("spin", 1.0), ("spin", 1.15), ("rise", 0.45), ("rise", 0.9), ("hurt", 0.12),
         ("wake", 0.0), ("wake", 1.7)]


def build(models_dir=C.MODELS_DIR, preview_dir=C.PREVIEW_DIR, check_dir=None):
    m = make()
    path = m.export(models_dir)
    for act, t, suffix in PREVIEWS:
        m.preview(os.path.join(preview_dir, f"{NAME}{suffix}.png"), act, t, yaw=-50)
    if check_dir:
        for act, t in CHECK:
            for yaw in (-50, 150):
                m.preview(os.path.join(check_dir, f"{NAME}_{act}_{int(t * 100):03d}_{yaw}.png"), act, t, yaw=yaw, elev=24)
        for name, yaw in (("front", 0), ("side", -90), ("back", 180)):
            m.preview(os.path.join(check_dir, f"{NAME}_{name}.png"), "idle", 0.0, yaw=yaw, elev=12)
            m.preview(os.path.join(check_dir, f"{NAME}_hidden_{name}.png"), "wake", 0.0, yaw=yaw, elev=12)
        # 2단계(지붕 반이 날아간 뒤) — 렌더가 `roof_off`를 감춘 모습.
        m.objects["roof_off_geo"].hide_render = True
        for name, yaw in (("roofless", -50), ("roofless_r", 60)):
            m.preview(os.path.join(check_dir, f"{NAME}_{name}.png"), None, 0.0, yaw=yaw, elev=40)
    return path


if __name__ == "__main__":
    md, pd = C.out_dirs()
    build(md, pd, os.environ.get("KR_CHECK_DIR"))
