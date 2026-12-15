//! 쥔 것(0386 7절 — 뿌리의 안쪽의 문지기): 손바닥은 어떤 타도 튕기고 다치지 않는다. 손가락 마디를 치면 닳고, 다 닳으면 손가락이
//! 펴져 그 줄은 다시 끌지 않는다. 손은 쥔 줄을 차례로 하나씩 당기고, 손가락이 셋 펴지면 2단계 — 남은 둘이 함께 당기며 손바닥이
//! 바닥을 눌러 뿌리 고리를 올린다. 다섯이 다 펴지면 빈 손이 놓인다: 쓰러짐이 아니라 놓음이지만 문지기를 이긴 것으로 센다.
use super::*;
use crate::enemy::Atk;
use crate::tuning::{
    GRASP_FINGERS, GRASP_FIRST_PULL, GRASP_KNOT_WEAR, GRASP_PULL_GAP, ROOT_PULL_TIME, ROOT_TELE,
    TICK_DT,
};
use crate::world::roots::Root;

fn ticks(secs: f32) -> usize {
    (secs / TICK_DT).ceil() as usize
}

/// 손이 `hand`에 깨어 있고(쫓는 중), 손가락 다섯이 저마다 줄 하나를 쥔 마당. 손가락 0의 마디는 방랑자(원점, -z를 본다) 1.4 m
/// 앞 — 줄은 +x로 뻗어 방랑자는 줄 밖. 나머지 마디는 멀리(+x 쪽 띠들).
fn grasp_world(hand: Vec3) -> (World, usize) {
    let mut w = World::new("test", 60.0);
    w.view_yaw = Some(0.0);
    let h = w.spawn(Kind::Grasp, hand);
    w.enemies[h].state = EState::Chase;
    w.roots
        .push(Root::new(vec3(12.0, 0.0, -1.4), vec3(0.0, 0.0, -1.4), 1.0, 0.0).held_by(0));
    for i in 1..GRASP_FINGERS {
        let z = 8.0 + i as f32 * 6.0;
        w.roots
            .push(Root::new(vec3(30.0, 0.0, z), vec3(18.0, 0.0, z), 1.0, 0.0).held_by(i as u8));
    }
    w.player.pos = Vec3::ZERO;
    w.player.prev = w.player.pos;
    (w, h)
}

/// 손가락마다 남은 닳음을 둔다(체력은 그 합).
fn set_fingers(w: &mut World, h: usize, left: [i32; GRASP_FINGERS]) {
    let en = &mut w.enemies[h];
    en.fingers = left;
    en.hp = left.iter().sum();
}

fn swing(w: &mut World, t: &Tuning, n: usize) -> Vec<Event> {
    press(
        t,
        w,
        Actions {
            attack: true,
            ..Default::default()
        },
        n,
    )
}

fn count(ev: &[Event], f: impl Fn(&Event) -> bool) -> usize {
    ev.iter().filter(|e| f(e)).count()
}

/// 손바닥은 평타 · 강타 · 탄 모두 튕긴다 — 체력 · 자세가 그대로, 튕김(`Deflect`)이 들린다.
#[test]
fn the_palm_deflects_every_blow_and_takes_no_harm() {
    let t = Tuning::default();
    let (mut w, h) = grasp_world(vec3(0.0, 0.0, -2.6));
    let full = w.enemies[h].max_hp;
    assert_eq!(w.enemies[h].hp, full);
    assert_eq!(full, GRASP_KNOT_WEAR * GRASP_FINGERS as i32);
    // 손가락 0의 마디가 칼끝에 같이 걸리지 않게 멀리 둔다.
    w.roots[0] = Root::new(vec3(40.0, 0.0, 30.0), vec3(30.0, 0.0, 30.0), 1.0, 0.0).held_by(0);
    let ev = swing(&mut w, &t, 30);
    assert!(
        count(&ev, |e| matches!(e, Event::Deflect { .. })) > 0,
        "the palm rings"
    );
    assert!(!ev.iter().any(|e| matches!(e, Event::Hit { .. })));
    // 탄도 튕긴다.
    let ev = press(
        &t,
        &mut w,
        Actions {
            cast: true,
            ..Default::default()
        },
        40,
    );
    assert!(ev.iter().any(|e| matches!(e, Event::Cast { .. })));
    assert!(ev.iter().any(|e| matches!(e, Event::Deflect { .. })));
    let en = &w.enemies[h];
    assert_eq!(en.hp, full, "no harm");
    assert_eq!(en.stance.poise, 0.0, "no poise");
    assert_eq!(en.fingers, [GRASP_KNOT_WEAR; GRASP_FINGERS]);
    assert!(en.alive() && en.palm());
}

/// 마디를 치면 그 손가락이 이 타의 피해만큼 닳는다(줄은 멈추지 않는다 — 손이 쥐고 있다). 다 닳으면 손가락이 펴지고, 그 줄은
/// 손이 아무리 당겨도 다시 끌지 않는다.
#[test]
fn wearing_a_knot_opens_its_finger_and_stills_its_line_for_good() {
    let t = Tuning::default();
    let (mut w, h) = grasp_world(vec3(0.0, 0.0, -40.0));
    let ev = swing(&mut w, &t, 30);
    assert_eq!(count(&ev, |e| matches!(e, Event::Hit { .. })), 1);
    let worn = GRASP_KNOT_WEAR - w.enemies[h].fingers[0];
    assert!(worn > 0, "the knot wears");
    assert_eq!(
        w.enemies[h].hp,
        w.enemies[h].max_hp - worn,
        "the bar is the knots"
    );
    assert!(!w.roots[0].stopped(), "a held line does not still");
    assert!(!ev.iter().any(|e| matches!(e, Event::RootStop { .. })));
    // 한 대 남은 손가락.
    let mut left = [GRASP_KNOT_WEAR; GRASP_FINGERS];
    left[0] = 1;
    set_fingers(&mut w, h, left);
    let ev = swing(&mut w, &t, 30);
    assert_eq!(count(&ev, |e| matches!(e, Event::FingerOpen { .. })), 1);
    assert!(w.roots[0].open && !w.enemies[h].holds(0));
    assert_eq!(w.enemies[h].fingers_open(), 1);
    assert_eq!(
        w.enemies[h].hp,
        GRASP_KNOT_WEAR * (GRASP_FINGERS as i32 - 1)
    );
    // 다시 칠 수도, 다시 당길 수도 없다 — 손이 몇 바퀴를 당겨도 펴진 줄은 끌지 않는다.
    assert!(!w.roots[0].grab());
    let mut pulled_open = 0;
    let mut pulled_other = 0;
    for _ in 0..ticks(30.0) {
        let ev = w.step(&Actions::default(), &t);
        assert!(!ev.iter().any(|e| matches!(e, Event::FingerOpen { .. })));
        pulled_open += w.roots[0].pulling().is_some() as i32;
        pulled_other += w.roots[1..].iter().any(|r| r.pulling().is_some()) as i32;
    }
    assert_eq!(pulled_open, 0, "an open finger's line never pulls again");
    assert!(pulled_other > 0, "the held lines still pull");
}

/// 1단계: 손은 쥔 줄을 차례로 하나씩 당긴다(예고 → 끌림) — 한꺼번에 둘이 끄는 일은 없고, 줄 위의 방랑자는 마디 쪽으로 끌린다.
#[test]
fn the_hand_pulls_its_lines_one_after_another() {
    let t = Tuning::default();
    let (mut w, _) = grasp_world(vec3(0.0, 0.0, -40.0));
    // 손가락 0의 줄 위에 선다(줄 가운데) — 끌림은 마디(-x) 쪽.
    w.player.pos = vec3(8.0, 0.0, -1.4);
    w.player.prev = w.player.pos;
    let mut told: Vec<Vec3> = Vec::new();
    let mut drawn = 0.0f32;
    let lap = ROOT_TELE + ROOT_PULL_TIME + GRASP_PULL_GAP;
    for _ in 0..ticks(GRASP_FIRST_PULL + lap * GRASP_FINGERS as f32 + 0.5) {
        let x = w.player.pos.x;
        for e in w.step(&Actions::default(), &t) {
            if let Event::RootTell { at } = e {
                told.push(at);
            }
        }
        let busy = w.roots.iter().filter(|r| r.running()).count();
        assert!(busy <= 1, "one line at a time in the first phase");
        drawn += (x - w.player.pos.x).max(0.0);
    }
    let knots: Vec<Vec3> = w.roots.iter().map(|r| r.knot).collect();
    assert!(told.len() > GRASP_FINGERS, "{told:?}");
    assert_eq!(
        told[..GRASP_FINGERS],
        knots[..],
        "each finger once, in turn"
    );
    assert_eq!(told[GRASP_FINGERS], knots[0], "then round again");
    assert!(drawn > 1.0, "drawn toward the knot: {drawn:.2}m");
}

/// 손가락이 셋 펴지면 2단계로 일어서고(체력 반이 아니다), 남은 둘은 제 줄을 한꺼번에 당긴다.
#[test]
fn three_open_fingers_rouse_the_hand_and_the_last_two_pull_together() {
    let t = Tuning::default();
    let (mut w, h) = grasp_world(vec3(0.0, 0.0, -40.0));
    // 반 아래여도 손가락이 덜 펴졌으면(둘) 1단계 그대로.
    set_fingers(&mut w, h, [1, 0, 0, GRASP_KNOT_WEAR / 2, 1]);
    for _ in 0..10 {
        w.step(&Actions::default(), &t);
    }
    assert!(w.roots[1].open && w.roots[2].open && !w.roots[0].open);
    assert!(w.enemies[h].hp * 2 < w.enemies[h].max_hp);
    assert!(!w.enemies[h].roused, "half health alone does not rouse it");
    // 셋째 손가락(마디 0 — 방랑자 앞)을 편다.
    let ev = swing(&mut w, &t, 30);
    assert_eq!(count(&ev, |e| matches!(e, Event::FingerOpen { .. })), 1);
    assert!(w.enemies[h].roused);
    assert!(matches!(w.enemies[h].state, EState::Rise { .. }));
    // 일어서고 나서 다음 당김: 손가락 3 · 4가 같은 틱에 예고하고 함께 끈다.
    let mut together = false;
    let mut tells = Vec::new();
    for i in 0..ticks(12.0) {
        for e in w.step(&Actions::default(), &t) {
            if let Event::RootTell { at } = e {
                tells.push((i, at));
            }
        }
        if w.roots[3].pulling().is_some() && w.roots[4].pulling().is_some() {
            together = true;
        }
        assert!(w.roots[..3].iter().all(|r| r.pulling().is_none()));
    }
    assert!(together, "the last two pull at once");
    assert!(tells.len() >= 2 && tells[0].0 == tells[1].0, "{tells:?}");
}

/// 2단계의 당김에는 손바닥이 바닥을 눌러 뿌리 고리를 올린다 — 받지 못하는 고리(넘거나 구른다).
#[test]
fn the_roused_palm_presses_a_ring_of_roots_with_each_pull() {
    let t = Tuning::default();
    let (mut w, h) = grasp_world(vec3(0.0, 0.0, -40.0));
    set_fingers(&mut w, h, [0, 0, 0, GRASP_KNOT_WEAR, GRASP_KNOT_WEAR]);
    for r in &mut w.roots[..3] {
        r.release();
    }
    w.enemies[h].clench();
    let mut pressed = false;
    let mut ring = false;
    for _ in 0..ticks(12.0) {
        w.step(&Actions::default(), &t);
        let en = &w.enemies[h];
        if en.atk == Atk::Wave && matches!(en.state, EState::Tele { .. }) {
            pressed = true;
            assert!(!en.parryable(), "the ring is to be jumped, not parried");
            assert!(w.roots[3].running() && w.roots[4].running());
        }
        ring |= !en.wave_fronts().is_empty();
    }
    assert!(pressed && ring, "pressed {pressed} ring {ring}");
}

/// 다섯이 다 펴지면 빈 손이 놓인다: 살아 있지 않으니(문지기를 이긴 것) 스테이지는 핵으로 넘어가지만, 사건은 쓰러짐(`EnemyDown`)이
/// 아니라 놓음(`Unclasp`)이다. 줄은 모두 놓이고 다시 끌지 않는다.
#[test]
fn the_fifth_open_finger_releases_the_hand_beaten_not_felled() {
    let t = Tuning::default();
    let (mut w, h) = grasp_world(vec3(0.0, 0.0, -40.0));
    set_fingers(&mut w, h, [1, 0, 0, 0, 0]);
    for r in &mut w.roots[1..] {
        r.release();
    }
    w.enemies[h].roused = true;
    let kills = w.kills;
    let ev = swing(&mut w, &t, 30);
    assert_eq!(count(&ev, |e| matches!(e, Event::Unclasp { .. })), 1);
    assert!(!ev.iter().any(|e| matches!(e, Event::EnemyDown { .. })));
    let en = &w.enemies[h];
    assert!(!en.alive() && en.released(), "released");
    assert_eq!((en.hp, en.fingers_open()), (0, GRASP_FINGERS));
    assert_eq!(w.kills, kills + 1, "counted as beaten");
    assert!(w.roots.iter().all(|r| r.open));
    for _ in 0..ticks(10.0) {
        w.step(&Actions::default(), &t);
        assert!(w.roots.iter().all(|r| r.pulling().is_none()));
    }
}

/// 잠든 손은 줄을 쥔 채 당기지 않고, 마디를 쳐도 닳지 않는다.
#[test]
fn a_sleeping_hand_keeps_its_grip_and_its_lines_rest() {
    let t = Tuning::default();
    let (mut w, h) = grasp_world(vec3(0.0, 0.0, -40.0));
    w.enemies[h].state = EState::Dormant;
    let ev = swing(&mut w, &t, 30);
    assert!(!ev.iter().any(|e| matches!(e, Event::Hit { .. })));
    for _ in 0..ticks(10.0) {
        w.step(&Actions::default(), &t);
        assert!(w.roots.iter().all(|r| r.pulling().is_none() && r.idle()));
    }
    let en = &w.enemies[h];
    assert_eq!(en.fingers, [GRASP_KNOT_WEAR; GRASP_FINGERS]);
    assert_eq!(en.hp, en.max_hp);
}

/// 손이 닿는 거리에 오면 손바닥으로 내려친다 — 둘레 원판(받아친다).
#[test]
fn the_palm_slams_what_comes_close() {
    let t = Tuning::default();
    let (mut w, h) = grasp_world(vec3(0.0, 0.0, -3.0));
    w.roots[0] = Root::new(vec3(40.0, 0.0, 30.0), vec3(30.0, 0.0, 30.0), 1.0, 0.0).held_by(0);
    let mut slammed = false;
    for _ in 0..ticks(0.5) {
        w.step(&Actions::default(), &t);
        let en = &w.enemies[h];
        if en.atk == Atk::Smash && matches!(en.state, EState::Tele { .. }) {
            slammed = true;
            assert!(en.parryable());
        }
    }
    assert!(slammed);
    // 걷지 않는다 — 멀어진 방랑자를 쫓지 않는다.
    let from = w.enemies[h].pos;
    w.player.pos = vec3(0.0, 0.0, 20.0);
    for _ in 0..ticks(3.0) {
        w.step(&Actions::default(), &t);
    }
    assert!(w.enemies[h].pos.distance(from) < 1e-3, "never walks");
}

/// 자동 조준은 손바닥을 겨누지 않는다: 손 곁의 마디를 치려는 칼이 손바닥으로 돌아서 튕기지 않는다.
#[test]
fn the_auto_aim_leaves_the_palm_for_the_knot() {
    let t = Tuning::default();
    // 손바닥은 방랑자 바로 곁(-z, 자동 조준 거리 안), 마디는 +x로 1.4 m — 방랑자는 마디 쪽을 본다.
    let (mut w, h) = grasp_world(vec3(0.0, 0.0, -3.0));
    w.roots[0] = Root::new(vec3(1.4, 0.0, 12.0), vec3(1.4, 0.0, 0.0), 1.0, 0.0).held_by(0);
    w.player.facing = std::f32::consts::FRAC_PI_2;
    let ev = swing(&mut w, &t, 30);
    assert_eq!(
        count(&ev, |e| matches!(e, Event::Hit { .. })),
        1,
        "the knot"
    );
    assert!(!ev.iter().any(|e| matches!(e, Event::Deflect { .. })));
    assert!(w.enemies[h].fingers[0] < GRASP_KNOT_WEAR);
}
