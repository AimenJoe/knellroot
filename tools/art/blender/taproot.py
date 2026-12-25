"""곧은 뿌리(뿌리 아래의 싸움터 한가운데 — 0392 5절, 몸 0393).

스크립트로 깎은 몸(Meshy가 아니다 — 곧고 매끈한 기둥이라 생김새가 단순하다): 위에서 곧게 내려와 바닥으로 들어가는 굵은 뿌리 하나.
빛깔을 잃은 옅은 잿빛(`p_ash`)에 큰 결 몇 줄(`f_ash_d`), 가시 · 잔뿌리 없음. 놓지 못한 실(`holdfast.glb`)이 끌어안는 높이(바닥 …
1.7 m)의 반지름이 `RADIUS` — 그 몸의 두 팔이 이 굵기를 감싼다(`holdfast.py`의 `SCALE`과 같이 고친다). 위로 갈수록 조금 굵어지고,
맨 위 띠들은 어두운 칸으로 바뀌어 지역의 어둠에 묻힌다(잘린 끝이 화면에 보이지 않게 — 높이 `HEIGHT`).

뼈 · 동작 없음(맞지 않고 움직이지 않는다). 렌더는 `holdfast`와 같은 자리에 돌리지 않고 세운다 — 이 모델의 원점이 뿌리의 축이다.
놓인 뒤 빛깔이 뿌리를 타고 오르는 것(0392 3절)은 렌더가 입힌다(모델은 잿빛 하나).

    blender --background --python tools/art/blender/taproot.py
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as C  # noqa: E402

NAME = "taproot"
RADIUS = 0.32
HEIGHT = 14.0
SIDES = 9
ASH = "p_ash"
GRAIN = "f_ash_d"
# (반지름, 높이) 아래에서 위로 + 그 위 띠의 칸: 밑동이 조금 퍼지고, 끌어안는 높이는 곧고, 위로 천천히 굵어지다 어둠에 묻힌다.
PROFILE = [(0.44, 0.0), (0.36, 0.22), (RADIUS, 0.6), (RADIUS, 1.9), (0.35, 4.0), (0.4, 7.0), (0.44, 9.0), (0.47, 10.5),
           (0.5, 12.0), (0.52, HEIGHT)]
BANDS = [ASH, ASH, ASH, ASH, ASH, ASH, GRAIN, "k_stone", "k_dark"]
# 결(방위 도, 밑 높이, 길이, 기울기 도): 기둥을 따라 선 가늘고 긴 줄.
GRAINS = [(20.0, 0.5, 2.6, 2.0), (95.0, 1.3, 3.4, -1.5), (160.0, 0.3, 1.9, 1.0), (215.0, 2.2, 3.0, 2.5), (285.0, 0.8, 2.4, -2.0),
          (335.0, 3.4, 3.2, 1.0), (60.0, 4.6, 3.0, -1.0), (250.0, 5.6, 2.6, 1.5)]


def _radius(z):
    for (r0, z0), (r1, z1) in zip(PROFILE, PROFILE[1:]):
        if z0 <= z <= z1:
            return r0 + (r1 - r0) * (z - z0) / (z1 - z0)
    return PROFILE[-1][0]


def carve(g):
    """기둥 하나를 `g`에 깎는다(`holdfast.py`의 미리보기도 이것을 부른다 — 같은 굵기 · 같은 자리)."""
    g.lathe((0.0, 0.0, 0.0), PROFILE, BANDS, sides=SIDES, phase=0.25, squash=(1.0, 0.95), caps=(False, True), cap_mat="k_deep")
    for bearing, z0, length, lean in GRAINS:
        zm = z0 + length / 2
        b = math.radians(bearing)
        r = _radius(zm) * math.cos(math.pi / SIDES) * 0.97 + 0.012  # 면의 안쪽 반지름 바로 밖 — 줄이 면에서 살짝 돋는다
        c = (math.sin(b) * r, math.cos(b) * r * 0.95, zm)
        g.stone(c, (0.05, 0.03, length), GRAIN, bevel=0.0, rot=(0.0, lean, -bearing), pivot=c)
    return g


def make():
    m = C.Model(NAME)
    carve(m.geo("taproot_geo"))
    m.build()
    return m


def build(models_dir=C.MODELS_DIR, preview_dir=C.PREVIEW_DIR, check_dir=None):
    m = make()
    path = m.export(models_dir)
    m.preview(os.path.join(preview_dir, f"{NAME}.png"), None, 0.0, yaw=-30)
    if check_dir:
        for name, yaw, elev in (("front", 0, 12), ("quarter", -30, 50), ("top", 0, 89)):
            m.preview(os.path.join(check_dir, f"{NAME}_{name}.png"), None, 0.0, yaw=yaw, elev=elev, size=512)
    return path


if __name__ == "__main__":
    md, pd = C.out_dirs()
    build(md, pd, os.environ.get("KR_CHECK_DIR"))
