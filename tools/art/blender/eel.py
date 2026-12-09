"""고인 물의 뱀장어(갱도의 필드 보스 — 규칙 0352, 설계 `docs/design/milestones/v0-11-newcomers.md` 7절).

Meshy로 받은 메시(그림 `tools/art/sources/ai/knellroot/eel_v1_front.png` → Meshy Image to 3D API, CC BY 4.0 —
`tools/art/sources/meshy/eel_v1.glb`)를 `meshy_convert.py ... eel_v1.glb eel_v1_low.glb 1.6 3000 256`으로 구운 것
(`eel_v1_low.glb` — 이미 삼각형 3,000이라 줄이지 않고 색만 굽는다)을 **부위로 잘라 다시 세운다**. 받은 메시는 머리를 든 채 몸을
바닥에 S자로 누인 한 덩어리라 그대로는 물에서 솟은 꼴이 아니다:

  * `head`  — 머리 + 놋쇠 고리 + 목. 목은 고리 밑이 0.15m뿐이라 아래로 늘인다(`NECK_STRETCH` — 물 밑에 숨는 쪽이 길어야 머리를
              물가로 내밀어도 잘린 단면이 물 위로 안 나온다). 눈은 `glow_eye`, 아래턱은 `jaw_geo`(뼈 `jaw` — 물 때 벌린다),
              입 안은 코드로 지은 어두운 덩어리(`mouth_geo` 입천장 · 목구멍, `tongue_geo` 혀 — 속이 빈 껍데기라 벌리면 뒤가 비친다).
  * `hump_a` · `hump_b` — 등의 굽이. 몸이 돌아 나가는 굽은 곳(위에서 보면 반원)의 앞 반쪽을 세우고(누운 반원 → 선 반원)
              거울로 이어 붙인 것 — 양 끝이 수면 밑으로 들어간다. `hump_b`는 같은 꼴을 조금 줄여 돌려 놓았다.
              등의 금(호박빛)은 원본에서는 몸 옆구리 아래에 있어 물에 잠긴다 → 그 면들만 떼어 앞 굽이의 등마루에 감아 붙인다(`glow_crack`).
  * `tail`  — 납작한 꼬리 끝 + 보라 뿌리. 길이로 늘여 긴 채찍으로(꼬리 쓸기의 반지름 `EEL_TAIL_R` 4.4m에 닿게). 쉬는 자세에서는
              끝만 물 위로 비스듬히 나오고 나머지는 물 밑에 있다. 뼈의 자리는 물 밑 깊이(머리 뒤 아래) — 쓸 때 이 뼈를 머리
              자리로 들어 올려 눕히고 세로축으로 돌리면 꼬리 끝이 머리 둘레 4.4m 원을 그린다.

원점 = 머리 가운데 바로 아래의 수면(z 0 = 수면 = 뭍의 바닥). 앞 = -Y(물가 쪽), 몸은 +Y로 뻗는다(코끝 -1.15 … 꼬리 끝 +5.3, 6.5m쯤).
머리는 종의 맞는 원통(반지름 0.9 · 높이 1.7 — `species::EEL`)에 맞춘다: 너비 1.5m · 수면 위 1.76m, 목은 원점 뒤 0.46m에서 물로 들어간다.
한 파일에 다 넣었다 — 부위마다 뼈(= 노드)가 따로라 렌더가 크기 0으로 숨길 수 있고(다른 여러 부위 모델과 같은 길), 동작 하나가
머리 · 굽이 · 꼬리를 같이 움직인다(파일을 나누면 그 박자를 렌더가 맞춰야 한다).

동작(길이는 아래 상수 = `check_glb.py`의 `EXPECT`):
  idle(돌기) 솟은 채 느린 흔들림 · walk(돌기) 낮게 떠 헤엄 · wake / rise 잠김 → 솟음 · sink 솟음 → 잠김 ·
  slam = 물기(잠김에서 솟아 뒤로 젖힘 `SLAM_PEAK` → 앞으로 내리꽂음 `SLAM_HIT` → 낮은 자세) ·
  attack = 꼬리 쓸기(머리를 낮추고 꼬리를 들어 `ATTACK_PEAK` → 앞을 지나는 틱 `ATTACK_HIT` → 한 바퀴) ·
  plant = 물 뿜기(낮은 자세 → 머금고 젖힘 `PLANT_PEAK` → 뱉음 `PLANT_HIT` → 낮은 자세 — 세 번 이어도 머금는 것으로 읽힌다) ·
  recover 낮은 자세 → 솟음 → 끝에 잠김 · hurt 30% = 물가에 얹힌 머리(휘청이 이 칸을 든다) → 끝 = 쓰러져 잠김.

    blender --background --python tools/art/blender/eel.py
"""
import math
import os
import sys

import bmesh
import bpy
from mathutils import Matrix, Vector

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as C  # noqa: E402

NAME = "eel"
LOW = os.path.join(C.REPO, "tools", "art", "sources", "meshy", "eel_v1_low.glb")
PARTS = {"head_geo": "head", "glow_eye": "head", "jaw_geo": "jaw", "hump_a_geo": "hump_a", "glow_crack": "hump_a",
         "tail_geo": "tail"}

# --- 동작의 길이(초)와 치는 열쇠 — `check_glb.py`의 `EXPECT`, `src/render/actors.rs`의 `STRIKE_KEYS`와 같아야 한다.
IDLE, WALK, WAKE, RISE, SINK = 3.2, 1.6, 1.4, 0.6, 0.6
SLAM, SLAM_PEAK, SLAM_HIT = 1.6, 0.9, 1.0
ATTACK, ATTACK_PEAK, ATTACK_HIT = 1.9, 0.9, 1.0
PLANT, PLANT_PEAK, PLANT_HIT = 1.0, 0.45, 0.6
RECOVER, HURT = 1.2, 1.0
HURT_BEACHED = 0.3  # 휘청이 드는 칸(동작의 30% — `enemy_anim`의 Stagger)

# --- 받은 메시의 치수(`eel_v1_low.glb` 그대로 — 키 1.6m, 앞 = -Y. 면 가운데를 위 · 옆 · 앞에서 찍은 점 그림과 칸마다의 범위 표로 잰 것).
# 머리: z 0.9~1.6(너비 ±0.43, 앞뒤 -0.58~0.57), 그 밑에 고리 z 0.70~0.88, 목은 z 0.55~0.70만 깨끗한 관(가운데 y 0.37, 지름 0.5).
NECK_CUT = 0.56  # 이보다 위 · HEAD_BACK보다 앞 · HEAD_SIDE보다 왼쪽 = 머리 부위
HEAD_BACK = 0.85
HEAD_SIDE = 0.58
RING_Z = 0.70  # 고리의 밑 — 이 아래의 목을 늘인다
NECK_STRETCH = 5.0
HEAD_Y0 = 0.1  # 원점의 y(머리 가운데 0.0과 목 가운데 0.37 사이 — 맞는 원통이 머리를 덮게 머리 쪽으로)
HEAD_K = 1.7  # 머리의 배율: 너비 0.87 → 1.5m, 수면 위 키 1.76m(방랑자 1.8m만 한 머리)
RING_OVER = 0.2  # 고리 밑이 수면 위로 나온 높이(m)
NECK_PIVOT = (0.0, (0.37 - HEAD_Y0) * HEAD_K, -0.3)  # 뼈 `head` — 수면 바로 밑의 목 한가운데
EYE_Y, EYE_Z = -0.35, (1.1, 1.36)  # 눈(호박빛 면): 앞면의 이 높이
# 아래턱: 입의 금 아래(앞쪽) — 금은 앞(y -0.58)에서 z MOUTH[0], 뒤(y JAW_BACK)에서 z MOUTH[1].
JAW_BACK = -0.02
MOUTH = (1.075, 1.0)
JAW_HINGE_S = (0.0, 0.0, 1.0)  # 받은 메시 자리의 턱 경첩(뼈 `jaw`)
# 입 안(모델 자리 — 닫힌 입에서는 머리 속에 숨는다): 입천장 · 목구멍(뼈 `head`) · 혀(뼈 `jaw`). 받은 머리는 속이 빈 껍데기라
# 턱을 벌리면 뒤가 비치고, 아래턱은 위에서 보면 안쪽 면이라 그려지지 않는다 — 어두운 덩어리 셋이 그 틈을 막는다.
PALATE = ((0.0, -0.56, 0.84), (0.6, 0.72, 0.1))
THROAT = ((0.0, -0.14, 0.72), (0.6, 0.2, 0.34))
TONGUE = ((0.0, -0.6, 0.735), (0.56, 0.7, 0.08))
# 등의 굽이: 몸이 도는 곳의 겉 반원 — 꼭대기 (x 0.6, y 1.94), 왼 다리는 x -0.1~0.35로 내려간다. 관의 두께 0.32(반원 지름 쪽) × 0.42(옆).
HUMP_CUT = 1.1  # 이보다 뒤(y) · 꼭대기보다 왼쪽(x)이 굽이의 반쪽 — 수면(`HUMP_WATER`) 밑으로 0.15(게임에서 0.17m)만 남긴다(정점 예산)
CROWN_X = 0.6
CROWN_LAP = 0.14  # 꼭대기를 이만큼 넘는 면까지 가져와 거울 면에서 반듯하게 끊는다(`_trim_to_plane`)
CROWN_Y = 1.94
HUMP_WATER = 1.25  # 굽이의 수면(받은 메시의 y) — 솟은 높이 0.69, 반 너비 0.70
HUMP_ZC = 0.47
HUMP_RR, HUMP_RL = 0.16, 0.21  # 꼭대기에서 관의 반지름(반원 지름 쪽 · 옆)
HUMP_A_K, HUMP_B_K = 1.15, 0.95  # 굽이의 배율(앞 굽이 너비 1.6m · 높이 0.8m, 뒤 굽이는 조금 작게)
HUMP_A_Y, HUMP_B_Y = 1.75, 3.15  # 굽이 가운데의 자리(머리 뒤로)
# 등의 금(호박빛): 왼 몸통의 안쪽 옆구리(x 0.27) — y 0.58~1.13, z 0.2~0.37.
CRACK_BOX = ((0.15, 0.4), (0.55, 1.2), (0.0, 0.45))
CRACK_AT = (0.276, 0.86, 0.29)  # 금의 한가운데(겉면 x · 길이 y · 둘레 z)
CRACK_LEAN = 0.14  # 그 겉면의 x가 y를 따라 기운 정도(몸통이 비스듬히 누웠다)
CRACK_ARC = -28.0  # 등마루에서 앞(-Y)으로 이만큼(도) 내려간 자리에 붙인다 — 물가에서 보인다
CRACK_LIFT = 0.012  # 굽이의 겉면에서 띄우는 두께
# 꼬리: 오른 몸통(x 0.8~1.2, y 0.65~1.6 — 납작하다: 너비 0.2 × 높이 0.35) + 보라 뿌리(y 0.3까지 — `TAIL_END` 너머는 끝 밖으로 삐죽 나온다).
TAIL_X = 0.6
TAIL_BASE = 1.4
TAIL_END = 0.4
TAIL_XC = (0.85, 0.7, 0.3125)  # 꼬리 가운데의 x = [0] + (y - [1]) × [2] — 살짝 굽은 것을 편다
TAIL_ZC = 0.25
TAIL_KT = 1.5  # 굵기의 배율
TAIL_LEN = 3.4  # 늘인 길이(m)
TAIL_R = 4.4  # 쓸기의 반지름(`tuning::EEL_TAIL_R`) = 뼈에서 꼬리 끝까지
TAIL_TIP = (5.3, 0.6)  # 쉬는 자세의 꼬리 끝 (y, z) — 물 위로 1.6m쯤 나온다
TAIL_SLOPE = 22.0  # 쉬는 자세에서 물 밖으로 나오는 기울기(도)
SWEEP_SLOPE = 8.5  # 쓸 때의 기울기 — 안쪽 끝(머리에서 1m)이 수면 바로 밑, 끝이 0.45m
SWEEP_TIP_Z = 0.45
GREY_K = 0.8  # 잿빛 라벤더 몸을 어둡게(다른 적과 같은 까닭 — 그대로면 어두운 갱도에서 혼자 환하다). 고리 · 눈 · 금 · 뿌리는 그대로
GREY_SAT = 0.42
SHADE_FLOOR = 0.5  # 몸의 칸은 이보다 어둡지 않게(받은 텍스처의 밝기 — 어둡게 누르기 전)
SHADE_HUE = (0.80, 0.78, 1.0)  # 그때의 빛깔(몸의 라벤더, 가장 센 값 1)

EYES, CRACK, ROOTS = [], [], []


def _pick_faces():
    eyes, crack, roots = [], [], []
    (cx0, cx1), (cy0, cy1), (cz0, cz1) = CRACK_BOX
    for (x, y, z), (h, s, v) in C.face_colors(LOW):
        warm = h < 0.12 or h > 0.95
        if y < EYE_Y and EYE_Z[0] < z < EYE_Z[1] and warm and s > 0.35 and v > 0.55:
            eyes.append((x, y, z))
        elif cx0 < x < cx1 and cy0 < y < cy1 and cz0 < z < cz1 and warm and s > 0.4:
            crack.append((x, y, z))
        elif 0.7 < h < 0.85 and s > 0.45 and v < 0.5 and z < 0.35 and x > 0.5:
            roots.append((x, y, z))
    return eyes, crack, roots


def _mouth_z(y):
    k = max(0.0, min(1.0, (y + 0.58) / (JAW_BACK + 0.58)))
    return MOUTH[0] + (MOUTH[1] - MOUTH[0]) * k


def classify(c):
    """받은 메시의 면 가운데 자리 → 부위(None = 버린다: 목과 굽이 사이의 누운 몸통 · 굽이의 뒤 반쪽)."""
    x, y, z = c.x, c.y, c.z
    p = (x, y, z)
    if C.near_any(EYES, p):
        return "glow_eye"
    if C.near_any(CRACK, p):
        return "glow_crack"
    if C.near_any(ROOTS, p):
        return "tail_geo"
    if z > NECK_CUT and y < HEAD_BACK and x < HEAD_SIDE:
        if y < JAW_BACK and 0.86 < z < _mouth_z(y) and abs(x) < 0.3:
            return "jaw_geo"
        return "head_geo"
    if x > TAIL_X and y < TAIL_BASE and z < 0.62:
        return "tail_geo"
    if y > HUMP_CUT and x < CROWN_X + CROWN_LAP:
        return "hump_a_geo"
    return None


# --- 받은 메시의 자리 → 모델의 자리(부위마다)
def _head_at(x, y, z):
    if z < RING_Z:
        z = RING_Z - (RING_Z - z) * NECK_STRETCH
    water = RING_Z - RING_OVER / HEAD_K
    return (x * HEAD_K, (y - HEAD_Y0) * HEAD_K, (z - water) * HEAD_K)


def _hump_at(x, y, z):
    """굽이의 반쪽(굽이 가운데가 원점, 배율 1): 누운 반원을 세운다 — 받은 x → 몸의 길이(Y), y → 높이(Z), z → 옆(X)."""
    return (z - HUMP_ZC, x - CROWN_X, y - HUMP_WATER)


def _crack_at(x, y, z):
    """금의 면을 굽이의 겉면에 감는다(굽이 가운데가 원점, 배율 1): 길이 → 반원의 둘레, 둘레 → 관의 둘레, 겉면에서의 높이는 그대로."""
    u, w = y - CRACK_AT[1], z - CRACK_AT[2]
    n = x - (CRACK_AT[0] + u * CRACK_LEAN)
    top = CROWN_Y - HUMP_WATER
    th = math.radians(CRACK_ARC) - u / top  # 길이를 뒤집어야 면이 밖을 본다(거울상이 아니게)
    be = w / HUMP_RL
    out = (HUMP_RR + n + CRACK_LIFT) * math.cos(be)
    rc = top - HUMP_RR
    return ((0.5 - HUMP_ZC) + HUMP_RL * math.sin(be), (rc + out) * math.sin(th), (rc + out) * math.cos(th))


def _tail_axes():
    a = math.radians(TAIL_SLOPE)
    d = Vector((0.0, math.cos(a), math.sin(a)))
    n = Vector((0.0, -math.sin(a), math.cos(a)))
    tip = Vector((0.0, TAIL_TIP[0], TAIL_TIP[1]))
    return tip, d, n


def _tail_at(x, y, z):
    tip, d, n = _tail_axes()
    s = (TAIL_BASE - y) * TAIL_LEN / (TAIL_BASE - TAIL_END)
    lat = -(x - (TAIL_XC[0] + (y - TAIL_XC[1]) * TAIL_XC[2])) * TAIL_KT
    p = tip - d * (TAIL_LEN - s) + n * ((z - TAIL_ZC) * TAIL_KT)
    return (lat, p.y, p.z)


def tail_pivot():
    tip, d, _ = _tail_axes()
    return tip - d * TAIL_R


def _remap(o, fn):
    for v in o.data.vertices:
        v.co = Vector(fn(*v.co))
    o.data.update()


def _trim_to_plane(o):
    """굽이의 반쪽을 거울 면(Y 0)에서 반듯하게 끊는다: 면을 넘은 정점은 면 위로 당기고, 그래서 납작해진 면(세 정점이 다 면 위)은 지운다 —
    거울상과 틈 없이 · 겹침 없이 만난다."""
    bm = bmesh.new()
    bm.from_mesh(o.data)
    for v in bm.verts:
        if v.co.y > 0.0:
            v.co.y = 0.0
    flat = [f for f in bm.faces if all(v.co.y >= -1e-6 for v in f.verts)]
    bmesh.ops.delete(bm, geom=flat, context="FACES")
    bmesh.ops.delete(bm, geom=[v for v in bm.verts if not v.link_faces], context="VERTS")
    bm.to_mesh(o.data)
    bm.free()
    o.data.update()


def _mirror_join(o, flip_y=True):
    """반쪽(-Y 쪽)에 거울상(+Y 쪽)을 이어 붙인다 — 거울상은 면이 뒤집히므로 다시 뒤집는다.
    `flip_y`가 거짓이면 제자리에서 뒤집은 사본만 붙인다(양면 — 금의 면은 갈라진 틈이라 방향이 제각각이다)."""
    me = o.data
    other = me.copy()
    if flip_y:
        other.transform(Matrix.Diagonal((1.0, -1.0, 1.0, 1.0)))
    other.flip_normals()
    bm = bmesh.new()
    bm.from_mesh(me)
    bm.from_mesh(other)
    bm.to_mesh(me)
    bm.free()
    bpy.data.meshes.remove(other)
    me.update()


def _dup(m, src, name, bone):
    """같은 메시의 부위를 하나 더(둘째 굽이) — 바깥 메시의 부위 목록에 넣어 텍스처 합치기 · 뼈 붙이기를 같이 탄다."""
    o = bpy.data.objects.new(name, src.data.copy())
    bpy.context.scene.collection.objects.link(o)
    m.ext.append((name, bone, o))
    return o


def _light_crack(img):
    """금의 칸(짙은 녹빛 — 채도 높고 어두운 따뜻한 칸)을 호박빛으로 밝힌다. 받은 색 그대로는 빛나는 금이 아니라 어두운 줄이다
    (`glow_*`는 제 색을 그대로 내므로). 원본 파일은 그대로, 게임용 사본만. 고리(채도 0.47 밑) · 눈(밝다) · 뿌리(파랑이 세다)는 안 걸린다."""
    import numpy as np
    px = np.array(img.pixels[:], dtype=np.float32).reshape(-1, 4)
    rgb = px[:, :3]
    mx, mn = rgb.max(axis=1), rgb.min(axis=1)
    sat = np.where(mx > 1e-4, (mx - mn) / np.maximum(mx, 1e-4), 0.0)
    pick = (sat > 0.5) & (mx < 0.6) & (rgb[:, 0] > rgb[:, 2] * 1.6)
    amber = np.array(C.hexrgb(C.PAL["amber"]), dtype=np.float32)
    ember = np.array(C.hexrgb(C.PAL["ember"]), dtype=np.float32)
    k = np.clip((mx[pick] - 0.28) / 0.22, 0.0, 1.0)[:, None]
    rgb[pick] = amber * (1.0 - k) + ember * k
    px[:, :3] = rgb
    img.pixels.foreach_set(px.ravel())
    img.update()


def _lift_shade(img):
    """구운 그늘(몸의 밑면 — 누운 몸의 배가 거의 검다)을 걷는다: 굽이는 누운 몸을 세운 것이라 그 배가 옆구리로 온다.
    차가운 칸(몸)의 밝기를 `SHADE_FLOOR` 밑으로 두지 않는다 — 빛깔은 그대로. 뿌리(채도 높은 보라) · 따뜻한 칸은 그대로."""
    import numpy as np
    px = np.array(img.pixels[:], dtype=np.float32).reshape(-1, 4)
    rgb = px[:, :3]
    mx, mn = rgb.max(axis=1), rgb.min(axis=1)
    sat = np.where(mx > 1e-4, (mx - mn) / np.maximum(mx, 1e-4), 0.0)
    pick = (mx < SHADE_FLOOR) & (sat < 0.45) & (rgb[:, 2] >= rgb[:, 0])
    body = np.array(SHADE_HUE, dtype=np.float32)
    k = (mx[pick] / SHADE_FLOOR)[:, None]
    rgb[pick] = body * (SHADE_FLOOR * (0.82 + 0.18 * k))
    px[:, :3] = rgb
    img.pixels.foreach_set(px.ravel())
    img.update()


def make():
    eyes, crack, roots = _pick_faces()
    EYES[:], CRACK[:], ROOTS[:] = eyes, crack, roots
    print(f"[eel] eye faces {len(EYES)}, crack faces {len(CRACK)}, root faces {len(ROOTS)}")
    m = C.Model(NAME)
    piv = tail_pivot()
    m.bone("root", (0, 0, 0))
    m.bone("head", NECK_PIVOT, "root")
    m.bone("jaw", _head_at(*JAW_HINGE_S), "head")
    m.bone("hump_a", (0, HUMP_A_Y, 0), "root")
    m.bone("hump_b", (0, HUMP_B_Y, 0), "root")
    m.bone("tail", tuple(piv), "root")
    # 입 안(턱을 벌리면 머리 속이 빈 껍데기라 뒤가 비친다): 입의 금 뒤에 어두운 덩어리 하나.
    g = m.geo("mouth_geo", "head")
    g.blob(*PALATE, "droot", r=0.6, n=1)
    g.blob(*THROAT, "droot", r=0.6, n=1)
    m.geo("tongue_geo", "jaw").blob(*TONGUE, "root", r=0.7, n=2)
    objs = m.external(LOW, classify, PARTS)
    _light_crack(m.ext_img)
    _lift_shade(m.ext_img)
    C.darken_grey(m.ext_img, GREY_K, GREY_SAT, cool_only=True)
    for name in ("head_geo", "glow_eye", "jaw_geo"):
        if name in objs:
            _remap(objs[name], _head_at)
    _remap(objs["tail_geo"], _tail_at)
    hump = objs["hump_a_geo"]
    _remap(hump, _hump_at)
    _trim_to_plane(hump)
    _mirror_join(hump)
    hump_b = _dup(m, hump, "hump_b_geo", "hump_b")
    hump.data.transform(Matrix.Translation((0, HUMP_A_Y, 0)) @ Matrix.Scale(HUMP_A_K, 4))
    hump_b.data.transform(Matrix.Translation((0, HUMP_B_Y, 0)) @ Matrix.Rotation(math.pi, 4, "Z") @ Matrix.Scale(HUMP_B_K, 4))
    if "glow_crack" in objs:
        _remap(objs["glow_crack"], _crack_at)
        _mirror_join(objs["glow_crack"], flip_y=False)
        objs["glow_crack"].data.transform(Matrix.Translation((0, HUMP_A_Y, 0)) @ Matrix.Scale(HUMP_A_K, 4))
    m.build()
    acts(m)
    return m


# --- 자세의 조각(뼈 → 키). 머리의 'r' x: + = 앞(주둥이)이 내려간다, 'l' = (옆, 앞뒤(-가 앞), 높이) m.
HEAD_SUNK = {"l": (0, 0, -2.25)}  # 정수리까지 물 밑
HEAD_LOW = {"l": (0, 0, -0.85), "r": (-10, 0, 0)}  # 눈까지만 물 위(입은 물 밑) — 머금기 · 쓸기 · 쉼의 처음
HEAD_REAR = {"l": (0, 0.4, 0.25), "r": (-28, 0, 0)}  # 물기의 정점: 뒤로 젖혀 입을 벌린다
HEAD_BITE = {"l": (0, -1.3, -0.38), "r": (16, 0, 0)}  # 내리꽂은 머리: 턱이 물가 바닥에(코끝이 원점 앞 2.5m)
HEAD_BEACHED = {"l": (0, -0.9, -0.5), "r": (13, 7, 6)}  # 물가에 얹힌 머리(휘청): 턱을 바닥에 대고 살짝 기운다
HEAD_DOWN = {"l": (-1.15, -0.9, 0.12), "r": (10, 60, 12)}  # 쓰러짐: 물가에 옆으로 누운 머리
JAW_OPEN, JAW_SPIT, JAW_SLACK = {"r": (30, 0, 0)}, {"r": (22, 0, 0)}, {"r": (13, 0, 0)}
HUMP_SUNK = {"l": (0, 0, -1.15)}
TAIL_SUNK = {"l": (0, 0, -1.4)}


def _sweep(yaw):
    """꼬리 쓸기의 자세: 뼈를 머리 자리로 올리고 눕힌 뒤(`SWEEP_SLOPE`) 세로축으로 yaw도 — 0 = 뒤(+Y), 180 = 앞(물가)."""
    p = tail_pivot()
    rise = SWEEP_TIP_Z - TAIL_R * math.sin(math.radians(SWEEP_SLOPE)) - p.z
    return {"l": (0, -p.y, rise), "r": (SWEEP_SLOPE - TAIL_SLOPE, 0, yaw)}


def acts(m):
    sunk = {"head": HEAD_SUNK, "hump_a": HUMP_SUNK, "hump_b": HUMP_SUNK, "tail": TAIL_SUNK}
    up = {"head": {}, "jaw": {}, "hump_a": {}, "hump_b": {}, "tail": {}}
    m.action("idle", IDLE, [
        (0.0, {"head": {"r": (-2, 0, -4)}, "hump_a": {"l": (0, 0, 0.06)}, "hump_b": {"l": (0, 0, -0.08)}, "tail": {"r": (0, 0, -2)}}),
        (IDLE / 2, {"head": {"r": (3, 0, 4), "l": (0, 0, 0.06)}, "hump_a": {"l": (0, 0, -0.1)},
                    "hump_b": {"l": (0, 0, 0.08)}, "tail": {"r": (0, 0, 2)}}),
    ], loop=True)
    # 낮게 떠 헤엄: 눈만 내놓고, 굽이가 번갈아 오르내린다(잠겨 헤엄치는 동안은 게임이 몸을 그리지 않는다 — 그릴 때를 위해).
    m.action("walk", WALK, [
        (0.0, {"head": {"l": (0, 0, -0.75), "r": (-8, 0, -7)}, "hump_a": {"l": (0, 0, 0.05)}, "hump_b": {"l": (0, 0, -0.4)},
               "tail": {"r": (0, 0, 5)}}),
        (WALK / 2, {"head": {"l": (0, 0, -0.7), "r": (-6, 0, 7)}, "hump_a": {"l": (0, 0, -0.4)}, "hump_b": {"l": (0, 0, 0.05)},
                    "tail": {"r": (0, 0, -5)}}),
    ], loop=True)
    # 깨어남: 굽이가 먼저 뜨고 머리가 솟는다(0 = 다 잠김).
    m.action("wake", WAKE, [
        (0.0, sunk),
        (0.5, {"head": {"l": (0, 0, -1.7)}, "hump_a": {"l": (0, 0, -0.25)}, "hump_b": {"l": (0, 0, -0.5)}, "tail": {"l": (0, 0, -0.7)}}),
        (0.95, {"head": {"l": (0, 0, 0.16), "r": (-13, 0, 0)}, "hump_a": {"l": (0, 0, 0.08)}, "hump_b": {}, "tail": {}}),
        (WAKE, up),
    ])
    # 솟기 · 잠기기(짧게 — 2단계 전환 `rise`의 0 = 잠김 · 1 = 솟음도 이것).
    m.action("rise", RISE, [
        (0.0, sunk),
        (0.36, {"head": {"l": (0, 0, 0.14), "r": (-11, 0, 0)}, "hump_a": {"l": (0, 0, 0.06)}, "hump_b": {"l": (0, 0, -0.1)},
                "tail": {"l": (0, 0, -0.3)}}),
        (RISE, up),
    ])
    m.action("sink", SINK, [
        (0.0, up),
        (0.2, {"head": {"l": (0, 0.1, 0.05), "r": (-14, 0, 0)}, "hump_a": {"l": (0, 0, -0.2)}, "hump_b": {"l": (0, 0, -0.35)},
               "tail": {"l": (0, 0, -0.5)}}),
        (SINK, sunk),
    ])
    # 물기: 잠김 → 솟아 뒤로 젖히며 입을 벌린다(정점) → 앞으로 내리꽂으며 문다(맞는 틱) → 낮은 자세로 물러난다.
    m.action("slam", SLAM, [
        (0.0, sunk),
        (0.3, {"head": {"l": (0, 0.05, 0.05), "r": (-8, 0, 0)}, "jaw": {}, "hump_a": {}, "hump_b": {"l": (0, 0, -0.1)},
               "tail": {"l": (0, 0, -0.4)}}),
        (SLAM_PEAK, {"head": HEAD_REAR, "jaw": JAW_OPEN, "hump_a": {"l": (0, 0, -0.18)}, "hump_b": {"l": (0, 0, 0.06)}, "tail": {}}),
        (SLAM_HIT, {"head": HEAD_BITE, "jaw": {}, "hump_a": {"l": (0, -0.35, -0.3)}, "hump_b": {"l": (0, -0.2, -0.1)}}),
        (1.2, {"head": {"l": (0, -1.15, -0.42), "r": (13, 0, 0)}, "hump_a": {"l": (0, -0.3, -0.3)}, "hump_b": {"l": (0, -0.15, -0.1)}}),
        (SLAM, {"head": HEAD_LOW, "jaw": {}, "hump_a": {}, "hump_b": {}, "tail": {}}),
    ], linear=(SLAM_PEAK,))
    # 꼬리 쓸기: 머리를 낮추고 굽이를 가라앉힌 채 꼬리를 머리 곁으로 들어 올린다(정점 — 뒤 왼쪽에 겨눈다) → 머리 둘레를 한 바퀴
    # (맞는 틱에 물가 쪽 = 앞을 지난다) → 꼬리가 제자리로 가라앉고 굽이가 다시 뜬다.
    low_body = {"head": HEAD_LOW, "hump_a": HUMP_SUNK, "hump_b": HUMP_SUNK}
    m.action("attack", ATTACK, [
        (0.0, sunk),
        (0.35, {**low_body, "tail": {"l": (0, -0.5, -0.2), "r": (-6, 0, 25)}}),
        (ATTACK_PEAK, {**low_body, "tail": _sweep(75)}),
        (ATTACK_HIT, {**low_body, "tail": _sweep(180)}),
        (1.12, {**low_body, "tail": _sweep(265)}),
        (1.25, {**low_body, "tail": _sweep(345)}),
        (1.4, {**low_body, "tail": _sweep(360)}),
        (ATTACK, {"head": HEAD_LOW, "hump_a": {}, "hump_b": {}, "tail": {"r": (0, 0, 360)}}),
    ], linear=(ATTACK_PEAK, ATTACK_HIT, 1.12))
    # 물 뿜기: 낮은 자세(물을 머금는다) → 솟으며 뒤로 젖힌다(정점) → 고개를 내던지며 뱉는다(맞는 틱) → 다시 낮게.
    m.action("plant", PLANT, [
        (0.0, {"head": HEAD_LOW, "jaw": {}, "hump_a": {}, "hump_b": {}}),
        (PLANT_PEAK, {"head": {"l": (0, 0.2, 0.1), "r": (-24, 0, 0)}, "jaw": {}, "hump_a": {"l": (0, 0, -0.14)},
                      "hump_b": {"l": (0, 0, 0.06)}}),
        (PLANT_HIT, {"head": {"l": (0, -0.3, 0.0), "r": (7, 0, 0)}, "jaw": JAW_SPIT, "hump_a": {"l": (0, -0.1, 0.04)}}),
        (0.78, {"head": {"l": (0, -0.2, -0.2), "r": (3, 0, 0)}, "jaw": {"r": (8, 0, 0)}}),
        (PLANT, {"head": HEAD_LOW, "jaw": {}, "hump_a": {}, "hump_b": {}}),
    ], linear=(PLANT_PEAK,))
    # 쉼: 낮은 자세 → 솟아 버틴다(치는 때) → 끝에 잠긴다(그 뒤는 게임이 몸을 그리지 않는다).
    m.action("recover", RECOVER, [
        (0.0, {"head": HEAD_LOW}),
        (0.3, up),
        (0.85, {"head": {"r": (-4, 0, 0)}, "hump_a": {}, "hump_b": {}, "tail": {}}),
        (RECOVER, sunk),
    ])
    # 맞음 · 쓰러짐: 30%(`HURT_BEACHED`)가 물가에 얹힌 머리 — 휘청은 이 칸을 든다(받아친 물기 = 치는 때). 끝이 쓰러진 자세(물가에 누운 머리).
    beached = {"head": HEAD_BEACHED, "jaw": JAW_SLACK, "hump_a": {"l": (0, -0.3, -0.3)}, "hump_b": {"l": (0, -0.15, -0.42)},
               "tail": {"l": (0, 0, -0.25), "r": (0, 0, -5)}}
    m.action("hurt", HURT, [
        (0.0, up),
        (0.12, {"head": {"l": (0, 0.15, 0.2), "r": (-16, 0, 5)}, "jaw": {"r": (18, 0, 0)}}),
        (HURT_BEACHED, beached),
        (0.45, beached),
        (HURT, {"head": HEAD_DOWN, "jaw": {"r": (20, 0, 0)}, "hump_a": {"l": (0, -0.3, -0.62)}, "hump_b": {"l": (0, -0.15, -0.9)},
                "tail": {"l": (0, 0, -0.42), "r": (0, 0, -9)}}),
    ])


PREVIEWS = [("idle", 0.0, ""), ("hurt", HURT_BEACHED, "_beached"), ("slam", SLAM_PEAK, "_bite"), ("attack", ATTACK_HIT, "_sweep")]
DEBUG = [("d_head_front", (0, 0, 0.8), 2.6, 0, 5), ("d_head_under", (0, -0.3, 0.8), 2.2, -35, -25), ("d_head_side", (0, 0, 0.8), 2.6, -90, 0), ("d_head_34", (0, 0, 0.8), 2.6, -40, 20),
         ("d_hump_side", (0, 1.7, 0.3), 2.4, -90, 5), ("d_hump_34", (0, 1.7, 0.3), 2.4, -40, 30), ("d_hump_other", (0, 1.7, 0.3), 2.4, 110, 25),
         ("d_all_side", (0, 2.2, -0.2), 7.6, -90, 0), ("d_tail", (0, 4.5, 0.2), 3.0, -60, 30)]
CHECK = [("slam", 0.3), ("slam", SLAM_PEAK), ("slam", SLAM_HIT), ("attack", 0.35), ("attack", ATTACK_PEAK), ("attack", ATTACK_HIT),
         ("attack", 1.25), ("plant", 0.0), ("plant", PLANT_PEAK), ("plant", PLANT_HIT), ("hurt", HURT_BEACHED), ("hurt", HURT - 0.001),
         ("walk", 0.0), ("wake", 0.5), ("recover", 1.0)]


def build(models_dir=C.MODELS_DIR, preview_dir=C.PREVIEW_DIR, check_dir=None):
    m = make()
    path = m.export(models_dir)
    if check_dir:
        m.scene.display.shading.show_backface_culling = True  # 게임처럼 뒷면을 안 그린다(빈 껍데기의 틈이 보이게)
        for name, c, sc, yaw, elev in DEBUG:
            m.preview(os.path.join(check_dir, f"{NAME}_{name}.png"), "idle", 0.0, size=640, yaw=yaw, elev=elev, floor=False,
                      frame=(Vector(c), sc))
    m.scene.display.shading.show_backface_culling = False
    for act, t, suffix in PREVIEWS:
        m.preview(os.path.join(preview_dir, f"{NAME}{suffix}.png"), act, t, size=480, yaw=-55, elev=24)
    if check_dir:
        m.scene.display.shading.show_backface_culling = True
        for act, t in CHECK:
            m.preview(os.path.join(check_dir, f"{NAME}_{act}_{int(t * 100):03d}.png"), act, t, size=640, yaw=-62, elev=20,
                      frame=(Vector((0, 0.4, 0.5)), 6.4))
        for act, t, yaw, elev in (("slam", SLAM_PEAK, -20, 30), ("slam", SLAM_PEAK, -60, 10), ("plant", PLANT_HIT, -25, 30),
                                  ("hurt", HURT_BEACHED, -30, 35), ("hurt", HURT - 0.001, -30, 35), ("idle", 0.0, -30, 35)):
            m.preview(os.path.join(check_dir, f"{NAME}_m_{act}_{int(t * 100):03d}_{-yaw}.png"), act, t, size=640, yaw=yaw, elev=elev,
                      frame=(Vector((0, -0.6, 0.8)), 3.6))
        for name, yaw, elev in (("back", 150, 25), ("side", -90, 8), ("front", 0, 12), ("top", -90, 80)):
            m.preview(os.path.join(check_dir, f"{NAME}_{name}.png"), "idle", 0.0, size=640, yaw=yaw, elev=elev)
    return path


if __name__ == "__main__":
    md, pd = C.out_dirs()
    build(md, pd, os.environ.get("KR_CHECK_DIR"))
