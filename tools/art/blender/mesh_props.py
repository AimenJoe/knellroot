"""받은 메시로 지은 소품 아홉(0394) — 회색 상자로 그리던 것들: 레일 수레 · 마른 우물의 테 · 수액 기둥(선 것 · 밑동 · 토막) ·
수문 손잡이 · 모인 실의 매듭 · 실벽 · 지름길을 막은 흙.

그림(`tools/art/sources/ai/knellroot/<이름>_v1_front.png`, 글은 `docs/art/gemini-prompts-0394.md`) → 저폴리 메시
(`sources/meshy/<이름>_v1.glb`) → `meshy_convert.py`(줄이지 않고 색만 굽는다) → 여기서 **게임의 치수**에 맞추고 부위를 가른다.
치수는 `tuning.rs`의 부딪힘에서 온다 — 받은 메시의 비례가 아니라 막는 크기가 먼저다.

    blender --background --python tools/art/blender/mesh_props.py [-- 이름 ...]
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as C  # noqa: E402

SRC = os.path.join(C.REPO, "tools", "art", "sources", "meshy")


def _low(name):
    return os.path.join(SRC, f"{name}_v1_low.glb")


def _move(objs, f):
    """부위 모두의 정점을 `f(Vector) -> (x, y, z)`로 옮긴다."""
    for o in objs.values():
        for v in o.data.vertices:
            v.co = f(v.co)
        o.data.update()
        # 고르지 않게 늘이면 접힌 곳의 정점 법선이 면과 어긋난다 — 그 면만 각지게(`common.import_split`과 같은 일).
        for poly in o.data.polygons:
            if poly.use_smooth and any(poly.normal.dot(o.data.vertices[i].normal) < 0.0 for i in poly.vertices):
                poly.use_smooth = False


def _box(objs):
    vs = [v.co for o in objs.values() for v in o.data.vertices]
    return [(min(v[a] for v in vs), max(v[a] for v in vs)) for a in range(3)]


EARTH = (1.0, 0.95, 0.82)  # 마른 흙 · 잿빛 나무의 빛깔(붉은 기 없이 — 붉은빛은 예고 전용)


def _tone(img, knee, k, keep=1.0, tint=EARTH):
    """받은 빛깔을 게임의 지역에 맞춘다: 밝기가 `knee`를 넘은 몫만 `k`배, 제 빛깔은 `keep`만 남기고 나머지는 `tint`로. 받은 것은 거의 다
    붉은 기(색상 17 ~ 22도)가 있어 따뜻한 지역의 빛 아래에서 녹처럼 붉어졌다. 받은 밝은 나무 빛깔은 게임의 빛 아래에서 1을 넘어 하얗게 잘린다
    (모델의 화소는 텍스처보다 밝아지지 않는다 — 0393) — 원본 파일은 그대로, 게임용 사본만."""
    import numpy as np
    px = np.array(img.pixels[:], dtype=np.float32).reshape(-1, 4)
    v = px[:, :3].max(axis=1)
    to = np.where(v > knee, knee + (v - knee) * k, v)
    own = px[:, :3] * (to / np.maximum(v, 1e-4))[:, None]
    px[:, :3] = own * keep + to[:, None] * np.array(tint, dtype=np.float32) * (1.0 - keep)
    img.pixels.foreach_set(px.ravel())
    img.update()


def _whole(name, node, fit, tone=None):
    """부위 하나짜리: 메시째 `fit`으로 맞춘다."""
    m = C.Model(name)
    objs = m.external(_low(name), lambda c: node, {node: None})
    _move(objs, fit(_box(objs)))
    if tone:
        _tone(m.ext_img, *tone)
    m.build()
    return m


# ---------------------------------------------------------------- 레일 수레(작업층 — `world::cart`)
CART_L, CART_W = 2.16, 1.98  # 막는 몸 = `CART_HALF_L` · `CART_BODY_W` × 0.9 × 2
CART_WHEEL_TOP = 0.495  # 받은 메시에서 바퀴의 꼭대기(m)
CART_TUB_K = 0.66  # 짐칸은 이만큼 낮춘다 — 탄 것의 머리와 어깨가 테 위로 보이게
CART_LOAD = (1.60, 1.42, 0.62)  # 짐의 크기
CART_LOAD_Z = 0.86


def rail_cart():
    """레일 방향 = X(게임이 돌린다). `cart_geo`(짐칸) · `load_geo`(돌 — 누가 탄 수레에서는 게임이 숨긴다) · 바퀴 둘씩 축째
    `axle_f`(+X) · `axle_b`: 게임이 간 길만큼 축 둘레로 굴린다."""
    m = C.Model("rail_cart")

    def part(c):
        # 바퀴와 축: 짐칸 옆면보다 바깥이고 바퀴 꼭대기보다 낮은 것. 축의 몸통은 짐칸 밑에 가려 짐칸과 같이 둔다.
        if abs(c.y) > 0.415 and c.z < CART_WHEEL_TOP and 0.12 < abs(c.x) < 0.70:
            return "axle_f_geo" if c.x > 0 else "axle_b_geo"
        # 짐칸의 안감은 뒤집힌 상자로 왔다 — 그 윗면이 짐칸을 덮개처럼 막고 있어 버린다(빈 수레의 속이 보이게).
        if c.z > 1.2 and abs(c.x) < 0.63 and abs(c.y) < 0.41:
            return "lid"
        return "cart_geo"

    objs = m.external(_low("rail_cart"), part, {"cart_geo": None, "axle_f_geo": "axle_f", "axle_b_geo": "axle_b"})
    (x0, x1), (y0, y1), _ = _box(objs)
    kx, ky = CART_L / (x1 - x0), CART_W / (y1 - y0)
    top = CART_WHEEL_TOP * kx

    def fit(v):
        z = v.z * kx
        return (v.x * kx, v.y * ky, z if z < top else top + (z - top) * CART_TUB_K)

    _move(objs, fit)
    for bone, geo in (("axle_f", "axle_f_geo"), ("axle_b", "axle_b_geo")):
        (a, b), _, (lo, hi) = _box({geo: objs[geo]})
        m.bone(bone, ((a + b) / 2, 0.0, (lo + hi) / 2))
    load = m.external(_low("cart_load"), lambda c: "load_geo", {"load_geo": None})
    b = _box(load)
    k = [CART_LOAD[a] / (b[a][1] - b[a][0]) for a in range(3)]
    mid = [(b[a][0] + b[a][1]) / 2 for a in range(2)]
    _move(load, lambda v: ((v.x - mid[0]) * k[0], (v.y - mid[1]) * k[1], CART_LOAD_Z + v.z * k[2]))
    m.build()
    return m


# ---------------------------------------------------------------- 마른 우물(목마른 뿌리 — `render/well.rs`)
WELL_R, WELL_H = 1.24, 0.92  # `tuning::WELL_R` 1.2 · `WELL_WALL_H` 0.9 — 돌의 겉이 막는 원에 닿는다


def well_ring():
    def fit(b):
        kx, ky, kz = 2 * WELL_R / (b[0][1] - b[0][0]), 2 * WELL_R / (b[1][1] - b[1][0]), WELL_H / b[2][1]
        mx, my = (b[0][0] + b[0][1]) / 2, (b[1][0] + b[1][1]) / 2
        return lambda v: ((v.x - mx) * kx, (v.y - my) * ky, v.z * kz)

    return _whole("well_ring", "ring_geo", fit, (0.5, 0.6, 0.35))


# ---------------------------------------------------------------- 수액 기둥(목마른 뿌리의 필드 보스 터 — `render/sap.rs`)
SAP_R = 0.70  # `tuning::SAP_PILLAR_R`
SAP_FOOT = 0.30  # 뿌리발은 막는 원 밖으로 이 몫만 나온다 — 곁에 선 몸이 발에 묻히지 않게
SAP_H = 3.2  # `tuning::SAP_PILLAR_H`
# 잿빛(명진 2026-12-26 "B 잿빛으로 바꿔 줘") — 사슴벌레의 갈색과 갈려 어두운 터에서 겹쳐도 기둥을 찾는다. 제 빛깔은 거의 버린다.
WOOD = (0.60, 0.60, 0.05, (0.88, 0.95, 1.0))


def _feet_in(v, k, r):
    d = math.hypot(v.x, v.y) * k
    if d < 1e-6:
        return 0.0, 0.0
    e = (d if d < r else r + (d - r) * SAP_FOOT) / (d / k)
    return v.x * e, v.y * e


def sap_pillar():
    return _whole("sap_pillar", "pillar_geo", lambda b: lambda v: (*_feet_in(v, 1.12, SAP_R), v.z * SAP_H / b[2][1]), WOOD)


def sap_stump():
    return _whole("sap_stump", "stump_geo", lambda b: lambda v: (*_feet_in(v, 1.9, SAP_R), v.z * 0.62 / b[2][1]), WOOD)


def sap_chunk():
    """토막 — 원점은 한가운데(턱에 물리고 바닥에 놓인다), 긴 쪽 = X."""
    def fit(b):
        mid = [(lo + hi) / 2 for lo, hi in b]
        return lambda v: tuple((v[a] - mid[a]) * 0.86 for a in range(3))

    return _whole("sap_chunk", "chunk_geo", fit, WOOD)


# ---------------------------------------------------------------- 수문 손잡이(목마른 뿌리 — `render/sluice.rs`)
SLUICE_BAR_Z = 1.0  # 받은 메시에서 가로대 · 고리의 밑


def sluice_handle():
    """`post_geo`(기둥 · 받침돌) + `glow_bar`(가로대와 쇠고리 — 스스로 빛나는 부위: 게임이 열림 · 곁에 섬에 따라 내리고 밝기와 빛깔을 준다)."""
    m = C.Model("sluice_handle")
    objs = m.external(_low("sluice_handle"), lambda c: "glow_bar" if c.z > SLUICE_BAR_Z + 0.02 or (c.z > 0.965 and abs(c.x) < 0.075 and abs(c.y) < 0.165) else "post_geo",
                      {"post_geo": None, "glow_bar": None})
    _move(objs, lambda v: (v.x * 0.92, v.y * 0.92, v.z * 1.0))
    m.build()
    return m


# ---------------------------------------------------------------- 모인 실의 매듭(빈 자리 — `render/props.rs` `seam_walls`)
def seam_knot():
    def fit(b):
        kx, kz = 0.95 / (b[0][1] - b[0][0]), 0.72 / b[2][1]
        return lambda v: (v.x * kx, v.y * kx, v.z * kz)

    return _whole("seam_knot", "knot_geo", fit)


ROPES = (4.0, 2.0, 4.5)  # 실벽 한 폭 한 단(m): 벽은 모두 폭 4 · 두께 2, 높이 8 ~ 10이라 게임이 두 단으로 쌓는다


def thread_wall():
    """원점은 발 가운데, 폭 = X · 두께 = Y. 실제 크기로 짓는다 — 작게 짓고 게임이 늘이면 외곽선도 같이 굵어진다."""
    def fit(b):
        k = [ROPES[a] / (b[a][1] - b[a][0]) for a in range(3)]
        mid = [(lo + hi) / 2 for lo, hi in b]
        return lambda v: ((v.x - mid[0]) * k[0], (v.y - mid[1]) * k[1], (v.z - b[2][0]) * k[2])

    return _whole("thread_wall", "rope_geo", fit, (0.62, 0.5, 0.6, (1.0, 0.97, 0.88)))


# ---------------------------------------------------------------- 지름길을 막은 흙(뿌리의 안쪽 — `StageRun::tunnel`)
DIRT = 4.4  # 한 무더기가 덮는 폭(두 칸 4m 남짓)
DIRT_H = 2.9


def dirt_fall():
    def fit(b):
        kx, ky, kz = DIRT / (b[0][1] - b[0][0]), DIRT / (b[1][1] - b[1][0]), DIRT_H / b[2][1]
        return lambda v: (v.x * kx, v.y * ky, v.z * kz)

    return _whole("dirt_fall", "dirt_geo", fit, (0.36, 0.5, 0.12, (1.0, 0.9, 0.76)))


PROPS = {f.__name__: f for f in (rail_cart, well_ring, sap_pillar, sap_stump, sap_chunk, sluice_handle, seam_knot, thread_wall, dirt_fall)}


def build(models_dir=C.MODELS_DIR, preview_dir=C.PREVIEW_DIR, only=None):
    out = []
    for name, make in PROPS.items():
        if only and name not in only:
            continue
        m = make()
        out.append(m.export(models_dir))
        m.preview(os.path.join(preview_dir, f"{name}.png"))
    return out


if __name__ == "__main__":
    argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    build(only=argv or None)
