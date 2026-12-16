"""실 거미(0388 6절 — 빈 자리의 비적대 생명체 · Stage 7 QA 6단계 ①: 빌린 이끼먹이 몸 → 제 몸, 코드로 깎은 로우폴리).

빌린 이끼먹이를 0.4배로 줄인 몸은 1280×720에서 15~18px — 거미로 읽히지 않았다(QA). 이제 제 몸: 둥근 배 + 머리가슴 + 다리 여덟.
- 색: 실빛 흰 배(`p_white`)·크림 머리가슴(`p_cream`) — 잿빛 낯(`backdrop::SEAT`)과 어두운 바닥 둘 다에서 밝게 뜬다. 다리는 뼈빛
  (`bone`), 배의 마름모 무늬 · 눈은 어둡게(`k_dark` · `p_eye`) — 밝은 낯 위에서도 어두운 점이 몸을 잡는다(0061 실루엣 + 큰 색 덩어리).
- 귀여움 문법(0036): 큰 눈 둘을 낮게 · 입 없음 · 둥근 배. 다리만 가늘게 각진 관(뿌리처럼 — 0037의 각).
- 크기: 다리 끝까지 너비 0.93m · 길이 0.78m, 몸 꼭대기 0.28m(판정의 키 0.24m × `TALL_MODEL` 1.25 밑 — 판정은 그대로, 그림만 크다).
  쿼터뷰 1280×720(≈43px/m)에서 다리 끝까지 약 40px.
- 앞 = -Y, 캐릭터 왼쪽 = +X(다른 몸과 같다). 벽의 낯 · 실을 오를 때 몸을 세우는 것은 렌더(`render/actors.rs` `spider_turn`).
동작: idle 1.6↻(앞다리로 톡톡 · 배가 숨쉰다) · walk 0.48↻(다리 넷씩 엇갈려 — 네 다리 걸음) · climb 0.6↻(다리를 모아 실을
쥐고 앞다리로 번갈아 당긴다) · hurt 0.3. 텍스처는 공용 아틀라스 칸만(새 색을 넣으면 모든 GLB가 바뀐다).

    blender --background --python tools/art/blender/thread_spider.py
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as C  # noqa: E402

NAME = "thread_spider"

# 다리 여덟: (이름 끝, 엉덩이 y, 펼친 각(도, 옆 +X에서 앞 -Y 쪽으로 +), 무릎까지 · 발까지의 수평 거리).
LEGS = [
    ("1", -0.115, 52.0, 0.20, 0.42),
    ("2", -0.075, 20.0, 0.20, 0.40),
    ("3", -0.035, -14.0, 0.19, 0.38),
    ("4", 0.005, -46.0, 0.20, 0.41),
]
HIP_X = 0.085
HIP_Z = 0.115
KNEE_Z = 0.25


def leg_points(side, y, ang, knee, foot):
    """엉덩이 → 무릎(위로 솟았다) → 발(바닥). side +1 = 왼쪽(+X)."""
    a = math.radians(ang)
    dx, dy = math.cos(a) * side, -math.sin(a)
    hip = (HIP_X * side, y, HIP_Z)
    k = (hip[0] + dx * knee, y + dy * knee, KNEE_Z)
    f = (hip[0] + dx * foot, y + dy * foot, 0.012)
    return hip, k, f


def make():
    m = C.Model(NAME)
    m.bone("root", (0, 0, 0))
    m.bone("body", (0, -0.03, 0.12), "root")
    m.bone("abdomen", (0, 0.05, 0.15), "body")
    for side, s in ((1, "l"), (-1, "r")):
        for tag, y, _, _, _ in LEGS:
            m.bone(f"leg_{s}{tag}", (HIP_X * side, y, HIP_Z), "body")

    # 머리가슴: 크림빛 둥근 덩이 + 낮게 둔 큰 눈 둘(위에 작은 눈 둘).
    head = m.geo("head_geo", "body")
    head.blob((0, -0.07, 0.125), (0.22, 0.21, 0.16), "p_cream", r=1.0, n=3)
    eyes = m.geo("eyes_geo", "body")
    for x in (0.048, -0.048):
        eyes.blob((x, -0.168, 0.118), (0.06, 0.03, 0.066), "p_eye", r=1.0, n=2)
    for x in (0.026, -0.026):
        eyes.blob((x, -0.158, 0.172), (0.03, 0.022, 0.03), "p_eye", r=1.0, n=2)

    # 배: 실빛 흰 공 + 등의 어두운 마름모 무늬(밝은 낯 위에서도 몸이 잡히게).
    belly = m.geo("abdomen_geo", "abdomen")
    belly.blob((0, 0.16, 0.155), (0.30, 0.34, 0.23), "p_white", r=1.0, n=4)
    mark = m.geo("mark_geo", "abdomen")
    mark.blob((0, 0.165, 0.262), (0.09, 0.13, 0.03), "k_dark", r=1.0, n=2, rot=(0, 0, 0))
    mark.blob((0, 0.275, 0.236), (0.06, 0.05, 0.03), "k_dark", r=1.0, n=2, rot=(-38, 0, 0))

    # 다리: 엉덩이에서 솟았다 내려가는 꺾인 관(무릎에서 굵기가 준다), 발끝은 어둡게.
    for side, s in ((1, "l"), (-1, "r")):
        for tag, y, ang, knee, foot in LEGS:
            hip, k, f = leg_points(side, y, ang, knee, foot)
            g = m.geo(f"leg_{s}{tag}_geo", f"leg_{s}{tag}")
            mid = tuple(k[i] + (f[i] - k[i]) * 0.72 for i in range(3))
            g.limb([hip, k, mid, f], [0.034, 0.03, 0.022, 0.0], ["bone", "bone", "k_dark"], sides=5, smooth=True)

    m.build()
    acts(m)
    return m


def legs_pose(swing, lift):
    """다리마다 (앞으로 흔든 각, 든 각) → 뼈 자세. 왼다리(+X): 앞 = −Z 회전 · 들기 = −Y 회전, 오른다리는 거울."""
    out = {}
    for s, sg in (("l", -1), ("r", 1)):
        for tag, _, _, _, _ in LEGS:
            a = swing.get(s + tag, 0.0)
            b = lift.get(s + tag, 0.0)
            out[f"leg_{s}{tag}"] = {"r": (0, sg * b, sg * a)}
    return out


def acts(m):
    def k(body=None, abdomen=None, root=None, swing=None, lift=None):
        p = legs_pose(swing or {}, lift or {})
        if body:
            p["body"] = body
        if abdomen:
            p["abdomen"] = abdomen
        if root:
            p["root"] = root
        return p

    A = ("l1", "r2", "l3", "r4")
    B = ("r1", "l2", "r3", "l4")

    def gait(a_sw, a_li, b_sw, b_li):
        sw = {n: a_sw for n in A}
        sw.update({n: b_sw for n in B})
        li = {n: a_li for n in A}
        li.update({n: b_li for n in B})
        return sw, li

    # idle 1.6초 고리: 배가 숨쉬고(0.8), 앞다리 둘이 차례로 톡(0.35 왼 · 1.05 오른).
    m.action("idle", 1.6, [
        (0.0, k(abdomen={"s": 1.0})),
        (0.35, k(lift={"l1": 22}, swing={"l1": 8})),
        (0.55, k()),
        (0.8, k(abdomen={"s": (1.04, 1.04, 1.06)}, body={"l": (0, 0, 0.008)})),
        (1.05, k(lift={"r1": 22}, swing={"r1": 8})),
        (1.25, k()),
    ], loop=True)
    # walk 0.48초 고리: 네 다리 걸음 — A 묶음이 딛고 뒤로 미는 동안 B 묶음이 들려 앞으로, 반 주기 뒤 바꾼다.
    sw0, li0 = gait(14, 0, -14, 0)
    sw1, li1 = gait(0, 0, 0, 20)
    sw2, li2 = gait(-14, 0, 14, 0)
    sw3, li3 = gait(0, 20, 0, 0)
    m.action("walk", 0.48, [
        (0.0, k(swing=sw0, lift=li0, body={"l": (0, 0, 0)})),
        (0.12, k(swing=sw1, lift=li1, body={"l": (0, 0, 0.012)}, abdomen={"r": (0, 3, 0)})),
        (0.24, k(swing=sw2, lift=li2, body={"l": (0, 0, 0)})),
        (0.36, k(swing=sw3, lift=li3, body={"l": (0, 0, 0.012)}, abdomen={"r": (0, -3, 0)})),
    ], loop=True)
    # climb 0.6초 고리(실을 오른다 — 렌더가 몸을 세운다): 다리를 아래로 모아(배 밑의 실을 쥔다) 앞다리 · 셋째 다리가 번갈아 당긴다.
    grip = {n: -30 for n in ("l1", "r1", "l2", "r2", "l3", "r3", "l4", "r4")}
    m.action("climb", 0.6, [
        (0.0, k(lift=grip, swing={"l1": 30, "r1": -6, "l2": 10, "r2": -12, "l3": -8, "r3": 12, "l4": -10, "r4": 4},
                body={"l": (0, 0, 0)})),
        (0.3, k(lift=grip, swing={"l1": -6, "r1": 30, "l2": -12, "r2": 10, "l3": 12, "r3": -8, "l4": 4, "r4": -10},
                body={"l": (0, -0.02, 0)}, abdomen={"r": (6, 0, 0)})),
    ], loop=True)
    # hurt 0.3: 움찔 — 몸이 눌리고 다리가 위로 펼쳐졌다 돌아온다.
    up = {n: 26 for n in ("l1", "r1", "l2", "r2", "l3", "r3", "l4", "r4")}
    m.action("hurt", 0.3, [
        (0.0, k(lift=up, body={"s": (1.1, 1.1, 0.85)}, abdomen={"r": (-12, 0, 0)})),
        (0.3, k()),
    ])


def build(models_dir=C.MODELS_DIR, preview_dir=C.PREVIEW_DIR):
    m = make()
    path = m.export(models_dir)
    m.preview(os.path.join(preview_dir, NAME + ".png"), "idle", 0.0)
    m.preview(os.path.join(preview_dir, NAME + "_walk.png"), "walk", 0.12)
    m.preview(os.path.join(preview_dir, NAME + "_climb.png"), "climb", 0.0)
    return path


if __name__ == "__main__":
    print(build())
