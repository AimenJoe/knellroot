//! 고인 물의 뱀장어(0352 — 멈추지 않는 갱도의 필드 보스): 물가가 싸움의 선이다. 잠긴 동안에는 맞지 않고 물결만 보인다 —
//! 방랑자에게 가장 가까운 물가로 헤엄쳐 머리를 내밀고(물기 → 꼬리 쓸기 → 세 번 뿜기), 물에서 나오지 않는다. 물속의 방랑자는
//! 받아칠 수 없는 꼬리만 받는다. 수 고르기의 셈은 `enemy::eel_tests`.
use super::*;
use crate::enemy::Atk;
use crate::scenario::{build, Scenario};
use crate::tuning::{
    EEL_BEACHED, EEL_BERTH_DEPTH, EEL_BERTH_NEAR, EEL_BERTH_STEP, EEL_SHIFT, EEL_SPITS,
};
use crate::world::eel::berth;

/// 남쪽 물가 앞의 마른 자리: 보이는 물가(z ≈ −6 — 물 칸의 변 z = −5에서 1 m쯤 안쪽, 0354)에서 1.3 m, 뱀장어가 머리를 내밀
/// 자리(물가에서 `EEL_BERTH_DEPTH` 안쪽)에서 2.2 m쯤 — 무는 거리 안이다.
const STAND: Vec3 = vec3(0.0, 0.0, -4.7);

/// 개발 시나리오의 물 고인 방(물 칸: x −5..5 · z −13..−5 — 물가는 그 변에서 1 m쯤 안쪽의 굽이다)에 깨어 잠긴 뱀장어 — 방랑자는
/// `at`에 선다.
fn pond(at: Vec3) -> (World, usize) {
    let mut w = build(Scenario::Eel);
    w.unhurt = true;
    w.player.pos = at;
    w.player.prev = at;
    w.player.facing = std::f32::consts::PI;
    let b = w.enemies.iter().position(|e| e.kind == Kind::Eel).unwrap();
    let en = &mut w.enemies[b];
    en.state = EState::Chase;
    en.stand = 1.0;
    en.steady = true;
    (w, b)
}

/// 방랑자를 `at`에 세워 둔 채 `secs`초 — 뱀장어가 연 수들(차례대로, 그 수를 연 자리 · 잠기지 않고 이은 것인가와 함께)과 나온 사건.
fn watch(w: &mut World, b: usize, at: Vec3, secs: f32) -> (Vec<(Atk, Vec3, bool)>, Vec<Event>) {
    let t = Tuning::default();
    let (mut moves, mut ev) = (Vec::new(), Vec::new());
    let mut last: Option<f32> = None;
    let mut dived = true;
    for _ in 0..(secs * 60.0) as usize {
        w.player.pos = at;
        w.player.prev = at;
        w.player.state = PState::Idle;
        ev.extend(w.step(&Actions::default(), &t));
        let en = &w.enemies[b];
        let now = match en.state {
            EState::Tele { t } => Some(t),
            _ => None,
        };
        if let Some(t) = now {
            if last.is_none_or(|l| t < l) {
                moves.push((en.atk, en.pos, !dived));
                dived = false;
            }
        }
        dived |= en.dived();
        last = now;
        // 물 밖으로 나오지 않는다.
        assert!(
            w.ground.as_ref().unwrap().wet(en.pos),
            "out of its water at {:?}",
            en.pos
        );
    }
    (moves, ev)
}

/// 평타 하나를 내고 `ticks` 동안 — 뱀장어는 `pin`에 그 상태로 붙들어 둔다(헤엄쳐 달아나 빗나가는 것과 가리려는 것).
fn swing_at(w: &mut World, b: usize, pin: Vec3, state: EState, ticks: usize) -> Vec<Event> {
    let t = Tuning::default();
    let mut ev = Vec::new();
    for i in 0..ticks {
        let en = &mut w.enemies[b];
        en.pos = pin;
        en.prev = pin;
        en.state = state;
        en.stalled = (pin, 0);
        w.player.stamina = 100.0;
        ev.extend(w.step(
            &Actions {
                attack: i == 0,
                ..Default::default()
            },
            &t,
        ));
    }
    ev
}

/// 잠긴 동안에는 맞지 않고 새로 락온되지도 않는다(`Enemy::active` 한 곳) — 걸어 둔 락온은 풀리지 않는다. 머리를 내민 동안
/// (예고 · 후딜 · 휘청)에는 맞는다.
#[test]
fn under_the_water_no_blow_lands_and_a_raised_head_takes_them() {
    let (mut w, b) = pond(vec3(0.0, 0.0, -3.6));
    let spot = vec3(0.0, 0.0, -6.0);
    let hp = w.enemies[b].hp;
    // 2단계의 뱀장어가 방금 여기서 머리를 내밀었다 — 다음 자리는 다른 물가라 치지 않고 잠긴 채 헤엄친다.
    w.enemies[b].roused = true;
    w.enemies[b].rose = Some(spot);
    w.lock = Some(b);
    let ev = swing_at(&mut w, b, spot, EState::Chase, 40);
    let en = &w.enemies[b];
    assert!(en.dived() && !en.active() && !en.lockable());
    assert_eq!(en.hp, hp, "the blade only cut water");
    assert!(!ev.iter().any(|e| matches!(e, Event::Hit { .. })));
    assert_eq!(w.lock, Some(b), "a lock already held stays on the ripples");
    assert!(w.enemies[b].fighting(), "under is still in the fight");
    // 머리를 내민 채(후딜)면 같은 평타가 든다.
    let ev = swing_at(&mut w, b, spot, EState::Recover { t: -1000.0 }, 40);
    assert!(w.enemies[b].active() && w.enemies[b].hp < hp);
    assert!(ev.iter().any(|e| matches!(e, Event::Hit { .. })));
}

/// 방랑자에게 가장 가까운 물가로 헤엄쳐(물결의 사건이 난다 — 자리를 알리는 것) 거기서 머리를 내밀어 문다. 물 밖으로는 나오지
/// 않는다(`watch`가 틱마다 본다).
#[test]
fn it_swims_to_the_shore_nearest_the_wanderer_and_bites_there() {
    let at = STAND;
    let (mut w, b) = pond(at);
    // 웅덩이의 먼 구석에서 시작한다.
    let far = vec3(2.0, 0.0, -11.0);
    w.enemies[b].pos = far;
    w.enemies[b].prev = far;
    let (moves, ev) = watch(&mut w, b, at, 4.0);
    let (atk, from, _) = moves[0];
    assert_eq!(atk, Atk::Slam, "the bite comes first");
    let g = w.ground.as_ref().unwrap();
    let want = berth(g, vec3(0.0, 0.0, -9.0), at, None).unwrap();
    assert!(from.distance(want) <= EEL_BERTH_NEAR + 0.1, "{from:?}");
    // 그 자리는 남쪽 물가의 바로 안쪽이다 — 몸이 잠길 만큼 깊고, 물가에서 멀지 않다.
    assert!(want.z > -7.4 && want.x.abs() < 1.0 && g.shore(want) >= EEL_BERTH_DEPTH);
    assert!(
        ev.iter()
            .any(|e| matches!(e, Event::Wade { foe: true, .. })),
        "ripples run ahead of it"
    );
    // 옆 물가(동쪽)에 서면 그쪽 가장 가까운 물 칸으로.
    let at = vec3(7.5, 0.0, -9.0);
    let (mut w, b) = pond(at);
    let (moves, _) = watch(&mut w, b, at, 4.0);
    let g = w.ground.as_ref().unwrap();
    let want = berth(g, vec3(0.0, 0.0, -9.0), at, None).unwrap();
    assert!(want.x > 3.0 && moves[0].1.distance(want) <= EEL_BERTH_NEAR + 0.1);
}

/// 물가에 선 방랑자에게: 물기(받아칠 수 있다) → 꼬리 쓸기(받아칠 수 없다) → 물 뿜기 셋(방랑자가 선 자리마다 원판 하나) → 다시 물기.
/// 이어 뿜는 둘은 차례에 세지 않는다.
#[test]
fn at_the_shore_it_bites_then_sweeps_then_spits_three() {
    let at = STAND;
    let (mut w, b) = pond(at);
    let (moves, _) = watch(&mut w, b, at, 16.0);
    let atks: Vec<Atk> = moves.iter().map(|m| m.0).collect();
    let mut want = vec![Atk::Slam, Atk::Smash];
    want.extend([Atk::Plant; EEL_SPITS as usize]);
    want.push(Atk::Slam);
    assert!(atks.len() >= want.len(), "{atks:?}");
    assert_eq!(&atks[..want.len()], &want[..]);
    // 원판 셋 가운데 뒤의 둘이 이어 뿜은 것이다.
    let chained: Vec<bool> = moves[2..5].iter().map(|m| m.2).collect();
    assert_eq!(chained, [false, true, true]);
}

/// 꼬리 쓸기는 받아칠 수 없고(둘레의 원판 — 물러난다) 물기는 받아칠 수 있다. 뿜는 원판은 방랑자가 선 자리에 놓인다.
#[test]
fn the_tail_cannot_be_parried_and_the_spit_lands_where_the_wanderer_stands() {
    let at = STAND;
    let (mut w, b) = pond(at);
    let t = Tuning::default();
    let (mut bit, mut swept, mut spat) = (false, false, false);
    for _ in 0..900 {
        w.player.pos = at;
        w.player.prev = at;
        w.step(&Actions::default(), &t);
        let en = &w.enemies[b];
        if !matches!(en.state, EState::Tele { .. }) {
            continue;
        }
        match en.atk {
            Atk::Slam => {
                assert!(en.parryable() && !en.sweeps());
                bit = true;
            }
            Atk::Smash => {
                assert!(!en.parryable() && en.sweeps());
                swept = true;
            }
            Atk::Plant => {
                let p = en.plant_at.unwrap();
                assert!(vec2(p.x - at.x, p.z - at.z).length() < 1e-3);
                assert!(!en.parryable());
                spat = true;
            }
            other => panic!("not one of its moves: {other:?}"),
        }
    }
    assert!(bit && swept && spat);
}

/// 받아친 물기: 머리가 물가에 얹혀 `EEL_BEACHED`초 동안 휘청인다(보통의 보스보다 길다) — 그동안 맞는다.
#[test]
fn a_parried_bite_beaches_its_head_for_a_long_while() {
    let at = STAND;
    let (mut w, b) = pond(at);
    let t = Tuning::default();
    // 물가로 와 물기를 예고할 때까지.
    for _ in 0..600 {
        w.step(&Actions::default(), &t);
        let en = &w.enemies[b];
        if en.atk == Atk::Slam && matches!(en.state, EState::Tele { .. }) {
            break;
        }
    }
    let en = &mut w.enemies[b];
    assert!(matches!(en.state, EState::Tele { .. }), "it came to bite");
    en.state = EState::Tele { t: en.tele_dur() };
    w.unhurt = false;
    w.player.state = PState::Parry { t: 0.0 };
    let mut parried = false;
    for _ in 0..30 {
        parried |= w
            .step(&Actions::default(), &t)
            .iter()
            .any(|e| matches!(e, Event::Parry { .. }));
        if parried {
            break;
        }
    }
    assert!(parried);
    let en = &w.enemies[b];
    let EState::Stagger { dur, .. } = en.state else {
        panic!("not staggered: {:?}", en.state);
    };
    assert_eq!(dur, EEL_BEACHED);
    assert!(
        dur > t[crate::tuning::P::ParryBossStagger],
        "longer than a boss's"
    );
    assert!(en.active(), "the beached head can be hit");
}

/// 물에 들어선 방랑자는 꼬리만 받는다 — 받아칠 틈(물기)은 물가에서만 온다.
#[test]
fn a_wanderer_standing_in_the_water_only_gets_the_tail() {
    let at = vec3(2.0, 0.0, -8.0);
    let (mut w, b) = pond(at);
    assert!(w.ground.as_ref().unwrap().wet(at));
    let (moves, _) = watch(&mut w, b, at, 10.0);
    assert!(moves.len() >= 3, "{moves:?}");
    assert!(moves.iter().all(|m| m.0 == Atk::Smash), "{moves:?}");
}

/// 무는 거리 밖(물가에서 물러선 방랑자)에는 원판 하나씩만 뿜고 다시 잠긴다 — 물가의 차례에는 세지 않는다. 뿜는 거리보다 멀면
/// 나오지 않는다(잠긴 채 가장 가까운 물가에서 기다린다). 터의 끈 밖으로 나가면 제자리로 돌아가 다시 잠겨 기다린다.
#[test]
fn back_from_the_shore_it_spits_once_and_far_off_it_does_not_come_out() {
    let at = vec3(0.0, 0.0, -0.9);
    let (mut w, b) = pond(at);
    let (moves, _) = watch(&mut w, b, at, 9.0);
    assert!(moves.len() >= 3, "{moves:?}");
    assert!(moves.iter().all(|m| m.0 == Atk::Plant && !m.2), "{moves:?}");
    assert_eq!(w.enemies[b].atk_count, 0, "lone spits are not counted");
    // 뿜는 거리 밖.
    let at = vec3(0.0, 0.0, 6.0);
    let (mut w, b) = pond(at);
    let (moves, _) = watch(&mut w, b, at, 5.0);
    assert!(moves.is_empty(), "{moves:?}");
    let en = &w.enemies[b];
    let want = berth(w.ground.as_ref().unwrap(), vec3(0.0, 0.0, -9.0), at, None).unwrap();
    assert!(en.dived() && en.pos.distance(want) <= EEL_BERTH_NEAR + 0.1);
    // 끈 밖(엎드린 자리에서 24 m 넘게).
    let at = vec3(10.5, 0.0, 13.2);
    let (mut w, b) = pond(at);
    w.enemies[b].hp -= 100;
    let (moves, _) = watch(&mut w, b, at, 12.0);
    let en = &w.enemies[b];
    assert!(moves.is_empty() && en.lying(), "{:?}", en.state);
    assert_eq!(en.hp, en.max_hp);
    assert!(en.pos.distance(vec3(0.0, 0.0, -9.0)) < 0.5 && en.rose.is_none());
}

/// 2단계: 머리를 내밀 때마다 앞서 내민 자리에서 `EEL_SHIFT` 넘게 떨어진 물가로 옮겨 나온다(같은 웅덩이의 다른 물가).
#[test]
fn roused_it_surfaces_at_another_shore_each_time() {
    let at = STAND;
    let (mut w, b) = pond(at);
    w.enemies[b].roused = true;
    let (moves, _) = watch(&mut w, b, at, 14.0);
    let risen: Vec<Vec3> = moves.iter().filter(|m| !m.2).map(|m| m.1).collect();
    assert!(risen.len() >= 4, "{moves:?}");
    for pair in risen.windows(2) {
        assert!(
            pair[0].distance(pair[1]) >= EEL_SHIFT - 2.0 * EEL_BERTH_NEAR,
            "{pair:?}"
        );
    }
    // 1단계는 옮기지 않는다(같은 물가에서 다시).
    let (mut w, b) = pond(at);
    let (moves, _) = watch(&mut w, b, at, 8.0);
    let risen: Vec<Vec3> = moves.iter().filter(|m| !m.2).map(|m| m.1).collect();
    assert!(
        risen.windows(2).all(|p| p[0].distance(p[1]) < 1.0),
        "{risen:?}"
    );
}

/// 머리를 내밀 자리의 셈: 제 웅덩이(엎드린 자리 둘레)의 보이는 물 가운데 방랑자에게 가장 가까운 깊은 자리(0354). 비킬 자리가
/// 있으면 거기서 떨어진 데만 — 웅덩이가 작아 그런 데가 없으면 가리지 않는다. 물이 없으면 없다.
#[test]
fn the_berth_is_the_deep_water_of_its_own_pool_nearest_the_wanderer() {
    let (w, _) = pond(Vec3::ZERO);
    let g = w.ground.as_ref().unwrap();
    let pool = vec3(0.0, 0.0, -9.0);
    let p = vec3(0.0, 0.0, -3.0);
    let near = berth(g, pool, p, None).unwrap();
    // 남쪽 물가의 바로 안쪽: 몸이 잠길 만큼 깊되(물가에서 `EEL_BERTH_DEPTH`) 한 걸음 더 다가서면 얕다.
    assert!(near.z > -7.4 && near.x.abs() < 1.0 && g.shore(near) >= EEL_BERTH_DEPTH);
    let closer = near + (p - near).normalize() * EEL_BERTH_STEP;
    assert!(
        g.shore(closer) < EEL_BERTH_DEPTH,
        "it crept as near as the depth lets it"
    );
    // 물 칸이어도 물가 밖(모서리의 굽이 · 둑)에서는 나오지 않는다.
    let corner = berth(g, pool, vec3(8.0, 0.0, -2.0), None).unwrap();
    assert!(g.shore(corner) >= EEL_BERTH_DEPTH && !g.wet(vec3(4.0, 0.0, -6.0)));
    let other = berth(g, pool, p, Some(near)).unwrap();
    assert!(g.wet(other) && other.distance(near) >= EEL_SHIFT);
    // 다른 웅덩이(멀리 떨어진 물)는 제 물이 아니다.
    assert_eq!(berth(g, vec3(60.0, 0.0, 60.0), p, None), None);
    // 한 칸짜리 물: 비킬 칸이 없으면 그 칸.
    let mut one = Ground::new(3, 3, 2.0, vec![crate::ground::Cell::Flat(0.0); 9]);
    one.wet[4] = true;
    let only = berth(&one, Vec3::ZERO, p, Some(Vec3::ZERO)).unwrap();
    assert!(only.length() < 1e-3);
    one.wet[4] = false;
    assert_eq!(berth(&one, Vec3::ZERO, p, None), None);
}

/// 밀리지 않는다(물속의 큰 몸): 타가 주는 밀침이 쌓이지 않는다.
#[test]
fn it_is_not_knocked_about() {
    let (mut w, b) = pond(vec3(0.0, 0.0, -3.6));
    let spot = vec3(0.0, 0.0, -6.0);
    let ev = swing_at(&mut w, b, spot, EState::Recover { t: -1000.0 }, 40);
    assert!(ev.iter().any(|e| matches!(e, Event::Hit { .. })));
    assert_eq!(w.enemies[b].knock, Vec3::ZERO);
}

/// 가던 물가에 못 닿으면(벽에 붙은 물 칸 — 몸이 들어가지 못한다) 멈춘 자리에서 머리를 내민다: 잠긴 채 영영 못 나오지 않는다.
#[test]
fn a_blocked_swim_surfaces_where_it_stops() {
    // 웅덩이를 마당의 북쪽 끝줄(벽 밑 — 몸이 못 닿는다)까지 늘리고 방랑자를 거기 세운다.
    let at = vec3(0.0, 0.0, -18.4);
    let (mut w, b) = pond(at);
    let g = w.ground.as_mut().unwrap();
    for z in 0..3 {
        for x in 7..12 {
            g.wet[z * g.w + x] = true;
        }
    }
    let (moves, _) = watch(&mut w, b, at, 5.0);
    assert!(!moves.is_empty(), "it rose where it stopped");
    let from = moves[0].1;
    assert!(
        from.distance(vec3(0.0, 0.0, -18.0)) > 0.5,
        "short of the cell: {from:?}"
    );
}
