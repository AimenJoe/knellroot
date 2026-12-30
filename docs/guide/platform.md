# 플랫폼 · 빌드

`CLAUDE.md`에서 옮긴 규칙이다(0278) — 문장은 그대로이고 같은 힘을 가진다. 고치는 곳: `rust-toolchain.toml` · `.github/` · `web/` · `ios/` · `pc/` · `third_party/miniquad`.
이 영역의 파일을 고치기 전에 읽고, 구조를 바꿨으면 여기를 고친다. 굵은 머리말에서 문단만 갈랐다.

## Rust 버전

Rust 버전은 `rust-toolchain.toml`의 숫자 한 줄로 고정한다(0162 — `stable`은 새 버전이 나온 날 손댄 적 없는 코드의 clippy 지적으로 CI를 깬다). CI는 `.github/actions/rust`가 그 줄을 읽어 깐다 — 워크플로에서 `dtolnay/rust-toolchain`을 직접 부르지 않는다. 올릴 때는 그 줄만 바꾸고 커밋 전 검사를 다 돌린 뒤 커밋. 그 줄(과 `.github/actions/rust`)이 바뀌면 앱 빌드 셋(`build-android` · `build-desktop` · `build-ios`)도 돈다 — 1.100.1로 올릴 때는 경로 거르개에 그 파일이 없어 셋이 돌지 않았고 손으로 돌렸다(2026-12-22).

## PC

PC(0135, nail 0240 꼴): PC 전용은 `crate::DESKTOP`으로 가른다(타이틀 끝내기 `TitleItem::Quit`, F11 `input::fullscreen_pressed` — 키 배치 밖, 전체 화면 기억 prefs 칸 28, Windows 콘솔 창 없음, 창 아이콘 `pc/window-*.png`). 에셋은 늘 바이너리 안에 넣는다(디스크에서 읽지 않는다 — 바로가기·Finder로 켜도 된다). 묶음은 `build-desktop.yml`(release/** push·손으로·릴리스 때), 아이콘은 `tools/icons/make_icons.py`(`pc/knellroot.ico`·`.icns`). 커밋 전에 `cargo clippy --release --target x86_64-pc-windows-msvc --no-default-features -- -D warnings`(macOS는 `aarch64-apple-darwin`, 둘 다 리눅스에서 링크 없이). 의존성·에셋 출처를 바꾸면 `python3 tools/licenses.py`(→ `assets/THIRD_PARTY_LICENSES.txt`, PC 묶음에 실린다).

## iOS

iOS(0136, nail 0086 꼴): `build-ios.yml`(main = 운영판, release/** = 개발판 `.dev`) → 서명 안 한 `.ipa` 아티팩트, `ios/Info.plist`(`__VERSION__`·`__BUILD__`는 CI가 채움)·아이콘 `ios/icons/`(`make_icons.py`). iOS는 `DESKTOP`이 아니고 Android처럼 터치로 시작·전체 화면 줄 없음(`input::initial_device`·`screen`). 패드는 Android와 같은 꼴(0137): 패치한 miniquad `src/native/ios_pad.rs`가 GameController를 그리기마다 읽어 F13~F24 키·`joystick_axes`로 넘기고, 게임은 `cfg(pad_keys)`(build.rs — Android·iOS) 한 길로 읽는다(`gamepads` 크레이트는 둘 다 뺌, 시험 `ios_pad_keys_match_patched_miniquad`). 커밋 전에 `cargo clippy --release --target aarch64-apple-ios --no-default-features -- -D warnings`(리눅스에서 됨).

## 웹 로딩 · PWA

웹 로딩·PWA(0062): 덮개는 `web/index.html`(글 없음, 첫 프레임 뒤 `main.rs` `loaded`), 캔버스 크기는 번들이 resize 때 한 번만 재므로 index.html의 감시가 회전·전체 화면 뒤 몇 번 더 재서 어긋나면 번들 처리기를 다시 부른다(0187 — 시험 `touch.js` 늦은 resize), 서비스 워커 `web/sw.js`는 캐시 = 빌드 아이디·`skipWaiting` 없음. `web/`에 파일을 더하면 `sw.js` `PRECACHE`와 `assemble.sh`도, 시험은 `tools/test/pwa.js`. 아이콘은 `tools/icons/make_icons.py`.

**로딩 막대(0334)**: 막대는 받기만이 아니라 **시작 전체**를 따라간다 — 앞쪽(0~45%)은 wasm의 받은 바이트, 뒤쪽은 게임이 알리는 단계(`main.rs` `boot(n)` → 페이지의 `knell_boot`: 1 돌기 시작 · 2 앱을 지음 · 3 소리 끝 — 자리와 걸릴 만한 시간은 `index.html`의 `STAGES`). 시작에 오래 걸리는 일을 새로 넣으면(큰 자산 풀기 · 굽기) **단계를 하나 더 알린다** — 안 알리면 막대가 그 앞 자리에서 선다. 지키는 것 셋: ① 막대는 `transform`을 Web Animations로 굴린다(첫 프레임 동안 페이지가 멈춰도 브라우저가 따로 굴린다 — `width`로 바꾸지 않는다), ② 움직임마다 시작 자리는 **앞 움직임의 끝**이다("지금 자리"에서 이어 가게 하면 페이지가 바쁜 동안 뒤로 튄다), ③ 소리는 한꺼번에 푼다(`sfx.rs` `all` — macroquad의 웹 `load_sound_from_bytes`는 풀릴 때까지 프레임을 넘기며 기다려서, 차례로 부르면 소리 하나에 한 프레임이다). 시험은 `tools/test/loadbar.js`(화면 송출로 막대의 폭을 잰다 — 뒤로 가거나 1.5초 넘게 서면 떨어진다): `index.html`의 덮개 · `main.rs`의 시작 차례 · `sfx.rs`의 풀기를 고치면 돌린다. 페이지 안의 값(`aria-valuenow`)으로는 선 것을 못 본다 — 페이지가 멈추면 읽는 쪽도 멈춘다.

**웹의 음악(0296)**: 곡 · 환경음은 wasm에 넣지 않는다 — `assemble.sh`가 `assets/music/*.mp3`를 `dist/music/`에 두고, 게임이 필요해진 때 `music/<이름>.mp3`를 따로 받아(`macroquad::file::load_file`) 푼다. 타이틀 곡은 타이틀이 그려진 뒤에 받기 시작한다(첫 화면을 막지 않는다 — 첫 받기에 더해지는 것은 이 1.65MB 하나), 문지기 곡 둘은 문이 열리면 미리. `sw.js`는 타이틀 곡만 미리 담고(`PRECACHE_MUSIC`, `cache: "no-cache"` — 브라우저 캐시를 되물어 게임이 막 받은 것을 다시 내려받지 않는다. 첫 실행의 페이지는 아직 워커가 맡지 않아, 미리 담지 않으면 오프라인 타이틀에서 받기가 실패한다 — `pwa.js`가 본다) 나머지는 받은 것만 이 판 캐시에(오프라인에서는 타이틀 곡과 한 번 들은 곡만). 20초 안에 풀리지 않으면 실패로 보고 조용히 빠진다(지역이면 합성 환경음). 네이티브(PC · Android · iOS)는 ogg를 바이너리에 넣고(`include_bytes!`) 한 프레임에 하나만 풀며, 문지기 곡은 지역에 들 때 미리 푼다. 숨은 탭의 AudioContext 멈춤(0257)이 음악도 함께 멈춘다. 시험은 `tools/test/audio.js`.

## 프레임 박자

프레임 박자(0337, `app/cadence.rs` — 순수 · 시험): 누적기에 드는 프레임 시간은 **잰 값이 아니라 화면의 박자에 맞춘 값**이다. 화면은 고른 간격으로 그림을 바꾸는데 재는 때(프레임 들머리)는 그 둘레에서 흔들리고, 누적기 + 보간(0173)은 그 흔들림을 걸음에 옮긴다 — 화면 전체가 고르게 흐르는 쿼터뷰에서만 끊김으로 보인다. ① 웹은 `requestAnimationFrame`이 넘기는 시각의 차로 잰다(`web/index.html`의 `animation` 고리가 받는 `t` → `window.knellFrameT` → `knell_frame_ms` → `screen::frame_stamp_ms` · `App::frame_gap` — 번들의 시계는 `Date.now()`(1 ms 눈금 · 콜백이 불린 때)다, 번들은 고치지 않는다), 그 밖은 엔진의 프레임 시간. ② `Cadence::step`이 박자(지난 32프레임의 짧은 쪽 둘레 무리의 평균)의 가장 가까운 정수배로 맞춘다 — 지난 32 가운데 29가 박자의 정수배 ±30% 안일 때만(아니면 잰 값 그대로), 잰 값과의 차는 빚으로 쌓아 프레임마다 5%씩 갚는다(게임의 시간은 벽시계에서 한 박자 넘게 벗어나지 않는다). 연구소 `render.even` 0 = 옛 길. **프레임 시간을 새로 읽는 로직은 `get_frame_time()`이 아니라 누적기(틱)를 탄다** — 벽시계로 움직이는 연출(`App::clock` · 소리의 교차 · 렌더의 고르기)만 엔진의 것을 그대로 쓴다. 개발 줄 셋째 줄 끝 `sway <누적기에 든 것>ms (raw <엔진이 잰 것>)` — 지난 프레임과의 차의 크기(60프레임 평균), `window.knellPerf.sway` · `sway_raw`.

## 쉬는 동안의 몫

쉬는 동안의 몫(0292): 멈춤 · 창 아래 월드는 다시 그리지 않는다(`render.md` "멈춘 월드"). 웹은 숨은 탭에서 `requestAnimationFrame`이 선다. 앱이 내려가거나 돌아오면(`app/away.rs` — 최소화 사건, 돌아옴 `window_restored_event`) 멈춘 월드도 한 번 새로 그린다. `blocking_event_loop`(입력이 올 때만 그리기)는 웹 패드를 프레임마다 읽어 쓰지 않는다(0292).

쉬는 동안의 프레임(0294, `app/pace.rs`): **숨은 창**(패치한 miniquad `window::hidden()` — Windows 최소화 · macOS 가림 · X11 Unmap · `_NET_WM_STATE_HIDDEN` · FullyObscured, Android 표면 없음 — 포커스 잃음은 넣지 않는다, 사건은 그대로 따로 온다)은 연구소 `render.hidden_cap`(10 fps), **쉬는 메뉴**(이번 프레임에 멈춘 월드의 지난 그림을 다시 올렸고 손이 쉰다 — `Input::busy`: 손가락 · 마우스 움직임 · 끌기 · 쥔 방향)는 `render.idle_cap`(30 fps). 네이티브(PC · Android · iOS)는 앱 프레임의 끝에서 잔다(`Pacer::end` — 들머리부터 간격 − 여유 4ms까지, 수직 동기면 다음 vblank), 웹은 `screen::report_pace` → `web/index.html`이 번들의 전역 `animation`을 감싸 이른 rAF를 건너뛴다(건너뛴 rAF는 캔버스를 건드리지 않아 지난 그림이 남는다). iOS의 miniquad는 디스플레이 링크 없이 뒤 스레드가 `display`를 부르는 꼴이라 `preferredFramesPerSecond`를 걸 자리가 없다 — 같은 잠. Android 고리는 표면이 없으면 사건을 100ms까지 기다린다(옛: 빈 고리). 숨은 창의 간격은 `MAX_FRAME_DT`(0.1초) 안이어야 로직 시간을 잃지 않는다(시험). 웹 · iOS의 패드는 프레임마다 상태를 읽어 30 fps에서 33ms보다 짧은 누름은 빠질 수 있다(PC gilrs · Android 키는 사건이라 괜찮다) — 첫 누름 뒤 0.4초는 제 빠르기. 헤드리스 깃발 64 = 상한 끔(`perf.js`).

폰의 60 fps(0378): Android 네이티브는 `MainActivity.surfaceCreated`가 `Surface.setFrameRate(60)`을 바란다(힌트, Android 11+). 웹은 손가락이 주된 입력인 기기(`pointer: coarse`)에서 `web/index.html`의 rAF 고리가 60 fps보다 이른 프레임을 건너뛴다(쉬는 메뉴의 간격이 더 길면 그쪽). iPhone은 Info.plist에 `CADisableMinimumFrameDurationOnPhone`이 없어 이미 60이다.

폰 진동(0379, `src/haptic.rs`): 터치로 할 때만 맞음 · 막기 깨짐 = 묵직하게, 패링 = 가볍게(가장 센 것 하나/프레임), 설정 "진동"(기본 켬 — 떨 수 있는 기기에서만 보인다). Android = 패치한 miniquad `native::vibrate` → `MainActivity.vibrate`(권한 `VIBRATE`, 설치 때 주는 보통 권한), iOS = `native::ios::impact`(`UIImpactFeedbackGenerator`, 권한 없음), 웹 = `navigator.vibrate`(iOS Safari에는 없다). 세기 · 길이는 `Buzz::feel` 한 곳.

Android의 켜 둔 채 바뀌는 설정(0407): miniquad는 한 프로세스에서 두 번 시작하지 못하므로 화면(Activity)이 다시 만들어지면 앱이 꺼진다. 묶는 도구의 `configChanges` 한 줄을 고쳐 짓고(`tools/android/quad_apk.sh` — CI 캐시 열쇠가 이 파일의 내용), `Cargo.toml`의 `launchMode`는 `singleTask`다. `build-android.yml`이 묶은 APK의 매니페스트를 보고, `android-smoke.sh`가 켜 둔 채 설정과 배경 화면을 바꿔 본다(API 31 · 32 · 34 · 35 · 36 — 바뀐 값을 다시 읽는다). 설정이 바뀌면 `MainActivity.onConfigurationChanged`가 밀도를 다시 넘기고 게임은 `screen::dp()`를 프레임마다 읽는다. 작업 갈래는 build-android를 수동으로 돌린 뒤 그 실행 번호를 android-smoke의 `build_run`에 준다.
