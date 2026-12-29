"""성소의 소품 여덟(벽 조각·부서진 기둥·뿌리 덤불·화로·성소 문·핵 결정·종·돌무더기) + 손대는 물건 셋(장신구 상자·새긴 돌·문 장치, 0139).
파일마다 .glb 하나.

움직이는 것(문·핵 결정·종)만 뼈가 있다 — 문짝 door_l·door_r(바깥 모서리가 경첩), 결정 crystal, 종 bell·clapper.
가만히 있는 것은 메시 노드 하나(+ 빛나는 부위 glow_*).

v2(0139): 0061 그림 기준으로 다시 빚었다 — 상자 + 돌 쌓기 무늬 칸 대신 `common.Geo`의 깎은 돌(`stone`)·돌린 꼴(`lathe`)·
꺾인 관(`limb`)과 무늬 없는 단색 칸(`k_*`). 돌은 큰 덩어리 몇 개로 쌓아 사이 금을 기하로 내고(렌더의 선 둘이 긋는다),
둥근 것(기둥 북·그릇·종)은 매끈하게, 뿌리·결정·테만 각지게(0037: 각진 것 = 뿌리). 치수·노드·뼈·동작 이름은 v1 그대로.

    blender --background --python tools/art/blender/props.py            # 전부
    blender --background --python tools/art/blender/props.py -- gate    # 하나만(모델·미리보기 폴더는 기본값)
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as C  # noqa: E402

GROUND = ("-z",)


def root(g, pts, r0, mat="k_droot", tip="k_root", sides=4, roll=0.0):
    """뿌리 한 줄기: 밑동 반지름 r0에서 끝으로 가늘어져 뾰족하게. 끝 마디만 밝은 보라(tip)."""
    n = len(pts)
    radii = [r0 * (1 - i / (n - 1)) ** 0.8 for i in range(n)]
    mats = [mat] * (n - 2) + [tip]
    g.limb(pts, radii, mats, sides=sides, roll=roll)


def wall_segment():
    """폭 2.0m(x)·두께 0.8m(y)·높이 약 3.0m. 바닥 가운데가 원점, x로 나란히 놓으면 이어진다(끝 면이 x ±1.0).
    큰 마름돌 여덟 덩어리를 엇갈려 쌓고 오른쪽 위가 무너졌다 — 돌 사이 금은 깎인 모서리가 만든다."""
    m = C.Model("wall_segment")
    g = m.geo("wall_segment")
    g.stone((0, 0, 0.14), (2.0, 0.92, 0.28), "k_dark", bevel=0.05, edges="t", drop=GROUND)  # 굽돌
    # 1단(z 0.28–1.08)
    g.stone((-0.44, 0, 0.68), (1.12, 0.80, 0.80), "k_stone", bevel=0.07, drop=("-z", "+z"))
    g.stone((0.56, 0, 0.68), (0.88, 0.80, 0.80), "k_dark", bevel=0.07, drop=("-z", "+z"))
    # 2단(z 1.08–1.82)
    g.stone((-0.62, 0.01, 1.45), (0.76, 0.78, 0.74), "k_dark", bevel=0.07, drop=("-z", "+z"))
    g.stone((0.38, 0, 1.45), (1.24, 0.80, 0.74), "k_stone", bevel=0.07, drop=GROUND)
    # 3단(z 1.82–2.48): 오른쪽은 무너져 낮은 조각만
    g.stone((-0.475, 0, 2.15), (1.05, 0.80, 0.66), "k_stone", bevel=0.07, drop=GROUND)
    g.stone((0.36, 0.02, 2.11), (0.60, 0.74, 0.58), "k_light", bevel=0.07, drop=GROUND, taper=(0.86, 0.94), shift=(-0.03, 0))
    g.stone((0.83, 0, 1.95), (0.34, 0.76, 0.26), "k_dark", bevel=0.06, drop=GROUND, taper=(0.7, 0.9), shift=(-0.03, 0))
    # 4단: 왼쪽만 남고, 그 곁에 비뚤게 얹힌 돌
    g.stone((-0.64, 0, 2.74), (0.72, 0.78, 0.52), "k_stone", bevel=0.07, drop=GROUND)
    g.stone((-0.02, 0.02, 2.64), (0.46, 0.66, 0.30), "k_dark", bevel=0.06, rot=(3, -7, 9), edges="tvb")
    # 이끼(윗면과 굽돌 턱)
    g.stone((-0.64, 0.02, 3.02), (0.56, 0.62, 0.05), "k_moss", bevel=0.02, edges="t", drop=GROUND)
    g.stone((-0.38, -0.43, 0.30), (0.84, 0.10, 0.05), "k_moss", bevel=0.02, edges="t", drop=GROUND)
    g.stone((0.50, -0.64, 0.15), (0.40, 0.32, 0.28), "k_stone", bevel=0.06, rot=(7, 0, 22), edges="tvb")  # 떨어진 돌
    # 틈을 따라 오른 뿌리(앞 = -Y) — 꼭대기를 넘어간다
    root(g, [(0.62, -0.50, 0.02), (0.44, -0.47, 0.72), (0.14, -0.46, 1.36), (0.20, -0.45, 2.02), (0.08, -0.30, 2.52), (0.16, 0.05, 2.60)], 0.10)
    root(g, [(0.15, -0.46, 1.34), (-0.22, -0.45, 1.66), (-0.40, -0.44, 2.10)], 0.055, tip="k_rootl")
    m.build()
    return m, []


def pillar_broken():
    """폭 1.2m, 높이 약 2.9m, 윗부분이 부서진 기둥. 네모 받침 + 둥근 북 셋(위는 비스듬히 부러짐) + 굴러떨어진 조각."""
    m = C.Model("pillar_broken")
    g = m.geo("pillar_broken")
    g.stone((0, 0, 0.15), (1.2, 1.2, 0.30), "k_dark", bevel=0.06, drop=GROUND)  # 받침
    g.lathe((0, 0, 0.30), [(0.53, 0.0), (0.53, 0.10), (0.44, 0.20)], "k_light", sides=10, smooth=True, caps=(False, False))  # 받침 고리
    # 북 셋: 이음매마다 조금 좁혔다 넓어진다(둥글게 — 툰 띠가 감긴다). 위로 갈수록 살짝 가늘다.
    g.lathe((0, 0, 0.50), [(0.40, 0.0), (0.42, 0.06), (0.42, 0.76), (0.39, 0.82)], "k_stone", sides=10, smooth=True, caps=(False, False))
    g.lathe((0.01, 0, 1.32), [(0.385, 0.0), (0.405, 0.06), (0.40, 0.72), (0.37, 0.78)], "k_stone", sides=10, smooth=True, caps=(False, True),
            cap_mat="k_dark")
    # 부러진 윗북: 한쪽으로 밀리고 기울었다, 윗면은 비스듬한 깨진 면(밝은 돌)
    g.lathe((0.04, 0.02, 2.10), [(0.375, 0.0), (0.39, 0.06), (0.385, 0.50), (0.30, 0.74)], "k_stone", sides=10, smooth=True, hard=(2,),
            rot=(6, -5, 20), caps=(False, True), cap_mat="k_light")
    g.stone((0.10, 0.06, 2.84), (0.30, 0.34, 0.18), "k_light", bevel=0.05, rot=(10, -8, 15), taper=(0.6, 0.6), edges="tv")  # 깨진 끝
    # 굴러떨어진 북 조각(옆으로 누움)
    g.lathe((0.80, -0.44, 0.24), [(0.24, -0.20), (0.25, -0.14), (0.25, 0.14), (0.20, 0.20)], "k_dark", sides=8, smooth=True,
            rot=(90, 0, 35), caps=(True, True), cap_mat="k_stone")
    # 감아 오르는 뿌리
    root(g, [(-0.58, -0.36, 0.02), (-0.50, -0.30, 0.60), (-0.20, -0.46, 1.10), (0.24, -0.40, 1.50), (0.44, -0.10, 1.90), (0.30, 0.20, 2.20)], 0.09)
    root(g, [(-0.20, -0.46, 1.08), (-0.44, -0.20, 1.50), (-0.42, 0.02, 1.92)], 0.05, tip="k_rootl")
    g.stone((-0.30, 0.30, 0.32), (0.50, 0.46, 0.05), "k_moss", bevel=0.02, edges="t", drop=GROUND)
    m.build()
    return m, []


def root_clump():
    """바닥에서 비틀려 솟은 뿌리 덤불. 바닥 약 1.5m, 높이 약 1m. 굵은 밑동에서 갈래가 휘어 나오고 끝은 가시처럼 뾰족하다."""
    m = C.Model("root_clump")
    g = m.geo("root_clump")
    g.lathe((0, 0, 0), [(0.68, 0.0), (0.56, 0.08), (0.30, 0.15)], "k_droot", sides=7, smooth=True, squash=(1.0, 0.86), caps=(False, True))  # 흙 둔덕
    # 가운데 줄기: 비틀려 솟아 끝이 갈라진다
    root(g, [(-0.04, 0.02, 0.10), (0.03, -0.03, 0.42), (-0.08, 0.05, 0.74), (0.06, 0.10, 0.98), (0.20, 0.06, 1.10)], 0.20, tip="k_rootl")
    root(g, [(-0.07, 0.05, 0.72), (-0.24, -0.04, 0.92), (-0.30, -0.16, 1.02)], 0.07, tip="k_rootl")
    # 둘레로 뻗은 뿌리(땅을 기다 끝이 들린다)
    root(g, [(0.10, 0.02, 0.22), (0.46, 0.10, 0.20), (0.74, 0.20, 0.10), (0.92, 0.22, 0.34)], 0.12, mat="k_root", tip="k_rootl")
    root(g, [(-0.10, 0.06, 0.22), (-0.44, 0.20, 0.24), (-0.70, 0.16, 0.12), (-0.84, 0.02, 0.40)], 0.12)
    root(g, [(0.02, -0.12, 0.20), (0.12, -0.46, 0.26), (0.06, -0.72, 0.12), (-0.10, -0.86, 0.30)], 0.11, mat="k_root", tip="k_rootl")
    root(g, [(0.0, 0.12, 0.20), (0.14, 0.46, 0.22), (0.06, 0.70, 0.10), (0.20, 0.82, 0.26)], 0.10)
    # 휘어 오른 가시 둘
    root(g, [(0.34, -0.24, 0.14), (0.52, -0.34, 0.46), (0.44, -0.30, 0.78)], 0.08, tip="k_rootl")
    root(g, [(-0.40, -0.30, 0.12), (-0.58, -0.40, 0.36), (-0.52, -0.30, 0.60)], 0.07, mat="k_root", tip="k_rootl")
    g.stone((-0.24, -0.40, 0.13), (0.20, 0.14, 0.10), "k_bone", bevel=0.03, rot=(0, 8, 25), edges="tv", drop=GROUND)  # 뼈 조각
    g.stone((0.30, 0.34, 0.13), (0.30, 0.24, 0.05), "k_moss", bevel=0.02, edges="t", drop=GROUND)
    m.build()
    return m, []


def brazier():
    """조명 화로(처음엔 쉼터의 화로 — 0267부터 쉼터는 `hearth`): 돌 받침 위 넓은 그릇(테 위 0.86m), 불꽃(glow_flame) 끝 약 1.42m. "아직 색이 타는 곳" — 멀리서도 그릇과 불꽃이 따로 읽히게."""
    m = C.Model("brazier")
    g = m.geo("brazier")
    g.stone((0, 0, 0.07), (0.62, 0.62, 0.14), "k_dark", bevel=0.05, edges="tv", drop=GROUND)  # 받침돌
    g.lathe((0, 0, 0.14), [(0.21, 0.0), (0.13, 0.08), (0.11, 0.36), (0.17, 0.44)], "k_stone", sides=8, smooth=True, caps=(False, False))  # 기둥
    # 그릇: 아래는 둥글게, 테는 각지게(밝은 선이 붙는 테)
    g.lathe((0, 0, 0.58), [(0.16, 0.0), (0.30, 0.08), (0.37, 0.20)], "k_stone", sides=8, smooth=True, caps=(True, False))
    g.lathe((0, 0, 0.78), [(0.37, 0.0), (0.39, 0.03), (0.39, 0.08), (0.33, 0.08)], ["k_light", "k_light", "k_light"], sides=8, caps=(False, False))
    g.lathe((0, 0, 0.80), [(0.33, 0.0), (0.33, 0.02)], "k_deep", sides=8, caps=(False, True), cap_mat="k_deep")  # 숯
    g = m.geo("glow_flame")
    # 불꽃: 밑동이 가장 밝고(엷은 불씨) 끝으로 갈수록 짙은 호박빛 — 휘어 오른 큰 혀 하나 + 곁 혀 둘(위에서 봐도 색 띠가 보인다)
    g.limb([(0.0, 0.0, 0.80), (0.0, 0.0, 0.90), (0.02, -0.01, 1.02), (0.05, -0.02, 1.16), (0.02, 0.0, 1.29), (-0.04, 0.02, 1.42)],
           [0.20, 0.25, 0.20, 0.12, 0.06, 0.0], ["k_ember", "k_ember", "k_amber", "k_amber", "k_flame"], sides=6, smooth=True)
    g.limb([(0.16, 0.08, 0.82), (0.19, 0.10, 0.92), (0.24, 0.12, 1.02), (0.22, 0.10, 1.14)],
           [0.09, 0.10, 0.055, 0.0], ["k_ember", "k_amber", "k_flame"], sides=5, smooth=True)
    g.limb([(-0.15, -0.10, 0.82), (-0.18, -0.12, 0.90), (-0.22, -0.13, 0.98), (-0.19, -0.11, 1.07)],
           [0.08, 0.09, 0.05, 0.0], ["k_ember", "k_amber", "k_flame"], sides=5, smooth=True)
    m.build()
    return m, []


def hearth():
    """쉬는 곳의 화톳불(0267 — 사장 2026-11-22 "화톳불이랑 그냥 조명 불이랑 구분이 안 됨"): 조명(`brazier` — 받침 위의 그릇, 키 큰 실루엣)과
    갈리게 **땅에 놓인 낮고 넓은 모닥불** — 지름 약 1.9m의 돌 고리(크고 작은 돌 아홉) + 재 + 세워 엮은 장작 다섯(원뿔) + 큰 불꽃(끝 약 1.75m,
    곁 혀 셋) + 곁에 앉는 넓적한 돌 둘(쉬는 곳이라는 것). 불꽃은 glow_flame(조명과 같은 이름 — 꺼진 화로는 게임이 어둡게 굽는다)."""
    import math
    m = C.Model("hearth")
    g = m.geo("hearth")
    g.lathe((0, 0, 0), [(0.78, 0.0), (0.70, 0.05), (0.40, 0.07)], "k_deep", sides=10, caps=(False, True))  # 재
    for i in range(9):
        a = 360.0 * i / 9 + 12
        r = math.radians(a)
        big = i % 3 == 0
        h = 0.34 if big else 0.24
        w = 0.40 if big else 0.30
        rr = 0.86
        g.stone((math.cos(r) * rr, math.sin(r) * rr, h / 2), (w, 0.30, h), "k_dark" if i % 2 else "k_stone", bevel=0.06,
                rot=(0, 0, a + 90), taper=(0.82, 0.86), drop=GROUND)
    # 장작 다섯: 원뿔로 세워 엮었다(끝이 가운데 위에서 만난다)
    for i in range(5):
        a = math.radians(360.0 * i / 5 + 30)
        g.limb([(math.cos(a) * 0.52, math.sin(a) * 0.52, 0.04), (math.cos(a) * 0.10, math.sin(a) * 0.10, 0.78)], [0.075, 0.05],
               "k_wood" if i % 2 else "k_woodl", sides=5, caps=(True, True))
    g.limb([(-0.40, -0.18, 0.06), (0.36, 0.22, 0.10)], [0.07, 0.06], "k_wood", sides=5, caps=(True, True))  # 누운 장작
    # 앉는 돌 둘(쉬는 곳): 불 곁 앞쪽 비스듬히
    g.stone((-1.45, -0.55, 0.16), (0.70, 0.46, 0.32), "k_stone", bevel=0.07, rot=(0, 0, 25), taper=(0.9, 0.9), drop=GROUND)
    g.stone((1.40, -0.70, 0.13), (0.60, 0.42, 0.26), "k_dark", bevel=0.07, rot=(0, 0, -30), taper=(0.9, 0.9), drop=GROUND)
    g = m.geo("glow_flame")
    # 큰 혀 하나(끝 1.75m) + 곁 혀 셋 — 밑동은 엷은 불씨, 끝은 짙은 호박빛(조명 불꽃의 두 배쯤)
    g.limb([(0.0, 0.0, 0.10), (0.0, 0.0, 0.30), (0.04, -0.02, 0.62), (0.08, -0.03, 0.98), (0.03, 0.0, 1.36), (-0.06, 0.03, 1.75)],
           [0.36, 0.42, 0.34, 0.22, 0.10, 0.0], ["k_ember", "k_ember", "k_amber", "k_amber", "k_flame"], sides=7, smooth=True)
    for (x, y, h, r0) in ((0.30, 0.12, 0.95, 0.16), (-0.28, -0.14, 0.85, 0.15), (0.05, 0.32, 0.75, 0.13)):
        g.limb([(x * 0.6, y * 0.6, 0.12), (x, y, 0.30), (x * 1.15, y * 1.15, h * 0.7), (x * 1.05, y * 1.05, h)],
               [r0, r0 * 1.1, r0 * 0.6, 0.0], ["k_ember", "k_amber", "k_flame"], sides=5, smooth=True)
    m.build()
    return m, []


def gate():
    """성소 문: 폭 6m·높이 4.5m의 돌 문틀 + 문짝 둘. door_l = 모델의 왼쪽(+X, 앞에서 보면 오른쪽), door_r = -X.
    경첩은 바깥 모서리(x ±2.25). 동작 open 1.5초: 문짝이 앞(-Y, 보는 쪽)으로 100° 열린다. 0프레임은 닫힘.
    문틀은 큰 돌 셋씩 쌓은 설주 + 상인방 돌 셋(가운데 이맛돌), 문짝은 널 넷 + 청동 띠 둘 + 고리."""
    m = C.Model("gate")
    m.bone("door_l", (2.25, 0, 0))
    m.bone("door_r", (-2.25, 0, 0))
    g = m.geo("gate_frame")
    for sx in (1, -1):
        g.stone((2.65 * sx, 0, 0.16), (1.02, 1.22, 0.32), "k_dark", bevel=0.07, drop=GROUND)  # 설주 받침
        g.stone((2.65 * sx, 0, 0.92), (0.82, 1.02, 1.20), "k_stone", bevel=0.08, drop=("-z", "+z"))  # 설주 돌 셋
        g.stone((2.66 * sx, 0, 2.08), (0.78, 0.98, 1.12), "k_dark" if sx > 0 else "k_stone", bevel=0.08, drop=("-z", "+z"))
        g.stone((2.65 * sx, 0, 3.20), (0.82, 1.02, 1.12), "k_stone" if sx > 0 else "k_dark", bevel=0.08, drop=("-z", "+z"))
        g.stone((2.02 * sx, 0, 3.52), (0.56, 0.92, 0.46), "k_light", bevel=0.07, rot=(0, 38 * sx, 0), edges="tvb")  # 모서리 버팀돌
        g.stone((1.72 * sx, 0, 4.14), (2.56, 1.10, 0.74), "k_stone", bevel=0.09)  # 상인방 좌우
    g.stone((0, -0.05, 4.06), (0.92, 1.20, 0.96), "k_light", bevel=0.09, taper=(1.22, 1.0))  # 이맛돌(가운데, 앞으로 내밈)
    g.stone((-1.50, 0, 4.53), (1.40, 0.90, 0.06), "k_moss", bevel=0.02, edges="t", drop=GROUND)
    # 상인방을 타고 내린 뿌리(앞 = -Y)
    root(g, [(2.20, -0.60, 4.50), (1.60, -0.62, 4.16), (1.10, -0.60, 4.02), (0.72, -0.58, 3.70), (0.80, -0.56, 3.30)], 0.11)
    root(g, [(2.30, -0.56, 3.60), (2.22, -0.56, 2.90), (2.34, -0.56, 2.20), (2.26, -0.56, 1.60)], 0.08, mat="k_root", tip="k_rootl")
    for side, sx in (("l", 1), ("r", -1)):
        g = m.geo(f"door_{side}_leaf", f"door_{side}")
        # 널 넷(폭이 조금씩 다르고 번갈아 어둡다) — 사이 금은 깎인 모서리
        x = 0.0
        for i, w in enumerate((0.60, 0.52, 0.58, 0.55)):
            g.stone(((x + w / 2) * sx, 0, 1.75), (w, 0.16, 3.48), "k_wood" if i % 2 == 0 else "k_woodl", bevel=0.03, edges="v", drop=GROUND)
            x += w
        for z in (0.80, 2.70):
            g.stone((1.125 * sx, -0.09, z), (2.21, 0.05, 0.22), "k_bronze", bevel=0.02, edges="t", drop=("+y",))  # 청동 띠
            for bx in (0.30, 1.125, 1.95):
                g.lathe((bx * sx, -0.115, z), [(0.06, 0.0), (0.0, 0.05)], "k_bronzel", sides=4, rot=(90, 0, 0), caps=(False, False))  # 못
        g.lathe((0.30 * sx, -0.11, 1.72), [(0.13, 0.0), (0.13, 0.04), (0.08, 0.04)], "k_bronzel", sides=8, rot=(90, 0, 0), caps=(False, True),
                cap_mat="k_deep")  # 문고리
    m.build()
    m.action("open", 1.5, [
        (0.0, {"door_l": {"r": (0, 0, 0)}, "door_r": {"r": (0, 0, 0)}}),
        (0.25, {"door_l": {"r": (0, 0, 5)}, "door_r": {"r": (0, 0, -5)}}),
        (0.4, {"door_l": {"r": (0, 0, 4)}, "door_r": {"r": (0, 0, -4)}}),
        (1.5, {"door_l": {"r": (0, 0, 100)}, "door_r": {"r": (0, 0, -100)}}),
    ])
    return m, [("open", 1.5, "_open")]


def arch_ruin():
    """성소 바깥 아치(0265 — 사장 2026-11-22 "문은 열리지 않아도 괜찮아. 아치 형태로 출입구라는 게 인식되기만 하면, 아치가 약간 끊어져서
    오래된 것처럼"): 폭 약 5.6m·높이 약 5.1m, 문짝 없는 둥근 아치. 설주 둘(x ±2.35, 큰 돌 셋씩) 위에 쐐기돌 아홉을 반원(안 반지름 2.0m ·
    바깥 2.7m)으로 맞붙여 얹었다 — 쐐기꼴(바깥 면이 넓다)이라 이음은 깎인 모서리의 금뿐, 떠 있는 돌이 없다(사장 같은 날 "둥둥 떠 있는 것처럼
    표현된 부분" — 처음엔 사이가 벌어진 네모 돌이었고 오른쪽 위 둘을 빼 위쪽이 허공에 걸렸다). 낡은 것은: 오른쪽 어깨의 돌 하나가
    미끄러져 내려앉았고, 왼쪽 위 돌은 바깥 귀가 깨져 작다, 깨진 조각들이 발치에 있다. 길은 Y로 지난다(앞 = -Y). 부딪힘은 게임이 설주 둘만."""
    import math
    m = C.Model("arch_ruin")
    g = m.geo("arch_ruin")
    R, zc, T = 2.35, 2.40, 0.70  # 쐐기돌 가운데의 반지름, 아치가 솟는 높이, 두께(반지름 쪽)
    for sx in (1, -1):
        g.stone((R * sx, 0, 0.16), (1.06, 1.18, 0.32), "k_dark", bevel=0.07, drop=GROUND)  # 받침
        g.stone((R * sx, 0, 0.74), (0.86, 1.00, 0.84), "k_stone", bevel=0.08, drop=("-z", "+z"))
        g.stone((R * sx + 0.02 * sx, 0, 1.50), (0.82, 0.96, 0.68), "k_dark" if sx > 0 else "k_stone", bevel=0.08, drop=("-z", "+z"))
        g.stone((R * sx, 0, 2.06), (0.90, 1.02, 0.44), "k_light", bevel=0.07, drop=("-z",))  # 아치 받침돌(솟는 자리)
    # 쐐기돌: 0°(오른쪽) → 180°(왼쪽). 안 면의 현 길이 = 안쪽 칸, 바깥 면은 그만큼 넓힌다(taper) — 이웃과 맞닿는다.
    n = 9
    step = math.pi / (n - 1)
    inner = 2 * (R - T / 2) * math.sin(step / 2)
    outer = 2 * (R + T / 2) * math.sin(step / 2)
    for i in range(n):
        a = math.degrees(step * i)
        r = math.radians(a)
        key = i == 4
        slip = i == 2  # 오른쪽 어깨: 미끄러져 내려앉았다(이웃에 걸쳐 있다)
        chip = i == 6  # 왼쪽 위: 바깥 귀가 깨졌다
        rr = R - (0.10 if slip else 0.0)
        c = (rr * math.cos(r), 0, zc + rr * math.sin(r) - (0.06 if slip else 0.0))
        mat = "k_light" if key else ("k_stone" if i % 2 else "k_dark")
        depth = 1.10 if key else 0.98
        thick = T * (0.78 if chip else 1.0)
        if chip:
            c = (c[0] + 0.09 * math.cos(r) * -1, 0, c[2] - 0.09 * math.sin(r))
        g.stone(c, (inner * 1.02, depth, thick), mat, bevel=0.06, rot=(0, 90 - a + (6 if slip else 0), 0),
                taper=(outer / inner * 1.02 * (0.92 if chip else 1.0), 1.0), edges="tvb")
    # 깨진 조각(발치 — 땅에 눕는다): 깨진 귀 하나와 부스러기.
    g.stone((-2.95, -1.00, 0.17), (0.52, 0.44, 0.34), "k_stone", bevel=0.06, rot=(0, 0, 28), edges="tvb", drop=GROUND)
    g.stone((2.85, -0.95, 0.12), (0.40, 0.34, 0.24), "k_dark", bevel=0.05, rot=(0, 0, -20), edges="tvb", drop=GROUND)
    g.stone((2.30, -0.80, 0.08), (0.30, 0.26, 0.16), "k_light", bevel=0.04, rot=(0, 0, 25), edges="tvb", drop=GROUND)
    # 이끼(왼쪽 어깨 윗면에 붙는다 · 설주 받침)·뿌리(왼쪽 설주를 감아 아치를 넘는다, 앞 = -Y)
    am = math.radians(150)
    g.stone(((R + T / 2) * math.cos(am), 0, zc + (R + T / 2) * math.sin(am)), (0.62, 0.84, 0.04), "k_moss", bevel=0.015,
            edges="t", rot=(0, 90 - 150, 0))
    g.stone((-2.35, -0.52, 0.33), (0.80, 0.12, 0.05), "k_moss", bevel=0.02, edges="t", drop=GROUND)
    root(g, [(-2.90, -0.62, 0.02), (-2.70, -0.58, 1.00), (-2.80, -0.56, 2.10), (-2.40, -0.58, 3.30), (-1.60, -0.58, 4.10),
             (-0.60, -0.56, 4.60)], 0.11)
    root(g, [(-2.78, -0.56, 2.00), (-3.10, -0.40, 2.70), (-3.05, -0.10, 3.20)], 0.06, tip="k_rootl")
    root(g, [(0.60, -0.58, 4.62), (1.10, -0.56, 4.30), (1.30, -0.54, 3.70)], 0.05, mat="k_root", tip="k_rootl")
    m.build()
    return m, []


def core_crystal():
    """보스가 남기는 핵: 뿌리 요람 속 호박빛 결정(glow_core), 높이 0.6m. 동작 pulse 1.0초 고리(살짝 부풀고 뜸).
    결정은 여섯 모 쌍뿔(각진 면 — 밝은 선이 붙는다) + 곁 조각, 요람은 발톱처럼 감아 쥔 뿌리 다섯."""
    m = C.Model("core_crystal")
    m.bone("crystal", (0, 0, 0.22))
    g = m.geo("core_cradle")
    g.lathe((0, 0, 0), [(0.27, 0.0), (0.22, 0.05), (0.10, 0.08)], "k_droot", sides=6, smooth=True, caps=(False, True))  # 바닥 뿌리 둔덕
    import math
    for i in range(5):
        a = math.radians(72 * i + 18)
        cx, sy = math.cos(a), math.sin(a)
        root(g, [(0.10 * cx, 0.10 * sy, 0.04), (0.24 * cx, 0.24 * sy, 0.14), (0.25 * cx, 0.25 * sy, 0.32), (0.15 * cx, 0.15 * sy, 0.47)],
             0.055, mat="k_root" if i % 2 else "k_droot", tip="k_rootl")
    g = m.geo("glow_core", "crystal")
    g.lathe((0, 0, 0.10), [(0.0, 0.0), (0.14, 0.14), (0.16, 0.30), (0.0, 0.52)], ["k_amber", "k_ember", "k_ember"], sides=6, caps=(False, False))
    g.lathe((0.11, 0.05, 0.14), [(0.0, 0.0), (0.05, 0.08), (0.0, 0.24)], ["k_amber", "k_core"], sides=4, rot=(0, 22, 0), caps=(False, False))  # 곁 조각
    m.build()
    m.action("pulse", 1.0, [
        (0.0, {"crystal": {"s": 1.0, "l": (0, 0, 0)}}),
        (0.5, {"crystal": {"s": 1.07, "l": (0, 0, 0.03), "r": (0, 0, 10)}}),
    ], loop=True)
    return m, [("pulse", 0.5, "_pulse")]


def bell():
    """대들보에 매달린 금 간 청동 종, 전체 약 2.1m. 뼈 bell(대들보 아래 피벗)·clapper(추, 늦게 따라 흔들림).
    동작 toll 2.0초: 크게 흔들리다 잦아든다. 종 몸은 돌려 만든 둥근 꼴(입술 z 1.05 — 내던지는 종 0133이 이 높이를 쓴다), 입술 테만 각지게."""
    m = C.Model("bell")
    m.bone("bell", (0, 0, 1.90))
    m.bone("clapper", (0, 0, 1.75), "bell")
    g = m.geo("bell_frame")
    for sx in (1, -1):
        g.stone((0.80 * sx, 0, 1.00), (0.17, 0.17, 1.84), "k_wood", bevel=0.03, edges="v", drop=GROUND)  # 기둥
        g.stone((0.80 * sx, 0, 0.09), (0.40, 0.46, 0.18), "k_stone", bevel=0.05, drop=GROUND)  # 주춧돌
        g.limb([(0.74 * sx, 0, 1.52), (0.42 * sx, 0, 1.90)], [0.06, 0.06], "k_woodl", roll=45)  # 버팀대
    g.stone((0, 0, 2.00), (1.96, 0.22, 0.20), "k_woodl", bevel=0.035, edges="tvb")  # 대들보
    g = m.geo("bell_body", "bell")
    g.lathe((0, 0, 1.80), [(0.05, 0.0), (0.05, 0.10)], "k_deep", sides=4, caps=(False, True))  # 고리
    g.lathe((0, 0, 1.05), [(0.37, 0.07), (0.33, 0.12), (0.27, 0.36), (0.23, 0.58), (0.15, 0.72), (0.0, 0.77)], "k_bronze", sides=10, smooth=True,
            caps=(False, False))  # 몸(어깨까지 둥글게)
    g.lathe((0, 0, 1.05), [(0.33, 0.0), (0.39, 0.0), (0.39, 0.07), (0.37, 0.07)], "k_bronzel", sides=10, caps=(False, False))  # 입술 테
    g.lathe((0, 0, 1.05), [(0.33, 0.0), (0.33, 0.01)], "k_deep", sides=10, caps=(True, False), cap_mat="k_deep")  # 속(아래에서 보이는 어둠)
    g.lathe((0, 0, 1.55), [(0.255, 0.0), (0.262, 0.025), (0.248, 0.05)], "k_bronzel", sides=10, caps=(False, False))  # 띠
    # 금(앞 = -Y, 입술에서 위로 번개꼴)
    g.limb([(0.05, -0.385, 1.06), (0.02, -0.34, 1.20), (0.09, -0.305, 1.34), (0.04, -0.275, 1.50)], [0.03, 0.028, 0.02, 0.0], "k_deep", sides=3, roll=30)
    g = m.geo("bell_clapper", "clapper")
    g.limb([(0, 0, 1.72), (0, 0, 1.16)], [0.02, 0.02], "k_deep", sides=3)
    g.lathe((0, 0, 1.00), [(0.0, 0.0), (0.07, 0.06), (0.07, 0.12), (0.0, 0.18)], "k_deep", sides=6, smooth=True, caps=(False, False))  # 추
    m.build()
    m.action("toll", 2.0, [
        (0.0, {"bell": {"r": (0, 0, 0)}, "clapper": {"r": (0, 0, 0)}}),
        (0.3, {"bell": {"r": (28, 0, 0)}, "clapper": {"r": (-14, 0, 0)}}),
        (0.75, {"bell": {"r": (-22, 0, 0)}, "clapper": {"r": (18, 0, 0)}}),
        (1.15, {"bell": {"r": (14, 0, 0)}, "clapper": {"r": (-12, 0, 0)}}),
        (1.5, {"bell": {"r": (-7, 0, 0)}, "clapper": {"r": (8, 0, 0)}}),
        (1.8, {"bell": {"r": (2, 0, 0)}, "clapper": {"r": (-3, 0, 0)}}),
        (2.0, {"bell": {"r": (0, 0, 0)}, "clapper": {"r": (0, 0, 0)}}),
    ])
    return m, [("toll", 0.3, "_toll")]


def rubble():
    """작은 돌무더기, 약 1m. 무너진 마름돌 여섯 — 크기·기울기·밝기가 다 다르다."""
    m = C.Model("rubble")
    g = m.geo("rubble")
    g.stone((0.02, 0.02, 0.17), (0.52, 0.42, 0.34), "k_stone", bevel=0.07, rot=(0, 0, 12), taper=(0.9, 0.9), drop=GROUND)
    g.stone((0.38, 0.16, 0.11), (0.40, 0.34, 0.22), "k_dark", bevel=0.06, rot=(0, 0, -20), taper=(0.85, 0.9), drop=GROUND)
    g.stone((-0.34, -0.10, 0.12), (0.36, 0.42, 0.24), "k_light", bevel=0.06, rot=(0, 0, 35), taper=(0.9, 0.85), drop=GROUND)
    g.stone((0.06, -0.34, 0.08), (0.30, 0.26, 0.16), "k_dark", bevel=0.05, rot=(0, 0, 50), drop=GROUND)
    g.stone((0.10, 0.06, 0.45), (0.34, 0.28, 0.24), "k_light", bevel=0.06, rot=(14, 9, 25), edges="tvb")
    g.stone((-0.22, 0.32, 0.07), (0.24, 0.20, 0.14), "k_stone", bevel=0.045, rot=(0, 0, 10), drop=GROUND)
    g.stone((-0.34, -0.10, 0.255), (0.24, 0.26, 0.04), "k_moss", bevel=0.015, rot=(0, 0, 35), edges="t", drop=GROUND)
    m.build()
    return m, []


def chest():
    """장신구 상자(0064 M3·0139): 갈색 나무 궤 0.86×0.56m + 둥근 뚜껑 + 놋쇠 띠 둘 + 호박빛 자물쇠(glow_lock — 닫힌 동안 게임이 숨 쉬듯 밝힌다).
    앞 = -Y. 뼈 lid(뒤 모서리 경첩). 동작 open 0.4초: 뚜껑이 뒤로 젖혀진다(끝 = 열린 자세 — 게임은 열린 상자를 끝 프레임으로 둔다)."""
    m = C.Model("chest")
    m.bone("lid", (0, 0.27, 0.54))
    g = m.geo("chest_body")
    g.stone((0, 0, 0.035), (0.92, 0.62, 0.07), "k_chestl", bevel=0.02, edges="t", drop=GROUND)  # 굽
    g.stone((0, 0, 0.29), (0.86, 0.56, 0.50), "k_chest", bevel=0.035, edges="v", drop=GROUND, top_mat="k_deep")  # 몸(열면 속이 어둡다)
    for sx in (1, -1):
        g.stone((0.27 * sx, 0, 0.29), (0.11, 0.60, 0.50), "k_brass", bevel=0.02, edges="v", drop=("-z", "+z"))  # 띠
    g = m.geo("chest_lid", "lid")
    g.stone((0, 0, 0.63), (0.90, 0.60, 0.18), "k_chestl", bevel=0.075, edges="t")  # 뚜껑(윗모서리를 크게 깎아 둥글게)
    for sx in (1, -1):
        g.stone((0.27 * sx, 0, 0.635), (0.11, 0.64, 0.20), "k_brass", bevel=0.08, edges="t", drop=GROUND)
    g = m.geo("glow_lock")
    g.stone((0, -0.295, 0.45), (0.15, 0.05, 0.17), "k_amber", bevel=0.025, edges="v", taper=(1.0, 1.0))
    g.stone((0, -0.325, 0.43), (0.05, 0.02, 0.07), "k_core", bevel=0.0)  # 열쇠 구멍 자리의 밝은 점
    m.build()
    m.action("open", 0.4, [
        (0.0, {"lid": {"r": (0, 0, 0)}}),
        (0.26, {"lid": {"r": (-118, 0, 0)}}),
        (0.4, {"lid": {"r": (-109, 0, 0)}}),
    ])
    return m, [("open", 0.4, "_open")]


def stone_tablet():
    """새긴 돌(0129·0139 → 0242): 위가 좁은 선돌 0.62×1.1m + 새긴 것(glow_carve — 곁에 서면 게임이 밝힌다) + 이끼 낀 밑동. 앞 = -Y.
    기울기·방향은 게임이 준다. 0242(사장 설문 6-5·9-5 "디테일이 떨어진다"): 줄 셋 → 위에 종 무늬 하나 + 짧은 획 줄 셋(글로 읽히게,
    획의 길이·높이가 다르다) + 앞면의 금 + 깨진 어깨의 조각 + 밑동을 타고 오르는 이끼 + 앞에 놓인 조약돌 둘."""
    m = C.Model("stone_tablet")
    g = m.geo("stone_tablet")
    g.stone((0, 0, 0.05), (0.78, 0.34, 0.10), "k_moss", bevel=0.03, edges="t", drop=GROUND)  # 밑동
    g.stone((0, 0, 0.58), (0.62, 0.20, 1.10), "k_light", bevel=0.06, taper=(0.80, 0.86), shift=(0.02, 0), drop=GROUND)
    g.stone((0.21, -0.02, 1.05), (0.20, 0.18, 0.16), "k_stone", bevel=0.04, rot=(0, 28, 0), edges="tvb")  # 깨져 나간 어깨의 그늘
    g.stone((0.33, -0.14, 0.13), (0.10, 0.08, 0.07), "k_stone", bevel=0.02, rot=(0, 0, 20), drop=GROUND)  # 떨어진 어깨 조각
    g.stone((-0.22, -0.103, 0.36), (0.012, 0.01, 0.30), "k_deep", bevel=0.0, rot=(0, -18, 0))  # 앞면의 금
    g.stone((-0.17, -0.103, 0.22), (0.010, 0.01, 0.12), "k_deep", bevel=0.0, rot=(0, 24, 0))
    for x, w, h in ((-0.22, 0.18, 0.12), (-0.08, 0.10, 0.06), (0.21, 0.14, 0.09)):  # 밑동에 붙은 이끼 자락(낮고 둥글게)
        g.stone((x, -0.095, 0.10 + h / 2), (w, 0.05, h), "k_moss", bevel=0.025, edges="tv")
    g.stone((-0.10, -0.26, 0.04), (0.09, 0.08, 0.06), "k_stone", bevel=0.02, drop=GROUND)  # 앞에 놓인 조약돌
    g.stone((0.06, -0.28, 0.03), (0.07, 0.06, 0.05), "k_dark", bevel=0.02, rot=(0, 0, 30), drop=GROUND)
    g = m.geo("glow_carve")
    y = -0.094
    # 종 무늬: 둥근 갓 + 아가리 테 + 추.
    g.stone((0.0, y, 0.935), (0.12, 0.03, 0.11), "k_bone", bevel=0.02, taper=(0.5, 1.0))
    g.stone((0.0, y, 0.875), (0.19, 0.03, 0.025), "k_bone", bevel=0.0)
    g.stone((0.0, y, 0.845), (0.035, 0.03, 0.03), "k_bone", bevel=0.0)
    # 글: 줄 셋, 줄마다 길이·높이가 다른 획 — 같은 돌은 늘 같은 글.
    rows = [
        [(0.05, 0.05), (0.03, 0.07), (0.06, 0.04), (0.03, 0.06), (0.04, 0.05)],
        [(0.04, 0.06), (0.06, 0.04), (0.03, 0.05), (0.05, 0.06)],
        [(0.03, 0.05), (0.05, 0.05), (0.04, 0.07)],
    ]
    for r, strokes in enumerate(rows):
        z = 0.74 - r * 0.15
        width = sum(w for w, _ in strokes) + 0.025 * (len(strokes) - 1)
        x = -width / 2
        for w, h in strokes:
            g.stone((x + w / 2, y, z), (w, 0.03, h), "k_bone", bevel=0.0)
            x += w + 0.025
    m.build()
    return m, []


def lever():
    """문 장치(0113·0139): 돌 기둥 0.5×0.9m + 앞에 달린 손잡이(뼈 handle, 경첩 z 0.8) + 손잡이 끝 호박빛 쥘 곳(glow_grip — 당기기 전에만).
    앞 = -Y. 동작 pull 0.4초: 손잡이가 뒤로 선 자세(0초)에서 앞으로 넘어간다(끝 = 당긴 자세)."""
    m = C.Model("lever")
    m.bone("handle", (0, -0.27, 0.80))
    g = m.geo("lever_post")
    g.stone((0, 0, 0.06), (0.62, 0.62, 0.12), "k_dark", bevel=0.04, drop=GROUND)
    g.stone((0, 0, 0.50), (0.48, 0.48, 0.78), "k_stone", bevel=0.06, taper=(0.9, 0.9), drop=GROUND)
    g.stone((0, 0, 0.905), (0.52, 0.52, 0.07), "k_light", bevel=0.03, drop=GROUND)  # 갓돌
    g.stone((0, -0.25, 0.80), (0.22, 0.10, 0.18), "k_deep", bevel=0.03, edges="tvb")  # 경첩 쇠
    g = m.geo("lever_handle", "handle")
    g.limb([(0, -0.27, 0.80), (0, -0.27, 1.42)], [0.05, 0.04], "k_bronze", roll=45, caps=(False, True))
    g = m.geo("glow_grip", "handle")
    g.lathe((0, -0.27, 1.38), [(0.0, 0.0), (0.09, 0.05), (0.09, 0.12), (0.0, 0.18)], "k_amber", sides=6, smooth=True, caps=(False, False))
    m.build()
    m.action("pull", 0.4, [
        (0.0, {"handle": {"r": (-28.6, 0, 0)}}),
        (0.28, {"handle": {"r": (64, 0, 0)}}),
        (0.4, {"handle": {"r": (57.3, 0, 0)}}),
    ])
    return m, [("pull", 0.4, "_pull")]


def work_fire():
    """불 지키는 주민의 아궁이(0122·0142): 돌 다섯을 반원으로 두른 낮은 화덕(앞 = -Y가 트임) + 재 + 장작 둘 + 불꽃(glow_fire, 뼈 fire —
    밑동 피벗. 게임이 크기를 준다: 꺼져 가는 불은 낮게, 다시 찾으면 살아난 불)."""
    import math
    m = C.Model("work_fire")
    m.bone("fire", (0, 0, 0.16))
    g = m.geo("fire_pit")
    g.lathe((0, 0, 0), [(0.30, 0.0), (0.27, 0.05)], "k_deep", sides=8, caps=(False, True))  # 재
    for i, a in enumerate((-120, -60, 0, 60, 120)):
        r = math.radians(a)
        h = 0.20 + 0.05 * (i % 2)
        g.stone((math.sin(r) * 0.33, math.cos(r) * 0.30, h / 2), (0.26, 0.19, h), "k_stone" if i % 2 else "k_dark", bevel=0.05,
                rot=(0, 0, -a), taper=(0.85, 0.85), drop=GROUND)
    g.limb([(-0.20, -0.06, 0.07), (0.16, 0.08, 0.13)], [0.05, 0.045], "k_wood", sides=5, caps=(True, True))  # 장작
    g.limb([(0.18, -0.10, 0.07), (-0.12, 0.10, 0.15)], [0.045, 0.04], "k_woodl", sides=5, caps=(True, True))
    g = m.geo("glow_fire", "fire")
    g.limb([(0.0, 0.0, 0.14), (0.0, 0.0, 0.22), (0.02, -0.01, 0.34), (0.0, 0.01, 0.46), (-0.02, 0.0, 0.56)],
           [0.11, 0.14, 0.10, 0.05, 0.0], ["k_ember", "k_amber", "k_amber", "k_flame"], sides=6, smooth=True)
    g.limb([(0.10, 0.04, 0.14), (0.12, 0.05, 0.22), (0.11, 0.04, 0.32)], [0.06, 0.06, 0.0], ["k_ember", "k_flame"], sides=5, smooth=True)
    m.build()
    return m, []


def hearth_lamp():
    """화로 곁의 등불(0402): 납작한 돌 하나 위의 얕은 질그릇 + 심지, 불꽃(glow_flame — 밑동 z 0.30, 게임이 빛깔과 크기를 준다).
    꺼진 자리에는 받침(lamp_dish)만 선다. 높이 0.62m — 화로(허리)보다 낮고 발목보다 높다."""
    m = C.Model("hearth_lamp")
    g = m.geo("lamp_dish")
    g.stone((0, 0, 0.07), (0.46, 0.42, 0.14), "k_stone", bevel=0.045, rot=(0, 0, 14), taper=(0.86, 0.86), drop=GROUND)
    g.lathe((0, 0, 0.14), [(0.08, 0.0), (0.17, 0.07), (0.185, 0.13), (0.15, 0.13), (0.10, 0.09)],
            ["k_chest", "k_chestl", "k_brass", "k_deep"], sides=8, smooth=True, caps=(False, True), cap_mat="k_deep")
    g.limb([(0, 0, 0.22), (0, 0, 0.31)], [0.022, 0.018], "k_dark", sides=4, caps=(False, True))  # 심지
    g = m.geo("glow_flame")
    g.limb([(0.0, 0.0, 0.29), (0.0, 0.0, 0.36), (0.012, -0.008, 0.46), (0.0, 0.0, 0.62)],
           [0.035, 0.075, 0.05, 0.0], ["k_core", "k_core", "k_core"], sides=6, smooth=True)
    m.build()
    return m, []


def work_jar():
    """물 모으는 주민의 항아리(0122·0142): 배가 부른 질항아리 0.44×0.56m(뼈 jar — 밑동 피벗. 게임이 기울인다: 엎어진 채 / 바로 세움)."""
    m = C.Model("work_jar")
    m.bone("jar", (0, 0, 0))
    g = m.geo("jar_geo", "jar")
    g.lathe((0, 0, 0), [(0.12, 0.0), (0.20, 0.10), (0.22, 0.28), (0.16, 0.44), (0.12, 0.50)], ["k_chest", "k_chest", "k_chestl", "k_chestl"],
            sides=8, smooth=True, caps=(True, False))
    g.lathe((0, 0, 0.50), [(0.12, 0.0), (0.155, 0.03), (0.155, 0.06), (0.11, 0.06)], "k_brass", sides=8, caps=(False, False))  # 아가리 테
    g.lathe((0, 0, 0.53), [(0.11, 0.0), (0.11, 0.01)], "k_deep", sides=8, caps=(False, True), cap_mat="k_deep")  # 속
    m.build()
    return m, []


STITCH_AT = (-0.30, 0.95)  # (x, z) — 찢긴 큰 조각과 꿰맨 한 장이 겹치는 자리: 두 벌 어느 쪽이 보여도 같은 곳에 한 번


def stitch_mark(g, y):
    """선 셋이 한 점에서 만나는 수(0315 K8 — lore saga 7절, nail 2장 할매의 이름 없는 실뜨기 무늬): 천 앞면에 한 군데만.
    문장이 아니라 생활의 무늬 — 땀과 같은 실 색이다."""
    x, z = STITCH_AT
    for turn in (0, 60, -60):
        g.box((x, y, z), (0.014, 0.01, 0.15), "k_wood", rot=(0, turn, 0), drop=("+y", "+x", "-x", "+z", "-z"), top=False)  # 앞면만


def work_tent():
    """꿰매는 주민의 천막 틀(0122·0142): 장대 둘 + 줄 + 천. 천은 두 벌 — 찢어져 늘어진 두 조각(뼈 torn)과 꿰맨 한 장(뼈 whole, 가운데 꿰맨 자국).
    게임이 하나만 보인다(다시 찾으면 꿰매져 있다). 앞 = -Y."""
    m = C.Model("work_tent")
    m.bone("torn", (0, 0, 1.15))
    m.bone("whole", (0, 0, 1.15))
    g = m.geo("tent_poles")
    for sx in (1, -1):
        g.limb([(0.57 * sx, 0, 0.0), (0.55 * sx, 0, 0.62), (0.56 * sx, 0, 1.24)], [0.05, 0.045, 0.04], "k_wood", sides=5, caps=(False, True))
        g.stone((0.57 * sx, 0, 0.05), (0.22, 0.20, 0.10), "k_dark", bevel=0.03, drop=GROUND)  # 장대를 누른 돌
    g.limb([(-0.56, 0, 1.18), (0.0, 0, 1.13), (0.56, 0, 1.18)], [0.018, 0.018, 0.018], "k_deep", sides=3)  # 줄
    g = m.geo("cloth_torn", "torn")
    g.stone((-0.30, 0, 0.98), (0.50, 0.035, 0.34), "k_cloth", bevel=0.0, rot=(0, 5, 0), taper=(1.0, 1.0))
    g.stone((0.33, 0, 0.84), (0.42, 0.035, 0.26), "k_clothd", bevel=0.0, rot=(0, -14, 0), pivot=(0.54, 0, 1.15))
    stitch_mark(g, -0.024)
    g = m.geo("cloth_whole", "whole")
    g.stone((0, 0, 0.90), (1.08, 0.035, 0.50), "k_cloth", bevel=0.0)
    g.stone((0.04, -0.022, 0.90), (0.03, 0.01, 0.46), "k_clothd", bevel=0.0, rot=(0, 9, 0))  # 꿰맨 자국
    for z in (0.74, 0.86, 0.98, 1.08):
        g.stone((0.04 + (z - 0.90) * 0.16, -0.026, z), (0.10, 0.01, 0.018), "k_wood", bevel=0.0)  # 땀
    stitch_mark(g, -0.026)
    m.build()
    return m, []


def dirt_mound():
    """서막 숲 깨어난 빈터 곁의 작은 흙더미(0315 K2 — lore saga 7절, nail 1장 마지막 그림 "작은 흙더미가 하나 생겼다"):
    두더지가 밀어 올린 둔덕 지름 0.7m · 높이 0.28m + 굴러 나온 흙덩이 셋. 어떤 답도 가리키지 않는다 — 둔덕일 뿐."""
    m = C.Model("dirt_mound")
    g = m.geo("mound")
    g.lathe((0, 0, 0), [(0.36, 0.0), (0.31, 0.08), (0.21, 0.18), (0.09, 0.26), (0.0, 0.28)], "k_bronze", sides=9, smooth=True,
            caps=(False, False), squash=(1.0, 0.85))
    for c, sz, turn in (((0.40, -0.10, 0.04), 0.09, 20), ((-0.30, -0.26, 0.035), 0.075, -15), ((0.10, 0.36, 0.03), 0.065, 40)):
        g.stone(c, (sz, sz * 0.9, sz * 0.8), "k_wood", bevel=0.02, rot=(0, 0, turn), drop=GROUND)
    m.build()
    return m, []


def burrow_door(bell):
    """떠난 마을 위쪽 거주지의 집 문(0315 K3 — lore saga 7절): 벽에 붙은 널문 0.84×1.32m + 설주 돌 둘 · 상인방 · 문지방.
    문 곁(앞에서 보아 오른쪽, +X)에 방울을 거는 쇠 고리 — 방울은 없다. `bell`이면 한 집만 녹슨 작은 방울이 남았다(2장 길머리 방울).
    원점 = 벽 앞면의 바닥, 앞 = -Y(게임의 +z — 거주지 북쪽 벽에 붙어 화면 쪽을 본다)."""
    m = C.Model("burrow_door_bell" if bell else "burrow_door")
    g = m.geo("door")
    g.stone((0, -0.13, 0.04), (1.04, 0.26, 0.08), "k_stone", bevel=0.02, edges="t", drop=GROUND)  # 문지방
    for sx in (1, -1):
        g.stone((0.51 * sx, -0.07, 0.72), (0.16, 0.14, 1.36), "k_stone", bevel=0.03, edges="v", drop=GROUND)  # 설주
    g.stone((0, -0.07, 1.46), (1.18, 0.16, 0.18), "k_light", bevel=0.03, edges="tv")  # 상인방
    for x, mat in ((-0.29, "k_wood"), (0.0, "k_woodl"), (0.29, "k_wood")):
        g.box((x, -0.04, 0.72), (0.28, 0.05, 1.28), mat, drop=("+y", "-z"), top=False)  # 널
    for z in (0.40, 1.04):
        g.box((0, -0.07, z), (0.84, 0.02, 0.08), "k_deep", drop=("+y",), top=False)  # 띠
    g.box((0.26, -0.08, 0.74), (0.05, 0.03, 0.05), "k_bronzel", drop=("+y",))  # 손잡이
    # 방울 고리: 벽에 박은 판 + 앞으로 나온 쇠 + 아래로 굽은 끝.
    hx = 0.76
    g.box((hx, -0.02, 1.24), (0.09, 0.04, 0.15), "k_deep", drop=("+y",))
    g.limb([(hx, -0.03, 1.25), (hx, -0.24, 1.25)], [0.022, 0.022], "k_deep", sides=4, caps=(False, True))
    g.limb([(hx, -0.24, 1.25), (hx, -0.27, 1.18), (hx, -0.23, 1.13)], [0.02, 0.018, 0.0], "k_deep", sides=4)
    if bell:
        # 녹슨 작은 방울(입술 z 1.00): 녹빛 몸 + 어두운 속 — 치는 물건이지만 아무도 치지 않는다.
        g.lathe((hx, -0.24, 1.00), [(0.075, 0.0), (0.07, 0.025), (0.055, 0.085), (0.0, 0.12)], "k_chest", sides=8, smooth=True,
                caps=(False, False))
        g.lathe((hx, -0.24, 1.00), [(0.065, 0.0), (0.065, 0.005)], "k_deep", sides=8, caps=(True, False), cap_mat="k_deep")
    m.build()
    return m, []


def _turned(p, rot, pivot):
    """점 p를 pivot 둘레로 rot(도, XYZ)만큼 돌린다 — `Geo`의 rot · pivot과 같은 셈(감은 실을 물건과 같이 기울인다)."""
    from mathutils import Euler, Vector
    import math
    R = Euler([math.radians(a) for a in rot], "XYZ").to_matrix()
    v = Vector(pivot) + R @ (Vector(p) - Vector(pivot))
    return (v.x, v.y, v.z)


def wind(g, c, radii, z0, z1, turns, thick=0.02, phase=0.0, mat="k_rootl", seg=8, rot=(0, 0, 0), pivot=None):
    """실 한 가닥을 물건 둘레에 감는다(0392 7절 — 실이 쥔 것): c를 지나는 세로축 둘레를 z0에서 z1까지 `turns`바퀴 도는 나선.
    radii = (x 반지름, y 반지름) — 납작한 것(바퀴)은 타원으로 감는다. 세모 단면(각진 것 = 뿌리 · 실, 0037)."""
    import math
    n = max(4, int(turns * seg))
    pts = []
    for i in range(n + 1):
        t = i / n
        a = phase + t * turns * math.tau
        q = (c[0] + radii[0] * math.cos(a), c[1] + radii[1] * math.sin(a), z0 + (z1 - z0) * t)
        pts.append(_turned(q, rot, pivot or c))
    g.limb(pts, [thick] * len(pts), mat, sides=3)
    return pts[0], pts[-1]


def strands(g, ties, thick=0.02, mat="k_root"):
    """바닥에서 올라온 가닥들(0392 7절): (바닥 자리 x·y, 물건에 닿는 점)마다 땅에서 솟아 물건을 타 넘는 한 줄. **물건은 땅에 놓여 있고**
    가닥은 **땅을 기어 와** 발치에서 꺾여 오른다 — 물건을 들어 올린 긴 가닥 · 허공을 건너는 가닥은 게임 크기에서 다리(거미)로 읽혔다(화면
    판정, 0392 9절 9)."""
    for k, ((fx, fy), top) in enumerate(ties):
        # 땅을 기어 와 물건의 발치에서 꺾여 벽을 타고 오른다 — 허공을 건너는 팔(다리)이 없다.
        foot = (top[0] * 1.12 + fx * 0.10, top[1] * 1.12 + fy * 0.10, 0.03)
        g.limb([(fx, fy, 0.0), ((fx + foot[0]) * 0.5, (fy + foot[1]) * 0.5, 0.025), foot, top], [thick * 1.5, thick * 1.5, thick * 1.2, thick * 0.9],
               mat, sides=3, roll=25 * k)


def held_bucket():
    """실이 쥔 것 — 양동이(0392 7절 · 9절 9, 뿌리 아래의 방 3 — 물길 곁): 바닥에서 솟은 가닥이 땅에 놓인 빈 나무 양동이를 타 넘어 감고 있다, 높이 약 0.45m(게임이 `HELD_SCALE`배로 그린다).
    새긴 돌의 자리에 놓이지만 글이 없다 — 빛나는 것은 감은 실(glow_thread — 곁에 서면 게임이 밝힌다)뿐. 앞 = -Y. 메시(Meshy) 없이 이
    스크립트로 엮었다: 통 널(돌린 꼴 열 모) + 놋쇠 띠 둘 + 떨어진 손잡이 + 속의 어둠(비어 있다)."""
    m = C.Model("held_bucket")
    c, rot = (0.0, 0.0, 0.035), (9, -12, 0)
    g = m.geo("held_bucket")
    g.lathe(c, [(0.165, 0.0), (0.215, 0.40)], "k_wood", sides=10, rot=rot, caps=(True, False), cap_mat="k_droot")  # 통 널
    g.lathe((c[0], c[1], c[2] + 0.34), [(0.19, 0.0), (0.19, 0.01)], "k_deep", sides=10, rot=rot, pivot=c, caps=(True, False), cap_mat="k_deep")  # 속(비어 있다)
    g.lathe((c[0], c[1], c[2] + 0.40), [(0.185, 0.0), (0.225, 0.0), (0.225, 0.025), (0.185, 0.025)], "k_woodl", sides=10, rot=rot, pivot=c,
            caps=(False, False))  # 아가리 테
    for z in (0.07, 0.27):
        r = 0.165 + 0.05 * z / 0.40 + 0.012
        g.lathe((c[0], c[1], c[2] + z), [(r, 0.0), (r, 0.045)], "k_bronze", sides=10, rot=rot, pivot=c, caps=(False, False))  # 띠
    # 손잡이: 한쪽 귀에서 빠져 아래로 늘어졌다.
    g.limb([_turned(q, rot, c) for q in [(0.22, 0, c[2] + 0.38), (0.30, 0.02, c[2] + 0.28), (0.31, 0.03, c[2] + 0.10), (0.27, 0.02, c[2] + 0.0)]],
           [0.014] * 4, "k_bronzel", sides=3)
    g = m.geo("held_roots")
    strands(g, [((-0.36, -0.17), (-0.20, -0.08, 0.40)), ((0.31, -0.26), (0.17, -0.14, 0.38)), ((0.38, 0.16), (0.21, 0.08, 0.42)),
                ((-0.23, 0.33), (-0.12, 0.18, 0.44)), ((0.03, -0.40), (0.0, -0.21, 0.36)), ((0.08, 0.38), (0.05, 0.21, 0.45))], thick=0.024)
    g = m.geo("glow_thread")
    wind(g, c, (0.245, 0.245), c[2] + 0.02, c[2] + 0.36, 2.6, phase=0.4, rot=rot)
    wind(g, c, (0.25, 0.25), c[2] + 0.30, c[2] - 0.02, 1.7, phase=2.3, rot=rot, thick=0.016)
    wind(g, c, (0.20, 0.20), c[2] - 0.04, c[2] + 0.04, 1.2, phase=1.0, rot=rot, thick=0.024)  # 밑동을 쥔 고리
    m.build()
    return m, []


def held_shard():
    """실이 쥔 것 — 종 조각(0392 7절 · 9절 9, 방 1 — 바닥의 종 조각 곁): 깨진 종 벽 한 쪽(입술 테가 남은 굽은 청동 널 넷, 윗변은 들쭉날쭉)을
    가닥이 땅에 세운 채 타 넘어 감고 있다, 높이 약 0.6m(게임이 `HELD_SCALE`배로 그린다). 추가 없다 — 울리지 않는다. 빛나는 것은 감은 실(glow_thread)뿐. 앞 = -Y."""
    import math
    m = C.Model("held_shard")
    c, rot = (0.0, 0.0, 0.21), (-8, 0, 14)
    g = m.geo("held_shard")
    R = 0.36
    # 굽은 벽: 널 다섯이 종의 둘레를 따라 돌고(바깥 = 앞), 아래로 갈수록 벌어진다(종의 치마). 윗변은 깨져 들쭉날쭉.
    for a, h, tip in ((-44, 0.26, 0.55), (-22, 0.44, 0.7), (0, 0.56, 0.5), (22, 0.38, 0.75), (44, 0.22, 0.5)):
        ra = math.radians(a)
        x, y = R * math.sin(ra), R - R * math.cos(ra)
        mid = _turned((x, y, c[2] - 0.16 + h / 2), rot, c)
        g.stone(mid, (0.15, 0.04, h), "k_bronzel", bevel=0.014, rot=(rot[0] + 10, rot[1], rot[2] + a), taper=(tip, 0.8), edges="tv")
        back = _turned((x * 0.93, y + 0.03, c[2] - 0.16 + h * 0.45), rot, c)
        g.stone(back, (0.13, 0.02, h * 0.8), "k_deep", bevel=0.0, rot=(rot[0] + 10, rot[1], rot[2] + a))  # 속(그늘)
        lip = _turned((x * 1.07, y - 0.035, c[2] - 0.17), rot, c)
        g.stone(lip, (0.165, 0.06, 0.06), "k_bronze", bevel=0.016, rot=(rot[0], rot[1], rot[2] + a), edges="tvb")  # 입술 테
    # 띠(종의 어깨 아래 장식 줄)와 금.
    for a in (-22, 0, 22):
        ra = math.radians(a)
        band = _turned((R * math.sin(ra) * 0.97, R - R * math.cos(ra) - 0.03, c[2] + 0.12), rot, c)
        g.stone(band, (0.15, 0.022, 0.03), "k_bronze", bevel=0.0, rot=(rot[0] + 10, rot[1], rot[2] + a))
    g.limb([_turned(q, rot, c) for q in [(0.06, -0.045, c[2] - 0.15), (0.10, -0.05, c[2]), (0.07, -0.05, c[2] + 0.14)]], [0.014, 0.011, 0.0], "k_deep",
           sides=3)
    g = m.geo("held_roots")
    strands(g, [((-0.42, -0.16), (-0.24, 0.02, 0.26)), ((0.40, -0.20), (0.24, 0.02, 0.24)), ((0.30, 0.34), (0.13, 0.14, 0.40)),
                ((-0.28, 0.36), (-0.13, 0.14, 0.44)), ((0.0, -0.40), (0.0, -0.06, 0.50))], thick=0.024)
    g = m.geo("glow_thread")
    wind(g, (0.0, 0.10, c[2]), (0.36, 0.16), c[2] - 0.12, c[2] + 0.30, 2.4, phase=0.9, rot=rot, pivot=c)
    wind(g, (0.0, 0.10, c[2]), (0.35, 0.15), c[2] + 0.20, c[2] - 0.15, 1.6, phase=3.0, rot=rot, pivot=c, thick=0.016)
    m.build()
    return m, []


def held_wheel():
    """실이 쥔 것 — 수레바퀴(0392 7절 · 9절 9, 방 2 — 레일 곁): 살 여섯의 나무 바퀴(지름 0.84m, 쇠 테)를 가닥이 땅에 비스듬히 세운 채 타 넘어 감고 있다,
    높이 약 0.8m(게임이 `HELD_SCALE`배로 그린다). 살 사이로도 실이 지난다 — 돌지 않는다. 빛나는 것은 감은 실(glow_thread)뿐. 앞 = -Y(바퀴의 낯이 앞을 본다)."""
    import math
    m = C.Model("held_wheel")
    c = (0.0, 0.0, 0.385)  # 아래 테가 땅에 조금 묻혔다
    rot = (90 - 20, 0, -24)  # 돌린 꼴의 축(+Z)을 앞뒤(Y)로 눕히고, 조금 젖히고 튼다
    g = m.geo("held_wheel")
    g.lathe((c[0], c[1], c[2] - 0.035), [(0.34, 0.0), (0.40, 0.0), (0.40, 0.07), (0.34, 0.07), (0.34, 0.0)], "k_wood", sides=12, rot=rot, pivot=c,
            caps=(False, False))  # 테(나무)
    g.lathe((c[0], c[1], c[2] - 0.04), [(0.40, 0.0), (0.42, 0.0), (0.42, 0.08), (0.40, 0.08)], "k_bronze", sides=12, rot=rot, pivot=c,
            caps=(False, False))  # 쇠 테
    g.lathe((c[0], c[1], c[2] - 0.06), [(0.0, 0.0), (0.075, 0.0), (0.075, 0.12), (0.0, 0.12)], "k_woodl", sides=6, rot=rot, pivot=c,
            caps=(False, False))  # 바퀴통
    for k in range(6):
        a = math.radians(60 * k + 15)
        tip = _turned((c[0] + 0.345 * math.cos(a), c[1] + 0.345 * math.sin(a), c[2]), rot, c)
        hub = _turned((c[0] + 0.06 * math.cos(a), c[1] + 0.06 * math.sin(a), c[2]), rot, c)
        g.limb([hub, tip], [0.026, 0.022], "k_woodl", sides=4)  # 살
    g = m.geo("held_roots")
    strands(g, [((-0.50, -0.16), (-0.33, 0.0, 0.52)), ((0.48, -0.20), (0.31, -0.04, 0.50)), ((0.36, 0.30), (0.20, 0.14, 0.62)),
                ((-0.34, 0.34), (-0.18, 0.14, 0.64)), ((0.0, -0.36), (0.0, -0.04, 0.40)), ((0.08, 0.44), (0.02, 0.20, 0.76))], thick=0.024)
    g = m.geo("glow_thread")
    # 바퀴는 납작하다: 낯(반지름 0.45)과 두께(0.08)를 타원으로 감는다 — 감는 축은 바퀴의 낯 위(돌리기 전의 +Y)라 축을 눕혀 감는다.
    flat = (rot[0] - 90, rot[1], rot[2])
    wind(g, c, (0.455, 0.10), c[2] - 0.30, c[2] + 0.30, 2.5, phase=0.3, rot=flat, seg=12, thick=0.018)
    wind(g, c, (0.45, 0.095), c[2] + 0.22, c[2] - 0.34, 1.75, phase=2.0, rot=flat, seg=12, thick=0.014)
    wind(g, (c[0], c[1], c[2]), (0.11, 0.11), c[2] - 0.09, c[2] + 0.09, 1.5, rot=rot, pivot=c, thick=0.018)  # 바퀴통을 쥔 고리
    m.build()
    return m, []


PROPS = {
    "wall_segment": wall_segment,
    "pillar_broken": pillar_broken,
    "root_clump": root_clump,
    "brazier": brazier,
    "hearth": hearth,
    "gate": gate,
    "arch_ruin": arch_ruin,
    "core_crystal": core_crystal,
    "bell": bell,
    "rubble": rubble,
    "chest": chest,
    "stone_tablet": stone_tablet,
    "lever": lever,
    "work_fire": work_fire,
    "hearth_lamp": hearth_lamp,
    "work_jar": work_jar,
    "work_tent": work_tent,
    "dirt_mound": dirt_mound,
    "burrow_door": lambda: burrow_door(False),
    "burrow_door_bell": lambda: burrow_door(True),
    "held_bucket": held_bucket,
    "held_shard": held_shard,
    "held_wheel": held_wheel,
}


def build_one(name, models_dir=C.MODELS_DIR, preview_dir=C.PREVIEW_DIR):
    m, extra = PROPS[name]()
    path = m.export(models_dir)
    m.preview(os.path.join(preview_dir, f"{name}.png"), None, 0.0)
    for act, t, suffix in extra:
        m.preview(os.path.join(preview_dir, f"{name}{suffix}.png"), act, t)
    return path


def build(models_dir=C.MODELS_DIR, preview_dir=C.PREVIEW_DIR, only=None):
    return [build_one(n, models_dir, preview_dir) for n in PROPS if not only or n in only]


if __name__ == "__main__":
    argv = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
    build(only=[a for a in argv if a in PROPS] or None)
