//! 아이템 인스턴스와 랜덤 옵션(0223 V4 — 사장 답 1 "적게, 숫자만"). 아이템 하나 = 바탕(무기·방패·장신구) + 등급 + 옵션 0~2줄(넷째 칸의 벼린 단은 0308에서 걷었다 — 글에는 0으로 남는다).
//! 옵션은 **숫자만**(`stats::Mods`의 한 칸씩 — 동작을 바꾸는 효과는 고유 아이템의 몫, V5), 세기는 세 단, **지역이 세기의 상한**이다.
//! 받는 피해를 줄이는 옵션·패링 창을 넓히는 옵션은 없다("방어는 손" — 0095 원칙 2, 시험).
//!
//! 이 파일은 순수한 규칙이다: 옵션 표·굴리기(씨앗이 같으면 같은 아이템)·기록의 글 꼴·`Mods`. 가방과 떨굼은 다음 걸음(V4b·V4c).

use crate::stats::Mods;
use crate::{charms, garb, shield, weapons};

/// 아이템의 바탕.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Base {
    Weapon(weapons::Id),
    Shield(shield::Id),
    Charm(charms::Id),
    /// 덧옷(0291 — 사장 "갑옷에도 여러 특성이 붙고 드롭되는 아이템이어야 해"): 바탕의 몫(밀림 · 휘청임 · 구르기 무게, 0176)은 그대로,
    /// 옵션은 몸의 살림(기력 · 기력 회복 · 쓰러뜨림의 기력 · 잔불) — 방어력 · 받는 피해 숫자는 없다.
    Garb(garb::Id),
}

/// 등급: 옵션의 줄 수(보통 0 · 단단한 1 · 드문 2). 고유는 정해진 것(굴리지 않는다 — 표는 V5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rarity {
    Plain,
    Sturdy,
    Rare,
    Unique,
}

impl Rarity {
    /// 등급의 차례(0 = 보통 … 3 = 고유) — 떨어질 때의 이펙트·빛기둥의 크기.
    pub fn rank(self) -> u8 {
        match self {
            Rarity::Plain => 0,
            Rarity::Sturdy => 1,
            Rarity::Rare => 2,
            Rarity::Unique => 3,
        }
    }

    /// 바닥에 떨어진 것의 빛(0226 — 장비 탭의 등급 빛과 같은 말: 보통 = 흰빛 · 단단한 = 하늘빛 · 드문 = 금빛 · 고유 = 민트).
    /// 빨강은 쓰지 않는다(위험 예고의 색).
    pub fn glow(self) -> [f32; 3] {
        match self {
            Rarity::Plain => [0.9, 0.93, 1.0],
            Rarity::Sturdy => [0.62, 0.82, 1.0],
            Rarity::Rare => [1.0, 0.80, 0.42],
            Rarity::Unique => [0.62, 0.92, 0.8],
        }
    }

    /// 굴리는 옵션의 줄 수.
    pub fn lines(self) -> usize {
        match self {
            Rarity::Plain => 0,
            Rarity::Sturdy => 1,
            Rarity::Rare | Rarity::Unique => 2,
        }
    }

    /// 기록의 글자(바꾸지 않는다).
    fn key(self) -> &'static str {
        match self {
            Rarity::Plain => "p",
            Rarity::Sturdy => "s",
            Rarity::Rare => "r",
            Rarity::Unique => "u",
        }
    }

    fn by_key(k: &str) -> Option<Rarity> {
        [Rarity::Plain, Rarity::Sturdy, Rarity::Rare, Rarity::Unique]
            .into_iter()
            .find(|r| r.key() == k)
    }
}

/// 옵션이 바꾸는 것(숫자 하나).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stat {
    /// 주는 피해 +(타마다).
    Dmg,
    /// 강타 피해 +.
    Heavy,
    /// 사격 피해 +(원거리 무기).
    Shot,
    /// 자세 피해 +%.
    Poise,
    /// 공격 빠르기 +%.
    Swift,
    /// 열린 틈의 타 피해 +.
    Opened,
    /// 최대 기력 +.
    Stamina,
    /// 기력 회복 +%.
    Regen,
    /// 쓰러뜨릴 때 기력 +.
    KillStamina,
    /// 잔불 +%.
    Ember,
    /// 최대 체력 +.
    Hp,
    /// 스킬 대기 −%.
    Cooldown,
    /// 타입 게이지 +%.
    Build,
}

pub const STATS: [Stat; 13] = [
    Stat::Dmg,
    Stat::Heavy,
    Stat::Shot,
    Stat::Poise,
    Stat::Swift,
    Stat::Opened,
    Stat::Stamina,
    Stat::Regen,
    Stat::KillStamina,
    Stat::Ember,
    Stat::Hp,
    Stat::Cooldown,
    Stat::Build,
];

/// 세기의 단 수(1~3). 지역이 상한이다(`tier_cap`).
pub const TIERS: u8 = 3;

impl Stat {
    /// 기록 키(바꾸지 않는다).
    pub fn key(self) -> &'static str {
        match self {
            Stat::Dmg => "dmg",
            Stat::Heavy => "heavy",
            Stat::Shot => "shot",
            Stat::Poise => "poise",
            Stat::Swift => "swift",
            Stat::Opened => "opened",
            Stat::Stamina => "stamina",
            Stat::Regen => "regen",
            Stat::KillStamina => "kill",
            Stat::Ember => "ember",
            Stat::Hp => "hp",
            Stat::Cooldown => "cd",
            Stat::Build => "build",
        }
    }

    pub fn by_key(k: &str) -> Option<Stat> {
        STATS.into_iter().find(|s| s.key() == k)
    }

    /// 단마다의 값(화면에 보이는 수 — 더하기는 그 수, %는 퍼센트).
    pub fn values(self) -> [f32; TIERS as usize] {
        match self {
            // 피해 줄은 옛 벼리기 한 단(+5, 0180 — 0308에서 걷었다)보다 작게: 보스 모의(허수아비)에서 +2/+4/+6은 싸움을
            // 18/31/43% 줄였고 벼리기 한 단은 37%였다(0223 검증).
            Stat::Dmg => [1.0, 2.0, 3.0],
            Stat::Heavy => [3.0, 5.0, 7.0],
            Stat::Shot => [1.0, 2.0, 3.0],
            Stat::Poise => [8.0, 14.0, 20.0],
            Stat::Swift => [4.0, 7.0, 10.0],
            Stat::Opened => [3.0, 5.0, 8.0],
            Stat::Stamina => [8.0, 14.0, 20.0],
            Stat::Regen => [6.0, 10.0, 15.0],
            Stat::KillStamina => [4.0, 7.0, 10.0],
            Stat::Ember => [6.0, 10.0, 15.0],
            Stat::Hp => [5.0, 10.0, 15.0],
            Stat::Cooldown => [4.0, 7.0, 10.0],
            Stat::Build => [10.0, 18.0, 25.0],
        }
    }

    pub fn value(self, tier: u8) -> f32 {
        self.values()[(tier.clamp(1, TIERS) - 1) as usize]
    }

    /// 값이 퍼센트인가(화면의 "+8%" — 아니면 "+4").
    pub fn percent(self) -> bool {
        matches!(
            self,
            Stat::Poise | Stat::Swift | Stat::Regen | Stat::Ember | Stat::Cooldown | Stat::Build
        )
    }

    /// 이 옵션이 붙을 수 있는 바탕인가: 무기는 치는 것(원거리는 사격·근접은 강타와 자세), 방패는 버티는 몸, 장신구는 그 밖.
    pub fn fits(self, base: Base) -> bool {
        match base {
            Base::Weapon(w) => {
                let ranged = w.is_ranged();
                match self {
                    Stat::Dmg | Stat::Swift | Stat::Opened | Stat::Build | Stat::Cooldown => true,
                    Stat::Heavy | Stat::Poise => !ranged,
                    Stat::Shot => ranged,
                    _ => false,
                }
            }
            Base::Shield(_) => matches!(
                self,
                Stat::Stamina | Stat::Regen | Stat::Hp | Stat::KillStamina
            ),
            Base::Charm(_) => matches!(
                self,
                Stat::Stamina
                    | Stat::Regen
                    | Stat::Hp
                    | Stat::KillStamina
                    | Stat::Ember
                    | Stat::Cooldown
                    | Stat::Build
            ),
            // 덧옷(0291): 몸의 살림만 — 체력(받는 피해를 버티는 수)은 붙지 않는다(0176 "방어구 숫자 없이").
            Base::Garb(_) => matches!(
                self,
                Stat::Stamina | Stat::Regen | Stat::KillStamina | Stat::Ember
            ),
        }
    }

    /// 이 옵션 한 줄의 보정.
    pub fn mods(self, tier: u8) -> Mods {
        let v = self.value(tier);
        let up = 1.0 + v / 100.0;
        let d = Mods::default();
        match self {
            Stat::Dmg => Mods { dmg: v as i32, ..d },
            Stat::Heavy => Mods {
                heavy_dmg: v as i32,
                ..d
            },
            Stat::Shot => Mods {
                shot_dmg: v as i32,
                ..d
            },
            Stat::Poise => Mods { poise: up, ..d },
            Stat::Swift => Mods { atk_speed: up, ..d },
            Stat::Opened => Mods {
                opened_dmg: v as i32,
                ..d
            },
            Stat::Stamina => Mods {
                stamina_max: v,
                ..d
            },
            Stat::Regen => Mods {
                stamina_regen: up,
                ..d
            },
            Stat::KillStamina => Mods {
                kill_stamina: v,
                ..d
            },
            Stat::Ember => Mods { ember: up, ..d },
            Stat::Hp => Mods { hp: v as i32, ..d },
            Stat::Cooldown => Mods {
                skill_cd: 1.0 - v / 100.0,
                ..d
            },
            Stat::Build => Mods { ail: up, ..d },
        }
    }
}

/// 옵션 한 줄: 무엇을·몇 단으로.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Affix {
    pub stat: Stat,
    pub tier: u8,
}

/// 옵션의 줄 수 상한.
pub const AFFIXES: usize = 2;

/// 아이템 하나.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Item {
    pub base: Base,
    pub rarity: Rarity,
    pub affixes: [Option<Affix>; AFFIXES],
}

impl Item {
    /// 옵션 없는 보통 아이템(옛 기록의 무기·장신구·방패가 이것으로 옮겨진다).
    pub fn plain(base: Base) -> Item {
        Item {
            base,
            rarity: Rarity::Plain,
            affixes: [None; AFFIXES],
        }
    }

    /// 옵션들의 보정(바탕의 몫 — 무기 표·장신구 표 — 은 저마다의 자리에서 그대로 더해진다).
    pub fn mods(&self) -> Vec<Mods> {
        self.affixes
            .iter()
            .flatten()
            .map(|a| a.stat.mods(a.tier))
            .collect()
    }

    /// 거두면 돌아오는 잔불(0223 D — 화폐는 늘리지 않는다): 등급의 바탕 + 옵션 단의 합마다.
    pub fn salvage(&self) -> u32 {
        let base = match self.rarity {
            Rarity::Plain => SALVAGE[0],
            Rarity::Sturdy => SALVAGE[1],
            Rarity::Rare => SALVAGE[2],
            Rarity::Unique => SALVAGE[3],
        };
        let tiers: u32 = self.affixes.iter().flatten().map(|a| a.tier as u32).sum();
        base + tiers * SALVAGE_PER_TIER
    }

    /// 기록의 글(바꾸지 않는다): `<바탕>|<등급>|<옵션.단>+<옵션.단>|0`(넷째 칸은 옛 벼린 단 — 0308부터 늘 0, 읽을 때 버린다) — 예 `w.sword|r|dmg.2+poise.1|0`.
    pub fn encode(&self) -> String {
        let base = match self.base {
            Base::Weapon(w) => format!("w.{}", w.key()),
            Base::Shield(s) => format!("s.{}", s.key()),
            Base::Charm(c) => format!("c.{}", charms::def(c).key),
            Base::Garb(g) => format!("g.{}", garb::def(g).key),
        };
        let affixes: Vec<String> = self
            .affixes
            .iter()
            .flatten()
            .map(|a| format!("{}.{}", a.stat.key(), a.tier))
            .collect();
        // 넷째 칸은 옛 "아이템마다의 벼린 단"(0180 — 만들지 않았고 0308에서 벼리기를 걷었다): 글의 꼴을 지키려 늘 0.
        format!("{base}|{}|{}|0", self.rarity.key(), affixes.join("+"))
    }

    /// 기록의 글 → 아이템. 모르는 바탕·등급이면 None(그 줄은 버린다), 모르는 옵션·바탕에 안 맞는 옵션은 그 줄만 버린다.
    pub fn decode(text: &str) -> Option<Item> {
        let mut parts = text.split('|');
        let (kind, key) = parts.next()?.split_once('.')?;
        let base = match kind {
            "w" => Base::Weapon(weapons::Id::by_key(key)?),
            "s" => Base::Shield(shield::Id::by_key(key)?),
            "c" => Base::Charm(charms::by_key(key)?),
            "g" => Base::Garb(garb::by_key(key)?),
            _ => return None,
        };
        let rarity = Rarity::by_key(parts.next()?)?;
        let mut affixes = [None; AFFIXES];
        let mut n = 0;
        for a in parts.next().unwrap_or("").split('+') {
            let Some((stat, tier)) = a.split_once('.') else {
                continue;
            };
            let (Some(stat), Ok(tier)) = (Stat::by_key(stat), tier.parse::<u8>()) else {
                continue;
            };
            let dup = affixes.iter().flatten().any(|x: &Affix| x.stat == stat);
            if n < rarity.lines() && stat.fits(base) && (1..=TIERS).contains(&tier) && !dup {
                affixes[n] = Some(Affix { stat, tier });
                n += 1;
            }
        }
        // 넷째 칸(옛 벼린 단)은 읽지 않는다(0308).
        Some(Item {
            base,
            rarity,
            affixes,
        })
    }
}

/// 낀 자리들이 가리키는 아이템(가방의 번호). 바탕은 기록의 옛 칸(든 무기·부무기·방패·장신구 셋)이 말하고, 이것은 그 바탕의
/// **어느 것**인지를 말한다.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Gear {
    pub main: Option<u32>,
    pub sub: Option<u32>,
    pub shield: Option<u32>,
    pub charms: [Option<u32>; charms::SLOTS],
    /// 걸친 덧옷의 아이템(0291 — 기록 `gear.garb`).
    pub garb: Option<u32>,
}

impl Gear {
    /// 낀 자리 모두(주무기 · 보조무기 · 방패 · 장신구 셋 · 덧옷).
    pub fn slots(&self) -> [Option<u32>; 7] {
        [
            self.main,
            self.sub,
            self.shield,
            self.charms[0],
            self.charms[1],
            self.charms[2],
            self.garb,
        ]
    }
}

/// 지금 낀 바탕들(기록의 옛 칸에서 — 맨손은 아이템이 아니다).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Worn {
    pub main: Option<weapons::Id>,
    pub sub: Option<weapons::Id>,
    pub shield: Option<shield::Id>,
    pub charms: [Option<charms::Id>; charms::SLOTS],
    /// 걸친 덧옷(기록 `garb.worn`).
    pub garb: Option<garb::Id>,
}

/// 가방(0223 V4b): 가진 아이템들(번호는 바뀌지 않는다)과 낀 자리.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bag {
    pub items: Vec<(u32, Item)>,
    next: u32,
    pub gear: Gear,
    /// 지키는 것(0226 — 번호, 작은 차례): 내려놓지도 거두지도 않는다.
    locked: Vec<u32>,
    /// 가방 탭에서 본 데까지의 번호(0226) — 이 번호부터는 "새 것"(탭 머리·칸의 민트 점).
    seen: u32,
}

/// 기록의 키(바꾸지 않는다): `item.<번호>` = 아이템의 글 · `item.next` = 다음 번호 · `gear.*` = 낀 자리의 번호.
const KEY_ITEM: &str = "item.";
const KEY_NEXT: &str = "item.next";
/// 0226: `item.lock` = 지키는 번호들(쉼표) · `item.seen` = 가방 탭에서 본 데까지의 번호.
const KEY_LOCK: &str = "item.lock";
const KEY_SEEN: &str = "item.seen";
const KEY_GEAR: [&str; 3] = ["gear.main", "gear.sub", "gear.shield"];
const KEY_GEAR_CHARM: &str = "gear.charm.";
/// 0291: 걸친 덧옷의 아이템 번호(새 키 — 옛 기록에 없으면 `settle`이 걸친 덧옷의 아이템을 가리키게 한다).
const KEY_GEAR_GARB: &str = "gear.garb";

impl Bag {
    pub fn get(&self, id: u32) -> Option<&Item> {
        self.items.iter().find(|(i, _)| *i == id).map(|(_, it)| it)
    }

    /// 지금까지 넣은 수(다음 번호) — 떨굼의 씨앗에 섞는다(같은 자리를 다시 쓰러뜨려도 다른 것이 나오게).
    pub fn serial(&self) -> u32 {
        self.next
    }

    /// 가방에 넣는다 — 새 번호를 돌려준다.
    pub fn add(&mut self, item: Item) -> u32 {
        let id = self.next.max(
            self.items
                .iter()
                .map(|(i, _)| i.saturating_add(1))
                .max()
                .unwrap_or(0),
        );
        self.next = id.saturating_add(1);
        self.items.push((id, item));
        id
    }

    /// 가방에서 뺀다(거두기·내려놓기).
    pub fn remove(&mut self, id: u32) -> Option<Item> {
        let at = self.items.iter().position(|(i, _)| *i == id)?;
        self.locked.retain(|l| *l != id);
        Some(self.items.remove(at).1)
    }

    /// 가득인가(0226): 가득이면 떨어진 것을 줍지 못한다 — 바닥에 남는다.
    pub fn full(&self) -> bool {
        self.items.len() >= BAG_CAP
    }

    /// 낀 것인가(어느 칸이든).
    pub fn worn(&self, id: u32) -> bool {
        self.gear.slots().contains(&Some(id))
    }

    pub fn locked(&self, id: u32) -> bool {
        self.locked.contains(&id)
    }

    /// 지키기를 켜고 끈다 — 켰으면 참.
    pub fn toggle_lock(&mut self, id: u32) -> bool {
        if self.locked(id) {
            self.locked.retain(|l| *l != id);
            false
        } else if self.get(id).is_some() {
            self.locked.push(id);
            self.locked.sort_unstable();
            true
        } else {
            false
        }
    }

    /// 아직 가방 탭에서 못 본 새 것인가.
    pub fn fresh(&self, id: u32) -> bool {
        id >= self.seen && self.get(id).is_some()
    }

    pub fn any_fresh(&self) -> bool {
        self.items.iter().any(|(id, _)| *id >= self.seen)
    }

    /// 가방 탭을 닫았다 — 지금 있는 것은 모두 본 것.
    pub fn mark_seen(&mut self) {
        self.seen = self.next;
    }

    /// 내려놓거나 거둘 수 있는 것(0226): 끼지 않은 것(`spares`) 가운데 잠그지 않은 것 — 그 바탕의 마지막 하나도(0266 — 거두면
    /// 앱이 가진 바탕에서 뺀다 `Progress::part_with`).
    pub fn loose(&self) -> Vec<u32> {
        self.spares()
            .into_iter()
            .filter(|id| !self.locked(*id))
            .collect()
    }

    /// 그 바탕에서 가장 값진 하나인가(0226 — 여벌 정리가 남기는 것): 값이 같으면 낀 것 · 지키는 것 · 먼저 얻은 것.
    fn best_of_base(&self, id: u32) -> bool {
        let Some(it) = self.get(id) else {
            return false;
        };
        self.of(it.base)
            .max_by_key(|(i, x)| {
                (
                    x.salvage(),
                    self.worn(*i),
                    self.locked(*i),
                    std::cmp::Reverse(*i),
                )
            })
            .is_some_and(|(best, _)| best == id)
    }

    /// 한꺼번에 정리할 때 나갈 것들(0226 "여벌 정리"): 지키지 않는 여벌 가운데 **그 바탕의 가장 값진 하나가 아닌 것** — 값싼 것부터.
    /// 낀 것보다 값진 여벌(막 주워 아직 안 낀 것)은 남는다. 가방은 건드리지 않는다.
    pub fn clearable(&self) -> Vec<u32> {
        let mut out: Vec<u32> = self
            .loose()
            .into_iter()
            .filter(|id| !self.best_of_base(*id))
            .collect();
        out.sort_by_key(|id| (self.get(*id).map_or(0, Item::salvage), *id));
        out
    }

    /// 끼지 않은 것(0223 V4 → 0266): 낀 자리가 가리키지 않는 아이템 — 그 바탕의 마지막 하나도 든다(사장 2026-11-22 "장비가 하나밖에
    /// 없을 때 팔 수 없었던 것"). 같은 바탕의 다른 것이 남는 진짜 여벌은 `extras`.
    pub fn spares(&self) -> Vec<u32> {
        let worn = self.gear.slots();
        self.items
            .iter()
            .filter(|(id, _)| !worn.contains(&Some(*id)))
            .map(|(id, _)| *id)
            .collect()
    }

    /// 여벌(0223 V4): 끼지 않았고 같은 바탕의 다른 아이템이 남는 것(상황 힌트·가방 탭의 "여벌" 표지).
    pub fn extras(&self) -> Vec<u32> {
        let worn = self.gear.slots();
        self.items
            .iter()
            .filter(|(id, it)| !worn.contains(&Some(*id)) && self.of(it.base).count() > 1)
            .map(|(id, _)| *id)
            .collect()
    }

    /// 그 바탕의 아이템들.
    pub fn of(&self, base: Base) -> impl Iterator<Item = (u32, &Item)> {
        self.items
            .iter()
            .filter(move |(_, it)| it.base == base)
            .map(|(i, it)| (*i, it))
    }

    /// 자리가 가리키는 아이템이 그 바탕의 것이면 그것 — 아니면(막 바꿔 껴서 자리가 아직 안 맞춰졌으면) 그 바탕의 첫 아이템.
    fn held(&self, id: Option<u32>, base: Option<Base>) -> Option<&Item> {
        let base = base?;
        id.and_then(|i| self.get(i))
            .filter(|it| it.base == base)
            .or_else(|| self.of(base).next().map(|(_, it)| it))
    }

    /// 가방을 기록의 옛 칸에 맞춘다: 가진 바탕마다 아이템이 적어도 하나(없으면 보통 것 하나 — 옛 기록이 이렇게 옮겨진다),
    /// 낀 자리는 낀 바탕의 아이템을 가리킨다(맞으면 그대로, 아니면 그 바탕의 아직 안 낀 첫 아이템). 맨손은 아이템이 없다.
    pub fn settle(&mut self, owned: &[Base], worn: &Worn) {
        for &b in owned {
            if b != Base::Weapon(weapons::Id::Fists) && self.of(b).next().is_none() {
                // 여기서 채우는 것은 옛 기록을 옮긴 것 — "새 것"이 아니다(앞의 것을 다 봤으면 이것도 본 것으로).
                let id = self.add(Item::plain(b));
                if self.seen == id {
                    self.seen = id + 1;
                }
            }
        }
        let mut used: Vec<u32> = Vec::new();
        let g = self.gear;
        let was = g.slots();
        let mut fix = |bag: &Bag, slot: Option<u32>, base: Option<Base>| -> Option<u32> {
            let base = base.filter(|b| *b != Base::Weapon(weapons::Id::Fists))?;
            let keep = slot
                .filter(|id| bag.get(*id).is_some_and(|it| it.base == base) && !used.contains(id));
            // 자리가 안 맞으면: 방금까지 다른 자리에 끼고 있던 그 바탕의 아이템이 먼저(주·부무기를 맞바꾸거나 장신구의 칸을
            // 옮겨도 끼던 그 아이템이 따라간다 — 바탕의 첫 아이템(보통 것)으로 슬쩍 바뀌지 않는다), 없으면 그 바탕의 첫 아이템.
            let id = keep
                .or_else(|| {
                    was.iter().flatten().copied().find(|i| {
                        bag.get(*i).is_some_and(|it| it.base == base) && !used.contains(i)
                    })
                })
                .or_else(|| bag.of(base).map(|(i, _)| i).find(|i| !used.contains(i)))?;
            used.push(id);
            Some(id)
        };
        let main = fix(self, g.main, worn.main.map(Base::Weapon));
        let sub = fix(self, g.sub, worn.sub.map(Base::Weapon));
        let shield = fix(self, g.shield, worn.shield.map(Base::Shield));
        let mut charms_at = [None; charms::SLOTS];
        for (i, slot) in charms_at.iter_mut().enumerate() {
            *slot = fix(self, g.charms[i], worn.charms[i].map(Base::Charm));
        }
        let garb = fix(self, g.garb, worn.garb.map(Base::Garb));
        self.gear = Gear {
            main,
            sub,
            shield,
            charms: charms_at,
            garb,
        };
    }

    /// 낀 아이템들의 옵션 보정: **든** 무기(부무기는 들었을 때만) + 방패 + 장신구 셋.
    pub fn mods(&self, worn: &Worn) -> Vec<Mods> {
        let g = &self.gear;
        let mut v = Vec::new();
        let slots = [
            (g.main, worn.main.map(Base::Weapon)),
            (g.shield, worn.shield.map(Base::Shield)),
            (g.charms[0], worn.charms[0].map(Base::Charm)),
            (g.charms[1], worn.charms[1].map(Base::Charm)),
            (g.charms[2], worn.charms[2].map(Base::Charm)),
            (g.garb, worn.garb.map(Base::Garb)),
        ];
        for (id, base) in slots {
            if let Some(it) = self.held(id, base) {
                v.extend(it.mods());
            }
        }
        v
    }

    /// 주무기와 부무기를 바꿔 들었다 — 자리의 아이템도 맞바뀐다.
    pub fn swap_weapons(&mut self) {
        std::mem::swap(&mut self.gear.main, &mut self.gear.sub);
    }

    /// 기록에서 읽는다(모르는 글의 아이템은 가방에 넣지 않는다 — 쓸 때 줄은 그대로 남긴다, 0365).
    pub fn read(r: &crate::save::Record) -> Bag {
        let mut items: Vec<(u32, Item)> = r
            .with_prefix(KEY_ITEM)
            .filter_map(|(id, text)| Some((id.parse::<u32>().ok()?, Item::decode(text)?)))
            .collect();
        items.sort_by_key(|(i, _)| *i);
        // 손댄 기록의 같은 번호(`item.7`·`item.007`)는 하나만.
        items.dedup_by_key(|(i, _)| *i);
        let at = |k: &str| r.num(k);
        let mut charms_at = [None; charms::SLOTS];
        for (i, slot) in charms_at.iter_mut().enumerate() {
            *slot = at(&format!("{KEY_GEAR_CHARM}{i}"));
        }
        let next = at(KEY_NEXT).unwrap_or(0);
        let mut locked: Vec<u32> = r
            .get(KEY_LOCK)
            .unwrap_or("")
            .split(',')
            .filter_map(|t| t.trim().parse().ok())
            .filter(|id| items.iter().any(|(i, _)| i == id))
            .collect();
        locked.sort_unstable();
        locked.dedup();
        Bag {
            next,
            // 이 줄이 없는 옛 기록: 가진 것은 모두 본 것.
            seen: at(KEY_SEEN).unwrap_or(next),
            locked,
            items,
            gear: Gear {
                main: at(KEY_GEAR[0]),
                sub: at(KEY_GEAR[1]),
                shield: at(KEY_GEAR[2]),
                charms: charms_at,
                garb: at(KEY_GEAR_GARB),
            },
        }
    }

    /// 기록에 쓴다 — 옛 줄을 다 지우고 지금 것만. 빈 가방은 아무 줄도 쓰지 않는다(빈 슬롯이 "기록 있음"이 되지 않게).
    /// 이 판이 읽지 못하는 아이템 줄(다음 마일스톤 판의 아이템 — 0365)은 번호 그대로 남긴다: 이 판은 그 번호를 쓰지 않는다(`next`가 그 뒤다).
    pub fn write(&self, r: &mut crate::save::Record) {
        let unknown: Vec<(String, String)> = r
            .with_prefix(KEY_ITEM)
            .filter(|(id, text)| id.parse::<u32>().is_ok() && Item::decode(text).is_none())
            .map(|(id, text)| (id.to_string(), text.to_string()))
            .collect();
        r.remove_prefix(KEY_ITEM);
        r.remove_prefix("gear.");
        if self.items.is_empty() && unknown.is_empty() {
            return;
        }
        for (id, text) in &unknown {
            r.set(&format!("{KEY_ITEM}{id}"), text);
        }
        for (id, it) in &self.items {
            r.set(&format!("{KEY_ITEM}{id}"), it.encode());
        }
        r.set(KEY_NEXT, self.next);
        r.set(KEY_SEEN, self.seen);
        if !self.locked.is_empty() {
            let ids: Vec<String> = self.locked.iter().map(u32::to_string).collect();
            r.set(KEY_LOCK, ids.join(","));
        }
        let g = &self.gear;
        for (k, v) in KEY_GEAR.into_iter().zip([g.main, g.sub, g.shield]) {
            if let Some(v) = v {
                r.set(k, v);
            }
        }
        for (i, v) in g.charms.iter().enumerate() {
            if let Some(v) = v {
                r.set(&format!("{KEY_GEAR_CHARM}{i}"), v);
            }
        }
        if let Some(v) = g.garb {
            r.set(KEY_GEAR_GARB, v);
        }
    }
}

/// 바닥에 둔 아이템의 기록(0226 — 사장 "바닥에 떨어져 있어야지"): 지역마다 (자리 cm, 아이템). 게임을 끄거나 지역을 떠났다 와도
/// 그 자리에 있다. 기록 `ground.<n>` = `<지역>|<x>|<y>|<z>|<아이템의 글>`. 지역마다 `GROUND_CAP`개까지(새 것부터) 적는다.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ground(pub Vec<Lain>);

/// 바닥에 둔 것 하나: (지역, 자리 cm, 아이템).
pub type Lain = (u8, [i32; 3], Item);

pub const GROUND_CAP: usize = 12;
const KEY_GROUND: &str = "ground.";

impl Ground {
    /// 그 지역의 것들(자리 m).
    pub fn of(&self, stage: usize) -> impl Iterator<Item = ([f32; 3], Item)> + '_ {
        self.0
            .iter()
            .filter(move |(s, _, _)| *s as usize == stage)
            .map(|(_, p, it)| (p.map(|c| c as f32 * 0.01), *it))
    }

    /// 그 지역의 것을 지금 바닥에 있는 것들로 바꾼다(차례 = 떨어진 차례 — 넘치면 새 것부터 `GROUND_CAP`개).
    pub fn set(&mut self, stage: usize, drops: impl Iterator<Item = ([f32; 3], Item)>) {
        self.0.retain(|(s, _, _)| *s as usize != stage);
        let all: Vec<_> = drops.collect();
        let skip = all.len().saturating_sub(GROUND_CAP);
        self.0.extend(
            all.into_iter()
                .skip(skip)
                .map(|(p, it)| (stage as u8, p.map(|c| (c * 100.0).round() as i32), it)),
        );
    }

    pub fn read(r: &crate::save::Record) -> Ground {
        let mut rows: Vec<(u32, Lain)> = r
            .with_prefix(KEY_GROUND)
            .filter_map(|(n, text)| {
                let mut parts = text.splitn(5, '|');
                let stage = parts.next()?.parse().ok()?;
                let mut pos = [0i32; 3];
                for c in &mut pos {
                    *c = parts.next()?.parse().ok()?;
                }
                Some((n.parse().ok()?, (stage, pos, Item::decode(parts.next()?)?)))
            })
            .collect();
        rows.sort_by_key(|(n, _)| *n);
        Ground(rows.into_iter().map(|(_, g)| g).collect())
    }

    pub fn write(&self, r: &mut crate::save::Record) {
        r.remove_prefix(KEY_GROUND);
        for (n, (stage, p, it)) in self.0.iter().enumerate() {
            r.set(
                &format!("{KEY_GROUND}{n}"),
                format!("{stage}|{}|{}|{}|{}", p[0], p[1], p[2], it.encode()),
            );
        }
    }
}

/// 가방의 상한(0223 D → 0226 → 0291): 무기·방패·장신구·덧옷 아이템 전부(낀 것 포함 — 덧옷은 0291부터 아이템). 가득이면 떨어진 것을 **줍지 못한다** — 바닥에 남는다
/// (사장 2026-11-17). 셈: 바탕 14 + 한 바퀴의 여벌 16. 문지기가 처음 주는 장신구만은 상한을 넘겨도 든다(다시 얻을 길이 없다).
pub const BAG_CAP: usize = 30;

/// 거두는 값: 등급마다의 바탕(보통·단단한·드문·고유)과 옵션 단 하나의 몫.
pub const SALVAGE: [u32; 4] = [4, 10, 20, 40];
pub const SALVAGE_PER_TIER: u32 = 4;

/// 지역(스테이지 번호 0~)마다의 옵션 세기 상한: 성소 1 · 마을 2 · 정원 3 · 작업층 3.
pub fn tier_cap(stage: usize) -> u8 {
    match stage {
        0 => 1,
        1 => 2,
        _ => TIERS,
    }
}

/// 굴리는 난수(씨앗이 같으면 같은 아이템 — 시험·되살아난 상자가 같은 것을 낸다).
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Rng {
        // 0은 xorshift에서 멈춘다 — 섞어서 넣는다.
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03)
    }

    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn below(&mut self, n: usize) -> usize {
        ((self.next() >> 33) as usize) % n.max(1)
    }
}

/// 여벌의 바탕을 고른다(0223 V4c): 씨앗을 섞어 무게대로 — 지금 낀 바탕은 `WORN_WEIGHT`배(쓰는 것의 여벌이 더 자주 나온다 —
/// 견줄 것이 생긴다), 나머지는 1. 씨앗의 낮은 자리(자리 번호)만 달라도 다른 바탕이 나온다.
pub fn pick_base(pool: &[Base], worn: &[Base], seed: u64) -> Option<Base> {
    let weight = |b: &Base| if worn.contains(b) { WORN_WEIGHT } else { 1 };
    let total: usize = pool.iter().map(weight).sum();
    if total == 0 {
        return None;
    }
    let mut r = Rng::new(seed ^ 0x0B45_E5ED).below(total);
    for b in pool {
        let w = weight(b);
        if r < w {
            return Some(*b);
        }
        r -= w;
    }
    pool.last().copied()
}

/// 낀 바탕의 무게(여벌 고르기).
pub const WORN_WEIGHT: usize = 3;

/// 등급을 굴린다: 떨군 것의 급(`luck` 0 = 잡몹·상자 · 1 = 엘리트 · 2 = 문지기)이 높을수록 드문 쪽으로.
/// 백에 몇 — 잡몹·상자 [보통 60 · 단단한 32 · 드문 8], 엘리트 [20 · 55 · 25], 문지기 [0 · 40 · 60].
pub fn roll_rarity(luck: u8, seed: u64) -> Rarity {
    let odds = RARITY_ODDS[(luck as usize).min(RARITY_ODDS.len() - 1)];
    let r = Rng::new(seed ^ 0xA5A5).below(100) as u32;
    if r < odds[0] {
        Rarity::Plain
    } else if r < odds[0] + odds[1] {
        Rarity::Sturdy
    } else {
        Rarity::Rare
    }
}

/// 엘리트가 여벌을 떨구나(0244 — 사장 "첫 처치만 확정"): 기록에서 처음 쓰러뜨린 것은 늘, 그 뒤로는
/// `ELITE_REPEAT_SPARE` 확률(씨앗으로 — 같은 씨앗 = 같은 결과).
pub fn elite_drops(first: bool, seed: u64) -> bool {
    first
        || (Rng::new(seed ^ 0xE11E).below(1000) as f32) < crate::tuning::ELITE_REPEAT_SPARE * 1000.0
}

/// 떼 마당의 잔불 무더기가 아이템을 떨구나(0310 — `HORDE_HOARD_ITEM` 확률, 씨앗으로).
pub fn hoard_drops(seed: u64) -> bool {
    (Rng::new(seed ^ 0x40A2_D0A2).below(1000) as f32) < crate::tuning::HORDE_HOARD_ITEM * 1000.0
}

/// 잡몹이 아이템을 떨구나(0291 — `MOB_ITEM_DROP` 확률, 씨앗으로 — 같은 씨앗 = 같은 결과).
pub fn mob_drops(seed: u64) -> bool {
    (Rng::new(seed ^ 0x0303_D209).below(1000) as f32) < crate::tuning::MOB_ITEM_DROP * 1000.0
}

pub const RARITY_ODDS: [[u32; 3]; 3] = [[60, 32, 8], [20, 55, 25], [0, 40, 60]];

/// 필드 보스가 떨구는 것(0270 D — "드롭은 처음만 확정, 그 뒤는 굴림"): 기록에서 처음 쓰러뜨리면 굴리는 등급 가운데 **가장 높은 것**
/// (`Rare` — 옵션 두 줄)의 여벌 하나가 확정이고 그 보스의 장신구도 떨어진다. 그 뒤로는 문지기의 급(`luck` 2)으로 굴린 여벌 하나뿐.
/// 옵션의 세기는 어느 쪽이든 그 지역의 상한(`tier_cap`). 모두 바닥에 떨어진다(0226) — 앱 `on_field_down`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FieldLoot {
    /// 여벌의 등급: 정해졌으면 그 등급, 없으면 `luck`으로 굴린다.
    pub rarity: Option<Rarity>,
    pub luck: u8,
    /// 그 보스의 장신구도 떨구나(아직 없을 때만 — 앱이 가진 것·바닥의 것을 본다).
    pub charm: bool,
}

pub fn field_loot(first: bool) -> FieldLoot {
    FieldLoot {
        rarity: first.then_some(Rarity::Rare),
        luck: 2,
        charm: first,
    }
}

/// 옵션을 굴려 아이템을 만든다: 등급만큼의 줄(서로 다른 옵션 — 바탕에 맞는 것만), 세기는 1~`cap`(낮은 단이 더 흔하다).
pub fn roll(base: Base, rarity: Rarity, cap: u8, seed: u64) -> Item {
    let mut rng = Rng::new(seed);
    let cap = cap.clamp(1, TIERS);
    let mut pool: Vec<Stat> = STATS.into_iter().filter(|s| s.fits(base)).collect();
    let mut affixes = [None; AFFIXES];
    let lines = if rarity == Rarity::Unique {
        0
    } else {
        rarity.lines()
    };
    for slot in affixes.iter_mut().take(lines) {
        if pool.is_empty() {
            break;
        }
        let stat = pool.remove(rng.below(pool.len()));
        // 단: 둘을 굴려 낮은 쪽(높은 단은 드물다).
        let tier = 1 + rng.below(cap as usize).min(rng.below(cap as usize)) as u8;
        *slot = Some(Affix { stat, tier });
    }
    Item {
        base,
        rarity,
        affixes,
    }
}

#[cfg(test)]
mod tests {
    /// 0270 D: 필드 보스의 떨굼 — 처음은 가장 높은 굴림 등급(옵션 두 줄)이 확정이고 장신구가 함께, 그 뒤는 문지기의 급으로 굴린
    /// 여벌 하나뿐(장신구 없음). 옵션의 세기는 지역의 상한을 넘지 않는다.
    #[test]
    fn a_field_boss_drops_a_sure_rare_and_its_charm_the_first_time_and_a_roll_after() {
        let first = super::field_loot(true);
        let later = super::field_loot(false);
        assert_eq!(first.rarity, Some(Rarity::Rare));
        assert!(first.charm);
        assert_eq!((later.rarity, later.charm), (None, false));
        assert_eq!(later.luck, 2, "rolled like a gate boss's");
        // 굴려서 나오는 등급 가운데 가장 높다(어느 급으로 굴려도 이보다 높은 것은 없다).
        for luck in 0..3 {
            for seed in 0..200u64 {
                assert!(roll_rarity(luck, seed) <= Rarity::Rare);
            }
        }
        // 확정 떨굼은 늘 옵션 두 줄, 세기는 그 지역의 상한(성소 = 1단) 안. 그 뒤의 굴림은 보통 것이 아니다(문지기의 급).
        let base = Base::Weapon(crate::weapons::Id::Sword);
        for seed in 0..100u64 {
            let it = roll(base, first.rarity.unwrap(), tier_cap(0), seed);
            let got: Vec<_> = it.affixes.iter().flatten().collect();
            assert_eq!(got.len(), 2, "seed {seed}");
            assert!(got.iter().all(|a| a.tier <= tier_cap(0)));
            assert_ne!(roll_rarity(later.luck, seed), Rarity::Plain);
        }
    }

    /// 0244: 처음 쓰러뜨린 엘리트는 늘 여벌, 되풀이는 넷에 하나 안팎(씨앗 천 개로 잰다).
    #[test]
    fn elites_drop_a_spare_on_the_first_kill_and_only_sometimes_after() {
        assert!((0..1000u64).all(|s| elite_drops(true, s)));
        let n = (0..1000u64)
            .filter(|&s| elite_drops(false, s.wrapping_mul(0x9E37_79B9_7F4A_7C15)))
            .count();
        assert!((180..320).contains(&n), "{n}");
    }

    use super::*;
    use crate::stats::Stats;

    fn bases() -> Vec<Base> {
        let mut v: Vec<Base> = weapons::IDS.into_iter().map(Base::Weapon).collect();
        v.extend(shield::TABLE.iter().map(|d| Base::Shield(d.id)));
        v.extend(charms::TABLE.iter().map(|d| Base::Charm(d.id)));
        v.extend(garb::TABLE.iter().map(|d| Base::Garb(d.id)));
        v
    }

    /// 0291: 덧옷의 옵션은 몸의 살림 넷(기력 · 기력 회복 · 쓰러뜨림의 기력 · 잔불)뿐 — 체력 · 피해 · 받는 피해 같은 "방어구 숫자"는
    /// 붙지 않는다(0176). 등급마다 줄 수만큼 굴려지고, 기록의 글 `g.<키>`로 갔다 온다.
    #[test]
    fn garments_roll_only_body_affixes_and_round_trip() {
        for d in garb::TABLE.iter() {
            let base = Base::Garb(d.id);
            let fits: Vec<Stat> = STATS.into_iter().filter(|s| s.fits(base)).collect();
            assert_eq!(
                fits,
                [Stat::Stamina, Stat::Regen, Stat::KillStamina, Stat::Ember]
            );
            for seed in 0..30u64 {
                let it = roll(base, Rarity::Rare, TIERS, seed);
                assert_eq!(it.affixes.iter().flatten().count(), 2);
                assert_eq!(Item::decode(&it.encode()), Some(it));
                assert!(it.encode().starts_with(&format!("g.{}|", d.key)));
            }
        }
    }

    /// 여벌의 바탕: 자리 번호만 다른 씨앗들이 여러 바탕을 낸다(한 판의 엘리트가 모두 같은 것을 주지 않는다), 낀 바탕이 더 자주.
    #[test]
    fn spare_bases_vary_by_spot_and_lean_to_what_is_worn() {
        let pool = bases();
        let worn = [pool[0]];
        let seed = |i: u64| (3u64 << 48) ^ (2u64 << 32) ^ (5u64 << 12) ^ i;
        let mut seen = std::collections::BTreeSet::new();
        for i in 0..6 {
            let b = pick_base(&pool, &worn, seed(i)).unwrap();
            seen.insert(format!("{b:?}"));
        }
        assert!(seen.len() >= 3, "six spots gave only {seen:?}");
        let n = 4000;
        let hits = (0..n)
            .filter(|&i| pick_base(&pool, &worn, seed(i)) == Some(pool[0]))
            .count() as f32;
        let fair = WORN_WEIGHT as f32 / (pool.len() - 1 + WORN_WEIGHT) as f32;
        assert!(
            (hits / n as f32 - fair).abs() < 0.03,
            "{hits} of {n}, want {fair}"
        );
        assert_eq!(pick_base(&[], &worn, 1), None);
    }

    /// 등급 = 옵션의 줄 수. 줄마다 다른 옵션이고 바탕에 맞는 것만, 세기는 지역의 상한 안. 씨앗이 같으면 같은 아이템.
    #[test]
    fn a_roll_gives_as_many_lines_as_the_rarity_all_fitting_distinct_and_under_the_cap() {
        for base in bases() {
            for (rarity, lines) in [(Rarity::Plain, 0), (Rarity::Sturdy, 1), (Rarity::Rare, 2)] {
                for cap in 1..=TIERS {
                    for seed in 0..200u64 {
                        let it = roll(base, rarity, cap, seed);
                        let got: Vec<Affix> = it.affixes.iter().flatten().copied().collect();
                        assert_eq!(got.len(), lines, "{base:?} {rarity:?}");
                        assert!(got.iter().all(|a| a.stat.fits(base)));
                        assert!(got.iter().all(|a| (1..=cap).contains(&a.tier)));
                        assert!(lines < 2 || got[0].stat != got[1].stat);
                        assert_eq!(it, roll(base, rarity, cap, seed), "same seed, same item");
                    }
                }
            }
        }
    }

    /// 높은 단은 드물다: 상한 3에서 3단은 1단보다 적게 나온다(그래도 나온다).
    #[test]
    fn high_tiers_are_rarer_but_do_drop() {
        let base = Base::Weapon(weapons::Id::Sword);
        let mut n = [0u32; 3];
        for seed in 0..3000u64 {
            let it = roll(base, Rarity::Sturdy, 3, seed);
            n[(it.affixes[0].unwrap().tier - 1) as usize] += 1;
        }
        assert!(n[0] > n[1] && n[1] > n[2] && n[2] > 100, "{n:?}");
    }

    /// 모든 옵션이 어딘가에는 붙는다(붙을 바탕이 없는 옵션은 없다), 바탕마다 굴릴 옵션이 둘 이상이다.
    #[test]
    fn every_stat_has_a_home_and_every_base_has_two_to_roll() {
        for s in STATS {
            assert!(bases().into_iter().any(|b| s.fits(b)), "{s:?}");
            assert_eq!(Stat::by_key(s.key()), Some(s));
            let v = s.values();
            assert!(v[0] > 0.0 && v[0] < v[1] && v[1] < v[2], "{s:?}");
        }
        for b in bases() {
            assert!(
                STATS.into_iter().filter(|s| s.fits(b)).count() >= 2,
                "{b:?}"
            );
        }
    }

    /// 0223 D·0095 원칙 2: 옵션은 받는 피해를 줄이지도, 패링 창·회피를 넓히지도 않는다 — 방어는 손이다. 한 줄은 능력치를 낫게만 바꾼다.
    #[test]
    fn no_affix_touches_defence_or_the_parry_window() {
        let none = Stats::default();
        for s in STATS {
            for tier in 1..=TIERS {
                let got = Stats::compute(&[s.mods(tier)]);
                assert_eq!(
                    (got.taken, got.parry, got.dodge_cost, got.knock, got.flinch),
                    (
                        none.taken,
                        none.parry,
                        none.dodge_cost,
                        none.knock,
                        none.flinch
                    ),
                    "{s:?}"
                );
                assert_ne!(got, none, "{s:?} does something");
                assert!(got.skill_cd <= 1.0 && got.ail >= 1.0);
            }
        }
    }

    /// 기록의 글로 갔다 와도 같은 아이템. 모르는 바탕은 버리고, 모르는 옵션·안 맞는 옵션·넘치는 줄은 그 줄만 버린다.
    #[test]
    fn items_round_trip_through_the_record_text() {
        for base in bases() {
            for seed in 0..40u64 {
                let it = roll(base, roll_rarity((seed % 3) as u8, seed), 3, seed);
                assert_eq!(Item::decode(&it.encode()), Some(it), "{}", it.encode());
            }
        }
        assert_eq!(
            Item::plain(Base::Weapon(weapons::Id::Sword)).encode(),
            "w.sword|p||0"
        );
        assert_eq!(Item::decode("w.nothing|p||0"), None);
        assert_eq!(Item::decode("x.sword|p||0"), None);
        // 안 맞는 옵션(검에 사격)·모르는 옵션은 빠지고 맞는 줄은 남는다. 보통 등급에 적힌 옵션은 버린다.
        let it = Item::decode("w.sword|r|shot.2+zzz.1+dmg.3|1").unwrap();
        assert_eq!(
            it.affixes,
            [
                Some(Affix {
                    stat: Stat::Dmg,
                    tier: 3
                }),
                None
            ]
        );
        assert_eq!(
            Item::decode("w.sword|p|dmg.3|0").unwrap().affixes,
            [None; 2]
        );
        // 옛 벼린 단의 칸(넷째)은 읽지 않는다 — 글은 늘 0으로 돌아간다(0308).
        assert_eq!(
            Item::decode("w.sword|p||3").unwrap().encode(),
            "w.sword|p||0"
        );
    }

    /// 급이 높은 것이 떨군 아이템일수록 드문 쪽이다 — 문지기는 보통을 떨구지 않는다. 지역의 상한은 성소 1 · 마을 2 · 그 뒤 3.
    #[test]
    fn better_sources_roll_rarer_and_regions_cap_the_tier() {
        let count = |luck: u8| {
            let mut n = [0u32; 3];
            for seed in 0..2000u64 {
                n[roll_rarity(luck, seed) as usize] += 1;
            }
            n
        };
        let (mob, elite, boss) = (count(0), count(1), count(2));
        assert!(mob[0] > mob[1] && mob[1] > mob[2] && mob[2] > 0, "{mob:?}");
        assert!(elite[2] > mob[2] && elite[0] < mob[0], "{elite:?}");
        assert_eq!(boss[0], 0);
        assert!(boss[2] > boss[1], "{boss:?}");
        for odds in RARITY_ODDS {
            assert_eq!(odds.iter().sum::<u32>(), 100);
        }
        assert_eq!(
            [tier_cap(0), tier_cap(1), tier_cap(2), tier_cap(3)],
            [1, 2, 3, 3]
        );
    }

    fn worn_sword_and(sub: Option<weapons::Id>) -> Worn {
        Worn {
            main: Some(weapons::Id::Sword),
            sub,
            shield: Some(shield::Id::Pilgrim),
            charms: [Some(charms::Id::Ear), None, None],
            garb: None,
        }
    }

    /// 가방 맞추기(V4b): 가진 바탕마다 아이템이 하나는 생기고(이미 있으면 그대로 — 두 번 맞춰도 같다), 낀 자리는 낀 바탕의 아이템을
    /// 가리킨다. 맨손은 아이템이 없다. 이미 가리키던 아이템이 그 바탕의 것이면 바꾸지 않는다(더 좋은 것을 골라 낀 것을 지킨다).
    #[test]
    fn settling_gives_every_owned_base_an_item_and_points_gear_at_what_is_worn() {
        let sword = Base::Weapon(weapons::Id::Sword);
        let owned = [
            sword,
            Base::Weapon(weapons::Id::Hammer),
            Base::Weapon(weapons::Id::Fists),
            Base::Shield(shield::Id::Pilgrim),
            Base::Charm(charms::Id::Ear),
        ];
        let worn = worn_sword_and(Some(weapons::Id::Hammer));
        let mut bag = Bag::default();
        bag.settle(&owned, &worn);
        assert_eq!(bag.items.len(), 4, "no item for bare fists");
        assert!(bag.items.iter().all(|(_, it)| it.rarity == Rarity::Plain));
        let g = bag.gear;
        assert_eq!(bag.get(g.main.unwrap()).unwrap().base, sword);
        assert_eq!(
            bag.get(g.sub.unwrap()).unwrap().base,
            Base::Weapon(weapons::Id::Hammer)
        );
        assert!(g.shield.is_some() && g.charms[0].is_some() && g.charms[1].is_none());
        let once = bag.clone();
        bag.settle(&owned, &worn);
        assert_eq!(bag, once, "settling twice changes nothing");
        // 더 좋은 검을 주워 그것을 꼈다 — 맞춰도 그대로다. 맨손으로 바꾸면 주무기 자리는 빈다.
        let better = bag.add(roll(sword, Rarity::Rare, 3, 7));
        bag.gear.main = Some(better);
        bag.settle(&owned, &worn);
        assert_eq!(bag.gear.main, Some(better));
        let bare = Worn {
            main: Some(weapons::Id::Fists),
            ..worn
        };
        bag.settle(&owned, &bare);
        assert_eq!(bag.gear.main, None);
    }

    /// 옵션은 낀 것만 — 무기는 **든** 것만(부무기의 옵션은 바꿔 들어야 먹는다), 방패·장신구는 낀 동안.
    #[test]
    fn only_worn_items_count_and_a_weapon_only_while_held() {
        let (sword, hammer) = (
            Base::Weapon(weapons::Id::Sword),
            Base::Weapon(weapons::Id::Hammer),
        );
        let affix = |stat| [Some(Affix { stat, tier: 2 }), None];
        let item = |base, stat| Item {
            base,
            rarity: Rarity::Sturdy,
            affixes: affix(stat),
        };
        let mut bag = Bag::default();
        let s = bag.add(item(sword, Stat::Dmg));
        let h = bag.add(item(hammer, Stat::Heavy));
        let spare = bag.add(item(sword, Stat::Swift));
        let c = bag.add(item(Base::Charm(charms::Id::Ear), Stat::Hp));
        bag.gear = Gear {
            main: Some(s),
            sub: Some(h),
            shield: None,
            charms: [Some(c), None, None],
            garb: None,
        };
        let worn = Worn {
            main: Some(weapons::Id::Sword),
            sub: Some(weapons::Id::Hammer),
            shield: None,
            charms: [Some(charms::Id::Ear), None, None],
            garb: None,
        };
        let st = Stats::compute(&bag.mods(&worn));
        let none = Stats::default();
        assert_eq!(st.dmg, none.dmg + Stat::Dmg.value(2) as i32);
        assert_eq!(st.max_hp, none.max_hp + 10);
        assert_eq!(st.heavy_dmg, none.heavy_dmg, "the off weapon waits");
        assert_eq!(st.atk_speed, none.atk_speed, "the spare stays in the bag");
        // 바꿔 든다.
        bag.swap_weapons();
        let swapped = Worn {
            main: worn.sub,
            sub: worn.main,
            ..worn
        };
        let st = Stats::compute(&bag.mods(&swapped));
        assert_eq!(
            (st.dmg, st.heavy_dmg),
            (none.dmg, none.heavy_dmg + Stat::Heavy.value(2) as i32)
        );
        let _ = spare;
    }

    /// 주·부무기를 맞바꾸거나 장신구의 칸을 옮겨도 끼던 그 아이템이 따라간다 — 바탕의 첫 아이템(보통 것)으로 슬쩍 바뀌지 않는다.
    #[test]
    fn worn_items_follow_their_base_when_slots_are_exchanged() {
        let (sword, hammer) = (
            Base::Weapon(weapons::Id::Sword),
            Base::Weapon(weapons::Id::Hammer),
        );
        let (ear, hand) = (Base::Charm(charms::Id::Ear), Base::Charm(charms::Id::Hand));
        let mut bag = Bag::default();
        for b in [sword, hammer, ear, hand] {
            bag.add(Item::plain(b));
        }
        let rs = bag.add(roll(sword, Rarity::Rare, 3, 1));
        let rh = bag.add(roll(hammer, Rarity::Rare, 3, 2));
        let re = bag.add(roll(ear, Rarity::Rare, 3, 3));
        bag.gear = Gear {
            main: Some(rs),
            sub: Some(rh),
            shield: None,
            charms: [Some(re), None, None],
            garb: None,
        };
        let owned = [sword, hammer, ear, hand];
        // 장비 탭에서 망치를 주무기로(검이 부무기로), 귀를 둘째 칸으로 옮기고 첫 칸에 손.
        let worn = Worn {
            main: Some(weapons::Id::Hammer),
            sub: Some(weapons::Id::Sword),
            shield: None,
            charms: [Some(charms::Id::Hand), Some(charms::Id::Ear), None],
            garb: None,
        };
        bag.settle(&owned, &worn);
        assert_eq!((bag.gear.main, bag.gear.sub), (Some(rh), Some(rs)));
        assert_eq!(bag.gear.charms[1], Some(re));
        assert_eq!(bag.get(bag.gear.charms[0].unwrap()).unwrap().base, hand);
    }

    /// 거둘 수 있는 것은 끼지 않은 것(0266 — 그 바탕의 마지막 하나도), 진짜 여벌(`extras`)은 같은 바탕의 다른 것이 남는 것.
    #[test]
    fn anything_unworn_can_be_salvaged_even_the_last_of_a_base() {
        let (sword, hammer) = (
            Base::Weapon(weapons::Id::Sword),
            Base::Weapon(weapons::Id::Hammer),
        );
        let mut bag = Bag::default();
        let worn = bag.add(Item::plain(sword));
        let spare = bag.add(roll(sword, Rarity::Sturdy, 1, 3));
        let only = bag.add(Item::plain(hammer));
        bag.gear.main = Some(worn);
        assert_eq!(bag.spares(), [spare, only]);
        assert_eq!(bag.extras(), [spare]);
        bag.toggle_lock(only);
        assert_eq!(bag.loose(), [spare], "locked stays");
        bag.toggle_lock(only);
        assert!(bag.remove(spare).is_some());
        assert_eq!(
            bag.spares(),
            [only],
            "the worn sword stays, the only hammer can go"
        );
        assert!(bag.extras().is_empty());
        // 여벌 정리는 바탕마다 가장 값진 하나를 남긴다 — 마지막 하나는 정리로 사라지지 않는다.
        assert!(bag.clearable().is_empty());
    }

    /// 가방은 기록에 갔다 와도 같다. 빈 가방은 아무 줄도 쓰지 않고, 없어진 아이템의 옛 줄은 지워진다.
    #[test]
    fn the_bag_round_trips_and_an_empty_one_writes_nothing() {
        use crate::save::Record;
        let mut r = Record::parse("clears=1\n");
        Bag::default().write(&mut r);
        assert_eq!(r.to_text(), "clears=1\n");
        let mut bag = Bag::default();
        bag.settle(
            &[
                Base::Weapon(weapons::Id::Sword),
                Base::Shield(shield::Id::Pilgrim),
                Base::Charm(charms::Id::Ear),
            ],
            &worn_sword_and(None),
        );
        let extra = bag.add(roll(Base::Weapon(weapons::Id::Sword), Rarity::Rare, 3, 11));
        bag.write(&mut r);
        assert_eq!(Bag::read(&r), bag);
        // 하나를 없애고 다시 쓰면 그 줄은 남지 않는다 — 번호는 다시 쓰지 않는다(다음 아이템은 새 번호).
        bag.items.retain(|(i, _)| *i != extra);
        bag.write(&mut r);
        assert!(r.get(&format!("item.{extra}")).is_none());
        let mut back = Bag::read(&r);
        assert_eq!(back, bag);
        assert!(back.add(Item::plain(Base::Weapon(weapons::Id::Hammer))) > extra);
    }

    /// 거두는 값은 등급과 옵션의 세기를 따른다 — 보통이 가장 싸다.
    #[test]
    fn salvage_follows_rarity_and_tiers() {
        let base = Base::Weapon(weapons::Id::Sword);
        let plain = Item::plain(base).salvage();
        let sturdy = roll(base, Rarity::Sturdy, 1, 1).salvage();
        let rare_low = roll(base, Rarity::Rare, 1, 1).salvage();
        assert!(plain < sturdy && sturdy < rare_low);
        assert_eq!(plain, SALVAGE[0]);
        assert_eq!(rare_low, SALVAGE[2] + 2 * SALVAGE_PER_TIER);
    }
    /// 0226: 가방은 `BAG_CAP`에서 가득이다. 지키는 것은 내려놓지도 거두지도 않고, 빼면 지키기도 풀린다. 새 것은 가방 탭을
    /// 닫을 때까지 새 것이고, 옛 기록을 옮기며 채운 것은 새 것이 아니다. 지키기·본 데는 기록에 갔다 온다.
    #[test]
    fn the_bag_fills_keeps_and_remembers_what_was_seen() {
        use crate::save::Record;
        let sword = Base::Weapon(weapons::Id::Sword);
        let mut bag = Bag::default();
        bag.settle(&[sword], &worn_sword_and(None));
        let worn = bag.gear.main.unwrap();
        assert!(!bag.fresh(worn) && !bag.any_fresh(), "settled, not found");
        assert!(bag.worn(worn));
        let a = bag.add(roll(sword, Rarity::Sturdy, 1, 3));
        let b = bag.add(roll(sword, Rarity::Rare, 2, 5));
        assert!(bag.fresh(a) && bag.fresh(b) && bag.any_fresh());
        assert_eq!(bag.loose(), [a, b]);
        assert!(bag.toggle_lock(b));
        assert!(bag.locked(b) && !bag.locked(a));
        assert_eq!(bag.loose(), [a], "the kept one stays out of it");
        assert_eq!(bag.spares(), [a, b], "still a spare");
        assert!(!bag.toggle_lock(999), "nothing to keep");
        let mut r = Record::parse("");
        bag.write(&mut r);
        assert_eq!(r.get("item.lock"), Some(b.to_string().as_str()));
        assert_eq!(Bag::read(&r), bag);
        bag.mark_seen();
        assert!(!bag.any_fresh());
        bag.write(&mut r);
        assert_eq!(Bag::read(&r), bag);
        // 뺀 것의 지키기는 남지 않는다.
        assert!(bag.remove(b).is_some());
        assert!(!bag.locked(b));
        bag.write(&mut r);
        assert_eq!(r.get("item.lock"), None);
        // 본 데가 없는 옛 기록: 가진 것은 모두 본 것.
        let mut old = Record::parse("");
        bag.write(&mut old);
        old.remove("item.seen");
        assert!(!Bag::read(&old).any_fresh());
        // 가득.
        assert!(!bag.full());
        while bag.items.len() < BAG_CAP {
            bag.add(Item::plain(sword));
        }
        assert!(bag.full());
    }

    /// 0226 "여벌 정리": 지키지 않는 여벌을 값싼 것부터 — 바탕마다 가장 값진 하나는 남고(낀 것보다 값진 여벌도), 낀 것·지키는 것은
    /// 건드리지 않는다. 가방은 그대로다(셈만).
    #[test]
    fn clearing_spares_leaves_the_best_of_each_base_and_what_is_kept() {
        let (sword, hammer) = (
            Base::Weapon(weapons::Id::Sword),
            Base::Weapon(weapons::Id::Hammer),
        );
        let mut bag = Bag::default();
        let worn = bag.add(Item::plain(sword));
        bag.gear.main = Some(worn);
        let cheap = bag.add(roll(sword, Rarity::Sturdy, 1, 3));
        let kept = bag.add(roll(sword, Rarity::Sturdy, 1, 4));
        bag.toggle_lock(kept);
        // 망치는 셋 다 안 꼈다: 가장 값진 것 하나가 남는다.
        let h_plain = bag.add(Item::plain(hammer));
        let h_rare = bag.add(roll(hammer, Rarity::Rare, 3, 9));
        let h_sturdy = bag.add(roll(hammer, Rarity::Sturdy, 1, 2));
        let before = bag.clone();
        let out = bag.clearable();
        assert_eq!(bag, before, "only counted");
        assert!(out.contains(&cheap) && out.contains(&h_plain) && out.contains(&h_sturdy));
        assert!(!out.contains(&worn) && !out.contains(&kept) && !out.contains(&h_rare));
        assert_eq!(out.len(), 3);
        // 값싼 것부터.
        let worth: Vec<u32> = out
            .iter()
            .map(|id| bag.get(*id).unwrap().salvage())
            .collect();
        assert!(worth.windows(2).all(|w| w[0] <= w[1]), "{worth:?}");
        // 낀 보통 검보다 값진 것을 막 주웠다: 정리해도 남는다 — 그 아래의 지키지 않는 것은 나간다.
        let found = bag.add(roll(sword, Rarity::Rare, 3, 21));
        let out = bag.clearable();
        assert!(!out.contains(&found), "better than what is worn");
        assert!(out.contains(&cheap) && !out.contains(&kept) && !out.contains(&worn));
    }

    /// 0226: 바닥에 둔 것은 기록에 갔다 온다(지역 · 자리 · 아이템), 지역마다 따로 바꾸고, 넘치면 새 것부터 남긴다.
    #[test]
    fn what_lies_on_the_ground_round_trips_per_region() {
        use crate::save::Record;
        let sword = Base::Weapon(weapons::Id::Sword);
        let (a, b) = (roll(sword, Rarity::Rare, 2, 5), Item::plain(sword));
        let mut g = Ground::default();
        g.set(0, [([1.25, 0.5, -3.0], a)].into_iter());
        g.set(2, [([0.0, 0.0, 7.0], b), ([4.0, 1.0, 2.0], a)].into_iter());
        let mut r = Record::parse("clears=1\n");
        g.write(&mut r);
        assert_eq!(Ground::read(&r), g);
        assert_eq!(g.of(0).collect::<Vec<_>>(), [([1.25, 0.5, -3.0], a)]);
        assert_eq!(g.of(2).count(), 2);
        assert_eq!(g.of(1).count(), 0);
        // 지역 2의 것을 주웠다: 그 지역만 비고 줄도 지워진다.
        g.set(2, std::iter::empty());
        g.write(&mut r);
        assert_eq!(Ground::read(&r).0.len(), 1);
        assert!(r.get("ground.1").is_none());
        Ground::default().write(&mut r);
        assert_eq!(r.to_text(), "clears=1\n");
        // 넘치면 새 것부터.
        let many = (0..GROUND_CAP + 3).map(|i| ([i as f32, 0.0, 0.0], b));
        g.set(1, many);
        let kept: Vec<f32> = g.of(1).map(|(p, _)| p[0]).collect();
        assert_eq!(kept.len(), GROUND_CAP);
        assert_eq!(kept[0], 3.0);
    }

    /// 0226 5절: 엘리트가 떨군 여벌 하나를 잔불로 바꾸면 지역마다 얼마인가(평균) — 레벨 값(`LEVEL_BASE + LEVEL_STEP × 레벨`)과
    /// 견주려고. 잰 값은 결정 문서에. `cargo test salvage_of_spares_probe -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn salvage_of_spares_probe() {
        let base = Base::Weapon(weapons::Id::Sword);
        for (luck, who) in [(1u8, "elite"), (2, "warden")] {
            for stage in 0..4 {
                let n = 20_000u64;
                let sum: u64 = (0..n)
                    .map(|seed| {
                        let seed = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15);
                        roll(base, roll_rarity(luck, seed), tier_cap(stage), seed).salvage() as u64
                    })
                    .sum();
                println!("{who} stage {stage}: {:.1}", sum as f64 / n as f64);
            }
        }
    }
}
