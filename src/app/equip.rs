//! 큰 창의 장비 탭(0067 안 D — 디아블로 콘솔식 인형 → 0164 탭): 왼쪽 = 방랑자 인형(든 무기를 든 3D, `Renderer::draw_doll`)과
//! 칸 다섯(인형 왼쪽 위 = 무기·아래 = 덧옷 0176, 장신구 셋은 오른쪽), 오른쪽 = 고른 것의 상세(그림 · 이름 · 숫자 · 설명 · 상태 `stats::lines`).
//! 칸을 먼저 고르고(십자는 칸 자리대로 커서만, 빨리 바꾸기는 공격 버튼 — 스킬 버튼 둘은 탭을 넘긴다, 0164) 확인하면 그 칸 곁에
//! 후보의 작은 목록(`Scene::EquipPick`, 스택 위 칸 — 닫으면 그 칸으로)이 뜬다. 후보에 커서가 있으면 오른쪽이 지금 것과 견준다 —
//! 바뀌는 줄만 `값 → 값 ▲▼`(색 + 화살표 + 숫자).
use super::frame::Window;
use super::menu::Hit;
use super::tabs::{Ln, PaneHead, HEAD_H};
use super::*;
use crate::charms::{self, Id as Charm};
use crate::stats::{Change, Line, Stats};

/// 칸: 0 = 주무기, 1..=3 = 장신구 칸(목걸이·반지·팔찌 — 0224), 4 = 덧옷(0176), 5 = 보조무기(0223 → 0224: 무기 **또는** 방패 —
/// 방패 칸은 따로 없다, 사장 "방패는 보조무기로 편입하고").
pub(super) const SLOTS: usize = 3 + charms::SLOTS;
pub(super) const GARB_SLOT: usize = 1 + charms::SLOTS;
pub(super) const SUB_SLOT: usize = 2 + charms::SLOTS;

/// 인형 왼쪽 열의 칸(위에서 아래로 주무기·보조무기·덧옷 — 후보 목록이 오른쪽에 뜬다).
const LEFT: [usize; 3] = [0, SUB_SLOT, GARB_SLOT];
/// 오른쪽 열(장신구 셋)의 줄 ↔ 왼쪽 열(셋)의 줄: 같은 높이.
const LEFT_OF_CHARM: [usize; charms::SLOTS] = [0, 1, 2];
const CHARM_OF_LEFT: [usize; 3] = [1, 2, 3];

fn left_column(slot: usize) -> bool {
    LEFT.contains(&slot)
}

/// 칸 상자의 자리(480×270 기준 px, 왼쪽 칸 안): 무기 상자·장신구 상자의 한 변, 장신구 상자 사이, 칸의 가장자리에서 들인 몫.
const WEAPON_BOX: f32 = 34.0;
/// 왼쪽 열(셋)의 높이.
const LEFT_H: f32 = WEAPON_BOX * 3.0 + BOX_GAP * 2.0;
const CHARM_BOX: f32 = 34.0;
const BOX_GAP: f32 = 6.0;
const BOX_INSET: f32 = 8.0;
const BOXES_H: f32 = CHARM_BOX * 3.0 + BOX_GAP * 2.0;
/// 후보의 작은 목록: 폭(적어도 — 긴 이름이면 넓어진다), 한 번에 보이는 줄(넘치면 굴린다).
const PICK_W: f32 = 170.0;
const PICK_ROWS: usize = 6;

/// 칸 커서의 공간 이동(칸이 놓인 자리대로): 왼쪽 열 = 주무기·보조무기·덧옷, 오른쪽 열 = 장신구 셋.
/// `up`(+1 = 위)은 그 열 안에서 돌고, `right`(+1 = 오른쪽)는 높이가 가까운 쪽으로.
pub(super) fn slot_nav(cur: usize, up: i32, right: i32) -> usize {
    let mut c = cur;
    if right > 0 && left_column(c) {
        c = CHARM_OF_LEFT[LEFT.iter().position(|&s| s == c).unwrap_or(0)];
    } else if right < 0 && !left_column(c) {
        c = LEFT[LEFT_OF_CHARM[(c - 1).min(charms::SLOTS - 1)]];
    }
    if up != 0 {
        if left_column(c) {
            let i = LEFT.iter().position(|&s| s == c).unwrap_or(0) as i32;
            c = LEFT[(i - up).rem_euclid(LEFT.len() as i32) as usize];
        } else {
            let n = charms::SLOTS as i32;
            c = 1 + ((c as i32 - 1 - up).rem_euclid(n)) as usize;
        }
    }
    c
}

/// 칸의 후보.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Cand {
    Weapon(weapons::Id),
    /// 장신구 칸 비우기.
    Empty,
    Charm(Charm),
    /// 덧옷 칸 비우기(0176).
    Bare,
    Garb(crate::garb::Id),
    /// 방패(0223) — 비우기는 `Empty`.
    Shield(crate::shield::Id),
    /// 가방의 여벌(0223 V4d — 가방의 번호): 같은 바탕의 **다른 아이템**(등급·옵션이 다르다). 바탕의 여느 후보(`Weapon`·`Charm`·
    /// `Shield`)는 그 바탕의 "지금 것"(낀 자리가 가리키는 아이템 — 없으면 첫 것)이고, 여벌은 그 바로 아래 줄에 선다.
    Item(u32),
}

/// 칸의 후보 목록(표 순서): 무기 칸 = 맨손 + 무기 넷, 장신구 칸 = 빈 칸 + **가진** 장신구만.
/// 못 얻은 것은 장비 창에 보이지 않는다 — 검은 실루엣 같은 "찾을 것" 표시는 도감 몫(사장 2026-11-05, 0068).
/// 그 칸에 **지금 낀 것도** 목록에 있고("착용 중") 목록을 열면 커서가 거기서 시작한다(`pick_start`) — 사장 2026-11-07
/// "오른쪽 목록에서 장착된 장비에 커서가 가 있는 상태여야". 0070 8 가(낀 것 빼기)를 걷음. 비우기(맨손·빈 칸)는 맨 위.
pub(super) fn candidates(
    slot: usize,
    owned: &[Charm],
    arms: &[weapons::Id],
    garbs: &[crate::garb::Id],
    shields: &[crate::shield::Id],
) -> Vec<Cand> {
    if slot == GARB_SLOT {
        // 덧옷 칸 = 벗기 + 가진 덧옷(0176).
        return std::iter::once(Cand::Bare)
            .chain(garbs.iter().map(|&g| Cand::Garb(g)))
            .collect();
    }
    if slot == SUB_SLOT {
        // 보조무기 칸(0223 → 0224) = 비우기 + 가진 무기 + 가진 방패 — 주무기를 고르면 둘을 맞바꾼다
        // (`App::set_sub_weapon`), 방패를 고르면 바꿔 들 무기는 없다(막기와 바꿔 들기 가운데 하나). 맨손(0286 몽크)은 보조무기로
        // 메지 않는다(`Id::slings`). 주무기가 몽크면 칸이 잠긴다 — 이 목록 대신 `App::cands`가 비우기 하나만.
        return std::iter::once(Cand::Empty)
            .chain(
                weapons::IDS
                    .into_iter()
                    .filter(|&w| arms.contains(&w))
                    .map(Cand::Weapon),
            )
            .chain(
                crate::shield::TABLE
                    .iter()
                    .filter(|d| shields.contains(&d.id))
                    .map(|d| Cand::Shield(d.id)),
            )
            .collect();
    }
    if slot == 0 {
        // 무기 칸 = 맨손 + **가진** 무기만(0117 — 무기는 얻어서 쓴다).
        return std::iter::once(weapons::Id::Fists)
            .chain(
                weapons::IDS
                    .into_iter()
                    .filter(|&w| w != weapons::Id::Fists && arms.contains(&w)),
            )
            .map(Cand::Weapon)
            .collect();
    }
    // 장신구 칸(0224): 그 칸의 종류만(목걸이·반지·팔찌).
    let kind = charms::SLOT_KINDS[(slot - 1).min(charms::SLOTS - 1)];
    std::iter::once(Cand::Empty)
        .chain(
            charms::TABLE
                .iter()
                .filter(|d| owned.contains(&d.id) && d.id.kind() == kind)
                .map(|d| Cand::Charm(d.id)),
        )
        .collect()
}

/// 후보의 바탕(0223 V4d — 아이템이 되는 것만: 맨손·빈 칸·덧옷은 없다). 여벌은 가방에서 읽는다.
pub(super) fn base_of(c: Cand, bag: &crate::items::Bag) -> Option<crate::items::Base> {
    use crate::items::Base;
    match c {
        Cand::Weapon(w) if w != weapons::Id::Fists => Some(Base::Weapon(w)),
        Cand::Charm(id) => Some(Base::Charm(id)),
        Cand::Shield(id) => Some(Base::Shield(id)),
        Cand::Garb(id) => Some(Base::Garb(id)),
        Cand::Item(id) => bag.get(id).map(|it| it.base),
        Cand::Weapon(_) | Cand::Empty | Cand::Bare => None,
    }
}

/// 후보가 가리키는 아이템: 여벌이면 그것, 바탕의 후보면 그 바탕의 "지금 것"(낀 자리가 가리키는 것 — 없으면 가방의 첫 것).
/// 칸 `slot`이 낀 것이 먼저다(0290 같은 무기 둘 — 검 둘을 들면 주무기 칸의 "검" 줄은 주무기의 검, 보조무기 칸의 "검" 줄은 보조무기의 검).
pub(super) fn item_at(
    c: Cand,
    bag: &crate::items::Bag,
    slot: usize,
) -> Option<(u32, crate::items::Item)> {
    if let Cand::Item(id) = c {
        return bag.get(id).map(|it| (id, *it));
    }
    let base = base_of(c, bag)?;
    let g = &bag.gear;
    let (first, second) = if slot == SUB_SLOT {
        (g.sub, g.main)
    } else {
        (g.main, g.sub)
    };
    [
        first,
        second,
        g.shield,
        g.charms[0],
        g.charms[1],
        g.charms[2],
        g.garb,
    ]
    .into_iter()
    .flatten()
    .find(|id| bag.get(*id).is_some_and(|it| it.base == base))
    .or_else(|| bag.of(base).next().map(|(i, _)| i))
    .and_then(|id| bag.get(id).map(|it| (id, *it)))
}

/// 후보 목록에 가방의 여벌을 끼워 넣는다(0223 V4d): 바탕의 줄 바로 아래에 같은 바탕의 **다른** 아이템들(가방의 차례).
/// 다른 무기 칸에 든 같은 바탕의 아이템도 여벌 줄로 선다(0290 — 고르면 두 칸이 맞바뀐다, 표지는 그 칸의 이름).
pub(super) fn with_spares(list: Vec<Cand>, bag: &crate::items::Bag, slot: usize) -> Vec<Cand> {
    let mut out = Vec::with_capacity(list.len());
    for c in list {
        out.push(c);
        let (Some(base), now) = (base_of(c, bag), item_at(c, bag, slot).map(|(i, _)| i)) else {
            continue;
        };
        out.extend(
            bag.of(base)
                .filter(|(id, _)| Some(*id) != now)
                .map(|(id, _)| Cand::Item(id)),
        );
    }
    out
}

/// 바꿀 것이 있나(목록에 지금 것 말고도 있나) — 없으면 목록을 열지 않는다(설명 칸이 얻는 곳을 말한다).
pub(super) fn has_choice(list: &[Cand], now: Cand) -> bool {
    list.iter().any(|&c| c != now)
}

/// 무언가를 낀 후보인가(빈 칸·맨손은 아니다 — "착용 중" 표시를 붙이지 않는다).
pub(super) fn wears_something(c: Cand) -> bool {
    !matches!(
        c,
        Cand::Empty | Cand::Bare | Cand::Weapon(weapons::Id::Fists)
    )
}

/// 칸 `slot`에서 무언가를 낀 후보인가(0290): 보조무기 칸의 맨손은 낀 것이다 — 바꿔 들어 맨손으로 싸우는 칸이라 빈 칸과 다르다.
pub(super) fn wears_in(slot: usize, c: Cand) -> bool {
    wears_something(c) || (slot == SUB_SLOT && c == Cand::Weapon(weapons::Id::Fists))
}

/// 무기 칸 둘(주 · 보조)의 맞은편.
fn other_slot(slot: usize) -> usize {
    if slot == SUB_SLOT {
        0
    } else {
        SUB_SLOT
    }
}

/// 무기 칸 `slot`에 든 무기와 그 아이템(가방 번호 — 맨손은 아이템이 없다). `main` = 앱이 든 무기(기록의 칸은 옛 기록이면 비었다).
fn weapon_in(
    p: &crate::save::Progress,
    main: weapons::Id,
    slot: usize,
) -> (Option<weapons::Id>, Option<u32>) {
    if slot == SUB_SLOT {
        (p.sub, p.bag.gear.sub)
    } else {
        (Some(main), p.bag.gear.main)
    }
}

/// 무기 칸 `slot`에 무기 `w`(아이템 `item`)를 두면 두 칸이 맞바뀌나(0223 → 0290, 순수 — 시험): 고른 것이 **맞은편 칸에 든 바로 그것**이면
/// (아이템이 같다 — 아이템이 없는 맨손은 맞은편에 들고 이 칸에는 없을 때). 아니면 이 칸에만 든다 — 같은 바탕의 다른 아이템이면
/// 같은 무기 둘(0290 사장 "주무기 보조무기 둘다 단검으로 할수 있는거지" — 모든 무기, 예외 없이).
pub(super) fn swaps(
    p: &crate::save::Progress,
    main: weapons::Id,
    slot: usize,
    w: weapons::Id,
    item: Option<u32>,
) -> bool {
    let (there, there_item) = weapon_in(p, main, other_slot(slot));
    if there != Some(w) {
        return false;
    }
    match item {
        Some(i) => there_item.is_none_or(|t| t == i),
        None => weapon_in(p, main, slot).0 != Some(w),
    }
}

/// 무기 칸 `slot`에 무기 `w`(아이템 `item`)를 둔다(0223 → 0290, 순수 — 장비 탭 · 빨리 바꾸기 · 견줌이 같이 쓴다). 맞은편 칸에 든
/// 그것이면 두 칸이 맞바뀌고(빈 칸에서 고르면 맞은편은 주무기 = 맨손 · 보조무기 = 빈 칸), 아니면 이 칸에만 든다(맞은편은 그대로 —
/// 같은 바탕의 다른 아이템이면 같은 무기 둘). 보조무기 칸에 무기를 두면 방패는 내린다(칸은 하나 — 0224).
/// 돌려주는 값 = (새 주무기, 맞바뀌었나 — 앱이 스킬 칸도 따라 바꾼다 `App::swap_kits`).
pub(super) fn put_weapon(
    p: &mut crate::save::Progress,
    main: weapons::Id,
    slot: usize,
    w: weapons::Id,
    item: Option<u32>,
) -> (weapons::Id, bool) {
    let swapped = swaps(p, main, slot, w, item);
    let new_main = if swapped {
        let (m, sub) = if slot == SUB_SLOT {
            (p.sub.unwrap_or(weapons::Id::Fists), Some(w))
        } else {
            // 주무기 칸의 맨손은 "아무것도 안 든 손"이라 보조무기로 남기지 않는다(빈 칸 — 0223).
            (w, Some(main).filter(|m| *m != weapons::Id::Fists))
        };
        p.sub = sub;
        p.bag.swap_weapons();
        m
    } else if slot == SUB_SLOT {
        p.sub = Some(w);
        p.bag.gear.sub = item;
        main
    } else {
        p.bag.gear.main = item;
        w
    };
    if p.sub.is_some() {
        p.shield = None;
    }
    p.weapon = Some(new_main);
    // 양손 주무기를 쥐면 든 방패는 가방으로(0297 — 앱이 알림 한 줄).
    p.drop_shield_unless(new_main);
    (new_main, swapped)
}

/// 후보 목록을 열 때 커서 자리: 지금 든 것(목록에 있으면), 아니면 맨 위.
pub(super) fn pick_start(list: &[Cand], now: Cand) -> usize {
    list.iter().position(|&c| c == now).unwrap_or(0)
}

/// 장신구 칸 `i`에 `pick`을 끼운 뒤의 세 칸(`None` = 그 칸을 비운다).
pub(super) fn wear(
    worn: [Option<Charm>; charms::SLOTS],
    i: usize,
    pick: Option<Charm>,
) -> [Option<Charm>; charms::SLOTS] {
    // 장신구는 제 종류의 칸에만 낀다(0224) — 다른 칸을 가리켜도 제 칸으로 간다.
    let i = pick.map_or(i, |c| c.kind().slot());
    let mut out = worn;
    out[i] = pick;
    out
}

/// 칸 `slot`에 낄 수 있는 다음(`step` ±1) 장신구: 빈 칸 + 가진 것 가운데 다른 칸에 없는 것(표 순서), 끝에서 감는다.
pub(super) fn next_charm(
    owned: &[Charm],
    worn: &[Option<Charm>; charms::SLOTS],
    slot: usize,
    step: i32,
) -> Option<crate::charms::Id> {
    let mut opts: Vec<Option<crate::charms::Id>> = vec![None];
    for d in crate::charms::TABLE.iter() {
        let elsewhere = worn
            .iter()
            .enumerate()
            .any(|(j, w)| j != slot && *w == Some(d.id));
        if owned.contains(&d.id) && !elsewhere && d.id.kind() == charms::SLOT_KINDS[slot] {
            opts.push(Some(d.id));
        }
    }
    let at = opts.iter().position(|o| *o == worn[slot]).unwrap_or(0) as i32;
    opts[(at + step).rem_euclid(opts.len() as i32) as usize]
}

/// 상태 줄의 이름과 값 글.
pub(super) fn stat_name(l: Line) -> &'static str {
    let s = s();
    match l {
        Line::MaxHp => s.stat_max_hp,
        Line::Flask => s.stat_flask,
        Line::Heal => s.stat_heal,
        Line::Dmg => s.stat_dmg,
        Line::Taken => s.stat_taken,
        Line::AtkSpeed => s.stat_atk_speed,
        Line::DodgeCost => s.stat_dodge,
        Line::Parry => s.stat_parry,
        Line::KillStamina => s.stat_kill,
        Line::Ember => s.stat_ember,
        Line::StaminaMax => s.stat_stamina,
        Line::StaminaRegen => s.stat_regen,
        Line::Poise => s.stat_poise,
        Line::HeavyDmg => s.stat_heavy,
        Line::LightDmg => s.stat_light,
        Line::OpenedDmg => s.stat_opened,
        Line::Knock => s.stat_knock,
        Line::Flinch => s.stat_flinch,
    }
}

pub(super) fn stat_value(l: Line, v: f32) -> String {
    let s = s();
    let int = || (v.round() as i32).to_string();
    let pct = || format!("{}%", (v * 100.0).round() as i32);
    match l {
        Line::MaxHp => int(),
        Line::Flask => fill(s.stat_sips, &[&int()]),
        Line::Heal
        | Line::Dmg
        | Line::Taken
        | Line::KillStamina
        | Line::StaminaMax
        | Line::HeavyDmg
        | Line::LightDmg
        | Line::OpenedDmg => format!("+{}", int()),
        Line::AtkSpeed
        | Line::DodgeCost
        | Line::Ember
        | Line::StaminaRegen
        | Line::Poise
        | Line::Knock
        | Line::Flinch => pct(),
        // 0.06 → "0.06초", 0 → "0초"(뒤 0은 뺀다 — 미리보기 줄이 짧게).
        Line::Parry => {
            let n = format!("{v:.2}");
            let n = n.trim_end_matches('0').trim_end_matches('.');
            format!("+{}", fill(s.value_secs, &[n]))
        }
    }
}

/// 무기 숫자 한 줄(2026-11-07): 무기의 "모양"을 숫자로 — 무기 표 + 랩 기준값(장신구 공속까지 휜 사본) + 장신구 피해에서 계산.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum WLine {
    /// 콤보 타마다 피해 "1·1·2".
    Damage,
    /// 첫 타 한 스윙 시간(초) — 곧 그 무기의 박자.
    Speed,
    Reach,
    /// 강타 피해: 덜 모음 / 다 모음.
    Heavy,
    Shot,
    Mag,
    Reload,
    Grenade,
    /// 근접 무기의 RB(0274 ②b): 이름 = 종류의 원거리 수단(`Bolt::look` — 꼴이 다르면 견주지 않는다), 값 = 피해.
    Toss(crate::weapons::Look),
}

impl WLine {
    fn lower_is_better(self) -> bool {
        matches!(self, WLine::Speed | WLine::Reload)
    }

    pub(super) fn name(self) -> &'static str {
        let s = s();
        match self {
            WLine::Damage => s.wstat_damage,
            WLine::Speed => s.wstat_speed,
            WLine::Reach => s.wstat_reach,
            WLine::Heavy => s.wstat_heavy,
            WLine::Shot => s.wstat_shot,
            WLine::Mag => s.wstat_mag,
            WLine::Reload => s.wstat_reload,
            WLine::Grenade => s.wstat_grenade,
            WLine::Toss(look) => rb_name(look),
        }
    }
}

/// 무기 숫자 한 줄의 값: 보이는 글과 견줄 수(클수록 좋다 — 작을수록 좋은 줄은 `WLine`이 뒤집는다).
#[derive(Clone, PartialEq, Debug)]
pub(super) struct WVal {
    pub line: WLine,
    pub text: String,
    pub score: f32,
}

/// 종류의 원거리 수단(0274 ②b — `weapons::Bolt::look`)의 이름(`LookDef::name`, 0278 R17).
pub(super) fn rb_name(look: crate::weapons::Look) -> &'static str {
    (look.def().name)(s())
}

/// 평타의 타마다 피해(0274 ④): "10·10·20" — 같은 수가 셋 넘게 이으면 "10×3"으로 줄인다(대검의 다섯 타가 칸에 들게).
fn damage_text(dmgs: &[i32]) -> String {
    let mut parts: Vec<String> = Vec::new();
    let mut i = 0;
    while i < dmgs.len() {
        let n = dmgs[i..].iter().take_while(|d| **d == dmgs[i]).count();
        if n >= 3 {
            parts.push(format!("{}×{n}", dmgs[i]));
        } else {
            parts.extend(dmgs[i..i + n].iter().map(|d| d.to_string()));
        }
        i += n;
    }
    parts.join("·")
}

/// 무기의 숫자들. `t` = 장신구까지 휜 랩 값(`Stats::tune`), `st` = 장신구·성장의 피해 +
/// (장신구 `dmg`는 모든 타, 레벨 힘은 평타 `light_dmg`·강타 `heavy_dmg`만 — 월드 `apply_strike`와 같다, 0104).
pub(super) fn weapon_numbers(
    w: &weapons::Weapon,
    t: &Tuning,
    st: &crate::stats::Stats,
) -> Vec<WVal> {
    use crate::tuning::P;
    let (dmg, light, heavy) = (st.dmg, st.dmg + st.light_dmg, st.dmg + st.heavy_dmg);
    let secs = |v: f32| fill(s().value_secs, &[&format!("{v:.2}")]);
    let mut out = Vec::new();
    if let Some(h0) = w.combo.first() {
        let dmgs: Vec<i32> = w.combo.iter().map(|h| h.damage + light).collect();
        out.push(WVal {
            line: WLine::Damage,
            text: damage_text(&dmgs),
            score: dmgs.iter().sum::<i32>() as f32 / dmgs.len() as f32,
        });
        let (s0, a0, r0) = crate::world::hit_times(t, w, 0);
        out.push(WVal {
            line: WLine::Speed,
            text: secs(s0 + a0 + r0),
            score: s0 + a0 + r0,
        });
        let reach = t[P::AttackRange] * h0.reach;
        out.push(WVal {
            line: WLine::Reach,
            text: format!("{reach:.1}m"),
            score: reach,
        });
        if let Some(h) = w.heavy {
            let (lo, hi) = (
                h.damage + heavy,
                h.damage + heavy + t[P::HeavyFullBonus] as i32 + st.charged_dmg,
            );
            out.push(WVal {
                line: WLine::Heavy,
                text: format!("{lo} / {hi}"),
                score: hi as f32,
            });
        }
    }
    if let weapons::Rb::Shot {
        bolt,
        mag,
        reload,
        time,
        ..
    } = w.rb
    {
        let shot_dmg = bolt.damage + dmg + st.shot_dmg;
        out.push(WVal {
            line: WLine::Shot,
            text: shot_dmg.to_string(),
            score: shot_dmg as f32,
        });
        // 공격 속도 = 한 발의 시간 = 박자(0077 — 근접과 같은 줄).
        let shot = t[P::CastTime] * time;
        out.push(WVal {
            line: WLine::Speed,
            text: secs(shot),
            score: shot,
        });
        // 벼린 단의 탄창(0180).
        let mag = (mag as i32 + st.mag).max(1);
        out.push(WVal {
            line: WLine::Mag,
            text: mag.to_string(),
            score: mag as f32,
        });
        out.push(WVal {
            line: WLine::Reload,
            text: secs(reload),
            score: reload,
        });
    }
    // 근접 무기의 RB(0274 ②b — 종류마다): "손도끼  20" 꼴(이름이 줄의 머리).
    if let Some(toss) = w.id.toss() {
        let d = toss.bolt.damage + dmg;
        out.push(WVal {
            line: WLine::Toss(toss.bolt.look),
            text: d.to_string(),
            score: d as f32,
        });
    }
    if let Some(g) = w.grenade {
        out.push(WVal {
            line: WLine::Grenade,
            text: g.count.to_string(),
            score: g.count as f32,
        });
    }
    out
}

/// 지금 무기 `now`와 후보 `then`의 같은 줄끼리 견줌(줄이 다르면 — 근접 ↔ 쇠뇌 — 견주지 않고 후보만).
pub(super) fn weapon_compare(now: &[WVal], then: &[WVal]) -> Vec<(WVal, Option<Change>)> {
    then.iter()
        .map(|b| {
            let ch = now.iter().find(|a| a.line == b.line).map(|a| {
                let d = (b.score - a.score) * if b.line.lower_is_better() { -1.0 } else { 1.0 };
                if d.abs() < 1e-4 {
                    Change::Same
                } else if d > 0.0 {
                    Change::Better
                } else {
                    Change::Worse
                }
            });
            (b.clone(), ch)
        })
        .collect()
}

/// 장신구의 세계 안의 말(0129): 설명보다 옅고 조금 푸르스름하게 — 수치와 섞여 읽히지 않게.
pub(super) const FLAVOR: Color = Color::new(0.55, 0.56, 0.62, 1.0);

/// 무기의 종류 줄과 특성 두 줄(0272 — 장비 탭·도감이 같이 쓴다): ("한손검 · 순례자의 검", "주특성 · …", "보조특성 · …").
/// `name` = 보일 이름(도감의 못 얻은 무기는 "???"). 주특성 = 손에 든 종류의 것, 보조특성 = 보조무기 슬롯에 멨을 때의 것(1b) —
/// 수(`{0}`)는 둘 다 종류 표에서. 맨손은 종류가 아니다.
pub(super) fn class_text(id: weapons::Id, name: &str) -> Option<(String, String, String)> {
    let def = id.class()?.def();
    let main = fill(tr(def.main_trait), &[&def.art.percent().to_string()]);
    let sub = fill(tr(def.sub_trait), &[&def.sub.percent().to_string()]);
    // 종류의 이름이 무기의 이름과 같으면(0290 맨손 — 종류도 무기도 "맨손") 한 번만.
    let class = if tr(def.name) == name {
        name.to_string()
    } else {
        format!("{} · {name}", tr(def.name))
    };
    Some((
        class,
        fill(s().trait_line, &[&main]),
        fill(s().subtrait_line, &[&sub]),
    ))
}

/// 빈 손의 결(0276) 한 줄: "보조무기 미장착 시 — 두 손으로 쥔다 — 강공격이 …" — 시스템의 머리(`bare_line`, 0273 사장 2026-11-26)
/// + 종류의 결 이름과 하는 일. 맨손은 종류가 아니라 없다. 주무기 상세와 보조무기 슬롯의 빈 줄이 같이 쓴다.
pub(super) fn bare_text(id: weapons::Id) -> Option<String> {
    let def = id.class()?.def();
    let b = format!("{}: {}", tr(def.bare_name), tr(def.bare_trait));
    Some(fill(s().bare_line, &[&b]))
}

/// 칸 후보 → 그림으로 보일 아이템(빈 칸은 없음).
fn item_of(c: Cand) -> Option<crate::item_view::Item> {
    match c {
        Cand::Weapon(w) => {
            Some(crate::item_view::Item::Weapon(w)).filter(|&i| crate::item_view::has_view(i))
        }
        Cand::Charm(id) => Some(crate::item_view::Item::Charm(id)),
        Cand::Garb(id) => Some(crate::item_view::Item::Garb(id)),
        Cand::Shield(id) => {
            Some(crate::item_view::Item::Shield(id)).filter(|&i| crate::item_view::has_view(i))
        }
        // 여벌은 바탕의 후보로 바꿔서 묻는다(`App::base_cand`).
        Cand::Empty | Cand::Bare | Cand::Item(_) => None,
    }
}

/// 타깃 한 변 `native` px을 화면 `want` px 안에 넣는 정수 배율(도트가 고르게 — 1 아래면 1).
pub(super) fn icon_scale(native: u32, want: f32) -> f32 {
    (want / native as f32).floor().max(1.0)
}

/// 넘치는 설명 칸 굴리기(0068): 오른쪽 스틱(위 = +, 초당 `PANE_LINES_PER_SEC`줄 × 기울기) · 휠(칸 = 한 줄) · 끌기(줄 수)를
/// 더해 0..=`max`로. 저절로 흐르지 않는다 — 읽는 속도는 읽는 사람이(WCAG 2.2.2, 사장 2026-11-05 "왜 흘러야해?").
pub(super) fn pane_step(
    scroll: f32,
    stick_y: f32,
    dt: f32,
    wheel: i32,
    drag_lines: f32,
    max: usize,
) -> f32 {
    (scroll - stick_y * PANE_LINES_PER_SEC * dt + wheel as f32 + drag_lines).clamp(0.0, max as f32)
}

const PANE_LINES_PER_SEC: f32 = 6.0;

/// 등급의 빛(0223 V4d — 옵션 줄): 보통 = 흐린 글 · 단단한 = 하늘빛 · 드문 = 금빛 · 고유 = 민트. 이름 앞의 등급 말과 함께 쓴다
/// (색만으로 말하지 않는다).
pub(super) fn rarity_ink(r: crate::items::Rarity) -> Color {
    use crate::items::Rarity;
    match r {
        Rarity::Plain => DIM,
        Rarity::Sturdy => Color::new(0.62, 0.82, 1.0, 1.0),
        Rarity::Rare => Color::new(1.0, 0.80, 0.42, 1.0),
        Rarity::Unique => ui::MINT,
    }
}

/// 나빠지는 값의 색(붉은 계열 — 화살표 ▼와 함께, 색만으로 말하지 않는다).
const WORSE: Color = Color::new(0.88, 0.42, 0.36, 1.0);

/// 칸의 이름: 무기 칸 둘 · 덧옷, 장신구 칸은 그 칸의 종류(0224). 가방 탭도 쓴다.
pub(super) fn slot_name(slot: usize) -> String {
    let s = s();
    if slot == 0 {
        s.menu_weapon.to_string()
    } else if slot == SUB_SLOT {
        s.menu_sub_weapon.to_string()
    } else if slot == GARB_SLOT {
        s.menu_garb.to_string()
    } else {
        tr(charms::SLOT_KINDS[(slot - 1).min(charms::SLOTS - 1)].name()).to_string()
    }
}

/// 칸의 지금 것(순수 — 0278 R22): 기록과 든 무기에서.
pub(super) fn slot_now_of(p: &crate::save::Progress, weapon: weapons::Id, slot: usize) -> Cand {
    match slot {
        0 => Cand::Weapon(weapon),
        // 보조무기 칸(0224): 무기가 먼저, 없으면 방패.
        SUB_SLOT => match (p.sub, p.shield) {
            (Some(w), _) => Cand::Weapon(w),
            (None, Some(s)) => Cand::Shield(s),
            (None, None) => Cand::Empty,
        },
        GARB_SLOT => p.garb.map_or(Cand::Bare, Cand::Garb),
        i => p.worn[i - 1].map_or(Cand::Empty, Cand::Charm),
    }
}

/// 그 장신구가 낀 장비 칸(1..=3) — 머리의 상태 글과 후보 줄의 표지가 같이 읽는다(0278 R22: 둘이 따로 찾던 것).
pub(super) fn charm_slot(worn: &[Option<Charm>; charms::SLOTS], id: Charm) -> Option<usize> {
    worn.iter().position(|x| *x == Some(id)).map(|j| j + 1)
}

/// 고른 것·후보 줄에 붙는 표지(0278 R22 — 그리기 밖에서 정한다): 낀 것 · 여벌 · 다른 칸에 든 것(그 칸의 이름).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Mark {
    None,
    Worn,
    Spare,
    Slot(usize),
    /// 끼울 수 없다(0297 — 양손 주무기와 방패): 줄은 흐리고 표지가 까닭.
    Locked,
}

impl Mark {
    pub(super) fn text(self) -> String {
        match self {
            Mark::None => String::new(),
            Mark::Worn => s().equip_worn.to_string(),
            Mark::Spare => s().equip_spare.to_string(),
            Mark::Slot(n) => slot_name(n),
            Mark::Locked => s().shield_locked.to_string(),
        }
    }
    /// 머리의 상태 줄 빛: 낀 것만 호박.
    pub(super) fn ink(self) -> Color {
        match self {
            Mark::Worn => AMBER,
            Mark::None | Mark::Spare | Mark::Slot(_) | Mark::Locked => DIM,
        }
    }
}

/// 후보 목록의 한 줄(0278 R22).
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct PickRow {
    pub cand: Cand,
    /// 이름 · 그림의 바탕(여벌이면 그 바탕의 여느 후보).
    pub base: Cand,
    pub rarity: Option<crate::items::Rarity>,
    pub mark: Mark,
}

/// 장비 탭이 그리는 것(0278 R22 — 순수: 기록 · 든 무기 · 커서에서, GL 없이). 그리기는 이것을 받아 그리기만 한다.
#[derive(Clone, PartialEq, Debug)]
pub(super) struct EquipView {
    /// 오른쪽 칸이 보이는 칸(후보 목록이 열렸으면 그 칸).
    pub slot: usize,
    /// 그 칸에 지금 든 것.
    pub here: Cand,
    /// 오른쪽 칸의 것(후보 목록이 열렸으면 커서의 후보 — 여벌이면 `Cand::Item` 그대로).
    pub focus: Cand,
    /// `focus`의 바탕(이름 · 그림 · 갈래).
    pub base: Cand,
    /// `focus`가 가리키는 아이템(등급 · 옵션).
    pub item: Option<(u32, crate::items::Item)>,
    /// 머리의 상태 줄.
    pub state: Mark,
    /// 바탕이 무기면 그 벼린 단(0180).
    pub forged: u8,
    /// 후보 목록(열렸으면).
    pub rows: Option<Vec<PickRow>>,
}

impl EquipView {
    /// `pick` = (열린 칸, 그 칸의 후보 — `App::cands`), `cursor` = 후보 목록의 커서.
    pub(super) fn build(
        p: &crate::save::Progress,
        weapon: weapons::Id,
        slot_cursor: usize,
        pick: Option<(usize, &[Cand])>,
        cursor: usize,
    ) -> EquipView {
        let slot = pick.map_or(slot_cursor, |(s, _)| s);
        let here = slot_now_of(p, weapon, slot);
        let focus = match pick {
            Some((_, l)) => l.get(cursor).copied().unwrap_or(Cand::Empty),
            None => here,
        };
        let base = base_cand_of(focus, &p.bag);
        let state = match (pick.is_some(), base) {
            (true, _) if matches!(focus, Cand::Item(_)) => {
                match pick_mark(p, weapon, slot, here, focus) {
                    Mark::Slot(n) => Mark::Slot(n),
                    _ => Mark::Spare,
                }
            }
            (true, c) if shield_locked(weapon, slot, c) => Mark::Locked,
            (true, c) if c == here && wears_in(slot, c) => Mark::Worn,
            (true, Cand::Charm(id)) => charm_slot(&p.worn, id).map_or(Mark::None, Mark::Slot),
            _ => Mark::None,
        };
        let forged = match base {
            Cand::Weapon(w) => p.forged.rank(w),
            _ => 0,
        };
        let rows = pick.map(|(slot, list)| {
            list.iter()
                .map(|&c| PickRow {
                    cand: c,
                    base: base_cand_of(c, &p.bag),
                    rarity: item_at(c, &p.bag, slot).map(|(_, it)| it.rarity),
                    mark: pick_mark(p, weapon, slot, here, c),
                })
                .collect()
        });
        EquipView {
            slot,
            here,
            focus,
            base,
            item: item_at(focus, &p.bag, slot),
            state,
            forged,
            rows,
        }
    }
}

/// 보조무기 칸의 방패 후보를 끼울 수 없나(0297 — 사장 "양손무기는, 방패와 같이 장착 조차 할수없어야지"): 주무기가 방패와 들지
/// 못하는 종류(`weapons::Id::takes_shield` 한 곳). 순수 — 시험.
pub(super) fn shield_locked(weapon: weapons::Id, slot: usize, base: Cand) -> bool {
    slot == SUB_SLOT && matches!(base, Cand::Shield(_)) && !weapon.takes_shield()
}

/// 후보 줄의 표지(순수): "착용 중"은 낀 물건에만(사장 2026-11-07, 0085) — 빈 칸·맨손은 "아무것도 안 낌"이라 커서만 거기 둔다.
/// 무기 칸 둘(0223): 다른 칸에 든 것은 그 칸의 이름 — 고르면 둘이 맞바뀐다는 것이 읽힌다(장신구 칸과 같은 꼴).
pub(super) fn pick_mark(
    p: &crate::save::Progress,
    weapon: weapons::Id,
    slot: usize,
    here: Cand,
    c: Cand,
) -> Mark {
    // 무기 칸 둘(0290): 고르면 두 칸이 맞바뀌는 줄(맞은편에 든 바로 그 아이템)에 맞은편 칸의 이름.
    let weapon_of = match base_cand_of(c, &p.bag) {
        Cand::Weapon(w) if slot == 0 || slot == SUB_SLOT => Some(w),
        _ => None,
    };
    match c {
        _ if shield_locked(weapon, slot, base_cand_of(c, &p.bag)) => Mark::Locked,
        _ if c == here && wears_in(slot, c) => Mark::Worn,
        _ if weapon_of.is_some_and(|w| {
            swaps(p, weapon, slot, w, item_at(c, &p.bag, slot).map(|(i, _)| i))
        }) =>
        {
            Mark::Slot(other_slot(slot))
        }
        Cand::Charm(id) => charm_slot(&p.worn, id).map_or(Mark::None, Mark::Slot),
        _ => Mark::None,
    }
}

/// 여벌을 그 바탕의 여느 후보로(이름·그림·설명·숫자는 바탕의 것) — 다른 후보는 그대로.
pub(super) fn base_cand_of(c: Cand, bag: &crate::items::Bag) -> Cand {
    use crate::items::Base;
    match c {
        Cand::Item(_) => match base_of(c, bag) {
            Some(Base::Weapon(w)) => Cand::Weapon(w),
            Some(Base::Charm(id)) => Cand::Charm(id),
            Some(Base::Shield(id)) => Cand::Shield(id),
            Some(Base::Garb(id)) => Cand::Garb(id),
            None => Cand::Empty,
        },
        c => c,
    }
}

/// 후보 목록 판의 자리(순수 — 0278 R22): 고른 칸 곁(왼쪽 열의 칸은 오른쪽에, 장신구 칸은 왼쪽에 — 인형 위), 몸 안으로.
/// 폭은 가장 긴 줄이 잘리지 않게(`widest` + 줄의 앞뒤 여백 — `ui::list_k`와 같은 셈, 왼쪽 칸을 넘지 않는다), 높이는 `PICK_ROWS`줄까지
/// (두 줄 높이의 줄이면 몸 안에 드는 만큼만 — 넘치면 굴린다).
#[derive(Clone, Copy, Debug)]
pub(super) struct PickRoom {
    /// 몸의 왼끝 · 왼쪽 칸의 오른끝 · 위 · 아래(화면 px), 몸의 높이(px).
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
    pub body: f32,
    /// 기준 px 하나.
    pub u: f32,
}

/// `b` = 고른 칸의 상자, `row_px` = (가장 긴 줄의 폭, 글 높이, 줄 높이), `rows` = 줄 수.
pub(super) fn pick_panel(
    b: Rect,
    left: bool,
    row_px: (f32, f32, f32),
    rows: usize,
    r: PickRoom,
) -> Rect {
    let (widest, px, row_h) = row_px;
    let u = r.u;
    let pw = (widest + px * 2.5 + u * 24.0)
        .max(PICK_W * u)
        .min((tabs::LEFT_W - 4.0) * u);
    let fit = (((r.body - u * 8.0) / row_h).floor() as usize).clamp(1, PICK_ROWS);
    let ph = row_h * rows.clamp(1, fit) as f32 + u * 8.0;
    let x = if left {
        b.x + b.w + u * 5.0
    } else {
        b.x - u * 5.0 - pw
    };
    let x = x.min(r.right - pw).max(r.left);
    let y = b.y.min(r.bottom - ph).max(r.top).round();
    Rect::new(x.round(), y, pw, ph)
}

impl App {
    /// 칸의 지금 것.
    pub(super) fn slot_now(&self, slot: usize) -> Cand {
        slot_now_of(&self.progress, self.weapon, slot)
    }

    /// 가진 덧옷(0176 → 0291 — 기록의 `garbs`, 표 순서).
    pub(super) fn garbs(&self) -> Vec<crate::garb::Id> {
        self.progress.garbs.clone()
    }

    /// 칸의 후보(가진 것에서). 주무기만 드는 종류(0286 몽크)면 보조무기 칸은 잠겨 비우기 하나뿐이다(목록이 열리지 않는다 —
    /// 설명 칸이 까닭을 한 줄로).
    fn cands(&self, slot: usize) -> Vec<Cand> {
        let list = candidates(
            slot,
            &self.progress.owned,
            &self.arms(),
            &self.garbs(),
            &self.progress.shields,
        );
        with_spares(list, &self.progress.bag, slot)
    }

    /// 여벌을 그 바탕의 여느 후보로(이름·그림·설명·숫자는 바탕의 것) — 다른 후보는 그대로.
    fn base_cand(&self, c: Cand) -> Cand {
        base_cand_of(c, &self.progress.bag)
    }

    /// 후보가 가리키는 아이템: 여벌이면 그것, 바탕의 후보면 그 바탕의 "지금 것"(칸 `slot`이 낀 것이 먼저 — 없으면 가방의 첫 것).
    fn cand_item(&self, slot: usize, c: Cand) -> Option<(u32, crate::items::Item)> {
        item_at(c, &self.progress.bag, slot)
    }

    /// 여벌을 칸에 낀다(0223 V4d): 그 바탕을 그 칸에 끼는 여느 길을 그대로 타고, 칸이 이 아이템을 가리키게 한다.
    pub(super) fn wear_item(&mut self, slot: usize, id: u32) {
        use crate::items::Base;
        let Some(base) = self.progress.bag.get(id).map(|it| it.base) else {
            return;
        };
        match (slot, base) {
            // 무기 칸 둘(0290): 맞은편에 든 그 아이템이면 맞바뀌고, 아니면 이 칸에만(같은 바탕이면 같은 무기 둘).
            (0 | SUB_SLOT, Base::Weapon(w)) => self.put_weapon(slot, w, Some(id)),
            (SUB_SLOT, Base::Shield(s)) => {
                // 양손 주무기와는 끼우지 않는다(0297 — `set_shield`가 까닭을 알린다).
                if self.weapon.takes_shield() {
                    self.progress.bag.gear.shield = Some(id);
                }
                self.set_shield(Some(s));
            }
            (i, Base::Charm(c)) if (1..=charms::SLOTS).contains(&i) => {
                self.progress.bag.gear.charms[i - 1] = Some(id);
                self.progress.worn = wear(self.progress.worn, i - 1, Some(c));
                self.world.apply_stats(self.progress.stats(), false);
                self.persist();
            }
            // 덧옷(0291 — 아이템이 되었다).
            (GARB_SLOT, Base::Garb(g)) => {
                self.progress.bag.gear.garb = Some(id);
                self.progress.garb = Some(g);
                self.world.apply_stats(self.progress.stats(), false);
                self.persist();
            }
            _ => {}
        }
    }

    /// 후보 줄의 이름: 무기는 벼린 단이 붙는다(0180 "검 +2"). 등급은 줄의 둘째 줄에(0275).
    fn cand_base_label(&self, c: Cand) -> String {
        match self.base_cand(c) {
            Cand::Weapon(w) => self.forged_name(w),
            b => self.cand_name(b).to_string(),
        }
    }

    fn cand_name(&self, c: Cand) -> &'static str {
        match c {
            Cand::Weapon(w) => weapon_name(w),
            Cand::Empty => s().charm_empty,
            Cand::Charm(id) => tr(charms::def(id).name),
            Cand::Bare => s().garb_none,
            Cand::Garb(id) => tr(crate::garb::def(id).name),
            Cand::Shield(id) => tr(id.def().name),
            Cand::Item(_) => self.cand_name(self.base_cand(c)),
        }
    }

    /// 고른 것의 설명. 빈 칸은 — 아직 장신구가 하나도 없으면 얻는 곳(옛 장비 창의 안내 그대로).
    fn cand_desc(&self, c: Cand) -> &'static str {
        let s = s();
        match c {
            Cand::Weapon(w) => tr(w.def().desc),
            Cand::Empty if self.progress.owned.is_empty() => s.equip_none_yet,
            Cand::Empty => s.equip_empty_d,
            Cand::Charm(id) => tr(charms::def(id).desc),
            Cand::Bare if self.garbs().is_empty() => s.garb_none_yet,
            Cand::Bare => s.garb_none_d,
            Cand::Garb(id) => tr(crate::garb::def(id).desc),
            Cand::Shield(id) => tr(id.def().desc),
            Cand::Item(_) => self.cand_desc(self.base_cand(c)),
        }
    }

    /// 칸 `slot`에 `c`를 끼우면 능력치 — 무기·방패·장신구는 그 아이템의 옵션까지(0223 V4d, 부무기 칸은 들기 전이라 그대로).
    fn stats_with(&self, slot: usize, c: Cand) -> Stats {
        self.progress_with(slot, c).0.stats()
    }

    /// 칸 `slot`에 `c`를 끼운 뒤의 기록과 주무기(장비 탭의 견줌 · 별명 미리 보기 — 끼우는 길과 같은 셈).
    fn progress_with(&self, slot: usize, c: Cand) -> (crate::save::Progress, weapons::Id) {
        let mut p = self.progress.clone();
        let mut main = self.weapon;
        let inst = self.cand_item(slot, c).map(|(i, _)| i);
        let c = self.base_cand(c);
        if let (0 | SUB_SLOT, Cand::Weapon(w)) = (slot, c) {
            // 무기 칸 둘(0290): 장비 탭이 끼우는 것과 같은 셈(`put_weapon` — 맞바꾸기 · 같은 무기 둘 · 방패 내리기). 보조특성(0272 1b)은
            // 멘 것만으로 먹고, 무기의 옵션은 든 것만 먹는다.
            main = put_weapon(&mut p, self.weapon, slot, w, inst).0;
        } else if slot == SUB_SLOT {
            // 보조무기 칸(0224)의 방패 · 비우기: 방패면 능력치에 든다(옵션).
            p.shield = match c {
                Cand::Shield(id) => Some(id),
                _ => None,
            };
            p.bag.gear.shield = if p.shield.is_some() { inst } else { None };
            p.sub = None;
        } else if slot == GARB_SLOT {
            p.garb = match c {
                Cand::Garb(id) => Some(id),
                _ => None,
            };
            p.bag.gear.garb = if p.garb.is_some() { inst } else { None };
        } else if (1..=charms::SLOTS).contains(&slot) {
            let pick = match c {
                Cand::Charm(id) => Some(id),
                _ => None,
            };
            p.worn = wear(p.worn, slot - 1, pick);
            p.bag.gear.charms[slot - 1] = inst;
        }
        (p, main)
    }

    /// 무기 조합의 별명과 그 조합이 얻는 것(0290 — `titles`): 기록의 두 칸에서(방패를 못 드는 무기에 남은 방패는 쉰다 — 셈하지 않는다).
    pub(super) fn title_of(
        p: &crate::save::Progress,
        main: weapons::Id,
    ) -> Option<(String, String)> {
        let off = crate::titles::off_of(p.sub, p.shield.is_some() && main.takes_shield());
        let t = crate::titles::title(main, off)?;
        Some((t.name().to_string(), crate::titles::gets(main, off)))
    }

    /// 장비 탭 한 틱: 십자 = 칸(자리대로), 공격 버튼 = 바로 다음 것으로 돌려 끼우기, 확인·고른 칸 다시 누르기 = 후보 목록,
    /// 뒤로·Select·✕·창 밖 = 닫기.
    pub(super) fn tick_equip(&mut self, a: &Actions) {
        let mut a = *a;
        let before = self.menu.cursor;
        self.turn_doll(&mut a);
        // 칸 고르기에는 굴릴 목록이 없다 — 휠·끌기는 어디서든 오른쪽 상세 칸을.
        if a.wheel != 0 || a.drag != 0.0 {
            let line = self.ui.u(tabs::LH_BODY).max(1.0);
            self.tab.scroll = pane_step(
                self.tab.scroll,
                0.0,
                TICK_DT,
                a.wheel,
                a.drag / line,
                usize::MAX >> 1,
            );
            (a.wheel, a.drag) = (0, 0.0);
        }
        self.pane_scroll_lines(&mut a);
        let a = &a;
        let tap = a.tap.and_then(|p| self.hit_at(p));
        if a.back || a.pause || a.equip || tap == Some(Hit::Close) {
            self.go(Go::Back);
            return;
        }
        // 십자·스틱은 커서만 옮긴다 — 위아래는 장신구 칸 셋 안, 좌우는 무기 칸 ↔ 장신구 칸(칸이 놓인 자리대로,
        // 사장 2026-11-06 "좌우로는 커서가 움직이는게 더 직관적"). 빨리 바꾸기는 특수 버튼 하나(0223 — 그 전엔 공격 버튼, 다음 것으로 돈다, 0164 — 스킬 버튼
        // 둘은 탭을 넘긴다). 그 버튼이 메뉴의 확인·누르기와 겹치는 장치(키보드 J·마우스 클릭)에서는 꺼진다 — `input::swap_free`.
        self.menu.cursor = slot_nav(
            self.menu.cursor,
            a.menu_up as i32 - a.menu_down as i32,
            a.menu_right as i32 - a.menu_left as i32,
        );
        if self.menu.cursor != before {
            self.tab.scroll = 0.0;
        }
        let quick = match input::swap_bind() {
            Some(input::Bind::Cast) => a.cast,
            Some(input::Bind::Attack) => a.attack,
            _ => false,
        };
        if quick && !a.confirm {
            match self.menu.cursor {
                0 => self.next_weapon(1),
                SUB_SLOT => self.step_sub(1),
                GARB_SLOT => self.step_garb(1),
                i => self.step_charm(i - 1, 1),
            }
            self.tab.scroll = 0.0;
            self.snd(crate::sfx::Id::UiMove);
        }
        // 터치·마우스(2026-11-06): 다른 칸을 누르면 그 칸을 고르기만 하고(설명·상태가 바뀐다), 고른 칸을 다시 누르면 후보를 연다 —
        // 패드의 "커서 → 확인"과 같은 두 걸음.
        let pick = match tap {
            Some(Hit::Row(i)) => {
                let again = self.menu.cursor == i;
                if !again {
                    self.menu.cursor = i;
                    self.tab.scroll = 0.0;
                }
                again
            }
            _ => a.confirm,
        };
        if pick {
            let slot = self.menu.cursor;
            if !has_choice(&self.cands(slot), self.slot_now(slot)) {
                // 바꿀 것이 없다(설명 칸이 얻는 곳을 말한다).
                self.snd(crate::sfx::Id::Deny);
                return;
            }
            self.go(Go::Open(Scene::EquipPick { slot: slot as u8 }));
            self.menu.cursor = pick_start(&self.cands(slot), self.slot_now(slot));
        }
    }

    /// 후보 목록 한 틱: 위아래·굴리기, 확인·탭 = 끼우고 칸으로(못 얻은 것은 "안 됨"), 뒤로 = 그냥 칸으로.
    pub(super) fn tick_equip_pick(&mut self, a: &Actions, slot: usize) {
        let mut a = *a;
        let before = self.menu.cursor;
        // 휠·끌기가 상세 칸 위면 상세를, 아니면 후보 목록을 굴린다.
        self.pane_scroll_lines(&mut a);
        let a = &a;
        let tap = a.tap.and_then(|p| self.hit_at(p));
        if a.back || a.pause || tap == Some(Hit::Close) {
            self.go(Go::Back);
            return;
        }
        // 칸 상자를 눌렀다(목록이 열린 채): 같은 칸이면 닫고, 다른 칸이면 그 칸을 고르고 그 칸의 목록을(바꿀 것이 있으면).
        if let Some(Hit::Cell(0, other)) = tap {
            self.go(Go::Back);
            self.menu.cursor = other;
            self.tab.scroll = 0.0;
            if other != slot && has_choice(&self.cands(other), self.slot_now(other)) {
                self.go(Go::Open(Scene::EquipPick { slot: other as u8 }));
                self.menu.cursor = pick_start(&self.cands(other), self.slot_now(other));
            }
            return;
        }
        let list = self.cands(slot);
        if !has_choice(&list, self.slot_now(slot)) {
            self.go(Go::Back);
            return;
        }
        // 후보도 두 걸음: 다른 줄을 누르면 고르기만(바뀌는 값 ▲▼를 미리 본다), 고른 줄을 다시 누르면 끼운다.
        let mut a = *a;
        if let Some(Hit::Row(i)) = tap {
            if i != self.menu.cursor && i < list.len() {
                self.menu.cursor = i;
                self.menu.view.tapped(i);
                self.tab.scroll = 0.0;
                a.tap = None;
            }
        }
        let a = &a;
        let picked = self.menu_pick(a, list.len());
        if self.menu.cursor != before {
            self.tab.scroll = 0.0;
        }
        let Some(i) = picked else {
            return;
        };
        match list[i] {
            // 가방의 여벌(0223 V4d): 그 바탕을 끼는 길 + 칸이 그 아이템을 가리키게.
            Cand::Item(id) => self.wear_item(slot, id),
            // 지금 낀 것을 다시 고르면 그대로 닫는다(기록도 그대로).
            c if c == self.slot_now(slot) => {}
            // 보조무기 칸(0224): 무기 또는 방패 — 하나를 들면 다른 것은 내린다.
            c if slot == SUB_SLOT => match c {
                Cand::Shield(id) => self.set_shield(Some(id)),
                Cand::Weapon(w) => self.set_sub_weapon(Some(w)),
                _ => {
                    self.set_shield(None);
                    self.set_sub_weapon(None);
                }
            },
            Cand::Weapon(w) => self.wield(w),
            c if slot == GARB_SLOT => {
                self.progress.garb = match c {
                    Cand::Garb(id) => Some(id),
                    _ => None,
                };
                self.world.apply_stats(self.progress.stats(), false);
                self.persist();
            }
            c => {
                let pick = match c {
                    Cand::Charm(id) => Some(id),
                    _ => None,
                };
                self.progress.worn = wear(self.progress.worn, slot - 1, pick);
                self.world.apply_stats(self.progress.stats(), false);
                self.persist();
            }
        }
        self.go(Go::Back);
    }

    /// 장비 탭 그림(0164): 왼쪽 = 인형과 칸 넷(고르는 것), 오른쪽 = 고른 것의 상세(그림 · 이름 · 숫자 · 설명). `pick`이 있으면
    /// 그 칸 곁에 후보의 작은 목록이 뜨고(커서 = 지금 커서) 오른쪽은 커서가 놓인 후보를 지금 것과 견준다. 칸 커서는 `slot_cursor`.
    pub(super) fn draw_equip(
        &mut self,
        f: &Frame,
        host: flow::Host,
        slot_cursor: usize,
        pick: Option<usize>,
    ) {
        let s = s();
        let scene = Scene::Equip { host };
        let w = self.draw_tab_window(f, scene);
        let u = w.s;

        // 칸 상자(0068 — 디아블로 인형처럼 칸에는 아이템 그림): 인형 왼쪽 위 = 무기·아래 = 덧옷(0176), 장신구 셋은 오른쪽.
        // 인형은 그 사이 가운데.
        let boxes_top = (w.body_h - BOXES_H) * 0.5;
        let left_top = (w.body_h - LEFT_H) * 0.5;
        let mut boxes = [Rect::default(); SLOTS];
        for (row, &slot) in LEFT.iter().enumerate() {
            boxes[slot] = w.rect(
                BOX_INSET,
                left_top + (WEAPON_BOX + BOX_GAP) * row as f32,
                WEAPON_BOX,
                WEAPON_BOX,
            );
        }
        for (i, b) in boxes.iter_mut().enumerate().skip(1).take(charms::SLOTS) {
            *b = w.rect(
                tabs::LEFT_W - CHARM_BOX - BOX_INSET,
                boxes_top + (CHARM_BOX + BOX_GAP) * (i - 1) as f32,
                CHARM_BOX,
                CHARM_BOX,
            );
        }
        // 인형: 정수 배율(게임 화면과 같은 도트 굵기)로 몸의 높이·두 칸 사이에 들어가는 가장 큰 것.
        let room_x = boxes[0].x + boxes[0].w + u * 4.0;
        let room_w = boxes[1].x - u * 4.0 - room_x;
        let m = (w.body_h * u / crate::render::DOLL_H as f32)
            .min(room_w / crate::render::DOLL_W as f32)
            .floor()
            .max(1.0);
        let (dw, dh) = (
            crate::render::DOLL_W as f32 * m,
            crate::render::DOLL_H as f32 * m,
        );
        let doll = Rect::new(
            (room_x + (room_w - dw) * 0.5).round(),
            (w.origin.y + (w.body_h * u - dh) * 0.5).round(),
            dw,
            dh,
        );
        let t = get_time() as f32;
        self.tab.doll_rect = Some(doll);
        let spin = self.doll_spin();
        self.renderer.draw_doll(self.weapon, doll, spin, t);
        for (i, r) in boxes.iter().enumerate() {
            let sel = i == slot_cursor;
            self.ui.button(*r, "", sel);
            if let Some(item) = item_of(self.slot_now(i)) {
                let k = icon_scale(crate::render::ICON_PX, r.w - u * 4.0);
                let side = crate::render::ICON_PX as f32 * k;
                self.renderer.draw_icon(
                    item,
                    Rect::new(
                        r.x + (r.w - side) * 0.5,
                        r.y + (r.h - side) * 0.5,
                        side,
                        side,
                    ),
                );
            }
            // 후보 목록이 열려 있어도 칸을 누를 수 있다: 같은 칸 = 목록 닫기, 다른 칸 = 그 칸의 목록으로(`tick_equip_pick`).
            self.menu.hits.push((
                *r,
                if pick.is_none() {
                    Hit::Row(i)
                } else {
                    Hit::Cell(0, i)
                },
            ));
        }

        // 오른쪽: 고른 것(후보 목록이 열렸으면 그 후보) — 머리(도는 그림 · 이름 · 칸 · 낀 곳) + 숫자·바뀌는 줄 + 설명.
        // 무엇을 보이나(상태 글 · 표지 · 후보 줄)는 그리기 밖의 `EquipView`가 정한다(0278 R22).
        let list = pick.map(|slot| self.cands(slot));
        let view = EquipView::build(
            &self.progress,
            self.weapon,
            slot_cursor,
            pick.zip(list.as_deref()),
            self.menu.cursor,
        );
        let slot = view.slot;
        // 여벌(0223 V4d)의 이름·그림·갈래는 바탕의 것, 등급·옵션은 그 아이템의 것.
        let fbase = view.base;
        let item = item_of(fbase);
        // 등급은 이름이 아니라 갈래 줄에(0275 — "고급 종치기 망치"가 머리의 이름 칸을 넘었다).
        let rarity = view.item.map(|(_, it)| it.rarity);
        let icon = self.draw_pane_head(
            &w,
            &PaneHead {
                name: self.cand_name(fbase),
                gold: wears_in(slot, fbase),
                // 벼린 단(0180)은 갈래 줄에 — 머리의 이름 칸은 긴 무기 이름으로 이미 찬다.
                kind: crate::i18n::with_rarity(
                    rarity,
                    &if view.forged > 0 {
                        fill(s.forge_named, &[&slot_name(slot), &view.forged.to_string()])
                    } else {
                        slot_name(slot)
                    },
                ),
                state: (view.state.text(), view.state.ink()),
                icon: item.is_some(),
            },
        );
        if let Some(item) = item {
            self.draw_pane_item(item, icon);
        }
        let lines = self.equip_lines(&w, slot, view.focus, pick.is_some());
        self.draw_pane(&w, HEAD_H, &lines);

        // 아래 안내: 칸 고르기에는 빨리 바꾸기(공격 버튼 — 쓸 수 있는 장치에서만 뜬다).
        let right = w.panel.x + w.panel.w;
        let mut acts = vec![(Act::Walk, s.verb_choose), (Act::Confirm, s.verb_confirm)];
        if pick.is_none() {
            acts.push((Act::Swap, s.verb_swap));
        }
        self.tab_foot(f, &w, scene, right, &acts);

        // 후보의 작은 목록: 고른 칸 곁(무기 칸은 오른쪽에, 장신구 칸은 왼쪽에 — 인형 위), 몸 안으로.
        if let (Some(slot), Some(pick_rows)) = (pick, view.rows) {
            let rows: Vec<ui::Row> = pick_rows
                .iter()
                .map(|pr| {
                    let mark = pr.mark.text();
                    // 이름(벼린 단까지) 아래 작은 줄에 등급 · 낀 칸(0275 — 한 줄에 "고급 종치기 망치 +3 … 주무기"가 다 서지 않았다).
                    let rarity = pr.rarity.and_then(crate::i18n::rarity_word);
                    let sub: Vec<&str> = rarity
                        .into_iter()
                        .chain([mark.as_str()])
                        .filter(|t| !t.is_empty())
                        .collect();
                    ui::Row::plain(self.cand_base_label(pr.cand))
                        .with_icon(true)
                        .with_sub(sub.join(" · "))
                        .dimmed(pr.mark == Mark::Locked)
                })
                .collect();
            let px = self.ui.px(w.k);
            let row_h = self.ui.list_row_h(&rows, w.k);
            let widest = rows
                .iter()
                .map(|r| {
                    self.ui
                        .width(&r.label, w.k)
                        .max(self.ui.width(&r.sub, ui::LIST_SUB_K * w.k))
                })
                .fold(0.0, f32::max);
            let panel = pick_panel(
                boxes[slot],
                left_column(slot),
                (widest, px, row_h),
                rows.len(),
                PickRoom {
                    left: w.origin.x,
                    right: w.at(tabs::LEFT_W, 0.0).x,
                    top: w.origin.y,
                    bottom: w.origin.y + w.body_h * u,
                    body: w.body_h * u,
                    u,
                },
            );
            let (pw, ph) = (panel.w, panel.h);
            draw_rectangle(
                panel.x + u * 2.0,
                panel.y + u * 2.0,
                pw,
                ph,
                Color::new(0.01, 0.0, 0.02, 0.7),
            );
            draw_rectangle(
                panel.x,
                panel.y,
                pw,
                ph,
                Color {
                    a: 1.0,
                    ..ui::PANEL
                },
            );
            self.ui.edge(panel, self.ui.u(1.0), AMBER);
            let area = Rect::new(
                panel.x + u * 3.0,
                panel.y + u * 4.0,
                pw - u * 6.0,
                ph - u * 8.0,
            );
            let mut hits = self
                .ui
                .list_k(&rows, self.menu.cursor, &mut self.menu.view, area, w.k);
            // 넘치면 목록의 오른쪽 위·아래 구석 밖에 ▲▼(누를 자리).
            let (up, down) = self.menu.view.more(rows.len());
            let tk = 0.7 * w.k;
            let ax = panel.x + pw + u * 2.0;
            for (n, (on, glyph, ay)) in [
                (up, "▲", panel.y),
                (down, "▼", panel.y + ph - self.ui.px(tk)),
            ]
            .into_iter()
            .enumerate()
            {
                if on {
                    self.ui.text(glyph, ax, ay, tk, AMBER);
                    let g = self.ui.px(tk);
                    hits.arrows[n] = Some(Rect::new(ax - g * 0.5, ay - g * 0.5, g * 2.0, g * 2.0));
                }
            }
            // 줄마다 아이템 그림(빈 칸은 비워 둔다) — 아이콘은 한 번 찍어 둔 것(0068).
            let bases: Vec<Cand> = pick_rows.iter().map(|pr| pr.base).collect();
            for (r, c) in hits.rows.iter().zip(bases.iter()) {
                if let (true, Some(item)) = (r.w > 0.0, item_of(*c)) {
                    let slot_r = self.ui.list_icon(*r, w.k);
                    let side = crate::render::ICON_PX as f32
                        * icon_scale(crate::render::ICON_PX, slot_r.w);
                    self.renderer.draw_icon(
                        item,
                        Rect::new(
                            (slot_r.x + (slot_r.w - side) * 0.5).round(),
                            (slot_r.y + (slot_r.h - side) * 0.5).round(),
                            side,
                            side,
                        ),
                    );
                }
            }
            // 목록의 줄이 아래 화면의 어느 자리보다 먼저 눌린다.
            let mut front = super::menu::hits_of(&hits);
            front.append(&mut self.menu.hits);
            self.menu.hits = front;
        }
    }

    /// 오른쪽 칸의 몸: 칸 `slot`의 `focus`(지금 것·후보) — 무기는 숫자(후보면 지금 무기와 견줘 "값 → 값 ▲▼"), 장신구 후보는
    /// 바뀌는 상태 줄, 그 아래 설명(장신구는 세계 안의 말까지). 칸 고르기에서는 끝에 지금의 상태(장신구가 바꾸는 줄 — 0104).
    pub(super) fn equip_lines(
        &self,
        w: &Window,
        slot: usize,
        focus: Cand,
        picking: bool,
    ) -> Vec<Ln> {
        let s = s();
        let now_stats = self.progress.stats();
        // 벼린 단(0180)은 그 무기를 들었을 때만 — 후보마다 그 무기를 든 능력치로 센다.
        // 옵션(0223 V4)도 든 것의 것만 먹는다 — `inst`가 그 아이템(여벌이면 그것, 아니면 그 바탕의 지금 것)이다.
        let numbers = |id: weapons::Id, inst: Option<u32>| {
            let mut p = self.progress.clone();
            // 멘 무기를 손에 든 것으로 셀 때는 제 보조특성을 빼고(0272 1b — 든 무기의 것은 먹지 않는다). 같은 무기 둘(0290)이면
            // 맞은편의 것이 그대로 멘 채다.
            if p.sub == Some(id) && p.weapon != Some(id) {
                p.sub = None;
            }
            p.weapon = Some(id);
            p.bag.gear.main =
                inst.or_else(|| item_at(Cand::Weapon(id), &p.bag, slot).map(|(i, _)| i));
            let st = p.stats();
            weapon_numbers(id.def(), &st.tune(&self.t), &st)
        };
        let arrow = |ch: Change| match ch {
            Change::Better => ("▲", AMBER),
            Change::Worse => ("▼", WORSE),
            Change::Same => ("", INK),
        };
        let mut lines: Vec<Ln> = Vec::new();
        // 무기 칸 둘(0290): 맨 위에 조합의 별명과 그 조합이 얻는 것 — 후보를 고르는 중이면 끼운 뒤의 것(별명이 바뀌면 "지금 → 그 뒤").
        if slot == 0 || slot == SUB_SLOT {
            let now = Self::title_of(&self.progress, self.weapon);
            let then = if picking {
                let (p, main) = self.progress_with(slot, focus);
                Self::title_of(&p, main)
            } else {
                now.clone()
            };
            if let Some((name, gets)) = then {
                let head = match now.filter(|(n, _)| *n != name) {
                    Some((was, _)) => format!("{} → {name}", fill(s.title_line, &[&was])),
                    None => fill(s.title_line, &[&name]),
                };
                lines.extend(self.pane_wrap(w, &head, AMBER));
                lines.extend(self.pane_wrap(w, &gets, INK));
                lines.push(Ln::Gap);
            }
        }
        // 아이템의 옵션(0223 V4d — 등급의 빛으로, 맨 위에): 이 아이템을 다른 것과 가르는 줄들.
        let inst = self.cand_item(slot, focus);
        let picked = focus;
        let focus = self.base_cand(focus);
        if let Some((_, it)) = inst {
            let ink = rarity_ink(it.rarity);
            for a in it.affixes.iter().flatten() {
                lines.push(Ln::Text(format!("· {}", crate::i18n::affix_line(a)), ink));
            }
            if it.affixes.iter().any(Option::is_some) {
                lines.push(Ln::Gap);
            }
        }
        if let Cand::Weapon(id) = focus {
            // 종류(0272): "한손검 · 순례자의 검" — 종류가 먼저, 그 아래 특성 두 줄. **이 슬롯에서 먹는 줄이 먼저 · 밝게**(1b):
            // 주무기 슬롯 = 주특성, 보조무기 슬롯 = 보조특성 — 다른 슬롯에 두면 얻을 것은 흐리게. 맨손은 종류가 아니다(줄이 없다).
            if let Some((class, main, sub)) = class_text(id, weapon_name(id)) {
                lines.extend(self.pane_wrap(w, &class, INK));
                let (here, there) = if slot == SUB_SLOT {
                    (sub, main)
                } else {
                    (main, sub)
                };
                lines.extend(self.pane_wrap(w, &here, AMBER));
                lines.extend(self.pane_wrap(w, &there, DIM));
                // 주무기 슬롯: 보조무기 슬롯을 비우면 얻는 쥐는 법(0276) — 지금 비어 있으면 밝게.
                if slot != SUB_SLOT {
                    if let Some(b) = bare_text(id) {
                        let empty = self.progress.sub.is_none() && self.progress.shield.is_none();
                        lines.extend(self.pane_wrap(w, &b, if empty { AMBER } else { DIM }));
                    }
                }
                lines.push(Ln::Gap);
            }
            // 견주는 상대는 그 칸에 지금 든 것: 주무기 칸 = 주무기, 부무기 칸 = 부무기(없으면 견줄 것이 없다 — 화살표 없이 값만).
            let (held, held_item) = weapon_in(&self.progress, self.weapon, slot);
            let then = numbers(id, inst.map(|(i, _)| i));
            let now = held.map_or_else(|| then.clone(), |w| numbers(w, held_item));
            for (v, ch) in weapon_compare(&now, &then) {
                let was = now.iter().find(|a| a.line == v.line);
                let (val, col) = match (was, ch.filter(|c| picking && *c != Change::Same)) {
                    (Some(a), Some(c)) => {
                        let (mark, col) = arrow(c);
                        (format!("{} → {} {mark}", a.text, v.text), col)
                    }
                    _ => (v.text.clone(), INK),
                };
                lines.push(Ln::Pair(v.line.name().to_string(), val, col));
            }
            // 주무기 칸: 옵션이 바꾸는 능력치도(0223 V4d — 든 무기의 옵션만 먹는다). 보조무기 칸(0224): 무기를 고르면
            // 든 방패가 내려진다 — 방패의 옵션으로 얻던 것이 줄어드는 줄.
            if picking && (slot == 0 || slot == SUB_SLOT) {
                let then = self.stats_with(slot, picked);
                for (l, v, t) in crate::stats::lines(&now_stats, Some(&then)) {
                    if let Some((t2, ch)) = t.filter(|(_, c)| *c != Change::Same) {
                        let (mark, col) = arrow(ch);
                        let val = format!("{} → {} {mark}", stat_value(l, v), stat_value(l, t2));
                        lines.push(Ln::Pair(stat_name(l).to_string(), val, col));
                    }
                }
            }
        } else if picking {
            // 보조무기 칸(0224)의 방패·비우기도 견준다(방패의 옵션) — 바뀌는 것이 없어도 "바뀌는 것 없음"은 쓰지 않는다.
            let then = self.stats_with(slot, picked);
            let changed: Vec<_> = crate::stats::lines(&now_stats, Some(&then))
                .into_iter()
                .filter_map(|(l, v, t)| t.filter(|(_, c)| *c != Change::Same).map(|t| (l, v, t)))
                .collect();
            // 방패(0223)는 옵션이 없으면 능력치를 바꾸지 않는다 — 부무기처럼 "바뀌는 것 없음"을 쓰지 않는다.
            if changed.is_empty() && slot != SUB_SLOT {
                lines.push(Ln::Text(s.equip_no_change.to_string(), DIM));
            }
            for (l, v, (t2, ch)) in changed {
                let (mark, col) = arrow(ch);
                let val = format!("{} → {} {mark}", stat_value(l, v), stat_value(l, t2));
                lines.push(Ln::Pair(stat_name(l).to_string(), val, col));
            }
        }
        if !lines.is_empty() {
            lines.push(Ln::Gap);
        }
        // 부무기 칸의 비우기(0223)는 장신구의 빈 칸과 다른 말.
        let none_of_kind = (1..=charms::SLOTS).contains(&slot)
            && focus == Cand::Empty
            && !self.progress.owned.is_empty()
            && !self
                .progress
                .owned
                .iter()
                .any(|c| c.kind() == charms::SLOT_KINDS[slot - 1]);
        let desc = if slot == SUB_SLOT && focus == Cand::Empty {
            s.sub_empty_d
        } else if none_of_kind {
            // 장신구는 있지만 이 칸의 종류는 아직 없다(0224).
            s.equip_none_kind
        } else {
            self.cand_desc(focus)
        };
        lines.extend(self.pane_wrap(w, desc, DIM));
        // 보조무기 슬롯을 비우면(0276): 든 무기 종류의 빈 손의 결 — 무엇을 버리고 무엇을 얻는지 견줘 보게.
        if slot == SUB_SLOT && focus == Cand::Empty {
            if let Some(b) = bare_text(self.weapon) {
                lines.push(Ln::Gap);
                lines.extend(self.pane_wrap(w, &b, AMBER));
            }
        }
        // 방패(0223)는 한손 무기일 때만 든다(0297 — 양손 주무기면 후보가 흐리고 끼우지 못한다) — 그 까닭을 알린다. 한손 무기면 그 무기와 무엇을 하나(0281 —
        // 두 트리 · 던지기, 또는 RB가 주된 공격인 종류는 막고 들이받기만: `Id::throws_shield` 한 곳).
        if matches!(focus, Cand::Shield(_)) {
            let line = if !self.weapon.takes_shield() {
                s.shield_idle.to_string()
            } else if self.weapon.throws_shield() {
                s.shield_with_throw.to_string()
            } else {
                fill(s.shield_with_guard, &[rb_name(self.weapon.bolts().0.look)])
            };
            lines.push(Ln::Gap);
            lines.extend(self.pane_wrap(w, &line, AMBER));
        }
        let flavor = match focus {
            Cand::Charm(id) => Some(tr(charms::def(id).flavor)),
            Cand::Garb(id) => Some(tr(crate::garb::def(id).flavor)),
            _ => None,
        };
        if let Some(f) = flavor {
            lines.push(Ln::Gap);
            lines.extend(self.pane_wrap(w, f, FLAVOR));
        }
        if !picking {
            // 상태 = 지금의 수치(레벨·장신구·주운 것이 다 든 값 — 보정이 있는 줄 + 늘 보이는 줄). 0261부터 멈춤 창에 상태 탭이 없어
            // (상태 탭은 화로의 "성장") 여기가 지금의 몸을 보는 곳이다.
            lines.push(Ln::Gap);
            lines.push(Ln::Head(s.equip_status.to_string()));
            for (l, v, _) in crate::stats::lines(&now_stats, None) {
                lines.push(Ln::Pair(stat_name(l).to_string(), stat_value(l, v), INK));
            }
        }
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 0272: 무기는 종류부터 읽힌다 — "한손검 · 순례자의 검", 그 아래 종류의 주특성 한 줄(수는 종류 표의 배에서). 맨손은 종류가 아니다.
    #[test]
    fn a_weapon_reads_class_first_then_its_name_and_its_main_trait() {
        let s = s();
        let (class, main, sub) = class_text(weapons::Id::Hammer, s.weapon_hammer).unwrap();
        assert_eq!(
            sub,
            fill(s.subtrait_line, &[&fill(s.subtrait_hammer, &["15"])])
        );
        assert_eq!(class, format!("{} · {}", s.class_hammer, s.weapon_hammer));
        assert_eq!(main, fill(s.trait_line, &[&fill(s.trait_hammer, &["30"])]));
        let (class, main, _) = class_text(weapons::Id::Staff, s.weapon_staff).unwrap();
        assert!(class.starts_with(s.class_staff) && main.contains("50"));
        // 0286 → 0290: 맨손도 종류 — 종류의 이름이 무기의 이름("맨손")과 같아 한 번만 적는다.
        let (class, _, sub) = class_text(weapons::Id::Fists, s.weapon_fists).unwrap();
        assert_eq!(s.class_monk, s.weapon_fists);
        assert_eq!(class, s.weapon_fists);
        assert_eq!(
            sub,
            fill(s.subtrait_line, &[&fill(s.subtrait_monk, &["5"])])
        );
        for id in weapons::IDS {
            if let Some((class, main, sub)) = class_text(id, weapon_name(id)) {
                assert!(
                    sub.len() > s.subtrait_line.len(),
                    "{id:?} has an off-hand trait"
                );
                assert!(!class.contains('{') && !main.contains('{'), "{id:?}");
                assert!(main.len() > s.trait_line.len(), "{id:?} has a trait");
            }
        }
        // 종류마다 주특성이 다르다(쇠뇌와 활도).
        let traits: Vec<&str> = weapons::CLASSES.iter().map(|c| tr(c.main_trait)).collect();
        for (i, t) in traits.iter().enumerate() {
            assert!(!traits[i + 1..].contains(t), "{t}");
        }
    }

    #[test]
    fn weapon_numbers_read_the_table_and_compare_the_right_way() {
        let t = Tuning::default();
        let none = crate::stats::Stats::default();
        let sword = weapon_numbers(weapons::Id::Sword.def(), &t, &none);
        let hammer = weapon_numbers(weapons::Id::Hammer.def(), &t, &none);
        let line = |v: &[WVal], l: WLine| v.iter().find(|x| x.line == l).unwrap().clone();
        assert_eq!(line(&sword, WLine::Damage).text, "10·10·20");
        assert_eq!(line(&hammer, WLine::Damage).text, "10·10·30");
        // 0274 ④: 같은 수가 셋 넘게 이으면 줄인다(대검의 다섯 타).
        let gs = weapon_numbers(weapons::Id::Greatsword.def(), &t, &none);
        assert_eq!(line(&gs, WLine::Damage).text, "10×3·20·20");
        assert!(line(&hammer, WLine::Speed).score > line(&sword, WLine::Speed).score);
        let cmp = weapon_compare(&sword, &hammer);
        let ch = |l: WLine| cmp.iter().find(|(v, _)| v.line == l).unwrap().1;
        assert_eq!(
            ch(WLine::Damage),
            Some(Change::Better),
            "more damage per hit"
        );
        assert_eq!(
            ch(WLine::Speed),
            Some(Change::Worse),
            "a slower swing is worse"
        );
        // 장신구 피해 +10은 모든 타에.
        assert_eq!(
            line(
                &weapon_numbers(
                    weapons::Id::Sword.def(),
                    &t,
                    &crate::stats::Stats::compute(&[crate::stats::Mods {
                        dmg: 10,
                        ..Default::default()
                    }]),
                ),
                WLine::Damage
            )
            .text,
            "20·20·30"
        );
        // 쇠뇌는 사격 줄 — 근접 줄과는 견주지 않는다. 공격 속도(= 박자, 0077)만은 둘 다 있어 견준다.
        let xbow = weapon_numbers(weapons::Id::Crossbow.def(), &t, &none);
        assert!(xbow.iter().all(|v| v.line != WLine::Damage));
        assert!(weapon_compare(&sword, &xbow)
            .iter()
            .all(|(v, c)| c.is_none() == (v.line != WLine::Speed)));
    }

    #[test]
    fn the_slot_cursor_moves_by_where_the_boxes_sit() {
        // 왼쪽 열 = 주무기(0)·보조무기(5 — 무기 또는 방패, 0224)·덧옷(4 — 0176), 오른쪽 열 = 장신구 1..=3(위에서 아래로).
        // 좌우는 같은 높이로.
        for (left, right) in [(0, 1), (SUB_SLOT, 2), (GARB_SLOT, 3)] {
            assert_eq!(slot_nav(left, 0, 1), right, "right from {left}");
        }
        for (right, left) in [(1, 0), (2, SUB_SLOT), (3, GARB_SLOT)] {
            assert_eq!(slot_nav(right, 0, -1), left, "left from {right}");
        }
        assert_eq!(slot_nav(1, 0, 1), 1, "nothing further right");
        assert_eq!(slot_nav(0, 0, -1), 0);
        assert_eq!(slot_nav(1, -1, 0), 2, "down");
        assert_eq!(slot_nav(3, -1, 0), 1, "down wraps in the charm column");
        assert_eq!(slot_nav(1, 1, 0), 3, "up wraps");
        assert_eq!(slot_nav(0, -1, 0), SUB_SLOT, "down the left column");
        assert_eq!(slot_nav(SUB_SLOT, -1, 0), GARB_SLOT);
        assert_eq!(slot_nav(GARB_SLOT, -1, 0), 0, "wraps");
        assert_eq!(slot_nav(0, 1, 0), GARB_SLOT, "up wraps");
        // 칸은 여섯 다 닿는다.
        let mut seen = [false; SLOTS];
        let mut c = 0;
        seen[c] = true;
        for (up, right) in [(0, 1), (-1, 0), (-1, 0), (0, -1), (1, 0), (1, 0), (1, 0)] {
            c = slot_nav(c, up, right);
            seen[c] = true;
        }
        assert!(seen.iter().all(|&x| x), "{seen:?}");
    }

    /// 0223: 방패 칸의 후보 = 비우기 + 가진 방패.
    /// 0223 V4d: 같은 바탕의 아이템이 둘 이상이면 바탕의 줄(= 지금 낀 것) 아래에 여벌이 선다. 여벌을 끼면(칸이 그것을 가리키면)
    /// 바탕의 줄이 그것이 되고 옛 것이 여벌로 내려간다. 맨손·빈 칸에는 여벌이 없다.
    #[test]
    fn spares_sit_under_their_base_and_the_worn_one_is_the_base_row() {
        use crate::items::{Bag, Base, Item, Rarity, Worn};
        use weapons::Id;
        let mut bag = Bag::default();
        let owned = [Base::Weapon(Id::Sword), Base::Weapon(Id::Hammer)];
        let worn = Worn {
            main: Some(Id::Sword),
            ..Worn::default()
        };
        bag.settle(&owned, &worn);
        let first = bag.gear.main.unwrap();
        let rare = bag.add(crate::items::roll(
            Base::Weapon(Id::Sword),
            Rarity::Rare,
            3,
            5,
        ));
        let list = candidates(0, &[], &[Id::Sword, Id::Hammer], &[], &[]);
        let got = with_spares(list.clone(), &bag, 0);
        assert_eq!(
            got,
            [
                Cand::Weapon(Id::Fists),
                Cand::Weapon(Id::Sword),
                Cand::Item(rare),
                Cand::Weapon(Id::Hammer)
            ]
        );
        assert_eq!(item_at(Cand::Weapon(Id::Sword), &bag, 0).unwrap().0, first);
        assert_eq!(
            item_at(Cand::Item(rare), &bag, 0).unwrap().1.rarity,
            Rarity::Rare
        );
        assert_eq!(
            base_of(Cand::Item(rare), &bag),
            Some(Base::Weapon(Id::Sword))
        );
        assert_eq!(base_of(Cand::Weapon(Id::Fists), &bag), None);
        // 드문 검을 낀다.
        bag.gear.main = Some(rare);
        let got = with_spares(list, &bag, 0);
        assert_eq!(got[1..3], [Cand::Weapon(Id::Sword), Cand::Item(first)]);
        assert_eq!(item_at(Cand::Weapon(Id::Sword), &bag, 0).unwrap().0, rare);
        let _ = Item::plain(Base::Weapon(Id::Sword));
    }

    /// 0224: 방패는 보조무기 칸의 후보다(무기들 뒤) — 방패 칸은 따로 없다.
    #[test]
    fn shields_are_offered_in_the_off_hand_slot_after_the_weapons() {
        use crate::shield::Id;
        // 0286: 맨손(몽크)은 보조무기로 메지 않는다.
        assert_eq!(candidates(SUB_SLOT, &[], &[], &[], &[]), vec![Cand::Empty]);
        assert_eq!(
            candidates(SUB_SLOT, &[], &[], &[], &[Id::Pilgrim]),
            vec![Cand::Empty, Cand::Shield(Id::Pilgrim)]
        );
    }

    /// 0224: 장신구 칸은 제 종류만 내놓는다(목걸이·반지·팔찌) — 다음 것으로 돌리기도 그 종류 안에서.
    #[test]
    fn a_charm_slot_offers_only_its_kind() {
        use crate::charms::{Id as C, Kind, SLOT_KINDS};
        let owned = [C::Shell, C::Ear, C::Hand, C::Cloth, C::Pouch];
        for slot in 1..=charms::SLOTS {
            let list = candidates(slot, &owned, &[], &[], &[]);
            assert_eq!(list[0], Cand::Empty);
            for c in &list[1..] {
                let Cand::Charm(id) = c else { panic!("{c:?}") };
                assert_eq!(id.kind(), SLOT_KINDS[slot - 1], "{id:?} in slot {slot}");
            }
        }
        assert_eq!(SLOT_KINDS[2], Kind::Bracelet);
        let worn = [None, None, Some(C::Shell)];
        assert_eq!(next_charm(&owned, &worn, 2, 1), Some(C::Cloth));
        assert_eq!(next_charm(&owned, &worn, 1, 1), Some(C::Hand));
        // 다른 칸을 가리켜도 제 칸에 끼워진다.
        assert_eq!(
            wear([None; 3], 0, Some(C::Shell)),
            [None, None, Some(C::Shell)]
        );
    }

    /// 0223 → 0286 → 0290: 부무기 칸의 후보 = 비우기 + 가진 무기(주무기도 — 고르면 맞바꾼다). 0290부터 맨손도 보조무기다(빈 칸과
    /// 다르다 — 바꿔 들어 맨손으로 싸운다): 칸에 든 맨손은 "착용 중"이고, 주무기 칸의 맨손은 그대로 "아무것도 안 든 손"이다.
    #[test]
    fn fists_are_an_off_hand_weapon_unlike_an_empty_slot() {
        use weapons::Id;
        let got = candidates(
            SUB_SLOT,
            &[],
            &[Id::Sword, Id::Fists, Id::Crossbow],
            &[],
            &[],
        );
        assert_eq!(
            got,
            vec![
                Cand::Empty,
                Cand::Weapon(Id::Sword),
                Cand::Weapon(Id::Crossbow),
                Cand::Weapon(Id::Fists)
            ]
        );
        assert!(wears_in(SUB_SLOT, Cand::Weapon(Id::Fists)));
        assert!(!wears_in(0, Cand::Weapon(Id::Fists)) && !wears_in(SUB_SLOT, Cand::Empty));
        // 검을 든 채 보조무기 칸에 맨손: 이 칸에만(맞바꾸지 않는다), 바꿔 든 뒤 주무기 칸에서 검을 고르면 맨손은 빈 칸으로.
        let mut p = crate::save::Progress::default();
        (p.weapon, p.weapons) = (Some(Id::Sword), vec![Id::Sword]);
        p.settle_items();
        assert_eq!(
            put_weapon(&mut p, Id::Sword, SUB_SLOT, Id::Fists, None),
            (Id::Sword, false)
        );
        assert_eq!(p.sub, Some(Id::Fists));
        let here = slot_now_of(&p, Id::Sword, SUB_SLOT);
        assert_eq!(pick_mark(&p, Id::Sword, SUB_SLOT, here, here), Mark::Worn);
        assert_eq!(
            pick_mark(
                &p,
                Id::Sword,
                0,
                Cand::Weapon(Id::Sword),
                Cand::Weapon(Id::Fists)
            ),
            Mark::Slot(SUB_SLOT)
        );
        assert_eq!(
            put_weapon(&mut p, Id::Sword, 0, Id::Fists, None),
            (Id::Fists, true)
        );
        assert_eq!(p.sub, Some(Id::Sword));
        let item = item_at(Cand::Weapon(Id::Sword), &p.bag, 0).map(|(i, _)| i);
        assert_eq!(
            put_weapon(&mut p, Id::Fists, 0, Id::Sword, item),
            (Id::Sword, true)
        );
        assert_eq!(p.sub, None, "the main slot's bare hands are no off-hand");
    }

    /// 0224: 장신구는 제 종류의 칸에만 낀다 — 같은 종류의 다른 것을 끼면 그 칸의 것이 바뀌고, 다른 칸은 그대로다.
    #[test]
    fn wearing_a_charm_takes_its_own_kinds_slot() {
        // 껍질 = 팔찌(칸 3), 귀 = 목걸이(칸 1).
        let worn = [Some(Charm::Ear), None, Some(Charm::Shell)];
        assert_eq!(
            wear(worn, 2, Some(Charm::Cloth)),
            [Some(Charm::Ear), None, Some(Charm::Cloth)],
            "the cloth replaces the shell: both are bracelets"
        );
        assert_eq!(
            wear(worn, 1, Some(Charm::Hand)),
            [Some(Charm::Ear), Some(Charm::Hand), Some(Charm::Shell)]
        );
        assert_eq!(wear(worn, 0, None), [None, None, Some(Charm::Shell)]);
    }

    #[test]
    fn slots_list_what_you_own_and_the_cursor_opens_on_what_is_worn() {
        // 무기 칸: 맨손이 맨 위, 든 것도 목록에 있고 커서가 거기서 시작한다.
        let held = Cand::Weapon(weapons::Id::Staff);
        let weapons = candidates(0, &[], &weapons::IDS, &[], &[]);
        assert_eq!(weapons.len(), weapons::IDS.len());
        assert_eq!(
            weapons[0],
            Cand::Weapon(weapons::Id::Fists),
            "bare hands first"
        );
        assert_eq!(
            weapons[pick_start(&weapons, held)],
            held,
            "the cursor starts on it"
        );
        // 0117: 무기 칸은 가진 것만(맨손·검 + 얻은 것).
        let earned = candidates(0, &[], &[weapons::Id::Sword, weapons::Id::Hammer], &[], &[]);
        assert_eq!(
            earned,
            vec![
                Cand::Weapon(weapons::Id::Fists),
                Cand::Weapon(weapons::Id::Sword),
                Cand::Weapon(weapons::Id::Hammer)
            ]
        );
        // 장신구 칸(사장 2026-11-07): 빈 칸 + 가진 것, 낀 것도 목록에 있고 커서가 거기.
        // 0224: 그 칸의 종류만 — 칸 1 = 목걸이(물 받는 항아리 · 종지기의 귀 — 표 순서).
        let owned = [Charm::Ear, Charm::Shell, Charm::Jar];
        let list = candidates(1, &owned, &[], &[], &[]);
        assert_eq!(
            list,
            vec![
                Cand::Empty,
                Cand::Charm(Charm::Ear),
                Cand::Charm(Charm::Jar)
            ],
            "empty first, then owned of that kind in table order"
        );
        assert_eq!(
            list[pick_start(&list, Cand::Charm(Charm::Ear))],
            Cand::Charm(Charm::Ear)
        );
        assert_eq!(list[pick_start(&list, Cand::Empty)], Cand::Empty);
        // 빈 칸·맨손은 커서만(0085) — "착용 중"은 낀 물건에만.
        assert!(
            !wears_something(Cand::Empty) && !wears_something(Cand::Weapon(weapons::Id::Fists))
        );
        assert!(wears_something(Cand::Charm(Charm::Ear)) && wears_something(held));
        // 장신구가 없고 칸이 비었으면 바꿀 것이 없다 — 못 얻은 것은 장비 창에 없다(도감 몫).
        assert!(!has_choice(&candidates(1, &[], &[], &[], &[]), Cand::Empty));
        assert!(has_choice(&list, Cand::Empty));
    }

    /// 0297(사장 "양손무기는, 방패와 같이 장착 조차 할수없어야지"): 양손 주무기를 쥐면 든 방패는 가방으로(칸만 빈다 — 아이템은
    /// 가방에), 한손 무기로 바꿀 때는 그대로. 양손 주무기 동안 보조무기 칸의 방패 후보는 잠긴 표지(흐린 줄), 한손이면 아니다.
    /// 그 뒤 빈 손의 결은 죽은 방패에 지지 않는다(전에는 쓰지도 못할 방패가 "든 것"으로 세어 결까지 껐다).
    #[test]
    fn a_two_handed_main_weapon_sends_the_shield_to_the_bag_and_locks_it() {
        use crate::shield::Id as S;
        use weapons::Id;
        let mut p = crate::save::Progress::default();
        (p.weapon, p.weapons) = (Some(Id::Sword), vec![Id::Sword, Id::Hammer, Id::Greatsword]);
        p.shields = vec![S::Pilgrim];
        p.shield = Some(S::Pilgrim);
        p.settle_items();
        let shield_item = p.bag.gear.shield;
        assert!(shield_item.is_some());
        put_weapon(&mut p, Id::Sword, 0, Id::Hammer, None);
        assert_eq!(p.shield, Some(S::Pilgrim), "one-handed: the shield stays");
        put_weapon(&mut p, Id::Hammer, 0, Id::Greatsword, None);
        assert_eq!(
            (p.shield, p.bag.gear.shield),
            (None, None),
            "two-handed: off"
        );
        assert!(
            p.bag.get(shield_item.unwrap()).is_some(),
            "still in the bag"
        );
        assert!(p.open_hand());
        let here = slot_now_of(&p, Id::Greatsword, SUB_SLOT);
        let shield = Cand::Shield(S::Pilgrim);
        assert_eq!(
            pick_mark(&p, Id::Greatsword, SUB_SLOT, here, shield),
            Mark::Locked
        );
        assert_ne!(
            pick_mark(&p, Id::Sword, SUB_SLOT, here, shield),
            Mark::Locked
        );
        assert!(
            !shield_locked(Id::Fists, SUB_SLOT, shield),
            "bare hands take it"
        );
        // 빈 손의 결: 기록이 말하는 열린 손 그대로 — 양손 대검의 결이 선다.
        let mut w = crate::world::World::new("test", 20.0);
        w.set_weapon(Id::Greatsword);
        w.set_shield(p.shield);
        w.set_open_hand(p.open_hand());
        assert!(
            w.bare().is_some(),
            "the open hand is not lost to a dead shield"
        );
    }

    /// 0297: 옛 기록의 양손 주무기 + 방패는 읽을 때(`settle_items`) 방패를 내린다 — 키의 뜻은 그대로, 방패는 가방에.
    #[test]
    fn an_old_record_with_a_two_handed_weapon_and_a_shield_settles_the_shield_off() {
        use crate::shield::Id as S;
        use weapons::Id;
        let old = "weapon=greatsword\nweapons=greatsword\nshields=pilgrim\nshield.worn=pilgrim\n";
        let back = crate::save::Progress::from_record(crate::save::Record::parse(old));
        assert_eq!(back.shield, None);
        assert_eq!(back.shields, vec![S::Pilgrim], "still owned");
        assert_eq!(back.weapon, Some(Id::Greatsword));
    }
}

#[cfg(test)]
mod pane_tests {
    use super::*;

    #[test]
    fn the_description_pane_scrolls_only_when_asked_and_stays_in_range() {
        // 손대지 않으면 그대로(저절로 흐르지 않는다).
        assert_eq!(pane_step(0.0, 0.0, 1.0 / 60.0, 0, 0.0, 3), 0.0);
        // 스틱 아래(−y) = 아래 줄로, 1초면 여섯 줄 — 그러나 넘친 줄 수까지만.
        assert_eq!(pane_step(0.0, -1.0, 1.0, 0, 0.0, 3), 3.0);
        assert_eq!(
            pane_step(2.0, 1.0, 1.0, 0, 0.0, 3),
            0.0,
            "up stops at the top"
        );
        // 휠 한 칸 = 한 줄, 끌기는 줄 수.
        assert_eq!(pane_step(0.0, 0.0, 0.0, 1, 0.0, 3), 1.0);
        assert_eq!(pane_step(1.0, 0.0, 0.0, 0, 1.5, 3), 2.5);
        // 넘치지 않으면(0줄) 움직이지 않는다.
        assert_eq!(pane_step(0.0, -1.0, 1.0, 2, 4.0, 0), 0.0);
    }

    /// 0278 R22: 장비 탭의 표지는 그리기 밖에서 — 무기 칸 둘은 다른 칸에 든 무기에 그 칸의 이름(고르면 맞바뀐다), 지금 든 것은
    /// "착용 중", 맨손 · 빈 칸은 표지가 없다. 머리의 상태 줄도 같은 규칙(후보 목록이 열렸을 때만).
    #[test]
    fn the_equip_view_marks_worn_and_the_other_weapon_slot_and_nothing_for_fists() {
        use weapons::Id;
        let mut p = crate::save::Progress::default();
        p.sub = Some(Id::Hammer);
        let main = candidates(0, &[], &[Id::Sword, Id::Hammer], &[], &[]);
        let v = EquipView::build(&p, Id::Sword, 0, Some((0, &main)), 2);
        let marks: Vec<Mark> = v.rows.as_ref().unwrap().iter().map(|r| r.mark).collect();
        assert_eq!(marks, [Mark::None, Mark::Worn, Mark::Slot(SUB_SLOT)]);
        // 커서는 망치(보조무기 칸에 든 것) — 머리에는 칸 이름을 쓰지 않는다(그건 줄의 표지뿐).
        assert_eq!(
            (v.slot, v.focus, v.state),
            (0, Cand::Weapon(Id::Hammer), Mark::None)
        );
        let v = EquipView::build(&p, Id::Sword, 0, Some((0, &main)), 1);
        assert_eq!(v.state, Mark::Worn);
        // 보조무기 칸: 비우기 — 표지 없음, 검(주무기 칸에 든 것) · 망치(지금 것). 맨손은 없다(0286).
        let sub = candidates(SUB_SLOT, &[], &[Id::Sword, Id::Hammer], &[], &[]);
        let v = EquipView::build(&p, Id::Sword, 0, Some((SUB_SLOT, &sub)), 0);
        let mark = |c: Cand| {
            v.rows
                .as_ref()
                .unwrap()
                .iter()
                .find(|r| r.cand == c)
                .unwrap()
                .mark
        };
        assert_eq!(mark(Cand::Empty), Mark::None);
        assert!(!sub.contains(&Cand::Weapon(Id::Fists)));
        assert_eq!(mark(Cand::Weapon(Id::Sword)), Mark::Slot(0));
        assert_eq!(mark(Cand::Weapon(Id::Hammer)), Mark::Worn);
        assert_eq!(v.here, Cand::Weapon(Id::Hammer));
        // 맨손을 든 판: 보조무기 칸의 줄에는 표지가 없다.
        let p0 = crate::save::Progress::default();
        let v = EquipView::build(&p0, Id::Fists, 0, Some((SUB_SLOT, &sub)), 0);
        assert!(v.rows.unwrap().iter().all(|r| r.mark == Mark::None));
        // 목록이 닫혔으면 머리의 상태 줄은 비고, 줄도 없다 — 칸의 지금 것을 본다.
        let v = EquipView::build(&p, Id::Sword, SUB_SLOT, None, 0);
        assert_eq!(
            (v.focus, v.state, v.rows),
            (Cand::Weapon(Id::Hammer), Mark::None, None)
        );
    }

    /// 0278 R22: 여벌은 머리에 "여벌", 이름 · 그림은 바탕의 것, 등급은 그 아이템의 것 — 줄의 표지는 없다(바탕 줄이 "착용 중").
    /// 벼린 단은 바탕이 무기일 때만.
    #[test]
    fn a_spare_reads_as_spare_with_its_base_and_its_own_rarity() {
        use crate::items::{Base, Rarity, Worn};
        use weapons::Id;
        let mut p = crate::save::Progress::default();
        p.bag.settle(
            &[Base::Weapon(Id::Sword)],
            &Worn {
                main: Some(Id::Sword),
                ..Worn::default()
            },
        );
        let rare = p.bag.add(crate::items::roll(
            Base::Weapon(Id::Sword),
            Rarity::Rare,
            3,
            5,
        ));
        p.forged = crate::forge::Forged::default();
        let list = with_spares(candidates(0, &[], &[Id::Sword], &[], &[]), &p.bag, 0);
        assert_eq!(list[2], Cand::Item(rare));
        let v = EquipView::build(&p, Id::Sword, 0, Some((0, &list)), 2);
        assert_eq!((v.state, v.base), (Mark::Spare, Cand::Weapon(Id::Sword)));
        assert_eq!(
            v.item.map(|(i, it)| (i, it.rarity)),
            Some((rare, Rarity::Rare))
        );
        let rows = v.rows.unwrap();
        assert_eq!(
            rows.iter().map(|r| r.mark).collect::<Vec<_>>(),
            [Mark::None, Mark::Worn, Mark::None]
        );
        assert_eq!(rows[2].base, Cand::Weapon(Id::Sword));
        assert_eq!(rows[2].rarity, Some(Rarity::Rare));
        assert_eq!(rows[1].rarity, Some(Rarity::Plain));
        assert_eq!(rows[0].rarity, None);
        assert_eq!(v.forged, 0);
    }

    /// 0290(사장 "주무기 보조무기 둘다 단검으로 할수 있는거지" · "같은무기 둘은 원칙적으로 안되는건가..? 예외를 두긴 싫어서.."):
    /// 같은 무기 둘 — 그 바탕을 두 자루 가졌으면 주무기와 보조무기에 따로 든다. 고른 아이템이 맞은편 칸의 바로 그것이면 두 칸이
    /// 맞바뀌고(표지 = 그 칸의 이름), 아니면 이 칸에만 든다. 한 자루뿐이면 같은 무기 둘은 서지 않는다(기록을 맞출 때 비운다).
    #[test]
    fn the_same_weapon_twice_takes_two_items_and_a_worn_one_swaps() {
        use crate::items::{Base, Rarity, Worn};
        use weapons::Id;
        for w in weapons::IDS.into_iter().filter(|w| *w != Id::Fists) {
            let mut p = crate::save::Progress::default();
            (p.weapon, p.weapons) = (Some(w), vec![w, Id::Hammer]);
            p.settle_items();
            let a = p.bag.gear.main.unwrap();
            let b = p
                .bag
                .add(crate::items::roll(Base::Weapon(w), Rarity::Rare, 3, 7));
            let c = p.bag.add(crate::items::Item::plain(Base::Weapon(w)));
            // 보조무기 칸: 주무기의 것(a)은 "주무기" — 고르면 맞바뀐다. 다른 것(b · c)은 여벌 — 고르면 같은 무기 둘.
            let list = with_spares(
                candidates(SUB_SLOT, &[], &p.weapons, &[], &[]),
                &p.bag,
                SUB_SLOT,
            );
            let here = slot_now_of(&p, w, SUB_SLOT);
            assert!(
                list.contains(&Cand::Weapon(w)) && list.contains(&Cand::Item(b)),
                "{w:?}"
            );
            assert_eq!(
                pick_mark(&p, w, SUB_SLOT, here, Cand::Weapon(w)),
                Mark::Slot(0)
            );
            assert_eq!(pick_mark(&p, w, SUB_SLOT, here, Cand::Item(b)), Mark::None);
            assert_eq!(put_weapon(&mut p, w, SUB_SLOT, w, Some(b)), (w, false));
            p.settle_items();
            assert_eq!(
                (p.weapon, p.sub),
                (Some(w), Some(w)),
                "{w:?}: the same weapon twice"
            );
            assert_eq!((p.bag.gear.main, p.bag.gear.sub), (Some(a), Some(b)));
            // 주무기 칸: 보조무기의 것(b)은 "보조무기" — 고르면 두 아이템이 맞바뀐다(무기는 그대로 둘 다 w).
            let list = with_spares(candidates(0, &[], &p.weapons, &[], &[]), &p.bag, 0);
            assert!(list.contains(&Cand::Item(b)) && list.contains(&Cand::Item(c)));
            let here = slot_now_of(&p, w, 0);
            assert_eq!(
                pick_mark(&p, w, 0, here, Cand::Item(b)),
                Mark::Slot(SUB_SLOT)
            );
            assert_eq!(pick_mark(&p, w, 0, here, Cand::Item(c)), Mark::None);
            assert_eq!(put_weapon(&mut p, w, 0, w, Some(b)), (w, true));
            p.settle_items();
            assert_eq!(
                (p.bag.gear.main, p.bag.gear.sub),
                (Some(b), Some(a)),
                "{w:?}: swapped"
            );
            // 셋째 것(c)을 주무기 칸에: 보조무기(a)는 그대로.
            assert_eq!(put_weapon(&mut p, w, 0, w, Some(c)), (w, false));
            p.settle_items();
            assert_eq!((p.bag.gear.main, p.bag.gear.sub), (Some(c), Some(a)));
            // 다른 무기의 바탕 줄은 그대로 맞바꾸지 않고 이 칸에만(망치를 보조무기로 — 같은 무기 둘이 풀린다).
            assert_eq!(
                put_weapon(&mut p, w, SUB_SLOT, Id::Hammer, None),
                (w, false)
            );
            assert_eq!(p.sub, Some(Id::Hammer));
            // 한 자루뿐이면 같은 무기 둘은 서지 않는다.
            let mut one = crate::save::Progress::default();
            (one.weapon, one.sub, one.weapons) = (Some(w), Some(w), vec![w]);
            one.settle_items();
            assert_eq!(one.sub, None, "{w:?}: one item cannot be worn twice");
        }
        // 다른 무기 사이는 0223 그대로: 보조무기 칸에서 주무기의 바탕 줄을 고르면 맞바뀐다.
        let mut p = crate::save::Progress::default();
        (p.weapon, p.sub) = (Some(Id::Sword), Some(Id::Hammer));
        p.weapons = vec![Id::Sword, Id::Hammer];
        p.settle_items();
        let item = item_at(Cand::Weapon(Id::Sword), &p.bag, SUB_SLOT).map(|(i, _)| i);
        assert_eq!(item, p.bag.gear.main);
        assert_eq!(
            put_weapon(&mut p, Id::Sword, SUB_SLOT, Id::Sword, item),
            (Id::Hammer, true)
        );
        assert_eq!((p.weapon, p.sub), (Some(Id::Hammer), Some(Id::Sword)));
        let _ = Worn::default();
    }

    /// 0278 R22: 장신구가 낀 칸은 한 곳에서 찾는다(머리의 상태 줄 · 후보 줄의 표지) — 칸 번호는 장비 칸(1..=3).
    #[test]
    fn a_charm_reads_the_slot_it_sits_in_from_one_place() {
        let worn = [None, Some(Charm::Hand), Some(Charm::Shell)];
        assert_eq!(charm_slot(&worn, Charm::Hand), Some(2));
        assert_eq!(charm_slot(&worn, Charm::Shell), Some(3));
        assert_eq!(charm_slot(&worn, Charm::Ear), None);
        let mut p = crate::save::Progress::default();
        p.worn = worn;
        // 지금 칸에 든 것은 "착용 중", 다른 칸에 든 것은 그 칸의 이름.
        let here = Cand::Charm(Charm::Hand);
        assert_eq!(pick_mark(&p, weapons::Id::Sword, 2, here, here), Mark::Worn);
        assert_eq!(
            pick_mark(&p, weapons::Id::Sword, 2, here, Cand::Charm(Charm::Shell)),
            Mark::Slot(3)
        );
        assert_eq!(
            pick_mark(&p, weapons::Id::Sword, 2, here, Cand::Empty),
            Mark::None
        );
        assert_eq!(Mark::Slot(3).text(), slot_name(3));
        assert_eq!(Mark::Worn.ink(), AMBER);
    }

    /// 0278 R22: 후보 목록의 판은 몸 안에 — 왼쪽 열의 칸은 오른쪽에, 장신구 칸은 왼쪽에 서고, 줄이 많으면 `PICK_ROWS`줄 높이에서 멈춘다.
    #[test]
    fn the_pick_panel_stands_beside_its_box_and_stays_in_the_body() {
        let u = 2.0;
        let room = PickRoom {
            left: 10.0,
            right: 10.0 + tabs::LEFT_W * u,
            top: 20.0,
            bottom: 20.0 + 200.0 * u,
            body: 200.0 * u,
            u,
        };
        let inside = |r: Rect| {
            r.x >= room.left
                && r.x + r.w <= room.right + 0.5
                && r.y >= room.top
                && r.y + r.h <= room.bottom + 0.5
        };
        let b = Rect::new(30.0, 60.0, 68.0, 68.0);
        let p = pick_panel(b, true, (50.0, 10.0, 24.0), 3, room);
        assert!(p.x >= b.x + b.w && inside(p));
        assert_eq!(p.w, PICK_W * u);
        assert_eq!(p.h, 24.0 * 3.0 + u * 8.0);
        // 장신구 칸(오른쪽 열): 칸의 왼쪽, 칸 아래쪽이면 몸 안으로 올린다.
        let b = Rect::new(room.right - 80.0, room.bottom - 40.0, 68.0, 68.0);
        let p = pick_panel(b, false, (50.0, 10.0, 24.0), 40, room);
        assert!(p.x + p.w <= b.x && inside(p));
        assert_eq!(p.h, 24.0 * PICK_ROWS as f32 + u * 8.0);
        // 아주 긴 줄도 왼쪽 칸을 넘지 않는다.
        let p = pick_panel(b, false, (5000.0, 10.0, 24.0), 1, room);
        assert_eq!(p.w, (tabs::LEFT_W - 4.0) * u);
        assert!(inside(p));
    }
}
