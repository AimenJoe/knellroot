//! 광차 탄 것(0347): 레일 수레에 탄 되풀이꾼 — 수레가 나르고 수레가 친다. 탄 것이 휘청이면 수레가 뒤집혀 굴러 나온다.
use super::cart::Cart;
use super::*;
use crate::tuning::{CART_HALF_W, CART_TUMBLE, CART_WAIT, HP_UNIT, TICK_DT};

fn ticks(secs: f32) -> usize {
    (secs / TICK_DT).ceil() as usize
}

/// 북(-z)에서 남(+z)으로 20m 레일 하나와 그 위의 탄 것 — 방랑자(원점, -z를 본다)는 레일 한가운데에 선다.
fn rail() -> (World, usize) {
    let mut w = World::new("test", 30.0);
    w.carts
        .push(Cart::new(vec3(0.0, 0.0, -10.0), vec3(0.0, 0.0, 10.0), 0.0));
    let r = w.spawn(Kind::Cartrider, vec3(3.0, 0.0, -10.0));
    w.mount(0, r);
    (w, r)
}

fn parry() -> Actions {
    Actions {
        parry: true,
        ..Default::default()
    }
}

/// 타고 있는 동안: 탄 것은 수레의 자리에 실려 다니고 갈 쪽을 본다 — 제 발로 걷지도 치지도 않는다. 레일 끝에서 수레가 돌아서면
/// 같이 돌아선다. 레일 밖(수레 폭 바깥)에 선 방랑자는 몇 번을 지나가도 맞지 않는다.
#[test]
fn off_the_rail_the_ridden_cart_cannot_touch_the_wanderer_and_it_turns_back_at_the_end() {
    let t = Tuning::default();
    let (mut w, r) = rail();
    w.player.pos = vec3(CART_HALF_W + PLAYER_RADIUS + 0.3, 0.0, 0.0);
    let hp = w.player.hp;
    let (mut ev, mut turns, mut dir) = (Vec::new(), 0, w.carts[0].dir);
    for _ in 0..ticks(20.0) {
        ev.extend(w.step(&Actions::default(), &t));
        let (c, en) = (&w.carts[0], &w.enemies[r]);
        assert!(en.riding && c.rider == Some(r));
        assert_eq!(en.pos, c.pos(), "carried by the cart");
        assert_eq!(en.state, EState::Idle, "it does nothing on its own feet");
        assert!(en.telegraph().is_none());
        let head = c.heading();
        assert!(
            (en.facing_dir() - head).length() < 1e-3,
            "it looks where the cart goes"
        );
        if c.dir != dir {
            dir = c.dir;
            turns += 1;
        }
    }
    assert!(turns >= 3, "back and forth: {turns}");
    assert_eq!(w.player.hp, hp, "off the rail nothing reaches");
    assert!(!ev.iter().any(|e| matches!(e, Event::EnemyStrike { .. })));
}

/// 레일 위에 서 있으면 지나가는 수레에 한 번 맞는다(한 눈금 — 빈 수레와 같다, 0208).
#[test]
fn on_the_rail_the_ridden_cart_runs_the_wanderer_down() {
    let t = Tuning::default();
    let (mut w, _) = rail();
    let hp = w.player.hp;
    for _ in 0..ticks(CART_WAIT + 2.0) {
        w.step(&Actions::default(), &t);
    }
    assert_eq!(w.player.hp, hp - HP_UNIT);
}

/// 달려오는 수레를 앞에서 받아치면: 방랑자는 맞지 않고, 탄 것이 튕긴 적이 되어(휘청 · 드러남) 수레 옆으로 굴러 나오고, 수레는
/// 뒤집혀 다시 돌지 않는다. 굴러 나온 것은 그 자리가 제자리인 보통 되풀이꾼이다 — 휘청임이 끝나면 덤빈다.
#[test]
fn parrying_the_oncoming_cart_tips_it_and_the_rider_tumbles_out_staggered() {
    let t = Tuning::default();
    let (mut w, r) = rail();
    let hp = w.player.hp;
    let mut ev = Vec::new();
    // 수레가 닿기 조금 앞에서 패링을 누른다.
    let mut pressed = false;
    for _ in 0..ticks(CART_WAIT + 3.0) {
        let c = &w.carts[0];
        let near = c.moving() && c.pos().z > -2.4;
        let a = if near && !pressed {
            pressed = true;
            parry()
        } else {
            Actions::default()
        };
        ev.extend(w.step(&a, &t));
        if w.carts[0].tipped() {
            break;
        }
    }
    assert!(pressed && w.carts[0].tipped(), "the cart went over");
    assert_eq!(w.player.hp, hp, "a parried cart does not run you down");
    assert!(ev.iter().any(|e| matches!(e, Event::Parry { .. })));
    assert!(ev.iter().any(|e| matches!(e, Event::CartTip { .. })));
    let (c, en) = (&w.carts[0], &w.enemies[r]);
    assert!(c.rider.is_none() && !en.riding);
    assert!(matches!(en.state, EState::Stagger { .. }) && en.exposed > 0.0);
    let off = en.pos - c.pos();
    assert!(
        (off.dot(c.side()).abs() - CART_TUMBLE).abs() < 0.2,
        "beside the cart: {off:?}"
    );
    assert_eq!(
        en.home.map(|h| h.0),
        Some(en.pos),
        "a new post where it fell"
    );
    // 뒤집힌 수레는 다시 돌지 않는다 — 탄 것은 휘청임이 끝나면 제 발로 덤빈다(되풀이꾼의 수).
    let at = w.carts[0].at;
    let mut swung = false;
    for _ in 0..ticks(12.0) {
        let ev = w.step(&Actions::default(), &t);
        swung |= w.enemies[r].telegraph().is_some()
            || ev.iter().any(|e| matches!(e, Event::EnemyStrike { .. }));
        let c = &w.carts[0];
        assert!(!c.moving() && c.telling().is_none() && c.at == at);
    }
    assert!(swung, "on foot it fights like a repeater");
}

/// 받아치기만이 아니다 — 탄 것이 휘청이면(강타 · 자세 깨짐) 같은 일이 난다: 수레가 뒤집히고 방랑자가 선 쪽으로 굴러 나온다.
#[test]
fn breaking_the_riders_posture_tips_the_cart_toward_the_wanderers_side() {
    let t = Tuning::default();
    for side in [-1.0f32, 1.0] {
        let (mut w, r) = rail();
        // 레일 옆(수레가 쉬는 북쪽 끝 곁)에 선다.
        w.player.pos = vec3(side * 2.2, 0.0, -10.0);
        w.step(&Actions::default(), &t);
        let mut ev = Vec::new();
        let max = poise_max(&w.enemies[r], &t);
        add_poise(&mut w.enemies[r], max, None, &t, &mut ev);
        assert!(matches!(w.enemies[r].state, EState::Stagger { .. }));
        ev.extend(w.step(&Actions::default(), &t));
        assert!(ev.iter().any(|e| matches!(e, Event::CartTip { .. })));
        let (c, en) = (&w.carts[0], &w.enemies[r]);
        assert!(c.tipped() && !en.riding);
        assert!(
            (en.pos.x - c.pos().x) * side > 1.0,
            "it falls out on the wanderer's side: {:?}",
            en.pos
        );
    }
}

/// 수레 위에서 쓰러뜨리면 수레는 뒤집히지 않는다 — 빈 수레가 되어 혼자 계속 돈다(뒤집어야 레일이 조용해진다).
#[test]
fn felling_the_rider_on_the_cart_leaves_the_cart_running_empty() {
    let t = Tuning::default();
    let (mut w, r) = rail();
    w.player.pos = vec3(CART_HALF_W + PLAYER_RADIUS + 0.3, 0.0, 0.0);
    w.enemies[r].hp = 0;
    w.enemies[r].state = EState::Dead;
    let mut moved = false;
    for _ in 0..ticks(CART_WAIT + 3.0) {
        w.step(&Actions::default(), &t);
        moved |= w.carts[0].moving();
    }
    let c = &w.carts[0];
    assert!(c.rider.is_none() && !c.tipped() && moved);
    // 빈 수레는 받아칠 것이 없다(0208 그대로): 레일 위에서 패링을 눌러도 맞는다.
    w.player.pos = Vec3::ZERO;
    let hp = w.player.hp;
    for _ in 0..ticks(CART_WAIT * 2.0 + 6.0) {
        let c = &w.carts[0];
        let near = c.moving() && (c.pos().z - w.player.pos.z).abs() < 2.4;
        w.step(&if near { parry() } else { Actions::default() }, &t);
        if w.player.hp < hp {
            break;
        }
    }
    assert!(w.player.hp < hp, "an empty cart cannot be parried");
}

/// 수레는 제 탄 것을 치지 않는다 — 레일 위의 다른 적은 친다(끌어들여 쓰는 수, 0208).
#[test]
fn the_cart_spares_its_own_rider_and_runs_down_the_rest() {
    let t = Tuning::default();
    let (mut w, r) = rail();
    w.player.pos = vec3(8.0, 0.0, 0.0);
    let h = w.spawn(Kind::Husk, vec3(0.0, 0.0, 2.0));
    let (hp_r, hp_h) = (w.enemies[r].hp, w.enemies[h].hp);
    // 잔재는 방랑자 쪽으로 걸어 레일을 벗어난다 — 제자리에 세워 둔다.
    for _ in 0..ticks(CART_WAIT + 2.5) {
        w.enemies[h].pos = vec3(0.0, 0.0, 2.0);
        w.step(&Actions::default(), &t);
    }
    assert_eq!(w.enemies[r].hp, hp_r);
    assert!(w.enemies[h].hp < hp_h || !w.enemies[h].alive());
}
