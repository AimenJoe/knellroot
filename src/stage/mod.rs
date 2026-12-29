//! 스테이지(0019): 지도(글자 격자) → 레벨(벽·소품·불빛·스폰·문) + 진행 대본(구역·물결·문·보스·핵). 새 스테이지 = 파일 하나
//! (`StageDef` 한 개). 진행은 월드 밖에서 월드를 지켜보며 적을 세우고 문을 여닫는다 — 월드는 스테이지를 모른다(경계 그대로).
//! 앱은 `StageRun::tick`의 결과(`StageOut`)로 장면만 바꾼다(흐름은 `app::flow`의 순수 함수).
pub mod below;
pub mod channels;
pub mod forest;
pub mod garden;
pub mod inner;
mod interaction;
pub mod lamps;
mod level;
mod memory;
pub mod resonance;
pub mod sanctuary;
pub mod seat;
pub mod thirst;
pub mod village;
pub mod workings;

pub use memory::{Memory, Remembered, MEMORY_GLYPH};

use crate::det::Det;
use macroquad::prelude::*;

use crate::ground::{Cell, Ground};
use crate::i18n::Tr;
use crate::species::Kind;
use crate::world::{Aabb, EState, PState, World};

/// 지도 한 칸(m).
pub const CELL: f32 = 2.0;
/// 떼 마당(0244)이 비키는 거리(m): 깨어난 자리 · 쉼터 · 주민(적의 끈 밖) · 문지기 · 길목(장치·문·오르내림·상자·새긴 돌).
const HORDE_AWAY_START: f32 = 18.0;
const HORDE_AWAY_REST: f32 = 14.0;
const HORDE_AWAY_RESIDENT: f32 = 26.0;
const HORDE_AWAY_BOSS: f32 = 20.0;
const HORDE_AWAY_SPOT: f32 = 8.0;
/// 떼 마당이 실 구덩이 칸의 가운데에서 비키는 거리(m): 칸의 귀퉁이(반 칸 × √2)에 몸 하나를 더한 것 — 구덩이 곁 칸의 가운데도 비킨다.
const HORDE_AWAY_PIT: f32 = CELL * 0.5 * std::f32::consts::SQRT_2 + 1.0;
/// 떼 마당의 반지름(칸) — 그 안의 평평한 바닥에 칸마다 넷까지 선다.
const HORDE_RADIUS: i32 = 4;
/// 지역마다 떼 마당의 수(0310 — 사장 2026-12-05 "무리가 더 여럿 모여있으면 좋겠음")와 마당 가운데끼리 떨어진 거리(m — 한 무리가
/// 깨어도 이웃 무리까지 번지지 않게: 동료 깨우기 `ALERT_RADIUS` 4.5 m · 쫓는 끈보다 멀리). 넓은 바닥이 모자라면 그만큼 적게 선다.
pub const HORDE_YARDS: usize = 3;
/// 무더기의 그림 조각 수(마당마다).
const HOARD_MOTES: usize = 24;
const HORDE_APART: f32 = 24.0;

/// 떼 마당 하나(0244 → 0310): 가운데에 잔불 무더기가 고여 있고 무리가 그 둘레에 안쪽을 보고 모여 선다 — 무리가 다 쓰러지면
/// 무더기가 터져 잔불(`HORDE_HOARD_EMBERS`)이 쏟아지고 앱이 아이템을 굴린다(`HORDE_HOARD_ITEM`). 무더기는 판에 한 번(쉬면 무리는
/// 다시 서지만 무더기는 비어 있다 — 다음 판에 다시 고인다, 앱이 `RunAt::hoards`로 기억한다).
#[derive(Clone, Debug, PartialEq)]
pub struct Yard {
    /// 무더기의 자리(마당의 가장 넓은 칸).
    pub center: Vec3,
    /// `StageRun::horde_at`에서 이 마당의 몫.
    pub spots: std::ops::Range<usize>,
    /// 이번에 세운 무리(월드의 적 번호 — `populate`가 채운다).
    ids: Vec<usize>,
    /// 이 판에 무더기를 이미 거두었다.
    pub taken: bool,
}
/// 벽 높이(m, 굽기에서 칸마다 조금씩 다르게 깎는다).
pub const WALL_H: f32 = 3.0;

/// 소품 종류 — 모델 이름(`assets/models/<이름>.glb`)과 부딪힘 상자.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PropKind {
    Pillar,
    Root,
    Brazier,
    /// 쉬는 곳의 화톳불(0267 — 지도 `R`): 땅에 놓인 낮고 넓은 모닥불. 조명 화로(`Brazier`, 지도 `b`)와 갈린다.
    Hearth,
    Rubble,
    WallPiece,
    Bell,
    /// 무너진 아치(0265 — 서막 숲 끝·성소 남쪽 벽의 출입구, `ARCH_GLYPH`): 가운데는 지나가고 설주 둘만 막는다(`Level::obstacles`).
    Arch,
    /// 서막 숲 깨어난 빈터 곁의 작은 흙더미(0315 K2 — 지도 `MOUND_GLYPH`, 지나간다): 두더지의 둔덕일 뿐.
    Mound,
    /// 떠난 마을 거주지의 집 문(0315 K3 — 지도 `DOOR_GLYPH`): 북쪽 벽에 붙은 널문, 곁에 빈 방울 고리.
    Door,
    /// 한 집만 녹슨 방울이 남은 문(0315 K3 — 지도 `DOOR_BELL_GLYPH`).
    DoorBell,
}

impl PropKind {
    pub fn model(self) -> &'static str {
        match self {
            PropKind::Pillar => "pillar_broken",
            PropKind::Root => "root_clump",
            PropKind::Brazier => "brazier",
            PropKind::Hearth => "hearth",
            PropKind::Rubble => "rubble",
            PropKind::WallPiece => "wall_segment",
            PropKind::Bell => "bell",
            PropKind::Arch => "arch_ruin",
            PropKind::Mound => "dirt_mound",
            PropKind::Door => "burrow_door",
            PropKind::DoorBell => "burrow_door_bell",
        }
    }

    /// 부딪힘 상자 반폭(XZ, m) — 0이면 지나간다.
    pub fn half(self) -> Vec2 {
        match self {
            PropKind::Pillar => vec2(0.6, 0.6),
            PropKind::Root => vec2(0.5, 0.5),
            PropKind::Brazier => vec2(0.35, 0.35),
            PropKind::Hearth => vec2(0.75, 0.75),
            PropKind::Rubble => Vec2::ZERO,
            PropKind::WallPiece => vec2(1.0, 0.4),
            PropKind::Bell => vec2(0.8, 0.8),
            // 가운데는 길 — 설주 둘은 `Level::obstacles`가 따로.
            PropKind::Arch => Vec2::ZERO,
            // 흙더미는 밟고 지나가고, 문은 벽에 붙어 있어 벽이 막는다.
            PropKind::Mound | PropKind::Door | PropKind::DoorBell => Vec2::ZERO,
        }
    }

    pub fn height(self) -> f32 {
        match self {
            PropKind::Pillar => 3.0,
            PropKind::Root => 1.0,
            PropKind::Brazier => 1.0,
            PropKind::Hearth => 0.6,
            PropKind::Rubble => 0.6,
            PropKind::WallPiece => 3.0,
            PropKind::Bell => 2.0,
            PropKind::Arch => 5.1,
            PropKind::Mound => 0.3,
            PropKind::Door | PropKind::DoorBell => 1.55,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Prop {
    pub kind: PropKind,
    pub pos: Vec3,
    pub yaw: f32,
}

/// 불빛(화로) — 렌더가 정점에 더한다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Light {
    pub pos: Vec3,
    pub color: Color,
    pub radius: f32,
    /// 천장 틈 빛줄기(0119 → 0124): 둥글게 퍼지지 않고 위에서 내리꽂는 기둥 — `radius`는 기둥의 가로 반지름,
    /// 그 안의 것은 높이와 상관없이 위를 보는 면부터 밝다(서면 몸이 비친다).
    pub shaft: bool,
}

/// 지도에서 읽은 레벨(정적인 것).
pub struct Level {
    pub w: usize,
    pub h: usize,
    /// 칸: '#' 벽, '.' 바닥, ' ' 바깥.
    pub cells: Vec<u8>,
    pub walls: Vec<Aabb>,
    pub props: Vec<Prop>,
    pub lights: Vec<Light>,
    /// 표지 글자 → 그 칸들의 가운데.
    pub marks: Vec<(char, Vec3)>,
    pub player_start: Vec3,
    /// 꺼진 화로(0171 — 깨어난 자리의 것): 그 자리의 화로는 불꽃도 빛도 없이 굽는다. 거기서 처음 쉬면 불이 붙는다.
    pub cold: Option<Vec3>,
    /// 문(닫히면 막는 상자)과 그 가운데.
    pub gate: Option<(Aabb, Vec3)>,
    /// 높낮이(0035 그림 → 0043 걸을 수 있게): 칸마다 높이(m). 바닥 칸은 땅 높이, 바깥 칸은 바위 단(+)·꺼진 땅(-),
    /// 벽 칸은 벽 꼭대기. None = 기본(바닥 0·벽 무작위·바깥 허공).
    pub heights: Vec<Option<f32>>,
    /// 경사로 칸(0043): 이웃 높이를 이어 준다(`ground`).
    pub ramps: Vec<bool>,
}

/// 스테이지 정의(데이터).
pub struct StageDef {
    pub name: Tr,
    pub map: &'static str,
    /// 배경 높낮이 격자(0035, 그림만 — `Level::with_heights`). 없으면 평평.
    pub heights: Option<&'static str>,
    /// 구역: (이름, 이 행보다 위(작은 z)로 들어가면).
    pub zones: &'static [(Tr, usize)],
    /// 물결: (스폰 표지, 종류) 묶음 — 앞 물결이 이만큼 남으면 다음 물결.
    pub waves: &'static [&'static [(char, Kind)]],
    /// 보스 표지.
    pub boss: (char, Kind),
    /// 시작 이야기 두 줄.
    pub intro: (Tr, Tr),
    pub obj_waves: Tr,
    pub obj_gate: Tr,
    pub obj_core: Tr,
    pub boss_wakes: Tr,
    /// 상자(지도 `C`, 위에서부터 차례)마다 든 것(0064 M3 → 0117: 장신구 또는 무기 → 0274 ⑦: 숫돌(0308 조각) · 여벌도). 이미 가졌으면 잔불 `CHEST_EMBERS`.
    pub chest_loot: &'static [Loot],
    /// 문지기를 처음 이겼을 때 주는 장신구.
    pub boss_charm: Option<crate::charms::Id>,
    /// 새긴 돌(0129 C4, 지도 `N`, 위에서부터 차례)마다 새긴 글 — 곁에서 상호작용하면 화면 아래 글 판(평범한 삶의 흔적, lore 0116).
    pub stones: &'static [Tr],
    /// 실이 쥔 것(0392 7절 — 뿌리 아래만): 읽을 것(`stones`)의 **몸**. 비어 있으면 새긴 돌이고, 있으면 `stones`와 같은 차례 · 같은 수 —
    /// 글이 새겨진 돌이 아니라 가닥에 감긴 물건이라 읽지 않고 살핀다(`Near::Look`). 글 판 · 기록 · 여정의 셈은 `stones`의 것 그대로다.
    pub held: &'static [Held],
    /// 숨은 물건 기록 이름의 앞(0105): `<앞>.<종류>.<그 종류의 몇째>` — 스테이지가 늘어도 섞이지 않게.
    pub find_prefix: &'static str,
    /// 지도에 서 있는 적(0113): (지도 표지, 종류) — 제자리에서 제 일을 하다 알아차리면 쫓는다. 화로에서 쉬면 다시 선다.
    /// 물결(`waves`)은 시험·PoC·특별한 기믹 스테이지에만 — 보통 스테이지는 넓은 지역 + 밀집도(사장 2026-11-08).
    pub spawns: &'static [(char, Kind)],
    /// 떼 마당(0244 — 사장 설문 k13 "적들이 바글바글한 구간이 있어야 함" → 0310 "여럿"): 지역마다 넓은 마당 `HORDE_YARDS`곳에
    /// 약한 잡몹을 몰아 세운다(종은 차례로 돌린다, 마당마다의 수). 자리는 지도를 고치지 않고 `Level::horde_yards`가 고른다. 빈 표 = 없음.
    pub horde: (&'static [Kind], usize),
    /// 청소자 자리(0120 — 0116 ECO-10 "같은 종, 다른 역할"): 이 표지에 선 적은 보고도 덤비지 않고 먹는다(맞거나 동료가 깨면 싸운다).
    pub docile: &'static [char],
    /// 엘리트(0112 → 0113): (지도 표지, 종류, 성질, 겹친 둘째 성질) — 서 있는 적과 같은 꼴, 단 그 판에 한 번 쓰러뜨리면 쉬어도 다시
    /// 서지 않는다. 둘째 성질(0392 6절)은 뿌리 아래의 것만 — 앞 지역은 `None`. 기록 이름은 `<find_prefix>.elite.<이 표의 몇째>`(처음
    /// 쓰러뜨린 것만 덤).
    pub elites: &'static [(char, Kind, crate::enemy::Affix, Option<crate::enemy::Affix>)],
    /// 처음(문이 닫혀 있을 때)의 목표 글 — 서 있는 적 스테이지는 문을 여는 장치를 찾게.
    pub obj_explore: Tr,
    /// 장치를 당겼을 때의 카드(성소 "어딘가에서 문이 열렸다", 마을 "사다리가 내려왔다").
    pub card_lever: Tr,
    /// 지하 몇 m(0118, 연출 표 — 지역 사이 전환(0174)의 깊이 글·카드가 같이 쓴다). 차례대로 깊어진다(시험).
    pub depth_m: u32,
    /// 구역 등급(0112·0116, 1부터): 잡몹의 체력·자세·잔불(등급 3부터 피해 20 — 두 눈금). 깊을수록 높다(시험).
    pub tier: u8,
    /// 지역 환경(0118 T2): 원경·달빛·안개·떠다니는 것·식생 — `backdrop::SURFACE`·`UNDERGROUND`.
    pub env: &'static crate::backdrop::Env,
    /// 지역의 환경음(0296 — 고리 하나, `music::choose`가 튼다. 곡은 지역에 없다 — 사장 2026-12-01 "지역은 환경음만").
    pub ambience: crate::music::Track,
    /// 바닥의 발소리(0319 — 걷는 동안 발을 딛을 때마다, 앱이 낸다): 돌 · 흙 · 낙엽 · 이끼.
    pub steps: crate::sfx::Id,
    /// 문(`G`)이 지름길일 뿐인 지역(0208 — 작업층의 화물 승강대): 문지기 싸움터의 문이 아니라서 처음부터 문 앞 단계(문지기는 장치와
    /// 상관없이 깬다), 문은 장치를 당겨야만 열리고 연 뒤에는 닫히지 않는다(문지기가 깨도).
    pub shortcut: bool,
    /// 서막 지역(0262 — 숲): 표의 끝에 붙고 판의 차례(내려가는 `D`·오르는 `U`) 밖이다. 문지기·핵·문·화로·상자·숨은 물건이 없고,
    /// 끝의 표지(`EXIT_GLYPH`)를 밟으면 "성소에 들다"(`StageOut::Onward`), 쓰러지면 깨어난 자리에서 다시 선다. 종소리는 그 표지에서.
    pub prologue: bool,
    /// 머리 위의 것(0398 — `overhead::Over`): 숄더뷰에서 또렷하고 쿼터뷰에서 옅은 아치 · 줄기 · 고목. 칸 자리로 적는다.
    pub over: &'static [crate::overhead::Over],
    /// 필드 보스(0270 D): 길에서 벗어난 터(지도 `FIELD_GLYPH`)에 홀로 엎드려 기다린다 — 진행(문·핵)에는 필요 없다. 없는 지역은 `None`.
    pub field: Option<FieldBoss>,
    /// 기억의 자리(0392 5절 끝 · 9절 8 — 뿌리 아래만): 곁방(지도 `MEMORY_GLYPH`, 위에서부터 차례)마다 다시 맺힌 문지기 하나. 진행에는
    /// 필요 없다. 없는 지역은 빈 표.
    pub memories: &'static [Memory],
    /// 기억이 일어날 때의 카드(기억이 없는 지역은 쓰이지 않는다).
    pub memory_wakes: Tr,
}

/// 지역의 필드 보스(0270 D — "강해지기 위한·강함을 시험하는" 보스): 종 · 일어날 때의 카드 · 처음 쓰러뜨리면 떨구는 장신구.
/// 그 판에 한 번 쓰러뜨리면 쉬어도 다시 서지 않고, 다음 판에 다시 선다. 처음 쓰러뜨림은 기록 `fields`(지역의 `find_prefix`).
/// 새 지역의 필드 보스 = 이 한 줄 + 지도의 `Q`(생성기) + 종(`species`·`enemy`) + 장신구 + 도감·여정의 줄.
pub struct FieldBoss {
    pub kind: Kind,
    pub wakes: Tr,
    pub charm: Option<crate::charms::Id>,
    /// 엎드려 바라보는 쪽(rad — 0 = 남(+z), π = 북): 터의 들머리 쪽을 본다.
    pub face: f32,
}

/// 필드 보스의 자리(0270 D — 지도 글자). 지도마다 하나까지.
pub const FIELD_GLYPH: char = 'Q';

/// 판의 차례(0118, v0.5.0 T1): 성소 → 떠난 마을. 지도 `D`(내려가는 길, 핵을 거둔 뒤)로 다음, `U`(오르는 길)로 앞.
/// 서막 숲(0262)은 표의 **끝**에 붙는다 — 기록의 지역 번호(`run.stage`)·상자 번호(`지역 × 1000`)·바닥 아이템의 지역이 그대로다.
/// 판의 차례는 앞의 `REGIONS`개뿐(마지막 지역 = `STAGES[REGIONS - 1]`).
pub static STAGES: [&StageDef; 10] = [
    &sanctuary::DEF,
    &village::DEF,
    &garden::DEF,
    &workings::DEF,
    &resonance::DEF,
    &inner::DEF,
    &seat::DEF,
    &thirst::DEF,
    &below::DEF,
    &forest::DEF,
];
/// 판의 차례에 드는 지역 수(0262 — 서막 밖).
pub const REGIONS: usize = 9;
/// 서막 숲의 자리(`STAGES`의 끝, 0262). 지역이 늘면 새 지역은 숲 **앞에** 끼우고 이 값을 민다 — 숲은 기록에 지역 번호를 남기지
/// 않는다(쉼터·상자·숨은 물건이 없고, 바닥에 내려놓은 것도 적지 않는다 — `App::note_ground`).
pub const PROLOGUE: usize = 9;
/// 서막 숲 끝의 표지(0262 — 성소로 가는 길)와 밟는 거리(m — 길 폭을 다 덮게).
pub const EXIT_GLYPH: char = 'E';
/// 무너진 아치(0265): 지나가는 출입구 — 숲 끝과 성소 남쪽 벽. 아치는 X로 걸쳐 있고 길은 Z(남 ↔ 북)로 지난다.
pub const ARCH_GLYPH: char = 'n';
/// 작은 흙더미(0315 K2 — `PropKind::Mound`).
pub const MOUND_GLYPH: char = 'd';
/// 집 문(0315 K3): 이 칸의 **북쪽 칸이 벽**이어야 한다 — 문은 벽 앞면에 붙어 남쪽(화면 쪽)을 본다(시험).
pub const DOOR_GLYPH: char = 'k';
/// 녹슨 방울이 남은 집 문(0315 K3) — `DOOR_GLYPH`와 같은 자리 규칙.
pub const DOOR_BELL_GLYPH: char = 'v';
/// 문이 칸 가운데에서 북쪽 벽 앞면까지 물러나는 거리(m) — 칸 반보다 조금 덜 가서 땅 높이를 바닥 칸에서 읽는다.
pub const DOOR_SET_BACK: f32 = CELL * 0.5 - 0.06;
/// 쉬는 곳 화톳불의 빛 반지름(m — 조명 화로 7보다 넓게, 0267).
pub const HEARTH_LIGHT_R: f32 = 9.0;
/// 아치의 설주(`arch_ruin.glb` — 가운데에서 X로 이만큼, 반폭·높이).
pub const ARCH_JAMB_X: f32 = 2.35;
const ARCH_JAMB_HALF: Vec2 = vec2(0.5, 0.6);
const ARCH_JAMB_H: f32 = 2.6;
/// 문이 다 열리는 초(`gate_open`이 여기까지 오른다 — 렌더의 `GATE_TIME`과 같은 값).
pub const GATE_OPEN_TIME: f32 = 1.5;
pub const EXIT_REACH: f32 = 2.4;
/// 서막 숲 끝(0265): 표지 줄을 넘으면(북쪽으로) 이 반폭 안이면 밟은 것으로 — 아치 앞 마당 폭(7칸 = 14m)을 덮는다.
pub const EXIT_SPAN: f32 = 8.0;
/// 쓰러진 통나무(0262 — 서막 숲의 뛰어넘는 턱): 지도 `J` 둘이 한 짝(위에서부터 차례로) — 그 둘을 잇는 턱의 낮은 쪽에 통나무를 눕혀
/// 굽는다(`scenery`, 그림만 — 부딪힘·높이는 높이 격자의 턱 그대로).
pub const LOG_GLYPH: char = 'J';
/// 성소에 닿는 자리(0262 — 입구 폐허의 남쪽 가장자리, "성소에 들다"가 여기서 몇 걸음 걸어 들어온다).
pub const ARRIVE_GLYPH: char = 'A';
/// 내려가는 길·오르는 길 표지(0118)와 밟는 거리(m). 표지에서 이만큼 벗어난 뒤에야 다시 밟을 수 있다.
pub const DOWN_GLYPH: char = 'D';
pub const UP_GLYPH: char = 'U';
pub const PASSAGE_REACH: f32 = 1.2;
/// 천장 틈 빛줄기 표지(0118 T2)와 기둥의 가로 반지름(m — 바닥 웅덩이와 같게).
pub const SHAFT_GLYPH: char = 'S';
pub const SHAFT_R: f32 = 1.7;
/// 상자 기록 번호(0118): 지역마다 `지역 × 이것 + 상자 번호`(성소는 그대로 — 옛 기록이 이어진다).
pub const CHESTS_PER_STAGE: u32 = 1000;
const PASSAGE_ARM: f32 = 2.6;

/// 레일 표지(0208): 수레가 오가는 줄(나란한 두 칸이 한 짝).
pub const RAIL_GLYPH: char = '|';
/// 뿌리 구멍 표지(0381 — 성소의 기믹): 문지기의 뿌리 파동을 땅이 혼자 낸다(표지 하나에 구멍 하나).
pub const VENT_GLYPH: char = '*';
/// 깨진 종 조각 표지(0383 — 마을의 기믹): 매달린 종 조각이 종지기의 울림 고리를 한 겹 혼자 낸다(표지 하나에 조각 하나).
pub const BELL_GLYPH: char = '&';
/// 울림판 표지(0384 — 울림이 머무는 곳의 기믹): 제자리 원판이 쉬다 울려 그 위의 것을 띄운다(표지 하나에 판 하나).
pub const PLATE_GLYPH: char = '_';
/// 되울림 판 표지(0384 전): 울림판과 같되 예고의 소리가 늦게, 맞은편 벽에서 닿는다(보이는 예고는 그대로 — 길잡이는 진실).
pub const ECHO_PLATE_GLYPH: char = '+';
/// 줄 판 표지(0384 결 — 줄을 쥔 몸의 싸움터): 울림판과 같되 혼자 돌지 않는다 — 문지기가 줄을 당길 때만 뜬다(`Vent::pulled`).
pub const ROPE_PLATE_GLYPH: char = '-';
/// 당기는 뿌리(0386 — 뿌리의 안쪽의 기믹): 뿌리줄의 칸 `%`와 그 한쪽 끝의 마디 칸 `@`. 이어진 `%`·`@` 칸 한 묶음이 줄 하나다 —
/// 폭 두 칸(4 m) · 길이 6 ~ 14 칸의 곧은 띠로 놓고, 마디는 띠의 한쪽 끝 한 줄(폭 두 칸이면 `@@`)에 둔다. 끄는 쪽 = 띠의 긴 쪽을
/// 따라 꼬리에서 마디 쪽(`root_strips`). 생성기는 `root(…)`로 띠와 마디를 함께 놓는다.
pub const ROOT_GLYPH: char = '%';
pub const KNOT_GLYPH: char = '@';
/// 굴(0386 9절 5 — 뿌리 뜯는 굴벌레의 터): 바닥에 난 구멍 하나의 가운데(걷는 바닥 그대로 — 굴벌레만 들고 난다, `World::burrows`).
/// 터의 네모 안에 셋 넘게, 서로 몇 칸씩 떨어뜨려 둔다(어디서 나오나를 읽을 거리).
pub const BURROW_GLYPH: char = 'B';
/// 마른 뿌리 기둥(0390 7절 — 수액 찾는 사슴벌레의 터): 돌진하는 턱이 박히는 자리(`world/sap.rs`).
pub const SAP_GLYPH: char = '4';
/// 무너진 굴(0386 9절 5 — 굴벌레가 판 지름길): 이어진 칸들이 한 상자로 막혀 있다가, 굴벌레를 쓰러뜨린 적이 있으면(기록 `fields` —
/// 판을 넘어 남는다) 또는 이 판에 쓰러뜨리면 열린다(`StageRun::tunnel` — 문 `G`의 장치와 같은 꼴: 막는 상자를 넣었다 뺀다).
pub const TUNNEL_GLYPH: char = 'I';
/// 몸의 선행 자리(0386 8절 — 뿌리의 안쪽의 마디의 방 · 쥔 것의 자리): 걷는 바닥 그대로. 이 판에 처음 그 곁(`REACH_NEAR`)에 가만히
/// 서면 방랑자가 입력과 무관하게 한 번 손을 뻗는다(`StageRun::take_reach` → 앱의 몸짓 `reach`). 규칙은 없다 — 그림만.
pub const REACH_GLYPH: char = '^';
/// 몸의 반응 자리(0388 10.7 — 빈 자리의 문 앞): 걷는 바닥 그대로. 이 판에 처음 그 곁(`REACH_NEAR`)에 가만히 서면 방랑자가 입력과
/// 무관하게 한 번 고개를 들었다 숙인다(`StageRun::take_bow` → 앱의 몸짓 `bow_head` — 몸의 선행을 잇는 꼴, 같은 `reach_due`). 규칙은 없다.
pub const BOW_GLYPH: char = '/';
/// 손을 내려다보는 자리(0392 7절 — 뿌리 아래의 도착, 곧은 뿌리가 처음 보이는 곳): 걷는 바닥 그대로. 이 판에 처음 그 곁(`REACH_NEAR`)에
/// 가만히 서면 방랑자가 제 손을 내려다본다(`StageRun::take_hand` → 앱의 시계 `App::hand` — `gaze.rs`, 같은 `reach_due`). 규칙은 없다.
pub const HAND_GLYPH: char = '`';
/// 모인 실(0388 4절 — 빈 자리의 기믹, `world::seam`). 지도 글자(생성기 `tools/maps/seat.py` 머리말과 같다):
/// `:` 실 구덩이(막힌 바닥) · `!` 실벽의 발(이어진 한 묶음이 벽 하나 — 폭 두 칸) · `;` 실벽이 쓰러질 띠 중 구덩이 위(쓰러지면 걷는다) ·
/// `,` 그 띠 중 구덩이 너머 바닥(걷는다 — 깔리는 자리일 뿐) · `?` 매듭(가장 가까운 벽 · 다리 자리의 것, `SEAM_KNOT_REACH` 칸 안) ·
/// 다리 자리 `BRIDGE_GLYPHS`(여는 괄호 = 처음 누운 자리, 닫는 괄호 = 짝 자리 — 같은 짝의 괄호끼리 다리 하나, 지도마다 짝마다 하나.
/// 괄호가 모자라 엉킨 다리의 터(0388 9절 5)는 숫자 짝 `5` ↔ `6` · `7` ↔ `8`).
/// 쓰러질 띠의 길이(`;` + `,` 칸) = 벽의 높이. 세우는 곳은 `seam_of`.
pub const PIT_GLYPH: char = ':';
pub const THREAD_WALL_GLYPH: char = '!';
pub const LANE_PIT_GLYPH: char = ';';
pub const LANE_FLOOR_GLYPH: char = ',';
pub const SEAM_KNOT_GLYPH: char = '?';
pub const BRIDGE_GLYPHS: [(char, char); 6] = [
    ('[', ']'),
    ('(', ')'),
    ('{', '}'),
    ('<', '>'),
    ('5', '6'),
    ('7', '8'),
];
/// 매듭이 제 벽 · 다리 자리의 칸에서 떨어져 있을 수 있는 거리(칸 — 대각 이웃까지).
const SEAM_KNOT_REACH: f32 = 1.5;
/// 몸의 선행(0386 8절) · 몸의 반응(0388 — `BOW_GLYPH`)이 오나: 아직 뻗지 않은 자리 곁(`REACH_NEAR` — 평면 · 같은 높이 쪽)에 방랑자가 가만히 서 있으면 그 자리를
/// 쓴 것으로 적고 참(한 틱에 하나). 걷는 중이면 오지 않는다 — 지나쳤다가 나중에 곁에 서도 온다.
pub fn reach_due(spots: &mut [(Vec3, bool)], p: Vec3, still: bool) -> bool {
    if !still {
        return false;
    }
    let near = |a: Vec3| {
        vec2(a.x - p.x, a.z - p.z).length() <= crate::tuning::REACH_NEAR
            && (a.y - p.y).abs() <= crate::tuning::HIT_DY
    };
    match spots.iter_mut().find(|(a, done)| !done && near(*a)) {
        Some(s) => {
            s.1 = true;
            true
        }
        None => false,
    }
}

/// 구멍이 여럿이면 박자를 이만큼씩 엇갈린다(초).
const VENT_STAGGER_PHASE: f32 = 1.7;
/// 광차 탄 것(0347)의 표지에서 레일 끝까지 — 이 안의 빈 수레에 태운다(m, 표지는 레일 끝 곁 한두 칸).
const RIDER_REACH: f32 = 6.0;

/// 레일 칸들을 이어진 묶음으로 — 묶음마다 (남쪽 끝, 북쪽 끝)의 가운데 줄(길이 방향이 긴 쪽).
pub fn rail_lanes(cells: &[Vec3]) -> Vec<(Vec3, Vec3)> {
    let mut seen = vec![false; cells.len()];
    let mut out = Vec::new();
    for s in 0..cells.len() {
        if seen[s] {
            continue;
        }
        let mut group = vec![s];
        seen[s] = true;
        let mut k = 0;
        while k < group.len() {
            let c = cells[group[k]];
            for (j, d) in cells.iter().enumerate() {
                if !seen[j] && (d.x - c.x).abs() <= CELL * 1.01 && (d.z - c.z).abs() <= CELL * 1.01
                {
                    seen[j] = true;
                    group.push(j);
                }
            }
            k += 1;
        }
        let pts: Vec<Vec3> = group.iter().map(|&i| cells[i]).collect();
        let (x0, x1) = pts
            .iter()
            .fold((f32::MAX, f32::MIN), |m, p| (m.0.min(p.x), m.1.max(p.x)));
        let (z0, z1) = pts
            .iter()
            .fold((f32::MAX, f32::MIN), |m, p| (m.0.min(p.z), m.1.max(p.z)));
        let (cx, cz) = ((x0 + x1) * 0.5, (z0 + z1) * 0.5);
        if z1 - z0 >= x1 - x0 {
            out.push((vec3(cx, 0.0, z1), vec3(cx, 0.0, z0)));
        } else {
            out.push((vec3(x0, 0.0, cz), vec3(x1, 0.0, cz)));
        }
    }
    out
}

/// 굴벌레가 판 지름길(0386 9절 5)의 칸들을 덮는 막는 상자 하나(칸이 없으면 없음): 칸들의 네모 + 벽 높이. 바닥은 가장 낮은 칸의 땅.
fn tunnel_box(cells: impl Iterator<Item = Vec3>, ground: Option<&Ground>) -> Option<Aabb> {
    let mut b: Option<Aabb> = None;
    for p in cells {
        let y = ground.map_or(p.y, |g| g.height(p));
        let (lo, hi) = (
            vec3(p.x - CELL * 0.5, y, p.z - CELL * 0.5),
            vec3(p.x + CELL * 0.5, y + WALL_H, p.z + CELL * 0.5),
        );
        b = Some(b.map_or(Aabb { min: lo, max: hi }, |a| Aabb {
            min: a.min.min(lo),
            max: a.max.max(hi),
        }));
    }
    b
}

/// 뿌리줄 칸(`ROOT_GLYPH`)과 마디 칸(`KNOT_GLYPH`)을 이어진 묶음으로 — 묶음마다 (꼬리 끝, 마디, 반폭)(0386). 띠의 긴 쪽이 끄는 쪽,
/// 꼬리 끝은 마디 반대쪽 칸의 바깥 가장자리, 마디는 마디 칸들의 가운데(가로는 띠의 가운데 줄). 마디가 없는 묶음은 줄이 아니다.
pub fn root_strips(roots: &[Vec3], knots: &[Vec3]) -> Vec<(Vec3, Vec3, f32)> {
    let cells: Vec<(Vec3, bool)> = roots
        .iter()
        .map(|&p| (p, false))
        .chain(knots.iter().map(|&p| (p, true)))
        .collect();
    let mut seen = vec![false; cells.len()];
    let mut out = Vec::new();
    for s in 0..cells.len() {
        if seen[s] {
            continue;
        }
        let mut group = vec![s];
        seen[s] = true;
        let mut k = 0;
        while k < group.len() {
            let c = cells[group[k]].0;
            for (j, d) in cells.iter().enumerate() {
                if !seen[j]
                    && (d.0.x - c.x).abs() <= CELL * 1.01
                    && (d.0.z - c.z).abs() <= CELL * 1.01
                {
                    seen[j] = true;
                    group.push(j);
                }
            }
            k += 1;
        }
        let knot_cells: Vec<Vec3> = group
            .iter()
            .filter(|&&i| cells[i].1)
            .map(|&i| cells[i].0)
            .collect();
        if knot_cells.is_empty() {
            continue;
        }
        let pts: Vec<Vec3> = group.iter().map(|&i| cells[i].0).collect();
        let (x0, x1) = pts
            .iter()
            .fold((f32::MAX, f32::MIN), |m, p| (m.0.min(p.x), m.1.max(p.x)));
        let (z0, z1) = pts
            .iter()
            .fold((f32::MAX, f32::MIN), |m, p| (m.0.min(p.z), m.1.max(p.z)));
        let (cx, cz) = ((x0 + x1) * 0.5, (z0 + z1) * 0.5);
        let n = knot_cells.len() as f32;
        let km = knot_cells.iter().fold(Vec3::ZERO, |a, &p| a + p) / n;
        let edge = CELL * 0.5;
        if z1 - z0 >= x1 - x0 {
            // 남북으로 긴 띠: 마디가 북쪽 끝이면 꼬리는 남쪽 가장자리.
            let tail_z = if km.z < cz { z1 + edge } else { z0 - edge };
            out.push((
                vec3(cx, 0.0, tail_z),
                vec3(cx, 0.0, km.z),
                (x1 - x0) * 0.5 + edge,
            ));
        } else {
            let tail_x = if km.x < cx { x1 + edge } else { x0 - edge };
            out.push((
                vec3(tail_x, 0.0, cz),
                vec3(km.x, 0.0, cz),
                (z1 - z0) * 0.5 + edge,
            ));
        }
    }
    out
}

/// 매듭의 주인: 벽이면 `Ok(벽)`, 다리면 `Err((다리, 자리))`.
type KnotOwner = Result<usize, (usize, usize)>;

/// 지도의 모인 실 글자(0388)에서 `world::seam::Seam`을 세운다 — 칸 자리는 `seat`(땅 높이에 앉힌다)를 거친다. 실 글자가 없으면 빈 것.
pub fn seam_of(level: &Level, seat: impl Fn(Vec3) -> Vec3) -> crate::world::seam::Seam {
    use crate::world::seam::Seam;
    let marks = |c: char| -> Vec<Vec3> { level.marks_of(c).map(&seat).collect() };
    let near =
        |a: Vec3, b: Vec3| (a.x - b.x).abs() < CELL * 0.25 && (a.z - b.z).abs() < CELL * 0.25;
    let bridges: Vec<(Vec<Vec3>, Vec<Vec3>)> = BRIDGE_GLYPHS
        .iter()
        .map(|&(a, b)| (marks(a), marks(b)))
        .filter(|(a, b)| !a.is_empty() && !b.is_empty())
        .collect();
    let mut pits = marks(PIT_GLYPH);
    pits.extend(marks(LANE_PIT_GLYPH));
    for (a, b) in &bridges {
        pits.extend(a.iter().chain(b.iter()).copied());
    }
    let mut seam = Seam::new(pits, CELL);
    let lane_pit = marks(LANE_PIT_GLYPH);
    let lane_floor = marks(LANE_FLOOR_GLYPH);
    let in_lane = |p: Vec3| {
        lane_pit
            .iter()
            .chain(lane_floor.iter())
            .any(|&q| near(p, q))
    };
    // 벽: 이어진 `!` 칸 묶음마다 하나.
    let feet = marks(THREAD_WALL_GLYPH);
    let mut walls: Vec<Vec<Vec3>> = Vec::new();
    for &f in &feet {
        match walls.iter_mut().find(|g| {
            g.iter()
                .any(|&q| (q.x - f.x).abs() <= CELL * 1.01 && (q.z - f.z).abs() <= CELL * 1.01)
        }) {
            Some(g) => g.push(f),
            None => walls.push(vec![f]),
        }
    }
    // 매듭: 가장 가까운 벽 발 · 다리 자리 칸의 것(`SEAM_KNOT_REACH` 칸 안). 주인: (벽이면 Ok(번호), 다리면 Err((번호, 자리))).
    let mut owners: Vec<(KnotOwner, Vec3)> = Vec::new();
    for (i, g) in walls.iter().enumerate() {
        owners.extend(g.iter().map(|&p| (Ok(i), p)));
    }
    for (i, (a, b)) in bridges.iter().enumerate() {
        owners.extend(a.iter().map(|&p| (Err((i, 0)), p)));
        owners.extend(b.iter().map(|&p| (Err((i, 1)), p)));
    }
    let flat = |a: Vec3, b: Vec3| vec2(a.x - b.x, a.z - b.z).length();
    let knot_owner = |k: Vec3| {
        owners
            .iter()
            .map(|(o, p)| (*o, flat(*p, k)))
            .filter(|(_, d)| *d <= CELL * SEAM_KNOT_REACH)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(o, _)| o)
    };
    let knots: Vec<(Vec3, Option<KnotOwner>)> = marks(SEAM_KNOT_GLYPH)
        .into_iter()
        .map(|k| (k, knot_owner(k)))
        .collect();
    for (i, g) in walls.iter().enumerate() {
        let dir = [
            vec3(0.0, 0.0, -1.0),
            vec3(0.0, 0.0, 1.0),
            vec3(1.0, 0.0, 0.0),
            vec3(-1.0, 0.0, 0.0),
        ]
        .into_iter()
        .find(|d| {
            g.iter()
                .any(|&f| lane_pit.iter().any(|&q| near(f + *d * CELL, q)))
        });
        let Some(dir) = dir else { continue };
        let mut n = 0;
        while in_lane(g[0] + dir * (CELL * (n + 1) as f32)) {
            n += 1;
        }
        let ks: Vec<Vec3> = knots
            .iter()
            .filter(|(_, o)| *o == Some(Ok(i)))
            .map(|(k, _)| *k)
            .collect();
        seam.add_wall(g, &ks, dir, CELL * n as f32);
    }
    for (i, (a, b)) in bridges.iter().enumerate() {
        let knot = |s: usize, cells: &[Vec3]| {
            knots
                .iter()
                .find(|(_, o)| *o == Some(Err((i, s))))
                .map(|(k, _)| *k)
                .unwrap_or(cells[0])
        };
        seam.add_bridge((a, knot(0, a)), (b, knot(1, b)));
    }
    seam
}

/// 문을 여는 장치(0113): 지도 `V`. 곁에서 상호작용 = 당기기 — 문이 열리고 기록에 남는다(지름길, 소울 고리).
pub const LEVER_GLYPH: char = 'V';
pub const LEVER_REACH: f32 = 1.8;

/// 숨은 물건(0105, v0.4.0 G3 — 0102 6절): 핵 고르기의 등잔·한 모금이 탐험의 보상으로. 지도 글자 `F` 등잔 +1회 · `H` 한 모금 +1.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Find {
    Lamp,
    Sip,
    /// 종소리 조각(0106, v0.4.0 G2): 기술 나무 점수 +1. 이름이 출처를 정하지 않는다(lore — 종에서 떨어진 것인지 말하지 않는다).
    Shard,
    /// 덧옷(0176): 몸에 걸치는 것 — 어느 덧옷인지는 기록 이름으로(`garb::TABLE`의 `find`).
    Garb,
    /// 옛 숫돌(0180)의 자리 — 0308에서 벼리기를 걷으며 **종소리 조각과 같은 것**이 되었다(그림 · 알림 · 기술 점수 +1 ·
    /// 여정의 "조각" 셈 — `Find::counts_as`). 기록 이름(`<스테이지>.stone.<n>`)과 지도 글자 `O`가 달라 갈래만 따로 둔다 — 옛 기록이
    /// 주운 자리를 그대로 안다.
    Stone,
}

impl Find {
    pub const ALL: [Find; 5] = [Find::Lamp, Find::Sip, Find::Shard, Find::Garb, Find::Stone];

    pub fn glyph(self) -> char {
        match self {
            Find::Lamp => 'F',
            Find::Sip => 'H',
            Find::Shard => 'K',
            Find::Garb => 'M',
            Find::Stone => 'O',
        }
    }

    /// 기록 이름 가운데 칸(바꾸지 않는다).
    pub fn key(self) -> &'static str {
        match self {
            Find::Lamp => "lamp",
            Find::Sip => "sip",
            Find::Shard => "shard",
            Find::Garb => "garb",
            Find::Stone => "stone",
        }
    }

    /// 무엇으로 치나(0308): 옛 숫돌 자리는 종소리 조각 — 그림 · 알림 · 여정의 셈이 이것을 본다(기술 점수는 `progression::shards`).
    pub fn counts_as(self) -> Find {
        match self {
            Find::Stone => Find::Shard,
            k @ (Find::Lamp | Find::Sip | Find::Shard | Find::Garb) => k,
        }
    }
}

/// 실이 쥔 것(0392 7절): 지나온 지역의 물건이 가닥에 감겨 있다 — 새긴 돌의 자리에 놓이지만 글이 없다. 갈래마다의 몸은 `model` 한 곳.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Held {
    /// 양동이(목마른 뿌리의 두레박 — 물길 곁).
    Bucket,
    /// 종 조각(울림이 머무는 곳 — 바닥의 종 조각 곁).
    Shard,
    /// 수레바퀴(멈추지 않는 갱도 — 레일 곁).
    Wheel,
}

impl StageDef {
    /// 판의 마지막 지역(뿌리 아래 — `STAGES[REGIONS - 1]`)인가: 도감의 "뿌리 아래에서 본 때"(`codex::Obs::Below`)가 묻는다.
    pub fn deepest(&self) -> bool {
        std::ptr::eq(self, STAGES[REGIONS - 1])
    }
}

impl Held {
    /// 몸(`assets/models/<이름>.glb` — `tools/art/blender/props.py`가 엮는다). 감은 실은 `glow_thread`(곁에 서면 밝아진다).
    pub const fn model(self) -> &'static str {
        match self {
            Held::Bucket => "held_bucket",
            Held::Shard => "held_shard",
            Held::Wheel => "held_wheel",
        }
    }
}

/// 숨은 물건 하나의 기록 이름: `sanctuary.lamp.0`.
pub fn find_id(prefix: &str, kind: Find, nth: usize) -> String {
    format!("{prefix}.{}.{nth}", kind.key())
}

/// 엘리트 기록 이름(0112): `<앞>.elite.<표의 몇째>`.
pub fn elite_id(prefix: &str, nth: usize) -> String {
    format!("{prefix}.elite.{nth}")
}

/// 기억의 기록 이름(0392 9절 8): `<앞>.memory.<표의 몇째>` — 처음 이긴 것이 기록 `memories`에 남는다(여정의 목표).
pub fn memory_id(prefix: &str, nth: usize) -> String {
    format!("{prefix}.memory.{nth}")
}

/// 숨은 물건 곁(m) — 상자와 같다.
pub const FIND_REACH: f32 = 1.8;
/// 떨어진 아이템(0131): 상자에서 튀어나오는 거리(m), 튀어나와 내려앉는 초(그동안 줍지 못한다 — 렌더의 포물선과 같은 길이).
pub const DROP_OUT: f32 = 1.3;
pub const DROP_SETTLE: f32 = 0.45;
/// 깨어난 자리 곁에 떨어진 검(0220 — 사장 "맨손으로 시작하되 바로 옆에 검이 떨어져 있어야 도감이 제대로 작동할 듯"): `drops`의
/// 상자 번호 자리에 이 값이 든 것 — 상자에서 나온 것이 아니라 처음부터 놓여 있다.
pub const START_SWORD: usize = usize::MAX;
/// 그 검(0220): 깨어난 자리 곁의 무기 — 떨굼의 차례(0291 `drops::first`)도 첫 지역으로 센다.
pub const START_WEAPON: crate::weapons::Id = crate::weapons::Id::Sword;
/// 상인의 자리(0291 — 지도 글자, 주민 표의 상인 줄 `residents::RESIDENTS`의 `mark`와 같다): 성소의 깨어난 화로 곁 · 정원의 첫 화로 곁.
pub const MERCHANT_GLYPH: char = '$';
/// 그 검이 놓이는 자리: 시작 자리에서 이만큼(m, 월드 x·z).
const START_SWORD_AT: Vec3 = Vec3::new(1.6, 0.0, -0.8);
/// 떨어지는 쪽: 방랑자 쪽에서 이만큼(도) 비껴.
const DROP_SIDE: f32 = 65.0;
/// 같은 자리에 떨어진 아이템 사이의 거리(0226 — 겹치면 하나로 보인다).
pub const DROP_APART: f32 = 0.7;

/// 상자 곁(m)과, 든 장신구를 이미 가졌을 때 대신 주는 잔불.
pub const CHEST_REACH: f32 = 1.8;
/// 새긴 돌을 읽는 거리(m, 0129).
const STONE_REACH: f32 = 2.2;
pub const CHEST_EMBERS: u32 = 10;

/// 상자에 든 것(0117): 장신구 또는 무기 — 무기는 얻어서 쓴다(검·맨손만 처음부터).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Loot {
    Charm(crate::charms::Id),
    Weapon(crate::weapons::Id),
    /// 옛 숫돌 하나(0274 ⑦ — 성소의 옛 쇠뇌 상자): 0308부터 종소리 조각과 같은 것(기술 점수 +1 — `progression::shards`가 센다).
    /// 기록 이름은 `chest_stone_id`(지도 `O`의 차례 이름과 섞이지 않는다). 가방의 칸이 들지 않는다.
    Stone,
    /// 방패(0291 — 사장 "성소의 상자 하나에 넣는다", 가게에서 뺐다): 무기·장신구처럼 처음이면 굴린 것, 이미 가졌으면 잔불. 가방의 칸이 든다.
    /// 0274 ⑦의 여벌(`Spare` — 가진 바탕의 고급)이 들었던 성소 뜰 남동 단의 상자(2)에 — 자리와 번호는 그대로, 든 것만 바꿨다.
    Shield(crate::shield::Id),
}

/// 상자에서 나온 옛 숫돌의 기록 이름(0274 ⑦): `sanctuary.stone.chest1` — 가운데 칸이 `stone`이라 기술 점수로 세고
/// (`progression::shards`, 0308), 끝이 지도 `O`의 차례(수)가 아니라 숨은 물건·여정의 셈(`find_id`의 0..n)에는 들지 않는다. 바꾸지 않는다.
pub fn chest_stone_id(prefix: &str, chest: usize) -> String {
    format!("{prefix}.{}.chest{chest}", Find::Stone.key())
}
/// 상자 부딪힘 상자 반폭(가로·세로 m).
const CHEST_HALF: Vec3 = Vec3::new(0.45, 0.5, 0.3);

/// 진행 단계.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    /// 입구(아직 뜰에 안 들어감).
    Entrance,
    /// 뜰: n번째 물결.
    Waves(usize),
    /// 문이 열렸다(성소로 들어가기 전).
    GateOpen,
    /// 성소에 들어와 문이 닫히고 문지기가 깨어나는 중(초).
    Waking(f32),
    Duel,
    /// 문지기가 쓰러지고 핵이 남았다.
    Core,
    /// 핵을 거뒀고 아래 지역이 있다(0118): 바닥 길(`D`)이 열려 있다 — 이 판에서는 문지기가 다시 서지 않는다.
    Down,
    Cleared,
}

/// 진행 결과(앱이 장면을 바꾸는 데만 쓴다).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StageOut {
    Playing,
    /// 마지막이 아닌 지역의 핵을 거뒀다(0118) — 앱은 핵 보상만, 판은 이어진다(바닥 길이 열린다).
    CoreTaken,
    /// 열린 바닥 길·오르는 길을 밟았다(0118) — 앱이 지역 사이 전환(뿌리 굴, 0174)을 열고 지역을 바꾼다.
    Descend,
    Ascend,
    Cleared,
    Defeated,
    /// 쓰러졌지만 마지막으로 쉰 쉼터에서 다시 일어섰다(0032) — 앱은 카메라만 그 자리로.
    Respawned,
    /// 서막 숲 끝의 표지를 밟았다(0262) — 앱이 "성소에 들다"(`arrive`)를 연다(다 어두울 때 지역을 성소로 바꾼다).
    /// 엔딩 뒤의 숲(`StageRun::epilogue`)이면 앱이 결과 화면으로 간다.
    Onward,
    /// 놓지 못한 실이 놓였다(0392 3절 — 쥐고 있던 손을 뗐다): 판이 여기서 끝난다. 핵도 떨굼도 남지 않는다 — 앱이 엔딩 장면을
    /// 연다(기록의 셈은 다른 문지기의 핵을 거둔 것과 같다).
    LetGo,
}

/// 쉼터 곁(m): 이 안이면 "쉬기"가 뜬다.
pub const REST_REACH: f32 = 2.4;
/// 이 안에 깨어 있는 적이 있으면 쉴 수 없다(m).
pub const REST_SAFE: f32 = 10.0;

/// 문지기가 깨어나는 데 걸리는 시간(초) — 이름 카드·`wake` 동작.
pub const WAKE_TIME: f32 = 2.0;
/// 다음 물결: 앞 물결이 이만큼 이하로 남으면.
const WAVE_LEFT: usize = 1;
/// 핵을 거두는 거리(m).
const CORE_REACH: f32 = 1.4;
/// 처음 이긴 문지기의 핵(lore CANON — 0101·0105): 이 안에 들어서면 핵이 스스로 방랑자 쪽으로 다가온다(m, m/s).
const CORE_DRAW: f32 = 4.0;
const CORE_DRAW_SPEED: f32 = 2.2;
/// 이름 카드가 떠 있는 시간(초).
pub const CARD_TIME: f32 = 3.0;

/// 장신구 상자(0064 M3 — 0251 R10에서 묶음).
#[derive(Default)]
pub struct Chests {
    /// 장신구 상자(0064 M3): 자리, 열렸나(기록에서 — 한 번 연 상자는 판을 넘어 비어 있다), 곁의 닫힌 상자, 이번 틱에 연 상자(앱이 가져간다).
    pub at: Vec<Vec3>,
    pub open: Vec<bool>,
    pub near: Option<usize>,
    opened: Option<usize>,
}

/// 숨은 물건(0105 — 0251 R10에서 묶음).
#[derive(Default)]
pub struct Finds {
    /// 숨은 물건(0105): 자리·종류·기록 이름, 주웠나(기록에서), 곁의 것, 이번 틱에 주운 것(앱이 가져간다).
    pub list: Vec<(Vec3, Find, String)>,
    pub found: Vec<bool>,
    pub near: Option<usize>,
    picked: Option<usize>,
}

/// 남은 주민(0122 — 0251 R10에서 묶음).
#[derive(Default)]
pub struct Folk {
    /// 남은 주민(0122): (표 번호, 자리), 지금 바라보는 쪽(가까이 오면 돌아본다), 재방문으로 바뀌었나(앱이 기록에서),
    /// 이 판에 봤나(처음 본 틱에 앱이 기록에), 곁의 주민, 이번 틱에 말 건 주민(앱이 가져간다 — 말풍선).
    pub list: Vec<(usize, Vec3)>,
    pub face: Vec<f32>,
    pub changed: Vec<bool>,
    seen: Vec<bool>,
    seen_new: Vec<usize>,
    pub near: Option<usize>,
    talked: Option<usize>,
}

pub struct StageRun {
    pub def: &'static StageDef,
    pub level: Level,
    pub phase: Phase,
    /// 지금 구역(이름 카드를 띄울 때 바뀐다)과 카드 남은 초.
    pub zone: usize,
    pub card: Option<(Tr, f32)>,
    pub objective: Option<Tr>,
    /// 시작 이야기 남은 초.
    pub intro: f32,
    /// 가운데에 다른 글이 서 있어 이야기 · 카드가 기다린다(0397 — 앱이 틱마다 알린다, `App::pick_centre`). 그동안 시계를 세운다.
    pub hold_intro: bool,
    pub hold_card: bool,
    /// 이번 물결의 적 번호들.
    wave_ids: Vec<usize>,
    pub boss: Option<usize>,
    /// 문지기의 자리와 쪽(0359 — 열린 성소를 떠나면 돌아가 다시 잠드는 곳).
    keeper_home: Option<(Vec3, f32)>,
    pub gate_open: f32,
    /// 문이 열려 있나(부딪힘 상자).
    pub gate_closed: bool,
    pub core: Option<Vec3>,
    pub time: f32,
    first_card: bool,
    /// 쉼터 화로들(지도 `R`).
    pub rests: Vec<Vec3>,
    /// 떼 마당의 자리(0244, 판을 세울 때 한 번 — `Level::horde_yards`): 모든 마당의 자리를 한 줄로, 마당마다의 몫은 `yards`.
    pub horde_at: Vec<Vec3>,
    /// 떼 마당들(0310 — 가운데의 잔불 무더기와 무리).
    pub yards: Vec<Yard>,
    /// 이번 틱에 거둔 무더기(마당 번호, 자리) — 앱이 한 번 가져가 기록 · 알림 · 아이템.
    hoard_loot: Vec<(usize, Vec3)>,
    /// 바깥에서 얹는 갈 곳(0170 — 튜토리얼이 "쉼터로"를 가리킬 때의 그 쉼터): 진행의 갈 곳(`goal`의 문·핵)이 없을 때만 쓰인다.
    /// 앱이 틱마다 다시 정한다(없으면 `None`).
    pub guide: Option<Vec3>,
    /// 마지막으로 쉰 쉼터와, 쓰러지면 되돌아갈 진행 단계(쉰 때의 단계 — 물결 전이면 입구, 물결을 끝냈으면 문 앞).
    pub rest_at: Option<(usize, Phase)>,
    /// 곁에 있는 쉼터(HUD·터치 버튼), 지금 쉴 수 있나(가까운 깨어 있는 적이 없다).
    pub near_rest: Option<usize>,
    pub rest_safe: bool,
    /// 마지막으로 쉰 뒤 지난 초(렌더의 퍼지는 빛).
    pub since_rest: f32,
    /// 화로 곁의 등불(0402 — 여섯째 문지기를 이긴 뒤의 쓸 곳, 보이는 것만).
    pub lamps: lamps::Lamps,
    /// 장신구 상자(0064 M3 — `Chests`).
    pub chest: Chests,
    /// 떨어진 아이템(0131, 사장 "디아블로식 — 상자를 열면 아이템이 떨어짐, 바로 습득되는 것이 아니라"): 연 상자 앞 바닥에 놓이고
    /// 주워야 얻는다. (자리, 어느 상자, 떨어진 뒤 초). 곁의 것, 이번 틱에 주운 상자 번호(앱이 가져가 그 상자의 것을 준다·기록한다).
    pub drops: Vec<(Vec3, usize, f32)>,
    pub near_drop: Option<usize>,
    looted: Option<usize>,
    /// 떨어진 아이템 하나하나(0226 — 사장 "가득이면 못 주워야지, 바닥에 떨어져 있어야지"): 엘리트·문지기가 떨군 여벌과
    /// 방랑자가 가방에서 내려놓은 것(`ItemDrop`). 앱이 기록에도 적는다 — 지역을 떠났다 와도, 껐다 켜도 그 자리에 있다.
    pub item_drops: Vec<ItemDrop>,
    pub near_item: Option<usize>,
    /// 가방이 가득인가(0226 — 앱이 틱마다 알린다): 가득이면 떨어진 아이템을 줍지 못한다. `chest_block`은 가득일 때
    /// 못 줍는 상자의 것(비트 = 상자 번호 — 아직 없는 바탕이 든 상자: 잔불이 될 것은 줍는다).
    pub bag_full: bool,
    pub chest_block: u64,
    /// 가득일 때 깨어난 자리의 검(0220 — 아직 없는 바탕)도 못 줍는다.
    pub start_block: bool,
    /// 곁에 가방이 가득이라 못 줍는 것이 있다(HUD가 까닭을 말한다 — 버튼은 그대로 점프).
    pub near_blocked: bool,
    taken: Option<crate::items::Item>,
    /// 이번 틱에 주운 아이템의 자리(앱이 가져가 줍는 이펙트를 낸다) · 이번 틱에 쓰러진 문지기의 자리(앱이 가져가 그 곁에
    /// 떨굼을 놓는다 — 0226: 문지기의 것도 바로 얻지 않고 바닥에 떨어진다).
    taken_at: Option<Vec3>,
    boss_down: Option<Vec3>,
    /// 엔딩 뒤에 다시 선 숲인가(0392 3절 6 — `StageRun::epilogue`): 종소리도 목표도 없다. 숲 끝에 닿으면 `Onward`.
    pub epilogue: bool,
    /// 이 판에 떨어뜨린 아이템 수 — 떨굼의 씨앗에 섞는다(줍지 않고 둔 채 다시 쓰러뜨려도 다른 것이 나오게).
    item_serial: u32,
    /// 새긴 돌(0129): 자리, 곁의 돌, 이번 틱에 읽은 돌(앱이 가져간다).
    pub stones: Vec<Vec3>,
    pub near_stone: Option<usize>,
    read: Option<usize>,
    /// 도감(0130): 이 판에 이미 알린 이름, 이번 틱까지 새로 본 이름(앱이 가져간다).
    codex_told: Vec<String>,
    codex_new: Vec<String>,
    /// 이번 틱에 쉬었다(0064 M4 — 앱이 화로 가게를 연다), 잔불로 살 것이 있다(앱이 정한다 — 쉼터가 빛난다).
    rested: bool,
    /// 이번 틱에 꺼진 화로에 불이 붙었다(0171 — 앱이 가져가 기록에 적고 그 순간을 보여 준다).
    kindled: bool,
    pub shop_ready: bool,
    /// 숨은 물건(0105 — `Finds`).
    pub hidden: Finds,
    /// 엘리트(0112): 지금 서 있는 (적 번호, 기록 이름), 기록에서 이미 쓰러뜨린 것, 이번 틱에 처음 쓰러뜨린 것(앱이 가져간다).
    elite_ids: Vec<(usize, String)>,
    /// 이 판에 쓰러뜨린 엘리트(표의 몇째, 0113) — 쉬어도 다시 서지 않는다.
    elites_down: Vec<usize>,
    /// 이번 틱에 쓰러진 엘리트(표의 몇째, 쓰러진 자리, 기록에서 처음인가) — 앱이 가져가 그 자리에 여벌을 떨군다
    /// (0223 V4c → 0226, 처음이 아니면 확률로 — 0244).
    elite_loot: Vec<(usize, Vec3, bool)>,
    /// 이번 틱에 쓰러진 잡몹(0291 — 서 있는 적 · 떼 마당, 엘리트 · 보스 · 해치지 않는 것 빼고): (월드의 적 번호, 쓰러진 자리) — 앱이
    /// 가져가 확률(`MOB_ITEM_DROP`)로 아이템 하나를 떨군다.
    mob_loot: Vec<(usize, Vec3)>,
    /// 문 장치(0113): 자리, 곁인가, 문이 열려 있나(기록 — 한 번 열면 판을 넘어 열려 있다), 이번 틱에 처음 열었다(앱이 가져간다).
    pub lever: Option<Vec3>,
    pub near_lever: bool,
    /// 곁의, 지금 열 수 있는 수문(0390) — 이미 열린 수문의 손잡이는 할 일이 아니다.
    pub near_post: Option<usize>,
    pub gate_opened: bool,
    gate_new: bool,
    /// 굴벌레가 판 지름길(0386 9절 5 — 지도 `I`): 막는 상자와 열렸나. 필드 보스를 기록에서 쓰러뜨린 적이 있거나 이 판에 쓰러뜨렸으면
    /// 열린다(`sync_tunnel` — 한 번 열리면 닫히지 않는다).
    pub tunnel: Option<Aabb>,
    pub tunnel_open: bool,
    /// 방랑자가 장치를 당겼다(0197 — 앱이 당기는 몸짓을 튼다).
    pulled: bool,
    /// 몸의 선행 자리(0386 8절 — 지도 `REACH_GLYPH`)와 이 판에 이미 뻗었나. 판을 넘어 남지 않는다(기록 키 없음 — 새 판은 다시 처음).
    reach_spots: Vec<(Vec3, bool)>,
    /// 이번 틱에 손을 뻗는다(앱이 한 번 가져가 몸짓을 튼다).
    reach_now: bool,
    /// 몸의 반응 자리(0388 — 지도 `BOW_GLYPH`)와 이 판에 이미 숙였나 · 이번 틱에 숙인다. 몸의 선행과 같은 꼴(기록 키 없음).
    bow_spots: Vec<(Vec3, bool)>,
    bow_now: bool,
    /// 손을 내려다보는 자리(0392 — 지도 `HAND_GLYPH`)와 이 판에 이미 보았나 · 이번 틱에 본다. 같은 꼴(기록 키 없음).
    hand_spots: Vec<(Vec3, bool)>,
    hand_now: bool,
    /// 물을 따라 보기(0390 8절): 이 판에 이미 보았나 · 이번 틱에 왔나. `tug` = 이번 틱에 수문을 당겼다(당기는 몸짓).
    watched: bool,
    watch_now: bool,
    tug: bool,
    beaten: Vec<String>,
    elite_new: Vec<String>,
    /// 이 문지기를 처음 이기는 판인가(앱이 기록에서 — 핵이 스스로 다가온다, lore CANON 0101).
    pub first_core: bool,
    /// 내려가는 길·오르는 길 자리(0118, 지도 `D`·`U`), 이 판에 이 지역 문지기를 이겼나(바닥 길이 열린 채, 문지기 없음),
    /// 표지에서 한 번 벗어났나(도착하자마자 되돌아가지 않게).
    pub down_at: Option<Vec3>,
    pub up_at: Option<Vec3>,
    pub down_open: bool,
    passage_armed: bool,
    /// 서막 숲 끝의 표지(0262, 지도 `E`).
    pub exit_at: Option<Vec3>,
    /// 남은 주민(0122 — `Folk`).
    pub folk: Folk,
    /// 필드 보스(0270 D — `Fielded`).
    pub field: Fielded,
    /// 기억의 자리(0392 9절 8 — `Remembered`).
    pub memories: Remembered,
}

/// 필드 보스의 판 안 상태(0270 D): 적 번호는 들고 있지 않는다(다른 적이 지워지면 밀린다 — 월드에서 `Enemy::field`로 찾는다).
#[derive(Default)]
pub struct Fielded {
    /// 이 판에 쓰러뜨렸다 — 쉬어도 다시 서지 않는다(앱이 판에서 알려 주기도 한다: 지역을 떠났다 와도·이어 해도 `set_field_down`).
    pub down: bool,
    /// 기록에서 이미 쓰러뜨린 적 있다(앱이 `set_field_beaten` — 처음의 덤·확정 떨굼은 한 번만).
    beaten: bool,
    /// 이번 틱에 쓰러진 자리와 기록에서 처음인가(앱이 가져가 그 자리에 떨군다).
    loot: Option<(Vec3, bool)>,
    /// 지난 틱에 일어나는 중이었나 · 이번 틱에 일어나기 시작했나(앱이 가져가 소리를 낸다).
    waking: bool,
    woke: bool,
    /// 터의 네모(0349 — 칸 `x0..=x1` × `z0..=z1`, `Level::clearing`): 이 안에서는 구역이 넘어가지 않는다(`on_field_ground`).
    ground: Option<(usize, usize, usize, usize)>,
}

/// 바닥에 떨어진 아이템 하나(0226). `wait` = 방랑자가 한 번 곁을 떠나야 주울 수 있다 — 발치에 내려놓은 것이 곧바로 "줍기"가 되어
/// 같은 버튼의 다른 일(쉬기)을 가리지 않게, 그리고 방금 내려놓은 것을 도로 줍지 않게.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ItemDrop {
    pub pos: Vec3,
    pub item: crate::items::Item,
    /// 떨어진 뒤 초.
    pub age: f32,
    pub wait: bool,
}

/// 시작 이야기 길이(초).
pub const INTRO_TIME: f32 = 6.0;

/// 점프(상호작용) 버튼이 지금 하는 일(0166): HUD의 동사와 터치 버튼의 그림이 같은 답을 쓴다. 차례는 월드가 처리하는 차례와 같다 —
/// 줍기(떨어진 것 · 숨은 물건) > 열기 > 당기기 > 말 걸기 > 읽기(실이 쥔 것은 살피기) > 쉬기.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Near {
    Pick,
    Open,
    Pull,
    Talk,
    Read,
    /// 실이 쥔 것 곁(0392 7절): 글이 없으니 읽지 않고 살핀다 — 하는 일은 읽기와 같다(글 판 한 줄).
    Look,
    /// 등불 자리 곁(0402): 잔불을 내고 놓는다 — `full`이면 다 찬 화로의 가장 오래된 빛을 바꾼다.
    Lamp {
        full: bool,
    },
    /// 등불 자리 곁이지만 잔불이 모자란다 — 버튼은 그대로 점프, HUD가 값만 말한다.
    LampPoor,
    /// 쉼터 곁. `safe`가 아니면(적이 가까이) 쉴 수 없다 — 버튼은 그대로 점프다.
    Rest {
        safe: bool,
    },
    /// 곁에 떨어진 아이템이 있지만 가방이 가득이다(0226) — 버튼은 그대로 점프, HUD가 까닭을 말한다.
    Full,
}

impl Near {
    /// 스테이지가 없는 마당(개발 시험장)에서 곁의 할 일: 수문의 손잡이뿐이다(0390) — 쉬기는 없다.
    #[cfg(feature = "dev")]
    pub fn without_stage(w: &World) -> Option<Near> {
        (w.sluices.alone && w.interact_here).then_some(Near::Pull)
    }
}

impl StageRun {
    /// 곁에 있는 할 일(없으면 `None`).
    pub fn near(&self) -> Option<Near> {
        if self.hidden.near.is_some() || self.near_drop.is_some() || self.near_item.is_some() {
            Some(Near::Pick)
        } else if self.chest.near.is_some() {
            Some(Near::Open)
        } else if self.near_lever || self.near_post.is_some() {
            Some(Near::Pull)
        } else if self.folk.near.is_some() {
            Some(Near::Talk)
        } else if self.near_stone.is_some() {
            Some(if self.def.held.is_empty() {
                Near::Read
            } else {
                Near::Look
            })
        } else if let (Some(h), true) = (self.lamps.near, self.lamps.ready) {
            Some(Near::Lamp {
                full: self.lamps.full(h),
            })
        } else if self.near_rest.is_some() && self.rest_safe {
            Some(Near::Rest { safe: true })
        } else if self.near_blocked {
            Some(Near::Full)
        } else {
            self.near_rest.map(|_| Near::Rest { safe: false }).or(self
                .lamps
                .near
                .filter(|_| self.rest_safe)
                .map(|_| Near::LampPoor))
        }
    }

    /// 레벨을 세우고 월드를 만든다.
    /// 엔딩 뒤의 자리(0392 3절 6): 서막의 숲에 새벽빛으로 다시 선다(`forest::DAWN` — 같은 지도, 빛만 다르다). 잔재도 종소리도
    /// 목표 글도 시작 글도 없다. 숲 끝의 표지에 닿으면 `StageOut::Onward`(앱이 결과 화면으로).
    pub fn epilogue() -> (StageRun, World) {
        let (mut run, w) = StageRun::start(&forest::DAWN);
        run.epilogue = true;
        run.objective = None;
        run.card = None;
        run.intro = 0.0;
        run.first_card = true;
        (run, w)
    }

    pub fn start(def: &'static StageDef) -> (StageRun, World) {
        let mut level = Level::parse(def.map);
        if let Some(g) = def.heights {
            level = level.with_heights(g).settle();
        }
        let mut w = World::new("stage", level.half_extent());
        w.obstacles = level.obstacles();
        w.ground = Some(level.ground());
        if let Some((g, _)) = level.gate {
            w.obstacles.push(g);
        }
        w.player.pos = level.player_start;
        w.player.prev = w.player.pos;
        w.player.facing = std::f32::consts::PI; // 위(북쪽, -z)를 본다
        let mut run = StageRun {
            def,
            level,
            phase: Phase::Entrance,
            zone: 0,
            card: None,
            objective: None,
            guide: None,
            intro: INTRO_TIME,
            hold_intro: false,
            hold_card: false,
            wave_ids: Vec::new(),
            boss: None,
            keeper_home: None,
            gate_open: 0.0,
            gate_closed: true,
            core: None,
            time: 0.0,
            first_card: false,
            rests: Vec::new(),
            horde_at: Vec::new(),
            yards: Vec::new(),
            hoard_loot: Vec::new(),
            rest_at: None,
            near_rest: None,
            rest_safe: true,
            since_rest: f32::MAX,
            lamps: lamps::Lamps::default(),
            chest: Chests::default(),
            drops: Vec::new(),
            near_drop: None,
            looted: None,
            item_drops: Vec::new(),
            near_item: None,
            bag_full: false,
            chest_block: 0,
            start_block: false,
            near_blocked: false,
            taken: None,
            taken_at: None,
            boss_down: None,
            epilogue: false,
            item_serial: 0,
            stones: Vec::new(),
            near_stone: None,
            read: None,
            codex_told: Vec::new(),
            codex_new: Vec::new(),
            rested: false,
            kindled: false,
            shop_ready: false,
            hidden: Finds::default(),
            elite_ids: Vec::new(),
            elites_down: Vec::new(),
            elite_loot: Vec::new(),
            mob_loot: Vec::new(),
            lever: None,
            near_lever: false,
            near_post: None,
            gate_opened: false,
            gate_new: false,
            tunnel: None,
            tunnel_open: false,
            pulled: false,
            reach_spots: Vec::new(),
            reach_now: false,
            bow_spots: Vec::new(),
            bow_now: false,
            hand_spots: Vec::new(),
            hand_now: false,
            watched: false,
            watch_now: false,
            tug: false,
            beaten: Vec::new(),
            elite_new: Vec::new(),
            first_core: false,
            down_at: None,
            up_at: None,
            down_open: false,
            passage_armed: true,
            exit_at: None,
            folk: Folk::default(),
            field: Fielded::default(),
            memories: Remembered::default(),
        };
        run.measure_memories();
        // 필드 보스의 터(0349): 지도에서 한 번 잰다.
        run.field.ground = run
            .level
            .marks_of(FIELD_GLYPH)
            .next()
            .and_then(|p| run.level.clearing(p));
        // 주민(0122): 표지마다 — 처음엔 제 일 쪽을 본다(0132), 몸은 방랑자만 밀어낸다.
        for (c, p) in run.level.marks.clone() {
            if let Some(i) = crate::residents::by_mark(c) {
                run.folk.list.push((i, p));
                run.folk.face.push(crate::residents::WORK_FACE);
                w.bodies.push((p, crate::residents::BODY_R));
            }
        }
        run.folk.changed = vec![false; run.folk.list.len()];
        run.folk.seen = vec![false; run.folk.list.len()];
        run.down_at = run.level.marks_of(DOWN_GLYPH).next();
        run.up_at = run.level.marks_of(UP_GLYPH).next();
        run.exit_at = run.level.marks_of(EXIT_GLYPH).next();
        run.rests = run.level.marks_of('R').collect();
        run.chest.at = run.level.marks_of('C').collect();
        run.stones = run.level.marks_of('N').collect();
        run.chest.open = vec![false; run.chest.at.len()];
        for kind in Find::ALL {
            let at: Vec<Vec3> = run.level.marks_of(kind.glyph()).collect();
            for (n, p) in at.into_iter().enumerate() {
                run.hidden
                    .list
                    .push((p, kind, find_id(def.find_prefix, kind, n)));
            }
        }
        run.hidden.found = vec![false; run.hidden.list.len()];
        for c in &run.chest.at {
            w.obstacles.push(crate::world::Aabb {
                min: *c - vec3(CHEST_HALF.x, 0.0, CHEST_HALF.z),
                max: *c + vec3(CHEST_HALF.x, CHEST_HALF.y * 2.0, CHEST_HALF.z),
            });
        }
        // 레일 수레(0208): 지도의 레일 `|` 묶음마다 하나 — 남쪽 끝에서 쉰다(묶음마다 박자를 조금 엇갈려).
        w.carts = rail_lanes(&run.level.marks_of(RAIL_GLYPH).collect::<Vec<_>>())
            .into_iter()
            .enumerate()
            .map(|(i, (a, b))| {
                let y = |p: Vec3| w.ground.as_ref().map_or(p.y, |g| g.height(p));
                let (a, b) = (vec3(a.x, y(a), a.z), vec3(b.x, y(b), b.z));
                crate::world::cart::Cart::new(a, b, i as f32 * 0.9)
            })
            .collect();
        // 뿌리 구멍(0381): 표지마다 하나 — 땅 높이에 앉히고 박자를 엇갈린다.
        // 깨진 종 조각(0383): 같은 틀 — 표지마다 하나, 같은 엇갈림.
        use crate::world::vent::{Vent, VentKind};
        let ground = w.ground.as_ref();
        let seat = |p: Vec3| vec3(p.x, ground.map_or(p.y, |g| g.height(p)), p.z);
        let mut vents: Vec<Vent> = Vec::new();
        for (glyph, kind) in [(VENT_GLYPH, VentKind::Root), (BELL_GLYPH, VentKind::Bell)] {
            vents.extend(
                run.level
                    .marks_of(glyph)
                    .enumerate()
                    .map(|(i, p)| Vent::of(kind, seat(p), i as f32 * VENT_STAGGER_PHASE)),
            );
        }
        // 울림판(0384): 표지마다 하나. 되울림 판은 판들의 가운데를 지나 맞은편 벽 쪽(가운데에서 1.6배)에서 소리가 난다.
        let plates: Vec<Vec3> = run.level.marks_of(PLATE_GLYPH).collect();
        vents.extend(
            plates
                .iter()
                .enumerate()
                .map(|(i, &p)| Vent::of(VentKind::Plate, seat(p), i as f32 * VENT_STAGGER_PHASE)),
        );
        let echoes: Vec<Vec3> = run.level.marks_of(ECHO_PLATE_GLYPH).collect();
        if !echoes.is_empty() {
            let mid = echoes.iter().fold(Vec3::ZERO, |a, &p| a + p) / echoes.len() as f32;
            vents.extend(echoes.iter().enumerate().map(|(i, &p)| {
                let mut v = Vent::of(VentKind::Plate, seat(p), i as f32 * VENT_STAGGER_PHASE);
                let far = mid - (p - mid) * crate::tuning::PLATE_ECHO_FAR;
                v.echo = Some(vec3(far.x, v.pos.y, far.z));
                v
            }));
        }
        // 줄 판(0384 결): 멈춰 선 채 문지기의 당김을 기다린다.
        vents.extend(
            run.level
                .marks_of(ROPE_PLATE_GLYPH)
                .map(|p| Vent::rope(seat(p))),
        );
        w.vents = vents;
        // 굴(0386 9절 5): 굴벌레의 터의 구멍들 — 땅 높이에 앉힌다.
        w.burrows = run.level.marks_of(BURROW_GLYPH).map(seat).collect();
        // 마른 뿌리 기둥(0390 7절): 사슴벌레의 터 — 막는 상자는 월드가 넣는다.
        let pillars: Vec<Vec3> = run.level.marks_of(SAP_GLYPH).map(seat).collect();
        // 굴벌레가 판 지름길(0386 9절 5): 이어진 칸을 덮는 상자 하나로 막아 둔다(열리면 `sync_tunnel`이 뺀다).
        run.tunnel = tunnel_box(run.level.marks_of(TUNNEL_GLYPH), ground);
        if let Some(b) = run.tunnel {
            w.obstacles.push(b);
        }
        // 당기는 뿌리(0386): 이어진 줄 칸 묶음마다 하나 — 마디의 땅 높이에 앉히고 박자를 엇갈린다(구멍과 같은 엇갈림).
        let roots: Vec<Vec3> = run.level.marks_of(ROOT_GLYPH).collect();
        let knots: Vec<Vec3> = run.level.marks_of(KNOT_GLYPH).collect();
        w.roots = root_strips(&roots, &knots)
            .into_iter()
            .enumerate()
            .map(|(i, (tail, knot, half))| {
                crate::world::roots::Root::new(
                    seat(tail),
                    seat(knot),
                    half,
                    i as f32 * VENT_STAGGER_PHASE,
                )
            })
            .collect();
        // 모인 실(0388): 구덩이 · 실벽 · 다리 · 매듭 — 막는 상자를 월드의 상자에 넣는다.
        w.seam = seam_of(&run.level, seat);
        // 물길(0390): 수문 · 물길 · 틈의 가시 — 처음에는 모두 닫혀 있다.
        w.sluices = channels::sluices_of(&run.level, seat);
        w.sync_seam();
        w.sync_sluices();
        w.raise_sap_pillars(pillars);
        // 기의 줄(0386 5절 — "들어서면 처음 한 번 끌려간다", Stage 6 QA): 줄이 있는 가장 앞 구역의 줄은 방랑자가 처음 곁에 들기를
        // 기다렸다가 예고부터 돈다 — 화로에서 얼마나 머물다 가든 처음 건널 때 끌린다.
        if let Some(first) = w.roots.iter().map(|r| run.zone_at(r.knot)).min() {
            for r in &mut w.roots {
                if run.zone_at(r.knot) == first && run.zone_at(r.knot) + 1 < def.zones.len() {
                    *r = r.clone().waiting();
                }
            }
        }
        // 쥔 것(0386 7절): 문지기 싸움터(마지막 구역)의 줄은 손가락이 하나씩 쥐었다 — 제 박자로 돌지 않고 손이 당길 때만 끈다.
        if crate::species::def(def.boss.1).behavior == crate::species::Behavior::Grasp {
            let mut n = 0u8;
            for r in &mut w.roots {
                if run.zone_at(r.knot) + 1 >= def.zones.len() {
                    *r = r.clone().held_by(n);
                    n += 1;
                }
            }
        }
        // 마지막 구역(문지기 싸움터)의 레일은 문지기 2단계에만 돈다(0208 6절).
        for c in &mut w.carts {
            c.boss = run.zone_at((c.a + c.b) * 0.5) + 1 >= def.zones.len();
            if c.boss {
                c.wait = crate::tuning::CART_WAIT;
            }
        }
        // 보스는 처음부터 잠든 채 성소에 있다(보인다 — 기대감).
        if let Some(p) = run.level.marks_of(def.boss.0).next() {
            let i = w.spawn(def.boss.1, p);
            w.enemies[i].state = EState::Dormant;
            run.keeper_home = Some((p, w.enemies[i].facing));
            run.boss = Some(i);
            // 다시 맺힌 매듭(0388 3절 · 7절): 다 끊기면 풀린 실이 싸움터 끝의 마른 뿌리(빈 자리에서 가장 가까운 것) 쪽으로 흘러간다.
            if crate::species::def(def.boss.1).behavior == crate::species::Behavior::Knot {
                w.knot.drift = run
                    .level
                    .props
                    .iter()
                    .filter(|q| q.kind == PropKind::Root)
                    .map(|q| q.pos)
                    .min_by(|a, b| a.distance(p).total_cmp(&b.distance(p)));
            }
        }
        // 서 있는 적(0113): 처음부터 제자리에. 문 장치 자리.
        run.lever = run.level.marks_of(LEVER_GLYPH).next();
        // 몸의 선행 자리(0386 8절).
        run.reach_spots = run
            .level
            .marks_of(REACH_GLYPH)
            .map(|p| (p, false))
            .collect();
        // 몸의 반응 자리(0388).
        run.bow_spots = run.level.marks_of(BOW_GLYPH).map(|p| (p, false)).collect();
        // 손을 내려다보는 자리(0392).
        run.hand_spots = run.level.marks_of(HAND_GLYPH).map(|p| (p, false)).collect();
        // 떼 마당(0244): 깨어난 자리·화로·주민·문지기 싸움터·길목에서 떨어진 가장 넓은 바닥.
        if def.horde.1 > 0 {
            let mut avoid: Vec<(Vec3, f32)> = vec![(run.level.player_start, HORDE_AWAY_START)];
            avoid.extend(run.rests.iter().map(|p| (*p, HORDE_AWAY_REST)));
            avoid.extend(run.folk.list.iter().map(|(_, p)| (*p, HORDE_AWAY_RESIDENT)));
            avoid.extend(run.level.marks_of(def.boss.0).map(|p| (p, HORDE_AWAY_BOSS)));
            // 기억의 자리(0392 9절 8)도 — 방 안은 아래의 `ok`가 통째로 거르고, 문 앞도 비킨다.
            avoid.extend(
                run.level
                    .marks_of(MEMORY_GLYPH)
                    .map(|p| (p, HORDE_AWAY_SPOT)),
            );
            // 필드 보스의 터(0270 D)도 비킨다 — 홀로 기다리는 자리에 떼를 세우지 않는다.
            avoid.extend(
                run.level
                    .marks_of(FIELD_GLYPH)
                    .map(|p| (p, HORDE_AWAY_BOSS)),
            );
            for c in [LEVER_GLYPH, DOWN_GLYPH, UP_GLYPH, 'C', 'N'] {
                avoid.extend(run.level.marks_of(c).map(|p| (p, HORDE_AWAY_SPOT)));
            }
            avoid.extend(run.level.gate.map(|(_, c)| (c, HORDE_AWAY_SPOT)));
            // 울림판(0384)은 가르치는 자리 — 떼를 판 위 · 곁에 세우지 않는다.
            // 당기는 뿌리(0386)의 줄 · 마디도 — 떼가 줄 위에 서면 첫 끌림에 모두 마디로 몰린다.
            for c in [
                PLATE_GLYPH,
                ECHO_PLATE_GLYPH,
                ROPE_PLATE_GLYPH,
                ROOT_GLYPH,
                KNOT_GLYPH,
                TUNNEL_GLYPH,
                // 모인 실(0388)의 벽 · 쓰러질 띠 · 매듭 곁도 — 떼가 띠에 서면 첫 벽에 모두 깔린다.
                THREAD_WALL_GLYPH,
                LANE_FLOOR_GLYPH,
                SEAM_KNOT_GLYPH,
                // 물길(0390)의 틈 · 손잡이 곁도 — 첫 가시가 물러나는 자리를 떼가 막지 않게.
                channels::THORN_GLYPH,
                channels::POST_GLYPH,
            ] {
                avoid.extend(run.level.marks_of(c).map(|p| (p, HORDE_AWAY_SPOT)));
            }
            // 모인 실의 구덩이(0388): 칸은 지도로는 걸을 수 있는 바닥이고 막는 것은 월드의 상자라, 마당이 그 위에 서면 무리가
            // 구덩이 안에 갇혔다(Stage 7 · 9 QA). 다리가 눕는 칸도 같다 — 내려앉으면 열린다.
            avoid.extend(w.seam.pits.iter().map(|p| (*p, HORDE_AWAY_PIT)));
            let last = def.zones.len().saturating_sub(1);
            let zone_of = |p: Vec3| run.zone_at(p);
            for (center, spots) in
                run.level
                    .horde_yards(HORDE_YARDS, def.horde.1, HORDE_APART, &avoid, |p| {
                        // 기억의 자리(0392 9절 8)에도 떼를 세우지 않는다 — 홀로 엎드린 방이다.
                        zone_of(p) < last && run.memory_ground(p).is_none()
                    })
            {
                let from = run.horde_at.len();
                run.horde_at.extend(spots);
                run.yards.push(Yard {
                    center,
                    spots: from..run.horde_at.len(),
                    ids: Vec::new(),
                    taken: false,
                });
            }
        }
        if def.waves.is_empty() {
            run.populate(&mut w);
            run.objective = Some(def.obj_explore);
        }
        // 문 장치도 물결도 없는 지역(0118)은 처음부터 문이 열린 단계. 문이 지름길인 지역(0208)도 — 문은 `set_gate`가 닫아 둔다.
        // 서막 숲(0262)은 입구 단계 그대로 — 문도 싸움터도 없다(문 앞 단계는 마지막 구역에서 문지기를 깨운다).
        if !def.prologue && ((run.lever.is_none() && def.waves.is_empty()) || def.shortcut) {
            run.phase = Phase::GateOpen;
            run.set_gate(&mut w, false);
            run.objective = Some(def.obj_gate);
        }
        run.lamps.spots = run.lamp_spots(&w);
        run.lamps.laid = vec![0; run.rests.len()];
        (run, w)
    }

    /// 등불 자리(0402): 화로마다 셋 — 같은 버튼을 쓰는 것 · 길목 · 바닥의 장치와 겹치지 않게.
    fn lamp_spots(&self, w: &World) -> Vec<Vec<Vec3>> {
        let mut avoid: Vec<(Vec3, f32)> = Vec::new();
        avoid.extend(self.chest.at.iter().map(|p| (*p, CHEST_REACH)));
        avoid.extend(self.stones.iter().map(|p| (*p, STONE_REACH)));
        avoid.extend(self.hidden.list.iter().map(|h| (h.0, FIND_REACH)));
        let talk = crate::residents::TALK_RANGE;
        avoid.extend(self.folk.list.iter().map(|(_, p)| (*p, talk)));
        avoid.extend(self.lever.map(|p| (p, LEVER_REACH)));
        let posts = w.sluices.list.iter().flat_map(|s| &s.posts);
        avoid.extend(posts.map(|p| (*p, LEVER_REACH)));
        avoid.extend(w.vents.iter().map(|v| (v.pos, v.kind.reach())));
        // 길목(내려가는 · 오르는 길, 숲 끝)과 막힌 듯 보이지 않는 바닥의 것(구덩이 · 레일 · 당기는 줄 · 물).
        avoid.extend(
            [self.down_at, self.up_at, self.exit_at]
                .into_iter()
                .flatten()
                .map(|p| (p, 1.5)),
        );
        avoid.extend(w.seam.pits.iter().map(|p| (*p, 1.5)));
        for c in [
            RAIL_GLYPH,
            ROOT_GLYPH,
            KNOT_GLYPH,
            TUNNEL_GLYPH,
            LANE_FLOOR_GLYPH,
        ] {
            avoid.extend(self.level.marks_of(c).map(|p| (p, 1.0)));
        }
        avoid.extend(self.level.waters().into_iter().map(|p| (p, 0.7)));
        lamps::spots(&self.level, &w.obstacles, &self.rests, &avoid)
    }

    /// 기록에서 등불을 채운다(0402): `laid(화로)` = 그 화로에 지금까지 놓은 수.
    pub fn set_lamps(&mut self, open: bool, laid: impl Fn(usize) -> u32) {
        self.lamps.open = open;
        for (h, n) in self.lamps.laid.iter_mut().enumerate() {
            *n = laid(h);
        }
    }

    /// 내려가는 길 앞에서 물었는데 가지 않기로 했다(0342): 표지에서 한 번 벗어나야 다시 밟힌다(닿았을 때와 같은 규칙).
    pub fn disarm_passage(&mut self) {
        self.passage_armed = false;
    }

    /// 위 지역에서 내려와 닿았다(0118): 시작 이야기 없이 시작 자리(`P`)에, 이름 카드.
    pub fn arrive_from_above(&mut self, w: &mut World) {
        self.intro = 0.0;
        self.first_card = true;
        self.passage_armed = false;
        let p = self.level.player_start;
        w.player.pos = p;
        w.player.prev = p;
        w.player.facing = std::f32::consts::PI;
        self.zone = self.zone_at(p);
        self.card = Some((self.def.name, CARD_TIME));
    }

    /// 서막 숲에서 왔다(0262 "성소에 들다"): 시작 이야기·구역 카드 없이(이름은 장면이 보인다) 입구 폐허 남쪽 가장자리(`A`)에서
    /// 북쪽(성소 쪽)을 본다. 표지가 없는 지도면 시작 자리.
    pub fn arrive_from_prologue(&mut self, w: &mut World) {
        self.intro = 0.0;
        self.first_card = true;
        self.passage_armed = false;
        let p = self
            .level
            .marks_of(ARRIVE_GLYPH)
            .next()
            .unwrap_or(self.level.player_start);
        w.player.pos = p;
        w.player.prev = p;
        w.player.facing = std::f32::consts::PI;
        self.zone = self.zone_at(p);
    }

    /// 서막 숲에서 쓰러졌다(0262 — 쉼터가 없다): 깨어난 자리에서 가득 찬 채 다시 선다. 서 있는 적도 다시.
    fn respawn_at_start(&mut self, w: &mut World) {
        w.lingers.clear();
        w.pools.clear();
        w.clouds.clear();
        // 뿌리 구멍(0381)이 이번 고리에 친 적의 번호 — 마당이 다시 서면 번호가 바뀐다.
        for v in &mut w.vents {
            v.hit.clear();
        }
        w.shards.clear();
        // 방랑자가 놓거나 던진 것도(0278 고침 — 쉬기 전 · 쓰러지기 전에 던진 수류탄 · 신성한 빛 · 마당이 다시 선 뒤에 터지거나 남았다).
        w.clear_placed();
        w.lock = None;
        w.hitstop = 0.0;
        let full = w.stats.max_stamina();
        let charges = w.cast_charges();
        let pl = &mut w.player;
        pl.pos = self.level.player_start;
        pl.prev = pl.pos;
        pl.vel = Vec3::ZERO;
        pl.state = PState::Idle;
        pl.air = 0.0;
        pl.hurt.left = 1.0;
        // 지난 싸움의 몸에 붙은 덤(몰아치기 · 되울림 · 칼바람 · 흐르는 걸음)은 쓰러지면 끝난다(0364).
        pl.skill.end_fight_buffs();
        pl.hp = pl.max_hp;
        pl.flask = pl.flask_max;
        pl.ranged.mana = charges;
        pl.stamina = full;
        self.populate(w);
        self.zone = self.zone_at(w.player.pos);
        self.card = Some((|s| s.respawned, CARD_TIME));
    }

    /// 아래 지역에서 올라왔다(0118): 이 판에 이긴 문지기는 없고 바닥 길은 열린 채, 바닥 길 곁(남쪽)에 선다.
    pub fn arrive_from_below(&mut self, w: &mut World) {
        self.intro = 0.0;
        self.first_card = true;
        self.open_down(w);
        self.passage_armed = false;
        if let Some(d) = self.down_at {
            let p = d + vec3(0.0, 0.0, PASSAGE_ARM - 0.4);
            w.player.pos = p;
            w.player.prev = p;
            w.player.facing = 0.0;
        }
        self.zone = self.zone_at(w.player.pos);
        self.card = Some((self.def.zones[self.zone].0, CARD_TIME));
    }

    /// 이 판에 이 지역 문지기를 이겼다(0118): 문지기를 지우고 문을 열고 바닥 길 단계로.
    pub fn open_down(&mut self, w: &mut World) {
        self.down_open = true;
        self.drop_keeper(w);
        self.boss = None;
        self.core = None;
        self.phase = Phase::Down;
        self.objective = Some(|s| s.obj_descend);
        self.set_gate(w, false);
    }

    /// 문지기를 월드에서 지운다(필드 보스 0270 D는 남는다). 뒤의 적 번호가 당겨지니 적 번호를 든 것을 모두 같이 당긴다 — 안 그러면
    /// 핵을 거둔 뒤 엘리트의 번호가 옆의 적을 가리켜, 그 적이 쓰러질 때 엘리트가 쓰러진 것으로 셌다. 떼 마당의 무리(0310)·물결·
    /// 수레에 탄 것(0347)·락온 · 걸어 둔 종 · 스킬이 기억하는 적(0364)도 같다: 마당 번호가 옆의 적을 가리키면 남은 마당의 무더기가 엉뚱한 적이 쓰러질 때 터지거나 안 터졌다.
    fn drop_keeper(&mut self, w: &mut World) {
        let keeper = |e: &crate::enemy::Enemy| e.boss && !e.field;
        let gone: Vec<usize> = (0..w.enemies.len())
            .filter(|&i| keeper(&w.enemies[i]))
            .collect();
        if gone.is_empty() {
            return;
        }
        w.enemies.retain(|e| !keeper(e));
        // 지운 뒤의 번호: 지운 적은 None, 나머지는 앞에서 지운 수만큼 당긴다.
        let moved =
            |i: usize| (!gone.contains(&i)).then(|| i - gone.iter().filter(|g| **g < i).count());
        let remap = |ids: &mut Vec<usize>| *ids = ids.iter().filter_map(|&i| moved(i)).collect();
        self.elite_ids = std::mem::take(&mut self.elite_ids)
            .into_iter()
            .filter_map(|(i, id)| moved(i).map(|n| (n, id)))
            .collect();
        for y in &mut self.yards {
            remap(&mut y.ids);
        }
        remap(&mut self.wave_ids);
        // 월드가 든 적 번호(수레 · 락온 · 걸어 둔 종 · 스킬이 기억하는 적 · 종 조각)는 월드가 한 곳에서 당긴다(0364).
        w.reindex_enemies(moved);
    }

    /// 문지기만 남기고 다른 적을 지운다(문지기는 번호 0) — 필드 보스(0270 D)도 지운다: 다시 세울지는 `populate`가 정한다.
    fn keep_keeper(&mut self, w: &mut World) {
        w.enemies.retain(|e| e.boss && !e.field);
        self.boss = (!w.enemies.is_empty()).then_some(0);
    }

    fn zone_at(&self, p: Vec3) -> usize {
        let row = self.level.row_of(p);
        let mut z = 0;
        for (i, (_, edge)) in self.def.zones.iter().enumerate() {
            if row < *edge as f32 {
                z = i;
            }
        }
        z
    }

    /// 문 없는 성소를 떠났나(0359): 문이 닫혀 막는 성소는 떠날 수 없다. 문이 없거나 열린 채인 성소(떠난 마을 · 잔뿌리의 정원 ·
    /// 승강대를 연 갱도)는 필드 보스의 터 안이거나, 구역이 성소가 아니고 문지기 자리에서 보통 적의 끈(`LEASH_RANGE`)보다 멀면
    /// 떠난 것이다 — 싸우다 입구 밖으로 한 번 구른 것으로 문지기가 돌아서지 않게.
    fn left_open_sanctum(&self, w: &World) -> bool {
        let walled = self.gate_closed && self.level.gate.is_some();
        let p = w.player.pos;
        let far = self.keeper_home.is_none_or(|(h, _)| {
            vec3(p.x - h.x, 0.0, p.z - h.z).length() > crate::tuning::LEASH_RANGE
        });
        !walled && (self.on_field_ground(p) || (self.zone_at(p) + 1 < self.def.zones.len() && far))
    }

    /// 방랑자가 열린 성소를 떠나면(0359 — 사장 2026-12-09 집 진 집게와 싸우는데 깨진 종지기가 와서 때렸다: "보스 둘이랑 같이
    /// 싸우다니") 문지기는 쫓지 않는다: 제자리로 돌아가(돌아가는 동안 체력이 차고 맞지 않는다 — 다른 적의 돌아감과 같다 0338) 다시
    /// 잠든다(`settle_keeper`). 성소에 다시 들어서면 처음처럼 깬다. 필드 보스가 제 터를 지키는 것(0270 D)의 짝.
    fn keeper_goes_home(&mut self, w: &mut World) {
        if let (Some(b), Some(home)) = (
            self.boss.and_then(|i| w.enemies.get_mut(i)),
            self.keeper_home,
        ) {
            b.waking = false;
            if b.alive() {
                b.home = Some(home);
                // 끈은 성소가 대신한다 — 월드의 끈(`LEASH_RANGE`)으로 도중에 그만두지 않게.
                b.leash = f32::INFINITY;
                b.give_up();
            }
        }
        if w.lock.is_some_and(|l| Some(l) == self.boss) {
            w.lock = None;
        }
        self.set_gate(w, false);
        self.phase = Phase::GateOpen;
        self.objective = Some(self.def.obj_gate);
    }

    /// 돌아간 문지기가 제자리에 닿아 서면(`Idle`) 다시 잠든다(0359) — 서서 기다리는 적처럼 보고 덤비지 않게.
    fn settle_keeper(&mut self, w: &mut World) {
        if let Some(b) = self.boss.and_then(|i| w.enemies.get_mut(i)) {
            if b.state == EState::Idle {
                b.state = EState::Dormant;
                b.home = None;
                b.leash = crate::tuning::LEASH_RANGE;
            }
        }
    }

    /// 필드 보스의 터 안인가(0349): 터는 길 밖이다 — 그 안에서는 구역이 넘어가지 않는다(구역은 줄로 세는데, 떠난 마을의 터는
    /// 종탑 터와 같은 줄에 있다: 터에 든다고 "종탑 터" 카드가 뜨거나 종지기가 깨면 안 된다). 구역은 길에서만 넘어간다.
    pub fn on_field_ground(&self, p: Vec3) -> bool {
        self.field.ground.is_some_and(|(x0, x1, z0, z1)| {
            self.level
                .cell_of(p)
                .is_some_and(|(x, z)| (x0..=x1).contains(&x) && (z0..=z1).contains(&z))
        }) || self.memory_ground(p).is_some()
    }

    fn set_gate(&mut self, w: &mut World, closed: bool) {
        // 지름길 문(0208 승강대): 장치를 당겨야만 열리고, 연 뒤에는 닫히지 않는다 — 단계가 바라는 것과 상관없이.
        let closed = if self.def.shortcut {
            !self.gate_opened
        } else {
            closed
        };
        if closed == self.gate_closed {
            return;
        }
        self.gate_closed = closed;
        if let Some((g, _)) = self.level.gate {
            if closed {
                w.obstacles.push(g);
            } else {
                w.obstacles.retain(|o| *o != g);
            }
        }
    }

    fn spawn_wave(&mut self, w: &mut World, n: usize) {
        self.wave_ids.clear();
        self.elite_ids.clear();
        if let Some(list) = self.def.waves.get(n) {
            for (mark, kind) in list.iter() {
                let spots: Vec<Vec3> = self.level.marks_of(*mark).collect();
                for p in spots {
                    let i = w.spawn(*kind, p);
                    w.enemies[i].set_tier(self.def.tier);
                    self.wave_ids.push(i);
                }
            }
        }
    }

    /// 서 있는 적을 세운다(0113): 보스 말고 모두 지우고 표대로 제자리에 — 엘리트는 이 판에 쓰러뜨리지 않은 것만.
    /// 시작할 때와 화로에서 쉴 때(쓰러져 다시 설 때 포함, 소울 화톳불).
    fn populate(&mut self, w: &mut World) {
        if !self.def.waves.is_empty() {
            return;
        }
        self.keep_keeper(w);
        w.lock = None;
        w.lingers.clear();
        w.pools.clear();
        w.clouds.clear();
        // 뿌리 구멍(0381)이 이번 고리에 친 적의 번호 — 마당이 다시 서면 번호가 바뀐다.
        for v in &mut w.vents {
            v.hit.clear();
        }
        w.shards.clear();
        // 방랑자가 놓거나 던진 것도(0278 고침 — 쉬기 전 · 쓰러지기 전에 던진 수류탄 · 신성한 빛 · 마당이 다시 선 뒤에 터지거나 남았다).
        w.clear_placed();
        self.elite_ids.clear();
        // 바라보는 쪽은 자리마다 정해진 값(자리로 섞는다) — 늘어선 적이 한 쪽만 보지 않게.
        let face = |p: Vec3| {
            let h = (p.x * 12.9898 + p.z * 78.233).sin_d() * 43758.547;
            (h - h.floor()) * std::f32::consts::TAU
        };
        for &(mark, kind) in self.def.spawns {
            let spots: Vec<Vec3> = self.level.marks_of(mark).collect();
            for p in spots {
                let i = w.spawn(kind, p);
                w.enemies[i].set_tier(self.def.tier);
                w.enemies[i].place(face(p));
                w.enemies[i].docile = self.def.docile.contains(&mark);
                if self.def.prologue {
                    w.enemies[i].leash = crate::tuning::PROLOGUE_LEASH;
                }
                // 엮인 잔재(0386): 표지 하나에 셋 — 선 것이 가운데, 양옆에 둘을 더 세워 엮는다(적 목록 끝에 붙는다).
                if crate::species::def(kind).behavior == crate::species::Behavior::Bound {
                    w.spawn_bound(i);
                }
                // 뿌리 들쥐(0386 6절): 곁의 뿌리줄에 앉힌다(표지는 줄 곁 — 비키는 쪽이 그 쪽).
                if crate::species::def(kind).behavior == crate::species::Behavior::Scurry {
                    w.seat_rat(i);
                }
                // 실 거미(0388 6절): 곁의 실(실벽 · 다리)에 앉힌다.
                if crate::species::def(kind).behavior == crate::species::Behavior::Climb {
                    w.seat_spider(i);
                }
            }
        }
        // 떼 마당(0244): 한 등급 아래의 잡몹을 몰아 — 화로에서 쉬면 다시 선다(다른 서 있는 적과 같다). 0310: 가운데의 잔불
        // 무더기 쪽을 보고 선다(둘러앉은 무리로 읽히게).
        let (kinds, _) = self.def.horde;
        if !kinds.is_empty() {
            for y in &mut self.yards {
                y.ids.clear();
                for k in y.spots.clone() {
                    let p = self.horde_at[k];
                    let i = w.spawn(kinds[k % kinds.len()], p);
                    w.enemies[i].set_tier(self.def.tier.saturating_sub(1).max(1));
                    let to = y.center - p;
                    w.enemies[i].place(if to.length() > 0.1 {
                        to.x.atan2_d(to.z)
                    } else {
                        face(p)
                    });
                    y.ids.push(i);
                }
            }
        }
        for (k, &(mark, kind, affix, also)) in self.def.elites.iter().enumerate() {
            if self.elites_down.contains(&k) {
                continue;
            }
            if let Some(p) = self.level.marks_of(mark).next() {
                let i = w.spawn(kind, p);
                w.enemies[i].set_tier(self.def.tier);
                w.enemies[i].make_elite(affix);
                if let Some(also) = also {
                    w.enemies[i].make_elite(also);
                }
                w.enemies[i].place(face(p));
                self.elite_ids.push((i, elite_id(self.def.find_prefix, k)));
            }
        }
        // 필드 보스(0270 D): 이 판에 쓰러뜨리지 않았으면 제 터에 엎드려 기다린다 — 쉬면 처음부터(가득 차 엎드린 채). 맨 끝에
        // 세운다(지울 때 다른 적의 번호가 밀리지 않게).
        if let (Some(f), false) = (&self.def.field, self.field.down) {
            if let Some(p) = self.level.marks_of(FIELD_GLYPH).next() {
                let i = w.spawn(f.kind, p);
                // 소리 삼키는 달팽이(0384)는 곁의 울림판 가운데에 앉아 엎드린다 — 엎드린 자리가 앉을 자리다.
                if crate::species::def(f.kind).behavior == crate::species::Behavior::Snail {
                    w.seat_on_plate(i);
                }
                w.enemies[i].lie_in_wait(f.face);
            }
        }
        self.field.waking = false;
        // 기억의 자리(0392 9절 8): 이 판에 이기지 않은 기억은 제 방에 엎드려 기다린다 — 쉬면 처음부터.
        self.stand_memories(w);
        self.mount_riders(w);
    }

    /// 광차 탄 것(0347)을 수레에 태운다: 뒤집힌 수레를 다시 세우고(쉬면 마당이 다시 선다), 세운 탄 것마다 가장 가까운 빈 수레에 —
    /// 문지기 터의 수레는 아니다. 수레가 모자라면 남은 것은 제 발로 선다(되풀이꾼과 같다).
    fn mount_riders(&self, w: &mut World) {
        for c in &mut w.carts {
            if c.tipped() {
                c.wait = crate::tuning::CART_WAIT;
            }
            c.tip = 0.0;
            c.rider = None;
            c.hit.clear();
        }
        for i in 0..w.enemies.len() {
            if w.enemies[i].kind != Kind::Cartrider || !w.enemies[i].alive() {
                continue;
            }
            let at = w.enemies[i].pos;
            let flat = |p: Vec3| vec3(p.x - at.x, 0.0, p.z - at.z).length();
            let near = w
                .carts
                .iter()
                .enumerate()
                .filter(|(_, c)| !c.boss && c.rider.is_none())
                .map(|(k, c)| (k, flat(c.a).min(flat(c.b))))
                .filter(|&(_, d)| d <= RIDER_REACH)
                .min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((k, _)) = near {
                w.mount(k, i);
            }
        }
    }

    /// 필드 보스(0270 D)를 지켜본다: 일어나기 시작하면 카드, 쓰러지면 한 번 — 처음이면 잔불 `FIELD_FIRST_EMBERS`를 더 흩고
    /// 앱에 알린다(기록·떨굼).
    fn tick_field(&mut self, w: &mut World) {
        let Some(f) = &self.def.field else { return };
        // 기억의 자리의 기억(0392 9절 8)은 필드 보스의 길을 빌릴 뿐 필드 보스가 아니다.
        let Some(e) = w.enemies.iter().find(|e| e.field && e.memory.is_none()) else {
            return;
        };
        if e.waking && !self.field.waking {
            self.card = Some((f.wakes, CARD_TIME));
            self.field.woke = true;
        }
        self.field.waking = e.waking;
        if e.alive() || self.field.down {
            return;
        }
        let pos = e.pos;
        self.field.down = true;
        let first = !self.field.beaten;
        self.field.loot = Some((pos, first));
        if first {
            self.field.beaten = true;
            let seed = (self.time * 1000.0) as u32 ^ 0xf1e1_d0ff;
            w.drops.extend(crate::ember::scatter(
                pos,
                crate::tuning::FIELD_FIRST_EMBERS,
                seed,
            ));
        }
    }

    /// 떼 마당의 무리가 다 쓰러졌나(0310): 그 판에 아직 무더기가 있으면 터뜨린다 — 잔불을 흩고 앱에 알린다(기록 · 아이템).
    /// 쫓아 나가 다른 데서 쓰러져도 무리는 무리다(세운 번호로 센다).
    fn tick_yards(&mut self, w: &mut World) {
        for (k, y) in self.yards.iter_mut().enumerate() {
            if y.taken
                || y.ids.is_empty()
                || y.ids
                    .iter()
                    .any(|&i| w.enemies.get(i).is_some_and(|e| e.alive()))
            {
                continue;
            }
            y.taken = true;
            let seed = (self.time * 1000.0) as u32 ^ 0x40a2_d000 ^ k as u32;
            w.drops.extend(crate::ember::scatter(
                y.center,
                crate::tuning::HORDE_HOARD_EMBERS,
                seed,
            ));
            self.hoard_loot.push((k, y.center));
        }
    }

    /// 이번 틱에 거둔 잔불 무더기(0310): (마당 번호, 자리) — 앱이 한 번 가져가 기록하고 아이템을 굴린다.
    pub fn take_hoards(&mut self) -> Vec<(usize, Vec3)> {
        std::mem::take(&mut self.hoard_loot)
    }

    /// 이 판에 이미 거둔 무더기(0310 — 지역을 떠났다 오거나 이어 할 때 앱이 알린다, 마당마다 한 비트): 다시 고이지 않는다.
    pub fn set_hoards_taken(&mut self, mask: u32) {
        for (k, y) in self.yards.iter_mut().enumerate() {
            y.taken = mask >> k & 1 == 1;
        }
    }

    /// 아직 고여 있는 무더기의 잔불 조각(그림만 — 줍지 않는다): 가운데에 낮은 더미로 쌓여 천천히 숨 쉰다.
    pub fn hoard_motes(&self, time: f32) -> Vec<crate::ember::Ember> {
        let mut out = Vec::new();
        for y in self.yards.iter().filter(|y| !y.taken) {
            for j in 0..HOARD_MOTES {
                // 세 겹: 안쪽일수록 높게(낮은 더미), 바깥 겹은 바닥에 흩어진 것.
                let ring = (j % 3) as f32;
                let a = j as f32 * 2.399 + y.center.x * 0.7;
                let r = 0.15 + 0.3 * ring;
                let bob = 0.05 * (time * 2.2 + j as f32).sin_d();
                out.push(crate::ember::Ember {
                    pos: y.center
                        + vec3(
                            a.cos_d() * r,
                            0.15 + 0.2 * (2.0 - ring) + bob,
                            a.sin_d() * r,
                        ),
                    vel: Vec3::ZERO,
                    age: 0.0,
                    value: 0,
                    pulled: false,
                });
            }
        }
        out
    }

    /// 이번 틱에 쓰러진 필드 보스(0270 D): (쓰러진 자리, 기록에서 처음인가) — 앱이 한 번 가져가 기록하고 떨군다.
    pub fn take_field_down(&mut self) -> Option<(Vec3, bool)> {
        self.field.loot.take()
    }

    /// 이번 틱에 필드 보스가 일어나기 시작했나(0270 D) — 앱이 한 번 가져가 낮은 땅울림을 낸다(종은 울리지 않는다).
    pub fn take_field_woke(&mut self) -> bool {
        std::mem::take(&mut self.field.woke)
    }

    /// 기록의 필드 보스(0270 D): 이미 쓰러뜨린 적 있으면 처음의 덤·확정 떨굼은 없다.
    pub fn set_field_beaten(&mut self, beaten: bool) {
        self.field.beaten = beaten;
    }

    /// 이 판에 이미 쓰러뜨린 필드 보스(0270 D — 지역을 떠났다 오거나 이어 할 때 앱이 알린다): 다시 서지 않는다.
    pub fn set_field_down(&mut self, w: &mut World) {
        self.field.down = true;
        w.enemies.retain(|e| !e.field || e.memory.is_some());
        self.sync_tunnel(w);
    }

    /// 굴벌레가 판 지름길(0386 9절 5 — 지도 `I`)을 맞춘다: 필드 보스를 기록에서 쓰러뜨린 적이 있거나(`set_field_beaten` — 판을 넘어
    /// 남는다, 기록 `fields`) 이 판에 쓰러뜨렸으면 막는 상자를 뺀다. 한 번 열리면 닫지 않는다. 틱마다 부른다(앱이 기록을 알린 다음
    /// 틱에 열린다).
    pub fn sync_tunnel(&mut self, w: &mut World) {
        if self.tunnel_open || !(self.field.beaten || self.field.down) {
            return;
        }
        let Some(b) = self.tunnel else { return };
        self.tunnel_open = true;
        w.obstacles.retain(|o| *o != b);
    }

    /// 싸우는 중인 필드 보스(0270 D — 일어나는 중부터 쓰러질 때까지, 제자리로 돌아가는 중은 아니다).
    fn field_fight<'a>(&self, w: &'a World) -> Option<&'a crate::enemy::Enemy> {
        w.enemies.iter().find(|e| {
            // 잠긴 뱀장어(0352)는 맞지 않아도 싸움 중이다 — 띠가 잠길 때마다 꺼지지 않는다.
            e.field
                && e.alive()
                && (e.waking || e.submerged() || (e.active() && e.state != EState::Return))
        })
    }

    /// 기록의 문(0113): 이미 열었으면 처음부터 열린 채(지름길).
    pub fn set_gate_opened(&mut self, w: &mut World, open: bool) {
        if !open || self.gate_opened {
            return;
        }
        self.gate_opened = true;
        if self.phase == Phase::Entrance {
            self.phase = Phase::GateOpen;
            self.objective = Some(self.def.obj_gate);
        }
        self.set_gate(w, false);
    }

    /// 이번 틱에 처음 문을 열었다(0113) — 앱이 한 번 가져가 기록에.
    pub fn take_pulled(&mut self) -> bool {
        std::mem::take(&mut self.pulled)
    }

    /// 이번 틱에 몸의 선행(0386 8절)이 왔다 — 앱이 한 번 가져가 손을 뻗는 몸짓을 튼다.
    pub fn take_reach(&mut self) -> bool {
        std::mem::take(&mut self.reach_now)
    }

    /// 이번 틱에 몸의 반응(0388)이 왔다 — 앱이 한 번 가져가 고개를 들었다 숙이는 몸짓을 튼다.
    pub fn take_bow(&mut self) -> bool {
        std::mem::take(&mut self.bow_now)
    }

    /// 이번 틱에 손을 내려다본다(0392 7절) — 앱이 한 번 가져가 시계를 튼다(`gaze::hand`).
    pub fn take_hand(&mut self) -> bool {
        std::mem::take(&mut self.hand_now)
    }

    /// 이번 틱에 처음 흐르는 물을 보기 시작했다(0390 8절) — 앱이 한 번 가져가 고개로 따라 보게 한다.
    pub fn take_watch(&mut self) -> bool {
        std::mem::take(&mut self.watch_now)
    }

    /// 이번 틱에 수문의 손잡이를 당겼다 — 앱이 한 번 가져가 당기는 몸짓을 튼다.
    pub fn take_tug(&mut self) -> bool {
        std::mem::take(&mut self.tug)
    }

    pub fn take_gate_new(&mut self) -> bool {
        std::mem::take(&mut self.gate_new)
    }

    /// 쓰러진 엘리트(0112): 처음이면 잔불 `ELITE_FIRST_EMBERS`를 더 흩고 앱에 알린다(기록·알림).
    fn tick_elites(&mut self, w: &mut World) {
        let mut down = Vec::new();
        self.elite_ids.retain(|(i, id)| match w.enemies.get(*i) {
            Some(e) if e.alive() => true,
            Some(e) => {
                down.push((e.pos, id.clone()));
                false
            }
            None => false,
        });
        for (pos, id) in down {
            let first = !self.beaten.contains(&id);
            if let Some(k) =
                (0..self.def.elites.len()).find(|&k| elite_id(self.def.find_prefix, k) == id)
            {
                self.elites_down.push(k);
                self.elite_loot.push((k, pos, first));
            }
            if self.beaten.contains(&id) {
                continue;
            }
            let seed = (self.time * 1000.0) as u32 ^ 0x5eed_e11e;
            w.drops.extend(crate::ember::scatter(
                pos,
                crate::tuning::ELITE_FIRST_EMBERS,
                seed,
            ));
            self.beaten.push(id.clone());
            self.elite_new.push(id);
        }
    }

    /// 쓰러진 잡몹(0291): 월드가 이 틱에 쓰러뜨린 것 가운데 엘리트 · 보스 · 해치지 않는 것 · 갈라져 나온 작은 것(0341)이 아닌 것.
    /// 서막 숲은 떨구지 않는다.
    fn tick_mobs(&mut self, w: &World) {
        if self.def.prologue {
            return;
        }
        self.mob_loot.extend(w.fallen().iter().filter_map(|&i| {
            let e = w.enemies.get(i)?;
            (!e.boss && e.elite.is_none() && !e.brood && !e.harmless()).then_some((i, e.pos))
        }));
    }

    /// 이번 틱에 쓰러진 잡몹들(0291 — 월드의 적 번호, 자리): 앱이 한 번 가져가 확률로 아이템을 떨군다.
    pub fn take_mobs_down(&mut self) -> Vec<(usize, Vec3)> {
        std::mem::take(&mut self.mob_loot)
    }

    /// 이번 틱에 쓰러진 엘리트들(표의 자리 — 처음이든 아니든, 0223 V4c): 앱이 한 번 가져가 여벌을 준다.
    pub fn take_elites_down(&mut self) -> Vec<(usize, Vec3, bool)> {
        std::mem::take(&mut self.elite_loot)
    }

    /// 이번 틱에 처음 쓰러뜨린 엘리트들(0112, 한 틱에 여럿 — 수류탄) — 앱이 한 번 가져가 기록·알림에.
    pub fn take_elites_new(&mut self) -> Vec<String> {
        std::mem::take(&mut self.elite_new)
    }

    /// 기록의 쓰러뜨린 엘리트들(처음 덤은 한 번만).
    pub fn set_beaten(&mut self, ids: &[String]) {
        self.beaten = ids.to_vec();
    }

    fn alive_in_wave(&self, w: &World) -> usize {
        self.wave_ids
            .iter()
            .filter(|&&i| w.enemies.get(i).is_some_and(|e| e.alive()))
            .count()
    }

    /// 한 틱(월드 틱 뒤). 구역 카드·물결·문·보스·핵을 진행한다.
    pub fn tick(&mut self, w: &mut World, dt: f32) -> StageOut {
        self.time += dt;
        self.tick_elites(w);
        self.tick_mobs(w);
        self.tick_field(w);
        self.tick_memories(w);
        self.sync_tunnel(w);
        self.tick_yards(w);
        if !self.hold_intro {
            self.intro = (self.intro - dt).max(0.0);
        }
        if let Some((tr, t)) = self.card.filter(|_| !self.hold_card) {
            self.card = (t > dt).then_some((tr, t - dt));
        }
        if self.gate_closed {
            self.gate_open = (self.gate_open - dt).max(0.0);
        } else {
            self.gate_open = (self.gate_open + dt).min(GATE_OPEN_TIME);
        }
        self.since_rest = (self.since_rest + dt).min(f32::MAX);
        if w.player.hp <= 0 {
            // 서막 숲(0262)은 쉼터가 없다 — 깨어난 자리에서 다시.
            if self.def.prologue {
                self.respawn_at_start(w);
                return StageOut::Respawned;
            }
            // 쉼터에서 쉰 적이 있으면 거기서 다시(0032) — 없으면 끝.
            return match self.rest_at {
                Some((i, back)) => {
                    self.respawn(w, i, back);
                    StageOut::Respawned
                }
                None => StageOut::Defeated,
            };
        }
        // 쉼터(0032): 곁이면 "쉬기", 깨어 있는 적이 가까우면 막는다.
        let pp = w.player.pos;
        // 몸의 선행(0386 8절): 처음 그 자리 곁에 가만히 서면 한 번.
        let still = matches!(w.player.state, crate::world::PState::Idle)
            && w.player.pos.distance(w.player.prev) < 1e-4;
        if reach_due(&mut self.reach_spots, pp, still) {
            self.reach_now = true;
        }
        // 몸의 반응(0388): 빈 자리의 문 앞에 처음 가만히 서면 한 번.
        if reach_due(&mut self.bow_spots, pp, still) {
            self.bow_now = true;
        }
        // 몸의 반응(0392 7절): 곧은 뿌리가 처음 보이는 자리에 처음 가만히 서면 한 번 제 손을 내려다본다.
        if reach_due(&mut self.hand_spots, pp, still) {
            self.hand_now = true;
        }
        // 물을 따라 보기(0390 8절): 이 판에 처음, 물머리가 아직 나아가는 동안 가만히 서 있으면 한 번.
        if !self.watched && still && w.water_moving() {
            self.watched = true;
            self.watch_now = true;
        }
        // 내려가는 길·오르는 길(0118): 표지에서 한 번 벗어나야 다시 밟힌다.
        let flat = |a: Vec3| vec2(a.x - pp.x, a.z - pp.z).length();
        let near = |at: Option<Vec3>| at.is_some_and(|a| flat(a) <= PASSAGE_REACH);
        if !self.passage_armed
            && [self.down_at, self.up_at]
                .iter()
                .flatten()
                .all(|&a| flat(a) >= PASSAGE_ARM)
        {
            self.passage_armed = true;
        }
        self.scan_interactions(w, pp, dt);
        self.apply_interaction(w, pp);
        // 구역 카드: 시작 이야기가 끝나면 첫 구역, 그다음은 새 구역에 처음 들어설 때. 필드 보스의 터 안에서는 지금 구역 그대로(0349).
        let z = if self.on_field_ground(w.player.pos) {
            self.zone
        } else {
            self.zone_at(w.player.pos)
        };
        if !self.first_card && self.intro <= 0.0 {
            self.first_card = true;
            self.card = Some((self.def.zones[self.zone].0, CARD_TIME));
        }
        if z > self.zone {
            self.zone = z;
            // 엔딩 뒤의 숲(0392 3절 6)은 구역 카드도 없다.
            if !self.epilogue {
                self.card = Some((self.def.zones[z].0, CARD_TIME));
            }
        }
        // 서막 숲 끝(0262): 표지를 밟으면 성소로. 표지 줄을 넘어 아치 쪽으로 가도(2026-11-23 사장 "입장하려 할 때 트리거 안 되고
        // 지나가는 스팟이 있음" — 아치 앞 마당이 넓어 표지 둘레를 비껴 아치를 지날 수 있었다).
        let past_mark = |e: Vec3| pp.z <= e.z && (pp.x - e.x).abs() <= EXIT_SPAN;
        if self.def.prologue
            && self
                .exit_at
                .is_some_and(|e| flat(e) <= EXIT_REACH || past_mark(e))
        {
            return StageOut::Onward;
        }
        match self.phase {
            // 물결 스테이지(시험·기믹)만 둘째 구역에 들어서면 물결 — 서 있는 적 스테이지는 문 장치가 문을 연다(0113).
            Phase::Entrance => {
                if z >= 1 && !self.def.waves.is_empty() {
                    self.phase = Phase::Waves(0);
                    self.spawn_wave(w, 0);
                    self.objective = Some(self.def.obj_waves);
                }
            }
            Phase::Waves(n) => {
                if self.alive_in_wave(w) <= WAVE_LEFT && n + 1 < self.def.waves.len() {
                    let keep: Vec<usize> = self.wave_ids.clone();
                    self.phase = Phase::Waves(n + 1);
                    self.spawn_wave(w, n + 1);
                    self.wave_ids.extend(keep);
                } else if self.alive_in_wave(w) == 0 {
                    self.phase = Phase::GateOpen;
                    self.set_gate(w, false);
                    self.objective = Some(self.def.obj_gate);
                }
            }
            Phase::GateOpen => {
                self.settle_keeper(w);
                // 마지막 구역(성소)에 들어서면. 필드 보스의 터에서는 아니다(0359 — 터 안의 `z`는 지금까지 닿은 구역이라 성소에
                // 한 번 들었던 뒤에는 터에 서도 성소로 셌다).
                if z + 1 >= self.def.zones.len() && !self.on_field_ground(w.player.pos) {
                    // 문이 닫히고 문지기가 깨어난다(플레이어가 문 안으로 다 들어온 뒤 닫는다).
                    let inside = self.def.shortcut
                        || self
                            .level
                            .gate
                            .is_none_or(|(g, _)| w.player.pos.z < g.min.z - 0.8);
                    if inside {
                        self.set_gate(w, true);
                        // 성소에 쫓아온 필드 보스는 제 터로 돌아간다(0359 — 보스 둘과 한꺼번에 싸우지 않는다).
                        for e in w.enemies.iter_mut() {
                            if e.field && e.alive() && matches!(e.state, EState::Chase) {
                                e.give_up();
                            }
                        }
                        // 깨어나는 동안에도 락온에는 잡힌다(0149).
                        if let Some(b) = self.boss.and_then(|i| w.enemies.get_mut(i)) {
                            b.waking = true;
                        }
                        self.phase = Phase::Waking(0.0);
                        self.objective = None;
                        self.card = Some((self.def.boss_wakes, WAKE_TIME + 1.0));
                    }
                }
            }
            Phase::Waking(_) if self.left_open_sanctum(w) => self.keeper_goes_home(w),
            Phase::Waking(t) => {
                if t + dt >= WAKE_TIME {
                    if let Some(b) = self.boss.and_then(|i| w.enemies.get_mut(i)) {
                        b.state = EState::Chase;
                        b.waking = false;
                    }
                    self.phase = Phase::Duel;
                } else {
                    self.phase = Phase::Waking(t + dt);
                }
            }
            Phase::Duel if self.left_open_sanctum(w) => self.keeper_goes_home(w),
            Phase::Duel => {
                let dead = self
                    .boss
                    .and_then(|i| w.enemies.get(i))
                    .is_none_or(|b| !b.alive());
                if dead && self.keeper_released(w) {
                    // 놓인 실(0392 5절)은 핵도 떨굼도 남기지 않는다 — 거둘 것이 아니라 풀어 준 것이다. 판은 여기서 끝난다.
                    self.phase = Phase::Cleared;
                    w.lock = None;
                    self.core = None;
                    self.objective = None;
                    return StageOut::LetGo;
                }
                if dead {
                    self.boss_down = self.boss.and_then(|i| w.enemies.get(i)).map(|b| b.pos);
                    self.phase = Phase::Core;
                    w.lock = None;
                    // 마른 우물(0390 7절 끝)의 핵은 쓰러진 자리가 아니라 우물가에 선다 — 거두는 사람이 우물 바닥을 보게.
                    self.core = self.boss_down.map(|p| w.well_side(p).unwrap_or(p));
                    self.objective = Some(self.def.obj_core);
                }
            }
            Phase::Core => {
                // 처음 이긴 문지기의 핵은 손을 뻗으면 스스로 다가온다(lore CANON, 0101·0105) — 그다음부터는 평소대로 거둔다.
                if let (Some(c), true) = (self.core.as_mut(), self.first_core) {
                    let to = vec3(w.player.pos.x - c.x, 0.0, w.player.pos.z - c.z);
                    let d = to.length();
                    if d <= CORE_DRAW && d > 1e-3 {
                        *c += to / d * (CORE_DRAW_SPEED * dt).min(d);
                    }
                }
                if let Some(c) = self.core {
                    let d = vec2(c.x - w.player.pos.x, c.z - w.player.pos.z).length();
                    if d <= CORE_REACH {
                        // 아래 지역이 있으면 바닥 길이 열린다(0118) — 판은 이어진다.
                        if self.down_at.is_some() {
                            self.open_down(w);
                            // 문지기가 길 위에 쓰러지면 핵을 거둔 다음 틱에 곧장 내려갔다 — 길에서 한 번 벗어났다
                            // 다시 밟아야 내려간다(쉬고 일어난 자리 · 길을 고르다 닫은 자리와 같은 규칙).
                            self.passage_armed = false;
                            self.card = Some((|s| s.card_way_down, CARD_TIME));
                            return StageOut::CoreTaken;
                        }
                        self.phase = Phase::Cleared;
                        self.objective = None;
                        return StageOut::Cleared;
                    }
                }
            }
            Phase::Down => {
                if self.passage_armed && near(self.down_at) {
                    return StageOut::Descend;
                }
            }
            Phase::Cleared => return StageOut::Cleared,
        }
        // 오르는 길(0118): 문지기와 싸우는 동안 말고는 언제나.
        if self.passage_armed
            && near(self.up_at)
            && !matches!(self.phase, Phase::Waking(_) | Phase::Duel)
        {
            return StageOut::Ascend;
        }
        StageOut::Playing
    }

    /// 쉬기(0032): 체력·등잔·스태미나 가득, 이 쉼터가 다시 일어설 곳. 되돌아갈 단계 = 지금(물결 중이면 물결 전부터).
    fn rest(&mut self, w: &mut World, i: usize) {
        let full = w.stats.max_stamina();
        // RB 칸은 든 무기의 수만큼(0274 ⑥ — 완드는 다섯).
        let charges = w.cast_charges();
        let pl = &mut w.player;
        pl.hp = pl.max_hp;
        pl.flask = pl.flask_max;
        pl.ranged.mana = charges;
        pl.stamina = full;
        let back = match self.phase {
            Phase::Entrance | Phase::Waves(_) => Phase::Entrance,
            _ => Phase::GateOpen,
        };
        self.rest_at = Some((i, back));
        // 화로에서 쉬면 서 있는 적이 다시 선다(0113, 소울 화톳불 — 엘리트·보스 빼고).
        self.populate(w);
        self.since_rest = 0.0;
        self.card = Some((|s| s.rested, 2.4));
    }

    /// 쓰러진 뒤 쉼터에서 다시(0032): 플레이어는 쉼터 곁에 가득 찬 채로, 진행은 쉬던 때로 — 물결은 처음부터(뜰에 들어서면
    /// 다시 온다), 문지기는 잠든 채 가득. 문지기만 남기고 다른 적은 지운다(문지기는 시작할 때 처음 세워 번호 0).
    fn respawn(&mut self, w: &mut World, i: usize, back: Phase) {
        let at = self.rests[i];
        // 이 판에 이긴 문지기는 다시 서지 않는다(0118).
        if self.down_open {
            self.drop_keeper(w);
        }
        // 기록의 문(0113)이 열려 있으면 문 앞 단계로.
        let back = if self.gate_opened {
            Phase::GateOpen
        } else {
            back
        };
        self.keep_keeper(w);
        // 문지기는 처음 세운 것과 같게 새로 세운다(0364 — 칸을 하나씩 되돌리면 새 칸이 빠진다: 권양지기의 사슬 끊음 · 돌아가는 길의
        // 제자리와 끈이 다시 선 문지기에 남아 재도전이 3단계로 시작했다). 번호는 그대로 0.
        if let (Some(b), Some(home)) = (self.boss, self.level.marks_of(self.def.boss.0).next()) {
            let mut e = crate::enemy::Enemy::new(w.enemies[b].kind, home);
            e.state = EState::Dormant;
            w.enemies[b] = e;
        }
        self.wave_ids.clear();
        self.elite_ids.clear();
        w.lingers.clear();
        w.pools.clear();
        w.clouds.clear();
        // 뿌리 구멍(0381)이 이번 고리에 친 적의 번호 — 마당이 다시 서면 번호가 바뀐다.
        for v in &mut w.vents {
            v.hit.clear();
        }
        w.shards.clear();
        // 방랑자가 놓거나 던진 것도(0278 고침 — 쉬기 전 · 쓰러지기 전에 던진 수류탄 · 신성한 빛 · 마당이 다시 선 뒤에 터지거나 남았다).
        w.clear_placed();
        w.lock = None;
        w.hitstop = 0.0;
        let pl = &mut w.player;
        pl.pos = at + vec3(0.0, 0.0, 1.4);
        pl.prev = pl.pos;
        pl.vel = Vec3::ZERO;
        pl.state = PState::Idle;
        pl.air = 0.0;
        pl.hurt.left = 1.0;
        // 지난 싸움의 몸에 붙은 덤(몰아치기 · 되울림 · 칼바람 · 흐르는 걸음)은 쓰러지면 끝난다(0364).
        pl.skill.end_fight_buffs();
        self.rest(w, i);
        self.since_rest = f32::MAX;
        match back {
            Phase::Entrance => {
                self.phase = Phase::Entrance;
                self.set_gate(w, true);
                self.objective = self.def.waves.is_empty().then_some(self.def.obj_explore);
            }
            _ => {
                self.phase = Phase::GateOpen;
                self.set_gate(w, false);
                self.objective = Some(self.def.obj_gate);
            }
        }
        self.rest_at = Some((i, back));
        self.zone = self.zone_at(w.player.pos);
        self.core = None;
        if self.down_open {
            self.open_down(w);
        }
        self.passage_armed = false;
        self.card = Some((|s| s.respawned, CARD_TIME));
    }

    /// 이번 틱에 말 건 주민(0122) — 앱이 한 번 가져간다.
    /// 이번 틱까지 도감에 새로 본 이름(0130).
    pub fn take_codex(&mut self) -> Vec<String> {
        std::mem::take(&mut self.codex_new)
    }

    /// 이번 틱에 읽은 새긴 돌(0129 — 앱이 글 판을 띄운다).
    pub fn take_read(&mut self) -> Option<usize> {
        self.read.take()
    }

    pub fn take_talked(&mut self) -> Option<usize> {
        self.folk.talked.take()
    }

    /// 이 판에 처음 본 주민들(0122) — 앱이 한 번 가져가 기록에.
    pub fn take_residents_seen(&mut self) -> Vec<usize> {
        std::mem::take(&mut self.folk.seen_new)
    }

    /// 깨어난 자리의 화로를 끈다(0171 — 아직 불을 붙인 적 없는 기록의 첫 지역): 시작 자리에서 가장 가까운 쉼터.
    pub fn chill_hearth(&mut self) {
        let from = self.level.player_start;
        self.level.cold = self
            .rests
            .iter()
            .copied()
            .min_by(|a, b| a.distance(from).total_cmp(&b.distance(from)));
    }

    /// 이번 틱에 꺼진 화로에 불이 붙었나(0171) — 앱이 한 번 가져간다.
    pub fn take_kindled(&mut self) -> bool {
        std::mem::take(&mut self.kindled)
    }

    /// 이번 틱에 등불을 놓은 화로(0402) — 앱이 한 번 가져가 기록 · 소리 · 불티.
    pub fn take_lamp(&mut self) -> Option<usize> {
        self.lamps.placed.take()
    }

    /// 이번 틱에 쉬었나(0064 M4) — 앱이 한 번 가져가 화로 가게를 연다(쓰러진 뒤 다시 서는 것은 아니다).
    pub fn take_rested(&mut self) -> bool {
        std::mem::take(&mut self.rested)
    }

    /// 이번 틱에 연 상자(0064 M3) — 앱이 한 번 가져가 여는 소리를 낸다(0131부터 얻는 것은 주울 때 — `take_looted`).
    pub fn take_opened(&mut self) -> Option<usize> {
        self.chest.opened.take()
    }

    /// 이번 틱에 주운 떨어진 아이템의 상자 번호(0131) — 앱이 그 상자의 것을 주고 기록한다.
    /// 깨어난 자리 곁에 검을 놓는다(0220 — 앱이 그 기록이 아직 검이 없을 때만 부른다). 곧바로 주울 수 있다.
    pub fn lay_start_sword(&mut self) {
        let at = self.level.player_start + START_SWORD_AT;
        if !self.drops.iter().any(|d| d.1 == START_SWORD) {
            self.drops.push((at, START_SWORD, DROP_SETTLE));
        }
    }

    pub fn take_looted(&mut self) -> Option<usize> {
        self.looted.take()
    }

    /// 아이템을 바닥에 떨군다(0226): 엘리트가 쓰러진 자리·핵을 거둔 자리·방랑자가 내려놓은 발치(`wait` — 한 번 곁을 떠나야
    /// 줍는다). 떨어지는 동안(`DROP_SETTLE`)은 줍지 못한다. 같은 자리에 겹치면 옆으로 비킨다. 높이는 부른 쪽이 땅에 맞춘다.
    pub fn drop_item(&mut self, at: Vec3, item: crate::items::Item, wait: bool) {
        let n = self
            .item_drops
            .iter()
            .filter(|d| vec2(d.pos.x - at.x, d.pos.z - at.z).length() < DROP_APART * 3.0)
            .count();
        let pos = if n == 0 {
            at
        } else {
            at + crate::det::turn_y(Vec3::X, n as f32 * 2.4) * DROP_APART
        };
        self.item_drops.push(ItemDrop {
            pos,
            item,
            age: 0.0,
            wait,
        });
        self.item_serial = self.item_serial.wrapping_add(1);
    }

    /// 기록에서 되놓는다(0226 — 이어하기·지역에 다시 들어설 때): 이미 내려앉은 채, 그 자리 그대로.
    pub fn lay_item(&mut self, pos: Vec3, item: crate::items::Item) {
        self.item_drops.push(ItemDrop {
            pos,
            item,
            age: DROP_SETTLE,
            wait: false,
        });
    }

    /// 이번 틱에 주운 아이템(0226)과 그 자리 — 앱이 한 번 가져가 가방에 넣는다.
    pub fn take_item(&mut self) -> Option<(crate::items::Item, Vec3)> {
        let item = self.taken.take()?;
        Some((item, self.taken_at.take().unwrap_or_default()))
    }

    /// 이 판의 문지기가 쓰러진 것이 아니라 놓였나(0392 5절 — 놓지 못한 실의 마디 넷이 다 펴졌다): 핵을 남기지 않는다.
    fn keeper_released(&self, w: &World) -> bool {
        self.boss
            .and_then(|i| w.enemies.get(i))
            .is_some_and(|b| b.taproot() && b.released())
    }

    /// 이번 틱에 쓰러진 문지기의 자리(0226) — 앱이 한 번 가져가 그 곁에 떨굼을 놓는다.
    pub fn take_boss_down(&mut self) -> Option<Vec3> {
        self.boss_down.take()
    }

    /// 이 판에 떨어뜨린 아이템 수(떨굼의 씨앗에).
    pub fn item_serial(&self) -> u32 {
        self.item_serial
    }

    /// 이번 틱에 주운 숨은 물건(0105): (종류, 기록 이름) — 앱이 한 번 가져가 기록·능력치에.
    pub fn take_picked(&mut self) -> Option<(Find, String)> {
        let i = self.hidden.picked.take()?;
        self.hidden.list.get(i).map(|(_, k, id)| (*k, id.clone()))
    }

    /// 기록의 주운 숨은 물건들(판을 넘어 없다).
    pub fn set_found(&mut self, ids: &[String]) {
        for (i, (_, _, id)) in self.hidden.list.iter().enumerate() {
            if ids.contains(id) {
                self.hidden.found[i] = true;
            }
        }
    }

    /// 기록의 연 상자들(판을 넘어 비어 있다).
    pub fn set_opened(&mut self, opened: &[u32]) {
        for &i in opened {
            if let Some(o) = self.chest.open.get_mut(i as usize) {
                *o = true;
            }
        }
    }

    /// 기록할 판 안의 자리(0064 M2): 마지막으로 쉰 쉼터와 되돌아갈 단계. 쉰 적이 없으면 없다(다음은 입구부터).
    pub fn run_at(&self) -> Option<crate::save::RunAt> {
        self.rest_at.map(|(i, back)| crate::save::RunAt {
            rest: i,
            gate_open: back != Phase::Entrance || self.gate_opened,
            ..Default::default()
        })
    }

    /// 이어하기(0064 M2): 시작 이야기 없이 기록의 쉼터에서 다시 선다 — 쓰러진 뒤 다시 서는 것과 같은 규칙(0032),
    /// 글만 "쉬었다". 기록의 쉼터 번호가 지도에 없으면(지도가 바뀌었다) 입구부터.
    pub fn resume(&mut self, w: &mut World, at: crate::save::RunAt) {
        if at.rest >= self.rests.len() {
            return;
        }
        self.intro = 0.0;
        self.first_card = true;
        // 옛 기록(물결 시절, 0113 전): 판 안의 "문이 열렸다"는 이제 기록의 문 — 한 번 옮겨 둔다.
        if at.gate_open && !self.gate_opened && self.def.waves.is_empty() {
            self.gate_opened = true;
            self.gate_new = true;
        }
        let back = if at.gate_open || self.gate_opened {
            Phase::GateOpen
        } else {
            Phase::Entrance
        };
        self.respawn(w, at.rest, back);
        self.card = Some((self.def.zones[self.zone].0, CARD_TIME));
    }

    /// 개발: 물결·서 있는 적을 건너뛰고 문 앞으로(문이 열린 채) — 보스만 다시 볼 때. 보스 말고는 지운다(0113 — 문 앞 가시짐승이 바로 덮쳤다).
    #[cfg(feature = "dev")]
    pub fn dev_skip_to_gate(&mut self, w: &mut World) {
        self.keep_keeper(w);
        // 지운 적의 번호를 들고 있던 칸도 비운다(0392 — 광차 탄 것이 있는 지역에서 수레가 없는 번호를 짚어 멈췄다. `populate`와 같은 칸).
        for v in &mut w.vents {
            v.hit.clear();
        }
        w.shards.clear();
        self.mount_riders(w);
        self.elite_ids.clear();
        w.lock = None;
        self.intro = 0.0;
        self.first_card = true;
        self.phase = Phase::GateOpen;
        self.objective = Some(self.def.obj_gate);
        self.set_gate(w, false);
        if let Some((g, _)) = self.level.gate {
            w.player.pos = vec3(g.center().x, 0.0, g.max.z + 4.0);
            w.player.prev = w.player.pos;
        }
        self.zone = self.def.zones.len().saturating_sub(2);
    }

    /// 개발 창: 가장 앞(남쪽) 수문의 손잡이 곁에 선다(0390 — 물이 흐르고 가시가 물러나는 것을 바로 본다).
    #[cfg(feature = "dev")]
    pub fn dev_stand_at_first_post(&mut self, w: &mut World) {
        let posts = w.sluices.list.iter().flat_map(|s| s.posts.iter().copied());
        if let Some(p) = posts.max_by(|a, b| a.z.total_cmp(&b.z)) {
            w.player.pos = p + vec3(0.0, 0.0, 1.0);
            w.player.prev = w.player.pos;
            self.intro = 0.0;
        }
    }

    /// 개발 창: 문지기가 막 쓰러진 싸움터(0390 7절 끝 — 핵을 거두는 순간을 바로 본다). 방랑자는 핵 남쪽 조금 떨어져 선다.
    #[cfg(feature = "dev")]
    pub fn dev_fell_keeper(&mut self, w: &mut World) {
        self.dev_skip_to_gate(w);
        self.phase = Phase::Duel;
        let Some(b) = self.boss.and_then(|i| w.enemies.get_mut(i)) else {
            return;
        };
        b.hp = 0;
        b.state = EState::Dead;
        let at = b.pos;
        w.player.pos = w.well_side(at).unwrap_or(at) + vec3(0.0, 0.0, 5.0);
        w.player.prev = w.player.pos;
    }

    /// 개발 창: 놓지 못한 실의 마지막 가닥(0392 5절 — 넷이 다 펴진 싸움터). 문은 닫히고 뿌리는 깨어 있고, 방랑자는 뿌리 남쪽에
    /// 선다 — 서 있으면 가닥이 와서 쥔다.
    #[cfg(feature = "dev")]
    pub fn dev_last_strand(&mut self, w: &mut World) {
        self.dev_skip_to_gate(w);
        self.set_gate(w, true);
        self.phase = Phase::Duel;
        self.objective = None;
        let Some(b) = self.boss.and_then(|i| w.enemies.get_mut(i)) else {
            return;
        };
        b.state = EState::Chase;
        b.waking = false;
        let at = b.pos;
        w.player.pos = at + vec3(0.0, 0.0, 9.0);
        w.player.prev = w.player.pos;
        for k in 0..crate::tuning::HOLD_KNOTS as u8 {
            w.hold_unfold(k);
        }
    }

    /// 체력 띠를 띄울 보스(깨어나는 중부터 쓰러질 때까지): 문지기, 아니면 싸우는 중인 필드 보스(0270 D).
    pub fn bar_boss<'a>(&self, w: &'a World) -> Option<&'a crate::enemy::Enemy> {
        match self.phase {
            Phase::Waking(_) | Phase::Duel => self.boss.and_then(|i| w.enemies.get(i)),
            _ => None,
        }
        .or_else(|| self.field_fight(w))
    }

    /// 보스 체력 띠를 띄울까 — (남은 체력의 몫, 2단계인가).
    pub fn boss_bar(&self, w: &World) -> Option<(f32, bool)> {
        self.bar_boss(w)
            .map(|b| (b.hp.max(0) as f32 / b.max_hp as f32, b.roused))
    }

    /// 지금 가야 할 곳(0060 W1 길 안내): 문이 열렸으면 문, 핵이 남았으면 핵. 싸우는 동안·입구 길은 없음 — 그때는 바깥에서
    /// 얹은 갈 곳(`guide`, 0170 — 튜토리얼의 쉼터)이 있으면 그것.
    /// 렌더는 여기에 호박색 빛기둥을, HUD는 화면 밖이면 가장자리 화살을 그린다.
    pub fn goal(&self) -> Option<Vec3> {
        match self.phase {
            Phase::GateOpen => self.level.gate.map(|(_, c)| c),
            Phase::Core => self.core,
            Phase::Down => self.down_at,
            _ => None,
        }
        .or(self.guide)
    }

    /// 종소리가 들려오는 곳(0171 — 세계 법칙 D): 닫힌 문의 장치를 찾는 동안은 그 장치. 문이 열리면 갈 곳(`goal`)이 맡는다.
    pub fn bell_from(&self) -> Option<Vec3> {
        // 서막 숲(0262): 숲 끝의 표지 — 종소리를 따라 성소로 걸어 나온다.
        if self.epilogue {
            return None;
        }
        if self.def.prologue {
            return self.exit_at;
        }
        (self.phase == Phase::Entrance && !self.gate_opened)
            .then_some(self.lever)
            .flatten()
    }

    /// 문지기가 깨어나는 진행(0..1, 렌더의 `wake` 동작). 깨어나기 전 0, 다 깨면 1.
    pub fn wake_progress(&self) -> f32 {
        match self.phase {
            Phase::Entrance | Phase::Waves(_) | Phase::GateOpen => 0.0,
            Phase::Waking(t) => (t / WAKE_TIME).clamp(0.0, 1.0),
            _ => 1.0,
        }
    }
}

#[cfg(test)]
mod economy;
#[cfg(test)]
mod tests;
