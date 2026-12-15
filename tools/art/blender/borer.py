"""뿌리 뜯는 굴벌레(뿌리의 안쪽의 필드 보스 — 0386 7절 · 9절 5, 몸 0387).

Meshy 몸 — 뿌리를 갉아 먹는 통통한 굼벵이: 바랜 잿빛 라벤더(옅은 실빛)의 마디 아홉이 뒤로 바닥에 누웠다가 앞에서 몸을 세우고, 맨 위
마디의 이마에 놋쇠빛 머리 껍질, 그 밑에 호박빛 눈 둘(`glow_eye_l` · `glow_eye_r`), 입에 놋쇠빛 큰 턱 둘과 그 사이에 늘어진 옅은
뿌리 실(갉던 것), 마디 사이에 박힌 보라 뿌리 조각. 높이 1.7m · 길이 2.4m. 원본 `tools/art/sources/meshy/borer_v1.glb`(나노바나나 그림
`tools/art/sources/ai/knellroot/borer_v1_front.png` → Meshy API v2 `meshy-t2` + `meshy-n1`, 삼각형 3,500) → `meshy_convert.py ... 1.7 4200 256`
(줄이지 않고 통과). 부위가 떨어진 덩이(28개)로 와서 덩이째 나눈다: 마디 아홉(누운 셋 · 바닥 둘 · 선 셋 · 얼굴) · 머리 껍질 · 눈 둘 ·
큰 턱 둘 · 입의 실(턱 밑) · 뿌리 조각(가장 가까운 마디에).

**굴에서 솟는다**(0386 9절 5): 땅속 동안은 그리지 않고, 솟구친 첫 `EEL_EMERGE`초는 렌더가 바닥 밑에서 밀어 올린다(뱀장어와 같은 틀 —
원점이 바닥이라 선 앞몸이 굴에서 나온다). 솟구침(`Atk::Smash`)의 맞는 틱이 `attack`의 정점 → 맞음: 몸을 곧추 세워 큰 턱을 벌린 데서
치솟는다. 갉으며 돌진은 머리를 낮춰 턱을 비비고(`charge_windup`) 몸을 물결치며 턱을 딱딱 부딪친다(`charge`). 물기(`Atk::Slam`)는 앞몸을
뒤로 젖혀 턱을 벌렸다가 앞으로 내리꽂으며 다문다.

뼈: root → mid(바닥에 닿은 가운데 마디 — 몸 전체를 기울인다) → back(누운 마디) → tail(꼬리 끝) · mid → lift(선 앞몸의 밑) → neck(선 마디의
위) → head(얼굴 마디 · 머리 껍질 · 눈 · 입의 실) → jaw_l · jaw_r(큰 턱의 경첩). 캐릭터의 왼쪽 = +X, 앞 = -Y.

동작(길이는 `species::BORER`의 수에 맞춘다): idle 2.2↻ · walk 0.8↻(기기 — 3.2 m/s) · attack 1.4(솟구침 — 정점 0.9 · 맞음 1.0, 휘두름
0.2초가 1.0 … 1.2를 튼다) · slam 1.5(물기 — 정점 0.9 · 맞음 1.0) · charge_windup 0.7(`charge_tele`) · charge 0.4↻ · recover 1.2(`recover`) ·
hurt 0.4 · wake 2.0(0 = 앞몸을 바닥에 눕혀 웅크린 것 — 끝 = 선다, 2단계 전환은 렌더가 거꾸로 튼다).

    blender --background --python tools/art/blender/borer.py
"""
import colorsys
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as C  # noqa: E402
import hermit as H  # noqa: E402  (덩이 나누기 · GLB 삼각형 읽기를 같이 쓴다)

NAME = "borer"

MESHY_LOW = os.path.join(C.REPO, "tools", "art", "sources", "meshy", "borer_v1_low.glb")
MESHY_PARTS = {"tail_geo": "tail", "back_geo": "back", "mid_geo": "mid", "lift_geo": "lift", "neck_geo": "neck", "head_geo": "head",
               "cap_geo": "head", "glow_eye_l": "head", "glow_eye_r": "head", "jaw_l_geo": "jaw_l", "jaw_r_geo": "jaw_r"}
# 치수(줄인 메시의 자리 — 높이 1.7m, 앞 = -Y): 꼬리 끝 y 1.11 … 1.73 · z 0 … 0.43, 누운 마디 y 0.5 … 1.4, 바닥 마디 y -0.23 … 0.86 ·
# z 0 … 0.79, 선 마디 z 0.35 … 1.68, 얼굴 y -0.66 … -0.14 · z 1.07 … 1.67, 머리 껍질 z 1.33 … 1.7, 눈 z 1.28 … 1.38, 큰 턱 x ±0.06 … 0.29 ·
# y -0.7 … -0.52 · z 1.0 … 1.22.
SEGMENT_N = 250  # 이보다 큰 잿빛 덩이 = 마디
PIVOTS = {
    "mid": (0.0, 0.15, 0.0),  # 바닥 마디의 밑 — 몸 전체가 여기서 기운다
    "back": (0.0, 0.6, 0.3),  # 누운 마디의 앞
    "tail": (0.0, 1.15, 0.22),  # 꼬리 끝 마디의 앞
    "lift": (0.0, 0.0, 0.5),  # 선 앞몸의 밑(바닥 마디 위)
    "neck": (0.0, -0.15, 0.95),  # 선 마디 위쪽
    "head": (0.0, -0.3, 1.25),  # 얼굴 마디의 밑
    "jaw_l": (0.17, -0.56, 1.18),  # 왼 큰 턱의 경첩(오른쪽은 x 반대)
}
PIVOTS["jaw_r"] = (-PIVOTS["jaw_l"][0], PIVOTS["jaw_l"][1], PIVOTS["jaw_l"][2])
PURPLE_SAT = 0.25  # 이보다 짙은 보라 덩이 = 마디 사이의 뿌리 조각
GREY_K = 0.86  # 옅은 잿빛 라벤더 몸을 조금 어둡게(사슴 · 달팽이 꼴 — Meshy의 밝은 회색이 어두운 굴에서 혼자 뜬다)
GREY_SAT = 0.15


def _segment(lo, hi):
    """마디 덩이의 경계 상자 → 부위(가운데 자리로)."""
    cy, cz = (lo[1] + hi[1]) / 2, (lo[2] + hi[2]) / 2
    if cz > 1.2 and lo[1] < -0.6:
        return "head_geo"  # 얼굴(맨 앞 위)
    if cz > 1.1:
        return "neck_geo"
    if cz > 0.55:
        return "lift_geo"
    if cy > 1.3:
        return "tail_geo"
    if cy > 0.55:
        return "back_geo"
    return "mid_geo"


def _island_part(n, lo, hi, hsv, segs):
    cx = (lo[0] + hi[0]) / 2
    side = "l" if cx > 0 else "r"
    if n > SEGMENT_N:
        return _segment(lo, hi)
    if 0.05 < hsv[0] < 0.14 and hsv[1] > 0.5 and hsv[2] > 0.6:
        return f"glow_eye_{side}"
    if 0.05 < hsv[0] < 0.14 and hsv[1] > 0.3:
        return "cap_geo" if hi[2] > 1.3 else f"jaw_{side}_geo"
    if hsv[1] < 0.2 and hi[1] < -0.45:
        return "head_geo"  # 턱 사이에 늘어진 실(갉던 뿌리) — 머리째 움직인다
    # 뿌리 조각: 가장 가까운 마디에.
    mid = [(a + b) / 2 for a, b in zip(lo, hi)]
    return min(segs, key=lambda s: sum((a - b) ** 2 for a, b in zip(mid, s[0])))[1]


def _build_lookup(path):
    tris = H._triangles(path)
    cols = C.face_colors(path)
    assert len(tris) == len(cols), (len(tris), len(cols))
    H.LOOKUP.clear()
    count = {}
    isles = []
    for isl in H._islands(tris):
        pts = [p for t in isl for p in tris[t]]
        lo = [min(p[a] for p in pts) for a in range(3)]
        hi = [max(p[a] for p in pts) for a in range(3)]
        rgb = [colorsys.hsv_to_rgb(*cols[t][1]) for t in isl]
        hsv = colorsys.rgb_to_hsv(*[sum(c) / len(rgb) for c in zip(*rgb)])
        isles.append((isl, lo, hi, hsv))
    segs = [([(a + b) / 2 for a, b in zip(lo, hi)], _segment(lo, hi)) for isl, lo, hi, _ in isles if len(isl) > SEGMENT_N]
    for isl, lo, hi, hsv in isles:
        part = _island_part(len(isl), lo, hi, hsv, segs)
        for t in isl:
            c, _ = cols[t]
            H.LOOKUP.setdefault(H._key(c), []).append((c, part))
            count[part] = count.get(part, 0) + 1
    return count


def k(**bones):
    return bones


def with_(base, **more):
    out = dict(base)
    out.update(more)
    return out


def jaws(open_=0.0, rx=0.0):
    """큰 턱 둘: `open_` = 벌리기(도, + = 바깥으로), rx = 아래로 젖히기."""
    return {"jaw_l": {"r": (rx, 0, open_)}, "jaw_r": {"r": (rx, 0, -open_)}}


def body(mid=0.0, lift=0.0, neck=0.0, head=0.0, back=0.0, tail=0.0, turn=0.0, up=0.0, sway=0.0):
    """마디 사슬의 굽힘(도, X축 — + = 앞으로 숙인다 / 누운 쪽은 + = 들린다): 가운데 · 선 앞몸 · 목 · 머리 · 누운 마디 · 꼬리.
    turn = 앞몸을 좌우로 돌림(Z), sway = 머리의 좌우 기울임(Y), up = 몸째 올림(m)."""
    return {"root": {"l": (0, 0, up)}, "mid": {"r": (mid, 0, 0)}, "lift": {"r": (lift, 0, turn)}, "neck": {"r": (neck, 0, turn * 0.5)},
            "head": {"r": (head, sway, 0)}, "back": {"r": (-back, 0, 0)}, "tail": {"r": (-tail, 0, 0)}}


REST = with_(body(), **jaws())


def acts(m):
    # 쉼 2.2↻: 선 앞몸이 숨처럼 천천히 굽었다 펴고, 큰 턱이 느릿느릿 비빈다.
    m.action("idle", 2.2, [
        (0.0, with_(body(), **jaws())),
        (0.7, with_(body(lift=-3, neck=3, head=-4, tail=4, sway=4), **jaws(8))),
        (1.4, with_(body(lift=2, neck=-2, head=3, back=2, sway=-3), **jaws(2))),
    ], loop=True)

    # 기기 0.8↻: 마디가 뒤에서 앞으로 물결치며(누운 쪽이 번갈아 들썩) 앞몸이 따라 끄덕인다.
    walk = []
    n = 8
    for i in range(n):
        t = 0.8 * i / n
        ph = 2 * math.pi * i / n
        walk.append((t, with_(body(mid=3 * math.sin(ph + 1.0), lift=-4 * math.sin(ph), neck=3 * math.sin(ph - 0.8),
                                   head=-3 * math.sin(ph - 1.6), back=6 * math.sin(ph + 2.0), tail=8 * math.sin(ph + 3.0),
                                   turn=5 * math.sin(ph * 0.5 + 0.3), up=0.03 * abs(math.sin(ph))),
                              **jaws(6 + 6 * math.sin(ph * 2)))))
    m.action("walk", 0.8, walk, loop=True)

    # 솟구침 1.4(`Atk::Smash` — 굴에서 솟는 둘레 흙, 정점 0.9 · 맞음 1.0): 땅속에서 몸을 모았다가(보이지 않는 동안) 맞는 틱에 곧추 서서
    # 큰 턱을 활짝 벌리고 치솟는다 → 휘두름 0.2초 동안 내려앉는다.
    tall = with_(body(mid=-6, lift=-10, neck=-8, head=-14, back=-10, tail=-14, up=0.25), **jaws(34, -10))
    m.action("attack", 1.4, [
        (0.0, REST),
        (0.6, with_(body(mid=6, lift=14, neck=10, head=8, up=-0.2), **jaws(-4))),
        (0.9, with_(body(mid=8, lift=18, neck=12, head=10, up=-0.25), **jaws(-6))),
        (1.0, tall),
        (1.2, with_(body(mid=-2, lift=-4, neck=-3, head=-6, back=-4, tail=-6, up=0.06), **jaws(18, -4))),
        (1.4, REST),
    ], linear=(0.9,))

    # 물기 1.5(`Atk::Slam` — 앞 70° 부채꼴, 정점 0.9 · 맞음 1.0): 앞몸을 뒤로 젖혀 턱을 벌렸다가 앞으로 내리꽂으며 다문다.
    rear = with_(body(lift=-16, neck=-12, head=-18, back=-6, tail=-10, up=0.05), **jaws(30, -8))
    m.action("slam", 1.5, [
        (0.0, REST),
        (0.55, rear),
        (0.9, with_(body(lift=-20, neck=-15, head=-22, back=-8, tail=-12, up=0.06), **jaws(36, -10))),
        (1.0, with_(body(mid=6, lift=24, neck=18, head=22, back=6, tail=8, up=-0.02), **jaws(-8, 6))),
        (1.2, with_(body(mid=4, lift=16, neck=12, head=14, back=4, tail=5), **jaws(-4, 4))),
        (1.5, REST),
    ], linear=(0.9,))

    # 갉으며 돌진: 예고 0.7 동안 앞몸을 낮춰 머리를 앞으로 내밀고 턱을 비빈다, 돌진하는 동안 몸을 물결치며 턱을 딱딱 부딪친다.
    low = body(mid=6, lift=22, neck=14, head=4, back=-4, tail=-8, up=-0.05)
    m.action("charge_windup", 0.7, [
        (0.0, REST),
        (0.25, with_(low, **jaws(22))),
        (0.4, with_(low, **jaws(-2))),
        (0.55, with_(low, **jaws(24))),
        (0.7, with_(body(mid=7, lift=24, neck=15, head=5, back=-5, tail=-9, up=-0.06), **jaws(-4))),
    ])
    gnaw = []
    for i in range(4):
        t = 0.4 * i / 4
        ph = 2 * math.pi * i / 4
        gnaw.append((t, with_(body(mid=6, lift=22 + 3 * math.sin(ph), neck=14 - 3 * math.sin(ph), head=4 + 4 * math.sin(ph + 1.0),
                                   back=-4 + 5 * math.sin(ph + 2.0), tail=-8 + 8 * math.sin(ph + 3.0), turn=4 * math.sin(ph)),
                              **jaws(26 if i % 2 == 0 else -6))))
    m.action("charge", 0.4, gnaw, loop=True)

    # 쉼 1.2(`recover` — 돌진 · 물기 뒤의 틈): 앞몸이 털썩 숙였다가 숨을 고르며 천천히 선다(턱이 축 늘어진다).
    m.action("recover", 1.2, [
        (0.0, with_(body(mid=7, lift=24, neck=15, head=5, back=-5, tail=-9), **jaws(-4))),
        (0.3, with_(body(mid=8, lift=28, neck=18, head=14, up=-0.06), **jaws(12, 10))),
        (0.8, with_(body(mid=3, lift=10, neck=6, head=6), **jaws(6, 4))),
        (1.2, REST),
    ])

    # 맞음 0.4: 앞몸이 움찔 뒤로 젖고 비틀린다, 턱을 오므린다.
    m.action("hurt", 0.4, [
        (0.0, REST),
        (0.1, with_(body(lift=-10, neck=-8, head=-12, turn=8, sway=-8, tail=10), **jaws(-6))),
        (0.4, REST),
    ])

    # 깨어남 2.0(0 = 앞몸을 바닥에 눕혀 웅크린 것: 머리를 바닥에 박고 턱을 오므렸다) → 꼬리가 먼저 꿈틀 → 앞몸을 들어 선다.
    down = with_(body(mid=10, lift=58, neck=30, head=16, back=-4, tail=-6, up=-0.08), **jaws(-6))
    m.action("wake", 2.0, [
        (0.0, down),
        (0.6, with_(down, tail={"r": (-16, 0, 0)})),
        (1.0, with_(body(mid=10, lift=50, neck=26, head=10, back=-4, tail=4, up=-0.06), **jaws(10))),
        (1.6, with_(body(lift=-4, neck=-3, head=-8), **jaws(20))),
        (2.0, REST),
    ])


def make():
    count = _build_lookup(MESHY_LOW)
    print("[borer] part tris", dict(sorted(count.items())))
    m = C.Model(NAME)
    m.bone("root", (0, 0, 0))
    m.bone("mid", PIVOTS["mid"], "root")
    m.bone("back", PIVOTS["back"], "mid")
    m.bone("tail", PIVOTS["tail"], "back")
    m.bone("lift", PIVOTS["lift"], "mid")
    m.bone("neck", PIVOTS["neck"], "lift")
    m.bone("head", PIVOTS["head"], "neck")
    m.bone("jaw_l", PIVOTS["jaw_l"], "head")
    m.bone("jaw_r", PIVOTS["jaw_r"], "head")
    m.external(MESHY_LOW, H.classify, MESHY_PARTS)
    C.darken_grey(m.ext_img, GREY_K, GREY_SAT)
    m.build()
    acts(m)
    return m


PREVIEWS = [("idle", 0.0, ""), ("attack", 1.0, "_attack"), ("slam", 1.0, "_bite")]
CHECK = [("idle", 0.0), ("walk", 0.2), ("walk", 0.6), ("attack", 0.9), ("attack", 1.0), ("attack", 1.2), ("slam", 0.9), ("slam", 1.0),
         ("charge_windup", 0.7), ("charge", 0.0), ("charge", 0.1), ("recover", 0.3), ("hurt", 0.1), ("wake", 0.0), ("wake", 1.0)]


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
