"""수액 찾는 사슴벌레(목마른 뿌리의 필드 보스 — 0390 7절, 몸 0391).

Meshy 몸 — 둥근 겉날개 둘, 몸 절반만 한 큰 턱 둘, 큰 호박빛 눈 둘(`glow_eyes`), 겉날개 밑으로 샌 호박빛 수액(`glow_sap`), 두 마디 다리
여섯, 앞가슴에 박힌 마른 가지. 원본 `tools/art/sources/meshy/sap_beetle_v1.glb`(그림 `tools/art/sources/ai/knellroot/sap_beetle_v1_front.png`
→ Meshy API, 삼각형 3,500) → `meshy_convert.py ... 2.6 3800 256`. 덩이째 나눈다.

**받은 메시는 턱이 위로 서 있다** — 기둥을 물고 들이받는 몸이라 턱 둘을 뿌리에서 앞으로 `JAW_DOWN`도 눕혀 굽는다(쉬는 자세부터 앞을 본다).
온몸을 `SCALE`배로 키우고 앞가슴이 원점 바로 앞에 오게 옮긴다(판정은 원점의 원이라, 더 앞이면 붙어 선 방랑자를 머리가 덮는다). 바랜 분홍 잿빛으로 와서 그림의 흙빛으로 누른다(`_clay`).

뼈: root → body(배 · 겉날개) → head(머리 · 앞가슴) → jaw_l · jaw_r, root → leg_l0 … leg_r2(앞 → 뒤). 앞 = -Y, 왼쪽 = +X.

동작: idle 2.2↻ · walk 0.6↻ · slam 1.5(집기 — 정점 0.9 · 맞음 1.0) · charge_windup 0.85 · charge 0.3↻(들이받기) · plant 1.4(문 토막을 고개째
던진다 — 정점 0.9 · 맞음 1.0) · stuck 0.6↻(턱이 기둥에 박혀 버둥거린다 — 렌더가 `Enemy::jammed` 동안) · flip 0.5↻(뒤집혀 다리를 젓는다 —
`Enemy::flipped` 동안, 몸은 렌더가 뒤집는다) · recover 1.0 · hurt 0.4 · wake 2.0(0 = 다리를 접고 엎드렸다).

    blender --background --python tools/art/blender/sap_beetle.py
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as C  # noqa: E402
import hermit as H  # noqa: E402
from mathutils import Matrix, Vector  # noqa: E402

NAME = "sap_beetle"
MESHY_LOW = os.path.join(C.REPO, "tools", "art", "sources", "meshy", "sap_beetle_v1_low.glb")
LEGS = [f"leg_{s}{k}" for s in "lr" for k in range(3)]
MESHY_PARTS = {"body_geo": "body", "glow_sap": "body", "head_geo": "head", "glow_eyes": "head", "jaw_l_geo": "jaw_l", "jaw_r_geo": "jaw_r",
               **{f"{n}_geo": n for n in LEGS}}
# 치수(줄인 메시의 자리): 겉날개 y 0.2…1.91 · z 0.54…1.52, 머리 y -0.72…0.39, 턱의 뿌리 (±0.45, -0.42, 1.08).
SCALE, SHIFT = 1.15, 0.35
JAW = (0.45, -0.42, 1.08)
JAW_DOWN = 55.0
LEG_Y = (-0.17, 0.44, 1.05)
CLAY, GREY_SAT = (0.84, 0.76, 0.64), 0.4


def at(x, y, z):
    """받은 메시의 자리 → 게임의 자리."""
    return (x * SCALE, (y - SHIFT) * SCALE, z * SCALE)


def _build_lookup(path):
    tris = H._triangles(path)
    cols = C.face_colors(path)
    H.LOOKUP.clear()
    count = {}
    for isl in H._islands(tris):
        pts = [p for t in isl for p in tris[t]]
        lo = [min(p[a] for p in pts) for a in range(3)]
        hi = [max(p[a] for p in pts) for a in range(3)]
        mid = [(a + b) / 2 for a, b in zip(lo, hi)]
        side = "l" if mid[0] > 0 else "r"
        for t in isl:
            c, (h, s, v) = cols[t]
            amber = 0.04 < h < 0.18 and s > 0.45 and v > 0.4
            if hi[2] > 2.0:
                part = f"jaw_{side}_geo"
            elif hi[2] < 0.52 and abs(mid[0]) > 0.4:
                part = f"leg_{side}{min(range(3), key=lambda k: abs(mid[1] - LEG_Y[k]))}_geo"
            elif hi[1] > 1.0:
                part = "glow_sap" if amber else "body_geo"
            elif amber and len(isl) < 60:
                part = "glow_eyes"
            else:
                part = "head_geo"
            H.LOOKUP.setdefault(H._key(c), []).append((c, part))
            count[part] = count.get(part, 0) + 1
    return count


def _clay(img):
    """바랜 분홍 잿빛(채도 낮은 칸)만 흙빛으로 — 눈과 수액의 호박빛은 그대로."""
    import numpy as np
    px = np.array(img.pixels[:], dtype=np.float32).reshape(-1, 4)
    mx, mn = px[:, :3].max(axis=1), px[:, :3].min(axis=1)
    pick = (mx - mn) < GREY_SAT * np.maximum(mx, 1e-4)
    px[pick, :3] *= np.array(CLAY, dtype=np.float32)
    img.pixels.foreach_set(px.ravel())
    img.update()


def legs(f, spread=0.0):
    """다리 여섯: f(쪽, 차례) = 앞뒤 각(도, - = 앞으로), spread = 바깥으로 벌리기."""
    return {f"leg_{s}{k}": {"r": (f(s, k), spread * (-1 if s == "l" else 1), 0)} for s in "lr" for k in range(3)}


def jaws(open_=0.0, rx=0.0):
    """큰 턱 둘: open_ = 벌리기(도, + = 바깥), rx = + 아래 · - 위."""
    return {"jaw_l": {"r": (rx, 0, open_)}, "jaw_r": {"r": (rx, 0, -open_)}}


def pose(pitch=0.0, up=0.0, slide=0.0, head=0.0, look=0.0, roll=0.0, yaw=0.0):
    """pitch = 온몸 숙이기(도, + = 앞을 낮춘다)."""
    return {"root": {"l": (0, slide, up), "r": (pitch, roll, yaw)}, "head": {"r": (head, 0, look)}}


REST = {**pose(), **jaws(), **legs(lambda s, k: 0.0)}


def acts(m):
    m.action("idle", 2.2, [
        (0.0, {**pose(look=6), **jaws(2)}),
        (0.55, {**pose(up=-0.03, head=4), **jaws(8)}),
        (1.1, {**pose(look=-6), **jaws(2)}),
        (1.65, {**pose(up=-0.03, head=4), **jaws(10)}),
    ], loop=True)

    def gait(ph, amp):
        w = math.sin(ph)
        return legs(lambda s, k: amp * w * (1 if (k % 2 == 0) == (s == "l") else -1))

    def cycle(n, dur, amp, base):
        out = []
        for i in range(n):
            ph = 2 * math.pi * i / n
            b = {**REST, **base, **gait(ph, amp)}
            r = b["root"]
            b["root"] = {"l": (0, r["l"][1], r["l"][2] + 0.04 * abs(math.cos(ph))), "r": (r["r"][0], 3 * math.sin(ph), 0)}
            out.append((dur * i / n, b))
        return out

    m.action("walk", 0.6, cycle(4, 0.6, 30, {**pose(head=-3), **jaws(4)}), loop=True)

    # 집기 1.5(`Atk::Slam` — 앞 60°): 뒤로 물러 턱을 활짝 벌려 들었다가 온몸으로 내밀며 다문다.
    wide = {**pose(pitch=-9, up=0.06, slide=0.3, head=-10), **jaws(44, -10), **legs(lambda s, k: -14)}
    snap = {**pose(pitch=5, up=-0.06, slide=-0.5, head=6), **jaws(-13, 6), **legs(lambda s, k: 24)}
    m.action("slam", 1.5, [
        (0.0, REST),
        (0.55, wide),
        (0.9, {**wide, **pose(pitch=-11, up=0.07, slide=0.36, head=-13), **jaws(50, -12)}),
        (1.0, snap),
        (1.2, {**snap, **jaws(-10, 6)}),
        (1.5, REST),
    ], linear=(0.9,))

    # 들이받기: 예고 0.85 동안 머리를 바닥까지 숙이고 뒷다리로 땅을 긁는다.
    low = {**pose(pitch=9, up=-0.06, slide=0.25, head=12), **jaws(16, 4)}
    m.action("charge_windup", 0.85, [
        (0.0, REST),
        (0.3, {**low, **legs(lambda s, k: 20 if k == 2 and s == "l" else -8)}),
        (0.5, {**low, **legs(lambda s, k: 20 if k == 2 and s == "r" else -8)}),
        (0.85, {**low, **pose(pitch=11, up=-0.09, slide=0.42, head=14), **jaws(20, 4), **legs(lambda s, k: -20)}),
    ])
    m.action("charge", 0.3, cycle(4, 0.3, 42, {**pose(pitch=8, up=-0.02, head=10), **jaws(20, 4)}), loop=True)

    # 던지기 1.4(`Atk::Plant`): 문 토막을 옆으로 젖혔다가(정점) 고개째 휘둘러 놓는다.
    m.action("plant", 1.4, [
        (0.0, {**REST, **jaws(-6)}),
        (0.5, {**pose(pitch=6, up=-0.04, slide=0.2, head=16), **jaws(-6, 4), **legs(lambda s, k: -10)}),
        (0.9, {**pose(pitch=8, up=-0.06, slide=0.26, head=20), **jaws(-6, 6), **legs(lambda s, k: -14)}),
        (1.0, {**pose(pitch=-13, up=0.1, slide=-0.1, head=-26), **jaws(36, -10), **legs(lambda s, k: 14)}),
        (1.15, {**pose(pitch=-9, up=0.06, head=-20), **jaws(30, -8), **legs(lambda s, k: 8)}),
        (1.4, REST),
    ], linear=(0.9,))

    # 박힘 0.6↻: 턱은 기둥에 물린 채 몸만 뒤로 당기며 좌우로 비튼다.
    def pull(s, back):
        return {**pose(pitch=-3, slide=back, head=4, look=-10 * s, yaw=9 * s), **jaws(-4, 2),
                **legs(lambda sd, k: (26 if (k % 2 == 0) == (sd == "l") else -14) * s)}

    m.action("stuck", 0.6, [(0.0, pull(1, 0.16)), (0.15, pull(1, 0.0)), (0.3, pull(-1, 0.16)), (0.45, pull(-1, 0.0))], loop=True)

    # 뒤집힘 0.5↻: 다리 여섯이 허공을 젓고 턱이 여닫힌다.
    flail = []
    for i in range(4):
        ph = 2 * math.pi * i / 4
        flail.append((0.5 * i / 4, {**pose(roll=5 * math.sin(ph), head=8 * math.cos(ph)), **jaws(14 + 14 * math.sin(ph)),
                                    **legs(lambda s, k, p=ph: 38 * math.sin(p + k * 2.1 + (0 if s == "l" else 1.3)), 16)}))
    m.action("flip", 0.5, flail, loop=True)

    m.action("recover", 1.0, [
        (0.0, {**pose(pitch=5, up=-0.05, head=8), **jaws(-6, 4)}),
        (0.3, {**pose(pitch=4, up=-0.12, head=12), **jaws(12, 10), **legs(lambda s, k: 0.0, 10)}),
        (0.7, {**pose(up=-0.04, head=4), **jaws(6, 3)}),
        (1.0, REST),
    ])
    m.action("hurt", 0.4, [
        (0.0, REST),
        (0.08, {**pose(pitch=-8, slide=0.14, head=-12, look=9), **jaws(24, -6), **legs(lambda s, k: -12)}),
        (0.4, REST),
    ])

    # 깨어남 2.0: 다리를 접고 배를 바닥에 붙였다 → 턱을 떨고 → 일어선다.
    flat = {**pose(up=-0.2, head=14), **jaws(-10, 8), **legs(lambda s, k: 0.0, 38)}
    m.action("wake", 2.0, [
        (0.0, flat),
        (0.6, {**flat, **jaws(4, 6)}),
        (0.8, {**flat, **jaws(-8, 6)}),
        (1.3, {**pose(pitch=-8, up=0.05, head=-14), **jaws(36, -10), **legs(lambda s, k: -6)}),
        (1.6, {**pose(pitch=-6, up=0.03, head=-10), **jaws(-6, -4)}),
        (2.0, REST),
    ])


def make():
    print(f"[{NAME}] part tris", dict(sorted(_build_lookup(MESHY_LOW).items())))
    m = C.Model(NAME)
    m.bone("root", (0, 0, 0))
    m.bone("body", at(0, 0.9, 0.7), "root")
    m.bone("head", at(0, 0.25, 0.75), "body")
    for s, sx in (("l", 1), ("r", -1)):
        m.bone(f"jaw_{s}", at(JAW[0] * sx, JAW[1], JAW[2]), "head")
        for k in range(3):
            m.bone(f"leg_{s}{k}", at(0.5 * sx, LEG_Y[k], 0.42), "root")
    objs = m.external(MESHY_LOW, H.classify, MESHY_PARTS)
    whole = Matrix.Scale(SCALE, 4) @ Matrix.Translation((0, -SHIFT, 0))
    for name, o in objs.items():
        t = whole
        if name.startswith("jaw_"):
            root = Vector((JAW[0] * (1 if "_l_" in name else -1), JAW[1], JAW[2]))
            t = whole @ Matrix.Translation(root) @ Matrix.Rotation(math.radians(JAW_DOWN), 4, "X") @ Matrix.Translation(-root)
        o.data.transform(t)
    _clay(m.ext_img)
    m.build()
    acts(m)
    return m


PREVIEWS = [("idle", 0.0, ""), ("slam", 0.9, "_slam")]
CHECK = [("idle", 0.0), ("walk", 0.15), ("slam", 0.9), ("slam", 1.0), ("charge_windup", 0.85), ("charge", 0.08), ("plant", 0.9), ("plant", 1.0),
         ("stuck", 0.0), ("flip", 0.12), ("recover", 0.3), ("hurt", 0.08), ("wake", 0.0), ("wake", 1.3)]


def build(models_dir=C.MODELS_DIR, preview_dir=C.PREVIEW_DIR, check_dir=None):
    m = make()
    path = m.export(models_dir)
    for act, t, suffix in PREVIEWS:
        m.preview(os.path.join(preview_dir, f"{NAME}{suffix}.png"), act, t, yaw=-50)
    if check_dir:
        for act, t in CHECK:
            for yaw in (-50, 130):
                m.preview(os.path.join(check_dir, f"{NAME}_{act}_{int(t * 100):03d}_{yaw}.png"), act, t, yaw=yaw, elev=24)
    return path


if __name__ == "__main__":
    md, pd = C.out_dirs()
    build(md, pd, os.environ.get("KR_CHECK_DIR"))
