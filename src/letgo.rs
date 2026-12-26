//! 엔딩 장면의 시간표(0392 3절 4 · 5 — 쥔 손을 편 뒤): 순수한 초의 함수. 무엇을 그리고 울리는지는 앱이 이 표를 읽어 한다
//! (`app::interlude::Interlude::LetGo`).
//!
//! 차례: 손이 펴진다(곡은 이미 멎었다) → 거둔 핵들이 손에서 빛으로 풀려 뿌리로 스민다(`mote`) → 빛깔이 뿌리를 타고 오른다
//! (`climb`) → 글 세 줄이 하나씩 선다(`line`) → 셋째 줄과 함께 종이 두 번 울린다(`bell` — 소리만) → 어두워지고(`dark`) 끝(`done`)
//! — 앱이 크레딧을 연다. **그림만이다**: 기록의 핵 · 성장 · 잔불은 그대로다.

/// 글 세 줄이 서기 시작하는 때(초).
pub const LINES_AT: [f32; 3] = [1.6, 5.4, 9.6];
/// 글 한 줄이 떠오르는 데(초).
pub const LINE_FADE: f32 = 1.2;
/// 종 두 번(초 — 셋째 줄과 함께, 화면 밖에서 소리만).
pub const BELLS_AT: [f32; 2] = [10.2, 12.6];
/// 손에서 빛이 풀려 나오는 동안(초) · 한 알의 사이(초).
pub const MOTES: (f32, f32) = (0.6, 4.6);
pub const MOTE_EVERY: f32 = 0.32;
/// 빛깔이 뿌리를 타고 오르는 동안(초) · 한 고리의 사이(초).
pub const CLIMB: (f32, f32) = (3.0, 12.0);
pub const CLIMB_EVERY: f32 = 0.9;
/// 어두워지기 시작하는 때 · 끝(초).
pub const DARK_AT: f32 = 15.0;
pub const END: f32 = 17.5;
/// 위아래 띠(화면 높이의 몫 — 깨어나는 장면 · 크레딧과 같다)가 닫히는 데(초).
pub const BARS_IN: f32 = 1.0;

/// `at`을 이 틱(`t` → `t + dt`)에 지났나.
fn crossed(t: f32, dt: f32, at: f32) -> bool {
    t < at && t + dt >= at
}

/// `(from, to)` 동안 `every`초마다 한 번 — 이 틱에 그 박자를 지났나.
fn pulse(t: f32, dt: f32, span: (f32, f32), every: f32) -> bool {
    if t + dt < span.0 || t >= span.1 {
        return false;
    }
    let n = |x: f32| ((x - span.0) / every).floor();
    t < span.0 || n(t + dt) > n(t)
}

/// 이 틱에 종이 울리나.
pub fn bell(t: f32, dt: f32) -> bool {
    BELLS_AT.iter().any(|&at| crossed(t, dt, at))
}

/// 이 틱에 손에서 빛 한 알이 풀려 나오나.
pub fn mote(t: f32, dt: f32) -> bool {
    pulse(t, dt, MOTES, MOTE_EVERY)
}

/// 이 틱에 뿌리에서 빛깔의 고리 하나가 오르나.
pub fn climb(t: f32, dt: f32) -> bool {
    pulse(t, dt, CLIMB, CLIMB_EVERY)
}

/// 글 세 줄의 진하기(0 ~ 1) — 선 줄은 끝까지 남는다.
pub fn lines(t: f32) -> [f32; 3] {
    LINES_AT.map(|at| ((t - at) / LINE_FADE).clamp(0.0, 1.0))
}

/// 덮는 어둠(0 ~ 1).
pub fn dark(t: f32) -> f32 {
    ((t - DARK_AT) / (END - DARK_AT)).clamp(0.0, 1.0)
}

/// 위아래 띠가 닫힌 정도(0 ~ 1).
pub fn bars(t: f32) -> f32 {
    let k = (t / BARS_IN).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

pub fn done(t: f32) -> bool {
    t >= END
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn count(f: impl Fn(f32, f32) -> bool) -> usize {
        let mut n = 0;
        let mut t = 0.0;
        while !done(t) {
            n += f(t, DT) as usize;
            t += DT;
        }
        n
    }

    /// 종은 꼭 두 번 울린다(0392 3절 5) — 셋째 줄이 서기 시작한 뒤, 어두워지기 전에.
    #[test]
    fn the_bell_tolls_exactly_twice_with_the_third_line() {
        assert_eq!(count(bell), 2);
        assert!(BELLS_AT[0] > LINES_AT[2] && BELLS_AT[1] < DARK_AT);
        assert!(BELLS_AT[1] - BELLS_AT[0] >= 2.0, "two tolls, not one");
    }

    /// 글 세 줄은 하나씩 서고(앞 줄이 다 선 뒤에 다음 줄), 선 줄은 끝까지 남는다. 처음에는 아무 글도 없다.
    #[test]
    fn the_three_lines_stand_one_after_another_and_stay() {
        assert_eq!(lines(0.0), [0.0; 3]);
        for i in 1..3 {
            assert!(LINES_AT[i] >= LINES_AT[i - 1] + LINE_FADE + 1.0);
            let at = lines(LINES_AT[i]);
            assert_eq!(at[i - 1], 1.0);
            assert_eq!(at[i], 0.0);
        }
        assert_eq!(lines(END), [1.0; 3]);
        // 셋째 줄을 읽을 틈이 있다.
        assert!(DARK_AT - (LINES_AT[2] + LINE_FADE) >= 3.0);
    }

    /// 빛은 손에서 먼저 풀리고, 그 뒤에 빛깔이 뿌리를 오른다 — 둘 다 어두워지기 전에 그친다. 끝은 다 어두운 때다.
    #[test]
    fn light_leaves_the_hand_then_colour_climbs_and_the_end_is_dark() {
        assert!(count(mote) >= 10 && count(climb) >= 8);
        assert!(MOTES.0 < CLIMB.0 && MOTES.1 < DARK_AT && CLIMB.1 < DARK_AT);
        assert_eq!(dark(DARK_AT), 0.0);
        assert_eq!(dark(END), 1.0);
        assert!(done(END) && !done(END - DT));
        assert_eq!(bars(0.0), 0.0);
        assert_eq!(bars(BARS_IN), 1.0);
    }
}
