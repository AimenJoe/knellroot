//! 적: 잔불 떨구기, 종의 버릇(등딱지·꼬투리·청소자), 보스 2단계·종·울림 고리·조각, 알아차림과 끈, 등급·엘리트, 돌진 띠.
use super::*;

/// 길을 건너는 순간: 끌려오던 잔불과 끌릴 거리 안의 잔불은 손에 들어오고, 그 밖에 두고 온 것은 바닥에 남는다.
#[test]
fn crossing_a_passage_gathers_the_embers_within_reach_and_leaves_the_far_ones() {
    let mut w = World::new("t", 20.0);
    w.player.pos = Vec3::ZERO;
    let at = w.player.pos;
    let near = crate::ember::scatter(at + vec3(3.0, 0.0, 0.0), 30, 1);
    let far_at = at + vec3(crate::tuning::EMBER_MAGNET_R + 8.0, 0.0, 0.0);
    let mut far = crate::ember::scatter(far_at, 20, 2);
    // 먼 것 가운데 하나는 이미 끌려오는 중이다 — 멀어도 손에 들어온다.
    far[0].pulled = true;
    let pulled = far[0].value;
    w.drops.extend(near);
    w.drops.extend(far);
    let before = w.embers;
    assert_eq!(w.gather_embers(), 30 + pulled);
    assert_eq!(w.embers, before + 30 + pulled);
    assert_eq!(
        w.drops.iter().map(|d| d.value).sum::<u32>(),
        20 - pulled,
        "what was left out of reach stays on the ground"
    );
    assert_eq!(w.gather_embers(), 0, "once");
}

#[test]
fn a_fallen_enemy_drops_its_embers_once_and_they_come_to_the_player() {
    let mut w = World::new("t", 20.0);
    w.player.pos = Vec3::ZERO;
    let i = w.spawn(crate::species::Kind::Thorn, vec3(3.0, 0.0, 0.0));
    w.enemies[i].hp = 0;
    w.enemies[i].state = crate::enemy::EState::Dead;
    let t = crate::tuning::Tuning::default();
    let a = Actions::default();
    let mut picked = 0;
    for _ in 0..180 {
        for e in w.step(&a, &t) {
            if let Event::Ember { value } = e {
                picked += value;
            }
        }
    }
    let want = crate::species::def(crate::species::Kind::Thorn).embers;
    assert_eq!(picked, want, "every piece reaches the player");
    assert_eq!(w.embers, want);
    assert!(w.drops.is_empty());
    assert!(w.enemies[i].dropped, "dropped once, not every tick");
}

/// 0120 → 0289 3: 등딱지짐승 — 앞에서 친 평타는 막힌다(한 눈금 `SHELL_CHIP` + 자세 피해, 튕기지 않는다 — 방랑자는 튀지 않고
/// 콤보가 잇는다), 뒤에서 친 평타·앞에서 친 강타는 제대로 들어간다.
#[test]
fn a_shellback_takes_a_chip_from_the_front_without_bouncing_the_combo() {
    let t = Tuning::default();
    // (잃은 체력, 등딱지 사건, 방랑자가 튀었나, 자세 막대).
    let hit = |facing: f32, heavy: bool| {
        let mut w = World::new("test", 20.0);
        w.player.facing = std::f32::consts::PI; // -z = 앞
        let i = w.spawn(Kind::Shell, vec3(0.0, 0.0, -1.5));
        w.enemies[i].facing = facing;
        idle(&mut w);
        let hp = w.enemies[i].hp;
        let mut ev = w.step(
            &Actions {
                attack: true,
                attack_held: heavy,
                ..Default::default()
            },
            &t,
        );
        let mut recoiled = false;
        for _ in 0..90 {
            w.player.stamina = 100.0;
            let hold = Actions {
                attack_held: heavy
                    && !matches!(w.player.state, PState::Charging { t: e } if e > 0.8),
                ..Default::default()
            };
            ev.extend(w.step(&hold, &t));
            w.enemies[i].facing = facing;
            recoiled |= matches!(w.player.state, PState::Recoil { .. });
            // 강타를 모으는 첫 평타도 앞이면 한 눈금 — 강타가 든 뒤까지 본다.
            let past = if heavy { crate::tuning::SHELL_CHIP } else { 0 };
            if w.enemies[i].hp < hp - past {
                break;
            }
        }
        let deflected = ev.iter().any(|e| matches!(e, Event::Deflect { .. }));
        (
            hp - w.enemies[i].hp,
            deflected,
            recoiled,
            w.enemies[i].stance.poise,
        )
    };
    let (lost, clang, recoiled, poise) = hit(0.0, false);
    assert_eq!(lost, crate::tuning::SHELL_CHIP, "front light: a chip");
    assert!(
        clang && !recoiled,
        "the shell rings, the wanderer does not bounce"
    );
    assert!(poise > 0.0, "the blow builds its posture");
    let back = hit(std::f32::consts::PI, false);
    assert!(back.0 >= 10, "light from behind lands: {}", back.0);
    assert!(!back.1, "no shell from behind");
    assert!(
        hit(0.0, true).0 > 2 * crate::tuning::SHELL_CHIP,
        "a heavy from the front lands in full"
    );
}

/// 0289 3: 앞에서 평타를 거듭 넣으면 콤보는 끊기지 않고 등딱지짐승의 자세가 무너진다 — 휘청이는 동안은 앞도 막지 못한다. 문지기의
/// 껍질(이끼 덮인 문지기 · 전환)은 그대로 튕긴다.
#[test]
fn mashing_a_shellbacks_front_breaks_its_stance_without_a_bounce() {
    let t = Tuning::default();
    let mut w = World::new("test", 20.0);
    w.unhurt = true;
    w.player.facing = std::f32::consts::PI;
    let i = w.spawn(Kind::Shell, vec3(0.0, 0.0, -1.6));
    let (mut broke, mut recoiled) = (false, false);
    for tick in 0..60 * 8 {
        w.player.stamina = 100.0;
        w.enemies[i].facing = 0.0;
        let ev = w.step(
            &Actions {
                attack: tick % 2 == 0,
                ..Default::default()
            },
            &t,
        );
        recoiled |= matches!(w.player.state, PState::Recoil { .. });
        if ev.iter().any(|e| matches!(e, Event::Break { .. })) {
            broke = true;
            assert!(
                !w.enemies[i].guards(Vec3::Z),
                "a broken stance guards nothing"
            );
            break;
        }
    }
    assert!(broke && !recoiled, "broke {broke}, recoiled {recoiled}");
    // 문지기의 껍질은 그대로 튕긴다.
    let mut w = World::new("test", 20.0);
    w.player.facing = std::f32::consts::PI;
    let b = w.spawn(Kind::Mossward, vec3(0.0, 0.0, -2.4));
    w.enemies[b].atk = Atk::Shell;
    w.enemies[b].state = EState::Tele { t: 0.0 };
    w.enemies[b].facing = 0.0;
    let hp = w.enemies[b].hp;
    let mut recoiled = false;
    w.step(
        &Actions {
            attack: true,
            ..Default::default()
        },
        &t,
    );
    for _ in 0..30 {
        w.enemies[b].state = EState::Tele { t: 0.1 };
        w.enemies[b].facing = 0.0;
        w.step(&Actions::default(), &t);
        recoiled |= matches!(w.player.state, PState::Recoil { .. });
    }
    assert!(
        recoiled && w.enemies[b].hp == hp,
        "the warden's shell still bounces"
    );
}

/// 0120: 꼬투리는 가까이 오면 깡충 물러나고(다시 뛰기까지 쉼), 청소자는 보여도 먹기만 하다가(체력이 찬다) 맞으면 싸운다.
#[test]
fn pods_hop_away_and_scavengers_ignore_you_until_struck() {
    let t = Tuning::default();
    let mut w = World::new("test", 30.0);
    let i = w.spawn(Kind::Pod, vec3(0.0, 0.0, -2.0));
    w.step(&Actions::default(), &t);
    assert!(w.enemies[i].hop.is_some(), "too close: hop");
    for _ in 0..40 {
        w.step(&Actions::default(), &t);
    }
    assert!(
        w.enemies[i].pos.z < -4.0,
        "landed farther: {:?}",
        w.enemies[i].pos
    );
    assert!(w.enemies[i].hop_cd > 0.0);

    let mut w = World::new("test", 30.0);
    let s = w.spawn(Kind::Husk, vec3(0.0, 0.0, -4.0));
    w.enemies[s].place(0.0);
    w.enemies[s].docile = true;
    w.enemies[s].hp = 10;
    let steps = (crate::tuning::EAT_TIME * 2.2 / TICK_DT) as usize;
    for _ in 0..steps {
        w.step(&Actions::default(), &t);
    }
    assert_eq!(w.enemies[s].state, EState::Idle, "seen but not chased");
    assert_eq!(
        w.enemies[s].hp, 30,
        "ate back to full, one old point a bite"
    );
    w.enemies[s].hurt = 0.15;
    w.step(&Actions::default(), &t);
    assert_eq!(w.enemies[s].state, EState::Chase, "struck: fights");
}

/// 0242(사장 설문 2-3): 청소자는 제자리에 박혀 서 있지 않는다 — 먹다가 둘레 `GRAZE_R` 안의 다른 자리로 옮겨 가고, 그래도 덤비지 않는다.
#[test]
fn a_scavenger_shuffles_between_feeding_spots_near_home_without_fighting() {
    use crate::tuning::{GRAZE_R, GRAZE_STAY};
    let t = Tuning::default();
    let mut w = World::new("test", 30.0);
    let home = vec3(0.0, 0.0, -6.0);
    let s = w.spawn(Kind::Husk, home);
    w.enemies[s].place(0.0);
    w.enemies[s].docile = true;
    let mut spots = 0;
    let mut last = w.enemies[s].pos;
    for _ in 0..(GRAZE_STAY * 5.0 / TICK_DT) as usize {
        w.step(&Actions::default(), &t);
        let p = w.enemies[s].pos;
        let off = vec3(p.x - home.x, 0.0, p.z - home.z).length();
        assert!(off <= GRAZE_R + 0.05, "stays near home: {off}");
        if (p - last).length() > 0.3 {
            spots += 1;
            last = p;
        }
        assert_eq!(w.enemies[s].state, EState::Idle, "still does not fight");
    }
    assert!(spots >= 2, "moved between spots: {spots}");
}

/// 0133: 2단계 전환 — 맞아도 피해가 없고, 터지는 틱에 가까운 방랑자를 밀어낸다(피해 없이 튕긴 꼴로).
#[test]
fn a_boss_rise_takes_no_damage_and_its_burst_pushes_you_back_unhurt() {
    let t = Tuning::default();
    let mut w = World::new("test", 40.0);
    let b = w.spawn(Kind::Warden, vec3(0.0, 0.0, -2.6));
    w.enemies[b].hp = w.enemies[b].max_hp / 2;
    w.player.hp = 90;
    w.step(&Actions::default(), &t);
    assert!(w.enemies[b].rising());
    let hp = w.enemies[b].hp;
    let start = w.player.pos;
    let mut pushed = false;
    for _ in 0..(crate::tuning::RISE_TIME / TICK_DT) as usize {
        // 줄곧 쳐도(맞는 자리) 깎이지 않는다.
        w.step(
            &Actions {
                attack: true,
                ..Default::default()
            },
            &t,
        );
        if w.enemies[b].rising() {
            assert!(w.enemies[b].hp >= hp, "no damage during the rise");
        }
        pushed |=
            matches!(w.player.state, PState::Recoil { .. }) && w.player.pos.distance(start) > 0.05;
    }
    assert!(pushed, "the burst pushes the wanderer");
    assert_eq!(w.player.hp, 90, "the burst does not hurt");
    // 튕길 때마다의 히트스톱만큼 늦게 끝난다.
    for _ in 0..90 {
        w.step(&Actions::default(), &t);
    }
    assert!(!w.enemies[b].rising() && w.enemies[b].roused);
}

/// 0133: 종이 떨어진 자리의 고리는 뛰면 넘는다(떨어지는 순간의 원판은 아니다).
#[test]
fn the_hurled_bells_ring_is_cleared_by_a_jump() {
    let t = Tuning::default();
    let run = |jump: bool| -> i32 {
        let mut w = World::new("test", 40.0);
        let b = w.spawn(Kind::Bellkeeper, vec3(0.0, 0.0, -9.0));
        w.enemies[b].roused = true;
        w.enemies[b].atk = Atk::Hurl;
        w.enemies[b].plant_at = Some(vec3(0.0, 0.0, -4.0));
        w.enemies[b].state = EState::Wave { t: 0.0 };
        w.player.hp = 990;
        let hp = w.player.hp;
        for _ in 0..200 {
            w.player.hurt.left = 0.0;
            w.player.state = PState::Idle;
            if jump {
                w.player.air = 2.0;
            }
            w.step(&Actions::default(), &t);
            if !matches!(w.enemies[b].state, EState::Wave { .. }) {
                w.enemies[b].state = EState::Recover { t: -1000.0 };
            }
        }
        hp - w.player.hp
    };
    assert_eq!(run(false), 10, "the ring from the landing hits once");
    assert_eq!(run(true), 0, "jumped over");
}

/// 0125: 울림 고리는 고리마다 한 번씩 친다(반 아래면 하나 더) — 뛰면 넘고, 고리가 닿지 않는 멀리에서는 맞지 않는다.
#[test]
fn toll_rings_hit_once_each_and_a_jump_clears_them() {
    let t = Tuning::default();
    let run = |dist: f32, jump: bool, roused: bool| -> i32 {
        let mut w = World::new("test", 40.0);
        let b = w.spawn(Kind::Bellkeeper, vec3(0.0, 0.0, -dist));
        w.enemies[b].roused = roused;
        w.enemies[b].atk = Atk::Toll;
        w.enemies[b].state = EState::Wave { t: 0.0 };
        w.player.hp = 990;
        let hp = w.player.hp;
        for _ in 0..240 {
            w.player.hurt.left = 0.0;
            w.player.state = PState::Idle;
            if jump {
                w.player.air = 2.0;
            }
            w.step(&Actions::default(), &t);
            if !matches!(w.enemies[b].state, EState::Wave { .. }) {
                w.enemies[b].state = EState::Recover { t: -1000.0 };
            }
        }
        hp - w.player.hp
    };
    assert_eq!(run(3.0, false, false), 20, "two rings, one hit each");
    assert_eq!(run(3.0, false, true), 30, "roused: a third ring");
    assert_eq!(run(3.0, true, false), 0, "jumping clears every ring");
    assert_eq!(run(12.0, false, false), 0, "beyond the rings' reach");
}

/// 0125: 종 조각은 부채꼴(셋, 반 아래 다섯) — 앞에서 패링하면 종지기에게 되돌아가 깎고, 그냥 맞으면 아프다.
#[test]
fn a_parried_shard_flies_back_and_cuts_the_bellkeeper() {
    let t = Tuning::default();
    let shot = |w: &mut World, b: usize| {
        w.shards.push(Shard {
            pos: vec3(0.0, 1.1, -1.6),
            dir: vec3(0.0, 0.0, 1.0),
            went: 0.0,
            reflected: false,
            from: b,
        });
    };
    // 부채꼴: 휘두르는 첫 틱에 조각 수만큼.
    let mut w = World::new("test", 40.0);
    let b = w.spawn(Kind::Bellkeeper, vec3(0.0, 0.0, -8.0));
    w.enemies[b].atk = Atk::Shards;
    w.enemies[b].state = EState::Swing { t: 0.0 };
    w.step(&Actions::default(), &t);
    assert_eq!(w.shards.len(), 3);
    let mut w = World::new("test", 40.0);
    let b = w.spawn(Kind::Bellkeeper, vec3(0.0, 0.0, -8.0));
    w.enemies[b].roused = true;
    w.enemies[b].atk = Atk::Shards;
    w.enemies[b].state = EState::Swing { t: 0.0 };
    w.step(&Actions::default(), &t);
    assert_eq!(w.shards.len(), 5, "roused: two more");

    // 패링 → 되받아치기.
    let mut w = World::new("test", 40.0);
    let b = w.spawn(Kind::Bellkeeper, vec3(0.0, 0.0, -8.0));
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
    assert_eq!(w.player.hp, w.player.max_hp, "unhurt");
    assert_eq!(w.enemies[b].hp, hp - crate::tuning::SHARD_REFLECT_DAMAGE);
    assert!(w.shards.is_empty());

    // 패링 없이: 맞는다.
    let mut w = World::new("test", 40.0);
    let b = w.spawn(Kind::Bellkeeper, vec3(0.0, 0.0, -8.0));
    idle(&mut w);
    let hp = w.player.hp;
    shot(&mut w, b);
    for _ in 0..30 {
        w.step(&Actions::default(), &t);
        idle(&mut w);
    }
    assert_eq!(w.player.hp, hp - 10);
    assert!(w.shards.is_empty());
}

/// 0125(KB ranged-boss-for-melee-player): 종지기가 쓰러지면 날던 조각도 사라진다 — 이긴 뒤에 맞지 않게.
#[test]
fn shards_vanish_when_the_bellkeeper_falls() {
    let t = Tuning::default();
    let mut w = World::new("test", 40.0);
    let b = w.spawn(Kind::Bellkeeper, vec3(0.0, 0.0, -8.0));
    w.enemies[b].atk = Atk::Shards;
    w.enemies[b].state = EState::Swing { t: 0.0 };
    w.step(&Actions::default(), &t);
    assert!(!w.shards.is_empty());
    w.enemies[b].state = EState::Dead;
    let hp = w.player.hp;
    for _ in 0..60 {
        w.step(&Actions::default(), &t);
    }
    assert!(w.shards.is_empty());
    assert_eq!(w.player.hp, hp);
}

/// 0113 알아차림: 제자리의 적은 시야 안(벽 너머 빼고)에 들면 쫓고, 벽 너머라도 아주 가까우면(발소리) 쫓는다.
#[test]
fn placed_enemies_notice_by_sight_but_not_through_walls_unless_close() {
    let t = Tuning::default();
    let notices = |at: Vec3, wall: bool| {
        let mut w = World::new("test", 30.0);
        if wall {
            w.obstacles.push(Aabb {
                min: vec3(-3.0, 0.0, -1.2),
                max: vec3(3.0, 3.0, -0.8),
            });
        }
        let i = w.spawn(Kind::Husk, at);
        w.enemies[i].place(0.0);
        w.step(&Actions::default(), &t);
        w.enemies[i].state != EState::Idle
    };
    assert!(notices(vec3(0.0, 0.0, -7.0), false), "in sight");
    assert!(!notices(vec3(0.0, 0.0, -7.0), true), "behind a wall");
    assert!(notices(vec3(0.0, 0.0, -2.5), true), "heard up close");
    assert!(
        !notices(vec3(0.0, 0.0, -SIGHT_RANGE - 2.0), false),
        "too far"
    );
}

/// 0113: 맞으면 깨고, 깨면 곁(`ALERT_RADIUS`)의 동료도 깬다 — 먼 것은 그대로.
#[test]
fn a_hit_wakes_the_enemy_and_its_close_friends() {
    let t = Tuning::default();
    let mut w = World::new("test", 40.0);
    let spots = [
        vec3(0.0, 0.0, -20.0),
        vec3(2.0, 0.0, -21.0),
        vec3(0.0, 0.0, -32.0),
    ];
    for at in spots {
        let i = w.spawn(Kind::Husk, at);
        w.enemies[i].place(0.0);
    }
    w.enemies[0].hurt = 0.15;
    w.step(&Actions::default(), &t);
    let st: Vec<_> = w.enemies.iter().map(|e| e.state).collect();
    assert_ne!(st[0], EState::Idle);
    assert_ne!(st[1], EState::Idle, "the friend next to it");
    assert_eq!(st[2], EState::Idle, "the far one sleeps on");
}

/// 0113: 제자리에서 끈보다 멀어지고 플레이어도 멀면 돌아가고, 닿으면 가득 찬 채 제 일로.
#[test]
fn a_leashed_enemy_walks_home_and_heals() {
    let t = Tuning::default();
    let mut w = World::new("test", 60.0);
    let home = vec3(0.0, 0.0, -30.0);
    let i = w.spawn(Kind::Husk, home);
    w.enemies[i].place(0.0);
    w.enemies[i].notice();
    w.enemies[i].pos = vec3(0.0, 0.0, -30.0 + crate::tuning::LEASH_RANGE + 2.0);
    w.enemies[i].hp = 10;
    w.player.pos = vec3(0.0, 0.0, 20.0);
    w.step(&Actions::default(), &t);
    assert_eq!(w.enemies[i].state, EState::Return);
    for _ in 0..60 * 15 {
        w.step(&Actions::default(), &t);
        if w.enemies[i].state == EState::Idle {
            break;
        }
    }
    let e = &w.enemies[i];
    assert_eq!(e.state, EState::Idle);
    assert!(e.pos.distance(home) < 0.5);
    assert_eq!(e.hp, e.max_hp, "full again at home");
}

/// 0338(사장 2026-12-08 "제자리로 갈때까지 체력을 회복하며(무적) 제자리로 돌아간 후에 다시 어그로"): 돌아가는 적은 제자리에
/// 닿을 때까지 싸움 밖이다 — 곁에서 쳐도 맞지 않고(같은 자리의 쫓는 적은 맞는다), 걷는 동안 체력이 차오르고, 방랑자가 곁에
/// 있어도 · 맞은 표시가 서도 알아차리지 않는다. 락온하고 있었으면 풀린다. 닿은 다음 틱부터 다시 알아차린다.
#[test]
fn a_returning_enemy_cannot_be_hit_or_baited_until_it_is_home() {
    let t = Tuning::default();
    let far = crate::tuning::LEASH_RANGE + 6.0;
    // (돌아가는 적인가) → 방랑자가 곁에서 한 번 휘두른 뒤의 (월드, 적, 락온이 풀렸나).
    let swing_at = |returning: bool| {
        let mut w = World::new("test", 80.0);
        let home = vec3(0.0, 0.0, -30.0);
        let at = home + vec3(0.0, 0.0, far);
        let i = w.spawn(Kind::Husk, at);
        // 견줄 적은 선 자리가 제자리라 끈을 넘지 않는다 — 그대로 쫓는다.
        w.enemies[i].home = Some((if returning { home } else { at }, 0.0));
        w.enemies[i].state = EState::Chase;
        w.enemies[i].hp = 20;
        w.player.pos = at + vec3(0.0, 0.0, 1.2);
        w.player.facing = std::f32::consts::PI;
        w.lock = Some(i);
        let mut lost = false;
        for k in 0..45 {
            let a = Actions {
                attack: k == 2,
                ..Default::default()
            };
            lost |= w.step(&a, &t).contains(&Event::LockLost);
        }
        (w, i, lost)
    };
    let (w, i, lost) = swing_at(false);
    assert!(
        w.enemies[i].hp < 20,
        "a chasing foe is hit: {}",
        w.enemies[i].hp
    );
    assert!(!lost && w.lock == Some(i));
    let (mut w, i, lost) = swing_at(true);
    let e = &w.enemies[i];
    assert_eq!(e.state, EState::Return);
    assert!(e.retreating() && !e.active() && !e.lockable() && !e.fighting());
    assert!(e.hp > 20 && e.hp < e.max_hp, "mending on the way: {}", e.hp);
    assert!(
        lost && w.lock.is_none(),
        "the lock lets go of a foe out of the fight"
    );
    // 방랑자가 제자리 곁(끈 안 · 시야 안)에 먼저 가 서 있고 맞은 표시까지 서도, 닿기 전에는 돌아가기만 한다.
    let home = w.enemies[i].home.unwrap().0;
    w.player.pos = home + vec3(2.0, 0.0, 0.0);
    let mut arrived = None;
    for k in 0..60 * 20 {
        if w.enemies[i].state == EState::Return {
            w.enemies[i].hurt = 0.15;
        }
        w.step(&Actions::default(), &t);
        let e = &w.enemies[i];
        if arrived.is_none() && e.state != EState::Return {
            assert_eq!(e.state, EState::Idle, "home first");
            assert_eq!(e.hp, e.max_hp, "whole at home");
            assert!(e.pos.distance(home) < 0.5);
            arrived = Some(k);
        }
        if arrived.is_some_and(|at| k > at) {
            break;
        }
    }
    assert!(arrived.is_some(), "it got home");
    assert_eq!(
        w.enemies[i].state,
        EState::Chase,
        "and only then notices the wanderer standing there"
    );
}

/// 0338: 길이 막혀 `RETURN_GIVE_S`가 지나도록 제자리에 못 닿은 적은 제자리에 선다 — 맞지 않는 몸이 길에 남지 않는다.
#[test]
fn a_returning_enemy_that_cannot_get_home_is_put_there() {
    let home = vec3(4.0, 0.0, -2.0);
    let mut en = crate::enemy::Enemy::new(Kind::Husk, home);
    en.place(0.0);
    en.pos = home + vec3(0.0, 0.0, 30.0);
    en.give_up();
    // 길이 없다: 갈 곳(`way`)이 늘 지금 자리다.
    let ticks = (crate::tuning::RETURN_GIVE_S / TICK_DT) as usize + 2;
    for _ in 0..ticks {
        en.way = Some(en.pos);
        en.tick(home + vec3(50.0, 0.0, 0.0), TICK_DT);
    }
    assert_eq!(en.state, EState::Idle);
    assert!(en.pos.distance(home) < 0.5 && en.hp == en.max_hp);
}

/// 0338: 싸움 밖은 "돌아가는 싸우는 적"뿐이다 — 달아나는 이끼먹이는 같은 `Return` 상태를 쓰지만 싸움 밖이 아니라 맞는다.
/// 그리고 숄더뷰 시선 따라가기를 막는 "싸우는 적"은 깨어 있는 적만이다(졸고 있는 · 돌아가는 · 싸우지 않는 것은 아니다).
#[test]
fn only_a_fighter_walking_home_is_out_of_the_fight() {
    let mut husk = crate::enemy::Enemy::new(Kind::Husk, Vec3::ZERO);
    husk.place(0.0);
    assert!(
        husk.active() && !husk.fighting(),
        "idle: hittable, not a fight"
    );
    husk.state = EState::Chase;
    assert!(husk.active() && husk.fighting());
    husk.give_up();
    assert!(husk.retreating() && !husk.active() && !husk.fighting());
    let mut grazer = crate::enemy::Enemy::new(Kind::Mossgrazer, Vec3::ZERO);
    grazer.place(0.0);
    grazer.state = EState::Return;
    assert!(!grazer.retreating() && grazer.active() && !grazer.fighting());
}

/// 0112 남는: 쓰러진 자리에 고리가 남고 `ELITE_LINGER_DELAY` 뒤 둘레를 친다 — 안이면 맞고, 밖이면 안 맞는다.
/// 0112·0116 T3: 등급 2 잡몹은 체력 ×1.5(옛 눈금으로 올림 — 잔재 30 → 50, 가시짐승 20 → 30, 0158 N0)·자세 ×1.3(커진 체력 몫에 더해)·
/// 잔불 ×1.3(올림, 0123), 한 대는 10 그대로 — 등급 3부터 20. 예고 길이는 같다.
#[test]
fn tier_two_mobs_are_sturdier_and_richer_but_hit_and_tell_the_same() {
    use crate::species::Kind;
    let t = Tuning::default();
    let make = |kind: Kind, tier: u8| {
        let mut w = World::new("test", 20.0);
        let i = w.spawn(kind, vec3(0.0, 0.0, -3.0));
        w.enemies[i].set_tier(tier);
        w
    };
    let (husk1, husk2) = (make(Kind::Husk, 1), make(Kind::Husk, 2));
    assert_eq!((husk1.enemies[0].max_hp, husk2.enemies[0].max_hp), (30, 50));
    assert_eq!(make(Kind::Thorn, 2).enemies[0].max_hp, 30);
    // 자세는 눈금을 옮기지 않았다: 체력 50 = 옛 다섯 칸 몫.
    let base = t[P::PoiseBase] + 5.0 * t[P::PoisePerHp];
    assert!((poise_max(&husk2.enemies[0], &t) - base * 1.3).abs() < 1e-3);
    // 잔불: 쓰러뜨려 떨군 값.
    let drop = |mut w: World| {
        w.enemies[0].hp = 0;
        w.enemies[0].state = EState::Dead;
        w.step(&Actions::default(), &t);
        w.drops.iter().map(|d| d.value).sum::<u32>()
    };
    // 0123: 잔재 1·가시짐승 2 × 1.3(올림) = 2·3.
    assert_eq!(drop(make(Kind::Husk, 2)), 2);
    assert_eq!(drop(make(Kind::Thorn, 2)), 3);
    // 보스는 등급을 받지 않는다.
    let mut w = World::new("test", 20.0);
    let b = w.spawn(Kind::Warden, vec3(0.0, 0.0, -3.0));
    let hp = w.enemies[b].max_hp;
    w.enemies[b].set_tier(2);
    assert_eq!((w.enemies[b].max_hp, w.enemies[b].tier), (hp, 1));
    // 한 대: 등급 2까지 `MOB_BLOW`, 등급 3부터 두 배(0112 → 0289 1 — 잡몹은 한 눈금의 일곱 할).
    let mob = crate::tuning::MOB_BLOW;
    for (tier, want) in [(2u8, mob), (crate::tuning::TIER_HEAVY_HITS, 2 * mob)] {
        let mut w = World::new("test", 20.0);
        let i = w.spawn(Kind::Husk, vec3(0.6, 0.0, 0.0));
        w.enemies[i].set_tier(tier);
        let before = w.player.hp;
        for _ in 0..240 {
            w.step(&Actions::default(), &t);
            if w.player.hp < before {
                break;
            }
        }
        assert_eq!(before - w.player.hp, want, "tier {tier}");
    }
}

/// 엘리트는 잔불을 × `ELITE_EMBERS`, 굳은 엘리트의 자세 막대는 × `ELITE_HARD_POISE`.
#[test]
fn a_lingering_elite_leaves_a_ring_that_bursts_after_a_beat() {
    let t = Tuning::default();
    for (dist, hurt) in [(1.5, true), (ELITE_LINGER_RADIUS + 1.5, false)] {
        let mut w = World::new("test", 20.0);
        let i = w.spawn(Kind::Husk, vec3(dist, 0.0, 0.0));
        w.enemies[i].make_elite(Affix::Lingering);
        w.enemies[i].state = EState::Dead;
        w.step(&Actions::default(), &t);
        assert_eq!(w.lingers.len(), 1);
        let hp = w.player.hp;
        let mut burst = false;
        for _ in 0..((ELITE_LINGER_DELAY / TICK_DT) as usize + 5) {
            burst |= w
                .step(&Actions::default(), &t)
                .iter()
                .any(|e| matches!(e, Event::Boom { .. }));
        }
        assert!(burst && w.lingers.is_empty());
        assert_eq!(w.player.hp < hp, hurt, "at {dist} m");
    }
}

/// 0392 6절: 성질을 둘 겹친 엘리트는 두 규칙을 다 따른다 — 갈라지고 남는 것은 쓰러진 자리에 고리도 남기고 작은 것 둘로도 갈라진다
/// (작은 것은 엘리트가 아니다 — 성질을 물려받지 않는다), 잔불은 성질 하나짜리와 같다. 굳은 칸이 둘째여도 자세 막대가 늘고,
/// 부르는 칸이 둘째여도 맞으면 부르기 시작한다.
#[test]
fn an_elite_with_two_affixes_follows_both() {
    use crate::tuning::ELITE_EMBERS;
    let t = Tuning::default();
    let mut w = World::new("test", 20.0);
    let i = w.spawn(Kind::Husk, vec3(8.0, 0.0, 0.0));
    w.enemies[i].make_elite(Affix::Splitting);
    w.enemies[i].make_elite(Affix::Lingering);
    w.enemies[i].place(0.0);
    w.enemies[i].state = EState::Dead;
    let ev = w.step(&Actions::default(), &t);
    assert!(ev.iter().any(|e| matches!(e, Event::Split { .. })));
    assert_eq!(w.lingers.len(), 1, "the ring stays where it fell");
    assert_eq!(w.enemies.len(), 3, "and two small ones join");
    for kid in &w.enemies[1..] {
        assert!(kid.brood && kid.affixes().count() == 0);
    }
    let plain = Enemy::new(Kind::Husk, Vec3::ZERO);
    let got: u32 = w.drops.iter().map(|d| d.value).sum();
    assert_eq!(got, plain.ember_worth(1.0) * ELITE_EMBERS, "paid once");

    let mut one = Enemy::new(Kind::Shell, Vec3::ZERO);
    one.make_elite(Affix::Repeating);
    let mut two = Enemy::new(Kind::Shell, Vec3::ZERO);
    two.make_elite(Affix::Repeating);
    two.make_elite(Affix::Hardened);
    assert!((poise_max(&two, &t) - poise_max(&one, &t) * ELITE_HARD_POISE).abs() < 1e-4);

    let mut bell = Enemy::new(Kind::Repeater, Vec3::ZERO);
    bell.make_elite(Affix::Repeating);
    bell.make_elite(Affix::Calling);
    assert_eq!(bell.calling(), 0.0);
    bell.struck();
    assert!(bell.calling() > 0.0, "struck, it starts to call");
}

/// 0341: 갈라지는 엘리트가 쓰러지면 그 자리 양옆에 같은 종의 작은 것 둘 — 같은 등급 보통 개체 체력의 `SPLIT_HP`배, 몸 `SPLIT_SCALE`배.
/// 한 번 쉰 뒤 쫓고, 쓰러져도 잔불을 떨구지 않으며 다시 갈라지지 않는다. 어미의 잔불(엘리트 값)은 그대로다.
#[test]
fn a_splitting_elite_falls_into_two_small_ones_that_drop_nothing() {
    use crate::tuning::{ELITE_EMBERS, SPLIT_HP, SPLIT_SCALE};
    let t = Tuning::default();
    let mut w = World::new("test", 20.0);
    let i = w.spawn(Kind::Pod, vec3(6.0, 0.0, 0.0));
    w.enemies[i].set_tier(3);
    w.enemies[i].make_elite(Affix::Splitting);
    w.enemies[i].place(0.0);
    w.enemies[i].hit_by = 7;
    let mut plain = Enemy::new(Kind::Pod, Vec3::ZERO);
    plain.set_tier(3);
    w.enemies[i].state = EState::Dead;
    let ev = w.step(&Actions::default(), &t);
    assert!(ev.iter().any(|e| matches!(e, Event::Split { .. })));
    assert_eq!(w.enemies.len(), 3, "the fallen elite stays, two join");
    let mother: u32 = w.drops.iter().map(|d| d.value).sum();
    assert_eq!(mother, plain.ember_worth(1.0) * ELITE_EMBERS);
    for k in [1, 2] {
        let kid = &w.enemies[k];
        assert_eq!((kid.kind, kid.tier, kid.elite), (Kind::Pod, 3, None));
        assert!(kid.brood && kid.alive());
        assert_eq!(
            kid.max_hp,
            crate::tuning::scale_up(plain.max_hp, SPLIT_HP),
            "half a plain one of the same tier"
        );
        assert!((kid.radius - plain.radius * SPLIT_SCALE).abs() < 1e-5);
        assert!((kid.body_scale() - SPLIT_SCALE).abs() < 1e-6);
        assert!(
            matches!(kid.state, EState::Recover { .. }),
            "a breath first"
        );
        assert_eq!(
            kid.hit_by, 7,
            "the swing that felled the mother misses them"
        );
        assert_eq!(kid.home, w.enemies[i].home, "the same post and leash");
    }
    let side = (w.enemies[1].pos.x - 6.0) * (w.enemies[2].pos.x - 6.0);
    assert!(
        side < 0.0,
        "one to each side: {:?} {:?}",
        w.enemies[1].pos,
        w.enemies[2].pos
    );
    // 작은 것이 쓰러진다: 잔불 없음 · 다시 갈라지지 않음.
    w.drops.clear();
    w.enemies[1].state = EState::Dead;
    w.enemies[2].state = EState::Dead;
    let ev = w.step(&Actions::default(), &t);
    assert!(w.drops.is_empty() && w.enemies.len() == 3);
    assert!(!ev.iter().any(|e| matches!(e, Event::Split { .. })));
    assert_eq!(
        w.fallen().len(),
        2,
        "they still count as fallen (skills read this)"
    );
}

/// 0341: 부르는 엘리트는 맞으면 `CALL_WINDUP` 뒤에 둘레 `CALL_RADIUS`의 서 있는 적을 깨운다 — 곁의 동료 깨움(`ALERT_RADIUS`)이
/// 닿지 않는 먼 적까지. 반경 밖의 적은 그대로 서 있고, 한 번 부르면 `CALL_REST` 동안은 다시 맞아도 부르지 않는다.
#[test]
fn a_calling_elite_wakes_the_far_standing_ones_a_beat_after_it_is_struck() {
    use crate::tuning::{CALL_RADIUS, CALL_REST, CALL_WINDUP};
    let t = Tuning::default();
    let mut w = World::new("test", 40.0);
    // 부르는 것은 방랑자 쪽(원점)으로 걸어온다 — 그만큼 움직여도 안/밖이 갈리게 둔다. 둘 다 방랑자가 제 끈 안이다.
    let bell = w.spawn(Kind::Repeater, vec3(6.0, 0.0, 0.0));
    w.enemies[bell].make_elite(Affix::Calling);
    let near = w.spawn(Kind::Husk, vec3(6.0, 0.0, 10.0));
    let far = w.spawn(Kind::Husk, vec3(-12.0, 0.0, -6.0));
    for i in [near, far] {
        w.enemies[i].place(0.0);
        w.enemies[i].docile = true; // 보고 듣는 것으로는 깨지 않게 — 부름만 잰다.
    }
    assert!(
        CALL_RADIUS > ALERT_RADIUS * 2.0,
        "well past a friend's nudge"
    );
    w.enemies[bell].struck();
    w.enemies[bell].hurt = 0.0;
    let mut called_at = None;
    for n in 0..((CALL_WINDUP / TICK_DT) as usize + 5) {
        let ev = w.step(&Actions::default(), &t);
        if ev.iter().any(|e| matches!(e, Event::Call { .. })) {
            called_at = Some(n as f32 * TICK_DT);
            break;
        }
        assert_eq!(w.enemies[near].state, EState::Idle, "not before the call");
    }
    let at = called_at.expect("it calls");
    assert!((at - CALL_WINDUP).abs() < 0.05, "after the windup: {at}");
    assert_ne!(
        w.enemies[near].state,
        EState::Idle,
        "the far one inside the call wakes"
    );
    let d = w.enemies[far].pos.distance(w.enemies[bell].pos);
    assert!(
        d > CALL_RADIUS && d < CALL_RADIUS + 6.0,
        "just outside: {d}"
    );
    assert_eq!(w.enemies[far].state, EState::Idle, "outside the call stays");
    // 쉬는 동안은 다시 맞아도 부르지 않는다.
    w.enemies[bell].struck();
    assert_eq!(w.enemies[bell].calling(), 0.0);
    assert!(w.enemies[bell].call_rest > CALL_REST - 0.1);
}

/// 0341: 부르려는 동안 자세를 깨면(휘청) 부르지 못한다 — 쓰러뜨려도 같다. 끊긴 뒤에도 `CALL_REST`는 쉰다.
#[test]
fn a_staggered_or_fallen_caller_does_not_call() {
    use crate::tuning::CALL_WINDUP;
    let t = Tuning::default();
    for fell in [false, true] {
        let mut w = World::new("test", 40.0);
        let bell = w.spawn(Kind::Repeater, vec3(12.0, 0.0, 0.0));
        w.enemies[bell].make_elite(Affix::Calling);
        let husk = w.spawn(Kind::Husk, vec3(12.0, 0.0, 8.0));
        w.enemies[husk].place(0.0);
        w.enemies[husk].docile = true;
        w.enemies[bell].struck();
        w.enemies[bell].hurt = 0.0;
        for _ in 0..10 {
            w.step(&Actions::default(), &t);
        }
        assert!(w.enemies[bell].calling() > 0.0, "winding up");
        w.enemies[bell].state = if fell {
            EState::Dead
        } else {
            EState::Stagger { t: 0.0, dur: 1.0 }
        };
        let mut called = false;
        for _ in 0..((CALL_WINDUP / TICK_DT) as usize + 20) {
            called |= w
                .step(&Actions::default(), &t)
                .iter()
                .any(|e| matches!(e, Event::Call { .. }));
        }
        assert!(!called, "fell {fell}");
        assert_eq!(w.enemies[husk].state, EState::Idle, "fell {fell}");
        assert_eq!(w.enemies[bell].calling(), 0.0);
    }
}

#[test]
fn elites_drop_more_embers_and_hardened_ones_hold_their_poise() {
    let t = Tuning::default();
    let drop = |elite: Option<Affix>| {
        let mut w = World::new("test", 20.0);
        let i = w.spawn(Kind::Husk, vec3(6.0, 0.0, 0.0));
        if let Some(a) = elite {
            w.enemies[i].make_elite(a);
        }
        w.enemies[i].state = EState::Dead;
        w.step(&Actions::default(), &t);
        w.drops.iter().map(|d| d.value).sum::<u32>()
    };
    assert_eq!(
        drop(Some(Affix::Repeating)),
        drop(None) * crate::tuning::ELITE_EMBERS
    );
    let mut plain = Enemy::new(Kind::Husk, Vec3::ZERO);
    plain.make_elite(Affix::Repeating);
    let mut hard = Enemy::new(Kind::Husk, Vec3::ZERO);
    hard.make_elite(Affix::Hardened);
    assert!((poise_max(&hard, &t) - poise_max(&plain, &t) * ELITE_HARD_POISE).abs() < 1e-4);
}

/// 0076: 돌진 예고 띠 = 맞는 곳. 띠 가장자리 바로 안은 맞고 바로 밖은 안 맞는다(폭도 끝도).
#[test]
fn the_charge_lane_is_exactly_where_the_charge_hits() {
    let t = Tuning::default();
    // (옆 가장자리에서 바깥으로 m, 끝에서 앞으로 m — 둘 중 하나만, 둘 다 None이면 띠 가운데).
    for (side, along, hit) in [
        (None, None, true),
        (Some(-0.05), None, true),
        (Some(0.05), None, false),
        (None, Some(-0.05), true),
        (None, Some(0.05), false),
    ] {
        let mut w = World::new("test", 20.0);
        w.player.pos = vec3(0.0, 0.0, 0.0);
        let i = w.spawn(Kind::Thorn, vec3(0.0, 0.0, -6.5));
        // 예고가 굳을 때까지 돌리고 띠를 읽는다.
        let mut lane = None;
        for _ in 0..60 {
            w.step(&Actions::default(), &t);
            if let Some((_, TeleShape::Lane { len, w: lw })) = w.enemies[i].telegraph() {
                lane = Some((len, lw));
            }
            if matches!(w.enemies[i].state, EState::Charge { .. }) {
                break;
            }
        }
        let (len, lw) = lane.expect("a lane");
        // 플레이어를 띠 가장자리(옆) 또는 끝(앞)으로 옮겨 놓고 돌진을 맞는다.
        let en = &w.enemies[i];
        let f = en.facing_dir();
        let right = vec3(-f.z, 0.0, f.x);
        let at = match (side, along) {
            (Some(s), _) => en.pos + f * (len * 0.5) + right * (lw * 0.5 + s),
            (_, Some(a)) => en.pos + f * (len + a),
            _ => en.pos + f * (len * 0.5),
        };
        w.player.pos = at;
        w.player.prev = at;
        let mut got = false;
        for _ in 0..60 {
            let before = w.player.hp;
            w.step(&Actions::default(), &t);
            got |= w.player.hp < before;
            w.player.pos = at;
        }
        assert_eq!(got, hit, "side {side:?} along {along:?}: lane {len}×{lw}");
    }
}

/// 0076: 돌진은 기둥 앞에서 멈추고 예고 띠도 거기까지(띠가 기둥을 뚫고 그려지던 것).
#[test]
fn a_charge_stops_at_a_pillar_and_its_lane_says_so() {
    let t = Tuning::default();
    let mut w = World::new("test", 20.0);
    let i = w.spawn(Kind::Thorn, vec3(0.0, 0.0, -6.0));
    w.step(&Actions::default(), &t);
    assert!(matches!(w.enemies[i].state, EState::Tele { .. }));
    // 예고가 시작된 뒤 사이에 기둥이 생겼다(플레이어가 기둥 뒤로 숨은 것과 같다).
    w.obstacles.push(Aabb {
        min: vec3(-1.0, 0.0, -3.0),
        max: vec3(1.0, 3.0, -2.0),
    });
    w.step(&Actions::default(), &t);
    let Some((_, TeleShape::Lane { len, .. })) = w.enemies[i].telegraph() else {
        panic!("lane")
    };
    let room = 6.0 - 3.0 - w.enemies[i].radius;
    assert!(
        (len - (room + w.enemies[i].touch())).abs() < 0.1,
        "lane {len}"
    );
    for _ in 0..120 {
        w.step(&Actions::default(), &t);
    }
    assert!(
        w.enemies[i].pos.z < -3.0 + 0.01,
        "stopped before the pillar: {:?}",
        w.enemies[i].pos
    );
    assert_eq!(w.player.hp, w.player.max_hp, "never reached you");
}

/// 0216 W2: 등짐꾼의 자세가 처음 깨지면 짐이 깨진다(사건 하나) — 그 뒤로는 밀고 오지 못하고 느리다. 두 번째 깨짐은 사건이 없다.
#[test]
fn breaking_a_packbearers_posture_breaks_its_load() {
    let t = Tuning::default();
    let mut w = World::new("test", 20.0);
    let i = w.spawn(Kind::Packbearer, vec3(0.0, 0.0, -6.0));
    let max = poise_max(&w.enemies[i], &t);
    let mut ev = Vec::new();
    add_poise(&mut w.enemies[i], max * 0.5, None, &t, &mut ev);
    assert!(!w.enemies[i].load_lost, "half a bar is not enough");
    add_poise(&mut w.enemies[i], max, None, &t, &mut ev);
    assert!(w.enemies[i].load_lost);
    assert_eq!(
        ev.iter()
            .filter(|e| matches!(e, Event::LoadBreak { .. }))
            .count(),
        1
    );
    // 다시 깨져도 짐은 하나뿐.
    w.enemies[i].stance.lock = 0.0;
    let mut ev = Vec::new();
    add_poise(&mut w.enemies[i], max * 2.0, None, &t, &mut ev);
    assert!(!ev.iter().any(|e| matches!(e, Event::LoadBreak { .. })));
    // 다른 종은 짐이 없다.
    let j = w.spawn(Kind::Husk, vec3(4.0, 0.0, -6.0));
    let mut ev = Vec::new();
    add_poise(&mut w.enemies[j], 999.0, None, &t, &mut ev);
    assert!(!w.enemies[j].load_lost && !ev.iter().any(|e| matches!(e, Event::LoadBreak { .. })));
}

/// 0216 W2: 짐을 잃은 등짐꾼은 `LOAD_LOST_SPEED`만큼 느리게 쫓는다.
#[test]
fn a_packbearer_without_its_load_walks_slower() {
    let t = Tuning::default();
    let walked = |lost: bool| {
        let mut w = World::new("test", 20.0);
        let i = w.spawn(Kind::Packbearer, vec3(0.0, 0.0, -1.5));
        w.enemies[i].load_lost = lost;
        // 붙어 있으면 내려치기 — 멀리(돌진 거리 밖) 두고 걸어오는 것을 잰다.
        w.enemies[i].pos = vec3(0.0, 0.0, -14.0);
        w.enemies[i].prev = w.enemies[i].pos;
        for _ in 0..30 {
            w.step(&Actions::default(), &t);
        }
        14.0 + w.enemies[i].pos.z
    };
    let (full, light) = (walked(false), walked(true));
    assert!(full > 0.3, "it walks: {full}");
    assert!(
        (light / full - crate::tuning::LOAD_LOST_SPEED).abs() < 0.08,
        "{full} → {light}"
    );
}

/// 0269: 적의 공격이 풀린 틱에 월드가 `Event::EnemyStrike`를 낸다 — 빗나가도(방랑자가 멀다), 몸의 자리·바라보는 쪽·꼴과 함께.
#[test]
fn a_swing_that_misses_still_tells_the_app_where_it_landed() {
    let t = Tuning::default();
    let mut w = World::new("test", 20.0);
    w.spawn_mob(vec3(0.0, 0.0, -8.0));
    let en = &mut w.enemies[0];
    en.facing = 0.0;
    en.atk = Atk::Smash;
    en.state = EState::Swing { t: 0.0 };
    let ev = w.step(&Actions::default(), &t);
    let strikes: Vec<_> = ev
        .iter()
        .filter_map(|e| match *e {
            Event::EnemyStrike { at, blow, boss, .. } => Some((at, blow, boss)),
            _ => None,
        })
        .collect();
    assert_eq!(strikes.len(), 1, "{ev:?}");
    let (at, blow, boss) = strikes[0];
    assert!(matches!(blow, crate::enemy::Blow::Around { .. }));
    assert!(!boss);
    assert!(at.distance(w.enemies[0].pos) < 0.5);
    assert!(!ev.iter().any(|e| matches!(e, Event::PlayerHurt)));
}

/// 0270 D: 엎드린 필드 보스는 보이는 자리에서 가까이 오면 일어난다 — 멀리서는 엎드린 채(맞지도, 락온에 잡히지도 않는다).
/// 일어서는 동안은 락온에 잡히고(0149) 아직 맞지 않는다. 다 서면 쫓는다.
#[test]
fn a_lying_field_boss_rises_when_the_wanderer_comes_close_in_sight() {
    use crate::tuning::{FIELD_WAKE, FIELD_WAKE_R};
    let t = Tuning::default();
    let mut w = World::new("test", 60.0);
    let home = vec3(0.0, 0.0, -20.0);
    let b = w.spawn(Kind::Stag, home);
    w.enemies[b].lie_in_wait(0.0);
    for _ in 0..90 {
        w.step(&Actions::default(), &t);
    }
    assert!(w.enemies[b].lying(), "far: still lying");
    // 락온을 눌러도 잡히지 않는다.
    w.step(
        &Actions {
            lock: true,
            ..Default::default()
        },
        &t,
    );
    assert!(w.lock.is_none(), "a sleeper is no lock-on target");
    // 벽 너머로 가까이 가면(보이지 않는다) 일어나지 않는다.
    w.player.pos = home + vec3(0.0, 0.0, FIELD_WAKE_R - 2.0);
    w.player.prev = w.player.pos;
    let mid = (home + w.player.pos) * 0.5;
    let wall = Aabb {
        min: mid + vec3(-6.0, 0.0, -0.4),
        max: mid + vec3(6.0, 3.0, 0.4),
    };
    w.obstacles.push(wall);
    for _ in 0..30 {
        w.step(&Actions::default(), &t);
    }
    assert!(w.enemies[b].lying(), "behind a wall: unseen");
    w.obstacles.clear();
    for _ in 0..3 {
        w.step(&Actions::default(), &t);
    }
    assert!(w.enemies[b].waking, "in sight and close: it stirs");
    assert!(!w.enemies[b].active() && w.enemies[b].lockable());
    w.step(
        &Actions {
            lock: true,
            ..Default::default()
        },
        &t,
    );
    assert_eq!(w.lock, Some(b), "locks on while it rises");
    let hp = w.enemies[b].hp;
    for _ in 0..(FIELD_WAKE / TICK_DT) as usize + 5 {
        if w.enemies[b].waking {
            assert_eq!(w.enemies[b].hp, hp, "not hurt while rising");
        }
        w.step(&Actions::default(), &t);
    }
    assert!(w.enemies[b].active() && !w.enemies[b].waking);
}

/// 0270 D "다가가거나 치면 일어난다": 멀리서 쏜 탄이 엎드린 몸에 닿으면 일어난다(피해는 없다 — 잠든 몸은 맞지 않는다).
/// 터의 끈 밖에서 쏜 것으로는 일어나지 않는다(일어났다 곧 돌아가 눕기만 할 테니).
#[test]
fn a_lying_field_boss_rises_when_shot() {
    use crate::tuning::{FIELD_LEASH, FIELD_WAKE_R};
    let t = Tuning::default();
    let shoot_from = |dist: f32| {
        let mut w = World::new("test", 80.0);
        w.set_weapon(weapons::Id::Crossbow);
        let b = w.spawn(Kind::Stag, vec3(0.0, 0.0, -dist));
        w.enemies[b].lie_in_wait(0.0);
        let hp = w.enemies[b].hp;
        // 앞(−z)을 보고 쏜다.
        w.step(
            &Actions {
                cast: true,
                ..Default::default()
            },
            &t,
        );
        let mut flew = false;
        for _ in 0..240 {
            flew |= !w.bolts.is_empty();
            w.step(&Actions::default(), &t);
            if w.enemies[b].waking {
                break;
            }
        }
        assert!(flew, "a bolt flew");
        assert_eq!(w.enemies[b].hp, hp, "a sleeper takes no damage");
        w.enemies[b].waking
    };
    let near = FIELD_WAKE_R + 5.0;
    assert!(near < FIELD_LEASH);
    assert!(shoot_from(near), "shot from inside its ground: it stirs");
    assert!(!shoot_from(FIELD_LEASH + 4.0), "from outside: it sleeps on");
}

/// 0270 D: 방랑자가 터에서 멀리 달아나면(끈 밖) 필드 보스는 쫓지 않고 제자리로 돌아가 다시 엎드린다 — 체력 가득, 타입 게이지 지움.
/// 끈 안에서는 제 터 어디로든 쫓아온다.
#[test]
fn a_field_boss_goes_home_and_lies_down_made_whole_when_the_wanderer_runs_far() {
    use crate::tuning::FIELD_LEASH;
    let t = Tuning::default();
    let mut w = World::new("test", 80.0);
    w.unhurt = true;
    let home = vec3(0.0, 0.0, -8.0);
    let b = w.spawn(Kind::Stag, home);
    w.enemies[b].lie_in_wait(0.0);
    let mut k = 0;
    while !w.enemies[b].active() && k < 600 {
        w.step(&Actions::default(), &t);
        k += 1;
    }
    assert_eq!(w.enemies[b].state, EState::Chase, "woke and came on");
    // 다친 채(2단계 전)로, 타입도 묻은 채로.
    w.enemies[b].hp = w.enemies[b].max_hp * 3 / 4;
    let who = crate::status::Who {
        boss: true,
        elite: false,
        mult: w.enemies[b].def().ail,
    };
    w.enemies[b]
        .ail
        .build(crate::status::Kind::Sharp, 10.0, &who);
    // 끈 안(터에서 12m): 쫓아온다 — 돌아가지 않는다.
    w.player.pos = home + vec3(12.0, 0.0, 0.0);
    w.player.prev = w.player.pos;
    for _ in 0..120 {
        w.step(&Actions::default(), &t);
        assert_ne!(w.enemies[b].state, EState::Return, "inside its ground");
    }
    // 끈 밖으로 달아난다.
    w.player.pos = home + vec3(FIELD_LEASH + 6.0, 0.0, 0.0);
    w.player.prev = w.player.pos;
    let mut returned = false;
    for _ in 0..3000 {
        w.step(&Actions::default(), &t);
        returned |= w.enemies[b].state == EState::Return;
        if w.enemies[b].lying() {
            break;
        }
    }
    let e = &w.enemies[b];
    assert!(
        returned && e.lying(),
        "walked home and lay down: {:?}",
        e.state
    );
    assert_eq!(e.hp, e.max_hp, "made whole");
    assert_eq!(e.ail, crate::status::Ail::default(), "ailments cleared");
    assert!(vec3(e.pos.x - home.x, 0.0, e.pos.z - home.z).length() <= 0.5);
}

/// 0270 D: 필드 보스의 한 대도 한 눈금이다(문지기와 같다 — 세기는 체력과 수로, 보스 모의) — 뿔 쓸기는 앞에서 받아칠 수 있고,
/// 내려 딛기는 받아칠 수 없다.
#[test]
fn the_stags_sweep_can_be_parried_and_its_stomp_cannot() {
    let t = Tuning::default();
    let strike = |atk: Atk, parry: bool| {
        let mut w = World::new("test", 30.0);
        let b = w.spawn(Kind::Stag, vec3(0.0, 0.0, -2.2));
        let en = &mut w.enemies[b];
        en.steady = true;
        en.facing = 0.0;
        en.atk = atk;
        en.state = EState::Tele { t: en.tele_dur() };
        w.player.facing = std::f32::consts::PI;
        let full = w.player.hp;
        let mut ev = w.step(
            &Actions {
                parry,
                ..Default::default()
            },
            &t,
        );
        // 예고가 끝난 다음 틱에 친다.
        for _ in 0..3 {
            ev.extend(w.step(&Actions::default(), &t));
        }
        (
            full - w.player.hp,
            ev.iter().any(|e| matches!(e, Event::Parry { .. })),
        )
    };
    assert_eq!(strike(Atk::Slam, false), (HP_UNIT, false));
    assert_eq!(strike(Atk::Slam, true), (0, true), "the sweep is parried");
    let (lost, parried) = strike(Atk::Stomp, true);
    assert!(lost == HP_UNIT && !parried, "the stomp is not");
}

/// 0289 1(사장 "잡몹들 데미지가 너무 강력함.."): 보통 잡몹의 한 대는 정예 · 문지기보다 가볍다 — 같은 등급에서 잡몹 `MOB_BLOW`,
/// 정예 · 문지기는 한 눈금(높은 등급이면 잡몹 · 정예는 두 배, 문지기는 등급을 받지 않는다).
#[test]
fn a_mob_hits_lighter_than_an_elite_or_a_warden() {
    let t = Tuning::default();
    let first_blow = |kind: Kind, tier: u8, elite: bool| {
        let mut w = World::new("test", 20.0);
        let i = w.spawn(kind, vec3(0.6, 0.0, 0.0));
        w.enemies[i].set_tier(tier);
        if elite {
            w.enemies[i].make_elite(Affix::Hardened);
        }
        let before = w.player.hp;
        for _ in 0..600 {
            w.step(&Actions::default(), &t);
            if w.player.hp < before {
                break;
            }
        }
        before - w.player.hp
    };
    for tier in [1u8, crate::tuning::TIER_HEAVY_HITS] {
        let k = if tier >= crate::tuning::TIER_HEAVY_HITS {
            2
        } else {
            1
        };
        let mob = first_blow(Kind::Husk, tier, false);
        let elite = first_blow(Kind::Husk, tier, true);
        assert_eq!(mob, crate::tuning::MOB_BLOW * k, "tier {tier}");
        assert_eq!(elite, HP_UNIT * k, "tier {tier}");
        assert!(mob < elite, "tier {tier}: {mob} vs {elite}");
    }
    assert_eq!(first_blow(Kind::Warden, 3, false), HP_UNIT);
    // 가볍지만 공짜는 아니다 — 맨몸(체력 50)은 잡몹에게 여덟 대 안에 쓰러진다.
    assert!(crate::tuning::MOB_BLOW * 8 >= crate::tuning::PLAYER_HP);
}
