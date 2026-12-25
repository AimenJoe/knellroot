//! 상인의 창(0064 M4 → 0164 화로의 가게 탭 → 0291 상인)과 결과 창(0060) — 줄 표 + 고름(0066). 화로의 벼리기 탭(0180)은 0308에서 걷었다.
//! 핵 고르기는 0105에서 걷었다.
use super::equip::FLAVOR;
use super::menu::{Menu, Out};
use super::tabs::{Ln, PaneHead, HEAD_H};
use super::*;

/// 가게 물건의 이름.
pub(super) fn ware_name(w: crate::growth::Ware) -> &'static str {
    match w {
        crate::growth::Ware::Charm(id) => tr(crate::charms::def(id).name),
        crate::growth::Ware::Oil => s().shop_oil,
    }
}

/// 창의 한 줄(0291): 상인의 창 = 진열(늘 같은 것 — `growth::shelf`의 자리) 뒤에 그 지역의 짐(기록 `stock`의 자리).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum ShopRow {
    Ware(usize),
    /// 상인의 짐(0291 — `Progress::stock`의 자리).
    Stock(usize),
}

/// 상인의 줄 차례(순수, 0291): 진열 `shelf`개 → 이 지역의 짐(`stock` = 기록의 자리들).
/// 진열을 맨 앞에 두는 까닭: 앞의 줄(살 것)은 자리 = `wares`의 자리라 고름이 그대로 산다.
pub(super) fn shop_rows(shelf: usize, stock: &[usize]) -> Vec<ShopRow> {
    (0..shelf)
        .map(ShopRow::Ware)
        .chain(stock.iter().map(|&k| ShopRow::Stock(k)))
        .collect()
}

impl App {
    /// 상인의 창의 줄(0291).
    pub(super) fn shop_list(&self) -> Vec<ShopRow> {
        let shelf = crate::growth::shelf(&self.progress.owned, &self.progress.growth);
        shop_rows(shelf.len(), &self.stock_here())
    }

    /// 이 지역의 상인의 짐(기록 `stock`의 자리들).
    pub(super) fn stock_here(&self) -> Vec<usize> {
        let here = self.this_run.stage as u8;
        (0..self.progress.stock.len())
            .filter(|&k| self.progress.stock[k].region == here)
            .collect()
    }

    /// 상인에게 말을 걸었다(0291): 이 지역의 짐이 아직 없으면 푼다(쉬면 비워진다 — `restock`), 그리고 사는 창을 연다.
    pub(super) fn open_merchant(&mut self) {
        let stage = self.this_run.stage;
        if stage < crate::stage::REGIONS && self.stock_here().is_empty() {
            let p = &self.progress;
            let pool = crate::drops::pool(stage, |r, g| p.beaten(r, g));
            let seed = self.loot_seed(9, stage) ^ ((p.play as u64) << 24);
            let wares = crate::merchant::roll_stock(stage, &pool, seed);
            self.progress
                .stock
                .extend(wares.into_iter().map(|item| crate::merchant::Ware {
                    region: stage as u8,
                    sold: false,
                    item,
                }));
            self.persist();
        }
        self.show(Go::Open(Scene::Shop));
        self.menu.cursor = 0;
    }

    /// 쉬었다(0291): 상인의 짐을 모두 거둔다 — 다음에 만나면 새로 푼다.
    pub(super) fn restock(&mut self) {
        self.progress.stock.clear();
    }

    /// 짐을 산다(0291 — 묻는 창의 답): 잔불을 내고 가방에. 처음 얻는 바탕이면 얻는 길과 같은 알림(`take_item`).
    pub(super) fn buy_stock(&mut self, k: usize) {
        let s = s();
        let Some(ware) = self.progress.stock.get(k).copied().filter(|w| !w.sold) else {
            self.snd(crate::sfx::Id::Deny);
            return;
        };
        let price = crate::merchant::price(&ware.item);
        if self.world.embers() < price {
            self.notice.toast = Some((s.shop_poor.to_string(), 1.6));
            self.snd(crate::sfx::Id::Deny);
            return;
        }
        if self.progress.bag.full() {
            self.notice.toast = Some((s.bag_full.to_string(), 1.6));
            self.snd(crate::sfx::Id::Deny);
            return;
        }
        let paid = self.world.spend(price);
        debug_assert!(paid);
        self.progress.embers = self.world.embers();
        self.progress.stock[k].sold = true;
        self.snd(crate::sfx::Id::Buy);
        self.take_item(ware.item);
        self.persist();
    }

    /// 가방의 아이템 이름(등급 말 + 바탕 이름 — 0223 V4).
    pub(super) fn item_name(&self, id: u32) -> String {
        use crate::items::Base;
        let Some(it) = self.progress.bag.get(id) else {
            return String::new();
        };
        let name = match it.base {
            Base::Weapon(w) => weapon_name(w),
            Base::Shield(sh) => tr(sh.def().name),
            Base::Charm(c) => tr(crate::charms::def(c).name),
            Base::Garb(g) => tr(crate::garb::def(g).name),
        };
        crate::i18n::item_label(it.rarity, name)
    }

    /// 여벌을 잔불로 바꾼다(묻는 창의 답 — 0223 V4): 가방에서 빼고 그 값만큼 잔불.
    pub(super) fn salvage_item(&mut self, id: u32) {
        if !self.progress.bag.loose().contains(&id) {
            self.snd(crate::sfx::Id::Deny);
            return;
        }
        let name = self.item_name(id);
        let Some(it) = self.progress.bag.remove(id) else {
            return;
        };
        // 그 바탕의 마지막 하나였으면 가진 바탕에서도 뺀다(0266).
        self.progress.part_with(it.base);
        let n = it.salvage();
        self.world.earn(n);
        self.progress.embers = self.world.embers();
        self.snd(crate::sfx::Id::Recall);
        self.notice.toast = Some((
            fill(s().toast_salvaged, &[&name, &n.to_string()]),
            TOAST_TIME,
        ));
        self.persist();
    }

    /// 상인의 창의 줄(0291): 이름 … 값(모자라면 흐리게), 이미 산 것(흐리게 · "샀다" — `growth::shelf`), 짐(등급 말 + 이름 … 값).
    /// 닫는 줄은 없다 — 창을 닫으면 떠난다(0164).
    pub(super) fn shop_menu(&self) -> Menu {
        let s = s();
        let shelf = crate::growth::shelf(&self.progress.owned, &self.progress.growth);
        let have = self.world.embers();
        let rows: Vec<ui::Row> = self
            .shop_list()
            .into_iter()
            .map(|r| match r {
                ShopRow::Ware(i) => {
                    let (w, price, sold) = shelf[i];
                    if sold {
                        ui::Row::value(ware_name(w), s.shop_sold).dimmed(true)
                    } else {
                        ui::Row::value(ware_name(w), fill(s.shop_item, &[&price.to_string()]))
                            .dimmed(have < price)
                    }
                }
                ShopRow::Stock(k) => {
                    // 줄은 바탕 이름만(0291 — 등급 말까지면 영어 줄이 잘렸다): 등급은 오른쪽 머리의 갈래 줄과 옵션의 빛이 말한다.
                    let ware = self.progress.stock[k];
                    let name = Self::base_name(&ware.item);
                    if ware.sold {
                        ui::Row::value(name, s.shop_sold).dimmed(true)
                    } else {
                        let price = crate::merchant::price(&ware.item);
                        ui::Row::value(name, fill(s.shop_item, &[&price.to_string()]))
                            .dimmed(have < price)
                    }
                }
            })
            .collect();
        // 두 걸음(사장 2026-12-05): 줄을 누르면 고르기만 — 오른쪽 설명을 읽고, 다시 누르면 묻는 창.
        Menu {
            two_step: true,
            ..Menu::new(s.hearth_shop, tabs::LEFT_W, rows)
        }
    }

    /// 상인의 창 그림(0164 → 0291): 왼쪽 줄(살 것 · 산 것 · 짐), 오른쪽에 고른 것 — 도는 그림 · 이름 · 갈래 · 할 수 있나 ·
    /// 하는 일(장신구는 세계 안의 말까지, 짐은 옵션).
    pub(super) fn draw_shop(&mut self, f: &Frame, scene: Scene) {
        let m = self.shop_menu();
        let w = self.draw_tab_window(f, scene);
        self.draw_left_list(&w, &m.rows, 0.0);
        let list = self.shop_list();
        let Some(&row) = list.get(self.menu.cursor.min(list.len().saturating_sub(1))) else {
            return;
        };
        let lines = match row {
            ShopRow::Ware(i) => self.ware_pane(&w, i),
            ShopRow::Stock(k) => self.stock_pane(&w, k),
        };
        self.draw_pane(&w, HEAD_H, &lines);
        let s = s();
        let yes = s.ask_buy_yes;
        let right = w.panel.x + w.panel.w;
        self.tab_foot(
            f,
            &w,
            scene,
            right,
            &[(Act::Choose, s.verb_choose), (Act::Confirm, yes)],
        );
    }

    /// 진열의 물건: 머리(그림 · 이름 · 갈래와 값 · 살 수 있나) + 하는 일.
    fn ware_pane(&mut self, w: &super::frame::Window, i: usize) -> Vec<Ln> {
        let s = s();
        let shelf = crate::growth::shelf(&self.progress.owned, &self.progress.growth);
        let have = self.world.embers();
        let (ware, price, sold) = shelf[i];
        let (kind, desc, flavor, item) = match ware {
            crate::growth::Ware::Charm(id) => {
                let d = crate::charms::def(id);
                (
                    s.codex_tab_charms,
                    tr(d.desc),
                    Some(tr(d.flavor)),
                    Some(crate::item_view::Item::Charm(id)),
                )
            }
            crate::growth::Ware::Oil => (s.stat_flask, s.shop_oil_d, None, None),
        };
        let icon = self.draw_pane_head(
            w,
            &PaneHead {
                name: ware_name(ware),
                gold: sold,
                kind: fill(s.shop_kind, &[kind, &price.to_string()]),
                state: buy_state(sold, have >= price),
                icon: item.is_some(),
            },
        );
        if let Some(item) = item {
            self.draw_pane_item(item, icon);
        }
        let mut lines = self.pane_wrap(w, desc, DIM);
        if let Some(fl) = flavor {
            lines.push(Ln::Gap);
            lines.extend(self.pane_wrap(w, fl, FLAVOR));
        }
        lines
    }

    /// 상인의 짐(0291): 머리(그림 · 바탕 이름 · 등급과 칸 · 값 · 살 수 있나) + 옵션 줄(등급의 빛) + 바탕의 설명(장신구 · 덧옷은 세계 안의 말).
    fn stock_pane(&mut self, w: &super::frame::Window, k: usize) -> Vec<Ln> {
        use crate::items::Base;
        let s = s();
        let ware = self.progress.stock[k];
        let it = ware.item;
        let price = crate::merchant::price(&it);
        let (kind, desc, flavor): (&str, &str, Option<&str>) = match it.base {
            Base::Weapon(wp) => (s.menu_weapon, tr(wp.def().desc), None),
            Base::Shield(id) => (s.menu_shield, tr(id.def().desc), None),
            Base::Charm(c) => {
                let d = crate::charms::def(c);
                (s.codex_tab_charms, tr(d.desc), Some(tr(d.flavor)))
            }
            Base::Garb(g) => {
                let d = crate::garb::def(g);
                (s.codex_tab_garb, tr(d.desc), Some(tr(d.flavor)))
            }
        };
        let view = crate::item_view::of_base(it.base);
        let icon = self.draw_pane_head(
            w,
            &PaneHead {
                name: Self::base_name(&it),
                gold: ware.sold,
                // 값은 왼쪽 줄이 말한다 — 머리는 등급과 갈래(영어 "Uncommon · Garments · 90 embers"가 잘렸다).
                kind: crate::i18n::with_rarity(Some(it.rarity), kind),
                state: buy_state(ware.sold, self.world.embers() >= price),
                icon: view.is_some(),
            },
        );
        if let Some(v) = view {
            self.draw_pane_item(v, icon);
        }
        let mut lines = Vec::new();
        let ink = super::equip::rarity_ink(it.rarity);
        for a in it.affixes.iter().flatten() {
            lines.push(Ln::Text(format!("· {}", crate::i18n::affix_line(a)), ink));
        }
        if it.affixes.iter().any(Option::is_some) {
            lines.push(Ln::Gap);
        }
        lines.extend(self.pane_wrap(w, desc, DIM));
        if let Some(fl) = flavor {
            lines.push(Ln::Gap);
            lines.extend(self.pane_wrap(w, fl, FLAVOR));
        }
        lines
    }

    pub(super) fn shop_act(&mut self, out: Out) {
        let Out::Pick(i) = out else { return };
        let s = s();
        let list = self.shop_list();
        match list.get(i).copied() {
            Some(ShopRow::Ware(w)) => {
                let wares = crate::growth::wares(&self.progress.owned, &self.progress.growth);
                match wares.get(w).copied() {
                    // 모자라면 묻지 않고 알림만(nail 가게와 같다 — 흐린 줄).
                    Some((_, price)) if self.world.embers() < price => {
                        self.notice.toast = Some((s.shop_poor.to_string(), 1.6));
                        self.snd(crate::sfx::Id::Deny);
                    }
                    Some(_) => self.ask(flow::Ask::Buy(i)),
                    // 진열의 뒤쪽(이미 산 것): 까닭은 오른쪽 상태 줄("샀다")이 말하고 있다.
                    None => self.snd(crate::sfx::Id::Deny),
                }
            }
            Some(ShopRow::Stock(k)) => match self.progress.stock.get(k).copied() {
                Some(w) if w.sold => self.snd(crate::sfx::Id::Deny),
                Some(w) if self.world.embers() < crate::merchant::price(&w.item) => {
                    self.notice.toast = Some((s.shop_poor.to_string(), 1.6));
                    self.snd(crate::sfx::Id::Deny);
                }
                Some(_) if self.progress.bag.full() => {
                    self.notice.toast = Some((s.bag_full.to_string(), 1.6));
                    self.snd(crate::sfx::Id::Deny);
                }
                Some(_) => self.ask(flow::Ask::Buy(i)),
                None => self.snd(crate::sfx::Id::Deny),
            },
            None => {}
        }
    }

    /// 상인의 창의 사기(묻는 창의 답 — `Ask::Buy`는 상인의 줄의 자리): 진열이면 `buy`, 짐이면 `buy_stock`.
    pub(super) fn buy_row(&mut self, i: usize) {
        match self.shop_list().get(i).copied() {
            Some(ShopRow::Ware(w)) => {
                let wares = crate::growth::wares(&self.progress.owned, &self.progress.growth);
                if let Some(&w) = wares.get(w) {
                    self.buy(w);
                }
            }
            Some(ShopRow::Stock(k)) => self.buy_stock(k),
            None => {}
        }
    }

    /// 묻는 창의 물음(사기 — 이름 · 값).
    pub(super) fn buy_question(&self, i: usize) -> (String, u32) {
        match self.shop_list().get(i).copied() {
            Some(ShopRow::Ware(w)) => {
                let wares = crate::growth::wares(&self.progress.owned, &self.progress.growth);
                match wares.get(w) {
                    Some(&(ware, p)) => (ware_name(ware).to_string(), p),
                    None => (String::new(), 0),
                }
            }
            Some(ShopRow::Stock(k)) => match self.progress.stock.get(k) {
                Some(w) => (Self::item_label(&w.item), crate::merchant::price(&w.item)),
                None => (String::new(), 0),
            },
            None => (String::new(), 0),
        }
    }

    /// 결과(0060): 제목 + 한 줄(걸린 시간·쓰러뜨린 수 / 쓰러진 까닭) + 다시·타이틀로. 고르는 창이라 닫을 수 없다.
    pub(super) fn result_menu(&self, won: bool) -> Menu {
        let s = s();
        let rows = flow::RESULT_ITEMS
            .iter()
            .map(|i| {
                ui::Row::plain(match i {
                    ResultItem::Retry => s.menu_retry,
                    ResultItem::ToTitle => s.menu_to_title,
                })
            })
            .collect();
        let (title, line) = if let Some(line) = self.this_run.ended.clone().filter(|_| won) {
            // 끝을 본 판(0392 3절 6): 제 제목과 손을 편 순간의 줄(그 뒤의 숲은 세지 않는다).
            (s.ended_title, line)
        } else if won {
            (s.clear_title, hud::clear_line(&self.run, &self.world))
        } else {
            (s.defeat_title, s.defeat_sub.to_string())
        };
        Menu {
            closable: false,
            sub: Some(line),
            ..Menu::new(title, 340.0, rows)
        }
    }

    pub(super) fn result_act(&mut self, out: Out) {
        let Out::Pick(i) = out else { return };
        let (next, rebuild) = flow::choose_result(flow::RESULT_ITEMS[i]);
        if rebuild {
            self.restart();
        }
        self.go(next);
    }
}

/// 살 것의 상태 한 줄: 산 것은 금빛("샀다" — 내 것), 살 수 있으면 민트, 모자라면 흐림.
fn buy_state(sold: bool, affordable: bool) -> (String, Color) {
    let s = s();
    if sold {
        (s.shop_sold.to_string(), AMBER)
    } else if affordable {
        (s.shop_can.to_string(), ui::MINT)
    } else {
        (s.shop_poor.to_string(), DIM)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 0291: 상인의 줄은 진열(자리 = `wares`의 자리) → 그 지역의 짐.
    #[test]
    fn merchant_rows_keep_their_order() {
        assert_eq!(
            shop_rows(2, &[4, 7]),
            vec![
                ShopRow::Ware(0),
                ShopRow::Ware(1),
                ShopRow::Stock(4),
                ShopRow::Stock(7)
            ]
        );
    }
}
