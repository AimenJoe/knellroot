//! 빠져나가는 캔슬(0289 2 — 사장 "공격중 캔슬 (구르기 혹은 점프 혹은 기술로), 기술중 캔슬 (구르기 혹은 점프로). 구르기 중 점프 캔슬
//! 필요함."): 평타 · 강타 → 구르기 · 점프 · 스킬은 활성이 끝나면, 스킬 → 패링 · 구르기 · 점프는 누른 틱에(0358),
//! 구르기 → 점프는 `DODGE_JUMP_CANCEL` — 그 전에 **한 번** 누른 것도 그때 나간다(받아 두는 시간보다 캔슬 시점이 늦어도).
use super::*;
use crate::skills::{Id as Sk, Loadout, Pick, Slot, Ult};

fn armed(wpn: weapons::Id, sk: Sk) -> World {
    let mut w = World::new("test", 30.0);
    w.set_weapon(wpn);
    w.set_skills(Loadout {
        slots: [
            Slot {
                id: sk,
                rank: 1,
                pick: Pick::A,
            },
            Slot {
                id: Sk::Whirl,
                rank: 0,
                pick: Pick::A,
            },
        ],
        ult: 0,
        great: Ult::Flurry,
    });
    w
}

/// `first`를 누르고 다음 틱에 `then`을 **한 번** 누른다 — `want`가 된 틱(첫 누름에서 센다).
fn once_then(
    w: &mut World,
    t: &Tuning,
    first: Actions,
    then: Actions,
    want: fn(&PState) -> bool,
) -> Option<usize> {
    w.step(&first, t);
    w.step(&then, t);
    if want(&w.player.state) {
        return Some(1);
    }
    (2..120).find(|_| {
        w.step(&Actions::default(), t);
        want(&w.player.state)
    })
}

fn press(f: fn(&mut Actions)) -> Actions {
    let mut a = Actions::default();
    f(&mut a);
    a
}
fn swing() -> Actions {
    press(|a| a.attack = true)
}
fn roll() -> Actions {
    press(|a| a.dodge = true)
}
fn leap() -> Actions {
    press(|a| a.jump = true)
}
fn skill() -> Actions {
    press(|a| a.skill1 = true)
}

/// 평타 첫 타 → 구르기 · 점프 · 스킬: 무기마다 활성이 끝나는 틱에 나간다 — 선딜 · 활성 동안은 아니다. 들어 올림이 길어 받아 두는
/// 시간보다 늦게 끝나는 대검도 한 번 누른 것이 나간다.
#[test]
fn a_swing_gives_way_to_a_roll_jump_or_skill_once_its_blow_is_out() {
    let t = Tuning::default();
    let checks: [(Actions, fn(&PState) -> bool); 3] = [
        (roll(), |s| matches!(s, PState::Dodge { .. })),
        (leap(), |s| matches!(s, PState::Jump { .. })),
        (skill(), |s| matches!(s, PState::Skill { .. })),
    ];
    for (wpn, sk) in [
        (weapons::Id::Sword, Sk::Whirl),
        (weapons::Id::Hammer, Sk::Quake),
        (weapons::Id::Greatsword, Sk::Plunge),
        (weapons::Id::Spear, Sk::Withdraw),
    ] {
        let (s0, a0, _) = hit_times(&t, wpn.def(), 0);
        let out = ((s0 + a0) / TICK_DT).ceil() as usize;
        for (then, want) in checks {
            let mut w = armed(wpn, sk);
            let got = once_then(&mut w, &t, swing(), then, want).expect("comes out");
            assert!(
                got + 1 >= out && got <= out + 1,
                "{wpn:?} {then:?}: {got} vs {out}"
            );
        }
    }
    // 대검의 들어 올림은 받아 두는 시간(`attack.buffer s`)보다 길다 — 그래도 한 번 누른 구르기가 나간다.
    let (s0, a0, _) = hit_times(&t, weapons::Id::Greatsword.def(), 0);
    assert!(s0 + a0 > t[P::AttackBuffer]);
}

/// 대검의 무게(0284)는 그대로: 마구 누른 다음 타는 거둠(`GREATSWORD_RECOVER`)이 지나야 — 구르기로 빠지는 때보다 늦다.
#[test]
fn the_greatsword_rolls_out_earlier_than_it_swings_again() {
    let t = Tuning::default();
    let mut w = armed(weapons::Id::Greatsword, Sk::Plunge);
    let roll = once_then(&mut w, &t, swing(), roll(), |s| {
        matches!(s, PState::Dodge { .. })
    })
    .unwrap();
    let mut w = armed(weapons::Id::Greatsword, Sk::Plunge);
    w.step(&swing(), &t);
    let again = (1..120)
        .find(|_| {
            w.step(&swing(), &t);
            matches!(w.player.state, PState::Attack { hit: 1, .. })
        })
        .unwrap();
    let g = weapons::Id::Greatsword.def();
    let (s0, a0, r0) = hit_times(&t, g, 0);
    let want = ((s0 + a0 + r0 * g.combo[0].cancel) / TICK_DT).ceil() as usize;
    assert!(
        again + 1 >= want,
        "the recovery still binds the next swing: {again} vs {want}"
    );
    assert!(roll < again, "roll {roll} vs next swing {again}");
}

/// 스킬 → 점프(0358 — 사장 "점프도 캔슬 시켜. 다 방어행동이니까"): 시동 안에서 눌러도 그 틱에 뛴다. 스킬은 한 번만 시작되고
/// (끊었다고 다시 나가지 않는다), 시동 안에서 끊었으니 놓는 스킬(시드는 그늘)은 아무것도 놓지 않고 대기를 돌려받는다.
#[test]
fn a_skill_gives_way_to_a_jump_at_once_and_starts_once() {
    let t = Tuning::default();
    for (wpn, sk) in [
        (weapons::Id::Greatsword, Sk::Plunge),
        (weapons::Id::Sword, Sk::Whirl),
        (weapons::Id::Wand, Sk::Blight),
    ] {
        let mut w = armed(wpn, sk);
        let mut fired = w.step(&skill(), &t);
        assert!(matches!(w.player.state, PState::Skill { .. }), "{sk:?}");
        fired.extend(w.step(&leap(), &t));
        assert!(
            matches!(w.player.state, PState::Jump { .. }),
            "{sk:?}: {:?}",
            w.player.state
        );
        for _ in 0..120 {
            fired.extend(w.step(&Actions::default(), &t));
        }
        let starts = fired
            .iter()
            .filter(|e| matches!(e, Event::SkillStart { .. }))
            .count();
        assert_eq!(starts, 1, "{sk:?}: the skill starts once");
        assert_eq!(
            w.player.skill.cd[sk.index()],
            0.0,
            "{sk:?}: nothing came out — the cooldown comes back"
        );
        if sk == Sk::Blight {
            assert!(w.skill_fields.is_empty(), "no shade laid");
        }
    }
}

/// 구르기 → 점프: `DODGE_JUMP_CANCEL`의 몫에서(공격으로 끊는 `dodge.cancel x`보다 이르게), 점프의 기력은 그대로 든다.
#[test]
fn a_roll_gives_way_to_a_jump_part_way() {
    let t = Tuning::default();
    let mut w = World::new("test", 30.0);
    let jump_at = (t[P::DodgeTime] * crate::tuning::DODGE_JUMP_CANCEL / TICK_DT).ceil() as usize;
    let got = once_then(&mut w, &t, roll(), leap(), |s| {
        matches!(s, PState::Jump { .. })
    })
    .unwrap();
    assert!(
        got + 1 >= jump_at && got <= jump_at + 1,
        "{got} vs {jump_at}"
    );
    let spent = 100.0 - w.player.stamina;
    assert!(
        (spent - t[P::StaminaDodge] - t[P::JumpStamina]).abs() < 1e-3,
        "both cost: {spent}"
    );
    assert!(t[crate::tuning::P::DodgeCancel] > crate::tuning::DODGE_JUMP_CANCEL);
}
