//! 무기 조합의 별명(0290 — 사장 "무기의 조합에 따라 멀티클래스 명칭이 별명처럼 붙는거야" · "클래스 명칭에 따라 특성이 잘 드러나야
//! 함"): 주무기와 보조무기 칸(무기 · 방패 · 빈 칸)에서 이름 하나. 순서와 상관없다 — 바꿔 들어도 이름이 바뀌지 않는다.
//!
//! - 무기 하나만(보조무기 칸이 빔) · 같은 무기 둘 = 그 종류의 기본 이름(종류 표의 `title` — 맨손 = 몽크 · 단검 = 도적 …).
//! - 무기 + 방패(방패를 드는 종류만) = 종류 표의 `shield_title`(한손검 = 기사 · 망치 = 성기사 · 낫 = 숲지기 · 완드 = 주술 기사 · 맨손 = 방패 수도승).
//! - 서로 다른 무기 둘 = 두 계열의 만남(`PAIRS` — 열 줄). 유명한 조합은 그 위에 덮어쓴다(`NAMED` — 지금은 없다).
//!
//! 순수한 셈이다(시험) — 별명은 이름일 뿐, 조합마다의 효과는 없다(0290 — 다음 걸음).
use crate::i18n::{tr, Tr};
use crate::weapons::{Class, Id};

/// 계열(0290 — 별명을 짓는 묶음, 화면에는 이름으로 드러나지 않는다): 무인(한손검 · 망치 · 창 · 대검) · 그림자(단검 · 맨손) ·
/// 사수(활 · 쇠뇌) · 술사(지팡이 · 완드 · 낫). 종류마다 하나(종류 표의 `family`). 차례는 `PAIRS`의 짝을 고르는 데만 쓴다.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Family {
    /// 무인.
    Fighter,
    /// 그림자.
    Shadow,
    /// 사수.
    Archer,
    /// 술사.
    Caster,
}

/// 보조무기 칸에 든 것(0224 — 무기 또는 방패, 또는 빈 칸).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Off {
    Empty,
    Weapon(Id),
    Shield,
}

/// 별명 하나.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Title {
    /// 그 종류만(보조무기 칸이 비었거나 같은 무기 둘).
    Base(Class),
    /// 그 종류와 방패.
    Shield(Class),
    /// 서로 다른 무기 둘 — 두 계열(작은 것이 앞).
    Pair(Family, Family),
    /// 덮어쓴 유명한 조합(`NAMED`의 자리).
    Named(usize),
}

/// 두 계열의 만남(0290 — 사장과 정한 열 줄): 작은 계열이 앞. 짝마다 한 줄(시험).
pub const PAIRS: [(Family, Family, Tr); 10] = [
    (Family::Fighter, Family::Fighter, |s| s.title_weapon_master),
    (Family::Fighter, Family::Shadow, |s| s.title_duelist),
    (Family::Fighter, Family::Archer, |s| s.title_sellsword),
    (Family::Fighter, Family::Caster, |s| s.title_spellblade),
    (Family::Shadow, Family::Shadow, |s| s.title_assassin),
    (Family::Shadow, Family::Archer, |s| s.title_scout),
    (Family::Shadow, Family::Caster, |s| s.title_trickster),
    (Family::Archer, Family::Archer, |s| s.title_marksman),
    (Family::Archer, Family::Caster, |s| s.title_arcane_archer),
    (Family::Caster, Family::Caster, |s| s.title_sage),
];

/// 유명한 조합의 이름(0290 — 계열의 만남 위에 덮어쓴다, 순서와 상관없다). 새 이름 = 한 줄 + 글(한 · 영). 지금은 없다.
pub const NAMED: [(Class, Class, Tr); 0] = [];

/// 주무기 `main`과 보조무기 칸 `off`의 별명. 방패를 들지 못하는 종류와 방패는 `None`(장비 규칙이 그 조합을 막는다).
pub fn title(main: Id, off: Off) -> Option<Title> {
    let a = main.class()?;
    match off {
        Off::Empty => Some(Title::Base(a)),
        Off::Shield => main.takes_shield().then_some(Title::Shield(a)),
        Off::Weapon(w) => {
            let b = w.class()?;
            if a == b {
                return Some(Title::Base(a));
            }
            if let Some(i) = NAMED
                .iter()
                .position(|&(x, y, _)| (x, y) == (a, b) || (x, y) == (b, a))
            {
                return Some(Title::Named(i));
            }
            let (fa, fb) = (a.def().family, b.def().family);
            Some(Title::Pair(fa.min(fb), fa.max(fb)))
        }
    }
}

/// 보조무기 칸(기록의 두 칸 — 0224: 무기가 있으면 방패는 없다).
pub fn off_of(sub: Option<Id>, shield: bool) -> Off {
    match (sub, shield) {
        (Some(w), _) => Off::Weapon(w),
        (None, true) => Off::Shield,
        (None, false) => Off::Empty,
    }
}

/// 특성 글의 이름(0273 "이름: 풀이"의 앞) — "손버릇: 쓰러뜨린 적이 …" → "손버릇".
fn lead(t: &str) -> &str {
    t.split_once(": ").map_or(t, |(a, _)| a)
}

/// 그 조합이 실제로 얻는 것 한 줄(0290 — 사장 "클래스 명칭에 따라 특성이 잘 드러나야 함"): 주무기의 주특성 · 보조무기 칸의 것
/// (무기 = 그 보조특성과 교체 공격 / 방패 = 막기 · 들이받기 · 방패 던지기 / 빈 칸 = 보조무기 미장착 시의 결). 조합마다의 효과는 없다
/// — 있는 것을 이름으로 모아 읽힐 뿐이다.
pub fn gets(main: Id, off: Off) -> String {
    let s = crate::i18n::s();
    let Some(a) = main.class() else {
        return String::new();
    };
    let d = a.def();
    let mut parts = vec![crate::i18n::fill(
        s.combo_main,
        &[tr(d.name), lead(tr(d.main_trait))],
    )];
    match off {
        Off::Empty => parts.push(crate::i18n::fill(s.combo_bare, &[tr(d.bare_name)])),
        Off::Shield => parts.push(
            if main.throws_shield() {
                s.combo_shield
            } else {
                s.combo_shield_keep
            }
            .to_string(),
        ),
        Off::Weapon(w) => {
            if let Some(b) = w.class() {
                let e = b.def();
                parts.push(crate::i18n::fill(
                    s.combo_sub,
                    &[tr(e.name), lead(tr(e.sub_trait))],
                ));
            }
            if w.entry().is_some() {
                parts.push(s.combo_swap.to_string());
            }
        }
    }
    parts.join(" · ")
}

impl Title {
    /// 화면의 이름(지금 언어).
    pub fn name(self) -> &'static str {
        match self {
            Title::Base(c) => tr(c.def().title),
            Title::Shield(c) => c.def().shield_title.map_or("", tr),
            Title::Pair(a, b) => PAIRS
                .iter()
                .find(|&&(x, y, _)| (x, y) == (a, b))
                .map_or("", |&(_, _, n)| tr(n)),
            Title::Named(i) => NAMED.get(i).map_or("", |&(_, _, n)| tr(n)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{set_lang, Lang};
    use crate::weapons::{CLASSES, IDS};

    fn offs() -> Vec<Off> {
        [Off::Empty, Off::Shield]
            .into_iter()
            .chain(IDS.into_iter().map(Off::Weapon))
            .collect()
    }

    /// 0290: 열한 무기 × (빈 칸 · 방패 · 열한 무기)가 저마다 이름 하나 — 방패는 방패를 드는 종류만, 바꿔 들어도(주 ↔ 보조) 같은 이름,
    /// 같은 무기 둘은 그 무기만 든 이름, 서로 다른 무기 둘은 두 계열의 이름. 한 · 영 모두 빈 이름이 없다.
    #[test]
    fn every_loadout_has_one_name_whatever_the_order() {
        for lang in [Lang::Ko, Lang::En] {
            set_lang(lang);
            for main in IDS {
                for off in offs() {
                    let t = title(main, off);
                    match off {
                        Off::Shield => assert_eq!(t.is_some(), main.takes_shield(), "{main:?}"),
                        Off::Empty | Off::Weapon(_) => assert!(t.is_some(), "{main:?} {off:?}"),
                    }
                    let Some(t) = t else { continue };
                    assert!(!t.name().is_empty(), "{main:?} {off:?}");
                    if let Off::Weapon(w) = off {
                        assert_eq!(title(w, Off::Weapon(main)), Some(t), "{main:?} ↔ {w:?}");
                        if w == main {
                            assert_eq!(Some(t), title(main, Off::Empty), "{main:?} twice");
                        } else {
                            assert!(matches!(t, Title::Pair(..)), "{main:?} + {w:?}");
                        }
                    }
                }
            }
        }
        set_lang(Lang::Ko);
    }

    /// 0290: 이름은 종류마다 다르고(기본 열하나 · 방패 다섯), 계열의 짝은 열 줄이 저마다 다른 이름 — 모든 이름이 서로 다르다.
    /// 방패 이름은 방패를 드는 종류에만 있다. 계열은 사장과 정한 묶음 그대로.
    #[test]
    fn the_names_are_distinct_and_the_families_are_as_agreed() {
        use Family::*;
        let fam = |c: Class| c.def().family;
        assert_eq!(
            [Class::Sword, Class::Hammer, Class::Spear, Class::Greatsword].map(fam),
            [Fighter; 4]
        );
        assert_eq!([Class::Dagger, Class::Monk].map(fam), [Shadow; 2]);
        assert_eq!([Class::Bow, Class::Crossbow].map(fam), [Archer; 2]);
        assert_eq!(
            [Class::Staff, Class::Wand, Class::Scythe].map(fam),
            [Caster; 3]
        );
        for lang in [Lang::Ko, Lang::En] {
            set_lang(lang);
            let mut names: Vec<&str> = Vec::new();
            for c in CLASSES.iter() {
                assert_eq!(c.shield_title.is_some(), c.takes_shield(), "{:?}", c.class);
                names.push(tr(c.title));
                names.extend(c.shield_title.map(tr));
            }
            for (a, b, n) in PAIRS {
                assert!(a <= b);
                names.push(tr(n));
            }
            assert_eq!(names.len(), 11 + 5 + 10);
            for (i, n) in names.iter().enumerate() {
                assert!(!names[i + 1..].contains(n), "{n} twice");
            }
            // 짝마다 한 줄 — 넷의 계열에서 순서 없는 짝은 열.
            for a in [Fighter, Shadow, Archer, Caster] {
                for b in [Fighter, Shadow, Archer, Caster] {
                    let n = PAIRS
                        .iter()
                        .filter(|p| (p.0, p.1) == (a.min(b), a.max(b)))
                        .count();
                    assert_eq!(n, 1, "{a:?} {b:?}");
                }
            }
        }
        set_lang(Lang::Ko);
    }

    /// 0290: 이름 옆 한 줄은 그 조합이 실제로 얻는 것 — 주특성(종류와 특성의 이름) · 보조무기 칸의 것(보조특성 + 교체 공격 / 방패 /
    /// 미장착 시의 결). 특성 글은 모두 "이름: 풀이" 꼴이라 이름만 뽑힌다(한 · 영).
    #[test]
    fn the_line_beside_the_name_says_what_the_loadout_gets() {
        for lang in [Lang::Ko, Lang::En] {
            set_lang(lang);
            let s = crate::i18n::s();
            for c in CLASSES.iter() {
                for t in [c.main_trait, c.sub_trait] {
                    assert!(tr(t).contains(": "), "{:?}: {}", c.class, tr(t));
                }
            }
            let line = gets(Id::Sword, Off::Weapon(Id::Daggers));
            assert!(line.contains(&crate::i18n::fill(
                s.combo_sub,
                &[s.class_dagger, lead(s.subtrait_dagger)]
            )));
            assert!(
                line.contains(s.combo_swap)
                    && line.starts_with(&crate::i18n::fill(
                        s.combo_main,
                        &[s.class_sword, lead(s.trait_sword)]
                    ))
            );
            assert!(gets(Id::Fists, Off::Empty)
                .contains(&crate::i18n::fill(s.combo_bare, &[s.bare_monk])));
            assert!(gets(Id::Sword, Off::Shield).ends_with(s.combo_shield));
            assert!(
                gets(Id::Wand, Off::Shield).ends_with(s.combo_shield_keep),
                "the wand keeps its curse bolt"
            );
            for main in IDS {
                for off in offs() {
                    if title(main, off).is_some() {
                        let l = gets(main, off);
                        assert!(!l.contains('{') && !l.contains('—'), "{l}");
                    }
                }
            }
        }
        set_lang(Lang::Ko);
    }

    /// 0290 사장과 정한 이름 몇 — 표가 어긋나지 않게(한국어).
    #[test]
    fn some_agreed_names() {
        set_lang(Lang::Ko);
        let s = crate::i18n::s();
        let n = |m: Id, o: Off| title(m, o).unwrap().name();
        assert_eq!(n(Id::Fists, Off::Empty), s.title_monk);
        assert_eq!(n(Id::Daggers, Off::Weapon(Id::Daggers)), s.title_dagger);
        assert_eq!(n(Id::Sword, Off::Shield), s.title_knight);
        assert_eq!(n(Id::Fists, Off::Shield), s.title_shield_monk);
        assert_eq!(n(Id::Sword, Off::Weapon(Id::Daggers)), s.title_duelist);
        assert_eq!(n(Id::Fists, Off::Weapon(Id::Bow)), s.title_scout);
        assert_eq!(n(Id::Scythe, Off::Weapon(Id::Wand)), s.title_sage);
        assert_eq!(n(Id::Crossbow, Off::Weapon(Id::Bow)), s.title_marksman);
        assert!(NAMED.is_empty(), "no named combination yet");
    }
}
