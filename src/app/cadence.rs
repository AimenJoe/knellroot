//! 프레임 박자(0337): 잰 프레임 시간을 화면의 박자에 맞춰 고른다.
//!
//! 화면은 고른 간격(60Hz면 16.67ms)으로 그림을 바꾸는데, 우리가 재는 프레임 시간은 그 둘레에서 흔들린다 — 재는 때가 프레임
//! 들머리(브라우저면 rAF 콜백이 불린 때)라 몇 ms씩 이르거나 늦고, 웹의 시계는 1ms 눈금이다. 누적기 + 보간(0173)은 흔들린 시간을
//! 그대로 걸음에 옮긴다: 6m/s로 걷는 쿼터뷰는 화면 전체가 한 프레임에 9px쯤 흐르는데, 시간이 2ms 흔들리면 그 걸음이 1px 넘게
//! 들쭉날쭉하다 — 화면 전체가 고르게 흐르는 시점에서만 눈에 띈다(숄더뷰의 앞으로 걷기는 흐름이 고르지 않아 묻힌다).
//!
//! 규칙(순수 — 시험 아래):
//! 1. **박자**는 지난 `RING` 프레임의 짧은 쪽(아래 넷째 몫) 둘레 무리의 평균이다 — 60Hz든 120Hz든, 30fps로 묶인 화면이든 그 기기의 것.
//! 2. 지난 프레임의 거의 전부(`SURE`)가 박자의 정수배 둘레(`NEAR`)에 있으면 화면이 박자로 돈다고 본다: 이번 프레임도 그렇다면
//!    잰 값 대신 **가장 가까운 정수배**를 쓴다(놓친 프레임은 두 박자). 박자가 서지 않으면(수직 동기가 꺼졌다 · 프레임이 박자의
//!    `NEAR` 넘게 들쭉날쭉) 잰 값 그대로 — 그보다 작은 들쭉날쭉은 재는 흔들림과 가를 수 없어 고른 박자로 본다.
//! 3. 잰 값과 쓴 값의 차는 빚(`carry`)에 쌓아 프레임마다 조금씩(`BLEED`) 갚는다 — 게임의 시간은 벽시계에서 한 박자 넘게 벗어나지 않는다.

/// 박자를 보는 프레임 수(≈ 0.5초).
const RING: usize = 32;
/// 박자의 정수배에서 이만큼(박자의 몫) 안이면 박자 위다.
const NEAR: f32 = 0.3;
/// 지난 `RING` 중 이만큼이 박자 위면 화면이 박자로 돈다고 본다.
const SURE: usize = 29;
/// 프레임마다 갚는 빚의 몫.
const BLEED: f32 = 0.05;
/// 이보다 긴 프레임(가려진 탭 · 굽기)은 박자를 재는 데 넣지 않는다(초 — `tuning::MAX_FRAME_DT`와 같다).
const LONG: f32 = 0.1;

pub(super) struct Cadence {
    ring: [f32; RING],
    n: usize,
    at: usize,
    carry: f32,
}

impl Default for Cadence {
    fn default() -> Self {
        Cadence {
            ring: [0.0; RING],
            n: 0,
            at: 0,
            carry: 0.0,
        }
    }
}

impl Cadence {
    /// 잰 프레임 시간(초)을 받아 누적기에 넣을 시간을 돌려준다.
    pub(super) fn step(&mut self, raw: f32) -> f32 {
        // 긴 멈춤 뒤: 빚을 지우고 그대로(앱이 상한으로 자른다).
        if !(raw > 0.0 && raw < LONG) {
            self.carry = 0.0;
            return raw.max(0.0);
        }
        self.ring[self.at] = raw;
        self.at = (self.at + 1) % RING;
        self.n = (self.n + 1).min(RING);
        let target = match self.beat() {
            Some(beat) => on_beat(raw, beat).unwrap_or(raw),
            None => raw,
        };
        self.carry += raw - target;
        let pay = self.carry * BLEED;
        self.carry -= pay;
        (target + pay).max(0.0)
    }

    /// 화면의 박자(초) — 지난 프레임들이 박자로 돌았을 때만.
    pub(super) fn beat(&self) -> Option<f32> {
        if self.n < RING {
            return None;
        }
        let mut s = self.ring;
        s.sort_by(f32::total_cmp);
        let seed = s[RING / 4];
        let (sum, k) = s
            .iter()
            .filter(|v| (**v - seed).abs() <= seed * NEAR)
            .fold((0.0, 0), |(a, k), v| (a + v, k + 1));
        let beat = sum / k.max(1) as f32;
        let sure = s.iter().filter(|v| on_beat(**v, beat).is_some()).count();
        (sure >= SURE).then_some(beat)
    }
}

/// `raw`가 박자의 정수배(한 박자부터) 둘레에 있으면 그 정수배.
fn on_beat(raw: f32, beat: f32) -> Option<f32> {
    let k = (raw / beat).round();
    (k >= 1.0 && (raw - k * beat).abs() <= beat * NEAR).then_some(k * beat)
}

#[cfg(test)]
mod tests {
    use super::*;

    const HZ60: f32 = 1.0 / 60.0;

    /// 0..1의 고른 난수(시험용 — 같은 씨앗은 같은 줄).
    fn noise(seed: &mut u32) -> f32 {
        *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (*seed >> 8) as f32 / (1u32 << 24) as f32
    }

    /// 60Hz 화면에서 프레임 들머리가 ±`jitter`초 흔들릴 때 잰 프레임 시간들(시각의 차라 합은 벽시계와 같다).
    fn jittered(n: usize, beat: f32, jitter: f32, seed: u32) -> Vec<f32> {
        let mut s = seed;
        let mut last = 0.0;
        (1..=n)
            .map(|i| {
                let t = i as f32 * beat + (noise(&mut s) * 2.0 - 1.0) * jitter;
                let d = t - last;
                last = t;
                d
            })
            .collect()
    }

    fn spread(v: &[f32]) -> f32 {
        let m = v.iter().sum::<f32>() / v.len() as f32;
        (v.iter().map(|x| (x - m) * (x - m)).sum::<f32>() / v.len() as f32).sqrt()
    }

    /// 화면은 고르게 도는데 재는 때가 2ms씩 흔들린다: 누적기에 들어가는 시간은 그 흔들림의 1/4도 안 된다 — 쿼터뷰의 화면 흐름
    /// (걸음 = 속도 × 이 시간)이 고르다.
    #[test]
    fn a_jittery_clock_on_a_steady_screen_comes_out_even() {
        let raw = jittered(600, HZ60, 0.002, 7);
        let mut c = Cadence::default();
        let out: Vec<f32> = raw.iter().map(|d| c.step(*d)).collect();
        let (a, b) = (spread(&raw[RING..]), spread(&out[RING..]));
        assert!(a > 0.001, "the test clock should jitter: {a}");
        assert!(b < a * 0.25, "raw spread {a} → {b}");
        for d in &out[RING..] {
            assert!((d - HZ60).abs() < 0.001, "{d}");
        }
    }

    /// 웹의 1ms 눈금 시계(16 · 17 · 17ms …)도 한 박자로 고른다.
    #[test]
    fn a_millisecond_clock_comes_out_as_one_beat() {
        let mut c = Cadence::default();
        let mut last = 0.0f32;
        let mut out = Vec::new();
        for i in 1..=300 {
            let t = (i as f32 * 1000.0 / 60.0).floor() / 1000.0;
            out.push(c.step(t - last));
            last = t;
        }
        for d in &out[RING..] {
            assert!((d - HZ60).abs() < 0.0002, "{d}");
        }
    }

    /// 놓친 프레임은 두 박자다 — 잰 값이 30ms든 36ms든.
    #[test]
    fn a_missed_frame_counts_as_two_beats() {
        let mut c = Cadence::default();
        for _ in 0..RING {
            c.step(HZ60);
        }
        for late in [0.030, 0.036] {
            let d = c.step(late);
            assert!((d - 2.0 * HZ60).abs() < 0.0005, "{late} → {d}");
            for _ in 0..RING {
                c.step(HZ60);
            }
        }
    }

    /// 게임의 시간은 벽시계에서 벗어나지 않는다: 만 프레임을 지나도 차는 한 박자 안이다(흔들림 · 놓친 프레임이 섞여도).
    #[test]
    fn game_time_never_drifts_from_the_wall_clock() {
        let mut raw = jittered(10_000, HZ60, 0.002, 11);
        let mut s = 3;
        for d in raw.iter_mut() {
            if noise(&mut s) < 0.05 {
                *d += HZ60;
            }
        }
        let mut c = Cadence::default();
        let (mut wall, mut game) = (0.0f64, 0.0f64);
        for d in &raw {
            wall += *d as f64;
            game += c.step(*d) as f64;
            assert!((wall - game).abs() < HZ60 as f64, "{wall} vs {game}");
        }
    }

    /// 박자가 없는 화면(수직 동기가 꺼졌다 — 프레임이 10ms와 15.5ms 둘레를 오간다)은 잰 값 그대로 쓴다.
    #[test]
    fn a_screen_without_a_beat_keeps_the_measured_time() {
        let mut c = Cadence::default();
        let mut s = 5;
        for i in 0..300 {
            let d = if i % 2 == 0 { 0.010 } else { 0.0155 } + noise(&mut s) * 0.0004;
            assert_eq!(c.step(d), d);
        }
        assert!(c.beat().is_none());
    }

    /// 주사율이 바뀌면(60 → 120Hz 화면으로 창을 옮겼다) 반 초 안에 새 박자를 잡는다.
    #[test]
    fn a_new_refresh_rate_is_picked_up_within_the_ring() {
        let mut c = Cadence::default();
        for _ in 0..100 {
            c.step(HZ60);
        }
        let fast = 1.0 / 120.0;
        let mut last = 0.0;
        for _ in 0..RING + 4 {
            last = c.step(fast + 0.0004);
        }
        assert!((c.beat().unwrap() - (fast + 0.0004)).abs() < 1e-5);
        assert!((last - fast).abs() < 0.0006, "{last}");
    }

    /// 긴 멈춤(가려진 탭에서 돌아옴)은 그대로 지나가고 박자를 흐트러뜨리지 않는다.
    #[test]
    fn a_long_pause_passes_through_and_leaves_the_beat_alone() {
        let mut c = Cadence::default();
        for _ in 0..RING {
            c.step(HZ60);
        }
        assert_eq!(c.step(2.5), 2.5);
        assert_eq!(c.step(0.0), 0.0);
        assert!((c.step(HZ60 + 0.002) - HZ60).abs() < 0.0003);
    }

    /// 30fps로 묶인 화면(절전 · 무거운 기기)은 그 간격이 박자다.
    #[test]
    fn a_screen_held_at_thirty_keeps_its_own_beat() {
        let raw = jittered(200, 2.0 * HZ60, 0.003, 13);
        let mut c = Cadence::default();
        let out: Vec<f32> = raw.iter().map(|d| c.step(*d)).collect();
        for d in &out[RING..] {
            assert!((d - 2.0 * HZ60).abs() < 0.001, "{d}");
        }
    }
}
