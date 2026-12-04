# 0303 — 디테일링의 소리 둘째 묶음: 둘째 듣기의 답 · 녹음 효과음 · 화로 곡 · 이김의 짧은 곡 · 크레딧

- 날짜: 2026-12-04
- 상태: 채택(개발판 — 귀의 판정 전, 체크리스트 150). 들어간 것: **녹음 효과음 열아홉 이름(파일 마흔)**, **화로 곡**, **이김의 짧은 곡**,
  설정의 **"만든 이들"(Credits)** 줄. 문지기 곡은 그대로다.
- 바탕: 0296의 "둘째 듣기"(후보 65개 — 사장의 듣기 페이지 답 2026-12-02~03), KB `reference/assets/free-game-audio-sources.md`(받을 곳),
  0296의 파이프라인(`tools/audio/make_audio.py`) · 사건 표(`app/cue.rs` — 0278 R15)

**Claude는 소리를 듣지 못한다.** 아래의 "왜"는 사장의 판정(좋다 · 아니다)과 숫자(길이 · 크기 · 대역)에서 왔다. 메모가 달린 답은 없었다.
자리에 맞는지, 섞임이 맞는지는 체크리스트 150.

## 사장의 답(방향)
| # | 물음 | 고른 것 |
|---|---|---|
| R2-1 | CC0와 CC-BY가 비슷하게 좋으면 | **CC0를 먼저 쓴다** |
| R2-2 | 문지기 곡 | **1차에서 고른 두 곡을 1 · 2단계로**(0296 그대로) — 이번 M7의 "좋다" 셋은 대안으로만 남긴다 |
| R2-3 | 화로 곡이 이번에도 마음에 들지 않으면 | **화롯불 소리만**(곡 없음) — 이번에는 넷이 "좋다"였다: 하나를 넣고 셋은 판정으로(150-1) |

후보마다의 판정(좋다 = 실음 또는 대안, 아니다 = 싣지 않음)은 듣기 페이지의 답 그대로 아래 표에 들었다.

## 무엇이 어디로
"자리"는 사건(`app/cue.rs`의 갈래) 또는 앱이 직접 내는 소리. 파일은 `assets/sfx/<이름>_<n>.ogg`(네이티브) · `.mp3`(웹), 곡은
`assets/music/<이름>.{ogg,mp3}`. 모두 `make_audio.py`의 표(`SOURCES` · `MUSIC` · `STINGS` · 새 `SFX`)에서 만든다.

| 자리(사건 → 소리 이름) | 전에 | 파일(변형) | 후보(답) | 라이선스 |
|---|---|---|---|---|
| **화로 곡**(화로 창 — `Slot::Hearth`) | 없음(화롯불만) | `hearth`(47.2초 고리) | R2-H-6 Regret - Short Emotional Piano(Wolfgang_) | CC0 |
| **이김의 짧은 곡**(핵을 쥐어 아래 길이 열림 — `StageOut::CoreTaken` → `Moment::Won`) | 없음 | `sting_won`(14.7초) | R2-M10-6 Greta Sting(Kevin MacLeod) | **CC BY 4.0** |
| 활 · 쇠뇌의 탄을 쏨(`Cast` Arrow · Bolt), 화살비(`ArrowRain`) | 쏘는 순간 무음 · 화살비는 `Dodge` | `arrow` ×3 | R2-S1a-4 WEAPArro_Five arrows whoosh by(USC) | CC0 |
| 활 · 쇠뇌를 든 손의 맞힘(`Hit` · `Crit` · `Smash` · `Break`) | `Hit` | `arrow_hit` ×1 | R2-S1a-5 WEAPArro_Hard arrow thud(USC) | CC0 |
| 날붙이(한손검 · 창 · 쌍단검 · 대검 · 낫)를 든 손의 맞힘(같은 넷) | `Hit` | `blade_hit` ×6 | R2-S1b-4 Sword Stabs or Scrapes(USC) 셋 · S1b-6 Sword that cuts · S1b-2 Machete vs. Spatula · S1b-1 3 Melee sounds | CC0 |
| 지팡이의 마법탄(`Cast` Magic) | 무음 | `magic` ×1 | R2-S2m-1 Magic SFX Sample(ViRiX) "Misc 02" | **CC BY 3.0** |
| 완드의 저주탄(`Cast` Curse) | 무음 | `curse` ×1 | R2-S2m-2 8 Magic Attacks(leohpaz) wind_01 | **CC BY 4.0** |
| 낫의 가시 씨앗(`Cast` Seed) | 무음 | `seed` ×1 | 같은 묶음 earth_02 | **CC BY 4.0** |
| 망치의 신성한 빛을 부름(`Cast` Light) | `Beat2`(종) | `light` ×1 | 같은 묶음 charge_05 | **CC BY 4.0** |
| 신성한 빛이 꽂힘(`Smite`) | `Beat3`(종) | `smite` ×1 | R2-S2m-4 Magic Smite(spookymodem) | **CC BY 3.0** |
| 되찾는 생기(`Mend`) | `Gulp` | `mend` ×1 | R2-S2h-1 Magic Words + Healing(Spring Spring) | CC0 |
| 화로에서 쉼(앱 — `take_rested`) | 합성 쉼터 종 | `rest` ×1 | R2-S2h-5 Chimes 'Dream' 1(BigSoundBank) | CC0 |
| 얼어붙음(`Ail` Frost) | `Beat3`(종) | `frost` ×3 | R2-S2i-6 Cracking ice 1(BigSoundBank) | CC0 |
| 서리를 부름(큰 기술 눈보라 `Blizzard` · 눈발 시작 `SkillStart` Snow) | `Beat3` | `ice_cast` ×1 | R2-S2i-1 Ice spells(bart) ice | CC0 |
| 서리가 무는 순간(눈발 `Skill` Snow · 서리 판 `FieldPulse` Frost) | `Beat3` | `ice_snap` ×1 | 같은 묶음 coldsnap | CC0 |
| 언 적이 깨짐(`Shatter`) | `Shell` | `shatter` ×1 | R2-S2i-3 Glass Break(Till Behrend) | CC0 |
| 뿌리(`Ail` Root · 가시 씨앗이 솟음 `Sprout` · 뿌리 판 `FieldPulse` Root · 깨어나는 숲 `GrovePulse`(마지막 고리 말고) · 기술 뿌리 솟기) | `Wake`(땅울림) | `root` ×3 | R2-S2r-3 2 wooden squish splatter sequences(Independent.nu) crack11 · 12 | CC0 |
| 땅을 치는 부서짐(기술 파문 · 땅 가르기 · 불씨 내리꽂기) | `Wake` | `earth` ×4 | R2-S2r-2 5 break, crunch impacts(Independent.nu) | CC0 |
| 무너지는 흙(기술 땅울림 · 대검의 땅 내려찍기 `Cast` Quake) | `Wake` | `rubble` ×2 | R2-S2r-4 DIRTMvmt_Falling rock & dirt debris(USC) | CC0 |
| 광차가 떠남(`CartGo` — 수레가 이미 있는 곳만) | `Thwack` | `cart` ×3 | R2-S5-4 Metal Freight Cart · S5-2 Large Cart or Ore Car Roll By · S5-3 Empty Metal Cart Rumbles By(USC) | CC0 |
| 울림 타입(`Toll`) · 기술 종 치기 · 죽음의 울림(`DeathKnell`) | `Beat` · `Beat2`(종) | `toll` ×3 | R2-S7-2 R04-59-Short Bell Tolls(USC) | CC0 |
| 큰 기술 큰 종(`GreatBell`) | `Beat` | `bell` ×1 | R2-S7-8 Bell (1 o'clock)(BigSoundBank) | CC0 |
| 길잡이 종(앱 — 길을 잃었을 때 · 지나감 · 깨어남 · 다다름 · 핵의 메아리) | 합성 종 `Knell` | `knell` ×1 | R2-S7-7 Church bell(BigSoundBank) | CC0 |

**여러 변형**(자주 나는 자리): 맞힘(날 여섯 · 화살 하나 — 화살은 후보가 하나뿐), 탄(셋), 얼어붙음 · 뿌리 · 타종 · 광차(셋), 부서짐(넷),
흙(둘). 변형은 `Sfx::play`의 옛 길 그대로 — 바로 전과 다른 것.

**맞힘의 갈래**: 사건에는 무기가 없다 — 앱이 쥔 무기의 종류로 `CueCtx::edge`(`Edge::of(Class)`: 날붙이 다섯 = `Blade`, 활 · 쇠뇌 =
`Shaft`, 망치 · 지팡이 · 완드 · 맨손(몽크) · 없음 = `Blunt`)를 채운다. 뭉툭한 맞힘은 옛 `Hit` 그대로다(뭉툭한 후보는 이번 페이지에 없었다).
둔한 `Thwack`을 맞힘 밑에 깔던 겹은 세 맞힘 모두에 그대로.

**녹음한 종(0296 142-4a · 142-4b)**: 종이 정체성인 자리 — 울림 타입 · 종 치기 · 죽음의 울림 · 큰 종 · 길잡이 종 — 만 녹음으로 바꿨다.
마법이 종을 빌려 쓰던 자리 가운데 이번에 녹음 후보가 생긴 곳(얼음 · 빛 · 꽂힘)은 그 녹음으로 옮겼다. 박자의 종(`Beat` · `Beat2` · `Beat3`)은
142-4b대로 합성으로 남는다. 합성 표 `SYNTHS`는 26 → 24(쉼터 · 큰 종이 빠졌다).

### 싣지 않은 "좋다"(대안 — `make_audio.py` `ALTERNATES`)
| 후보 | 까닭 |
|---|---|
| R2-H-1 Snowy Cozyness · H-4 Soft Mysterious Harp Loop · H-8 Midvinter | 화로 곡은 하나 — CC0가 먼저(R2-1). 셋은 CC BY(3.0 · 3.0 · 4.0) — 판정 150-1 |
| R2-M7-2 Colossal Boss Battle Theme · M7-3 Goliath · M7-4 Clash Defiant | 문지기 곡은 0296 그대로(R2-2) |
| R2-M10-1 LevelUp Sound Atmospheric | 이김의 짧은 곡은 하나(Greta Sting) |
| R2-S1a-1 Crossbow Shot | CC BY — 같은 자리에 CC0(USC 화살)가 있다(R2-1) |
| R2-S1b-5 Large Sword Rings | 울리는 날은 패링 · 튕김처럼 "막힌" 소리로 읽힌다(0284의 단검 판정) — 맞힘에 싣지 않았다 |
| R2-S2h-4 Magic SFX Sample의 Healing Full · Fire impact 1 · Ice attack 2 · Wind effects 5 | CC BY — 회복 · 얼음은 CC0 후보가 먼저, 불은 1차의 CC0 후보가 기다린다 |
| R2-S2i-2 Ice & Electricity Magic · R2-S2r-1 Growth Spell | 얼음 · 뿌리 칸이 CC0로 찼다 |
| R2-S7-1 R04-42-Deep Bell | 13초 동안 고르지 않게 거듭 치는 녹음 — 한 번만 깨끗이 자를 곳이 없었다 |
| 묶음 안에서 뺀 것: Machete의 9 · 14, `machete_vs_spatula` 나머지 | 너무 얇고 뾰족해 맞힘 크기까지 올리면 한 이름의 변형 전부가 5dB 작아졌다 |

## 화로 곡 — Regret
- **왜 이것**: 넷이 "좋다"였고, R2-1(CC0 먼저)에서 CC0는 Regret 하나다(나머지 셋은 CC BY). 47초로 짧아 풀린 메모리가 작다(스테레오 f32
  ≈ 16MB — 화로 창이 열려 있는 동안만). 같은 작가(Wolfgang_)의 곡이 이미 문지기 1단계(Battle Theme)에 있다.
- **화롯불은 밑에 남는다**: 화로 창이 열리면 화롯불 고리가 가득(`fire = 1`) 그대로, 곡은 음악 크기로 그 위에(헤드리스 `audio.js`가
  `fire === 1 && music === 'hearth'`를 본다). 화로 곡은 미리 읽지 않는다(`Warm` 다섯 그대로) — 화로 창을 열면 읽는다(웹은 그때 받는다).
- 끝이 잦아드는 곡이라 끝의 빈 곳을 자르고 첫 화음으로 이어 돈다(`MUSIC`의 `False` — Battle Theme과 같은 길).

## 이김의 짧은 곡 — Greta Sting
0296에서는 "좋다"가 없어 비웠던 자리. 문지기가 쓰러질 때는 0296의 Dark Stinger 1이 그대로 울리고, **그 뒤 핵을 쥐어 아래 길이 열리는 순간**
(`StageOut::CoreTaken`)에 Greta Sting이 울린다(덕의 길은 다른 짧은 곡과 같다 — `Moment::Won`, 미리 읽지 않음). 18초 가운데 소리는 14초까지 —
15초에서 끊고 끝 1.5초를 줄였다.

## 크레딧
- CC BY 넷(Greta Sting · Magic SFX Sample · 8 Magic Attacks · Magic Smite)의 표기 줄은 **작가가 정한 문구 그대로**(없으면 CC BY의 기본 꼴)
  `make_audio.py`의 `credit=`에 한 번 적고, 같은 글이 세 곳에 든다: 게임의 설정 → **"만든 이들"**(영어 Credits — 설정 창의 조작 설정
  바로 위, 오른쪽 칸에 머리 문단 + 줄마다 한 문단), `assets/LICENSES.md`의 출처 줄, `assets/THIRD_PARTY_LICENSES.txt`(`tools/licenses.py`가
  LICENSES에서 읽는다). 시험 `every_cc_by_credit_is_in_the_credits_and_the_licence_table`이 셋을 맞춘다.
- 줄 이름이 "크레딧"이 아닌 까닭: '딧' · '맙'이 UI 글꼴 서브셋에 없다(원본 글꼴 없이 서브셋을 다시 만들지 않으려고 글을 골랐다).
- 표기 줄이 칸보다 길어 설정 창의 오른쪽 칸도 **굴린다**(다른 탭의 칸과 같은 `pane_scroll_lines` — 스틱 · 칸 위의 휠 · 끌기). 긴 주소는
  `ui::wrap`이 **'/' 뒤에서 먼저** 줄을 바꾼다(혼자서도 줄보다 긴 조각에만 — 들던 글의 줄 바꿈은 그대로). `text_fit`의 낱말 재기도 같은 토막으로.
- CC0 출처(작가 · 페이지)는 LICENSES에 줄마다 고마움으로 남긴다(의무 아님).

## 소리를 만든 길(`make_audio.py` `SFX`)
- 받는 곳이 넓어졌다: OpenGameArt(CC0 · CC BY) · Internet Archive의 USC Optical Sound Effects Library(CC0 — 항목의 licenseurl) ·
  BigSoundBank(CC0 — 소리 페이지의 License 줄, 받는 것은 재생기의 OGG) · Incompetech(CC BY 4.0). `check`가 22곳의 페이지를 다시 열어
  라이선스를 읽었다(2026-12-04 통과). 7z 묶음은 `py7zr`로 푼다.
- 효과음: 모노 44.1kHz, 자른 구간의 첫 어택(봉우리의 20% − 3ms)부터, 앞 2ms · 끝 `tail` 페이드. 크기는 **50ms 창의 K 가중 크기가 가장 큰
  곳**을 옛 맞힘(`enemy_hit_*.wav` — −8.15dB)에 맞추고, 봉우리 −1dBFS에서 멈추되 리미터로 6dB까지 더 올린다. 그다음 한 이름의 변형을 가장
  작은 것에 맞춘다(돌아가며 날 때 크기가 튀지 않게). 그래서 `sfx.rs` `FILES`의 크기 칸은 "맞힘보다 얼마나"로 읽는다.
- 곡 · 짧은 곡은 0296 그대로(−15 LUFS + 리미터).
- 효과음은 바이너리에 든다(네이티브 ogg · 웹 mp3 — `sfx.rs`의 `clip!`): 첫 프레임 전에 다 풀기 때문이다. 곡 · 짧은 곡은 0296처럼 들을 때
  읽는다(웹은 따로 받는다).

## 크기(잰 것)
| | 앞(d87d8de) | 뒤 |
|---|---|---|
| 웹 wasm(개발판 빌드) | 13,084,947 B(gzip 6,271,898) | 13,530,915 B — **+445,968 B**(gzip 6,682,673, +410,775). 효과음 mp3 마흔 441,761 B가 거의 다다 |
| 웹이 필요할 때 받는 것 | — | `hearth.mp3` 507,300 B(화로 창) · `sting_won.mp3` 200,900 B(핵을 쥘 때) — 첫 받기는 그대로(타이틀 곡 하나) |
| 네이티브 바이너리(셈 — 빌드하지 않았다) | — | **+1,428,026 B**: 효과음 ogg 580,952 · `hearth.ogg` 616,202 · `sting_won.ogg` 230,872 |
| `make_audio.py report` | — | 효과음 ogg 0.58MB / mp3 0.44MB(예산 1.5MB) · 곡 묶음 ogg 6.15MB / mp3 6.04MB(예산 안) |

풀린 효과음은 합 48.3초(모노 f32로 약 8.5MB — 엔진이 스테레오로 쥐면 그 두 배)를 늘 쥔다. 화로 곡은 화로 창 동안 ≈ 16MB.

## 사건 표 스냅숏(`cue_snapshot.txt`)
`CUE_WRITE=1`로 다시 썼다 — **소리 칸만 135줄**, 흔들림 · 킥 · 줌 · 카메라는 한 줄도 바뀌지 않았다. 스냅숏의 맥락 넷에 날을 하나씩 줬다
(chain 0 = 뭉툭 · 1 = 날 · 2 = 화살 · 3 = 날 — 줄의 꼴은 그대로). 맞힘 넷 × 셋, 던짐 꼴 아홉, 속성 · 종 · 그 밖은 위 표의 "전에 → 뒤".
`golden_traces` · `scenario_traces` · `fx_traces` · 고정값은 그대로다(사건 · 월드 · 이펙트는 바뀌지 않았다).

## 셋째 듣기로 넘기는 빈 자리("아니다"로 비었거나 후보가 없던 곳 — 지금 소리를 그대로 낸다)
- **불**(잔불 · 불씨 · 불길 — `Ember`): 1차의 CC0 불 후보가 아직 지어지지 않았다.
- **뭉툭한 맞힘과 휘두름**(망치 · 지팡이 · 완드 · 맨손의 `Hit`, 모든 무기의 `Swing`): 이번 페이지에 후보가 없었다.
- **아직 종을 빌려 쓰는 자리**(녹음 후보 없음): 던진 창이 돌아옴 · 딱 맞춘 떼기(`Perfect`) · 궁극기 가득 · 되울림(기술 · `EchoRing`) · 기도 ·
  방패 튕김 · 던진 것이 돌아옴 · 몰아치기 · 치른 값의 마지막 고동 · 끊는 말의 시작 · 재기.
- **땅울림을 빌려 쓰는 자리**: 사슬이 끊김(`Unchain`) · 큰 기술 시작(`UltStart`) · 시드는 그늘(`Blight`).
- **광차가 오기 전의 경고**(`CartWarn` — 예고 소리 `TeleLane` 그대로).
- 회복의 둘째 후보 · 얼음의 깨짐 다른 결 · 종지기 문지기의 종은 셋째 듣기에서 함께 고른다. 이번에 새 후보는 찾지 않았다.

## 확인하지 못한 것
- **들리는 것 전부** — 체크리스트 150. 특히 **얼어붙음(`frost`) · 서리가 묾(`ice_snap`)은 크기 칸 1.0이어도 맞힘보다 11dB쯤 작다**(얇은 얼음
  소리라 리미터 6dB까지 올려도 그만큼이다 — 150-6).
- 네이티브에서 실제로 나는 소리(세션에 소리 장치가 없다), 웹의 mp3 앞 지연(Chromium은 LAME 머리로 덜어 낸다 — 다른 브라우저는 모른다).
- 네이티브 바이너리 크기는 셈이다(빌드해 재지 않았다).

## 출처
- 사장의 둘째 듣기 페이지 답(2026-12-02~03 — 질문 표와 답은 세션 폴더에, 위 표가 그 전부).
- 출처 페이지: `assets/LICENSES.md`의 `music/hearth` · `music/sting_won` · `sfx/` 줄마다(22곳 — 2026-12-04에 받고 다시 열어 읽었다).
