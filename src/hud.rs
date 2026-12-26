//! 싸움 화면의 글·막대(0019). 그린 화면(`render::Frame`) 안에 같은 정수 배율로 붙인다. 월드·스테이지를 읽기만 한다.
//!
//! 자리: 왼쪽 위 체력(막대, 0158 N0)·스태미나 · 오른쪽 위 목표 · 가운데 위 구역 카드 · 아래 가운데 보스 띠 · 가운데 시작 이야기.
use crate::det::Det;
use macroquad::prelude::*;

use crate::i18n::{self, tr};
use crate::render::Frame;
use crate::stage::{StageRun, CARD_TIME, INTRO_TIME};
use crate::tuning::{idx, P, SPECS};
use crate::tutorial::Hint;
use crate::ui::{Ui, AMBER, DIM, INK};
use crate::weapons::Rb;
use crate::world::World;

const HP_ON: Color = Color::new(0.88, 0.6, 0.23, 1.0);
const HP_OFF: Color = Color::new(0.2, 0.18, 0.17, 0.9);
const STAMINA: Color = Color::new(0.55, 0.78, 0.5, 1.0);
const DENIED: Color = Color::new(1.0, 0.3, 0.25, 1.0);
/// 등잔(0031): 놋쇠 몸 + 불.
const FLASK_ON: Color = Color::new(0.62, 0.5, 0.32, 1.0);
const FLASK_FLAME: Color = Color::new(1.0, 0.8, 0.35, 1.0);
/// 마법 칸(0048): 라벤더(탄과 같은 색). 쇠뇌 탄창·수류탄(0051): 밝은 나무.
const MANA: Color = Color::new(0.75, 0.66, 1.0, 1.0);
/// 큰 기술 게이지(0151): 차는 동안은 가라앉은 금빛, 가득 차면 밝게 숨 쉰다.
const GAUGE: Color = Color::new(0.78, 0.62, 0.3, 1.0);
/// 이어지는 것의 남은 시간(0158 G2 — 몰아치기의 줄어드는 막대, 스킬 칸 아래의 띠): 게이지보다 밝은 금빛.
const GAUGE_FULL: Color = Color::new(1.0, 0.9, 0.55, 1.0);
const AMMO: Color = Color::new(0.95, 0.82, 0.55, 1.0);
const BOSS: Color = Color::new(0.72, 0.62, 0.42, 1.0);
const BOSS_ROUSED: Color = Color::new(0.95, 0.55, 0.2, 1.0);
/// 자세 막대(0055): 밝은 크림, 깨지면 금빛.
const POISE: Color = Color::new(0.92, 0.88, 0.78, 0.9);
const POISE_BROKEN: Color = Color::new(1.0, 0.82, 0.3, 1.0);
/// 잔불 수(0064 M1)와 주웠을 때 커지는 시간(초).
const EMBER: Color = Color::new(1.0, 0.74, 0.32, 1.0);
const EMBER_POP: f32 = 0.35;

const BAR_BG: Color = Color::new(0.05, 0.05, 0.06, 0.85);

/// 0..1 → 들어올 때·나갈 때 `edge`초씩 부드럽게(카드·이야기).
fn fade_in_out(left: f32, total: f32, edge: f32) -> f32 {
    let shown = total - left;
    (shown / edge).min(left / edge).clamp(0.0, 1.0)
}

/// UI px 하나(480×270 기준 UI 배율, 0041).
fn u(f: &Frame) -> f32 {
    f.ui
}

/// `under_menu`: 메뉴(멈춤)가 위에 뜬다 — 아래 가운데 보스 띠는 메뉴 안내와 겹쳐 그리지 않는다(KB hud-readability: 창이 덮는 HUD는 뺀다).
/// 갈 곳이 화면 밖일 때 가장자리 화살(0060 W1, nail 0159 출구 표시와 같은 장치): `at` 화면 자리, `ang` 화면 방향(라디안, y 아래),
/// 삼각형이 바깥을 가리키고 안쪽에 작은 마름모(갈 곳), 어두운 테두리로 어느 바닥 위에서도, 맥박. 색만이 아니라 모양으로 읽힌다.
/// 빛을 받는다: 호박색 = 갈 곳(0060 — 그 뜻은 이 색 하나가 끝까지 지닌다), 잿빛 `FOE_INK` = "저쪽에 적이 있다"(0170 — 튜토리얼이
/// 벨 상대를 가리킬 때. 갈 길의 색을 쓰지 않는다).
/// 화면 끝의 표지 자리(`at`, 그린 화면 `whole` 안 — 끝에서 NDC `inset`만큼 안쪽)를 안전 영역(`safe` = `Frame::safe`) 끝에서도 같은 만큼
/// 안쪽에 둔다(16차 QA — iPhone 가로에서 목표 화살표가 노치 밑에 들었다). 안전 영역이 0이면(PC) 그대로.
pub fn off_the_notch(at: Vec2, whole: &Frame, safe: &Frame, inset: f32) -> Vec2 {
    let b = notch_bounds(whole, safe, inset);
    vec2(at.x.clamp(b.x, b.x + b.w), at.y.clamp(b.y, b.y + b.h))
}

/// 화면 끝 표지가 설 수 있는 네모(`off_the_notch`가 가두는 곳) — 안전 영역 끝에서 NDC `inset`만큼 안쪽.
pub fn notch_bounds(whole: &Frame, safe: &Frame, inset: f32) -> Rect {
    let (mx, my) = (inset * 0.5 * whole.w, inset * 0.5 * whole.h);
    let (x0, y0) = (safe.ox + mx, safe.oy + my);
    let (x1, y1) = (
        (safe.ox + safe.w - mx).max(x0),
        (safe.oy + safe.h - my).max(y0),
    );
    Rect::new(x0, y0, x1 - x0, y1 - y0)
}

pub fn draw_edge_arrow(f: &Frame, at: Vec2, ang: f32, time: f32, ink: Color) {
    let s = f.ui * (7.0 + 1.0 * (time * 4.0).sin_d());
    let d = vec2(ang.cos_d(), ang.sin_d());
    let n = vec2(-d.y, d.x);
    // 길쭉한 화살촉(길이 2 : 폭 1.1) — 작은 크기에서도 어느 쪽인지 읽히게.
    let tip = at + d * s * 1.2;
    let (l, r) = (
        at - d * s * 0.8 + n * s * 0.55,
        at - d * s * 0.8 - n * s * 0.55,
    );
    let shade = Color::new(0.05, 0.04, 0.06, 0.8);
    let grow = |p: Vec2| at + (p - at) * 1.35;
    draw_triangle(grow(tip), grow(l), grow(r), shade);
    draw_triangle(tip, l, r, ink);
    let c = at - d * s * 1.9;
    let k = s * 0.45;
    draw_poly(c.x, c.y, 4, k + f.ui * 1.2, 0.0, shade);
    draw_poly(c.x, c.y, 4, k, 0.0, ink);
}

/// 깨어나는 첫 장면의 덮개(0171 — HUD 대신): 눈꺼풀(위아래에서 닫힌 어둠 — 가장자리는 부드럽게) + 덜 뜬 눈의 흐린 어둠 +
/// 장면 동안 남는 위아래 띠 + 아래쪽 서술 두 줄(방랑자의 몸을 가리지 않게 가운데가 아니라 아래 3분의 1) + 구석의 건너뛰기 안내.
/// 시간표는 `wake::Wake`가 낸다. `skip` = (버튼 이름 — 터치는 빈 글, 글).
pub fn draw_wake(ui: &Ui, f: &Frame, w: &crate::wake::Wake, lines: [&str; 2], skip: (&str, &str)) {
    let s = u(f);
    let (open, bars) = (w.lids(), w.bars() * crate::wake::BARS);
    // 덜 뜬 눈은 어둡다 — 열릴수록 걷힌다.
    let veil = (1.0 - open).powi(2) * 0.85;
    if veil > 0.003 {
        draw_rectangle(f.ox, f.oy, f.w, f.h, Color::new(0.0, 0.0, 0.0, veil));
    }
    // 눈꺼풀: 다 뜬 뒤에도 띠만큼은 남는다(장면의 표지). 가장자리 `soft`는 여러 겹으로 옅어진다.
    let lid = ((1.0 - open) * 0.5).max(bars) * f.h;
    let soft = if open < 1.0 { 14.0 * s } else { 0.0 };
    for (y, dir) in [(f.oy, 1.0), (f.oy + f.h, -1.0)] {
        let (top, h) = if dir > 0.0 { (y, lid) } else { (y - lid, lid) };
        draw_rectangle(f.ox, top, f.w, h, BLACK);
        const STEPS: usize = 7;
        for i in 0..STEPS {
            let k = 1.0 - (i as f32 + 0.5) / STEPS as f32;
            let band = soft / STEPS as f32;
            let y0 = y + dir * (lid + band * i as f32);
            let top = if dir > 0.0 { y0 } else { y0 - band };
            draw_rectangle(f.ox, top, f.w, band, Color::new(0.0, 0.0, 0.0, k * k * 0.9));
        }
    }
    // 서술 두 줄(시작 글과 같은 빛: 첫 줄 본문 · 둘째 줄 흐리게).
    let cx = f.ox + f.w * 0.5;
    let mut y = f.oy + f.h * WAKE_TEXT_Y;
    for (i, (line, ink)) in lines.into_iter().zip([INK, DIM]).enumerate() {
        let a = w.line(i);
        let col = Color::new(ink.r, ink.g, ink.b, a);
        let y2 = if a > 0.004 {
            ui.text_center_wrapped(line, cx, y, WAKE_TEXT_K, col, f.w * 0.84)
        } else {
            y + ui.px(WAKE_TEXT_K)
        };
        y = y2 + ui.px(WAKE_TEXT_K) * 0.35;
    }
    // 건너뛰기: 눈이 뜨인 뒤 오른쪽 아래 띠 안에 작게(터치는 왼쪽 위 멈춤 버튼이 같은 일을 한다 — 글만).
    draw_skip(ui, f, bars * f.h, skip, (open * w.bars()).min(1.0) * 0.75);
}

/// 엔딩 장면의 덮개(0392 3절 4 · 5 — HUD 대신): 위아래 띠 + 글 세 줄(하나씩 서고 남는다) + 끝의 어둠 + 구석의 건너뛰기 안내.
/// 시간표는 `letgo`. 건너뛰기 안내를 그린 자리를 돌려준다(앱이 그 둘레를 짚는 자리로 쓴다 — 크레딧과 같다).
pub fn draw_letgo(
    ui: &Ui,
    f: &Frame,
    t: f32,
    lines: [&str; 3],
    skip: (&str, &str),
) -> Option<Rect> {
    use crate::letgo;
    let bars = letgo::bars(t);
    let bar = bars * crate::wake::BARS * f.h;
    if bar > 0.5 {
        draw_rectangle(f.ox, f.oy, f.w, bar, BLACK);
        draw_rectangle(f.ox, f.oy + f.h - bar, f.w, bar, BLACK);
    }
    let cx = f.ox + f.w * 0.5;
    let mut y = f.oy + f.h * WAKE_TEXT_Y;
    for (line, a) in lines.into_iter().zip(letgo::lines(t)) {
        let col = Color::new(INK.r, INK.g, INK.b, a);
        let y2 = if a > 0.004 {
            ui.text_center_wrapped(line, cx, y, WAKE_TEXT_K, col, f.w * 0.84)
        } else {
            y + ui.px(WAKE_TEXT_K)
        };
        y = y2 + ui.px(WAKE_TEXT_K) * 0.6;
    }
    let dark = letgo::dark(t);
    if dark > 0.003 {
        draw_rectangle(f.ox, f.oy, f.w, f.h, Color::new(0.02, 0.015, 0.035, dark));
    }
    draw_skip(ui, f, bar, skip, bars * (1.0 - dark) * 0.75)
}

/// 보는 장면의 건너뛰기 안내(깨어남 0171 · 성소에 들다 0262 · 크레딧 0392 — **같은 자리 · 같은 꼴**): 아래 띠(`bar` px) 안 오른쪽에
/// 작게, `skip` = (버튼 이름 — 터치는 빈 글, 글). 그린 자리를 돌려준다(크레딧은 그 둘레를 짚는 자리로 쓴다).
pub fn draw_skip(ui: &Ui, f: &Frame, bar: f32, skip: (&str, &str), alpha: f32) -> Option<Rect> {
    if alpha <= 0.05 || skip.1.is_empty() {
        return None;
    }
    let s = u(f);
    let k = 0.75;
    let text = if skip.0.is_empty() {
        skip.1.to_string()
    } else {
        format!("{} {}", crate::ui::key(skip.0), skip.1)
    };
    let tw = ui.width(&text, k);
    let x = f.ox + f.w - tw - 8.0 * s;
    let y = (f.oy + f.h - (bar + ui.px(k)) * 0.5 - s).min(f.oy + f.h - ui.px(k) - 3.0 * s);
    ui.text(&text, x, y, k, Color::new(DIM.r, DIM.g, DIM.b, alpha));
    Some(Rect::new(x, y, tw, ui.px(k)))
}

/// "성소에 들다"의 덮개(0262 — HUD 대신): 덮는 어둠(숲이 어두워지고 성소가 드러난다) + 위아래 띠(깨어나는 장면과 같은 몫) +
/// 이름 카드(가운데 조금 위 — 구역 카드보다 크게, 호박색 가는 줄) + 구석의 건너뛰기 안내. 시간표는 `arrive::Arrive`가 낸다.
pub fn draw_arrive(ui: &Ui, f: &Frame, a: &crate::arrive::Arrive, name: &str, skip: (&str, &str)) {
    let s = u(f);
    let dark = a.dark();
    if dark > 0.003 {
        draw_rectangle(f.ox, f.oy, f.w, f.h, Color::new(0.02, 0.015, 0.035, dark));
    }
    let bar = a.bars() * crate::arrive::BARS * f.h;
    if bar > 0.5 {
        draw_rectangle(f.ox, f.oy, f.w, bar, BLACK);
        draw_rectangle(f.ox, f.oy + f.h - bar, f.w, bar, BLACK);
    }
    let card = a.card();
    if card > 0.004 {
        let cx = f.ox + f.w * 0.5;
        let y = f.oy + f.h * ARRIVE_CARD_Y;
        // 긴 언어도 화면 가운데 70% 안으로(구역 카드와 같은 셈).
        let k =
            (ARRIVE_CARD_K * f.w * 0.7 / ui.width(name, ARRIVE_CARD_K).max(1.0)).min(ARRIVE_CARD_K);
        ui.text_center(name, cx, y, k, Color::new(INK.r, INK.g, INK.b, card));
        let tw = ui.width(name, k) * (0.4 + 0.6 * card);
        draw_rectangle(
            cx - tw * 0.5,
            y + ui.px(k) * 1.15,
            tw,
            s,
            Color::new(AMBER.r, AMBER.g, AMBER.b, card * 0.75),
        );
    }
    // 건너뛰기: 아래 띠 안 오른쪽에 작게(깨어나는 장면과 같은 자리).
    draw_skip(ui, f, bar, skip, a.bars().min(1.0 - dark) * 0.75);
}

/// "성소에 들다"의 이름 카드: 자리(화면 높이의 몫 — 방랑자 위 하늘·성소 쪽)·크기.
const ARRIVE_CARD_Y: f32 = 0.24;
const ARRIVE_CARD_K: f32 = 2.6;

/// 깨어나는 장면의 서술 글: 자리(화면 높이의 몫)·크기.
/// 쓰러짐(0175): HUD 대신 — 화면 가장자리에서 뿌리가 감겨 들고(`Fall::roots`), 어둠이 들고(`dark`), 다 어두운 동안 한 줄
/// ("뿌리가 몸을 감는다…" — 이미 있던 쓰러짐의 글). 쉼터 곁에서 밝아지며 뿌리도 물러난다.
pub fn draw_fall(ui: &Ui, f: &Frame, fl: &crate::fall::Fall, line: &str) {
    let s = u(f);
    let dark = fl.dark();
    if dark > 0.003 {
        draw_rectangle(
            f.ox,
            f.oy,
            f.w,
            f.h,
            Color::new(0.02, 0.012, 0.035, dark * 0.96),
        );
    }
    // 가장자리의 어둠(뿌리가 오기 전에 먼저 오므라든다).
    let edge = fl.roots();
    if edge > 0.003 {
        const STEPS: usize = 8;
        let depth = f.h * 0.22 * edge;
        for i in 0..STEPS {
            let k = 1.0 - (i as f32 + 0.5) / STEPS as f32;
            let band = depth / STEPS as f32;
            let c = Color::new(0.02, 0.012, 0.035, k * k * 0.8 * edge);
            let d = band * i as f32;
            draw_rectangle(f.ox, f.oy + d, f.w, band, c);
            draw_rectangle(f.ox, f.oy + f.h - d - band, f.w, band, c);
            draw_rectangle(f.ox + d, f.oy, band, f.h, c);
            draw_rectangle(f.ox + f.w - d - band, f.oy, band, f.h, c);
        }
        draw_fall_roots(f, s, edge);
    }
    let a = fl.line();
    if a > 0.004 {
        let cx = f.ox + f.w * 0.5;
        let y = f.oy + f.h * 0.46;
        ui.text_center_wrapped(
            line,
            cx,
            y,
            WAKE_TEXT_K,
            Color::new(INK.r, INK.g, INK.b, a),
            f.w * 0.84,
        );
    }
}

/// 가장자리에서 안으로 자라는 뿌리 열넷(갈래 하나씩) — 굵은 밑동에서 가늘어지며 구불구불. 같은 자리·같은 모양(씨앗 고정).
fn draw_fall_roots(f: &Frame, s: f32, grow: f32) {
    let ink = Color::new(0.10, 0.05, 0.13, 0.95 * grow.min(1.0) + 0.05);
    let h = |a: u32, b: u32| {
        let mut v = a.wrapping_mul(0x9E37_79B9) ^ b.wrapping_mul(0x85EB_CA6B);
        v ^= v >> 15;
        v = v.wrapping_mul(0x2C1B_3C6D);
        v ^= v >> 12;
        (v & 0xFFFF) as f32 / 65535.0
    };
    let (cx, cy) = (f.ox + f.w * 0.5, f.oy + f.h * 0.5);
    for k in 0..14u32 {
        // 둘레 위의 밑동(네 변에 고루) — 가운데를 향해 자란다.
        let around = (k as f32 + h(k, 1) * 0.6) / 14.0;
        let (bx, by) = edge_point(f, around);
        let to = vec2(cx - bx, cy - by).normalize_or_zero();
        let side = vec2(-to.y, to.x);
        let len = (f.w.min(f.h) * (0.22 + 0.16 * h(k, 2))) * grow;
        let width = (5.0 + 4.0 * h(k, 3)) * s;
        const SEG: usize = 9;
        let mut p = vec2(bx, by);
        let mut prev = p;
        for i in 1..=SEG {
            let t = i as f32 / SEG as f32;
            let wig =
                ((t * 7.0 + k as f32 * 1.7).sin_d() * 0.6 + (h(k, 10 + i as u32) - 0.5)) * 9.0 * s;
            p = vec2(bx, by) + to * len * t + side * wig * t;
            let w = width * (1.0 - 0.8 * t);
            draw_line(prev.x, prev.y, p.x, p.y, w.max(1.0), ink);
            // 잔가지 하나(중간쯤에서 옆으로).
            if i == SEG / 2 + (k as usize % 2) {
                let dir = (to + side * if k % 2 == 0 { 1.1 } else { -1.1 }).normalize_or_zero();
                let tip = p + dir * len * 0.3;
                draw_line(p.x, p.y, tip.x, tip.y, (w * 0.5).max(1.0), ink);
            }
            prev = p;
        }
    }
}

/// 화면 둘레를 0..1로 한 바퀴 돌 때의 자리(위 → 오른쪽 → 아래 → 왼쪽).
fn edge_point(f: &Frame, t: f32) -> (f32, f32) {
    let per = 2.0 * (f.w + f.h);
    let mut d = t.rem_euclid(1.0) * per;
    if d < f.w {
        return (f.ox + d, f.oy);
    }
    d -= f.w;
    if d < f.h {
        return (f.ox + f.w, f.oy + d);
    }
    d -= f.h;
    if d < f.w {
        return (f.ox + f.w - d, f.oy + f.h);
    }
    d -= f.w;
    (f.ox, f.oy + f.h - d)
}

const WAKE_TEXT_Y: f32 = 0.68;
const WAKE_TEXT_K: f32 = 1.1;

/// 종소리의 물결(0171): 종이 운 뒤 `k` 0..1 동안. 소리가 화면 밖에서 오면(`out` = 바깥을 향한 화면 방향, 라디안·y 아래)
/// 가장자리 `at`에서 화면 안쪽으로 번져 오는 호 셋, 화면 안이면 그 자리에서 퍼지는 고리 둘. 화살이 아니다 — 가리키지 않고
/// 번진다. 빛은 종의 쇠(창백한 푸른 흰빛): 갈 곳의 호박색·적 쪽의 잿빛과 갈린다. 어두운 밑줄로 어느 바닥 위에서도.
pub fn draw_knell(f: &Frame, at: Vec2, out: Option<f32>, k: f32) {
    let s = f.ui;
    let shade = |a: f32| Color::new(0.04, 0.04, 0.07, 0.55 * a);
    let ink = |a: f32| Color::new(KNELL_INK.r, KNELL_INK.g, KNELL_INK.b, a);
    // 호 하나: 가운데 `c`·반지름 `r`·가운데 방향 `mid`에서 양쪽으로 `half` 라디안.
    let arc = |c: Vec2, r: f32, mid: f32, half: f32, a: f32| {
        const SEGS: usize = 24;
        let pt = |i: usize| {
            let t = mid - half + 2.0 * half * i as f32 / SEGS as f32;
            c + vec2(t.cos_d(), t.sin_d()) * r
        };
        for (w, col) in [(3.6 * s, shade(a)), (1.8 * s, ink(a))] {
            for i in 0..SEGS {
                let (p, q) = (pt(i), pt(i + 1));
                draw_line(p.x, p.y, q.x, q.y, w, col);
            }
        }
    };
    for i in 0..3 {
        // 물결마다 조금씩 늦게 떠나 차례로 번진다.
        let t = (k * 1.5 - i as f32 * 0.18).clamp(0.0, 1.0);
        if t <= 0.0 || t >= 1.0 {
            continue;
        }
        let a = (t / 0.15).min((1.0 - t) / 0.5).clamp(0.0, 1.0) * 0.85;
        match out {
            Some(ang) => {
                // 소리의 샘은 화면 밖 — 가장자리 너머의 점에서 원이 자라 화면 안으로 들어온다.
                let d = vec2(ang.cos_d(), ang.sin_d());
                let c = at + d * KNELL_BACK * s;
                let r = (KNELL_BACK + 4.0 + t * KNELL_REACH) * s;
                arc(c, r, ang + std::f32::consts::PI, KNELL_HALF, a);
            }
            None if i < 2 => arc(
                at,
                (5.0 + t * KNELL_REACH * 0.6) * s,
                0.0,
                std::f32::consts::PI,
                a,
            ),
            None => {}
        }
    }
}

/// 종소리 물결의 빛·크기(480×270 기준 px): 샘이 가장자리 너머로 물러난 거리 · 번지는 거리 · 호의 반각(라디안).
pub const KNELL_INK: Color = Color::new(0.80, 0.88, 1.0, 1.0);
const KNELL_BACK: f32 = 64.0;
const KNELL_REACH: f32 = 46.0;
const KNELL_HALF: f32 = 0.5;

/// 적 쪽 화살의 빛(0170): 적의 잿빛(`light::enemy_tint`이 만드는 몸빛)과 같은 줄기 — 색 없는 밝은 회색.
pub const FOE_INK: Color = Color::new(0.82, 0.80, 0.78, 1.0);

/// 박자 타의 스태미나 막대 반짝임(초).
const BEAT_GLINT: f32 = 0.4;
/// 박자 타의 음표가 머리 위로 떠오르는 시간(초).
pub const BEAT_NOTE_LIFE: f32 = 0.55;

/// 박자 타(0076, KB nail 0168 "음표"): 머리 위(`at` 화면 자리)에서 음표가 떠오르며 사라진다. `k` 0..1 진행, `chain` 잇단 수 —
/// 둘째부터 음표 둘(♫), 셋째부터 크게. 어두운 테두리로 어느 바닥 위에서도.
pub fn draw_beat_note(f: &Frame, at: Vec2, k: f32, chain: u32) {
    let s = f.ui * if chain >= 3 { 1.25 } else { 1.0 };
    let rise = 10.0 * f.ui * (1.0 - (1.0 - k) * (1.0 - k));
    let a = if k < 0.7 { 1.0 } else { (1.0 - k) / 0.3 };
    let gold = Color::new(1.0, 0.91, 0.6, a);
    let shade = Color::new(0.08, 0.05, 0.08, 0.8 * a);
    let base = at - vec2(0.0, rise);
    let heads: &[Vec2] = if chain >= 2 {
        &[vec2(-3.0, 0.0), vec2(3.0, -1.0)]
    } else {
        &[vec2(0.0, 0.0)]
    };
    for pass in 0..2 {
        let (col, grow) = if pass == 0 {
            (shade, f.ui)
        } else {
            (gold, 0.0)
        };
        let w = 1.0 * s + grow;
        let mut tops = Vec::new();
        for h in heads {
            let c = base + *h * s;
            draw_ellipse(c.x, c.y, 2.0 * s + grow, 1.5 * s + grow, -20.0, col);
            let top = c + vec2(1.6 * s, -7.0 * s);
            draw_line(c.x + 1.6 * s, c.y, top.x, top.y - grow, w, col);
            tops.push(top);
        }
        if let [a0, b0] = tops[..] {
            draw_line(a0.x, a0.y, b0.x, b0.y, 1.6 * s + grow, col);
        } else if let [t0] = tops[..] {
            draw_line(t0.x, t0.y, t0.x + 2.5 * s, t0.y + 3.0 * s, w, col);
        }
    }
}

/// 기력이 모자라 막혔다(0088): 머리 양옆에서 땀방울 둘이 튀어 오르다 떨어지며 사라진다(귀여운 "헉" — 몸에서 읽히게, KB action-reuse-gating).
/// `k` 0..1 = 알림 시간의 진행.
pub fn draw_sweat(f: &Frame, at: Vec2, k: f32) {
    let s = f.ui;
    let a = if k < 0.6 { 1.0 } else { (1.0 - k) / 0.4 };
    let drop = Color::new(0.62, 0.86, 1.0, a);
    let shade = Color::new(0.05, 0.06, 0.1, 0.8 * a);
    // 튀어 나가 포물선으로 떨어진다(화면 px, 머리 기준).
    let fly = |side: f32| {
        let x = side * (4.0 + 7.0 * k) * s;
        let y = (-4.0 - 10.0 * k + 14.0 * k * k) * s;
        at + vec2(x, y)
    };
    for side in [-1.0f32, 1.0] {
        let c = fly(side);
        for (col, grow) in [(shade, s), (drop, 0.0)] {
            let r = 1.6 * s + grow;
            draw_circle(c.x, c.y, r, col);
            // 물방울 꼭지는 날아가는 반대쪽 위로.
            let tip = c + vec2(-side * 1.2 * s, -3.6 * s - grow * 1.4);
            draw_triangle(
                c + vec2(-r * 0.92, -r * 0.3),
                c + vec2(r * 0.92, -r * 0.3),
                tip,
                col,
            );
        }
    }
}

/// 잡몹 체력 막대(0288 — 사장 2026-11-29 "잡몹들도 체력이 보여야함 (인터랙션이 있은후)"): 손을 섞은 적(방랑자에게 예고하고 · 치고 ·
/// 휘청이는 동안) 또는 맞은 적의 머리 위에 짧은 막대 — 제자리로 돌아가거나 쓰러지면 옅어진다. 문지기 · 필드 보스는 아래 띠가
/// 따로 있다. 순수 — 시험.
pub fn foe_bar_on(en: &crate::enemy::Enemy) -> bool {
    use crate::enemy::EState as S;
    if en.boss || en.field {
        return false;
    }
    match en.state {
        // 쫓기만 하는 적은 아직 손을 섞지 않았다 — 맞았으면(떼가 다 쫓는 아레나에서 막대 마흔이 화면을 덮었다, 0288 점검).
        S::Chase => en.hp < en.max_hp,
        S::Tele { .. }
        | S::Swing { .. }
        | S::Charge { .. }
        | S::Wave { .. }
        | S::Recover { .. }
        | S::Rise { .. }
        | S::Stagger { .. } => true,
        // 서 있다가 맞은 적(알아차리기 전의 한 대).
        S::Idle => en.hp < en.max_hp,
        S::Dormant | S::Return | S::Dead => false,
    }
}

/// 막대의 진하기를 한 프레임 옮긴다(`dt`초): 켜지면 `FOE_BAR_IN`초에 차고, 꺼지면 `FOE_BAR_OUT`초에 사라진다.
pub fn foe_bar_ease(a: f32, on: bool, dt: f32) -> f32 {
    if on {
        (a + dt / FOE_BAR_IN).min(1.0)
    } else {
        (a - dt / FOE_BAR_OUT).max(0.0)
    }
}
pub const FOE_BAR_IN: f32 = 0.12;
pub const FOE_BAR_OUT: f32 = 1.2;
/// 이보다 먼 적의 막대는 그리지 않는다(m — 떼가 화면을 덮지 않게).
pub const FOE_BAR_FAR: f32 = 22.0;
const FOE_HP: Color = Color::new(0.86, 0.36, 0.28, 1.0);

/// 잡몹 체력 막대 하나(`at` = 머리 위 화면 자리, `k` = 남은 체력의 몫, `a` = 진하기). 막대 둘 — 그리기 호출은 macroquad가 묶는다.
pub fn draw_foe_bar(f: &Frame, at: Vec2, k: f32, a: f32) {
    let s = f.ui;
    let (w, h) = (16.0 * s, (1.6 * s).max(2.0));
    let (x, y) = ((at.x - w * 0.5).round(), at.y.round());
    draw_rectangle(
        x - s,
        y - s,
        w + 2.0 * s,
        h + 2.0 * s,
        Color {
            a: BAR_BG.a * a,
            ..BAR_BG
        },
    );
    draw_rectangle(
        x,
        y,
        (w * k.clamp(0.0, 1.0)).round(),
        h,
        Color { a, ..FOE_HP },
    );
}

/// 커서 조준 표시(0058): 고리 + 가운데 점, 어두운 테두리로 어느 바닥에서도 보이게. 크기 단계 0 작게·1 보통·2 크게.
/// 붉은색(위험)은 쓰지 않는다 — 적의 예고와 섞이지 않게.
pub fn draw_reticle(f: &Frame, at: Vec2, size: u8) {
    let r = [3.0, 4.5, 6.5][(size as usize).min(2)] * f.ui;
    let w = (f.ui * 0.9).max(1.0);
    let shade = Color::new(0.05, 0.04, 0.06, 0.75);
    draw_circle_lines(at.x, at.y, r, w + 2.0, shade);
    draw_circle_lines(at.x, at.y, r, w, INK);
    draw_circle(at.x, at.y, w + 1.0, shade);
    draw_circle(at.x, at.y, w * 0.6, INK);
}

/// 숄더뷰 크로스헤어(0222 — 사장 "숄더뷰일 때 화면에 크로스헤어가 있으면 되고, 그곳으로 발사되도록"): 화면 가운데에 틈 있는 십자 +
/// 가운데 점, 어두운 테. 가운데의 적에게 겨눠지면(`on` — 원거리가 그 적에게 간다) 호박빛으로 좁혀진다. 붉은색은 쓰지 않는다.
pub fn draw_crosshair(f: &Frame, at: Vec2, on: bool) {
    let (gap, len) = if on { (2.0, 4.0) } else { (3.5, 4.5) };
    let (gap, len) = (gap * f.ui, len * f.ui);
    let w = (f.ui * 0.9).max(1.0);
    let shade = Color::new(0.05, 0.04, 0.06, 0.75);
    let ink = if on { AMBER } else { INK };
    for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        let (a, b) = (at + vec2(dx, dy) * gap, at + vec2(dx, dy) * (gap + len));
        draw_line(a.x, a.y, b.x, b.y, w + 2.0, shade);
        draw_line(a.x, a.y, b.x, b.y, w, ink);
    }
    draw_circle(at.x, at.y, w + 1.0, shade);
    draw_circle(at.x, at.y, w * 0.6, ink);
}

/// 맞음 테의 세기(0..1): 맞은 순간부터 `HURT_EDGE_HOLD` 동안 가득, 그 뒤 `HURT_EDGE_FADE`에 걸쳐 제곱으로 사라진다.
/// 센 타격(잃은 체력 `HURT_HEAVY_BLOW` 이상)은 `HURT_HEAVY`배(1 안). 로직 시계라 히트스톱 동안은 가득한 채 멈춰 있다.
pub fn hurt_edge_k(since: f32, blow: i32) -> f32 {
    use crate::tuning::{HURT_EDGE_FADE, HURT_EDGE_HOLD, HURT_HEAVY, HURT_HEAVY_BLOW};
    if !(0.0..HURT_EDGE_HOLD + HURT_EDGE_FADE).contains(&since) {
        return 0.0;
    }
    let k = 1.0 - ((since - HURT_EDGE_HOLD) / HURT_EDGE_FADE).clamp(0.0, 1.0);
    let heavy = if blow >= HURT_HEAVY_BLOW {
        HURT_HEAVY
    } else {
        1.0
    };
    (k * k * heavy / HURT_HEAVY).min(1.0)
}

/// 체력이 위험한가(0143): `LOW_HP`(한 대 몫) 이하로 살아 있고, 최대가 그보다 많을 때만(처음부터 그만큼인 판에서 늘 울리지 않게).
pub fn low_hp(hp: i32, max_hp: i32) -> bool {
    hp > 0 && hp <= crate::tuning::LOW_HP && max_hp > crate::tuning::LOW_HP
}

/// 등잔 칸의 간격(480×270 기준 px) — 등잔 줄과 그 오른쪽에서 시작하는 원거리 칸이 같이 쓴다(0278 R25c).
const FLASK_PITCH: f32 = 9.0;

/// 체력 막대(0158 N0)의 높이·체력 1의 길이·길이 상한(UI px). 기본 체력(50)이 기본 스태미나 막대와 같은 60px이고,
/// 최대 체력 +10마다 12px 길어진다(늘어난 몫이 눈에 보이게 — 스태미나 막대와 같은 꼴, 0104). 상한을 넘으면 더 길어지지 않는다.
const HP_BAR_H: f32 = 5.0;
const HP_BAR_PER_HP: f32 = 1.2;
const HP_BAR_MAX_W: f32 = 160.0;

/// 체력 막대의 길이(UI px): 최대 체력에 비례, `HP_BAR_MAX_W`까지.
pub fn hp_bar_w(max_hp: i32) -> f32 {
    (max_hp.max(0) as f32 * HP_BAR_PER_HP).min(HP_BAR_MAX_W)
}

/// 방금 잃은 몫(0143 "부서지는 체력 칸"의 막대 꼴, 0158 N0): 맞은 뒤 `HURT_PIP` 동안 채움 끝에 밝게 남는 체력 —
/// 처음 `HURT_PIP_HOLD`의 몫은 잃은 만큼 그대로 머물고, 그 뒤 끝까지 0으로 줄어든다. 로직 시계라 히트스톱 동안은 멈춰 있다.
pub fn hp_chip(since: f32, blow: i32) -> f32 {
    use crate::tuning::{HURT_PIP, HURT_PIP_HOLD};
    if !(0.0..HURT_PIP).contains(&since) || blow <= 0 {
        return 0.0;
    }
    let k = ((since / HURT_PIP - HURT_PIP_HOLD) / (1.0 - HURT_PIP_HOLD)).clamp(0.0, 1.0);
    blow as f32 * (1.0 - k)
}

/// 화면 가장자리의 붉은 테(0143): 가장자리에서 안으로 계단지게 옅어지는 띠 일곱 겹(도트 화면이라 매끈한 그러데이션 대신 계단).
/// `a` = 가장 바깥 띠의 불투명도. 붉은색은 바닥의 위험 예고와 같은 뜻("위험") — 예고는 바닥에, 이것은 화면 테두리에만.
fn draw_edge(s: f32, a: f32) {
    if a <= 0.004 {
        return;
    }
    const BANDS: usize = 7;
    let (sw, sh) = (screen_width(), screen_height());
    let step = (3.0 * s).max(2.0);
    for i in 0..BANDS {
        let k = 1.0 - i as f32 / BANDS as f32;
        let col = Color::new(0.86, 0.1, 0.16, a * k * k);
        let o = i as f32 * step;
        // 위·아래(가로 전체), 왼쪽·오른쪽(그 사이) — 겹치지 않게.
        draw_rectangle(o, o, sw - 2.0 * o, step, col);
        draw_rectangle(o, sh - o - step, sw - 2.0 * o, step, col);
        draw_rectangle(o, o + step, step, sh - 2.0 * (o + step), col);
        draw_rectangle(sw - o - step, o + step, step, sh - 2.0 * (o + step), col);
    }
}

/// 마지막 핵의 잔상(0216 W3 — `core_echo`): 화면 가장자리에서 안으로 옅어지는 차가운 흰빛 — 맞음 테(`draw_edge`)와 같은 계단 꼴이되
/// 붉지 않고, 위아래가 더 두껍다(눈꺼풀처럼). `k` = 세기 0..1. 글은 없다(무엇인지 말하지 않는다).
pub fn draw_echo(f: &Frame, k: f32) {
    if k <= 0.004 {
        return;
    }
    const BANDS: usize = 9;
    let (sw, sh) = (screen_width(), screen_height());
    let step = (4.0 * f.ui).max(2.0);
    for i in 0..BANDS {
        let fade = 1.0 - i as f32 / BANDS as f32;
        let col = Color::new(0.86, 0.92, 1.0, 0.55 * k * fade * fade);
        let o = i as f32 * step;
        let tall = step * 1.6;
        draw_rectangle(0.0, o * 1.6, sw, tall, col);
        draw_rectangle(0.0, sh - o * 1.6 - tall, sw, tall, col);
        draw_rectangle(o, 0.0, step, sh, col);
        draw_rectangle(sw - o - step, 0.0, step, sh, col);
    }
}

/// 든 무기로 못 쓰는 스킬의 그림 밝기(대기 중 0.45보다 어둡게 — 기다리면 되는 것과 갈린다).
const UNFIT_DIM: f32 = 0.18;

/// 스킬 칸 이름(키캡)의 글 크기.
const SKILL_LABEL: f32 = 0.7;

/// 오른쪽 아래 스킬 칸 둘의 자리(`draw_skills`와 화면 끝 표지 `edge_keep_out`이 같이 쓴다): 칸 한 변, 왼쪽 · 오른쪽 칸의 x, 칸의 위 y.
struct SkillSlots {
    side: f32,
    x0: f32,
    x1: f32,
    y: f32,
}

/// `label` = 칸 이름 글의 높이(`ui.px(SKILL_LABEL)`).
fn skill_slots(f: &Frame, label: f32) -> SkillSlots {
    let s = u(f);
    let (side, gap) = (15.0 * s, 4.0 * s);
    let x1 = f.ox + f.w - 8.0 * s - side;
    SkillSlots {
        side,
        x0: x1 - gap - side,
        x1,
        y: f.oy + f.h - 6.0 * s - label - side,
    }
}

/// `edge`: 맞음 테의 세기 배율(랩 `hurt.edge`, 0 = 끔 — 창이 위에 뜬 동안은 0).
/// 스킬 칸(0151): 오른쪽 아래 — 끼운 둘의 그림(터치 버튼과 같은 픽토그램) + 대기(위에서 덮였다 걷힌다) + 버튼 이름,
/// 그 위에 큰 기술 게이지(가득 차면 금빛으로 숨 쉰다). 터치는 화면 버튼이 같은 것을 보여 주므로 그리지 않는다.
/// `ready` = 칸마다 준비 0..1(`World::skill_ready`).
fn draw_skills(ui: &Ui, f: &Frame, w: &World, ready: [f32; 2]) {
    use crate::input::{self, Bind, Device};
    if input::device() == Device::Touch {
        return;
    }
    let s = u(f);
    let pl = &w.player;
    let SkillSlots { side, x0, x1, y } = skill_slots(f, ui.px(SKILL_LABEL));
    let label = SKILL_LABEL;
    let blink = pl.skill.denied > 0.0 && (w.time * 16.0) as i32 % 2 == 0;
    let b = input::bindings();
    // 부무기(0223): 스킬 칸 왼쪽에 바꿔 들 무기의 그림(흐리게 — 지금 든 것이 아니다) + 바꾸기 버튼의 키캡(0261).
    if let Some(sub) = pl.sub {
        let x = x0 - 26.0 * s - side;
        // 교체 공격의 창(0272 1b — 맞힌 직후·받아친 직후): 지금 바꾸면 들어오는 무기가 친다 — 테가 금빛으로, 그림이 밝게.
        // (보조특성의 표지는 두지 않는다 — 15px 슬롯 곁의 점 하나는 읽히지 않는다. 특성은 장비 탭이 말한다.)
        let strikes = w.swap_strikes();
        let (rim, dim) = if strikes {
            (GAUGE_FULL, 1.0)
        } else {
            (BAR_BG, 0.6)
        };
        draw_rectangle(x - s, y - s, side + 2.0 * s, side + 2.0 * s, rim);
        draw_rectangle(x, y, side, side, HP_OFF);
        let c = vec2(x + side * 0.5, y + side * 0.5);
        let r = crate::touch::ICON_N as f32 * s / 1.25 + 0.01;
        let tint = Color::new(1.0, 0.99, 0.95, 1.0);
        crate::touch::icon(crate::touch::attack_icon(sub), c, r, dim, tint);
        let cap = crate::ui::key(&input::bind_prompt(Bind::Swap));
        ui.text_center(&cap, x + side * 0.5, y + side + 2.5 * s, label, INK);
    } else if pl.shield.is_some() {
        // 보조무기 칸에 방패(0224): 같은 자리에 방패의 그림 + 쥐는 버튼(패링)의 키캡 — 두 손 무기를 들어 쉬고 있으면 흐리게.
        let x = x0 - 26.0 * s - side;
        draw_rectangle(x - s, y - s, side + 2.0 * s, side + 2.0 * s, BAR_BG);
        draw_rectangle(x, y, side, side, HP_OFF);
        let c = vec2(x + side * 0.5, y + side * 0.5);
        let r = crate::touch::ICON_N as f32 * s / 1.25 + 0.01;
        let tint = Color::new(1.0, 0.99, 0.95, 1.0);
        let dim = if w.can_block() { 0.6 } else { 0.2 };
        crate::touch::icon(crate::touch::Kind::Parry, c, r, dim, tint);
        let cap = crate::ui::key(&input::bind_prompt(Bind::Parry));
        ui.text_center(&cap, x + side * 0.5, y + side + 2.5 * s, label, INK);
    }
    for (i, (x, bind)) in [(x0, Bind::Skill1), (x1, Bind::Skill2)]
        .into_iter()
        .enumerate()
    {
        let k = ready[i].clamp(0.0, 1.0);
        draw_rectangle(x - s, y - s, side + 2.0 * s, side + 2.0 * s, BAR_BG);
        let back = if blink && k < 1.0 { DENIED } else { HP_OFF };
        draw_rectangle(x, y, side, side, back);
        // 픽토그램 한 칸 = UI 한 px(13칸 = 13 px).
        let c = vec2(x + side * 0.5, y + side * 0.5);
        let dim = if k < 1.0 { 0.45 } else { 1.0 };
        let tint = Color::new(1.0, 0.99, 0.95, 1.0);
        let r = crate::touch::ICON_N as f32 * s / 1.25 + 0.01;
        // 빈 칸(0166 — 아직 배운 스킬이 없다): 그림 없이 어두운 칸과 키 이름만(자리는 지킨다 — KB "빈 칸도 자리를 지킨다").
        let vacant = pl.skill.rank[i] == 0;
        if !vacant {
            crate::touch::icon(crate::touch::skill_icon(pl.skill.worn[i]), c, r, dim, tint);
        } else if pl.skill.known[i] > 0 {
            // 배웠지만 지금 든 무기로는 못 쓰는 스킬(0223 V3): 사라진 것이 아니다 — 아주 흐린 그림으로 자리를 남긴다(빈 칸과 갈린다).
            crate::touch::icon(
                crate::touch::skill_icon(pl.skill.worn[i]),
                c,
                r,
                UNFIT_DIM,
                tint,
            );
        }
        if k < 1.0 && !vacant {
            draw_rectangle(x, y, side, side * (1.0 - k), Color::new(0.0, 0.0, 0.0, 0.5));
        }
        // 스킬이 남긴 것이 이어지는 동안(0158 G2 — 되울림의 울림·잔불 흩기의 불티): 칸 아래에 줄어드는 밝은 띠.
        let live = w.skill_active(i);
        if live > 0.0 {
            draw_rectangle(x, y + side - 2.0 * s, side * live, 2.0 * s, GAUGE_FULL);
        }
        let name = match input::device() {
            Device::Pad => b.pad(bind).name(),
            _ => input::key_name(b.keys[bind as usize]),
        };
        // 칸의 버튼 이름도 키캡으로(0168 — 힌트·곁의 할 일과 같은 꼴).
        let cap = crate::ui::key(name);
        ui.text_center(&cap, x + side * 0.5, y + side + 2.5 * s, label, INK);
    }
    // 큰 기술 게이지: 칸 둘의 폭. 큰 기술을 아직 안 배웠으면(0172 — 단 0) 그리지 않는다.
    if pl.skill.ult_rank == 0 {
        return;
    }
    let (gx, gw, gh) = (x0, x1 + side - x0, 2.5 * s);
    let gy = y - 3.0 * s - gh;
    draw_rectangle(gx - s, gy - s, gw + 2.0 * s, gh + 2.0 * s, BAR_BG);
    // 몰아치기(0158 G2)가 이어지는 동안은 같은 막대가 남은 시간으로 줄어든다(밝은 금빛 — 그동안 차오르는 게이지는 끝난 뒤에 보인다).
    let (fill, col) = gauge_bar(pl.skill.gauge, w.ult_active(), w.time);
    draw_rectangle(gx, gy, gw * fill, gh, col);
}

/// 큰 기술 막대의 (채움 0..1, 빛깔): 몰아치기가 이어지는 동안(`active` > 0)은 남은 몫, 아니면 게이지 — 가득이면 금빛으로 숨 쉰다.
pub fn gauge_bar(gauge: f32, active: f32, time: f32) -> (f32, Color) {
    if active > 0.0 {
        (active.clamp(0.0, 1.0), GAUGE_FULL)
    } else if gauge >= 1.0 {
        let p = 0.75 + 0.25 * (time * 5.0).sin_d();
        (1.0, Color::new(1.0, 0.86 * p + 0.1, 0.45 * p, 1.0))
    } else {
        (gauge.clamp(0.0, 1.0), GAUGE)
    }
}

/// 튜토리얼의 힌트 판(0167 → 0171 "잘 눈에 안 띈다"): 화면 아래 가운데의 어두운 판 + 위쪽 호박색 줄. 안에 걸음 점
/// (지난 것 민트 · 지금 호박 · 남은 것 빈 고리 — "[2/7]"을 대신한다), 큰 머리 줄(키캡 + 할 일 + 세는 수는 호박색으로
/// 따로), 작은 풀이 줄. 걸음이 막 바뀐 동안(`fresh` 초)은 머리 줄이 민트로 밝았다가 가라앉는다. 터치의 엄지 자리
/// (왼쪽 스틱·오른쪽 버튼 호)를 피해 가운데 폭 안에서 — 넘치는 풀이는 줄을 바꾸고 판이 위로 자란다.
/// 판의 자리는 `hint_box`가 정한다(곁의 할 일 글이 그 위로 비킨다).
fn draw_hint(ui: &Ui, f: &Frame, h: &Hint, fresh: f32) {
    let s = u(f);
    let lay = hint_box(ui, f, h);
    let r = lay.rect;
    draw_rectangle(r.x, r.y, r.w, r.h, HINT_PANEL);
    draw_rectangle(r.x, r.y, r.w, (1.5 * s).round().max(1.0), AMBER);
    #[cfg(feature = "dev")]
    crate::ui::check::frame(r);
    let cx = r.x + r.w * 0.5;
    // 걸음 점(상황 힌트는 없다 — 0209 T2).
    let n = crate::tutorial::DONE as usize;
    let pitch = HINT_DOT_PITCH * s;
    let mut y = r.y + HINT_PAD_TOP * s;
    let dy = y + HINT_DOT * s;
    for i in 0..n * h.at.is_some() as usize {
        let dx = cx + (i as f32 - (n as f32 - 1.0) * 0.5) * pitch;
        match i.cmp(&(h.at.unwrap_or(0) as usize)) {
            std::cmp::Ordering::Less => draw_circle(dx, dy, HINT_DOT * s * 0.8, crate::ui::MINT),
            std::cmp::Ordering::Equal => {
                draw_circle(dx, dy, HINT_DOT * s * 1.25, crate::ui::SHADOW);
                draw_circle(dx, dy, HINT_DOT * s, AMBER);
            }
            std::cmp::Ordering::Greater => {
                draw_circle_lines(dx, dy, HINT_DOT * s * 0.8, s.max(1.0), DIM)
            }
        }
    }
    if h.at.is_some() {
        y += (HINT_DOT * 2.0 + HINT_GAP) * s;
    }
    // 머리 줄: 키캡 + 할 일 + 세는 수.
    let k = (fresh / crate::tutorial::FRESH_TIME).clamp(0.0, 1.0);
    let mix = |a: f32, b: f32| a + (b - a) * k;
    let ink = Color::new(
        mix(INK.r, crate::ui::MINT.r),
        mix(INK.g, crate::ui::MINT.g),
        mix(INK.b, crate::ui::MINT.b),
        1.0,
    );
    let hk = lay.head_k;
    let mut x = cx - lay.head_w * 0.5;
    if !h.key.is_empty() {
        ui.text(&h.key, x, y, hk, ink);
        x += ui.width(&h.key, hk) + lay.gap;
    }
    ui.text(h.text, x, y, hk, ink);
    x += ui.width(h.text, hk);
    if let Some(c) = &lay.count {
        let ck = hk * HINT_COUNT_K;
        // 작은 글을 큰 글의 밑줄 가까이에 앉힌다.
        let cy = y + (ui.px(hk) - ui.px(ck)) * 0.7;
        ui.text(c, x + lay.gap * 1.6, cy, ck, AMBER);
    }
    y += ui.px(hk) + HINT_GAP * 0.5 * s;
    let soft = Color::new(INK.r, INK.g, INK.b, 0.8);
    for line in &lay.more {
        ui.text_center(line, cx, y, HINT_MORE_SCALE, soft);
        y += ui.px(HINT_MORE_SCALE) * HINT_LINE;
    }
}

/// 힌트 판이 차지하는 자리 — 가장자리 화살·종소리 물결이 그 위로 비킨다(판에 겹치면 글도 화살도 안 읽힌다).
pub fn hint_rect(ui: &Ui, f: &Frame, h: &Hint) -> Rect {
    hint_box(ui, f, h).rect
}

/// 힌트 판의 자리와 그 안의 글 배치(그리기와 곁의 할 일 글이 같이 읽는다).
struct HintBox {
    rect: Rect,
    head_k: f32,
    head_w: f32,
    gap: f32,
    count: Option<String>,
    more: Vec<String>,
}

fn hint_box(ui: &Ui, f: &Frame, h: &Hint) -> HintBox {
    let s = u(f);
    let pad = HINT_PAD_X * s;
    let room = f.w * HINT_W - pad * 2.0;
    let count = h.count.map(|(a, b)| format!("{a} / {b}"));
    let head = |k: f32| {
        let gap = ui.px(k) * 0.35;
        let kw = if h.key.is_empty() {
            0.0
        } else {
            ui.width(&h.key, k) + gap
        };
        let cw = count
            .as_ref()
            .map_or(0.0, |c| gap * 1.6 + ui.width(c, k * HINT_COUNT_K));
        (kw + ui.width(h.text, k) + cw, gap)
    };
    // 머리 줄이 폭을 넘으면 글을 줄인다(줄을 바꾸지 않는다 — 키캡과 할 일이 갈라지면 안 읽힌다).
    let (w1, _) = head(HINT_SCALE);
    let head_k = HINT_SCALE * (room / w1.max(1.0)).min(1.0);
    let (head_w, gap) = head(head_k);
    let more = if h.more.is_empty() {
        Vec::new()
    } else {
        crate::ui::wrap(ui, h.more, room, HINT_MORE_SCALE)
    };
    let more_w = more
        .iter()
        .map(|l| ui.width(l, HINT_MORE_SCALE))
        .fold(0.0, f32::max);
    let dots = h.at.is_some() as u8 as f32;
    let dots_w = HINT_DOT_PITCH * s * crate::tutorial::DONE as f32 * dots;
    let w = (head_w.max(more_w).max(dots_w) + pad * 2.0)
        .max(HINT_MIN_W * s)
        .min(f.w * HINT_W);
    let hh = (HINT_PAD_TOP + (HINT_DOT * 2.0 + HINT_GAP) * dots + HINT_GAP * 0.5 + HINT_PAD_BOTTOM)
        * s
        + ui.px(head_k)
        + ui.px(HINT_MORE_SCALE) * HINT_LINE * more.len() as f32;
    let (cx, bottom) = (f.ox + f.w * 0.5, f.oy + f.h - HINT_FLOOR * s);
    HintBox {
        rect: Rect::new(
            (cx - w * 0.5).round(),
            (bottom - hh).round(),
            w.round(),
            hh.round(),
        ),
        head_k,
        head_w,
        gap,
        count,
        more,
    }
}

/// 버튼 + 할 일 한 줄을 가운데에: 버튼 이름은 키캡(`ui::key` — 어두운 칸 + 테 + 밝은 글, 버튼처럼 보인다), 할 일은
/// 제 빛으로. 이름이 없는 장치(터치)는 글만.
fn key_line(ui: &Ui, key: &str, text: &str, cx: f32, y: f32, k: f32, color: Color) {
    if key.is_empty() {
        ui.text_center(text, cx, y, k, color);
        return;
    }
    let cap = crate::ui::key(key);
    let gap = ui.px(k) * 0.35;
    let (kw, tw) = (ui.width(&cap, k), ui.width(text, k));
    let x = cx - (kw + gap + tw) * 0.5;
    ui.text(&cap, x, y, k, color);
    ui.text(text, x + kw + gap, y, k, color);
}

/// 힌트 판(0171): 폭의 상한(화면 폭의 몫 — 터치의 엄지 자리 사이)·가장 좁은 폭·글 크기(머리 줄 · 세는 수는 그 몫 ·
/// 풀이 줄)·줄 높이. 나머지는 480×270 기준 px: 옆·위·아래 여백, 걸음 점의 반지름·간격, 줄 사이, 화면 바닥에서 뜬 높이.
const HINT_W: f32 = 0.5;
const HINT_MIN_W: f32 = 132.0;
const HINT_SCALE: f32 = 1.2;
const HINT_COUNT_K: f32 = 0.85;
const HINT_MORE_SCALE: f32 = 0.8;
const HINT_LINE: f32 = 1.12;
const HINT_PAD_X: f32 = 9.0;
const HINT_PAD_TOP: f32 = 4.5;
const HINT_PAD_BOTTOM: f32 = 3.5;
const HINT_DOT: f32 = 1.7;
const HINT_DOT_PITCH: f32 = 7.0;
const HINT_GAP: f32 = 3.0;
const HINT_FLOOR: f32 = 3.0;
/// 힌트 판의 면(큰 창의 `ui::PANEL`보다 조금 비친다 — 싸움 화면 위라 바닥이 아주 가리지는 않게).
const HINT_PANEL: Color = Color::new(0.07, 0.05, 0.09, 0.86);

/// HUD가 판 밖에서 받는 것(앱이 정한다): 창이 위에 떴나 · 맞음 테의 세기(설정) · 스킬 칸 둘의 준비 몫 · 튜토리얼의 힌트와 그
/// 밝은 시간(0171 — 곁의 할 일 글이 힌트 판 위로 비키게 HUD가 같이 놓는다).
pub struct Opts<'a> {
    pub under_menu: bool,
    pub edge: f32,
    /// 피격 밝기(설정 0..1): 맞은 순간의 붉은 테에만 곱한다 — 한 대 남았을 때의 숨은 그대로.
    pub hit_flash: f32,
    pub skills: [f32; 2],
    pub hint: Option<(&'a Hint, f32)>,
    /// 곁의 할 일(`App::near` — 터치 버튼의 그림과 같은 답).
    pub near: Option<crate::stage::Near>,
}

pub fn draw(ui: &Ui, f: &Frame, w: &World, run: Option<&StageRun>, o: &Opts) {
    let Opts {
        under_menu,
        edge,
        hit_flash,
        skills,
        hint,
        near,
    } = *o;
    let s = u(f);
    draw_hurt_edge(w, s, edge, hit_flash);
    let Corners {
        x0,
        y0,
        top_right,
        right_left,
    } = corners(f);
    draw_hp(w, x0, y0, s);
    draw_stamina(w, x0, y0, s);
    draw_flasks(w, x0, y0, s);
    draw_embers(ui, w, x0, y0, s);
    draw_ranged(w, x0, y0, s);

    draw_skills(ui, f, w, skills);

    let Some(run) = run else {
        // 스테이지가 없는 개발 시험장에서도 곁의 할 일은 말한다(수문 손잡이 — 0390).
        if !draw_hold_prompt(ui, f, w.hold_prompt(), under_menu) {
            draw_near(ui, f, near, s, None, false, under_menu);
        }
        return;
    };
    // 곁의 할 일(0105·0064 M3 → 0166 `StageRun::near` — 터치 버튼의 그림과 같은 답): "키 줍기"·"키 열기"·… ·"키 쉬기".
    // 쉼터 곁인데 적이 가까우면 쉴 수 없다는 한 줄.
    // 튜토리얼의 힌트 판(0171)이 떠 있으면 그 위로 비킨다. 보스 띠가 같은 자리를 쓰는 동안은 힌트를 그리지 않는다.
    // 0209 T1: 몸의 걸음(걷기~패링) 동안인가 — 화로 곁의 "쉬기"를 흐리게 한다(판이 늦게 떠도).
    let body_steps =
        hint.is_some_and(|(h, _)| h.at.is_some_and(|a| a < crate::tutorial::AFTER_BASICS));
    // 0209 T1: 시작 이야기·구역 카드가 뜬 동안은 판을 늦춘다(글 넷이 한꺼번에 겹쳤다).
    let hint = hint.filter(|_| {
        !under_menu && run.boss_bar(w).is_none() && run.intro <= 0.0 && run.card.is_none()
    });
    let hint_top = hint.map(|(h, _)| hint_box(ui, f, h).rect.y);
    if !draw_hold_prompt(ui, f, w.hold_prompt(), under_menu) {
        draw_near(ui, f, near, s, hint_top, body_steps, under_menu);
    }
    if let Some((h, fresh)) = hint {
        draw_hint(ui, f, h, fresh);
    }
    let cx = f.ox + f.w * 0.5;
    draw_objective(ui, f, run, s, (top_right, right_left), under_menu);
    draw_card(ui, f, run, s, cx, under_menu);
    draw_intro(ui, f, run, cx, under_menu);
    draw_boss_bar(ui, f, w, run, s, cx, under_menu);
}

/// 위 두 구석의 자리(`draw`와 화면 끝 표지 `edge_keep_out`이 같이 쓴다): 왼쪽 위 몸 상태 묶음의 시작(`x0`, `y0`)과 오른쪽 위 목표 줄의 높이.
struct Corners {
    x0: f32,
    y0: f32,
    top_right: f32,
    /// 터치: 오른쪽 위 글이 쓸 수 있는 왼쪽 끝(큰 기술 버튼의 오른쪽 — `touch::top_right_left`). 터치가 아니면 없다.
    right_left: Option<f32>,
}

/// 오른쪽 위 목표 줄의 줄들 · 그 상자 · 글의 배(QA #139 의견 2 — 0392 9절 6): 오른쪽 끝 `right`에 붙여 `top`부터 내려 쓴다. 터치면
/// 왼쪽 끝 `left`(큰 기술 버튼의 오른쪽) 안으로 접는다 — 긴 줄이 버튼의 테두리에 걸리지 않게. 접힌 줄은 **두 줄까지**다: 그 밑은
/// 락온 버튼이라(v0.15.0 QA — 영어 줄이 세 줄로 접혀 셋째 줄이 락온 버튼에 닿았다) 두 줄을 넘으면 글을 한 단씩 줄여 본다
/// (`OBJECTIVE_SHRINK`). 그리기(`draw_objective`)와 화면 끝 표지가 비킬 자리(`edge_keep_out`)가 같이 쓴다. `px` = 배 1의 글 크기
/// (화면의 UI 배율이 든 값 — `Ui::px(1.0)`), `measure(글, 배)` = 글의 폭.
pub(crate) fn objective_rows(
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
/// 터치에서 접힌 목표 줄의 줄 수 — 그 밑은 락온 버튼이다(`touch::tests::top_right_text_and_centred_notices_keep_off_the_phone_buttons`).
pub(crate) const OBJECTIVE_ROWS: usize = 2;
/// 두 줄을 넘는 목표 줄이 차례로 줄여 보는 글의 배.
const OBJECTIVE_SHRINK: [f32; 2] = [0.86, 0.74];

/// 가운데에 맞춘 글 덩이를 터치 버튼 사이에 접는다(v0.15.0 QA — 살핀 글 상자와 깨어나는 카드가 휴대폰에서 버튼을 덮었다): 줄 수를
/// 하나씩 늘려 가며 그 높이의 띠 `(위, 아래)`에서 쓸 수 있는 폭 `room(띠)`에 접어, 접힌 줄 수가 그 띠에 드는 첫 짜임을 돌려준다 —
/// 줄이 늘면 띠가 길어져 더 아래의 버튼까지 비켜야 하기 때문이다. 새긴 줄(`\n`)마다 먼저 끊는다. 돌려주는 것은 줄들과 그때의 폭.
/// `lead` = 띠의 높이에 더할 여백(판의 안쪽 여백 · 밑줄), `pitch` = 줄 사이, `max` = 늘려 볼 줄 수의 끝.
pub(crate) fn fold_between(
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
pub(crate) fn card_rows(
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

/// 새긴 돌 글 판(`App::draw_stone_card` — 0129 C4)의 자리(화면 높이의 몫) · 줄 사이(글 크기의 배) · 안쪽 여백(기준 px)과 그 위아래
/// 몫 · 터치에서 늘려 볼 줄 수의 끝.
pub(crate) const STONE_Y: f32 = 0.14;
pub(crate) const STONE_PITCH: f32 = 1.45;
pub(crate) const STONE_PAD: f32 = 8.0;
pub(crate) const STONE_PAD_HIGH: f32 = 1.6;
pub(crate) const STONE_ROWS: usize = 8;

/// 새긴 돌 글 판의 글이 쓸 수 있는 폭: 늘 `max_w`까지, 터치(`phone` = 화면 폭 · 높이 · 가운데 x)면 그 띠의 버튼 사이에서 판의 양쪽
/// 여백을 뺀 만큼까지.
pub(crate) fn stone_room(
    max_w: f32,
    pad: f32,
    phone: Option<(f32, f32, f32)>,
    band: (f32, f32),
) -> f32 {
    match phone {
        Some((w, h, cx)) => max_w.min(crate::touch::centre_room(w, h, cx, band) - pad * 2.0),
        None => max_w,
    }
}

/// 새긴 돌 글 판의 짜임(순수 — 시험): 줄들과 글의 배. 터치(`phone`)에서는 그 높이의 버튼 사이로 접고(`fold_between`), 그래서 판이
/// 화면 반을 넘으면(좁은 휴대폰 — 줄이 늘수록 더 아래의 버튼까지 비켜 폭이 줄어든다) 글을 한 단씩 줄여 본다(`STONE_SHRINK`).
/// `top` = 판의 위, `pad` = 안쪽 여백, `px` = 배 1의 글 크기, `measure(글, 배)` = 폭.
pub(crate) fn stone_rows(
    text: &str,
    (top, pad): (f32, f32),
    max_w: f32,
    px: f32,
    phone: Option<(f32, f32, f32)>,
    measure: impl Fn(&str, f32) -> f32,
) -> (Vec<String>, f32) {
    let fold = |k: f32| {
        fold_between(
            text,
            (top, pad * STONE_PAD_HIGH, px * k * STONE_PITCH),
            STONE_ROWS,
            |band| stone_room(max_w, pad, phone, band),
            |t| measure(t, k),
        )
        .0
    };
    let mut out = (fold(1.0), 1.0);
    let Some((_, h, _)) = phone else {
        return out;
    };
    for &k in &STONE_SHRINK {
        let bottom = top + pad * STONE_PAD_HIGH + px * out.1 * STONE_PITCH * out.0.len() as f32;
        if bottom <= h * 0.5 {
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
pub(crate) fn toast_rows(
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
pub(crate) const CARD_PITCH: f32 = 1.15;
pub(crate) const CARD_RULE: f32 = 0.3;
/// 구역 카드의 자리(화면 높이의 몫)와 폭(화면 폭의 몫 — 0104 F4).
pub(crate) const CARD_Y: f32 = 0.16;
pub(crate) const CARD_WIDE: f32 = 0.62;
/// 터치에서 한 줄 카드의 배가 이 밑이면 접는다 · 접은 카드의 배 · 접는 줄 수의 끝.
const CARD_FOLD: f32 = 1.2;
const CARD_FOLD_K: f32 = 1.3;
const CARD_ROWS: usize = 3;

fn corners(f: &Frame) -> Corners {
    let s = u(f);
    // 터치면 왼쪽 위 멈춤 버튼을 비킨다(2026-11-06).
    let touch = crate::input::device() == crate::input::Device::Touch;
    // `hud_inset`은 화면 왼쪽 끝부터 잰 폭(안전 영역 왼쪽 포함) — `f`는 이미 안전 영역 안이니(`Frame::safe`) 왼쪽 끝만큼 뺀다.
    let inset = if touch {
        (crate::touch::hud_inset(screen_width(), screen_height()) - f.ox).max(0.0)
    } else {
        0.0
    };
    // 오른쪽 위의 목표 줄은 터치의 버튼 줄(시점·땅 돌리기, 0184) 밑으로.
    let top_right = if touch {
        (f.oy + 8.0 * s).max(crate::touch::top_right_drop(
            screen_width(),
            screen_height(),
        ))
    } else {
        f.oy + 8.0 * s
    };
    Corners {
        x0: f.ox + 8.0 * s + inset,
        y0: f.oy + 8.0 * s,
        top_right,
        right_left: touch.then(|| crate::touch::top_right_left(screen_width(), screen_height())),
    }
}

/// 화면 끝 표지(목표 화살)가 비킬 HUD의 자리(17차 QA — 휴대폰 가로에서 목표 화살이 모서리로 가면 체력 줄 · 터치 버튼과, 위로 가면
/// 목표 글과 겹쳤다): 왼쪽 위 몸 상태 묶음(화면 구석부터 — 체력 · 기력 · 등잔 · 원거리 칸 · 잔불), 오른쪽 위 목표 줄, 터치 버튼마다
/// 둘레 네모(`buttons` — 터치가 아니면 비어 있다). 그리는 함수와 같은 셈(`corners`)이라 따로 어긋나지 않는다.
pub fn edge_keep_out(
    ui: &Ui,
    f: &Frame,
    w: &World,
    run: Option<&StageRun>,
    buttons: &[crate::touch::Button],
) -> Vec<Rect> {
    let s = u(f);
    let Corners {
        x0,
        y0,
        top_right,
        right_left,
    } = corners(f);
    let pl = &w.player;
    let flasks = pl.flask_max.max(pl.flask) as f32;
    let base = SPECS[idx(P::StaminaMax)].def.max(1.0);
    let wide = (hp_bar_w(pl.max_hp.max(pl.hp).max(1)) * s)
        .max(60.0 * s * w.stats.max_stamina().max(1.0) / base)
        // 등잔 줄 + 원거리 칸 셋(`draw_ranged` — 칸 사이 8).
        .max(flasks * FLASK_PITCH * s + 6.0 * s + 3.0 * 8.0 * s)
        .max(40.0 * s);
    let mut out = vec![Rect::new(
        f.ox,
        f.oy,
        x0 - f.ox + wide + 2.0 * s,
        y0 - f.oy + 37.0 * s,
    )];
    if let Some(o) = run.and_then(|r| r.objective) {
        let (_, r, _) = objective_rows(
            &format!("◇ {}", tr(o)),
            (f.ox + f.w - 8.0 * s, top_right),
            right_left,
            ui.px(1.0),
            |t, k| ui.width(t, k),
        );
        out.push(Rect::new(r.x, r.y, r.w + 8.0 * s, r.h));
    }
    // 키보드 · 패드의 스킬 칸(18차 QA — 작은 창에서 화살이 Q 칸에 겹쳤다): 부무기 · 방패 칸부터 화면 오른쪽 아래 구석까지, 위로는 큰
    // 기술 게이지까지(배우기 전에도 자리를 잡는다). 터치는 화면 버튼이 같은 것이라 `buttons`가 맡는다.
    if crate::input::device() != crate::input::Device::Touch {
        out.push(skill_keep_out(
            f,
            ui.px(SKILL_LABEL),
            pl.sub.is_some() || pl.shield.is_some(),
        ));
    }
    out.extend(buttons.iter().map(|b| {
        Rect::new(
            b.center.x - b.radius,
            b.center.y - b.radius,
            b.radius * 2.0,
            b.radius * 2.0,
        )
    }));
    out
}

/// 스킬 칸 묶음의 네모(`edge_keep_out`): 부무기 · 방패 칸이 있으면(`side_slot`) 그 칸부터 오른쪽 아래 구석까지, 위로는 큰 기술 게이지의
/// 테까지 — `draw_skills`와 같은 셈(`skill_slots`).
fn skill_keep_out(f: &Frame, label: f32, side_slot: bool) -> Rect {
    let s = u(f);
    let SkillSlots { side, x0, y, .. } = skill_slots(f, label);
    let left = if side_slot { x0 - 26.0 * s - side } else { x0 } - s;
    let top = y - 3.0 * s - 2.5 * s - s;
    Rect::new(left, top, f.ox + f.w - left, f.oy + f.h - top)
}

/// 화면 끝 표지의 자리(`at` — 설 수 있는 네모 `bounds`(`notch_bounds`)의 끝에 붙은)가 HUD 자리(`keep`)에 걸리면 **붙은 끝을 따라**
/// 그 자리 밖으로 민다(17차 QA): 왼쪽 · 오른쪽 끝이면 위나 아래로, 위 · 아래 끝이면 왼쪽이나 오른쪽으로 — 가까운 쪽, `bounds`를 벗어나면
/// 다른 쪽. 표지의 몸 반쯤(`pad`)을 띄운다. 이어진 자리(줄지은 버튼)는 한 덩어리로 보고 그 덩어리 밖으로(18차 QA). 끝 전체가 막혔으면
/// 끝을 떠나 화면 안쪽으로 그 자리 너머까지 들인다(19차 QA — 전에는 그대로 두어 버튼 위에 남았다).
pub fn off_the_hud(at: Vec2, bounds: Rect, keep: &[Rect], pad: f32) -> Vec2 {
    let (x0, y0, x1, y1) = (bounds.x, bounds.y, bounds.x + bounds.w, bounds.y + bounds.h);
    // 붙은 끝: 가장 가까운 변.
    let side = [at.x - x0, x1 - at.x, at.y - y0, y1 - at.y];
    let along_y = side[0].min(side[1]) <= side[2].min(side[3]);
    // 끝을 따라 가로지르는 자리마다 막힌 구간(18차 QA — 줄지은 터치 버튼: 한 버튼 밖으로 민 자리가 이웃 버튼에 걸렸다). 겹치거나
    // 맞닿은 구간은 하나로 잇는다 — 그래야 줄 전체의 끝으로 비킨다.
    let (cross, v, min, max) = if along_y {
        (at.x, at.y, y0, y1)
    } else {
        (at.y, at.x, x0, x1)
    };
    let mut spans: Vec<(f32, f32)> = keep
        .iter()
        .filter_map(|r| {
            let (c0, c1, a0, a1) = if along_y {
                (r.x, r.x + r.w, r.y, r.y + r.h)
            } else {
                (r.y, r.y + r.h, r.x, r.x + r.w)
            };
            (cross > c0 - pad && cross < c1 + pad).then_some((a0 - pad, a1 + pad))
        })
        .collect();
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut merged: Vec<(f32, f32)> = Vec::with_capacity(spans.len());
    for (lo, hi) in spans {
        match merged.last_mut() {
            Some(last) if lo <= last.1 => last.1 = last.1.max(hi),
            _ => merged.push((lo, hi)),
        }
    }
    let Some(&(lo, hi)) = merged.iter().find(|(lo, hi)| v > *lo && v < *hi) else {
        return at;
    };
    let mut picks = [lo, hi];
    if (v - lo).abs() > (hi - v).abs() {
        picks.swap(0, 1);
    }
    if let Some(&n) = picks.iter().find(|&&n| (min..=max).contains(&n)) {
        return if along_y {
            vec2(at.x, n)
        } else {
            vec2(n, at.y)
        };
    }
    // 끝 전체가 막혔다(19차 QA — iPhone 가로의 오른쪽 끝은 터치 버튼이 위에서 아래까지 이어진다): 끝을 떠나 화면 안쪽으로, 걸린 자리의
    // 안쪽 테 너머까지 들인다. 들인 자리가 또 걸리면 그 너머로(몇 번). 안쪽 끝(`bounds`)에 닿으면 거기서 멈춘다.
    let inward = if along_y {
        if side[1] < side[0] {
            -1.0
        } else {
            1.0
        }
    } else if side[3] < side[2] {
        -1.0
    } else {
        1.0
    };
    let mut p = at;
    for _ in 0..4 {
        let hit: Vec<&Rect> = keep
            .iter()
            .filter(|r| {
                p.x > r.x - pad && p.x < r.x + r.w + pad && p.y > r.y - pad && p.y < r.y + r.h + pad
            })
            .collect();
        if hit.is_empty() {
            break;
        }
        let past = hit
            .iter()
            .map(|r| {
                let (a0, a1) = if along_y {
                    (r.x, r.x + r.w)
                } else {
                    (r.y, r.y + r.h)
                };
                if inward < 0.0 {
                    a0 - pad
                } else {
                    a1 + pad
                }
            })
            .fold(if along_y { p.x } else { p.y }, |c, n| {
                if inward < 0.0 {
                    c.min(n)
                } else {
                    c.max(n)
                }
            });
        if along_y {
            p.x = past.clamp(x0, x1);
        } else {
            p.y = past.clamp(y0, y1);
        }
    }
    p
}

/// 맞음 테(0143): 맞은 순간의 번쩍임 · 한 대 남았을 때의 숨(0278 R25c — `draw`의 구역).
fn draw_hurt_edge(w: &World, s: f32, edge: f32, hit_flash: f32) {
    // 맞음 테(0143 — "맞았는지 잘 모르겠음"): 맞은 순간 화면 가장자리가 붉게 번쩍였다 사라지고, 체력이 한 대 몫만 남으면 옅게 숨 쉰다.
    // HUD 글·막대보다 먼저 그려 그 아래에 깔린다.
    use crate::tuning::HURT_EDGE_ALPHA;
    let pl = &w.player;
    let hit = hurt_edge_k(pl.hurt.since, pl.hurt.blow) * HURT_EDGE_ALPHA * hit_flash;
    let low = if low_hp(pl.hp, pl.max_hp) {
        0.1 + 0.08 * (0.5 + 0.5 * (w.time * 4.2).sin_d())
    } else {
        0.0
    };
    draw_edge(s, hit.max(low) * edge.clamp(0.0, 2.0));
}

/// 체력 막대(0158 N0 · 0143 — 0278 R25c `draw`의 구역).
fn draw_hp(w: &World, x0: f32, y0: f32, s: f32) {
    // 체력: 막대(0158 N0 — 하트 칸에서). 길이 = 최대 체력, 어두운 바탕 위에 남은 몫.
    let pl = &w.player;
    let max_hp = pl.max_hp.max(pl.hp).max(1);
    // 맞으면(0143) 체력 막대가 잠깐 떨리고, 잃은 몫은 채움 끝에 밝게 남았다 줄어든다. 한 대 남으면 채움이 붉게 뛴다.
    use crate::tuning::HURT_HP_SHAKE;
    let jolt = (1.0 - pl.hurt.since / HURT_HP_SHAKE).clamp(0.0, 1.0);
    let hx = x0 + (w.time * 80.0).sin_d() * 2.5 * s * jolt;
    let (hy, hw, hh) = (y0 + 1.5 * s, hp_bar_w(max_hp) * s, HP_BAR_H * s);
    let per = hw / max_hp as f32;
    let beat = if low_hp(pl.hp, pl.max_hp) {
        0.5 + 0.5 * (w.time * 4.2).sin_d()
    } else {
        0.0
    };
    draw_rectangle(hx - s, hy - s, hw + 2.0 * s, hh + 2.0 * s, BAR_BG);
    draw_rectangle(hx, hy, hw, hh, HP_OFF);
    let fill = pl.hp.clamp(0, max_hp) as f32 * per;
    draw_rectangle(
        hx,
        hy,
        fill,
        hh,
        Color::new(
            HP_ON.r + (1.0 - HP_ON.r) * beat,
            HP_ON.g * (1.0 - 0.55 * beat),
            HP_ON.b * (1.0 - 0.3 * beat),
            1.0,
        ),
    );
    // 방금 잃은 몫: 채움 끝에서 최대까지만(그 사이 회복했으면 남은 자리만큼).
    let chip = (hp_chip(pl.hurt.since, pl.hurt.blow) * per).min(hw - fill);
    if chip > 0.0 {
        draw_rectangle(hx + fill, hy, chip, hh, Color::new(1.0, 0.96, 0.9, 1.0));
    }
}

/// 기력 막대(0018 · 0088 · 박자 타의 금빛 0076 — 0278 R25c `draw`의 구역).
fn draw_stamina(w: &World, x0: f32, y0: f32, s: f32) {
    let pl = &w.player;
    // 스태미나(0018): 모자라서 막히면 잠깐 붉게 깜빡인다(막은 이유가 보이게 — KB action-reuse-gating).
    // 레벨 기력(0104)이 오르면 막대가 길어진다(소울류 — 늘어난 몫이 눈에 보이게, 0096 L2).
    let base = SPECS[idx(P::StaminaMax)].def.max(1.0);
    let smax = w.stats.max_stamina().max(1.0);
    let k = (pl.stamina / smax).clamp(0.0, 1.0);
    let (bx, by, bw, bh) = (x0, y0 + 11.0 * s, 60.0 * s * smax / base, 2.0 * s);
    // 막혔을 때(0088): 깜빡임에 더해 막대가 좌우로 떨린다(줄어들며). 다 쓴 동안은 붉은 테가 천천히 숨 쉰다(지금 막히는 상태).
    let shake = (pl.stamina_denied / crate::tuning::STAMINA_DENIED_SHOW).clamp(0.0, 1.0);
    let bx = bx + (w.time * 70.0).sin_d() * 2.0 * s * shake;
    draw_rectangle(bx, by, bw, bh, BAR_BG);
    if pl.stamina <= 0.0 {
        let p = 0.5 + 0.5 * (w.time * 5.0).sin_d();
        let o = s;
        draw_rectangle_lines(
            bx - o,
            by - o,
            bw + 2.0 * o,
            bh + 2.0 * o,
            s.max(1.0),
            Color::new(1.0, 0.3, 0.25, 0.35 + 0.45 * p),
        );
    }
    let blink = pl.stamina_denied > 0.0 && (w.time * 16.0) as i32 % 2 == 0;
    draw_rectangle(bx, by, bw * k, bh, if blink { DENIED } else { STAMINA });
    // 박자 타(0076): 스태미나를 안 썼다 — 막대가 금빛으로 반짝였다 식는다(막대 위아래로 한 줄씩 넓게).
    let shots = matches!(pl.weapon.def().rb, Rb::Shot { .. });
    if pl.beat.since < BEAT_GLINT && !shots {
        let g = 1.0 - pl.beat.since / BEAT_GLINT;
        let col = Color::new(1.0, 0.92, 0.64, 0.7 * g);
        draw_rectangle(bx, by - s, bw * k, bh + 2.0 * s, col);
    }
}

/// 등잔(0031 — 0278 R25c `draw`의 구역).
fn draw_flasks(w: &World, x0: f32, y0: f32, s: f32) {
    let pl = &w.player;
    // 등잔(0031): 남은 것은 불 켠 등잔, 쓴 것은 꺼진 등잔. 못 마시면(가득·0) 잠깐 깜빡인다.
    let fblink = pl.flask_denied > 0.0 && (w.time * 16.0) as i32 % 2 == 0;
    for i in 0..pl.flask_max.max(pl.flask) {
        let (lx, ly) = (x0 + i as f32 * FLASK_PITCH * s, y0 + 16.0 * s);
        let lit = i < pl.flask;
        let body = match (fblink, lit) {
            (true, _) => DENIED,
            (false, true) => FLASK_ON,
            (false, false) => HP_OFF,
        };
        draw_rectangle(lx, ly + 3.0 * s, 5.0 * s, 4.0 * s, body);
        draw_rectangle(lx + 1.0 * s, ly + 2.0 * s, 3.0 * s, 1.0 * s, body);
        if lit {
            let c = vec2(lx + 2.5 * s, ly + 0.5 * s);
            draw_triangle(
                c + vec2(0.0, -1.5 * s),
                c + vec2(1.3 * s, 1.5 * s),
                c + vec2(-1.3 * s, 1.5 * s),
                FLASK_FLAME,
            );
        }
    }
}

/// 잔불(0064 M1 — 0278 R25c `draw`의 구역).
fn draw_embers(ui: &Ui, w: &World, x0: f32, y0: f32, s: f32) {
    // 잔불(0064 M1): 등잔 줄 아래에 호박 마름모 + 수. 주우면 잠깐 커진다. 하나도 없으면 그리지 않는다.
    if w.embers() > 0 {
        let pop = 1.0 + 0.35 * (1.0 - ((w.time - w.ember_at) / EMBER_POP).clamp(0.0, 1.0));
        let c = vec2(x0 + 3.0 * s, y0 + 33.0 * s);
        let r = 3.0 * s * pop;
        draw_triangle(
            c + vec2(0.0, -r),
            c + vec2(r * 0.8, 0.0),
            c + vec2(0.0, r),
            EMBER,
        );
        draw_triangle(
            c + vec2(0.0, -r),
            c + vec2(-r * 0.8, 0.0),
            c + vec2(0.0, r),
            EMBER,
        );
        let k = 0.8 * pop.min(1.15);
        ui.text(
            &w.embers().to_string(),
            x0 + 9.0 * s,
            c.y - ui.px(k) * 0.55,
            k,
            EMBER,
        );
    }
}

/// 원거리 칸(0048 마법 칸 · 0051 탄창과 수류탄 · 0274 ②b 종류의 RB — 0278 R25c `draw`의 구역).
fn draw_ranged(w: &World, x0: f32, y0: f32, s: f32) {
    let pl = &w.player;
    // 마법 칸(0048): 등잔 오른쪽에 둥근 칸 셋 — 찬 만큼 채워지고, 못 쏘면 깜빡인다. 근접으로 맞히면 찬다.
    // 원거리 무기(0051)는 그 자리에 탄창(세운 막대 — 장전 중이면 아래에서 차오른다) + 수류탄(둥근 칸). 못 쏜 RB는 탄창이,
    // 못 던진 수류탄은 수류탄 칸이 깜빡인다(따로 — 2026-12-05).
    let flash = |left: f32| left > 0.0 && (w.time * 16.0) as i32 % 2 == 0;
    let mblink = flash(pl.ranged.cast_denied);
    let gblink = flash(pl.ranged.grenade_denied);
    let mx0 = x0 + pl.flask_max.max(pl.flask) as f32 * FLASK_PITCH * s + 6.0 * s;
    let wpn = pl.weapon.def();
    let pip = |i: i32, fill: f32, col: Color| {
        let c = vec2(mx0 + 3.0 * s + i as f32 * 8.0 * s, y0 + 20.5 * s);
        draw_circle(c.x, c.y, 3.0 * s, if mblink { DENIED } else { HP_OFF });
        if fill > 0.0 && !mblink {
            let col = if fill >= 1.0 {
                col
            } else {
                Color::new(col.r, col.g, col.b, 0.55)
            };
            draw_circle(c.x, c.y, 3.0 * s * fill.sqrt(), col);
        }
    };
    match (wpn.rb, wpn.grenade) {
        (Rb::Shot { reload, .. }, g) => {
            // 탄창은 벼린 단까지(0180 — `World::mag_of`).
            let mag = w.mag_of(pl.weapon);
            for i in 0..mag as i32 {
                let (bx, by) = (mx0 + i as f32 * 4.0 * s, y0 + 17.0 * s);
                draw_rectangle(
                    bx,
                    by,
                    2.5 * s,
                    7.0 * s,
                    if mblink { DENIED } else { HP_OFF },
                );
                let k = if (i as u8) < pl.ranged.ammo {
                    1.0
                } else if pl.ranged.reload > 0.0 {
                    1.0 - (pl.ranged.reload / reload.max(0.01)).clamp(0.0, 1.0)
                } else if i as u8 == pl.ranged.ammo {
                    // 쇠뇌의 덧장전(0274 ②b): 멈춰 서 있으면 다음 한 발이 아래에서 차오른다(셈은 월드의 것 — 0278 R25c).
                    w.topup_share()
                } else {
                    0.0
                };
                if k > 0.0 {
                    draw_rectangle(bx, by + 7.0 * s * (1.0 - k), 2.5 * s, 7.0 * s * k, AMMO);
                }
                // 박자 사격(0077): 볼트를 안 썼다 — 탄창이 금빛으로 반짝였다 식는다.
                if pl.beat.since < BEAT_GLINT {
                    let g = 1.0 - pl.beat.since / BEAT_GLINT;
                    draw_rectangle(
                        bx - 0.5 * s,
                        by - 0.5 * s,
                        3.5 * s,
                        8.0 * s,
                        Color::new(1.0, 0.92, 0.64, 0.7 * g),
                    );
                }
            }
            if let Some(g) = g {
                let gx = mag as f32 * 4.0 * s + 4.0 * s;
                for i in 0..g.count as i32 {
                    let c = vec2(mx0 + gx + 3.0 * s + i as f32 * 8.0 * s, y0 + 20.5 * s);
                    draw_circle(c.x, c.y, 3.0 * s, if gblink { DENIED } else { HP_OFF });
                    let fill = (pl.ranged.grenades - i as f32).clamp(0.0, 1.0);
                    if fill > 0.0 && !gblink {
                        let col = if fill >= 1.0 {
                            AMMO
                        } else {
                            Color::new(AMMO.r, AMMO.g, AMMO.b, 0.5)
                        };
                        draw_circle(c.x, c.y, 3.0 * s * fill.sqrt(), col);
                    }
                }
            }
        }
        (Rb::Toss, _) => {
            // 종류의 RB(0274 ②b): 칸 셋 앞에 그 꼴의 그림(손도끼 · 빛 · 별 · 창 · 돌) — 던진 창이 날고 있으면 흐리게.
            // 방패(0276)가 RB를 맡으면 방패 그림 하나(칸을 쓰지 않는다) — 날아가 있으면 흐리게. 두 손으로 엮는 지팡이는 칸 넷.
            let away = w.rb_out();
            let c = vec2(mx0 + 3.0 * s, y0 + 20.5 * s);
            let tint = if mblink { DENIED } else { MANA };
            crate::touch::icon(
                crate::touch::rb_icon(w),
                c,
                crate::touch::ICON_N as f32 * s * 0.5,
                if away { 0.35 } else { 1.0 },
                tint,
            );
            if !w.shield_throws() {
                for i in 0..w.cast_charges() as i32 {
                    pip(i + 1, (pl.ranged.mana - i as f32).clamp(0.0, 1.0), MANA);
                }
            }
        }
    }
}

/// 마지막 가닥의 안내(0392 5절 · 12절 4): 곁의 할 일이 서던 자리에 쥐기 · 떼기 — 버튼 이름은 지금 장치 · 지금 배치에서 읽는다(글에 키
/// 이름 없음, 터치는 글만: 남은 버튼이 공격 하나다). 그렸으면 참(곁의 할 일은 그 틱에 그리지 않는다).
fn draw_hold_prompt(
    ui: &Ui,
    f: &Frame,
    hold: Option<crate::world::hold::HoldPrompt>,
    under_menu: bool,
) -> bool {
    let (Some(p), false) = (hold, under_menu) else {
        return false;
    };
    let y = f.oy + f.h * 0.78;
    let cx = f.ox + f.w * 0.5;
    let st = i18n::s();
    match p {
        crate::world::hold::HoldPrompt::Grip => {
            let key = crate::input::bind_prompt(crate::input::Bind::Attack);
            key_line(ui, &key, st.hold_grip, cx, y, 1.0, AMBER);
        }
        crate::world::hold::HoldPrompt::Open => ui.text_center(st.hold_open, cx, y, 1.0, AMBER),
    }
    true
}

/// 곁의 할 일(0166 `StageRun::near` — 0278 R25c `draw`의 구역): 힌트 판 위로 비킨다.
fn draw_near(
    ui: &Ui,
    f: &Frame,
    near: Option<crate::stage::Near>,
    s: f32,
    hint_top: Option<f32>,
    body_steps: bool,
    under_menu: bool,
) {
    if let (Some(near), false) = (near, under_menu) {
        use crate::stage::Near;
        let y = f.oy + f.h * 0.78;
        let y = hint_top.map_or(y, |top| y.min(top - ui.px(1.0) - 3.0 * s));
        let cx = f.ox + f.w * 0.5;
        match near_button(near).verb {
            Some(verb) => {
                let key = crate::input::prompt(crate::input::Act::Interact);
                // 0209 T1: 몸의 걸음(걷기~패링) 동안 화로 곁의 "쉬기"는 흐리게 — 둘을 동시에 시키지 않는다(누르면 여전히 된다).
                let quiet = matches!(near, Near::Rest { .. }) && body_steps;
                key_line(ui, &key, verb, cx, y, 1.0, if quiet { DIM } else { AMBER });
            }
            // 못 하는 까닭을 말한다: 가방이 가득이라 못 줍는다(0226) · 적이 가까워 못 쉰다.
            None if near == Near::Full => ui.text_center(i18n::s().bag_full, cx, y, 1.0, AMBER),
            None => ui.text_center(i18n::s().rest_blocked, cx, y, 1.0, DIM),
        }
    }
}

/// 곁의 할 일에서 상호작용 버튼이 되는 것(0278 R22 — HUD의 글과 터치의 그림이 같이 읽는 한 곳, `_` 없이): 할 수 있으면 그 동사,
/// 못 하면(적이 가까워 못 쉰다 · 가방이 가득이라 못 줍는다) 동사 없이 — 터치 버튼은 그때 쉬기 그림의 점프 그대로.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct NearButton {
    pub verb: Option<&'static str>,
    pub icon: crate::touch::Near,
}

pub fn near_button(near: crate::stage::Near) -> NearButton {
    use crate::stage::Near;
    use crate::touch::Near as Icon;
    let s = i18n::s();
    let (verb, icon) = match near {
        Near::Pick => (Some(s.find_verb), Icon::Pick),
        Near::Open => (Some(s.chest_verb), Icon::Open),
        Near::Pull => (Some(s.lever_verb), Icon::Pull),
        Near::Talk => (Some(s.talk_verb), Icon::Talk),
        Near::Read => (Some(s.read_verb), Icon::Read),
        Near::Look => (Some(s.look_verb), Icon::Read),
        Near::Rest { safe: true } => (Some(s_rest()), Icon::Rest),
        Near::Rest { safe: false } | Near::Full => (None, Icon::Rest),
    };
    NearButton { verb, icon }
}

/// 목표 줄(오른쪽 위 — 0278 R25c `draw`의 구역).
fn draw_objective(
    ui: &Ui,
    f: &Frame,
    run: &StageRun,
    s: f32,
    (top_right, right_left): (f32, Option<f32>),
    under_menu: bool,
) {
    // 목표(오른쪽 위). 창 밑에서는 그리지 않는다 — 구역 카드·시작 이야기와 같다(0066, 장비 창 테두리를 넘었다 0104 F4).
    // 터치에서 긴 줄은 큰 기술 버튼의 오른쪽 안으로 접는다 — 두 줄까지, 넘으면 글을 줄여(`objective_rows`).
    if let Some(o) = run.objective.filter(|_| !under_menu) {
        let right = f.ox + f.w - 8.0 * s;
        let (lines, _, k) = objective_rows(
            &format!("◇ {}", tr(o)),
            (right, top_right),
            right_left,
            ui.px(1.0),
            |t, k| ui.width(t, k),
        );
        for (i, line) in lines.iter().enumerate() {
            let y = top_right + ui.px(k) * OBJECTIVE_PITCH * i as f32;
            ui.text(line, right - ui.width(line, k), y, k, INK);
        }
    }
}

/// 구역 카드(가운데 위 — 0278 R25c `draw`의 구역).
fn draw_card(ui: &Ui, f: &Frame, run: &StageRun, s: f32, cx: f32, under_menu: bool) {
    // 구역 카드(가운데 위): 이름 + 가는 줄.
    if let Some((name, left)) = run.card.filter(|_| !under_menu) {
        let a = fade_in_out(left, CARD_TIME.max(left), 0.5);
        let y = f.oy + f.h * CARD_Y;
        let text = tr(name);
        let col = Color::new(INK.r, INK.g, INK.b, a);
        // 긴 언어(영어 "Rested — health and flasks restored")는 왼쪽 위 HUD(잔불 수)에 닿았다(0104 F4) — 가운데 62% 안으로 줄인다.
        // 터치면 그 높이의 버튼 사이로 더 좁히고, 너무 작아질 줄은 접는다(`card_rows` — v0.15.0 QA: 기억이 깨는 카드가 버튼을 덮었다).
        let touch = crate::input::device() == crate::input::Device::Touch;
        let room = |band: (f32, f32)| {
            let wide = f.w * CARD_WIDE;
            if touch {
                wide.min(crate::touch::centre_room(
                    screen_width(),
                    screen_height(),
                    cx,
                    band,
                ))
            } else {
                wide
            }
        };
        let (lines, k) = card_rows(text, y, ui.px(1.0), touch, room, |t, k| ui.width(t, k));
        let pitch = ui.px(k) * CARD_PITCH;
        for (i, line) in lines.iter().enumerate() {
            ui.text_center(line, cx, y + pitch * i as f32, k, col);
        }
        let tw = lines.iter().map(|l| ui.width(l, k)).fold(0.0, f32::max);
        let ly = y + pitch * lines.len() as f32;
        draw_rectangle(
            cx - tw * 0.5,
            ly,
            tw,
            s,
            Color::new(AMBER.r, AMBER.g, AMBER.b, a * 0.7),
        );
    }
}

/// 시작 이야기(가운데 — 0278 R25c `draw`의 구역).
/// 시작 이야기의 이름 줄 자리(화면 높이의 몫 — 0369). 위 띠(체력 · 목표, ~0.08)와 가운데의 방랑자(머리 ~0.43) 사이.
const INTRO_Y: f32 = 0.12;

fn draw_intro(ui: &Ui, f: &Frame, run: &StageRun, cx: f32, under_menu: bool) {
    // 시작 이야기(위 가운데): 스테이지 이름 + 두 줄.
    // 시작 이야기도 창 밑에서는 그리지 않는다(창 면이 비쳐 글이 겹쳤다, 0066).
    if run.intro > 0.0 && !under_menu {
        let a = fade_in_out(run.intro, INTRO_TIME, 0.8);
        // 카메라는 방랑자를 화면 가운데(0.5)에 둔다 — 글의 덩이(이름 + 두 줄, 화면 높이의 ~0.28)가 그 위에서 끝나게 위로(0369 — 2차 QA
        // "지역 이름과 두 줄 설명이 방랑자와 빛기둥 아이템을 가린다", 옛 0.34는 이름 아래 두 줄이 몸 위에 얹혔다).
        let y = f.oy + f.h * INTRO_Y;
        ui.text_center(
            tr(run.def.name),
            cx,
            y,
            2.0,
            Color::new(AMBER.r, AMBER.g, AMBER.b, a),
        );
        // 긴 언어에서도 화면 안에(nail `wrap`): 넘치면 줄을 바꿔 아래로 쌓는다.
        let (l1, l2) = run.def.intro;
        let max_w = f.w * 0.9;
        let y2 = ui.text_center_wrapped(
            tr(l1),
            cx,
            y + ui.px(2.0) * 1.6,
            1.0,
            Color::new(INK.r, INK.g, INK.b, a),
            max_w,
        );
        ui.text_center_wrapped(
            tr(l2),
            cx,
            y2 + ui.px(1.0) * 0.15,
            1.0,
            Color::new(DIM.r, DIM.g, DIM.b, a),
            max_w,
        );
    }
}

/// 놓지 못한 실(0392 5절)의 띠는 체력 막대가 아니라 **쥔 칸**이다: 마디 넷 × 세 칸을 마디마다 묶어 — (왼쪽 x, 너비, 아직 쥐고
/// 있나). 띠의 자리 `bx` · 너비 `bw`는 다른 문지기의 띠와 같다. 마디 안에서는 왼쪽 칸부터 남는다(풀리면 오른쪽부터 빈다). 순수 — 시험.
pub fn grip_cells(
    bx: f32,
    bw: f32,
    s: f32,
    cells: [i32; crate::tuning::HOLD_KNOTS],
) -> Vec<(f32, f32, bool)> {
    use crate::tuning::{HOLD_CELLS, HOLD_KNOTS};
    let (knot_gap, cell_gap) = (GRIP_KNOT_GAP * s, GRIP_CELL_GAP * s);
    let gw = (bw - knot_gap * (HOLD_KNOTS - 1) as f32) / HOLD_KNOTS as f32;
    let cw = (gw - cell_gap * (HOLD_CELLS - 1) as f32) / HOLD_CELLS as f32;
    let mut out = Vec::with_capacity(HOLD_KNOTS * HOLD_CELLS as usize);
    for (k, left) in cells.iter().enumerate() {
        let gx = bx + k as f32 * (gw + knot_gap);
        for n in 0..HOLD_CELLS {
            out.push((gx + n as f32 * (cw + cell_gap), cw, n < *left));
        }
    }
    out
}

/// 쥔 칸의 띠: 마디 사이 · 칸 사이의 틈(기준 px).
const GRIP_KNOT_GAP: f32 = 7.0;
const GRIP_CELL_GAP: f32 = 1.5;

/// 보스 띠(아래 가운데 — 0278 R25c `draw`의 구역).
fn draw_boss_bar(ui: &Ui, f: &Frame, w: &World, run: &StageRun, s: f32, cx: f32, under_menu: bool) {
    // 보스 띠(아래 가운데): 이름 + 막대(깨어나면 색이 달아오른다).
    if let Some((k, roused)) = run.boss_bar(w).filter(|_| !under_menu) {
        // 문지기 또는 싸우는 중인 필드 보스(0270 D).
        let boss = run.bar_boss(w);
        // 다시 맺힌 기억(0392 9절 8)은 제 이름으로("다시 맺힌 …").
        let name = boss.map(|b| tr(run.bar_name(b))).unwrap_or("");
        let bw = f.w * 0.5;
        let bh = 3.0 * s;
        let by = f.oy + f.h - 18.0 * s;
        let bx = cx - bw * 0.5;
        ui.text(name, bx, by - ui.px(1.0) - 2.0 * s, 1.0, INK);
        // 놓지 못한 실(0392 5절): 띠는 체력이 아니라 쥔 칸 — 마디 넷 × 세 칸. 자세 줄은 없다(자세가 깎이지 않는다).
        if boss.is_some_and(|b| b.taproot()) {
            let fill = if roused { BOSS_ROUSED } else { BOSS };
            for (x, cw, held) in grip_cells(bx, bw, s, w.hold_cells()) {
                draw_rectangle(x - s, by - s, cw + 2.0 * s, bh + 2.0 * s, BAR_BG);
                if held {
                    draw_rectangle(x, by, cw, bh, fill);
                }
            }
            return;
        }
        draw_rectangle(bx - s, by - s, bw + 2.0 * s, bh + 2.0 * s, BAR_BG);
        draw_rectangle(bx, by, bw * k, bh, if roused { BOSS_ROUSED } else { BOSS });
        // 자세 막대(0051·0055): 체력 띠 아래 가는 줄 — 차오를수록 밝게, 깨지면(폭딜 창) 금빛으로 깜빡인다.
        if let Some(b) = boss {
            let py = by + bh + 2.0 * s;
            let ph = 1.5 * s;
            draw_rectangle(bx - s, py - s * 0.5, bw + 2.0 * s, ph + s, BAR_BG);
            if b.stance.broken > 0.0 {
                let on = (w.time * 10.0) as i32 % 2 == 0;
                draw_rectangle(bx, py, bw, ph, if on { POISE_BROKEN } else { POISE });
            } else {
                draw_rectangle(bx, py, bw * b.stance.frac, ph, POISE);
            }
        }
    }
}

/// 끝 화면 아래 줄: 걸린 시간·쓰러뜨린 수.
pub fn clear_line(run: &StageRun, w: &World) -> String {
    let secs = run.time as u32;
    let time = format!("{}:{:02}", secs / 60, secs % 60);
    i18n::fill(i18n::s().clear_sub, &[&time, &w.kills.to_string()])
}

/// 쉼터 동사(0032).
fn s_rest() -> &'static str {
    i18n::s().rest_verb
}

/// 지역 사이 전환의 깊이 글(0118 → 0174): 굴을 지나는 동안 화면 아래 가운데, 둥근 그늘 위에 — `a` = 진하기(굴이 어둠에서
/// 나오고 들어갈 때 같이 옅어진다).
pub fn draw_depth(u: &Ui, f: &Frame, label: &str, a: f32) {
    if a <= 0.0 {
        return;
    }
    let k = 1.2;
    let (tw, th) = (u.width(label, k), u.px(k));
    let cx = f.ox + f.w * 0.5;
    let ty = f.oy + f.h * 0.8;
    let pad = 7.0 * f.ui;
    draw_rectangle(
        cx - tw * 0.5 - pad * 1.4,
        ty - pad * 0.6,
        tw + pad * 2.8,
        th + pad * 1.2,
        Color::new(0.04, 0.03, 0.07, 0.55 * a),
    );
    u.text_center(label, cx, ty, k, Color::new(1.0, 0.86, 0.6, a));
}

#[cfg(test)]
mod tests {
    /// 0392 5절: 놓지 못한 실의 띠는 열두 칸이다 — 마디마다 세 칸씩 네 묶음이 띠의 너비 안에 겹치지 않게 서고, 묶음 사이가 칸
    /// 사이보다 넓다. 찬 칸의 수 = 남은 칸의 합, 마디 안에서는 왼쪽부터 남는다. 좁은 화면(휴대폰 세로 폭)에서도 칸이 1px보다 넓다.
    #[test]
    fn the_grip_bar_is_twelve_cells_in_four_knots() {
        for (bw, s) in [(640.0, 2.0), (422.0, 1.0), (180.0, 1.0)] {
            let bx = 100.0;
            let cells = super::grip_cells(bx, bw, s, [3, 2, 0, 1]);
            assert_eq!(cells.len(), 12);
            assert!((cells[0].0 - bx).abs() < 1e-3);
            let last = cells[11];
            assert!((last.0 + last.1 - (bx + bw)).abs() < 1e-2, "fills the bar");
            for ab in cells.windows(2) {
                assert!(ab[0].0 + ab[0].1 < ab[1].0, "no overlap");
            }
            let gap_in = cells[1].0 - (cells[0].0 + cells[0].1);
            let gap_between = cells[3].0 - (cells[2].0 + cells[2].1);
            assert!(gap_between > gap_in * 2.0);
            assert!(cells.iter().all(|c| c.1 > 1.0), "{bw}: {}", cells[0].1);
            let held: Vec<bool> = cells.iter().map(|c| c.2).collect();
            assert_eq!(
                held,
                [true, true, true, true, true, false, false, false, false, true, false, false]
            );
        }
    }

    /// 16차 QA: iPhone 가로(노치 47 · 홈 막대 21)에서 왼쪽 끝에 붙은 화살은 노치 밖으로 비키고, 안전 영역이 0이면 자리가 그대로다.
    #[test]
    fn the_goal_arrow_keeps_off_the_notch() {
        let whole = super::Frame {
            ox: 0.0,
            oy: 0.0,
            w: 844.0,
            h: 390.0,
            ui: 390.0 / crate::tuning::UI_REF_H,
        };
        let inset = 0.12;
        let left = macroquad::prelude::vec2(inset * 0.5 * whole.w, 200.0);
        let safe = whole.inside([47.0, 0.0, 47.0, 21.0], 844.0, 390.0);
        let p = super::off_the_notch(left, &whole, &safe, inset);
        assert!(
            (p.x - (47.0 + left.x)).abs() < 1e-3 && p.y == 200.0,
            "{p:?}"
        );
        let low = macroquad::prelude::vec2(400.0, whole.h - inset * 0.5 * whole.h);
        let q = super::off_the_notch(low, &whole, &safe, inset);
        assert!((q.y - (low.y - 21.0)).abs() < 1e-3, "{q:?}");
        let pc = whole.inside([0.0; 4], 844.0, 390.0);
        assert_eq!(super::off_the_notch(left, &whole, &pc, inset), left);
        assert_eq!(super::off_the_notch(low, &whole, &pc, inset), low);
    }

    /// 17차 QA: 목표 화살이 화면 끝을 따라 HUD 자리(몸 상태 묶음 · 목표 글 · 터치 버튼) 밖으로 비킨다 — 붙은 끝을 떠나지 않고, 걸리지
    /// 않으면 그대로, 끝 전체가 막히면 안쪽으로(19차).
    #[test]
    fn the_goal_arrow_slides_along_its_edge_off_the_hud() {
        use macroquad::prelude::{vec2, Rect};
        let b = Rect::new(50.0, 20.0, 744.0, 330.0);
        let vitals = Rect::new(0.0, 0.0, 200.0, 120.0);
        let goal = Rect::new(600.0, 10.0, 240.0, 20.0);
        let keep = [vitals, goal];
        // 왼쪽 끝 위쪽(체력 줄 곁) → 왼쪽 끝을 따라 묶음 아래로.
        let p = super::off_the_hud(vec2(50.0, 60.0), b, &keep, 10.0);
        assert_eq!(p, vec2(50.0, 130.0));
        // 위 끝 오른쪽(목표 글 곁) → 위 끝을 따라 글 왼쪽으로.
        let q = super::off_the_hud(vec2(700.0, 20.0), b, &keep, 10.0);
        assert_eq!(q, vec2(590.0, 20.0));
        // 위 끝 왼쪽 구석 → 위 끝을 따라 묶음 오른쪽으로.
        let r = super::off_the_hud(vec2(80.0, 20.0), b, &keep, 10.0);
        assert_eq!(r, vec2(210.0, 20.0));
        // 걸리지 않으면 그대로.
        let free = vec2(400.0, 350.0);
        assert_eq!(super::off_the_hud(free, b, &keep, 10.0), free);
        // 끝 전체를 막으면 끝을 떠나 안쪽으로 그 너머까지(19차 QA).
        let wall = [Rect::new(0.0, 0.0, 100.0, 400.0)];
        let w = vec2(50.0, 200.0);
        assert_eq!(super::off_the_hud(w, b, &wall, 10.0), vec2(110.0, 200.0));
    }

    /// 18차 QA: 키보드 화면 오른쪽 아래 스킬 칸(Q · E)이 비킬 자리에 든다 — 작은 창(852×393)에서 화살이 Q 칸에 겹쳤다. 칸 둘(과
    /// 부무기 칸)이 다 네모 안에 있고, 오른쪽 끝을 따라 내려온 화살은 그 위로 비킨다.
    #[test]
    fn the_skill_slots_keep_the_goal_arrow_off() {
        use macroquad::prelude::{vec2, Rect};
        let f = super::Frame {
            ox: 0.0,
            oy: 0.0,
            w: 852.0,
            h: 393.0,
            ui: 393.0 / crate::tuning::UI_REF_H,
        };
        let label = crate::ui::GLYPH * super::SKILL_LABEL;
        let slots = super::skill_slots(&f, label);
        for side_slot in [false, true] {
            let r = super::skill_keep_out(&f, label, side_slot);
            for x in [slots.x0, slots.x1] {
                assert!(
                    r.contains(vec2(x, slots.y))
                        && r.contains(vec2(x + slots.side, slots.y + slots.side))
                );
            }
            assert!(r.x + r.w >= f.w && r.y + r.h >= f.h);
        }
        let with_sub = super::skill_keep_out(&f, label, true);
        assert!(with_sub.x < super::skill_keep_out(&f, label, false).x);
        // 오른쪽 끝(화면 오른쪽 아래 구석 가까이)의 화살 → 끝을 따라 칸 묶음 위로.
        let b = Rect::new(60.0, 20.0, 732.0, 353.0);
        let q = vec2(792.0, 360.0);
        let p = super::off_the_hud(q, b, &[with_sub], 10.0);
        assert_eq!(p.x, q.x);
        assert!(p.y < with_sub.y - 9.0, "{p:?} {with_sub:?}");
    }

    /// 19차 QA: iPhone 가로 터치 화면의 오른쪽 끝은 버튼(눈 · 잠금 · 공격 …)이 위에서 아래까지 이어져 끝 전체가 막힌다 — 목표가 오른쪽
    /// 화면 밖이면 화살이 버튼 위에 남았다. 이제 끝을 떠나 버튼 안쪽(화면 쪽)으로 들어가고, 어느 버튼과도 겹치지 않는다. 안쪽으로 겹쳐 선
    /// 버튼(호를 이룬 둘째 줄)도 넘는다.
    #[test]
    fn the_goal_arrow_steps_inward_when_its_whole_edge_is_buttons() {
        use macroquad::prelude::{vec2, Rect};
        let b = Rect::new(60.0, 20.0, 724.0, 350.0);
        let pad = 10.0;
        let clear = |p: macroquad::prelude::Vec2, keep: &[Rect]| {
            keep.iter().all(|r| {
                !(p.x > r.x - pad
                    && p.x < r.x + r.w + pad
                    && p.y > r.y - pad
                    && p.y < r.y + r.h + pad)
            })
        };
        // 오른쪽 끝을 위에서 아래까지 채운 버튼 기둥 + 그 안쪽에 비스듬히 선 큰 공격 버튼.
        let buttons = [
            Rect::new(770.0, 0.0, 74.0, 90.0),
            Rect::new(770.0, 92.0, 74.0, 90.0),
            Rect::new(770.0, 184.0, 74.0, 120.0),
            Rect::new(770.0, 300.0, 74.0, 90.0),
            Rect::new(690.0, 250.0, 76.0, 76.0),
        ];
        for y in [30.0, 140.0, 200.0, 280.0, 360.0] {
            let p = super::off_the_hud(vec2(784.0, y), b, &buttons, pad);
            assert!(clear(p, &buttons), "{y} → {p:?}");
            assert_eq!(p.y, y, "끝을 따라가지 않고 안쪽으로만");
            assert!(p.x < 784.0 && p.x >= b.x);
        }
        // 위 끝이 다 막혔으면 아래로(안쪽), 아래 끝이면 위로.
        let roof = [Rect::new(0.0, 0.0, 844.0, 40.0)];
        assert_eq!(
            super::off_the_hud(vec2(400.0, 20.0), b, &roof, pad),
            vec2(400.0, 50.0)
        );
        let floor = [Rect::new(0.0, 340.0, 844.0, 50.0)];
        assert_eq!(
            super::off_the_hud(vec2(400.0, 370.0), b, &floor, pad),
            vec2(400.0, 330.0)
        );
    }

    /// 18차 QA: 줄지은 버튼(위쪽 돌리기 둘 · 오른쪽 끝 공격 · 잠금) 사이나 곁에 걸리면 한 버튼 밖이 아니라 줄 전체의 밖으로 — 민 자리가
    /// 이웃 버튼에 걸리지 않는다. 떨어진 버튼 사이의 빈 틈은 그대로 쓴다.
    #[test]
    fn the_goal_arrow_clears_a_whole_row_of_buttons() {
        use macroquad::prelude::{vec2, Rect};
        let b = Rect::new(50.0, 20.0, 744.0, 330.0);
        let pad = 10.0;
        let clear = |p: macroquad::prelude::Vec2, keep: &[Rect]| {
            keep.iter().all(|r| {
                !(p.x > r.x - pad
                    && p.x < r.x + r.w + pad
                    && p.y > r.y - pad
                    && p.y < r.y + r.h + pad)
            })
        };
        // 위 끝에 맞닿은 버튼 둘(x 300..360 · 362..422).
        let row = [
            Rect::new(300.0, 0.0, 60.0, 60.0),
            Rect::new(362.0, 0.0, 60.0, 60.0),
        ];
        for x in [305.0, 358.0, 361.0, 380.0, 420.0] {
            let p = super::off_the_hud(vec2(x, 20.0), b, &row, pad);
            assert!(clear(p, &row), "{x} → {p:?}");
            assert_eq!(p.y, 20.0);
        }
        // 가운데 쯤이면 가까운 쪽 끝으로: 왼쪽 290, 오른쪽 432.
        assert_eq!(
            super::off_the_hud(vec2(320.0, 20.0), b, &row, pad),
            vec2(290.0, 20.0)
        );
        assert_eq!(
            super::off_the_hud(vec2(410.0, 20.0), b, &row, pad),
            vec2(432.0, 20.0)
        );
        // 오른쪽 끝을 따라 세로로 줄지은 버튼 셋(공격 · 잠금 · 그 아래) — 어디에 걸려도 줄 밖으로.
        let col = [
            Rect::new(760.0, 200.0, 50.0, 50.0),
            Rect::new(760.0, 255.0, 50.0, 50.0),
            Rect::new(760.0, 290.0, 50.0, 50.0),
        ];
        for y in [210.0, 252.0, 280.0, 300.0] {
            let p = super::off_the_hud(vec2(794.0, y), b, &col, pad);
            assert!(clear(p, &col), "{y} → {p:?}");
            assert_eq!(p.x, 794.0);
        }
        // 넉넉히 떨어진 버튼 사이의 틈은 막힌 곳이 아니다.
        let apart = [
            Rect::new(300.0, 0.0, 60.0, 60.0),
            Rect::new(500.0, 0.0, 60.0, 60.0),
        ];
        let gap = vec2(430.0, 20.0);
        assert_eq!(super::off_the_hud(gap, b, &apart, pad), gap);
    }

    use super::*;

    /// 0143 맞음 테: 맞은 순간 가득(센 타격) — 보통 타격은 그보다 옅게 — 잠깐 머문 뒤 사라지고, 맞은 적이 없으면(무한대) 없다.
    #[test]
    fn the_hurt_edge_peaks_at_the_blow_holds_briefly_and_fades_out() {
        use crate::tuning::{HURT_EDGE_FADE, HURT_EDGE_HOLD};
        assert_eq!(hurt_edge_k(f32::MAX, 10), 0.0);
        let (light, heavy) = (hurt_edge_k(0.0, 10), hurt_edge_k(0.0, 20));
        assert!(light > 0.5 && (heavy - 1.0).abs() < 1e-6 && heavy > light);
        assert_eq!(
            hurt_edge_k(HURT_EDGE_HOLD * 0.9, 20),
            heavy,
            "held at full first"
        );
        let mid = hurt_edge_k(HURT_EDGE_HOLD + HURT_EDGE_FADE * 0.5, 20);
        assert!(mid > 0.0 && mid < 0.5, "{mid}");
        assert_eq!(hurt_edge_k(HURT_EDGE_HOLD + HURT_EDGE_FADE + 0.01, 20), 0.0);
    }

    /// 0143 위험한 체력: 마지막 한 대 몫일 때만 — 쓰러진 뒤(0)나 처음부터 그만큼인 판에서는 울리지 않는다.
    #[test]
    fn low_health_is_the_last_blow_of_a_longer_bar() {
        assert!(low_hp(10, 50) && !low_hp(20, 50) && !low_hp(0, 50) && !low_hp(10, 10));
        // 눈금 사이의 값(나중의 % 피해)도 한 대 몫 안이면 위험하다.
        assert!(low_hp(5, 50) && !low_hp(11, 50));
    }

    /// 0158 N0 체력 막대: 길이는 최대 체력에 비례해 늘고(+10이 눈에 보인다) 상한에서 멈춘다 — 기본 체력은 기본 스태미나 막대와 같은 길이.
    #[test]
    fn the_health_bar_grows_with_max_health_up_to_a_cap() {
        use crate::tuning::{HP_UNIT, PLAYER_HP};
        let base = hp_bar_w(PLAYER_HP);
        assert!((base - 60.0).abs() < 1e-4, "{base}");
        let more = hp_bar_w(PLAYER_HP + HP_UNIT);
        assert!(more - base >= 8.0, "+10 max health is plainly longer");
        // 능력치 상한(120)의 막대는 상한 안이고, 그 위로는 더 길어지지 않는다.
        assert!(hp_bar_w(120) > more && hp_bar_w(120) <= HP_BAR_MAX_W);
        assert_eq!(hp_bar_w(100_000), HP_BAR_MAX_W);
        assert_eq!(hp_bar_w(-5), 0.0);
    }

    /// 0158 N0(0143의 부서지는 칸을 막대로): 잃은 몫은 맞은 순간 그대로 남아 잠깐 머문 뒤 줄어들어 `HURT_PIP`에 없어진다.
    #[test]
    fn foe_bars_show_once_a_foe_is_in_the_fight_and_fade_after() {
        use crate::enemy::EState as S;
        let mut w = crate::world::World::new("test", 30.0);
        w.spawn_mob(vec3(0.0, 0.0, -5.0));
        w.spawn_boss(vec3(4.0, 0.0, -5.0));
        let en = &mut w.enemies[0];
        en.state = S::Idle;
        assert!(!foe_bar_on(en), "a foe minding its own business has none");
        en.hp -= 1;
        assert!(foe_bar_on(en), "struck while standing: it shows");
        en.hp = en.max_hp;
        for st in [S::Tele { t: 0.0 }, S::Recover { t: 0.0 }] {
            en.state = st;
            assert!(foe_bar_on(en), "{st:?}: it has come at the wanderer");
        }
        en.state = S::Chase;
        assert!(!foe_bar_on(en), "only chasing: not yet");
        en.hp -= 1;
        assert!(foe_bar_on(en), "chasing after a hit");
        en.hp = en.max_hp;
        for st in [S::Return, S::Dead, S::Dormant] {
            en.state = st;
            assert!(!foe_bar_on(en), "{st:?}: out of the fight");
        }
        let boss = &mut w.enemies[1];
        boss.state = S::Chase;
        boss.hp -= 1;
        assert!(!foe_bar_on(boss), "a warden has the bar at the bottom");
        // 들어올 때는 빠르게, 나갈 때는 천천히.
        let a = foe_bar_ease(0.0, true, FOE_BAR_IN * 0.5);
        assert!((a - 0.5).abs() < 1e-4);
        assert_eq!(foe_bar_ease(a, true, 1.0), 1.0);
        let out = foe_bar_ease(1.0, false, FOE_BAR_OUT * 0.5);
        assert!((out - 0.5).abs() < 1e-4);
        assert_eq!(foe_bar_ease(out, false, 10.0), 0.0);
    }

    #[test]
    fn the_lost_health_stays_bright_briefly_then_drains() {
        use crate::tuning::{HURT_PIP, HURT_PIP_HOLD};
        assert_eq!(hp_chip(0.0, 20), 20.0);
        assert_eq!(hp_chip(HURT_PIP * HURT_PIP_HOLD * 0.9, 20), 20.0, "held");
        let mid = hp_chip(HURT_PIP * (HURT_PIP_HOLD + 1.0) * 0.5, 20);
        assert!(mid > 5.0 && mid < 15.0, "{mid}");
        let late = hp_chip(HURT_PIP * 0.95, 20);
        assert!(late > 0.0 && late < mid, "drains, never grows back");
        assert_eq!(hp_chip(HURT_PIP, 20), 0.0);
        // 맞은 적이 없으면(무한대)·잃은 것이 없으면 없다.
        assert_eq!(hp_chip(f32::MAX, 20), 0.0);
        assert_eq!(hp_chip(0.1, 0), 0.0);
    }

    #[test]
    fn cards_fade_in_and_out() {
        assert_eq!(fade_in_out(3.0, 3.0, 0.5), 0.0);
        assert_eq!(fade_in_out(1.5, 3.0, 0.5), 1.0);
        assert!(fade_in_out(0.1, 3.0, 0.5) < 0.3);
    }

    /// 0278 R22: 곁의 할 일 → 버튼은 한 곳(HUD의 동사 · 터치의 그림) — 할 수 있는 일마다 제 동사와 그림, 못 하는 일(적이 가까운 쉼터 ·
    /// 가득 찬 가방)은 동사 없이 쉬기 그림(점프).
    #[test]
    fn each_near_thing_gives_the_button_one_verb_and_one_icon() {
        use crate::stage::Near;
        use crate::touch::Near as Icon;
        let s = i18n::s();
        for (near, verb, icon) in [
            (Near::Pick, Some(s.find_verb), Icon::Pick),
            (Near::Open, Some(s.chest_verb), Icon::Open),
            (Near::Pull, Some(s.lever_verb), Icon::Pull),
            (Near::Talk, Some(s.talk_verb), Icon::Talk),
            (Near::Read, Some(s.read_verb), Icon::Read),
            (Near::Look, Some(s.look_verb), Icon::Read),
            (Near::Rest { safe: true }, Some(s.rest_verb), Icon::Rest),
            (Near::Rest { safe: false }, None, Icon::Rest),
            (Near::Full, None, Icon::Rest),
        ] {
            assert_eq!(near_button(near), NearButton { verb, icon }, "{near:?}");
        }
    }
}
