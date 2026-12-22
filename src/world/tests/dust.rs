//! 먼지 잔재(0390 6절 — 목마른 뿌리의 잡몹): 맞으면 먼지가 일어 안개처럼 가린다. 한 마리에 하나, 물길 위에서는 일지 않는다.
use super::*;
use crate::tuning::{DUST_R, DUST_REST, DUST_TIME, TICK_DT};

fn run(w: &mut World, secs: f32) -> Vec<Event> {
    let t = Tuning::default();
    (0..(secs / TICK_DT).ceil() as usize)
        .flat_map(|_| w.step(&Actions::default(), &t))
        .collect()
}

fn rises(ev: &[Event]) -> usize {
    ev.iter()
        .filter(|e| matches!(e, Event::DustRise { .. }))
        .count()
}

/// 방랑자에게서 먼 곳에 먼지 잔재 하나(걸어오는 동안 닿지 않는다).
fn yard() -> (World, usize) {
    let mut w = World::new("test", 40.0);
    w.player.pos = vec3(0.0, 0.0, 30.0);
    w.player.prev = w.player.pos;
    let i = w.spawn(Kind::DustHusk, vec3(0.0, 0.0, -20.0));
    (w, i)
}

/// 맞지 않으면 먼지가 없다. 맞으면 그 자리에 `DUST_R`의 먼지가 서고, 그 안의 것은 락온에 잡히지 않고, `DUST_TIME` 뒤 걷힌다.
#[test]
fn a_blow_raises_dust_that_hides_it_for_a_while() {
    let (mut w, i) = yard();
    assert_eq!(rises(&run(&mut w, 0.5)), 0);
    w.enemies[i].struck();
    let at = w.enemies[i].pos;
    let ev = run(&mut w, TICK_DT);
    assert_eq!(rises(&ev), 1);
    assert_eq!(w.clouds.len(), 1);
    assert!((w.clouds[0].r, w.clouds[0].haze) == (DUST_R, Haze::Dust));
    assert!(w.fogged(at) && !w.lock_sees(&w.enemies[i]));
    run(&mut w, DUST_TIME + 0.1);
    assert!(w.clouds.is_empty() && w.lock_sees(&w.enemies[i]));
}

/// 한 마리에 하나: 잇달아 맞아도 `DUST_REST`가 지나야 다시 인다. 쉬는 동안 맞은 것이 뒤늦게 터지지 않는다.
#[test]
fn one_husk_raises_one_cloud_until_it_has_rested() {
    let (mut w, i) = yard();
    let mut n = 0;
    for _ in 0..((DUST_REST - 0.3) / 0.25) as usize {
        w.enemies[i].struck();
        n += rises(&run(&mut w, 0.25));
    }
    assert_eq!(n, 1);
    assert_eq!(rises(&run(&mut w, 1.0)), 0, "no late cloud");
    w.enemies[i].struck();
    assert_eq!(rises(&run(&mut w, TICK_DT)), 1);
}

/// 물이 흐르는 칸 위에서는 일지 않는다 — 같은 칸이 마르면 인다. 쓰러뜨린 타도 먼지를 내지 않는다.
#[test]
fn no_dust_over_running_water_nor_from_the_felling_blow() {
    for wet in [true, false] {
        let mut w = crate::scenario::build(crate::scenario::Scenario::Sluices);
        w.player.pos = vec3(0.0, 0.0, 12.0);
        if wet {
            w.sluices.settle(Some(0));
            w.sync_sluices();
        }
        let i = w.spawn(Kind::DustHusk, vec3(-4.0, 0.0, -8.0));
        assert_eq!(w.ground.as_ref().unwrap().wet(w.enemies[i].pos), wet);
        w.enemies[i].struck();
        assert_eq!(rises(&run(&mut w, TICK_DT)), !wet as usize);
    }
    let (mut w, i) = yard();
    w.enemies[i].struck();
    w.enemies[i].hp = 0;
    w.enemies[i].state = EState::Dead;
    assert_eq!(rises(&run(&mut w, 0.5)), 0);
}

/// 먼지를 내는 것은 먼지 잔재뿐이다.
#[test]
fn only_the_dust_husk_raises_dust() {
    for d in crate::species::ALL {
        let mut en = crate::enemy::Enemy::new(d.kind, Vec3::ZERO);
        en.struck();
        assert_eq!(en.dust_due, d.kind == Kind::DustHusk, "{:?}", d.kind);
    }
}
