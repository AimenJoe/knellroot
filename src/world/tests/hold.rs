//! 놓지 못한 실(0392 5절 — 뿌리 아래의 문지기): 띠는 체력이 아니라 쥔 정도다(마디 넷 × 세 칸). 곧은 뿌리도 마디도 무엇으로 쳐도
//! 튕긴다 — 줄어드는 것은 칸뿐이고, 칸은 받아친 가닥과 팽팽히 남은 가닥을 친 타로만 풀린다. 붙잡히면 끌리지만 풀린 칸은 되조이지
//! 않는다. 세 칸이 풀린 마디는 펴지고 그 판에서 다시 쥐지 않는다. 둘이 펴지면 2단계, 넷이 다 펴지면 놓인다(쓰러짐이 아니다).
use super::golden::{arm_for, arm_for_ult};
use super::*;
use crate::enemy::Atk;
use crate::skills::{Loadout, Pick, Slot, Ult, IDS, MAX_RANK, ULTS, ULT_MAX_RANK};
use crate::tuning::{
    HOLD_CELLS, HOLD_DRAG, HOLD_DRAG_STOP, HOLD_GRIP_MIN, HOLD_KNOTS, HOLD_LAST_TELE, HOLD_REST,
    HOLD_REST_ROUSED, HOLD_ROUSE_OPEN, HOLD_SLACK, HOLD_SPREAD, HOLD_TAUT, HOOK_SPEED,
    PLAYER_RADIUS, TICK_DT,
};
use crate::world::hold::{HoldPrompt, Last, Step};

fn ticks(secs: f32) -> usize {
    (secs / TICK_DT).ceil() as usize
}

fn flat(a: Vec3, b: Vec3) -> f32 {
    vec3(a.x - b.x, 0.0, a.z - b.z).length()
}

fn count(ev: &[Event], f: impl Fn(&Event) -> bool) -> usize {
    ev.iter().filter(|e| f(e)).count()
}

/// 곧은 뿌리가 `root`에 깨어 있는 마당 — 마디 넷은 `spawn`이 둘레에 세운다. 방랑자는 원점.
fn hold_world(root: Vec3) -> (World, usize) {
    let mut w = World::new("test", 60.0);
    w.view_yaw = Some(0.0);
    let r = w.spawn(Kind::Holdfast, root);
    w.enemies[r].state = EState::Chase;
    w.player.pos = Vec3::ZERO;
    w.player.prev = w.player.pos;
    (w, r)
}

fn knot(w: &World, k: u8) -> usize {
    w.hold_knot(k).expect("the knot grips")
}

/// 방랑자를 `at`에 세우고 `toward`를 보게 한다.
fn stand(w: &mut World, at: Vec3, toward: Vec3) {
    w.player.pos = at;
    w.player.prev = at;
    w.player.vel = Vec3::ZERO;
    w.player.facing = (toward.x - at.x).atan2_d(toward.z - at.z);
}

/// 마디 `k`의 가닥이 방랑자에게 닿기까지 남은 초(예고 중이면 예고의 나머지 + 날아오는 시간, 날아오는 중이면 앞머리까지).
fn strand_eta(w: &World, k: u8) -> Option<f32> {
    let e = &w.enemies[knot(w, k)];
    if e.atk != Atk::Hook {
        return None;
    }
    let along = flat(w.player.pos, e.pos);
    match e.state {
        EState::Tele { t } => Some(e.tele_dur() - t + (along - e.radius) / HOOK_SPEED),
        EState::Wave { t } => Some((along - e.radius - t * HOOK_SPEED) / HOOK_SPEED),
        _ => None,
    }
}

/// 다음 당김이 곧장 오게 한다(쉼의 시계를 비운다).
fn hurry(w: &mut World) {
    assert_eq!(w.holdfast.step, Step::Rest);
    w.holdfast.clock = 0.0;
}

/// 마디 `k`의 가닥을 받아칠 때까지(또는 `limit`초) 돈다 — 닿기 직전에 한 번 받아친다. 그동안의 사건.
fn parry_strand(w: &mut World, t: &Tuning, k: u8, limit: f32) -> Vec<Event> {
    let mut ev = Vec::new();
    let mut pressed = false;
    for _ in 0..ticks(limit) {
        let due = strand_eta(w, k).is_some_and(|eta| eta <= 0.07);
        let a = Actions {
            parry: due && !pressed,
            ..Default::default()
        };
        pressed |= a.parry;
        ev.extend(w.step(&a, t));
        if ev.iter().any(|e| matches!(e, Event::HoldSlack { .. })) {
            break;
        }
    }
    ev
}

/// 가닥이 뻗기 시작하는 틱(길이 굳은 뒤)에 방랑자를 `to`로 비켜 세우고, 가닥이 다 뻗어 팽팽히 남을 때까지 돈다. 예고 동안 가닥은
/// 방랑자를 따라 겨눈다 — 그래서 비키는 것은 길이 굳은 뒤다.
fn sidestep_until_taut(w: &mut World, t: &Tuning, k: u8, to: Vec3, look: Vec3) -> Vec<Event> {
    let mut ev = Vec::new();
    let mut moved = false;
    for _ in 0..ticks(4.0) {
        if !moved && matches!(w.enemies[knot(w, k)].state, EState::Wave { .. }) {
            stand(w, to, look);
            moved = true;
        }
        ev.extend(w.step(&Actions::default(), t));
        if w.taut_strand().is_some() {
            break;
        }
    }
    assert!(moved);
    ev
}

/// 마디 `k`를 한 칸 푼다(가닥을 받아쳐서) — 방랑자는 그 마디 앞 6 m에 선다.
fn loosen_once(w: &mut World, t: &Tuning, r: usize, k: u8) -> Vec<Event> {
    let kp = w.enemies[knot(w, k)].pos;
    let root = w.enemies[r].pos;
    let out = (kp - root).normalize();
    stand(w, kp + out * 6.0, kp);
    w.player.hp = w.player.max_hp;
    w.player.stamina = 1000.0;
    let mut ev = Vec::new();
    // 지나온 수 · 전환의 숨이 끝나 쉼이 올 때까지(그동안 고리 · 줄은 맞지 않게 무적으로 둔다 — 여기서 보는 것은 칸이다).
    for _ in 0..ticks(12.0) {
        if w.holdfast.step == Step::Rest && !w.enemies[r].rising() {
            break;
        }
        w.player.hurt.left = 1.0;
        ev.extend(w.step(&Actions::default(), t));
    }
    w.player.hurt.left = 0.0;
    hurry(w);
    // 2단계는 번갈아 당긴다 — 바라는 마디의 차례가 올 때까지 다른 마디의 가닥은 무적으로 흘려보낸다.
    for _ in 0..4 {
        ev.extend(w.step(&Actions::default(), t));
        match w.holdfast.step {
            Step::Pull { k: now, .. } if now == k => break,
            _ => {
                for _ in 0..ticks(14.0) {
                    if w.holdfast.step == Step::Rest && !w.enemies[r].rising() {
                        break;
                    }
                    w.player.hurt.left = 1.0;
                    ev.extend(w.step(&Actions::default(), t));
                }
                w.player.hurt.left = 0.0;
                hurry(w);
            }
        }
    }
    assert!(
        matches!(w.holdfast.step, Step::Pull { k: now, .. } if now == k),
        "{:?}",
        w.holdfast.step
    );
    ev.extend(parry_strand(w, t, k, 4.0));
    ev
}

/// 곧은 뿌리 바로 뒤에 마디 넷 — 뿌리에서 `HOLD_SPREAD`, 대각선 네 쪽. 마디는 저마다 세 칸이고 띠(뿌리)는 열두 칸. 뿌리는 락온되지
/// 않고 쥔 마디는 된다. 어느 것도 걷지 않는다.
#[test]
fn four_knots_grip_round_the_taproot_and_the_bar_counts_cells() {
    let t = Tuning::default();
    let (mut w, r) = hold_world(vec3(0.0, 0.0, -20.0));
    assert_eq!(w.enemies.len(), 1 + HOLD_KNOTS);
    let root = w.enemies[r].pos;
    for k in 0..HOLD_KNOTS as u8 {
        let i = knot(&w, k);
        assert_eq!(i, r + 1 + k as usize, "right behind the taproot");
        let e = &w.enemies[i];
        assert!((flat(e.pos, root) - HOLD_SPREAD).abs() < 1e-3);
        assert_eq!((e.hp, e.max_hp), (HOLD_CELLS, HOLD_CELLS));
        assert!(e.boss && e.fixed() && e.palm() && e.grip_knot() && !e.taproot());
        // 대각선: 두 축에 같은 만큼.
        let d = e.pos - root;
        assert!((d.x.abs() - d.z.abs()).abs() < 1e-3);
    }
    let at: Vec<Vec3> = (0..HOLD_KNOTS as u8)
        .map(|k| w.enemies[knot(&w, k)].pos)
        .collect();
    for _ in 0..120 {
        w.step(&Actions::default(), &t);
    }
    let b = &w.enemies[r];
    assert_eq!((b.hp, b.max_hp), (12, 12));
    assert_eq!(w.hold_cells(), [HOLD_CELLS; HOLD_KNOTS]);
    assert!(b.taproot() && b.palm() && !b.lockable() && b.pos == root);
    for k in 0..HOLD_KNOTS as u8 {
        let e = &w.enemies[knot(&w, k)];
        assert!(e.lockable());
        assert_eq!(e.pos, at[k as usize], "a knot never walks");
    }
}

/// ⑤ 본체 · 마디 · 뿌리에는 어떤 타도 들어가지 않는다: 무기마다의 평타 · 쥐었다 떼는 강타 · RB(톡 · 쥐었다 떼기), 스킬마다(고르기
/// ㄱ/ㄴ · 최대 레벨), 궁극기마다 — 체력(칸) · 자세 · 타입 게이지가 처음 그대로다. 가닥이 뻗지 않게 쉼의 시계는 세워 둔다.
#[test]
fn no_blow_of_any_kind_wears_the_taproot_or_its_knots() {
    let t = Tuning::default();
    let fresh = || {
        // 방랑자는 남동 마디(첫째) 바로 앞 — 뿌리는 그 너머 5 m(넓은 타 · 탄 · 놓이는 것이 닿는다).
        let (mut w, r) = hold_world(vec3(-4.6, 0.0, -4.6));
        let kp = w.enemies[knot(&w, 0)].pos;
        stand(&mut w, kp + vec3(0.7, 0.0, 0.7).normalize() * 1.9, kp);
        w.step(&Actions::default(), &t);
        (w, r)
    };
    let untouched = |w: &World, r: usize, what: &str| {
        assert_eq!(w.enemies[r].hp, 12, "{what}: the bar");
        assert_eq!(w.hold_cells(), [HOLD_CELLS; HOLD_KNOTS], "{what}: cells");
        for e in w.enemies.iter().filter(|e| e.holdfast()) {
            assert!(e.alive(), "{what}");
            assert_eq!(e.stance.poise, 0.0, "{what}: poise");
            assert!(e.stance.broken <= 0.0, "{what}: stance");
            assert!(e.ail.gauge.iter().all(|g| *g == 0.0), "{what}: ail");
            assert!(
                !matches!(e.state, EState::Stagger { .. } | EState::Dead),
                "{what}: {:?}",
                e.state
            );
        }
    };
    let run = |w: &mut World, first: Actions, hold: Actions, held: usize, n: usize| {
        let mut ev = Vec::new();
        for k in 0..n {
            // 가닥은 오지 않는다 — 보는 것은 타다.
            w.holdfast.clock = 1000.0;
            let a = if k == 0 {
                first
            } else if k < held {
                hold
            } else {
                Actions::default()
            };
            ev.extend(w.step(&a, &t));
        }
        assert!(
            !ev.iter().any(|e| matches!(
                e,
                Event::HoldSlack { .. } | Event::HoldUnfold { .. } | Event::HoldRelease { .. }
            )),
            "nothing loosens without a strand"
        );
        ev
    };
    let attack = Actions {
        attack: true,
        attack_held: true,
        ..Default::default()
    };
    let attack_held = Actions {
        attack_held: true,
        ..Default::default()
    };
    let tap = Actions {
        cast: true,
        cast_held: true,
        ..Default::default()
    };
    let cast_held = Actions {
        cast_held: true,
        ..Default::default()
    };
    let mut deflects = 0;
    for arm in weapons::IDS {
        // 평타 콤보 · 쥐었다 떼는 강타.
        for (how, held) in [("light", 1), ("heavy", 80)] {
            let (mut w, r) = fresh();
            w.set_weapon(arm);
            let mut ev = run(&mut w, attack, attack_held, held, 150);
            if how == "light" {
                ev.extend(run(&mut w, attack, attack_held, 1, 60));
            }
            deflects += count(&ev, |e| matches!(e, Event::Deflect { .. }));
            untouched(&w, r, &format!("{arm:?} {how}"));
        }
        for (how, held) in [("tap", 1), ("hold", 90)] {
            let (mut w, r) = fresh();
            w.set_weapon(arm);
            run(&mut w, tap, cast_held, held, 240);
            untouched(&w, r, &format!("{arm:?} rb {how}"));
        }
    }
    assert!(deflects > 0, "the blows ring off");
    for id in IDS {
        for pick in [Pick::A, Pick::B] {
            let (mut w, r) = fresh();
            arm_for(&mut w, id);
            let other = if id == crate::skills::Id::Whirl {
                crate::skills::Id::Cut
            } else {
                crate::skills::Id::Whirl
            };
            w.set_skills(Loadout {
                slots: [
                    Slot {
                        id,
                        rank: MAX_RANK,
                        pick,
                    },
                    Slot {
                        id: other,
                        rank: 1,
                        pick: Pick::A,
                    },
                ],
                ult: 1,
                great: Ult::Upend,
            });
            let press = Actions {
                skill1: true,
                ..Default::default()
            };
            let ev = run(&mut w, press, Actions::default(), 0, 360);
            assert!(ev.contains(&Event::SkillStart { id }), "{id:?} went off");
            untouched(&w, r, &format!("skill {id:?} {pick:?}"));
        }
    }
    for u in ULTS {
        let (mut w, r) = fresh();
        arm_for_ult(&mut w, u);
        w.set_skills(Loadout {
            slots: [crate::skills::Id::Whirl, crate::skills::Id::Cut].map(|id| Slot {
                id,
                rank: 1,
                pick: Pick::A,
            }),
            ult: ULT_MAX_RANK,
            great: u,
        });
        w.player.skill.gauge = 1.0;
        let press = Actions {
            ult: true,
            ..Default::default()
        };
        let ev = run(&mut w, press, Actions::default(), 0, 360);
        assert!(ev.contains(&Event::UltStart), "{u:?} went off");
        untouched(&w, r, &format!("ult {u:?}"));
    }
}

/// 당김: 쥐고 있는 첫 마디에서 가닥이 방랑자 쪽으로 뻗는다 — 예고는 길(받아칠 것). 받아치면 가닥이 늘어지고(`HOLD_SLACK` 휘청)
/// 그 마디가 한 칸 풀린다. 띠도 한 칸 준다.
#[test]
fn a_parried_strand_goes_slack_and_its_knot_loosens_one_cell() {
    let t = Tuning::default();
    let (mut w, r) = hold_world(vec3(0.0, 0.0, -20.0));
    let kp = w.enemies[knot(&w, 0)].pos;
    stand(&mut w, kp + vec3(0.0, 0.0, 6.0), kp);
    w.step(&Actions::default(), &t);
    hurry(&mut w);
    let ev = press(&t, &mut w, Actions::default(), 2);
    assert!(matches!(w.holdfast.step, Step::Pull { k: 0, more: 0 }));
    assert!(ev.iter().any(|e| matches!(e, Event::RootTell { .. })));
    let e = &w.enemies[knot(&w, 0)];
    assert_eq!(e.atk, Atk::Hook);
    assert!(matches!(e.state, EState::Tele { .. }) && e.parryable());
    assert!(
        matches!(e.tele_shape(), crate::enemy::TeleShape::Lane { .. }),
        "a lane: something to parry"
    );
    let ev = parry_strand(&mut w, &t, 0, 4.0);
    assert_eq!(count(&ev, |e| matches!(e, Event::Parry { .. })), 1);
    assert_eq!(count(&ev, |e| matches!(e, Event::HoldSlack { .. })), 1);
    assert!(!ev.contains(&Event::PlayerHurt));
    let e = &w.enemies[knot(&w, 0)];
    assert_eq!(e.hp, HOLD_CELLS - 1);
    assert!(
        matches!(e.state, EState::Stagger { dur, .. } if (dur - HOLD_SLACK).abs() < 1e-4),
        "{:?}",
        e.state
    );
    assert!(w.taut_strand().is_none(), "a slack strand is not taut");
    w.step(&Actions::default(), &t);
    assert_eq!(w.enemies[r].hp, 11);
    assert_eq!(w.hold_cells(), [2, 3, 3, 3]);
}

/// 비키면 가닥이 `HOLD_TAUT`초 바닥에 팽팽히 남는다. 그동안 그 가닥을 치면 한 칸 풀린다(가닥 하나에 한 칸) — 받아치기를 안 쓰는
/// 길. 팽팽하지 않은 가닥(예고 중 · 걷힌 뒤)과 마디는 쳐도 아무것도 풀리지 않는다: 칠 수 있는 것은 팽팽한 가닥뿐이다.
#[test]
fn only_a_taut_strand_can_be_struck_and_it_gives_one_cell() {
    let t = Tuning::default();
    let (mut w, r) = hold_world(vec3(0.0, 0.0, -20.0));
    let kp = w.enemies[knot(&w, 0)].pos;
    let aim = kp + vec3(0.0, 0.0, 6.0);
    stand(&mut w, aim, kp);
    w.step(&Actions::default(), &t);
    hurry(&mut w);
    w.step(&Actions::default(), &t);
    assert!(matches!(w.holdfast.step, Step::Pull { k: 0, .. }));
    // 예고 중: 가닥이 올 길에 서서 휘둘러도 풀리지 않는다.
    let attack = Actions {
        attack: true,
        ..Default::default()
    };
    let ev = press(&t, &mut w, attack, 20);
    assert!(w.taut_strand().is_none());
    assert_eq!(count(&ev, |e| matches!(e, Event::HoldSlack { .. })), 0);
    // 길 옆으로 비켜 선다(가닥은 굳은 쪽으로 뻗는다) — 다 뻗으면 팽팽히 남는다.
    let ev = sidestep_until_taut(&mut w, &t, 0, aim + vec3(1.6, 0.0, 0.0), aim);
    assert!(!ev.contains(&Event::PlayerHurt), "stood off the lane");
    let (i, a, b) = w.taut_strand().expect("the strand lies taut");
    assert_eq!(i, knot(&w, 0));
    assert!(flat(a, kp) < 1e-3 && flat(b, a) > 10.0);
    assert_eq!(w.hold_cells(), [3, 3, 3, 3], "dodging loosens nothing");
    // 팽팽한 가닥을 친다(가닥 쪽을 보고).
    let at = w.player.pos;
    let ev = press(&t, &mut w, attack, 30);
    assert_eq!(count(&ev, |e| matches!(e, Event::HoldSlack { .. })), 1);
    assert_eq!(w.hold_cells(), [2, 3, 3, 3]);
    assert!(w.taut_strand().is_none(), "one cell a strand");
    // 맞은 자리(손끝의 가닥)에서 타격의 사건이 한 번 난다 — 마디가 화면 밖이어도 읽힌다.
    let sparks: Vec<Vec3> = ev
        .iter()
        .filter_map(|e| match e {
            Event::Hit { at } => Some(*at),
            _ => None,
        })
        .collect();
    assert_eq!(sparks.len(), 1, "{ev:?}");
    assert!(flat(sparks[0], at) < 3.0 && sparks[0].y > 0.3, "{sparks:?}");
    // 걷힌 뒤에는 같은 자리에서 휘둘러도 더 풀리지 않는다.
    w.holdfast.clock = 1000.0;
    let ev = press(&t, &mut w, attack, 40);
    assert_eq!(count(&ev, |e| matches!(e, Event::HoldSlack { .. })), 0);
    assert_eq!(w.enemies[r].hp, 11);
}

/// 팽팽한 가닥은 `HOLD_TAUT`초 뒤에 걷힌다 — 치지 않으면 칸은 그대로다. 날아가는 탄도 팽팽한 가닥을 푼다.
#[test]
fn a_taut_strand_lasts_its_time_and_a_bolt_loosens_it_too() {
    let t = Tuning::default();
    let (mut w, _) = hold_world(vec3(0.0, 0.0, -20.0));
    let kp = w.enemies[knot(&w, 0)].pos;
    let aim = kp + vec3(0.0, 0.0, 8.0);
    stand(&mut w, aim, kp);
    w.step(&Actions::default(), &t);
    hurry(&mut w);
    press(&t, &mut w, Actions::default(), 3);
    let side = aim + vec3(5.0, 0.0, 0.0);
    sidestep_until_taut(&mut w, &t, 0, side, aim);
    assert!(w.taut_strand().is_some());
    let mut held = 0;
    while w.taut_strand().is_some() {
        w.step(&Actions::default(), &t);
        held += 1;
        assert!(held < 600);
    }
    assert!(
        (held as f32 * TICK_DT - HOLD_TAUT).abs() <= 3.0 * TICK_DT,
        "{held} ticks"
    );
    assert_eq!(w.hold_cells(), [3, 3, 3, 3]);
    // 다음 가닥: 옆에서 탄을 쏜다(가닥을 가로질러).
    for _ in 0..ticks(8.0) {
        w.player.hurt.left = 1.0;
        w.step(&Actions::default(), &t);
        if w.holdfast.step == Step::Rest {
            break;
        }
    }
    w.player.hurt.left = 0.0;
    stand(&mut w, aim, kp);
    hurry(&mut w);
    press(&t, &mut w, Actions::default(), 3);
    let side = aim + vec3(5.0, 0.0, 0.0);
    sidestep_until_taut(&mut w, &t, 0, side, aim);
    assert!(w.taut_strand().is_some());
    let ev = press(
        &t,
        &mut w,
        Actions {
            cast: true,
            ..Default::default()
        },
        40,
    );
    assert!(ev.iter().any(|e| matches!(e, Event::Cast { .. })));
    assert_eq!(count(&ev, |e| matches!(e, Event::HoldSlack { .. })), 1);
    assert_eq!(w.hold_cells(), [2, 3, 3, 3]);
}

/// 붙잡히면 피해를 입고 뿌리 쪽으로 끌려간다(`HOLD_DRAG`초 — 뿌리 곁에서 멈춘다). 그 가닥은 팽팽히 남지 않고, 풀린 칸은 되조이지
/// 않는다.
#[test]
fn a_caught_wanderer_is_dragged_to_the_root_and_no_cell_tightens_back() {
    let t = Tuning::default();
    let (mut w, r) = hold_world(vec3(0.0, 0.0, -20.0));
    loosen_once(&mut w, &t, r, 0);
    assert_eq!(w.hold_cells(), [2, 3, 3, 3]);
    let root = w.enemies[r].pos;
    let kp = w.enemies[knot(&w, 0)].pos;
    let aim = kp + (kp - root).normalize() * 6.0;
    // 다음 가닥을 서서 맞는다.
    for _ in 0..ticks(8.0) {
        w.player.hurt.left = 1.0;
        w.step(&Actions::default(), &t);
        if w.holdfast.step == Step::Rest {
            break;
        }
    }
    w.player.hurt.left = 0.0;
    stand(&mut w, aim, kp);
    hurry(&mut w);
    let hp = w.player.hp;
    let mut ev = Vec::new();
    for _ in 0..ticks(3.0) {
        ev.extend(w.step(&Actions::default(), &t));
        if ev.contains(&Event::PlayerHurt) {
            break;
        }
    }
    assert!(ev.contains(&Event::PlayerHurt), "caught");
    assert!(w.player.hp < hp);
    assert!((w.holdfast.drag - HOLD_DRAG).abs() < 0.05);
    let far = flat(w.player.pos, root);
    let mut near = far;
    for _ in 0..ticks(HOLD_DRAG + 0.6) {
        w.player.hurt.left = 1.0;
        w.step(&Actions::default(), &t);
        near = near.min(flat(w.player.pos, root));
        assert!(w.taut_strand().is_none(), "a strand that caught is spent");
    }
    assert!(far - near > 1.5, "dragged toward the root: {far} → {near}");
    assert!(near >= HOLD_DRAG_STOP - 1e-3, "but not into it");
    assert_eq!(w.holdfast.drag, 0.0);
    assert_eq!(w.hold_cells(), [2, 3, 3, 3], "no cell tightens back");
    assert_eq!(w.enemies[r].hp, 11);
}

/// 지나온 수: 당김이 끝나면 곧은 뿌리가 그 마디의 수를 쓴다 — 첫째 마디는 퍼지는 고리 하나, 둘째는 고리 둘, 셋째는 방랑자 쪽으로
/// 솟는 줄, 넷째는 수 대신 가닥 둘을 차례로. 모두 있는 수다(새 규칙이 없다).
#[test]
fn each_knot_brings_back_an_old_trick_between_pulls() {
    let t = Tuning::default();
    let seen = |open: [bool; HOLD_KNOTS]| {
        let (mut w, r) = hold_world(vec3(0.0, 0.0, -20.0));
        w.holdfast.open = open;
        // 싸움 밖에서 판의 기억대로 다시 선다.
        w.enemies[r].state = EState::Dormant;
        w.step(&Actions::default(), &t);
        w.enemies[r].state = EState::Chase;
        w.step(&Actions::default(), &t);
        let k = open.iter().position(|o| !o).unwrap() as u8;
        let kp = w.enemies[knot(&w, k)].pos;
        let root = w.enemies[r].pos;
        stand(&mut w, kp + (kp - root).normalize() * 6.0, kp);
        hurry(&mut w);
        let mut acts: Vec<(Atk, u8)> = Vec::new();
        let mut pulls = 0;
        let mut was = Step::Rest;
        for _ in 0..ticks(14.0) {
            w.player.hurt.left = 1.0;
            w.step(&Actions::default(), &t);
            let now = w.holdfast.step;
            if now != was {
                if matches!(now, Step::Pull { .. }) {
                    pulls += 1;
                }
                if now == Step::Act {
                    acts.push((w.enemies[r].atk, w.enemies[r].ring_count()));
                }
                if now == Step::Rest && pulls > 0 {
                    break;
                }
                was = now;
            }
        }
        (k, pulls, acts)
    };
    assert_eq!(seen([false; 4]), (0, 1, vec![(Atk::Wave, 1)]));
    assert_eq!(
        seen([true, false, false, false]),
        (1, 1, vec![(Atk::Toll, 2)])
    );
    let (k, pulls, acts) = seen([true, true, false, false]);
    assert_eq!((k, pulls), (2, 1));
    assert_eq!(acts.len(), 1);
    assert_eq!(acts[0].0, Atk::Roots);
    // 넷째 마디만 남았다: 가닥 둘, 뿌리의 수는 없다.
    assert_eq!(seen([true, true, true, false]), (3, 2, vec![]));
}

/// 세 칸이 다 풀린 마디는 펴진다 — 쓰러짐이 아니다(`EnemyDown` · 잔불 · 쓰러뜨린 수 없음). 둘이 펴진 순간 2단계: 곧은 뿌리가
/// 전환의 숨을 쉬고(곁의 방랑자가 피해 없이 밀려난다), 그 뒤로는 남은 두 마디가 번갈아 당기고 쉼이 준다.
#[test]
fn three_cells_unfold_a_knot_and_two_unfolded_knots_open_the_second_phase() {
    let t = Tuning::default();
    let (mut w, r) = hold_world(vec3(0.0, 0.0, -20.0));
    let mut ev = Vec::new();
    for n in 0..HOLD_CELLS {
        assert_eq!(w.hold_cells()[0], HOLD_CELLS - n);
        ev.extend(loosen_once(&mut w, &t, r, 0));
    }
    assert_eq!(count(&ev, |e| matches!(e, Event::HoldUnfold { .. })), 1);
    assert_eq!(count(&ev, |e| matches!(e, Event::EnemyDown { .. })), 0);
    assert_eq!(w.kills, 0);
    let e = &w.enemies[knot(&w, 0)];
    assert!(!e.alive() && e.dropped && !e.lockable());
    assert_eq!(w.holdfast.open, [true, false, false, false]);
    assert!(!w.enemies[r].roused, "one knot is not half");
    assert_eq!(w.enemies[r].hp, 9);
    // 1단계는 차례로 푼다: 다음은 둘째 마디.
    for _ in 0..HOLD_CELLS {
        ev.extend(loosen_once(&mut w, &t, r, 1));
    }
    assert_eq!(w.holdfast.opened(), HOLD_ROUSE_OPEN);
    let b = &w.enemies[r];
    assert!(b.roused && b.rising(), "the breath: {:?}", b.state);
    assert_eq!(b.hp, 6);
    // 숨이 터지는 틱에 곁의 방랑자는 피해 없이 밀려난다.
    let root = b.pos;
    stand(&mut w, root + vec3(0.0, 0.0, 2.6), root);
    let hp = w.player.hp;
    let mut ev = Vec::new();
    for _ in 0..ticks(crate::tuning::RISE_TIME + 0.2) {
        ev.extend(w.step(&Actions::default(), &t));
    }
    assert!(ev.iter().any(|e| matches!(e, Event::Rouse { .. })));
    assert_eq!(w.player.hp, hp, "no harm");
    assert!(flat(w.player.pos, root) > 2.6 + 0.5, "pushed away");
    assert!(!w.enemies[r].rising());
    assert!(w.holdfast.clock <= HOLD_REST_ROUSED && HOLD_REST_ROUSED < HOLD_REST);
    // 남은 두 마디가 번갈아 당긴다.
    let mut order = Vec::new();
    let mut was = Step::Rest;
    for _ in 0..ticks(40.0) {
        w.player.hurt.left = 1.0;
        w.step(&Actions::default(), &t);
        let now = w.holdfast.step;
        if now != was {
            if let (Step::Pull { k, .. }, false) = (now, matches!(was, Step::Twin { .. })) {
                order.push(k);
            }
            was = now;
        }
        if order.len() == 4 {
            break;
        }
    }
    assert_eq!(order, vec![2, 3, 2, 3]);
}

/// ⑥ 펴진 마디는 쉬기 · 쓰러짐 뒤에도 펴져 있다: 스테이지가 문지기를 새로 세워도(쓰러져 다시 설 때) 판의 기억대로 — 펴진 마디는
/// 펴진 채, 덜 풀린 마디는 칸이 가득 찬 채. 띠는 남은 칸의 합에서 다시 시작한다.
#[test]
fn an_unfolded_knot_stays_unfolded_through_a_rest_and_a_fall() {
    let t = Tuning::default();
    let (mut w, r) = hold_world(vec3(0.0, 0.0, -20.0));
    for _ in 0..HOLD_CELLS {
        loosen_once(&mut w, &t, r, 0);
    }
    loosen_once(&mut w, &t, r, 1);
    assert_eq!(w.hold_cells(), [0, 2, 3, 3]);
    // 쓰러져 다시 선다: 스테이지는 문지기를 처음 세운 것과 같게 새로 세운다(`StageRun::respawn`) — 마디는 월드가 맞춘다.
    let home = w.enemies[r].pos;
    let mut e = crate::enemy::Enemy::new(Kind::Holdfast, home);
    e.state = EState::Dormant;
    w.enemies[r] = e;
    for _ in 0..30 {
        w.step(&Actions::default(), &t);
    }
    assert_eq!(w.holdfast.open, [true, false, false, false]);
    assert_eq!(
        w.hold_cells(),
        [0, 3, 3, 3],
        "the half-loosened knot grips anew"
    );
    let k0 = &w.enemies[knot(&w, 0)];
    assert!(!k0.alive() && !k0.lockable());
    for k in 1..HOLD_KNOTS as u8 {
        assert_eq!(w.enemies[knot(&w, k)].state, EState::Dormant);
    }
    assert_eq!(w.enemies[r].hp, 9);
    assert!(!w.enemies[r].roused);
    // 다시 깨어도 그대로다 — 첫 당김은 둘째 마디에서 온다.
    w.enemies[r].state = EState::Chase;
    w.step(&Actions::default(), &t);
    hurry(&mut w);
    w.step(&Actions::default(), &t);
    assert!(matches!(w.holdfast.step, Step::Pull { k: 1, .. }));
    assert!(!w.enemies[knot(&w, 0)].alive());
    // 화로에서 쉰 것(문지기는 그대로 잠든다)도 같다.
    w.enemies[r].state = EState::Dormant;
    for _ in 0..30 {
        w.step(&Actions::default(), &t);
    }
    assert_eq!(w.holdfast.open, [true, false, false, false]);
    assert_eq!(w.hold_cells(), [0, 3, 3, 3]);
}

/// 둘이 펴진 채 다시 서면 2단계 그대로다(전환의 숨을 다시 쉬지 않는다).
#[test]
fn a_fight_resumed_with_two_knots_unfolded_is_already_in_the_second_phase() {
    let t = Tuning::default();
    let (mut w, r) = hold_world(vec3(0.0, 0.0, -20.0));
    w.holdfast.open = [true, true, false, false];
    w.enemies[r].state = EState::Dormant;
    w.step(&Actions::default(), &t);
    assert!(w.enemies[r].roused);
    assert_eq!(w.enemies[r].hp, 6);
    w.enemies[r].state = EState::Chase;
    let ev = press(&t, &mut w, Actions::default(), 30);
    assert!(!w.enemies[r].rising());
    assert!(!ev.iter().any(|e| matches!(e, Event::Rouse { .. })));
}

/// 넷이 다 펴져도 실은 아직 놓이지 않는다 — 마지막 가닥이 온다(0392 5절). 쥐었다 떼어야 놓인다: 쓰러짐(`EnemyDown`)이 아니라
/// 놓임(`HoldRelease`), 잔불은 없고 쓰러뜨린 수는 다른 문지기처럼 하나.
#[test]
fn when_all_four_knots_unfold_the_thread_lets_go_only_after_the_hand_opens() {
    let t = Tuning::default();
    let (mut w, r) = hold_world(vec3(0.0, 0.0, -20.0));
    let mut ev = Vec::new();
    for k in 0..HOLD_KNOTS as u8 {
        for _ in 0..HOLD_CELLS {
            assert!(w.enemies[r].alive());
            ev.extend(loosen_once(&mut w, &t, r, k));
        }
    }
    assert!(w.hold_last() && w.enemies[r].alive());
    assert_eq!(count(&ev, |e| matches!(e, Event::HoldRelease { .. })), 0);
    ev.extend(until_held(&mut w, &t));
    assert_eq!(count(&ev, |e| matches!(e, Event::HoldGrip { .. })), 1);
    assert!(w.enemies[r].alive(), "held is not let go");
    ev.extend(grip_and_open(&mut w, &t, HOLD_GRIP_MIN + 0.1));
    for _ in 0..120 {
        ev.extend(w.step(&Actions::default(), &t));
    }
    assert_eq!(count(&ev, |e| matches!(e, Event::HoldSlack { .. })), 12);
    assert_eq!(count(&ev, |e| matches!(e, Event::HoldUnfold { .. })), 4);
    assert_eq!(count(&ev, |e| matches!(e, Event::HoldRelease { .. })), 1);
    assert_eq!(count(&ev, |e| matches!(e, Event::EnemyDown { .. })), 0);
    assert_eq!(count(&ev, |e| matches!(e, Event::Ember { .. })), 0);
    let b = &w.enemies[r];
    assert!(!b.alive() && b.released() && b.hp == 0);
    assert_eq!(w.kills, 1);
    assert_eq!(w.embers(), 0, "nothing to gather");
    assert!(w.lock.is_none() && !w.hold_last());
    assert_eq!(w.holdfast.open, [true; HOLD_KNOTS]);
}

/// 마디 넷을 지름길로 다 편다(마지막 가닥이 걸린다).
fn unfold_all(w: &mut World) {
    for k in 0..HOLD_KNOTS as u8 {
        w.hold_unfold(k);
    }
    assert!(w.hold_last());
}

/// 가만히 서서 마지막 가닥에 쥐일 때까지 흘린다.
fn until_held(w: &mut World, t: &Tuning) -> Vec<Event> {
    let mut ev = Vec::new();
    for _ in 0..ticks(10.0) {
        if w.hold_held() {
            return ev;
        }
        ev.extend(w.step(&Actions::default(), t));
    }
    panic!("the last strand never took hold: {:?}", w.holdfast.last);
}

fn gripping() -> Actions {
    Actions {
        attack: true,
        attack_held: true,
        ..Default::default()
    }
}

/// 안내가 뜰 때까지 기다렸다가 공격 버튼을 `secs`초 쥐고 뗀다(뗀 틱까지).
fn grip_and_open(w: &mut World, t: &Tuning, secs: f32) -> Vec<Event> {
    let mut ev = Vec::new();
    for _ in 0..ticks(5.0) {
        if w.hold_prompt() == Some(HoldPrompt::Grip) {
            break;
        }
        ev.extend(w.step(&Actions::default(), t));
    }
    assert_eq!(w.hold_prompt(), Some(HoldPrompt::Grip));
    // 안내가 뜬 뒤에 손이 떼어져 있는 틱 하나.
    ev.extend(w.step(&Actions::default(), t));
    for _ in 0..ticks(secs) {
        ev.extend(w.step(&gripping(), t));
    }
    ev.extend(w.step(&Actions::default(), t));
    ev
}

/// 마지막 가닥은 피해가 없고 방랑자를 쓰러뜨리지 못한다: 한 눈금 남은 몸이 서서 받아도 체력은 그대로다 — 쥐일 뿐이다.
#[test]
fn the_last_strand_does_not_wear_the_wanderer_down() {
    let t = Tuning::default();
    let (mut w, r) = hold_world(vec3(0.0, 0.0, -20.0));
    stand(&mut w, vec3(0.0, 0.0, -8.0), vec3(0.0, 0.0, -20.0));
    unfold_all(&mut w);
    w.player.hp = 1;
    let ev = until_held(&mut w, &t);
    assert_eq!(w.player.hp, 1);
    assert_eq!(count(&ev, |e| matches!(e, Event::PlayerHurt)), 0);
    assert!(w.enemies[r].alive() && w.hold_held());
    // 뿌리의 띠는 비어 있다(칸이 없다) — 그래도 놓이지 않았다.
    assert_eq!(w.hold_cells(), [0; HOLD_KNOTS]);
    let v = w.hold_view(1.0).unwrap().last.expect("the strand shows");
    assert!(v.held && !v.gripped && flat(v.to, w.player.pos) < 1e-3);
}

/// 놓칠 수 없다: 구르거나 뛰어 비키면 가닥은 걷혔다 다시 온다 — 서 있으면 쥐인다.
#[test]
fn a_dodged_last_strand_comes_again() {
    let t = Tuning::default();
    let (mut w, _) = hold_world(vec3(0.0, 0.0, -20.0));
    stand(&mut w, vec3(0.0, 0.0, -14.0), vec3(0.0, 0.0, -20.0));
    unfold_all(&mut w);
    let mut rolled = false;
    let mut again = false;
    for _ in 0..ticks(8.0) {
        let reaching = matches!(w.holdfast.last, Last::Reach { .. });
        let a = Actions {
            dodge: reaching && !rolled,
            move_dir: if reaching && !rolled {
                vec2(1.0, 0.0)
            } else {
                Vec2::ZERO
            },
            ..Default::default()
        };
        rolled |= a.dodge;
        w.step(&a, &t);
        if rolled && matches!(w.holdfast.last, Last::Wait { .. } | Last::Tell { .. }) {
            again = true;
            break;
        }
        assert!(!w.hold_held() || !rolled, "a rolling body is not held");
    }
    assert!(rolled && again, "{:?}", w.holdfast.last);
    until_held(&mut w, &t);
    assert!(w.hold_held());
    // 뛰어오른 몸은 공중에 있는 동안 쥐이지 않는다 — 가닥은 길게 누워 있어서, 제자리에 내려앉으면 그때 쥐인다(놓칠 수 없다).
    let (mut w, _) = hold_world(vec3(0.0, 0.0, -20.0));
    stand(&mut w, vec3(0.0, 0.0, -14.0), vec3(0.0, 0.0, -20.0));
    unfold_all(&mut w);
    let (mut jumped, mut passed_under) = (false, false);
    for _ in 0..ticks(8.0) {
        let telling = matches!(w.holdfast.last, Last::Tell { t, .. } if t >= HOLD_LAST_TELE - 0.12);
        let a = Actions {
            jump: telling && !jumped,
            ..Default::default()
        };
        jumped |= a.jump;
        w.step(&a, &t);
        let up = w.player.air > t[P::JumpClear];
        passed_under |= up && matches!(w.holdfast.last, Last::Reach { reach, .. } if reach > 7.0);
        assert!(!(up && w.hold_held()), "a body in the air is not held");
        if w.hold_held() {
            break;
        }
    }
    assert!(jumped && passed_under && w.hold_held());
}

/// 받아치든 붙잡히든 결과는 같다(0392 3절 2): 가닥이 닿는 틱에 패링을 누른 몸과 가만히 선 몸이 같은 쥠에 든다 — 체력도
/// 사건도 같고, 풀린 칸도 받아친 소리도 없다.
#[test]
fn parried_or_caught_the_last_strand_ends_in_the_same_grip() {
    let t = Tuning::default();
    let run = |parry: bool| {
        let (mut w, r) = hold_world(vec3(0.0, 0.0, -20.0));
        stand(&mut w, vec3(0.0, 0.0, -10.0), vec3(0.0, 0.0, -20.0));
        unfold_all(&mut w);
        let hp = w.player.hp;
        let mut ev = Vec::new();
        let mut pressed = false;
        for _ in 0..ticks(10.0) {
            if w.hold_held() {
                break;
            }
            let due = matches!(w.holdfast.last, Last::Reach { reach, .. } if reach >= 8.0);
            let a = Actions {
                parry: parry && due && !pressed,
                ..Default::default()
            };
            pressed |= a.parry;
            ev.extend(w.step(&a, &t));
        }
        assert!(w.hold_held() && pressed == parry);
        assert_eq!(w.player.hp, hp);
        assert!(w.enemies[r].alive());
        (
            w.holdfast.last,
            count(&ev, |e| matches!(e, Event::HoldGrip { .. })),
            count(&ev, |e| matches!(e, Event::HoldSlack { .. })),
            count(&ev, |e| matches!(e, Event::PlayerHurt)),
        )
    };
    let (caught, parried) = (run(false), run(true));
    assert_eq!(caught.1, 1);
    assert_eq!(
        (caught.1, caught.2, caught.3),
        (parried.1, parried.2, parried.3)
    );
    assert!(matches!(caught.0, Last::Held { grip: None, .. }));
    assert!(matches!(parried.0, Last::Held { grip: None, .. }));
}

/// 쥐인 동안 걷기 · 다른 동작은 멎는다: 무엇을 눌러도 몸은 선 자리에 그대로고 타도 구르기도 나가지 않는다. 끌려가지도 않는다.
#[test]
fn nothing_the_wanderer_presses_comes_out_while_held() {
    let t = Tuning::default();
    let (mut w, _) = hold_world(vec3(0.0, 0.0, -20.0));
    stand(&mut w, vec3(0.0, 0.0, -8.0), vec3(0.0, 0.0, -20.0));
    unfold_all(&mut w);
    until_held(&mut w, &t);
    let (at, swings) = (w.player.pos, w.player.swings);
    let mash = Actions {
        move_dir: vec2(1.0, 1.0),
        dodge: true,
        jump: true,
        parry: true,
        cast: true,
        skill1: true,
        skill2: true,
        ult: true,
        ..Default::default()
    };
    for _ in 0..90 {
        w.step(&mash, &t);
        assert_eq!(w.player.state, PState::Idle);
    }
    assert!(flat(w.player.pos, at) < 1e-3, "{:?}", w.player.pos);
    assert_eq!(w.player.swings, swings);
    assert!(w.hold_held());
}

/// 쥐고 있는 동안 시간은 아무것도 바꾸지 않는다(175-3 — 시간 제한 없음): 공격 버튼을 누른 채 600틱, 손을 뗀 채 600틱 — 실은
/// 놓이지 않고 체력도 걸음도 그대로다.
#[test]
fn six_hundred_ticks_in_the_grip_change_nothing() {
    let t = Tuning::default();
    let (mut w, r) = hold_world(vec3(0.0, 0.0, -20.0));
    stand(&mut w, vec3(0.0, 0.0, -8.0), vec3(0.0, 0.0, -20.0));
    unfold_all(&mut w);
    until_held(&mut w, &t);
    let (hp, at) = (w.player.hp, w.player.pos);
    let mut ev = Vec::new();
    // 손을 뗀 채 — 안내만 떠 있다.
    for _ in 0..600 {
        ev.extend(w.step(&Actions::default(), &t));
    }
    assert_eq!(w.hold_prompt(), Some(HoldPrompt::Grip));
    // 쥔 채.
    for _ in 0..600 {
        ev.extend(w.step(&gripping(), &t));
        assert_eq!(w.hold_prompt(), Some(HoldPrompt::Open));
    }
    assert!(w.hold_held() && w.enemies[r].alive());
    assert!(w.hold_view(1.0).unwrap().last.unwrap().gripped);
    assert_eq!(w.player.hp, hp);
    assert!(flat(w.player.pos, at) < 1e-3);
    assert_eq!(count(&ev, |e| matches!(e, Event::HoldRelease { .. })), 0);
    assert_eq!(w.kills, 0);
    // 그 뒤에 떼면 놓인다.
    let ev = w.step(&Actions::default(), &t);
    assert_eq!(count(&ev, |e| matches!(e, Event::HoldRelease { .. })), 1);
}

/// 앞에서부터 쥐고 있던 손은 끝을 건드리지 않는다(0392 12절 3): 넷째 마디가 펴지기 전부터 공격 버튼을 누르고 있던 손은 쥐인
/// 뒤에 얼마를 더 누르다 떼어도 실을 놓지 않는다 — 안내가 뜬 뒤에 **새로 누른** 손만 쥐기다.
#[test]
fn a_hand_held_from_before_does_not_let_go_when_it_opens() {
    let t = Tuning::default();
    let (mut w, r) = hold_world(vec3(0.0, 0.0, -20.0));
    stand(&mut w, vec3(0.0, 0.0, -8.0), vec3(0.0, 0.0, -20.0));
    let held = Actions {
        attack_held: true,
        ..Default::default()
    };
    w.step(&held, &t);
    unfold_all(&mut w);
    let mut ev = Vec::new();
    for _ in 0..ticks(10.0) {
        ev.extend(w.step(&held, &t));
    }
    assert!(w.hold_held(), "{:?}", w.holdfast.last);
    // 안내는 떠 있지만(쥐라고 한다) 이 손은 아직 쥔 것이 아니다.
    assert_eq!(w.hold_prompt(), Some(HoldPrompt::Grip));
    for _ in 0..60 {
        ev.extend(w.step(&Actions::default(), &t));
    }
    assert_eq!(count(&ev, |e| matches!(e, Event::HoldRelease { .. })), 0);
    assert!(w.enemies[r].alive() && w.hold_held());
    // 떼었다 다시 누르면 쥐기다 — 그 손을 떼면 놓인다.
    for _ in 0..ticks(HOLD_GRIP_MIN + 0.1) {
        ev.extend(w.step(&gripping(), &t));
    }
    ev.extend(w.step(&Actions::default(), &t));
    assert_eq!(count(&ev, |e| matches!(e, Event::HoldRelease { .. })), 1);
    assert!(w.enemies[r].released());
}

/// 새로 누르고 있다가 떼면 손이 펴지고 실이 놓인다(175-3). 안내가 뜨기 전의 누름은 세지 않는다.
#[test]
fn a_new_press_then_release_lets_the_thread_go() {
    let t = Tuning::default();
    let (mut w, r) = hold_world(vec3(0.0, 0.0, -20.0));
    stand(&mut w, vec3(0.0, 0.0, -8.0), vec3(0.0, 0.0, -20.0));
    unfold_all(&mut w);
    until_held(&mut w, &t);
    assert_eq!(w.hold_prompt(), None, "the prompt waits a breath");
    // 안내 전에 눌렀다 뗀 것은 아무 일도 아니다.
    let mut ev = Vec::new();
    for _ in 0..10 {
        ev.extend(w.step(&gripping(), &t));
    }
    ev.extend(w.step(&Actions::default(), &t));
    assert_eq!(count(&ev, |e| matches!(e, Event::HoldRelease { .. })), 0);
    let ev = grip_and_open(&mut w, &t, HOLD_GRIP_MIN + 0.05);
    assert_eq!(count(&ev, |e| matches!(e, Event::HoldRelease { .. })), 1);
    assert!(w.enemies[r].released() && !w.hold_held());
    assert_eq!(w.hold_prompt(), None);
    assert!(w.hold_view(1.0).unwrap().last.is_none());
}

/// 너무 짧게 스친 누름은 놓지 않는다(`HOLD_GRIP_MIN`초 — 다시 쥐면 된다).
#[test]
fn too_short_a_press_does_not_let_go() {
    let t = Tuning::default();
    let (mut w, r) = hold_world(vec3(0.0, 0.0, -20.0));
    stand(&mut w, vec3(0.0, 0.0, -8.0), vec3(0.0, 0.0, -20.0));
    unfold_all(&mut w);
    until_held(&mut w, &t);
    let ev = grip_and_open(&mut w, &t, HOLD_GRIP_MIN - 0.1);
    assert_eq!(count(&ev, |e| matches!(e, Event::HoldRelease { .. })), 0);
    assert!(w.enemies[r].alive() && w.hold_held());
    assert_eq!(w.hold_prompt(), Some(HoldPrompt::Grip));
    // 다시 쥐었다 떼면 놓인다.
    let ev = grip_and_open(&mut w, &t, HOLD_GRIP_MIN + 0.1);
    assert_eq!(count(&ev, |e| matches!(e, Event::HoldRelease { .. })), 1);
}

/// ④ 쥐고 있는 동안 시간이 흘러도 아무것도 바뀌지 않는다: 가닥을 흘려보내기만 하는 방랑자 앞에서 600틱 — 칸은 그대로다.
#[test]
fn time_alone_changes_nothing_while_the_knots_grip() {
    let t = Tuning::default();
    let (mut w, r) = hold_world(vec3(0.0, 0.0, -20.0));
    stand(&mut w, vec3(0.0, 0.0, -6.0), vec3(0.0, 0.0, -20.0));
    for _ in 0..600 {
        w.player.hurt.left = 1.0;
        w.step(&Actions::default(), &t);
    }
    assert_eq!(w.hold_cells(), [HOLD_CELLS; HOLD_KNOTS]);
    assert_eq!(w.enemies[r].hp, 12);
    assert!(!w.enemies[r].roused);
    assert_eq!(w.holdfast.opened(), 0);
    let _ = PLAYER_RADIUS;
}

/// 개발 창의 시험장(0392 9절 5): 2단계 앞의 마당은 가닥 하나를 받아치면 둘째 마디가 펴져 2단계가 열리고, 마지막 한 칸의 마당은
/// 가닥 하나를 받아치면 마지막 가닥이 걸린다. 마지막 가닥의 마당은 넷이 다 펴진 채다. 첫 마당은 열두 칸이 다 쥐고 있다.
#[test]
fn the_dev_yards_start_where_they_say() {
    use crate::scenario::{build, Scenario};
    let t = Tuning::default();
    let w = build(Scenario::Holdfast);
    assert_eq!(w.hold_cells(), [HOLD_CELLS; 4]);
    assert!(w.enemies[w.hold_root().unwrap()].active());

    let mut w = build(Scenario::HoldfastTwo);
    assert_eq!(w.hold_cells(), [0, 1, HOLD_CELLS, HOLD_CELLS]);
    let ev = parry_strand(&mut w, &t, 1, 8.0);
    assert!(
        ev.iter().any(|e| matches!(e, Event::HoldUnfold { .. })),
        "{ev:?}"
    );
    assert_eq!(w.holdfast.opened(), 2);
    let r = w.hold_root().unwrap();
    assert!(w.enemies[r].roused);

    let mut w = build(Scenario::HoldfastLast);
    assert_eq!(w.hold_cells(), [0, 0, 0, 1]);
    let r = w.hold_root().unwrap();
    parry_strand(&mut w, &t, 3, 8.0);
    // 넷이 다 펴졌다 — 마지막 가닥이 걸린다. 셋이 펴진 채 깨어난 싸움은 2단계였다.
    assert!(w.hold_last() && w.enemies[r].roused && w.enemies[r].alive());
}

/// 넷째 마디가 펴지는 순간 모으던 강타는 나가지 않고 풀린다(0392 12절 3 — 마지막에 쥐는 손이 강타의 쥐기와 같다). 그 손을 떼어도
/// 강타는 나가지 않는다. 다른 마디가 펴질 때는 모으던 강타가 그대로다.
#[test]
fn a_heavy_being_charged_is_let_go_when_the_fourth_knot_unfolds() {
    let t = Tuning::default();
    let (mut w, r) = hold_world(vec3(0.0, 0.0, -20.0));
    let held = Actions {
        attack_held: true,
        ..Default::default()
    };
    // 첫 마디: 모으던 강타는 그대로다.
    w.player.state = PState::Charging { t: 0.4 };
    w.hold_unfold(0);
    assert!(matches!(w.player.state, PState::Charging { .. }));
    w.hold_unfold(1);
    w.hold_unfold(2);
    assert!(w.enemies[r].alive());
    // 넷째 마디: 풀린다.
    w.player.state = PState::Charging { t: 0.4 };
    w.hold_unfold(3);
    assert!(w.hold_last());
    assert_eq!(w.player.state, PState::Idle);
    // 쥔 채로 있다가 떼어도 강타는 나가지 않는다.
    let swings = w.player.swings;
    for _ in 0..30 {
        w.step(&held, &t);
        assert_eq!(w.player.state, PState::Idle);
    }
    for _ in 0..30 {
        w.step(&Actions::default(), &t);
        assert_eq!(w.player.state, PState::Idle);
    }
    assert_eq!(w.player.swings, swings);
}

/// 그림이 읽는 모습(`HoldView` — 0392 9절 10의 몸을 끼울 자리): 몸 · 마디 넷 · 가닥이 따로 든다. 마디는 몸에서 `HOLD_SPREAD` m,
/// 대각 넷((+x, +z) · (+x, −z) · (−x, −z) · (−x, +z) 차례)이고, 펴진 마디는 쥐지 않으며, 팽팽한 가닥은 살아 있는 가닥으로 읽힌다.
#[test]
fn the_view_gives_the_body_the_four_knots_and_the_strand_apart() {
    let t = Tuning::default();
    let at = vec3(0.0, 0.0, -20.0);
    let (mut w, r) = hold_world(at);
    let v = w.hold_view(1.0).expect("the thread stands here");
    assert!(flat(v.root, at) < 1e-3 && !v.roused && !v.released && v.drag.is_none());
    let signs = [(1.0, 1.0), (1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0)];
    for (k, (sx, sz)) in signs.into_iter().enumerate() {
        let n = v.knots[k].expect("four knots");
        let d = n.at - at;
        assert!((flat(n.at, at) - HOLD_SPREAD).abs() < 1e-3, "{k}: {d:?}");
        assert!(d.x * sx > 3.0 && d.z * sz > 3.0, "{k}: {d:?}");
        assert!(n.grips && n.cells == HOLD_CELLS && n.strand.is_none());
    }
    // 가닥: 비켜서 팽팽히 남긴다.
    let kp = w.enemies[knot(&w, 0)].pos;
    let aim = kp + vec3(0.0, 0.0, 6.0);
    stand(&mut w, aim, kp);
    w.step(&Actions::default(), &t);
    hurry(&mut w);
    w.step(&Actions::default(), &t);
    sidestep_until_taut(&mut w, &t, 0, aim + vec3(1.6, 0.0, 0.0), aim);
    let v = w.hold_view(1.0).unwrap();
    let s = v.knots[0].unwrap().strand.expect("a strand lies out");
    assert!(s.live && flat(s.from, s.to) > 10.0);
    assert!((1..HOLD_KNOTS).all(|k| v.knots[k].unwrap().strand.is_none()));
    // 펴진 마디 · 놓임.
    w.hold_unfold(0);
    let v = w.hold_view(1.0).unwrap();
    let n = v.knots[0].unwrap();
    assert!(!n.grips && n.cells == 0 && n.strand.is_none());
    w.hold_unfold(1);
    assert!(w.hold_view(1.0).unwrap().roused);
    w.hold_unfold(2);
    w.hold_unfold(3);
    // 넷이 다 펴졌다: 아직 놓이지 않았다 — 마지막 가닥이 걸려 있다(예고 → 뻗음 → 쥐임이 그림에 따로 온다).
    let v = w.hold_view(1.0).unwrap();
    assert!(
        !v.released && v.last.is_none(),
        "a breath before the strand"
    );
    let mut told = false;
    for _ in 0..ticks(10.0) {
        if w.hold_held() {
            break;
        }
        w.step(&Actions::default(), &t);
        let l = w.hold_view(1.0).unwrap().last;
        told |= l.is_some_and(|l| l.tell.is_some() && !l.held);
    }
    let l = w.hold_view(1.0).unwrap().last.expect("the strand holds");
    assert!(told && l.held && !l.gripped && l.tell.is_none());
    assert!(flat(l.from, w.enemies[r].pos) < 1e-3 && flat(l.to, w.player.pos) < 1e-3);
    grip_and_open(&mut w, &t, HOLD_GRIP_MIN + 0.2);
    let v = w.hold_view(1.0).unwrap();
    assert!(v.released && v.last.is_none());
    assert!(!w.enemies[r].alive());
}
