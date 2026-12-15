//! 모으는 것(0388 6절 — 빈 자리의 잡몹): `GATHER_WINDOW` 안에 쓰러진 것의 자리로 가서 `GATHER_TIME` 동안 실을 모아 체력
//! `GATHER_HP`로 되세운다(잔불은 다시 남기지 않는다). 맞으면 끊긴다. 한 자리는 한 번, 모으는 것 하나가 `GATHER_RAISES`번까지.
//! 되세울 것이 없으면 동료 뒤에 물러나 있고, 곁에 오면 약하게 할퀸다.
use super::*;
use crate::tuning::{GATHER_BLOW, GATHER_HP, GATHER_RAISES, GATHER_TIME, GATHER_WINDOW, TICK_DT};

fn ticks(secs: f32) -> usize {
    (secs / TICK_DT).ceil() as usize
}

fn flat(a: Vec3, b: Vec3) -> f32 {
    vec2(a.x - b.x, a.z - b.z).length()
}

/// 잔재 하나가 막 쓰러지고(잔불을 흩은 뒤), 모으는 것 하나가 그 곁에서 쫓는 중. 방랑자는 먼 곳.
fn fallen_and_gatherer() -> (World, usize, usize) {
    let t = Tuning::default();
    let mut w = World::new("test", 40.0);
    w.player.pos = vec3(0.0, 0.0, 30.0);
    w.player.prev = w.player.pos;
    let v = w.spawn(Kind::Husk, vec3(0.0, 0.0, -6.0));
    w.enemies[v].state = EState::Dead;
    w.enemies[v].hp = 0;
    w.step(&Actions::default(), &t);
    assert!(w.enemies[v].dropped && w.enemies[v].fell.is_some());
    let g = w.spawn(Kind::Gatherer, vec3(4.0, 0.0, -10.0));
    w.enemies[g].state = EState::Chase;
    (w, v, g)
}

/// 다 될 때까지 걸음(최대 `secs`초) — (모으기 시작한 틱, 일어선 틱, 그 사이의 사건).
fn run_until_raised(
    w: &mut World,
    t: &Tuning,
    v: usize,
    g: usize,
    secs: f32,
) -> (Option<usize>, Option<usize>, Vec<Event>) {
    let (mut start, mut up, mut all) = (None, None, Vec::new());
    for i in 0..ticks(secs) {
        all.extend(w.step(&Actions::default(), t));
        if start.is_none() && w.enemies[g].gather.is_some() {
            start = Some(i);
        }
        if w.enemies[v].alive() {
            up = Some(i);
            break;
        }
    }
    (start, up, all)
}

/// 갓 쓰러진 것의 자리로 가서 `GATHER_TIME` 동안 모으면 그것이 체력 반으로 일어선다 — 다시 쓰러져도 잔불을 남기지 않는다.
#[test]
fn it_raises_a_fresh_fall_at_half_health_and_without_embers() {
    let t = Tuning::default();
    let (mut w, v, g) = fallen_and_gatherer();
    let (start, up, ev) = run_until_raised(&mut w, &t, v, g, GATHER_WINDOW);
    let (start, up) = (start.expect("went to gather"), up.expect("raised"));
    let took = (up - start) as f32 * TICK_DT;
    assert!((took - GATHER_TIME).abs() < 0.1, "{took:.2}s");
    assert!(ev.iter().any(|e| matches!(e, Event::Regather { .. })));
    let en = &w.enemies[v];
    assert!(en.raised);
    assert_eq!(en.hp, ((en.max_hp as f32 * GATHER_HP).ceil() as i32).max(1));
    assert_eq!(w.enemies[g].gathered, 1);
    let drops = w.drops.len();
    w.enemies[v].hp = 0;
    w.enemies[v].state = EState::Dead;
    for _ in 0..3 {
        w.step(&Actions::default(), &t);
    }
    assert_eq!(w.drops.len(), drops, "no embers the second time");
    // 그 자리는 다시 모으지 않는다.
    for _ in 0..ticks(GATHER_TIME + 1.0) {
        w.step(&Actions::default(), &t);
    }
    assert!(!w.enemies[v].alive());
    assert_eq!(w.enemies[g].gathered, 1);
}

/// 모으는 동안 맞으면 실이 끊긴다 — 처음부터 다시 모은다.
#[test]
fn a_hit_breaks_the_gathering() {
    let t = Tuning::default();
    let (mut w, v, g) = fallen_and_gatherer();
    for _ in 0..ticks(4.0) {
        w.step(&Actions::default(), &t);
        if w.enemies[g].gather.is_some_and(|x| x.t > GATHER_TIME * 0.5) {
            break;
        }
    }
    assert!(w.enemies[g].gather.is_some_and(|x| x.t > GATHER_TIME * 0.5));
    w.enemies[g].struck();
    assert!(w.enemies[g].gather.is_none());
    w.step(&Actions::default(), &t);
    assert!(w.enemies[g].gather.is_none_or(|x| x.t < 0.1));
    assert!(!w.enemies[v].alive());
}

/// 오래된 주검(`GATHER_WINDOW` 밖) · 정예 · 문지기는 되세우지 않는다. 셀 수(`GATHER_RAISES`)를 다 쓴 모으는 것도 더 모으지 않는다.
#[test]
fn stale_falls_elites_bosses_and_a_spent_gatherer_stay_down() {
    let t = Tuning::default();
    let cases: [fn(&mut World, usize, usize); 4] = [
        |w, v, _| w.enemies[v].fell = Some(w.time - GATHER_WINDOW - 0.5),
        |w, v, _| w.enemies[v].elite = Some(crate::enemy::Affix::Hardened),
        |w, v, _| w.enemies[v].boss = true,
        |w, _, g| w.enemies[g].gathered = GATHER_RAISES,
    ];
    for (k, case) in cases.iter().enumerate() {
        let (mut w, v, g) = fallen_and_gatherer();
        case(&mut w, v, g);
        for _ in 0..ticks(GATHER_WINDOW) {
            w.step(&Actions::default(), &t);
            assert!(w.enemies[g].gather.is_none(), "case {k}");
        }
        assert!(!w.enemies[v].alive(), "case {k}");
    }
}

/// 되세울 것이 없으면 방랑자에게서 본 동료의 뒤에 물러나 있다(동료보다 늘 멀다).
#[test]
fn with_nothing_to_raise_it_keeps_behind_an_ally() {
    let t = Tuning::default();
    let mut w = World::new("test", 40.0);
    w.player.pos = vec3(0.0, 0.0, 6.0);
    w.player.prev = w.player.pos;
    let ally = w.spawn(Kind::Husk, vec3(0.0, 0.0, -4.0));
    let g = w.spawn(Kind::Gatherer, vec3(3.0, 0.0, -2.0));
    for i in [ally, g] {
        w.enemies[i].state = EState::Chase;
        w.enemies[i].hp = 100_000;
    }
    for k in 0..ticks(3.0) {
        w.step(&Actions::default(), &t);
        let p = w.player.pos;
        if k * 2 > ticks(1.0) * 3 {
            let (a, me) = (w.enemies[ally].pos, w.enemies[g].pos);
            assert!(flat(me, p) > flat(a, p) + 1.0, "{me:?} behind {a:?}");
        }
    }
}

/// 곁에 오면 할퀸다(부채꼴 — 받아친다), 한 대는 등급과 상관없이 약하다(`GATHER_BLOW`).
#[test]
fn up_close_it_scratches_for_a_small_blow() {
    let t = Tuning::default();
    let mut w = World::new("test", 40.0);
    let g = w.spawn(Kind::Gatherer, vec3(0.0, 0.0, -0.9));
    w.enemies[g].state = EState::Chase;
    w.enemies[g].set_tier(crate::tuning::TIER_HEAVY_HITS);
    assert_eq!(w.enemies[g].blow(), GATHER_BLOW);
    let mut scratched = false;
    for _ in 0..ticks(1.0) {
        w.step(&Actions::default(), &t);
        if matches!(w.enemies[g].state, EState::Tele { .. }) {
            scratched = w.enemies[g].atk == Atk::Slam;
            break;
        }
    }
    assert!(scratched, "{:?}", w.enemies[g].state);
}
