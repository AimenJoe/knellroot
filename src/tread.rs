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
    /// 바닥 전체에 짜인 결(0401).
    pub weave: Weave,
}

/// 바닥 전체의 결(0401 — 뒤쪽 지역 셋). 빛 지도의 화소마다 곱한다. 안의 수는 세기(0..1).
#[derive(Clone, Copy, Debug)]
pub enum Weave {
    None,
    /// 실이 끌려간 홈(빈 자리): 어디서 보아도 문지기의 자리 한 점으로 모이는 옅은 줄. 가까워질수록 둘이 하나로 합쳐진다.
    Drawn(f32),
    /// 갈라진 마른 땅(목마른 뿌리): 금은 어둡고, 땅 조각마다 밝기가 조금 다르다.
    Cracked(f32),
    /// 한 줄(뿌리 아래): 가장 굵은 실이 끌려 내려간 자국 하나 — 걸어온 길을 따라 마지막 자리까지 끊기지 않는다.
    OneLine(f32),
}

impl Wear {
    pub const NONE: Wear = Wear {
        path: 0.0,
        mark: 0.0,
        weave: Weave::None,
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

/// 끌린 홈(`Weave::Drawn`) 사이(m — 이 값과 두 배 사이를 오간다) · 홈의 반폭(m) · 앉았던 자리의 반지름(m).
const DRAWN_GAP: f32 = 1.5;
const DRAWN_HALF: f32 = 0.27;
const DRAWN_SEAT: f32 = 3.2;
/// 땅 조각(`Weave::Cracked`)의 크기(m) · 금의 반폭(m) · 조각마다의 밝기 차(±, 세기에 곱한다).
const PLATE: f32 = 2.4;
const CRACK_HALF: f32 = 0.17;
const PLATE_TONE: f32 = 0.3;
/// 한 줄(`Weave::OneLine`)의 골 반폭 · 테까지의 거리(m) · 좌우로 흔들리는 폭(m).
const LINE_HALF: f32 = 0.2;
const LINE_LIP: f32 = 0.52;
const LINE_WANDER: f32 = 0.35;

/// 바닥의 자국 — 자리마다의 밝기 몫(1 = 그대로).
pub struct Tread {
    wear: Wear,
    /// 문지기의 자리(끌린 홈이 모이는 점).
    goal: Option<Vec2>,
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
                    | Over::Rope { .. }
                    | Over::Strand { .. }
                    | Over::Reach { .. }
                    | Over::Tap { .. } => {}
                }
            }
        }
        let path = match goal {
            Some(g) if wear.path > 0.0 => smooth(&route(lv, lv.player_start, g)),
            _ => Vec::new(),
        };
        Tread {
            wear,
            goal: goal.map(|g| vec2(g.x, g.z)),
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

    /// 바닥 결의 밝기 몫 — 가는 줄이라 0.5m 눈금(`Grid`)에 적지 않고 빛 지도의 화소마다 잰다.
    pub fn weave(&self, p: Vec2) -> f32 {
        match self.wear.weave {
            Weave::None => 1.0,
            Weave::Drawn(k) => self.goal.map_or(1.0, |g| 1.0 + k * drawn(p - g)),
            Weave::Cracked(k) => 1.0 - k * cracked(p),
            Weave::OneLine(k) => {
                let wander = LINE_WANDER * ((p.y * 0.21).sin_d() + (p.x * 0.17 + 0.9).sin_d());
                let mut near = f32::MAX;
                for w in self.path.windows(2) {
                    // 길에서 옆으로 비낀 줄: 길의 오른쪽을 +로 재어 흔들림만큼 민다.
                    let d = (w[1] - w[0]).normalize_or(Vec2::Y);
                    let off = d.perp() * wander;
                    near = near.min(seg_dist(p, w[0] + off, w[1] + off));
                }
                // 골은 어둡고 양쪽 테가 밝다 — 눌려 끌린 자국.
                let deep = ease(1.0 - near / LINE_HALF);
                let lip = ease(1.0 - (near - LINE_LIP).abs() / 0.3);
                1.0 + k * (lip - 0.8 * deep)
            }
        }
    }
}

/// 점 `v`(모이는 자리에서 잰 자리)에 홈이 있나 0..1. 줄의 각 사이를 거리마다 반으로 접어, 둘이 하나로 합쳐지며 모인다.
fn drawn(v: Vec2) -> f32 {
    let d = v.length();
    if d < DRAWN_SEAT {
        // 앉았던 자리: 닳은 둥근 돌.
        return ease((DRAWN_SEAT - d) / 0.6) * 0.8;
    }
    let turn = v.y.atan2_d(v.x) / std::f32::consts::TAU + 0.5;
    // 이 거리에서 줄 사이가 `DRAWN_GAP` ~ 두 배가 되는 2의 거듭제곱 개.
    let mut n = 8.0f32;
    while std::f32::consts::TAU * d / (n * 2.0) > DRAWN_GAP {
        n *= 2.0;
    }
    let line = |n: f32| -> f32 {
        let i = (turn * n).round();
        // 줄마다 조금 비껴 있고(자로 잰 부챗살이 되지 않게) 몇은 빠졌다.
        let id = (i as i32).rem_euclid(n as i32);
        // 굵은 줄(짝수 — 안쪽까지 가는 것)의 비낌은 접힌 뒤에도 같아야 이어진다.
        let (mut a, mut m) = (id, n as i32);
        while a % 2 == 0 && m > 8 {
            a /= 2;
            m /= 2;
        }
        if hash(a, m, 1) > 0.8 {
            return 0.0;
        }
        let bend = (hash(a, m, 2) - 0.5) * 0.7 + 0.12 * (d * 0.35 + hash(a, m, 3) * 6.0).sin_d();
        let off = (turn * n - i) / n * std::f32::consts::TAU * d - bend;
        ease(1.0 - off.abs() / DRAWN_HALF) * (0.55 + 0.45 * hash(a, m, 4))
    };
    line(n)
}

/// 갈라진 땅의 어두운 몫 0..1 — 금은 1, 조각의 속은 조각마다 조금.
fn cracked(p: Vec2) -> f32 {
    // 자로 그은 금이 되지 않게 자리를 조금 비튼다.
    let q = p + vec2((p.y * 1.7).sin_d(), (p.x * 1.9 + 0.7).sin_d()) * 0.12;
    let c = (q / PLATE).floor();
    let (mut a, mut b) = ((f32::MAX, Vec2::ZERO, 0.0f32), (f32::MAX, Vec2::ZERO));
    for dz in -1..=1 {
        for dx in -1..=1 {
            let (i, j) = (c.x as i32 + dx, c.y as i32 + dz);
            let s = vec2(
                i as f32 + 0.12 + 0.76 * hash(i, j, 1),
                j as f32 + 0.12 + 0.76 * hash(i, j, 2),
            ) * PLATE;
            let d = q.distance_squared(s);
            if d < a.0 {
                b = (a.0, a.1);
                a = (d, s, hash(i, j, 3));
            } else if d < b.0 {
                b = (d, s);
            }
        }
    }
    // 두 조각의 가운데 금까지의 거리.
    let edge = (b.0 - a.0) / (2.0 * a.1.distance(b.1)).max(1e-3);
    let line = ease(1.0 - edge / (CRACK_HALF * (0.7 + 0.9 * a.2)));
    line.max(PLATE_TONE * a.2)
}

fn hash(a: i32, b: i32, k: u32) -> f32 {
    let mut x = (a as u32).wrapping_mul(0x9E37_79B1)
        ^ (b as u32).wrapping_mul(0x85EB_CA77)
        ^ k.wrapping_mul(0xC2B2_AE3D);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 13;
    (x & 0xffff) as f32 / 65535.0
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
        for i in [4, 5, 7, 8] {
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

    /// 바닥 전체의 결(0401)도 조용하다: 가장 어두운 금도 바닥의 3분의 1은 남고, 고르게 보면 바닥의 밝기를 크게 바꾸지 않는다(이웃
    /// 지역끼리의 밝기 차 — `neighbouring_regions_differ_in_floor_brightness` — 가 그대로 선다).
    #[test]
    fn the_weave_keeps_the_floor_readable() {
        for i in [6, 7, 8] {
            let (run, t) = tread(i);
            let lv = &run.level;
            let (mut lo, mut hi, mut sum, mut n) = (f32::MAX, 0.0f32, 0.0, 0.0);
            for z in 0..lv.h {
                for x in (0..lv.w).filter(|x| lv.walkable(*x, z)) {
                    let c = lv.at(x, z);
                    for k in 0..16 {
                        let v = t.weave(
                            vec2(c.x, c.z) + vec2((k % 4) as f32, (k / 4) as f32) * 0.5 - 0.75,
                        );
                        (lo, hi, sum, n) = (lo.min(v), hi.max(v), sum + v, n + 1.0);
                    }
                }
            }
            let mean = sum / n;
            assert!(lo > 0.33 && hi < 1.7, "{i}: {lo} .. {hi}");
            assert!((0.8..1.15).contains(&mean), "{i}: 평균 {mean}");
        }
    }

    /// 빈 자리의 홈은 문지기의 자리를 가리킨다(0316 2 — 길 안내는 진짜다): 홈 위에서 그쪽으로 걸어가면 홈이 이어진다.
    #[test]
    fn the_drawn_grooves_lead_to_the_seat() {
        let (_, t) = tread(6);
        let g = t.goal.unwrap();
        let mut on = 0;
        for a in 0..2880 {
            let dir = Vec2::from_angle(a as f32 / 2880.0 * std::f32::consts::TAU);
            if t.weave(g + dir * 60.0) < 1.35 {
                continue;
            }
            on += 1;
            // 4m 앞에서도 그 줄 위다(비낌 0.3m 안).
            let ahead = (-6..=6)
                .map(|k| t.weave(g + dir * 56.0 + dir.perp() * (k as f32 * 0.05)))
                .fold(0.0f32, f32::max);
            assert!(ahead > 1.3, "{a}: {ahead}");
        }
        assert!(on > 80, "{on}");
    }
}
