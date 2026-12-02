# 0294 — 쉬는 동안의 프레임: 숨은 창은 10 fps, 쉬는 메뉴는 30 fps

- 날짜: 2026-12-01
- 상태: 채택(개발판 — 기기 판정 전, 체크리스트 141)
- 바탕: 0292의 물음 139-6(PC 창이 포커스를 잃으면 프레임을 낮출까), 0292 "해 보고 버린 것"의 멈춘 메뉴 프레임 낮추기

## 사장의 말(그대로)
- 2026-12-01: "응 PC 쁜만 아니라 모바일에서도 유휴중에는 성능이 낮아져도 상관없지.. PC 는 최소화시에만 그렇게 하도록 분기랄수 없나..? 가려졌다는걸 알면 좋을텐데 그게 안된다면 놔두자."

읽은 것: (가) PC는 **창이 최소화됐을 때**(OS가 알려 주면 완전히 가려졌을 때도)만 크게 낮춘다 — 포커스만 잃은 창은 그대로. (나) 모든 플랫폼에서
세계가 멈춘 메뉴(멈춤 · 화로 · 상인 · 개발 창 · 연구소 · 타이틀)는 프레임이 낮아져도 된다. 가림을 알 수 없는 플랫폼은 최소화만.

## 정한 것
### 1. 창이 보이지 않나(패치한 miniquad `window::hidden()`)
miniquad는 최소화 · 포커스 잃음(Windows `WM_ACTIVATE` · macOS `windowDidResignKey` · X11 FocusOut)을 모두 같은 `window_minimized_event`로 낸다.
사건은 그대로 두고(멈춤 창을 여는 `app/away.rs`가 듣는다) 백엔드가 "숨음"만 따로 적는 칸 `native::HIDDEN`과 물음 `window::hidden()`을 더했다
(`third_party/miniquad/PATCHED.md`).

| 플랫폼 | 숨음을 아는 길 | 숨은 동안 | 쉬는 메뉴 | 어떻게 | 확인 못 한 것 |
|---|---|---|---|---|---|
| Windows | `WM_SIZE`의 `SIZE_MINIMIZED`(원본의 `iconified`) — 최소화만. 가림은 GL 창에 쉬운 길이 없다(DXGI 가림은 DX 스왑 체인) | 10 fps | 30 fps | 앱 프레임 끝의 잠 | 실기 전부(최소화 · 복귀 · 소리 · 수직 동기와 잠이 맞물리는지) |
| macOS | `windowDidChangeOcclusionState`의 `occlusionState` — 최소화 · 다른 창에 다 가림 · 다른 Space · 화면 꺼짐을 AppKit이 한 상태로 | 10 fps | 30 fps | 같은 잠. 원본의 "가려지면 60 fps까지 잔다"는 그대로 — 우리가 더 오래 자면 그 잠은 저절로 0 | 실기 전부 |
| Linux X11 | UnmapNotify/MapNotify(ICCCM 관리자는 최소화에 창을 내린다), PropertyNotify `_NET_WM_STATE`의 `_NET_WM_STATE_HIDDEN`(내리지 않는 관리자 — mutter 등), VisibilityNotify FullyObscured(합성하지 않을 때만 온다) — 하나라도 | 10 fps | 30 fps | 같은 잠 | 실제 창 관리자(Xvfb에는 없다 — 아래처럼 손으로 내리고 속성을 달아 봤다) |
| Linux Wayland | 모른다(xdg-shell에 최소화 상태가 없다) → 늘 false | — | 30 fps | 같은 잠 | 전부 |
| Android | 표면이 없음(`SurfaceDestroyed`) — 그때 우리 코드는 돌지 않는다. 대신 miniquad 고리가 표면 없이 `update` + `yield_now` 빈 고리를 쉬지 않고 돌던 것을 사건을 100ms까지 기다리게 했다 | (고리가 쉰다) | 30 fps | 같은 잠(그리기 스레드) | 실기 전부. 멀티 윈도의 "멈췄지만 보이는" 창은 숨음이 아니다 |
| iOS | 모른다 → false(내려가면 miniquad가 그리기를 멈춘다 — `paused`) | — | 30 fps | 같은 잠(본 스레드의 `display` 안) | 실기 전부 |
| 웹 | 모른다 → false(숨은 탭은 rAF가 선다) | — | 30 fps | `web/index.html`이 번들의 전역 `animation`을 감싸 이른 rAF를 건너뛴다 | 실기기 브라우저(헤드리스로만) |

### 2. 숨은 창(`Pace::Hidden`)
`window::hidden()`이 참이면 연구소 `render.hidden_cap`(기본 **10 fps**). 포커스만 잃은 창은 보이는 창이라 그대로다(사장 (가)). 고르기는
`app/pace.rs` `choose`(순수, 시험). 10 fps = 프레임 0.1초 = `MAX_FRAME_DT`라 로직 시간을 잃지 않고(연구소가 고를 수 있는 값 0 · 10 — 시험이
"간격 ≤ `MAX_FRAME_DT`"를 본다), 한 프레임에 여섯 틱 — 이미 있던 상한 그대로라 따라잡기가 쌓이지 않는다. 숨은 채 싸우고 있었으면 같은 순간에
최소화 사건이 멈춤 창을 연다(0257). 창을 되살리면 다음 프레임(늦어야 0.1초)부터 제 빠르기다 — 잠 사이에는 OS 사건을 읽지 못하므로.

### 3. 쉬는 메뉴(`Pace::Idle`)
그 프레임에 **멈춘 월드의 지난 그림을 다시 올렸고**(0292 `still.rs` — 월드가 돌지 않는 장면, 그림이 읽는 것이 그대로, 바뀐 뒤 1초 · 메뉴 입력 뒤 0.4초가
지났다, 벽시계로 떠는 월드 그림이 없다) **손이 쉬면**(`Input::busy` — 손가락이 화면에 있다 · 마우스가 움직였다 · 마우스로 끈다 · 방향을 쥐고 있다)
연구소 `render.idle_cap`(기본 **30 fps**). 그래서 누른 뒤 0.4초 · 끄는 동안은 제 빠르기, 메뉴를 나간 프레임(월드가 돈다 → 다시 쓰지 않는다)부터 제 빠르기.
모션 보기 · 끝 장면처럼 월드 그림이 움직이는 장면은 다시 쓰지 않으니 상한도 걸리지 않는다. `render.still` 0(옛 길)이면 다시 쓰지 않으니 상한도 없다.

### 4. 어떻게 자나
- **네이티브(PC · Android · iOS)**: 앱 프레임의 끝(`Pacer::end` — 그린 뒤, macroquad가 그리기를 넘기고 화면을 바꾸기 전)에서 들머리 + 간격 − 꼬리까지 잔다.
  꼬리 = 지난 잠에서 깬 뒤 다음 들머리까지(그리기 넘기기 · 화면 바꾸기 · 사건)의 지수 평균, 4ms ~ 간격의 0.3으로 가둔다. 수직 동기면 바꾸기가 다음
  vblank를 기다려 60Hz에서 꼭 두 vblank(시험 — 한 vblank나 세 vblank로 흔들리지 않는다), 수직 동기가 없고 바꾸기가 비싸도 간격에 닿는다(처음엔 4ms만
  비워 Xvfb에서 25 fps였다 → 꼬리를 재 29.5). Windows의 `thread::sleep`은 Rust 1.75부터 고해상도 대기 타이머(Windows 10 1803+)라 1ms 안팎.
- **iOS**: 패치한 miniquad의 iOS 고리는 디스플레이 링크가 아니라 뒤 스레드가 본 스레드에 `display`를 청하는 꼴이라 `preferredFramesPerSecond`를 걸 자리가
  없다. 같은 잠(본 스레드의 그리기 안 — 터치는 그 사이에 쌓인다)으로.
- **Android**: `eglSwapInterval(2)`는 쓰지 않았다 — 기기 화면 빠르기마다 30 · 45 · 60이 되고(90 · 120Hz 화면), 걸 수 있는지도 기기마다 다르다(Google은
  Swappy를 권한다). 잠은 화면 빠르기와 상관없이 30이다. 쉬는 메뉴는 거의 멈춘 그림이라 가끔 한 vblank 어긋나도 보이지 않는다.
- **웹**: 게임이 간격을 알리면(`screen::report_pace` → `window.knellPace`) 페이지가 감싼 `animation`이 들머리부터 간격 − 4ms보다 이른 rAF를 건너뛰고
  다음 rAF만 청한다. 건너뛴 rAF는 wasm 프레임을 부르지 않아 캔버스를 건드리지 않는다 — WebGL은 그린 프레임에만 그리기 버퍼를 내보내고 지우므로 지난
  그림이 그대로 남는다(헤드리스 스크린숏 `perf-idle-small.png`이 멀쩡). 번들은 고치지 않았다(전역 함수 `animation`을 바꿔 끼울 뿐). 60Hz에서 하나 걸러,
  144Hz에서 다섯째마다(28.8 fps), Safari 저전력 모드(이미 30)에서는 건너뛰지 않는다.

## 0292가 버린 까닭에 답하기
0292는 "멈춘 메뉴의 프레임 낮추기"를 세 까닭으로 버렸다 — 그 길은 `blocking_event_loop`(입력이 올 때만 그리기)였다. 이번 길은 고리를 막지 않고 **프레임 사이를 늘릴 뿐**이다.
1. **창에는 벽시계로 움직이는 것이 늘 있다**(인형 흔들림 · 반짝임 · 눌린 꼴 · 알림 · 잡몹 막대): 막힌 고리에서는 멈췄지만, 30 fps에서는 같은 빠르기로 장수만 준다
   (모두 `get_time` · 프레임 시간으로 움직인다). 눌린 꼴처럼 누름에 따른 것은 누른 뒤 0.4초가 제 빠르기다.
2. **웹 패드 · Android · iOS 스틱 축은 프레임마다 읽는다**: 고리가 돌기에 30 Hz로 읽힌다. 키보드 · 터치 · 마우스는 사건이 쌓여(macroquad는 누름을 그 프레임까지
   간직한다) 33ms 안에 누르고 뗀 것도 남는다. PC 패드(gamepads 크레이트 → gilrs 사건의 `just_pressed_bits`)와 Android 패드 버튼(패치 — 키 사건 F13~F25)도
   사건이라 남는다. **웹 패드(`getGamepads`) · iOS 패드(`ios_pad::poll`)는 상태를 읽어** 33ms보다 짧게 누르고 뗀 버튼은 빠질 수 있다 — 쉰 뒤의 첫 누름만(그 뒤
   0.4초는 제 빠르기). 실기 판정 141-4.
3. **그 설정은 켜질 때 정한다**: 이번 길은 설정이 아니라 앱이 프레임마다 정한다 — 장면 · 입력에 따라 같은 프레임에 켜지고 꺼진다.

## 재기(앞 ↔ 뒤 — 같은 기계 · 같은 빌드, 비만 본다)
**웹(헤드리스 Chromium, `perf.js`)** — 1280×720에서는 소프트웨어 GL이 멈춤 창 한 프레임에 ≈ 57ms(이미 30 fps 아래)라 상한이 닿지 않는다(멈춤 상한 17.1 fps ↔
상한 없음 16.2 · 화로 15.8 ↔ 16.2 — 흔들림 안, 상한을 건 프레임 100% · 잔 시간 0). 그래서 작은 화면(480×270) · 싸게 그리기로 같은 멈춤 창을 쟀다(`idle`):

| 정원 위 멈춤 창(480×270) | 게임 fps | 우리 코드 ms / 초 | WebGL 그리기 / 초 | 올린 KB / 초 |
|---|---|---|---|---|
| 상한 없음(깃발 64 = 앞) | 59.4 | 110 | 6,963 | 21,232 |
| 상한 30(뒤) | **30.0** | **61** | **3,510** | **10,704** |

(같은 화면의 싸움 장면: 19 fps — 월드를 그리므로 상한이 걸리지 않는다.)

**PC(Linux 개발판 릴리스, Xvfb + llvmpipe — 수직 동기 없음)**: 타이틀(멈춘 월드)에 두고, 작은 C 탐침(libX11)으로 창을 내리고(`XUnmapWindow`) 올리고,
`_NET_WM_STATE`에 `_NET_WM_STATE_HIDDEN`을 달고 떼었다. fps는 `KNELL_PROF`, CPU는 `/proc/<pid>/stat`(utime + stime 틱/초 — 100이 코어 하나).

| 타이틀 | 상한 없음(`KNELL_LAB=render.idle_cap=0,render.hidden_cap=0` = 앞) | 상한(뒤) |
|---|---|---|
| 보이는 창 | 115 fps · CPU 332 | **29.5 fps · 87** |
| 내린 창(Unmap) | 120 fps · 359 | **10.0 fps · 29** |
| `_NET_WM_STATE_HIDDEN` | 115 fps · 331 | **10.0 fps · 29** |
| 다시 보임 | 115 fps · 330 | 29.5 fps · 86 |

Xvfb에는 소리 장치가 없어(“Audio thread died”) 숨은 동안 소리가 바르게 나는지는 재지 못했다. 소리는 quad-snd의 스레드가 내고 우리 고리를 기다리지 않는다
(macroquad는 Android 최소화에서만 소리를 멈춘다 — KB `app-lifecycle-background`). Windows · macOS · Android · iOS · 실제 창 관리자는 기기 판정 141.

## 해 보고 버린 것 · 하지 않은 것
- **포커스를 잃으면 낮추기**(흔한 "배경 FPS 제한" — Godot 포럼의 1 fps, Unity의 runInBackground): 사장 (가)대로 하지 않았다 — 보이는 채 포커스만 잃은 창도
  느려진다. 다만 싸우던 중 포커스를 잃으면 멈춤 창이 열리고(0257), 1초 뒤 쉬는 메뉴의 30 fps가 된다(사장 (나)).
- **숨은 동안 그리지 않기**(GLFW 포럼의 `glfwWaitEvents`): 숨은 동안 그릴 것이 없지만, 고리를 막으면 사건 · 소리 · 기록 적기가 엔진마다 다르게 멈춘다 — 10 fps로
  돌리는 것이 안전하고 CPU는 이미 1/12이다.
- **최소화 중 GL 바꾸기가 기다리지 않는 문제**(최소화한 GL 창이 수직 동기를 켜도 CPU를 다 쓰는 일 — GLFW · raylib 보고): 숨은 창의 잠이 그것을 덮는다.
- **Android `eglSwapInterval(2)` · iOS `preferredFramesPerSecond`**: 위 4.
- **웹을 그대로 두기**: 건너뛴 rAF에서 캔버스가 지워지거나 깜빡이면 그랬을 것이다 — 건드리지 않은 캔버스는 그대로라(WebGL 그리기 버퍼는 그린 프레임에만 내보낸다)
  걸었다.
- 기본값 · 얼린 값은 바꾸지 않았다(`render.idle_cap` · `render.hidden_cap` 두 줄을 더했을 뿐).

## 안전망
`golden_traces` · `scenario_traces` · `fx_traces` · 소리표 고정값 · 기록 · 무기 · 장신구 고정값 · `app::text_fit` 모두 다시 쓰지 않고 그대로 통과. 얼린 값 파일은 끝에
`RENDER_IDLE_CAP_FPS` · `RENDER_HIDDEN_CAP_FPS` 두 줄만 붙었다(`FREEZE_WRITE` — 기존 줄은 그대로). 시험 넷(`app::pace` — 고르기 · 잘 시간 · 꼬리를 재는 고리
(수직 동기 있음 · 없음) · 상한을 건 고정 틱).

## 출처
- Win32 `WM_SIZE`(SIZE_MINIMIZED): https://learn.microsoft.com/en-us/windows/win32/winmsg/wm-size
- AppKit `NSWindow.occlusionState`: https://developer.apple.com/documentation/appkit/nswindow/occlusionstate
- EWMH `_NET_WM_STATE_HIDDEN`(최소화한 창에 단다): https://specifications.freedesktop.org/wm-spec/wm-spec-latest.html ,
  mutter가 최소화에 창을 내리지 않는 일: https://gitlab.gnome.org/GNOME/mutter/-/issues/185
- Android 프레임 맞춤(Swappy · 30 fps · 화면 빠르기): https://developer.android.com/games/sdk/frame-pacing
- Rust `thread::sleep`의 Windows 고해상도 타이머: https://rust.googlesource.com/rust/+/HEAD/library/std/src/sys/thread/windows.rs ,
  https://docs.rs/crate/spin_sleep/latest
- 다른 엔진: Unity `Application.targetFrameRate` · `runInBackground` https://docs.unity3d.com/ScriptReference/Application-targetFrameRate.html ,
  https://docs.unity3d.com/ScriptReference/Application-runInBackground.html , 최소화에서 빠르기가 풀리는 버그
  https://issuetracker.unity3d.com/issues/frame-rate-unrestricted-when-minimized-with-runinbackground-and-vsync-enabled ,
  Godot 포럼(포커스를 잃으면 max fps 1): https://forum.godotengine.org/t/pausing-the-rendering-engine-when-application-loses-focus/98821
- 최소화 · 가린 GL 창의 CPU: https://github.com/raysan5/raylib/issues/217 , https://discourse.glfw.org/t/detect-obscured-window/687
- requestAnimationFrame(숨은 탭에서 선다): https://developer.mozilla.org/en-US/docs/Web/API/Window/requestAnimationFrame ,
  WebGL 그리기 버퍼(그린 프레임에만 내보낸다): https://registry.khronos.org/webgl/specs/latest/1.0/#2.2
- 1차: 패치한 miniquad `src/native/{windows,macos,linux_x11,android,ios}.rs`, gamepads 0.1.7 `backend_gilrs.rs` · `lib.rs`(`is_just_pressed`),
  번들 `web/mq_js_bundle.js`(`function animation`), KB `reference/macroquad/app-lifecycle-background.md` · `text-rendering-and-browser-frame-rate.md`
