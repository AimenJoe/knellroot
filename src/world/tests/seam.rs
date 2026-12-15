//! 모인 실(0388 4절 — 빈 자리의 기믹): 구덩이는 걷기를 막고 탄은 넘긴다, 실벽은 둘 다 막는다. 매듭은 손의 타 · 탄으로만 닳고(스킬은
//! 아니다) 끊기면 벽은 예고 뒤 구덩이 쪽으로 쓰러져 다리가 된다(띠 안의 방랑자는 한 대, 적은 큰 피해 + 휘청, 큰 적은 피해만 —
//! 쓰러뜨리지는 않는다). 다리는 흔들리다 내려앉고(위의 방랑자는 다치지 않고 가까운 끝으로, 적은 끌려 큰 피해 + 휘청, 엘리트 · 큰
//! 적은 반) 풀린 실은 짝 자리에 새 다리로 눕는다.
use super::*;
use crate::tuning::{
    SEAM_CRUSH, SEAM_CRUSH_STAGGER, SEAM_DRAG, SEAM_DRAG_STAGGER, SEAM_FALL_TELE, SEAM_GATHER,
    SEAM_KNOT_WEAR, SEAM_SWAY, TICK_DT,
};
use crate::world::seam::{BridgeState, Seam, WallState};

fn ticks(secs: f32) -> usize {
    (secs / TICK_DT).ceil() as usize
}

fn steps(w: &mut World, t: &Tuning, a: Actions, n: usize) -> Vec<Event> {
    let mut ev = Vec::new();
    for _ in 0..n {
        ev.extend(w.step(&a, t));
    }
    ev
}

/// 구덩이: x -4 ~ 4(다섯 칸) × z -6 · -8(두 줄), 칸 2 m.
fn pits() -> Vec<Vec3> {
    let mut v = Vec::new();
    for z in [-6.0, -8.0] {
        for x in [-4.0, -2.0, 0.0, 2.0, 4.0] {
            v.push(vec3(x, 0.0, z));
        }
    }
    v
}

/// 구덩이 남쪽 가장자리(z -4, x `x`)에 북으로 쓰러지는 실벽 하나(띠 6 m — 구덩이 두 줄 + 너머 한 칸), 매듭은 발치 양옆(x ± 2).
/// 방랑자는 먼 곳.
fn wall_world(x: f32) -> World {
    let mut w = World::new("test", 40.0);
    let mut s = Seam::new(pits(), 2.0);
    s.add_wall(
        &[vec3(x, 0.0, -4.0)],
        &[vec3(x - 2.0, 0.0, -4.0), vec3(x + 2.0, 0.0, -4.0)],
        vec3(0.0, 0.0, -1.0),
        6.0,
    );
    w.seam = s;
    w.sync_seam();
    w.player.pos = vec3(20.0, 0.0, 20.0);
    w.player.prev = w.player.pos;
    w
}

/// 가운데 열(x 0)에 다리 하나(매듭은 남쪽 끝 곁), 짝 자리는 서쪽 열(x -4). 방랑자는 먼 곳.
fn bridge_world() -> World {
    let mut w = World::new("test", 40.0);
    let mut s = Seam::new(pits(), 2.0);
    s.add_bridge(
        (
            &[vec3(0.0, 0.0, -6.0), vec3(0.0, 0.0, -8.0)],
            vec3(1.5, 0.0, -4.0),
        ),
        (
            &[vec3(-4.0, 0.0, -6.0), vec3(-4.0, 0.0, -8.0)],
            vec3(-2.5, 0.0, -4.0),
        ),
    );
    w.seam = s;
    w.sync_seam();
    w.player.pos = vec3(20.0, 0.0, 20.0);
    w.player.prev = w.player.pos;
    w
}

/// 걸어서 -z로 2초 — 남쪽(z -2)에서 출발해 어디까지 가나.
fn walk_north(w: &mut World, t: &Tuning, x: f32) -> f32 {
    w.view_yaw = Some(0.0);
    w.player.pos = vec3(x, 0.0, -2.0);
    w.player.prev = w.player.pos;
    steps(
        w,
        t,
        Actions {
            move_dir: vec2(0.0, 1.0),
            ..Default::default()
        },
        ticks(2.0),
    );
    w.player.pos.z
}

/// 구덩이는 걸어서 못 건넌다(누운 다리 위로는 건넌다) — 탄은 구덩이 위로 넘어 너머의 적에 닿고, 서 있는 실벽은 탄도 막는다.
#[test]
fn pits_stop_feet_not_bolts_and_a_standing_wall_stops_both() {
    let t = Tuning::default();
    let mut w = bridge_world();
    assert!(walk_north(&mut w, &t, 4.0) > -5.0, "the pit stops the walk");
    let mut w = bridge_world();
    assert!(walk_north(&mut w, &t, 0.0) < -9.0, "the bridge carries it");
    // 탄: 구덩이 한 줄(z -4) 너머의 적 — 실벽(구덩이 북쪽 가장자리 z -6에 선)이 없으면 닿고, 있으면 막힌다.
    for wall in [false, true] {
        let mut w = World::new("test", 40.0);
        let row: Vec<Vec3> = [-4.0, -2.0, 0.0, 2.0, 4.0]
            .map(|x| vec3(x, 0.0, -4.0))
            .to_vec();
        let mut s = Seam::new(row, 2.0);
        if wall {
            s.add_wall(
                &[vec3(0.0, 0.0, -6.0)],
                &[vec3(-2.0, 0.0, -6.0), vec3(2.0, 0.0, -6.0)],
                vec3(0.0, 0.0, 1.0),
                4.0,
            );
        }
        w.seam = s;
        w.sync_seam();
        w.player.pos = vec3(0.0, 0.0, -2.2);
        w.player.prev = w.player.pos;
        let i = mob_with(&mut w, vec3(0.0, 0.0, -8.0), 500);
        idle(&mut w);
        press(
            &t,
            &mut w,
            Actions {
                cast: true,
                ..Default::default()
            },
            90,
        );
        assert_eq!(
            w.enemies[i].hp < 500,
            !wall,
            "wall {wall}: bolt over the pit reaches the far foe"
        );
    }
}

/// 매듭은 손의 타로 닳아 넷쯤에 끊기고(`SEAM_KNOT_WEAR`), 탄도 닳게 한다 — 스킬(광역)은 닳게 하지 않는다. 끊기면 벽이 쓰러지기
/// 시작한다.
#[test]
fn knots_wear_from_the_blade_and_bolts_only() {
    let t = Tuning::default();
    // 손: 매듭(x 2, z -4)을 바로 앞(-z 1.4 m)에 두고 휘두른다.
    let mut w = wall_world(0.0);
    w.player.pos = vec3(2.0, 0.0, -2.6);
    w.player.prev = w.player.pos;
    let (mut wears, mut cut) = (Vec::new(), None);
    for i in 0..ticks(8.0) {
        if i % 40 == 0 {
            // 휘두르며 내딛은 걸음을 되돌린다 — 매듭은 늘 앞 1.4 m.
            w.player.pos = vec3(2.0, 0.0, -2.6);
            w.player.prev = w.player.pos;
        }
        let a = Actions {
            attack: i % 40 == 0,
            ..Default::default()
        };
        let ev = w.step(&a, &t);
        let k = w.seam.walls[0].knots[1].wear;
        if wears.last() != Some(&k) && k > 0 {
            wears.push(k);
        }
        if ev.iter().any(|e| matches!(e, Event::KnotCut { .. })) {
            cut = Some(wears.len());
            break;
        }
    }
    let n = cut.unwrap_or_else(|| panic!("the blade cuts the knot: {wears:?}"));
    assert!((3..=5).contains(&n), "{n} blows ({wears:?})");
    assert!(*wears.last().unwrap() >= SEAM_KNOT_WEAR);
    assert!(matches!(w.seam.walls[0].state, WallState::Falling(_)));
    assert_eq!(w.seam.walls[0].knots[0].wear, 0, "the other knot untouched");

    // 탄: 매듭이 탄의 길(-z) 위 — 벽은 비켜 선다.
    let mut w = wall_world(6.0);
    w.player.pos = vec3(4.0, 0.0, 2.0);
    w.player.prev = w.player.pos;
    let ev = press(
        &t,
        &mut w,
        Actions {
            cast: true,
            ..Default::default()
        },
        60,
    );
    assert!(ev.iter().any(|e| matches!(e, Event::Cast { .. })));
    assert!(w.seam.walls[0].knots[0].wear > 0, "a bolt wears the knot");

    // 스킬: 둘레를 다 치는 회오리 곁의 매듭은 그대로.
    let mut w = wall_world(0.0);
    w.player.pos = vec3(2.0, 0.0, -2.6);
    w.player.prev = w.player.pos;
    w.set_skills([crate::skills::Id::Whirl, crate::skills::Id::Cut]);
    let mut ev = w.step(
        &Actions {
            skill1: true,
            ..Default::default()
        },
        &t,
    );
    ev.extend(steps(&mut w, &t, Actions::default(), ticks(1.5)));
    assert!(
        ev.iter().any(|e| matches!(e, Event::SkillStart { .. })),
        "the skill went off"
    );
    assert_eq!(w.seam.walls[0].knots[1].wear, 0, "skills leave knots be");
}

/// 끊긴 벽은 `SEAM_FALL_TELE` 동안 띠를 예고하고 쓰러진다: 띠 안의 방랑자는 한 대(한 번), 쓰러진 뒤 구덩이 위로 걸어 건넌다.
#[test]
fn a_cut_wall_tells_then_falls_into_a_bridge_and_strikes_the_wanderer_once() {
    let t = Tuning::default();
    let mut w = wall_world(0.0);
    // 띠 끝(구덩이 너머)에 선 방랑자.
    w.player.pos = vec3(0.0, 0.0, -10.0);
    w.player.prev = w.player.pos;
    let hp = w.player.hp;
    w.seam.walls[0].state = WallState::Falling(0.0);
    let mut hurt = 0;
    let mut last = hp;
    let mut ev = Vec::new();
    for i in 0..ticks(SEAM_FALL_TELE + 1.0) {
        ev.extend(w.step(&Actions::default(), &t));
        if w.player.hp < last {
            hurt += 1;
            assert!(
                i as f32 * TICK_DT >= SEAM_FALL_TELE - 2.0 * TICK_DT,
                "not before the tell ends"
            );
        }
        last = w.player.hp;
        if (i as f32) * TICK_DT < SEAM_FALL_TELE * 0.5 {
            assert!(w.seam.walls[0].telling().unwrap() < 0.6);
        }
    }
    assert_eq!(hurt, 1, "one blow");
    assert_eq!(w.seam.walls[0].state, WallState::Down);
    assert_eq!(
        ev.iter()
            .filter(|e| matches!(e, Event::SeamFall { .. }))
            .count(),
        1
    );
    // 쓰러진 벽은 다리 — 남쪽에서 걸어 건넌다(옆 열은 그대로 구덩이).
    w.player.hp = hp;
    assert!(walk_north(&mut w, &t, 0.0) < -9.0, "over the fallen wall");
    assert!(
        walk_north(&mut w, &t, 4.0) > -5.0,
        "the rest is still a pit"
    );
}

/// 쓰러지는 벽에 깔린 적: 잡몹은 큰 피해 + 휘청, 문지기는 피해만 — 체력이 적어도 쓰러지지는 않는다(1이 남는다). 띠 밖의 적은 그대로.
#[test]
fn a_falling_wall_crushes_foes_in_its_lane_but_fells_none() {
    let t = Tuning::default();
    let mut w = wall_world(0.0);
    let mob = mob_with(&mut w, vec3(-0.4, 0.0, -10.0), 500);
    let weak = mob_with(&mut w, vec3(0.5, 0.0, -10.6), 10);
    let out = mob_with(&mut w, vec3(4.0, 0.0, -10.5), 500);
    let boss = mob_with(&mut w, vec3(0.0, 0.0, -9.4), 500);
    w.enemies[boss].boss = true;
    for i in [mob, weak, out, boss] {
        w.enemies[i].state = EState::Recover { t: -1000.0 };
    }
    w.seam.walls[0].state = WallState::Falling(SEAM_FALL_TELE - TICK_DT * 0.5);
    w.step(&Actions::default(), &t);
    assert_eq!(w.seam.walls[0].state, WallState::Down);
    assert_eq!(w.enemies[mob].hp, 500 - SEAM_CRUSH);
    assert!(
        matches!(w.enemies[mob].state, EState::Stagger { dur, .. } if (dur - SEAM_CRUSH_STAGGER).abs() < 1e-4)
    );
    assert_eq!(w.enemies[weak].hp, 1, "crushed, not felled");
    assert!(w.enemies[weak].alive());
    assert_eq!(w.enemies[out].hp, 500, "out of the lane");
    assert_eq!(
        w.enemies[boss].hp,
        500 - SEAM_CRUSH,
        "the big one takes the blow"
    );
    assert!(
        !matches!(w.enemies[boss].state, EState::Stagger { .. }),
        "and does not stagger"
    );
}

/// 다리의 매듭이 끊기면 `SEAM_SWAY` 흔들린 뒤 내려앉는다 — 위의 방랑자는 다치지 않고 가까운 끝으로 내려선다. 풀린 실은
/// `SEAM_GATHER` 뒤 짝 자리에 눕고(그 자리로 건넌다, 옛 자리는 구덩이), 그 매듭을 다시 끊으면 처음 자리로 돌아온다.
#[test]
fn a_cut_bridge_sways_drops_the_wanderer_at_an_end_and_lies_again_at_its_pair() {
    let t = Tuning::default();
    let mut w = bridge_world();
    w.player.pos = vec3(0.0, 0.0, -7.5);
    w.player.prev = w.player.pos;
    let hp = w.player.hp;
    w.seam.bridges[0].state = BridgeState::Sway(0.0);
    let mut ev = steps(&mut w, &t, Actions::default(), ticks(SEAM_SWAY) + 1);
    assert!(matches!(w.seam.bridges[0].state, BridgeState::Gather(_)));
    assert_eq!(w.player.hp, hp, "set down unharmed");
    assert!(
        (w.player.pos.z + 10.0).abs() < 0.5 && w.player.pos.x.abs() < 0.5,
        "at the near end: {:?}",
        w.player.pos
    );
    ev.extend(steps(
        &mut w,
        &t,
        Actions::default(),
        ticks(SEAM_GATHER) + 1,
    ));
    let b = &w.seam.bridges[0];
    assert_eq!((b.at, b.state), (1, BridgeState::Lying));
    assert_eq!(b.spots[1].knot.wear, 0, "a fresh knot");
    assert!(ev.iter().any(|e| matches!(e, Event::SeamLay { .. })));
    assert!(walk_north(&mut w, &t, 0.0) > -5.0, "the old spot is a pit");
    assert!(
        walk_north(&mut w, &t, -4.0) < -9.0,
        "the pair spot carries it"
    );
    // 다시 끊으면 처음 자리로.
    w.player.pos = vec3(20.0, 0.0, 20.0);
    w.player.prev = w.player.pos;
    w.seam.bridges[0].state = BridgeState::Sway(0.0);
    steps(
        &mut w,
        &t,
        Actions::default(),
        ticks(SEAM_SWAY + SEAM_GATHER) + 2,
    );
    assert_eq!(w.seam.bridges[0].at, 0, "back where it first lay");
    assert!(walk_north(&mut w, &t, 0.0) < -9.0);
}

/// 내려앉는 다리 위의 적은 끌려 내려가 가까운 끝에서 큰 피해 + 휘청 — 엘리트는 피해 반, 문지기는 피해 반에 휘청도 없다. 쓰러뜨리지는
/// 않는다.
#[test]
fn a_dropping_bridge_drags_its_foes_to_the_ends() {
    let t = Tuning::default();
    let mut w = bridge_world();
    let mob = mob_with(&mut w, vec3(0.0, 0.0, -6.2), 500);
    let elite = mob_with(&mut w, vec3(0.3, 0.0, -8.0), 500);
    w.enemies[elite].elite = Some(crate::enemy::Affix::Hardened);
    let boss = mob_with(&mut w, vec3(-0.3, 0.0, -7.4), 30);
    w.enemies[boss].boss = true;
    for i in [mob, elite, boss] {
        w.enemies[i].state = EState::Recover { t: -1000.0 };
    }
    w.seam.bridges[0].state = BridgeState::Sway(SEAM_SWAY - TICK_DT * 0.5);
    w.step(&Actions::default(), &t);
    assert!(matches!(w.seam.bridges[0].state, BridgeState::Gather(_)));
    let ends = w.seam.bridges[0].spots[0].ends;
    for i in [mob, elite, boss] {
        let p = w.enemies[i].pos;
        assert!(
            ends.iter()
                .any(|e| vec2(e.x - p.x, e.z - p.z).length() < 1.0),
            "{i} at an end: {p:?}"
        );
    }
    assert!((w.enemies[mob].pos.z + 4.0).abs() < 1.0, "the near end");
    assert_eq!(w.enemies[mob].hp, 500 - SEAM_DRAG);
    assert!(
        matches!(w.enemies[mob].state, EState::Stagger { dur, .. } if (dur - SEAM_DRAG_STAGGER).abs() < 1e-4)
    );
    assert_eq!(w.enemies[elite].hp, 500 - SEAM_DRAG / 2);
    assert_eq!(w.enemies[boss].hp, 30 - SEAM_DRAG / 2);
    assert!(!matches!(w.enemies[boss].state, EState::Stagger { .. }));
}

/// 내려앉는 다리에 끌려 내려간 실 감긴 잔재(0388 6절): 매듭은 구덩이 위를 가로질러 끌려오지 않고, 몸이 끌려 온 쪽 너머(끝의 바닥)에
/// 새로 놓인다 — 몸은 휘청이지 않는다.
#[test]
fn a_dragged_strung_body_lays_its_knot_beyond_the_end() {
    let t = Tuning::default();
    let mut w = bridge_world();
    let s = w.spawn(Kind::Strung, vec3(0.0, 0.0, -6.2));
    w.enemies[s].hp = 100_000;
    w.enemies[s].state = EState::Recover { t: -1000.0 };
    w.step(&Actions::default(), &t);
    w.seam.bridges[0].state = BridgeState::Sway(SEAM_SWAY - TICK_DT * 0.5);
    w.step(&Actions::default(), &t);
    w.step(&Actions::default(), &t);
    let en = &w.enemies[s];
    assert!(
        (en.pos.z + 4.0).abs() < 1.0,
        "dragged to the near end: {:?}",
        en.pos
    );
    let knot = en.tether.as_ref().unwrap().knot;
    assert!(
        knot.z > en.pos.z + crate::tuning::STRUNG_TRAIL - 0.3,
        "beyond the end, off the pit: {knot:?}"
    );
    assert!(!matches!(en.state, EState::Stagger { .. }));
}
