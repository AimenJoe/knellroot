//! 내려갈 곳 고르기(0342 — 깬 지역 건너뛰기, 0314 7): 내려가는 길을 밟았는데 이긴 적 있는 더 깊은 지역이 있으면 싸움 화면 위에
//! 작은 목록이 뜬다 — 첫 줄은 바로 아래 지역(지금까지와 같은 길), 그 아래는 건너뛰어 닿는 지역. 닫으면 내려가지 않는다.
//! 무엇을 고를 수 있나 · 건너뛴 지역을 어떻게 비켜 가나는 순수한 규칙 `crate::ways`가 정하고, 여기는 표 한 장과 고름만.
//! 결과 창과 같은 목록 몰이꾼(`menu::Menu`)을 쓴다.
use super::menu::{Menu, Out};
use super::*;

impl App {
    /// 지금 지역에서 내려갈 수 있는 곳(얕은 것부터) — 기록의 "문지기를 이긴 적 있나"로.
    fn ways_down(&self) -> Vec<usize> {
        crate::ways::ways(self.this_run.stage, crate::stage::REGIONS, |r| {
            self.progress.beaten(r, crate::drops::Gate::Keeper)
        })
    }

    /// 내려가는 길을 밟았다: 닿을 지역. 고를 것이 있으면 창을 열고 `None`(고르면 `way_act`가 전환을 연다).
    /// 이 판에 이미 아래를 건너뛰었으면 묻지 않고 그 길 그대로(건너뛴 지역은 판 내내 닫혀 있다).
    pub(super) fn way_down(&mut self) -> Option<usize> {
        let stage = self.this_run.stage;
        let next = crate::ways::next_down(stage, crate::stage::REGIONS, self.this_run.skipped)?;
        if next == stage + 1 && self.ways_down().len() > 1 {
            // 표지 위에 선 채로 창이 닫혀도 곧바로 다시 뜨지 않게(닿았을 때와 같은 규칙).
            self.run.disarm_passage();
            self.show(Go::Open(Scene::Way));
            return None;
        }
        Some(next)
    }

    /// 오르는 길을 밟았다: 닿을 지역(이 판에 건너뛴 지역은 비켜 간다).
    pub(super) fn way_up(&self) -> Option<usize> {
        crate::ways::next_up(self.this_run.stage, self.this_run.skipped)
    }

    pub(super) fn way_menu(&self) -> Menu {
        let s = s();
        let rows = self
            .ways_down()
            .into_iter()
            .map(|r| {
                let def = &crate::stage::STAGES[r];
                ui::Row::value(
                    tr(def.name),
                    fill(s.depth_under, &[&def.depth_m.to_string()]),
                )
            })
            .collect();
        let note = if self.menu.cursor == 0 {
            s.way_note_next
        } else {
            s.way_note_skip
        };
        Menu {
            note_room: true,
            note: Some(note.to_string()),
            ..Menu::new(s.way_title, 300.0, rows)
        }
    }

    pub(super) fn way_act(&mut self, out: Out) {
        let Out::Pick(i) = out else { return };
        let Some(&to) = self.ways_down().get(i) else {
            return self.go(Go::Back);
        };
        self.go(Go::Back);
        self.this_run.skipped |= crate::ways::between(self.this_run.stage, to);
        self.start_passage(to, false);
    }
}
