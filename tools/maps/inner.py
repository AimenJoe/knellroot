#!/usr/bin/env python3
"""여섯째 지역(뿌리의 안쪽 — 0386, 설계 docs/decisions/0386-stage-6-inner-roots-design.md) 지도 생성기 — MAP·HEIGHTS를 같은 칸으로.

울림이 머무는 곳의 종줄이 늘어진 구멍 아래, 줄이 이어져 들어간 뿌리의 속. 북쪽 = 깊은 곳(구역은 위로 갈수록 다음 구역, 0113 규칙).
당기는 뿌리(뿌리줄 `%` — 폭 두 칸 · 길이 6 ~ 14 칸의 곧은 띠, 한쪽 끝의 마디 `@` 쪽으로 위의 것을 끈다)가 골든 패스의 네 칸(기승전결)에
놓인다:
  도착(남쪽 — 울림의 바닥 길에서 내려온 작은 방, 오르는 길 `U` · 첫 화로)
  → 기 비어 있는 뿌리 방(넓고 낮은 방, 줄 하나가 길을 가로지른다 — 마디는 서쪽 빈 벽 곁. 적이 없다)
  → 승 엮인 회랑(길고 좁다 — 갱도 레일 회랑의 꼴, 줄 둘 + 적. 동쪽 곁방 = 둘째 화로 · 상자, 서쪽 곁방 = 필드 보스의 터 자리 — 굴벌레는 0386 9절 5)
  → 전 마디의 방(넓은 네모 방, 바람개비처럼 가운데로 모이는 줄 넷 — 마디는 모두 가운데 쪽, 가운데에 적 무리)
  → 화로 3 곁방(셋째 화로 · 문을 여는 장치 `V`) → 결 쥔 것의 자리(둥근 싸움터, 문 `G`, 문지기 `W`).
다음 지역이 생길 때까지는 마지막 지역이라 바닥 길(`D`)이 없다 — 핵을 거두면 판이 끝난다(엔딩이 울림에서 이리로 옮겨 온다).

    python3 tools/maps/inner.py            # 미리보기만(지도 | 높이)
    python3 tools/maps/inner.py --write    # src/stage/inner.rs 의 MAP·HEIGHTS를 바꿔 쓴다

높이 글자: 36진수 v -> (v - 4) * 0.5m. 빈 곳(허공)은 낮은 땅. 쓴 뒤에는 cargo test stage:: (도달·높이·화로 안전). 다시 돌려도 같은 지도(멱등).
"""
import sys
SRC = 'src/stage/inner.rs'
W, H = 45, 64
M = [[' '] * W for _ in range(H)]
HT = [['0'] * W for _ in range(H)]

def put(x, y, c, h=None):
    M[y][x] = c
    if h is not None:
        HT[y][x] = h
def room(x0, y0, x1, y1, h, wall_h=None):
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            if x in (x0, x1) or y in (y0, y1):
                if M[y][x] == ' ':
                    put(x, y, '#', wall_h if wall_h else h)
            else:
                put(x, y, '.', h)
def block(x0, y0, x1, y1, h):
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            put(x, y, '#', h)
def door_row(y, x0, x1, h):
    for x in range(x0, x1 + 1):
        put(x, y, '.', h)
def door_col(x, y0, y1, h):
    for y in range(y0, y1 + 1):
        put(x, y, '.', h)

ROOTS = []
def root(x0, y0, x1, y1, knot):
    """뿌리줄 하나: 네모 (x0,y0)-(x1,y1)(폭 두 칸 · 길이 6 ~ 14 칸, 마디 칸까지)의 한쪽 끝 한 줄을 마디 `@`로, 나머지를 `%`로.
    knot = 'n' · 's' · 'e' · 'w' — 마디가 놓이는 끝(끄는 쪽)."""
    w, h = x1 - x0 + 1, y1 - y0 + 1
    if min(w, h) != 2 or not 6 <= max(w, h) <= 14:
        raise SystemExit(f"root ({x0},{y0})-({x1},{y1}) is {w}x{h}")
    ROOTS.append((x0, y0, x1, y1, knot))

LOW = '4'          # 0m
WALL = 'i'         # +7m
TALL = 'm'         # +9m — 마디의 방 · 쥔 것의 자리(천장이 높다)

# 결 — 쥔 것의 자리(0m): 북쪽 끝 둥근 싸움터(네 귀퉁이를 깎는다), 남쪽 벽 가운데에 문 `G`.
room(9, 0, 35, 13, LOW, TALL)
for (x0, y0, x1, y1) in [(10, 1, 12, 2), (32, 1, 34, 2), (10, 11, 12, 12), (32, 11, 34, 12)]:
    block(x0, y0, x1, y1, TALL)
# 화로 3 곁방(셋째 화로 · 문을 여는 장치) — 싸움터 문 밖.
room(16, 13, 28, 18, LOW, WALL)
for x in range(20, 25):
    put(x, 13, 'G', LOW)
# 전 — 마디의 방: 넓은 네모 방. 북쪽은 곁방으로, 남쪽은 회랑으로 열린다.
room(6, 18, 38, 35, LOW, TALL)
door_row(18, 20, 24, LOW)
# 승 — 엮인 회랑: 길고 좁다(폭 열한 칸). 북쪽 끝이 마디의 방.
room(16, 35, 28, 50, LOW, WALL)
door_row(35, 20, 24, LOW)
# 회랑 동쪽 곁방(둘째 화로 · 상자) · 서쪽 곁방(필드 보스의 터 자리 — 굴벌레는 0386 9절 5).
room(28, 38, 40, 48, LOW, WALL)
door_col(28, 42, 44, LOW)
room(2, 37, 16, 49, LOW, WALL)
door_col(16, 42, 44, LOW)
# 기 — 비어 있는 뿌리 방: 넓고 낮은 방(귀퉁이를 깎는다).
room(6, 50, 38, 58, LOW, WALL)
door_row(50, 20, 24, LOW)
for (x0, y0, x1, y1) in [(7, 51, 8, 52), (36, 51, 37, 52), (7, 56, 8, 57), (36, 56, 37, 57)]:
    block(x0, y0, x1, y1, WALL)
# 도착 — 울림의 바닥 길에서 내려온 방.
room(14, 58, 30, 63, LOW, WALL)
door_row(58, 20, 24, LOW)

# 당기는 뿌리. 결: 쥔 것(0386 7절)의 손가락 다섯이 하나씩 쥔 줄 — 마디가 모두 손(`W` (22,5)) 쪽이라 끌리면 손바닥 밑으로 간다.
# 서쪽 · 동쪽은 손 곁(마디 4 m — 손바닥 원판 안), 남서 · 남동은 문 양옆에서 북으로(6.4 m), 북쪽 엄지는 손 위에서 동으로(7.3 m).
# 이 줄들은 제 박자로 돌지 않고 손이 당길 때만 끈다(스테이지가 마지막 구역의 줄을 손가락에 단다).
root(13, 4, 20, 5, 'e')
root(24, 4, 31, 5, 'w')
root(19, 7, 20, 12, 'n')
root(24, 7, 25, 12, 'n')
root(15, 1, 21, 2, 'e')
# 기: 길(20 ~ 24열)을 가로지르는 줄 하나 — 마디는 서쪽 빈 벽 곁(끌려가는 곳은 빈 벽).
root(10, 53, 23, 54, 'w')
# 승: 회랑의 줄 둘 — 서쪽은 북으로, 동쪽은 남으로 끈다(줄 위에서 싸우면 무리 쪽으로 끌려간다).
root(18, 38, 19, 46, 'n')
root(25, 40, 26, 48, 's')
# 전: 가운데로 모이는 줄 넷(바람개비) — 마디가 모두 가운데 쪽. 가운데에 적 무리.
root(9, 23, 18, 24, 'e')
root(26, 29, 35, 30, 'w')
root(25, 19, 26, 25, 's')
root(18, 28, 19, 34, 'n')
for (x0, y0, x1, y1, knot) in ROOTS:
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            end = {'n': y == y0, 's': y == y1, 'w': x == x0, 'e': x == x1}[knot]
            if M[y][x] != '.':
                raise SystemExit(f"root cell ({x},{y}) lands on {M[y][x]!r}")
            M[y][x] = '@' if end else '%'

marks = {
    # 도착 · 오르는 길 · 화로(도착 · 회랑 동쪽 곁방 · 싸움터 곁방) · 장치(싸움터 곁방) · 문지기
    'U': [(22, 62)], 'P': [(22, 61)],
    'R': [(17, 60), (35, 43), (18, 15)],
    'V': [(26, 16)],
    'W': [(22, 5)],
    # 숨은 물건(K 조각 · O 숫돌 · H 마실 것) · 새긴 돌 · 빛줄기 · 상자(회랑 동쪽 곁방)
    'K': [(4, 47)], 'O': [(38, 47)], 'H': [(12, 57)],
    'N': [(33, 56), (36, 33), (26, 14)],
    'S': [(22, 56), (22, 43), (22, 32), (22, 7)],
    'C': [(39, 39)],
    # 서 있는 적(구역 등급 6): g 엮인 잔재(표지 하나에 셋 — 가운데 자리, 양끝은 게임이 옆에 세운다) · l 뿌리 손(바닥에 박혀 걷지 않는다)
    # · a 되풀이꾼 · h 등딱지짐승. 기(비어 있는 뿌리 방)에는 적대 개체를 두지 않는다. 승(회랑)은 줄 곁에 섞어서(엮인 잔재 한 무리는
    # 서쪽 줄 곁 — 끌리면 셋이 함께 마디로), 전(마디의 방)은 가운데에 무리 + 둘레, 서쪽 곁방에 한 무리.
    'g': [(20, 41), (22, 27), (9, 43)],
    'l': [(23, 39), (24, 26), (27, 47)],
    'a': [(21, 37), (27, 41), (20, 24), (12, 20), (30, 39)],
    'h': [(29, 47), (32, 22), (6 + 4, 27)],
    # 엘리트: X 굳은(마디의 방 남서) · Y 부르는(회랑 남쪽) · Z 남는(마디의 방 북동)
    'X': [(10, 31)], 'Y': [(21, 48)], 'Z': [(34, 21)],
    # 소품: i 기둥(싸움터 — 손가락의 줄을 비킨다) · u 돌무더기 · r 뿌리 덩이
    'i': [(27, 2), (14, 10), (30, 10)],
    'u': [(13, 56), (31, 52), (17, 36), (37, 25), (8, 33)],
    'r': [(30, 55), (14, 51), (5, 39), (36, 19)],
}
for c, spots in marks.items():
    for x, y in spots:
        if M[y][x] not in '.':
            raise SystemExit(f"{c} at ({x},{y}) lands on {M[y][x]!r}")
        M[y][x] = c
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
