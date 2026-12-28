//! 입력 레이어(nail 규칙 그대로): 이 파일 밖에서는 `KeyCode`도 패드 버튼도 보지 않는다.
//! 프레임마다 `poll()`로 읽고 눌림(edge)은 래치에 모아 두며, 로직 틱의 `take()`가 소비한다.
//!
//! 기본 배치(패드 W3C 표준 자리 / 키보드+마우스 0058 / 키보드만 0024·0048) — 표는 `Bindings::default_layout`·`keyboard_only`:
//!   이동 = 왼쪽 스틱(십자 키는 싸움에서 걷지 않는다, 0151) / WASD(·화살표)      조준 = 오른쪽 스틱 / 커서(최근 만진 것만, 0058) — 안 쓰면 자동 조준(0014)
//!   공격 X / 왼쪽 클릭 / J      마법 RB / 오른쪽 클릭 / U      회피 B / Space      패링 LB / L-Shift / K
//!   락온 R3 / 휠 클릭 / L      땅 돌리기 십자 ←·→ / Z·C(0151)      스킬 LT·RT / Q·E(함께 = 큰 기술)      점프·상호작용 A / F      등잔 Y / R
//!   멈춤 = Start / Esc·P · 메뉴 = 십자·왼쪽 스틱(한 번씩)·A 확인·B 뒤로 / 화살표·WASD·Enter·Esc(0019)
//!   장비 창 = Select / Tab(0070) · 랩 열기 = F1(개발판)          랩 안: 십자(↑↓ 고르기, ←→ 바꾸기), LB = 10배(랩이 열려 있으면 왼쪽 돌리기 대신), Y = 초기화, B·X키 = 내보내기,
//!   LT = 슬롯에 담기, RT = A/B 바꾸기, 1~7 = 시나리오 바꾸기(dev 기능)
//!   터치(`touch.rs`, 0006) = 왼쪽 반 가상 스틱 + 오른쪽 아래 공격·회피·락온·↶↷, 오른쪽 위 랩·시나리오(dev).
//!
//! 지금 쓰는 장치(`Device`)는 마지막으로 만진 것. 터치 오버레이는 장치가 터치일 때만 그린다(nail 0036·0172).
use std::sync::atomic::{AtomicU8, Ordering};

use macroquad::prelude::*;

#[cfg(not(pad_keys))]
use gamepads::{Button, Gamepads};

use std::sync::Mutex;

use crate::touch::{Overlay, Touch};
use crate::tuning;

mod collect;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Device {
    Keys,
    Pad,
    Touch,
}

static DEVICE: AtomicU8 = AtomicU8::new(u8::MAX);

/// 이번 프레임에 전체 화면 키(F11, PC만 — 0135, nail 0240)를 눌렀나. 창 일이라 `Actions`(게임 동작)에 넣지 않고,
/// 키 배치(`KEYS`)에도 없다(어떤 배치에서도 같은 키).
pub fn fullscreen_pressed() -> bool {
    crate::DESKTOP && is_key_pressed(KeyCode::F11)
}

pub fn device() -> Device {
    match DEVICE.load(Ordering::Relaxed) {
        u8::MAX => initial_device(),
        1 => Device::Pad,
        2 => Device::Touch,
        _ => Device::Keys,
    }
}

fn set_device(d: Device) {
    DEVICE.store(d as u8, Ordering::Relaxed);
}

/// 아무것도 만지기 전: 손가락이 주 포인터인 기기(폰·태블릿 브라우저)면 터치 — 첫 화면부터 버튼이 보이게.
fn initial_device() -> Device {
    #[cfg(target_arch = "wasm32")]
    {
        extern "C" {
            fn knell_coarse_pointer() -> u32;
        }
        // SAFETY: 인자 없이 정수를 돌려주는 JS 함수(web/index.html의 knell_device 플러그인).
        if unsafe { knell_coarse_pointer() } != 0 {
            return Device::Touch;
        }
        Device::Keys
    }
    // iOS 앱(0136)도 손가락이 주 포인터 — 첫 화면부터 터치 버튼이 보이게(패드는 iOS에서 아직 안 된다).
    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        Device::Touch
    }
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    {
        Device::Keys
    }
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Actions {
    /// 이동. x = 오른쪽, y = 위(앞). 길이 0..=1.
    pub move_dir: Vec2,
    /// 조준(오른쪽 스틱, 0014). 이동과 같은 축. 0이면 겨누지 않음.
    pub aim: Vec2,
    /// 커서(0058): 마우스 조준이 켜져 있고 최근(`MouseAim::rest_secs`) 마우스를 만졌을 때만 화면 자리(논리 px). 상태 — 틱이 지우지 않는다.
    pub cursor: Option<Vec2>,
    /// 커서를 비춘 땅 위의 점(월드 x·z) — 앱이 카메라로 `cursor`에서 채운다(0058). 있으면 월드는 오른쪽 스틱처럼 그쪽을 겨눈다.
    pub aim_at: Option<Vec2>,
    /// 시점 거리 단계(0181): + = 당기기(패드 십자 ↑ · 키보드 ↑ · 휠 위 · 두 손가락 벌리기), − = 밀기. 틱마다 소비.
    pub zoom: i32,
    /// 자유 숄더뷰의 시점 돌리기(0181, 논리 px — 잡힌 마우스의 움직임·화면 오른쪽 끌기): x + = 오른쪽을 본다, y + = 아래를 본다.
    /// 오른쪽 스틱(`aim`)·키보드 ←·→는 앱이 빠르기로 더한다.
    pub look: Vec2,
    /// 시점 바꾸기(0184 — 터치의 시점 버튼): 쿼터뷰 ↔ 자유 숄더뷰. 틱마다 소비.
    pub view: bool,
    /// 주/부무기 바꾸기(0223 — 터치의 바꾸기 버튼 · 배치표의 `Bind::Swap` 0261: 패드 L3·키보드 X). 틱마다 소비.
    pub swap: bool,
    pub attack: bool,
    /// 공격 버튼을 쥐고 있나(상태, 강공격 모으기 0030). 눌림 `attack`과 달리 틱이 지우지 않는다.
    pub attack_held: bool,
    pub dodge: bool,
    /// 회피 버튼을 쥐고 있나(상태, 0076): 회피가 끝났을 때 아직 쥐고 있으면 달린다(KB nail 0209).
    pub dodge_held: bool,
    /// 패링(0025): 누른 뒤 짧은 창 안에 앞쪽에서 오는 근접 공격을 튕긴다.
    pub parry: bool,
    /// 패링 버튼을 쥐고 있다(0223 — 한손 무기 + 방패면 패링 창 뒤에 막기로 이어진다).
    pub parry_held: bool,
    /// 점프(0027). 공중에서 공격 = 내려찍기.
    pub jump: bool,
    /// 등잔 마시기(0031).
    pub flask: bool,
    /// 상호작용(0032): 쉼터에서 쉬기 — 패드·키보드는 점프 버튼이 같이 한다(0048, 월드가 가른다). 터치만 따로 버튼.
    pub interact: bool,
    /// 마법(0048): 조준 스틱 쪽(안 쥐면 락온·자동 조준·바라보는 쪽)으로 탄 하나.
    pub cast: bool,
    /// RB를 쥐고 있나(상태, 0056 원거리 강공격 모으기).
    pub cast_held: bool,
    /// 끌어 조준(0217, 터치만): `aim`이 손가락이 끈 쪽이다 — 락온보다 앞선다. 뗀 프레임의 쪽은 그 누름과 함께 틱까지 남는다.
    pub aim_drag: bool,
    /// 끈 거리의 몫(0306 — 브롤스타즈 꼴, 터치만): 끌어 겨눈 손가락이 조준 원의 어디까지 갔나 — 0 = 취소 자리의 끝, 1 = 원의
    /// 테(그 밖도 1). `aim_drag`와 같이 오고 같이 남는다. 땅 위의 자리를 가지는 일(신성한 빛 · 놓는 스킬 · 뛰어들기)이 닿는 거리에
    /// 곱한다(`world::Far`) — 곧게 나는 탄은 쪽만 쓴다.
    pub aim_far: Option<f32>,
    /// 겨눌 일이 올라간 버튼을 끌지 않고 눌렀다(터치만) — 사격·수류탄·스킬도 가까운 적을 찾는다(브롤스타즈 꼴).
    pub auto_aim: bool,
    /// 원거리 버튼을 누름 없이 쥐고 있다(터치 끌어 조준 — 떼야 쏜다): 오래 쥐면 모으기로 들어간다.
    pub aim_hold: bool,
    /// 자유 숄더뷰(0219): 원거리는 카메라가 보는 쪽으로 겨눈다(조준 표시 = 화면 가운데의 앞). 앱이 틱마다 채운다(래치 밖).
    pub aim_ahead: bool,
    /// 숄더뷰 크로스헤어(0222 → 0227)가 겨누는 적의 자리(XZ): 원거리의 쪽만 바꾼다 — 몸·근접 자동 조준은 모른다(`aim_at`과 다르다).
    /// 앱이 틱마다 채운다(래치 밖).
    pub aim_sight: Option<Vec2>,
    /// 자유 숄더뷰의 조준 자리(0288 — XZ): 크로스헤어의 시선이 처음 닿는 적, 없으면 발 높이의 땅. 놓는 스킬(눈발 · 덫)과 화살비가
    /// 여기에 내린다(사장 2026-11-29 "숄더뷰에서 투척 스킬류 조준 한 곳으로 발사되지 않음"). 앱이 틱마다 채운다(래치 밖).
    pub aim_spot: Option<Vec2>,
    /// 패드 조준 보조(0219): 겨눈 쪽 ± 이 각(도) 안의 적에게 원거리를 붙인다 — 0 = 없음(마우스·터치·키보드). 앱이 틱마다 채운다.
    pub aim_assist: f32,
    pub lock: bool,
    /// 땅 돌리기 오른쪽·왼쪽 버튼(0012·0028): 캐릭터 기준 90° — 몸이 제 오른쪽(왼쪽)으로 돌아서고 화면도 같은 쪽으로 90°
    /// (`world::plan_turn`).
    pub turn_right: bool,
    pub turn_left: bool,
    /// 돌리기 버튼을 쥐고 있는 쪽(상태, 0338 — −1 왼 · 0 · +1 오른): 락온 중이면 그 쪽을 넘겨다본다(`Camera::peek_dir`) —
    /// 패드 십자 ←·→, 키보드 돌리기 둘(배치 — 기본 Z · C). 틱이 지우지 않는다.
    pub peek: i8,
    /// 락온 대상 바꾸기(눌림, 0338 — −1 왼 · +1 오른): 오른쪽 스틱을 그 쪽으로 튕김(`collect::flick`) · 키보드 ←·→ · 마우스 휠 ·
    /// 터치의 ◀ ▶. 락온 중이 아니면 월드가 버린다(같은 손이 그때는 조준 · 시점 · 거리 단계다). 틱마다 소비.
    pub switch: i8,
    /// 스킬 버튼 둘(0151): LT·RT / Q·E. 싸움에서는 끼운 스킬, 메뉴에서는 빠른 바꾸기(1 = 왼쪽, 2 = 오른쪽 — 예전 돌리기 버튼의 몫).
    /// 둘을 함께 누르면 큰 기술 — 월드가 가른다(시동 안의 바꿔치기).
    pub skill1: bool,
    pub skill2: bool,
    /// 큰 창의 탭 넘기기(0164 → 0175): 패드 = 어깨 LB·RB(고정 — 메뉴의 십자·A·B처럼, KB 조작 노트 "어깨 = 탭 넘기기"),
    /// 키보드 = 스킬 버튼 둘(배치 — Q·E). 0164는 패드도 스킬 버튼(LT·RT)이었다 — 사장 "LB, RB가 맞아"(2026-11-14).
    pub tab_prev: bool,
    pub tab_next: bool,
    /// 큰 창 탭 안의 서브 탭 넘기기(0288 — 사장 2026-11-29 "컨트롤러에서 서브탭 이동은 rt Lt 로"): 패드 = 트리거 LT·RT(고정 — 어깨가
    /// 위 탭, 트리거가 그 안의 줄), 키보드 = 땅 돌리기 둘(배치 — Z·C, 메뉴에서 다른 일이 없다). 기록의 묶음 · 스킬 트리 줄 · 가방의 칸.
    pub sub_prev: bool,
    pub sub_next: bool,
    /// 큰 기술 버튼(터치만 — 게이지가 차면 뜬다). 패드·키보드는 스킬 둘을 함께.
    pub ult: bool,
    /// 장비 창 바로 열기(0070 6 A, 2026-11-06): 패드 Select · 키보드 Tab(배치표에 올리지 않았을 때).
    pub equip: bool,
    pub lab_toggle: bool,
    /// 개발 시나리오 번호(1부터). 0 = 다음 시나리오(터치 SC).
    pub scenario: Option<u8>,
    /// 메뉴(0019): 위·아래·왼·오른(눌림, 스틱은 한 번 넘을 때만), 확인·뒤로, 멈춤, 터치 탭 자리.
    pub menu_up: bool,
    pub menu_down: bool,
    pub menu_left: bool,
    pub menu_right: bool,
    pub confirm: bool,
    pub back: bool,
    pub pause: bool,
    pub tap: Option<Vec2>,
    /// 메뉴 굴리기: 손가락 끌기(논리 px, 위로 끌면 +)·마우스 휠(칸, 아래로 +). 틱마다 소비(`ui::ListView::scroll`).
    pub drag: f32,
    /// 같은 끌기의 가로 거리(논리 px, 왼쪽으로 끌면 +) — 큰 창의 탭 줄(0233).
    pub drag_x: f32,
    pub wheel: i32,
    /// 굴리기가 일어난 자리(논리 px): 휠이면 마우스 자리, 끌기면 손가락이 처음 닿은 자리 — 한 화면에 굴릴 것이 둘일 때 가른다(0068).
    pub point: Option<Vec2>,
    /// 개발: 측정·안내 줄 켜고 끄기(F3).
    pub dev_overlay: bool,
    /// 개발: 글자 넘침 검사 켜고 끄기(F4, `ui::check`).
    pub ui_check: bool,
    /// 개발: 한 프레임 = 한 틱 시계 켜고 끄기(F6, 0141) — 짧은 이펙트·동작을 틱마다 본다(느린 기기·헤드리스에서는 느린 화면이 된다).
    pub step_clock: bool,
    /// 키 다시 붙이기(0024): 이번에 처음 눌린, 배치표에 올릴 수 있는 키(`KEYS`의 자리)·패드 버튼(Start·Select 빼고).
    pub pressed_key: Option<u8>,
    pub pressed_pad: Option<Pad>,
}

/// 화면에 키 그림을 쓸 행동(글에 키 이름을 박지 않는다 — 지금 장치·지금 배치에서, nail 0036·0024).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    Interact,
    Choose,
    Confirm,
    /// 장비 칸 빨리 바꾸기 = 공격 버튼 하나(0164 — 다음 후보로 돈다. 스킬 버튼 둘은 큰 창의 탭을 넘긴다).
    /// 그 버튼이 메뉴에서 이미 다른 일을 하면 빈 글(`swap_free`).
    Swap,
    /// 큰 창의 탭 넘기기(0164 → 0175): 패드 LB·RB, 키보드 스킬 버튼 둘(Q·E).
    Tabs,
    /// 탭 안의 서브 탭 넘기기(0288): 패드 LT·RT, 키보드 땅 돌리기 둘(Z·C).
    SubTabs,
    /// 격자 화면(기술, 0161)의 네 쪽 걷기 — 메뉴의 위·아래·왼·오른.
    Walk,
    /// 뒤로·닫기(고정 — 배치표에 없다).
    Back,
    /// 멈춤(고정 — Esc · Start). 깨어나는 첫 장면(0171)에서는 건너뛰기.
    Pause,
    /// 특수 버튼(지금 배치 — 랩 창의 "쥐고 ◀▶ = 열 걸음", 0235). 랩은 개발판에만 있다.
    #[cfg_attr(not(feature = "dev"), allow(dead_code))]
    Special,
}

impl Actions {
    /// 이번 틱의 그 동작 누름을 거둔다(큰 기술 조합을 이룬 버튼의 제 동작, 0255). 쥐고 있음은 그대로.
    pub fn drop_press(&mut self, b: Bind) {
        match b {
            Bind::Attack => self.attack = false,
            Bind::Dodge => self.dodge = false,
            Bind::Parry => self.parry = false,
            Bind::Lock => self.lock = false,
            Bind::TurnLeft => self.turn_left = false,
            Bind::TurnRight => self.turn_right = false,
            Bind::Jump => self.jump = false,
            Bind::Flask => self.flask = false,
            Bind::Cast => self.cast = false,
            Bind::Skill1 => self.skill1 = false,
            Bind::Skill2 => self.skill2 = false,
            Bind::Swap => self.swap = false,
        }
    }

    /// 패드의 큰 기술 조합이 이룬 버튼에 붙은 동작(`BINDS`의 자리 — `collect::Frame::chord`)의 눌림을 거둔다.
    fn drop_chord(&mut self, chord: &[bool; NB]) {
        for x in BINDS {
            if chord[x as usize] {
                self.drop_press(x);
            }
        }
    }
}

/// 지금 장치의 키 그림(ASCII — 글꼴 상관없이). 터치는 화면 버튼이 곧 안내라 빈 글.
pub fn prompt(act: Act) -> String {
    prompt_on(device(), &bindings(), act)
}

/// `prompt`의 몸(장치 · 배치를 받는다 — 시험).
fn prompt_on(dev: Device, b: &Bindings, act: Act) -> String {
    let name = |x: Bind| match dev {
        Device::Pad => b.pad(x).name().to_string(),
        _ => key_name(b.keys[x as usize]).to_string(),
    };
    match (dev, act) {
        (Device::Touch, _) => String::new(),
        // 상호작용은 점프 버튼이 같이 한다(0048).
        (_, Act::Interact) => name(Bind::Jump),
        (Device::Pad, Act::Choose) => "D-PAD".into(),
        (Device::Pad, Act::Confirm) => "A".into(),
        (_, Act::Swap) => swap_bind().map_or(String::new(), name),
        (_, Act::Special) => name(Bind::Cast),
        (Device::Pad, Act::Tabs) => format!("{}/{}", Pad::L1.name(), Pad::R1.name()),
        (_, Act::Tabs) => format!("{}/{}", name(Bind::Skill1), name(Bind::Skill2)),
        (Device::Pad, Act::SubTabs) => format!("{}/{}", Pad::L2.name(), Pad::R2.name()),
        (_, Act::SubTabs) => format!("{}/{}", name(Bind::TurnLeft), name(Bind::TurnRight)),
        (Device::Pad, Act::Walk) => "D-PAD".into(),
        (Device::Pad, Act::Back) => "B".into(),
        (Device::Pad, Act::Pause) => "START".into(),
        (_, Act::Choose) => "W/S".into(),
        (_, Act::Confirm) => "ENTER".into(),
        (_, Act::Walk) => "WASD".into(),
        (_, Act::Back) | (_, Act::Pause) => "ESC".into(),
    }
}

/// 싸움의 동작 하나의 지금 버튼 이름(튜토리얼의 힌트, 0167 — 지금 장치·지금 배치). 터치는 화면 버튼이 곧 안내라 빈 글.
pub fn bind_prompt(x: Bind) -> String {
    let b = bindings();
    match device() {
        Device::Touch => String::new(),
        Device::Pad => b.pad(x).name().to_string(),
        _ => key_name(b.keys[x as usize]).to_string(),
    }
}

/// 락온 대상 바꾸기의 지금 손(0338 — 배치표 밖, 고정): 패드 = 오른쪽 스틱, 키보드 + 마우스 = 휠, 마우스 버튼을 하나도 안 쓰는
/// 배치(키보드만)는 화살표 ←·→. 터치는 화면 버튼이 곧 안내라 빈 글.
pub fn switch_prompt() -> String {
    switch_prompt_on(device(), &bindings())
}

fn switch_prompt_on(dev: Device, b: &Bindings) -> String {
    match dev {
        Device::Touch => String::new(),
        Device::Pad => "R-STICK".into(),
        Device::Keys if b.keys.iter().any(|k| *k as usize >= KEYS.len()) => "WHEEL".into(),
        Device::Keys => "◀/▶".into(),
    }
}

/// 시점 당기기의 이름(0398 — 배치표 밖: 십자 ↑ · 휠 · 화살표 ↑). 터치는 화면의 눈 버튼이 스스로 말하니 빈 글.
pub fn view_prompt() -> String {
    view_prompt_on(device(), &bindings())
}

fn view_prompt_on(dev: Device, b: &Bindings) -> String {
    match dev {
        Device::Touch => String::new(),
        Device::Pad => "D-PAD ▲".into(),
        Device::Keys if b.keys.iter().any(|k| *k as usize >= KEYS.len()) => "WHEEL".into(),
        Device::Keys => "▲".into(),
    }
}

/// 큰 기술의 지금 버튼(0255): 따로 붙인 것이 있으면 그것("L3", "LB+RB"), 없으면 스킬 두 버튼 함께("LT+RT"). 터치는 빈 글.
pub fn ult_prompt() -> String {
    let b = bindings();
    let names: Vec<String> = match device() {
        Device::Touch => return String::new(),
        Device::Pad => b
            .ult
            .pads
            .iter()
            .flatten()
            .map(|p| p.name().to_string())
            .collect(),
        Device::Keys => b
            .ult
            .keys
            .iter()
            .flatten()
            .map(|k| key_name(*k).to_string())
            .collect(),
    };
    if names.is_empty() {
        let (x, y) = (bind_prompt(Bind::Skill1), bind_prompt(Bind::Skill2));
        return format!("{x}+{y}");
    }
    names.join("+")
}

/// 장비 칸 빨리 바꾸기(0164)의 버튼: 원거리 공격 → 근접 공격 차례로, 메뉴에서 다른 일을 하지 않는 첫 버튼(0255 — 패드의
/// 원거리 공격이 RB(탭 넘기기)로 가서 패드는 근접 공격 X가 바꾼다). 키보드의 J·Space는 확인, 왼쪽 클릭은 누르기, 패드의
/// A·B·Start·Select·십자 ←→·LB·RB는 메뉴의 일이다. 없으면 확인 → 후보 목록으로 바꾼다(안내 줄에도 뜨지 않는다). 터치는 메뉴에 공격 버튼이 없다.
pub fn swap_bind() -> Option<Bind> {
    swap_bind_for(device(), &bindings())
}

fn swap_bind_for(device: Device, b: &Bindings) -> Option<Bind> {
    let free = |x: Bind| match device {
        Device::Touch => false,
        Device::Pad => !matches!(
            b.pad(x),
            Pad::South
                | Pad::East
                | Pad::Start
                | Pad::Select
                | Pad::DLeft
                | Pad::DRight
                | Pad::L1
                | Pad::R1
        ),
        Device::Keys => match b.key(x) {
            Slot::Key(k) => !matches!(k, KeyCode::J | KeyCode::Space),
            // 왼쪽 클릭은 메뉴의 누르기 — 오른쪽·가운데는 메뉴에서 쓰지 않는다.
            Slot::Mouse(m) => m != MouseButton::Left,
        },
    };
    [Bind::Cast, Bind::Attack].into_iter().find(|x| free(*x))
}

/// 다시 붙일 수 있는 게임 동작(0024). 이동·확인·뒤로·멈춤은 고정 — 배치를 망쳐도 메뉴로 돌아올 길이 남게
/// (KB concepts/controller-layout-and-remapping.md). 값 = 배치표의 자리(저장 칸 순서) — 바꾸지 않는다.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Bind {
    Attack = 0,
    Dodge = 1,
    Parry = 2,
    Lock = 3,
    TurnLeft = 4,
    TurnRight = 5,
    /// 0027 — 저장 칸은 뒤에 붙는다(`Bindings::encode`).
    Jump = 6,
    /// 등잔 마시기(0031, RB·R).
    Flask = 7,
    /// 마법(0048, RB·U) — 0032의 상호작용 칸을 물려받았다(상호작용은 점프 버튼이 같이 한다). 저장 칸 뜻이 바뀌어 prefs MAGIC을 올렸다.
    Cast = 8,
    /// 스킬 둘(0151, LT·RT / Q·E) — 예전 땅 돌리기의 자리. 돌리기는 십자 ←·→ / Z·C로 갔다. 칸 뜻이 바뀌어 prefs MAGIC을 올렸다.
    Skill1 = 9,
    Skill2 = 10,
    /// 주/부무기 바꾸기(0261 — 사장 "무기 교체 버튼도 맵핑, 컨트롤러는 L3, 조합 할 필요 없는 듯"): 패드 L3 · 키보드 X.
    /// 0223의 "패링 + 공격 = 바꾸기" 조합을 걷고 이 버튼 하나로 바꾼다. 저장 칸은 prefs 40..42.
    Swap = 11,
}

/// 다시 붙일 수 있는 동작 수.
pub const NB: usize = 12;

pub const BINDS: [Bind; NB] = [
    Bind::Attack,
    Bind::Dodge,
    Bind::Parry,
    Bind::Lock,
    Bind::TurnLeft,
    Bind::TurnRight,
    Bind::Jump,
    Bind::Flask,
    Bind::Cast,
    Bind::Skill1,
    Bind::Skill2,
    Bind::Swap,
];

/// 배치표에 올릴 수 있는 키(저장 번호 = 이 표의 자리 — 뒤에만 붙인다). 이동(WASD·화살표)·Enter·Esc·Backspace·P(멈춤)·
/// F1·F3·F4(개발)·숫자(개발 시나리오)는 고정이라 없다.
pub const KEYS: [(KeyCode, &str); 30] = [
    (KeyCode::J, "J"),
    (KeyCode::K, "K"),
    (KeyCode::L, "L"),
    (KeyCode::I, "I"),
    (KeyCode::U, "U"),
    (KeyCode::O, "O"),
    (KeyCode::H, "H"),
    (KeyCode::N, "N"),
    (KeyCode::M, "M"),
    (KeyCode::Q, "Q"),
    (KeyCode::E, "E"),
    (KeyCode::R, "R"),
    (KeyCode::F, "F"),
    (KeyCode::G, "G"),
    (KeyCode::T, "T"),
    (KeyCode::Y, "Y"),
    (KeyCode::Z, "Z"),
    (KeyCode::X, "X"),
    (KeyCode::C, "C"),
    (KeyCode::V, "V"),
    (KeyCode::B, "B"),
    (KeyCode::Space, "SPACE"),
    (KeyCode::LeftShift, "SHIFT"),
    (KeyCode::RightShift, "R-SHIFT"),
    (KeyCode::Tab, "TAB"),
    (KeyCode::LeftControl, "CTRL"),
    (KeyCode::LeftAlt, "ALT"),
    (KeyCode::Semicolon, ";"),
    (KeyCode::Comma, ","),
    (KeyCode::Period, "."),
];

/// 배치표에 올릴 수 있는 마우스 버튼(0058). 저장 번호는 `KEYS` 뒤에 이어진다(`KEYS.len()` + 이 표의 자리 — 뒤에만 붙인다).
/// 옆 버튼(M4·M5)은 miniquad `MouseButton`에 없다.
pub const MICE: [(MouseButton, &str); 3] = [
    (MouseButton::Left, "LMB"),
    (MouseButton::Right, "RMB"),
    (MouseButton::Middle, "MMB"),
];

/// 키 칸에 올릴 수 있는 것의 수(키 + 마우스 버튼).
pub const NSLOTS: usize = KEYS.len() + MICE.len();

/// 키 칸의 한 자리: 키 또는 마우스 버튼.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Slot {
    Key(KeyCode),
    Mouse(MouseButton),
}

impl Slot {
    pub fn of(i: u8) -> Slot {
        let i = (i as usize).min(NSLOTS - 1);
        match KEYS.get(i) {
            Some(k) => Slot::Key(k.0),
            None => Slot::Mouse(MICE[i - KEYS.len()].0),
        }
    }

    fn down(self) -> bool {
        match self {
            Slot::Key(k) => is_key_down(k),
            Slot::Mouse(m) => is_mouse_button_down(m),
        }
    }

    fn pressed(self) -> bool {
        match self {
            Slot::Key(k) => is_key_pressed(k),
            Slot::Mouse(m) => is_mouse_button_pressed(m),
        }
    }
}

pub(crate) fn key_index(k: KeyCode) -> u8 {
    KEYS.iter().position(|(c, _)| *c == k).unwrap_or(0) as u8
}

fn mouse_index(m: MouseButton) -> u8 {
    (KEYS.len() + MICE.iter().position(|(c, _)| *c == m).unwrap_or(0)) as u8
}

pub fn key_name(i: u8) -> &'static str {
    let i = i as usize;
    KEYS.get(i)
        .map(|k| k.1)
        .or_else(|| MICE.get(i.wrapping_sub(KEYS.len())).map(|m| m.1))
        .unwrap_or("?")
}

/// 큰 기술(필살기)의 따로 붙인 버튼(0255): 버튼 하나 또는 두 버튼 조합(첫째를 쥔 채 둘째를 누른다 — 같은 틱이어도 된다).
/// 비어 있으면 붙인 것이 없다 — 스킬 두 버튼 "함께"(0151)는 늘 큰 기술이다(이것은 그 위에 더하는 길).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct UltBind {
    /// 키 칸(키·마우스 버튼의 저장 번호) 하나 또는 둘.
    pub keys: [Option<u8>; 2],
    pub pads: [Option<Pad>; 2],
}

/// 조합이 이번 틱에 이뤄졌나: 버튼 하나면 눌렸을 때, 둘이면 한쪽이 눌리고 다른 쪽이 쥐어져 있을 때. 이룬 버튼(이번에 눌린 쪽들)을 돌려준다 —
/// 그 버튼의 제 동작은 이번 틱에 거둔다(`Actions::drop_bound`).
pub fn chord_fired<T: Copy>(
    c: [Option<T>; 2],
    pressed: impl Fn(T) -> bool,
    down: impl Fn(T) -> bool,
) -> Option<[Option<T>; 2]> {
    match c {
        [Some(x), None] | [None, Some(x)] => pressed(x).then_some([Some(x), None]),
        [Some(x), Some(y)] => {
            let (px, py) = (pressed(x), pressed(y));
            ((px && (py || down(y))) || (py && down(x)))
                .then_some([px.then_some(x), py.then_some(y)])
        }
        [None, None] => None,
    }
}

/// 동작 → (키 하나, 패드 버튼 하나). 겹치면 맞바꾼다(빈 동작이 생기지 않게). 큰 기술은 따로 `ult`(0255 — 조합을 받고 겹쳐도 된다).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Bindings {
    pub keys: [u8; NB],
    pub pads: [Pad; NB],
    pub ult: UltBind,
}

impl Bindings {
    /// 기본 = 키보드+마우스(0058, 새로 설치한 판): 왼쪽 클릭 공격·오른쪽 클릭 마법(커서 쪽)·휠 클릭 락온·L-Shift 패링,
    /// 왼손은 그대로(Space 회피·F 점프·R 등잔·Q/E 스킬·Z/C 땅 돌리기 — 0151). 패드 칸은 `keyboard_only`와 같다.
    pub fn default_layout() -> Bindings {
        Bindings {
            keys: [
                mouse_index(MouseButton::Left),
                key_index(KeyCode::Space),
                key_index(KeyCode::LeftShift),
                mouse_index(MouseButton::Middle),
                key_index(KeyCode::Z),
                key_index(KeyCode::C),
                key_index(KeyCode::F),
                key_index(KeyCode::R),
                mouse_index(MouseButton::Right),
                key_index(KeyCode::Q),
                key_index(KeyCode::E),
                key_index(KeyCode::X),
            ],
            ..Bindings::keyboard_only()
        }
    }

    /// 키보드만(0024): 소울라이크식 — 회피 B·Space, 패링 LB, 스킬 LT·RT(0151 — 땅 돌리기는 십자 ←·→), 락온 R3, 점프 A·F(0027, 엘든 링).
    /// 근접 공격 X·J, 원거리 공격(마법·사격) RB·U(0255).
    /// 오른손은 J·K·L·U(패드의 오른쪽 넷처럼). 조작 설정의 "키보드만 배치로".
    pub fn keyboard_only() -> Bindings {
        Bindings {
            keys: [
                key_index(KeyCode::J),
                key_index(KeyCode::Space),
                key_index(KeyCode::K),
                key_index(KeyCode::L),
                key_index(KeyCode::Z),
                key_index(KeyCode::C),
                key_index(KeyCode::F),
                key_index(KeyCode::R),
                key_index(KeyCode::U),
                key_index(KeyCode::Q),
                key_index(KeyCode::E),
                key_index(KeyCode::X),
            ],
            // 0255: 근접 공격 = X, 원거리 공격(마법·사격) = RB — 무기와 상관없이(0223의 "평타 = RB"를 되돌림).
            pads: [
                Pad::West,
                Pad::East,
                Pad::L1,
                Pad::R3,
                Pad::DLeft,
                Pad::DRight,
                Pad::South,
                Pad::North,
                Pad::R1,
                Pad::L2,
                Pad::R2,
                Pad::L3,
            ],
            ult: UltBind::default(),
        }
    }

    /// 키 칸(키 또는 마우스 버튼, 0058).
    pub fn key(&self, b: Bind) -> Slot {
        Slot::of(self.keys[b as usize])
    }

    /// 키 칸 쓰는 것이 마우스 버튼인가(시험).
    #[cfg(test)]
    pub fn uses_mouse(&self) -> bool {
        self.keys.iter().any(|k| *k as usize >= KEYS.len())
    }

    pub fn pad(&self, b: Bind) -> Pad {
        self.pads[b as usize]
    }

    /// `b`에 키 `k`를 붙인다. 다른 동작이 쓰던 키면 그 동작은 `b`가 쓰던 키를 받는다.
    pub fn set_key(&mut self, b: Bind, k: u8) {
        let old = self.keys[b as usize];
        if let Some(other) = self.keys.iter().position(|x| *x == k) {
            self.keys[other] = old;
        }
        self.keys[b as usize] = k;
    }

    pub fn set_pad(&mut self, b: Bind, p: Pad) {
        let old = self.pads[b as usize];
        if let Some(other) = self.pads.iter().position(|x| *x == p) {
            self.pads[other] = old;
        }
        self.pads[b as usize] = p;
    }

    /// 큰 기술 칸(0255)을 저장 칸 넷으로: 키 둘·패드 둘(+1, 0 = 없음).
    pub fn encode_ult(&self) -> [u32; 4] {
        let pad_cell = |p: Option<Pad>| {
            p.and_then(|p| PADS.iter().position(|x| *x == p))
                .map_or(0, |i| i as u32 + 1)
        };
        let key_cell = |k: Option<u8>| k.map_or(0, |k| k as u32 + 1);
        [
            key_cell(self.ult.keys[0]),
            key_cell(self.ult.keys[1]),
            pad_cell(self.ult.pads[0]),
            pad_cell(self.ult.pads[1]),
        ]
    }

    /// 큰 기술 칸 넷을 읽는다(범위 밖은 없음).
    pub fn decode_ult(v: &[u32]) -> UltBind {
        let key = |c: Option<&u32>| match c {
            Some(&c) if c != 0 && c as usize <= NSLOTS => Some((c - 1) as u8),
            _ => None,
        };
        let pad = |c: Option<&u32>| match c {
            Some(&c) if c != 0 && c as usize <= PADS.len() => Some(PADS[(c - 1) as usize]),
            _ => None,
        };
        let mut u = UltBind {
            keys: [key(v.first()), key(v.get(1))],
            pads: [pad(v.get(2)), pad(v.get(3))],
        };
        if u.keys[0] == u.keys[1] {
            u.keys[1] = None;
        }
        if u.pads[0] == u.pads[1] {
            u.pads[1] = None;
        }
        u
    }

    /// 저장 칸: 처음 여섯 동작의 키 여섯 + 패드 여섯(0024의 칸 그대로), 그 뒤에 붙인 동작마다 (키, 패드)(0027 점프).
    /// 0 = 없음이라 1을 더한다.
    pub fn encode(&self) -> [u32; 2 * NB] {
        let mut v = [0u32; 2 * NB];
        let pad_cell = |p: Pad| PADS.iter().position(|x| *x == p).unwrap_or(0) as u32 + 1;
        for i in 0..6 {
            v[i] = self.keys[i] as u32 + 1;
            v[6 + i] = pad_cell(self.pads[i]);
        }
        for i in 6..NB {
            v[12 + 2 * (i - 6)] = self.keys[i] as u32 + 1;
            v[13 + 2 * (i - 6)] = pad_cell(self.pads[i]);
        }
        v
    }

    /// 칸이 비었거나(0) 범위 밖이거나 겹치면 기본값. 뒤에 붙인 동작(점프 0027·등잔 0031)의 칸만 비었으면(옛 저장) 그 동작만
    /// 기본값 — 그 기본 키·버튼을 사용자가 이미 다른 동작에 붙였으면 비어 있는 첫 키·버튼을 준다(배치가 통째로 날아가지 않게).
    pub fn decode(v: &[u32]) -> Bindings {
        let d = Bindings::default_layout();
        if v.len() < 12 {
            return d;
        }
        let read = |k: u32, p: u32| -> Option<(u8, Pad)> {
            (k != 0 && k as usize <= NSLOTS && p != 0 && p as usize <= PADS.len())
                .then(|| ((k - 1) as u8, PADS[(p - 1) as usize]))
        };
        let mut b = d;
        for i in 0..6 {
            let Some((k, p)) = read(v[i], v[6 + i]) else {
                return d;
            };
            b.keys[i] = k;
            b.pads[i] = p;
        }
        let mut fresh = Vec::new();
        for i in 6..NB {
            let (ck, cp) = (12 + 2 * (i - 6), 13 + 2 * (i - 6));
            match v.get(ck).zip(v.get(cp)).and_then(|(k, p)| read(*k, *p)) {
                Some((k, p)) => {
                    b.keys[i] = k;
                    b.pads[i] = p;
                }
                None => fresh.push(i),
            }
        }
        for &i in &fresh {
            let others = |j: usize| j != i && !(fresh.contains(&j) && j > i);
            if (0..NB).any(|j| others(j) && b.keys[j] == b.keys[i]) {
                if let Some(k) = (0..NSLOTS as u8).find(|k| !b.keys.contains(k)) {
                    b.keys[i] = k;
                }
            }
            if (0..NB).any(|j| others(j) && b.pads[j] == b.pads[i]) {
                if let Some(p) = PADS
                    .iter()
                    .copied()
                    .find(|p| p.bindable() && !b.pads.contains(p))
                {
                    b.pads[i] = p;
                }
            }
        }
        let dup = |xs: &[u8]| (0..xs.len()).any(|i| xs[i + 1..].contains(&xs[i]));
        let pads: Vec<u8> = b.pads.iter().map(|p| *p as u8).collect();
        if dup(&b.keys) || dup(&pads) {
            return d;
        }
        b
    }
}

/// 마우스 조준 설정(0058): 켬/끔, 커서가 쉰 뒤 자동 조준으로 돌아가기까지(`REST_SECS`의 자리), 조준 표시 크기(0 작게·1 보통·2 크게).
/// 쿼터뷰에서 마우스는 패드의 오른쪽 스틱과 같은 일을 한다 — 커서는 OS 커서 그대로라 감도 칸은 없다(빠르기는 OS·DPI).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MouseAim {
    pub on: bool,
    pub rest: u8,
    pub size: u8,
}

/// 커서 쉼 시간 고르기(초). 기본은 자리 1(1초).
pub const REST_SECS: [f32; 4] = [0.5, 1.0, 2.0, 4.0];
/// 조준 표시 크기 단계 수.
pub const RETICLE_SIZES: u8 = 3;

impl Default for MouseAim {
    fn default() -> Self {
        MouseAim {
            on: true,
            rest: 1,
            size: 1,
        }
    }
}

impl MouseAim {
    pub fn rest_secs(&self) -> f32 {
        REST_SECS[(self.rest as usize).min(REST_SECS.len() - 1)]
    }
}

static MOUSE_AIM: Mutex<Option<MouseAim>> = Mutex::new(None);

pub fn mouse_aim() -> MouseAim {
    MOUSE_AIM.lock().ok().and_then(|g| *g).unwrap_or_default()
}

pub fn set_mouse_aim(m: MouseAim) {
    if let Ok(mut g) = MOUSE_AIM.lock() {
        *g = Some(m);
    }
}

/// 마우스가 있을 법한 기기인가(설정의 마우스 줄을 보일지): Android·손가락이 주 포인터인 브라우저는 아니다.
pub fn has_mouse() -> bool {
    !cfg!(pad_keys) && initial_device() != Device::Touch
}

/// 터치 뒤 이만큼(초)은 마우스 이벤트를 터치가 흉내 낸 것으로 본다(모바일 브라우저의 호환 마우스 이벤트) — 장치·탭으로 세지 않는다.
const MOUSE_AFTER_TOUCH: f32 = 1.0;
/// 이만큼(논리 px) 움직여야 "마우스를 만졌다"로 센다(떨림·흔들림은 빼고).
const MOUSE_MOVE_PX: f32 = 2.0;
/// 잡은 포인터를 이만큼(px) 넘게 돌리면 "마우스로 시점을 잡고 있다"(0298) — 한 프레임의 몫은 `MOUSE_LOOK_STEP`까지만 센다
/// (잡는 순간의 한 번 튐은 세지 않는다 — 여러 프레임 움직여야 넘는다).
const MOUSE_LOOK_PX: f32 = 24.0;
const MOUSE_LOOK_STEP: f32 = 6.0;
/// 메뉴에서 마우스를 쥐고 이만큼(px) 넘게 움직이면 끌기(0235) — 그 밑은 누르기(탭).
const MOUSE_DRAG_PX: f32 = 6.0;

/// 커서를 조준에 쓸까(0058, 순수 — 시험): 마우스 조준이 켜져 있고, 지금 장치가 키보드(+마우스)이고, 마우스를 만진 지 쉼 시간 안.
/// 키보드만으로 하는 사람의 쉬는 마우스는 조준을 빼앗지 않는다 — 패드에서 오른쪽 스틱을 놓은 것과 같다.
pub fn cursor_live(on: bool, device: Device, since_mouse: f32, rest: f32) -> bool {
    on && device == Device::Keys && since_mouse < rest
}

static BINDINGS: Mutex<Option<Bindings>> = Mutex::new(None);

/// 자유 숄더뷰인가(0181 — 앱이 틱마다 적는다): 마우스면 커서를 잡아 움직임을 시점으로, 키보드 ←·→도 시점(`aim.x`)으로 읽는다.
static FREE_LOOK: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn set_free_look(on: bool) {
    FREE_LOOK.store(on, Ordering::Relaxed);
}

pub fn free_look() -> bool {
    FREE_LOOK.load(Ordering::Relaxed)
}

/// 지금 배치(설정에서 바꾼다).
pub fn bindings() -> Bindings {
    BINDINGS
        .lock()
        .ok()
        .and_then(|g| *g)
        .unwrap_or_else(Bindings::default_layout)
}

pub fn set_bindings(b: Bindings) {
    if let Ok(mut g) = BINDINGS.lock() {
        *g = Some(b);
    }
}

/// 메뉴용 스틱: 한 번 넘을 때만 눌림(히스테리시스 — 쥐고 있으면 반복하지 않는다).
const MENU_STICK_ON: f32 = 0.6;
const MENU_STICK_OFF: f32 = 0.3;

/// 패드 스틱(`gamepads`) → `Actions` 축(x 오른쪽, y 위). 그 크레이트는 이미 "위 = +"로 준다(웹 플러그인이 축 1·3을 뒤집는다,
/// 문서: "negative values representing down") — 그래서 그대로. 첫 게임은 화면 아래가 +인 축을 써서 `-ly`였고, 그 줄을 가져와
/// 여기서는 위아래가 뒤집혔다(Android 핸드헬드에서 왼쪽 스틱이 엉뚱한 쪽, D패드는 멀쩡 — 사장 2026-11-03, 0014).
#[cfg_attr(pad_keys, allow(dead_code))]
pub fn stick((x, y): (f32, f32)) -> Vec2 {
    vec2(x, y)
}

/// 패드 버튼(위치 이름 — A·B 글자는 기기마다 다르다). 데스크톱·웹은 `gamepads` 크레이트, Android·iOS는 패치한 miniquad의 키.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pad {
    South,
    East,
    West,
    North,
    L1,
    R1,
    L2,
    R2,
    L3,
    R3,
    Start,
    Select,
    /// 십자 키 왼쪽·오른쪽(0151 — 땅 돌리기의 기본 자리). 표 끝에 붙였다(저장 번호 = `PADS`의 자리).
    DLeft,
    DRight,
}

pub const PADS: [Pad; 14] = [
    Pad::South,
    Pad::East,
    Pad::West,
    Pad::North,
    Pad::L1,
    Pad::R1,
    Pad::L2,
    Pad::R2,
    Pad::L3,
    Pad::R3,
    Pad::Start,
    Pad::Select,
    Pad::DLeft,
    Pad::DRight,
];

impl Pad {
    /// 화면 글(Xbox 글자 — 위치 기준이라 닌텐도 패드는 A/B가 반대로 보인다, KB 함정).
    pub fn name(self) -> &'static str {
        match self {
            Pad::South => "A",
            Pad::East => "B",
            Pad::West => "X",
            Pad::North => "Y",
            Pad::L1 => "LB",
            Pad::R1 => "RB",
            Pad::L2 => "LT",
            Pad::R2 => "RT",
            Pad::L3 => "LS",
            Pad::R3 => "RS",
            Pad::Start => "START",
            Pad::Select => "SELECT",
            // 십자 키는 글자 대신 세모(`i18n::UI_GLYPHS`에 있다).
            Pad::DLeft => "◀",
            Pad::DRight => "▶",
        }
    }

    /// 배치표에 올릴 수 있나(Start·Select는 멈춤·개발 랩으로 고정).
    pub fn bindable(self) -> bool {
        !matches!(self, Pad::Start | Pad::Select)
    }

    #[cfg(not(pad_keys))]
    fn button(self) -> Button {
        match self {
            Pad::South => Button::ActionDown,
            Pad::East => Button::ActionRight,
            Pad::West => Button::ActionLeft,
            Pad::North => Button::ActionUp,
            Pad::L1 => Button::FrontLeftUpper,
            Pad::R1 => Button::FrontRightUpper,
            Pad::L2 => Button::FrontLeftLower,
            Pad::R2 => Button::FrontRightLower,
            Pad::L3 => Button::LeftStick,
            Pad::R3 => Button::RightStick,
            Pad::Start => Button::RightCenterCluster,
            Pad::Select => Button::LeftCenterCluster,
            Pad::DLeft => Button::DPadLeft,
            Pad::DRight => Button::DPadRight,
        }
    }
}

/// Android·iOS: 패치한 miniquad가 패드 버튼(Android KEYCODE_BUTTON_*, iOS GCExtendedGamepad)을 쓰지 않는 F13~F24로 넘긴다(PATCHED.md).
/// 시험이 패치 표와 맞는지 보려고 시험 빌드에서도 컴파일한다.
#[cfg(any(pad_keys, test))]
impl Pad {
    fn key(self) -> KeyCode {
        match self {
            Pad::South => KeyCode::F13,
            Pad::East => KeyCode::F14,
            Pad::West => KeyCode::F15,
            Pad::North => KeyCode::F16,
            Pad::L1 => KeyCode::F17,
            Pad::R1 => KeyCode::F18,
            Pad::L2 => KeyCode::F19,
            Pad::R2 => KeyCode::F20,
            Pad::L3 => KeyCode::F21,
            Pad::R3 => KeyCode::F22,
            Pad::Start => KeyCode::F23,
            Pad::Select => KeyCode::F24,
            // 십자 키는 Android에서 화살표 키코드(또는 HAT 축 — `Input::hat`)로 온다.
            Pad::DLeft => KeyCode::Left,
            Pad::DRight => KeyCode::Right,
        }
    }
}

/// Android·iOS 패드 축(패치한 miniquad의 `joystick_axes`: [왼쪽 X, 왼쪽 Y, 오른쪽 X(Z), 오른쪽 Y(RZ), HAT X, HAT Y], **아래가 +y**)
/// → (이동, 조준, 십자 키), 우리 축(위가 +y). 십자 키(HAT)는 걷지 않는다(0151) — 메뉴 고르기와 땅 돌리기(좌·우)만.
#[cfg_attr(not(any(pad_keys, test)), allow(dead_code))]
fn android_axes(ax: [f32; 6]) -> (Vec2, Vec2, Vec2) {
    let dead = |v: Vec2| {
        if v.length() > tuning::STICK_DEADZONE {
            v
        } else {
            Vec2::ZERO
        }
    };
    (
        dead(vec2(ax[0], -ax[1])),
        dead(vec2(ax[2], -ax[3])),
        vec2(ax[4].round(), -ax[5].round()),
    )
}

/// 메뉴 스틱: 한 번 넘을 때만 눌림(히스테리시스 — 쥐고 있으면 반복하지 않는다). `held`는 지금 기울어 있는 쪽.
fn menu_from_stick(held: &mut Vec2, st: Vec2, a: &mut Actions) {
    let was = *held;
    let mut now = was;
    for (v, cur) in [(st.x, &mut now.x), (st.y, &mut now.y)] {
        if v.abs() > MENU_STICK_ON {
            *cur = v.signum();
        } else if v.abs() < MENU_STICK_OFF {
            *cur = 0.0;
        }
    }
    a.menu_up |= now.y > 0.0 && was.y <= 0.0;
    a.menu_down |= now.y < 0.0 && was.y >= 0.0;
    a.menu_left |= now.x < 0.0 && was.x >= 0.0;
    a.menu_right |= now.x > 0.0 && was.x <= 0.0;
    *held = now;
}

pub struct Input {
    latch: Actions,
    /// 메뉴 스틱이 기울어 있는 쪽(히스테리시스).
    menu_stick: Vec2,
    /// 십자 키(HAT 축)가 지난 프레임에 기울어 있던 쪽(Android·iOS — 좌·우의 눌림을 가장자리로 읽는다, 0151).
    #[cfg_attr(not(pad_keys), allow(dead_code))]
    hat: Vec2,
    /// 마우스(0058): 지금 자리, 마지막으로 "만졌다"고 센 자리(천천히 끌어도 쌓여서 넘게), 만진 뒤 지난 초, 마지막 터치 뒤 지난 초.
    mouse_pos: Vec2,
    mouse_anchor: Option<Vec2>,
    since_mouse: f32,
    /// 메뉴에서 마우스 왼쪽을 누른 자리와, 그 뒤 `MOUSE_DRAG_PX`를 넘게 끌었나(0235 — 끈 뒤 뗀 것은 탭이 아니다).
    mouse_down_at: Option<Vec2>,
    mouse_dragged: bool,
    since_touch: f32,
    touch: Touch,
    #[cfg(not(pad_keys))]
    pads: Gamepads,
    /// 이동 반복 억제용: 십자키는 틱마다 반복이 아니라 눌림만 받는다(랩 커서).
    _pad_seen: bool,
    /// 자유 숄더뷰에서 커서를 잡았나(0181 — 웹은 포인터 잠금).
    grabbed: bool,
    /// 잡은 뒤 마우스로 돌린 거리(논리 px — 프레임마다 `MOUSE_LOOK_STEP`까지만 센다, 0298): `MOUSE_LOOK_PX`를 넘으면 마우스로
    /// 시점을 잡고 있다(숄더뷰 시선 따라가기를 끈다). 놓으면 지운다. 잡는 순간 한 번 튀는 자리(브라우저의 포인터 잠금)는 세지 않게
    /// 한 프레임의 몫을 자른다.
    mouse_look_px: f32,
    /// 오른쪽 스틱이 가운데에서 쉬었다(0338 — 다음 튕김을 센다, `collect::flick`).
    flick_armed: bool,
    /// 지난 `poll` 뒤에 틱이 래치를 가져갔나 — 끌어 조준(0217)의 래치가 가져간 뒤에 남은 "끄는 중"을 다시 OR하지 않게.
    taken: bool,
    /// 이번 프레임에 손이 움직이고 있나(0294 — 손가락이 화면에 있다 · 마우스가 움직였다 · 마우스로 끈다 · 방향을 쥐고 있다):
    /// 메뉴의 프레임을 낮추지 않는다(끄는 목록 · 인형 돌리기가 30 fps로 끊기지 않게). 누름은 앱이 따로 센다(`App::poked`).
    busy: bool,
}

impl Input {
    pub fn new() -> Self {
        // 손가락을 마우스로 흉내 내지 않는다(nail 0199: 켜 두면 짚는 순간 클릭이 된다).
        simulate_mouse_with_touch(false);
        Input {
            latch: Actions::default(),
            taken: false,
            busy: false,
            menu_stick: Vec2::ZERO,
            hat: Vec2::ZERO,
            mouse_pos: Vec2::ZERO,
            mouse_anchor: None,
            since_mouse: f32::MAX,
            mouse_down_at: None,
            mouse_dragged: false,
            since_touch: f32::MAX,
            touch: Touch::default(),
            #[cfg(not(pad_keys))]
            pads: Gamepads::new(),
            _pad_seen: false,
            grabbed: false,
            mouse_look_px: 0.0,
            flick_armed: true,
        }
    }

    /// 터치에 상호작용 버튼을 띄울까(0032 — 쉼터 곁일 때만, 앱이 틱마다 알려 준다).
    /// 터치의 상황 버튼(0053): 앱이 매 프레임 넘긴다.
    pub fn set_touch_ctx(&mut self, ctx: crate::touch::Ctx) {
        self.touch.ctx = ctx;
    }

    /// 조준에 쓰는 커서 자리(0058) — 조준 표시를 그릴 때. `poll`과 같은 규칙.
    pub fn cursor(&self) -> Option<Vec2> {
        // 자유 숄더뷰(0181)에서 잡힌 커서는 시점이지 조준이 아니다 — 조준 표시를 그리지 않는다.
        if self.grabbed {
            return None;
        }
        let m = mouse_aim();
        cursor_live(m.on, device(), self.since_mouse, m.rest_secs()).then_some(self.mouse_pos)
    }

    /// 마우스가 시점을 잡고 있나(0298): 포인터를 잡았고(자유 숄더뷰 · 키보드 + 마우스) 잡은 뒤 마우스를 움직였다 — 키보드만으로
    /// 하는 사람의 잡힌 포인터는 아니다. 이때 숄더뷰 시선 따라가기는 끈다(마우스로 보는 사람의 시점은 손이 정한다).
    pub fn mouse_looks(&self) -> bool {
        self.grabbed && self.mouse_look_px > MOUSE_LOOK_PX
    }

    /// 터치로 끌어 겨누는 버튼(0217).
    pub fn aiming(&self) -> Option<crate::touch::Kind> {
        (device() == Device::Touch)
            .then(|| self.touch.aiming())
            .flatten()
    }

    /// 터치 장치일 때 렌더가 그릴 오버레이.
    pub fn overlay(&self) -> Option<Overlay> {
        (device() == Device::Touch).then(|| self.touch.overlay())
    }

    /// 프레임마다 한 번(0278 R23 — 장치마다 모으고 `collect::merge`가 접는다). 눌림은 OR로 모으고, 이동(상태)은 마지막 값으로 덮는다.
    /// `menu`면 터치는 탭만. 차례(키보드 → 패드 → 터치 → 마우스)는 옛 한 덩어리 그대로 — 마우스는 터치가 있었는지를 본다.
    pub fn poll(&mut self, menu: bool) {
        let bind = bindings();
        let keys = collect::keys_frame(menu, &bind);
        let pads = self.pad_frames(menu, &bind);
        let touch = self.touch_frame(menu);
        let mouse_was = self.mouse_pos;
        let mouse = self.mouse_frame(menu, touch.active, touch.tap.is_some());
        let (mut a, used) = collect::merge(&keys, &pads, &touch, &mouse, crate::screen::dp());
        // 오른쪽 스틱 튕김 = 락온 대상 바꾸기(0338) — 터치로 끌어 겨누는 손가락은 스틱이 아니다.
        let stick = if a.aim_drag { Vec2::ZERO } else { a.aim };
        let flick = collect::flick(&mut self.flick_armed, stick);
        if a.switch == 0 {
            a.switch = flick;
        }
        self.busy = touch.active
            || self.mouse_pos != mouse_was
            || mouse.drag_x.is_some()
            || a.move_dir != Vec2::ZERO;
        if let Some(d) = used {
            set_device(d);
        }
        let ma = mouse_aim();
        a.cursor = (!self.grabbed)
            .then(|| {
                cursor_live(ma.on, device(), self.since_mouse, ma.rest_secs()).then_some(mouse.pos)
            })
            .flatten();
        self.latch = collect::fold_latch(&self.latch, self.taken, &a);
        self.taken = false;
    }

    /// 이번 프레임에 손이 움직이고 있나(0294 — 멈춘 메뉴의 프레임을 낮추지 않는다, `app/pace.rs`).
    pub fn busy(&self) -> bool {
        self.busy
    }

    /// 로직 틱이 소비. 눌림은 지워지고 상태(이동·누르고 있음)는 남는다.
    pub fn take(&mut self) -> Actions {
        let a = self.latch;
        self.latch = carry(&a);
        self.taken = true;
        a
    }
}

/// 끌어 조준(0217)의 래치: (조준, 끄는 중, 톡). 끄는 중·톡은 손가락을 쥐고 있는 동안의 **상태**라 틱이 가져가도 남고(`carry` — 한 프레임에
/// 틱이 둘이면 둘째 틱도 끄는 중이다: 안 그러면 땅 위 미리보기가 그 프레임마다 꺼져 깜빡였다), 뗀 프레임의 것은 그 누름과 함께 틱이
/// 가져갈 때까지 남는다. 지난 래치를 OR하는 것은 틱이 아직 안 가져갔을 때만 — 가져간 뒤의 남은 상태를 OR하면 뗀 뒤에도 끄는 중이 남는다.
fn merge_drag(prev: &Actions, taken: bool, aim: Vec2, now: &Actions) -> (Vec2, bool, bool) {
    let keep = !taken;
    let aim = if now.aim_drag || !(keep && prev.aim_drag) {
        aim
    } else {
        prev.aim
    };
    (
        aim,
        now.aim_drag || (keep && prev.aim_drag),
        now.auto_aim || (keep && prev.auto_aim),
    )
}

/// 끈 거리의 몫(0306)은 끈 쪽과 같은 래치 규칙을 따른다(`merge_drag`) — 쪽과 몫이 다른 프레임의 것으로 갈리지 않게.
fn merge_far(prev: &Actions, taken: bool, now: &Actions) -> Option<f32> {
    if now.aim_drag || !(!taken && prev.aim_drag) {
        now.aim_far
    } else {
        prev.aim_far
    }
}

/// 틱이 눌림을 가져간 뒤 다음 틱에 남는 것: 이동·조준·쥐고 있음(상태). 눌림은 한 번만.
/// 0056: RB를 쥐고 있음을 빠뜨려 한 프레임의 둘째 틱부터 원거리 모으기가 끊겼다.
fn carry(a: &Actions) -> Actions {
    Actions {
        move_dir: a.move_dir,
        aim: a.aim,
        cursor: a.cursor,
        attack_held: a.attack_held,
        cast_held: a.cast_held,
        dodge_held: a.dodge_held,
        parry_held: a.parry_held,
        peek: a.peek,
        aim_hold: a.aim_hold,
        aim_drag: a.aim_drag,
        aim_far: a.aim_far,
        auto_aim: a.auto_aim,
        ..Actions::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 0217: 끄는 중은 한 프레임의 둘째 틱에도 남고(미리보기가 깜빡이지 않게), 뗀 뒤에는 틱이 한 번 가져가면 사라진다.
    #[test]
    fn a_drag_survives_two_ticks_in_a_frame_and_ends_after_release() {
        let right = vec2(1.0, 0.0);
        let held = Actions {
            aim: right,
            aim_drag: true,
            ..Default::default()
        };
        // 쥔 프레임: 틱 둘.
        let (aim, drag, _) = merge_drag(&Actions::default(), true, right, &held);
        let latch = Actions {
            aim,
            aim_drag: drag,
            ..Default::default()
        };
        let second = carry(&latch);
        assert!(
            second.aim_drag && second.aim == right,
            "the 2nd tick still drags"
        );
        // 뗀 프레임(손가락 없음): 지난 래치는 틱이 가져갔으니 OR하지 않는다.
        let (_, drag, tap) = merge_drag(&second, true, Vec2::ZERO, &Actions::default());
        assert!(!drag && !tap, "released: no drag left over");
        // 뗀 프레임의 끈 쪽은 틱이 없는 프레임을 지나도 남는다.
        let (aim, drag, _) = merge_drag(&held, false, Vec2::ZERO, &Actions::default());
        assert!(drag && aim == right);
    }

    /// 0338: 락온 대상 바꾸기의 이름은 지금 장치의 손 — 패드는 오른쪽 스틱, 마우스가 붙은 배치는 휠, 키보드만은 화살표, 터치는
    /// 화면의 ◀ ▶ 버튼이 스스로 말하니 빈 글. 눌림은 틱이 가져갈 때까지 남고(첫 것이 이긴다) 가져가면 사라진다 — 쥔 쪽(넘겨다보기)은
    /// 상태라 한 프레임의 둘째 틱에도 남는다.
    #[test]
    fn the_target_switch_is_named_by_the_device_and_latched_like_a_press() {
        assert_eq!(
            switch_prompt_on(Device::Touch, &Bindings::default_layout()),
            ""
        );
        assert_eq!(
            switch_prompt_on(Device::Pad, &Bindings::default_layout()),
            "R-STICK"
        );
        assert_eq!(
            switch_prompt_on(Device::Keys, &Bindings::default_layout()),
            "WHEEL"
        );
        assert_eq!(
            switch_prompt_on(Device::Keys, &Bindings::keyboard_only()),
            "◀/▶"
        );
        // 시점 당기기(0398)도 같은 꼴.
        let view = |d, b: Bindings| view_prompt_on(d, &b);
        assert_eq!(view(Device::Touch, Bindings::default_layout()), "");
        assert_eq!(view(Device::Pad, Bindings::default_layout()), "D-PAD ▲");
        assert_eq!(view(Device::Keys, Bindings::default_layout()), "WHEEL");
        assert_eq!(view(Device::Keys, Bindings::keyboard_only()), "▲");
        let first = Actions {
            switch: 1,
            peek: -1,
            ..Default::default()
        };
        let l = collect::fold_latch(&Actions::default(), true, &first);
        let late = Actions {
            switch: -1,
            peek: 1,
            ..Default::default()
        };
        let l = collect::fold_latch(&l, false, &late);
        assert_eq!(
            (l.switch, l.peek),
            (1, 1),
            "the first press stays, the hold is now"
        );
        let next = carry(&l);
        assert_eq!((next.switch, next.peek), (0, 1));
    }
    /// 0288(사장 2026-11-29 "컨트롤러에서 서브탭 이동은 rt Lt 로"): 패드에서 위 탭은 어깨 LB·RB, 그 안의 서브 탭은 트리거 LT·RT.
    /// 키보드는 위 탭이 스킬 버튼 둘, 서브 탭이 땅 돌리기 둘(기본 Q·E / Z·C) — 둘이 겹치지 않는다. 서브 탭 눌림도 래치로 한 틱을 넘는다.
    #[test]
    fn sub_tabs_move_with_the_triggers_on_a_pad_and_the_turn_keys_on_a_keyboard() {
        let b = Bindings::default_layout();
        assert_eq!(prompt_on(Device::Pad, &b, Act::Tabs), "LB/RB");
        assert_eq!(prompt_on(Device::Pad, &b, Act::SubTabs), "LT/RT");
        let keys = prompt_on(Device::Keys, &b, Act::SubTabs);
        assert_ne!(keys, prompt_on(Device::Keys, &b, Act::Tabs));
        assert_eq!(
            keys,
            format!(
                "{}/{}",
                key_name(b.keys[Bind::TurnLeft as usize]),
                key_name(b.keys[Bind::TurnRight as usize])
            )
        );
        assert_eq!(prompt_on(Device::Touch, &b, Act::SubTabs), "");
        let held = carry(&Actions {
            sub_next: true,
            ..Default::default()
        });
        assert!(!held.sub_next, "a press is taken once");
    }

    /// 0056: 쥐고 있는 상태(공격·RB)는 틱이 눌림을 가져가도 남는다 — 한 프레임에 틱이 여럿이어도 모으기가 끊기지 않게.
    #[test]
    fn held_buttons_survive_take() {
        let first = Actions {
            attack_held: true,
            cast_held: true,
            dodge_held: true,
            cast: true,
            ..Default::default()
        };
        let second = carry(&first);
        assert!(!second.cast, "a press is taken once");
        assert!(
            second.cast_held && second.attack_held && second.dodge_held,
            "held stays"
        );
    }

    /// 0164 → 0255: 장비 칸 빨리 바꾸기는 원거리 공격 → 근접 공격 차례로 메뉴에서 다른 일을 하지 않는 첫 버튼 — 패드는 원거리가
    /// RB(탭 넘기기)라 근접 공격 X, 키보드는 U·오른쪽 클릭. 둘 다 메뉴의 일과 겹치면 없다(J = 확인·왼쪽 클릭 = 누르기·A·B·LB·RB·터치).
    #[test]
    fn quick_swap_takes_the_first_attack_button_that_means_nothing_in_menus() {
        let (only, mouse) = (Bindings::keyboard_only(), Bindings::default_layout());
        assert_eq!(swap_bind_for(Device::Pad, &only), Some(Bind::Attack), "X");
        assert_eq!(swap_bind_for(Device::Keys, &only), Some(Bind::Cast), "U");
        assert_eq!(
            swap_bind_for(Device::Keys, &mouse),
            Some(Bind::Cast),
            "right click"
        );
        assert_eq!(swap_bind_for(Device::Touch, &only), None);
        let mut j = only;
        j.set_key(Bind::Cast, key_index(KeyCode::J));
        assert_eq!(
            swap_bind_for(Device::Keys, &j),
            Some(Bind::Attack),
            "J confirms → U"
        );
        let mut left = mouse;
        left.set_key(Bind::Cast, mouse_index(MouseButton::Left));
        assert_eq!(
            swap_bind_for(Device::Keys, &left),
            Some(Bind::Attack),
            "a click is a tap"
        );
        let mut pad = only;
        pad.set_pad(Bind::Attack, Pad::South);
        assert_eq!(
            swap_bind_for(Device::Pad, &pad),
            None,
            "A confirms, RB turns tabs"
        );
    }

    /// 0255: 큰 기술의 조합은 한쪽을 쥔 채 다른 쪽을 누르면(같은 틱도) 이뤄지고, 이룬 버튼(이번에 눌린 쪽)을 돌려준다.
    #[test]
    fn an_ult_chord_fires_when_one_is_held_and_the_other_pressed() {
        let c = [Some(1u8), Some(2u8)];
        let run = |pressed: &[u8], down: &[u8]| {
            chord_fired(
                c,
                |x| pressed.contains(&x),
                |x| down.contains(&x) || pressed.contains(&x),
            )
        };
        assert_eq!(run(&[1], &[]), None, "the first alone does nothing");
        assert_eq!(run(&[2], &[1]), Some([None, Some(2)]));
        assert_eq!(run(&[1, 2], &[]), Some([Some(1), Some(2)]), "same tick");
        assert_eq!(run(&[], &[1, 2]), None, "holding both is not a new press");
        let one = [Some(3u8), None];
        assert_eq!(
            chord_fired(one, |x| x == 3, |_| false),
            Some([Some(3), None])
        );
        assert_eq!(chord_fired([None::<u8>, None], |_| true, |_| true), None);
    }

    /// 0255: 큰 기술 칸은 저장 칸 넷으로 왕복하고, 비면 없음·같은 버튼 둘은 하나로 읽는다.
    #[test]
    fn the_ult_binding_round_trips_through_four_cells() {
        let mut b = Bindings::default_layout();
        assert_eq!(Bindings::decode_ult(&b.encode_ult()), UltBind::default());
        b.ult = UltBind {
            keys: [Some(key_index(KeyCode::V)), None],
            pads: [Some(Pad::L1), Some(Pad::R1)],
        };
        assert_eq!(Bindings::decode_ult(&b.encode_ult()), b.ult);
        assert_eq!(
            Bindings::decode_ult(&[0, 0, 0]),
            UltBind::default(),
            "old saves"
        );
        let same = Bindings::decode_ult(&[3, 3, 6, 6]);
        assert_eq!((same.keys[1], same.pads[1]), (None, None));
    }

    /// 0058: 커서는 마우스 조준이 켜져 있고, 장치가 키보드(+마우스)이고, 만진 지 쉼 시간 안일 때만 조준한다.
    /// 키보드만으로 하는 사람의 쉬는 마우스·패드·터치는 조준을 빼앗지 않는다.
    #[test]
    fn a_recently_touched_cursor_aims_and_a_resting_one_falls_back_to_auto() {
        let rest = MouseAim::default().rest_secs();
        assert_eq!(rest, 1.0);
        assert!(cursor_live(true, Device::Keys, 0.0, rest));
        assert!(cursor_live(true, Device::Keys, 0.9, rest));
        assert!(!cursor_live(true, Device::Keys, 1.0, rest), "rested");
        assert!(
            !cursor_live(true, Device::Keys, f32::MAX, rest),
            "never touched"
        );
        assert!(
            !cursor_live(false, Device::Keys, 0.0, rest),
            "mouse aim off"
        );
        assert!(!cursor_live(true, Device::Pad, 0.0, rest));
        assert!(!cursor_live(true, Device::Touch, 0.0, rest));
    }

    /// 0058: 키 칸 번호는 키 표 뒤에 마우스 버튼이 이어지고, 이름은 ASCII(어느 글꼴로도).
    #[test]
    fn mouse_buttons_follow_the_keys_in_the_slot_numbers() {
        assert_eq!(Slot::of(0), Slot::Key(KEYS[0].0));
        assert_eq!(Slot::of(KEYS.len() as u8), Slot::Mouse(MouseButton::Left));
        assert_eq!(key_name(KEYS.len() as u8 + 1), "RMB");
        assert_eq!(key_name(NSLOTS as u8), "?");
        let mut b = Bindings::default_layout();
        b.set_key(Bind::Dodge, mouse_index(MouseButton::Left));
        assert_eq!(b.key(Bind::Dodge), Slot::Mouse(MouseButton::Left));
        assert_eq!(b.key(Bind::Attack), Slot::Key(KeyCode::Space), "swapped");
        assert_eq!(Bindings::decode(&b.encode()), b);
    }

    /// gamepads 크레이트 축: 위로 밀면 y > 0(문서) → 앞으로 걷는다.
    #[test]
    fn pushing_a_stick_up_means_forward() {
        assert_eq!(stick((0.0, 1.0)), vec2(0.0, 1.0));
        assert_eq!(stick((-1.0, 0.0)), vec2(-1.0, 0.0));
    }

    /// Android 스틱(0022): 패치한 miniquad는 아래가 +y — 위로 밀면 앞(+y)으로. 데드존 안 떨림은 0, 스틱이 서 있으면 HAT.
    #[test]
    fn android_sticks_push_up_for_forward_and_fall_back_to_the_hat() {
        assert_eq!(android_axes([0.0; 6]), (Vec2::ZERO, Vec2::ZERO, Vec2::ZERO));
        assert_eq!(
            android_axes([0.1, -0.1, 0.15, 0.0, 0.0, 0.0]),
            (Vec2::ZERO, Vec2::ZERO, Vec2::ZERO)
        );
        let (mv, aim, _) = android_axes([0.0, -1.0, 1.0, 0.0, 0.0, 0.0]);
        assert_eq!(mv, vec2(0.0, 1.0), "left stick up = forward");
        assert_eq!(aim, vec2(1.0, 0.0), "right stick right = aim right");
        // 0151: 십자 키(HAT)는 걷지 않는다 — 따로 나온다(메뉴·땅 돌리기), 위가 +y.
        let (mv, _, hat) = android_axes([0.0, 0.0, 0.0, 0.0, -1.0, 1.0]);
        assert_eq!(mv, Vec2::ZERO, "the hat does not walk");
        assert_eq!(hat, vec2(-1.0, -1.0), "hat down-left");
        let (mv, _, hat) = android_axes([0.5, 0.0, 0.0, 0.0, 0.0, -1.0]);
        assert_eq!((mv, hat), (vec2(0.5, 0.0), vec2(0.0, 1.0)));
    }

    /// Android 패드 버튼: 패치한 miniquad 표(KEYCODE_BUTTON_* → F13~F24)와 `Pad::key`가 같은 짝이고 겹치지 않는다(nail 0075).
    #[test]
    fn android_pad_keys_match_patched_miniquad() {
        let table = include_str!("../../third_party/miniquad/src/native/android/keycodes.rs");
        let name = |p: Pad| match p {
            Pad::South => "BUTTON_A",
            Pad::East => "BUTTON_B",
            Pad::West => "BUTTON_X",
            Pad::North => "BUTTON_Y",
            Pad::L1 => "BUTTON_L1",
            Pad::R1 => "BUTTON_R1",
            Pad::L2 => "BUTTON_L2",
            Pad::R2 => "BUTTON_R2",
            Pad::L3 => "BUTTON_THUMBL",
            Pad::R3 => "BUTTON_THUMBR",
            Pad::Start => "BUTTON_START",
            Pad::Select => "BUTTON_SELECT",
            Pad::DLeft => "DPAD_LEFT",
            Pad::DRight => "DPAD_RIGHT",
        };
        let mut seen = Vec::new();
        for p in PADS {
            let k = p.key();
            assert!(!seen.contains(&k), "{p:?} key clash");
            seen.push(k);
            let line = table
                .lines()
                .find(|l| l.trim_end().ends_with(&format!("// KEYCODE_{}", name(p))))
                .unwrap_or_else(|| panic!("KEYCODE_{} not in the patched table", name(p)));
            assert!(line.contains(&format!("KeyCode::{k:?}")), "{p:?}: {line}");
        }
    }

    /// iOS 패드(0137): 패치한 miniquad `ios_pad.rs`가 GameController 버튼을 `KEYS` 차례로 읽어 F13~F24로 넘긴다 —
    /// 그 차례(버튼 이름·키)가 게임의 `Pad::key`와 같은 짝이고, 축은 Android와 같은 배열(아래가 +y, 위로 민 스틱 → 앞으로).
    #[test]
    fn ios_pad_keys_match_patched_miniquad() {
        let src = include_str!("../../third_party/miniquad/src/native/ios_pad.rs");
        let name = |p: Pad| match p {
            Pad::South => "buttonA",
            Pad::East => "buttonB",
            Pad::West => "buttonX",
            Pad::North => "buttonY",
            Pad::L1 => "leftShoulder",
            Pad::R1 => "rightShoulder",
            Pad::L2 => "leftTrigger",
            Pad::R2 => "rightTrigger",
            Pad::L3 => "leftThumbstickButton",
            Pad::R3 => "rightThumbstickButton",
            Pad::Start => "buttonMenu",
            Pad::Select => "buttonOptions",
            // 십자 키는 버튼이 아니라 HAT 축(dx·dy)으로 넘어온다.
            Pad::DLeft | Pad::DRight => "",
        };
        // 버튼 읽는 차례(msg_send![g, <이름>])와 KEYS 표의 차례가 같은 자리끼리 짝이다.
        let buttons: Vec<&str> = src
            .lines()
            .filter_map(|l| l.trim().strip_prefix("msg_send![g, "))
            .filter_map(|l| l.strip_suffix("],"))
            .collect();
        let keys: Vec<&str> = src
            .lines()
            .filter_map(|l| l.trim().strip_prefix("KeyCode::"))
            .filter_map(|l| l.strip_suffix(','))
            .collect();
        assert_eq!(buttons.len(), 12, "{buttons:?}");
        assert_eq!(keys.len(), 12, "{keys:?}");
        for p in PADS.into_iter().filter(|p| !name(*p).is_empty()) {
            let i = buttons.iter().position(|b| *b == name(p)).unwrap();
            assert_eq!(keys[i], format!("{:?}", p.key()), "{p:?}");
        }
        // 축: GameController는 위가 +라 뒤집어 Android와 같은 뜻으로 넘긴다.
        assert!(src.contains("[lx, -ly, rx, -ry, dx, -dy]"));
        let (mv, _, _) = android_axes([0.0, -1.0, 0.0, 0.0, 0.0, 0.0]);
        assert!(mv.y > 0.9, "stick pushed up walks forward");
        // D패드(스틱 가운데): HAT 칸은 걷지 않고 십자 키로 나온다(0151 — 오른쪽 = 땅 돌리기 오른쪽).
        let (mv, _, hat) = android_axes([0.0, 0.0, 0.0, 0.0, 1.0, 0.0]);
        assert_eq!((mv, hat), (Vec2::ZERO, vec2(1.0, 0.0)));
    }

    /// Android 키 반복: 패치한 miniquad가 반복 이벤트의 repeat 플래그를 넘긴다(안 그러면 누르고 있는 동안 계속 새 누름, nail 0171).
    #[test]
    fn android_key_repeat_reaches_macroquad() {
        let java = include_str!("../../third_party/miniquad/java/MainActivity.java");
        assert!(java.contains("QuadNative.surfaceOnKeyDown(keyCode, event.getRepeatCount() > 0)"));
        let rs = include_str!("../../third_party/miniquad/src/native/android.rs");
        assert!(rs.contains(".key_down_event(keycode, self.keymods, repeat)"));
    }

    /// Android 몰입 모드(0046): API 30+에서 바를 실제로 숨기는 패치가 남아 있고, 앱이 전체 화면을 켠다.
    #[test]
    fn android_fullscreen_hides_the_system_bars() {
        let java = include_str!("../../third_party/miniquad/java/MainActivity.java");
        assert!(java.contains(
            "c.hide(WindowInsets.Type.statusBars() | WindowInsets.Type.navigationBars())"
        ));
        assert!(java.contains("BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE"));
        let main = include_str!("../main.rs");
        assert!(main.contains(r#"fullscreen: cfg!(target_os = "android")"#));
    }
}
