//! 깨진 종 조각(0383 — 마을의 기믹): 매달린 종 조각이 깨진 종지기의 울림 고리를 한 겹 혼자 낸다. 방랑자는 한 눈금(뛰면 넘는다 —
//! 뿌리 구멍과 같은 틀), 적은 건드리지 않는다. 집 진 집게만: 엎드린 집은 고리가 닿아야 일어나고(다가가거나 쏘아서는 아니다),
//! 싸우다 숨은 집은 고리가 닿으면 단번에 열린다(`HERMIT_PRIED`).
use super::vent::{Vent, VentKind};
use super::*;
use crate::tuning::{BELL_REACH, BELL_REST, FIELD_WAKE_R, HERMIT_PRIED, HP_UNIT, TICK_DT};

fn ticks(secs: f32) -> usize {
    (secs / TICK_DT).ceil() as usize
}

/// 원점의 종 조각 하나 — 곧 예고가 시작한다(쉼의 끝 0.1초 전).
fn bell_world() -> World {
    let mut w = World::new("test", 30.0);
    w.vents
        .push(Vent::of(VentKind::Bell, Vec3::ZERO, BELL_REST - 0.1));
    w
}

/// 앞머리가 `d` m에 닿는 초(지금부터) — 종지기의 예고 · 빠르기.
fn front_reaches(d: f32) -> f32 {
    0.1 + crate::species::BELLKEEPER.wave_tele + d / crate::species::BELLKEEPER.wave_speed
}

/// 터(원점 둘레)에 엎드린 집 진 집게 — 원점의 종 조각에서 `d` m 북쪽.
fn lying_hermit(w: &mut World, d: f32) -> usize {
    let b = w.spawn(Kind::Hermit, vec3(0.0, 0.0, -d));
    w.enemies[b].lie_in_wait(0.0);
    assert!(w.enemies[b].lying() && w.enemies[b].bell_woken());
    b
}

/// 방랑자에게는 뿌리 구멍과 같다: 고리 한 겹 · 한 눈금 · 사건은 예고 하나 · 종소리 하나(`bell`).
#[test]
fn the_bell_shard_rings_once_a_cycle_and_hits_a_standing_wanderer_once() {
    let t = Tuning::default();
    let mut w = bell_world();
    let cycle = w.vents[0].cycle();
    assert!((w.vents[0].reach() - BELL_REACH).abs() < 1e-6);
    w.player.pos = vec3(5.0, 0.0, 0.0);
    let hp = w.player.hp;
    let mut ev = Vec::new();
    for _ in 0..ticks(cycle - 0.2) {
        ev.extend(w.step(&Actions::default(), &t));
        w.player.pos.x = 5.0;
    }
    assert_eq!(hp - w.player.hp, HP_UNIT, "one notch, once");
    let rises: Vec<_> = ev
        .iter()
        .filter_map(|e| match e {
            Event::VentRise { bell, .. } => Some(*bell),
            _ => None,
        })
        .collect();
    assert_eq!(rises, vec![true], "one ring, a bell's");
    // 맞춰 뛰면 넘는다.
    let mut w = bell_world();
    w.player.pos = vec3(5.0, 0.0, 0.0);
    let hp = w.player.hp;
    let press = ticks(front_reaches(5.0) - t[P::JumpTime] * 0.5);
    for i in 0..ticks(cycle - 0.2) {
        w.step(
            &Actions {
                jump: i == press,
                ..Default::default()
            },
            &t,
        );
    }
    assert_eq!(w.player.hp, hp, "jumped over");
}

/// 승(0383): 고리는 적을 건드리지 않는다 — 싸우는 적도 서 있는 적도 그대로(뿌리 구멍과 다르다: 휘청이게 하는 것은 성소의 전).
#[test]
fn the_bell_ring_passes_through_other_foes() {
    let t = Tuning::default();
    let mut w = bell_world();
    w.unhurt = true;
    w.player.pos = vec3(0.0, 0.0, -14.0);
    let (fa, sa) = (vec3(4.0, 0.0, 0.0), vec3(-4.0, 0.0, 0.0));
    let fight = w.spawn(Kind::Husk, fa);
    let stand = w.spawn(Kind::Husk, sa);
    w.enemies[stand].state = EState::Idle;
    let cycle = w.vents[0].cycle();
    for _ in 0..ticks(cycle - 0.2) {
        w.enemies[fight].pos = fa;
        w.enemies[fight].state = EState::Chase;
        w.enemies[stand].pos = sa;
        let ev = w.step(&Actions::default(), &t);
        assert!(!ev.iter().any(|e| matches!(e, Event::VentStagger { .. })));
        assert!(!matches!(w.enemies[fight].state, EState::Stagger { .. }));
        assert!(matches!(w.enemies[stand].state, EState::Idle));
    }
}

/// 전(0383): 엎드린 집게는 방랑자가 곁에 서도(`FIELD_WAKE_R` 안) 쏘아도 일어나지 않는다 — 종 조각의 고리가 집에 닿는 틱에 일어난다.
#[test]
fn the_lying_hermit_wakes_to_the_ring_not_to_a_step_or_a_shot() {
    let t = Tuning::default();
    // 종 조각이 없는 터: 바로 곁에 서도(`FIELD_WAKE_R` 안) · 쇠뇌로 쏘아 맞혀도 그대로 엎드려 있다.
    let mut w = World::new("test", 30.0);
    w.unhurt = true;
    w.set_weapon(crate::weapons::Id::Crossbow);
    let b = lying_hermit(&mut w, 6.0);
    let stand = vec3(0.0, 0.0, -6.0 + FIELD_WAKE_R * 0.5);
    w.player.pos = stand;
    let mut flew = false;
    for i in 0..ticks(4.0) {
        let a = Actions {
            cast: i == 0,
            ..Default::default()
        };
        w.step(&a, &t);
        flew |= !w.bolts.is_empty();
        w.player.pos = stand;
    }
    assert!(flew, "a bolt flew");
    assert!(w.enemies[b].lying(), "neither a step nor a shot wakes it");
    // 종 조각의 고리가 집(6m)에 닿으면 일어난다 — 방랑자는 터의 끈 안, 고리 밖에 선다.
    let mut w = bell_world();
    w.unhurt = true;
    let b = lying_hermit(&mut w, 6.0);
    w.player.pos = vec3(0.0, 0.0, 12.0);
    let mut woke = None;
    for i in 0..ticks(w.vents[0].cycle()) {
        let ev = w.step(&Actions::default(), &t);
        w.player.pos = vec3(0.0, 0.0, 12.0);
        if woke.is_none() && !w.enemies[b].lying() {
            assert!(ev.iter().any(|e| matches!(e, Event::VentStagger { .. })));
            woke = Some(i as f32 * TICK_DT);
        }
    }
    let at = woke.expect("the ring shook the house awake");
    assert!(
        (at - front_reaches(6.0)).abs() < 0.35,
        "when the ring got there ({at}s)"
    );
    // 방랑자가 끈 밖이면 고리가 닿아도 그대로(아무도 없는 터에서 혼자 일어나지 않는다).
    let mut w = bell_world();
    let b = lying_hermit(&mut w, 6.0);
    let leash = w.enemies[b].leash;
    w.player.pos = vec3(0.0, 0.0, leash + 2.0);
    for _ in 0..ticks(w.vents[0].cycle()) {
        w.step(&Actions::default(), &t);
        w.player.pos = vec3(0.0, 0.0, leash + 2.0);
    }
    assert!(w.enemies[b].lying(), "nobody near — it lies on");
}

/// 전(0383): 싸우다 집 속에 숨은 집게에 고리가 닿으면 자세가 단번에 깨져 집이 들린다(`HERMIT_PRIED` — 체력은 그대로). 숨지 않은
/// 집게는 고리가 지나가도 그대로다.
#[test]
fn the_ring_pries_a_hiding_hermit_open_and_leaves_an_open_one_be() {
    let t = Tuning::default();
    let run = |hide: bool| {
        let mut w = bell_world();
        w.unhurt = true;
        let b = w.spawn(Kind::Hermit, vec3(0.0, 0.0, -5.0));
        w.enemies[b].steady = true;
        w.player.pos = vec3(0.0, 0.0, 3.5);
        let hp = w.enemies[b].hp;
        let mut pried = false;
        for _ in 0..ticks(front_reaches(5.0) + 0.3) {
            if hide && w.enemies[b].hide.is_none() && !pried {
                w.enemies[b].hide_now();
            }
            if !hide {
                w.enemies[b].state = EState::Chase;
            }
            w.enemies[b].pos = vec3(0.0, 0.0, -5.0);
            w.step(&Actions::default(), &t);
            w.player.pos = vec3(0.0, 0.0, 3.5);
            if let EState::Stagger { dur, .. } = w.enemies[b].state {
                if (dur - HERMIT_PRIED).abs() < 1e-4 && w.enemies[b].stance.broken > 0.0 {
                    pried = true;
                }
            }
        }
        (pried, w.enemies[b].hp == hp)
    };
    assert_eq!(run(true), (true, true), "the ring pried the house open");
    assert!(!run(false).0, "an open hermit is not staggered");
}
