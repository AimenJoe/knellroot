//! 개발 창(0083, nail 0269 `Scene::Dev` 구조 그대로): 위에 묶음 탭이 한 줄로 다 보이고(좌우·Q/E·탭), 왼쪽은 그 묶음의 줄(위아래·굴리기),
//! 오른쪽은 고른 줄의 이름·설명, 아래 안내 한 줄. 줄은 시작할 것만(돌아가기 줄·무기 줄 없음 — 뒤로 = 나가기, 무기는 장비 창).
//! 줄마다 묶음·시작할 것을 표 한 곳(`dev_list` — 손으로 적는 `FIXED_ROWS` + 무기마다의 줄)에 두고 묶음별 목록은 거기서 거른다(nail `scenario::Entry { cat }`).
//! 개발판에만. 여기서 시작한 스테이지 판은 기록 슬롯에 쓰지 않는다(`App::dev_run`, 0075).
use super::menu::Hit;
use super::*;
use crate::i18n::dev::{self as dv, scenario_text, t};

/// 묶음(탭 순서 = 이 순서, 도구가 앞 — nail 0269). 2026-11-15 사장 "체계적으로 정리된 게 아닌 듯": 하는 일로 가른다 —
/// 도구(연구소·놀이터) · 모션(무기별 동작 보기) · 기술(끼우기·판 바꾸기·기술 아레나) · 스테이지 · 전투(적·보스) · 성능(성능 줄·부하).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum DevCat {
    Tools,
    Motion,
    Skills,
    Stage,
    Combat,
    Perf,
}

pub(super) const DEV_CATS: [DevCat; 6] = [
    DevCat::Tools,
    DevCat::Motion,
    DevCat::Skills,
    DevCat::Stage,
    DevCat::Combat,
    DevCat::Perf,
];

impl DevCat {
    fn name(self) -> &'static str {
        t(match self {
            DevCat::Tools => dv::TAB_TOOLS,
            DevCat::Motion => dv::TAB_MOTION,
            DevCat::Skills => dv::TAB_SKILLS,
            DevCat::Stage => dv::TAB_STAGE,
            DevCat::Combat => dv::TAB_COMBAT,
            DevCat::Perf => dv::TAB_PERF,
        })
    }
}

/// 필드 보스의 터가 있는 지역(개발 줄 — 0270 D 고요한 사슴 · 0349 집 진 집게 · 0351 씨앗 굴리기 · 0352 고인 물의 뱀장어).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum FieldLot {
    Sanctuary,
    Village,
    Garden,
    Workings,
    /// 여섯째 지역(뿌리의 안쪽)의 서쪽 곁방 — 뿌리 뜯는 굴벌레(0386 · 몸 0387).
    Inner,
    /// 일곱째 지역(빈 자리)의 서쪽 곁방 — 실 먹는 좀벌레(0388 9절 5, 엉킨 다리의 터).
    Seat,
    /// 여덟째 지역(목마른 뿌리)의 서쪽 곁방 — 수액 찾는 사슴벌레(0390 9절 5).
    Thirst,
}

impl FieldLot {
    /// 지역 번호(`stage::STAGES`의 자리).
    pub(super) fn stage(self) -> usize {
        match self {
            FieldLot::Sanctuary => 0,
            FieldLot::Village => 1,
            FieldLot::Garden => 2,
            FieldLot::Workings => 3,
            FieldLot::Inner => 5,
            FieldLot::Seat => 6,
            FieldLot::Thirst => 7,
        }
    }
}

/// 개발 창에서 시작할 것 하나.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum DevStart {
    /// 첫 스테이지 처음부터(입구) — 기록은 쓰지 않는다.
    Entrance,
    /// 문 앞(문지기 결투) — 기록은 쓰지 않는다.
    Gate,
    /// 둘째 지역 어귀(0118 — 이 판에 첫 문지기를 이긴 셈) — 기록은 쓰지 않는다.
    Village,
    /// 셋째 지역 어귀(0185 — 이 판에 두 문지기를 이긴 셈) — 기록은 쓰지 않는다.
    Garden,
    /// 넷째 지역 어귀(0208 — 이 판에 세 문지기를 이긴 셈) — 기록은 쓰지 않는다.
    Works,
    /// 다섯째 지역 어귀(0384 — 이 판에 네 문지기를 이긴 셈) — 기록은 쓰지 않는다.
    Resonance,
    /// 여섯째 지역 어귀(0386 — 이 판에 다섯 문지기를 이긴 셈) — 기록은 쓰지 않는다.
    Inner,
    /// 여섯째 지역의 문 앞(0387 — 쥔 것의 몸 · 손가락 판정): 이 판에 다섯 문지기를 이긴 셈으로 뿌리의 안쪽을 세우고 `Gate`처럼 문
    /// 남쪽에 선다. 기록은 쓰지 않는다.
    InnerGate,
    /// 일곱째 지역 어귀(0388 — 이 판에 여섯 문지기를 이긴 셈) — 기록은 쓰지 않는다.
    Seat,
    /// 일곱째 지역의 문 앞(0388 — 문지기 다시 맺힌 매듭 · 모인 실): 이 판에 여섯 문지기를 이긴 셈으로 빈 자리를 세우고 `Gate`처럼 문
    /// 남쪽에 선다. 기록은 쓰지 않는다.
    SeatGate,
    /// 여덟째 지역 어귀(0390 — 이 판에 일곱 문지기를 이긴 셈) — 기록은 쓰지 않는다.
    Thirst,
    /// 여덟째 지역의 문 앞(0390 — 회색 상자 문지기): 이 판에 일곱 문지기를 이긴 셈으로 목마른 뿌리를 세우고 `Gate`처럼 문 남쪽에
    /// 선다. 기록은 쓰지 않는다.
    ThirstGate,
    /// 여덟째 지역의 첫 수문 앞(0390 4절): 손잡이 곁에 선다. 기록은 쓰지 않는다.
    ThirstSluice,
    /// 받은 메시로 지은 소품(0394) 앞에 선다 — 그 지역의 제 빛 아래에서.
    Thing(Thing),
    /// 여덟째 지역의 마른 우물지기가 쓰러진 뒤(0390 7절 끝): 우물가의 핵 앞. 기록은 쓰지 않는다.
    ThirstCore,
    /// 아홉째 지역 어귀(0392 — 이 판에 여덟 문지기를 이긴 셈): 목마른 뿌리에서 내려가는 길부터. 기록은 쓰지 않는다.
    Below,
    /// 아홉째 지역의 문 앞(0392 — 회색 상자 문지기): 이 판에 여덟 문지기를 이긴 셈으로 뿌리 아래를 세우고 `Gate`처럼 문 남쪽에
    /// 선다. 기록은 쓰지 않는다.
    BelowGate,
    /// 지역 9의 마지막 가닥(0392 9절 6): 마디 넷이 펴진 싸움터 — 쥐었다 떼면 엔딩 · 크레딧 · 새벽의 숲 · 결과.
    BelowGrip,
    /// 아홉째 지역의 기억의 자리(0392 9절 8): 지역의 `memories` 표 `k`째 방의 문 바로 안쪽 — 들어선 것이라 다시 맺힌 문지기가 곧 일어난다.
    /// 기록은 쓰지 않는다.
    BelowMemory(usize),
    /// 아홉째 지역의 문 앞, 이 판에 기억 하나(다시 맺힌 문지기 — 첫 마디)를 이긴 셈: 마지막 자리의 첫 마디가 한 칸 풀려 선다.
    /// 기록은 쓰지 않는다.
    BelowGateLoose,
    /// 서막(0262): 숲에서 깨어나는 장면부터 — 숲 끝에서 "성소에 들다". 기록은 쓰지 않는다.
    Prologue,
    /// 둘째 지역의 첫 주민 곁(0122 — 말풍선·돌아봄 판정) — 기록은 쓰지 않는다.
    Residents,
    /// 둘째 지역의 새긴 돌 곁(0129 — 글 판 판정) — 기록은 쓰지 않는다.
    Stones,
    /// 둘째 지역의 첫 상자 곁(0131 — 떨어진 아이템·빛기둥 판정) — 기록은 쓰지 않는다.
    Chest,
    /// 그 무기가 나오는 상자 곁(0272 2단계 · 0274 ③~⑦ — 나오는 곳 판정): 지역 · 상자는 스테이지 표의 `chest_loot`에서 찾는다
    /// (`DevStart::chest`), 줄은 상자에 든 무기마다 하나(`dev_list`). 기록은 쓰지 않는다.
    WeaponChest(crate::weapons::Id),
    /// 첫 지역 성벽길의 상자 곁(0274 ⑦ — 옛 쇠뇌 상자, 숫돌 → 0308 조각) — 기록은 쓰지 않는다.
    WallChest,
    /// 첫 지역 뜰 남동 단의 상자 곁(0274 ⑦ — 옛 지팡이 상자, 여벌 → 0291 방패) — 기록은 쓰지 않는다.
    ShieldChest,
    /// 상인 곁(0291 — 첫 지역의 깨어난 화로 곁 · `garden`이면 셋째 지역의 도착한 굴 곁): 말을 걸면 사는 창. 기록은 쓰지 않는다.
    Merchant { garden: bool },
    /// 일곱째 지역 첫 화로 곁(0402 — 등불 놓기 판정): 여섯째 문지기를 이긴 기록 · 잔불 넉넉히. 기록은 쓰지 않는다.
    Lamps,
    /// 고인 물 안(0301 — 수면 · 물가 · 파문 판정): 셋째 지역 낮은터의 못, `works`면 넷째 지역 배수장의 웅덩이. 기록은 쓰지 않는다.
    Water { works: bool },
    /// 필드 보스 터 들머리(0270 D — 엎드린 고요한 사슴·끈·떨굼·쉬어도 다시 서지 않음 판정): 그 지역의 터(`FieldLot` — 둘째 ·
    /// 셋째 지역은 이 판에 앞 문지기들을 이긴 셈) — 기록은 쓰지 않는다.
    Field(FieldLot),
    /// 첫 지역의 첫 떼 마당 곁(0310 — 잔불 무더기 · 둘러선 무리 · 다 쓰러뜨리면 터짐 판정) — 기록은 쓰지 않는다.
    Hoard,
    /// 첫 지역의 내려가는 길 곁(0342 — 깬 지역 건너뛰기): 이 판에 첫 문지기를 이겼고, 둘째 · 셋째 문지기를 이긴 적 있는 기록인 셈 —
    /// 길을 밟으면 내려갈 곳을 묻는다. 기록은 쓰지 않는다.
    WayDown,
    /// PoC·개발 아레나(`scenario::LIST`).
    Scenario(Scenario),
    /// 연구소(메뉴의 설정 아래 줄과 같은 창, 0079).
    Lab,
    /// 크레딧(0392 걸음 7): 엔딩 뒤의 갈래(`AfterCredits::Ending`)로 연다 — 끝나거나 건너뛰면 이긴 판의 결과 화면. 설정의 "만든 이들"은
    /// 다른 갈래(연 곳으로)다. 걸음 6의 엔딩 장면이 서기 전에 엔딩 뒤의 흐름을 여기서 본다.
    Credits,
    /// 기술 화면(0151 → 0161 — 멈춤의 기술 줄과 같은 화면, 읽기·끼우기): 아레나에는 멈춤이 없어 여기서 끼운다.
    Skills,
    /// 기술 판을 모두 끝 단으로·패시브 칸을 모두 열림으로(0158·0161 — 켬/끔): 개발 판·아레나에서 단과 고르기를 시험한다. 기록에 쓰지 않는다.
    SkillsMax,
    /// 끝 단으로 올린 판의 3단 고르기를 모두 뒤집는다(ㄱ ↔ ㄴ). 기록에 쓰지 않는다.
    SkillsFlip,
    /// 든 무기 바꾸기(0223 V3 — 스킬은 무기 갈래를 탄다: 아레나에는 장비 탭이 없어 여기서 든다). 기록에 쓰지 않는다.
    Arm,
    /// 보조무기 바꾸기(0272 1b — 보조특성·교체 공격을 아레나에서 본다). 기록에 쓰지 않는다.
    ArmSub,
    /// 보조무기 비우기(0276 — 켬/끔: 아레나의 보조무기 슬롯을 비워 빈 손의 결을 본다). 기록에 쓰지 않는다.
    ArmBare,
    /// 방패 장착(0288 — 켬/끔: 지금 주무기에 순례자의 방패를 들거나 내린다. 방패를 못 드는 무기면 거절하고 설명 줄이 까닭을 말한다).
    /// 사장 2026-11-29 "너무 복잡하잖아?": 방패는 "주무기 바꾸기"의 차례에서 빠졌다. 기록에 쓰지 않는다.
    ArmShield,
    /// 성능 줄(F3과 같은 개발 줄) 켬/끔 — 키보드가 없는 기기(Android·iOS)에서 프레임 시간을 본다(0186 상주 지형 A/B).
    PerfLine,
    /// 모션 보기(2026-11-15): 이 무기(`weapons::IDS`의 자리)를 든 방랑자의 동작을 하나씩.
    Motion(u8),
}

/// 소품 앞에 서는 개발 줄(0394): 어느 지역의 무엇.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Thing {
    Cart,
    Dirt,
    ThreadWall,
    Pillar,
    Well,
}

impl Thing {
    fn stage(self) -> usize {
        match self {
            Thing::Cart => 3,
            Thing::Dirt => 5,
            Thing::ThreadWall => 6,
            Thing::Pillar | Thing::Well => 7,
        }
    }

    /// 그 소품이 화면 가운데 위에 오는 자리(없으면 지역의 처음 자리 그대로).
    fn stand(self, w: &World, run: &crate::stage::StageRun) -> Option<Vec3> {
        let south = |at: Vec3, m: f32| vec3(at.x, at.y, at.z + m);
        match self {
            // 지금 수레가 선 곳의 옆(레일이 길면 가운데서는 수레가 안 보인다) — 문지기 터의 수레와 누가 탄 수레는 건너뛴다(깨운다).
            Thing::Cart => w
                .carts
                .iter()
                .filter(|c| !c.boss && c.rider.is_none())
                .flat_map(|c| [1.0, -1.0].map(|k| (c.wait, c.pos() + c.side() * (3.0 * k))))
                .filter(|&(_, p)| run.level.on_floor(p))
                // 가장 늦게 떠나는 수레의 앞쪽(카메라 쪽).
                .max_by(|(u, p), (v, q)| u.total_cmp(v).then(p.z.total_cmp(&q.z)))
                .map(|(_, p)| p),
            Thing::Dirt => run
                .tunnel
                .map(|b| vec3(b.center().x, b.min.y, b.max.z + 2.0)),
            Thing::ThreadWall => w.seam.walls.last().map(|l| l.from - l.dir * 5.0),
            Thing::Pillar => w.sap_pillars.first().map(|p| south(p.at, 3.0)),
            Thing::Well => w.well.map(|at| south(at, 5.0)),
        }
    }
}

/// 손으로 적는 줄(묶음, 시작할 것) — 묶음 안 순서 = 표 순서. 무기마다의 줄(모션 보기 · 무기가 나오는 상자)은 표에서 선다(`dev_list`). 시험 스크립트는 줄을 세지 않고 이름으로 부른다(0278 R13 — `DevCmd`,
/// `tools/test/scene.js` `dev`·`devRow`): 줄을 어디에 끼워도 스크립트의 길은 그대로다(아래 "끝에 둔다"는 그 전의 까닭).
const FIXED_ROWS: [(DevCat, DevStart); 99] = [
    (DevCat::Tools, DevStart::Lab),
    (DevCat::Tools, DevStart::Credits),
    (DevCat::Tools, DevStart::Scenario(Scenario::Empty)),
    (DevCat::Skills, DevStart::Skills),
    (DevCat::Skills, DevStart::SkillsMax),
    (DevCat::Skills, DevStart::SkillsFlip),
    (DevCat::Skills, DevStart::Scenario(Scenario::Skills)),
    (DevCat::Skills, DevStart::Scenario(Scenario::Tray)),
    // 끝에 둔다 — 시험 스크립트가 세는 앞 줄들의 자리를 밀지 않는다.
    (DevCat::Skills, DevStart::Arm),
    // 0272 1b: 역시 끝에.
    (DevCat::Skills, DevStart::ArmSub),
    // 0276: 역시 끝에.
    (DevCat::Skills, DevStart::ArmBare),
    (DevCat::Skills, DevStart::ArmShield),
    (DevCat::Stage, DevStart::Entrance),
    (DevCat::Stage, DevStart::Gate),
    (DevCat::Stage, DevStart::Village),
    (DevCat::Stage, DevStart::Residents),
    (DevCat::Stage, DevStart::Stones),
    (DevCat::Stage, DevStart::Chest),
    (DevCat::Stage, DevStart::Garden),
    (DevCat::Stage, DevStart::Works),
    // 0262: 묶음의 끝에 둔다(시험 스크립트가 세는 앞 줄을 밀지 않는다).
    (DevCat::Stage, DevStart::Prologue),
    // 0270 D: 역시 끝에.
    (DevCat::Stage, DevStart::Field(FieldLot::Sanctuary)),
    (DevCat::Stage, DevStart::Hoard),
    // 0274 ⑦: 역시 끝에.
    (DevCat::Stage, DevStart::WallChest),
    (DevCat::Stage, DevStart::ShieldChest),
    // 0291: 역시 끝에.
    (DevCat::Stage, DevStart::Merchant { garden: false }),
    (DevCat::Stage, DevStart::Merchant { garden: true }),
    (DevCat::Stage, DevStart::Water { works: false }),
    (DevCat::Stage, DevStart::Water { works: true }),
    // 0342: 역시 끝에.
    (DevCat::Stage, DevStart::WayDown),
    // 0349: 역시 끝에.
    (DevCat::Stage, DevStart::Field(FieldLot::Village)),
    // 0351: 역시 끝에.
    (DevCat::Stage, DevStart::Field(FieldLot::Garden)),
    // 0352: 역시 끝에.
    (DevCat::Stage, DevStart::Field(FieldLot::Workings)),
    // 0384: 역시 끝에.
    (DevCat::Stage, DevStart::Resonance),
    // 0386: 역시 끝에.
    (DevCat::Stage, DevStart::Inner),
    // 0387: 역시 끝에.
    (DevCat::Stage, DevStart::Field(FieldLot::Inner)),
    (DevCat::Stage, DevStart::InnerGate),
    // 0388: 역시 끝에.
    (DevCat::Stage, DevStart::Seat),
    (DevCat::Stage, DevStart::SeatGate),
    (DevCat::Stage, DevStart::Field(FieldLot::Seat)),
    // 0390: 역시 끝에.
    (DevCat::Stage, DevStart::Thirst),
    (DevCat::Stage, DevStart::ThirstGate),
    (DevCat::Stage, DevStart::ThirstSluice),
    (DevCat::Stage, DevStart::Thing(Thing::Cart)),
    (DevCat::Stage, DevStart::Thing(Thing::Dirt)),
    (DevCat::Stage, DevStart::Thing(Thing::ThreadWall)),
    (DevCat::Stage, DevStart::Thing(Thing::Pillar)),
    (DevCat::Stage, DevStart::Thing(Thing::Well)),
    (DevCat::Stage, DevStart::ThirstCore),
    (DevCat::Stage, DevStart::Field(FieldLot::Thirst)),
    // 0392: 역시 끝에.
    (DevCat::Stage, DevStart::Below),
    (DevCat::Stage, DevStart::BelowGate),
    (DevCat::Stage, DevStart::BelowGrip),
    // 0392 9절 8: 기억의 자리 넷 + 기억 하나를 이긴 판의 문 앞.
    (DevCat::Stage, DevStart::BelowMemory(0)),
    (DevCat::Stage, DevStart::BelowMemory(1)),
    (DevCat::Stage, DevStart::BelowMemory(2)),
    (DevCat::Stage, DevStart::BelowMemory(3)),
    (DevCat::Stage, DevStart::BelowGateLoose),
    // 0402: 역시 끝에.
    (DevCat::Stage, DevStart::Lamps),
    (DevCat::Combat, DevStart::Scenario(Scenario::Boss)),
    (DevCat::Combat, DevStart::Scenario(Scenario::Pillars)),
    (DevCat::Combat, DevStart::Scenario(Scenario::Duel)),
    (DevCat::Combat, DevStart::Scenario(Scenario::Elites)),
    (DevCat::Combat, DevStart::Scenario(Scenario::Newcomers)),
    (DevCat::Combat, DevStart::Scenario(Scenario::Bellkeeper)),
    (DevCat::Combat, DevStart::Scenario(Scenario::WardenTwo)),
    (DevCat::Combat, DevStart::Scenario(Scenario::BellkeeperTwo)),
    (DevCat::Combat, DevStart::Scenario(Scenario::Mossward)),
    (DevCat::Combat, DevStart::Scenario(Scenario::MosswardTwo)),
    (DevCat::Combat, DevStart::Scenario(Scenario::Horde)),
    (DevCat::Combat, DevStart::Scenario(Scenario::Workers)),
    // 0234: 끝에 둔다(시험 스크립트가 세는 앞 줄을 밀지 않는다).
    (DevCat::Combat, DevStart::Scenario(Scenario::Overseer)),
    // 0270 D: 필드 보스 — 역시 끝에.
    (DevCat::Combat, DevStart::Scenario(Scenario::Stag)),
    (DevCat::Combat, DevStart::Scenario(Scenario::StagTwo)),
    // 0272 2단계: 창의 한 줄 — 역시 끝에.
    (DevCat::Combat, DevStart::Scenario(Scenario::Line)),
    // 0341: 엘리트 성질 둘 — 역시 끝에.
    (DevCat::Combat, DevStart::Scenario(Scenario::Kin)),
    // 0344: 등잔 진 잔재 — 역시 끝에.
    (DevCat::Combat, DevStart::Scenario(Scenario::Lamps)),
    // 0345: 천 쓴 것 — 역시 끝에.
    (DevCat::Combat, DevStart::Scenario(Scenario::Shroud)),
    // 0346: 포자 버섯 — 역시 끝에.
    (DevCat::Combat, DevStart::Scenario(Scenario::Spores)),
    // 0347: 광차 탄 것 — 역시 끝에.
    (DevCat::Combat, DevStart::Scenario(Scenario::Rails)),
    // 0349: 필드 보스 — 역시 끝에.
    (DevCat::Combat, DevStart::Scenario(Scenario::Hermit)),
    (DevCat::Combat, DevStart::Scenario(Scenario::HermitTwo)),
    // 0351: 필드 보스 — 역시 끝에.
    (DevCat::Combat, DevStart::Scenario(Scenario::Roller)),
    (DevCat::Combat, DevStart::Scenario(Scenario::RollerTwo)),
    // 0352: 필드 보스 — 역시 끝에.
    (DevCat::Combat, DevStart::Scenario(Scenario::Eel)),
    (DevCat::Combat, DevStart::Scenario(Scenario::EelTwo)),
    (DevCat::Combat, DevStart::Scenario(Scenario::Sluices)),
    (DevCat::Combat, DevStart::Scenario(Scenario::DryMobs)),
    (DevCat::Combat, DevStart::Scenario(Scenario::Wellkeeper)),
    (DevCat::Combat, DevStart::Scenario(Scenario::WellkeeperTwo)),
    (DevCat::Combat, DevStart::Scenario(Scenario::Beetle)),
    (DevCat::Combat, DevStart::Scenario(Scenario::BeetleTwo)),
    // 0392 6절: 성질을 둘 겹친 엘리트 셋 — 역시 끝에.
    (DevCat::Combat, DevStart::Scenario(Scenario::Twofold)),
    // 0392 5절: 놓지 못한 실 — 역시 끝에.
    (DevCat::Combat, DevStart::Scenario(Scenario::Holdfast)),
    (DevCat::Combat, DevStart::Scenario(Scenario::HoldfastTwo)),
    (DevCat::Combat, DevStart::Scenario(Scenario::HoldfastLast)),
    (DevCat::Perf, DevStart::PerfLine),
    (DevCat::Perf, DevStart::Scenario(Scenario::Stress40)),
    (DevCat::Perf, DevStart::Scenario(Scenario::Stress80)),
];

/// 개발 창의 줄 전부: 손으로 적는 줄 + 무기마다의 줄(0278 R19 — 무기 표 `weapons::IDS`의 차례): 모션 보기는 무기마다 하나, 무기가
/// 나오는 상자는 스테이지 표의 상자에 든 무기마다 하나(스테이지 묶음 끝). 새 무기는 여기에 손대지 않는다.
pub(super) fn dev_list() -> Vec<(DevCat, DevStart)> {
    let motions =
        (0..crate::weapons::IDS.len() as u8).map(|w| (DevCat::Motion, DevStart::Motion(w)));
    let chests = crate::weapons::IDS
        .into_iter()
        .filter(|&w| chest_region(w).is_some())
        .map(|w| (DevCat::Stage, DevStart::WeaponChest(w)));
    FIXED_ROWS
        .into_iter()
        .chain(motions)
        .chain(chests)
        .collect()
}

/// 무기 `w`가 든 상자의 지역(`stage::STAGES`의 앞 `REGIONS`개 — 서막 숲은 상자가 없다), 없으면 없음.
fn chest_region(w: crate::weapons::Id) -> Option<usize> {
    crate::stage::STAGES[..crate::stage::REGIONS]
        .iter()
        .position(|d| d.chest_loot.contains(&crate::stage::Loot::Weapon(w)))
}

/// 묶음 `tab`의 줄.
pub(super) fn dev_items(tab: usize) -> Vec<DevStart> {
    let cat = DEV_CATS[tab.min(DEV_CATS.len() - 1)];
    dev_list()
        .into_iter()
        .filter(|(c, _)| *c == cat)
        .map(|(_, e)| e)
        .collect()
}

/// 이름 있는 "들기" 명령의 칸(0223 V3 → 0278 R19 — 무기 표 `weapons::IDS`에서 선다): 무기마다 그것만, 방패를 드는 무기는 순례자의
/// 방패와 함께 한 칸 더(방패 트리의 스킬을 끼워 보게, 0270 C3). 시험 스크립트는 세지 않고 이름(`Arm(Wand)` · `Arm(Sword+Shield)`,
/// `DevCmd`)으로 든다(0278 R13) — 새 무기는 여기에 손대지 않는다. 개발 창의 "주무기 바꾸기"는 무기만 돈다(`arm_steps`, 0288).
fn arm_cycle() -> Vec<(crate::weapons::Id, bool)> {
    crate::weapons::IDS
        .into_iter()
        .flat_map(|w| std::iter::once((w, false)).chain(shield_fits(w).then_some((w, true))))
        .collect()
}

/// 이 무기에 방패를 들 수 있나(개발 창): 종류가 있는 한손 무기이고 보조무기 슬롯이 잠기지 않았다(맨손 0286은 잠긴다 — `arm_world`가 내린다).
pub(super) fn shield_fits(w: crate::weapons::Id) -> bool {
    w.takes_shield()
}

/// 놀이터의 보조무기 슬롯에 선 것(방패를 들었나 · 멘 보조무기 · "보조무기 비우기") — 게임과 같이 **슬롯은 하나**다(0224):
/// 방패를 들면 멘 무기와 비우기를 내리고, 무기를 메거나 비우기를 켜면 방패를 내린다. 마지막에 고른 것이 선다 — 개발 창의
/// 세 줄이 서로 어긋난 채 아레나에서 방패만 말없이 사라지지 않게(사장 2026-11-27 "방패가 없는데..?").
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct OffSlot {
    pub shield: bool,
    pub sub: Option<crate::weapons::Id>,
    pub bare: bool,
}

/// 보조 슬롯에 고른 것.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum OffPick {
    Shield(bool),
    Sub(Option<crate::weapons::Id>),
    Bare(bool),
}

impl OffSlot {
    pub(super) fn pick(self, p: OffPick) -> OffSlot {
        match p {
            OffPick::Shield(true) => OffSlot {
                shield: true,
                sub: None,
                bare: false,
            },
            OffPick::Shield(false) => OffSlot {
                shield: false,
                ..self
            },
            OffPick::Sub(Some(w)) => OffSlot {
                shield: false,
                sub: Some(w),
                bare: false,
            },
            OffPick::Sub(None) => OffSlot { sub: None, ..self },
            // 비우기를 켜도 멘 무기는 기억한다(끄면 되돌아온다) — 방패는 다시 골라야 선다.
            OffPick::Bare(true) => OffSlot {
                shield: false,
                bare: true,
                ..self
            },
            OffPick::Bare(false) => OffSlot {
                bare: false,
                ..self
            },
        }
    }
}

/// "주무기 바꾸기"가 도는 차례(0288 — 사장 2026-11-29 "너무 복잡하잖아?"): 무기만, 표의 차례로. 방패는 따로 "방패 장착" 줄이
/// 켜고 끈다 — 무기를 넘겨도 방패는 그대로 두고(드는 무기면), 못 드는 무기로 넘기면 내린다(`App::dev_arm_next`).
fn arm_steps() -> Vec<crate::weapons::Id> {
    crate::weapons::IDS.to_vec()
}

/// 무기를 넘긴 뒤에도 방패가 남나(0288): 방패를 들고 있었고 새 무기가 방패를 든다. 순수 — 시험.
pub(super) fn shield_after_arm(had: bool, w: crate::weapons::Id) -> bool {
    had && shield_fits(w)
}

/// "방패 장착" 줄을 고르면(0288): 방패를 드는 무기면 켬/끔을 뒤집고, 못 드는 무기면 그대로 둔다(`None` = 거절). 순수 — 시험.
pub(super) fn shield_toggle(on: bool, w: crate::weapons::Id) -> Option<bool> {
    shield_fits(w).then_some(!on)
}

/// 차례의 이름 줄(개발 창 설명 — `ARM_NOTE`의 `{1}` · `ARM_SUB_NOTE`의 `{1}`): 무기 이름을 화살표로.
fn arm_names(arms: impl Iterator<Item = Option<crate::weapons::Id>>) -> String {
    arms.map(|a| a.map_or(s().slot_empty, weapon_name))
        .collect::<Vec<_>>()
        .join(" → ")
}

/// "보조무기 바꾸기"가 도는 무기(종류가 있는 것 — 맨손은 메지 않는다, 표 `weapons::IDS`의 차례).
fn sub_ids() -> Vec<crate::weapons::Id> {
    crate::weapons::IDS.into_iter().collect()
}

/// 이름 있는 개발 명령(0278 R13 — 헤드리스 시험 · 재기가 개발 창을 세어 누르지 않고 이름으로 부른다): 웹은 페이지의
/// `window.knellDev`(이름의 배열 — 프레임마다 앞에서부터 꺼내 차례로 한다, `screen::dev_command`), PC는 `KNELL_BOOT`(쉼표로 여럿).
/// 이름은 모두 있는 표의 Debug에서 선다 — 따로 적은 목록이 없다: 개발 창 줄 `DevStart`(`Garden` · `Scenario(Stress80)` — 그 줄을
/// 고른 것과 같다), `Dev(<줄>)`(개발 창을 그 줄에 커서를 두고 연다 — 시작하지 않는다), `Arm(<무기>)` · `Arm(<무기>+Shield)`(`arm_cycle`의
/// 한 칸을 바로 든다), `ArmSub(<무기>)` · `ArmSub(None)`(`sub_ids`), `Lab(<연구소 값 이름>=<값>)`(0320 — 표가 아니라 `dev_command`가
/// 바로 읽는다: 판을 다시 열지 않고 값을 바꾼다, `KNELL_LAB`과 같은 `lab_set`). 모르는 이름은 콘솔 에러 `knellDev: …`(스크립트가 실패로 본다).
#[cfg(any(feature = "dev", test))]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum DevCmd {
    Start(DevStart),
    Show(DevStart),
    Arm(crate::weapons::Id, bool),
    Sub(Option<crate::weapons::Id>),
}

#[cfg(any(feature = "dev", test))]
impl DevCmd {
    /// 받는 명령 전부(이름의 출처 = 표).
    fn all() -> Vec<DevCmd> {
        let rows = dev_list().into_iter().map(|(_, e)| e);
        rows.clone()
            .map(DevCmd::Start)
            .chain(rows.map(DevCmd::Show))
            .chain(arm_cycle().into_iter().map(|(w, s)| DevCmd::Arm(w, s)))
            .chain(std::iter::once(DevCmd::Sub(None)))
            .chain(sub_ids().into_iter().map(|w| DevCmd::Sub(Some(w))))
            .collect()
    }

    fn name(self) -> String {
        match self {
            DevCmd::Start(e) => format!("{e:?}"),
            DevCmd::Show(e) => format!("Dev({e:?})"),
            DevCmd::Arm(w, false) => format!("Arm({w:?})"),
            DevCmd::Arm(w, true) => format!("Arm({w:?}+Shield)"),
            DevCmd::Sub(None) => "ArmSub(None)".to_string(),
            DevCmd::Sub(Some(w)) => format!("ArmSub({w:?})"),
        }
    }

    fn parse(s: &str) -> Option<DevCmd> {
        Self::all().into_iter().find(|c| c.name() == s.trim())
    }
}

impl DevStart {
    /// 상자 곁 줄이면 (지역, 그 상자의 것 — `None` = 그 지역의 첫 상자)(와일드카드 없이 — 0278 R14). 무기가 나오는 상자는 그 무기를
    /// 든 지역(`chest_region` — 스테이지 표), 성소의 옛 무기 상자 둘(0274 ⑦)은 첫 지역(건너지 않는다), 첫 상자는 둘째 지역.
    fn chest(self) -> Option<(usize, Option<crate::stage::Loot>)> {
        use crate::stage::Loot;
        Some(match self {
            DevStart::Chest => (1, None),
            DevStart::WeaponChest(w) => (chest_region(w)?, Some(Loot::Weapon(w))),
            DevStart::WallChest => (0, Some(Loot::Stone)),
            DevStart::ShieldChest => (0, Some(Loot::Shield(crate::shield::Id::Pilgrim))),
            DevStart::Entrance
            | DevStart::Gate
            | DevStart::Village
            | DevStart::Garden
            | DevStart::Works
            | DevStart::Resonance
            | DevStart::Inner
            | DevStart::InnerGate
            | DevStart::Seat
            | DevStart::SeatGate
            | DevStart::Thirst
            | DevStart::ThirstGate
            | DevStart::ThirstSluice
            | DevStart::Thing(_)
            | DevStart::ThirstCore
            | DevStart::Below
            | DevStart::BelowGate
            | DevStart::BelowGrip
            | DevStart::BelowMemory(_)
            | DevStart::BelowGateLoose
            | DevStart::Prologue
            | DevStart::Residents
            | DevStart::Merchant { .. }
            | DevStart::Lamps
            | DevStart::Water { .. }
            | DevStart::Stones
            | DevStart::Field(_)
            | DevStart::Hoard
            | DevStart::WayDown
            | DevStart::Scenario(_)
            | DevStart::Lab
            | DevStart::Credits
            | DevStart::Skills
            | DevStart::SkillsMax
            | DevStart::SkillsFlip
            | DevStart::Arm
            | DevStart::ArmSub
            | DevStart::ArmBare
            | DevStart::ArmShield
            | DevStart::PerfLine
            | DevStart::Motion(_) => return None,
        })
    }

    fn name(self) -> &'static str {
        match self {
            DevStart::Entrance => t(dv::ENTRANCE),
            DevStart::Gate => t(dv::GATE),
            DevStart::Village => t(dv::VILLAGE),
            DevStart::Garden => t(dv::GARDEN),
            DevStart::Works => t(dv::WORKS),
            DevStart::Resonance => t(dv::RESONANCE),
            DevStart::Inner => t(dv::INNER),
            DevStart::InnerGate => t(dv::INNER_GATE),
            DevStart::Seat => t(dv::SEAT),
            DevStart::SeatGate => t(dv::SEAT_GATE),
            DevStart::Thirst => t(dv::THIRST),
            DevStart::ThirstGate => t(dv::THIRST_GATE),
            DevStart::ThirstSluice => t(dv::THIRST_SLUICE),
            DevStart::Thing(k) => t(dv::THING[k as usize]),
            DevStart::ThirstCore => t(dv::THIRST_CORE),
            DevStart::Below => t(dv::BELOW),
            DevStart::BelowGate => t(dv::BELOW_GATE),
            DevStart::BelowGrip => t(dv::BELOW_GRIP),
            DevStart::BelowMemory(k) => t(dv::BELOW_MEMORY[k.min(3)]),
            DevStart::BelowGateLoose => t(dv::BELOW_GATE_LOOSE),
            DevStart::Prologue => t(dv::PROLOGUE),
            DevStart::Residents => t(dv::RESIDENTS),
            DevStart::Stones => t(dv::STONES),
            DevStart::Chest => t(dv::CHEST),
            // 나오는 곳 · 무기 이름은 `App::dev_name`이 채운다(무기 표의 줄 `Weapon::place` · `name`) — 여기는 바탕.
            DevStart::WeaponChest(_) => t(dv::WEAPON_CHEST),
            DevStart::WallChest => t(dv::WALL_CHEST),
            DevStart::ShieldChest => t(dv::SHIELD_CHEST),
            DevStart::Field(FieldLot::Sanctuary) => t(dv::FIELD),
            DevStart::Field(FieldLot::Village) => t(dv::FIELD_VILLAGE),
            DevStart::Field(FieldLot::Garden) => t(dv::FIELD_GARDEN),
            DevStart::Field(FieldLot::Workings) => t(dv::FIELD_WORKS),
            DevStart::Field(FieldLot::Inner) => t(dv::FIELD_INNER),
            DevStart::Field(FieldLot::Seat) => t(dv::FIELD_SEAT),
            DevStart::Field(FieldLot::Thirst) => t(dv::FIELD_THIRST),
            DevStart::Hoard => t(dv::HOARD),
            DevStart::WayDown => t(dv::WAY_DOWN),
            DevStart::Merchant { garden: false } => t(dv::MERCHANT),
            DevStart::Merchant { garden: true } => t(dv::MERCHANT_GARDEN),
            DevStart::Lamps => t(dv::LAMPS),
            DevStart::Water { works: false } => t(dv::WATER),
            DevStart::Water { works: true } => t(dv::WATER_WORKS),
            DevStart::Scenario(sc) => {
                let e = scenario::entry(sc);
                scenario_text(e.name, e.checks).0
            }
            DevStart::Lab => t(dv::LAB_START),
            DevStart::Credits => t(dv::CREDITS_START),
            DevStart::Skills => t(dv::SKILLS_START),
            DevStart::SkillsMax => t(dv::SKILLS_MAX),
            DevStart::SkillsFlip => t(dv::SKILLS_FLIP),
            DevStart::Arm => t(dv::ARM),
            DevStart::ArmSub => t(dv::ARM_SUB),
            DevStart::ArmBare => t(dv::ARM_BARE),
            DevStart::ArmShield => t(dv::ARM_SHIELD),
            DevStart::PerfLine => t(dv::PERF_LINE),
            // 이름은 무기를 채워야 해서 `App::dev_name`이 만든다 — 여기는 바탕.
            DevStart::Motion(_) => t(dv::MOTION_START),
        }
    }

    fn note(self) -> String {
        match self {
            DevStart::Entrance
            | DevStart::Gate
            | DevStart::Village
            | DevStart::Garden
            | DevStart::Works
            | DevStart::Resonance
            | DevStart::Inner
            | DevStart::InnerGate
            | DevStart::Seat
            | DevStart::SeatGate
            | DevStart::Thirst
            | DevStart::ThirstGate
            | DevStart::ThirstSluice
            | DevStart::Thing(_)
            | DevStart::ThirstCore
            | DevStart::Below
            | DevStart::BelowGate
            | DevStart::BelowGrip
            | DevStart::BelowMemory(_)
            | DevStart::BelowGateLoose
            | DevStart::Prologue
            | DevStart::Residents
            | DevStart::Stones
            | DevStart::Chest
            | DevStart::WeaponChest(_)
            | DevStart::WallChest
            | DevStart::ShieldChest
            | DevStart::Merchant { .. }
            | DevStart::Lamps
            | DevStart::Water { .. }
            | DevStart::Field(_)
            | DevStart::Hoard
            | DevStart::WayDown => t(dv::STAGE_NOTE).to_string(),
            DevStart::Scenario(sc) => {
                let n = scenario::LIST
                    .iter()
                    .position(|e| e.scenario == sc)
                    .unwrap_or(0)
                    + 1;
                let e = scenario::entry(sc);
                let checks = scenario_text(e.name, e.checks).1;
                fill(t(dv::SCENARIO_NOTE), &[&n.to_string(), checks])
            }
            DevStart::Lab => t(dv::LAB_NOTE).to_string(),
            DevStart::Credits => t(dv::CREDITS_NOTE).to_string(),
            DevStart::Skills => t(dv::SKILLS_NOTE).to_string(),
            // 지금 상태({0})는 앱이 채운다(`App::dev_note`).
            DevStart::SkillsMax => t(dv::SKILLS_MAX_NOTE).to_string(),
            DevStart::SkillsFlip => t(dv::SKILLS_FLIP_NOTE).to_string(),
            // 지금 든 무기({0})는 앱이 채운다.
            DevStart::Arm => t(dv::ARM_NOTE).to_string(),
            DevStart::ArmSub => t(dv::ARM_SUB_NOTE).to_string(),
            DevStart::ArmBare => t(dv::ARM_BARE_NOTE).to_string(),
            DevStart::ArmShield => t(dv::ARM_SHIELD_NOTE).to_string(),
            DevStart::PerfLine => t(dv::PERF_LINE_NOTE).to_string(),
            DevStart::Motion(_) => t(dv::MOTION_NOTE).to_string(),
        }
    }
}

/// 개발 창의 기술 판 줄을 고르면(0158): "다 올리기"는 켬/끔(켜면 끝 단 · 고르기 ㄱ), "고르기 바꾸기"는 끝 단 판의 고르기를
/// 모두 뒤집는다(꺼져 있으면 ㄴ으로 켠다). 순수 — 시험.
pub(super) fn dev_board_step(
    now: Option<crate::skills::Board>,
    e: DevStart,
) -> Option<crate::skills::Board> {
    use crate::skills::{Board, Pick};
    match (e, now) {
        (DevStart::SkillsMax, None) => Some(Board::maxed(Pick::A)),
        (DevStart::SkillsMax, Some(_)) => None,
        (DevStart::SkillsFlip, None) => Some(Board::maxed(Pick::B)),
        (DevStart::SkillsFlip, Some(b)) => Some(Board::maxed(b.pick[0].other())),
        (_, now) => now,
    }
}

impl App {
    /// 개발 창 한 틱: 뒤로·✕·창 밖 = 나가기, 좌우·스킬 버튼(Q/E, 0151)·탭 누르기 = 묶음, 위아래·굴리기 = 줄, 확인·줄 누르기 = 시작.
    pub(super) fn tick_dev(&mut self, a: &Actions, tab: usize) {
        let a = &self.small_strip_input(a);
        let tap = a.tap.and_then(|p| self.hit_at(p));
        if a.back || a.pause || tap == Some(Hit::Close) {
            self.go(Go::Back);
            return;
        }
        let n = DEV_CATS.len();
        let step = (a.menu_right || a.tab_next) as i32 - (a.menu_left || a.tab_prev) as i32;
        let to = match tap {
            Some(Hit::Cell(1, i)) => Some(i),
            _ if step != 0 => Some((tab as i32 + step).rem_euclid(n as i32) as usize),
            _ => None,
        };
        if let Some(to) = to.filter(|&i| i != tab) {
            // 묶음은 장면 칸의 상태(0066): 지금 칸을 새 묶음으로 바꿔 연다(커서는 첫 줄).
            self.go(Go::Back);
            self.go(Go::Open(Scene::Dev { tab: to as u8 }));
            self.snd(crate::sfx::Id::UiMove);
            return;
        }
        let items = dev_items(tab);
        if let Some(i) = self.menu_pick(a, items.len()) {
            if let Some(&e) = items.get(i) {
                self.dev_start(e);
            }
        }
    }

    /// 개발 창에서 시작(0075): 스테이지 판은 기록 슬롯에 쓰지 않는다(`dev_run` — 슬롯을 고르면 풀린다).
    fn dev_start(&mut self, e: DevStart) {
        match e {
            DevStart::Entrance | DevStart::Gate => {
                self.dev.run = true;
                self.restart();
                if e == DevStart::Gate {
                    self.run.dev_skip_to_gate(&mut self.world);
                }
                self.cam = self.cam.renew(self.world.player.pos, &self.t);
                self.go(Go::Root(Scene::Play));
            }
            // 필드 보스의 터(0270 D): 첫 지역을 세우고 터의 들머리(보스에서 서쪽 12m — 일어나는 거리 밖)에 동쪽을 보고 선다.
            DevStart::Field(lot) => {
                self.dev.run = true;
                self.restart();
                let region = lot.stage();
                if region > 0 {
                    self.this_run.down = region;
                    self.cross_to(region, false);
                }
                let home = self.run.level.marks_of(crate::stage::FIELD_GLYPH).next();
                if let Some(at) = home {
                    // 터의 들머리 쪽 12 m에서 보스를 보고 선다: 성소는 서쪽(동쪽을 본다), 마을 · 정원 · 갱도는 남쪽(북쪽을 본다 —
                    // 갱도는 웅덩이의 남쪽 물가에서 두 칸 물러난 자리다).
                    // 뿌리의 안쪽은 곁방의 동쪽 어귀(굴벌레의 서쪽 방 — 서쪽을 본다), 빈 자리도 곁방의 동쪽 어귀(문 쪽 띠 — 가운데
                    // 섬의 좀벌레를 서쪽으로 본다, 사이에 동쪽 틈의 다리).
                    let (off, facing) = match lot {
                        FieldLot::Sanctuary => (vec3(-12.0, 0.0, 0.0), std::f32::consts::FRAC_PI_2),
                        FieldLot::Inner | FieldLot::Seat | FieldLot::Thirst => {
                            (vec3(12.0, 0.0, 0.0), -std::f32::consts::FRAC_PI_2)
                        }
                        FieldLot::Village | FieldLot::Garden | FieldLot::Workings => {
                            (vec3(0.0, 0.0, 12.0), std::f32::consts::PI)
                        }
                    };
                    let pl = &mut self.world.player;
                    pl.pos = at + off;
                    pl.prev = pl.pos;
                    pl.facing = facing;
                }
                self.run.intro = 0.0;
                self.cam = self.cam.renew(self.world.player.pos, &self.t);
                self.go(Go::Root(Scene::Play));
            }
            // 떼 마당(0310): 첫 지역을 세우고 첫 마당의 무더기에서 13 m 떨어진 바닥(무리가 깨는 거리 밖)에 무더기를 보고 선다.
            DevStart::Hoard => {
                self.dev.run = true;
                self.restart();
                if let Some(c) = self.run.yards.first().map(|y| y.center) {
                    let spot = (0..16)
                        .map(|k| {
                            let a = k as f32 / 16.0 * std::f32::consts::TAU;
                            c + vec3(a.sin_d(), 0.0, a.cos_d()) * 13.0
                        })
                        .filter(|p| self.run.level.on_floor(*p))
                        // 들어오는 쪽(깨어난 자리에 가까운 쪽)에서 본다.
                        .min_by(|a, b| {
                            let s = self.run.level.player_start;
                            a.distance(s).total_cmp(&b.distance(s))
                        });
                    if let Some(p) = spot {
                        let y = self.world.ground_y(p);
                        let to = c - p;
                        let pl = &mut self.world.player;
                        pl.pos = vec3(p.x, y, p.z);
                        pl.prev = pl.pos;
                        pl.facing = to.x.atan2_d(to.z);
                    }
                }
                self.run.intro = 0.0;
                self.cam =
                    self.cam
                        .renew_facing(self.world.player.pos, self.world.player.facing, &self.t);
                self.go(Go::Root(Scene::Play));
            }
            // 고인 물(0301): 그 지역을 세우고 첫 물 칸에서 한 칸 안쪽(물속)에 남동쪽을 보고 선다. 필드 보스의 물(0352 — 뱀장어의
            // 방)은 건너뛴다: 여기는 물의 그림 · 찰박을 보는 줄이다.
            DevStart::Lamps => {
                self.dev.run = true;
                self.restart();
                self.progress.grasp_cores = self.progress.grasp_cores.max(1);
                self.this_run.down = 6;
                self.cross_to(6, false);
                self.world.set_embers(crate::tuning::LAMP_COST * 7);
                self.progress.embers = self.world.embers();
                let from = self.run.level.player_start;
                let near = |a: &&Vec3, b: &&Vec3| a.distance(from).total_cmp(&b.distance(from));
                if let Some(&at) = self.run.rests.iter().min_by(near) {
                    let pl = &mut self.world.player;
                    pl.pos = at + vec3(0.0, 0.0, 1.6);
                    pl.prev = pl.pos;
                    pl.facing = std::f32::consts::PI;
                }
                self.run.intro = 0.0;
                self.cam = self.cam.renew(self.world.player.pos, &self.t);
                self.go(Go::Root(Scene::Play));
            }
            DevStart::Water { works } => {
                self.dev.run = true;
                self.restart();
                self.this_run.down = if works { 3 } else { 2 };
                self.cross_to(if works { 3 } else { 2 }, false);
                let lots: Vec<Vec3> = self.run.level.marks_of(crate::stage::FIELD_GLYPH).collect();
                let apart = |m: &Vec3| {
                    lots.iter().all(|q| {
                        vec2(q.x - m.x, q.z - m.z).length() > crate::tuning::EEL_POOL_R + 4.0
                    })
                };
                if let Some(at) = self.run.level.marks_of('~').find(apart) {
                    let pl = &mut self.world.player;
                    pl.pos = at + vec3(2.0, 0.0, 2.0);
                    pl.prev = pl.pos;
                    pl.facing = std::f32::consts::FRAC_PI_4;
                }
                self.run.intro = 0.0;
                self.cam = self.cam.renew(self.world.player.pos, &self.t);
                self.go(Go::Root(Scene::Play));
            }
            // 깬 지역 건너뛰기(0342): 첫 지역의 아래 길이 열린 채, 그 길에서 올라온 자리(표지의 남쪽 — 한 번 벗어났다 밟아야
            // 한다)에 선다. 둘째 · 셋째 문지기는 이긴 적 있는 셈이라 길을 밟으면 내려갈 곳을 묻는다(개발 판 — 기록에 쓰지 않는다).
            DevStart::WayDown => {
                self.dev.run = true;
                self.restart();
                self.this_run.down = 1;
                self.progress.bell_cores = self.progress.bell_cores.max(1);
                self.progress.moss_cores = self.progress.moss_cores.max(1);
                self.enter_stage(0);
                self.run.arrive_from_below(&mut self.world);
                self.run.intro = 0.0;
                let pl = &self.world.player;
                self.cam = self.cam.renew_facing(pl.pos, pl.facing, &self.t);
                self.go(Go::Root(Scene::Play));
            }
            DevStart::Merchant { garden } => {
                self.dev.run = true;
                self.restart();
                if garden {
                    self.this_run.down = 2;
                    self.cross_to(2, false);
                }
                let at = self
                    .run
                    .folk
                    .list
                    .iter()
                    .find(|(i, _)| crate::residents::RESIDENTS[*i].trades())
                    .map(|&(_, at)| at);
                if let Some(at) = at {
                    // 상인의 남쪽 곁에 북쪽을 보고 선다(말 걸기 거리 안).
                    let pl = &mut self.world.player;
                    pl.pos = at + vec3(0.0, 0.0, 1.6);
                    pl.prev = pl.pos;
                    pl.facing = std::f32::consts::PI;
                }
                self.run.intro = 0.0;
                self.cam = self.cam.renew(self.world.player.pos, &self.t);
                self.go(Go::Root(Scene::Play));
            }
            DevStart::Village => {
                self.dev.run = true;
                self.restart();
                // 이 판에 첫 문지기를 이긴 셈 — 내려가는 뿌리 굴(0174)부터 보인다.
                self.this_run.down = 1;
                self.interlude = Some(super::interlude::Interlude::Passage(
                    crate::descent::Passage::new(
                        1,
                        false,
                        self.run.def.depth_m,
                        crate::stage::STAGES[1].depth_m,
                    ),
                ));
                self.go(Go::Root(Scene::Play));
            }
            DevStart::Garden => {
                self.dev.run = true;
                self.restart();
                // 이 판에 두 문지기를 이긴 셈 — 마을에서 내려가는 뿌리 굴부터.
                self.this_run.down = 2;
                self.cross_to(1, false);
                self.interlude = Some(super::interlude::Interlude::Passage(
                    crate::descent::Passage::new(
                        2,
                        false,
                        crate::stage::STAGES[1].depth_m,
                        crate::stage::STAGES[2].depth_m,
                    ),
                ));
                self.go(Go::Root(Scene::Play));
            }
            DevStart::Works => {
                self.dev.run = true;
                self.restart();
                // 이 판에 세 문지기를 이긴 셈 — 정원에서 내려가는 뿌리 굴부터.
                self.this_run.down = 3;
                self.cross_to(2, false);
                self.interlude = Some(super::interlude::Interlude::Passage(
                    crate::descent::Passage::new(
                        3,
                        false,
                        crate::stage::STAGES[2].depth_m,
                        crate::stage::STAGES[3].depth_m,
                    ),
                ));
                self.go(Go::Root(Scene::Play));
            }
            DevStart::Resonance => {
                self.dev.run = true;
                self.restart();
                // 이 판에 네 문지기를 이긴 셈 — 작업층에서 내려가는 길부터.
                self.this_run.down = 4;
                self.cross_to(3, false);
                self.interlude = Some(super::interlude::Interlude::Passage(
                    crate::descent::Passage::new(
                        4,
                        false,
                        crate::stage::STAGES[3].depth_m,
                        crate::stage::STAGES[4].depth_m,
                    ),
                ));
                self.go(Go::Root(Scene::Play));
            }
            DevStart::InnerGate => {
                self.dev.run = true;
                self.restart();
                self.this_run.down = 5;
                self.cross_to(5, false);
                self.run.dev_skip_to_gate(&mut self.world);
                self.cam = self.cam.renew(self.world.player.pos, &self.t);
                self.go(Go::Root(Scene::Play));
            }
            DevStart::Inner => {
                self.dev.run = true;
                self.restart();
                // 이 판에 다섯 문지기를 이긴 셈 — 울림이 머무는 곳에서 내려가는 길부터.
                self.this_run.down = 5;
                self.cross_to(4, false);
                self.interlude = Some(super::interlude::Interlude::Passage(
                    crate::descent::Passage::new(
                        5,
                        false,
                        crate::stage::STAGES[4].depth_m,
                        crate::stage::STAGES[5].depth_m,
                    ),
                ));
                self.go(Go::Root(Scene::Play));
            }
            DevStart::SeatGate => {
                self.dev.run = true;
                self.restart();
                self.this_run.down = 6;
                self.cross_to(6, false);
                self.run.dev_skip_to_gate(&mut self.world);
                self.cam = self.cam.renew(self.world.player.pos, &self.t);
                self.go(Go::Root(Scene::Play));
            }
            DevStart::Seat => {
                self.dev.run = true;
                self.restart();
                // 이 판에 여섯 문지기를 이긴 셈 — 뿌리의 안쪽에서 내려가는 길부터.
                self.this_run.down = 6;
                self.cross_to(5, false);
                self.interlude = Some(super::interlude::Interlude::Passage(
                    crate::descent::Passage::new(
                        6,
                        false,
                        crate::stage::STAGES[5].depth_m,
                        crate::stage::STAGES[6].depth_m,
                    ),
                ));
                self.go(Go::Root(Scene::Play));
            }
            DevStart::ThirstGate => {
                self.dev.run = true;
                self.restart();
                self.this_run.down = 7;
                self.cross_to(7, false);
                self.run.dev_skip_to_gate(&mut self.world);
                self.cam = self.cam.renew(self.world.player.pos, &self.t);
                self.go(Go::Root(Scene::Play));
            }
            DevStart::Thing(k) => {
                self.dev.run = true;
                self.restart();
                self.this_run.down = k.stage();
                self.cross_to(k.stage(), false);
                if let Some(at) = k.stand(&self.world, &self.run) {
                    let pl = &mut self.world.player;
                    pl.pos = at;
                    pl.prev = at;
                    self.run.intro = 0.0;
                    // 곁의 수레는 살펴볼 만큼 쉬게 둔다(보통 2.4초면 떠난다).
                    for c in &mut self.world.carts {
                        if (c.pos() - at).length() < 4.0 {
                            c.wait = 10.0;
                        }
                    }
                }
                self.cam = self.cam.renew(self.world.player.pos, &self.t);
                self.go(Go::Root(Scene::Play));
            }
            DevStart::ThirstSluice => {
                self.dev.run = true;
                self.restart();
                self.this_run.down = 7;
                self.cross_to(7, false);
                self.run.dev_stand_at_first_post(&mut self.world);
                self.cam = self.cam.renew(self.world.player.pos, &self.t);
                self.go(Go::Root(Scene::Play));
            }
            DevStart::ThirstCore => {
                self.dev.run = true;
                self.restart();
                self.this_run.down = 7;
                self.cross_to(7, false);
                self.run.dev_fell_keeper(&mut self.world);
                self.cam = self.cam.renew(self.world.player.pos, &self.t);
                self.go(Go::Root(Scene::Play));
            }
            DevStart::Thirst => {
                self.dev.run = true;
                self.restart();
                // 이 판에 일곱 문지기를 이긴 셈 — 빈 자리에서 내려가는 길부터.
                self.this_run.down = 7;
                self.cross_to(6, false);
                self.interlude = Some(super::interlude::Interlude::Passage(
                    crate::descent::Passage::new(
                        7,
                        false,
                        crate::stage::STAGES[6].depth_m,
                        crate::stage::STAGES[7].depth_m,
                    ),
                ));
                self.go(Go::Root(Scene::Play));
            }
            DevStart::BelowGrip => {
                self.dev.run = true;
                self.restart();
                self.this_run.down = 8;
                self.cross_to(8, false);
                self.run.dev_last_strand(&mut self.world);
                self.cam = self.cam.renew(self.world.player.pos, &self.t);
                self.go(Go::Root(Scene::Play));
            }
            DevStart::BelowGate => {
                self.dev.run = true;
                self.restart();
                self.this_run.down = 8;
                self.cross_to(8, false);
                self.run.dev_skip_to_gate(&mut self.world);
                self.cam = self.cam.renew(self.world.player.pos, &self.t);
                self.go(Go::Root(Scene::Play));
            }
            DevStart::BelowMemory(k) => {
                self.dev.run = true;
                self.restart();
                self.this_run.down = 8;
                self.cross_to(8, false);
                self.run.dev_stand_at_memory(&mut self.world, k);
                self.cam = self.cam.renew(self.world.player.pos, &self.t);
                self.go(Go::Root(Scene::Play));
            }
            DevStart::BelowGateLoose => {
                self.dev.run = true;
                self.restart();
                self.this_run.down = 8;
                // 다시 맺힌 문지기(표의 넷째 — 첫 마디)를 이 판에 이긴 셈.
                self.this_run.memories = 1 << 3;
                self.cross_to(8, false);
                self.run.dev_skip_to_gate(&mut self.world);
                self.cam = self.cam.renew(self.world.player.pos, &self.t);
                self.go(Go::Root(Scene::Play));
            }
            DevStart::Below => {
                self.dev.run = true;
                self.restart();
                // 이 판에 여덟 문지기를 이긴 셈 — 목마른 뿌리에서 내려가는 길부터.
                self.this_run.down = 8;
                self.cross_to(7, false);
                self.interlude = Some(super::interlude::Interlude::Passage(
                    crate::descent::Passage::new(
                        8,
                        false,
                        crate::stage::STAGES[7].depth_m,
                        crate::stage::STAGES[8].depth_m,
                    ),
                ));
                self.go(Go::Root(Scene::Play));
            }
            DevStart::Prologue => {
                self.dev.run = true;
                self.restart();
                // 서막 숲의 깨어난 빈터에서 — 깨어나는 장면부터(개발 판이라 기록에는 쓰지 않는다).
                self.enter_stage(crate::stage::PROLOGUE);
                self.interlude = Some(super::interlude::Interlude::Wake(Default::default()));
                lay_by_hearth(&self.run, &mut self.world);
                self.cam = self.cam.renew(self.world.player.pos, &self.t);
                self.go(Go::Root(Scene::Play));
            }
            DevStart::Residents => {
                self.dev.run = true;
                self.restart();
                self.this_run.down = 1;
                self.cross_to(1, false);
                if let Some(&(_, at)) = self.run.folk.list.first() {
                    self.world.player.pos = at + vec3(0.0, 0.0, 1.6);
                    self.world.player.prev = self.world.player.pos;
                    self.cam = self.cam.renew(self.world.player.pos, &self.t);
                }
                self.go(Go::Root(Scene::Play));
            }
            DevStart::Stones => {
                self.dev.run = true;
                self.restart();
                self.this_run.down = 1;
                self.cross_to(1, false);
                if let Some(&at) = self.run.stones.last() {
                    self.world.player.pos = at + vec3(0.0, 0.0, 1.4);
                    self.world.player.prev = self.world.player.pos;
                    self.cam = self.cam.renew(self.world.player.pos, &self.t);
                }
                self.go(Go::Root(Scene::Play));
            }
            DevStart::Chest
            | DevStart::WeaponChest(_)
            | DevStart::WallChest
            | DevStart::ShieldChest => {
                self.dev.run = true;
                self.restart();
                // 지역은 그 상자를 든 곳(`DevStart::chest` — 둘째 지역부터는 그 앞 문지기를 이긴 셈으로 건넌다).
                let Some((region, loot)) = e.chest() else {
                    return;
                };
                if region > 0 {
                    self.this_run.down = region;
                    self.cross_to(region, false);
                }
                let which = match loot {
                    Some(l) => self.run.def.chest_loot.iter().position(|x| *x == l),
                    None => Some(0),
                };
                if let Some(&at) = which.and_then(|i| self.run.chest.at.get(i)) {
                    // 서쪽 곁부터 — 벽 · 다른 높이면 동 · 남 · 북(0274 ⑦: 작업대 구석의 상자는 서쪽이 벽이다).
                    let g = self.run.level.ground();
                    let floor = |p: Vec3| {
                        g.cell_of(p).is_some_and(|(x, z)| {
                            !matches!(g.at(x, z), crate::ground::Cell::Solid)
                                && (g.height(p) - g.height(at)).abs() < 0.1
                        })
                    };
                    let side = [
                        vec3(-1.2, 0.0, 0.0),
                        vec3(1.2, 0.0, 0.0),
                        vec3(0.0, 0.0, 1.2),
                        vec3(0.0, 0.0, -1.2),
                    ]
                    .into_iter()
                    .find(|d| floor(at + *d))
                    .unwrap_or(vec3(-1.2, 0.0, 0.0));
                    self.world.player.pos = at + side;
                    self.world.player.prev = self.world.player.pos;
                    self.cam = self.cam.renew(self.world.player.pos, &self.t);
                }
                self.go(Go::Root(Scene::Play));
            }
            DevStart::Scenario(sc) => {
                self.dev.sc = sc;
                self.world = scenario::build(sc);
                self.fx.clear();
                self.arm_sandbox();
                self.cam = self.cam.renew(self.world.player.pos, &self.t);
                self.go(Go::Root(Scene::Sandbox));
                // 놀이터가 선 뒤에: 판(`App::board`)이 놀이터인지를 보고 처음의 둘을 배운 것으로 친다(0166).
                self.apply_board();
            }
            DevStart::Lab => self.go(Go::Open(Scene::Lab)),
            DevStart::Credits => self.go(Go::Root(Scene::Credits {
                then: flow::AfterCredits::Ending,
            })),
            DevStart::Skills => self.show(Go::Open(Scene::Skills {
                host: flow::Host::Dev,
            })),
            // 기술 판(0158): 메모리의 덮어쓰기만 바꾼다 — 기록(`progress`)과 슬롯은 건드리지 않는다. 창은 그대로(설명 줄이 상태를 보인다).
            DevStart::SkillsMax | DevStart::SkillsFlip => {
                self.dev.board = dev_board_step(self.dev.board, e);
                self.apply_board();
                self.snd(crate::sfx::Id::Buy);
            }
            DevStart::PerfLine => {
                self.dev_overlay = !self.dev_overlay;
                self.snd(crate::sfx::Id::Buy);
            }
            // 든 무기를 표의 다음 것으로(0223 V3 → 0288 — 차례는 `arm_steps`, 무기만) — 이 창에서 시작하는 아레나와 "스킬 장착"이 그
            // 무기로 선다. 방패는 새 무기가 들 수 있으면 그대로(`shield_after_arm`). 기록은 그대로.
            DevStart::Arm => {
                let cycle = arm_steps();
                let at = cycle.iter().position(|w| *w == self.weapon).unwrap_or(0);
                let w = cycle[(at + 1) % cycle.len()];
                let keep = shield_after_arm(self.progress.shield.is_some(), w);
                self.dev_arm(w, keep);
                self.snd(crate::sfx::Id::Buy);
            }
            // 방패를 지금 주무기에 들거나 내린다(0288). 못 드는 무기면 거절 소리 — 설명 줄이 까닭을 말한다.
            DevStart::ArmShield => match shield_toggle(self.progress.shield.is_some(), self.weapon)
            {
                Some(on) => {
                    self.dev_pick(OffPick::Shield(on));
                    self.snd(crate::sfx::Id::Buy);
                }
                None => self.snd(crate::sfx::Id::Deny),
            },
            // 놀이터의 보조무기를 표의 다음 것으로(없음 → `sub_ids()`의 차례 → 없음 — 맨손은 메지 않는다).
            // 아레나에서 든 무기와 같아도 멘다(0290 — 같은 무기 둘, `arm_sandbox`). 기록은 그대로.
            DevStart::ArmSub => {
                let ids = sub_ids();
                let next = match self.dev.sub {
                    None => ids.first().copied(),
                    Some(w) => ids
                        .iter()
                        .position(|i| *i == w)
                        .and_then(|at| ids.get(at + 1).copied()),
                };
                self.dev_pick(OffPick::Sub(next));
                self.snd(crate::sfx::Id::Buy);
            }
            // 놀이터의 보조무기 슬롯을 비운다 · 되돌린다(0276). 기록은 그대로.
            DevStart::ArmBare => {
                self.dev_pick(OffPick::Bare(!self.dev.bare));
                self.snd(crate::sfx::Id::Buy);
            }
            DevStart::Motion(w) => self.go(Go::Open(Scene::Motions {
                weapon: w,
                speed: 0,
                spin: 0,
                t_ms: 0,
            })),
        }
    }

    /// 재기용 바로 시작(0258 — PC 개발판): 환경 변수 `KNELL_BOOT`가 개발 명령의 이름(`Garden`·`Scenario(Stress80)` … — 쉼표로
    /// 여럿, `DevCmd`)이면 타이틀을 거치지 않고 차례로 한다. 구간 시간 재기(`prof`)를 같은 장면에서 되풀이하려고. 웹의 짝은
    /// `window.knellDev`(`App::frame`이 프레임마다 꺼낸다, 0278 R13).
    #[cfg(all(feature = "dev", not(target_arch = "wasm32")))]
    pub fn dev_boot(&mut self) {
        // 연구소 값 덮어쓰기(`KNELL_LAB=render.cull=0,render.ssaa=0`) — 이름은 연구소 줄의 머리(빈칸 앞)로 찾는다.
        for kv in std::env::var("KNELL_LAB").unwrap_or_default().split(',') {
            if !kv.is_empty() && !self.lab_set(kv) {
                eprintln!("KNELL_LAB: 모르는 값 {kv}");
            }
        }
        let Ok(want) = std::env::var("KNELL_BOOT") else {
            return;
        };
        for name in want.split(',') {
            self.dev_command(name);
        }
    }

    /// `At x z 방위 q|f`: 방랑자를 그 자리에 세우고 그 시점으로 본다. 수가 모자라면 콘솔에 말하고 아무것도 하지 않는다.
    #[cfg(feature = "dev")]
    fn dev_at(&mut self, rest: &str) {
        let mut it = rest.split_whitespace();
        let mut num = || it.next().and_then(|v| v.parse::<f32>().ok());
        let (Some(x), Some(z), Some(yaw)) = (num(), num(), num()) else {
            macroquad::logging::error!("knellDev: At x z 방위 q|f — {}", rest);
            return;
        };
        let free = it.next() == Some("f");
        let p = vec3(x, 0.0, z);
        let y = self.world.ground.as_ref().map_or(0.0, |g| g.height(p));
        let pl = &mut self.world.player;
        pl.pos = vec3(x, y, z);
        pl.prev = pl.pos;
        pl.facing = yaw.to_radians();
        let at = pl.pos;
        self.interlude = None;
        if (self.cam.mode == crate::camera::Mode::Free) != free {
            self.cam.toggle_view(at);
        }
        self.cam = self.cam.renew_facing(at, yaw.to_radians(), &self.t);
    }

    /// 연구소 값 하나를 `이름=값`으로 덮어쓴다(이름은 연구소 줄의 머리 — 빈칸 앞). 모르는 이름 · 수가 아니면 거짓.
    #[cfg(feature = "dev")]
    fn lab_set(&mut self, kv: &str) -> bool {
        let Some((name, v)) = kv.split_once('=') else {
            return false;
        };
        let at = crate::tuning::SPECS
            .iter()
            .position(|sp| sp.name.split(' ').next() == Some(name));
        match (at, v.parse::<f32>()) {
            (Some(i), Ok(v)) => {
                self.t.set(i, v);
                true
            }
            _ => false,
        }
    }

    /// 이름 있는 개발 명령 하나(0278 R13 — `DevCmd`). 모르는 이름은 콘솔 에러 한 줄(웹 스크립트가 실패로 본다).
    #[cfg(feature = "dev")]
    pub(super) fn dev_command(&mut self, name: &str) {
        // 연구소 값 덮어쓰기(0320 — `Lab(render.glow_light=0)`): 헤드리스 스크립트가 같은 장면을 켜고 끈 채 찍는다. PC의 짝은 `KNELL_LAB`.
        if let Some(kv) = name.strip_prefix("Lab(").and_then(|r| r.strip_suffix(')')) {
            if !self.lab_set(kv) {
                macroquad::logging::error!("knellDev: 모르는 연구소 값 {}", kv);
            }
            return;
        }
        // 덫(0330 — `trap.rs`): `Hold(1)` 월드를 세운다 · `Hold(0)` 푼다 · `Trap(Hit)` 그 사건이 나면 세운다 · `Trap()` 덫을 걷는다.
        if let Some(v) = name.strip_prefix("Hold(").and_then(|r| r.strip_suffix(')')) {
            self.dev.trap.held = v == "1";
            return;
        }
        if let Some(ev) = name.strip_prefix("Trap(").and_then(|r| r.strip_suffix(')')) {
            if !self.dev.trap.set(ev) {
                macroquad::logging::error!("knellDev: 모르는 사건 {}", ev);
            }
            return;
        }
        // 알림 글 하나를 오래 띄운다(`Toast` — 0392 12절 5): 알림이 떠 있는 채로 장면을 바꿔, 그 장면 위에 남는지 스크립트가 센다
        // (`window.knellNotices`, `tools/test/touch.js`의 크레딧 구간).
        if name == "Toast" {
            self.say(dv::TOAST_PROBE.0.to_string(), 30.0);
            return;
        }
        // 글자 넘침 검사(F4)를 켠다(`Check` — 0397): 키를 누르면 장치가 키보드로 바뀌어 휴대폰 화면을 볼 수 없다.
        if name == "Check" {
            if !crate::ui::check::on() {
                crate::ui::check::toggle();
            }
            return;
        }
        // 자리와 시점을 이름으로(`At x z 방위 q|f` — 0398): 고치기 앞뒤를 같은 자리 · 같은 구도로 견준다. 자리는 월드 m, 방위는 도
        // (0 = 남쪽(+z)을 본다, 180 = 북쪽), q = 쿼터뷰 · f = 자유 숄더뷰.
        if let Some(rest) = name.strip_prefix("At ") {
            self.dev_at(rest);
            return;
        }
        // 가운데 위의 글을 한꺼번에 몰아 넣는다(`Crowd` — 0397): 시작 이야기 · 구역 카드 · 글 판 · 알림 둘. 한 번에 하나씩 차례로 서야 한다.
        if name == "Crowd" {
            // 저마다 짧게 — 헤드리스의 느린 화면에서 다 지나갈 때까지 기다린다.
            let secs = 1.5;
            self.run.intro = secs;
            self.run.card = Some((self.run.def.boss_wakes, secs));
            self.stone_card = (!self.run.def.stones.is_empty()).then_some((0, secs));
            self.say(s().toast_find_shard, secs);
            self.say(s().toast_memory, secs);
            return;
        }
        let Some(c) = DevCmd::parse(name) else {
            macroquad::logging::error!("knellDev: 모르는 명령 {}", name);
            return;
        };
        match c {
            DevCmd::Start(e) => self.dev_start(e),
            DevCmd::Arm(w, s) => self.dev_arm(w, s),
            DevCmd::Sub(w) => self.dev_pick(OffPick::Sub(w)),
            DevCmd::Show(e) => {
                let Some(tab) = DEV_CATS
                    .iter()
                    .position(|c| dev_list().iter().any(|(k, d)| k == c && *d == e))
                else {
                    return;
                };
                let row = dev_items(tab).iter().position(|d| *d == e).unwrap_or(0);
                if matches!(self.scene(), Scene::Dev { .. }) {
                    self.go(Go::Back);
                }
                self.go(Go::Open(Scene::Dev { tab: tab as u8 }));
                self.menu.cursor = row;
            }
        }
    }

    /// 든 무기를 정한다(개발 창 — 기록은 그대로): 방패는 "검과 방패"의 칸에서만.
    fn dev_arm(&mut self, w: crate::weapons::Id, shield: bool) {
        self.weapon = w;
        self.dev_pick(OffPick::Shield(shield));
    }

    /// 놀이터의 보조 슬롯에 지금 선 것.
    fn dev_off(&self) -> OffSlot {
        OffSlot {
            shield: self.progress.shield.is_some(),
            sub: self.dev.sub,
            bare: self.dev.bare,
        }
    }

    /// 보조 슬롯에 하나를 고른다 — 나머지는 `OffSlot::pick`의 규칙대로 내린다(슬롯은 하나).
    fn dev_pick(&mut self, p: OffPick) {
        let off = self.dev_off().pick(p);
        self.progress.shield = off.shield.then_some(crate::shield::Id::Pilgrim);
        self.dev.sub = off.sub;
        self.dev.bare = off.bare;
        // 모션 보기의 인형이 바로 읽게(0288 — 판이 서기 전엔 `arm_world`를 지나지 않는다).
        self.renderer.shield = self.progress.shield;
    }

    /// 줄 이름 — 모션 보기 줄은 무기 이름을 채운다.
    fn dev_name(&self, e: DevStart) -> String {
        match e {
            DevStart::Motion(w) => fill(
                e.name(),
                &[weapon_name(
                    crate::weapons::IDS[w as usize % crate::weapons::IDS.len()],
                )],
            ),
            DevStart::WeaponChest(w) => fill(e.name(), &[tr(w.def().place), weapon_name(w)]),
            _ => e.name().to_string(),
        }
    }

    /// 고른 줄의 설명 — 기술 판 줄은 지금 상태를 채운다.
    fn dev_note(&self, e: DevStart) -> String {
        match e {
            DevStart::SkillsMax | DevStart::SkillsFlip => {
                let state = match self.dev.board {
                    None => dv::BOARD_SLOT,
                    Some(b) if b.pick[0] == crate::skills::Pick::A => dv::BOARD_MAX_A,
                    Some(_) => dv::BOARD_MAX_B,
                };
                fill(&e.note(), &[t(state)])
            }
            DevStart::Arm => fill(
                &e.note(),
                &[
                    weapon_name(self.weapon),
                    &arm_names(arm_steps().into_iter().map(Some)),
                ],
            ),
            DevStart::ArmSub => fill(
                &e.note(),
                &[
                    self.dev.sub.map_or(s().slot_empty, weapon_name),
                    &arm_names(std::iter::once(None).chain(sub_ids().into_iter().map(Some))),
                ],
            ),
            DevStart::ArmShield => {
                let state = if !shield_fits(self.weapon) {
                    fill(t(dv::ARM_SHIELD_NO), &[weapon_name(self.weapon)])
                } else if self.progress.shield.is_some() {
                    t(dv::ARM_SHIELD_ON).to_string()
                } else {
                    t(dv::ARM_SHIELD_OFF).to_string()
                };
                fill(&e.note(), &[&state])
            }
            DevStart::ArmBare => fill(
                &e.note(),
                &[t(if self.dev.bare {
                    dv::ARM_BARE_ON
                } else {
                    dv::ARM_BARE_OFF
                })],
            ),
            _ => e.note(),
        }
    }

    /// 개발 창 그림(nail `draw_dev`): 창 틀 · 묶음 탭 줄 · 왼쪽 줄 목록 · 오른쪽 이름·설명 · 아래 안내.
    pub(super) fn draw_dev_screen(&mut self, f: &Frame, tab: usize) {
        let tab = tab.min(DEV_CATS.len() - 1);
        self.ui.dim(0.45);
        let u = self.ui.u(1.0);
        let px = self.ui.px(1.0);
        let panel = self.panel_rect(f, 440.0, 226.0);
        let top = self.ui.panel(panel, Some(t(dv::DEV_TITLE)));
        let x = self.ui.close(panel);
        self.menu.hits.push((x, Hit::Close));
        let (lx, rx_end) = (panel.x + u * 10.0, panel.x + panel.w - u * 10.0);
        // 묶음 탭: 고른 탭은 밝은 단추 — 다 들면 꽉 채우고, 넘치면 가로로 굴린다(0257, `ui::button_strip`).
        let tab_h = px * 1.6;
        let names: Vec<&str> = DEV_CATS.iter().map(|c| c.name()).collect();
        let rects = self.ui.button_strip(
            &mut self.tab.small_strip,
            &names,
            tab,
            lx,
            rx_end,
            top,
            tab_h,
        );
        for (i, r) in rects.into_iter().enumerate() {
            self.menu.hits.push((r, Hit::Cell(1, i)));
        }
        let tabs_end = top + tab_h;
        // 왼쪽 줄 목록 · 오른쪽 이름·설명(세로 선으로 가름).
        let body = tabs_end + u * 8.0;
        let hint_y = panel.y + panel.h - u * 8.0 - px;
        let split = panel.x + panel.w * 0.45;
        draw_line(split, body, split, hint_y - u * 4.0, u.max(1.0), ui::BORDER);
        let items = dev_items(tab);
        let names: Vec<String> = items.iter().map(|e| self.dev_name(*e)).collect();
        let rows: Vec<ui::Row> = names
            .iter()
            .map(String::as_str)
            .map(ui::Row::plain)
            .collect();
        let area = Rect::new(
            lx - u * 4.0,
            body,
            split - lx - u * 4.0,
            hint_y - u * 6.0 - body,
        );
        let cursor = self.menu.cursor.min(items.len().saturating_sub(1));
        let hits = self.ui.list(&rows, cursor, &mut self.menu.view, area);
        self.push_hits(&hits);
        if let Some(e) = items.get(cursor) {
            let dx = split + u * 10.0;
            let w = rx_end - dx;
            let name = self.ui.fit(&self.dev_name(*e), w, 1.0);
            self.ui.text(&name, dx, body, 1.0, AMBER);
            let line_h = px * 1.3;
            let fit = ((hint_y - u * 6.0 - body - px * 1.6) / line_h)
                .floor()
                .max(1.0) as usize;
            for (k, l) in ui::wrap(&self.ui, &self.dev_note(*e), w, 0.9)
                .iter()
                .take(fit)
                .enumerate()
            {
                self.ui
                    .text(l, dx, body + px * 1.6 + line_h * k as f32, 0.9, DIM);
            }
        }
        let hint = self.ui.fit(t(dv::DEV_HINT), panel.w - u * 20.0, 0.85);
        self.ui.text(&hint, lx, hint_y, 0.85, DIM);
        self.push_outside(panel);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 0395: 소품 앞에 서는 줄은 바닥 위에, 그 소품이 보이는 거리에 세운다 — 수레 줄은 문지기를 깨우지 않는다.
    #[test]
    fn the_cart_row_stands_beside_a_cart_and_wakes_no_warden() {
        let (run, w) = crate::stage::StageRun::start(crate::stage::STAGES[Thing::Cart.stage()]);
        let at = Thing::Cart.stand(&w, &run).expect("a place to stand");
        assert!(run.level.on_floor(at));
        let near = |c: &crate::world::cart::Cart| (c.pos() - at).length() < 4.0;
        assert!(w.carts.iter().any(|c| near(c) && !c.boss));
        assert!(!w.carts.iter().any(|c| near(c) && c.boss));
    }

    /// 0075·0083: 시나리오는 모두 개발 창의 줄에 꼭 한 번, 묶음은 비지 않는다.
    #[test]
    fn every_scenario_sits_once_and_no_group_is_empty() {
        for e in scenario::LIST.iter() {
            let n = dev_list()
                .iter()
                .filter(|(_, d)| *d == DevStart::Scenario(e.scenario))
                .count();
            assert_eq!(n, 1, "{}", e.name);
        }
        for (i, c) in DEV_CATS.iter().enumerate() {
            assert!(!dev_items(i).is_empty(), "{c:?} is empty");
        }
        // 줄의 자리는 자유다 — 시험 스크립트는 줄을 세지 않고 이름으로 찾는다(0278 R13 — `every_dev_command_name_round_trips`).
        // 모션: 무기마다 한 줄(무기 표의 차례).
        assert_eq!(
            dev_items(1),
            (0..crate::weapons::IDS.len() as u8)
                .map(DevStart::Motion)
                .collect::<Vec<_>>()
        );
    }

    /// 0278 R13: 이름 있는 개발 명령은 모두 이름 → 명령 → 이름으로 돌아오고 이름이 겹치지 않는다 — 줄·무기의 이름을 바꾸면
    /// 헤드리스 스크립트가 아니라 이 시험이 먼저 깨진다. 스크립트가 부르는 이름은 여기 박아 둔다(`tools/test/*.js`).
    #[test]
    fn every_dev_command_name_round_trips() {
        let all = DevCmd::all();
        let mut seen = std::collections::HashSet::new();
        for c in &all {
            let n = c.name();
            assert_eq!(DevCmd::parse(&n), Some(*c), "{n}");
            assert!(seen.insert(n.clone()), "duplicate name {n}");
        }
        for (_, e) in dev_list() {
            assert_eq!(DevCmd::parse(&format!("{e:?}")), Some(DevCmd::Start(e)));
        }
        assert_eq!(DevCmd::parse("NoSuchRow"), None);
        // 시험 스크립트가 쓰는 이름(tools/test/*.js — 하나라도 바뀌면 그 스크립트를 같이 고친다).
        for n in [
            "Gate",
            "Entrance",
            "Lab",
            "Credits",
            "Skills",
            "SkillsMax",
            "Scenario(Skills)",
            "Scenario(Boss)",
            "Scenario(Duel)",
            "Scenario(Elites)",
            "Scenario(Horde)",
            "Scenario(Line)",
            "Scenario(Stress40)",
            "Scenario(Stress80)",
            "Motion(0)",
            "Dev(Arm)",
            "Dev(ArmSub)",
            "Dev(ArmBare)",
            "ArmBare",
            "Arm(Fists)",
            "Arm(Bow)",
            "Arm(Sword)",
            "Arm(Hammer)",
            "Arm(Staff)",
            "Arm(Crossbow)",
            "Arm(Sword+Shield)",
            "Arm(Spear)",
            "Arm(Daggers)",
            "Arm(Greatsword)",
            "Arm(Scythe)",
            "Arm(Wand)",
            "ArmSub(None)",
            "ArmSub(Hammer)",
            "ArmSub(Bow)",
        ] {
            assert!(DevCmd::parse(n).is_some(), "{n}");
        }
    }

    /// 놀이터의 보조 슬롯은 하나다(사장 2026-11-27 "방패가 없는데..?" — 보조무기를 멘 채 "+ 방패"를 고르면 아레나에서 방패가
    /// 말없이 내려갔다): 방패를 고르면 멘 무기와 비우기가 내려가고, 무기를 메거나 비우기를 켜면 방패가 내려간다. 비우기를 꺼도
    /// 멘 무기는 되돌아온다. 슬롯이 차 있으면 "주무기 바꾸기"는 "+ 방패" 칸을 건너뛴다.
    #[test]
    fn the_dev_off_hand_slot_holds_one_thing_and_the_last_pick_stands() {
        use crate::weapons::Id as W;
        let empty = OffSlot {
            shield: false,
            sub: None,
            bare: false,
        };
        let with_sub = empty.pick(OffPick::Sub(Some(W::Hammer)));
        let shielded = with_sub.pick(OffPick::Shield(true));
        assert_eq!(
            shielded,
            OffSlot {
                shield: true,
                sub: None,
                bare: false
            },
            "picking the shield drops the slung weapon"
        );
        assert!(!shielded.pick(OffPick::Sub(Some(W::Bow))).shield);
        let bare = shielded.pick(OffPick::Bare(true));
        assert!(!bare.shield && bare.bare);
        let shield_over_bare = empty.pick(OffPick::Bare(true)).pick(OffPick::Shield(true));
        assert!(shield_over_bare.sub.is_none() && !shield_over_bare.bare);
        // 비우기는 멘 무기를 기억한다.
        let back = with_sub
            .pick(OffPick::Bare(true))
            .pick(OffPick::Bare(false));
        assert_eq!(back, with_sub);
        // 방패 없는 칸으로 넘어가면 방패만 내린다.
        assert_eq!(with_sub.pick(OffPick::Shield(false)), with_sub);
    }

    /// 0288(사장 2026-11-29 "너무 복잡하잖아?"): "주무기 바꾸기"는 무기만 돈다(방패 칸이 없다) — 방패는 "방패 장착" 줄이 켜고 끈다.
    /// 방패를 못 드는 무기(두 손 — 0290부터 맨손은 든다)면 그 줄은 거절하고, 무기를 넘기면 방패는 새 무기가 들 수 있을 때만 남는다. 이름 있는 명령
    /// `Arm(<무기>+Shield)`는 그대로 선다(헤드리스 스크립트).
    #[test]
    fn the_main_weapon_cycle_holds_weapons_only_and_the_shield_row_toggles_it() {
        use crate::weapons::Id as W;
        assert_eq!(arm_steps(), crate::weapons::IDS.to_vec());
        assert_eq!(shield_toggle(false, W::Sword), Some(true));
        assert_eq!(shield_toggle(true, W::Sword), Some(false));
        for w in [W::Greatsword, W::Bow, W::Daggers] {
            assert_eq!(shield_toggle(false, w), None, "{w:?} cannot take a shield");
            assert!(!shield_after_arm(true, w), "{w:?} drops the shield");
        }
        assert!(shield_after_arm(true, W::Sword));
        assert!(!shield_after_arm(false, W::Sword));
        for w in crate::weapons::IDS {
            assert_eq!(
                DevCmd::parse(&format!("Arm({w:?}+Shield)")).is_some(),
                shield_fits(w),
                "{w:?}"
            );
        }
        assert_eq!(
            DevCmd::parse("ArmShield"),
            Some(DevCmd::Start(DevStart::ArmShield))
        );
    }

    /// 0278 R19: 무기가 나오는 상자의 줄은 스테이지 표에서 선다 — 상자에 든 무기마다 한 줄, 지역은 그 무기를 든 곳(옛 줄
    /// 일곱의 지역 그대로: 창 · 쌍단검 둘째 · 대검 · 낫 셋째 · 완드 · 쇠뇌 · 지팡이 넷째 — 망치 · 활의 상자도 이제 선다).
    #[test]
    fn weapon_chest_rows_come_from_the_stage_tables() {
        use crate::stage::Loot;
        use crate::weapons::Id as W;
        let rows: Vec<W> = dev_items(DEV_CATS.iter().position(|c| *c == DevCat::Stage).unwrap())
            .into_iter()
            .filter_map(|e| match e {
                DevStart::WeaponChest(w) => Some(w),
                _ => None,
            })
            .collect();
        for (w, region) in [
            (W::Spear, 1),
            (W::Daggers, 1),
            (W::Greatsword, 2),
            (W::Scythe, 2),
            (W::Wand, 3),
            (W::Crossbow, 3),
            (W::Staff, 3),
        ] {
            assert!(rows.contains(&w), "{w:?}");
            assert_eq!(
                DevStart::WeaponChest(w).chest(),
                Some((region, Some(Loot::Weapon(w)))),
                "{w:?}"
            );
        }
        for w in &rows {
            let (region, _) = DevStart::WeaponChest(*w).chest().expect("a chest");
            assert!(crate::stage::STAGES[region]
                .chest_loot
                .contains(&Loot::Weapon(*w)));
        }
        assert!(!rows.contains(&W::Sword) && !rows.contains(&W::Fists));
        assert_eq!(
            DevCmd::parse("WeaponChest(Wand)"),
            Some(DevCmd::Start(DevStart::WeaponChest(W::Wand)))
        );
    }

    /// 0158: 개발 창의 "다 올리기"는 켬/끔, "고르기 바꾸기"는 끝 단 판의 고르기를 모두 뒤집는다(꺼져 있으면 ㄴ으로 켠다).
    /// 다른 줄은 판을 건드리지 않는다.
    #[test]
    fn the_dev_board_rows_toggle_max_ranks_and_flip_every_pick() {
        use crate::skills::{Board, Pick, MAX_RANK, ULT_MAX_RANK};
        let on = dev_board_step(None, DevStart::SkillsMax).expect("on");
        assert!(
            on.rank.iter().all(|&r| r == MAX_RANK) && on.ult == [ULT_MAX_RANK; crate::skills::NU]
        );
        assert!(on.pick.iter().all(|&p| p == Pick::A));
        assert_eq!(dev_board_step(Some(on), DevStart::SkillsMax), None, "off");
        let b = dev_board_step(Some(on), DevStart::SkillsFlip).expect("stays on");
        assert!(b.pick.iter().all(|&p| p == Pick::B));
        assert_eq!(dev_board_step(Some(b), DevStart::SkillsFlip), Some(on));
        assert_eq!(
            dev_board_step(None, DevStart::SkillsFlip),
            Some(Board::maxed(Pick::B))
        );
        assert_eq!(dev_board_step(Some(on), DevStart::Lab), Some(on));
    }
}
