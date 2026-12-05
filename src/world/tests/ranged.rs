//! 원거리: 마법 탄과 칸, 커서 조준, 공중 RB, 쇠뇌(탄창·모은 사격·박자), 수류탄(던지기·겨누기·튕김), 기력 값.
use super::*;

/// 0048: RB 마법 — 한 칸을 쓰고 탄이 날아가 앞의 적을 친다(자동 조준).
#[test]
fn a_cast_spends_a_charge_and_the_bolt_hits() {
    let t = Tuning::default();
    let mut w = World::new("test", 30.0);
    w.spawn_mob(vec3(1.0, 0.0, -6.0));
    w.enemies[0].hp = 90;
    idle(&mut w);
    let ev = press(
        &t,
        &mut w,
        Actions {
            cast: true,
            ..Default::default()
        },
        90,
    );
    assert!(ev.iter().any(|e| matches!(e, Event::Cast { .. })));
    // 한 칸을 쓰고, 그 사이(90틱) 시간으로 찬 몫만 더해졌다(0111).
    let refill = 90.0 * TICK_DT / t[P::CastCooldown];
    assert!(
        (w.player.ranged.mana - (CAST_CHARGES - 1.0 + refill)).abs() < 0.02,
        "{}",
        w.player.ranged.mana
    );
    let magic = w.player.weapon.bolts().0.damage;
    assert_eq!(w.enemies[0].hp, 90 - magic);
    assert!(w.bolts.is_empty());
    assert!(matches!(w.player.state, PState::Idle));
}

/// 0213(사장 "쇠뇌는 rb로 발사하는게 맞겠어. 자동 조준 없애고"): 쇠뇌는 RB로 쏘고, 곁의 적을 찾아 돌지 않는다 — 바라보는 쪽으로
/// 날아간다. 같은 자리에서 마법(지팡이)은 그 적을 찾는다(0048 그대로). X는 수류탄.
#[test]
fn the_crossbow_fires_on_rb_where_it_faces_without_auto_aim() {
    let t = Tuning::default();
    let shot_dir = |id: weapons::Id| {
        let mut w = World::new("test", 30.0);
        w.set_weapon(id);
        w.spawn_mob(vec3(6.0, 0.0, 0.0)); // 옆(오른쪽) — 바라보는 쪽(앞 = -z)이 아니다
        idle(&mut w);
        let face = w.player.facing_dir();
        w.step(
            &Actions {
                cast: true,
                ..Default::default()
            },
            &t,
        );
        for _ in 0..30 {
            if !w.bolts.is_empty() {
                break;
            }
            w.step(&Actions::default(), &t);
        }
        let b = w.bolts.first().expect("a bolt flies");
        (vec3(b.dir.x, 0.0, b.dir.z).normalize(), face)
    };
    let (d, face) = shot_dir(weapons::Id::Crossbow);
    assert!(
        d.dot(face) > 0.99,
        "the bolt goes where the wanderer faces: {d:?} vs {face:?}"
    );
    let (d, _) = shot_dir(weapons::Id::Staff);
    assert!(d.x > 0.9, "magic still seeks the foe beside: {d:?}");
    // X(attack)는 쇠뇌로 수류탄을 던진다.
    let mut w = World::new("test", 30.0);
    w.set_weapon(weapons::Id::Crossbow);
    w.step(
        &Actions {
            attack: true,
            ..Default::default()
        },
        &t,
    );
    assert!(
        matches!(w.player.state, PState::Throw { .. }),
        "{:?}",
        w.player.state
    );
}

/// 0058: 커서를 비춘 땅 위의 점은 오른쪽 스틱처럼 겨눈다 — 가까운 적(자동 조준)이 아니라 커서 쪽 적을 맞힌다.
/// 락온 중이면 커서는 쓰지 않는다(대상을 본다 — 스틱과 같다).
#[test]
fn the_cursor_point_aims_like_the_right_stick_and_lock_on_ignores_it() {
    let t = Tuning::default();
    let cast_at = |lock: bool| {
        let mut w = World::new("test", 30.0);
        w.spawn_mob(vec3(0.0, 0.0, -4.0)); // 가까운 앞쪽(자동 조준·락온이 고를 적)
        w.spawn_mob(vec3(7.0, 0.0, 0.0)); // 커서 쪽
        for e in &mut w.enemies {
            e.hp = 90;
        }
        idle(&mut w);
        if lock {
            press(
                &t,
                &mut w,
                Actions {
                    lock: true,
                    ..Default::default()
                },
                2,
            );
            assert!(w.lock.is_some());
        }
        press(
            &t,
            &mut w,
            Actions {
                cast: true,
                aim_at: Some(vec2(7.0, 0.0)),
                ..Default::default()
            },
            90,
        );
        (w.enemies[0].hp, w.enemies[1].hp)
    };
    let (near, cursor) = cast_at(false);
    assert_eq!(near, 90, "the near enemy is left alone");
    assert!(cursor < 90, "the bolt went the cursor's way");
    let (near, cursor) = cast_at(true);
    assert!(
        near < 90 && cursor == 90,
        "locked: the target, not the cursor"
    );
}

/// 수류탄이 던져져 터진 자리(방랑자 발에서의 수평 거리 · 자리).
fn grenade_burst(w: &mut World, a: Actions, t: &Tuning) -> Vec3 {
    let mut ev = w.step(&Actions { attack: true, ..a }, t);
    for _ in 0..240 {
        ev.extend(w.step(&Actions::default(), t));
    }
    ev.iter()
        .find_map(|e| match e {
            Event::Boom { at } => Some(*at),
            _ => None,
        })
        .expect("it bursts")
}

/// 0307(0178을 바꿈 — 사장 "당연히 끄는 거리에 따라 멀리, 가까이가 정해져야지"): 커서가 비춘 땅에서 터진다(튕김까지 셈해 던진다),
/// 많아야 `reach`. 커서가 발 앞이면 가까이.
#[test]
fn a_grenade_bursts_where_the_cursor_points() {
    let t = Tuning::default();
    let g = weapons::Id::Crossbow.def().grenade.unwrap();
    for (want, cursor) in [(1.5, 1.5), (4.0, 4.0), (6.0, 6.0), (g.reach, 15.0)] {
        let mut w = World::new("test", 40.0);
        w.set_weapon(weapons::Id::Crossbow);
        w.view_yaw = Some(0.0);
        let p0 = w.player.pos;
        let k = vec2(0.6, 0.8);
        let at = vec2(p0.x, p0.z) + k * cursor;
        let burst = grenade_burst(
            &mut w,
            Actions {
                aim_at: Some(at),
                ..Default::default()
            },
            &t,
        );
        let d = vec2(burst.x - p0.x, burst.z - p0.z);
        assert!(
            (d.length() - want).abs() < 0.5,
            "cursor {cursor}: burst {} (want {want})",
            d.length()
        );
        assert!(d.normalize().dot(k) > 0.99, "toward the cursor");
    }
}

/// 0048: 칸이 모자라면 쏘지 않고(몸짓 없음) 칸이 깜빡인다. 0111: 칸은 시간으로만 찬다(`cast.cooldown s`에 한 칸) —
/// 근접으로 맞혀도 더 차지 않는다.
#[test]
fn magic_refills_with_time_not_hits_and_an_empty_cast_is_denied() {
    let t = Tuning::default();
    let mut w = World::new("test", 30.0);
    w.player.ranged.mana = 0.5;
    let ev = press(
        &t,
        &mut w,
        Actions {
            cast: true,
            ..Default::default()
        },
        2,
    );
    assert!(ev.iter().any(|e| matches!(e, Event::CastDenied)));
    assert!(matches!(w.player.state, PState::Idle));
    assert!(w.player.ranged.cast_denied > 0.0);
    w.spawn_mob(vec3(0.0, 0.0, -1.2));
    w.enemies[0].hp = 500;
    w.enemies[0].max_hp = 500;
    idle(&mut w);
    let m0 = w.player.ranged.mana;
    press(
        &t,
        &mut w,
        Actions {
            attack: true,
            ..Default::default()
        },
        40,
    );
    assert_eq!(w.enemies[0].hp, 490);
    let by_time = 41.0 * TICK_DT / t[P::CastCooldown];
    assert!(
        w.player.ranged.mana - m0 <= by_time + 1e-4,
        "a hit adds nothing: {} -> {}",
        m0,
        w.player.ranged.mana
    );
    // 한 칸 = `cast.cooldown s`.
    w.enemies[0].state = EState::Dead;
    w.player.ranged.mana = 0.0;
    for _ in 0..(t[P::CastCooldown] / TICK_DT).round() as usize {
        w.step(&Actions::default(), &t);
    }
    assert!(
        (w.player.ranged.mana - 1.0).abs() < 0.02,
        "{}",
        w.player.ranged.mana
    );
    for _ in 0..600 {
        w.step(&Actions::default(), &t);
    }
    assert_eq!(w.player.ranged.mana, CAST_CHARGES, "stops at the cap");
}

/// 0111: 공중 RB(근접 무기) = 마법 한 칸을 비스듬히 내려 쏘고, 잠깐 떠 있다. 한 점프에 한 번.
#[test]
fn an_air_cast_fires_down_once_per_jump_and_hovers() {
    let t = Tuning::default();
    let mut w = World::new("test", 30.0);
    w.step(
        &Actions {
            jump: true,
            ..Default::default()
        },
        &t,
    );
    for _ in 0..6 {
        w.step(&Actions::default(), &t);
    }
    let mana = w.player.ranged.mana;
    w.step(
        &Actions {
            cast: true,
            ..Default::default()
        },
        &t,
    );
    assert_eq!(w.bolts.len(), 1);
    assert!(
        w.bolts[0].dir.y < -0.05,
        "fired downward: {:?}",
        w.bolts[0].dir
    );
    assert!((w.player.ranged.mana - (mana - 1.0)).abs() < 0.01);
    // 체공: 떨어지지 않는다.
    let air = w.player.air;
    assert!(air > 0.2);
    for _ in 0..((AIR_SHOT_HOVER / TICK_DT) as usize - 2) {
        w.step(&Actions::default(), &t);
        assert!((w.player.air - air).abs() < 1e-4, "hovering");
    }
    // 같은 점프에 또 누르면 안 나간다.
    w.step(
        &Actions {
            cast: true,
            ..Default::default()
        },
        &t,
    );
    let mut n = 0;
    let mut landed = false;
    for _ in 0..120 {
        n = n.max(w.bolts.len());
        w.step(&Actions::default(), &t);
        landed |= matches!(w.player.state, PState::Land { .. });
    }
    assert!(n <= 1, "once per jump");
    assert!(landed);
    assert!(w.bolts.is_empty(), "the bolt sank into the floor");
}

/// 0111: 쇠뇌의 공중 RB = 내려 쏘기 — 볼트 `AIR_VOLLEY`발을 부채꼴로, 탄창은 그대로. 아래의 적을 맞힌다.
#[test]
fn the_crossbow_shoots_a_downward_volley_from_the_air() {
    let t = Tuning::default();
    let mut w = World::new("test", 30.0);
    w.set_weapon(weapons::Id::Crossbow);
    w.spawn_mob(vec3(0.0, 0.0, -3.0));
    let hp = w.enemies[0].hp;
    w.player.facing = std::f32::consts::PI; // -z
    w.step(
        &Actions {
            jump: true,
            ..Default::default()
        },
        &t,
    );
    for _ in 0..6 {
        w.step(&Actions::default(), &t);
    }
    let ammo = w.player.ranged.ammo;
    w.step(
        &Actions {
            cast: true,
            ..Default::default()
        },
        &t,
    );
    assert_eq!(w.bolts.len(), AIR_VOLLEY);
    assert!(w.bolts.iter().all(|b| b.dir.y < 0.0));
    assert_eq!(w.player.ranged.ammo, ammo, "no ammo spent");
    for _ in 0..60 {
        w.step(&Actions::default(), &t);
    }
    assert!(w.enemies[0].hp < hp, "the volley hits the enemy below");
}

/// 0117: 쇠뇌 사격·수류탄도 기력을 쓰고, 기력이 없으면 나가지 않는다(볼트·수류탄도 그대로).
#[test]
fn shots_and_grenades_cost_stamina_and_stop_when_empty() {
    let t = Tuning::default();
    let mut w = World::new("test", 20.0);
    w.set_weapon(weapons::Id::Crossbow);
    let (s0, ammo) = (w.player.stamina, w.player.ranged.ammo);
    w.step(
        &Actions {
            cast: true,
            ..Default::default()
        },
        &t,
    );
    assert!(w.player.stamina < s0, "a shot costs stamina");
    assert_eq!(w.player.ranged.ammo, ammo - 1);
    // 기력 0: 사격도 수류탄도 막힌다.
    for _ in 0..60 {
        w.step(&Actions::default(), &t);
    }
    w.player.stamina = 0.0;
    w.player.stamina_idle = 0.0;
    let ammo = w.player.ranged.ammo;
    let bombs = w.player.ranged.grenades;
    w.step(
        &Actions {
            cast: true,
            ..Default::default()
        },
        &t,
    );
    assert_eq!(w.player.ranged.ammo, ammo, "no stamina, no shot");
    w.player.stamina = 0.0;
    w.player.stamina_idle = 0.0;
    w.step(
        &Actions {
            attack: true,
            ..Default::default()
        },
        &t,
    );
    assert!(
        (w.player.ranged.grenades - bombs).abs() < 0.05,
        "no stamina, no throw"
    );
}

/// 0048: 탄은 기둥에 막힌다.
#[test]
fn a_bolt_stops_at_a_pillar() {
    let t = Tuning::default();
    let mut w = World::new("test", 30.0);
    w.obstacles.push(Aabb {
        min: vec3(-1.0, 0.0, -3.5),
        max: vec3(1.0, 3.0, -2.5),
    });
    w.spawn_mob(vec3(0.0, 0.0, -6.0));
    w.enemies[0].hp = 90;
    idle(&mut w);
    press(
        &t,
        &mut w,
        Actions {
            cast: true,
            ..Default::default()
        },
        90,
    );
    assert_eq!(w.enemies[0].hp, 90);
    assert!(w.bolts.is_empty());
}

/// 2026-12-05(사장 "쇠뇌, 탄약이 부족해서 발사할수 없을때 수류탄 인디케이터를 깜빡이는 버그"): 못 쏜 RB와 못 던진 수류탄은
/// 깜빡이는 칸이 따로다 — 수류탄이 없으면 수류탄 칸만, 탄창이 비면 탄창만(아래 시험).
#[test]
fn an_empty_grenade_pouch_blinks_the_grenades_not_the_magazine() {
    let t = Tuning::default();
    let mut w = World::new("test", 40.0);
    w.set_weapon(weapons::Id::Crossbow);
    idle(&mut w);
    w.player.ranged.grenades = 0.0;
    let ev = press(
        &t,
        &mut w,
        Actions {
            attack: true,
            ..Default::default()
        },
        2,
    );
    assert!(
        ev.iter().any(|e| matches!(e, Event::CastDenied)),
        "the deny sound"
    );
    assert!(w.player.ranged.grenade_denied > 0.0, "grenades blink");
    assert_eq!(w.player.ranged.cast_denied, 0.0, "the magazine does not");
}

/// 0051: 쇠뇌 — RB는 탄창에서 쏘고, 비면 장전 뒤 가득, 회피하면 한 발 장전. 칸(마법)은 쓰지 않는다.
#[test]
fn the_crossbow_shoots_from_a_magazine_and_reloads() {
    let t = Tuning::default();
    let mut w = World::new("test", 40.0);
    w.set_weapon(weapons::Id::Crossbow);
    let (mag, reload) = match weapons::Id::Crossbow.def().rb {
        Rb::Shot { mag, reload, .. } => (mag, reload),
        _ => unreachable!(),
    };
    assert_eq!(w.player.ranged.ammo, mag);
    let mana = w.player.ranged.mana;
    let cast = Actions {
        cast: true,
        ..Default::default()
    };
    for _ in 0..mag {
        press(&t, &mut w, cast, 40);
    }
    assert_eq!(w.player.ranged.ammo, 0);
    assert_eq!(w.player.ranged.mana, mana, "no magic spent");
    let ev = press(&t, &mut w, cast, 2);
    assert!(ev.iter().any(|e| matches!(e, Event::CastDenied)), "empty");
    // 깜빡이는 것은 탄창이지 수류탄 칸이 아니다(2026-12-05 — 둘이 한 칸이던 버그).
    assert!(w.player.ranged.cast_denied > 0.0);
    assert_eq!(
        w.player.ranged.grenade_denied, 0.0,
        "grenades did not blink"
    );
    // 회피 한 번 = 한 발.
    press(
        &t,
        &mut w,
        Actions {
            dodge: true,
            ..Default::default()
        },
        2,
    );
    assert_eq!(w.player.ranged.ammo, 1);
    // 장전이 끝나면 가득.
    press(
        &t,
        &mut w,
        Actions::default(),
        (reload / TICK_DT) as usize + 10,
    );
    assert_eq!(w.player.ranged.ammo, mag);
}

/// 0051: 쇠뇌의 X = 수류탄 — 날아가 도화선이 다하면 둘레를 친다(셀 수 있고 다시 찬다).
#[test]
fn a_grenade_flies_bounces_and_blows_up() {
    let t = Tuning::default();
    let mut w = World::new("test", 40.0);
    w.set_weapon(weapons::Id::Crossbow);
    let g = weapons::Id::Crossbow.def().grenade.unwrap();
    let m = mob_with(&mut w, vec3(0.0, 0.0, -2.0), 200);
    idle(&mut w);
    let mut ev = w.step(
        &Actions {
            attack: true,
            ..Default::default()
        },
        &t,
    );
    assert!((w.player.ranged.grenades - (g.count as f32 - 1.0)).abs() < 0.05);
    for _ in 0..((g.fuse + 0.6) / TICK_DT) as usize {
        ev.extend(w.step(&Actions::default(), &t));
        idle(&mut w);
        w.enemies[m].pos = vec3(0.0, 0.0, -2.0);
    }
    assert!(ev.iter().any(|e| matches!(e, Event::Throw)));
    assert!(ev.iter().any(|e| matches!(e, Event::Boom { .. })));
    assert!(
        w.enemies[m].hp <= 200 - g.damage,
        "blast hits: {}",
        w.enemies[m].hp
    );
    assert!(w.bombs.is_empty());
}

/// 0178: 쥐고 있어도 겨누지 않는다(0055의 꾹 = 가장 멀리를 걷었다) — 손을 떠나 발 앞에 떨어진다, 적이 멀리 있어도 그 쪽으로 던지지 않는다.
#[test]
fn holding_the_grenade_still_drops_it_ahead() {
    let t = Tuning::default();
    let g = weapons::Id::Crossbow.def().grenade.unwrap();
    let mut w = World::new("test", 40.0);
    w.set_weapon(weapons::Id::Crossbow);
    mob_with(&mut w, vec3(6.0, 0.0, 0.0), 200);
    let hold = Actions {
        attack_held: true,
        ..Default::default()
    };
    w.view_yaw = Some(0.0);
    let p0 = w.player.pos;
    let mut ev = w.step(
        &Actions {
            attack: true,
            ..hold
        },
        &t,
    );
    for _ in 0..40 {
        ev.extend(w.step(&hold, &t));
    }
    assert!(
        ev.iter().any(|e| matches!(e, Event::Throw)),
        "it leaves the hand"
    );
    assert_eq!(w.bombs.len(), 1);
    // 떨어지는 자리: 발 앞 `drop` 안팎(땅에서 튕기니 조금 더).
    for _ in 0..30 {
        w.step(&Actions::default(), &t);
    }
    if let Some(b) = w.bombs.first() {
        let d = vec2(b.pos.x - p0.x, b.pos.z - p0.z).length();
        assert!(d < g.drop + 1.5, "dropped near the feet: {d}");
    }
}

/// 무기의 첫 공격 버튼(0213): 근접 = X(`attack`), 쇠뇌 = RB(`cast` — 사격). 시간당 피해 탐침이 무기마다 "가장 세게 쓰는 꼴"을 같은
/// 손으로 재게 한다.
fn primary(w: &World, a: Actions) -> Actions {
    if matches!(w.player.weapon.def().rb, Rb::Shot { .. }) {
        Actions {
            cast: a.attack,
            cast_held: a.attack_held,
            attack: false,
            attack_held: false,
            ..a
        }
    } else {
        a
    }
}

/// 쏘는 버튼(RB — 근접 무기 = 마법, 쇠뇌 = 사격, 0213)을 누른 채 쥔다: 한 발 쏘고 모으기로 들어가 `ticks`틱 쥔 뒤 뗀다 —
/// 뗀 직후의 탄들.
fn charge_cast(w: &mut World, t: &Tuning, ticks: usize) -> Vec<Bolt> {
    let held = Actions {
        cast_held: true,
        ..Default::default()
    };
    w.step(&Actions { cast: true, ..held }, t);
    for _ in 0..200 {
        if matches!(w.player.state, PState::CastCharge { .. }) {
            break;
        }
        w.step(&held, t);
    }
    assert!(
        matches!(w.player.state, PState::CastCharge { .. }),
        "{:?}",
        w.player.state
    );
    for _ in 0..ticks {
        w.step(&held, t);
    }
    w.bolts.clear();
    w.step(&Actions::default(), t);
    w.bolts.clone()
}

/// 0056: RB를 쥐면 한 발 쏜 뒤 모으기 — 다 모아 떼면 무기 표의 모은 탄(크고 세다), 칸을 하나 더 쓴다.
#[test]
fn holding_rb_charges_a_stronger_magic_bolt() {
    let t = Tuning::default();
    let full = (t[P::CastCharge] / TICK_DT).ceil() as usize + 2;
    let mut w = World::new("test", 40.0);
    let got = charge_cast(&mut w, &t, full);
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].def, weapons::Id::Sword.bolts().1);
    // 톡 한 칸 + 모은 탄 한 칸 — 그 사이 시간으로 찬 몫(0111)은 한 칸에 못 미친다.
    assert!(
        w.player.ranged.mana >= CAST_CHARGES - 2.0 && w.player.ranged.mana < CAST_CHARGES - 1.0,
        "one for the tap, one for the charge: {}",
        w.player.ranged.mana
    );
    // 덜 모으고 떼면 약하게(반 피해, 꿰뚫기 없음).
    let mut w = World::new("test", 40.0);
    let got = charge_cast(&mut w, &t, 3);
    let c = weapons::Id::Sword.bolts().1;
    // 반은 옛 눈금으로 올림(0158 N0): 30 → 옛 (3 + 1) / 2 = 2의 열 배.
    assert_eq!((c.damage, got[0].def.damage), (30, 20));
    assert!(!got[0].def.pierce);
}

/// 0056: 쇠뇌는 모은 사격 — 볼트 둘(0210)을 쓰고 꿰뚫는다. 볼트가 없으면 모으지 않는다.
#[test]
fn the_crossbow_charges_a_piercing_shot() {
    let t = Tuning::default();
    let full = (t[P::CastCharge] / TICK_DT).ceil() as usize;
    let past_perfect = (PERFECT_RELEASE / TICK_DT).ceil() as usize + 2;
    let charged = weapons::Id::Crossbow.bolts().1;
    let mut w = World::new("test", 40.0);
    w.set_weapon(weapons::Id::Crossbow);
    let mag = w.player.ranged.ammo;
    let got = charge_cast(&mut w, &t, full + past_perfect);
    assert!(got[0].def.pierce && got[0].def.damage == charged.damage);
    // 톡 하나 + 모은 탄 둘(0210).
    assert_eq!(w.player.ranged.ammo, mag - 3);
    // 딱 맞춰 떼기(0078): 다 모인 바로 뒤에 떼면 피해 +10(옛 +1) — 강타와 같은 규칙.
    let mut w = World::new("test", 40.0);
    w.set_weapon(weapons::Id::Crossbow);
    let got = charge_cast(&mut w, &t, full + 2);
    assert!(got[0].def.pierce && got[0].def.damage == charged.damage + 10);
    // 근접 무기의 RB 마법은 무기의 모으기 공격이 아니다 — 딱 맞춤 없음.
    let mut w = World::new("test", 40.0);
    let got = charge_cast(&mut w, &t, full + 2);
    assert_eq!(got[0].def.damage, weapons::Id::Sword.bolts().1.damage);
    // 볼트가 다 떨어지면 쥐어도 모으기로 가지 않는다.
    w.player.ranged.ammo = 1;
    let held = Actions {
        cast_held: true,
        ..Default::default()
    };
    w.step(&Actions { cast: true, ..held }, &t);
    for _ in 0..80 {
        w.step(&held, &t);
        assert!(!matches!(w.player.state, PState::CastCharge { .. }));
    }
}

/// 0077(사장 2026-11-07 "원거리 무기도 박자 있는거야. 근데 버튼이 다를뿐") → 0151(이제 버튼도 같다 — 사격이 X): 쇠뇌는 사격이
/// 박자를 탄다 — 앞 사격에서 한 발의 시간(= 공격 속도) ± 창 안에 누른 사격은 볼트를 쓰지 않는다, 연사는 쓴다.
#[test]
fn a_crossbow_shot_on_the_beat_keeps_its_bolt_and_mashing_spends_them() {
    let t = Tuning::default();
    let shoot = |w: &mut World, press: bool| {
        w.step(
            &Actions {
                cast: press,
                ..Default::default()
            },
            &t,
        )
    };
    let mut w = World::new("test", 20.0);
    w.set_weapon(weapons::Id::Crossbow);
    let full = w.player.ranged.ammo;
    shoot(&mut w, true);
    assert_eq!(
        w.player.ranged.ammo,
        full - 1,
        "the first shot spends a bolt"
    );
    let beat = w.player.beat.period;
    assert!(beat > 0.2, "beat {beat}");
    let mut got = false;
    for _ in 0..120 {
        let press = w.player.beat.since_swing >= beat - TICK_DT * 0.5;
        let ev = shoot(&mut w, press);
        if press {
            assert!(ev.contains(&Event::Beat), "on the beat");
            assert_eq!(w.player.ranged.ammo, full - 1, "no bolt for the beat shot");
            assert!(w.player.beat.chain == 1 && w.player.beat.since < TICK_DT * 2.0);
            got = true;
            break;
        }
    }
    assert!(got);
    // 연사(매 틱 누름)는 박자를 공짜로 얻지 못한다.
    let mut w = World::new("test", 20.0);
    w.set_weapon(weapons::Id::Crossbow);
    let mut beats = 0;
    for _ in 0..30 {
        beats += shoot(&mut w, true)
            .iter()
            .filter(|e| **e == Event::Beat)
            .count();
    }
    assert_eq!(beats, 0);
    assert!(w.player.ranged.ammo < full, "mashing spends bolts");
    // 창은 아무리 빨라도 ±60ms 아래로 좁아지지 않는다.
    assert!(on_beat(0.24 + 0.055, 0.24) && !on_beat(0.24 + 0.07, 0.24));
}

/// 원거리 시험 마당: 5×8칸(2m), z가 음수인 위쪽 네 줄의 높이가 `far`, 아래 네 줄은 0. 방랑자는 아래쪽(z = +4)에서 위(-z)를 본다.
pub(super) fn split_yard(far: f32) -> World {
    use crate::ground::{Cell::Flat, Ground};
    let mut cells = vec![Flat(0.0); 5 * 8];
    for c in cells.iter_mut().take(5 * 4) {
        *c = Flat(far);
    }
    let mut w = World::new("test", 30.0);
    w.ground = Some(Ground::new(5, 8, 2.0, cells));
    w.view_yaw = Some(0.0);
    w.player.pos = vec3(0.0, 0.0, 4.0);
    w.player.prev = w.player.pos;
    w.player.facing = std::f32::consts::PI;
    w
}

/// 사장 2026-11-13 "고도 차이가 있을 때 원거리 공격이 안 맞는다": 수평으로 쏜 탄은 땅을 따라 흐른다 — 낮은 곳에 선 적의 머리
/// 위로 지나가지 않고(전에는 쏜 높이로 곧게 날았다), 턱 위에 선 적 앞에서 턱에 박히지도 않는다. 벼랑처럼 높은 단에서는 사라진다.
#[test]
fn a_level_shot_follows_the_ground_to_foes_above_and_below() {
    let t = Tuning::default();
    let shoot = |w: &mut World| {
        w.enemies[0].hp = 900;
        idle(w);
        press(
            &t,
            w,
            Actions {
                cast: true,
                ..Default::default()
            },
            90,
        )
    };
    let hit = |ev: &[Event]| ev.iter().any(|e| matches!(e, Event::Hit { .. }));
    for (far, mine, tag) in [
        (-1.0, 0.0, "a foe one metre below"),
        (-2.5, 0.0, "a foe down a tall drop"),
        (1.0, 0.0, "a foe up a one-metre ledge"),
        (0.0, 0.0, "flat ground still hits"),
    ] {
        let mut w = split_yard(far);
        // 땅을 따라 흐르는 것은 마법 탄(지팡이의 RB — 0274 ②b부터 검은 손도끼를 던진다: `toss.rs`의 곧게 나는 것).
        w.set_weapon(weapons::Id::Staff);
        w.player.pos.y = mine;
        w.spawn_mob(vec3(0.0, far, -4.0));
        let ev = shoot(&mut w);
        assert!(hit(&ev), "{tag}");
        assert!(w.enemies[0].hp < 900, "{tag}");
    }
    // 방랑자가 위에 서서 아래로: 같은 일(땅 높이는 음수만이 아니다).
    let mut w = split_yard(0.0);
    {
        use crate::ground::{Cell::Flat, Ground};
        let mut cells = vec![Flat(0.0); 5 * 8];
        for c in cells.iter_mut().skip(5 * 4) {
            *c = Flat(1.5);
        }
        w.ground = Some(Ground::new(5, 8, 2.0, cells));
    }
    w.set_weapon(weapons::Id::Staff);
    w.player.pos.y = 1.5;
    w.player.prev = w.player.pos;
    w.spawn_mob(vec3(0.0, 0.0, -4.0));
    assert!(hit(&shoot(&mut w)), "shooting down off a terrace");
    // 벼랑(넘는 턱보다 높은 단) 위의 적에게는 닿지 않는다 — 탄은 벼랑 면에서 사라진다.
    let mut w = split_yard(3.0);
    w.set_weapon(weapons::Id::Staff);
    w.spawn_mob(vec3(0.0, 3.0, -4.0));
    assert!(!hit(&shoot(&mut w)), "a cliff face stops the bolt");
    assert!(w.bolts.is_empty());
}

/// 재는 도구(0173): 무기마다 서 있는 적에게 `secs`초 동안 준 피해(초당) — 평타를 박자에 맞춰/마구 눌러.
/// `cargo test weapon_dps_probe -- --ignored --nocapture`
pub(super) fn dps(id: weapons::Id, secs: f32, on_beat: bool, dist: f32) -> (f32, f32) {
    dps_at(id, 0, secs, on_beat, dist)
}

/// `dps` + 벼린 단(0180).
fn dps_at(id: weapons::Id, rank: u8, secs: f32, on_beat: bool, dist: f32) -> (f32, f32) {
    let t = Tuning::default();
    let mut w = World::new("test", 40.0);
    let mut f = crate::forge::Forged::default();
    f.set(id, rank);
    w.apply_stats(crate::stats::Stats::compute(&[f.mods(id)]), true);
    w.set_weapon(id);
    let hp0 = 1_000_000;
    let i = mob_with(&mut w, vec3(0.0, 0.0, -dist), hp0);
    let n = (secs / TICK_DT) as usize;
    let mut starved = 0;
    for k in 0..n {
        idle(&mut w);
        w.enemies[i].pos = vec3(0.0, 0.0, -dist);
        w.enemies[i].stance.poise = 0.0;
        w.player.pos = Vec3::ZERO;
        let press = if on_beat {
            let beat = w.player.beat.period;
            beat <= 0.0 || w.player.beat.since_swing >= beat - TICK_DT * 0.5
        } else {
            k % 2 == 0
        };
        if w.player.stamina < 1.0 {
            starved += 1;
        }
        let a = Actions {
            attack: press,
            ..Default::default()
        };
        w.step(&primary(&w, a), &t);
    }
    (
        (hp0 - w.enemies[i].hp) as f32 / secs,
        starved as f32 / n as f32,
    )
}

#[test]
#[ignore]
fn weapon_dps_probe() {
    for id in weapons::IDS {
        let d = if id.is_ranged() { 8.0 } else { 1.2 };
        for secs in [4.0, 20.0] {
            let (mash, s1) = dps(id, secs, false, d);
            let (beat, s2) = dps(id, secs, true, d);
            println!(
                "{:?} {secs}s: mash {mash:.1}/s (기력 바닥 {:.0}%) · beat {beat:.1}/s (기력 바닥 {:.0}%)",
                id,
                s1 * 100.0,
                s2 * 100.0
            );
        }
    }
}

#[test]
#[ignore]
fn forged_dps_probe() {
    for id in [
        weapons::Id::Sword,
        weapons::Id::Hammer,
        weapons::Id::Staff,
        weapons::Id::Crossbow,
        weapons::Id::Bow,
        weapons::Id::Spear,
    ] {
        let d = if id.is_ranged() { 8.0 } else { 1.2 };
        for rank in 0..=crate::forge::RANKS {
            let (beat, _) = dps_at(id, rank, 20.0, true, d);
            let (mash, _) = dps_at(id, rank, 20.0, false, d);
            println!("{id:?} +{rank}: beat {beat:.1}/s · mash {mash:.1}/s");
        }
    }
}

/// 0180: 벼린 쇠뇌는 탄창이 늘고(가득 채워 시작·장전도 새 탄창까지) 볼트 피해가 오른다 — 탄창은 HUD와 같은 `mag_of` 한 곳.
#[test]
fn a_forged_crossbow_holds_more_bolts_and_hits_harder() {
    let mut w = World::new("test", 40.0);
    let base = w.mag_of(weapons::Id::Crossbow);
    let mut f = crate::forge::Forged::default();
    f.set(weapons::Id::Crossbow, 3);
    w.apply_stats(
        crate::stats::Stats::compute(&[f.mods(weapons::Id::Crossbow)]),
        true,
    );
    w.set_weapon(weapons::Id::Crossbow);
    assert_eq!(w.mag_of(weapons::Id::Crossbow), base + 2);
    assert_eq!(w.player.ranged.ammo, base + 2, "starts full");
    // 능력치를 되돌리면(거두기) 탄창 안으로.
    w.apply_stats(crate::stats::Stats::default(), false);
    assert_eq!(w.player.ranged.ammo, base);
    // 볼트 한 발의 피해: 0단 대 3단.
    let hit = |rank: u8| {
        let (d, _) = dps_at(weapons::Id::Crossbow, rank, 2.0, true, 8.0);
        d
    };
    assert!(hit(3) > hit(0) * 1.5, "rank 3 bolts hit clearly harder");
}

/// 0180(0173을 지킨다): 어느 단에서나 같은 단의 쇠뇌는 검의 일곱 할 밑 — 벼려도 원거리가 근접을 앞지르지 않는다.
#[test]
fn a_forged_crossbow_stays_under_seven_tenths_of_the_sword_at_every_rank() {
    // 0231: 원거리 무기 모두(쇠뇌·활).
    for id in weapons::IDS.into_iter().filter(|i| i.is_ranged()) {
        for rank in 0..=crate::forge::RANKS {
            // 20초(탐침 `weapon_dps_probe`와 같은 창 — 짧으면 처음 가득한 탄창의 몫이 비율을 부풀린다).
            let (bow, _) = dps_at(id, rank, 20.0, true, 8.0);
            let (sword, _) = dps_at(weapons::Id::Sword, rank, 20.0, true, 1.2);
            assert!(
                bow < sword * 0.7,
                "+{rank}: {id:?} {bow:.1}/s vs sword {sword:.1}/s"
            );
            assert!(sword > 0.0 && bow > 0.0);
        }
    }
}

/// 재는 도구(0210): 쇠뇌를 "실제로 쓰는 꼴"로 — 박자 사격·모은 사격(딱 맞춰 떼기)·빈 탄창에 회피 장전.
/// 서서 쏘는 탐침(`weapon_dps_probe`)은 모은 사격(볼트 둘에 10 + 50·꿰뚫기·기력에 막히지 않음)을 안 쟀다.
/// `cargo test plan_dps_probe -- --ignored --nocapture`
#[derive(Clone, Copy, Debug, PartialEq)]
enum Plan {
    /// 박자에 맞춰 쏘기(`dps`의 beat).
    Beat,
    /// 쥐고 모아 딱 맞춰 떼기를 되풀이.
    Charge,
    /// 모으기 + 탄창이 비면 회피(한 발 장전).
    ChargeDodge,
    /// 박자 사격 + 탄창이 비면 회피.
    BeatDodge,
}

fn dps_plan(id: weapons::Id, rank: u8, secs: f32, dist: f32, plan: Plan) -> (f32, f32) {
    let t = Tuning::default();
    let mut w = World::new("test", 40.0);
    let mut f = crate::forge::Forged::default();
    f.set(id, rank);
    w.apply_stats(crate::stats::Stats::compute(&[f.mods(id)]), true);
    w.set_weapon(id);
    let hp0 = 1_000_000;
    let i = mob_with(&mut w, vec3(0.0, 0.0, -dist), hp0);
    let n = (secs / TICK_DT) as usize;
    let mut starved = 0;
    let mut released = false;
    for _ in 0..n {
        idle(&mut w);
        w.enemies[i].pos = vec3(0.0, 0.0, -dist);
        w.enemies[i].stance.poise = 0.0;
        w.player.pos = Vec3::ZERO;
        if w.player.stamina < 1.0 {
            starved += 1;
        }
        let pl = &w.player;
        let empty = pl.ranged.ammo == 0 && matches!(pl.weapon.def().rb, Rb::Shot { .. });
        let dodge = matches!(plan, Plan::ChargeDodge | Plan::BeatDodge)
            && empty
            && matches!(pl.state, PState::Idle);
        let mut a = Actions {
            dodge,
            move_dir: if dodge { vec2(1.0, 0.0) } else { Vec2::ZERO },
            ..Default::default()
        };
        match plan {
            Plan::Beat | Plan::BeatDodge => {
                let beat = pl.beat.period;
                a.attack = beat <= 0.0 || pl.beat.since_swing >= beat - TICK_DT * 0.5;
            }
            Plan::Charge | Plan::ChargeDodge => {
                // 근접은 강타(`Charging`), 쇠뇌는 모은 사격(`CastCharge`): 다 모인 뒤 한 틱 지나 뗀다(딱 맞춤 창 안).
                let full = match pl.state {
                    PState::CastCharge { t: e } => e >= t[P::CastCharge] + TICK_DT,
                    PState::Charging { t: e } => {
                        e >= t[P::HeavyCharge] * pl.weapon.def().heavy.map_or(1.0, |h| h.charge)
                            + TICK_DT
                    }
                    _ => false,
                };
                if full || released {
                    released = !released && full;
                } else {
                    a.attack = !matches!(
                        pl.state,
                        PState::Attack { .. }
                            | PState::Cast { .. }
                            | PState::Charging { .. }
                            | PState::CastCharge { .. }
                    );
                    a.attack_held = true;
                }
            }
        }
        if dodge {
            a.attack = false;
            a.attack_held = false;
        }
        w.step(&primary(&w, a), &t);
    }
    (
        (hp0 - w.enemies[i].hp) as f32 / secs,
        starved as f32 / n as f32,
    )
}

#[test]
#[ignore]
fn plan_dps_probe() {
    for id in weapons::IDS {
        let d = if id.is_ranged() { 8.0 } else { 1.2 };
        for plan in [Plan::Beat, Plan::Charge, Plan::ChargeDodge, Plan::BeatDodge] {
            for secs in [4.0, 20.0] {
                for rank in [0, crate::forge::RANKS] {
                    let (v, s) = dps_plan(id, rank, secs, d, plan);
                    println!(
                        "{id:?} +{rank} {plan:?} {secs}s: {v:.1}/s (기력 바닥 {:.0}%)",
                        s * 100.0
                    );
                }
            }
        }
    }
}

/// 0210: 모은 사격은 볼트 둘 — 한 발만 남았으면 모으지 못한다(그 한 발은 그냥 쏜다).
#[test]
fn a_charged_bolt_spends_two_bolts_and_needs_two_to_charge() {
    let t = Tuning::default();
    let mut w = World::new("test", 40.0);
    w.set_weapon(weapons::Id::Crossbow);
    idle(&mut w);
    let mag = w.mag_of(weapons::Id::Crossbow);
    // 쥐고 있으면: 첫 발(하나) → 모으기 → 떼면 모은 탄(둘).
    let hold = Actions {
        cast: true,
        cast_held: true,
        ..Default::default()
    };
    w.step(&hold, &t);
    let held = Actions {
        cast_held: true,
        ..Default::default()
    };
    let mut charged = false;
    for _ in 0..120 {
        w.step(&held, &t);
        if matches!(w.player.state, PState::CastCharge { t: e } if e >= t[P::CastCharge] + TICK_DT)
        {
            charged = true;
            break;
        }
    }
    assert!(charged, "holding charges the shot");
    w.step(&Actions::default(), &t);
    assert_eq!(
        w.player.ranged.ammo,
        mag - 3,
        "first bolt + two for the charged one"
    );
    // 한 발만 남기면 쥐어도 모으기에 들지 않는다.
    w.player.ranged.ammo = 1;
    w.player.state = PState::Idle;
    w.player.beat.period = 0.0;
    w.step(&hold, &t);
    for _ in 0..120 {
        w.step(&held, &t);
        assert!(
            !matches!(w.player.state, PState::CastCharge { .. }),
            "one bolt cannot charge"
        );
    }
}

/// 0210: 장전 중 회피로 넣은 한 발을 쏴도 장전을 처음부터 다시 세지 않는다(회피 장전이 손해가 되지 않게).
#[test]
fn firing_a_dodge_loaded_bolt_does_not_restart_the_reload() {
    let t = Tuning::default();
    let mut w = World::new("test", 40.0);
    w.set_weapon(weapons::Id::Crossbow);
    idle(&mut w);
    let Rb::Shot { reload, .. } = weapons::Id::Crossbow.def().rb else {
        unreachable!()
    };
    w.player.ranged.ammo = 0;
    w.player.ranged.reload = reload * 0.5;
    w.step(
        &Actions {
            dodge: true,
            move_dir: vec2(1.0, 0.0),
            ..Default::default()
        },
        &t,
    );
    assert_eq!(w.player.ranged.ammo, 1, "a dodge loads one bolt");
    for _ in 0..60 {
        if matches!(w.player.state, PState::Idle) {
            break;
        }
        w.step(&Actions::default(), &t);
    }
    let left = w.player.ranged.reload;
    w.step(
        &Actions {
            cast: true,
            ..Default::default()
        },
        &t,
    );
    assert_eq!(w.player.ranged.ammo, 0);
    assert!(
        w.player.ranged.reload <= left && w.player.ranged.reload > 0.0,
        "the reload keeps counting down: {left} -> {}",
        w.player.ranged.reload
    );
}

/// 0210(0173을 지킨다): 쇠뇌를 가장 세게 쓰는 꼴(모아 쏘기 되풀이·박자)도 오래 쏘면 검을 가장 세게 쓰는 꼴의 여덟 할 밑 — 어느 단에서나.
/// 모은 사격이 볼트 하나에 50을 내고 기력에 막히지 않아 오래 35/초(검 23)이던 구멍을 막는다.
#[test]
fn the_crossbow_at_its_best_stays_under_the_sword_at_its_best() {
    let best = |id: weapons::Id, rank: u8, d: f32| {
        [Plan::Beat, Plan::Charge]
            .into_iter()
            .map(|p| dps_plan(id, rank, 20.0, d, p).0)
            .fold(0.0, f32::max)
    };
    // 벼린 단마다(0180 — 같은 단끼리).
    // 0231: 원거리 무기 모두(쇠뇌·활).
    for id in weapons::IDS.into_iter().filter(|i| i.is_ranged()) {
        for rank in 0..=crate::forge::RANKS {
            let bow = best(id, rank, 8.0);
            let sword = best(weapons::Id::Sword, rank, 1.2);
            assert!(
                bow < sword * 0.8,
                "+{rank}: {id:?} {bow:.1}/s vs sword {sword:.1}/s"
            );
        }
    }
}

/// 0218(사장 "쇠뇌 발사 궤도가 이상함. 땅을 타고 가면 안 되고, 직선이어야지"): 쇠뇌 볼트는 곧게 난다 — 낮은 땅 위로 쏘면 그 높이
/// 그대로 지나가고(땅을 따라 내려가지 않는다), 줄 위에 선 낮은 곳의 적에게는 그 몸통으로 비스듬히 곧게 간다. 마법 탄은 그대로
/// 땅을 따라 흐른다(0173).
#[test]
fn a_crossbow_bolt_flies_straight_and_pitches_to_the_foe_on_its_line() {
    let t = Tuning::default();
    let first_bolt = |w: &mut World| {
        w.step(
            &Actions {
                cast: true,
                ..Default::default()
            },
            &t,
        );
        for _ in 0..30 {
            if !w.bolts.is_empty() {
                break;
            }
            w.step(&Actions::default(), &t);
        }
        *w.bolts.first().expect("a bolt flies")
    };
    // 2.5m 아래 마당(`split_yard`)으로 쏜다 — 적이 없으면 쏜 높이 그대로.
    let mut w = split_yard(-2.5);
    w.enemies.clear();
    w.set_weapon(weapons::Id::Crossbow);
    let b0 = first_bolt(&mut w);
    assert!(b0.dir.y.abs() < 1e-4, "level: {:?}", b0.dir);
    let y0 = b0.pos.y;
    for _ in 0..20 {
        w.step(&Actions::default(), &t);
    }
    if let Some(b) = w.bolts.first() {
        assert!(
            (b.pos.y - y0).abs() < 1e-3,
            "it does not follow the ground: {} vs {y0}",
            b.pos.y
        );
    }
    // 마법은 그대로 흐른다.
    let mut w = split_yard(-2.5);
    w.enemies.clear();
    let b = first_bolt(&mut w);
    assert!(b.dir.y.abs() < 1e-4 && !b.def.is_shot());
    // 줄 위의 위·아래 적: 몸통으로 비스듬히 곧게 — 맞는다(0173이 지키던 것). 깊은 구덩이 너머의 적은 선 자리의 모서리에 가려
    // 곧은 줄이 닿지 않는다 — 그것이 곧은 탄의 참이다(미리보기도 모서리에서 끊긴다).
    for (far, tag) in [
        (-1.0, "one metre below"),
        (1.0, "up a one-metre ledge"),
        (0.0, "flat"),
    ] {
        let mut w = split_yard(far);
        w.set_weapon(weapons::Id::Crossbow);
        w.spawn_mob(vec3(0.0, far, -4.0));
        w.enemies[0].hp = 900;
        idle(&mut w);
        let b = first_bolt(&mut w);
        assert_eq!(
            b.dir.y > 1e-3,
            far > 0.0,
            "{tag}: pitched toward the body {:?}",
            b.dir
        );
        for _ in 0..60 {
            w.step(&Actions::default(), &t);
        }
        assert!(w.enemies[0].hp < 900, "{tag}");
    }
}

/// 0218: 미리보기는 진실하다 — 쇠뇌 볼트가 실제로 멈추는 수평 거리 = `shot_reach`, 수류탄이 실제로 터지는 자리 = `grenade_lands`.
#[test]
fn the_aim_previews_match_where_the_shot_stops_and_the_grenade_bursts() {
    let t = Tuning::default();
    let mut w = World::new("test", 40.0);
    w.set_weapon(weapons::Id::Crossbow);
    w.view_yaw = Some(0.0);
    // 앞 6m에 기둥 — 볼트는 거기서 멈춘다.
    let p0 = w.player.pos;
    w.obstacles.push(Aabb {
        min: vec3(p0.x - 1.0, 0.0, p0.z - 7.0),
        max: vec3(p0.x + 1.0, 3.0, p0.z - 6.0),
    });
    let face = w.player.facing_dir();
    let bolt = w.player.weapon.bolts().0;
    let said = w.shot_reach(face, bolt, &t);
    w.step(
        &Actions {
            cast: true,
            ..Default::default()
        },
        &t,
    );
    let mut last = None;
    for _ in 0..120 {
        if let Some(b) = w.bolts.first() {
            last = Some(b.pos);
        } else if last.is_some() {
            break;
        }
        w.step(&Actions::default(), &t);
    }
    let end = last.expect("the bolt flew");
    let went = vec2(end.x - p0.x, end.z - p0.z).length();
    assert!((5.5..6.2).contains(&said), "stops at the pillar: {said}");
    assert!((went - said).abs() < 0.8, "said {said}, went {went}");
    // 수류탄: 말한 자리에서 터진다.
    let mut w = World::new("test", 40.0);
    w.set_weapon(weapons::Id::Crossbow);
    w.view_yaw = Some(0.0);
    let g = w.player.weapon.def().grenade.unwrap();
    let to = w.player.pos + w.player.facing_dir() * g.drop;
    let said = w.grenade_lands(to).unwrap();
    let mut ev = w.step(
        &Actions {
            attack: true,
            ..Default::default()
        },
        &t,
    );
    for _ in 0..240 {
        ev.extend(w.step(&Actions::default(), &t));
    }
    let at = ev
        .iter()
        .find_map(|e| match e {
            Event::Boom { at } => Some(*at),
            _ => None,
        })
        .expect("it bursts");
    assert!(at.distance(said) < 0.05, "said {said:?}, burst {at:?}");
    let d = vec2(at.x - w.player.pos.x, at.z - w.player.pos.z).length();
    assert!(
        (2.6..3.6).contains(&d),
        "a little farther than before (2.2m): {d}"
    );
}

/// 0235: 수류탄·사격을 겨눈 채(쥔 조준) 걸으면 몸은 과녁을 보고 걷는 쪽은 따로다 — 렌더가 뒷걸음·다리 돌리기를 고르게
/// `faces_away`가 선다. 조준을 놓고 걸으면 몸이 걷는 쪽을 보니 서지 않는다.
#[test]
fn holding_an_aim_while_walking_marks_the_body_as_facing_away() {
    let t = Tuning::default();
    let mut w = World::new("test", 30.0);
    idle(&mut w);
    let aiming = Actions {
        move_dir: vec2(0.0, 1.0),
        aim: vec2(0.0, -1.0),
        ..Default::default()
    };
    for _ in 0..30 {
        w.step(&aiming, &t);
    }
    assert!(
        w.player.faces_away,
        "aiming one way while walking the other"
    );
    let back = w.player.facing_dir().dot(w.player.pos - w.player.prev);
    assert!(
        back < 0.0,
        "the body faces the aim, so this step goes backwards"
    );
    let walking = Actions {
        move_dir: vec2(0.0, 1.0),
        ..Default::default()
    };
    for _ in 0..30 {
        w.step(&walking, &t);
    }
    assert!(
        !w.player.faces_away,
        "no aim: the body turns to where it walks"
    );
}
