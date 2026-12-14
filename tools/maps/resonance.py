#!/usr/bin/env python3
"""다섯째 지역(울림이 머무는 곳, 가칭 — 0384, 설계 docs/decisions/0384-stage-5-resonance-design.md) 지도 생성기 — MAP·HEIGHTS를 같은 칸으로.

굴 마을 아래, 둘째 종의 자리. 북쪽 = 깊은 곳(구역은 위로 갈수록 다음 구역, 0113 규칙). 울림판 `_`(제자리 원판 — 위의 것을 띄운다)이
골든 패스의 네 칸(기승전결)에 놓인다:
  도착(남쪽 — 갱도의 바닥 길에서 내려온 방, 오르는 길 `U` · 첫 화로)
  → 기 종 아래 마당(둥근 마당, 판 셋이 혼자 돌을 띄운다 — 적이 없다)
  → 승 줄 걸린 회랑(길고 좁다, 판 둘 + 적. 동쪽 곁방 = 둘째 화로 · 상자, 서쪽 곁방 = 필드 보스의 터 자리)
  → 전 되울림 방(벽이 높은 네모 방, 되울림 판 `+` 넷 — 예고의 소리가 맞은편 벽에서 늦게 닿는다. 북서 구석에 문을 여는 장치 `V`)
  → 곁방(셋째 화로) → 결 둘째 종의 자리(둥근 싸움터, 문 `G`, 문지기 `W` — 줄 판 `-` 넷은 문지기가 줄을 당길 때만 뜬다).
마지막 지역이라 바닥 길(`D`)이 없다 — 핵을 거두면 판이 끝난다(엔딩이 갱도에서 이리로 옮겨 온다).

    python3 tools/maps/resonance.py            # 미리보기만(지도 | 높이)
    python3 tools/maps/resonance.py --write    # src/stage/resonance.rs 의 MAP·HEIGHTS를 바꿔 쓴다

높이 글자: 36진수 v -> (v - 4) * 0.5m. 빈 곳(허공)은 낮은 땅. 쓴 뒤에는 cargo test stage:: (도달·높이·화로 안전). 다시 돌려도 같은 지도(멱등).
"""
import sys
SRC = 'src/stage/resonance.rs'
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

LOW = '4'          # 0m
WALL = 'i'         # +7m
TALL = 'm'         # +9m — 되울림 방 · 종의 자리(천장이 높다)

# 결 — 둘째 종의 자리(0m): 북쪽 끝 둥근 싸움터(네 귀퉁이를 깎는다), 남쪽 벽 가운데에 문 `G`.
room(9, 0, 35, 13, LOW, TALL)
for (x0, y0, x1, y1) in [(10, 1, 12, 2), (32, 1, 34, 2), (10, 11, 12, 12), (32, 11, 34, 12)]:
    block(x0, y0, x1, y1, TALL)
# 곁방(셋째 화로) — 싸움터 문 밖.
room(16, 13, 28, 18, LOW, WALL)
for x in range(20, 25):
    put(x, 13, 'G', LOW)
# 전 — 되울림 방: 벽이 높은 네모 방. 북쪽은 곁방으로, 남쪽은 회랑으로 열린다.
room(6, 18, 38, 33, LOW, TALL)
door_row(18, 20, 24, LOW)
# 승 — 줄 걸린 회랑: 길고 좁다(폭 열한 칸). 북쪽 끝이 되울림 방.
room(16, 33, 28, 47, LOW, WALL)
door_row(33, 20, 24, LOW)
# 회랑 동쪽 곁방(둘째 화로 · 상자) · 서쪽 곁방(필드 보스의 터 — 판 둘).
room(28, 36, 40, 46, LOW, WALL)
door_col(28, 39, 41, LOW)
room(2, 34, 16, 46, LOW, WALL)
door_col(16, 39, 41, LOW)
# 기 — 종 아래 마당: 둥근 마당(귀퉁이를 깎는다).
room(6, 47, 38, 56, LOW, WALL)
door_row(47, 20, 24, LOW)
for (x0, y0, x1, y1) in [(7, 48, 9, 49), (35, 48, 37, 49), (7, 54, 9, 55), (35, 54, 37, 55)]:
    block(x0, y0, x1, y1, WALL)
# 도착 — 갱도의 바닥 길에서 내려온 방.
room(14, 56, 30, 63, LOW, WALL)
door_row(56, 20, 24, LOW)

marks = {
    # 도착 · 오르는 길 · 화로(도착 · 회랑 동쪽 곁방 · 싸움터 곁방) · 장치(되울림 방 북서 구석) · 문지기
    'U': [(22, 62)], 'P': [(22, 61)],
    'R': [(17, 59), (35, 42), (18, 15)],
    'V': [(8, 20)],
    'W': [(22, 5)],
    # 필드 보스(소리 삼키는 달팽이 — 서쪽 곁방): 판 (6, 38) 곁 — 세울 때 그 판 가운데에 앉힌다(`World::seat_on_plate`).
    'Q': [(7, 39)],
    # 울림판 `_`: 기(마당 셋 — 차례로 떠서 박자를 보인다) · 승(회랑 둘) · 필드 보스의 터 둘. 되울림 판 `+`: 전(되울림 방 넷).
    '_': [(14, 51), (22, 50), (30, 51), (24, 37), (20, 43), (6, 38), (11, 43)],
    '+': [(17, 22), (27, 23), (28, 28), (16, 29)],
    # 줄 판 `-`: 결(싸움터 넷 — 혼자 돌지 않는다, 문지기가 줄을 당길 때 방랑자에게 가까운 것이 뜬다).
    '-': [(17, 3), (27, 3), (17, 9), (27, 9)],
    # 숨은 물건(K 조각 · O 숫돌 · H 마실 것) · 새긴 돌 · 빛줄기 · 상자(회랑 동쪽 곁방 — 옛 숫돌)
    'K': [(4, 45)], 'O': [(38, 45)], 'H': [(8, 51)],
    'N': [(35, 53), (26, 15), (36, 31)],
    'S': [(22, 53), (22, 40), (22, 25), (22, 7)],
    'C': [(39, 37)],
    # 서 있는 적(구역 등급 5): f 떨림벌레(판 곁 — 들리는 소리에 친다) · y 줄 매달이(회랑 천장 — 아래를 지나면 내려와 잡는다) · a 되풀이꾼 · h 등딱지짐승.
    # 기(마당)에는 적대 개체를 두지 않는다. 승(회랑)은 판 곁에 섞어서, 전(되울림 방)은 판마다 곁에 하나.
    'f': [(24, 44), (20, 39), (19, 27), (25, 25), (14, 23), (30, 26)],
    'y': [(22, 41), (19, 35), (26, 36)],
    'a': [(23, 35), (22, 20), (30, 38)],
    'h': [(29, 45), (11, 30)],
    # 엘리트: X 굳은(되울림 방 남서) · Y 부르는(회랑 북쪽) · Z 남는(되울림 방 동쪽)
    'X': [(10, 26)], 'Y': [(18, 45)], 'Z': [(34, 21)],
    # 소품: i 종틀 기둥(싸움터) · u 돌무더기
    'i': [(15, 4), (29, 4), (14, 10), (30, 10)],
    'u': [(12, 53), (32, 49), (17, 34), (37, 24), (8, 32)],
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
