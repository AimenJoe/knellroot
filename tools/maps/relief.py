"""깊이의 손질(0399) — 지역 생성기들이 같이 쓴다. 칸 · 표지는 그대로 두고 높이(HT)만 바꾸거나, 벽을 터서 내려다보는 턱을 낸다.

`Relief(M, HT)`의 칸 자리는 모두 (x0, y0, x1, y1) 양 끝 포함. 높이 글자는 생성기와 같다(36진수 v -> (v - 4) * 0.5m).
벽(`#`)의 높이 글자는 꼭대기다 — '.'이면 곁 바닥에서 2.4~3.5m로 저절로 들쭉날쭉하다(`scenery.rs wall_top`).
"""


class Relief:
    def __init__(self, M, HT):
        self.M, self.HT = M, HT

    def _cells(self, box):
        x0, y0, x1, y1 = box
        return [(x, y) for y in range(y0, y1 + 1) for x in range(x0, x1 + 1)]

    def floor(self, *box, h):
        """걷는 칸만 `h`로(벽 · 허공은 건너뛴다)."""
        for x, y in self._cells(box):
            if self.M[y][x] not in '# ':
                self.HT[y][x] = h

    def ramp(self, *box):
        """경사로 — 벽 위에 놓으면 멈춘다."""
        for x, y in self._cells(box):
            if self.M[y][x] in '# ':
                raise SystemExit(f"ramp at ({x},{y}) lands on {self.M[y][x]!r}")
            self.HT[y][x] = '/'

    def tops(self, *box, h):
        """벽 꼭대기 — `h`의 글자를 돌려 가며(고르지 않은 담)."""
        for x, y in self._cells(box):
            if self.M[y][x] == '#':
                self.HT[y][x] = h[(x * 5 + y * 3) % len(h)]

    def ledge(self, *box, h):
        """벽을 터서 낸 턱(내려다보고 뛰어내리는 자리). 표지가 없는 칸이라 기록 번호는 그대로다."""
        for x, y in self._cells(box):
            if self.M[y][x] != '#':
                raise SystemExit(f"ledge at ({x},{y}) is not a wall: {self.M[y][x]!r}")
            self.M[y][x], self.HT[y][x] = '.', h

    def jag(self, **pats):
        """고른 벽 꼭대기(글자 하나)를 무늬로 흐트러뜨린다."""
        for y, r in enumerate(self.M):
            for x, c in enumerate(r):
                if c == '#' and self.HT[y][x] in pats:
                    self.tops(x, y, x, y, h=pats[self.HT[y][x]])

    def front(self, h):
        """문지기 싸움터의 앞벽(쿼터뷰의 카메라 쪽 — 남쪽 · 동쪽)을 낮춘다. 바닥에서 높이 H인 앞벽은 바닥을 1.4H만큼 덮는데,
        방랑자를 가리지 않으면 옅어지지 않아 예고까지 덮는다."""
        gates = [(x, y) for y, r in enumerate(self.M) for x, c in enumerate(r) if c == 'G']
        gx, gy = sum(x for x, _ in gates) // len(gates), gates[0][1]
        for y in range(2, gy + 1):
            for x, c in enumerate(self.M[y]):
                if c == '#' and (y >= gy - 3 or x >= gx + 8):
                    self.tops(x, y, x, y, h=h)
