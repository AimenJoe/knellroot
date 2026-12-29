"""먼지 잔재(목마른 뿌리의 잡몹 — 0390 6절).

잔재의 마른 사촌: 갈라진 진흙판이 된 몸, 부서진 귀 하나, 뿔 대신 마른 뿌리 밑동, 발밑으로 흘러내린 흙. 한쪽 눈만 불씨(`glow_eye`).
원본 `tools/art/sources/meshy/dust_husk_v1.glb`(그림 `tools/art/sources/ai/knellroot/dust_husk_v1_front.png` → Meshy API) →
`meshy_convert.py ... 1.5 1500 256`. 덩이째 부위로 나눈다(머리 · 귀 · 뿌리 / 몸 / 팔 둘 / 다리 둘).

뼈 이름과 동작은 잔재의 것 그대로다(`root_husk.acts`) — 같은 수 · 같은 박자로 치는 적이라 몸짓도 같아야 읽힌다.

    blender --background --python tools/art/blender/dust_husk.py
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as C  # noqa: E402
import hermit as H  # noqa: E402
import root_husk as R  # noqa: E402

NAME = "dust_husk"
MESHY_LOW = os.path.join(C.REPO, "tools", "art", "sources", "meshy", "dust_husk_v1_low.glb")
MESHY_PARTS = {"head_geo": "head", "glow_eye": "head", "body_geo": "body", "arm_l_geo": "arm_l", "arm_r_geo": "arm_r",
               "leg_l_geo": "leg_l", "leg_r_geo": "leg_r"}
# 치수(키 1.5 m, 앞 = -Y, 왼쪽 = +X): 머리 z 0.66…1.25, 몸 z 0.13…0.78, 팔 |x| 0.05…0.52 · z 0.25…0.67, 다리 z 0…0.37.
SHOULDER = (0.17, 0.0, 0.62)
HIP = (0.13, 0.0, 0.26)
NECK_Z = 0.68
EYE = (-0.14, 0.9)  # 불씨 눈(x, z) — 앞면만
EYE_R = (0.08, 0.1)
GREY_K = 1.0  # 원본 그대로 — 0.8은 목마른 뿌리의 그늘에서 바닥에 묻혔다(0401 3절). 1.35배는 게임 빛에서 하얗게 떴다
GREY_SAT = 0.4


def _build_lookup(path):
    tris = H._triangles(path)
    H.LOOKUP.clear()
    count = {}
    for isl in H._islands(tris):
        pts = [p for t in isl for p in tris[t]]
        top, low = max(p[2] for p in pts), min(p[2] for p in pts)
        cx = sum(p[0] for p in pts) / len(pts)
        side = "l" if cx > 0 else "r"
        if top < 0.45:
            part = f"leg_{side}_geo"
        elif low > 0.6:
            part = "head_geo"
        elif abs(cx) > 0.18:
            part = f"arm_{side}_geo"
        else:
            part = "body_geo"
        for t in isl:
            c = tuple(sum(p[a] for p in tris[t]) / 3 for a in range(3))
            p = part
            if part == "head_geo" and c[1] < -0.2 and ((c[0] - EYE[0]) / EYE_R[0]) ** 2 + ((c[2] - EYE[1]) / EYE_R[1]) ** 2 <= 1:
                p = "glow_eye"
            H.LOOKUP.setdefault(H._key(c), []).append((c, p))
            count[p] = count.get(p, 0) + 1
    return count


def make():
    print(f"[{NAME}] part tris", dict(sorted(_build_lookup(MESHY_LOW).items())))
    m = C.Model(NAME)
    m.bone("root", (0, 0, 0))
    m.bone("body", (0, 0, HIP[2]), "root")
    m.bone("head", (0, 0, NECK_Z), "body")
    for s, k in (("l", 1), ("r", -1)):
        m.bone(f"arm_{s}", (SHOULDER[0] * k, SHOULDER[1], SHOULDER[2]), "body")
    for s, k in (("l", 1), ("r", -1)):
        m.bone(f"leg_{s}", (HIP[0] * k, HIP[1], HIP[2]), "root")
    m.external(MESHY_LOW, H.classify, MESHY_PARTS)
    C.darken_grey(m.ext_img, GREY_K, GREY_SAT)
    m.build()
    R.acts(m)
    return m


PREVIEWS = [("idle", 0.0, ""), ("attack", 0.5, "_attack")]
CHECK = [("idle", 0.0), ("walk", 0.0), ("walk", 0.5), ("attack", 0.5), ("attack", 0.62), ("hurt", 0.05)]


def build(models_dir=C.MODELS_DIR, preview_dir=C.PREVIEW_DIR, check_dir=None):
    m = make()
    path = m.export(models_dir)
    for act, t, suffix in PREVIEWS:
        m.preview(os.path.join(preview_dir, f"{NAME}{suffix}.png"), act, t, yaw=-50)
    if check_dir:
        for act, t in CHECK:
            for yaw in (-50, 130):
                m.preview(os.path.join(check_dir, f"{NAME}_{act}_{int(t * 100):03d}_{yaw}.png"), act, t, yaw=yaw, elev=24)
    return path


if __name__ == "__main__":
    md, pd = C.out_dirs()
    build(md, pd, os.environ.get("KR_CHECK_DIR"))
