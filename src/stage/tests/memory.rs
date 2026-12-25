//! 기억의 자리(0392 5절 끝 · 9절 8)의 규칙 — 곁방 넷 · 들어서야 깬다 · 떨구지 않는다 · 마디 한 칸.
use super::*;
use crate::enemy::Enemy;
use crate::tuning::{FIELD_WAKE, HOLD_CELLS, HOLD_KNOTS};

fn below() -> &'static StageDef {
    STAGES
        .iter()
        .copied()
        .find(|d| d.find_prefix == "below")
        .unwrap()
}

fn memory(w: &World, k: usize) -> Option<&Enemy> {
    w.enemies.iter().find(|e| e.memory == Some(k as u8))
}

/// 칸 `(x, z)`의 가운데(기억의 표지에서 칸 수로 잰다 — 한 칸 2 m).
fn cell_pos(run: &StageRun, x: usize, z: usize) -> Vec3 {
    let m = run.level.marks_of(MEMORY_GLYPH).next().unwrap();
    let (mx, mz) = run.level.cell_of(m).unwrap();
    m + vec3(
        (x as f32 - mx as f32) * 2.0,
        0.0,
        (z as f32 - mz as f32) * 2.0,
    )
}

/// `k`째 방의 문 칸(터 밖 — 터의 칸과 맞닿은 걸을 수 있는 칸)과 그 바로 안쪽 칸.
fn door_of(run: &StageRun, k: usize) -> (Vec3, Vec3) {
    let (x0, x1, z0, z1) = run.memories.grounds[k];
    let inside = |x: usize, z: usize| (x0..=x1).contains(&x) && (z0..=z1).contains(&z);
    for z in z0..=z1 {
        for x in x0..=x1 {
            for (dx, dz) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)] {
                let (nx, nz) = ((x as i32 + dx) as usize, (z as i32 + dz) as usize);
                if !inside(nx, nz) && run.level.walkable(nx, nz) {
                    return (cell_pos(run, nx, nz), cell_pos(run, x, z));
                }
            }
        }
    }
    panic!("room {k} has no door");
}

fn put(run: &mut StageRun, w: &mut World, p: Vec3) {
    w.player.pos = p;
    w.player.prev = p;
    w.unhurt = true;
    run.intro = 0.0;
    run.first_card = true;
}

fn fell(w: &mut World, k: usize) {
    let e = w
        .enemies
        .iter_mut()
        .find(|e| e.memory == Some(k as u8))
        .expect("the memory stands");
    e.hp = 0;
    e.state = EState::Dead;
}

/// 0392 9절 8: 기억의 자리는 뿌리 아래에만 넷 — 막 I ~ III의 문지기 넷이 저마다의 마디를 맡는다. 방은 본 길 밖이다: 방 넷을 다
/// 막아도 깨어난 자리에서 화로 셋 · 문 장치 · 상자 · 마지막 자리가 걸어서 이어진다. 방 안은 맨바닥이다 — 기억의 표지 말고는 아무
/// 표지도(화로 · 상자 · 숨은 물건 · 손잡이 · 장치 · 적) 없고, 떼 마당도 서지 않는다.
#[test]
fn the_memory_rooms_stand_off_the_main_path_with_bare_floors() {
    for d in STAGES.iter().filter(|d| d.find_prefix != "below") {
        assert!(d.memories.is_empty(), "{}", d.find_prefix);
        assert_eq!(d.map.chars().filter(|c| *c == MEMORY_GLYPH).count(), 0);
    }
    let def = below();
    let (run, w) = StageRun::start(def);
    assert_eq!(def.memories.len(), 4);
    assert_eq!(run.level.marks_of(MEMORY_GLYPH).count(), 4);
    assert_eq!(run.memories.grounds.len(), 4);
    let kinds: Vec<Kind> = def.memories.iter().map(|m| m.kind).collect();
    for k in [
        Kind::Warden,
        Kind::Bellkeeper,
        Kind::Mossward,
        Kind::Overseer,
    ] {
        assert!(kinds.contains(&k), "{k:?}");
        let d = crate::species::def(k);
        assert!(d.boss && !d.field, "{k:?} is a keeper of an earlier region");
    }
    let mut knots: Vec<u8> = def.memories.iter().map(|m| m.knot).collect();
    knots.sort_unstable();
    assert_eq!(knots, (0..HOLD_KNOTS as u8).collect::<Vec<_>>());
    // 막의 차례가 마디의 차례다.
    for (kind, knot) in [
        (Kind::Warden, 0),
        (Kind::Bellkeeper, 1),
        (Kind::Mossward, 2),
        (Kind::Overseer, 3),
    ] {
        assert!(def
            .memories
            .iter()
            .any(|m| m.kind == kind && m.knot == knot));
    }
    // 방마다 제 기억이 제 방 한가운데에 엎드려 있다.
    for (k, p) in run.level.marks_of(MEMORY_GLYPH).enumerate() {
        assert_eq!(run.memory_ground(p), Some(k));
        let e = memory(&w, k).expect("stands");
        assert_eq!(e.kind, def.memories[k].kind);
        assert!(e.lying() && e.boss && e.field && e.hp == crate::tuning::MEMORY_HP);
        assert!(e.pos.distance(p) < 0.1);
        let (x0, x1, z0, z1) = run.memories.grounds[k];
        assert!(
            x1 - x0 >= 7 && z1 - z0 >= 7,
            "room {k} is wide enough to fight in"
        );
    }
    // 방 안의 표지는 기억뿐이다.
    for (c, p) in &run.level.marks {
        if *c != MEMORY_GLYPH {
            assert!(
                run.memory_ground(*p).is_none(),
                "{c:?} stands in a memory room"
            );
        }
    }
    for e in w.enemies.iter().filter(|e| e.memory.is_none()) {
        assert!(run.memory_ground(e.pos).is_none(), "{:?}", e.kind);
    }
    for p in &run.horde_at {
        assert!(run.memory_ground(*p).is_none(), "a horde in a memory room");
    }
    // 방 넷을 막아도 본 길은 이어진다.
    let (lw, lh) = (run.level.w, run.level.h);
    let start = run.level.cell_of(run.level.player_start).unwrap();
    let mut seen = vec![false; lw * lh];
    let mut q = std::collections::VecDeque::from([start]);
    seen[start.1 * lw + start.0] = true;
    while let Some((x, z)) = q.pop_front() {
        for (dx, dz) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)] {
            let (nx, nz) = (x as i32 + dx, z as i32 + dz);
            if nx < 0 || nz < 0 || nx as usize >= lw || nz as usize >= lh {
                continue;
            }
            let (nx, nz) = (nx as usize, nz as usize);
            let open =
                run.level.walkable(nx, nz) && run.memory_ground(cell_pos(&run, nx, nz)).is_none();
            if open && !seen[nz * lw + nx] {
                seen[nz * lw + nx] = true;
                q.push_back((nx, nz));
            }
        }
    }
    let reached = |p: Vec3| {
        let (x, z) = run.level.cell_of(p).unwrap();
        seen[z * lw + x]
    };
    assert_eq!(run.rests.len(), 3);
    for r in &run.rests {
        assert!(reached(*r), "a hearth");
    }
    assert!(reached(run.lever.expect("the gate device")));
    assert!(
        reached(run.level.marks_of('W').next().unwrap()),
        "the last place"
    );
    for c in &run.chest.at {
        assert!(reached(*c), "the chest");
    }
}

/// 0392 9절 8: 기억은 제 방에 **들어서야** 일어난다 — 문 칸에 서서 기다려도 엎드린 채다(다가가서 깨는 필드 보스와 다르다).
/// 들어서면 카드 · 낮은 땅울림(앱에 한 번) · 띠("다시 맺힌 …") — 다 서면 싸운다. 방을 나서면 쫓지 않고 돌아가 가득 찬 채
/// 다시 엎드리고 띠가 걷힌다. 그 사이 스테이지의 단계 · 구역 · 문 · 문지기는 그대로다.
#[test]
fn a_memory_wakes_only_inside_its_room_and_sleeps_again_when_the_wanderer_leaves() {
    let t = Tuning::default();
    let def = below();
    for k in 0..def.memories.len() {
        let (mut run, mut w) = StageRun::start(def);
        let (door, inside) = door_of(&run, k);
        assert!(run.memory_ground(door).is_none() && run.memory_ground(inside) == Some(k));
        put(&mut run, &mut w, door);
        run.zone = run.zone_at(door);
        let (phase, zone, gate) = (run.phase, run.zone, run.gate_closed);
        for _ in 0..180 {
            put(&mut run, &mut w, door);
            w.step(&Actions::default(), &t);
            run.tick(&mut w, 1.0 / 60.0);
        }
        assert!(
            memory(&w, k).unwrap().lying(),
            "room {k}: waiting at the door wakes nothing"
        );
        assert!(!run.take_memory_woke());
        for _ in 0..3 {
            put(&mut run, &mut w, inside);
            w.step(&Actions::default(), &t);
            run.tick(&mut w, 1.0 / 60.0);
        }
        assert!(memory(&w, k).unwrap().waking, "room {k}");
        assert!(
            run.take_memory_woke() && !run.take_memory_woke(),
            "told once"
        );
        assert_eq!(
            run.card.map(|c| crate::i18n::tr(c.0)),
            Some(crate::i18n::tr(|s| s.memory_wakes))
        );
        let bar = run.bar_boss(&w).expect("a bar while it rises");
        assert_eq!(bar.memory, Some(k as u8));
        assert_eq!(
            crate::i18n::tr(run.bar_name(bar)),
            crate::i18n::tr(def.memories[k].name)
        );
        assert_ne!(
            crate::i18n::tr(run.bar_name(bar)),
            crate::i18n::tr(bar.def().name),
            "its own name, not the keeper's"
        );
        for _ in 0..(FIELD_WAKE * 60.0) as usize + 5 {
            put(&mut run, &mut w, inside);
            w.step(&Actions::default(), &t);
            run.tick(&mut w, 1.0 / 60.0);
        }
        let e = memory(&w, k).unwrap();
        assert!(e.active() && e.lockable(), "room {k}: it fights");
        // 다른 방의 기억은 그대로 엎드려 있다.
        for o in (0..def.memories.len()).filter(|o| *o != k) {
            assert!(memory(&w, o).unwrap().lying());
        }
        // 다쳐서 방을 나선다.
        w.enemies
            .iter_mut()
            .find(|e| e.memory == Some(k as u8))
            .unwrap()
            .hp /= 2;
        put(&mut run, &mut w, door);
        w.step(&Actions::default(), &t);
        run.tick(&mut w, 1.0 / 60.0);
        assert!(
            memory(&w, k).unwrap().retreating(),
            "room {k}: it turns home"
        );
        assert!(run.boss_bar(&w).is_none());
        let mut lies = false;
        for _ in 0..60 * 30 {
            put(&mut run, &mut w, door);
            w.step(&Actions::default(), &t);
            run.tick(&mut w, 1.0 / 60.0);
            if memory(&w, k).unwrap().lying() {
                lies = true;
                break;
            }
        }
        let e = memory(&w, k).unwrap();
        assert!(
            lies && e.hp == e.max_hp,
            "room {k}: it lies down again, whole"
        );
        assert!(run.memory_ground(e.pos) == Some(k));
        assert_eq!((run.phase, run.zone, run.gate_closed), (phase, zone, gate));
        let keeper = &w.enemies[run.boss.unwrap()];
        assert!(!keeper.waking && !keeper.active());
    }
}

/// 0392 9절 8: 곁방의 싸움은 스테이지의 단계를 바꾸지 않는다 — 문이 열린 뒤(문지기가 깰 수 있는 단계)에 마지막 자리와 같은 줄에
/// 있는 방(권양지기의 방)에 들어서 싸워도 문은 닫히지 않고 문지기는 깨지 않으며 "가장 아래" 카드도 뜨지 않는다. 기억이
/// 쓰러져도 단계는 그대로고 핵은 서지 않는다.
#[test]
fn a_memory_fight_never_moves_the_stage_phase_or_wakes_the_keeper() {
    let t = Tuning::default();
    let def = below();
    let (mut run, mut w) = StageRun::start(def);
    let last = def.zones.len() - 1;
    let marks: Vec<Vec3> = run.level.marks_of(MEMORY_GLYPH).collect();
    let k = (0..def.memories.len())
        .find(|k| run.zone_at(marks[*k]) == last)
        .expect("one room lies level with the last place");
    assert_eq!(def.memories[k].kind, Kind::Overseer);
    run.set_gate_opened(&mut w, true);
    assert_eq!(run.phase, Phase::GateOpen);
    // 문은 남쪽 벽에 있다. 방 안에서는 마지막 자리와 같은 줄(기억의 북쪽 두 칸)에 선다.
    let (door, _) = door_of(&run, k);
    let inside = marks[k] + vec3(0.0, 0.0, -4.0);
    assert!(run.memory_ground(inside) == Some(k) && run.zone_at(inside) == last);
    put(&mut run, &mut w, door);
    run.zone = run.zone_at(door);
    let zone = run.zone;
    for _ in 0..(FIELD_WAKE * 60.0) as usize + 120 {
        put(&mut run, &mut w, inside);
        w.step(&Actions::default(), &t);
        run.tick(&mut w, 1.0 / 60.0);
    }
    assert!(memory(&w, k).unwrap().active());
    assert_eq!((run.phase, run.zone), (Phase::GateOpen, zone));
    assert!(!run.gate_closed);
    let keeper = &w.enemies[run.boss.unwrap()];
    assert!(!keeper.waking && !keeper.active());
    fell(&mut w, k);
    put(&mut run, &mut w, inside);
    w.step(&Actions::default(), &t);
    run.tick(&mut w, 1.0 / 60.0);
    assert_eq!((run.phase, run.zone), (Phase::GateOpen, zone));
    assert!(run.core.is_none() && run.take_boss_down().is_none());
}

/// 0392 9절 8: 쓰러진 기억은 아무것도 떨구지 않는다 — 잔불 · 핵 · 아이템(잡몹 · 엘리트 · 문지기 · 필드 보스의 떨굼 어느 줄에도
/// 들지 않는다) · 처음의 덤. 앱에는 이긴 기억의 자리만 한 번 알린다. 이긴 기억은 그 판에 다시 서지 않는다(쉬어도 · 쓰러졌다
/// 일어나도) — 다른 기억과 보통 적은 여느 때처럼 다시 선다. 다음 판에는 넷이 다시 선다.
#[test]
fn a_fallen_memory_drops_nothing_and_stays_down_this_run() {
    let def = below();
    for k in 0..def.memories.len() {
        let (mut run, mut w) = StageRun::start(def);
        let i = entrance_rest(&run);
        let (_, inside) = door_of(&run, k);
        put(&mut run, &mut w, inside);
        let mobs = w.enemies.len();
        // 남는 불씨가 걸려 있어도 값은 0이다.
        {
            let e = w
                .enemies
                .iter_mut()
                .find(|e| e.memory == Some(k as u8))
                .unwrap();
            e.kindled = 3;
            assert_eq!(e.ember_worth(2.0), 0);
        }
        fell(&mut w, k);
        w.drops.clear();
        let phase = run.phase;
        for _ in 0..3 {
            tick(&mut run, &mut w, Actions::default());
        }
        assert!(w.drops.is_empty(), "room {k}: no embers");
        assert!(run.item_drops.is_empty() && run.core.is_none());
        assert!(run.take_boss_down().is_none() && run.take_field_down().is_none());
        assert!(run.take_mobs_down().is_empty() && run.take_elites_down().is_empty());
        assert!(run.take_elites_new().is_empty());
        assert_eq!(run.take_memories_won(), vec![k]);
        assert!(run.take_memories_won().is_empty(), "told once");
        assert_eq!(run.phase, phase);
        assert_eq!(run.memories_won(), (1, 4));
        rest_now(&mut run, &mut w, i);
        assert!(memory(&w, k).is_none(), "resting does not raise it");
        assert_eq!(w.enemies.len(), mobs - 1, "everything else stands again");
        for o in (0..def.memories.len()).filter(|o| *o != k) {
            assert!(memory(&w, o).unwrap().lying());
        }
        w.player.hp = 0;
        w.player.flask = 0;
        assert_eq!(
            tick(&mut run, &mut w, Actions::default()),
            StageOut::Respawned
        );
        assert!(memory(&w, k).is_none(), "nor does falling");
    }
    let (_, w) = StageRun::start(def);
    assert!((0..4).all(|k| memory(&w, k).is_some_and(|e| e.lying())));
}

fn cells(w: &World) -> [i32; HOLD_KNOTS] {
    w.hold_cells()
}

/// 0392 5절 끝 · 9절 8 · 12절 2: 기억을 하나도 이기지 않았으면 마지막 자리의 마디는 넷 다 가득(열두 칸)이다. 이긴 기억마다 **그
/// 기억의 마디**가 처음부터 한 칸 풀린 채 선다 — 다른 마디는 그대로. 그 칸은 쉬어도 · 쓰러졌다 일어나도 남는다(마디가 견디는
/// 것은 보상도 견딘다). 넷을 다 이기면 여덟 칸. 띠(뿌리의 체력 = 남은 칸의 합)도 같이 준다.
#[test]
fn each_memory_won_stands_its_knot_one_cell_loose_through_a_rest_and_a_fall() {
    let def = below();
    let (mut run, mut w) = StageRun::start(def);
    let i = entrance_rest(&run);
    tick(&mut run, &mut w, Actions::default());
    assert_eq!(
        cells(&w),
        [HOLD_CELLS; HOLD_KNOTS],
        "no memory won: twelve cells"
    );
    let mut want = [HOLD_CELLS; HOLD_KNOTS];
    for k in 0..def.memories.len() {
        let (_, inside) = door_of(&run, k);
        put(&mut run, &mut w, inside);
        fell(&mut w, k);
        for _ in 0..3 {
            tick(&mut run, &mut w, Actions::default());
        }
        want[def.memories[k].knot as usize] = HOLD_CELLS - 1;
        assert_eq!(cells(&w), want, "after memory {k}");
        let root = &w.enemies[w.hold_root().unwrap()];
        assert_eq!(root.hp, want.iter().sum::<i32>());
        rest_now(&mut run, &mut w, i);
        tick(&mut run, &mut w, Actions::default());
        assert_eq!(cells(&w), want, "after a rest");
        w.player.hp = 0;
        w.player.flask = 0;
        assert_eq!(
            tick(&mut run, &mut w, Actions::default()),
            StageOut::Respawned
        );
        tick(&mut run, &mut w, Actions::default());
        assert_eq!(cells(&w), want, "after a fall");
    }
    assert_eq!(cells(&w).iter().sum::<i32>(), 8);
    // 풀린 칸은 싸움 안에서도 그대로다: 그 마디는 두 번이면 펴진다.
    let knot = w.hold_knot(0).unwrap();
    assert_eq!(
        (w.enemies[knot].hp, w.enemies[knot].max_hp),
        (2, HOLD_CELLS)
    );
}

/// 0392 12절 2(걸음 8에서 정했다): 보상은 **판의 것**이다 — 기록에서 세지 않는다. 앱이 판의 기억(이긴 기억의 비트)을 알리면
/// (지역을 떠났다 돌아왔을 때) 그 기억은 서지 않고 그 마디는 한 칸 풀려 선다. 알리지 않으면(새 판 · 그만두고 이어 한 판) 기록에
/// 이긴 기억이 적혀 있어도 넷이 다시 서고 열두 칸이다 — 스테이지는 기록을 읽지 않는다. 기록의 이름은 여정의 목표만 센다.
#[test]
fn the_loose_cell_belongs_to_the_run_not_the_record() {
    let def = below();
    let (mut run, mut w) = StageRun::start(def);
    run.set_memories_won(&mut w, 0b0101);
    tick(&mut run, &mut w, Actions::default());
    let mut want = [HOLD_CELLS; HOLD_KNOTS];
    want[def.memories[0].knot as usize] -= 1;
    want[def.memories[2].knot as usize] -= 1;
    assert_eq!(cells(&w), want);
    assert!(memory(&w, 0).is_none() && memory(&w, 2).is_none());
    assert!(memory(&w, 1).is_some() && memory(&w, 3).is_some());
    assert_eq!(run.memories_won(), (2, 4));
    assert!(run.take_memories_won().is_empty(), "nothing new to tell");
    // 새 판(또는 이어 한 판): 기록에 넷이 다 적혀 있어도 처음 그대로.
    let mut p = crate::save::Progress::default();
    for k in 0..4 {
        p.note_memory(memory_id(def.find_prefix, k));
    }
    let goal = crate::journey::GOALS
        .iter()
        .find(|g| g.id == "b.memory")
        .unwrap();
    assert!(
        crate::journey::done(goal, &p),
        "the journey counts the record"
    );
    let (mut run, mut w) = StageRun::start(def);
    tick(&mut run, &mut w, Actions::default());
    assert_eq!(cells(&w), [HOLD_CELLS; HOLD_KNOTS]);
    assert!((0..4).all(|k| memory(&w, k).is_some()));
}
