//! 화질 지킴이(0333): 기기가 프레임을 지키지 못하면 화면의 덤을 차례로 내려놓는다.
//!
//! 규칙은 셋이다(순수 — 시험이 붙는다):
//! 1. **느린가**는 1초(60프레임) 창의 다듬은 평균으로 본다 — 가장 긴 여섯 프레임(굽기 · 쓰레기 모으기의 튐)은 버린다.
//!    우리 코드(CPU)가 프레임의 대부분이면 화소를 줄여도 소용없으니 느린 것으로 세지 않는다.
//! 2. 느린 창이 셋 이어지면 한 단계 내린다 — 화소 수가 큰 것부터, 그림이 달라지는 것은 뒤에.
//! 3. **내려서 나아지지 않으면 되돌리고 멈춘다.** 30Hz로 묶인 화면 · 절전 모드 · CPU가 느린 기기는 화질을 내려도 프레임이 그대로다 —
//!    그런 기기의 그림을 까닭 없이 깎지 않는다.
//! 5. **박자를 놓치는 것도 느린 것이다(0337).** 수직 동기 아래의 프레임 간격은 화면 박자의 정수배뿐이라, 조금 버거운 기기는 평균이
//!    아니라 "가끔 한 박자를 건너뛰는 것"으로 드러난다 — 60Hz 화면에서 프레임의 1/3을 놓쳐도 다듬은 평균은 21ms 아래다(긴 여섯을
//!    버리니까). 그 건너뜀은 화면 전체가 고르게 흐르는 쿼터뷰에서 끊김으로 보인다. 그래서 창마다 **놓친 프레임**(그 기기의 여느
//!    프레임의 1.5배를 넘긴 것 — 우리 코드가 길었던 프레임 · 튐은 빼고)을 세어, 넷부터 느린 창이다. 내린 값도 그것으로 잰다:
//!    평균이 10% 줄지 않아도 놓친 프레임이 반으로 줄면 나아진 것이다.
//! 4. **지나가는 느림에 속지 않는다.** 켠 직후 몇 초(셰이더 · 캐시가 데워지는 동안)는 세지 않고, 내린 단계에 남은 뒤 한 번은 도로
//!    올려 본다 — 올려도 프레임을 지키면 느림은 지나간 것이었다. 올려 본 것이 버거우면 다음 올려 보기는 두 배 뒤로 미룬다(0367 —
//!    수직 동기 아래에서는 남는 힘을 잴 수 없다. 올렸다 내렸다 하는 것이 프레임이 조금 낮은 것보다 거슬리지만, 무거운 싸움 하나가
//!    한 판 내내 굵은 도트를 남기는 것은 더 거슬린다). 올려서 지키면 남은 단계도 같은 간격으로 마저 올려 본다.
//!
//! 앱이 프레임마다 `frame`을 부르고, 렌더러는 `Quality`만 읽는다.

/// 화질 단계 — 아래로 갈수록 내려놓은 것이 많다.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default)]
pub enum Quality {
    /// 다 켠다.
    #[default]
    Full,
    /// 2배로 그리기를 끈다(월드 패스의 화소가 1/4 — 가장자리가 조금 거칠어진다).
    Plain,
    /// 화면 공간의 덤을 끈다: 맞닿은 곳의 그늘 · 불빛 그림자 · 싸움의 빛 · 화면 밀기.
    Lean,
    /// 돌과 흙의 결 · 금까지 끈다(옛 민짜 면).
    Bare,
    /// 도트를 한 배 굵게(0336 — 정수 배율을 하나 올려 내부 해상도를 낮춘다: 1080줄 화면이면 540줄 → 360줄, 화소 수 4/9).
    /// 그림의 얼굴이 달라지는 단 하나의 걸음이라 맨 끝이다.
    Coarse,
}

impl Quality {
    /// 한 단계 아래. `doubled`가 거짓이면(이 화면은 2배로 그리지 않는다 — 배율 1) `Plain`은 아무것도 바꾸지 않으니 건너뛴다:
    /// 바뀌는 것이 없는 걸음을 재면 "내려도 그대로다"로 읽혀 지킴이가 스스로 멈춘다(0333 — 720줄 화면에서 실제로 그랬다).
    /// `coarsens`가 거짓이면(이 화면은 더 굵게 그릴 수 없다 — 줄 수의 바닥 · 연구소에서 끔) `Coarse`도 같은 까닭으로 건너뛴다.
    const fn down(self, doubled: bool, coarsens: bool) -> Option<Quality> {
        match self {
            Quality::Full if doubled => Some(Quality::Plain),
            Quality::Full | Quality::Plain => Some(Quality::Lean),
            Quality::Lean => Some(Quality::Bare),
            Quality::Bare if coarsens => Some(Quality::Coarse),
            Quality::Bare | Quality::Coarse => None,
        }
    }

    const fn up(self, doubled: bool) -> Quality {
        match self {
            Quality::Full | Quality::Plain => Quality::Full,
            Quality::Lean if doubled => Quality::Plain,
            Quality::Lean => Quality::Full,
            Quality::Bare => Quality::Lean,
            Quality::Coarse => Quality::Bare,
        }
    }

    /// 이 단계에서 남는 것 — 렌더러는 이것만 읽는다.
    pub const fn keeps(self) -> Keeps {
        let (ssaa, extras, grain, fine) = match self {
            Quality::Full => (true, true, true, true),
            Quality::Plain => (false, true, true, true),
            Quality::Lean => (false, false, true, true),
            Quality::Bare => (false, false, false, true),
            Quality::Coarse => (false, false, false, false),
        };
        Keeps {
            ssaa,
            extras,
            grain,
            fine,
        }
    }

    /// 개발 줄에 적는 숫자(0 = 다).
    pub const fn step(self) -> u8 {
        match self {
            Quality::Full => 0,
            Quality::Plain => 1,
            Quality::Lean => 2,
            Quality::Bare => 3,
            Quality::Coarse => 4,
        }
    }
}

/// 한 단계에서 남는 것.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Keeps {
    /// 2배로 그리기.
    pub ssaa: bool,
    /// 화면 공간의 덤(맞닿은 곳의 그늘 · 불빛 그림자 · 싸움의 빛 · 화면 밀기).
    pub extras: bool,
    /// 돌과 흙의 결 · 금.
    pub grain: bool,
    /// 고른 도트 크기(거짓이면 한 배 굵게 — 0336).
    pub fine: bool,
}

/// 한 창의 프레임 수(≈ 1초).
pub const WINDOW: usize = 60;
/// 창에서 버리는 가장 긴 프레임의 수(튐).
const TRIM: usize = 6;
/// 이보다 길면 느리다(ms — 48fps 아래. 60Hz 화면에서 프레임을 다섯에 하나 넘게 놓칠 때).
pub const SLOW_MS: f32 = 21.0;
/// 우리 코드가 프레임의 이만큼을 넘으면 CPU가 묶은 것이다 — 화소를 줄여도 소용없다.
const CPU_SHARE: f32 = 0.7;
/// 지킬 박자의 바닥(ms — 60fps): 더 빠른 화면(120Hz)에서 60fps 위를 쫓아 화질을 내리지 않는다.
const BEAT_MS: f32 = 1000.0 / 60.0;
/// 그 기기의 여느 프레임(창의 아래 넷째 몫 — 바닥은 `BEAT_MS`)의 이 배를 넘긴 프레임은 박자를 놓친 것이다.
const LATE: f32 = 1.5;
/// 여느 프레임의 이 배를 넘긴 것은 놓친 박자가 아니라 튐이다(굽기 · 쓰레기 모으기 · 다른 탭 — 화소와 상관없다).
const HITCH: f32 = 3.5;
/// 한 창에서 이만큼 놓치면 느린 창이다(60프레임에 넷 — 초에 네 번의 끊김).
const LATE_FRAMES: f32 = 4.0;
/// 내린 뒤 놓친 프레임이 앞의 이 몫 아래면 "나아졌다".
const LATE_GAIN: f32 = 0.5;
/// 켠 뒤 세지 않는 창의 수(데워지는 동안).
const WARMUP: u8 = 5;
/// 느린 창이 이만큼 이어지면 내린다.
const SLOW_WINDOWS: u8 = 3;
/// 내린 뒤의 프레임이 앞의 이 몫 아래여야 "나아졌다"(10% 넘게 줄어야 한다 — 재는 흔들림보다 크게).
const GAIN: f32 = 0.9;
/// 내린 뒤 · 올려 본 뒤 재는 창의 수.
const TRIAL_WINDOWS: u8 = 2;
/// 내린 단계에서 프레임을 지킨 창이 이만큼 쌓이면 한 번 올려 본다(≈ 30초).
const PROBE_AFTER: u8 = 30;
/// 올려 본 것이 버거울 때마다 다음 올려 보기를 두 배 뒤로 미루되, 이보다 늦추지는 않는다(≈ 4분 — 0367).
const PROBE_MAX: u8 = 240;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Phase {
    /// 지켜본다: 이어진 느린 창의 수 · 그 창들의 합 · 올려 보기까지 남은 창(올려 볼 것이 없으면 없음).
    Watch {
        slow: u8,
        sum: Load,
        probe: Option<u8>,
    },
    /// 막 내렸다: 창 하나는 버린다(앞 단계의 프레임이 섞여 있다).
    Settle { before: Load },
    /// 내린 것이 값을 하는지 잰다.
    Trial { before: Load, n: u8, sum: Load },
    /// 한 단계 올려 보는 중(첫 창은 버린다).
    Recheck { settled: bool, n: u8, sum: Load },
    /// 더 바꾸지 않는다.
    Locked,
}

const WATCH: Phase = Phase::Watch {
    slow: 0,
    sum: Load::NONE,
    probe: None,
};

/// 창들의 짐: 다듬은 평균 프레임 간격(ms)과 놓친 프레임의 수 — 더해 가다 창의 수로 나눈다.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Load {
    frame: f32,
    late: f32,
}

impl Load {
    const NONE: Load = Load {
        frame: 0.0,
        late: 0.0,
    };

    fn add(self, w: Window) -> Load {
        Load {
            frame: self.frame + w.frame,
            late: self.late + w.late,
        }
    }

    fn over(self, n: u8) -> Load {
        let n = n.max(1) as f32;
        Load {
            frame: self.frame / n,
            late: self.late / n,
        }
    }

    /// 프레임을 못 지키나(올려 본 뒤 — 까닭은 묻지 않는다).
    fn slow(self) -> bool {
        self.frame > SLOW_MS || self.late >= LATE_FRAMES
    }

    /// 내린 것이 값을 했나: 평균이 `GAIN` 아래로 줄었거나, 놓치던 프레임이 반 아래로 줄었다.
    fn pays(self, before: Load) -> bool {
        self.frame <= before.frame * GAIN
            || (before.late >= LATE_FRAMES && self.late <= before.late * LATE_GAIN)
    }
}

/// 한 창의 요약.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Window {
    /// 다듬은 평균 프레임 간격(ms).
    pub frame: f32,
    /// 평균 우리 코드(ms).
    pub cpu: f32,
    /// 박자를 놓친 프레임의 수(0337 — 우리 코드가 길었던 프레임은 뺀다).
    pub late: f32,
}

pub struct Governor {
    level: Quality,
    phase: Phase,
    /// 데워지는 동안 남은 창.
    warm: u8,
    /// 다음 올려 보기까지 기다릴 창(0367 — 올려 본 것이 버거울 때마다 두 배, `PROBE_MAX`까지).
    probe_wait: u8,
    /// 이 화면이 2배로 그리나(`Renderer::doubles` — 아니면 `Plain`을 건너뛴다).
    doubled: bool,
    /// 이 화면이 도트를 한 배 굵게 그릴 수 있나(`Renderer::coarsens` — 아니면 `Coarse`를 건너뛴다).
    coarsens: bool,
    frames: [f32; WINDOW],
    /// 프레임마다 그 간격을 만든 우리 코드(ms — 지난 프레임의 것: 간격은 지난 프레임의 일이 끝나고 화면에 오르기까지다).
    work: [f32; WINDOW],
    last_cpu: f32,
    cpu: f32,
    n: usize,
    clean: bool,
    /// 지난 창의 놓친 프레임(개발 줄).
    late: f32,
}

impl Default for Governor {
    fn default() -> Self {
        Governor {
            level: Quality::Full,
            phase: WATCH,
            warm: WARMUP,
            probe_wait: PROBE_AFTER,
            doubled: true,
            coarsens: true,
            frames: [0.0; WINDOW],
            work: [0.0; WINDOW],
            last_cpu: 0.0,
            cpu: 0.0,
            n: 0,
            clean: true,
            late: 0.0,
        }
    }
}

impl Governor {
    pub fn level(&self) -> Quality {
        self.level
    }

    /// 이 화면이 2배로 그리는지 알린다(프레임마다 — 창 크기 · 연구소 값으로 바뀐다).
    pub fn set_doubled(&mut self, on: bool) {
        self.doubled = on;
    }

    /// 이 화면이 도트를 한 배 굵게 그릴 수 있는지 알린다(프레임마다).
    pub fn set_coarsens(&mut self, on: bool) {
        self.coarsens = on;
    }

    /// 지난 창(60프레임)에서 박자를 놓친 프레임의 수(개발 줄 — 0337).
    pub fn late(&self) -> f32 {
        self.late
    }

    /// 더 바꾸지 않기로 했나(개발 줄).
    pub fn locked(&self) -> bool {
        self.phase == Phase::Locked
    }

    /// 프레임 하나: 지난 프레임부터의 간격 · 이 프레임의 우리 코드(ms) · 잴 만한 프레임인가(월드를 새로 그렸고, 쉬는 상한에 묶이지
    /// 않았고, 창이 보인다). 단계가 바뀌면 새 단계를 돌려준다.
    pub fn frame(&mut self, gap_ms: f32, cpu_ms: f32, clean: bool) -> Option<Quality> {
        self.clean &= clean;
        self.frames[self.n] = gap_ms;
        self.work[self.n] = std::mem::replace(&mut self.last_cpu, cpu_ms);
        self.cpu += cpu_ms;
        self.n += 1;
        if self.n < WINDOW {
            return None;
        }
        let clean = std::mem::replace(&mut self.clean, true);
        let late = missed(&self.frames, &self.work);
        let w = Window {
            frame: trimmed(&mut self.frames),
            cpu: std::mem::take(&mut self.cpu) / WINDOW as f32,
            late,
        };
        self.n = 0;
        self.late = late;
        if self.phase == Phase::Locked {
            return None;
        }
        // 잴 만하지 않은 창(메뉴 · 쉬는 프레임이 섞였다)은 어느 단계에서도 세지 않는다 — 지켜보던 느린 창의 줄만 끊긴다.
        if !clean {
            if let Phase::Watch { probe, .. } = self.phase {
                self.phase = Phase::Watch {
                    slow: 0,
                    sum: Load::NONE,
                    probe,
                };
            }
            return None;
        }
        if self.warm > 0 {
            self.warm -= 1;
            return None;
        }
        let before = self.level;
        self.phase = self.window(w);
        (self.level != before).then_some(self.level)
    }

    /// 잴 만한 창 하나를 보고 다음 걸음을 정한다(규칙 2 · 3 · 4).
    fn window(&mut self, w: Window) -> Phase {
        match self.phase {
            Phase::Locked => Phase::Locked,
            Phase::Watch { probe, .. } if !slow_window(w) => match probe {
                // 내린 단계에서 프레임을 오래 지켰다: 한 번 올려 본다.
                Some(left) if left <= 1 => {
                    self.level = self.level.up(self.doubled);
                    Phase::Recheck {
                        settled: false,
                        n: 0,
                        sum: Load::NONE,
                    }
                }
                Some(left) => Phase::Watch {
                    slow: 0,
                    sum: Load::NONE,
                    probe: Some(left - 1),
                },
                None => WATCH,
            },
            Phase::Watch { slow, sum, probe } if slow + 1 < SLOW_WINDOWS => Phase::Watch {
                slow: slow + 1,
                sum: sum.add(w),
                probe,
            },
            Phase::Watch { sum, .. } => match self.level.down(self.doubled, self.coarsens) {
                Some(next) => {
                    self.level = next;
                    Phase::Settle {
                        before: sum.add(w).over(SLOW_WINDOWS),
                    }
                }
                // 내려놓을 것이 없다.
                None => Phase::Locked,
            },
            Phase::Settle { before } => Phase::Trial {
                before,
                n: 0,
                sum: Load::NONE,
            },
            Phase::Trial { before, n, sum } => {
                let (n, sum) = (n + 1, sum.add(w));
                if n < TRIAL_WINDOWS {
                    Phase::Trial { before, n, sum }
                } else if sum.over(n).pays(before) {
                    Phase::Watch {
                        slow: 0,
                        sum: Load::NONE,
                        probe: Some(self.probe_wait),
                    }
                } else {
                    // 나아지지 않았다: 이 기기를 묶은 것은 화소가 아니다 — 되돌리고 멈춘다.
                    self.level = self.level.up(self.doubled);
                    Phase::Locked
                }
            }
            Phase::Recheck { settled: false, .. } => Phase::Recheck {
                settled: true,
                n: 0,
                sum: Load::NONE,
            },
            Phase::Recheck { settled, n, sum } => {
                let (n, sum) = (n + 1, sum.add(w));
                if n < TRIAL_WINDOWS {
                    Phase::Recheck { settled, n, sum }
                } else {
                    // 올려도 프레임을 지키면 그대로 둔다(느림은 지나간 것이었다). 다시 느려졌으면 도로 내리고, 다음 올려 보기를
                    // 두 배 뒤로 미룬다(0367). 아직 다 켜지 않았으면 다시 지켜보다 올려 본다.
                    if sum.over(n).slow() {
                        if let Some(back) = self.level.down(self.doubled, self.coarsens) {
                            self.level = back;
                        }
                        self.probe_wait = self.probe_wait.saturating_mul(2).min(PROBE_MAX);
                    }
                    Phase::Watch {
                        slow: 0,
                        sum: Load::NONE,
                        probe: (self.level != Quality::Full).then_some(self.probe_wait),
                    }
                }
            }
        }
    }
}

/// 느린 창인가: 프레임이 길고 그 긴 까닭이 우리 코드가 아니다, 또는 박자를 자주 놓친다(0337).
fn slow_window(w: Window) -> bool {
    (w.frame > SLOW_MS && w.cpu < w.frame * CPU_SHARE) || w.late >= LATE_FRAMES
}

/// 박자를 놓친 프레임의 수(0337): 그 기기의 여느 프레임(창의 아래 넷째 몫 — 60fps보다 빠르면 `BEAT_MS`)의 `LATE`배를 넘긴 것.
/// 그 간격을 만든 우리 코드(`work`)가 박자의 `CPU_SHARE`를 넘긴 프레임과 `HITCH`배를 넘긴 튐은 세지 않는다 — 화소를 줄여도 그대로다.
/// 늘 느린 기기(30Hz로 묶인 화면 · 고르게 20ms)는 여느 프레임이 곧 그 간격이라 놓친 것이 없다 — 평균의 규칙이 본다.
fn missed(frames: &[f32; WINDOW], work: &[f32; WINDOW]) -> f32 {
    let mut sorted = *frames;
    sorted.sort_by(f32::total_cmp);
    let beat = sorted[WINDOW / 4].max(BEAT_MS);
    frames
        .iter()
        .zip(work)
        .filter(|(gap, cpu)| {
            **gap > beat * LATE && **gap < beat * HITCH && **cpu < beat * CPU_SHARE
        })
        .count() as f32
}

/// 가장 긴 `TRIM`개를 뺀 평균.
fn trimmed(frames: &mut [f32; WINDOW]) -> f32 {
    frames.sort_by(f32::total_cmp);
    let keep = &frames[..WINDOW - TRIM];
    keep.iter().sum::<f32>() / keep.len() as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 기기를 흉내 낸다: 창 `n`개 동안 프레임 간격이 그때의 화질 단계로 정해진다(우리 코드는 `cpu`ms). 그 사이 바뀐 단계들을 돌려준다.
    fn sim(g: &mut Governor, n: usize, cpu: f32, gap: impl Fn(Quality) -> f32) -> Vec<Quality> {
        (0..n * WINDOW)
            .filter_map(|_| g.frame(gap(g.level()), cpu, true))
            .collect()
    }

    /// 수직 동기 아래의 기기를 흉내 낸다(60Hz): 프레임 간격은 16.7ms이고, 그때의 화질 단계에서 `every(단계)`째 프레임마다 한 박자를
    /// 놓친다(33.3ms — 0이면 놓치지 않는다). 그 사이 바뀐 단계들을 돌려준다.
    fn vsync(
        g: &mut Governor,
        n: usize,
        cpu: f32,
        every: impl Fn(Quality) -> usize,
    ) -> Vec<Quality> {
        (0..n * WINDOW)
            .filter_map(|i| {
                let k = every(g.level());
                let gap = if k > 0 && i % k == k - 1 { 33.3 } else { 16.7 };
                g.frame(gap, cpu, true)
            })
            .collect()
    }

    /// `sim`처럼 돌리되, 단계가 바뀐 창의 번호(0부터)도 함께 돌려준다.
    fn sim_at(
        g: &mut Governor,
        n: usize,
        cpu: f32,
        gap: impl Fn(Quality) -> f32,
    ) -> Vec<(usize, Quality)> {
        (0..n * WINDOW)
            .filter_map(|i| g.frame(gap(g.level()), cpu, true).map(|q| (i / WINDOW, q)))
            .collect()
    }

    /// 데워진 뒤의 지킴이.
    fn awake() -> Governor {
        let mut g = Governor::default();
        assert!(sim(&mut g, WARMUP as usize, 4.0, |_| 16.7).is_empty());
        g
    }

    #[test]
    fn a_device_that_holds_its_frames_keeps_everything() {
        let mut g = awake();
        assert!(sim(&mut g, 30, 4.0, |_| 16.7).is_empty());
        // 48fps 언저리(20ms)도 그대로 둔다.
        assert!(sim(&mut g, 30, 4.0, |_| 20.0).is_empty());
        assert_eq!(g.level(), Quality::Full);
    }

    #[test]
    fn the_first_seconds_are_not_counted() {
        // 켠 직후의 느림(셰이더가 데워지는 동안)은 세지 않는다.
        let mut g = Governor::default();
        assert!(sim(&mut g, WARMUP as usize + 2, 4.0, |_| 40.0).is_empty());
        assert_eq!(sim(&mut g, 1, 4.0, |_| 40.0), vec![Quality::Plain]);
    }

    #[test]
    fn a_fill_bound_device_steps_down_and_the_gain_survives_the_recheck() {
        // 2배 그리기가 버거운 기기: 다 켜면 30ms, 2배 그리기를 끄면 17ms.
        let device = |q: Quality| if q == Quality::Full { 30.0 } else { 17.0 };
        let mut g = awake();
        // 느린 창 둘로는 내리지 않는다.
        assert!(sim(&mut g, 2, 4.0, device).is_empty());
        assert_eq!(sim(&mut g, 1, 4.0, device), vec![Quality::Plain]);
        // 30초쯤 뒤 올려 보고(다시 30ms) 도로 내린다. 올려 본 것이 버거울 때마다 다음 올려 보기는 두 배 뒤로 — 4분에서 멈춘다(0367).
        use Quality::{Full, Plain};
        assert_eq!(
            sim_at(&mut g, 600, 4.0, device),
            [
                (32, Full),
                (35, Plain),
                (95, Full),
                (98, Plain),
                (218, Full),
                (221, Plain),
                (461, Full),
                (464, Plain)
            ]
        );
        assert_eq!(g.level(), Plain);
    }

    #[test]
    fn a_passing_slowness_is_given_back() {
        // 처음 몇 초만 느렸다(다른 탭 · 열). 내린 뒤로는 무엇을 켜도 17ms다.
        let mut g = awake();
        assert_eq!(sim(&mut g, 3, 4.0, |_| 30.0), vec![Quality::Plain]);
        assert_eq!(sim(&mut g, 60, 4.0, |_| 17.0), vec![Quality::Full]);
        assert!(sim(&mut g, 200, 4.0, |_| 17.0).is_empty());
        assert_eq!(g.level(), Quality::Full);
    }

    #[test]
    fn a_step_that_buys_nothing_is_taken_back_for_good() {
        // 30Hz로 묶인 화면: 무엇을 내려도 33ms다.
        let mut g = awake();
        assert_eq!(sim(&mut g, 3, 4.0, |_| 33.3), vec![Quality::Plain]);
        assert_eq!(sim(&mut g, 3, 4.0, |_| 33.3), vec![Quality::Full]);
        assert!(g.locked());
        assert!(sim(&mut g, 60, 4.0, |_| 33.3).is_empty());
        assert_eq!(g.level(), Quality::Full);
    }

    #[test]
    fn a_screen_that_never_draws_twice_skips_the_step_that_changes_nothing() {
        // 720줄 화면(배율 1): 2배로 그리지 않으니 `Plain`은 `Full`과 같은 그림 · 같은 값이다. 덤을 끄면 30ms → 17ms.
        let device = |q: Quality| if q >= Quality::Lean { 17.0 } else { 30.0 };
        // 건너뛰지 않으면: 바뀐 것이 없는 걸음을 "내려도 그대로"로 읽고 멈춘다 — 덤은 끝내 못 내린다.
        let mut blind = awake();
        assert_eq!(
            sim(&mut blind, 6, 4.0, device),
            vec![Quality::Plain, Quality::Full]
        );
        assert!(blind.locked());
        // 화면을 알면: 첫 걸음이 덤이고, 올려 볼 때도 `Plain`을 거치지 않는다.
        let mut g = awake();
        g.set_doubled(false);
        assert_eq!(sim(&mut g, 3, 4.0, device), vec![Quality::Lean]);
        assert_eq!(
            sim(&mut g, 60, 4.0, device),
            vec![Quality::Full, Quality::Lean]
        );
        assert!(sim(&mut g, 30, 4.0, device).is_empty());
        assert_eq!(g.level(), Quality::Lean);
        // 오르내림은 서로 거꾸로다(두 화면 다).
        for doubled in [true, false] {
            for coarsens in [true, false] {
                let mut q = Quality::Full;
                while let Some(next) = q.down(doubled, coarsens) {
                    assert_eq!(next.up(doubled), q);
                    q = next;
                }
                let floor = if coarsens {
                    Quality::Coarse
                } else {
                    Quality::Bare
                };
                assert_eq!(q, floor);
            }
        }
    }

    #[test]
    fn the_last_step_trades_dot_size_for_frames_only_after_every_extra_is_gone() {
        // 덤을 다 내려놓아도 느린 기기: 마지막에 도트를 굵게 해서(화소 4/9) 프레임을 지킨다.
        let device = |q: Quality| match q {
            Quality::Coarse => 18.0,
            other => 60.0 * 0.8f32.powi(other.step() as i32),
        };
        let mut g = awake();
        assert_eq!(
            sim(&mut g, 40, 4.0, device),
            vec![
                Quality::Plain,
                Quality::Lean,
                Quality::Bare,
                Quality::Coarse
            ]
        );
        assert!(!g.locked());
        assert!(!Quality::Coarse.keeps().fine && Quality::Bare.keeps().fine);
        // 굵게 그릴 수 없는 화면(줄 수의 바닥 · 연구소에서 끔)은 `Bare`가 바닥이다 — 바뀌는 것이 없는 걸음을 재지 않는다.
        let mut g = awake();
        g.set_coarsens(false);
        assert_eq!(
            sim(&mut g, 40, 4.0, device),
            vec![Quality::Plain, Quality::Lean, Quality::Bare]
        );
        assert!(g.locked());
        // 굵게 해도 나아지지 않으면(화소 탓이 아니다) 도트를 도로 돌려놓고 멈춘다.
        let stuck = |q: Quality| 60.0 * 0.8f32.powi(q.step().min(Quality::Bare.step()) as i32);
        let mut g = awake();
        let seen = sim(&mut g, 40, 4.0, stuck);
        assert_eq!(seen.last(), Some(&Quality::Bare));
        assert!(seen.contains(&Quality::Coarse) && g.locked());
    }

    #[test]
    fn it_walks_down_while_each_step_pays_and_stops_at_the_floor() {
        // 아주 약한 기기: 내릴 때마다 20%씩 줄지만 끝까지 느리다.
        let device = |q: Quality| 60.0 * 0.8f32.powi(q.step() as i32);
        let mut g = awake();
        let seen = sim(&mut g, 40, 4.0, device);
        assert_eq!(
            seen,
            vec![
                Quality::Plain,
                Quality::Lean,
                Quality::Bare,
                Quality::Coarse
            ]
        );
        assert!(g.locked());
    }

    #[test]
    fn each_step_down_only_lets_go_of_more() {
        let count = |q: Quality| {
            let k = q.keeps();
            k.ssaa as u8 + k.extras as u8 + k.grain as u8 + k.fine as u8
        };
        let mut q = Quality::Full;
        assert_eq!(count(q), 4);
        while let Some(next) = q.down(true, true) {
            assert_eq!(count(next) + 1, count(q));
            assert_eq!(next.up(true), q);
            assert_eq!(next.step(), q.step() + 1);
            q = next;
        }
        assert_eq!(q, Quality::Coarse);
        // 가장 먼저 내려놓는 것은 화소 수(2배 그리기)다 — 그림의 내용은 그대로. 도트의 크기는 맨 끝에야 건드린다.
        assert!(Quality::Bare.keeps().fine);
        assert!(!Quality::Plain.keeps().ssaa && Quality::Plain.keeps().extras);
    }

    #[test]
    fn slowness_of_our_own_code_is_not_answered_with_fewer_pixels() {
        // 프레임 30ms 가운데 25ms가 우리 코드(틱 · 정점 셈)다.
        let mut g = awake();
        assert!(sim(&mut g, 30, 25.0, |_| 30.0).is_empty());
        assert_eq!(g.level(), Quality::Full);
    }

    /// 0337: 2배 그리기가 조금 버거운 기기 — 다 켜면 여섯 프레임에 하나를 놓친다(창마다 열, 51fps). 다듬은 평균은 18ms라 옛 규칙은
    /// 끝내 가만있었다(쿼터뷰에서 걸을 때 화면 흐름이 끊긴다). 놓친 프레임을 세어 내리고, 내린 뒤 놓치지 않으니 그 단계에 머문다.
    #[test]
    fn a_device_that_keeps_missing_the_beat_steps_down_though_its_average_looks_fine() {
        let device = |q: Quality| if q == Quality::Full { 6 } else { 0 };
        let mut frames = [16.7; WINDOW];
        for k in (5..WINDOW).step_by(6) {
            frames[k] = 33.3;
        }
        assert_eq!(missed(&frames, &[4.0; WINDOW]), 10.0);
        assert!(trimmed(&mut frames) < SLOW_MS);
        let mut g = awake();
        assert!(vsync(&mut g, 2, 4.0, device).is_empty());
        assert_eq!(vsync(&mut g, 1, 4.0, device), vec![Quality::Plain]);
        assert_eq!(g.late(), 10.0);
        // 올려 보면 다시 놓친다 — 도로 내리고, 다음 올려 보기는 두 배 뒤다(0367).
        assert_eq!(
            vsync(&mut g, 60, 4.0, device),
            vec![Quality::Full, Quality::Plain]
        );
        assert!(vsync(&mut g, 30, 4.0, device).is_empty());
        assert_eq!((g.level(), g.late()), (Quality::Plain, 0.0));
    }

    /// 가끔 놓치는 것(창마다 셋)은 그대로 둔다 — 어느 기기나 그만큼은 놓친다.
    #[test]
    fn a_few_missed_beats_are_left_alone() {
        let mut g = awake();
        assert!(vsync(&mut g, 60, 4.0, |_| 20).is_empty());
        assert_eq!((g.level(), g.late()), (Quality::Full, 3.0));
    }

    /// 놓친 까닭이 우리 코드(그 프레임의 틱 · 정점 셈이 박자의 대부분)면 세지 않는다 — 화소를 줄여도 그 프레임은 그대로다.
    #[test]
    fn beats_missed_by_our_own_code_are_not_answered_with_fewer_pixels() {
        let mut g = awake();
        assert!(vsync(&mut g, 60, 13.0, |_| 6).is_empty());
        assert_eq!((g.level(), g.late()), (Quality::Full, 0.0));
    }

    /// 60fps보다 빠른 화면(120Hz)에서 프레임이 8.3ms와 16.7ms를 오가는 것은 놓친 것이 아니다 — 60fps 위를 쫓아 화질을 내리지 않는다.
    #[test]
    fn a_faster_screen_is_not_chased_above_sixty() {
        let mut g = awake();
        for i in 0..60 * WINDOW {
            let gap = if i % 3 == 0 { 16.7 } else { 8.3 };
            assert_eq!(g.frame(gap, 3.0, true), None);
        }
        assert_eq!((g.level(), g.late()), (Quality::Full, 0.0));
    }

    /// 내려도 놓치는 것이 반으로 줄지 않으면(여섯에 하나 → 일곱에 하나) 되돌리고 멈춘다 — 이 기기를 묶은 것은 화소가 아니다.
    #[test]
    fn a_step_that_does_not_halve_the_misses_is_taken_back_for_good() {
        let device = |q: Quality| if q == Quality::Full { 6 } else { 7 };
        let mut g = awake();
        assert_eq!(vsync(&mut g, 3, 4.0, device), vec![Quality::Plain]);
        assert_eq!(vsync(&mut g, 3, 4.0, device), vec![Quality::Full]);
        assert!(g.locked());
        // 멈춘 뒤에도 개발 줄의 수는 돈다.
        assert!(vsync(&mut g, 2, 4.0, device).is_empty());
        assert_eq!(g.late(), 10.0);
    }

    #[test]
    fn hitches_and_resting_frames_do_not_count() {
        let mut g = awake();
        // 초마다 여섯 프레임이 200ms로 튄다(굽기) — 다듬은 평균은 그대로 17ms.
        for _ in 0..10 {
            for k in 0..WINDOW {
                let gap = if k < TRIM { 200.0 } else { 17.0 };
                assert_eq!(g.frame(gap, 4.0, true), None);
            }
        }
        // 멈춤 창 · 숨은 창의 프레임(쉬는 상한 30fps)이 섞인 창은 느려도 세지 않는다 — 느린 창 둘 뒤에 끼면 줄이 끊긴다.
        assert!(sim(&mut g, 2, 4.0, |_| 30.0).is_empty());
        for _ in 0..WINDOW {
            assert_eq!(g.frame(33.3, 1.0, false), None);
        }
        assert!(sim(&mut g, 2, 4.0, |_| 30.0).is_empty());
        assert_eq!(g.level(), Quality::Full);
        assert_eq!(sim(&mut g, 1, 4.0, |_| 30.0), vec![Quality::Plain]);
    }

    /// 2차 QA(0367): 무거운 싸움 하나(화소가 버거운 1~2분)가 화질을 바닥(`Coarse` — 도트가 굵어진다)까지 내리고 그 싸움 안에서
    /// 올려 보기를 써 버려도, 싸움이 끝나 가벼운 장면으로 돌아오면 화질이 돌아온다.
    #[test]
    fn a_heavy_fight_that_ends_gives_the_quality_back() {
        let fight = |q: Quality| match q {
            Quality::Full => 40.0,
            Quality::Plain => 30.0,
            Quality::Lean => 24.0,
            Quality::Bare => 21.5,
            Quality::Coarse => 18.0,
        };
        let mut g = awake();
        let seen = sim(&mut g, 80, 4.0, fight);
        assert!(seen.contains(&Quality::Coarse), "{seen:?}");
        assert_eq!(g.level(), Quality::Coarse);
        // 싸움이 끝났다: 무엇을 켜도 16.7ms(60fps를 지킨다) — 10분.
        sim(&mut g, 600, 4.0, |_| 16.7);
        assert_eq!(g.level(), Quality::Full);
        assert!(!g.locked());
    }
}
