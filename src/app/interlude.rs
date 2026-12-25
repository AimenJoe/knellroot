//! 싸움 화면의 연출 칸(0251 R5): 시간이 흐르며 세계를 멈추거나 빈 입력으로 흘리는 장면 다섯 — 뿌리 굴 전환(0174)·마지막 핵의
//! 반응(0216 W3)·쓰러짐(0175)·깨어나는 첫 장면(0171)·꺼진 화로에 불이 붙는 순간(0171).
//!
//! 예전에는 앱에 칸이 다섯 따로 있었고(`passage`·`echo`·`fall`·`wake`·`kindle`), 무엇이 먼저인지는 `tick_play` 머리의 if 차례에만
//! 있었다. 이제 한 칸(`Option<Interlude>`)이라 둘이 함께 돌 수 없고, 한 틱의 일은 순수한 `Interlude::step`이 `Beat`로 말한다 —
//! 앱(`App::tick_interlude`)은 그대로 한다(소리·카메라·월드·장면). 각 장면의 시간표는 제 모듈(`descent`·`core_echo`·`fall`·`wake`)에 그대로.
use crate::input::Actions;

/// 꺼진 화로에 불이 붙고 창이 열리기까지(초) — 붙는 것을 본 뒤에 창이 화면을 덮는다.
pub const KINDLE_TIME: f32 = 1.5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Interlude {
    /// 지역 사이 뿌리 굴(0174) — 아무 버튼 = 건너뛰기, 다 어두운 순간에 지역을 바꾼다.
    Passage(crate::descent::Passage),
    /// 마지막 핵의 반응(0216 W3): 지난 초 — 세계가 멈춘 채 잔상·먼 종소리 → 끝 장면.
    Echo {
        t: f32,
        /// 마른 우물 곁의 핵(0390 7절 끝) — 우물 안을 들여다보느라 조금 더 길다.
        well: bool,
    },
    /// 우물 안을 들여다본다(0390 7절 끝 → 0392 4절: 엔딩이 아니라 내려가는 길목의 그림): 지난 초 — 마른 우물 곁의 핵을 거둔 뒤
    /// 세계가 멈춘 채 우물 바닥에 물이 잠깐 고이고, 끝나면 그대로 싸움 화면(내려가는 길이 열려 있다). 잔상 · 종소리는 없다 — 그것은
    /// 마지막 핵의 것이다.
    Gaze(f32),
    /// 쓰러짐(0175) — 다 어두울 때 쉼터 곁으로, 일어나는 동안만 건너뛴다.
    Fall(crate::fall::Fall),
    /// 깨어나는 첫 장면(0171) — 멈춤 버튼(터치는 싸움 버튼 자리) = 건너뛰기.
    Wake(crate::wake::Wake),
    /// 꺼진 화로에 불이 붙는 순간(0171): 남은 초.
    Kindle(f32),
    /// 엔딩 장면(0392 3절 4 · 5 — 쥔 손을 편 뒤): 지난 초. 세계는 빈 입력으로 흐르고(빛이 뿌리로 스민다), 글 세 줄과 종 두 번 →
    /// 크레딧. 멈춤 버튼(터치는 건너뛰기 안내를 짚는다 — 앱이 `Input::skip`으로) = 건너뛰기: 어두워지는 끝 구간으로 넘어간다.
    LetGo(f32),
    /// "성소에 들다"(0262 — 서막 숲 끝에서 한 번): 다 어두울 때 지역을 성소로, 높이 보는 카메라·몇 걸음·이름 카드. 멈춤 버튼 = 건너뛰기.
    Arrive(crate::arrive::Arrive),
}

/// 이 틱에 세계를 어떻게 하나.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Hold {
    /// 건드리지 않는다(굴 — 그동안 월드는 그리지도 않는다).
    #[default]
    Untouched,
    /// 멈춘다: 보간이 지난 틱과 이번 틱 사이를 오가지 않게 서 있는 자리로 + 카메라만 따라간다(히트스톱과 같다).
    Freeze,
    /// 빈 입력으로 한 틱 흘린다(방랑자는 서 있다).
    Idle,
    /// 성소 쪽(북, 월드 −z)으로 이 세기만큼 걷는 입력으로 한 틱(0262 "성소에 들다" — 앱이 지금 입력 기준의 스틱으로 바꾼다).
    Walk(f32),
    /// 빈 입력으로 한 틱 + 스테이지도 한 틱(화로 곁 — 불이 붙는 동안 쉼터가 빛난다).
    IdleStage,
}

/// 연출이 끝나며 앱이 할 일.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Then {
    #[default]
    Nothing,
    /// 쓰러짐의 어둠 속: 쉼터 곁으로 옮긴다(`App::rise_after_fall`) — 연출은 남는다(일어나는 몫).
    Rise,
    /// 화로의 창을 연다.
    Hearth,
    /// 끝 장면으로.
    Ending,
    /// 깨어나는 장면이 끝났다 — 기록에 적는다.
    Woke,
    /// 엔딩 장면이 끝났다 — 크레딧을 연다(`Scene::Credits { then: AfterCredits::Ending }`).
    Credits,
}

/// 한 틱의 일(앱이 이 차례로 한다: 카메라 당김 → 시작 글 붙잡기 → 지역 바꾸기 → 소리 → 세계 → 당김 풀기 → 끝의 일).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Beat {
    /// 카메라 당김(`Camera::close`)을 이 값으로(세계를 움직이기 전에).
    pub close: Option<f32>,
    /// 스테이지의 시작 글을 붙잡아 둔다(깨어나는 동안 흐르지 않게).
    pub hold_intro: bool,
    /// 지역을 바꾼다(닿을 지역, 오르는 길인가) — 굴이 다 어두운 순간.
    pub cross: Option<(usize, bool)>,
    /// 서막 숲에서 성소로(0262) — 다 어두운 순간. 기록 `prologue`도 그때.
    pub arrive: bool,
    pub sound: Option<crate::sfx::Id>,
    /// 쓰러진 뒤 일어날 때 발목의 갈색 잔뿌리가 풀린다(0315 K6 — 앱이 `Fx::rootlets`).
    pub rootlets: bool,
    /// 엔딩 장면의 빛(0392 3절 4 — 그림만): 손에서 빛 한 알이 풀려 뿌리로 간다 · 뿌리에서 빛깔의 고리가 오른다.
    pub mote: bool,
    pub climb: bool,
    pub hold: Hold,
    /// 세계를 움직인 뒤 당김을 푼다(0).
    pub release_close: bool,
    pub then: Then,
}

/// 건너뛰기에 쓰는 누름과 장치(깨어나는 장면은 터치일 때만 싸움 버튼도 건너뛴다).
#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    pub actions: Actions,
    pub touch: bool,
    /// 화면의 건너뛰기 안내를 짚었다(엔딩 장면 — 크레딧과 같은 손).
    pub skip: bool,
}

impl Interlude {
    /// 한 틱. 돌려주는 것: 다음 틱의 연출(끝났으면 None)과 이 틱의 일.
    pub fn step(self, input: Input, dt: f32) -> (Option<Interlude>, Beat) {
        let a = &input.actions;
        let any = a.attack || a.jump || a.dodge || a.confirm || a.pause;
        match self {
            Interlude::Passage(mut p) => {
                if any {
                    p.skip();
                }
                let tick = p.step(dt);
                let beat = Beat {
                    cross: tick.swap.then_some((p.to, p.up)),
                    sound: tick.bell.then_some(crate::sfx::Id::Knell),
                    ..Beat::default()
                };
                ((!tick.done).then_some(Interlude::Passage(p)), beat)
            }
            Interlude::Echo { t, well } => {
                let beat = Beat {
                    hold: Hold::Freeze,
                    sound: crate::core_echo::bell(t, dt).then_some(crate::sfx::Id::Knell),
                    ..Beat::default()
                };
                let t = t + dt;
                if crate::core_echo::done(t, well) {
                    (
                        None,
                        Beat {
                            then: Then::Ending,
                            ..beat
                        },
                    )
                } else {
                    (Some(Interlude::Echo { t, well }), beat)
                }
            }
            Interlude::LetGo(t) => {
                use crate::letgo;
                let beat = Beat {
                    hold: Hold::Idle,
                    sound: letgo::bell(t, dt).then_some(crate::sfx::Id::Bell),
                    mote: letgo::mote(t, dt),
                    climb: letgo::climb(t, dt),
                    ..Beat::default()
                };
                // 건너뛰기(멈춤 버튼 · 안내를 짚음 — 공격 · 뒤로 같은 손은 넘기지 않는다: 마지막 입력을 막 뗀 손이다): 뚝 끊지
                // 않고 어두워지는 끝 구간으로.
                let t = if a.pause || input.skip {
                    t.max(letgo::DARK_AT)
                } else {
                    t
                } + dt;
                if letgo::done(t) {
                    (
                        None,
                        Beat {
                            then: Then::Credits,
                            ..beat
                        },
                    )
                } else {
                    (Some(Interlude::LetGo(t)), beat)
                }
            }
            Interlude::Gaze(t) => {
                let beat = Beat {
                    hold: Hold::Freeze,
                    ..Beat::default()
                };
                // 아무 버튼 = 건너뛰기: 카메라가 제자리로 돌아오는 끝 구간으로 넘어간다(뚝 끊지 않는다 — 화면이 튄다).
                let t = if any {
                    t.max(crate::core_echo::GAZE_BACK_AT)
                } else {
                    t
                };
                let t = t + dt;
                (
                    (!crate::core_echo::done(t, true)).then_some(Interlude::Gaze(t)),
                    beat,
                )
            }
            Interlude::Fall(mut fl) => {
                if any {
                    fl.skip();
                }
                let cue = fl.tick(dt);
                let beat = Beat {
                    sound: cue.rumble.then_some(crate::sfx::Id::Wake),
                    rootlets: cue.rootlets,
                    close: Some(fl.close()),
                    hold: if fl.moved() { Hold::Idle } else { Hold::Freeze },
                    ..Beat::default()
                };
                if cue.moved {
                    (
                        Some(Interlude::Fall(fl)),
                        Beat {
                            then: Then::Rise,
                            ..beat
                        },
                    )
                } else if cue.done || fl.done() {
                    (
                        None,
                        Beat {
                            release_close: true,
                            ..beat
                        },
                    )
                } else {
                    (Some(Interlude::Fall(fl)), beat)
                }
            }
            Interlude::Wake(mut wk) => {
                if a.pause || (input.touch && (a.attack || a.jump || a.dodge)) {
                    wk.skip();
                }
                let cue = wk.tick(dt);
                let done = cue == crate::wake::Cue::Done;
                let beat = Beat {
                    sound: (cue == crate::wake::Cue::Bell).then_some(crate::sfx::Id::Knell),
                    close: Some(wk.close()),
                    hold_intro: true,
                    hold: Hold::Idle,
                    release_close: done,
                    then: if done { Then::Woke } else { Then::Nothing },
                    ..Beat::default()
                };
                ((!wk.done()).then_some(Interlude::Wake(wk)), beat)
            }
            Interlude::Arrive(mut ar) => {
                if a.pause || (input.touch && (a.attack || a.jump || a.dodge)) {
                    ar.skip();
                }
                let cue = ar.tick(dt);
                let beat = Beat {
                    arrive: cue.swap,
                    sound: cue.bell.then_some(crate::sfx::Id::Knell),
                    hold: Hold::Walk(ar.walk()),
                    ..Beat::default()
                };
                ((!ar.done()).then_some(Interlude::Arrive(ar)), beat)
            }
            Interlude::Kindle(left) => {
                let left = left - dt;
                let beat = Beat {
                    hold: Hold::IdleStage,
                    ..Beat::default()
                };
                if left <= 0.0 {
                    (
                        None,
                        Beat {
                            then: Then::Hearth,
                            ..beat
                        },
                    )
                } else {
                    (Some(Interlude::Kindle(left)), beat)
                }
            }
        }
    }

    /// 세로로 든 폰(0082)이면 이 연출은 이 틱을 쉬고 멈춤 창이 먼저인가 — 깨어나는 장면만(예전 차례 그대로: 다른 연출은 세로여도 흐른다).
    /// 세계가 멈춘(또는 보기만 하는) 그림인가 — 그동안 알림 · 목표 화살 · 말풍선 · 적 체력 막대 · 조준점 · 터치 버튼이 물러난다
    /// (`App::still_picture`): 우물 들여다보기 · 마지막 핵의 반응 · 엔딩 장면(0392 3절 — 버튼도 알림도 없다).
    pub fn still(&self) -> bool {
        match self {
            Interlude::Gaze(_) | Interlude::Echo { .. } | Interlude::LetGo(_) => true,
            Interlude::Wake(_)
            | Interlude::Arrive(_)
            | Interlude::Fall(_)
            | Interlude::Passage(_)
            | Interlude::Kindle(_) => false,
        }
    }

    pub fn waits_for_landscape(&self) -> bool {
        matches!(self, Interlude::Wake(_) | Interlude::Arrive(_))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tuning::TICK_DT;

    fn run(mut i: Interlude, input: Input, max: usize) -> (Vec<Beat>, Option<Interlude>) {
        let mut beats = Vec::new();
        for _ in 0..max {
            let (next, b) = i.step(input, TICK_DT);
            beats.push(b);
            match next {
                Some(n) => i = n,
                None => return (beats, None),
            }
        }
        (beats, Some(i))
    }

    fn press(f: impl Fn(&mut Actions)) -> Input {
        let mut a = Actions::default();
        f(&mut a);
        Input {
            actions: a,
            touch: false,
            skip: false,
        }
    }

    /// 굴: 지역은 한 번만, 다 어두운 순간에 바꾸고, 세계는 건드리지 않는다. 아무 버튼이나 건너뛴다(더 빨리 끝난다).
    #[test]
    fn a_passage_swaps_once_leaves_the_world_alone_and_any_button_hurries_it() {
        let p = crate::descent::Passage::new(1, false, 0, 40);
        let (beats, left) = run(Interlude::Passage(p), Input::default(), 100_000);
        assert!(left.is_none(), "the passage ends");
        assert_eq!(beats.iter().filter(|b| b.cross.is_some()).count(), 1);
        assert!(beats
            .iter()
            .all(|b| b.hold == Hold::Untouched && b.then == Then::Nothing));
        let (skipped, _) = run(Interlude::Passage(p), press(|a| a.jump = true), 100_000);
        assert!(
            skipped.len() < beats.len(),
            "{} < {}",
            skipped.len(),
            beats.len()
        );
        assert_eq!(skipped.iter().filter(|b| b.cross.is_some()).count(), 1);
    }

    /// 핵의 반응: 세계는 멈추고, 종은 한 번, 끝나면 끝 장면.
    #[test]
    fn the_core_echo_freezes_rings_once_and_ends_in_the_ending() {
        let (beats, left) = run(
            Interlude::Echo {
                t: 0.0,
                well: false,
            },
            Input::default(),
            100_000,
        );
        assert!(left.is_none());
        assert!(beats.iter().all(|b| b.hold == Hold::Freeze));
        assert_eq!(beats.iter().filter(|b| b.sound.is_some()).count(), 1);
        assert_eq!(beats.last().unwrap().then, Then::Ending);
        assert_eq!(beats.iter().filter(|b| b.then != Then::Nothing).count(), 1);
    }

    /// 길목의 그림(0392 4절): 우물을 들여다보는 동안 세계는 멈추고 소리는 없다. 끝나면 아무 일 없이 싸움 화면으로 돌아간다.
    #[test]
    fn gazing_into_the_well_freezes_and_then_just_ends() {
        let (beats, left) = run(Interlude::Gaze(0.0), Input::default(), 100_000);
        assert!(left.is_none());
        assert!(beats.iter().all(|b| b.hold == Hold::Freeze));
        assert!(beats.iter().all(|b| b.sound.is_none()));
        assert!(beats.iter().all(|b| b.then == Then::Nothing));
        let secs = beats.len() as f32 * TICK_DT;
        assert!((secs - crate::core_echo::WELL_TIME).abs() < 0.05, "{secs}");
        assert!(!Interlude::Gaze(0.0).waits_for_landscape());
    }

    /// 0392 3절 4 · 5: 엔딩 장면이 앱에 시키는 것은 **소리와 빛뿐**이다 — 종 두 번(다른 소리 없음), 손에서 풀리는 빛, 뿌리를 오르는
    /// 빛깔. 지역을 바꾸지도, 기록에 적을 일(`Then::Woke` · `arrive`)을 내지도 않는다: 기록의 핵 · 성장 · 잔불은 이 장면이 건드릴 길이
    /// 없다(`step`은 기록을 받지 않는다). 끝나면 크레딧 하나(`Then::Credits`)다.
    #[test]
    fn the_ending_scene_gives_only_two_bells_and_light_then_the_credits() {
        let (beats, left) = run(Interlude::LetGo(0.0), Input::default(), 60 * 60);
        assert!(left.is_none(), "the scene ends by itself");
        let secs = beats.len() as f32 * TICK_DT;
        assert!((secs - crate::letgo::END).abs() < 0.1, "{secs}");
        let bells = beats.iter().filter_map(|b| b.sound).collect::<Vec<_>>();
        assert_eq!(bells, [crate::sfx::Id::Bell; 2]);
        assert!(beats.iter().filter(|b| b.mote).count() >= 10);
        assert!(beats.iter().filter(|b| b.climb).count() >= 8);
        let (last, rest) = beats.split_last().unwrap();
        assert_eq!(last.then, Then::Credits);
        for b in rest.iter().chain([last]) {
            assert!(b.hold == Hold::Idle && b.cross.is_none() && !b.arrive && !b.rootlets);
            assert!(b.close.is_none() && !b.hold_intro && !b.release_close);
        }
        assert!(rest.iter().all(|b| b.then == Then::Nothing));
    }

    /// 엔딩 장면은 멈춤 버튼 · 건너뛰기 안내를 짚음으로만 넘어간다 — 공격 · 뒤로 · 확인 같은 손은 넘기지 않는다(마지막 입력을 막 뗀
    /// 손이다). 넘겨도 뚝 끊기지 않고 어두워지는 끝 구간(2.5초)을 지나 크레딧으로 간다 — 종은 그때 울리지 않는다.
    #[test]
    fn only_pause_or_the_skip_notice_skips_the_ending_scene() {
        let fight = press(|a| {
            a.attack = true;
            a.attack_held = true;
            a.back = true;
            a.confirm = true;
            a.dodge = true;
            a.jump = true;
        });
        let (n, _) = run(Interlude::LetGo(0.0), fight, 60 * 60);
        assert!((n.len() as f32 * TICK_DT - crate::letgo::END).abs() < 0.1);
        let tail = crate::letgo::END - crate::letgo::DARK_AT;
        for skip in [
            press(|a| a.pause = true),
            Input {
                skip: true,
                ..Input::default()
            },
        ] {
            let (first, next) = run(Interlude::LetGo(2.0), skip, 1);
            assert!(matches!(next, Some(Interlude::LetGo(t)) if t >= crate::letgo::DARK_AT));
            assert!(first[0].sound.is_none());
            let (rest, left) = run(next.unwrap(), Input::default(), 60 * 60);
            assert!(left.is_none());
            assert!((rest.len() as f32 * TICK_DT - tail).abs() < 0.1);
            assert!(rest.iter().all(|b| b.sound.is_none()));
            assert_eq!(rest.last().unwrap().then, Then::Credits);
        }
    }

    /// 엔딩 장면은 멈춘 그림이다(0392 3절 — 버튼도 알림도 없다): 알림 · 목표 화살 · 말풍선 · 체력 막대 · 조준점 · 터치 버튼이
    /// 물러나는 장면의 목록(`still`)에 든다 — 깨어남 · 닿음 · 쓰러짐은 제 덮개가 따로 걷는다.
    #[test]
    fn the_ending_scene_is_a_still_picture_with_no_buttons_or_notices() {
        assert!(Interlude::LetGo(0.0).still());
        assert!(Interlude::Gaze(0.0).still());
        assert!(Interlude::Echo {
            t: 0.0,
            well: false
        }
        .still());
        assert!(!Interlude::Kindle(1.0).still());
        assert!(!Interlude::LetGo(0.0).waits_for_landscape());
    }

    /// 들여다보기는 아무 버튼으로 건너뛴다 — 뚝 끊기지 않고 카메라가 돌아오는 끝 구간(1초)만 남는다. 이미 그 구간이면 그대로 간다.
    #[test]
    fn any_button_skips_the_gaze_to_its_way_back() {
        let press = Input {
            actions: Actions {
                attack: true,
                ..Actions::default()
            },
            touch: false,
            skip: false,
        };
        let (next, beat) = Interlude::Gaze(0.5).step(press, TICK_DT);
        assert_eq!(beat.hold, Hold::Freeze);
        let Some(Interlude::Gaze(t)) = next else {
            panic!("the way back still plays")
        };
        assert!(
            (t - (crate::core_echo::GAZE_BACK_AT + TICK_DT)).abs() < 1e-5,
            "{t}"
        );
        let (beats, left) = run(Interlude::Gaze(t), Input::default(), 100_000);
        assert!(left.is_none());
        let secs = beats.len() as f32 * TICK_DT;
        assert!(secs < 1.05, "only the way back is left: {secs}");
        // 끝 구간에서 누르면 뒤로 가지 않는다.
        let late = crate::core_echo::WELL_TIME - 0.2;
        let (next, _) = Interlude::Gaze(late).step(press, TICK_DT);
        assert_eq!(next, Some(Interlude::Gaze(late + TICK_DT)));
    }

    /// 쓰러짐: 옮기기 전에는 세계가 멈추고(방랑자만 무너진다), 쉼터 곁으로 한 번 옮긴 뒤로는 흐른다. 끝나면 당김을 푼다.
    #[test]
    fn a_fall_freezes_until_it_moves_once_then_lets_the_world_run() {
        let (beats, left) = run(
            Interlude::Fall(crate::fall::Fall::default()),
            Input::default(),
            100_000,
        );
        assert!(left.is_none());
        let rise = beats
            .iter()
            .position(|b| b.then == Then::Rise)
            .expect("moves once");
        assert_eq!(beats.iter().filter(|b| b.then == Then::Rise).count(), 1);
        assert!(
            beats[..rise].iter().all(|b| b.hold == Hold::Freeze),
            "the world waits while the roots close in"
        );
        assert!(
            beats[rise + 1..].iter().all(|b| b.hold == Hold::Idle),
            "then rises by the hearth"
        );
        assert!(beats.last().unwrap().release_close);
        assert!(beats.iter().all(|b| b.close.is_some()));
        // 0315 K6: 일어나는 동안 한 번, 쉼터 곁으로 옮긴 뒤에.
        let loose: Vec<usize> = (0..beats.len()).filter(|&i| beats[i].rootlets).collect();
        assert_eq!(loose.len(), 1, "the rootlets loosen once");
        assert!(loose[0] > rise, "by the hearth, after the move");
    }

    /// 깨어나는 장면: 시작 글을 붙잡고 세계는 빈 입력으로 흐른다. 키보드의 공격은 건너뛰지 않고, 멈춤 버튼은 건너뛴다.
    /// 터치(버튼이 걷혀 있다)는 싸움 버튼 자리 어디든 건너뛴다. 끝나는 틱에 한 번 "깨었다".
    #[test]
    fn waking_skips_on_pause_and_on_touch_fight_buttons_only() {
        let w = Interlude::Wake(crate::wake::Wake::default());
        let (plain, left) = run(w, Input::default(), 100_000);
        assert!(left.is_none());
        assert!(plain.iter().all(|b| b.hold_intro && b.hold == Hold::Idle));
        assert_eq!(plain.iter().filter(|b| b.then == Then::Woke).count(), 1);
        assert_eq!(plain.last().unwrap().then, Then::Woke);
        let (keys, _) = run(w, press(|a| a.attack = true), 100_000);
        assert_eq!(keys.len(), plain.len(), "a keyboard attack does not skip");
        let (paused, _) = run(w, press(|a| a.pause = true), 100_000);
        assert!(paused.len() < plain.len());
        let touch = Input {
            touch: true,
            skip: false,
            ..press(|a| a.attack = true)
        };
        let (touched, _) = run(w, touch, 100_000);
        assert!(touched.len() < plain.len());
        assert!(w.waits_for_landscape());
        assert!(!Interlude::Echo {
            t: 0.0,
            well: false,
        }
        .waits_for_landscape());
    }

    /// 성소에 들다(0262): 지역은 한 번만 바꾸고(다 어두운 순간), 세계는 걷는 입력으로 흐른다. 멈춤 버튼이 건너뛴다.
    #[test]
    fn arriving_swaps_once_walks_the_world_and_skips_on_pause() {
        let a = Interlude::Arrive(crate::arrive::Arrive::default());
        let (plain, left) = run(a, Input::default(), 100_000);
        assert!(left.is_none());
        assert_eq!(plain.iter().filter(|b| b.arrive).count(), 1);
        assert!(plain.iter().all(|b| matches!(b.hold, Hold::Walk(_))));
        // 0265: 아치 앞의 종 · 성소의 종.
        assert_eq!(plain.iter().filter(|b| b.sound.is_some()).count(), 2);
        let (keys, _) = run(a, press(|a| a.attack = true), 100_000);
        assert_eq!(keys.len(), plain.len(), "a keyboard attack does not skip");
        let (paused, _) = run(a, press(|a| a.pause = true), 100_000);
        assert!(paused.len() < plain.len());
        assert_eq!(paused.iter().filter(|b| b.arrive).count(), 1);
        assert!(a.waits_for_landscape());
    }

    /// 불 붙는 순간: 세계와 스테이지가 흐르고, `KINDLE_TIME` 뒤에 한 번 화로의 창.
    #[test]
    fn kindling_runs_the_stage_then_opens_the_hearth_once() {
        let (beats, left) = run(Interlude::Kindle(KINDLE_TIME), Input::default(), 10_000);
        assert!(left.is_none());
        assert!(beats.iter().all(|b| b.hold == Hold::IdleStage));
        assert_eq!(beats.iter().filter(|b| b.then == Then::Hearth).count(), 1);
        let ticks = (KINDLE_TIME / TICK_DT).round() as usize;
        assert!(
            beats.len().abs_diff(ticks) <= 1,
            "{} ≈ {ticks}",
            beats.len()
        );
    }
}
