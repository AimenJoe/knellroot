//! 입력 기준과 락온: 쿼터뷰·락온 기준, 락온 켜고 끄기·풀린 뒤의 걸음, 대상이 쓰러졌을 때.
use super::*;

#[test]
fn quarter_basis_moves_up_toward_minus_z_and_lock_basis_toward_target() {
    let m = move_to_world(vec2(0.0, 1.0), Basis::Quarter { yaw: 0.0 }, Vec3::ZERO);
    assert!(m.z < -0.99 && m.x.abs() < 1e-6);
    let m = move_to_world(vec2(0.0, 1.0), Basis::Lock(vec3(5.0, 0.0, 0.0)), Vec3::ZERO);
    assert!(m.x > 0.99, "forward is toward the target: {m:?}");
    let r = move_to_world(
        vec2(1.0, 0.0),
        Basis::Lock(vec3(0.0, 0.0, -5.0)),
        Vec3::ZERO,
    );
    assert!(r.x > 0.99, "right of a target in -z is +x: {r:?}");
}

#[test]
fn quarter_basis_follows_the_camera_yaw_so_stick_up_is_screen_up() {
    // 요 90°: 카메라가 +x 쪽에서 본다 → 화면 위 = -x.
    let m = move_to_world(vec2(0.0, 1.0), Basis::Quarter { yaw: 90.0 }, Vec3::ZERO);
    assert!(m.x < -0.99 && m.z.abs() < 1e-4, "{m:?}");
    let r = move_to_world(vec2(1.0, 0.0), Basis::Quarter { yaw: 90.0 }, Vec3::ZERO);
    assert!(
        r.z < -0.99,
        "right of screen is -z when looking from +x: {r:?}"
    );
}

#[test]
fn lock_button_toggles_and_the_basis_switches_the_same_tick() {
    let t = Tuning::default();
    let mut w = world_with_boss();
    let ev = w.step(
        &Actions {
            lock: true,
            ..Default::default()
        },
        &t,
    );
    assert!(ev.contains(&Event::LockOn));
    assert_eq!(w.basis(), Basis::Lock(w.enemies[0].pos));
    let ev = w.step(
        &Actions {
            lock: true,
            ..Default::default()
        },
        &t,
    );
    assert!(ev.contains(&Event::LockOff));
    assert!(matches!(w.basis(), Basis::Quarter { .. }));
}

#[test]
fn releasing_lock_while_holding_the_stick_keeps_walking_the_same_way_until_the_stick_is_let_go() {
    let t = Tuning::default();
    let mut w = world_with_boss();
    w.player.pos = vec3(0.0, 0.0, -14.0); // 보스(0,-8) 위쪽 — 쿼터뷰 기준과 락온 기준이 거의 반대
    w.step(
        &Actions {
            lock: true,
            ..Default::default()
        },
        &t,
    );
    let back = Actions {
        move_dir: vec2(0.0, -1.0),
        ..Default::default()
    }; // 보스에게서 물러나기
    for _ in 0..30 {
        w.step(&back, &t);
    }
    let before = w.player.vel.normalize();
    // 쥔 채로 풀기: 걷는 방향이 그대로.
    w.step(&Actions { lock: true, ..back }, &t);
    for _ in 0..5 {
        w.step(&back, &t);
    }
    assert!(w.lock.is_none());
    assert!(
        w.player.vel.normalize().dot(before) > 0.98,
        "{:?} vs {before:?}",
        w.player.vel
    );
    // 놓았다 다시 쥐면 쿼터뷰 기준(화면 아래 = 반대쪽).
    w.step(&Actions::default(), &t);
    for _ in 0..30 {
        w.step(&back, &t);
    }
    let quarter_down = move_to_world(
        vec2(0.0, -1.0),
        Basis::Quarter { yaw: t[P::CamQYaw] },
        w.player.pos,
    );
    assert!(w.player.vel.normalize().dot(quarter_down) > 0.98);
}

#[test]
fn the_unlock_hold_ends_by_itself_after_the_hold_time() {
    let t = Tuning::default();
    let mut w = world_with_boss();
    w.player.pos = vec3(0.0, 0.0, -14.0);
    w.step(
        &Actions {
            lock: true,
            ..Default::default()
        },
        &t,
    );
    let back = Actions {
        move_dir: vec2(0.0, -1.0),
        ..Default::default()
    };
    w.step(&back, &t);
    w.step(&Actions { lock: true, ..back }, &t);
    let ticks = (t[P::MoveHoldMax] / TICK_DT).ceil() as usize + 2;
    for _ in 0..ticks {
        w.step(&back, &t);
    }
    assert!(w.hold.is_none());
}

#[test]
fn lock_drops_when_the_target_dies() {
    let t = Tuning::default();
    let mut w = World::new("test", 20.0);
    w.spawn_mob(vec3(0.0, 0.0, -1.0));
    w.step(
        &Actions {
            lock: true,
            ..Default::default()
        },
        &t,
    );
    assert!(w.lock.is_some());
    w.enemies[0].state = EState::Dead;
    let ev = w.step(&Actions::default(), &t);
    // 0181: 버튼 없이 풀림 = LockLost(카메라는 숄더뷰에 머문다).
    assert!(ev.contains(&Event::LockLost) && w.lock.is_none());
}

/// 2026-11-06: 락온한 적이 쓰러지면 그 자리에서 가장 가까운 적으로 넘어가고, 둘레에 아무도 없으면 풀린다.
#[test]
fn a_fallen_lock_target_hands_off_to_the_nearest_enemy_or_lets_go() {
    let t = Tuning::default();
    let mut w = World::new("test", 20.0);
    w.spawn_mob(vec3(0.0, 0.0, -4.0)); // 0: 락온 대상
    w.spawn_mob(vec3(9.0, 0.0, 0.0)); // 1: 플레이어에게는 가깝지만 대상 자리에서 멀다
    w.spawn_mob(vec3(2.0, 0.0, -7.0)); // 2: 대상 자리에서 가장 가깝다
    w.lock = Some(0);
    w.enemies[0].hp = 0;
    w.enemies[0].state = EState::Dead;
    let ev = w.step(&Actions::default(), &t);
    assert_eq!(w.lock, Some(2), "next to where the target fell");
    assert!(!ev.contains(&Event::LockLost), "stays in lock-on");
    // 그 적도 쓰러지고, 남은 적(1)은 둘레 밖 → 풀린다.
    w.enemies[2].hp = 0;
    w.enemies[2].state = EState::Dead;
    let ev = w.step(&Actions::default(), &t);
    assert_eq!(w.lock, None);
    assert!(ev.contains(&Event::LockLost));
}

/// 2026-11-19(사장 "락온 할 때 가장 가까운 적을 고르는 게 아닌 것 같아"): 락온은 가장 가까운 적을 잡는다 — 등 뒤의 가까운 적이
/// 앞의 먼 적보다 먼저. 바라보는 쪽은 거리가 비슷할 때만 가른다.
#[test]
fn lock_on_picks_the_nearest_enemy_even_behind() {
    let t = Tuning::default();
    let lock = Actions {
        lock: true,
        ..Default::default()
    };
    let mut w = World::new("test", 30.0);
    let f = w.player.facing_dir();
    w.spawn_mob(w.player.pos + f * 12.0); // 0: 앞의 먼 적
    w.spawn_mob(w.player.pos - f * 3.0); // 1: 등 뒤의 가까운 적
    w.step(&lock, &t);
    assert_eq!(w.lock, Some(1), "the nearest one, even behind");
    // 거리가 거의 같으면 바라보는 쪽.
    let mut w = World::new("test", 30.0);
    let f = w.player.facing_dir();
    w.spawn_mob(w.player.pos - f * 5.0); // 0: 등 뒤 5m
    w.spawn_mob(w.player.pos + f * 5.5); // 1: 앞 5.5m
    w.step(&lock, &t);
    assert_eq!(w.lock, Some(1), "about the same distance: the one in front");
}

/// 2차 QA(0368): 락온 중 넘겨다보면(0338 — 카메라가 대상에서 `cam.lock.peek deg`만큼 돈다) 스틱 위는 화면의 앞이다. 옛것은 대상
/// 쪽 그대로라 화면과 75°까지 어긋났다. 바라보는 쪽(몸)은 그대로 대상이다.
#[test]
fn stick_up_follows_the_screen_while_peeking_in_lock() {
    let t = Tuning::default();
    let mut w = world_with_boss();
    w.step(
        &Actions {
            lock: true,
            ..Default::default()
        },
        &t,
    );
    assert!(w.lock.is_some());
    let to_boss = (w.enemies[0].pos - w.player.pos).normalize();
    let up = Actions {
        move_dir: vec2(0.0, 1.0),
        ..Default::default()
    };
    // 넘겨다보지 않으면 대상 쪽(-z).
    for _ in 0..10 {
        w.step(&up, &t);
    }
    assert!(w.player.vel.normalize().dot(to_boss) > 0.99);
    // 오른쪽으로 75° 넘겨다본다: 카메라의 앞(요 − 75°)으로 걷는다.
    let peek = 75f32.to_radians();
    w.lock_peek = peek;
    for _ in 0..20 {
        w.step(&up, &t);
    }
    let d = w.enemies[0].pos - w.player.pos;
    let yaw = d.x.atan2(d.z) - peek;
    let screen = vec3(yaw.sin(), 0.0, yaw.cos());
    let v = vec3(w.player.vel.x, 0.0, w.player.vel.z).normalize();
    assert!(
        v.dot(screen) > 0.97,
        "walks where the screen looks: {v:?} vs {screen:?}"
    );
    assert!(w.lock.is_some(), "still locked");
}
