//! 떨굼의 바탕(0291 — 사장 "랜덤 드롭도.. 모든 무기/옷/장신구는 드롭가능"): 무엇이 **어느 지역부터** 떨어지나.
//!
//! 처음 얻는 곳(상자 · 숨은 물건 · 문지기 · 필드 보스 · 상인 · 깨어난 자리의 검)은 그대로 첫째 길이고, 떨굼은 둘째 길이다 — 가진 바탕의
//! 여벌만이 아니라 **아직 없는 바탕**도 떨어진다. 다만 바탕은 그것이 처음 나오는 지역(0274 ⑦ "단순한 것부터"의 차례)부터 떨굼에 들어,
//! 앞 지역에서 뒤 지역의 무기가 떨어지지 않는다. 그 지역은 표에서 선다(스테이지의 상자 표 · 문지기와 필드 보스의 장신구 · 덧옷의 숨은
//! 자리 · 상인이 서는 지역 · `stage::START_WEAPON`) — 손으로 지키는 목록이 없다.
//! 문지기 · 필드 보스가 처음 주는 장신구는 그 보스를 기록에서 쓰러뜨린 뒤에만 떨굼에 든다(그 보스의 몫 — 0270 D).
//! 떨굼마다의 확률은 `tuning`(`MOB_ITEM_DROP` · `ELITE_REPEAT_SPARE`), 등급은 `items::roll_rarity`, 세기의 상한은 `items::tier_cap`.
use crate::items::Base;
use crate::stage::{Loot, REGIONS, STAGES};

/// 바탕이 떨굼에 드는 문.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gate {
    /// 그 지역에 들어서면(상자 · 숨은 물건 · 상인 · 시작의 검).
    Region,
    /// 그 지역의 문지기를 기록에서 처음 이긴 뒤.
    Keeper,
    /// 그 지역의 필드 보스를 기록에서 처음 쓰러뜨린 뒤.
    Field,
}

/// 바탕이 처음 나오는 지역과 그 문(맨손은 아이템이 아니라 없다). 얻는 곳이 여럿이면 가장 앞 지역 — 열린 곳(상자 · 상인 …)이 보스의 것보다 먼저.
pub fn first(base: Base) -> Option<(usize, Gate)> {
    use crate::weapons::Id as W;
    let chest = |l: Loot| {
        STAGES[..REGIONS]
            .iter()
            .position(|d| d.chest_loot.contains(&l))
    };
    match base {
        Base::Weapon(W::Fists) => None,
        Base::Weapon(w) if w == crate::stage::START_WEAPON => Some((0, Gate::Region)),
        Base::Weapon(w) => chest(Loot::Weapon(w)).map(|r| (r, Gate::Region)),
        Base::Shield(id) => chest(Loot::Shield(id)).map(|r| (r, Gate::Region)),
        Base::Garb(g) => {
            let prefix = crate::garb::def(g).region();
            STAGES[..REGIONS]
                .iter()
                .position(|d| d.find_prefix == prefix)
                .map(|r| (r, Gate::Region))
        }
        Base::Charm(c) => {
            let sold = crate::growth::SHOP
                .iter()
                .any(|(w, _)| *w == crate::growth::Ware::Charm(c));
            let open = [chest(Loot::Charm(c)), sold.then(merchant_region).flatten()]
                .into_iter()
                .flatten()
                .min();
            let keeper = STAGES[..REGIONS]
                .iter()
                .position(|d| d.boss_charm == Some(c))
                .map(|r| (r, Gate::Keeper));
            let field = STAGES[..REGIONS]
                .iter()
                .position(|d| d.field.as_ref().is_some_and(|f| f.charm == Some(c)))
                .map(|r| (r, Gate::Field));
            open.map(|r| (r, Gate::Region)).or(keeper).or(field)
        }
    }
}

/// 처음 상인이 서는 지역(지도의 `stage::MERCHANT_GLYPH`) — 상인이 파는 장신구는 거기부터 떨어진다.
pub fn merchant_region() -> Option<usize> {
    STAGES[..REGIONS]
        .iter()
        .position(|d| d.map.contains(crate::stage::MERCHANT_GLYPH))
}

/// 모든 바탕(표 순서: 무기 · 방패 · 장신구 · 덧옷 — 맨손 빼고).
pub fn all_bases() -> Vec<Base> {
    let mut v: Vec<Base> = crate::weapons::IDS
        .into_iter()
        .filter(|&w| w != crate::weapons::Id::Fists)
        .map(Base::Weapon)
        .collect();
    v.extend(crate::shield::TABLE.iter().map(|d| Base::Shield(d.id)));
    v.extend(crate::charms::TABLE.iter().map(|d| Base::Charm(d.id)));
    v.extend(crate::garb::TABLE.iter().map(|d| Base::Garb(d.id)));
    v
}

/// 지역 `stage`의 떨굼에 드는 바탕(순수): 처음 나오는 지역이 `stage` 이하이고, 보스의 문이면 그 보스를 이겼을 때(`beaten(지역, 문)`).
pub fn pool(stage: usize, beaten: impl Fn(usize, Gate) -> bool) -> Vec<Base> {
    all_bases()
        .into_iter()
        .filter(|&b| match first(b) {
            Some((r, Gate::Region)) => r <= stage,
            Some((r, g)) => r <= stage && beaten(r, g),
            None => false,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::charms::Id as C;
    use crate::weapons::Id as W;

    /// 모든 바탕(맨손 빼고)이 처음 나오는 지역을 가진다 — 떨어지지 못하는 것이 없다(사장 "모든 무기/옷/장신구는 드롭가능").
    #[test]
    fn every_base_has_a_first_region() {
        for b in all_bases() {
            assert!(first(b).is_some(), "{b:?} never drops");
        }
        assert_eq!(first(Base::Weapon(W::Fists)), None);
    }

    /// 얻는 차례(0274 ⑦)를 따른다: 성소 = 검 · 망치 · 방패, 마을 = 창 · 단검, 정원 = 활 · 대검 · 낫, 작업층 = 쇠뇌 · 지팡이 · 완드.
    /// 상인의 장신구는 상인이 처음 서는 곳(성소), 보스의 장신구는 그 보스를 이긴 뒤.
    #[test]
    fn bases_drop_from_where_they_first_appear() {
        let at = |b| first(b).unwrap();
        for (w, r) in [
            (W::Sword, 0),
            (W::Hammer, 0),
            (W::Spear, 1),
            (W::Daggers, 1),
            (W::Bow, 2),
            (W::Greatsword, 2),
            (W::Scythe, 2),
            (W::Wand, 3),
            (W::Crossbow, 3),
            (W::Staff, 3),
        ] {
            assert_eq!(at(Base::Weapon(w)), (r, Gate::Region), "{w:?}");
        }
        assert_eq!(
            at(Base::Shield(crate::shield::Id::Pilgrim)),
            (0, Gate::Region)
        );
        assert_eq!(merchant_region(), Some(0));
        for c in [C::Pouch, C::Feet, C::Shell, C::Hunger, C::Ear] {
            assert_eq!(at(Base::Charm(c)), (0, Gate::Region), "{c:?}");
        }
        assert_eq!(at(Base::Charm(C::Cloth)), (1, Gate::Region));
        assert_eq!(at(Base::Charm(C::Hand)), (0, Gate::Keeper));
        assert_eq!(at(Base::Charm(C::BellShard)), (1, Gate::Keeper));
        assert_eq!(at(Base::Charm(C::StillBell)), (0, Gate::Field));
        assert_eq!(at(Base::Charm(C::Doorknob)), (1, Gate::Field));
        assert_eq!(at(Base::Charm(C::Sprout)), (2, Gate::Field));
        assert_eq!(at(Base::Charm(C::WetScale)), (3, Gate::Field));
        assert_eq!(at(Base::Charm(C::Coil)), (4, Gate::Field));
        assert_eq!(at(Base::Charm(C::ThreadLoop)), (6, Gate::Field));
        assert_eq!(at(Base::Charm(C::SapBand)), (7, Gate::Field));
        assert_eq!(at(Base::Garb(crate::garb::Id::Apron)), (1, Gate::Region));
        // 0301: 숨은 자리의 지역부터(정원 2 · 갱도 3), 숨은 자리가 없는 종지기의 소매는 표에 적힌 지역(마을 1)부터.
        assert_eq!(at(Base::Garb(crate::garb::Id::Yoke)), (2, Gate::Region));
        assert_eq!(at(Base::Garb(crate::garb::Id::Smock)), (3, Gate::Region));
        assert_eq!(at(Base::Garb(crate::garb::Id::Sleeves)), (1, Gate::Region));
        // 성소의 떨굼에는 마을 · 정원 · 작업층의 무기가 없다. 보스를 이기기 전에는 그 장신구도 없다.
        let first_pool = pool(0, |_, _| false);
        assert!(first_pool.contains(&Base::Weapon(W::Hammer)));
        assert!(!first_pool.contains(&Base::Weapon(W::Spear)));
        assert!(!first_pool.contains(&Base::Charm(C::Hand)));
        assert!(pool(0, |_, g| g == Gate::Keeper).contains(&Base::Charm(C::Hand)));
        assert_eq!(pool(REGIONS - 1, |_, _| true).len(), all_bases().len());
    }
}
