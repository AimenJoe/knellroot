//! 엮인 잔재(0386 6절 — 뿌리의 안쪽의 잡몹): 셋이 한 줄로 쫓는다 — 가운데가 이끌고 양끝은 그 옆을 지킨다. 하나가 쓰러지면 엮임이
//! 풀리고, 가운데가 먼저 쓰러지면 양끝이 `BOUND_SNAP`초 휘청인다. 당기는 뿌리는 셋을 함께 마디로 끌고, 마디 곁에서 셋이 부딪힌다.
use super::*;
use crate::tuning::{
    BOUND_GAP, BOUND_SNAP, ROOT_BUMP, ROOT_PULL_TIME, ROOT_REST, ROOT_TELE, TICK_DT,
};
use crate::world::roots::Root;

fn ticks(secs: f32) -> usize {
    (secs / TICK_DT).ceil() as usize
}

/// `at`에 가운데가 선 엮인 잔재 한 무리(쫓는 중 — 방랑자를 안다): (월드, [가운데, 왼끝, 오른끝]).
fn trio(at: Vec3, facing: f32) -> (World, [usize; 3]) {
    let mut w = World::new("test", 40.0);
    let lead = w.spawn(Kind::Bound, at);
    w.enemies[lead].facing = facing;
    w.enemies[lead].state = EState::Chase;
    let [a, b] = w.spawn_bound(lead);
    (w, [lead, a, b])
}

fn flat(a: Vec3, b: Vec3) -> f32 {
    vec2(a.x - b.x, a.z - b.z).length()
}

fn kill(w: &mut World, i: usize) {
    w.enemies[i].hp = 0;
    w.enemies[i].state = EState::Dead;
}

/// 표지 하나에 셋이 서서 엮인다: 양끝은 가운데의 옆(바라보는 쪽에 직각) `BOUND_GAP`에 서고, 쫓는 동안 그 옆을 지킨다 — 셋이 함께
/// 다가오고, 끝은 가운데 곁을 떠나지 않는다.
#[test]
fn the_three_close_in_together_and_the_ends_keep_beside_the_leader() {
    let t = Tuning::default();
    let (mut w, ids) = trio(vec3(0.0, 0.0, -12.0), 0.0);
    let [lead, a, b] = ids;
    for &i in &ids {
        assert_eq!(
            w.enemies[i].bond.map(|b| b.lead),
            Some(lead),
            "{i} is bound"
        );
    }
    assert!((flat(w.enemies[a].pos, w.enemies[lead].pos) - BOUND_GAP).abs() < 1e-3);
    assert!((flat(w.enemies[b].pos, w.enemies[lead].pos) - BOUND_GAP).abs() < 1e-3);
    w.player.pos = vec3(0.0, 0.0, 12.0);
    let from: Vec<Vec3> = ids.iter().map(|&i| w.enemies[i].pos).collect();
    for _ in 0..ticks(3.0) {
        w.step(&Actions::default(), &t);
        let l = w.enemies[lead].pos;
        for &i in &[a, b] {
            let d = flat(w.enemies[i].pos, l);
            assert!(
                d <= BOUND_GAP + 0.8,
                "an end strays {d:.2}m from the leader"
            );
        }
    }
    for (k, &i) in ids.iter().enumerate() {
        let went = w.enemies[i].pos.z - from[k].z;
        assert!(went > 4.0, "{i} closes in with the others: {went:.2}m");
    }
    // 양끝은 가운데의 양쪽에 있다(한 줄로 — 겹치지 않는다).
    let (l, pa, pb) = (w.enemies[lead].pos, w.enemies[a].pos, w.enemies[b].pos);
    assert!((pa.x - l.x) * (pb.x - l.x) < 0.0, "{pa:?} {l:?} {pb:?}");
}

/// 끝 하나가 쓰러지면 엮임이 풀린다 — 남은 둘은 따로 움직이고(휘청이지 않는다), 끝은 더는 가운데 곁으로 걷지 않는다.
#[test]
fn felling_an_end_frees_the_other_two() {
    let t = Tuning::default();
    let (mut w, [lead, a, b]) = trio(vec3(0.0, 0.0, -12.0), 0.0);
    w.player.pos = vec3(0.0, 0.0, 12.0);
    w.step(&Actions::default(), &t);
    kill(&mut w, a);
    let ev = w.step(&Actions::default(), &t);
    for i in [lead, a, b] {
        assert!(w.enemies[i].bond.is_none(), "{i} is loose");
    }
    for i in [lead, b] {
        assert_eq!(w.enemies[i].state, EState::Chase, "{i} does not reel");
    }
    assert!(!ev.iter().any(|e| matches!(e, Event::VentStagger { .. })));
    // 풀린 끝은 제 길로 — 가운데 옆자리가 아니라 방랑자 쪽으로 곧게 쫓는다.
    w.step(&Actions::default(), &t);
    assert_eq!(w.enemies[b].way, None);
}

/// 가운데가 먼저 쓰러지면 엮임이 끊겨 싸우는 양끝이 피해 없이 `BOUND_SNAP`초 휘청인다. 그 뒤에 끝이 쓰러져도 다시 휘청이지 않는다.
#[test]
fn felling_the_middle_first_makes_both_ends_reel() {
    let t = Tuning::default();
    let (mut w, [lead, a, b]) = trio(vec3(0.0, 0.0, -12.0), 0.0);
    w.player.pos = vec3(0.0, 0.0, 12.0);
    w.step(&Actions::default(), &t);
    let hp = [w.enemies[a].hp, w.enemies[b].hp];
    kill(&mut w, lead);
    let ev = w.step(&Actions::default(), &t);
    for i in [a, b] {
        assert!(
            matches!(w.enemies[i].state, EState::Stagger { dur, .. } if (dur - BOUND_SNAP).abs() < 1e-4),
            "{i}: {:?}",
            w.enemies[i].state
        );
        assert!(w.enemies[i].bond.is_none());
    }
    assert_eq!([w.enemies[a].hp, w.enemies[b].hp], hp, "no harm");
    let snaps = ev
        .iter()
        .filter(|e| matches!(e, Event::VentStagger { .. }))
        .count();
    assert_eq!(snaps, 2);
    // 휘청이 끝나면 따로 쫓는다.
    for _ in 0..ticks(BOUND_SNAP + 0.1) {
        w.step(&Actions::default(), &t);
    }
    assert!(w.enemies[a].active() && w.enemies[b].active());
    assert!(!matches!(w.enemies[a].state, EState::Stagger { .. }));
}

/// 당기는 뿌리는 셋을 함께 마디로 끈다(엮임이 끌림을 거스르지 않는다) — 끌림이 끝날 때 마디 곁에 모인 셋이 서로 부딪혀 휘청인다.
#[test]
fn a_pull_root_drags_all_three_to_the_knot_where_they_bump() {
    let t = Tuning::default();
    // +x로 끄는 줄(꼬리 (-14, 0, 0) → 마디 원점, 반폭 2 m) — 곧 끌기 시작한다. 셋은 줄을 가로질러 선다(가운데가 +x를 본다 — 양끝은
    // z ±`BOUND_GAP`, 줄 안).
    let (mut w, ids) = trio(vec3(-4.0, 0.0, 0.0), 90.0f32.to_radians());
    w.roots.push(Root::new(
        vec3(-14.0, 0.0, 0.0),
        Vec3::ZERO,
        2.0,
        ROOT_REST + ROOT_TELE - 0.02,
    ));
    w.player.pos = vec3(0.0, 0.0, 30.0);
    for &i in &ids {
        assert!(
            w.roots[0].along(w.enemies[i].pos).is_some(),
            "{i} on the root"
        );
    }
    let mut ev = Vec::new();
    for _ in 0..ticks(ROOT_PULL_TIME + 0.1) {
        // 싸우는 중이되 제 발로는 걷지 않는다(끌림만 본다) — 휘청에 든 것은 그대로.
        for &i in &ids {
            if !matches!(w.enemies[i].state, EState::Stagger { .. }) {
                w.enemies[i].state = EState::Recover { t: 0.0 };
            }
        }
        ev.extend(w.step(&Actions::default(), &t));
    }
    for &i in &ids {
        let en = &w.enemies[i];
        assert!(en.pos.x > -0.2, "{i} reached the knot: {:?}", en.pos);
        assert!(
            matches!(en.state, EState::Stagger { dur, .. } if (dur - ROOT_BUMP).abs() < 1e-4),
            "{i} bumps: {:?}",
            en.state
        );
        assert!(en.bond.is_some(), "a bump does not break the bond");
    }
    let bumps = ev
        .iter()
        .filter(|e| matches!(e, Event::VentStagger { .. }))
        .count();
    assert_eq!(bumps, 3);
}

/// 지역 대본: 뿌리의 안쪽의 `g`는 표지 하나에 엮인 잔재 셋 — 하나의 가운데에 엮인 무리로 선다.
#[test]
fn the_inner_roots_stand_bound_husks_in_threes_at_each_mark() {
    let def = crate::stage::STAGES[crate::stage::REGIONS - 1];
    let (run, w) = crate::stage::StageRun::start(def);
    let marks = run.level.marks_of('g').count();
    assert!(marks >= 3);
    let bound: Vec<&Enemy> = w.enemies.iter().filter(|e| e.kind == Kind::Bound).collect();
    assert_eq!(bound.len(), marks * 3);
    let leads = bound
        .iter()
        .filter(|e| e.bond.is_some_and(|b| b.leads()))
        .count();
    assert_eq!(leads, marks);
    for e in &bound {
        let b = e.bond.expect("bound");
        let lead = &w.enemies[b.lead];
        assert!(lead.bond.is_some_and(|l| l.leads()));
        assert!(flat(e.pos, lead.pos) <= BOUND_GAP + 1e-3);
    }
    // 뿌리 손은 `l`마다 하나.
    let hands = w
        .enemies
        .iter()
        .filter(|e| e.kind == Kind::RootHand)
        .count();
    assert_eq!(hands, run.level.marks_of('l').count());
    assert!(hands >= 3);
}
