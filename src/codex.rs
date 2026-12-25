//! 도감(0130, v0.5.0 C5 — 0116 "적·장신구 탭, 본 것은 그림 + 관찰, 못 본 것은 실루엣 + 나오는 곳, 관찰과 해석을 가른다").
//! 적 한 줄 = 종 하나. 관찰 줄은 본 만큼 열린다: 처음 본 때(관찰 `·` + 추측 `?`), 같은 종의 다른 역할(청소자), 엘리트 성질, 반 아래 깨어남.
//! 기록은 본 것의 이름 목록(`save::key::CODEX`, 이름은 바꾸지 않는다): `<종>` · `<종>.docile` · `<종>.elite.<성질>` · `<종>.roused` ·
//! `<종>.below`(0392 — 뿌리 아래에서 본 앞 지역의 생명체).
//! 글 규칙(lore ecology 10.1): 관찰한 사실과 쓴 이의 추측을 가르고, 과거를 다 말하지 않는다. 뿌리의 의도·핵의 정체는 쓰지 않는다.
use crate::enemy::{Affix, Enemy};
use crate::i18n::Tr;
use crate::species::Kind;

/// 관찰 줄이 열리는 때.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Obs {
    /// 처음 본 때 — 관찰(`·`).
    Seen,
    /// 처음 본 때 — 추측(`?`, 쓴 이의 생각).
    Guess,
    /// 같은 종의 다른 역할을 본 때(청소자, 0120).
    Docile,
    /// 그 성질의 엘리트를 본 때(0112).
    Elite(Affix),
    /// 체력 반 아래로 깨어난 것을 본 때(보스).
    Roused,
    /// 뿌리 아래에서 본 때(0392 6절 끝 — 앞 지역의 생명체가 여기까지 내려와 있다). 지역이 여는 줄은 이것 하나다.
    Below,
}

pub struct Entry {
    pub kind: Kind,
    /// 나오는 곳(못 본 것에도 보인다).
    pub place: Tr,
    pub lines: &'static [(Obs, Tr)],
}

/// 표 순서 = 도감 순서(만나는 차례).
pub static ENTRIES: [Entry; 39] = [
    Entry {
        kind: Kind::Husk,
        place: |s| s.cx_place_both,
        lines: &[
            (Obs::Seen, |s| s.cx_husk_1),
            (Obs::Seen, |s| s.cx_husk_2),
            (Obs::Guess, |s| s.cx_husk_g),
            (Obs::Docile, |s| s.cx_husk_docile),
            (Obs::Elite(Affix::Hardened), |s| s.cx_elite_hardened),
            (Obs::Elite(Affix::Lingering), |s| s.cx_elite_lingering),
            // 뿌리 아래의 겹친 것(0392 6절): 갈라지고 남는 잔재.
            (Obs::Elite(Affix::Splitting), |s| s.cx_elite_splitting),
        ],
    },
    Entry {
        kind: Kind::Lampbearer,
        place: |s| s.stage1_name,
        lines: &[
            (Obs::Seen, |s| s.cx_lampbearer_1),
            (Obs::Seen, |s| s.cx_lampbearer_2),
            (Obs::Guess, |s| s.cx_lampbearer_g),
        ],
    },
    Entry {
        kind: Kind::Shrouded,
        place: |s| s.stage2_name,
        lines: &[
            (Obs::Seen, |s| s.cx_shrouded_1),
            (Obs::Seen, |s| s.cx_shrouded_2),
            (Obs::Guess, |s| s.cx_shrouded_g),
        ],
    },
    Entry {
        kind: Kind::Thorn,
        place: |s| s.cx_place_both,
        lines: &[
            (Obs::Seen, |s| s.cx_thorn_1),
            (Obs::Seen, |s| s.cx_thorn_2),
            (Obs::Guess, |s| s.cx_thorn_g),
            (Obs::Elite(Affix::Repeating), |s| s.cx_elite_repeating),
        ],
    },
    Entry {
        kind: Kind::Warden,
        place: |s| s.cx_place_warden,
        lines: &[
            (Obs::Seen, |s| s.cx_warden_1),
            (Obs::Seen, |s| s.cx_warden_2),
            (Obs::Guess, |s| s.cx_warden_g),
            (Obs::Guess, |s| s.cx_warden_g2),
            (Obs::Roused, |s| s.cx_roused),
        ],
    },
    // 고요한 사슴(0270 D — 성소의 필드 보스): 문지기 다음(같은 지역, 길에서 벗어난 터).
    Entry {
        kind: Kind::Stag,
        place: |s| s.cx_place_stag,
        lines: &[
            (Obs::Seen, |s| s.cx_stag_1),
            (Obs::Seen, |s| s.cx_stag_2),
            (Obs::Guess, |s| s.cx_stag_g),
            (Obs::Roused, |s| s.cx_roused),
        ],
    },
    Entry {
        kind: Kind::Shell,
        place: |s| s.cx_place_village,
        lines: &[
            (Obs::Seen, |s| s.cx_shell_1),
            (Obs::Seen, |s| s.cx_shell_2),
            (Obs::Guess, |s| s.cx_shell_g),
            (Obs::Elite(Affix::Hardened), |s| s.cx_elite_hardened),
            // 뿌리 아래의 겹친 것(0392 6절): 굳고 되풀이하는 껍질.
            (Obs::Elite(Affix::Repeating), |s| s.cx_elite_repeating),
        ],
    },
    Entry {
        kind: Kind::Pod,
        place: |s| s.cx_place_village,
        lines: &[
            (Obs::Seen, |s| s.cx_pod_1),
            (Obs::Seen, |s| s.cx_pod_2),
            (Obs::Guess, |s| s.cx_pod_g),
            (Obs::Elite(Affix::Repeating), |s| s.cx_elite_repeating),
            (Obs::Elite(Affix::Splitting), |s| s.cx_elite_splitting),
        ],
    },
    Entry {
        kind: Kind::Sporecap,
        place: |s| s.stage3_name,
        lines: &[
            (Obs::Seen, |s| s.cx_sporecap_1),
            (Obs::Seen, |s| s.cx_sporecap_2),
            (Obs::Guess, |s| s.cx_sporecap_g),
        ],
    },
    Entry {
        kind: Kind::Bellkeeper,
        place: |s| s.cx_place_bell,
        lines: &[
            (Obs::Seen, |s| s.cx_bell_1),
            (Obs::Seen, |s| s.cx_bell_2),
            (Obs::Guess, |s| s.cx_bell_g),
            (Obs::Roused, |s| s.cx_roused),
        ],
    },
    // 집 진 집게(0349 — 떠난 마을의 필드 보스): 종지기 다음(같은 지역, 길에서 벗어난 터).
    Entry {
        kind: Kind::Hermit,
        place: |s| s.cx_place_hermit,
        lines: &[
            (Obs::Seen, |s| s.cx_hermit_1),
            (Obs::Seen, |s| s.cx_hermit_2),
            (Obs::Guess, |s| s.cx_hermit_g),
            (Obs::Roused, |s| s.cx_roused),
        ],
    },
    Entry {
        kind: Kind::Mossgrazer,
        place: |s| s.cx_place_hollow,
        lines: &[
            (Obs::Seen, |s| s.cx_grazer_1),
            (Obs::Seen, |s| s.cx_grazer_2),
            (Obs::Guess, |s| s.cx_grazer_g),
        ],
    },
    Entry {
        kind: Kind::Mossward,
        place: |s| s.cx_place_sill,
        lines: &[
            (Obs::Seen, |s| s.cx_moss_1),
            (Obs::Seen, |s| s.cx_moss_2),
            (Obs::Guess, |s| s.cx_moss_g),
            (Obs::Roused, |s| s.cx_roused),
        ],
    },
    // 씨앗 굴리기(0351 — 잔뿌리의 정원의 필드 보스): 문지기 다음(같은 지역, 길에서 벗어난 터). 2단계는 체력 반이 아니라 씨앗이
    // 깨질 때라 깨어난 줄이 제 것이다.
    Entry {
        kind: Kind::Roller,
        place: |s| s.cx_place_roller,
        lines: &[
            (Obs::Seen, |s| s.cx_roller_1),
            (Obs::Seen, |s| s.cx_roller_2),
            (Obs::Guess, |s| s.cx_roller_g),
            (Obs::Roused, |s| s.cx_roller_r),
        ],
    },
    Entry {
        kind: Kind::Overseer,
        place: |s| s.cx_place_winch,
        lines: &[
            (Obs::Seen, |s| s.cx_overseer_1),
            (Obs::Seen, |s| s.cx_overseer_2),
            (Obs::Guess, |s| s.cx_overseer_g),
            (Obs::Roused, |s| s.cx_roused),
        ],
    },
    // 고인 물의 뱀장어(0352 — 갱도의 필드 보스): 문지기 다음(같은 지역, 길에서 벗어난 터). 2단계는 자리를 옮겨 나오는 것이라
    // 깨어난 줄이 제 것이다.
    Entry {
        kind: Kind::Eel,
        place: |s| s.cx_place_eel,
        lines: &[
            (Obs::Seen, |s| s.cx_eel_1),
            (Obs::Seen, |s| s.cx_eel_2),
            (Obs::Guess, |s| s.cx_eel_g),
            (Obs::Roused, |s| s.cx_eel_r),
        ],
    },
    // 줄을 쥔 몸(0384 — 다섯째 문지기). 회색 박스: 수는 깨진 종지기의 것을 빌린다 — 줄은 그 수가 제 것이 될 때(0384 9절 3) 바꾼다.
    Entry {
        kind: Kind::Ropeholder,
        place: |s| s.cx_place_rope,
        lines: &[
            (Obs::Seen, |s| s.cx_ropeholder_1),
            (Obs::Seen, |s| s.cx_ropeholder_2),
            (Obs::Guess, |s| s.cx_ropeholder_g),
            (Obs::Roused, |s| s.cx_roused),
        ],
    },
    Entry {
        kind: Kind::Tremor,
        place: |s| s.stage5_name,
        lines: &[
            (Obs::Seen, |s| s.cx_tremor_1),
            (Obs::Seen, |s| s.cx_tremor_2),
            (Obs::Guess, |s| s.cx_tremor_g),
        ],
    },
    Entry {
        kind: Kind::Hanger,
        place: |s| s.stage5_name,
        lines: &[
            (Obs::Seen, |s| s.cx_hanger_1),
            (Obs::Seen, |s| s.cx_hanger_2),
            (Obs::Guess, |s| s.cx_hanger_g),
        ],
    },
    // 소리 삼키는 달팽이(0384 — 울림이 머무는 곳의 필드 보스): 그 지역의 잡몹 다음(회랑 곁방 — 회랑의 적과 함께 만난다).
    // 2단계는 덜 삼키고 뱉는 것이라 깨어난 줄이 제 것이다.
    Entry {
        kind: Kind::Snail,
        place: |s| s.cx_place_snail,
        lines: &[
            (Obs::Seen, |s| s.cx_snail_1),
            (Obs::Seen, |s| s.cx_snail_2),
            (Obs::Guess, |s| s.cx_snail_g),
            (Obs::Roused, |s| s.cx_snail_r),
        ],
    },
    // 뿌리의 안쪽의 잡몹(0386 6절): 엮인 잔재 · 뿌리 손 — 관찰 셋 + 짐작(0386 9절 6).
    Entry {
        kind: Kind::Bound,
        place: |s| s.stage6_name,
        lines: &[
            (Obs::Seen, |s| s.cx_bound_1),
            (Obs::Seen, |s| s.cx_bound_2),
            (Obs::Seen, |s| s.cx_bound_3),
            (Obs::Guess, |s| s.cx_bound_g),
        ],
    },
    Entry {
        kind: Kind::RootHand,
        place: |s| s.stage6_name,
        lines: &[
            (Obs::Seen, |s| s.cx_root_hand_1),
            (Obs::Seen, |s| s.cx_root_hand_2),
            (Obs::Seen, |s| s.cx_root_hand_3),
            (Obs::Guess, |s| s.cx_root_hand_g),
        ],
    },
    // 뿌리 들쥐(0386 6절 — 그 지역의 생명체, 덤비지 않는다): 도감에만. 이끼먹이처럼 관찰 둘 + 짐작.
    Entry {
        kind: Kind::RootRat,
        place: |s| s.stage6_name,
        lines: &[
            (Obs::Seen, |s| s.cx_root_rat_1),
            (Obs::Seen, |s| s.cx_root_rat_2),
            (Obs::Guess, |s| s.cx_root_rat_g),
            (Obs::Below, |s| s.cx_root_rat_below),
        ],
    },
    // 뿌리 뜯는 굴벌레(0386 9절 5 — 뿌리의 안쪽의 필드 보스): 그 지역의 잡몹 다음(회랑 곁방 — 회랑의 적과 함께 만난다). 2단계는
    // 땅속이 짧고 돌진을 잇는 것이라 깨어난 줄이 제 것이다.
    Entry {
        kind: Kind::Borer,
        place: |s| s.cx_place_borer,
        lines: &[
            (Obs::Seen, |s| s.cx_borer_1),
            (Obs::Seen, |s| s.cx_borer_2),
            (Obs::Guess, |s| s.cx_borer_g),
            (Obs::Roused, |s| s.cx_borer_r),
        ],
    },
    // 쥔 것(0386 — 여섯째 문지기): 제 싸움(9절 4)의 줄 — 손가락이 줄을 쥐고 당긴다 · 손바닥은 튕기고 마디가 닳는다. 2단계는 체력
    // 반이 아니라 손가락 셋이 펴질 때(`Enemy::clench`)라 깨어난 줄이 제 것이다.
    Entry {
        kind: Kind::Grasp,
        place: |s| s.cx_place_grasp,
        lines: &[
            (Obs::Seen, |s| s.cx_grasp_1),
            (Obs::Seen, |s| s.cx_grasp_2),
            (Obs::Guess, |s| s.cx_grasp_g),
            (Obs::Roused, |s| s.cx_grasp_r),
        ],
    },
    // 빈 자리의 잡몹(0388 6절): 실 감긴 잔재 · 모으는 것 — 관찰 셋 + 짐작(뿌리의 안쪽의 잡몹과 같은 꼴).
    Entry {
        kind: Kind::Strung,
        place: |s| s.stage7_name,
        lines: &[
            (Obs::Seen, |s| s.cx_strung_1),
            (Obs::Seen, |s| s.cx_strung_2),
            (Obs::Seen, |s| s.cx_strung_3),
            (Obs::Guess, |s| s.cx_strung_g),
        ],
    },
    Entry {
        kind: Kind::Gatherer,
        place: |s| s.stage7_name,
        lines: &[
            (Obs::Seen, |s| s.cx_gatherer_1),
            (Obs::Seen, |s| s.cx_gatherer_2),
            (Obs::Seen, |s| s.cx_gatherer_3),
            (Obs::Guess, |s| s.cx_gatherer_g),
        ],
    },
    // 실 거미(0388 6절 — 그 지역의 생명체, 덤비지 않는다): 도감에만. 들쥐처럼 관찰 둘 + 짐작.
    Entry {
        kind: Kind::ThreadSpider,
        place: |s| s.stage7_name,
        lines: &[
            (Obs::Seen, |s| s.cx_thread_spider_1),
            (Obs::Seen, |s| s.cx_thread_spider_2),
            (Obs::Guess, |s| s.cx_thread_spider_g),
            (Obs::Below, |s| s.cx_thread_spider_below),
        ],
    },
    // 실 먹는 좀벌레(0388 9절 5 — 빈 자리의 필드 보스): 그 지역의 잡몹 다음(회랑 곁방). 관찰 둘(갉아 가늘어진 다리 · 내려앉음과 두
    // 수) + 짐작 + 2단계(가는 다리가 빨리 내려앉고 돌진을 잇는다 — 깨어난 줄이 제 것이다).
    Entry {
        kind: Kind::Moth,
        place: |s| s.cx_place_moth,
        lines: &[
            (Obs::Seen, |s| s.cx_moth_1),
            (Obs::Seen, |s| s.cx_moth_2),
            (Obs::Guess, |s| s.cx_moth_g),
            (Obs::Roused, |s| s.cx_moth_r),
        ],
    },
    // 다시 맺힌 매듭(0388 7절 — 일곱째 문지기): 관찰 둘(매듭 셋 · 조이기, 울타리 · 휘두름) + 짐작(풀림) + 2단계(함께 당김 · 빈 자리의 고리).
    Entry {
        kind: Kind::Knot,
        place: |s| s.cx_place_knot,
        lines: &[
            (Obs::Seen, |s| s.cx_knot_1),
            (Obs::Seen, |s| s.cx_knot_2),
            (Obs::Guess, |s| s.cx_knot_g),
            (Obs::Roused, |s| s.cx_knot_r),
        ],
    },
    // 목마른 뿌리의 잡몹(0390 6절): 먼지 잔재 · 물 찾는 뿌리벌레 — 관찰 셋 + 짐작.
    Entry {
        kind: Kind::DustHusk,
        place: |s| s.stage8_name,
        lines: &[
            (Obs::Seen, |s| s.cx_dust_husk_1),
            (Obs::Seen, |s| s.cx_dust_husk_2),
            (Obs::Seen, |s| s.cx_dust_husk_3),
            (Obs::Guess, |s| s.cx_dust_husk_g),
        ],
    },
    Entry {
        kind: Kind::Grub,
        place: |s| s.stage8_name,
        lines: &[
            (Obs::Seen, |s| s.cx_grub_1),
            (Obs::Seen, |s| s.cx_grub_2),
            (Obs::Seen, |s| s.cx_grub_3),
            (Obs::Guess, |s| s.cx_grub_g),
        ],
    },
    // 물 나르는 작은 것(0390 6절 — 그 지역의 생명체, 덤비지 않는다): 관찰 둘 + 짐작.
    Entry {
        kind: Kind::WaterBearer,
        place: |s| s.stage8_name,
        lines: &[
            (Obs::Seen, |s| s.cx_water_bearer_1),
            (Obs::Seen, |s| s.cx_water_bearer_2),
            (Obs::Guess, |s| s.cx_water_bearer_g),
            (Obs::Below, |s| s.cx_water_bearer_below),
        ],
    },
    // 수액 찾는 사슴벌레(0390 7절 — 목마른 뿌리의 필드 보스): 관찰 둘(집기 · 들이받기와 기둥) + 짐작 + 2단계(토막).
    Entry {
        kind: Kind::Beetle,
        place: |s| s.cx_place_beetle,
        lines: &[
            (Obs::Seen, |s| s.cx_beetle_1),
            (Obs::Seen, |s| s.cx_beetle_2),
            (Obs::Guess, |s| s.cx_beetle_g),
            (Obs::Roused, |s| s.cx_beetle_r),
        ],
    },
    // 마른 우물지기(0390 7절 — 여덟째 문지기).
    Entry {
        kind: Kind::Wellkeeper,
        place: |s| s.cx_place_well,
        lines: &[
            (Obs::Seen, |s| s.cx_well_1),
            (Obs::Seen, |s| s.cx_well_2),
            (Obs::Guess, |s| s.cx_well_g),
            (Obs::Roused, |s| s.cx_well_r),
        ],
    },
    // 놓지 못한 실(0392 5절 — 아홉째 문지기). 회색 상자(9절 2 · 3): 줄은 지금 서 있는 꼴만 적었다 — 제 싸움(9절 5) 뒤에 다시 쓴다(9절 9).
    Entry {
        kind: Kind::Holdfast,
        place: |s| s.cx_place_hold,
        lines: &[
            (Obs::Seen, |s| s.cx_hold_1),
            (Obs::Seen, |s| s.cx_hold_2),
            (Obs::Guess, |s| s.cx_hold_g),
        ],
    },
    Entry {
        kind: Kind::Repeater,
        place: |s| s.cx_place_works,
        lines: &[
            (Obs::Seen, |s| s.cx_repeater_1),
            (Obs::Seen, |s| s.cx_repeater_2),
            (Obs::Docile, |s| s.cx_repeater_docile),
            (Obs::Guess, |s| s.cx_repeater_g),
            (Obs::Elite(Affix::Calling), |s| s.cx_elite_calling),
            // 뿌리 아래의 겹친 것(0392 6절): 부르고 되풀이하는 되풀이꾼.
            (Obs::Elite(Affix::Repeating), |s| s.cx_elite_repeating),
        ],
    },
    Entry {
        kind: Kind::Cartrider,
        place: |s| s.cx_place_works,
        lines: &[
            (Obs::Seen, |s| s.cx_cartrider_1),
            (Obs::Seen, |s| s.cx_cartrider_2),
            (Obs::Guess, |s| s.cx_cartrider_g),
        ],
    },
    Entry {
        kind: Kind::Packbearer,
        place: |s| s.cx_place_works,
        lines: &[
            (Obs::Seen, |s| s.cx_packbearer_1),
            (Obs::Seen, |s| s.cx_packbearer_2),
            (Obs::Seen, |s| s.cx_packbearer_3),
            (Obs::Guess, |s| s.cx_packbearer_g),
            (Obs::Elite(Affix::Repeating), |s| s.cx_elite_repeating),
        ],
    },
];

/// 종의 기록 이름(바꾸지 않는다 — `_` 없는 match: 새 종이면 컴파일러가 묻는다).
pub fn kind_key(k: Kind) -> &'static str {
    match k {
        Kind::Husk => "husk",
        Kind::Thorn => "thorn",
        Kind::Warden => "warden",
        Kind::Shell => "shell",
        Kind::Pod => "pod",
        Kind::Bellkeeper => "bellkeeper",
        Kind::Mossward => "mossward",
        Kind::Mossgrazer => "mossgrazer",
        Kind::Overseer => "overseer",
        Kind::Repeater => "repeater",
        Kind::Packbearer => "packbearer",
        Kind::Stag => "stag",
        Kind::Lampbearer => "lampbearer",
        Kind::Shrouded => "shrouded",
        Kind::Sporecap => "sporecap",
        Kind::Cartrider => "cartrider",
        Kind::Hermit => "hermit",
        Kind::Roller => "roller",
        Kind::Eel => "eel",
        Kind::Ropeholder => "ropeholder",
        Kind::Tremor => "tremor",
        Kind::Hanger => "hanger",
        Kind::Snail => "snail",
        Kind::Grasp => "grasp",
        Kind::Bound => "bound",
        Kind::Borer => "borer",
        Kind::RootHand => "root_hand",
        Kind::RootRat => "root_rat",
        Kind::Knot => "knot",
        Kind::Wellkeeper => "wellkeeper",
        Kind::Beetle => "beetle",
        Kind::WaterBearer => "water_bearer",
        Kind::Holdfast => "holdfast",
        Kind::Strung => "strung",
        Kind::Gatherer => "gatherer",
        Kind::Moth => "moth",
        Kind::ThreadSpider => "thread_spider",
        Kind::DustHusk => "dust_husk",
        Kind::Grub => "grub",
    }
}

fn affix_key(a: Affix) -> &'static str {
    match a {
        Affix::Hardened => "hardened",
        Affix::Repeating => "repeating",
        Affix::Lingering => "lingering",
        Affix::Splitting => "splitting",
        Affix::Calling => "calling",
    }
}

/// 이 줄의 기록 이름(이것이 기록에 있으면 줄이 열린다).
pub fn obs_key(k: Kind, o: Obs) -> String {
    let kk = kind_key(k);
    match o {
        Obs::Seen | Obs::Guess => kk.to_string(),
        Obs::Docile => format!("{kk}.docile"),
        Obs::Elite(a) => format!("{kk}.elite.{}", affix_key(a)),
        Obs::Roused => format!("{kk}.roused"),
        Obs::Below => format!("{kk}.below"),
    }
}

/// 이 적을 지금 보면 적히는 이름들(종 + 역할·성질·깨어남). `below` = 뿌리 아래에서 본다(0392 — 그 줄이 있는 종만 적는다).
pub fn seen_keys(e: &Enemy, below: bool) -> Vec<String> {
    let mut v = vec![obs_key(e.kind, Obs::Seen)];
    if below
        && ENTRIES
            .iter()
            .any(|x| x.kind == e.kind && x.lines.iter().any(|(o, _)| *o == Obs::Below))
    {
        v.push(obs_key(e.kind, Obs::Below));
    }
    if e.docile {
        v.push(obs_key(e.kind, Obs::Docile));
    }
    for a in e.affixes() {
        v.push(obs_key(e.kind, Obs::Elite(a)));
    }
    if e.roused {
        v.push(obs_key(e.kind, Obs::Roused));
    }
    v
}

/// 장신구가 나오는 곳(얻지 못한 것에 보인다 — `_` 없는 match).
pub fn charm_place(id: crate::charms::Id) -> Tr {
    use crate::charms::Id as C;
    match id {
        C::Shell | C::Feet | C::Hunger | C::Pouch => |s| s.cx_charm_shop,
        C::Ear => |s| s.cx_charm_ear,
        C::Hand => |s| s.cx_charm_hand,
        C::Cloth => |s| s.cx_charm_cloth,
        C::Jar => |s| s.cx_charm_jar,
        C::BellShard => |s| s.cx_charm_bellshard,
        C::StillBell => |s| s.cx_charm_stillbell,
        C::Doorknob => |s| s.cx_charm_doorknob,
        C::Sprout => |s| s.cx_charm_sprout,
        C::WetScale => |s| s.cx_charm_wetscale,
        C::Coil => |s| s.cx_charm_coil,
        C::ThreadLoop => |s| s.cx_charm_threadloop,
        C::SapBand => |s| s.cx_charm_sapband,
    }
}

/// 도감 칸의 보상(0265 — 사장 2026-11-21 "다른 도감들도 해제했을 때 소량의 보상이 있어야해"): 처음 적힌 적·처음 얻은 물건마다
/// 한 번, 기록 탭에서 확인 = 받기(여정과 같은 꼴). 잔불 조금 — 여정의 작은 목표(20~30)보다 작게.
pub const FOE_EMBERS: u32 = 10;
pub const THING_EMBERS: u32 = 15;

/// 받은 칸의 기록 이름(바꾸지 않는다): `<묶음>.<그것의 기록 키>` — 묶음은 `foe`·`charm`·`garb`·`weapon`.
pub fn paid_key(group: &str, key: &str) -> String {
    format!("{group}.{key}")
}

/// 본 것으로 적는 거리(m) — 적 시야(9m)와 같게: 깨어난 적을 이만큼 가까이에서 보면.
pub const SEE: f32 = 9.0;

/// 이 종을 봤나.
pub fn seen(record: &[String], k: Kind) -> bool {
    record.iter().any(|s| s == kind_key(k))
}

/// 열린 줄(관찰이면 거짓, 추측이면 참 — 줄 머리 `·` / `?`).
pub fn open_lines(record: &[String], e: &Entry) -> Vec<(bool, Tr)> {
    e.lines
        .iter()
        .filter(|(o, _)| record.contains(&obs_key(e.kind, *o)))
        .map(|&(o, t)| (o == Obs::Guess, t))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 0386 9절 6: 뿌리의 안쪽의 것(잡몹 둘 · 생명체 · 필드 보스 · 문지기)은 모두 관찰 둘 넘게 + 짐작 하나, 보스 둘의 깨어난 줄은
    /// 제 것(공용 `cx_roused`가 아니다 — 쥔 것의 2단계는 체력 반이 아니라 손가락 셋).
    #[test]
    fn the_inner_roots_entries_are_written_out() {
        let roused = crate::i18n::tr(|s| s.cx_roused);
        for k in [
            Kind::Bound,
            Kind::RootHand,
            Kind::RootRat,
            Kind::Borer,
            Kind::Grasp,
            // 빈 자리의 잡몹 둘(0388 9절 3)도 같은 꼴.
            Kind::Strung,
            Kind::Gatherer,
            // 빈 자리의 필드 보스(0388 9절 5) · 생명체 · 문지기(0388 9절 6)도.
            Kind::Moth,
            Kind::ThreadSpider,
            Kind::Knot,
            Kind::Wellkeeper,
            // 목마른 뿌리의 잡몹 둘(0390 9절 3)도.
            Kind::DustHusk,
            Kind::Grub,
            Kind::WaterBearer,
            Kind::Beetle,
        ] {
            let e = ENTRIES.iter().find(|e| e.kind == k).unwrap();
            let seen = e.lines.iter().filter(|(o, _)| *o == Obs::Seen).count();
            let guess = e.lines.iter().filter(|(o, _)| *o == Obs::Guess).count();
            assert!(seen >= 2 && guess == 1, "{k:?}");
            for (o, t) in e.lines {
                if *o == Obs::Roused {
                    assert_ne!(crate::i18n::tr(*t), roused, "{k:?}");
                }
            }
        }
        assert_eq!(kind_key(Kind::RootRat), "root_rat");
        assert_eq!(kind_key(Kind::ThreadSpider), "thread_spider");
    }

    /// 0265: 도감 칸의 보상 이름은 칸마다 하나(묶음이 달라도 겹치지 않는다) — 같은 이름이면 하나를 받으면 다른 칸도 받은 것이 된다.
    #[test]
    fn every_codex_bounty_has_its_own_record_name() {
        let mut keys: Vec<String> = ENTRIES
            .iter()
            .map(|e| paid_key("foe", kind_key(e.kind)))
            .collect();
        keys.extend(
            crate::charms::TABLE
                .iter()
                .map(|d| paid_key("charm", d.key)),
        );
        keys.extend(crate::garb::TABLE.iter().map(|d| paid_key("garb", d.key)));
        keys.extend(
            crate::weapons::IDS
                .iter()
                .map(|w| paid_key("weapon", w.key())),
        );
        let n = keys.len();
        keys.sort();
        keys.dedup();
        assert_eq!(keys.len(), n);
        assert!(
            keys.iter().all(|k| !k.contains(',')),
            "the record list is comma separated"
        );
        assert!(
            FOE_EMBERS > 0 && FOE_EMBERS <= THING_EMBERS && THING_EMBERS < 20,
            "small — below the smallest journey goal"
        );
    }

    /// 0341: 지역 표에 선 엘리트(종 × 성질)마다 도감에 그 줄이 있다 — 표에 성질을 더하고 도감을 잊으면 여기서 걸린다(등짐꾼의
    /// 되풀이 줄이 그렇게 빠져 있었다).
    #[test]
    fn every_placed_elite_has_its_line() {
        for def in crate::stage::STAGES.iter() {
            for &(_, kind, affix, also) in def.elites {
                let entry = ENTRIES.iter().find(|e| e.kind == kind).unwrap();
                for affix in std::iter::once(affix).chain(also) {
                    assert!(
                        entry.lines.iter().any(|l| l.0 == Obs::Elite(affix)),
                        "{}: {kind:?} {affix:?}",
                        def.find_prefix
                    );
                }
            }
        }
    }

    /// 0130: 모든 종이 도감에 한 번, 줄은 본 만큼 열린다 — 처음 보면 관찰·추측, 청소자·엘리트·깨어남은 그때.
    #[test]
    fn every_kind_has_one_entry_and_lines_open_as_you_see_more() {
        for d in crate::species::ALL.iter() {
            let n = ENTRIES.iter().filter(|e| e.kind == d.kind).count();
            assert_eq!(n, 1, "{:?}", d.kind);
        }
        let husk = &ENTRIES[0];
        assert!(open_lines(&[], husk).is_empty());
        let rec = vec!["husk".to_string()];
        let first = open_lines(&rec, husk);
        assert_eq!(first.len(), 3, "two observations and a guess");
        assert_eq!(first.iter().filter(|l| l.0).count(), 1, "one guess");
        let mut e = Enemy::new(Kind::Husk, macroquad::prelude::Vec3::ZERO);
        e.docile = true;
        e.make_elite(Affix::Lingering);
        let rec = seen_keys(&e, false);
        assert_eq!(rec, vec!["husk", "husk.docile", "husk.elite.lingering"]);
        assert_eq!(open_lines(&rec, husk).len(), 5);
        assert!(seen(&rec, Kind::Husk) && !seen(&rec, Kind::Thorn));
        // 뿌리 아래에서 봐도 그 줄이 없는 종에는 아무것도 더 적히지 않는다.
        assert_eq!(seen_keys(&e, true), rec);
    }

    /// 0392 6절 끝 · 9절 9: 앞 지역의 생명체 셋(들쥐 · 실 거미 · 물 나르는 작은 것)은 뿌리 아래에서 보면 줄 하나가 더 열린다 — 제
    /// 지역에서만 본 기록으로는 열리지 않고, 뿌리 아래에서 처음 봐도 앞의 관찰이 함께 열린다. 그 줄을 가진 것은 이 셋뿐이다.
    #[test]
    fn the_small_creatures_get_a_line_for_being_seen_below_the_roots() {
        let with: Vec<Kind> = ENTRIES
            .iter()
            .filter(|e| e.lines.iter().any(|(o, _)| *o == Obs::Below))
            .map(|e| e.kind)
            .collect();
        assert_eq!(with, [Kind::RootRat, Kind::ThreadSpider, Kind::WaterBearer]);
        for k in with {
            let entry = ENTRIES.iter().find(|e| e.kind == k).unwrap();
            let e = Enemy::new(k, macroquad::prelude::Vec3::ZERO);
            assert!(e.harmless(), "{k:?}");
            let home = seen_keys(&e, false);
            let below = seen_keys(&e, true);
            assert_eq!(home.len(), 1);
            assert_eq!(
                below,
                vec![kind_key(k).to_string(), format!("{}.below", kind_key(k))]
            );
            assert_eq!(
                open_lines(&below, entry).len(),
                open_lines(&home, entry).len() + 1
            );
            let (en, ko) = (&crate::i18n::EN, &crate::i18n::KO);
            let (_, line) = entry.lines.iter().find(|(o, _)| *o == Obs::Below).unwrap();
            assert!(line(ko).contains("뿌리 아래") && line(en).contains("Below the roots"));
        }
    }
}
