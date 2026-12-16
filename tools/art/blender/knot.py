"""다시 맺힌 매듭(빈 자리의 문지기 — 0388 7절 · 9절 4, 몸 0389).

Meshy 몸 — 바닥에서 솟은 굵은 실의 큰 매듭: 옅은 잿빛 · 흰 실 서너 줄이 서로 감겨 둥근 덩어리를 이루고(가는 꼬임 무늬), 위로 고리
하나가 솟고, 허리 높이에서 끊긴 실 끝 둘이 옆으로 삐죽 나왔다. 밑은 가는 실 가닥 여럿으로 퍼져 바닥을 움켜쥔다(나무 뿌리처럼).
감긴 결 사이 가운데 깊은 데에 호박빛 하나(`glow_core` — 하트 꼴), 실에 엉킨 보라 뿌리 조각 셋(각진 것은 이것뿐). 얼굴은 없다.
높이 2.7m. 원본 `tools/art/sources/meshy/knot_v1.glb`(나노바나나 그림 `tools/art/sources/ai/knellroot/knot_v1_front.png` → Meshy API v2
`meshy-t2` + `meshy-n1`, 삼각형 3,500) → `meshy_convert.py ... 2.7 4200 256`(줄이지 않고 통과 — 삼각형 3,786).

덩이(21개)로 와서 덩이째 나눈다: 감긴 실 일곱 덩이 = 몸(`body`) — 그중 가장 큰 덩이의 `LOOP_Z` 위 = 위의 고리(`loop`), 바닥에 누운
가는 가닥 아홉 = 밑동(`root` — 움직이지 않는다), 옆의 끊긴 끝 둘 = `end_l` · `end_r`, 보라 조각 · 작은 조각 = 몸, 호박빛 면 = `glow_core`.
몸을 180° 돌려 호박빛이 앞(-Y)을 보게 한다 — 매듭은 방랑자를 보고 휘감는다(렌더는 `facing`대로 돌린다).

**매듭은 무엇과 이어졌는지 그리지 않는다**(0388 9절 4): 매듭 사이 허리 높이의 실 세 가닥 · 바닥의 띠 예고는 렌더가 긋는다. 남은 체력만큼
줄어드는 그림(닳음)은 렌더가 몸째 줄인다(`KNOT_WORN_MIN` — 회색 상자의 세 겹 혹과 같은 뜻).

뼈: root(밑동 — 바닥에 붙어 있다) → body(감긴 덩어리의 밑 — 몸째 젖히고 휘감는다) → loop(위 고리의 밑) · end_l · end_r(끊긴 끝의 밑).
캐릭터의 왼쪽 = +X, 앞 = -Y.

동작(길이는 `species::KNOT` · `tuning::KNOT_*`의 수에 맞춘다): idle 2.4↻ · slam 1.5(곁의 휘두름 `Atk::Slam` — 예고 `KNOT_LASH_TELE` 0.8,
정점 0.9 · 맞음 1.0: 몸째 뒤로 젖혀 고리 · 끝을 감아올렸다가 앞으로 휘감아 쓴다) · pull 1.25(조이기 — 0 … 1.0 = 당김의 예고
`KNOT_PULL_TELE`: 몸이 낮게 웅크리며 조여 끝을 안으로 당긴다, 1.0 = 줄이 팽팽해지는 틱, 1.0 … 1.25 = 튕겨 펴진다 — 렌더가 당기는 매듭에만
튼다) · recover 1.2(`recover`) · hurt 0.4(받아친 휘청 `KNOT_REEL`은 렌더가 0.3 몫에 세운다) · wake 2.0(0 = 실이 늘어져 낮게 퍼진 것 —
끝 = 조여 선다, 2단계 전환은 렌더가 거꾸로 튼다) · cut 1.2(끊김 — 감긴 실이 풀려 고리가 옆으로 쓰러지고 몸이 낮은 뭉치로 퍼진다,
끝 자세에서 멈춘다).

    blender --background --python tools/art/blender/knot.py
"""
import colorsys
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as C  # noqa: E402
import hermit as H  # noqa: E402  (덩이 나누기 · GLB 삼각형 읽기를 같이 쓴다)

NAME = "knot"

MESHY_LOW = os.path.join(C.REPO, "tools", "art", "sources", "meshy", "knot_v1_low.glb")
MESHY_PARTS = {"base_geo": "root", "body_geo": "body", "glow_core": "body", "loop_geo": "loop", "end_l_geo": "end_l",
               "end_r_geo": "end_r"}
# 원본 자리(줄인 메시 — 높이 2.7m, 블렌더 축, 돌리기 전): 감긴 덩어리 z 0 … 1.9 · 가장 큰 덩이(고리를 품은 실)는 z 2.7까지, 밑동의
# 가닥은 z 0.42 밑, 끊긴 끝 x -1.4 … -0.45 · z 0.76 … 1.51(돌린 뒤 왼쪽) / x 0.53 … 1.28 · z 0.91 … 1.55(돌린 뒤 오른쪽), 호박빛
# x -0.31 … 0.15 · y 0.36 … 0.65(뒤 — 돌려 앞으로) · z 0.7 … 1.35.
WRAP_N = 140  # 이보다 큰 덩이 = 감긴 실(몸)
BASE_TOP = 0.45  # 위 끝이 이 밑인 덩이 = 밑동의 가닥
LOOP_Z = 1.95  # 가장 큰 덩이의 이 위 = 위 고리
TURN = 180.0  # 몸 전체를 돌린다 — 호박빛이 앞(-Y)으로
GLOW_OUT = 0.3  # 호박빛을 앞으로 내민다(m) — 받은 자리(y -0.7 … -0.28)는 앞의 감긴 실(y -1.07) 뒤에 숨어 쿼터뷰에서 안 보였다
BODY_PIVOT = (0.0, 0.0, 0.3)
PURPLE_SAT = 0.22
GREY_K = 0.92  # 옅은 실빛을 조금 누른다(바닥 0.28 위에서 혼자 하얗게 뜨지 않게 — 그래도 몸에서 가장 밝다)
GREY_SAT = 0.2
GREY_KEEP = 0.4  # 잿빛 칸의 빛깔을 이만큼만 남긴다(`fade_grey`)

PIVOTS = {}  # 돌린 뒤 재어 채운다(loop · end_l · end_r)


def _ember(h, s, v):
    return 0.04 < h < 0.16 and s > 0.35 and v > 0.5


def _purple(h, s):
    return 0.7 < h < 0.95 and s > PURPLE_SAT


def _build_lookup(path):
    tris = H._triangles(path)
    cols = C.face_colors(path)
    assert len(tris) == len(cols), (len(tris), len(cols))
    H.LOOKUP.clear()
    count = {}
    isles = H._islands(tris)
    biggest = max(isles, key=len)
    for isl in isles:
        pts = [p for t in isl for p in tris[t]]
        lo = [min(p[a] for p in pts) for a in range(3)]
        hi = [max(p[a] for p in pts) for a in range(3)]
        rgb = [colorsys.hsv_to_rgb(*cols[t][1]) for t in isl]
        hh, ss, _ = colorsys.rgb_to_hsv(*[sum(c) / len(rgb) for c in zip(*rgb)])
        if _purple(hh, ss):
            whole = "body_geo"  # 엉킨 보라 뿌리 조각 — 몸째
        elif hi[2] < BASE_TOP:
            whole = "base_geo"
        elif len(isl) < 40 and lo[2] > 0.6:
            # 끊긴 끝: 돌린 뒤 +X(왼쪽)가 되는 것은 원본의 -X.
            whole = "end_l_geo" if (lo[0] + hi[0]) < 0 else "end_r_geo"
        else:
            whole = "body_geo"
        for t in isl:
            c, (h, s, v) = cols[t]
            p = whole
            if isl is biggest and c[2] > LOOP_Z:
                p = "loop_geo"
            elif p == "body_geo" and _ember(h, s, v):
                p = "glow_core"
            H.LOOKUP.setdefault(H._key(c), []).append((c, p))
            count[p] = count.get(p, 0) + 1
    return count


def _place(objs):
    """몸을 돌려 호박빛을 앞으로. 고리 · 끊긴 끝의 밑(뼈의 자리)을 잰다."""
    from mathutils import Matrix, Vector
    turn = Matrix.Rotation(math.radians(TURN), 4, "Z")
    for o in objs.values():
        o.data.transform(turn)
    objs["glow_core"].data.transform(Matrix.Translation((0.0, -GLOW_OUT, 0.0)))
    loop = objs["loop_geo"]
    low = min(v.co.z for v in loop.data.vertices)
    ring = [v.co for v in loop.data.vertices if v.co.z < low + 0.12]
    c = sum(ring, Vector()) / len(ring)
    PIVOTS["loop"] = (round(c.x, 3), round(c.y, 3), round(low, 3))
    for side in ("l", "r"):
        o = objs[f"end_{side}_geo"]
        inner = min((v.co for v in o.data.vertices), key=lambda q: q.x * q.x + q.y * q.y)
        PIVOTS[f"end_{side}"] = (round(inner.x, 3), round(inner.y, 3), round(inner.z, 3))
    print("[knot] pivots", PIVOTS)


def fade_grey(img, keep, sat_max):
    """바깥 텍스처의 잿빛 칸(채도 < sat_max)의 빛깔을 `keep`만 남긴다(밝기는 그대로) — 받은 실빛이 베이지로 기울어 무채의 빈 자리
    (`backdrop::SEAT`)에서 흙빛으로 읽혔다. 호박빛 · 보라 뿌리는 그대로."""
    import numpy as np
    px = np.array(img.pixels[:], dtype=np.float32).reshape(-1, 4)
    rgb = px[:, :3]
    mx, mn = rgb.max(axis=1), rgb.min(axis=1)
    sat = np.where(mx > 1e-4, (mx - mn) / np.maximum(mx, 1e-4), 0.0)
    pick = sat < sat_max
    lum = (rgb[:, 0] * 0.299 + rgb[:, 1] * 0.587 + rgb[:, 2] * 0.114)[:, None]
    rgb[pick] = lum[pick] + (rgb[pick] - lum[pick]) * keep
    px[:, :3] = rgb
    img.pixels.foreach_set(px.ravel())
    img.update()


def k(**bones):
    return bones


def with_(base, **more):
    out = dict(base)
    out.update(more)
    return out


def pose(rx=0.0, ry=0.0, rz=0.0, up=0.0, s=1.0, loop=(0.0, 0.0, 0.0), ends=(0.0, 0.0), ends_up=0.0, fwd=0.0):
    """몸(도, X축 + = 앞으로 숙인다 · Y축 + = 오른쪽으로 기운다 · Z축 = 돈다), up = 몸째 올림(m), s = 몸의 크기, fwd = 앞(-Y)으로 밂(m),
    loop = 고리의 (X, Y, Z) 돌림, ends = 끊긴 끝의 (안팎 Z 돌림 — + = 앞으로 감는다, 위아래 — + = 처진다), ends_up = 끝을 들기(도)."""
    swing, droop = ends
    return {"body": {"r": (rx, ry, rz), "l": (0.0, -fwd, up), "s": s},
            "loop": {"r": loop},
            "end_l": {"r": (0.0, droop - ends_up, swing)},
            "end_r": {"r": (0.0, -(droop - ends_up), -swing)}}


REST = pose()


def acts(m):
    # 쉼 2.4↻: 감긴 실이 숨처럼 천천히 조였다 풀리고(몸째 조금 부풀었다 가라앉는다), 고리 · 끝이 느릿느릿 흔들린다.
    m.action("idle", 2.4, [
        (0.0, REST),
        (0.8, pose(rx=2, ry=-2, s=1.025, up=0.02, loop=(-4, 3, 0), ends=(4, -3))),
        (1.6, pose(rx=-2, ry=2, s=0.985, loop=(3, -4, 0), ends=(-3, 3))),
    ], loop=True)

    # 곁의 휘두름 1.5(`Atk::Slam` — 앞 120° 부채꼴, 정점 0.9 · 맞음 1.0): 몸째 뒤로 젖혀 고리를 뒤로 감고 끝을 높이 감아올렸다가, 앞으로
    # 휘감아 쓴다(고리가 채찍처럼 앞으로 넘어가고 끝이 앞으로 감긴다).
    coil = pose(rx=-16, up=0.06, s=1.04, loop=(-34, 0, 0), ends=(-28, 0), ends_up=34)
    m.action("slam", 1.5, [
        (0.0, REST),
        (0.55, coil),
        (0.9, pose(rx=-20, up=0.08, s=1.05, loop=(-42, 0, 0), ends=(-34, 0), ends_up=40)),
        (1.0, pose(rx=22, fwd=0.18, s=0.98, loop=(58, 0, 0), ends=(48, 6), ends_up=-6)),
        (1.2, pose(rx=14, fwd=0.12, loop=(36, 0, 0), ends=(30, 8))),
        (1.5, REST),
    ], linear=(0.9,))

    # 조이기 1.25: 예고(0 … 1.0) 동안 몸이 낮게 웅크리며(조여 작아지고) 떨고, 끝 둘을 안으로 감아 당긴다 — 1.0에 줄이 팽팽해지는
    # 순간 튕겨 올라 펴진다(1.0 … 1.25).
    pull = [(0.0, REST)]
    for i in range(1, 9):
        t = 0.95 * i / 8
        u = t / 0.95
        sh = 2.5 * u * (1 if i % 2 else -1)
        pull.append((t, pose(rx=4 * u, ry=sh, up=-0.12 * u, s=1.0 - 0.07 * u, loop=(10 * u, sh * 2, 0),
                             ends=(-40 * u, 10 * u), ends_up=-8 * u)))
    pull += [(1.0, pose(rx=-6, up=0.1, s=1.05, loop=(-16, 0, 0), ends=(10, -6), ends_up=12)),
             (1.25, REST)]
    m.action("pull", 1.25, pull, linear=(0.95,))

    # 쉼 1.2(`recover` — 휘감은 뒤의 틈): 앞으로 늘어진 데서 출렁이며 돌아온다.
    m.action("recover", 1.2, [
        (0.0, pose(rx=14, fwd=0.12, loop=(36, 0, 0), ends=(30, 8))),
        (0.35, pose(rx=8, up=-0.04, s=0.98, loop=(26, 6, 0), ends=(16, 14))),
        (0.8, pose(rx=-3, loop=(-6, -3, 0), ends=(-4, 2))),
        (1.2, REST),
    ])

    # 맞음 0.4: 몸째 움찔 뒤로 젖고 비틀린다(고리가 뒤로 출렁, 끝이 흔들린다).
    m.action("hurt", 0.4, [
        (0.0, REST),
        (0.12, pose(rx=-12, ry=8, rz=6, s=0.97, loop=(-24, 10, 0), ends=(-14, 12))),
        (0.4, REST),
    ])

    # 깨어남 2.0(0 = 실이 늘어져 낮게 퍼진 것: 몸이 내려앉아 납작하고 고리 · 끝이 바닥으로 처졌다) → 실이 조여 오며 선다.
    slack = pose(rx=6, up=-0.45, s=0.86, loop=(70, 0, 20), ends=(0, 40))
    m.action("wake", 2.0, [
        (0.0, slack),
        (0.7, with_(slack, end_l={"r": (0, 30, -10)})),
        (1.3, pose(rx=-4, up=-0.1, s=0.98, loop=(20, 0, 6), ends=(-10, 14))),
        (1.7, pose(rx=-3, up=0.05, s=1.03, loop=(-8, 0, 0), ends=(6, -4))),
        (2.0, REST),
    ])

    # 끊김 1.2(죽음 대신 — 쓰러지지 않는다): 감긴 실이 한 번 팽팽히 떨었다가 풀려 고리가 옆으로 쓰러지고, 몸이 낮은 뭉치로 퍼져
    # 가라앉는다(끝 자세에서 멈춘다 — 다 풀리면 렌더가 바닥 밑으로 더 내린다).
    m.action("cut", 1.2, [
        (0.0, REST),
        (0.12, pose(rx=-6, up=0.08, s=1.06, loop=(-14, 0, 0), ends=(-10, -10))),
        (0.5, pose(rx=10, ry=-8, up=-0.35, s=0.9, loop=(60, 30, 20), ends=(10, 50))),
        (1.2, pose(rx=8, ry=-10, up=-0.62, s=0.82, loop=(84, 46, 30), ends=(14, 64))),
    ])


def make():
    count = _build_lookup(MESHY_LOW)
    print("[knot] part tris", dict(sorted(count.items())))
    m = C.Model(NAME)
    objs = m.external(MESHY_LOW, H.classify, MESHY_PARTS)
    _place(objs)
    m.bone("root", (0, 0, 0))
    m.bone("body", BODY_PIVOT, "root")
    m.bone("loop", PIVOTS["loop"], "body")
    m.bone("end_l", PIVOTS["end_l"], "body")
    m.bone("end_r", PIVOTS["end_r"], "body")
    C.darken_grey(m.ext_img, GREY_K, GREY_SAT)
    fade_grey(m.ext_img, GREY_KEEP, GREY_SAT)
    m.build()
    acts(m)
    return m


PREVIEWS = [("idle", 0.0, ""), ("slam", 0.9, "_coil"), ("cut", 1.2, "_cut")]
CHECK = [("idle", 0.0), ("slam", 0.9), ("slam", 1.0), ("pull", 0.5), ("pull", 0.95), ("pull", 1.0), ("recover", 0.35),
         ("hurt", 0.12), ("wake", 0.0), ("wake", 1.3), ("cut", 0.5), ("cut", 1.2)]


def build(models_dir=C.MODELS_DIR, preview_dir=C.PREVIEW_DIR, check_dir=None):
    m = make()
    path = m.export(models_dir)
    for act, t, suffix in PREVIEWS:
        m.preview(os.path.join(preview_dir, f"{NAME}{suffix}.png"), act, t, yaw=-30)
    if check_dir:
        for act, t in CHECK:
            for yaw in (-30, 150):
                m.preview(os.path.join(check_dir, f"{NAME}_{act}_{int(t * 100):03d}_{yaw}.png"), act, t, yaw=yaw, elev=24)
        for name, yaw, elev in (("front", 0, 12), ("side", -90, 12), ("back", 180, 12), ("top", 0, 89)):
            m.preview(os.path.join(check_dir, f"{NAME}_{name}.png"), None, 0.0, yaw=yaw, elev=elev)
    return path


if __name__ == "__main__":
    md, pd = C.out_dirs()
    build(md, pd, os.environ.get("KR_CHECK_DIR"))
