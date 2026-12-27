//! 싸움 화면에서 글이 서는 자리(0397) — 버튼과 글의 자리를 나눠 주는 한 곳. 그리는 쪽(`hud` · `App`)은 여기서 받은 덩이(`Block`)를
//! 그대로 찍고, 시험(`app::text_fit`)은 같은 덩이로 휴대폰 크기 × 두 언어의 글 전부가 버튼에도 서로에게도 닿지 않는지 본다. 가운데
//! 위의 글 넷이 한 번에 하나만 서게 하는 차례는 `app::centre`다. 엔진을 부르지 않는다(`Place::now`만 화면을 읽는다).
//!
//! | 자리 | 글 |
//! |---|---|
//! | 가운데 위 | 시작 이야기 · 새긴 돌 글 판 · 구역 카드 · 알림 — 그 높이의 버튼 사이로 접는다(`Place::room`) |
//! | 오른쪽 위 | 목표 줄 — 큰 기술 버튼의 오른쪽, 두 줄까지(`Place::objective`) |
//! | 아래 가운데 | 힌트 판 · 곁의 할 일 · 보스 띠 — 버튼에 닿을 만큼만 왼쪽으로 비킨다(`Place::beside`) |
//!
//! 머리 위의 말풍선처럼 움직이는 글은 자리를 나누지 않는다.
use crate::render::Frame;
use macroquad::prelude::*;

/// 글의 폭을 재는 자: `(글, 배)` → 논리 px.
pub(crate) type Measure<'a> = &'a dyn Fn(&str, f32) -> f32;

/// 버튼과 글 사이의 틈(논리 px).
const GAP: f32 = 6.0;

/// 한 화면의 자리: 글이 설 네모(안전 영역 안), 배 1의 글 크기, UI 배율, 터치면 버튼마다의 둘레 네모와 오른쪽 위 칸.
pub(crate) struct Place {
    pub frame: Rect,
    /// 배 1의 글 크기(`Ui::px(1.0)`).
    pub px: f32,
    pub ui: f32,
    /// 터치 버튼의 둘레 네모(터치가 아니면 비어 있다). 아직 안 켜진 버튼의 자리도 넣는다 — 켜지는 순간 글이 뛰지 않게.
    pub buttons: Vec<Rect>,
    /// 터치: 오른쪽 위 글이 쓸 수 있는 (왼쪽 끝, 위).
    corner: Option<(f32, f32)>,
}

impl Place {
    /// 지금 화면(글 크기는 그리는 글자의 것).
    pub fn now(f: &Frame, px: f32) -> Place {
        let touch = crate::input::device() == crate::input::Device::Touch;
        let screen = touch.then(|| vec2(screen_width(), screen_height()));
        Place::of(Rect::new(f.ox, f.oy, f.w, f.h), px, f.ui, screen)
    }

    /// 손으로 준 화면(시험). `touch` = 터치면 화면 크기(논리 px).
    pub fn of(frame: Rect, px: f32, ui: f32, touch: Option<Vec2>) -> Place {
        let buttons = touch.map_or(Vec::new(), |s| {
            crate::touch::layout(s.x, s.y, crate::touch::Ctx::ALL)
                .iter()
                .map(crate::touch::Button::rect)
                .collect()
        });
        let corner = touch.map(|s| {
            (
                crate::touch::top_right_left(s.x, s.y),
                crate::touch::top_right_drop(s.x, s.y),
            )
        });
        Place {
            frame,
            px,
            ui,
            buttons,
            corner,
        }
    }

    pub fn touch(&self) -> bool {
        self.corner.is_some()
    }

    pub fn cx(&self) -> f32 {
        self.frame.x + self.frame.w * 0.5
    }

    fn y(&self, k: f32) -> f32 {
        self.frame.y + self.frame.h * k
    }

    /// 그 높이의 띠 `(위, 아래)`에서 오른쪽 버튼들의 가장 왼쪽 끝(틈을 뺀 — 없으면 끝이 없다).
    fn right_of(&self, band: (f32, f32)) -> f32 {
        self.buttons
            .iter()
            .filter(|b| b.x + b.w * 0.5 > self.cx())
            .filter(|b| b.bottom() > band.0 && b.y < band.1)
            .map(|b| b.x - GAP)
            .fold(f32::INFINITY, f32::min)
    }

    /// 가운데에 맞춘 글이 그 띠에서 쓸 수 있는 폭: 화면 폭의 `wide`까지, 버튼이 있으면 그 사이까지.
    fn room(&self, wide: f32, band: (f32, f32)) -> f32 {
        (self.frame.w * wide).min(((self.right_of(band) - self.cx()) * 2.0).max(0.0))
    }

    /// 아래 가운데의 덩이(폭 `w`)가 그 띠에서 설 가운데 x: 화면 가운데, 버튼에 닿으면 닿지 않을 만큼만 왼쪽으로(화면 밖으로는
    /// 나가지 않는다).
    pub fn beside(&self, w: f32, band: (f32, f32)) -> f32 {
        self.cx()
            .min(self.right_of(band) - w * 0.5)
            .max(self.frame.x + w * 0.5)
    }

    /// 곁의 할 일 한 줄의 위: 화면 높이의 0.78, 힌트 판(`hint_top`)이 떠 있으면 그 위.
    pub fn near_y(&self, hint_top: Option<f32>) -> f32 {
        let y = self.y(NEAR_Y);
        hint_top.map_or(y, |top| y.min(top - self.px - 3.0 * self.ui))
    }

    /// 보스 띠의 막대(아래 가운데): 이름은 그 위 한 줄, 왼쪽 끝부터(`boss_name_y`).
    pub fn boss_bar(&self) -> Rect {
        let w = self.frame.w * 0.5;
        let y = self.frame.bottom() - 18.0 * self.ui;
        Rect::new(self.cx() - w * 0.5, y, w, 3.0 * self.ui)
    }

    pub fn boss_name_y(&self) -> f32 {
        self.boss_bar().y - self.px - 2.0 * self.ui
    }

    /// 오른쪽 위 목표 줄의 위.
    pub fn corner_top(&self) -> f32 {
        let top = self.frame.y + EDGE * self.ui;
        self.corner.map_or(top, |(_, drop)| top.max(drop))
    }

    /// 목표 줄.
    pub fn objective(&self, text: &str, measure: Measure) -> Block {
        let right = self.frame.right() - EDGE * self.ui;
        let top = self.corner_top();
        let (lines, rect, k) = objective_rows(
            text,
            (right, top),
            self.corner.map(|c| c.0),
            self.px,
            measure,
        );
        let pitch = self.px * k * OBJECTIVE_PITCH;
        let rows = lines
            .into_iter()
            .enumerate()
            .map(|(i, text)| Row {
                x: right - measure(&text, k),
                y: top + pitch * i as f32,
                text,
                k,
                part: 0,
            })
            .collect();
        Block { rows, rect }
    }

    /// 구역 카드(이름 + 아래 가는 줄 — 줄의 자리는 덩이의 아래 끝).
    pub fn card(&self, text: &str, measure: Measure) -> Block {
        let top = self.y(CARD_Y);
        let room = |band| self.room(CARD_WIDE, band);
        let (lines, k) = card_rows(text, top, self.px, self.touch(), room, measure);
        self.stack(lines, k, top, CARD_PITCH, 0, measure)
    }

    /// 새긴 돌 글 판: 덩이의 네모가 판이다(안쪽 여백까지).
    pub fn stone(&self, text: &str, measure: Measure) -> Block {
        let (top, pad) = (self.y(STONE_Y), STONE_PAD * self.ui);
        let max_w = (self.frame.w * STONE_WIDE).min(self.ui * STONE_MAX_W);
        let room = |band| max_w.min(self.room(1.0, band) - pad * 2.0);
        let half = self.touch().then(|| self.y(0.5));
        let (lines, k) = stone_rows(text, (top, pad), self.px, half, room, measure);
        let mut b = self.stack(lines, k, top + pad, STONE_PITCH, 0, measure);
        b.rect = Rect::new(
            b.rect.x - pad,
            top,
            b.rect.w + pad * 2.0,
            b.rect.h + pad * STONE_PAD_HIGH,
        );
        b
    }

    /// 알림.
    pub fn toast(&self, text: &str, measure: Measure) -> Block {
        let top = self.y(TOAST_Y);
        let room = |band| self.room(TEXT_WIDE, band);
        let (lines, k, _) = toast_rows(text, top, self.px, room, measure);
        self.stack(lines, k, top, TOAST_PITCH, 0, measure)
    }

    /// 시작 이야기: 지역 이름 + 두 줄(갈래 `Row::part` 0 · 1 · 2). 방랑자의 머리 위에서 끝나게, 접혀 길어지면 한 단씩 줄인다.
    pub fn intro(&self, [name, first, second]: [&str; 3], measure: Measure) -> Block {
        let top = self.y(INTRO_Y);
        let build = |shrink: f32| {
            let px = self.px * shrink;
            let title = px * 2.0;
            let room = self.room(TEXT_WIDE, (top, top + title));
            let k = (2.0 * shrink).min(2.0 * room / measure(name, 2.0).max(1.0));
            let mut b = self.stack(vec![name.to_string()], k, top, 1.0, 0, measure);
            let mut y = top + title * INTRO_LEAD;
            for (part, text) in [(1, first), (2, second)] {
                let pitch = px * INTRO_PITCH;
                let (lines, _) = fold_between(
                    text,
                    (y, 0.0, pitch),
                    INTRO_ROWS,
                    |band| self.room(TEXT_WIDE, band),
                    |t| measure(t, shrink),
                );
                let more = self.stack(lines, shrink, y, INTRO_PITCH, part, measure);
                y = more.rect.bottom() + px * INTRO_BREAK;
                b.rect = b.rect.combine_with(more.rect);
                b.rows.extend(more.rows);
            }
            b
        };
        let mut out = build(1.0);
        for &k in &INTRO_SHRINK {
            if out.rect.bottom() <= self.y(INTRO_FLOOR) {
                break;
            }
            out = build(k);
        }
        out
    }

    /// 가운데에 맞춰 쌓은 줄들.
    fn stack(
        &self,
        lines: Vec<String>,
        k: f32,
        top: f32,
        pitch: f32,
        part: u8,
        measure: Measure,
    ) -> Block {
        let cx = self.cx();
        let pitch = self.px * k * pitch;
        let mut wide = 0.0_f32;
        let rows: Vec<Row> = lines
            .into_iter()
            .enumerate()
            .map(|(i, text)| {
                let w = measure(&text, k);
                wide = wide.max(w);
                Row {
                    x: cx - w * 0.5,
                    y: top + pitch * i as f32,
                    text,
                    k,
                    part,
                }
            })
            .collect();
        let rect = Rect::new(cx - wide * 0.5, top, wide, pitch * rows.len() as f32);
        Block { rows, rect }
    }
}

/// 놓을 줄 하나: 글 · 배 · 왼쪽 위 · 덩이 안의 갈래.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Row {
    pub text: String,
    pub k: f32,
    pub x: f32,
    pub y: f32,
    pub part: u8,
}

/// 자리가 정해진 글 덩이와 그것이 차지하는 네모.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Block {
    pub rows: Vec<Row>,
    pub rect: Rect,
}

#[cfg(test)]
impl Block {
    /// 줄마다의 네모(시험) — 버튼은 줄마다 비키므로 덩이의 네모보다 좁다.
    pub fn lines(&self, px: f32, measure: Measure) -> Vec<Rect> {
        self.rows
            .iter()
            .map(|r| Rect::new(r.x, r.y, measure(&r.text, r.k), px * r.k))
            .collect()
    }
}

/// 화면 가장자리의 여백(기준 px).
pub(crate) const EDGE: f32 = 8.0;
/// 곁의 할 일 한 줄의 자리(화면 높이의 몫).
const NEAR_Y: f32 = 0.78;
/// 가운데 글이 쓸 수 있는 폭의 끝(화면 폭의 몫).
const TEXT_WIDE: f32 = 0.9;

/// 시작 이야기: 이름 줄의 자리(화면 높이의 몫 — 0369: 위 띠(체력 · 목표, ~0.08)와 가운데의 방랑자(머리 ~0.43) 사이) · 이름 줄에서 첫 줄까지
/// (이름 크기의 배) · 줄 사이 · 두 줄 사이의 틈(글 크기의 배) · 늘려 볼 줄 수의 끝 · 덩이가 끝나야 하는 높이 · 줄여 볼 배.
const INTRO_Y: f32 = 0.12;
const INTRO_LEAD: f32 = 1.6;
const INTRO_PITCH: f32 = 1.45;
const INTRO_BREAK: f32 = 0.15;
const INTRO_ROWS: usize = 4;
const INTRO_FLOOR: f32 = 0.45;
const INTRO_SHRINK: [f32; 3] = [0.9, 0.8, 0.72];

/// 오른쪽 위 목표 줄의 줄들 · 그 상자 · 글의 배(QA #139 의견 2 — 0392 9절 6): 오른쪽 끝 `right`에 붙여 `top`부터 내려 쓴다. 터치면
/// 왼쪽 끝 `left`(큰 기술 버튼의 오른쪽) 안으로 접는다 — 긴 줄이 버튼의 테두리에 걸리지 않게. 접힌 줄은 **두 줄까지**다: 그 밑은
/// 락온 버튼이라(v0.15.0 QA — 영어 줄이 세 줄로 접혀 셋째 줄이 락온 버튼에 닿았다) 두 줄을 넘으면 글을 한 단씩 줄여 본다
/// (`OBJECTIVE_SHRINK`). 그리기(`draw_objective`)와 화면 끝 표지가 비킬 자리(`edge_keep_out`)가 같이 쓴다. `px` = 배 1의 글 크기
/// (화면의 UI 배율이 든 값 — `Ui::px(1.0)`), `measure(글, 배)` = 글의 폭.
fn objective_rows(
    text: &str,
    (right, top): (f32, f32),
    left: Option<f32>,
    px: f32,
    measure: impl Fn(&str, f32) -> f32,
) -> (Vec<String>, Rect, f32) {
    let fold = |k: f32| match left {
        Some(l) if measure(text, k) > right - l => {
            crate::ui::wrap_with(text, (right - l).max(px * k * 4.0), |t| measure(t, k))
        }
        _ => vec![text.to_string()],
    };
    let (mut lines, mut k) = (fold(1.0), 1.0);
    for &smaller in &OBJECTIVE_SHRINK {
        if lines.len() <= OBJECTIVE_ROWS {
            break;
        }
        (lines, k) = (fold(smaller), smaller);
    }
    let wide = lines.iter().map(|l| measure(l, k)).fold(0.0, f32::max);
    let high = px * k * OBJECTIVE_PITCH * lines.len() as f32;
    (lines, Rect::new(right - wide, top, wide, high), k)
}

/// 목표 줄의 줄 사이(글 크기의 배).
pub(crate) const OBJECTIVE_PITCH: f32 = 1.2;
/// 터치에서 접힌 목표 줄의 줄 수 — 그 밑은 락온 버튼이다(`touch::tests::top_right_text_keeps_off_the_phone_buttons`).
pub(crate) const OBJECTIVE_ROWS: usize = 2;
/// 두 줄을 넘는 목표 줄이 차례로 줄여 보는 글의 배.
const OBJECTIVE_SHRINK: [f32; 2] = [0.86, 0.74];

/// 가운데에 맞춘 글 덩이를 터치 버튼 사이에 접는다(v0.15.0 QA — 살핀 글 상자와 깨어나는 카드가 휴대폰에서 버튼을 덮었다): 줄 수를
/// 하나씩 늘려 가며 그 높이의 띠 `(위, 아래)`에서 쓸 수 있는 폭 `room(띠)`에 접어, 접힌 줄 수가 그 띠에 드는 첫 짜임을 돌려준다 —
/// 줄이 늘면 띠가 길어져 더 아래의 버튼까지 비켜야 하기 때문이다. 새긴 줄(`\n`)마다 먼저 끊는다. 돌려주는 것은 줄들과 그때의 폭.
/// `lead` = 띠의 높이에 더할 여백(판의 안쪽 여백 · 밑줄), `pitch` = 줄 사이, `max` = 늘려 볼 줄 수의 끝.
fn fold_between(
    text: &str,
    (top, lead, pitch): (f32, f32, f32),
    max: usize,
    room: impl Fn((f32, f32)) -> f32,
    measure: impl Fn(&str) -> f32,
) -> (Vec<String>, f32) {
    let mut out = (Vec::new(), 0.0);
    for n in 1..=max.max(1) {
        let w = room((top, top + lead + pitch * n as f32));
        let lines: Vec<String> = text
            .split('\n')
            .flat_map(|part| crate::ui::wrap_with(part, w, &measure))
            .collect();
        let fits = lines.len() <= n;
        out = (lines, w);
        if fits {
            break;
        }
    }
    out
}

/// 구역 카드의 짜임(순수 — 시험): 줄들과 글의 배. 한 줄로 `room` 안에 줄여 쓰되(`0104 F4`), 터치에서 그 배가 `CARD_FOLD` 밑으로
/// 내려가면(긴 영어 줄 — "The thread ties itself into a shape you have met") 줄이지 않고 `CARD_FOLD_K`로 접는다. `room(띠)` =
/// 그 높이에서 쓸 수 있는 폭(터치면 버튼 사이), `px` = 배 1의 글 크기, `measure(글, 배)` = 폭.
fn card_rows(
    text: &str,
    top: f32,
    px: f32,
    touch: bool,
    room: impl Fn((f32, f32)) -> f32,
    measure: impl Fn(&str, f32) -> f32,
) -> (Vec<String>, f32) {
    let one = room((top, top + px * 2.0 * CARD_PITCH + CARD_RULE * px));
    let k = (2.0 * one / measure(text, 2.0).max(1.0)).min(2.0);
    if !touch || k >= CARD_FOLD {
        return (vec![text.to_string()], k);
    }
    let pitch = px * CARD_FOLD_K * CARD_PITCH;
    let (lines, _) = fold_between(text, (top, CARD_RULE * px, pitch), CARD_ROWS, room, |t| {
        measure(t, CARD_FOLD_K)
    });
    (lines, CARD_FOLD_K)
}

/// 새긴 돌 글 판(`Place::stone` — 0129 C4)의 자리(화면 높이의 몫) · 줄 사이(글 크기의 배) · 안쪽 여백(기준 px)과 그 위아래
/// 몫 · 터치에서 늘려 볼 줄 수의 끝.
const STONE_Y: f32 = 0.14;
const STONE_PITCH: f32 = 1.45;
const STONE_PAD: f32 = 8.0;
const STONE_PAD_HIGH: f32 = 1.6;
const STONE_ROWS: usize = 8;

/// 새긴 돌 글 판의 폭의 끝: 화면 폭의 몫 · 기준 px.
const STONE_WIDE: f32 = 0.6;
const STONE_MAX_W: f32 = 320.0;

/// 새긴 돌 글 판의 짜임: 줄들과 글의 배. 그 높이의 버튼 사이로 접고(`fold_between`), 그래서 판이 `half`(터치 — 화면 반)를 넘으면
/// (좁은 휴대폰 — 줄이 늘수록 더 아래의 버튼까지 비켜 폭이 줄어든다) 글을 한 단씩 줄여 본다(`STONE_SHRINK`). `top` = 판의 위, `pad` =
/// 안쪽 여백, `px` = 배 1의 글 크기, `room(띠)` = 그 높이에서 글이 쓸 수 있는 폭, `measure(글, 배)` = 폭.
fn stone_rows(
    text: &str,
    (top, pad): (f32, f32),
    px: f32,
    half: Option<f32>,
    room: impl Fn((f32, f32)) -> f32,
    measure: impl Fn(&str, f32) -> f32,
) -> (Vec<String>, f32) {
    let fold = |k: f32| {
        fold_between(
            text,
            (top, pad * STONE_PAD_HIGH, px * k * STONE_PITCH),
            STONE_ROWS,
            &room,
            |t| measure(t, k),
        )
        .0
    };
    let mut out = (fold(1.0), 1.0);
    for &k in &STONE_SHRINK {
        let bottom = top + pad * STONE_PAD_HIGH + px * out.1 * STONE_PITCH * out.0.len() as f32;
        if half.is_none_or(|h| bottom <= h) {
            break;
        }
        out = (fold(k), k);
    }
    out
}

/// 화면 반을 넘는 글 판이 차례로 줄여 보는 글의 배.
const STONE_SHRINK: [f32; 2] = [0.85, 0.72];

/// 터치 화면의 알림(`App::draw_toast` — 0064 M3)의 짜임(순수 — 시험): 줄들 · 글의 배 · 그때의 폭. 그 높이의 버튼 사이로 접고
/// (`fold_between`), 세 줄을 넘으면(좁은 휴대폰) 글을 한 단씩 줄여 본다. `top` = 첫 줄의 위, `px` = 배 1의 글 크기,
/// `room(띠)` = 그 높이에서 쓸 수 있는 폭, `measure(글, 배)` = 폭.
fn toast_rows(
    text: &str,
    top: f32,
    px: f32,
    room: impl Fn((f32, f32)) -> f32,
    measure: impl Fn(&str, f32) -> f32,
) -> (Vec<String>, f32, f32) {
    let fold = |k: f32| {
        fold_between(
            text,
            (top, 0.0, px * k * TOAST_PITCH),
            TOAST_ROWS,
            &room,
            |t| measure(t, k),
        )
    };
    let (mut out, mut k) = (fold(TOAST_K), TOAST_K);
    for &smaller in &TOAST_SHRINK {
        if out.0.len() <= TOAST_FULL {
            break;
        }
        (out, k) = (fold(smaller), smaller);
    }
    (out.0, k, out.1)
}

/// 알림의 자리(화면 높이의 몫) · 글의 배 · 줄 사이(글 크기의 배) · 터치에서 늘려 볼 줄 수의 끝 · 글을 줄이지 않는 줄 수 · 줄여 볼 배.
pub(crate) const TOAST_Y: f32 = 0.3;
pub(crate) const TOAST_K: f32 = 1.2;
pub(crate) const TOAST_PITCH: f32 = 1.45;
pub(crate) const TOAST_ROWS: usize = 6;
pub(crate) const TOAST_FULL: usize = 3;
const TOAST_SHRINK: [f32; 2] = [1.0, 0.85];

/// 구역 카드: 줄 사이(글 크기의 배) · 밑줄까지의 여백(배 1의 글 크기의 배).
const CARD_PITCH: f32 = 1.15;
pub(crate) const CARD_RULE: f32 = 0.3;
/// 구역 카드의 자리(화면 높이의 몫)와 폭(화면 폭의 몫 — 0104 F4).
const CARD_Y: f32 = 0.16;
const CARD_WIDE: f32 = 0.62;
/// 터치에서 한 줄 카드의 배가 이 밑이면 접는다 · 접은 카드의 배 · 접는 줄 수의 끝.
const CARD_FOLD: f32 = 1.2;
const CARD_FOLD_K: f32 = 1.3;
pub(crate) const CARD_ROWS: usize = 3;
