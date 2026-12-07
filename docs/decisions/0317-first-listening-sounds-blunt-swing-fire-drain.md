# 0317 — 첫 듣기에서 "좋다"를 받고도 짓지 않았던 소리: 뭉툭한 맞힘 · 휘두름 · 불 · 흡수

- 날짜: 2026-12-07
- 상태: 채택(개발판 — 귀의 판정 전, 체크리스트 163). 들어간 것: **녹음 효과음 여섯 이름(파일 열넷)** — `blunt_hit` · `swing` · `swing_heavy` ·
  `fire` · `ignite` · `drain`. 옛 휘두름 `swing_0.wav`는 빠졌다.
- 바탕: 0296(첫 듣기 — 사장의 답 2026-12-01, 9절 "다음 일"), 0303(둘째 묶음 — 녹음 효과음을 넣는 길: `make_audio.py` `SFX` · 크기 맞추기 ·
  `sfx.rs` `FILES` + `clip!` · `CueCtx::edge` · 스냅숏 · LICENSES), KB `guides/game-audio-without-a-composer.md` ·
  `reference/assets/free-game-audio-sources.md` · `reference/macroquad/audio.md`

**Claude는 소리를 듣지 못한다.** 아래의 "왜"는 사장의 판정(묶음마다 "좋다")과 숫자(어택 · 길이 · 대역 · 크기 · 봉우리가 깎였나)에서 왔다.
묶음 안에서 무엇을 골랐는지는 듣지 않고 고른 것이다 — 체크리스트 163.

## 왜 지금
0296 9절은 S1(무기 타격) · S2(속성의 소리)의 "좋다"를 다음 일로 남겼고, 0303은 둘째 듣기의 답만 지으면서 "셋째 듣기로 넘기는 빈 자리"에
**뭉툭한 맞힘과 휘두름은 "후보가 없었다"**, 불은 "1차의 CC0 불 후보가 아직 지어지지 않았다"고 적었다. 앞의 것은 틀렸다 — 첫 듣기에서 S1-4 ·
S1-5 · S1-8(둔기)과 S1-6(휘두름)이 이미 "좋다"였다. 그 넷과 불 둘(S2-4 · S2-5) · 흡수(S2-7)를 이번에 지었다.

## 라이선스 — 2026-12-07에 페이지를 다시 열어 읽었다
| 후보(0296) | 페이지 | 라이선스 칸 | 실었나 |
|---|---|---|---|
| S1-4 37 hits/punches — Independent.nu | https://opengameart.org/content/37-hitspunches | CC0 하나 | 실음 |
| S1-5 10 Impact/Shield Blocks — StarNinjas | https://opengameart.org/content/10-impactshield-blocks | CC0 하나 | 실음 |
| S1-6 Swishes Sound Pack — artisticdude | https://opengameart.org/content/swishes-sound-pack | CC0 하나 | 실음 |
| S1-8 Kenney impact-sounds — Kenney | https://kenney.nl/assets/impact-sounds | 페이지 "CC0" | **싣지 않음** — 받기 단추가 그때마다 서명한 주소를 낸다(0296 6절과 같다: 표의 주소로 다시 받을 수 없다). OpenGameArt에 같은 묶음의 페이지도 찾지 못했다 |
| S2-4 Catching fire — themightyglider | https://opengameart.org/content/catching-fire | CC0 하나 | 실음(페이지의 글: freesound의 qubodup 녹음 159725에서 만든 것) |
| S2-5 Flare ignition — qubodup | https://opengameart.org/content/flare-ignition | CC0 하나 | 실음 |
| S2-7 Energy Drain — qubodup | https://opengameart.org/content/energy-drain | CC0 하나 | 실음 — **묶음 안의 `license.txt`는 CC BY-SA 3.0**이지만 페이지의 글이 "2024-06-23: terms changed to CC0. Restrictions in the 7z file can be ignored."라 적고 라이선스 칸도 CC0 하나뿐이다. 작가가 바꾼 페이지를 따랐다(LICENSES 줄에 그대로 적었다) |

`make_audio.py check`(여섯 곳 `ok` — 라이선스 칸이 CC0 하나뿐 · 받는 주소가 페이지에 있다). 모두 CC0라 크레딧 의무가 없다 — 크레딧 화면은 그대로,
`assets/LICENSES.md`에 출처 줄 여섯(작가 · 페이지 · 파일 · 확인한 날). `tools/licenses.py`를 돌렸다(`THIRD_PARTY_LICENSES.txt`는 바뀌지 않았다 —
CC BY 줄만 옮긴다).

## 무엇이 어디로
| 자리(사건 → 소리 이름) | 전에 | 파일(변형) | 후보 |
|---|---|---|---|
| 뭉툭한 것(망치 · 지팡이 · 완드 · 맨손 · 빈손)을 든 손의 맞힘(`Hit` · `Crit` · `Smash` · `Break` — `Edge::Blunt`) | 옛 맞힘 `Hit` | `blunt_hit` ×6 — 주먹 다섯(hit09 · 10 · 11 · 14 · 31) + 판지를 친 탁 하나(impact.9) | S1-4 · S1-5 |
| 평타의 휘두름(`Swing`) — 가벼운 무기(한손검 · 창 · 쌍단검 · 낫 · 지팡이 · 완드 · 활 · 쇠뇌 · 맨손 · 빈손) | 옛 `swing_0.wav`(같은 작가의 RPG Sound Pack) | `swing` ×3 — 가벼운 휙 10 · 11 · 13 | S1-6 |
| 평타의 휘두름 — 무거운 무기(대검 · 망치) | 같음 | `swing_heavy` ×2 — 무거운 휙 4 · 9 | S1-6 |
| 그 밖의 휘두름(던지는 RB 다섯 꼴 · 휘돌이 · 장대 휩쓸기 등 스킬 · 되돎 · 덫 놓기 · 칼바람 · 그림자 습격 · 상처 타입) | 옛 `swing_0.wav` | `swing`(가벼운 휙) — 무게를 보지 않는다 | S1-6 |
| 불이 붙음: 화상(`Ail` Ember) · 잔불 흩기 · 불길의 판정(`Skill`) · 불티 등 놓인 것의 고동(`FieldPulse` — 서리 · 뿌리 · 흡수 밖) | 잔불 줍기 소리(`Ember` — 보석 줍는 '찡') | `fire` ×1 | S2-4 |
| 불을 댕김: 불씨 스킬 다섯의 시동(`SkillStart` 잔불 흩기 · 불길 · 불씨 내리꽂기 · 불씨 휩쓸기 · 심지 볼트) | 잔불 줍기 소리 | `ignite` ×1 | S2-5 |
| 흡수: 체력이 돌아옴(`Drain`) · 흡수 타입이 가득(`Ail` Drain) · 흡수 마당의 고동(`FieldPulse` Drain) | 합성 '오르는 음'(0278) · 한 모금(`Gulp`) · 잔불 줍기 소리 | `drain` ×1(앞 0.7초) | S2-7 |

**잔불 줍기(`Event::Ember` · 상자 · 아이템 줍기)는 그대로**다 — 불과 줍기가 한 소리(`Id::Ember`)를 나눠 쓰던 것을 갈랐다(`Id::Fire` · `Id::Ignite`).
줍기 · UI는 S6의 일이다. 뭉툭한 맞힘 밑의 둔한 `Thwack`은 그대로 깔린다(세 맞힘과 같다 — `App::world_sounds`). 터짐 · 큰 기술의 끝 · 스킬의 타
(후려치기 · 못 박기 · 손바닥 치기 등)는 0303처럼 옛 맞힘 그대로다.

**휘두름의 무게**: 묶음이 "가벼운 넷 · 무거운 아홉"으로 나뉘어 있고, 앱은 이미 쥔 무기의 종류를 `CueCtx`에 채운다(0303 `edge`). 그래서
`CueCtx::heft`(`Heft::of(Class)` — 와일드카드 없는 match: 대검 · 망치 = 무거움, 나머지 = 가벼움)를 하나 더하고 **평타의 `Event::Swing`만** 무게를
본다(`Heft::swing`). 스킬 · 던짐의 휘두름은 `Swing` 그대로(그 자리는 스킬의 정체성 표라 무기를 모른다). 사건에 무기를 싣지 않았다 — 골든 그대로.
낫 · 창 · 지팡이를 무겁게 둘지는 귀의 판정(163-2).

**흡수가 쉬는 간격** `DRAIN_GAP` 0.25 → **0.5초**: 녹음이 0.7초라 떼를 치는 동안 0.25초마다 나면 셋이 겹친다 — 겹쳐도 둘까지. 소리만의 간격이다.
흡수의 합성음은 `SYNTHS`에서 빠졌다(24 → 23).

## 묶음 안에서 무엇을 골랐나(듣지 않고 — 숫자로)
- **주먹(37 hits)**: 37 가운데 **19~25 · 33~37은 원본의 봉우리가 깎였다**(−1dBFS 근처에 평평한 꼭대기가 수백 표본) — 뺐다. 남은 것에서 어택이
  빠르고(봉우리까지 9~21ms) · 300Hz 위가 넉넉하고(0.29~0.45) · 맞힘의 크기까지 1.5dB 안으로 올라오는 다섯. 낮게 둥 하는 것(hit28 — 300Hz 위 0.18)은
  밑에 깔리는 `Thwack`과 겹치고 3dB 모자라 뺐다.
- **판지 탁(10 Impact)**: 어택 1~3ms의 짧은 탁(30~70ms에 잦아든다). 열 가운데 리미터 6dB로 맞힘에 가장 가까이 오는 impact.9(−2.4dB) 하나만 —
  나머지는 3.4~10dB 모자라 한 이름의 변형을 모두 끌어내린다(처음 고른 impact.6을 넣으니 여섯 모두가 6dB 작아졌다).
- **휘두름(Swishes)**: 가벼운 넷(10~13 — 무게 중심 590~620Hz, 300Hz 위 0.99~1.00) 가운데 **12는 구르기 `dodge_0.wav`와 같은 파일**이다(nail이 고른
  것 — 상관 1.000) — 휘두름이 구르기와 똑같이 들리지 않게 뺐다. 무거운 아홉(무게 중심 200~300Hz)은 **일곱이 300Hz 위 0.01~0.07**(폰 스피커에서 거의
  안 들린다) — 남는 둘(4 · 9 — 0.38 · 0.35)만 실었다. 그래서 무거운 휙은 변형이 둘이다(번갈아 난다). 모든 파일이 3kHz 위가 없다(묶음이 그렇다).
- **불**: Catching fire는 0.45초 한 번의 '확'(어택 150ms) — 붙는 순간. Flare ignition은 0.9초 동안 부풀어 오르는 성냥 불꽃(밝다) — 댕기는 순간.
  한 파일씩이라 변형은 하나씩.
- **흡수**: Energy Drain은 2.6초 동안 잦아드는 빨아들임 — 떼에서 잦게 나므로 가장 큰 앞 0.7초만(끝 0.3초를 줄였다).

## 크기(0303의 길 그대로)
50ms 창의 K 가중 크기가 가장 큰 곳을 옛 맞힘(`enemy_hit_*.wav` — −8.2dB)에 맞추고, 봉우리 −1dBFS · 리미터 6dB까지, 한 이름의 변형은 가장 작은 것에.
| 이름 | 만든 크기(맞힘보다) | `FILES` 크기 칸 | 들리는 크기(옛 맞힘 0.6보다) | 300Hz 위 |
|---|---|---|---|---|
| `blunt_hit` | −2.3dB(impact.9가 정함) | 0.8 | +0.2dB — 옛 맞힘과 같게 | 0.29 · 0.31 · 0.44 · 0.45 · 0.29 · 0.82 |
| `swing` | −4.4dB(swish-10) | 0.38 | −8.4dB — 옛 휘두름(0.45 · −8.5dB)과 같게 | 0.99 · 0.99 · 1.00 |
| `swing_heavy` | −1.3dB | 0.3 | −7.3dB — 가벼운 것보다 1dB 크게 | 0.38 · 0.35 |
| `fire` | −1.9dB | 0.45 | −4.4dB(전에 불 자리에서 나던 줍기 소리는 −10.4dB) | **0.10 ⚠ 폰 스피커에서 약하다** |
| `ignite` | −2.7dB | 0.45 | −5.2dB | 0.86 |
| `drain` | −1.5dB | 0.3 | −7.5dB(잦아서 작게 — 옛 합성 흡수와 같은 칸) | 0.72 |

**폰 경고 하나**: `fire`(확 붙는 불)는 무게가 200Hz 아래에 있어(300Hz 위 0.10) 폰 · 핸드헬드 스피커에서는 거의 안 들릴 수 있다 — 163-4.

## 크기(잰 것)
| | 앞(2c35a9b) | 뒤 |
|---|---|---|
| 웹 wasm(개발판 빌드) | 13,617,432 B(gzip 6,748,925) | 13,660,373 B — **+42,941 B**(gzip 6,781,881, +32,956). 새 mp3 열넷 55,369 B − 옛 `swing_0.wav` 8,986 B |
| 네이티브 바이너리(셈 — 빌드하지 않았다) | — | **+92,636 B**: 새 ogg 열넷 101,622 − `swing_0.wav` 8,986 |
| `make_audio.py report` | 효과음 ogg 0.58MB / mp3 0.44MB — 40개 | ogg **0.67MB** / mp3 **0.49MB** — 54개(예산 1.5MB) |

풀린 효과음은 새 것 합 3.9초(모노 f32 약 0.7MB)를 더 쥔다.

## 사건 표 스냅숏(`cue_snapshot.txt`)
`CUE_WRITE=1`로 다시 썼다 — **소리 칸만 77줄**, 흔들림 · 킥 · 줌 · 카메라는 한 줄도 바뀌지 않았다(바뀐 줄을 짝지어 소리 칸을 지우면 같다).
맥락 넷에 무게를 줬다(이음 1 = 무거움(대검), 나머지 가벼움 — 줄의 꼴은 그대로).
| 사건 | 전에 → 뒤 | 줄 |
|---|---|---|
| `SkillStart`(불씨 다섯) | `Ember` → `Ignite` | 20 |
| `FieldPulse`(서리 · 뿌리 · 흡수 밖) | `Ember` → `Fire` | 28 |
| `FieldPulse` Drain | `Ember` → `Drain` | 4 |
| `Ail` Ember | `Ember` → `Fire` | 8 |
| `Ail` Drain | `Gulp` → `Drain` | 4 |
| `Skill`(잔불 흩기 · 불길) | `Ember` → `Fire` | 8 |
| `Hit` · `Crit` · `Smash` · `Break`(뭉툭 — 이음 0) | `Hit` → `BluntHit` | 4 |
| `Swing`(무거움 — 이음 1) | `Swing` → `SwingHeavy` | 1 |

`golden_traces` · `scenario_traces` · `fx_traces` · 고정값은 그대로다(사건 · 월드 · 이펙트를 고치지 않았다). 시험: `hits_sound_like_the_held_edge`(뭉툭 =
`BluntHit`), 새 `swings_sound_like_the_held_weight`, `recorded_clips_are_the_files_the_table_names_and_nothing_else`(새 파일 열넷 · 옛 `swing_0.wav`가
남지 않았다), `the_five_new_cues_sound_apart`(흡수는 녹음이라 넷만).

## 확인하지 못한 것
- **들리는 것 전부** — 체크리스트 163. 특히 가벼운 휘두름이 구르기(같은 묶음의 swish-12)와 너무 닮게 들리나(파일은 다르지만 결이 같다 — 상관 0.50~0.69),
  주먹 · 판지 탁이 망치 · 지팡이에 맞나(묶음은 주먹과 판지다), 불의 폰 경고.
- Kenney impact-sounds(S1-8)는 받지 못했다 — 사장이 묶음을 손으로 받아 주면 `SFX`의 `blunt_hit`에 줄을 더할 수 있다(그때는 표로 다시 만들 수 없다는
  0296의 규칙을 다시 정해야 한다).
- 네이티브에서 실제로 나는 소리(세션에 소리 장치가 없다), 네이티브 바이너리 크기는 셈이다.

## 다음(이번에 짓지 않은 첫 듣기의 "좋다")
0296 9절 그대로 — 이번에는 S1 · S2만 지었다.
- **발소리 · 착지 S3**(다섯 다 좋다 — TinyWorlds · Fantozzi · Kenney 50 RPG · MentalSanityOff · Kenney impact-sounds).
- **적의 소리 S4**(다섯 다 좋다 — Independent.nu 35 wooden cracks · rubberduck 80 creature SFX 둘 · Ogrebane Monster Sound Pack · trazzz123 Deep Monster Roar).
- **세계의 물건 S5**(좋다: Stone Door · Moving Boulder · 10 Clicks and Switches · 100 metal and wood SFX · Kenney rpg-audio · minecart.wav(freesound)).
- **UI S6**(셋 다 좋다 — Chimey UI Sounds · 7 Assorted Sound Effects · UI Sound Effects(Robin Lamb)) — 잔불 줍기 소리도 여기서.
- S1-7 · S1-10 · S1-11(활)은 0303에서 USC 화살로 채웠다. S2-2(얼음 Freeze Spell)는 0303의 얼음 칸이 찼다.
- 종 · 땅울림을 빌려 쓰는 자리 · `CartWarn` · 회복 · 얼음의 다른 결 · 종지기의 종은 다른 일이 새 후보를 모은다(이번에 손대지 않았다).

## 출처
- 사장의 첫 듣기 답(2026-12-01 — 0296 표), 페이지 여섯(2026-12-07에 받고 다시 열어 읽었다 — `assets/LICENSES.md`의 0317 줄).
- 코드: `tools/audio/make_audio.py`(`SOURCES` · `SFX`) · `src/sfx.rs` · `src/app/cue.rs` · `src/app/play.rs`.
