//! 뿌리 뜯는 굴벌레(0386 7절 · 9절 5 — 뿌리의 안쪽의 필드 보스): 방의 굴로 들어갔다 다른 굴에서 나온다. 땅속에서는 맞지 않고
//! (0352 뱀장어의 잠김과 같은 틀) 나올 굴에 흙이 솟는 원판 예고(받지 못한다 — 비킨다) 뒤 솟구쳐, 곧장 뿌리를 갉으며 돌진한다(받아친다).
//! 땅 위에서는 한 번 물고 다시 굴로 간다. 이기면 회랑 동쪽 곁방의 무너진 굴이 지름길로 열리고, 기록에 남아 다음 판에도 열려 있다.
use super::*;
use crate::enemy::{Atk, TeleShape};
use crate::stage::{StageRun, STAGES};
use crate::tuning::{BORER_HEAVE, BORER_HOLES_R, BORER_HOLE_NEAR, BORER_UNDER, BORER_UNDER_ROUSED};

/// 터의 굴 넷(엎드린 자리 둘레의 네 귀 — 지도의 `B`와 같은 꼴).
const HOLES: [Vec3; 4] = [
    vec3(-6.0, 0.0, -5.0),
    vec3(6.0, 0.0, -5.0),
    vec3(-6.0, 0.0, 5.0),
    vec3(6.0, 0.0, 5.0),
];

fn ticks(secs: f32) -> usize {
    (secs / TICK_DT).ceil() as usize
}

fn flat(a: Vec3, b: Vec3) -> f32 {
    vec2(a.x - b.x, a.z - b.z).length()
}

/// 굴 넷(`holes`)이 난 마당의 `at`에 엎드렸다 깨어 쫓는 굴벌레 하나(박자는 굴리지 않는다).
fn yard(at: Vec3, holes: &[Vec3]) -> (World, usize) {
    let mut w = World::new("test", 40.0);
    w.burrows = holes.to_vec();
    let b = w.spawn(Kind::Borer, at);
    let en = &mut w.enemies[b];
    en.lie_in_wait(0.0);
    en.state = EState::Chase;
    en.stand = 1.0;
    en.steady = true;
    (w, b)
}

/// 방랑자를 `at`에 세워 둔 채 한 틱.
fn hold(w: &mut World, at: Vec3, a: &Actions) -> Vec<Event> {
    w.player.pos = at;
    w.player.prev = at;
    w.step(a, &Tuning::default())
}

/// 방랑자를 `at`에 세워 둔 채 `secs`초 — 굴벌레가 연 수(예고가 시작된 차례대로, 그 때 땅속이었나와 함께). 땅 위로 나온 뒤 다시
/// 굴에 들면 멈춘다(`stop_under`).
fn watch(w: &mut World, b: usize, at: Vec3, secs: f32, stop_under: bool) -> Vec<(Atk, bool)> {
    let mut moves = Vec::new();
    let mut last: Option<f32> = None;
    let mut aired = !w.enemies[b].delved();
    for _ in 0..ticks(secs) {
        hold(w, at, &Actions::default());
        let en = &w.enemies[b];
        let now = match en.state {
            EState::Tele { t } => Some(t),
            _ => None,
        };
        if let Some(t) = now {
            if last.is_none_or(|l| t < l) {
                moves.push((en.atk, en.delved()));
            }
        }
        last = now;
        if !en.delved() {
            aired = true;
        } else if aired && stop_under && !moves.is_empty() {
            break;
        }
    }
    moves
}

/// 땅 위에서 쫓는 굴벌레는 방랑자에게 오지 않고 가장 가까운 굴로 기어가 들어간다 — 흙 튀는 소리(`HandSink`)가 그 굴에서 난다.
/// 땅속은 맞지도 새로 락온되지도 않고, 몸을 그리지 않는다.
#[test]
fn it_crawls_to_the_nearest_burrow_and_goes_under() {
    let (mut w, b) = yard(vec3(-3.0, 0.0, -2.0), &HOLES);
    w.unhurt = true;
    let far = vec3(9.0, 0.0, 9.0);
    let mut sank = None;
    for _ in 0..ticks(3.0) {
        let ev = hold(&mut w, far, &Actions::default());
        if let Some(at) = ev.iter().find_map(|e| match e {
            Event::HandSink { at } => Some(*at),
            _ => None,
        }) {
            sank = Some(at);
            break;
        }
    }
    let at = sank.expect("it went under");
    assert!(flat(at, HOLES[0]) < 1e-4, "the nearest burrow: {at:?}");
    let en = &w.enemies[b];
    assert!(en.delved() && en.sunk() && en.submerged());
    assert!(flat(en.pos, HOLES[0]) < 1e-4);
    assert!(!en.active() && !en.lockable());
}

/// 땅속에 있는 동안은 어떤 타도 들지 않는다 — 걸어 둔 락온은 풀리지 않고(솟는 흙으로 옮겨 간다), 싸움은 이어진다.
#[test]
fn underground_no_blow_lands_and_a_held_lock_stays() {
    let (mut w, b) = yard(vec3(-3.0, 0.0, -2.0), &HOLES);
    w.enemies[b].delve_into(HOLES[0]);
    w.lock = Some(b);
    let hp = w.enemies[b].hp;
    // 굴 바로 앞, 굴 쪽(-z)을 보고 친다.
    let at = HOLES[0] + vec3(0.0, 0.0, 1.2);
    w.player.facing = std::f32::consts::PI;
    let attack = Actions {
        attack: true,
        ..Default::default()
    };
    let idle = Actions::default();
    let mut ev = Vec::new();
    for i in 0..ticks(BORER_UNDER - 0.2) {
        w.player.stamina = 100.0;
        ev.extend(hold(&mut w, at, if i % 15 == 0 { &attack } else { &idle }));
        assert!(w.enemies[b].delved(), "still under at tick {i}");
    }
    let en = &w.enemies[b];
    assert_eq!(en.hp, hp, "the blade only cut earth");
    assert!(!ev.iter().any(|e| matches!(e, Event::Hit { .. })));
    assert_eq!(w.lock, Some(b), "a lock already held stays on the earth");
    assert!(en.fighting(), "under is still in the fight");
    // 같은 자리에서 땅 위(후딜)면 같은 평타가 든다.
    let en = &mut w.enemies[b];
    en.delve = None;
    en.state = EState::Recover { t: -1000.0 };
    let mut ev = Vec::new();
    for i in 0..40 {
        w.enemies[b].pos = HOLES[0];
        ev.extend(hold(&mut w, at, if i == 0 { &attack } else { &idle }));
    }
    assert!(w.enemies[b].hp < hp);
    assert!(ev.iter().any(|e| matches!(e, Event::Hit { .. })));
}

/// 땅속에서 `BORER_UNDER`초가 지나면 들어간 굴이 아닌 굴 가운데 방랑자에게 가장 가까운 굴 밑으로 옮겨, 거기에 흙이 솟는 원판
/// 예고(`BORER_HEAVE`초 — 받지 못한다)를 연다. 예고 동안은 아직 땅속이고, 끝나는 틱에 솟구쳐 둘레를 친다.
#[test]
fn it_heaves_the_earth_at_the_burrow_nearest_the_wanderer_before_it_comes_out() {
    let (mut w, b) = yard(vec3(-3.0, 0.0, -2.0), &HOLES);
    w.enemies[b].delve_into(HOLES[0]);
    // 방랑자는 들어간 굴 곁이 아니라 동남쪽 굴(6, -5) 곁에 선다 — 솟는 둘레 안.
    let at = vec3(5.0, 0.0, -3.0);
    let hp = w.player.hp;
    let mut waited = 0;
    while !matches!(w.enemies[b].state, EState::Tele { .. }) {
        hold(&mut w, at, &Actions::default());
        waited += 1;
        assert!(waited < ticks(BORER_UNDER + 1.0), "it never came up");
    }
    assert!(
        waited + 1 >= ticks(BORER_UNDER),
        "came up after {waited} ticks"
    );
    let en = &w.enemies[b];
    assert!(flat(en.pos, HOLES[1]) < 1e-4, "{:?}", en.pos);
    assert!(en.delved() && !en.active(), "the heave is still under");
    assert_eq!(en.atk, Atk::Smash);
    assert!(
        en.erupts() && !en.parryable(),
        "a heave is dodged, not parried"
    );
    assert!(matches!(en.tele_shape(), TeleShape::Disc { .. }));
    assert!((en.tele_dur() - BORER_HEAVE).abs() < 1e-4);
    assert_eq!(w.player.hp, hp, "the earth only stirs");
    let mut tele = 1;
    while matches!(w.enemies[b].state, EState::Tele { .. }) {
        hold(&mut w, at, &Actions::default());
        tele += 1;
        assert!(tele <= ticks(BORER_HEAVE) + 2);
    }
    assert!(
        tele + 1 >= ticks(BORER_HEAVE),
        "the heave lasted {tele} ticks"
    );
    let en = &w.enemies[b];
    assert!(
        !en.delved() && en.active(),
        "out of the ground: {:?}",
        en.state
    );
    for _ in 0..ticks(0.3) {
        hold(&mut w, at, &Actions::default());
    }
    assert!(w.player.hp < hp, "standing on the burrow hurts");
}

/// 솟구친 뒤에는 곧장 뿌리를 갉으며 돌진한다(길 예고 — 받아친다): 받아치면 방랑자는 다치지 않는다.
#[test]
fn out_of_the_ground_it_gnaws_into_a_charge_that_a_parry_turns() {
    let t = Tuning::default();
    let (mut w, b) = yard(vec3(-3.0, 0.0, -2.0), &HOLES);
    w.enemies[b].delve_into(HOLES[0]);
    // 북동쪽 굴(6, 5)에서 4 m — 솟는 둘레 밖, 돌진이 닿는 곳. 굴 쪽(+z)을 본다.
    let at = vec3(6.0, 0.0, 1.0);
    w.player.facing = 0.0;
    let hp = w.player.hp;
    for _ in 0..ticks(BORER_UNDER + BORER_HEAVE + 2.0) {
        hold(&mut w, at, &Actions::default());
        let en = &w.enemies[b];
        if matches!(en.state, EState::Tele { .. }) && en.atk == Atk::Charge {
            break;
        }
    }
    let en = &w.enemies[b];
    assert_eq!(en.atk, Atk::Charge, "{:?}", en.state);
    assert!(
        flat(en.pos, HOLES[3]) < 1.0,
        "charges from where it came up"
    );
    assert!(en.parryable() && !en.erupts());
    assert!(matches!(en.tele_shape(), TeleShape::Lane { .. }));
    let mut parried = false;
    for _ in 0..ticks(3.0) {
        let en = &w.enemies[b];
        let near = matches!(en.state, EState::Charge { .. })
            && flat(en.pos, at) < en.def().radius + PLAYER_RADIUS + t[P::ParryReach];
        let a = Actions {
            parry: near && !matches!(w.player.state, PState::Parry { .. }),
            ..Default::default()
        };
        let ev = hold(&mut w, at, &a);
        if ev.iter().any(|e| matches!(e, Event::Parry { .. })) {
            parried = true;
            break;
        }
    }
    assert!(parried, "the charge was parried");
    assert_eq!(w.player.hp, hp);
}

/// 땅 위에서 방랑자가 닿는 거리면 한 번 문다(부채꼴 — 받아친다). 문 뒤로는 방랑자가 곁에 있어도 굴로 간다 — 나올 때마다 한 번.
#[test]
fn it_bites_once_per_surfacing_then_heads_for_a_burrow() {
    let (mut w, b) = yard(Vec3::ZERO, &HOLES);
    w.unhurt = true;
    let moves = watch(&mut w, b, vec3(0.0, 0.0, 2.0), 6.0, false);
    let en = &w.enemies[b];
    assert!(en.delved(), "it went under at last: {:?}", en.pos);
    let bites = moves.iter().filter(|(a, _)| *a == Atk::Slam).count();
    assert_eq!(bites, 1, "{moves:?}");
    assert_eq!(moves[0], (Atk::Slam, false));
}

/// 체력 반 아래(2단계)에서는 땅속이 짧고(`BORER_UNDER_ROUSED`) 솟구친 뒤의 돌진을 한 번 더 잇는다. 1단계는 돌진 하나.
#[test]
fn roused_it_stays_under_less_and_charges_twice() {
    let at = vec3(6.0, 0.0, 1.0);
    for (roused, under, charges) in [(false, BORER_UNDER, 1), (true, BORER_UNDER_ROUSED, 2)] {
        let (mut w, b) = yard(vec3(-3.0, 0.0, -2.0), &HOLES);
        w.unhurt = true;
        w.enemies[b].roused = roused;
        w.enemies[b].delve_into(HOLES[0]);
        let left = w.enemies[b].delve.map(|d| d.left);
        assert_eq!(left, Some(under), "roused {roused}");
        let moves = watch(&mut w, b, at, under + BORER_HEAVE + 8.0, true);
        assert_eq!(moves.first(), Some(&(Atk::Smash, true)), "{moves:?}");
        let n = moves.iter().filter(|(a, _)| *a == Atk::Charge).count();
        assert_eq!(n, charges, "roused {roused}: {moves:?}");
        assert!(w.enemies[b].delved(), "back under afterwards");
    }
}

/// 굴이 둘 못 되는 마당(땅이 없는 시험 · 모의)에서는 들어가지 않는다 — 땅 위의 수만 쓰며 방랑자에게 와서 문다.
#[test]
fn without_burrows_it_never_goes_under() {
    for holes in [&[][..], &HOLES[..1]] {
        let (mut w, b) = yard(Vec3::ZERO, holes);
        w.unhurt = true;
        let mut bit = false;
        for _ in 0..ticks(6.0) {
            hold(&mut w, vec3(9.0, 0.0, 0.0), &Actions::default());
            let en = &w.enemies[b];
            assert!(!en.delved());
            bit |= matches!(en.state, EState::Tele { .. }) && en.atk == Atk::Slam;
        }
        assert!(bit, "it came to bite ({} burrows)", holes.len());
    }
}

/// 뿌리의 안쪽: 굴벌레는 서쪽 곁방의 터에 엎드려 있고 그 둘레(`BORER_HOLES_R`)에 굴 넷이 서로 떨어져 난다. 회랑 동쪽 곁방의
/// 무너진 굴(지도 `I`)은 굴벌레를 쓰러뜨리기 전에는 막혀 있고, 쓰러뜨린 틱에 열린다.
#[test]
fn the_inner_roots_borer_has_four_burrows_and_its_fall_opens_the_tunnel() {
    let def = STAGES[5];
    let (mut run, mut w) = StageRun::start(def);
    let b = w.enemies.iter().position(|e| e.field).expect("the borer");
    let en = &w.enemies[b];
    assert_eq!(en.kind, Kind::Borer);
    assert!(en.lying());
    let home = en.home.expect("lies in wait").0;
    let holes: Vec<Vec3> = w
        .burrows
        .iter()
        .copied()
        .filter(|h| flat(*h, home) <= BORER_HOLES_R)
        .collect();
    assert_eq!((holes.len(), w.burrows.len()), (4, 4));
    for (i, a) in holes.iter().enumerate() {
        for c in &holes[i + 1..] {
            assert!(flat(*a, *c) > 4.0 * BORER_HOLE_NEAR, "{a:?} {c:?}");
        }
    }
    let tunnel = run.tunnel.expect("the caved-in burrow");
    assert!(!run.tunnel_open && w.obstacles.contains(&tunnel));
    // 쓰러뜨리지 않은 채 틱이 지나도 그대로.
    run.tick(&mut w, TICK_DT);
    assert!(!run.tunnel_open && w.obstacles.contains(&tunnel));
    w.enemies[b].state = EState::Dead;
    run.tick(&mut w, TICK_DT);
    assert!(run.tunnel_open && !w.obstacles.contains(&tunnel));
}

/// 지름길은 판을 넘어 남는다(0386 11절): 기록에서 이미 쓰러뜨린 굴벌레(`set_field_beaten` — 기록 `fields`)면 새 판의 첫 틱에
/// 열린다 — 굴벌레가 다시 엎드려 있어도.
#[test]
fn a_borer_beaten_in_an_earlier_run_leaves_the_tunnel_open() {
    let (mut run, mut w) = StageRun::start(STAGES[5]);
    run.set_field_beaten(true);
    run.tick(&mut w, TICK_DT);
    let tunnel = run.tunnel.unwrap();
    assert!(run.tunnel_open && !w.obstacles.contains(&tunnel));
    let en = w.enemies.iter().find(|e| e.field).expect("lies again");
    assert!(en.alive() && en.lying());
}
