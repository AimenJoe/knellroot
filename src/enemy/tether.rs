//! 실 감긴 잔재(0388 6절)의 실과 매듭 · 모으는 것의 끌어모으기 — 적 하나가 지니는 것(규칙은 월드: `world/strung.rs` ·
//! `world/gather.rs`). 여기는 그 자리만 셈하는 순수한 몫.
//!
//! 매듭은 몸이 걸어온 길을 따라 `STRUNG_TRAIL` 뒤에 끌려온다: 지나온 자리를 `STRUNG_STEP`마다 적고(`trail` — 가장 새것이 몸), 몸에서
//! 길을 거슬러 그만큼 간 자리가 매듭이다. 길이 그만큼 못 되면 매듭은 제자리에 있다(몸이 서 있거나 돌아서도 끌려오지 않는다). 그래서
//! 방랑자 쪽으로 걸어온 몸의 매듭은 늘 몸 너머에 있고, 기둥을 돌아온 몸의 매듭은 기둥을 뚫지 않고 같은 길로 돌아 나온다. 다만 매듭은
//! 몸에서 `STRUNG_GAP_MIN`보다 가까이 오지 않는다(`wanted` — 맞아 밀린 몸이 물러서면 매듭이 몸 뒤로 같이 밀려난다, Stage 7 QA 3).
use crate::enemy::EState;
use crate::tuning::{STRUNG_GAP_MIN, STRUNG_SNAP, STRUNG_STEP, STRUNG_TRAIL};
use macroquad::prelude::*;

/// 실 감긴 잔재의 실: 바닥의 매듭과 그것이 따라오는 길.
#[derive(Clone, Debug, PartialEq)]
pub struct Tether {
    /// 매듭의 자리(땅 위).
    pub knot: Vec3,
    /// 매듭이 닳은 양(칼끝 · 탄의 피해 — `STRUNG_KNOT_WEAR`에 닿으면 끊긴다).
    pub wear: i32,
    /// 이 매듭을 친 마지막 휘두르기(한 휘두르기에 한 번).
    pub struck_by: u32,
    /// 받아친 뒤 매듭이 제자리에 멈춰 있는 남은 초(`STRUNG_HOLD` — 그동안의 휘청만이 이 몸의 휘청이다).
    pub hold: f32,
    /// 지난 틱 끝의 몸의 때(월드가 적는다): 받아친 것이 아닌 휘청(강타 · 자세 · 기절 · 깔림 …)은 몸이 받지 않는다 — 이 때로 되돌린다.
    pub was: EState,
    /// 매듭에서 몸까지 지나온 자리(첫 칸 = 매듭, 끝 칸 = 몸).
    trail: Vec<Vec3>,
}

fn flat(a: Vec3, b: Vec3) -> f32 {
    vec2(a.x - b.x, a.z - b.z).length()
}

impl Tether {
    /// 몸 `body`가 `facing`(바닥의 단위 벡터)을 볼 때: 매듭은 몸 뒤 `STRUNG_TRAIL`.
    pub fn new(body: Vec3, facing: Vec3) -> Tether {
        let knot = body - facing * STRUNG_TRAIL;
        Tether {
            knot,
            wear: 0,
            struck_by: 0,
            hold: 0.0,
            was: EState::Chase,
            trail: vec![knot, body],
        }
    }

    /// 몸이 `body`로 왔다: 매듭이 걸어온 길을 따라 끌려온다. 받아친 뒤 멈춘 동안(`hold`)은 제자리. 한 틱에 `STRUNG_SNAP` 넘게 옮겨진
    /// 몸(다리에 끌려 내려간 몸 등)은 끌려 온 쪽 너머(`body + 옮겨진 쪽 × STRUNG_TRAIL`)에 매듭을 새로 놓는다 — 구덩이 위를 가로질러
    /// 끌려오지 않게.
    pub fn follow(&mut self, body: Vec3) {
        let last = *self.trail.last().unwrap_or(&body);
        let jump = vec3(body.x - last.x, 0.0, body.z - last.z);
        if jump.length() > STRUNG_SNAP {
            self.knot = body + jump.normalize() * STRUNG_TRAIL;
            self.knot.y = body.y;
            self.trail = vec![self.knot, body];
            return;
        }
        if self.hold > 0.0 {
            self.trail = vec![self.knot, body];
            return;
        }
        // 몸 쪽 끝을 옮기거나(앞 칸에서 아직 `STRUNG_STEP`이 못 되면) 새 칸으로 적는다.
        let n = self.trail.len();
        if n >= 2 && flat(self.trail[n - 2], body) < STRUNG_STEP {
            self.trail[n - 1] = body;
        } else {
            self.trail.push(body);
        }
        // 되짚기: 몸이 온 길을 거슬러 물러섰으면(밀려났거나 돌아섰다) 지나온 자리를 지운다 — 물러선 걸음이 길로 쌓여 매듭을 몸 쪽으로
        // 끌어당기지 않게.
        while self.trail.len() >= 3 {
            let n = self.trail.len();
            let (a, b) = (self.trail[n - 3], self.trail[n - 2]);
            if flat(a, body) < flat(a, b) {
                self.trail.remove(n - 2);
            } else {
                break;
            }
        }
        // 몸에서 길을 거슬러 `STRUNG_TRAIL`만큼 — 거기가 매듭, 그 앞의 길은 버린다.
        let mut left = STRUNG_TRAIL;
        for i in (1..self.trail.len()).rev() {
            let (a, b) = (self.trail[i - 1], self.trail[i]);
            let seg = flat(a, b);
            if seg >= left {
                let k = if seg > 1e-6 { left / seg } else { 0.0 };
                self.knot = b.lerp(a, k);
                self.trail.drain(..i - 1);
                self.trail[0] = self.knot;
                return;
            }
            left -= seg;
        }
        self.knot = self.trail[0];
    }

    /// 매듭을 `at`에 새로 놓는다(땅 높이는 몸의 것) — 지나온 길은 매듭에서 몸까지 한 토막으로.
    pub fn place(&mut self, at: Vec3, body: Vec3) {
        self.knot = vec3(at.x, body.y, at.z);
        self.trail = vec![self.knot, body];
    }

    /// 매듭이 가야 할 자리(Stage 7 QA 3): 몸에서 `STRUNG_GAP_MIN`보다 가까우면(맞아 밀린 몸이 제 매듭 쪽으로 물러섰다) 몸에서 매듭
    /// 쪽으로 그만큼 — 매듭이 몸 뒤로 같이 밀려난다. 몸과 매듭이 겹쳤으면 몸 뒤(`back`). 받아쳐 멈춘 동안은 제자리(돌아갈 틈).
    /// 돌려주는 것은 (자리, 몸에서 매듭 쪽 단위 벡터).
    pub fn wanted(&self, body: Vec3, back: Vec3) -> (Vec3, Vec3) {
        let d = vec3(self.knot.x - body.x, 0.0, self.knot.z - body.z);
        let len = d.length();
        let dir = if len > 1e-3 { d / len } else { back };
        if self.hold > 0.0 || len >= STRUNG_GAP_MIN {
            (self.knot, dir)
        } else {
            (body + dir * STRUNG_GAP_MIN, dir)
        }
    }

    /// 닳은 몫(0 → 1 — 그림이 읽는다).
    pub fn worn(&self) -> f32 {
        (self.wear as f32 / crate::tuning::STRUNG_KNOT_WEAR as f32).clamp(0.0, 1.0)
    }
}

/// 물 찾는 뿌리벌레(0390 6절)의 목마름.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Thirst {
    /// 말랐다 — 빠르고 여리다. 흐르는 물을 찾는다.
    #[default]
    Dry,
    /// 마시는 중(초) — 덤비지 않는다.
    Drink(f32),
    /// 다 마셨다 — 느리고 단단하다. 다시 마르지 않는다.
    Full,
}

/// 모으는 것의 끌어모으기: 되세우는 주검(적 목록 번호)과 지난 초. 맞으면 끊긴다(`Enemy::struck`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gather {
    pub corpse: usize,
    pub t: f32,
}

impl Gather {
    /// 모은 몫(0 → 1 — 그림이 읽는다).
    pub fn share(&self) -> f32 {
        (self.t / crate::tuning::GATHER_TIME).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 곧게 걸어오면 매듭은 걸어온 길 위 `STRUNG_TRAIL` 뒤에 있다 — 몸이 서 있으면 그대로다.
    #[test]
    fn the_knot_trails_the_walked_path() {
        let mut t = Tether::new(Vec3::ZERO, vec3(1.0, 0.0, 0.0));
        assert!((t.knot.x + STRUNG_TRAIL).abs() < 1e-4);
        for k in 1..=300 {
            t.follow(vec3(k as f32 * 0.05, 0.0, 0.0));
        }
        assert!(
            (t.knot.x - (15.0 - STRUNG_TRAIL)).abs() < 0.05,
            "{:?}",
            t.knot
        );
        let before = t.knot;
        for _ in 0..60 {
            t.follow(vec3(15.0, 0.0, 0.0));
        }
        assert_eq!(t.knot, before);
    }

    /// 모퉁이를 돈 몸의 매듭은 같은 모퉁이를 돌아 나온다(모퉁이를 가로질러 곧게 끌려오지 않는다).
    #[test]
    fn the_knot_turns_the_corner_the_body_turned() {
        let mut t = Tether::new(Vec3::ZERO, vec3(1.0, 0.0, 0.0));
        for k in 1..=100 {
            t.follow(vec3(k as f32 * 0.05, 0.0, 0.0));
        }
        for k in 1..=30 {
            t.follow(vec3(5.0, 0.0, k as f32 * 0.05));
        }
        // 몸은 (5, 1.5) — 길로 3 m 뒤는 (3.5, 0): 모퉁이(5, 0) 앞의 가로 길 위(적는 간격 `STRUNG_STEP`만큼 모퉁이를 깎을 수 있다).
        assert!(
            t.knot.z.abs() < 0.1 && (t.knot.x - 3.5).abs() < STRUNG_STEP,
            "{:?}",
            t.knot
        );
    }

    /// 받아쳐 멈춘 동안은 몸이 움직여도 매듭은 제자리다. 풀리면 다시 끌려온다.
    #[test]
    fn a_held_knot_stays_put() {
        let mut t = Tether::new(Vec3::ZERO, vec3(1.0, 0.0, 0.0));
        let at = t.knot;
        t.hold = 1.0;
        for k in 1..=20 {
            t.follow(vec3(k as f32 * 0.05, 0.0, 0.0));
        }
        assert_eq!(t.knot, at);
        t.hold = 0.0;
        for k in 21..=200 {
            t.follow(vec3(k as f32 * 0.05, 0.0, 0.0));
        }
        assert!((t.knot.x - (10.0 - STRUNG_TRAIL)).abs() < 0.05);
    }

    /// 물러선 몸(밀려났다)은 매듭을 끌지 않는다 — 다시 앞으로 걸어 길이 `STRUNG_TRAIL`을 넘을 때까지 매듭은 제자리다.
    #[test]
    fn backing_up_does_not_drag_the_knot() {
        let mut t = Tether::new(Vec3::ZERO, vec3(0.0, 0.0, 1.0));
        let at = t.knot;
        for k in 1..=30 {
            t.follow(vec3(0.0, 0.0, -(k as f32) * 0.05));
        }
        assert_eq!(t.knot, at);
        for k in 0..=60 {
            t.follow(vec3(0.0, 0.0, -1.5 + k as f32 * 0.05));
        }
        assert!(
            (t.knot.z - (1.5 - STRUNG_TRAIL)).abs() < STRUNG_STEP,
            "{:?}",
            t.knot
        );
    }

    /// 몸에 밀려 가까워진 매듭은 몸에서 매듭 쪽으로 `STRUNG_GAP_MIN`에 가야 한다 — 겹쳤으면 몸 뒤로. 받아쳐 멈춘 동안은 제자리.
    #[test]
    fn a_knot_never_wants_to_be_closer_than_the_gap() {
        let mut t = Tether::new(Vec3::ZERO, vec3(0.0, 0.0, 1.0));
        // 몸이 매듭 쪽(-z)으로 2 m 밀렸다: 매듭(-3)까지 1 m.
        let body = vec3(0.0, 0.0, -2.0);
        for k in 1..=40 {
            t.follow(vec3(0.0, 0.0, -(k as f32) * 0.05));
        }
        let (at, dir) = t.wanted(body, vec3(0.0, 0.0, -1.0));
        assert!((at.z - (body.z - STRUNG_GAP_MIN)).abs() < 1e-4 && at.x.abs() < 1e-4);
        assert!((dir.z + 1.0).abs() < 1e-4);
        // 겹친 매듭은 몸 뒤로.
        t.place(body, body);
        let (at, _) = t.wanted(body, vec3(1.0, 0.0, 0.0));
        assert!((at.x - STRUNG_GAP_MIN).abs() < 1e-4);
        // 받아쳐 멈춘 동안은 제자리.
        t.hold = 1.0;
        assert_eq!(t.wanted(body, Vec3::X).0, t.knot);
    }

    /// 한 틱에 멀리 옮겨진 몸(다리에 끌려 내려갔다): 매듭은 끌려 온 쪽 너머에 새로 놓인다.
    #[test]
    fn a_dragged_body_lays_its_knot_beyond_where_it_was_dragged() {
        let mut t = Tether::new(Vec3::ZERO, vec3(0.0, 0.0, 1.0));
        t.follow(vec3(0.0, 0.0, 4.0));
        assert!((t.knot.z - (4.0 + STRUNG_TRAIL)).abs() < 1e-4 && t.knot.x.abs() < 1e-4);
    }
}
