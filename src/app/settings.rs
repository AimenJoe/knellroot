//! 큰 창의 설정 탭(0052 → 0164): 왼쪽 줄 표 — 이름 왼쪽 · 값 오른쪽(◀ 값 ▶), 좌우·확인·화살표 탭으로 바꾼다 — 오른쪽에 고른 줄이
//! 무엇을 하는지. 멈춤에서 열면 끝에 [개발] · 처음부터 · 타이틀로(묻는 창). 줄의 차례는 `flow::settings_rows`. 개발 창은 `dev.rs`(0083).
use super::menu::{Menu, Out};
use super::tabs::{Ln, PaneHead, HEAD_H};
use super::*;
use flow::Host;

/// 설정 화면의 값(0251 R10 — `App`에 흩어져 있던 여섯 칸): 기기의 것이라 prefs에 적고 기록 슬롯 밖이다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Opts {
    /// 화면 흔들림 0..=10(0052).
    pub shake: u8,
    /// 피격 밝기 0..=10(맞은 순간의 빛 — 10이 원래 세기, 0이면 없다).
    pub hit_flash: u8,
    /// 소리 크기 0..=10(0064 M5).
    pub volume: u8,
    /// 음악 크기 0..=10(0296 — 곡 · 짧은 곡. 환경음은 소리 크기를 따른다).
    pub music: u8,
    /// 바닥 공격 예고 진하기 0..=10(0 = 끔, 0074), "언제"를 채움으로(0128).
    pub tells: u8,
    pub tell_timing: bool,
    /// 자유 시점 돌리기 민감도(가로, 세로) — `prefs::LOOK_SENS`의 자리(0191).
    pub look_sens: (u8, u8),
    /// 터치 버튼 크기 — `prefs::TOUCH_SIZES`의 자리(0236).
    pub touch_size: u8,
    /// 시점 자동 회전 — `tuning::AUTO_TURN_K`의 자리(0298).
    pub auto_turn: u8,
    /// 폰 진동(0379).
    pub vibrate: bool,
}

impl Default for Opts {
    fn default() -> Self {
        Opts {
            shake: crate::prefs::SHAKE_DEFAULT,
            hit_flash: crate::prefs::HIT_FLASH_DEFAULT,
            volume: crate::prefs::VOLUME_DEFAULT,
            music: crate::prefs::MUSIC_DEFAULT,
            tells: crate::prefs::TELLS_DEFAULT,
            tell_timing: crate::prefs::TELL_TIMING_DEFAULT,
            look_sens: (crate::prefs::LOOK_DEFAULT, crate::prefs::LOOK_DEFAULT),
            touch_size: crate::prefs::TOUCH_SIZE_DEFAULT,
            auto_turn: crate::prefs::AUTO_TURN_DEFAULT,
            vibrate: crate::prefs::VIBRATE_DEFAULT,
        }
    }
}

impl Opts {
    /// 저장한 설정에서.
    pub fn of(p: &crate::prefs::Prefs) -> Self {
        Opts {
            shake: p.shake,
            hit_flash: p.hit_flash,
            volume: p.volume,
            music: p.music,
            tells: p.tells,
            tell_timing: p.tell_timing,
            look_sens: p.look,
            touch_size: p.touch_size,
            auto_turn: p.auto_turn,
            vibrate: p.vibrate,
        }
    }
}

/// 설정 줄이 하는 일(오른쪽 칸의 설명).
fn row_desc(r: SettingsRow) -> &'static str {
    let s = s();
    match r {
        SettingsRow::Language => s.set_language_d,
        SettingsRow::Fullscreen => s.set_fullscreen_d,
        SettingsRow::Shake => s.set_shake_d,
        SettingsRow::HitFlash => s.set_hit_flash_d,
        SettingsRow::Volume => s.set_volume_d,
        SettingsRow::Music => s.set_music_d,
        SettingsRow::Tells => s.set_tells_d,
        SettingsRow::TellTiming => s.set_tell_timing_d,
        SettingsRow::LookYaw => s.set_look_yaw_d,
        SettingsRow::LookPitch => s.set_look_pitch_d,
        SettingsRow::AutoTurn => s.set_auto_turn_d,
        SettingsRow::TouchSize => s.set_touch_size_d,
        SettingsRow::Vibrate => s.set_vibrate_d,
        SettingsRow::MouseAim => s.set_mouse_aim_d,
        SettingsRow::CursorRest => s.set_cursor_rest_d,
        SettingsRow::Reticle => s.set_reticle_d,
        SettingsRow::Controls => s.set_controls_d,
        SettingsRow::Credits => s.set_credits_go,
        #[cfg(feature = "dev")]
        SettingsRow::Dev => crate::i18n::dev::t(crate::i18n::dev::DEV_ROW_D),
        SettingsRow::Restart => s.set_restart_d,
        SettingsRow::ToTitle => s.set_to_title_d,
    }
}

impl App {
    fn settings_rows(host: Host) -> Vec<SettingsRow> {
        flow::settings_rows(
            crate::screen::supported(),
            input::has_mouse(),
            crate::haptic::available(),
            host,
        )
    }

    /// 진동 켬/끔(0379): 켜면 한 번 가볍게 떨어 보인다(어떤 느낌인지).
    fn toggle_vibrate(&mut self) {
        self.opts.vibrate = !self.opts.vibrate;
        if self.opts.vibrate {
            crate::haptic::pulse(crate::haptic::Buzz::Light);
        }
        self.save_prefs();
    }

    pub(super) fn settings_menu(&self, host: Host) -> Menu {
        let s = s();
        let mouse = input::mouse_aim();
        let on_off = |b: bool| if b { s.value_on } else { s.value_off };
        let rows = Self::settings_rows(host)
            .iter()
            .map(|r| match r {
                SettingsRow::Language => ui::Row::step(s.menu_language, s.lang_name),
                // 다른 켬/끔 줄(예고 타이밍·마우스 조준)과 같은 ◀▶ 줄(0256 — 혼자 화살 없는 줄이었다).
                SettingsRow::Fullscreen => {
                    ui::Row::step(s.menu_fullscreen, on_off(crate::screen::active()))
                }
                SettingsRow::Shake => {
                    ui::Row::step(s.menu_shake, format!("{}%", self.opts.shake as u32 * 10))
                }
                SettingsRow::HitFlash => ui::Row::step(
                    s.menu_hit_flash,
                    format!("{}%", self.opts.hit_flash as u32 * 10),
                ),
                SettingsRow::Volume => {
                    ui::Row::step(s.menu_volume, format!("{}%", self.opts.volume as u32 * 10))
                }
                SettingsRow::Music => {
                    ui::Row::step(s.menu_music, format!("{}%", self.opts.music as u32 * 10))
                }
                SettingsRow::Tells if self.opts.tells == 0 => {
                    ui::Row::step(s.menu_tells, s.value_off)
                }
                SettingsRow::Tells => {
                    ui::Row::step(s.menu_tells, format!("{}%", self.opts.tells as u32 * 10))
                }
                SettingsRow::TellTiming => {
                    ui::Row::step(s.menu_tell_timing, on_off(self.opts.tell_timing))
                }
                SettingsRow::LookYaw => ui::Row::step(
                    s.menu_look_yaw,
                    format!(
                        "{}%",
                        crate::prefs::LOOK_SENS[self.opts.look_sens.0 as usize]
                    ),
                ),
                SettingsRow::LookPitch => ui::Row::step(
                    s.menu_look_pitch,
                    format!(
                        "{}%",
                        crate::prefs::LOOK_SENS[self.opts.look_sens.1 as usize]
                    ),
                ),
                SettingsRow::AutoTurn => ui::Row::step(
                    s.menu_auto_turn,
                    [
                        s.value_off,
                        s.auto_turn_low,
                        s.auto_turn_mid,
                        s.auto_turn_high,
                    ][(self.opts.auto_turn as usize).min(3)],
                ),
                SettingsRow::TouchSize => ui::Row::step(
                    s.menu_touch_size,
                    format!(
                        "{}%",
                        crate::prefs::TOUCH_SIZES[self.opts.touch_size as usize]
                    ),
                ),
                SettingsRow::Vibrate => ui::Row::step(s.menu_vibrate, on_off(self.opts.vibrate)),
                SettingsRow::MouseAim => ui::Row::step(s.menu_mouse_aim, on_off(mouse.on)),
                SettingsRow::CursorRest => ui::Row::step(
                    s.menu_cursor_rest,
                    fill(s.value_secs, &[&format!("{}", mouse.rest_secs())]),
                ),
                SettingsRow::Reticle => ui::Row::step(
                    s.menu_reticle,
                    [s.reticle_small, s.reticle_medium, s.reticle_large]
                        [(mouse.size as usize).min(2)],
                ),
                SettingsRow::Controls => ui::Row::go(s.menu_controls),
                SettingsRow::Credits => ui::Row::go(s.menu_credits),
                #[cfg(feature = "dev")]
                SettingsRow::Dev => ui::Row::go(crate::i18n::dev::t(crate::i18n::dev::DEV_TITLE)),
                SettingsRow::Restart => ui::Row::plain(s.menu_restart),
                SettingsRow::ToTitle => ui::Row::plain(s.menu_to_title),
            })
            .collect();
        Menu::new(s.menu_settings, tabs::LEFT_W, rows)
    }

    /// 설정 탭 그림: 왼쪽 줄 표, 오른쪽에 고른 줄의 이름 · 지금 값 · 하는 일.
    pub(super) fn draw_settings(&mut self, f: &Frame, host: Host) {
        let s = s();
        let scene = Scene::Settings { host };
        let m = self.settings_menu(host);
        let w = self.draw_tab_window(f, scene);
        self.draw_left_list(&w, &m.rows, 0.0);
        let rows = Self::settings_rows(host);
        let at = self.menu.cursor.min(rows.len().saturating_sub(1));
        if let (Some(&r), Some(row)) = (rows.get(at), m.rows.get(at)) {
            self.draw_pane_head(
                &w,
                &PaneHead {
                    name: &row.label,
                    gold: true,
                    kind: row.value.clone(),
                    state: (String::new(), DIM),
                    icon: false,
                },
            );
            let mut lines = self.pane_wrap(&w, row_desc(r), DIM);
            // 만든 이들(0303 → 0392 걸음 7): 안내 한 줄 아래에 표 전부 — 흐르는 크레딧과 같은 표(`credits::lines`)를 굴려 읽는다.
            if r == SettingsRow::Credits {
                lines.extend(self.credits_pane(&w));
            }
            self.draw_pane(&w, HEAD_H, &lines);
        }
        let right = w.panel.x + w.panel.w;
        self.tab_foot(
            f,
            &w,
            scene,
            right,
            &[(Act::Choose, s.verb_choose), (Act::Confirm, s.verb_confirm)],
        );
    }

    /// "만든 이들"의 오른쪽 칸: 크레딧의 표(`credits::lines`)를 칸의 줄로 — 머리말은 금빛, 이름은 본문 빛, 풀이와 표기 줄은 흐리게,
    /// 묶음 사이는 반 줄. 줄은 흐르는 크레딧과 같은 법으로 접는다(`credits::wrap` — 이름의 목록은 이름 사이에서만).
    fn credits_pane(&self, w: &frame::Window) -> Vec<Ln> {
        use crate::credits::{Ink, Kind};
        let mut out = Vec::new();
        for l in crate::credits::lines(s()) {
            out.push(Ln::Gap);
            match l.kind {
                Kind::Head => out.push(Ln::Head(l.text.to_string())),
                Kind::Title | Kind::Studio | Kind::Names | Kind::Note | Kind::Last => {
                    let ink = match l.kind.look().ink {
                        Ink::Dim => DIM,
                        Ink::Body | Ink::Amber => INK,
                    };
                    let (width, k) = (super::tabs::RIGHT_W * w.s, super::tabs::K_BODY * w.k);
                    let rows = crate::credits::wrap(l.text, width, |t| self.ui.width(t, k));
                    out.extend(rows.into_iter().map(|t| Ln::Text(t, ink)));
                }
            }
        }
        out
    }

    /// 자유 시점 민감도 한 걸음(0191): 좌우는 끝에서 멈추고, 확인은 끝에서 첫 단계로 돈다(다른 값 줄과 같은 꼴).
    fn step_look(&mut self, r: SettingsRow, step: i32, wrap: bool) {
        let n = crate::prefs::LOOK_SENS.len() as i32;
        let v = match r {
            SettingsRow::LookYaw => &mut self.opts.look_sens.0,
            _ => &mut self.opts.look_sens.1,
        };
        let to = *v as i32 + step;
        *v = if wrap {
            to.rem_euclid(n)
        } else {
            to.clamp(0, n - 1)
        } as u8;
        self.save_prefs();
    }

    /// 시점 자동 회전 한 걸음(0298): 좌우는 끝에서 멈추고, 확인은 끝에서 끔으로 돈다.
    fn step_auto_turn(&mut self, step: i32, wrap: bool) {
        let n = crate::tuning::AUTO_TURN_K.len() as i32;
        let to = self.opts.auto_turn as i32 + step;
        self.opts.auto_turn = if wrap {
            to.rem_euclid(n)
        } else {
            to.clamp(0, n - 1)
        } as u8;
        self.save_prefs();
    }

    /// 터치 버튼 크기 한 걸음(0236): 좌우는 끝에서 멈추고, 확인은 끝에서 첫 단계로 돈다.
    fn step_touch_size(&mut self, step: i32, wrap: bool) {
        let n = crate::prefs::TOUCH_SIZES.len() as i32;
        let to = self.opts.touch_size as i32 + step;
        self.opts.touch_size = if wrap {
            to.rem_euclid(n)
        } else {
            to.clamp(0, n - 1)
        } as u8;
        crate::touch::set_size(crate::prefs::TOUCH_SIZES[self.opts.touch_size as usize]);
        self.save_prefs();
    }

    pub(super) fn settings_act(&mut self, host: Host, out: Out) {
        let rows = Self::settings_rows(host);
        match out {
            Out::Step(i, step) => match rows.get(i) {
                Some(SettingsRow::Language) => self.next_lang(),
                Some(SettingsRow::Shake) => {
                    self.opts.shake = (self.opts.shake as i32 + step).clamp(0, 10) as u8;
                    self.save_prefs();
                }
                Some(SettingsRow::HitFlash) => {
                    self.opts.hit_flash = (self.opts.hit_flash as i32 + step).clamp(0, 10) as u8;
                    self.save_prefs();
                }
                Some(SettingsRow::Tells) => {
                    self.opts.tells = (self.opts.tells as i32 + step).clamp(0, 10) as u8;
                    self.save_prefs();
                }
                Some(SettingsRow::TellTiming) => {
                    self.opts.tell_timing = !self.opts.tell_timing;
                    self.save_prefs();
                }
                Some(SettingsRow::Vibrate) => self.toggle_vibrate(),
                Some(SettingsRow::Fullscreen) => self.toggle_fullscreen(),
                Some(SettingsRow::Volume) => {
                    self.set_volume((self.opts.volume as i32 + step).clamp(0, 10) as u8)
                }
                Some(SettingsRow::Music) => {
                    self.set_music((self.opts.music as i32 + step).clamp(0, 10) as u8)
                }
                Some(&r @ (SettingsRow::LookYaw | SettingsRow::LookPitch)) => {
                    self.step_look(r, step, false)
                }
                Some(SettingsRow::TouchSize) => self.step_touch_size(step, false),
                Some(SettingsRow::AutoTurn) => self.step_auto_turn(step, false),
                Some(
                    &r @ (SettingsRow::MouseAim | SettingsRow::CursorRest | SettingsRow::Reticle),
                ) => self.step_mouse(r, step),
                _ => {}
            },
            Out::Pick(i) => match rows[i] {
                SettingsRow::Language => self.next_lang(),
                SettingsRow::Fullscreen => self.toggle_fullscreen(),
                SettingsRow::Shake => {
                    self.opts.shake = if self.opts.shake >= 10 {
                        0
                    } else {
                        self.opts.shake + 1
                    };
                    self.save_prefs();
                }
                SettingsRow::HitFlash => {
                    self.opts.hit_flash = (self.opts.hit_flash + 1) % 11;
                    self.save_prefs();
                }
                SettingsRow::Tells => {
                    self.opts.tells = if self.opts.tells >= 10 {
                        0
                    } else {
                        self.opts.tells + 1
                    };
                    self.save_prefs();
                }
                SettingsRow::TellTiming => {
                    self.opts.tell_timing = !self.opts.tell_timing;
                    self.save_prefs();
                }
                SettingsRow::Vibrate => self.toggle_vibrate(),
                SettingsRow::Volume => self.set_volume(if self.opts.volume >= 10 {
                    0
                } else {
                    self.opts.volume + 1
                }),
                SettingsRow::Music => self.set_music(if self.opts.music >= 10 {
                    0
                } else {
                    self.opts.music + 1
                }),
                r @ (SettingsRow::MouseAim | SettingsRow::CursorRest | SettingsRow::Reticle) => {
                    self.step_mouse(r, 1)
                }
                r @ (SettingsRow::LookYaw | SettingsRow::LookPitch) => self.step_look(r, 1, true),
                SettingsRow::TouchSize => self.step_touch_size(1, true),
                SettingsRow::AutoTurn => self.step_auto_turn(1, true),
                r => {
                    if let Some(go) = flow::choose_settings(r) {
                        self.go(go);
                    }
                }
            },
        }
    }
}
