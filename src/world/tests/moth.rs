//! 실 먹는 좀벌레(0388 7절 · 9절 5 — 빈 자리의 필드 보스): 누운 다리 위를 지나면 그 다리가 가늘어지고, 가는 다리 위에 방랑자가
//! 서면 `MOTH_THIN_SWAY`초(깨어난 뒤 `MOTH_THIN_SWAY_ROUSED`) 흔들리다 내려앉는다 — 방랑자는 가까운 끝으로 내려선다(다치지 않는다).
//! 한 번 친 뒤로는 아직 가늘지 않은 다리로 기어간다. 수: 다리를 따라 미끄러지는 돌진(띠 — 받아친다) · 실가루 뿜기(원판 — 비킨다).
use super::*;
use crate::enemy::{Atk, TeleShape};
use crate::tuning::{
    MOTH_SPIT_TELE, MOTH_THIN_SWAY, MOTH_THIN_SWAY_ROUSED, SEAM_DRAG, SEAM_GATHER, TICK_DT,
};
use crate::world::seam::{BridgeState, Seam};

fn ticks(secs: f32) -> usize {
    (secs / TICK_DT).ceil() as usize
}

fn flat(a: Vec3, b: Vec3) -> f32 {
    vec2(a.x - b.x, a.z - b.z).length()
}

/// 구덩이: x -8 ~ 8(아홉 칸) × z -6 · -8(두 줄), 칸 2 m. 다리 둘(폭 두 칸): 서쪽 `A`(x -4 · -2, 짝 자리 x -8 · -6), 동쪽
/// `B`(x 2 · 4, 짝 자리 x 6 · 8). 매듭은 남쪽 끝 곁. 남쪽(z > -5)과 북쪽(z < -9)이 바닥.
fn bridges() -> Seam {
    let mut pits = Vec::new();
    for z in [-6.0, -8.0] {
        for k in -4..=4 {
            pits.push(vec3(k as f32 * 2.0, 0.0, z));
        }
    }
    let mut s = Seam::new(pits, 2.0);
    let spot = |x0: f32| {
        vec![
            vec3(x0, 0.0, -6.0),
            vec3(x0 + 2.0, 0.0, -6.0),
            vec3(x0, 0.0, -8.0),
            vec3(x0 + 2.0, 0.0, -8.0),
        ]
    };
    for (first, pair) in [(-4.0, -8.0), (2.0, 6.0)] {
        let (a, b) = (spot(first), spot(pair));
        s.add_bridge(
            (&a, vec3(first - 1.0, 0.0, -4.0)),
            (&b, vec3(pair - 1.0, 0.0, -4.0)),
        );
    }
    s
}

/// 다리 둘이 난 마당 — 방랑자는 먼 곳, 좀벌레는 없다.
fn yard() -> World {
    let mut w = World::new("test", 40.0);
    w.seam = bridges();
    w.sync_seam();
    w.unhurt = true;
    put(&mut w, vec3(20.0, 0.0, 20.0));
    w
}

fn put(w: &mut World, at: Vec3) {
    w.player.pos = at;
    w.player.prev = at;
}

/// `at`에 엎드렸다 깨어 쫓는 좀벌레 하나.
fn moth(w: &mut World, at: Vec3) -> usize {
    let m = w.spawn(Kind::Moth, at);
    let en = &mut w.enemies[m];
    en.lie_in_wait(0.0);
    en.state = EState::Chase;
    en.stand = 1.0;
    en.steady = true;
    m
}

/// 다리 `i`의 지금 자리의 가운데.
fn mid(w: &World, i: usize) -> Vec3 {
    let b = &w.seam.bridges[i];
    b.spots[b.at].mid
}

/// 몸이 다 올라선 누운 다리는 가늘어진다(갉은 것으로 친다) — 걸쳐만 있으면 아직 아니다. 가는 다리도 매듭은 그대로다.
#[test]
fn a_bridge_the_moth_crosses_grows_thin() {
    let mut w = yard();
    let m = moth(&mut w, vec3(0.0, 0.0, -1.0));
    w.enemies[m].state = EState::Recover { t: -1000.0 };
    w.step(&Actions::default(), &Tuning::default());
    assert!(w.seam.bridges.iter().all(|b| !b.thin), "still on the floor");
    // 다리 끝에 반만 걸쳤다.
    w.enemies[m].pos = mid(&w, 1) + vec3(0.0, 0.0, 1.8);
    w.step(&Actions::default(), &Tuning::default());
    assert!(!w.seam.bridges[1].thin, "half on is not across");
    w.enemies[m].pos = mid(&w, 1);
    w.step(&Actions::default(), &Tuning::default());
    assert!(w.seam.bridges[1].thin && !w.seam.bridges[0].thin);
    assert!(w.enemies[m].gnawed);
    let b = &w.seam.bridges[1];
    assert_eq!((b.state, b.spots[b.at].knot.wear), (BridgeState::Lying, 0));
}

/// 가는 다리 위에 방랑자가 서면 흔들리기 시작해(실이 삐걱이는 소리 — `RootTell`) `MOTH_THIN_SWAY`초 뒤 내려앉는다. 방랑자는
/// 가까운 끝으로 내려선다(다치지 않는다). 풀린 실은 짝 자리에 새 다리로 눕는다 — 새 다리는 가늘지 않다. 가늘지 않은 다리는
/// 밟아도 그대로다.
#[test]
fn a_thin_bridge_sways_under_the_wanderer_and_drops_her_unharmed_at_an_end() {
    let t = Tuning::default();
    let mut w = yard();
    w.unhurt = false;
    let hp = w.player.hp;
    let on = mid(&w, 0) + vec3(0.5, 0.0, 0.6);
    put(&mut w, on);
    for _ in 0..ticks(MOTH_THIN_SWAY * 2.0) {
        w.step(&Actions::default(), &t);
    }
    assert_eq!(
        w.seam.bridges[0].state,
        BridgeState::Lying,
        "a whole bridge"
    );
    w.seam.bridges[0].thin = true;
    let ev = w.step(&Actions::default(), &t);
    assert!(matches!(w.seam.bridges[0].state, BridgeState::Sway(_)));
    assert!((w.seam.bridges[0].sway - MOTH_THIN_SWAY).abs() < 1e-6);
    assert!(ev.iter().any(|e| matches!(e, Event::RootTell { .. })));
    let mut swayed = 1;
    while matches!(w.seam.bridges[0].state, BridgeState::Sway(_)) {
        w.step(&Actions::default(), &t);
        swayed += 1;
        assert!(swayed <= ticks(MOTH_THIN_SWAY) + 2, "it never dropped");
    }
    assert!(
        swayed + 1 >= ticks(MOTH_THIN_SWAY),
        "dropped after {swayed} ticks"
    );
    assert!(matches!(w.seam.bridges[0].state, BridgeState::Gather(_)));
    assert_eq!(w.player.hp, hp, "set down unharmed");
    let ends = w.seam.bridges[0].spots[0].ends;
    assert!(
        flat(w.player.pos, ends[1]) < 0.5,
        "at the near (south) end: {:?}",
        w.player.pos
    );
    for _ in 0..ticks(SEAM_GATHER) + 1 {
        w.step(&Actions::default(), &t);
    }
    let b = &w.seam.bridges[0];
    assert_eq!((b.at, b.state, b.thin), (1, BridgeState::Lying, false));
}

/// 2단계(체력 반 — 깨어난 좀벌레가 살아 있다): 가는 다리가 더 빨리 내려앉는다. 좀벌레가 쓰러졌으면 처음 빠르기.
#[test]
fn once_the_moth_is_roused_thin_bridges_drop_sooner() {
    let t = Tuning::default();
    let mut w = yard();
    let m = moth(&mut w, vec3(0.0, 0.0, 8.0));
    w.enemies[m].state = EState::Recover { t: -1000.0 };
    w.enemies[m].roused = true;
    w.seam.bridges[0].thin = true;
    let on = mid(&w, 0);
    put(&mut w, on);
    w.step(&Actions::default(), &t);
    assert!((w.seam.bridges[0].sway - MOTH_THIN_SWAY_ROUSED).abs() < 1e-6);
    assert!(MOTH_THIN_SWAY_ROUSED < MOTH_THIN_SWAY);
    for _ in 0..ticks(MOTH_THIN_SWAY_ROUSED) + 1 {
        w.step(&Actions::default(), &t);
    }
    assert!(matches!(w.seam.bridges[0].state, BridgeState::Gather(_)));
}

/// 쫓는 좀벌레는 먼저 가장 가까운 가늘지 않은 다리로 기어가 그 위를 지나고(가늘어진다), 친 뒤에는 다음 다리로 간다 — 이미 가는
/// 다리로는 가지 않는다.
#[test]
fn it_crawls_to_a_whole_bridge_then_after_an_attack_to_the_next() {
    let t = Tuning::default();
    let mut w = yard();
    let m = moth(&mut w, vec3(5.0, 0.0, -2.0));
    // 방랑자는 돌진 거리 안(남쪽 바닥) — 그래도 먼저 다리로 간다.
    put(&mut w, vec3(5.0, 0.0, 4.0));
    let mut n = 0;
    while !w.seam.bridges[1].thin {
        w.step(&Actions::default(), &t);
        n += 1;
        assert!(n < ticks(6.0), "it never reached the east bridge");
        assert!(
            w.seam.bridges[1].thin || !matches!(w.enemies[m].state, EState::Tele { .. }),
            "no attack before the gnaw"
        );
    }
    assert!(!w.seam.bridges[0].thin, "only the bridge it crossed");
    // 이제 친다 — 공격을 시작하면 다시 갉으러 간다(서쪽 다리 — 동쪽은 이미 가늘다).
    let mut attacked = false;
    let mut n = 0;
    while !w.seam.bridges[0].thin {
        w.step(&Actions::default(), &t);
        attacked |= matches!(w.enemies[m].state, EState::Tele { .. });
        n += 1;
        assert!(n < ticks(15.0), "it never went on to the west bridge");
    }
    assert!(attacked, "it struck between the two gnaws");
}

/// 다리가 없는 마당(시험 · 모의): 기어가지 않고 친다 — 돌진 거리 안이면 돌진(띠 — 받아친다), 셋째마다 실가루(원판 — 받지 못한다,
/// 예고 `MOTH_SPIT_TELE`), 돌진 거리 밖이면 실가루. 돌진 끝에 2단계면 한 번 더 잇는다.
#[test]
fn on_bare_ground_it_slides_and_spits() {
    let t = Tuning::default();
    let mut w = World::new("test", 40.0);
    w.unhurt = true;
    let m = moth(&mut w, Vec3::ZERO);
    let at = vec3(0.0, 0.0, 6.0);
    let mut seen: Vec<(Atk, TeleShape, bool, f32)> = Vec::new();
    let mut last = false;
    for _ in 0..ticks(20.0) {
        put(&mut w, at);
        w.step(&Actions::default(), &t);
        let en = &w.enemies[m];
        let tele = matches!(en.state, EState::Tele { .. });
        if tele && !last {
            seen.push((en.atk, en.tele_shape(), en.parryable(), en.tele_dur()));
        }
        last = tele;
        if seen.len() >= 3 {
            break;
        }
        // 제자리로 돌려 둔다(돌진이 방랑자 곁까지 밀고 오면 거리가 바뀐다).
        if matches!(w.enemies[m].state, EState::Recover { .. }) {
            w.enemies[m].pos = Vec3::ZERO;
            w.enemies[m].prev = Vec3::ZERO;
        }
    }
    assert_eq!(seen.len(), 3, "{seen:?}");
    for (atk, shape, parry, _) in &seen[..2] {
        assert_eq!(*atk, Atk::Charge);
        assert!(matches!(shape, TeleShape::Lane { .. }) && *parry);
    }
    let (atk, shape, parry, dur) = seen[2];
    assert_eq!(atk, Atk::Plant, "the third is a spit");
    assert!(matches!(shape, TeleShape::Disc { .. }) && !parry);
    assert!((dur - MOTH_SPIT_TELE).abs() < 1e-4);
    // 돌진 거리 밖이면 실가루.
    let mut w = World::new("test", 40.0);
    w.unhurt = true;
    let m = moth(&mut w, Vec3::ZERO);
    let far = vec3(0.0, 0.0, 12.0);
    for _ in 0..ticks(3.0) {
        put(&mut w, far);
        w.step(&Actions::default(), &t);
        if matches!(w.enemies[m].state, EState::Tele { .. }) {
            break;
        }
    }
    assert_eq!(w.enemies[m].atk, Atk::Plant);
}

/// 큰 몸(필드 보스): 내려앉는 다리에 끌려 내려가도 피해 반만 — 휘청이지 않는다(0388 4절 · 9절 2의 길 그대로).
#[test]
fn a_dropping_bridge_only_hurts_the_moth() {
    let t = Tuning::default();
    let mut w = yard();
    let m = moth(&mut w, Vec3::ZERO);
    w.enemies[m].pos = mid(&w, 0);
    w.enemies[m].state = EState::Recover { t: -1000.0 };
    assert!(w.enemies[m].field && w.enemies[m].boss);
    let hp = w.enemies[m].hp;
    w.seam.bridges[0].state = BridgeState::Sway(0.0);
    w.seam.bridges[0].sway = TICK_DT * 0.5;
    w.step(&Actions::default(), &t);
    assert!(matches!(w.seam.bridges[0].state, BridgeState::Gather(_)));
    let en = &w.enemies[m];
    assert_eq!(en.hp, hp - SEAM_DRAG / 2);
    assert!(!matches!(en.state, EState::Stagger { .. }));
    let ends = w.seam.bridges[0].spots[0].ends;
    assert!(ends.iter().any(|e| flat(*e, en.pos) < 1.0), "{:?}", en.pos);
}
