//! 씨앗 굴리기(0351 — 잔뿌리의 정원의 필드 보스): 앞의 타 · 탄은 씨앗이 받고 뒤의 타는 몸이 받는다. 씨앗이 깨지면 그 자리에 싹이
//! 돋고 곁의 이끼먹이가 모이며 2단계로 넘어간다. 씨앗을 앞세운 돌진은 받아칠 수 없다. 수 고르기 · 예고의 꼴은
//! `enemy::roller_tests`.
use super::*;
use crate::tuning::{SEED_BALL_HP, SEED_GATHER_R, SEED_GATHER_RING, SEED_SPILL};

/// 방랑자(원점, 앞 = −z) 앞 `dist` m의 씨앗 굴리기 하나 — 보는 쪽은 `facing`(0 = 방랑자 쪽). 공격하지 않게 쉬는 채로 둔다.
fn roller(dist: f32, facing: f32) -> (World, usize) {
    let mut w = World::new("test", 40.0);
    w.unhurt = true;
    w.player.facing = std::f32::consts::PI;
    let b = w.spawn(Kind::Roller, vec3(0.0, 0.0, -dist));
    let en = &mut w.enemies[b];
    en.steady = true;
    en.facing = facing;
    idle(&mut w);
    (w, b)
}

/// 평타 하나를 내고 닿을 때까지(또는 `ticks`) 돌린다 — 나온 사건들.
fn swing(w: &mut World, t: &Tuning, ticks: usize) -> Vec<Event> {
    let mut ev = w.step(
        &Actions {
            attack: true,
            ..Default::default()
        },
        t,
    );
    for _ in 0..ticks {
        w.player.stamina = 100.0;
        idle(w);
        ev.extend(w.step(&Actions::default(), t));
    }
    ev
}

/// 앞에서 친 평타는 씨앗의 체력만 깎고(몸의 체력 · 자세는 그대로 — 맞은 사건은 난다), 등 뒤에서 친 평타는 몸의 체력만 깎는다.
/// 휘청이는 동안에는 앞의 타도 몸에 든다(받아친 걷어차기가 여는 틈).
#[test]
fn a_blow_from_the_front_wears_the_seed_and_one_from_behind_wears_the_body() {
    let t = Tuning::default();
    let (mut w, b) = roller(2.6, 0.0);
    let hp = w.enemies[b].hp;
    let ev = swing(&mut w, &t, 40);
    let en = &w.enemies[b];
    assert!(en.ball < SEED_BALL_HP, "the seed took it");
    assert_eq!(en.hp, hp, "the body did not");
    assert_eq!(en.stance.poise, 0.0, "nor its posture");
    assert!(ev.iter().any(|e| matches!(e, Event::Hit { .. })));
    assert!(!ev.iter().any(|e| matches!(e, Event::LoadBreak { .. })));
    // 등 뒤(보스가 방랑자를 등지고 있다).
    let (mut w, b) = roller(2.6, std::f32::consts::PI);
    let ev = swing(&mut w, &t, 40);
    let en = &w.enemies[b];
    assert_eq!(en.ball, SEED_BALL_HP, "the seed is untouched");
    assert!(en.hp < hp, "the body bleeds");
    assert!(ev.iter().any(|e| matches!(e, Event::Hit { .. })));
    // 휘청이는 동안: 앞에서도 몸.
    let (mut w, b) = roller(2.6, 0.0);
    w.enemies[b].state = EState::Stagger { t: 0.0, dur: 5.0 };
    let mut ev = w.step(
        &Actions {
            attack: true,
            ..Default::default()
        },
        &t,
    );
    for _ in 0..40 {
        ev.extend(w.step(&Actions::default(), &t));
    }
    let en = &w.enemies[b];
    assert!(
        en.hp < hp && en.ball == SEED_BALL_HP,
        "staggered: the body is open"
    );
}

/// 탄도 같다: 앞에서 쏜 볼트는 씨앗이 받고, 등 뒤에서 쏜 볼트는 몸에 박힌다.
#[test]
fn a_bolt_from_the_front_stops_on_the_seed() {
    let t = Tuning::default();
    let shoot = |facing: f32| {
        let (mut w, b) = roller(6.0, facing);
        w.set_weapon(weapons::Id::Crossbow);
        let hp = w.enemies[b].hp;
        w.step(
            &Actions {
                cast: true,
                ..Default::default()
            },
            &t,
        );
        for _ in 0..90 {
            idle(&mut w);
            w.step(&Actions::default(), &t);
        }
        let en = &w.enemies[b];
        (hp - en.hp, SEED_BALL_HP - en.ball)
    };
    let (body, seed) = shoot(0.0);
    assert!(body == 0 && seed > 0, "front: {body} / {seed}");
    let (body, seed) = shoot(std::f32::consts::PI);
    assert!(body > 0 && seed == 0, "back: {body} / {seed}");
}

/// 씨앗이 깨지면: 깨지는 사건(`LoadBreak`)과 2단계의 신호(`Rouse`)가 나고, 보스는 나동그라져 길게 휘청이고(그동안 앞에서도
/// 몸이 맞는다), 씨앗이 있던 자리에 싹이 남는다. 곁의 이끼먹이는 싹 둘레로 제자리를 옮기고(걸어서 모인다), 벽 너머 · 먼 것은
/// 그대로다.
#[test]
fn breaking_the_seed_leaves_a_sprout_the_mossgrazers_gather_around_and_starts_phase_two() {
    let t = Tuning::default();
    let (mut w, b) = roller(2.6, 0.0);
    w.enemies[b].ball = 1;
    let near = w.spawn(Kind::Mossgrazer, vec3(7.0, 0.0, -8.0));
    w.enemies[near].place(0.0);
    let walled = w.spawn(Kind::Mossgrazer, vec3(-8.0, 0.0, -2.0));
    w.enemies[walled].place(0.0);
    // 그 이끼먹이와 씨앗 사이의 벽.
    w.obstacles.push(Aabb {
        min: vec3(-5.0, 0.0, -8.0),
        max: vec3(-4.0, 3.0, 4.0),
    });
    let far = w.spawn(Kind::Mossgrazer, vec3(0.0, 0.0, -(SEED_GATHER_R + 8.0)));
    w.enemies[far].place(0.0);
    let homes: Vec<_> = [near, walled, far]
        .iter()
        .map(|&k| w.enemies[k].home.unwrap().0)
        .collect();
    let hp = w.enemies[b].hp;
    let mut ev = w.step(
        &Actions {
            attack: true,
            ..Default::default()
        },
        &t,
    );
    for _ in 0..40 {
        ev.extend(w.step(&Actions::default(), &t));
        if w.enemies[b].sprout.is_some() {
            break;
        }
    }
    assert!(ev.iter().any(|e| matches!(e, Event::LoadBreak { .. })));
    assert!(ev.iter().any(|e| matches!(e, Event::Rouse { .. })));
    let en = &w.enemies[b];
    assert!(!en.balled() && en.roused && en.hp == hp);
    assert!(matches!(en.state, EState::Stagger { dur, .. } if dur == SEED_SPILL));
    let (at, _) = en.sprout.expect("a sprout where the seed broke");
    assert!(at.distance(en.pos) < 1.5 && en.seeded.is_none());
    // 가까운 것은 싹 둘레로, 벽 너머 · 먼 것은 그대로.
    let home = |k: usize| w.enemies[k].home.unwrap().0;
    assert!((home(near).distance(at) - SEED_GATHER_RING).abs() < 1e-3);
    assert_eq!(home(walled), homes[1], "a wall between: it stays");
    assert_eq!(home(far), homes[2], "too far: it stays");
    // 걸어서 모인다(방랑자가 떨어져 있으면 — 가까우면 달아난다).
    w.player.pos = vec3(0.0, 0.0, 30.0);
    w.player.prev = w.player.pos;
    let from = w.enemies[near].pos.distance(at);
    for _ in 0..600 {
        w.step(&Actions::default(), &t);
    }
    assert!(w.enemies[near].pos.distance(at) < from - 2.0, "it walks in");
    // 휘청이 끝나면 2단계로 싸운다.
    assert!(w.enemies[b].roused && !matches!(w.enemies[b].state, EState::Stagger { .. }));
    // 나동그라진 동안은 앞에서 친 타가 몸에 든다.
    let (mut w, b) = roller(2.6, 0.0);
    w.enemies[b].ball = 1;
    let mut lost = false;
    for _ in 0..4 {
        swing(&mut w, &t, 0);
        for _ in 0..30 {
            w.player.stamina = 100.0;
            w.step(&Actions::default(), &t);
        }
        lost |= w.enemies[b].hp < hp;
    }
    assert!(lost, "sprawled: the body is open from the front");
}

/// 씨앗을 앞세운 돌진은 받아칠 수 없다(앞에서 패링해도 맞는다). 씨앗이 깨진 뒤의 맨몸 돌진은 받아친다.
#[test]
fn the_rolling_seed_cannot_be_parried_and_the_bare_charge_can() {
    let t = Tuning::default();
    let run = |ball: bool| {
        let mut w = World::new("test", 40.0);
        w.player.facing = std::f32::consts::PI;
        let b = w.spawn(Kind::Roller, vec3(0.0, 0.0, -5.0));
        let en = &mut w.enemies[b];
        en.steady = true;
        en.facing = 0.0;
        if !ball {
            en.ball = 0;
            en.roused = true;
        }
        en.atk = Atk::Charge;
        en.state = EState::Tele { t: 0.0 };
        let full = w.player.hp;
        let mut parried = false;
        for _ in 0..240 {
            // 돌진이 나온 뒤로는 내내 패링 창 안.
            if matches!(w.enemies[b].state, EState::Charge { .. }) {
                w.player.state = PState::Parry { t: 0.0 };
            }
            let ev = w.step(&Actions::default(), &t);
            parried |= ev.iter().any(|e| matches!(e, Event::Parry { .. }));
            if parried || w.player.hp < full {
                break;
            }
        }
        (full - w.player.hp, parried)
    };
    let (lost, parried) = run(true);
    assert!(lost > 0 && !parried, "the seed rolls through a parry");
    let (lost, parried) = run(false);
    assert!(lost == 0 && parried, "the bare charge is parried");
}

/// 씨앗을 깨지 않고 몸만 쳐서 이길 수 있다: 등 뒤의 타로 체력이 바닥나면 쓰러진다 — 전환도 싹도 없이(씨앗은 온전한 채).
#[test]
fn the_roller_falls_to_blows_on_the_body_alone_with_its_seed_unbroken() {
    let t = Tuning::default();
    let (mut w, b) = roller(2.6, std::f32::consts::PI);
    w.enemies[b].hp = 1;
    let mut ev = w.step(
        &Actions {
            attack: true,
            ..Default::default()
        },
        &t,
    );
    for _ in 0..40 {
        ev.extend(w.step(&Actions::default(), &t));
    }
    let en = &w.enemies[b];
    assert!(!en.alive(), "felled from behind");
    assert!(en.balled() && !en.roused && en.sprout.is_none() && en.seeded.is_none());
    assert!(!ev.iter().any(|e| matches!(e, Event::LoadBreak { .. })));
    assert!(!ev.iter().any(|e| matches!(e, Event::Rouse { .. })));
}
