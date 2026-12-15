"""줄을 쥔 몸(울림이 머무는 곳의 문지기 — 0384 7절, 몸 0385).

Meshy 몸 — 늙고 큰 곰: 삼베 두건과 어깨 망토(바랜 짚빛), 두건 속의 졸린 호박빛 눈 둘(glow_eyes), 가슴 금 사이의 호박빛(glow_core),
벙어리장갑 같은 큰 손 둘(짚빛 — 오래 줄을 쥐어 닳은 손), 짧은 다리, 발치에서 다리와 어깨로 감아 오른 보라 뿌리.
"아직 다 돌아오지 않은 이들을 기다리는 몸"(saga). 키 3.0m(두건 끝까지). 원본 `tools/art/sources/meshy/ropeholder_v1.glb`(나노바나나
그림 `tools/art/sources/ai/knellroot/ropeholder_v1_front.png` → Meshy API v2 `meshy-t2` + `meshy-n1`, 삼각형 3,500) →
`meshy_convert.py ... 3.0 4200 256`(줄이지 않고 통과 — 삼각형 3,790). 몸 · 팔 · 손 · 다리는 한 덩이로 와서 자리 + 색으로 가른다
(손 = 짚빛 + 낮은 자리, 위팔 = 어깨 → 손목 선분 둘레). 두건 · 망토는 한 덩이 — 목 높이에서 머리와 몸으로 가른다. 보라 뿌리는 덩이째
(발치의 낮은 덩이는 땅에, 다리 · 어깨로 오른 덩이는 몸에).

**종줄은 모델에 없다** — 천장에서 늘어진 줄과 쥔 손까지의 줄은 렌더가 그린다(`render/actors.rs`, 쥔 손의 높이 = 키 × 0.8). 동작은
두 손을 그 높이의 가슴 앞에 모아 쥔 자세를 바탕으로 한다(서기 · 걷기 · 당기기 · 쓸기). 돌진 · 쓰러짐은 손을 놓는다.

뼈: root → body(엉덩이 — 숙이고 젖히면 위가 크게 움직인다) → head(목) · core(가슴 금) · arm_l · arm_r(어깨), root → leg_l · leg_r ·
roots(발치의 뿌리 — 땅에 박혀 움직이지 않는다). 캐릭터의 왼쪽 = +X, 앞 = -Y.

동작(길이는 깨진 종지기의 표를 잇는다 — 수치 · 박자가 종지기의 것이라서, `species::ROPEHOLDER`): idle 2.0↻ · walk 1.4↻ ·
toll 1.6(줄 당김 — 두 손을 머리 위로 뻗어 줄을 높이 잡고(정점 1.0) 온 무게로 끌어내리며 뒤로 젖힌다(1.12 — 고리가 퍼지는 틱)) ·
slam 1.5(줄 휘감아 쓸기 — 감기 끝 0.9 · 맞음 1.0) · charge_windup 0.8 · charge 0.5↻(줄을 놓고 짧게 돌진) · recover 0.8 ·
hurt 0.4 · wake 2.0(0 = 줄에 매달리듯 고개를 떨군 채 기다린다, 끝 = 줄을 고쳐 쥔다). 2단계 전환은 렌더가 wake를 거꾸로 튼다(0133).

    blender --background --python tools/art/blender/ropeholder.py
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as C  # noqa: E402
import hermit as H  # noqa: E402  (덩이 나누기 · GLB 삼각형 읽기를 같이 쓴다)

NAME = "ropeholder"

MESHY_LOW = os.path.join(C.REPO, "tools", "art", "sources", "meshy", "ropeholder_v1_low.glb")
MESHY_PARTS = {"body_geo": "body", "head_geo": "head", "glow_eyes": "head", "glow_core": "core",
               "arm_l_geo": "arm_l", "arm_r_geo": "arm_r", "leg_l_geo": "leg_l", "leg_r_geo": "leg_r",
               "roots_geo": "body", "ground_roots_geo": "roots"}
# 치수(줄인 메시의 자리 — 키 3.0m, 앞 = -Y, 캐릭터 왼쪽 = +X). 정면 · 옆 직교 그림(텍스처째)으로 쟀다:
# 손(짚빛 장갑) x ±0.72…1.49 · z 0.28…1.2, 위팔 어깨 z 1.85 → 손목 z 1.2, 망토 아래 끝 z 1.5(앞 가운데) · 목 z 2.1, 다리 z 0…0.4.
NECK_Z = 2.1  # 이보다 위(두건 · 얼굴 · 귀)는 머리
EYES_Z = 2.0  # 호박빛 중 이보다 위는 눈, 아래는 가슴 금
SHOULDER = (0.8, 0.05, 1.85)  # 왼어깨(오른쪽은 x 반대)
WRIST = (1.02, 0.1, 1.15)  # 왼손목(장갑의 커프)
ARM_R = 0.4  # 위팔 = 어깨 → 손목 선분에서 이만큼 안(위팔이 앞뒤로 두껍다 — 옆 그림 y -0.3…0.4)
ARM_X = 0.7  # 위팔은 이보다 바깥(몸통 옆구리와 가른다)
MITT_Z = 1.32  # 짚빛 중 이보다 낮은 것은 손(위는 망토)
LEG_Z = 0.4  # 이보다 낮은 잿빛은 다리
LEG_X = 0.62  # 다리는 이 안쪽(손과 가른다)
GROUND_ROOT_TOP = 0.9  # 보라 뿌리 덩이의 꼭대기가 이 아래면 땅의 뿌리(몸이 숙여도 남는다)
GREY_K = 0.72  # 잿빛 털을 어둡게(종지기 0.6 · 집게 0.8 사이 — 짚빛 두건 · 장갑이 밝아 털까지 누르면 무거워진다)
GREY_SAT = 0.2

LOOKUP = {}


def _amber(h, s, v):
    return 0.04 < h < 0.16 and s > 0.45 and v > 0.6


def _straw(h, s, v):
    return 0.06 < h < 0.18 and s > 0.2 and v > 0.45


def _purple(h, s, v):
    return 0.68 < h < 0.86 and s > 0.35


def _arm_dist(p, side):
    """어깨 → 손목 선분까지의 거리(side = +1 왼쪽 · -1 오른쪽)."""
    a = (side * SHOULDER[0], SHOULDER[1], SHOULDER[2])
    b = (side * WRIST[0], WRIST[1], WRIST[2])
    ab = [b[i] - a[i] for i in range(3)]
    ap = [p[i] - a[i] for i in range(3)]
    t = max(0.0, min(1.0, sum(x * y for x, y in zip(ab, ap)) / sum(x * x for x in ab)))
    q = [a[i] + ab[i] * t for i in range(3)]
    return math.dist(p, q)


def _part(c, hsv, island_top):
    x, y, z = c
    h, s, v = hsv
    side = 1 if x > 0 else -1
    lr = "l" if x > 0 else "r"
    if _purple(h, s, v):
        return "ground_roots_geo" if island_top < GROUND_ROOT_TOP else "roots_geo"
    if _amber(h, s, v):
        return "glow_eyes" if z > EYES_Z else "glow_core"
    if z > NECK_Z:
        return "head_geo"
    if _straw(h, s, v):
        # 짚빛: 낮으면 장갑(손), 높으면 어깨 망토(몸) — 망토 자락이 위팔 선분 곁에 걸려도 몸에 둔다.
        return f"arm_{lr}_geo" if z < MITT_Z and abs(x) > 0.6 else "body_geo"
    if abs(x) > ARM_X and z > 0.9 and _arm_dist(c, side) < ARM_R:
        return f"arm_{lr}_geo"
    if z < LEG_Z and abs(x) < LEG_X:
        return f"leg_{lr}_geo"
    return "body_geo"


def _build_lookup(path):
    """면 가운데 자리 → 부위(`LOOKUP` — `hermit.classify`가 찾는 표). 뿌리는 덩이째(덩이의 꼭대기로 땅 · 몸을 가른다)."""
    tris = H._triangles(path)
    cols = C.face_colors(path)
    assert len(tris) == len(cols), (len(tris), len(cols))
    H.LOOKUP.clear()
    count = {}
    for isl in H._islands(tris):
        top = max(p[2] for t in isl for p in tris[t])
        for t in isl:
            c, hsv = cols[t]
            p = _part(c, hsv, top)
            H.LOOKUP.setdefault(H._key(c), []).append((c, p))
            count[p] = count.get(p, 0) + 1
    return count


def k(**bones):
    return bones


# 줄을 쥔 자세: 두 손을 가슴 앞(어깨 높이 — 렌더의 줄은 키 × 0.8 = 2.4 m에서 몸으로 든다, 손 바로 위)에 모은다 — 큰 장갑이 얼굴을 가리지 않게 어깨보다 높이 들지 않는다. arm r = (앞으로 들기(-), 0, 안으로 모으기).
def grip(lift=0.0, lean=0.0, sway=0.0, inward=30.0):
    """lift = 손을 더 들기(도, + = 위로), lean = 몸 젖히기(도, + = 뒤로), sway = 몸 비틀기(도)."""
    a = -96.0 - lift
    return k(body={"r": (-lean, 0, sway)}, head={"r": (lean * 0.4 - 6, 0, -sway * 0.3)},
             arm_l={"r": (a, 0, -inward)}, arm_r={"r": (a, 0, inward)})


REST = k(root={"l": (0, 0, 0), "r": (0, 0, 0)}, body={"r": (0, 0, 0)}, head={"r": (0, 0, 0)},
         arm_l={"r": (0, 0, 0)}, arm_r={"r": (0, 0, 0)}, leg_l={"r": (0, 0, 0)}, leg_r={"r": (0, 0, 0)},
         core={"s": (1, 1, 1)})


def with_(base, **more):
    out = dict(base)
    out.update(more)
    return out


def acts(m):
    HOLD = grip()

    # 쉼 2.0↻: 줄을 쥔 채 무거운 숨 — 몸이 오르내리고 손이 줄 따라 조금 끌렸다 놓이고, 가슴 금이 숨 따라 커졌다 작아진다.
    m.action("idle", 2.0, [
        (0.0, with_(HOLD, core={"s": (1, 1, 1)})),
        (1.0, with_(grip(lift=-4, lean=2), root={"l": (0, 0, -0.03)}, core={"s": (1.18, 1.18, 1.18)})),
    ], loop=True)

    # 걷기 1.4↻(줄 곁 3 m 안 · 돌아와 다시 쥐기): 쥔 손은 그대로 — 온몸이 디딘 쪽으로 기울고 걸음마다 내려앉았다 솟는다(0173).
    def step(t, s):
        return (t, with_(grip(sway=6 * s), root={"l": (0, 0, -0.04), "r": (0, 8 * s, 0)},
                         leg_l={"r": (-24 * s, 0, 0)}, leg_r={"r": (20 * s, 0, 0)}))

    def mid(t):
        return (t, with_(HOLD, root={"l": (0, 0, 0.07), "r": (0, 0, 0)}, leg_l={"r": (0, 0, 0)}, leg_r={"r": (0, 0, 0)}))

    m.action("walk", 1.4, [step(0.0, 1), mid(0.35), step(0.7, -1), mid(1.05)], loop=True)

    # 당김 1.6(울림 고리 — `Atk::Toll`, 정점 1.0 · 맞음 1.12): 몸을 펴 두 손을 머리 위로 뻗어 줄을 높이 잡고(예고 동안 버팀) → 온 무게로
    # 끌어내리며 몸을 뒤로 젖힌다(고리가 퍼지는 틱 — 판이 뜬다) → 젖힌 채 버티다 다시 쥔다.
    reach = with_(grip(lift=52, lean=-4, inward=14), root={"l": (0, 0, 0.1)}, head={"r": (-16, 0, 0)},
                  core={"s": (1.25, 1.25, 1.25)})
    yank = with_(grip(lift=-46, lean=18, inward=30), root={"l": (0, 0.1, -0.12)}, head={"r": (4, 0, 0)},
                 leg_l={"r": (-10, 0, 0)}, leg_r={"r": (-10, 0, 0)}, core={"s": (0.9, 0.9, 0.9)})
    m.action("toll", 1.6, [
        (0.0, with_(HOLD, root={"l": (0, 0, 0)})),
        (0.3, with_(grip(lift=-10, lean=-6), root={"l": (0, 0, -0.08)})),  # 무릎을 굽혀 모은다
        (0.75, reach),
        (1.0, with_(reach, root={"l": (0, 0, 0.13)})),
        (1.12, yank),
        (1.3, with_(yank, root={"l": (0, 0.08, -0.1)})),
        (1.6, with_(HOLD, root={"l": (0, 0, 0)})),
    ], linear=(1.0,))

    # 쓸기 1.5(줄 휘감아 쓸기 — `Atk::Slam` 앞 부채꼴, 정점 0.9 · 맞음 1.0): 쥔 줄째 몸을 왼쪽으로 크게 감았다가 오른쪽으로 휘둘러
    # 앞을 가로지른다.
    wind = with_(grip(lift=10, sway=40, inward=10), arm_l={"r": (-80, 0, 30)}, arm_r={"r": (-100, 0, 50)},
                 head={"r": (0, 0, -14)}, core={"s": (1.2, 1.2, 1.2)})
    m.action("slam", 1.5, [
        (0.0, HOLD),
        (0.6, wind),
        (0.9, with_(wind, body={"r": (-4, 0, 48)})),
        (1.0, with_(grip(lift=-10, sway=-36, inward=0), arm_l={"r": (-96, 0, -56)}, arm_r={"r": (-80, 0, -30)},
                    head={"r": (6, 0, 12)}, root={"l": (0, 0, -0.06)})),
        (1.2, with_(grip(lift=-14, sway=-44, inward=0), arm_l={"r": (-88, 0, -50)}, arm_r={"r": (-74, 0, -26)},
                    head={"r": (6, 0, 14)}, root={"l": (0, 0, -0.06)})),
        (1.5, HOLD),
    ], linear=(0.9,))

    # 돌진(2단계 — 줄을 놓는다): 손을 놓고 앞으로 숙여 두 팔을 앞으로 내민 채 짧은 다리로 쿵쿵.
    rush = k(body={"r": (24, 0, 0)}, head={"r": (-10, 0, 0)}, arm_l={"r": (-70, 0, -10)}, arm_r={"r": (-70, 0, 10)})
    m.action("charge_windup", 0.8, [
        (0.0, HOLD),
        (0.3, with_(grip(lift=-30, lean=-10), root={"l": (0, 0, -0.1)}, core={"s": (1.2, 1.2, 1.2)})),
        (0.8, with_(rush, root={"l": (0, 0, -0.08)}, leg_l={"r": (-20, 0, 0)}, leg_r={"r": (24, 0, 0)})),
    ])
    m.action("charge", 0.5, [
        (0.0, with_(rush, leg_l={"r": (-28, 0, 0)}, leg_r={"r": (24, 0, 0)})),
        (0.125, with_(rush, root={"l": (0, 0, 0.06)})),
        (0.25, with_(rush, leg_l={"r": (24, 0, 0)}, leg_r={"r": (-28, 0, 0)})),
        (0.375, with_(rush, root={"l": (0, 0, 0.06)})),
    ], loop=True)
    # 쉼 0.8: 미끄러져 서서 몸을 일으키고 손을 내린다(돌진 뒤에는 걸어 돌아가 다시 쥔다).
    m.action("recover", 0.8, [
        (0.0, rush),
        (0.25, k(body={"r": (-8, 0, 0)}, head={"r": (-6, 0, 0)}, arm_l={"r": (-30, 0, 0)}, arm_r={"r": (-30, 0, 0)},
                 leg_l={"r": (-16, 0, 0)}, leg_r={"r": (-16, 0, 0)})),
        (0.55, k(body={"r": (4, 0, 0)}, head={"r": (6, 0, 0)}, arm_l={"r": (-8, 0, 0)}, arm_r={"r": (-8, 0, 0)})),
        (0.8, REST),
    ])

    # 맞음 0.4: 쥔 채 뒤로 휘청, 가슴 금이 움찔 작아진다.
    m.action("hurt", 0.4, [
        (0.0, HOLD),
        (0.08, with_(grip(lift=-20, lean=12, sway=6), root={"l": (0, 0.1, 0)}, head={"r": (-12, 0, 8)},
                     core={"s": (0.8, 0.8, 0.8)})),
        (0.4, HOLD),
    ])

    # 깨어남 2.0(0 = 기다리는 몸: 줄에 기대듯 두 손을 늘어뜨린 채 고개를 떨구고 가슴 금이 꺼져 있다) → 금이 켜지고 고개를 든다 →
    # 몸을 펴며 줄을 고쳐 쥔다.
    slump = k(root={"l": (0, 0, -0.14)}, body={"r": (22, 0, 3)}, head={"r": (28, 0, 0)},
              arm_l={"r": (-64, 0, -16)}, arm_r={"r": (-60, 0, 16)}, core={"s": (0.5, 0.5, 0.5)})
    m.action("wake", 2.0, [
        (0.0, slump),
        (0.6, with_(slump, core={"s": (1.0, 1.0, 1.0)})),
        (1.2, k(root={"l": (0, 0, -0.06)}, body={"r": (10, 0, 2)}, head={"r": (-8, 0, 0)},
                arm_l={"r": (-96, 0, -20)}, arm_r={"r": (-92, 0, 20)}, core={"s": (1.3, 1.3, 1.3)})),
        (1.6, with_(grip(lift=6, lean=4), core={"s": (1.15, 1.15, 1.15)})),
        (2.0, HOLD),
    ])


def make():
    count = _build_lookup(MESHY_LOW)
    print("[ropeholder] part tris", dict(sorted(count.items())))
    m = C.Model(NAME)
    m.bone("root", (0, 0, 0))
    m.bone("body", (0, 0.05, 0.4), "root")
    m.bone("head", (0, 0.0, NECK_Z), "body")
    m.bone("core", (-0.12, -0.6, 1.5), "body")
    x, y, z = SHOULDER
    m.bone("arm_l", (x, y, z), "body")
    m.bone("arm_r", (-x, y, z), "body")
    m.bone("leg_l", (0.3, 0.05, LEG_Z), "root")
    m.bone("leg_r", (-0.3, 0.05, LEG_Z), "root")
    m.bone("roots", (0, 0, 0), "root")
    m.external(MESHY_LOW, H.classify, MESHY_PARTS)
    C.darken_grey(m.ext_img, GREY_K, GREY_SAT)
    m.build()
    acts(m)
    return m


PREVIEWS = [("idle", 0.0, ""), ("toll", 1.0, "_toll")]
CHECK = [("idle", 0.0), ("walk", 0.0), ("walk", 0.35), ("toll", 0.3), ("toll", 1.0), ("toll", 1.12), ("slam", 0.9),
         ("slam", 1.0), ("charge", 0.0), ("recover", 0.25), ("hurt", 0.08), ("wake", 0.0), ("wake", 1.2)]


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
