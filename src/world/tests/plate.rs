//! 울림판(0384 — 울림이 머무는 곳의 기믹): 판이 혼자 예고하고 그 위의 것을 띄운다. 방랑자는 판 위면 한 바퀴에 한 번 맞고
//! (뛰어서는 못 넘는다), 판 밖이면 아무 일 없다. 싸우는 적은 피해 없이 휘청, 서 있는 적과 문지기는 그대로. 되울림 판은
//! 예고 `PLATE_ECHO_DELAY`초 뒤 맞은편 벽에서 소리가 난다.
use super::vent::{Vent, VentKind};
use super::*;
use crate::tuning::{
    HP_UNIT, PLATE_ECHO_DELAY, PLATE_R, PLATE_REST, PLATE_STAGGER, PLATE_TELE, TICK_DT,
};

fn ticks(secs: f32) -> usize {
    (secs / TICK_DT).ceil() as usize
}

/// 원점의 판 하나 — 곧 예고가 시작한다(쉼의 끝 0.1초 전).
fn plate_world() -> World {
    let mut w = World::new("test", 30.0);
    w.vents
        .push(Vent::of(VentKind::Plate, Vec3::ZERO, PLATE_REST - 0.1));
    w
}

fn lap() -> usize {
    ticks(Vent::of(VentKind::Plate, Vec3::ZERO, 0.0).cycle() - 0.2)
}

#[test]
fn a_plate_lifts_a_wanderer_standing_on_it_once_and_misses_one_beside_it() {
    let t = Tuning::default();
    let mut w = plate_world();
    w.player.pos = vec3(1.0, 0.0, 0.0);
    let hp = w.player.hp;
    let mut ev = Vec::new();
    for _ in 0..lap() {
        ev.extend(w.step(&Actions::default(), &t));
        w.player.pos = vec3(1.0, 0.0, 0.0);
    }
    assert_eq!(hp - w.player.hp, HP_UNIT, "one notch, once");
    let n = |f: fn(&Event) -> bool| ev.iter().filter(|e| f(e)).count();
    assert_eq!(n(|e| matches!(e, Event::PlateTell { echo: false, .. })), 1);
    assert_eq!(n(|e| matches!(e, Event::PlateLift { .. })), 1);
    assert_eq!(n(|e| matches!(e, Event::PlateEcho { .. })), 0);
    // 판 가장자리 밖은 띄우지 않는다.
    let mut w = plate_world();
    let off = vec3(PLATE_R + 1.5, 0.0, 0.0);
    w.player.pos = off;
    let hp = w.player.hp;
    for _ in 0..lap() {
        w.step(&Actions::default(), &t);
        w.player.pos = off;
    }
    assert_eq!(w.player.hp, hp);
}

/// 뿌리 고리와 달리 판은 뛰어 넘지 못한다 — 떠 있어도 판 위면 띄워진다.
#[test]
fn jumping_does_not_clear_a_plate() {
    let t = Tuning::default();
    let mut w = plate_world();
    w.player.pos = Vec3::ZERO;
    let hp = w.player.hp;
    let press = ticks(0.1 + PLATE_TELE - t[P::JumpTime] * 0.5);
    for i in 0..lap() {
        w.step(
            &Actions {
                jump: i == press,
                ..Default::default()
            },
            &t,
        );
        w.player.pos.x = 0.0;
        w.player.pos.z = 0.0;
    }
    assert_eq!(hp - w.player.hp, HP_UNIT);
}

/// 전(0384): 싸우는 적을 판 위로 끌어들이면 피해 없이 휘청인다 — 서 있는 적과 문지기는 건드리지 않는다.
#[test]
fn a_plate_staggers_a_fighting_foe_without_harm_and_leaves_others_be() {
    let t = Tuning::default();
    let mut w = plate_world();
    w.player.pos = vec3(0.0, 0.0, -14.0);
    let (fa, sa, ba) = (
        vec3(1.0, 0.0, 0.0),
        vec3(-1.0, 0.0, 0.0),
        vec3(0.0, 0.0, 1.0),
    );
    let fight = w.spawn(Kind::Husk, fa);
    let stand = w.spawn(Kind::Husk, sa);
    w.enemies[stand].state = EState::Idle;
    let boss = w.spawn(Kind::Husk, ba);
    w.enemies[boss].boss = true;
    let hp = [fight, stand, boss].map(|i| w.enemies[i].hp);
    let mut staggered = false;
    for _ in 0..lap() {
        if !staggered {
            w.enemies[fight].pos = fa;
            if !matches!(w.enemies[fight].state, EState::Stagger { .. }) {
                w.enemies[fight].state = EState::Chase;
            }
            w.enemies[boss].state = EState::Chase;
        }
        w.enemies[stand].pos = sa;
        w.enemies[boss].pos = ba;
        w.step(&Actions::default(), &t);
        if !staggered {
            if let EState::Stagger { dur, .. } = w.enemies[fight].state {
                assert!((dur - PLATE_STAGGER).abs() < 1e-4);
                staggered = true;
            }
        }
        assert!(matches!(w.enemies[stand].state, EState::Idle));
        assert!(!matches!(w.enemies[boss].state, EState::Stagger { .. }));
    }
    assert!(staggered, "the fighting husk was lifted");
    assert_eq!(hp, [fight, stand, boss].map(|i| w.enemies[i].hp), "no harm");
}

/// 전(0384): 되울림 판은 제 자리에서 울리지 않고, 예고 `PLATE_ECHO_DELAY`초 뒤 맞은편 벽에서 한 번 울린다.
#[test]
fn an_echo_plate_sounds_late_from_the_far_wall() {
    let t = Tuning::default();
    let mut w = plate_world();
    let wall = vec3(0.0, 0.0, -12.0);
    w.vents[0].echo = Some(wall);
    w.player.pos = vec3(0.0, 0.0, 14.0);
    let (mut tell, mut echo) = (None, Vec::new());
    for i in 0..lap() * 2 {
        for e in w.step(&Actions::default(), &t) {
            match e {
                Event::PlateTell { echo: true, .. } => tell = tell.or(Some(i)),
                Event::PlateEcho { at, from } => {
                    assert_eq!(from, Vec3::ZERO, "the plate that rang");
                    echo.push((i, at))
                }
                _ => {}
            }
        }
    }
    let tell = tell.expect("told");
    assert_eq!(echo.len(), 2, "once a lap");
    let (i, at) = echo[0];
    assert_eq!(at, wall);
    let late = (i - tell) as f32 * TICK_DT;
    assert!((late - PLATE_ECHO_DELAY).abs() < 0.05, "late by {late}s");
}
