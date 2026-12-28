//! 걸을 수 있는 높낮이(0043, 0035의 2단계). 지도와 같은 격자의 칸마다 땅 높이(0.5m 단위)와 경사로.
//! 월드는 스테이지를 모른다 — 스테이지가 이 격자를 만들어 `World::ground`에 넣는다(없으면 평평한 땅 0).
//!
//! 규칙(사장 2026-11-04: "경사로 + 낮은 턱 점프"):
//! - 발보다 `GROUND_STEP`(0.3m) 넘게 높은 칸은 벽. 점프로 발이 그 높이까지 올라가 있으면 넘어간다 — 0.5m 턱은 점프(0.9m)로 오르고
//!   1m 넘는 벼랑은 못 오른다.
//! - 내려가기: 플레이어는 어디서든 뛰어내린다(떨어진다). 적은 경사로로만 오르내린다 — 낮은 칸도 벽(`can_drop` 거짓).
//! - 경사로 칸은 낮은 이웃에서 높은 이웃으로 칸 안에서 곧게 오른다(이음매에 턱이 없다).
//! - 적 길찾기: 칸 격자 너비 우선(이웃끼리 맞닿은 변의 높이 차 ≤ 걸음), 플레이어 칸에서 퍼진다.
use macroquad::prelude::*;

use crate::tuning::GROUND_STEP;

/// 칸 하나의 땅: 높이(경사로면 축의 낮은 변 → 높은 변).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cell {
    /// 벽·허공(걸을 수 없다 — 부딪힘은 벽 상자가 맡는다).
    Solid,
    Flat(f32),
    /// 경사로: `x_axis`면 x가 커질수록, 아니면 z가 커질수록 `from` → `to`.
    Ramp {
        x_axis: bool,
        from: f32,
        to: f32,
    },
}

#[derive(Clone, Debug)]
pub struct Ground {
    pub w: usize,
    pub h: usize,
    pub cell: f32,
    /// 칸 (0,0)의 최소 모서리(월드 x, z).
    pub origin: Vec2,
    pub cells: Vec<Cell>,
    /// 고인 물이 덮은 칸(0301 — 지도 기호 `~`): 걸음은 그대로다, 파문 · 물 튀김의 사건만 난다(`World::tick_wade`). 물가는 칸의 변이
    /// 아니다(0354) — 어디까지가 물인가는 `Ground::wet(p)` · `shore(p)`(`shore.rs`)가 답한다.
    pub wet: Vec<bool>,
}

impl Ground {
    /// 지도 가운데 = 원점(스테이지 `Level::at`과 같은 놓임).
    pub fn new(w: usize, h: usize, cell: f32, cells: Vec<Cell>) -> Ground {
        assert_eq!(cells.len(), w * h);
        Ground {
            w,
            h,
            cell,
            origin: vec2(-(w as f32) * cell * 0.5, -(h as f32) * cell * 0.5),
            wet: vec![false; cells.len()],
            cells,
        }
    }

    pub fn at(&self, x: usize, z: usize) -> Cell {
        if x < self.w && z < self.h {
            self.cells[z * self.w + x]
        } else {
            Cell::Solid
        }
    }

    /// 월드 자리 → 칸.
    pub fn cell_of(&self, p: Vec3) -> Option<(usize, usize)> {
        let fx = ((p.x - self.origin.x) / self.cell).floor();
        let fz = ((p.z - self.origin.y) / self.cell).floor();
        (fx >= 0.0 && fz >= 0.0 && (fx as usize) < self.w && (fz as usize) < self.h)
            .then_some((fx as usize, fz as usize))
    }

    /// `a`에서 `b`까지 곧은 줄이 벽(`Solid`)을 지나지 않나 — 기둥 · 소품 같은 상자는 보지 않는다(벽만, 12차 QA). 지도 밖도 벽.
    /// 칸의 4분의 1마다 짚는다.
    pub fn sight(&self, a: Vec3, b: Vec3) -> bool {
        let span = vec3(b.x - a.x, 0.0, b.z - a.z);
        let steps = (span.length() / (self.cell * 0.25)).ceil().max(1.0) as usize;
        (0..=steps).all(|i| {
            let p = a + span * (i as f32 / steps as f32);
            self.cell_of(p)
                .is_some_and(|(x, z)| !matches!(self.at(x, z), Cell::Solid))
        })
    }

    /// `at` 둘레 `r` 안에 한가운데가 들 수 있는 칸들(0370 — 그 네모를 덮는 칸만, z 먼저 x 다음의 차례: 지도 전체를 훑는 것과
    /// 같은 차례다). 지도 밖은 빼고.
    pub fn cells_near(&self, at: Vec3, r: f32) -> impl Iterator<Item = (usize, usize)> {
        let lo = |v: f32, o: f32| (((v - r - o) / self.cell).floor().max(0.0)) as usize;
        let hi = |v: f32, o: f32, n: usize| {
            ((((v + r - o) / self.cell).floor() + 1.0).max(0.0) as usize).min(n)
        };
        let (x0, x1) = (lo(at.x, self.origin.x), hi(at.x, self.origin.x, self.w));
        let (z0, z1) = (lo(at.z, self.origin.y), hi(at.z, self.origin.y, self.h));
        (z0..z1.max(z0)).flat_map(move |z| (x0..x1.max(x0)).map(move |x| (x, z)))
    }

    /// 칸의 최소 모서리.
    fn min_of(&self, x: usize, z: usize) -> Vec2 {
        self.origin + vec2(x as f32, z as f32) * self.cell
    }

    pub fn center(&self, x: usize, z: usize) -> Vec3 {
        let m = self.min_of(x, z) + Vec2::splat(self.cell * 0.5);
        vec3(
            m.x,
            self.height_in(x, z, vec3(m.x, 0.0, m.y)).unwrap_or(0.0),
            m.y,
        )
    }

    /// 칸 (x, z) 안의 점 `p`(칸 밖이면 칸 안 가장 가까운 점)의 땅 높이. 벽·허공이면 None.
    pub fn height_in(&self, x: usize, z: usize, p: Vec3) -> Option<f32> {
        match self.at(x, z) {
            Cell::Solid => None,
            Cell::Flat(h) => Some(h),
            Cell::Ramp { x_axis, from, to } => {
                let m = self.min_of(x, z);
                let k = if x_axis {
                    (p.x - m.x) / self.cell
                } else {
                    (p.z - m.y) / self.cell
                };
                Some(from + (to - from) * k.clamp(0.0, 1.0))
            }
        }
    }

    /// 월드 자리의 땅 높이(격자 밖·벽이면 0 — 그 자리엔 서지 못한다).
    pub fn height(&self, p: Vec3) -> f32 {
        self.cell_of(p)
            .and_then(|(x, z)| self.height_in(x, z, p))
            .unwrap_or(0.0)
    }

    /// 원(`p`, `r`)을 발 높이 `feet`에서 걸을 수 없는 칸 밖으로 밀어낸다: 발보다 `step_up` 넘게 높은 칸(걸을 때 `GROUND_STEP`,
    /// 공중이면 0 — 발이 턱 높이를 넘어야 올라선다), `can_drop`이 거짓이면 걸음 넘게 낮은 칸도.
    /// 높이는 그 칸에서 원에 가장 가까운 점의 높이(경사로는 맞닿은 변).
    pub fn push_circle(&self, p: Vec3, r: f32, feet: f32, step_up: f32, can_drop: bool) -> Vec3 {
        let Some((cx, cz)) = self.cell_of(p) else {
            return p;
        };
        let mut q = p;
        for dz in -1i32..=1 {
            for dx in -1i32..=1 {
                if dx == 0 && dz == 0 {
                    continue;
                }
                let (x, z) = (cx as i32 + dx, cz as i32 + dz);
                // 격자 밖은 벽처럼 막는다(스테이지는 벽이 두르지만, 격자 끝에서 땅 0으로 걸어 나가지 않게).
                let outside = x < 0 || z < 0 || x as usize >= self.w || z as usize >= self.h;
                let m = self.origin + vec2(x as f32, z as f32) * self.cell;
                if outside {
                    let near = vec2(
                        q.x.clamp(m.x, m.x + self.cell),
                        q.z.clamp(m.y, m.y + self.cell),
                    );
                    let d = vec2(q.x, q.z) - near;
                    let len = d.length();
                    if len < r && len > 1e-5 {
                        let push = d / len * (r - len);
                        q.x += push.x;
                        q.z += push.y;
                    }
                    continue;
                }
                let (x, z) = (x as usize, z as usize);
                let near = vec3(
                    q.x.clamp(m.x, m.x + self.cell),
                    0.0,
                    q.z.clamp(m.y, m.y + self.cell),
                );
                // 걸을 수 없는 칸(벽·빈칸)은 늘 막는다 — 벽 칸은 벽 상자도 막지만, 벽 없이 바위 단으로 두른 서막 숲(0262)의 빈칸은
                // 이것만 막는다(2026-11-22 사장 "숲의 각종 지형을 그냥 통과할 수 있는 버그" — 예전엔 벽 상자에 맡기고 건너뛰었다).
                let blocks = match self.height_in(x, z, near) {
                    None => true,
                    Some(gh) => gh > feet + step_up || (!can_drop && gh < feet - GROUND_STEP),
                };
                if !blocks {
                    continue;
                }
                let d = vec2(q.x - near.x, q.z - near.z);
                let len = d.length();
                if len < r && len > 1e-5 {
                    let push = d / len * (r - len);
                    q.x += push.x;
                    q.z += push.y;
                }
            }
        }
        q
    }

    /// `p`에서 `dir`(가로, 단위)로 `reach` m 안의 걷는 땅이 가장 많이 꺼진 깊이(m, 없으면 0). 벽 · 바위 단에 막히면 거기까지만 본다.
    pub fn drop_ahead(&self, p: Vec3, dir: Vec3, reach: f32) -> f32 {
        let here = self.height(p);
        let mut deep = 0.0f32;
        let mut d = 0.5;
        while d <= reach {
            let q = p + dir * d;
            match self.cell_of(q) {
                Some((x, z)) if !matches!(self.at(x, z), Cell::Solid) => {
                    deep = deep.max(here - self.height(q))
                }
                _ => break,
            }
            d += 0.5;
        }
        deep
    }

    /// 두 칸이 이웃끼리 걸어서(적처럼) 오갈 수 있나: 맞닿은 변 가운데에서 높이 차 ≤ 걸음.
    pub fn passable(&self, a: (usize, usize), b: (usize, usize)) -> bool {
        self.edge_heights(a, b)
            .is_some_and(|(ha, hb)| (ha - hb).abs() <= GROUND_STEP)
    }

    /// 맞닿은 두 칸의 맞닿은 변 가운데(xz)와 그 자리의 두 칸 높이(벽 칸이면 없음).
    pub fn edge_heights(&self, a: (usize, usize), b: (usize, usize)) -> Option<(f32, f32)> {
        let e = self.edge_mid(a, b);
        Some((self.height_in(a.0, a.1, e)?, self.height_in(b.0, b.1, e)?))
    }

    /// 맞닿은 두 칸의 맞닿은 변 가운데(y = 0).
    pub fn edge_mid(&self, a: (usize, usize), b: (usize, usize)) -> Vec3 {
        let edge =
            (self.min_of(a.0, a.1) + self.min_of(b.0, b.1)) * 0.5 + Vec2::splat(self.cell * 0.5);
        vec3(edge.x, 0.0, edge.y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 5×3 격자(칸 2m): 왼쪽 두 칸 바닥 0, 가운데 경사로 0 → 1, 오른쪽 두 칸 단 1m. 가운데 줄 아래는 0.5m 턱.
    fn yard() -> Ground {
        use Cell::*;
        let r = Ramp {
            x_axis: true,
            from: 0.0,
            to: 1.0,
        };
        Ground::new(
            5,
            3,
            2.0,
            vec![
                Flat(0.0),
                Flat(0.0),
                Flat(0.0),
                Flat(0.0),
                Flat(0.0), //
                Flat(0.0),
                Flat(0.0),
                r,
                Flat(1.0),
                Flat(1.0), //
                Flat(0.5),
                Flat(0.5),
                Solid,
                Flat(1.0),
                Flat(1.0),
            ],
        )
    }

    #[test]
    fn a_ramp_rises_smoothly_across_its_cell() {
        let g = yard();
        let c = g.center(2, 1);
        assert!((c.y - 0.5).abs() < 1e-5, "ramp middle {}", c.y);
        let left = vec3(c.x - 0.99, 0.0, c.z);
        let right = vec3(c.x + 0.99, 0.0, c.z);
        assert!(g.height(left) < 0.02 && g.height(right) > 0.98);
    }

    #[test]
    fn a_ledge_above_the_step_blocks_walking_but_not_a_high_enough_jump() {
        let g = yard();
        // 바닥(0)에서 아래 줄 0.5m 턱 쪽으로 걷기: 막힌다.
        let edge = g.min_of(0, 2).y; // 턱 칸의 위 변(z)
        let p = vec3(-3.0, 0.0, edge - 0.1);
        let q = g.push_circle(p, 0.35, 0.0, GROUND_STEP, true);
        assert!(q.z < p.z - 0.2, "pushed back from the ledge: {q:?}");
        // 발이 0.5m 위(점프)면 그대로 넘어간다 — 0.4m(모자람)면 막힌다.
        assert!(g.push_circle(p, 0.35, 0.4, 0.0, true).z < p.z - 0.2);
        assert_eq!(g.push_circle(p, 0.35, 0.5, 0.0, true), p);
    }

    #[test]
    fn players_may_drop_down_but_enemies_stay_on_their_level() {
        let g = yard();
        // 0.5m 턱 위(아래 줄)에서 바닥 쪽 변으로: 플레이어는 지나가고 적은 막힌다.
        let edge = g.min_of(0, 2).y;
        let p = vec3(-3.0, 0.0, edge + 0.1);
        assert_eq!(g.push_circle(p, 0.35, 0.5, 0.0, true), p);
        assert!(g.push_circle(p, 0.35, 0.5, GROUND_STEP, false).z > p.z + 0.2);
    }

    /// 0398: 뛰어내리기 안내가 묻는 것 — 턱 앞에서는 꺼진 깊이, 오르막 · 벽 앞에서는 0.
    #[test]
    fn the_drop_ahead_is_measured_toward_where_one_looks() {
        let g = yard();
        let top = g.center(3, 1);
        assert!((g.drop_ahead(top, Vec3::NEG_X, 5.0) - 1.0).abs() < 1e-4);
        let low = g.center(0, 1);
        assert_eq!(g.drop_ahead(low, Vec3::X, 5.0), 0.0, "looking uphill");
        assert_eq!(g.drop_ahead(low, Vec3::NEG_X, 5.0), 0.0, "the edge");
    }

    #[test]
    fn enemies_find_the_ramp_to_reach_the_platform() {
        let g = yard();
        let start = g.center(0, 0);
        let goal = g.center(4, 1);
        let nav0 = crate::nav::Nav::build(Some(&g), &[], 10.0);
        assert!(
            !nav0.clear(g.center(1, 2), goal, 0.4),
            "the 0.5 ledge row cannot walk straight onto the 1m platform"
        );
        let nav = crate::nav::Nav::build(Some(&g), &[], 10.0);
        let dist = nav.flow(goal);
        let mut p = start;
        let mut seen = vec![];
        for _ in 0..40 {
            match nav.waypoint(&dist, p, 0.4) {
                Some(n) => {
                    // 0.5m씩 그쪽으로(적처럼) — 지나는 칸을 적는다.
                    let d = n - p;
                    p += d.normalize_or_zero() * d.length().min(0.5);
                    p.y = g.height(p);
                    if seen.last() != g.cell_of(p).as_ref() {
                        seen.push(g.cell_of(p).unwrap());
                    }
                }
                None => break,
            }
        }
        assert_eq!(g.cell_of(p), Some((4, 1)), "reached the platform: {seen:?}");
        assert!(seen.contains(&(2, 1)), "via the ramp: {seen:?}");
        // 0.5m 턱 줄에서도 이제 길이 있다 — 적은 1m까지 뛰어오른다(0100). 경사로 쪽이 가까우면 그리로 돈다(위 시험).
        assert!(dist[2 * 5] < u16::MAX);
    }
}
