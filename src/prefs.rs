//! 설정 저장(0024, 첫 게임 nail `prefs.rs`의 틀): 언어·키 배치. 웹은 브라우저 localStorage의 정수 칸
//! (web/index.html `knell_device` 플러그인의 `knell_pref_get`·`knell_pref_set`, 키 "knell.pref.<칸>"),
//! 데스크톱·Android는 기록 폴더의 `prefs.txt` 한 줄(칸 값을 빈칸으로).
//!
//! 칸: 0 표식(MAGIC), 1 언어(0 = 저장 전), 2..18 키 배치(`Bindings::encode` — 14..16은 0027에 붙인 점프, 16..18은 0031 등잔, 18..20은 0032 상호작용 → 0048 마법). 0은 "없음". 표식이 다르면 통째로 기본값.
//! 칸을 뒤에 붙이면 옛 저장은 0 = 기본값으로 읽으니 MAGIC은 그대로, 칸 뜻이 바뀌면 올린다.
use crate::i18n::Lang;
use crate::input::{Bind, Bindings, MouseAim, Pad, REST_SECS, RETICLE_SIZES};

/// 0x…0002(0048): 18..20 칸이 상호작용 → 마법으로 바뀌고 등잔·마법의 기본 버튼이 바뀌었다. 옛 표식(0x…0001)은 언어만 살리고 배치는 기본값.
/// 0x…0005(0255): 패드의 근접 공격 = X·원거리 공격 = RB(무기와 상관없이 — 0223의 "평타 = RB"를 되돌림).
const MAGIC: u32 = 0x4B4E_0005;
/// 0255 전 표식: 패드 칸 0(공격)·8(특수)이 0223의 기본(RB·X) 그대로면 맞바꾼다(사람이 바꾼 배치·키보드는 그대로).
const MAGIC_V4: u32 = 0x4B4E_0004;
/// 0223 전 표식: 패드 평타 = X·특수 = RB였다(지금은 RB·X). 패드의 그 둘이 옛 기본 그대로면 맞바꾸고, 사람이 바꾼 배치는 그대로 둔다.
const MAGIC_V3: u32 = 0x4B4E_0003;
const MAGIC_V1: u32 = 0x4B4E_0001;
/// 0151 전 표식: 배치 칸 4·5가 Q·E / LT·RT = 땅 돌리기였다(지금은 스킬) — 배치만 기본으로 되돌리고 다른 설정은 그대로 읽는다.
const MAGIC_V2: u32 = 0x4B4E_0002;
/// 20 화면 흔들림(0..=10, +1로 — 0 = 저장 전 = 10), 21 든 무기(무기 표 자리 +1) — 0052·0051, 뒤에 붙인 칸이라 MAGIC 그대로.
/// 22 마우스 조준(1 끔·2 켬, 0 = 저장 전 = 켬), 23 커서 쉼(`REST_SECS` 자리 +1), 24 조준 표시 크기(+1) — 0058, 뒤에 붙인 칸이라 MAGIC 그대로.
/// 25 소리 크기(0..=10, +1로 — 0 = 저장 전 = `VOLUME_DEFAULT`) — 0064 M5, 뒤에 붙인 칸이라 MAGIC 그대로.
/// 26 공격 예고 진하기(0..=10 = 0~100%, +1로 — 0 = 저장 전 = `TELLS_DEFAULT`) — 0074, 뒤에 붙인 칸이라 MAGIC 그대로.
/// 27 예고 타이밍(1 끔·2 켬, 0128), 28 PC 전체 화면(1 창·2 전체, 0 = 저장 전 = 창 — 0135, 데스크톱만 읽는다), 뒤에 붙인 칸이라 MAGIC 그대로.
/// 29..33 스킬 둘의 (키, 패드)(0151 — 배치 칸은 2..20이 꽉 차 뒤에 잇는다, `Bindings::encode`의 18.. 몫).
/// 33·34 자유 시점 돌리기 민감도 가로·세로(`LOOK_SENS`의 자리 +1, 0 = 저장 전 = 100%) — 0191, 뒤에 붙인 칸이라 MAGIC 그대로.
/// 35 터치 버튼 크기(`TOUCH_SIZES`의 자리 +1, 0 = 저장 전 = 100%) — 0236, 뒤에 붙인 칸이라 MAGIC 그대로.
/// 36..40 큰 기술의 따로 붙인 버튼(키 둘·패드 둘, +1 — 0 = 없음) — 0255(`Bindings::encode_ult`).
/// 40..42 무기 바꾸기의 (키, 패드)(0261 — `Bindings::encode`의 22.. 몫, 뒤에 붙인 칸이라 MAGIC 그대로: 옛 저장은 0 = 기본값).
/// 42 음악 크기(0..=10, +1로 — 0 = 저장 전 = `MUSIC_DEFAULT`) — 0296, 뒤에 붙인 칸이라 MAGIC 그대로(옛 저장은 0 = 기본 크기).
/// 43 시점 자동 회전(`AUTO_TURN_K`의 자리 +1 — 0 = 저장 전 = `AUTO_TURN_DEFAULT` 보통) — 0298, 뒤에 붙인 칸이라 MAGIC 그대로.
/// 44 예고 타이밍의 기본이 켬으로 바뀐 뒤(0339)에 쓴 저장인가(1 = 그렇다). 0이면 27의 "끔"은 옛 기본이 남은 것이라 켬으로 읽는다 —
/// 27의 뜻(1 끔·2 켬)은 그대로, 뒤에 붙인 칸이라 MAGIC 그대로.
/// 46 피격 밝기 세기(+1, 0은 옛 설정 = 100%).
const CELLS: usize = 47;
/// 터치 버튼(엄지 묶음) 크기 단계(%) — 0236, 사장 "숄더뷰에서 화면 돌리기 어렵게 많고 크네"(CoD Mobile·Fortnite식 크기 설정).
pub const TOUCH_SIZES: [u32; 4] = [80, 90, 100, 115];
/// 가장 작게(80%)도 가장 작은 가로 폰(667×375)에서 가장 작은 버튼이 최소 터치 크기의 0.8(지름 35px) 위 — `touch` 시험이 본다.
/// 기본 자리(100%) — 이 칸만은 자리 = 2.
pub const TOUCH_SIZE_DEFAULT: u8 = 2;
/// 자유 시점 민감도 단계(%) — 0191, 사장 "화면 수직 수평 방향 회전(자유 시점)에 대한 민감도 옵션".
pub const LOOK_SENS: [u32; 9] = [25, 50, 75, 100, 125, 150, 200, 250, 300];
/// 기본 자리(100%).
pub const LOOK_DEFAULT: u8 = 3;
/// 시점 자동 회전의 기본(0298 — 끔 · 약 · 보통 · 강 가운데 보통).
pub const AUTO_TURN_DEFAULT: u8 = 2;
const AUTO_TURN_MAX: u8 = crate::tuning::AUTO_TURN_K.len() as u8 - 1;
/// 소리 크기 기본값(8 = 80%).
pub const VOLUME_DEFAULT: u8 = 8;
/// 음악 크기의 기본(0296 — 0..=10): 곡이 효과음 밑에 깔리게 소리 크기(8)보다 한 칸 낮다.
pub const MUSIC_DEFAULT: u8 = 7;
/// 공격 예고 진하기 기본(0074, nail 0198 꼴): 10 중 5 = 50%. 70%가 0072의 진하기.
pub const TELLS_DEFAULT: u8 = 5;
/// 예고 타이밍의 기본(0128 끔 → 0339 켬, 사장 "공격 예고는 기본 켜는걸로 하자"): 예고가 안에서부터 차올라 다 차는 순간이 공격.
pub const TELL_TIMING_DEFAULT: bool = true;
/// 폰 진동(0379) — 기본 켬.
pub const VIBRATE_DEFAULT: bool = true;
/// 화면 흔들림 기본값(10 = 100%).
pub const SHAKE_DEFAULT: u8 = 10;
/// 피격 밝기 기본값(10 = 100% — 설정이 생기기 전과 같은 세기).
pub const HIT_FLASH_DEFAULT: u8 = 10;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Prefs {
    pub lang: Option<Lang>,
    pub bindings: Bindings,
    /// 화면 흔들림 0..=10(설정, 0052).
    pub shake: u8,
    /// 피격 밝기 0..=10(설정 — 맞은 순간의 빛).
    pub hit_flash: u8,
    /// 든 무기(무기 표의 자리, 0051).
    pub weapon: u8,
    /// 마우스 조준(0058).
    pub mouse: MouseAim,
    /// 소리 크기 0..=10(0064 M5).
    pub volume: u8,
    /// 음악 크기 0..=10(0296 — 곡 · 짧은 곡. 환경음은 소리 크기를 따른다).
    pub music: u8,
    /// 바닥 공격 예고 진하기 0..=10(0 = 끔, 0074).
    pub tells: u8,
    /// 바닥 예고의 "언제"를 채움으로 보이기(0128, 기본 켬 0339 — 끄면 농도가 짙어지는 꼴).
    pub tell_timing: bool,
    /// PC(0135): 전체 화면으로 시작(마지막에 고른 대로). 웹·Android는 쓰지 않는다.
    pub fullscreen: bool,
    /// 자유 시점 돌리기 민감도(가로, 세로) — `LOOK_SENS`의 자리(0191).
    pub look: (u8, u8),
    /// 터치 버튼 크기 — `TOUCH_SIZES`의 자리(0236).
    pub touch_size: u8,
    /// 자유 숄더뷰의 시점 자동 회전 — `AUTO_TURN_K`의 자리(0298, 0 끔 · 1 약 · 2 보통 · 3 강).
    pub auto_turn: u8,
    /// 폰 진동(0379 — 터치로 할 때 맞음 · 패링에 짧게).
    pub vibrate: bool,
}

/// 민감도 칸 → 자리(0 = 저장 전 = 기본).
fn look_from(c: u32) -> u8 {
    match c {
        0 => LOOK_DEFAULT,
        c => (c - 1).min(LOOK_SENS.len() as u32 - 1) as u8,
    }
}

fn lang_code(l: Lang) -> u32 {
    match l {
        Lang::Ko => 1,
        Lang::En => 2,
    }
}

fn lang_from(c: u32) -> Option<Lang> {
    match c {
        1 => Some(Lang::Ko),
        2 => Some(Lang::En),
        _ => None,
    }
}

fn encode(p: &Prefs) -> [u32; CELLS] {
    let mut v = [0u32; CELLS];
    v[0] = MAGIC;
    v[1] = p.lang.map_or(0, lang_code);
    let keys = p.bindings.encode();
    v[2..20].copy_from_slice(&keys[..18]);
    v[29..33].copy_from_slice(&keys[18..22]);
    v[40..42].copy_from_slice(&keys[22..]);
    v[20] = p.shake.min(10) as u32 + 1;
    v[21] = p.weapon as u32 + 1;
    v[22] = p.mouse.on as u32 + 1;
    v[23] = p.mouse.rest as u32 + 1;
    v[24] = p.mouse.size as u32 + 1;
    v[25] = p.volume.min(10) as u32 + 1;
    v[42] = p.music.min(10) as u32 + 1;
    v[43] = p.auto_turn.min(AUTO_TURN_MAX) as u32 + 1;
    v[26] = p.tells.min(10) as u32 + 1;
    v[27] = p.tell_timing as u32 + 1;
    v[44] = 1;
    v[28] = p.fullscreen as u32 + 1;
    v[33] = p.look.0 as u32 + 1;
    v[34] = p.look.1 as u32 + 1;
    v[35] = p.touch_size as u32 + 1;
    v[45] = p.vibrate as u32 + 1;
    v[46] = p.hit_flash.min(10) as u32 + 1;
    v[36..40].copy_from_slice(&p.bindings.encode_ult());
    v
}

/// 0058 칸 셋: 0(저장 전·옛 저장)이나 범위 밖이면 기본값.
fn mouse_from(on: u32, rest: u32, size: u32) -> MouseAim {
    let d = MouseAim::default();
    let pick = |c: u32, n: usize, def: u8| match c {
        1.. if (c as usize) <= n => (c - 1) as u8,
        _ => def,
    };
    MouseAim {
        on: match on {
            1 => false,
            2 => true,
            _ => d.on,
        },
        rest: pick(rest, REST_SECS.len(), d.rest),
        size: pick(size, RETICLE_SIZES as usize, d.size),
    }
}

fn shake_from(c: u32) -> u8 {
    if c == 0 {
        SHAKE_DEFAULT
    } else {
        (c - 1).min(10) as u8
    }
}

fn decode(v: &[u32; CELLS]) -> Option<Prefs> {
    if v[0] == MAGIC_V1 {
        return Some(Prefs {
            lang: lang_from(v[1]),
            bindings: Bindings::default_layout(),
            shake: SHAKE_DEFAULT,
            hit_flash: HIT_FLASH_DEFAULT,
            weapon: 0,
            mouse: MouseAim::default(),
            volume: VOLUME_DEFAULT,
            music: MUSIC_DEFAULT,
            tells: TELLS_DEFAULT,
            tell_timing: TELL_TIMING_DEFAULT,
            fullscreen: false,
            look: (LOOK_DEFAULT, LOOK_DEFAULT),
            touch_size: TOUCH_SIZE_DEFAULT,
            auto_turn: AUTO_TURN_DEFAULT,
            vibrate: VIBRATE_DEFAULT,
        });
    }
    if v[0] != MAGIC && v[0] != MAGIC_V2 && v[0] != MAGIC_V3 && v[0] != MAGIC_V4 {
        return None;
    }
    let keys: Vec<u32> = v[2..20]
        .iter()
        .chain(&v[29..33])
        .chain(&v[40..42])
        .copied()
        .collect();
    Some(Prefs {
        lang: lang_from(v[1]),
        // 옛 표식(…0002·…0003)의 저장은 **배치만** 기본으로 되돌린다(0151 · 0223 — 패드 평타가 RB로 옮겨 갔다). 공개 전이라
        // 옛 배치를 하나하나 옮겨 주는 코드는 두지 않는다(사장 2026-11-17).
        bindings: if v[0] == MAGIC_V2 || v[0] == MAGIC_V3 {
            Bindings::default_layout()
        } else {
            let mut b = Bindings::decode(&keys);
            if v[0] == MAGIC_V4 && b.pad(Bind::Attack) == Pad::R1 && b.pad(Bind::Cast) == Pad::West
            {
                b.set_pad(Bind::Attack, Pad::West);
            }
            b.ult = Bindings::decode_ult(&v[36..40]);
            // 큰 기술의 버튼 하나는 다른 동작이 안 쓰는 것만(0255) — 0261에 새로 붙은 무기 바꾸기(L3·X)가 그 자리를 가져갔으면 비운다.
            if let [Some(k), None] = b.ult.keys {
                if b.keys.contains(&k) {
                    b.ult.keys = [None, None];
                }
            }
            if let [Some(p), None] = b.ult.pads {
                if b.pads.contains(&p) {
                    b.ult.pads = [None, None];
                }
            }
            b
        },
        shake: shake_from(v[20]),
        hit_flash: match v[46] {
            0 => HIT_FLASH_DEFAULT,
            n => (n - 1).min(10) as u8,
        },
        weapon: v[21].saturating_sub(1).min(255) as u8,
        mouse: mouse_from(v[22], v[23], v[24]),
        volume: match v[25] {
            0 => VOLUME_DEFAULT,
            c => (c - 1).min(10) as u8,
        },
        music: match v[42] {
            0 => MUSIC_DEFAULT,
            c => (c - 1).min(10) as u8,
        },
        tells: match v[26] {
            0 => TELLS_DEFAULT,
            c => (c - 1).min(10) as u8,
        },
        // 끈 것은 기본이 켬이 된 뒤(칸 44)에 쓴 저장의 "끔"뿐 — 저장 전(0)과 옛 기본이 남은 끔은 지금의 기본으로(0339).
        tell_timing: match (v[27], v[44]) {
            (2, _) => true,
            (1, 1) => false,
            _ => TELL_TIMING_DEFAULT,
        },
        fullscreen: v[28] == 2,
        look: (look_from(v[33]), look_from(v[34])),
        touch_size: match v[35] {
            0 => TOUCH_SIZE_DEFAULT,
            c => (c - 1).min(TOUCH_SIZES.len() as u32 - 1) as u8,
        },
        auto_turn: match v[43] {
            0 => AUTO_TURN_DEFAULT,
            c => (c - 1).min(AUTO_TURN_MAX as u32) as u8,
        },
        // 0 = 저장 전(옛 저장 포함) → 기본 켬.
        vibrate: match v[45] {
            1 => false,
            2 => true,
            _ => VIBRATE_DEFAULT,
        },
    })
}

#[cfg(target_arch = "wasm32")]
mod store {
    extern "C" {
        fn knell_pref_get(i: u32) -> u32;
        fn knell_pref_set(i: u32, v: u32);
    }

    pub fn load_all() -> [u32; super::CELLS] {
        let mut v = [0u32; super::CELLS];
        for (i, x) in v.iter_mut().enumerate() {
            // SAFETY: 정수 하나를 받아 정수를 돌려주는 JS 함수(web/index.html).
            *x = unsafe { knell_pref_get(i as u32) };
        }
        v
    }

    pub fn save_all(v: &[u32; super::CELLS]) {
        for (i, x) in v.iter().enumerate() {
            // SAFETY: 위와 같음.
            unsafe { knell_pref_set(i as u32, *x) };
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod store {
    use super::CELLS;
    use std::path::{Path, PathBuf};

    /// 앱 전용 폴더(nail `profile::data_dir`과 같은 자리 고르기). Android는 프로세스 이름(= 패키지 이름, 개발판은 `.dev`)에서.
    pub fn data_dir() -> Option<PathBuf> {
        if let Some(d) = std::env::var_os("KNELL_SAVE_DIR") {
            return Some(PathBuf::from(d));
        }
        if cfg!(target_os = "android") {
            let cmdline = std::fs::read_to_string("/proc/self/cmdline").unwrap_or_default();
            let pkg = cmdline.split(['\0', ':']).next().unwrap_or("").trim();
            if pkg.is_empty() {
                return None;
            }
            return Some(PathBuf::from(format!("/data/data/{pkg}/files")));
        }
        if cfg!(target_os = "windows") {
            return Some(PathBuf::from(std::env::var_os("APPDATA")?).join("knellroot"));
        }
        if cfg!(any(target_os = "macos", target_os = "ios")) {
            return Some(
                PathBuf::from(std::env::var_os("HOME")?)
                    .join("Library/Application Support/knellroot"),
            );
        }
        match std::env::var_os("XDG_DATA_HOME") {
            Some(d) => Some(PathBuf::from(d).join("knellroot")),
            None => Some(PathBuf::from(std::env::var_os("HOME")?).join(".local/share/knellroot")),
        }
    }

    fn path() -> Option<PathBuf> {
        data_dir().map(|d| d.join("prefs.txt"))
    }

    /// 파일 한 줄: 칸 값을 빈칸으로. 없거나 깨졌으면 0(= 저장 전).
    pub fn read_from(p: &Path) -> [u32; CELLS] {
        let mut v = [0u32; CELLS];
        if let Ok(s) = std::fs::read_to_string(p) {
            for (x, w) in v.iter_mut().zip(s.split_whitespace()) {
                *x = w.parse().unwrap_or(0);
            }
        }
        v
    }

    /// 임시 파일에 쓰고 이름을 바꾼다(쓰다 꺼져도 옛 저장이 남는다).
    pub fn write_to(p: &Path, v: &[u32; CELLS]) -> bool {
        let result = (|| {
            if let Some(d) = p.parent() {
                std::fs::create_dir_all(d)?;
            }
            let line: Vec<String> = v.iter().map(|x| x.to_string()).collect();
            let tmp = p.with_extension("tmp");
            std::fs::write(&tmp, line.join(" "))?;
            std::fs::rename(&tmp, p)
        })();
        result.is_ok()
    }

    pub fn load_all() -> [u32; CELLS] {
        path().map(|p| read_from(&p)).unwrap_or([0; CELLS])
    }

    pub fn save_all(v: &[u32; CELLS]) {
        if let Some(p) = path() {
            write_to(&p, v);
        }
    }
}

/// 기록 폴더(데스크톱·Android) — 기록(`save.rs`)도 같은 폴더를 쓴다.
#[cfg(not(target_arch = "wasm32"))]
pub fn data_dir() -> Option<std::path::PathBuf> {
    store::data_dir()
}

pub fn load() -> Option<Prefs> {
    decode(&store::load_all())
}

pub fn save(p: &Prefs) {
    store::save_all(&encode(p));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::{Bind, Pad};
    use macroquad::prelude::MouseButton;

    #[test]
    fn hit_flash_preserves_legacy_and_explicit_zero() {
        let mut raw = [0; CELLS];
        raw[0] = MAGIC;
        let mut p = decode(&raw).unwrap();
        assert_eq!(p.hit_flash, HIT_FLASH_DEFAULT);
        for intensity in [0, 4, 10] {
            p.hit_flash = intensity;
            let saved = encode(&p);
            assert_eq!(saved[46], u32::from(intensity) + 1);
            assert_eq!(decode(&saved).unwrap(), p);
        }
    }

    /// 0223: 0x…0003 저장(패드 평타 = X이던 때)은 **배치만** 기본으로 되돌린다(평타 = RB) — 다른 설정은 그대로.
    #[test]
    fn a_pre_rb_attack_layout_resets_the_bindings_only() {
        let mut old = Bindings::default_layout();
        old.set_pad(Bind::Attack, Pad::West);
        let p = Prefs {
            lang: Some(Lang::Ko),
            bindings: old,
            shake: 4,
            hit_flash: HIT_FLASH_DEFAULT,
            weapon: 0,
            mouse: MouseAim::default(),
            volume: 3,
            music: 4,
            tells: 8,
            tell_timing: false,
            fullscreen: false,
            look: (5, 5),
            touch_size: TOUCH_SIZE_DEFAULT,
            auto_turn: AUTO_TURN_DEFAULT,
            vibrate: VIBRATE_DEFAULT,
        };
        let mut v = encode(&p);
        v[0] = MAGIC_V3;
        let got = decode(&v).unwrap();
        assert_eq!(got.bindings, Bindings::default_layout());
        assert_eq!(got.bindings.pad(Bind::Attack), Pad::West);
        assert_eq!((got.lang, got.shake, got.volume), (p.lang, 4, 3));
    }

    /// 0255: 0x…0004 저장(패드 공격 = RB·특수 = X이던 때)은 그 둘이 옛 기본 그대로면 맞바꾸고(근접 X·원거리 RB), 사람이 바꾼 패드·키보드는 그대로.
    /// 큰 기술의 따로 붙인 버튼(36..40)은 왕복한다.
    #[test]
    fn an_rb_attack_pad_turns_into_x_melee_and_rb_ranged_and_the_ult_cells_round_trip() {
        use crate::input::UltBind;
        let mut old = Bindings::default_layout();
        old.set_pad(Bind::Attack, Pad::R1);
        old.set_key(Bind::Attack, 5);
        assert_eq!(old.pad(Bind::Cast), Pad::West);
        let p = Prefs {
            lang: Some(Lang::Ko),
            bindings: old,
            shake: 4,
            hit_flash: HIT_FLASH_DEFAULT,
            weapon: 0,
            mouse: MouseAim::default(),
            volume: 3,
            music: 4,
            tells: 8,
            tell_timing: false,
            fullscreen: false,
            look: (5, 5),
            touch_size: TOUCH_SIZE_DEFAULT,
            auto_turn: AUTO_TURN_DEFAULT,
            vibrate: VIBRATE_DEFAULT,
        };
        let mut v = encode(&p);
        v[0] = MAGIC_V4;
        v[36..40].fill(0);
        let got = decode(&v).unwrap().bindings;
        assert_eq!(
            (got.pad(Bind::Attack), got.pad(Bind::Cast)),
            (Pad::West, Pad::R1)
        );
        assert_eq!(got.keys[Bind::Attack as usize], 5, "the keyboard stays");
        assert_eq!(got.ult, UltBind::default());
        // 사람이 바꾼 패드(공격 = Y)는 그대로.
        let mut mine = old;
        mine.set_pad(Bind::Attack, Pad::North);
        let mut v = encode(&Prefs {
            bindings: mine,
            ..p
        });
        v[0] = MAGIC_V4;
        assert_eq!(decode(&v).unwrap().bindings.pad(Bind::Attack), Pad::North);
        // 큰 기술 칸 왕복.
        let mut b = Bindings::default_layout();
        b.ult = UltBind {
            keys: [Some(3), Some(4)],
            pads: [Some(Pad::L1), Some(Pad::R1)],
        };
        let got = decode(&encode(&Prefs { bindings: b, ..p }))
            .unwrap()
            .bindings;
        assert_eq!(got.ult, b.ult);
    }

    /// 0261: 무기 바꾸기는 뒤에 붙인 칸(40..42) — 옛 저장(그 칸 0)은 기본 L3·X를 받고 다른 칸은 그대로다. 옛 저장이 큰 기술을
    /// L3 하나에 붙여 두었으면 그 자리를 무기 바꾸기가 가져가고 큰 기술은 비운다(한 버튼이 두 일을 하지 않게 — 스킬 둘 함께는 남는다).
    #[test]
    fn old_prefs_get_the_weapon_swap_on_l3_and_an_ult_on_l3_steps_aside() {
        use crate::input::{Slot, UltBind};
        use macroquad::prelude::KeyCode;
        let mut old = Bindings::keyboard_only();
        old.set_pad(Bind::Attack, Pad::North);
        old.ult = UltBind {
            keys: [None, None],
            pads: [Some(Pad::L3), None],
        };
        let p = Prefs {
            lang: None,
            bindings: old,
            shake: SHAKE_DEFAULT,
            hit_flash: HIT_FLASH_DEFAULT,
            weapon: 0,
            mouse: MouseAim::default(),
            volume: VOLUME_DEFAULT,
            music: MUSIC_DEFAULT,
            tells: TELLS_DEFAULT,
            tell_timing: TELL_TIMING_DEFAULT,
            fullscreen: false,
            look: (LOOK_DEFAULT, LOOK_DEFAULT),
            touch_size: TOUCH_SIZE_DEFAULT,
            auto_turn: AUTO_TURN_DEFAULT,
            vibrate: VIBRATE_DEFAULT,
        };
        let mut v = encode(&p);
        v[40] = 0;
        v[41] = 0;
        let got = decode(&v).unwrap().bindings;
        assert_eq!(got.pad(Bind::Swap), Pad::L3);
        assert_eq!(got.key(Bind::Swap), Slot::Key(KeyCode::X));
        assert_eq!(got.pad(Bind::Attack), Pad::North, "the rest stays");
        assert_eq!(got.ult.pads, [None, None]);
        // 새 판은 그대로 왕복한다.
        assert_eq!(
            decode(&encode(&p)).unwrap().bindings.pad(Bind::Swap),
            Pad::L3
        );
    }

    /// 0151: 표식이 0x…0002인 저장(배치 칸 4·5 = Q·E / LT·RT가 땅 돌리기였다)은 **배치만** 기본으로 되돌린다 — 다른 설정은 그대로.
    /// 새 기본: 스킬 = Q·E / LT·RT, 땅 돌리기 = Z·C / 십자 ←·→. 스킬 칸(29..33)까지 왕복한다.
    #[test]
    fn a_pre_skill_layout_resets_the_bindings_only_and_the_new_cells_round_trip() {
        use crate::input::Slot;
        use macroquad::prelude::KeyCode;
        let mut b = Bindings::default_layout();
        b.set_key(Bind::Attack, 5);
        let p = Prefs {
            lang: Some(Lang::En),
            bindings: b,
            shake: 4,
            hit_flash: HIT_FLASH_DEFAULT,
            weapon: 2,
            mouse: MouseAim::default(),
            volume: 3,
            music: 4,
            tells: 8,
            tell_timing: true,
            fullscreen: true,
            look: (5, 1),
            touch_size: TOUCH_SIZE_DEFAULT,
            auto_turn: AUTO_TURN_DEFAULT,
            vibrate: VIBRATE_DEFAULT,
        };
        let mut old = encode(&p);
        old[0] = MAGIC_V2;
        old[29..33].fill(0);
        let want = Prefs {
            bindings: Bindings::default_layout(),
            ..p
        };
        assert_eq!(decode(&old), Some(want));
        let d = Bindings::default_layout();
        assert_eq!(
            (d.pad(Bind::Skill1), d.pad(Bind::Skill2)),
            (Pad::L2, Pad::R2)
        );
        assert_eq!(
            (d.pad(Bind::TurnLeft), d.pad(Bind::TurnRight)),
            (Pad::DLeft, Pad::DRight)
        );
        assert_eq!(d.key(Bind::Skill1), Slot::Key(KeyCode::Q));
        assert_eq!(d.key(Bind::Skill2), Slot::Key(KeyCode::E));
        assert_eq!(d.key(Bind::TurnLeft), Slot::Key(KeyCode::Z));
        assert_eq!(d.key(Bind::TurnRight), Slot::Key(KeyCode::C));
        // 스킬을 다른 버튼으로 옮긴 배치도 그대로 돌아온다(맞바꾸기 — 십자 ← ↔ LT).
        let mut moved = d;
        moved.set_pad(Bind::Skill1, Pad::DLeft);
        moved.set_key(Bind::Skill2, 19);
        assert_eq!(moved.pad(Bind::TurnLeft), Pad::L2, "swapped");
        let back = decode(&encode(&Prefs {
            bindings: moved,
            ..p
        }));
        assert_eq!(back.unwrap().bindings, moved);
        // 스킬 칸만 빈 저장(있을 수 없지만): 그 칸만 기본값.
        let mut holes = encode(&p);
        holes[29..33].fill(0);
        let got = decode(&holes).unwrap().bindings;
        assert_eq!(got.keys[..9], b.keys[..9]);
        assert_eq!(got.pad(Bind::Skill1), Pad::L2);
    }

    #[test]
    fn prefs_round_trip_and_unknown_storage_reads_as_defaults() {
        let mut b = Bindings::default_layout();
        b.set_key(Bind::Attack, 5);
        b.set_pad(Bind::Parry, Pad::R1);
        let p = Prefs {
            lang: Some(Lang::En),
            bindings: b,
            shake: 4,
            hit_flash: HIT_FLASH_DEFAULT,
            weapon: 2,
            mouse: MouseAim {
                on: false,
                rest: 3,
                size: 0,
            },
            volume: 3,
            music: 4,
            tells: 8,
            tell_timing: false,
            fullscreen: false,
            look: (0, 8),
            touch_size: TOUCH_SIZE_DEFAULT,
            auto_turn: AUTO_TURN_DEFAULT,
            vibrate: VIBRATE_DEFAULT,
        };
        assert_eq!(decode(&encode(&p)), Some(p));
        // 0191 전 저장(민감도 칸 0): 100%.
        let mut old = encode(&p);
        old[33] = 0;
        old[34] = 0;
        assert_eq!(decode(&old).unwrap().look, (LOOK_DEFAULT, LOOK_DEFAULT));
        assert_eq!(LOOK_SENS[LOOK_DEFAULT as usize], 100);
        assert_eq!(decode(&[0; CELLS]), None, "nothing saved yet");
        // 0074 전 저장(예고 칸 0): 기본값.
        let mut old = encode(&p);
        old[26] = 0;
        assert_eq!(decode(&old).unwrap().tells, TELLS_DEFAULT);
        // 0128 전 저장(타이밍 칸 0): 지금의 기본(켬, 0339). 켠 것은 그대로 돌아온다.
        let mut old = encode(&p);
        old[27] = 0;
        assert!(decode(&old).unwrap().tell_timing);
        let on = Prefs {
            tell_timing: true,
            ..p
        };
        assert!(decode(&encode(&on)).unwrap().tell_timing);
        // 기본이 켬으로 바뀌기 전(0339 — 칸 44가 0)의 "끔"은 옛 기본이 남은 것: 켬으로 읽는다. 그 뒤에 끈 것은 끈 채로 돌아온다.
        let off = Prefs {
            tell_timing: false,
            ..p
        };
        let mut old = encode(&off);
        old[44] = 0;
        assert!(decode(&old).unwrap().tell_timing);
        assert!(!decode(&encode(&off)).unwrap().tell_timing);
        // 아주 옛 표식의 저장도 지금의 기본으로.
        let mut first = [0u32; CELLS];
        first[0] = MAGIC_V1;
        assert!(decode(&first).unwrap().tell_timing);
        // 0135 전 저장(전체 화면 칸 0): 창. 전체 화면으로 고른 것은 그대로 돌아온다.
        let mut old = encode(&p);
        old[28] = 0;
        assert!(!decode(&old).unwrap().fullscreen);
        let fs = Prefs {
            fullscreen: true,
            ..p
        };
        assert!(decode(&encode(&fs)).unwrap().fullscreen);
        let mut bad = encode(&p);
        bad[2] = 999; // 범위 밖 키 → 배치는 기본값
        assert_eq!(decode(&bad).unwrap().bindings, Bindings::default_layout());
        // 0027 전 저장(점프 칸이 0): 나머지는 그대로, 점프만 기본값.
        let mut old = encode(&p);
        old[14] = 0;
        old[15] = 0;
        let got = decode(&old).unwrap().bindings;
        assert_eq!(got.keys[..6], b.keys[..6]);
        assert_eq!(got.pads[Bind::Jump as usize], Pad::South);
        // 0031 전 저장(등잔 칸이 0): 등잔만 기본값(R·Y, 0048).
        let plain = Prefs {
            lang: Some(Lang::En),
            bindings: Bindings::default_layout(),
            shake: SHAKE_DEFAULT,
            hit_flash: HIT_FLASH_DEFAULT,
            weapon: 0,
            mouse: MouseAim::default(),
            volume: VOLUME_DEFAULT,
            music: MUSIC_DEFAULT,
            tells: TELLS_DEFAULT,
            tell_timing: TELL_TIMING_DEFAULT,
            fullscreen: false,
            look: (LOOK_DEFAULT, LOOK_DEFAULT),
            touch_size: TOUCH_SIZE_DEFAULT,
            auto_turn: AUTO_TURN_DEFAULT,
            vibrate: VIBRATE_DEFAULT,
        };
        let mut old = encode(&plain);
        old[16..].fill(0);
        let got = decode(&old).unwrap().bindings;
        assert_eq!(got, Bindings::default_layout());
        // 사용자가 R1을 이미 다른 동작(패링)에 붙여 둔 옛 저장이면: 배치는 그대로, 등잔은 비어 있는 버튼.
        let mut old = encode(&p);
        old[16..].fill(0);
        let got = decode(&old).unwrap().bindings;
        assert_eq!(got.keys[..7], b.keys[..7]);
        assert_eq!(got.pads[..7], b.pads[..7]);
        assert_eq!(b.pads[Bind::Parry as usize], Pad::R1);
        assert_ne!(got.pads[Bind::Flask as usize], Pad::R1);
        // 0048 전 저장(표식 0x…0001 — 18..20 칸이 상호작용이었다): 언어는 살리고 배치는 기본값(등잔 Y·마법 RB).
        let mut v1 = encode(&p);
        v1[0] = MAGIC_V1;
        let got = decode(&v1).unwrap();
        assert_eq!(got.lang, Some(Lang::En));
        assert_eq!(got.bindings, Bindings::default_layout());
        assert_eq!(got.bindings.pad(Bind::Flask), Pad::North);
        assert_eq!(got.bindings.pad(Bind::Cast), Pad::R1);
        assert_eq!(got.bindings.pad(Bind::Attack), Pad::West);
        // 0052 전 저장(흔들림·무기 칸이 0): 흔들림 기본값 10, 무기는 첫째(검).
        let mut old = encode(&p);
        old[20] = 0;
        old[21] = 0;
        let got = decode(&old).unwrap();
        assert_eq!((got.shake, got.weapon), (SHAKE_DEFAULT, 0));
        assert_eq!(decode(&encode(&p)).unwrap().shake, 4);
    }

    /// 0058: 마우스 버튼 칸이 저장되고(키 칸 뒤 번호), 마우스 조준 칸 셋이 0058 전 저장(0)이나 범위 밖이면 기본값(켬·1초·보통).
    #[test]
    fn mouse_slots_and_mouse_aim_cells_round_trip() {
        use crate::input::{Slot, NSLOTS};
        let mut b = Bindings::keyboard_only();
        b.set_key(Bind::Parry, (NSLOTS - 1) as u8);
        assert_eq!(b.key(Bind::Parry), Slot::Mouse(MouseButton::Middle));
        let p = Prefs {
            lang: Some(Lang::Ko),
            bindings: b,
            shake: SHAKE_DEFAULT,
            hit_flash: HIT_FLASH_DEFAULT,
            weapon: 0,
            mouse: MouseAim {
                on: true,
                rest: 2,
                size: 2,
            },
            volume: 0,
            music: 0,
            tells: 0,
            tell_timing: false,
            fullscreen: false,
            look: (LOOK_DEFAULT, LOOK_DEFAULT),
            touch_size: TOUCH_SIZE_DEFAULT,
            auto_turn: AUTO_TURN_DEFAULT,
            vibrate: VIBRATE_DEFAULT,
        };
        assert_eq!(decode(&encode(&p)), Some(p));
        let mut old = encode(&p);
        old[22..].fill(0);
        assert_eq!(decode(&old).unwrap().mouse, MouseAim::default());
        assert_eq!(
            decode(&old).unwrap().volume,
            VOLUME_DEFAULT,
            "0064 M5 전 저장 = 기본 크기"
        );
        old[23] = 99;
        old[24] = 99;
        assert_eq!(decode(&old).unwrap().mouse, MouseAim::default());
        let mut bad = encode(&p);
        bad[2] = NSLOTS as u32 + 1;
        assert_eq!(decode(&bad).unwrap().bindings, Bindings::default_layout());
    }

    /// 음악 크기(0296)는 뒤에 붙인 칸 하나(42): 0..=10이 그대로 오가고, 그 칸이 없던 저장(0)은 기본 크기 — 다른 칸의 뜻은 그대로.
    #[test]
    fn music_volume_is_an_appended_slot_and_old_saves_read_the_default() {
        let base = decode(&{
            let mut v = [0u32; CELLS];
            v[0] = MAGIC;
            v
        })
        .unwrap();
        assert_eq!(base.music, MUSIC_DEFAULT);
        for m in 0..=10u8 {
            let p = Prefs { music: m, ..base };
            let v = encode(&p);
            assert_eq!(v[42], m as u32 + 1);
            assert_eq!(decode(&v).unwrap().music, m);
            // 소리 크기의 칸(25)은 음악 크기를 따라 바뀌지 않는다.
            assert_eq!(v[25], encode(&base)[25]);
        }
        // 0296 전의 저장: 칸 42가 없다(0).
        let mut old = encode(&Prefs { music: 2, ..base });
        old[42] = 0;
        let got = decode(&old).unwrap();
        assert_eq!(got.music, MUSIC_DEFAULT);
        assert_eq!(Prefs { music: 2, ..got }, Prefs { music: 2, ..base });
        // 넘친 값은 끝에서 멈춘다.
        old[42] = 99;
        assert_eq!(decode(&old).unwrap().music, 10);
    }

    /// 시점 자동 회전(0298)은 뒤에 붙인 칸 하나(43): 넷의 자리가 그대로 오가고, 그 칸이 없던 저장(0)은 보통 — 다른 칸은 그대로.
    #[test]
    fn auto_turn_is_an_appended_slot_and_old_saves_read_the_default() {
        let base = decode(&{
            let mut v = [0u32; CELLS];
            v[0] = MAGIC;
            v
        })
        .unwrap();
        assert_eq!(base.auto_turn, AUTO_TURN_DEFAULT);
        assert_eq!(
            crate::tuning::AUTO_TURN_K[AUTO_TURN_DEFAULT as usize],
            0.8,
            "보통"
        );
        for a in 0..=AUTO_TURN_MAX {
            let v = encode(&Prefs {
                auto_turn: a,
                ..base
            });
            assert_eq!(v[43], a as u32 + 1);
            assert_eq!(decode(&v).unwrap().auto_turn, a);
            assert_eq!(v[..43], encode(&base)[..43], "other cells untouched");
        }
        let mut old = encode(&Prefs {
            auto_turn: 0,
            ..base
        });
        old[43] = 0;
        assert_eq!(decode(&old).unwrap().auto_turn, AUTO_TURN_DEFAULT);
        old[43] = 99;
        assert_eq!(decode(&old).unwrap().auto_turn, AUTO_TURN_MAX);
    }

    /// 폰 진동(0379): 칸 45, 끔도 저장되고, 옛 저장(0)은 기본 켬.
    #[test]
    fn vibration_rides_cell_45_and_old_saves_keep_it_on() {
        let base = decode(&{
            let mut v = [0u32; CELLS];
            v[0] = MAGIC;
            v
        })
        .unwrap();
        assert!(base.vibrate);
        for on in [false, true] {
            let v = encode(&Prefs {
                vibrate: on,
                ..base
            });
            assert_eq!(v[45], on as u32 + 1);
            assert_eq!(decode(&v).unwrap().vibrate, on);
            assert_eq!(v[..45], encode(&base)[..45], "other cells untouched");
        }
        let mut old = encode(&Prefs {
            vibrate: false,
            ..base
        });
        old[45] = 0;
        assert!(decode(&old).unwrap().vibrate);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn the_native_prefs_file_round_trips() {
        let dir = std::env::temp_dir().join(format!("knell-prefs-test-{}", std::process::id()));
        let p = dir.join("prefs.txt");
        assert_eq!(store::read_from(&p), [0u32; CELLS]);
        let prefs = Prefs {
            lang: Some(Lang::Ko),
            bindings: Bindings::default_layout(),
            shake: 7,
            hit_flash: HIT_FLASH_DEFAULT,
            weapon: 1,
            mouse: MouseAim::default(),
            volume: 10,
            music: 10,
            tells: 10,
            tell_timing: false,
            fullscreen: false,
            look: (2, 6),
            touch_size: TOUCH_SIZE_DEFAULT,
            auto_turn: AUTO_TURN_DEFAULT,
            vibrate: VIBRATE_DEFAULT,
        };
        assert!(store::write_to(&p, &encode(&prefs)));
        assert_eq!(decode(&store::read_from(&p)), Some(prefs));
        let _ = std::fs::remove_dir_all(dir);
    }
}
