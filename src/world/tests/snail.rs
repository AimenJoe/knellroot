//! 소리 삼키는 달팽이(0384 7절 — 울림이 머무는 곳의 필드 보스): 제 울림판 가운데에 앉아 판이 뜨는 것을 삼킨다(판은 아무것도
//! 띄우지 않는다) — 삼킬 때마다 차올라, 차면 둘레로 고리를 내뱉는다. 판 위에서는 단단하고, 판 밖에서는 무르며 느리게 제 판으로
//! 기어 돌아간다. 묻는 것: "어디서 싸우나" — 판에서 끌어내어 친다.
use super::vent::{Vent, VentKind};
use super::*;
use crate::enemy::Atk;
use crate::tuning::{
    PLATE_AFTER, PLATE_R, PLATE_REST, PLATE_TELE, SNAIL_GULPS, SNAIL_SEAT_R, SNAIL_SEAT_TAKE,
    TICK_DT,
};

fn ticks(secs: f32) -> usize {
    (secs / TICK_DT).ceil() as usize
}

/// 판 한 바퀴(쉼 · 예고 · 띄움).
const CYCLE: f32 = PLATE_REST + PLATE_TELE + PLATE_AFTER;

/// 원점에 울림판 하나, 판 곁에 세운 달팽이를 판 가운데에 앉혀 엎드리게 한다(터의 판과 같다).
fn seated() -> (World, usize) {
    let mut w = World::new("test", 40.0);
    w.vents.push(Vent::of(VentKind::Plate, Vec3::ZERO, 0.0));
    let s = w.spawn(Kind::Snail, vec3(1.5, 0.0, 1.0));
    w.seat_on_plate(s);
    w.enemies[s].lie_in_wait(0.0);
    w.enemies[s].steady = true;
    (w, s)
}

/// 깨워 싸우게 한다(쫓는 중 — 일어서기는 건너뛴다).
fn rouse(w: &mut World, s: usize) {
    w.enemies[s].state = EState::Chase;
    w.enemies[s].stand = 1.0;
}

/// 세울 때 곁의 판 가운데에 앉는다 — 엎드린 자리가 앉을 자리다.
#[test]
fn the_snail_sits_in_the_middle_of_the_plate_beside_its_mark() {
    let (w, s) = seated();
    let en = &w.enemies[s];
    assert!(en.pos.distance(Vec3::ZERO) < 1e-4);
    assert!(en.seated() && en.home.is_some_and(|(h, _)| h.distance(Vec3::ZERO) < 1e-4));
}

/// 앉은 판은 뜨지 않는다: 판 위의 방랑자도 다치지 않고, 판은 삼키는 소리만 낸다. 깨어 싸우는 동안은 삼킬 때마다 차오르고,
/// 엎드린 동안은 삼키기만 한다(차지 않는다 — 터에 들어서기 전부터 판이 조용한 것이 보인다).
#[test]
fn a_seated_snail_swallows_its_plate_and_fills_only_while_it_fights() {
    let t = Tuning::default();
    let (mut w, s) = seated();
    let spot = vec3(PLATE_R * 0.8, 0.0, 0.0);
    // 엎드린 동안: 멀리 선 방랑자(일어나는 거리 밖) — 판은 삼켜지고 차지는 않는다.
    w.player.pos = vec3(0.0, 0.0, 30.0);
    let mut ev = Vec::new();
    for _ in 0..ticks(CYCLE * 2.0) {
        ev.extend(w.step(&Actions::default(), &t));
    }
    let n = |ev: &[Event], f: fn(&Event) -> bool| ev.iter().filter(|e| f(e)).count();
    assert_eq!(n(&ev, |e| matches!(e, Event::PlateLift { .. })), 0);
    assert!(n(&ev, |e| matches!(e, Event::PlateSwallow { .. })) >= 2);
    assert_eq!(w.enemies[s].gulps, 0, "lying in wait it does not fill");
    // 싸우는 동안: 판 가장자리에 선 방랑자 — 달팽이는 쉬기만 하게 묶어 두고(쓸기를 빼고) 판의 몫만 본다.
    rouse(&mut w, s);
    let hp = w.player.hp;
    let mut ev = Vec::new();
    for _ in 0..ticks(CYCLE * 2.0) {
        ev.extend(w.step(&Actions::default(), &t));
        w.player.pos = spot;
        w.enemies[s].state = EState::Recover { t: 0.0 };
    }
    let swallowed = n(&ev, |e| matches!(e, Event::PlateSwallow { .. }));
    assert!(swallowed >= 2, "{swallowed}");
    assert_eq!(n(&ev, |e| matches!(e, Event::PlateLift { .. })), 0);
    assert_eq!(w.enemies[s].gulps as usize, swallowed);
    assert_eq!(w.player.hp, hp, "the plate lifted nothing");
}

/// 차면 고리를 내뱉는다(넘는 고리 — 둘레의 원판 예고), 내뱉으면 빈다. 2단계는 덜 삼키고 뱉는다.
#[test]
fn a_full_snail_spits_a_ring_and_empties() {
    let t = Tuning::default();
    for roused in [false, true] {
        let (mut w, s) = seated();
        rouse(&mut w, s);
        w.enemies[s].roused = roused;
        let need = w.enemies[s].gulps_needed();
        assert_eq!(need < SNAIL_GULPS, roused);
        w.enemies[s].gulps = need;
        w.player.pos = vec3(0.0, 0.0, 6.0);
        let mut spat = false;
        for _ in 0..ticks(1.0) {
            w.step(&Actions::default(), &t);
            w.player.pos = vec3(0.0, 0.0, 6.0);
            if w.enemies[s].atk == Atk::Wave && matches!(w.enemies[s].state, EState::Tele { .. }) {
                spat = true;
                break;
            }
        }
        assert!(spat, "roused {roused}");
        assert_eq!(w.enemies[s].gulps, 0);
    }
}

/// 판 위에서는 단단하다(모든 배를 곱한 뒤 × `SNAIL_SEAT_TAKE`, 끝수 올림) — 판 밖에서는 그대로 든다.
#[test]
fn the_snail_is_hard_on_its_plate_and_soft_off_it() {
    let t = Tuning::default();
    let (mut w, s) = seated();
    rouse(&mut w, s);
    let base = 50;
    let on = hurt_by(&w.enemies[s], base, false, 0, Knack::NONE, &t);
    assert_eq!(on, (base as f32 * SNAIL_SEAT_TAKE).ceil() as i32);
    w.enemies[s].pos = vec3(SNAIL_SEAT_R + 1.0, 0.0, 0.0);
    assert!(!w.enemies[s].seated());
    assert_eq!(
        hurt_by(&w.enemies[s], base, false, 0, Knack::NONE, &t),
        base
    );
}

/// 판 밖의 달팽이는 판을 삼키지 못한다 — 판은 제 박자로 뜬다. 쫓아오지 않고 느리게 기어 제 판으로 돌아가 다시 앉는다.
#[test]
fn off_its_plate_the_snail_lets_it_lift_and_crawls_back_to_sit() {
    let t = Tuning::default();
    let (mut w, s) = seated();
    rouse(&mut w, s);
    w.enemies[s].pos = vec3(6.0, 0.0, 0.0);
    // 들이받기 거리 밖의 방랑자(끈 안) — 쫓아오지도 들이받지도 않는다.
    let far = vec3(-14.0, 0.0, 0.0);
    w.player.pos = far;
    let mut ev = Vec::new();
    let mut back = None;
    for k in 0..ticks(12.0) {
        ev.extend(w.step(&Actions::default(), &t));
        w.player.pos = far;
        // 다시 앉은 뒤에는 판을 삼키고 고리를 내뱉을 수 있다(2단계는 한 번에) — 기어 오는 동안만 본다.
        if back.is_none() {
            assert!(
                !matches!(w.enemies[s].state, EState::Tele { .. }),
                "no strike from afar"
            );
        }
        if back.is_none() && w.enemies[s].seated() {
            back = Some(k as f32 * TICK_DT);
        }
    }
    let back = back.expect("it crawls back to its plate");
    // 6 m를 기어 오는 데 몇 초 — 방랑자가 쫓아가 칠 틈이 있다.
    let speed = w.enemies[s].def().speed;
    assert!(back >= (6.0 - SNAIL_SEAT_R) / speed * 0.9, "{back}");
    // 판 밖에 있는 동안(한 바퀴 내내 붙들어 둔다)은 판이 제 박자로 뜬다.
    let mut ev = Vec::new();
    for _ in 0..ticks(CYCLE + 0.5) {
        ev.extend(w.step(&Actions::default(), &t));
        w.player.pos = far;
        w.enemies[s].pos = vec3(6.0, 0.0, 0.0);
        w.enemies[s].state = EState::Recover { t: 0.0 };
    }
    assert!(ev.iter().any(|e| matches!(e, Event::PlateLift { .. })));
    assert!(!ev.iter().any(|e| matches!(e, Event::PlateSwallow { .. })));
}
