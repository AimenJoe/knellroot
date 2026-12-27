"""천 쓴 것(떠난 마을 — 꿰맨 천을 뒤집어쓴 잔재, 0345 · 모델 0348).

몸은 잔재 그대로(`root_husk` — 같은 Meshy 몸 · 같은 부위 · 같은 뼈 · 같은 동작), 그 위에 천 하나를 씌운다. 천은 따로 받은 Meshy 메시
(종 모양의 조각보 — 분홍 · 노랑 · 민트 · 흰 조각을 굵은 실로 꿰맨 것, 앞에 호박빛 눈 둘, 위에 귀 둘)의 겉면만 쓴다:
원본 `tools/art/sources/meshy/shrouded_v1.glb`(그림 `tools/art/sources/ai/knellroot/shrouded_v1_front.png` → Meshy 6 API, CC BY 4.0)
→ `meshy_convert.py ... 1.6 800 128`. 그 메시의 천 밑 작은 몸 · 발 · 뿌리 · 천의 안쪽 바닥은 버린다(몸은 잔재가 맡는다).

천은 부위 `veil_geo` + 눈 `glow_veil`(뼈 `veil`, 몸의 자식) — 자세가 깨져 벗겨지면 게임이 숨긴다(`Enemy::unveiled`, 0345). 숨기면 남는 것은
보통 잔재다(규칙 그대로: 그 뒤로는 보통 잔재).
그림이 규칙을 말하게(0345): 천은 **앞**을 막는다(140°) → 천의 뒤쪽 아랫단을 튼다(`OPEN_*` — 머리를 덮은 위쪽은 온전히 두고, 그 아래는
앞 `OPEN_HALF`° 밖을 걷어 낸다). 뒤에서 보면 잔재의 등이 드러난다 — 천이 없는 쪽이 드는 쪽이다.
머리의 뿌리 뿔과 귀는 `crown_geo`(뼈 `crown`, 머리의 자식)로 따로 둔다(0396) — 천보다 높고 넓어 고개를 숙일 때 14cm까지 뚫고 나온다.
천을 쓴 동안 게임이 숨기고 벗겨지면 보인다(깎거나 줄이면 벗겨진 뒤의 몸이 보통 잔재와 달라진다).
텍스처는 두 장(잔재 몸 · 천)을 한 장의 왼쪽 · 오른쪽 반으로 합친다(`common.merge_textures`의 `ext2`).

    blender --background --python tools/art/blender/shrouded.py
"""
import math
import os
import sys

from mathutils import Matrix

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as C  # noqa: E402
import root_husk  # noqa: E402

NAME = "shrouded"

VEIL_LOW = os.path.join(C.REPO, "tools", "art", "sources", "meshy", "shrouded_v1_low.glb")
VEIL_PARTS = {"veil_geo": "veil", "glow_veil": "veil"}
# 천 메시의 치수(가져온 그대로 — 키 1.6m, 앞 = -Y) — 면 가운데를 정면 · 옆 · 위에서 찍은 점 그림과 높이 칸마다의 반지름 표로 잰 것.
# 종의 겉 반지름 R(z): 아랫단(z 0.33~0.45) 0.66 → z 0.75에서 0.53 → 그 위로는 겉면뿐이다(안쪽 바닥은 z 0.4~0.7, 반지름이 겉보다 작다).
HEM_Z = 0.3  # 이보다 아래는 천 밑의 몸 · 발 · 뿌리(버린다)
SKIRT = ((0.45, 0.66), (0.75, 0.53))  # (z, 겉 반지름) 두 점 — 그 사이는 곧게
SKIRT_TOP = 0.78  # 이보다 위는 모두 겉면
INNER_GAP = 0.12  # 겉 반지름보다 이만큼 넘게 안쪽이면 천의 안쪽 바닥(버린다)
EYE_Z = (0.6, 0.9)  # 눈(호박빛 면)의 높이 — 앞면(y < EYE_Y)만
EYE_Y = -0.35
# 뒤를 트기: 앞에서 잰 각이 OPEN_HALF°를 넘는 면은 OPEN_TOP 아래에서 걷어 낸다(막는 각 140°의 반 70° + 여유 — 옆구리까지는 덮는다).
OPEN_HALF = 85.0
OPEN_TOP = 1.02
# 잔재 몸에 맞추기: 천의 아랫단(0.36)을 발 위(0.16)에, 꼭대기(1.59)를 뿌리 왕관 위(1.56)에 — 가로는 조금 줄인다(머리 0.38m는 덮는다).
FIT_Z0 = (0.36, 0.16)
FIT_KZ = 1.14
FIT_KXY = 0.95
VEIL_K = 0.62  # 천의 파스텔을 눌러 바랜 빛으로(그대로면 해 질 녘 마을에서 혼자 환하다 — 다른 적의 잿빛과 같은 까닭). 눈은 그대로
VEIL_SAT = 0.5

HORN_Z = 1.1  # 이보다 위의 보라 면 = 뿔(잔재 몸의 치수, 키 1.5m)
EAR = ((0.3, 0.98), (0.2, 1.12))  # |x| · z가 이보다 크면 귀(바깥 · 귀가 정수리에 붙은 자리)
CROWN_PARTS = {**root_husk.MESHY_PARTS, "crown_geo": "crown"}

EYES = []
HORNS = []


def _eye_faces():
    def pick(x, y, z, h, s, v):
        return y < EYE_Y and EYE_Z[0] < z < EYE_Z[1] and (h < 0.13 or h > 0.95) and s > 0.45
    return [c for c, hsv in C.face_colors(VEIL_LOW) if pick(*c, *hsv)]


def _outer_r(z):
    (z0, r0), (z1, r1) = SKIRT
    k = max(0.0, min(1.0, (z - z0) / (z1 - z0)))
    return r0 + (r1 - r0) * k


def classify_veil(c):
    """천 메시의 면 가운데 자리 → 부위(None = 버린다)."""
    x, y, z = c.x, c.y, c.z
    if C.near_any(EYES, (x, y, z)):
        return "glow_veil"
    if z < HEM_Z:
        return None
    if z < SKIRT_TOP and (x * x + y * y) ** 0.5 < _outer_r(z) - INNER_GAP:
        return None
    if z < OPEN_TOP and abs(math.degrees(math.atan2(x, -y))) > OPEN_HALF:
        return None
    return "veil_geo"


def _horn_faces():
    return [c for c, (h, s, v) in C.face_colors(root_husk.MESHY_LOW) if c[2] > HORN_Z and s > 0.4]


def classify_husk(c):
    """잔재 몸의 면 → 부위. 머리에서 뿔과 귀만 `crown_geo`로 가른다."""
    part = root_husk.classify(c)
    if part == "head_geo" and (any(abs(c.x) > x and c.z > z for x, z in EAR) or C.near_any(HORNS, (c.x, c.y, c.z))):
        return "crown_geo"
    return part


def make():
    EYES[:] = _eye_faces()
    HORNS[:] = _horn_faces()
    print(f"[shrouded] veil eye faces {len(EYES)}")
    m = C.Model(NAME)
    sx, sy, sz = root_husk.SHOULDER
    m.bone("root", (0, 0, 0))
    m.bone("body", (0, 0, root_husk.HIP_Z), "root")
    m.bone("head", (0, 0.0, root_husk.NECK_Z), "body")
    m.bone("crown", (0, 0.0, 1.1), "head")
    m.bone("arm_l", (sx, sy, sz), "body")
    m.bone("arm_r", (-sx, sy, sz), "body")
    m.bone("leg_l", (0.12, 0, root_husk.HIP_Z), "root")
    m.bone("leg_r", (-0.12, 0, root_husk.HIP_Z), "root")
    m.bone("veil", (0, 0, 0.9), "body")
    root_husk.external(m, classify_husk, CROWN_PARTS)
    objs = m.external(VEIL_LOW, classify_veil, VEIL_PARTS)
    fit = (Matrix.Translation((0, 0, FIT_Z0[1])) @ Matrix.Diagonal((FIT_KXY, FIT_KXY, FIT_KZ, 1.0))
           @ Matrix.Translation((0, 0, -FIT_Z0[0])))
    for o in objs.values():
        o.data.transform(fit)
    C.darken_grey(m.ext2_img, VEIL_K, VEIL_SAT)
    m.build()
    root_husk.acts(m)
    return m


PREVIEWS = [("idle", 0.0, ""), ("attack", 0.5, "_attack")]
CHECK = [("walk", 0.0), ("walk", 0.22), ("attack", 0.5), ("attack", 0.62), ("hurt", 0.05)]


def build(models_dir=C.MODELS_DIR, preview_dir=C.PREVIEW_DIR, check_dir=None):
    m = make()
    path = m.export(models_dir)
    for act, t, suffix in PREVIEWS:
        m.preview(os.path.join(preview_dir, f"{NAME}{suffix}.png"), act, t, yaw=-50)
    if check_dir:
        for act, t in CHECK:
            m.preview(os.path.join(check_dir, f"{NAME}_{act}_{int(t * 100):03d}.png"), act, t, yaw=-70)
        for name, yaw in (("back", 150), ("side", -95), ("front", 0)):
            m.preview(os.path.join(check_dir, f"{NAME}_{name}.png"), "idle", 0.0, yaw=yaw)
    return path


if __name__ == "__main__":
    md, pd = C.out_dirs()
    build(md, pd, os.environ.get("KR_CHECK_DIR"))
