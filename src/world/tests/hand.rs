//! 뿌리 손(0386 6절 — 뿌리의 안쪽의 잡몹): 바닥에서 솟은 손 — 제자리에 박혀 걷지도 밀리지도 끌리지도 않는다. `HAND_REACH` 안에
//! 온 방랑자를 원판 예고(`HAND_TELE`) 뒤 움켜쥔다: 작은 한 대 + `HAND_HOLD`초 붙잡힘. 받아치면 땅속으로 `HAND_SUNK`초 가라앉는다
//! (그동안 맞지도 걸리지도 않는다).
use super::*;
use crate::enemy::Atk;
use crate::tuning::{
    HAND_BLOW, HAND_HOLD, HAND_REACH, HAND_REST, HAND_SUNK, HAND_TELE, ROOT_PULL_TIME, ROOT_REST,
    ROOT_TELE, TICK_DT,
};
use crate::world::roots::Root;

fn ticks(secs: f32) -> usize {
    (secs / TICK_DT).ceil() as usize
}

/// 원점에 솟은 뿌리 손 하나(쫓는 중 — 방랑자를 안다).
fn world() -> (World, usize) {
    let mut w = World::new("test", 30.0);
    let h = w.spawn(Kind::RootHand, Vec3::ZERO);
    w.enemies[h].state = EState::Chase;
    (w, h)
}

fn flat(p: Vec3) -> Vec2 {
    vec2(p.x, p.z)
}

/// 박혀 있다: 둘레를 도는 방랑자를 따라 걷지 않고, 뒤에서 방랑자 쪽으로 오는 잔재가 몸으로 밀고 지나가도 제자리 그대로다.
#[test]
fn a_root_hand_never_leaves_its_spot() {
    let t = Tuning::default();
    let (mut w, h) = world();
    // 잔재는 손 바로 뒤(-x)에서 손 너머(+x)의 방랑자에게 곧게 온다 — 손의 몸을 밀며 지나야 한다.
    let husk = w.spawn(Kind::Husk, vec3(-1.2, 0.0, 0.05));
    w.enemies[husk].state = EState::Chase;
    let from = w.enemies[husk].pos;
    for i in 0..ticks(5.0) {
        let a = (i as f32 * 0.01).min(std::f32::consts::PI);
        let (s, c) = a.sin_cos_d();
        w.player.pos = vec3(c * 5.0, 0.0, s * 5.0);
        w.player.prev = w.player.pos;
        w.player.hp = w.player.max_hp;
        w.step(&Actions::default(), &t);
        assert!(
            flat(w.enemies[h].pos).length() < 1e-4,
            "the hand moved: {:?}",
            w.enemies[h].pos
        );
    }
    assert!(
        w.enemies[husk].pos.distance(from) > 2.0,
        "the husk got past: {:?}",
        w.enemies[husk].pos
    );
}

/// 닿는 거리에 오면 원판 예고(`HAND_TELE`) 뒤 움켜쥔다: 한 대(`HAND_BLOW`) + `HAND_HOLD`초 붙잡힘, 그 뒤 쉰다(`HAND_REST`).
#[test]
fn within_reach_it_grabs_after_its_tell_and_holds_the_wanderer() {
    let t = Tuning::default();
    let (mut w, h) = world();
    w.player.pos = vec3(0.0, 0.0, HAND_REACH - 0.4);
    w.player.prev = w.player.pos;
    let hp = w.player.hp;
    let mut opened = None;
    let mut hit = None;
    for i in 0..ticks(HAND_TELE + 0.5) {
        w.step(&Actions::default(), &t);
        let en = &w.enemies[h];
        if opened.is_none() && matches!(en.state, EState::Tele { .. }) {
            assert_eq!(en.atk, Atk::Smash, "a disk tell");
            opened = Some(i);
        }
        if hit.is_none() && w.player.hp < hp {
            hit = Some(i);
            assert_eq!(hp - w.player.hp, HAND_BLOW, "a small blow");
            assert!(
                matches!(w.player.state, PState::Hurt { dur, .. } if (dur - HAND_HOLD).abs() < 1e-4),
                "{:?}",
                w.player.state
            );
        }
    }
    let (o, g) = (opened.expect("it tells"), hit.expect("it grabs"));
    let tele = (g - o) as f32 * TICK_DT;
    assert!(tele >= HAND_TELE - 0.05, "{tele}");
    assert!(matches!(w.enemies[h].state, EState::Recover { .. }));
    assert_eq!(w.enemies[h].def().recover, HAND_REST);
}

/// 예고 동안 닿는 거리 밖으로 물러서면 맞지 않는다(원판은 제 자리를 친다).
#[test]
fn stepping_out_of_reach_during_the_tell_escapes_the_grab() {
    let t = Tuning::default();
    let (mut w, h) = world();
    w.player.pos = vec3(0.0, 0.0, HAND_REACH - 0.4);
    w.player.prev = w.player.pos;
    let hp = w.player.hp;
    for _ in 0..ticks(1.0) {
        w.step(&Actions::default(), &t);
        if matches!(w.enemies[h].state, EState::Tele { .. }) {
            break;
        }
    }
    assert!(matches!(w.enemies[h].state, EState::Tele { .. }));
    w.player.pos = vec3(0.0, 0.0, HAND_REACH + 2.5);
    w.player.prev = w.player.pos;
    for _ in 0..ticks(HAND_TELE + 0.3) {
        w.step(&Actions::default(), &t);
    }
    assert_eq!(w.player.hp, hp);
    assert!(!matches!(w.player.state, PState::Hurt { .. }));
}

/// 받아치면 땅속으로 `HAND_SUNK`초 가라앉는다: 그동안 맞지 않고 락온되지 않으며, 지나면 다시 솟는다.
#[test]
fn a_parry_sinks_the_hand_out_of_reach_for_a_while() {
    let t = Tuning::default();
    let (mut w, h) = world();
    w.player.pos = vec3(0.0, 0.0, 1.0);
    w.player.prev = w.player.pos;
    w.player.facing = 180.0; // -z: 손 쪽
    let parry = Actions {
        parry: true,
        ..Default::default()
    };
    let mut ev = Vec::new();
    let mut pressed = false;
    for _ in 0..ticks(HAND_TELE + 0.6) {
        let en = &w.enemies[h];
        let late = matches!(en.state, EState::Tele { t: e } if e >= en.tele_dur() - 0.1);
        let a = if late && !pressed {
            pressed = true;
            &parry
        } else {
            &Actions::default()
        };
        ev.extend(w.step(a, &t));
        if w.enemies[h].buried() {
            break;
        }
    }
    assert!(pressed);
    let en = &w.enemies[h];
    assert!(en.buried(), "{:?}", en.state);
    assert!(matches!(
        en.state,
        EState::Stagger { dur, .. } if (dur - HAND_SUNK).abs() < 1e-4
    ));
    assert!(!en.active() && !en.lockable());
    assert!(ev.iter().any(|e| matches!(e, Event::HandSink { .. })));
    assert!(!matches!(w.player.state, PState::Hurt { .. }), "not seized");
    // 가라앉은 동안은 쳐도 맞지 않는다.
    let hp = w.enemies[h].hp;
    let attack = Actions {
        attack: true,
        ..Default::default()
    };
    let idle = Actions::default();
    for i in 0..ticks(HAND_SUNK - 0.6) {
        w.step(if i % 20 == 0 { &attack } else { &idle }, &t);
        assert!(w.enemies[h].buried());
    }
    assert_eq!(w.enemies[h].hp, hp, "the sunk hand takes no blows");
    // 지나면 다시 솟는다.
    w.player.pos = vec3(0.0, 0.0, 8.0);
    w.player.prev = w.player.pos;
    for _ in 0..ticks(0.8) {
        w.step(&Actions::default(), &t);
    }
    let en = &w.enemies[h];
    assert!(!en.buried() && en.active(), "{:?}", en.state);
}

/// 당기는 뿌리는 손을 끌지 않는다(땅에 박혀 있다).
#[test]
fn a_pull_root_does_not_drag_a_root_hand() {
    let t = Tuning::default();
    let mut w = World::new("test", 40.0);
    let h = w.spawn(Kind::RootHand, vec3(-6.0, 0.0, 0.0));
    w.enemies[h].state = EState::Chase;
    w.roots.push(Root::new(
        vec3(-14.0, 0.0, 0.0),
        Vec3::ZERO,
        2.0,
        ROOT_REST + ROOT_TELE - 0.02,
    ));
    w.player.pos = vec3(0.0, 0.0, 30.0);
    assert!(w.roots[0].along(w.enemies[h].pos).is_some());
    for _ in 0..ticks(ROOT_PULL_TIME + 0.1) {
        w.step(&Actions::default(), &t);
    }
    assert!(
        w.enemies[h].pos.distance(vec3(-6.0, 0.0, 0.0)) < 1e-4,
        "{:?}",
        w.enemies[h].pos
    );
}
