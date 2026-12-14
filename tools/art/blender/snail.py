"""소리 삼키는 달팽이(울림이 머무는 곳의 필드 보스 — 0384 7절, 몸 0385).

Meshy 몸 — 귓바퀴 같은 큰 나선 껍질(바랜 푸른 잿빛, 짙은 나선 띠)의 입구가 옆을 보고, 그 안 깊이 호박빛(삼킨 소리 — glow_shell).
껍질 밑의 부드러운 잿빛 라벤더 몸(발), 앞의 둥근 머리, 짧은 눈자루 끝의 졸린 호박빛 눈 둘, 껍질의 감긴 자리에서 땅으로 내려온
보라 뿌리. 높이 1.8m · 길이 2.2m. 원본 `tools/art/sources/meshy/snail_v1.glb`(나노바나나 그림
`tools/art/sources/ai/knellroot/snail_v1_front.png` → Meshy API v2 `meshy-t2` + `meshy-n1`, 삼각형 3,500) →
`meshy_convert.py ... 1.8 4200 256`(줄이지 않고 통과). 부위가 떨어진 덩이(12개)로 와서 덩이째 나눈다: 껍질 · 몸(발과 머리) ·
눈자루 둘 · 눈알 둘 · 뿌리 여섯. 몸 덩이의 앞(머리)만 자리로 가른다 — 고개를 든다.

**껍질에 숨지 않는다**(0384 7절 — 집 진 집게와 겹치지 않게): 동작은 껍질째 비틀어 쓸고, 몸을 늘여 미끄러지고, 머리를 젖혔다 내뱉는다.
판 위에서 삼키는 것은 렌더 · 이펙트의 몫(사건 `PlateSwallow`)이라 동작이 없다.

뼈: root → body(발 — 늘이고 줄이기) · shell(껍질의 밑 가운데 — 비틀기 · 들썩임) → roots(껍질에서 땅으로) · head(목) → eye_l · eye_r
(눈자루 밑). 껍질 · 머리는 발의 늘이기를 물려받지 않게 root에 단다. 캐릭터의 왼쪽 = +X, 앞 = -Y.

동작(길이는 `species::SNAIL`의 수에 맞춘다): idle 2.4↻ · walk 1.6↻(기기 — 1.4 m/s) · slam 1.5(껍질 쓸기 — 예고 0.9: 정점 0.9 ·
맞음 1.0) · charge_windup 0.9(판에서 미끄러져 나오기 전 몸을 뒤로 모은다 — `charge_tele`) · charge 0.5↻(늘인 몸으로 미끄러진다) ·
wave 1.6(내뱉는 고리 — 정점 1.0 · 맞음 1.12: 머리를 젖혀 껍질이 부풀었다 둘레로 내뱉는다) · recover 1.1(`recover`) · hurt 0.4 ·
wake 2.4(0 = 엎드려 판 위에 앉은 것 — 머리 · 눈자루가 껍질 밑으로 들었다, 끝 = 선다). 2단계 전환은 렌더가 wake를 거꾸로 튼다(0133).

    blender --background --python tools/art/blender/snail.py
"""
import colorsys
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as C  # noqa: E402
import hermit as H  # noqa: E402  (덩이 나누기 · GLB 삼각형 읽기를 같이 쓴다)

NAME = "snail"

MESHY_LOW = os.path.join(C.REPO, "tools", "art", "sources", "meshy", "snail_v1_low.glb")
MESHY_PARTS = {"body_geo": "body", "head_geo": "head", "shell_geo": "shell", "glow_shell": "shell", "roots_geo": "roots",
               "eye_l_geo": "eye_l", "eye_r_geo": "eye_r", "glow_eye_l": "eye_l", "glow_eye_r": "eye_r"}
# 치수(줄인 메시의 자리 — 높이 1.8m, 앞 = -Y, 캐릭터 왼쪽 = +X): 껍질 x ±0.55 · y -0.91…1.02 · z 0…1.8, 몸 y -1.15…0.94 · z 0…0.75,
# 눈자루 x ±0.22 · y -0.88 · z 0.64…0.88, 눈알 z 0.84…1.01.
BODY_PIVOT = (0.0, 0.0, 0.0)
SHELL_PIVOT = (0.0, 0.1, 0.55)
HEAD_PIVOT = (0.0, -0.5, 0.3)  # 목(껍질 앞 아래)
EYE_PIVOT = (0.22, -0.86, 0.64)  # 왼 눈자루 밑(오른쪽은 x 반대)
HEAD_Y = -0.55  # 몸 덩이 가운데 이보다 앞이고
HEAD_Z = 0.12  # 이보다 높으면 머리(발바닥 가장자리는 몸에 남는다)
SHELL_N = 1200  # 이보다 큰 덩이 가운데 높은 것 = 껍질
GREY_K = 0.8  # 잿빛 몸 · 껍질을 조금 어둡게(집게 0.8 꼴 — 미리보기는 블렌더 빛이라 더 어둡다, 게임은 텍스처 색)
GREY_SAT = 0.2


def _amber(h, s, v):
    return 0.03 < h < 0.16 and s > 0.4 and v > 0.45


def _island_part(n, lo, hi, hsv):
    cx = (lo[0] + hi[0]) / 2
    side = "l" if cx > 0 else "r"
    if hsv[1] > 0.3 and 0.7 < hsv[0] < 0.86:
        return "roots_geo"
    if n > SHELL_N and hi[2] > 1.2:
        return "shell_geo"
    if n > SHELL_N:
        return "body_geo"
    if lo[2] > 0.55 and hi[1] < -0.7:  # 눈자루 · 눈알(머리 위 앞)
        return f"eye_{side}_geo"
    return "body_geo"


def _build_lookup(path):
    tris = H._triangles(path)
    cols = C.face_colors(path)
    assert len(tris) == len(cols), (len(tris), len(cols))
    H.LOOKUP.clear()
    count = {}
    for isl in H._islands(tris):
        pts = [p for t in isl for p in tris[t]]
        lo = [min(p[a] for p in pts) for a in range(3)]
        hi = [max(p[a] for p in pts) for a in range(3)]
        rgb = [colorsys.hsv_to_rgb(*cols[t][1]) for t in isl]
        hsv = colorsys.rgb_to_hsv(*[sum(c) / len(rgb) for c in zip(*rgb)])
        part = _island_part(len(isl), lo, hi, hsv)
        for t in isl:
            c, (h, s, v) = cols[t]
            p = part
            if part == "shell_geo" and _amber(h, s, v):
                p = "glow_shell"
            elif part.startswith("eye_") and _amber(h, s, v):
                p = "glow_" + part[:-4]
            elif part == "body_geo" and c[1] < HEAD_Y and c[2] > HEAD_Z:
                p = "head_geo"
            H.LOOKUP.setdefault(H._key(c), []).append((c, p))
            count[p] = count.get(p, 0) + 1
    return count


def k(**bones):
    return bones


def with_(base, **more):
    out = dict(base)
    out.update(more)
    return out


def eyes(rx=0.0, rz=0.0, s=1.0, spread=0.0):
    """눈자루 둘: rx = 젖히기(도, + = 뒤로), rz = 좌우로 돌림, s = 길이(움츠리면 작다), spread = 벌리기(도)."""
    return {"eye_l": {"r": (rx, -spread, rz), "s": s}, "eye_r": {"r": (rx, spread, rz), "s": s}}


REST = k(root={"l": (0, 0, 0), "r": (0, 0, 0)}, body={"r": (0, 0, 0), "s": (1, 1, 1)}, shell={"r": (0, 0, 0), "s": (1, 1, 1)},
         head={"r": (0, 0, 0)}, **eyes())


def acts(m):
    # 쉼 2.4↻: 껍질이 숨처럼 아주 조금 부풀고(삼킨 소리가 안에서 운다), 눈자루가 따로 흔들린다.
    m.action("idle", 2.4, [
        (0.0, with_(REST)),
        (0.8, with_(REST, shell={"r": (1.5, 0, 0), "s": (1.02, 1.02, 1.02)}, head={"r": (-3, 0, 4)},
                    eye_l={"r": (-6, 0, 8)}, eye_r={"r": (-2, 0, 4)})),
        (1.6, with_(REST, shell={"r": (0.5, 0, 0), "s": (1.0, 1.0, 1.0)}, head={"r": (-1, 0, -3)},
                    eye_l={"r": (2, 0, -4)}, eye_r={"r": (-6, 0, -8)})),
    ], loop=True)

    # 기기 1.6↻: 발이 앞뒤로 늘었다 줄며(물결) 머리가 먼저 나가고 껍질은 한 박자 늦게 끌려온다(0173 — 온몸으로).
    walk = []
    n = 8
    for i in range(n):
        t = 1.6 * i / n
        ph = 2 * math.pi * i / n
        stretch = 1.0 + 0.07 * math.sin(ph)
        walk.append((t, with_(REST, body={"s": (1.0 - 0.03 * math.sin(ph), stretch, 1.0 - 0.04 * math.sin(ph))},
                              head={"r": (-4 * math.sin(ph), 0, 3 * math.sin(ph * 0.5))},
                              shell={"r": (2.5 * math.sin(ph - 1.2), 2.0 * math.sin(ph * 0.5), 0), "l": (0, 0.04 * math.sin(ph - 1.2), 0.02 * abs(math.sin(ph)))},
                              **eyes(rx=-6 * math.sin(ph), rz=5 * math.sin(ph * 0.5)))))
    m.action("walk", 1.6, walk, loop=True)

    # 껍질 쓸기 1.5(`Atk::Slam` — 앞 120° 부채꼴, 정점 0.9 · 맞음 1.0): 몸을 왼쪽으로 틀며 껍질을 감아 올렸다가 오른쪽으로 크게 휘둘러
    # 앞을 가로지른다. 머리는 반대로 버틴다.
    wind = with_(REST, root={"r": (0, 0, 34)}, shell={"r": (-6, -10, 20), "l": (0, 0, 0.06)}, body={"s": (1.04, 0.96, 0.96)},
                 head={"r": (-8, 0, -20)}, **eyes(rx=-10, rz=-18))
    m.action("slam", 1.5, [
        (0.0, REST),
        (0.6, wind),
        (0.9, with_(wind, root={"r": (0, 0, 42)}, shell={"r": (-8, -12, 26), "l": (0, 0, 0.08)})),
        (1.0, with_(REST, root={"r": (0, 0, -40)}, shell={"r": (6, 12, -30), "l": (0, 0, -0.02)}, body={"s": (1.06, 1.0, 0.92)},
                    head={"r": (6, 0, 18)}, **eyes(rx=14, rz=20))),
        (1.2, with_(REST, root={"r": (0, 0, -46)}, shell={"r": (4, 8, -22)}, head={"r": (4, 0, 14)}, **eyes(rx=8, rz=14))),
        (1.5, REST),
    ], linear=(0.9,))

    # 미끄러져 들이받기: 예고 0.9 동안 몸을 뒤로 모아 웅크리고(머리를 낮춘다), 돌진하는 동안 몸을 길게 늘여 머리를 앞으로 내민다.
    crouch = with_(REST, body={"s": (1.06, 0.86, 0.9)}, shell={"r": (-8, 0, 0), "l": (0, 0.12, -0.04)}, head={"r": (14, 0, 0), "l": (0, 0.1, -0.06)},
                   **eyes(rx=20, s=0.8))
    m.action("charge_windup", 0.9, [
        (0.0, REST),
        (0.5, crouch),
        (0.9, with_(crouch, body={"s": (1.08, 0.82, 0.88)}, shell={"r": (-10, 0, 0), "l": (0, 0.16, -0.05)})),
    ])
    slide = with_(REST, body={"s": (0.92, 1.22, 0.9)}, shell={"r": (6, 0, 0), "l": (0, 0.06, -0.03)}, head={"r": (18, 0, 0), "l": (0, -0.18, -0.04)},
                  **eyes(rx=34, s=0.9))
    m.action("charge", 0.5, [
        (0.0, slide),
        (0.25, with_(slide, body={"s": (0.9, 1.26, 0.88)}, shell={"r": (4, 3, 0), "l": (0, 0.07, -0.02)})),
    ], loop=True)
    # 쉼 1.1(`recover` — 판 밖에서 멈춘 틈): 늘인 몸이 털썩 줄어들고 껍질이 앞으로 쏠렸다 돌아온다, 눈자루가 어질어질.
    m.action("recover", 1.1, [
        (0.0, slide),
        (0.2, with_(REST, body={"s": (1.08, 0.9, 0.92)}, shell={"r": (10, 0, 0)}, head={"r": (10, 0, 0)}, **eyes(rx=10, rz=16))),
        (0.55, with_(REST, shell={"r": (-3, 0, 0)}, head={"r": (-4, 0, 0)}, **eyes(rx=-6, rz=-14))),
        (0.85, with_(REST, **eyes(rz=8))),
        (1.1, REST),
    ])

    # 내뱉는 고리 1.6(`Atk::Wave` — 정점 1.0 · 맞음 1.12): 머리를 높이 젖히고 껍질이 부풀어 오르며(삼킨 소리가 차오른다) 버티다가
    # 껍질째 땅으로 내리눌러 둘레로 내뱉는다.
    swell = with_(REST, body={"s": (0.96, 0.96, 1.08)}, shell={"r": (-6, 0, 0), "s": (1.1, 1.1, 1.1), "l": (0, 0, 0.1)},
                  head={"r": (-30, 0, 0), "l": (0, 0, 0.12)}, **eyes(rx=-24, spread=10))
    m.action("wave", 1.6, [
        (0.0, REST),
        (0.6, swell),
        (1.0, with_(swell, shell={"r": (-8, 0, 0), "s": (1.14, 1.14, 1.14), "l": (0, 0, 0.14)})),
        (1.12, with_(REST, body={"s": (1.1, 1.06, 0.82)}, shell={"r": (4, 0, 0), "s": (0.94, 0.94, 0.94), "l": (0, 0, -0.08)},
                     head={"r": (22, 0, 0), "l": (0, 0, -0.06)}, **eyes(rx=26, spread=-6, s=0.85))),
        (1.3, with_(REST, body={"s": (1.06, 1.04, 0.9)}, shell={"r": (2, 0, 0), "l": (0, 0, -0.05)}, head={"r": (12, 0, 0)},
                    **eyes(rx=14))),
        (1.6, REST),
    ], linear=(1.0,))

    # 맞음 0.4: 몸이 움찔 줄고 눈자루가 움츠러든다(숨지는 않는다 — 껍질로 들어가지 않는다).
    m.action("hurt", 0.4, [
        (0.0, REST),
        (0.1, with_(REST, body={"s": (1.04, 0.94, 0.9)}, shell={"r": (-6, 5, 0), "l": (0, 0.06, 0)}, head={"r": (-12, 0, 8)},
                    **eyes(rx=30, s=0.7, spread=-8))),
        (0.4, REST),
    ])

    # 깨어남 2.4(0 = 판 위에 엎드려 앉은 것: 머리를 껍질 밑으로 숙이고 눈자루를 움츠렸다) → 눈자루가 하나씩 나오고 → 머리를 든다.
    down = with_(REST, body={"s": (1.06, 0.94, 0.86)}, shell={"r": (4, 0, 0), "l": (0, 0, -0.05)}, head={"r": (30, 0, 0), "l": (0, 0.16, -0.1)},
                 **eyes(rx=40, s=0.35))
    m.action("wake", 2.4, [
        (0.0, down),
        (0.8, down),
        (1.1, with_(down, eye_l={"r": (10, 0, 6), "s": 0.9})),
        (1.4, with_(down, eye_l={"r": (-6, 0, 12), "s": 1.0}, eye_r={"r": (10, 0, -6), "s": 0.9})),
        (1.9, with_(REST, head={"r": (-8, 0, 0)}, shell={"r": (-2, 0, 0)}, **eyes(rx=-10, spread=6))),
        (2.4, REST),
    ])


def make():
    count = _build_lookup(MESHY_LOW)
    print("[snail] part tris", dict(sorted(count.items())))
    m = C.Model(NAME)
    m.bone("root", (0, 0, 0))
    m.bone("body", BODY_PIVOT, "root")
    # 껍질 · 머리는 발(body)의 늘이기를 물려받지 않게 root에 단다 — 발만 늘고 준다.
    m.bone("shell", SHELL_PIVOT, "root")
    m.bone("roots", (0, 0.4, 0.3), "shell")
    m.bone("head", HEAD_PIVOT, "root")
    x, y, z = EYE_PIVOT
    m.bone("eye_l", (x, y, z), "head")
    m.bone("eye_r", (-x, y, z), "head")
    m.external(MESHY_LOW, H.classify, MESHY_PARTS)
    C.darken_grey(m.ext_img, GREY_K, GREY_SAT)
    m.build()
    acts(m)
    return m


PREVIEWS = [("idle", 0.0, ""), ("wave", 1.0, "_wave")]
CHECK = [("idle", 0.0), ("walk", 0.4), ("walk", 1.2), ("slam", 0.9), ("slam", 1.0), ("charge_windup", 0.9), ("charge", 0.0),
         ("wave", 1.0), ("wave", 1.12), ("recover", 0.2), ("hurt", 0.1), ("wake", 0.0), ("wake", 1.4)]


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
