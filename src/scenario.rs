//! 개발 시나리오(nail 규칙): 같은 상황에 몇 초 만에 다시. 시나리오 설명에 그것이 검증하는 PoC 항목을 적는다.
use crate::det::Det;
use macroquad::prelude::*;

use crate::world::{Aabb, World};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scenario {
    Boss,
    Horde,
    Pillars,
    Empty,
    Tray,
    Stress40,
    Stress80,
    Duel,
    Elites,
    /// 떠난 마을의 새 적(0120): 등딱지짐승·꼬투리 둘·청소자.
    Newcomers,
    /// 깨진 종지기(0125): 울림 고리·종 조각·돌진.
    Bellkeeper,
    /// 보스 2단계(0133): 문지기 체력 반 — 시작하자마자 전환, 이어 뿌리 기둥 줄·돌진 뒤 내려치기.
    WardenTwo,
    /// 보스 2단계(0133): 종지기 체력 반 — 시작하자마자 전환, 이어 종 내던지기·돌진 뒤 울림.
    BellkeeperTwo,
    /// 이끼 덮인 문지기(0185): 쓸기·껍질 받기(앞 평타 튕김, 옆·뒤·강타는 든다)·틈새 돌진(뒤에 늦게 돈다).
    Mossward,
    /// 이끼 덮인 문지기 2단계(0185): 체력 반 — 시작하자마자 전환, 쓸기 뒤 돌진.
    MosswardTwo,
    /// 사슬에 묶인 권양지기(0208·0234 모델): 사슬 안에서 내려치기·사슬 휘두르기, 떨어지면 갈고리·추.
    Overseer,
    /// 작업층의 새 적(0212·0216 W2): 등짐꾼(짐 — 자세를 깨면 깨진다)·되풀이꾼·일만 하는 되풀이꾼.
    Workers,
    /// 스킬 연습(0151 S0 판정): 두 겹으로 둘러싼 떼 + 큰 기술 게이지 가득 — "모으고 → 쓸고"와 쟁반 뒤집기를 바로.
    Skills,
    /// 고요한 사슴(0270 D — 성소의 필드 보스): 터에 엎드려 기다린다 — 다가가면 일어나 뿔 쓸기·돌진·내려 딛기.
    Stag,
    /// 고요한 사슴 2단계(0270 D): 체력 반 — 시작하자마자 전환, 돌진을 돌아서 한 번 더·뿌리 줄 셋.
    StagTwo,
    /// 한 줄(0272 2단계 — 창): 앞으로 줄지어 선 잔재 다섯과 몸 곁의 둘 — 찌르기의 꿰뚫음 · 옆의 빈틈 · 내달려 꿰뚫기.
    Line,
    /// 엘리트 성질 둘(0341): 갈라지는 꼬투리(앞) · 부르는 되풀이꾼(오른쪽)과 멀리 선 잔재 셋(부르면 깬다).
    Kin,
    /// 성질을 둘 겹친 엘리트(0392 6절 — 뿌리 아래의 셋): 갈라지고 남는 잔재(앞) · 되풀이하며 부르는 되풀이꾼(오른쪽)과 멀리 선 잔재
    /// 셋 · 되풀이하는 굳은 껍질(왼쪽). 발밑의 표지가 안팎으로 둘이다.
    Twofold,
    /// 등잔 진 잔재(0344): 앞의 등잔 진 잔재와 곁의 잔재 둘 — 쓰러지면 등잔이 깨져 그 자리가 탄다(방랑자도 잔재도 탄다).
    Lamps,
    /// 천 쓴 것(0345): 앞의 하나(이쪽을 본다 — 앞의 평타는 천이 먹는다) · 오른쪽의 등 돌린 하나(쳐야 싸운다 — 뒤는 든다).
    Shroud,
    /// 포자 버섯(0346): 앞에서 걸어오는 하나와 그 뒤의 잔재 둘 · 왼쪽 멀리 하나 더 — 터지면 안개가 남고 안개 속은 락온에 안 잡힌다.
    Spores,
    /// 광차 탄 것(0347): 앞을 가로지르는 레일 한 줄과 그 위의 탄 것 · 레일 건너편의 잔재 하나 — 레일 밖은 안전하다, 달려오는 수레를
    /// 받아치거나 탄 것을 휘청이게 하면 수레가 뒤집히고 탄 것이 굴러 나온다.
    Rails,
    /// 집 진 집게(0349 — 떠난 마을의 필드 보스): 터에 내려앉아 기다린다 — 다가가면 일어나 집게발 쓸기 · 지붕 조각 던지기 · 셋째마다 숨기.
    Hermit,
    /// 집 진 집게 2단계(0349): 체력 반 — 시작하자마자 전환, 숨는 시간이 짧고 조각 셋이 부채꼴로.
    HermitTwo,
    /// 씨앗 굴리기(0351 — 잔뿌리의 정원의 필드 보스): 큰 씨앗 뒤에 엎드려 기다린다 — 다가가면 씨앗을 밀며 굴러 온다(못 받는다 · 벽에
    /// 박히면 긴 틈), 붙으면 걷어차기. 앞의 타는 씨앗이, 뒤의 타는 몸이 맞는다. 터 가장자리에 이끼먹이 셋.
    Roller,
    /// 씨앗 굴리기 2단계(0351): 씨앗이 깨진 채 — 시작하자마자 쓰러져 있고(긴 틈) 싹이 돋고 이끼먹이가 모인다, 일어나면 맨몸의 짧은 돌진 둘(받아친다).
    RollerTwo,
    /// 고인 물의 뱀장어(0352 — 갱도의 필드 보스): 터 안쪽의 웅덩이에 잠겨 기다린다 — 잠긴 동안은 안 맞고 물결만, 물가에 서면
    /// 물기(받아친다) · 꼬리 쓸기(물러난다) · 셋째마다 물 뿜기. 물에 들어서면 꼬리만, 멀리 서면 안 나온다.
    Eel,
    /// 고인 물의 뱀장어 2단계(0352): 체력 반 — 시작하자마자 전환, 한 번 나온 자리에서 떨어진 물가로 옮겨 나온다.
    EelTwo,
    Sluices,
    /// 0390 6절 — 먼지 잔재 · 물 찾는 뿌리벌레(물길 시험장).
    DryMobs,
    /// 마른 우물지기(0390 7절 — 목마른 뿌리의 문지기).
    Wellkeeper,
    /// 우물지기 2단계: 체력 반 — 시작하자마자 전환, 우물의 뿌리에 붙잡힌다.
    WellkeeperTwo,
    /// 수액 찾는 사슴벌레(0390 7절 — 목마른 뿌리의 필드 보스)와 마른 뿌리 기둥 다섯.
    Beetle,
    /// 그 2단계 — 기둥 둘이 이미 부서졌다.
    BeetleTwo,
    /// 놓지 못한 실(0392 5절 — 뿌리 아래의 문지기): 곧은 뿌리와 바닥을 쥔 마디 넷. 가닥을 받아치거나, 비킨 뒤 팽팽한 가닥을 친다.
    Holdfast,
    /// 놓지 못한 실 2단계 앞: 첫 마디는 펴졌고 둘째 마디는 한 칸 — 한 번 풀면 전환의 숨, 그 뒤 남은 두 마디가 번갈아 당긴다.
    HoldfastTwo,
    /// 놓지 못한 실의 끝 앞: 마디 셋이 펴졌고 넷째는 한 칸 — 한 번 풀면 실이 놓인다(임시 끝 — 마지막 가닥은 0392 9절 6).
    HoldfastLast,
}

pub struct Entry {
    pub scenario: Scenario,
    pub name: &'static str,
    /// 무엇을 보는 시나리오인가(PoC 문서의 번호).
    pub checks: &'static str,
}

pub const LIST: [Entry; 42] = [
    Entry {
        scenario: Scenario::Boss,
        name: "boss arena",
        checks: "P2 camera switch, P3 lock-on move, boss telegraph",
    },
    Entry {
        scenario: Scenario::Horde,
        name: "horde 20",
        checks: "P1 quarter-view readability, draw cost, crowd feel",
    },
    Entry {
        scenario: Scenario::Pillars,
        name: "pillars + boss",
        checks: "P2 camera collision (pull-in), occlusion",
    },
    Entry {
        scenario: Scenario::Empty,
        name: "empty",
        checks: "movement lab (speed, accel, turn, dodge)",
    },
    Entry {
        scenario: Scenario::Tray,
        name: "tray spill",
        checks: "P6 turn the ground: spill, stagger, wall slam, no sickness",
    },
    Entry {
        scenario: Scenario::Stress40,
        name: "stress 40",
        checks: "P5 perf: 40 mobs, cpu ms / draws (F3)",
    },
    Entry {
        scenario: Scenario::Stress80,
        name: "stress 80",
        checks: "P5 perf: 80 mobs, cpu ms / draws (F3)",
    },
    Entry {
        scenario: Scenario::Duel,
        name: "husk + thorn",
        checks: "0073 windup poses one by one (rise, hold, snap; rear-up stomp)",
    },
    Entry {
        scenario: Scenario::Elites,
        name: "elites",
        checks: "0112 elite affixes: hardened, repeating, lingering",
    },
    Entry {
        scenario: Scenario::Newcomers,
        name: "shellback + pods + scavenger",
        checks:
            "0120 guard (front light hits bounce), planted discs, hop away, scavenger ignores you",
    },
    Entry {
        scenario: Scenario::Workers,
        name: "packbearer + repeaters",
        checks: "0216 W2 load on its back breaks with its posture (no more drive, slower), 0212 repeater beat",
    },
    Entry {
        scenario: Scenario::Bellkeeper,
        name: "broken bellkeeper",
        checks:
            "0125 toll rings (jump or dodge through), shard fan (parry sends it back), bell charge",
    },
    Entry {
        scenario: Scenario::WardenTwo,
        name: "warden phase two",
        checks: "0133 rise at once (untouchable, burst push), root pillar row, charge then slam",
    },
    Entry {
        scenario: Scenario::BellkeeperTwo,
        name: "bellkeeper phase two",
        checks: "0133 rise at once (untouchable, burst push), bell hurled to your spot + ring, charge then toll",
    },
    Entry {
        scenario: Scenario::Mossward,
        name: "moss-clad warden",
        checks: "0185 low sweep, shell (front light hits bounce, side/back/heavy go in), gap dash then a late turn",
    },
    Entry {
        scenario: Scenario::MosswardTwo,
        name: "moss-clad warden phase two",
        checks: "0185 rise at once, shorter rests, sweep then dash",
    },
    Entry {
        scenario: Scenario::Overseer,
        name: "chained winchkeeper",
        checks: "0208 slam and chain sweep inside the chain, hook and weight when apart, chain breaks at a quarter",
    },
    Entry {
        scenario: Scenario::Skills,
        name: "skills: horde 24 + full gauge",
        checks: "0151 gather then sweep, momentum (kills bring skills back), both buttons = great skill",
    },
    Entry {
        scenario: Scenario::Stag,
        name: "hushed stag",
        checks: "0270 D lies in wait (walk up or shoot to wake), antler sweep, charge with a long opening, rear-up stomp: disc + root line",
    },
    Entry {
        scenario: Scenario::StagTwo,
        name: "hushed stag phase two",
        checks: "0270 D rise at once, shorter rests, a second charge after turning, three root lines in a fan",
    },
    Entry {
        scenario: Scenario::Line,
        name: "a line of husks",
        checks: "0272 spear: thrusts pierce the line, the side is open, the lunge drives through",
    },
    Entry {
        scenario: Scenario::Kin,
        name: "splitting + calling",
        checks: "0341 elite affixes: a pod that splits in two, a repeater whose bell wakes the far husks",
    },
    Entry {
        scenario: Scenario::Twofold,
        name: "two affixes",
        checks: "0392 stacked elites: two foot marks (inner, outer); a husk that splits and leaves a ring, a repeater that repeats and calls, a hardened shell that repeats; life and body rise once",
    },
    Entry {
        scenario: Scenario::Lamps,
        name: "lampbearer",
        checks: "0344 a husk under a dead lamp: it falls, the lamp breaks, the ground burns you and the husks",
    },
    Entry {
        scenario: Scenario::Shroud,
        name: "shrouded",
        checks: "0345 a husk under a stitched cloth: the front swallows light blows, break its posture or go behind",
    },
    Entry {
        scenario: Scenario::Spores,
        name: "sporecap",
        checks: "0346 a walking mushroom: it swells and bursts into a haze that hides things from lock-on, fell it first and there is none",
    },
    Entry {
        scenario: Scenario::Rails,
        name: "cartrider",
        checks: "0347 a repeater riding a rail cart: off the rail it cannot reach you, parry the cart or stagger the rider and it tips over",
    },
    Entry {
        scenario: Scenario::Hermit,
        name: "housebearer",
        checks: "0349 sits like an empty house (walk up or shoot to wake), claw sweep, thrown roof piece (parry it back), every third move it hides: only posture wears, break it or back off from the spin",
    },
    Entry {
        scenario: Scenario::HermitTwo,
        name: "housebearer phase two",
        checks: "0349 rise at once, shorter rests, a shorter hide, three roof pieces in a fan",
    },
    Entry {
        scenario: Scenario::Roller,
        name: "seed roller",
        checks: "0351 lies behind a great seed (walk up or shoot to wake), rolls it in from afar (no parry, sidestep: a wall holds it a long while), kicks it up close (parry), front blows wear the seed and blows from behind the body",
    },
    Entry {
        scenario: Scenario::RollerTwo,
        name: "seed roller phase two",
        checks: "0351 the seed is broken: it sprawls at once (a long opening), a sprout comes up and the mossgrazers gather, then two short bare charges in a row (parry them)",
    },
    Entry {
        scenario: Scenario::Eel,
        name: "standing water eel",
        checks: "0352 rises from its pool as the row opens (the start is inside its wake radius), cannot be hit while under (ripples only), at the bank it bites (parry: the head lands, a long opening), sweeps its tail (no parry, back off), spits three discs every third; in the water only the tail; far from the water it stays under",
    },
    Entry {
        scenario: Scenario::EelTwo,
        name: "standing water eel phase two",
        checks: "0352 rise at once, it comes up at a bank away from where it last rose (read the ripples), shorter tells and rests",
    },
    Entry {
        scenario: Scenario::Sluices,
        name: "thirsty roots - sluices",
        checks: "Jump beside a brass post to water its channel and retract the roots. Switching dries the previous path.",
    },
    Entry {
        scenario: Scenario::DryMobs,
        name: "thirsty roots - mobs",
        checks: "0390 every blow on the dust husk raises dust that breaks the lock (not while it stands in running water); pull a post and the grubs turn from you and go to drink with their backs turned - hit one and it comes for you, leave it and it swells, slow and tough",
    },
    Entry {
        scenario: Scenario::Wellkeeper,
        name: "dry wellkeeper",
        checks: "0390 dry: it swings (parry), slams a ring (jump), scrapes the well and pours earth (three discs). Pull a post: it goes to the water and stoops for 3s - the biggest opening - then swings slow and long until it pours. Pull the other post while it stoops and it turns around",
    },
    Entry {
        scenario: Scenario::WellkeeperTwo,
        name: "dry wellkeeper phase 2",
        checks: "0390 the well's root holds it: it is dragged back and braces (opening), then stomps - roots spread around the well except toward the running water",
    },
    Entry {
        scenario: Scenario::Beetle,
        name: "sap-seeking stag beetle",
        checks: "0390 its pinch is narrow (parry - it flips over); its ram cannot be parried - step aside in front of a pillar and the jaws stick (opening), the pillar breaks when it pulls free",
    },
    Entry {
        scenario: Scenario::BeetleTwo,
        name: "sap-seeking stag beetle phase 2",
        checks: "0390 two pillars already broken: it walks to the stumps, picks a chunk and throws it (disc - step out), two per stump",
    },
    Entry {
        scenario: Scenario::Holdfast,
        name: "thread that held on",
        checks: "0392 nothing harms the root or its four knots (every blow rings off). A strand reaches out from a gripping knot along a lane: parry it and the knot slips one hold of three; or step aside and strike the strand while it lies taut. Caught: harm and a drag to the root - no hold tightens back. Between strands: a ring (jump), two rings, a rising line (step aside), twin strands",
    },
    Entry {
        scenario: Scenario::HoldfastTwo,
        name: "thread that held on phase 2",
        checks: "0392 one knot unfolded, the second on its last hold: loosen it and the strands clench once (pushed back, no harm), then the last two knots pull in turn with a shorter rest",
    },
    Entry {
        scenario: Scenario::HoldfastLast,
        name: "thread that held on - last hold",
        checks: "0392 three knots unfolded, the fourth on its last hold: loosen it and the thread lets go - no death cry, no embers (placeholder end; the last strand comes in step 6)",
    },
];

/// 놓지 못한 실(0392 5절)의 마당: 맨바닥의 넓은 터 한가운데 북쪽에 곧은 뿌리 — 깨어 있다. `open`은 이미 펴진 마디, `last`는
/// 한 칸만 남길 마디(없으면 모두 가득).
fn hold_yard(open: [bool; crate::tuning::HOLD_KNOTS], last: Option<u8>) -> World {
    let mut w = World::new("below the roots", 18.0);
    // 펴진 마디는 세우기 전에 — `spawn`이 판의 기억대로 마디를 세운다.
    w.holdfast.open = open;
    let r = w.spawn(crate::species::Kind::Holdfast, vec3(0.0, 0.0, -9.0));
    w.enemies[r].state = crate::world::EState::Chase;
    if let Some(i) = last.and_then(|k| w.hold_knot(k)) {
        w.enemies[i].hp = 1;
    }
    w
}

/// 수액 찾는 사슴벌레(0390 7절)의 터 — 본 지도 서쪽 곁방의 기둥 배치를 엎드린 자리 기준으로 옮긴 것.
fn beetle_yard() -> World {
    let mut w = World::new("sap pillars", 13.0);
    let lair = vec3(0.0, 0.0, -2.0);
    w.raise_sap_pillars(
        [
            (-6.0, -6.0),
            (6.0, -8.0),
            (10.0, 6.0),
            (0.0, 8.0),
            (-8.0, 4.0),
        ]
        .map(|(x, z)| lair + vec3(x, 0.0, z)),
    );
    w.spawn(crate::species::Kind::Beetle, lair);
    w
}

/// 지금 시나리오의 줄(HUD가 이름·검증 항목을 보인다).
pub fn entry(s: Scenario) -> &'static Entry {
    LIST.iter().find(|e| e.scenario == s).unwrap_or(&LIST[0])
}

#[cfg(feature = "dev")]
pub fn next(s: Scenario) -> Scenario {
    let i = LIST.iter().position(|e| e.scenario == s).unwrap_or(0);
    LIST[(i + 1) % LIST.len()].scenario
}

#[cfg(feature = "dev")]
pub fn by_number(n: u8) -> Option<Scenario> {
    LIST.get(n.saturating_sub(1) as usize).map(|e| e.scenario)
}

fn pillar(x: f32, z: f32, w: f32, h: f32) -> Aabb {
    Aabb {
        min: vec3(x - w * 0.5, 0.0, z - w * 0.5),
        max: vec3(x + w * 0.5, h, z + w * 0.5),
    }
}

/// 고인 물의 뱀장어(0352) 시나리오의 땅: 2 m 칸 열다섯 줄(±15 m — 아레나를 다 덮는다, 칸 가운데가 짝수 자리).
const POND_GRID: usize = 19;

pub fn build(s: Scenario) -> World {
    match s {
        Scenario::Boss => {
            let mut w = World::new("boss arena", 14.0);
            w.spawn_boss(vec3(0.0, 0.0, -8.0));
            w.obstacles.push(pillar(-9.0, -9.0, 1.6, 4.0));
            w.obstacles.push(pillar(9.0, -9.0, 1.6, 4.0));
            w
        }
        Scenario::Horde => {
            let mut w = World::new("horde", 16.0);
            for i in 0..20 {
                let a = i as f32 / 20.0 * std::f32::consts::TAU;
                let r = 9.0 + (i % 3) as f32 * 1.5;
                w.spawn_mob(vec3(a.cos_d() * r, 0.0, a.sin_d() * r));
            }
            w
        }
        Scenario::Pillars => {
            let mut w = World::new("pillars", 12.0);
            w.spawn_boss(vec3(0.0, 0.0, -7.0));
            for (x, z) in [
                (-4.0, -3.0),
                (4.0, -3.0),
                (-4.0, 3.0),
                (4.0, 3.0),
                (0.0, 6.0),
                (-8.0, 0.0),
                (8.0, 0.0),
            ] {
                w.obstacles.push(pillar(x, z, 1.2, 3.5));
            }
            w
        }
        Scenario::Empty => World::new("empty", 16.0),
        Scenario::Stress40 => stress(40),
        Scenario::Stress80 => stress(80),
        Scenario::Duel => {
            // 준비 동작 보기(0073): 잡몹 둘을 따로 떨어뜨려 하나씩 — 잔재(앞)·가시짐승(옆, 돌진 거리 밖에서 시작).
            let mut w = World::new("duel", 12.0);
            w.spawn(crate::species::Kind::Husk, vec3(0.0, 0.0, -4.0));
            w.spawn(crate::species::Kind::Thorn, vec3(8.0, 0.0, 2.0));
            w
        }
        Scenario::Elites => {
            // 엘리트 셋(0112)을 따로 떨어뜨려: 굳은 잔재(앞)·되풀이 가시짐승(오른쪽, 돌진 거리 밖)·남는 잔재(왼쪽).
            use crate::enemy::Affix;
            use crate::species::Kind;
            let mut w = World::new("elites", 14.0);
            for (kind, at, affix) in [
                (Kind::Husk, vec3(0.0, 0.0, -5.0), Affix::Hardened),
                (Kind::Thorn, vec3(9.0, 0.0, 2.0), Affix::Repeating),
                (Kind::Husk, vec3(-7.0, 0.0, 3.0), Affix::Lingering),
            ] {
                let i = w.spawn(kind, at);
                w.enemies[i].make_elite(affix);
            }
            w
        }
        Scenario::Shroud => {
            // 천 쓴 것(0345): 앞의 하나는 이쪽을 보고 온다(앞에서 두들겨 벗기거나 돌아간다), 오른쪽의 하나는 등을 보이고 서 있다
            // (쳐야 싸운다 — 뒤에서 친 평타는 그대로 든다).
            use crate::species::Kind;
            let mut w = World::new("shroud", 16.0);
            let f = w.spawn(Kind::Shrouded, vec3(0.0, 0.0, -5.0));
            w.enemies[f].facing = 0.0;
            let b = w.spawn(Kind::Shrouded, vec3(5.0, 0.0, -4.0));
            w.enemies[b].place(std::f32::consts::PI);
            w.enemies[b].docile = true;
            w
        }
        Scenario::Spores => {
            // 포자 버섯(0346): 앞의 하나가 걸어와 부푼다(먼저 쓰러뜨리면 안개가 없다) · 그 뒤의 잔재 둘(안개에 들면 락온에 안 잡힌다) ·
            // 왼쪽 멀리 하나 더.
            use crate::species::Kind;
            let mut w = World::new("spores", 16.0);
            w.spawn(Kind::Sporecap, vec3(0.0, 0.0, -5.0));
            w.spawn(Kind::Husk, vec3(-1.4, 0.0, -7.5));
            w.spawn(Kind::Husk, vec3(1.4, 0.0, -7.5));
            w.spawn(Kind::Sporecap, vec3(-6.0, 0.0, -9.0));
            w
        }
        Scenario::Rails => {
            // 광차 탄 것(0347): 방랑자 앞 5m를 가로지르는 레일(동서 18m)과 그 위의 탄 것 — 서 있는 자리는 레일 밖이다. 건너편의 잔재는
            // 레일을 건너오다 치일 수 있다(끌어들여 쓰는 수, 0208).
            use crate::species::Kind;
            let mut w = World::new("rails", 16.0);
            w.carts.push(crate::world::cart::Cart::new(
                vec3(-9.0, 0.0, -5.0),
                vec3(9.0, 0.0, -5.0),
                0.0,
            ));
            let r = w.spawn(Kind::Cartrider, vec3(-9.0, 0.0, -5.0));
            w.mount(0, r);
            w.spawn(Kind::Husk, vec3(3.0, 0.0, -9.0));
            w
        }
        Scenario::Lamps => {
            // 등잔 진 잔재(0344): 앞의 하나 · 양옆 뒤의 잔재 둘(쓰러뜨린 자리로 따라 들어와 탄다) · 뒤에 하나 더.
            use crate::species::Kind;
            let mut w = World::new("lamps", 16.0);
            w.spawn(Kind::Lampbearer, vec3(0.0, 0.0, -5.0));
            w.spawn(Kind::Husk, vec3(-1.6, 0.0, -7.0));
            w.spawn(Kind::Husk, vec3(1.6, 0.0, -7.0));
            w.spawn(Kind::Lampbearer, vec3(6.0, 0.0, -9.0));
            w
        }
        Scenario::Twofold => {
            // 성질을 둘 겹친 엘리트 셋(0392 6절 — 뿌리 아래의 짝 그대로): 갈라지고 남는 잔재(앞) · 되풀이하며 부르는 되풀이꾼
            // (오른쪽 — 부름이 닿는 곳에 멀리 선 잔재 셋) · 되풀이하는 굳은 껍질(왼쪽).
            use crate::enemy::Affix;
            use crate::species::Kind;
            let mut w = World::new("twofold", 16.0);
            for (kind, at, first, also) in [
                (
                    Kind::Husk,
                    vec3(0.0, 0.0, -5.0),
                    Affix::Splitting,
                    Affix::Lingering,
                ),
                (
                    Kind::Repeater,
                    vec3(7.0, 0.0, 1.0),
                    Affix::Repeating,
                    Affix::Calling,
                ),
                (
                    Kind::Shell,
                    vec3(-7.0, 0.0, 2.0),
                    Affix::Repeating,
                    Affix::Hardened,
                ),
            ] {
                let i = w.spawn(kind, at);
                w.enemies[i].make_elite(first);
                w.enemies[i].make_elite(also);
            }
            for at in [
                vec3(10.0, 0.0, -10.5),
                vec3(12.5, 0.0, -8.0),
                vec3(13.0, 0.0, -11.5),
            ] {
                let i = w.spawn(Kind::Husk, at);
                w.enemies[i].place(std::f32::consts::PI);
            }
            w
        }
        Scenario::Kin => {
            // 엘리트 성질 둘(0341): 갈라지는 꼬투리(앞) · 부르는 되풀이꾼(오른쪽) — 되풀이꾼의 부름이 닿는 곳(`CALL_RADIUS`)에, 눈과
            // 곁의 동료 깨움(`ALERT_RADIUS`)은 닿지 않게 멀리 선 잔재 셋.
            use crate::enemy::Affix;
            use crate::species::Kind;
            let mut w = World::new("kin", 16.0);
            let pod = w.spawn(Kind::Pod, vec3(0.0, 0.0, -5.0));
            w.enemies[pod].make_elite(Affix::Splitting);
            let bell = w.spawn(Kind::Repeater, vec3(7.0, 0.0, 1.0));
            w.enemies[bell].make_elite(Affix::Calling);
            for at in [
                vec3(10.0, 0.0, -10.5),
                vec3(12.5, 0.0, -8.0),
                vec3(13.0, 0.0, -11.5),
            ] {
                let i = w.spawn(Kind::Husk, at);
                w.enemies[i].place(std::f32::consts::PI);
            }
            w
        }
        Scenario::Bellkeeper => {
            let mut w = World::new("bellkeeper arena", 16.0);
            w.spawn(crate::species::Kind::Bellkeeper, vec3(0.0, 0.0, -9.0));
            w.obstacles.push(pillar(-10.0, -10.0, 1.6, 4.0));
            w.obstacles.push(pillar(10.0, -10.0, 1.6, 4.0));
            w
        }
        Scenario::Mossward => {
            let mut w = World::new("moss-clad warden arena", 16.0);
            w.spawn(crate::species::Kind::Mossward, vec3(0.0, 0.0, -9.0));
            w.obstacles.push(pillar(-10.0, -10.0, 1.6, 4.0));
            w.obstacles.push(pillar(10.0, -10.0, 1.6, 4.0));
            w
        }
        Scenario::Overseer => {
            let mut w = World::new("winchkeeper arena", 16.0);
            w.spawn(crate::species::Kind::Overseer, vec3(0.0, 0.0, -9.0));
            w
        }
        // 고요한 사슴(0270 D): 터(스테이지의 것과 같은 넓이 — 반폭 10m 남짓)의 안쪽에 엎드려 이쪽을 본다. 두 걸음 다가가면
        // (`FIELD_WAKE_R`) 일어난다 — 멀리 달아날 곳이 없는 아레나라 끈은 닿지 않는다.
        Scenario::Stag => {
            let mut w = World::new("hushed stag arena", 14.0);
            let s = w.spawn(crate::species::Kind::Stag, vec3(0.0, 0.0, -11.0));
            w.enemies[s].lie_in_wait(0.0);
            w
        }
        // 집 진 집게(0349): 터(스테이지의 것과 같은 넓이 — 반폭 10m 남짓)의 안쪽에 내려앉아 이쪽을 본다. 사슴과 같은 꼴.
        // 0383: 마을의 터처럼 깨진 종 조각이 곁에 매달려 있다 — 고리가 집에 닿아야 일어나고(다가가서는 아니다), 숨은 집도 연다.
        Scenario::Hermit => {
            use crate::world::vent::{Vent, VentKind};
            let mut w = World::new("housebearer lot", 14.0);
            let s = w.spawn(crate::species::Kind::Hermit, vec3(0.0, 0.0, -11.0));
            w.enemies[s].lie_in_wait(0.0);
            w.vents
                .push(Vent::of(VentKind::Bell, vec3(4.0, 0.0, -8.0), 0.0));
            w
        }
        // 씨앗 굴리기(0351): 같은 넓이의 터 안쪽에 큰 씨앗 뒤로 엎드려 이쪽을 본다. 가장자리에 이끼먹이 셋(씨앗이 깨지면 싹으로
        // 모인다) — 벽이 가까운 아레나라 구르는 돌진이 자주 벽에 박힌다.
        Scenario::Roller => {
            let mut w = World::new("seed roller clearing", 14.0);
            let s = w.spawn(crate::species::Kind::Roller, vec3(0.0, 0.0, -11.0));
            w.enemies[s].lie_in_wait(0.0);
            for (x, z, face) in [(-9.0, -6.0, 1.2), (9.0, -4.0, -1.4), (-8.0, 6.0, 2.6)] {
                let g = w.spawn(crate::species::Kind::Mossgrazer, vec3(x, 0.0, z));
                w.enemies[g].place(face);
            }
            w
        }
        // 씨앗 굴리기 2단계(0351): 체력 반이 아니라 씨앗이 깨진 채 — 서서 시작해 곧바로 전환한다(싹 · 이끼먹이 모이기부터 본다).
        Scenario::RollerTwo => {
            let mut w = build(Scenario::Roller);
            for en in &mut w.enemies {
                if en.boss {
                    en.state = crate::world::EState::Chase;
                    en.stand = 1.0;
                    en.break_ball();
                }
            }
            w
        }
        Scenario::Sluices => sluices::build(),
        Scenario::DryMobs => sluices::mobs(),
        Scenario::Wellkeeper => sluices::keeper(),
        Scenario::WellkeeperTwo => {
            let mut w = sluices::keeper();
            for en in &mut w.enemies {
                en.hp = en.max_hp / 2;
            }
            // 동쪽 물길은 이미 흐른다 — 뿌리줄이 그쪽만 비는 것을 바로 본다.
            w.pull_sluice(1);
            w
        }
        Scenario::Holdfast => hold_yard([false; crate::tuning::HOLD_KNOTS], None),
        Scenario::HoldfastTwo => hold_yard([true, false, false, false], Some(1)),
        Scenario::HoldfastLast => hold_yard([true, true, true, false], Some(3)),
        Scenario::Beetle => beetle_yard(),
        Scenario::BeetleTwo => {
            let mut w = beetle_yard();
            for en in &mut w.enemies {
                en.hp = en.max_hp / 2;
            }
            w.break_sap_pillars(2);
            w
        }
        // 고인 물의 뱀장어(0352): 조금 넓은 터(반지름 18 m — 웅덩이를 돌아 설 물가가 사방에 4 m 넘게 남는다) — 안쪽(북쪽)에
        // 10 × 8 m의 웅덩이(x −5..5 · z −13..−5), 그 안에 잠겨 이쪽을 본다. 물가는 남쪽(방랑자 쪽) 5 m 앞이다. 물 칸은
        // 시나리오가 땅에 싣는다(스테이지는 지도 기호 `~`).
        Scenario::Eel => {
            let mut w = World::new("flooded room", 18.0);
            let mut g = crate::ground::Ground::new(
                POND_GRID,
                POND_GRID,
                2.0,
                vec![crate::ground::Cell::Flat(0.0); POND_GRID * POND_GRID],
            );
            for z in 3..7 {
                for x in 7..12 {
                    g.wet[z * POND_GRID + x] = true;
                }
            }
            w.ground = Some(g);
            let s = w.spawn(crate::species::Kind::Eel, vec3(0.0, 0.0, -9.0));
            w.enemies[s].lie_in_wait(0.0);
            w
        }
        // 2단계(0133): 같은 아레나, 체력만 반 — 시작하자마자 전환(잠든 문지기는 깨어난 뒤).
        Scenario::WardenTwo
        | Scenario::BellkeeperTwo
        | Scenario::MosswardTwo
        | Scenario::StagTwo
        | Scenario::HermitTwo
        | Scenario::EelTwo => {
            let mut w = build(match s {
                Scenario::WardenTwo => Scenario::Boss,
                Scenario::BellkeeperTwo => Scenario::Bellkeeper,
                Scenario::StagTwo => Scenario::Stag,
                Scenario::HermitTwo => Scenario::Hermit,
                Scenario::EelTwo => Scenario::Eel,
                _ => Scenario::Mossward,
            });
            for en in &mut w.enemies {
                if en.boss {
                    en.hp = en.max_hp / 2;
                }
                // 엎드린 필드 보스(0270 D)는 서서 시작한다 — 전환부터 본다.
                if en.lying() {
                    en.state = crate::world::EState::Chase;
                    en.stand = 1.0;
                }
            }
            w
        }
        Scenario::Line => {
            let mut w = World::new("line", 14.0);
            // 줄의 첫째가 가장 가깝다(평타의 자동 조준이 줄을 고르게) — 곁의 둘은 그보다 조금 멀리, 몸 옆에.
            for k in 0..5 {
                w.spawn(
                    crate::species::Kind::Husk,
                    vec3(0.0, 0.0, -1.5 - 1.3 * k as f32),
                );
            }
            for x in [-1.7, 1.7] {
                w.spawn(crate::species::Kind::Husk, vec3(x, 0.0, 0.3));
            }
            w
        }
        Scenario::Newcomers => {
            // 0120: 앞의 등딱지짐승(이쪽을 본다)·먼 꼬투리 둘·뒤의 청소자(제자리에서 먹는다 — 쳐야 싸운다).
            use crate::species::Kind;
            let mut w = World::new("newcomers", 16.0);
            let s = w.spawn(Kind::Shell, vec3(0.0, 0.0, -5.0));
            w.enemies[s].facing = 0.0;
            w.spawn(Kind::Pod, vec3(6.0, 0.0, -9.0));
            w.spawn(Kind::Pod, vec3(-6.0, 0.0, -9.0));
            let e = w.spawn(Kind::Husk, vec3(0.0, 0.0, 8.0));
            w.enemies[e].place(std::f32::consts::PI);
            w.enemies[e].docile = true;
            w
        }
        Scenario::Workers => {
            // 0216 W2: 앞의 등짐꾼(이쪽을 본다 — 짐을 지고 밀고 온다)·옆의 되풀이꾼·뒤의 일만 하는 되풀이꾼(쳐야 싸운다).
            use crate::species::Kind;
            let mut w = World::new("workers", 16.0);
            let p = w.spawn(Kind::Packbearer, vec3(0.0, 0.0, -9.0));
            w.enemies[p].facing = 0.0;
            w.spawn(Kind::Repeater, vec3(6.0, 0.0, -6.0));
            let e = w.spawn(Kind::Repeater, vec3(0.0, 0.0, 8.0));
            w.enemies[e].place(std::f32::consts::PI);
            w.enemies[e].docile = true;
            w
        }
        Scenario::Skills => {
            // 두 겹의 떼(8m·11m — 다가오기까지 숨 돌릴 틈) — 벽이 가까워(14m) 큰 기술로 쏟긴 적이 박힌다. 게이지는 가득.
            let mut w = World::new("skills", 14.0);
            for (n, r) in [(10, 8.0), (14, 11.0)] {
                for i in 0..n {
                    let a = (i as f32 + 0.5) / n as f32 * std::f32::consts::TAU;
                    w.spawn_mob(vec3(a.cos_d() * r, 0.0, a.sin_d() * r));
                }
            }
            w.player.skill.gauge = 1.0;
            w
        }
        Scenario::Tray => {
            // 둘러싸인 자리: 안쪽(3m)·가운데(5m)·바깥(7m) 고리 + 바깥 고리 곁 기둥 넷(쏟아진 적이 부딪히게).
            let mut w = World::new("tray", 12.0);
            for (n, r) in [(4, 3.0), (6, 5.0), (8, 7.0)] {
                for i in 0..n {
                    let a = (i as f32 + 0.5) / n as f32 * std::f32::consts::TAU;
                    w.spawn_mob(vec3(a.cos_d() * r, 0.0, a.sin_d() * r));
                }
            }
            for (x, z) in [(6.5, 6.5), (-6.5, 6.5), (6.5, -6.5), (-6.5, -6.5)] {
                w.obstacles.push(pillar(x, z, 1.4, 3.0));
            }
            w
        }
    }
}

/// 성능 시험(P5): 넓은 아레나에 잡몹 `n`마리를 고리 몇 겹으로, 기둥 넷. 쫓아와 뭉치는 것까지 재는 게 실제 싸움에 가깝다.
fn stress(n: usize) -> World {
    let mut w = World::new("stress", 22.0);
    let rings = n.div_ceil(20);
    for i in 0..n {
        let ring = i % rings;
        let k = i / rings;
        let per = n.div_ceil(rings);
        let a = (k as f32 + 0.5 * ring as f32) / per as f32 * std::f32::consts::TAU;
        let r = 8.0 + ring as f32 * 3.0;
        w.spawn_mob(vec3(a.cos_d() * r, 0.0, a.sin_d() * r));
    }
    for (x, z) in [(10.0, 10.0), (-10.0, 10.0), (10.0, -10.0), (-10.0, -10.0)] {
        w.obstacles.push(pillar(x, z, 1.6, 4.0));
    }
    w
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::Actions;
    use crate::tuning::Tuning;

    /// 모든 시나리오가 600틱(10초) 동안 패닉 없이 돈다 — 소리·그림 핸들이 로직에 없어서 가능한 시험(nail 0169 R1).
    #[test]
    fn every_scenario_runs_ten_seconds_with_lock_and_attacks() {
        let t = Tuning::default();
        for e in LIST.iter() {
            let mut w = build(e.scenario);
            for i in 0..600 {
                let a = Actions {
                    move_dir: vec2(0.0, 1.0),
                    attack: i % 20 == 0,
                    lock: i == 30,
                    dodge: i % 90 == 0,
                    turn_right: i % 150 == 10,
                    turn_left: i % 150 == 80,
                    ..Default::default()
                };
                w.step(&a, &t);
            }
            assert!(
                w.player.pos.x.abs() <= w.arena && w.player.pos.z.abs() <= w.arena,
                "{}",
                e.name
            );
        }
    }

    /// 0107: 나무 15칸을 다 연 채로 시나리오마다 무기마다 오래 싸워도 깨지지 않고 아레나 안에 남는다(대시 공격이 적을 지나치는 칸 등).
    #[test]
    fn every_scenario_survives_a_full_tree() {
        let t = Tuning::default();
        let full = crate::progression::Tree::full();
        for e in LIST.iter() {
            for id in [
                crate::weapons::Id::Sword,
                crate::weapons::Id::Hammer,
                crate::weapons::Id::Fists,
            ] {
                let mut w = build(e.scenario);
                w.set_weapon(id);
                w.tree = full;
                for i in 0..900u32 {
                    let a = Actions {
                        move_dir: vec2(((i / 40) as f32).sin_d(), ((i / 40) as f32).cos_d()),
                        attack: i % 9 == 0,
                        attack_held: (i / 60) % 3 == 1,
                        dodge: i % 70 == 0,
                        dodge_held: (i / 50) % 4 == 2,
                        parry: i % 23 == 0,
                        jump: i % 110 == 5,
                        lock: i == 30,
                        turn_right: i % 240 == 10,
                        ..Default::default()
                    };
                    w.step(&a, &t);
                    assert!(
                        w.player.pos.x.abs() <= w.arena + 0.5
                            && w.player.pos.z.abs() <= w.arena + 0.5,
                        "{} {:?} tick {i}: {:?}",
                        e.name,
                        id,
                        w.player.pos
                    );
                    assert!(w.player.pos.is_finite() && w.player.stamina.is_finite());
                }
            }
        }
    }
}

pub(crate) mod sluices;
