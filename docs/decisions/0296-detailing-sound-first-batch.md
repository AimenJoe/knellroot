# 0296 — 디테일링의 소리 첫 묶음: 사장의 판정 · 소리 파이프라인 · 음악과 지역 환경음

- 날짜: 2026-12-02
- 상태: 채택(개발판 — 귀의 판정 전, 체크리스트 143). 게임에 들어간 것은 **곡 셋 · 짧은 곡 넷 · 환경음 여섯**, 효과음은 그대로다(다음 묶음)
- 바탕: 제안 0295(후보 102줄 · 넣는 길 · 사장에게 묻는 것 — 체크리스트 142), 사장의 듣기 페이지 답(2026-12-01), 첫 게임 nail의
  `tools/audio/make_audio.py` · `src/music.rs`(0234 · 0235 R19~R21), KB `reference/macroquad/audio.md` · `guides/game-audio-without-a-composer.md`,
  쉬는 동안의 몫 0292 · 0294, 숨은 탭의 소리 0257

**Claude는 소리를 듣지 못한다.** 이 문서의 "왜"는 사장의 판정과 숫자(길이 · LUFS · 대역 · 어택의 빽빽함 · 이음매)에서 왔다. 곡이 자리에 맞는지,
고리의 이음매가 들리는지, 섞임이 맞는지는 사장의 귀가 정한다(체크리스트 143).

## 사장의 말(그대로)
듣기 페이지의 답(2026-12-01). 고른 보기와 메모를 그대로 옮긴다 — 번호는 체크리스트 142.

| # | 물음 | 사장이 고른 것 | 메모(그대로) |
|---|---|---|---|
| 142-1 | 음악을 얼마나 넣을까 | **지역은 환경음만, 곡은 타이틀 · 화로 · 문지기 싸움에만** | — |
| 142-2 | 지역에 곡을 넣는다면 어떤 결 | **낮은 드론 · 앰비언트** | — |
| 142-3a | 문지기 싸움 곡의 결 | **크고 다급한 관현악** | — |
| 142-3b | 문지기 곡은 몇 곡 | **문지기 넷이 한 곡 + 2단계 곡** | "페이즈 마다 다른곡" |
| 142-4a | 종소리 | **녹음된 종으로 바꾼다** | — |
| 142-4b | 종소리를 어디에 | **박자 · 길 안내 · 종지기에만 남긴다** | — |
| 142-5 | 첫 게임(Naïl)의 곡과 소리를 다시 써도 되나 | **쓰지 않는다 (새 것만)** | "오작 특별한 경우에만 쓴다" |
| 142-6 | 라이선스는 어디까지 | **CC-BY도 받는다 (크레딧 화면이 필요)** | "나일은 어떻게 했는지 확인해줘" |
| 142-7a | freesound 원본을 사장 계정으로 받아 줄 수 있나 | 고르지 않음 | "Freesound 밖애 없어? 음원 받을곳 찾으서 kb 업데이트 해야겠네" |
| 142-7b | 유료 팩은 쓰지 않는 것이 맞나 | **맞다 — 쓰지 않는다** | — |
| 142-8 | 합성 소리를 먼저 만들어 파일 후보와 나란히 들을까 | **합성을 먼저 만들어 같이 듣는다** | — |
| 142-9 | 설정에 "음악 크기"를 따로 둘까 | **둔다** | — |
| 142-10 | 작업 차례가 맞나 | **맞다** | — |
| 142-free | 그 밖에(자유롭게) | 답 없음 | — |

### 후보마다의 판정(142-11 — 모든 후보)
후보마다 메모는 없었다(좋다 / 아니다만). 주소는 0295 3절의 표와 같다.

| 칸 | 번호 | 판정 | 후보 — 작가 |
|---|---|---|---|
| A1 성소 환경음 | A1-1 | 좋다 | Loopable Dungeon Ambience — JaggedStone |
| | A1-2 | 좋다 | wind1 — Luke.RUSTLTD |
| | A1-3 | 좋다 | Dark Ambiences — Ogrebane |
| A2 숲 환경음 | A2-1 | 좋다 | Ambient Bird Sounds — isaiah658 |
| | A2-2 | 좋다 | Crickets Ambient Noise - loopable — Wolfgang_ |
| | A2-3 | **아니다** | Tree Creaking — AntumDeluge |
| A3 마을 환경음 | A3-1 | 좋다 | wind whoosh loop — SketchMan3 |
| | A3-2 | 좋다 | 20 Rustles of dry leaves — qubodup |
| A4 정원 환경음 | A4-1 | 좋다 | Dripping water loop — Independent.nu |
| | A4-2 | 좋다 | Swamp Environment Audio — LokiF |
| | A4-3 | **아니다** | 30 CC0 SFX loops — rubberduck |
| A5 갱도 환경음 | A5-1 | **아니다** | Chain winch sounds — bart |
| | A5-2 | 좋다 | Steam boiler sound loop — bart |
| | A5-3 | 좋다 | Mechanical Sounds — BMacZero |
| | A5-4 | 좋다 | rumble fx — cinameng |
| | A5-5 | 좋다 | Kenney impact-sounds(impactMining) — Kenney |
| A6 화롯불 | A6-1 | 좋다 | Fireplace Sound loop — PagDev |
| | A6-2 | 좋다 | Fire Crackling — AntumDeluge |
| M1 타이틀 곡 | M1-1 | **아니다** | Moonlit Lullaby for the Lost — Tsorthan Grove |
| | M1-2 | 좋다 | Cathedral in the forest (ambient loop) — congusbongus |
| | M1-3 | 좋다 | At the end of hope — Emma_MA |
| M9 화로 곡 | M9-1 | **아니다** | 4 Music Box Tracks — Aureolus_Omicron |
| | M9-2 | **아니다** | Heavenly Loop — isaiah658 |
| | M9-3 | **아니다** | A Place I Call Home — Tsorthan Grove |
| | M9-4 | **아니다** | Yellow Flowers and Tall Mossy Trees — Écrivain |
| M7 문지기 싸움 곡 | M7-1 | **아니다** | Great Labyrinth(Orchestral dungeon music) — MintoDog |
| | M7-2 | **아니다** | Determined Pursuit (epic orchestra loop) — Emma_MA |
| | M7-3 | **아니다** | Swordfight III — Kistol |
| | M7-4 | 좋다 | Battle Theme — Wolfgang_ |
| | M7-5 | **아니다** | Hard Boss Battle 1 — MintoDog |
| | M7-6 | 좋다 | JRPG Pack 3 Evil(Evil1 · Evil2 · Evil5) — SubspaceAudio |
| S1 무기 타격 | S1-1 | 좋다 | 날 · 20 Sword Sound Effects (Attacks and Clashes) — StarNinjas |
| | S1-2 | **아니다** | 날 · Fantasy Sound Effects (Tinysized SFX) — Vehicle |
| | S1-3 | **아니다** | 날 · 80 CC0 RPG SFX — rubberduck |
| | S1-4 | 좋다 | 둔기 · 37 hits/punches — Independent.nu |
| | S1-5 | 좋다 | 둔기 · 10 Impact/Shield Blocks — StarNinjas |
| | S1-6 | 좋다 | 휘두름 · Swishes Sound Pack — artisticdude |
| | S1-7 | 좋다 | 활 · Fantasy Weapons and Apparel SFX Library — Vehicle |
| | S1-8 | 좋다 | 둔기 · Kenney impact-sounds — Kenney |
| | S1-9 | **아니다** | 날 · Kenney rpg-audio — Kenney |
| | S1-10 | 좋다 | 활 · Arrow Loose and Flyby — saturdaysoundguy(freesound) |
| | S1-11 | 좋다 | 활 · Bow Release Hit — EminYILDIRIM(freesound) |
| | S1-12 | **아니다** | 활 · Bow Release (Bow and Arrow) 3 — Ali_6868(freesound) |
| S2 속성의 소리 | S2-1 | **아니다** | 마법 · Magic Spell SFX — JaggedStone |
| | S2-2 | 좋다 | 얼음 · Freeze Spell — artisticdude |
| | S2-3 | **아니다** | 얼음 · Ice breaking/shattering — IgnasD |
| | S2-4 | 좋다 | 불 · Catching fire — themightyglider |
| | S2-5 | 좋다 | 불 · Flare ignition — qubodup |
| | S2-6 | **아니다** | 뿌리 · Earth Element Magic Spell — qubodup |
| | S2-7 | 좋다 | 흡수 · Energy Drain — qubodup |
| | S2-8 | **아니다** | 회복 · Cure Magic — Someoneman |
| M2 숲 곡 | M2-1 | 좋다 | The Forest of No Memory — Tsorthan Grove |
| | M2-2 | **아니다** | Lanterns in the Hollowed Forest — Tsorthan Grove |
| | M2-3 | 좋다 | Forest Whisper Theme — CleytonKauffman |
| M3 성소 곡 | M3-1 | 좋다 | Shrine — yd |
| | M3-2 | **아니다** | Ancient Temple — Umplix |
| | M3-3 | 좋다 | Background Drones Vol 1 — Tsorthan Grove |
| M4 마을 곡 | M4-1 | **아니다** | Village Ruins — isaiah658 |
| | M4-2 | **아니다** | EmptyCity: Background Music — yd |
| | M4-3 | 좋다 | Sad RPG Theme - Lonely Village — Eldritch Grim |
| M5 정원 곡 | M5-1 | 좋다 | Lush, Mossy Grotto — Tarush Singhal |
| | M5-2 | **아니다** | Underwater Theme — CleytonKauffman |
| | M5-3 | 좋다 | Deep Humidity — TinyWorlds |
| | M5-4 | 좋다 | Dryad's Dream — Tsorthan Grove |
| M6 갱도 곡 | M6-1 | 좋다 | Factory ambiance — yd |
| | M6-2 | **아니다** | Abandoned Steel Mill — Spring Spring |
| | M6-3 | 좋다 | Narrow Corridors — TinyWorlds |
| | M6-4 | **아니다** | The Deeper Caverns — Tsorthan Grove |
| M10 짧은 곡 | M10-1 | 좋다 | Game Over Sad Short Music Clips — Robin Lamb |
| | M10-2 | **아니다** | Sad game over — Emma_MA |
| | M10-3 | **아니다** | Medieval: Defeat Theme — RandomMind |
| | M10-4 | **아니다** | Medieval: Victory Theme — RandomMind |
| | M10-5 | 좋다 | Dark Stinger 1 — Kresiek The Furry |
| | M10-6 | **아니다** | Kenney music-jingles — Kenney |
| S3 발소리 · 착지 | S3-1 | 좋다 | 발소리 · Different steps on wood, stone, leaves, gravel and mud — TinyWorlds |
| | S3-2 | 좋다 | 발소리 · Fantozzi's Footsteps (Grass/Sand & Stone) — Fantozzi |
| | S3-3 | 좋다 | 발소리 · 50 RPG sound effects — Kenney |
| | S3-4 | 좋다 | 착지 · Jump Landing Sound — MentalSanityOff |
| | S3-5 | 좋다 | 발소리 · Kenney impact-sounds — Kenney |
| S4 적의 소리 | S4-1 | 좋다 | 적 · 35 wooden cracks/hits/destructions — Independent.nu |
| | S4-2 | 좋다 | 적 · 80 CC0 creature SFX — rubberduck |
| | S4-3 | 좋다 | 적 · 80 CC0 creture SFX #2 — rubberduck |
| | S4-4 | 좋다 | 적 · Monster Sound Pack, Volume 1 — Ogrebane |
| | S4-5 | 좋다 | 보스 · CC0 Deep Monster Roar — trazzz123 |
| S5 세계의 물건 | S5-1 | 좋다 | 문 · Stone Door — bonebrah |
| | S5-2 | **아니다** | 문 · Earthquake and Open sesame — mieki256 |
| | S5-3 | 좋다 | 문 · Moving Boulder — themightyglider |
| | S5-4 | 좋다 | 레버 · 10 Clicks and Switches — StarNinjas |
| | S5-5 | 좋다 | 쇠 · 100 CC0 metal and wood SFX — rubberduck |
| | S5-6 | 좋다 | 레버 · Kenney rpg-audio — Kenney |
| | S5-7 | 좋다 | 수레 · minecart.wav — wmquincy101(freesound) |
| M8 사슴(필드 보스) 곡 | M8-1 | **아니다** | When the Shadows Gather — Tsorthan Grove |
| | M8-2 | 좋다 | Dark Intro — Nikke |
| | M8-3 | **아니다** | Inside the Overlords Domain — KarateStudios |
| S6 UI | S6-1 | 좋다 | UI · Chimey UI Sounds — MouseBYTE |
| | S6-2 | 좋다 | UI · 7 Assorted Sound Effects (Menu, Level Up) — Joth |
| | S6-3 | 좋다 | UI · UI Sound Effects (Button Clicks, User Feedback, Notifications) — Robin Lamb |
| S7 종 | S7-1 | 좋다 | 종 · Bell dings/chimes — PWL |
| | S7-2 | 좋다 | 종 · Kenney impact-sounds(impactBell) — Kenney |
| | S7-3 | 좋다 | 종 · Death Knell - Totenglocke — donStevo(freesound) |
| | S7-4 | **아니다** | 종 · G20-07-Church Bell.wav — craigsmith(freesound) |
| | S7-5 | 좋다 | 종 · BELL.wav — kgeshev(freesound) |

## 정한 것
### 1. 지역은 환경음만 — 곡은 타이틀 · 화로 · 문지기 싸움에만(142-1)
지역 다섯(서막의 숲 · 성소 · 마을 · 정원 · 갱도)은 곡 없이 저마다의 환경음 고리 하나. 지역 곡으로 "좋다"를 받은 것(M2-1 · M2-3 · M3-1 · M3-3 ·
M4-3 · M5-1 · M5-3 · M5-4 · M6-1 · M6-3)과 사슴 곡 M8-2는 **뒤를 위해 적어만 둔다** — 받지도 싣지도 않았다. 지역에 곡을 넣게 되면 결은 142-2의
"낮은 드론 · 앰비언트".

### 2. 문지기의 곡 — 넷이 같은 곡, 단계마다 다른 곡(142-3 · "페이즈 마다 다른곡")
| 단계 | 곡 | 잰 것(−15 LUFS로 맞춘 뒤) | 왜 |
|---|---|---|---|
| 1단계(`gate_one`) | **Battle Theme** — Wolfgang_ (M7-4) | 약 120 bpm · 밝기의 가운데 715Hz · 처음 10초 −25dB에서 −19dB로 올라간다 | 조용한 도입에서 쌓아 올리는 관현악 — 문지기가 깨어나는 장면 위에서 시작하기 좋다. 사장이 고른 결("크고 다급한 관현악")에 가장 가깝다 |
| 2단계(`gate_two`) | **JRPG Pack 3 Evil — "Evil1 - Ancient Evil Awakens"** — Juhani Junkala(SubspaceAudio) (M7-6) | 무게가 아래에(에너지의 80%가 300Hz 아래 · 밝기의 가운데 229Hz) · 첫 초부터 가득(처음 10초 −18dB) · 프레임마다의 변화량 111(1단계 96) | 도입이 없어 넘어가는 순간부터 가득 찬다 — 2단계로 넘어가는 교차(1.2초)가 "더 무거워졌다"로 들리게 |

"에너지"를 한 숫자로 가를 수는 없었다: 변화량 · 처음의 크기 · 낮은 대역의 무게는 Evil1이, 박자의 빠르기와 또렷한 어택(초당 1.3 대 0.3)은 Battle
Theme이 앞선다. 도입이 조용한 곡을 싸움의 시작에, 처음부터 가득한 곡을 넘어가는 순간에 둔 것이 고른 까닭이다. **귀로 들어 거꾸로가 맞으면
`src/music.rs` `Slot::track`의 두 줄을 바꾸면 된다**(파일은 그대로 — 143-5).

같은 묶음의 Evil2 · Evil5는 폰 스피커에서 약해(300Hz 위 0.08 · 0.07) 남겨 뒀다.

### 3. 타이틀 — Cathedral in the forest(M1-2), 대안은 At the end of hope(M1-3)
**Cathedral in the forest (ambient loop)** — congusbongus를 실었다. 까닭: ① 고리로 지은 곡이고 길다(137초 — 이음매 0.000, At the end of hope는
72초 고리라 타이틀에 머무르면 되풀이가 일찍 들린다) ② 잔잔하다(어택 초당 0.2 — 사장이 지역의 결로 고른 "낮은 드론 · 앰비언트" 쪽) ③ 낮지만 폰에서도
들린다(300Hz 위 0.42) ④ 이름과 글이 이 게임의 첫 두 곳(이름 없는 숲 · 침묵의 성소)과 닿는다. **At the end of hope** — Emma_MA는 대안으로
`make_audio.py`의 `ALTERNATES`에 적어 뒀다(바꾸려면 `MUSIC`의 한 줄).

### 4. 화로 — 곡 없음(M9 넷 다 "아니다"), 화롯불 소리만
화로 곡의 자리(`music::Slot::Hearth`)는 만들어 두고 비웠다 — 화로 창이 열리면 **다른 곡은 내려가고 화롯불만 가득** 들린다. 곡이 정해지면
`Slot::track`의 `Hearth => None`을 그 곡으로 바꾸는 한 줄(+ `Track`의 갈래 · `make_audio.py` `MUSIC` 한 줄 · LICENSES 한 줄)이면 화로 창에서 튼다
— 시험 `the_hearth_slot_takes_a_track_with_one_row_and_the_fire_burns_meanwhile`이 지금의 빈 자리를 적어 둔다. 화롯불(A6-1 바탕 + A6-2 타닥거림)은 불 붙은 화로에 가까울수록
크게(2.5m 안에서 가득 · 14m에서 0), 화로 창이 열려 있으면 가득.

### 5. 짧은 곡 — 쓰러짐 셋 · 문지기가 쓰러질 때 하나. 이김의 곡 · 등장의 곡은 없다
- **쓰러짐**: Game Over Sad Short Music Clips(M10-1)의 셋(`sadending1~3`, 10 · 11 · 13초)을 쓰러질 때마다 차례로. 쓰러지면 곡 · 환경음이 내려가고
  짧은 곡이 끝날 때까지(가장 길게 15초) 돌아오지 않는다.
- **문지기가 쓰러질 때**: Dark Stinger 1(M10-5) — 낮은 울림 하나. 문지기의 체력이 다해 심(`Phase::Core`)이 드러나는 틱에, 싸움 곡이 내려가면서.
- **이김의 곡은 없다**: M10-4(Victory Theme) · M10-6(Kenney jingles)이 "아니다"였다. 문지기를 끝낸 뒤에는 지금의 큰 종(합성)과 환경음만.
- **문지기 등장의 짧은 곡도 없다**: Dark Stinger 1은 등장 · 쓰러짐 가운데 **쓰러짐에만** 썼다 — 등장에는 이미 깨어남의 땅울림(합성 `Wake`)이 있고
  그 위에서 1단계 곡의 조용한 도입이 시작한다. 같은 울림을 두 번 쓰면 뜻이 흐려진다. 귀로 들어 등장이 허전하면 143-6에.

### 6. 지역 환경음 — "좋다"를 받은 A1~A6로 지은 고리 여섯
| 고리 | 길이 | 바탕(끝 → 처음을 교차로 이은 고리) | 흩은 조각 |
|---|---|---|---|
| `amb_sanctuary` 침묵의 성소 | 32.0초 | Loopable Dungeon Ambience(A1-1) + wind1(A1-2, −5dB) | Dark Ambiences(A1-3) ambience-1 · ambience-3 한 번씩 |
| `amb_forest` 이름 없는 숲(서막) | 33.6초 | Crickets Ambient Noise(A2-2) × 3 | Ambient Bird Sounds(A2-1) 한 번(낮게) |
| `amb_village` 떠난 마을 | 22.8초 | wind whoosh loop(A3-1) × 4(느리게 부풀렸다 줄인다) | 20 Rustles of dry leaves(A3-2) 다섯 번 |
| `amb_garden` 잔뿌리의 정원 | 39.6초 | Dripping water loop(A4-1) × 2 + Swamp Environment Audio(A4-2)의 한 구간 | — |
| `amb_workings` 멈추지 않는 갱도 | 43.8초 | Steam boiler sound loop(A5-2) × 2 | rumble fx(A5-4) 두 번 · Mechanical Sounds(A5-3) 여덟 번 |
| `amb_fire` 화롯불 | 29.0초 | Fireplace Sound loop(A6-1) | Fire Crackling(A6-2) 다섯 번 |

"아니다"였던 A2-3(나무 삐걱) · A4-3(SFX loops) · A5-1(사슬 윈치)은 쓰지 않았다. **A5-5 Kenney 곡괭이 소리는 "좋다"였지만 싣지 못했다**:
kenney.nl의 받기 단추는 그때마다 서명한 주소를 내줘 표의 주소로 다시 받을 수 없고(받으려면 Referer를 꾸며야 하는데, 세션의 권한 규칙이 막았다 —
돌아가지 않았다), 표로 다시 만들 수 없는 것은 싣지 않는다는 규칙을 지켰다. 사장이 묶음을 손으로 받아 주면 `AMB["amb_workings"]`의 `at`에 두 줄이다.

**첫 게임과 겹치는 원본 셋(142-5 "쓰지 않는다 — 오작 특별한 경우에만")**: 사장이 이번에 "좋다"를 준 A1-1 Loopable Dungeon Ambience ·
A4-1 Dripping water loop · A5-4 rumble fx는 **첫 게임(nail)의 환경음에도 쓰인 같은 페이지**다(nail `assets/LICENSES.md` — 옆 굴 물길 · 굴 · 깊은 곳).
듣기 페이지에서 사장이 그것을 알고 고른 것은 아니다. 이 게임에서는 다른 소리와 겹쳐 새 고리로 지었지만(성소 = 바람 · 어둠의 조각과, 정원 = 늪과,
갱도 = 보일러 · 쇠 소리와) 바탕이 같으니 **사장이 들어 보고 정한다**(143-2 — 빼려면 `AMB`의 그 줄을 지우고 `build`).

**합성 환경음(바람 + 먼 종)은 대신으로만** 남는다: 지역이 없는 곳(개발 아레나)과 지역의 고리를 읽지 못했을 때(웹에서 받기가 실패했을 때).

### 7. 설정 "음악 크기"(142-9)
설정 "소리 크기" 바로 아래에 "음악 크기"(0~100%, 10% 걸음 — 기본 70%). **곡과 짧은 곡**의 크기다 — 환경음 · 화롯불은 소리 크기를 따른다(0%면 음악
없이 주위 소리만). prefs **칸 42를 뒤에 하나**(+1로 적는다, 0 = 저장 전 = 기본값 — `MAGIC` 그대로, 옛 저장은 기본 크기로 읽힌다). 바꾸면 다음
프레임부터 그 크기로 들린다. 영어의 "Volume"은 "Sound volume"으로 고쳤다(둘이 나란해서).

### 8. 라이선스 — CC0 먼저. 첫 게임은 어떻게 했나(142-6 · "나일은 어떻게 했는지 확인해줘")
- **첫 게임(nail)은 CC0만 실었다**: Kenney의 묶음과 OpenGameArt의 CC0 곡 · 소리(`tools/audio/make_audio.py`의 표, 출처는 그 레포의
  `assets/LICENSES.md`) — 크레딧은 의무가 아니었고, 출처는 LICENSES 표와 PC 묶음의 고지 파일에 적었다. CC-BY 소리는 쓰지 않았다.
- **이번 묶음도 모두 CC0**(OpenGameArt 페이지의 라이선스 칸에 "CC0" **하나뿐**인 것만) — 크레딧 의무가 없다. 페이지의 부탁("You do not have to
  credit me." · "Attribution appreciated. :)")은 `assets/LICENSES.md`에 그대로 적었다.
- **앞으로의 선**(사장이 CC-BY를 받아들였다): **CC0가 먼저. CC-BY는 뚜렷이 더 나을 때만 — 그때는 크레딧 화면과 `assets/LICENSES.md`의 표기 줄이
  같은 커밋에 든다.** NC · ND · "개인용 무료" · 여러 라이선스가 걸린 페이지는 여전히 쓰지 않는다.
- **지금 게임에는 크레딧 · 고지 화면이 없다**(`src/`에 그런 장면이 없다 — 타이틀은 이어하기 · 시작하기 · 설정 · [개발] · [끝내기]). 고지는 레포의
  `assets/LICENSES.md`, PC 묶음에 실리는 `assets/THIRD_PARTY_LICENSES.txt`(`tools/licenses.py` — 이미 의무가 있는 Meshy 모델의 CC BY 4.0 줄이
  여기 있다), 소개 페이지의 한 줄뿐이다. CC-BY 소리를 처음 쓰는 날 화면을 만든다 — 그 전에 만들면 CC0 작가들의 이름도 고마움으로 적는다.

### 9. 이번 묶음에 넣지 않은 것(다음 — 사장의 판정은 위 표에 있다)
| 다음 일 | 사장의 판정 | 메모 |
|---|---|---|
| 무기 타격 세트 S1(날 · 둔기 · 휘두름 · 활) | 좋다: S1-1 · S1-4 · S1-5 · S1-6 · S1-7 · S1-8 · S1-10 · S1-11 | freesound 둘(S1-10 · S1-11)은 원본을 받을 길이 아직 없다 |
| 속성의 소리 S2 | 좋다: 얼음 S2-2 · 불 S2-4 · S2-5 · 흡수 S2-7. **마법 · 뿌리 · 회복은 "아니다"뿐** — 합성 또는 새 후보 | |
| 발소리 · 착지 S3 | 다섯 다 좋다 | |
| 적의 소리 S4 | 다섯 다 좋다 | |
| 세계의 물건 S5 | 좋다: S5-1 · S5-3 · S5-4 · S5-5 · S5-6 · S5-7 | S5-7은 freesound |
| UI S6 | 셋 다 좋다 | |
| 종(142-4): 녹음된 종으로 바꾸고, 종은 박자 · 길 안내 · 종지기에만 | 좋다: S7-1 · S7-2 · S7-3 · S7-5 | S7-3 · S7-5는 freesound, S7-2는 Kenney(받기 문제 — 6절) |
| 합성 대안을 먼저 만들어 나란히 듣기(142-8) | 한다 | 0295 6절 |
| 첫 게임의 곡 · 소리 | 쓰지 않는다 — "오작 특별한 경우에만 쓴다"(142-5) | |
| 유료 팩 | 쓰지 않는다(142-7b) | |
| freesound 원본(142-7a) | 답 없음 — "Freesound 밖애 없어? 음원 받을곳 찾으서 kb 업데이트 해야겠네" | 받을 곳의 조사는 따로 했고 **KB `reference/assets/free-game-audio-sources.md`에 들어갔다**(CC0 · CC-BY로 바로 되는 곳과 계정이 필요한 곳) — 이 묶음의 코드는 그것을 쓰지 않았다 |
| 화로의 곡 | 넷 다 "아니다" — **둘째 듣기를 사장에게 올렸다**(아래 "둘째 듣기" → 0303에서 Regret) | 자리는 비워 뒀다(4절) |

## 지은 것
### 파이프라인 — `tools/audio/make_audio.py`
첫 게임의 꼴(표 + 변환 스크립트)을 이 레포에 새로 뒀다. **표가 원본이다**: 출처(`SOURCES` — 페이지 · 작가 · 받는 주소 · 확인한 날) · 곡(`MUSIC`) ·
짧은 곡(`STINGS`) · 환경음(`AMB` — 바탕과 흩는 조각) · 남겨 둔 것(`ALTERNATES`).
- `check`: 출처 페이지를 다시 열어 라이선스 칸이 CC0 하나뿐인지 · 받는 주소가 페이지에 걸려 있는지 본다.
- `fetch <폴더>`: 원본을 받는다(기본 `assets/vendor/audio/` — gitignore, 88MB). **원본은 커밋하지 않는다.**
- `build <폴더>`: 자르고(끝의 빈 곳 · 앞뒤 5ms) · 고리로 잇고(끝 → 처음 교차) · 크기를 맞추고(아래) · 리미터(봉우리 −1dB) · ogg와 mp3로.
- `report`: 형식마다의 크기와 예산.

**0295 5.1절에서 달라진 것 — 크기는 RMS가 아니라 LUFS로 맞춘다**(곡 · 짧은 곡 −15 LUFS, 환경음 −26 LUFS). 0295가 적은 RMS 값으로 맞추니 문지기
2단계 곡이 1단계보다 1.6 LU 작게, 숲이 성소보다 4 LU 크게 들릴 숫자가 나왔다(낮은 대역이 많은 곡은 RMS가 같아도 작게 들린다). 귀에 가까운 잣대로
바꿨다. 0295의 예산 · 형식 · 웹만 따로 받기는 그대로 따랐다.

폰 스피커 경고(300Hz 위의 몫이 0.12 아래): `sting_gate_down` 0.07 · `amb_workings` 0.08 · `amb_fire` 0.04 — 폰에서 약하게 들릴 수 있다(143-9).
성소는 그래서 폰에서도 들리는 바람(A1-2)을 얇게 겹쳤다.

### 규칙 — `src/music.rs`(순수)
- `Track`(13갈래) · `Track::file`(와일드카드 없는 match — 새 갈래를 빠뜨리면 컴파일이 안 된다) · `Kind`(곡 · 짧은 곡 · 환경음).
- `Slot`(곡의 자리 넷: 타이틀 · 화로 · 문지기 1단계 · 2단계) → `Slot::track`이 자리마다의 곡(화로는 `None`).
- `choose(&Listen) -> Choice`: 장소(타이틀 · 지역 · 아레나) · 문지기 단계 · 화로 창 · 화롯불의 가까움 · 쓰러짐 · 메뉴를 받아 **무엇을 얼마나 크게**를
  낸다(곡 하나 · 환경음 하나 · 화롯불의 크기 · 미리 읽을 것 · 합성 환경음을 틀까). 앱은 보는 것만 모은다.
- `gate(phase, keeper, roused, eager)`: 판의 단계에서 문지기 곡의 때를 낸다 — 문이 열리면 "가까움"(곡을 미리 읽는다), 깨어나면 1단계, 문지기가
  `roused`면 2단계, 심이 드러나면 끝.
- `sting(Moment, nth)`: 쓰러짐은 셋을 차례로, 문지기의 쓰러짐은 하나.
- 시험 13: 타이틀 · 지역 · 화로 창 · 문지기 두 단계 · 쓰러짐 · 메뉴 · 화롯불의 가까움 · 파일 이름과 ogg 머리 · 자리 표.

### 트는 쪽 — `src/music/player.rs` · `src/app/audio.rs`
- **월드는 소리를 모른다. 새 사건(`Event`)은 만들지 않았다** — 앱이 프레임마다 판의 단계(`run.phase`) · 문지기의 `roused` · 장면 스택 · 화로와의
  거리를 읽어 `Listen` 하나로 모은다(`App::listen`). 그래서 **사건 → 소리의 표(`cue_snapshot.txt`)와 골든 트레이스 셋은 그대로다.**
- 고리 셋(곡 · 환경음 · 화롯불)의 교차는 순수한 `Loops`(시험 5): 곡은 1.2초, 환경음은 1.5초로 오르내리고, 내려가던 고리를 다시 부르면 그 자리에서
  올라온다. 엔진에는 **바뀐 크기만** 보낸다(프레임마다의 할당 없음).
- **들을 때 읽고 놓는다**: 필요해진 곡만 읽고, 다 내려간 곡은 놓는다(풀린 PCM이 크다 — 아래 "크기").
- 일시정지 · 메뉴에서는 곡 · 환경음이 반으로 낮아진다(`MUSIC_DUCK` · `AMB_DUCK`). 창이 보이지 않으면(PC 최소화 — 0294) 고리가 모두 내려간다. 숨은
  탭에서 AudioContext를 멈추는 것(0257)은 그대로 그 위에서 돈다 — 음악도 같은 컨텍스트라 함께 멈춘다.
- 섞기의 수는 `tuning.rs` 한 곳: `MUSIC_GAIN 0.5` · `AMB_GAIN 0.6` · `FIRE_GAIN 0.7` · `MUSIC_FADE 1.2` · `AMB_FADE 1.5` · `MUSIC_DUCK` ·
  `AMB_DUCK 0.5` · `FIRE_FULL 2.5` · `FIRE_REACH 14` · `STING_WAIT 1.5` · `STING_HOLD 15` · `AUDIO_DECODE_WAIT 20`.
  **곡은 효과음 아래에**: 파일 효과음은 봉우리 −1 ~ −3dB의 짧은 소리이고, 곡은 −15 LUFS × 0.5 × 음악 크기 0.7 ≈ **−24 LUFS**, 환경음은
  −26 LUFS × 0.6 ≈ **−30 LUFS**로 들어간다(소리 크기 100%일 때). 맞는지는 귀로(143-8).
- 지역마다의 환경음은 스테이지 표의 한 칸(`StageDef::ambience`).

### 플랫폼마다
| | 형식 · 어디에 | 언제 읽나 |
|---|---|---|
| 웹 | mp3, **wasm에 넣지 않는다** — `tools/web/assemble.sh`가 `assets/music/*.mp3`를 `dist/music/`에 | 필요해진 때 `music/<이름>.mp3`를 따로 받는다. 타이틀 곡은 **타이틀이 그려진 뒤**에 받기 시작한다(첫 화면을 막지 않는다). 문지기 곡 둘은 문이 열릴 때(`Phase::GateOpen`) 미리. 서비스 워커는 **타이틀 곡만 미리 담고**(`PRECACHE_MUSIC` — 첫 실행의 페이지는 아직 워커가 맡지 않아 게임이 받은 것이 캐시에 들지 않는다: 미리 담지 않았더니 `pwa.js`의 오프라인 다시 읽기에서 타이틀 곡 받기가 실패했다. 브라우저 캐시를 되묻는 `no-cache`라 다시 내려받지 않는다) 나머지는 **받은 것만 캐시**한다(오프라인에서는 타이틀 곡과 한 번 들은 곡만) |
| 네이티브(PC · Android · iOS) | ogg, 바이너리에(`include_bytes!`) | 한 프레임에 하나만 푼다. 문지기 곡 둘은 **지역에 들 때 미리**(싸움이 시작될 때 멈칫하지 않게) |

받기 · 풀기가 실패하면(웹에서 20초 안에 풀리지 않으면 실패로 본다) 그 곡은 조용히 빠지고, 지역 환경음이면 합성 환경음이 대신 튼다.

### 크기(잰 것)
| | 앞(dd72099) | 뒤 | 0295의 상한 |
|---|---|---|---|
| 웹 운영판 wasm | 12,594,481 B | 12,621,967 B(**+27KB**, gzip 6.13MB) | — |
| 웹의 첫 받기에 더해지는 것 | — | 타이틀 곡 `title.mp3` 1,652,681 B — **합 +1.68MB**(타이틀이 뜬 뒤 따로) | +3MB |
| 웹이 한 판에서 더 받는 것 | — | 지역 환경음 0.11~0.26MB · 화롯불 0.22MB · 문지기 곡 둘 3.11MB · 짧은 곡 0.09~0.18MB씩(모두 필요해진 때) | — |
| 소리 파일 합(ogg / mp3) | 0 | 6,852,039 B / 6,495,448 B — 환경음 1.55 / 1.16MB · 곡과 짧은 곡 5.31 / 5.33MB | 환경음 2MB · 곡 13MB(형식마다) |
| 네이티브 바이너리(Linux 운영판) | 14,307,352 B | 21,180,808 B(**+6.87MB**) | +17MB |

**풀린 PCM의 메모리**(네이티브 — 스테레오 f32, 1분 ≈ 21MB): 타이틀 곡 ≈ 48MB, 문지기 곡 둘 ≈ 73MB(지역에 있는 동안 쥔다) + 환경음 ≤ 15MB +
화롯불 10MB + 짧은 곡 ≈ 4MB씩. **0295 5.4절의 어림(동시에 60~80MB)보다 크다** — 지역에서는 최대 약 100MB. 무거운 기기에서 문제가 되면 네이티브도
문이 열릴 때 읽게(`gate`의 `eager`를 끄는 한 줄) 바꾸면 73MB가 싸움 동안만 든다 — 대신 문 앞에서 한 번 멈칫한다. 푸는 데 걸리는 시간은 재지
못했다(143-10).

### 시험
- 단위: `music.rs` 13 · `music/player.rs` 5 · `prefs.rs` `music_volume_is_an_appended_slot_and_old_saves_read_the_default` · 설정 줄(`flow` ·
  `text_fit`에 음악 크기 줄).
- 헤드리스 `tools/test/audio.js`(개발판): 타이틀 → 타이틀 곡 하나만 받는다 · 설정의 음악 크기가 바로 들리는 크기와 prefs 칸 42를 바꾼다(소리 크기
  칸 25는 그대로) · 성소 환경음과 화롯불(화로 창이 열리면 가득 · 곡 없음) · 지역 넷 + 서막의 숲마다 그 환경음 · 문 안으로 걸어 들어가면 1단계 곡(환경음은
  아래에 남는다) · 쓰러지면 쓰러짐의 짧은 곡 · 아레나의 2단계 문지기에서 2단계 곡 · 모든 받기 200 · 실패 없음. 지금 들리는 것은 개발판이
  `window.knellAudio`로 낸다(PC 개발판은 `KNELL_AUDIO=1`이면 같은 줄을 stderr에).
- 헤드리스 Chromium은 소리를 내지 않는다 — **무엇이 골라졌고 받아졌나**만 본다.

## 안전망
`golden_traces` · `scenario_traces` · `fx_traces` · `the_cue_table_matches_its_snapshot` 그대로(사건을 더하지 않았다 · 월드를 고치지 않았다).
기록 키 그대로, prefs는 칸 42를 뒤에 하나(뜻이 바뀐 칸 없음).

## 확인하지 못한 것
- **들리는 것 전부**: 곡이 자리에 맞는지 · 고리의 이음매 · 교차 · 섞임 · 폰 스피커 — 체크리스트 143.
- 네이티브에서 실제로 소리가 나는지(세션에 소리 장치가 없다 — 읽고 푸는 데까지만 봤다: Linux 개발판에서 미리 읽을 여섯이 모두 `ready`).
  Android · iOS는 컴파일(clippy)까지만.
- 네이티브에서 곡을 푸는 동안의 멈칫(KB의 어림: PC에서 1분 48초 곡에 약 0.2초).
- 문지기가 쓰러질 때의 짧은 곡은 헤드리스에서 그 길까지 가지 않았다(규칙의 시험과 같은 길의 쓰러짐 짧은 곡까지만).

## 둘째 듣기 → 0303
첫 판정에서 빈 칸 · 더 들어 볼 칸을 모아 둘째 듣기 페이지를 사장에게 올렸다(후보 65개 — 화로 곡 · 문지기 2단계의 다른 곡 · 활 · 종(녹음) 등).
**답이 왔고 지었다 — 결정 0303**: 화로 곡 = Regret(CC0), 이김의 짧은 곡 = Greta Sting(CC BY), 녹음 효과음 열아홉 이름(맞힘 · 탄 · 마법 ·
얼음 · 뿌리 · 흙 · 광차 · 종), 설정의 "만든 이들". 문지기 곡은 이 문서 2절 그대로(R2-2).

## 다음
9절의 표. 차례는 0295 2절 그대로(사장 142-10 "맞다"): 무기 타격 세트 → 속성의 소리 → 발소리 → 적 → 물건 · UI → 종. 합성 대안(142-8)은
파일 후보와 나란히 듣는 페이지로. 화로 곡은 0303에서 들어갔다.

## 출처
- 사장의 듣기 페이지 답(2026-12-01) — 위 표가 그 전부다.
- KB: `reference/assets/free-game-audio-sources.md`(소리를 받을 곳 — 142-7a 메모로 따로 한 조사).
- 출처 페이지: `assets/LICENSES.md`의 `music/` 줄마다(19곳, 모두 OpenGameArt). 2026-12-01에 받고 페이지를 열어 읽었고, **2026-12-02에
  `make_audio.py check`로 다시 열어 모두 "CC0" 하나뿐임을 확인했다**(19곳 모두 `ok` — 받는 주소도 페이지에 그대로).
- 코드: `tools/audio/make_audio.py` · `src/music.rs` · `src/music/player.rs` · `src/app/audio.rs` · `tools/test/audio.js`.
- KB: `reference/macroquad/audio.md`(네이티브는 통째로 푼다 · 웹은 `decodeAudioData`).
