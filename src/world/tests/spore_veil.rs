//! 안개가 적의 눈도 가린다(0382 — 정원의 "전"): 안개의 안과 밖은 서로 보이지 않는다. 서 있는 적은 안개 너머의 방랑자를 알아차리지
//! 않고, 쫓던 적도 안개가 가르면 놓쳐 그 자리에 선다 — 그 사이에 맞은 적만 친 쪽을 알아 쫓는다. 이끼 덮인 문지기는 2단계에 제 둘레로
//! 포자를 뿜는다("결").
use super::*;
use crate::enemy::{Atk, TeleShape};
use crate::tuning::{MOSS_PUFF_R, PLAYER_RADIUS, SPORE_CLOUD_TIME, TICK_DT};

fn ticks(secs: f32) -> usize {
    (secs / TICK_DT).ceil() as usize
}

fn cloud_at(pos: Vec3) -> Cloud {
    Cloud {
        pos,
        r: 2.5,
        t: 0.0,
        haze: Haze::Spore,
    }
}

/// 제자리에 선 잔재(쳐다보는 거리 · 듣는 거리 안): 방랑자가 안개 속이면 알아차리지 않는다. 안개가 걷히면 곧 알아차린다.
#[test]
fn a_standing_husk_does_not_notice_a_wanderer_inside_the_haze() {
    let t = Tuning::default();
    let mut w = World::new("test", 30.0);
    let h = w.spawn(Kind::Husk, vec3(0.0, 0.0, -2.8));
    w.enemies[h].place(0.0);
    w.clouds.push(cloud_at(w.player.pos));
    assert!(!w.fogged(w.enemies[h].pos) && w.fogged(w.player.pos));
    for _ in 0..ticks(2.0) {
        w.step(&Actions::default(), &t);
        w.clouds[0].t = 0.0;
    }
    assert_eq!(
        w.enemies[h].state,
        EState::Idle,
        "the haze hides the wanderer"
    );
    // 같은 자리, 안개가 걷혔다 — 3 m 안이라 듣는다.
    w.clouds.clear();
    w.step(&Actions::default(), &t);
    assert_eq!(w.enemies[h].state, EState::Chase);
}

/// 안개 속에 선 잔재도 밖의 방랑자를 못 본다(안과 밖은 서로) — 같은 안개 안이면 본다.
#[test]
fn a_husk_standing_in_the_haze_cannot_see_out_but_sees_within() {
    let t = Tuning::default();
    let mut w = World::new("test", 30.0);
    let h = w.spawn(Kind::Husk, vec3(0.0, 0.0, -2.8));
    w.enemies[h].place(0.0);
    w.clouds.push(cloud_at(vec3(0.0, 0.0, -4.5)));
    assert!(w.fogged(w.enemies[h].pos) && !w.fogged(w.player.pos));
    for _ in 0..ticks(2.0) {
        w.step(&Actions::default(), &t);
        w.clouds[0].t = 0.0;
    }
    assert_eq!(w.enemies[h].state, EState::Idle);
    // 방랑자가 안개에 들어선다 — 같은 안개 안.
    w.clouds[0].pos = vec3(0.0, 0.0, -1.4);
    assert!(w.fogged(w.enemies[h].pos) && w.fogged(w.player.pos));
    w.step(&Actions::default(), &t);
    assert_eq!(
        w.enemies[h].state,
        EState::Chase,
        "inside the same haze it sees"
    );
}

/// 쫓던 잔재가 안개에 들고 방랑자는 밖이면 놓친다: 걷지도 새로 치지도 않고 그 자리에 선다(방랑자는 다치지 않는다). 같은
/// 안개에 들어서면 다시 친다.
#[test]
fn a_chasing_husk_parted_by_the_haze_loses_the_wanderer_and_stands() {
    let t = Tuning::default();
    let mut w = World::new("test", 30.0);
    let h = w.spawn(Kind::Husk, vec3(0.0, 0.0, -1.6));
    assert_eq!(w.enemies[h].state, EState::Chase);
    w.clouds.push(cloud_at(vec3(0.0, 0.0, -3.8)));
    assert!(w.fogged(w.enemies[h].pos) && !w.fogged(w.player.pos));
    let (hp, at) = (w.player.hp, w.enemies[h].pos);
    for _ in 0..ticks(3.0) {
        w.step(&Actions::default(), &t);
        w.clouds[0].t = 0.0;
        assert!(w.enemies[h].telegraph().is_none(), "it starts nothing");
    }
    assert_eq!(w.player.hp, hp, "lost in the haze, it lands nothing");
    assert!(
        w.enemies[h].pos.distance(at) < 0.05,
        "it stands where it lost the wanderer"
    );
    assert_eq!(
        w.enemies[h].state,
        EState::Chase,
        "still in the fight — only blind"
    );
    // 안개가 걷히면 다시 와서 친다.
    w.clouds.clear();
    for _ in 0..ticks(4.0) {
        w.step(&Actions::default(), &t);
    }
    assert!(w.player.hp < hp, "out of the haze it fights again");
}

/// 안개 밖에서 친 한 대: 맞은 잔재는 친 쪽을 알아 쫓는다(`fog_wise`) — 곁의 다른 잔재는 그대로 놓친 채 선다. 둘이 같은 쪽이
/// 되면 아는 것을 지운다.
#[test]
fn the_one_struck_from_outside_the_haze_knows_where_and_the_rest_stay_lost() {
    let t = Tuning::default();
    let mut w = World::new("test", 30.0);
    let a = w.spawn(Kind::Husk, vec3(0.0, 0.0, -1.3));
    let b = w.spawn(Kind::Husk, vec3(1.6, 0.0, -3.2));
    w.clouds.push(cloud_at(vec3(0.6, 0.0, -3.4)));
    assert!(w.fogged(w.enemies[a].pos) && w.fogged(w.enemies[b].pos));
    assert!(!w.fogged(w.player.pos));
    let (pa, pb) = (w.enemies[a].pos, w.enemies[b].pos);
    let mut swing = Actions {
        attack: true,
        ..Default::default()
    };
    let mut woke = false;
    for _ in 0..ticks(1.5) {
        w.step(&swing, &t);
        swing.attack = false;
        w.clouds[0].t = 0.0;
        woke |= w.enemies[a].fog_wise;
    }
    assert!(
        w.enemies[a].hp < w.enemies[a].max_hp,
        "the swing reached into the haze"
    );
    assert!(woke, "the struck one knows where the blow came from");
    assert!(
        w.enemies[a].pos.distance(pa) > 0.05 || w.enemies[a].telegraph().is_some() || {
            !matches!(w.enemies[a].state, EState::Chase)
        },
        "and comes on"
    );
    assert!(!w.enemies[b].fog_wise);
    assert!(w.enemies[b].pos.distance(pb) < 0.1, "the other stays lost");
    // 안개가 걷히면(같은 쪽) 아는 것은 지운다.
    w.clouds.clear();
    w.step(&Actions::default(), &t);
    assert!(!w.enemies[a].fog_wise);
}

fn roused_mossward(w: &mut World, at: Vec3) -> usize {
    let i = w.spawn(Kind::Mossward, at);
    let en = &mut w.enemies[i];
    en.roused = true;
    en.atk_count = crate::tuning::MOSS_PUFF_AT;
    i
}

/// 이끼 덮인 문지기 2단계(0382): 넷째 수마다 가까우면 포자를 뿜는다 — 둘레 원판(받아칠 것이 없다)이 끝나면 치지 않고 제 둘레에
/// 안개가 선다(원판 = 안개의 자리). 몸은 남는다 — 안개에 든 문지기는 락온에 잡히지 않는다.
#[test]
fn the_roused_mossward_puffs_a_haze_around_itself() {
    let t = Tuning::default();
    let mut w = World::new("test", 30.0);
    let m = roused_mossward(&mut w, vec3(0.0, 0.0, -4.0));
    let hp = w.player.hp;
    let (mut ev, mut shape) = (Vec::new(), None);
    for _ in 0..ticks(4.0) {
        ev.extend(w.step(&Actions::default(), &t));
        if let Some((_, s)) = w.enemies[m].telegraph() {
            assert_eq!(w.enemies[m].atk, Atk::Smash);
            assert!(!w.enemies[m].parryable(), "nothing to parry");
            shape = Some(s);
        }
        if !w.clouds.is_empty() {
            break;
        }
    }
    assert_eq!(w.clouds.len(), 1, "a haze stands");
    let c = w.clouds[0];
    assert!(c.pos.distance(w.enemies[m].pos) < 0.3, "around the warden");
    assert!((c.r - (MOSS_PUFF_R + PLAYER_RADIUS)).abs() < 1e-5);
    assert_eq!(
        shape,
        Some(TeleShape::Disc { r: c.r }),
        "the disc is the haze"
    );
    assert!(w.enemies[m].alive(), "the warden stays");
    assert!(!ev.iter().any(|e| matches!(e, Event::EnemyStrike { .. })));
    assert!(ev.iter().any(|e| matches!(e, Event::SporeBurst { .. })));
    assert_eq!(w.player.hp, hp, "the puff harms nothing");
    w.step(
        &Actions {
            lock: true,
            ..Default::default()
        },
        &t,
    );
    assert_ne!(w.lock, Some(m), "the hazed warden cannot be locked");
    // 1단계에는 뿜지 않는다.
    let mut w = World::new("test", 30.0);
    let m = w.spawn(Kind::Mossward, vec3(0.0, 0.0, -4.0));
    w.enemies[m].atk_count = crate::tuning::MOSS_PUFF_AT;
    for _ in 0..ticks(SPORE_CLOUD_TIME) {
        w.step(&Actions::default(), &t);
        assert!(w.clouds.is_empty());
        assert!(
            !(w.enemies[m].atk == Atk::Smash && w.enemies[m].telegraph().is_some()),
            "no puff before it is roused"
        );
    }
}

/// 문지기의 안개 밖, 칼끝이 닿는 자리에 서면 문지기는 눈이 멀어 선다 — 그 등에 친 첫 한 대가 들어가고, 맞은 문지기는 다시 친다
/// (칼을 휘두르며 내디딘 걸음이 안개에 든다 — 그 뒤로는 같은 안개 안이다).
#[test]
fn outside_its_own_haze_the_warden_is_blind_until_struck() {
    let t = Tuning::default();
    let mut w = World::new("test", 30.0);
    let m = w.spawn(Kind::Mossward, vec3(0.0, 0.0, -3.0));
    let r = MOSS_PUFF_R + PLAYER_RADIUS;
    w.clouds.push(Cloud {
        pos: w.enemies[m].pos,
        r,
        t: 0.0,
        haze: Haze::Spore,
    });
    // 문지기는 등을 보이고(북쪽을 본다) 방랑자는 원판 바로 밖(남쪽).
    w.enemies[m].facing = std::f32::consts::PI;
    w.player.pos = vec3(0.0, 0.0, -3.0 + r + 0.1);
    w.player.facing = std::f32::consts::PI;
    assert!(!w.fogged(w.player.pos));
    let hp = w.player.hp;
    for _ in 0..ticks(2.0) {
        w.step(&Actions::default(), &t);
        w.clouds[0].t = 0.0;
    }
    assert_eq!(w.player.hp, hp, "the blind warden lands nothing");
    assert!(w.enemies[m].telegraph().is_none());
    assert!(
        crate::world::sneak_open(&w.enemies[m], w.player.pos),
        "its back is turned"
    );
    let before = w.enemies[m].hp;
    let mut swing = Actions {
        attack: true,
        ..Default::default()
    };
    for _ in 0..ticks(0.6) {
        w.step(&swing, &t);
        swing.attack = false;
        w.clouds[0].t = 0.0;
    }
    assert!(
        w.enemies[m].hp < before,
        "the blade reaches from outside the haze"
    );
    // 한 대를 치며 내디딘 걸음이 안개에 들었다 — 이제 같은 안개 안이라 문지기는 다시 본다(맞은 것도 안다).
    let mut fights = false;
    for _ in 0..ticks(2.0) {
        w.step(&Actions::default(), &t);
        w.clouds[0].t = 0.0;
        fights |= w.enemies[m].telegraph().is_some();
    }
    assert!(fights, "struck, it turns on the wanderer");
}
