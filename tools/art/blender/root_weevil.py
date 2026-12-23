"""물 찾는 뿌리벌레(목마른 뿌리의 잡몹 — 0390 6절).

바구미: 마른 씨앗 같은 둥근 배에 큰 띠 셋, 빨대처럼 길게 휜 주둥이, 그 밑동의 호박빛 눈 둘(`glow_eyes`), 가는 다리 여섯, 등에 박힌 마른
뿌리 하나. 물을 찾는 것이 하는 일의 전부라 주둥이가 실루엣이다. 원본 `tools/art/sources/meshy/root_weevil_v1.glb`(그림
`tools/art/sources/ai/knellroot/root_weevil_v1_front.png` → Meshy API) → `meshy_convert.py ... 1.1 1500 256`. 덩이째 나눈다(다리 여섯 · 눈 둘 ·
더듬이 둘 · 뿌리 · 몸), 몸 덩이는 목(y)에서 머리와 배로 가른다.

뼈: root → body(배 · 등의 뿌리) → head(주둥이 · 눈 · 더듬이), root → leg_l0 … leg_r2(앞 → 뒤, 왼쪽 = +X). 앞 = -Y.

동작: idle 1.2↻(주둥이로 좌우를 더듬는다) · walk 0.32↻(셋씩 번갈아 종종) · attack 1.0(정점 0.3 · 맞음 0.42 — 주둥이를 쳐들었다 찌른다) ·
drink 1.0↻(앞을 낮추고 주둥이를 물에 담가 꿀꺽인다 — 렌더가 `Thirst::Drink`에 튼다) · hurt 0.3.

    blender --background --python tools/art/blender/root_weevil.py
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from mathutils import Matrix  # noqa: E402

import common as C  # noqa: E402
import hermit as H  # noqa: E402

NAME = "root_weevil"
MESHY_LOW = os.path.join(C.REPO, "tools", "art", "sources", "meshy", "root_weevil_v1_low.glb")
LEGS = [f"leg_{s}{k}" for s in "lr" for k in range(3)]
MESHY_PARTS = {"body_geo": "body", "head_geo": "head", "glow_eyes": "head", **{f"{n}_geo": n for n in LEGS}}
# 치수(키 1.1 m — 등의 뿌리 끝, 앞 = -Y): 배 x ±0.34 · y -0.3…0.34 · z 0.2…0.77, 주둥이 끝 y -0.84 · z 0.11, 다리 z 0…0.3.
NECK = (0.0, -0.29, 0.44)
LEG_Y = (-0.27, -0.06, 0.19)  # 다리 셋의 앞 · 가운데 · 뒤
HIP_Y = (-0.18, -0.06, 0.09)  # 다리가 배에 붙은 자리(도는 축) — 다리 한가운데를 축으로 돌리면 걸을 때 뒷다리가 배에서 떨어진다
# 몸을 뒤로 물린다(m) — 긴 주둥이까지 재서 앞뒤의 가운데가 판정 원(반지름 0.45)의 가운데에 오게.
BACK = 0.2
LEG_X, LEG_Z = 0.13, 0.27
GREY_K = 0.92


def _build_lookup(path):
    tris = H._triangles(path)
    cols = C.face_colors(path)
    H.LOOKUP.clear()
    count = {}
    isls = sorted(H._islands(tris), key=len, reverse=True)
    for i, isl in enumerate(isls):
        pts = [p for t in isl for p in tris[t]]
        mid = [sum(p[a] for p in pts) / len(pts) for a in range(3)]
        top = max(p[2] for p in pts)
        sat = sum(cols[t][1][1] for t in isl) / len(isl)
        if sat > 0.55:
            part = "glow_eyes"
        elif top < 0.36 and i > 0:
            k = min(range(3), key=lambda j: abs(mid[1] - LEG_Y[j]))
            part = f"leg_{'l' if mid[0] > 0 else 'r'}{k}_geo"
        elif i > 0 and mid[1] < NECK[1]:
            part = "head_geo"  # 더듬이
        else:
            part = "body_geo"
        for t in isl:
            c = tuple(sum(p[a] for p in tris[t]) / 3 for a in range(3))
            p = "head_geo" if part == "body_geo" and c[1] < NECK[1] else part
            H.LOOKUP.setdefault(H._key(c), []).append((c, p))
            count[p] = count.get(p, 0) + 1
    return count


def legs(f, lift=0.0):
    """다리 여섯: f(쪽, 차례) = 앞뒤 각(도, - = 앞으로)."""
    return {f"leg_{s}{k}": {"r": (f(s, k), lift * (1 if s == "l" else -1), 0)} for s in "lr" for k in range(3)}


STILL = legs(lambda s, k: 0.0)
REST = {"root": {"l": (0, 0, 0), "r": (0, 0, 0)}, "body": {"r": (0, 0, 0), "s": (1, 1, 1)}, "head": {"r": (0, 0, 0)}, **STILL}


def with_(base, **more):
    return {**base, **more}


def acts(m):
    m.action("idle", 1.2, [
        (0.0, with_(REST, head={"r": (4, 0, 14)})),
        (0.3, with_(REST, head={"r": (-6, 0, 0)}, body={"s": (1.02, 1.02, 1.03)})),
        (0.6, with_(REST, head={"r": (4, 0, -14)})),
        (0.9, with_(REST, head={"r": (-6, 0, 0)}, body={"s": (1.02, 1.02, 1.03)})),
    ], loop=True)

    # 종종걸음 0.32↻(3.8 m/s): 셋씩 번갈아(왼 앞 · 왼 뒤 · 오른 가운데 / 나머지), 배는 디딜 때 통통.
    walk = []
    for i in range(4):
        ph = 2 * math.pi * i / 4
        sw = math.sin(ph)
        gait = legs(lambda s, k, w=sw: 34 * w * (1 if (k % 2 == 0) == (s == "l") else -1))
        walk.append((0.32 * i / 4, {**REST, **gait, "root": {"l": (0, 0, 0.03 * abs(math.cos(ph))), "r": (0, 4 * sw, 0)},
                                     "head": {"r": (-6 + 5 * math.cos(2 * ph), 0, 5 * sw)}}))
    m.action("walk", 0.32, walk, loop=True)

    # 주둥이 찌르기 1.0(`Atk::Slam`): 움츠렸다가 앞을 들고 주둥이를 쳐든다 → 온몸으로 내밀며 찌른다.
    back = with_(REST, root={"l": (0, 0.12, 0.06), "r": (-14, 0, 0)}, head={"r": (-46, 0, 0)}, body={"s": (1.05, 0.94, 1.05)},
                 **legs(lambda s, k: -14 if k == 0 else 6))
    stab = with_(REST, root={"l": (0, -0.24, 0.0), "r": (7, 0, 0)}, head={"r": (18, 0, 0)}, body={"s": (0.94, 1.12, 0.94)},
                 **legs(lambda s, k: 24))
    m.action("attack", 1.0, [
        (0.0, REST),
        (0.1, with_(REST, root={"l": (0, 0.03, -0.03)}, head={"r": (10, 0, 0)}, body={"s": (1.06, 1.0, 0.92)})),
        (0.3, back),
        (0.42, stab),
        (0.52, with_(stab, head={"r": (24, 0, 0)}, root={"l": (0, -0.2, 0.0), "r": (5, 0, 0)})),
        (0.75, with_(REST, head={"r": (8, 0, 0)}, root={"l": (0, -0.05, 0), "r": (0, 0, 0)})),
        (1.0, REST),
    ], linear=(0.3,))

    # 마시기 1.0↻: 앞다리를 굽혀 앞을 낮추고 주둥이를 담근다. 꿀꺽일 때마다 배가 부푼다.
    sip = with_(REST, root={"l": (0, -0.04, -0.03), "r": (9, 0, 0)}, head={"r": (12, 0, 0)}, **legs(lambda s, k: -22 if k == 0 else 0))
    m.action("drink", 1.0, [
        (0.0, sip),
        (0.25, with_(sip, head={"r": (8, 0, 0)}, body={"s": (1.0, 1.05, 0.98)})),
        (0.5, with_(sip, body={"s": (1.09, 1.03, 1.09)})),
        (0.75, with_(sip, head={"r": (15, 0, 0)}, body={"s": (1.03, 1.0, 1.03)})),
    ], loop=True)

    m.action("hurt", 0.3, [
        (0.0, REST),
        (0.06, with_(REST, root={"l": (0, 0.08, 0.02), "r": (-10, 6, 0)}, head={"r": (-24, 0, 12)}, body={"s": (1.05, 1.05, 0.9)})),
        (0.3, REST),
    ])


def make():
    print(f"[{NAME}] part tris", dict(sorted(_build_lookup(MESHY_LOW).items())))
    m = C.Model(NAME)
    m.bone("root", (0, 0, 0))
    m.bone("body", (0, BACK, 0.4), "root")
    m.bone("head", (NECK[0], NECK[1] + BACK, NECK[2]), "body")
    for s, sx in (("l", 1), ("r", -1)):
        for k in range(3):
            m.bone(f"leg_{s}{k}", (LEG_X * sx, HIP_Y[k] + BACK, LEG_Z), "root")
    for o in m.external(MESHY_LOW, H.classify, MESHY_PARTS).values():
        o.data.transform(Matrix.Translation((0, BACK, 0)))
    C.darken_grey(m.ext_img, GREY_K, 0.4)
    m.build()
    acts(m)
    return m


PREVIEWS = [("idle", 0.0, ""), ("drink", 0.5, "_drink")]
CHECK = [("idle", 0.0), ("walk", 0.08), ("attack", 0.3), ("attack", 0.42), ("drink", 0.5), ("hurt", 0.06)]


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
