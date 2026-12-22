//! 포자 버섯(0346): 다가와 부풀다 터진다 — 몸은 사라지고 안개가 남는다. 안개는 다치게 하지 않고 락온만 가린다.
use super::*;
use crate::enemy::TeleShape;
use crate::tuning::{SPORE_CLOUD_TIME, SPORE_NEAR, TICK_DT};

fn ticks(secs: f32) -> usize {
    (secs / TICK_DT).ceil() as usize
}

fn lock() -> Actions {
    Actions {
        lock: true,
        ..Default::default()
    }
}

fn cloud_at(pos: Vec3) -> Cloud {
    Cloud {
        pos,
        r: 2.5,
        t: 0.0,
        haze: Haze::Spore,
    }
}

/// 걸어와 `SPORE_NEAR` 안에서 서서 부풀고, 예고가 끝나면 터진다: 몸이 사라지고(쓰러진 것이 아니다 — 잔불도 없다) 그 자리에 예고
/// 원판만 한 안개가 선다. 치지 않는다 — 방랑자는 다치지 않고, 휘두름의 사건도 없다.
#[test]
fn a_sporecap_walks_up_swells_and_bursts_into_a_haze_that_harms_nothing() {
    let t = Tuning::default();
    let mut w = World::new("test", 30.0);
    let i = w.spawn(Kind::Sporecap, vec3(0.0, 0.0, -4.0));
    let hp = w.player.hp;
    let (mut ev, mut biggest, mut stood_at) = (Vec::new(), 1.0f32, None);
    let mut disc = None;
    for _ in 0..ticks(12.0) {
        ev.extend(w.step(&Actions::default(), &t));
        let en = &w.enemies[i];
        if !en.alive() {
            break;
        }
        biggest = biggest.max(en.body_scale());
        if let Some((_, shape)) = en.telegraph() {
            stood_at.get_or_insert(en.pos);
            assert_eq!(stood_at, Some(en.pos), "it stands while it swells");
            disc = Some(shape);
        }
    }
    let en = &w.enemies[i];
    assert!(!en.alive() && en.popped, "burst and gone");
    let at = stood_at.expect("it swelled first");
    assert!(
        at.distance(w.player.pos) <= SPORE_NEAR + 0.1,
        "only up close"
    );
    assert!(biggest > 1.4, "it swelled as it filled: {biggest}");
    assert_eq!(w.clouds.len(), 1);
    assert_eq!(w.clouds[0].pos, at);
    // 예고 원판 = 안개의 자리.
    assert_eq!(disc, Some(TeleShape::Disc { r: w.clouds[0].r }));
    assert!(ev
        .iter()
        .any(|e| matches!(e, Event::SporeBurst { radius, .. } if *radius == w.clouds[0].r)));
    assert!(!ev.iter().any(|e| matches!(e, Event::EnemyStrike { .. })));
    assert_eq!(w.player.hp, hp, "the haze does no harm");
    assert!(w.fogged(w.player.pos), "it burst around the wanderer");
    // 터진 것은 쓰러뜨린 것이 아니다: 잔불도 없고, 스테이지가 세는 쓰러짐에도 없다.
    for _ in 0..ticks(1.0) {
        w.step(&Actions::default(), &t);
        assert!(w.fallen().is_empty());
    }
    assert!(w.drops.is_empty(), "nothing drops from a burst");
    assert_eq!(w.player.hp, hp);
    // 안개는 `SPORE_CLOUD_TIME` 뒤에 걷힌다.
    for _ in 0..ticks(SPORE_CLOUD_TIME) {
        w.step(&Actions::default(), &t);
    }
    assert!(w.clouds.is_empty() && !w.fogged(w.player.pos));
}

/// 부푸는 동안 쓰러뜨리면 안개가 없다 — 그리고 잔불을 떨군다(먼저 잡은 값).
#[test]
fn felling_it_while_it_swells_leaves_no_haze_and_drops_its_embers() {
    let t = Tuning::default();
    let mut w = World::new("test", 30.0);
    let i = w.spawn(Kind::Sporecap, vec3(0.0, 0.0, -3.0));
    for _ in 0..ticks(12.0) {
        w.step(&Actions::default(), &t);
        if w.enemies[i].swell() > 0.4 {
            break;
        }
    }
    assert!(w.enemies[i].swell() > 0.4, "caught mid-swell");
    w.enemies[i].hp = 0;
    w.enemies[i].state = EState::Dead;
    let mut ev = Vec::new();
    for _ in 0..ticks(2.0) {
        ev.extend(w.step(&Actions::default(), &t));
    }
    assert!(w.clouds.is_empty());
    assert!(!ev.iter().any(|e| matches!(e, Event::SporeBurst { .. })));
    assert!(!w.enemies[i].popped);
    // 떨군 잔불(곁이라 그 사이에 주운 것까지 — 바닥의 것 + 지갑).
    let value: u32 = w.drops.iter().map(|d| d.value).sum::<u32>() + w.embers();
    assert_eq!(value, crate::species::def(Kind::Sporecap).embers);
}

/// 안개에 든 적은 락온에 잡히지 않는다 — 잡고 있었으면 풀리고(곁의 안개 밖 적이 있으면 그리로), 다시 눌러도 안 잡히고, 대상
/// 바꾸기의 후보에도 없다. 안개가 걷히면 다시 잡힌다.
#[test]
fn a_foe_inside_the_haze_cannot_be_locked() {
    let t = Tuning::default();
    let mut w = World::new("test", 30.0);
    let h = w.spawn(Kind::Husk, vec3(0.0, 0.0, -6.0));
    idle(&mut w);
    w.step(&lock(), &t);
    assert_eq!(w.lock, Some(h));
    w.clouds.push(cloud_at(vec3(0.0, 0.0, -6.0)));
    let ev = w.step(&Actions::default(), &t);
    assert_eq!(w.lock, None, "the haze takes the lock");
    // 0368: 잃은 것이 아니라 놓은 것 — 카메라가 락온한 곳(쿼터뷰)으로 돌아가고 숄더뷰로 튀지 않는다.
    assert!(ev.contains(&Event::LockOff), "{ev:?}");
    assert!(!ev.contains(&Event::LockLost));
    w.step(&lock(), &t);
    assert_eq!(w.lock, None, "and it cannot be taken back");
    assert!(!w.lock_candidate());
    // 안개 밖의 적은 잡힌다 — 안개 속의 것은 바꿀 후보가 아니다.
    let o = w.spawn(Kind::Husk, vec3(7.0, 0.0, -3.0));
    idle(&mut w);
    w.step(&lock(), &t);
    assert_eq!(w.lock, Some(o));
    assert!(!w.can_switch_lock(), "the hazed one is not offered");
    // 걷히면 다시 후보다.
    w.clouds.clear();
    assert!(w.can_switch_lock());
    // 잡은 적이 안개에 들 때 곁(넘기는 거리 안)에 안개 밖의 적이 있으면 그리로 넘어간다.
    let n = w.spawn(Kind::Husk, vec3(7.0, 0.0, -6.5));
    idle(&mut w);
    w.clouds.push(cloud_at(vec3(7.0, 0.0, -1.5)));
    assert!(w.fogged(w.enemies[o].pos) && !w.fogged(w.enemies[n].pos));
    let ev = w.step(&Actions::default(), &t);
    assert_eq!(w.lock, Some(n), "handed to the one outside the haze");
    assert!(!ev.iter().any(|e| matches!(e, Event::LockLost)));
}

/// 방랑자가 안개 안이면 아무것도 못 잡는다 — 잡고 있던 것도 놓는다. 안개에서 걸어 나오면 다시 잡힌다.
#[test]
fn the_wanderer_inside_the_haze_can_lock_nothing() {
    let t = Tuning::default();
    let mut w = World::new("test", 30.0);
    let h = w.spawn(Kind::Husk, vec3(0.0, 0.0, -8.0));
    idle(&mut w);
    w.step(&lock(), &t);
    assert_eq!(w.lock, Some(h));
    w.clouds.push(cloud_at(w.player.pos));
    let ev = w.step(&Actions::default(), &t);
    assert_eq!(w.lock, None);
    assert!(ev.contains(&Event::LockOff), "{ev:?}");
    assert!(!ev.contains(&Event::LockLost));
    w.step(&lock(), &t);
    assert_eq!(w.lock, None);
    assert!(!w.lock_candidate());
    // 턱 위(안개의 키 밖)는 안개 밖이다.
    assert!(!w.fogged(w.player.pos + Vec3::Y * 2.0));
    w.clouds[0].pos = vec3(20.0, 0.0, 20.0);
    w.step(&lock(), &t);
    assert_eq!(w.lock, Some(h), "out of the haze it locks again");
}

/// 0371(설문 174-3 "소리 + 글"): 안개가 가려 아무도 못 잡은 누름은 `LockFogged`를 낸다 — 방랑자가 안개 안일 때도, 닿는 거리 안의
/// 적이 안개 안일 때도. 안개 밖에서 잡을 적이 없거나(멀다) 잡았으면 내지 않는다.
#[test]
fn a_lock_press_the_haze_swallows_says_so() {
    let t = Tuning::default();
    let fogged = |ev: &[Event]| ev.iter().any(|e| matches!(e, Event::LockFogged));
    let mut w = World::new("test", 30.0);
    // 잡을 적이 없다(아무도 없다) — 말이 없다.
    assert!(!fogged(&w.step(&lock(), &t)));
    let h = w.spawn(Kind::Husk, vec3(0.0, 0.0, -6.0));
    idle(&mut w);
    // 적이 안개 안.
    w.clouds.push(cloud_at(vec3(0.0, 0.0, -6.0)));
    let ev = w.step(&lock(), &t);
    assert_eq!(w.lock, None);
    assert!(fogged(&ev), "{ev:?}");
    // 방랑자가 안개 안(적은 밖).
    w.clouds[0].pos = w.player.pos;
    assert!(!w.fogged(w.enemies[h].pos));
    assert!(fogged(&w.step(&lock(), &t)));
    // 안개가 걷히면 잡히고, 말은 없다.
    w.clouds.clear();
    let ev = w.step(&lock(), &t);
    assert_eq!(w.lock, Some(h));
    assert!(!fogged(&ev));
    // 닿는 거리 밖의 안개 속 적은 까닭이 아니다 — 멀어서 못 잡은 것.
    w.step(&lock(), &t);
    assert_eq!(w.lock, None);
    let far = vec3(0.0, 0.0, -(w.lock_range + 6.0));
    w.enemies[h].pos = far;
    w.clouds.push(cloud_at(far));
    let ev = w.step(&lock(), &t);
    assert_eq!(w.lock, None);
    assert!(!fogged(&ev), "{ev:?}");
}

/// 터지는 것은 포자 버섯뿐이고, 그 예고는 받아칠 것이 아니다(원판 — 피하는 꼴).
#[test]
fn only_the_sporecap_bursts_and_its_swell_is_not_a_blow_to_parry() {
    for d in crate::species::ALL {
        let en = crate::enemy::Enemy::new(d.kind, Vec3::ZERO);
        assert_eq!(en.bursts(), d.kind == Kind::Sporecap, "{:?}", d.kind);
        if en.bursts() {
            assert!(!en.parryable());
            assert_eq!(en.swell(), 0.0, "not swelling until it stands");
            assert_eq!(en.body_scale(), 1.0);
        }
    }
}

/// 쉬기 · 다시 서기는 적을 다시 세우며 안개도 지운다 — `StageRun`이 남는 고리 · 웅덩이와 같은 자리에서.
#[test]
fn the_stage_clears_the_haze_with_the_other_enemy_leavings() {
    let src = include_str!("../../stage/mod.rs");
    assert_eq!(
        src.matches("w.lingers.clear();").count(),
        src.matches("w.clouds.clear();").count()
    );
}
