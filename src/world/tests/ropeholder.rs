//! 줄을 쥔 몸(0384 7절 — 다섯째 문지기): 줄을 당기면 울림 고리와 함께 싸움터의 줄 판이 뜬다. 줄 판은 혼자 돌지 않고, 당김마다
//! 방랑자에게 가장 가까운 멈춘 판이 한 번 예고 · 띄움을 하고 다시 멈춘다. 2단계는 당김마다 판 둘 — 둘째 판의 소리는 되울림이다.
use super::vent::Vent;
use super::*;
use crate::enemy::Atk;
use crate::tuning::{HP_UNIT, PLATE_ECHO_DELAY, PLATE_R, PLATE_TELE, TICK_DT};

fn ticks(secs: f32) -> usize {
    (secs / TICK_DT).ceil() as usize
}

/// 원점에 줄을 쥔 몸, 싸움터 넷 귀퉁이에 줄 판.
fn arena() -> (World, usize) {
    let mut w = World::new("test", 40.0);
    let b = w.spawn(Kind::Ropeholder, Vec3::ZERO);
    w.enemies[b].state = EState::Chase;
    w.enemies[b].steady = true;
    for (x, z) in [(10.0, 6.0), (-10.0, 6.0), (10.0, -6.0), (-10.0, -6.0)] {
        w.vents.push(Vent::rope(vec3(x, 0.0, z)));
    }
    (w, b)
}

/// 줄을 당기게 한다(고리가 풀리는 순간의 틱부터).
fn pull_now(w: &mut World, b: usize) {
    let en = &mut w.enemies[b];
    en.atk = Atk::Toll;
    en.state = EState::Wave { t: 0.0 };
}

/// 줄 판은 혼자 돌지 않는다 — 문지기가 당기지 않으면 오래 서 있어도 뜨지 않는다.
#[test]
fn rope_plates_wait_for_the_pull() {
    let t = Tuning::default();
    let (mut w, b) = arena();
    w.enemies[b].state = EState::Dormant;
    w.player.pos = vec3(10.0, 0.0, 6.0);
    let mut ev = Vec::new();
    for _ in 0..ticks(20.0) {
        ev.extend(w.step(&Actions::default(), &t));
        w.player.pos = vec3(10.0, 0.0, 6.0);
    }
    assert!(w.vents.iter().all(|v| v.idle_rope()));
    assert!(!ev
        .iter()
        .any(|e| matches!(e, Event::PlateTell { .. } | Event::PlateLift { .. })));
}

/// 1단계: 당김 한 번에 방랑자에게 가장 가까운 판 하나가 예고하고 뜬다(판 위면 한 눈금) — 그 뒤로는 다시 멈춘다.
#[test]
fn a_pull_lifts_the_plate_nearest_the_wanderer_once() {
    let t = Tuning::default();
    let (mut w, b) = arena();
    let spot = vec3(-10.0, 0.0, -6.0 + PLATE_R * 0.5);
    w.player.pos = spot;
    pull_now(&mut w, b);
    let hp = w.player.hp;
    let mut ev = Vec::new();
    ev.extend(w.step(&Actions::default(), &t));
    let armed: Vec<Vec3> = w.vents.iter().filter(|v| v.armed).map(|v| v.pos).collect();
    assert_eq!(armed, vec![vec3(-10.0, 0.0, -6.0)], "the nearest plate");
    // 고리는 멀리서 풀려 판 위의 방랑자에게 닿기 전 — 판이 뜰 때까지(예고 + 조금) 판 위에 서 있는다. 고리는 뛰어 넘는 것이라
    // 여기서는 고리의 몫을 빼고 판의 몫만 본다.
    for _ in 0..ticks(PLATE_TELE + 0.3) {
        ev.extend(w.step(&Actions::default(), &t));
        w.player.pos = spot;
    }
    let n = |f: fn(&Event) -> bool| ev.iter().filter(|e| f(e)).count();
    assert_eq!(n(|e| matches!(e, Event::PlateTell { echo: false, .. })), 1);
    assert_eq!(n(|e| matches!(e, Event::PlateLift { .. })), 1);
    assert!(hp - w.player.hp >= HP_UNIT, "lifted off the plate");
    // 한 바퀴를 마치면 다시 멈춘다.
    w.player.pos = vec3(0.0, 0.0, 15.0);
    for _ in 0..ticks(3.0) {
        w.step(&Actions::default(), &t);
        w.enemies[b].state = EState::Recover { t: 0.0 };
    }
    assert!(w.vents.iter().all(|v| v.idle_rope()));
}

/// 2단계: 당김 한 번에 판 둘 — 가까운 것은 판 자리에서 울리고, 둘째는 되울림(줄을 지나 맞은편 벽 쪽에서 늦게).
#[test]
fn a_roused_pull_lifts_two_and_the_second_echoes_from_across_the_rope() {
    let t = Tuning::default();
    let (mut w, b) = arena();
    w.enemies[b].roused = true;
    w.player.pos = vec3(12.0, 0.0, 9.0);
    pull_now(&mut w, b);
    let mut ev = Vec::new();
    ev.extend(w.step(&Actions::default(), &t));
    let armed: Vec<&Vent> = w.vents.iter().filter(|v| v.armed).collect();
    assert_eq!(armed.len(), 2);
    let first = armed
        .iter()
        .find(|v| v.echo.is_none())
        .expect("the near one sounds at itself");
    assert_eq!(first.pos, vec3(10.0, 0.0, 6.0));
    let second = armed.iter().find(|v| v.echo.is_some()).expect("an echo");
    let wall = second.echo.unwrap();
    // 메아리는 판의 맞은편(줄을 지나서).
    assert!(wall.dot(second.pos) < 0.0, "{:?} → {wall:?}", second.pos);
    for _ in 0..ticks(PLATE_ECHO_DELAY + 0.2) {
        ev.extend(w.step(&Actions::default(), &t));
    }
    assert_eq!(
        ev.iter()
            .filter(|e| matches!(e, Event::PlateEcho { .. }))
            .count(),
        1
    );
}
