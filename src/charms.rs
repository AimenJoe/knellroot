//! 장신구 표(0064 M3, `docs/design/items.md` 3): 한 줄 = (기록 키, 이름, 설명, 보정). 세 칸에 낀 것이 `Stats`에 더해진다.
//! 기록 키(`key`)는 바꾸지 않는다(save.rs). 새 장신구 = `Id` 한 줄 + 표 한 줄 + 글 둘.
use crate::i18n::{Strings, Tr};
use crate::stats::Mods;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, PartialOrd, Ord)]
pub enum Id {
    Shell,
    Feet,
    Ear,
    Hunger,
    Hand,
    Pouch,
    /// 떠난 마을(0127 C6): 꿰맨 천 · 물 받는 항아리(상자) · 깨진 종 조각(종지기 첫 승리).
    Cloth,
    Jar,
    BellShard,
    /// 고요의 종(0270 D — 성소의 필드 보스 고요한 사슴을 처음 쓰러뜨리면): 스킬 대기가 짧아진다.
    StillBell,
    /// 빈 집의 문고리(0349 — 떠난 마을의 필드 보스 집 진 집게를 처음 쓰러뜨리면): 주는 자세 피해가 는다.
    Doorknob,
    /// 움튼 씨앗(0351 — 잔뿌리의 정원의 필드 보스 씨앗 굴리기를 처음 쓰러뜨리면): 적이 쓰러질 때마다 체력이 조금 돈다.
    Sprout,
    /// 젖은 비늘(0352 — 갱도의 필드 보스 고인 물의 뱀장어를 처음 쓰러뜨리면): 속성 게이지가 더 빨리 쌓인다.
    WetScale,
    /// 고요한 나선(0384 6 — 울림이 머무는 곳의 필드 보스 소리 삼키는 달팽이를 처음 쓰러뜨리면): 최대 스태미나가 는다.
    Coil,
    /// 좀먹은 실 고리(0388 10.6 — 빈 자리의 필드 보스 실 먹는 좀벌레를 처음 쓰러뜨리면): 원거리 공격(RB)의 피해가 는다.
    ThreadLoop,
    /// 굳은 수액 고리(0390 9절 5 — 목마른 뿌리의 필드 보스 수액 찾는 사슴벌레를 처음 쓰러뜨리면): 맞아도 덜 밀리고 덜 휘청인다.
    SapBand,
}

/// 낄 수 있는 칸 수.
pub const SLOTS: usize = 3;

/// 장신구의 종류(0224 — 사장 "조합이 가능/불가능할 수 있도록 목걸이·반지 등등 나눠야"): 칸마다 종류 하나, 장신구는 제 종류의
/// 칸에만 낀다 — 같은 종류 둘은 함께 낄 수 없다. 묶음은 하는 일로 갈랐다(같은 일을 겹쳐 쌓지 못하게):
/// 목걸이 = 살림과 감각(패링 창·등잔·잔불) · 반지 = 손의 힘(강타·열린 틈·쓰러뜨림의 기력) · 팔찌 = 몸(체력·회피).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Neck,
    Ring,
    Bracelet,
}

/// 칸의 종류(칸 번호 = 기록 `charm.worn`의 자리).
pub const SLOT_KINDS: [Kind; SLOTS] = [Kind::Neck, Kind::Ring, Kind::Bracelet];

impl Kind {
    /// 이 종류의 칸.
    pub fn slot(self) -> usize {
        self as usize
    }

    pub fn name(self) -> Tr {
        match self {
            Kind::Neck => |s| s.charm_kind_neck,
            Kind::Ring => |s| s.charm_kind_ring,
            Kind::Bracelet => |s| s.charm_kind_bracelet,
        }
    }
}

impl Id {
    /// 종류(`_` 없는 match — 새 장신구는 여기서 종류를 정한다).
    pub fn kind(self) -> Kind {
        match self {
            // 고요의 종(0270 D)도 목걸이 — 목에 거는 종이고, 다른 목걸이(패링 창·등잔·잔불)와 하는 일이 겹치지 않는다.
            // 젖은 비늘(0352)도 목걸이 — 끈에 꿰어 거는 비늘이고, 감각 쪽(속성이 배는 빠르기)이다. 다른 목걸이(패링 창 · 등잔 ·
            // 잔불 · 스킬 대기)와 하는 일이 겹치지 않는다.
            Id::Ear | Id::Jar | Id::Pouch | Id::StillBell | Id::WetScale => Kind::Neck,
            // 빈 집의 문고리(0349)는 반지 — 고리이고, 손의 힘(자세를 깎는 힘)이다. 다른 반지(강타 · 열린 틈 · 쓰러뜨림의 기력)와
            // 하는 일이 겹치지 않는다.
            // 좀먹은 실 고리(0388 10.6)도 반지 — 손가락에 감는 실 고리이고, 손의 힘(손을 떠난 것의 세기)이다. 다른 반지(강타 · 열린
            // 틈 · 쓰러뜨림의 기력 · 자세 피해)와 하는 일이 겹치지 않는다.
            Id::Hand | Id::BellShard | Id::Hunger | Id::Doorknob | Id::ThreadLoop => Kind::Ring,
            // 움튼 씨앗(0351)은 팔찌 — 손목에 묶는 씨앗이고, 몸을 지키는 쪽(회복)이다. 다른 팔찌(체력 · 회피 · 기력)와 하는 일이
            // 겹치지 않는다.
            // 고요한 나선(0384 6)도 팔찌 — 손목에 감는 껍데기 조각이고, 몸 쪽(숨의 길이)이다. 다른 팔찌(체력 · 회피 · 기력의 차는
            // 빠르기 · 회복)와 하는 일이 겹치지 않는다.
            // 굳은 수액 고리(0390 9절 5)도 팔찌 — 손목에 감는 고리이고, 몸 쪽(버티는 힘)이다. 다른 팔찌와 하는 일이 겹치지 않는다.
            Id::Shell | Id::Cloth | Id::Feet | Id::Sprout | Id::Coil | Id::SapBand => {
                Kind::Bracelet
            }
        }
    }
}

/// 낀 것을 제 종류의 칸에 앉힌다(0224 — 옛 기록의 낀 것을 옮긴다): 같은 종류가 둘이면 앞 칸의 것이 남고 뒤의 것은 벗는다
/// (가진 것에는 그대로 있다).
pub fn seat(worn: [Option<Id>; SLOTS]) -> [Option<Id>; SLOTS] {
    let mut out = [None; SLOTS];
    for id in worn.into_iter().flatten() {
        let k = id.kind().slot();
        if out[k].is_none() {
            out[k] = Some(id);
        }
    }
    out
}

pub struct Def {
    pub id: Id,
    /// 기록 키(바꾸지 않는다).
    pub key: &'static str,
    pub name: Tr,
    pub desc: Tr,
    /// 세계 안의 말 한 줄(0129 C4 — 출처와 기능을 잇는다, lore ecology "장신구 = 옛 흔적"). 장비 창 설명 아래 옅게.
    pub flavor: Tr,
    pub mods: Mods,
}

/// 표 순서 = 보여 주는 순서.
pub static TABLE: [Def; 16] = [
    Def {
        id: Id::Shell,
        key: "shell",
        name: |s: &Strings| s.charm_shell,
        desc: |s: &Strings| s.charm_shell_d,
        flavor: |s: &Strings| s.charm_shell_f,
        mods: Mods {
            hp: 10,
            ..Mods::NONE
        },
    },
    Def {
        id: Id::Feet,
        key: "feet",
        name: |s: &Strings| s.charm_feet,
        desc: |s: &Strings| s.charm_feet_d,
        flavor: |s: &Strings| s.charm_feet_f,
        mods: Mods {
            taken: 10,
            dodge_cost: 0.8,
            ..Mods::NONE
        },
    },
    Def {
        id: Id::Ear,
        key: "ear",
        name: |s: &Strings| s.charm_ear,
        desc: |s: &Strings| s.charm_ear_d,
        flavor: |s: &Strings| s.charm_ear_f,
        mods: Mods {
            parry: 0.04,
            ..Mods::NONE
        },
    },
    Def {
        id: Id::Hunger,
        key: "hunger",
        name: |s: &Strings| s.charm_hunger,
        desc: |s: &Strings| s.charm_hunger_d,
        flavor: |s: &Strings| s.charm_hunger_f,
        mods: Mods {
            flask: -1,
            kill_stamina: 25.0,
            ..Mods::NONE
        },
    },
    Def {
        id: Id::Hand,
        key: "hand",
        name: |s: &Strings| s.charm_hand,
        desc: |s: &Strings| s.charm_hand_d,
        flavor: |s: &Strings| s.charm_hand_f,
        mods: Mods {
            heavy_dmg: 10,
            ..Mods::NONE
        },
    },
    Def {
        id: Id::Pouch,
        key: "pouch",
        name: |s: &Strings| s.charm_pouch,
        desc: |s: &Strings| s.charm_pouch_d,
        flavor: |s: &Strings| s.charm_pouch_f,
        mods: Mods {
            ember: 1.25,
            ..Mods::NONE
        },
    },
    Def {
        id: Id::Cloth,
        key: "cloth",
        name: |s: &Strings| s.charm_cloth,
        desc: |s: &Strings| s.charm_cloth_d,
        flavor: |s: &Strings| s.charm_cloth_f,
        mods: Mods {
            hp: 10,
            stamina_regen: 0.9,
            ..Mods::NONE
        },
    },
    Def {
        id: Id::Jar,
        key: "jar",
        name: |s: &Strings| s.charm_jar,
        desc: |s: &Strings| s.charm_jar_d,
        flavor: |s: &Strings| s.charm_jar_f,
        mods: Mods {
            flask: -1,
            heal: 10,
            ..Mods::NONE
        },
    },
    Def {
        id: Id::BellShard,
        key: "bellshard",
        name: |s: &Strings| s.charm_bellshard,
        desc: |s: &Strings| s.charm_bellshard_d,
        flavor: |s: &Strings| s.charm_bellshard_f,
        mods: Mods {
            opened_dmg: 10,
            ..Mods::NONE
        },
    },
    // 고요의 종(0270 D): 스킬 대기 −10% — 장신구 가운데 스킬 대기를 건드리는 것은 이것뿐이다(아이템 옵션 `affix_cd` 한 줄의
    // 가장 큰 단과 같은 크기). 받는 피해·패링 창·회피는 건드리지 않는다.
    Def {
        id: Id::StillBell,
        key: "stillbell",
        name: |s: &Strings| s.charm_stillbell,
        desc: |s: &Strings| s.charm_stillbell_d,
        flavor: |s: &Strings| s.charm_stillbell_f,
        mods: Mods {
            skill_cd: 0.9,
            ..Mods::NONE
        },
    },
    // 빈 집의 문고리(0349): 주는 자세 피해 +10% — 장신구 가운데 자세 피해를 건드리는 것은 이것뿐이다(힘 한 단 +8%보다 조금 크고
    // 아이템 옵션 한 줄의 크기 — 고요의 종과 같은 급). 주는 피해 · 받는 피해 · 패링 창은 건드리지 않는다.
    Def {
        id: Id::Doorknob,
        key: "doorknob",
        name: |s: &Strings| s.charm_doorknob,
        desc: |s: &Strings| s.charm_doorknob_d,
        flavor: |s: &Strings| s.charm_doorknob_f,
        mods: Mods {
            poise: 1.1,
            ..Mods::NONE
        },
    },
    // 움튼 씨앗(0351): 적이 쓰러질 때마다 체력 +2 — 장신구 가운데 쓰러뜨림의 회복은 이것뿐이다(낫의 보조특성 "거두는 손"과 같은
    // 크기 · 같은 칸이라 낫을 쥐면 더해진다). 등잔 횟수 · 한 모금 · 최대 체력은 건드리지 않는다.
    Def {
        id: Id::Sprout,
        key: "sprout",
        name: |s: &Strings| s.charm_sprout,
        desc: |s: &Strings| s.charm_sprout_d,
        flavor: |s: &Strings| s.charm_sprout_f,
        mods: Mods {
            kill_heal: 2,
            ..Mods::NONE
        },
    },
    // 젖은 비늘(0352): 속성 게이지가 쌓이는 양 +15% — 장신구 가운데 속성 게이지를 건드리는 것은 이것뿐이다(아이템 옵션
    // `affix_build`의 가장 큰 단보다 작고, 이끼 덧옷의 +20%와 곱해진다). 서리만 올리는 칸은 `Mods`에 없어 모든 속성에 든다.
    Def {
        id: Id::WetScale,
        key: "wetscale",
        name: |s: &Strings| s.charm_wetscale,
        desc: |s: &Strings| s.charm_wetscale_d,
        flavor: |s: &Strings| s.charm_wetscale_f,
        mods: Mods {
            ail: 1.15,
            ..Mods::NONE
        },
    },
    // 고요한 나선(0384 6): 최대 스태미나 +16 — 장신구 가운데 최대 스태미나를 건드리는 것은 이것뿐이다(레벨 기력 두 단과 같은
    // 크기, 멍에 덧옷의 +20보다 작고 더해진다). 차는 빠르기 · 회피 기력은 건드리지 않는다.
    Def {
        id: Id::Coil,
        key: "coil",
        name: |s: &Strings| s.charm_coil,
        desc: |s: &Strings| s.charm_coil_d,
        flavor: |s: &Strings| s.charm_coil_f,
        mods: Mods {
            stamina_max: 16.0,
            ..Mods::NONE
        },
    },
    // 좀먹은 실 고리(0388 10.6): 원거리 공격(종류의 RB — 사격 무기의 볼트 · 화살은 아니다) 피해 +3 — 장신구 가운데 원거리 피해를
    // 건드리는 것은 이것뿐이다(완드를 멘 보조특성 "뜻 모를 말" +2와 같은 칸이라 더해진다, 바탕 20의 15%). 평타 · 강타 · 받는 피해는
    // 건드리지 않는다.
    Def {
        id: Id::ThreadLoop,
        key: "threadloop",
        name: |s: &Strings| s.charm_threadloop,
        desc: |s: &Strings| s.charm_threadloop_d,
        flavor: |s: &Strings| s.charm_threadloop_f,
        mods: Mods {
            toss_dmg: 3,
            ..Mods::NONE
        },
    },
    // 굳은 수액 고리(0390 9절 5): 맞을 때 밀리는 것 −40% · 휘청이는 것 −15% — 장신구 가운데 이 둘을 건드리는 것은 이것뿐이다(덧옷의
    // 것과는 곱한다). 받는 피해는 그대로다 — 버티는 힘이지 단단함이 아니다.
    Def {
        id: Id::SapBand,
        key: "sapband",
        name: |s: &Strings| s.charm_sapband,
        desc: |s: &Strings| s.charm_sapband_d,
        flavor: |s: &Strings| s.charm_sapband_f,
        mods: Mods {
            knock: 0.6,
            flinch: 0.85,
            ..Mods::NONE
        },
    },
];

impl Def {
    /// 그림의 부위(`charms.glb` — `item_view`): 이름은 기록 키와 같다. 필드 보스의 둘만 아직 제 부위가 없어 빌린다 — 빈 집의
    /// 문고리(0349)는 같은 마을의 놋쇠 물건(깨진 종 조각), 움튼 씨앗(0351)은 둥근 주머니(잔불 주머니). 보스의 몸과 함께 그림
    /// 차례에 제 부위를 짓고 그 갈래를 지운다.
    pub fn part(&self) -> &'static str {
        match self.id {
            Id::Doorknob => "bellshard",
            Id::Sprout => "pouch",
            // 젖은 비늘(0352)은 얇은 딱지 조각(등딱지 조각)의 것을 빌린다.
            Id::WetScale => "shell",
            // 고요한 나선(0384 6)도 껍데기 조각이라 등딱지 조각의 것을 빌린다.
            Id::Coil => "shell",
            // 좀먹은 실 고리(0388 10.6)는 실이 감긴 천(꿰맨 천)의 것을 빌린다.
            Id::ThreadLoop => "cloth",
            // 굳은 수액 고리(0390 9절 5)는 흐린 병의 것을 빌린다 — 굳은 방울이 비치는 빛.
            Id::SapBand => "jar",
            Id::Shell
            | Id::Cloth
            | Id::Ear
            | Id::Hunger
            | Id::Hand
            | Id::Pouch
            | Id::Feet
            | Id::Jar
            | Id::BellShard
            | Id::StillBell => self.key,
        }
    }
}

pub fn def(id: Id) -> &'static Def {
    TABLE
        .iter()
        .find(|d| d.id == id)
        .expect("every charm has a row")
}

pub fn by_key(key: &str) -> Option<Id> {
    TABLE.iter().find(|d| d.key == key).map(|d| d.id)
}

/// 낀 장신구들의 보정.
pub fn mods(worn: &[Option<Id>; SLOTS]) -> Vec<Mods> {
    worn.iter().flatten().map(|&id| def(id).mods).collect()
}

/// 기록 글: 가진 것 = "shell,ear", 낀 것 = "shell,,ear"(빈 칸은 비움).
pub fn encode_owned(owned: &[Id]) -> String {
    owned
        .iter()
        .map(|&i| def(i).key)
        .collect::<Vec<_>>()
        .join(",")
}

pub fn decode_owned(s: &str) -> Vec<Id> {
    let mut v: Vec<Id> = s.split(',').filter_map(|k| by_key(k.trim())).collect();
    v.sort();
    v.dedup();
    v
}

pub fn encode_worn(worn: &[Option<Id>; SLOTS]) -> String {
    worn.iter()
        .map(|w| w.map_or("", |i| def(i).key))
        .collect::<Vec<_>>()
        .join(",")
}

/// 낀 것은 가진 것만, 같은 것은 한 칸에만, 제 종류의 칸에만.
pub fn decode_worn(s: &str, owned: &[Id]) -> [Option<Id>; SLOTS] {
    let mut out = [None; SLOTS];
    for (slot, k) in out.iter_mut().zip(s.split(',')) {
        *slot = by_key(k.trim()).filter(|i| owned.contains(i));
    }
    for i in 1..SLOTS {
        if out[..i].contains(&out[i]) && out[i].is_some() {
            out[i] = None;
        }
    }
    // 제 종류의 칸으로(0224 — 옛 기록은 아무 칸에나 끼워져 있다).
    seat(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 0278 R18: 장신구 · 덧옷 · 종류의 보조특성 표의 보정을 `..Mods::NONE`으로 줄여 써도 값이 그대로다 — 줄마다의 `Mods`와
    /// `Stats::compute`의 결과(Debug 글)가 고정 파일과 같다. 일부러 값을 바꿨으면 `CHARM_FIXTURE_WRITE=1 cargo test charm_fixture`.
    #[test]
    fn charm_and_garb_mods_match_the_charm_fixture() {
        use crate::stats::Stats;
        const FILE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/charm_fixture.txt");
        let mut text = String::new();
        for d in &TABLE {
            text += &format!(
                "charm {}\n{:?}\n{:?}\n",
                d.key,
                d.mods,
                Stats::compute(&[d.mods])
            );
        }
        for d in &crate::garb::TABLE {
            text += &format!(
                "garb {}\n{:?}\n{:?}\n",
                d.key,
                d.mods,
                Stats::compute(&[d.mods])
            );
        }
        let none = crate::garb::mods(None);
        text += &format!("garb none\n{:?}\n{:?}\n", none, Stats::compute(&[none]));
        for c in crate::weapons::CLASSES {
            let m = c.sub.mods;
            text += &format!("sub {:?}\n{:?}\n{:?}\n", c.class, m, Stats::compute(&[m]));
        }
        if std::env::var("CHARM_FIXTURE_WRITE").is_ok() {
            std::fs::write(FILE, &text).expect("write charm_fixture.txt");
            return;
        }
        let was = std::fs::read_to_string(FILE).expect("charm_fixture.txt");
        assert_eq!(text, was, "a table's mods changed");
    }

    #[test]
    fn the_table_has_unique_keys_and_every_id_once() {
        let mut keys: Vec<&str> = TABLE.iter().map(|d| d.key).collect();
        keys.sort();
        keys.dedup();
        assert_eq!(keys.len(), TABLE.len());
        for d in &TABLE {
            assert_eq!(def(d.id).key, d.key);
            assert_eq!(by_key(d.key), Some(d.id));
        }
    }

    #[test]
    fn owned_and_worn_round_trip_and_bad_records_are_cleaned() {
        let owned = vec![Id::Shell, Id::Ear, Id::Pouch];
        assert_eq!(decode_owned(&encode_owned(&owned)), owned);
        let worn = [Some(Id::Ear), None, Some(Id::Shell)];
        assert_eq!(decode_worn(&encode_worn(&worn), &owned), worn);
        // 가지지 않은 것·모르는 키·같은 것 두 칸은 빈다.
        assert_eq!(
            decode_worn("hand,nope,ear", &owned),
            [Some(Id::Ear), None, None],
            "the ear is a necklace: it moves to the necklace slot"
        );
        assert_eq!(decode_worn("ear,ear,", &owned), [Some(Id::Ear), None, None]);
        assert_eq!(decode_owned("ear,ear,,zzz,shell"), vec![Id::Shell, Id::Ear]);
    }

    /// 0224: 종류는 셋, 종류마다 칸 하나, 장신구는 종류마다 고르게 — 같은 종류 둘은 함께 못 낀다(앞 칸의 것이 남는다).
    /// 같은 일을 하는 것끼리 한 종류다: 체력을 주는 둘(껍질·천)·피해를 더하는 둘(손·종 조각)은 겹쳐 쌓지 못한다.
    /// 0270 D: 장신구가 열이 되어(고요의 종) 셋씩 꼭 같을 수 없다 — 종류끼리의 수는 하나까지만 다르다.
    #[test]
    fn charms_have_kinds_and_only_one_of_a_kind_is_worn() {
        let count = |k: &Kind| TABLE.iter().filter(|d| d.id.kind() == *k).count();
        for (i, k) in SLOT_KINDS.iter().enumerate() {
            assert_eq!(k.slot(), i);
            assert!(count(k) >= 3, "{k:?}");
        }
        let (most, least) = (
            SLOT_KINDS.iter().map(count).max().unwrap(),
            SLOT_KINDS.iter().map(count).min().unwrap(),
        );
        assert!(most - least <= 1, "kinds stay even: {most} vs {least}");
        assert_eq!(Id::StillBell.kind(), Kind::Neck);
        assert_eq!(Id::Doorknob.kind(), Kind::Ring);
        assert_eq!(Id::Sprout.kind(), Kind::Bracelet);
        assert_eq!(Id::WetScale.kind(), Kind::Neck);
        assert_eq!(Id::Coil.kind(), Kind::Bracelet);
        assert_eq!(Id::ThreadLoop.kind(), Kind::Ring);
        assert_eq!(Id::Shell.kind(), Id::Cloth.kind());
        assert_eq!(Id::Hand.kind(), Id::BellShard.kind());
        assert_ne!(
            Id::Ear.kind(),
            Id::BellShard.kind(),
            "parry and its payoff still combine"
        );
        assert_eq!(
            seat([Some(Id::Shell), Some(Id::Cloth), Some(Id::Ear)]),
            [Some(Id::Ear), None, Some(Id::Shell)]
        );
        assert_eq!(
            seat([None, Some(Id::Hand), None]),
            [None, Some(Id::Hand), None]
        );
    }

    #[test]
    fn every_charm_trades_or_helps_and_the_tradeoffs_are_real() {
        use crate::stats::Stats;
        let base = Stats::default();
        for d in &TABLE {
            let s = Stats::compute(&[d.mods]);
            assert_ne!(s, base, "{:?} changes something", d.id);
        }
        let feet = Stats::compute(&[def(Id::Feet).mods]);
        assert!(feet.dodge_cost < 1.0 && feet.taken == 10);
        let hunger = Stats::compute(&[def(Id::Hunger).mods]);
        assert!(hunger.kill_stamina > 0.0 && hunger.flask == base.flask - 1);
        // 무거운 손(0127, 0126 모의 — 평타 +한 눈금(옛 +1)이 싸움 시간을 반으로 줄였다): 강타(패링 반격 포함)에만.
        let hand = Stats::compute(&[def(Id::Hand).mods]);
        assert!(hand.heavy_dmg == 10 && hand.dmg == 0 && hand.atk_speed == 1.0);
        // 떠난 마을(0127): 맞바꿈 둘 + 열린 틈.
        let cloth = Stats::compute(&[def(Id::Cloth).mods]);
        assert!(cloth.max_hp == base.max_hp + 10 && cloth.stamina_regen < 1.0);
        let jar = Stats::compute(&[def(Id::Jar).mods]);
        assert!(jar.heal == 10 && jar.flask == base.flask - 1);
        assert_eq!(Stats::compute(&[def(Id::BellShard).mods]).opened_dmg, 10);
        // 고요의 종(0270 D): 스킬 대기만 — 받는 피해·패링 창·회피는 그대로(0095 원칙 2 · 0176), 다른 장신구는 스킬 대기를 안 건드린다.
        let bell = Stats::compute(&[def(Id::StillBell).mods]);
        assert!(bell.skill_cd < 1.0 && bell.taken == 0 && bell.parry == base.parry);
        assert_eq!(bell.dodge_cost, base.dodge_cost);
        assert!(TABLE
            .iter()
            .filter(|d| d.id != Id::StillBell)
            .all(|d| d.mods.skill_cd == 1.0));
        // 빈 집의 문고리(0349): 주는 자세 피해만 — 주는 피해 · 받는 피해 · 패링 창은 그대로, 다른 장신구는 자세 피해를 안 건드린다.
        let knob = Stats::compute(&[def(Id::Doorknob).mods]);
        assert!(knob.poise > base.poise && knob.dmg == 0 && knob.taken == 0);
        assert_eq!(knob.parry, base.parry);
        assert!(TABLE
            .iter()
            .filter(|d| d.id != Id::Doorknob)
            .all(|d| d.mods.poise == 1.0));
        // 움튼 씨앗(0351): 쓰러뜨림의 회복만 — 등잔 · 최대 체력 · 주는 피해는 그대로, 다른 장신구는 쓰러뜨림의 회복을 안 건드린다.
        let seed = Stats::compute(&[def(Id::Sprout).mods]);
        assert!(seed.kill_heal > base.kill_heal && seed.dmg == 0 && seed.taken == 0);
        assert_eq!(
            (seed.max_hp, seed.flask, seed.heal),
            (base.max_hp, base.flask, base.heal)
        );
        assert!(TABLE
            .iter()
            .filter(|d| d.id != Id::Sprout)
            .all(|d| d.mods.kill_heal == 0));
        // 젖은 비늘(0352): 속성 게이지만 — 주는 피해 · 받는 피해 · 최대 체력은 그대로, 다른 장신구는 속성 게이지를 안 건드린다.
        let scale = Stats::compute(&[def(Id::WetScale).mods]);
        assert!(scale.ail > base.ail && scale.dmg == 0 && scale.taken == 0);
        assert_eq!(scale.max_hp, base.max_hp);
        assert!(TABLE
            .iter()
            .filter(|d| d.id != Id::WetScale)
            .all(|d| d.mods.ail == 1.0));
        // 고요한 나선(0384 6): 최대 스태미나만 — 차는 빠르기 · 회피 기력 · 최대 체력은 그대로, 다른 장신구는 최대 스태미나를 안 건드린다.
        let coil = Stats::compute(&[def(Id::Coil).mods]);
        assert!(coil.stamina_max > base.stamina_max && coil.dmg == 0 && coil.taken == 0);
        assert_eq!(
            (coil.max_hp, coil.stamina_regen, coil.dodge_cost),
            (base.max_hp, base.stamina_regen, base.dodge_cost)
        );
        assert!(TABLE
            .iter()
            .filter(|d| d.id != Id::Coil)
            .all(|d| d.mods.stamina_max == 0.0));
        // 좀먹은 실 고리(0388 10.6): 원거리 피해만 — 평타 · 강타 · 받는 피해는 그대로, 다른 장신구는 원거리 피해를 안 건드린다.
        let lp = Stats::compute(&[def(Id::ThreadLoop).mods]);
        assert!(lp.toss_dmg > base.toss_dmg && lp.dmg == 0 && lp.taken == 0);
        assert_eq!(
            (lp.light_dmg, lp.heavy_dmg, lp.max_hp),
            (base.light_dmg, base.heavy_dmg, base.max_hp)
        );
        assert!(TABLE
            .iter()
            .filter(|d| d.id != Id::ThreadLoop)
            .all(|d| d.mods.toss_dmg == 0));
        // 0129 C4: 모든 장신구에 세계 안의 말 한 줄 — 수치 글과 다르다.
        for d in &TABLE {
            let s = crate::i18n::s();
            assert!(
                !(d.flavor)(s).is_empty() && (d.flavor)(s) != (d.desc)(s),
                "{:?}",
                d.id
            );
        }
    }
}
