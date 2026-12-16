"""빈 자리(Stage 7의 보스 자리 — 0388 7절 · 9절 4, 몸 0389).

스크립트로 깎은 몸(Meshy가 아니다 — 맞지 않는 돌 자리라 생김새가 단순하다): 낮은 받침돌 위의 넓은 앉음돌(위 0.6m)과 북쪽(+Y)의
등받이(위 1.6m), 낮은 팔걸이 둘. 바닥 자국은 판정 원(반지름 1.1 + 방랑자 0.35 — 방랑자가 다가설 수 있는 가장 가까운 거리 1.45) 안에
든다: 받침돌 모서리가 약 1.4m(Stage 7 QA 7단계 — 받침돌 2.5 × 2.35의 앞 모서리가 1.7m라 그 곁에 선 방랑자가 돌에 묻혔다). 앉음돌 위는 오래 앉아 닳아 반들거리는 자국(`k_bone` — 그 자리에 아무도 없다), 등받이 앞의 깨진 금에 호박빛(`glow_crack` — 누르기의
예고와 2단계에 빛난다), 등받이를 두 번 감은 흰 실(매듭으로 이어진 실의 끝 — 실 세 가닥은 렌더가 긋는다), 실 끝 둘이 바닥으로 늘어진다.
떨어져 나간 등받이 모서리 조각 하나가 받침에 놓였다. 색은 바랜 잿빛 하나(`p_ash` — 지역 `backdrop::SEAT`의 무채)와 그늘 금(`k_deep`).

뼈: seat(받침의 가운데 바닥 — 몸째 흔들리고 가라앉는다) → back(등받이의 앞 밑 모서리 — 앞뒤로 젖는다). 앞 = -Y(남쪽 — 렌더는 돌리지
않는다: 등받이가 늘 북쪽).

동작: wave 1.6(누르기 `Atk::Wave` — 예고 동안 돌이 가라앉으며 등받이가 앞으로 숙어 누르고(정점 1.0), 맞음 1.12에 쿵 떨며 되선다) ·
rise 2.0(2단계 "터지며 일어서는" 때 — 0 = 눌려 가라앉아 등받이가 뒤로 젖은 것, 렌더가 1 → 0 → 1로 튼다: 0.34m 가라앉았다가
터지듯 0.4m 솟아 떨고 제자리에 앉는다 — 쿼터뷰 720p에서 몸으로 읽히는 크기, Stage 7 QA 7단계). 서 있는 동안은 움직이지 않는다(쉼 동작 없음 — 돌이다).

    blender --background --python tools/art/blender/empty_seat.py
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as C  # noqa: E402

NAME = "empty_seat"
GROUND = ("-z",)
STONE = "p_ash"
SHADE = "k_deep"
WORN = "k_bone"
THREAD = "p_cream"
BACK_PIVOT = (0.0, 0.68, 0.6)  # 등받이 앞 밑 모서리(앉음돌 위와 만나는 곳)


def make():
    m = C.Model(NAME)
    m.bone("seat", (0.0, 0.0, 0.0))
    m.bone("back", BACK_PIVOT, "seat")

    g = m.geo("seat_stone", "seat")
    g.stone((0.0, 0.02, 0.08), (2.0, 1.9, 0.16), STONE, bevel=0.05, edges="tv", drop=GROUND)  # 받침돌
    g.stone((0.0, -0.06, 0.38), (1.8, 1.5, 0.44), STONE, bevel=0.07, edges="tv", drop=GROUND)  # 앉음돌(위 0.6)
    g.stone((0.0, -0.16, 0.605), (1.0, 0.75, 0.02), WORN, bevel=0.0, taper=(0.86, 0.8))  # 오래 앉아 닳아 반들거리는 자국
    for x in (-0.84, 0.84):  # 팔걸이
        g.stone((x, 0.05, 0.75), (0.22, 1.1, 0.3), STONE, bevel=0.05, edges="tv", taper=(0.9, 0.94))
        g.stone((x, -0.46, 0.66), (0.26, 0.2, 0.14), STONE, bevel=0.04, edges="tvb")  # 팔걸이 끝의 둥근 머리
    g.stone((0.0, -0.84, 0.04), (1.0, 0.06, 0.06), SHADE, bevel=0.0)  # 앉음돌 앞의 금
    g.stone((0.7, -0.82, 0.205), (0.24, 0.2, 0.09), STONE, bevel=0.03, rot=(0, 0, 24), drop=GROUND)  # 떨어진 모서리 조각
    g.stone((-0.8, -0.76, 0.19), (0.13, 0.11, 0.06), STONE, bevel=0.02, rot=(0, 0, -15), drop=GROUND)

    g = m.geo("seat_back", "back")
    g.stone((0.0, 0.86, 1.1), (1.8, 0.36, 1.0), STONE, bevel=0.07, taper=(0.92, 0.9), drop=GROUND)  # 등받이(위 1.6)
    g.stone((0.18, 0.86, 1.62), (1.15, 0.3, 0.06), STONE, bevel=0.03, edges="tv")  # 갓돌(왼쪽 어깨는 깨져 나갔다 — 조각이 받침에)
    # 등받이를 두 번 감은 흰 실(조금 비스듬히) + 바닥으로 늘어진 끝 둘.
    for z, tilt in ((1.02, 5.0), (1.24, -4.0)):
        g.stone((0.0, 0.86, z), (1.74, 0.42, 0.045), THREAD, bevel=0.0, rot=(0, tilt, 0))
    g.limb([(0.62, 0.66, 1.0), (0.7, 0.55, 0.78), (0.78, 0.5, 0.62)], [0.03, 0.025, 0.02], THREAD, sides=4, caps=(False, True))
    g.limb([(-0.5, 0.66, 1.2), (-0.6, 0.6, 0.9), (-0.66, 0.56, 0.64)], [0.03, 0.025, 0.02], THREAD, sides=4, caps=(False, True))

    # 깨진 금의 호박빛: 등받이 앞(y 0.68)의 갈지자 금.
    g = m.geo("glow_crack", "back")
    y = 0.672
    for (x0, z0), (x1, z1) in zip([(0.12, 1.5), (0.02, 1.32), (0.16, 1.14), (0.05, 0.94), (0.14, 0.76)],
                                  [(0.02, 1.32), (0.16, 1.14), (0.05, 0.94), (0.14, 0.76), (0.08, 0.62)]):
        mx, mz = (x0 + x1) / 2, (z0 + z1) / 2
        length = math.hypot(x1 - x0, z1 - z0)
        ang = math.degrees(math.atan2(x1 - x0, z1 - z0))
        g.stone((mx, y, mz), (0.05, 0.03, length + 0.03), "k_amber", bevel=0.0, rot=(0, ang, 0), pivot=(mx, y, mz))
    g.stone((0.06, y - 0.004, 1.0), (0.11, 0.03, 0.12), "k_ember", bevel=0.0)  # 금이 가장 벌어진 곳
    m.build()
    acts(m)
    return m


def pose(sink=0.0, rock=0.0, back=0.0, roll=0.0):
    """sink = 몸째 내림(m, + = 가라앉음), rock = 몸째 앞뒤로 기울임(도, + = 앞으로), back = 등받이 젖힘(도, + = 앞으로 숙임, - = 뒤로),
    roll = 몸째 옆으로 기울임(도)."""
    return {"seat": {"l": (0.0, 0.0, -sink), "r": (rock, roll, 0.0)}, "back": {"r": (back, 0.0, 0.0)}}


REST = pose()


def acts(m):
    # 누르기 1.6(정점 1.0 · 맞음 1.12): 가라앉으며 등받이가 앞으로 숙어 내리누른다(떨며) → 쿵 → 되선다.
    m.action("wave", 1.6, [
        (0.0, REST),
        (0.4, pose(sink=0.04, back=4, roll=1.0)),
        (0.6, pose(sink=0.06, back=6, roll=-1.0)),
        (0.8, pose(sink=0.09, back=9, roll=1.2)),
        (1.0, pose(sink=0.12, back=12, rock=2, roll=-0.8)),
        (1.12, pose(sink=-0.05, back=-6, rock=-2)),
        (1.3, pose(sink=0.02, back=2)),
        (1.6, REST),
    ], linear=(1.0,))
    # 일어섬 2.0(렌더가 1 → 0 → 1로 튼다): 0 = 눌려 가라앉아 등받이가 뒤로 젖었다 → 터지듯 솟아(1.0) 떨고 → 제자리.
    m.action("rise", 2.0, [
        (0.0, pose(sink=0.34, back=-16, rock=-5)),
        (0.7, pose(sink=0.3, back=-14, rock=-4, roll=2.5)),
        (1.0, pose(sink=-0.4, back=10, rock=4, roll=-3.0)),
        (1.2, pose(sink=0.06, back=-5, roll=2.0)),
        (1.45, pose(sink=-0.05, back=3)),
        (2.0, REST),
    ])


PREVIEWS = [(None, 0.0, ""), ("wave", 1.0, "_press"), ("rise", 1.0, "_rise")]
CHECK = [(None, 0.0), ("wave", 1.0), ("wave", 1.12), ("rise", 0.0), ("rise", 1.0)]


def build(models_dir=C.MODELS_DIR, preview_dir=C.PREVIEW_DIR, check_dir=None):
    m = make()
    path = m.export(models_dir)
    for act, t, suffix in PREVIEWS:
        m.preview(os.path.join(preview_dir, f"{NAME}{suffix}.png"), act, t, yaw=-30)
    if check_dir:
        for act, t in CHECK:
            for yaw in (-30, 150):
                m.preview(os.path.join(check_dir, f"{NAME}_{act or 'rest'}_{int(t * 100):03d}_{yaw}.png"), act, t, yaw=yaw, elev=30)
        for name, yaw, elev in (("front", 0, 12), ("side", -90, 12), ("top", 0, 89)):
            m.preview(os.path.join(check_dir, f"{NAME}_{name}.png"), None, 0.0, yaw=yaw, elev=elev)
    return path


if __name__ == "__main__":
    md, pd = C.out_dirs()
    build(md, pd, os.environ.get("KR_CHECK_DIR"))
