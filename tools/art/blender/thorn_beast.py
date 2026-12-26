"""가시짐승(돌진하는 적, 네 발).

지금(0060 W3): Meshy 몸 — 색을 잃은 통통한 아기 멧돼지, 등을 따라 보라 가시 뿌리 갈기, 호박빛 큰 눈 둘(glow_eyes), 옆구리 금.
키 1.3m(가시 끝까지, 등 ≈ 0.95)·길이 1.45m. 원본 `tools/art/sources/meshy/thorn_v2.glb`(Meshy 6 Lite, CC BY 4.0)
→ `meshy_convert.py ... 1.3 700 128`. 옛 상자 몸(짙은 뿌리 몸·뼈빛 가시·엄니)은 `make_blocks()`.

    blender --background --python tools/art/blender/thorn_beast.py
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as C  # noqa: E402

NAME = "thorn_beast"
LEGS = (("fl", 0.20, -0.26), ("fr", -0.20, -0.26), ("bl", 0.19, 0.34), ("br", -0.19, 0.34))

MESHY_LOW = os.path.join(C.REPO, "tools", "art", "sources", "meshy", "thorn_v3_low.glb")
MESHY_PARTS = {"head_geo": "head", "body_geo": "body", "tail_geo": "tail", "glow_eyes": "head",
               "leg_fl_geo": "leg_fl", "leg_fr_geo": "leg_fr", "leg_bl_geo": "leg_bl", "leg_br_geo": "leg_br"}
# 치수(앞 = -Y, 캐릭터 왼쪽 = +X) — 정면·옆 직교 렌더에 눈금을 그어 잰 것. 머리와 몸은 한 덩어리라 볼 뒤에서 자른다.
HEAD_Y = -0.30  # 이보다 앞(-Y)은 머리(맨 앞 가시 포함)
BELLY_Z = 0.20  # 이보다 아래는 다리
FRONT_LEGS_Y = 0.10  # 다리 칸: 이보다 앞은 앞다리
TAIL_Y = 0.58  # 이보다 뒤는 꼬리
NEW_LEGS = (("fl", 0.18, -0.20), ("fr", -0.18, -0.20), ("bl", 0.18, 0.38), ("br", -0.18, 0.38))
EYE = (0.235, 0.545)  # 눈 가운데(±x, z)
EYE_R = (0.075, 0.09)
GREY_K = 0.6  # 잿빛 몸을 어둡게(잔재와 같은 까닭·같은 값)
GREY_SAT = 0.18


def classify(c):
    """면 가운데 자리 → 부위."""
    x, y, z = c.x, c.y, c.z
    side = "l" if x > 0 else "r"
    if z < BELLY_Z and abs(x) > 0.08 and (-0.33 < y < -0.06 or 0.22 < y < 0.52):
        return f"leg_{'f' if y < FRONT_LEGS_Y else 'b'}{side}_geo"
    if y < (HEAD_Y if z < 0.9 else -0.25):
        ex, ez = EYE
        rx, rz = EYE_R
        if y < -0.5 and ((abs(x) - ex) / rx) ** 2 + ((z - ez) / rz) ** 2 <= 1.0:
            return "glow_eyes"
        return "head_geo"
    if y > TAIL_Y and z < 0.68:
        return "tail_geo"
    return "body_geo"


def make():
    """0060 W3: Meshy 몸, 뼈 이름·동작 표는 옛 가시짐승 그대로 — 뼈 자리만 새 비율에(낮고 둥근 몸·짧은 다리)."""
    m = C.Model(NAME)
    m.bone("root", (0, 0, 0))
    m.bone("body", (0, 0.03, 0.45), "root")
    m.bone("head", (0, HEAD_Y, 0.50), "body")
    for n, x, y in NEW_LEGS:
        m.bone(f"leg_{n}", (x, y, BELLY_Z + 0.04), "root")
    m.bone("tail", (0, TAIL_Y, 0.53), "body")
    objs = m.external(MESHY_LOW, classify, MESHY_PARTS)
    C.swell(objs["glow_eyes"], 1.45, 0.012)
    C.darken_grey(m.ext_img, GREY_K, GREY_SAT)
    m.build()
    acts(m, hind_y=0.38)
    return m


def make_blocks():
    m = C.Model(NAME)
    m.bone("root", (0, 0, 0))
    m.bone("body", (0, 0.02, 0.72), "root")
    m.bone("head", (0, -0.42, 0.86), "body")
    for n, x, y in LEGS:
        m.bone(f"leg_{n}", (x, y, 0.64), "root")
    m.bone("tail", (0, 0.50, 0.86), "body")

    g = m.geo("body_geo", "body")
    g.box((0, 0.05, 0.74), (0.50, 0.86, 0.42), "droot", taper=(0.9, 1.0))  # 몸통
    g.box((0, -0.24, 0.78), (0.60, 0.42, 0.54), "root", taper=(0.82, 0.9))  # 가슴·어깨
    g.box((0, 0.34, 0.73), (0.50, 0.36, 0.44), "root", taper=(0.9, 0.9))  # 엉덩이
    g.box((0, -0.40, 0.95), (0.40, 0.22, 0.28), "droot", rot=(-20, 0, 0))  # 목 갈기
    for y, h in ((-0.36, 0.30), (-0.15, 0.36), (0.06, 0.32), (0.26, 0.26), (0.44, 0.20)):
        z = 1.00 if y < 0 else 0.93
        g.box((0, y + 0.03, z + h * 0.35), (0.12, 0.10, h), "bone", rot=(-28, 0, 0), taper=(0.15, 0.2))  # 등 가시

    g = m.geo("head_geo", "head")
    g.box((0, -0.60, 0.80), (0.36, 0.36, 0.32), "root")  # 머리
    g.box((0, -0.84, 0.72), (0.24, 0.22, 0.18), "droot", taper=(0.9, 1.0))  # 주둥이
    g.box((0, -0.80, 0.83), (0.20, 0.20, 0.04), "bone")  # 콧등 뼈
    for sx in (1, -1):
        g.box((0.11 * sx, -0.90, 0.68), (0.045, 0.045, 0.15), "bone", rot=(35, 0, 0), taper=(0.3, 0.3))  # 엄니
        g.box((0.13 * sx, -0.52, 1.00), (0.06, 0.08, 0.20), "bone", rot=(-45, 15 * sx, 0), taper=(0.2, 0.3))  # 귀 가시
    g = m.geo("glow_eyes", "head")
    for sx in (1, -1):
        g.box((0.10 * sx, -0.785, 0.87), (0.065, 0.03, 0.045), "amber", drop=("+y",))

    for n, x, y in LEGS:
        g = m.geo(f"leg_{n}_geo", f"leg_{n}")
        back = n[0] == "b"
        g.box((x, y, 0.43), (0.16, 0.22 if back else 0.18, 0.38), "droot", taper=(1.1, 1.1))  # 위다리
        g.box((x, y - 0.03, 0.13), (0.15, 0.21, 0.26), "root", drop=("-z",))  # 아래다리·발

    g = m.geo("tail_geo", "tail")
    g.box((0, 0.68, 0.92), (0.10, 0.38, 0.10), "droot", rot=(-18, 0, 0), pivot=(0, 0.50, 0.86))  # 꼬리
    g.box((0, 0.88, 0.99), (0.06, 0.14, 0.06), "bone", rot=(-18, 0, 0), pivot=(0, 0.50, 0.86), taper=(0.4, 0.4))  # 꼬리 가시

    m.build()
    acts(m)
    return m


def legs(fl, fr, bl, br):
    return {"leg_fl": {"r": (fl, 0, 0)}, "leg_fr": {"r": (fr, 0, 0)},
            "leg_bl": {"r": (bl, 0, 0)}, "leg_br": {"r": (br, 0, 0)}}


def k(*parts, **bones):
    out = {}
    for p in parts:
        out.update(p)
    for b, v in bones.items():
        out[b] = v
    return out


def acts(m, leg_k=1.0, rear_k=1.0, hind_y=0.49):
    """leg_k·rear_k: 다리 각도·뒷발로 일어서는 각의 배율 — 다리가 짧은 몸(등짐꾼 0234)이 같은 표를 쓰게. 기본 1 = 가시짐승 그대로."""
    def L(*a):
        return legs(*(v * leg_k for v in a))

    # idle 1.4초 고리: 숨(몸이 오르내림), 머리 조금, 꼬리 흔들
    m.action("idle", 1.4, [
        (0.0, k(body={"r": (0, 0, 0)}, head={"r": (2, 0, -4)}, tail={"r": (0, 0, 10)})),
        (0.7, k(root={"l": (0, 0, -0.02)}, body={"r": (2, 0, 0)}, head={"r": (6, 0, 4)}, tail={"r": (4, 0, -10)})),
    ], loop=True)

    # run 0.5초 고리: 질주(앞다리 뻗음 ↔ 모음)
    m.action("run", 0.5, [
        (0.0, k(L(-42, -32, 38, 30), root={"l": (0, 0, -0.03)}, body={"r": (-6, 0, 0)}, head={"r": (6, 0, 0)}, tail={"r": (-6, 0, 0)})),
        (0.125, k(L(0, 6, 0, -6), root={"l": (0, 0, 0.04)}, body={"r": (0, 0, 0)}, head={"r": (2, 0, 0)}, tail={"r": (6, 0, 0)})),
        (0.25, k(L(30, 22, -34, -26), root={"l": (0, 0, -0.03)}, body={"r": (7, 0, 0)}, head={"r": (-4, 0, 0)}, tail={"r": (10, 0, 0)})),
        (0.375, k(L(-6, 0, 6, 0), root={"l": (0, 0, 0.04)}, body={"r": (0, 0, 0)}, head={"r": (2, 0, 0)}, tail={"r": (0, 0, 0)})),
    ], loop=True)

    # 새 몸(0060 W3)은 배가 땅에서 0.2m라 옛 내려앉기(−17cm)·머리 숙이기(28~32°)면 주둥이·배가 땅에 박혔다 → 반쯤으로.
    # charge_windup 0.6초: 머리를 낮추고 앞발로 땅을 긁는다(두 번)
    # 0073 과장(사장: "말처럼 앞발을 들어서 발구름을 해야 구분될 듯"): 움츠렸다가 뒷발로 일어서(앞이 50° 들림) 허공에서 앞발을
    # 번갈아 구르고, 쿵 내려 디디며 납작 → 엉덩이를 든 채 머리를 푹 숙인 용수철 자세(돌진으로 이어짐).
    # 다리는 root 자식이라 몸통이 아니라 root를 뒷발(y 0.49, 땅) 둘레로 든다: X −θ로 돌리고 (0, 0.49(1−cosθ), 0.49 sinθ)만큼 옮긴다.
    # 뒷다리는 root와 같이 기울므로 +θ(+조금)로 되돌려 땅을 짚게 한다.
    rear = dict(root={"r": (-50 * rear_k, 0, 0), "l": (0, 0.367 * hind_y * rear_k, 0.776 * hind_y * rear_k)}, body={"r": (0, 0, 0)}, head={"r": (-18, 0, 0)},
                tail={"r": (14, 0, 0)})
    low = dict(root={"l": (0, 0.10, -0.05)}, body={"r": (20, 0, 0)}, head={"r": (30, 0, 0)}, tail={"r": (60, 0, 0)})

    def lowv(sx, sz, head=30, tail=60):
        return dict(low, body={"r": (20, 0, 0), "s": (sx, sx, sz)}, head={"r": (head, 0, 0)}, tail={"r": (tail, 0, 0)})

    m.action("charge_windup", 0.6, [
        (0.0, k(L(0, 0, 0, 0))),
        (0.08, k(L(-10, -10, -14, -14), root={"l": (0, 0.02, -0.05)}, body={"r": (6, 0, 0), "s": (1.08, 1.08, 0.86)},
                 head={"r": (10, 0, 0)}, tail={"r": (20, 0, 0)})),
        (0.22, k(L(-84, -30, 56, 56), **rear)),
        (0.30, k(L(-24, -90, 56, 56), **dict(rear, head={"r": (-20, 0, 6)}))),
        (0.38, k(L(-90, -24, 56, 56), **dict(rear, head={"r": (-18, 0, -6)}))),
        (0.46, k(L(10, 10, -6, -6), root={"l": (0, 0.0, -0.06)}, body={"r": (8, 0, 0), "s": (1.14, 1.14, 0.78)},
                 head={"r": (22, 0, 0)}, tail={"r": (40, 0, 0)})),
        (0.6, k(L(-20, -14, -26, -26), **lowv(1.1, 0.84, 34, 66))),
    ], linear=(0.38,))

    # charge 0.4초 고리: 몸을 길게 뻗은 돌진 자세
    lunge = dict(root={"l": (0, 0, -0.06)}, body={"r": (4, 0, 0)}, head={"r": (12, 0, 0)}, tail={"r": (-4, 0, 0)})
    m.action("charge", 0.4, [
        (0.0, k(L(-58, -44, 56, 42), **lunge)),
        (0.1, k(L(-30, -20, 28, 18), **dict(lunge, root={"l": (0, 0, -0.02)}))),
        (0.2, k(L(-44, -58, 42, 56), **lunge)),
        (0.3, k(L(-20, -30, 18, 28), **dict(lunge, root={"l": (0, 0, -0.02)}))),
    ], loop=True)

    # recover 0.7초: 미끄러져 서고(앞발 버팀) 머리를 털고 쉬는 자세로
    m.action("recover", 0.7, [
        (0.0, k(L(-44, -58, 42, 56), root={"l": (0, 0, -0.06)}, body={"r": (4, 0, 0)}, head={"r": (12, 0, 0)})),
        (0.12, k(L(-38, -40, -8, -12), root={"l": (0, 0, -0.03)}, body={"r": (-10, 0, 0)}, head={"r": (-10, 0, 0)}, tail={"r": (20, 0, 0)})),
        (0.3, k(L(-12, -12, -4, -4), body={"r": (-4, 0, 0)}, head={"r": (4, 0, 18)}, tail={"r": (10, 0, -15)})),
        (0.45, k(L(-4, -4, 0, 0), body={"r": (-2, 0, 0)}, head={"r": (4, 0, -14)}, tail={"r": (6, 0, 12)})),
        (0.7, k(L(0, 0, 0, 0), body={"r": (0, 0, 0)}, head={"r": (2, 0, -4)}, tail={"r": (0, 0, 10)})),
    ])

    # hurt 0.3초: 움찔하며 옆으로 비틀림
    m.action("hurt", 0.3, [
        (0.0, k(L(0, 0, 0, 0), head={"r": (2, 0, -4)}, tail={"r": (0, 0, 10)})),
        (0.05, k(L(10, 10, -12, -12), root={"l": (0, 0.06, 0.02)}, body={"r": (-10, 8, 0)},
                 head={"r": (-16, 0, 12)}, tail={"r": (24, 0, 0)})),
        (0.3, k(L(0, 0, 0, 0), head={"r": (2, 0, -4)}, tail={"r": (0, 0, 10)})),
    ])


PREVIEWS = [("idle", 0.0, ""), ("charge", 0.0, "_charge")]
CHECK = [("run", 0.0), ("run", 0.25), ("charge_windup", 0.08), ("charge_windup", 0.22), ("charge_windup", 0.3), ("charge_windup", 0.46), ("charge_windup", 0.6), ("recover", 0.12), ("hurt", 0.05)]


def build(models_dir=C.MODELS_DIR, preview_dir=C.PREVIEW_DIR, check_dir=None):
    m = make()
    path = m.export(models_dir)
    for act, t, suffix in PREVIEWS:
        m.preview(os.path.join(preview_dir, f"{NAME}{suffix}.png"), act, t, yaw=-50)
    if check_dir:
        for act, t in CHECK:
            m.preview(os.path.join(check_dir, f"{NAME}_{act}_{int(t * 100):03d}.png"), act, t, yaw=-70)
    return path


if __name__ == "__main__":
    md, pd = C.out_dirs()
    build(md, pd, os.environ.get("KR_CHECK_DIR"))
