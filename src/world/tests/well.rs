//! 마른 우물지기(0390 7절 — 목마른 뿌리의 문지기): 마른 우물과 물길 사이의 일, 2단계의 끌림. 마당은 `scenario::sluices::keeper`
//! (우물은 (0, −6.8), 물길은 동 · 서 x = ±14부터 바깥으로).
use super::*;
use crate::enemy::{Chore, Pail};
use crate::scenario::sluices::KEEPER_LIP;
use crate::tuning::{TICK_DT, WELL_CHORE_BLOWS, WELL_LADEN_BLOWS, WELL_RAYS, WELL_TETHER};

/// 방랑자는 `at`에 서서 맞지 않고, 우물지기는 쫓는 중.
fn yard(at: Vec3) -> World {
    let mut w = crate::scenario::build(crate::scenario::Scenario::Wellkeeper);
    w.player.pos = at;
    w.player.prev = at;
    w.enemies[0].state = EState::Chase;
    w
}

/// `secs`초 안에 `until`이 참이 될 때까지. 방랑자는 제자리에서 다치지 않는다.
fn run(w: &mut World, secs: f32, mut until: impl FnMut(&World) -> bool) -> bool {
    let t = Tuning::default();
    let at = w.player.pos;
    for _ in 0..(secs / TICK_DT) as usize {
        w.player.hp = w.player.max_hp;
        w.player.pos = at;
        w.step(&Actions::default(), &t);
        if until(w) {
            return true;
        }
    }
    false
}

fn pail(w: &World) -> Pail {
    w.enemies[0].bucket.as_ref().unwrap().pail
}

/// 물이 없어도 할 일은 있다: 몇 번 치고 우물로 가서 숙여 마른 흙을 긁고, 부으면 다시 빈다.
#[test]
fn with_no_water_it_scrapes_the_well_and_pours_the_dry_earth() {
    let mut w = yard(vec3(0.0, 0.0, 2.0));
    let mut stooped = false;
    let filled = run(&mut w, 30.0, |w| {
        stooped |= matches!(w.enemies[0].chore(), Chore::Bend { from: None, .. });
        pail(w) == Pail::Earth
    });
    assert!(
        stooped && filled,
        "it stoops over the well and comes up with earth"
    );
    assert!(
        w.enemies[0].atk_count >= WELL_CHORE_BLOWS,
        "after some blows"
    );
    // 붓기: 원판 셋이 방랑자의 자리에.
    let mut discs = Vec::new();
    let empty = run(&mut w, 12.0, |w| {
        if let Some(at) = w.enemies[0].plant_at {
            if discs.last() != Some(&(w.enemies[0].spits, at)) {
                discs.push((w.enemies[0].spits, at));
            }
        }
        pail(w) == Pail::Empty
    });
    assert!(empty);
    assert_eq!(discs.len(), crate::tuning::WELL_POURS as usize, "{discs:?}");
}

/// 물길이 새로 흐르면 하던 일을 두고 물가로 가서 오래 숙이고, 물을 들면 휘두름이 느리고 멀다 — 부으면 다시 빈다.
#[test]
fn it_leaves_you_for_fresh_water_and_comes_back_slow_and_long() {
    let mut w = yard(vec3(0.0, 0.0, 2.0));
    let dry = (w.enemies[0].slam_reach(), {
        w.enemies[0].atk = Atk::Slam;
        w.enemies[0].tele_dur()
    });
    w.pull_sluice(1);
    let bent = run(&mut w, 15.0, |w| {
        matches!(w.enemies[0].chore(), Chore::Bend { from: Some(1), .. })
    });
    assert!(bent && w.enemies[0].pos.x > 10.0, "{:?}", w.enemies[0].pos);
    let t0 = w.time;
    assert!(run(&mut w, 6.0, |w| pail(w) == Pail::Water));
    assert!(w.time - t0 > crate::tuning::WELL_FILL - 0.1, "the long gap");
    let en = &mut w.enemies[0];
    en.atk = Atk::Slam;
    en.rhythm.tempo = crate::enemy::Tempo::Normal;
    assert!(en.slam_reach() > dry.0 && en.tele_dur() > dry.1);
    let n = w.enemies[0].atk_count;
    assert!(run(&mut w, 30.0, |w| pail(w) == Pail::Empty));
    assert!(w.enemies[0].atk_count - n > WELL_LADEN_BLOWS);
    // 같은 물에는 곧장 다시 가지 않는다 — 다음은 제 차례(나르기)로.
    assert_eq!(w.enemies[0].chore(), Chore::None);
    run(&mut w, 0.3, |_| false);
    assert_eq!(w.enemies[0].chore(), Chore::None);
}

/// 숙이고 있을 때 다른 쪽을 열면 돌아선다(미끼).
#[test]
fn opening_the_other_channel_turns_it_around() {
    let mut w = yard(vec3(0.0, 0.0, 2.0));
    w.pull_sluice(0);
    assert!(run(&mut w, 15.0, |w| matches!(
        w.enemies[0].chore(),
        Chore::Bend { from: Some(0), .. }
    )));
    w.pull_sluice(1);
    assert!(run(&mut w, 2.0, |w| w.enemies[0].chore() == Chore::Go));
    assert_eq!(pail(&w), Pail::Empty);
    assert!(run(&mut w, 15.0, |w| matches!(
        w.enemies[0].chore(),
        Chore::Bend { from: Some(1), .. }
    )));
}

/// 숙인 동안 맞아도 그 일을 마저 한다 — 치라고 있는 틈이다. 맞는 피해는 그대로 든다.
#[test]
fn it_can_be_struck_while_it_stoops() {
    let mut w = yard(vec3(0.0, 0.0, 2.0));
    w.pull_sluice(1);
    assert!(run(&mut w, 15.0, |w| matches!(
        w.enemies[0].chore(),
        Chore::Bend { from: Some(1), .. }
    )));
    let en = &w.enemies[0];
    let (hp, at) = (en.hp, en.pos - en.facing_dir() * 2.5);
    w.player.pos = at;
    w.player.prev = at;
    w.player.facing = w.enemies[0].facing;
    let t = Tuning::default();
    for k in 0..90 {
        let a = Actions {
            attack: k % 20 == 0,
            ..Actions::default()
        };
        w.step(&a, &t);
    }
    assert!(w.enemies[0].hp < hp);
    assert!(matches!(w.enemies[0].chore(), Chore::Bend { .. }));
}

/// 2단계: 우물의 뿌리가 붙잡아 멀리 못 가고, 끌려가 버틴 뒤 내려찍어 우물 둘레로 줄을 뻗는다 — 물이 흐르는 쪽은 빼고.
#[test]
fn roused_it_is_held_by_the_well_and_the_roots_spare_the_wet_side() {
    let rays = |open: Option<usize>| {
        let mut w = yard(vec3(0.0, 0.0, 8.0));
        if let Some(k) = open {
            w.pull_sluice(k);
        }
        w.enemies[0].hp = w.enemies[0].max_hp / 2;
        assert!(run(&mut w, 6.0, |w| w.enemies[0].roused
            && !w.enemies[0].rising()));
        let mut braced = false;
        let mut far = 0.0f32;
        let out = run(&mut w, 40.0, |w| {
            let en = &w.enemies[0];
            braced |= matches!(en.chore(), Chore::Brace(_));
            far = far.max(vec2(en.pos.x - KEEPER_LIP.x, en.pos.z - KEEPER_LIP.z).length());
            en.atk == Atk::Stomp && matches!(en.state, EState::Wave { .. })
        });
        assert!(braced && out, "dragged back, braced, then the roots");
        assert!(far <= WELL_TETHER + 0.3, "{far}");
        let en = &w.enemies[0];
        en.root_lines()
            .into_iter()
            .map(|(yaw, len)| (en.dir_at(yaw), len))
            .collect::<Vec<_>>()
    };
    let dry = rays(None);
    assert_eq!(dry.len(), WELL_RAYS);
    assert!(dry.iter().any(|(d, _)| d.x > 0.5) && dry.iter().any(|(d, _)| d.x < -0.5));
    let wet = rays(Some(1));
    assert!(!wet.is_empty() && wet.len() < WELL_RAYS);
    assert!(wet.iter().all(|(d, _)| d.x < 0.51), "{wet:?}");
}

/// 우물은 몸을 막고, 싸움이 끝나도 하나뿐이다.
#[test]
fn there_is_one_well_and_it_is_solid() {
    let mut w = yard(vec3(0.0, 0.0, 2.0));
    let n = w.obstacles.len();
    let at = w.well.unwrap();
    assert!(w.obstacles.iter().any(|o| o.min.x < at.x && o.max.x > at.x));
    w.spawn(Kind::Wellkeeper, KEEPER_LIP);
    assert_eq!(w.obstacles.len(), n);
}
