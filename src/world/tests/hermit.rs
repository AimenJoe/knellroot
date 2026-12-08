//! 집 진 집게(0349 — 떠난 마을의 필드 보스): 집 속에 숨은 동안은 어떤 타도 체력을 못 깎고 자세만 깎는다. 자세가 깨지면 집이 들려
//! 길게 휘청이고(큰 틈), 못 깨면 집째 돌아 둘레를 친다. 수 고르기 · 예고의 꼴은 `enemy::hermit_tests`.
use super::*;
use crate::tuning::{HERMIT_HIDE_POISE, HERMIT_PRIED, HERMIT_SPIN_R};

/// 방랑자(원점, 앞 = −z) 앞 `dist` m에 숨은 집게 하나 — 집게가 보는 쪽은 `facing`(0 = 방랑자 쪽).
fn hidden(dist: f32, facing: f32) -> (World, usize) {
    let mut w = World::new("test", 30.0);
    w.unhurt = true;
    w.player.facing = std::f32::consts::PI;
    let b = w.spawn(Kind::Hermit, vec3(0.0, 0.0, -dist));
    let en = &mut w.enemies[b];
    en.steady = true;
    en.facing = facing;
    en.hide_now();
    (w, b)
}

/// 숨은 동안: 앞에서 든 뒤에서 든 평타 · 다 모은 강타 · 탄이 체력을 못 깎고 자세만 깎는다(`HERMIT_HIDE_POISE`배). 타는 닿는다 —
/// 집이 울리고(`Deflect`), 방랑자는 튀지 않고, 다 모은 강타의 휘청도 집을 열지 못한다. 타입도 걸리지 않는다.
#[test]
fn while_the_hermit_hides_light_heavy_and_bolt_cut_no_health_only_posture() {
    let t = Tuning::default();
    // (잃은 체력, 자세 막대, 집이 울렸나, 보통 맞음 사건이 났나, 방랑자가 튀었나, 아직 숨어 있나).
    let melee = |facing: f32, heavy: bool| {
        let (mut w, b) = hidden(2.4, facing);
        let hp = w.enemies[b].hp;
        let mut ev = w.step(
            &Actions {
                attack: true,
                attack_held: heavy,
                ..Default::default()
            },
            &t,
        );
        let mut recoiled = false;
        let mut smashed = false;
        for _ in 0..150 {
            w.player.stamina = 100.0;
            let hold = Actions {
                attack_held: heavy
                    && !matches!(w.player.state, PState::Charging { t: e } if e > 0.9),
                ..Default::default()
            };
            let now = w.step(&hold, &t);
            recoiled |= matches!(w.player.state, PState::Recoil { .. });
            smashed |= now.iter().any(|e| matches!(e, Event::Smash { .. }));
            ev.extend(now);
            let rang = ev.iter().any(|e| matches!(e, Event::Deflect { .. }));
            if (heavy && smashed) || (!heavy && rang) {
                break;
            }
        }
        // 맞은 다음 틱까지(밖에서 건 휘청이 숨은 자리로 돌아온다).
        w.step(&Actions::default(), &t);
        let en = &w.enemies[b];
        (
            hp - en.hp,
            en.stance.poise,
            ev.iter().any(|e| matches!(e, Event::Deflect { .. })),
            ev.iter().any(|e| matches!(e, Event::Hit { .. })),
            recoiled,
            en.hidden() && matches!(en.state, EState::Tele { .. }),
        )
    };
    for facing in [0.0, std::f32::consts::PI] {
        let (lost, poise, rang, hit, recoiled, still) = melee(facing, false);
        assert_eq!(lost, 0, "a light blow cuts no health (facing {facing})");
        assert!(poise > 0.0, "it wears the posture");
        assert!(
            rang && !hit && !recoiled,
            "the house rings, the wanderer does not bounce"
        );
        assert!(still);
    }
    let (lost, poise, _, _, recoiled, still) = melee(0.0, true);
    assert_eq!(lost, 0, "nor does a full heavy");
    assert!(poise > melee(0.0, false).1, "a heavy wears more posture");
    assert!(!recoiled && still, "its stagger does not open the house");
    // 같은 평타가 숨지 않은 집게에게 주는 자세 피해의 `HERMIT_HIDE_POISE`배다.
    let plain = {
        let mut w = World::new("test", 30.0);
        w.unhurt = true;
        w.player.facing = std::f32::consts::PI;
        let b = w.spawn(Kind::Hermit, vec3(0.0, 0.0, -2.4));
        idle(&mut w);
        let hp = w.enemies[b].hp;
        w.step(
            &Actions {
                attack: true,
                ..Default::default()
            },
            &t,
        );
        for _ in 0..60 {
            w.step(&Actions::default(), &t);
            idle(&mut w);
            if w.enemies[b].hp < hp {
                break;
            }
        }
        assert!(w.enemies[b].hp < hp, "out of the house it bleeds");
        w.enemies[b].stance.poise
    };
    assert!((melee(0.0, false).1 - plain * HERMIT_HIDE_POISE).abs() < 1e-4);
    // 탄.
    let (mut w, b) = hidden(6.0, 0.0);
    w.set_weapon(weapons::Id::Crossbow);
    let hp = w.enemies[b].hp;
    let mut ev = w.step(
        &Actions {
            cast: true,
            ..Default::default()
        },
        &t,
    );
    for _ in 0..90 {
        ev.extend(w.step(&Actions::default(), &t));
        if w.enemies[b].stance.poise > 0.0 {
            break;
        }
    }
    let en = &w.enemies[b];
    assert_eq!(en.hp, hp, "a bolt cuts no health");
    assert!(en.stance.poise > 0.0 && en.hidden());
    assert!(ev.iter().any(|e| matches!(e, Event::Deflect { .. })));
    assert!(!ev.iter().any(|e| matches!(e, Event::Hit { .. })));
    // 타입도 안 걸린다.
    let (mut w, b) = hidden(2.4, 0.0);
    let mut ev = Vec::new();
    afflict(&mut w.enemies[b], (crate::status::Kind::Root, 5.0), &mut ev);
    assert!(w.enemies[b].ail.gauge.iter().all(|g| *g == 0.0));
}

/// 숨은 동안 평타를 이어 치면 자세가 깨진다 — 집이 들려 길게 휘청인다(`HERMIT_PRIED` — 보스의 보통 휘청보다 길다). 그동안은
/// 숨은 것이 아니다: 체력이 깎인다(자세가 깨진 동안의 덤까지). 깨기 전까지는 체력이 그대로다.
#[test]
fn breaking_the_hidden_hermits_posture_pries_the_house_open_for_a_long_stagger() {
    let t = Tuning::default();
    assert!(HERMIT_PRIED > t[P::PoiseBreakBoss] * 2.0);
    let (mut w, b) = hidden(2.4, 0.0);
    let hp = w.enemies[b].hp;
    let mut pried_at = None;
    let mut broke = false;
    for tick in 0..60 * 6 {
        w.player.stamina = 100.0;
        let ev = w.step(
            &Actions {
                attack: tick % 2 == 0,
                ..Default::default()
            },
            &t,
        );
        let en = &w.enemies[b];
        if pried_at.is_none() {
            if ev.iter().any(|e| matches!(e, Event::Break { .. })) {
                broke = true;
                pried_at = Some(tick);
                assert_eq!(en.hp, hp, "no health lost before the house lifts");
                assert!(
                    matches!(en.state, EState::Stagger { dur, .. } if dur == HERMIT_PRIED),
                    "{:?}",
                    en.state
                );
                assert!(!en.hidden() && en.stance.broken > 0.0 && en.exposed > 0.0);
            } else {
                assert_eq!(en.hp, hp, "hidden: health holds");
                assert!(en.hidden(), "still in the house at tick {tick}");
            }
        } else if en.hp < hp {
            break;
        }
    }
    assert!(broke, "mashing through the hide breaks it");
    assert!(w.enemies[b].hp < hp, "pried open, it bleeds");
    assert!(w.enemies[b].hide.is_none());
}

/// 숨기를 그냥 두면 집째 돈다: 둘레 `HERMIT_SPIN_R` 안이면 등 뒤에서도 한 눈금을 맞고, 받아칠 수 없다. 원판 밖으로 물러나면
/// 맞지 않는다.
#[test]
fn the_spin_after_an_unbroken_hide_hits_all_around_and_cannot_be_parried() {
    let t = Tuning::default();
    let spin = |at: Vec3, parry: bool| {
        let mut w = World::new("test", 30.0);
        let b = w.spawn(Kind::Hermit, vec3(0.0, 0.0, -3.0));
        w.player.pos = w.enemies[b].pos + at;
        w.player.prev = w.player.pos;
        // 집게 쪽을 본다(패링은 앞쪽만 받는다).
        w.player.facing = (-at.x).atan2_d(-at.z);
        let en = &mut w.enemies[b];
        en.steady = true;
        en.hide_now();
        let full = w.player.hp;
        let mut parried = false;
        for _ in 0..60 * 8 {
            let en = &w.enemies[b];
            // 집째 도는 예고가 다 찬 틱에 패링을 누른다.
            let press = parry
                && en.atk == Atk::Smash
                && matches!(en.state, EState::Tele { t: e } if en.tele_dur() - e <= 2.0 * TICK_DT);
            let ev = w.step(
                &Actions {
                    parry: press,
                    ..Default::default()
                },
                &t,
            );
            parried |= ev.iter().any(|e| matches!(e, Event::Parry { .. }));
            if matches!(w.enemies[b].state, EState::Recover { .. }) {
                break;
            }
        }
        assert!(matches!(w.enemies[b].state, EState::Recover { .. }));
        (full - w.player.hp, parried)
    };
    let near = HERMIT_SPIN_R - 0.4;
    assert_eq!(
        spin(vec3(0.0, 0.0, -near), false),
        (HP_UNIT, false),
        "behind"
    );
    assert_eq!(
        spin(vec3(near, 0.0, 0.0), false),
        (HP_UNIT, false),
        "beside"
    );
    assert_eq!(
        spin(vec3(0.0, 0.0, near), true),
        (HP_UNIT, false),
        "no parry"
    );
    let out = HERMIT_SPIN_R + crate::tuning::PLAYER_RADIUS + 0.4;
    assert_eq!(spin(vec3(0.0, 0.0, out), false), (0, false), "backed off");
}

/// 지붕 조각: 1단계는 하나, 2단계는 셋이 좁은 부채꼴(`HERMIT_SHARD_ARC`)로 — 앞에서 받아치면 되돌아가 집게를 깎는다
/// (종지기의 조각과 같은 길). 숨은 집게에는 되돌아온 조각도 튕긴다.
#[test]
fn the_hermit_throws_one_roof_piece_then_three_and_a_parried_one_cuts_it() {
    let t = Tuning::default();
    let throw = |roused: bool| {
        let mut w = World::new("test", 40.0);
        let b = w.spawn(Kind::Hermit, vec3(0.0, 0.0, -8.0));
        let en = &mut w.enemies[b];
        en.facing = 0.0;
        en.roused = roused;
        en.atk = Atk::Shards;
        en.state = EState::Swing { t: 0.0 };
        w.step(&Actions::default(), &t);
        w.shards.iter().map(|s| s.dir).collect::<Vec<_>>()
    };
    assert_eq!(throw(false).len(), 1);
    let fan = throw(true);
    assert_eq!(fan.len(), 3, "roused: three");
    // 양 끝 조각 사이의 각이 부채꼴 그대로(쓸기 각 140°가 아니다).
    let spread = fan[0].dot(fan[2]).clamp(-1.0, 1.0);
    let want = crate::tuning::HERMIT_SHARD_ARC.to_radians().cos_d();
    assert!((spread - want).abs() < 1e-3, "{spread} vs {want}");
    let shot = |w: &mut World, b: usize| {
        w.shards.push(Shard {
            pos: vec3(0.0, 1.1, -1.6),
            dir: vec3(0.0, 0.0, 1.0),
            went: 0.0,
            reflected: false,
            from: b,
        });
    };
    let mut w = World::new("test", 40.0);
    let b = w.spawn(Kind::Hermit, vec3(0.0, 0.0, -8.0));
    idle(&mut w);
    let hp = w.enemies[b].hp;
    shot(&mut w, b);
    w.player.state = PState::Parry { t: 0.0 };
    let mut parried = false;
    for _ in 0..90 {
        let ev = w.step(&Actions::default(), &t);
        parried |= ev.iter().any(|e| matches!(e, Event::Parry { .. }));
        idle(&mut w);
    }
    assert!(parried, "the parry turned it");
    assert_eq!(w.enemies[b].hp, hp - crate::tuning::SHARD_REFLECT_DAMAGE);
    // 숨은 집게: 되돌아온 조각이 닿아도 체력은 그대로.
    let (mut w, b) = hidden(8.0, 0.0);
    let hp = w.enemies[b].hp;
    shot(&mut w, b);
    w.player.state = PState::Parry { t: 0.0 };
    for _ in 0..90 {
        w.step(&Actions::default(), &t);
    }
    assert_eq!(w.enemies[b].hp, hp);
}
