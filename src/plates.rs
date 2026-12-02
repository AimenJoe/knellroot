//! 무기 판(0270 C1 → 0272 — 순수 규칙): 기술 판을 **공통 판**(갈래 셋 — 흐름·맞받기·자리의 패시브·다리·맺음, 어느 무기든)과
//! **무기 종류마다의 판**(`weapons::CLASSES` — 한손검·망치·지팡이·쇠뇌·활), 보조 장비 **방패의 판**으로 나눈다. 무기 판은 그 종류의
//! 대표 타입 둘이 왼쪽·오른쪽 갈래, 가운데는 그 종류의 물리 속성(참격·타격 …)의 열.
//!
//! 판은 "칸이 어디에 서나"의 보기다 — 스킬의 단은 하나(`skills::Board::rank` 그대로, 한 스킬이 여러 무기 판에 서도 한 번 배우면 다),
//! 줄의 열림만 **그 판에 쓴 점수**로 센다(`Plate::spent` · `Plate::row_open`). 그래서 판을 가르고 이름을 바꿔도 기록은 그대로다
//! (판에 쓴 점수는 스킬마다의 단에서 다시 센다 — 못 서게 된 칸만 `drop_unseated`가 돌려준다).
//!
//! 살 수 있나는 `offer_on` — 공통 판은 `Board::offer` 그대로(쓴 점수 합의 줄·길), 무기 판은 줄·길 대신 **그 판의 줄**(`row_open` — 셈은 `offer_in`이 판의 점수를 한 번 세어)로.
//! 사는 것도 `buy_on` 한 곳을 지나 단·기록은 같은 `Board`에 남는다.

use crate::i18n::Tr;
use crate::progression::{Vein, VEINS};
use crate::skills::{Board, Entry, Id, Offer, Ult, ENTRIES, IDS};
use crate::status::Kind;
use crate::weapons::{Class, Grip, CLASSES};

/// 판 하나: 공통 · 무기 종류 · 방패(보조 장비 — 한손 계열과 함께 든다).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plate {
    Body,
    Class(Class),
    Shield,
}

/// 판의 수: 공통 + 종류마다 + 방패.
pub const NP: usize = CLASSES.len() + 2;

/// 판의 표 차례(`Plate::index`): 공통 먼저 · 종류(표의 차례) · 방패가 끝(보조 장비). 종류 표에 한 줄을 더하면 판이 하나 는다.
/// 스킬 탭의 화면 차례는 이것이 아니라 `Plate::tab_rank`(0297).
pub const PLATES: [Plate; NP] = {
    let mut out = [Plate::Body; NP];
    let mut i = 0;
    while i < CLASSES.len() {
        out[i + 1] = Plate::Class(CLASSES[i].class);
        i += 1;
    }
    out[NP - 1] = Plate::Shield;
    out
};

/// 스킬 탭에서 방패 판의 자리(0297 — 맨손 다음 · 한손검 앞, `Plate::tab_rank`): 종류의 `ClassDef::tab`과 한 줄에 선다.
pub const SHIELD_TAB: u8 = 2;

/// 방패 판의 대표 타입 둘 · 큰 기술 · 가운데 열의 머리(0270 C — 종류의 것은 `weapons::CLASSES`).
pub const SHIELD_PAIR: [Kind; 2] = [Kind::Drain, Kind::Knell];
pub const SHIELD_GREAT: Ult = Ult::Bell;

/// 대표 속성으로 어느 트리에도 서지 않는 속성(비어 있어야 한다 — 시험이 본다). 0274 ②에서 한손검이 균열을 내려놓은 동안 그 결은
/// 한손검 트리에 잠시 더 섰고(`CARRIED`), ③에서 쌍단검 트리(날카로움 · 균열)가 와 그 줄을 걷었다.
#[cfg(test)]
pub const HOMELESS: [Kind; 0] = [];

/// 무기 판의 줄이 열리는 때(그 판에 쓴 점수): 첫 스킬 · 둘째 스킬 · 결과 큰 기술.
pub const PLATE_ROWS: [u32; 3] = [0, 3, 6];

/// 무기 판의 칸 자리: 갈래(왼쪽 = 대표 타입 A · 가운데 · 오른쪽 = 대표 타입 B).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Col {
    Left,
    Mid,
    Right,
}

/// 무기 판의 칸 하나.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seat {
    pub entry: Entry,
    pub row: u8,
    pub col: Col,
}

impl Plate {
    /// 쥔 꼴의 첫 판(0272 → 0281 — 스킬 탭을 열 때의 판): 종류의 판(방패와 함께여도 — 무기 트리가 먼저), 맨손과 방패는 방패 판,
    /// 맨손은 무기 판이 없다. 쥔 꼴이 켜는 판을 다 보려면 `holds`(방패와 함께면 둘).
    pub fn held(g: Grip) -> Option<Plate> {
        match g {
            Grip::Bare => None,
            Grip::Class(c) | Grip::Shield(Some(c)) => Some(Plate::Class(c)),
            Grip::Shield(None) => Some(Plate::Shield),
        }
    }

    /// 쥔 꼴 `g`가 이 판의 스킬을 쓰나(0281 — 판 줄의 금빛 점): 판의 꼴의 비트가 쥔 꼴의 비트에 드나(`skills::grip_bit` 한 곳 —
    /// 한손 무기와 방패면 그 종류의 판과 방패 판 둘). 공통 판은 쥔 것을 묻지 않는다(거짓).
    pub fn holds(self, g: Grip) -> bool {
        self.grip()
            .is_some_and(|p| crate::skills::grip_bit(p) & crate::skills::grip_bit(g) != 0)
    }

    /// 이 판의 스킬을 다는 쥔 꼴(`held`의 거꾸로 — 공통 판은 쥔 것을 묻지 않는다): 방패 판은 맨손과 방패(`Shield(None)` — 방패의
    /// 비트만), 종류의 판은 그 종류만.
    pub fn grip(self) -> Option<Grip> {
        match self {
            Plate::Body => None,
            Plate::Class(c) => Some(Grip::Class(c)),
            Plate::Shield => Some(Grip::Shield(None)),
        }
    }

    /// 판의 이름(판 줄).
    pub fn name(self) -> Tr {
        match self {
            Plate::Body => |s| s.plate_common,
            Plate::Class(c) => c.def().name,
            Plate::Shield => |s| s.plate_shield,
        }
    }

    /// 무기 판의 대표 타입 둘(왼쪽 · 오른쪽 갈래) — 공통 판은 없다.
    pub fn pair(self) -> Option<[Kind; 2]> {
        match self {
            Plate::Body => None,
            Plate::Class(c) => Some(c.def().pair),
            Plate::Shield => Some(SHIELD_PAIR),
        }
    }

    /// 무기 판의 큰 기술(셋째 줄 가운데).
    pub fn great(self) -> Option<Ult> {
        match self {
            Plate::Body => None,
            Plate::Class(c) => Some(c.def().great),
            Plate::Shield => Some(SHIELD_GREAT),
        }
    }

    /// 무기 판 가운데 열의 머리: 그 종류의 물리 속성(참격·타격·관통·마법), 방패 판은 방어.
    pub fn attribute(self) -> Option<Tr> {
        match self {
            Plate::Body => None,
            Plate::Class(c) => Some(c.def().attribute),
            Plate::Shield => Some(|s| s.attr_guard),
        }
    }

    /// 판의 차례(`PLATES`의 자리).
    #[cfg(test)]
    pub fn index(self) -> usize {
        PLATES.iter().position(|p| *p == self).unwrap_or(0)
    }

    /// 스킬 탭에서 "그 밖"의 차례(0297 — 사장 2026-12-02 "장착된 무기, 맨손, 방패, 간단하고 흔한 무기순"): 공통 0 · 방패
    /// `SHIELD_TAB` · 종류는 표의 `ClassDef::tab`. 작을수록 앞 — 표의 차례(`index`)는 그대로 두고 화면만 줄 세운다.
    pub fn tab_rank(self) -> u8 {
        match self {
            Plate::Body => 0,
            Plate::Class(c) => c.def().tab,
            Plate::Shield => SHIELD_TAB,
        }
    }

    /// 칸 `e`가 이 판에 서나: 공통 판 = 패시브·맺음·다리(지금 판의 갈래 셋 — 0270 C 세부 설계), 무기 판 = `seats`.
    pub fn has(self, e: Entry) -> bool {
        match self {
            Plate::Body => matches!(e, Entry::Cell(_) | Entry::Key(_) | Entry::Link(_)),
            Plate::Class(_) | Plate::Shield => self.with_seats(|t| t.iter().any(|s| s.entry == e)),
        }
    }

    /// 판의 칸을 빌려 읽는다(0292): 칸은 표에서만 서는 값이라 판마다 한 번 지어 둔다 — `has` · `seat` · `spent`가 칸 하나를 물을 때마다
    /// `seats`의 Vec을 새로 지어, 쉼터가 빛나는지(`can_buy` — 틱마다)에 틱당 수만 번 할당했다(정원 어귀 틱 ≈ 3.9ms, 0292 재기).
    /// `PLATES`에 없는 판(있을 수 없지만)은 그 자리에서 짓는다.
    fn with_seats<R>(self, f: impl FnOnce(&[Seat]) -> R) -> R {
        static TABLE: std::sync::OnceLock<Vec<Vec<Seat>>> = std::sync::OnceLock::new();
        let table = TABLE.get_or_init(|| PLATES.iter().map(|p| p.build_seats()).collect());
        match PLATES.iter().position(|p| *p == self) {
            Some(i) => f(&table[i]),
            None => f(&self.build_seats()),
        }
    }

    /// 이 판에 선 칸(`ENTRIES`의 자리, 그 차례).
    pub fn entries(self) -> Vec<usize> {
        (0..ENTRIES.len())
            .filter(|&i| self.has(ENTRIES[i]))
            .collect()
    }

    /// 무기 판의 칸 `e`의 자리.
    pub fn seat(self, e: Entry) -> Option<Seat> {
        self.with_seats(|t| t.iter().find(|s| s.entry == e).copied())
    }

    /// 판의 칸들: 그 판의 비트를 가진 스킬(타입으로 갈래, 첫 줄 스킬은 줄 0 · 나머지 줄 1) + 셋째 줄의 결(대표 타입의 결이 있으면)과
    /// 큰 기술. 공통 판은 무기 판의 칸이 없다(`skills::ENTRIES`의 패시브·다리·맺음).
    pub fn seats(self) -> Vec<Seat> {
        self.with_seats(<[Seat]>::to_vec)
    }

    /// `seats`의 몸(판마다 한 번 — `with_seats`).
    fn build_seats(self) -> Vec<Seat> {
        let (Some([a, b]), Some(great)) = (self.pair(), self.great()) else {
            return Vec::new();
        };
        let Some(grip) = self.grip() else {
            return Vec::new();
        };
        let col_of = |k: Kind| {
            if k == a {
                Col::Left
            } else if k == b {
                Col::Right
            } else {
                Col::Mid
            }
        };
        let mut out: Vec<Seat> = IDS
            .iter()
            .filter(|id| id.def().fits(grip))
            .map(|&id: &Id| Seat {
                entry: Entry::Skill(id),
                row: u8::from(id.def().row > 0),
                col: col_of(id.def().kind),
            })
            .collect();
        for (k, col) in [(a, Col::Left), (b, Col::Right)] {
            if let Some(v) = VEINS.iter().copied().find(|v: &Vein| v.kind() == k) {
                out.push(Seat {
                    entry: Entry::Vein(v),
                    row: 2,
                    col,
                });
            }
        }
        out.push(Seat {
            entry: Entry::Ult(great),
            row: 2,
            col: Col::Mid,
        });
        out
    }

    /// 이 판에 쓴 점수(판에 선 칸의 산 단 — 여러 판에 선 스킬은 판마다 센다: 줄의 열림만 보는 셈이다). 공통 판은 그 패시브·맺음·다리.
    pub fn spent(self, board: &Board) -> u32 {
        ENTRIES
            .iter()
            .filter(|&&e| self.has(e))
            .map(|&e| e.paid(board.rank(e)))
            .sum()
    }

    /// `row`줄이 이 판에서 열렸나(무기 판의 줄 — 공통 판은 쓴 점수 합의 `ROW_NEEDS`로 연다, `offer_on`).
    /// 제품 코드는 판의 점수를 한 번 센 `offer_in`이 같은 셈(`spent < row_need`)을 한다(0292) — 이것은 시험이 읽는 말.
    #[cfg(test)]
    pub fn row_open(self, board: &Board, row: u8) -> bool {
        self.spent(board) >= row_need(row)
    }
}

/// 무기 판의 `row`줄이 열리는 그 판의 점수.
pub fn row_need(row: u8) -> u32 {
    PLATE_ROWS[(row as usize).min(PLATE_ROWS.len() - 1)]
}

/// 판 `plate`에서 칸 `e`의 다음 단을 지금 살 수 있나(0270 C2). 공통 판(또는 그 판에 서지 않은 칸)은 `Board::offer` 그대로.
/// 무기 판은 쓴 점수 합의 줄(`ROW_NEEDS`)과 판의 길(0215)을 묻지 않고 **그 판의 줄**로 연다 — `Locked(n)` = 이 판에 n점 더.
/// 결의 칸은 지금 규칙 그대로(그 타입의 스킬을 먼저 배워야 — `Offer::Cut`), 큰 기술은 첫 단의 값 `ULT_LEARN`.
pub fn offer_on(plate: Plate, board: &Board, e: Entry, total: u32) -> Offer {
    offer_in(plate, board, e, total, &std::cell::OnceCell::new())
}

/// `offer_on`의 몸: 판에 쓴 점수 `spent`는 처음 물을 때 한 번 센다(0292 — `can_buy`는 판마다 한 번 센 것을 칸마다 돌려쓴다).
fn offer_in(
    plate: Plate,
    board: &Board,
    e: Entry,
    total: u32,
    spent: &std::cell::OnceCell<u32>,
) -> Offer {
    let Some(seat) = plate.seat(e) else {
        return board.offer(e, total);
    };
    let spent = || *spent.get_or_init(|| plate.spent(board));
    if board.rank(e) >= e.max() {
        Offer::Full
    } else if spent() < row_need(seat.row) {
        Offer::Locked(row_need(seat.row) - spent())
    } else if matches!(e, Entry::Vein(_)) && !board.reachable(e) {
        Offer::Cut
    } else if board.left(total) < e.price(board.rank(e)) {
        Offer::Short
    } else {
        Offer::Ready
    }
}

/// 판 `plate`에서 칸 `e`의 다음 단을 산다(`offer_on`이 살 수 있다고 할 때만) — 단은 같은 `Board`에(기록 키 그대로).
pub fn buy_on(plate: Plate, board: &mut Board, e: Entry, total: u32) -> bool {
    if plate.seat(e).is_none() {
        return board.buy(e, total);
    }
    if offer_on(plate, board, e, total) != Offer::Ready {
        return false;
    }
    board.raise(e);
    true
}

/// 어느 판에서든 지금 살 수 있는 칸이 있나(쉼터가 빛난다 · 탭 머리의 민트 점 · 튜토리얼의 배우기 걸음).
pub fn can_buy(board: &Board, total: u32) -> bool {
    PLATES.iter().any(|&p| {
        let spent = std::cell::OnceCell::new();
        ENTRIES
            .iter()
            .any(|&e| p.has(e) && offer_in(p, board, e, total, &spent) == Offer::Ready)
    })
}

/// 칸 `e`가 어느 판에든 서나(공통 판 또는 무기 판 하나 — 0270 C5).
pub fn stands(e: Entry) -> bool {
    PLATES.iter().any(|p| p.has(e))
}

/// 0270 C5 — 판에 못 서는 칸의 점수 돌려주기: 어느 판에도 서지 않는 칸(판이 바뀌어 자리를 잃은 스킬·큰 기술·패시브·다리·맺음·결)은
/// 처음으로 되돌려 그 점수가 남은 점수로 돌아가게 한다(`Board::forget`). 나머지 산 것은 그대로. 기록을 읽을 때 한 번(`save`의
/// `migrate_after_read` — `Board::sane` 앞: 되돌린 스킬의 결은 `sane`이 닫는다). 그 칸이 끼워져 있던 스킬 칸은 빈 칸이 되고
/// (안 배운 스킬이 놓인 칸 = 빈 칸, 0166), 끼운 큰 기술은 `wearable_ult`가 배운 다른 것으로 옮긴다.
pub fn drop_unseated(board: Board) -> Board {
    drop_where(board, stands)
}

/// `drop_unseated`의 몸: `stands`가 거짓인 칸을 잊는다(시험은 가짜 판으로 부른다 — 지금은 모든 칸이 어느 판에든 선다).
fn drop_where(mut board: Board, stands: impl Fn(Entry) -> bool) -> Board {
    for e in ENTRIES {
        if !stands(e) && board.rank(e) > 0 {
            board.forget(e);
        }
    }
    board
}

/// 칸 `e`를 보여 줄 판: `prefer`(든 무기·부무기의 판 차례) 가운데 그 칸이 선 첫 판, 없으면 `PLATES` 차례의 첫 판.
pub fn home(e: Entry, prefer: &[Plate]) -> Plate {
    prefer
        .iter()
        .chain(PLATES.iter())
        .copied()
        .find(|p| p.has(e))
        .unwrap_or(Plate::Body)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 0292: 판의 칸을 한 번 지어 두고(`with_seats`) 판에 쓴 점수를 판마다 한 번 세는(`offer_in`) 셈이 옛 셈(칸 하나를 물을 때마다
    /// 칸을 짓고 점수를 센다 — 아래 `*0`)과 같다. 칸을 차례로 사 가며 여러 판(기록)과 여러 점수 합에서 판 · 칸마다 견준다.
    #[test]
    fn cached_seats_and_offers_match_the_plain_reckoning() {
        // 옛 셈의 재료: 판마다 `build_seats`(칸을 짓는 몸은 그대로 — 견주는 것은 빌려 읽기와 점수 세기의 자리).
        let built: Vec<Vec<Seat>> = PLATES.iter().map(|p| p.build_seats()).collect();
        let seats0 = |p: Plate| &built[PLATES.iter().position(|q| *q == p).unwrap()];
        let has0 = |p: Plate, e: Entry| match p {
            Plate::Body => matches!(e, Entry::Cell(_) | Entry::Key(_) | Entry::Link(_)),
            Plate::Class(_) | Plate::Shield => seats0(p).iter().any(|s| s.entry == e),
        };
        let spent0 = |p: Plate, b: &Board| -> u32 {
            ENTRIES
                .iter()
                .filter(|&&e| has0(p, e))
                .map(|&e| e.paid(b.rank(e)))
                .sum()
        };
        let offer0 = |p: Plate, b: &Board, e: Entry, total: u32| -> Offer {
            let Some(seat) = seats0(p).iter().find(|s| s.entry == e) else {
                return b.offer(e, total);
            };
            if b.rank(e) >= e.max() {
                Offer::Full
            } else if spent0(p, b) < row_need(seat.row) {
                Offer::Locked(row_need(seat.row) - spent0(p, b))
            } else if matches!(e, Entry::Vein(_)) && !b.reachable(e) {
                Offer::Cut
            } else if b.left(total) < e.price(b.rank(e)) {
                Offer::Short
            } else {
                Offer::Ready
            }
        };
        for p in PLATES {
            assert_eq!(&p.seats(), seats0(p), "{p:?}");
            for e in ENTRIES {
                assert_eq!(p.has(e), has0(p, e), "{p:?} {e:?}");
                assert_eq!(p.seat(e), seats0(p).iter().find(|s| s.entry == e).copied());
            }
        }
        let mut b = Board::default();
        let mut bought = 0;
        for step in 0..60 {
            for total in [0, 3, 10, 99] {
                for p in PLATES {
                    assert_eq!(p.spent(&b), spent0(p, &b));
                    // 판에 서지 않은 칸은 둘 다 `Board::offer` 그대로다 — 판에 선 칸만 견준다.
                    for e in ENTRIES.into_iter().filter(|&e| has0(p, e)) {
                        assert_eq!(offer_on(p, &b, e, total), offer0(p, &b, e, total));
                    }
                }
                let plain = PLATES.iter().any(|&p| {
                    ENTRIES
                        .iter()
                        .any(|&e| has0(p, e) && offer0(p, &b, e, total) == Offer::Ready)
                });
                assert_eq!(can_buy(&b, total), plain, "step {step} total {total}");
            }
            let ready: Vec<(Plate, Entry)> = PLATES
                .iter()
                .flat_map(|&p| ENTRIES.iter().map(move |&e| (p, e)))
                .filter(|&(p, e)| p.has(e) && offer_on(p, &b, e, 99) == Offer::Ready)
                .collect();
            let Some(&(p, e)) = ready.get(step * 7 % ready.len().max(1)) else {
                break;
            };
            assert!(buy_on(p, &mut b, e, 99));
            bought += 1;
        }
        assert!(bought > 20, "walked only {bought} purchases");
    }

    const SWORD: Plate = Plate::Class(Class::Sword);
    const HAMMER: Plate = Plate::Class(Class::Hammer);
    const STAFF: Plate = Plate::Class(Class::Staff);
    const CROSSBOW: Plate = Plate::Class(Class::Crossbow);
    const BOW: Plate = Plate::Class(Class::Bow);
    const SPEAR: Plate = Plate::Class(Class::Spear);
    const DAGGER: Plate = Plate::Class(Class::Dagger);
    const GREATSWORD: Plate = Plate::Class(Class::Greatsword);
    const SCYTHE: Plate = Plate::Class(Class::Scythe);
    const WAND: Plate = Plate::Class(Class::Wand);
    const MONK: Plate = Plate::Class(Class::Monk);

    #[test]
    fn every_weapon_plate_pairs_two_different_types_and_every_type_has_a_home() {
        let mut homes = Vec::new();
        for p in PLATES.into_iter().skip(1) {
            let [a, b] = p.pair().unwrap();
            assert!(
                a != b && a != Kind::Physical && b != Kind::Physical,
                "{p:?}"
            );
            homes.extend([a, b]);
        }
        for k in crate::status::TYPED {
            assert_eq!(
                homes.contains(&k),
                !HOMELESS.contains(&k),
                "{k:?} belongs to no weapon"
            );
        }
    }

    /// 0272: 판 줄 = 공통 · 종류(표의 차례) · 방패. 종류마다 판 하나 — 쥔 꼴과 판은 서로의 거꾸로다(맨손은 무기 판이 없다).
    #[test]
    fn the_strip_is_common_then_every_class_then_the_shield() {
        assert_eq!(
            PLATES,
            [
                Plate::Body,
                SWORD,
                HAMMER,
                STAFF,
                CROSSBOW,
                BOW,
                SPEAR,
                DAGGER,
                GREATSWORD,
                SCYTHE,
                WAND,
                MONK,
                Plate::Shield
            ]
        );
        assert_eq!(PLATES.len(), CLASSES.len() + 2);
        for (i, c) in CLASSES.iter().enumerate() {
            assert_eq!(PLATES[i + 1], Plate::Class(c.class));
        }
        for p in PLATES {
            assert_eq!(PLATES[p.index()], p);
            assert_eq!(
                p.grip().and_then(Plate::held),
                (p != Plate::Body).then_some(p)
            );
            assert_eq!(p.attribute().is_some(), p != Plate::Body);
        }
        assert_eq!(Plate::held(Grip::Bare), None);
        use crate::weapons::Id as W;
        // 0286: 맨손은 종류(맨손 트리) — 0290부터 방패를 들면 맨손 트리와 방패 트리(아래).
        assert_eq!(Plate::held(W::Fists.grip(false)), Some(MONK), "bare hands");
        assert_eq!(Plate::held(W::Fists.grip(true)), Some(MONK));
        assert_eq!(Plate::held(W::Sword.grip(false)), Some(SWORD));
        // 0281: 한손 무기와 방패 — 탭은 무기 트리에서 열고, 금빛 점은 무기 트리와 방패 트리 둘에.
        for (w, p) in [
            (W::Sword, SWORD),
            (W::Hammer, HAMMER),
            (W::Scythe, SCYTHE),
            (W::Wand, WAND),
        ] {
            assert_eq!(Plate::held(w.grip(true)), Some(p), "{w:?}");
            assert_eq!(Plate::held(w.grip(false)), Some(p), "{w:?}");
            let lit: Vec<Plate> = PLATES
                .into_iter()
                .filter(|q| q.holds(w.grip(true)))
                .collect();
            assert_eq!(lit, [p, Plate::Shield], "{w:?} with a shield");
            let lit: Vec<Plate> = PLATES
                .into_iter()
                .filter(|q| q.holds(w.grip(false)))
                .collect();
            assert_eq!(lit, [p], "{w:?} alone");
        }
        // 0290: 맨손도 방패를 든다 — 맨손 판과 방패 판.
        let lit: Vec<Plate> = PLATES
            .into_iter()
            .filter(|q| q.holds(W::Fists.grip(true)))
            .collect();
        assert_eq!(lit, [MONK, Plate::Shield], "bare hands with a shield");
        let lit: Vec<Plate> = PLATES
            .into_iter()
            .filter(|q| q.holds(W::Fists.grip(false)))
            .collect();
        assert_eq!(lit, [MONK]);
        assert_eq!(Plate::held(W::Spear.grip(true)), Some(SPEAR), "two hands");
        assert!(
            !Plate::Shield.holds(W::Spear.grip(true)),
            "the shield rests"
        );
        // 0274 ③: 쌍단검은 두 손이 다 찬다 — 방패와 들지 않는다(방패를 메어도 단검 트리).
        assert_eq!(
            Plate::held(W::Daggers.grip(true)),
            Some(DAGGER),
            "two blades"
        );
        // 0274 ④: 대검도 두 손 — 방패를 메어도 대검 트리.
        assert_eq!(
            Plate::held(W::Greatsword.grip(true)),
            Some(GREATSWORD),
            "two hands on the hilt"
        );
        assert_eq!(Plate::held(W::Crossbow.grip(false)), Some(CROSSBOW));
        assert_eq!(Plate::held(W::Bow.grip(false)), Some(BOW));
    }

    /// 0274 ②: 한손검 판 = 전사의 결 — 왼쪽 충격(자루 치기 · 밀치기 · 결) · 오른쪽 흡수(버팀 · 재기 · 결) · 가운데는 휘돌이 · 끌어모으기.
    /// 0274 ③: 옛 짝(날카로움 · 균열)의 스킬 넷(가로지르기 · 바늘땀 · 던지기 · 제비걸음)과 균열의 결은 쌍단검 트리로 옮겼다 — 전사의
    /// 기술만 남는다. 궁극기는 몰아치기 그대로.
    #[test]
    fn the_sword_plate_is_shock_and_drain_and_only_fighter_arts() {
        assert_eq!(SWORD.pair(), Some([Kind::Shock, Kind::Drain]));
        assert_eq!(SWORD.great(), Some(Ult::Flurry));
        let at = |col: Col, row: u8| -> Vec<Entry> {
            SWORD
                .seats()
                .into_iter()
                .filter(|s| s.col == col && s.row == row)
                .map(|s| s.entry)
                .collect()
        };
        let sk = |ids: &[Id]| ids.iter().map(|&i| Entry::Skill(i)).collect::<Vec<_>>();
        assert_eq!(at(Col::Left, 0), sk(&[Id::Pommel]));
        assert_eq!(at(Col::Left, 1), sk(&[Id::Shove]));
        assert_eq!(at(Col::Right, 0), sk(&[Id::Brace]));
        assert_eq!(at(Col::Right, 1), sk(&[Id::Rally]));
        assert_eq!(at(Col::Mid, 0), sk(&[Id::Whirl, Id::Gather]));
        // 0274 ④: 비어 있던 가운데 둘째 줄에 되울림(전사의 받아치기 — 방패 없이 받아치면 둘레가 울린다, 있는 스킬의 `hands`).
        assert_eq!(at(Col::Mid, 1), sk(&[Id::Echo]));
        assert_eq!(at(Col::Left, 2), [Entry::Vein(Vein::Shock)]);
        assert_eq!(at(Col::Mid, 2), [Entry::Ult(Ult::Flurry)]);
        assert_eq!(at(Col::Right, 2), [Entry::Vein(Vein::Drain)]);
        for id in [Id::Cut, Id::Stitch, Id::Throw, Id::Swallow] {
            assert!(!SWORD.has(Entry::Skill(id)), "{id:?} left for the daggers");
        }
        assert!(!SWORD.has(Entry::Vein(Vein::Rift)));
        assert_eq!(SWORD.seats().len(), 10);
        // 새 셋은 한손검만의 것(방패 없이 — 방패를 들면 방패 트리).
        for id in [Id::Pommel, Id::Shove, Id::Rally] {
            assert!(
                !SHIELD_PLATE_HAS(id) && SWORD.has(Entry::Skill(id)),
                "{id:?}"
            );
        }
    }

    /// 0274 ③: 쌍단검 판 = 도적의 결 — 왼쪽 날카로움(바늘땀 · 제비걸음 · 결), 오른쪽 균열(가로지르기 · 던지기 · 결), 가운데 관통
    /// (끌어모으기 / 빠지며 베기(새) / 궁극기 그림자 습격). 한손검 트리에서 옮긴 넷이 모두 여기 서고, 버팀(발을 박는 기술)은 서지 않는다.
    #[test]
    fn the_dagger_plate_seats_sharp_pierce_and_rift() {
        assert_eq!(DAGGER.pair(), Some([Kind::Sharp, Kind::Rift]));
        assert_eq!(DAGGER.great(), Some(Ult::Ambush));
        let at = |col: Col, row: u8| -> Vec<Entry> {
            DAGGER
                .seats()
                .into_iter()
                .filter(|s| s.col == col && s.row == row)
                .map(|s| s.entry)
                .collect()
        };
        let sk = |ids: &[Id]| ids.iter().map(|&i| Entry::Skill(i)).collect::<Vec<_>>();
        assert_eq!(at(Col::Left, 0), sk(&[Id::Stitch]));
        assert_eq!(at(Col::Left, 1), sk(&[Id::Swallow]));
        assert_eq!(at(Col::Left, 2), [Entry::Vein(Vein::Sharp)]);
        assert_eq!(at(Col::Mid, 0), sk(&[Id::Gather]));
        assert_eq!(at(Col::Mid, 1), sk(&[Id::Slip]));
        assert_eq!(at(Col::Mid, 2), [Entry::Ult(Ult::Ambush)]);
        assert_eq!(at(Col::Right, 0), sk(&[Id::Cut]));
        assert_eq!(at(Col::Right, 1), sk(&[Id::Throw]));
        assert_eq!(at(Col::Right, 2), [Entry::Vein(Vein::Rift)]);
        assert_eq!(DAGGER.seats().len(), 9);
        assert!(!DAGGER.has(Entry::Skill(Id::Brace)), "rogues don't brace");
        for p in PLATES {
            assert_eq!(p.has(Entry::Skill(Id::Slip)), p == DAGGER, "{p:?}");
        }
    }

    /// 0274 ④: 대검 판 = 광전사의 결 — 왼쪽 균열(가로지르기 / 땅 가르기(새) / 결), 오른쪽 잔불(불씨 휩쓸기(새) / 결), 가운데 참격
    /// (휘돌이 · 끌어모으기 · 버팀 / 궁극기 칼바람(새)). 9노드 — 첫 줄 스킬은 다섯.
    #[test]
    fn the_greatsword_plate_seats_rift_slash_and_ember() {
        assert_eq!(GREATSWORD.pair(), Some([Kind::Rift, Kind::Ember]));
        assert_eq!(GREATSWORD.great(), Some(Ult::Tempest));
        let at = |col: Col, row: u8| -> Vec<Entry> {
            GREATSWORD
                .seats()
                .into_iter()
                .filter(|s| s.col == col && s.row == row)
                .map(|s| s.entry)
                .collect()
        };
        let sk = |ids: &[Id]| ids.iter().map(|&i| Entry::Skill(i)).collect::<Vec<_>>();
        assert_eq!(at(Col::Left, 0), sk(&[Id::Cut]));
        assert_eq!(at(Col::Left, 1), sk(&[Id::Sunder]));
        assert_eq!(at(Col::Left, 2), [Entry::Vein(Vein::Rift)]);
        assert_eq!(at(Col::Mid, 0), sk(&[Id::Whirl, Id::Gather, Id::Brace]));
        assert_eq!(at(Col::Mid, 1), sk(&[]));
        assert_eq!(at(Col::Mid, 2), [Entry::Ult(Ult::Tempest)]);
        assert_eq!(at(Col::Right, 0), sk(&[Id::Sear]));
        // 0280: 비어 있던 오른쪽(잔불) 둘째 줄에 불씨 내리꽂기. 가운데 둘째 줄은 비워 둔다(첫 줄 가운데에 셋이 있다).
        assert_eq!(at(Col::Right, 1), sk(&[Id::Plunge]));
        assert_eq!(at(Col::Right, 2), [Entry::Vein(Vein::Ember)]);
        assert_eq!(GREATSWORD.seats().len(), 10);
        for p in PLATES {
            for id in [Id::Sunder, Id::Sear, Id::Plunge] {
                assert_eq!(p.has(Entry::Skill(id)), p == GREATSWORD, "{p:?} {id:?}");
            }
        }
        let s = crate::i18n::s();
        assert_eq!(
            GREATSWORD.attribute().map(|a| a(s)),
            SWORD.attribute().map(|a| a(s)),
            "both blades cut"
        );
    }

    /// 0274 ⑤: 낫 판 = 드루이드의 결 — 왼쪽 뿌리(걸어 당기기(새) / 뿌리 솟기 / 결), 가운데 참격(끌어모으기 / 궁극기 깨어나는 숲(새)),
    /// 오른쪽 흡수(버팀 / 생기 거두기(새) / 결). 8노드 — 첫 줄 스킬 셋. 휘돌이는 한손 묶음이지만 낫 판에 서지 않는다(뿌리 덫은 활만의
    /// 것으로 남긴다 — 원거리 종류마다 제 것만의 스킬, `every_grip_has_skills_to_choose…`).
    #[test]
    fn the_scythe_plate_seats_root_slash_and_drain() {
        assert_eq!(SCYTHE.pair(), Some([Kind::Root, Kind::Drain]));
        assert_eq!(SCYTHE.great(), Some(Ult::Grove));
        let at = |col: Col, row: u8| -> Vec<Entry> {
            SCYTHE
                .seats()
                .into_iter()
                .filter(|s| s.col == col && s.row == row)
                .map(|s| s.entry)
                .collect()
        };
        let sk = |ids: &[Id]| ids.iter().map(|&i| Entry::Skill(i)).collect::<Vec<_>>();
        assert_eq!(at(Col::Left, 0), sk(&[Id::Reap]));
        assert_eq!(at(Col::Left, 1), sk(&[Id::Roots]));
        assert_eq!(at(Col::Left, 2), [Entry::Vein(Vein::Root)]);
        assert_eq!(at(Col::Mid, 0), sk(&[Id::Gather]));
        // 0280: 비어 있던 가운데(참격) 둘째 줄에 돌아오는 낫.
        assert_eq!(at(Col::Mid, 1), sk(&[Id::Boomerang]));
        assert_eq!(at(Col::Mid, 2), [Entry::Ult(Ult::Grove)]);
        assert_eq!(at(Col::Right, 0), sk(&[Id::Brace]));
        assert_eq!(at(Col::Right, 1), sk(&[Id::Harvest]));
        assert_eq!(at(Col::Right, 2), [Entry::Vein(Vein::Drain)]);
        assert_eq!(SCYTHE.seats().len(), 9);
        assert!(
            !SCYTHE.has(Entry::Skill(Id::Whirl)),
            "the druid does not spin"
        );
        for p in PLATES {
            for id in [Id::Reap, Id::Harvest, Id::Boomerang] {
                assert_eq!(p.has(Entry::Skill(id)), p == SCYTHE, "{p:?} {id:?}");
            }
        }
        let s = crate::i18n::s();
        assert_eq!(
            SCYTHE.attribute().map(|a| a(s)),
            SWORD.attribute().map(|a| a(s)),
            "a curved blade still cuts"
        );
    }

    /// 0274 ⑥: 완드 판 = 흑마법사의 결 — 왼쪽 균열(저주 새기기(새) / 시드는 그늘(새) / 결), 가운데 마법(끌어모으기 / 궁극기 치른 값(새)),
    /// 오른쪽 울림(종 치기 / 되울림 / 결). 8노드 — 첫 줄 스킬 셋. 버팀은 양손 묶음이지만 완드 판에 서지 않는다(흑마법사는 버티지 않는다).
    /// 종 치기 · 되울림은 방패 · 망치 · 한손검 · 지팡이 · 원거리 판에도 그대로 선다(빼앗지 않는다).
    #[test]
    fn the_wand_plate_seats_rift_magic_and_knell() {
        assert_eq!(WAND.pair(), Some([Kind::Rift, Kind::Knell]));
        assert_eq!(WAND.great(), Some(Ult::Price));
        let at = |col: Col, row: u8| -> Vec<Entry> {
            WAND.seats()
                .into_iter()
                .filter(|s| s.col == col && s.row == row)
                .map(|s| s.entry)
                .collect()
        };
        let sk = |ids: &[Id]| ids.iter().map(|&i| Entry::Skill(i)).collect::<Vec<_>>();
        assert_eq!(at(Col::Left, 0), sk(&[Id::Hex]));
        assert_eq!(at(Col::Left, 1), sk(&[Id::Blight]));
        assert_eq!(at(Col::Left, 2), [Entry::Vein(Vein::Rift)]);
        assert_eq!(at(Col::Mid, 0), sk(&[Id::Gather]));
        // 0280: 비어 있던 가운데(마법) 둘째 줄에 끊는 말.
        assert_eq!(at(Col::Mid, 1), sk(&[Id::Word]));
        assert_eq!(at(Col::Mid, 2), [Entry::Ult(Ult::Price)]);
        assert_eq!(at(Col::Right, 0), sk(&[Id::Toll]));
        assert_eq!(at(Col::Right, 1), sk(&[Id::Echo]));
        assert_eq!(at(Col::Right, 2), [Entry::Vein(Vein::Knell)]);
        assert_eq!(WAND.seats().len(), 9);
        assert!(
            !WAND.has(Entry::Skill(Id::Brace)),
            "the warlock does not brace"
        );
        for p in PLATES {
            for id in [Id::Hex, Id::Blight, Id::Word] {
                assert_eq!(p.has(Entry::Skill(id)), p == WAND, "{p:?} {id:?}");
            }
        }
        // 빼앗지 않는다: 종 치기는 방패 · 망치에, 되울림은 방패 · 한손검 · 지팡이 · 원거리에 그대로.
        assert!(Plate::Shield.has(Entry::Skill(Id::Toll)) && HAMMER.has(Entry::Skill(Id::Toll)));
        for p in [Plate::Shield, SWORD, STAFF, CROSSBOW, BOW] {
            assert!(p.has(Entry::Skill(Id::Echo)), "{p:?}");
        }
        let s = crate::i18n::s();
        assert_eq!(
            WAND.attribute().map(|a| a(s)),
            STAFF.attribute().map(|a| a(s)),
            "a curse is still magic"
        );
        // 0281: 한손 — 방패를 들어도 완드 판이 먼저(방패 판과 함께).
        assert_eq!(Plate::held(crate::weapons::Id::Wand.grip(true)), Some(WAND));
    }

    #[allow(non_snake_case)]
    fn SHIELD_PLATE_HAS(id: Id) -> bool {
        Plate::Shield.has(Entry::Skill(id))
    }

    /// 0272: 원거리 판을 쇠뇌와 활로 갈랐다 — 종류마다 제 타입 짝과 큰 기술 하나, 타입 갈래마다 첫 줄과 둘째 줄의 스킬.
    #[test]
    fn the_crossbow_and_the_bow_have_their_own_plates() {
        assert_eq!(CROSSBOW.pair(), Some([Kind::Ember, Kind::Shock]));
        assert_eq!(BOW.pair(), Some([Kind::Root, Kind::Frost]));
        assert_eq!(CROSSBOW.great(), Some(Ult::Line));
        assert_eq!(BOW.great(), Some(Ult::Rain));
        let at = |p: Plate, col: Col, row: u8| -> Vec<Entry> {
            p.seats()
                .into_iter()
                .filter(|s| s.col == col && s.row == row)
                .map(|s| s.entry)
                .collect()
        };
        let sk = |ids: &[Id]| ids.iter().map(|&i| Entry::Skill(i)).collect::<Vec<_>>();
        assert_eq!(at(CROSSBOW, Col::Left, 0), sk(&[Id::Flare]));
        assert_eq!(at(CROSSBOW, Col::Left, 1), sk(&[Id::Embers]));
        assert_eq!(at(CROSSBOW, Col::Mid, 0), sk(&[Id::Gather]));
        assert_eq!(at(CROSSBOW, Col::Mid, 1), sk(&[Id::Echo]));
        assert_eq!(at(CROSSBOW, Col::Right, 0), sk(&[Id::Fuse]));
        assert_eq!(at(CROSSBOW, Col::Right, 1), sk(&[Id::Mine]));
        assert_eq!(at(CROSSBOW, Col::Left, 2), [Entry::Vein(Vein::Ember)]);
        assert_eq!(at(CROSSBOW, Col::Mid, 2), [Entry::Ult(Ult::Line)]);
        assert_eq!(at(CROSSBOW, Col::Right, 2), [Entry::Vein(Vein::Shock)]);
        assert_eq!(at(BOW, Col::Left, 0), sk(&[Id::Snare]));
        assert_eq!(at(BOW, Col::Left, 1), sk(&[Id::Roots]));
        assert_eq!(at(BOW, Col::Mid, 0), []);
        assert_eq!(at(BOW, Col::Mid, 1), sk(&[Id::Echo]));
        assert_eq!(at(BOW, Col::Right, 0), sk(&[Id::Gather]));
        assert_eq!(at(BOW, Col::Right, 1), sk(&[Id::Snow]));
        assert_eq!(at(BOW, Col::Left, 2), [Entry::Vein(Vein::Root)]);
        assert_eq!(at(BOW, Col::Mid, 2), [Entry::Ult(Ult::Rain)]);
        assert_eq!(at(BOW, Col::Right, 2), [Entry::Vein(Vein::Frost)]);
        // 판마다의 칸 수(스킬 · 결 · 큰 기술 — `tools/test/hearth.js`가 같은 수를 센다).
        let n = |p: Plate| p.seats().len();
        assert_eq!(
            [
                n(SWORD),
                n(HAMMER),
                n(STAFF),
                n(CROSSBOW),
                n(BOW),
                n(Plate::Shield),
                n(SPEAR),
                n(DAGGER),
                n(GREATSWORD),
                n(SCYTHE),
                n(WAND)
            ],
            // 0274 ④: 한손검 9 → 10(가운데 둘째 줄의 되울림), 대검 9. 0274 ⑤: 낫 8. 0274 ⑥: 완드 8.
            // 0280: 빈 노드 넷 — 창 10 → 11, 대검 9 → 10, 낫 8 → 9, 완드 8 → 9.
            [10, 11, 10, 9, 8, 10, 11, 9, 10, 9, 9]
        );
        // 옛 원거리 판에 섰던 스킬은 모두 두 판 가운데 하나에는 선다(0270 C5 — 돌려줄 것이 없다).
        for id in [
            Id::Gather,
            Id::Echo,
            Id::Embers,
            Id::Roots,
            Id::Snow,
            Id::Snare,
        ] {
            let e = Entry::Skill(id);
            assert!(CROSSBOW.has(e) || BOW.has(e), "{id:?}");
        }
    }

    /// 0272 2단계: 창 판 — 왼쪽 뿌리(못 박기 · 뿌리 솟기 · 뿌리의 속성 패시브), 가운데 관통(꿰뚫기 · 끌어모으기 · 버팀 /
    /// 장대 휩쓸기 / 궁극기 질풍 찌르기), 오른쪽 날카로움(바늘땀 · 날카로움의 속성 패시브). 새 스킬 셋은 창에만 선다.
    #[test]
    fn the_spear_plate_seats_root_pierce_and_sharp() {
        assert_eq!(SPEAR.pair(), Some([Kind::Root, Kind::Sharp]));
        assert_eq!(SPEAR.great(), Some(Ult::Gale));
        let at = |col: Col, row: u8| -> Vec<Entry> {
            SPEAR
                .seats()
                .into_iter()
                .filter(|s| s.col == col && s.row == row)
                .map(|s| s.entry)
                .collect()
        };
        let sk = |ids: &[Id]| ids.iter().map(|&i| Entry::Skill(i)).collect::<Vec<_>>();
        assert_eq!(at(Col::Left, 0), sk(&[Id::Pin]));
        assert_eq!(at(Col::Left, 1), sk(&[Id::Roots]));
        assert_eq!(at(Col::Left, 2), [Entry::Vein(Vein::Root)]);
        assert_eq!(at(Col::Mid, 0), sk(&[Id::Gather, Id::Brace, Id::Skewer]));
        assert_eq!(at(Col::Mid, 1), sk(&[Id::Pole]));
        assert_eq!(at(Col::Mid, 2), [Entry::Ult(Ult::Gale)]);
        assert_eq!(at(Col::Right, 0), sk(&[Id::Stitch]));
        // 0280: 비어 있던 오른쪽(날카로움) 둘째 줄에 찌르고 물러서기.
        assert_eq!(at(Col::Right, 1), sk(&[Id::Withdraw]));
        assert_eq!(at(Col::Right, 2), [Entry::Vein(Vein::Sharp)]);
        assert_eq!(SPEAR.seats().len(), 11);
        for p in PLATES {
            for id in [Id::Skewer, Id::Pole, Id::Pin, Id::Withdraw] {
                assert_eq!(p.has(Entry::Skill(id)), p == SPEAR, "{p:?} {id:?}");
            }
        }
        // 무기 판마다 궁극기는 하나, 판끼리 겹치지 않는다.
        let greats: Vec<Ult> = PLATES.iter().filter_map(|p| p.great()).collect();
        for (i, g) in greats.iter().enumerate() {
            assert!(!greats[i + 1..].contains(g), "{g:?}");
        }
    }

    /// 새 판의 첫 스킬이 막히지 않게(0166 — 판마다): 무기 판마다 처음부터 서는 스킬이 있다.
    #[test]
    fn every_weapon_plate_has_a_skill_open_from_the_start() {
        for p in PLATES.into_iter().skip(1) {
            assert!(
                p.seats()
                    .iter()
                    .any(|s| s.row == 0 && matches!(s.entry, Entry::Skill(_))),
                "{p:?}"
            );
            assert!(p.row_open(&Board::default(), 0));
            assert!(!p.row_open(&Board::default(), 1));
        }
    }

    /// 쓸 수 있는 스킬은 모두 그 꼴의 판에 한 번씩 서고, 대표 타입의 스킬은 제 갈래에 선다.
    #[test]
    fn a_skill_stands_once_on_every_plate_it_fits_on_its_types_side() {
        for p in PLATES.into_iter().skip(1) {
            let g = p.grip().unwrap();
            let seats = p.seats();
            for id in IDS {
                let n = seats.iter().filter(|s| s.entry == Entry::Skill(id)).count();
                assert_eq!(n, usize::from(id.def().fits(g)), "{g:?} {id:?}");
            }
            let [a, b] = p.pair().unwrap();
            for s in &seats {
                if let Entry::Skill(id) = s.entry {
                    let k = id.def().kind;
                    let want = if k == a {
                        Col::Left
                    } else if k == b {
                        Col::Right
                    } else {
                        Col::Mid
                    };
                    assert_eq!(s.col, want, "{g:?} {id:?}");
                }
            }
            assert_eq!(
                seats
                    .iter()
                    .filter(|s| matches!(s.entry, Entry::Ult(_)))
                    .count(),
                1
            );
        }
    }

    /// 판에 쓴 점수가 줄을 연다 — 다른 판의 점수는 세지 않는다.
    #[test]
    fn points_spent_on_one_plate_open_its_rows_and_not_anothers() {
        let mut b = Board::default();
        let duel = DAGGER;
        let staff = STAFF;
        // 가로지르기(쌍단검만, 0274 ③) 셋.
        for _ in 0..3 {
            b.rank[Id::Cut.index()] += 1;
        }
        assert_eq!(duel.spent(&b), 3);
        assert!(duel.row_open(&b, 1));
        assert_eq!(staff.spent(&b), 0);
        assert!(!staff.row_open(&b, 1));
    }

    /// 0270 C2: 무기 판의 칸은 쓴 점수 합의 줄·판의 길을 묻지 않고 **그 판의 줄**로 산다 — 둘째 줄은 그 판에 3점, 셋째 줄은 6점.
    /// 산 단은 같은 판(`Board`)에 남는다(기록 키 그대로).
    #[test]
    fn a_weapon_plate_sells_by_its_own_rows_and_the_body_keeps_the_old_rules() {
        // 0274 ③: 가로지르기 · 던지기 · 균열의 결은 쌍단검 판에 — 그 판의 궁극기는 그림자 습격.
        let duel = DAGGER;
        let mut b = Board::default();
        let throw = Entry::Skill(Id::Throw);
        let flurry = Entry::Ult(Ult::Ambush);
        // 던지기(둘째 줄): 옛 판은 쓴 점수 합 4부터 — 결투 판은 그 판의 3부터.
        assert_eq!(offer_on(duel, &b, throw, 9), Offer::Locked(3));
        for _ in 0..3 {
            assert!(buy_on(duel, &mut b, Entry::Skill(Id::Cut), 9));
        }
        assert_eq!(
            b.offer(throw, 9),
            Offer::Locked(1),
            "the old board still waits"
        );
        assert_eq!(offer_on(duel, &b, throw, 9), Offer::Ready);
        assert!(buy_on(duel, &mut b, throw, 9));
        assert_eq!(b.rank(throw), 1);
        // 셋째 줄(결·큰 기술)은 그 판에 6.
        assert_eq!(offer_on(duel, &b, flurry, 9), Offer::Locked(2));
        assert!(!buy_on(duel, &mut b, flurry, 9));
        assert!(buy_on(duel, &mut b, Entry::Skill(Id::Stitch), 9));
        assert!(buy_on(duel, &mut b, Entry::Skill(Id::Stitch), 9));
        // 큰 기술의 첫 단은 2점 — 남은 점수 1이면 모자란다.
        assert_eq!(offer_on(duel, &b, flurry, b.spent() + 1), Offer::Short);
        let total = b.spent() + 2;
        assert!(buy_on(duel, &mut b, flurry, total));
        assert_eq!(b.rank(flurry), 1);
        // 결은 그 타입의 스킬을 배웠어야(지금 규칙 그대로): 균열의 결은 가로지르기를 안다 — 산다.
        let rift = Entry::Vein(Vein::Rift);
        assert_eq!(offer_on(duel, &b, rift, 99), Offer::Ready);
        let mut fresh = Board::default();
        fresh.rank[Id::Stitch.index()] = 5;
        fresh.raise(Entry::Skill(Id::Gather));
        assert!(duel.row_open(&fresh, 2));
        assert_eq!(
            offer_on(duel, &fresh, rift, 99),
            Offer::Cut,
            "no rift skill yet"
        );
        // 다른 판의 점수는 세지 않는다: 지팡이 판의 둘째 줄은 아직.
        let staff = STAFF;
        assert_eq!(
            offer_on(staff, &b, Entry::Skill(Id::Embers), 99),
            Offer::Locked(3)
        );
        // 공통 판(과 그 판에 서지 않은 칸)은 지금 판 그대로.
        for e in ENTRIES {
            assert_eq!(offer_on(Plate::Body, &b, e, 99), b.offer(e, 99), "{e:?}");
        }
        assert_eq!(
            offer_on(staff, &b, Entry::Skill(Id::Cut), 99),
            b.offer(Entry::Skill(Id::Cut), 99)
        );
    }

    /// 살 것이 있나(쉼터의 빛·탭 머리의 점)는 판마다 본다: 옛 판으로는 잠긴 둘째 줄 스킬도 그 판의 줄이 열렸으면 살 것이다.
    #[test]
    fn something_to_buy_is_seen_plate_by_plate() {
        let mut b = Board::default();
        assert!(!can_buy(&b, 0));
        assert!(can_buy(&b, 1), "a first skill on any plate");
        b.rank[Id::Quake.index()] = 3;
        // 땅울림(망치 판 둘째 줄)만 배운 판: 그 판의 3점 — 망치의 다른 칸·결은 살 수 있다.
        assert!(can_buy(&b, 4));
        assert!(!can_buy(&b, 3), "all spent");
        let all = Board::maxed(crate::skills::Pick::A);
        assert!(!can_buy(&all, 99));
    }

    /// 0270 C5: 판의 칸 모두가 어느 판에든 선다 — 돌려줄 것이 없다(새 칸을 표에 더하고 판에 안 앉히면 여기서 걸린다). 0274 ③:
    /// 한손검이 내려놓은 균열의 결과 날카로움 · 균열의 스킬 넷은 쌍단검 트리에 선다 — 다 산 판에서 돌려받는 것이 없다.
    #[test]
    fn every_entry_stands_on_some_plate_today() {
        use crate::progression::Vein;
        assert!(HOMELESS.is_empty());
        for e in ENTRIES {
            assert!(stands(e), "{e:?} stands on no plate");
        }
        let all = Board::maxed(crate::skills::Pick::B);
        assert_eq!(drop_unseated(all), all, "nothing is refunded");
        assert!(
            Plate::Class(Class::Dagger).has(Entry::Vein(Vein::Rift)),
            "on the dagger tree"
        );
        for id in [Id::Cut, Id::Throw, Id::Swallow, Id::Stitch] {
            assert!(
                Plate::Class(Class::Dagger).has(Entry::Skill(id)),
                "{id:?} moved to the dagger tree"
            );
        }
    }

    /// 0270 C5: 어느 판에도 서지 않는 칸만 처음으로 — 그 점수는 남은 점수로 돌아오고, 나머지 산 것은 그대로.
    /// 끼운 스킬 칸은 빈 칸이 되고(안 배운 스킬), 끼운 큰 기술은 배운 다른 것으로 옮긴다.
    #[test]
    fn entries_standing_on_no_plate_are_refunded_and_the_rest_is_kept() {
        use crate::progression::{Cell, Key, Link};
        use crate::skills::{Pick, PICK_RANK};
        let mut b = Board::default();
        for _ in 0..PICK_RANK {
            b.raise(Entry::Skill(Id::Cut));
            b.raise(Entry::Skill(Id::Whirl));
        }
        b.flip(Id::Cut);
        b.raise(Entry::Ult(Ult::Flurry));
        b.raise(Entry::Ult(Ult::Bell));
        b.raise(Entry::Cell(Cell::EvenBreath));
        b.raise(Entry::Cell(Cell::Catch));
        b.cells.flip_cell(Cell::EvenBreath);
        b.raise(Entry::Key(Key::Edge));
        b.raise(Entry::Link(Link::RiposteBeat));
        b.raise(Entry::Vein(Vein::Rift));
        b.raise(Entry::Vein(Vein::Ember));
        let before = b.spent();
        // 가짜 판: 가로지르기 · 몰아치기 · 고른 숨 · 날의 맺음 · 다리 · 균열의 결이 자리를 잃었다.
        let lost = [
            Entry::Skill(Id::Cut),
            Entry::Ult(Ult::Flurry),
            Entry::Cell(Cell::EvenBreath),
            Entry::Key(Key::Edge),
            Entry::Link(Link::RiposteBeat),
            Entry::Vein(Vein::Rift),
        ];
        let out = drop_where(b, |e| !lost.contains(&e));
        for e in lost {
            assert_eq!(out.rank(e), 0, "{e:?} refunded");
        }
        let refund: u32 = lost.iter().map(|&e| e.paid(b.rank(e))).sum();
        assert_eq!(out.spent(), before - refund);
        assert_eq!(out.pick[Id::Cut.index()], Pick::A, "its pick is gone too");
        assert_eq!(out.cells.picks, [0; 3], "and the number cell's pick");
        // 나머지는 그대로.
        for e in [
            Entry::Skill(Id::Whirl),
            Entry::Ult(Ult::Bell),
            Entry::Cell(Cell::Catch),
            Entry::Vein(Vein::Ember),
        ] {
            assert_eq!(out.rank(e), b.rank(e), "{e:?} kept");
        }
        // 끼운 것: 가로지르기의 칸은 빈 칸(안 배운 스킬), 몰아치기를 끼웠으면 배운 큰 종으로.
        let load = out.loadout([Id::Cut, Id::Whirl], Ult::Flurry);
        assert_eq!(load.slots[0].rank, 0, "an empty slot");
        assert_eq!(load.slots[1].rank, PICK_RANK);
        assert_eq!(load.great, Ult::Bell);
        // 옛 꼴(앞에서부터 연 수)로 연 칸도 닫힌다 — 같은 갈래의 다른 칸은 남는다.
        let mut old = Board::default();
        old.cells.open = [2, 0, 0];
        let shut = drop_where(old, |e| e != Entry::Cell(Cell::EvenBreath));
        assert!(!shut.cells.has(Cell::EvenBreath));
        assert_eq!(shut.cells.count(), 1);
    }

    /// 칸을 보여 줄 판: 든 무기 · 부무기의 판 먼저, 없으면 판의 차례 — 몸의 칸은 공통 판.
    #[test]
    fn an_entry_is_shown_on_the_held_plate_first() {
        let heavy = HAMMER;
        let shield = Plate::Shield;
        let whirl = Entry::Skill(Id::Whirl);
        assert_eq!(home(whirl, &[heavy]), heavy);
        assert_eq!(home(whirl, &[]), SWORD);
        assert_eq!(home(Entry::Skill(Id::Quake), &[shield]), heavy);
        assert_eq!(
            home(Entry::Cell(crate::progression::Cell::Catch), &[heavy]),
            Plate::Body
        );
        for p in PLATES {
            assert_eq!(PLATES[p.index()], p);
        }
    }

    /// 0281: 방패를 들면 무기 트리와 방패 트리를 함께 쓰고 완드가 한손이 되었어도, **트리마다 선 노드는 그 전과 같다** — 판마다의
    /// 칸(노드 · 줄 · 열)을 고정 파일 `plate_fixture.txt`와 견준다(바뀐 것은 쥔 꼴이 무엇을 쓰나뿐, 트리가 아니다).
    /// 일부러 트리를 바꿨으면 `PLATE_FIXTURE_WRITE=1 cargo test every_tree_holds_the_same_nodes`.
    #[test]
    fn every_tree_holds_the_same_nodes_as_its_fixture() {
        const FILE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/plate_fixture.txt");
        let mut text = String::new();
        for p in PLATES {
            text += &format!("{p:?}\n");
            for s in p.seats() {
                text += &format!("  {:?} row {} {:?}\n", s.entry, s.row, s.col);
            }
        }
        if std::env::var("PLATE_FIXTURE_WRITE").is_ok() {
            std::fs::write(FILE, &text).expect("write plate_fixture.txt");
            return;
        }
        let was = std::fs::read_to_string(FILE).expect("plate_fixture.txt");
        assert_eq!(text, was, "a tree gained or lost a node");
    }
}
