//! 실 감긴 잔재(0388 6절 — 빈 자리의 잡몹): 바닥의 매듭이 몸이 걸어온 길을 따라 뒤에 끌려온다. 몸은 피해를 반만 받고 휘청이지
//! 않는다 — 받아쳤을 때만 휘청이고 그동안 매듭이 멈춘다. 매듭은 칼끝 · 탄으로 닳아 끊기면 몸이 체력과 상관없이 쓰러진다.
use super::*;
use crate::tuning::{STRUNG_HOLD, STRUNG_KNOT_WEAR, STRUNG_TAKE, STRUNG_TRAIL, TICK_DT};

fn ticks(secs: f32) -> usize {
    (secs / TICK_DT).ceil() as usize
}

fn flat(a: Vec3, b: Vec3) -> f32 {
    vec2(a.x - b.x, a.z - b.z).length()
}

/// 실 감긴 잔재 하나를 `at`에 `facing`을 보고 세워 둔다(쫓지도 치지도 않는다) — 첫 틱에 매듭이 몸 뒤 `STRUNG_TRAIL`에 놓인다.
fn strung(w: &mut World, at: Vec3, facing: f32, hp: i32) -> usize {
    let i = w.spawn(Kind::Strung, at);
    let en = &mut w.enemies[i];
    en.facing = facing;
    en.hp = hp;
    en.max_hp = hp;
    en.state = EState::Recover { t: -1000.0 };
    i
}

/// 걸어오는 몸의 매듭은 걸어온 길 위 `STRUNG_TRAIL` 뒤(방랑자에게서 먼 쪽)에 끌려온다.
#[test]
fn the_knot_trails_behind_the_walking_body() {
    let t = Tuning::default();
    let mut w = World::new("test", 40.0);
    let s = w.spawn(Kind::Strung, vec3(0.0, 0.0, -12.0));
    w.enemies[s].state = EState::Chase;
    w.player.pos = vec3(0.0, 0.0, 12.0);
    w.player.prev = w.player.pos;
    let from = w.enemies[s].pos;
    for _ in 0..ticks(2.5) {
        w.step(&Actions::default(), &t);
    }
    let en = &w.enemies[s];
    assert!(en.pos.z - from.z > 4.0, "it walks: {:?}", en.pos);
    let knot = en.tether.as_ref().expect("laid").knot;
    assert!(
        (flat(knot, en.pos) - STRUNG_TRAIL).abs() < 0.4,
        "{knot:?} {:?}",
        en.pos
    );
    assert!(knot.z < en.pos.z, "behind the body, away from the wanderer");
}

/// 몸은 같은 타에 잔재의 반(올림)만 잃는다 — 그리고 강타를 거듭 맞아도 휘청이지 않고 자세도 쌓이지 않는다. 밖에서 건 휘청은 다음
/// 틱에 걷힌다.
#[test]
fn the_body_takes_half_and_never_staggers() {
    let t = Tuning::default();
    let lost = |kind: Kind| {
        let mut w = World::new("test", 20.0);
        let i = w.spawn(kind, vec3(0.0, 0.0, -1.2));
        w.enemies[i].hp = 1000;
        w.enemies[i].max_hp = 1000;
        idle(&mut w);
        w.player.facing = std::f32::consts::PI;
        press(
            &t,
            &mut w,
            Actions {
                attack: true,
                ..Default::default()
            },
            30,
        );
        1000 - w.enemies[i].hp
    };
    let (husk, body) = (lost(Kind::Husk), lost(Kind::Strung));
    assert!(husk > 0);
    assert_eq!(body, ((husk as f32 * STRUNG_TAKE).ceil() as i32).max(1));

    let mut w = World::new("test", 20.0);
    let s = strung(&mut w, vec3(0.0, 0.0, -1.2), 0.0, 100_000);
    w.player.facing = std::f32::consts::PI;
    for _ in 0..6 {
        w.player.pos = Vec3::ZERO;
        w.player.prev = w.player.pos;
        // 맞아 밀린 몸을 되돌린다(밀림은 받는다 — 휘청이 아니다).
        let en = &mut w.enemies[s];
        en.pos = vec3(0.0, 0.0, -1.2);
        en.prev = en.pos;
        en.knock = Vec3::ZERO;
        // 강타가 몸 뒤의 매듭까지 닿아도 끊기지 않게(여기서 보는 것은 몸이다).
        if let Some(k) = en.tether.as_mut() {
            k.wear = -1_000_000;
        }
        let (_, ev) = hold_attack(&mut w, &t, 70, 30);
        assert!(ev.iter().any(|e| matches!(e, Event::Hit { .. })));
        assert!(!matches!(w.enemies[s].state, EState::Stagger { .. }));
        assert_eq!(w.enemies[s].stance.poise, 0.0);
    }
    w.enemies[s].state = EState::Stagger { t: 0.0, dur: 1.0 };
    w.step(&Actions::default(), &t);
    assert!(!matches!(w.enemies[s].state, EState::Stagger { .. }));
}

/// 받아치면 `STRUNG_HOLD`초 휘청이고, 그동안 몸이 밀려도 매듭은 제자리다. 멈춤이 풀리면 다시 끌려온다.
#[test]
fn a_parry_staggers_it_and_holds_the_knot_still() {
    let t = Tuning::default();
    let mut w = mob_swinging_in_front(&t);
    w.enemies.clear();
    let s = w.spawn(Kind::Strung, vec3(0.0, 0.0, -1.2));
    let en = &mut w.enemies[s];
    en.facing = 0.0;
    en.atk = Atk::Smash;
    en.state = EState::Tele { t: en.tele_dur() };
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
        w.enemies[s].state,
        EState::Stagger { dur, .. } if (dur - STRUNG_HOLD).abs() < 1e-4
    ));
    let knot = w.enemies[s].tether.as_ref().expect("laid").knot;
    let body = w.enemies[s].pos;
    for _ in 0..ticks(STRUNG_HOLD - 0.2) {
        w.step(&Actions::default(), &t);
        assert_eq!(w.enemies[s].tether.as_ref().unwrap().knot, knot);
    }
    assert!(flat(w.enemies[s].pos, body) > 0.3, "the body was pushed");
    assert!(matches!(w.enemies[s].state, EState::Stagger { .. }));
    // 멈춤이 풀리면 쫓는 몸을 따라 다시 끌려온다.
    w.player.pos = vec3(0.0, 0.0, 10.0);
    for _ in 0..ticks(3.0) {
        w.step(&Actions::default(), &t);
    }
    assert!(flat(w.enemies[s].tether.as_ref().unwrap().knot, knot) > 1.0);
}

/// 매듭은 칼끝으로 닳아(`STRUNG_KNOT_WEAR`) 끊기고, 끊기면 몸이 체력과 상관없이 그 자리에서 쓰러진다 — 보통의 쓰러짐(잔불도).
#[test]
fn cutting_the_knot_fells_the_body_whatever_its_health() {
    let t = Tuning::default();
    let mut w = World::new("test", 40.0);
    // 몸은 -z를 보고 4.4 m 앞에 — 매듭은 그 뒤(방랑자 쪽) 1.4 m 앞.
    let s = strung(&mut w, vec3(0.0, 0.0, -4.4), std::f32::consts::PI, 100_000);
    w.step(&Actions::default(), &t);
    assert!(
        flat(
            w.enemies[s].tether.as_ref().unwrap().knot,
            vec3(0.0, 0.0, -1.4)
        ) < 0.05
    );
    w.player.facing = std::f32::consts::PI;
    let (mut blows, mut ev) = (0, Vec::new());
    for i in 0..ticks(8.0) {
        if i % 40 == 0 {
            w.player.pos = Vec3::ZERO;
            w.player.prev = w.player.pos;
            blows += 1;
        }
        let a = Actions {
            attack: i % 40 == 0,
            ..Default::default()
        };
        ev = w.step(&a, &t);
        if !w.enemies[s].alive() {
            break;
        }
    }
    assert!(!w.enemies[s].alive(), "the knot was cut");
    assert!((2..=5).contains(&blows), "{blows} blows");
    assert!(ev.iter().any(|e| matches!(e, Event::KnotCut { .. })));
    assert!(ev.iter().any(|e| matches!(e, Event::EnemyDown { .. })));
    assert_eq!(w.enemies[s].hp, 0);
    assert!(w.enemies[s].tether.as_ref().unwrap().wear >= STRUNG_KNOT_WEAR);
    w.step(&Actions::default(), &t);
    assert!(
        w.enemies[s].dropped && !w.drops.is_empty(),
        "it drops embers"
    );
}

/// 탄도 매듭을 닳게 한다(지나가는 걸음에 한 번) — 스킬(광역)은 닳게 하지 않는다.
#[test]
fn bolts_wear_the_knot_and_skills_do_not() {
    let t = Tuning::default();
    let mut w = World::new("test", 40.0);
    // 몸은 -z를 보고 (0, -9) — 매듭은 그 앞(방랑자 쪽) (0, -6): 탄의 길(-z) 위.
    let s = strung(&mut w, vec3(0.0, 0.0, -9.0), std::f32::consts::PI, 100_000);
    w.player.facing = std::f32::consts::PI;
    let ev = press(
        &t,
        &mut w,
        Actions {
            cast: true,
            ..Default::default()
        },
        60,
    );
    assert!(ev.iter().any(|e| matches!(e, Event::Cast { .. })));
    assert!(
        w.enemies[s].tether.as_ref().unwrap().wear > 0,
        "a bolt wears it"
    );

    let mut w = World::new("test", 40.0);
    let s = strung(&mut w, vec3(0.0, 0.0, -4.4), std::f32::consts::PI, 100_000);
    w.set_skills([crate::skills::Id::Whirl, crate::skills::Id::Cut]);
    w.step(&Actions::default(), &t);
    let mut ev = w.step(
        &Actions {
            skill1: true,
            ..Default::default()
        },
        &t,
    );
    for _ in 0..ticks(1.5) {
        ev.extend(w.step(&Actions::default(), &t));
    }
    assert!(ev.iter().any(|e| matches!(e, Event::SkillStart { .. })));
    assert_eq!(
        w.enemies[s].tether.as_ref().unwrap().wear,
        0,
        "skills leave it be"
    );
}

/// Stage 7 QA 3: 몸 앞에서만 치는 칼은 매듭에 닿지 않는다 — 맞아 밀린 몸이 제 매듭 쪽으로 물러서도 매듭은 몸 뒤 `STRUNG_GAP_MIN`
/// 밖으로 같이 밀려난다. 쫓아와 치는 몸에 12초 동안 평타를 줄곧 넣어도(방랑자는 쓰러지지 않게) 매듭은 닳지 않고 몸은 서 있다.
#[test]
fn front_blows_that_knock_the_body_back_never_reach_the_knot() {
    use crate::tuning::STRUNG_GAP_MIN;
    let t = Tuning::default();
    let mut w = World::new("test", 40.0);
    let s = w.spawn(Kind::Strung, vec3(0.0, 0.0, -6.0));
    let en = &mut w.enemies[s];
    en.state = EState::Chase;
    en.hp = 100_000;
    en.max_hp = 100_000;
    let (mut hits, mut pushed) = (0, 0);
    for i in 0..ticks(12.0) {
        w.player.hp = w.player.max_hp;
        let d = w.enemies[s].pos - w.player.pos;
        w.player.facing = d.x.atan2_d(d.z);
        let ev = w.step(
            &Actions {
                attack: i % 24 == 0,
                ..Default::default()
            },
            &t,
        );
        let en = &w.enemies[s];
        assert!(en.alive(), "cut at tick {i}");
        hits += ev
            .iter()
            .filter(|e| matches!(e, Event::Hit { at } if flat(*at, en.pos) < 1.0))
            .count();
        if en.knock.length() > 0.5 {
            pushed += 1;
        }
        let k = en.tether.as_ref().expect("laid");
        assert_eq!(k.wear, 0, "the knot was struck at tick {i}");
        if k.hold <= 0.0 {
            assert!(
                flat(k.knot, en.pos) >= STRUNG_GAP_MIN - 0.05,
                "tick {i}: {:?} {:?}",
                k.knot,
                en.pos
            );
        }
    }
    assert!(hits >= 10, "the body was struck {hits} times");
    assert!(pushed > 0, "and knocked back");
}

/// Stage 7 QA 3: 받아치고 돌아가는 답은 그대로다 — 받아쳐 멈춘 매듭 쪽으로 돌아가 치면 멈춤(`STRUNG_HOLD`) 안에 끊긴다.
#[test]
fn a_parry_then_going_round_still_cuts_the_knot() {
    let t = Tuning::default();
    let mut w = mob_swinging_in_front(&t);
    w.enemies.clear();
    let s = w.spawn(Kind::Strung, vec3(0.0, 0.0, -1.2));
    let en = &mut w.enemies[s];
    en.facing = 0.0;
    en.hp = 100_000;
    en.max_hp = 100_000;
    en.atk = Atk::Smash;
    en.state = EState::Tele { t: en.tele_dur() };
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
    // 몸을 돌아 매듭 곁(몸에서 먼 쪽)으로.
    let (knot, body) = (w.enemies[s].tether.as_ref().unwrap().knot, w.enemies[s].pos);
    let out = vec3(knot.x - body.x, 0.0, knot.z - body.z).normalize();
    w.player.pos = knot + out * 1.2;
    w.player.prev = w.player.pos;
    w.player.facing = (-out.x).atan2_d(-out.z);
    let mut cut_at = None;
    for i in 0..ticks(STRUNG_HOLD - 0.1) {
        let ev = w.step(
            &Actions {
                attack: i % 24 == 0,
                ..Default::default()
            },
            &t,
        );
        if ev.iter().any(|e| matches!(e, Event::KnotCut { .. })) {
            cut_at = Some(i);
            break;
        }
    }
    assert!(cut_at.is_some(), "the knot was cut inside the hold");
    assert!(!w.enemies[s].alive());
}

/// Stage 7 QA 5: 매듭은 구덩이 위에 놓이지 않는다 — 구덩이를 등진 몸의 매듭은 몸 둘레의 바닥으로 비켜 선다.
#[test]
fn a_knot_keeps_off_the_pit() {
    use crate::world::seam::Seam;
    let t = Tuning::default();
    let mut w = World::new("test", 40.0);
    // 몸(0, 0)의 뒤(+z) 2 ~ 6 m가 구덩이 띠(x -1 ~ 1, 한 칸 2 m) — 몸은 -z(방랑자 쪽)를 본다.
    let pits: Vec<Vec3> = (0..2)
        .map(|k| vec3(0.0, 0.0, 3.0 + 2.0 * k as f32))
        .collect();
    w.seam = Seam::new(pits.clone(), 2.0);
    w.sync_seam();
    let s = strung(&mut w, Vec3::ZERO, std::f32::consts::PI, 100);
    w.step(&Actions::default(), &t);
    let k = w.enemies[s].tether.as_ref().unwrap().knot;
    for p in &pits {
        assert!(
            (k.x - p.x).abs() > 1.0 || (k.z - p.z).abs() > 1.0,
            "the knot {k:?} sits over the pit {p:?}"
        );
    }
    assert!(flat(k, Vec3::ZERO) >= crate::tuning::STRUNG_GAP_MIN - 0.05);
    assert!(k.z > 0.0, "still behind the body: {k:?}");
}
