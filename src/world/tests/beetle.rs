//! 수액 찾는 사슴벌레(0390 7절 — 목마른 뿌리의 필드 보스): 기둥에 박히는 턱, 받아치면 뒤집힘, 2단계의 토막. 마당은
//! `scenario::Scenario::Beetle`(사슴벌레는 (0, −2)에서 방랑자를 본다).
use super::*;
use crate::enemy::Atk;
use crate::tuning::{BEETLE_CHUNKS, BEETLE_FLIP, BEETLE_STUCK, TICK_DT};

fn yard() -> World {
    let mut w = crate::scenario::build(crate::scenario::Scenario::Beetle);
    w.enemies[0].state = EState::Chase;
    w.enemies[0].stand = 1.0;
    w
}

/// 기둥 하나만 (0, 0, 4)에 세우고 방랑자는 `at`에.
fn one_pillar(at: Vec3) -> World {
    let mut w = yard();
    let old: Vec<Aabb> = w.sap_pillars.iter().map(|p| p.body()).collect();
    w.obstacles.retain(|o| !old.contains(o));
    w.sap_pillars.clear();
    w.raise_sap_pillars([vec3(0.0, 0.0, 4.0)]);
    w.player.pos = at;
    w.player.prev = at;
    w
}

/// `until`까지 한 틱씩 — `hold`가 참이면 방랑자를 제자리에 둔다.
fn run(w: &mut World, secs: f32, mut until: impl FnMut(&mut World, &[Event]) -> bool) -> bool {
    let t = Tuning::default();
    for _ in 0..(secs / TICK_DT) as usize {
        w.player.hp = w.player.max_hp;
        let ev = w.step(&Actions::default(), &t);
        if until(w, &ev) {
            return true;
        }
    }
    false
}

/// 기둥 앞에 섰다가 달려오면 비킨다 — 턱이 박힐 때까지.
fn bait(w: &mut World) -> bool {
    run(w, 6.0, |w, _| {
        if matches!(w.enemies[0].state, EState::Charge { .. }) {
            w.player.pos.x = 5.0;
        }
        w.enemies[0].jammed()
    })
}

#[test]
fn a_ram_dodged_in_front_of_a_pillar_sticks_the_jaws_and_the_pillar_breaks_when_it_pulls_free() {
    let mut w = one_pillar(vec3(0.0, 0.0, 2.5));
    assert!(bait(&mut w), "the jaws stick");
    let en = &w.enemies[0];
    assert!(en.exposed > 0.0 && w.sap_pillars[0].up);
    assert!(matches!(en.state, EState::Stagger { dur, .. } if dur == BEETLE_STUCK));
    let body = w.sap_pillars[0].body();
    assert!(w.obstacles.contains(&body));
    let mut waited = 0.0;
    assert!(run(&mut w, 5.0, |_, ev| {
        waited += TICK_DT;
        ev.iter()
            .any(|e| matches!(e, Event::SapPillar { broke: true, .. }))
    }));
    assert!((waited - BEETLE_STUCK).abs() < 0.2, "stuck for {waited}");
    assert!(!w.sap_pillars[0].up && w.sap_pillars[0].chunks == BEETLE_CHUNKS);
    assert!(!w.obstacles.contains(&body), "nothing stands there now");
    assert!(!w.enemies[0].jammed());
}

#[test]
fn a_ram_with_no_pillar_in_its_way_does_not_stick() {
    let mut w = one_pillar(vec3(8.0, 0.0, -6.0));
    let mut rammed = false;
    let stuck = run(&mut w, 6.0, |w, _| {
        rammed |= matches!(w.enemies[0].state, EState::Charge { .. });
        w.enemies[0].jammed()
    });
    assert!(rammed && !stuck);
    assert!(w.sap_pillars[0].up);
}

#[test]
fn the_ram_cannot_be_parried_but_the_pinch_can_and_then_it_flips_over() {
    let t = Tuning::default();
    let mut w = one_pillar(vec3(0.0, 0.0, 0.5));
    w.player.facing = std::f32::consts::PI;
    let mut flipped = false;
    for _ in 0..(4.0 / TICK_DT) as usize {
        w.player.hp = w.player.max_hp;
        let en = &w.enemies[0];
        let mut a = Actions::default();
        if let EState::Tele { t: e } = en.state {
            assert_eq!(en.atk, Atk::Slam, "close by it pinches first");
            assert!(en.parryable());
            a.parry = en.tele_dur() - e <= 0.07;
        }
        w.step(&a, &t);
        if w.enemies[0].flipped() {
            flipped = true;
            break;
        }
    }
    assert!(flipped);
    assert!(w.enemies[0].exposed > BEETLE_FLIP - 0.1 && !w.enemies[0].jammed());
    let en = &mut w.enemies[0];
    en.atk = Atk::Charge;
    assert!(en.rams() && !en.parryable());
}

#[test]
fn roused_it_throws_the_chunks_of_broken_pillars_and_only_as_many_as_there_are() {
    let mut w = one_pillar(vec3(0.0, 0.0, 2.5));
    assert!(bait(&mut w));
    assert!(run(&mut w, 5.0, |w, _| !w.sap_pillars[0].up));
    // 1단계에는 던지지 않는다.
    let threw = |w: &World| w.enemies[0].atk == Atk::Plant && w.enemies[0].active();
    assert!(!run(&mut w, 12.0, |w, _| threw(w)));
    w.enemies[0].hp = w.enemies[0].max_hp / 2;
    let (mut n, mut last) = (0, false);
    run(&mut w, 60.0, |w, _| {
        let now = matches!(w.enemies[0].state, EState::Tele { .. }) && threw(w);
        n += u32::from(now && !last);
        last = now;
        false
    });
    assert_eq!(n, u32::from(BEETLE_CHUNKS), "one throw per chunk");
    assert_eq!(w.sap_pillars[0].chunks, 0);
}

#[test]
fn with_every_pillar_standing_the_roused_beetle_has_nothing_to_throw() {
    let mut w = one_pillar(vec3(8.0, 0.0, -6.0));
    w.enemies[0].hp = w.enemies[0].max_hp / 2;
    assert!(!run(&mut w, 20.0, |w, _| w.enemies[0].atk == Atk::Plant));
}

#[test]
fn the_pillars_stand_again_once_it_has_gone_home() {
    let mut w = one_pillar(vec3(0.0, 0.0, 2.5));
    assert!(bait(&mut w));
    assert!(run(&mut w, 5.0, |w, _| !w.sap_pillars[0].up));
    w.player.pos = vec3(0.0, 0.0, 11.0);
    w.enemies[0].state = EState::Dormant;
    run(&mut w, TICK_DT * 2.0, |_, _| false);
    assert!(w.sap_pillars[0].up && w.sap_pillars[0].chunks == 0);
    assert!(w.obstacles.contains(&w.sap_pillars[0].body()));
}

/// 돌진은 늘 멀리 지나가 선다 — 그래도 다음 수는 걸어와 집는 것이라, 기둥이 없어도 붙어 싸울 때가 온다.
#[test]
fn after_a_ram_it_walks_back_to_pinch_instead_of_ramming_again() {
    let mut w = one_pillar(vec3(8.0, 0.0, -6.0));
    let mut last = None;
    let mut blows = Vec::new();
    run(&mut w, 40.0, |w, _| {
        let en = &w.enemies[0];
        let tele = matches!(en.state, EState::Tele { .. });
        if tele && last != Some(en.atk_count) {
            last = Some(en.atk_count);
            blows.push(en.atk);
        }
        // 돌진은 비키고, 그 밖에는 제자리.
        if matches!(en.state, EState::Charge { .. }) {
            w.player.pos.x = 4.0;
        }
        false
    });
    assert!(blows.len() > 5);
    assert!(
        blows.windows(2).all(|b| b != [Atk::Charge, Atk::Charge]),
        "{blows:?}"
    );
}
