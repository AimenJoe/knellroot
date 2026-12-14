"""줄 매달이(울림이 머무는 곳의 잡몹 — 0384 6절, 몸 0385).

Meshy 몸 — 평생 높은 방의 삼베 종줄에 매달려 산 작은 늘보원숭이(로리스). 큰 둥근 머리에 낮게 붙은 아주 큰 호박빛 눈, 짧은 몸과
다리, 발목 가까이까지 늘어지는 긴 팔과 큰 손, 손목에 감긴 삼베 올, 왼팔(+X)을 감은 보라 뿌리. 키 1.5 m. 원본
`tools/art/sources/meshy/hanger_v1.glb`(나노바나나 그림 `tools/art/sources/ai/knellroot/hanger_v1_front.png` → Meshy 웹 앱 Agent로 사장이
받은 것, 삼각형 1,391) → `meshy_convert.py ... 1.5 1600 256`(줄이지 않고 통과). 몸 · 머리 · 팔다리는 한 덩이라 자리로 가르고(머리 = 목 위,
팔 = 어깨 밖 · 손, 다리 = 골반 아래 안쪽), 삼베 올 · 뿌리의 작은 덩이는 그 쪽 팔에 붙인다.

**줄은 그리지 않는다** — 게임이 머리 위로 그린다(`render/actors.rs`). 매달린 동안(`Enemy::hung`)은 렌더가 `hang`을 튼다: 두 팔을
머리 위로 뻗어 줄을 쥐고 다리를 늘어뜨려 흔들린다. 잡으러 내려오기 · 떨어진 뒤의 내려치기는 같은 `attack`(`Atk::Smash`)이다 — 두 팔을
머리 위로 들었다(줄을 쥔 자세 그대로) 긴 팔로 내리친다. 정점 0.5 · 맞음 0.62는 `render::STRIKE_KEYS`와 같다(잔재와 같은 박자).

뼈: root → body(골반) → head(목) · arm_l · arm_r(어깨), root → leg_l · leg_r. 왼쪽 = +X, 앞 = -Y.

동작: idle 2.0↻ · walk 1.0↻ · attack 1.3(정점 0.5 · 맞음 0.62) · hurt 0.3 · hang 2.0↻.

    blender --background --python tools/art/blender/hanger.py
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as C  # noqa: E402
import hermit as H  # noqa: E402  (덩이 나누기 · GLB 삼각형 읽기를 같이 쓴다)

NAME = "hanger"

MESHY_LOW = os.path.join(C.REPO, "tools", "art", "sources", "meshy", "hanger_v1_low.glb")
MESHY_PARTS = {"body_geo": "body", "head_geo": "head", "glow_eyes": "head", "arm_l_geo": "arm_l", "arm_r_geo": "arm_r",
               "leg_l_geo": "leg_l", "leg_r_geo": "leg_r"}
# 치수(줄인 메시 — 키 1.5 m, 앞 = -Y): 몸 덩이 x -0.7…0.6 · z 0…1.5, 손 |x| 0.4…0.7 · z 0…0.3, 다리 |x| < 0.33 · z 0…0.25,
# 어깨 |x| ≈ 0.24 · z ≈ 0.9, 머리 z 0.95…1.5. 삼베 올은 손목(|x| 0.3…0.67 · z 0.28…0.53), 뿌리는 왼팔(x 0.18…0.54 · z 0.35…1.05).
HIP_Z = 0.3
NECK_Z = 0.95
SHOULDER = (0.24, 0.0, 0.88)
NECK_CUT = 0.95  # 면 가운데가 이보다 높으면 머리
ARM_X = 0.24  # 목 아래에서 이보다 바깥이면 팔
HAND_X = 0.36  # 골반 아래에서 이보다 바깥이면 손(팔), 안쪽이면 다리
GREY_K = 0.8
GREY_SAT = 0.2


def _amber(h, s, v):
    return 0.03 < h < 0.16 and s > 0.45 and v > 0.45


def _build_lookup(path):
    tris = H._triangles(path)
    cols = C.face_colors(path)
    assert len(tris) == len(cols), (len(tris), len(cols))
    H.LOOKUP.clear()
    count = {}
    isls = sorted(H._islands(tris), key=len, reverse=True)
    for i, isl in enumerate(isls):
        pts = [p for t in isl for p in tris[t]]
        cx = sum(p[0] for p in pts) / len(pts)
        for t in isl:
            c, (h, s, v) = cols[t]
            x, _, z = c
            if i > 0:  # 손목의 삼베 올 · 팔의 뿌리: 그 쪽 팔
                p = "arm_l_geo" if cx > 0 else "arm_r_geo"
            elif z > NECK_CUT:
                p = "glow_eyes" if _amber(h, s, v) else "head_geo"
            elif z < HIP_Z:
                if abs(x) >= HAND_X:
                    p = "arm_l_geo" if x > 0 else "arm_r_geo"
                else:
                    p = "leg_l_geo" if x > 0 else "leg_r_geo"
            elif abs(x) > ARM_X:
                p = "arm_l_geo" if x > 0 else "arm_r_geo"
            else:
                p = "body_geo"
            H.LOOKUP.setdefault(H._key(c), []).append((c, p))
            count[p] = count.get(p, 0) + 1
    return count


def acts(m):
    base = {"body": {"r": (0, 0, 0)}, "arm_l": {"r": (0, 0, 0)}, "arm_r": {"r": (0, 0, 0)}}

    # 쉼 2.0↻: 졸린 듯 옆으로 흔들흔들, 긴 팔이 한 박자 늦게 그네처럼 따라온다.
    m.action("idle", 2.0, [
        (0.0, {"body": {"r": (0, -3, 2)}, "head": {"r": (2, 0, 6)}, "arm_l": {"r": (4, 0, -3)}, "arm_r": {"r": (-4, 0, -3)}}),
        (1.0, {"body": {"r": (2, 3, -2)}, "head": {"r": (-2, 0, -6)}, "arm_l": {"r": (-4, 0, 3)}, "arm_r": {"r": (4, 0, 3)},
               "root": {"l": (0, 0, -0.015)}}),
    ], loop=True)

    # 걸음 1.0↻: 짧은 다리로 뒤뚱(디딘 발 쪽으로 온몸이 기운다 — 0173), 긴 팔은 땅 가까이서 크게 늦게 흔들린다.
    m.action("walk", 1.0, [
        (0.0, {"root": {"l": (0, 0, -0.03), "r": (3, -8, 0)}, "leg_l": {"r": (-28, 0, 0)}, "leg_r": {"r": (24, 0, 0)},
               "body": {"r": (6, -6, 6), "s": (1.06, 1.06, 0.92)}, "head": {"r": (4, 8, -6)},
               "arm_l": {"r": (24, -4, 0)}, "arm_r": {"r": (-28, 4, 0)}}),
        (0.25, {"root": {"l": (0, 0, 0.07)}, "leg_l": {"r": (-4, 0, 0)}, "leg_r": {"r": (4, 0, 0)},
                "body": {"r": (-2, 0, 0), "s": (0.96, 0.96, 1.08)}, "head": {"r": (-4, 0, 0)},
                "arm_l": {"r": (0, -6, 0)}, "arm_r": {"r": (-4, 6, 0)}}),
        (0.5, {"root": {"l": (0, 0, -0.03), "r": (3, 8, 0)}, "leg_l": {"r": (24, 0, 0)}, "leg_r": {"r": (-28, 0, 0)},
               "body": {"r": (6, 6, -6), "s": (1.06, 1.06, 0.92)}, "head": {"r": (4, -8, 6)},
               "arm_l": {"r": (-28, -4, 0)}, "arm_r": {"r": (24, 4, 0)}}),
        (0.75, {"root": {"l": (0, 0, 0.07)}, "leg_l": {"r": (4, 0, 0)}, "leg_r": {"r": (-4, 0, 0)},
                "body": {"r": (-2, 0, 0), "s": (0.96, 0.96, 1.08)}, "head": {"r": (-4, 0, 0)},
                "arm_l": {"r": (-4, -6, 0)}, "arm_r": {"r": (0, 6, 0)}}),
    ], loop=True)

    # 내려치기 1.3(`Atk::Smash`, 정점 0.5 · 맞음 0.62): 한 번 움츠렸다 두 팔을 머리 위로 뻗어(줄을 쥔 자세) 까치발로 늘어나고,
    # 긴 팔을 앞으로 크게 휘둘러 내리친다(몸이 납작). 줄에서 내려와 잡을 때도, 떨어진 뒤 땅에서 칠 때도 같은 동작.
    up = {"root": {"l": (0, 0.06, 0.1)}, "body": {"r": (-18, 0, 0), "s": (0.92, 0.92, 1.16)}, "head": {"r": (-16, 0, 0)},
          "arm_l": {"r": (-170, -12, 0)}, "arm_r": {"r": (-170, 12, 0)}, "leg_l": {"r": (-4, 0, 0)}, "leg_r": {"r": (6, 0, 0)}}
    m.action("attack", 1.3, [
        (0.0, base),
        (0.14, {"root": {"l": (0, 0, -0.06)}, "body": {"r": (12, 0, 0), "s": (1.08, 1.08, 0.86)}, "head": {"r": (8, 0, 0)},
                "arm_l": {"r": (20, -6, 0)}, "arm_r": {"r": (20, 6, 0)}, "leg_l": {"r": (-14, 0, 0)}, "leg_r": {"r": (12, 0, 0)}}),
        (0.42, up),
        (0.5, {**up, "arm_l": {"r": (-178, -14, 0)}, "arm_r": {"r": (-178, 14, 0)}}),
        (0.62, {"root": {"l": (0, -0.06, -0.06)}, "body": {"r": (26, 0, 0), "s": (1.12, 1.12, 0.8)}, "head": {"r": (14, 0, 0)},
                "arm_l": {"r": (-70, -6, 0)}, "arm_r": {"r": (-70, 6, 0)}, "leg_l": {"r": (-18, 0, 0)}, "leg_r": {"r": (16, 0, 0)}}),
        (0.72, {"root": {"l": (0, -0.06, -0.07)}, "body": {"r": (28, 0, 0), "s": (1.06, 1.06, 0.9)}, "head": {"r": (16, 0, 0)},
                "arm_l": {"r": (-60, -6, 0)}, "arm_r": {"r": (-60, 6, 0)}, "leg_l": {"r": (-18, 0, 0)}, "leg_r": {"r": (16, 0, 0)}}),
        (1.0, {"root": {"l": (0, -0.03, -0.04)}, "body": {"r": (14, 0, 0)}, "head": {"r": (8, 0, 0)},
               "arm_l": {"r": (-40, -4, 0)}, "arm_r": {"r": (-42, 4, 0)}, "leg_l": {"r": (-10, 0, 0)}, "leg_r": {"r": (8, 0, 0)}}),
        (1.3, base),
    ], linear=(0.5,))

    # 맞음 0.3: 큰 머리가 젖혀지고 긴 팔이 바깥으로 튄다.
    m.action("hurt", 0.3, [
        (0.0, base),
        (0.05, {"root": {"l": (0, 0.05, 0)}, "body": {"r": (-12, 4, 0)}, "head": {"r": (-16, 0, 8)},
                "arm_l": {"r": (10, -24, 0)}, "arm_r": {"r": (14, 26, 0)}}),
        (0.3, base),
    ])

    # 매달림 2.0↻(`Enemy::hung` — 렌더가 튼다): 두 팔을 머리 위로 뻗어 줄을 쥐고, 다리를 늘어뜨려 그네처럼 앞뒤로 흔들린다.
    # 줄 끝(머리 위)에서 매달린 몸이라 손은 거의 그대로, 몸 · 다리만 흔들린다.
    hang = {"arm_l": {"r": (-172, -8, 0)}, "arm_r": {"r": (-172, 8, 0)}, "leg_l": {"r": (14, 0, 0)}, "leg_r": {"r": (8, 0, 0)}}
    m.action("hang", 2.0, [
        (0.0, {**hang, "body": {"r": (-6, 0, 3)}, "head": {"r": (-8, 0, 4)}, "leg_l": {"r": (22, 0, 0)}, "leg_r": {"r": (14, 0, 0)}}),
        (1.0, {**hang, "body": {"r": (5, 0, -3)}, "head": {"r": (-2, 0, -4)}, "leg_l": {"r": (-6, 0, 0)}, "leg_r": {"r": (-12, 0, 0)},
               "arm_l": {"r": (-168, -8, 0)}, "arm_r": {"r": (-168, 8, 0)}}),
    ], loop=True)


def make():
    count = _build_lookup(MESHY_LOW)
    print("[hanger] part tris", dict(sorted(count.items())))
    m = C.Model(NAME)
    sx, sy, sz = SHOULDER
    m.bone("root", (0, 0, 0))
    m.bone("body", (0, 0, HIP_Z), "root")
    m.bone("head", (0, 0.0, NECK_Z), "body")
    m.bone("arm_l", (sx, sy, sz), "body")
    m.bone("arm_r", (-sx, sy, sz), "body")
    m.bone("leg_l", (0.12, 0, HIP_Z), "root")
    m.bone("leg_r", (-0.12, 0, HIP_Z), "root")
    m.external(MESHY_LOW, H.classify, MESHY_PARTS)
    C.darken_grey(m.ext_img, GREY_K, GREY_SAT)
    m.build()
    acts(m)
    return m


PREVIEWS = [("idle", 0.0, ""), ("hang", 0.0, "_hang")]
CHECK = [("idle", 0.0), ("walk", 0.0), ("walk", 0.25), ("walk", 0.5), ("attack", 0.14), ("attack", 0.5), ("attack", 0.62),
         ("hurt", 0.05), ("hang", 0.0), ("hang", 1.0)]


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
