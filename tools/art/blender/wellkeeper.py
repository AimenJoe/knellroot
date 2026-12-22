"""마른 우물지기(목마른 뿌리의 문지기 — 0390 7절, 몸 0391).

Meshy 몸 — 우물을 등에 진 거북: 등딱지가 돌로 쌓은 우물의 테, 앞으로 뺀 머리의 호박빛 눈 둘(`glow_eyes`), 가슴 금의 호박빛(`glow_core`),
바닥까지 늘어진 긴 팔, 왼손에 쥔 나무 양동이, 등딱지에 박힌 마른 뿌리. 키 3.0 m. 원본 `tools/art/sources/meshy/wellkeeper_v1.glb`(그림
`tools/art/sources/ai/knellroot/wellkeeper_v1_b_front.png` → Meshy API `meshy-t2` + `meshy-n1`, 삼각형 3,500) →
`meshy_convert.py ... 3.0 3800 256`. 등딱지 · 양동이 · 눈은 덩이째, 한 덩이로 온 살(머리 · 몸통 · 팔 · 다리)은 자리로 가른다.

**양동이에 든 것은 부위 둘이다**: 흙 `earth_geo`(테 위로 솟은 무더기)와 물 `water_geo`(테 밑의 판판한 물) — 빛깔 말고 꼴로도 갈린다. 렌더가
든 것만 보인다(`Pail`).

뼈: root → body(엉덩이) → head · core · shell · arm_l(→ bucket → earth · water) · arm_r, root → leg_l · leg_r. 앞 = -Y, 왼쪽 = +X.

동작(박자는 깨진 종지기의 표를 잇는다 — 정점 0.9 · 맞음 1.0): idle 2.4↻ · walk 1.4↻ · slam 1.5(양동이 휘두르기) · wave 1.6(정점 1.0 · 맞음
1.12 — 두 손을 들어 내려찍는 고리) · plant 1.4(양동이를 젖혔다 붓기) · rear 1.6(2단계 우물가 내려찍기 — 온몸) · bend 3.4(허리를 숙여
푼다 — `Chore::Bend`의 초대로) · brace 0.8↻(뿌리에 끌려 뒤로 버틴다) · recover 1.0 · hurt 0.4 · wake 2.0(0 = 머리와 다리를 등딱지에 넣고
앉아 있다 — 우물처럼 보인다).

    blender --background --python tools/art/blender/wellkeeper.py
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as C  # noqa: E402
import hermit as H  # noqa: E402

NAME = "wellkeeper"
MESHY_LOW = os.path.join(C.REPO, "tools", "art", "sources", "meshy", "wellkeeper_v1_low.glb")
MESHY_PARTS = {"body_geo": "body", "head_geo": "head", "glow_eyes": "head", "glow_core": "core", "shell_geo": "shell",
               "arm_l_geo": "arm_l", "arm_r_geo": "arm_r", "bucket_geo": "bucket", "leg_l_geo": "leg_l", "leg_r_geo": "leg_r"}
# 치수(줄인 메시의 자리 — 직교 그림으로 쟀다). 몸의 가운데는 x -0.05.
MID = -0.05
NECK_Y, NECK_Z = -0.5, 2.0  # 이보다 앞 · 위는 머리(목째)
ARM_L = ((0.62, -0.2, 2.05), (0.98, -0.3, 1.4), (0.88, -0.42, 0.95))  # 어깨 → 팔꿈치 → 손
ARM_R = ((-0.72, -0.2, 2.05), (-1.02, -0.28, 1.3), (-0.88, -0.42, 0.45))
ARM_REACH = 0.33
LEG_Z, LEG_Y = 0.85, -0.06
FINGER_Y = -0.07
BELLY_X, BELLY_Z = 0.3, 0.6  # 다리 사이로 내려온 배
BUCKET = (0.91, -0.41)  # 양동이의 가운데
GRIP = (0.9, -0.4, 1.02)
GREY_K, GREY_SAT = 0.9, 0.45


def _seg(p, a, b):
    ab = [b[i] - a[i] for i in range(3)]
    t = max(0.0, min(1.0, sum((p[i] - a[i]) * ab[i] for i in range(3)) / sum(v * v for v in ab)))
    return math.dist(p, [a[i] + ab[i] * t for i in range(3)])


def _near_arm(p, line):
    return min(_seg(p, line[0], line[1]), _seg(p, line[1], line[2])) < ARM_REACH


def _flesh(c):
    x, y, z = c
    if y < NECK_Y and z > NECK_Z:
        return "head_geo"
    if y < FINGER_Y and z < 1.05 and abs(x - MID) > 0.46:
        return "arm_l_geo" if x > MID else "arm_r_geo"  # 안으로 굽은 손가락
    if y < 0.05 and x > MID and _near_arm(c, ARM_L) and x > 0.56:
        return "arm_l_geo"
    if y < 0.05 and x < MID and _near_arm(c, ARM_R) and x < -0.66 + max(0.0, 1.0 - z) * 0.4:
        return "arm_r_geo"
    if z < LEG_Z and y > LEG_Y and not (abs(x - MID) < BELLY_X and z > BELLY_Z):
        return "leg_l_geo" if x > MID else "leg_r_geo"
    return "body_geo"


def _build_lookup(path):
    tris = H._triangles(path)
    cols = C.face_colors(path)
    H.LOOKUP.clear()
    count = {}
    for i, isl in enumerate(sorted(H._islands(tris), key=len, reverse=True)):
        pts = [p for t in isl for p in tris[t]]
        mid = [sum(p[a] for p in pts) / len(pts) for a in range(3)]
        for t in isl:
            c, (h, s, v) = cols[t]
            amber = 0.04 < h < 0.16 and s > 0.44 and v > 0.34
            ember = 0.04 < h < 0.16 and s > 0.38 and v > 0.42  # 가슴의 금 — 눈보다 옅게 구워졌다
            if i == 0:
                part = "glow_core" if ember and c[1] < -0.2 and c[0] > 0.1 and 1.7 < c[2] < 2.1 else _flesh(c)
            elif mid[1] < -1.0:
                part = "glow_eyes" if amber else "head_geo"
            elif mid[0] > 0.4 and mid[2] < 1.1 and mid[1] < 0.0:
                part = "bucket_geo"
            else:
                part = "shell_geo"
            H.LOOKUP.setdefault(H._key(c), []).append((c, part))
            count[part] = count.get(part, 0) + 1
    return count


def pose(lean=0.0, turn=0.0, up=0.0, slide=0.0, head=0.0, look=0.0, al=(0, 0, 0), ar=(0, 0, 0), pail=(0, 0, 0), ll=0.0, lr=0.0, roll=0.0):
    """lean = 숙이기(도, + = 앞), turn = 몸 비틀기(+ = 왼쪽), up · slide = 온몸을 위로 · 뒤로(m), al · ar = 팔(x -면 앞으로 든다),
    pail = 손에 매달린 양동이의 기울기, ll · lr = 다리(- = 앞으로)."""
    return {"root": {"l": (0, slide, up), "r": (0, roll, 0)}, "body": {"r": (lean, 0, turn)}, "head": {"r": (head, 0, look)},
            "arm_l": {"r": al}, "arm_r": {"r": ar}, "bucket": {"r": pail}, "leg_l": {"r": (ll, 0, 0)}, "leg_r": {"r": (lr, 0, 0)}}


def with_(base, **more):
    return {**base, **more}


REST = pose()


def acts(m):
    # 쉼: 우물을 진 몸이 무겁게 숨 쉰다. 머리는 이쪽저쪽을 느리게 본다.
    m.action("idle", 2.4, [
        (0.0, pose(look=8)),
        (0.8, pose(lean=2, up=-0.03, head=4, al=(-3, 0, 0), ar=(-3, 0, 0), pail=(3, 0, 0))),
        (1.2, pose(look=-8)),
        (2.0, pose(lean=2, up=-0.03, head=4, al=(-3, 0, 0), ar=(-3, 0, 0), pail=(-3, 0, 0))),
    ], loop=True)

    # 걷기 1.4↻: 등의 무게가 디딘 쪽으로 넘어가고 양동이가 한 박자 늦게 흔들린다.
    def step(s):
        return pose(lean=4, turn=7 * s, roll=6 * s, up=-0.04, head=-3, look=-5 * s, al=(16 * s, 0, 0), ar=(-20 * s, 0, 0),
                    pail=(-14 * s, 0, 0), ll=-26 * s, lr=22 * s)

    mid = pose(lean=2, up=0.05)
    m.action("walk", 1.4, [(0.0, step(1)), (0.35, mid), (0.7, step(-1)), (1.05, mid)], loop=True)

    # 양동이 휘두르기 1.5(`Atk::Slam` — 앞 110° 부채꼴): 왼쪽 뒤로 감았다가 앞을 가로질러 오른쪽으로.
    m.action("slam", 1.5, [
        (0.0, REST),
        (0.55, pose(lean=-4, turn=42, head=-4, look=-34, al=(-20, -62, 10), ar=(-30, 0, 20), pail=(0, 40, 0), lr=-12, ll=14)),
        (0.9, pose(lean=-7, turn=52, head=-4, look=-42, al=(-14, -74, 14), ar=(-34, 0, 24), pail=(0, 52, 0), lr=-14, ll=16, up=0.03)),
        (1.0, pose(lean=14, turn=-20, up=-0.08, head=-10, look=14, al=(-74, -10, 0), ar=(24, 0, 0), pail=(-30, 0, 0), ll=-18, lr=14)),
        (1.15, pose(lean=12, turn=-46, up=-0.08, head=-8, look=30, al=(-66, 14, 0), ar=(28, 0, 0), pail=(-8, -30, 0), ll=-18, lr=14)),
        (1.5, REST),
    ], linear=(0.9,))

    # 내려찍는 고리 1.6(`Atk::Wave`, 정점 1.0 · 맞음 1.12): 두 손을 머리 위로 들고 젖혔다가 양동이째 땅을 친다.
    lift = pose(lean=-20, up=0.06, slide=0.08, head=14, al=(-150, 0, -8), ar=(-150, 0, 8), pail=(60, 0, 0), ll=-6, lr=-6)
    hit = pose(lean=36, up=-0.2, slide=-0.05, head=-26, al=(-84, 0, -6), ar=(-72, 0, 6), pail=(48, 0, 0), ll=-14, lr=-14)
    m.action("wave", 1.6, [
        (0.0, REST),
        (0.25, pose(lean=10, up=-0.1, head=-6)),
        (0.7, lift),
        (1.0, with_(lift, root={"l": (0, 0.1, 0.1), "r": (0, 0, 0)})),
        (1.12, hit),
        (1.3, hit),
        (1.6, REST),
    ], linear=(1.0,))

    # 붓기 1.4(`Atk::Plant`): 양동이를 뒤로 뺐다가(정점 0.9) 앞으로 던지듯 뒤집는다(맞음 1.0).
    m.action("plant", 1.4, [
        (0.0, REST),
        (0.5, pose(lean=-6, turn=24, head=-2, look=-20, al=(46, -14, 0), ar=(-26, 0, 0), pail=(-46, 0, 0), ll=10, lr=-14)),
        (0.9, pose(lean=-9, turn=30, head=-2, look=-26, al=(58, -16, 0), ar=(-32, 0, 0), pail=(-58, 0, 0), ll=12, lr=-16)),
        (1.0, pose(lean=16, turn=-14, up=-0.05, head=-14, look=10, al=(-104, 0, -10), ar=(20, 0, 0), pail=(-70, 0, 0), ll=-16, lr=12)),
        (1.15, pose(lean=14, turn=-16, up=-0.05, head=-12, look=12, al=(-98, 0, -10), ar=(20, 0, 0), pail=(-84, 0, 0), ll=-16, lr=12)),
        (1.4, REST),
    ], linear=(0.9,))

    # 2단계 우물가 내려찍기 1.6(`Atk::Stomp`): 뿌리에 끌린 온몸을 들었다가 등딱지의 무게째 떨어뜨린다.
    high = pose(lean=-30, up=0.34, slide=0.1, head=20, al=(-160, 0, -14), ar=(-160, 0, 14), pail=(80, 0, 0), ll=-20, lr=16)
    drop = pose(lean=42, up=-0.26, head=-30, al=(-94, -8, 0), ar=(-78, 8, 0), pail=(52, 0, 0), ll=-18, lr=-18)
    m.action("rear", 1.6, [
        (0.0, REST),
        (0.2, pose(lean=14, up=-0.16, head=-8)),
        (0.7, high),
        (0.9, with_(high, root={"l": (0, 0.1, 0.42), "r": (0, 0, 0)})),
        (1.0, drop),
        (1.25, drop),
        (1.6, REST),
    ], linear=(0.9,))

    # 푸기 3.4: 0.35초에 허리까지 숙이고, 양동이를 앞뒤로 저으며 푼다 — 목덜미와 등이 다 드러난다(가장 큰 틈).
    down = pose(lean=48, up=-0.16, slide=0.12, head=-20, al=(-86, 0, -4), ar=(-30, 0, 6), pail=(62, 0, 0), ll=-12, lr=-12)
    keys = [(0.0, REST), (0.35, down)]
    for i in range(5):
        t = 0.65 + 0.6 * i
        keys.append((t, with_(down, arm_l={"r": (-94, 0, -10)}, bucket={"r": (84, 0, 0)}, head={"r": (-26, 0, 6)})))
        if t + 0.3 < 3.4:
            keys.append((t + 0.3, with_(down, arm_l={"r": (-78, 0, 2)}, bucket={"r": (40, 0, 0)}, body={"r": (45, 0, 0)})))
    keys.append((3.4, down))
    m.action("bend", 3.4, keys)

    # 버티기 0.8↻(2단계 — 우물의 뿌리가 등을 당긴다): 몸을 앞으로 던지듯 버티며 발이 미끄러지고 두 팔이 앞을 긁는다.
    def tug(s):
        return pose(lean=26, turn=6 * s, up=-0.12, head=-34, look=8 * s, al=(-70 - 14 * s, 0, -8), ar=(-70 + 14 * s, 0, 8), pail=(40, 0, 0),
                    ll=20 - 16 * s, lr=20 + 16 * s)

    m.action("brace", 0.8, [(0.0, tug(1)), (0.4, tug(-1))], loop=True)

    m.action("recover", 1.0, [
        (0.0, pose(lean=16, up=-0.08, head=-10, al=(-30, 0, 0), ar=(-20, 0, 0))),
        (0.35, pose(lean=20, up=-0.1, head=14, al=(-14, 0, 0), ar=(-14, 0, 0))),
        (0.7, pose(lean=8, up=-0.03, head=4)),
        (1.0, REST),
    ])

    # 맞음: 목이 등딱지로 움츠러든다.
    m.action("hurt", 0.4, [
        (0.0, REST),
        (0.08, with_(pose(lean=-10, slide=0.1, al=(-16, 0, 0), ar=(-22, 0, 0), pail=(20, 0, 0)), head={"l": (0, 0.28, -0.05), "r": (-10, 0, 8)})),
        (0.4, REST),
    ])

    # 깨어남 2.0(0 = 우물인 척: 머리를 등딱지에 넣고 다리를 접어 앉았다) → 눈이 먼저 나오고 → 일어선다.
    shut = with_(pose(lean=12, up=-0.42), head={"l": (0, 0.86, -0.22), "r": (4, 0, 0)},
                 leg_l={"l": (0, 0, 0.42)}, leg_r={"l": (0, 0, 0.42)}, arm_l={"l": (0, 0, 0.42), "r": (-12, 0, 0)},
                 arm_r={"l": (0, 0, 0.3), "r": (-12, 0, 0)}, core={"s": (0.4, 0.4, 0.4)})
    m.action("wake", 2.0, [
        (0.0, shut),
        (0.5, with_(shut, head={"l": (0, 0.55, -0.15), "r": (6, 0, 0)}, core={"s": (0.8, 0.8, 0.8)})),
        (0.9, with_(shut, head={"l": (0, 0.1, 0), "r": (-6, 0, 20)}, core={"s": (1.1, 1.1, 1.1)})),
        (1.2, with_(shut, head={"l": (0, 0, 0), "r": (-6, 0, -18)}, core={"s": (1.2, 1.2, 1.2)})),
        (1.65, pose(lean=-6, up=0.05, head=-6, al=(-20, 0, 0), ar=(-20, 0, 0))),
        (2.0, REST),
    ])


def make():
    print(f"[{NAME}] part tris", dict(sorted(_build_lookup(MESHY_LOW).items())))
    m = C.Model(NAME)
    m.bone("root", (0, 0, 0))
    m.bone("body", (MID, 0.3, 0.85), "root")
    m.bone("head", (MID, -0.4, 2.2), "body")
    m.bone("core", (0.2, -0.6, 1.9), "body")
    m.bone("shell", (MID, 0.4, 1.6), "body")
    m.bone("arm_l", ARM_L[0], "body")
    m.bone("arm_r", ARM_R[0], "body")
    m.bone("bucket", GRIP, "arm_l")
    m.bone("earth", (*BUCKET, 0.6), "bucket")
    m.bone("water", (*BUCKET, 0.6), "bucket")
    m.bone("leg_l", (0.36, 0.3, 0.85), "root")
    m.bone("leg_r", (-0.46, 0.3, 0.85), "root")
    m.external(MESHY_LOW, H.classify, MESHY_PARTS)
    C.darken_grey(m.ext_img, GREY_K, GREY_SAT)
    g = m.geo("earth_geo", "earth")
    g.lathe((*BUCKET, 0.6), [(0.36, 0.0), (0.34, 0.14), (0.2, 0.3), (0.0, 0.36)], "k_bronze", sides=7, caps=(False, False))
    g = m.geo("water_geo", "water")
    g.lathe((*BUCKET, 0.6), [(0.36, 0.0), (0.37, 0.1)], "k_moss", sides=9, caps=(False, True))
    m.build()
    acts(m)
    return m


PREVIEWS = [("idle", 0.0, ""), ("slam", 0.9, "_slam"), ("bend", 1.0, "_bend")]
CHECK = [("idle", 0.0), ("walk", 0.0), ("slam", 0.9), ("slam", 1.0), ("wave", 1.0), ("wave", 1.12), ("plant", 0.9), ("plant", 1.0),
         ("rear", 0.9), ("rear", 1.0), ("bend", 0.65), ("brace", 0.0), ("recover", 0.35), ("hurt", 0.08), ("wake", 0.0), ("wake", 0.9)]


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
