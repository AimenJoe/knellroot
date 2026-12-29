use super::*;
use crate::det::Det;
use crate::input::Actions;
use crate::tuning::Tuning;
use crate::tuning::{FLASK_CHARGES, PLAYER_HP};

mod memory;

/// 0149(사장 "보스가 깨어나기 전에 타겟팅이 안 돼서 엉뚱한 적에게 락온"): 깨어나는 2초 동안에도 락온은 보스를 잡는다 —
/// 더 가까이 깬 잡몹이 있어도. 아직 깨어나기 시작하지 않은 잠든 보스는 잡히지 않고(싸울 것이 아니다), 다 깨면 깃발은 내려간다.
#[test]
fn lock_on_takes_the_boss_while_it_is_still_waking() {
    let t = Tuning::default();
    // 문이 지름길이라 처음부터 문 앞 단계인 작업층(0208) — 장치를 당기지 않아도 문지기가 깬다.
    let (mut run, mut w) = StageRun::start(STAGES[3]);
    let b = run.boss.unwrap();
    let home = run.level.marks_of('W').next().expect("boss mark");
    let lock = Actions {
        lock: true,
        ..Default::default()
    };
    // 깨어나기 전: 곁에 서도 잠든 보스는 락온 후보가 아니다.
    assert!(!w.enemies[b].lockable());
    // 성소에 들어선다 → 깨어나기 시작.
    w.player.pos = home + vec3(0.0, 0.0, 4.0);
    w.player.prev = w.player.pos;
    run.tick(&mut w, 1.0 / 60.0);
    assert!(matches!(run.phase, Phase::Waking(_)), "{:?}", run.phase);
    assert!(w.enemies[b].waking && w.enemies[b].lockable() && !w.enemies[b].active());
    assert!(w.lock_candidate(), "the touch lock button shows too");
    // 더 가까운 깬 잡몹 하나(방랑자 옆 2m) — 그래도 보스가 잡힌다.
    let mob = w.spawn(
        crate::species::Kind::Husk,
        w.player.pos + vec3(2.0, 0.0, 0.0),
    );
    w.enemies[mob].state = EState::Chase;
    w.player.facing = (home - w.player.pos).x.atan2_d((home - w.player.pos).z);
    w.step(&lock, &t);
    assert_eq!(w.lock, Some(b), "locked {:?}, boss is {b}", w.lock);
    // 다 깨면 깃발이 내려가고 락온은 그대로다.
    for _ in 0..((WAKE_TIME * 60.0) as usize + 2) {
        w.player.hp = PLAYER_HP;
        w.step(&Actions::default(), &t);
        run.tick(&mut w, 1.0 / 60.0);
    }
    assert_eq!(run.phase, Phase::Duel);
    assert!(!w.enemies[b].waking && w.enemies[b].active());
    assert_eq!(w.lock, Some(b));
}

/// 0347: 작업층에 세운 광차 탄 것은 모두 수레에 탄다 — 배수장 둘레의 남쪽 레일에 하나(0380부터 북쪽 레일은 빈 수레 — 굴의 적을
/// 치는 연장), 운반 회랑의 수레와 문지기 터의 수레도 비어 있다. 수레를 뒤집어 내려도 화로에서 쉬면(마당이 다시 선다) 수레가
/// 다시 서고 다시 탄다.
#[test]
fn every_cartrider_in_the_workings_rides_a_ring_cart_and_rides_again_after_a_rest() {
    let t = Tuning::default();
    let (mut run, mut w) = StageRun::start(STAGES[3]);
    let riding = |w: &World| -> Vec<usize> {
        let riders: Vec<usize> = (0..w.enemies.len())
            .filter(|&i| w.enemies[i].kind == Kind::Cartrider)
            .collect();
        assert_eq!(riders.len(), 1);
        for &i in &riders {
            let en = &w.enemies[i];
            assert!(en.riding && en.home.is_none(), "{i} rides");
            let k = w
                .carts
                .iter()
                .position(|c| c.rider == Some(i))
                .expect("a cart");
            let c = &w.carts[k];
            assert!(!c.boss && !c.tipped());
            // 둘레의 레일은 동서로 놓였다(운반 회랑의 것은 남북).
            assert!((c.a.x - c.b.x).abs() > (c.a.z - c.b.z).abs(), "a ring rail");
            assert_eq!(en.pos, c.pos());
        }
        assert_eq!(w.carts.iter().filter(|c| c.rider.is_some()).count(), 1);
        // 탄 것은 남쪽 줄에(둘레의 레일 중 z가 큰 쪽), 북쪽 줄의 수레는 비어 있다.
        let ring: Vec<&crate::world::cart::Cart> = w
            .carts
            .iter()
            .filter(|c| !c.boss && (c.a.x - c.b.x).abs() > (c.a.z - c.b.z).abs())
            .collect();
        assert_eq!(ring.len(), 2, "two ring rails");
        let (north, south) = if ring[0].a.z < ring[1].a.z {
            (ring[0], ring[1])
        } else {
            (ring[1], ring[0])
        };
        assert!(north.rider.is_none() && south.rider.is_some());
        riders
    };
    let riders = riding(&w);
    // 하나를 휘청이게 해 수레를 뒤집는다.
    let i = riders[0];
    w.enemies[i].state = EState::Stagger { t: 0.0, dur: 1.0 };
    w.step(&Actions::default(), &t);
    assert!(!w.enemies[i].riding);
    assert_eq!(w.carts.iter().filter(|c| c.tipped()).count(), 1);
    // 쉬면 다시 선다.
    run.populate(&mut w);
    riding(&w);
}

/// 0380(갱도의 "전"): 배수장 둘레 북쪽 레일 너머의 굴에 적이 몰려 있다 — 화로에서 떨어져 있고(쉬는 자리는 조용하다), 레일을
/// 건너야 둘레 회랑에 닿는다. 비킬 자리(레일 바로 남쪽 한 칸)에 서서 받으면 레일을 건너는 굴의 적을 빈 수레가 여럿 한꺼번에 친다.
#[test]
fn the_den_beyond_the_north_ring_rail_is_cleared_by_the_cart() {
    let t = Tuning::default();
    let (mut run, mut w) = StageRun::start(STAGES[3]);
    w.unhurt = true;
    run.intro = 0.0;
    // 둘레의 북쪽 레일 = 동서로 놓인 빈 수레 중 가장 북쪽(z가 작은) 것.
    let k = (0..w.carts.len())
        .filter(|&k| {
            let c = &w.carts[k];
            !c.boss && (c.a.x - c.b.x).abs() > (c.a.z - c.b.z).abs()
        })
        .min_by(|&i, &j| w.carts[i].a.z.total_cmp(&w.carts[j].a.z))
        .expect("the north ring rail");
    assert!(w.carts[k].rider.is_none(), "the north ring cart runs empty");
    let (rz, x0, x1) = {
        let c = &w.carts[k];
        (c.a.z, c.a.x.min(c.b.x), c.a.x.max(c.b.x))
    };
    // 굴의 적: 레일 북쪽 2~12 m, 레일의 서쪽 끝 5 m 바깥부터 동쪽 끝까지.
    let den: Vec<usize> = (0..w.enemies.len())
        .filter(|&i| {
            let p = w.enemies[i].pos;
            p.z < rz - 1.5 && p.z > rz - 12.0 && p.x > x0 - 5.0 && p.x < x1 + 2.0
        })
        .collect();
    assert!(den.len() >= 4, "a crowded den: {den:?}");
    // 화로에서는 떨어져 있다(쉬는 자리가 조용하다 — 화로 시험의 10.5 m보다 넉넉히).
    for r in run.level.marks_of('R') {
        for &i in &den {
            assert!(
                w.enemies[i].pos.distance(r) > 12.0,
                "{i} keeps off the hearth"
            );
        }
    }
    // 비킬 자리(굴 입구 아래, 레일 바로 남쪽)에 서서 기다린다.
    let lane = run.level.at(13, 20) + vec3(0.0, run.level.height(13, 20).unwrap(), 0.0);
    w.player.pos = lane;
    w.player.prev = lane;
    let mut struck = 0;
    for _ in 0..(20 * 60) {
        w.step(&Actions::default(), &t);
        run.tick(&mut w, 1.0 / 60.0);
        w.player.pos = lane;
        w.player.prev = lane;
        struck = struck.max(w.carts[k].hit.iter().filter(|i| den.contains(i)).count());
        if struck >= 2 {
            break;
        }
    }
    assert!(
        struck >= 2,
        "the empty cart sweeps the den on the rail: {struck}"
    );
}

/// 0208: 작업층의 문은 화물 승강대(지름길) — 처음부터 문 앞 단계(문지기는 장치와 상관없이 깬다), 문은 닫혀 있다가 장치를
/// 당기면 열리고, 문지기가 깨어도 다시 닫히지 않는다. 레일 `|` 묶음마다 수레 하나.
#[test]
fn the_workings_lift_is_a_shortcut_and_the_rail_carries_a_cart() {
    let t = Tuning::default();
    let def = STAGES[3];
    assert!(def.shortcut);
    let (mut run, mut w) = StageRun::start(def);
    assert_eq!(run.phase, Phase::GateOpen);
    assert!(run.gate_closed, "the lift starts shut");
    // 레일 넷: 운반 회랑(늘 도는 빈 수레) · 배수장 둘레의 북쪽 · 남쪽(탄 것이 탄다, 0347) · 갱도 싸움터(문지기 2단계에만).
    assert_eq!(w.carts.len(), 4, "four rails, a cart each");
    assert_eq!(w.carts.iter().filter(|c| c.boss).count(), 1);
    for c in w.carts.iter().filter(|c| !c.boss) {
        assert!((c.a - c.b).length() > 15.0, "a long rail");
    }
    // 장치를 당긴다.
    let lever = run.lever.expect("lever");
    w.player.pos = lever;
    w.player.prev = lever;
    run.tick(&mut w, 1.0 / 60.0);
    assert!(run.near_lever);
    w.interact = true;
    run.tick(&mut w, 1.0 / 60.0);
    w.interact = false;
    assert!(!run.gate_closed && run.gate_opened && run.take_pulled());
    // 문지기 곁으로: 깨어도 승강대는 열린 채.
    let home = run.level.marks_of('W').next().unwrap();
    w.player.pos = home + vec3(0.0, 0.0, 4.0);
    w.player.prev = w.player.pos;
    run.tick(&mut w, 1.0 / 60.0);
    assert!(matches!(run.phase, Phase::Waking(_)), "{:?}", run.phase);
    assert!(!run.gate_closed, "the lift stays open");
    let _ = t;
}

/// 장치를 당기지 않아도 문지기는 깬다(승강대는 싸움터의 문이 아니다) — 승강대는 닫힌 채.
#[test]
fn the_workings_warden_wakes_without_the_lift() {
    let (mut run, mut w) = StageRun::start(STAGES[3]);
    let home = run.level.marks_of('W').next().unwrap();
    w.player.pos = home + vec3(0.0, 0.0, 4.0);
    w.player.prev = w.player.pos;
    run.tick(&mut w, 1.0 / 60.0);
    assert!(matches!(run.phase, Phase::Waking(_)), "{:?}", run.phase);
    assert!(run.gate_closed);
}

/// 0125 → 0185 → 0208 → 0384 → 0386: 종탑 터에 들어서면 깨진 종지기가 깨고, 이기고 핵을 거두면 바닥 길이 열린다. 정원의 이끼 덮인
/// 문지기 · 작업층의 권양지기 · 울림이 머무는 곳의 줄잡이도 이제 바닥 길을 연다(여섯째 지역이 생겼다). 마지막 지역(뿌리의 안쪽)의
/// 문지기(쥔 것)는 핵이 판의 끝이다 — 바닥 길이 없다. 작업층의 문은 승강대(지름길)라 장치를 당기지 않아도 문지기가 깨고, 마지막 지역은 장치를 당겨 연다.
#[test]
fn the_village_bellkeeper_opens_the_way_down_and_the_last_warden_ends_the_run() {
    let t = Tuning::default();
    for (def, kind, last) in [
        (STAGES[1], Kind::Bellkeeper, false),
        (STAGES[2], Kind::Mossward, false),
        (STAGES[3], Kind::Overseer, false),
        (STAGES[4], Kind::Ropeholder, false),
        (STAGES[5], Kind::Grasp, false),
        (STAGES[6], Kind::Knot, false),
        // 0392: 목마른 뿌리도 이제 바닥 길을 연다(아홉째 지역이 생겼다). 마지막은 뿌리 아래의 놓지 못한 실(회색 상자).
        (STAGES[7], Kind::Wellkeeper, false),
        (STAGES[REGIONS - 1], Kind::Holdfast, true),
    ] {
        let (mut run, mut w) = StageRun::start(def);
        assert_eq!(run.down_at.is_none(), last);
        if run.lever.is_some() && run.phase != Phase::GateOpen {
            pull_lever(&mut run, &mut w);
        }
        warden_fight_to_core(run, w, kind, &t, last);
    }
}

/// 놓지 못한 실을 깨워 싸움에 든 판(뿌리 아래 — 0392 5절).
fn holdfast_duel() -> (StageRun, World, Tuning) {
    let t = Tuning::default();
    let (mut run, mut w) = StageRun::start(STAGES[REGIONS - 1]);
    if run.lever.is_some() && run.phase != Phase::GateOpen {
        pull_lever(&mut run, &mut w);
    }
    let home = run.level.marks_of('W').next().expect("keeper mark");
    w.player.pos = home + vec3(0.0, 0.0, 9.0);
    w.player.prev = w.player.pos;
    run.tick(&mut w, 1.0 / 60.0);
    assert!(matches!(run.phase, Phase::Waking(_)), "{:?}", run.phase);
    for _ in 0..((WAKE_TIME * 60.0) as usize + 2) {
        w.player.hp = PLAYER_HP;
        w.step(&Actions::default(), &t);
        run.tick(&mut w, 1.0 / 60.0);
    }
    assert_eq!(run.phase, Phase::Duel);
    (run, w, t)
}

/// 0392 5절: 뿌리 아래의 문지기는 곧은 뿌리 + 둘레의 마디 넷으로 선다 — 마디는 모두 싸움터 바닥 위다. 잠든 동안은 가닥이 뻗지
/// 않고, 깨면 첫 마디에서 뻗는다. 띠는 열두 칸에서 센다.
#[test]
fn the_thread_that_held_on_grips_the_last_floor_with_four_knots() {
    use crate::tuning::{HOLD_CELLS, HOLD_FIRST_PULL, HOLD_KNOTS};
    let t = Tuning::default();
    let (mut run, mut w) = StageRun::start(STAGES[REGIONS - 1]);
    if run.lever.is_some() && run.phase != Phase::GateOpen {
        pull_lever(&mut run, &mut w);
    }
    let b = run.boss.unwrap();
    assert!(w.enemies[b].taproot());
    for k in 0..HOLD_KNOTS as u8 {
        let i = w.hold_knot(k).expect("four knots");
        assert_eq!(i, b + 1 + k as usize);
        let p = w.enemies[i].pos;
        assert!(
            run.level
                .cell_of(p)
                .is_some_and(|(x, z)| run.level.walkable(x, z)),
            "knot {k} grips the floor at {p:?}"
        );
        assert_eq!(w.enemies[i].state, EState::Dormant);
    }
    let home = run.level.marks_of('W').next().expect("keeper mark");
    w.player.pos = home + vec3(0.0, 0.0, 9.0);
    w.player.prev = w.player.pos;
    run.tick(&mut w, 1.0 / 60.0);
    let mut pulled_asleep = false;
    for _ in 0..((WAKE_TIME * 60.0) as usize + 2) {
        w.player.hp = PLAYER_HP;
        w.step(&Actions::default(), &t);
        run.tick(&mut w, 1.0 / 60.0);
        pulled_asleep |= w.holdfast.step != crate::world::hold::Step::Rest;
    }
    assert!(!pulled_asleep, "no strand while the thread sleeps");
    assert_eq!(run.phase, Phase::Duel);
    assert_eq!(run.boss_bar(&w), Some((1.0, false)));
    assert_eq!(w.hold_cells(), [HOLD_CELLS; HOLD_KNOTS]);
    let mut pulled = false;
    for _ in 0..((HOLD_FIRST_PULL + 0.3) * 60.0) as usize {
        w.player.hp = PLAYER_HP;
        w.step(&Actions::default(), &t);
        run.tick(&mut w, 1.0 / 60.0);
        pulled |= matches!(w.holdfast.step, crate::world::hold::Step::Pull { k: 0, .. });
    }
    assert!(pulled, "the first knot pulls");
}

/// 0392 5절 · 9절 6: 마디 넷이 다 펴져도 판은 끝나지 않는다 — 마지막 가닥이 와서 쥐이고(그동안 띠는 빈 채 남는다), 쥐었다 뗀 뒤에야
/// 실이 놓인다(`StageOut::LetGo`). 핵은 남지 않고(갈 곳의 빛기둥 · "핵을 거두어라"도 없다) 문지기의 떨굼도 없다 — 거둔 것이 아니라
/// 풀어 준 것이다. 쓰러뜨린 사건(`EnemyDown`)도 나지 않는다.
#[test]
fn the_run_ends_only_when_the_hand_opens_and_leaves_no_core_or_drop() {
    use crate::tuning::{HOLD_GRIP_MIN, HOLD_KNOTS};
    use crate::world::hold::HoldPrompt;
    let (mut run, mut w, t) = holdfast_duel();
    let b = run.boss.unwrap();
    let hp = w.player.hp;
    let mut ev = Vec::new();
    for k in 0..HOLD_KNOTS as u8 {
        ev.extend(w.hold_unfold(k));
    }
    // 서 있기만 해도 가닥이 와서 쥔다 — 아무리 기다려도 판은 끝나지 않는다.
    for _ in 0..900 {
        ev.extend(w.step(&Actions::default(), &t));
        assert_eq!(run.tick(&mut w, 1.0 / 60.0), StageOut::Playing);
    }
    assert_eq!(w.hold_prompt(), Some(HoldPrompt::Grip));
    assert_eq!(run.phase, Phase::Duel);
    assert_eq!(w.player.hp, hp, "the last strand does not wound");
    assert!(run.boss_bar(&w).is_some(), "the bar stays until the end");
    // 쥐었다 뗀다.
    let held = Actions {
        attack_held: true,
        ..Actions::default()
    };
    let mut out = StageOut::Playing;
    let mut n = 0;
    while out == StageOut::Playing {
        let a = if n < ((HOLD_GRIP_MIN + 0.2) * 60.0) as usize {
            Actions {
                attack: n == 0,
                ..held
            }
        } else {
            Actions::default()
        };
        ev.extend(w.step(&a, &t));
        out = run.tick(&mut w, 1.0 / 60.0);
        n += 1;
        assert!(n < 600);
    }
    assert_eq!(out, StageOut::LetGo);
    assert!(ev
        .iter()
        .any(|e| matches!(e, crate::world::Event::HoldRelease { .. })));
    assert!(!ev
        .iter()
        .any(|e| matches!(e, crate::world::Event::EnemyDown { .. })));
    assert!(w.enemies[b].released());
    assert_eq!(run.phase, Phase::Cleared);
    assert!(run.core.is_none(), "no core to take");
    assert!(run.goal().is_none() && run.objective.is_none());
    assert!(run.boss_bar(&w).is_none(), "the bar goes with the fight");
    assert!(
        run.take_boss_down().is_none(),
        "what is let go drops nothing"
    );
    assert_eq!(w.player.hp, hp);
}

/// 엔딩 뒤의 숲(0392 3절 6): 서막 숲과 같은 땅에 잔재도 종소리의 길도 목표 글도 없다 — 숲 끝에 닿으면 나간다(`Onward`).
#[test]
fn the_dawn_forest_has_no_remnants_no_bell_and_ends_at_the_same_arch() {
    let (mut run, mut w) = StageRun::epilogue();
    let (first, _) = StageRun::start(STAGES[PROLOGUE]);
    assert!(run.epilogue && !first.epilogue);
    assert!(w.enemies.iter().all(|e| !e.alive() || e.harmless()));
    assert!(run.bell_from().is_none() && first.bell_from().is_some());
    assert!(run.objective.is_none());
    // 시작 글("땅 밑에서 종이 울린다")도 구역 카드도 없다 — 종은 멎었다.
    assert!(run.intro <= 0.0 && run.card.is_none() && first.intro > 0.0);
    assert_eq!(run.exit_at, first.exit_at);
    let t = crate::tuning::Tuning::default();
    for _ in 0..120 {
        w.step(&Actions::default(), &t);
        assert_eq!(run.tick(&mut w, 1.0 / 60.0), StageOut::Playing);
        assert!(run.objective.is_none() && run.card.is_none());
    }
    let exit = run.exit_at.unwrap();
    w.player.pos = exit;
    w.player.prev = exit;
    assert_eq!(run.tick(&mut w, 1.0 / 60.0), StageOut::Onward);
}

/// 0392 5절 시험 ⑥ · 12절 1: 펴진 마디는 화로에서 쉬어도, 쓰러져 다시 서도 펴져 있다 — 덜 풀린 마디는 다시 가득 쥔다. 판을 새로
/// 세우면(그만두고 이어 하기) 넷이 다시 쥐고 있다: 마디의 상태는 월드가 드는 판의 것이고 기록에는 없다.
#[test]
fn unfolded_knots_outlast_a_rest_and_a_fall_but_not_the_run() {
    use crate::tuning::{HOLD_CELLS, HOLD_KNOTS};
    let (mut run, mut w, t) = holdfast_duel();
    w.hold_unfold(0);
    w.step(&Actions::default(), &t);
    run.tick(&mut w, 1.0 / 60.0);
    assert_eq!(w.hold_cells(), [0, HOLD_CELLS, HOLD_CELLS, HOLD_CELLS]);
    // 쓰러진다 → 쉼터에서 다시(쉰 적이 있어야 한다 — 마지막 화로).
    let hearth = run.rests.len() - 1;
    run.rest_at = Some((hearth, Phase::GateOpen));
    w.player.hp = 0;
    assert_eq!(run.tick(&mut w, 1.0 / 60.0), StageOut::Respawned);
    for _ in 0..30 {
        w.step(&Actions::default(), &t);
        run.tick(&mut w, 1.0 / 60.0);
    }
    let b = run.boss.unwrap();
    assert!(w.enemies[b].taproot() && w.enemies[b].state == EState::Dormant);
    assert_eq!(w.holdfast.open, [true, false, false, false]);
    assert_eq!(w.hold_cells(), [0, HOLD_CELLS, HOLD_CELLS, HOLD_CELLS]);
    assert_eq!(w.enemies[b].hp, HOLD_CELLS * (HOLD_KNOTS as i32 - 1));
    assert!(!w.enemies[w.hold_knot(0).unwrap()].alive());
    // 화로에서 쉰다(서 있는 적이 다시 선다 — 문지기와 마디는 그대로).
    run.rest(&mut w, hearth);
    for _ in 0..30 {
        w.step(&Actions::default(), &t);
        run.tick(&mut w, 1.0 / 60.0);
    }
    assert_eq!(w.holdfast.open, [true, false, false, false]);
    assert!(w.hold_knot(0).is_some_and(|i| !w.enemies[i].alive()));
    assert_eq!(
        (1..HOLD_KNOTS as u8)
            .filter(|k| w.hold_knot(*k).is_some_and(|i| w.enemies[i].alive()))
            .count(),
        HOLD_KNOTS - 1
    );
    // 판을 새로 세우면 넷이 다시 쥔다 — 기록이 마디를 모른다(`save`의 글에 마디의 칸이 없다: `the_record_knows_nothing_of_the_knots`).
    let (_, fresh) = StageRun::start(STAGES[REGIONS - 1]);
    assert_eq!(fresh.holdfast.open, [false; HOLD_KNOTS]);
    assert_eq!(fresh.hold_cells(), [HOLD_CELLS; HOLD_KNOTS]);
}

/// 0386 7절 · 10.4: 깬 쥔 것은 싸움터의 줄을 손가락으로 당기고, 마지막 손가락이 펴져 빈 손이 놓이면(쓰러짐이 아니다) 다른 문지기를
/// 이긴 것과 같이 핵이 나온다 — 핵은 손 자리, 거두면 아래(빈 자리)로 가는 바닥 길이 열린다.
#[test]
fn the_grasp_pulls_its_arena_lines_and_a_released_hand_yields_the_core() {
    use crate::tuning::{GRASP_FIRST_PULL, ROOT_TELE};
    let t = Tuning::default();
    let def = STAGES[5];
    let (mut run, mut w) = StageRun::start(def);
    if run.lever.is_some() && run.phase != Phase::GateOpen {
        pull_lever(&mut run, &mut w);
    }
    let home = run.level.marks_of('W').next().expect("keeper mark");
    w.player.pos = home + vec3(0.0, 0.0, 4.0);
    w.player.prev = w.player.pos;
    run.tick(&mut w, 1.0 / 60.0);
    // 잠든 동안은 줄이 쉰다.
    let mut pulled_asleep = false;
    for _ in 0..((WAKE_TIME * 60.0) as usize + 2) {
        w.player.hp = PLAYER_HP;
        w.step(&Actions::default(), &t);
        run.tick(&mut w, 1.0 / 60.0);
        pulled_asleep |= w
            .roots
            .iter()
            .any(|r| r.pulling().is_some() && r.finger.is_some());
    }
    assert!(!pulled_asleep, "the lines rest while the hand sleeps");
    assert_eq!(run.phase, Phase::Duel);
    let mut pulled = false;
    for _ in 0..((GRASP_FIRST_PULL + ROOT_TELE + 0.3) * 60.0) as usize {
        w.player.hp = PLAYER_HP;
        w.step(&Actions::default(), &t);
        run.tick(&mut w, 1.0 / 60.0);
        pulled |= w
            .roots
            .iter()
            .any(|r| r.pulling().is_some() && r.finger.is_some());
    }
    assert!(pulled, "the waking hand pulls a line");
    let b = run.boss.unwrap();
    let at = w.enemies[b].pos;
    w.enemies[b].unclasp();
    w.step(&Actions::default(), &t);
    run.tick(&mut w, 1.0 / 60.0);
    assert_eq!(run.phase, Phase::Core);
    assert!(w.enemies[b].released());
    assert!(
        run.core.unwrap().distance(at) < 1e-3,
        "the core at the hand"
    );
    w.player.pos = run.core.unwrap();
    // 0388: 아래에 빈 자리가 생겨 핵을 거두면 바닥 길이 열린다(판의 끝은 일곱째 지역으로 옮겼다).
    assert_eq!(run.tick(&mut w, 1.0 / 60.0), StageOut::CoreTaken);
}

/// 0388 7절: 빈 자리(`W`)의 문지기는 빈 돌자리 + 둘레의 매듭 셋으로 선다 — 잠든 동안은 당기지 않고, 깨면 매듭이 차례로 당긴다.
/// 셋을 다 끊으면 빈 자리가 풀려(쓰러짐이 아니다) 핵이 돌자리 위에 서고, 거두면 바닥 길이 열린다(0390 — 판의 끝은 여덟째 지역으로). 풀린 실이 흘러갈 곳은 싸움터 북동쪽의
/// 마른 뿌리(빈 자리에서 가장 가까운 `r`).
#[test]
fn the_retied_knot_stands_round_the_empty_seat_and_unravels_into_the_core() {
    use crate::tuning::{KNOT_FIRST_PULL, KNOT_PULL_TELE, KNOT_STRANDS};
    let t = Tuning::default();
    let def = STAGES[6];
    let (mut run, mut w) = StageRun::start(def);
    if run.lever.is_some() && run.phase != Phase::GateOpen {
        pull_lever(&mut run, &mut w);
    }
    let b = run.boss.unwrap();
    let seat = w.enemies[b].pos;
    assert!(w.enemies[b].seat());
    for k in 0..KNOT_STRANDS as u8 {
        let i = w.knot_strand(k).expect("three knots");
        assert_eq!(i, b + 1 + k as usize);
        let p = w.enemies[i].pos;
        assert!(
            run.level
                .cell_of(p)
                .is_some_and(|(x, z)| run.level.walkable(x, z)),
            "knot {k} stands on the floor at {p:?}"
        );
    }
    let to = w.knot.drift.expect("a dry root to drift to");
    assert!(
        to.x > seat.x && to.z < seat.z,
        "north-east: {to:?} from {seat:?}"
    );
    // Stage 7 QA 7: 처음 울타리(두 겹 띠의 바깥까지)는 싸움터 바닥 안에 눕는다 — 처음부터 보인다.
    for n in 0..72 {
        let a = (n as f32 * 5.0).to_radians();
        let (s, c) = a.sin_cos_d();
        let p = seat + vec3(s, 0.0, c) * (crate::tuning::KNOT_FENCE_FULL + 0.25);
        assert!(
            run.level
                .cell_of(p)
                .is_some_and(|(x, z)| run.level.walkable(x, z)),
            "the first fence lies on the floor at {p:?}"
        );
    }
    // Stage 7 QA 8: 풀린 실이 흘러가는 마른 뿌리는 빈 자리 곁(처음 화면 안 — 빈 자리에서 12 m 안).
    assert!(
        vec2(to.x - seat.x, to.z - seat.z).length() < 12.0,
        "{to:?} from {seat:?}"
    );
    let home = run.level.marks_of('W').next().expect("keeper mark");
    w.player.pos = home + vec3(0.0, 0.0, 8.0);
    w.player.prev = w.player.pos;
    run.tick(&mut w, 1.0 / 60.0);
    let mut pulled_asleep = false;
    for _ in 0..((WAKE_TIME * 60.0) as usize + 2) {
        w.player.hp = PLAYER_HP;
        w.step(&Actions::default(), &t);
        run.tick(&mut w, 1.0 / 60.0);
        pulled_asleep |= !w.knot.pulls.is_empty();
    }
    assert!(!pulled_asleep, "the knots rest while the seat sleeps");
    assert_eq!(run.phase, Phase::Duel);
    let mut pulled = false;
    for _ in 0..((KNOT_FIRST_PULL + KNOT_PULL_TELE + 0.3) * 60.0) as usize {
        w.player.hp = PLAYER_HP;
        w.step(&Actions::default(), &t);
        run.tick(&mut w, 1.0 / 60.0);
        pulled |= !w.knot.pulls.is_empty();
    }
    assert!(pulled, "the waking knots pull");
    for k in 0..KNOT_STRANDS as u8 {
        let i = w.knot_strand(k).unwrap();
        w.enemies[i].hp = 0;
        w.enemies[i].state = EState::Dead;
    }
    let ev = w.step(&Actions::default(), &t);
    assert!(ev
        .iter()
        .any(|e| matches!(e, crate::world::Event::Unravel { .. })));
    run.tick(&mut w, 1.0 / 60.0);
    assert_eq!(run.phase, Phase::Core);
    assert!(
        run.core.unwrap().distance(seat) < 1e-3,
        "the core on the seat"
    );
    w.player.pos = run.core.unwrap();
    assert_eq!(run.tick(&mut w, 1.0 / 60.0), StageOut::CoreTaken);
}

fn warden_fight_to_core(mut run: StageRun, mut w: World, kind: Kind, t: &Tuning, last: bool) {
    let t = t.clone();
    let home = run.level.marks_of('W').next().expect("bellkeeper mark");
    w.player.pos = home + vec3(0.0, 0.0, 4.0);
    w.player.prev = w.player.pos;
    run.tick(&mut w, 1.0 / 60.0);
    assert!(matches!(run.phase, Phase::Waking(_)), "{:?}", run.phase);
    for _ in 0..((WAKE_TIME * 60.0) as usize + 2) {
        w.player.hp = PLAYER_HP;
        w.step(&Actions::default(), &t);
        run.tick(&mut w, 1.0 / 60.0);
    }
    assert_eq!(run.phase, Phase::Duel);
    let b = run.boss.unwrap();
    assert_eq!(w.enemies[b].kind, kind);
    w.enemies[b].state = EState::Dead;
    w.step(&Actions::default(), &t);
    let out = run.tick(&mut w, 1.0 / 60.0);
    // 놓지 못한 실(0392 5절)은 핵을 남기지 않는다 — 놓이면 판이 거기서 끝난다. 제 끝은
    // `the_run_ends_only_when_the_hand_opens_and_leaves_no_core_or_drop`.
    if kind == Kind::Holdfast {
        assert_eq!((out, run.phase), (StageOut::LetGo, Phase::Cleared));
        assert!(run.core.is_none() && run.goal().is_none());
        return;
    }
    assert_eq!(run.phase, Phase::Core);
    w.player.pos = run.core.unwrap();
    let out = run.tick(&mut w, 1.0 / 60.0);
    if last {
        assert_eq!(out, StageOut::Cleared, "the run ends here");
    } else {
        assert_eq!(out, StageOut::CoreTaken, "the floor opens");
        assert_eq!(run.phase, Phase::Down);
    }
}

/// 0091: 높은 땅에 선 문은 상자도 그 땅 위에 — 가운데만 땅에 올리고 상자를 0에 두면 위 한 자락이 시야 가림 판정·막기 밖이었다.
#[test]
fn the_gate_box_stands_on_the_ground_under_the_gate() {
    let (run, _) = StageRun::start(&sanctuary::DEF);
    let (b, c) = run.level.gate.expect("sanctuary has a gate");
    assert!(
        c.y > 0.5,
        "the sanctuary gate stands on raised ground ({})",
        c.y
    );
    assert!(
        (b.min.y - c.y).abs() < 1e-4,
        "box floor {} vs ground {}",
        b.min.y,
        c.y
    );
    assert!((b.max.y - (c.y + 4.5)).abs() < 1e-4);
}

#[test]
fn the_sanctuary_map_parses_into_walls_props_lights_gate_and_marks() {
    let lv = Level::parse(sanctuary::DEF.map);
    assert!(lv.w > 10 && lv.h > 20);
    assert!(!lv.walls.is_empty() && !lv.props.is_empty() && !lv.lights.is_empty());
    assert!(lv.gate.is_some());
    assert!(lv.marks_of('W').count() == 1);
    // 줄마다 폭이 같다(글자 지도 실수 잡기).
    let rows: Vec<&str> = sanctuary::DEF
        .map
        .lines()
        .filter(|l| !l.trim().is_empty())
        .collect();
    assert!(
        rows.iter().all(|r| r.chars().count() == lv.w),
        "ragged map rows"
    );
    // 시작 자리는 바닥.
    let start = lv.player_start;
    assert!(lv.walls.iter().all(|wb| !(start.x > wb.min.x
        && start.x < wb.max.x
        && start.z > wb.min.z
        && start.z < wb.max.z)));
}

/// 0035: 배경 높이 격자는 지도와 같은 크기이고, 걸을 수 있는 칸·문·표지 칸에는 높이가 없다(월드는 평평한 땅 그대로).
#[test]
fn heights_match_the_map_and_every_ramp_joins_two_levels() {
    let g = sanctuary::DEF.heights.expect("sanctuary has heights");
    let map: Vec<&str> = sanctuary::DEF
        .map
        .lines()
        .filter(|l| !l.trim().is_empty())
        .collect();
    let hs: Vec<&str> = g.lines().filter(|l| !l.trim().is_empty()).collect();
    assert_eq!(map.len(), hs.len(), "rows");
    for (z, (m, h)) in map.iter().zip(&hs).enumerate() {
        assert_eq!(m.chars().count(), h.chars().count(), "row {z} width");
        for (x, (mc, hc)) in m.chars().zip(h.chars()).enumerate() {
            assert!(
                hc == '.' || hc == '/' || hc.is_digit(36),
                "row {z} col {x}: {hc:?}"
            );
            if hc == '/' {
                assert!(mc != ' ' && mc != '#', "row {z} col {x}: ramp on {mc:?}");
            }
        }
    }
    let (run, _) = StageRun::start(&sanctuary::DEF);
    let ground = run.level.ground();
    for z in 0..run.level.h {
        for x in 0..run.level.w {
            if run.level.ramps[z * run.level.w + x] {
                assert!(
                    matches!(ground.at(x, z), Cell::Ramp { from, to, .. } if from != to),
                    "ramp at row {z} col {x} joins two different levels: {:?}",
                    ground.at(x, z)
                );
            }
        }
    }
    assert!(
        run.level.heights.iter().any(|h| h.is_some_and(|v| v > 0.0)),
        "some rise"
    );
    assert!(
        run.level.heights.iter().any(|h| h.is_some_and(|v| v < 0.0)),
        "some sink"
    );
}

/// 0043: 플레이어는 모든 바닥 칸에 갈 수 있고(걸음·경사로 + 0.5m 턱 점프 + 뛰어내리기), 모든 스폰·보스 표지에서
/// 적이 걸어서(경사로로만) 플레이어 시작 자리·문 앞까지 온다 — 높낮이가 길을 끊지 않았나.
#[test]
fn every_floor_is_reachable_and_every_spawn_can_walk_to_the_fight() {
    // 0118: 모든 지역.
    for def in STAGES {
        let (run, _) = StageRun::start(def);
        let lv = &run.level;
        let g = lv.ground();
        // 플레이어 규칙: 이웃 칸 가운데 높이로 — 오르기는 점프 높이(0.9m) 안의 0.5m까지, 내리기는 아무리 깊어도.
        let start = g.cell_of(lv.player_start).unwrap();
        let mut seen = vec![false; lv.w * lv.h];
        let mut q = vec![start];
        seen[start.1 * lv.w + start.0] = true;
        while let Some((x, z)) = q.pop() {
            let here = g.center(x, z).y;
            for (dx, dz) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                let (nx, nz) = (x as i32 + dx, z as i32 + dz);
                if nx < 0 || nz < 0 || nx as usize >= lv.w || nz as usize >= lv.h {
                    continue;
                }
                let (nx, nz) = (nx as usize, nz as usize);
                if seen[nz * lv.w + nx] || matches!(g.at(nx, nz), Cell::Solid) {
                    continue;
                }
                if g.center(nx, nz).y - here <= 0.5 + 1e-3 {
                    seen[nz * lv.w + nx] = true;
                    q.push((nx, nz));
                }
            }
        }
        for z in 0..lv.h {
            for x in 0..lv.w {
                if lv.walkable(x, z) {
                    assert!(seen[z * lv.w + x], "player cannot reach row {z} col {x}");
                }
            }
        }
        // 적 규칙: 길찾기 거리 지도(`Nav::flow`, 소품·상자가 덮은 칸은 막힘 — 0076)로 — 시작 자리와 문 앞(뜰 쪽) 어디서든.
        // 문이 없는 지역(0118 마을)은 시작 자리만.
        let gate = lv.gate.map(|g| g.1 + vec3(0.0, 0.0, CELL * 2.0));
        let nav = crate::nav::Nav::build(Some(&g), &lv.obstacles(), lv.half_extent());
        for goal in std::iter::once(lv.player_start).chain(gate) {
            let dist = nav.flow(goal);
            for (c, at) in &lv.marks {
                if c.is_ascii_lowercase() || c.is_ascii_uppercase() && *c != 'R' {
                    let (x, z) = g.cell_of(*at).unwrap();
                    assert!(
                        dist[z * lv.w + x] != u16::MAX,
                        "spawn {c} at row {z} col {x} cannot walk to {goal:?}"
                    );
                }
            }
        }
    }
}

/// 끝까지 걸어 본다(0113): 입구(서 있는 적, 문 닫힘) → 문 장치 당기기(문 열림·기록 알림 한 번) → 성소(문 닫힘·깨어남) → 결투 → 핵 → 클리어.
#[test]
fn the_stage_script_runs_from_entrance_to_clear() {
    let t = Tuning::default();
    let (mut run, mut w) = StageRun::start(&sanctuary::DEF);
    let step = |run: &mut StageRun, w: &mut World| {
        w.step(&Actions::default(), &t);
        run.tick(w, 1.0 / 60.0)
    };
    assert_eq!(run.phase, Phase::Entrance);
    assert!(run.gate_closed);
    assert_eq!(run.goal(), None, "the way to the gate is to be found");
    // 0170: 바깥에서 얹은 갈 곳(튜토리얼의 쉼터)은 진행의 갈 곳이 없을 때만 — 문이 열리면 문이 먼저다.
    let hearth = run.rests[0];
    run.guide = Some(hearth);
    assert_eq!(run.goal(), Some(hearth));
    run.guide = None;
    assert!(run.objective.is_some());
    // 문 장치를 당긴다.
    pull_lever(&mut run, &mut w);
    assert_eq!(run.phase, Phase::GateOpen);
    assert!(!run.gate_closed && run.gate_opened);
    assert!(run.take_gate_new(), "the app records it");
    assert!(!run.take_gate_new(), "once");
    assert!(run.take_pulled(), "the app plays the pull (0197)");
    assert!(!run.take_pulled());
    run.guide = Some(hearth);
    assert_eq!(
        run.goal(),
        run.level.gate.map(|(_, c)| c),
        "the open gate comes first"
    );
    run.guide = None;
    // 0060 W1: 문이 열리면 갈 곳 = 문. 싸우는 동안은 없다.
    assert_eq!(run.goal(), run.level.gate.map(|(_, c)| c));
    // 성소 안으로.
    let (g, _) = run.level.gate.unwrap();
    w.player.pos = vec3(g.center().x, w.player.pos.y, g.min.z - 3.0);
    step(&mut run, &mut w);
    assert!(matches!(run.phase, Phase::Waking(_)), "{:?}", run.phase);
    assert!(run.gate_closed);
    assert_eq!(run.goal(), None, "no guide while the fight is on");
    for _ in 0..((WAKE_TIME * 60.0) as usize + 2) {
        w.player.hp = PLAYER_HP;
        step(&mut run, &mut w);
    }
    assert_eq!(run.phase, Phase::Duel);
    let b = run.boss.unwrap();
    assert!(w.enemies[b].active(), "awake: {:?}", w.enemies[b].state);
    assert!(run.boss_bar(&w).is_some());
    w.enemies[b].state = EState::Dead;
    step(&mut run, &mut w);
    assert_eq!(run.phase, Phase::Core);
    assert_eq!(run.goal(), run.core, "then the core");
    // 0226: 쓰러진 자리를 한 번 알린다 — 앱이 그 곁에 문지기의 것을 떨군다(바로 얻지 않는다).
    assert_eq!(run.take_boss_down(), run.core);
    assert_eq!(run.take_boss_down(), None, "told once");
    w.player.pos = run.core.unwrap();
    // 0118: 아래 지역이 있으면 핵은 판을 끝내지 않고 바닥 길을 연다 — 길이 갈 곳, 밟으면 내려간다.
    assert_eq!(step(&mut run, &mut w), StageOut::CoreTaken);
    assert_eq!(run.phase, Phase::Down);
    assert!(!run.gate_closed, "the way back out is open");
    assert_eq!(run.goal(), run.down_at);
    assert!(
        w.enemies.iter().all(|e| !e.boss || e.field),
        "the warden is gone"
    );
    // 핵을 거둔 자리가 길에서 멀면 다음 틱에 길이 다시 밟힌다.
    assert_eq!(step(&mut run, &mut w), StageOut::Playing);
    w.player.pos = run.down_at.unwrap();
    assert_eq!(step(&mut run, &mut w), StageOut::Descend);
}

/// 문지기가 내려가는 길 위에 쓰러져도 핵을 거둔 다음 틱에 곧장 내려가지 않는다 — 길에서 한 번 벗어났다 다시 밟아야 한다
/// (지역마다: 문지기가 어디에 쓰러지든).
#[test]
fn taking_the_core_on_the_way_down_does_not_descend_until_the_wanderer_steps_off_and_back() {
    for (i, def) in STAGES[..REGIONS].iter().enumerate() {
        let (mut run, mut w) = StageRun::start(def);
        let Some(down) = run.down_at else { continue };
        let step = |run: &mut StageRun, w: &mut World| {
            w.player.hp = PLAYER_HP;
            run.tick(w, 1.0 / 60.0)
        };
        // 핵이 길 위에 놓였다(문지기가 길 위에 쓰러졌다).
        run.phase = Phase::Core;
        run.core = Some(down);
        w.player.pos = down;
        assert_eq!(step(&mut run, &mut w), StageOut::CoreTaken, "stage {i}");
        for _ in 0..120 {
            assert_eq!(
                step(&mut run, &mut w),
                StageOut::Playing,
                "stage {i}: standing on the way down right after the core"
            );
        }
        // 길에서 벗어났다 돌아오면 내려간다.
        w.player.pos = down + vec3(0.0, 0.0, PASSAGE_ARM + 0.5);
        assert_eq!(step(&mut run, &mut w), StageOut::Playing, "stage {i}");
        w.player.pos = down;
        assert_eq!(step(&mut run, &mut w), StageOut::Descend, "stage {i}");
    }
}

/// 0118: 판의 차례 — 지역은 깊어지고, 마지막 지역만 바닥 길이 없다(핵 = 판의 끝). 첫 지역 말고는 오르는 길이 있다.
#[test]
fn stages_go_deeper_and_link_down_and_up() {
    // 0262: 서막 숲은 판의 차례 밖 — 앞의 `REGIONS`개만.
    for (i, def) in STAGES[..REGIONS].iter().enumerate() {
        let (run, _) = StageRun::start(def);
        let last = i + 1 == REGIONS;
        assert_eq!(
            run.down_at.is_none(),
            last,
            "stage {i}: a way down unless last"
        );
        assert_eq!(
            run.up_at.is_some(),
            i > 0,
            "stage {i}: a way up unless first"
        );
        if i > 0 {
            assert!(def.depth_m > STAGES[i - 1].depth_m, "stage {i} is deeper");
            assert_ne!(def.find_prefix, STAGES[i - 1].find_prefix);
        }
    }
}

/// 0121(0115 전투 안전 설계 — "AI보다 레벨 배치로 먼저"): 주민 자리(`1`·`2`·`3`)는 모든 서 있는 적·엘리트·문지기의 제자리에서
/// 끈(`LEASH_RANGE`) + 3m 밖 — 쫓아오는 적도 주민 곁까지는 오지 않는다. 화로와도 겹치지 않는다.
/// 0244(사장 설문 k13) → 0310(사장 "무리가 더 여럿 모여있으면"): 지역마다 떼 마당 셋(`HORDE_YARDS`) — 마당마다 표의 수만큼 서고,
/// 모두 걸을 수 있는 땅이고, 깨어난 자리·쉼터·주민·문지기 싸움터에서 떨어져 있고, 제 마당 안에 몰려 있고(가운데 = 무더기에서 마당
/// 지름 안), 마당끼리는 `HORDE_APART` 떨어져 있다. 무리는 무더기 쪽을 본다. 화로에서 쉬어 다시 세워도 같은 자리.
#[test]
fn every_stage_has_crowded_yards_away_from_rests_start_and_residents() {
    // 0262: 서막 숲에는 떼 마당이 없다(잔재 둘만).
    for def in STAGES.iter().filter(|d| !d.prologue) {
        let (mut run, mut w) = StageRun::start(def);
        let n = def.horde.1;
        assert_eq!(
            run.yards.len(),
            HORDE_YARDS,
            "{}: room for every yard",
            def.find_prefix
        );
        assert_eq!(run.horde_at.len(), n * HORDE_YARDS);
        for (a, ya) in run.yards.iter().enumerate() {
            for yb in &run.yards[a + 1..] {
                let d = vec2(ya.center.x - yb.center.x, ya.center.z - yb.center.z).length();
                assert!(d >= HORDE_APART, "{}: yards apart {d}", def.find_prefix);
            }
            assert_eq!(
                ya.spots.len(),
                n,
                "{}: yard holds the table's count",
                def.find_prefix
            );
            let c = ya.center;
            for p in &run.horde_at[ya.spots.clone()] {
                assert!(
                    run.level.on_floor(*p),
                    "{}: on the floor {p:?}",
                    def.find_prefix
                );
                assert!(
                    vec2(p.x - c.x, p.z - c.z).length() <= (HORDE_RADIUS as f32 + 1.0) * CELL,
                    "crowded"
                );
                let far = |a: Vec3, r: f32| vec2(p.x - a.x, p.z - a.z).length() >= r;
                assert!(far(run.level.player_start, HORDE_AWAY_START));
                assert!(
                    run.rests.iter().all(|r| far(*r, HORDE_AWAY_REST)),
                    "{}: away from rests",
                    def.find_prefix
                );
                assert!(run
                    .folk
                    .list
                    .iter()
                    .all(|(_, r)| far(*r, HORDE_AWAY_RESIDENT)));
                assert!(
                    run.zone_at(*p) + 1 < def.zones.len(),
                    "not in the warden's arena"
                );
            }
        }
        let before = run.horde_at.clone();
        let count = |w: &World| {
            w.enemies
                .iter()
                .filter(|e| {
                    before
                        .iter()
                        .any(|p| vec2(e.pos.x - p.x, e.pos.z - p.z).length() < 0.6)
                })
                .count()
        };
        assert!(
            count(&w) >= n * HORDE_YARDS,
            "{}: they stand there",
            def.find_prefix
        );
        // 무리는 무더기 쪽을 본다(둘러선 무리).
        for y in &run.yards {
            for &i in &y.ids {
                let e = &w.enemies[i];
                let to = (y.center - e.pos) * vec3(1.0, 0.0, 1.0);
                if to.length() > 0.3 {
                    let f = vec3(e.facing.sin_d(), 0.0, e.facing.cos_d());
                    assert!(
                        f.dot(to.normalize()) > 0.95,
                        "{}: faces the heap",
                        def.find_prefix
                    );
                }
            }
        }
        run.populate(&mut w);
        assert_eq!(run.horde_at, before);
        assert!(count(&w) >= n * HORDE_YARDS);
    }
}

/// 0310(사장 "무리가 모여있는것에 이유와 보상이 필요함"): 떼 마당의 무리가 다 쓰러지면 가운데의 잔불 무더기가 터진다 — 잔불
/// `HORDE_HOARD_EMBERS`가 쏟아지고 앱에 한 번 알린다(마당 번호). 하나라도 서 있으면 터지지 않는다(쫓아 나가 쓰러져도 무리는 무리다).
/// 무더기는 판에 한 번: 쉬어 무리가 다시 서도 다시 고이지 않고, 앱이 "이 판에 거두었다"고 알려도 그렇다.
#[test]
fn a_felled_pack_spills_its_ember_heap_once_a_run() {
    let def = &sanctuary::DEF;
    let (mut run, mut w) = StageRun::start(def);
    let ids = run.yards[0].ids.clone();
    let center = run.yards[0].center;
    let (last, rest) = ids.split_last().unwrap();
    for &i in rest {
        w.enemies[i].hp = 0;
        w.enemies[i].state = EState::Dead;
    }
    // 하나는 멀리 쫓아 나가 있다.
    w.enemies[*last].pos += vec3(30.0, 0.0, 0.0);
    run.tick(&mut w, 1.0 / 60.0);
    assert!(run.take_hoards().is_empty(), "one still stands");
    assert!(!run.yards[0].taken);
    let before: u32 = w.drops.iter().map(|e| e.value).sum();
    w.enemies[*last].hp = 0;
    w.enemies[*last].state = EState::Dead;
    run.tick(&mut w, 1.0 / 60.0);
    assert_eq!(run.take_hoards(), vec![(0, center)]);
    let after: u32 = w.drops.iter().map(|e| e.value).sum();
    assert_eq!(after - before, crate::tuning::HORDE_HOARD_EMBERS);
    assert!(run.yards[0].taken && !run.yards[1].taken);
    assert_eq!(run.hoard_motes(0.0).len(), (HORDE_YARDS - 1) * HOARD_MOTES);
    run.tick(&mut w, 1.0 / 60.0);
    assert!(run.take_hoards().is_empty(), "once");
    // 쉬면 무리는 다시 서지만 무더기는 비어 있다.
    run.populate(&mut w);
    for &i in &run.yards[0].ids {
        w.enemies[i].hp = 0;
        w.enemies[i].state = EState::Dead;
    }
    run.tick(&mut w, 1.0 / 60.0);
    assert!(
        run.take_hoards().is_empty(),
        "the heap does not fill again this run"
    );
    // 이어 하기 · 지역을 다시 세울 때: 앱이 알린 것은 거둔 채.
    let (mut again, _) = StageRun::start(def);
    again.set_hoards_taken(0b010);
    assert_eq!(
        again.yards.iter().map(|y| y.taken).collect::<Vec<_>>(),
        [false, true, false]
    );
}

/// 적의 표(`spawns` · `elites`)에 있는 글자는 지도에서 정말 적이 된다: 소품 · 불빛이 먼저 가져가는 글자(`Level::parse` — `b` 조명 화로 ·
/// `d` 흙무더기 …)를 적에게 주면 그 적이 말없이 빠진다(0390 9절 3에서 겪었다).
#[test]
fn every_foe_glyph_on_the_map_stands_a_foe() {
    for def in STAGES {
        let (run, _) = StageRun::start(def);
        for c in def
            .spawns
            .iter()
            .map(|s| s.0)
            .chain(def.elites.iter().map(|e| e.0))
        {
            assert_eq!(
                run.level.marks_of(c).count(),
                def.map.chars().filter(|m| *m == c).count(),
                "{} {c:?} is something else on the map",
                def.find_prefix
            );
        }
    }
}

#[test]
fn residents_live_beyond_every_enemy_leash() {
    use crate::tuning::LEASH_RANGE;
    for def in STAGES {
        let (run, _) = StageRun::start(def);
        let foes: Vec<Vec3> = def
            .spawns
            .iter()
            .map(|s| s.0)
            .chain(def.elites.iter().map(|e| e.0))
            .chain(std::iter::once(def.boss.0))
            .flat_map(|c| run.level.marks_of(c).collect::<Vec<_>>())
            .collect();
        for r in ['1', '2', '3', crate::stage::MERCHANT_GLYPH] {
            for home in run.level.marks_of(r) {
                for f in &foes {
                    let d = vec2(home.x - f.x, home.z - f.z).length();
                    assert!(
                        d >= LEASH_RANGE + 3.0,
                        "{} resident {r} {d:.1} m from a foe",
                        def.find_prefix
                    );
                }
            }
        }
    }
    let (run, _) = StageRun::start(STAGES[1]);
    assert_eq!(
        ['1', '2', '3']
            .iter()
            .filter(|c| run.level.marks_of(**c).next().is_some())
            .count(),
        3,
        "three residents in the village"
    );
}

/// 0130 C5: 깨어난 적을 가까이(9m) 보면 도감에 한 번 — 멀면 없고, 같은 판에 다시 알리지 않는다. 청소자는 역할도.
#[test]
fn seeing_an_awake_foe_up_close_writes_the_codex_once() {
    let (mut run, mut w) = StageRun::start(STAGES[1]);
    let i = w
        .enemies
        .iter()
        .position(|e| e.docile)
        .expect("a scavenger in the village");
    let at = w.enemies[i].pos;
    w.player.pos = at + vec3(0.0, 0.0, crate::codex::SEE + 8.0);
    w.player.prev = w.player.pos;
    tick(&mut run, &mut w, Actions::default());
    let far = run.take_codex();
    assert!(
        !far.contains(&"husk.docile".to_string()),
        "too far: {far:?}"
    );
    w.player.pos = at + vec3(0.0, 0.0, 3.0);
    w.player.prev = w.player.pos;
    tick(&mut run, &mut w, Actions::default());
    let near = run.take_codex();
    assert!(near.contains(&"husk.docile".to_string()), "{near:?}");
    // 종 이름은 먼 데서 다른 잔재를 봤으면 그때 이미 — 합쳐서 한 번.
    let husk = far.iter().chain(&near).filter(|k| *k == "husk").count();
    assert_eq!(husk, 1, "the kind is told once: {far:?} {near:?}");
    tick(&mut run, &mut w, Actions::default());
    assert!(
        run.take_codex().iter().all(|k| k != "husk"),
        "told once per run"
    );
}

/// Stage 7 QA 6단계 ④: 빈 자리의 벽 낯에 앉은 실 거미(맞지 않는 몸 — `aloft`)도 곁에 가면 도감에 잡힌다(해 없는 생물은 상태와
/// 상관없이 — 이끼먹이 · 들쥐와 같은 꼴).
#[test]
fn a_thread_spider_on_a_wall_face_is_written_to_the_codex_up_close() {
    let (mut run, mut w) = StageRun::start(STAGES[6]);
    let i = w
        .enemies
        .iter()
        .position(|e| {
            e.kind == Kind::ThreadSpider
                && e.perch
                    .is_some_and(|p| matches!(p.on, crate::enemy::Strand::Wall(_)))
        })
        .expect("a spider on the wall of the first room");
    assert!(w.enemies[i].aloft(), "벽 낯 — 싸움 밖의 몸");
    let at = w.enemies[i].pos;
    w.player.pos = vec3(at.x, w.player.pos.y, at.z + 3.0);
    w.player.prev = w.player.pos;
    tick(&mut run, &mut w, Actions::default());
    let seen = run.take_codex();
    assert!(seen.contains(&"thread_spider".to_string()), "{seen:?}");
}

/// 0129 C4: 새긴 돌은 지도 표지 수 = 글 수, 곁에서 상호작용 = 읽기(다른 일을 하지 않는다), 멀면 아무것도 없다.
#[test]
fn carved_stones_have_one_text_each_and_read_with_the_interact_button() {
    for def in STAGES {
        let (run, _) = StageRun::start(def);
        assert_eq!(run.stones.len(), def.stones.len(), "marks = texts");
    }
    let (mut run, mut w) = StageRun::start(STAGES[1]);
    assert_eq!(run.stones.len(), 3);
    let at = run.stones[2];
    w.player.pos = at + vec3(0.0, 0.0, 6.0);
    w.player.prev = w.player.pos;
    tick(&mut run, &mut w, Actions::default());
    assert_eq!(run.near_stone, None);
    w.player.pos = at + vec3(0.0, 0.0, 1.2);
    w.player.prev = w.player.pos;
    tick(&mut run, &mut w, Actions::default());
    assert_eq!(run.near_stone, Some(2));
    assert!(w.interact_here, "the jump button reads it");
    tick(
        &mut run,
        &mut w,
        Actions {
            interact: true,
            ..Default::default()
        },
    );
    assert_eq!(run.take_read(), Some(2));
    assert_eq!(run.take_read(), None, "once per press");
}

/// 0122: 주민은 월드의 적이 아니다(맞지도·락온되지도 않는다 — 공격이 지나간다), 몸은 방랑자만 밀어낸다.
/// 곁에서 점프 버튼 = 말 걸기(다른 일을 하지 않는다), 가까이 오면 돌아보고, 보면 한 번 기록한다.
#[test]
fn residents_talk_glance_and_stay_out_of_the_fight() {
    let (mut run, mut w) = StageRun::start(STAGES[1]);
    assert_eq!(run.folk.list.len(), 3);
    assert_eq!(w.bodies.len(), 3);
    for &(_, at) in &run.folk.list {
        assert!(
            w.enemies.iter().all(|e| e.pos.distance(at) > 1.0),
            "not an enemy"
        );
    }
    let (_, at) = run.folk.list[0];
    // 멀리서는 안 보인다 → 다가가면 기록 한 번.
    w.player.pos = at + vec3(0.0, 0.0, crate::residents::SEE_RANGE + 6.0);
    tick(&mut run, &mut w, Actions::default());
    assert!(run.take_residents_seen().is_empty());
    w.player.pos = at + vec3(0.0, 0.0, 1.6);
    w.player.prev = w.player.pos;
    let face0 = run.folk.face[0];
    for _ in 0..90 {
        tick(&mut run, &mut w, Actions::default());
    }
    assert_eq!(run.take_residents_seen(), vec![0], "seen once");
    assert!(run.take_residents_seen().is_empty());
    let want = (w.player.pos.x - at.x).atan2_d(w.player.pos.z - at.z);
    let off = |f: f32| {
        ((want - f + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI)
            .abs()
    };
    assert!(
        off(run.folk.face[0]) <= off(face0).max(0.05),
        "turned toward the wanderer"
    );
    assert_eq!(run.folk.near, Some(0));
    assert!(w.interact_here);
    tick(
        &mut run,
        &mut w,
        Actions {
            interact: true,
            ..Default::default()
        },
    );
    assert_eq!(run.take_talked(), Some(0));
    assert!(run.rest_at.is_none(), "talking does nothing else");
    // 몸이 방랑자를 밀어낸다.
    w.player.pos = at + vec3(0.05, 0.0, 0.0);
    tick(&mut run, &mut w, Actions::default());
    assert!(
        w.player.pos.distance(at) >= crate::residents::BODY_R + crate::tuning::PLAYER_RADIUS - 0.05
    );
}

/// 0112·0116 T3: 구역 등급은 깊을수록 높고, 서 있는 적·엘리트가 그 등급으로 선다(보스는 그대로).
#[test]
fn deeper_regions_field_higher_tier_mobs() {
    // 0262: 등급의 차례는 판의 차례만(서막 숲은 첫 등급 — 아래 시험).
    for (i, def) in STAGES[..REGIONS].iter().enumerate() {
        if i > 0 {
            assert!(def.tier >= STAGES[i - 1].tier);
        }
        let (run, w) = StageRun::start(def);
        for e in &w.enemies {
            // 떼 마당(0244)은 한 등급 아래.
            let yard = run
                .horde_at
                .iter()
                .any(|p| vec2(e.pos.x - p.x, e.pos.z - p.z).length() < 0.05);
            assert_eq!(
                e.tier,
                if e.boss {
                    1
                } else if yard {
                    def.tier.saturating_sub(1).max(1)
                } else {
                    def.tier
                },
                "{}",
                def.find_prefix
            );
        }
    }
    assert_eq!(STAGES[1].tier, 2, "0116: the village is tier 2");
}

/// 0118 T2: 땅 위 지역만 하늘·달·반딧불·나무, 땅속은 달이 없고 달빛이 약하며 흙이 떨어진다. 땅속엔 천장 틈 빛줄기가 있다.
#[test]
fn regions_below_ground_have_no_moon_and_light_through_ceiling_cracks() {
    for def in STAGES {
        let e = def.env;
        let below = def.depth_m > 0;
        assert_eq!(e.moon, !below, "{}", def.find_prefix);
        assert_eq!(e.fireflies || e.trees, !below);
        if below {
            assert!(e.falling && e.moonlight < 1.0);
            let (run, _) = StageRun::start(def);
            assert!(
                run.level.marks_of(SHAFT_GLYPH).next().is_some(),
                "light comes from somewhere"
            );
        }
    }
}

/// 0118: 내려와 닿으면 오르는 길 곁이지만 바로 올라가지 않는다 — 한 번 벗어났다 다시 밟아야. 장치 없는 지역은 문이 열린 단계.
#[test]
fn arriving_does_not_bounce_back_and_the_way_up_works_after_leaving_it() {
    let t = Tuning::default();
    let (mut run, mut w) = StageRun::start(STAGES[1]);
    assert_eq!(run.phase, Phase::GateOpen, "no lever, no waves: open");
    run.arrive_from_above(&mut w);
    let up = run.up_at.unwrap();
    w.player.pos = up;
    w.step(&Actions::default(), &t);
    assert_eq!(
        run.tick(&mut w, 1.0 / 60.0),
        StageOut::Playing,
        "not right away"
    );
    w.player.pos = up + vec3(0.0, 0.0, -PASSAGE_ARM - 0.5);
    w.step(&Actions::default(), &t);
    run.tick(&mut w, 1.0 / 60.0);
    w.player.pos = up;
    w.step(&Actions::default(), &t);
    assert_eq!(run.tick(&mut w, 1.0 / 60.0), StageOut::Ascend);
}

/// 0118: 아래에서 올라오면 이 판에 이긴 문지기는 없고 바닥 길이 열린 채 — 쉬었다 쓰러져도 그대로.
#[test]
fn coming_back_up_finds_the_warden_gone_and_the_floor_open_even_after_a_fall() {
    let (mut run, mut w) = StageRun::start(STAGES[0]);
    run.arrive_from_below(&mut w);
    assert_eq!(run.phase, Phase::Down);
    assert!(run.boss.is_none() && w.enemies.iter().all(|e| !e.boss || e.field));
    assert!(!run.gate_closed);
    let d = run.down_at.unwrap();
    assert!(
        w.player.pos.distance(d) > PASSAGE_REACH,
        "beside the hole, not in it"
    );
    rest_now(&mut run, &mut w, 0);
    w.player.hp = 0;
    assert_eq!(run.tick(&mut w, 1.0 / 60.0), StageOut::Respawned);
    assert_eq!(run.phase, Phase::Down);
    assert!(w.enemies.iter().all(|e| !e.boss || e.field), "still gone");
}

/// 문 장치 곁에서 상호작용(0113).
fn pull_lever(run: &mut StageRun, w: &mut World) {
    let l = run.lever.expect("the sanctuary has a lever");
    w.player.pos = l + vec3(1.0, 0.0, 0.0);
    w.player.prev = w.player.pos;
    tick(run, w, Actions::default());
    tick(
        run,
        w,
        Actions {
            interact: true,
            ..Default::default()
        },
    );
}

/// 지도에 서 있는 보통 적의 수(엘리트 빼고).
/// 지도 표지의 보통 적 + 떼 마당(0244).
fn placed_count(run: &StageRun) -> usize {
    run.def
        .spawns
        .iter()
        .map(|(c, _)| run.level.marks_of(*c).count())
        .sum::<usize>()
        + run.horde_at.len()
}

/// 0113: 지도의 적은 처음부터 제자리에(알아차리기 전) — 보통 적은 표의 표지 수만큼, 엘리트는 표의 차례·성질대로.
#[test]
fn placed_enemies_stand_at_their_marks_from_the_start() {
    let (run, w) = StageRun::start(&sanctuary::DEF);
    let plain: Vec<_> = w
        .enemies
        .iter()
        .filter(|e| !e.boss && e.elite.is_none())
        .collect();
    assert_eq!(plain.len(), placed_count(&run));
    assert!(plain.len() >= 20, "a real zone: {}", plain.len());
    assert!(plain
        .iter()
        .all(|e| e.state == EState::Idle && e.home.is_some()));
    let elites: Vec<_> = w
        .enemies
        .iter()
        .filter_map(|e| e.elite.map(|a| (e.kind, a)))
        .collect();
    let want: Vec<_> = sanctuary::DEF.elites.iter().map(|e| (e.1, e.2)).collect();
    assert_eq!(elites, want);
    assert!(sanctuary::DEF.waves.is_empty(), "no waves in a normal zone");
}

/// 0113: 화로 곁은 처음부터 안전하다 — 서 있는 적이 화로 곁의 플레이어를 알아차리지 않는다(쉴 수 있다).
#[test]
fn every_hearth_has_room_around_it() {
    /// 화톳불 둘레를 비우는 거리(m) — 쉬는 거리 `REST_SAFE`보다 조금 넉넉히.
    const HEARTH_CLEAR: f32 = 10.5;
    // 2026-11-23(사장 "정원 깊은 곳, 화톳불과 적들이 너무 가까움" — 가시짐승이 화톳불에서 4.5m에 서 있었다): 서 있는 적·엘리트·떼는
    // 화톳불에서 `HEARTH_CLEAR` 밖에 둔다(쉬는 거리 `REST_SAFE`보다 넉넉히 — 쉬고 일어나 바로 싸움이 되지 않게).
    let mut close = Vec::new();
    for def in STAGES {
        let (run, w) = StageRun::start(def);
        for r in &run.rests {
            for e in w.enemies.iter().filter(|e| !e.boss) {
                let d = vec2(e.pos.x - r.x, e.pos.z - r.z).length();
                if d < HEARTH_CLEAR {
                    let cell = run.level.cell_of(e.pos);
                    close.push(format!("{} {:?} {cell:?} {d:.1}m", def.find_prefix, e.kind));
                }
            }
        }
    }
    assert!(close.is_empty(), "too near a hearth: {close:#?}");
}

#[test]
fn every_hearth_starts_safe_from_the_placed_enemies() {
    // 0118: 모든 지역.
    for def in STAGES {
        for i in 0..StageRun::start(def).0.rests.len() {
            let (mut run, mut w) = StageRun::start(def);
            // 쉬기 전에 곁에 잠깐 서 있는다(쉬면 적이 제자리로 돌아가 알아차림이 지워진다).
            w.player.pos = run.rests[i] + vec3(0.0, 0.0, 1.0);
            w.player.prev = w.player.pos;
            for _ in 0..10 {
                tick(&mut run, &mut w, Actions::default());
            }
            let woke: Vec<_> = w
                .enemies
                .iter()
                .filter(|e| !e.boss && e.state != EState::Idle)
                .map(|e| e.pos)
                .collect();
            assert!(woke.is_empty(), "hearth {i}: {woke:?} noticed");
            rest_now(&mut run, &mut w, i);
            assert!(run.rest_safe, "hearth {i} at {:?}", run.rests[i]);
            assert_eq!(run.rest_at.map(|r| r.0), Some(i));
        }
    }
}

/// 0113: 기록에 문이 열려 있으면 처음부터 열린 채(지름길) — 목표는 문.
#[test]
fn a_gate_opened_before_stays_open() {
    let (mut run, mut w) = StageRun::start(&sanctuary::DEF);
    run.set_gate_opened(&mut w, true);
    assert_eq!(run.phase, Phase::GateOpen);
    assert!(!run.gate_closed);
    assert!(!run.take_gate_new(), "nothing new to record");
    assert_eq!(run.goal(), run.level.gate.map(|(_, c)| c));
}

/// 시험용: 한 틱(월드 → 스테이지).
fn tick(run: &mut StageRun, w: &mut World, a: Actions) -> StageOut {
    w.step(&a, &Tuning::default());
    run.tick(w, 1.0 / 60.0)
}

fn rest_now(run: &mut StageRun, w: &mut World, i: usize) -> StageOut {
    w.player.pos = run.rests[i] + vec3(0.0, 0.0, 1.0);
    w.player.prev = w.player.pos;
    tick(
        run,
        w,
        Actions {
            interact: true,
            ..Default::default()
        },
    )
}

/// 입구 쪽 쉼터(시작 자리에서 가장 가까운 것).
fn entrance_rest(run: &StageRun) -> usize {
    let s = run.level.player_start;
    (0..run.rests.len())
        .min_by(|a, b| {
            run.rests[*a]
                .distance(s)
                .total_cmp(&run.rests[*b].distance(s))
        })
        .unwrap()
}

/// 0032: 성소 지도에 쉼터 둘(입구·문 앞), 곁에서 상호작용 = 체력·등잔 가득 + 다시 일어설 곳.
/// 0220(사장 "맨손으로 시작하되 바로 옆에 검이 떨어져 있어야 도감이 제대로 작동할 듯"): 첫 지역의 깨어난 자리 곁(걸을 수 있는
/// 바닥, 화로와 겹치지 않게)에 검이 떨어져 있고, 곧바로 주울 수 있다 — 주우면 그 표지(`START_SWORD`)가 나온다. 두 번 놓지 않는다.
#[test]
fn the_starting_sword_lies_by_the_waking_spot_and_can_be_picked_up() {
    let (mut run, mut w) = StageRun::start(STAGES[0]);
    run.intro = 0.0;
    run.lay_start_sword();
    run.lay_start_sword();
    assert_eq!(run.drops.len(), 1, "laid once");
    let p = run.drops[0].0;
    let start = run.level.player_start;
    let d = vec2(p.x - start.x, p.z - start.z).length();
    assert!((1.0..2.5).contains(&d), "right beside the start: {d}");
    let (x, z) = (
        (p.x / CELL + run.level.w as f32 * 0.5).floor() as usize,
        (p.z / CELL + run.level.h as f32 * 0.5).floor() as usize,
    );
    assert!(run.level.walkable(x, z), "on walkable floor");
    assert!(
        run.rests.iter().all(|r| r.distance(p) > 1.2),
        "not on the hearth"
    );
    w.player.pos = p;
    w.player.prev = p;
    w.interact = true;
    run.tick(&mut w, 0.016);
    assert_eq!(run.take_looted(), Some(START_SWORD));
    assert!(run.drops.is_empty());
}

/// 0226: 떨어진 아이템은 주워야 얻는다 — 내려앉기 전엔 못 줍고, **가방이 가득이면 못 줍는다**(바닥에 남는다, 버튼은 그대로
/// 점프·HUD가 까닭을 말한다). 자리가 나면 줍는다. 같은 자리에 떨어진 것은 옆으로 비킨다.
#[test]
fn a_fallen_item_is_picked_up_unless_the_bag_is_full() {
    use crate::items::{Base, Item};
    let (mut run, mut w) = StageRun::start(&sanctuary::DEF);
    run.intro = 0.0;
    let at = w.player.pos;
    let sword = Item::plain(Base::Weapon(crate::weapons::Id::Sword));
    run.drop_item(at, sword, false);
    run.drop_item(at, sword, false);
    assert_eq!(run.item_serial(), 2);
    assert!(
        run.item_drops[0].pos.distance(run.item_drops[1].pos) > 0.5,
        "side by side, not stacked"
    );
    run.tick(&mut w, 0.016);
    assert_eq!(run.near_item, None, "still falling");
    for _ in 0..40 {
        run.tick(&mut w, 0.016);
    }
    assert!(run.near_item.is_some());
    assert_eq!(run.near(), Some(Near::Pick));
    // 가득이면: 곁에 있어도 줍기가 아니다.
    run.bag_full = true;
    run.tick(&mut w, 0.016);
    assert_eq!(run.near_item, None);
    assert!(run.near_blocked);
    assert_eq!(run.near(), Some(Near::Full));
    assert!(!w.interact_here, "the button stays a jump");
    w.interact = true;
    run.tick(&mut w, 0.016);
    assert_eq!(run.take_item(), None);
    assert_eq!(run.item_drops.len(), 2, "left on the ground");
    // 자리가 났다.
    run.bag_full = false;
    w.interact = false;
    run.tick(&mut w, 0.016);
    assert!(w.interact_here);
    w.interact = true;
    run.tick(&mut w, 0.016);
    assert_eq!(run.take_item().map(|(it, _)| it), Some(sword));
    assert_eq!(run.take_item(), None, "taken once");
    assert_eq!(run.item_drops.len(), 1);
    // 발치에 내려놓은 것은 한 번 곁을 떠나야 줍는다(쉬기를 가리지 않는다 · 도로 줍지 않는다).
    run.item_drops.clear();
    w.interact = false;
    run.drop_item(at, sword, true);
    for _ in 0..40 {
        run.tick(&mut w, 0.016);
    }
    assert_eq!(run.near_item, None, "just put down");
    assert!(!run.near_blocked);
    w.player.pos = at + Vec3::X * (FIND_REACH + 0.5);
    run.tick(&mut w, 0.016);
    w.player.pos = at;
    run.tick(&mut w, 0.016);
    assert_eq!(
        run.near_item,
        Some(0),
        "back again — an item like any other"
    );
    // 기록에서 되놓은 것은 바로 주울 수 있다.
    run.item_drops.clear();
    run.lay_item(at, sword);
    run.tick(&mut w, 0.016);
    assert_eq!(run.near_item, Some(0));
}

/// 0226: 떨굼은 걸을 수 있는 땅에만 놓인다 — 벽 속을 겨누면 떨군 자리 쪽으로 물러나고, 줄 위에 땅이 없으면 가장 가까운
/// 땅 칸으로. 땅이면 그대로.
#[test]
fn drops_land_only_on_the_floor() {
    let (run, w) = StageRun::start(&sanctuary::DEF);
    let lv = &run.level;
    let start = w.player.pos;
    assert!(lv.on_floor(start));
    assert_eq!(lv.floor_toward(start, start), start, "already on the floor");
    // 가장 가까운 벽 칸의 가운데를 겨눈다.
    let (sx, sz) = lv.cell_of(start).unwrap();
    let wall = (0..lv.h)
        .flat_map(|z| (0..lv.w).map(move |x| (x, z)))
        .filter(|&(x, z)| !lv.walkable(x, z))
        .min_by_key(|&(x, z)| x.abs_diff(sx) + z.abs_diff(sz))
        .unwrap();
    let into = lv.at(wall.0, wall.1);
    assert!(!lv.on_floor(into));
    let got = lv.floor_toward(start, into);
    assert!(lv.on_floor(got), "pulled back onto the floor");
    assert!(got.distance(start) <= into.distance(start) + 0.01);
    // 떨군 자리도 벽 속이면: 가장 가까운 땅 칸.
    let lost = lv.floor_toward(into, into);
    assert!(lv.on_floor(lost));
    assert!(vec2(lost.x - into.x, lost.z - into.z).length() < CELL * 2.0);
}

/// 0226: 가방이 가득이면 깨어난 자리의 검(아직 없는 바탕)도 못 줍는다 — 자리가 나면 줍는다.
#[test]
fn a_full_bag_also_holds_back_the_starting_sword() {
    let (mut run, mut w) = StageRun::start(&sanctuary::DEF);
    run.intro = 0.0;
    run.drops.push((w.player.pos, START_SWORD, DROP_SETTLE));
    run.bag_full = true;
    run.start_block = true;
    run.tick(&mut w, 0.016);
    assert_eq!(run.near_drop, None);
    assert_eq!(run.near(), Some(Near::Full));
    run.bag_full = false;
    run.tick(&mut w, 0.016);
    assert_eq!(run.near_drop, Some(0));
}

/// 0226: 가방이 가득일 때 상자의 것 — 아직 없는 바탕(칸이 든다)은 못 줍고, 이미 가진 것(잔불이 된다)은 줍는다.
#[test]
fn a_full_bag_holds_back_only_the_chest_loot_that_needs_a_slot() {
    let (mut run, mut w) = StageRun::start(&sanctuary::DEF);
    run.intro = 0.0;
    let at = w.player.pos;
    run.drops.push((at, 1, DROP_SETTLE));
    run.bag_full = true;
    run.chest_block = 1 << 1;
    run.tick(&mut w, 0.016);
    assert_eq!(run.near_drop, None);
    assert_eq!(run.near(), Some(Near::Full));
    run.chest_block = 0;
    run.tick(&mut w, 0.016);
    assert_eq!(run.near_drop, Some(0), "embers need no room");
    assert!(!run.near_blocked);
}

#[test]
fn a_settled_drop_takes_the_interact_press_before_a_nearby_chest() {
    let (mut run, mut w) = StageRun::start(&sanctuary::DEF);
    w.player.pos = run.chest.at[1];
    run.drops.push((w.player.pos, 0, DROP_SETTLE));

    run.tick(&mut w, 0.016);
    assert_eq!(run.near(), Some(Near::Pick));
    assert!(w.interact_here);

    w.interact = true;
    run.tick(&mut w, 0.016);
    assert_eq!(run.take_looted(), Some(0));
    assert_eq!(run.take_opened(), None);
    assert_eq!(run.near(), Some(Near::Open));

    run.tick(&mut w, 0.016);
    assert_eq!(run.take_opened(), Some(1));
    assert_eq!(run.take_looted(), None);
}

#[test]
fn a_chest_opens_once_with_the_interact_button_and_stays_open_from_the_record() {
    let (mut run, mut w) = StageRun::start(&sanctuary::DEF);
    assert_eq!(
        run.chest.at.len(),
        sanctuary::DEF.chest_loot.len(),
        "loot per chest"
    );
    run.intro = 0.0;
    let c = run.chest.at[1];
    w.player.pos = c + vec3(0.0, 0.0, 1.2);
    w.player.prev = w.player.pos;
    run.tick(&mut w, 0.016);
    assert_eq!(run.chest.near, Some(1));
    assert!(w.interact_here, "the jump button opens it");
    w.interact = true;
    run.tick(&mut w, 0.016);
    assert_eq!(run.take_opened(), Some(1));
    assert_eq!(run.take_opened(), None, "taken once");
    w.interact = true;
    run.tick(&mut w, 0.016);
    assert_eq!(run.take_opened(), None, "an open chest stays open");
    assert_eq!(run.chest.near, None);
    // 0131: 열면 얻는 것이 아니라 상자 앞 바닥에 떨어진다 — 내려앉기 전엔 못 줍고, 주우면 그 상자의 것.
    assert_eq!(run.drops.len(), 1);
    assert!(
        run.drops[0].0.distance(c) > 1.0,
        "out in front of the chest"
    );
    assert_eq!(run.take_looted(), None, "not taken by opening");
    assert!(
        run.drops[0].0.distance(w.player.pos) > 0.6,
        "not under the wanderer's feet"
    );
    w.player.pos = run.drops[0].0;
    w.interact = false;
    run.tick(&mut w, 0.016);
    assert_eq!(run.near_drop, None, "still flying");
    for _ in 0..40 {
        run.tick(&mut w, 0.016);
    }
    assert_eq!(run.near_drop, Some(0));
    w.interact = true;
    run.tick(&mut w, 0.016);
    assert_eq!(run.take_looted(), Some(1));
    assert!(run.drops.is_empty());
    // 기록에서 연 상자는 새 판에서도 열려 있다.
    let (mut run, _) = StageRun::start(&sanctuary::DEF);
    run.set_opened(&[0, 9]);
    assert_eq!(run.chest.open, vec![true, false, false, false]);
}

/// 0105·0106 → 0123: 숨은 물건 넷(등잔 하나 · 한 모금 하나 · 종소리 조각 둘 — 덜 후하게) + 덧옷 둘(0176) + 숫돌 하나(0180 → 0308 조각)는 걸어서 닿는 바닥에 있고,
/// 점프 버튼으로 한 번 줍고, 기록의 것은 새 판에 없다.
#[test]
fn hidden_finds_are_reachable_picked_once_and_gone_from_the_record() {
    let (mut run, mut w) = StageRun::start(&sanctuary::DEF);
    let kinds: Vec<Find> = run.hidden.list.iter().map(|f| f.1).collect();
    assert_eq!(
        kinds,
        vec![
            Find::Lamp,
            Find::Sip,
            Find::Shard,
            Find::Shard,
            Find::Garb,
            Find::Garb,
            Find::Stone
        ]
    );
    let ids: Vec<&str> = run.hidden.list.iter().map(|f| f.2.as_str()).collect();
    assert_eq!(
        ids,
        vec![
            "sanctuary.lamp.0",
            "sanctuary.sip.0",
            "sanctuary.shard.0",
            "sanctuary.shard.1",
            "sanctuary.garb.0",
            "sanctuary.garb.1",
            "sanctuary.stone.0"
        ]
    );
    for (p, _, id) in &run.hidden.list {
        // `Level::at`의 거꾸로.
        let cell = (
            (p.x / CELL + run.level.w as f32 * 0.5 - 0.5).round() as usize,
            (p.z / CELL + run.level.h as f32 * 0.5 - 0.5).round() as usize,
        );
        assert_eq!(run.level.at(cell.0, cell.1), vec3(p.x, 0.0, p.z));
        assert!(run.level.walkable(cell.0, cell.1), "{id} on a floor");
    }
    run.intro = 0.0;
    let (p, kind, id) = run.hidden.list[1].clone();
    w.player.pos = p + vec3(0.0, 0.0, 1.0);
    w.player.prev = w.player.pos;
    run.tick(&mut w, 0.016);
    assert_eq!(run.hidden.near, Some(1));
    assert!(w.interact_here, "the jump button picks it up");
    w.interact = true;
    run.tick(&mut w, 0.016);
    assert_eq!(run.take_picked(), Some((kind, id.clone())));
    assert_eq!(run.take_picked(), None, "taken once");
    w.interact = true;
    run.tick(&mut w, 0.016);
    assert_eq!(run.take_picked(), None, "gone after picking");
    let (mut run, _) = StageRun::start(&sanctuary::DEF);
    run.set_found(&[id, "elsewhere.sip.0".to_string()]);
    assert_eq!(
        run.hidden.found,
        vec![false, true, false, false, false, false, false]
    );
}

/// 0105(lore CANON 0101): 처음 이긴 문지기의 핵은 다가오면 스스로 방랑자 쪽으로 온다. 그다음 판부터는 그 자리에 있다.
#[test]
fn the_first_core_drifts_to_the_wanderer_later_ones_wait() {
    for first in [true, false] {
        let (mut run, mut w) = StageRun::start(&sanctuary::DEF);
        run.intro = 0.0;
        run.first_core = first;
        let c0 = w.player.pos + vec3(3.0, 0.0, 0.0);
        run.core = Some(c0);
        run.phase = Phase::Core;
        for _ in 0..30 {
            run.tick(&mut w, 1.0 / 60.0);
        }
        let moved = run.core.map_or(0.0, |c| c.distance(c0));
        if first {
            assert!(moved > 0.5, "the first core comes to you ({moved})");
        } else {
            assert!(moved < 1e-4, "later cores wait");
        }
    }
}

#[test]
fn resuming_from_a_record_stands_at_that_rest_site_with_the_same_progress() {
    // 문 앞 쉼터에서 쉰 기록(문이 열린 뒤) → 새 판에서 이어하기 = 그 쉼터 곁, 문은 열려 있다.
    let (mut run, mut w) = StageRun::start(&sanctuary::DEF);
    let last = run.rests.len() - 1;
    run.resume(
        &mut w,
        crate::save::RunAt {
            rest: last,
            gate_open: true,
            ..Default::default()
        },
    );
    assert_eq!(run.phase, Phase::GateOpen);
    assert!(!run.gate_closed);
    assert_eq!(run.intro, 0.0, "no opening story when continuing");
    let at = run.rests[last];
    assert!(vec2(w.player.pos.x - at.x, w.player.pos.z - at.z).length() < 2.0);
    assert_eq!(
        run.run_at(),
        Some(crate::save::RunAt {
            rest: last,
            gate_open: true,
            ..Default::default()
        })
    );
    // 서 있는 적은 쉼터에서 다시 섰다(0113).
    assert_eq!(
        w.enemies
            .iter()
            .filter(|e| !e.boss && e.elite.is_none())
            .count(),
        placed_count(&run)
    );
    assert!(
        run.gate_opened,
        "an old run record moves the open gate into the record"
    );
    assert!(run.take_gate_new());
    // 입구 쉼터·물결 전 기록이면 입구 단계.
    let (mut run, mut w) = StageRun::start(&sanctuary::DEF);
    run.resume(
        &mut w,
        crate::save::RunAt {
            rest: 0,
            gate_open: false,
            ..Default::default()
        },
    );
    assert_eq!(run.phase, Phase::Entrance);
    assert!(run.gate_closed);
    // 지도에 없는 쉼터 번호면 아무것도 하지 않는다(처음부터).
    let (mut run, mut w) = StageRun::start(&sanctuary::DEF);
    run.resume(
        &mut w,
        crate::save::RunAt {
            rest: 99,
            gate_open: true,
            ..Default::default()
        },
    );
    assert_eq!(run.phase, Phase::Entrance);
    assert_eq!(run.run_at(), None);
}

#[test]
fn resting_refills_and_marks_the_rest_site() {
    let (mut run, mut w) = StageRun::start(&sanctuary::DEF);
    assert_eq!(run.rests.len(), 3, "gate, root hollow, entrance");
    let i = entrance_rest(&run);
    w.player.hp = 10;
    w.player.flask = 0;
    rest_now(&mut run, &mut w, i);
    assert_eq!(run.near_rest, Some(i));
    assert_eq!((w.player.hp, w.player.flask), (PLAYER_HP, FLASK_CHARGES));
    assert_eq!(run.rest_at, Some((i, Phase::Entrance)));
}

/// 0171: 방랑자는 화로 곁에서 깨어난다 — 시작 자리는 가장 가까운 쉼터의 곁(몇 걸음)이되 쉬는 거리 바로 밖이고
/// (일어나자마자 "쉬기"가 뜨지 않게), 깨어 있을 적이 볼 수 없는 자리다.
#[test]
fn the_wanderer_wakes_beside_a_hearth() {
    let (run, w) = StageRun::start(&sanctuary::DEF);
    let at = w.player.pos;
    let near = run
        .rests
        .iter()
        .map(|r| r.distance(at))
        .fold(f32::MAX, f32::min);
    assert!(near > REST_REACH && near < 4.0, "{near}");
    assert_eq!(run.near(), None, "nothing to press on waking");
    let foe = w
        .enemies
        .iter()
        .map(|e| e.pos.distance(at))
        .fold(f32::MAX, f32::min);
    assert!(foe > REST_SAFE, "no one stands over the sleeper: {foe}");
}

/// 0171: 꺼진 화로 — 시작 자리에서 가장 가까운 쉼터가 꺼져 있다가, **거기서** 처음 쉴 때 불이 붙는다(한 번).
/// 다른 화로에서 쉬어도 그 화로는 꺼진 채다. 끄지 않은 판(옛 기록)에는 아무 일도 없다.
#[test]
fn the_cold_hearth_lights_when_first_rested_at() {
    let (mut run, mut w) = StageRun::start(&sanctuary::DEF);
    let home = entrance_rest(&run);
    // 끄지 않았으면 쉬어도 불 붙는 일은 없다.
    rest_now(&mut run, &mut w, home);
    assert!(run.level.cold.is_none() && !run.take_kindled());
    let (mut run, mut w) = StageRun::start(&sanctuary::DEF);
    run.chill_hearth();
    assert_eq!(
        run.level.cold,
        Some(run.rests[home]),
        "the one by the start"
    );
    // 다른 화로에서 쉰다: 그대로 꺼져 있다.
    let other = (0..run.rests.len()).find(|&i| i != home).unwrap();
    for e in &mut w.enemies {
        e.state = EState::Dead;
    }
    rest_now(&mut run, &mut w, other);
    assert!(run.take_rested() && !run.take_kindled());
    assert!(run.level.cold.is_some());
    // 그 화로에서 쉰다: 불이 붙는다 — 한 번만 알린다.
    rest_now(&mut run, &mut w, home);
    assert!(run.take_rested() && run.take_kindled());
    assert_eq!(run.level.cold, None);
    rest_now(&mut run, &mut w, home);
    assert!(!run.take_kindled(), "lit stays lit");
}

/// 0171 종소리의 길 안내: 닫힌 문의 장치를 찾는 동안에만 종소리가 온 곳이 있다 — 장치를 당기면(문이 열리면) 갈 곳이 맡는다.
#[test]
fn the_bell_calls_from_the_lever_until_the_gate_opens() {
    let (mut run, mut w) = StageRun::start(&sanctuary::DEF);
    assert_eq!(run.bell_from(), run.lever);
    assert!(run.bell_from().is_some() && run.goal().is_none());
    pull_lever(&mut run, &mut w);
    assert_eq!(run.bell_from(), None);
    assert!(run.goal().is_some());
}

/// 0032: 깨어 있는 적이 `REST_SAFE` 안이면 쉴 수 없다(잠든 문지기는 괜찮다).
#[test]
fn you_cannot_rest_with_an_awake_enemy_close() {
    let (mut run, mut w) = StageRun::start(&sanctuary::DEF);
    let i = entrance_rest(&run);
    w.spawn(Kind::Husk, run.rests[i] + vec3(3.0, 0.0, 0.0));
    w.player.hp = 10;
    rest_now(&mut run, &mut w, i);
    assert!(!run.rest_safe);
    assert_eq!(run.rest_at, None);
    assert_eq!(w.player.hp, 10);
}

/// 0032 → 0113: 쉰 뒤 쓰러지면 그 쉼터에서 — 가득 찬 채, 서 있는 적은 다시 서고(소울 화톳불), 이 판에 쓰러뜨린 엘리트는
/// 다시 서지 않는다, 문지기는 잠든 채.
#[test]
fn falling_after_a_rest_rises_there_and_the_zone_stands_again_but_not_downed_elites() {
    let (mut run, mut w) = StageRun::start(&sanctuary::DEF);
    let i = entrance_rest(&run);
    rest_now(&mut run, &mut w, i);
    // 보통 적 둘과 첫 엘리트를 쓰러뜨린다.
    let mut down = 0;
    for e in w
        .enemies
        .iter_mut()
        .filter(|e| !e.boss && e.elite.is_none())
    {
        e.state = EState::Dead;
        down += 1;
        if down == 2 {
            break;
        }
    }
    let first = w.enemies.iter().position(|e| e.elite.is_some()).unwrap();
    w.enemies[first].state = EState::Dead;
    tick(&mut run, &mut w, Actions::default());
    w.player.hp = 0;
    w.player.flask = 0;
    assert_eq!(
        tick(&mut run, &mut w, Actions::default()),
        StageOut::Respawned
    );
    assert_eq!(run.phase, Phase::Entrance);
    assert!(w.player.pos.distance(run.rests[i]) < REST_REACH);
    assert_eq!((w.player.hp, w.player.flask), (PLAYER_HP, FLASK_CHARGES));
    let plain = w
        .enemies
        .iter()
        .filter(|e| e.alive() && !e.boss && e.elite.is_none())
        .count();
    assert_eq!(plain, placed_count(&run), "everyone stands again");
    assert_eq!(
        w.enemies.iter().filter(|e| e.elite.is_some()).count(),
        sanctuary::DEF.elites.len() - 1,
        "the downed elite stays down this run"
    );
    assert_eq!(w.enemies[run.boss.unwrap()].state, EState::Dormant);
    assert!(run.gate_closed);
}

/// 0112 → 0113: 엘리트를 처음 쓰러뜨리면 잔불을 더 흩고 앱에 한 번 알린다 — 기록에 있으면(다음 판) 덤은 없다.
/// 한 틱에 여럿이 쓰러져도(수류탄) 다 센다.
#[test]
fn elites_pay_extra_the_first_time_only() {
    let first_drop = |beaten: &[String]| {
        let (mut run, mut w) = StageRun::start(&sanctuary::DEF);
        run.set_beaten(beaten);
        for e in w.enemies.iter_mut().filter(|e| e.elite.is_some()) {
            e.state = EState::Dead;
        }
        w.drops.clear();
        tick(&mut run, &mut w, Actions::default());
        let extra = w.drops.iter().map(|d| d.value).sum::<u32>();
        (run.take_elites_new(), extra)
    };
    let (news, extra) = first_drop(&[]);
    assert_eq!(news.len(), sanctuary::DEF.elites.len());
    assert_eq!(news[0], elite_id("sanctuary", 0));
    // 쓰러진 적의 제 잔불은 두 판이 같다 — 차이가 처음 덤.
    let (again, plain) = first_drop(&news);
    assert!(again.is_empty(), "the first-time bonus is once");
    assert_eq!(
        extra - plain,
        crate::tuning::ELITE_FIRST_EMBERS * news.len() as u32
    );
}

/// 0032 → 0113: 문을 연 뒤 문 앞 쉼터에서 쉬었으면 결투에서 쓰러져도 문 앞부터 — 문은 열려 있고, 문지기는 잠든 채 가득.
#[test]
fn falling_in_the_duel_after_the_gate_rest_restarts_the_duel_only() {
    let (mut run, mut w) = StageRun::start(&sanctuary::DEF);
    pull_lever(&mut run, &mut w);
    assert_eq!(run.phase, Phase::GateOpen);
    // 문 앞 쉼터 = 문에 가장 가까운 것.
    let gc = run.level.gate.unwrap().1;
    let gate_rest = (0..run.rests.len())
        .min_by(|a, b| {
            run.rests[*a]
                .distance(gc)
                .total_cmp(&run.rests[*b].distance(gc))
        })
        .unwrap();
    rest_now(&mut run, &mut w, gate_rest);
    assert_eq!(run.rest_at, Some((gate_rest, Phase::GateOpen)));
    // 성소로 → 깨어남 → 결투.
    let (g, _) = run.level.gate.unwrap();
    w.player.pos = vec3(g.center().x, w.player.pos.y, g.min.z - 3.0);
    for _ in 0..((WAKE_TIME * 60.0) as usize + 4) {
        w.player.hp = PLAYER_HP;
        tick(&mut run, &mut w, Actions::default());
    }
    assert_eq!(run.phase, Phase::Duel);
    let b = run.boss.unwrap();
    w.enemies[b].hp = 30;
    w.player.hp = 0;
    assert_eq!(
        tick(&mut run, &mut w, Actions::default()),
        StageOut::Respawned
    );
    assert_eq!(run.phase, Phase::GateOpen);
    assert!(!run.gate_closed);
    let boss = &w.enemies[run.boss.unwrap()];
    assert_eq!((boss.hp, boss.state), (boss.max_hp, EState::Dormant));
    assert!(w.player.pos.distance(run.rests[gate_rest]) < REST_REACH);
}

#[test]
fn falling_ends_the_stage() {
    let t = Tuning::default();
    let (mut run, mut w) = StageRun::start(&sanctuary::DEF);
    w.player.hp = 0;
    w.step(&Actions::default(), &t);
    assert_eq!(run.tick(&mut w, 1.0 / 60.0), StageOut::Defeated);
}

/// 떼 마당의 무리는 실 구덩이 안에 서지 않는다(지역마다 — 구덩이 칸은 지도로는 걸을 수 있는 바닥이고 막는 것은 월드의 상자라,
/// 마당이 그 위에 서면 무리가 구덩이 안에 갇혔다). 다리가 눕는 칸도 구덩이다(내려앉으면 열린다).
#[test]
fn no_horde_stands_inside_a_thread_pit() {
    for (i, def) in STAGES[..REGIONS].iter().enumerate() {
        let (run, w) = StageRun::start(def);
        let half = CELL * 0.5 + 0.5;
        for p in &run.horde_at {
            for pit in &w.seam.pits {
                assert!(
                    (p.x - pit.x).abs() >= half || (p.z - pit.z).abs() >= half,
                    "stage {i}: a horde spot {p:?} stands in the pit at {pit:?}"
                );
            }
        }
        for y in &run.yards {
            for pit in &w.seam.pits {
                assert!(
                    (y.center.x - pit.x).abs() >= half || (y.center.z - pit.z).abs() >= half,
                    "stage {i}: a yard's pile {:?} lies in the pit at {pit:?}",
                    y.center
                );
            }
        }
    }
}

/// 0262: 서막 숲은 지역 표의 끝 — 판의 차례(앞의 `REGIONS`개) 밖이고 그것 하나뿐. 문지기·핵·문·장치·화로·상자·숨은 물건·새긴 돌·
/// 엘리트·떼 마당·내려가는·오르는 길이 없다(기록 키를 늘리지 않는다). 땅 위·첫 등급, 끝의 표지(`E`)가 있다.
#[test]
fn the_prologue_forest_sits_at_the_end_outside_the_run_order() {
    assert_eq!(STAGES.len(), REGIONS + 1);
    assert_eq!(PROLOGUE, REGIONS);
    for (i, def) in STAGES.iter().enumerate() {
        assert_eq!(def.prologue, i == PROLOGUE, "{}", def.find_prefix);
    }
    let def = STAGES[PROLOGUE];
    let (run, w) = StageRun::start(def);
    assert!(run.boss.is_none() && w.enemies.iter().all(|e| !e.boss || e.field));
    assert!(run.rests.is_empty() && run.chest.at.is_empty() && run.hidden.list.is_empty());
    assert!(run.stones.is_empty() && run.lever.is_none());
    assert!(run.level.gate.is_none());
    // 0265: 숲 끝의 무너진 아치 — 표지 너머, 설주 둘만 막는다(가운데는 지나간다).
    let arch = run.level.arch().expect("the ruined arch");
    assert!(
        arch.z < run.exit_at.unwrap().z,
        "the arch is beyond the mark"
    );
    let jambs = w
        .obstacles
        .iter()
        .filter(|b| (b.center().z - arch.z).abs() < 1.0)
        .count();
    assert_eq!(jambs, 2);
    assert!(
        w.obstacles
            .iter()
            .all(|b| !(b.min.x..=b.max.x).contains(&arch.x)
                || !(b.min.z..=b.max.z).contains(&arch.z)),
        "the way through is open"
    );
    assert!(run.down_at.is_none() && run.up_at.is_none() && run.horde_at.is_empty());
    assert!(def.elites.is_empty() && def.chest_loot.is_empty() && def.boss_charm.is_none());
    assert_eq!((def.depth_m, def.tier), (0, 1));
    assert!(run.exit_at.is_some(), "the way out of the wood");
    // 잔재 둘(해 보는 상대) — 끈이 짧다.
    assert_eq!(w.enemies.len(), 2);
    assert!(w
        .enemies
        .iter()
        .all(|e| e.leash == crate::tuning::PROLOGUE_LEASH));
    // 숲 끝은 깨어난 자리에서 멀다(북쪽) — 짧지만 걸어 나오는 길.
    let (start, exit) = (run.level.player_start, run.exit_at.unwrap());
    assert!(exit.z < start.z - 40.0, "{start:?} → {exit:?}");
}

/// 2026-11-22(사장 "숲의 각종 지형을 그냥 통과할수 있는 버그"): 숲은 벽(`#`) 없이 바위 단(빈칸)으로 두른다 — 빈칸이 막지 않아
/// 나무·바위 단을 걸어 지났다. 깨어난 자리에서 사방으로 오래 걸어도(뛰어도) 늘 걸을 수 있는 칸 위에 있다.
#[test]
fn the_forest_edges_stop_the_wanderer() {
    let t = Tuning::default();
    for dir in [
        vec2(1.0, 0.0),
        vec2(-1.0, 0.0),
        vec2(0.0, 1.0),
        vec2(0.7, -0.7),
        vec2(-0.7, -0.7),
    ] {
        let (run, mut w) = StageRun::start(STAGES[PROLOGUE]);
        w.unhurt = true;
        for i in 0..60 * 8 {
            let a = Actions {
                move_dir: dir,
                jump: i % 40 == 0,
                ..Actions::default()
            };
            w.step(&a, &t);
            let (x, z) = run.level.cell_of(w.player.pos).expect("on the map");
            assert!(
                run.level.walkable(x, z),
                "walked onto a blank cell ({x},{z}) going {dir:?}"
            );
        }
    }
}

/// 0262: 숲에서는 입구 단계 그대로 — 목표는 "종소리를 따라가라", 종소리는 숲 끝의 표지에서(갈 곳의 빛기둥은 없다 — 종소리가 맡는다).
/// 표지를 밟으면 `Onward`(앱이 "성소에 들다"를 연다). 시작 자리 곁에서는 아니다.
#[test]
fn the_forest_bell_rings_from_its_end_and_stepping_there_goes_onward() {
    let (mut run, mut w) = StageRun::start(STAGES[PROLOGUE]);
    assert_eq!(run.phase, Phase::Entrance);
    let want: Tr = |s| s.obj_follow_bell;
    assert_eq!(
        run.objective.map(crate::i18n::tr),
        Some(crate::i18n::tr(want))
    );
    assert_eq!(run.bell_from(), run.exit_at);
    assert_eq!(run.goal(), None);
    w.enemies.clear();
    for _ in 0..30 {
        assert_eq!(
            tick(&mut run, &mut w, Actions::default()),
            StageOut::Playing
        );
    }
    let exit = run.exit_at.unwrap();
    // 표지 둘레를 비껴(옆으로 4m) 표지 줄을 넘어도 — 아치 쪽으로 가는 길은 다 걸린다(2026-11-23 사장 "트리거 안 되고 지나가는 스팟").
    let (mut side, mut ws) = StageRun::start(STAGES[PROLOGUE]);
    ws.enemies.clear();
    ws.player.pos = exit + vec3(4.0, 0.0, 1.0);
    ws.player.prev = ws.player.pos;
    assert_eq!(
        tick(&mut side, &mut ws, Actions::default()),
        StageOut::Playing
    );
    ws.player.pos = exit + vec3(4.0, 0.0, -0.2);
    ws.player.prev = ws.player.pos;
    assert_eq!(
        tick(&mut side, &mut ws, Actions::default()),
        StageOut::Onward
    );
    w.player.pos = exit + vec3(0.0, 0.0, 1.0);
    w.player.prev = w.player.pos;
    assert_eq!(tick(&mut run, &mut w, Actions::default()), StageOut::Onward);
}

/// 0262: 숲에서 쓰러지면(쉼터가 없다) 끝 장면이 아니라 깨어난 자리에서 가득 찬 채 다시 선다 — 잔재도 제자리에.
#[test]
fn falling_in_the_forest_rises_again_at_the_waking_spot() {
    let (mut run, mut w) = StageRun::start(STAGES[PROLOGUE]);
    let start = run.level.player_start;
    let homes: Vec<Vec3> = w.enemies.iter().map(|e| e.pos).collect();
    w.player.pos = start + vec3(0.0, 0.0, -20.0);
    w.enemies[0].pos += vec3(3.0, 0.0, 0.0);
    w.player.hp = 0;
    assert_eq!(run.tick(&mut w, 1.0 / 60.0), StageOut::Respawned);
    assert_eq!(w.player.pos, start);
    assert_eq!(w.player.hp, w.player.max_hp);
    let now: Vec<Vec3> = w.enemies.iter().map(|e| e.pos).collect();
    assert_eq!(now, homes, "the remnants stand at home again");
}

/// 0262: 성소에 닿는 자리(`A`)는 입구 폐허의 남쪽 가장자리 바닥 — 그 아래 줄은 벽이다. 닿으면 거기서 북쪽(성소 쪽)을 보고, 시작 이야기·
/// 카드는 없다(이름은 장면이 보인다). 새 글자를 더해도 성소의 번호 있는 것들(상자·화로·숨은 물건·장치·시작·문지기)의 자리와 차례는
/// 그대로다 — 기록의 상자 번호·숨은 물건 이름·쉰 화로 번호가 가리키는 것이 바뀌지 않게.
#[test]
fn the_sanctuary_arrival_mark_keeps_the_numbering_of_everything_else() {
    let (mut run, mut w) = StageRun::start(&sanctuary::DEF);
    let lv = &run.level;
    let at = lv.marks_of(ARRIVE_GLYPH).collect::<Vec<_>>();
    assert_eq!(at.len(), 1);
    let (x, z) = lv.cell_of(at[0]).unwrap();
    assert!(lv.walkable(x, z) && lv.cell(x, z + 1) == b'#', "south edge");
    let cells = |g: char| -> Vec<(usize, usize)> {
        lv.marks_of(g).map(|p| lv.cell_of(p).unwrap()).collect()
    };
    // 0262 전의 지도에서 잰 자리(위에서부터 차례 = 기록 번호).
    let before: [(char, &[(usize, usize)]); 10] = [
        ('C', &[(40, 17), (2, 18), (34, 29), (2, 49)]),
        ('R', &[(30, 14), (8, 47), (25, 59)]),
        ('F', &[(40, 26)]),
        ('H', &[(26, 1)]),
        ('K', &[(16, 1), (1, 32)]),
        ('M', &[(4, 17), (3, 47)]),
        ('O', &[(35, 22)]),
        ('V', &[(2, 13)]),
        ('W', &[(21, 6)]),
        ('D', &[(21, 3)]),
    ];
    for (g, want) in before {
        assert_eq!(cells(g), want.to_vec(), "{g}");
    }
    assert_eq!(lv.cell_of(lv.player_start), Some((24, 60)));
    run.arrive_from_prologue(&mut w);
    assert_eq!(w.player.pos, at[0]);
    assert_eq!(w.player.facing, std::f32::consts::PI);
    assert_eq!((run.intro, run.card.is_none()), (0.0, true));
}

/// 0267(사장 "화톳불이랑 그냥 조명 불이랑 구분이 안 됨"): 쉬는 곳(`R`)은 땅에 놓인 화톳불, 조명(`b`)은 받침 위의 화로 — 같은 자리에 둘이
/// 겹치지 않고, 쉬는 곳의 빛이 더 넓다.
#[test]
fn rest_hearths_and_lamps_are_different_props() {
    for def in STAGES.iter() {
        let (run, _) = StageRun::start(def);
        for r in &run.rests {
            let here: Vec<PropKind> = run
                .level
                .props
                .iter()
                .filter(|p| vec2(p.pos.x - r.x, p.pos.z - r.z).length() < 0.1)
                .map(|p| p.kind)
                .collect();
            assert_eq!(here, vec![PropKind::Hearth], "{}", def.find_prefix);
        }
        let hearths = run
            .level
            .props
            .iter()
            .filter(|p| p.kind == PropKind::Hearth)
            .count();
        assert_eq!(hearths, run.rests.len(), "{}", def.find_prefix);
    }
    assert!(HEARTH_LIGHT_R > 7.0);
}

/// 필드 보스(0270 D)를 찾는다.
fn field_boss(w: &World) -> Option<&crate::enemy::Enemy> {
    // 기억의 자리의 기억(0392 9절 8)은 필드 보스의 길을 빌릴 뿐이다 — 세지 않는다.
    w.enemies.iter().find(|e| e.field && e.memory.is_none())
}

/// 필드 보스가 있는 지역(0270 D 성소 — 고요한 사슴 · 0349 떠난 마을 — 집 진 집게 · 0351 잔뿌리의 정원 — 씨앗 굴리기 ·
/// 0352 멈추지 않는 갱도 — 고인 물의 뱀장어 · 0384 울림이 머무는 곳 — 소리 삼키는 달팽이 · 0386 뿌리의 안쪽 — 뿌리 뜯는 굴벌레 ·
/// 0388 빈 자리 — 실 먹는 좀벌레).
const FIELDED: [usize; 8] = [0, 1, 2, 3, 4, 5, 6, 7];

/// 0270 D · 0349 · 0351 · 0352 · 0384 · 0386: 성소 · 떠난 마을 · 잔뿌리의 정원 · 멈추지 않는 갱도 · 울림이 머무는 곳 · 뿌리의 안쪽에 필드 보스가 있다 — 지도의
/// `Q` 자리에 엎드려 기다린다(잠든 채: 맞지도 락온에 잡히지도 않는다). 소리 삼키는 달팽이만 `Q` 곁의 울림판 가운데에 앉아 엎드린다.
/// 다른 지역에는 표도 지도 글자도 없다. 문지기의 셈(번호 0·깨어남·핵)은 그대로다.
#[test]
fn the_first_four_regions_field_a_boss_lying_at_its_mark() {
    for (i, def) in STAGES.iter().enumerate() {
        let (run, w) = StageRun::start(def);
        let marks = run.level.marks_of(FIELD_GLYPH).count();
        assert_eq!(marks, def.field.is_some() as usize, "stage {i}");
        assert_eq!(def.field.is_some(), FIELDED.contains(&i), "stage {i}");
        assert_eq!(field_boss(&w).is_some(), FIELDED.contains(&i), "stage {i}");
        // 문지기는 그대로 번호 0(서막 숲에는 없다).
        if let Some(b) = run.boss {
            assert!(w.enemies[b].boss && !w.enemies[b].field);
        }
    }
    for i in FIELDED {
        let def = STAGES[i];
        let (run, w) = StageRun::start(def);
        let e = field_boss(&w).unwrap();
        let home = run.level.marks_of(FIELD_GLYPH).next().unwrap();
        assert_eq!(e.kind, def.field.as_ref().unwrap().kind);
        assert!(e.lying() && !e.active() && !e.lockable());
        if e.kind == Kind::Snail {
            let plate = w.vents.iter().find(|v| {
                v.kind == crate::world::vent::VentKind::Plate && v.pos.distance(e.pos) < 1e-3
            });
            assert!(plate.is_some() && e.pos.distance(home) < crate::tuning::PLATE_R * 2.0);
            assert!(e.seated() && e.home.is_some_and(|(h, _)| h.distance(e.pos) < 1e-3));
        } else {
            assert!(e.pos.distance(home) < 1e-3 && e.home.is_some());
        }
        assert!(run.boss_bar(&w).is_none(), "no bar while it lies");
    }
    assert_eq!(STAGES[1].field.as_ref().unwrap().kind, Kind::Hermit);
    assert_eq!(STAGES[2].field.as_ref().unwrap().kind, Kind::Roller);
    assert_eq!(STAGES[3].field.as_ref().unwrap().kind, Kind::Eel);
    assert_eq!(STAGES[4].field.as_ref().unwrap().kind, Kind::Snail);
    assert_eq!(STAGES[5].field.as_ref().unwrap().kind, Kind::Borer);
    assert_eq!(STAGES[6].field.as_ref().unwrap().kind, Kind::Moth);
    assert_eq!(STAGES[7].field.as_ref().unwrap().kind, Kind::Beetle);
}

/// 0270 D: 필드 보스의 터 — 넓고(돌진하는 2.5m 몸: 가운데 둘레 16 × 16m가 다 걷는 평평한 바닥), 길에서 벗어나 있고(진행의
/// 길목 — 시작·장치·문·문지기 — 에서 멀다), 화로 곁이 아니다. 닿을 수 있는지는 `every_floor_is_reachable…`가 본다.
#[test]
fn the_field_boss_waits_in_a_wide_flat_clearing_off_the_route_and_away_from_hearths() {
    for i in FIELDED {
        field_ground_is_wide_flat_and_off_the_route(STAGES[i]);
    }
}

fn field_ground_is_wide_flat_and_off_the_route(def: &'static StageDef) {
    let (run, _) = StageRun::start(def);
    let lv = &run.level;
    let home = lv.marks_of(FIELD_GLYPH).next().unwrap();
    let g = lv.ground();
    let (cx, cz) = (
        (home.x / CELL + lv.w as f32 * 0.5 - 0.5).round() as i32,
        lv.row_of(home).round() as i32,
    );
    // 터의 네모: 보스 자리에서 가로·세로로 벽까지 — 그 안이 다 같은 높이의 걷는 바닥이고 16 × 16m(8 × 8칸)를 넘는다.
    let span = |from: (i32, i32), dx: i32, dz: i32| {
        let mut n = 0;
        while lv.walkable(
            (from.0 + dx * (n + 1)) as usize,
            (from.1 + dz * (n + 1)) as usize,
        ) {
            n += 1;
        }
        n
    };
    let (z0, z1) = (cz - span((cx, cz), 0, -1), cz + span((cx, cz), 0, 1));
    // 가로는 맨 윗줄에서 잰다(보스의 줄은 곁길로 이어져 길까지 뚫려 있다).
    let (x0, x1) = (cx - span((cx, z0), -1, 0), cx + span((cx, z0), 1, 0));
    assert!(
        x1 - x0 + 1 >= 8 && z1 - z0 + 1 >= 8,
        "{x0}..{x1} × {z0}..{z1}"
    );
    // 벽에서 떨어져 엎드린다(돌진이 등 뒤 벽에 바로 막히지 않게 — 사방 6m 넘게).
    assert!(cx - x0 >= 3 && x1 - cx >= 3 && cz - z0 >= 3 && z1 - cz >= 3);
    for z in z0..=z1 {
        for x in x0..=x1 {
            let (xu, zu) = (x as usize, z as usize);
            assert!(lv.walkable(xu, zu), "({x},{z}) is not floor");
            let p = lv.at(xu, zu);
            assert!(
                (g.height(p) - home.y).abs() < 0.01,
                "({x},{z}) is not level"
            );
            // 부딪히는 소품은 가장자리 줄에만(달릴 자리를 막지 않는다).
            let edge = x == x0 || x == x1 || z == z0 || z == z1;
            let blocked = lv.props.iter().any(|q| {
                q.kind.half() != Vec2::ZERO
                    && (q.pos.x - p.x).abs() < CELL * 0.5
                    && (q.pos.z - p.z).abs() < CELL * 0.5
            });
            assert!(edge || !blocked, "({x},{z}) holds a prop");
        }
    }
    let flat = |a: Vec3| vec2(a.x - home.x, a.z - home.z).length();
    for r in &run.rests {
        assert!(flat(*r) > 30.0, "a hearth {} m away", flat(*r));
    }
    // 길목에서 멀다: 깨어난 자리·문 장치·문·문지기·내려가는 길 — 일어나는 거리(`FIELD_WAKE_R`)·끈(`FIELD_LEASH`)이 닿지 않는다.
    let mut route = vec![lv.player_start];
    route.extend(lv.gate.map(|g| g.1));
    route.extend(run.lever);
    route.extend(lv.marks_of(def.boss.0));
    route.extend(run.down_at);
    route.extend(run.up_at);
    for p in route {
        assert!(flat(p) > crate::tuning::FIELD_LEASH, "{p:?}");
    }
    // 주민(0349 — 떠난 마을)도 끈 밖이다(다른 적의 끈은 `residents_live_beyond_every_enemy_leash`).
    for (_, p) in &run.folk.list {
        assert!(flat(*p) > crate::tuning::FIELD_LEASH + 3.0, "a resident");
    }
    // 떼 마당(0244)도 터를 비킨다.
    for p in &run.horde_at {
        assert!(
            flat(*p) >= 16.0,
            "the horde stands in the field boss's ground"
        );
    }
    // 터의 네모(`Level::clearing`)가 위에서 잰 것과 같고, 그 안이 `on_field_ground`다(0349).
    assert_eq!(
        lv.clearing(home),
        Some((x0 as usize, x1 as usize, z0 as usize, z1 as usize))
    );
    assert!(run.on_field_ground(home));
    assert!(run.on_field_ground(lv.at(x0 as usize, z1 as usize)));
    assert!(!run.on_field_ground(lv.player_start));
}

/// 0349: 떠난 마을의 터는 종탑 터와 같은 줄에 있다(구역은 줄로 센다) — 터에 들어서도 구역이 넘어가지 않는다: "종탑 터" 카드가
/// 뜨지 않고 종지기도 깨지 않는다. 길(경사로)로 종탑 터에 들어서면 그대로 깬다.
#[test]
fn walking_into_the_villages_field_ground_does_not_wake_the_bellkeeper() {
    let enter = |at: fn(&StageRun) -> Vec3| {
        let (mut run, mut w) = StageRun::start(&village::DEF);
        w.unhurt = true;
        run.intro = 0.0;
        // 광장에서 시작한다(터의 들머리 앞).
        let home = run.level.marks_of(FIELD_GLYPH).next().unwrap();
        w.player.pos = home + vec3(4.0, 0.0, 18.0);
        w.player.prev = w.player.pos;
        for _ in 0..5 {
            run.tick(&mut w, 1.0 / 60.0);
        }
        let zone = run.zone;
        assert!(!run.on_field_ground(w.player.pos));
        w.player.pos = at(&run);
        w.player.prev = w.player.pos;
        for _ in 0..30 {
            run.tick(&mut w, 1.0 / 60.0);
        }
        (zone, run.zone, run.phase)
    };
    // 터 안(보스에서 남쪽으로 10 m — 일어나는 거리 밖).
    let (before, after, phase) =
        enter(|run| run.level.marks_of(FIELD_GLYPH).next().unwrap() + vec3(0.0, 0.0, 10.0));
    assert_eq!(after, before, "the zone holds on the field ground");
    assert_eq!(phase, Phase::GateOpen, "the bellkeeper sleeps on");
    // 종탑 터(문지기 자리의 남쪽 8 m — 같은 줄들).
    let (before, after, phase) =
        enter(|run| run.level.marks_of(village::DEF.boss.0).next().unwrap() + vec3(0.0, 0.0, 8.0));
    assert!(after > before, "the bell site is its own zone");
    assert!(
        matches!(phase, Phase::Waking(_)),
        "and wakes its keeper: {phase:?}"
    );
}

/// 0359(사장 2026-12-09 "저 집진집게 보스랑 싸우다보면 깨진종지기도 와서 때리네? … 보스 둘이랑 같이싸우다니"): 떠난 마을의 종탑 터는
/// 문이 없다 — 깬 종지기는 끈 없이 어디든 쫓아와 집 진 집게의 터까지 왔다. 이제 방랑자가 열린 성소를 떠나면(터 · 광장) 문지기는
/// 제자리로 돌아가(가는 동안 체력이 찬다) 다시 잠들고, 터에 서 있는 동안은 깨지 않는다(터 안의 구역은 지금까지 닿은 구역이라
/// 성소에 들었던 뒤에는 터도 성소로 셌다). 성소에 다시 들어서면 처음처럼 깬다.
#[test]
fn a_keeper_left_in_an_open_sanctum_goes_home_and_sleeps_again() {
    let t = Tuning::default();
    let (mut run, mut w) = StageRun::start(&village::DEF);
    run.intro = 0.0;
    let home = run.level.marks_of(village::DEF.boss.0).next().unwrap();
    let lot = run.level.marks_of(FIELD_GLYPH).next().unwrap() + vec3(0.0, 0.0, 10.0);
    let go = |run: &mut StageRun, w: &mut World, at: Option<Vec3>, n: usize| {
        for _ in 0..n {
            if let Some(p) = at {
                w.player.pos = p;
                w.player.prev = p;
            }
            w.player.hp = PLAYER_HP;
            w.step(&Actions::default(), &t);
            run.tick(w, 1.0 / 60.0);
        }
    };
    let site = Some(home + vec3(0.0, 0.0, 8.0));
    go(&mut run, &mut w, site, (WAKE_TIME * 60.0) as usize + 5);
    assert_eq!(run.phase, Phase::Duel);
    let b = run.boss.unwrap();
    w.enemies[b].hp = w.enemies[b].max_hp / 2;
    // 싸우다 입구 밖으로 한 번 구른 것으로는 돌아서지 않는다(문지기 자리에서 끈 안).
    let door = run.level.at(22, 13);
    assert!(
        run.zone_at(door) + 1 < village::DEF.zones.len(),
        "the door is outside the bell site"
    );
    go(&mut run, &mut w, Some(door), 30);
    assert_eq!(
        run.phase,
        Phase::Duel,
        "a step out of the door is still the fight"
    );
    // 집 진 집게의 터로 — 종지기는 돌아가 다시 잠들고, 터에 있는 동안 깨지 않는다.
    go(&mut run, &mut w, Some(lot), 1);
    assert_eq!(
        run.phase,
        Phase::GateOpen,
        "the keeper stays in its sanctum"
    );
    assert!(w.enemies[b].retreating(), "{:?}", w.enemies[b].state);
    go(&mut run, &mut w, Some(lot), 60 * 20);
    let k = &w.enemies[b];
    assert_eq!(k.state, EState::Dormant, "asleep again");
    assert!(k.pos.distance(home) < 0.5, "at its mark");
    assert_eq!(k.hp, k.max_hp, "mended on the way home");
    assert_eq!(run.phase, Phase::GateOpen);
    // 성소로 돌아오면 처음처럼 깬다.
    go(&mut run, &mut w, site, 1);
    assert!(matches!(run.phase, Phase::Waking(_)), "{:?}", run.phase);
    go(&mut run, &mut w, site, (WAKE_TIME * 60.0) as usize + 5);
    assert_eq!(run.phase, Phase::Duel);
}

/// 0359: 거꾸로 — 깬 집 진 집게를 끌고 종탑 터로 들면 종지기가 깨는 순간 집게는 제 터로 돌아간다(보스 둘과 한꺼번에 싸우지 않는다).
#[test]
fn a_field_boss_turns_home_when_the_keeper_wakes() {
    let t = Tuning::default();
    let (mut run, mut w) = StageRun::start(&village::DEF);
    run.intro = 0.0;
    let crab = (0..w.enemies.len()).find(|&i| w.enemies[i].field).unwrap();
    // 종탑 터의 동쪽 — 집게의 끈(`FIELD_LEASH`) 안이라 월드의 끈으로는 돌아가지 않는 자리.
    let home = run.level.marks_of(village::DEF.boss.0).next().unwrap();
    let site = home + vec3(16.0, 0.0, 4.0);
    let crab_home = w.enemies[crab].home.unwrap().0;
    assert!(
        vec3(site.x - crab_home.x, 0.0, site.z - crab_home.z).length() < crate::tuning::FIELD_LEASH
    );
    w.enemies[crab].waking = false;
    w.enemies[crab].state = EState::Chase;
    w.enemies[crab].pos = site + vec3(3.0, 0.0, 0.0);
    w.enemies[crab].prev = w.enemies[crab].pos;
    w.player.pos = site;
    w.player.prev = site;
    w.step(&Actions::default(), &t);
    run.tick(&mut w, 1.0 / 60.0);
    assert!(matches!(run.phase, Phase::Waking(_)), "{:?}", run.phase);
    assert!(w.enemies[crab].retreating(), "{:?}", w.enemies[crab].state);
}

/// 0351: 정원의 터는 문턱 아래와 같은 줄에 있다 — 터에 들어서도 구역이 넘어가지 않아 "문턱 아래" 카드가 뜨지 않고 이끼 덮인
/// 문지기도 깨지 않는다. 길(경사로)로 문턱 아래에 들어서면 그대로 깬다.
#[test]
fn walking_into_the_gardens_field_ground_does_not_wake_the_mossward() {
    let enter = |at: fn(&StageRun) -> Vec3| {
        let (mut run, mut w) = StageRun::start(&garden::DEF);
        w.unhurt = true;
        run.intro = 0.0;
        // 웅덩이의 북서 구석에서 시작한다(터의 들머리 앞 — 보스에서 남쪽으로 18 m).
        let home = run.level.marks_of(FIELD_GLYPH).next().unwrap();
        w.player.pos = home + vec3(6.0, 0.0, 18.0);
        w.player.prev = w.player.pos;
        for _ in 0..5 {
            run.tick(&mut w, 1.0 / 60.0);
        }
        let (zone, phase) = (run.zone, run.phase);
        assert!(!run.on_field_ground(w.player.pos));
        w.player.pos = at(&run);
        w.player.prev = w.player.pos;
        for _ in 0..30 {
            run.tick(&mut w, 1.0 / 60.0);
        }
        (zone, run.zone, phase, run.phase)
    };
    // 터 안(보스에서 남쪽으로 10 m — 일어나는 거리 밖).
    let (before, after, was, phase) =
        enter(|run| run.level.marks_of(FIELD_GLYPH).next().unwrap() + vec3(0.0, 0.0, 10.0));
    assert_eq!(after, before, "the zone holds on the field ground");
    assert_eq!(phase, was, "the mossward sleeps on");
    // 문턱 아래(문지기 자리의 남쪽 8 m — 같은 줄들).
    let (before, after, _, phase) =
        enter(|run| run.level.marks_of(garden::DEF.boss.0).next().unwrap() + vec3(0.0, 0.0, 8.0));
    assert!(after > before, "the sill is its own zone");
    assert!(
        matches!(phase, Phase::Waking(_)),
        "and wakes its keeper: {phase:?}"
    );
}

/// 0352: 갱도의 터(북동쪽의 물 고인 방)도 길 밖이다 — 방의 북쪽은 권양기 터와 같은 줄이지만, 터에 든다고 구역이 넘어가거나
/// 감독이 깨지 않는다. 권양기 터 아래에 서면 넘어간다(같은 줄들). 방의 물 칸은 땅의 물이다(뱀장어가 누운 칸까지 — `Level::waters`).
#[test]
fn walking_into_the_workings_field_ground_does_not_wake_the_overseer() {
    let enter = |at: fn(&StageRun) -> Vec3| {
        let (mut run, mut w) = StageRun::start(&workings::DEF);
        w.unhurt = true;
        run.intro = 0.0;
        // 배수장의 북동 구석에서 시작한다(방의 들머리 아래 — 보스에서 남쪽으로 24 m).
        let home = run.level.marks_of(FIELD_GLYPH).next().unwrap();
        w.player.pos = home + vec3(-6.0, 0.0, 24.0);
        w.player.prev = w.player.pos;
        for _ in 0..5 {
            run.tick(&mut w, 1.0 / 60.0);
        }
        let (zone, phase) = (run.zone, run.phase);
        assert!(run.level.on_floor(w.player.pos));
        assert!(!run.on_field_ground(w.player.pos));
        w.player.pos = at(&run);
        w.player.prev = w.player.pos;
        for _ in 0..30 {
            run.tick(&mut w, 1.0 / 60.0);
        }
        (zone, run.zone, phase, run.phase)
    };
    // 터 안(보스에서 남쪽으로 10 m — 일어나는 거리 밖, 권양기 터와 같은 줄).
    let (before, after, was, phase) =
        enter(|run| run.level.marks_of(FIELD_GLYPH).next().unwrap() + vec3(0.0, 0.0, 10.0));
    assert_eq!(after, before, "the zone holds on the field ground");
    assert_eq!(phase, was, "the overseer sleeps on");
    // 권양기 터 아래(문지기 자리의 남쪽 12 m — 같은 줄들).
    let (before, after, _, _) = enter(|run| {
        run.level.marks_of(workings::DEF.boss.0).next().unwrap() + vec3(0.0, 0.0, 12.0)
    });
    assert!(after > before, "the winch floor is its own zone");
    // 물(0354): 방의 북동쪽이 잠겨 있다 — 뱀장어가 누운 칸까지 땅의 물이고, 북 · 동 벽의 발치까지 차오른다. 물가는 서쪽과
    // 남쪽에만 있고(마른 땅), 칸의 변이 아니라 그 안쪽의 굽이다(물 칸의 바깥 끝은 마른 둑).
    let (run, w) = StageRun::start(&workings::DEF);
    let g = w.ground.as_ref().unwrap();
    let home = run.level.marks_of(FIELD_GLYPH).next().unwrap();
    assert!(g.wet(home), "it lies in the water");
    assert!(g.wet(home + vec3(2.0, 0.0, 6.0)) && g.wet(home + vec3(-2.0, 0.0, -8.0)));
    assert!(
        g.wet(home + vec3(6.9, 0.0, 0.0)) && g.wet(home + vec3(0.0, 0.0, -12.9)),
        "the water laps the east and north walls"
    );
    assert!(!g.wet(home + vec3(0.0, 0.0, 10.0)) && !g.wet(home + vec3(-6.0, 0.0, 0.0)));
    let (x, z) = g.cell_of(home + vec3(-4.9, 0.0, 0.0)).unwrap();
    assert!(
        g.wet_cell(x, z) && !g.wet(home + vec3(-4.9, 0.0, 0.0)),
        "the shore is not the cell edge"
    );
}

/// 0270 D: 필드 보스는 그 판에 한 번 — 쓰러뜨리면 화로에서 쉬어도·쓰러져 다시 서도 다시 서지 않고, 다음 판(새로 세운 지역)에
/// 다시 엎드려 있다. 쓰러뜨리지 않고 쉬면 처음부터(가득 차 엎드린 채). 앱이 "이 판에 이미 쓰러뜨렸다"고 알려도 서지 않는다.
#[test]
fn a_downed_field_boss_stays_down_through_rests_this_run_and_waits_again_next_run() {
    let (mut run, mut w) = StageRun::start(&sanctuary::DEF);
    let i = entrance_rest(&run);
    // 다친 채 깨어 있다가 쉬면: 가득 차 엎드린 채 다시.
    {
        let e = w.enemies.iter_mut().find(|e| e.field).unwrap();
        e.hp = e.max_hp / 2;
        e.state = EState::Chase;
    }
    rest_now(&mut run, &mut w, i);
    let e = field_boss(&w).expect("still there");
    assert!(e.lying() && e.hp == e.max_hp);
    // 쓰러뜨린다.
    w.enemies.iter_mut().find(|e| e.field).unwrap().state = EState::Dead;
    tick(&mut run, &mut w, Actions::default());
    assert!(run.field.down);
    assert!(run.take_field_down().is_some());
    assert!(run.take_field_down().is_none(), "told once");
    rest_now(&mut run, &mut w, i);
    assert!(field_boss(&w).is_none(), "resting does not raise it");
    // 쓰러져 쉼터에서 다시 서도.
    w.player.hp = 0;
    w.player.flask = 0;
    assert_eq!(
        tick(&mut run, &mut w, Actions::default()),
        StageOut::Respawned
    );
    assert!(field_boss(&w).is_none(), "nor does falling");
    // 엘리트·보통 적은 여느 때처럼 다시 섰다.
    assert_eq!(
        w.enemies.iter().filter(|e| e.elite.is_some()).count(),
        sanctuary::DEF.elites.len()
    );
    // 다음 판.
    let (mut run, mut w) = StageRun::start(&sanctuary::DEF);
    assert!(field_boss(&w).is_some_and(|e| e.lying()));
    // 같은 판을 잇거나 지역에 다시 들어설 때(앱이 알린다): 서지 않는다 — 쉬어도.
    run.set_field_down(&mut w);
    assert!(field_boss(&w).is_none());
    rest_now(&mut run, &mut w, i);
    assert!(field_boss(&w).is_none());
}

/// 0270 D: 처음 쓰러뜨리면 잔불을 더 흩고 앱에 "처음"이라 알린다(확정 떨굼·장신구·기록) — 기록에 있으면 덤 없이 "다시".
#[test]
fn a_field_boss_pays_extra_and_reports_first_only_once() {
    let fell = |beaten: bool| {
        let (mut run, mut w) = StageRun::start(&sanctuary::DEF);
        run.set_field_beaten(beaten);
        let at = {
            let e = w.enemies.iter_mut().find(|e| e.field).unwrap();
            e.state = EState::Dead;
            e.pos
        };
        w.drops.clear();
        tick(&mut run, &mut w, Actions::default());
        let extra = w.drops.iter().map(|d| d.value).sum::<u32>();
        let told = run.take_field_down().expect("told");
        assert_eq!(told.0, at);
        (told.1, extra)
    };
    let (first, with_bonus) = fell(false);
    let (again, plain) = fell(true);
    assert!(first && !again);
    assert_eq!(with_bonus - plain, crate::tuning::FIELD_FIRST_EMBERS);
    // 처음의 합(종의 잔불 + 덤)은 성소 문지기의 것보다 뚜렷이 많다.
    let stag = crate::species::def(Kind::Stag).embers;
    let warden = crate::species::def(Kind::Warden).embers;
    assert!(stag + crate::tuning::FIELD_FIRST_EMBERS >= warden * 2);
    assert!(stag < warden, "less on later runs");
}

/// 0270 D: 일어나기 시작하면 카드와 체력 띠(문지기와 같은 띠 — 이름은 그 보스), 다 서서 싸우는 동안에도. 제자리로 돌아가는
/// 동안·엎드린 뒤에는 띠가 없다. 일어나기 시작한 틱을 앱에 한 번 알린다(낮은 땅울림 — 종은 울리지 않는다).
#[test]
fn the_field_boss_shows_its_bar_from_rising_until_it_gives_up_or_falls() {
    let t = Tuning::default();
    let (mut run, mut w) = StageRun::start(&sanctuary::DEF);
    run.intro = 0.0;
    let home = run.level.marks_of(FIELD_GLYPH).next().unwrap();
    w.player.pos = home + vec3(-6.0, 0.0, 0.0);
    w.player.prev = w.player.pos;
    w.unhurt = true;
    // (걸어서 왔다면 구역 카드는 이미 지났다.)
    run.first_card = true;
    run.zone = run.zone_at(w.player.pos);
    assert!(!run.take_field_woke());
    for _ in 0..3 {
        w.step(&Actions::default(), &t);
        run.tick(&mut w, 1.0 / 60.0);
    }
    assert!(field_boss(&w).unwrap().waking);
    assert!(run.take_field_woke() && !run.take_field_woke(), "told once");
    assert_eq!(
        run.card.map(|c| crate::i18n::tr(c.0)),
        Some(crate::i18n::tr(|s| s.stag_wakes))
    );
    let bar = run.bar_boss(&w).expect("a bar while it rises");
    assert_eq!(bar.kind, Kind::Stag);
    for _ in 0..(crate::tuning::FIELD_WAKE * 60.0) as usize + 5 {
        w.step(&Actions::default(), &t);
        run.tick(&mut w, 1.0 / 60.0);
    }
    assert!(field_boss(&w).unwrap().active());
    assert_eq!(run.boss_bar(&w).map(|b| b.0), Some(1.0));
    // 돌아가는 동안에는 띠가 없다.
    w.enemies.iter_mut().find(|e| e.field).unwrap().state = EState::Return;
    assert!(run.boss_bar(&w).is_none());
    // 쓰러지면 없다.
    w.enemies.iter_mut().find(|e| e.field).unwrap().state = EState::Dead;
    assert!(run.boss_bar(&w).is_none());
}

/// 문지기를 지우면(핵을 거둔 뒤) 뒤의 적 번호가 하나씩 당겨진다 — 엘리트의 번호도 같이 당겨야 한다: 안 그러면 엘리트 곁의
/// 보통 적이 쓰러질 때 엘리트가 쓰러진 것으로 셌다. 필드 보스(0270 D)는 문지기가 지워져도 남는다.
#[test]
fn taking_the_core_keeps_elite_numbers_and_the_field_boss() {
    let (mut run, mut w) = StageRun::start(&sanctuary::DEF);
    run.open_down(&mut w);
    assert!(w.enemies.iter().all(|e| !e.boss || e.field));
    assert!(field_boss(&w).is_some_and(|e| e.lying()), "the stag stays");
    // 엘리트가 아닌 적을 다 쓰러뜨려도 엘리트는 쓰러진 것으로 세지 않는다.
    for e in w
        .enemies
        .iter_mut()
        .filter(|e| e.elite.is_none() && !e.boss)
    {
        e.state = EState::Dead;
    }
    tick(&mut run, &mut w, Actions::default());
    assert!(run.take_elites_down().is_empty());
    assert!(run.take_elites_new().is_empty());
    // 엘리트 하나를 쓰러뜨리면 그것만.
    let first = w.enemies.iter().position(|e| e.elite.is_some()).unwrap();
    w.enemies[first].state = EState::Dead;
    tick(&mut run, &mut w, Actions::default());
    assert_eq!(run.take_elites_down().len(), 1);
}

/// 0272 2단계: 파수꾼의 창은 떠난 마을의 셋째 상자 — 골목 서쪽 파수꾼의 곁방(본길에서 비켜 둔 곳). 옛 상자 둘의 기록 번호(위 → 아래
/// 차례)는 그대로다: 0 = 천 · 1 = 항아리 — 그 둘을 연 옛 기록은 창의 상자를 연 것으로 읽히지 않는다. 곁방은 걸어서 닿는다
/// (`every_floor_is_reachable_and_every_spawn_can_walk_to_the_fight`가 모든 바닥을 본다).
#[test]
fn the_watchmans_spear_waits_in_the_villages_third_chest() {
    use crate::charms::Id as Charm;
    let def = &village::DEF;
    assert_eq!(
        def.chest_loot,
        &[
            Loot::Charm(Charm::Cloth),
            Loot::Charm(Charm::Jar),
            Loot::Weapon(crate::weapons::Id::Spear),
            Loot::Weapon(crate::weapons::Id::Daggers),
        ]
    );
    let (mut run, _) = StageRun::start(def);
    assert_eq!(run.chest.at.len(), 4);
    let g = run.level.ground();
    let cell = |p: Vec3| g.cell_of(p).unwrap();
    assert_eq!(
        cell(run.chest.at[0]),
        (40, 23),
        "the old chests keep their place"
    );
    assert_eq!(cell(run.chest.at[1]), (41, 39));
    let (x, z) = cell(run.chest.at[2]);
    assert!(x < 8 && (39..47).contains(&z), "west of the alley: {x} {z}");
    run.set_opened(&[0, 1]);
    assert_eq!(
        run.chest.open,
        vec![true, true, false, false],
        "an old record"
    );
}

/// 0274 ③: 빈집의 쌍단검은 떠난 마을의 넷째 상자 — 거주지 동쪽 벽 너머 빈집의 뒷방(도착에서 가깝지만 본길에서 비켜 둔 곳). 옛 상자
/// 셋의 기록 번호(위 → 아래 차례)는 그대로다: 셋을 연 옛 기록은 쌍단검의 상자를 연 것으로 읽히지 않는다. 뒷방은 걸어서 닿고 거주지와
/// 같은 높이다(`every_floor_is_reachable_and_every_spawn_can_walk_to_the_fight`가 모든 바닥을 본다).
#[test]
fn the_empty_house_daggers_wait_in_the_villages_fourth_chest() {
    let def = &village::DEF;
    assert_eq!(
        def.chest_loot.last(),
        Some(&Loot::Weapon(crate::weapons::Id::Daggers))
    );
    let (mut run, _) = StageRun::start(def);
    assert_eq!(run.chest.at.len(), 4);
    let g = run.level.ground();
    let cell = |p: Vec3| g.cell_of(p).unwrap();
    assert_eq!(
        cell(run.chest.at[2]),
        (3, 42),
        "the spear's chest keeps its place"
    );
    let (x, z) = cell(run.chest.at[3]);
    assert!(
        x > 38 && (52..59).contains(&z),
        "east of the homes: {x} {z}"
    );
    run.set_opened(&[0, 1, 2]);
    assert_eq!(
        run.chest.open,
        vec![true, true, true, false],
        "an old record"
    );
}

/// 0274 ④: 가지치기 대검은 잔뿌리의 정원의 셋째 상자 — 서쪽 샛길의 막다른 끝(되풀이 꼬투리 Y가 지키는 곳, 본길에서 비켜 둔 보상).
/// 옛 상자 둘(장신구 · 잔뿌리 활)의 기록 번호(위 → 아래 차례)는 그대로다: 둘을 연 옛 기록은 대검의 상자를 연 것으로 읽히지 않는다.
#[test]
fn the_pruners_greatsword_waits_in_the_gardens_third_chest() {
    let def = &garden::DEF;
    // 0274 ⑤: 넷째 상자(정원지기의 낫)가 그 뒤에 붙었다 — 앞의 셋은 그대로.
    assert_eq!(
        def.chest_loot[..3],
        [
            Loot::Charm(crate::charms::Id::Feet),
            Loot::Weapon(crate::weapons::Id::Bow),
            Loot::Weapon(crate::weapons::Id::Greatsword),
        ]
    );
    let (mut run, _) = StageRun::start(def);
    assert_eq!(run.chest.at.len(), 4);
    let g = run.level.ground();
    let cell = |p: Vec3| g.cell_of(p).unwrap();
    assert_eq!(
        cell(run.chest.at[0]),
        (3, 23),
        "the charm's chest keeps its place"
    );
    assert_eq!(
        cell(run.chest.at[1]),
        (40, 34),
        "the bow's chest keeps its place"
    );
    assert_eq!(
        cell(run.chest.at[2]),
        (3, 44),
        "the end of the west side path"
    );
    run.set_opened(&[0, 1]);
    assert_eq!(
        run.chest.open,
        vec![true, true, false, false],
        "an old record"
    );
}

/// 0274 ⑤: 정원지기의 낫은 잔뿌리의 정원의 넷째 상자 — 물 고인 낮은터 동쪽 물웅덩이 너머 구석(이끼먹이가 뜯는 물가, 적대 개체가 없다).
/// 옛 상자 셋(장신구 · 잔뿌리 활 · 가지치기 대검)의 기록 번호(위 → 아래 차례)는 그대로다: 셋을 연 옛 기록은 낫의 상자를 연 것으로
/// 읽히지 않는다.
#[test]
fn the_gardeners_sickle_waits_in_the_gardens_fourth_chest() {
    let def = &garden::DEF;
    assert_eq!(
        def.chest_loot,
        &[
            Loot::Charm(crate::charms::Id::Feet),
            Loot::Weapon(crate::weapons::Id::Bow),
            Loot::Weapon(crate::weapons::Id::Greatsword),
            Loot::Weapon(crate::weapons::Id::Scythe),
        ]
    );
    let (mut run, _) = StageRun::start(def);
    assert_eq!(run.chest.at.len(), 4);
    let g = run.level.ground();
    let cell = |p: Vec3| g.cell_of(p).unwrap();
    assert_eq!(
        cell(run.chest.at[0]),
        (3, 23),
        "the charm's chest keeps its place"
    );
    assert_eq!(
        cell(run.chest.at[1]),
        (40, 34),
        "the bow's chest keeps its place"
    );
    assert_eq!(
        cell(run.chest.at[2]),
        (3, 44),
        "the greatsword's chest keeps its place"
    );
    assert_eq!(
        cell(run.chest.at[3]),
        (39, 50),
        "the flooded hollow's eastern bank"
    );
    run.set_opened(&[0, 1, 2]);
    assert_eq!(
        run.chest.open,
        vec![true, true, true, false],
        "an old record"
    );
}

/// 0274 ⑥: 맡겨진 완드는 멈추지 않는 갱도(작업층)의 둘째 상자 — 운반 회랑 서쪽 끝 곁방(창고)의 구석(숫돌 곁). 옛 상자(장신구)의 기록
/// 번호(위 → 아래 차례)는 그대로다: 그 상자를 연 옛 기록은 완드의 상자를 연 것으로 읽히지 않는다.
#[test]
fn the_pledged_wand_waits_in_the_workings_second_chest() {
    let def = &workings::DEF;
    // 0274 ⑦: 셋째 · 넷째 상자(쇠뇌 · 지팡이)가 그 뒤에 붙었다 — 앞의 둘은 그대로.
    assert_eq!(
        def.chest_loot[..2],
        [
            Loot::Charm(crate::charms::Id::Feet),
            Loot::Weapon(crate::weapons::Id::Wand),
        ]
    );
    let (mut run, _) = StageRun::start(def);
    assert_eq!(run.chest.at.len(), 4);
    let g = run.level.ground();
    let cell = |p: Vec3| g.cell_of(p).unwrap();
    assert_eq!(
        cell(run.chest.at[0]),
        (6, 36),
        "the charm's chest keeps its place"
    );
    assert_eq!(
        cell(run.chest.at[1]),
        (5, 47),
        "the westernmost side room of the haulage gallery"
    );
    run.set_opened(&[0]);
    assert_eq!(
        run.chest.open,
        vec![true, false, false, false],
        "an old record"
    );
    // 어느 지역의 상자에도 완드는 하나뿐이다(얻는 차례 — 작업층).
    let n = crate::stage::STAGES
        .iter()
        .flat_map(|d| d.chest_loot.iter())
        .filter(|l| **l == Loot::Weapon(crate::weapons::Id::Wand))
        .count();
    assert_eq!(n, 1);
}

/// 0274 ⑦: 화약 쇠뇌 · 순례자 지팡이는 작업층의 셋째 · 넷째 상자 — 서쪽 작업대(+2.5m)의 북서 구석 · 위층 회랑(+5m)의 동쪽 벽 밑. 옛
/// 상자 둘(장신구 · 맡겨진 완드)의 기록 번호(위 → 아래 차례)는 그대로다: 둘을 연 옛 기록은 쇠뇌 · 지팡이의 상자를 연 것으로 읽히지 않는다.
/// 상자 자리는 걸어서 닿는다(`every_floor_is_reachable_and_every_spawn_can_walk_to_the_fight`가 모든 바닥을 본다).
#[test]
fn the_powder_crossbow_and_the_pilgrim_staff_wait_in_the_workings() {
    let def = &workings::DEF;
    assert_eq!(
        def.chest_loot,
        &[
            Loot::Charm(crate::charms::Id::Feet),
            Loot::Weapon(crate::weapons::Id::Wand),
            Loot::Weapon(crate::weapons::Id::Crossbow),
            Loot::Weapon(crate::weapons::Id::Staff),
        ]
    );
    let (mut run, _) = StageRun::start(def);
    let g = run.level.ground();
    let cell = |p: Vec3| g.cell_of(p).unwrap();
    assert_eq!(
        cell(run.chest.at[1]),
        (5, 47),
        "the wand's chest keeps its place"
    );
    assert_eq!(cell(run.chest.at[2]), (5, 49), "the west bench's corner");
    assert_eq!(
        cell(run.chest.at[3]),
        (40, 50),
        "under the upper gallery's east wall"
    );
    // 높이: 서쪽 작업대는 +2.5m, 위층 회랑은 +5m(지도 생성기의 층 — 도착 작업대와 같은 높이).
    let y = |i: usize| g.height(run.chest.at[i]);
    assert!((y(2) - 2.5).abs() < 0.01, "bench {}", y(2));
    assert!((y(3) - 5.0).abs() < 0.01, "upper gallery {}", y(3));
    run.set_opened(&[0, 1]);
    assert_eq!(
        run.chest.open,
        vec![true, true, false, false],
        "an old record"
    );
}

/// 0274 ⑦ 얻는 차례(단순하고 직관적인 것부터 — 사장 2026-11-25): 무기는 지역마다 이 표대로 상자에 하나씩 — 성소 망치 · 떠난 마을 창 ·
/// 쌍단검 · 정원 활 · 대검 · 낫 · 작업층 완드 · 쇠뇌 · 지팡이(검은 깨어난 자리, 맨손은 처음부터, 방패는 가게). 어느 무기도 두 상자에 들지
/// 않고, 상자에서 나오는 무기는 이것뿐이다.
#[test]
fn weapons_are_found_simplest_first_one_chest_each() {
    use crate::weapons::Id as W;
    let want: [(usize, W); 9] = [
        (0, W::Hammer),
        (1, W::Spear),
        (1, W::Daggers),
        (2, W::Bow),
        (2, W::Greatsword),
        (2, W::Scythe),
        (3, W::Wand),
        (3, W::Crossbow),
        (3, W::Staff),
    ];
    let found: Vec<(usize, W)> = crate::stage::STAGES
        .iter()
        .enumerate()
        .flat_map(|(n, d)| {
            d.chest_loot.iter().filter_map(move |l| match l {
                Loot::Weapon(w) => Some((n, *w)),
                _ => None,
            })
        })
        .collect();
    let mut a = found.clone();
    let mut b = want.to_vec();
    a.sort_by_key(|(n, w)| (*n, *w as usize));
    b.sort_by_key(|(n, w)| (*n, *w as usize));
    assert_eq!(a, b);
    // 검 · 맨손 밖의 무기는 모두 어느 상자에 있다(얻을 수 없는 무기가 없다).
    for w in crate::weapons::IDS {
        if w != W::Sword && w != W::Fists {
            assert!(found.iter().any(|(_, x)| *x == w), "{w:?} has no chest");
        }
    }
}

/// 0274 ⑦: 성소의 옛 쇠뇌 · 지팡이 상자는 자리와 번호(기록 `chests` = 1 · 2)를 그대로 두고 든 것만 바꿨다 — 성벽길(문 장치로 가는 길)은
/// 숫돌, 뜰 남동 단은 여벌. 두 상자를 연 옛 기록은 두 상자가 열린 채로 읽힌다(새로 든 것을 다시 주지 않는다 — 가진 쇠뇌 · 지팡이는 기록의
/// `weapons`가 지닌다: `save::tests::an_old_record_that_opened_the_sanctuary_weapon_chests_keeps_its_weapons`). 상자의 옛 숫돌은 조각으로
/// 세고(기술 점 — 0308), 지도 `O`의 셈(숨은 물건 · 여정)에는 들지 않는다. 0291: 뜰 남동 단의 여벌은 첫 방패가 되었다(자리 · 번호 그대로).
#[test]
fn the_sanctuarys_old_weapon_chests_keep_their_place_and_hold_a_whetstone_and_the_shield() {
    let def = &sanctuary::DEF;
    assert_eq!(
        def.chest_loot,
        &[
            Loot::Charm(crate::charms::Id::Ear),
            Loot::Stone,
            Loot::Shield(crate::shield::Id::Pilgrim),
            Loot::Weapon(crate::weapons::Id::Hammer),
        ]
    );
    let (mut run, _) = StageRun::start(def);
    let g = run.level.ground();
    let cell = |p: Vec3| g.cell_of(p).unwrap();
    let at: Vec<(usize, usize)> = run.chest.at.iter().map(|p| cell(*p)).collect();
    assert_eq!(at, OLD_SANCTUARY_CHESTS, "the chests keep their place");
    // 성벽길(+3m)의 상자.
    assert!((g.height(run.chest.at[1]) - 3.0).abs() < 0.01);
    run.set_opened(&[1, 2]);
    assert_eq!(
        run.chest.open,
        vec![false, true, true, false],
        "an old record"
    );
    // 상자의 옛 숫돌 자리(0308 — 이제 조각): 기술 점의 셈은 센다 — 숨은 물건 이름(`find_id`)과 겹치지 않는다.
    let id = crate::stage::chest_stone_id(def.find_prefix, 1);
    assert_eq!(id, "sanctuary.stone.chest1");
    assert_eq!(crate::progression::shards(std::slice::from_ref(&id)), 1);
    let o = def.map.chars().filter(|c| *c == 'O').count();
    assert!((0..o + 8).all(|k| crate::stage::find_id(def.find_prefix, Find::Stone, k) != id));
    // 어느 지역의 상자에도 쇠뇌 · 지팡이는 작업층에만.
    for (n, d) in crate::stage::STAGES.iter().enumerate() {
        for w in [crate::weapons::Id::Crossbow, crate::weapons::Id::Staff] {
            assert_eq!(
                d.chest_loot.contains(&Loot::Weapon(w)),
                n == 3,
                "{w:?} in stage {n}"
            );
        }
    }
}

/// 성소 상자 넷의 칸(탑 · 성벽길 · 뜰 남동 단 · 뿌리 굴) — 0274 ⑦ 전과 같다(기록 `chests`의 번호가 이 자리를 가리킨다).
const OLD_SANCTUARY_CHESTS: [(usize, usize); 4] = [(40, 17), (2, 18), (34, 29), (2, 49)];

/// 시험용: 수류탄(쇠뇌의 평타) · 신성한 빛(망치의 RB)을 차례로 — 둘 다 아직 놓여 있다. `rest`면 던진 몸짓이 끝나 손이 빌
/// 때까지(쉬려면 서 있어야 한다), 아니면 창도 던진다(날고 있다 — 손에 돌아오기 전).
fn throw_things(w: &mut World, rest: bool) {
    let t = Tuning::default();
    let go = |w: &mut World, a: Actions, ticks: usize| {
        for k in 0..ticks {
            let a = if k == 0 { a } else { Actions::default() };
            w.step(&a, &t);
        }
    };
    w.set_weapon(crate::weapons::Id::Crossbow);
    w.player.ranged.grenades = 2.0;
    w.player.stamina = 100.0;
    go(
        w,
        Actions {
            attack: true,
            ..Default::default()
        },
        (t[crate::tuning::P::ThrowTime] / (1.0 / 60.0)) as usize + 2,
    );
    let rb = Actions {
        cast: true,
        cast_held: true,
        ..Default::default()
    };
    // RB는 누른 뒤 손을 떠날 때까지 몇 틱 — 놓일 때까지만 걷는다.
    let until = |w: &mut World, done: &dyn Fn(&World) -> bool| {
        for k in 0..60 {
            if done(w) {
                return;
            }
            let a = if k == 0 { rb } else { Actions::default() };
            w.step(&a, &t);
        }
    };
    w.set_weapon(crate::weapons::Id::Hammer);
    until(w, &|w| !w.smites.is_empty());
    if rest {
        for _ in 0..60 {
            if matches!(w.player.state, PState::Idle) {
                break;
            }
            w.step(&Actions::default(), &t);
        }
    } else {
        w.set_weapon(crate::weapons::Id::Spear);
        until(w, &|w| w.rb_out());
        assert!(w.rb_out(), "the javelin is in the air");
    }
    let n = w.placed_counts();
    assert!(n[1] > 0 && n[2] > 0, "smite · bomb {n:?}");
}

/// 0278 고침: 쉬기 · 쉰 화로에서 다시 서기 · 서막 숲에서 다시 서기는 방랑자가 놓거나 던진 것을 모두 치운다 — 쉬기 전 · 쓰러지기 전에
/// 던진 수류탄 · 꽂히기 전의 신성한 빛이 다시 선 뒤에 터지지 않고, 날던 창은 손에 있다(RB가 막히지 않는다).
#[test]
fn resting_and_rising_again_clear_what_the_wanderer_threw() {
    let (mut run, mut w) = StageRun::start(&sanctuary::DEF);
    let i = entrance_rest(&run);
    w.player.pos = run.rests[i] + vec3(0.0, 0.0, 1.0);
    w.player.prev = w.player.pos;
    throw_things(&mut w, true);
    rest_now(&mut run, &mut w, i);
    assert_eq!(run.rest_at.map(|r| r.0), Some(i), "rested");
    assert_eq!(w.placed_counts(), [0; 11], "rest");
    assert!(!w.rb_out());
    // 쉰 화로에서 다시 선다.
    throw_things(&mut w, false);
    w.player.hp = 0;
    assert_eq!(run.tick(&mut w, 1.0 / 60.0), StageOut::Respawned);
    assert_eq!(w.placed_counts(), [0; 11], "respawn at the hearth");
    assert!(!w.rb_out());
    // 서막 숲(쉼터가 없다)에서 깨어난 자리로.
    let (mut run, mut w) = StageRun::start(STAGES[PROLOGUE]);
    throw_things(&mut w, false);
    w.player.hp = 0;
    assert_eq!(run.tick(&mut w, 1.0 / 60.0), StageOut::Respawned);
    assert_eq!(w.placed_counts(), [0; 11], "respawn in the forest");
    assert!(!w.rb_out());
}

/// 0291: 잡몹(서 있는 적 · 떼 마당)이 쓰러지면 스테이지가 그 자리를 앱에 넘긴다(떨굼은 앱이 확률로) — 엘리트 · 문지기는 제 길로,
/// 서막 숲의 잡몹은 떨구지 않는다.
#[test]
fn fallen_mobs_are_handed_to_the_app_for_drops_but_not_elites_or_the_prologue() {
    let t = Tuning::default();
    let kill = |w: &mut World, i: usize| {
        w.enemies[i].hp = 0;
        w.enemies[i].state = EState::Dead;
    };
    let (mut run, mut w) = StageRun::start(&sanctuary::DEF);
    let mob = (0..w.enemies.len())
        .find(|&i| {
            let e = &w.enemies[i];
            !e.boss && e.elite.is_none() && !e.harmless()
        })
        .unwrap();
    let elite = (0..w.enemies.len())
        .find(|&i| w.enemies[i].elite.is_some())
        .unwrap();
    kill(&mut w, mob);
    kill(&mut w, elite);
    w.step(&Actions::default(), &t);
    run.tick(&mut w, 1.0 / 60.0);
    let down = run.take_mobs_down();
    assert_eq!(down.len(), 1);
    assert_eq!(down[0].0, mob);
    assert!(run.take_mobs_down().is_empty(), "taken once");
    let (mut run, mut w) = StageRun::start(&forest::DEF);
    let mob = (0..w.enemies.len()).find(|&i| !w.enemies[i].boss).unwrap();
    kill(&mut w, mob);
    w.step(&Actions::default(), &t);
    run.tick(&mut w, 1.0 / 60.0);
    assert!(
        run.take_mobs_down().is_empty(),
        "the prologue drops nothing"
    );
    // 확률은 표의 값 근처(씨앗 — 같은 씨앗 = 같은 결과).
    let n = (0..20_000u64)
        .filter(|&s| crate::items::mob_drops(s.wrapping_mul(0x9E37_79B9_7F4A_7C15)))
        .count() as f32
        / 20_000.0;
    assert!((n - crate::tuning::MOB_ITEM_DROP).abs() < 0.006, "{n}");
}

/// 재는 탐침(0292 — 판정 시험이 아니다, `cargo test --release stage_tick_cost -- --ignored --nocapture`): 지역마다 어귀에 서서
/// 600틱 — 월드 한 틱(`World::step`)과 스테이지 한 틱(`StageRun::tick`)의 틱당 시간 · 할당(개발판의 세는 할당기 `meter::allocs`).
#[test]
#[ignore]
fn stage_tick_cost() {
    let t = Tuning::default();
    for (i, def) in STAGES.iter().take(REGIONS).enumerate() {
        let (mut run, mut w) = StageRun::start(def);
        let (mut step_ms, mut run_ms) = (0.0f64, 0.0f64);
        let (mut step_n, mut run_n) = (0u64, 0u64);
        const N: u32 = 600;
        for _ in 0..N {
            w.player.hp = PLAYER_HP;
            let (a0, _) = crate::meter::allocs();
            let t0 = std::time::Instant::now();
            w.step(&Actions::default(), &t);
            let t1 = std::time::Instant::now();
            let (a1, _) = crate::meter::allocs();
            run.tick(&mut w, 1.0 / 60.0);
            let t2 = std::time::Instant::now();
            let (a2, _) = crate::meter::allocs();
            step_ms += (t1 - t0).as_secs_f64() * 1000.0;
            run_ms += (t2 - t1).as_secs_f64() * 1000.0;
            step_n += a1 - a0;
            run_n += a2 - a1;
        }
        let n = N as f64;
        eprintln!(
            "region {i}: World::step {:.3}ms {:.0} allocs · StageRun::tick {:.3}ms {:.0} allocs (per tick, {} enemies)",
            step_ms / n,
            step_n as f64 / n,
            run_ms / n,
            run_n as f64 / n,
            w.enemies.len()
        );
    }
    // 앱이 틱마다 묻는 "쉼터가 빛나나"의 기술 판 셈(`plates::can_buy` — 0292 재기에서 틱의 거의 전부였다).
    let b = crate::skills::Board::default();
    let (a0, _) = crate::meter::allocs();
    let t0 = std::time::Instant::now();
    let mut n = 0;
    for total in 0..600u32 {
        n += usize::from(crate::plates::can_buy(&b, total % 12));
    }
    let (a1, _) = crate::meter::allocs();
    eprintln!(
        "plates::can_buy {:.4}ms {:.1} allocs (per call, {n} ready)",
        t0.elapsed().as_secs_f64() * 1000.0 / 600.0,
        (a1 - a0) as f64 / 600.0
    );
}

/// 0315 K3: 집 문은 북쪽 칸이 벽인 바닥 칸에서 그 벽 앞면까지 물러나 붙는다(남쪽 = 화면 쪽을 본다) — 벽 없는 자리에 서면 허공의 문이다.
/// 녹슨 방울은 마을에 한 집만(lore saga 7절 "한 집에만"), 빈 고리 문은 여럿. K2: 흙더미는 서막 숲에 하나, 깨어난 자리 곁(지나간다).
#[test]
fn doors_hang_on_a_north_wall_and_one_rusty_bell_and_one_mound_remain() {
    let count = |lv: &Level, k: PropKind| lv.props.iter().filter(|p| p.kind == k).count();
    for def in STAGES {
        let lv = StageRun::start(def).0.level;
        for p in lv
            .props
            .iter()
            .filter(|p| matches!(p.kind, PropKind::Door | PropKind::DoorBell))
        {
            let (x, z) = lv.cell_of(p.pos + Vec3::Z * DOOR_SET_BACK).unwrap();
            assert!(lv.walkable(x, z), "door at ({x},{z}) stands on floor");
            assert_eq!(
                lv.cell(x, z - 1),
                b'#',
                "door at ({x},{z}) leans on a north wall"
            );
            assert_eq!(
                lv.cell_of(p.pos),
                Some((x, z)),
                "set back stays inside its cell"
            );
        }
    }
    let village = StageRun::start(&village::DEF).0.level;
    assert_eq!(count(&village, PropKind::DoorBell), 1);
    assert!(count(&village, PropKind::Door) >= 3);
    let forest = StageRun::start(&forest::DEF).0.level;
    assert_eq!(count(&forest, PropKind::Mound), 1);
    let mound = forest
        .props
        .iter()
        .find(|p| p.kind == PropKind::Mound)
        .unwrap();
    assert!(
        mound.pos.distance(forest.player_start) < CELL * 3.0,
        "beside the waking spot"
    );
    assert_eq!(mound.kind.half(), Vec2::ZERO, "walk over it");
}

/// 0341: 지역에 선 부르는 엘리트 곁에는 부를 것이 있다 — 부름이 닿는 곳(`CALL_RADIUS`)에, 곁의 동료 깨움(`ALERT_RADIUS`)은 닿지 않는
/// 서 있는 적이 둘 넘게. 지도를 고쳐 엘리트가 외딴 곳에 서게 되면 성질이 아무 일도 안 한다.
#[test]
fn a_calling_elite_stands_where_there_is_someone_to_call() {
    use crate::enemy::Affix;
    use crate::tuning::{ALERT_RADIUS, CALL_RADIUS};
    let mut seen = 0;
    for def in STAGES.iter() {
        if !def
            .elites
            .iter()
            .any(|e| e.2 == Affix::Calling || e.3 == Some(Affix::Calling))
        {
            continue;
        }
        let (_run, w) = StageRun::start(def);
        for bell in w.enemies.iter().filter(|e| e.has(Affix::Calling)) {
            seen += 1;
            let far = w
                .enemies
                .iter()
                .filter(|e| e.state == EState::Idle && e.elite.is_none() && !e.boss)
                .filter(|e| {
                    let d = e.pos.distance(bell.pos);
                    d > ALERT_RADIUS && d <= CALL_RADIUS
                })
                .count();
            assert!(far >= 2, "{}: {far} to call", def.find_prefix);
        }
    }
    assert!(seen >= 1, "some region has a caller");
}

/// 핵을 거둬 문지기를 지운(`open_down` → `drop_keeper`) 뒤에도 적 번호를 든 것이 같은 적을 가리킨다 — 떼 마당의 무리(0310)와 락온.
/// 문지기는 처음에 세워 번호 0이라, 지우면 뒤의 모든 번호가 하나씩 당겨진다(엘리트만 당기던 때는 마당 번호가 옆의 적을 가리켜
/// 남은 마당의 무더기가 엉뚱한 적이 쓰러질 때 터지거나 안 터졌다).
#[test]
fn enemy_ids_follow_their_enemies_after_the_keeper_is_dropped() {
    let mut checked = 0;
    for def in STAGES.iter().filter(|d| !d.prologue) {
        let (mut run, mut w) = StageRun::start(def);
        if run.down_at.is_none() || run.boss.is_none() || run.yards.is_empty() {
            continue;
        }
        let who = |w: &World, i: usize| w.enemies.get(i).map(|e| (e.kind, e.pos));
        let before: Vec<Vec<_>> = run
            .yards
            .iter()
            .map(|y| y.ids.iter().map(|&i| who(&w, i)).collect())
            .collect();
        let locked = run.yards[0].ids[0];
        w.lock = Some(locked);
        let locked_was = who(&w, locked);
        run.open_down(&mut w);
        checked += 1;
        for (k, y) in run.yards.iter().enumerate() {
            for (j, &i) in y.ids.iter().enumerate() {
                assert_eq!(
                    who(&w, i),
                    before[k][j],
                    "{}: yard {k} slot {j} (id {i}) points at another enemy after the keeper left",
                    def.find_prefix
                );
            }
        }
        assert_eq!(
            w.lock.and_then(|i| who(&w, i)),
            locked_was,
            "{}: lock-on follows its enemy",
            def.find_prefix
        );
    }
    assert!(checked > 0, "no stage with a way down");
}

/// 0364(2차 QA): 쓰러져 쉼터에서 다시 서면 문지기는 "잠든 채 가득"이어야 한다(0032). 지난 싸움의 단계 깃발 · 돌아가는 길의 끈이
/// 남으면 안 된다 — 권양지기(작업층)가 사슬을 끊은 뒤(3단계) 쓰러지면, 다시 선 권양지기는 1단계인데도 사슬 없이 빨리 쫓는다.
#[test]
fn a_fallen_wanderer_meets_the_keeper_back_in_its_first_phase() {
    let (mut run, mut w) = StageRun::start(STAGES[3]);
    let b = run.boss.unwrap();
    assert_eq!(w.enemies[b].kind, crate::species::Kind::Overseer);
    rest_now(&mut run, &mut w, 0);
    let b = run.boss.unwrap();
    // 3단계까지 간 싸움.
    w.enemies[b].roused = true;
    w.enemies[b].unchained = true;
    w.enemies[b].hp = 10;
    w.enemies[b].state = EState::Chase;
    w.player.hp = 0;
    assert_eq!(
        tick(&mut run, &mut w, Actions::default()),
        StageOut::Respawned
    );
    let e = &w.enemies[run.boss.unwrap()];
    eprintln!(
        "after respawn: hp={}/{} state={:?} roused={} unchained={}",
        e.hp, e.max_hp, e.state, e.roused, e.unchained
    );
    assert_eq!((e.hp, e.state), (e.max_hp, EState::Dormant));
    assert!(!e.roused);
    assert!(!e.unchained, "the re-stood warden is already unchained");
}

/// 0364(2차 QA): 돌아가는 문지기(0359)의 제자리 · 끝없는 끈이 쓰러진 뒤 다시 선 문지기에 남는다.
#[test]
fn a_keeper_walking_home_rises_at_its_mark_with_the_usual_leash() {
    let (mut run, mut w) = StageRun::start(STAGES[3]);
    let b = run.boss.unwrap();
    let fresh_leash = w.enemies[b].leash;
    let fresh_home = w.enemies[b].home;
    rest_now(&mut run, &mut w, 0);
    // 열린 성소를 떠나 문지기가 돌아가는 중에 쓰러졌다(0359 → 돌아가 잠들기 전).
    run.keeper_goes_home(&mut w);
    w.player.hp = 0;
    assert_eq!(
        tick(&mut run, &mut w, Actions::default()),
        StageOut::Respawned
    );
    let e = &w.enemies[run.boss.unwrap()];
    eprintln!("after respawn: home={:?} leash={}", e.home, e.leash);
    assert_eq!(
        (e.home, e.leash),
        (fresh_home, fresh_leash),
        "the keeper's home/leash from the walk home outlived the respawn"
    );
}

/// 0364(2차 QA): 핵을 거두면(`open_down` → `drop_keeper`) 문지기(번호 0)를 지우고 뒤의 번호가 하나씩 당겨진다. `drop_keeper`는
/// 엘리트 · 마당 · 물결 · 수레 · 락온은 같이 당기지만, 걸어 둔 종(종 치기 `BurstKind::Toll { on }`)은 그대로 — 종은 옆 적의 자리에서 운다.
#[test]
fn a_bell_hung_on_a_foe_rings_on_that_foe_after_the_keeper_is_dropped() {
    use crate::world::skill_tick::{Burst, BurstKind};
    let t = Tuning::default();
    let (mut run, mut w) = StageRun::start(STAGES[1]);
    assert_eq!(run.boss, Some(0), "the keeper stands first");
    let p = w.player.pos;
    // 종을 건 적(왼쪽 6m)과 그 뒤에 선 적(오른쪽 14m) — 둘 다 멈춰 있다.
    let marked = w.spawn(crate::species::Kind::Husk, p + vec3(-6.0, 0.0, 0.0));
    let next = w.spawn(crate::species::Kind::Husk, p + vec3(14.0, 0.0, 0.0));
    for i in [marked, next] {
        w.enemies[i].hp = 500;
        w.enemies[i].max_hp = 500;
        w.enemies[i].state = EState::Recover { t: -1000.0 };
    }
    w.skill_bursts.push(Burst {
        at: w.enemies[marked].pos,
        left: 0.3,
        radius: 2.0,
        damage: 40,
        dose: Default::default(),
        kind: BurstKind::Toll { on: Some(marked) },
    });
    // 문지기를 이기고 핵을 거뒀다.
    run.open_down(&mut w);
    let (marked, next) = (marked - 1, next - 1);
    let on = w.skill_bursts[0].on();
    eprintln!("bell on {on:?}; the marked foe is now {marked}, its neighbour {next}");
    for _ in 0..40 {
        w.player.hp = PLAYER_HP;
        w.step(&Actions::default(), &t);
    }
    let (hm, hn) = (w.enemies[marked].hp, w.enemies[next].hp);
    eprintln!("marked hp {hm}/500, neighbour hp {hn}/500");
    assert!(
        hm < 500 && hn == 500,
        "the bell rang on the wrong foe (marked {hm}, neighbour {hn})"
    );
}

/// 0364(2차 QA): 쓰러져 쉼터에서 다시 서면 체력 · 등잔 · 기력은 가득이 되지만, 지난 싸움의 몸에 붙은 덤(몰아치기 · 되울림 · 칼바람 ·
/// 흐르는 걸음의 남은 초)은 그대로 남는다 — 쓰러짐 장면 동안 월드가 멈춰(`Hold::Freeze`) 줄지도 않는다. 다시 선 방랑자가 큰 기술의
/// 덤을 두른 채 화로 곁에 선다.
#[test]
fn a_fall_leaves_no_fight_buffs_on_the_risen_wanderer() {
    let (mut run, mut w) = StageRun::start(STAGES[0]);
    rest_now(&mut run, &mut w, 0);
    w.player.skill.flurry_left = 6.0;
    w.player.skill.echo_left = 6.0;
    w.player.skill.steady = 6.0;
    w.player.skill.stride = 6.0;
    w.player.hp = 0;
    assert_eq!(run.tick(&mut w, 1.0 / 60.0), StageOut::Respawned);
    let sk = &w.player.skill;
    assert_eq!(
        (sk.flurry_left, sk.echo_left, sk.steady, sk.stride),
        (0.0, 0.0, 0.0, 0.0),
        "the risen wanderer still wears the last fight's buffs"
    );
}

/// 0364: 월드가 든 적 번호는 `World::reindex_enemies` 한 곳에서 당긴다 — 지운 적을 가리키던 것은 비고(그 적이 던진 종 조각은
/// 사라진다), 뒤의 것은 하나씩 당겨진다. 적 번호를 드는 칸을 새로 만들면 여기에도 한 줄.
#[test]
fn reindexing_the_world_moves_every_enemy_id_it_holds() {
    use crate::world::skill_tick::{Burst, BurstKind};
    let (_run, mut w) = StageRun::start(STAGES[1]);
    let p = w.player.pos;
    let b = w.spawn(crate::species::Kind::Husk, p + vec3(6.0, 0.0, 0.0));
    w.lock = Some(b);
    w.player.skill.hop_first = Some(b);
    w.player.skill.ambush_on = Some(0);
    w.skill_bursts.push(Burst {
        at: p,
        left: 0.3,
        radius: 2.0,
        damage: 1,
        dose: Default::default(),
        kind: BurstKind::Toll { on: Some(b) },
    });
    for from in [0, b] {
        w.shards.push(crate::world::Shard {
            pos: p,
            dir: Vec3::X,
            went: 0.0,
            reflected: false,
            from,
        });
    }
    // 뿌리 구멍(0381)의 고리가 친 것도(4차 QA).
    let mut v = crate::world::vent::Vent::new(p, 0.0);
    v.hit = vec![0, b];
    w.vents.push(v);
    // 번호 0을 지웠다고 친다.
    w.reindex_enemies(|i| (i != 0).then(|| i - 1));
    assert_eq!(w.vents.last().unwrap().hit, vec![b - 1]);
    let sk = &w.player.skill;
    assert_eq!(
        (w.lock, sk.hop_first, sk.ambush_on),
        (Some(b - 1), Some(b - 1), None)
    );
    assert_eq!(w.skill_bursts[0].on(), Some(b - 1));
    assert_eq!(
        w.shards.iter().map(|s| s.from).collect::<Vec<_>>(),
        vec![b - 1]
    );
}

/// 0381(성소의 기승전결 — 뿌리 구멍): 구멍 셋이 골든 패스의 차례로 선다. 기 = 다리 위(곁에 적이 없다 — 파동만 혼자 지나간다) ·
/// 승 = 뜰 서쪽(잔재 · 가시짐승 곁) · 전 = 뜰 가운데 북쪽(굳은 잔재 곁 — 고리로 끌어들이면 굳은 것도 휘청인다). 화로 · 깨어나는 자리에는
/// 파동이 닿지 않는다(쉬는 자리가 싸움터가 되지 않게).
#[test]
fn the_sanctuary_root_vents_go_alone_then_among_foes_then_by_the_hardened_husk() {
    use crate::tuning::VENT_REACH;
    let (run, w) = StageRun::start(STAGES[0]);
    assert_eq!(w.vents.len(), 3, "bridge, west courtyard, mid courtyard");
    let flat = |a: Vec3, b: Vec3| vec2(a.x - b.x, a.z - b.z).length();
    let foes = |v: Vec3, r: f32| {
        w.enemies
            .iter()
            .filter(|e| !e.boss && e.alive() && flat(e.pos, v) <= r)
            .collect::<Vec<_>>()
    };
    // 표지는 지도의 줄 차례(북 → 남)로 읽힌다: 가장 남쪽이 다리(기), 다음이 뜰 서쪽(승), 가장 북쪽이 뜰 가운데(전).
    let mut at: Vec<Vec3> = w.vents.iter().map(|v| v.pos).collect();
    at.sort_by(|a, b| b.z.total_cmp(&a.z));
    let [ki, seung, jeon] = [at[0], at[1], at[2]];
    // 기: 다리 위 — 고리가 닿는 곳(+ 몸 하나)에 서 있는 적이 없다.
    let lone = foes(ki, VENT_REACH + 0.8);
    assert!(
        lone.is_empty(),
        "the bridge vent rings alone: {:?}",
        lone.iter()
            .map(|e| (e.kind, e.pos, flat(e.pos, ki)))
            .collect::<Vec<_>>()
    );
    // 승: 잔재 · 가시짐승 사이.
    let mix = foes(seung, VENT_REACH);
    assert!(
        mix.len() >= 3,
        "{} foes by the west courtyard vent",
        mix.len()
    );
    assert!(mix.iter().any(|e| e.kind == Kind::Husk) && mix.iter().any(|e| e.kind == Kind::Thorn));
    // 전: 굳은 잔재가 고리 안에 선다.
    assert!(
        foes(jeon, VENT_REACH)
            .iter()
            .any(|e| e.elite == Some(crate::enemy::Affix::Hardened)),
        "the hardened husk stands in the mid courtyard vent's reach"
    );
    // 화로 · 깨어나는 자리 · 닿는 자리에서 멀다.
    let rests: Vec<Vec3> = run
        .level
        .marks_of('R')
        .chain(run.level.marks_of('P'))
        .chain(run.level.marks_of(ARRIVE_GLYPH))
        .collect();
    for v in &w.vents {
        for r in &rests {
            assert!(
                flat(v.pos, *r) > VENT_REACH + 6.0,
                "vent {:?} rings {:.1}m from a rest spot",
                v.pos,
                flat(v.pos, *r)
            );
        }
    }
    // 다른 지역에는 뿌리 구멍이 없다(지역 하나 = 기믹 하나 — 마을의 것은 깨진 종 조각, 0383). 뿌리 아래만 예외다(0392 4절 — 지나온
    // 장치가 되돌아온다: 뿌리 구멍과 종 조각이 한 방에 섞인다).
    use crate::world::vent::VentKind;
    for k in 1..REGIONS {
        let (_, w) = StageRun::start(STAGES[k]);
        let below = STAGES[k].find_prefix == "below";
        assert_eq!(
            w.vents.iter().any(|v| v.kind == VentKind::Root),
            below,
            "region {k}"
        );
        assert_eq!(
            w.vents.iter().any(|v| v.kind == VentKind::Bell),
            k == 1 || below,
            "bell shards only in the village (region {k})"
        );
    }
    assert!(w.vents.iter().all(|v| v.kind == VentKind::Root));
}

/// 0381 지도 위에서: 다리의 고리는 땅에 선 방랑자를 한 눈금 친다(기). 뜰 가운데 구멍 곁에서 굳은 잔재와 싸우면 고리가 그것을
/// 휘청이게 한다(전 — 피해 없이, `VENT_STAGGER`).
#[test]
fn on_the_sanctuary_map_the_bridge_ring_hits_and_the_mid_ring_staggers_the_hardened_husk() {
    use crate::tuning::{HP_UNIT, VENT_STAGGER};
    let t = Tuning::default();
    let (mut run, mut w) = StageRun::start(STAGES[0]);
    run.intro = 0.0;
    let mut at: Vec<Vec3> = w.vents.iter().map(|v| v.pos).collect();
    at.sort_by(|a, b| b.z.total_cmp(&a.z));
    // 기: 다리 위, 구멍에서 북쪽으로 4m.
    let spot = at[0] + vec3(0.0, 0.0, -4.0);
    let hp = w.player.hp;
    let mut hit = false;
    for _ in 0..((w.vents[0].cycle() + 0.5) * 60.0) as usize {
        w.player.pos = vec3(spot.x, w.ground_y(spot), spot.z);
        w.step(&Actions::default(), &t);
        run.tick(&mut w, 1.0 / 60.0);
        if w.player.hp < hp {
            hit = true;
            break;
        }
    }
    assert!(hit, "the bridge ring found the wanderer");
    // 한 대(덧옷이 덜 다치게 할 수 있다 — 한 눈금을 넘지 않는다).
    assert!(hp - w.player.hp <= HP_UNIT);
    // 전: 굳은 잔재를 깨워 구멍 곁에 둔다 — 고리가 지나가면 휘청인다.
    let jeon = at[2];
    let x = (0..w.enemies.len())
        .find(|&i| w.enemies[i].elite == Some(crate::enemy::Affix::Hardened))
        .expect("hardened husk");
    let near = jeon + vec3(3.0, 0.0, 0.0);
    w.unhurt = true;
    let hx = w.enemies[x].hp;
    let mut staggered = false;
    for _ in 0..((w.vents[0].cycle() * 2.0) * 60.0) as usize {
        w.player.pos = vec3(near.x - 1.5, w.ground_y(near), near.z - 6.0);
        if !matches!(w.enemies[x].state, EState::Stagger { .. }) {
            w.enemies[x].state = EState::Chase;
            w.enemies[x].pos = vec3(near.x, w.ground_y(near), near.z);
        }
        w.step(&Actions::default(), &t);
        run.tick(&mut w, 1.0 / 60.0);
        if let EState::Stagger { dur, .. } = w.enemies[x].state {
            if (dur - VENT_STAGGER).abs() < 1e-4 {
                staggered = true;
                break;
            }
        }
    }
    assert!(staggered, "the mid ring staggered the hardened husk");
    assert_eq!(w.enemies[x].hp, hx, "no harm from the ring");
}

/// 0382 정원의 포자 버섯 기승전결: 기 = 낮은터에 혼자 하나(쳐다보는 거리의 두 배 안에 치는 적이 없다 — 다가와 터져 락온이 풀리는
/// 것만 본다) · 승 = 다른 적 곁에 셋(0346 그대로) · 전 = 웅덩이 가운데 굳은 등딱지짐승 곁에 하나(같이 다가와 안개에 든다).
#[test]
fn the_garden_sporecaps_go_alone_then_among_foes_then_by_the_hardened_shellback() {
    use crate::enemy::Affix;
    use crate::tuning::SIGHT_RANGE;
    let (run, w) = StageRun::start(&garden::DEF);
    let g = run.level.ground();
    let flat = |a: Vec3, b: Vec3| vec2(a.x - b.x, a.z - b.z).length();
    let mut caps: Vec<Vec3> = w
        .enemies
        .iter()
        .filter(|e| e.kind == Kind::Sporecap)
        .map(|e| e.pos)
        .collect();
    assert_eq!(caps.len(), 5);
    let foes = |at: Vec3, r: f32| {
        w.enemies
            .iter()
            .filter(|e| {
                !e.boss && !e.harmless() && e.kind != Kind::Sporecap && flat(e.pos, at) <= r
            })
            .count()
    };
    // 기: 가장 남쪽 — 낮은터(행 46..50), 곁에 치는 적이 없다.
    caps.sort_by(|a, b| b.z.total_cmp(&a.z));
    let ki = caps.remove(0);
    let (_, row) = g.cell_of(ki).unwrap();
    assert!(
        (46..=50).contains(&row),
        "the lone sporecap stands in the hollow: row {row}"
    );
    assert_eq!(foes(ki, SIGHT_RANGE * 2.0), 0, "it bursts alone");
    // 전: 굳은 등딱지짐승 곁(몸 둘쯤).
    let x = w
        .enemies
        .iter()
        .find(|e| e.kind == Kind::Shell && e.elite == Some(Affix::Hardened))
        .expect("the hardened shellback");
    let by_x = caps
        .iter()
        .position(|c| flat(*c, x.pos) <= 3.5)
        .expect("a sporecap stands by the hardened shellback");
    caps.remove(by_x);
    // 승: 나머지 셋은 다른 적 곁(본길의 첫 무리는 조금 떨어져 선다 — 같이 깨는 거리).
    for c in &caps {
        assert!(foes(*c, 12.0) >= 1, "{c:?} stands among foes");
    }
}

/// 0382 정원 지도 위에서(결): 이끼 덮인 문지기가 깨어 2단계가 되면, 가까이 선 방랑자 앞에서 제 둘레로 포자를 뿜는다 — 안개가
/// 서고 그 안의 문지기는 락온에 안 잡힌다.
#[test]
fn on_the_garden_map_the_roused_mossward_puffs_spores() {
    let t = Tuning::default();
    let (mut run, mut w) = StageRun::start(&garden::DEF);
    run.intro = 0.0;
    let m = (0..w.enemies.len())
        .find(|&i| w.enemies[i].kind == Kind::Mossward)
        .expect("the mossward");
    let at = w.enemies[m].pos;
    {
        let en = &mut w.enemies[m];
        en.state = EState::Chase;
        en.waking = false;
        en.roused = true;
        en.atk_count = crate::tuning::MOSS_PUFF_AT;
    }
    w.unhurt = true;
    let spot = at + vec3(0.0, 0.0, 4.0);
    let mut puffed = false;
    for _ in 0..(6.0 * 60.0) as usize {
        w.player.pos = vec3(spot.x, w.ground_y(spot), spot.z);
        w.step(&Actions::default(), &t);
        run.tick(&mut w, 1.0 / 60.0);
        if w.clouds
            .iter()
            .any(|c| flat_d(c.pos, w.enemies[m].pos) < 0.5)
        {
            puffed = true;
            break;
        }
    }
    assert!(puffed, "the roused warden puffs around itself");
    assert!(w.fogged(w.enemies[m].pos));
}

fn flat_d(a: Vec3, b: Vec3) -> f32 {
    vec2(a.x - b.x, a.z - b.z).length()
}

/// 4차 QA(0380 고침): 비킬 자리에서 굴의 적을 받으면 적은 방랑자 곁 — 레일 가장자리에 선다. 수레는 레일 두 줄을 다 덮으므로,
/// 북쪽 수레가 예고를 띄울 때 들어서도 그다음 지나가는 수레(한 바퀴 안)가 굴의 적 둘 이상을 친다. 비킬 자리의 방랑자는 맞지 않는다.
#[test]
fn stepping_in_on_the_north_cart_warning_lets_the_next_pass_hit_the_den() {
    use crate::tuning::{CART_SPEED, CART_WAIT};
    let t = Tuning::default();
    let (mut run, mut w) = StageRun::start(STAGES[3]);
    run.intro = 0.0;
    w.unhurt = true;
    let k = (0..w.carts.len())
        .filter(|&k| {
            let c = &w.carts[k];
            !c.boss && (c.a.x - c.b.x).abs() > (c.a.z - c.b.z).abs()
        })
        .min_by(|&i, &j| w.carts[i].a.z.total_cmp(&w.carts[j].a.z))
        .unwrap();
    let rz = w.carts[k].a.z;
    let den: Vec<usize> = (0..w.enemies.len())
        .filter(|&i| {
            let p = w.enemies[i].pos;
            p.z < rz - 1.5 && p.z > rz - 12.0 && p.x > w.carts[k].a.x - 5.0 && p.x < w.carts[k].b.x
        })
        .collect();
    // 화로 곁에서 기다린다 — 북쪽 수레가 굴 입구 앞(서쪽 끝)에서 예고를 띄울 때까지.
    let far = run.level.at(6, 20) + vec3(0.0, run.level.height(6, 20).unwrap(), 0.0);
    let mut ticks = 0;
    loop {
        w.player.pos = far;
        w.player.prev = far;
        w.step(&Actions::default(), &t);
        run.tick(&mut w, 1.0 / 60.0);
        ticks += 1;
        let c = &w.carts[k];
        if ticks > 600 && c.at == 0.0 && c.telling().is_some() {
            break;
        }
        assert!(ticks < 60 * 60);
    }
    assert!(
        den.iter().all(|&i| w.enemies[i].state == EState::Idle),
        "the den is quiet"
    );
    let hp0 = w.player.hp;
    w.unhurt = false;
    let spot = run.level.at(13, 20) + vec3(0.0, run.level.height(13, 20).unwrap(), 0.0);
    // 한 바퀴 = 두 끝에서 쉬기 둘 + 레일 왕복.
    let lap = 2.0 * CART_WAIT + 2.0 * w.carts[k].len() / CART_SPEED;
    let mut hit: Vec<usize> = Vec::new();
    for _ in 0..((lap + 1.5) * 60.0) as usize {
        w.player.pos = spot;
        w.player.prev = spot;
        w.player.hp = hp0;
        w.step(&Actions::default(), &t);
        run.tick(&mut w, 1.0 / 60.0);
        assert!(
            !w.carts[k].hit_player,
            "the cart misses the wanderer on the dodge spot"
        );
        for &i in &w.carts[k].hit {
            if den.contains(&i) && !hit.contains(&i) {
                hit.push(i);
            }
        }
    }
    assert!(
        hit.len() >= 2,
        "the next pass sweeps the den off the rail's edge: {hit:?}"
    );
}

/// 4차 QA(0381 고침): 뿌리 구멍의 예고 소리는 문지기의 고리 예고와 같다 — 문지기 싸움터 바닥은 어느 칸도 구멍 소리가 들리는
/// 거리(`VENT_HEARD`) 안에 들지 않는다(싸움 중 문지기의 예고로 헷갈리지 않게).
#[test]
fn no_root_vent_is_heard_inside_the_warden_arena() {
    use crate::tuning::VENT_HEARD;
    let (run, w) = StageRun::start(STAGES[0]);
    assert!(!w.vents.is_empty());
    let mut cells = 0;
    for row in 1..12 {
        for col in 15..28 {
            let c = run.level.cell(col, row);
            if c == b'#' || c == b' ' {
                continue;
            }
            let p = run.level.at(col, row);
            let p = vec3(p.x, w.ground_y(p), p.z);
            cells += 1;
            for v in &w.vents {
                assert!(
                    v.pos.distance(p) > VENT_HEARD,
                    "({col},{row}) hears a vent {:.1} m away",
                    v.pos.distance(p)
                );
            }
        }
    }
    assert!(cells > 100, "the arena floor: {cells}");
}
/// 0383 마을의 깨진 종 조각 기승전결: 기 = 위쪽 거주지, 도착 곁(곁에 치는 적이 없다 — 고리만 혼자 지나간다, 도착 자리에는
/// 닿지 않는다) · 승 = 골목(고리 안에 적이 여럿) · 전 = 집게의 터(고리가 엎드린 집에 닿는다) · 결 = 깨진 종지기(그대로).
/// 화로 · 깨어나는 자리 · 닿는 자리에는 고리가 닿지 않는다.
#[test]
fn the_village_bell_shards_go_alone_then_among_foes_then_by_the_hermits_house() {
    use crate::tuning::BELL_REACH;
    use crate::world::vent::VentKind;
    let (run, w) = StageRun::start(&village::DEF);
    let bells: Vec<Vec3> = w
        .vents
        .iter()
        .filter(|v| v.kind == VentKind::Bell)
        .map(|v| v.pos)
        .collect();
    assert_eq!(bells.len(), 3, "residence, alley, the hermit's lot");
    assert_eq!(w.vents.len(), 3, "no root vents in the village");
    // 줄 차례(북 → 남): 가장 북쪽이 집게의 터(전), 다음이 골목(승), 가장 남쪽이 거주지(기).
    let mut at = bells.clone();
    at.sort_by(|a, b| b.z.total_cmp(&a.z));
    let [ki, seung, jeon] = [at[0], at[1], at[2]];
    let hostile = |v: Vec3, r: f32| {
        w.enemies
            .iter()
            .filter(|e| !e.boss && e.alive() && !e.docile && !e.harmless() && flat_d(e.pos, v) <= r)
            .count()
    };
    // 기: 고리 둘레(+4m) 안에 치는 적이 없다 · 도착 자리는 고리 밖.
    assert_eq!(
        hostile(ki, BELL_REACH + 4.0),
        0,
        "the residence shard rings alone"
    );
    let arrive = run.level.player_start;
    assert!(
        flat_d(ki, arrive) > BELL_REACH + 1.5,
        "seen from the arrival, out of reach"
    );
    assert!(
        flat_d(ki, arrive) < BELL_REACH + 6.0,
        "but close enough to see"
    );
    // 승: 골목 가운데 — 고리 안에 적이 셋 넘게.
    assert!(
        hostile(seung, BELL_REACH) >= 3,
        "{}",
        hostile(seung, BELL_REACH)
    );
    assert!(run.zone_at(seung) == 1, "in the root alley");
    // 전: 터 안, 집게의 집에 고리가 닿는다.
    let home = run.level.marks_of(FIELD_GLYPH).next().unwrap();
    assert!(run.on_field_ground(jeon));
    assert!(
        flat_d(jeon, home) < BELL_REACH,
        "the ring reaches the house"
    );
    // 쉬는 자리에는 닿지 않는다.
    let rests: Vec<Vec3> = run
        .level
        .marks_of('R')
        .chain(run.level.marks_of('P'))
        .chain(run.level.marks_of(ARRIVE_GLYPH))
        .chain(run.level.marks_of(UP_GLYPH))
        .collect();
    for b in &bells {
        for r in &rests {
            assert!(
                flat_d(*b, *r) > BELL_REACH + 1.5,
                "{b:?} rings {:.1}m from a rest spot",
                flat_d(*b, *r)
            );
        }
    }
}

/// 0383 지도 위에서(전): 집게의 터에 들어서 엎드린 집 곁에 서도 일어나지 않고, 터의 종 조각이 울리면 그 고리에 집째 일어난다.
#[test]
fn on_the_village_map_the_lot_shard_rings_the_hermit_awake() {
    use crate::world::vent::VentKind;
    let t = Tuning::default();
    let (mut run, mut w) = StageRun::start(&village::DEF);
    run.intro = 0.0;
    w.unhurt = true;
    let h = (0..w.enemies.len())
        .find(|&i| w.enemies[i].kind == Kind::Hermit)
        .expect("the hermit");
    let home = w.enemies[h].pos;
    assert!(w.enemies[h].lying());
    // 종 조각을 쉬는 처음으로 돌린다(다음 고리까지 한 바퀴를 다 기다리게) — 그동안 곁에 서도 그대로다.
    let lot = w
        .vents
        .iter_mut()
        .filter(|v| v.kind == VentKind::Bell)
        .min_by(|a, b| a.pos.z.total_cmp(&b.pos.z))
        .unwrap();
    lot.t = 0.0;
    let cycle = lot.cycle();
    let spot = home + vec3(-4.0, 0.0, 6.0);
    let mut woke_at = None;
    for i in 0..((cycle + 0.5) * 60.0) as usize {
        w.player.pos = vec3(spot.x, w.ground_y(spot), spot.z);
        w.step(&Actions::default(), &t);
        run.tick(&mut w, 1.0 / 60.0);
        if !w.enemies[h].lying() {
            woke_at = Some(i as f32 / 60.0);
            break;
        }
    }
    let at = woke_at.expect("the lot's ring shook the hermit out");
    assert!(
        at > crate::tuning::BELL_REST,
        "not before the shard rang ({at}s)"
    );
}

/// 0384 울림이 머무는 곳의 울림판 기승전결: 기 = 내려선 마당(판 셋 — 곁에 적이 없다, 돌만 혼자 뜬다) · 승 = 줄 매단 길과
/// 양옆 방(판 넷 — 판마다 곁에 적이 있다) · 전 = 되울림 방(판 넷 모두 되울림 — 소리는 늦게, 판의 맞은편 벽에서) · 결 = 줄을
/// 쥔 몸(줄 판 넷 — 혼자 돌지 않고 문지기가 줄을 당길 때만 뜬다). 화로 · 깨어나는 자리 · 닿는 자리와 문지기의 싸움터에는 혼자
/// 도는 판이 들리지 않는다.
#[test]
fn the_resonance_plates_go_alone_then_among_foes_then_echo_from_the_far_wall() {
    use crate::tuning::{PLATE_HEARD, PLATE_R};
    use crate::world::vent::VentKind;
    let def = STAGES[4];
    assert_eq!(def.find_prefix, "echo");
    let (run, w) = StageRun::start(def);
    assert!(w.vents.iter().all(|v| v.kind == VentKind::Plate));
    assert_eq!(w.vents.len(), 15);
    let flat = |a: Vec3, b: Vec3| vec2(a.x - b.x, a.z - b.z).length();
    let row = |p: Vec3| run.level.cell_of(p).expect("on the map").1;
    let foes = |v: Vec3, r: f32| {
        w.enemies
            .iter()
            .filter(|e| !e.boss && e.alive() && flat(e.pos, v) <= r)
            .count()
    };
    let (mut ki, mut seung, mut jeon, mut gyeol) = (0, 0, 0, 0);
    for v in &w.vents {
        assert_eq!(v.pulled, row(v.pos) <= 12, "{:?}", v.pos);
        match row(v.pos) {
            1..=12 => {
                gyeol += 1;
                assert!(v.idle_rope() && v.echo.is_none());
            }
            47.. => {
                ki += 1;
                assert!(v.echo.is_none());
                assert_eq!(
                    foes(v.pos, PLATE_R + 1.5),
                    0,
                    "the yard plate at {:?} lifts alone",
                    v.pos
                );
            }
            34..=46 => {
                seung += 1;
                assert!(v.echo.is_none());
                // 회랑의 판은 곁에 적이 있다. 서쪽 곁방의 판 둘은 필드 보스의 터(0384 9절 3에서 달팽이가 선다).
                if run.level.cell_of(v.pos).unwrap().0 >= 16 {
                    assert!(
                        foes(v.pos, PLATE_R + 6.0) >= 1,
                        "foes by the plate at {:?}",
                        v.pos
                    );
                }
            }
            18..=33 => {
                jeon += 1;
                let wall = v.echo.expect("every echo-room plate echoes");
                // 소리는 판의 맞은편, 방 가운데보다 멀리서.
                assert!(
                    flat(wall, v.pos) > PLATE_HEARD * 0.5,
                    "{:?} → {wall:?}",
                    v.pos
                );
            }
            r => panic!("a plate in row {r}"),
        }
    }
    assert_eq!((ki, seung, jeon, gyeol), (3, 4, 4, 4));
    let rests: Vec<Vec3> = run
        .level
        .marks_of('R')
        .chain(run.level.marks_of('P'))
        .chain(run.level.marks_of(ARRIVE_GLYPH))
        .collect();
    for v in &w.vents {
        for r in &rests {
            assert!(
                flat(v.pos, *r) > PLATE_R + 4.0,
                "plate {:?} lifts {:.1}m from a rest spot",
                v.pos,
                flat(v.pos, *r)
            );
        }
    }
    // 문지기의 싸움터(위 방, 줄 0~12)에서는 판도 되울림도 들리지 않는다.
    for r in 1..13 {
        for c in 10..35 {
            let cell = run.level.cell(c, r);
            if cell == b'#' || cell == b' ' {
                continue;
            }
            let p = run.level.at(c, r);
            for v in w.vents.iter().filter(|v| !v.pulled) {
                assert!(flat(v.pos, p) > PLATE_HEARD, "({c},{r}) hears a plate");
                if let Some(e) = v.echo {
                    assert!(flat(e, p) > PLATE_HEARD, "({c},{r}) hears an echo");
                }
            }
        }
    }
    // 다른 지역에는 울림판이 없다(지역 하나 = 기믹 하나). 뿌리 아래만 예외다(0392 4절 — 지나온 장치가 되돌아온다).
    for (k, def) in STAGES.iter().enumerate().filter(|&(k, _)| k != 4) {
        let (_, w) = StageRun::start(def);
        assert_eq!(
            w.vents.iter().any(|v| v.kind == VentKind::Plate),
            def.find_prefix == "below",
            "region {k}"
        );
    }
}

/// 0386 뿌리의 안쪽의 당기는 뿌리 기승전결: 기 = 내려선 마당(줄 하나 — 곁에 적이 없다, 끌려 보기만) · 승 = 엮인 회랑(줄 둘 —
/// 끝에 적이 기다린다) · 전 = 마디의 방(줄 넷 — 마디가 방 가운데로 모여 적을 한데 끌어 부딪히게) · 결 = 쥔 것의 자리(줄 다섯 —
/// 손가락이 하나씩 쥐었다, 0386 7절: 마디가 모두 손 쪽이고 제 박자로 돌지 않는다). 줄은 화로 · 깨어나는 자리 · 닿는 자리를 지나지
/// 않고, 마디는 줄의 한쪽 끝이다. 다른 지역에는 뿌리줄이 없다.
#[test]
fn the_inner_roots_pull_alone_then_toward_foes_then_into_the_middle() {
    let def = STAGES[5];
    assert_eq!(def.find_prefix, "root");
    let (run, w) = StageRun::start(def);
    assert_eq!(w.roots.len(), 12);
    let hand = w.enemies[run.boss.expect("the keeper")].pos;
    assert_eq!(w.enemies[run.boss.unwrap()].kind, Kind::Grasp);
    let flat = |a: Vec3, b: Vec3| vec2(a.x - b.x, a.z - b.z).length();
    let row = |p: Vec3| run.level.cell_of(p).expect("on the map").1;
    let foes = |v: Vec3, r: f32| {
        w.enemies
            .iter()
            .filter(|e| !e.boss && e.alive() && flat(e.pos, v) <= r)
            .count()
    };
    // 마디의 방(열 6 ~ 38 · 줄 18 ~ 35, 폭 64 m)의 한가운데 — 바람개비의 마디 넷이 열두 m 안에 모인다.
    let middle = run.level.at(22, 26);
    let (mut ki, mut seung, mut jeon, mut gyeol) = (0, 0, 0, 0);
    let mut fingers: Vec<u8> = Vec::new();
    for r in &w.roots {
        let len = r.len();
        assert!(
            (6.0 * CELL - CELL..=14.0 * CELL).contains(&len),
            "a root {len:.1}m long"
        );
        assert!(r.along(r.knot).is_some(), "the knot lies on its root");
        let mid = r.tail.lerp(r.knot, 0.5);
        assert_eq!(
            r.finger.is_some(),
            row(mid) < 13,
            "only the arena's lines are held"
        );
        // 기의 줄만 방랑자를 기다린다(Stage 6 QA — 들어서면 처음 한 번 끌린다).
        assert_eq!(r.waits, row(mid) >= 50, "only the yard's line waits");
        match row(mid) {
            // 결(줄 0 ~ 12): 손가락이 쥔 줄 — 마디는 손 쪽 끝(꼬리보다 손에 가깝다), 손에서 8 m 안.
            ..=12 => {
                gyeol += 1;
                fingers.push(r.finger.expect("held"));
                assert!(
                    flat(r.knot, hand) < flat(r.tail, hand),
                    "drawn toward the hand"
                );
                assert!(
                    flat(r.knot, hand) <= 4.0 * CELL,
                    "a finger's knot by the hand"
                );
                assert!(r.idle(), "a held line waits for the hand");
            }
            50.. => {
                ki += 1;
                // 마당(줄 50 ~ 58)에는 적이 없다 — 회랑 어귀의 적은 벽 너머라 거리로 세지 않는다.
                let yard = w
                    .enemies
                    .iter()
                    .filter(|e| {
                        !e.boss && e.alive() && !e.harmless() && (50..59).contains(&row(e.pos))
                    })
                    .count();
                // 뿌리 들쥐(0386 6절 — 덤비지 않는 생명체)는 이 줄 위를 오간다 — 적이 아니다.
                assert_eq!(yard, 0, "the yard root at {mid:?} pulls alone");
            }
            35..=49 => {
                seung += 1;
                assert!(
                    foes(r.knot, 8.0) >= 1,
                    "foes wait by the knot at {:?}",
                    r.knot
                );
            }
            14..=34 => {
                jeon += 1;
                assert!(
                    flat(r.knot, middle) <= 6.0 * CELL,
                    "the knot at {:?} draws to the middle",
                    r.knot
                );
            }
            r => panic!("a root in row {r}"),
        }
    }
    assert_eq!((ki, seung, jeon, gyeol), (1, 2, 4, 5));
    fingers.sort();
    assert_eq!(fingers, vec![0, 1, 2, 3, 4], "one line a finger");
    // 줄마다 박자가 엇갈린다 — 한 방의 줄이 한꺼번에 끌지 않는다(손가락이 쥔 줄은 손이 당길 때만이라 빼고 센다).
    let free: Vec<_> = w.roots.iter().filter(|r| r.finger.is_none()).collect();
    for (i, a) in free.iter().enumerate() {
        for b in &free[i + 1..] {
            assert!((a.t - b.t).abs() > 0.1, "two roots keep one beat");
        }
    }
    let rests: Vec<Vec3> = run
        .level
        .marks_of('R')
        .chain(run.level.marks_of('P'))
        .chain(run.level.marks_of(ARRIVE_GLYPH))
        .collect();
    for r in &w.roots {
        for p in &rests {
            assert!(r.along(*p).is_none(), "a root runs over the rest at {p:?}");
            assert!(flat(r.knot, *p) > 2.0 * CELL, "a knot by the rest at {p:?}");
        }
    }
    // 다른 지역에는 뿌리줄이 없다(지역 하나 = 기믹 하나). 뿌리 아래만 예외다(0392 4절 — 지나온 장치가 되돌아온다).
    for (k, def) in STAGES.iter().enumerate().filter(|&(k, _)| k != 5) {
        let (_, w) = StageRun::start(def);
        assert_eq!(w.roots.is_empty(), def.find_prefix != "below", "region {k}");
    }
}

/// 0384 결: 깨어난 줄을 쥔 몸은 줄 곁에 머물며 당기고, 당길 때마다 싸움터의 줄 판이 뜬다(방랑자 쪽 — 싸움터 밖의 판은 그대로).
#[test]
fn the_ropeholder_pulls_the_arena_plates_and_keeps_to_its_rope() {
    use crate::tuning::ROPE_LEN;
    let def = STAGES[4];
    let (run, mut w) = StageRun::start(def);
    let t = Tuning::default();
    let b = (0..w.enemies.len())
        .find(|&i| w.enemies[i].boss)
        .expect("the gate keeper");
    let anchor = w.enemies[b].anchor;
    w.enemies[b].state = EState::Chase;
    // 방랑자는 싸움터의 남동쪽 판 곁(문 안쪽)에 서 있다.
    let spot = run.level.at(26, 9);
    let mut lifted = Vec::new();
    for _ in 0..(12.0 / crate::tuning::TICK_DT) as usize {
        w.player.pos = spot;
        w.player.hp = w.player.max_hp;
        for e in w.step(&Actions::default(), &t) {
            if let crate::world::Event::PlateLift { at } = e {
                if run.level.cell_of(at).is_some_and(|c| c.1 <= 12) {
                    lifted.push(at);
                }
            }
        }
        let en = &w.enemies[b];
        let off = vec2(en.pos.x - anchor.x, en.pos.z - anchor.z).length();
        assert!(off <= ROPE_LEN + 0.05, "{off:.2}m from the rope");
    }
    assert!(!lifted.is_empty(), "the pulls lift plates");
    let near = run.level.at(27, 9);
    for at in &lifted {
        assert!(
            vec2(at.x - near.x, at.z - near.z).length() < 0.1,
            "lifted {at:?}, not the plate by the wanderer"
        );
    }
}

/// 9차 QA(0384 고침): 줄을 쥔 몸은 줄에서 나오지 않는다 — 그래서 당김의 고리가 싸움터의 어느 바닥에도 닿는다. 줄에서 가장 먼
/// 자리에 가만히 선 방랑자도 1단계의 당김만으로 맞는다(멀리 서서 원거리로만 치면 한 대도 안 맞던 자리가 없다).
#[test]
fn the_ropeholders_pull_reaches_every_corner_of_its_arena() {
    let def = STAGES[4];
    let (run, mut w) = StageRun::start(def);
    let t = Tuning::default();
    let b = (0..w.enemies.len())
        .find(|&i| w.enemies[i].boss)
        .expect("the gate keeper");
    let anchor = w.enemies[b].anchor;
    let reach = w.enemies[b].def().wave_radius;
    let mut far = (0.0, Vec3::ZERO);
    for r in 1..13 {
        for c in 10..35 {
            let cell = run.level.cell(c, r);
            if cell == b'#' || cell == b' ' {
                continue;
            }
            let p = run.level.ground().center(c, r);
            let d = vec2(p.x - anchor.x, p.z - anchor.z).length();
            assert!(d + 0.5 < reach, "({c},{r}) is {d:.1}m from the rope");
            if d > far.0 {
                far = (d, p);
            }
        }
    }
    assert!(far.0 > 12.0, "the far corner: {:.1}m", far.0);
    w.enemies[b].state = EState::Chase;
    let start = w.player.max_hp;
    for _ in 0..(12.0 / crate::tuning::TICK_DT) as usize {
        w.player.pos = far.1;
        w.step(&Actions::default(), &t);
        if w.player.hp < start {
            break;
        }
    }
    assert!(!w.enemies[b].roused);
    assert!(w.player.hp < start, "the pull never reached {:.1}m", far.0);
}

/// 10차 QA: 줄을 쥔 몸의 싸움터 어느 칸에 서 있어도(기둥 뒤 포함) 당김의 고리가 온다 — 기둥이 곧은 길을 막아 돌아가는 길(`way`)이
/// 잡혀도 줄에 묶인 몸은 걷지 않고 당긴다.
#[test]
fn the_ropeholder_pulls_even_when_a_pillar_hides_the_wanderer() {
    let def = STAGES[4];
    let t = Tuning::default();
    let (run, _) = StageRun::start(def);
    let mut cells = Vec::new();
    for r in 1..13 {
        for c in 10..35 {
            let cell = run.level.cell(c, r);
            if cell == b'#' || cell == b' ' || cell == b'i' || cell == b'W' {
                continue;
            }
            cells.push((c, r));
        }
    }
    let mut safe = Vec::new();
    for roused in [false, true] {
        for &(c, r) in &cells {
            let (run, mut w) = StageRun::start(def);
            let b = (0..w.enemies.len())
                .find(|&i| w.enemies[i].boss)
                .expect("the gate keeper");
            w.enemies[b].state = EState::Chase;
            w.enemies[b].roused = roused;
            let p = run.level.at(c, r);
            let start = w.player.max_hp;
            let mut hit = false;
            for _ in 0..(15.0 / crate::tuning::TICK_DT) as usize {
                w.player.pos = vec3(p.x, w.player.pos.y, p.z);
                w.player.hp = start;
                w.step(&Actions::default(), &t);
                if w.player.hp < start {
                    hit = true;
                    break;
                }
            }
            if !hit {
                safe.push((c, r, roused));
            }
        }
    }
    assert!(safe.is_empty(), "never hit in 15s at {safe:?}");
}

/// 10차 QA: 소리 삼키는 달팽이의 곁방 어느 바닥에 서 있어도(판에서 10 m 밖 — 들이받기가 안 닿는 자리 포함) 깨어 싸우는 달팽이의
/// 고리가 온다 — 곁방 끝은 판에서 18.9 m, 고리는 20 m.
#[test]
fn the_snails_spat_ring_reaches_every_corner_of_its_side_room() {
    let def = STAGES[4];
    let t = Tuning::default();
    let (run, w) = StageRun::start(def);
    let s = (0..w.enemies.len())
        .find(|&i| w.enemies[i].kind == Kind::Snail)
        .expect("the snail");
    let (home, _) = w.enemies[s].home.expect("seated");
    let reach = w.enemies[s].def().wave_radius;
    let mut cells = Vec::new();
    for r in 34..44 {
        for c in 2..15 {
            let cell = run.level.cell(c, r);
            if cell == b'#' || cell == b' ' {
                continue;
            }
            let p = run.level.at(c, r);
            let d = vec2(p.x - home.x, p.z - home.z).length();
            assert!(d + 0.5 < reach, "({c},{r}) is {d:.1}m from the plate");
            // 들이받기가 닿는 곳은 이미 맞는다 — 판에서 10 m 밖만 본다.
            if d > 10.0 {
                cells.push((c, r, p));
            }
        }
    }
    assert!(cells.len() > 20, "{} far cells", cells.len());
    let mut safe = Vec::new();
    for &(c, r, p) in &cells {
        let (_, mut w) = StageRun::start(def);
        w.enemies[s].state = EState::Chase;
        w.enemies[s].stand = 1.0;
        let start = w.player.max_hp;
        let mut hit = false;
        for _ in 0..(40.0 / crate::tuning::TICK_DT) as usize {
            w.player.pos = vec3(p.x, w.player.pos.y, p.z);
            w.player.hp = start;
            w.step(&Actions::default(), &t);
            if w.player.hp < start {
                hit = true;
                break;
            }
        }
        if !hit {
            safe.push((c, r));
        }
    }
    assert!(safe.is_empty(), "never hit in 40s at {safe:?}");
}

/// 12차 QA: 줄을 쥔 몸의 고리는 벽 너머를 치지 않는다 — 깨운 뒤 문 남쪽 방으로 물러나 문에서 비껴 선 칸(쉼터 화톳불 곁 포함)은 1분을
/// 서 있어도 맞지 않는다(#82 뒤로 벽 너머 쉼터까지 쳤다). 문으로 곧게 보이는 칸은 그대로 맞는다.
#[test]
fn the_ropeholders_rings_stop_at_the_walls() {
    let def = STAGES[4];
    let t = Tuning::default();
    let (run, _) = StageRun::start(def);
    let rest = run
        .level
        .marks
        .iter()
        .find(|(g, _)| *g == 'R')
        .map(|&(_, p)| p)
        .expect("the hearth south of the gate");
    let mut cells: Vec<(usize, usize)> = Vec::new();
    for r in 14..18 {
        for c in [17, 18, 26, 27] {
            assert_ne!(run.level.cell(c, r), b'#');
            cells.push((c, r));
        }
    }
    let hidden = |p: Vec3| p.x.abs() >= 8.0;
    assert!(cells.iter().any(|&(c, r)| {
        let p = run.level.at(c, r);
        (p.x - rest.x).abs() < 0.1 && (p.z - rest.z).abs() < 0.1
    }));
    let mut struck = Vec::new();
    for roused in [false, true] {
        for &(c, r) in cells.iter().chain([(22, 15)].iter()) {
            let (run, mut w) = StageRun::start(def);
            let b = (0..w.enemies.len())
                .find(|&i| w.enemies[i].boss)
                .expect("the gate keeper");
            w.enemies[b].state = EState::Chase;
            w.enemies[b].roused = roused;
            let p = run.level.at(c, r);
            let start = w.player.max_hp;
            let mut hits = 0;
            for _ in 0..(60.0 / crate::tuning::TICK_DT) as usize {
                w.player.pos = vec3(p.x, w.player.pos.y, p.z);
                w.step(&Actions::default(), &t);
                if w.player.hp < start {
                    hits += 1;
                }
                w.player.hp = start;
            }
            if hidden(p) {
                if hits > 0 {
                    struck.push((c, r, roused, hits));
                }
            } else {
                assert!(hits > 0, "the doorway line ({c},{r}) is in plain sight");
            }
        }
    }
    assert!(struck.is_empty(), "struck through the wall: {struck:?}");
}

/// 몸의 선행(0386 8절): 뿌리의 안쪽에 자리가 둘(마디의 방 · 쥔 것의 자리) — 저마다 마디 곁이다. 그 곁에 가만히 서면 한 번 오고,
/// 같은 판에 다시 와도 오지 않는다. 걸어 지나가는 동안은 오지 않는다(지나쳤다가 서면 온다). 다른 지역에는 자리가 없다.
#[test]
fn the_body_reaches_once_beside_each_knot_spot_of_the_inner_roots() {
    let def = STAGES[5];
    let (run, w) = StageRun::start(def);
    let spots: Vec<Vec3> = run.level.marks_of(REACH_GLYPH).collect();
    assert_eq!(spots.len(), 2);
    let zones: Vec<usize> = spots.iter().map(|&p| run.zone_at(p)).collect();
    assert_eq!(
        zones,
        [def.zones.len() - 1, def.zones.len() - 2],
        "쥔 것의 자리 · 마디의 방"
    );
    for &p in &spots {
        let near = w
            .roots
            .iter()
            .map(|r| vec2(r.knot.x - p.x, r.knot.z - p.z).length())
            .fold(f32::MAX, f32::min);
        // 자리는 마디 칸의 바로 곁 칸(한 칸 = 2 m — 마디는 두 칸 폭의 가운데에 있다).
        assert!(near <= 4.0, "마디 곁 {near:.1}");
    }
    let mut marks: Vec<(Vec3, bool)> = spots.iter().map(|&p| (p, false)).collect();
    let at = spots[1] + vec3(0.8, 0.0, 0.0);
    assert!(!reach_due(&mut marks, at, false), "걷는 동안은 오지 않는다");
    assert!(reach_due(&mut marks, at, true));
    assert!(!reach_due(&mut marks, at, true), "한 판에 한 번");
    assert!(!reach_due(&mut marks, vec3(0.0, 0.0, 0.0), true));
    assert!(reach_due(&mut marks, spots[0], true));
    assert!(marks.iter().all(|m| m.1));
    for d in STAGES.iter().filter(|d| !std::ptr::eq(**d, def)) {
        assert!(!d.map.contains(REACH_GLYPH), "몸의 선행은 뿌리의 안쪽에만");
    }
}

/// 몸의 선행은 판이 기억한다: 자리 곁에 가만히 서면 그 틱에 한 번(`take_reach`), 다시 서도 없다.
#[test]
fn the_stage_hands_the_reach_to_the_app_once() {
    let t = Tuning::default();
    let def = STAGES[5];
    let (mut run, mut w) = StageRun::start(def);
    let spot = run.level.marks_of(REACH_GLYPH).last().unwrap();
    // 둘레의 적은 치운다(서 있기만 하는 시험).
    w.enemies.clear();
    w.player.pos = spot;
    w.player.prev = w.player.pos;
    let mut got = 0;
    for _ in 0..30 {
        w.step(&Actions::default(), &t);
        run.tick(&mut w, crate::tuning::TICK_DT);
        got += run.take_reach() as u32;
    }
    assert_eq!(got, 1);
}

/// 몸의 반응(0388 10.7): 빈 자리에 자리가 하나 — 싸움터 문(`G`) 바로 앞(문 밖, 셋째 화로 곁방 — 문 너머로 빈 돌자리가 보이는 곳).
/// 몸의 선행과 같은 꼴로 그 곁에 가만히 서면 판에 한 번 판이 앱에 건넨다(`take_bow`). 다른 지역에는 자리가 없다.
#[test]
fn the_body_bows_once_before_the_gate_of_the_empty_seat() {
    let t = Tuning::default();
    let def = STAGES[6];
    let (mut run, mut w) = StageRun::start(def);
    let spots: Vec<Vec3> = run.level.marks_of(BOW_GLYPH).collect();
    assert_eq!(spots.len(), 1);
    let spot = spots[0];
    let gate = run.level.gate.expect("싸움터 문").1;
    assert!(
        (spot.x - gate.x).abs() < 0.1 && spot.z > gate.z && spot.z - gate.z <= 2.5,
        "문 바로 앞 {spot:?} · 문 {gate:?}"
    );
    assert!(
        run.zone_at(spot) < def.zones.len() - 1,
        "문 밖(싸움터가 아니다)"
    );
    w.enemies.clear();
    w.player.pos = vec3(spot.x, w.player.pos.y, spot.z);
    w.player.prev = w.player.pos;
    let mut got = 0;
    for _ in 0..30 {
        w.step(&Actions::default(), &t);
        run.tick(&mut w, crate::tuning::TICK_DT);
        got += run.take_bow() as u32;
        assert!(!run.take_reach(), "손 뻗기와 갈린다");
    }
    assert_eq!(got, 1);
    for d in STAGES.iter().filter(|d| !std::ptr::eq(**d, def)) {
        assert!(!d.map.contains(BOW_GLYPH), "몸의 반응은 빈 자리에만");
    }
}

/// 0388 4절(굳은 규칙): 빈 자리의 골든 패스(도착 → 빈 자리의 문지기)는 매듭을 어떻게 끊어 두었든 걸어서 이어진다 — 벽은 서 있든
/// 쓰러졌든(서 있는 벽은 닿는 바닥에서 매듭을 끊어 쓰러뜨린다 — 닿는 곳이 더 늘지 않을 때까지), 다리는 처음 자리든 짝 자리든(짝
/// 자리는 같은 틈을 잇는다 — 다시 끊어 옮기지 않아도). 플레이어 규칙(이웃 칸 높이 — 오르기 0.5m)에 지금 막는 실의 상자를 더한다.
/// 모든 벽이 서 있고 아무것도 끊지 않으면 닿지 않는다(실이 정말 길을 끊는다).
/// 0388 9절 5: 엉킨 다리의 터(실 먹는 좀벌레 — 다리 셋)도 같다 — 어느 다리가 어느 자리에 누웠든 좀벌레가 엎드린 섬(`Q`)에 닿는다
/// (터에서 늘 이길 수 있다).
#[test]
fn the_empty_seats_golden_path_holds_under_every_cut() {
    let def = STAGES[6];
    assert_eq!(def.find_prefix, "seat");
    let (run, w) = StageRun::start(def);
    let lv = &run.level;
    let g = lv.ground();
    let base = w.seam.clone();
    let (nw, nb) = (base.walls.len(), base.bridges.len());
    assert!(nw >= 3 && nb >= 6, "walls {nw}, bridges {nb}");
    let start = g.cell_of(lv.player_start).unwrap();
    let goal = g.cell_of(lv.marks_of('W').next().unwrap()).unwrap();
    let lair = g.cell_of(lv.marks_of(FIELD_GLYPH).next().unwrap()).unwrap();
    let reach = |seam: &crate::world::seam::Seam| -> Vec<bool> {
        let boxes = seam.blocking();
        let shut = |x: usize, z: usize| {
            let c = g.center(x, z);
            boxes
                .iter()
                .any(|b| (b.min.x..=b.max.x).contains(&c.x) && (b.min.z..=b.max.z).contains(&c.z))
        };
        let mut seen = vec![false; lv.w * lv.h];
        let mut q = vec![start];
        seen[start.1 * lv.w + start.0] = true;
        while let Some((x, z)) = q.pop() {
            let here = g.center(x, z).y;
            for (dx, dz) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                let (nx, nz) = (x as i32 + dx, z as i32 + dz);
                if nx < 0 || nz < 0 || nx as usize >= lv.w || nz as usize >= lv.h {
                    continue;
                }
                let (nx, nz) = (nx as usize, nz as usize);
                if seen[nz * lv.w + nx] || matches!(g.at(nx, nz), Cell::Solid) || shut(nx, nz) {
                    continue;
                }
                if g.center(nx, nz).y - here <= 0.5 + 1e-3 {
                    seen[nz * lv.w + nx] = true;
                    q.push((nx, nz));
                }
            }
        }
        seen
    };
    let touches = |seen: &[bool], at: Vec3| {
        (0..lv.h).any(|z| {
            (0..lv.w).any(|x| {
                seen[z * lv.w + x] && {
                    let c = g.center(x, z);
                    vec2(c.x - at.x, c.z - at.z).length() <= CELL + 1e-3
                }
            })
        })
    };
    assert!(
        !reach(&base)[goal.1 * lv.w + goal.0],
        "the standing walls cut the way"
    );
    for down in 0..(1u32 << nw) {
        for at in 0..(1u32 << nb) {
            let mut seam = base.clone();
            for i in 0..nw {
                if down & (1 << i) != 0 {
                    seam.felled(i);
                }
            }
            for i in 0..nb {
                seam.laid(i, ((at >> i) & 1) as usize);
            }
            let seen = loop {
                let seen = reach(&seam);
                let fell: Vec<usize> = (0..nw)
                    .filter(|&i| {
                        seam.walls[i].state != crate::world::seam::WallState::Down
                            && seam.walls[i].knots.iter().any(|k| touches(&seen, k.at))
                    })
                    .collect();
                if fell.is_empty() {
                    break seen;
                }
                for i in fell {
                    seam.felled(i);
                }
            };
            assert!(
                seen[goal.1 * lv.w + goal.0],
                "walls down {down:b}, bridges at {at:b}: the warden is cut off"
            );
            assert!(
                seen[lair.1 * lv.w + lair.0],
                "walls down {down:b}, bridges at {at:b}: the moth's island is cut off"
            );
        }
    }
}

/// 0388 4절: 빈 자리의 실 — 벽마다 매듭 둘(양끝 발치), 다리 자리마다 매듭 하나, 벽마다 쓰러지면 열리는 구덩이가 있다. 다른 지역에는
/// 모인 실이 없다 — 뿌리 아래만 예외다(0392 4절 — 지나온 장치가 되돌아온다: 같은 규칙을 그대로 지킨다, 실벽은 없다).
#[test]
fn the_seat_ties_its_threads_and_no_other_region_has_any() {
    for def in STAGES {
        let (_run, w) = StageRun::start(def);
        if !["seat", "below"].contains(&def.find_prefix) {
            assert!(w.seam.is_empty(), "{} has no seam", def.find_prefix);
            continue;
        }
        let s = &w.seam;
        assert!(!s.pits.is_empty());
        for (i, wall) in s.walls.iter().enumerate() {
            assert_eq!(wall.knots.len(), 2, "wall {i} knots");
            let mut felled = s.clone();
            let shut = felled.open.iter().filter(|o| !**o).count();
            felled.felled(i);
            let after = felled.open.iter().filter(|o| !**o).count();
            assert!(after < shut, "wall {i} bridges some pit");
        }
        for (i, b) in s.bridges.iter().enumerate() {
            assert_ne!(b.spots[0].knot.at, b.spots[1].knot.at, "bridge {i} knots");
            for spot in &b.spots {
                assert!(
                    spot.ends.iter().all(|e| clear_of_seam(&w, *e)),
                    "bridge {i} ends on the floor: {:?}",
                    spot.ends
                );
            }
        }
        // 매듭은 서 있는 실의 상자 밖(손이 닿는다).
        let boxes = s.blocking();
        for k in s.walls.iter().flat_map(|w| w.knots.iter()).chain(
            s.bridges
                .iter()
                .flat_map(|b| b.spots.iter().map(|p| &p.knot)),
        ) {
            assert!(
                !boxes.iter().any(|b| (b.min.x..=b.max.x).contains(&k.at.x)
                    && (b.min.z..=b.max.z).contains(&k.at.z)),
                "knot {:?} sits inside a box",
                k.at
            );
        }
    }
}

/// 땅 위의 자리를 지금 막는 실의 상자(구덩이 · 서 있는 벽)가 덮지 않나.
fn clear_of_seam(w: &World, p: Vec3) -> bool {
    !w.seam
        .blocking()
        .iter()
        .any(|b| (b.min.x..=b.max.x).contains(&p.x) && (b.min.z..=b.max.z).contains(&p.z))
}

/// 0392 4절(QA): 뿌리 아래에서 뛰어 넘어야 하는 고리는 손잡이 · 문 장치에 닿지 않는다 — 손잡이 곁(`LEVER_REACH`)에서는 점프 버튼이
/// 당기기가 되어 고리를 넘을 수 없다. 구멍 · 종 조각 · 울림판(과 되울림 자리)은 저마다 퍼지는 끝(`VentKind::reach`)에 손잡이 곁의 한 걸음을
/// 더한 것보다 멀고, 고리를 내는 적(남는 엘리트 · 파동을 가진 종)은 손잡이가 있는 구역에 서지 않는다. 떼 마당의 종도 고리가 없다.
/// 문지기의 파동은 문 장치에 닿지 않는다.
#[test]
fn nothing_that_must_be_jumped_reaches_a_handle_below_the_roots() {
    use crate::enemy::Affix;
    let def = STAGES
        .iter()
        .copied()
        .find(|d| d.find_prefix == "below")
        .unwrap();
    let (run, w) = StageRun::start(def);
    let flat = |a: Vec3, b: Vec3| vec2(a.x - b.x, a.z - b.z).length();
    let wave = |k: Kind| crate::species::def(k).wave_radius;
    let mut hands: Vec<Vec3> = w
        .sluices
        .list
        .iter()
        .flat_map(|s| s.posts.iter().copied())
        .collect();
    assert!(hands.len() >= 6, "{} handles", hands.len());
    hands.push(run.lever.expect("the gate device"));
    // 0392 12절 6(#139 QA): 점프가 다른 동작으로 바뀌는 곳은 손잡이 · 문 장치만이 아니다 — 화로 · 상자 · 숨은 물건 곁도 같다.
    // (자리, 손이 닿는 거리)로 모두 모은다.
    let mut spots: Vec<(Vec3, f32)> = hands.iter().map(|h| (*h, LEVER_REACH)).collect();
    spots.extend(run.rests.iter().map(|r| (*r, REST_REACH)));
    spots.extend(run.chest.at.iter().map(|c| (*c, CHEST_REACH)));
    spots.extend(
        Find::ALL
            .into_iter()
            .flat_map(|f| run.level.marks_of(f.glyph()))
            .map(|p| (p, FIND_REACH)),
    );
    assert!(run.rests.len() == 3 && !run.chest.at.is_empty());
    assert!(
        spots.len() > hands.len() + 4,
        "hearths, the chest and hidden things"
    );
    use crate::world::vent::VentKind;
    for kind in [VentKind::Root, VentKind::Bell, VentKind::Plate] {
        assert!(w.vents.iter().any(|v| v.kind == kind), "{kind:?}");
    }
    for v in &w.vents {
        for (h, reach) in &spots {
            for at in std::iter::once(v.pos).chain(v.echo) {
                let d = flat(at, *h);
                assert!(
                    d > v.kind.reach() + reach,
                    "{:?} at {at:?} rings {d:.1}m from the hand's place at {h:?}",
                    v.kind
                );
            }
        }
    }
    // 기억의 자리(0392 9절 8): 다시 맺힌 문지기는 제 방 어디에서든 고리를 낸다(방을 나서면 잠든다) — 방의 네모에서 고리의 끝에
    // 손 닿는 거리를 더한 것 안에는 손잡이 · 문 장치 · 화로 · 상자 · 숨은 물건이 없다.
    assert_eq!(run.memories.grounds.len(), 4);
    for (k, (x0, x1, z0, z1)) in run.memories.grounds.iter().copied().enumerate() {
        let (lo, hi) = (run.level.at(x0, z0), run.level.at(x1, z1));
        // 이끼 덮인 문지기만은 넘어야 하는 고리가 없다(쓸기 · 껍질 · 돌진 · 포자 뿜기 — 고르는 수에 `Atk::Wave` · `Toll`이 없다): 제 둘레의
        // 포자 안개만 잰다. 그래서 화로 · 상자 방에 가장 가까운 동쪽 방이 그의 자리다.
        let r = match def.memories[k].kind {
            Kind::Mossward => crate::tuning::MOSS_PUFF_R,
            ringer => wave(ringer),
        };
        assert!(r > 0.0);
        for (h, reach) in &spots {
            let (dx, dz) = (
                (lo.x - 1.0 - h.x).max(h.x - hi.x - 1.0).max(0.0),
                (lo.z - 1.0 - h.z).max(h.z - hi.z - 1.0).max(0.0),
            );
            let d = vec2(dx, dz).length();
            assert!(
                d > r + reach,
                "memory room {k} ({:?}) rings {d:.1}m from the hand's place at {h:?}",
                def.memories[k].kind
            );
        }
    }
    let mut zones: Vec<usize> = hands.iter().map(|h| run.zone_at(*h)).collect();
    zones.sort_unstable();
    zones.dedup();
    let mut ringers = 0;
    for e in &w.enemies {
        // 놓지 못한 실의 마디(0392 5절)는 고리를 내지 않는다 — 고리는 곧은 뿌리에서만 퍼진다.
        if e.grip_knot() {
            continue;
        }
        if e.boss {
            for h in &hands {
                assert!(flat(e.pos, *h) > wave(e.kind) + LEVER_REACH, "{:?}", e.kind);
            }
        } else if e.has(Affix::Lingering) || wave(e.kind) > 0.0 {
            ringers += 1;
            assert!(
                !zones.contains(&run.zone_at(e.pos)),
                "{:?} leaves a ring in a room with handles",
                e.kind
            );
        }
    }
    assert!(ringers >= 1, "the lingering elite stands somewhere");
    for k in def.horde.0 {
        assert_eq!(wave(*k), 0.0, "{k:?}");
    }
}

/// 0392 4절(QA): 목마른 뿌리의 내려가는 길(`D`)은 핵과 겹치지 않는다 — 우물지기가 싸움터 어디에서 쓰러지든(길 위 · 바로 곁에서도) 핵은
/// 우물가에 서고(`World::well_side`), 그 자리는 길에 선 사람이 핵을 끌어당기는 거리(`CORE_DRAW`)보다도 멀다. 그래서 핵을 거둔 자리에서
/// 곧장 내려가지 않는다(우물 안을 들여다본 뒤 걸어간다). 길은 우물 · 상자 · 숨은 물건 · 화로 · 손잡이 · 문 장치의 손 닿는 곳 밖이다.
/// (다른 지역의 핵은 쓰러진 자리에 선다 — 그 규칙은 여기서 바꾸지 않았다.)
#[test]
fn the_dry_wells_way_down_stays_clear_of_the_core_wherever_the_keeper_falls() {
    let t = Tuning::default();
    let def = STAGES[7];
    assert_eq!(def.find_prefix, "thirst");
    let (mut run, mut w) = StageRun::start(def);
    let d = run.down_at.expect("a way down");
    let flat = |a: Vec3, b: Vec3| vec2(a.x - b.x, a.z - b.z).length();
    let g = run.level.ground();
    let last = def.zones.len() - 1;
    let mut cells = 0;
    for z in 0..g.h {
        for x in 0..g.w {
            let p = g.center(x, z);
            if matches!(g.at(x, z), Cell::Solid) || run.zone_at(p) != last {
                continue;
            }
            cells += 1;
            let core = w.well_side(p).expect("the well");
            assert!(
                flat(core, d) > CORE_DRAW + PASSAGE_REACH,
                "a keeper down at ({x},{z}) leaves the core {:.1}m from the way down",
                flat(core, d)
            );
        }
    }
    assert!(cells > 200, "{cells} arena cells");
    let well = w.well.expect("the well");
    assert!(flat(well, d) > crate::tuning::WELL_R + PASSAGE_REACH);
    for c in [
        'C',
        'K',
        'O',
        'H',
        'N',
        'R',
        LEVER_GLYPH,
        channels::POST_GLYPH,
    ] {
        for p in run.level.marks_of(c) {
            assert!(
                flat(p, d) > crate::tuning::REACH_NEAR + PASSAGE_REACH,
                "'{c}' at {p:?} is within reach of the way down"
            );
        }
    }
    // 끝까지: 우물지기가 길 바로 위에서 쓰러진다.
    if run.lever.is_some() && run.phase != Phase::GateOpen {
        pull_lever(&mut run, &mut w);
    }
    let home = run.level.marks_of('W').next().unwrap();
    w.player.pos = home + vec3(0.0, 0.0, 4.0);
    w.player.prev = w.player.pos;
    run.tick(&mut w, 1.0 / 60.0);
    for _ in 0..((WAKE_TIME * 60.0) as usize + 2) {
        w.player.hp = PLAYER_HP;
        w.step(&Actions::default(), &t);
        run.tick(&mut w, 1.0 / 60.0);
    }
    assert_eq!(run.phase, Phase::Duel);
    let b = run.boss.unwrap();
    w.enemies[b].pos = d;
    w.enemies[b].prev = d;
    w.enemies[b].state = EState::Dead;
    w.step(&Actions::default(), &t);
    run.tick(&mut w, 1.0 / 60.0);
    assert_eq!(run.phase, Phase::Core);
    let core = run.core.unwrap();
    assert!(flat(core, d) > CORE_DRAW + PASSAGE_REACH, "{core:?}");
    w.player.pos = core;
    w.player.prev = core;
    assert_eq!(run.tick(&mut w, 1.0 / 60.0), StageOut::CoreTaken);
    assert_eq!(run.phase, Phase::Down);
    for _ in 0..30 {
        assert_ne!(
            run.tick(&mut w, 1.0 / 60.0),
            StageOut::Descend,
            "taking the core does not drop the wanderer down at once"
        );
    }
    w.player.pos = d;
    assert_eq!(run.tick(&mut w, 1.0 / 60.0), StageOut::Descend);
}

/// 0392 4절: 뿌리 아래에는 지나온 장치가 방마다 되돌아온다 — 방 1(바닥에서 오는 것)에 뿌리 구멍 · 종 조각 · 울림판, 방 2(끌리는 곳에
/// 지나는 것)에 레일의 수레와 레일 쪽으로 끄는 뿌리줄(마디가 레일 곁 — 맞닿되 겹치지 않는다), 방 3(하나를 살리면)에 실 구덩이의 다리
/// 하나와 수문 셋. 마지막 자리는 맨바닥이다: 수레도(문지기의 수레가 된다) 줄도(쥔 것의 손가락 줄이 된다) 고리도 실도 물길도 없다.
#[test]
fn below_the_roots_every_past_device_returns_in_its_room_and_the_last_place_is_bare() {
    let def = STAGES
        .iter()
        .copied()
        .find(|d| d.find_prefix == "below")
        .unwrap();
    assert_eq!(def.zones.len(), 5);
    // 필드 보스 · 새긴 돌은 없다 — 읽을 것은 모두 실이 쥔 것이다(9절 9).
    assert!(def.field.is_none() && def.stones.len() == def.held.len());
    let (run, w) = StageRun::start(def);
    let zone = |p: Vec3| run.zone_at(p);
    let flat = |a: Vec3, b: Vec3| vec2(a.x - b.x, a.z - b.z).length();
    // 방 1.
    assert!(w.vents.len() >= 9, "{} vents", w.vents.len());
    assert!(w.vents.iter().all(|v| zone(v.pos) == 1));
    // 방 2.
    assert_eq!(w.carts.len(), 1);
    assert_eq!(w.roots.len(), 2);
    for c in &w.carts {
        assert!(!c.boss && zone(c.a) == 2 && zone(c.b) == 2);
        // 수레가 오가는 줄(x)에서 마디까지는 두 칸 안 — 끌려간 것은 레일 곁에 선다.
        for r in &w.roots {
            assert_eq!(zone(r.knot), 2);
            assert!((r.knot.x - c.a.x).abs() <= 2.0 * CELL, "{:?}", r.knot);
        }
    }
    assert!(
        w.enemies.iter().any(|e| e.kind == Kind::Cartrider),
        "someone to ride it"
    );
    // 방 3.
    assert_eq!((w.seam.bridges.len(), w.seam.walls.len()), (1, 0));
    assert!(w.seam.pits.iter().all(|p| zone(*p) == 3));
    assert_eq!(w.sluices.list.len(), 3);
    for s in &w.sluices.list {
        assert!(s.gap.is_some() && s.posts.iter().all(|p| zone(*p) == 3));
    }
    assert_eq!(
        zone(run.lever.unwrap()),
        3,
        "the gate device by the third hearth"
    );
    // 화로 셋: 도착 · 방 2의 곁방 · 문 장치 곁.
    let mut rests: Vec<usize> = run.rests.iter().map(|r| zone(*r)).collect();
    rests.sort_unstable();
    assert_eq!(rests, [0, 2, 3]);
    // 마지막 자리: 문지기뿐이다.
    let keeper = run.level.marks_of('W').next().unwrap();
    assert_eq!(zone(keeper), 4);
    let boss = &w.enemies[run.boss.unwrap()];
    assert!(boss.fixed() && flat(boss.pos, keeper) < 1e-3);
    assert!(w.enemies.iter().all(|e| e.boss || zone(e.pos) != 4));
    assert!(w.carts.iter().all(|c| zone(c.a) != 4));
    assert!(w.roots.iter().all(|r| zone(r.knot) != 4));
    assert!(run.down_at.is_none(), "the run ends here");
}

/// 개발 창의 "문 앞에서"는 문지기만 남긴다 — 지운 적의 번호를 든 칸(수레에 탄 것 · 고리가 친 것)이 남으면 다음 틱에 없는 번호를
/// 짚는다(0392: 뿌리 아래의 광차 탄 것). 어느 지역에서든 문 앞으로 건너뛴 뒤 그대로 돈다.
#[cfg(feature = "dev")]
#[test]
fn skipping_to_the_gate_leaves_no_stale_foe_number_in_any_region() {
    let t = Tuning::default();
    for def in &STAGES[..REGIONS] {
        let (mut run, mut w) = StageRun::start(def);
        run.dev_skip_to_gate(&mut w);
        assert!(
            w.enemies.iter().all(|e| e.boss && !e.field),
            "{}: only the keeper stays",
            def.find_prefix
        );
        assert!(
            w.carts.iter().all(|c| c.rider.is_none()),
            "{}: no cart keeps a rider that is gone",
            def.find_prefix
        );
        for _ in 0..120 {
            w.step(&Actions::default(), &t);
            run.tick(&mut w, 1.0 / 60.0);
        }
    }
}

/// 0392 6절 · 9절 4: 뿌리 아래의 무리. 새 종은 없고, 지도에 세운 잡몹은 30 ~ 40, 한 방에 서는 종은 엘리트의 종까지 넷을 넘지 않는다
/// (읽을 것이 방의 장치와 겹치지 않게 — 떼 마당의 잔재 무리는 따로 센다). 방마다 그 방의 장치가 있어야 사는 것이 선다: 판의 종소리에
/// 답하는 떨림벌레는 방 1에만(판 곁), 수레 타는 것 · 줄 곁의 뿌리 손은 방 2에만, 실 감긴 잔재 · 모으는 것 · 물 찾는 뿌리벌레는 방 3에만.
/// 방마다 엘리트 하나, 도착 · 마지막 자리에는 아무것도 서지 않는다. **세는 것은 싸우는 종이다** — 덤비지 않는 생명체(9절 9)는 읽을
/// 것에 들지 않아 따로 본다(`the_small_creatures_live_once_each_beside_their_own_device_below_the_roots`).
#[test]
fn below_the_roots_each_room_keeps_to_four_kinds_that_live_by_its_devices() {
    let def = STAGES
        .iter()
        .copied()
        .find(|d| d.find_prefix == "below")
        .unwrap();
    let (run, w) = StageRun::start(def);
    let horde: Vec<usize> = run
        .yards
        .iter()
        .flat_map(|y| y.ids.iter().copied())
        .collect();
    let placed: Vec<&crate::enemy::Enemy> = w
        .enemies
        .iter()
        .enumerate()
        .filter(|(i, e)| !e.boss && !e.harmless() && !horde.contains(i))
        .map(|(_, e)| e)
        .collect();
    let mobs = placed.iter().filter(|e| e.elite.is_none()).count();
    assert!((30..=40).contains(&mobs), "{mobs} standing foes");
    let zone = |e: &crate::enemy::Enemy| run.zone_at(e.pos);
    for z in 1..=3 {
        let here: Vec<&&crate::enemy::Enemy> = placed.iter().filter(|e| zone(e) == z).collect();
        let mut kinds: Vec<Kind> = here.iter().map(|e| e.kind).collect();
        kinds.sort_by_key(|k| *k as usize);
        kinds.dedup();
        assert!((2..=4).contains(&kinds.len()), "room {z} mixes {kinds:?}");
        assert_eq!(
            here.iter().filter(|e| e.elite.is_some()).count(),
            1,
            "room {z}: one elite"
        );
    }
    assert!(
        placed.iter().all(|e| (1..=3).contains(&zone(e))),
        "nothing stands at the landing or in the last place"
    );
    for (kind, room) in [
        (Kind::Tremor, 1),
        (Kind::Cartrider, 2),
        (Kind::RootHand, 2),
        (Kind::Strung, 3),
        (Kind::Gatherer, 3),
        (Kind::Grub, 3),
    ] {
        let rooms: Vec<usize> = placed
            .iter()
            .filter(|e| e.kind == kind)
            .map(|e| zone(e))
            .collect();
        assert!(
            !rooms.is_empty() && rooms.iter().all(|z| *z == room),
            "{kind:?} lives in room {room}: {rooms:?}"
        );
    }
    // 떨림벌레는 판의 소리가 닿는 곳에 선다(판이 없으면 느리게 기어 올 뿐이다).
    use crate::world::vent::VentKind;
    let flat = |a: Vec3, b: Vec3| vec2(a.x - b.x, a.z - b.z).length();
    for e in placed.iter().filter(|e| e.kind == Kind::Tremor) {
        let near = w
            .vents
            .iter()
            .filter(|v| v.kind == VentKind::Plate)
            .map(|v| flat(v.pos, e.pos))
            .fold(f32::MAX, f32::min);
        assert!(near <= 10.0, "a tremor {near:.1}m from the nearest plate");
    }
    // 새 종은 없다: 선 것은 모두 앞 지역의 표에도 있는 종이다.
    for e in &placed {
        assert!(
            STAGES[..REGIONS - 1].iter().any(|d| d
                .spawns
                .iter()
                .map(|s| s.1)
                .chain(d.elites.iter().map(|x| x.1))
                .any(|k| k == e.kind)),
            "{:?} is new",
            e.kind
        );
    }
}

/// 0392 6절 끝 · 9절 9: 새 생명체는 없다 — 앞 지역의 생명체가 **저마다의 장치 곁에 한 번씩** 있다. 뿌리 들쥐는 방 2의 뿌리줄 위에
/// (손가락 줄이 아니다), 실 거미는 방 3의 다리의 실 위에, 물 나르는 작은 것은 방 3의 물길 곁에 — 가장 가까운 줄 · 실 · 물가에 앉으므로
/// 지도의 표지가 제 장치 곁이어야 한다. 덤비지 않고, 도착 · 마지막 자리에는 없다. 이끼먹이는 없다(이끼의 장치가 여기 없다).
#[test]
fn the_small_creatures_live_once_each_beside_their_own_device_below_the_roots() {
    use crate::enemy::Strand;
    let def = STAGES[REGIONS - 1];
    assert_eq!(def.find_prefix, "below");
    assert!(def.deepest() && !STAGES[REGIONS - 2].deepest());
    let (run, w) = StageRun::start(def);
    let small: Vec<(usize, &crate::enemy::Enemy)> = w
        .enemies
        .iter()
        .enumerate()
        .filter(|(_, e)| e.harmless())
        .collect();
    let kinds: Vec<Kind> = small.iter().map(|(_, e)| e.kind).collect();
    for k in [Kind::RootRat, Kind::ThreadSpider, Kind::WaterBearer] {
        assert_eq!(kinds.iter().filter(|x| **x == k).count(), 1, "{k:?}");
    }
    assert_eq!(kinds.len(), 3, "{kinds:?}");
    for (i, e) in &small {
        let room = run.zone_at(e.pos);
        match e.kind {
            Kind::RootRat => {
                assert_eq!(room, 2, "the rat by the pulling lines");
                let rail = e.rail.as_ref().expect("seated on a line");
                assert!(w.roots[rail.root].finger.is_none(), "not on a finger");
                let _ = i;
            }
            Kind::ThreadSpider => {
                assert_eq!(room, 3, "the spider by the bridges");
                let perch = e.perch.as_ref().expect("seated on a strand");
                assert!(matches!(perch.on, Strand::Bridge(_)), "{:?}", perch.on);
            }
            Kind::WaterBearer => {
                assert_eq!(room, 3, "the bearer by the channels");
                let perch = e.perch.as_ref().expect("seated on a bank");
                assert!(matches!(perch.on, Strand::Channel(_)), "{:?}", perch.on);
            }
            other => panic!("{other:?} is not one of the three"),
        }
    }
}

/// 0392 7절 · 9절 9: 새긴 돌의 자리에 **실이 쥔 것 셋**이 선다 — 방 3에 양동이, 방 2에 바퀴, 방 1에 종 조각(위에서부터, 글과 몸이 같은
/// 차례). 곁에 서면 읽기가 아니라 살피기가 뜨고(`Near::Look`), 살피면 새긴 돌과 같은 길로 한 줄이 뜬다(기록 `below.<n>`). 글은 초안
/// 그대로이고 누가 쥐었는지 말하지 않으며, "새긴 돌"이라 부르지 않는다. 고리(구멍 · 종 · 판)가 닿는 자리 · 손잡이 곁에는 없다 — 곁에서는
/// 점프 버튼이 살피기라 넘을 수 없다. 다른 지역의 읽을 것은 여전히 새긴 돌이다(`held`가 비어 있다).
#[test]
fn three_things_the_thread_holds_stand_in_the_rooms_below_the_roots() {
    let (ko, en) = (&crate::i18n::KO, &crate::i18n::EN);
    for d in STAGES.iter().take(REGIONS - 1) {
        assert!(d.held.is_empty(), "{}", d.find_prefix);
    }
    let def = STAGES[REGIONS - 1];
    assert_eq!(def.held, [Held::Bucket, Held::Wheel, Held::Shard]);
    assert_eq!(def.held.len(), def.stones.len());
    let lines: Vec<&str> = def.stones.iter().map(|t| t(ko)).collect();
    assert_eq!(
        lines,
        [
            "양동이다. 실이 감고 있다. 비어 있다.",
            "바퀴다. 실이 감고 있다. 돌지 않는다.",
            "종 조각이다. 실이 감고 있다. 울리지 않는다.",
        ]
    );
    for t in def.stones {
        assert!(!t(ko).contains("새긴") && !t(en).to_lowercase().contains("carv"));
    }
    for t in [ko.jg_b_held, ko.jg_b_held_d, en.jg_b_held, en.jg_b_held_d] {
        assert!(
            !t.contains("새긴 돌") && !t.to_lowercase().contains("carv"),
            "{t}"
        );
    }
    let mut names: Vec<&str> = def.held.iter().map(|h| h.model()).collect();
    names.dedup();
    assert_eq!(names.len(), 3);
    let (mut run, mut w) = StageRun::start(def);
    assert_eq!(run.stones.len(), 3);
    let rooms: Vec<usize> = run.stones.iter().map(|p| run.zone_at(*p)).collect();
    assert_eq!(rooms, [3, 2, 1], "bucket · wheel · shard, top to bottom");
    let flat = |a: Vec3, b: Vec3| vec2(a.x - b.x, a.z - b.z).length();
    let mut hands: Vec<Vec3> = w
        .sluices
        .list
        .iter()
        .flat_map(|s| s.posts.iter().copied())
        .collect();
    hands.push(run.lever.expect("the gate device"));
    for p in run.stones.clone() {
        for v in &w.vents {
            for at in std::iter::once(v.pos).chain(v.echo) {
                assert!(
                    flat(at, p) > v.kind.reach() + STONE_REACH,
                    "{:?} rings over a held thing at {p:?}",
                    v.kind
                );
            }
        }
        for h in &hands {
            assert!(flat(*h, p) > LEVER_REACH + STONE_REACH, "by a handle");
        }
        for r in &run.rests {
            assert!(flat(*r, p) > REST_REACH + STONE_REACH, "by a hearth");
        }
    }
    // 곁에 서면 살피기 — 살피면 그 번호가 한 번 건네진다.
    let p = run.stones[0];
    w.player.pos = p + vec3(0.0, 0.0, 1.2);
    w.player.prev = w.player.pos;
    tick(&mut run, &mut w, Actions::default());
    assert_eq!(run.near_stone, Some(0));
    assert_eq!(run.near(), Some(Near::Look), "looked at, not read");
    tick(
        &mut run,
        &mut w,
        Actions {
            interact: true,
            ..Default::default()
        },
    );
    assert_eq!(run.take_read(), Some(0));
    assert_eq!(crate::journey::read_id(def.find_prefix, 0), "below.0");
}

/// 0392 7절(몸의 반응): 뿌리 아래에 닿은 자리 앞에 처음 가만히 서면 판에 한 번 방랑자가 제 손을 내려다본다(`take_hand`) — 걷는 동안은
/// 오지 않고, 두 번 오지 않는다. 다른 지역에는 그 자리가 없다.
#[test]
fn the_wanderer_looks_at_their_hand_once_on_arriving_below_the_roots() {
    for d in STAGES.iter().take(REGIONS - 1) {
        assert!(!d.map.contains(HAND_GLYPH), "{}", d.find_prefix);
    }
    let def = STAGES[REGIONS - 1];
    let (mut run, mut w) = StageRun::start(def);
    let spot = run.level.marks_of(HAND_GLYPH).next().expect("a spot");
    assert_eq!(run.zone_at(spot), 0, "at the landing");
    assert!(
        vec2(spot.x - w.player.pos.x, spot.z - w.player.pos.z).length()
            <= crate::tuning::REACH_NEAR,
        "the arrival already stands by it"
    );
    let t = Tuning::default();
    let mut got = 0;
    for _ in 0..240 {
        w.step(&Actions::default(), &t);
        run.tick(&mut w, crate::tuning::TICK_DT);
        got += run.take_hand() as u32;
        assert!(
            !run.take_reach() && !run.take_bow(),
            "the other gestures stay apart"
        );
    }
    assert_eq!(got, 1);
}

/// 0392 6절 · 9절 4: 성질을 둘씩 겹치는 것은 뿌리 아래의 엘리트 셋뿐이다 — 앞 지역의 엘리트는 성질 하나 그대로. 겹친 것도 체력 · 몸은
/// 한 번만 오르고(성질 하나짜리 엘리트와 같다), 두 성질은 서로 다르다. 고리를 남기는 성질은 손잡이가 있는 방 3에 없다(둘째 칸까지 —
/// `nothing_that_must_be_jumped_reaches_a_handle_below_the_roots`).
#[test]
fn only_below_the_roots_do_elites_stack_two_affixes() {
    use crate::tuning::{scale_up, tier, ELITE_HP, ELITE_SCALE};
    for def in &STAGES[..REGIONS] {
        for &(mark, _, first, also) in def.elites {
            if def.find_prefix == "below" {
                assert!(also.is_some_and(|a| a != first), "{mark}");
            } else {
                assert_eq!(also, None, "{}: {mark}", def.find_prefix);
            }
        }
    }
    let def = STAGES
        .iter()
        .copied()
        .find(|d| d.find_prefix == "below")
        .unwrap();
    let (run, w) = StageRun::start(def);
    let elites: Vec<&crate::enemy::Enemy> =
        w.enemies.iter().filter(|e| e.elite.is_some()).collect();
    assert_eq!(elites.len(), 3);
    for (e, &(_, kind, first, also)) in elites.iter().zip(def.elites) {
        assert_eq!(e.kind, kind);
        assert_eq!(e.affixes().collect::<Vec<_>>(), vec![first, also.unwrap()]);
        let base = scale_up(crate::species::def(kind).hp, tier(def.tier).hp);
        assert_eq!(e.max_hp, scale_up(base, ELITE_HP), "{kind:?}: life once");
        assert!((e.body_scale() - ELITE_SCALE).abs() < 1e-5);
        assert!(
            (e.radius - crate::species::def(kind).radius * ELITE_SCALE).abs() < 1e-5,
            "{kind:?}: body once"
        );
    }
    use crate::enemy::Affix;
    let third = elites
        .iter()
        .find(|e| run.zone_at(e.pos) == 3)
        .expect("an elite in the third room");
    assert!(!third.has(Affix::Lingering) && !third.has(Affix::Splitting));
}

/// 0399: 벽 상자는 곁의 바닥을 따라간다 — 걷는 칸에 선 눈높이의 수평 광선은 바로 옆 벽 칸에 늘 막힌다(높은 방 · 꺼진 구덩이 다).
#[test]
fn wall_boxes_stand_as_high_as_the_floor_beside_them() {
    for def in STAGES {
        let (run, _) = StageRun::start(def);
        let lv = &run.level;
        let g = lv.ground();
        for z in 1..lv.h - 1 {
            for x in 1..lv.w - 1 {
                if !lv.walkable(x, z) {
                    continue;
                }
                let eye = g.center(x, z) + Vec3::Y * (WALL_H - 0.5);
                for (nx, nz) in [(x - 1, z), (x + 1, z), (x, z - 1), (x, z + 1)] {
                    if lv.cell(nx, nz) != b'#' {
                        continue;
                    }
                    for y in [eye, g.center(x, z) + Vec3::Y * 0.3] {
                        let to = lv.at(nx, nz) - lv.at(x, z);
                        let d = lv
                            .walls
                            .iter()
                            .filter_map(|b| b.ray(y, to.normalize()))
                            .fold(f32::MAX, f32::min);
                        assert!(
                            (d - CELL * 0.5).abs() < 0.01,
                            "{} ({x},{z}) → ({nx},{nz}) at {:.1} m: {d}",
                            def.find_prefix,
                            y.y
                        );
                    }
                }
            }
        }
    }
}

/// 0402: 화로마다 등불 자리 셋 — 걸을 수 있는 바닥이고, 화로 바로 앞(쉬는 자리 · 다시 일어서는 자리)과 다른 할 일을 가리지 않는다.
#[test]
fn every_hearth_has_three_places_for_lights_out_of_the_way() {
    let mut hearths = 0;
    for def in STAGES {
        let (run, w) = StageRun::start(def);
        assert_eq!(run.lamps.spots.len(), run.rests.len());
        for (h, spots) in run.lamps.spots.iter().enumerate() {
            hearths += 1;
            let at = run.rests[h];
            let name = format!("{} hearth {h}", def.find_prefix);
            assert_eq!(spots.len(), lamps::SPOTS, "{name} at {at:?}");
            for &p in spots {
                let d = |q: Vec3| vec2(p.x - q.x, p.z - q.z).length();
                assert!(d(at) > crate::tuning::LAMP_REACH + 1.2, "{name}: {p:?}");
                let up = at + vec3(0.0, 0.0, 1.4);
                assert!(d(up) > crate::tuning::LAMP_REACH, "{name}: {p:?}");
                assert!(!w.obstacles.iter().any(|b| p.x > b.min.x
                    && p.x < b.max.x
                    && p.z > b.min.z
                    && p.z < b.max.z
                    && b.max.y > p.y + 0.1));
                for c in &run.chest.at {
                    assert!(d(*c) >= CHEST_REACH + crate::tuning::LAMP_REACH, "{name}");
                }
            }
        }
    }
    // 다 켜는 값이 첫 판에 남는 잔불(0340 · 0392 — 2,600 남짓)보다 많다: 한 판에 다 켜지지 않는다.
    let all = hearths * lamps::SPOTS as u32 * crate::tuning::LAMP_COST;
    assert!(all > 2_600, "{hearths} hearths, {all} embers");
}

/// 0402: 여섯째 문지기 전에는 없다. 곁에서 누르면 값만큼 줄고 하나 켜진다 — 모자라거나 적이 가까우면 버튼은 그대로 점프이고
/// 잔불은 줄지 않는다. 능력치와 체력은 그대로다.
#[test]
fn a_light_costs_embers_and_changes_nothing_else() {
    let press = Actions {
        interact: true,
        ..Default::default()
    };
    let cost = crate::tuning::LAMP_COST;
    let stand = |run: &StageRun, w: &mut World| {
        w.player.pos = run.lamps.next(0).unwrap();
        w.player.prev = w.player.pos;
    };
    let (mut run, mut w) = StageRun::start(STAGES[6]);
    w.set_embers(cost * 5 - 1);
    stand(&run, &mut w);
    tick(&mut run, &mut w, Actions::default());
    assert!(run.lamps.near.is_none(), "closed until the sixth keeper");
    run.set_lamps(true, |_| 0);
    let (hp, max) = (w.player.hp, w.player.max_hp);
    for n in 1..=4u32 {
        stand(&run, &mut w);
        tick(&mut run, &mut w, Actions::default());
        assert_eq!(run.near(), Some(Near::Lamp { full: n > 3 }));
        assert!(w.interact_here);
        tick(&mut run, &mut w, press);
        assert_eq!(run.take_lamp(), Some(0));
        assert_eq!(run.lamps.laid[0], n);
        assert_eq!(w.embers(), cost * (5 - n) - 1);
    }
    assert_eq!(run.lamps.lit().count(), 3, "the fourth changed the first");
    assert_eq!((w.player.hp, w.player.max_hp), (hp, max));
    assert!(!run.take_rested(), "leaving a light is not resting");
    // 모자란다: 까닭만 보이고 버튼은 점프다.
    stand(&run, &mut w);
    tick(&mut run, &mut w, Actions::default());
    assert!(!run.lamps.ready);
    tick(&mut run, &mut w, press);
    assert_eq!((run.take_lamp(), w.embers()), (None, cost - 1));
    // 적이 가깝다: 잔불이 있어도 놓지 않는다.
    w.set_embers(cost * 5);
    stand(&run, &mut w);
    let i = w.spawn(
        crate::species::Kind::Husk,
        w.player.pos + vec3(3.0, 0.0, 0.0),
    );
    w.enemies[i].state = EState::Chase;
    tick(&mut run, &mut w, Actions::default());
    assert!(!run.lamps.ready && !matches!(run.near(), Some(Near::Lamp { .. })));
}
