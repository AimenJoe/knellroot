#!/usr/bin/env python3
"""일곱째 지역(빈 자리 — 0388, 설계 docs/decisions/0388-stage-7-empty-seat-design.md) 지도 생성기 — MAP·HEIGHTS를 같은 칸으로.

뿌리의 안쪽에서 실처럼 가늘어진 뿌리가 모두 한 쪽 아래로 모인 끝. 북쪽 = 깊은 곳(구역은 위로 갈수록 다음 구역, 0113 규칙).
모인 실(0388 4절 — `world::seam`)이 골든 패스의 네 칸(기승전결)에 놓인다:
  도착(남쪽 — 뿌리의 안쪽 바닥 길에서 내려온 작은 방, 오르는 길 `U` · 첫 화로)
  → 기 실벽 앞(넓은 방을 실 구덩이가 가로로 끊는다 — 구덩이 앞에 실벽 하나. 적이 없다)
  → 승 매달린 회랑(긴 회랑, 구덩이 둘 · 실벽 둘 + 적. 동쪽 곁방 = 둘째 화로 · 상자, 서쪽 곁방 = 필드 보스 실 먹는 좀벌레의 터 —
     엉킨 다리의 터: 바닥 대부분이 구덩이, 가운데 섬을 다리 셋이 잇는다, 0388 9절 5)
  → 전 다리의 방(넓은 네모 방, 바닥 대부분이 구덩이 — 가운데 섬과 남 · 북의 띠를 이미 놓인 다리가 잇는다. 다리의 매듭을 끊으면
     그 다리가 내려앉고, 풀린 실은 같은 틈의 짝 자리에 새 다리로 눕는다)
  → 화로 3 곁방(셋째 화로 · 문을 여는 장치 `V`) → 결 빈 자리(둥근 싸움터, 문 `G`, 문지기 `W` — 한가운데의 비어 있는 돌자리.
     북동쪽 끝의 마른 굵은 뿌리 `r`가 꺾임 — 끝 장면의 그림은 0388 9절 6).
핵을 거두면 꺾임의 마른 뿌리 곁에 내려가는 길(`D`)이 열린다 — 여덟째 지역 목마른 뿌리(0390)로.

모인 실의 글자(`stage::PIT_GLYPH` …, 칸 하나 = 2 m):
  `:` 실 구덩이 — 막힌 바닥(벽처럼 못 들어간다, 탄은 넘는다). 다리가 덮은 동안만 걷는다.
  `!` 실벽 — 구덩이 가장자리에 선 벽의 발(폭 두 칸 × 한 칸, 걷기 · 탄을 막는다). 이어진 `!` 한 묶음이 벽 하나.
  `;` 실벽이 쓰러질 띠 중 구덩이 위(쓰러지면 다리가 된다 — 그 전에는 구덩이) · `,` 그 띠 중 구덩이 너머 바닥(걷는다 — 깔리는
      자리일 뿐). 띠의 길이(`;` + `,`) = 벽의 높이.
  `[` `(` `{` `<` `5` `7` 처음부터 누운 다리(구덩이 위, 폭 두 칸) · 짝 자리 `]` `)` `}` `>` `6` `8` — 같은 짝끼리 한 다리의 두
      자리다(`stage::BRIDGE_GLYPHS`, 짝 자리는 다리가
      모이기 전까지 구덩이). 짝 자리는 늘 같은 틈(같은 두 바닥을 잇는 자리)에 둔다 — 어느 쪽에 누워도 길이 닫히지 않는다(0388 2절).
  `?` 매듭 — 실벽의 양끝 발치(둘 가운데 하나를 끊으면 쓰러진다) · 다리(와 짝 자리)의 한쪽 끝 바닥. 가장 가까운 묶음(1.5 칸 안)의 것.

    python3 tools/maps/seat.py            # 미리보기만(지도 | 높이)
    python3 tools/maps/seat.py --write    # src/stage/seat.rs 의 MAP·HEIGHTS를 바꿔 쓴다

높이 글자: 36진수 v -> (v - 4) * 0.5m. 빈 곳(허공)은 낮은 땅. 쓴 뒤에는 cargo test stage:: (도달·높이·화로 안전 · 모인 실의 길).
다시 돌려도 같은 지도(멱등).
"""
import sys

from relief import Relief
SRC = 'src/stage/seat.rs'
W, H = 50, 64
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

def pit(x0, y0, x1, y1):
    """실 구덩이: 네모 안의 바닥 칸을 `:`로."""
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            if M[y][x] == '.':
                M[y][x] = ':'
def knot(x, y):
    if M[y][x] != '.':
        raise SystemExit(f"knot ({x},{y}) lands on {M[y][x]!r}")
    M[y][x] = '?'
STEP = {'n': (0, -1), 's': (0, 1), 'e': (1, 0), 'w': (-1, 0)}
def wall(x0, y0, x1, y1, fall, length):
    """실벽 하나: 발 (x0,y0)-(x1,y1)(폭 두 칸 × 한 칸, 바닥)과 양끝의 매듭, 쓰러지는 쪽 `fall`로 `length` 칸의 띠(구덩이 위 `;` ·
    너머 바닥 `,`). 띠는 구덩이를 다 건너 바닥에서 끝나야 한다(쓰러진 벽 = 다리)."""
    dx, dy = STEP[fall]
    if (x1 - x0 + 1) * (y1 - y0 + 1) != 2 or not 4 <= length <= 10:
        raise SystemExit(f"wall ({x0},{y0})-({x1},{y1}) x {length}")
    feet = [(x, y) for y in range(y0, y1 + 1) for x in range(x0, x1 + 1)]
    for x, y in feet:
        if M[y][x] != '.':
            raise SystemExit(f"wall foot ({x},{y}) lands on {M[y][x]!r}")
        M[y][x] = '!'
    # 매듭: 벽의 폭 방향 양끝 바깥 칸.
    (ax, ay), (bx, by) = feet[0], feet[-1]
    knot(ax - abs(dy), ay - abs(dx))
    knot(bx + abs(dy), by + abs(dx))
    crossed, on_floor = False, False
    for k in range(1, length + 1):
        for x, y in feet:
            cx, cy = x + dx * k, y + dy * k
            c = M[cy][cx]
            if c == ':':
                M[cy][cx] = ';'
                crossed = True
            elif c == '.':
                if not crossed:
                    raise SystemExit(f"wall lane ({cx},{cy}) is floor before the pit")
                M[cy][cx] = ','
                on_floor = True
            else:
                raise SystemExit(f"wall lane ({cx},{cy}) lands on {c!r}")
    if not (crossed and on_floor):
        raise SystemExit(f"wall ({x0},{y0}) does not span its pit")
def span(x0, y0, x1, y1, glyph, end, knot_at=None):
    """다리 하나의 자리(처음 누운 다리 `[ ( { < 5 7` · 짝 자리 `] ) } > 6 8`): 네모가 모두 구덩이이고 양끝 너머가 바닥이어야 한다.
    매듭은 `end` 쪽 끝 너머 바닥의 왼쪽(서 · 북) 바깥 칸 — 그 칸이 다른 자리와 같은 거리면(주인이 갈린다) `knot_at`으로 정한다."""
    w, h = x1 - x0 + 1, y1 - y0 + 1
    if min(w, h) != 2:
        raise SystemExit(f"span ({x0},{y0})-({x1},{y1}) is {w}x{h}")
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            if M[y][x] != ':':
                raise SystemExit(f"span cell ({x},{y}) is {M[y][x]!r}, not a pit")
            M[y][x] = glyph
    if h >= w:  # 남북으로 놓인 다리(네모면 남북 — `Seam::spot`의 끝과 같다)
        for y in (y0 - 1, y1 + 1):
            for x in (x0, x1):
                if M[y][x] not in '.?':
                    raise SystemExit(f"span end ({x},{y}) is {M[y][x]!r}")
        knot(*(knot_at or (x0 - 1, y0 - 1 if end == 'n' else y1 + 1)))
    else:
        for x in (x0 - 1, x1 + 1):
            for y in (y0, y1):
                if M[y][x] not in '.?':
                    raise SystemExit(f"span end ({x},{y}) is {M[y][x]!r}")
        knot(*(knot_at or (x0 - 1 if end == 'w' else x1 + 1, y0 - 1)))

LOW = '4'          # 0m
WALL = 'i'         # +7m
TALL = 'm'         # +9m — 다리의 방 · 빈 자리(천장이 높다, 모여든 곳)

# 결 — 빈 자리(0m): 북쪽 끝 둥근 싸움터(네 귀퉁이를 깎는다), 남쪽 벽 가운데에 문 `G`.
room(8, 0, 40, 11, LOW, TALL)
for (x0, y0, x1, y1) in [(9, 1, 11, 2), (37, 1, 39, 2), (9, 9, 11, 10), (37, 9, 39, 10)]:
    block(x0, y0, x1, y1, TALL)
# 화로 3 곁방(셋째 화로 · 문을 여는 장치) — 싸움터 문 밖.
room(16, 11, 32, 16, LOW, WALL)
for x in range(22, 27):
    put(x, 11, 'G', LOW)
# 전 — 다리의 방: 넓은 네모 방. 북쪽은 곁방으로, 남쪽은 회랑으로 열린다.
room(5, 16, 43, 33, LOW, TALL)
door_row(16, 22, 26, LOW)
# 승 — 매달린 회랑: 길다(폭 열다섯 칸). 북쪽 끝이 다리의 방.
room(16, 33, 32, 49, LOW, WALL)
door_row(33, 22, 26, LOW)
# 회랑 동쪽 곁방(둘째 화로 · 상자) · 서쪽 곁방(필드 보스 실 먹는 좀벌레의 터 — 0388 9절 5, 아래 "엉킨 다리의 터"). 둘 다 회랑의
# 가운데 토막(두 구덩이 사이)으로 열린다.
room(32, 37, 46, 45, LOW, WALL)
door_col(32, 40, 42, LOW)
room(0, 34, 16, 48, LOW, WALL)
door_col(16, 40, 42, LOW)
# 기 — 실벽 앞: 넓고 낮은 방(귀퉁이를 깎는다).
room(5, 49, 43, 58, LOW, WALL)
door_row(49, 22, 26, LOW)
for (x0, y0, x1, y1) in [(6, 50, 7, 50), (41, 50, 42, 50), (6, 57, 7, 57), (41, 57, 42, 57)]:
    block(x0, y0, x1, y1, WALL)
# 도착 — 뿌리의 안쪽 바닥 길에서 내려온 방.
room(14, 58, 34, 63, LOW, WALL)
door_row(58, 22, 26, LOW)

# 모인 실(0388 4절).
# 기: 방을 가로로 끊는 구덩이(세 줄) — 길(22 ~ 26열) 앞에 실벽 하나. 끊으면 북으로 쓰러져 다리가 된다(띠 넷 — 구덩이 셋 + 너머 하나).
pit(6, 51, 42, 53)
wall(23, 54, 24, 54, 'n', 4)
# 승: 회랑을 끊는 구덩이 둘(두 줄씩) — 남쪽 실벽은 서쪽(20 ~ 21열), 북쪽 실벽은 동쪽(27 ~ 28열). 띠는 구덩이 너머 세 칸까지 — 그
# 바닥에서 기다리는 적이 쓰러지는 벽에 깔린다.
pit(17, 44, 31, 45)
wall(20, 46, 21, 46, 'n', 5)
pit(17, 37, 31, 38)
wall(27, 39, 28, 39, 'n', 5)
# 전: 다리의 방 — 남 · 북의 띠(세 줄씩) 사이가 구덩이, 가운데 섬(12 ~ 36열 · 23 ~ 26줄). 남쪽 틈에 다리 하나(가운데 `[` ↔ 서쪽
# `]`), 북쪽 틈에 둘(동쪽 `(` ↔ 가운데 `)` · 서쪽 `{` ↔ 동쪽 `}`). 남쪽 틈의 매듭은 남쪽 띠, 북쪽 틈의 `(` `)` 매듭은 섬 쪽(섬에서
# 북쪽에서 건너오는 적을 끊는다), `{` `}` 매듭은 북쪽 띠.
pit(6, 20, 42, 29)
for y in range(23, 27):
    for x in range(12, 37):
        M[y][x] = '.'
span(23, 27, 24, 29, '[', 's')
span(13, 27, 14, 29, ']', 's')
span(33, 20, 34, 22, '(', 's')
span(23, 20, 24, 22, ')', 's')
span(14, 20, 15, 22, '{', 'n')
span(28, 20, 29, 22, '}', 'n')
# 승 서쪽 곁방 — 엉킨 다리의 터(0388 7절 · 9절 5, 실 먹는 좀벌레): 바닥 대부분이 구덩이. 문 쪽 띠(13 ~ 15열) · 북쪽 턱(35 ~ 36줄) ·
# 남쪽 턱(46 ~ 47줄)은 이어진 바닥이고, 가운데 섬(4 ~ 9열 · 39 ~ 43줄 — 좀벌레가 엎드린 자리)을 다리 셋이 잇는다: 동쪽 틈
# `<` ↔ `>`, 북쪽 틈 `5` ↔ `6`, 남쪽 틈 `7` ↔ `8`. 짝 자리는 같은 틈이라 어느 다리가 어느 자리에 누웠든 섬에 닿는다(터에서 늘
# 이길 수 있다). 매듭은 모두 섬 밖의 바닥(띠 · 턱) — `>`의 매듭은 `<`와 주인이 갈리지 않게 한 칸 아래.
pit(1, 37, 12, 45)
for y in range(39, 44):
    for x in range(4, 10):
        M[y][x] = '.'
span(10, 39, 12, 40, '<', 'e')
span(10, 42, 12, 43, '>', 'e', (13, 44))
span(4, 37, 5, 38, '5', 'n')
span(8, 37, 9, 38, '6', 'n')
span(4, 44, 5, 45, '7', 's')
span(8, 44, 9, 45, '8', 's')

marks = {
    # 도착 · 오르는 길 · 화로(도착 · 회랑 동쪽 곁방 · 싸움터 곁방) · 장치(싸움터 곁방) · 문지기(빈 자리 한가운데)
    'U': [(24, 62)], 'P': [(24, 61)],
    'R': [(18, 60), (39, 41), (19, 13)],
    'V': [(29, 13)],
    # 몸의 반응(0388 10.7): 싸움터 문 바로 앞 — 처음 가만히 서면 고개를 들었다 숙인다(`stage::BOW_GLYPH`)
    '/': [(24, 12)],
    'W': [(24, 5)],
    # 내려가는 길(0390 — 여덟째 지역): 꺾임의 마른 뿌리(`r`) 곁. 문지기의 핵을 거둔 뒤에 열린다.
    'D': [(28, 2)],
    # 숨은 물건(K 조각 · O 숫돌 · H 마실 것) · 새긴 돌 · 빛줄기 · 상자(회랑 동쪽 곁방). 새긴 돌은 지도 차례(위부터)로 글 s1 · s2 · s3을
    # 받는다 — 화로 3 곁방(s1 닳음) · 다리의 방(s2 남음) · 기(s3 모임). 걷는 차례로는 모임 → 남음 → 닳음(0388 9절 6).
    'K': [(1, 47)], 'O': [(45, 44)], 'H': [(8, 56)],
    'N': [(38, 56), (40, 31), (29, 15)],
    'S': [(30, 56), (25, 47), (25, 24), (24, 8)],
    'C': [(44, 38)],
    # 서 있는 적(구역 등급 7): s 실 감긴 잔재 · c 모으는 것(0388 6절 — 이 지역의 종) · g 엮인 잔재(표지 하나에 셋) · l 뿌리 손
    # · a 되풀이꾼 · h 잔재(앞 지역의 종). 기(실벽 앞)에는 적을 두지 않는다. 승은 구덩이 너머(실벽이 쓰러질 띠 곁)에 기다리고, 전은
    # 섬과 북쪽 띠에. 모으는 것은 무리(엮인 잔재 · 잔재)의 뒤에 — 쓰러뜨린 것을 다시 세우러 온다.
    's': [(21, 36), (30, 35), (27, 23), (31, 18)],
    'c': [(26, 41), (29, 25)],
    'g': [(24, 42), (19, 24)],
    'l': [(24, 35), (30, 24)],
    'a': [(12, 18), (10, 31)],
    'h': [(22, 42), (38, 31)],
    # 생명체: x 실 거미(0388 6절 — 곁의 실에 앉는다, `World::seat_spider`): 기의 실벽 낯 · 전의 처음 누운 다리 둘
    'x': [(23, 55), (34, 23), (23, 26)],
    # 엘리트: X 굳은 껍질(섬 서쪽) · Y 부르는 되풀이꾼(회랑 북쪽 토막) · Z 남는 잔재(북쪽 띠 동쪽)
    'X': [(14, 25)], 'Y': [(18, 35)], 'Z': [(37, 18)],
    # 소품: i 기둥(싸움터 둘레) · u 돌무더기 · r 마른 굵은 뿌리(빈 자리의 북동쪽 북벽 밑 — 꺾임. Stage 7 QA 8: 싸움터 동쪽 끝(38, 3)은
    # 빈 자리에서 28 m라 풀린 실이 흘러가는 끝이 처음 화면 밖이었다 — 빈 자리에서 9 m) · 뿌리 덩이
    'i': [(15, 3), (33, 3), (15, 8), (33, 8)],
    'u': [(12, 55), (36, 50), (1, 35), (45, 39), (7, 31)],
    'r': [(26, 1), (32, 56), (15, 47)],
    # 필드 보스: 실 먹는 좀벌레(0388 7절 — 엉킨 다리의 터 가운데 섬)
    'Q': [(7, 41)],
}
for c, spots in marks.items():
    for x, y in spots:
        if M[y][x] not in '.':
            raise SystemExit(f"{c} at ({x},{y}) lands on {M[y][x]!r}")
        M[y][x] = c
# 0399(입체감을 게임 전체로): 평평하던 지역을 방마다 다른 높이로. 장치(모인 실 — 구덩이 · 다리 · 실벽)가 놓인 바닥은 한 방 안에서 한 높이라 규칙은 그대로다.
R = Relief(M, HT)
# ① 도착은 +2m 턱(네 칸 경사로).
R.floor(15, 59, 33, 62, h='8'); R.ramp(22, 57, 26, 60)
# ② 매달린 회랑은 +1m, 서쪽 엉킨 다리의 터는 0m, 동쪽 화로 방은 +3m — 회랑으로 뛰어내리는 턱이 있다.
R.floor(17, 34, 31, 48, h='6'); R.ramp(22, 48, 26, 49); R.ramp(16, 40, 17, 42)
R.floor(33, 38, 45, 44, h='a'); R.ramp(32, 40, 35, 42); R.ledge(32, 43, 32, 43, h='a')
R.ramp(22, 32, 26, 33)
# ③ 빈 자리는 +2m.
R.floor(9, 1, 39, 15, h='8'); R.ramp(22, 16, 26, 19)
# 벽 꼭대기는 고르지 않게.
R.jag(i='gfih', m='kjlm')
R.front('fef')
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
