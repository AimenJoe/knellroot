//! 뿌리 들쥐(0386 6절 — 뿌리의 안쪽의 생명체): 덤비지 않는다. 곁의 뿌리줄 위를 오가다가, 줄이 끌기 조금 전(예고보다 먼저)에 줄 밖으로
//! 뛰어 비키고, 끌림이 지나면 돌아온다 — 끌리지 않는다. 다가가면 돌아선다. 락온 · 알아차림에 들지 않는다.
use super::*;
use crate::tuning::{RAT_LEAD, RAT_SHY, ROOT_REST, ROOT_TELE, TICK_DT};
use crate::world::roots::Root;

fn ticks(secs: f32) -> usize {
    (secs / TICK_DT).ceil() as usize
}

/// +x로 끄는 줄 하나(꼬리 (-14, 0, 0) → 마디 원점, 반폭 2 m) — `lead`초 뒤 끌림이 시작한다. 들쥐 하나를 줄 남쪽(+z) 곁에 세워
/// 앉힌다. 방랑자는 먼 곳.
fn rat_world(lead: f32) -> (World, usize) {
    let mut w = World::new("test", 40.0);
    w.roots.push(Root::new(
        vec3(-14.0, 0.0, 0.0),
        Vec3::ZERO,
        2.0,
        ROOT_REST + ROOT_TELE - lead,
    ));
    w.player.pos = vec3(0.0, 0.0, 30.0);
    w.player.prev = w.player.pos;
    let i = w.spawn(Kind::RootRat, vec3(-7.0, 0.0, 3.0));
    w.enemies[i].place(0.0);
    assert!(w.seat_rat(i));
    (w, i)
}

/// 앉히면 가까운 줄의 가운데 줄 위로 옮기고, 비키는 쪽은 서 있던 쪽(남쪽)이다. 덤비지 않는 생명체다(락온 · 알아차림 밖, 잔불 0).
#[test]
fn a_root_rat_is_seated_on_the_nearest_line_and_is_harmless() {
    let (mut w, i) = rat_world(10.0);
    let en = &w.enemies[i];
    assert!(
        en.pos.z.abs() < 1e-4 && (en.pos.x + 7.0).abs() < 1e-4,
        "{:?}",
        en.pos
    );
    let r = en.rail.expect("seated");
    assert!(r.aside().z > 0.9, "비키는 쪽 = 남쪽 {:?}", r.aside());
    assert!(en.harmless() && !en.lockable() && en.def().embers == 0);
    assert!(!w.enemies[i].notice());
    // 줄이 없으면 앉지 않는다.
    let mut bare = World::new("test", 40.0);
    let j = bare.spawn(Kind::RootRat, Vec3::ZERO);
    assert!(!bare.seat_rat(j));
}

/// 줄 위를 오간다: 끝(마디 쪽)에 닿으면 돌아서고, 줄 밖으로 나가지 않는다.
#[test]
fn a_root_rat_runs_back_and_forth_along_its_line() {
    let t = Tuning::default();
    let (mut w, i) = rat_world(1000.0);
    // 줄은 멈춰 둔다(끌 때가 오지 않는다).
    w.roots[0].stop = 1.0e6;
    let mut xs = Vec::new();
    for _ in 0..ticks(14.0) {
        w.step(&Actions::default(), &t);
        let p = w.enemies[i].pos;
        assert!(p.z.abs() < 1e-3, "줄 위 {p:?}");
        assert!((-14.0..=0.0).contains(&p.x), "{p:?}");
        xs.push(p.x);
    }
    let max = xs.iter().cloned().fold(f32::MIN, f32::max);
    let min = xs.iter().cloned().fold(f32::MAX, f32::min);
    assert!(
        max > -2.0 && min < -12.0,
        "두 끝 쪽까지 오갔다 {min:.1} ~ {max:.1}"
    );
}

/// 줄이 끌기 `ROOT_TELE + RAT_LEAD`초 전(예고가 뜨기 전)에 줄 밖으로 뛰고, 끄는 동안 끌리지 않으며, 끌림이 지나면 줄 위로 돌아온다.
#[test]
fn a_root_rat_hops_off_before_the_pull_and_comes_back_after() {
    let t = Tuning::default();
    let lead = ROOT_TELE + RAT_LEAD + 0.5;
    let (mut w, i) = rat_world(lead);
    // 아직 멀다 — 줄 위.
    for _ in 0..ticks(0.4) {
        w.step(&Actions::default(), &t);
    }
    assert!(w.enemies[i].pos.z.abs() < 1e-3);
    assert!(w.roots[0].telling().is_none());
    // 끌기 `ROOT_TELE + RAT_LEAD`초 전을 지나면 뛴다 — 줄의 예고는 아직이다.
    for _ in 0..ticks(0.2) {
        w.step(&Actions::default(), &t);
    }
    assert!(w.enemies[i].hop.is_some() || w.enemies[i].rail.unwrap().off);
    assert!(w.roots[0].telling().is_none(), "들쥐가 예고보다 먼저 뛴다");
    // 예고가 끝나고 끌림이 시작될 때는 줄 밖에 내려앉아 있다.
    let mut pulled_seen = false;
    while w.roots[0].pulling().is_none() {
        w.step(&Actions::default(), &t);
    }
    let before = w.enemies[i].pos;
    assert!(w.roots[0].along(before).is_none(), "줄 밖 {before:?}");
    assert!(before.z > 2.0, "앉혀진 쪽(남쪽)으로 비켰다 {before:?}");
    while w.roots[0].pulling().is_some() {
        pulled_seen = true;
        w.step(&Actions::default(), &t);
        assert!(w.enemies[i].pos.distance(before) < 1e-4, "끌리지 않는다");
    }
    assert!(pulled_seen);
    // 끌림이 지나면 다시 뛰어 줄 위로.
    for _ in 0..ticks(0.6) {
        w.step(&Actions::default(), &t);
    }
    let back = w.enemies[i].pos;
    assert!(back.z.abs() < 1e-3, "돌아왔다 {back:?}");
    assert!(!w.enemies[i].rail.unwrap().off);
}

/// 달리는 쪽 앞 `RAT_SHY` 안에 방랑자가 있으면 돌아선다.
#[test]
fn a_root_rat_turns_back_from_the_wanderer_ahead() {
    let t = Tuning::default();
    let (mut w, i) = rat_world(1000.0);
    w.roots[0].stop = 1.0e6;
    let run = w.enemies[i].rail.unwrap().run;
    let x = w.enemies[i].pos.x;
    w.player.pos = vec3(x + run * (RAT_SHY - 0.5), 0.0, 0.0);
    w.player.prev = w.player.pos;
    w.step(&Actions::default(), &t);
    let r = w.enemies[i].rail.unwrap();
    assert_eq!(r.run, -run);
    assert!((w.enemies[i].pos.x - x) * run < 0.0, "물러났다");
}

/// 지역 대본: 뿌리의 안쪽의 `m`마다 들쥐 하나 — 모두 줄 위에 앉고, 손가락이 쥔 싸움터의 줄에는 앉지 않는다. 지도 위에서 한 바퀴
/// 돌리면 저마다 제 줄이 끄는 동안 줄 밖(걷는 바닥)에 비켜 있다.
#[test]
fn the_inner_roots_seat_a_rat_on_a_line_at_each_mark() {
    let def = crate::stage::STAGES[crate::stage::REGIONS - 1];
    let (run, mut w) = crate::stage::StageRun::start(def);
    let marks = run.level.marks_of('m').count();
    assert_eq!(marks, 3);
    let rats: Vec<&Enemy> = w
        .enemies
        .iter()
        .filter(|e| e.kind == Kind::RootRat)
        .collect();
    assert_eq!(rats.len(), marks);
    for e in rats {
        let r = e.rail.expect("seated");
        let root = &w.roots[r.root];
        assert!(root.finger.is_none());
        assert!(root.along(e.pos).is_some(), "줄 위 {:?}", e.pos);
    }
    let ids: Vec<usize> = (0..w.enemies.len())
        .filter(|&i| w.enemies[i].kind == Kind::RootRat)
        .collect();
    let t = Tuning::default();
    // 기의 줄은 방랑자를 기다린다(Stage 6 QA) — 여기서는 방랑자가 다가온 셈으로 깨워 두고 들쥐만 본다.
    for r in &mut w.roots {
        r.wake();
    }
    let mut aside = vec![false; ids.len()];
    // 처음 한 번(앉힌 틱에 이미 끄는 줄이면 들쥐는 그 틱에 뛰기 시작한다 — 뛰는 동안은 줄 위다)은 빼고 본다.
    for n in 0..ticks(Root::cycle() + 1.0) {
        w.step(&Actions::default(), &t);
        if n < ticks(0.5) {
            continue;
        }
        for (k, &i) in ids.iter().enumerate() {
            let e = &w.enemies[i];
            let r = e.rail.unwrap();
            if w.roots[r.root].pulling().is_some() {
                assert!(
                    w.roots[r.root].along(e.pos).is_none(),
                    "끄는 동안 줄 밖 {:?}",
                    e.pos
                );
                aside[k] = true;
            }
        }
    }
    assert!(aside.iter().all(|&a| a), "{aside:?}");
}
