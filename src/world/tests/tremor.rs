//! 떨림벌레(0384 — 울림이 머무는 곳의 잡몹): 스스로는 치지 않고 기어 온다. 쫓는 중에 곁의 종소리가 들리면 그 박자로 둘레를 친다 —
//! 보통 판 곁이면 판이 뜨는 순간에, 되울림 판이면 판 곁이 아니라 소리가 나는 맞은편 벽 곁의 벌레가 늦게.
use super::vent::{Vent, VentKind};
use super::*;
use crate::enemy::Atk;
use crate::tuning::{PLATE_ECHO_DELAY, PLATE_HEARD, PLATE_REST, PLATE_TELE, TICK_DT};

fn ticks(secs: f32) -> usize {
    (secs / TICK_DT).ceil() as usize
}

/// 원점의 판 하나(곧 예고) + 쫓는 중인 벌레 하나(`at`에 붙잡아 둔다). 방랑자는 멀리.
fn world(at: Vec3) -> (World, usize) {
    let mut w = World::new("test", 30.0);
    w.vents
        .push(Vent::of(VentKind::Plate, Vec3::ZERO, PLATE_REST - 0.1));
    w.player.pos = vec3(0.0, 0.0, 26.0);
    let b = w.spawn(Kind::Tremor, at);
    w.enemies[b].state = EState::Chase;
    (w, b)
}

/// 틱마다 벌레를 제자리 · 쫓는 중으로 붙잡고, 예고를 연 틱(처음)을 돌려준다.
fn run(w: &mut World, b: usize, at: Vec3, secs: f32) -> Option<usize> {
    let t = Tuning::default();
    let mut opened = None;
    for i in 0..ticks(secs) {
        w.enemies[b].pos = at;
        w.step(&Actions::default(), &t);
        if opened.is_none() && matches!(w.enemies[b].state, EState::Tele { .. }) {
            assert_eq!(w.enemies[b].atk, Atk::Smash);
            opened = Some(i);
        } else if opened.is_none() {
            w.enemies[b].state = EState::Chase;
        }
    }
    opened
}

#[test]
fn a_tremorbug_never_strikes_on_its_own() {
    let t = Tuning::default();
    let mut w = World::new("test", 30.0);
    w.player.pos = Vec3::ZERO;
    let b = w.spawn(Kind::Tremor, vec3(1.0, 0.0, 0.0));
    w.enemies[b].state = EState::Chase;
    let hp = w.player.hp;
    for _ in 0..ticks(8.0) {
        w.step(&Actions::default(), &t);
        w.player.pos = Vec3::ZERO;
        assert!(!matches!(
            w.enemies[b].state,
            EState::Tele { .. } | EState::Swing { .. }
        ));
    }
    assert_eq!(w.player.hp, hp);
}

#[test]
fn a_tremorbug_beside_a_plate_strikes_on_the_plates_beat() {
    let at = vec3(5.0, 0.0, 0.0);
    let (mut w, b) = world(at);
    let opened = run(&mut w, b, at, 2.0).expect("heard the plate");
    // 판의 예고가 시작한 틱(쉼의 끝 0.1초)에 열고, 예고 길이가 같아 판이 뜨는 순간에 친다.
    assert!((opened as f32 * TICK_DT - 0.1).abs() < 0.05);
    assert_eq!(crate::species::def(Kind::Tremor).tele, PLATE_TELE);
    // 소리가 닿지 않는 곳의 벌레는 듣지 않는다.
    let far = vec3(PLATE_HEARD + 2.0, 0.0, 0.0);
    let (mut w, b) = world(far);
    assert!(run(&mut w, b, far, 2.0).is_none());
}

/// 전(0384): 되울림 판 곁의 벌레는 판이 울려도 치지 않고, 소리가 나는 맞은편 벽 곁의 벌레가 `PLATE_ECHO_DELAY`초 늦게 친다.
#[test]
fn by_an_echo_plate_the_bug_near_the_far_wall_strikes_late() {
    let wall = vec3(0.0, 0.0, -18.0);
    let near = vec3(3.5, 0.0, 0.0);
    let (mut w, b) = world(near);
    w.vents[0].echo = Some(wall);
    assert!(
        run(&mut w, b, near, 2.0).is_none(),
        "the plate itself is silent"
    );
    let by_wall = wall + vec3(3.0, 0.0, 0.0);
    let (mut w, b) = world(by_wall);
    w.vents[0].echo = Some(wall);
    let opened = run(&mut w, b, by_wall, 2.0).expect("heard the echo");
    let late = opened as f32 * TICK_DT - 0.1;
    assert!((late - PLATE_ECHO_DELAY).abs() < 0.05, "late by {late}s");
}
