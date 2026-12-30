//! 0214: 기술 판 넷째 줄 패시브 여섯과 다섯째 줄 맺음 셋의 동작.
use super::*;
use crate::progression::{cell, key, Cell, Key, Tree};

fn with(cells: &[Cell], k: Option<Key>) -> Tree {
    Tree {
        key: k,
        ..Tree::with(cells)
    }
}

/// 앞의 내려치는 잡몹을 한 번 패링한다(튕겼으면 참).
fn parry_once(w: &mut World, t: &Tuning) -> bool {
    let en = &mut w.enemies[0];
    en.state = EState::Tele { t: en.tele_dur() };
    en.landed = false;
    w.player.state = PState::Parry { t: 0.0 };
    for _ in 0..60 {
        if w.step(&Actions::default(), t)
            .iter()
            .any(|e| matches!(e, Event::Parry { .. }))
        {
            return true;
        }
    }
    false
}

/// 숨 고르기: 패링마다 기력 +20. 되찾는 생기: 패링 셋마다 체력 한 눈금(가득이면 그대로).
#[test]
fn second_wind_and_mend_pay_for_parries() {
    let t = Tuning::default();
    let mut w = mob_swinging_in_front(&t);
    w.tree = with(&[Cell::SecondWind, Cell::Mend], None);
    w.player.hp = w.player.max_hp - 3 * HP_UNIT;
    let hp0 = w.player.hp;
    w.player.stamina = 10.0;
    w.player.stamina_idle = 0.0;
    assert!(parry_once(&mut w, &t));
    assert!(
        w.player.stamina >= 10.0 + cell::SECOND_WIND - 0.01,
        "{}",
        w.player.stamina
    );
    assert_eq!(w.player.hp, hp0, "one parry is not yet a notch");
    assert!(parry_once(&mut w, &t));
    let mut ev = Vec::new();
    let en = &mut w.enemies[0];
    en.state = EState::Tele { t: en.tele_dur() };
    en.landed = false;
    w.player.state = PState::Parry { t: 0.0 };
    for _ in 0..60 {
        ev.extend(w.step(&Actions::default(), &t));
        if ev.iter().any(|e| matches!(e, Event::Parry { .. })) {
            break;
        }
    }
    assert_eq!(w.player.hp, hp0 + HP_UNIT, "the third parry mends a notch");
    assert!(ev.iter().any(|e| matches!(e, Event::Mend { .. })));
    // 칸이 없으면 아무 일도 없다.
    let mut plain = mob_swinging_in_front(&t);
    plain.player.hp = plain.player.max_hp - 3 * HP_UNIT;
    let hp1 = plain.player.hp;
    for _ in 0..3 {
        assert!(parry_once(&mut plain, &t));
    }
    assert_eq!(plain.player.hp, hp1);
}

/// 이어지는 숨: 박자 셋을 이은 뒤의 회피 하나는 기력을 쓰지 않는다 — 한 번뿐.
#[test]
fn held_breath_makes_one_dodge_free() {
    let t = Tuning::default();
    let mut w = World::new("test", 20.0);
    w.tree = with(&[Cell::HeldBreath], None);
    w.player.beat.free_dodge = true;
    let s0 = w.player.stamina;
    let dodge = Actions {
        dodge: true,
        move_dir: vec2(1.0, 0.0),
        ..Default::default()
    };
    w.step(&dodge, &t);
    assert!(matches!(w.player.state, PState::Dodge { .. }));
    assert!(
        (w.player.stamina - s0).abs() < 0.5,
        "free: {s0} → {}",
        w.player.stamina
    );
    assert!(!w.player.beat.free_dodge, "used up");
    for _ in 0..60 {
        w.step(&Actions::default(), &t);
    }
    let s1 = w.player.stamina;
    w.step(&dodge, &t);
    assert!(w.player.stamina < s1 - 1.0, "the next one costs again");
}

/// 다잡은 박: 박자 타가 맞으면 게이지가 반 번 더 찬다.
#[test]
fn gathering_beat_fills_the_gauge_more_on_beat_hits() {
    let t = Tuning::default();
    let gain = |cell: bool, beat: bool| {
        let mut w = World::new("test", 20.0);
        if cell {
            w.tree = with(&[Cell::GatheringBeat], None);
        }
        w.player.skill.ult_rank = 1;
        w.player.skill.gauge = 0.0;
        w.player.connected = 7;
        w.player.beat.swing_beat = beat;
        let mut ev = Vec::new();
        w.skill_books(&t, &mut ev);
        w.player.skill.gauge
    };
    let hit = t[P::SkillGaugeHit];
    assert!((gain(false, true) - hit).abs() < 1e-5);
    assert!((gain(true, false) - hit).abs() < 1e-5, "only beat hits");
    assert!((gain(true, true) - hit * (1.0 + cell::GATHERING_BEAT)).abs() < 1e-5);
}

/// 디딘 발: 스킬의 시동 동안 맞아도 끊기지 않는다(피해는 받는다). 칸이 없으면 끊긴다.
#[test]
fn planted_feet_keep_a_skill_going_through_a_hit() {
    let t = Tuning::default();
    let after_hit = |cell: bool| {
        let mut w = World::new("test", 20.0);
        if cell {
            w.tree = with(&[Cell::Planted], None);
        }
        w.step(
            &Actions {
                skill1: true,
                ..Default::default()
            },
            &t,
        );
        assert!(matches!(w.player.state, PState::Skill { .. }));
        let hp = w.player.hp;
        hit_by_swing(&mut w, &t);
        (w.player.state, w.player.hp < hp)
    };
    let (st, hurt) = after_hit(true);
    assert!(matches!(st, PState::Skill { .. }) && hurt, "{st:?}");
    let (st, hurt) = after_hit(false);
    assert!(!matches!(st, PState::Skill { .. }) && hurt, "{st:?}");
}

/// 엉킨 뿌리: 스킬에 맞은 잡몹은 한동안 느리게 걷는다 — 보스는 아니다.
#[test]
fn snaring_roots_slow_what_a_skill_hits_but_not_a_boss() {
    let t = Tuning::default();
    let mut w = World::new("test", 20.0);
    w.tree = with(&[Cell::Snare], None);
    w.player.facing = std::f32::consts::PI;
    mob_with(&mut w, vec3(0.0, 0.0, -1.5), 990);
    w.spawn_boss(vec3(1.5, 0.0, 0.0));
    idle(&mut w);
    w.step(
        &Actions {
            skill1: true,
            ..Default::default()
        },
        &t,
    );
    for _ in 0..40 {
        w.step(&Actions::default(), &t);
        idle(&mut w);
    }
    assert!(w.enemies[0].marks.snare > 0.0, "the mob is snared");
    assert!((w.enemies[0].marks.slow - cell::SNARE_SLOW).abs() < 1e-5);
    assert_eq!(w.enemies[1].marks.snare, 0.0, "a boss is not");
    for _ in 0..(cell::SNARE_SECS / TICK_DT) as usize + 2 {
        w.step(&Actions::default(), &t);
        idle(&mut w);
    }
    assert_eq!(w.enemies[0].marks.slow, 1.0, "it wears off");
}

/// 박자의 사람: 박자 밖의 평타는 ×0.75 — 맺음이 없으면 그대로.
#[test]
fn one_who_keeps_time_weakens_off_beat_swings() {
    let t = Tuning::default();
    let first_hit = |k: Option<Key>| {
        let mut w = World::new("test", 20.0);
        w.tree = with(&[], k);
        w.player.facing = std::f32::consts::PI;
        let i = mob_with(&mut w, vec3(0.0, 0.0, -1.2), 990);
        idle(&mut w);
        press(
            &t,
            &mut w,
            Actions {
                attack: true,
                ..Default::default()
            },
            40,
        );
        990 - w.enemies[i].hp
    };
    let plain = first_hit(None);
    let keyed = first_hit(Some(Key::Measure));
    assert!(plain > 0);
    assert_eq!(
        keyed,
        (plain as f32 * key::MEASURE_OFF).round() as i32,
        "an off-beat first swing"
    );
    // 다른 맺음은 평타를 건드리지 않는다.
    assert_eq!(first_hit(Some(Key::Edge)), plain);
}

/// 벼린 손: 패링 창이 ×0.75로 좁아지고, 패링이 자세 막대를 25% 더 채운다(받아내기와 함께면 두 배).
#[test]
fn honed_hand_narrows_the_window_and_breaks_more_posture() {
    let t = Tuning::default();
    let mut w = World::new("test", 20.0);
    let open = w.tuned(&t)[P::ParryWindow];
    w.tree = with(&[], Some(Key::Edge));
    assert!((w.tuned(&t)[P::ParryWindow] - open * key::EDGE_WINDOW).abs() < 1e-5);
    let poise = |cells: &[Cell], k: Option<Key>| {
        let mut w = mob_swinging_in_front(&t);
        w.tree = with(cells, k);
        assert!(parry_once(&mut w, &t));
        w.enemies[0].stance.poise / poise_max(&w.enemies[0], &t)
    };
    assert_eq!(poise(&[], None), 0.0);
    assert!((poise(&[], Some(Key::Edge)) - cell::CATCH_POISE).abs() < 1e-3);
    assert!((poise(&[Cell::Catch], Some(Key::Edge)) - 2.0 * cell::CATCH_POISE).abs() < 1e-3);
}

/// 뿌리내린 몸: 서 있으면 덜 다치고 밀리지 않는다 — 움직이는 중이면 그대로. 회피는 ×0.65.
#[test]
fn a_rooted_body_takes_less_when_standing_and_dodges_short() {
    let t = Tuning::default();
    let hurt = |still: f32| {
        let mut w = World::new("test", 20.0);
        w.tree = with(&[], Some(Key::Rooted));
        w.player.hurt.still = still;
        let hp = w.player.hp;
        hit_by_swing(&mut w, &t);
        (hp - w.player.hp, w.player.vel.length())
    };
    let (rooted, knock) = hurt(1.0);
    assert_eq!(
        rooted,
        (crate::tuning::MOB_BLOW as f32 * key::ROOTED_TAKEN).round() as i32
    );
    assert!(knock < 1e-3, "not pushed");
    let (moving, knock) = hurt(0.0);
    assert_eq!(moving, crate::tuning::MOB_BLOW);
    assert!(knock > 0.1);
    let mut w = World::new("test", 20.0);
    let far = w.tuned(&t)[P::DodgeDist];
    w.tree = with(&[], Some(Key::Rooted));
    assert!((w.tuned(&t)[P::DodgeDist] - far * key::ROOTED_DODGE).abs() < 1e-5);
    // 서 있는 시간은 쌓이고, 걸으면 처음부터.
    for _ in 0..30 {
        w.step(&Actions::default(), &t);
    }
    assert!(w.player.hurt.still >= key::ROOTED_STILL);
    for _ in 0..10 {
        w.step(&up(), &t);
    }
    assert!(w.player.hurt.still < key::ROOTED_STILL);
}

/// 바라보는 쪽(-z)으로 그 상태의 휘두름을 한 번 판정한다.
fn strike_once(w: &mut World, t: &Tuning, state: PState) {
    w.player.facing = std::f32::consts::PI;
    w.player.state = state;
    let mut ev = Vec::new();
    w.apply_strike(t, &mut ev);
}

/// 활성 구간에 막 든 강타(스윙 `swing`).
fn heavy_at_active(t: &Tuning, w: &World, swing: u32) -> PState {
    let (s0, _, _) = heavy_times(t, w.player.weapon.def());
    PState::Heavy {
        t: s0 + 1e-4,
        swing,
        dir: vec3(0.0, 0.0, -1.0),
        full: true,
        perfect: false,
    }
}

/// 0405 겹치는 박: 박자에 맞춘 평타가 맞으면 조금 뒤 같은 자리를 한 번 더 친다(그 타의 반, 휘두르기 하나에 한 번) — 박자 밖의 평타 · 빗나간
/// 타 · 강타는 아니다. 드러난 적의 치명타는 먹지 않는다.
#[test]
fn a_beat_hit_strikes_the_same_spot_again() {
    let t = Tuning::default();
    let run = |open: bool, beat: bool, near: bool| {
        let mut w = World::new("test", 20.0);
        if open {
            w.tree = with(&[Cell::DoubledBeat], None);
        }
        let i = mob_with(&mut w, vec3(0.0, 0.0, if near { -1.2 } else { -9.0 }), 990);
        idle(&mut w);
        w.player.facing = std::f32::consts::PI;
        w.player.state = PState::Attack {
            t: 0.0,
            swing: 5,
            dir: vec3(0.0, 0.0, -1.0),
            hit: 0,
        };
        w.player.beat.swing_beat = beat;
        w.player.swings = 5;
        let (mut hp, mut blows, mut echoes) = (990, Vec::new(), 0);
        for n in 0..40 {
            if n == 6 {
                w.enemies[i].exposed = 1.0;
            }
            let ev = w.step(&Actions::default(), &t);
            echoes += ev
                .iter()
                .filter(|e| matches!(e, Event::BeatEcho { .. }))
                .count();
            if w.enemies[i].hp < hp {
                blows.push(hp - w.enemies[i].hp);
                hp = w.enemies[i].hp;
            }
        }
        (blows, echoes, w.enemies[i].exposed > 0.0)
    };
    let (blows, echoes, exposed) = run(true, true, true);
    assert_eq!((blows.len(), echoes), (2, 1), "{blows:?}");
    assert_eq!(
        blows[1],
        (blows[0] as f32 * cell::ECHO_SHARE).round() as i32
    );
    assert!(
        exposed,
        "the echo leaves the opening for the next real blow"
    );
    assert_eq!(run(true, false, true).0.len(), 1, "off the beat");
    assert_eq!(run(false, true, true).0, blows[..1], "without the cell");
    assert_eq!(run(true, true, false).1, 0, "a miss echoes nothing");
}

/// 0405 겹치는 박은 사격 무기의 박자 사격도 싣는다(쇠뇌 — 볼트를 아끼는 그 사격). 박자 밖 · 근접 무기의 RB는 아니다.
#[test]
fn a_shot_on_the_beat_echoes_too() {
    let t = Tuning::default();
    let run = |weapon: crate::weapons::Id, beat: bool| {
        let mut w = World::new("test", 20.0);
        w.set_weapon(weapon);
        w.tree = with(&[Cell::DoubledBeat], None);
        mob_with(&mut w, vec3(0.0, 0.0, -4.0), 990);
        idle(&mut w);
        w.player.facing = std::f32::consts::PI;
        w.player.ranged.mana = 3.0;
        w.player.beat.swing_beat = beat;
        w.notes.cast_fire = Some((vec3(0.0, 0.0, -1.0), 0));
        let mut echoes = 0;
        let mut hits = 0;
        for _ in 0..60 {
            for e in w.step(&Actions::default(), &t) {
                echoes += matches!(e, Event::BeatEcho { .. }) as u32;
                hits += matches!(e, Event::Hit { .. }) as u32;
            }
        }
        assert!(hits > 0, "the shot lands");
        echoes
    };
    use crate::weapons::Id;
    assert_eq!(run(Id::Crossbow, true), 1);
    assert_eq!(run(Id::Crossbow, false), 0, "off the beat");
    assert_eq!(run(Id::Sword, true), 0, "a melee weapon's RB is no beat");
}

/// 0405 휘도는 반격: 패링 반격이 등 뒤의 적까지 친다, 피해 ×1.5 — 모아 뗀 강타는 앞만, 그대로.
#[test]
fn a_wheeling_riposte_strikes_all_around() {
    let t = Tuning::default();
    let dealt = |open: bool, riposte: bool| {
        let mut w = World::new("test", 20.0);
        if open {
            w.tree = with(&[Cell::WheelingRiposte], None);
        }
        let front = mob_with(&mut w, vec3(0.0, 0.0, -1.2), 990);
        let back = mob_with(&mut w, vec3(0.0, 0.0, 1.2), 990);
        idle(&mut w);
        w.player.parry.riposte_swing = if riposte { 5 } else { 0 };
        let st = heavy_at_active(&t, &w, 5);
        strike_once(&mut w, &t, st);
        (990 - w.enemies[front].hp, 990 - w.enemies[back].hp)
    };
    let (plain, behind) = dealt(false, true);
    assert!(plain > 0 && behind == 0, "a plain riposte strikes ahead");
    let hard = (plain as f32 * cell::WHEEL_DAMAGE).round() as i32;
    assert_eq!(dealt(true, true), (hard, hard));
    assert_eq!(dealt(true, false), dealt(false, false), "only the riposte");
}

/// 0405 비운 자리의 피해는 결정 문서의 수 그대로다: 힘 5 · 6 · 7단에서 20 · 25 · 35 — 그 단의 검 평타 한 대와 같다(#179 QA: 바탕이
/// 20이라 30 · 38 · 53이 나왔다).
#[test]
fn the_vacant_burst_hits_as_hard_as_one_sword_swing() {
    let t = Tuning::default();
    let sword = crate::weapons::Id::Sword.def().hit(0).unwrap().damage;
    let dealt = [5u8, 6, 7].map(|might| {
        let level = crate::progression::Level {
            might,
            ..Default::default()
        };
        let mut w = World::new("test", 20.0);
        w.tree = with(&[Cell::VacantStep], None);
        w.stats = crate::stats::Stats::compute(&[level.mods()]);
        let from = w.player.pos;
        w.step(
            &Actions {
                dodge: true,
                move_dir: vec2(1.0, 0.0),
                ..Default::default()
            },
            &t,
        );
        hit_by_swing(&mut w, &t);
        mob_with(&mut w, from + vec3(0.0, 0.0, 1.8), 990);
        idle(&mut w);
        let near = w.enemies.len() - 1;
        let hp = w.enemies[near].hp;
        for _ in 0..60 {
            w.step(&Actions::default(), &t);
        }
        assert_eq!(
            hp - w.enemies[near].hp,
            w.stats.hit(sword + w.stats.light_dmg)
        );
        hp - w.enemies[near].hp
    });
    assert_eq!(dealt, [20, 25, 35]);
}

/// 0405 비운 자리: 적의 타를 회피로 흘리면 서 있던 자리가 조금 뒤 한 번 터져 둘레의 적이 다친다. 흘린 타가 없으면 · 칸이 없으면 아무 일도
/// 없고, 맞으면(회피 중이 아니면) 자리를 남기지 않는다.
#[test]
fn dodging_through_a_blow_bursts_the_spot_you_left() {
    let t = Tuning::default();
    let run = |open: bool, blow: bool, dodging: bool| {
        let mut w = World::new("test", 20.0);
        if open {
            w.tree = with(&[Cell::VacantStep], None);
        }
        if dodging {
            w.step(
                &Actions {
                    dodge: true,
                    move_dir: vec2(1.0, 0.0),
                    ..Default::default()
                },
                &t,
            );
            assert!(matches!(w.player.state, PState::Dodge { .. }));
        }
        let hp = w.player.hp;
        if blow {
            hit_by_swing(&mut w, &t);
        }
        let from = w.player.pos;
        // 비운 자리 곁에 선 다른 적.
        mob_with(&mut w, from + vec3(0.0, 0.0, 1.8), 990);
        idle(&mut w);
        let hurt = w.player.hp < hp;
        let (mut bursts, mut hp1) = (Vec::new(), Vec::new());
        hp1.extend(w.enemies.iter().map(|e| e.hp));
        for _ in 0..60 {
            for e in w.step(&Actions::default(), &t) {
                if let Event::VacantBurst { at, .. } = e {
                    bursts.push((at - from).length());
                }
            }
        }
        let dealt = w.enemies.iter().zip(&hp1).any(|(e, h)| e.hp < *h);
        (bursts, dealt, hurt)
    };
    let (bursts, dealt, hurt) = run(true, true, true);
    assert_eq!(bursts.len(), 1, "one burst per dodge");
    assert!(
        bursts[0] < 0.6 && dealt && !hurt,
        "{bursts:?} {dealt} {hurt}"
    );
    assert!(run(false, true, true).0.is_empty(), "without the cell");
    assert!(run(true, false, true).0.is_empty(), "nothing to dodge");
    let (bursts, _, hurt) = run(true, true, false);
    assert!(bursts.is_empty() && hurt, "a blow taken leaves nothing");
}
