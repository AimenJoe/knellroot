"""물 나르는 작은 것(목마른 뿌리의 생명체 — 0390 6절).

새끼 도롱뇽: 살아 있는 것이라 이 지역에서 혼자 따뜻한 크림 · 복숭아빛이다. 납작한 머리 위에 물방울을 인다(물방울은 렌더가 얹는다 —
`render/actors.rs` `BEARER_DROP`), 두 팔은 머리 곁을 받친 채. 원본 `tools/art/sources/meshy/water_bearer_v1.glb`(그림
`tools/art/sources/ai/knellroot/water_bearer_v1_front.png` → Meshy API) → `meshy_convert.py ... 0.5 1500 256`. 받은 메시가 한 덩이라 자리로
가른다: 다리 · 꼬리 · 머리(위로 든 손과 아가미까지 같이 — 짐을 받친 채 함께 움직인다) · 몸.

뼈: root → body → head · tail, root → leg_l · leg_r(왼쪽 = +X). 앞 = -Y.
동작: idle 1.6↻ · walk 0.48↻(머리는 거의 흔들지 않는다 — 물을 인 걸음) · hurt 0.3.

    blender --background --python tools/art/blender/water_bearer.py
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as C  # noqa: E402

NAME = "water_bearer"
MESHY_LOW = os.path.join(C.REPO, "tools", "art", "sources", "meshy", "water_bearer_v1_low.glb")
MESHY_PARTS = {"body_geo": "body", "head_geo": "head", "tail_geo": "tail", "leg_l_geo": "leg_l", "leg_r_geo": "leg_r"}
# 치수(키 0.5 m): 머리 z 0.3…0.5, 몸 z 0.08…0.3, 꼬리 y 0.1…0.36, 다리 z 0…0.08.
NECK_Z = 0.31
ARM_X, ARM_Z = 0.1, 0.24  # 이보다 바깥 · 위는 든 팔(머리와 같이)
TAIL_Y = 0.09
LEG_Z = 0.08


def classify(c):
    if c.z > NECK_Z or (abs(c.x) > ARM_X and c.z > ARM_Z):
        return "head_geo"
    if c.y > TAIL_Y:
        return "tail_geo"
    if c.z < LEG_Z:
        return "leg_l_geo" if c.x > 0 else "leg_r_geo"
    return "body_geo"


def pose(root=(0, 0, 0), roll=0.0, body=(0, 0, 0), s=(1, 1, 1), head=(0, 0, 0), tail=(0, 0, 0), l=0.0, r=0.0):
    return {"root": {"l": root, "r": (0, roll, 0)}, "body": {"r": body, "s": s}, "head": {"r": head}, "tail": {"r": tail},
            "leg_l": {"r": (l, 0, 0)}, "leg_r": {"r": (r, 0, 0)}}


def acts(m):
    m.action("idle", 1.6, [
        (0.0, pose(tail=(0, 0, 10))),
        (0.8, pose(s=(1.03, 1.03, 0.97), head=(2, 0, 0), tail=(0, 0, -10))),
    ], loop=True)
    walk = []
    for i in range(4):
        ph = 2 * math.pi * i / 4
        sw, up = math.sin(ph), abs(math.cos(ph))
        # 몸이 기우는 만큼 머리가 되돌려 수평을 지킨다.
        walk.append((0.48 * i / 4, pose(root=(0, 0, 0.012 * up), roll=7 * sw, head=(0, -7 * sw, 0), tail=(0, 0, -16 * sw),
                                        l=-34 * sw, r=34 * sw)))
    m.action("walk", 0.48, walk, loop=True)
    m.action("hurt", 0.3, [(0.0, pose()), (0.06, pose(root=(0, 0.04, 0), body=(-12, 0, 0), s=(1.08, 1.08, 0.86), head=(-8, 0, 0))),
                           (0.3, pose())])


def make():
    m = C.Model(NAME)
    m.bone("root", (0, 0, 0))
    m.bone("body", (0, 0, 0.1), "root")
    m.bone("head", (0, 0, 0.29), "body")
    m.bone("tail", (0, 0.08, 0.13), "body")
    m.bone("leg_l", (0.05, 0, 0.09), "root")
    m.bone("leg_r", (-0.05, 0, 0.09), "root")
    m.external(MESHY_LOW, classify, MESHY_PARTS)
    C.darken_grey(m.ext_img, 0.8, 1.1)  # 크림빛이 어두운 굴에서 하얗게 뜨지 않게 통째로 누른다
    m.build()
    acts(m)
    return m


PREVIEWS = [("idle", 0.0, "")]
CHECK = [("idle", 0.0), ("walk", 0.12), ("walk", 0.36), ("hurt", 0.06)]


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
