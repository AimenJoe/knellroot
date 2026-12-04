# 0304 — 화로 곡은 넷을 돌린다(0303의 화로 곡을 고침)

- 날짜: 2026-12-04
- 상태: 채택(개발판 — 귀의 판정 전, 체크리스트 151). 0303 "화로 곡 — Regret"을 바꾼다(R2-1 "CC0를 먼저"는 화로에서만 걷는다 — 사장이
  넷을 다 쓰라고 했다). 0303의 나머지는 그대로다.
- 바탕: 사장 2026-12-04 **"화로곡은 넷 중에 랜덤 하던 순차적으로 틀던 하자."** — 체크리스트 150-1(대안 셋 가운데 바꿀 것이 있나)의 답.
  넷 = 둘째 듣기에서 "좋다"였던 화로 곡(R2-H-1 · 4 · 6 · 8).

**Claude는 소리를 듣지 못한다.** 아래의 자른 자리 · 고리의 이음매는 숫자(되풀이의 상관 · 어택의 자리 · 크기)로 골랐다. 들리는 것은 151.

## 무엇을
| 곡(`music::Hearth`) | 파일 | 출처 · 라이선스 | 길이(자른 것) | 웹 mp3 | 네이티브 ogg | 풀린 크기 |
|---|---|---|---|---|---|---|
| `Regret` | `hearth_regret`(0303의 `hearth` — 이름만, 같은 바이트) | Wolfgang_, Regret - Short Emotional Piano · **CC0** | 47.2초(끝의 빈 곳만 — 0303 그대로) | 507,300 B | 616,202 B | 16.7MB |
| `Snow` | `hearth_snow` | MouthlessGames, Snowy Cozyness (Calm Piano/Guitar)의 "A Warm Fireplace" · **CC BY 3.0** | 80.4초 → **52.3초**(되풀이되는 마디 넷) | 700,464 B | 699,047 B | 18.5MB |
| `Harp` | `hearth_harp` | VWolfdog, Soft Mysterious Harp Loop · **CC BY 3.0** | 54.9초(고리 파일 그대로) | 777,644 B | 799,034 B | 19.4MB |
| `Midvinter` | `hearth_midvinter` | Scott Buckley, Midvinter · **CC BY 4.0** | 4분 34초 → **57.9초**(첫 악구) | 827,765 B | 818,164 B | 20.4MB |

- 풀린 크기 = 스테레오 f32(44.1kHz — 1초 ≈ 0.35MB). 네이티브(quad-snd)는 ogg를 통째로 풀어 쥐고, 웹은 브라우저가 mp3를 AudioBuffer(f32 ·
  채널마다)로 통째로 푼다 — 둘 다 같은 셈(`make_audio.py` 머리말 · KB `reference/macroquad/audio.md`). 화로 창이 열려 있는 동안만 쥔다.
- **더해진 것**: 웹은 화로에 들를 때 그 곡 하나를 받는다(첫 받기 그대로 — 세 곡 합 2,305,873 B, 한 번에 하나). 네이티브 바이너리 +2,316,245 B
  (ogg 셋 — `include_bytes!`, 셈). `make_audio.py report`: 곡 묶음 ogg 8.47MB / mp3 8.35MB(예산 13MB 안).
- 크기는 0303과 같은 길(곡 −15 LUFS + 리미터 · 봉우리 −1dBFS). 하프의 원본은 아주 작아(봉우리 −20dBFS) 다른 곡과 같은 크기로 올렸다.
  300Hz 위의 몫: Snow 0.19 · Harp 0.68 · Midvinter 0.40(모두 0.12 위 — 폰에서 사라지지 않는다).

## 자른 곳(90초를 넘는 풀기는 싣지 않는다)
- **Midvinter**(274초 — 통째로 풀면 97MB): 피아노의 자장가 한 번 = **첫 악구만**. 1.58초의 첫 어택 바로 앞(1.56초)부터 59.52초에 둘째 악구가
  크게(봉우리 −2dBFS — 첫 음은 −13) 들어서기 바로 앞(59.50초)까지 57.94초. 끝 0.25초는 앞 박의 울림을 내린다(둘째 악구의 어택을 넣지 않으려고 —
  교차로 잇지 않았다). 첫 음이 제 박(앞 박들의 0.5초 간격)에 오도록 자른 자리를 어택 20ms 앞으로 맞췄다. 그 뒤의 큰 현 · 셋째 악구 · 끝맺음은
  싣지 않았다. 다른 후보(곡 안의 비슷한 화음끼리 1~2초 교차 — 5.0 → 62.47초 등)는 둘째 악구가 1.5dB 커서 이음에서 크기가 뛰고, 사람이 친
  피아노라 두 번의 박이 어긋나(같은 표본이 아니다) 버렸다.
- **Snow**(80.4초): 0.1초 빈 곳 + 13.1초 마디의 되풀이 — 2초부터 52.338초 동안이 그 뒤에 **표본까지 같게** 되풀이된다(2 ~ 16초 어디서 재도 상관
  1.000). 그래서 4초부터 52.3378초를 고리로, 끝 뒤 0.5초를 처음에 같은 힘으로 겹친다(같은 표본끼리라 이음매가 없다 — `make_audio.py`의 새
  `("xfade", …)`). 파일 끝(80.4초)은 마디의 한가운데라 파일 전체를 돌리면 1.6초를 건너뛴다 — 그래서 통째로 쓰지 않았다. 버린 것은 곡에 없던 것이
  아니다(80초 안의 나머지는 같은 마디의 되풀이).
- **Harp**(54.9초): 페이지의 이름대로 고리 — 끝이 0으로 잦아들지 않고 처음으로 잇는다. 그대로(앞뒤 5ms만 내린다 · 첫 30ms가 빈 곳).
- **Regret**: 0303 그대로(다시 만들어도 바이트가 같다 — 이름만 바꿨다).

## 차례
- **바퀴**(`music::Rotation` — 순수, 시험 넷): 넷을 고르게 섞어(Fisher–Yates · xorshift32 — `music::deal`) 그 차례로 **화로에 들 때마다 하나씩**,
  다 돌면 다시 섞는다. **새 바퀴의 첫 곡은 지난 바퀴의 끝 곡이 아니다**(같으면 남은 셋 가운데 하나와 바꾼다) — 그래서 같은 곡이 연달아 나지 않고,
  네 번 들르면 넷을 다 듣는다. 사장의 "랜덤 하던 순차적으로 틀던" 둘을 겹쳤다: 바퀴 안은 순서대로, 바퀴마다 섞는다.
- **들름**: 화로 창(화로가 연 탭 어느 것이든)이 닫혀 있다가 열리는 순간(`Rotation::visit` — 앱이 프레임마다 묻는다). 창이 열려 있는 동안 탭을
  오가도 같은 곡이 고리로 돈다. 창을 닫으면 곡이 내려가고(0296 그대로 1.2초) 다음 들름에 다음 곡.
- **씨앗**: 앱이 켜질 때의 벽시계(`miniquad::date::now` — 그리기의 무작위인 카메라 흔들림은 `macroquad::rand`인데 씨앗을 주지 않아 켤 때마다 같은
  차례가 된다, 그래서 따로). 로직의 난수와 따로라 골든 · 시나리오 · 이펙트 트레이스는 그대로다.
- **기억**: 앱의 그 판 동안만(`Heard::hearths`) — 기록 · prefs에 칸을 만들지 않았다. 앱을 다시 켜면 새로 섞는다.
- **화롯불**: 넷 어느 곡이든 화로 창이 열리면 화롯불이 가득(`fire = 1`) 그 밑에, 곡은 낮추지 않는다(0303 그대로 — 시험 `every_hearth_piece_plays_over_a_full_fire`).

## 한 번에 하나만 풀어 쥔다
화로 곡은 하나가 16~20MB다. 플레이어(`music::player`)가 **다른 화로 곡이 풀려 있거나 푸는 중이면 다음 화로 곡을 읽지 않는다** — 창을 닫자마자 다시
열면 앞 곡이 다 내려가 놓인 뒤(가장 길게 1.2초) 다음 곡을 읽는다(그동안은 화롯불만). 못 읽은 곡은 쥔 것이 없어 세지 않는다. 화로 곡은 미리 읽지
않는다(`Warm` 그대로). 헤드리스 `audio.js`가 50ms마다 재어 "가장 많을 때 하나"를 본다.

## 크레딧(CC BY 셋 더 — 0303의 세 곳)
`make_audio.py`의 `credit=` 한 곳 → 설정 "만든 이들"(ko · en의 `set_credits_d` — 줄마다 한 문단) · `assets/LICENSES.md` · `THIRD_PARTY_LICENSES.txt`
(`tools/licenses.py`). 시험 `every_cc_by_credit_is_in_the_credits_and_the_licence_table`은 일곱(0303 넷 + 셋)을 센다. 글은 모두 ASCII(글꼴 서브셋 그대로).
- `"A Warm Fireplace" from "Snowy Cozyness (Calm Piano/Guitar)" by MouthlessGames, CC BY 3.0, https://opengameart.org/content/snowy-cozyness-calm-pianoguitar (cut to a loop, loudness matched)`
  — 페이지에 정한 문구가 없다(CC BY의 기본 꼴 — 제목 · 작가 · 라이선스 · 주소 · 바꾼 것). 묶음 세 곡 가운데 둘째 듣기에서 들려 드린 것은 첫 곡이었다
  (듣기 페이지의 메모 "묶음의 다른 두 곡은 원본만 받아 두었다").
- `"Soft Mysterious Harp Loop" by VWolfdog, CC BY 3.0, https://opengameart.org/content/soft-mysterious-harp-loop (loudness matched)`
  — 작가가 페이지 댓글(2016-12-24)에서 "VWolfdog" 또는 "Jordy Hake"로 적어 달라고 했다 — 페이지의 이름 쪽.
- `'Midvinter' by Scott Buckley - released under CC-BY 4.0. www.scottbuckley.com.au (first passage cut to a loop, loudness matched)`
  — 곡 페이지의 "Attribution format:" 그대로 + 바꾼 것(0303의 꼴 — CC BY 4.0은 바꾼 것을 밝힌다).
- `make_audio.py check`(2026-12-04): OpenGameArt 둘은 라이선스 칸이 "CC-BY 3.0" 하나뿐 · 받는 주소가 페이지에 있다. Scott Buckley는 곳(site)을
  더했다 — 곡 페이지의 "Creative Commons Attribution 4.0 International License" 줄 · `<pre>`의 표기 줄(크레딧이 그 줄로 시작하는지) · MP3 단추의 주소.

## 바뀐 곳
- `tools/audio/make_audio.py`: `SOURCES` 셋(`snowy` · `harp` · `midvinter`), `MUSIC`의 화로 넷(`hearth_*`)과 고리의 꼴 넷(True · False ·
  `("xfade", …)` · `("phrase", …)`), `loop_of`가 스테레오도, `check`의 `scottbuckley`, `ALTERNATES`에서 화로 셋을 뺌.
- `src/music.rs`: `Track::Hearth(Hearth)` · `Hearth`(넷) · `Rotation` · `deal` · `Slot::Hearth(Hearth)` · `Listen::hearth: Option<Hearth>` ·
  `Track::hearth`. `ALL` 15 → 18. `src/music/player.rs`: 화로 곡은 한 번에 하나(`request` · `holds_hearth`), 알림의 비트 칸 u16 → u32.
- `src/app/audio.rs`(`hearth_open` · 프레임마다 `Rotation::visit`) · `src/app/mod.rs`(`Heard::hearths` — 씨앗).
- `src/i18n/{ko,en}.rs`(`set_credits_d` 세 줄) · `i18n/mod.rs`(시험의 수) · `assets/LICENSES.md` · `assets/THIRD_PARTY_LICENSES.txt`.
- `tools/test/audio.js`: 화로에 세 번(둘째는 닫자마자) — 들를 때마다 앞과 다른 곡 · 화롯불 가득 · 열려 있는 동안 같은 곡 · 풀린 화로 곡은 늘 하나 ·
  닫으면 놓는다.
- cue 스냅숏 · 골든 · 시나리오 · 이펙트 트레이스 · 고정값은 그대로다(곡은 사건이 아니다 — 월드는 바뀌지 않았다).

## 확인한 것(2026-12-04)
- `cargo test`(1209 통과 — 새 시험 넷 `each_round_of_hearth_visits_plays_all_four_once` · `the_same_hearth_piece_never_plays_twice_in_a_row` ·
  `the_hearth_order_is_shuffled_by_the_seed_and_repeats_with_it` · `every_hearth_piece_plays_over_a_full_fire`, `text_fit` 그대로) · fmt ·
  clippy(wasm 둘 · Android 둘 · Windows · macOS · iOS) · wasm 빌드(개발판 13,535,423 B — 0303의 13,530,915 B보다 +4,508 B, 곡은 wasm에 들지 않는다).
- 헤드리스 `shot` · `touch` · `pwa` · `save` · `hearth`(ko · en) · `audio` 차례로 통과. `audio`: 세 번 들른 곡 `hearth_snow` → `hearth_regret` →
  `hearth_harp`(둘째는 닫자마자 다시 열었다), 화롯불 가득, 풀린 화로 곡은 가장 많을 때 하나.
- 설정 → "만든 이들"(ko · en)을 헤드리스로 끝까지 굴려 찍었다 — 마지막 줄(Midvinter)까지 보이고 글꼴 빈 칸 · `ui::check` 없음.

## 확인하지 못한 것
- **들리는 것** — 체크리스트 151. 특히 Midvinter의 이음(앞 박의 울림을 0.25초에 내리고 첫 음으로), 하프의 이음(원본 그대로), 넷의 크기가 서로
  맞는지(LUFS는 같다 — 귀로는 모른다), 피아노 · 기타 · 하프가 화롯불 위에서 어울리는지.
- 네이티브에서 실제로 나는 소리(세션에 소리 장치가 없다). 네이티브 바이너리 크기는 셈이다(ogg 바이트의 합).

## 출처
- 사장 2026-12-04의 말(위). 둘째 듣기의 답(2026-12-02 — R2-H-1 · 4 · 6 · 8 모두 "좋다", 메모 없음).
- 출처 페이지: `assets/LICENSES.md`의 `music/hearth_*` 줄(2026-12-04에 받고 다시 열어 읽었다).
