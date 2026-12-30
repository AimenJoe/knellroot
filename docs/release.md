# 배포와 릴리스(Knellroot)

nail `docs/release.md`를 줄인 것. 웹(Netlify) + Android APK(0022) + PC 묶음 셋(0135) + iOS 서명 안 한 .ipa(0136, 아티팩트만).

## 무엇이 어디로 나가나
| 대상 | 트리거 | 워크플로 | 결과 |
|---|---|---|---|
| 웹(운영) | `main` push | `deploy-web.yml` | `compile`(fmt·clippy 두 갈래·test·운영판 wasm `--no-default-features`·조립) → `smoke`(운영 빌드를 띄워 본다 `boot.js` + `pwa.js` — 긴 시나리오는 PR 검사에서, 0271) → `build`(문지기) → `publish` 잡(Environment `web-production`)이 Cloudflare Worker `web-game-knellroot` = https://knellroot.beardworks.io/play/ (0246) — 올린 뒤 `build.txt`가 그 커밋인지 본 다음 옛 https://knellroot.netlify.app 를 기록 넘김 페이지로 |
| 웹(개발판) | `release/**` push(`docs/**`·`*.md`만 바뀐 push는 건너뜀 — main도 같다, 0264) | `deploy-web.yml` | 개발 기능 켠 빌드 → 헤드리스 넷(play·touch·save·pwa — 잡마다 러너 하나씩 나란히, 0271) → 별칭 `dev`(https://dev--knellroot.netlify.app, noindex). 올린 뒤 별칭의 `build.txt`를 확인(아니면 실패) |
| 웹(PR) | PR | 같은 워크플로 | `pr-<번호>--knellroot.netlify.app` |
| Release + APK | `main` push에 `Cargo.toml` 버전이 새 값 **그리고** `docs/releases/v<버전>.md`가 있음 | `release.yml` → `build-android.yml` | 태그 `v<버전>`, GitHub Release(본문 = 그 md), `knellroot.apk`(운영판) 첨부 |
| APK(개발판) | `release/**` push(`src/`·`assets/`·`android/`·`third_party/`·`tools/android/`·`Cargo.*`) | `build-android.yml` | 패키지 `io.github.aimenjoe.dev.knellroot`("Knellroot dev" — 마지막 조각은 꼭 `knellroot`: cargo-quad-apk가 라이브러리 이름으로 쓴다, 0070) → 미리 보기 Release `dev`의 `knellroot-dev.apk`를 갈아 끼움 |
| Android 연기 시험 | `android-smoke.yml`·`tools/test/android-smoke.sh`·`tools/test/wallpaper/`·`tools/android/`·`third_party/miniquad/`를 고쳐 `release/**` push, 또는 수동(`build_run` = 작업 갈래의 build-android 실행 번호) | `android-smoke.yml` | 그 커밋의 개발판 APK를 x86_64 에뮬레이터(ARM 번역)에 깔아 켜고 Enter 둘(시작) → 홈에 다녀오기 → 켜 둔 채 설정 바꾸기(어두운 테마·글자 크기와 굵기·화면 배율·언어) → 배경 화면 바꾸기(0407). API 31·32·34·35·36에서 나란히(언어는 33부터). 꺼지거나(`DEAD`) 설정이 정말 바뀌지 않았으면(`MISS`) 빨갛다. push 때 그 커밋의 APK가 15분 안에 안 와도 빨갛다 — 옛 APK로 시험하지 않는다. 화면·`alive.txt`·logcat을 아티팩트로 — 폰에서 안 켜질 때 원인 줄(패닉·`UnsatisfiedLinkError`)을 본다 |
| PC 묶음(운영판) | Release와 같음(APK 잡 뒤) | `release.yml` → `build-desktop.yml` | 같은 Release에 `knellroot-windows-release.zip`·`knellroot-macos-release.zip`(겸용 `.app`, 임시 서명)·`knellroot-linux-release.tar.gz` |
| PC 묶음(개발판) | `release/**` push(`src/`·`assets/`·`pc/`·`third_party/`·`build.rs`·`Cargo.*`), 또는 Actions → build-desktop → Run workflow | `build-desktop.yml` | Actions 아티팩트 `knellroot-<windows·macos·linux>-dev-<sha>`(7일). macOS 러너가 비싸 main push마다는 돌리지 않는다 |
| iOS .ipa(서명 안 함) | `main`·`release/**` push(`src/`·`assets/`·`ios/`·`third_party/`·`build.rs`·`Cargo.*`), 또는 Actions → build-ios → Run workflow | `build-ios.yml` | Actions 아티팩트 `knellroot-ios-unsigned-<release·dev>-<sha>`(7일). Release에는 붙이지 않는다 — Sideloadly 등으로 내 Apple ID 서명 뒤 설치(0136) |
| APK(시험용) | Actions → build-android → Run workflow(main push에는 돌지 않는다 — 운영 APK는 `release.yml`이 만든다, 0264) | `build-android.yml` | Actions 아티팩트 `knellroot-apk-<release·dev>-<sha>` |

## 갈래(0022, nail 0193)
- `main` = 운영판, 패치만. **`release/v0.15` = 지금 버전의 고침·더하기(v0.15.x, PR `release/v0.15 → main`), `release/v1.0` = 다음 마일스톤(v1.0.0 — 다듬기 · 판매 준비, 시작할 때 따고 다 만든 뒤 `release/v1.0 → main`)**(꼴은 0305, 사장 2026-12-04 — v0.10.0을 낸 2026-12-10, v0.11.0 · v0.12.0을 낸 2026-12-15, v0.13.0을 낸 2026-12-16, v0.14.0을 낸 2026-12-23, v0.15.0에 한 칸씩 옮겼다). `release/v0.15`에 넣은 것은 곧바로 `release/v1.0`에 합친다(딴 뒤로) — 거꾸로는 합치지 않는다. 둘 다 `release/**`라 개발판(웹 별칭 `dev`·APK 미리 보기 `dev`)을 같이 쓰고 마지막에 push한 갈래가 보인다. 마일스톤을 닫으면 release → main + 버전 올리기, 끝난 패치 갈래는 지우고 다음 마일스톤 갈래를 새로 딴다. 옛 갈래(`release/v0.3`~`v0.8`, 0022·0134·0216·0262)는 다 합쳐져 지웠다(2026-11-24·12-04).
- main에 패치를 넣었으면 release 갈래에도 합친다.
- **배포(main push·버전 올리기)는 사장이 정한다.** 고친 것을 모아 "이것들을 고쳤는데 v<버전>으로 배포할까요?"
- **main 룰셋(0092, `.github/rulesets/main.json`·`release.json`)**: 지우기·강제 push 막기, PR 필수, 검사 `build`(웹 CI 잡) 통과, 우회는 레포 관리자만 — 운영 반영은 사장의 Merge로만.

## 버전 규칙(nail 0079)
- 마이너(0.x.0) = 마일스톤 하나. 패치(0.x.y) = 고친 것·더한 것.
- Android `version_code`는 **릴리스마다 하나씩**(v0.1.0 = 1). 버전 숫자에서 만들지 않는다(작아지면 덮어 설치가 막힌다). 덮어 설치는 같은 서명 키 + 큰 version_code일 때만.

## 릴리스 절차
1. 작업이 release 갈래에 다 올라가 있고 사장이 "v<버전>으로 배포"를 말했다. `git fetch origin main && git merge-base --is-ancestor origin/main HEAD`.
2. 올린다: `Cargo.toml` `version`·`[package.metadata.android] version_code`, `docs/releases/v<버전>.md`(들어 있는 것/바뀐 것·해 보기·알려진 것·출처·English short), `Cargo.lock`. **main에 가는 판의 노트는 지난 main 릴리스 뒤의 바뀐 것을 다 담는다**(4차 QA — `release.yml`은 main에 닿은 버전 하나만 태그·Release로 낸다: release 갈래에서 패치 버전을 여러 번 올렸으면 마지막 판의 노트가 앞 판들의 바뀐 것까지 모으고, "덮어 설치"는 지난 main 릴리스 위에라고 쓴다. 앞 판들의 노트 파일은 기록으로 남기고 맨 위에 따로 나가지 않았다고 적는다).
   - 새 지역 · 필드 보스 · 무기 종류를 낸 마일스톤이면 소개 페이지 `site/`(한 · 영)의 지역 카드 · 숫자 · 출처 줄도 같은 PR에(0362 — 그림 후보는 `tools/site/shots.js`, 글을 고치면 `tools/site/subset_font.py`).
3. 전체 검사(CLAUDE.md "커밋 전" + `cargo clippy --target aarch64-linux-android -- -D warnings`).
4. 커밋 메시지 `v<버전>: <한 줄>`, release 갈래에 push → **PR `release/v0.x` → `main`을 연다**(main 룰셋 0092: PR 필수 + `build` 검사, 바로 push는 관리자만). 사장이 검사 통과를 보고 Merge(합치기 = merge). Merge 뒤 `git fetch origin main && git merge --ff-only origin/main && git push origin release/v0.x`(release를 main의 Merge 커밋까지 앞으로). **Squash로 합쳐졌으면**(main 커밋의 부모가 하나 — v0.5.0 #15) 빨리 감기가 안 된다: `git diff release/v0.x origin/main`이 비었는지 보고 `git merge origin/main`(트리 같음), 다음 갈래(`release/v0.(x+1)`)에는 `git merge -s ours origin/main`(내용은 이미 있고 기록만 잇는다 — 안 하면 다음 릴리스 PR에서 같은 줄이 충돌한다).
   - 룰셋을 걸기 전(0092 이전)에는 같은 커밋을 `git push origin HEAD:main`으로 바로 넣었다.
5. 확인(5~10분 뒤, PC 묶음은 macOS가 느려 15분쯤): Actions의 `deploy-web`·`release`(→ `build-android` → `build-desktop`) success, Release `v<버전>`에 `knellroot.apk`와 PC 셋(`knellroot-windows-release.zip`·`knellroot-macos-release.zip`·`knellroot-linux-release.tar.gz`, 0135), 운영 주소 `build.txt`, 타이틀 오른쪽 위 버전 글자.
6. 사장에게 보고.

## 안 되는 경우
| 증상 | 원인 | 처방 |
|---|---|---|
| `release`가 돌았는데 Release가 없다 | `docs/releases/v<버전>.md`가 없거나 태그가 이미 있다 | 파일을 넣어 다시 push. 태그가 있으면 버전을 다시 올린다 — 태그를 지우지 않는다 |
| APK가 기기에서 "패키지가 유효하지 않음" | 서명 키가 바뀌었다(시크릿 없음 → 새 키) | 아래 시크릿을 넣는다. 키가 바뀐 APK는 앱을 지우고 설치 |
| 세션에서 태그 push가 안 된다 | 세션 git 프록시는 태그를 받지 않는다 | 그래서 CI가 태그를 만든다 |
| 패드 버튼이 Android에서 안 먹는다 | 패치 miniquad가 빠졌다(`[patch.crates-io]`) | `cargo test`의 `android_*` 시험, `third_party/miniquad/PATCHED.md` |

## 필요한 Secrets
- `NETLIFY_AUTH_TOKEN`·`NETLIFY_SITE_ID`(웹).
- `ANDROID_DEBUG_KEYSTORE_B64`(APK 서명 고정): 디버그 키스토어를 base64 한 줄로. 만들기:
  `keytool -genkeypair -keystore debug.keystore -storepass android -alias androiddebugkey -keypass android -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=Android Debug,O=Android,C=US"` → `base64 -w0 debug.keystore`.
  레포가 공개라 키를 아티팩트·로그로 꺼내지 않고 Actions 캐시에도 두지 않는다(0022 후속).

## Netlify 사이트 만들기(한 번, 사장 — 끝남)
1. Netlify → Add new site → **Deploy manually**(Git 연동을 걸지 않는다). 사이트 이름 `knellroot`.
2. Site ID → GitHub Secrets `NETLIFY_SITE_ID`, Personal access token → `NETLIFY_AUTH_TOKEN`.
