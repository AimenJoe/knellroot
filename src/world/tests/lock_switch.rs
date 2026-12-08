//! 락온 대상 바꾸기(0298 — 사장 "락 온시, 좌우d버튼(화면회전) 으로 전/후 적들 타겟 바꿀수있어함"): 락온 중의 십자 ←·→는
//! 지금 대상에서 잰 부호 각으로 그 쪽의 가장 가까운 후보로 바꾼다 — 반대편으로 돌아 넘어가지 않고, 바꾼 뒤 짧게 쉰다.
use super::*;

/// 마당: 방랑자는 가운데에서 -z를 본다(오른쪽 = +x). 적은 서 있다.
fn yard(at: &[(f32, f32)]) -> World {
    let mut w = World::new("test", 30.0);
    w.player.facing = std::f32::consts::PI;
    for &(x, z) in at {
        mob_with(&mut w, vec3(x, 0.0, z), 50);
    }
    idle(&mut w);
    w
}

/// 한 틱(적은 세워 둔 채).
fn tick(w: &mut World, t: &Tuning, a: Actions) -> Vec<Event> {
    let ev = w.step(&a, t);
    idle(w);
    ev
}

fn lock_on(w: &mut World, t: &Tuning) {
    tick(
        w,
        t,
        Actions {
            lock: true,
            ..Default::default()
        },
    );
    assert!(w.lock.is_some(), "locked on");
}

fn side(right: bool) -> Actions {
    Actions {
        switch: if right { 1 } else { -1 },
        ..Default::default()
    }
}

/// 누르고 대기(`lock.switch cd s`)가 다 지날 때까지 쉰다. 바꿨으면 그 사건이 있다.
fn switch(w: &mut World, t: &Tuning, right: bool) -> Vec<Event> {
    let mut ev = tick(w, t, side(right));
    let rest = (t[P::LockSwitchCd] / TICK_DT).ceil() as usize + 1;
    for _ in 0..rest {
        ev.extend(tick(w, t, Actions::default()));
    }
    ev
}

#[test]
fn right_takes_the_nearest_foe_clockwise_left_the_other_side_and_neither_wraps() {
    let t = Tuning::default();
    // 지금 대상(가운데) · 오른쪽 둘(가까운 각 · 먼 각) · 왼쪽 하나.
    let mut w = yard(&[(0.0, -6.0), (3.0, -6.0), (7.0, -3.0), (-3.0, -6.0)]);
    lock_on(&mut w, &t);
    assert_eq!(w.lock, Some(0), "the foe straight ahead is locked first");
    let ev = switch(&mut w, &t, true);
    assert_eq!(w.lock, Some(1), "right = the smallest clockwise angle");
    assert!(ev.contains(&Event::LockOn), "a switch says LockOn again");
    switch(&mut w, &t, true);
    assert_eq!(w.lock, Some(2));
    // 오른쪽 끝: 더 누르면 그대로 — 왼쪽 끝의 적으로 돌아 넘어가지 않는다.
    let ev = switch(&mut w, &t, true);
    assert_eq!(w.lock, Some(2), "no wrap-around from the right end");
    assert!(!ev.contains(&Event::LockOn), "nothing happened");
    // 왼쪽으로 하나씩 되돌아온다.
    switch(&mut w, &t, false);
    assert_eq!(w.lock, Some(1));
    switch(&mut w, &t, false);
    assert_eq!(w.lock, Some(0));
    switch(&mut w, &t, false);
    assert_eq!(w.lock, Some(3));
    switch(&mut w, &t, false);
    assert_eq!(w.lock, Some(3), "no wrap-around from the left end");
}

#[test]
fn n_foes_are_all_reached_in_n_minus_one_presses_from_either_end() {
    let t = Tuning::default();
    let ring: Vec<(f32, f32)> = (0..6)
        .map(|k| {
            let a = std::f32::consts::PI - 1.2 + k as f32 * 0.45;
            (a.sin_d() * 8.0, a.cos_d() * 8.0)
        })
        .collect();
    let mut w = yard(&ring);
    lock_on(&mut w, &t);
    // 왼쪽 끝까지 간 뒤 오른쪽으로 다섯 번이면 여섯이 다 잡힌다.
    for _ in 0..6 {
        switch(&mut w, &t, false);
    }
    let mut seen = vec![w.lock.unwrap()];
    for _ in 0..5 {
        switch(&mut w, &t, true);
        seen.push(w.lock.unwrap());
    }
    seen.sort();
    seen.dedup();
    assert_eq!(seen.len(), 6, "{seen:?}");
}

/// 둘레를 두른 적(개발 시나리오 Elites의 자리 — 앞 · 오른쪽 뒤 · 왼쪽 뒤): 이음매는 가장 넓은 틈(등 뒤)에 — 오른쪽 끝에서 한 번 더
/// 누르면 그대로, 왼쪽으로 하나씩 되돌아온다(헤드리스 `lockcam.js`가 찾은 것: 지금 대상 기준 부호 각만으로는 오른쪽 적에서 다시 →를
/// 누르면 등 뒤를 돌아 왼쪽 적으로 넘어갔다).
#[test]
fn foes_all_around_still_form_one_line_with_the_seam_in_the_widest_gap() {
    let t = Tuning::default();
    let mut w = yard(&[(0.0, -5.0), (9.0, 2.0), (-7.0, 3.0)]);
    lock_on(&mut w, &t);
    assert_eq!(w.lock, Some(0));
    switch(&mut w, &t, true);
    assert_eq!(w.lock, Some(1), "→ the foe on the right");
    let ev = switch(&mut w, &t, true);
    assert_eq!(w.lock, Some(1), "no wrap behind the back to the left foe");
    assert!(!ev.contains(&Event::LockOn));
    switch(&mut w, &t, false);
    assert_eq!(w.lock, Some(0), "← comes back");
    switch(&mut w, &t, false);
    assert_eq!(w.lock, Some(2));
    switch(&mut w, &t, false);
    assert_eq!(w.lock, Some(2), "left end");
    switch(&mut w, &t, true);
    assert_eq!(w.lock, Some(0), "→ comes back");
}

#[test]
fn a_second_press_inside_the_cooldown_is_ignored() {
    let t = Tuning::default();
    let mut w = yard(&[(0.0, -6.0), (3.0, -6.0), (7.0, -3.0)]);
    lock_on(&mut w, &t);
    tick(&mut w, &t, side(true));
    assert_eq!(w.lock, Some(1));
    tick(&mut w, &t, side(true));
    assert_eq!(
        w.lock,
        Some(1),
        "a press one tick later is inside the cooldown"
    );
    for _ in 0..(t[P::LockSwitchCd] / TICK_DT).ceil() as usize {
        tick(&mut w, &t, Actions::default());
    }
    tick(&mut w, &t, side(true));
    assert_eq!(
        w.lock,
        Some(2),
        "after the cooldown the next press switches"
    );
}

#[test]
fn the_input_basis_follows_the_new_target_on_the_switch_tick() {
    let t = Tuning::default();
    let mut w = yard(&[(0.0, -6.0), (5.0, -2.0)]);
    lock_on(&mut w, &t);
    tick(&mut w, &t, side(true));
    assert_eq!(w.lock, Some(1));
    assert_eq!(w.basis(), Basis::Lock(w.enemies[1].pos));
}

#[test]
fn far_sleeping_and_harmless_foes_are_skipped() {
    let t = Tuning::default();
    // 오른쪽에: 락온 거리 밖(약 21 m) · 잠든 적 — 둘 다 건너뛴다. 왼쪽 하나는 닿는다.
    let mut w = yard(&[(0.0, -6.0), (20.0, -8.0), (3.0, -6.0), (-3.0, -6.0)]);
    w.enemies[2].state = EState::Dormant;
    w.enemies[2].waking = false;
    lock_on(&mut w, &t);
    w.enemies[2].state = EState::Dormant;
    assert_eq!(w.lock, Some(0));
    let ev = w.step(&side(true), &t);
    assert_eq!(w.lock, Some(0), "nothing on the right is in reach: {ev:?}");
    w.step(&side(false), &t);
    assert_eq!(w.lock, Some(3));
}

#[test]
fn a_foe_behind_a_wall_is_skipped_unless_the_sight_filter_is_off() {
    let wall = |w: &mut World| {
        // 방랑자와 오른쪽 적 사이의 벽(높이 3 m).
        w.obstacles.push(Aabb {
            min: vec3(1.0, 0.0, -4.5),
            max: vec3(2.5, 3.0, -3.0),
        });
    };
    let t = Tuning::default();
    let mut w = yard(&[(0.0, -6.0), (3.0, -6.0)]);
    wall(&mut w);
    // 길 격자는 적의 틱이 짓는다(한 틱 돌린 뒤).
    tick(&mut w, &t, Actions::default());
    lock_on(&mut w, &t);
    assert_eq!(w.lock, Some(0));
    assert!(
        !w.can_switch_lock(),
        "the only other foe is behind the wall"
    );
    tick(&mut w, &t, side(true));
    assert_eq!(w.lock, Some(0), "the wall hides it");
    // 랩에서 시야 거르기를 끄면 벽 너머도 잡힌다.
    let mut off = Tuning::default();
    off.set(crate::tuning::idx(P::LockSwitchSight), 0.0);
    let mut w = yard(&[(0.0, -6.0), (3.0, -6.0)]);
    wall(&mut w);
    tick(&mut w, &off, Actions::default());
    lock_on(&mut w, &off);
    tick(&mut w, &off, side(true));
    assert_eq!(w.lock, Some(1));
}

#[test]
fn foes_in_a_line_behind_the_target_go_farther_to_the_right_and_nearer_to_the_left() {
    let t = Tuning::default();
    // 사장의 "전/후": 앞뒤로 한 줄에 선 적(각이 같다).
    let mut w = yard(&[(0.0, -5.0), (0.0, -9.0), (0.0, -13.0)]);
    lock_on(&mut w, &t);
    assert_eq!(w.lock, Some(0));
    switch(&mut w, &t, true);
    assert_eq!(w.lock, Some(1), "→ = the next one farther along the line");
    switch(&mut w, &t, true);
    assert_eq!(w.lock, Some(2));
    switch(&mut w, &t, false);
    assert_eq!(w.lock, Some(1), "← = the next one nearer");
}

#[test]
fn a_fallen_target_still_hands_off_by_where_it_fell_after_a_switch() {
    let t = Tuning::default();
    let mut w = yard(&[(0.0, -6.0), (6.0, -6.0), (8.0, -8.0)]);
    lock_on(&mut w, &t);
    switch(&mut w, &t, true);
    assert_eq!(w.lock, Some(1));
    // 바꾼 대상이 쓰러지면 옛 규칙 그대로: 쓰러진 자리 가까이(8 m 안)의 가장 가까운 적.
    w.enemies[1].hp = 0;
    w.enemies[1].state = EState::Dead;
    let ev = tick(&mut w, &t, Actions::default());
    assert_eq!(w.lock, Some(2), "{ev:?}");
    assert!(!ev.contains(&Event::LockLost));
}

#[test]
fn without_a_lock_the_side_buttons_still_turn_the_ground() {
    let t = Tuning::default();
    let mut w = yard(&[(0.0, -6.0), (3.0, -6.0)]);
    // 0338: 락온이 없을 때의 대상 바꾸기 손(오른쪽 스틱 · 휠)은 아무 일도 아니다 — 돌리기 버튼만 땅을 돌린다.
    let ev = tick(&mut w, &t, side(true));
    assert!(w.lock.is_none() && w.player.state == PState::Idle && ev.is_empty());
    let ev = tick(
        &mut w,
        &t,
        Actions {
            turn_right: true,
            ..Default::default()
        },
    );
    assert!(w.lock.is_none());
    assert!(
        matches!(w.player.state, PState::Turn { .. })
            || ev.iter().any(|e| matches!(e, Event::Turn { .. })),
        "{:?}",
        w.player.state
    );
}
