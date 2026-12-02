//! 멈춘 월드의 그림을 다시 쓴다(0292 — 사장 "일시정지 중에는 리소스 적게써야지"). 멈춤 창 · 화로의 큰 창 · 개발 창처럼 월드가 돌지
//! 않는 장면에서는 월드 그림이 프레임마다 같다 — 그런데도 3D 패스(지형 · 배우 · 그림자 가림판 · 법선 패스 · 마무리 패스)를 다 다시
//! 그렸다. 여기서는 "이번 프레임에 다시 그려야 하나"만 정한다(순수 — 시험 아래). 그림은 렌더 타깃에 남아 있어 `Renderer::present_again`이
//! 그대로 화면에 올리고, 그 위의 창 · 어둡게 · HUD는 늘 새로 그린다.
//!
//! 다시 그리는 때:
//! - 그림이 읽는 것(`Shot` — 장면 · 카메라 · 화면 크기와 DPI · 연구소 값 · 설정의 예고 · 든 방패 · 장면의 자세 …)이 바뀌면 — 그 뒤
//!   `SETTLE` 동안: 옅어짐(지형 덩어리 · 문 · 락온 과녁 — 프레임 시간으로 `1 − e^(−10t)`)과 방랑자의 늦게 따라오는 몸(망토 · 꼬리의
//!   용수철)이 멈춘 뒤에도 자리를 잡아 가는 시간. 1초면 옅어짐의 남은 몫이 e^(−10) ≈ 0.00005 — 화소 한 단계(1/255)보다 작다.
//! - 메뉴 입력이 있었으면(창의 일이 월드를 바꿀 수 있다 — 장비 바꾸기 · 방패 · 덧옷) `NUDGE` 동안.
//! - 어느 쪽이든 적어도 `MIN_FRAMES` 프레임: 배우의 그림자 가림판은 한 프레임 늦게 찍는다(지난 프레임의 실루엣).
//! - 지난 그림에 벽시계로 움직이는 것이 있었으면(`Renderer::moves_by_clock` — 맞은 순간 · 준비 동작의 떨림) 늘.

/// 그림이 읽는 것이 바뀐 뒤 다시 그리는 시간(초).
pub(super) const SETTLE: f64 = 1.0;
/// 메뉴 입력 뒤 다시 그리는 시간(초 — 눌린 꼴을 보인 뒤 넘기는 `PRESS_HOLD`보다 넉넉히).
pub(super) const NUDGE: f64 = 0.4;
/// 바뀐 뒤 적어도 다시 그리는 프레임 수.
pub(super) const MIN_FRAMES: u32 = 3;

pub(super) struct Still<K> {
    key: Option<K>,
    live_until: f64,
    live_frames: u32,
}

impl<K> Default for Still<K> {
    fn default() -> Self {
        Still {
            key: None,
            live_until: 0.0,
            live_frames: 0,
        }
    }
}

impl<K: PartialEq> Still<K> {
    /// 이번 프레임에 월드를 다시 그리지 않고 지난 그림을 올려도 되나. `key` = 그림이 읽는 것(`None` = 월드가 도는 장면),
    /// `now` = 초, `poked` = 지난 그림 뒤로 메뉴 입력이 있었다, `clock` = 지난 그림이 벽시계로 움직이는 것을 그렸다.
    pub(super) fn reuse(&mut self, key: Option<K>, now: f64, poked: bool, clock: bool) -> bool {
        let Some(key) = key else {
            self.key = None;
            return false;
        };
        if self.key.as_ref() != Some(&key) {
            self.key = Some(key);
            self.live_until = now + SETTLE;
            self.live_frames = MIN_FRAMES;
        } else if poked {
            self.live_until = self.live_until.max(now + NUDGE);
            self.live_frames = self.live_frames.max(MIN_FRAMES);
        }
        if clock || self.live_frames > 0 || now < self.live_until {
            self.live_frames = self.live_frames.saturating_sub(1);
            return false;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 처음 · 바뀐 뒤에는 `SETTLE` 동안(그리고 적어도 `MIN_FRAMES`) 다시 그리고, 그 뒤에야 지난 그림을 쓴다.
    #[test]
    fn a_still_world_is_redrawn_until_it_settles_then_reused() {
        let mut s = Still::default();
        let dt = 1.0 / 60.0;
        let mut t = 0.0;
        let mut live = 0;
        while !s.reuse(Some(1), t, false, false) {
            live += 1;
            t += dt;
            assert!(t < 2.0, "never reused");
        }
        assert!(t >= SETTLE && live as f64 >= SETTLE / dt - 1.0);
        assert!(s.reuse(Some(1), t + dt, false, false), "stays reused");
        // 그림이 읽는 것이 바뀌면 다시 처음부터.
        let changed = t + 2.0 * dt;
        let mut t = changed;
        while !s.reuse(Some(2), t, false, false) {
            t += dt;
        }
        assert!(t - changed >= SETTLE, "{}", t - changed);
    }

    /// 느린 기계(한 프레임이 `SETTLE`보다 길어도)도 바뀐 뒤 적어도 `MIN_FRAMES` 프레임은 다시 그린다 — 그림자 가림판이 한 프레임 늦다.
    #[test]
    fn slow_frames_still_redraw_a_few_times() {
        let mut s = Still::default();
        let mut t = 0.0;
        for _ in 0..MIN_FRAMES {
            assert!(!s.reuse(Some(1), t, false, false));
            t += 5.0;
        }
        assert!(s.reuse(Some(1), t, false, false));
        // 메뉴 입력도 같다.
        assert!(!s.reuse(Some(1), t, true, false));
        for _ in 1..MIN_FRAMES {
            t += 5.0;
            assert!(!s.reuse(Some(1), t, false, false));
        }
        assert!(s.reuse(Some(1), t + 5.0, false, false));
    }

    /// 메뉴 입력 뒤에는 `NUDGE` 동안 다시 그린다. 월드가 도는 장면(`None`)과 벽시계로 떠는 그림은 늘 다시 그린다.
    #[test]
    fn input_and_clock_motion_and_a_running_world_redraw() {
        let mut s = Still::default();
        let mut t = 0.0;
        while !s.reuse(Some(7), t, false, false) {
            t += 0.1;
        }
        assert!(!s.reuse(Some(7), t, true, false), "poked");
        let mut k = 0;
        while !s.reuse(Some(7), t, false, false) {
            t += 0.05;
            k += 1;
        }
        assert!((NUDGE / 0.05) as i32 - 2 <= k, "{k}");
        assert!(!s.reuse(Some(7), t, false, true), "trembling");
        assert!(!s.reuse(None, t, false, false), "the world runs");
        // 다시 멈추면 처음부터(카메라가 그 사이에 움직였을 수 있다).
        assert!(!s.reuse(Some(7), t + 0.1, false, false));
    }
}
