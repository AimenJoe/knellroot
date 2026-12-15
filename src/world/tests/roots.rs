//! 당기는 뿌리(0386 — 뿌리의 안쪽의 기믹): 줄이 쉬고 · 예고하고 · 끈다. 땅에 선 방랑자는 마디 쪽으로 끌리고(걷기에 더해진다 —
//! 거슬러 걸으면 느리게 나아간다), 구르거나 떠 있으면 끌리지 않으며, 끌림만으로는 다치지 않는다. 적은 깨우지 않고 끌고, 문지기는
//! 끌지 않는다. 끌림 끝에 마디 곁에 모인 싸우는 적은 서로 부딪혀 휘청인다. 마디를 치면(손 · 탄) 줄이 `ROOT_STOP`초 멈춘다.
use super::*;
use crate::tuning::{
    ROOT_BUMP, ROOT_PULL, ROOT_PULL_TIME, ROOT_REST, ROOT_STOP, ROOT_TELE, TICK_DT,
};
use crate::world::roots::Root;

fn ticks(secs: f32) -> usize {
    (secs / TICK_DT).ceil() as usize
}

/// +x로 끄는 줄 하나(꼬리 (-14, 0, 0) → 마디 원점, 반폭 2 m) — `lead`초 뒤 끌림이 시작한다. 방랑자는 줄 밖 먼 곳.
fn root_world(lead: f32) -> World {
    let mut w = World::new("test", 40.0);
    // 입력 기준을 월드 축에 맞춘다(이동 x = 월드 +x).
    w.view_yaw = Some(0.0);
    w.roots.push(Root::new(
        vec3(-14.0, 0.0, 0.0),
        Vec3::ZERO,
        2.0,
        ROOT_REST + ROOT_TELE - lead,
    ));
    w.player.pos = vec3(0.0, 0.0, 30.0);
    w.player.prev = w.player.pos;
    w
}

fn steps(w: &mut World, t: &Tuning, a: Actions, n: usize) -> Vec<Event> {
    let mut ev = Vec::new();
    for _ in 0..n {
        ev.extend(w.step(&a, t));
    }
    ev
}

fn walk(x: f32) -> Actions {
    Actions {
        move_dir: vec2(x, 0.0),
        ..Default::default()
    }
}

/// 땅에 선 방랑자는 `ROOT_PULL` m/s로 마디 쪽에 끌리고, 마디에서 멈추며, 다치지 않는다.
#[test]
fn a_grounded_wanderer_is_drawn_to_the_knot_unharmed() {
    let t = Tuning::default();
    let mut w = root_world(0.0);
    w.player.pos = vec3(-10.0, 0.0, 0.5);
    let hp = w.player.hp;
    let half = ticks(ROOT_PULL_TIME * 0.5);
    let ev = steps(&mut w, &t, Actions::default(), half);
    let moved = w.player.pos.x + 10.0;
    let want = ROOT_PULL * half as f32 * TICK_DT;
    assert!(
        (moved - want).abs() < 0.1,
        "moved {moved:.2}m, want {want:.2}m"
    );
    assert!(
        w.player.pos.z.abs() - 0.5 < 1e-3,
        "drawn along the root only"
    );
    // 다 끌려도 마디를 넘지 않는다 — 마디에서 멈춘다.
    let mut w = root_world(0.0);
    w.player.pos = vec3(-1.0, 0.0, 0.0);
    steps(&mut w, &t, Actions::default(), ticks(ROOT_PULL_TIME));
    assert!(
        w.player.pos.x <= 1e-3 && w.player.pos.x > -0.1,
        "{:?}",
        w.player.pos
    );
    assert_eq!(w.player.hp, hp, "the pull alone does no harm");
    assert!(!ev.iter().any(|e| matches!(e, Event::PlayerHurt)));
}

/// 끌림은 걷기에 더해진다 — 마디를 등지고 걸으면 나아가지만 끌리지 않을 때보다 덜 간다.
#[test]
fn walking_against_the_pull_still_gets_somewhere_slowly() {
    let t = Tuning::default();
    let n = ticks(ROOT_PULL_TIME * 0.8);
    let run = |with_root: bool| {
        let mut w = root_world(0.0);
        if !with_root {
            w.roots.clear();
        }
        w.player.pos = vec3(-4.0, 0.0, 0.0);
        steps(&mut w, &t, walk(-1.0), n);
        -4.0 - w.player.pos.x
    };
    let (free, against) = (run(false), run(true));
    assert!(against > 0.5, "still makes headway: {against:.2}m");
    let lost = free - against;
    let want = ROOT_PULL * n as f32 * TICK_DT;
    assert!(
        (lost - want).abs() < 0.3,
        "lost {lost:.2}m to the pull, want {want:.2}m"
    );
}

/// 구르는 동안 · 뛰어 떠 있는 동안은 끌리지 않는다.
#[test]
fn rolling_or_airborne_wanderers_are_not_drawn() {
    let t = Tuning::default();
    // 구르기: 줄을 가로질러(-z) 구른다 — 구르는 틱마다 x는 그대로.
    let mut w = root_world(0.0);
    w.player.pos = vec3(-8.0, 0.0, 1.5);
    w.step(
        &Actions {
            dodge: true,
            move_dir: vec2(0.0, 1.0),
            ..Default::default()
        },
        &t,
    );
    let mut rolled = 0;
    for _ in 0..ticks(ROOT_PULL_TIME) {
        if !matches!(w.player.state, PState::Dodge { .. }) {
            break;
        }
        let x = w.player.pos.x;
        w.step(&Actions::default(), &t);
        if matches!(w.player.state, PState::Dodge { .. }) {
            assert!((w.player.pos.x - x).abs() < 1e-4, "drawn while rolling");
            rolled += 1;
        }
    }
    assert!(rolled > 3, "rolled {rolled} ticks");
    // 뛰기: 떠 있는 동안 x는 그대로.
    let mut w = root_world(0.0);
    w.player.pos = vec3(-8.0, 0.0, 0.0);
    w.step(
        &Actions {
            jump: true,
            ..Default::default()
        },
        &t,
    );
    let mut flew = 0;
    for _ in 0..ticks(ROOT_PULL_TIME) {
        let x = w.player.pos.x;
        w.step(&Actions::default(), &t);
        if w.player.air > t[P::JumpClear] {
            assert!((w.player.pos.x - x).abs() < 1e-4, "drawn in the air");
            flew += 1;
        }
    }
    assert!(flew > 3, "flew {flew} ticks");
}

/// 쉬는 적도 끌리지만 깨지 않는다. 문지기(`boss`)는 끌리지 않는다.
#[test]
fn a_resting_foe_is_moved_without_waking_and_a_warden_stays_put() {
    let t = Tuning::default();
    let mut w = root_world(0.0);
    let rest = w.spawn(Kind::Husk, vec3(-10.0, 0.0, 0.0));
    w.enemies[rest].state = EState::Idle;
    let boss = w.spawn(Kind::Husk, vec3(-10.0, 0.0, 1.0));
    w.enemies[boss].boss = true;
    w.enemies[boss].state = EState::Idle;
    steps(&mut w, &t, Actions::default(), ticks(ROOT_PULL_TIME * 0.5));
    assert!(w.enemies[rest].pos.x > -9.0, "{:?}", w.enemies[rest].pos);
    assert!(matches!(w.enemies[rest].state, EState::Idle));
    assert!((w.enemies[boss].pos.x + 10.0).abs() < 1e-3);
}

/// 끌림이 끝날 때 마디 곁에 끌리는 적이 둘 이상이면 싸우는 것들이 피해 없이 `ROOT_BUMP`초 휘청인다 — 하나뿐이면 아무 일 없다.
#[test]
fn foes_heaped_at_the_knot_bump_and_stagger() {
    let t = Tuning::default();
    for (n, bump) in [(2, true), (1, false)] {
        // 끌림이 끝나기 0.05초 전.
        let mut w = root_world(-(ROOT_PULL_TIME - 0.05));
        let at = [vec3(-0.5, 0.0, 0.3), vec3(0.3, 0.0, -0.5)];
        let ids: Vec<usize> = at[..n].iter().map(|&p| w.spawn(Kind::Husk, p)).collect();
        let hp: Vec<i32> = ids.iter().map(|&i| w.enemies[i].hp).collect();
        let mut ev = Vec::new();
        for _ in 0..ticks(0.2) {
            for (k, &i) in ids.iter().enumerate() {
                if !matches!(w.enemies[i].state, EState::Stagger { .. }) {
                    w.enemies[i].state = EState::Chase;
                    w.enemies[i].pos = at[k];
                }
            }
            ev.extend(w.step(&Actions::default(), &t));
        }
        let stag = ids
            .iter()
            .filter(|&&i| {
                matches!(w.enemies[i].state, EState::Stagger { dur, .. } if (dur - ROOT_BUMP).abs() < 1e-4)
            })
            .count();
        let said = ev
            .iter()
            .filter(|e| matches!(e, Event::VentStagger { .. }))
            .count();
        assert_eq!((stag, said), if bump { (n, n) } else { (0, 0) }, "{n} foes");
        let after: Vec<i32> = ids.iter().map(|&i| w.enemies[i].hp).collect();
        assert_eq!(hp, after, "no harm");
    }
}

/// 손으로 마디를 치면 그 줄이 `ROOT_STOP`초 멈춘다 — 끌리는 중이면 바로 끊기고, 한 휘두르기에 한 번. 멈춤이 끝나면 예고부터.
#[test]
fn striking_the_knot_stills_the_root_for_a_while() {
    let t = Tuning::default();
    let mut w = World::new("test", 40.0);
    // -z(방랑자가 보는 쪽) 1.4 m 앞의 마디, 줄은 +x 쪽으로 뻗어 방랑자는 줄 밖. 끄는 중.
    w.roots.push(Root::new(
        vec3(12.0, 0.0, -1.4),
        vec3(0.0, 0.0, -1.4),
        1.0,
        ROOT_REST + ROOT_TELE + 0.2,
    ));
    assert!(w.roots[0].pulling().is_some());
    let (mut stops, mut struck, mut told) = (0, None, None);
    for i in 0..ticks(ROOT_STOP + 1.0) {
        let a = Actions {
            attack: i == 0,
            ..Default::default()
        };
        for e in w.step(&a, &t) {
            match e {
                Event::RootStop { .. } => {
                    stops += 1;
                    struck = struck.or(Some(i));
                }
                Event::RootTell { .. } => told = told.or(Some(i)),
                _ => {}
            }
        }
        if struck.is_some() && told.is_none() {
            // 멈춤 동안은 예고도 끌림도 없다.
            assert!(w.roots[0].stopped() || w.roots[0].telling().is_some());
            assert!(w.roots[0].pulling().is_none());
        }
    }
    assert_eq!(stops, 1, "once a swing");
    let (struck, told) = (struck.expect("struck"), told.expect("tells again"));
    let quiet = (told - struck) as f32 * TICK_DT;
    assert!((quiet - ROOT_STOP).abs() < 0.05, "quiet for {quiet:.2}s");
}

/// 날아가는 탄이 마디에 닿아도 줄이 멈춘다 — 탄은 마디를 지나간다.
#[test]
fn a_bolt_through_the_knot_stills_the_root() {
    let t = Tuning::default();
    let mut w = World::new("test", 40.0);
    w.roots.push(Root::new(
        vec3(12.0, 0.0, -5.0),
        vec3(0.0, 0.0, -5.0),
        1.0,
        0.0,
    ));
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
    assert!(ev.iter().any(|e| matches!(e, Event::RootStop { .. })));
    assert!(w.roots[0].stopped());
}

/// Stage 6 QA(기의 첫 끌림): 기다리는 줄은 방랑자가 얼마나 머물다 오든 돌지 않고 있다가, 곁에 처음 들 때 예고부터 돈다 — 걸어서
/// 곧게 가로질러도 끌림이 줄 위에서 시작해 마디 쪽으로 끌린다.
#[test]
fn a_waiting_root_pulls_the_wanderer_on_the_first_crossing() {
    let t = Tuning::default();
    for linger in [0.0, 1.0, 2.5, 4.0, 7.0] {
        let mut w = root_world(0.0);
        w.roots[0] = w.roots[0].clone().waiting();
        w.player.pos = vec3(-7.0, 0.0, 14.0);
        w.player.prev = w.player.pos;
        let ev = steps(&mut w, &t, Actions::default(), ticks(linger));
        assert!(
            !ev.iter().any(|e| matches!(e, Event::RootTell { .. })),
            "no tell while the wanderer is away"
        );
        assert!(w.roots[0].waits);
        // 줄을 곧게 가로질러 걷는다(위 = -z).
        let across = Actions {
            move_dir: vec2(0.0, 1.0),
            ..Default::default()
        };
        let mut told = false;
        let mut pulled = false;
        for _ in 0..ticks(4.0) {
            let x0 = w.player.pos.x;
            let ev = w.step(&across, &t);
            told |= ev.iter().any(|e| matches!(e, Event::RootTell { .. }));
            pulled |= w.roots[0].pulling().is_some() && w.player.pos.x > x0 + 1e-4;
        }
        assert!(told, "lingered {linger}s: the line tells");
        assert!(pulled, "lingered {linger}s: drawn on the first crossing");
    }
}
