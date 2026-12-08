"""등잔 진 잔재(성소 — 쓰러지면 잔불 웅덩이를 남긴다, 0344 · 모델 0348).

Meshy 몸 — 잿빛 라벤더의 쥐 같은 두 발 잔재(큰 귀 둘, 반쯤 감은 호박빛 눈 둘 glow_eyes, 흰 깃), 등에 진 키보다 높은 나무 틀
(순례 등잔 틀 — 두 기둥과 가로대)과 거기 매달린 등잔(올리브빛 갓 + 호박빛 불 glow_lamp), 틀을 감고 머리 위로 뻗은 보라 뿌리.
키 1.98m(틀 끝까지 — 몸은 귀 끝 1.48m, 잔재와 같다).
원본 `tools/art/sources/meshy/lampbearer_v1.glb`(그림 `tools/art/sources/ai/knellroot/lampbearer_v1_front.png` → Meshy 6 API,
CC BY 4.0) → `meshy_convert.py ... 1.9 1700 128`(틀 · 등잔 · 뿌리가 가늘어 정점이 많이 든다 — 900으로는 삼각형 530, 몸이 깨져 보였다. 되풀이꾼의 예산과 같다).

틀은 따로 부위 `frame_geo` + 불 `glow_lamp`(뼈 `frame`, 몸의 자식) — 몸과 자리가 겹쳐 색으로 고른다(나무 갈색 · 등잔 갓의 올리브 ·
보라 뿌리, 0132 꼬투리와 같은 꼴). 등잔은 머리 뒤 위의 공(`LAMP`, 반지름 `LAMP_R`) 안 — 그 안의 밝은 호박빛 면만 스스로 빛난다.
동작은 잔재의 표 그대로(`root_husk.acts` — idle · walk · attack · hurt, 뼈 이름이 같다): 틀은 몸을 따라 기운다.

    blender --background --python tools/art/blender/lampbearer.py
"""
import os
import sys

from mathutils import Matrix

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as C  # noqa: E402
import root_husk  # noqa: E402

NAME = "lampbearer"

MESHY_LOW = os.path.join(C.REPO, "tools", "art", "sources", "meshy", "lampbearer_v1_low.glb")
MESHY_PARTS = {"head_geo": "head", "body_geo": "body", "arm_l_geo": "arm_l", "arm_r_geo": "arm_r",
               "leg_l_geo": "leg_l", "leg_r_geo": "leg_r", "glow_eyes": "head",
               "frame_geo": "frame", "glow_lamp": "frame"}
SCALE = 1.04  # 줄인 것(틀 끝 1.9m)의 귀 끝이 1.42m — 잔재의 키(1.5m)에 맞춘다
# 치수(줄이기 전 자리, 앞 = -Y, 캐릭터 왼쪽 = +X) — 면 가운데를 정면 · 옆 · 위에서 찍은 점 그림(텍스처 색)에 0.1m 눈금을 그어 잰 것.
NECK_Z = 0.9  # 머리 아래 끝(흰 깃의 위)
HIP_Z = 0.3  # 다리 위 끝(가랑이)
SHOULDER = (0.26, 0.0, 0.66)
ARM_X = 0.27  # 이보다 바깥, 팔 높이 칸은 팔(몸통 옆면은 몸)
ARM_Z = (0.45, 0.78)
EYE = (0.15, 1.06)  # 눈 가운데(±x, z) — 앞면만
EYE_R = (0.09, 0.06)
LAMP = (0.0, 0.04, 1.46)  # 등잔 공의 가운데
LAMP_R = 0.21
FRAME_FRONT_Z = 1.25  # 갈색 면이라도 이보다 아래의 앞쪽(y < 0.05)은 얼굴 · 깃의 그늘이다
GREY_K = 0.6  # 잿빛 몸을 어둡게(다른 적과 같은 까닭 · 같은 값)
GREY_SAT = 0.3  # 잿빛 라벤더(채도 0.2 안팎)까지 — 나무 틀(같은 채도의 따뜻한 칸)은 `cool_only`가 뺀다

FRAME = []
GLOW = []


def _in_lamp(x, y, z):
    lx, ly, lz = LAMP
    return (x - lx) ** 2 + (y - ly) ** 2 + (z - lz) ** 2 <= LAMP_R ** 2


def _pick_faces():
    """(틀 · 등잔 · 뿌리의 면, 등잔 불의 면) — 색으로."""
    frame, glow = [], []
    for c, (h, s, v) in C.face_colors(MESHY_LOW):
        x, y, z = c
        warm = (h < 0.14 or h > 0.95) and s >= 0.1 and v >= 0.12
        olive = 0.14 <= h < 0.3 and s >= 0.1
        purple = 0.6 < h < 0.95 and s > 0.4
        if _in_lamp(x, y, z):
            if warm and s > 0.55 and v > 0.55:
                glow.append(c)
            elif warm or olive or v < 0.12:
                frame.append(c)
            continue
        if purple or olive:
            frame.append(c)
        elif warm and (y >= 0.05 or z >= FRAME_FRONT_Z):
            frame.append(c)
    return frame, glow


def classify(c):
    """면 가운데 자리(가져온 그대로 — 줄이기 전) → 부위."""
    x, y, z = c.x, c.y, c.z
    p = (x, y, z)
    if C.near_any(GLOW, p):
        return "glow_lamp"
    if C.near_any(FRAME, p):
        return "frame_geo"
    if z > NECK_Z:
        ex, ez = EYE
        rx, rz = EYE_R
        if y < -0.2 and ((abs(x) - ex) / rx) ** 2 + ((z - ez) / rz) ** 2 <= 1.0:
            return "glow_eyes"
        return "head_geo"
    side = "l" if x > 0 else "r"
    if abs(x) > ARM_X and ARM_Z[0] < z < ARM_Z[1]:
        return f"arm_{side}_geo"
    if z < HIP_Z:
        return f"leg_{side}_geo"
    return "body_geo"


def make():
    FRAME[:], GLOW[:] = _pick_faces()
    print(f"[lampbearer] frame faces {len(FRAME)}, lamp glow faces {len(GLOW)}")
    m = C.Model(NAME)
    s = SCALE

    def at(x, y, z):
        return (x * s, y * s, z * s)

    sx, sy, sz = SHOULDER
    m.bone("root", (0, 0, 0))
    m.bone("body", at(0, 0, HIP_Z), "root")
    m.bone("head", at(0, 0.0, NECK_Z), "body")
    m.bone("arm_l", at(sx, sy, sz), "body")
    m.bone("arm_r", at(-sx, sy, sz), "body")
    m.bone("leg_l", at(0.13, 0, HIP_Z), "root")
    m.bone("leg_r", at(-0.13, 0, HIP_Z), "root")
    m.bone("frame", at(0, 0.2, 0.75), "body")  # 등에 멘 자리(가로대)
    objs = m.external(MESHY_LOW, classify, MESHY_PARTS)
    for o in objs.values():
        o.data.transform(Matrix.Scale(s, 4))
    C.darken_grey(m.ext_img, GREY_K, GREY_SAT, cool_only=True)
    m.build()
    root_husk.acts(m)
    return m


PREVIEWS = [("idle", 0.0, ""), ("attack", 0.5, "_attack")]
CHECK = [("walk", 0.0), ("walk", 0.22), ("walk", 0.5), ("attack", 0.5), ("attack", 0.62), ("hurt", 0.05)]


def build(models_dir=C.MODELS_DIR, preview_dir=C.PREVIEW_DIR, check_dir=None):
    m = make()
    path = m.export(models_dir)
    for act, t, suffix in PREVIEWS:
        m.preview(os.path.join(preview_dir, f"{NAME}{suffix}.png"), act, t, yaw=-50)
    if check_dir:
        for act, t in CHECK:
            m.preview(os.path.join(check_dir, f"{NAME}_{act}_{int(t * 100):03d}.png"), act, t, yaw=-70)
        m.preview(os.path.join(check_dir, f"{NAME}_back.png"), "idle", 0.0, yaw=150)
    return path


if __name__ == "__main__":
    md, pd = C.out_dirs()
    build(md, pd, os.environ.get("KR_CHECK_DIR"))
