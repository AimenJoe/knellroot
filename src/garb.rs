//! 덧옷(0176): 몸에 걸치는 것 하나 — 줍는 물건(지도 `M` 숨은 물건 `stage::Find::Garb`)이고, 칸은 하나(장비 탭 다섯째 칸).
//! 사장 "방어구는 아이템이고 줍는거지, 거기에 뭐가 효과가 있을수도 있고. 다만, lore 에 맞게 너무 rpg 식은 말고"(2026-11-14).
//!
//! 그래서 방어력·받는 피해 숫자는 없다 — 덧옷은 **맞을 때 몸이 어떻게 되는가**(밀림 `knock`·휘청임 `flinch`)와 그 무게(구르기 기력)를
//! 바꾼다. 설명은 말로만(숫자는 장비 탭이 견줄 때만 보인다). 세계관: 떠난 사람들이 남긴 옷 — 누가 입었는지는 말하지 않는다.
//!
//! 가졌는지는 기록의 주운 숨은 물건(`finds` — 이름 `<스테이지>.garb.<n>`)으로 센다(조각과 같은 꼴 — 따로 가진 목록이 없다).
//! 걸친 것은 기록 `garb.worn`(키). 새 덧옷 = `Id` 한 줄 + 표 한 줄 + 지도 `M` 하나(그 스테이지의 n째) + 글 셋 + 모델 부위.
//! 몸에 걸친 모습은 아직 그리지 않는다(0157 — 생김새는 그림 먼저, 사장 확인 뒤).
use crate::i18n::{Strings, Tr};
use crate::stats::Mods;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Id {
    /// 해진 순례 망토 — 가볍다.
    Cloak,
    /// 뿌리껍질 덧옷 — 무겁다.
    Bark,
    /// 그을린 가죽 앞치마 — 덜 휘청인다.
    Apron,
    /// 물 긷는 이의 어깨걸이(0301) — 숨이 깊다: 기력이 많고 더디게 찬다.
    Yoke,
    /// 이끼 앉은 정원지기 겉옷(0301) — 젖어 있다: 속성이 빨리 쌓이고 더 밀린다.
    Moss,
    /// 등짐꾼의 멜빵 조끼(0301) — 주머니가 많다: 잔불을 더 거두고 더 휘청인다.
    Harness,
    /// 되풀이하던 이의 작업복(0301) — 손이 기억한다: 스킬이 빨리 돌아오고 구르기가 무겁다.
    Smock,
    /// 종지기의 긴 소매(0301) — 때를 안다: 패링 창이 넓고 기력이 더디게 찬다. 숨은 자리 없이 떨굼으로만.
    Sleeves,
}

pub struct Def {
    pub id: Id,
    /// 기록 키(바꾸지 않는다).
    pub key: &'static str,
    /// 숨은 물건 기록 이름(`stage::find_id` — 그 스테이지 지도의 몇째 `M`). 비었으면 숨은 자리가 없다(떨굼으로만 — `drops`).
    pub find: &'static str,
    /// 숨은 자리가 없는 덧옷(0301)이 떨굼에 드는 지역(스테이지의 `find_prefix`) — 숨은 자리가 있으면 비운다(그 자리의 지역부터, `region`).
    pub drops: &'static str,
    /// 모델 파일(`item_view` — 앞의 셋은 `garbs`, 0301의 다섯은 `garbs2`: 메뉴가 파일 한 벌을 그리기 한 번에 넘겨서 한 파일에 다 못 둔다).
    pub model: &'static str,
    /// 그 파일 안의 부위.
    pub node: &'static str,
    pub name: Tr,
    pub desc: Tr,
    pub flavor: Tr,
    /// 놓인 곳(도감 — 아직 못 찾았을 때도 보인다, 장신구의 `codex::charm_place`와 같은 결).
    pub place: Tr,
    pub mods: Mods,
}

/// 표 순서 = 보여 주는 순서(찾는 차례 — 성소 성벽길 · 성소 뿌리 굴 · 떠난 마을 거주지 · 0301의 다섯: 정원 둘 · 갱도 둘 · 떨굼 하나).
pub static TABLE: [Def; 8] = [
    Def {
        id: Id::Cloak,
        key: "cloak",
        find: "sanctuary.garb.0",
        drops: "",
        model: "garbs",
        node: "garb_cloak",
        name: |s: &Strings| s.garb_cloak,
        desc: |s: &Strings| s.garb_cloak_d,
        flavor: |s: &Strings| s.garb_cloak_f,
        place: |s: &Strings| s.cx_garb_cloak,
        mods: Mods {
            dodge_cost: 0.85,
            stamina_regen: 1.1,
            knock: 1.35,
            flinch: 1.2,
            ..Mods::NONE
        },
    },
    Def {
        id: Id::Bark,
        key: "bark",
        find: "sanctuary.garb.1",
        drops: "",
        model: "garbs",
        node: "garb_bark",
        name: |s: &Strings| s.garb_bark,
        desc: |s: &Strings| s.garb_bark_d,
        flavor: |s: &Strings| s.garb_bark_f,
        place: |s: &Strings| s.cx_garb_bark,
        mods: Mods {
            dodge_cost: 1.3,
            knock: 0.45,
            flinch: 0.55,
            ..Mods::NONE
        },
    },
    Def {
        id: Id::Apron,
        key: "apron",
        find: "village.garb.0",
        drops: "",
        model: "garbs",
        node: "garb_apron",
        name: |s: &Strings| s.garb_apron,
        desc: |s: &Strings| s.garb_apron_d,
        flavor: |s: &Strings| s.garb_apron_f,
        place: |s: &Strings| s.cx_garb_apron,
        mods: Mods {
            dodge_cost: 1.1,
            knock: 0.8,
            flinch: 0.6,
            ..Mods::NONE
        },
    },
    // 0301(사장 "더 여러 종류의 덧옷들 추가되어야함"): 다른 축의 다섯 — 기력의 통 ↔ 차는 빠르기 · 속성 ↔ 밀림 · 잔불 ↔ 휘청임 ·
    // 스킬 쿨타임 ↔ 구르기 · 패링 창 ↔ 기력 회복. 앞의 셋의 키 · 자리는 그대로(뒤에 붙인다).
    Def {
        id: Id::Yoke,
        key: "yoke",
        find: "garden.garb.1",
        drops: "",
        model: "garbs2",
        node: "garb_yoke",
        name: |s: &Strings| s.garb_yoke,
        desc: |s: &Strings| s.garb_yoke_d,
        flavor: |s: &Strings| s.garb_yoke_f,
        place: |s: &Strings| s.cx_garb_yoke,
        mods: Mods {
            stamina_max: 20.0,
            stamina_regen: 0.85,
            ..Mods::NONE
        },
    },
    Def {
        id: Id::Moss,
        key: "moss",
        find: "garden.garb.0",
        drops: "",
        model: "garbs2",
        node: "garb_moss",
        name: |s: &Strings| s.garb_moss,
        desc: |s: &Strings| s.garb_moss_d,
        flavor: |s: &Strings| s.garb_moss_f,
        place: |s: &Strings| s.cx_garb_moss,
        mods: Mods {
            ail: 1.2,
            knock: 1.25,
            ..Mods::NONE
        },
    },
    Def {
        id: Id::Harness,
        key: "harness",
        find: "works.garb.0",
        drops: "",
        model: "garbs2",
        node: "garb_harness",
        name: |s: &Strings| s.garb_harness,
        desc: |s: &Strings| s.garb_harness_d,
        flavor: |s: &Strings| s.garb_harness_f,
        place: |s: &Strings| s.cx_garb_harness,
        mods: Mods {
            ember: 1.15,
            flinch: 1.25,
            ..Mods::NONE
        },
    },
    Def {
        id: Id::Smock,
        key: "smock",
        find: "works.garb.1",
        drops: "",
        model: "garbs2",
        node: "garb_smock",
        name: |s: &Strings| s.garb_smock,
        desc: |s: &Strings| s.garb_smock_d,
        flavor: |s: &Strings| s.garb_smock_f,
        place: |s: &Strings| s.cx_garb_smock,
        mods: Mods {
            skill_cd: 0.9,
            dodge_cost: 1.15,
            ..Mods::NONE
        },
    },
    Def {
        id: Id::Sleeves,
        key: "sleeves",
        find: "",
        drops: "village",
        model: "garbs2",
        node: "garb_sleeves",
        name: |s: &Strings| s.garb_sleeves,
        desc: |s: &Strings| s.garb_sleeves_d,
        flavor: |s: &Strings| s.garb_sleeves_f,
        place: |s: &Strings| s.cx_garb_sleeves,
        mods: Mods {
            parry: 0.03,
            stamina_regen: 0.88,
            ..Mods::NONE
        },
    },
];

pub fn def(id: Id) -> &'static Def {
    TABLE
        .iter()
        .find(|d| d.id == id)
        .expect("every garment is in the table")
}

pub fn by_key(k: &str) -> Option<Id> {
    TABLE.iter().find(|d| d.key == k).map(|d| d.id)
}

/// 숨은 물건 이름 → 덧옷.
pub fn of_find(find: &str) -> Option<Id> {
    TABLE
        .iter()
        .find(|d| !d.find.is_empty() && d.find == find)
        .map(|d| d.id)
}

impl Def {
    /// 이 덧옷이 처음 나오는 지역(스테이지의 `find_prefix` — 떨굼의 문 `drops::first`): 숨은 자리의 지역, 없으면 `drops`.
    pub fn region(&self) -> &'static str {
        if self.find.is_empty() {
            self.drops
        } else {
            self.find.split('.').next().unwrap_or("")
        }
    }
}

/// 가진 덧옷(표 순서) — 주운 숨은 물건에서.
pub fn owned(finds: &[String]) -> Vec<Id> {
    TABLE
        .iter()
        .filter(|d| !d.find.is_empty() && finds.iter().any(|f| f == d.find))
        .map(|d| d.id)
        .collect()
}

/// 걸친 덧옷의 보정(없으면 아무것도).
pub fn mods(worn: Option<Id>) -> Mods {
    worn.map_or(Mods::NONE, |id| def(id).mods)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stats::Stats;

    /// 보정 하나가 맨몸보다 나은 손잡이 · 못한 손잡이의 수(덧옷이 쓰는 손잡이 — 낮을수록 좋은 것: 구르기 기력 · 밀림 · 휘청임 ·
    /// 스킬 쿨타임, 높을수록 좋은 것: 기력의 통 · 차는 빠르기 · 처치 시 기력 · 잔불 · 속성 게이지 · 패링 창).
    fn gives_and_pays(m: &Mods) -> (usize, usize) {
        let n = Mods::NONE;
        let lower = [
            (m.dodge_cost, n.dodge_cost),
            (m.knock, n.knock),
            (m.flinch, n.flinch),
            (m.skill_cd, n.skill_cd),
        ];
        let higher = [
            (m.stamina_max, n.stamina_max),
            (m.stamina_regen, n.stamina_regen),
            (m.kill_stamina, n.kill_stamina),
            (m.ember, n.ember),
            (m.ail, n.ail),
            (m.parry, n.parry),
        ];
        let gives = lower.iter().filter(|(a, b)| a < b).count()
            + higher.iter().filter(|(a, b)| a > b).count();
        let pays = lower.iter().filter(|(a, b)| a > b).count()
            + higher.iter().filter(|(a, b)| a < b).count();
        (gives, pays)
    }

    /// 0176: 덧옷은 받는 피해·체력 같은 "방어력" 숫자를 쓰지 않는다 — 몸이 맞음을 받는 꼴(밀림·휘청임)과 무게만 바꾼다.
    /// 그리고 셋은 서로 다른 몸이다(가벼움 = 덜 드는 구르기 + 더 밀림, 무거움 = 덜 밀림 + 더 드는 구르기).
    /// 0301: 여덟 벌 모두 **맞바꿈**이다 — 얻는 손잡이와 내는 손잡이가 적어도 하나씩(맨몸보다 그냥 나은 옷도, 그냥 못한 옷도 없다),
    /// 피해 · 체력 · 공격 속도는 건드리지 않고, 덧옷이 쓰는 손잡이 밖의 것은 그대로다.
    #[test]
    fn garments_change_how_the_body_takes_a_blow_not_a_defense_number() {
        for d in TABLE.iter() {
            let m = d.mods;
            assert_eq!((m.taken, m.hp, m.dmg), (0, 0, 0), "{}", d.key);
            let (gives, pays) = gives_and_pays(&m);
            assert!(
                gives >= 1 && pays >= 1,
                "{}: gives {gives}, pays {pays}",
                d.key
            );
            // 덧옷이 쓰는 손잡이만 바꾼다: 그것들을 맨몸 값으로 되돌리면 아무것도 안 바꾸는 보정이다.
            let rest = Mods {
                dodge_cost: 1.0,
                knock: 1.0,
                flinch: 1.0,
                skill_cd: 1.0,
                stamina_max: 0.0,
                stamina_regen: 1.0,
                kill_stamina: 0.0,
                ember: 1.0,
                ail: 1.0,
                parry: 0.0,
                ..m
            };
            assert_eq!(
                rest,
                Mods::NONE,
                "{} touches a handle garments do not use",
                d.key
            );
            // 덜 밀리는 옷은 구르기가 무겁다 — 공짜는 없다(0176). 더 밀리는 옷은 다른 데서 얻는다(위의 맞바꿈).
            if m.knock < 1.0 || m.flinch < 1.0 {
                assert!(m.dodge_cost > 1.0, "{}: steadier must be heavier", d.key);
            }
        }
        let s = |id| Stats::compute(&[mods(Some(id))]);
        assert!(s(Id::Bark).knock < s(Id::Apron).knock && s(Id::Apron).knock < s(Id::Cloak).knock);
        assert!(s(Id::Cloak).dodge_cost < s(Id::Apron).dodge_cost);
        assert_eq!(Stats::compute(&[mods(None)]), Stats::default());
    }

    /// 0301(사장의 늘 있는 규칙 "…무조건적으로 쎄지면 안됨"과 같은 결): 어느 덧옷도 다른 덧옷을 모든 손잡이에서 앞서지 않는다.
    #[test]
    fn no_garment_beats_another_on_every_handle() {
        // 손잡이마다 "좋을수록 큰 수"로(낮을수록 좋은 것은 뒤집는다).
        let score = |m: &Mods| {
            [
                -m.dodge_cost,
                -m.knock,
                -m.flinch,
                -m.skill_cd,
                m.stamina_max,
                m.stamina_regen,
                m.kill_stamina,
                m.ember,
                m.ail,
                m.parry,
            ]
        };
        for a in TABLE.iter() {
            for b in TABLE.iter().filter(|b| b.id != a.id) {
                let (sa, sb) = (score(&a.mods), score(&b.mods));
                let dominates = sa.iter().zip(&sb).all(|(x, y)| x >= y);
                assert!(
                    !dominates,
                    "{} is at least as good as {} everywhere",
                    a.key, b.key
                );
            }
        }
    }

    /// 0301: 다섯은 저마다 다른 축이다 — 얻는 손잡이가 서로 겹치지 않는다(앞의 셋은 구르기 ↔ 덜 휘청임의 한 축 위).
    #[test]
    fn the_new_garments_each_give_on_their_own_axis() {
        let s = |id| Stats::compute(&[mods(Some(id))]);
        let none = Stats::default();
        assert!(
            s(Id::Yoke).stamina_max > none.stamina_max
                && s(Id::Yoke).stamina_regen < none.stamina_regen
        );
        assert!(s(Id::Moss).ail > none.ail && s(Id::Moss).knock > none.knock);
        assert!(s(Id::Harness).ember > none.ember && s(Id::Harness).flinch > none.flinch);
        assert!(s(Id::Smock).skill_cd < none.skill_cd && s(Id::Smock).dodge_cost > none.dodge_cost);
        assert!(
            s(Id::Sleeves).parry > none.parry && s(Id::Sleeves).stamina_regen < none.stamina_regen
        );
    }

    /// 0176: 가진 것은 주운 숨은 물건에서 — 표의 기록 이름은 그 스테이지의 `M` 차례와 맞고(`stage` 시험이 지도를 본다), 키는 겹치지 않는다.
    #[test]
    fn owned_garments_come_from_finds_and_keys_are_unique() {
        assert!(owned(&[]).is_empty());
        let finds = vec![
            "village.garb.0".to_string(),
            "sanctuary.shard.0".to_string(),
        ];
        assert_eq!(owned(&finds), vec![Id::Apron]);
        for (i, a) in TABLE.iter().enumerate() {
            assert_eq!(by_key(a.key), Some(a.id));
            if a.find.is_empty() {
                assert_eq!(of_find(a.find), None);
                assert!(
                    !a.drops.is_empty(),
                    "{} has neither a place nor a drop region",
                    a.key
                );
            } else {
                assert_eq!(of_find(a.find), Some(a.id));
                assert!(
                    a.drops.is_empty(),
                    "{}: a placed garment drops from its own region",
                    a.key
                );
            }
            for b in TABLE.iter().skip(i + 1) {
                assert!(a.key != b.key && a.node != b.node);
                assert!(a.find.is_empty() || a.find != b.find);
            }
            assert!(
                a.node.starts_with("garb_"),
                "part names must not collide with charm keys"
            );
        }
    }

    /// 0176: 표의 기록 이름마다 그 스테이지 지도에 `M`이 있고(`<스테이지>.garb.<n>` = 그 지도의 n째 `M`), 지도의 `M`은 다 표에 있다 —
    /// 지도를 고치다 덧옷이 조용히 사라지거나 이름 없는 덧옷이 생기지 않게.
    #[test]
    fn every_garment_lies_on_its_stage_map() {
        use crate::stage::{find_id, Find, Level, STAGES};
        let mut on_maps = 0;
        for def in STAGES.iter() {
            let n = Level::parse(def.map).marks_of(Find::Garb.glyph()).count();
            on_maps += n;
            for k in 0..n {
                let id = find_id(def.find_prefix, Find::Garb, k);
                assert!(of_find(&id).is_some(), "{id} on the map has no garment");
            }
        }
        // 숨은 자리가 없는 덧옷(0301 — 떨굼으로만)은 지도에 없다: 그 지역이 있는 지역이어야 한다.
        let placed = TABLE.iter().filter(|d| !d.find.is_empty()).count();
        assert_eq!(on_maps, placed);
        for d in TABLE.iter() {
            assert!(
                STAGES.iter().any(|s| s.find_prefix == d.region()),
                "{}: no stage is called {:?}",
                d.key,
                d.region()
            );
        }
    }
}
