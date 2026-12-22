//! 물 찾는 뿌리벌레(0390 6절 — 목마른 뿌리의 잡몹): 흐르는 물이 가까우면 방랑자를 두고 물로 가서 마시고, 다 마시면 부푼다. 맞으면
//! 물보다 방랑자를 먼저 쫓는다. 마당은 물길 시험장(`scenario::sluices` — 물길 x = −4 · 4, 틈은 z = −4).
use super::*;
use crate::enemy::Thirst;
use crate::tuning::{GRUB_DRINK, GRUB_FULL_SPEED, GRUB_FULL_TAKE, GRUB_SIP, TICK_DT};

fn step(w: &mut World, secs: f32) {
    let t = Tuning::default();
    for _ in 0..(secs / TICK_DT).ceil() as usize {
        w.step(&Actions::default(), &t);
    }
}

fn flow(w: &mut World, open: Option<usize>) {
    w.sluices.settle(open);
    w.sync_sluices();
}

/// 물길 시험장의 남쪽 — 방랑자는 (0, 12), 벌레 하나는 쫓는 중.
fn yard(at: Vec3) -> (World, usize) {
    let mut w = crate::scenario::build(crate::scenario::Scenario::Sluices);
    w.player.pos = vec3(0.0, 0.0, 12.0);
    w.player.prev = w.player.pos;
    let i = w.spawn(Kind::Grub, at);
    w.enemies[i].state = EState::Chase;
    (w, i)
}

/// 물이 없으면 방랑자에게 온다. 물이 흐르면 가까운 방랑자를 두고 물가로 가서 마시고(그동안 치지 않는다), 다 마시면 부푼다.
#[test]
fn it_leaves_the_wanderer_for_running_water_and_swells() {
    let (mut w, i) = yard(vec3(-1.0, 0.0, 8.0));
    let d0 = w.enemies[i].pos.distance(w.player.pos);
    step(&mut w, 0.4);
    assert!(
        w.enemies[i].pos.distance(w.player.pos) < d0,
        "dry: it comes"
    );
    flow(&mut w, Some(0));
    let hp = w.player.hp;
    let mut drank = false;
    for _ in 0..(12.0 / TICK_DT) as usize {
        step(&mut w, TICK_DT);
        let en = &w.enemies[i];
        if let Thirst::Drink(_) = en.thirst {
            drank = true;
            assert_eq!(en.state, EState::Chase, "it does not fight while drinking");
        }
        if en.sated() {
            break;
        }
    }
    assert!(drank && w.enemies[i].sated());
    assert_eq!(w.player.hp, hp);
    assert!((w.enemies[i].pos.x + 4.0).abs() <= GRUB_SIP + 0.5);
    assert!(w.enemies[i].body_scale() > 1.2);
}

/// 부푼 몸은 받는 피해가 반이고 걸음도 반이다.
#[test]
fn a_sated_grub_is_slow_and_tough() {
    let mut lost = [0; 2];
    let mut gone = [0.0; 2];
    for (k, thirst) in [Thirst::Dry, Thirst::Full].into_iter().enumerate() {
        let mut en = crate::enemy::Enemy::new(Kind::Grub, Vec3::ZERO);
        en.thirst = thirst;
        lost[k] = hurt_by(&en, 12, false, 0, Knack::NONE, &Tuning::default());
        let (mut w, i) = yard(vec3(0.0, 0.0, 2.0));
        w.enemies[i].thirst = thirst;
        let z = w.enemies[i].pos.z;
        step(&mut w, 0.5);
        gone[k] = w.enemies[i].pos.z - z;
    }
    assert_eq!(lost[1], (12.0 * GRUB_FULL_TAKE).ceil() as i32);
    assert_eq!(lost[0], 12);
    assert!(
        (gone[1] / gone[0] - GRUB_FULL_SPEED).abs() < 0.05,
        "{gone:?}"
    );
}

/// 마시다 맞으면 물을 두고 방랑자에게 온다 — 부풀지 않는다.
#[test]
fn a_blow_while_drinking_turns_it_on_the_wanderer() {
    let (mut w, i) = yard(vec3(-4.0, 0.0, 3.0));
    flow(&mut w, Some(0));
    step(&mut w, 1.0);
    assert!(matches!(w.enemies[i].thirst, Thirst::Drink(_)));
    w.enemies[i].struck();
    let d0 = w.enemies[i].pos.distance(w.player.pos);
    step(&mut w, GRUB_DRINK);
    assert!(w.enemies[i].spurred && !w.enemies[i].sated());
    assert!(w.enemies[i].pos.distance(w.player.pos) < d0 - 2.0);
}

/// 마시기 전에 물길이 바뀌면 다음 물로 간다.
#[test]
fn when_the_channel_dries_it_looks_for_the_next_one() {
    let (mut w, i) = yard(vec3(-4.0, 0.0, 3.0));
    flow(&mut w, Some(0));
    step(&mut w, 1.0);
    flow(&mut w, Some(1));
    // 다 마신 그 순간의 자리를 본다(그 뒤로는 방랑자를 쫓아 걷는다).
    for _ in 0..((4.0 + GRUB_DRINK) / TICK_DT) as usize {
        step(&mut w, TICK_DT);
        if w.enemies[i].sated() {
            break;
        }
    }
    assert!(w.enemies[i].sated());
    assert!((w.enemies[i].pos.x - 4.0).abs() <= GRUB_SIP + 0.5);
}

/// 제자리에 선 벌레는 방랑자를 못 봐도 물에 끌려 일어난다. 갈 물이 마르면 제자리로 돌아가고, 다 마시면 그 물가가 제자리가 된다.
#[test]
fn a_waiting_grub_is_drawn_by_the_water_not_by_the_wanderer() {
    let start = || {
        let (mut w, i) = yard(vec3(-9.0, 0.0, 6.0));
        w.player.pos = vec3(11.0, 0.0, 8.0);
        w.player.prev = w.player.pos;
        w.enemies[i].place(0.0);
        step(&mut w, 0.5);
        assert_eq!(w.enemies[i].state, EState::Idle);
        flow(&mut w, Some(0));
        step(&mut w, 0.3);
        assert!(w.enemies[i].drawn && w.enemies[i].state == EState::Chase);
        (w, i)
    };
    let (mut w, i) = start();
    flow(&mut w, None);
    step(&mut w, 3.0);
    assert_eq!(w.enemies[i].state, EState::Idle);
    assert!(w.enemies[i].pos.distance(vec3(-9.0, 0.0, 6.0)) < 0.5);
    let (mut w, i) = start();
    step(&mut w, 3.0 + GRUB_DRINK);
    let en = &w.enemies[i];
    assert!(en.sated() && en.state == EState::Idle, "{:?}", en.state);
    assert!(en.home.unwrap().0.distance(en.pos) < 0.5);
}

/// 틈의 칸에서는 마시지 않는다 — 틈을 막고 모이지 않게.
#[test]
fn it_never_drinks_in_the_gap() {
    let (mut w, i) = yard(vec3(-4.0, 0.0, -1.5));
    flow(&mut w, Some(0));
    step(&mut w, 4.0 + GRUB_DRINK);
    let en = &w.enemies[i];
    let gap = w.sluices.list[0].gap.unwrap();
    assert!(en.sated() && !gap.holds(en.pos, 0.0));
}

/// 부푼 몸은 그림만이 아니라 판정도 그만큼 크다. 마시다 맞아 물을 뱉으면 도로 작아진다.
#[test]
fn the_hit_circle_swells_with_the_body() {
    let (mut w, i) = yard(vec3(-4.0, 0.0, 3.0));
    let d = w.enemies[i].def();
    let fits = |en: &crate::enemy::Enemy| {
        (en.radius - d.radius * en.body_scale()).abs() < 1e-5
            && (en.height - d.height * en.body_scale()).abs() < 1e-5
    };
    flow(&mut w, Some(0));
    step(&mut w, 1.0);
    assert!(w.enemies[i].radius > d.radius && fits(&w.enemies[i]));
    let mut hit = crate::enemy::Enemy::new(Kind::Grub, Vec3::ZERO);
    hit.thirst = Thirst::Drink(GRUB_DRINK * 0.5);
    hit.fit_swell();
    assert!(hit.radius > d.radius);
    hit.struck();
    assert_eq!((hit.radius, hit.height), (d.radius, d.height));
    step(&mut w, GRUB_DRINK);
    let en = &w.enemies[i];
    assert!(en.sated() && fits(en) && en.radius > d.radius * 1.3);
}

/// 한 물가에 모여 마시는 벌레들은 부풀며 서로 밀어도 마시기를 잃지 않는다 — 다 같이 부푼다.
#[test]
fn grubs_swelling_side_by_side_do_not_push_each_other_off_the_water() {
    let (mut w, first) = yard(vec3(-4.0, 0.0, 3.0));
    let mut all = vec![first];
    for x in [-4.9, -3.1] {
        let i = w.spawn(Kind::Grub, vec3(x, 0.0, 3.0));
        w.enemies[i].state = EState::Chase;
        all.push(i);
    }
    flow(&mut w, Some(0));
    for _ in 0..((3.0 + GRUB_DRINK) / TICK_DT) as usize {
        step(&mut w, TICK_DT);
    }
    for i in all {
        assert!(w.enemies[i].sated(), "{i}: {:?}", w.enemies[i].thirst);
    }
}
