//! 줄 매달이(0384 — 울림이 머무는 곳의 잡몹): 천장의 줄에 매달려 걷지 않고 맞지도 걸리지도 않는다. 아래에 온 방랑자에게 내려와
//! 잡아 들어 올린다(`HANG_HOLD`초 못 움직인다). 받아치면 줄이 끊겨 떨어져 길게 휘청이고, 그 뒤로는 걸어 쫓는 땅의 적이다.
use super::*;
use crate::enemy::Atk;
use crate::tuning::{HANG_FALL, HANG_HOLD, HANG_TELE, TICK_DT};

fn ticks(secs: f32) -> usize {
    (secs / TICK_DT).ceil() as usize
}

/// 원점에 매달린 줄 매달이 하나(쫓는 중 — 방랑자를 안다).
fn world() -> (World, usize) {
    let mut w = World::new("test", 30.0);
    let h = w.spawn(Kind::Hanger, Vec3::ZERO);
    w.enemies[h].state = EState::Chase;
    (w, h)
}

/// 매달린 동안: 멀리 선 방랑자 쪽으로 걷지 않고, 맞지도 락온되지도 않으며, 줄에 달린 동안은 몸이 걸리지 않는다(바로 밑에 선다).
#[test]
fn a_hanging_ropehanger_does_not_walk_is_not_hit_and_lets_the_wanderer_pass_under() {
    let t = Tuning::default();
    let (mut w, h) = world();
    w.player.pos = vec3(0.0, 0.0, 6.0);
    for _ in 0..ticks(3.0) {
        w.step(&Actions::default(), &t);
    }
    let en = &w.enemies[h];
    assert!(en.rope && en.hung());
    assert!(
        en.pos.length() < 1e-3,
        "it waits above its spot: {:?}",
        en.pos
    );
    assert!(!en.active() && !en.lockable() && !en.fighting());
    // 바로 밑에 서도 밀려나지 않는다(몸은 줄에 달려 있다 — 내려오는 동안에도).
    w.player.pos = vec3(0.1, 0.0, 0.0);
    w.step(&Actions::default(), &t);
    assert!(
        w.player.pos.distance(vec3(0.1, 0.0, 0.0)) < 1e-3,
        "{:?}",
        w.player.pos
    );
}

/// 아래에 오면 내려와(예고 `HANG_TELE`, 내려온 동안은 맞는다) 잡는다: 한 대 맞고 `HANG_HOLD`초 들려 못 움직인다. 잡은 뒤에는 다시
/// 올라가 매달린다(줄은 그대로).
#[test]
fn under_it_the_wanderer_is_seized_and_held_then_it_climbs_back() {
    let t = Tuning::default();
    let (mut w, h) = world();
    w.player.pos = vec3(0.0, 0.0, 1.0);
    let hp = w.player.hp;
    let mut opened = None;
    let mut held_from = None;
    for i in 0..ticks(HANG_TELE + 0.5) {
        w.step(&Actions::default(), &t);
        let en = &w.enemies[h];
        if opened.is_none() && matches!(en.state, EState::Tele { .. }) {
            assert_eq!(en.atk, Atk::Smash);
            assert!(en.active() && !en.hung(), "down on the rope it can be hit");
            opened = Some(i);
        }
        if held_from.is_none() && w.player.hp < hp {
            held_from = Some(i);
        }
    }
    let (o, g) = (opened.expect("it drops"), held_from.expect("it seizes"));
    let tele = (g - o) as f32 * TICK_DT;
    assert!(tele >= HANG_TELE - 0.05, "{tele}");
    assert!(matches!(
        w.player.state,
        PState::Hurt { dur, .. } if (dur - HANG_HOLD).abs() < 1e-4
    ));
    // 들린 동안은 걸으려 해도 움직이지 않는다.
    let at = w.player.pos;
    let walk = Actions {
        move_dir: vec2(1.0, 0.0),
        ..Default::default()
    };
    for _ in 0..ticks(HANG_HOLD - 0.6) {
        w.step(&walk, &t);
    }
    assert!(w.player.pos.distance(at) < 0.05, "held: {:?}", w.player.pos);
    // 놓은 뒤에는 다시 줄 위로.
    w.player.pos = vec3(0.0, 0.0, 12.0);
    for _ in 0..ticks(2.0) {
        w.step(&Actions::default(), &t);
    }
    let en = &w.enemies[h];
    assert!(en.rope && en.hung(), "{:?}", en.state);
}

/// 받아치면 줄이 끊긴다: 떨어져 `HANG_FALL`초 휘청이고(받아친 보통 휘청보다 길다), 그 뒤로는 걸어 쫓는 땅의 적이다.
#[test]
fn a_parry_cuts_the_rope_and_it_falls_to_fight_on_the_ground() {
    let t = Tuning::default();
    let (mut w, h) = world();
    w.player.pos = vec3(0.0, 0.0, 1.0);
    w.player.facing = 180.0; // -z: 매달이 쪽
    let parry = Actions {
        parry: true,
        ..Default::default()
    };
    let mut ev = Vec::new();
    let mut pressed = false;
    for _ in 0..ticks(HANG_TELE + 0.6) {
        let en = &w.enemies[h];
        let late = matches!(en.state, EState::Tele { t: e } if e >= en.tele_dur() - 0.1);
        let a = if late && !pressed {
            pressed = true;
            &parry
        } else {
            &Actions::default()
        };
        ev.extend(w.step(a, &t));
        if !w.enemies[h].rope {
            break;
        }
    }
    assert!(pressed);
    let en = &w.enemies[h];
    assert!(!en.rope && !en.hung(), "the rope is cut");
    assert!(matches!(
        en.state,
        EState::Stagger { dur, .. } if (dur - HANG_FALL).abs() < 1e-4
    ));
    assert!(HANG_FALL > t[P::ParryStagger]);
    assert!(ev.iter().any(|e| matches!(e, Event::RopeCut { .. })));
    assert!(!matches!(w.player.state, PState::Hurt { .. }), "not seized");
    // 휘청이 끝나면 땅에서 걸어 쫓는다.
    w.player.pos = vec3(0.0, 0.0, 8.0);
    let from = w.enemies[h].pos;
    for _ in 0..ticks(HANG_FALL + 1.5) {
        w.step(&Actions::default(), &t);
    }
    let en = &w.enemies[h];
    assert!(en.active() && en.pos.distance(from) > 1.5, "{:?}", en.pos);
}
