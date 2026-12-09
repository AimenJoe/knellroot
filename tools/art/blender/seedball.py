"""씨앗 공(씨앗 굴리기가 굴리는 것, 0351 — 몸은 `seedroller.py`).

Meshy 공 — 밀짚빛 마른 씨앗, 꼭지에서 밑으로 내려오는 골 여섯(굴러가는 것이 이 골로 읽힌다), 밑동의 잿빛 흙 얼룩.
**반지름 1.1m(`tuning::SEED_BALL_R`), 원점 = 공의 한가운데** — 렌더가 굴러간 거리만큼 가운데 둘레로 돌린다. 뼈 · 동작 없음(소품 꼴).
노드 둘: `ball_geo`(공) · `crack_geo`(겉에 얹는 금 세 줄 — 공의 체력이 닳았을 때만 보이라고 따로 뗐다, 숨기면 성한 공).
원본 `tools/art/sources/meshy/seedball_v1.glb`(Gemini 그림 `ai/knellroot/seedball_v1_front.png` → Meshy v2, CC BY 4.0)
→ `meshy_convert.py ... 2.2 700 256`(삼각형 628 — 받은 그대로, 줄이지 않았다 0350).

    blender --background --python tools/art/blender/seedball.py
"""
import math
import os
import random
import sys

from mathutils import Matrix, Vector

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as C  # noqa: E402

NAME = "seedball"

MESHY_LOW = os.path.join(C.REPO, "tools", "art", "sources", "meshy", "seedball_v1_low.glb")
R = 1.1  # = tuning::SEED_BALL_R
# 받은 공은 조금 길쭉하다(정점 상자의 반: 가로 1.08 · 세로 1.10, 가운데 높이 1.10) → 상자의 가운데를 원점으로 내리고 축마다 반지름에
# 맞춘다(`_fit` — 수는 메시에서 잰다). 정점은 반지름 1.03~1.11에 놓인다(각진 공 — 골이 패어 있다).
# 빛깔(게임용 사본만 — 원본 파일은 그대로): Meshy가 구운 색은 그림보다 주황에 붉다(빛깔 29° · 채도 0.55 · 밝기 0.71,
# 그림은 36° · 0.36 · 0.87) → 그림의 밀짚빛 쪽으로 채도를 덜고 조금 밝힌다. 잿빛 흙 얼룩(채도 < 0.2)은 그대로.
SAT_K = 0.78
VAL_K = 1.22
HUE_ADD = 0.008
# 금: 마디마다 공의 겉(가운데에서 쏜 줄이 닿는 자리)에서 이만큼 위에 얹는다.
CRACK_LIFT = 0.02
CRACK_SEED = 351


def _straw(img):
    import colorsys

    import numpy as np
    px = np.array(img.pixels[:], dtype=np.float32).reshape(-1, 4)
    for i in range(len(px)):
        r, g, b = px[i, :3]
        h, s, v = colorsys.rgb_to_hsv(float(r), float(g), float(b))
        if s < 0.2 or v < 0.05:
            continue
        px[i, :3] = colorsys.hsv_to_rgb((h + HUE_ADD) % 1.0, s * SAT_K, min(1.0, v * VAL_K))
    img.pixels.foreach_set(px.ravel())
    img.update()


def _fit(me):
    """상자의 가운데 → 원점, 축마다 반 길이 → `R`."""
    lo = [min(v.co[a] for v in me.vertices) for a in range(3)]
    hi = [max(v.co[a] for v in me.vertices) for a in range(3)]
    mid = [(lo[a] + hi[a]) / 2 for a in range(3)]
    me.transform(Matrix.Diagonal([2 * R / (hi[a] - lo[a]) for a in range(3)] + [1.0]) @ Matrix.Translation([-a for a in mid]))


def _cracks(g, me):
    """금 세 줄: 공 둘레에 고루(경도 120°씩), 위도를 오르내리며 꺾이는 굵은 줄 하나 + 곁가지 하나. 같은 씨앗 = 같은 금."""
    from mathutils.bvhtree import BVHTree
    skin = BVHTree.FromPolygons([v.co.copy() for v in me.vertices], [tuple(p.vertices) for p in me.polygons])

    def _on_ball(lon, lat):
        a, b = math.radians(lon), math.radians(lat)
        d = Vector((math.cos(b) * math.cos(a), math.cos(b) * math.sin(a), math.sin(b)))
        hit = skin.ray_cast(d * (R * 3), -d)[0]
        return d * ((hit.length if hit else R) + CRACK_LIFT)

    rng = random.Random(CRACK_SEED)
    for i in range(3):
        lon, lat = 30 + 120 * i + rng.uniform(-15, 15), rng.uniform(-25, 30)
        head = rng.uniform(40, 140)  # 뻗는 쪽(도 — 0 = 동쪽, 90 = 위)
        pts = [(lon, lat)]
        for _ in range(5):
            head += rng.uniform(-55, 55)
            step = rng.uniform(13, 20)
            lon += step * math.cos(math.radians(head)) / max(0.4, math.cos(math.radians(lat)))
            lat = max(-70, min(70, lat + step * math.sin(math.radians(head))))
            pts.append((lon, lat))
        g.limb([_on_ball(*p) for p in pts], [0.015, 0.055, 0.065, 0.055, 0.04, 0.0], "k_droot", sides=3)
        # 곁가지: 둘째 마디에서 옆으로.
        lon, lat = pts[2]
        side = head + rng.choice((-80, 80))
        twig = [(lon, lat)]
        for _ in range(2):
            side += rng.uniform(-30, 30)
            lon += 12 * math.cos(math.radians(side)) / max(0.4, math.cos(math.radians(lat)))
            lat = max(-75, min(75, lat + 12 * math.sin(math.radians(side))))
            twig.append((lon, lat))
        g.limb([_on_ball(*p) for p in twig], [0.045, 0.035, 0.0], "k_droot", sides=3)


def make():
    m = C.Model(NAME)
    objs = m.external(MESHY_LOW, lambda c: "ball_geo", {"ball_geo": None})
    _fit(objs["ball_geo"].data)
    _straw(m.ext_img)
    _cracks(m.geo("crack_geo"), objs["ball_geo"].data)
    m.build()
    return m


def build(models_dir=C.MODELS_DIR, preview_dir=C.PREVIEW_DIR, check_dir=None):
    m = make()
    path = m.export(models_dir)
    m.preview(os.path.join(preview_dir, f"{NAME}.png"), yaw=-35, elev=25, floor=False)
    if check_dir:
        for yaw, elev, tag in ((0, 0, "front"), (90, 0, "left"), (180, 0, "back"), (0, 89, "top"), (0, -89, "under")):
            m.preview(os.path.join(check_dir, f"{NAME}_view_{tag}.png"), yaw=yaw, elev=elev, size=400, floor=False)
        m.objects["crack_geo"].hide_render = True
        m.preview(os.path.join(check_dir, f"{NAME}_view_whole.png"), yaw=-35, elev=25, size=400, floor=False)
        vs = [o.matrix_world @ v.co for o in [m.objects["ball_geo"]] for v in o.data.vertices]
        rs = sorted(v.length for v in vs)
        lo = [min(v[a] for v in vs) for a in range(3)]
        hi = [max(v[a] for v in vs) for a in range(3)]
        print(f"[seedball] 반지름 {rs[0]:.3f}~{rs[-1]:.3f}(가운데 {rs[len(rs) // 2]:.3f}) 상자 {lo} ~ {hi}")
    return path


if __name__ == "__main__":
    md, pd = C.out_dirs()
    build(md, pd, os.environ.get("KR_CHECK_DIR"))
