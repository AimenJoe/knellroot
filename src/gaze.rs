//! 물을 따라 보는 눈길(0390 8절 — 몸의 반응): 이 판에 처음 물이 흐를 때 방랑자가 물머리가 가는 쪽을 고개로 따라 본다. 그림만이고
//! 규칙은 없다 — 움직이거나 누르면 그친다. 언제는 스테이지가(`StageRun::take_watch`), 시계는 앱이(`App::watch`), 여기는 순수한 셈만:
//! 고개가 도는 각(보는 쪽에서 — 목이 돌 만큼만)과 시작 · 끝의 몫. 뼈에 나누는 것은 렌더(`render/actors.rs`).
//!
//! 제 손을 내려다보기(0392 7절 — 뿌리 아래의 몸의 반응)도 여기에 있다: 곧은 뿌리가 처음 보이는 자리(도착)에 처음 가만히 서면 방랑자가
//! 왼손을 들어 내려다본다. 언제는 스테이지가(`StageRun::take_hand` — 지도 `HAND_GLYPH`), 시계는 앱이(`App::hand`), 여기는 든 몫만.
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

/// 제 손을 내려다보는 길이(초, 0392 7절 — 뿌리 아래의 도착): 잠깐 서 있다가(`HAND_LEAD` — 내려온 화면이 걷히는 동안) 손을 들어
/// 내려다보고 내린다. 새 동작을 굽지 않고 왼팔 · 목 · 머리를 코드로 돌린다(물을 따라 보는 눈길과 같은 길 — 뼈에 나누는 것은 렌더).
pub const HAND: f32 = 4.2;
const HAND_LEAD: f32 = 1.0;
const HAND_IN: f32 = 0.7;
const HAND_OUT: f32 = 0.6;

/// 한 틱(손): 서서 가만히 있는 동안만 흐른다 — 움직이거나 누르면 그 틱에 끊긴다.
pub fn step_hand(t: Option<f32>, still: bool, dt: f32) -> Option<f32> {
    t.map(|t| t + dt).filter(|t| still && *t < HAND)
}

/// 손을 든 몫(0 = 선 자세 그대로, 1 = 손을 다 들고 내려다본다): 머뭇거림 뒤에 부드럽게 오르고 끝에서 부드럽게 내린다.
pub fn hand(t: f32) -> f32 {
    let ease = |k: f32| {
        let k = k.clamp(0.0, 1.0);
        k * k * (3.0 - 2.0 * k)
    };
    ease((t - HAND_LEAD) / HAND_IN).min(ease((HAND - t) / HAND_OUT))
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

    /// 0392 7절: 손은 잠깐 머뭇거린 뒤에 오르고, 다 든 채 머물다가, 끝에서 내려와 선 자세로 돌아온다. 움직이면 그 틱에 끊긴다.
    #[test]
    fn the_hand_comes_up_after_a_pause_and_goes_back_down() {
        assert_eq!(hand(0.0), 0.0);
        assert_eq!(hand(HAND_LEAD), 0.0, "the pause");
        let mut last = 0.0;
        for k in 1..=10 {
            let a = hand(HAND_LEAD + HAND_IN * k as f32 / 10.0);
            assert!(a >= last, "rises: {a} after {last}");
            last = a;
        }
        assert_eq!(hand(HAND_LEAD + HAND_IN), 1.0);
        assert_eq!(hand(HAND * 0.6), 1.0, "held");
        assert!(hand(HAND).abs() < 1e-6, "back to standing");
        let dt = 1.0 / 60.0;
        let (mut t, mut n) = (Some(0.0), 0);
        while t.is_some() {
            t = step_hand(t, true, dt);
            n += 1;
        }
        assert!((n as f32 * dt - HAND).abs() < 2.0 * dt);
        assert_eq!(step_hand(Some(2.0), false, dt), None);
        assert_eq!(step_hand(None, true, dt), None);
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
