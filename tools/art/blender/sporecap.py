"""포자 버섯(잔뿌리의 정원 — 다가와 부풀고 터져 안개를 남긴다, 0346 · 모델 0348).

Meshy 몸 — 흰 자루 몸에 뭉툭한 발 둘, 뒤로 젖혀 쓴 큰 갓(잿빛 라벤더에 흰 점), 갓 그늘 속의 호박빛 눈 둘(glow_eyes),
발치에서 앞으로 뻗은 보라 뿌리. 키 0.9m · 갓 지름 0.93m.
원본 `tools/art/sources/meshy/sporecap_v1.glb`(그림 `tools/art/sources/ai/knellroot/sporecap_v1_front.png` → Meshy 6 API,
CC BY 4.0) → `meshy_convert.py ... 0.9 700 128`.

부위는 셋: 몸(자루 · 발 · 뿌리) · 갓 · 눈. 갓의 밑면은 비스듬해(앞이 높다) 높이 하나로는 못 가른다 → 밑면의 기운 평면
(`CAP_Z0 + CAP_SLOPE·y`)보다 위이거나 자루보다 바깥이면 갓. 눈은 색(호박빛)으로.
동작은 이 몸의 것(뼈: root · body · cap): 부푸는 것은 게임이 몸 전체 배율로 한다(`Enemy::body_scale`) — `attack`은 그 위에 얹는
자세(납작 웅크려 갓을 치켜들고 버틴다 → 터지는 틱에 위로 퐁).

    blender --background --python tools/art/blender/sporecap.py
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as C  # noqa: E402

NAME = "sporecap"

MESHY_LOW = os.path.join(C.REPO, "tools", "art", "sources", "meshy", "sporecap_v1_low.glb")
MESHY_PARTS = {"body_geo": "body", "cap_geo": "cap", "glow_eyes": "body"}
# 치수(앞 = -Y, 캐릭터 왼쪽 = +X) — 면 가운데를 정면 · 옆 · 위에서 찍은 점 그림에 0.1m 눈금을 그어 잰 것.
CAP_Z0 = 0.31  # 갓 밑면의 높이(y = 0에서)
CAP_SLOPE = -0.43  # 밑면의 기울기(앞 y −0.45에서 0.5, 뒤 y 0.3에서 0.18)
CAP_GAP = 0.035  # 밑면보다 이만큼 아래까지는 갓(주름)
STALK_R = 0.24  # 자루 · 발의 반지름 — 이보다 바깥은 갓
NECK = (0.0, -0.03, 0.36)  # 갓이 자루에 얹힌 곳(갓 뼈의 피벗)
# 잿빛 · 흰 칸을 어둡게(그대로면 잿빛 잔재들 사이에서 혼자 하얗게 뜬다 — 다른 적과 같은 까닭 · 거의 같은 값). 채도 문턱은 다른 적(0.18)보다
# 높다: 갓의 바탕(잿빛 라벤더, 채도 0.2 안팎)까지 같이 눌러야 흰 점(0.62)이 바탕(0.37)보다 밝게 남아 점박이 갓으로 읽힌다 —
# 흰 칸만 눌렀더니(0.72 · 0.12) 게임의 위쪽 빛 아래에서 갓이 통째로 허옇게 떴다. 보라 뿌리 · 호박빛 눈은 그대로.
GREY_K = 0.62
GREY_SAT = 0.35

EYES = []


def _eye_faces():
    """호박빛 면(눈) — 갓 그늘 속이라 자리만으로는 자루와 못 가른다."""
    def pick(x, y, z, h, s, v):
        return y < -0.08 and 0.28 < z < 0.48 and (h < 0.12 or h > 0.97) and s > 0.3 and v > 0.3
    return [c for c, hsv in C.face_colors(MESHY_LOW) if pick(*c, *hsv)]


def classify(c):
    """면 가운데 자리 → 부위."""
    x, y, z = c.x, c.y, c.z
    if C.near_any(EYES, (x, y, z)):
        return "glow_eyes"
    under = CAP_Z0 + CAP_SLOPE * y
    if z > under - CAP_GAP or (x * x + y * y) ** 0.5 > STALK_R and z > 0.16:
        return "cap_geo"
    return "body_geo"


def make():
    EYES[:] = _eye_faces()
    print(f"[sporecap] eye faces {len(EYES)}")
    m = C.Model(NAME)
    m.bone("root", (0, 0, 0))
    m.bone("body", (0, 0, 0.0), "root")  # 피벗은 바닥 — 납작해져도 발이 땅 아래로 안 들어간다
    m.bone("cap", NECK, "body")
    m.external(MESHY_LOW, classify, MESHY_PARTS)
    C.darken_grey(m.ext_img, GREY_K, GREY_SAT)
    m.build()
    acts(m)
    return m


def acts(m):
    # idle 1.8초 고리: 숨(자루가 조금 납작 · 길쭉), 큰 갓이 한 박자 늦게 끄덕인다.
    m.action("idle", 1.8, [
        (0.0, {"body": {"r": (0, 0, 0)}, "cap": {"r": (2, 0, -2)}}),
        (0.9, {"body": {"r": (2, 0, 0), "s": (1.04, 1.04, 0.95)}, "cap": {"r": (-4, 0, 3)}}),
    ], loop=True)

    # walk 0.7초 고리(1.9m/s — 뭉툭발이 안 보여 걸음은 몸 전체로): 좌우로 뒤뚱(root 굴림) + 디딜 때 납작 · 뜰 때 길쭉,
    # 무거운 갓은 반대로 출렁인다.
    m.action("walk", 0.7, [
        (0.0, {"root": {"r": (0, 9, 0)}, "body": {"r": (4, 0, 0), "s": (1.06, 1.06, 0.92)}, "cap": {"r": (-6, -10, 0)}}),
        (0.175, {"root": {"r": (0, 0, 0), "l": (0, 0, 0.05)}, "body": {"r": (6, 0, 0), "s": (0.96, 0.96, 1.06)},
                 "cap": {"r": (4, 0, 0)}}),
        (0.35, {"root": {"r": (0, -9, 0)}, "body": {"r": (4, 0, 0), "s": (1.06, 1.06, 0.92)}, "cap": {"r": (-6, 10, 0)}}),
        (0.525, {"root": {"r": (0, 0, 0), "l": (0, 0, 0.05)}, "body": {"r": (6, 0, 0), "s": (0.96, 0.96, 1.06)},
                 "cap": {"r": (4, 0, 0)}}),
    ], loop=True)

    # attack 1.0초(부풀고 터지기 — render STRIKE_KEYS ("sporecap", "attack", 0.5, 0.62)): 움찔 → 0.5 납작 웅크려 갓을 치켜들고
    # 부푼다(예고 동안 여기서 버틴다 — "곧 터진다") → 0.62 위로 퐁 솟으며 갓이 벌어진다(= 터지는 틱) → 가라앉음.
    m.action("attack", 1.0, [
        (0.0, {"body": {"r": (0, 0, 0)}, "cap": {"r": (0, 0, 0)}}),
        (0.12, {"body": {"r": (-4, 0, 0), "s": (0.97, 0.97, 1.05)}, "cap": {"r": (6, 0, 0)}}),
        (0.5, {"body": {"r": (3, 0, 0), "s": (1.16, 1.16, 0.8)}, "cap": {"r": (-14, 0, 0), "s": (1.08, 1.08, 1.12)}}),
        (0.62, {"root": {"l": (0, 0, 0.1)}, "body": {"r": (0, 0, 0), "s": (0.9, 0.9, 1.18)},
                "cap": {"r": (8, 0, 0), "s": (1.22, 1.22, 0.8)}}),
        (1.0, {"body": {"r": (2, 0, 0), "s": (1.04, 1.04, 0.95)}, "cap": {"r": (-2, 0, 0)}}),
    ], linear=(0.5,))

    # recover 0.6초: 터지고 못 죽은 것은 없지만(터지면 사라진다) 표의 `recover`를 비우지 않는다 — 풀썩 가라앉았다 선다.
    m.action("recover", 0.6, [
        (0.0, {"body": {"s": (1.1, 1.1, 0.86)}, "cap": {"r": (10, 0, 0)}}),
        (0.6, {"body": {"s": 1.0}, "cap": {"r": (0, 0, 0)}}),
    ])

    # hurt 0.4초: 뒤로 젖혀지고 갓이 덜렁 — 휘청 · 쓰러짐의 자세(렌더가 30% · 끝 칸을 쓴다). 갓은 조금만: 강체로 자른 것이라
    # 많이 젖히면 자루와 맞닿던 자리(주름 안쪽)가 벌어져 보인다.
    m.action("hurt", 0.4, [
        (0.0, {"body": {"r": (0, 0, 0)}, "cap": {"r": (0, 0, 0)}}),
        (0.1, {"body": {"r": (-16, 0, 6), "s": (1.05, 1.05, 0.93)}, "cap": {"r": (-12, 0, -8)}}),
        (0.4, {"body": {"r": (-26, 0, 10), "s": (1.1, 1.1, 0.84)}, "cap": {"r": (-16, 0, -12)}}),
    ])


PREVIEWS = [("idle", 0.0, ""), ("attack", 0.5, "_swell")]
CHECK = [("walk", 0.0), ("walk", 0.175), ("attack", 0.5), ("attack", 0.62), ("hurt", 0.1), ("hurt", 0.4)]


def build(models_dir=C.MODELS_DIR, preview_dir=C.PREVIEW_DIR, check_dir=None):
    m = make()
    path = m.export(models_dir)
    for act, t, suffix in PREVIEWS:
        m.preview(os.path.join(preview_dir, f"{NAME}{suffix}.png"), act, t, yaw=-40)
    if check_dir:
        for act, t in CHECK:
            m.preview(os.path.join(check_dir, f"{NAME}_{act}_{int(t * 1000):04d}.png"), act, t, yaw=-60)
    return path


if __name__ == "__main__":
    md, pd = C.out_dirs()
    build(md, pd, os.environ.get("KR_CHECK_DIR"))
