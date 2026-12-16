"""실 먹는 좀벌레(빈 자리의 필드 보스 — 0388 7절 · 9절 5, 몸 0389).

Meshy 몸 — 다리 위를 기며 실을 갉는 큰 좀(silverfish): 낮고 납작한 몸이 둥근 머리에서 꼬리로 당근처럼 가늘어지고, 등은 겹친 비늘판
여섯(바랜 은빛 잿빛 — 판마다 옅은 띠 하나), 배는 더 옅다. 둥근 머리에 낮게 붙은 호박빛 눈 둘(`glow_eyes`), 입 대신 작은 턱 혹에 늘어진
흰 실(갉던 것), 머리 위에서 뒤로 휘는 굵은 더듬이 둘, 꼬리 끝에 짧은 털 셋, 짧고 뭉툭한 다리 여섯. 등에 붙은 흰 실 보푸라기 다섯과
판 사이에 박힌 보라 뿌리 조각. 높이 1.4m(더듬이 끝) · 길이 2.5m. 원본 `tools/art/sources/meshy/moth_v1.glb`(나노바나나 그림
`tools/art/sources/ai/knellroot/moth_v1_front.png` → Meshy API v2 `meshy-t2` + `meshy-n1`, 삼각형 3,500) → `meshy_convert.py ... 1.4 4200 256`
(줄이지 않고 통과 — 삼각형 3,528).

덩이(42개)로 와서 덩이째 나눈다: 머리(눈의 호박빛 면은 `glow_eyes`) · 더듬이 둘 · 다리 여섯 · 비늘판 여섯(가운데 자리로 앞 · 가운데 ·
뒤 · 꼬리) · 꼬리 털 셋 · 배(몸 길이를 다 덮은 한 덩이 — 면의 자리로 같은 넷에 가른다) · 보푸라기 · 뿌리 조각 · 입의 실(가운데 자리로).
잿빛 칸은 빛깔을 덜고(`knot.fade_grey` — 푸르스름한 은빛이 무채의 빈 자리에서 혼자 물들지 않게) 조금 밝힌다(받은 은빛이 어두워 엎드린
몸이 짙은 바닥에 묻혔다 — 헤드리스 게임 화면, 다른 몸과 달리 누르지 않는다).

**다리 위를 긴다**(0388 9절 5): 걷기는 다리 여섯을 셋씩 번갈아 젓고 몸을 좌우로 물결친다(다리가 짧은 몸은 온몸으로 걷는다 — 0173).
미끄러지는 돌진(`Atk::Charge`)은 머리를 낮춰 더듬이를 뒤로 눕히고(`charge_windup`) 납작 엎드려 다리를 빠르게 젓는다(`charge`). 실가루
뿜기(`Atk::Plant` — 원판)는 앞몸을 쳐들어 머리를 젖혔다가(정점 0.9) 앞으로 내밀며 뿜는다(맞음 1.0).

뼈: root → body(가운데 판 · 다리 여섯의 밑) → front(앞 판) → head(머리 · 눈 · 입의 실) → ant_l · ant_r(더듬이 밑) / body → rear(뒤 판) →
tail(꼬리 판 · 꼬리 털) / body → leg_l0 … leg_r2(다리 밑동 — 0 = 앞). 캐릭터의 왼쪽 = +X, 앞 = -Y.

동작(길이는 `species::MOTH` · `tuning::MOTH_*`의 수에 맞춘다): idle 2.0↻ · walk 0.6↻(기기 — 2.8 m/s) · charge_windup 0.75(`charge_tele`) ·
charge 0.4↻ · plant 1.4(실가루 뿜기 — 예고 `MOTH_SPIT_TELE` 0.9, 정점 0.9 · 맞음 1.0) · recover 1.3(`MOTH_SPIT_RECOVER` — 돌진 뒤의 쉼
1.1은 앞만 튼다) · hurt 0.4(다리로 떨군 휘청 · 받아친 휘청은 렌더가 0.3 몫에 세운다) · wake 2.0(0 = 엎드려 몸을 옆으로 말고 더듬이를
눕힌 것 — 끝 = 선다, 2단계 전환은 렌더가 거꾸로 튼다).

    blender --background --python tools/art/blender/moth.py
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as C  # noqa: E402
import hermit as H  # noqa: E402  (덩이 나누기 · GLB 삼각형 읽기를 같이 쓴다)
import knot as KN  # noqa: E402  (잿빛 칸의 빛깔 덜기)

NAME = "moth"

MESHY_LOW = os.path.join(C.REPO, "tools", "art", "sources", "meshy", "moth_v1_low.glb")
LEGS = [f"leg_{s}{i}" for s in ("l", "r") for i in range(3)]
MESHY_PARTS = {"head_geo": "head", "glow_eyes": "head", "ant_l_geo": "ant_l", "ant_r_geo": "ant_r", "front_geo": "front",
               "body_geo": "body", "rear_geo": "rear", "tail_geo": "tail", **{f"{n}_geo": n for n in LEGS}}
# 치수(줄인 메시의 자리 — 높이 1.4m, 앞 = -Y): 머리 y -0.83 … -0.48 · z 0.18 … 0.81(눈 z 0.41 … 0.56), 더듬이 x ±0.08 … 0.51 ·
# y -0.78 … 0.03 · z 0.71 … 1.40, 등판 가운데 y -0.37 · -0.03 · 0.32 · 0.67 · 0.96 · 1.22, 꼬리 털 y 1.43 … 1.66, 다리 z 0 … 0.38 ·
# y -0.37 … -0.19 · -0.02 … 0.18 · 0.40 … 0.60, 배(한 덩이) y -0.62 … 1.47.
CUTS = (0.0, 0.55, 1.05)  # 가운데(또는 면의) y가 이보다 앞이면 앞 판 · 가운데 · 뒤 · 꼬리
PIVOTS = {
    "body": (0.0, 0.25, 0.25),
    "front": (0.0, 0.0, 0.35),
    "head": (0.0, -0.48, 0.5),
    "rear": (0.0, 0.55, 0.35),
    "tail": (0.0, 1.05, 0.33),
}
GREY_K = 1.18  # 잿빛 칸을 이만큼 밝힌다(`darken_grey`의 배 — 1보다 크다)
GREY_SAT = 0.15
GREY_KEEP = 0.5


def _seg(y):
    return ("front_geo", "body_geo", "rear_geo", "tail_geo")[sum(y > c for c in CUTS)]


def _ember(h, s, v):
    return 0.04 < h < 0.16 and s > 0.35 and v > 0.5


def _build_lookup(path):
    tris = H._triangles(path)
    cols = C.face_colors(path)
    assert len(tris) == len(cols), (len(tris), len(cols))
    H.LOOKUP.clear()
    count = {}
    legs = []
    ants = {}
    for isl in H._islands(tris):
        pts = [p for t in isl for p in tris[t]]
        lo = [min(p[a] for p in pts) for a in range(3)]
        hi = [max(p[a] for p in pts) for a in range(3)]
        cx, cy = (lo[0] + hi[0]) / 2, (lo[1] + hi[1]) / 2
        n = len(isl)
        whole = None
        if n > 200 and hi[1] < -0.4:
            whole = "head_geo"
        elif n > 200 and hi[1] - lo[1] > 1.5:
            whole = None  # 배 — 면마다 자리로
        elif 120 < n < 220 and lo[2] > 0.6 and hi[1] < 0.1:
            side = "l" if cx > 0 else "r"
            whole = f"ant_{side}_geo"
            ants[side] = isl
        elif hi[2] < 0.4 and lo[1] < 0.7 and 80 < n < 120:
            legs.append((cx, cy, hi[2], isl))
            continue
        elif hi[1] < -0.7 and hi[2] < 0.3:
            whole = "head_geo"  # 입의 실
        else:
            whole = _seg(cy)
        for t in isl:
            c, (h, s, v) = cols[t]
            p = whole if whole is not None else _seg(c[1])
            if p == "head_geo" and _ember(h, s, v):
                p = "glow_eyes"
            H.LOOKUP.setdefault(H._key(c), []).append((c, p))
            count[p] = count.get(p, 0) + 1
    assert len(legs) == 6, len(legs)
    for side, sign in (("l", 1.0), ("r", -1.0)):
        mine = sorted((lg for lg in legs if lg[0] * sign > 0), key=lambda lg: lg[1])
        assert len(mine) == 3, (side, len(mine))
        for i, (cx, cy, top, isl) in enumerate(mine):
            name = f"leg_{side}{i}"
            PIVOTS[name] = (round(cx, 3), round(cy, 3), round(top - 0.04, 3))
            for t in isl:
                c, _ = cols[t]
                H.LOOKUP.setdefault(H._key(c), []).append((c, f"{name}_geo"))
                count[f"{name}_geo"] = count.get(f"{name}_geo", 0) + 1
    for side, isl in ants.items():
        base = min((p for t in isl for p in tris[t]), key=lambda p: p[2])
        PIVOTS[f"ant_{side}"] = tuple(round(a, 3) for a in base)
    return count


def with_(base, **more):
    out = dict(base)
    out.update(more)
    return out


def pose(front=0.0, head=0.0, rear=0.0, tail=0.0, wig=0.0, up=0.0, fwd=0.0, roll=0.0, ants=(0.0, 0.0), legs=None, tuck=0.0):
    """몸의 굽힘(도): front · head = 앞몸 · 머리(X축 + = 숙인다, - = 쳐든다), rear · tail = 뒤 판 · 꼬리(+ = 든다), wig = 좌우 물결(앞은
    +, 뒤는 -로 번갈아 — Z축), up = 몸째 올림(m), fwd = 앞(-Y)으로 밂(m), roll = 몸째 옆으로 눕힘(Y축), ants = 더듬이 (뒤로 눕힘, 좌우로
    벌림), legs = 다리마다 앞뒤 젓기(도, + = 앞으로), tuck = 다리 접기(도 — 끝이 몸 밑으로)."""
    back, spread = ants
    out = {"root": {"l": (0.0, -fwd, up)}, "body": {"r": (0.0, roll, 0.0)},
           "front": {"r": (front, 0.0, wig)}, "head": {"r": (head, 0.0, wig * 0.6)},
           "rear": {"r": (rear, 0.0, -wig)}, "tail": {"r": (tail, 0.0, -wig * 1.3)},
           "ant_l": {"r": (-back, 0.0, spread)}, "ant_r": {"r": (-back, 0.0, -spread)}}
    for name in LEGS:
        sw = (legs or {}).get(name, 0.0)
        side = 1.0 if name[4] == "l" else -1.0
        out[name] = {"r": (-sw, -tuck * side, 0.0)}
    return out


REST = pose()
TRIPOD_A = ("leg_l0", "leg_r1", "leg_l2")


def stride(ph, amp):
    """세 다리씩 번갈아 젓기(ph 라디안)."""
    return {n: amp * math.sin(ph if n in TRIPOD_A else ph + math.pi) for n in LEGS}


def acts(m):
    # 쉼 2.0↻: 머리를 까딱이며 더듬이를 번갈아 흔든다, 꼬리가 느릿느릿 좌우로.
    m.action("idle", 2.0, [
        (0.0, REST),
        (0.5, with_(pose(head=-5, tail=4, wig=2, ants=(-6, 6)), ant_r={"r": (8, 0, -2)})),
        (1.0, pose(head=2, tail=-2, wig=-2, ants=(4, -2))),
        (1.5, with_(pose(head=-3, wig=1, ants=(0, 4)), ant_l={"r": (10, 0, 2)})),
    ], loop=True)

    # 기기 0.6↻: 다리 여섯을 셋씩 번갈아 젓고, 몸을 좌우로 물결치며(앞 · 뒤 · 꼬리가 번갈아), 더듬이가 걸음마다 까딱인다.
    walk = []
    n = 8
    for i in range(n):
        t = 0.6 * i / n
        ph = 2 * math.pi * i / n
        walk.append((t, pose(front=-2 + 2 * math.sin(2 * ph), head=-3 * math.sin(2 * ph + 1.0), rear=2 * math.sin(2 * ph + 2.0),
                             tail=4 * math.sin(2 * ph + 3.0), wig=7 * math.sin(ph), up=0.025 * abs(math.sin(ph)),
                             ants=(4 * math.sin(2 * ph), 4 * math.sin(ph)), legs=stride(ph, 28))))
    m.action("walk", 0.6, walk, loop=True)

    # 미끄러지는 돌진의 예고 0.75(`charge_tele`): 머리를 낮추고 더듬이를 뒤로 눕히며 납작 엎드린다, 꼬리를 쳐들어 떤다, 다리는 바닥을
    # 긁는다.
    low = dict(front=12, head=8, rear=6, tail=14, up=-0.06, ants=(48, 10))
    wind = [(0.0, REST)]
    for i in range(1, 6):
        t = 0.75 * i / 5
        u = min(1.0, t / 0.45)
        wind.append((t, pose(**{k: v * u if not isinstance(v, tuple) else tuple(x * u for x in v) for k, v in low.items()},
                             wig=3 * (1 if i % 2 else -1), legs=stride(i * math.pi / 2, 14 * u), tuck=10 * u)))
    m.action("charge_windup", 0.75, wind)
    # 돌진 0.4↻: 납작 엎드려 다리를 빠르게 젓고 몸을 잘게 물결친다.
    run = []
    for i in range(4):
        ph = 2 * math.pi * i / 4
        run.append((0.4 * i / 4, pose(**low, wig=4 * math.sin(ph), legs=stride(ph, 34), tuck=10)))
    m.action("charge", 0.4, run, loop=True)

    # 실가루 뿜기 1.4(`Atk::Plant` — 방랑자 자리에 원판, 정점 0.9 · 맞음 1.0): 앞몸을 쳐들어 머리를 젖히고(더듬이는 뒤로) 버티다가, 앞으로
    # 내밀며 뿜는다 → 내려앉는다.
    rear_up = pose(front=-26, head=-12, rear=-4, tail=10, up=0.08, ants=(30, 14), legs={"leg_l0": -20, "leg_r0": -20})
    m.action("plant", 1.4, [
        (0.0, REST),
        (0.55, rear_up),
        (0.9, pose(front=-30, head=-16, rear=-5, tail=12, up=0.1, ants=(36, 16), legs={"leg_l0": -24, "leg_r0": -24})),
        (1.0, pose(front=14, head=16, rear=4, tail=-4, fwd=0.12, ants=(-10, 20), legs={"leg_l0": 18, "leg_r0": 18})),
        (1.15, pose(front=10, head=10, rear=2, fwd=0.08, ants=(-4, 14))),
        (1.4, REST),
    ], linear=(0.9,))

    # 쉼 1.3(`recover` — 돌진 · 뿜기 뒤의 틈): 머리를 떨구고 더듬이가 축 처졌다가 천천히 든다.
    m.action("recover", 1.3, [
        (0.0, pose(**low)),
        (0.3, pose(front=10, head=14, tail=-4, up=-0.04, ants=(-30, 24))),
        (0.9, pose(front=4, head=6, ants=(-14, 10))),
        (1.3, REST),
    ])

    # 맞음 0.4: 앞몸이 움찔 쳐들리며 비틀리고 꼬리가 말려 오른다.
    m.action("hurt", 0.4, [
        (0.0, REST),
        (0.12, pose(front=-14, head=-10, tail=18, rear=8, wig=10, roll=6, ants=(24, 20))),
        (0.4, REST),
    ])

    # 깨어남 2.0(0 = 엎드려 잔다: 머리를 바닥에 박고 몸을 옆으로 말고 더듬이를 등에 눕혔다) → 더듬이가 먼저 깨어 든다 → 몸을 펴고 선다.
    sleep = pose(front=14, head=12, rear=-2, tail=-6, wig=-16, up=-0.08, ants=(70, -10), tuck=30)
    m.action("wake", 2.0, [
        (0.0, sleep),
        (0.6, with_(sleep, ant_l={"r": (-40, 0, 0)}, ant_r={"r": (-46, 0, 0)})),
        (1.1, pose(front=8, head=4, wig=-8, up=-0.04, ants=(10, 10), tuck=12)),
        (1.6, pose(front=-6, head=-6, tail=6, ants=(-6, 12))),
        (2.0, REST),
    ])


def make():
    count = _build_lookup(MESHY_LOW)
    print("[moth] part tris", dict(sorted(count.items())))
    print("[moth] pivots", {k: v for k, v in PIVOTS.items() if k.startswith(("ant", "leg"))})
    m = C.Model(NAME)
    m.external(MESHY_LOW, H.classify, MESHY_PARTS)
    m.bone("root", (0, 0, 0))
    m.bone("body", PIVOTS["body"], "root")
    m.bone("front", PIVOTS["front"], "body")
    m.bone("head", PIVOTS["head"], "front")
    m.bone("ant_l", PIVOTS["ant_l"], "head")
    m.bone("ant_r", PIVOTS["ant_r"], "head")
    m.bone("rear", PIVOTS["rear"], "body")
    m.bone("tail", PIVOTS["tail"], "rear")
    for name in LEGS:
        m.bone(name, PIVOTS[name], "body")
    C.darken_grey(m.ext_img, GREY_K, GREY_SAT)
    KN.fade_grey(m.ext_img, GREY_KEEP, GREY_SAT)
    m.build()
    acts(m)
    return m


PREVIEWS = [("idle", 0.0, ""), ("charge", 0.0, "_charge"), ("plant", 0.9, "_spit")]
CHECK = [("idle", 0.0), ("walk", 0.0), ("walk", 0.15), ("walk", 0.3), ("charge_windup", 0.75), ("charge", 0.1), ("plant", 0.9),
         ("plant", 1.0), ("recover", 0.3), ("hurt", 0.12), ("wake", 0.0), ("wake", 1.1)]


def build(models_dir=C.MODELS_DIR, preview_dir=C.PREVIEW_DIR, check_dir=None):
    m = make()
    path = m.export(models_dir)
    for act, t, suffix in PREVIEWS:
        m.preview(os.path.join(preview_dir, f"{NAME}{suffix}.png"), act, t, yaw=-50)
    if check_dir:
        for act, t in CHECK:
            for yaw in (-50, 130):
                m.preview(os.path.join(check_dir, f"{NAME}_{act}_{int(t * 100):03d}_{yaw}.png"), act, t, yaw=yaw, elev=24)
        for name, yaw, elev in (("front", 0, 12), ("side", -90, 12), ("back", 180, 12), ("top", 0, 89)):
            m.preview(os.path.join(check_dir, f"{NAME}_{name}.png"), None, 0.0, yaw=yaw, elev=elev)
    return path


if __name__ == "__main__":
    md, pd = C.out_dirs()
    build(md, pd, os.environ.get("KR_CHECK_DIR"))
