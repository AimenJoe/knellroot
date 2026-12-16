//! 실 먹는 좀벌레(0388 7절 · 9절 5 — 빈 자리의 필드 보스): 누운 다리 위를 지나면 그 다리가 가늘어지고, 가는 다리 위에 방랑자가
//! 서면 `MOTH_THIN_SWAY`초(깨어난 뒤 `MOTH_THIN_SWAY_ROUSED`) 흔들리다 내려앉는다 — 방랑자는 가까운 끝으로 내려선다(다치지 않는다).
//! 한 번 친 뒤로는 아직 가늘지 않은 다리로 기어간다. 수: 다리를 따라 미끄러지는 돌진(띠 — 받아친다) · 실가루 뿜기(원판 — 비킨다).
use super::*;
use crate::enemy::{Atk, TeleShape};
use crate::tuning::{
    MOTH_DROP_SHARE, MOTH_DROP_STAGGER, MOTH_SPIT_TELE, MOTH_THIN_BAND, MOTH_THIN_SWAY,
    MOTH_THIN_SWAY_ROUSED, SEAM_DRAG, SEAM_GATHER, TICK_DT,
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

/// 가는 다리의 걷는 폭은 그림의 폭(Stage 7 QA 5단계 ② — 띠는 짧은 쪽으로 `MOTH_THIN_BAND`배): 띠 위에 선 방랑자는 그대로 서
/// 있고(다리는 흔들리기 시작한다), 띠 밖 · 옛 폭 안(구덩이 위)에 선 방랑자는 가까운 끝으로 내려선다 — 다치지 않는다. 가늘지 않은
/// 다리는 옛 폭 그대로 받친다.
#[test]
fn a_thin_bridge_only_bears_the_wanderer_on_its_band() {
    let t = Tuning::default();
    let band = mid_half(0) * MOTH_THIN_BAND;
    // 띠 안(가장자리 곁) · 띠 밖(옛 폭 안).
    let inside = band - 0.1;
    let beyond = (band + mid_half(0)) * 0.5;
    assert!(beyond > band + 0.3 && beyond < mid_half(0) - 0.3);
    for (dx, falls) in [
        (inside, false),
        (-inside, false),
        (beyond, true),
        (-beyond, true),
    ] {
        let mut w = yard();
        w.unhurt = false;
        let hp = w.player.hp;
        w.seam.bridges[0].thin = true;
        let at = mid(&w, 0) + vec3(dx, 0.0, 0.4);
        put(&mut w, at);
        let ev = w.step(&Actions::default(), &t);
        assert!(
            matches!(w.seam.bridges[0].state, BridgeState::Sway(_)),
            "it sways either way ({dx})"
        );
        assert!(ev.iter().any(|e| matches!(e, Event::RootTell { .. })));
        assert_eq!(w.player.hp, hp, "never hurt ({dx})");
        let ends = w.seam.bridges[0].spots[0].ends;
        if falls {
            assert!(
                ends.iter().any(|e| flat(*e, w.player.pos) < 0.3),
                "off the band, she steps down at an end ({dx}): {:?}",
                w.player.pos
            );
        } else {
            assert!(
                flat(w.player.pos, at) < 0.05,
                "on the band, she stands ({dx}): {:?}",
                w.player.pos
            );
        }
    }
    // 띠의 가운데로는 건너간다 — 흔들리다 내려앉기 전에 북쪽 바닥에 닿는다(내려설 일 없이).
    let mut w = yard();
    w.seam.bridges[0].thin = true;
    w.view_yaw = Some(0.0);
    let x0 = mid(&w, 0).x;
    put(&mut w, vec3(x0, 0.0, -3.0));
    let north = Actions {
        move_dir: vec2(0.0, 1.0),
        ..Default::default()
    };
    let mut n = 0;
    while w.player.pos.z > -10.0 {
        let z = w.player.pos.z;
        w.step(&north, &t);
        assert!(
            w.player.pos.z <= z + 1e-4,
            "never set back: {:?}",
            w.player.pos
        );
        n += 1;
        assert!(n < ticks(3.0), "stuck at {:?}", w.player.pos);
    }
    assert!((w.player.pos.x - x0).abs() < 0.05);
    // 가늘지 않은 다리는 옛 폭 그대로 — 띠 밖이었던 자리에도 선다.
    let mut w = yard();
    let at = mid(&w, 0) + vec3(beyond, 0.0, 0.4);
    put(&mut w, at);
    w.step(&Actions::default(), &t);
    assert_eq!(w.seam.bridges[0].state, BridgeState::Lying);
    assert!(flat(w.player.pos, at) < 0.05, "{:?}", w.player.pos);
}

/// 마당의 다리 자리의 짧은 쪽 반폭(m).
fn mid_half(i: usize) -> f32 {
    let s = bridges();
    let h = s.bridges[i].spots[0].half;
    h.x.min(h.y)
}

/// 좀벌레를 다리로 떨구는 것이 갚음이다(Stage 7 QA 5단계 ③): 내려앉는 다리에 끌려 내려간 좀벌레는 최대 체력의 `MOTH_DROP_SHARE`를
/// 잃고 휘청인다(`MOTH_DROP_STAGGER`) — 다른 필드 보스 · 문지기의 반 피해(`SEAM_DRAG / 2`)와 다르다. 그래도 쓰러뜨리지는 않는다.
#[test]
fn a_bridge_dropping_under_the_moth_takes_a_big_bite_and_staggers_it() {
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
    let bite = (en.max_hp as f32 * MOTH_DROP_SHARE).round() as i32;
    assert_eq!(en.hp, hp - bite);
    assert!(bite > SEAM_DRAG * 5, "a real chunk: {bite}");
    assert!(
        matches!(en.state, EState::Stagger { dur, .. } if (dur - MOTH_DROP_STAGGER).abs() < 1e-6),
        "{:?}",
        en.state
    );
    let ends = w.seam.bridges[0].spots[0].ends;
    assert!(ends.iter().any(|e| flat(*e, en.pos) < 1.0), "{:?}", en.pos);
    // 거의 다 깎인 좀벌레도 다리로는 쓰러지지 않는다(체력 1).
    let mut w = yard();
    let m = moth(&mut w, Vec3::ZERO);
    w.enemies[m].pos = mid(&w, 0);
    w.enemies[m].state = EState::Recover { t: -1000.0 };
    w.enemies[m].hp = 10;
    w.seam.bridges[0].state = BridgeState::Sway(0.0);
    w.seam.bridges[0].sway = TICK_DT * 0.5;
    w.step(&Actions::default(), &t);
    assert_eq!(w.enemies[m].hp, 1);
}
