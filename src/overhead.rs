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
    /// 멈춘 종(0400 — 울림이 머무는 곳): 위에서 내려온 굵은 삼베 종줄에 걸린 큰 종. `top` = 종의 입이 땅(벽 칸이면 벽 꼭대기)에서 뜬
    /// 높이 — 벽 위에 0으로 두면 내려앉은 종이다. `r` = 입의 반지름.
    Bell { at: Spot, top: f32, r: f32 },
    /// 종줄(0400): 벽 꼭대기 `a`에 걸려 `b` 위 `top`의 어둠으로 오르는 굵은 삼베 줄.
    Rope { a: Spot, b: Spot, top: f32, r: f32 },
    /// 갈비뼈(0400 — 뿌리의 안쪽): 두 벽에서 솟아 마주 휜 옅은 뿌리 둘. 가운데 `open`(0..1)의 몫은 비어 끝이 서로 닿지 않는다.
    Rib {
        a: Spot,
        b: Spot,
        top: f32,
        r: f32,
        open: f32,
    },
    /// 모이는 실(0401 — 빈 자리): 벽 꼭대기 `a`에서 떠나 문지기 자리의 하늘 `b` 위 `top`으로 곧게 가는 가는 가닥 셋. 어디서 올려다보아도
    /// 한 점으로 모인다 — 가는 쪽이 진짜다(0316 2). 끊는 실이 아니라 잿빛이고, 쿼터뷰에는 없다.
    Strand { a: Spot, b: Spot, top: f32, r: f32 },
    /// 내려온 뿌리 끝(0401 — 목마른 뿌리): 천장의 어둠에서 물길로 내려오다 멎은 마른 뿌리. 끝이 셋으로 갈라진다. `top` = 끝이 땅에서 뜬
    /// 높이, `r` = 어둠 속의 굵기.
    Reach { at: Spot, top: f32, r: f32 },
    /// 곧은 뿌리(0401 — 뿌리 아래): 벽 칸을 딛고 어둠까지 곧게 선 거대한 뿌리. `top` = 벽 꼭대기에서 잰 높이.
    Tap { at: Spot, top: f32, r: f32 },
}

/// 삼베의 빛(낮은 채도 — 불빛의 호박과 갈린다)과 종의 빛(푸른 녹이 앉은 청동).
pub const HEMP: Color = Color::new(0.46, 0.42, 0.345, 1.0);
const BELL: Color = Color::new(0.40, 0.42, 0.385, 1.0);
/// 종줄이 어둠에 드는 길이(m): 이만큼 오르면 거의 보이지 않는다 — 천장이 어디인지 모르게.
const ROPE_DARK: f32 = 9.0;
/// 모이는 실의 빛(빛깔 없는 옅은 잿빛)과 가닥 사이(m).
const STRAND: Color = Color::new(0.50, 0.49, 0.495, 1.0);
const STRAND_GAP: f32 = 0.55;
/// 내려온 뿌리 끝에서 천장의 어둠까지(m).
const REACH_UP: f32 = 10.0;
/// 곧은 뿌리의 밑동이 쿼터뷰에 남는 높이(m).
const TAP_STUMP: f32 = 1.4;
/// 갈비뼈의 발치가 쿼터뷰에도 또렷이 남는 높이(m — 선 벽의 꼭대기에서).
const RIB_STUMP: f32 = 2.2;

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
            Over::Root { a, b, .. }
            | Over::Arch { a, b, .. }
            | Over::Rope { a, b, .. }
            | Over::Rib { a, b, .. }
            | Over::Strand { a, b, .. } => ((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5),
            Over::Lean { foot, tip, .. } => ((foot.0 + tip.0) * 0.5, (foot.1 + tip.1) * 0.5),
            Over::Tree { at, .. }
            | Over::Tower { at, .. }
            | Over::Bell { at, .. }
            | Over::Reach { at, .. }
            | Over::Tap { at, .. } => at,
        }
    }

    /// 길 위에 걸쳐 있나(곧게 선 것은 아니다) — 시점을 바꿔 볼 만한 것.
    pub fn spans(&self) -> bool {
        match self {
            Over::Root { .. } | Over::Lean { .. } | Over::Arch { .. } | Over::Rib { .. } => true,
            Over::Tree { .. }
            | Over::Tower { .. }
            | Over::Bell { .. }
            | Over::Rope { .. }
            | Over::Strand { .. }
            | Over::Reach { .. }
            | Over::Tap { .. } => false,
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
        // 종의 등뼈: 입 → 머리 → 줄이 드는 어둠.
        Over::Bell { at, top, r } => {
            let mouth = ground_at(lv, at) + Vec3::Y * top;
            let crown = mouth + Vec3::Y * (r * BELL_TALL);
            vec![
                (mouth, r),
                (crown, r),
                (crown + Vec3::Y * (ROPE_DARK * 1.2), r),
            ]
        }
        Over::Rope { a, b, top, r } => {
            let pa = ground_at(lv, a);
            let pb = ground_at(lv, b) + Vec3::Y * top;
            (0..=N)
                .map(|i| {
                    let t = i as f32 / N as f32;
                    // 늘어진 줄: 벽 쪽이 눕고 위로 갈수록 선다.
                    let up = 0.35 * t + 0.65 * t * t;
                    let p = pa.lerp(pb, t);
                    (vec3(p.x, pa.y + 0.1 + (pb.y - pa.y) * up, p.z), r)
                })
                .collect()
        }
        Over::Strand { a, b, top, r } => {
            let pa = ground_at(lv, a) + Vec3::Y * 0.1;
            let pb = ground_at(lv, b) + Vec3::Y * top;
            (0..=N)
                .map(|i| {
                    let t = i as f32 / N as f32;
                    // 팽팽하다 — 아주 조금만 처진다. 걷는 칸 위로 곧 `CLEAR_M`을 넘게 처음에 조금 솟는다.
                    let sag = (t * std::f32::consts::PI).sin_d() * 0.6;
                    (pa.lerp(pb, t) + Vec3::Y * sag, r)
                })
                .collect()
        }
        Over::Reach { at, top, r } => {
            let tip = ground_at(lv, at) + Vec3::Y * top;
            (0..=N)
                .map(|i| {
                    let t = i as f32 / N as f32;
                    let wig = vec3(
                        (t * 6.0 + h(seed, 1) * 6.0).sin_d(),
                        0.0,
                        (t * 5.0 + h(seed, 2) * 6.0).sin_d(),
                    ) * (0.3 * (1.0 - t * 0.5));
                    (tip + Vec3::Y * REACH_UP * t + wig, r * (0.22 + 0.78 * t))
                })
                .collect()
        }
        Over::Tap { at, top, r } => {
            let pa = ground_at(lv, at);
            (0..=N)
                .map(|i| {
                    let t = i as f32 / N as f32;
                    // 밑동이 벌어지고, 위로는 거의 그대로다.
                    let k = 1.0 + 0.4 * (1.0 - t).powi(8) + 0.05 * (t * 21.0).sin_d();
                    (pa + Vec3::Y * top * t, r * k)
                })
                .collect()
        }
        Over::Rib { a, b, top, r, .. } => {
            let (pa, pb) = (ground_at(lv, a) - sink, ground_at(lv, b) - sink);
            let flat = (pb - pa).normalize_or(Vec3::X);
            let across = Vec3::Y.cross(flat).normalize_or(Vec3::Z);
            (0..=N * 2)
                .map(|i| {
                    let t = i as f32 / (N * 2) as f32;
                    let k = 2.0 * t - 1.0;
                    // 발치에서 곧게 솟았다가 안으로 휜다(타원의 위 반쪽).
                    let ang = std::f32::consts::PI * t;
                    let p = pa.lerp(pb, 0.5 - 0.5 * ang.cos_d());
                    let base = pa.y + (pb.y - pa.y) * t;
                    let wig = (t * 9.0 + h(seed, 1) * 6.0).sin_d() * 0.12;
                    (
                        vec3(p.x, base + 0.4 + top * ang.sin_d(), p.z) + across * wig,
                        r * (0.2 + 0.8 * k.abs().powf_d(1.4)),
                    )
                })
                .collect()
        }
    }
}

/// 관의 점들을 위로 갈수록 어둡게(처음 점의 높이에서 `span` m에 걸쳐) — 천장이 어디인지 모르게.
fn into_dark(bits: &mut [Bit], from: f32, span: f32, least: f32) {
    for b in bits {
        for v in &mut b.piece.verts {
            let k = (1.0 - (v.position.y - from) / span).clamp(least, 1.0);
            for c in &mut v.color[..3] {
                *c = (*c as f32 * k) as u8;
            }
        }
    }
}

/// 표의 줄들을 굽는다.
pub fn bake(
    lv: &Level,
    list: &[Over],
    live: f32,
    (stone, root): (Color, Color),
    lights: &[Light],
) -> Vec<Bit> {
    let mut out = Vec::new();
    for (i, o) in list.iter().enumerate() {
        let seed = 7919 * (i as u32 + 1);
        let pts = spine(lv, o, seed);
        match *o {
            Over::Root { .. } => {
                tube(&mut out, lv, &pts, root, lights);
                hang(&mut out, lv, &pts, seed, live, root, lights);
            }
            Over::Lean { .. } => {
                tube(&mut out, lv, &pts, crate::flora::TRUNK, lights);
                hang(&mut out, lv, &pts, seed, live, root, lights);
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
            Over::Bell { at, r, .. } => {
                let rests = lv
                    .cell_of(ground_at(lv, at))
                    .is_some_and(|(x, z)| !lv.walkable(x, z));
                let mut b = bit(None, bell(pts[0].0, r, seed, lights));
                // 벽 위에 내려앉은 종은 걷는 칸을 덮지 않는다 — 쿼터뷰에도 또렷이 남는다(이 지역의 얼굴).
                b.low = rests;
                out.push(b);
                let up: Vec<(Vec3, f32)> = (0..=6)
                    .map(|i| (pts[1].0.lerp(pts[2].0, i as f32 / 6.0), r * 0.09 + 0.05))
                    .collect();
                rope(&mut out, &up, lights);
            }
            Over::Rope { .. } => rope(&mut out, &pts, lights),
            Over::Strand { .. } => {
                let run = pts[pts.len() - 1].0 - pts[0].0;
                let side = Vec3::Y.cross(run).normalize_or(Vec3::X);
                for k in -1..=1 {
                    // 떠나는 쪽은 벌어져 있고 모이는 쪽은 하나다.
                    let line: Vec<_> = pts
                        .iter()
                        .enumerate()
                        .map(|(i, (p, r))| {
                            let t = i as f32 / (pts.len() - 1) as f32;
                            (*p + side * (k as f32 * STRAND_GAP * (1.0 - t)), *r)
                        })
                        .collect();
                    thread(&mut out, &line, lights);
                }
            }
            Over::Reach { r, .. } => {
                let from = out.len();
                let root = tone(root, REACH_PALE);
                tube(&mut out, lv, &pts, root, lights);
                // 갈라진 끝 셋 — 끝에서 조금 위에서 나와 밖으로 벌어지며 내려온다.
                for k in 0..3u32 {
                    let ang = (k as f32 + h(seed, 7 + k) * 0.6) / 3.0 * std::f32::consts::TAU;
                    let d = vec3(ang.cos_d(), 0.0, ang.sin_d());
                    let (up, long) = (pts[3].0, 0.7 + 0.5 * h(seed, 17 + k));
                    let fork: Vec<_> = (0..=3)
                        .map(|i| {
                            let t = i as f32 / 3.0;
                            let p = up + d * (long * t) - Vec3::Y * (1.5 * t * t);
                            (p, r * 0.26 * (1.0 - 0.8 * t))
                        })
                        .collect();
                    tube(&mut out, lv, &fork, root, lights);
                }
                into_dark(&mut out[from..], pts[0].0.y + 3.0, REACH_UP, 0.4);
            }
            Over::Tap { at, top, .. } => {
                let from = out.len();
                tube(&mut out, lv, &pts, tone(root, TAP_PALE), lights);
                let foot = ground_at(lv, at).y;
                for b in &mut out[from..] {
                    b.low = b.piece.aabb.is_some_and(|a| a.max.y < foot + TAP_STUMP);
                }
                into_dark(&mut out[from..], foot + 2.5, top - 2.5, 0.05);
            }
            Over::Rib { open, .. } => {
                let n = pts.len();
                let keep = |i: usize| (2.0 * i as f32 / (n - 1) as f32 - 1.0).abs() >= open;
                let from = out.len();
                let left: Vec<_> = pts[..n / 2 + 1]
                    .iter()
                    .enumerate()
                    .take_while(|(i, _)| keep(*i))
                    .map(|(_, p)| *p)
                    .collect();
                let right: Vec<_> = pts[n / 2..]
                    .iter()
                    .enumerate()
                    .skip_while(|(i, _)| !keep(n / 2 + *i))
                    .map(|(_, p)| *p)
                    .collect();
                tube(&mut out, lv, &left, tone(root, RIB_PALE), lights);
                tube(&mut out, lv, &right, tone(root, RIB_PALE), lights);
                // 벽 위에 선 밑동은 쿼터뷰에도 남는다 — 벽을 따라 선 이빨 같은 줄이 갈비뼈로 읽힌다.
                for b in &mut out[from..] {
                    if let Some(a) = b.piece.aabb {
                        let c = (a.min + a.max) * 0.5;
                        b.low |= lv.cell_of(c).is_some_and(|(x, z)| !lv.walkable(x, z))
                            && a.max.y < feet_y(lv, c) + RIB_STUMP;
                    }
                }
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

/// 종의 키(입 반지름의 몇 배)와 옆모습: (높이 몫, 반지름 몫) — 벌어진 입 · 곧은 허리 · 둥근 어깨.
const BELL_TALL: f32 = 1.75;
const BELL_SIDE: [(f32, f32); 9] = [
    (0.0, 1.0),
    (0.05, 1.02),
    (0.12, 0.93),
    (0.28, 0.77),
    (0.55, 0.66),
    (0.78, 0.6),
    (0.9, 0.48),
    (0.97, 0.26),
    (1.0, 0.0),
];
/// 갈비뼈는 그 지역의 벽 뿌리보다 이만큼 밝다(벽 앞에서 떠 보이게).
const RIB_PALE: f32 = 1.3;
/// 내려온 뿌리 끝의 밝은 몫(마른 재 빛).
const REACH_PALE: f32 = 1.4;
/// 곧은 뿌리는 그 지역의 벽 뿌리보다 이만큼 밝다(검은 하늘 앞의 옅은 기둥).
const TAP_PALE: f32 = 2.05;

/// 종 하나(입의 가운데 `m`, 반지름 `r`): 둥근 몸 + 입 위의 띠 둘 + 어두운 속. 조금 기울어 멈춰 있다.
fn bell(m: Vec3, r: f32, seed: u32, lights: &[Light]) -> Piece {
    const SIDES: usize = 18;
    let mut p = Piece::empty();
    let tall = r * BELL_TALL;
    let tilt = Quat::from_rotation_z((h(seed, 5) - 0.5) * 0.16)
        * Quat::from_rotation_x((h(seed, 6) - 0.5) * 0.16);
    let n = BELL_SIDE.len();
    for (i, (y, k)) in BELL_SIDE.iter().enumerate() {
        let (a, b) = (
            BELL_SIDE[i.saturating_sub(1)],
            BELL_SIDE[(i + 1).min(n - 1)],
        );
        // 옆모습의 기울기에서 법선.
        let (dy, dk) = ((b.0 - a.0) * tall, (b.1 - a.1) * r);
        // 입술과 허리의 띠는 밝고, 어깨로 갈수록 조금 어둡다.
        let band = if i == 1 || i == 3 { 1.3 } else { 1.0 - 0.2 * y };
        for j in 0..=SIDES {
            let ang = j as f32 / SIDES as f32 * std::f32::consts::TAU;
            let d = vec3(ang.cos_d(), 0.0, ang.sin_d());
            let nn = tilt * (d * dy - Vec3::Y * dk).normalize_or(Vec3::Y);
            let v = m + tilt * (d * (k * r) + Vec3::Y * (y * tall));
            p.verts.push(vert(v, nn, tone(BELL, band), lights));
        }
    }
    let row = (SIDES + 1) as u16;
    for i in 0..(n - 1) as u16 {
        for j in 0..SIDES as u16 {
            let (a0, b0) = (i * row + j, (i + 1) * row + j);
            p.idx
                .extend_from_slice(&[a0, b0 + 1, b0, a0, a0 + 1, b0 + 1]);
        }
    }
    // 속: 입에서 조금 들어간 어두운 뚜껑 — 밑에서 올려다보면 빈 종이다.
    let base = p.verts.len() as u16;
    p.verts.push(vert(
        m + tilt * Vec3::Y * (tall * 0.3),
        Vec3::NEG_Y,
        tone(BELL, 0.12),
        lights,
    ));
    for j in 0..=SIDES {
        let ang = j as f32 / SIDES as f32 * std::f32::consts::TAU;
        let v = m + tilt * vec3(ang.cos_d() * r * 0.97, 0.0, ang.sin_d() * r * 0.97);
        p.verts.push(vert(v, Vec3::NEG_Y, tone(BELL, 0.3), lights));
    }
    for j in 0..SIDES as u16 {
        p.idx.extend_from_slice(&[base, base + 1 + j, base + 2 + j]);
    }
    p
}

/// 꼰 종줄: 점을 따라 여섯 면의 관에 세 가닥의 빗금. 처음 점에서 `ROPE_DARK`만큼 오르면 어둠에 든다.
/// 서 있는 줄(`rope`)과 적이 쥔 줄(`render::actors`)이 같은 그림을 쓴다.
pub fn rope_mesh(pts: &[(Vec3, f32)], col: Color, lights: &[Light], fade: bool) -> Piece {
    const SIDES: usize = 6;
    let mut p = Piece::empty();
    let Some(&(first, r0)) = pts.first() else {
        return p;
    };
    // 빗금이 고르게 돌도록 줄을 같은 길이로 다시 나눈다.
    let step = (r0 * 1.5).max(0.12);
    let mut line: Vec<(Vec3, f32)> = Vec::new();
    for w in pts.windows(2) {
        let n = (w[0].0.distance(w[1].0) / step).ceil().max(1.0) as usize;
        for i in 0..n {
            let t = i as f32 / n as f32;
            line.push((w[0].0.lerp(w[1].0, t), w[0].1 + (w[1].1 - w[0].1) * t));
        }
    }
    line.extend(pts.last());
    let n = line.len();
    for i in 0..n - 1 {
        let (a, b) = (line[i], line[i + 1]);
        let fwd = (b.0 - a.0).normalize_or(Vec3::Y);
        let side = if fwd.y.abs() > 0.92 { Vec3::X } else { Vec3::Y }
            .cross(fwd)
            .normalize_or(Vec3::X);
        let up = fwd.cross(side);
        let dark = |y: f32| {
            if fade {
                (1.0 - (y - first.y) / ROPE_DARK).clamp(0.04, 1.0)
            } else {
                1.0
            }
        };
        for j in 0..SIDES {
            let base = p.verts.len() as u16;
            // 가닥 셋이 매끈하게 감겨 오른다(마디마다 반 면씩 튼다 — 줄 밖에서 보면 빗금) — 골은 어둡다.
            let k = [1.12, 0.86, 0.42][j % 3];
            for (c, jj, turn) in [(a, j, i), (a, j + 1, i), (b, j + 1, i + 1), (b, j, i + 1)] {
                let ang = (jj as f32 + turn as f32 * 0.5) / SIDES as f32 * std::f32::consts::TAU;
                let d = side * ang.cos_d() + up * ang.sin_d();
                p.verts
                    .push(vert(c.0 + d * c.1, d, tone(col, k * dark(c.0.y)), lights));
            }
            p.idx
                .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        }
    }
    p
}

/// 서 있는 종줄 — 3m쯤마다 제 조각으로(가리는 마디만 옅어진다).
fn rope(out: &mut Vec<Bit>, pts: &[(Vec3, f32)], lights: &[Light]) {
    let foot = pts.first().map_or(0.0, |p| p.0.y);
    let mut from = 0;
    while from + 1 < pts.len() {
        let to = (from + 2).min(pts.len() - 1);
        let mut p = rope_mesh(&pts[from..=to], HEMP, lights, false);
        // 어둠에 드는 몫은 조각마다가 아니라 줄 전체에서 잰다.
        for v in &mut p.verts {
            let k = (1.0 - (v.position.y - foot) / ROPE_DARK).clamp(0.04, 1.0);
            for c in &mut v.color[..3] {
                *c = (*c as f32 * k) as u8;
            }
        }
        out.push(bit(None, p));
        from = to;
    }
}

/// 가는 실 하나: 세모꼴의 관을 여섯 마디씩 — 쿼터뷰에는 자취도 없다(바닥에 그은 줄 · 끊는 실로 읽힌다).
fn thread(out: &mut Vec<Bit>, pts: &[(Vec3, f32)], lights: &[Light]) {
    let mut from = 0;
    while from + 1 < pts.len() {
        let to = (from + 6).min(pts.len() - 1);
        let mut p = Piece::empty();
        let fwd = (pts[to].0 - pts[from].0).normalize_or(Vec3::Z);
        let side = Vec3::Y.cross(fwd).normalize_or(Vec3::X);
        let up = fwd.cross(side);
        for (c, r) in &pts[from..=to] {
            for j in 0..3 {
                let a = (j as f32 / 3.0 + 0.25) * std::f32::consts::TAU;
                let d = side * a.cos_d() + up * a.sin_d();
                p.verts.push(vert(*c + d * *r, d, STRAND, lights));
            }
        }
        for i in 0..(to - from) as u16 {
            for j in 0..3u16 {
                let (a0, a1) = (i * 3 + j, i * 3 + (j + 1) % 3);
                let (b0, b1) = (a0 + 3, a1 + 3);
                p.idx.extend_from_slice(&[a0, b1, b0, a0, a1, b1]);
            }
        }
        out.push(Bit {
            thin: true,
            ..bit(None, p)
        });
        from = to;
    }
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
    root: Color,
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
                    let mut q = vert(v, n, tone(root, 1.15), lights);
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
                for b in bake(&run.level, &[*o], 0.5, (GRAY, GRAY), &[]) {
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

    /// 모이는 실(0401)은 문지기 자리의 하늘로 간다 — 올려다본 쪽이 진짜다(0316 2).
    #[test]
    fn strands_gather_over_the_gatekeeper() {
        let mut seen = 0;
        for def in STAGES {
            let (run, _) = StageRun::start(def);
            for o in def.over {
                if let Over::Strand { b, .. } = *o {
                    let seat = run.level.marks_of(def.boss.0).next().unwrap();
                    let at = ground_at(&run.level, b);
                    assert!(vec2(at.x - seat.x, at.z - seat.z).length() < 0.1);
                    seen += 1;
                }
            }
        }
        assert!(seen > 10, "{seen}");
    }

    /// 머리 위의 것은 가볍다: 한 지역의 것을 다 합쳐도 정점 4만 아래(지형 전체가 20만쯤).
    #[test]
    fn overhead_things_stay_light() {
        for def in STAGES {
            let (run, _) = StageRun::start(def);
            let n: usize = bake(&run.level, def.over, 0.5, (GRAY, GRAY), &[])
                .iter()
                .map(|b| b.piece.verts.len())
                .sum();
            assert!(n < 40_000, "{}: {n}", def.find_prefix);
        }
    }
}
