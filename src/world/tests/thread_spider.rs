//! 실 거미(0388 6절 — 빈 자리의 생명체): 덤비지 않는다. 곁의 실(실벽 · 다리) 위를 오가다가, 그 실이 예고를 시작하면(벽이 쓰러지기 ·
//! 다리가 흔들리기 시작하면) 실을 타고 위로 올라가 사라지고, 쓰러진 벽 · 새로 누운 다리 위로 내려온다 — 깔리거나 끌려 내려가지
//! 않는다. 서 있는 벽의 낯에 있거나 올라가 있는 동안은 맞지 않는다. 락온 · 알아차림에 들지 않는다.
use super::*;
use crate::enemy::Strand;
use crate::tuning::{SEAM_FALL_TELE, SEAM_GATHER, SEAM_SWAY, SPIDER_CLIMB, TICK_DT};
use crate::world::seam::{BridgeState, Seam, WallState};

fn ticks(secs: f32) -> usize {
    (secs / TICK_DT).ceil() as usize
}

fn steps(w: &mut World, t: &Tuning, n: usize) {
    for _ in 0..n {
        w.step(&Actions::default(), t);
    }
}

/// 구덩이: x -4 ~ 4(다섯 칸) × z -6 · -8(두 줄), 칸 2 m.
fn pits() -> Vec<Vec3> {
    let mut v = Vec::new();
    for z in [-6.0, -8.0] {
        for x in [-4.0, -2.0, 0.0, 2.0, 4.0] {
            v.push(vec3(x, 0.0, z));
        }
    }
    v
}

/// 가운데 열(x 0)에 다리 하나, 짝 자리는 서쪽 열(x -4) — 거미 하나를 다리 곁(남쪽 끝 너머)에 세워 앉힌다. 방랑자는 먼 곳.
fn bridge_world() -> (World, usize) {
    let mut w = World::new("test", 40.0);
    let mut s = Seam::new(pits(), 2.0);
    s.add_bridge(
        (
            &[vec3(0.0, 0.0, -6.0), vec3(0.0, 0.0, -8.0)],
            vec3(1.5, 0.0, -4.0),
        ),
        (
            &[vec3(-4.0, 0.0, -6.0), vec3(-4.0, 0.0, -8.0)],
            vec3(-2.5, 0.0, -4.0),
        ),
    );
    w.seam = s;
    w.sync_seam();
    w.player.pos = vec3(20.0, 0.0, 20.0);
    w.player.prev = w.player.pos;
    let i = w.spawn(Kind::ThreadSpider, vec3(0.5, 0.0, -3.5));
    w.enemies[i].place(0.0);
    assert!(w.seat_spider(i));
    (w, i)
}

/// 구덩이 남쪽 가장자리(z -4)에 북으로 쓰러지는 실벽 하나(띠 6 m) — 거미 하나를 벽 남쪽(걷는 쪽)에 세워 앉힌다.
fn wall_world() -> (World, usize) {
    let mut w = World::new("test", 40.0);
    let mut s = Seam::new(pits(), 2.0);
    s.add_wall(
        &[vec3(0.0, 0.0, -4.0)],
        &[vec3(-2.0, 0.0, -4.0), vec3(2.0, 0.0, -4.0)],
        vec3(0.0, 0.0, -1.0),
        6.0,
    );
    w.seam = s;
    w.sync_seam();
    w.player.pos = vec3(20.0, 0.0, 20.0);
    w.player.prev = w.player.pos;
    let i = w.spawn(Kind::ThreadSpider, vec3(0.0, 0.0, -1.5));
    w.enemies[i].place(0.0);
    assert!(w.seat_spider(i));
    (w, i)
}

/// 앉히면 가까운 실 위로 옮긴다: 누운 다리면 땅 위의 길(맞는 몸 — 락온 · 알아차림 밖, 잔불 0), 서 있는 벽이면 벽의 걷는 쪽 낯 높이
/// (맞지 않고 몸이 걸리지 않는다). 실이 없으면 앉지 않는다.
#[test]
fn a_thread_spider_is_seated_on_the_nearest_strand_and_is_harmless() {
    let (mut w, i) = bridge_world();
    let en = &mut w.enemies[i];
    let pc = en.perch.expect("seated");
    assert_eq!(pc.on, Strand::Bridge(0));
    assert_eq!((pc.up, pc.lift), (0.0, 0.0));
    assert!(
        en.pos.x.abs() < 1e-3 && (-8.5..=-5.5).contains(&en.pos.z),
        "{:?}",
        en.pos
    );
    assert!(en.harmless() && !en.lockable() && en.def().embers == 0);
    assert!(!en.notice());
    assert!(en.active() && !en.aloft());

    let (w, i) = wall_world();
    let en = &w.enemies[i];
    let pc = en.perch.expect("seated");
    assert_eq!(pc.on, Strand::Wall(0));
    assert!(pc.lift > 0.0 && pc.up == 0.0);
    let body = w.seam.walls[0].body;
    assert!(
        en.pos.z >= body.max.z - 1e-3,
        "걷는 쪽(남쪽) 낯 {:?}",
        en.pos
    );
    assert!(en.aloft() && !en.active(), "벽 낯의 거미는 맞지 않는다");

    let mut bare = World::new("test", 40.0);
    let j = bare.spawn(Kind::ThreadSpider, Vec3::ZERO);
    assert!(!bare.seat_spider(j));
}

/// 누운 다리 위를 오간다: 두 끝 가까이에서 돌아서고, 다리의 걷는 띠 밖으로 나가지 않는다.
#[test]
fn a_thread_spider_crawls_back_and_forth_along_a_lying_bridge() {
    let t = Tuning::default();
    let (mut w, i) = bridge_world();
    let spot = w.seam.bridges[0].spots[0].clone();
    let mut zs = Vec::new();
    for _ in 0..ticks(12.0) {
        w.step(&Actions::default(), &t);
        let p = w.enemies[i].pos;
        assert!(spot.on_band(p, false), "다리 위 {p:?}");
        zs.push(p.z);
    }
    let (lo, hi) = zs
        .iter()
        .fold((f32::MAX, f32::MIN), |(a, b), &z| (a.min(z), b.max(z)));
    assert!(lo < -8.0 && hi > -6.0, "끝에서 끝으로 {lo} ~ {hi}");
}

/// 다리의 매듭이 끊겨 흔들리기 시작하면 내려앉기(`SEAM_SWAY`) 전에 실을 타고 다 올라가 사라진다(끌려 내려가지 않는다 — 체력 그대로).
/// 풀린 실이 짝 자리에 새 다리로 누우면 그 길의 가운데로 `SPIDER_CLIMB`초에 내려와 다시 오간다.
#[test]
fn a_thread_spider_climbs_away_from_a_swaying_bridge_and_comes_down_on_the_new_one() {
    assert!(SPIDER_CLIMB < SEAM_SWAY && SPIDER_CLIMB < SEAM_FALL_TELE);
    let t = Tuning::default();
    let (mut w, i) = bridge_world();
    let hp = w.enemies[i].hp;
    w.seam.bridges[0].state = BridgeState::Sway(0.0);
    steps(&mut w, &t, ticks(SPIDER_CLIMB) + 1);
    let pc = w.enemies[i].perch.unwrap();
    assert!(pc.gone() && pc.leaving, "다 올라갔다 {pc:?}");
    assert!(
        matches!(w.seam.bridges[0].state, BridgeState::Sway(_)),
        "아직 흔들린다"
    );
    assert!(!w.enemies[i].active());
    steps(&mut w, &t, ticks(SEAM_SWAY + SEAM_GATHER));
    assert_eq!(w.seam.bridges[0].at, 1, "짝 자리에 누웠다");
    assert_eq!(w.enemies[i].hp, hp, "끌려 내려가지 않았다");
    steps(&mut w, &t, ticks(SPIDER_CLIMB) + 1);
    let en = &w.enemies[i];
    let pc = en.perch.unwrap();
    assert!(pc.up == 0.0 && !pc.leaving, "내려왔다 {pc:?}");
    assert!(
        w.seam.bridges[0].spots[1].on_band(en.pos, false),
        "새 다리 위 {:?}",
        en.pos
    );
    assert!(en.active());
}

/// 서 있는 벽의 낯을 가로로 오가다가, 매듭이 끊겨 벽이 쓰러지기 시작하면 쓰러지기(`SEAM_FALL_TELE`) 전에 다 올라가 사라진다(깔리지
/// 않는다 — 체력 그대로). 쓰러진 벽(이제 다리) 위로 내려와 그 띠를 오간다.
#[test]
fn a_thread_spider_leaves_a_falling_wall_and_comes_down_on_it_once_fallen() {
    let t = Tuning::default();
    let (mut w, i) = wall_world();
    let hp = w.enemies[i].hp;
    // 벽 낯을 가로로(한 칸 너비의 벽 — 두 끝에서 `SPIDER_END` 안쪽까지) 오간다.
    let z = w.enemies[i].pos.z;
    let (mut lo, mut hi) = (f32::MAX, f32::MIN);
    for _ in 0..ticks(3.0) {
        w.step(&Actions::default(), &t);
        let p = w.enemies[i].pos;
        assert!((p.z - z).abs() < 1e-3, "낯 위 {p:?}");
        (lo, hi) = (lo.min(p.x), hi.max(p.x));
    }
    assert!(lo < -0.3 && hi > 0.3, "가로로 {lo} ~ {hi}");
    w.seam.walls[0].state = WallState::Falling(0.0);
    steps(&mut w, &t, ticks(SPIDER_CLIMB) + 1);
    assert!(w.enemies[i].perch.unwrap().gone());
    assert!(matches!(w.seam.walls[0].state, WallState::Falling(_)));
    steps(&mut w, &t, ticks(SEAM_FALL_TELE));
    assert_eq!(w.seam.walls[0].state, WallState::Down);
    assert_eq!(w.enemies[i].hp, hp, "깔리지 않았다");
    steps(&mut w, &t, ticks(SPIDER_CLIMB) + 1);
    let en = &w.enemies[i];
    let pc = en.perch.unwrap();
    assert!(pc.up == 0.0 && pc.lift == 0.0, "쓰러진 벽 위 {pc:?}");
    assert!(w.seam.walls[0].in_lane(en.pos, 0.0), "띠 위 {:?}", en.pos);
    assert!(en.active());
}

/// 빈 자리(0388 6절)의 표지 `x` 셋에 거미가 하나씩 앉는다 — 처음에는 모두 실 위(올라가 있지 않다). 다른 지역의 지도에는 표지가 없다.
#[test]
fn the_empty_seat_seats_a_spider_on_a_strand_at_each_mark() {
    let def = crate::stage::STAGES[6];
    let (run, w) = crate::stage::StageRun::start(def);
    let marks = run.level.marks_of('x').count();
    assert_eq!(marks, 3);
    let spiders: Vec<&Enemy> = w
        .enemies
        .iter()
        .filter(|e| e.kind == Kind::ThreadSpider)
        .collect();
    assert_eq!(spiders.len(), marks);
    let mut walls = 0;
    for e in spiders {
        let pc = e.perch.expect("seated");
        assert_eq!(pc.up, 0.0, "{:?}", e.pos);
        walls += matches!(pc.on, Strand::Wall(_)) as usize;
    }
    assert_eq!(walls, 1, "기의 실벽 하나 · 전의 다리 둘");
    // 다른 지역에는 없다 — 마지막 지역(뿌리 아래, 0392 6절 끝)만 다리 곁에 하나를 다시 둔다.
    for (k, d) in crate::stage::STAGES.iter().enumerate() {
        let n = d
            .spawns
            .iter()
            .filter(|&&(_, kind)| kind == Kind::ThreadSpider)
            .count();
        assert_eq!(n, (k == 6 || d.deepest()) as usize, "{}", d.find_prefix);
    }
}

/// Stage 7 QA 6단계 ②: 거미는 붉은 예고보다 먼저 오른다 — 서 있는 벽의 매듭이 한 대라도 닳으면(끊기기 전, 벽은 아직 서 있다)
/// 실을 타고 올라가 사라진다. 그 뒤 매듭이 끊겨 예고가 시작될 때는 이미 없다. 쓰러진 벽 위로는 그대로 내려온다.
#[test]
fn a_thread_spider_climbs_before_the_tell_once_a_knot_of_its_wall_is_worn() {
    let t = Tuning::default();
    let (mut w, i) = wall_world();
    steps(&mut w, &t, ticks(1.0));
    assert_eq!(
        w.enemies[i].perch.unwrap().up,
        0.0,
        "닳지 않은 벽에서는 그대로"
    );
    w.seam.walls[0].knots[0].wear = 1;
    assert!(w.seam.strand_wary(Strand::Wall(0), w.player.pos));
    steps(&mut w, &t, ticks(SPIDER_CLIMB) + 1);
    assert!(w.enemies[i].perch.unwrap().gone(), "다 올라갔다");
    assert_eq!(
        w.seam.walls[0].state,
        WallState::Standing,
        "예고는 아직 — 규칙의 때는 그대로"
    );
    w.seam.walls[0].state = WallState::Falling(0.0);
    steps(&mut w, &t, ticks(SEAM_FALL_TELE) + 1);
    assert_eq!(w.seam.walls[0].state, WallState::Down);
    assert!(!w.seam.strand_wary(Strand::Wall(0), w.player.pos));
    steps(&mut w, &t, ticks(SPIDER_CLIMB) + 1);
    let pc = w.enemies[i].perch.unwrap();
    assert!(
        pc.up == 0.0 && pc.lift == 0.0,
        "쓰러진 벽 위로 내려왔다 {pc:?}"
    );
}

/// Stage 7 QA 6단계 ②: 누운 다리도 매듭이 닳으면 먼저 오른다. 가는 다리는 방랑자가 곁(`SPIDER_WARY`)으로 다가오면 — 올라서서 흔들리기
/// 전에 — 오르고, 방랑자가 물러나면 같은 다리로 내려온다(다리는 내내 누워 있다).
#[test]
fn a_thread_spider_climbs_before_a_bridge_tells_worn_knot_or_wanderer_near_a_thin_one() {
    use crate::tuning::SPIDER_WARY;
    let t = Tuning::default();
    let (mut w, i) = bridge_world();
    w.seam.bridges[0].spots[0].knot.wear = 1;
    steps(&mut w, &t, ticks(SPIDER_CLIMB) + 1);
    assert!(w.enemies[i].perch.unwrap().gone());
    assert_eq!(w.seam.bridges[0].state, BridgeState::Lying);

    let (mut w, i) = bridge_world();
    w.seam.bridges[0].thin = true;
    // 다리 자리(x ±2 · z -9 ~ -5)의 남쪽 끝에서 `SPIDER_WARY` 밖 → 안.
    w.player.pos = vec3(0.0, 0.0, -5.0 + SPIDER_WARY + 1.0);
    w.player.prev = w.player.pos;
    steps(&mut w, &t, ticks(1.0));
    assert_eq!(w.enemies[i].perch.unwrap().up, 0.0, "아직 멀다");
    w.player.pos = vec3(0.0, 0.0, -5.0 + SPIDER_WARY * 0.5);
    w.player.prev = w.player.pos;
    steps(&mut w, &t, ticks(SPIDER_CLIMB) + 1);
    assert!(w.enemies[i].perch.unwrap().gone(), "올라섰기 전에 올랐다");
    assert_eq!(
        w.seam.bridges[0].state,
        BridgeState::Lying,
        "흔들리지 않았다"
    );
    w.player.pos = vec3(20.0, 0.0, 20.0);
    w.player.prev = w.player.pos;
    steps(&mut w, &t, ticks(SPIDER_CLIMB) + 2);
    let en = &w.enemies[i];
    let pc = en.perch.unwrap();
    assert!(pc.up == 0.0 && !pc.leaving, "물러나면 내려온다 {pc:?}");
    assert!(w.seam.bridges[0].spots[0].on_band(en.pos, false));
}

/// Stage 7 QA 6단계 ④: 해 없는 생물은 상태와 상관없이 보이는 동안 도감에 잡힌다 — 벽 낯의 실 거미(맞지 않는 몸)도. 다 올라가 사라진
/// 거미와 쓰러진 것은 아니다. 싸우는 적은 그대로(깨어나 싸움에 든 동안).
#[test]
fn harmless_creatures_are_observable_whatever_their_state() {
    let t = Tuning::default();
    let (mut w, i) = wall_world();
    assert!(w.enemies[i].aloft() && !w.enemies[i].active());
    assert!(w.enemies[i].observable(), "벽 낯의 거미");
    w.seam.walls[0].knots[0].wear = 1;
    steps(&mut w, &t, ticks(SPIDER_CLIMB) + 1);
    assert!(!w.enemies[i].observable(), "사라진 거미");
    let mut bare = World::new("test", 40.0);
    let g = bare.spawn(Kind::Mossgrazer, Vec3::ZERO);
    bare.enemies[g].state = crate::enemy::EState::Return;
    assert!(bare.enemies[g].observable());
    bare.enemies[g].hp = 0;
    bare.enemies[g].state = crate::enemy::EState::Dead;
    assert!(!bare.enemies[g].observable());
    let h = bare.spawn(Kind::Husk, vec3(5.0, 0.0, 0.0));
    bare.enemies[h].state = crate::enemy::EState::Dormant;
    assert!(!bare.enemies[h].observable(), "잠든 적은 아직");
}

/// Stage 7 QA 6단계 ②의 때를 칼로 잰다: 벽의 매듭(x 2, z -4)을 앞 1.4 m에 두고 0.67초마다 휘두르면 첫 타에 거미가 오르기 시작하고
/// (`perch.up` > 0), 다 올라가 사라진 뒤에야 매듭이 끊겨 벽이 예고를 시작한다 — 오름이 붉은 예고보다 한참 먼저(끊는 데 몇 대가 든다).
#[test]
fn with_the_blade_a_thread_spider_is_gone_before_the_cut_wall_tells() {
    let t = Tuning::default();
    let (mut w, i) = wall_world();
    let (mut first_wear, mut climb, mut gone, mut tell) = (None, None, None, None);
    for n in 0..ticks(8.0) {
        if n % 40 == 0 {
            w.player.pos = vec3(2.0, 0.0, -2.6);
            w.player.prev = w.player.pos;
        }
        let a = Actions {
            attack: n % 40 == 0,
            ..Default::default()
        };
        w.step(&a, &t);
        let pc = w.enemies[i].perch.unwrap();
        if first_wear.is_none() && w.seam.walls[0].knots[1].wear > 0 {
            first_wear = Some(n);
        }
        if climb.is_none() && pc.up > 0.0 {
            climb = Some(n);
        }
        if gone.is_none() && pc.gone() {
            gone = Some(n);
        }
        if matches!(w.seam.walls[0].state, WallState::Falling(_)) {
            tell = Some(n);
            break;
        }
    }
    let (first_wear, climb, gone, tell) = (
        first_wear.expect("the blade wears the knot"),
        climb.expect("the spider climbs"),
        gone.expect("the spider is gone"),
        tell.expect("the wall tells"),
    );
    assert!(climb <= first_wear + 1, "climbs with the first blow");
    assert!(gone < tell, "gone before the red tell");
    assert!(tell - climb >= ticks(1.0), "a second or more of warning");
}
