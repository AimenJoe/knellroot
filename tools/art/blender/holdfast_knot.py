"""바닥을 쥔 마디(놓지 못한 실의 마디 넷 — 0392 5절, 몸 0393).

Meshy 몸 — 굵은 실이 감긴 덩어리 하나와 거기서 나와 바닥을 쥔 굵은 손가락 셋(끝은 옅은 라벤더의 둥근 살). 얼굴 · 호박빛 없음. 키 1.2 m.
원본 `tools/art/sources/meshy/holdfast_knot_v1.glb`(나노바나나 그림 `tools/art/sources/ai/knellroot/holdfast_knot_v1_front.png` →
Meshy API v2 `meshy-t2` + `meshy-n1`, 삼각형 1,500) → `meshy_convert.py ... 1.0 2000 256`(줄이지 않고 통과).

**손가락 셋 = 마디의 칸 셋**(`HOLD_CELLS`): 칸이 하나 풀릴 때마다 손가락 하나가 바닥을 놓는다(`open_0 … open_2` — 그 손가락의 채널만,
렌더가 풀린 몫만큼 얹는다. 쥔 것 0387의 손가락과 같은 꼴). 셋이 다 풀리면 `release`로 덩어리가 가라앉아 놓인다.

덩이(13개)로 와서 덩이째 나눈다: 바닥에 닿는 큰 덩이 셋 = 손가락(`finger_0` 뒤 — 뿌리 쪽 · `finger_1` 앞 왼쪽 · `finger_2` 앞 오른쪽),
나머지(감긴 고리 셋 + 안쪽 덩이 일곱) = 덩어리 `lump`. 덩어리의 가운데를 원점으로 옮기고 `SCALE`배 키운다. 받은 빛깔이 몸
(`holdfast.glb`)보다 푸르고 밝아 텍스처를 몸의 보라 쪽으로 돌린다(`retint` — 손가락 끝의 옅은 살은 옅은 채로).

뼈: root(바닥) → lump(덩어리의 밑) → finger_0 · finger_1 · finger_2(덩어리에서 손가락이 나오는 자리). 캐릭터의 왼쪽 = +X, 앞 = -Y —
마디는 뿌리를 등지고 선다(`Enemy::grip_knot_at`의 `facing`): 뒤 손가락이 뿌리에서 오는 굵은 가닥과 한 줄이 된다.

동작(**어느 수인지는 걸음 5 · 6이 정한다** — 길이는 첫 값, 이름은 `enemy_anim`이 고르는 것에 맞췄다):
- idle 3.2↻ 쥔 채의 숨 · hurt 0.4(맞은 타 — 움찔)
- hook 1.6 당김(`Atk::Hook` — 예고 `HOLD_PULL_TELE` 1.0: 덩어리가 부풀며 손가락이 바닥을 더 파고든다, 정점 1.0 · 가닥이 뻗는 틱 1.1에
  앞으로 튕긴다, 뒤는 되돌아옴)
- open_0 … open_2 0.5(부분 — 손가락 하나가 바닥을 떠나 바깥으로 들린다)
- release 1.4 놓인 마디(다 펴진 뒤 덩어리가 가라앉아 눕는다 — 끝 자세에서 멈춘다)

    blender --background --python tools/art/blender/holdfast_knot.py
"""
import colorsys
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as C  # noqa: E402
import grasp as G  # noqa: E402  (자른 자리 메우기)
import hermit as H  # noqa: E402  (덩이 나누기 · GLB 삼각형 읽기를 같이 쓴다)

NAME = "holdfast_knot"
FINGERS = 3

MESHY_LOW = os.path.join(C.REPO, "tools", "art", "sources", "meshy", "holdfast_knot_v1_low.glb")
MESHY_PARTS = {"lump_geo": "lump", **{f"finger_{k}_geo": f"finger_{k}" for k in range(FINGERS)}}
LUMP = (0.0, -0.23)  # 원본에서 덩어리의 가운데(줄인 메시 — 높이 1.0 m) — 원점으로 옮긴다
SCALE = 1.2  # 받은 크기의 배(키 1.2 m — 손가락 끝이 가운데에서 1.1 m 안)
# 텍스처를 몸의 보라로: 빛깔(hue)을 이만큼 돌리고, 짙은 칸(밝기 < `TINT_SPLIT`)은 `TINT_DARK`배 · 밝은 줄무늬는 `TINT_LIGHT`배.
TINT_HUE = 0.06
TINT_SPLIT = 0.42
TINT_DARK, TINT_LIGHT = 1.4, 1.0  # 0393 끼울 자리: 몸과 같이 올렸다(예전 0.85 · 0.72 — 게임의 빛 아래 바닥에 묻혔다)
TINT_SAT = 0.65  # 채도의 몫(몸의 물 빼기와 맞춘다 — 예전 0.8)
PALE_SAT = 0.34  # 손가락 끝의 옅은 살(채도가 이보다 낮은 칸)은 건드리지 않는다
OPEN = 62.0  # 펴진 손가락이 들리는 각(도)
SINK = 0.22  # 놓인 덩어리가 가라앉는 깊이(m)

PIVOTS = {}  # 옮긴 뒤 재어 채운다
DIRS = {}  # 손가락이 뻗은 쪽(수평 단위 벡터)


def _build_lookup(path):
    tris = H._triangles(path)
    cols = C.face_colors(path)
    assert len(tris) == len(cols), (len(tris), len(cols))
    H.LOOKUP.clear()
    count = {}
    for isl in H._islands(tris):
        pts = [p for t in isl for p in tris[t]]
        lo = [min(p[a] for p in pts) for a in range(3)]
        mid = [sum(p[a] for p in pts) / len(pts) for a in range(3)]
        if len(isl) >= 200 and lo[2] < 0.05:
            dx, dy = mid[0] - LUMP[0], mid[1] - LUMP[1]
            # 뒤(+Y) = 0, 앞 왼쪽(+X) = 1, 앞 오른쪽(-X) = 2
            part = "finger_0_geo" if dy > abs(dx) else ("finger_1_geo" if dx > 0 else "finger_2_geo")
        else:
            part = "lump_geo"
        for t in isl:
            c = cols[t][0]
            H.LOOKUP.setdefault(H._key(c), []).append((c, part))
        count[part] = count.get(part, 0) + len(isl)
    return count


def _place(objs):
    from mathutils import Matrix, Vector
    move = Matrix.Scale(SCALE, 4) @ Matrix.Translation((-LUMP[0], -LUMP[1], 0.0))
    for o in objs.values():
        o.data.transform(move)
    vs = [v.co for v in objs["lump_geo"].data.vertices]
    PIVOTS["lump"] = (0.0, 0.0, round(min(v.z for v in vs), 3))
    for k in range(FINGERS):
        vs = sorted((v.co.copy() for v in objs[f"finger_{k}_geo"].data.vertices), key=lambda v: math.hypot(v.x, v.y))
        near = vs[:max(6, len(vs) // 8)]  # 덩어리에서 나오는 끝
        far = vs[-max(6, len(vs) // 8):]  # 바닥을 쥔 끝
        p = sum(near, Vector()) / len(near)
        q = sum(far, Vector()) / len(far)
        PIVOTS[f"finger_{k}"] = (round(p.x, 3), round(p.y, 3), round(p.z, 3))
        DIRS[k] = Vector((q.x - p.x, q.y - p.y, 0.0)).normalized()
        print(f"[holdfast_knot] finger_{k}: pivot {PIVOTS[f'finger_{k}']} tip ({q.x:.2f}, {q.y:.2f}, {q.z:.2f}) "
              f"bearing {math.degrees(math.atan2(DIRS[k].x, DIRS[k].y)) % 360:.0f} reach {math.hypot(vs[-1].x, vs[-1].y):.2f}")
    top = max(v.co.z for o in objs.values() for v in o.data.vertices)
    print(f"[holdfast_knot] height {top:.2f} lump pivot {PIVOTS['lump']}")


def retint(img):
    """바깥 텍스처를 몸의 보라로(원본 파일은 그대로, 게임용 사본만): 빛깔을 붉은 쪽으로 돌리고 누른다. 옅은 살(낮은 채도)은 그대로."""
    import numpy as np
    px = np.array(img.pixels[:], dtype=np.float32).reshape(-1, 4)
    out = px.copy()
    seen = {}
    for i, (r, g, b, _) in enumerate(px):
        key = (round(float(r), 3), round(float(g), 3), round(float(b), 3))
        if key not in seen:
            h, s, v = colorsys.rgb_to_hsv(*key)
            if s < PALE_SAT:
                seen[key] = key
            else:
                seen[key] = colorsys.hsv_to_rgb((h + TINT_HUE) % 1.0, s * TINT_SAT, min(1.0, v * (TINT_DARK if v < TINT_SPLIT else TINT_LIGHT)))
        out[i, :3] = seen[key]
    img.pixels.foreach_set(out.ravel())
    img.update()


def _tilt(deg, along):
    """`along`(수평 단위 벡터) 쪽 끝이 `deg`도 들리는(음수 = 숙는) 월드 오일러."""
    from mathutils import Matrix, Vector
    r = Matrix.Rotation(math.radians(-deg), 3, Vector((0.0, 0.0, 1.0)).cross(along))
    return tuple(round(math.degrees(a), 3) for a in r.to_euler("XYZ"))


def _acts(m):
    def fingers(deg):
        return {f"finger_{k}": {"r": _tilt(deg, DIRS[k])} for k in range(FINGERS)}

    def pose(s=1.0, lean=(0, 0, 0), up=0.0, dig=0.0):
        return {"lump": {"s": s, "r": lean, "l": (0.0, 0.0, up)}, **fingers(-dig)}

    still = pose()
    m.action("idle", 3.2, [(0.0, still), (1.6, pose(s=1.03, dig=1.5))], loop=True)
    m.action("hurt", 0.4, [(0.0, still), (0.08, pose(s=0.94, lean=(5, 0, 0), dig=-3.0)), (0.4, still)], linear=(0.0,))
    # 당김: 부풀며 더 파고들고(정점 1.0), 가닥이 뻗는 틱(1.1)에 앞으로 튕긴다.
    m.action("hook", 1.6, [(0.0, still), (1.0, pose(s=1.1, lean=(-7, 0, 0), up=0.04, dig=5.0)),
                           (1.1, pose(s=0.95, lean=(9, 0, 0), dig=2.0)), (1.6, still)], linear=(1.0,))
    for k in range(FINGERS):
        m.action(f"open_{k}", 0.5, [(0.0, {f"finger_{k}": {"r": _tilt(0.0, DIRS[k])}}),
                                    (0.15, {f"finger_{k}": {"r": _tilt(OPEN * 0.2, DIRS[k])}}),
                                    (0.5, {f"finger_{k}": {"r": _tilt(OPEN, DIRS[k])}})])
    # 놓인다: 다 편 채 덩어리가 가라앉는다(손가락은 덩어리를 따라 내려가 바깥으로 눕는다).
    m.action("release", 1.4, [(0.0, {"lump": {}, **fingers(OPEN)}), (0.35, {"lump": {"s": 1.04, "l": (0.0, 0.0, 0.04)}, **fingers(OPEN)}),
                              (1.4, {"lump": {"s": 0.96, "l": (0.0, 0.0, -SINK)}, **fingers(OPEN + 8.0)})])


def make():
    count = _build_lookup(MESHY_LOW)
    print("[holdfast_knot] part tris", dict(sorted(count.items())))
    m = C.Model(NAME)
    objs = m.external(MESHY_LOW, H.classify, MESHY_PARTS)
    _place(objs)
    for name, o in sorted(objs.items()):
        print(f"[holdfast_knot] {name} closed {G._close_cuts(o)} cuts")
    m.bone("root", (0, 0, 0))
    m.bone("lump", PIVOTS["lump"], "root")
    for k in range(FINGERS):
        m.bone(f"finger_{k}", PIVOTS[f"finger_{k}"], "lump")
    retint(m.ext_img)
    m.build()
    _acts(m)
    return m


PREVIEWS = [("idle", 0.0, ""), ("open_1", 0.5, "_open"), ("release", 1.4, "_release")]
CHECK = [("idle", 0.0), ("idle", 1.6), ("hurt", 0.08), ("hook", 1.0), ("hook", 1.1), ("open_0", 0.5), ("open_1", 0.5), ("open_2", 0.5),
         ("release", 0.0), ("release", 0.35), ("release", 1.4)]


def build(models_dir=C.MODELS_DIR, preview_dir=C.PREVIEW_DIR, check_dir=None):
    m = make()
    path = m.export(models_dir)
    for act, t, suffix in PREVIEWS:
        m.preview(os.path.join(preview_dir, f"{NAME}{suffix}.png"), act, t, yaw=-30)
    if check_dir:
        for act, t in CHECK:
            for yaw, elev in ((0, 45), (150, 30)):
                m.preview(os.path.join(check_dir, f"{NAME}_{act}_{int(round(t * 100)):03d}_{yaw}.png"), act, t, yaw=yaw, elev=elev)
        for name, yaw, elev in (("front", 0, 12), ("side", -90, 12), ("back", 180, 12), ("top", 0, 89)):
            m.preview(os.path.join(check_dir, f"{NAME}_{name}.png"), None, 0.0, yaw=yaw, elev=elev, size=512)
    return path


if __name__ == "__main__":
    md, pd = C.out_dirs()
    build(md, pd, os.environ.get("KR_CHECK_DIR"))
