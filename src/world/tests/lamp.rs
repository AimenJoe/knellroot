//! 등잔 진 잔재(0344): 쓰러진 자리의 잔불 웅덩이 — 번지고 타고 꺼진다, 방랑자도 적도 태운다.
use super::*;
use crate::tuning::{LAMP_POOL_BLOW, LAMP_POOL_BURN, LAMP_POOL_KINDLE, LAMP_POOL_RADIUS, TICK_DT};

/// 웅덩이 하나가 선 마당(방랑자는 `at`에).
fn yard_with_pool(at: Vec3) -> World {
    let mut w = World::new("test", 30.0);
    w.player.pos = at;
    w.player.prev = at;
    w.player.hp = 990;
    w.pools.push(Pool {
        pos: Vec3::ZERO,
        t: 0.0,
    });
    w
}

fn ticks(secs: f32) -> usize {
    (secs / TICK_DT).ceil() as usize
}

/// 쓰러지면 등잔이 깨진다: 그 자리에 웅덩이 하나 + 사건. 잔불은 잔재와 같다(성소의 벌이 0340이 그대로).
/// 웅덩이는 번지는 동안 타지 않고, 다 번진 뒤 `LAMP_POOL_BURN` 동안 타다 꺼진다.
#[test]
fn a_fallen_lampbearer_leaves_a_pool_that_kindles_burns_and_goes_out() {
    let t = Tuning::default();
    let mut w = World::new("test", 30.0);
    w.player.pos = vec3(0.0, 0.0, 12.0);
    let i = w.spawn(Kind::Lampbearer, vec3(4.0, 0.0, 0.0));
    w.enemies[i].place(0.0);
    w.enemies[i].hp = 0;
    w.enemies[i].state = EState::Dead;
    let ev = w.step(&Actions::default(), &t);
    assert!(ev
        .iter()
        .any(|e| matches!(e, Event::LampBreak { radius, .. } if *radius == LAMP_POOL_RADIUS)));
    assert_eq!(w.pools.len(), 1);
    assert_eq!(w.pools[0].pos, vec3(4.0, 0.0, 0.0));
    let value: u32 = w.drops.iter().map(|d| d.value).sum();
    assert_eq!(value, crate::species::def(Kind::Husk).embers);
    assert!(!w.pools[0].burning() && w.pools[0].radius() < LAMP_POOL_RADIUS);
    // 한 번만 깨진다.
    let again = w.step(&Actions::default(), &t);
    assert!(!again.iter().any(|e| matches!(e, Event::LampBreak { .. })));
    for _ in 0..ticks(LAMP_POOL_KINDLE) {
        w.step(&Actions::default(), &t);
    }
    assert!(w.pools[0].burning());
    assert!((w.pools[0].radius() - LAMP_POOL_RADIUS).abs() < 1e-5);
    for _ in 0..ticks(LAMP_POOL_BURN) {
        w.step(&Actions::default(), &t);
    }
    assert!(w.pools.is_empty(), "burnt out");
    // 다른 종은 웅덩이를 남기지 않는다.
    let h = w.spawn(Kind::Husk, vec3(-4.0, 0.0, 0.0));
    w.enemies[h].hp = 0;
    w.enemies[h].state = EState::Dead;
    w.step(&Actions::default(), &t);
    assert!(w.pools.is_empty());
}

/// 웅덩이에 선 방랑자: 번지는 동안은 안 탄다(쓰러뜨린 손이 물러날 틈), 다 번지면 작은 한 대 — 맞은 뒤의 무적 동안은 다시 안 타고,
/// 밖에 서 있거나 뛰어 지나면 안 탄다.
#[test]
fn the_pool_burns_the_wanderer_only_once_kindled_and_only_on_the_ground() {
    let t = Tuning::default();
    let mut w = yard_with_pool(Vec3::ZERO);
    for _ in 0..ticks(LAMP_POOL_KINDLE) - 2 {
        w.step(&Actions::default(), &t);
    }
    assert_eq!(w.player.hp, 990, "kindling does not burn");
    let mut hurts = 0;
    for _ in 0..12 {
        for e in w.step(&Actions::default(), &t) {
            if e == Event::PlayerHurt {
                hurts += 1;
            }
        }
    }
    assert_eq!(hurts, 1, "one small blow, then the after-hit window");
    assert_eq!(w.player.hp, 990 - LAMP_POOL_BLOW);
    assert!(
        LAMP_POOL_BLOW < crate::tuning::MOB_BLOW,
        "smaller than a mob's blow"
    );
    // 테 바깥 · 뛰어 넘는 몸.
    let run = |at: Vec3, jump: bool| -> i32 {
        let mut w = yard_with_pool(at);
        for _ in 0..ticks(LAMP_POOL_KINDLE + 1.0) {
            w.player.hurt.left = 0.0;
            w.player.state = PState::Idle;
            w.player.pos = at;
            if jump {
                w.player.air = 2.0;
            }
            w.step(&Actions::default(), &t);
        }
        990 - w.player.hp
    };
    let outside = LAMP_POOL_RADIUS + crate::tuning::PLAYER_RADIUS + 0.2;
    assert_eq!(run(vec3(outside, 0.0, 0.0), false), 0, "outside the rim");
    assert_eq!(run(Vec3::ZERO, true), 0, "jumped over");
    assert!(
        run(vec3(LAMP_POOL_RADIUS - 0.2, 0.0, 0.0), false) > 0,
        "inside the rim"
    );
}

/// 타는 웅덩이는 구르기로 지난다: 구르는 동안의 무적이 통한다(방랑자가 맞는 곳은 `wanderer_takes_hit` 하나).
#[test]
fn a_roll_carries_the_wanderer_across_a_burning_pool() {
    let t = Tuning::default();
    let mut w = yard_with_pool(vec3(0.0, 0.0, 6.0));
    for _ in 0..ticks(LAMP_POOL_KINDLE) {
        w.step(&Actions::default(), &t);
    }
    assert!(w.pools[0].burning());
    w.player.pos = Vec3::ZERO;
    w.player.state = PState::Dodge {
        t: 0.0,
        dir: vec3(1.0, 0.0, 0.0),
    };
    let ev = w.step(&Actions::default(), &t);
    assert!(matches!(w.player.state, PState::Dodge { .. }));
    assert!(!ev.contains(&Event::PlayerHurt));
    assert_eq!(w.player.hp, 990);
}

/// 웅덩이는 누구 편도 아니다: 그 안에 선 적에게 잔불이 쌓여 불이 붙는다 — 밖의 적 · 싸움 밖(돌아가는) 적은 아니다.
#[test]
fn the_pool_kindles_the_enemies_standing_in_it() {
    let t = Tuning::default();
    let mut w = yard_with_pool(vec3(0.0, 0.0, 14.0));
    let inside = w.spawn(Kind::Husk, vec3(0.6, 0.0, 0.0));
    let outside = w.spawn(Kind::Husk, vec3(LAMP_POOL_RADIUS + 1.5, 0.0, 0.0));
    let away = w.spawn(Kind::Husk, vec3(-0.6, 0.0, 0.0));
    for i in [inside, outside, away] {
        w.enemies[i].place(0.0);
        w.enemies[i].set_tier(9);
    }
    // 돌아가는 적: 제자리는 멀리(웅덩이 밖) — 지나는 동안은 싸움 밖이라 타지 않는다.
    w.enemies[away].home = Some((vec3(-20.0, 0.0, 0.0), 0.0));
    w.enemies[away].give_up();
    let mut burned = false;
    for _ in 0..ticks(LAMP_POOL_KINDLE + 2.0) {
        // 선 자리를 지킨다(쫓아 나가지 않게) — 웅덩이 안에 서 있는 동안의 일만 본다.
        w.enemies[inside].pos = vec3(0.6, 0.0, 0.0);
        w.enemies[outside].pos = vec3(LAMP_POOL_RADIUS + 1.5, 0.0, 0.0);
        w.enemies[away].pos = vec3(-0.6, 0.0, 0.0);
        assert!(w.enemies[away].retreating());
        for e in w.step(&Actions::default(), &t) {
            if matches!(
                e,
                Event::Ail {
                    kind: crate::status::Kind::Ember,
                    ..
                }
            ) {
                burned = true;
            }
        }
    }
    assert!(burned, "the husk in the pool catches fire");
    assert!(w.enemies[inside].ail.burn > 0 || w.enemies[inside].hp < w.enemies[inside].max_hp);
    assert_eq!(w.enemies[outside].ail.burn, 0);
    assert_eq!(w.enemies[outside].hp, w.enemies[outside].max_hp);
    assert_eq!(w.enemies[away].ail.burn, 0, "out of the fight");
}

/// 쉬기 · 다시 서기는 적을 다시 세우며 웅덩이를 지운다(지난 싸움의 불이 남지 않는다) — `StageRun`이 남는 고리와 함께 지운다.
#[test]
fn the_stage_clears_pools_with_the_other_enemy_leavings() {
    let src = include_str!("../../stage/mod.rs");
    assert_eq!(
        src.matches("w.lingers.clear();").count(),
        src.matches("w.pools.clear();").count()
    );
}

/// 불이 붙는 순간을 알린다(0356): 다 번진 틱에 `LampIgnite` 한 번 — 그 전에도, 타는 동안에도 다시 나지 않는다.
#[test]
fn a_pool_announces_once_when_it_catches_fire() {
    let t = Tuning::default();
    let mut w = yard_with_pool(vec3(0.0, 0.0, 12.0));
    let mut lit_at = Vec::new();
    for k in 0..ticks(LAMP_POOL_KINDLE + LAMP_POOL_BURN) {
        let was = w.pools.first().is_some_and(|p| p.burning());
        let ev = w.step(&Actions::default(), &t);
        let n = ev
            .iter()
            .filter(
                |e| matches!(e, Event::LampIgnite { radius, .. } if *radius == LAMP_POOL_RADIUS),
            )
            .count();
        if n > 0 {
            assert!(!was && w.pools[0].burning(), "the tick it starts burning");
            lit_at.push((k, n));
        }
    }
    assert_eq!(lit_at.len(), 1, "once");
    assert_eq!(lit_at[0].1, 1);
}
