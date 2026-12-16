//! 다시 맺힌 매듭(0388 7절 — 빈 자리의 문지기): 빈 돌자리는 맞지 않고 잡히지 않는다 — 둘레의 매듭 셋이 저마다 적이고 체력 띠는
//! 셋의 합이다. 매듭은 차례로 실을 당긴다(길 예고 → 팽팽해진 줄 위를 친다, 구르면 피한다) — 당길 때마다 울타리가 조여 오고, 매듭이
//! 끊기면 풀린다. 첫 매듭이 끊기면 2단계: 남은 매듭이 함께 당기고 빈 자리에서 고리가 퍼진다. 셋이 다 끊기면 쓰러짐이 아니라 풀림.
use super::*;
use crate::enemy::{Atk, Blow};
use crate::tuning::{
    KNOT_FENCE_FULL, KNOT_FENCE_MIN, KNOT_FENCE_SPEED, KNOT_FIRST_PULL, KNOT_HP, KNOT_HUG_R,
    KNOT_LASH_R, KNOT_PULL_GAP, KNOT_PULL_TELE, KNOT_REEL, KNOT_SPREAD, KNOT_STRANDS, KNOT_TIGHTEN,
    PLAYER_RADIUS, TICK_DT,
};
use crate::world::knot::Pull;

fn ticks(secs: f32) -> usize {
    (secs / TICK_DT).ceil() as usize
}

/// 빈 자리가 `seat`에 깨어 있는(쫓는 중) 마당 — 매듭 셋은 `spawn`이 둘레에 세운다. 방랑자는 원점.
fn knot_world(seat: Vec3) -> (World, usize) {
    let mut w = World::new("test", 60.0);
    w.view_yaw = Some(0.0);
    let s = w.spawn(Kind::Knot, seat);
    w.enemies[s].state = EState::Chase;
    w.player.pos = Vec3::ZERO;
    w.player.prev = w.player.pos;
    (w, s)
}

fn strand(w: &World, k: u8) -> usize {
    w.knot_strand(k).expect("the knot stands")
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

fn flat(a: Vec3, b: Vec3) -> f32 {
    vec3(a.x - b.x, 0.0, a.z - b.z).length()
}

/// 빈 자리 바로 뒤에 매듭 셋 — 빈 자리에서 `KNOT_SPREAD`, 120°마다, 첫째가 북쪽(-z). 매듭은 저마다 `KNOT_HP`이고 체력 띠(빈 자리)는
/// 셋의 합. 빈 자리는 락온되지 않고 매듭은 된다.
#[test]
fn three_knots_stand_round_the_empty_seat_and_the_bar_is_their_sum() {
    let t = Tuning::default();
    let (mut w, s) = knot_world(vec3(0.0, 0.0, -20.0));
    assert_eq!(w.enemies.len(), 1 + KNOT_STRANDS);
    let seat = w.enemies[s].pos;
    for k in 0..KNOT_STRANDS as u8 {
        let i = strand(&w, k);
        assert_eq!(i, s + 1 + k as usize, "right behind the seat");
        let e = &w.enemies[i];
        assert!((flat(e.pos, seat) - KNOT_SPREAD).abs() < 1e-3);
        assert_eq!((e.hp, e.max_hp), (KNOT_HP, KNOT_HP));
        assert!(e.boss && e.fixed() && !e.palm() && !e.seat());
    }
    assert!(
        w.enemies[strand(&w, 0)].pos.z < seat.z - KNOT_SPREAD + 1e-3,
        "the first is north"
    );
    w.step(&Actions::default(), &t);
    let b = &w.enemies[s];
    assert_eq!(
        (b.hp, b.max_hp),
        (KNOT_HP * KNOT_STRANDS as i32, KNOT_HP * KNOT_STRANDS as i32)
    );
    assert!(b.seat() && b.palm() && !b.lockable());
    assert!((0..KNOT_STRANDS as u8).all(|k| w.enemies[strand(&w, k)].lockable()));
}

/// 빈 자리는 어떤 타도 튕긴다 — 체력 띠는 그대로(`Deflect`).
#[test]
fn the_empty_seat_takes_no_blow() {
    let t = Tuning::default();
    let (mut w, s) = knot_world(vec3(0.0, 0.0, -1.6));
    let full = w.enemies[s].max_hp;
    let ev = swing(&mut w, &t, 30);
    assert!(
        count(&ev, |e| matches!(e, Event::Deflect { .. })) > 0,
        "the stone rings"
    );
    assert!(!ev.iter().any(|e| matches!(e, Event::Hit { .. })));
    assert_eq!(w.enemies[s].hp, full);
    assert_eq!(w.enemies[s].stance.poise, 0.0);
}

/// 매듭 하나를 치면 그 매듭만 깎이고, 체력 띠는 남은 셋의 합으로 준다.
#[test]
fn striking_a_knot_wears_it_and_the_bar_follows() {
    let t = Tuning::default();
    // 첫째 매듭이 방랑자 바로 앞(-z 1.5 m).
    let (mut w, s) = knot_world(vec3(0.0, 0.0, KNOT_SPREAD - 1.5));
    let k0 = strand(&w, 0);
    let ev = swing(&mut w, &t, 30);
    assert!(count(&ev, |e| matches!(e, Event::Hit { .. })) > 0);
    let worn = KNOT_HP - w.enemies[k0].hp;
    assert!(worn > 0);
    assert_eq!(w.enemies[s].hp, KNOT_HP * KNOT_STRANDS as i32 - worn);
    assert!((1..KNOT_STRANDS as u8).all(|k| w.enemies[strand(&w, k)].hp == KNOT_HP));
}

/// 1단계의 당김: 시계가 차면 첫째 매듭이 예고하고(`RootTell`) 그 매듭의 두 줄이 `KNOT_PULL_TELE` 뒤 한꺼번에 팽팽해진다 — 줄 위의
/// 방랑자는 그때 한 대(예고 동안은 아니다), 울타리는 `KNOT_TIGHTEN` 조인다. 다음은 둘째 매듭.
#[test]
fn a_pull_tells_its_two_lines_then_snaps_them_once() {
    let t = Tuning::default();
    let (mut w, _) = knot_world(Vec3::ZERO);
    let (a, b) = (w.enemies[strand(&w, 0)].pos, w.enemies[strand(&w, 1)].pos);
    // 매듭 0 – 1 줄의 가운데(양끝에서 휘두름이 닿는 거리 밖).
    w.player.pos = (a + b) * 0.5;
    w.player.prev = w.player.pos;
    assert!(flat(w.player.pos, a) > KNOT_LASH_R);
    let hp = w.player.hp;
    let mut told = Vec::new();
    let mut lines = 0;
    let mut hurt_at = None;
    for i in 0..ticks(KNOT_FIRST_PULL + KNOT_PULL_TELE + 0.5) {
        let ev = w.step(&Actions::default(), &t);
        for e in &ev {
            match e {
                Event::RootTell { at } => told.push((i, *at)),
                Event::EnemyStrike {
                    blow: Blow::Line { .. },
                    boss: true,
                    ..
                } => lines += 1,
                _ => {}
            }
        }
        if w.player.hp < hp && hurt_at.is_none() {
            hurt_at = Some(i);
        }
        if !w.knot.pulls.is_empty() {
            assert_eq!(w.player.hp, hp, "no harm while it tells");
            assert_eq!(w.knot.pulls[0].from, 0);
        }
    }
    assert_eq!(told.len(), 1, "{told:?}");
    assert!(flat(told[0].1, a) < 1e-3, "the first knot pulls first");
    assert_eq!(lines, 2, "its two lines snap");
    let snap = hurt_at.expect("the line strikes what stands on it");
    let late = snap - told[0].0;
    assert!(late.abs_diff(ticks(KNOT_PULL_TELE)) <= 1, "{late}");
    assert_eq!(w.player.hp, hp - w.enemies[0].blow(), "once");
    assert!((w.knot.goal - (KNOT_FENCE_FULL - KNOT_TIGHTEN)).abs() < 1e-4);
    // 다음 당김은 둘째 매듭.
    let c = w.enemies[strand(&w, 1)].pos;
    let mut next = None;
    for _ in 0..ticks(KNOT_PULL_GAP + 0.5) {
        for e in w.step(&Actions::default(), &t) {
            if let Event::RootTell { at } = e {
                next = Some(at);
            }
        }
    }
    assert!(flat(next.expect("next pull"), c) < 1e-3);
}

/// 줄 밖의 방랑자는 다치지 않고, 팽팽해지는 순간 구르는 중이면(무적) 줄 위여도 다치지 않는다.
#[test]
fn off_the_lines_or_rolling_the_snap_misses() {
    let t = Tuning::default();
    let (mut w, _) = knot_world(Vec3::ZERO);
    let (a, b) = (w.enemies[strand(&w, 0)].pos, w.enemies[strand(&w, 1)].pos);
    // 줄 밖: 빈 자리 곁(삼각 안쪽 — 어느 줄에서도 멀다, 매듭의 휘두름 밖).
    w.player.pos = vec3(0.0, 0.0, 0.3);
    w.player.prev = w.player.pos;
    let hp = w.player.hp;
    for _ in 0..ticks(KNOT_FIRST_PULL + KNOT_PULL_TELE + 0.3) {
        // 빈 자리에 붙어 선 것의 고리(Stage 7 QA 5단계 ⑤)는 따로 본다 — 여기서는 줄만.
        w.knot.hug = 0.0;
        w.step(&Actions::default(), &t);
    }
    assert_eq!(w.player.hp, hp, "off the lines");
    // 줄 위에서 구른다: 다음 당김(매듭 1 — 줄 1–0 · 1–2)이 팽팽해지기 조금 앞.
    w.player.pos = (a + b) * 0.5;
    w.player.prev = w.player.pos;
    let mut rolled = false;
    for _ in 0..ticks(KNOT_PULL_GAP + KNOT_PULL_TELE + 0.3) {
        let near = w
            .knot
            .pulls
            .first()
            .is_some_and(|p| p.t > KNOT_PULL_TELE - 0.1);
        let a = Actions {
            dodge: near && !rolled,
            ..Default::default()
        };
        rolled |= near;
        w.step(&a, &t);
    }
    assert!(rolled);
    assert_eq!(w.player.hp, hp, "the roll slips the line");
}

/// 울타리: 당길 때마다 `KNOT_TIGHTEN`씩 조여 와 가장 좁게 `KNOT_FENCE_MIN` — 그 밖의 방랑자는 안쪽으로 밀린다. 매듭이 하나 끊기면
/// 처음 넓이로 풀린다.
#[test]
fn the_fence_tightens_with_each_pull_and_a_cut_loosens_it() {
    let t = Tuning::default();
    let (mut w, _) = knot_world(Vec3::ZERO);
    // 울타리 끝에 선다(동쪽 — 줄에서 멀다).
    w.player.pos = vec3(KNOT_FENCE_FULL - 0.5, 0.0, 0.0);
    w.player.prev = w.player.pos;
    w.unhurt = true;
    let (mut least, mut touched) = (f32::MAX, 0);
    for _ in 0..ticks(KNOT_FIRST_PULL + (KNOT_PULL_TELE + KNOT_PULL_GAP) * 6.0) {
        let ev = w.step(&Actions::default(), &t);
        // Stage 7 QA 7: 밀기 시작한 순간 닿은 자리(울타리 위)를 알린다 — 닿아 있는 동안은 한 번.
        for e in &ev {
            if let Event::FenceTouch { at } = e {
                touched += 1;
                assert!((flat(*at, Vec3::ZERO) - w.knot.fence).abs() < 0.05);
            }
        }
        let d = flat(w.player.pos, Vec3::ZERO);
        assert!(d <= w.knot.fence - PLAYER_RADIUS + 1e-3, "held inside");
        least = least.min(w.knot.fence);
    }
    assert!(
        (w.knot.goal - KNOT_FENCE_MIN).abs() < 1e-4,
        "{}",
        w.knot.goal
    );
    assert!((least - KNOT_FENCE_MIN).abs() < 0.1, "{least}");
    assert!(flat(w.player.pos, Vec3::ZERO) < KNOT_FENCE_MIN, "pushed in");
    assert_eq!(touched, 1, "one touch while it keeps pushing");
    // 매듭 하나를 끊는다 → 처음 넓이로.
    let k2 = strand(&w, 2);
    w.enemies[k2].hp = 0;
    w.enemies[k2].state = EState::Dead;
    let ev = w.step(&Actions::default(), &t);
    assert_eq!(count(&ev, |e| matches!(e, Event::KnotCut { .. })), 1);
    assert_eq!(w.knot.goal, KNOT_FENCE_FULL);
    assert!(w.knot.pulls.is_empty(), "the pulls stop");
    let from = w.knot.fence;
    for _ in 0..ticks(2.0) {
        w.step(&Actions::default(), &t);
    }
    assert!(
        w.knot.fence > from + KNOT_FENCE_SPEED * 1.9,
        "{from} -> {}",
        w.knot.fence
    );
}

/// 곁(`KNOT_LASH_R`)에 온 방랑자를 매듭이 부채꼴로 휘감아 쓴다(받아친다). 받아치면 그 매듭이 `KNOT_REEL` 휘청인다.
#[test]
fn a_knot_lashes_what_comes_close_and_a_parry_reels_it() {
    let t = Tuning::default();
    let (mut w, _) = knot_world(vec3(0.0, 0.0, KNOT_SPREAD - 2.5));
    let k0 = strand(&w, 0);
    let mut lashed = false;
    for _ in 0..ticks(0.5) {
        w.step(&Actions::default(), &t);
        let e = &w.enemies[k0];
        if e.atk == Atk::Slam && matches!(e.state, EState::Tele { .. }) {
            lashed = true;
            assert!(e.parryable());
        }
    }
    assert!(lashed, "the knot lashes");
    // 받아친다.
    let e = &mut w.enemies[k0];
    e.facing = 0.0;
    e.atk = Atk::Slam;
    e.state = EState::Tele { t: e.tele_dur() };
    let mut ev = w.step(
        &Actions {
            parry: true,
            ..Default::default()
        },
        &t,
    );
    for _ in 0..30 {
        if ev.iter().any(|e| matches!(e, Event::Parry { .. })) {
            break;
        }
        ev = w.step(&Actions::default(), &t);
    }
    assert!(ev.iter().any(|e| matches!(e, Event::Parry { .. })));
    assert!(matches!(
        w.enemies[k0].state,
        EState::Stagger { dur, .. } if (dur - KNOT_REEL).abs() < 1e-4
    ));
    assert!(
        flat(w.enemies[k0].prev, w.enemies[k0].anchor) < 1e-3,
        "never moves"
    );
}

/// 끊긴 매듭은 쓰러짐이 아니다: `KnotCut` 하나 — `EnemyDown` · 잔불 · 쓰러뜨린 수는 없다. 첫 끊김에 2단계(빈 자리와 남은 매듭이
/// 무릎 꿇었다 일어선다 — 체력 반이 아니다).
#[test]
fn the_first_cut_unties_a_knot_and_rouses_the_rest() {
    let t = Tuning::default();
    let (mut w, s) = knot_world(vec3(0.0, 0.0, KNOT_SPREAD - 1.5));
    let k0 = strand(&w, 0);
    // 반 아래로 깎여도 끊긴 매듭이 없으면 1단계 그대로.
    for k in 1..KNOT_STRANDS as u8 {
        let i = strand(&w, k);
        w.enemies[i].hp = 1;
    }
    w.step(&Actions::default(), &t);
    assert!(w.enemies[s].hp * 2 < w.enemies[s].max_hp);
    assert!(!w.enemies[s].roused, "half health alone does not rouse it");
    w.enemies[k0].hp = 1;
    let kills = w.kills;
    let ev = swing(&mut w, &t, 30);
    assert_eq!(count(&ev, |e| matches!(e, Event::KnotCut { .. })), 1);
    assert!(
        !ev.iter().any(|e| matches!(e, Event::EnemyDown { .. })),
        "not felled"
    );
    assert_eq!(w.kills, kills, "not counted as a kill");
    assert!(w.fallen().is_empty(), "no embers");
    assert!(!w.enemies[k0].alive() && w.knot.cut[0]);
    assert!(w.enemies[s].roused && matches!(w.enemies[s].state, EState::Rise { .. }));
    for k in 1..KNOT_STRANDS as u8 {
        let e = &w.enemies[strand(&w, k)];
        assert!(e.roused && matches!(e.state, EState::Rise { .. }));
    }
    assert!(w.lock != Some(k0));
}

/// 2단계: 남은 매듭이 같은 틱에 함께 당기고, 그때 빈 자리가 바닥을 눌러 고리를 올린다(`Atk::Wave` — 받지 못한다, 넘는다). 고리는
/// 줄이 팽팽해지는 때와 같이 터진다.
#[test]
fn the_roused_knots_pull_together_and_the_empty_seat_rings() {
    let t = Tuning::default();
    let (mut w, s) = knot_world(Vec3::ZERO);
    w.player.pos = vec3(0.0, 0.0, 12.0);
    w.player.prev = w.player.pos;
    w.step(&Actions::default(), &t);
    let k0 = strand(&w, 0);
    w.enemies[k0].hp = 0;
    w.enemies[k0].state = EState::Dead;
    w.step(&Actions::default(), &t);
    assert!(w.enemies[s].roused);
    let mut together = false;
    let mut pressed = false;
    let mut ring = false;
    let mut lines = 0;
    for _ in 0..ticks(8.0) {
        let ev = w.step(&Actions::default(), &t);
        lines += count(&ev, |e| {
            matches!(
                e,
                Event::EnemyStrike {
                    blow: Blow::Line { .. },
                    ..
                }
            )
        });
        let p: Vec<u8> = w.knot.pulls.iter().map(|p: &Pull| p.from).collect();
        if p == [1, 2] {
            together = true;
        }
        assert!(!p.contains(&0), "a cut knot never pulls");
        let b = &w.enemies[s];
        if b.atk == Atk::Wave && matches!(b.state, EState::Tele { .. }) {
            pressed = true;
            assert!(!b.parryable());
        }
        ring |= !b.wave_fronts().is_empty();
    }
    assert!(together && pressed && ring, "{together} {pressed} {ring}");
    assert!(lines >= 1, "the one line left between them");
}

/// 셋이 다 끊기면 빈 자리의 실이 풀린다: 살아 있지 않으니 문지기를 이긴 것(쓰러뜨린 수 하나)이지만 사건은 쓰러짐이 아니라 풀림
/// (`Unravel` — 흘러갈 곳 = 마른 뿌리, 없으면 북동쪽). 그 뒤로는 아무것도 당기지 않는다.
#[test]
fn the_last_cut_unravels_the_seat_beaten_not_felled() {
    let t = Tuning::default();
    let (mut w, s) = knot_world(vec3(0.0, 0.0, KNOT_SPREAD - 1.5));
    let root = vec3(30.0, 0.0, -8.0);
    w.knot.drift = Some(root);
    w.step(&Actions::default(), &t);
    for k in 1..KNOT_STRANDS as u8 {
        let i = strand(&w, k);
        w.enemies[i].hp = 0;
        w.enemies[i].state = EState::Dead;
    }
    w.step(&Actions::default(), &t);
    let k0 = strand(&w, 0);
    w.enemies[k0].hp = 1;
    w.enemies[k0].state = EState::Chase;
    let kills = w.kills;
    let ev = swing(&mut w, &t, 30);
    let to: Vec<Vec3> = ev
        .iter()
        .filter_map(|e| match e {
            Event::Unravel { to, .. } => Some(*to),
            _ => None,
        })
        .collect();
    assert_eq!(to, vec![root]);
    assert!(!ev.iter().any(|e| matches!(e, Event::EnemyDown { .. })));
    assert!(!w.enemies[s].alive() && w.enemies[s].hp == 0);
    assert_eq!(w.kills, kills + 1, "counted as beaten");
    for _ in 0..ticks(6.0) {
        let ev = w.step(&Actions::default(), &t);
        assert!(w.knot.pulls.is_empty());
        assert!(!ev.iter().any(|e| matches!(e, Event::Unravel { .. })));
    }
    // 흘러갈 곳이 없으면 빈 자리의 북동쪽(+x · -z).
    let d = World::new("test", 60.0).knot.drift_to(Vec3::ZERO);
    assert!(d.x > 0.0 && d.z < 0.0);
}

/// 빈 자리가 잠들면(처음 · 돌아가 잠든 뒤 · 다시 선 빈 자리) 매듭은 새것으로 같이 잠들고, 줄은 당기지 않고 울타리는 서지 않는다.
#[test]
fn a_sleeping_seat_keeps_fresh_knots_and_quiet_lines() {
    let t = Tuning::default();
    let (mut w, s) = knot_world(Vec3::ZERO);
    w.step(&Actions::default(), &t);
    let k1 = strand(&w, 1);
    w.enemies[k1].hp = 10;
    let k2 = strand(&w, 2);
    w.enemies[k2].hp = 0;
    w.enemies[k2].state = EState::Dead;
    w.step(&Actions::default(), &t);
    assert!(w.enemies[s].roused);
    w.enemies[s] = Enemy::new(Kind::Knot, Vec3::ZERO);
    w.enemies[s].state = EState::Dormant;
    w.enemies[s].waking = true;
    for _ in 0..ticks(6.0) {
        w.step(&Actions::default(), &t);
        assert!(w.knot.pulls.is_empty() && w.knot.fence == 0.0);
    }
    for k in 0..KNOT_STRANDS as u8 {
        let e = &w.enemies[strand(&w, k)];
        assert_eq!(e.state, EState::Dormant);
        assert_eq!(e.hp, KNOT_HP);
        assert!(
            !e.roused && e.waking && e.lockable(),
            "waking with the seat"
        );
    }
    assert!(!w.knot.cut.iter().any(|c| *c));
    assert_eq!(w.enemies[s].hp, w.enemies[s].max_hp);
}

/// Stage 7 QA 6: 매듭 밖은 숨을 곳이 아니다 — 울타리가 가장 좁게 `KNOT_FENCE_MIN`(매듭까지의 `KNOT_SPREAD`보다 안쪽)까지 조여
/// 방랑자를 매듭 사이 줄 · 곁의 휘두름 안으로 민다. 매듭 밖(빈 자리에서 7.4 m)에 가만히 선 방랑자는 매듭 안(2.5 m)에 선 것만큼
/// 맞는다(여섯 방위의 합 — 1단계 60초씩, 방랑자는 쓰러지지 않게).
#[test]
fn standing_outside_the_knots_is_no_safer_than_inside() {
    let t = Tuning::default();
    let hits_at = |r: f32, deg: f32| {
        let (mut w, _) = knot_world(Vec3::ZERO);
        let (s, c) = deg.to_radians().sin_cos_d();
        w.player.pos = vec3(s, 0.0, c) * r;
        w.player.prev = w.player.pos;
        let mut n = 0;
        for _ in 0..ticks(60.0) {
            w.player.hp = w.player.max_hp;
            w.step(&Actions::default(), &t);
            if w.player.hp < w.player.max_hp {
                n += 1;
            }
        }
        n
    };
    let bearings = [0.0, 60.0, 120.0, 180.0, 240.0, 300.0];
    let outside: Vec<i32> = bearings.iter().map(|&d| hits_at(7.4, d)).collect();
    let inside: Vec<i32> = bearings.iter().map(|&d| hits_at(2.5, d)).collect();
    let (o, i): (i32, i32) = (outside.iter().sum(), inside.iter().sum());
    assert!(
        o * 2 >= i && outside.iter().all(|&n| n >= 3),
        "outside {outside:?} = {o}, inside {inside:?} = {i}"
    );
}

/// Stage 7 QA 5단계 ⑤: 빈 자리에 붙어 선 자리는 1단계에도 쉼터가 아니다 — 줄 · 휘두름은 닿지 않지만 곁(`KNOT_HUG_R`)에
/// `KNOT_HUG_WAIT`초 머물면 빈 자리가 고리(`Atk::Wave` — 넘는다)를 올린다. 열두 방위에서 몸에 붙어 60초 가만히 선 방랑자는
/// 방위마다 여러 번 맞는다(고치기 전에는 모두 0). 곁을 떠나 있으면(매듭 안 2.5 m) 1단계의 고리는 없다.
#[test]
fn hugging_the_empty_seat_is_no_rest_in_the_first_phase() {
    let t = Tuning::default();
    let run = |r: f32, deg: f32| {
        let (mut w, s) = knot_world(Vec3::ZERO);
        let (sn, c) = deg.to_radians().sin_cos_d();
        let at = vec3(sn, 0.0, c) * r;
        let (mut hits, mut rings) = (0, 0);
        for _ in 0..ticks(60.0) {
            // 그 자리에 선다(맞아 밀려도 돌아온다).
            w.player.pos = at;
            w.player.prev = at;
            w.player.hp = w.player.max_hp;
            let was = matches!(w.enemies[s].state, EState::Tele { .. });
            w.step(&Actions::default(), &t);
            assert!(!w.enemies[s].roused, "still the first phase");
            if w.player.hp < w.player.max_hp {
                hits += 1;
            }
            let b = &w.enemies[s];
            if !was && b.atk == Atk::Wave && matches!(b.state, EState::Tele { .. }) {
                rings += 1;
            }
        }
        (hits, rings)
    };
    let hug = Enemy::new(Kind::Knot, Vec3::ZERO).radius + PLAYER_RADIUS + 0.05;
    assert!(hug < KNOT_HUG_R);
    let mut seen = Vec::new();
    for k in 0..12 {
        let (hits, rings) = run(hug, k as f32 * 30.0);
        seen.push(hits);
        assert!(rings >= 3, "bearing {}: {rings} rings", k * 30);
    }
    assert!(seen.iter().all(|&n| n >= 3), "hits per bearing {seen:?}");
    let (_, rings) = run(2.5, 90.0);
    assert_eq!(rings, 0, "away from the seat, no first-phase ring");
}
