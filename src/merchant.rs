//! 상인(0291 — 사장 "방패는 가게에서 빼고, npc 에게 가게주인의 역할을 맡기자" · "2층이나 3층마다 가게가 npc 가 있고, 그 npc 와 거래 가능한 형태").
//!
//! 화로의 가게 탭이 하던 사기는 세계에 선 상인(주민 표의 `Work::Trade` 줄 — 지도 `stage::MERCHANT_GLYPH`)이 맡는다: 말을 걸면 사는 창이 열린다.
//! 진열은 둘 — 늘 같은 것(`growth::SHOP`: 장신구 넷 · 등잔 기름, 한 번씩)과 **그 지역의 짐**(`STOCK`개 — 그 지역까지 나온 바탕의 아이템,
//! 등급 · 옵션을 굴린 것, 값은 등급으로). 짐은 상인을 처음 만날 때 풀고, **쉬면 새로 푼다**(기록 `stock.<n>` — 판을 넘어 남는다).
//! 벼리기 · 거두기는 화로에 남는다(화로의 벼리기 탭), 여벌을 잔불로 바꾸기는 화로의 가방 탭.
//!
//! 이 파일은 순수한 규칙이다(값 · 짐 굴리기 · 기록의 글). 화면과 사기는 `app/shop.rs`.
use crate::items::{self, Base, Item, Rarity};

/// 한 지역의 짐 수.
pub const STOCK: usize = 3;
/// 짐을 굴리는 급(`items::roll_rarity` — 엘리트의 급: 보통 20 · 단단한 55 · 드문 25).
pub const STOCK_LUCK: u8 = 1;

/// 짐 하나: 어느 지역의 상인 것인가 · 팔렸나 · 아이템.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ware {
    pub region: u8,
    pub sold: bool,
    pub item: Item,
}

/// 값(잔불): 등급의 바탕 + 옵션의 단마다(`tuning::MERCHANT_PRICE` · `MERCHANT_PRICE_TIER`). 거두는 값(`Item::salvage`)의 다섯 배 남짓 —
/// 사서 거두면 잃는다. 고유는 굴리지 않는다(드문 것의 값).
pub fn price(item: &Item) -> u32 {
    use crate::tuning::{MERCHANT_PRICE, MERCHANT_PRICE_TIER};
    let base = match item.rarity {
        Rarity::Plain => MERCHANT_PRICE[0],
        Rarity::Sturdy => MERCHANT_PRICE[1],
        Rarity::Rare | Rarity::Unique => MERCHANT_PRICE[2],
    };
    let tiers: u32 = item.affixes.iter().flatten().map(|a| a.tier as u32).sum();
    base + tiers * MERCHANT_PRICE_TIER
}

/// 짐을 푼다(순수 — 같은 씨앗 = 같은 짐): 그 지역의 떨굼 바탕(`pool`)에서 서로 다른 바탕 `STOCK`개(바탕이 모자라면 있는 만큼), 등급은
/// `STOCK_LUCK`의 급으로, 세기의 상한은 그 지역(`items::tier_cap`).
pub fn roll_stock(region: usize, pool: &[Base], seed: u64) -> Vec<Item> {
    let mut left: Vec<Base> = pool.to_vec();
    let mut out = Vec::new();
    for k in 0..STOCK as u64 {
        let s = seed ^ (k.wrapping_add(1)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let Some(base) = items::pick_base(&left, &[], s) else {
            break;
        };
        left.retain(|b| *b != base);
        let rarity = items::roll_rarity(STOCK_LUCK, s);
        out.push(items::roll(base, rarity, items::tier_cap(region), s));
    }
    out
}

/// 기록의 키(바꾸지 않는다): `stock.<n>` = `<지역>|<팔렸나 0/1>|<아이템의 글>`.
const KEY: &str = "stock.";

pub fn read(r: &crate::save::Record) -> Vec<Ware> {
    let mut rows: Vec<(u32, Ware)> = r
        .with_prefix(KEY)
        .filter_map(|(n, text)| {
            let mut parts = text.splitn(3, '|');
            let region = parts.next()?.parse().ok()?;
            let sold = parts.next()? == "1";
            let item = Item::decode(parts.next()?)?;
            Some((n.parse().ok()?, Ware { region, sold, item }))
        })
        .collect();
    rows.sort_by_key(|(n, _)| *n);
    rows.into_iter().map(|(_, w)| w).collect()
}

pub fn write(stock: &[Ware], r: &mut crate::save::Record) {
    r.remove_prefix(KEY);
    for (n, w) in stock.iter().enumerate() {
        r.set(
            &format!("{KEY}{n}"),
            format!("{}|{}|{}", w.region, w.sold as u8, w.item.encode()),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 짐은 서로 다른 바탕 셋, 그 지역의 떨굼 바탕에서만, 세기는 그 지역의 상한 안 — 같은 씨앗이면 같은 짐.
    #[test]
    fn the_stock_is_three_different_bases_from_the_regions_pool() {
        for region in 0..crate::stage::REGIONS {
            let pool = crate::drops::pool(region, |_, _| false);
            for seed in 0..40u64 {
                let got = roll_stock(region, &pool, seed);
                assert_eq!(got.len(), STOCK);
                for (i, it) in got.iter().enumerate() {
                    assert!(pool.contains(&it.base), "{:?}", it.base);
                    assert!(got[i + 1..].iter().all(|o| o.base != it.base));
                    assert!(it
                        .affixes
                        .iter()
                        .flatten()
                        .all(|a| a.tier <= items::tier_cap(region)));
                }
                assert_eq!(got, roll_stock(region, &pool, seed));
            }
        }
        assert!(roll_stock(0, &[], 1).is_empty());
    }

    /// 값은 등급으로 오르고, 사서 거두면 늘 잃는다(값 > 거두는 값의 세 배).
    #[test]
    fn prices_rise_with_rarity_and_never_pay_back_when_salvaged() {
        let pool = crate::drops::all_bases();
        for seed in 0..200u64 {
            for r in [Rarity::Plain, Rarity::Sturdy, Rarity::Rare] {
                let it = items::roll(pool[seed as usize % pool.len()], r, items::TIERS, seed);
                assert!(price(&it) > 3 * it.salvage(), "{it:?}");
            }
        }
        let plain = price(&Item::plain(pool[0]));
        let sturdy = items::roll(pool[0], Rarity::Sturdy, 1, 3);
        assert!(plain < price(&sturdy));
    }

    #[test]
    fn the_stock_round_trips_through_the_record() {
        let pool = crate::drops::pool(2, |_, _| true);
        let mut stock: Vec<Ware> = roll_stock(2, &pool, 7)
            .into_iter()
            .map(|item| Ware {
                region: 2,
                sold: false,
                item,
            })
            .collect();
        stock[1].sold = true;
        let mut r = crate::save::Record::default();
        write(&stock, &mut r);
        assert_eq!(read(&r), stock);
        write(&[], &mut r);
        assert!(read(&r).is_empty());
    }
}
