//! 0297 5(사장 "공격 캔슬 했을때는 공격 시각효과도 없어져야함"): 방랑자가 동작을 일찍 떠나면(구르기 · 점프로 끊거나 맞아서)
//! 그 동작의 사건이 낸 이펙트가 남지 않는다 — 늦게 뜰 표지 · 불똥은 버리고, 떠 있는 것은 짧게 꺼진다. 앱과 같은 차례
//! (`step` → `on_events` → `watch` → `tick` → `settle`)로 동작을 걸고 끊는다.
use super::*;
use crate::input::Actions;
use crate::skills::{Id as Sk, Loadout, Pick, Slot, Ult, IDS, ULTS};
use crate::tuning::{Tuning, TICK_DT};
use crate::weapons;

/// 앱의 한 틱(`App::tick_world`의 이펙트 차례). `hurt` = 이 틱에 맞았다고 친다(상태를 경직으로 — 맞아서 끊긴 동작).
fn tick(w: &mut World, fx: &mut Fx, a: &Actions, t: &Tuning, hurt: bool) -> Vec<Event> {
    let ev = w.step(a, t);
    if hurt {
        w.player.state = PState::Hurt { t: 0.0, dur: 0.35 };
    }
    fx.on_events(&ev, w);
    fx.watch(w, TICK_DT);
    let slow = if w.hitstop > 0.0 { 0.25 } else { 1.0 };
    fx.tick(TICK_DT * slow);
    let g = &*w;
    fx.settle(|p| g.ground_y(p));
    ev
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Leave {
    Dodge,
    Jump,
    Hurt,
}

struct Case {
    name: String,
    w: World,
    first: Actions,
    hold: Actions,
    held: usize,
    /// 이 사건이 보인 뒤에 끊는다(그 동작이 정말 나갔다).
    went: Box<dyn Fn(&Event) -> bool>,
    /// 이 사건이 보인 다음 틱에 한 번 누른다(교체 공격 — 맞힌 뒤의 바꾸기).
    then: Option<(fn(&Event) -> bool, Actions)>,
    leave: Leave,
}

/// 끊은 틱의 모습: 남은 표지(꼴 · 늦음 · 남은 수명 · 몸을 따름), 늦게 나올 불똥의 수, 끊기 전에 난 입자 가운데 0.1초 넘게 남는 것.
struct Left {
    went: bool,
    left: bool,
    marks: Vec<(String, f32, f32, bool)>,
    later: usize,
    parts: usize,
    /// 끊은 뒤에 새로 뜬 표지 · 불똥.
    born_after: usize,
}

fn short(k: &MarkKind) -> &'static str {
    match k {
        MarkKind::Ring { .. } => "ring",
        MarkKind::Streak { .. } => "streak",
        MarkKind::Shock { .. } => "shock",
        MarkKind::Cracks { .. } => "cracks",
        MarkKind::Converge { .. } => "converge",
        MarkKind::Slash { .. } => "slash",
        MarkKind::Ripple { .. } => "ripple",
    }
}

fn run(c: Case) -> Left {
    let t = Tuning::default();
    let Case {
        mut w,
        first,
        hold,
        held,
        went,
        then,
        leave,
        ..
    } = c;
    let mut fx = Fx::default();
    let ev = tick(&mut w, &mut fx, &first, &t, false);
    let mut seen = ev.iter().any(|e| went(e));
    let mut cue = then.is_some_and(|(f, _)| ev.iter().any(f));
    let mut k = 1;
    while !seen && k < 400 {
        let a = match then {
            Some((_, press)) if cue => press,
            _ if k < held => hold,
            _ => Actions::default(),
        };
        let ev = tick(&mut w, &mut fx, &a, &t, false);
        seen = ev.iter().any(|e| went(e));
        cue = then.is_some_and(|(f, _)| ev.iter().any(f));
        k += 1;
    }
    let mut out = Left {
        went: seen,
        left: false,
        marks: Vec::new(),
        later: 0,
        parts: 0,
        born_after: 0,
    };
    if !seen {
        return out;
    }
    let press = match leave {
        Leave::Dodge => Actions {
            dodge: true,
            ..Default::default()
        },
        Leave::Jump => Actions {
            jump: true,
            ..Default::default()
        },
        Leave::Hurt => Actions::default(),
    };
    for _ in 0..240 {
        let before: Vec<Part> = fx.parts.clone();
        tick(&mut w, &mut fx, &press, &t, leave == Leave::Hurt);
        let gone = matches!(
            w.player.state,
            PState::Dodge { .. } | PState::Jump { .. } | PState::Hurt { .. }
        );
        if gone {
            out.left = true;
            out.marks = fx
                .marks
                .iter()
                .map(|m| (short(&m.kind).into(), m.delay, m.life - m.age, m.follow))
                .collect();
            out.later = fx.later.len();
            out.parts = before.iter().filter(|p| p.life - p.age > 0.1).count();
            let waiting = fx.marks.iter().filter(|m| m.delay > 0.0).count() + fx.later.len();
            let _ = waiting;
            // 끊은 뒤 1.5초: 늦게 뜨는 것.
            let mut born = 0;
            for _ in 0..90 {
                let marks0 = fx.marks.iter().filter(|m| m.live()).count();
                let later0 = fx.later.len();
                tick(&mut w, &mut fx, &Actions::default(), &t, false);
                let marks1 = fx.marks.iter().filter(|m| m.live()).count();
                born += marks1.saturating_sub(marks0) + later0.saturating_sub(fx.later.len());
            }
            out.born_after = born;
            return out;
        }
    }
    out
}

/// 쓸 수 있는 것을 든다(골든의 `arm_for`와 같은 차례).
fn arm_for(w: &mut World, id: Sk) {
    let def = id.def();
    if def.fits(w.grip()) {
        return;
    }
    w.set_shield(Some(crate::shield::Id::Pilgrim));
    if def.fits(w.grip()) {
        return;
    }
    w.set_shield(None);
    for arm in weapons::IDS {
        w.set_weapon(arm);
        if def.fits(w.grip()) {
            return;
        }
    }
    panic!("{id:?} fits nothing");
}

/// 화면 위(-z)를 보는 방랑자 + 앞의 세워 둔 튼튼한 적 하나(겨눌 것이 있어야 나가는 스킬이 있다).
fn yard() -> World {
    let mut w = World::new("test", 30.0);
    w.player.facing = std::f32::consts::PI;
    w.spawn_mob(vec3(0.0, 0.0, -2.2));
    for e in &mut w.enemies {
        e.hp = 10_000;
        e.max_hp = 10_000;
        e.state = crate::enemy::EState::Recover { t: -1000.0 };
    }
    w
}

fn skill_world(id: Sk) -> World {
    let mut w = yard();
    arm_for(&mut w, id);
    let other = if id == Sk::Whirl { Sk::Cut } else { Sk::Whirl };
    w.set_skills(Loadout {
        slots: [
            Slot {
                id,
                rank: 1,
                pick: Pick::A,
            },
            Slot {
                id: other,
                rank: 0,
                pick: Pick::A,
            },
        ],
        ult: 1,
        great: Ult::Upend,
    });
    w
}

fn ult_world(u: Ult) -> World {
    let mut w = yard();
    let arm = weapons::IDS
        .into_iter()
        .find(|i| i.class().is_some_and(|c| c.def().great == u))
        .unwrap_or(weapons::Id::Sword);
    w.set_weapon(arm);
    w.set_skills(Loadout {
        slots: [Sk::Whirl, Sk::Cut].map(|id| Slot {
            id,
            rank: 1,
            pick: Pick::A,
        }),
        ult: 1,
        great: u,
    });
    w.player.skill.gauge = 1.0;
    w
}

fn cases() -> Vec<Case> {
    let mut out = Vec::new();
    let none = Actions::default();
    let attack = Actions {
        attack: true,
        attack_held: true,
        ..Default::default()
    };
    let attack_held = Actions {
        attack_held: true,
        ..Default::default()
    };
    // 평타 → 구르기(종류마다 첫 무기).
    for arm in weapons::IDS {
        if arm.class().is_none() && arm != weapons::Id::Fists {
            continue;
        }
        let mut w = yard();
        w.set_weapon(arm);
        out.push(Case {
            name: format!("light.{arm:?}"),
            w,
            first: Actions {
                attack: true,
                ..Default::default()
            },
            hold: none,
            held: 0,
            went: Box::new(|e| matches!(e, Event::Swing)),
            then: None,
            leave: Leave::Dodge,
        });
    }
    // 강공격: 다 모은 뒤 구르기 · 강타가 나간 뒤 구르기.
    let mut w = yard();
    w.set_weapon(weapons::Id::Sword);
    out.push(Case {
        name: "charge.Sword".into(),
        w,
        first: attack,
        hold: attack_held,
        held: 400,
        went: Box::new(|e| matches!(e, Event::Charged)),
        then: None,
        leave: Leave::Dodge,
    });
    // RB(종류마다): 톡 → 구르기 · 점프.
    for arm in weapons::IDS {
        for leave in [Leave::Dodge, Leave::Jump] {
            let mut w = yard();
            w.set_weapon(arm);
            out.push(Case {
                name: format!("rb.{arm:?}.{leave:?}"),
                w,
                first: Actions {
                    cast: true,
                    cast_held: true,
                    ..Default::default()
                },
                hold: none,
                held: 0,
                went: Box::new(|e| matches!(e, Event::Cast { .. } | Event::Throw)),
                then: None,
                leave,
            });
        }
    }
    // 들이받기 → 구르기.
    let mut w = yard();
    w.set_weapon(weapons::Id::Sword);
    w.set_shield(Some(crate::shield::Id::Pilgrim));
    w.player.facing = 0.0;
    out.push(Case {
        name: "rush".into(),
        w,
        first: Actions {
            parry: true,
            parry_held: true,
            ..Default::default()
        },
        hold: Actions {
            parry_held: true,
            ..Default::default()
        },
        held: 70,
        went: Box::new(|e| matches!(e, Event::Rush { .. })),
        then: None,
        leave: Leave::Dodge,
    });
    // 스킬 → 구르기 · 점프 · 맞음.
    for id in IDS {
        for leave in [Leave::Dodge, Leave::Jump, Leave::Hurt] {
            out.push(Case {
                name: format!("skill.{id:?}.{leave:?}"),
                w: skill_world(id),
                first: Actions {
                    skill1: true,
                    ..Default::default()
                },
                hold: none,
                held: 0,
                went: Box::new(move |e| matches!(e, Event::Skill { id: i, .. } if *i == id)),
                then: None,
                leave,
            });
        }
    }
    // 큰 기술 → 구르기(터진 뒤).
    for u in ULTS {
        out.push(Case {
            name: format!("ult.{u:?}.Dodge"),
            w: ult_world(u),
            first: Actions {
                ult: true,
                ..Default::default()
            },
            hold: none,
            held: 0,
            went: Box::new(|e| {
                matches!(
                    e,
                    Event::Ult { .. }
                        | Event::Flurry { .. }
                        | Event::LineCut { .. }
                        | Event::GreatBell { .. }
                        | Event::Blizzard { .. }
                        | Event::ArrowRain { .. }
                        | Event::GaleThrust { .. }
                        | Event::AmbushStab { .. }
                        | Event::TempestSweep { .. }
                        | Event::GrovePulse { .. }
                        | Event::PalmBlow { .. }
                        | Event::PricePulse { .. }
                )
            }),
            then: None,
            leave: Leave::Dodge,
        });
    }
    // 교체 공격 → 구르기: 검으로 맞힌 직후 망치로 바꿔 든다.
    let mut w = yard();
    w.set_weapon(weapons::Id::Sword);
    w.set_sub(Some(weapons::Id::Hammer));
    out.push(Case {
        name: "swap.Hammer".into(),
        w,
        first: Actions {
            attack: true,
            ..Default::default()
        },
        hold: none,
        held: 0,
        went: Box::new(|e| matches!(e, Event::SwapStrike { .. })),
        then: Some((
            |e| matches!(e, Event::Hit { .. } | Event::Crit { .. }),
            Actions {
                swap: true,
                ..Default::default()
            },
        )),
        leave: Leave::Dodge,
    });
    out
}

/// 끊은 뒤에 남는 것의 표(조사용 — `cargo test cancel_probe -- --ignored --nocapture`).
#[test]
#[ignore]
fn cancel_probe() {
    for c in cases() {
        let name = c.name.clone();
        let r = run(c);
        if !r.went {
            println!("{name}: did not go off");
            continue;
        }
        if !r.left {
            println!("{name}: never left");
            continue;
        }
        let marks: Vec<String> = r
            .marks
            .iter()
            .map(|(k, d, l, f)| {
                format!(
                    "{k}{}{} {:.2}s",
                    if *d > 0.0 { "(late)" } else { "" },
                    if *f { "(body)" } else { "" },
                    d.max(0.0) + l
                )
            })
            .collect();
        println!(
            "{name}: marks [{}] later {} parts>0.1s {} born_after {}",
            marks.join(", "),
            r.later,
            r.parts,
            r.born_after
        );
    }
}

/// 스킬 `id`를 쓰고(판정이 나간 틱까지) 바로 그 뒤의 틱마다 `leave`를 누른다 — (월드, 이펙트, 떠난 틱의 늦게 뜰 것의 수).
fn use_then(id: Sk, leave: Option<Leave>) -> (World, Fx) {
    let t = Tuning::default();
    let mut w = skill_world(id);
    let mut fx = Fx::default();
    let press = Actions {
        skill1: true,
        ..Default::default()
    };
    let mut went = false;
    for k in 0..120 {
        let a = if k == 0 { press } else { Actions::default() };
        if tick(&mut w, &mut fx, &a, &t, false)
            .iter()
            .any(|e| matches!(e, Event::Skill { id: i, .. } if *i == id))
        {
            went = true;
            break;
        }
    }
    assert!(went, "{id:?} went off");
    let Some(leave) = leave else {
        return (w, fx);
    };
    let a = match leave {
        Leave::Dodge => Actions {
            dodge: true,
            ..Default::default()
        },
        Leave::Jump => Actions {
            jump: true,
            ..Default::default()
        },
        Leave::Hurt => Actions::default(),
    };
    for _ in 0..120 {
        tick(&mut w, &mut fx, &a, &t, leave == Leave::Hurt);
        if matches!(
            w.player.state,
            PState::Dodge { .. } | PState::Jump { .. } | PState::Hurt { .. }
        ) {
            return (w, fx);
        }
    }
    panic!("{id:?}: never left with {leave:?}");
}

/// 떠난 뒤 1.5초 동안 새로 뜬 표지 · 늦은 불똥의 수와 `CUT_FADE` 뒤에 남은 그 동작의 표지(땅의 금 빼고).
fn after_leaving(w: &mut World, fx: &mut Fx) -> (usize, usize) {
    let t = Tuning::default();
    let mut born = 0;
    let mut lasting = 0;
    for k in 0..90 {
        let live0 = fx.marks.iter().filter(|m| m.live()).count();
        let later0 = fx.later.len();
        tick(w, fx, &Actions::default(), &t, false);
        born += fx
            .marks
            .iter()
            .filter(|m| m.live())
            .count()
            .saturating_sub(live0)
            + later0.saturating_sub(fx.later.len());
        if k as f32 * TICK_DT > CUT_FADE + 2.0 * TICK_DT {
            lasting = lasting.max(
                fx.marks
                    .iter()
                    .filter(|m| !matches!(m.kind, MarkKind::Cracks { .. }))
                    .count(),
            );
        }
    }
    (born, lasting)
}

/// 0297 5: 늦게 뜨는 고리가 있는 스킬(되울림 — 몸에 두른 잔물결 셋)을 판정 뒤 바로 구르기 · 점프로 끊거나 맞아서 끊기면 그 뒤로는
/// 아무것도 새로 뜨지 않고, 떠 있던 고리는 `CUT_FADE` 안에 꺼진다. 끝까지 쓰면 셋 다 뜬다.
#[test]
fn a_move_left_early_leaves_no_late_marks_behind() {
    for leave in [Leave::Dodge, Leave::Jump, Leave::Hurt] {
        let (mut w, mut fx) = use_then(Sk::Echo, Some(leave));
        assert!(
            fx.marks.iter().all(|m| m.live()),
            "{leave:?}: the late rings were dropped: {:?}",
            fx.marks
        );
        assert!(
            fx.marks.iter().all(|m| !m.follow),
            "{leave:?}: what is left no longer rides the body"
        );
        let (born, lasting) = after_leaving(&mut w, &mut fx);
        assert_eq!(born, 0, "{leave:?}: nothing new after leaving");
        assert_eq!(lasting, 0, "{leave:?}: the rings fade out fast");
    }
    // 끊지 않으면 늦은 고리 둘도 제때 뜬다.
    let (mut w, mut fx) = use_then(Sk::Echo, None);
    let late = fx.marks.iter().filter(|m| !m.live()).count();
    assert_eq!(late, 2, "{:?}", fx.marks);
    let (born, _) = after_leaving(&mut w, &mut fx);
    assert_eq!(born, late, "the late rings show when the skill is not cut");
}

/// 큰 종(몸을 따라 차례로 번지는 고리)과 한 줄기(길을 따라 늦게 터지는 불똥)도 터진 뒤 구르면 남지 않는다(늦게 뜰 것이 정말
/// 있었다 — 끊지 않으면 뜬다: `a_move_left_early_leaves_no_late_marks_behind`의 되울림과 같은 꼴).
#[test]
fn an_ult_cut_by_a_dodge_drops_its_late_rings_and_sparks() {
    let t = Tuning::default();
    for (u, want) in [(Ult::Bell, "rings"), (Ult::Line, "sparks")] {
        let mut w = ult_world(u);
        // 적이 없는 마당 — 종이 건 울림(월드의 늦은 타 `Toll`)은 결과라 남는다, 여기서는 동작의 것만 본다.
        w.enemies.clear();
        let mut fx = Fx::default();
        let press = Actions {
            ult: true,
            ..Default::default()
        };
        let dodge = Actions {
            dodge: true,
            ..Default::default()
        };
        let mut k = 0;
        // 시동 동안 구르기를 누르고 있으면 터진 틱(캔슬 시점)에 나간다.
        while !matches!(w.player.state, PState::Dodge { .. }) {
            let a = if k == 0 { press } else { dodge };
            tick(&mut w, &mut fx, &a, &t, false);
            k += 1;
            assert!(k < 240, "{u:?}: never dodged out");
        }
        let (born, lasting) = after_leaving(&mut w, &mut fx);
        assert_eq!(born, 0, "{u:?}: no late {want}");
        assert_eq!(lasting, 0, "{u:?}");
    }
}

/// 결과는 남는다: 땅울림이 친 자리의 금은 구르기로 끊어도 제 수명대로, 맞은 적의 불똥(동작의 사건이 아니다)은 번호가 없다.
#[test]
fn the_ground_scars_of_a_landed_move_stay() {
    let (mut w, mut fx) = use_then(Sk::Quake, Some(Leave::Dodge));
    let cracks = |fx: &Fx| {
        fx.marks
            .iter()
            .filter(|m| matches!(m.kind, MarkKind::Cracks { .. }))
            .count()
    };
    assert_eq!(cracks(&fx), 1);
    let t = Tuning::default();
    for _ in 0..12 {
        tick(&mut w, &mut fx, &Actions::default(), &t, false);
    }
    assert_eq!(cracks(&fx), 1, "the scar outlives the cut");
    let at = Vec3::ZERO;
    assert!(!move_born(&Event::Hit { at }));
    assert!(!move_born(&Event::EchoRing { at, radius: 3.0 }));
    assert!(move_born(&Event::Skill {
        id: Sk::Quake,
        at,
        dir: Vec3::Z
    }));
}
