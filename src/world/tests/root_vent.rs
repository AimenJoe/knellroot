//! 뿌리 구멍(0381 — 성소의 기믹): 땅이 문지기의 뿌리 파동을 혼자 낸다. 땅에 선 방랑자는 고리마다 한 번 맞고, 맞춰 뛰면 넘는다.
//! 싸우는 적은 피해 없이 휘청이고, 서 있는 적은 건드리지 않는다.
use super::vent::Vent;
use super::*;
use crate::tuning::{HP_UNIT, TICK_DT, VENT_REACH, VENT_REST, VENT_STAGGER};

fn ticks(secs: f32) -> usize {
    (secs / TICK_DT).ceil() as usize
}

/// 원점의 구멍 하나 — 곧 예고가 시작한다(쉼의 끝 0.1초 전).
fn vent_world() -> World {
    let mut w = World::new("test", 30.0);
    w.vents.push(Vent::new(Vec3::ZERO, VENT_REST - 0.1));
    w
}

/// 앞머리가 `d` m에 닿는 초(지금부터).
fn front_reaches(d: f32) -> f32 {
    0.1 + crate::species::WARDEN.wave_tele + d / crate::species::WARDEN.wave_speed
}

#[test]
fn a_ring_from_the_ground_hits_a_standing_wanderer_once() {
    let t = Tuning::default();
    let mut w = vent_world();
    w.player.pos = vec3(4.0, 0.0, 0.0);
    let hp = w.player.hp;
    let mut ev = Vec::new();
    for _ in 0..ticks(Vent::new(Vec3::ZERO, 0.0).cycle() - 0.2) {
        ev.extend(w.step(&Actions::default(), &t));
        w.player.pos.x = 4.0;
    }
    assert_eq!(hp - w.player.hp, HP_UNIT, "one notch, once");
    assert_eq!(
        ev.iter()
            .filter(|e| matches!(e, Event::VentTell { .. }))
            .count(),
        1
    );
    assert_eq!(
        ev.iter()
            .filter(|e| matches!(e, Event::VentRise { .. }))
            .count(),
        1
    );
}

#[test]
fn a_timed_jump_clears_the_ring_and_beyond_the_reach_nothing_lands() {
    let t = Tuning::default();
    let mut w = vent_world();
    w.player.pos = vec3(4.0, 0.0, 0.0);
    let hp = w.player.hp;
    let press = ticks(front_reaches(4.0) - t[P::JumpTime] * 0.5);
    for i in 0..ticks(Vent::new(Vec3::ZERO, 0.0).cycle() - 0.2) {
        let jump = i == press;
        w.step(
            &Actions {
                jump,
                ..Default::default()
            },
            &t,
        );
    }
    assert_eq!(w.player.hp, hp, "jumped over");
    // 퍼지는 끝 밖은 고리가 닿지 않는다.
    let mut w = vent_world();
    w.player.pos = vec3(VENT_REACH + 1.5, 0.0, 0.0);
    let hp = w.player.hp;
    for _ in 0..ticks(Vent::new(Vec3::ZERO, 0.0).cycle() - 0.2) {
        w.step(&Actions::default(), &t);
        w.player.pos = vec3(VENT_REACH + 1.5, 0.0, 0.0);
    }
    assert_eq!(w.player.hp, hp);
}

/// 전(0381): 싸우는 적을 고리로 끌어들이면 피해 없이 휘청인다(`VENT_STAGGER`) — 서 있는 적(`Idle`)은 깨우지도 건드리지도 않는다.
#[test]
fn the_ring_staggers_a_fighting_foe_without_harm_and_leaves_a_standing_one_be() {
    let t = Tuning::default();
    let mut w = vent_world();
    w.player.pos = vec3(0.0, 0.0, -14.0);
    let (fa, sa) = (vec3(4.0, 0.0, 0.0), vec3(-4.0, 0.0, 0.0));
    let fight = w.spawn(Kind::Husk, fa);
    let stand = w.spawn(Kind::Husk, sa);
    w.enemies[stand].state = EState::Idle;
    let (hf, hs) = (w.enemies[fight].hp, w.enemies[stand].hp);
    let mut staggered = None;
    for i in 0..ticks(Vent::new(Vec3::ZERO, 0.0).cycle() - 0.2) {
        if staggered.is_none() {
            // 싸우는 적은 그 자리에 붙잡아 둔다(방랑자에게 걸어가지 않게).
            w.enemies[fight].pos = fa;
            if !matches!(w.enemies[fight].state, EState::Stagger { .. }) {
                w.enemies[fight].state = EState::Chase;
            }
        }
        w.enemies[stand].pos = sa;
        w.step(&Actions::default(), &t);
        if staggered.is_none() {
            if let EState::Stagger { dur, .. } = w.enemies[fight].state {
                assert!((dur - VENT_STAGGER).abs() < 1e-4);
                staggered = Some(i);
            }
        }
        assert!(
            matches!(w.enemies[stand].state, EState::Idle),
            "left standing"
        );
    }
    let at = staggered.expect("the fighting husk staggered") as f32 * TICK_DT;
    assert!(
        (at - front_reaches(4.0)).abs() < 0.2,
        "when the ring got there ({at}s)"
    );
    assert_eq!(w.enemies[fight].hp, hf, "no harm");
    assert_eq!(w.enemies[stand].hp, hs);
}
