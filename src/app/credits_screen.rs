//! 크레딧 장면(0392 7절 · 9절 걸음 7): 만든 이들의 표(`crate::credits`)가 검은 바탕 위로 아래에서 위로 흐른다.
//!
//! - 혼자 서는 장면이다(`Scene::Credits { then }`): 여는 쪽이 끝난 뒤의 일을 `then`에 실어 보내고, 나가는 문은
//!   `flow::after_credits` 하나다. 지금 여는 곳은 설정의 "만든 이들"(`AfterCredits::Back`)과 개발 창의 "크레딧" 줄
//!   (`AfterCredits::Ending` — 걸음 6의 엔딩 장면이 쓸 갈래).
//! - 시계는 장면의 것(틱마다 `TICK_DT` — 고정 60Hz), 흐른 자리 · 글의 진하기 · 끝은 그 초의 함수(`credits::Roll`). 그리기는 읽기만.
//! - 화면에는 글과 건너뛰기 안내뿐이다(0392 12절 5): `Layer::Screen`이라 HUD가 없고, 월드가 돌지 않는 장면이라 터치 버튼이 없다.
//!   건너뛰기는 서막(깨어남 · 성소에 들다)과 같은 자리 · 같은 안내(`hud::draw_skip`) · 같은 손(멈춤 버튼) — 터치 · 마우스는 그 안내를 짚는다.
use super::*;
use crate::credits::{self, Ink, Roll, Sheet};

/// 건너뛰기 안내를 짚는 자리: 글 둘레로 이만큼(기준 px) 넓힌다 — 작은 글을 손가락으로 짚을 수 있게.
pub(super) const SKIP_PAD: f32 = 16.0;
/// 띠의 가장자리에서 글이 옅어지는 폭(기준 px).
const EDGE_FADE: f32 = 12.0;

/// 장면의 상태: 흐른 초 + 놓인 종이(폭 · 언어가 같으면 다시 놓지 않는다).
#[derive(Default)]
pub(super) struct Credits {
    t: f32,
    laid: Option<(Key, Sheet)>,
    roll: Option<Roll>,
}

/// 종이를 다시 놓을 까닭: 기둥의 폭(기준 px의 1/8) · 언어.
type Key = (i32, i18n::Lang);

impl App {
    /// 크레딧을 처음부터(장면이 열릴 때 — `App::go`).
    pub(super) fn credits_begin(&mut self) {
        self.credits = Credits::default();
    }

    /// 한 틱: 장면의 시계가 가고, 다 흘렀거나 건너뛰면 여는 쪽이 정한 곳으로.
    pub(super) fn tick_credits(&mut self, a: &Actions, then: flow::AfterCredits) {
        self.credits.t += TICK_DT;
        let tapped = a.tap.is_some_and(|p| self.hit_at(p) == Some(Hit::Close));
        let over = self.credits.roll.is_some_and(|r| r.done(self.credits.t));
        if over || flow::skips_credits(then, a.pause, a.back, tapped) {
            // 엔딩 뒤의 크레딧(0392 3절 6)은 새벽빛의 숲으로 나간다 — 숲을 세운 뒤에 장면을 바꾼다.
            if then == flow::AfterCredits::Ending {
                self.enter_epilogue();
            }
            self.go(flow::after_credits(then));
        }
    }

    /// 그림: 덮는 어둠 → 띠 사이로 흐르는 글 → 위아래 띠 → 건너뛰기 안내. `whole` = 화면 전체(덮개 · 띠 · 안내 — 서막과 같다),
    /// 글 기둥은 안전 영역(`f`) 안에.
    pub(super) fn draw_credits(&mut self, whole: &Frame, f: &Frame) {
        let t = self.credits.t;
        let scale = self.ui.scale;
        draw_rectangle(
            whole.ox,
            whole.oy,
            whole.w,
            whole.h,
            Color::new(0.02, 0.015, 0.035, credits::veil(t)),
        );
        let bar = crate::wake::BARS * whole.h;
        let band = Rect::new(f.ox, whole.oy + bar, f.w, whole.h - bar * 2.0);
        let width = credits::column(f.w / scale);
        let key: Key = ((width * 8.0).round() as i32, i18n::lang());
        if self.credits.laid.as_ref().is_none_or(|(k, _)| *k != key) {
            let sheet = credits::lay(&credits::lines(s()), width, ui::GLYPH, |text, k| {
                self.ui.width(text, k) / scale
            });
            self.credits.laid = Some((key, sheet));
        }
        let Some((_, sheet)) = &self.credits.laid else {
            return;
        };
        let roll = Roll::new(sheet, band.h / scale);
        let top = band.y + (band.h / scale * credits::ENTER - roll.offset(t)) * scale;
        let ink = roll.ink(t);
        let cx = f.ox + f.w * 0.5;
        let dpi = screen_dpi_scale();
        let fade = EDGE_FADE * scale;
        ui::clip(Some(band));
        for row in &sheet.rows {
            let look = row.kind.look();
            let px = self.ui.px(look.k);
            let y = top + row.y * scale;
            if y + px < band.y || y > band.y + band.h {
                continue;
            }
            let mid = y + px * 0.5;
            let edge = ((mid - band.y) / fade)
                .min((band.y + band.h - mid) / fade)
                .clamp(0.0, 1.0);
            let base = match look.ink {
                Ink::Body => INK,
                Ink::Dim => DIM,
                Ink::Amber => AMBER,
            };
            // 글은 기기 화소에 맞춰 선다(흐르는 동안 글자가 번지지 않게).
            let y = (y * dpi).round() / dpi;
            self.ui.text_center(
                &row.text,
                cx,
                y,
                look.k,
                Color::new(base.r, base.g, base.b, ink * edge),
            );
        }
        ui::clip(None);
        draw_rectangle(whole.ox, whole.oy, whole.w, bar, BLACK);
        draw_rectangle(whole.ox, whole.oy + whole.h - bar, whole.w, bar, BLACK);
        let skip = input::prompt(Act::Pause);
        let shown = hud::draw_skip(
            &self.ui,
            whole,
            bar,
            (&skip, s().wake_skip),
            credits::veil(t) * 0.75,
        );
        if let Some(r) = shown {
            let pad = SKIP_PAD * scale;
            self.menu.hits.push((
                Rect::new(r.x - pad, r.y - pad, r.w + pad * 2.0, r.h + pad * 2.0),
                Hit::Close,
            ));
        }
        self.credits.roll = Some(roll);
    }
}
