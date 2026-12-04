//! 동작 위의 층(0300): 틀 동작(온몸) 위에 몇 마디만 덮는 것들 — 쥔 자세(무기 종류마다 오른팔과 무기) · 돌아오는 방패를 받는
//! 왼팔 · 막으며 걷는 아랫몸 · 막은 반동.
//!
//! 그리기를 모르는 순수한 셈(자세 = 노드마다의 (자리, 돌림, 크기))이라 시험으로 지킨다. 렌더(`render::actors`)는 무엇을 덮을지
//! (`anim::carry` · `anim::catching` · `Pick::legs`)와 모델에서 읽은 값을 건네고, 결과를 그리기만 한다.
use crate::det::Det;
use macroquad::math::{Quat, Vec3};

/// 한 마디의 자세: 자리 · 돌림 · 크기(`Model::locals`의 한 칸).
pub type Local = (Vec3, Quat, Vec3);

/// 쥔 자세로 들어가는 시간(초) — 조용한 동작으로 섞여 들어가는 시간(`gait::BLEND`)과 같은 결.
pub const CARRY_IN: f32 = 0.16;
/// 쥔 자세에서 나오는 시간(초) — 공격 · 회피 · 맞음은 누른 순간 보여야 한다: 몸은 바로 그 동작이고 쥔 팔만 이만큼 따라간다.
pub const CARRY_OUT: f32 = 0.07;
/// 다른 쥔 자세로 옮겨 갈 때(서기 → 걷기) 팔이 따라가는 빠르기(1/초).
pub const CARRY_CHASE: f32 = 14.0;
/// 방패를 받는 팔: 드는 시간 · 내리는 시간(초).
pub const CATCH_IN: f32 = 0.09;
pub const CATCH_OUT: f32 = 0.22;
/// 막으며 걷기: 아랫몸이 걸음으로 들어가고 나오는 시간(초).
pub const GUARD_LEGS: f32 = 0.12;
/// 막기 자세로 들어가는 시간(초) — 패링을 거치지 않고 바로 막을 때(쥔 채 다른 동작이 끝났다). 패링의 민 자리에서는 이어져 있어 섞지 않는다.
pub const GUARD_IN: f32 = 0.1;
/// 막은 반동(초): 방패 든 팔과 윗몸이 밀렸다 돌아오는 길이.
pub const GIVE: f32 = 0.26;

/// 두 자세 사이(`w` = 0이면 `a`, 1이면 `b`): 자리 · 크기는 직선, 돌림은 구면.
pub fn mix(a: Local, b: Local, w: f32) -> Local {
    let w = w.clamp(0.0, 1.0);
    (a.0.lerp(b.0, w), a.1.slerp(b.1, w), a.2.lerp(b.2, w))
}

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// 덮는 층 하나: 몇 마디의 자세를 들고 있다가, 켜져 있으면 그 자세로 들어가고 꺼지면 틀 동작으로 돌아간다. 들고 있는 자세는
/// 과녁을 따라가므로(서기 → 걷기의 다른 쥔 자세) 무엇으로 바뀌어도 튀지 않는다.
#[derive(Clone, Debug, Default)]
pub struct Hold {
    held: Vec<(usize, Local)>,
    /// 덮인 몫(0 = 틀 동작 그대로 · 1 = 든 자세).
    pub w: f32,
}

impl Hold {
    /// 한 프레임: `want` = 덮을 자세(마디, 값 — 없으면 꺼진다). `local`의 그 마디들을 덮인 몫만큼 바꾼다.
    /// `rise` · `fall` = 들어가고 나오는 시간(초).
    pub fn apply(
        &mut self,
        local: &mut [Local],
        want: Option<&[(usize, Local)]>,
        dt: f32,
        rise: f32,
        fall: f32,
    ) {
        match want {
            Some(t) => {
                let same =
                    self.held.len() == t.len() && self.held.iter().zip(t).all(|(a, b)| a.0 == b.0);
                if self.w <= 0.0 || !same {
                    self.held = t.to_vec();
                } else {
                    let k = 1.0 - (-CARRY_CHASE * dt).exp_d();
                    for (h, b) in self.held.iter_mut().zip(t) {
                        h.1 = mix(h.1, b.1, k);
                    }
                }
                self.w = (self.w + dt / rise.max(1e-3)).min(1.0);
            }
            None => self.w = (self.w - dt / fall.max(1e-3)).max(0.0),
        }
        if self.w > 0.0 {
            let k = smooth(self.w);
            for &(n, h) in &self.held {
                if let Some(l) = local.get_mut(n) {
                    *l = mix(*l, h, k);
                }
            }
        }
    }
}

/// 막으며 걷기(0300 — 사장 "방패로 막고 있는 모션도 없고"): 윗몸은 `local`(막는 자세) 그대로, 아랫몸(`lower`가 참인 마디 — 엉덩이 ·
/// 다리 · 꼬리)만 걸음 `legs` 쪽으로 `w`만큼. 엉덩이가 걸음을 따라 돌아도 윗몸이 같이 돌지 않게 첫 등뼈(`spine` — 엉덩이의 자식)의
/// 돌림을 고쳐 윗몸의 모델 공간 방향을 지킨다(방패가 보던 쪽을 그대로 본다).
pub fn walk_under(
    local: &mut [Local],
    legs: &[Local],
    lower: &[bool],
    hips: usize,
    spine: usize,
    w: f32,
) {
    if w <= 0.0 || legs.len() != local.len() || lower.len() != local.len() {
        return;
    }
    let was = local[hips].1;
    let k = smooth(w);
    for i in 0..local.len() {
        if lower[i] {
            local[i] = mix(local[i], legs[i], k);
        }
    }
    local[spine].1 = (local[hips].1.inverse() * was * local[spine].1).normalize();
}

/// 막은 반동(0300): 막아 낸 뒤 `since`초의 밀린 몫(0..1) — 막은 순간 다 밀려 있고(그 틱의 히트스톱 동안 그 자세로 멈춘다 — 맞은
/// 순간의 흰 몸과 같은 결) `GIVE`에 걸쳐 돌아온다.
pub fn give(since: f32) -> f32 {
    if !(0.0..GIVE).contains(&since) {
        return 0.0;
    }
    let left = 1.0 - since / GIVE;
    left * left
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(deg: f32) -> Local {
        (
            Vec3::ZERO,
            Quat::from_rotation_y(deg.to_radians()),
            Vec3::ONE,
        )
    }

    fn deg(l: Local) -> f32 {
        l.1.to_axis_angle().1.to_degrees()
    }

    /// 쥔 자세로는 천천히 들어가고(한 프레임에 다 가지 않는다) 끝내 그 자세가 된다 — 덮지 않는 마디는 그대로.
    #[test]
    fn a_hold_eases_in_and_leaves_other_bones_alone() {
        let mut h = Hold::default();
        let want = [(1usize, at(90.0))];
        let mut local = vec![at(0.0); 3];
        h.apply(&mut local, Some(&want), 1.0 / 60.0, CARRY_IN, CARRY_OUT);
        assert!(deg(local[1]) > 0.0 && deg(local[1]) < 45.0);
        assert_eq!(deg(local[0]), 0.0);
        assert_eq!(deg(local[2]), 0.0);
        for _ in 0..30 {
            local = vec![at(0.0); 3];
            h.apply(&mut local, Some(&want), 1.0 / 60.0, CARRY_IN, CARRY_OUT);
        }
        assert!((deg(local[1]) - 90.0).abs() < 0.1);
    }

    /// 꺼지면(공격 · 회피 …) 팔은 든 자세에서 틀 동작으로 짧게 돌아간다 — 한 프레임에 튀지 않고, `CARRY_OUT` 뒤에는 틀 동작 그대로.
    #[test]
    fn a_hold_lets_go_quickly_without_a_pop() {
        let mut h = Hold::default();
        let want = [(0usize, at(90.0))];
        let dt = 1.0 / 60.0;
        let mut local = vec![at(0.0)];
        for _ in 0..30 {
            local = vec![at(0.0)];
            h.apply(&mut local, Some(&want), dt, CARRY_IN, CARRY_OUT);
        }
        let mut last = deg(local[0]);
        let mut frames = 0;
        while h.w > 0.0 {
            local = vec![at(0.0)];
            h.apply(&mut local, None, dt, CARRY_IN, CARRY_OUT);
            let now = deg(local[0]);
            assert!(now <= last + 1e-3, "돌아가는 길에 되돌지 않는다");
            assert!(last - now < 50.0, "한 프레임에 다 가지 않는다");
            last = now;
            frames += 1;
        }
        assert!(last.abs() < 0.1);
        assert!((frames as f32) * dt <= CARRY_OUT + 2.0 * dt);
    }

    /// 다른 쥔 자세로 바뀌면(서기 → 걷기) 든 자세가 새 과녁을 따라간다 — 덮인 몫은 그대로 1.
    #[test]
    fn a_hold_chases_a_new_target_instead_of_snapping() {
        let mut h = Hold::default();
        let dt = 1.0 / 60.0;
        let mut local = vec![at(0.0)];
        for _ in 0..30 {
            local = vec![at(0.0)];
            h.apply(&mut local, Some(&[(0, at(40.0))]), dt, CARRY_IN, CARRY_OUT);
        }
        assert!((deg(local[0]) - 40.0).abs() < 0.1);
        local = vec![at(0.0)];
        h.apply(&mut local, Some(&[(0, at(100.0))]), dt, CARRY_IN, CARRY_OUT);
        let first = deg(local[0]);
        assert!(first > 40.0 && first < 70.0, "첫 프레임 {first}");
        for _ in 0..60 {
            local = vec![at(0.0)];
            h.apply(&mut local, Some(&[(0, at(100.0))]), dt, CARRY_IN, CARRY_OUT);
        }
        assert!((deg(local[0]) - 100.0).abs() < 0.5);
        assert_eq!(h.w, 1.0);
    }

    /// 막으며 걷기: 아랫몸은 걸음의 것이 되고, 엉덩이가 걸음을 따라 돌아도 윗몸(첫 등뼈 아래)은 모델 공간에서 보던 쪽 그대로다.
    #[test]
    fn walking_under_a_guard_keeps_the_upper_body_where_it_faced() {
        // 0 = 엉덩이 · 1 = 등뼈(엉덩이의 자식) · 2 = 다리(엉덩이의 자식).
        let mut local = vec![at(10.0), at(20.0), at(0.0)];
        let legs = vec![at(-30.0), at(0.0), at(45.0)];
        let lower = [true, false, true];
        let upper_before = local[0].1 * local[1].1;
        walk_under(&mut local, &legs, &lower, 0, 1, 1.0);
        assert!((deg(local[0]) - 30.0).abs() < 1e-3, "엉덩이는 걸음의 것");
        assert!((deg(local[2]) - 45.0).abs() < 1e-3, "다리는 걸음의 것");
        let upper_after = local[0].1 * local[1].1;
        assert!(upper_before.angle_between(upper_after) < 1e-4);
        // 몫 0이면 아무것도 바꾸지 않는다.
        let mut same = vec![at(10.0), at(20.0), at(0.0)];
        walk_under(&mut same, &legs, &lower, 0, 1, 0.0);
        assert!((deg(same[0]) - 10.0).abs() < 1e-3);
    }

    /// 막은 반동은 막은 순간 가장 크고 줄어들기만 하다가 끝나면 0이다 — 막은 적이 없으면(아주 큰 값) 없다.
    #[test]
    fn the_guard_gives_at_once_and_settles() {
        assert_eq!(give(0.0), 1.0);
        assert!(give(0.05) < 1.0 && give(0.05) > give(0.15) && give(0.15) > 0.0);
        assert_eq!(give(GIVE), 0.0);
        assert_eq!(give(f32::MAX), 0.0);
    }
}
