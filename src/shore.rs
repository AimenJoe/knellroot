//! 물가(0354 — 사장 2026-12-09 "물웅덩이가 저렇게 네모 반듯해도 되는건가? 수영장이야?"): 고인 물의 가장자리는 칸의 변을 따르지 않는다.
//! 물 칸(`Ground::wet_cell` — 지도 기호 `~`)은 "여기쯤 물이 있다"는 재료일 뿐이고, 물가는 그 칸들의 점유를 흐린 값 + 느린 얼룩이
//! 정한다 — 계단은 비스듬한 선이, 모서리는 굽이가 된다. 벽(· 높은 턱)에는 물이 붙어 차오른다(물러나지 않는다).
//!
//! 규칙과 그림이 같은 물가를 읽는다: 걸음의 찰박 · 뱀장어의 물(`Ground::wet` · `Ground::shore`)과 수면의 굽기(`scenery::water_cell`)가
//! 다 `Shore::at` 하나다 — 보이는 물이 곧 물이다.
use macroquad::prelude::*;

use crate::ground::{Cell, Ground};

/// 물가에서 이만큼(m) 들어가면 가장 깊다(색 · 셰이더의 깊이 — 값은 여기서 잘린다).
pub const SHORE_DEPTH: f32 = 1.5;
/// 칸의 점유(물 · 벽 = 1, 뭍 = 0)를 이 너비(칸의 몫 — 2 m 칸이면 4 m)의 네모로 흐린 값이 반을 넘는 데까지가 물이다.
const SHORE_KERNEL: f32 = 2.0;
/// 넓은 물의 물가가 칸의 변에서 물러나는 거리(m): 바닥값 + 느린 얼룩(0..1)의 몫. 바닥값은 계단의 뭍 모서리(변에서 0.71 m)에 닿을
/// 만큼 — 물의 그림은 물 칸 안에만 있다(뭍의 석판 위로는 못 나간다).
pub const SHORE_BASE: f32 = 0.6;
pub const SHORE_AMP: f32 = 0.55;
/// 좁은 물(물길 · 두 칸 너비의 웅덩이 — 뭍과 변을 맞대지 않은 칸이 둘레에 없다)은 흐리면 사라진다: 변에서 이만큼만 물러난다.
pub const SHORE_NARROW: (f32, f32) = (0.13, 0.26);
/// 물가 밖의 젖은 둑(m): 수면 조각은 여기까지 그리고(셰이더가 젖은 흙으로 칠한다) 그 밖은 버린다. 값은 여기서 잘린다.
pub const SHORE_BANK: f32 = 0.35;
/// 물 칸보다 이만큼(m) 넘게 높은 이웃 칸은 벽으로 친다(턱의 발치 — 물이 붙어 차오른다).
const SHORE_LEDGE: f32 = 0.3;

/// 격자점의 값(0..1) — 자리만의 함수.
fn lattice(a: i32, b: i32, k: u32) -> f32 {
    let mut h = (a as u32).wrapping_mul(73_856_093)
        ^ (b as u32).wrapping_mul(19_349_663)
        ^ k.wrapping_mul(83_492_791);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^= h >> 15;
    (h & 0xffff) as f32 / 65535.0
}

/// 느린 얼룩(0..1): 월드 자리의 값 잡음(파장 `wl` m) — 물가가 물러나는 거리를 자리마다 다르게.
fn shore_noise(x: f32, z: f32, wl: f32, k: u32) -> f32 {
    let (fx, fz) = (x / wl, z / wl);
    let (ix, iz) = (fx.floor(), fz.floor());
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (tx, tz) = (s(fx - ix), s(fz - iz));
    let h = |dx: i32, dz: i32| lattice(ix as i32 + dx, iz as i32 + dz, k);
    let a = h(0, 0) + (h(1, 0) - h(0, 0)) * tx;
    let b = h(0, 1) + (h(1, 1) - h(0, 1)) * tx;
    a + (b - a) * tz
}

/// 물 칸 하나의 둘레: 다섯 칸 네모 안의 칸이 무엇인가(뭍 · 물 · 벽)와 둘레 아홉 칸이 넓은 물인가 — `at`이 자리마다 읽는다.
pub struct Shore {
    c: Vec3,
    cell: f32,
    kind: [[u8; 5]; 5],
    wide: [[f32; 3]; 3],
}

const LAND: u8 = 0;
const WET: u8 = 1;
const WALL: u8 = 2;

impl Shore {
    /// 칸 `cell`(한가운데 `c`, 한 변 `size`)의 둘레. `is_wall`: 물이 붙어 차오르는 칸(벽 · 지도 밖 · 높은 턱) — 거기서는 물가가
    /// 물러나지 않는다.
    pub fn new(
        cell: (usize, usize),
        c: Vec3,
        size: f32,
        is_water: &dyn Fn(i64, i64) -> bool,
        is_wall: &dyn Fn(i64, i64) -> bool,
    ) -> Self {
        let (x, z) = (cell.0 as i64, cell.1 as i64);
        // 둘레 아홉 칸 네모의 칸들(한 번만 묻는다): 0 뭍 · 1 물 · 2 벽.
        let mut near = [[LAND; 9]; 9];
        for (j, row) in near.iter_mut().enumerate() {
            for (i, k) in row.iter_mut().enumerate() {
                let (cx, cz) = (x + i as i64 - 4, z + j as i64 - 4);
                *k = if is_water(cx, cz) {
                    WET
                } else if is_wall(cx, cz) {
                    WALL
                } else {
                    LAND
                };
            }
        }
        let mut kind = [[LAND; 5]; 5];
        for (j, row) in kind.iter_mut().enumerate() {
            row.copy_from_slice(&near[j + 2][2..7]);
        }
        // 넓은 물: 둘레 다섯 칸 네모 안에 뭍과 변을 맞대지 않은 물 칸이 있다(세 칸 너비부터).
        let mut open = [[false; 7]; 7];
        for (j, row) in open.iter_mut().enumerate() {
            for (i, o) in row.iter_mut().enumerate() {
                let (a, b) = (i + 1, j + 1);
                *o = near[b][a] == WET
                    && near[b][a - 1] != LAND
                    && near[b][a + 1] != LAND
                    && near[b - 1][a] != LAND
                    && near[b + 1][a] != LAND;
            }
        }
        let mut wide = [[0.0; 3]; 3];
        for (j, row) in wide.iter_mut().enumerate() {
            for (i, w) in row.iter_mut().enumerate() {
                let any = open[j..j + 5]
                    .iter()
                    .any(|r| r[i..i + 5].iter().any(|o| *o));
                *w = if any { 1.0 } else { 0.0 };
            }
        }
        Shore {
            c,
            cell: size,
            kind,
            wide,
        }
    }

    /// 물가까지의 부호 있는 거리(m — 양수 = 물, `-SHORE_BANK..=SHORE_DEPTH`로 자른다). 월드 자리만의 함수라 이웃 칸과 맞닿은
    /// 정점은 같은 값이다(이음매가 없다).
    pub fn at(&self, p: Vec3) -> f32 {
        let (h, k) = (self.cell * 0.5, SHORE_KERNEL * self.cell);
        let (mut fill, mut to_land, mut to_wall) = (0.0, 3.0f32, 3.0f32);
        for (j, row) in self.kind.iter().enumerate() {
            for (i, kind) in row.iter().enumerate() {
                let (nx, nz) = (
                    self.c.x + (i as f32 - 2.0) * self.cell,
                    self.c.z + (j as f32 - 2.0) * self.cell,
                );
                if *kind != LAND {
                    let ox = ((p.x + k * 0.5).min(nx + h) - (p.x - k * 0.5).max(nx - h)).max(0.0);
                    let oz = ((p.z + k * 0.5).min(nz + h) - (p.z - k * 0.5).max(nz - h)).max(0.0);
                    fill += ox * oz;
                }
                if *kind == WET {
                    continue;
                }
                let ex = ((p.x - nx).abs() - h).max(0.0);
                let ez = ((p.z - nz).abs() - h).max(0.0);
                let d = (ex * ex + ez * ez).sqrt();
                if *kind == WALL {
                    to_wall = to_wall.min(d);
                } else {
                    to_land = to_land.min(d);
                }
            }
        }
        // 넓은 물의 몫: 둘레 네 칸(물인 것만)의 값을 칸의 한가운데에서 한가운데로 잇는다.
        let (u, v) = ((p.x - self.c.x) / self.cell, (p.z - self.c.z) / self.cell);
        let side = |t: f32| if t < 0.0 { (0usize, -t) } else { (2, t) };
        let ((ox, wx), (oz, wz)) = (side(u), side(v));
        let (mut sum, mut all) = (0.0, 0.0);
        for (cx, kx) in [(1, 1.0 - wx), (ox, wx)] {
            for (cz, kz) in [(1, 1.0 - wz), (oz, wz)] {
                if self.kind[cz + 1][cx + 1] == WET {
                    sum += self.wide[cz][cx] * kx * kz;
                    all += kx * kz;
                }
            }
        }
        let g = if all > 1e-4 { sum / all } else { 0.0 };
        let n = 0.7 * shore_noise(p.x, p.z, 5.3, 61) + 0.3 * shore_noise(p.x, p.z, 1.7, 62);
        let narrow = to_land - (SHORE_NARROW.0 + (SHORE_NARROW.1 - SHORE_NARROW.0) * n);
        // 흐린 값의 기울기는 곧은 변에서 1/너비 — 거리로 되돌린다. 뭍이 흐림 밖이면(값 1) 뭍까지의 거리로 더 깊어진다.
        let wide = (fill / (k * k) - 0.5) * k - (SHORE_BASE + SHORE_AMP * n)
            + (to_land - k * 0.5).max(0.0);
        (narrow + (wide - narrow) * g)
            .min(to_wall)
            .clamp(-SHORE_BANK, SHORE_DEPTH)
    }
}

impl Ground {
    /// 이 칸이 물 칸인가(지도 기호 `~` — 물가의 재료: 보이는 물은 `wet`이 답한다).
    pub fn wet_cell(&self, x: usize, z: usize) -> bool {
        x < self.w && z < self.h && self.wet[z * self.w + x]
    }

    /// 물 칸 `(x, z)`의 물가: 물 = 물 칸, 벽 = 걸을 수 없는 칸 · 지도 밖 · 이 칸보다 `SHORE_LEDGE` 넘게 높은 칸(턱의 발치).
    pub fn shore_of(&self, x: usize, z: usize) -> Shore {
        let top = |c: Cell| match c {
            Cell::Flat(h) => Some(h),
            Cell::Ramp { from, to, .. } => Some(from.min(to)),
            Cell::Solid => None,
        };
        let floor = top(self.at(x, z)).unwrap_or(0.0);
        let inside = |cx: i64, cz: i64| {
            cx >= 0 && cz >= 0 && (cx as usize) < self.w && (cz as usize) < self.h
        };
        let is_water =
            |cx: i64, cz: i64| inside(cx, cz) && self.wet[cz as usize * self.w + cx as usize];
        let is_wall = |cx: i64, cz: i64| {
            !inside(cx, cz)
                || top(self.at(cx as usize, cz as usize)).is_none_or(|h| h > floor + SHORE_LEDGE)
        };
        Shore::new((x, z), self.center(x, z), self.cell, &is_water, &is_wall)
    }

    /// 물가까지의 부호 있는 거리(m — 양수 = 물속, `-SHORE_BANK..=SHORE_DEPTH`). 물 칸 밖은 늘 마른 땅이다.
    pub fn shore(&self, p: Vec3) -> f32 {
        match self.cell_of(p) {
            Some((x, z)) if self.wet[z * self.w + x] => self.shore_of(x, z).at(p),
            _ => -SHORE_BANK,
        }
    }

    /// 이 자리가 고인 물인가(0301 → 0354): 물 칸 안에서 물가의 안쪽 — 보이는 물과 같다.
    pub fn wet(&self, p: Vec3) -> bool {
        self.shore(p) > 0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CELL: f32 = 2.0;

    /// 0354: 물가는 칸의 변을 따르지 않는다 — 넓은 물은 변에서 `SHORE_BASE`~`SHORE_BASE + SHORE_AMP` 물러나고 모서리는 더 크게
    /// 깎인다(굽이), 좁은 물은 조금만 물러나 끊기지 않고, 벽에는 물이 붙어 차오른다. 값은 자리만의 함수다(이웃 칸과 같다).
    #[test]
    fn the_shore_leaves_the_cell_edges_rounds_corners_and_keeps_narrow_water() {
        let dry = |_: i64, _: i64| false;
        let c = |x: i64, z: i64| vec3(x as f32 * CELL, 0.0, z as f32 * CELL);
        // 넓은 못(6 × 6칸)의 서쪽 변 한가운데 칸.
        let pond = |x: i64, z: i64| (10..16).contains(&x) && (10..16).contains(&z);
        let west = Shore::new((10, 13), c(10, 13), CELL, &pond, &dry);
        let edge = c(10, 13) - vec3(CELL * 0.5, 0.0, 0.0);
        assert!(west.at(edge) < 0.0, "the cell edge is dry");
        assert!(west.at(edge + vec3(SHORE_BASE - 0.05, 0.0, 0.0)) < 0.0);
        assert!(west.at(edge + vec3(SHORE_BASE + SHORE_AMP + 0.05, 0.0, 0.0)) > 0.0);
        // 못의 모서리 칸: 변에서 같은 거리(1 m — 칸의 한가운데)라도 모서리는 말랐다(굽이가 깎는다).
        let corner = Shore::new((10, 10), c(10, 10), CELL, &pond, &dry);
        assert!(corner.at(c(10, 10) - vec3(0.15, 0.0, 0.15)) < 0.0);
        assert!(corner.at(c(10, 10) + vec3(0.9, 0.0, 0.9)) > 0.0);
        // 이웃 칸과 맞닿은 점은 어느 칸에서 물어도 같은 값이다.
        let next = Shore::new((10, 12), c(10, 12), CELL, &pond, &dry);
        for dx in [-1.0, -0.5, 0.0, 0.5, 1.0] {
            let p = c(10, 13) + vec3(dx, 0.0, -CELL * 0.5);
            assert!((west.at(p) - next.at(p)).abs() < 1e-4, "{dx}");
        }
        // 물길(한 칸 너비): 한가운데 줄은 물이고, 변에서 `SHORE_NARROW` 넘게 들어오면 물이다.
        let lane = |x: i64, z: i64| (10..20).contains(&x) && z == 5;
        let l = Shore::new((14, 5), c(14, 5), CELL, &lane, &dry);
        assert!(l.at(c(14, 5)) > 0.5);
        assert!(l.at(c(14, 5) + vec3(0.3, 0.0, -CELL * 0.5 + SHORE_NARROW.1 + 0.02)) > 0.0);
        assert!(l.at(c(14, 5) + vec3(0.3, 0.0, -CELL * 0.5 + 0.05)) < 0.0);
        // 벽에 붙은 넓은 물: 벽의 발치까지 물이다(물러나지 않는다).
        let wall = |x: i64, _: i64| x < 10;
        let w = Shore::new((10, 13), c(10, 13), CELL, &pond, &wall);
        assert!(w.at(edge + vec3(0.1, 0.0, 0.0)) > 0.0);
        assert!(w.at(edge).abs() < 1e-4);
    }

    /// 땅의 물: 물 칸 밖은 늘 마르고, 물 칸 안에서도 물가 밖(둑)은 마르다 — 보이는 물이 곧 물이다. 턱(물 칸보다 높은 칸)의
    /// 발치에는 물이 붙는다.
    #[test]
    fn the_ground_is_wet_only_inside_the_shore_and_water_laps_a_ledge() {
        let n = 12;
        let mut cells = vec![Cell::Flat(0.0); n * n];
        // 서쪽(x < 3)은 1 m 높은 턱.
        for z in 0..n {
            for x in 0..3 {
                cells[z * n + x] = Cell::Flat(1.0);
            }
        }
        let mut g = Ground::new(n, n, CELL, cells);
        for z in 3..9 {
            for x in 3..9 {
                g.wet[z * n + x] = true;
            }
        }
        // 못의 한가운데는 깊고, 물 칸 밖은 마르다.
        assert!(g.wet(g.center(6, 6)) && g.shore(g.center(6, 6)) >= SHORE_DEPTH - 1e-4);
        assert!(!g.wet(g.center(9, 6)) && !g.wet(g.center(6, 9)));
        // 동쪽 변(뭍과 맞닿은 물 칸): 변에 붙은 자리는 둑(마르다), 칸의 안쪽 끝은 물이다.
        let east = g.center(8, 6);
        assert!(
            !g.wet(east + vec3(0.9, 0.0, 0.0)),
            "the bank inside a water cell is dry"
        );
        assert!(g.wet(east - vec3(0.9, 0.0, 0.0)));
        // 서쪽 변(턱의 발치): 변에 붙은 자리까지 물이다.
        let west = g.center(3, 6);
        assert!(g.wet(west - vec3(0.9, 0.0, 0.0)), "water laps the ledge");
        assert!(g.wet_cell(3, 6) && !g.wet_cell(2, 6) && !g.wet_cell(99, 0));
    }
}
