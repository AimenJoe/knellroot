# 0295. 디테일링의 소리 — 라이선스 걱정 없는 음악 · 효과음 · 환경음 후보(제안)

- 날짜: 2026-12-01
- 상태: **제안 — 사장이 고른다**(게임 코드 · 에셋은 바뀌지 않았다. 고른 뒤의 구현은 새 번호로)
- 뒤: **사장이 골랐다(2026-12-01) → 판정 표와 첫 묶음의 구현은 0296**(`docs/decisions/0296-detailing-sound-first-batch.md`). 크기는 RMS가 아니라 LUFS로 맞췄다(0296 "지은 것")
- 바탕: 다음 마일스톤 "디테일링"(`docs/phase-1-first-stage.md`), 소리 첫 층 0064 M5, 빠진 소리 다섯 0278, KB `guides/game-audio-without-a-composer.md` ·
  `reference/macroquad/audio.md`, 첫 게임 nail의 `tools/audio/make_audio.py` · `src/music.rs` · `assets/LICENSES.md`(0081 · 0154 · 0234 · 0275 R40),
  세계관의 소리 규칙 `docs/lore/ecology.md` 9절 · ECO-08

## 사장의 말(그대로)
- 2026-11-26: "다듬고 라이선스 없는 음악/효과음 및 특수효과를 넣는건 다음 마일스톤이야. 디테일링 작업."
- 첫 게임에서 정한 규칙(사장 2026-11-03 — nail `CLAUDE.md`에 적힌 글): 그림 · 소리가 필요하면 **우리가 쓰던 에셋에서 먼저** 찾는다 — 거기 없을
  때만 비슷한 분위기의 외부 에셋을 검색한다(CC0 먼저). 후보는 실제 시안으로 사장이 고른다.
- 레포는 공개다: 다시 나눠 줄 수 없는 제3자 원본 · 라이선스를 확인하지 못한 것은 커밋하지 않는다.

읽은 것: "라이선스 없는" = **지킬 조건이 없는 것(CC0 · 퍼블릭 도메인)이 먼저**. 크레딧이 필요한 CC-BY는 따로 표시한 대안으로만, NC · ND · "개인용 무료"는
후보에 넣지 않는다. 유료 팩 · 계정 만들기는 하지 않는다.

**Claude는 소리를 듣지 못한다.** 아래 "왜"는 페이지의 글 · 이름 · 태그와 숫자(길이 · 크기 · 대역 · 이음매)에서 왔다 — 귀의 판정은 사장의 몫이다.

## 한눈에
- **지금**: 소리 36가지(파일 12가지 = WAV 16개 · 합성 24가지) + 환경음 고리 하나(합성 12초) + **음악 0**. 월드 사건 88 가운데 78이 소리를 내고
  10은 조용하다. 소리 36가지가 사건 78 + 메뉴 · 상태 변화를 다 맡아, 맞힘 소리 하나가 사건 18에, 스킬 42개가 있는 소리 열 가지를 빌려 쓴다.
- **가장 큰 빈 곳**: ① 지역 다섯이 같은 환경음 하나 ② 음악이 없다(타이틀 · 화로 · 문지기 싸움) ③ 무기 종류 열하나가 휘두름 하나 · 맞힘 하나 —
  쏘는 것 다섯 꼴(화살 · 볼트 · 마법탄 · 저주탄 · 가시 씨앗)은 쏘는 순간 소리가 없다 ④ 불 · 서리 · 뿌리가 줍기 소리 · 종 · 땅울림을 빌린다 ⑤ 발소리가 없다.
- **후보**: 칸 23개에 CC0 후보 102줄(묶음 포함) — 출처 페이지를 열어 라이선스 칸을 읽은 것만(2026-12-01). 음악 · 환경음의 모든 칸에 둘 이상.
- **미리 듣기**: 조각 227개(23MB)를 레포 밖 세션 임시 폴더에 받았다 — `manifest.json` · `index.html`(4절).
- **넣는 길**: 첫 게임의 표 + 변환 스크립트를 이 레포에 새로 둔다. 효과음은 지금처럼 바이너리에(≤ 2MB), 음악 · 환경음은 **웹만 따로 받고** 네이티브는
  바이너리에 — 이 레포는 지금 실행 중에 파일을 하나도 읽지 않는다(5절).
- **확인 못 한 것**: itch.io(봇 확인 화면) · Pixabay · Sonniss · Musopen · Zapsplat(403) · Incompetech · FreePD(연결 끊김) — 후보에 넣지 않았다(7절).

## 1. 지금 있는 것

### 1.1 소리 36가지(`src/sfx.rs`)
**파일 12가지(WAV 16개 · 428KB, `include_bytes!`)** — 모두 첫 게임 `assets/sfx`에서 그대로 복사한 CC0(0064 M5). 이 레포에는 변환 도구가 없다.

| 소리 | 파일(변형) | 출처 | 지금 맡은 일 | 솔직한 평 |
|---|---|---|---|---|
| `Swing` | `swing_0`(1) | artisticdude RPG Sound Pack | 모든 무기의 휘두름, 던지는 RB 다섯 꼴, 스킬 시동 대부분, 사건 9 | **무기 열한 종류가 한 소리.** 변형도 하나 |
| `Hit` | `enemy_hit_0·1`(2) | SubspaceAudio 512 Sound Effects(8비트풍 묶음의 `sfx_wpn_punch2·3`) | 맞힘 · 치명타 · 강타 · 자세 깨기 · 터짐 · 궁극기 등 사건 18 | 8비트풍 묶음의 주먹 소리가 3D 로우폴리의 **모든 타격**을 맡는다(결이 맞는지는 귀로). 세기는 둘째 층 `Thwack`(합성)과 흔들림으로만 갈린다 |
| `Die` | `enemy_die_0·1·2`(3) | Kenney Impact Sounds(부드러운 둔탁) | 모든 적 · 문지기의 쓰러짐 | 종마다 같다. **문지기가 쓰러지는 소리가 없다** |
| `Hurt` | `hurt_0·1`(2) | Kenney Impact Sounds(주먹) | 방랑자가 맞음, 방패 깨짐 | 쓸 만함 |
| `Dodge` | `dodge_0`(1) | artisticdude Swishes | 회피, 교체 공격 · 들이받기 · 숨어듦 · 화살비 등 사건 7 | "스치는 바람"이 여러 뜻 |
| `Ember` | `pickup_0`(1) | Bobjt Gem collect SFX | 잔불 줍기 + **불 전부**(화상 · 불씨 스킬 다섯 · 불티) | 불이 보석 줍는 소리로 난다 |
| `Chest` | `chest_0`(1) | Kenney 50 RPG(문 여는 소리) | 상자 · 여정 보상 · 도감 | 빌린 소리 |
| `Buy` | `buy_0`(1) | Kenney RPG Audio(동전) | 사기 · 벼리기 · 단 올리기 · 기술 사기 · 핵 | 성장이 모두 동전 소리 |
| `Deny` · `UiMove` · `UiConfirm` · `UiBack` | 각 1 | Kenney Interface Sounds | 메뉴(무기 바꾸기의 딸깍도 `UiConfirm`) | 쓸 만함. 탭 넘기기도 `UiMove` |

**합성 24가지(시작할 때 코드로 만든다)** — 패링 · 예고 넷 · 예고 풀림 · 깨어남 · 쉼 · 한 모금 · 맞힘 둘째 층 · 박자의 종 셋 · 떠오름 · 큰 종(길 안내) ·
껍질 · 급소 · 분노 · 걸어 당김 · 다 모임 · 2단계 · 벽 쿵 · 던짐 · 흡수.
- 제 뜻만 가진 것(잘 지킨 것): 예고 넷(모양마다 — 시험이 지킨다) · 급소 · 분노 · 걸어 당김 · 다 모임 · 2단계 · 던짐 · 흡수 · 예고 풀림.
- 빌려 쓰이는 것: **종 셋**(`Beat` · `Beat2` · `Beat3`)이 박자 말고도 서리 · 신성한 빛 · 기도 · 되울림 · 눈보라 · 큰 종 · 방패 튕김 · 창이 돌아옴 · 궁극기
  가득 등 사건 20에 — "마법 일반"의 소리가 되어 **종소리(Knell)의 뜻이 옅어진다**(세계관: 종소리는 따로 다룬다, ECO-08).
  **깨어남**(`Wake` — 2초 땅울림)은 문지기 · 사슬 끊김 · 뿌리 묶임 · 땅 내려찍기 · 싹 · 스킬 여섯 · 궁극기 시동 · 뿌리 굴 전환 · 필드 보스에.
  **패링**은 튕김 · 금 · 받아냄 · 덫 · 저주 새기기에.
- `assets/LICENSES.md`의 합성 줄은 처음 여덟만 적혀 있다(지금 24) — 구현 때 고친다.

### 1.2 사건 88과 소리(`app/cue.rs` · `cue_snapshot.txt` · `app/play.rs`의 `SILENT`)
| | 수 | 무엇 |
|---|---|---|
| 소리가 나는 사건 | 78 | 그 가운데 제 소리를 가진 것은 열 남짓, 나머지는 위 소리를 겹쳐 쓴다 |
| 일부러 조용(까닭이 적힘) | 5 | `WeaponSwap`(딸깍은 앱이) · `Burn`(걸린 순간이 냈다) · `Hexed`(판정이 냈다) · `EnemyStrike`(예고가 냈다) · `LockLost`(카메라 일) |
| 조용하지만 까닭이 없다(만든 적 없음) | 5 | `LockOn` · `LockOff` · `Turn`(땅 돌리기) · `Bleed` · `RootSpike` |
| 사건 안에서 갈래로 조용 | — | `Cast`의 마법탄 · 볼트 · 화살 · 가시 씨앗 · 저주탄(**쏘는 것 다섯 꼴이 쏘는 순간 무음**), `Ail`의 물리 · 울림, 먼 수레 |

사건이 아닌 길: 회피 시작 · 예고 시작(모양 넷) · 껍질 · 문지기 깸 · 쉼 · 큰 종 · 메뉴 소리는 앱이 상태 변화로 낸다.
**아예 없는 것**: 발소리 · 점프 · 착지, 적의 목소리 · 적의 타가 닿는 소리, 문 · 레버 · 수레(수레는 `Thwack` · `TeleLane`을 빌림) · 사슬, 화롯불, 상인, 물.

### 1.3 장소 · 싸움마다
| 곳 | 음악 | 환경음 | 그 밖 |
|---|---|---|---|
| 로딩 · 타이틀 | 없음 | 합성 고리(바람 + 12초마다 먼 종) | 로딩의 종은 그림만 |
| 이름 없는 숲(서막) · 침묵의 성소 · 떠난 마을 · 잔뿌리의 정원 · 멈추지 않는 갱도 | 없음 | **다섯 곳 모두 같은 고리**(앱이 켜지면 틀고 끄지 않는다 — 메뉴에서도) | 구역 이름 카드는 소리 없음 |
| 문지기 넷(잠들지 않는 문지기 · 깨진 종지기 · 이끼 덮인 문지기 · 사슬에 묶인 권양지기) | 없음 | 같음 | 깸 = 땅울림, 2단계 = 으르렁, 사슬 = 땅울림. 쓰러짐 = 잡몹과 같은 소리 |
| 필드 보스(고요한 사슴) | 없음 | 같음 | 일어남 = 땅울림(목의 종은 울리지 않는다 — 세계관) |
| 화로(쉼) · 상인 | 없음 | 같음 | 쉼 소리 한 번. 불 타는 소리 없음 |
| 뿌리 굴 전환 · 깨어남 · 도착 · 쓰러짐 · 끝 | 없음 | 같음 | 큰 종 · 땅울림만 |

설정은 "소리 크기" 하나(효과음 · 환경음 함께, prefs 칸 25). 음악 크기 · 덕킹 · 곡 고르기 규칙은 없다(첫 게임의 `music.rs`에 해당하는 것이 없다).
환경음 고리는 12초에 종이 정확히 한 번이라 되풀이가 들릴 수 있다(귀 판정 전 — `phase-1-first-stage.md` "사람이 할 일" A2의 "소리(M5)"가 아직 비어 있다).

## 2. 빈 곳(우선순위)
| # | 빈 곳 | 급 | 까닭 |
|---|---|---|---|
| G1 | **지역마다의 환경음**(A1~A5) + 화롯불(A6) | must | 가장 싸고 가장 크게 바뀐다 — 지금은 숲 · 마을 · 물 고인 정원 · 갱도가 같은 바람. 음악을 적게 쓸수록 환경음이 세계를 말한다 |
| G2 | **음악 뼈대**: 타이틀(M1) · 화로(M9) · 문지기 싸움(M7, 2단계 곡 포함) | must | 음악이 0이다. 쉬는 곳과 큰 싸움만 곡을 두어도 "조용한 세계"가 선다 |
| G3 | **무기 타격 세트**(S1): 날 · 둔기 · 찌르기의 맞힘, 가벼움 · 보통 · 무거움의 휘두름, **활 · 쇠뇌 · 마법의 발사** | must | 무기의 길(v0.9)이 열한 종류를 만들었는데 귀로는 하나다. 쏘는 것 다섯 꼴이 무음 |
| G4 | **피해 타입의 소리**(S2): 불 · 서리 · 뿌리 · 흡수 · 회복 | must | 불 = 줍기 소리, 서리 = 종, 뿌리 = 문지기의 땅울림. 종과 땅울림을 제자리로 돌려놓는 일이기도 하다 |
| G5 | 지역 곡(M2~M6) | should | G1만으로 갈지 곡도 둘지는 방향의 물음(8절 1) |
| G6 | 발소리 · 착지(S3) — 바닥마다(돌 · 흙/풀 · 나무 · 물) | should | 걷는 시간이 가장 긴데 무음. 지역마다의 바닥 그림(0270)이 이미 있다 |
| G7 | 적의 소리(S4): 종마다의 쓰러짐(뿌리 = 나무 갈라짐), 문지기의 쓰러짐 | should | 세계관 9절의 방향(마른 갈라짐 · 나무 비틀림, 숨소리 · 심장은 조심)에 맞는 것으로 |
| G8 | 세계의 물건(S5): 성소의 문 · 레버 · 수레 · 사슬 · 상자 | should | 지금 빌린 소리 또는 무음 |
| G9 | 짧은 곡(M10): 쓰러짐 · 문지기를 이김 · 핵 | should | 지금 큰 종 한 번뿐 |
| G10 | UI · 성장(S6): 단 올리기 · 벼리기 · 기술 · 저장 | nice | 지금 동전 · 문 소리를 빌림 |
| G11 | 녹음된 종(S7) · 필드 보스의 곡(M8) · 락온 딸깍 · 땅 돌리기 | nice | 합성 종은 쓸 만하다 — 바꿀지는 물음(8절 4) |

## 3. 후보
읽는 법 — **라이선스**: "CC0(칸 하나)" = OpenGameArt 페이지의 라이선스 칸에 CC0 **하나만** 있다(여러 라이선스를 함께 건 페이지는 뺐다 — KB의 규칙).
"CC0(페이지 + 묶음 안 License.txt)" = kenney.nl 페이지의 "CC0 License" + 받은 zip 안 `License.txt`. "CC0(소리 페이지)" = freesound.org 그 소리 페이지의
라이선스 링크. **모두 2026-12-01에 페이지를 열어 읽었다.** "부탁"은 의무가 아닌 크레딧 부탁(적어 둔다). **잰 것**: LUFS = 원본의 크기(곡마다 −40 ~ −7로
크게 다르다 → 변환 때 맞춘다), "300Hz 위" = 그 대역의 에너지 몫(0.12 아래는 폰 · 핸드헬드 스피커에서 거의 안 들린다 — KB 0175의 함정),
"48k → 44.1k" = 다시 표본화해야 한다(엔진은 가까운 점 리샘플이라 거칠다). **쓰던 출처**: "묶음" = 첫 게임이 그 묶음을 이미 쓴다, "작가" = 첫 게임이 그
작가의 다른 것을 쓴다.

### 3.1 음악(G2 · G5 · G9)
| 칸 | 후보 — 작가 | 라이선스 | 형식 · 길이 · 원본 | 잰 것 | 페이지의 글에서 | 쓰던 출처 |
|---|---|---|---|---|---|---|
| M1 타이틀 | [Moonlit Lullaby for the Lost](https://opengameart.org/content/moonlit-lullaby-for-the-lost) — Tsorthan Grove | CC0(칸 하나) | flac · 1:44 · 16.9MB | -23 LUFS · 300Hz 위 0.82 · 48k → 44.1k로 | 안개 낀 묘지의 등잔 — 조용한 자장가 | — |
| M1 타이틀 | [Cathedral in the forest (ambient loop)](https://opengameart.org/content/cathedral-in-the-forest-ambient-loop) — congusbongus | CC0(칸 하나) | ogg · 2:16 · 2.9MB | -14 LUFS · 300Hz 위 0.41 | 패드와 종 — 이음매 없는 고리 | — |
| M1 타이틀 | [At the end of hope](https://opengameart.org/content/at-the-end-of-hope) — Emma_MA | CC0(칸 하나) | wav · 1:12 · 12.7MB | -16 LUFS · 300Hz 위 0.26 | 쓸쓸한 전자 피아노, 고리 구간 따로 | — |
| M2 숲 | [The Forest of No Memory](https://opengameart.org/content/the-forest-of-no-memory) — Tsorthan Grove | CC0(칸 하나) | wav 24비트 · 1:38 · 28.5MB | -33 LUFS · 300Hz 위 0.54 · 48k → 44.1k로 | "꿈꾸는 숲, 기억 없음" | — |
| M2 숲 | [Lanterns in the Hollowed Forest](https://opengameart.org/content/lanterns-in-the-hollowed-forest) — Tsorthan Grove | CC0(칸 하나) | flac · 0:38 · 5.1MB | -22 LUFS · 300Hz 위 0.31 · 48k → 44.1k로 | 안개 · 등잔빛 · 이끼 길, 짧은 고리 | — |
| M2 숲 | [Forest Whisper Theme](https://opengameart.org/content/forest-whisper-theme) — CleytonKauffman | CC0(칸 하나) | ogg · 1:22 · 14.1MB | -30 LUFS · 300Hz 위 0.35 | 1:22 이음매 없는 고리(WAV · OGG) | 작가 |
| M3 성소 | [Shrine](https://opengameart.org/content/shrine) — yd | CC0(칸 하나) | ogg · 0:54 · 0.8MB | -24 LUFS · 300Hz 위 0.60 | 짧고 신비한 곡(LMMS 원본 포함) | — |
| M3 성소 | [Ancient Temple](https://opengameart.org/content/ancient-temple-1) — Umplix | CC0(칸 하나) | wav · 1:46 · 18.7MB | -20 LUFS · 300Hz 위 0.62 | 폐허 · 버려진 신전 | 작가 |
| M3 성소 | [Background Drones Vol 1](https://opengameart.org/content/background-drones-vol-1) — Tsorthan Grove | CC0(칸 하나) | flac · 2:33 · 21.8MB | -17 LUFS · 300Hz 위 0.05 — **폰에서 약함** · 48k → 44.1k로 | 천천히 바뀌는 드론("옅은 창의 빛") | — |
| M4 마을 | [Village Ruins](https://opengameart.org/content/village-ruins) — isaiah658 | CC0(칸 하나) | ogg · 2:24 · 2.2MB | -17 LUFS · 300Hz 위 0.70 | "남은 것은 폐허와 기억뿐" | — |
| M4 마을 | [EmptyCity: Background Music](https://opengameart.org/content/emptycity-background-music) — yd | CC0(칸 하나) | ogg · 1:40 · 2.0MB | -30 LUFS · 300Hz 위 0.09 — **폰에서 약함** | 무너진 도시를 걷는 어두운 곡, 고리 | — |
| M4 마을 | [Sad RPG Theme - Lonely Village](https://opengameart.org/content/sad-rpg-theme-lonely-village) — Eldritch Grim | CC0(칸 하나) | wav · 0:29 · 5.2MB | -14 LUFS · 300Hz 위 0.68 | 쓸쓸한 마을(비 없는 판) | — |
| M5 정원 | [Lush, Mossy Grotto](https://opengameart.org/content/lush-mossy-grotto) — Tarush Singhal | CC0(칸 하나) | mp3 · 2:17 · 3.3MB | -20 LUFS · 300Hz 위 0.68 · 48k → 44.1k로 | 이끼 낀 굴 — 고리 | — |
| M5 정원 | [Underwater Theme](https://opengameart.org/content/underwater-theme) — CleytonKauffman | CC0(칸 하나) | mp3 · 2:50 · 6.8MB | -16 LUFS · 300Hz 위 0.48 | 종 · 플루트 · 아르페지오, 고리 | 작가 |
| M5 정원 | [Deep Humidity](https://opengameart.org/content/deep-humidity) — TinyWorlds | CC0(칸 하나) | ogg · 2:11 · 0.5MB | -23 LUFS · 300Hz 위 0.01 — **폰에서 약함** · 사실상 모노 | 굴 · 잊힌 곳의 앰비언트 | — |
| M5 정원 | [Dryad's Dream](https://opengameart.org/content/dryads-dream) — Tsorthan Grove | CC0(칸 하나) | flac · 1:55 · 14.5MB | -28 LUFS · 300Hz 위 0.67 · 48k → 44.1k로 | 그래뉼러 · 피치 변조의 숲 요정 꿈 | — |
| M6 갱도 | [Factory ambiance](https://opengameart.org/content/factory-ambiance) — yd | CC0(칸 하나) | ogg · 2:03 · 2.5MB | -24 LUFS · 300Hz 위 0.06 — **폰에서 약함** | 공업 시설을 걷는 바탕 곡 | — |
| M6 갱도 | [Abandoned Steel Mill](https://opengameart.org/content/abandoned-steel-mill) — Spring Spring | CC0(칸 하나) | ogg · 1:25 · 2.1MB | -8 LUFS · 300Hz 위 0.19 · **이음매 0.50** · **깨짐(봉우리 +0.9dB)** | 버려진 제철소 — 짧다 | — |
| M6 갱도 | [Narrow Corridors](https://opengameart.org/content/narrow-corridors) — TinyWorlds | CC0(칸 하나) | ogg · 3:01 · 3.0MB | -26 LUFS · 300Hz 위 0.04 — **폰에서 약함** | 긴장을 쌓는 좁은 복도 | — |
| M6 갱도 | [The Deeper Caverns](https://opengameart.org/content/the-deeper-caverns) — Tsorthan Grove | CC0(칸 하나) | flac · 3:19 · 19.9MB | -25 LUFS · 300Hz 위 0.04 — **폰에서 약함** · 48k → 44.1k로 | 느린 분위기 공포 곡 | — |
| M7 문지기 | [Great Labyrinth(Orchestral dungeon music)](https://opengameart.org/content/great-labyrinthorchestral-dungeon-music) — MintoDog | CC0(칸 하나) | ogg · 2:12 · 3.9MB | -12 LUFS · 300Hz 위 0.38 | "슬픔과 힘"의 관현악, 고리 | — |
| M7 문지기 | [Determined Pursuit (epic orchestra loop)](https://opengameart.org/content/determined-pursuit-epic-orchestra-loop) — Emma_MA | CC0(칸 하나) | wav · 1:48 · 19.1MB | -13 LUFS · 300Hz 위 0.27 | 다급한 현 · 호른 · 북, 고리 | — |
| M7 문지기 | [Swordfight III](https://opengameart.org/content/swordfight-iii) — Kistol | CC0(칸 하나) | ogg · 0:50 · 1.3MB | -15 LUFS · 300Hz 위 0.41 | 칼싸움 곡(Kistol) | 작가 |
| M7 문지기 | [Battle Theme](https://opengameart.org/content/battle-theme-0) — Wolfgang_ | CC0(칸 하나) · 부탁: "You do not have to credit me." | mp3 · 1:56 · 4.6MB | -12 LUFS · 300Hz 위 0.88 | 관현악 싸움 곡 | — |
| M7 문지기 | [Hard Boss Battle 1](https://opengameart.org/content/hard-boss-battle-1) — MintoDog | CC0(칸 하나) | ogg · 1:20 · 2.8MB | -12 LUFS · 300Hz 위 0.20 | 빠른 보스 곡(200 BPM), 고리 | — |
| M7 문지기 | [JRPG Pack 3 Evil](https://opengameart.org/content/jrpg-pack-3-evil) — SubspaceAudio | CC0(칸 하나) | 묶음 12.7MB · `Evil1 - Ancient Evil Awakens` 1:32, `Evil2 - Catacombs` 1:20, `Evil5 - Whispers From Beyond` 1:21 | -11 LUFS · 300Hz 위 0.24(첫 것) | 악당 곡 묶음(Juhani Junkala) | 작가 |
| M8 사슴 | [When the Shadows Gather](https://opengameart.org/content/when-the-shadows-gather) — Tsorthan Grove | CC0(칸 하나) | ogg · 2:33 · 2.6MB | -14 LUFS · 300Hz 위 0.02 — **폰에서 약함** | FM 신스의 으스스한 고리 | — |
| M8 사슴 | [Dark Intro](https://opengameart.org/content/dark-intro) — Nikke | CC0(칸 하나) | ogg · 1:20 · 1.6MB | -20 LUFS · 300Hz 위 0.33 | 어두운 도입 · 컷씬 · 보스 | — |
| M8 사슴 | [Inside the Overlords Domain](https://opengameart.org/content/inside-the-overlords-domain) — KarateStudios | CC0(칸 하나) | flac · 0:41 · 6.4MB | -12 LUFS · 300Hz 위 0.25 · 48k → 44.1k로 | 바뀌지 않는 저음의 압박 | 작가 |
| M9 화로 | [4 Music Box Tracks](https://opengameart.org/content/4-music-box-tracks) — Aureolus_Omicron | CC0(칸 하나) | 묶음 14.2MB · `musicbox3_sad_tune` 2:36, `musicbox1_spooky_waltz` 1:46 | -15 LUFS · 300Hz 위 0.97(첫 것) | 오르골 네 곡(고리 ogg) | 작가 |
| M9 화로 | [Heavenly Loop](https://opengameart.org/content/heavenly-loop) — isaiah658 | CC0(칸 하나) | ogg · 0:33 · 1.2MB | -24 LUFS · 300Hz 위 0.80 | 꿈같은 짧은 고리 | — |
| M9 화로 | [A Place I Call Home](https://opengameart.org/content/a-place-i-call-home) — Tsorthan Grove | CC0(칸 하나) | flac · 1:42 · 15.4MB | -23 LUFS · 300Hz 위 0.56 · 48k → 44.1k로 | "집이라 부르는 곳" | — |
| M9 화로 | [Yellow Flowers and Tall Mossy Trees](https://opengameart.org/content/yellow-flowers-and-tall-mossy-trees) — Écrivain | CC0(칸 하나) | ogg · 1:01 · 0.8MB | -21 LUFS · 300Hz 위 0.93 · 사실상 모노 | 짧은 하프 곡(Écrivain) | 작가 |
| M10 스팅 | [Game Over Sad Short Music Clips](https://opengameart.org/content/game-over-sad-short-music-clips) — Robin Lamb | CC0(칸 하나) | 묶음 0.2MB · `sadending1` 0:10, `sadending2` 0:12, `sadending3` 0:12 | -16 LUFS · 300Hz 위 0.95(첫 것) | 쓰러짐용 짧은 슬픈 곡 셋(VCSL · VSCO 2 CE 악기) | — |
| M10 스팅 | [Sad game over](https://opengameart.org/content/sad-game-over) — Emma_MA | CC0(칸 하나) | wav · 0:19 · 3.4MB | -16 LUFS · 300Hz 위 0.94 | 짧은 전자 피아노 | — |
| M10 스팅 | [Medieval: Defeat Theme](https://opengameart.org/content/medieval-defeat-theme) — RandomMind | CC0(칸 하나) | mp3 · 0:45 · 0.7MB | -10 LUFS · 300Hz 위 0.67 | 중세 패배 곡(RandomMind) | 작가 |
| M10 스팅 | [Medieval: Victory Theme](https://opengameart.org/content/medieval-victory-theme) — RandomMind | CC0(칸 하나) | mp3 · 0:32 · 0.5MB | -11 LUFS · 300Hz 위 0.60 | 중세 승리 곡(RandomMind) | 작가 |
| M10 스팅 | [Dark Stinger 1](https://opengameart.org/content/dark-stinger-1) — Kresiek The Furry | CC0(칸 하나) | ogg · 0:20 · 0.2MB | -26 LUFS · 300Hz 위 0.07 — **폰에서 약함** · 96k → 44.1k로 | 어두운 스팅 | — |
| M10 스팅 | [Kenney music-jingles](https://kenney.nl/assets/music-jingles) — Kenney | CC0(페이지 + 묶음 안 License.txt) · 부탁: "Kenney 또는 www.kenney.nl(의무 아님)" | 묶음 1.2MB · `jingles_STEEL00` 0.9초, `jingles_STEEL07` 1.6초, `jingles_PIZZI03` 1.1초, `jingles_HIT05` 0.6초 | 300Hz 위 0.96 · 사실상 모노(첫 것) | 짧은 징글 여든다섯(스틸 · 피치카토 · 히트 · 색소폰 · 8비트) | 작가 |

음악에서 눈여겨볼 것(숫자로):
- **낮은 드론은 폰에서 사라진다**: Background Drones · EmptyCity · Factory ambiance · Narrow Corridors · The Deeper Caverns · Deep Humidity ·
  When the Shadows Gather는 300Hz 위의 몫이 0.01~0.09다. 핸드헬드 스피커가 첫 대상이면 지역 곡은 선율 · 종 · 피아노가 있는 쪽(0.4 위)이 안전하고,
  드론을 고르면 위 대역의 겹(바람 · 종)을 환경음으로 받쳐야 한다.
- **Abandoned Steel Mill은 숫자로 탈락**: 봉우리 +0.9dB(깨짐) · −7.5 LUFS · 고리 이음매 0.50. 표에는 남겼다(귀로 좋으면 다듬어 쓸 수 있다).
- 원본 크기가 −33 ~ −10 LUFS로 23dB 갈린다 → 조각은 −16 LUFS로 맞춰 두었다(큰 소리가 좋게 들리는 착각을 줄인다 — KB).
- Tsorthan Grove의 곡은 대부분 48kHz FLAC이고 `_loop` 판이 따로 있다. JRPG Pack 3 Evil의 `Evil1`은 이음매 0.08(다듬으면 된다).
- Forest Whisper Theme의 zip 안 `readme.txt`에 고지 글 "Music by Cleyton Kauffman - https://soundcloud.com/cleytonkauffman"가 있다(CC0라 의무는
  아니다 — 첫 게임처럼 그 꼴로 적는다).
- 만든 방법(DAW · 생성 AI 등)을 페이지에 적지 않은 곡이 많다 — **확인 못 함**. 첫 게임이 이미 쓰는 작가(Yoiyami 등)도 같다.

### 3.2 환경음(G1)
| 칸 | 후보 — 작가 | 라이선스 | 형식 · 길이 · 원본 | 잰 것 | 페이지의 글에서 | 쓰던 출처 |
|---|---|---|---|---|---|---|
| A1 성소 | [Loopable Dungeon Ambience](https://opengameart.org/content/loopable-dungeon-ambience) — JaggedStone | CC0(칸 하나) | ogg · 1:34 · 1.6MB | -28 LUFS · 300Hz 위 0.03 — **폰에서 약함** · 48k → 44.1k로 | 낮은 바람 + 물방울 고리 | 묶음 |
| A1 성소 | [wind1](https://opengameart.org/content/wind1) — Luke.RUSTLTD | CC0(칸 하나) | wav · 1:00 · 5.3MB | -39 LUFS · 300Hz 위 0.99 · 사실상 모노 | 합성 바람 1분 × 5(PureData), 고리 | — |
| A1 성소 | [Dark Ambiences](https://opengameart.org/content/dark-ambiences) — Ogrebane | CC0(칸 하나) | 묶음 3.1MB · `ambience-1` 4.6초, `ambience-2` 1.8초, `ambience-3` 1.7초 | -16 LUFS · 300Hz 위 0.22(첫 것) | 어두운 환경음 다섯 | — |
| A2 숲 | [Ambient Bird Sounds](https://opengameart.org/content/ambient-bird-sounds) — isaiah658 | CC0(칸 하나) | ogg · 0:30 · 0.5MB | -23 LUFS · 300Hz 위 1.00 · 48k → 44.1k로 | 직접 녹음한 새소리 | — |
| A2 숲 | [Crickets Ambient Noise - loopable](https://opengameart.org/content/crickets-ambient-noise-loopable) — Wolfgang_ | CC0(칸 하나) | mp3 · 0:11 · 0.2MB | -28 LUFS · 300Hz 위 1.00 | 밤 귀뚜라미 11초 고리 | — |
| A2 숲 | [Tree Creaking](https://opengameart.org/content/tree-creaking) — AntumDeluge | CC0(칸 하나) | flac · 0:06 · 0.2MB | -32 LUFS · 300Hz 위 0.70 · 사실상 모노 | 나무 삐걱임(뿌리가 움직이는 소리로도) | — |
| A3 마을 | [wind whoosh loop](https://opengameart.org/content/wind-whoosh-loop) — SketchMan3 | CC0(칸 하나) | ogg · 0:05 · 0.3MB | -28 LUFS · 300Hz 위 0.92 · 48k → 44.1k로 | 높은 대역을 살린 바람 고리 | — |
| A3 마을 | [20 Rustles of dry leaves](https://opengameart.org/content/20-rustles-dry-leaves) — qubodup | CC0(칸 하나) | 묶음 10.6MB · `rustle01` 1.6초, `rustle02` 0.8초, `rustle03` 2.3초 | -23 LUFS · 300Hz 위 0.83 · 96k → 44.1k로(첫 것) | 마른 잎 바스락 스물 | — |
| A4 정원 | [Dripping water loop](https://opengameart.org/content/dripping-water-loop) — Independent.nu | CC0(칸 하나) | flac · 0:20 · 1.3MB | -34 LUFS · 300Hz 위 0.96 | 물방울 고리 | 묶음 |
| A4 정원 | [Swamp Environment Audio](https://opengameart.org/content/swamp-environment-audio) — LokiF | CC0(칸 하나) | ogg · 3:24 · 1.3MB | -41 LUFS · 300Hz 위 0.06 — **폰에서 약함** | 늪 — 벌레 · 보글거림 | — |
| A4 정원 | [30 CC0 SFX loops](https://opengameart.org/content/30-cc0-sfx-loops) — rubberduck | CC0(칸 하나) | 묶음 3.5MB · `water_flowing` 1.9초, `pump_01` 3.1초, `machine_01` 1.2초, `machine_05` 1.2초, `ambient_01` 8.2초, `rolling` 1.1초 | -31 LUFS · 300Hz 위 0.94 · 48k → 44.1k로 · 사실상 모노(첫 것) | 고리 서른(물 흐름 · 펌프 · 기계 11) | — |
| A5 갱도 | [Chain winch sounds](https://opengameart.org/content/chain-winch-sounds) — bart | CC0(칸 하나) | 묶음 1.5MB · `winch - Marker #2` 1.8초, `winch - Marker #5` 1.8초, `winch - Region #1` 1.8초 | -23 LUFS · 300Hz 위 0.98(첫 것) | 사슬 권양기 소리 | — |
| A5 갱도 | [Steam boiler sound loop](https://opengameart.org/content/steam-boiler-sound-loop) — bart | CC0(칸 하나) | wav · 0:22 · 3.9MB | -16 LUFS · 300Hz 위 0.06 — **폰에서 약함** | 보일러 고리(쇠 느낌 합성) | — |
| A5 갱도 | [Mechanical Sounds](https://opengameart.org/content/mechanical-sounds) — BMacZero | CC0(칸 하나) | 묶음 0.1MB · `clank1` 0.7초, `lightclunk1` 0.4초, `lightclunk2` 0.3초, `rattle1` 0.8초 | -18 LUFS · 300Hz 위 0.99 · 사실상 모노(첫 것) | 기계 부딪힘 · 래칫 아홉 | — |
| A5 갱도 | [rumble fx](https://opengameart.org/content/rumble-fx) — cinameng | CC0(칸 하나) | wav 24비트 · 0:19 · 5.1MB | -31 LUFS · 300Hz 위 0.27 | 낮은 울림 19초 | 묶음 |
| A5 갱도 | [Kenney impact-sounds](https://kenney.nl/assets/impact-sounds) — Kenney | CC0(페이지 + 묶음 안 License.txt) · 부탁: "Kenney 또는 www.kenney.nl(의무 아님)" | 묶음 0.8MB · `impactMining_000` 0.9초, `impactMining_002` 0.8초 | 300Hz 위 0.03 — **폰에서 약함** · 사실상 모노(첫 것) | 곡괭이 소리 다섯 | 묶음 |
| A6 화롯불 | [Fireplace Sound loop](https://opengameart.org/content/fireplace-sound-loop) — PagDev | CC0(칸 하나) | wav 32비트 · 0:29 · 10.3MB | -41 LUFS · 300Hz 위 0.04 — **폰에서 약함** | 장작불 고리 | — |
| A6 화롯불 | [Fire Crackling](https://opengameart.org/content/fire-crackling) — AntumDeluge | CC0(칸 하나) | wav · 0:02 · 0.3MB | -32 LUFS · 300Hz 위 0.16 · 사실상 모노 | 타닥거리는 불 | — |

환경음에서 눈여겨볼 것:
- 첫 게임이 쓰는 셋(Loopable Dungeon Ambience · Dripping water loop · rumble fx)을 그대로 쓸 수 있다 — 다만 Loopable Dungeon Ambience는 300Hz 위가
  0.03이라 폰에서는 물방울만 들린다.
- 짧은 조각(권양기 1.8초 · 나무 삐걱 6.6초 · 마른 잎 · 곡괭이)은 그대로 고리로 돌리지 않고 **20~30초 바탕에 흩는다**(첫 게임의 `scatter` — 자리 · 크기는 표).
  갱도는 "권양기 사슬 + 곡괭이 + 낮은 울림"을 한 고리로 섞는 안이 이름("권양지기")과 맞는다.
- 숲의 새소리는 "해 질 녘 남보라 · 조용함"과 어긋날 수 있다 — 귀뚜라미 · 나무 삐걱 쪽이 세계관 9절("나무 비틀림")에 가깝다.
- 큰 녹음(Thimras의 Park ambiences — 바람 74MB · 냇물 99MB WAV, CC0)은 이번에 받지 않았다. 냇물이 필요하면 그때.

### 3.3 효과음(G3 · G4 · G6 · G7 · G8 · G10 · G11)
| 칸 | 후보 — 작가 | 라이선스 | 원본 | 잰 것 | 안에 든 것 | 쓰던 출처 |
|---|---|---|---|---|---|---|
| S1 날 | [20 Sword Sound Effects (Attacks and Clashes)](https://opengameart.org/content/20-sword-sound-effects-attacks-and-clashes) — StarNinjas | CC0(칸 하나) | 묶음 0.1MB · 들어 본 4개 0.6~1.1초 | — | 칼 휘두름 10 + 맞부딪힘 10 | — |
| S1 날 | [Fantasy Sound Effects (Tinysized SFX)](https://opengameart.org/content/fantasy-sound-effects-tinysized-sfx) — Vehicle | CC0(칸 하나) | 묶음 13.2MB · 들어 본 5개 0.5~2.0초 | — | 베기 · 화살 · 화살통 · 칼 · 가죽 등(가공 없는 녹음) | — |
| S1 날 | [80 CC0 RPG SFX](https://opengameart.org/content/80-cc0-rpg-sfx) — rubberduck | CC0(칸 하나) | 묶음 1.8MB · 들어 본 8개 0.3~1.1초 | 48k → 44.1k로 | 날 3 · 사슬 3 · 주문 9 · 생물 22 · 돌 4 등 여든 | — |
| S1 둔기 | [37 hits/punches](https://opengameart.org/content/37-hitspunches) — Independent.nu | CC0(칸 하나) | 묶음 1.7MB · 들어 본 5개 0.8~1.4초 | — | 타격 · 주먹 서른일곱 | — |
| S1 둔기 | [10 Impact/Shield Blocks](https://opengameart.org/content/10-impactshield-blocks) — StarNinjas | CC0(칸 하나) | 묶음 0.1MB · 들어 본 4개 0.5~0.9초 | — | 방패 막기 · 타격 열 | — |
| S1 휘두름 | [Swishes Sound Pack](https://opengameart.org/content/swishes-sound-pack) — artisticdude | CC0(칸 하나) | 묶음 0.4MB · 들어 본 5개 0.1~0.2초 | — | 가벼운 4 + 무거운 9 휘두름 | 묶음 |
| S1 활 | [Fantasy Weapons and Apparel SFX Library](https://opengameart.org/content/fantasy-weapons-and-apparel-sfx-library) — Vehicle | CC0(칸 하나) | 묶음 12.6MB · 들어 본 5개 0.5~1.3초 | — | 화살 · 화살통 · 칼집 · 장화 | — |
| S1 둔기 | [Kenney impact-sounds](https://kenney.nl/assets/impact-sounds) — Kenney | CC0(페이지 + 묶음 안 License.txt) · 부탁: "Kenney 또는 www.kenney.nl(의무 아님)" | 묶음 0.8MB · 들어 본 5개 0.1~0.5초 | — | 쇠 · 판 · 주먹 · 나무 · 부드러운 타격(세기 셋) | 묶음 |
| S1 날 | [Kenney rpg-audio](https://kenney.nl/assets/rpg-audio) — Kenney | CC0(페이지 + 묶음 안 License.txt) · 부탁: "Kenney 또는 www.kenney.nl(의무 아님)" | 묶음 1.0MB · 들어 본 3개 0.2~0.6초 | 48k → 44.1k로 | 베기 · 뽑기 · 찍기 | 묶음 |
| S1 활 | [Arrow Loose and Flyby](https://freesound.org/people/saturdaysoundguy/sounds/394180/) — saturdaysoundguy(freesound) | CC0(소리 페이지) | mp3 미리 듣기만 · 0.64초 · **원본은 로그인해야 받는다** | — | 활시위를 놓음 + 스쳐 지나감 | — |
| S1 활 | [Bow Release Hit](https://freesound.org/people/EminYILDIRIM/sounds/536068/) — EminYILDIRIM(freesound) | CC0(소리 페이지) | mp3 미리 듣기만 · 0.23초 · **원본은 로그인해야 받는다** | — | 놓음 + 맞음, 아주 짧다 | — |
| S1 활 | [Bow Release (Bow and Arrow) 3](https://freesound.org/people/Ali_6868/sounds/384918/) — Ali_6868(freesound) | CC0(소리 페이지) | mp3 미리 듣기만 · 1.0초 · **원본은 로그인해야 받는다** | — | 활 놓는 소리 | — |
| S2 마법 | [Magic Spell SFX](https://opengameart.org/content/magic-spell-sfx) — JaggedStone | CC0(칸 하나) | 묶음 0.1MB · 들어 본 4개 1.4~2.4초 | — | 주문 소리 일곱(JaggedStone) | 작가 |
| S2 얼음 | [Freeze Spell](https://opengameart.org/content/freeze-spell-0) — artisticdude | CC0(칸 하나) | 묶음 0.6MB · 들어 본 1개 2.1~2.1초 | 48k → 44.1k로 | 얼음 주문(artisticdude) | 작가 |
| S2 얼음 | [Ice breaking/shattering](https://opengameart.org/content/ice-breakingshattering) — IgnasD | CC0(칸 하나) | 묶음 0.1MB · 들어 본 3개 0.4~1.0초 | — | 얼음 깨짐 | — |
| S2 불 | [Catching fire](https://opengameart.org/content/catching-fire) — themightyglider | CC0(칸 하나) | 묶음 0.0MB · 들어 본 1개 0.5~0.5초 | 24k → 44.1k로 | 불이 붙는 소리(themightyglider) | 작가 |
| S2 불 | [Flare ignition](https://opengameart.org/content/flare-ignition) — qubodup | CC0(칸 하나) | 묶음 0.2MB · 들어 본 1개 1.2~1.2초 | — | 불꽃 점화(qubodup) | 작가 |
| S2 뿌리 | [Earth Element Magic Spell](https://opengameart.org/content/earth-element-magic-spell) — qubodup | CC0(칸 하나) | 묶음 0.7MB · 들어 본 1개 1.9~1.9초 | 96k → 44.1k로 | "뿌리 · 땅이 바스러지는 소리 같다"(qubodup) | 작가 |
| S2 흡수 | [Energy Drain](https://opengameart.org/content/energy-drain) — qubodup | CC0(칸 하나) · 부탁: "Just mention: qubodup" | 묶음 0.4MB · 들어 본 1개 3.0~3.0초 | — | 기운을 빨아들임(qubodup) | 작가 |
| S2 회복 | [Cure Magic](https://opengameart.org/content/cure-magic) — Someoneman | CC0(칸 하나) | 묶음 1.6MB · 들어 본 3개 1.5~2.1초 | — | 회복 주문 | — |
| S3 발소리 | [Different steps on wood, stone, leaves, gravel and mud](https://opengameart.org/content/different-steps-on-wood-stone-leaves-gravel-and-mud) — TinyWorlds | CC0(칸 하나) | 묶음 0.1MB · 들어 본 5개 0.2~0.7초 | — | 나무 · 돌 · 잎 · 자갈 · 진흙 여덟 | — |
| S3 발소리 | [Fantozzi's Footsteps (Grass/Sand & Stone)](https://opengameart.org/content/fantozzis-footsteps-grasssand-stone) — Fantozzi | CC0(칸 하나) | 묶음 0.5MB · 들어 본 4개 0.4~0.4초 | — | 풀/모래 · 돌 열둘 | — |
| S3 발소리 | [50 RPG sound effects](https://opengameart.org/content/50-rpg-sound-effects) — Kenney | CC0(칸 하나) · 부탁: "Credit "Kenney.nl" or "www.kenney.nl", this is not mandatory." | 묶음 0.7MB · 들어 본 6개 0.2~1.4초 | 48k → 44.1k로 | 발소리 10 · 문 · 천 · 칼 등 쉰(Kenney) | 묶음 |
| S3 착지 | [Jump Landing Sound](https://opengameart.org/content/jump-landing-sound) — MentalSanityOff | CC0(칸 하나) | 묶음 0.0MB · 들어 본 1개 0.4~0.4초 | 48k → 44.1k로 | 착지 | 묶음 |
| S3 발소리 | [Kenney impact-sounds](https://kenney.nl/assets/impact-sounds) — Kenney | CC0(페이지 + 묶음 안 License.txt) · 부탁: "Kenney 또는 www.kenney.nl(의무 아님)" | 묶음 0.8MB · 들어 본 6개 0.1~0.8초 | — | 돌 · 풀 · 나무 · 눈 · 천 발소리 다섯씩 | 묶음 |
| S4 적 | [35 wooden cracks/hits/destructions](https://opengameart.org/content/35-wooden-crackshitsdestructions) — Independent.nu | CC0(칸 하나) | 묶음 3.9MB · 들어 본 5개 1.8~2.6초 | — | 나무 갈라짐 · 부서짐 서른다섯 | — |
| S4 적 | [80 CC0 creature SFX](https://opengameart.org/content/80-cc0-creature-sfx) — rubberduck | CC0(칸 하나) | 묶음 1.9MB · 들어 본 5개 0.4~0.9초 | 48k → 44.1k로 | 생물 소리 여든(귀여운 10 · 다침 5 · 으르렁 3) | — |
| S4 적 | [80 CC0 creture SFX #2](https://opengameart.org/content/80-cc0-creture-sfx-2) — rubberduck | CC0(칸 하나) | 묶음 1.9MB · 들어 본 4개 0.2~0.7초 | 48k → 44.1k로 | 생물 소리 여든 2(공격 5 · 쓰러짐 4 · 발 구름 1) | — |
| S4 적 | [Monster Sound Pack, Volume 1](https://opengameart.org/content/monster-sound-pack-volume-1) — Ogrebane | CC0(칸 하나) | 묶음 2.0MB · 들어 본 4개 0.3~0.8초 | — | 으르렁 · 끙 · 쓰러짐 | — |
| S4 보스 | [CC0 Deep Monster Roar](https://opengameart.org/content/cc0-deep-monster-roar) — trazzz123 | CC0(칸 하나) | 묶음 1.3MB · 들어 본 1개 7.2~7.2초 | — | 깊은 포효 하나 | — |
| S5 문 | [Stone Door](https://opengameart.org/content/stone-door) — bonebrah | CC0(칸 하나) | 묶음 0.0MB · 들어 본 1개 1.6~1.6초 | — | 돌문 | — |
| S5 문 | [Earthquake and Open sesame](https://opengameart.org/content/earthquake-and-open-sesame) — mieki256 | CC0(칸 하나) | 묶음 0.5MB · 들어 본 1개 5.3~5.3초 | — | 땅울림 + 큰 문이 열림 | — |
| S5 문 | [Moving Boulder](https://opengameart.org/content/moving-boulder) — themightyglider | CC0(칸 하나) | 묶음 0.0MB · 들어 본 2개 0.7~0.7초 | 48k/96k → 44.1k로 | 돌이 밀리는 소리 둘 | 작가 |
| S5 레버 | [10 Clicks and Switches](https://opengameart.org/content/10-clicks-and-switches) — StarNinjas | CC0(칸 하나) | 묶음 0.1MB · 들어 본 4개 0.1~0.3초 | — | 딸깍 · 스위치 열 | — |
| S5 쇠 | [100 CC0 metal and wood SFX](https://opengameart.org/content/100-cc0-metal-and-wood-sfx) — rubberduck | CC0(칸 하나) | 묶음 2.0MB · 들어 본 6개 0.2~1.1초 | 48k → 44.1k로 | 쇠문 · 자물쇠 · 망치 · 나무 부서짐 백 | — |
| S5 레버 | [Kenney rpg-audio](https://kenney.nl/assets/rpg-audio) — Kenney | CC0(페이지 + 묶음 안 License.txt) · 부탁: "Kenney 또는 www.kenney.nl(의무 아님)" | 묶음 1.0MB · 들어 본 4개 0.3~0.9초 | 48k → 44.1k로 | 걸쇠 · 딸깍 · 삐걱 · 문 | 묶음 |
| S5 수레 | [minecart.wav](https://freesound.org/people/wmquincy101/sounds/351382/) — wmquincy101(freesound) | CC0(소리 페이지) | mp3 미리 듣기만 · 16.5초 · **원본은 로그인해야 받는다** | — | 광차 16.5초 | — |
| S6 UI | [Chimey UI Sounds](https://opengameart.org/content/chimey-ui-sounds) — MouseBYTE | CC0(칸 하나) | 묶음 0.4MB · 들어 본 6개 1.2~1.8초 | — | 종소리풍 UI 일곱(확인 · 취소 · 저장 · 레벨 업 · 잠) | — |
| S6 UI | [7 Assorted Sound Effects (Menu, Level Up)](https://opengameart.org/content/7-assorted-sound-effects-menu-level-up) — Joth | CC0(칸 하나) | 묶음 0.6MB · 들어 본 4개 0.7~6.6초 | — | 레벨 업 · 기술 배움 · 줍기 · 메뉴 | — |
| S6 UI | [UI Sound Effects (Button Clicks, User Feedback, Notifications)](https://opengameart.org/content/ui-sound-effects-button-clicks-user-feedback-notifications) — Robin Lamb | CC0(칸 하나) | 묶음 0.2MB · 들어 본 5개 0.4~2.0초 | — | VCSL · VSCO 2 CE 악기로 만든 UI 소리 | — |
| S7 종 | [Bell dings/chimes](https://opengameart.org/content/bell-dingschimes) — PWL | CC0(칸 하나) | 묶음 0.4MB · 들어 본 4개 1.4~2.3초 | — | 가늘고 짧은 종 넷 | — |
| S7 종 | [Kenney impact-sounds](https://kenney.nl/assets/impact-sounds) — Kenney | CC0(페이지 + 묶음 안 License.txt) · 부탁: "Kenney 또는 www.kenney.nl(의무 아님)" | 묶음 0.8MB · 들어 본 3개 0.3~1.5초 | — | 종을 치는 소리 다섯 | 묶음 |
| S7 종 | [Death Knell - Totenglocke](https://freesound.org/people/donStevo/sounds/553299/) — donStevo(freesound) | CC0(소리 페이지) | mp3 미리 듣기만 · 53.1초 · **원본은 로그인해야 받는다** | — | 죽음을 알리는 종(Death Knell)의 녹음 53초 — 이름이 게임과 같다 | — |
| S7 종 | [G20-07-Church Bell.wav](https://freesound.org/people/craigsmith/sounds/438222/) — craigsmith(freesound) | CC0(소리 페이지) | mp3 미리 듣기만 · 56.9초 · **원본은 로그인해야 받는다** | — | 교회 종 57초 | — |
| S7 종 | [BELL.wav](https://freesound.org/people/kgeshev/sounds/378799/) — kgeshev(freesound) | CC0(소리 페이지) | mp3 미리 듣기만 · 4.5초 · **원본은 로그인해야 받는다** | — | 종 한 번 4.5초 | — |

효과음에서 눈여겨볼 것:
- **이미 쓰는 묶음만으로 채워지는 칸**: 발소리(Kenney Impact Sounds의 돌 · 풀 · 나무 · 눈 · 천 다섯씩, Kenney RPG의 `footstep00~09`), 둔기 · 맨손 · 방패
  (Impact Sounds의 쇠 · 판 · 주먹 · 나무 — 세기 셋), 휘두름의 무게(Swishes의 가벼운 4 + 무거운 9 — 지금은 `swish-12` 하나만 쓴다), 날(Kenney RPG의
  `knifeSlice` · `drawKnife` · `chop`), 레버 · 문(RPG의 걸쇠 · 삐걱 · 문), 종(Impact Sounds의 `impactBell_heavy` 다섯), 착지(Jump Landing Sound).
  → **새 출처 없이 G3의 반 · G6 · G8의 반이 된다.**
- **활 놓는 소리는 한 줄짜리 CC0가 없다.** OpenGameArt의 활 소리는 artisticdude의 Battle Sound Effects 하나인데 라이선스 다섯(CC-BY 3.0 · CC-BY-SA 3.0 ·
  CC0 · GPL 2.0 · GPL 3.0)을 함께 걸었다 — 규칙 밖(8절 6). Fantasy Weapons and Apparel에는 화살 깃 · 화살통만 있다. freesound의 CC0 셋은 페이지로 확인했지만
  원본은 계정이 있어야 받는다(8절 7). 그도 아니면 합성(6절).
- **Energy Drain**: 페이지의 라이선스 칸은 CC0 하나이고 본문에 "2024-06-23: terms changed to CC0. Restrictions in the 7z file can be ignored."라고 적혀
  있지만, **묶음 안 `license.txt`는 옛 CC BY-SA 3.0 그대로다.** 페이지의 말을 따르면 CC0 — 꺼림칙하면 합성 흡수음(지금 것)을 그대로 둔다. 쓰면 "qubodup"을 적는다.
- 세계관 9절: 뿌리 곁 = 낮은 진동 · 마찰, 움직임 = 나무 비틀림, 오래된 뿌리 = 마른 갈라짐, **숨소리 · 심장은 조심**. 그래서 적의 쓰러짐은 으르렁 묶음보다
  35 wooden cracks(나무 갈라짐) · Tree Creaking · 마른 잎이 맞고, 생물 소리는 "귀여운" 것만(산 것 — 이끼먹이 · 주민).
- 큰 묶음 Medieval sound effects(Still North Media — 무기 맞부딪힘 · 질감, CC0, 7z 74~90MB 넷)는 이번에 받지 않았다. 쇠뇌 소리가 필요하면 여기부터 본다.
- 96kHz · 48kHz · 24kHz 원본이 섞여 있다 → 모두 44.1kHz 모노 16비트로(변환 스크립트).

### 3.4 CC-BY 대안(크레딧이 **의무** — 사장이 받아들일 때만. 지금은 쓰지 않는다)
| 칸 | 후보 — 작가 | 라이선스(페이지) | 크레딧으로 적어야 할 것 | 비고 |
|---|---|---|---|---|
| M7 문지기 | [Colossal Boss Battle Theme](https://opengameart.org/content/colossal-boss-battle-theme) — Matthew Pablo | CC-BY 3.0 | 페이지: "Please read this page for attribution instructions: http://www.matthewpablo.com/services" — **그 페이지는 열어 보지 못했다(문구 확인 못 함)** | 합창 · 큰 북의 관현악. zip 49.8MB |
| M3~M6 | [Desolate](https://opengameart.org/content/desolate) — Matthew Pablo | CC-BY 3.0 | 위와 같음(확인 못 함) | 긴장감 있는 앰비언트, zip 34.5MB |
| S7 종 | [Tolling Bell SFX](https://opengameart.org/content/tolling-bell-sfx) — Fun Gi Development | CC-BY 3.0 | 페이지에 문구 없음 → "Tolling Bell SFX by Fun Gi Development (CC BY 3.0), opengameart.org" + 바꾼 것 | 먼 종 · 밝은 종 · 넓힌 종 셋 |
| S1 활 | [Archers shooting](https://opengameart.org/content/archers-shooting) — copyc4t | CC-BY 3.0 | 페이지: 이름은 소문자 "copyc4t" + 본명(Paolo D'Emilio) 또는 "from OpenGameArt". **재료가 된 freesound 소리(CC-BY 포함)의 크레딧도 따라온다** | 여럿이 함께 쏘는 소리 — 한 발에는 안 맞을 수 있다 |

CC-BY를 쓰면 게임 안 크레딧 화면(또는 고지 화면)에 작가 · 제목 · 라이선스 · 바꾼 것을 적어야 한다 — 지금 게임에는 그 화면이 없다(일이 는다).

## 4. 미리 듣기 조각
- 자리: 레포 밖, 이 세션의 임시 폴더 `scratchpad/sound/`(세션이 끝나면 사라진다 — 다시 만들려면 표의 URL에서)
  — 조각 227개(ogg 220 + freesound 미리 듣기 mp3 7) · 23MB, `manifest.json`(파일 · 칸 · 출처 URL · 라이선스 · 확인한 날 · 원본 파일 · 잰 값) ·
  `index.html`(칸마다 늘어놓은 듣기 페이지 — 그 폴더에서 열면 된다).
- 음악: 30초 조각(곡의 1/4 자리 또는 20초부터) · −16 LUFS. 환경음: 20초 · −23 LUFS. 효과음: 전체(6초까지) · 봉우리 −1dB. **원본 크기 · 길이와 다르다.**
- 받은 것은 **라이선스 칸이 CC0 하나뿐인 페이지 88곳 + Kenney 묶음 넷**뿐이다(받기 전에 페이지를 다시 읽어 확인 — 하나도 어긋나지 않았다).
  freesound 일곱은 사이트가 내는 미리 듣기 mp3다(원본 아님).
- 레포에는 아무것도 넣지 않았다. 고른 뒤에 표의 URL로 다시 받는다 — 원본은 커밋하지 않는다(산출물과 출처만).
- 첫 게임 0234처럼 "칸마다 후보 + 지금 소리 + 이걸로/이 중엔 없음"을 고르는 듣기 페이지(답이 남는 것)가 필요하면 다음 일로 만든다(8절 8).

## 5. 넣는 길(계획만)
### 5.1 파이프라인
- **`tools/audio/make_audio.py`를 이 레포에 새로**(첫 게임 것을 옮긴다 — 지금 이 레포는 첫 게임의 WAV를 손으로 복사해 왔다). 표가 원본:
  `SFX`(게임 이름 · 출처 묶음 · 파일들 = 변형 · 최대 길이) · `MUSIC` · `AMB`(`loop` | `scatter`) → `assets/sfx/<이름>_<n>.wav` ·
  `assets/music/<이름>.ogg` + `.mp3`. 원본 묶음은 `assets/vendor/`(gitignore) 또는 임시 폴더에 — 커밋하지 않는다.
- 효과음: 앞 빈 곳 · 꼬리(−40dB) 자르기 → 끝 5ms 줄이기 → **봉우리 −1dBFS** → 44.1kHz 모노 16비트 WAV. 소리마다의 크기는 지금처럼 `sfx.rs` 표의 곱.
- 음악: 44.1kHz로 → 옆/가운데 비가 −30dB 아래면 모노 → 앞뒤 5ms → **−19dB RMS + 미리 보는 리미터**(첫 게임 0154의 값 — 봉우리 −1dBFS 안) →
  ogg q4 · mp3 V5 · 메타데이터 지움. 환경음: 모노 · **−24dB RMS**(드문 봉우리는 봉우리에서 멈춘다) · 짧은 조각은 24초 바탕에 흩기.
- 스크립트가 **300Hz 위의 몫**을 찍고, 0.12 아래의 곡 · 환경음은 경고한다(이번에 잰 것을 규칙으로).
### 5.2 코드(제안 — 고른 뒤 새 번호에서)
- `sfx.rs`: `FILES`에 줄 + 새 `Id`. 무기 종류마다의 휘두름 · 맞힘은 `app/cue.rs`의 `CueCtx`에 든 무기의 종류를 더하고 종류 → 소리의 와일드카드 없는
  match 하나(소리는 앱의 것 — 0278 R17). `cue_snapshot.txt`는 일부러 다시 쓴다(`CUE_WRITE=1`) — 바뀐 줄을 커밋에 적는다.
- 음악 · 환경음: 첫 게임 `music.rs`의 꼴(곡 enum + `file()`은 `_` 없이 · 순수한 `choose(&Listen) -> Choice` + 시험 · 교차 · 덕킹 · 들을 때 읽고 놓기 ·
  환경음은 둘째 층). 지역의 곡 · 환경음은 **`StageDef`의 칸 둘**(표 한 줄 — 새 지역은 컴파일러가 묻는다). 문지기 곡은 깨어나는 동안 미리 읽고 2단계에서 교차.
- 발소리: 걸음의 시계(`gait.rs` — 쌓는 걸음 시각)에서 발이 닿는 때를 셈하는 순수 함수 + 시험 → 앱이 듣고 낸다(월드에 소리를 넣지 않는다). 바닥의 종류는
  지금 그림의 것(`scenery::FloorLook` — 지역마다)뿐이라, 지역 단위로 고르거나 스테이지 표에 칸을 더한다.
- 설정: "음악 크기" 줄(prefs 칸을 뒤에 하나 — `MAGIC` 그대로) + 글 두 언어. 환경음은 지금처럼 "소리 크기"를 따른다.
- 안전망: `every_event_sounds_or_is_silent_on_purpose` · `the_cue_table_matches_its_snapshot` · 골든 둘(소리는 월드 밖이라 그대로여야 한다).
### 5.3 플랫폼마다의 형식
| | 효과음 | 음악 · 환경음 |
|---|---|---|
| 웹 | WAV — 바이너리 안(지금과 같다) | **mp3를 따로 받는다**(들을 때 — 지역 전환의 검은 화면에서). 이 레포의 첫 "실행 중에 읽는 파일": `tools/web/assemble.sh`가 `dist/music/`에 복사, `sw.js`는 미리 담지 않고 들은 것만 캐시 |
| Android · PC · iOS | WAV — 바이너리 안 | **ogg를 바이너리에**(`include_bytes!`) — APK · PC 묶음 · ipa에 assets 폴더를 새로 넣지 않아도 된다(0135 · 0136의 묶기 그대로). 풀기는 들을 때 |
- 엔진의 제약(KB `reference/macroquad/audio.md`): 네이티브는 wav · ogg만, 곡을 통째로 f32 스테레오로 푼다(**1분 ≈ 21MB**), 스트리밍 없음, 푸는 동안 멈칫
  (1분 48초 ≈ 0.2초 — PC 기준, 핸드헬드는 더). 그래서 곡은 **60~110초 고리**, 동시에 쥐는 것은 **곡 둘 + 환경음 하나**(≈ 60~80MB)까지.
### 5.4 크기 예산(웹)
지금 `knellroot.wasm` 12.8MB(그 안의 효과음 0.43MB).
| | 지금 | 제안 상한 | 어림 |
|---|---|---|---|
| 효과음(wasm 안) | 0.43MB · 16개 | **2.0MB** | 60~70개 × 평균 0.25초 ≈ 1.5MB. 첫 받기 +1.5MB |
| 환경음 | 0(합성) | **2MB**/형식 | 여섯 고리 × 20~30초 모노 ≈ 0.2~0.35MB씩 |
| 음악 | 0 | **13MB**/형식 | 열 곡 × 60~110초 ≈ 0.8~1.5MB씩 + 짧은 곡 셋. 첫 게임은 곡 23 + 환경음 4가 형식마다 약 30MB였다 |
| 웹의 첫 받기 | 12.8MB | **+3MB 안** | 효과음 + 타이틀 곡 하나 + 환경음 하나. 지역마다 1.5~2.5MB씩 더 받는다 |
| 네이티브 바이너리 | — | **+17MB 안** | 곡 + 환경음의 ogg(처음에는 "효과음 + ogg 전부"였다 — 명진 2026-12-30 "효과음은 빼고 세자", 효과음은 위의 제 상한이 묶는다) |
### 5.5 `assets/LICENSES.md`에 적을 줄(꼴 — 고른 것만)
- `sfx/<이름>_*.wav` | 작가, [묶음 이름](페이지 URL)(`원본 파일들` → 무엇), 받은 날 | CC0 1.0(OpenGameArt 페이지 라이선스 칸 "CC0" 하나뿐 / Kenney는 묶음 안
  `License.txt`) — 크레딧 의무 없음, 부탁 문구가 있으면 그대로 | `tools/audio/make_audio.py`의 어느 표 · 자르고 맞춘 것
- `music/<이름>.ogg|mp3` | 작가, [곡 이름](URL)(받은 파일 이름), 받은 날 | CC0 1.0(…) | 모노/스테레오 · −19dB RMS · 고리 다듬기
- 합성 줄을 지금의 24가지로 고친다. 크레딧 화면이 생기면 고마움으로 같은 이름들을 적는다(CC0라 의무는 아니다).
### 5.6 일의 어림(세션 = 한 번의 작업, 판정 전까지)
| 빈 곳 | 일 | 어림 |
|---|---|---|
| G1 환경음 | 변환 도구 + 환경음 층 + `StageDef` 칸 + 여섯 고리 | 1 |
| G2 음악 뼈대 | `music.rs`(고르기 · 교차 · 덕킹 · 읽기) + 설정 줄 + 웹 받기 · 캐시 + 세 플랫폼 묶기 확인 + 곡 넷 | 2 |
| G3 무기 타격 | 표 줄 20~30 + 종류 match + 스냅숏 다시 쓰기 + 발사 다섯 꼴 | 1 |
| G4 타입 | 표 줄 6~8 + `ail_sound` · `field_sound` · 스킬 짝 고치기 | 0.5 |
| G5 지역 곡 | 곡 다섯 + 고르기 규칙(G2 뒤) | 0.5 |
| G6 발소리 | 걸음 듣기 + 바닥 종류 + 변형 넷씩 | 1 |
| G7 · G8 · G9 · G10 | 표 줄 + 자리마다 한 줄 | 각 0.3~0.5 |
| 듣기 페이지(답이 남는 것) | 조각 + 지금 소리 + 고르기 | 0.5 |

## 6. 바깥 에셋 없이 가는 길(합성을 더 낫게 — 가장 싸고 가장 안전하다)
지금도 소리의 2/3가 합성이다(순수 함수 · 시험이 붙고 · 파일 0 · 라이선스 0). 다음은 파일 없이 된다:
- **지역 환경음**: 지금 고리의 틀(걸러 낸 소음 + 겹)에 지역마다 겹을 바꾼다 — 숲 = 느린 돌풍 + 드문 나무 삐걱, 마을 = 높은 틈바람 + 덜컹, 정원 = 물방울
  (짧은 사인 핑 · 지수 감쇠, 자리는 씨앗으로), 갱도 = 낮은 웅 + 불규칙한 쇠 딸깍(어긋난 배음). 길이를 24~36초로 늘리고 종은 고리마다 한 번이 아니게.
- **무기의 휘두름**: 무게 셋(가벼움 · 보통 · 무거움)을 길이 · 대역만 바꿔 미리 만든다(엔진에 음높이 인자가 없다 → 시작할 때 벌로).
- **활 · 쇠뇌 · 마법 발사**: 시위 = 짧은 '팅' + 바람, 쇠뇌 = 딸깍 + 둔한 '턱', 마법탄 = 위로 미끄러지는 사인 + 반짝, 저주탄 = 아래로. (활은 CC0 한 줄짜리가 없어 여기가 가장 깨끗하다.)
- **타입**: 불 = 걸러 낸 소음의 화륵(쉼 소리의 앞부분이 이미 그것), 서리 = 높은 유리 겹 + 딸깍, 뿌리 = 낮은 마찰 + 마른 갈라짐(짧은 소음 알갱이).
- **발소리**: 바닥마다 다른 대역의 짧은 소음 탁(돌 = 높고 짧게, 흙 = 낮고 둔하게, 나무 = 가운데 + 울림, 물 = 찰박).
- **음악까지 합성으로**: 종 · 드론의 느린 생성 음악(씨앗이 정한 음들 — `tools/`에서 미리 구워 ogg로)도 된다. 다만 곡의 질은 사람이 만든 CC0 곡에 못 미칠 수 있고
  Claude는 듣지 못한다 — 사장이 들어 보고 정한다. CC0 악기 표본 묶음 **VCSL**(Versilian Community Sample Library — 저장소 `LICENSE`가 CC0 1.0, README "no royalties,
  no credit, no special terms" — 확인함. 어떤 악기가 들었는지는 이 세션에서 저장소 목록을 열지 못해 **확인 못 함**)로 굽는 길도 있다.
- 값: 합성이 늘면 시작할 때 만드는 시간이 는다(지금 24개) → 긴 것(환경음 · 곡)은 도구가 미리 구워 파일로. 그래도 출처는 "이 레포의 코드" 한 줄이다.

추천: **환경음 · 발소리 · 발사 · 타입은 합성을 먼저 해 보고**(되돌리기 싸다), 타격의 몸(날 · 둔기)과 음악은 CC0 파일로. 같은 칸에 합성과 파일을 나란히 듣기 페이지에 올려 고른다.

## 7. 버린 출처 · 확인 못 한 것
| 출처 | 어떻게 됐나 | 까닭 |
|---|---|---|
| OpenGameArt의 **여러 라이선스 페이지** — Evil temple Ambiance loop · Town in ruins loop · Spell sounds · Completion sound · Point bell · Footsteps Leather/Cloth/Armor(모두 CC0 + OGA-BY 3.0), Battle Sound Effects(다섯), Mysterious Ambience song21 · Society In Ruins · 10 Fanfares(넷), Memories of Am town · Remembrance · Ambient Soundscape(CC-BY 3.0 + CC0) | 뺌 | KB · 첫 게임의 규칙: 라이선스가 하나뿐인 페이지만(어느 파일이 어느 쪽인지 갈리지 않는다). CC0가 든 묶음이라 사장이 허락하면 다시 본다(8절 6) |
| 첫 게임이 **이미 쓰는 곡**(First Light Particles · A Small Fire Will Do · Meadow Thoughts · The Seeing Pool · Boss Battle Music 등 23곡) | 표에 넣지 않음 | 라이선스는 깨끗하다(CC0 — 첫 게임 `LICENSES.md`). 같은 곡이 두 게임에서 나도 되는지가 먼저다(8절 5). 된다면 화로 · 문지기에 바로 쓸 수 있다 |
| freesound.org | 일곱 줄만(활 · 종 · 광차) — **미리 듣기 mp3만** | 소리 페이지마다 CC0를 확인했지만 원본은 로그인해야 받는다(계정을 만들지 않는다) |
| itch.io의 CC0 에셋 목록 | **확인 못 함** | 봇 확인 화면("Just a moment…")만 온다 — 돌아가지 않았다 |
| Pixabay · Sonniss(GDC 묶음의 라이선스 글) · Musopen · Zapsplat | **확인 못 함**(403) | 라이선스 글을 읽지 못해 후보에 넣지 않았다 |
| Incompetech · FreePD | **확인 못 함**(연결이 끊김) | 위와 같음 |
| Medieval sound effects(Still North Media) · Park ambiences(Thimras) · Fire Staff(LEGIT Audio) | 표 밖(이름만) | 페이지는 CC0 하나 — 묶음이 커서(29~99MB) 이번에 받아 듣지 않았다 |
| VCSL(악기 표본) | 6절의 재료로만 | CC0 확인 — 안의 악기 목록은 확인 못 함 |
| 유료 팩 · 계정이 필요한 곳 | 하지 않음 | 사장이 말하기 전까지 |

## 8. 사장에게 묻는 것(체크리스트 142)
1. **음악의 양**: (가) 지역은 환경음만 · 곡은 타이틀 · 화로 · 문지기 싸움에만(추천 — "크고 조용한 어둠"에 맞고 가장 작다) / (나) 지역마다 곡도.
2. **지역 곡의 결**((나)라면): 낮은 드론 · 앰비언트(폰에서 약하다) / 선율이 있는 것(피아노 · 오르골 · 하프 · 종).
3. **문지기의 곡**: 크고 다급한 관현악 / 어둡고 느린 것. 넷이 한 곡 + 2단계 곡(추천) / 문지기마다.
4. **종**: 합성 종을 지킬까, 녹음된 종으로 바꿀까. 종 셋을 "마법 일반"에 빌려 쓰던 것(사건 20)을 줄이고 종은 박자 · 길 안내 · 종지기에만 남길까(추천).
5. **첫 게임의 곡 · 소리를 다시 써도 되나**(같은 세계의 먼 뒷이야기 — 화로에 첫 게임의 쉼터 곡이 흐르는 것).
6. **라이선스의 선**: CC0만(추천 — 지금 모든 칸에 후보가 있다) / CC-BY도(크레딧 화면이 필요하다) / 여러 라이선스 페이지 가운데 CC0가 든 것(활 소리 하나).
7. **freesound 원본**을 사장 계정으로 받아 줄 수 있나(활 셋 · 종 셋 · 광차) — 아니면 그 칸은 합성 · 다른 후보로.
8. **합성 먼저**: 환경음 · 발소리 · 발사 · 타입을 합성으로 먼저 만들어 파일 후보와 나란히 듣기 페이지에 올릴까(추천). 답이 남는 듣기 페이지를 만들까.
9. **음악 크기 설정**을 따로 둘까(추천: 둔다). 유료 팩은 쓰지 않는다 — 맞나.

## 하지 않은 것
- 게임 코드 · 에셋 · `assets/LICENSES.md` · 릴리스 글(`docs/releases/v0.9.1.md`)은 건드리지 않았다. 빌드도 돌리지 않았다.
- 귀로 듣지 않았다(못 한다) — 순위는 숫자와 글로만. 폰 스피커 · 이어폰 판정은 사람의 일.
- 고리가 정말 이음매 없이 도는지는 끝 표본과 첫 표본의 차로만 봤다(박자 · 잔향의 이음은 귀로).

## 출처
- 1차(이 레포): `src/sfx.rs` · `src/app/cue.rs` · `src/app/cue_snapshot.txt`(사건 88 × 소리) · `src/app/play.rs`(`SILENT` · `world_sounds`) · `src/app/mod.rs`(`set_sfx`) ·
  `src/stage/mod.rs`(`STAGES`) · `assets/LICENSES.md` · `docs/lore/ecology.md` 9절 · `dist/knellroot.wasm`(12.8MB, 2026-12-01)
- 1차(첫 게임 — 읽기만): `tools/audio/make_audio.py` · `src/music.rs` · `assets/LICENSES.md` · `assets/music`(곡 23 + 환경음 4 · 형식마다 약 30MB)
- KB: `guides/game-audio-without-a-composer.md`(출처 · 숫자로 거르기 · 표 + 스크립트 · 듣기 페이지 · 폰 스피커의 300Hz) · `reference/macroquad/audio.md`
  (형식 · 1분 ≈ 21MB · 푸는 동안 멈칫)
- 웹(2026-12-01에 연 것): 표의 OpenGameArt 페이지 88곳과 대안 넷(https://opengameart.org/content/…), Kenney https://kenney.nl/assets/impact-sounds ·
  rpg-audio · music-jingles · interface-sounds(+ zip 안 `License.txt`), freesound.org 소리 페이지 일곱, VCSL https://github.com/sgossner/VCSL(`LICENSE` · `README.md`),
  CC0 1.0 https://creativecommons.org/publicdomain/zero/1.0/
- 직접 실행: 후보 원본을 받아 ffmpeg · numpy로 길이 · LUFS · 봉우리 · 옆/가운데 비 · 300Hz 위의 몫 · 고리 이음매를 쟀다(값은 `manifest.json`).
