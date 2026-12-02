//! 고인 물(0301): 물 칸을 걸으면 파문, 내려앉으면 물 튀김 — 사건만 나고 걸음은 그대로.
use super::*;

/// 12×12칸(2m) 평지, 가운데 6×6칸이 물이면 `wet`.
fn pond(wet: bool) -> World {
    let mut w = World::new("test", 20.0);
    let mut g = Ground::new(12, 12, 2.0, vec![crate::ground::Cell::Flat(0.0); 144]);
    if wet {
        for z in 3..9 {
            for x in 3..9 {
                g.wet[z * 12 + x] = true;
            }
        }
    }
    w.ground = Some(g);
    w.player.pos = Vec3::ZERO;
    w.player.prev = Vec3::ZERO;
    w
}

fn walk(w: &mut World, ticks: usize, a: &Actions) -> Vec<Event> {
    let t = Tuning::default();
    (0..ticks).flat_map(|_| w.step(a, &t)).collect()
}

/// 물속을 걸으면 걸음마다 파문이 나고, 서 있으면 나지 않는다. 마른 땅에서는 어느 쪽도 없다.
#[test]
fn walking_in_water_leaves_a_ripple_each_stride_and_standing_leaves_none() {
    let east = Actions {
        move_dir: vec2(1.0, 0.0),
        ..Default::default()
    };
    let wades = |ev: &[Event]| {
        ev.iter()
            .filter(|e| matches!(e, Event::Wade { foe: false, .. }))
            .count()
    };
    let mut w = pond(true);
    assert_eq!(wades(&walk(&mut w, 60, &Actions::default())), 0);
    let ev = walk(&mut w, 60, &east);
    // 입력 기준(`Basis`)이 방위를 정한다 — 걸은 거리는 자리의 길이로.
    let p = w.player.pos;
    let gone = vec2(p.x, p.z).length();
    let n = wades(&ev);
    assert!(
        gone > 2.0 && p.x.abs().max(p.z.abs()) < 5.9,
        "walked {gone} m — still in the pond"
    );
    assert_eq!(n, (gone / crate::tuning::WADE_STRIDE) as usize, "{gone} m");
    assert!(!ev.iter().any(|e| matches!(e, Event::Splash { .. })));
    let mut dry = pond(false);
    let ev = walk(&mut dry, 60, &east);
    assert_eq!(wades(&ev), 0);
    // 물은 걸음을 바꾸지 않는다(0301 — 그림 · 소리만): 같은 누름이면 같은 자리.
    assert_eq!(dry.player.pos, w.player.pos);
}

/// 구르기가 물 칸에서 끝나면 물 튀김 한 번, 뛰어서 물에 내려앉아도 한 번. 마른 땅에서는 없다.
#[test]
fn a_roll_or_a_jump_that_ends_in_water_splashes_once() {
    let splashes = |ev: &[Event]| {
        ev.iter()
            .filter(|e| matches!(e, Event::Splash { .. }))
            .count()
    };
    for (act, name) in [
        (
            Actions {
                dodge: true,
                ..Default::default()
            },
            "roll",
        ),
        (
            Actions {
                jump: true,
                ..Default::default()
            },
            "jump",
        ),
    ] {
        let mut w = pond(true);
        let mut ev = walk(&mut w, 1, &act);
        ev.extend(walk(&mut w, 120, &Actions::default()));
        assert_eq!(splashes(&ev), 1, "{name}");
        let mut dry = pond(false);
        let mut ev = walk(&mut dry, 1, &act);
        ev.extend(walk(&mut dry, 120, &Actions::default()));
        assert_eq!(splashes(&ev), 0, "{name} on dry ground");
    }
}
