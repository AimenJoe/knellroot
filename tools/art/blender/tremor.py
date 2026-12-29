"""떨림벌레(울림이 머무는 곳의 잡몹 — 0384 6절, 몸 0385).

Meshy 몸 — 등 전체가 엎어 놓은 작은 종(어두운 청동 + 옅은 테)인 공벌레. 종 테 밑으로 둥근 잿빛 라벤더 머리와 낮게 붙은 호박빛 눈 둘,
앞으로 늘어진 더듬이 둘, 짧은 다리, 테 뒤에서 기어 나온 보라 뿌리. 키 0.6 m. 원본 `tools/art/sources/meshy/tremor_v1.glb`(나노바나나 그림
`tools/art/sources/ai/knellroot/tremor_v1_front.png` → Meshy 웹 앱 Agent로 사장이 받은 것, 삼각형 1,458) →
`meshy_convert.py ... 0.6 1500 256`(줄이지 않고 통과). 덩이는 넷: 몸(머리 · 다리 · 뿌리가 한 덩이) · 종 · 더듬이 둘. 몸 덩이는 자리와
빛깔로 가른다 — 다리(아주 낮은 면) · 뿌리(보라) · 눈(호박빛).

**판이 울면 같이 운다**(0384 6절): 둘레 내려치기(`Atk::Smash` → 동작 `attack`)는 앞을 들어 종을 들었다가 땅에 엎어 치고, 친 뒤 종이
떤다. 예고는 판과 같은 1초(`PLATE_TELE`) — 정점 0.5 · 맞음 0.6은 `render::STRIKE_KEYS`와 같다.

뼈: root → body(몸 · 머리 · 눈 · 뿌리) → shell(종 — 테 가운데) · ant_l · ant_r(더듬이 밑동), root → leg_l · leg_r(다리 — 왼쪽 = +X).
앞 = -Y.

동작: idle 1.6↻ · walk 0.4↻(종종걸음 — 1.5 m/s) · attack 1.0(정점 0.5 · 맞음 0.6) · hurt 0.3.

    blender --background --python tools/art/blender/tremor.py
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as C  # noqa: E402
import hermit as H  # noqa: E402  (덩이 나누기 · GLB 삼각형 읽기를 같이 쓴다)

NAME = "tremor"

MESHY_LOW = os.path.join(C.REPO, "tools", "art", "sources", "meshy", "tremor_v1_low.glb")
MESHY_PARTS = {"body_geo": "body", "glow_eyes": "body", "roots_geo": "body", "shell_geo": "shell",
               "ant_l_geo": "ant_l", "ant_r_geo": "ant_r", "leg_l_geo": "leg_l", "leg_r_geo": "leg_r"}
# 치수(줄인 메시 — 키 0.6 m, 앞 = -Y): 몸 x ±0.41 · y -0.33…0.46 · z 0…0.39, 종 x ±0.34 · y -0.35…0.42 · z 0.12…0.6,
# 더듬이 x 0.05…0.25 · y -0.51…-0.3 · z 0.01…0.17.
SHELL_PIVOT = (0.0, 0.04, 0.22)  # 종 테의 가운데
ANT_PIVOT = (0.1, -0.31, 0.14)  # 왼 더듬이 밑동(오른쪽은 x 반대)
LEG_PIVOT = (0.2, 0.0, 0.09)  # 왼쪽 다리 줄의 밑동
LEG_Z = 0.07  # 몸 덩이의 면 가운데가 이보다 낮으면 다리
GREY_K = 0.95  # 잿빛 머리 · 다리. 0.8은 울림의 달빛 자리 곁에서 바닥에 묻혔다(0400 7절)
GREY_SAT = 0.2
# 종의 어두운 청동을 밝힌다(0400 7절): 게임의 빛은 이미 상한이라 몸의 밝기는 텍스처가 정한다 — 그대로면 울림의 바닥과 거의 같은 밝기였다.
BRONZE_K = 1.8  # 1.5는 그늘진 달빛 자리 곁에서 아직 모자랐다. 잿빛 몸(GREY_K)은 쿼터뷰에 거의 안 보여 이것이 정한다


def _brighten_bronze(img, k):
    """청동 칸(따뜻한 빛깔 · 어둡다)만 k배 밝게 — 옅은 테 · 호박빛 눈 · 잿빛 몸 · 보라 뿌리는 그대로."""
    import numpy as np
    px = np.array(img.pixels[:], dtype=np.float32).reshape(-1, 4)
    r, g, b = px[:, 0], px[:, 1], px[:, 2]
    pick = (r > g) & (g > b * 1.15) & (r < 0.5) & (r > 0.1)
    px[pick, :3] *= k
    img.pixels.foreach_set(px.ravel())
    img.update()


def _amber(h, s, v):
    return 0.03 < h < 0.16 and s > 0.45 and v > 0.45


def _purple(h, s, v):
    return 0.7 < h < 0.9 and s > 0.3 and v < 0.45


def _build_lookup(path):
    tris = H._triangles(path)
    cols = C.face_colors(path)
    assert len(tris) == len(cols), (len(tris), len(cols))
    H.LOOKUP.clear()
    count = {}
    isls = sorted(H._islands(tris), key=len, reverse=True)
    for i, isl in enumerate(isls):
        pts = [p for t in isl for p in tris[t]]
        top = max(p[2] for p in pts)
        cx = sum(p[0] for p in pts) / len(pts)
        if len(isl) < 200:
            part = "ant_l_geo" if cx > 0 else "ant_r_geo"
        elif top > 0.5:
            part = "shell_geo"
        else:
            part = "body_geo"
        for t in isl:
            c, (h, s, v) = cols[t]
            p = part
            if part == "body_geo":
                if _purple(h, s, v):
                    p = "roots_geo"
                elif _amber(h, s, v):
                    p = "glow_eyes"
                elif c[2] < LEG_Z:
                    p = "leg_l_geo" if c[0] > 0 else "leg_r_geo"
            H.LOOKUP.setdefault(H._key(c), []).append((c, p))
            count[p] = count.get(p, 0) + 1
    return count


def with_(base, **more):
    out = dict(base)
    out.update(more)
    return out


def ants(rx=0.0, rz=0.0, spread=0.0):
    """더듬이 둘: rx = 들기(도, - = 위로), rz = 같이 좌우로, spread = 벌리기(도)."""
    return {"ant_l": {"r": (rx, 0, rz + spread)}, "ant_r": {"r": (rx, 0, rz - spread)}}


REST = {"root": {"l": (0, 0, 0), "r": (0, 0, 0)}, "body": {"r": (0, 0, 0), "s": (1, 1, 1)},
        "shell": {"r": (0, 0, 0), "l": (0, 0, 0), "s": (1, 1, 1)}, **ants()}


def acts(m):
    # 쉼 1.6↻: 몸이 숨처럼 아주 조금 부풀고, 더듬이가 하나씩 귀를 기울인다(듣는다).
    m.action("idle", 1.6, [
        (0.0, with_(REST, ant_l={"r": (-6, 0, 6)}, ant_r={"r": (2, 0, -2)})),
        (0.8, with_(REST, body={"s": (1.02, 1.02, 1.04)}, shell={"l": (0, 0, 0.008)},
                    ant_l={"r": (4, 0, 2)}, ant_r={"r": (-8, 0, -8)})),
    ], loop=True)

    # 종종걸음 0.4↻: 다리 줄 둘이 엇갈려 앞뒤로, 몸은 디딜 때마다 통통 튀고 옆으로 까딱, 종은 한 박자 늦게 흔들린다.
    walk = []
    n = 4
    for i in range(n):
        t = 0.4 * i / n
        ph = 2 * math.pi * i / n
        sw = math.sin(ph)
        walk.append((t, with_(REST, root={"l": (0, 0, 0.012 * abs(math.cos(ph))), "r": (0, 3 * sw, 0)},
                              leg_l={"r": (28 * sw, 0, 0)}, leg_r={"r": (-28 * sw, 0, 0)},
                              shell={"r": (0, 3 * math.sin(ph - 1.0), 0)},
                              **ants(rx=-6 * math.cos(ph), rz=4 * sw))))
    m.action("walk", 0.4, walk, loop=True)

    # 둘레 내려치기 1.0(`Atk::Smash`, 정점 0.5 · 맞음 0.6): 앞을 들어 종을 들어 올리고(종이 부푼다 — 소리를 머금는다) 버티다가
    # 종째 땅에 엎어 친다(몸이 납작). 친 뒤 종이 좌우로 떤다.
    lift = with_(REST, root={"l": (0, 0.05, 0.1), "r": (-26, 0, 0)}, body={"s": (0.96, 0.96, 1.1)},
                 shell={"r": (-6, 0, 0), "l": (0, 0, 0.06), "s": (1.08, 1.08, 1.08)},
                 leg_l={"r": (-30, 0, 0)}, leg_r={"r": (-30, 0, 0)}, **ants(rx=-30, spread=14))
    m.action("attack", 1.0, [
        (0.0, REST),
        (0.12, with_(REST, root={"l": (0, 0, -0.02)}, body={"s": (1.06, 1.06, 0.88)}, shell={"l": (0, 0, -0.02)}, **ants(rx=10))),
        (0.42, lift),
        (0.5, with_(lift, root={"l": (0, 0.06, 0.12), "r": (-30, 0, 0)}, shell={"r": (-8, 0, 0), "l": (0, 0, 0.08), "s": (1.1, 1.1, 1.1)})),
        (0.6, with_(REST, root={"l": (0, -0.02, -0.02), "r": (6, 0, 0)}, body={"s": (1.14, 1.14, 0.78)},
                    shell={"l": (0, 0, -0.05), "s": (1.06, 1.06, 0.94)}, leg_l={"r": (20, 0, 0)}, leg_r={"r": (20, 0, 0)},
                    **ants(rx=18, spread=-6))),
        (0.68, with_(REST, body={"s": (1.06, 1.06, 0.92)}, shell={"r": (0, 6, 0), "l": (0, 0, -0.02)}, **ants(rx=10))),
        (0.76, with_(REST, shell={"r": (0, -5, 0)}, **ants(rx=6, rz=6))),
        (0.84, with_(REST, shell={"r": (0, 3, 0)}, **ants(rx=2, rz=-4))),
        (0.92, with_(REST, shell={"r": (0, -1.5, 0)})),
        (1.0, REST),
    ], linear=(0.5,))

    # 맞음 0.3: 종 밑으로 움츠리고(몸이 납작) 뒤로 밀린다, 더듬이가 접힌다.
    m.action("hurt", 0.3, [
        (0.0, REST),
        (0.06, with_(REST, root={"l": (0, 0.04, 0), "r": (-8, 0, 4)}, body={"s": (1.04, 1.04, 0.86)}, shell={"r": (0, 4, 0), "l": (0, 0, -0.02)},
                     **ants(rx=24, spread=-10))),
        (0.3, REST),
    ])


def make():
    count = _build_lookup(MESHY_LOW)
    print("[tremor] part tris", dict(sorted(count.items())))
    m = C.Model(NAME)
    m.bone("root", (0, 0, 0))
    m.bone("body", (0, 0, 0.12), "root")
    m.bone("shell", SHELL_PIVOT, "body")
    x, y, z = ANT_PIVOT
    m.bone("ant_l", (x, y, z), "body")
    m.bone("ant_r", (-x, y, z), "body")
    x, y, z = LEG_PIVOT
    m.bone("leg_l", (x, y, z), "root")
    m.bone("leg_r", (-x, y, z), "root")
    m.external(MESHY_LOW, H.classify, MESHY_PARTS)
    C.darken_grey(m.ext_img, GREY_K, GREY_SAT)
    _brighten_bronze(m.ext_img, BRONZE_K)
    m.build()
    acts(m)
    return m


PREVIEWS = [("idle", 0.0, ""), ("attack", 0.5, "_attack")]
CHECK = [("idle", 0.0), ("walk", 0.0), ("walk", 0.1), ("walk", 0.2), ("attack", 0.12), ("attack", 0.5), ("attack", 0.6),
         ("attack", 0.76), ("hurt", 0.06)]


def build(models_dir=C.MODELS_DIR, preview_dir=C.PREVIEW_DIR, check_dir=None):
    m = make()
    path = m.export(models_dir)
    for act, t, suffix in PREVIEWS:
        m.preview(os.path.join(preview_dir, f"{NAME}{suffix}.png"), act, t, yaw=-50)
    if check_dir:
        for act, t in CHECK:
            for yaw in (-50, 130):
                m.preview(os.path.join(check_dir, f"{NAME}_{act}_{int(t * 100):03d}_{yaw}.png"), act, t, yaw=yaw, elev=24)
        for name, yaw in (("front", 0), ("side", -90), ("back", 180)):
            m.preview(os.path.join(check_dir, f"{NAME}_{name}.png"), None, 0.0, yaw=yaw, elev=12)
    return path


if __name__ == "__main__":
    md, pd = C.out_dirs()
    build(md, pd, os.environ.get("KR_CHECK_DIR"))
