# 0319 — 첫 듣기의 남은 "좋다": 발소리 · 적의 목소리 · 세계의 물건 · UI

- 날짜: 2026-12-07
- 상태: 채택(개발판). 들어간 것: **녹음 효과음 열다섯 이름(변형 서른) + 첫 게임의 옛 WAV 다섯을 녹음으로 바꿈**(`ui_move` · `ui_confirm` ·
  `ui_back` · `deny` · `pickup`). 귀의 판정은 받지 않는다 — 사장이 해 보고 나쁜 것을 먼저 말한다(사장 2026-12-07: 설문 · 판정 목록 없이).
- 바탕: 0296 첫 듣기의 답(S3 발소리 · 착지 다섯 다 "좋다", S4 적의 소리 다섯 다 "좋다", S5 세계의 물건 S5-1 · 3 · 4 · 5 · 6 · 7 "좋다", S6 UI 셋 다
  "좋다" — 9절 "이번 묶음에 넣지 않은 것"), 0303 · 0317 · 0318(같은 길의 앞 묶음), 0296 8절(CC0 먼저), KB `guides/game-audio-without-a-composer.md` ·
  `reference/assets/free-game-audio-sources.md`

**Claude는 소리를 듣지 못한다.** 한 자리에 "좋다"가 여럿이면 자주 나는 자리는 변형으로 다 쓰고, 드문 자리는 숫자(크기까지 올라오나 · 원본의 바닥 잡음 ·
300Hz 위의 몫 · 길이)로 하나를 골랐다.

## 어디서 들리나
- **걸을 때마다 발소리**(달리기 · 막으며 걷기 · 뒷걸음 · 옆걸음도) — 지역의 바닥마다: 이름 없는 숲 = 낙엽 셋(`step_leaves`), 침묵의 성소 · 작업층 =
  돌 넷(`step_stone`), 떠난 마을 = 흙 넷(`step_earth`), 잔뿌리의 정원 = 이끼 · 젖은 모래 셋(`step_moss`). 물 칸에서는 전처럼 찰박만, 공중에서는 없다.
- **마른 땅에 내려앉음**(뛰고 내려옴 · 턱에서 떨어짐): 둔한 착지(`land`) + 그 바닥의 발소리 하나. 내려찍기는 전처럼 제 소리, 물이면 첨벙.
- **적이 쓰러짐**: 옛 쓰러짐 소리 위에 몸의 갈래마다 목소리 — 잔재 · 꼬투리 = 마른 나무가 꺾임 셋(`voice_wood`), 가시짐승 · 등딱지짐승 · 고요한 사슴 ·
  이끼먹이 = 짐승의 마지막 소리 셋(`voice_beast`), 되풀이꾼 · 등짐꾼 = 낮은 괴물 소리 셋(`voice_risen`). 문지기 넷은 없다(쓰러지면 싸움 곡이 내려간다).
- **문지기가 깨어남**: 낮은 땅울림 위에 깊은 포효(`roar`, 2.6초). 필드 보스 사슴은 땅울림만(사슴이 포효하지 않게).
- **장치를 당김**(성소 성벽길 끝 · 작업층 승강대 …): 쇠 걸쇠(`lever`) + 그 틱에 문이 열리며 돌문이 밀린다(`stone_door` — 전에는 상자 소리).
- **상자를 엶**: 자물쇠가 열린다(`chest_open` — 전에는 얻는 소리 `chest`. 바닥의 것을 주울 때 · 숨은 물건 · 도감 · 여정은 그대로 `chest`).
- **무기를 바꿔 듦**: 칼을 뽑는 소리 둘이 번갈아(`swap` — 전에는 메뉴의 확인).
- **화로에서 레벨을 올림**: 짧은 오름 가락(`level_up` — 전에는 사는 소리). **기술을 배우거나 올림**: 짧은 반짝임(`learn`). 상인에게 사기 · 되돌리기 ·
  상(튜토리얼)은 그대로 사는 소리.
- **메뉴**: 고르기 = 짧은 딸깍 둘이 번갈아(`ui_move`), 확인(`ui_confirm`), 뒤로 = 짧은 차임(`ui_back`), 안 됨(`deny`) — 모두 첫 게임의 WAV를 바꿨다.
- **잔불 · 아이템 줍기**: 'Item Pickup'(`pickup` — 첫 게임의 Gem collect를 바꿨다).

## 라이선스 — 2026-12-07에 페이지를 다시 열어 읽었다
쓴 출처 열셋 모두 **OpenGameArt의 라이선스 칸에 "CC0" 하나뿐**(`make_audio.py check` — 열세 곳 `ok`, 받는 주소가 그 페이지에 있다. 셋 — 굴러가는
바위 · 딸깍 열 · creature #1 — 은 받아 봤지만 숫자로 빠져 표에서 뺐다, 아래). Kenney의 묶음은 "Credit … this is not mandatory". 크레딧 의무가 없다 — 크레딧 화면은 그대로, `assets/LICENSES.md`에
출처 줄 열셋, 첫 게임 WAV 줄에서 바꾼 다섯을 지웠다. `tools/licenses.py`를 돌렸다(바뀌지 않았다 — CC BY 줄만 옮긴다). **CC-BY는 쓰지 않았다.**

## 지은 것 — 소리마다
크기는 "맞힘(옛 `enemy_hit` 0.6)보다 몇 dB"(만든 크기 + `FILES`의 크기 칸). 옛 WAV를 바꾼 자리는 옛 것의 크기를 재어 같은 크기로 들리게 했다.

| 이름 | 자리 | 원본(묶음) | 맞힘보다 | 300Hz 위 | 원본 바닥(맞춘 뒤) |
|---|---|---|---|---|---|
| `step_stone` ×4 | 성소 · 작업층의 발소리 | Fantozzi Stone L1 · L2 · R1 · R3(S3-2) | −18dB | 0.82~0.99 | −35~−40dBFS |
| `step_earth` ×4 | 마을의 발소리 | Kenney footstep00 · 01 · 04 · 08(S3-3) | −18dB | 0.35~0.51 | −50~−59 |
| `step_leaves` ×3 | 숲의 발소리 | TinyWorlds leaves01 · leaves02 · mud02(S3-1) | −18dB | 0.82~0.96 | −38~−41 |
| `step_moss` ×3 | 정원의 발소리 | Fantozzi Sand L1 · R1 · R2(S3-2) | −18dB | 0.96~0.98 | −38~−42 |
| `land` | 마른 땅에 내려앉음 | MentalSanityOff jumpland(S3-4) | −10dB | **0.01** | −45 |
| `voice_wood` ×3 | 잔재 · 꼬투리가 쓰러짐 | Independent.nu crack01 · 02 · 03(S4-1) | −4dB | 0.95 | 디지털 무음 |
| `voice_beast` ×3 | 짐승이 쓰러짐 | rubberduck #2 die_01 · 02 · 04(S4-3) | −4dB | 0.85~1.00 | −53 |
| `voice_risen` ×3 | 재활동체가 쓰러짐 | Ogrebane Monster-1 · 4 · 15(S4-4) | −4dB | 0.87~0.99 | −64~−66 |
| `roar` | 문지기가 깨어남 | trazzz123 Deep Monster Roar(S4-5) 앞 2.6초 | 0dB | 0.12 | −84 |
| `lever` | 장치를 당김 | Kenney metalLatch(S5-6) | −6dB | 0.97 | −64 |
| `stone_door` | 장치로 문이 열림 | bonebrah Stone Door(S5-1) | −1dB | **0.03** | −52 |
| `chest_open` | 상자를 엶 | rubberduck lock_open_01(S5-5) | 옛 상자와 같게(0dB) | 0.99 | −54 |
| `swap` ×2 | 무기를 바꿔 듦 | Kenney drawKnife1 · 2(S5-6) | −6dB | 1.00 | −50 · −58 |
| `ui_move` ×2 | 메뉴 고르기 | Robin Lamb click_3 · click_4(S6-3) | 옛 것과 같게(−11dB) | 1.00 | −50 · −89 |
| `ui_confirm` | 메뉴 확인 | Joth Menu Confirm(S6-2) | 옛 것보다 1dB 작게(−3dB — 0.5초로 길다) | 1.00 | −65 |
| `ui_back` | 메뉴 뒤로 | MouseBYTE Chime_Cancel 앞 0.8초(S6-1) | 옛 것과 같게(−12dB) | 1.00 | −69 |
| `deny` | 안 됨 | Joth Menu Error(S6-2) | 옛 것과 같게(−7dB) | 0.97 | −72 |
| `pickup` | 잔불 · 아이템 줍기 | Joth Item Pickup(S6-2) | 옛 것과 같게(−10dB) | 1.00 | −57 |
| `level_up` | 레벨 올리기 | Joth Level Up 앞 2초(S6-2) | 옛 사는 소리와 같게(−6dB) | 0.83 | −69 |
| `learn` | 기술 배우기 · 올리기 | Joth Ability Learn 앞 1.8초(S6-2) | 옛 사는 소리와 같게(−6dB) | 0.99 | −57 |

**폰 경고 둘**: `land`(0.01)와 `stone_door`(0.03)는 무게가 300Hz 아래뿐 — 폰 · 핸드헬드 스피커에서는 거의 안 들린다. 착지는 그래서 그 바닥의
발소리(300Hz 위 0.35~0.99)를 같이 낸다. 돌문은 같은 틱의 장치 걸쇠(0.97)가 작은 스피커의 몫이다. `roar`는 0.12로 경고 선(0.12)에 걸린다 — 같이
나는 땅울림도 낮아 폰에서는 약하다.

**발소리 · 딸깍은 기준까지 끌어올리지 않았다**: 발소리는 맞힘보다 18dB 작게 내는 소리라 리미터로 어택을 6dB까지 누를 까닭이 없다 —
`make_audio.py`의 덧 `{"lim": 1.0}`(`SOFT`)으로 봉우리까지만 올리고(누른 시간 0%), 모자란 크기는 `FILES`의 크기 칸이 맡는다. 처음 6dB로 지었을 때
흙 · 낙엽 · 정원 발소리는 소리의 50~100%를 눌렀다.

## 발소리는 앱이 낸다(월드 · 트레이스 그대로)
- 렌더의 걸음 시계(`anim::Memory`의 `gait`)가 시각을 쌓는다 — 걷는 동작(`walk` · `run` · `strafe_*` · `walk_back`, 막으며 걸으면 아랫몸의 걸음)의
  시각이 반 주기를 넘을 때마다 한 발(`gait::footfalls` — 한 주기에 두 발, 걷기 시작하는 프레임에 첫 발, 걷기 ↔ 달리기가 바뀐 프레임은 세지 않는다,
  시험 `a_walk_cycle_puts_down_two_feet`). 렌더가 `Renderer::footfalls`에 세고, 앱이 그린 뒤 `take_footfalls`로 가져가 지역의 바닥(`StageDef::steps`)
  소리를 하나 낸다(`App::footsteps`). 물 칸 · 공중이면 내지 않는다(`App::step_sound`).
- **쉬는 간격**: 발소리 넷은 `sfx::STEP_GAP`(0.2초) 안에 한 번 — 달리기(걸음 시계 2.2배)에도 1초에 다섯을 넘지 않는다. 같은 이름의 바로 전과 다른 변형.
- **크기**: 맞힘보다 18dB 작게 — 걷는 내내 나니 싸움 소리를 덮지 않는다. 변형마다 300Hz 위가 0.35 넘는 것만 골라(나무 바닥 셋은 0.10~0.14라 뺐다)
  작은 스피커에서도 발소리가 남는다.
- 착지는 틱에서(`world_sounds` — `PState::Land { plunge: false }`에 들어선 틱), 적의 목소리도 틱에서(`EnemyDown`의 자리에 쓰러진 적의 종류 —
  `cue::death_voice`, 와일드카드 없는 match, 시험 `every_foe_but_the_gatekeepers_has_a_dying_voice`). 사건 · 월드 · 골든 · 시나리오 · 이펙트
  트레이스 · 고정값 그대로, **`cue_snapshot.txt`도 그대로**(사건 표의 소리는 바꾸지 않았다 — 새 소리는 모두 앱의 자리에서 나고, `EnemyDown`의 `Die`는
  그대로 둔 채 목소리를 한 겹 더한다).

## 뺀 것
| 묶음 | 까닭 |
|---|---|
| S3-5 Kenney impact-sounds | kenney.nl에만 있고(받는 주소가 서명한 주소 — 0296 6절, 오늘도 403) OpenGameArt에 같은 묶음이 없다 — 뺐다 |
| S5-7 minecart.wav | freesound(지시대로 뺐다) |
| S5-3 Moving Boulder | 원본 바닥 −19 · −26dBFS(소리 내내 '쉬') · 300Hz 위 0.07 · 0.13 — 내려가는 길 · 오르는 길은 합성 땅울림 그대로 |
| S5-4 10 Clicks and Switches | 열 개 모두 리미터 6dB에서 멈춰 기준보다 7~12dB 작다 — 장치는 Kenney metalLatch(S5-6)가 더 크고 바닥도 낮다 |
| S4-2 80 CC0 creature SFX(#1) | 쓰러짐에 맞는 것이 #2에 있다(die_01~04) — #1의 hurt · grunt는 맞힐 때마다 나야 해서(맞힘 · 둘째 층과 겹친다) 이번엔 쓰지 않았다 |
| TinyWorlds wood01~03 · gravel · stone01 | 나무 바닥 = 300Hz 위 0.10~0.14 · 원본 바닥 −21~−28dBFS. 자갈 · 돌은 한 개씩이라 Fantozzi 돌 넷이 자리를 채웠다 |
| Fantozzi Sand L2 · L3 · R3 | 원본 바닥 −25~−29dBFS |
| rubberduck die_03 · Kenney drawKnife3 · Lamb click_1 · 2 · negative_sound | die_03 = 300Hz 위 0.35(나머지 0.85~1.0), drawKnife3 = 리미터 6dB에서 −17dB, click_2 = 바닥 −33dBFS, negative_sound = 바닥 −34dBFS · 1초 |
| Chimey Confirm · LevelUp · 그 밖 | 확인은 자주 나는데 차임이 0.6~0.9초로 길다 — Joth의 것(0.3초)을. 레벨은 Joth Level Up의 바닥이 낮다(−69 vs −49) |

## 크기
- 효과음: ogg 1.13 → **1.45MB**(예산 1.5), mp3 0.85 → **1.07MB** — 123개. 첫 게임 WAV 다섯(91KB)을 지웠다. 예산 안이다.
- 남은 몫은 ogg 0.05MB뿐 — 다음 녹음 묶음은 예산을 늘리거나(왜 늘리는지 적고) 긴 것을 줄여야 한다.
