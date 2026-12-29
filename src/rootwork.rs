//! 뿌리로 짠 것(0400 — 뿌리의 안쪽): 돌 대신 뿌리 다발로 선 벽과, 뿌리줄(`stage::ROOT_GLYPH`)을 따라 누운 뿌리 가닥.
//! 둘 다 굽는 그림이다 — 벽의 부딪힘은 칸의 상자, 뿌리줄의 규칙은 `world::roots` 그대로.
use macroquad::prelude::*;

use crate::det::Det;
use crate::ground::Ground;
use crate::render::lit;
use crate::scenery::{contact_share, with_normal, Piece};
use crate::stage::{Level, Light, CELL};

/// 벽 뿌리 가닥 사이(m). 칸을 넘어 이어지게 월드 좌표에 놓는다(칸의 경계가 줄로 서지 않는다 — 0327의 규칙).
const STEM_GAP: f32 = 1.0 / 3.0;
/// 가닥의 반폭 · 밑의 면에서 나온 깊이(m, 가장 가는 것 ~ 가장 굵은 것).
const STEM_HALF: (f32, f32) = (0.12, 0.29);
const STEM_OUT: (f32, f32) = (0.08, 0.3);
/// 북쪽 · 서쪽을 보는 면(방의 남쪽 · 동쪽 벽)의 가닥이 나오는 몫: 쿼터뷰에서는 이 면이 등을 보이고, 나온 만큼 벽에 붙은 적을 가린다.
const STEM_BACK: f32 = 0.5;
/// 세로 마디의 길이(m — 흔들림의 물결 5.5m를 넷으로 나누면 곧은 마디가 보이지 않는다)와 좌우로 흔들리는 폭(m).
const STEM_ROW: f32 = 1.5;
const STEM_WANDER: f32 = 0.13;
/// 가닥마다의 밝기 차(±). 가닥 사이의 골은 밑의 면(어둡다)이 맡는다.
const STEM_TONE: f32 = 0.13;
/// 밑동이 벌어진 몫의 끝 · 꼭대기로 드는 몫의 시작(가닥 길이의 몫).
const STEM_FOOT: f32 = 0.14;
const STEM_CROWN: f32 = 0.84;
/// 꼭대기에서 어두워지는 몫 — 쿼터뷰에서 카메라 쪽 벽의 윗변이 그 뒤의 싸움보다 밝지 않게.
const STEM_CROWN_DARK: f32 = 0.45;

fn h(a: i32, b: i32, k: u32) -> f32 {
    let mut x = (a as u32).wrapping_mul(0x9E37_79B1)
        ^ (b as u32).wrapping_mul(0x85EB_CA77)
        ^ k.wrapping_mul(0xC2B2_AE3D);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 13;
    (x & 0xffff) as f32 / 65535.0
}

fn mix(r: (f32, f32), t: f32) -> f32 {
    r.0 + (r.1 - r.0) * t
}

/// 칸 하나의 면(`u0..u1`)에 밑동이 드는 가닥들의 번호 — 이웃 칸과 겹치지도 빠지지도 않는다.
pub(crate) fn stems(u0: f32, u1: f32) -> std::ops::Range<i32> {
    ((u0 / STEM_GAP).ceil() as i32)..((u1 / STEM_GAP).ceil() as i32)
}

/// 벽 칸의 옆면 하나(`dir`: +z · −z · +x · −x)에 뿌리 가닥을 세운다 — `lo`에서 올라 꼭대기 바로 밑에서 벽 속으로 든다.
/// 꼭대기를 넘지 않는다: 벽의 윤곽이 칸의 상자(가림 판정이 보는 것) 그대로라야 쿼터뷰에서 뒤의 적 · 예고를 더 가리지 않는다.
/// `contact` = (땅의 높이, 땅의 빛) — 발치가 그 빛으로 스민다(0328).
#[allow(clippy::too_many_arguments)]
pub(crate) fn wall(
    p: &mut Piece,
    min: Vec3,
    max: Vec3,
    dir: usize,
    lo: f32,
    col: Color,
    contact: Option<(f32, Color)>,
    lights: &[Light],
) {
    let n = [Vec3::Z, Vec3::NEG_Z, Vec3::X, Vec3::NEG_X][dir];
    let along_x = dir < 2;
    let along = if along_x { Vec3::X } else { Vec3::Z };
    let (u0, u1) = if along_x {
        (min.x, max.x)
    } else {
        (min.z, max.z)
    };
    let at = [max.z, min.z, max.x, min.x][dir];
    let plane = at.round() as i32 * 4 + dir as i32;
    let point = |u: f32, y: f32, out: f32| -> Vec3 {
        if along_x {
            vec3(u, y, at + n.z * out)
        } else {
            vec3(at + n.x * out, y, u)
        }
    };
    let (lo, top) = (lo.max(min.y), max.y);
    if top - lo < 0.2 {
        return;
    }
    // 마디: 벌어진 밑동 · 몸(`STEM_ROW`마다) · 꼭대기로 드는 끝. 낮은 턱은 밑과 끝만.
    let tall = top - lo;
    let ts: Vec<f32> = if tall < STEM_ROW {
        vec![0.0, STEM_CROWN, 1.0]
    } else {
        let n = ((STEM_CROWN - STEM_FOOT) * tall / STEM_ROW).ceil() as usize;
        let body = (0..=n).map(|k| STEM_FOOT + (STEM_CROWN - STEM_FOOT) * k as f32 / n as f32);
        std::iter::once(0.0).chain(body).chain([1.0]).collect()
    };
    let back = if n.x + n.z < 0.0 { STEM_BACK } else { 1.0 };
    for i in stems(u0, u1) {
        let fat = h(i, plane, 1);
        let (half, out) = (
            mix(STEM_HALF, fat),
            mix(STEM_OUT, h(i, plane, 2) * 0.6 + fat * 0.4) * back,
        );
        let phase = h(i, plane, 3) * std::f32::consts::TAU;
        let tone = 1.0 + STEM_TONE * 2.0 * (h(i, plane, 4) - 0.5);
        // 가닥마다 닿는 높이가 다르다 — 윗변이 자로 그은 줄이 되지 않게.
        let tip = top - 0.3 * h(i, plane, 5).min(tall * 0.3);
        let base = p.verts.len() as u16;
        for &t in &ts {
            let y = lo + (tip - lo) * t;
            let u = i as f32 * STEM_GAP + (y * 1.15 + phase).sin_d() * STEM_WANDER;
            // 밑동이 벌어지고 위로 갈수록 가늘어지다가, 끝은 벽 속으로 든다.
            let k = 1.0 + 0.45 * (1.0 - t).powi(4) - 0.18 * t;
            let crown = ((t - STEM_CROWN) / (1.0 - STEM_CROWN)).max(0.0);
            let o = out * k * (1.0 - 0.3 * t) * (1.0 - crown);
            for (s, d) in [(-1.0f32, 0.0f32), (0.0, 1.0), (1.0, 0.0)] {
                let v = point(u + s * half * k, y, o * d);
                let nn = (n + along * s * 0.9).normalize();
                let shade = 0.62 + 0.38 * ((y - min.y) / (top - min.y).max(1e-3)).clamp(0.0, 1.0);
                // 가닥의 옆구리(골)는 어둡고 등은 밝다.
                let l = lit(v, nn, lights)
                    * (tone * shade * (0.5 + 0.5 * d) * (1.0 - STEM_CROWN_DARK * crown));
                let (mut r, mut g, mut b) = (col.r, col.g, col.b);
                if let Some((gy, ground)) = contact {
                    let t = contact_share(y - gy);
                    r += (ground.r - r) * t;
                    g += (ground.g - g) * t;
                    b += (ground.b - b) * t;
                }
                p.verts.push(with_normal(
                    Vertex::new(
                        v.x,
                        v.y,
                        v.z,
                        0.0,
                        0.0,
                        Color::new(r * l.x, g * l.y, b * l.z, 1.0),
                    ),
                    nn,
                ));
            }
        }
        for r in 0..(ts.len() - 1) as u16 {
            for c in 0..2u16 {
                let a = base + r * 3 + c;
                p.idx.extend_from_slice(&[a, a + 1, a + 4, a, a + 4, a + 3]);
            }
        }
    }
}

/// 뿌리줄 하나에 눕는 가닥 수 · 가장 굵은 반지름(m).
const LINE_STRANDS: usize = 6;
const LINE_R: f32 = 0.17;
/// 가닥의 빛(침식의 보라 — `flora::ROOT`보다 밝다: 어두운 바닥이 아니라 밝은 바닥 위에 눕는다).
const LINE: Color = Color::new(0.36, 0.26, 0.47, 1.0);

/// 뿌리줄(0386)을 따라 누운 가닥들: 마디에서 굵게 모이고 꼬리로 갈수록 가늘게 갈라진다 — 모양이 끄는 쪽(마디)을 말한다.
pub(crate) fn lines(lv: &Level, gnd: &Ground, lights: &[Light]) -> Vec<Piece> {
    let roots: Vec<Vec3> = lv.marks_of(crate::stage::ROOT_GLYPH).collect();
    let knots: Vec<Vec3> = lv.marks_of(crate::stage::KNOT_GLYPH).collect();
    crate::stage::root_strips(&roots, &knots)
        .into_iter()
        .enumerate()
        .map(|(k, (tail, knot, half))| line(k as i32, tail, knot, half, gnd, lights))
        .collect()
}

fn line(seed: i32, tail: Vec3, knot: Vec3, half: f32, gnd: &Ground, lights: &[Light]) -> Piece {
    let mut p = Piece::empty();
    let whole = vec2(knot.x - tail.x, knot.z - tail.z).length().max(0.1);
    let dir = vec3(knot.x - tail.x, 0.0, knot.z - tail.z) / whole;
    // 마디의 원판(닳음 · 테두리의 빛, `telegraph::roots`)은 덮지 않는다 — 그 가장자리에서 땅으로 든다.
    let len = (whole - crate::tuning::ROOT_KNOT_R).max(0.1);
    let side = vec3(-dir.z, 0.0, dir.x);
    let n = (len / (CELL * 0.5)).ceil() as usize;
    for s in 0..LINE_STRANDS {
        let lane = (s as f32 + 0.5) / LINE_STRANDS as f32 * 2.0 - 1.0;
        let phase = h(seed, s as i32, 11) * std::f32::consts::TAU;
        // 가닥마다 꼬리가 제 자리에서 끝난다(자로 자른 듯하지 않게).
        let from = 0.12 * h(seed, s as i32, 12);
        let r0 = LINE_R * (0.6 + 0.4 * h(seed, s as i32, 13));
        let tone = 0.85 + 0.3 * h(seed, s as i32, 14);
        let pts: Vec<(Vec3, f32)> = (0..=n)
            .map(|i| {
                let t = from + (1.0 - from) * i as f32 / n as f32;
                // 마디 쪽에서 모인다.
                let gather = 1.0 - 0.72 * t.powi(3);
                let wave = (t * len * 0.75 + phase).sin_d() * 0.24 * gather;
                let q = tail + dir * (len * t) + side * ((lane * 0.86 * half) * gather + wave);
                let y = gnd.height(q);
                (vec3(q.x, y, q.z), r0 * (0.28 + 0.72 * t))
            })
            .collect();
        let base = p.verts.len() as u16;
        for (c, r) in &pts {
            // 반쯤 묻힌 둥근 등: 옆구리 둘과 등 하나.
            for (a, up) in [(-1.0f32, 0.0f32), (0.0, 1.0), (1.0, 0.0)] {
                let v = *c + side * (a * r) + Vec3::Y * (0.01 + up * r * 0.55);
                let nn = (side * a + Vec3::Y * (0.45 + up)).normalize();
                let l = lit(v, nn, lights) * (tone * (0.6 + 0.5 * up));
                p.verts.push(with_normal(
                    Vertex::new(
                        v.x,
                        v.y,
                        v.z,
                        0.0,
                        0.0,
                        Color::new(LINE.r * l.x, LINE.g * l.y, LINE.b * l.z, 1.0),
                    ),
                    nn,
                ));
            }
        }
        for i in 0..(pts.len() - 1) as u16 {
            for c in 0..2u16 {
                let a = base + i * 3 + c;
                p.idx.extend_from_slice(&[a, a + 4, a + 1, a, a + 3, a + 4]);
            }
        }
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 가닥은 칸을 넘어 이어진다: 이웃한 두 칸의 번호는 겹치지 않고, 합치면 두 칸을 한 번에 센 것과 같다.
    #[test]
    fn stems_run_across_cell_borders() {
        for k in -6..6 {
            let (a, m, b) = (k as f32 * 2.0, k as f32 * 2.0 + 2.0, k as f32 * 2.0 + 4.0);
            let both: Vec<i32> = stems(a, m).chain(stems(m, b)).collect();
            assert_eq!(both, stems(a, b).collect::<Vec<_>>());
            assert_eq!(stems(a, m).len(), 6);
        }
    }

    /// 벽의 가닥은 벽에 붙어 있다: 부딪힘 상자 밖으로는 `STEM_OUT`(밑동이 벌어진 만큼)까지만 나온다 — 걷는 칸을 막는 듯 보이지 않게.
    #[test]
    fn wall_roots_stay_close_to_the_wall() {
        let (min, max) = (vec3(-1.0, 0.0, -1.0), vec3(1.0, 3.4, 1.0));
        for dir in 0..4 {
            let mut p = Piece::empty();
            wall(&mut p, min, max, dir, 0.0, GRAY, None, &[]);
            assert!(p.verts.len() > 80, "{}", p.verts.len());
            assert!(p.idx.len() < 600, "{}", p.idx.len());
            let n = [Vec3::Z, Vec3::NEG_Z, Vec3::X, Vec3::NEG_X][dir];
            // 방의 남쪽 · 동쪽 벽(북쪽 · 서쪽을 보는 면)은 반만 나온다 — 쿼터뷰에서 벽에 붙은 적을 덜 가린다.
            let reach = STEM_OUT.1 * 1.5 * if dir % 2 == 1 { STEM_BACK } else { 1.0 };
            for v in &p.verts {
                assert!(
                    v.position.dot(n) - 1.0 < reach,
                    "{:?}",
                    v.position
                );
                assert!(v.position.y < max.y + 1e-3, "{}", v.position.y);
            }
        }
    }

    /// 뿌리줄의 가닥은 줄의 폭 안에 눕고(줄 밖의 바닥은 안전하다고 읽힌다), 마디 쪽으로 모이며 굵어진다. 발에 걸려 보일 만큼 솟지 않는다.
    #[test]
    fn strands_lie_inside_the_line_and_gather_at_the_knot() {
        let (run, _) = crate::stage::StageRun::start(crate::stage::STAGES[5]);
        let lv = &run.level;
        let gnd = lv.ground();
        let roots: Vec<Vec3> = lv.marks_of(crate::stage::ROOT_GLYPH).collect();
        let knots: Vec<Vec3> = lv.marks_of(crate::stage::KNOT_GLYPH).collect();
        let strips = crate::stage::root_strips(&roots, &knots);
        let pieces = lines(lv, &gnd, &[]);
        assert!(pieces.len() == strips.len() && pieces.len() >= 8);
        for (p, (tail, knot, half)) in pieces.iter().zip(strips) {
            let dir = vec3(knot.x - tail.x, 0.0, knot.z - tail.z).normalize();
            let side = vec3(-dir.z, 0.0, dir.x);
            let len = vec2(knot.x - tail.x, knot.z - tail.z).length();
            let (mut at_tail, mut at_knot) = (0.0f32, 0.0f32);
            for v in &p.verts {
                let d = v.position - tail;
                let off = d.dot(side).abs();
                assert!(off <= half + 0.05, "{off} outside {half}");
                assert!(v.position.y - gnd.height(v.position) < 0.16);
                if d.dot(dir) < len * 0.2 {
                    at_tail = at_tail.max(off);
                }
                if d.dot(dir) > (len - crate::tuning::ROOT_KNOT_R) * 0.97 {
                    at_knot = at_knot.max(off);
                }
                let k = vec2(v.position.x - knot.x, v.position.z - knot.z).length();
                assert!(k > crate::tuning::ROOT_KNOT_R - 0.02, "{k} covers the knot");
            }
            assert!(at_knot < at_tail * 0.6, "{at_knot} vs {at_tail}");
        }
    }
}
