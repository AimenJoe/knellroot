//! 머리 위의 것(0398): 뿌리 아치 · 기운 큰 줄기 · 높은 고목 · 무너진 돌 아치 — 숄더뷰의 빈 하늘을 채우고, 지나가며 앞을 스친다.
//!
//! 두 시점은 같은 월드를 본다. 그런데 쿼터뷰는 위에서 내려다보므로 머리 위의 것이 싸움터를 덮는다 — 그래서 **시점의 몫**으로 갈라
//! 보인다: 숄더뷰(`quarter_share` 0)에서는 또렷하고, 쿼터뷰(1)에서는 옅은 자취(`QUARTER_GHOST`)만 남는다. 발치
//! (땅에서 `CLEAR_M` 아래)는 두 시점에 다 또렷하다 — 거기 무엇이 서 있다는 것은 쿼터뷰에서도 안다.
//!
//! 규칙(시험이 지킨다): 발치는 걷지 못하는 칸에만 서고(부딪힘 상자가 없다), 걷는 칸 위로는 `CLEAR_M` 넘게 떠 있다(뛰어도 닿지
//! 않는다). 지형처럼 한 번 굽되 상주 묶음에는 넣지 않는다 — 쿼터뷰 내내 옅어서 묶음이 늘 풀린다(0355).
use macroquad::prelude::*;

use crate::det::Det;
use crate::scenery::Piece;
use crate::stage::{Level, Light};

/// 걷는 칸 위로 이만큼(m)은 비운다 — 방랑자의 키 1.8 + 뛰기 0.9 + 여유. 이 아래의 조각은 "발치"라 두 시점에 다 보인다.
pub const CLEAR_M: f32 = 3.0;
/// 쿼터뷰에서 남는 진하기 — 자취만(무엇이 지나가는지는 알되 밑의 적 · 예고를 덮지 않는다).
pub const QUARTER_GHOST: f32 = 0.1;

/// 지도의 칸 자리(열, 행 — 소수면 칸 사이). 스테이지 표가 적는다.
pub type Spot = (f32, f32);

/// 스테이지 표의 한 줄. 높이(`top`)는 두 발치 가운데 높은 땅에서 잰 m, 굵기(`r`)는 m.
#[derive(Clone, Copy, Debug)]
pub enum Over {
    /// 땅에서 나와 길을 넘어 다시 땅으로 드는 큰 뿌리.
    Root { a: Spot, b: Spot, top: f32, r: f32 },
    /// 기대어 쓰러진 큰 줄기: 발치 `foot` → 건너편 바위 단에 걸친 끝 `tip`(`tip`의 땅에서 `top` 위).
    Lean {
        foot: Spot,
        tip: Spot,
        top: f32,
        r: f32,
    },
    /// 곧게 선 고목: 앞을 스치는 기둥 + 머리 위의 잎.
    Tree { at: Spot, top: f32, r: f32 },
    /// 벽 위에 남은 탑 토막(벽 칸에 세운다). 벽 자체를 높이면 쿼터뷰에서 싸움터를 덮는다 — 높은 몫만 여기로 뺀다.
    Tower { at: Spot, top: f32, r: f32 },
    /// 돌 아치: 두 기둥과 그 위의 홍예(가운데 몇이 빠졌다).
    Arch { a: Spot, b: Spot, top: f32, r: f32 },
}

/// 구운 조각 하나 — 발치인가(두 시점에 다 또렷한가).
pub struct Bit {
    pub piece: Piece,
    pub low: bool,
    /// 가는 잔뿌리인가 — 쿼터뷰에서는 자취도 남기지 않는다(바닥에 그은 줄로 읽힌다).
    pub thin: bool,
}

impl Bit {
    /// 쿼터뷰에 남는 진하기: 발치는 그대로, 머리 위는 자취만, 잔뿌리는 없다.
    pub fn ghost(&self) -> f32 {
        match (self.low, self.thin) {
            (true, _) => 1.0,
            (false, true) => 0.0,
            (false, false) => QUARTER_GHOST,
        }
    }
}

impl Over {
    /// 가운데의 칸 자리(열, 행).
    pub fn mid(&self) -> Spot {
        match *self {
            Over::Root { a, b, .. } | Over::Arch { a, b, .. } => {
                ((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5)
            }
            Over::Lean { foot, tip, .. } => ((foot.0 + tip.0) * 0.5, (foot.1 + tip.1) * 0.5),
            Over::Tree { at, .. } | Over::Tower { at, .. } => at,
        }
    }

    /// 길 위에 걸쳐 있나(곧게 선 것은 아니다) — 시점을 바꿔 볼 만한 것.
    pub fn spans(&self) -> bool {
        match self {
            Over::Root { .. } | Over::Lean { .. } | Over::Arch { .. } => true,
            Over::Tree { .. } | Over::Tower { .. } => false,
        }
    }
}

/// 길 위에 걸친 것이 `r` m 안에 있나(가로 거리 — 시점 안내가 묻는다).
pub fn near(lv: &Level, list: &[Over], p: Vec3, r: f32) -> bool {
    list.iter().filter(|o| o.spans()).any(|o| {
        let s = o.mid();
        let c = lv.at(0, 0) + vec3(s.0, 0.0, s.1) * crate::stage::CELL;
        vec2(c.x - p.x, c.z - p.z).length() < r
    })
}

/// 쿼터뷰의 몫 0..1 — 모드가 아니라 카메라가 **실제로 내려다보는 각**으로 정한다: 숄더뷰 · 락온 · 보는 장면(성소에 드는 높은 자리)은 얕아서
/// 0, 쿼터뷰는 깊어서 1, 옮겨 가는 동안은 사이 값.
pub fn quarter_share(pos: Vec3, look: Vec3) -> f32 {
    let d = look - pos;
    let down = (-d.y).atan2_d(vec2(d.x, d.z).length()).to_degrees();
    ((down - SHALLOW_DEG) / (STEEP_DEG - SHALLOW_DEG)).clamp(0.0, 1.0)
}
const SHALLOW_DEG: f32 = 24.0;
const STEEP_DEG: f32 = 36.0;

/// 조각의 목표 진하기: `quarter` = 쿼터뷰의 몫 0..1(전환 동안 사이 값), `ghost` = 쿼터뷰에 남는 진하기(`Bit::ghost`), `hides` = 지금
/// 방랑자를 가린다.
pub fn want(quarter: f32, ghost: f32, hides: bool, faded: f32) -> f32 {
    let seen = 1.0 + (ghost - 1.0) * quarter.clamp(0.0, 1.0);
    if hides {
        seen.min(faded)
    } else {
        seen
    }
}

fn h(seed: u32, k: u32) -> f32 {
    let mut x = seed.wrapping_mul(0x9E37_79B1) ^ k.wrapping_mul(0x85EB_CA77);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 13;
    (x & 0xffff) as f32 / 65535.0
}

/// 칸 자리의 월드 점(땅 높이 — 걷지 못하는 칸이면 그 칸의 단 높이).
pub fn ground_at(lv: &Level, s: Spot) -> Vec3 {
    let (x, z) = (s.0.round() as usize, s.1.round() as usize);
    let c = lv.at(x, z);
    let (dx, dz) = (s.0 - x as f32, s.1 - z as f32);
    let p = c + vec3(dx, 0.0, dz) * crate::stage::CELL;
    let y = if lv.walkable(x, z) {
        lv.ground().height(p)
    } else {
        lv.height(x, z).unwrap_or(0.0)
    };
    vec3(p.x, y, p.z)
}

/// 등뼈: 줄마다의 점과 굵기. 발치는 땅속 0.4m에서 나온다.
pub fn spine(lv: &Level, o: &Over, seed: u32) -> Vec<(Vec3, f32)> {
    const N: usize = 18;
    let sink = Vec3::Y * 0.4;
    match *o {
        Over::Root { a, b, top, r } => {
            let (pa, pb) = (ground_at(lv, a) - sink, ground_at(lv, b) - sink);
            let peak = pa.y.max(pb.y) + 0.4 + top;
            let side = Vec3::Y.cross(pb - pa).normalize_or(Vec3::X);
            (0..=N)
                .map(|i| {
                    let t = i as f32 / N as f32;
                    // 홍예: 양 끝에서 가파르게 솟고 위는 편평하다.
                    let arc = 1.0 - (2.0 * t - 1.0).abs().powi(3);
                    let base = pa.lerp(pb, t);
                    let wig = (t * 7.0 + h(seed, 1) * 6.0).sin_d() * 0.35 * arc;
                    let p = vec3(base.x, base.y + (peak - base.y) * arc, base.z) + side * wig;
                    let k = 1.0 - 0.38 * arc + 0.1 * (t * 23.0 + h(seed, 2) * 6.0).sin_d();
                    (p, r * k)
                })
                .collect()
        }
        Over::Lean { foot, tip, top, r } => {
            let pa = ground_at(lv, foot) - sink;
            let pb = ground_at(lv, tip) + Vec3::Y * top;
            (0..=N)
                .map(|i| {
                    let t = i as f32 / N as f32;
                    // 제 무게로 가운데가 조금 처진다.
                    let sag = Vec3::Y * (t * std::f32::consts::PI).sin_d() * 0.35;
                    (pa.lerp(pb, t) - sag, r * (1.15 - 0.5 * t))
                })
                .collect()
        }
        Over::Tree { at, top, r } => {
            let pa = ground_at(lv, at) - sink;
            let lean = vec3(h(seed, 3) - 0.5, 0.0, h(seed, 4) - 0.5) * 1.6;
            (0..=N)
                .map(|i| {
                    let t = i as f32 / N as f32;
                    let p = pa + Vec3::Y * (top + 0.4) * t + lean * t * t;
                    // 밑동이 벌어진다.
                    (p, r * (0.62 + 0.75 * (1.0 - t).powi(6)))
                })
                .collect()
        }
        Over::Tower { at, top, r } => {
            let pa = ground_at(lv, at);
            vec![(pa, r), (pa + Vec3::Y * top, r)]
        }
        Over::Arch { a, b, top, r } => {
            let (pa, pb) = (ground_at(lv, a), ground_at(lv, b));
            let (y0, half) = (pa.y.max(pb.y), pa.distance(pb) * 0.5);
            // 기둥은 홍예가 시작하는 높이까지, 그 위는 반원(높이가 모자라면 눌린 반원).
            let rise = half.min(top * 0.55);
            let spring = y0 + top - rise;
            (0..=N)
                .map(|i| {
                    let ang = std::f32::consts::PI * i as f32 / N as f32;
                    let k = 0.5 - 0.5 * ang.cos_d();
                    let p = pa.lerp(pb, k);
                    (vec3(p.x, spring + rise * ang.sin_d(), p.z), r)
                })
                .collect()
        }
    }
}

/// 표의 줄들을 굽는다.
pub fn bake(lv: &Level, list: &[Over], live: f32, stone: Color, lights: &[Light]) -> Vec<Bit> {
    let mut out = Vec::new();
    for (i, o) in list.iter().enumerate() {
        let seed = 7919 * (i as u32 + 1);
        let pts = spine(lv, o, seed);
        match *o {
            Over::Root { .. } => {
                tube(&mut out, lv, &pts, crate::flora::ROOT, lights);
                hang(&mut out, lv, &pts, seed, live, lights);
            }
            Over::Lean { .. } => {
                tube(&mut out, lv, &pts, crate::flora::TRUNK, lights);
                hang(&mut out, lv, &pts, seed, live, lights);
            }
            Over::Tree { r, .. } => {
                tube(&mut out, lv, &pts, crate::flora::TRUNK, lights);
                crown(&mut out, pts[pts.len() - 1].0, seed, r, live, lights);
            }
            Over::Tower { at, r, .. } => {
                out.extend(pier(lv, at, pts[1].0.y, r, seed, stone, lights));
            }
            Over::Arch { a, b, r, .. } => {
                for (s, end) in [(a, pts[0].0), (b, pts[pts.len() - 1].0)] {
                    out.extend(pier(lv, s, end.y, r, seed, stone, lights));
                }
                voussoirs(&mut out, &pts, r, seed, stone, lights);
            }
        }
    }
    out
}

fn bit(lv: Option<&Level>, mut piece: Piece) -> Bit {
    let (lo, hi) = crate::render::bounds(piece.verts.iter().map(|v| v.position));
    piece.aabb = Some(crate::world::Aabb { min: lo, max: hi });
    let c = (lo + hi) * 0.5;
    let low = lv.is_some_and(|lv| is_low(lv, c, hi.y));
    Bit {
        piece,
        low,
        thin: false,
    }
}

/// 발치인가: 그 자리 땅에서 `CLEAR_M` 아래. 벽 위에 선 것은 발치가 없다(벽이 곧 발치다).
fn is_low(lv: &Level, p: Vec3, top: f32) -> bool {
    lv.cell_of(p).is_none_or(|(x, z)| lv.cell(x, z) != b'#') && top < feet_y(lv, p) + CLEAR_M
}

/// 그 자리 땅의 높이(걷지 못하는 칸은 단 높이).
fn feet_y(lv: &Level, p: Vec3) -> f32 {
    lv.cell_of(p)
        .map_or(0.0, |(x, z)| ground_at(lv, (x as f32, z as f32)).y)
}

fn vert(v: Vec3, n: Vec3, c: Color, lights: &[Light]) -> Vertex {
    let l = crate::render::lit(v, n, lights);
    crate::scenery::with_normal(
        Vertex::new(
            v.x,
            v.y,
            v.z,
            0.0,
            0.0,
            Color::new(c.r * l.x, c.g * l.y, c.b * l.z, 1.0),
        ),
        n,
    )
}

fn tone(c: Color, k: f32) -> Color {
    Color::new(c.r * k, c.g * k, c.b * k, c.a)
}

/// 매끈한 법선의 관(0177) — 세 마디씩 제 조각으로 나눈다: 조각마다 가림 상자가 있어 아치 전체가 아니라 가리는 마디만 옅어진다.
fn tube(out: &mut Vec<Bit>, lv: &Level, pts: &[(Vec3, f32)], col: Color, lights: &[Light]) {
    const SIDES: usize = 10;
    let n = pts.len();
    let ring = |i: usize| -> Vec<(Vec3, Vec3)> {
        let fwd = (pts[(i + 1).min(n - 1)].0 - pts[i.saturating_sub(1)].0).normalize_or(Vec3::Y);
        let side = if fwd.y.abs() > 0.92 { Vec3::X } else { Vec3::Y }
            .cross(fwd)
            .normalize_or(Vec3::X);
        let up = fwd.cross(side);
        (0..=SIDES)
            .map(|j| {
                let a = j as f32 / SIDES as f32 * std::f32::consts::TAU;
                let d = side * a.cos_d() + up * a.sin_d();
                // 껍질의 골 넷.
                let groove = 1.0 - 0.1 * (a * 4.0 + i as f32 * 0.35).cos_d().max(0.0);
                (pts[i].0 + d * pts[i].1 * groove, d)
            })
            .collect()
    };
    let mut from = 0;
    while from + 1 < n {
        let to = (from + 3).min(n - 1);
        let mut p = Piece::empty();
        for i in from..=to {
            for (j, (v, d)) in ring(i).into_iter().enumerate() {
                let k = 0.86 + 0.22 * h(i as u32 / 2, j as u32 % SIDES as u32);
                p.verts.push(vert(v, d, tone(col, k), lights));
            }
        }
        let row = (SIDES + 1) as u16;
        for i in 0..(to - from) as u16 {
            for j in 0..SIDES as u16 {
                let (a0, a1) = (i * row + j, i * row + j + 1);
                let (b0, b1) = (a0 + row, a1 + row);
                p.idx.extend_from_slice(&[a0, b1, b0, a0, a1, b1]);
            }
        }
        out.push(bit(Some(lv), p));
        from = to;
    }
}

/// 드리운 잔뿌리와 잎: 머리 위로만(걷는 칸에서는 `CLEAR_M`에서 멈춘다). 끝이 바람에 흔들린다.
fn hang(
    out: &mut Vec<Bit>,
    lv: &Level,
    pts: &[(Vec3, f32)],
    seed: u32,
    live: f32,
    lights: &[Light],
) {
    let mut p = Piece::empty();
    for (i, (c, r)) in pts.iter().enumerate().skip(3) {
        if i + 3 >= pts.len() || h(seed, 60 + i as u32) > 0.7 {
            continue;
        }
        let top = *c - Vec3::Y * *r * 0.8;
        let room = top.y - (feet_y(lv, top) + CLEAR_M);
        let len = room.min(0.7 + 1.6 * h(seed, 80 + i as u32));
        if len < 0.35 {
            continue;
        }
        // 가는 잔뿌리: 서로 엇갈린 얇은 판 둘 — 끝으로 갈수록 가늘다.
        for ax in [Vec3::X, Vec3::Z] {
            let base = p.verts.len() as u16;
            let n = ax.cross(Vec3::Y);
            for (y, w, s) in [(0.0, 0.05, 0.0), (0.55, 0.035, 0.25), (1.0, 0.008, 0.55)] {
                for sgn in [-1.0, 1.0] {
                    let v = top - Vec3::Y * len * y + ax * w * sgn;
                    let mut q = vert(v, n, tone(crate::flora::ROOT, 1.15), lights);
                    crate::scenery::sway(&mut q, s);
                    p.verts.push(q);
                }
            }
            for k in [0u16, 2] {
                let q = base + k;
                p.idx.extend_from_slice(&[q, q + 1, q + 3, q, q + 3, q + 2]);
                p.idx.extend_from_slice(&[q, q + 3, q + 1, q, q + 2, q + 3]);
            }
        }
    }
    if !p.verts.is_empty() {
        out.push(Bit {
            thin: true,
            ..bit(None, p)
        });
    }
    let mut p = Piece::empty();
    // 등에 얹힌 이끼 · 잎 무더기 몇.
    for k in 0..3u32 {
        let i = 4 + ((pts.len() - 8) as f32 * (k as f32 + h(seed, 90 + k)) / 3.0) as usize;
        let (c, r) = pts[i.min(pts.len() - 1)];
        let s = r * (0.9 + 0.5 * h(seed, 94 + k));
        crate::flora::leaves(
            &mut p,
            c + Vec3::Y * r * 0.9,
            vec3(s * 1.3, s * 0.6, s * 1.3),
            seed + k,
            live,
            lights,
        );
    }
    out.push(bit(None, p));
}

/// 고목의 잎: 줄기 끝에 큰 무더기 여럿 — 무더기마다 제 조각(가리는 것만 옅어진다).
fn crown(out: &mut Vec<Bit>, top: Vec3, seed: u32, r: f32, live: f32, lights: &[Light]) {
    for k in 0..6u32 {
        let a = (k as f32 + h(seed, 20 + k) * 0.6) / 5.0 * std::f32::consts::TAU;
        let (d, up) = if k == 5 { (0.0, 1.3) } else { (1.0, 0.0) };
        let s = 1.5 + 0.9 * h(seed, 30 + k) + r;
        let c = top + vec3(a.cos_d(), 0.0, a.sin_d()) * d * 1.9 + Vec3::Y * (up + h(seed, 40 + k));
        let mut p = Piece::empty();
        crate::flora::leaves(&mut p, c, vec3(s, s * 0.7, s), seed + 11 * k, live, lights);
        out.push(bit(None, p));
    }
}

/// 돌 상자 하나(가로 축 `ax`를 따라 놓인다).
fn stone_block(p: &mut Piece, c: Vec3, ax: [Vec3; 3], half: Vec3, col: Color, lights: &[Light]) {
    for (i, s) in [
        (0usize, 1.0f32),
        (0, -1.0),
        (1, 1.0),
        (1, -1.0),
        (2, 1.0),
        (2, -1.0),
    ] {
        let hv = half.to_array();
        let n = ax[i] * s;
        let (u, v) = (ax[(i + 1) % 3], ax[(i + 2) % 3]);
        let (hu, hw) = (hv[(i + 1) % 3], hv[(i + 2) % 3]);
        let o = c + n * hv[i];
        let base = p.verts.len() as u16;
        for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            p.verts
                .push(vert(o + u * hu * a + v * hw * b, n, col, lights));
        }
        let q = if s > 0.0 {
            [0u16, 1, 2, 0, 2, 3]
        } else {
            [0, 2, 1, 0, 3, 2]
        };
        p.idx.extend(q.iter().map(|k| base + k));
    }
}

/// 아치의 기둥: 켜마다 조금씩 비낀 돌. 켜의 꼭대기가 `CLEAR_M` 아래면 발치다.
fn pier(
    lv: &Level,
    at: Spot,
    top: f32,
    r: f32,
    seed: u32,
    col: Color,
    lights: &[Light],
) -> Vec<Bit> {
    let mut out = Vec::new();
    let foot = ground_at(lv, at);
    let rows = ((top - foot.y + 0.6) / 0.7).ceil().max(1.0) as u32;
    let step = (top - foot.y + 0.6) / rows as f32;
    for i in 0..rows {
        let y = foot.y - 0.6 + step * (i as f32 + 0.5);
        let k = 1.12 - 0.12 * h(seed, 100 + i);
        let off = vec3(h(seed, 130 + i) - 0.5, 0.0, h(seed, 160 + i) - 0.5) * 0.14;
        let mut p = Piece::empty();
        let half = vec3(r * k, step * 0.485, r * k);
        let shade = 0.82 + 0.3 * h(seed, 190 + i);
        stone_block(
            &mut p,
            vec3(foot.x, y, foot.z) + off,
            [Vec3::X, Vec3::Y, Vec3::Z],
            half,
            tone(col, shade),
            lights,
        );
        let mut b = bit(None, p);
        b.low = is_low(lv, foot, y + step * 0.5);
        out.push(b);
    }
    out
}

/// 홍예의 돌들: 등뼈를 따라 쐐기 하나씩 — 꼭대기 곁의 몇은 빠졌다(무너진 아치).
fn voussoirs(
    out: &mut Vec<Bit>,
    pts: &[(Vec3, f32)],
    r: f32,
    seed: u32,
    col: Color,
    lights: &[Light],
) {
    let gap = pts.len() / 2 + 2;
    for i in 0..pts.len() - 1 {
        if i == gap || i == gap + 1 {
            continue;
        }
        let (a, b) = (pts[i].0, pts[i + 1].0);
        let fwd = (b - a).normalize_or(Vec3::Y);
        let flat = (pts[pts.len() - 1].0 - pts[0].0).normalize_or(Vec3::X);
        let thick = Vec3::Y.cross(flat).normalize_or(Vec3::Z);
        let up = fwd.cross(thick);
        let mut p = Piece::empty();
        let k = 0.92 + 0.16 * h(seed, 220 + i as u32);
        stone_block(
            &mut p,
            (a + b) * 0.5,
            [fwd, up, thick],
            vec3(a.distance(b) * 0.5 * 0.96, r * 0.62 * k, r * 0.9 * k),
            tone(col, 0.82 + 0.3 * h(seed, 250 + i as u32)),
            lights,
        );
        out.push(bit(None, p));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stage::{StageRun, STAGES};

    /// 시점의 몫: 숄더뷰에서는 또렷하고 쿼터뷰에서는 자취만, 발치는 두 시점에 다 또렷하다. 방랑자를 가리면 어느 시점이든 옅다.
    #[test]
    fn overhead_things_stand_in_the_shoulder_view_and_ghost_in_the_quarter_view() {
        assert_eq!(want(0.0, QUARTER_GHOST, false, 0.08), 1.0);
        assert!((want(1.0, QUARTER_GHOST, false, 0.08) - QUARTER_GHOST).abs() < 1e-6);
        assert_eq!(want(1.0, 1.0, false, 0.08), 1.0, "the foot stays");
        assert_eq!(want(0.0, QUARTER_GHOST, true, 0.08), 0.08);
        assert_eq!(want(0.0, 1.0, true, 0.08), 0.08);
        let mid = want(0.5, QUARTER_GHOST, false, 0.08);
        assert!(mid > QUARTER_GHOST && mid < 1.0, "in between while turning");
    }

    /// 시점의 몫은 내려다보는 각에서 온다: 두 시점의 기본 리그와 성소에 드는 장면의 자리.
    #[test]
    fn the_share_follows_how_steeply_the_camera_looks_down() {
        let t = crate::tuning::Tuning::default();
        let p = Vec3::ZERO;
        let mut cam = crate::camera::Camera::new(p, &t);
        let mut share = |zoom: i32| {
            cam.step_zoom(zoom, p);
            for _ in 0..240 {
                cam.update(1.0 / 60.0, &t, p, None, &[]);
            }
            cam.present(1.0);
            (cam.mode, quarter_share(cam.view.pos, cam.view.look))
        };
        use crate::camera::Mode;
        assert_eq!(share(-1), (Mode::Quarter, 1.0), "far");
        assert_eq!(share(1), (Mode::Quarter, 1.0), "home");
        assert_eq!(share(1), (Mode::Quarter, 1.0), "near");
        assert_eq!(share(1), (Mode::Free, 0.0), "shoulder view");
        let scene = crate::arrive::Arrive::default().eye(Vec3::ZERO, vec3(0.0, 0.0, -40.0));
        assert_eq!(quarter_share(scene.0, scene.1), 0.0, "the arrival scene");
    }

    /// 부딪힘 상자가 없으니 걷는 칸을 막지 않는다: 걷는 칸 위의 살은 모두 `CLEAR_M` 넘게 떠 있고, 발치는 걷지 못하는 칸에만 선다.
    #[test]
    fn overhead_things_never_touch_the_walk() {
        let mut seen = 0;
        let mut low = Vec::new();
        for def in STAGES {
            let (run, _) = StageRun::start(def);
            let g = run.level.ground();
            for (i, o) in def.over.iter().enumerate() {
                seen += 1;
                let mut worst = (f32::MAX, (0, 0));
                for b in bake(&run.level, &[*o], 0.5, GRAY, &[]) {
                    for v in &b.piece.verts {
                        let p = v.position;
                        let Some((x, z)) = run.level.cell_of(p) else {
                            continue;
                        };
                        if run.level.walkable(x, z) {
                            let up = p.y - g.height(p);
                            if up < worst.0 {
                                worst = (up, (x, z));
                            }
                        }
                    }
                }
                if worst.0 < CLEAR_M - 0.05 {
                    low.push(format!(
                        "{} over #{i} hangs {:.2} m over the walk at {:?}",
                        def.find_prefix, worst.0, worst.1
                    ));
                }
            }
        }
        assert!(low.is_empty(), "{}", low.join("\n"));
        assert!(seen >= 4, "{seen}");
    }
}
