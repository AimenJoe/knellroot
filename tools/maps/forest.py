#!/usr/bin/env python3
"""서막 숲 지도 생성기(0262 → 0398 높낮이) — MAP·HEIGHTS 두 격자를 같은 칸으로 만든다.

짧은 길에 오르내림을 다 넣는다(0398 — "전혀 입체적이지 않단 말야"): 남쪽 깨어난 분지(P, 0m) → 쓰러진 통나무(J 짝 — 그림)를 넘는 턱(뛰기,
+0.5m) → 오르막 → **등성이**(+2.5m — 아래 빈터와 저 멀리 높은 아치가 한눈에, 서쪽은 깊은 골) → 북쪽 벼랑으로 뛰어내리거나 동쪽 경사로로
돌아 내려가는 아래 빈터(+0.5m, 잔재 a) → 뿌리 아치 밑의 오르막 → 윗단(+2.5m, 잔재 a) → 아치 앞 마당(+3.5m, E — 밟으면 "성소에 들다")
→ 무너진 아치(n — `arch_ruin.glb`, 지나가는 출입구, 0265) → 아치 너머 길(화톳불 둘).
등성이에서 아치까지는 한 줄(x = 12)로 트여 있다 — 가운데를 나무가 막지 않게 길을 그 줄에 모은다.
숲의 가장자리는 벽이 아니라 바위 단 + 나무(`flora`): 걷는 땅에서 멀어질수록 높아지는 단(+0.5 → +1.5 → +2.5m, 곁의 땅에서). 벽(`#`)은 없다.

    python3 tools/maps/forest.py            # 미리보기만(지도 | 높이)
    python3 tools/maps/forest.py --write    # src/stage/forest.rs 의 MAP·HEIGHTS를 바꿔 쓴다

높이 글자: '.' = 0, 36진수 v -> (v - 4) * 0.5m, '/' = 경사로. 쓴 뒤에는 cargo test stage:: (도달·높이)를 본다. 다시 돌려도 같은 지도(멱등).
"""
import sys

SRC = 'src/stage/forest.rs'
W, H = 25, 52
M = [[' '] * W for _ in range(H)]
HT = [['.'] * W for _ in range(H)]
LOW, STEP, HIGH, TOP = '.', '5', '9', 'b'     # 0 · +0.5 · +2.5 · +3.5m


def floor(x, y, h='.'):
    M[y][x] = '.'
    HT[y][x] = h


def disc(cx, cy, rx, ry, h='.', keep=False):
    for y in range(H):
        for x in range(W):
            if ((x - cx) / rx) ** 2 + ((y - cy) / ry) ** 2 <= 1.0 and not (keep and M[y][x] != ' '):
                floor(x, y, h)


def rect(x0, x1, y0, y1, h):
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            floor(x, y, h)


GATE = 6                              # 아치 줄
TRUNK = 37                            # 통나무 줄 — 이 행보다 북쪽(작은 y)의 땅은 +0.5m
# 1. 깨어난 분지(남쪽).
disc(12, 44, 6.2, 4.6, LOW)
rect(10, 14, TRUNK, 40, LOW)
# 2. 통나무 너머 턱 → 오르막(네 칸에 2m — 경사로는 한 칸에 0.5m까지) → 등성이.
rect(10, 14, 35, TRUNK - 1, STEP)
rect(10, 14, 31, 34, '/')
rect(9, 14, 28, 30, HIGH)
rect(15, 17, 28, 30, HIGH)
# 3. 아래 빈터: 등성이의 북쪽 변(28줄)이 그대로 2m 벼랑. 동쪽 경사로(네 칸)로도 내려간다.
disc(11, 23.4, 5.4, 4.0, STEP, keep=True)
rect(8, 14, 27, 27, STEP)
rect(16, 17, 24, 27, '/')
rect(13, 17, 22, 23, STEP)
# 4. 뿌리 아치 밑의 오르막(네 칸에 2m) → 윗단.
rect(11, 13, 16, 19, '/')
disc(13, 14, 3.4, 1.8, HIGH, keep=True)
rect(10, 15, 13, 15, HIGH)
# 5. 아치 앞 마당으로 한 번 더(두 칸에 1m).
rect(10, 14, 11, 12, '/')
disc(12, 9, 3.2, 1.9, TOP, keep=True)
for y in (GATE + 1, GATE + 2):
    rect(9, 15, y, y, TOP)
# 아치(가운데 세 칸 = 6m, `arch_ruin.glb` 폭 5.6m — 설주 둘만 막는다)와 아치 너머 길.
rect(11, 13, 1, GATE, TOP)

marks = {
    'P': [(12, 46)],                  # 깨어나는 자리(곁에 검이 놓인다 — 0220)
    'E': [(12, GATE + 2)],            # 아치 앞 — 밟으면 "성소에 들다"(서서 아치를 올려다보고 걸어 든다, 0265)
    'n': [(12, GATE)],                # 무너진 아치(`stage::ARCH_GLYPH`)
    'b': [(11, 2), (13, 2)],          # 아치 너머의 화톳불 둘(아치 틈으로 따뜻한 빛)
    'w': [(9, GATE + 1), (15, GATE + 1)],   # 아치 앞 마당 양 끝의 무너진 벽 토막(`wall_segment`)
    # 잔재 둘(끈 짧게 — tuning::PROLOGUE_LEASH): 아래 빈터 하나, 윗단 하나.
    'a': [(9, 22), (15, 14)],
    'i': [(10, 9), (14, 9)],          # 옛 길의 기둥(숲 끝)
    # 쓰러진 통나무(0262 — `stage::LOG_GLYPH`): 둘이 한 짝 — 턱의 낮은 쪽에 길을 가로질러 눕는다(그림만, `scenery`).
    'J': [(10, TRUNK), (14, TRUNK)],
    'u': [(9, 42), (16, 46)],         # 빈터의 돌무더기(지나간다)
    # 깨어난 자리 곁의 작은 흙더미(0315 K2 — `dirt_mound`, 지나간다).
    'd': [(10, 45)],
}
for c, spots in marks.items():
    for x, y in spots:
        if M[y][x] != '.':
            raise SystemExit(f"{c} at ({x},{y}) lands on {M[y][x]!r}")
        M[y][x] = c

# 6. 가장자리: 걷는 땅에서의 칸 거리로 바위 단(+0.5 · +1.5 · +2.5m) — 곁의 땅 높이에서 센다. 경사로는 두 끝의 가운데 높이.
INF = 99
num = lambda c: 4 if c == '.' else int(c, 36)


def ground(x, y):
    if HT[y][x] != '/':
        return num(HT[y][x])
    up = next(yy for yy in range(y, -1, -1) if HT[yy][x] != '/')
    dn = next(yy for yy in range(y, H) if HT[yy][x] != '/')
    a, b = num(HT[up][x]), num(HT[dn][x])
    return round(a + (b - a) * (y - up) / (dn - up))


near = [[(0, ground(x, y)) if M[y][x] != ' ' else (INF, 0) for x in range(W)] for y in range(H)]
changed = True
while changed:
    changed = False
    for y in range(H):
        for x in range(W):
            for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, -1), (1, -1), (-1, 1)):
                nx, ny = x + dx, y + dy
                if 0 <= nx < W and 0 <= ny < H and near[ny][nx][0] + 1 < near[y][x][0]:
                    near[y][x] = (near[ny][nx][0] + 1, near[ny][nx][1])
                    changed = True
# 7. 깊은 골(걷지 못하는 꺼진 땅, -2m): 등성이의 서쪽 — 내려다보이는 아래. 벼랑의 높이가 4.5m로 읽힌다.
GORGE = {(x, y) for y in range(26, 36) for x in range(4, 10)
         if ((x - 7) / 3.2) ** 2 + ((y - 30.5) / 4.6) ** 2 <= 1.0}
for y in range(H):
    for x in range(W):
        if M[y][x] == ' ':
            d, g = near[y][x]
            HT[y][x] = '0' if (x, y) in GORGE else '0123456789abcdefghijklmnop'[min(g + 1 + 2 * (d - 1), g + 7)]

# 빈 줄은 `Level::parse`가 건너뛴다(높이 격자와 어긋난다) — 바위만 있는 줄은 양 끝 모서리 칸을 벽 칸으로(바위 단 높이 그대로).
for y in range(H):
    if all(c == ' ' for c in M[y]):
        M[y][0] = M[y][W - 1] = '#'
out_m = '\n'.join(''.join(r) for r in M)
out_h = '\n'.join(''.join(r) for r in HT)
for y in range(H):
    print(f"{y:2} {''.join(M[y])}  {''.join(HT[y])}")
if '--write' in sys.argv:
    s = open(SRC).read()
    pre, rest = s.split('const MAP: &str = "\n', 1); _, rest = rest.split('";', 1)
    s = pre + 'const MAP: &str = "\n' + out_m + '\n";' + rest
    pre, rest = s.split('const HEIGHTS: &str = "\n', 1); _, rest = rest.split('";', 1)
    s = pre + 'const HEIGHTS: &str = "\n' + out_h + '\n";' + rest
    open(SRC, 'w').write(s)
    print('wrote', SRC)
