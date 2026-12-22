//! 마른 우물과 우물지기의 양동이(0390 7절)의 그림: 우물의 돌 테 · 앞에 든 양동이(빈 것 · 흙 · 물) · 2단계에 몸을 붙잡은 뿌리. 월드를
//! 읽기만 한다. 회색 상자 — 몸은 0390 9절 7에서.
use super::*;
use crate::enemy::{Chore, Pail};
use crate::tuning::{WELL_R, WELL_WALL_H};

const STONE: Color = Color::new(0.46, 0.43, 0.38, 1.0);
const DARK: Color = Color::new(0.1, 0.09, 0.09, 1.0);
const PAIL: Color = Color::new(0.5, 0.42, 0.3, 1.0);
const EARTH: Color = Color::new(0.58, 0.52, 0.42, 1.0);
const WATER: Color = Color::new(0.42, 0.72, 0.8, 1.0);
const ROOT: Color = Color::new(0.4, 0.37, 0.31, 1.0);
/// 우물 테의 돌 수 · 몸을 붙잡은 뿌리의 마디 수.
const STONES: usize = 10;
const JOINTS: usize = 7;

pub(super) fn well(w: &World, echo: Option<f32>) {
    let Some(at) = w.well else { return };
    for k in 0..STONES {
        let (s, c) = (k as f32 / STONES as f32 * std::f32::consts::TAU).sin_cos_d();
        // 돌마다 조금씩 다른 높이.
        let h = WELL_WALL_H * (0.85 + 0.15 * ((k * 7) % 5) as f32 * 0.25);
        let foot = at + vec3(s, 0.0, c) * (WELL_R - 0.25);
        shaded_box(foot + Vec3::Y * h * 0.5, vec3(0.62, h, 0.62), STONE, 0.6);
    }
    shaded_box(
        at + Vec3::Y * 0.12,
        vec3(WELL_R * 1.3, 0.04, WELL_R * 1.3),
        DARK,
        0.2,
    );
    if let Some(t) = echo {
        bottom(at, t);
    }
    for en in &w.enemies {
        let Some(b) = en.bucket.as_ref().filter(|_| en.alive()) else {
            continue;
        };
        // 양동이: 앞에 든다 — 숙이면 바닥까지 내린다. 물을 들면 물빛이 넘실거린다(빛깔 말고 아래로 처진 것으로도).
        let low: f32 = match b.chore {
            Chore::Bend { .. } => 0.35,
            Chore::None | Chore::Go | Chore::Pulled | Chore::Brace(_) => 1.15,
        } - if b.pail == Pail::Water { 0.35 } else { 0.0 };
        let hand = en.pos + en.facing_dir() * (en.radius + 0.25) + Vec3::Y * low.max(0.3);
        shaded_box(hand, vec3(0.6, 0.6, 0.6), PAIL, 0.6);
        let top = match b.pail {
            Pail::Empty => DARK,
            Pail::Earth => EARTH,
            Pail::Water => WATER,
        };
        shaded_box(hand + Vec3::Y * 0.31, vec3(0.5, 0.06, 0.5), top, 0.3);
        // 2단계: 우물에서 허리까지 이어진 뿌리 — 끌려가 버티는 동안은 팽팽하고, 아니면 처진다.
        if en.roused && !en.rising() {
            let taut = matches!(b.chore, Chore::Pulled | Chore::Brace(_));
            let (from, to) = (at + Vec3::Y * WELL_WALL_H, en.pos + Vec3::Y * 1.2);
            for k in 0..=JOINTS {
                let f = k as f32 / JOINTS as f32;
                let sag = if taut { 0.0 } else { 4.0 * f * (1.0 - f) * 0.8 };
                let p = from.lerp(to, f) - Vec3::Y * sag;
                shaded_box(p, Vec3::splat(0.34 - 0.12 * f), ROOT, 0.6);
            }
        }
    }
}

/// 우물 바닥(0390 7절 끝 — 마지막 핵을 거둔 순간): 물이 잠깐 고이고, 그 밑으로 실에 감긴 굵은 뿌리가 비친다. 이 지역에서 실이 보이는 것은
/// 여기 한 번뿐이다(0390 2절).
fn bottom(at: Vec3, t: f32) {
    const WOUND: Color = Color::new(0.52, 0.47, 0.38, 1.0);
    const THREAD: Color = Color::new(0.95, 0.93, 0.87, 1.0);
    let (water, root) = crate::core_echo::well(t);
    let lit = |c: Color| Color::new(c.r * root, c.g * root, c.b * root, 1.0);
    if root > 0.0 {
        // 비스듬히 가로지르는 굵은 뿌리 한 토막(여섯 모 — 돌려 겹친 상자 셋)과 그것을 감은 실(뿌리보다 조금 굵은 얇은 테).
        let rod = |mid: Vec3, long: f32, d: f32, col: Color, rot: Quat| {
            for k in 0..3 {
                let turn = rot * Quat::from_rotation_x(k as f32 * std::f32::consts::FRAC_PI_3);
                shaded_box_rot(mid, vec3(long, d, d * 0.577), col, 0.5, turn, mid);
            }
        };
        let rot = Quat::from_rotation_y(0.5);
        let mid = at + Vec3::Y * 0.14;
        let long = WELL_R * 1.6;
        rod(mid, long, 0.66, lit(WOUND), rot);
        for k in 0..7 {
            let x = (k as f32 / 6.0 - 0.5) * long * 0.9;
            let c = mid + rot * vec3(x, 0.0, 0.0);
            // 감긴 결 — 하나 걸러 반대로 살짝 기운다.
            let lean = if k % 2 == 0 { 0.2 } else { -0.16 };
            rod(
                c,
                0.05,
                0.73,
                lit(THREAD),
                rot * Quat::from_rotation_y(lean),
            );
        }
    }
    if water > 0.0 {
        let c = at + Vec3::Y * (0.16 + 0.42 * water);
        let col = with_a(WATER, 0.45 * water);
        draw_cube(c, vec3(WELL_R * 1.3, 0.02, WELL_R * 1.3), None, col);
    }
}
