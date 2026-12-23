//! 맞음: 맞은 순간의 멈춤(0143), 경직과 경직 이음(0099), 체력·피해 눈금 10(0158 N0 — 옛 대 수와 맞춰 본다).
use super::*;

// ── 눈금 옮기기(0158 N0) ─────────────────────────────────────────────────────────────────────────────

/// 옮기기 전의 수(작은 정수 — 고치지 않는다): 방랑자 체력, 한 대(등급 3부터 둘), 치명타 덤, 깨진 동안의 배율.
const OLD_PLAYER_HP: i32 = 5;
const OLD_BLOW: i32 = 1;
const OLD_BLOW_HEAVY_TIER: i32 = 2;
const OLD_CRIT: i32 = 2;
const OLD_BREAK_X: f32 = 1.5;

/// 0158 N0 판정 기준: 어느 종에게 맞아도(등급 1~3, 받는 피해 + 장신구까지) 몇 대에 쓰러지는가가 옮기기 전과 같다.
/// 종마다 실제로 한 대 맞아 잃은 체력을 재고, 옛 수(체력 5 · 한 대 1 · 등급 3부터 2 · 가벼운 발 +1)와 대 수를 견준다.
/// 0289 1부터 보통 잡몹의 한 대는 `MOB_BLOW`(한 눈금의 일곱 할)라 옛 대 수는 보스에게만 맞는다 — 잡몹은 더 많이 맞아야 쓰러진다.
#[test]
fn hits_to_die_to_every_species_are_what_they_were_before_the_scale_move() {
    use crate::charms::{def, Id};
    use crate::stats::Stats;
    let t = Tuning::default();
    let mut cases = 0;
    // 치지 않는 것은 뺀다: 이끼먹이(0185 — 휘두르는 틱에 넣어도 치지 않는다, 아래) · 뿌리 들쥐(0386 — 줄 위를 오갈 뿐,
    // `world/tests/root_rat.rs`) · 실 거미(0388 — 실 위를 오갈 뿐, `world/tests/thread_spider.rs`) · 포자 버섯(0346 — 터질 뿐이다,
    // `world/tests/spore.rs`) · 놓지 못한 실(0392 5절 — 뿌리는 휘두르지 않는다, 마디의 가닥이 붙잡는다: `world/tests/hold.rs`).
    let hitters = || {
        use crate::species::Behavior;
        crate::species::ALL.iter().filter(|d| {
            !matches!(
                d.behavior,
                Behavior::Grazer
                    | Behavior::Scurry
                    | Behavior::Climb
                    | Behavior::Burster
                    | Behavior::Holdfast
            )
        })
    };
    for d in hitters() {
        for tier in [1u8, 2, crate::tuning::TIER_HEAVY_HITS] {
            for feet in [false, true] {
                let mut w = World::new("test", 30.0);
                if feet {
                    w.apply_stats(Stats::compute(&[def(Id::Feet).mods]), true);
                }
                let full = w.player.hp;
                assert_eq!(full, OLD_PLAYER_HP * HP_UNIT);
                let i = w.spawn(d.kind, w.player.pos + vec3(0.0, 0.0, -1.0));
                w.enemies[i].set_tier(tier);
                w.enemies[i].facing = 0.0; // +z = 플레이어 쪽
                                           // 꼬투리는 휘두르지 않고 심는다 — 심어 둔 원판이 발밑에서 터지는 틱.
                if d.behavior == crate::species::Behavior::Planter {
                    w.enemies[i].atk = Atk::Plant;
                    w.enemies[i].plant_at = Some(w.player.pos);
                }
                // 이끼 덮인 문지기의 둘레 수는 포자 뿜기(0382 — 치지 않는다) — 앞을 쓰는 수로 잰다.
                if d.behavior == crate::species::Behavior::Mossward {
                    w.enemies[i].atk = Atk::Slam;
                }
                w.enemies[i].state = EState::Swing { t: 0.0 };
                let ev = w.step(&Actions::default(), &t);
                let tag = format!("{:?} tier {tier} feet {feet}", d.kind);
                assert!(ev.contains(&Event::PlayerHurt), "{tag}: the blow lands");
                let lost = full - w.player.hp;
                // 보스는 등급을 받지 않는다(늘 한 대 = 한 칸).
                let old = if !d.boss && tier >= crate::tuning::TIER_HEAVY_HITS {
                    OLD_BLOW_HEAVY_TIER
                } else {
                    OLD_BLOW
                } + feet as i32;
                assert_eq!(
                    w.player.hurt.blow, lost,
                    "{tag}: the HUD reads the same loss"
                );
                if d.boss {
                    assert_eq!(lost, old * HP_UNIT, "{tag}");
                    assert_eq!(
                        (full + lost - 1) / lost,
                        (OLD_PLAYER_HP + old - 1) / old,
                        "{tag}: hits to die"
                    );
                } else {
                    // 잡몹(0289 1): 한 대 = `MOB_BLOW`(높은 등급은 두 배) + 장신구 — 옛 대 수보다 늘 많이 맞아야 쓰러진다.
                    let heavy = if tier >= crate::tuning::TIER_HEAVY_HITS {
                        2
                    } else {
                        1
                    };
                    // 뿌리 손(0386)의 잡기는 등급과 상관없이 작은 한 대(`HAND_BLOW` — 붙들려 못 움직이는 것이 몫이다).
                    // 모으는 것(0388 6절)의 할퀴기도 등급과 상관없이 보통 잡몹 한 대(`GATHER_BLOW`).
                    let blow = if d.behavior == crate::species::Behavior::Hand {
                        crate::tuning::HAND_BLOW
                    } else if d.behavior == crate::species::Behavior::Gather {
                        crate::tuning::GATHER_BLOW
                    } else {
                        crate::tuning::MOB_BLOW * heavy
                    };
                    let mob = blow + feet as i32 * HP_UNIT;
                    assert_eq!(lost, mob, "{tag}");
                    // 받는 피해를 더하는 장신구를 차면 같을 수 있다(가벼운 발 — 한 눈금을 더한다).
                    let (now, then) = ((full + lost - 1) / lost, (OLD_PLAYER_HP + old - 1) / old);
                    assert!(
                        now > then || (feet && now == then),
                        "{tag}: a mob takes more hits to fell than before ({now} vs {then})"
                    );
                }
                cases += 1;
            }
        }
    }
    assert_eq!(cases, hitters().count() * 6);
    // 이끼먹이는 곁에 서도 치지 않는다 — 쫓지도 않고 달아난다.
    let mut w = World::new("test", 30.0);
    let full = w.player.hp;
    let i = w.spawn(
        crate::species::Kind::Mossgrazer,
        w.player.pos + vec3(0.0, 0.0, -1.0),
    );
    w.enemies[i].home = Some((w.enemies[i].pos, 0.0));
    w.enemies[i].state = EState::Idle;
    let start = w.enemies[i].pos.distance(w.player.pos);
    for _ in 0..60 {
        let ev = w.step(&Actions::default(), &t);
        assert!(!ev.contains(&Event::PlayerHurt));
    }
    assert_eq!(w.player.hp, full);
    assert!(
        w.enemies[i].pos.distance(w.player.pos) > start + 1.0,
        "it ran"
    );
    assert!(!w.enemies[i].lockable(), "never a lock-on target");
    // 등잔 한 모금·생명 한 단도 옛 칸 수 그대로: 한 모금 = 두 대 몫, 생명 한 단 = 한 대 몫.
    assert_eq!(t[P::FlaskHeal] as i32, 2 * OLD_BLOW * HP_UNIT);
    let life = crate::progression::Level {
        life: 1,
        ..Default::default()
    };
    assert_eq!(
        Stats::compute(&[life.mods()]).max_hp,
        (OLD_PLAYER_HP + 1) * HP_UNIT
    );
}

/// 0158 N0: 방랑자가 주는 피해의 셈(`hurt_by` — 치명타 덤 · 열린 틈 덤 · 깨진 동안 ×1.5 올림)은 옛 작은 정수로 센 결과의
/// 꼭 열 배다. 옛 피해 1~9 × 치명타 × 깨짐 × 열린 틈 덤 0·1을 다 돈다(올림이 걸리는 홀수도).
#[test]
fn every_damage_formula_gives_ten_times_what_the_old_small_numbers_gave() {
    let t = Tuning::default();
    assert_eq!(t[P::ParryCrit] as i32, OLD_CRIT * HP_UNIT);
    assert_eq!(t[P::PoiseBreakDamage], OLD_BREAK_X);
    let mut w = World::new("test", 30.0);
    let i = mob_with(&mut w, vec3(0.0, 0.0, -3.0), 990);
    for base in 1..=9 {
        for crit in [false, true] {
            for broken in [false, true] {
                for opened in [0, 1] {
                    let open = crit || broken;
                    let d = base + if crit { OLD_CRIT } else { 0 } + if open { opened } else { 0 };
                    let old = if broken {
                        (d as f32 * OLD_BREAK_X).ceil() as i32
                    } else {
                        d
                    };
                    w.enemies[i].stance.broken = if broken { 1.0 } else { 0.0 };
                    let new = hurt_by(
                        &w.enemies[i],
                        base * HP_UNIT,
                        crit,
                        opened * HP_UNIT,
                        Knack::NONE,
                        &t,
                    );
                    assert_eq!(
                        new,
                        old * HP_UNIT,
                        "base {base} crit {crit} broken {broken} opened {opened}"
                    );
                }
            }
        }
    }
    // 자세 막대는 옮기지 않았다: 체력 ×10이어도 옛 칸 수로 센다(잔재 = 옛 세 칸).
    let mut w = World::new("test", 30.0);
    let h = w.spawn(Kind::Husk, vec3(0.0, 0.0, -3.0));
    assert_eq!(
        poise_max(&w.enemies[h], &t),
        t[P::PoiseBase] + 3.0 * t[P::PoisePerHp]
    );
}

/// 0143 "맞았는지 잘 모르겠음": 맞은 틱에 세계가 멈춘다 — 때릴 때(`HIT_HITSTOP`)보다 길게, HUD가 읽는 "맞은 뒤 지난 시간"은
/// 멈춘 동안 0에 머문다(붉은 테·흰 몸이 멈춘 화면과 함께 남는다). 경직 중 또 맞으면 멈춤도 반(떼 속에서 화면이 얼어붙지 않게).
#[test]
fn being_hit_freezes_the_world_longer_than_landing_a_hit_and_less_when_chained() {
    let t = Tuning::default();
    let mut w = World::new("test", 30.0);
    let hp = w.player.hp;
    hit_by_swing(&mut w, &t);
    let first = w.hitstop;
    assert!(first > t[P::Hitstop] * HIT_HITSTOP, "{first}");
    assert!(
        (0.1..=0.2).contains(&first),
        "six to twelve frames: {first}"
    );
    assert_eq!(
        (w.player.hurt.since, w.player.hurt.blow),
        (0.0, hp - w.player.hp)
    );
    // 멈춘 동안: 시계가 가지 않는다 — 맞은 뒤 지난 시간도 0.
    w.step(&Actions::default(), &t);
    assert!(w.hitstop > 0.0 && w.player.hurt.since == 0.0);
    while w.hitstop > 0.0 {
        w.step(&Actions::default(), &t);
    }
    // 풀리면 흐른다.
    for _ in 0..3 {
        w.step(&Actions::default(), &t);
    }
    assert!(w.player.hurt.since > 0.0);
    // 무적이 끝나고 아직 경직 중일 때 또 맞는다 → 멈춤도 반.
    while w.player.hurt.left > 0.0 {
        w.step(&Actions::default(), &t);
    }
    assert!(matches!(w.player.state, PState::Hurt { .. }));
    hit_by_swing(&mut w, &t);
    assert!(
        (w.hitstop - first * 0.5).abs() < 1e-4,
        "{} vs {first}",
        w.hitstop
    );
    assert_eq!(w.player.hurt.since, 0.0);
}

/// 맞으면 잠깐 경직(못 움직임) — 경직 중 또 맞으면 반씩 짧아지고, 이음 창(0099)까지 지난 뒤 맞으면 다시 처음 길이(0018).
#[test]
fn a_hit_stuns_briefly_and_hits_during_the_stun_halve_it() {
    let t = Tuning::default();
    let mut w = World::new("test", 30.0);
    let ev = hit_by_swing(&mut w, &t);
    assert!(ev.contains(&Event::PlayerHurt));
    let PState::Hurt { dur: d0, .. } = w.player.state else {
        panic!("{:?}", w.player.state)
    };
    assert!((d0 - t[P::HitStun]).abs() < 1e-4);
    // 경직 중엔 걷지 못한다(밀려난 것만 줄어든다).
    let before = w.player.pos;
    for _ in 0..3 {
        w.step(
            &Actions {
                move_dir: vec2(1.0, 0.0),
                ..Default::default()
            },
            &t,
        );
    }
    assert!((w.player.pos.x - before.x).abs() < 1e-3);
    // 무적이 끝나고 아직 경직 중일 때 또 맞는다 → 반.
    while w.player.hurt.left > 0.0 {
        w.step(&Actions::default(), &t);
    }
    assert!(matches!(w.player.state, PState::Hurt { .. }));
    hit_by_swing(&mut w, &t);
    let PState::Hurt { dur: d1, .. } = w.player.state else {
        panic!()
    };
    assert!((d1 - d0 * 0.5).abs() < 1e-4, "{d1} vs {d0}");
    // 풀린 뒤 맞으면 다시 처음 길이.
    for _ in 0..60 {
        w.step(&Actions::default(), &t);
    }
    assert_eq!(w.player.state, PState::Idle);
    hit_by_swing(&mut w, &t);
    let PState::Hurt { dur: d2, .. } = w.player.state else {
        panic!()
    };
    assert!((d2 - d0).abs() < 1e-4);
}

/// 0099(사장 "다구리 맞더라도 틈이 생겨서 도망갈 수 있게"): 경직이 풀린 뒤에도 `STUN_CHAIN_GRACE` 안에 또 맞으면 경직이 그전의 반,
/// 창이 지나면 다시 처음 길이. 일정한 박자로 계속 맞으면 경직이 줄어 맞는 사이사이 움직일 틈이 커진다.
#[test]
fn hits_soon_after_a_stun_keep_halving_it_so_a_mob_leaves_gaps() {
    let stun = 0.35;
    assert_eq!(
        stun_chain_next(0.0, 3, stun).0,
        0,
        "window closed: from the top"
    );
    let (n, w) = stun_chain_next(0.1, 0, stun);
    assert_eq!(n, 1);
    assert!((w - (stun * 0.5 + STUN_CHAIN_GRACE)).abs() < 1e-5);
    // 0.4초마다 맞는 몰매: 맞을 때마다 경직이 짧아지고, 맞은 사이에 움직일 수 있는 시간은 늘어난다.
    let (mut n, mut w) = (0, 0.0);
    let mut free = Vec::new();
    for _ in 0..4 {
        (n, w) = stun_chain_next(w, n, stun);
        let dur = stun * 0.5f32.powi(n);
        free.push(0.4 - dur);
        w -= 0.4;
    }
    assert!(free.windows(2).all(|f| f[1] >= f[0]), "{free:?}");
    assert!(free[0] > 0.0 && free[3] > 0.3);
    // 바닥(0099 사장 "바닥을 두자"): 두 번 이은 뒤로는 처음의 1/4에서 멈춘다 — 맞은 몸의 반응은 남는다.
    assert_eq!(n, STUN_CHAIN_MAX);
    assert!((stun * 0.5f32.powi(n) - stun * 0.25).abs() < 1e-6);

    // 월드에서: 경직이 풀린 뒤(서 있음) 창 안에 맞으면 반, 창이 지나면 처음 길이.
    let t = Tuning::default();
    let mut w = World::new("test", 30.0);
    hit_by_swing(&mut w, &t);
    while !matches!(w.player.state, PState::Idle) {
        w.step(&Actions::default(), &t);
    }
    assert!(w.player.hurt.stun_window > 0.0, "still inside the grace");
    hit_by_swing(&mut w, &t);
    let PState::Hurt { dur, .. } = w.player.state else {
        panic!("{:?}", w.player.state)
    };
    assert!((dur - t[P::HitStun] * 0.5).abs() < 1e-4, "{dur}");
    for _ in 0..((t[P::HitStun] + STUN_CHAIN_GRACE) / TICK_DT) as usize + 5 {
        w.step(&Actions::default(), &t);
    }
    hit_by_swing(&mut w, &t);
    let PState::Hurt { dur, .. } = w.player.state else {
        panic!()
    };
    assert!(
        (dur - t[P::HitStun]).abs() < 1e-4,
        "fresh after the grace: {dur}"
    );
}

/// 0176 덧옷: 무거운 덧옷(뿌리껍질)은 같은 한 대에 덜 밀리고 덜 휘청이고, 가벼운 덧옷(망토)은 더 — 받는 피해는 같다(방어력 숫자가 아니다).
/// 월드는 덧옷을 모른다: `Stats::tune`이 휜 랩 값(`hurt.knock`·`hurt.stun`)을 맞음의 한 자리가 읽는다.
#[test]
fn a_garment_changes_the_push_and_the_stagger_of_a_blow_not_its_damage() {
    use crate::garb::{mods, Id};
    use crate::stats::Stats;
    let t = Tuning::default();
    let blow = |worn: Option<Id>| {
        let mut w = World::new("test", 30.0);
        w.apply_stats(Stats::compute(&[mods(worn)]), true);
        let hp = w.player.hp;
        hit_by_swing(&mut w, &t);
        let PState::Hurt { dur, .. } = w.player.state else {
            panic!("{:?}", w.player.state)
        };
        (w.player.vel.length(), dur, hp - w.player.hp)
    };
    let (push0, stun0, lost0) = blow(None);
    let (push_b, stun_b, lost_b) = blow(Some(Id::Bark));
    let (push_c, stun_c, lost_c) = blow(Some(Id::Cloak));
    assert!(
        push_b < push0 * 0.6 && stun_b < stun0 * 0.7,
        "bark: {push_b} {stun_b}"
    );
    assert!(push_c > push0 && stun_c > stun0, "cloak: {push_c} {stun_c}");
    assert_eq!((lost_b, lost_c), (lost0, lost0), "the same damage");
}

// ── 조작을 잃는 시간(0297 — 사장 "주인공 피격시 경직이 너무 큰 부분이 있는것 같은데 버그인가") ──────────────────────────────────

/// 앞에서 휘두르는 잡몹 하나에 맞는 틱(`heavy` = 정예 높은 등급 — 한 대 20, 센 타격의 멈춤).
fn blow_lands(w: &mut World, t: &Tuning, heavy: bool) -> Vec<Event> {
    let i = w.enemies.len();
    w.spawn_mob(w.player.pos + vec3(0.0, 0.0, -1.0));
    let en = &mut w.enemies[i];
    en.facing = 0.0;
    if heavy {
        en.set_tier(crate::tuning::TIER_HEAVY_HITS);
        en.elite = Some(crate::enemy::Affix::Hardened);
    }
    en.state = EState::Swing { t: 0.0 };
    let ev = w.step(&Actions::default(), t);
    w.enemies[i].state = EState::Dead;
    assert!(ev.contains(&Event::PlayerHurt), "{ev:?}");
    ev
}

/// 첫 타 다음 틱(멈춤 동안)의 누름: `press`면 구르기.
fn after_blow(press: bool) -> Actions {
    Actions {
        dodge: press,
        ..Default::default()
    }
}

/// 맞는 길 하나(0297): 첫 타 다음 틱에 `press`(구르기)를 누른다. 돌려주는 것 = 그 뒤의 월드와 지나간 틱 수(첫 타의 틱 포함).
type Case = fn(&Tuning, bool) -> (World, usize);

fn one_blow(t: &Tuning, press: bool, w: &mut World, heavy: bool) -> usize {
    blow_lands(w, t, heavy);
    w.step(&after_blow(press), t);
    2
}

fn case_plain(t: &Tuning, press: bool) -> (World, usize) {
    let mut w = World::new("test", 30.0);
    let n = one_blow(t, press, &mut w, false);
    (w, n)
}

fn case_heavy(t: &Tuning, press: bool) -> (World, usize) {
    let mut w = World::new("test", 30.0);
    let n = one_blow(t, press, &mut w, true);
    (w, n)
}

fn case_cloak(t: &Tuning, press: bool) -> (World, usize) {
    let mut w = World::new("test", 30.0);
    w.apply_stats(
        crate::stats::Stats::compute(&[crate::garb::mods(Some(crate::garb::Id::Cloak))]),
        true,
    );
    let n = one_blow(t, press, &mut w, false);
    (w, n)
}

/// 막다가 기력이 바닥나는 타에 막기가 깨지고, 깨진 동안(`late` — 0.7초 넘어, 아니면 맞을 수 있는 첫 틱) 또 맞는다.
fn guard_break_then_hit(t: &Tuning, press: bool, late: bool) -> (World, usize) {
    let mut w = mob_swinging_in_front(t);
    w.set_shield(Some(crate::shield::Id::Pilgrim));
    w.player.state = PState::Block { t: 0.5 };
    w.player.stamina = crate::tuning::BLOCK_STAMINA * 0.5;
    let hold = Actions {
        parry_held: true,
        ..Default::default()
    };
    let mut broke = false;
    for _ in 0..60 {
        if w.step(&hold, t)
            .iter()
            .any(|e| matches!(e, Event::GuardBreak { .. }))
        {
            broke = true;
            break;
        }
    }
    assert!(broke && w.player.hp == PLAYER_HP);
    w.enemies[0].state = EState::Dead;
    w.step(&after_blow(press), t);
    let mut n = 2;
    loop {
        let at = match w.player.state {
            PState::Hurt { t: e, .. } => e,
            _ => f32::MAX,
        };
        if w.hitstop <= 0.0 && !w.player.invulnerable() && (!late || at >= 0.7) {
            break;
        }
        w.step(&Actions::default(), t);
        n += 1;
    }
    blow_lands(&mut w, t, false);
    (w, n + 1)
}

/// 막기가 깨지기만(그 뒤 맞지 않는다).
fn case_break(t: &Tuning, press: bool) -> (World, usize) {
    let mut w = mob_swinging_in_front(t);
    w.set_shield(Some(crate::shield::Id::Pilgrim));
    w.player.state = PState::Block { t: 0.5 };
    w.player.stamina = crate::tuning::BLOCK_STAMINA * 0.5;
    let hold = Actions {
        parry_held: true,
        ..Default::default()
    };
    for _ in 0..60 {
        if w.step(&hold, t)
            .iter()
            .any(|e| matches!(e, Event::GuardBreak { .. }))
        {
            break;
        }
    }
    w.enemies[0].state = EState::Dead;
    w.step(&after_blow(press), t);
    (w, 2)
}

fn case_break_early(t: &Tuning, press: bool) -> (World, usize) {
    guard_break_then_hit(t, press, false)
}

fn case_break_late(t: &Tuning, press: bool) -> (World, usize) {
    guard_break_then_hit(t, press, true)
}

/// 두 대 잇따라: 첫 타의 무적이 끝나는 틱에 둘째 타.
fn case_two(t: &Tuning, press: bool) -> (World, usize) {
    let mut w = World::new("test", 30.0);
    let mut n = one_blow(t, press, &mut w, false);
    while w.hitstop > 0.0 || w.player.invulnerable() {
        w.step(&Actions::default(), t);
        n += 1;
    }
    blow_lands(&mut w, t, false);
    (w, n + 1)
}

const CASES: [(&str, Case); 7] = [
    ("plain", case_plain),
    ("heavy", case_heavy),
    ("cloak", case_cloak),
    ("guard break", case_break),
    ("break+hit early", case_break_early),
    ("break+hit late", case_break_late),
    ("two in a row", case_two),
];

/// 첫 타 다음 틱에 누른 구르기가 어떻게 되었나.
#[derive(Debug, PartialEq)]
enum Press {
    /// 그 틱에 나갔다.
    Fired(usize),
    /// 기력이 없어 막혔다(막기 깨짐은 기력을 다 쓴다 — 받아 두기의 일이 아니다).
    NoStamina,
    /// 사라졌다.
    Eaten,
}

/// 첫 타부터 새 누름이 먹히기까지의 틱(멈춤 포함 — 손이 느끼는 시간)과 첫 타 다음 틱에 누른 구르기.
fn lockout(case: Case, t: &Tuning) -> (usize, Press) {
    let (mut w, mut n) = case(t, false);
    while w.hitstop > 0.0 || !matches!(w.player.state, PState::Idle) {
        w.step(&Actions::default(), t);
        n += 1;
        assert!(n < 600, "{:?}", w.player.state);
    }
    let (mut w, mut m) = case(t, true);
    let mut press = Press::Eaten;
    for _ in 0..120 {
        if matches!(w.player.state, PState::Dodge { .. }) {
            press = Press::Fired(m);
            break;
        }
        if w.player.stamina_denied > 0.0 {
            press = Press::NoStamina;
        }
        w.step(&Actions::default(), t);
        m += 1;
    }
    (n, press)
}

/// 0297 → 0299: 맞는 길마다 조작을 잃는 시간을 잰다(결정 문서의 표 — `cargo test lockouts_measured -- --nocapture`). 첫 타 다음 틱(멈춤
/// 동안)에 누른 구르기는 먹히지 않고 경직이 끝나는 틱에 나간다(경직을 끊지는 않는다 — 0018).
#[test]
fn lockouts_measured_and_a_dodge_pressed_in_the_stun_is_not_eaten() {
    let t = Tuning::default();
    let mut got = Vec::new();
    for (name, case) in CASES {
        let (n, press) = lockout(case, &t);
        eprintln!(
            "0297 lockout {name:16} {:>3} ticks {:.3} s · dodge pressed after the hit: {press:?}",
            n,
            n as f32 * TICK_DT,
        );
        // 누른 구르기는 손이 풀리는 첫 틱에 나간다(기력이 있으면).
        assert!(
            press == Press::Fired(n + 1) || press == Press::NoStamina,
            "{name}: {press:?} vs free at {n}"
        );
        got.push(n);
    }
    // 막기 깨짐 뒤 늦게 맞아도 새 온 경직이 아니라 이음의 반(0297 전: 82틱 = 1.37초).
    let late = got[5];
    assert!(late <= 70, "break then a late hit: {late} ticks");
    // 0299 1(사장 판정 144-6 "맞음경직 좀 줄여주고" — `hurt.stun` 0.35 → 0.30): 잰 표 그대로(틱, 히트스톱 포함). 전(0297):
    // 30 · 34 · 35 · 59 · 36 · 68 · 35. 막기 깨짐(`BLOCK_BREAK_STUN`)만 그대로다.
    assert_eq!(got, [27, 31, 31, 59, 34, 66, 33], "0299 lockout table");
}

/// 0297: 막기 깨짐은 맞음과 같은 뒤처리 — 짧은 무적, 그리고 깨진 동안 · 그 뒤 `STUN_CHAIN_GRACE` 안의 다음 타는 반 경직이다.
/// 깨짐 경직의 길이(`BLOCK_BREAK_STUN`)는 그대로.
#[test]
fn a_guard_break_gives_the_same_aftermath_as_a_hit() {
    let t = Tuning::default();
    let (mut w, _) = case_break(&t, false);
    assert!(
        matches!(w.player.state, PState::Hurt { dur, .. } if dur == crate::tuning::BLOCK_BREAK_STUN)
    );
    assert!(w.player.hurt.left > 0.0, "i-frames after the break");
    while w.hitstop > 0.0 || w.player.invulnerable() {
        w.step(&Actions::default(), &t);
    }
    blow_lands(&mut w, &t, false);
    let PState::Hurt { dur, .. } = w.player.state else {
        panic!("{:?}", w.player.state)
    };
    assert!((dur - t[P::HitStun] * 0.5).abs() < 1e-4, "chained: {dur}");
}

/// 몰매 재기(0099 · 0299 — `cargo test mob_lockout_probe -- --ignored --nocapture`): 잡몹 `n`마리에 둘러싸여 (가) 아무것도 누르지
/// 않을 때 첫 타 뒤 10초 동안 몇 대를 맞고 얼마나 묶이는가(멈춤 포함), (나) 첫 타부터 구르기를 계속 누르며 한쪽으로 걸을 때
/// 몇 틱 · 몇 대 만에 구르기가 나가고 그 뒤 5초 동안 몇 대를 더 맞는가. 값을 박지 않는다 — 읽는 재기다.
#[test]
#[ignore = "probe: prints how a mob locks the wanderer down"]
fn mob_lockout_probe() {
    let t = Tuning::default();
    let ring = |n: usize| {
        let mut w = World::new("test", 30.0);
        for i in 0..n {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            w.spawn_mob(w.player.pos + vec3(a.sin(), 0.0, a.cos()) * 1.6);
        }
        w
    };
    let locked = |w: &World| w.hitstop > 0.0 || matches!(w.player.state, PState::Hurt { .. });
    for n in [2usize, 3, 5, 8] {
        // (가) 가만히.
        let mut w = ring(n);
        w.player.hp = 1_000_000;
        let (mut first, mut hits, mut lock, mut run, mut longest) = (None, 0, 0, 0, 0);
        let mut durs: Vec<f32> = Vec::new();
        let mut runs: Vec<usize> = Vec::new();
        let mut tick = 0usize;
        while first.is_none_or(|f| tick < f + 600) && tick < 3000 {
            let ev = w.step(&Actions::default(), &t);
            if ev.contains(&Event::PlayerHurt) {
                first.get_or_insert(tick);
                hits += 1;
                if let PState::Hurt { dur, .. } = w.player.state {
                    durs.push(dur);
                }
            }
            if first.is_some() {
                if locked(&w) {
                    lock += 1;
                    run += 1;
                    longest = longest.max(run);
                } else if run > 0 {
                    runs.push(run);
                    run = 0;
                }
            }
            tick += 1;
        }
        let by = |d: f32| durs.iter().filter(|x| (**x - d).abs() < 1e-3).count();
        let s = t[P::HitStun];
        runs.sort_unstable();
        eprintln!(
            "mob {n}: still 10 s — hits {hits} ({:.1}/s) · locked {:.0}% · longest lock {longest} ticks ({:.2} s) · median lock {} ticks · stuns full {} half {} quarter {}",
            hits as f32 / 10.0,
            lock as f32 / 6.0,
            longest as f32 * TICK_DT,
            runs.get(runs.len() / 2).copied().unwrap_or(0),
            by(s),
            by(s * 0.5),
            by(s * 0.25),
        );
        // (나) 첫 타부터 구르기를 누르며 +x로.
        let mut w = ring(n);
        let hp0 = w.player.hp;
        let (mut first, mut out, mut hits_before, mut hits_after) = (None, None, 0, 0);
        let mut tick = 0usize;
        while tick < 3000 && w.player.hp > 0 {
            let a = if first.is_some() {
                Actions {
                    move_dir: vec2(1.0, 0.0),
                    dodge: out.is_none(),
                    ..Default::default()
                }
            } else {
                Actions::default()
            };
            let ev = w.step(&a, &t);
            if ev.contains(&Event::PlayerHurt) {
                first.get_or_insert(tick);
                if out.is_none() {
                    hits_before += 1;
                } else {
                    hits_after += 1;
                }
            }
            if out.is_none() && first.is_some() && matches!(w.player.state, PState::Dodge { .. }) {
                out = Some(tick);
            }
            if out.is_some_and(|o| tick >= o + 300) {
                break;
            }
            tick += 1;
        }
        eprintln!(
            "mob {n}: mash dodge — out after {:?} ticks ({:.2} s) and {hits_before} hits · {hits_after} more hits in the next 5 s (walking away) · hp {hp0} → {}",
            out.zip(first).map(|(o, f)| o - f),
            out.zip(first).map_or(f32::NAN, |(o, f)| (o - f) as f32 * TICK_DT),
            w.player.hp,
        );
    }
}
