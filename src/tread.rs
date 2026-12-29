//! 바닥에 밴 자국(0400): 걸어 다닌 밝은 길 + 지역의 큰 무늬(종 아래의 먼지 고리 · 갈비뼈의 띠). 빛 지도(`scenery`)에 곱하는 몫이라
//! 정점도 텍스처도 늘지 않는다. 그림만이다 — 부딪힘 · 길찾기 · 적은 이것을 모른다.
//!
//! **길은 진짜다**(0316 2): 깨어난 자리에서 문지기 자리까지 걷는 칸을 실제로 이은 줄이라, 밝은 쪽을 따라가면 늘 깊은 곳에 닿는다.
//! 예고 · 울림판과 헷갈리지 않게: 테두리를 긋지 않고(끝이 사라진다) 밝기만 조금 바꾸고, 움직이지 않는다.
use macroquad::prelude::*;

use crate::det::Det;
use crate::overhead::Over;
use crate::stage::{Level, CELL};

/// 지역마다의 세기(`FloorLook::wear`). 모두 0이면 셈하지 않는다.
#[derive(Clone, Copy, Debug)]
pub struct Wear {
    /// 길 가운데가 곁의 바닥보다 밝은 몫(0.3 = 30%).
    pub path: f32,
    /// 무늬(고리 · 띠)의 밝은 몫.
    pub mark: f32,
}

impl Wear {
    pub const NONE: Wear = Wear {
        path: 0.0,
        mark: 0.0,
    };
}

/// 길의 반폭(m) — 가운데 이만큼은 고르게 밝고, 그 밖 `PATH_FADE`에 걸쳐 사라진다.
const PATH_HALF: f32 = 1.3;
const PATH_FADE: f32 = 2.4;
/// 종 아래 먼지 고리: 고리 사이(m) · 종 입의 반지름의 몇 배까지 번지나.
const RING_GAP: f32 = 1.5;
const RING_REACH: f32 = 3.6;
/// 갈비뼈 띠의 반폭(m).
const BAND_HALF: f32 = 0.75;

/// 바닥의 자국 — 자리마다의 밝기 몫(1 = 그대로).
pub struct Tread {
    wear: Wear,
    path: Vec<Vec2>,
    rings: Vec<(Vec2, f32)>,
    bands: Vec<(Vec2, Vec2)>,
}

impl Tread {
    pub fn new(lv: &Level, over: &[Over], wear: Wear, goal: Option<Vec3>) -> Tread {
        let spot = |s: crate::overhead::Spot| {
            let c = lv.at(0, 0) + vec3(s.0, 0.0, s.1) * CELL;
            vec2(c.x, c.z)
        };
        let mut rings = Vec::new();
        let mut bands = Vec::new();
        if wear.mark > 0.0 {
            for o in over {
                match *o {
                    Over::Bell { at, r, .. } => rings.push((spot(at), r)),
                    Over::Rib { a, b, .. } => bands.push((spot(a), spot(b))),
                    Over::Root { .. }
                    | Over::Lean { .. }
                    | Over::Tree { .. }
                    | Over::Tower { .. }
                    | Over::Arch { .. }
                    | Over::Rope { .. } => {}
                }
            }
        }
        let path = match goal {
            Some(g) if wear.path > 0.0 => smooth(&route(lv, lv.player_start, g)),
            _ => Vec::new(),
        };
        Tread {
            wear,
            path,
            rings,
            bands,
        }
    }

    /// 자리 `p`(월드 xz)의 밝기 몫.
    pub fn tone(&self, p: Vec2) -> f32 {
        if self.path.is_empty() && self.rings.is_empty() && self.bands.is_empty() {
            return 1.0;
        }
        // 가장자리가 자로 그은 듯하지 않게 자리마다 조금 흔든다.
        let wob = 0.45 * ((p.x * 0.9).sin_d() * (p.y * 0.7 + 1.3).sin_d());
        let mut near = f32::MAX;
        for w in self.path.windows(2) {
            near = near.min(seg_dist(p, w[0], w[1]));
        }
        let on = ease(1.0 - (near + wob - PATH_HALF) / PATH_FADE);
        let mut mark: f32 = 0.0;
        for (c, r) in &self.rings {
            let d = p.distance(*c);
            let far = r * RING_REACH;
            if d < far {
                // 종 바로 밑은 고르게 밝고, 밖으로 갈수록 옅어지는 고리.
                let wave = 0.5 + 0.5 * (d / RING_GAP * std::f32::consts::TAU + wob * 0.6).cos_d();
                mark = mark.max(ease(1.0 - d / far) * if d < RING_GAP * 0.5 { 1.0 } else { wave });
            }
        }
        for (a, b) in &self.bands {
            let d = seg_dist(p, *a, *b) + wob * 0.4;
            mark = mark.max(ease(1.0 - (d - BAND_HALF * 0.5) / BAND_HALF));
        }
        1.0 + self.wear.path * on + self.wear.mark * mark
    }
}

/// 자국을 0.5m 눈금에 적어 둔 것 — 빛 지도(0.125m)는 이것을 곧게 이어 읽는다(칸마다 길을 다 재면 굽기가 길어진다).
pub struct Grid {
    origin: Vec2,
    w: usize,
    h: usize,
    v: Vec<f32>,
}
const GRID: f32 = 0.5;

impl Grid {
    /// 자국이 없는 지역은 `None`.
    pub fn new(lv: &Level, t: &Tread) -> Option<Grid> {
        if t.path.is_empty() && t.rings.is_empty() && t.bands.is_empty() {
            return None;
        }
        let origin = vec2(-(lv.w as f32) * CELL * 0.5, -(lv.h as f32) * CELL * 0.5);
        let n = |cells: usize| (cells as f32 * CELL / GRID) as usize + 2;
        let (w, h) = (n(lv.w), n(lv.h));
        let v = (0..w * h)
            .map(|i| t.tone(origin + vec2((i % w) as f32, (i / w) as f32) * GRID))
            .collect();
        Some(Grid { origin, w, h, v })
    }

    pub fn at(&self, p: Vec2) -> f32 {
        let q = ((p - self.origin) / GRID).clamp(
            Vec2::ZERO,
            vec2(self.w as f32 - 1.001, self.h as f32 - 1.001),
        );
        let (x, z) = (q.x as usize, q.y as usize);
        let (fx, fz) = (q.x.fract(), q.y.fract());
        let g = |i: usize, j: usize| self.v[j * self.w + i];
        let top = g(x, z) + (g(x + 1, z) - g(x, z)) * fx;
        let low = g(x, z + 1) + (g(x + 1, z + 1) - g(x, z + 1)) * fx;
        top + (low - top) * fz
    }
}

fn ease(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn seg_dist(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

/// 걷는 칸을 이은 길(칸 가운데들) — 벽에서 먼 칸을 고른다(방의 가운데를 지난다). 닿지 못하면 빈 줄.
pub fn route(lv: &Level, from: Vec3, to: Vec3) -> Vec<Vec2> {
    let (Some(s), Some(g)) = (lv.cell_of(from), lv.cell_of(to)) else {
        return Vec::new();
    };
    let (w, h) = (lv.w, lv.h);
    let idx = |x: usize, z: usize| z * w + x;
    // 벽까지의 칸 수(5까지만).
    let room = |x: usize, z: usize| -> i32 {
        for r in 1..5i32 {
            for (dx, dz) in [(r, 0), (-r, 0), (0, r), (0, -r)] {
                let (nx, nz) = (x as i32 + dx, z as i32 + dz);
                if nx < 0 || nz < 0 || !lv.walkable(nx as usize, nz as usize) {
                    return r;
                }
            }
        }
        5
    };
    let mut cost = vec![u32::MAX; w * h];
    let mut came = vec![usize::MAX; w * h];
    let mut heap = std::collections::BinaryHeap::new();
    cost[idx(s.0, s.1)] = 0;
    heap.push((std::cmp::Reverse(0u32), s.0, s.1));
    while let Some((std::cmp::Reverse(c), x, z)) = heap.pop() {
        if (x, z) == g {
            break;
        }
        if c > cost[idx(x, z)] {
            continue;
        }
        for (dx, dz) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
            let (nx, nz) = (x as i32 + dx, z as i32 + dz);
            if nx < 0 || nz < 0 || nx as usize >= w || nz as usize >= h {
                continue;
            }
            let (nx, nz) = (nx as usize, nz as usize);
            if !lv.walkable(nx, nz) {
                continue;
            }
            let c = c + 4 + (5 - room(nx, nz)) as u32 * 2;
            if c < cost[idx(nx, nz)] {
                cost[idx(nx, nz)] = c;
                came[idx(nx, nz)] = idx(x, z);
                heap.push((std::cmp::Reverse(c), nx, nz));
            }
        }
    }
    if cost[idx(g.0, g.1)] == u32::MAX {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut k = idx(g.0, g.1);
    while k != usize::MAX {
        let c = lv.at(k % w, k / w);
        out.push(vec2(c.x, c.z));
        k = came[k];
    }
    out.reverse();
    out
}

/// 칸의 계단을 편다: 곁 다섯의 평균을 세 번, 셋에 하나만 남긴다.
fn smooth(p: &[Vec2]) -> Vec<Vec2> {
    if p.len() < 4 {
        return p.to_vec();
    }
    let mut q = p.to_vec();
    for _ in 0..3 {
        let src = q.clone();
        for (i, v) in q.iter_mut().enumerate().take(src.len() - 1).skip(1) {
            let (a, b) = (i.saturating_sub(2), (i + 2).min(src.len() - 1));
            *v = src[a..=b].iter().copied().sum::<Vec2>() / (b - a + 1) as f32;
        }
    }
    let last = q[q.len() - 1];
    let mut out: Vec<Vec2> = q.iter().copied().step_by(3).collect();
    out.push(last);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stage::{StageRun, STAGES};

    fn tread(i: usize) -> (StageRun, Tread) {
        let (run, _) = StageRun::start(STAGES[i]);
        let goal = run.level.marks_of(run.def.boss.0).next();
        let t = Tread::new(&run.level, run.def.over, run.def.env.floor.wear, goal);
        (run, t)
    }

    /// 밝은 길은 진짜다(0316 2): 깨어난 자리에서 문지기 자리까지 이어지고, 벽을 지나지 않는다.
    #[test]
    fn the_worn_path_leads_from_waking_to_the_gatekeeper() {
        for i in [4, 5] {
            let (run, t) = tread(i);
            let lv = &run.level;
            let boss = lv.marks_of(run.def.boss.0).next().unwrap();
            let flat = |p: Vec3| vec2(p.x, p.z);
            assert!(t.path.len() > 12, "{}", t.path.len());
            assert!(t.path[0].distance(flat(lv.player_start)) < CELL);
            assert!(t.path[t.path.len() - 1].distance(flat(boss)) < CELL);
            for p in &t.path {
                let (x, z) = lv.cell_of(vec3(p.x, 0.0, p.y)).unwrap();
                assert!(lv.walkable(x, z), "{} at {p}", run.def.find_prefix);
            }
        }
    }

    /// 자국은 조용하다(0140): 바닥을 어둡게 하지 않고, 겹쳐도 6할보다 더 밝게 하지 않는다. 자국이 없는 지역은 셈도 없다.
    #[test]
    fn marks_on_the_floor_stay_quiet() {
        for i in [4, 5] {
            let (run, t) = tread(i);
            let g = Grid::new(&run.level, &t).unwrap();
            let (lo, hi) =
                g.v.iter()
                    .fold((f32::MAX, 0.0f32), |m, v| (m.0.min(*v), m.1.max(*v)));
            assert!(lo >= 1.0 && hi <= 1.6, "{lo} .. {hi}");
            // 눈금 위에서는 적은 값 그대로 읽는다.
            let p = g.origin + vec2(20.0, 31.0) * GRID;
            assert!((g.at(p) - t.tone(p)).abs() < 1e-3);
        }
        let (run, t) = tread(0);
        assert!(Grid::new(&run.level, &t).is_none());
    }
}
