//! 물을 따라 보는 눈길(0390 8절 — 몸의 반응): 이 판에 처음 물이 흐를 때 방랑자가 물머리가 가는 쪽을 고개로 따라 본다. 그림만이고
//! 규칙은 없다 — 움직이거나 누르면 그친다. 언제는 스테이지가(`StageRun::take_watch`), 시계는 앱이(`App::watch`), 여기는 순수한 셈만:
//! 고개가 도는 각(보는 쪽에서 — 목이 돌 만큼만)과 시작 · 끝의 몫. 뼈에 나누는 것은 렌더(`render/actors.rs`).
use crate::det::Det;
use macroquad::prelude::*;

/// 따라 보는 길이(초) — 물이 틈에 닿는 1 ~ 1.3초를 다 보고 잠깐 더 머문다.
pub const WATCH: f32 = 2.2;
/// 고개를 돌리는 · 되돌리는 초.
const TURN_IN: f32 = 0.3;
const TURN_OUT: f32 = 0.45;
/// 목이 도는 가장 큰 각(도) — 넘는 쪽은 여기서 멈춘다(어깨 너머).
const NECK: f32 = 78.0;

/// 한 틱: 서서 가만히 있는 동안만 흐른다.
pub fn step(t: Option<f32>, still: bool, dt: f32) -> Option<f32> {
    t.map(|t| t + dt).filter(|t| still && *t < WATCH)
}

/// `facing`(라디안 — +z에서)으로 선 몸 `from`이 `to`를 보려고 고개를 돌릴 각(라디안, 왼쪽 · 오른쪽 `NECK`까지)에 때의 몫을 곱한 것.
pub fn turn(t: f32, facing: f32, from: Vec3, to: Vec3) -> f32 {
    use std::f32::consts::{PI, TAU};
    let d = vec2(to.x - from.x, to.z - from.z);
    if d.length_squared() < 0.04 {
        return 0.0;
    }
    let raw = (d.x.atan2_d(d.y) - facing + PI).rem_euclid(TAU) - PI;
    let lim = NECK.to_radians();
    let ease = |k: f32| {
        let k = k.clamp(0.0, 1.0);
        k * k * (3.0 - 2.0 * k)
    };
    raw.clamp(-lim, lim) * ease(t / TURN_IN).min(ease((WATCH - t) / TURN_OUT))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_head_follows_the_water_as_far_as_the_neck_goes_and_comes_back() {
        let me = vec3(3.0, 0.0, 3.0);
        let mid = WATCH * 0.5;
        // 앞(+z)으로 섰다: 물이 오른쪽에서 왼쪽으로 지나가면 고개도 그쪽으로.
        let mut last = f32::MAX;
        for x in [4.0, 1.0, -1.0, -4.0] {
            let a = turn(mid, 0.0, me, me + vec3(x, 0.0, 3.0));
            assert!(a < last && a.signum() == x.signum(), "{x}: {a}");
            last = a;
        }
        // 등 뒤의 물은 목이 도는 데까지만.
        let back = turn(mid, 0.0, me, me + vec3(0.5, 0.0, -4.0));
        assert!((back - NECK.to_radians()).abs() < 1e-4);
        // 시작과 끝은 몸이 보는 쪽 그대로, 발밑의 물은 보지 않는다.
        let side = me + vec3(4.0, 0.0, 0.0);
        assert_eq!(turn(0.0, 0.0, me, side), 0.0);
        assert!(turn(WATCH, 0.0, me, side).abs() < 1e-6);
        assert_eq!(turn(mid, 0.0, me, me), 0.0);
    }

    #[test]
    fn watching_stops_the_moment_the_wanderer_moves() {
        let dt = 1.0 / 60.0;
        let mut t = Some(0.0);
        let mut n = 0;
        while t.is_some() {
            t = step(t, true, dt);
            n += 1;
        }
        assert!((n as f32 * dt - WATCH).abs() < 2.0 * dt);
        assert_eq!(step(Some(0.5), false, dt), None);
        assert_eq!(step(None, true, dt), None);
    }
}
