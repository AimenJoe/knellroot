//! 쉬는 동안의 프레임(0294 — 사장 "PC 뿐만 아니라 모바일에서도 유휴중에는 성능이 낮아져도 상관없지.. PC 는 최소화시에만 그렇게 하도록").
//! 두 가지만 낮춘다. 여기서는 이번 프레임의 걸음과 잘 시간만 정한다(순수 — 시험 아래). 자는 것은 `Pacer`(앱 프레임의 끝).
//! - **숨은 창**(`Pace::Hidden`): miniquad `window::hidden()`(패치 — Windows 최소화 · macOS 가림 · X11 숨김)이 참이면 `RenderHiddenCap`
//!   fps(기본 10). 포커스만 잃은 창은 보이는 창이라 그대로다. 웹 · Android · iOS는 숨으면 엔진이 그리기를 멈춘다.
//! - **쉬는 메뉴**(`Pace::Idle`): 멈춘 월드의 지난 그림을 이번 프레임에 다시 올렸고(0292 `still.rs` — 월드가 돌지 않는 장면, 그림이
//!   읽는 것이 그대로, 메뉴 입력 뒤 0.4초가 지났다) 손이 움직이지 않으면(`Input::busy`) `RenderIdleCap` fps(기본 30). 누르면 다시 그리는
//!   0.4초 동안 제 빠르기, 메뉴를 나가면 그 프레임부터 제 빠르기(월드가 도는 장면은 다시 쓰지 않는다).
//!
//! 로직은 그대로 60Hz 누적기다: 30 fps면 한 프레임에 두 틱, 10 fps면 여섯 틱 — `MAX_FRAME_DT`(0.1초) 안이라 따라잡기가 쌓이지 않는다.
//! 벽시계로 움직이는 것(인형 흔들림 · 반짝임 · 알림)은 빠르기가 그대로이고 장수만 준다.

/// 꼬리(잠에서 깬 뒤 다음 프레임 들머리까지 — macroquad가 그리기를 GPU에 넘기고 화면을 바꾸는 몫)의 아래 · 위 끝(간격에 대한 몫).
/// 아래 끝: 수직 동기면 바꾸기가 다음 vblank를 기다려 60Hz 화면에서 꼭 두 vblank(33.3ms)에 닿는다 — 여유가 없으면 셋째(50ms)로 밀린다.
/// 위 끝: 꼬리를 너무 크게 잡으면 일찍 깨어 한 vblank(16.7ms)에 닿을 수 있다 — 간격의 0.3(30 fps면 10ms)까지만.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
pub(super) const SLACK: f64 = 0.004;
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
const TAIL_MAX: f64 = 0.3;
/// 꼬리를 재는 고르기(지수 평균의 새 몫).
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
const TAIL_EASE: f64 = 0.2;

/// 상한(fps, 0 = 끔) — 연구소 `render.idle_cap` · `render.hidden_cap`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Caps {
    pub idle: f64,
    pub hidden: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Pace {
    /// 제 빠르기(엔진 · 수직 동기 그대로).
    Full,
    /// 쉬는 메뉴.
    Idle,
    /// 숨은 창.
    Hidden,
}

/// 이번 프레임의 걸음. `hidden` = 창이 보이지 않는다, `still` = 멈춘 월드의 지난 그림을 다시 올렸다, `busy` = 손이 움직인다.
pub(super) fn choose(hidden: bool, still: bool, busy: bool, caps: Caps) -> Pace {
    if hidden && caps.hidden > 0.0 {
        Pace::Hidden
    } else if still && !busy && caps.idle > 0.0 {
        Pace::Idle
    } else {
        Pace::Full
    }
}

impl Pace {
    /// 프레임 사이의 가장 짧은 간격(초). 제 빠르기는 0.
    pub(super) fn interval(self, caps: Caps) -> f64 {
        match self {
            Pace::Full => 0.0,
            Pace::Idle => 1.0 / caps.idle,
            Pace::Hidden => 1.0 / caps.hidden,
        }
    }
}

/// 프레임 들머리부터 `elapsed`초가 지났을 때 더 잘 시간(초). `tail` = 지난 프레임들의 꼬리(잠에서 깬 뒤 다음 들머리까지 — 그리기
/// 넘기기 · 화면 바꾸기 · 사건). 여기까지 자면 다음 들머리가 들머리 + `interval`에 닿는다. 꼬리는 `SLACK`..간격의 `TAIL_MAX`로 가둔다.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
pub(super) fn rest(interval: f64, elapsed: f64, tail: f64) -> f64 {
    if interval <= 0.0 {
        return 0.0;
    }
    let tail = tail.clamp(SLACK, (interval * TAIL_MAX).max(SLACK));
    (interval - tail - elapsed).clamp(0.0, interval)
}

/// 앱 프레임의 끝에서 잔다(네이티브) · 페이지에 알린다(웹 — `web/index.html`이 `requestAnimationFrame`을 건너뛴다: 그 사이 캔버스를
/// 건드리지 않으니 지난 그림이 그대로 남는다).
pub(super) struct Pacer {
    #[cfg(not(target_arch = "wasm32"))]
    start: Option<std::time::Instant>,
    /// 지난 잠에서 깬 때와 꼬리의 평균(초).
    #[cfg(not(target_arch = "wasm32"))]
    woke: Option<std::time::Instant>,
    #[cfg(not(target_arch = "wasm32"))]
    tail: f64,
    #[cfg(target_arch = "wasm32")]
    told: Option<u32>,
}

impl Pacer {
    pub(super) fn new() -> Self {
        Pacer {
            #[cfg(not(target_arch = "wasm32"))]
            start: None,
            #[cfg(not(target_arch = "wasm32"))]
            woke: None,
            #[cfg(not(target_arch = "wasm32"))]
            tail: SLACK,
            #[cfg(target_arch = "wasm32")]
            told: None,
        }
    }

    /// 프레임 들머리: 지난 프레임의 꼬리를 잰다.
    pub(super) fn begin(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let now = std::time::Instant::now();
            if let Some(w) = self.woke.take() {
                let c = (now - w).as_secs_f64().min(0.1);
                self.tail += (c - self.tail) * TAIL_EASE;
            }
            self.start = Some(now);
        }
    }

    /// 프레임 끝: `interval`초(0 = 제 빠르기)에 맞춘다.
    pub(super) fn end(&mut self, interval: f64) {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(start) = self.start {
            let r = rest(interval, start.elapsed().as_secs_f64(), self.tail);
            if r > 0.0 {
                std::thread::sleep(std::time::Duration::from_secs_f64(r));
            }
            self.woke = Some(std::time::Instant::now());
        }
        #[cfg(target_arch = "wasm32")]
        {
            let ms = (interval * 1000.0).round() as u32;
            if self.told != Some(ms) {
                self.told = Some(ms);
                crate::screen::report_pace(ms);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tuning::{Tuning, MAX_FRAME_DT, P, TICK_DT};

    fn caps() -> Caps {
        let t = Tuning::default();
        Caps {
            idle: t[P::RenderIdleCap] as f64,
            hidden: t[P::RenderHiddenCap] as f64,
        }
    }

    /// 숨음이 먼저, 그다음 쉬는 메뉴. 손이 움직이거나 월드를 새로 그린 프레임(메뉴를 나간 프레임 · 누른 뒤 0.4초)은 제 빠르기.
    /// 포커스만 잃은 창은 숨음이 아니다 — `hidden`은 miniquad가 최소화 · 가림에만 세운다.
    #[test]
    fn hidden_first_then_an_idle_menu_and_any_motion_runs_at_full_rate() {
        let c = caps();
        assert_eq!(choose(true, false, true, c), Pace::Hidden);
        assert_eq!(choose(true, true, false, c), Pace::Hidden);
        assert_eq!(choose(false, true, false, c), Pace::Idle);
        assert_eq!(
            choose(false, true, true, c),
            Pace::Full,
            "a finger or the mouse moves"
        );
        assert_eq!(
            choose(false, false, false, c),
            Pace::Full,
            "the world is drawn anew"
        );
        // 연구소 0 = 옛 길.
        let off = Caps {
            idle: 0.0,
            hidden: 0.0,
        };
        assert_eq!(choose(true, true, false, off), Pace::Full);
        assert_eq!(
            choose(true, true, false, Caps { hidden: 0.0, ..c }),
            Pace::Idle
        );
        assert_eq!(Pace::Full.interval(c), 0.0);
        assert!((Pace::Idle.interval(c) - 1.0 / 30.0).abs() < 1e-9);
        assert!((Pace::Hidden.interval(c) - 0.1).abs() < 1e-9);
    }

    /// 자는 시간: 들머리부터 일한 만큼과 꼬리를 빼고 잔다. 일이 간격보다 길면 자지 않는다 — 느린 기기를 더 느리게 하지 않는다.
    /// 꼬리는 여유 ~ 간격의 0.3으로 가둔다.
    #[test]
    fn rest_fills_the_frame_up_to_the_interval_minus_the_tail() {
        assert_eq!(rest(0.0, 0.001, 0.0), 0.0);
        let i = 1.0 / 30.0;
        assert!((rest(i, 0.005, 0.0) - (i - SLACK - 0.005)).abs() < 1e-12);
        assert!((rest(i, 0.005, 0.008) - (i - 0.008 - 0.005)).abs() < 1e-12);
        assert!((rest(i, 0.0, 1.0) - i * (1.0 - TAIL_MAX)).abs() < 1e-12);
        assert_eq!(rest(i, 0.05, 0.0), 0.0);
        assert!(rest(0.1, 0.0, 0.0) <= 0.1);
    }

    /// 꼬리를 재며 자는 고리를 흉내 낸다: (가) 수직 동기 없는 비싼 화면 바꾸기(꼬리 10ms — Xvfb의 소프트웨어 GL이 그랬다: 꼬리 없이
    /// 4ms만 비우면 25 fps였다)도 간격이 30 fps에 닿고, (나) 60Hz 수직 동기(바꾸기가 다음 vblank를 기다린다)는 꼭 두 vblank마다 —
    /// 한 vblank(60 fps)나 세 vblank(20 fps)로 흔들리지 않는다.
    #[test]
    fn measured_tail_lands_on_the_interval_with_or_without_vsync() {
        let i = 1.0 / 30.0;
        let work = 0.003;
        for vsync in [false, true] {
            let (mut t, mut tail, mut periods) = (0.0f64, SLACK, vec![]);
            for _ in 0..120 {
                let start = t;
                t += work;
                t += rest(i, t - start, tail);
                let woke = t;
                t += 0.002; // 그리기 넘기기
                if vsync {
                    t = (t / (1.0 / 60.0) - 1e-9).ceil() * (1.0 / 60.0);
                } else {
                    t += 0.008; // 비싼 화면 바꾸기
                }
                tail += ((t - woke) - tail) * TAIL_EASE;
                periods.push(t - start);
            }
            for p in &periods[40..] {
                if vsync {
                    assert!((p - i).abs() < 1e-6, "vsync period {p}");
                } else {
                    assert!((p - i).abs() < 0.0015, "period {p}");
                }
            }
        }
    }

    /// 상한을 걸어도 로직 시계가 따라잡기로 쌓이지 않는다: 숨은 창의 간격이 `MAX_FRAME_DT` 안이라 한 프레임의 틱 수는 그대로(10 fps면 여섯),
    /// 누적기의 남은 몫은 한 틱보다 작게 남는다. 연구소가 고를 수 있는 값(0 아닌 것) 모두.
    #[test]
    fn capped_frames_keep_the_fixed_step_without_catch_up() {
        for p in [P::RenderIdleCap, P::RenderHiddenCap] {
            let spec = crate::tuning::SPECS.iter().find(|s| s.p == p).unwrap();
            let mut v = spec.min.max(spec.step);
            while v <= spec.max + 1e-3 {
                let dt = (1.0 / v).min(MAX_FRAME_DT);
                assert!(1.0 / v <= MAX_FRAME_DT + 1e-6, "{p:?} {v} loses logic time");
                let (mut acc, mut most) = (0.0f32, 0u32);
                for _ in 0..600 {
                    acc += dt;
                    let mut n = 0;
                    while acc >= TICK_DT {
                        acc -= TICK_DT;
                        n += 1;
                    }
                    most = most.max(n);
                    assert!(acc < TICK_DT);
                }
                assert!(
                    most <= (MAX_FRAME_DT / TICK_DT).ceil() as u32 + 1,
                    "{p:?} {v}: {most}"
                );
                v += spec.step;
            }
        }
    }
}
