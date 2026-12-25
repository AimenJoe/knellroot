//! 전체 화면(0046). 웹은 브라우저 전체 화면 API(web/index.html `knell_fs_*`, 사용자가 누른 입력의 프레임에서만 허락된다),
//! 데스크톱은 창 전체 화면, Android는 처음부터 몰입 모드·iOS 앱은 늘 전체 화면(Info.plist, 0136)이라 줄이 없다(main.rs `fullscreen`, 패치한 miniquad).

#[cfg(target_arch = "wasm32")]
mod js {
    extern "C" {
        pub fn knell_fs_enabled() -> u32;
        pub fn knell_fs_active() -> u32;
        pub fn knell_fs_toggle();
        pub fn knell_fs_touch_enter();
        pub fn knell_portrait() -> u32;
        pub fn knell_safe_inset(i: u32) -> u32;
        pub fn knell_scene(ptr: *const u8, len: usize);
        pub fn knell_pace(ms: u32);
        pub fn knell_frame_ms() -> f64;
        #[cfg(feature = "dev")]
        pub fn knell_test_flags() -> u32;
        #[cfg(feature = "dev")]
        pub fn knell_dev_next(ptr: *mut u8, cap: usize) -> usize;
        #[cfg(feature = "dev")]
        pub fn knell_perf(ptr: *const u8, len: usize);
        #[cfg(feature = "dev")]
        pub fn knell_audio(ptr: *const u8, len: usize);
        #[cfg(feature = "dev")]
        pub fn knell_cam(ptr: *const u8, len: usize);
        #[cfg(feature = "dev")]
        pub fn knell_buttons(n: u32);
        #[cfg(feature = "dev")]
        pub fn knell_notices(bits: u32);
    }
}

/// 맨 위 장면의 이름을 페이지에 알린다(웹만 — `window.knellScene`). 헤드리스 시험이 시간 대신 이것을 기다린다:
/// CI의 소프트웨어 GL은 10 fps 안팎이라 "300ms 기다리기"가 몇 프레임인지 정해지지 않았고, 창이 뜨기 전에 키가 들어가
/// `save.js`의 덮어쓰기가 네 번 빠졌다(2026-11-18·19). 장면이 바뀐 프레임에만 부른다.
pub fn report_scene(name: &str) {
    #[cfg(target_arch = "wasm32")]
    // SAFETY: 바이트를 읽기만 하는 JS 함수(web/index.html) — 이 호출 동안만 살아 있는 글을 넘긴다.
    unsafe {
        js::knell_scene(name.as_ptr(), name.len())
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = name;
}

/// 쉬는 동안의 프레임 간격(0294 `app/pace.rs` — ms, 0 = 제 빠르기)을 페이지에 알린다(웹만): `web/index.html`이 번들의
/// `requestAnimationFrame` 고리를 그만큼 건너뛴다(건너뛴 사이에는 캔버스를 건드리지 않아 지난 그림이 그대로 남는다). 바뀐 프레임에만.
#[cfg(target_arch = "wasm32")]
pub fn report_pace(ms: u32) {
    // SAFETY: 정수 하나를 받는 JS 함수(web/index.html).
    unsafe { js::knell_pace(ms) }
}

/// 이 프레임의 시각(ms, 0337 `app/cadence.rs`) — 화면의 박자에 맞춘 시계가 있을 때만: 웹은 브라우저가 `requestAnimationFrame`에
/// 넘긴 시각(`web/index.html`), 그 밖은 없다(엔진의 프레임 시간을 쓴다).
pub fn frame_stamp_ms() -> Option<f64> {
    #[cfg(target_arch = "wasm32")]
    {
        // SAFETY: 인자 없이 수 하나를 돌려주는 JS 함수(web/index.html).
        let t = unsafe { js::knell_frame_ms() };
        (t > 0.0).then_some(t)
    }
    #[cfg(not(target_arch = "wasm32"))]
    None
}

/// 창이 보이지 않나(0294 — 패치한 miniquad `window::hidden`: PC 최소화 · macOS 가림 · X11 숨김, 그 밖은 늘 false).
/// 포커스만 잃은 창은 보이는 창이다.
pub fn window_hidden() -> bool {
    macroquad::miniquad::window::hidden()
}

/// 프레임 재기의 평균(0292 `meter::Meter::json`)을 페이지에 알린다(웹 개발판만 — `window.knellPerf`, `tools/test/perf.js`가 읽는다).
#[cfg(feature = "dev")]
pub fn report_perf(json: &str) {
    #[cfg(target_arch = "wasm32")]
    // SAFETY: 바이트를 읽기만 하는 JS 함수(web/index.html) — 이 호출 동안만 살아 있는 글을 넘긴다.
    unsafe {
        js::knell_perf(json.as_ptr(), json.len())
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = json;
}

/// 지금 들리는 곡 · 환경음(0296 `music::player::Player::status`)을 페이지에 알린다(웹 개발판 — `window.knellAudio`,
/// `tools/test/audio.js`가 읽는다). 바뀐 프레임에만. PC 개발판의 짝은 환경 변수 `KNELL_AUDIO=1` — 같은 줄을 표준 에러에 찍는다
/// (네이티브가 ogg를 읽고 푸는지 본다).
#[cfg(feature = "dev")]
pub fn report_audio(json: &str) {
    #[cfg(target_arch = "wasm32")]
    // SAFETY: 바이트를 읽기만 하는 JS 함수(web/index.html) — 이 호출 동안만 살아 있는 글을 넘긴다.
    unsafe {
        js::knell_audio(json.as_ptr(), json.len())
    }
    #[cfg(not(target_arch = "wasm32"))]
    if std::env::var_os("KNELL_AUDIO").is_some() {
        eprintln!("[audio] {json}");
    }
}

/// 이 프레임에 그린 터치 버튼의 수를 페이지에 알린다(0392 12절 5 — 웹 개발판 `window.knellButtons`, `tools/test/touch.js`가 읽는다:
/// 크레딧처럼 버튼이 하나도 없어야 하는 장면을 센다). 바뀐 프레임에만.
#[cfg(feature = "dev")]
pub fn report_buttons(n: u32) {
    #[cfg(target_arch = "wasm32")]
    // SAFETY: 정수 하나를 받는 JS 함수(web/index.html).
    unsafe {
        js::knell_buttons(n)
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = n;
}

/// 이 프레임에 화면 위에 얹은 것의 갈래를 페이지에 알린다(웹 개발판 `window.knellNotices` — 비트 1 알림 글 · 2 HUD · 4 싸움
/// 화면의 덧그림, `app::drew`). 크레딧처럼 아무것도 얹히면 안 되는 장면을 `tools/test/touch.js`가 센다. 바뀐 프레임에만.
#[cfg(feature = "dev")]
pub fn report_notices(bits: u32) {
    #[cfg(target_arch = "wasm32")]
    // SAFETY: 정수 하나를 받는 JS 함수(web/index.html).
    unsafe {
        js::knell_notices(bits)
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = bits;
}

/// 판의 틱마다 카메라 모드 · 입력 기준 방위(도) · 락온 대상 · 바꿀 대상이 있나 · 시선 따라가기 세기를 페이지에 알린다(0298 — 웹
/// 개발판, 깃발 128일 때만: `window.knellCam`, `tools/test/lockcam.js`가 읽는다).
#[cfg(feature = "dev")]
pub fn report_cam(json: &str) {
    #[cfg(target_arch = "wasm32")]
    // SAFETY: 바이트를 읽기만 하는 JS 함수(web/index.html) — 이 호출 동안만 살아 있는 글을 넘긴다.
    unsafe {
        js::knell_cam(json.as_ptr(), json.len())
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = json;
}

/// 헤드리스 시험이 페이지에 건 깃발(`window.knellTestFlags`, 웹만 — 그 밖은 0). 1 = 방랑자가 맞지 않는다(`World::unhurt`).
/// 2 = 새 기록도 서막 숲을 건너뛰고 성소에서 연다(0262 — `tools/test/scene.js`가 기본으로 건다, `sceneKit.prologue`가 푼다).
/// 4 = 서막 숲길을 저절로 걷는다(`App::prologue_autopilot`). 8 = 싸게 그리기(줄 수 270·2배 그리기 끔 — `Renderer`의 프레임 들머리,
/// `sceneKit.cheap`: 흐름만 보는 스크립트용, 그림을 보는 `shot.js`는 걸지 않는다). 16 = 적을 세워 둔다(`sceneKit.still` —
/// 동작·이펙트를 틱마다 찍는 `swap.js`: 앱이 틱마다 적을 쉬는 상태로 되돌린다, 월드의 규칙은 그대로). 32 = 멈춘 월드도 프레임마다
/// 다시 그린다(0292 — 연구소 `render.still` 0과 같다: `perf.js`가 같은 장면을 다시 쓴 그림 ↔ 새로 그린 그림으로 견준다).
/// 64 = 쉬는 메뉴의 fps 상한을 끈다(0294 — 연구소 `render.idle_cap` 0과 같다: `perf.js`가 같은 장면을 상한 ↔ 제 빠르기로 견준다).
/// 128 = 판의 틱마다 카메라 · 락온을 알린다(0298 — `report_cam` → `window.knellCam`, `tools/test/lockcam.js`).
/// 256 = 사람이 모는 판이 아니다(0333 — 웹은 페이지가 `navigator.webdriver`로, PC는 `KNELL_PROF` · `KNELL_BOOT`가 있으면): 화질 내리기
/// (`governor`)가 쉰다 — 소프트웨어 GL은 늘 느려서 그림 · 재는 값이 판마다 달라진다.
/// 개발판에만 있다.
#[cfg(feature = "dev")]
pub fn test_flags() -> u32 {
    #[cfg(target_arch = "wasm32")]
    // SAFETY: 인자 없이 정수를 돌려주는 JS 함수(web/index.html).
    return unsafe { js::knell_test_flags() };
    #[cfg(not(target_arch = "wasm32"))]
    {
        static DRIVEN: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        let driven = *DRIVEN.get_or_init(|| {
            std::env::var_os("KNELL_PROF").is_some() || std::env::var_os("KNELL_BOOT").is_some()
        });
        if driven {
            256
        } else {
            0
        }
    }
}

/// 헤드리스 시험이 페이지에 쌓은 개발 명령 하나(`window.knellDev`의 앞에서 꺼낸다 — 웹 개발판만, 그 밖은 늘 없음). 이름의 뜻은
/// `app::dev::DevCmd`(0278 R13 — 개발 창을 세어 누르지 않고 이름으로 연다). PC의 짝은 환경 변수 `KNELL_BOOT`.
#[cfg(feature = "dev")]
pub fn dev_command() -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    {
        let mut buf = [0u8; 128];
        // SAFETY: JS 함수(web/index.html)가 넘긴 칸 안에만 바이트를 쓰고 그 길이를 돌려준다(넘치면 0).
        let n = unsafe { js::knell_dev_next(buf.as_mut_ptr(), buf.len()) }.min(buf.len());
        (n > 0).then(|| String::from_utf8_lossy(&buf[..n]).into_owned())
    }
    #[cfg(not(target_arch = "wasm32"))]
    None
}

#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
static DESKTOP_FS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// 이 기기에서 전체 화면 줄을 보일까(iPhone Safari는 요소 전체 화면 API가 없다, Android 앱은 늘 전체 화면).
pub fn supported() -> bool {
    #[cfg(target_arch = "wasm32")]
    // SAFETY: 인자 없이 정수를 돌려주는 JS 함수(web/index.html).
    return unsafe { js::knell_fs_enabled() } != 0;
    #[cfg(any(target_os = "android", target_os = "ios"))]
    return false;
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    true
}

/// 지금 전체 화면인가(웹은 Esc·뒤로로 브라우저가 끌 수 있어 늘 브라우저에 묻는다).
pub fn active() -> bool {
    #[cfg(target_arch = "wasm32")]
    // SAFETY: 위와 같다.
    return unsafe { js::knell_fs_active() } != 0;
    #[cfg(any(target_os = "android", target_os = "ios"))]
    return true;
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    DESKTOP_FS.load(std::sync::atomic::Ordering::Relaxed)
}

/// PC(0135): 창을 전체 화면으로 열었으면 그 상태를 적어 둔다(main.rs `window_conf`가 prefs에서 읽어 연다).
pub fn start_desktop(on: bool) {
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    DESKTOP_FS.store(on, std::sync::atomic::Ordering::Relaxed);
    #[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
    let _ = on;
}

/// 켜거나 끈다 — 메뉴에서 고른 프레임에 부른다.
pub fn toggle() {
    #[cfg(target_arch = "wasm32")]
    // SAFETY: 위와 같다.
    unsafe {
        js::knell_fs_toggle()
    }
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    {
        let on = !active();
        DESKTOP_FS.store(on, std::sync::atomic::Ordering::Relaxed);
        macroquad::window::set_fullscreen(on);
    }
}

/// 터치 기기의 웹에서 "시작"을 누르면 전체 화면 + 가로 잠금(폰에서 주소창이 화면을 먹지 않게). 그 밖에는 아무것도 안 한다.
pub fn touch_enter() {
    #[cfg(target_arch = "wasm32")]
    // SAFETY: 위와 같다.
    unsafe {
        js::knell_fs_touch_enter()
    }
}

/// 세로로 든 터치 기기의 웹인가(0082 — 회전 안내가 덮여 있다, 싸움은 멈춤으로). 웹 밖은 늘 거짓(Android 앱은 가로 고정).
pub fn portrait_blocked() -> bool {
    #[cfg(target_arch = "wasm32")]
    // SAFETY: 위와 같다.
    return unsafe { js::knell_portrait() } != 0;
    #[cfg(not(target_arch = "wasm32"))]
    false
}

/// 화면의 안전 영역(노치·다이내믹 아일랜드·카메라 구멍·둥근 모서리·홈 막대) 네 변의 폭: [왼쪽, 위, 오른쪽, 아래], `screen_width()`와
/// 같은 화소. 바탕은 그 밑까지 그리고 터치 버튼·HUD가 이만큼 비킨다.
/// - 웹: `viewport-fit=cover`로 캔버스가 화면을 다 쓴다(2026-11-19) — `env(safe-area-inset-*)`.
/// - Android(0373): 패치한 miniquad의 `MainActivity`가 컷아웃 인셋에서 시스템 막대 여백을 뺀 기기 px — 이 판의 화면 단위가 곧 기기 px다.
/// - iOS(0373): 키 창의 `safeAreaInsets`(포인트 = 화면 단위).
/// - PC: 0.
pub fn safe_insets() -> [f32; 4] {
    #[cfg(target_arch = "wasm32")]
    // SAFETY: 칸 번호 0..4를 받아 정수를 돌려주는 JS 함수(web/index.html).
    return [0, 1, 2, 3].map(|i| unsafe { js::knell_safe_inset(i) } as f32);
    #[cfg(target_os = "android")]
    return macroquad::miniquad::native::android::safe_insets().map(|px| px as f32);
    #[cfg(target_os = "ios")]
    return macroquad::miniquad::native::ios_safe_insets();
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    [0.0; 4]
}

/// 게임의 화면 단위(`screen_width()`의 1) 하나가 몇 dp인지의 역 — dp 하나가 몇 단위인가(2026-11-19).
/// 웹·데스크톱·iOS는 miniquad가 dpi 배율을 나눠 주니 단위가 곧 dp(1). Android의 miniquad는 dpi 배율을 늘 1로 두어 단위가 물리
/// 화소다 — 패치한 miniquad가 받은 `DisplayMetrics.density`(예: 2.75)를 쓴다. 아직 못 받았으면 가로 화면 높이를 400dp로 셈한다.
pub fn dp() -> f32 {
    #[cfg(target_os = "android")]
    {
        let d = macroquad::miniquad::native::display_density();
        if d > 0.5 {
            return d;
        }
        let (w, h) = (
            macroquad::window::screen_width(),
            macroquad::window::screen_height(),
        );
        (w.min(h) / 400.0).max(1.0)
    }
    #[cfg(not(target_os = "android"))]
    1.0
}
