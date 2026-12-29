//! 개발 화면 글(0080, 사장 2026-11-07 "다 영어네..?"): 연구소(랩)·DEV 창. 0013은 개발 화면을 영어로 두었으나 사장이 한국어로 읽기를 원한다.
//! 한국어일 때 이 표, 영어일 때는 원래 글(랩 값은 `tuning.rs`의 이름 그대로 — 내보낸 줄과 같은 말).
//! 이 파일도 `src/i18n/` 안이라 글꼴 서브셋(`tools/fonts/subset_ui.py`)이 글자를 넣고, 글꼴 시험이 본다.
use super::{lang, Lang};

/// 한국어면 `ko`, 아니면 `en`.
pub fn d(ko: &'static str, en: &'static str) -> &'static str {
    match lang() {
        Lang::Ko => ko,
        Lang::En => en,
    }
}

/// 개발 화면 글 한 쌍(한국어, 영어). 숫자·이름은 `{0}`… + `super::fill`.
pub type Pair = (&'static str, &'static str);

pub const NO_B: Pair = ("A (B 없음)", "A (no B)");
pub const USING: Pair = ("쓰는 값", "using");
pub const STORE_B: Pair = ("지금 값을 B에 담기", "store current as B");
pub const EXPORT: Pair = ("콘솔로 내보내기", "export to console");
pub const RESET_ALL: Pair = ("모두 기본값으로", "reset all to defaults");
pub const NOTE_RESET: Pair = ("모든 값을 기본값으로 되돌림", "all values back to defaults");
pub const NOTE_STORED: Pair = ("지금 값을 B에 담음", "stored current values as slot B");
pub const NOTE_NO_B: Pair = (
    "아직 B가 없음(먼저 담기)",
    "no slot B yet (store one first)",
);
pub const NOTE_EXPORTED: Pair = (
    "콘솔로 내보냄(src/tuning.rs에 붙여 넣기)",
    "exported to console (paste into src/tuning.rs)",
);
pub const NOTE_USING: Pair = ("지금 {0} 값을 씀", "now using {0}");
pub const USING_D: Pair = (
    "A와 B 두 벌의 값을 오가며 견준다. 좌우나 확인으로 바꾼다. B는 먼저 담아야 생긴다.",
    "switch between two sets of values, A and B, to compare them. left/right or confirm. store B first.",
);
pub const STORE_B_D: Pair = (
    "지금 쓰는 값을 모두 B 벌에 담는다. 그 뒤 A로 돌아가 바꿔 보고 B와 견준다.",
    "copy every current value into set B. then go back to A, change things, and compare.",
);
pub const EXPORT_D: Pair = (
    "기본값과 다른 값을 src/tuning.rs에 붙여 넣을 줄로 콘솔에 찍는다.",
    "print every value that differs from its default to the console, as lines to paste into src/tuning.rs.",
);
pub const RESET_ALL_D: Pair = (
    "모든 묶음의 값을 기본값으로 되돌린다. B 벌은 그대로 남는다.",
    "put every value in every group back to its default. set B stays.",
);
pub const LAB_NOW: Pair = ("지금", "now");
pub const LAB_DEF: Pair = ("기본", "default");
pub const LAB_STEP: Pair = ("한 걸음", "step");
pub const LAB_CHANGED: Pair = ("기본값과 다름", "changed from default");
pub const LAB_FAST: Pair = ("홀드 + 좌우 ×10", "hold + left/right x10");
pub const LAB_RESET: Pair = ("기본값으로", "reset");
pub const LAB_COUNT: Pair = ("값 {0}개 · 바꾼 것 {1}", "{0} values · {1} changed");
pub const LAB_ALL_DEFAULT: Pair = ("모두 기본값 그대로다.", "everything is at its default.");
pub const LAB_GROUP_D: Pair = (
    "확인 = 이 묶음의 탭으로.",
    "confirm = go to this group's tab.",
);
pub const DEV_TITLE: Pair = ("개발", "DEV");
pub const DEV_ROW_D: Pair = (
    "개발 창을 연다 — 스테이지·시나리오·도구를 고른다.",
    "open the dev window: stages, scenarios, tools",
);
pub const TAB_TOOLS: Pair = ("도구", "tools");
pub const TAB_STAGE: Pair = ("스테이지", "stage");
pub const TAB_COMBAT: Pair = ("전투·적", "combat");
pub const TAB_PERF: Pair = ("성능", "perf");
pub const TAB_MOTION: Pair = ("모션", "motion");
pub const TAB_SKILLS: Pair = ("스킬", "skills");
pub const MOTION_START: Pair = ("모션 보기 — {0}", "motions: {0}");
pub const MOTION_NOTE: Pair = (
    "이 무기를 장착한 방랑자의 동작을 하나씩 인형으로 돌려 본다: 평타·강공격·패링·회피·맞음·스킬. 판정이 있는 동작은 시간 막대에 판정 구간이 호박색으로 보인다.",
    "plays each motion of the wanderer holding this weapon on the doll: hits, heavy, parry, dodge, hurt, skills. the hit window shows in amber on the time bar.",
);
pub const MOTION_TITLE: Pair = ("모션 — {0}", "motions: {0}");
pub const MOTION_HINT: Pair = (
    "위아래: 동작 · 좌우: 돌리기 · 확인: 빠르기 · 탭 넘기기: 무기 · 뒤로: 나가기",
    "up/down: motion · left/right: turn · confirm: speed · tabs: weapon · back: leave",
);
pub const MOTION_LEN: Pair = (
    "길이 {0}초 · 지금 {1}초 · 빠르기 {2}",
    "length {0}s · now {1}s · speed {2}",
);
pub const MOTION_HIT: Pair = ("판정 {0}~{1}초", "hit window {0}–{1}s");
pub const MOTION_NONE: Pair = (
    "모델에 이 동작이 없다(서기로 보인다)",
    "the model has no such motion (shows idle)",
);
pub const MOTION_PAUSED: Pair = ("멈춤", "paused");
/// 달리기 공격 줄(0202 — 콤보의 타와 같은 동작을 빌려도 줄을 따로 둔다): {0} = 빌린 동작의 이름.
pub const MOTION_DASH: Pair = ("달리기 공격 — {0}", "dash attack: {0}");
/// 방패 줄(0288 — 사장 2026-11-29 "모션에 방패도 없어"): 방패를 드는 무기에만, 인형은 방패를 든다.
pub const MOTION_SHIELD_BLOCK: Pair = ("방패: 막기", "shield: block");
pub const MOTION_SHIELD_RAM: Pair = ("방패: 들이받기", "shield: rush");
pub const MOTION_SHIELD_THROW: Pair = ("방패: 던지기", "shield: throw");
pub const DEV_HINT: Pair = (
    "좌우: 묶음 · 위아래: 고르기 · 확인: 시작 · 뒤로: 나가기",
    "left/right: group · up/down: pick · confirm: start · back: leave",
);
pub const ENTRANCE: Pair = ("첫 스테이지 입구부터", "stage 1 from the entrance");
pub const GATE: Pair = (
    "첫 스테이지 성소 문 앞(보스)",
    "stage 1 at the sanctum gate (boss)",
);
pub const VILLAGE: Pair = (
    "둘째 지역(떠난 마을) 어귀부터",
    "region 2 (village) from its edge",
);
pub const GARDEN: Pair = (
    "셋째 지역(잔뿌리의 정원) 어귀부터",
    "region 3 (rootlet garden) from its edge",
);
pub const WORKS: Pair = (
    "넷째 지역(작업층) 어귀부터",
    "region 4 (the workings) from its edge",
);
pub const RESONANCE: Pair = (
    "다섯째 지역(울림이 머무는 곳) 어귀부터",
    "region 5 (where the echo lingers) from its edge",
);
pub const INNER: Pair = (
    "여섯째 지역(뿌리의 안쪽) 어귀부터",
    "region 6 (the inner roots) from its edge",
);
pub const INNER_GATE: Pair = (
    "여섯째 지역(뿌리의 안쪽) 문 앞에서(쥔 것)",
    "region 6 (the inner roots) at the gate (the Grasp)",
);
pub const SEAT: Pair = (
    "지역 7(빈 자리) 어귀부터",
    "region 7 (the empty seat) from its edge",
);
pub const SEAT_GATE: Pair = (
    "지역 7(빈 자리) 문 앞에서(회색 문지기)",
    "region 7 (the empty seat) at the gate (grey warden)",
);
pub const THIRST: Pair = (
    "지역 8(목마른 뿌리) 어귀부터",
    "region 8 (the thirsty roots) from its edge",
);
pub const THIRST_GATE: Pair = (
    "지역 8(목마른 뿌리) 문 앞에서(회색 문지기)",
    "region 8 (the thirsty roots) at the gate (grey warden)",
);
pub const THIRST_CORE: Pair = (
    "지역 8(목마른 뿌리) 문지기가 쓰러진 뒤 우물가의 핵",
    "region 8 (the thirsty roots) the core by the well",
);
pub const THIRST_SLUICE: Pair = (
    "지역 8(목마른 뿌리) 첫 수문 앞에서",
    "region 8 (the thirsty roots) at the first sluice",
);
/// 받은 메시로 지은 소품 앞에 서는 줄(0394 — `Thing`의 차례).
pub const THING: [Pair; 5] = [
    (
        "물건: 레일 수레 곁(지역 4)",
        "prop: beside a rail cart (region 4)",
    ),
    (
        "물건: 지름길을 막은 흙 앞(지역 6)",
        "prop: at the dirt that blocks the shortcut (region 6)",
    ),
    (
        "물건: 실벽과 매듭 앞(지역 7)",
        "prop: at a thread wall and its knots (region 7)",
    ),
    (
        "물건: 수액 기둥 앞(지역 8)",
        "prop: at a sap pillar (region 8)",
    ),
    (
        "물건: 마른 우물 앞(지역 8)",
        "prop: at the dry well (region 8)",
    ),
];
pub const BELOW: Pair = (
    "지역 9(뿌리 아래) 어귀부터",
    "region 9 (below the roots) from its edge",
);
pub const BELOW_GRIP: Pair = (
    "지역 9(뿌리 아래) 마지막 가닥(마디 넷이 펴진 채 — 쥐었다 떼면 끝 장면)",
    "region 9 (below the roots) the last strand (all four knots open — hold, then let go for the ending)",
);
pub const BELOW_GATE: Pair = (
    "지역 9(뿌리 아래) 문 앞에서(회색 문지기)",
    "region 9 (below the roots) at the gate (grey warden)",
);
pub const BELOW_MEMORY: [Pair; 4] = [
    (
        "지역 9 기억의 자리 — 다시 맺힌 권양지기의 방 문 안쪽",
        "region 9 memory room - the retied winchkeeper, just inside the door",
    ),
    (
        "지역 9 기억의 자리 — 다시 맺힌 종지기의 방 문 안쪽",
        "region 9 memory room - the retied bellkeeper, just inside the door",
    ),
    (
        "지역 9 기억의 자리 — 다시 맺힌 이끼 문지기의 방 문 안쪽",
        "region 9 memory room - the retied moss warden, just inside the door",
    ),
    (
        "지역 9 기억의 자리 — 다시 맺힌 문지기의 방 문 안쪽",
        "region 9 memory room - the retied warden, just inside the door",
    ),
];
pub const BELOW_GATE_LOOSE: Pair = (
    "지역 9 문 앞에서 — 기억 하나를 이긴 판(첫 마디가 한 칸 풀려 선다)",
    "region 9 at the gate - one memory won this run (the first knot stands one hold loose)",
);
pub const PROLOGUE: Pair = (
    "서막(숲에서 깨어나 성소에 들기)부터",
    "prologue (wake in the wood, enter the sanctuary)",
);
pub const RESIDENTS: Pair = (
    "둘째 지역 주민 곁에서(말 걸기)",
    "region 2 beside a resident (talk)",
);
pub const STONES: Pair = (
    "둘째 지역 새긴 돌 곁에서(읽기)",
    "region 2 beside a carved stone (read)",
);
pub const CHEST: Pair = (
    "둘째 지역 상자 곁에서(떨어진 아이템)",
    "region 2 beside a chest (dropped loot)",
);
pub const WEAPON_CHEST: Pair = ("{1}의 상자 곁에서({0})", "beside the chest of {1} ({0})");
pub const WALL_CHEST: Pair = (
    "첫 지역 성벽길의 상자 곁에서(숫돌)",
    "region 1 beside the chest on the wall walk (a whetstone)",
);
pub const SHIELD_CHEST: Pair = (
    "첫 지역 뜰 남동쪽 단의 상자 곁에서(방패)",
    "region 1 beside the chest on the courtyard's southeast dais (a shield)",
);
pub const LAMPS: Pair = (
    "지역 7의 첫 화로 곁에서 — 등불 놓기(여섯째 문지기를 이긴 기록 · 잔불 280)",
    "region 7 beside the first hearth - leave lights (after the sixth keeper, 280 embers)",
);
pub const MERCHANT: Pair = (
    "첫 지역 상인 곁에서(말 걸기 = 사는 창)",
    "region 1 beside the merchant (talk = buy)",
);
pub const MERCHANT_GARDEN: Pair = (
    "셋째 지역 상인 곁에서(말 걸기 = 사는 창)",
    "region 3 beside the merchant (talk = buy)",
);
pub const WATER: Pair = (
    "셋째 지역 낮은터의 못 안에서(수면 · 물가 · 파문)",
    "region 3 in the pond of the low ground (surface, shore, ripples)",
);
pub const WATER_WORKS: Pair = (
    "넷째 지역 배수장의 웅덩이 안에서(수면 · 물가 · 파문)",
    "region 4 in the pool of the drain hall (surface, shore, ripples)",
);
pub const FIELD: Pair = (
    "첫 지역 필드 보스의 터에서(고요한 사슴)",
    "region 1 at the field boss's clearing (the Hushed Stag)",
);
pub const FIELD_VILLAGE: Pair = (
    "둘째 지역 필드 보스의 터에서(집 진 집게)",
    "region 2 at the field boss's lot (the Housebearer)",
);
pub const FIELD_GARDEN: Pair = (
    "셋째 지역 필드 보스의 터에서(씨앗 굴리기)",
    "region 3 at the field boss's clearing (the Seed Roller)",
);
pub const FIELD_WORKS: Pair = (
    "넷째 지역 필드 보스의 터에서(고인 물의 뱀장어)",
    "region 4 at the field boss's flooded room (the Eel of the Standing Water)",
);
pub const FIELD_INNER: Pair = (
    "여섯째 지역 필드 보스의 곁방에서(뿌리 뜯는 굴벌레)",
    "region 6 at the field boss's side room (the Root-Gnawing Borer)",
);
pub const FIELD_SEAT: Pair = (
    "지역 7(빈 자리) 필드 보스의 곁방에서(실 먹는 좀벌레)",
    "region 7 at the field boss's side room (the Thread-Eating Moth)",
);
pub const FIELD_THIRST: Pair = (
    "지역 8(목마른 뿌리) 필드 보스의 곁방에서(수액 찾는 사슴벌레)",
    "region 8 at the field boss's side room (the Sap-Seeking Stag Beetle)",
);
pub const HOARD: Pair = (
    "첫 지역 떼 마당 곁에서(잔불 무더기 · 둘러선 무리)",
    "region 1 beside a crowded yard (ember heap, the pack around it)",
);
pub const WAY_DOWN: Pair = (
    "첫 지역 내려가는 길 곁에서(깬 지역 건너뛰기)",
    "region 1 beside the way down (skipping beaten regions)",
);
pub const STAGE_NOTE: Pair = (
    "이 슬롯의 장신구·잔불로 진짜 스테이지를 돈다. 아무것도 저장하지 않는다.",
    "the real stage with this slot's charms and embers; nothing is saved",
);
pub const LAB_START: Pair = ("연구소(튜닝)", "lab (tuning)");
pub const LAB_NOTE: Pair = (
    "값을 바로 바꿔 본다. 메뉴의 설정 아래 연구소와 같은 창.",
    "change tuning live; same as the lab row under settings",
);
pub const TOAST_PROBE: Pair = ("알림 글(시험)", "toast (probe)");
pub const CREDITS_START: Pair = ("만든 이들(끝 장면 뒤)", "credits (after the ending)");
pub const CREDITS_NOTE: Pair = (
    "끝 장면 뒤에 흐르는 만든 이들을 처음부터. 끝나거나 건너뛰면 결과 화면. 설정의 만든 이들은 연 곳으로 돌아온다.",
    "the credits as after the ending; end or skip goes to the result screen",
);
pub const SKILLS_START: Pair = ("스킬 장착", "skill slots");
pub const SKILLS_NOTE: Pair = (
    "아레나에서 쓸 스킬 둘과 궁극기를 장착한다. 멈춤의 스킬 탭과 같다(슬롯 → 확인 → 장착).",
    "wear the two skills and the great skill for the arenas; the pause menu's skills screen (cell, confirm, wear)",
);
pub const SKILLS_MAX: Pair = ("스킬 다 올리기(켬/끔)", "max skills (on/off)");
pub const SKILLS_MAX_NOTE: Pair = (
    "모든 스킬과 궁극기를 최고 레벨로, 패시브 노드를 모두 열림으로. 켜져 있는 동안 스킬 장착 창에서 스킬마다 고르기(ㄱ·ㄴ)를 바꿀 수 있다. 다시 고르면 이 슬롯의 스킬 트리로 돌아간다. 저장하지 않는다. 지금: {0}",
    "every skill and great skill at max rank, every passive open; while on, the skill slots screen flips each skill's pick (A/B). pick again for this slot's board. nothing is saved. now: {0}",
);
pub const SKILLS_FLIP: Pair = ("고르기 바꾸기(ㄱ·ㄴ)", "flip all picks (A/B)");
pub const ARM: Pair = ("주무기 바꾸기", "change the main weapon");
pub const ARM_NOTE: Pair = (
    "지금: {0}. 고를 때마다 무기 표의 다음 무기를 주무기로 장착한다. 아레나와 스킬 장착이 이 무기로 선다. 방패는 아래 \"방패 장착\" 줄에서. 저장하지 않는다.",
    "now: {0}. each pick wields the next weapon in the table. Arenas and skill slots use it. The shield is the \"shield\" row below. nothing is saved.",
);
pub const ARM_SUB: Pair = ("보조무기 바꾸기", "change the off-hand weapon");
pub const ARM_SUB_NOTE: Pair = (
    "지금: {0}. 고를 때마다 아레나의 보조무기를 다음 것으로({1}). 보조무기를 장착하면 방패는 내린다. 저장하지 않는다.",
    "now: {0}. each pick slings the next off-hand weapon in the arena ({1}). Slinging one drops the shield. nothing is saved.",
);
pub const ARM_BARE: Pair = ("보조무기 비우기(켬/끔)", "empty the off hand (on/off)");
pub const ARM_BARE_NOTE: Pair = (
    "지금: {0}. 켜면 아레나의 보조무기 슬롯을 비워(보조무기와 방패를 내린다) 주무기의 보조무기 미장착 효과를 본다. 다시 고르면 끈다. 저장하지 않는다.",
    "now: {0}. on empties the arena's off-hand slot (no weapon, no shield) to show the held weapon's empty-hand way. pick again for off. nothing is saved.",
);
pub const ARM_BARE_ON: Pair = ("미장착", "empty");
pub const ARM_BARE_OFF: Pair = ("그대로", "as set");
pub const ARM_SHIELD: Pair = ("방패 장착(켬/끔)", "shield (on/off)");
pub const ARM_SHIELD_NOTE: Pair = (
    "지금: {0}. 고를 때마다 지금 주무기에 순례자의 방패를 들거나 내린다. 한손 무기만 방패를 든다. 방패를 들면 보조무기는 내린다. 저장하지 않는다.",
    "now: {0}. each pick puts the pilgrim's shield on or off for the held weapon. Only one-hand weapons take it. A shield drops the off-hand weapon. nothing is saved.",
);
pub const ARM_SHIELD_ON: Pair = ("방패를 들었다", "shield on");
pub const ARM_SHIELD_OFF: Pair = ("방패 없음", "no shield");
pub const ARM_SHIELD_NO: Pair = ("{0}: 방패를 들 수 없는 무기", "{0}: cannot take a shield");
pub const PERF_LINE: Pair = ("성능 줄 켬/끔", "perf line on/off");
pub const PERF_LINE_NOTE: Pair = (
    "화면 아래에 fps·cpu·프레임 시간·정점 수를 띄운다(F3과 같다). 연구소의 render.resident를 0·1로 바꿔 지형 상주를 견준다.",
    "show fps, cpu, frame time and vertices at the bottom (same as F3). Flip render.resident 0/1 in the lab to compare.",
);
pub const SKILLS_FLIP_NOTE: Pair = (
    "최고 레벨로 올린 스킬 트리의 고르기를 모두 ㄱ·ㄴ으로 뒤집는다(꺼져 있으면 켠다). 저장하지 않는다. 지금: {0}",
    "flips every pick on the maxed board (turns it on if off). nothing is saved. now: {0}",
);
pub const BOARD_SLOT: Pair = ("슬롯의 스킬 트리", "the slot's board");
pub const BOARD_MAX_A: Pair = ("최고 레벨 · 고르기 ㄱ", "max rank · pick A");
pub const BOARD_MAX_B: Pair = ("최고 레벨 · 고르기 ㄴ", "max rank · pick B");
pub const SCENARIO_NOTE: Pair = ("아레나에서 숫자 키 {0} · {1}", "key {0} in the arena · {1}");

/// 위의 쌍 전부(글꼴 시험·글자 미리 굽기 `i18n::dev_texts`).
pub const PAIRS: &[Pair] = &[
    NO_B,
    USING,
    STORE_B,
    EXPORT,
    RESET_ALL,
    NOTE_RESET,
    NOTE_STORED,
    NOTE_NO_B,
    NOTE_EXPORTED,
    NOTE_USING,
    USING_D,
    STORE_B_D,
    EXPORT_D,
    RESET_ALL_D,
    LAB_NOW,
    LAB_DEF,
    LAB_STEP,
    LAB_CHANGED,
    LAB_FAST,
    LAB_RESET,
    LAB_COUNT,
    LAB_ALL_DEFAULT,
    LAB_GROUP_D,
    DEV_TITLE,
    DEV_ROW_D,
    TAB_TOOLS,
    TAB_STAGE,
    TAB_COMBAT,
    TAB_PERF,
    TAB_MOTION,
    TAB_SKILLS,
    MOTION_START,
    MOTION_NOTE,
    MOTION_TITLE,
    MOTION_HINT,
    MOTION_LEN,
    MOTION_HIT,
    MOTION_NONE,
    MOTION_PAUSED,
    MOTION_DASH,
    DEV_HINT,
    ENTRANCE,
    GATE,
    VILLAGE,
    GARDEN,
    WORKS,
    RESONANCE,
    INNER,
    INNER_GATE,
    SEAT,
    SEAT_GATE,
    THIRST,
    THIRST_GATE,
    THIRST_SLUICE,
    THING[0],
    THING[1],
    THING[2],
    THING[3],
    THING[4],
    THIRST_CORE,
    BELOW,
    BELOW_GATE,
    BELOW_GRIP,
    BELOW_MEMORY[0],
    BELOW_MEMORY[1],
    BELOW_MEMORY[2],
    BELOW_MEMORY[3],
    BELOW_GATE_LOOSE,
    PROLOGUE,
    RESIDENTS,
    STONES,
    CHEST,
    WEAPON_CHEST,
    WALL_CHEST,
    SHIELD_CHEST,
    LAMPS,
    MERCHANT,
    MERCHANT_GARDEN,
    WATER,
    WATER_WORKS,
    FIELD,
    FIELD_INNER,
    FIELD_SEAT,
    FIELD_THIRST,
    HOARD,
    WAY_DOWN,
    STAGE_NOTE,
    LAB_START,
    LAB_NOTE,
    TOAST_PROBE,
    CREDITS_START,
    CREDITS_NOTE,
    SKILLS_START,
    SKILLS_NOTE,
    SKILLS_MAX,
    SKILLS_MAX_NOTE,
    SKILLS_FLIP,
    SKILLS_FLIP_NOTE,
    ARM,
    ARM_NOTE,
    ARM_SUB,
    ARM_SUB_NOTE,
    ARM_BARE,
    ARM_BARE_NOTE,
    ARM_BARE_ON,
    ARM_BARE_OFF,
    ARM_SHIELD,
    ARM_SHIELD_NOTE,
    ARM_SHIELD_ON,
    ARM_SHIELD_OFF,
    ARM_SHIELD_NO,
    MOTION_SHIELD_BLOCK,
    MOTION_SHIELD_RAM,
    MOTION_SHIELD_THROW,
    PERF_LINE,
    PERF_LINE_NOTE,
    BOARD_SLOT,
    BOARD_MAX_A,
    BOARD_MAX_B,
    SCENARIO_NOTE,
];

/// 모션 보기의 동작 이름(모델의 동작 이름 → 화면 이름). 표에 없으면 동작 이름 그대로.
pub const MOTION_LABELS: &[(&str, Pair)] = &[
    ("idle", ("서기", "idle")),
    ("idle_look", ("몸짓: 둘러보기", "fidget: look")),
    ("idle_shake", ("몸짓: 털기", "fidget: shake")),
    ("walk", ("걷기", "walk")),
    ("run", ("달리기", "run")),
    ("walk_back", ("뒷걸음(락온)", "walk back (lock-on)")),
    ("turn_l", ("땅 돌리기 왼쪽", "turn left")),
    ("turn_r", ("땅 돌리기 오른쪽", "turn right")),
    ("attack", ("평타 1", "hit 1")),
    ("attack2", ("평타 2", "hit 2")),
    ("attack3", ("평타 3", "hit 3")),
    (
        "sword_dash",
        ("검: 달리며 올려 베기", "sword: running rising slash"),
    ),
    ("charge", ("강공격 차지", "heavy charge")),
    ("heavy", ("강공격", "heavy")),
    ("hammer1", ("평타 1", "hit 1")),
    ("hammer2", ("평타 2", "hit 2")),
    ("hammer3", ("평타 3", "hit 3")),
    ("hammer_charge", ("강공격 차지", "heavy charge")),
    ("hammer_slam", ("강공격", "heavy")),
    ("staff1", ("평타 1", "hit 1")),
    ("staff2", ("평타 2", "hit 2")),
    ("staff3", ("평타 3", "hit 3")),
    ("staff4", ("평타 4", "hit 4")),
    ("staff_charge", ("강공격 차지", "heavy charge")),
    ("staff_release", ("강공격", "heavy")),
    ("staff_cast", ("마법 탄 시전", "cast a bolt")),
    ("cast_charge", ("마법 차지", "magic charge")),
    ("cast", ("마법", "magic")),
    ("xbow_charge", ("쇠뇌 차지", "crossbow charge")),
    ("xbow_shoot", ("쇠뇌 쏘기", "crossbow shot")),
    ("bow_draw", ("활 당기기", "bow draw")),
    ("bow_shoot", ("활 쏘기", "bow shot")),
    ("throw", ("수류탄 던지기", "grenade")),
    ("parry", ("패링", "parry")),
    ("dodge", ("회피", "dodge")),
    ("jump", ("점프", "jump")),
    ("pickup", ("줍기·상자 열기", "pick up / open")),
    ("pull", ("장치 당기기", "pull lever")),
    ("fist1", ("주먹: 왼 잽", "fists: left jab")),
    ("fist2", ("주먹: 오른 잽", "fists: right jab")),
    ("fist3", ("주먹: 어퍼컷", "fists: uppercut")),
    ("fist_charge", ("주먹: 차기 차지", "fists: kick charge")),
    ("fist_heavy", ("주먹: 앞차기", "fists: front kick")),
    ("fist_dash", ("주먹: 달리며 앞차기", "fists: running kick")),
    (
        "hammer_dash",
        ("망치: 달리며 앞차기", "hammer: running kick"),
    ),
    ("parry_push", ("패링 성공: 밀쳐내기", "parry: shove")),
    ("dodge_back", ("뒤로 뛰기(회피)", "back hop (dodge)")),
    ("land", ("내려서기", "land")),
    ("plunge", ("내려찍기", "plunge")),
    ("plunge_land", ("내려찍고 일어나기", "plunge landing")),
    ("drink", ("등잔 마시기", "drink")),
    ("hurt", ("맞음", "hurt")),
    ("fall", ("쓰러짐", "fall")),
    ("wake", ("깨어남", "wake")),
    ("sk_whirl", ("스킬: 휘돌이", "skill: whirl")),
    ("sk_cut", ("스킬: 가로지르기", "skill: cut")),
    ("sk_gather", ("스킬: 모아 끌기", "skill: gather")),
    ("sk_quake", ("스킬: 땅울림", "skill: quake")),
    ("sk_brace", ("스킬: 버티기", "skill: brace")),
    ("sk_echo", ("스킬: 되울림", "skill: echo")),
    ("sk_throw", ("스킬: 던지기", "skill: throw")),
    ("sk_embers", ("스킬: 잔불 흩기", "skill: embers")),
    ("ult_upend", ("궁극기: 쟁반 뒤집기", "ult: upend")),
    ("ult_flurry", ("궁극기: 몰아치기", "ult: flurry")),
    ("ult_line", ("궁극기: 한 줄기", "ult: line")),
    // 0270 C3
    ("sk_stitch", ("스킬: 바늘땀", "skill: needle stitch")),
    ("sk_ram", ("스킬: 방패 돌진", "skill: shield rush")),
    ("sk_toll", ("스킬: 종 치기", "skill: toll the bell")),
    ("sk_swat", ("스킬: 후려치기", "skill: swat")),
    ("sk_ripple", ("스킬: 파문", "skill: ripple")),
    ("sk_snow", ("스킬: 눈발", "skill: snowfall")),
    ("sk_flare", ("스킬: 불길", "skill: flare")),
    ("sk_snare", ("스킬: 뿌리 덫", "skill: root snare")),
    ("ult_bell", ("궁극기: 큰 종", "ult: great bell")),
    ("ult_blizzard", ("궁극기: 눈보라", "ult: blizzard")),
    // 0272
    ("sk_fuse", ("스킬: 심지 볼트", "skill: fuse bolt")),
    ("sk_mine", ("스킬: 화약 덫", "skill: powder trap")),
    ("ult_rain", ("궁극기: 화살비", "ult: arrow rain")),
    // 0272 2단계 — 창
    ("spear1", ("창: 1타 찌르기", "spear: thrust 1")),
    ("spear2", ("창: 2타 찌르기", "spear: thrust 2")),
    (
        "spear3",
        ("창: 3타 내디뎌 찌르기", "spear: lunging thrust 3"),
    ),
    ("spear_dash", ("창: 달리며 찌르기", "spear: running thrust")),
    ("spear_charge", ("창: 차지", "spear: charge")),
    (
        "spear_lunge",
        ("창: 내달려 꿰뚫기", "spear: piercing lunge"),
    ),
    ("sk_skewer", ("스킬: 꿰뚫기", "skill: skewer")),
    ("sk_pole", ("스킬: 장대 휩쓸기", "skill: pole sweep")),
    ("sk_pin", ("스킬: 못 박기", "skill: pinning thrust")),
    ("ult_gale", ("궁극기: 질풍 찌르기", "ult: gale of thrusts")),
    // 0274 — 한손검의 전투 기술
    ("sk_pommel", ("스킬: 자루 치기", "skill: pommel strike")),
    ("sk_shove", ("스킬: 밀치기", "skill: shove")),
    ("sk_rally", ("스킬: 재기", "skill: rally")),
    // 0274 ③ — 쌍단검
    ("dagger1", ("단검: 1타 왼손 찌르기", "dagger: left stab 1")),
    (
        "dagger2",
        ("단검: 2타 오른손 찌르기", "dagger: right stab 2"),
    ),
    ("dagger3", ("단검: 3타 가로 베기", "dagger: slash 3")),
    ("dagger4", ("단검: 4타 올려 베기", "dagger: rising cut 4")),
    (
        "dagger_dash",
        ("단검: 달려들며 찌르기", "dagger: running stab"),
    ),
    ("dagger_charge", ("단검: 차지", "dagger: charge")),
    (
        "dagger_lunge",
        ("단검: 꿰뚫고 지나가기", "dagger: lunge through"),
    ),
    // 0285 — 낫의 제 대시 · 완드 대시(쌍단검이 빌려 쓰던 내디디며 찌르기를 제 이름으로)
    (
        "scythe_dash",
        ("낫: 내디디며 걸어 베기", "sickle: lunging hook"),
    ),
    ("wand_dash", ("완드: 내디디며 찌르기", "wand: lunging poke")),
    ("sk_slip", ("스킬: 빠지며 베기", "skill: slip away")),
    ("ult_ambush", ("궁극기: 그림자 습격", "ult: shadow ambush")),
    // 0274 ④ — 대검
    (
        "gs1",
        ("대검: 1타 오른쪽에서 휩쓸기", "greatsword: sweep 1"),
    ),
    (
        "gs2",
        ("대검: 2타 되받아 휩쓸기", "greatsword: back sweep 2"),
    ),
    ("gs3", ("대검: 3타 다시 휩쓸기", "greatsword: sweep 3")),
    ("gs4", ("대검: 4타 크게 휩쓸기", "greatsword: wide sweep 4")),
    ("gs5", ("대검: 5타 내려찍기", "greatsword: overhead 5")),
    (
        "gs_dash",
        ("대검: 달려들며 올려 베기", "greatsword: running cut"),
    ),
    ("gs_charge", ("대검: 차지", "greatsword: charge")),
    (
        "gs_heavy",
        ("대검: 두 손 내려베기", "greatsword: great cleave"),
    ),
    ("sk_sunder", ("스킬: 땅 가르기", "skill: sunder")),
    ("sk_sear", ("스킬: 불씨 휩쓸기", "skill: cinder sweep")),
    ("ult_tempest", ("궁극기: 칼바람", "ult: bladestorm")),
    // 0274 ⑤ — 낫
    ("scythe1", ("낫: 1타 걸어 베기", "sickle: hook 1")),
    (
        "scythe2",
        ("낫: 2타 되받아 걸기", "sickle: backhand hook 2"),
    ),
    (
        "scythe3",
        ("낫: 3타 걸어 당기며 베기", "sickle: hook and drag 3"),
    ),
    ("sk_reap", ("스킬: 걸어 당기기", "skill: hook and drag")),
    ("sk_harvest", ("스킬: 생기 거두기", "skill: reap life")),
    ("ult_grove", ("궁극기: 깨어나는 숲", "ult: waking grove")),
    // 0274 ⑥ — 완드
    ("sk_hex", ("스킬: 저주 새기기", "skill: etch a curse")),
    ("sk_blight", ("스킬: 시드는 그늘", "skill: withering shade")),
    ("ult_price", ("궁극기: 치른 값", "ult: the price paid")),
    // 0286 — 몽크
    (
        "ult_palms",
        ("궁극기: 천 개의 손바닥", "ult: thousand palms"),
    ),
    ("sk_palm", ("스킬: 손바닥 치기", "skill: palm strike")),
    ("sk_rake", ("스킬: 할퀴기", "skill: rake")),
    ("sk_kick", ("스킬: 날아 차기", "skill: flying kick")),
    ("sk_sweep", ("스킬: 쓸어 차기", "skill: leg sweep")),
    // 0283 — 빈 노드 넷의 제 동작
    (
        "sk_withdraw",
        ("스킬: 찌르고 물러서기", "skill: keep at bay"),
    ),
    ("sk_plunge", ("스킬: 불씨 내리꽂기", "skill: cinder plunge")),
    (
        "sk_boomerang",
        ("스킬: 돌아오는 낫", "skill: returning sickle"),
    ),
    ("sk_word", ("스킬: 끊는 말", "skill: severing word")),
];

/// 동작 이름의 화면 이름(표에 없으면 동작 이름 그대로 — 모델의 동작 이름은 오른쪽 칸에 따로 보인다).
pub fn motion_label(anim: &str) -> String {
    match MOTION_LABELS.iter().find(|(a, _)| *a == anim) {
        Some((_, p)) => t(*p).to_string(),
        None => anim.to_string(),
    }
}

/// 쌍에서 지금 언어의 것.
pub fn t(p: Pair) -> &'static str {
    d(p.0, p.1)
}

/// 랩 값 이름(`SPECS[i].name`)의 화면 이름. 한국어면 표의 것(없으면 원래 이름).
pub fn spec_label(name: &'static str) -> &'static str {
    match lang() {
        Lang::Ko => SPEC_KO
            .iter()
            .find(|(k, _)| *k == name)
            .map_or(name, |(_, v)| v),
        Lang::En => name,
    }
}

/// 개발 시나리오(`scenario::LIST`의 영어 이름) → (한국어 이름, 무엇을 보나). F3 아레나 줄은 기본 글꼴이라 영어 그대로.
pub const SCENARIO_KO: &[(&str, &str, &str)] = &[
    (
        "thirsty roots - sluices",
        "목마른 뿌리 · 물길",
        "손잡이 곁에서 점프를 누르면 물이 흐르고 가시가 물러난다. 다른 쪽을 열면 앞 물길이 마른다.",
    ),
    (
        "thirsty roots - mobs",
        "목마른 뿌리 · 잡몹 둘",
        "먼지 잔재를 치면 먼지가 일어 락온이 풀린다(물길 위에서는 아니다). 손잡이를 당기면 뿌리벌레가 돌아서서 물을 마시러 간다. 마시다 맞으면 덤비고, 다 마시면 부풀어 느리고 단단하다.",
    ),
    (
        "dry wellkeeper",
        "마른 우물지기",
        "휘두르기(받아친다) · 내려찍기(넘는다) · 흙 붓기(비킨다). 손잡이를 당기면 물을 길러 가서 오래 숙인다 — 가장 큰 틈. 길고 나면 느리고 멀리 휘두른다.",
    ),
    (
        "dry wellkeeper phase 2",
        "마른 우물지기 2단계",
        "우물의 뿌리에 붙잡혀 멀리 못 온다. 끌려가 버틴 뒤 내려찍으면 둘레로 뿌리줄이 뻗는다 — 물이 흐르는 쪽에는 없다.",
    ),
    (
        "sap-seeking stag beetle",
        "수액 찾는 사슴벌레",
        "집기는 좁다(받아치면 뒤집힌다). 들이받기는 받지 못한다 — 기둥 앞에서 비키면 턱이 박혀 멈추고(틈), 뽑으며 그 기둥이 부서진다",
    ),
    (
        "sap-seeking stag beetle phase 2",
        "수액 찾는 사슴벌레 2단계",
        "기둥 둘이 이미 부서졌다: 밑동으로 가서 토막을 집어 던진다(원판 — 비킨다), 밑동마다 둘",
    ),
    (
        "thread that held on",
        "놓지 못한 실",
        "0392 뿌리도 마디 넷도 무엇으로 쳐도 튕긴다. 쥔 마디에서 가닥이 길을 따라 뻗어 온다: 받아치면 그 마디가 한 칸(셋 가운데) 풀린다. 비키면 가닥이 팽팽히 남는다 — 그동안 가닥을 치면 한 칸. 붙잡히면 피해 + 뿌리 쪽으로 끌린다(풀린 칸은 되조이지 않는다). 가닥 사이: 고리 하나(넘는다) · 고리 둘 · 솟는 줄(비킨다) · 가닥 둘",
    ),
    (
        "thread that held on phase 2",
        "놓지 못한 실 2단계",
        "0392 첫 마디는 펴졌고 둘째 마디는 한 칸: 풀면 둘레의 가닥이 한 번 조였다 풀리고(밀려난다 · 피해 없음), 남은 두 마디가 번갈아 당기며 쉼이 준다",
    ),
    (
        "thread that held on - last hold",
        "놓지 못한 실 · 마지막 한 칸",
        "0392 마디 셋이 펴졌고 넷째는 한 칸: 풀면 실이 놓인다 — 쓰러짐의 소리 · 잔불 없음(임시 끝. 마지막 가닥은 걸음 6)",
    ),
    (
        "standing water eel",
        "고인 물의 뱀장어",
        "0352 웅덩이에 잠겨 기다린다(다가가거나 쏘면 깬다), 잠긴 동안은 안 맞고 물결만 보인다, 물가에 서면 물기(받아친다: 머리가 물가에 얹혀 긴 틈) · 꼬리 쓸기(못 받는다 · 물러난다) · 셋째마다 물 뿜기(원판 셋), 물에 들어서면 꼬리만, 멀리 서면 안 나온다",
    ),
    (
        "standing water eel phase two",
        "고인 물의 뱀장어 2단계",
        "0352 체력 반: 시작하자마자 전환, 한 번 나온 자리에서 떨어진 물가로 옮겨 나온다(물결이 가는 쪽을 읽는다), 예고와 쉼이 짧다",
    ),
    (
        "seed roller",
        "씨앗 굴리기",
        "0351 큰 씨앗 뒤에 엎드려 기다린다(다가가거나 쏘면 일어난다), 멀리서 씨앗을 굴려 온다(못 받는다 · 옆으로 피한다: 벽에 박히면 긴 틈), 붙으면 걷어차기(받아친다), 앞의 타는 씨앗이 · 뒤의 타는 몸이 맞는다",
    ),
    (
        "seed roller phase two",
        "씨앗 굴리기 2단계",
        "0351 씨앗이 깨진 채: 시작하자마자 쓰러져 있다(긴 틈), 새순이 돋고 이끼먹이가 모인다, 일어나면 맨몸의 짧은 돌진 둘(받아친다)",
    ),
    (
        "housebearer",
        "집 진 집게",
        "0349 빈 집처럼 내려앉아 기다린다(다가가거나 쏘면 일어난다), 집게발 쓸기, 기와 조각 던지기(받아치면 되돌아간다), 셋째마다 숨기: 자세만 깎인다 · 깨면 긴 틈 · 못 깨면 둘레 치기",
    ),
    (
        "housebearer phase two",
        "집 진 집게 2단계",
        "0349 시작하자마자 전환, 쉬는 틈이 짧다, 숨는 시간이 짧다, 기와 조각 셋이 부채꼴로",
    ),
    (
        "hushed stag",
        "고요한 사슴",
        "0270 D 터에 엎드려 기다린다(다가가거나 쏘면 일어난다), 뿔 쓸기, 돌진과 긴 틈, 뒷발로 일어섰다 내려 딛기: 원판 + 뿌리 줄",
    ),
    (
        "hushed stag phase two",
        "고요한 사슴 2단계",
        "0270 D 시작하자마자 전환, 쉬는 틈이 짧다, 돌아서 한 번 더 돌진, 뿌리 줄 셋이 부채꼴로",
    ),
    (
        "a line of husks",
        "한 줄로 선 잔재",
        "0272 창: 찌르기가 줄을 꿰뚫는다, 옆이 빈다, 내달려 꿰뚫기가 뚫고 지나간다",
    ),
    (
        "splitting + calling",
        "갈라지는 것 + 부르는 것",
        "0341 정예 성질: 쓰러지면 둘로 갈라지는 꼬투리, 종을 흔들어 먼 잔재를 깨우는 되풀이꾼",
    ),
    (
        "two affixes",
        "성질 둘을 겹친 정예",
        "0392 겹친 정예: 발밑 표지가 안과 밖에 둘 — 갈라지고 남는 잔재, 되풀이하며 부르는 되풀이꾼, 되풀이하는 굳은 껍질. 체력과 몸은 한 번만 오른다",
    ),
    (
        "lampbearer",
        "등잔 진 잔재",
        "0344 꺼진 등잔을 진 잔재: 쓰러지면 등잔이 깨져 그 자리가 탄다 — 방랑자도 잔재도 탄다",
    ),
    (
        "shrouded",
        "천 쓴 것",
        "0345 꿰맨 천을 쓴 잔재: 앞의 평타는 천이 먹는다 — 자세를 깨 벗기거나 뒤로 돌아간다",
    ),
    (
        "sporecap",
        "포자 버섯",
        "0346 걸어 다니는 버섯: 부풀다 터져 안개를 남긴다 — 안개 속은 락온에 안 잡힌다, 먼저 쓰러뜨리면 안개가 없다",
    ),
    (
        "cartrider",
        "광차 탄 것",
        "0347 레일 수레에 탄 되풀이꾼: 레일 밖은 안전하다 — 달려오는 수레를 받아치거나 탄 것을 휘청이게 하면 수레가 뒤집힌다",
    ),
    (
        "chained winchkeeper",
        "사슬에 묶인 권양지기",
        "0208 사슬 안에서 내려치기·사슬 휘두르기, 떨어지면 갈고리·추, 넷에 하나 아래에서 사슬이 끊긴다",
    ),
    (
        "moss-clad warden",
        "이끼 덮인 문지기",
        "0185 낮게 쓸기·껍질 받기(앞 평타는 튕김, 옆·뒤·강공격는 든다)·틈새 돌진(뒤에 늦게 돈다)",
    ),
    (
        "moss-clad warden phase two",
        "이끼 덮인 문지기 2단계",
        "0185 시작하자마자 전환·짧은 쉼·쓸기 뒤 돌진",
    ),
    (
        "warden phase two",
        "문지기 2단계",
        "0133 시작하자마자 전환(맞지 않음·밀쳐냄)·뿌리 기둥 줄·돌진 뒤 내려치기",
    ),
    (
        "bellkeeper phase two",
        "종지기 2단계",
        "0133 시작하자마자 전환(맞지 않음·밀쳐냄)·선 자리에 종 내던지기 + 고리·돌진 뒤 울림",
    ),
    (
        "broken bellkeeper",
        "깨진 종지기",
        "0125 울림 고리(뛰거나 구르며 지나기)·종 조각 부채꼴(패링하면 되돌아감)·종 끌기 돌진",
    ),
    ("elites", "정예", "0112 정예 성질: 굳은·되풀이·남는"),
    (
        "shellback + pods + scavenger",
        "등딱지짐승 + 꼬투리 + 청소자",
        "0120 앞 막기(앞 평타는 튕김)·심은 원판·깡충 물러나기·청소자는 덤비지 않음",
    ),
    (
        "packbearer + repeaters",
        "등짐꾼 + 되풀이꾼",
        "0216 W2 등의 짐은 자세가 깨지면 깨진다(밀고 오지 못하고 느려짐) · 0212 되풀이꾼의 같은 박자",
    ),
    (
        "boss arena",
        "보스 아레나",
        "P2 시점 전환, P3 락온 이동, 보스 예고",
    ),
    (
        "horde 20",
        "무리 20",
        "P1 쿼터뷰 읽힘, 그리기 비용, 떼싸움 느낌",
    ),
    (
        "skills: horde 24 + full gauge",
        "스킬 연습(무리 24)",
        "0151 궁극기 가득 — 모으고 쓸기, 기세(쓰러뜨리면 스킬이 빨리 돌아옴), 두 버튼 함께 = 궁극기",
    ),
    ("pillars + boss", "기둥 + 보스", "P2 카메라 벽 당기기, 가림"),
    ("empty", "빈 아레나", "이동 실험(빠르기·가속·돌기·회피)"),
    (
        "tray spill",
        "쏟기",
        "P6 땅 돌리기: 쏟기·휘청·벽 쿵·멀미 없음",
    ),
    (
        "stress 40",
        "부하 40",
        "P5 성능: 잡몹 40, CPU ms·그리기 수(F3)",
    ),
    (
        "stress 80",
        "부하 80",
        "P5 성능: 잡몹 80, CPU ms·그리기 수(F3)",
    ),
    (
        "husk + thorn",
        "잔재 + 가시짐승",
        "0073 준비 동작 하나씩(들기·버팀·내리침, 뒷발 구르기)",
    ),
];

/// 시나리오의 화면 이름·설명(한국어면 표의 것, 없거나 영어면 원래 글).
pub fn scenario_text(name: &'static str, checks: &'static str) -> (&'static str, &'static str) {
    match lang() {
        Lang::Ko => SCENARIO_KO
            .iter()
            .find(|(k, ..)| *k == name)
            .map_or((name, checks), |(_, n, c)| (n, c)),
        Lang::En => (name, checks),
    }
}

/// 랩 묶음 이름(`lab::GROUPS` 순서와 같다 — 시험).
pub const GROUP_KO: [&str; 17] = [
    "카메라: 쿼터뷰",
    "카메라: 락온",
    "카메라: 전환·벽",
    "이동·회피",
    "공격·콤보",
    "강공격",
    "패링",
    "점프·내려찍기",
    "땅 돌리기·쏟기",
    "락온·자동 조준",
    "피격·기력",
    "등잔",
    "마법·던지기",
    "스킬",
    "자세",
    "동작",
    "그림(P5 스위치)",
];

/// 랩 값 이름 → 한국어(단위는 뒤에).
pub const SPEC_KO: &[(&str, &str)] = &[
    ("cam.quarter.pitch deg", "쿼터뷰 숙임(도)"),
    ("cam.quarter.dist", "쿼터뷰 거리"),
    ("cam.quarter.fov deg", "쿼터뷰 시야각(도)"),
    ("cam.quarter.follow 1/s", "쿼터뷰 따라가기(/초)"),
    ("cam.quarter.yaw deg", "쿼터뷰 방향(도)"),
    ("cam.lock.fov deg", "락온 시야각(도)"),
    ("cam.free.dist", "숄더뷰 거리"),
    ("cam.free.height", "숄더뷰 높이"),
    ("cam.free.look ahead m", "숄더뷰 주시점 앞(m)"),
    ("cam.free.look height m", "숄더뷰 주시점 높이(m)"),
    ("cam.lock.yaw 1/s", "락온 돌기 빠르기(/초)"),
    ("cam.blend s", "시점 전환 시간(초)"),
    ("cam.collide r", "벽 당기기 반지름"),
    ("move.speed", "걷기 빠르기"),
    ("move.accel", "걷기 가속"),
    ("move.turn deg/s", "몸 돌기(도/초)"),
    ("dodge.dist", "회피 거리"),
    ("dodge.time s", "회피 시간(초)"),
    ("attack.startup s", "평타 선딜(초)"),
    ("attack.active s", "평타 활성(초)"),
    ("attack.recovery s", "평타 후딜(초)"),
    ("attack.range", "평타 거리"),
    ("attack.arc deg", "평타 각(도)"),
    ("feel.hitstop s", "히트스톱(초)"),
    ("feel.knockback", "넉백"),
    ("feel.zoom", "강공격·패링 때 카메라 당김(0끔)"),
    ("skill.cooldown x", "스킬 쿨타임 배율"),
    ("skill.momentum s", "쓰러뜨리면 스킬 쿨타임 당김(초)"),
    ("skill.momentum by skill s", "스킬로 쓰러뜨리면 당김(초)"),
    ("skill.chord s", "두 버튼 함께 누름 창(초)"),
    ("skill.gauge per hit", "궁극기: 맞힐 때 차는 몫"),
    ("skill.gauge per parry", "궁극기: 패링 때 차는 몫"),
    ("render.enemy lift", "적 밝기(1 = 예전)"),
    ("render.enemy ash", "적 잿빛(0 = 예전)"),
    ("lock.range", "락온 거리 한도"),
    ("lock.lose dist", "락온 풀리는 거리"),
    ("render.face shade", "면 음영"),
    ("cam.lock.yaw max deg/s", "락온 돌기 상한(도/초)"),
    ("cam.lock.near slow m", "가까우면 천천히 돌기(m)"),
    ("cam.lock.catch deg/s", "뒤로 돌면 따라잡기(도/초)"),
    ("cam.lock.catch at deg", "따라잡기 시작 각(도)"),
    ("cam.pull out 1/s", "벽 당긴 뒤 풀기(/초)"),
    ("cam.quarter.lead s", "쿼터뷰 앞서 보기(초)"),
    ("cam.blend turn x", "전환 돌기 배율"),
    ("cam.blend exit x", "락온 풀기 전환 배율"),
    ("move.hold after unlock s", "락온 푼 뒤 방향 유지(초)"),
    (
        "cam.quarter.yaw mode 0fix 1fol 2snap",
        "쿼터뷰 방향 방식(0고정 1따라 2끊어)",
    ),
    ("turn.camera s", "땅 돌리기 카메라(초)"),
    ("turn.overshoot deg", "땅 돌리기 넘침(도)"),
    ("turn.settle s", "땅 돌리기 자리잡기(초)"),
    ("turn.snap kick", "땅 돌리기 끝 튕김"),
    ("turn.plant s", "땅 돌리기 버팀(초)"),
    ("turn.cooldown s", "땅 돌리기 쿨타임(초)"),
    ("spill.range m", "쏟기 범위(m)"),
    ("spill.slide per m", "쏟기 미끄럼(m당)"),
    ("spill.slide max m", "쏟기 미끄럼 상한(m)"),
    ("spill.outward share", "쏟기 바깥쪽 몫"),
    ("spill.stagger s", "쏟기 휘청(초)"),
    ("spill.boss mass", "쏟기 보스 무게"),
    ("spill.boss stagger s", "쏟기 보스 휘청(초)"),
    ("spill.slam dmg", "벽 쿵 피해"),
    ("spill.slam stagger +s", "벽 쿵 휘청 더하기(초)"),
    ("render.horizon haze", "지평선 아지랑이"),
    ("aim.auto range m", "자동 조준 거리(m)"),
    ("aim.auto cone deg", "자동 조준 각(도)"),
    ("attack.lunge m", "평타 내딛기(m)"),
    ("hurt.stun s", "맞은 경직(초)"),
    ("hurt.iframes s", "맞은 뒤 무적(초)"),
    ("hurt.knock m", "맞은 밀림(m)"),
    ("stamina.max", "기력 최대"),
    ("stamina.regen /s", "기력 회복(/초)"),
    ("stamina.regen delay s", "기력 회복 대기(초)"),
    ("stamina.dodge cost", "회피 기력"),
    ("stamina.attack cost", "평타 기력"),
    ("parry.window s", "패링 창(초)"),
    ("parry.time s", "패링 동작(초)"),
    ("parry.stamina cost", "패링 기력"),
    ("parry.stagger s", "패링 휘청(초)"),
    ("parry.boss stagger s", "패링 보스 휘청(초)"),
    ("parry.reach m", "돌진 받는 거리(m)"),
    ("parry.crit bonus", "드러난 적 치명 피해"),
    ("jump.height m", "점프 높이(m)"),
    ("jump.air s", "체공(초)"),
    ("jump.stamina cost", "점프 기력"),
    ("jump.air control x", "공중 조종 배율"),
    ("jump.clear m", "파동 넘는 높이(m)"),
    ("jump.land s", "착지 빈틈(초)"),
    ("plunge.damage", "내려찍기 피해"),
    ("plunge.range m", "내려찍기 범위(m)"),
    ("plunge.land s", "내려찍기 빈틈(초)"),
    ("heavy.charge s", "강공격 차지 완료(초)"),
    ("heavy.startup s", "강공격 선딜(초)"),
    ("heavy.active s", "강공격 활성(초)"),
    ("heavy.recovery s", "강공격 후딜(초)"),
    ("heavy.full bonus", "다 모음 피해 덤"),
    ("heavy.range", "강공격 거리"),
    ("heavy.arc deg", "강공격 각(도)"),
    ("heavy.lunge m", "강공격 내딛기(m)"),
    ("heavy.knock x", "강공격 넉백 배율"),
    ("heavy.stagger s", "강공격 휘청(초)"),
    ("heavy.boss stagger s", "강공격 보스 휘청(초)"),
    ("heavy.stamina", "강공격 기력"),
    ("heavy.hold start s", "차지에 들어가는 홀드(초)"),
    ("flask.heal", "등잔 회복"),
    ("flask.raise s", "등잔 들기(초)"),
    ("flask.time s", "등잔 동작(초)"),
    ("flask.lock s", "등잔 다시 마시기 쿨타임(초)"),
    ("flask.walk x", "마시며 걷기 배율"),
    ("render.toon 0off 1on", "툰 빛(0끔 1켬)"),
    ("render.rim", "가장자리 빛"),
    ("render.outline px", "외곽선(px)"),
    ("anim.tail gain", "꼬리 흔들림"),
    ("anim.tail hz", "꼬리 빠르기(Hz)"),
    ("anim.tail damp", "꼬리 감쇠"),
    ("anim.head gain", "머리 흔들림"),
    ("anim.lean gain", "몸 기울기"),
    ("anim.squash", "찌그러짐"),
    ("render.lock fade", "락온 가림 옅게"),
    ("render.actor shadow", "배우 그림자"),
    ("heavy.charge walk x", "차지 중 걷기 배율"),
    ("cast.speed m/s", "마법 탄 빠르기(m/초)"),
    ("cast.range m", "마법 탄 거리(m)"),
    ("cast.cooldown s", "마법 충전 하나가 차는 초"),
    ("cast.startup s", "마법 선딜(초)"),
    ("cast.time s", "마법 동작(초)"),
    ("cast.walk x", "마법 쏘며 걷기 배율"),
    ("combo.keep s", "콤보 이어지는 시간(초)"),
    ("combo.link x", "콤보 끊기 시점 배율"),
    ("attack.buffer s", "누름 받아 두기(초)"),
    ("poise.base", "자세 기본"),
    ("poise.per 10hp", "체력 10당 자세"),
    ("poise.boss", "보스 자세"),
    ("poise.break s", "자세 깨짐(초)"),
    ("poise.break boss s", "보스 자세 깨짐(초)"),
    ("poise.lock s", "깬 뒤 안 차는 시간(초)"),
    ("poise.delay s", "자세 줄기 대기(초)"),
    ("poise.decay /s", "자세 줄기(/초)"),
    ("throw.startup s", "던지기 선딜(초)"),
    ("throw.time s", "던지기 동작(초)"),
    ("poise.break damage x", "깨진 동안 피해 배율"),
    ("cast.hold start s", "원거리 차지에 들어가는 홀드(초)"),
    ("cast.charge s", "원거리 차지 완료(초)"),
    ("dodge.cancel x", "회피 끊기 시점 배율"),
    ("land.cancel x", "착지 끊기 시점 배율"),
    ("render.edge 0off 1on", "화면 선(0끔 1켬)"),
    ("render.edge dark", "어두운 선 세기"),
    ("render.edge light", "밝은 선 세기"),
    ("render.edge depth", "깊이 선 문턱"),
    ("render.edge crease", "모서리 선 문턱"),
    ("render.fog 0off 1on", "높이 안개(0끔 1켬)"),
    ("render.motes 0off 1on", "떠다니는 입자(0끔 1켬)"),
    ("render.sky 0off 1on", "하늘·원경(0끔 1켬)"),
    ("render.flora 0off 1on", "식생(0끔 1켬)"),
    ("render.resident 0off 1on", "지형 GPU 상주(0끔 1켬)"),
    ("render.cull 0off 1on", "시야 밖 거르기(0끔 1켬)"),
    ("cam.lock.pitch deg", "락온 내려다보기(도)"),
    ("render.still 0off 1on", "멈춘 판 그림 다시 쓰기(0끔 1켬)"),
    ("render.idle_cap fps 0off", "쉬는 메뉴 fps 상한(0끔)"),
    ("render.hidden_cap fps 0off", "숨은 창 fps(0끔)"),
    ("lock.switch cd s", "락온 대상 바꾸기 대기(초)"),
    ("lock.switch sight 0off", "대상 바꾸기 벽 너머 거르기(0끔)"),
    ("cam.free.auto x", "숄더뷰 시선 따라가기 배"),
    ("cam.free.auto dead deg", "따라가기 죽은 구역(도)"),
    ("cam.free.auto full deg", "따라가기 다 도는 각(도)"),
    ("cam.free.auto back deg", "카메라 쪽 걸음 줄이기 시작(도)"),
    ("cam.free.auto back end deg", "카메라 쪽 걸음 0(도)"),
    ("cam.free.auto min m/s", "따라가기 최소 빠르기(m/초)"),
    ("cam.free.auto full m/s", "따라가기 다 도는 빠르기(m/초)"),
    ("cam.free.auto max deg/s", "따라가기 상한(도/초)"),
    ("cam.free.auto wait s", "손으로 돌린 뒤 기다림(초)"),
    ("cam.free.auto ramp s", "기다림 뒤 깨어남(초)"),
    ("cam.free.auto calm m", "적이 가까우면 끔(m)"),
    ("cam.lock.peek deg", "락온 넘겨다보기 각(도)"),
    ("cam.lock.peek deg/s", "넘겨다보기 빠르기(도/초)"),
    ("render.rows", "내부 해상도 줄 수"),
    ("render.ssaa 0off 1on", "2배로 그려 줄이기(0끔 1켬)"),
    (
        "render.menu fine 0off 1on",
        "메뉴 그림 화면 해상도(0끔 = 게임 도트 1켬)",
    ),
    ("turn.wobble in deg", "땅 돌리기 시작 휘청(도)"),
    ("turn.wobble out deg", "땅 돌리기 끝 휘청(도)"),
    ("turn.start stagger s", "땅 돌리기 시작 적 휘청(초)"),
    ("parry.stamina gain", "패링 성공 기력 회복"),
    ("render.floor calm 0off 1on", "조용한 바닥(0끔 1켬)"),
    ("render.key light 0old 1new", "빛 대비·진한 그림자(0끔 1켬)"),
    ("render.grade", "어두운 중간 밝게(세기)"),
    ("render.bloom", "빛 번짐 세기"),
    ("render.vignette", "가장자리 그늘 세기"),
    ("render.glow_light", "빛나는 것이 둘레를 비추기(0끔)"),
    ("render.fire_shadow", "불빛 그림자 진하기(0끔)"),
    ("render.ao", "맞닿은 곳의 그늘(0끔)"),
    ("render.fight_light", "싸움의 빛과 그림자(0끔)"),
    ("render.shock_bend", "충격파가 화면을 민다(0끔)"),
    ("render.heat_haze", "불 위의 아지랑이(0끔)"),
    ("render.governor", "느린 기기에서 화질 내리기(0끔)"),
    ("render.rows_lift", "작은 화면도 도트 2배로(0끔)"),
    ("render.coarse", "느리면 도트를 한 배 크게(0끔)"),
    ("render.even", "프레임 시간 고르기(0끔)"),
    ("render.shadow_box", "그림자 판을 땅에 맞춘다(0끔)"),
    ("render.shadow_soft", "먼 그림자의 번짐(0끔)"),
    ("render.water_light", "물에 비친 빛(0끔)"),
    ("render.wind_hex", "바람결(자리마다 다른 바람 · 0끔)"),
    ("render.stonework", "돌 쌓기(벽의 줄눈과 위의 돌 · 0끔)"),
    ("render.grain", "돌과 흙의 결(면의 잔 결 · 0끔)"),
    ("render.cracks", "돌의 금(가는 선 · 0끔)"),
    ("render.contact", "벽 밑이 땅 빛으로(0끔)"),
    ("render.fx 0off 1on", "타격·먼지 입자(0끔 1켬)"),
    ("render.wind", "풀·나무·불 흔들림(세기)"),
    ("hurt.edge", "맞을 때 가장자리 빛(0끔)"),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tuning::SPECS;

    /// 모든 랩 값에 한국어 이름이 하나씩, 표에 없는 이름은 없다(값을 더하거나 이름을 바꾸면 여기도).
    #[test]
    fn every_lab_value_has_one_korean_name() {
        for s in SPECS.iter() {
            assert_eq!(
                SPEC_KO.iter().filter(|(k, _)| *k == s.name).count(),
                1,
                "{}",
                s.name
            );
        }
        for (k, _) in SPEC_KO {
            assert!(SPECS.iter().any(|s| s.name == *k), "stale: {k}");
        }
        assert_eq!(GROUP_KO.len(), crate::lab::GROUPS.len());
        for e in crate::scenario::LIST.iter() {
            assert!(SCENARIO_KO.iter().any(|(k, ..)| *k == e.name), "{}", e.name);
        }
    }
}
