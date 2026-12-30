//! 수치는 전부 여기(nail 규칙 그대로). 랩(`lab.rs`)이 실행 중에 바꾸는 값은 `P`로 이름 붙은 것들이고,
//! `SPECS`의 `def`가 곧 기본값이다. 랩에서 "export"하면 `pub const` 줄을 콘솔에 찍는다 → 사람이 여기에 붙여 넣고 커밋한다
//! (저장 파일을 게임이 읽게 하지 않는다: 진실은 한 곳, KB guides/poc-and-lab-before-content.md).
use std::ops::Index;

/// 로직 고정 타임스텝(60Hz).
pub const TICK_DT: f32 = 1.0 / 60.0;
/// 한 프레임에 돌리는 로직 시간 상한(탭 전환 뒤 폭주 방지).
pub const MAX_FRAME_DT: f32 = 0.1;
// ---------- 음악 · 환경음의 섞기(0296 — `music::player`). 귀로 판정할 값(체크리스트 143) ----------
/// 곡 · 짧은 곡의 전체 크기(설정 "음악 크기" 0..1에 곱한다). 파일은 −15 LUFS — 기본 설정(7/10)에서 약 −24 LUFS로, 맞힘 소리
/// (가장 큰 0.1초 ≈ −17 ~ −21)보다 한 단 아래에 깔린다(KB `guides/game-audio-without-a-composer.md`: 음악은 효과음 밑).
pub const MUSIC_GAIN: f32 = 0.5;
/// 싸움 위에 창이 떠 있는 동안 곡을 이만큼으로(약 −6dB).
pub const MUSIC_DUCK: f32 = 0.5;
/// 곡의 교차(초): 새 곡이 오르고 옛 곡이 내려가는 길이 — 문지기 1단계 → 2단계도 이 길이.
pub const MUSIC_FADE: f32 = 1.2;
/// 지역 환경음의 전체 크기(설정 "소리 크기" 0..1에 곱한다). 파일은 −26 LUFS(모노) — 기본 설정(8/10)에서 약 −32 LUFS.
pub const AMB_GAIN: f32 = 0.6;
/// 창이 떠 있거나 쓰러지는 동안 환경음을 이만큼으로.
pub const AMB_DUCK: f32 = 0.5;
/// 환경음 · 화롯불의 교차(초) — 지역이 바뀔 때 · 화로에 다가갈 때.
pub const AMB_FADE: f32 = 1.5;
/// 화롯불의 전체 크기(가까움 0..1 · "소리 크기"에 곱한다).
pub const FIRE_GAIN: f32 = 0.7;
/// 화롯불이 가득 들리는 거리 · 들리기 시작하는 거리(m — 불 붙은 화로까지).
pub const FIRE_FULL: f32 = 2.5;
pub const FIRE_REACH: f32 = 14.0;
/// 흐르는 물(0390 6절)의 전체 크기 · 가득 들리는 거리 · 들리기 시작하는 거리(m — 물이 닿은 가장 가까운 칸까지).
pub const WATER_GAIN: f32 = 0.7;
pub const WATER_FULL: f32 = 2.0;
pub const WATER_REACH: f32 = 12.0;
/// 같이 도는 짝(뒤쪽 문지기의 합창 판 — 0406)이 읽힐 때까지 곡이 기다리는 초. 넘기면 1단계 곡만 튼다. 깨어나는 2초와 같은 길이라 땅울림과
/// 포효가 그 사이를 채운다.
pub const MATE_WAIT: f32 = 2.0;
/// 짧은 곡을 아직 못 읽었을 때 기다리는 초(넘기면 그 순간의 곡은 버린다) · 다 울릴 때까지 쥐고 있는 초(가장 긴 것 12.8초).
pub const STING_WAIT: f32 = 1.5;
pub const STING_HOLD: f32 = 15.0;
/// 웹: 받은 곡을 브라우저가 이 초 안에 풀지 못하면 못 읽은 것으로 친다(풀기 실패는 끝내 알려 오지 않는다).
pub const AUDIO_DECODE_WAIT: f32 = 20.0;
/// 내부 해상도(PS1 느낌). 정수 배율로 키운다. 0041: 480×270 → 640×360 — 720p(×2)·1080p(×3)·1440p(×4)·4K(×6)
/// 모두 정수 배율로 꽉 차고(480×270은 720p에서 ×2로 둘레가 검었다), 캐릭터가 20 → 27px(쿼터뷰)이라 동작이 읽힌다.
pub const INTERNAL_W: u32 = 640;
pub const INTERNAL_H: u32 = 360;
/// UI(글·HUD)는 480×270 기준으로 짰다 — UI 배율 = 렌더 배율 × INTERNAL_H / 이 값이라 화면 속 글 크기는 해상도를 올려도 같다(0041).
pub const UI_REF_H: f32 = 270.0;
/// 플레이어 키(m). 카메라 높이·주시점의 기준.
pub const PLAYER_HEIGHT: f32 = 1.8;
// 걸을 수 있는 높낮이(0043, `ground.rs`).
/// 걸어서 오르내리는 높이(m) — 이보다 높은 칸은 벽(점프로 발이 거기까지 오르면 넘는다), 적에게는 이보다 낮은 칸도 벽.
pub const GROUND_STEP: f32 = 0.3;
/// 적이 뛰어오르는 가장 높은 턱·뛰어내리는 가장 깊은 낙차(m, 0100). 플레이어는 점프로 0.5m 턱을 오르고(1m는 못 오름) 어디서든 뛰어내린다.
pub const ENEMY_CLIMB: f32 = 1.0;
pub const ENEMY_DROP: f32 = 3.0;
/// 치고 맞는 높이 차 한도(m): 이보다 위·아래에 있는 것은 칼도 발톱도 안 닿는다(0.5m 턱 너머는 닿고, 1m 단 너머는 안 닿는다).
pub const HIT_DY: f32 = 0.75;

// 2차 동작 층의 고정값(0039). 랩 값은 `anim.*`.
/// 머리: 조금 늦고 덜 출렁인다(Hz, 감쇠비).
pub const SEC_HEAD_HZ: f32 = 3.5;
pub const SEC_HEAD_DAMP: f32 = 0.55;
/// 몸 기울기: 가속하는 쪽으로 — 거의 출렁이지 않게.
/// 박자 창(2026-11-07): 그 무기의 한 스윙 시간 ± 이 비율 안에 누른 평타 콤보는 스태미나를 쓰지 않는다(KB: 창은 박자에 비례, ±60~90ms).
pub const BEAT_WINDOW: f32 = 0.15;
/// 딱 맞춰 떼기(0078 — 0051에선 지팡이만, 사장 2026-11-07 "2"로 모든 무기의 규칙): 강타가 다 모인 뒤 이 초 안에 떼면
/// 피해 +한 눈금(`HP_UNIT` = 10)·자세 피해 ×1.5·넉백 ×1.5. 다 모은 뒤 더 쥐고 있어도 손해는 없다(덤만 없다).
pub const PERFECT_RELEASE: f32 = 0.15;
/// 박자 창의 가장 좁은 반폭(초, 0077): 쇠뇌 한 발 0.24초 × 15%는 ±36ms라 사람 손으로는 못 맞춘다 — KB 창 범위 ±60~90ms의 아래 끝.
pub const BEAT_WINDOW_MIN: f32 = 0.06;
/// 경직 이음 창(0099): 경직이 끝난 뒤 이만큼(초) 안에 또 맞아도 경직이 그전의 반 — 이어 패링(0081)의 반대 방향.
pub const STUN_CHAIN_GRACE: f32 = 0.5;
/// 경직 이음의 바닥(0099, 사장 "바닥을 두자"): 이은 수가 이만큼에서 멈춘다 — 경직은 처음의 0.5^2 = 1/4 아래로 줄지 않는다.
pub const STUN_CHAIN_MAX: i32 = 2;
/// 기력이 모자라 막혔을 때 알리는 시간(초, 0088): 막대 깜빡·떨림, 땀방울.
pub const STAMINA_DENIED_SHOW: f32 = 0.5;
/// 박자 부채꼴(0087): 박자 순간에 남는 몫(가장 작음 — 0이면 맞출 것이 안 보인다), 사격의 박자 부채꼴 거리(m)·각(도).
pub const BEAT_CUE_MIN: f32 = 0.12;
pub const BEAT_CUE_SHOT_REACH: f32 = 2.0;
pub const BEAT_CUE_SHOT_ARC: f32 = 30.0;
/// 달리기(0076, 사장 2026-11-07 "회피 꾹 눌렀을때 달리는거"): 회피가 끝났을 때 회피 버튼을 아직 쥐고 있으면 달린다 —
/// 걷기 × 이 배율, 달리는 동안 초당 이만큼 스태미나를 쓰고(차지 않는다) 0이면 걷는다. 소울류 달리기(KB nail 0209 회피 쥐기).
pub const RUN_SPEED_X: f32 = 1.45;
pub const RUN_STAMINA: f32 = 18.0;
/// 대시 공격(2026-11-06): 회피가 끝난 뒤 이 초 안에 누른 공격도 대시 공격.
pub const DASH_ATTACK_LATE: f32 = 0.15;
/// 구르기 중 점프 캔슬(0289 2 — 사장 "구르기 중 점프 캔슬 필요함"): 구르기의 이 몫(`dodge.time s`의)이 지나면 점프로 끊는다 —
/// 처음의 밀어냄은 다 가고(무적은 거기서 끝난다). 공격 · 스킬로 끊는 때는 그대로 `dodge.cancel x`(0.7).
pub const DODGE_JUMP_CANCEL: f32 = 0.4;
/// 이어 패링(0081, 사장 2026-11-07 "패링 성공하면 패링시간이 조금 연장 되면서 비슷한 타이밍의 공격들도 같이"):
/// 튕긴 뒤 이 초 동안 패링 창이 열려 있다 — 그 사이 앞쪽에서 오는 받을 수 있는 공격도 튕긴다(튕길 때마다 다시 이만큼).
/// 반격(공격)을 시작하면 닫힌다(`since_parry`를 반격이 쓴다).
/// 방패 막기(0223 — 한손 무기 + 방패, 패링 버튼을 쥔 동안): 한 대를 받는 기력(높은 등급의 적은 두 배 — 체력의 두 눈금처럼),
/// 막으며 걷는 빠르기, 받을 때 밀리는 몫(맞을 때의 `hurt.knock`에 곱한다), 막기가 깨졌을 때의 휘청임(초), 받은 순간의 멈춤(명중의 배).
/// 기력 100이면 네 대를 받고 다섯째에 깨진다 — 막기는 버티는 길이 아니라 숨 돌릴 틈이다.
pub const BLOCK_STAMINA: f32 = 22.0;
pub const BLOCK_WALK: f32 = 0.5;
pub const BLOCK_PUSH: f32 = 0.5;
pub const BLOCK_BREAK_STUN: f32 = 0.8;
pub const BLOCK_HITSTOP: f32 = 1.2;

/// 방패 — 하데스처럼(0276): 던진 방패가 맞힌 적에서 다음 적으로 튕기는 수(첫 적 + 이만큼)와 다음 적을 찾는 둘레(m, 맞힌 자리에서).
pub const SHIELD_BOUNCES: u8 = 2;
pub const SHIELD_BOUNCE_R: f32 = 5.0;
/// 방패 던지기의 기력(사장 2026-12-05 "방패 날리기의 기력은 꽤나 많이 소모되는것으로 하고 대신 돌아올때도 데미지가 있도록"):
/// 가득 찬 막대(100)에서 세 번 — 구르기(24) · 막기 한 대(22)보다 무겁다. 돌아오는 길에도 치니(`fly_bolts`) 한 번이 두 번 몫이다.
pub const SHIELD_TOSS_STAMINA: f32 = 35.0;
/// 들이받기(0276): 막는 동안 힘이 가득 차는 초 · 놓았을 때 들이받는 데 드는 가장 작은 힘(그 아래는 그냥 내린다 — 톡 막기가
/// 들이받기로 새지 않게) · 내달리는 거리(m, 가장 작은 힘 → 가득) · 내달리는 초 · 선 뒤의 짧은 굳음(초).
pub const RUSH_FULL: f32 = 1.0;
pub const RUSH_MIN: f32 = 0.25;
pub const RUSH_DIST: (f32, f32) = (2.0, 5.0);
pub const RUSH_TIME: f32 = 0.32;
pub const RUSH_RECOVER: f32 = 0.25;
/// 들이받기의 타(모인 힘 0 → 1로 사이를 잇는다): 피해 · 자세 피해 · 잡몹이 밀려 넘어지는 초 · 밀림(넉백 배). 문지기는 자세만.
pub const RUSH_DAMAGE: (i32, i32) = (10, 30);
pub const RUSH_POISE: (f32, f32) = (2.0, 8.0);
pub const RUSH_TOPPLE: (f32, f32) = (0.6, 1.4);
pub const RUSH_KNOCK: (f32, f32) = (2.0, 4.0);
/// 들이받기가 적을 찾는 몸 앞의 덤(m — 내 몸 + 적의 몸 + 이만큼).
pub const RUSH_REACH: f32 = 0.45;
/// 들이받기 하나에 온 힘(피해 · 자세 · 넘어뜨림)은 처음 닿은 적 하나만(0299 — 사장 "직선 범위공격에 무적기 판정이 있어서
/// 쎈것 같은데"): 같은 들이받기에 그 뒤로 닿는 적은 옆으로 밀려나며(밀림은 그대로) 피해를 이만큼만 받고 넘어지지 않는다.
/// 0.5에서는 잡몹 스물의 망치 + 방패가 망치 혼자보다 세 잣대 모두 뒤졌다(두 씨앗 — 결정 0299) — 0.75는 그 전과 같다.
pub const RUSH_SHOVE_DAMAGE: f32 = 0.75;

/// 기도하는 손(0276 — 망치의 빈 손): 한 모금을 삼킨 순간 둘레(m)의 적에게 쌓는 울림 게이지 · 밀림(넉백 배, 문지기는 4분의 1).
pub const PRAYER_RADIUS: f32 = 3.0;
pub const PRAYER_KNELL: f32 = 0.6;
pub const PRAYER_KNOCK: f32 = 2.5;

/// 쇠 덫(0276 — 쇠뇌의 빈 손): 수류탄 자리에 놓는 덫 — 둘레(m) · 놓여 있는 초 · 피해 · 자세 피해 · 뿌리 게이지(덤 — 둘이면 속박),
/// 한 번에 놓여 있을 수 있는 수(넘으면 가장 오래된 것이 사라진다).
pub const SNARE_RADIUS: f32 = 1.0;
pub const SNARE_SECS: f32 = 20.0;
pub const SNARE_DAMAGE: i32 = 10;
pub const SNARE_POISE: f32 = 1.0;
pub const SNARE_ROOT: f32 = 0.5;
/// 쇠 덫이 문 잡몹이 걷지 못하는 초(문지기는 그만큼 느려지기만 — 오금과 같은 `ROOT_BOSS_SLOW`).
pub const SNARE_BIND: f32 = 1.5;
pub const SNARE_MAX: usize = 2;
/// 주/부무기 바꾸기 버튼(0261)을 다른 동작 중에 눌렀을 때 받아 두는 초 — 공격의 받아 두기(`attack.buffer s` 기본)와 같은 폭.
pub const SWAP_BUFFER: f32 = 0.3;
/// 교체 공격(0272 1b — Nioh 2의 섬광 공격 착상): 내 타(평타·강공격·탄)가 닿았거나 받아친 뒤 이 초 안의 바꾸기는 들어오는 무기의
/// 한 타와 함께 나간다(반격 창 `RIPOSTE_WINDOW`와 같은 폭 — 어느 무기의 어느 타든 맞힌 뒤 그 동작의 캔슬 시점이 이 안에 온다:
/// 가장 늦은 망치 둘째 타가 0.45초). 히트스톱 동안은 흐르지 않는다(로직 시계).
pub const SWAP_LINK: f32 = 0.6;
/// 교체 공격 뒤 다음 교체 공격까지(초): 그동안의 바꾸기는 그냥 바꾼다 — 바꾸기만 되풀이해 대시 공격을 줄줄이 잇지 못하게
/// (잠금 없이 검 ↔ 망치를 번갈으면 0.7초에 40 = 57/초, 검 콤보의 곱절이었다).
pub const SWAP_STRIKE_LOCK: f32 = 2.5;
pub const PARRY_CHAIN: f32 = 0.2;
/// 이어 패링 쌓기(0086, 사장 "연장 중에 또 성공하면 남은 창이 또 늘되 늘어나는 몫은 50%씩 줄고, 범위는 늘어나게 — 둘러싸였을 때도
/// 빠져나가게"): 이어지는 동안 n번째 더 튕기면 남은 창에 `PARRY_CHAIN × PARRY_CHAIN_DECAY^n`을 더하고(0.2 → +0.1 → +0.05 …),
/// 받는 반원은 한 번 더 튕길 때마다 반각 `PARRY_CHAIN_WIDEN_DEG`도씩 넓어진다(앞 ±78° → ±123° → 둘레 전부).
pub const PARRY_CHAIN_DECAY: f32 = 0.5;
pub const PARRY_CHAIN_WIDEN_DEG: f32 = 45.0;
/// 패링 반격(2026-11-06): 튕긴 뒤 이 초 안에 누른 공격은 다 모은 강타로 바로 나간다.
pub const RIPOSTE_WINDOW: f32 = 0.6;
/// 락온 대상이 쓰러지면 그 자리에서 이 반지름 안의 가장 가까운 적으로 넘어간다(없으면 풀림, 2026-11-06).
pub const LOCK_HANDOFF: f32 = 8.0;
/// 락온 대상 바꾸기(0298): 방랑자에서 보아 지금 대상과 이 각(도) 안에 선 적은 "한 줄" — 더 먼 것이 오른쪽(다음), 가까운 것이
/// 왼쪽(앞)이다(각만으로는 앞뒤로 늘어선 적에 닿지 않는다).
pub const LOCK_LINE_DEG: f32 = 2.0;
/// 설정 "시점 자동 회전"의 단계마다 세기(0298 — 끔 · 약 · 보통 · 강): 1 = 삼각대(카메라가 제자리에서 고개만 돌려 걷는 방랑자를
/// 따라간다 — 걷는 쪽이 등 뒤에 오기까지의 시정수 = 거리/빠르기 ≈ 0.9초, 오카리나의 걷는 카메라가 그쯤이다), 0.8이면 걷기
/// 옆걸음 50°/s. 랩의 `cam.free.auto x`가 곱해진다. 0338: 약 · 보통을 0.35 · 0.6에서 올렸다(사장 "자연스럽게 움직이는 방향을 따라오도록").
pub const AUTO_TURN_K: [f32; 4] = [0.0, 0.4, 0.8, 1.0];
/// 락온 고르기(2026-11-19): 가장 가까운 적. 바라보는 쪽은 덤만 — 옆이면 이만큼(m), 등 뒤면 두 배 멀리 친다.
pub const LOCK_FACE_M: f32 = 1.5;
/// 락온 고르기: 보스는 이만큼(m) 가까이 친다(보스 아레나의 졸개보다 보스를).
pub const LOCK_BOSS_M: f32 = 6.0;
pub const SEC_LEAN_HZ: f32 = 2.5;
pub const SEC_LEAN_DAMP: f32 = 0.8;
/// 늦음(m) → 기울기 변위 배율. 몸은 반대쪽(가속하는 쪽)으로.
pub const SEC_LEAN_K: f32 = 0.5;
/// 덩어리가 늦게 따라올 수 있는 거리 한도(덩어리까지 거리에 대한 비).
pub const SEC_LAG_MAX: f32 = 0.7;
/// 찌그러짐 스프링: 착지에 찌그러졌다 한 번 늘어나며 선다(부피 그대로, Lasseter 1987).
pub const SEC_SQUASH_HZ: f32 = 3.5;
pub const SEC_SQUASH_DAMP: f32 = 0.3;
/// 착지 속도(m/s)마다 찌그러짐 속도(1/s).
pub const SEC_SQUASH_IMPULSE: f32 = 1.4;
/// 세로 속도(m/s)마다 늘어남(공중).
pub const SEC_STRETCH_PER_SPEED: f32 = 0.018;
/// 찌그러짐·늘어남 한도(세로 배율 1 ± 이 값).
pub const SEC_SQUASH_MAX: f32 = 0.3;

pub const PLAYER_RADIUS: f32 = 0.35;
/// 화면 흔들림(0020): trauma 1이면 카메라가 이 각(도)만큼 흔들린다 — 거리에 곱해 쿼터뷰(15m, 0145 — 그전 20 → 17)·락온(6m, 0148 — 그전 7m)에서 화면 크기가 같다.
/// 예전엔 월드 ±0.25m 고정이라 20m 쿼터뷰에서 1px 남짓(사장: "피격 시에도 흔들림 있어야지").
pub const SHAKE_DEG: f32 = 1.6;
/// 사건마다 더하는 trauma(크기는 제곱으로 쓴다).
pub const SHAKE_HIT: f32 = 0.25;
/// 카메라 킥(2026-11-06, KB: 작은 타격은 흔들림 대신 킥 — 2~3px): 평타·치명타, 강타·자세 깨기(도), 돌아오는 빠르기(1/s).
pub const KICK_HIT_DEG: f32 = 0.3;
pub const KICK_SMASH_DEG: f32 = 0.55;
/// 적의 타가 곁에 떨어진 순간(0357): 맞든 안 맞든 그 자리 쪽으로 작게 찬다 — 방랑자의 평타 킥보다 작게. 흔들림(trauma)은 쓰지 않는다
/// (작은 값은 제곱에서 0이 되고, 떼가 치면 쌓여 멀미가 된다 — KB 손맛 노트).
pub const KICK_BLOW_DEG: f32 = 0.18;
pub const KICK_RETURN: f32 = 22.0;
/// 타격 줌(0145 — 사장 "센 타격 줌"): 센 타격의 순간 카메라가 주시점 쪽으로 거리의 이 몫만큼 다가갔다 돌아온다 — 강타·자세 깨기,
/// 치명타, 패링, 딱 맞춘 떼기. 평타에는 없다(늘 당기면 신호가 아니라 멀미다). 히트스톱 동안은 다가간 채 머문다.
pub const ZOOM_SMASH: f32 = 0.085;
pub const ZOOM_CRIT: f32 = 0.06;
pub const ZOOM_PARRY: f32 = 0.06;
pub const ZOOM_PERFECT: f32 = 0.035;
/// 겹쳐도 이 몫까지·돌아오는 빠르기(1/s — 0.25초쯤에 거의 다).
pub const ZOOM_MAX: f32 = 0.14;

/// 자유 숄더뷰의 시점 돌리기 빠르기(0181): 오른쪽 스틱·키보드 ←·→를 끝까지 기울였을 때 초당 방위·높이(도),
/// 잡힌 마우스·화면 끌기는 논리 px당(도). 높이는 방위보다 느리게(위아래로 흔들리면 멀미 — KB camera-mode-switch "수평축 회전").
pub const FREE_STICK_YAW_DEG: f32 = 150.0;
pub const FREE_STICK_PITCH_DEG: f32 = 80.0;
pub const FREE_MOUSE_DEG_PER_PX: f32 = 0.2;
pub const FREE_TOUCH_DEG_PER_PX: f32 = 0.3;
pub const ZOOM_RETURN: f32 = 11.0;
/// 서 있는 몸짓(0153): 이 거리(m) 안에 깨어 있는 적이 있으면 몸짓을 틀지 않는다(싸움 자세를 흐리지 않게).
pub const IDLE_CALM_RADIUS: f32 = 14.0;
/// 스킬(0151): 스킬의 타·큰 기술이 터진 순간의 히트스톱 배율(`feel.hitstop s` × 이것), 대기 중에 눌렀을 때 칸이 깜빡이는 초,
/// 큰 기술이 쏟은 뒤 벽에 박혀 쓰러진 적을 "스킬로 쓰러뜨린 것"으로 치는 초, 큰 기술로 쏟긴 적이 벽에 박힐 때의 덤 피해.
pub const SKILL_HITSTOP: f32 = 1.8;
pub const ULT_HITSTOP: f32 = 3.0;
pub const SKILL_DENIED_SHOW: f32 = 0.5;
pub const ULT_KILL_WINDOW: f32 = 1.5;
pub const ULT_SLAM_DAMAGE: i32 = 20;

// 피해 타입(0223 V2 — `status.rs`): 타입 있는 타가 적의 게이지(0..1)를 쌓고, 가득 차면 그 타입의 일이 일어난다.
/// 보스·엘리트에게 쌓이는 배율(면역은 없다).
pub const AIL_BOSS: f32 = 0.5;
pub const AIL_ELITE: f32 = 0.7;
/// 묶임·균열은 걸릴 때마다 다음이 이 배로 더디다(바닥 `AIL_WEAR_MIN`) — 되풀이 묶기를 막는다.
pub const AIL_WEAR: f32 = 0.7;
pub const AIL_WEAR_MIN: f32 = 0.35;
/// 안 쌓인 지 이 초가 지나면 게이지가 초당 `AIL_DECAY`씩 빠진다 — 스킬의 대기(7~12초)보다 길게 남아야 덜 쌓이는 적(엘리트·보스·
/// 버티는 종)에게 두 번째 타가 이어 쌓는다.
pub const AIL_HOLD: f32 = 10.0;
pub const AIL_DECAY: f32 = 0.1;
/// 잔불(화상): 겹 상한(보스는 둘) · 이어지는 초(겹이 붙을 때마다 처음부터) · 타는 간격 · 겹마다 한 번에 타는 피해.
pub const BURN_STACKS: u8 = 3;
pub const BURN_BOSS_STACKS: u8 = 2;
pub const BURN_SECS: f32 = 5.5;
pub const BURN_EVERY: f32 = 1.0;
pub const BURN_DMG: i32 = 3;
/// 뿌리(묶임): 묶인 초(걷지 못한다) · 묶인 적이 받는 자세 피해 배 · 보스는 묶이는 대신 이 배로 걷는다.
pub const ROOT_SECS: f32 = 1.6;
pub const ROOT_POISE: f32 = 1.5;
pub const ROOT_BOSS_SLOW: f32 = 0.7;
/// 균열(취약): 금 간 초 · 그동안 받는 피해 배(보스는 낮게).
pub const RIFT_SECS: f32 = 4.0;
pub const RIFT_MULT: f32 = 1.3;
pub const RIFT_BOSS_MULT: f32 = 1.15;
/// 울림: 게이지가 찬 뒤 울리기까지 · 울리는 둘레(m) · 그 안의 적(울린 적도)이 받는 피해(타마다의 덤 없이 — 떼가 클수록 울림이
/// 겹친다: 다섯이 함께 울리면 저마다 다섯 번 듣는다) · 이웃이 나눠 받는 게이지 · 금 간 적이 울릴 때 이웃에 번지는 금의 초.
pub const TOLL_DELAY: f32 = 0.15;
/// 울린 적이 다시 울릴 수 있을 때까지(초) — 떼 안의 되울림이 한 바퀴로 끝나게.
pub const TOLL_REST: f32 = 3.0;
pub const TOLL_RADIUS: f32 = 4.0;
pub const TOLL_DMG: i32 = 4;
/// 한 틱에 여럿이 울릴 때 한 적이 받는 울림 피해의 횟수 상한 — 없으면 떼의 크기만큼 곱절이 된다(열이 한꺼번에 울리면 저마다 40:
/// 스킬 한 번에 잡몹 떼가 사라진다. 잰 것 0223 V2 검증).
pub const TOLL_STACK: u8 = 3;
pub const TOLL_SHARE: f32 = 0.4;
pub const TOLL_RIFT_SECS: f32 = 2.0;
/// 겹침(화상 중에 묶임): 터지는 둘레(m) · 쓴 겹마다의 피해.
pub const BURST_RADIUS: f32 = 2.5;
pub const BURST_DMG: i32 = 10;
/// 충격(0270 B): 기절한 초(보스는 짧게) · 걸린 적이 받는 자세 피해의 배(망치가 큰 적을 꺾는다).
pub const STUN_SECS: f32 = 1.4;
pub const STUN_BOSS_SECS: f32 = 0.5;
pub const SHOCK_POISE: f32 = 1.6;
/// 날카로움: 피가 새는 초 · 움직인 이 m마다 한 번 · 한 번의 피해(타마다의 덤 없음 — 화상처럼 `flat`).
pub const BLEED_SECS: f32 = 6.0;
pub const BLEED_STEP: f32 = 1.5;
pub const BLEED_DMG: i32 = 4;
/// 날카로움의 덤(0270 C5 — 사장 2026-11-24 "치명타 대신 벤 적에게 더"): 피 흘리는 적을 결투로 쥔 손(한손 · 방패 없이 — 맨손도)이 치면
/// 그 타의 피해 ×. 보스도(면역 없음). 새는 피(`BLEED_DMG`)·화상 같은 타입이 스스로 낸 피해에는 붙지 않는다(`world::hurt_by`).
pub const SHARP_CUT_MULT: f32 = 1.15;
/// 서리: 게이지가 가득일 때 걸음이 이만큼 줄어든다(쌓인 만큼) · 얼어붙은 초(보스는 짧게) · 언 적을 깨는 한 대의 배 ·
/// 타는 적에게 서리가 붙는 배(녹는다).
pub const FROST_SLOW: f32 = 0.5;
pub const FREEZE_SECS: f32 = 1.8;
pub const FREEZE_BOSS_SECS: f32 = 0.6;
pub const SHATTER_MULT: f32 = 1.6;
pub const FROST_EMBER: f32 = 0.5;
/// 흡수: 표지의 초 · 표지가 붙은 적을 치면 돌아오는 체력(눈금의 몫 — `HP_UNIT` 10 가운데)과 기력, 한 틱에 한 번.
pub const DRAIN_SECS: f32 = 6.0;
pub const DRAIN_HP: i32 = 2;
pub const DRAIN_STAMINA: f32 = 6.0;
/// 제비걸음(0214): 걸음의 앞 이만큼(몫)이 뛰는 걸음(그 끝에 벤다), 적의 몸에서 이만큼(m) 앞에 선다, 적이 없으면 이만큼(m) 앞으로.
pub const HOP_DASH: f32 = 0.6;
pub const HOP_GAP: f32 = 0.5;
pub const HOP_EMPTY: f32 = 2.5;
/// 막아치기(0214): 맞은 적을 미는 거리(m), 끊긴 적의 휘청 배.
pub const BASH_PUSH: f32 = 1.2;
pub const BASH_CUT_STAGGER: f32 = 2.0;
/// 뿌리 솟기(0214): 둘레로(ㄱ)의 반지름 상한(m), 마지막 가시가 터지기까지(초).
pub const ERUPT_RING_MAX: f32 = 3.0;
pub const SPIRE_DELAY: f32 = 0.12;
/// 종 치기(0270 C3): 종을 걸 적을 찾는 앞 쪽의 폭(cos — 0.5 = ±60°).
pub const BELL_CONE: f32 = 0.5;
/// 불길의 타는 땅(0270 C3 ㄴ): 불티가 태우는 사이(초). 뿌리 덫의 두 알(ㄱ): 겨눈 자리에서 양옆으로 벌린 거리(m).
pub const SCORCH_EVERY: f32 = 1.0;
pub const TRAP_TWIN_GAP: f32 = 1.4;
/// 뿌리 덫이 솟을 때 둘레에 솟는 뿌리 수(그림 — 가운데 하나 더).
pub const TRAP_SPIKES: u8 = 5;
/// 던지기(0158 G2): 던진 것이 나는 높이(m — 가슴), 돌아와 손에 잡히는 거리(m).
pub const BLADE_HEIGHT: f32 = 1.0;
pub const BLADE_CATCH: f32 = 0.5;
/// 평타 히트스톱 배율(`feel.hitstop s` × 이것, 2026-11-06): 0.06초(≈3.6프레임)는 "없는 것과 같다"(KB 사다리 — 가장 약한 타도 6프레임쯤).
pub const HIT_HITSTOP: f32 = 1.6;
/// 맞은 쪽: 몸이 맞은 쪽으로 젖는 세기(평타·강타, `Enemy::sway`), 멈춤 동안 떨림(m).
pub const HIT_SWAY: f32 = 0.35;
pub const HEAVY_SWAY: f32 = 0.65;
pub const HIT_TREMBLE: f32 = 0.05;
pub const SHAKE_HURT: f32 = 0.75;
/// 맞은 쪽(방랑자)의 손맛(0143 — 사장 "맞았는지 잘 모르겠음", nail 0269 `HurtFeel` 꼴): 히트스톱 배율(`feel.hitstop s` × 이것 —
/// 때릴 때 1.6보다 길게: 0.06 × 2.2 ≈ 8프레임)·센 타격(피해 `HURT_HEAVY_BLOW` 이상)이면 더 곱하는 배율. 떼 속에서는 경직 이음(0099)처럼 맞을수록 반.
pub const HURT_HITSTOP: f32 = 2.2;
pub const HURT_HEAVY: f32 = 1.4;
/// 센 타격으로 치는 잃은 체력(0143 — 옛 눈금의 두 칸).
pub const HURT_HEAVY_BLOW: i32 = 2 * HP_UNIT;
/// 맞으면 카메라가 밀려난 쪽으로 차였다 돌아온다(도) — 흔들림 설정을 따른다.
pub const KICK_HURT_DEG: f32 = 0.8;
/// 맞음 테(화면 가장자리의 붉은 번쩍임, HUD): 가장 진한 채 머무는 시간·그 뒤 사라지는 시간(초)·가장 진한 불투명도(센 타격은 `HURT_HEAVY`배, 1 안).
pub const HURT_EDGE_HOLD: f32 = 0.06;
pub const HURT_EDGE_FADE: f32 = 0.42;
pub const HURT_EDGE_ALPHA: f32 = 0.55;
/// 체력 막대(0158 N0)에서 잃은 몫이 밝게 남았다 줄어드는 시간(초 — 처음 `HURT_PIP_HOLD`의 몫은 그대로 머문다)·체력 막대가 떨리는 시간(초).
pub const HURT_PIP: f32 = 0.45;
pub const HURT_PIP_HOLD: f32 = 0.35;
pub const HURT_HP_SHAKE: f32 = 0.3;
/// 체력이 이 값 이하면(최대가 이보다 많을 때만) 가장자리가 붉게 숨 쉰다 — 지금 위험하다는 이어지는 신호(한 대 남음).
pub const LOW_HP: i32 = 10;
pub const SHAKE_DOWN: f32 = 0.15;
pub const SHAKE_TURN: f32 = 0.2;
pub const SHAKE_SLAM: f32 = 0.35;
pub const SHAKE_ROUSE: f32 = 0.6;
pub const SHAKE_PARRY: f32 = 0.5;
pub const SHAKE_CRIT: f32 = 0.45;
pub const SHAKE_PLUNGE: f32 = 0.4;
/// 강타가 맞았을 때(0030) — 평타·내려찍기보다 크게. 다 모였을 때는 작은 "탁".
pub const SHAKE_SMASH: f32 = 0.5;
pub const SHAKE_CHARGED: f32 = 0.12;

/// 체력·피해의 눈금(0158 N0): 옛 "1"(체력 한 칸·피해 1)이 이만큼이다 — 모든 체력·피해·회복 수가 ×10으로 옮겨 왔다.
/// 표의 수(종 체력·무기 피해·장신구 보정)는 새 수를 그대로 적고, 코드가 "옛 한 칸"을 뜻할 때(가장 작은 피해·코드로 더하는 덤·
/// 옛 눈금의 올림)만 이 이름을 쓴다. 옮기기만 했다: 몇 대에 쓰러지는가는 그대로(시험 `hits_to_kill_*`).
pub const HP_UNIT: i32 = 10;

/// 옛 눈금으로 곱해 올린다(0158 N0): `v`(새 눈금) × `k`를 옛 한 칸 단위로 올림 — 등급·엘리트 체력, 자세가 깨진 동안의 피해처럼
/// 작은 정수에 `ceil`을 쓰던 셈이 눈금이 잘아졌다고 달라지지 않게(옛 3 × 1.5 = 4.5 → 5, 새 30 × 1.5 → 50). `v`가 `HP_UNIT`의
/// 배수면 옛 셈과 비트까지 같다.
pub fn scale_up(v: i32, k: f32) -> i32 {
    (v as f32 / HP_UNIT as f32 * k).ceil() as i32 * HP_UNIT
}

/// 옛 눈금의 반(올림): 옛 `(d + 1) / 2`의 열 배(30 → 20, 40 → 20, 50 → 30).
pub fn half_up(v: i32) -> i32 {
    (v + HP_UNIT) / (2 * HP_UNIT) * HP_UNIT
}

pub const PLAYER_HP: i32 = 50;
/// 등잔 횟수(0031). 화로에서 다시 찬다 — 화로 전까지는 스테이지를 새로 시작할 때. 성장으로 늘린다(items.md 2).
pub const FLASK_CHARGES: i32 = 2;
/// 마법 칸(0048 → 0111): 한 칸이 `cast.cooldown s`마다 차고(수류탄과 같은 꼴), 쉼터에서 가득. 한 번 쏘면 한 칸.
pub const CAST_CHARGES: f32 = 3.0;
/// 잔불(0064 M1, `ember.rs`): 한 번에 흩는 조각 수 상한, 튀는 빠르기(옆·위 m/s)·중력·튀어 오름 비, 자석이 켜지는 때(초)·
/// 닿는 거리(m)·끌림 가속(m/s²)·최고 빠르기, 줍는 거리(m). 적마다 떨구는 값은 `species.rs`의 `embers`.
pub const EMBER_PIECES: u32 = 6;
pub const EMBER_POP_SIDE: f32 = 2.2;
pub const EMBER_POP_UP: f32 = 4.5;
pub const EMBER_GRAVITY: f32 = 16.0;
pub const EMBER_BOUNCE: f32 = 0.35;
pub const EMBER_DELAY: f32 = 0.35;
pub const EMBER_MAGNET_R: f32 = 6.0;
pub const EMBER_PULL: f32 = 40.0;
pub const EMBER_PULL_MAX: f32 = 16.0;
pub const EMBER_PICK_R: f32 = 0.7;
/// 마법 탄 반지름(m)과 쏘는 높이(몸 위 m).
pub const BOLT_RADIUS: f32 = 0.35;
/// 패드 조준 보조(0219): 오른쪽 스틱(쿼터뷰)·카메라 앞(숄더뷰)으로 겨눈 쪽 ± 이 각 안에 선 적에게 원거리를 붙인다. 쇠뇌가 잡몹을
/// 맞히는 반폭(몸 0.4 + 볼트 0.35 = 0.75m)은 10m에서 ±4.3° — 엄지로는 어렵다. ±8°는 10m에서 옆으로 1.4m 비켜 겨눈 것까지 구한다.
/// 스틱을 안 기울이면 붙이지 않는다(0213 — 겨누는 것은 손의 일).
pub const PAD_AIM_ASSIST_DEG: f32 = 8.0;

/// 벽 너머로 볼 때 옅게 그리는 넓이(0288 — 사장 2026-11-29 "벽넘어 볼때 벽이 투명해지는 넓이가 더 넓어야 함"): 가림을 보는 점을
/// 몸에서 카메라 기준 옆으로 이만큼(m)까지 — 그 시선을 가리는 지형 덩어리가 옅어진다. 예전 몸 반지름 + 0.15(0.55 m).
pub const SEE_THROUGH_HALF: f32 = 1.3;

/// 손이 고른 자리에 놓는 스킬의 닿는 거리(0288 → 0306): 터치로 끈 거리 · 락온 대상 · 커서 · 숄더뷰의 크로스헤어가 가리킨 자리까지
/// 놓되, 많아야 그 꼴의 앞 거리(`ahead`)의 이 배(터치는 조준 원의 테 = 이 거리). 더 멀면 같은 줄 위의 이 거리에. 손이 자리를
/// 고르지 않으면(패드 스틱 · 터치의 톡) 그대로 `ahead`.
pub const PLACE_AIM_REACH: f32 = 2.0;
/// 숄더뷰가 겨누는 땅(0306 — 사장 "조준점이 바라보는 약간 아래쪽의 바닥"): 크로스헤어의 시선을 이만큼(도) 숙여 땅에 닿는 점.
/// 크로스헤어가 적을 지나면 그 적의 발밑이 먼저다.
pub const CROSSHAIR_DIP_DEG: f32 = 4.0;
pub const BOLT_HEIGHT: f32 = 1.0;
/// 수평으로 쏜 탄이 땅을 따라 오르내리는 빠르기(나아간 거리당 높이 — 2 = 1m 가는 동안 2m까지), 넘는 턱의 높이(그보다 높은
/// 벼랑·벽에서는 사라진다 — 방랑자가 뛰어 오르는 턱 1m보다 조금 넉넉히), 몸 높이 판정의 위아래 여유.
pub const BOLT_FOLLOW: f32 = 2.0;
pub const BOLT_STEP: f32 = 1.3;
pub const BOLT_BODY_SLACK: f32 = 0.6;
/// 공중 RB(0111): 쏘는 순간 떨어지기를 멈추는 초(체공), 겨눌 적이 없을 때 앞으로 내려 쏘는 거리(m)·가장 가까운 거리(m),
/// 쇠뇌의 내려 쏘기 볼트 수·부채꼴 반각(도). 한 점프에 한 번.
pub const AIR_SHOT_HOVER: f32 = 0.2;
pub const AIR_SHOT_REACH: f32 = 4.0;
pub const AIR_SHOT_MIN: f32 = 1.5;
pub const AIR_VOLLEY: usize = 3;
pub const AIR_VOLLEY_SPREAD_DEG: f32 = 18.0;
/// 신성한 빛(0274 ②b — 망치의 RB): 겨눈 자리에 이 초 뒤 내려 꽂힌다(그동안 바닥에 빛이 모인다 — 피할 틈이 아니라 "온다"는 신호),
/// 빛기둥의 반지름(m — 탄 표의 `scale`이 곱한다), 겨눈 줄 위의 첫 적을 찾는 반 폭(m, 몸 반지름에 더한다).
pub const SMITE_DELAY: f32 = 0.35;
pub const SMITE_RADIUS: f32 = 1.4;
pub const SMITE_SEEK: f32 = 0.6;
/// 꽂힌 빛기둥이 남아 옅어지는 초(그림만).
pub const SMITE_SHOW: f32 = 0.25;
/// 던진 창(0274 ②b): 멈춘 자리에서 손으로 돌아오는 빠르기(m/s — 오는 길은 치지 않는다), 손에 닿았다고 보는 거리(m).
pub const JAVELIN_BACK: f32 = 30.0;
pub const JAVELIN_CATCH: f32 = 0.6;
/// 오금 쏘기(0274 ②b — 끝까지 당긴 화살): 맞은 잡몹이 걷는 빠르기의 배(문지기는 `ROOT_BOSS_SLOW` — 묶임·기절과 같은 규칙).
pub const HAMSTRING_SLOW: f32 = 0.5;
/// 알아차림(0113): 지도에 서 있는 적은 제자리에서 제 일을 하다가 플레이어가 시야(m, 벽·턱 너머는 못 봄) 안에 들거나
/// 아주 가까이(m, 벽 너머도 — 발소리) 오거나 맞으면 쫓는다. 높이 차가 이보다 크면 못 본다. 깨면 곁(m)의 잠든 동료도 깬다.
/// 제자리에서 끈(m)보다 멀어지고 플레이어도 그만큼 멀면 제자리로 돌아가 가득 찬다.
pub const SIGHT_RANGE: f32 = 9.0;
pub const HEAR_RANGE: f32 = 3.0;
pub const SIGHT_DY: f32 = 2.5;
pub const ALERT_RADIUS: f32 = 4.5;
pub const LEASH_RANGE: f32 = 18.0;
/// 돌아가는 적(0338 — 사장 2026-12-08): 돌아가는 동안 이 초에 체력이 가득 차오른다(그동안 맞지 않는다 — `Enemy::retreating`),
/// 이 초가 지나도록 제자리에 못 닿으면(길이 막혔다) 제자리에 선다.
pub const RETURN_MEND_S: f32 = 3.0;
pub const RETURN_GIVE_S: f32 = 20.0;
/// 서막 숲(0262)의 잔재는 끈이 짧다 — 공격·피하기·받아치기를 해 보는 상대라 숲길 끝까지 쫓아오지 않는다.
pub const PROLOGUE_LEASH: f32 = 8.0;
/// 엘리트(0112): 체력 배율(올림)·몸 크기 배율·떨구는 잔불 배율, 처음 쓰러뜨렸을 때 더 흩는 잔불.
pub const ELITE_HP: f32 = 2.0;
pub const ELITE_SCALE: f32 = 1.25;
pub const ELITE_EMBERS: u32 = 2;
pub const ELITE_FIRST_EMBERS: u32 = 15;
/// 갈라지는 엘리트(0341): 쓰러지면 같은 종의 작은 것 둘 — 체력은 그 등급 보통 개체의 `SPLIT_HP`배(올림), 몸 `SPLIT_SCALE`배.
/// 쓰러진 자리의 양옆 `SPLIT_GAP` m에 서서 `SPLIT_POP` m/s로 튕겨 나오고, 한 번 쉰 뒤(종의 쉬는 시간) 쫓는다. 작은 것은 잔불 ·
/// 아이템을 떨구지 않는다(값은 엘리트가 이미 냈다 — 벌이의 셈 `stage::economy`가 그대로).
pub const SPLIT_HP: f32 = 0.5;
pub const SPLIT_SCALE: f32 = 0.72;
pub const SPLIT_GAP: f32 = 0.9;
pub const SPLIT_POP: f32 = 5.0;
/// 부르는 엘리트(0341): 맞으면 `CALL_WINDUP`초 뒤에 부른다 — 둘레 `CALL_RADIUS` m의 서 있는 적이 깬다(곁의 동료가 깨는
/// `ALERT_RADIUS`의 세 배). 그 사이에 자세가 깨지거나(휘청) 쓰러지면 못 부른다 — 한 번 부르거나 끊기면 `CALL_REST`초 쉰다.
pub const CALL_WINDUP: f32 = 1.2;
pub const CALL_RADIUS: f32 = 14.0;
pub const CALL_REST: f32 = 8.0;
/// 떼 마당의 잔불 무더기(0310 — 사장 2026-12-05 "무리가 모여있는것에 이유와 보상이 필요함"): 무리가 다 쓰러지면 터져 쏟아지는
/// 잔불(엘리트의 처음 덤보다 조금 많게 — 무리 하나가 엘리트 하나보다 길다)과 아이템이 하나 떨어질 확률(엘리트의 급으로 굴린다).
/// 판에 한 번(마당마다).
pub const HORDE_HOARD_EMBERS: u32 = 20;
pub const HORDE_HOARD_ITEM: f32 = 0.5;
/// 구역 등급(0112 1절 — 잡몹 레벨은 지역마다 고정 등급, 숫자는 화면에 없다): 체력·자세 막대·떨구는 잔불 배율(올림).
/// 예고 길이·움직임은 바꾸지 않는다(읽히는 싸움 0071·0075). 등급 2 값은 0116 3절. 등급 3·4(0216 W1 — 정원·작업층): 도달한
/// 몸(정원 Lv7·힘 4, 작업층 Lv10·힘 5)의 검 평타로 쓰러뜨리는 대 수가 마을에 닿았을 때와 같게(체력 — 0308: 벼리기를 걷으며
/// 벼린 단이 주던 피해만큼 2.4 → 1.6 · 3.5 → 2.3),
/// 힘 단이 키운 자세 피해만큼 조금 더(자세), 그 지역의 레벨 값(40 + 20 × 레벨)이 커진 만큼 잔불 — 피해 두 눈금(등급 3부터)이
/// 어려움을 더한다. 시험 `tiers_keep_the_hits_to_kill_at_arrival`.
pub struct Tier {
    pub hp: f32,
    pub poise: f32,
    pub embers: f32,
}
pub const TIERS: [Tier; 9] = [
    Tier {
        hp: 1.0,
        poise: 1.0,
        embers: 1.0,
    },
    Tier {
        hp: 1.5,
        poise: 1.3,
        // 0123: 1.6 → 1.3(아이템·성장 덜 후하게).
        embers: 1.3,
    },
    Tier {
        // 0308: 2.4 → 1.6(벼린 단 1~2가 없어졌다 — 대 수는 그대로).
        hp: 1.6,
        poise: 1.5,
        embers: 1.7,
    },
    Tier {
        // 0308: 3.5 → 2.3(벼린 단 2~3이 없어졌다).
        hp: 2.3,
        poise: 1.7,
        embers: 2.1,
    },
    DEEP_TIER,
    DEEP_TIER,
    // 등급 7~9(0404): 힘의 깊은 두 단이 모든 공격을 1.25 · 1.75배로 키운다 — 체력은 그보다 훨씬 조금만(0 · 8.7% · 17%) 올려,
    // 같은 적을 쓰러뜨리는 대 수가 단마다 줄어든다(시험 `deep_might_takes_fewer_hits`). 자세 · 잔불은 등급 4 그대로.
    DEEP_TIER,
    Tier {
        hp: 2.5,
        ..DEEP_TIER
    },
    Tier {
        hp: 2.7,
        ..DEEP_TIER
    },
];
/// 등급 4의 값 그대로(등급 5~9의 바탕 — 0404 전에는 표가 넷에서 멈춰 모두 이 값이었다).
const DEEP_TIER: Tier = Tier {
    hp: 2.3,
    poise: 1.7,
    embers: 2.1,
};
/// 깨진 종지기(0125): 울림 고리 사이(m), 종 조각 빠르기(m/s)·날아가는 거리(m)·맞는 반지름(m)·되돌아가 종지기를 깎는 피해·
/// 되받아칠 때 빨라지는 배, 조각 부채꼴 예고의 길이(m).
/// 고리 사이는 시간으로 맞춘다(0126 모의): 점프는 누른 뒤 약 0.06~0.49초 동안 넘고 착지까지 0.65초 — 2.6m(0.37초)면
/// 첫 고리를 넘은 몸이 둘째 고리에 꼭 맞았다. 6m ÷ 7m/s ≈ 0.86초 = 착지 뒤 다시 뛸 창 약 0.24초.
pub const TOLL_GAP: f32 = 6.0;

/// 싸움터 끝까지 가는 고리(줄을 쥔 몸 · 소리 삼키는 달팽이, 0384)가 몸 곁(`Enemy::ring_near`) 밖에서 퍼지는 빠르기(m/s,
/// `Enemy::ring_front`): 끝까지 가는 동안 몸이 서 있는 시간을 짧게(10차 QA). 줄을 쥔 몸은 9 m/s로 27 m까지 3초 → 1.75초.
pub const FAR_RING_SPEED: f32 = 24.0;

/// 적 공격 박자 변주(0128): 지연 공격이 정점에서 더 버티는 초(둘 — 외울 수 있게 몇 가지로만), 빠른 변형의 예고 배율과
/// 바닥(신호 + 공격 ≥ 340ms — DS3 공격 해부, 0073), 지연이 풀리기 전 소리를 내는 때(맞기 몇 초 전), 페인트가 끊는 때
/// (들어 올림의 몫), 엘리트가 더 받는 지연 확률·연속 공격(확률·간격).
pub const DELAY_HOLDS: [f32; 2] = [0.35, 0.6];
pub const FAST_TELE: f32 = 0.6;
pub const TELE_FLOOR: f32 = 0.38;
pub const RELEASE_LEAD: f32 = 0.22;
pub const FEINT_AT: f32 = 0.75;
pub const ELITE_DELAY_BONUS: f32 = 0.2;
pub const ELITE_CHAIN: f32 = 0.3;
pub const ELITE_GAPS: &[f32] = &[0.5];
pub const SHARD_SPEED: f32 = 9.0;
pub const SHARD_RANGE: f32 = 14.0;
pub const SHARD_R: f32 = 0.35;
pub const SHARD_REFLECT_DAMAGE: i32 = 30;
pub const SHARD_REFLECT_SPEED: f32 = 1.4;
pub const SHARD_SHOW: f32 = 7.0;

// 보스 2단계(0133 — 사장 2026-11-09 인터뷰: 두 보스, 짧은 전환, 새 수 하나 + 잇기, 막대 표시 없음).
/// 체력 반에서 하던 공격을 멈추고 맞지 않는 전환(초): 무릎 꿇음 → `RISE_BURST`에 터짐(밀쳐냄, 피해 없음) → 일어섬.
pub const RISE_TIME: f32 = 2.0;
pub const RISE_BURST: f32 = 1.2;
/// 터질 때 이 거리(m, 몸 가장자리부터) 안의 방랑자를 이 빠르기로 밀어낸다(튕김 `RECOIL_PUSH`의 셋 배 남짓).
pub const RISE_PUSH_R: f32 = 4.5;
pub const RISE_PUSH: f32 = 9.0;
/// 문지기 2단계 — 뿌리 기둥 줄(`Atk::Roots`): 땅을 짚으면 바라보는 쪽으로 기둥이 줄지어 솟는다. 원(피함)이 줄지어 예고되고,
/// 앞머리가 이 빠르기로 나아가며 지나는 자리를 친다(뛰어도 맞는다 — 위로 솟으니). 옆으로 비킨다.
pub const ROOTS_LEN: f32 = 11.0;
pub const ROOTS_R: f32 = 0.9;
pub const ROOTS_SPEED: f32 = 10.0;
/// 종지기 2단계 — 종 내던지기(`Atk::Hurl`): 예고 첫 틱의 방랑자 자리에 종을 높이 던져 떨어뜨린다(원판 = 맞는 곳) →
/// 떨어진 자리에서 고리 한 겹이 퍼진다(뛰어 넘는다). 예고의 이만큼이 지나면 종이 손을 떠난다(렌더).
pub const HURL_R: f32 = 2.2;
pub const HURL_RING: f32 = 7.0;
pub const HURL_THROW: f32 = 0.55;
/// 청소자(0120): 싸움이 없을 때 이 초마다 체력 한 눈금(`HP_UNIT`)을 먹는다.
pub const EAT_TIME: f32 = 2.5;
/// 이미 쓰러뜨린 적 있는 엘리트가 다시 쓰러질 때 여벌을 떨굴 확률(0244 — 첫 처치는 확정).
pub const ELITE_REPEAT_SPARE: f32 = 0.25;
/// 잡몹(서 있는 적 · 떼 마당)이 쓰러질 때 아이템 하나를 떨굴 확률(0291 — 사장 "랜덤 드롭도.. 모든 무기/옷/장신구는 드롭가능"):
/// 지역마다 쓰러뜨리는 잡몹 44~55(떼 마당 포함)에 하나 남짓 — 처음 다 깨기의 엘리트 셋 · 문지기 하나보다 적게, 가방(30)이 넘치지 않게
/// (`stage::economy`의 아이템 셈).
pub const MOB_ITEM_DROP: f32 = 0.02;
/// 상인의 짐 값(0291 — 잔불): 등급(보통 · 단단한 · 드문)의 바탕 + 옵션의 단마다. 화로 가게의 장신구(60~120)와 같은 자리 — 첫 지역을
/// 다 깨면 220 남짓이라 드문 것 하나가 한 판 반쯤("약간 어려운 게 더 재밌으니까" — 사장 2026-11-27).
pub const MERCHANT_PRICE: [u32; 3] = [40, 80, 140];
pub const MERCHANT_PRICE_TIER: u32 = 10;
/// 청소자가 한 자리에서 먹는 초·옮겨 가는 둘레(m)·걷는 빠르기 몫(0242 — 서 있기만 하지 않게).
pub const GRAZE_STAY: f32 = 3.5;
pub const GRAZE_R: f32 = 1.2;
pub const GRAZE_SPEED: f32 = 0.35;
/// 이끼먹이(0185 — 비적대 생명체): 방랑자가 이만큼(m) 다가오면 도망하고, 제자리에서 이만큼(m)까지만 달아난다(그 밖으로는 옆으로 비킨다),
/// 도망하는 빠르기 배율(종의 `speed`에), 풀 뜯는 자리를 가끔 옮기는 마디(초)·한 걸음(m).
pub const GRAZE_FLEE_R: f32 = 5.0;
pub const GRAZE_LEASH: f32 = 6.0;
pub const GRAZE_FLEE_SPEED: f32 = 1.0;
pub const GRAZE_SHUFFLE_T: f32 = 2.6;
pub const GRAZE_SHUFFLE: f32 = 0.6;
/// 등딱지짐승의 앞이 받는 한 대(0289 3 — 사장 "피해는 받되 1 정도 받고 기절수치가 쌓이는정도로"): 머리 위 막대(폭 16 px)가 보이는 가장
/// 작은 깎임 — 등급 1(체력 50)에서 1 px 남짓. 한 눈금(10)이면 검의 평타 한 대와 같아 등딱지가 없는 것과 같았다(모의: 앞에서 1.6초에
/// 쓰러짐). 평타 · 탄이 앞에서 들면 튕기지 않고 이만큼 + 그 타의 자세 피해 — 손의 덤은 싣지 않는다. 쓰러뜨리는 길은 자세를 깨는 것.
pub const SHELL_CHIP: i32 = 3;
/// 등딱지(0120): 앞을 친 평타가 튕기면 방랑자가 튀는 초·뒤로 밀리는 빠르기(m/s). 패링당한 것보다 짧게.
pub const RECOIL_TIME: f32 = 0.35;
pub const RECOIL_PUSH: f32 = 3.0;
/// 꼬투리(0120): 깡충 물러나는 거리(m)·다시 뛰기까지 쉼(초).
pub const POD_HOP: f32 = 3.2;
pub const POD_HOP_CD: f32 = 2.6;
/// 이 등급부터 잡몹 한 대 피해가 두 배(0112 — 정예는 두 눈금 20, 보통 잡몹은 `MOB_BLOW`의 두 배).
pub const TIER_HEAVY_HITS: u8 = 3;
/// 보통 잡몹이 방랑자에게 주는 한 대(0289 1 — 사장 "잡몹들 데미지가 너무 강력함.."): 한 눈금(`HP_UNIT` 10)의 일곱 할. 문지기 ·
/// 필드 보스 · 정예는 한 눈금 그대로(`Enemy::blow`). 지역마다 닿은 몸이 잡몹에게 쓰러지기까지 성소 6 → 9대 · 마을 7 → 10대 ·
/// 정원 5 → 7대 · 작업층 5 → 8대(`balance::mob_blow_probe` — 문지기에게는 6 · 7 · 9 · 10대 그대로).
pub const MOB_BLOW: i32 = 7;

/// 등급 `n`(1부터)의 배율 — 표 밖이면 가장 높은 줄.
pub fn tier(n: u8) -> &'static Tier {
    &TIERS[(n.max(1) as usize - 1).min(TIERS.len() - 1)]
}

/// 굳은(0112): 자세 막대 배율·밀려나는 배율.
pub const ELITE_HARD_POISE: f32 = 2.5;
pub const ELITE_HARD_KNOCK: f32 = 0.35;
/// 사슬에 묶인 권양지기(0208): 사슬 끈(처음 자리에서 m) · 갈고리의 반 폭(m)·날아가는 빠르기(m/s)·끌어당기는 빠르기(m/s) ·
/// 3단계(사슬이 끊긴 뒤) 걸음 배율·예고 배율(2단계 위에 곱한다).
pub const CHAIN_LEN: f32 = 6.5;
pub const HOOK_R: f32 = 0.6;
pub const HOOK_SPEED: f32 = 26.0;
pub const HOOK_PULL: f32 = 13.0;
pub const UNCHAIN_SPEED: f32 = 1.3;
pub const UNCHAIN_TELE: f32 = 0.9;
/// 레일 수레(0208 4절): 끝에서 쉬는 초 · 그 마지막 예고 초 · 빠르기(m/s) · 닿는 상자(레일 방향 반 길이 · 옆 반 폭, m) ·
/// 적에게 주는 피해 · 적을 미는 빠르기(m/s). 방랑자는 맞음 한 자리(`wanderer_takes_hit`)로 한 눈금.
pub const CART_WAIT: f32 = 2.4;
pub const CART_TELE: f32 = 1.0;
pub const CART_SPEED: f32 = 9.0;
pub const CART_HALF_L: f32 = 1.2;
/// 옆 반 폭은 레일 두 줄(4 m — 지도의 `|` 두 칸)을 덮는다(4차 QA, 0380 고침): 1.1이던 때는 레일 칸의 바깥 반쪽이 비어
/// 비킬 자리의 방랑자 곁(레일 가장자리)에 선 적을 수레가 지나쳤다. 비킬 자리(레일 곁 한 칸)는 그대로 안전하다.
pub const CART_HALF_W: f32 = 1.9;
/// 수레 짐칸의 그림 반 폭(m) — 쉬는 수레가 몸을 막는 상자도 이것(4차 QA). 맞는 띠(`CART_HALF_W`)는 이보다 넓어 레일 두 줄을 다
/// 덮고, 띠 예고가 그 너비를 그린다.
pub const CART_BODY_W: f32 = 1.1;
pub const CART_DAMAGE: i32 = 40;
pub const CART_KNOCK: f32 = 9.0;
/// 뿌리 구멍(0381 — 성소의 기믹): 문지기의 뿌리 파동을 땅이 혼자 낸다. 쉬는 초 · 퍼지는 끝(m) · 적을 휘청이게 하는 초 ·
/// 적을 바깥으로 미는 빠르기(m/s). 예고 초 · 빠르기 · 맞는 띠는 문지기의 파동 그대로(`species::WARDEN`, 띠 0.7 m).
/// 방랑자는 맞음 한 자리(`wanderer_takes_hit`)로 한 눈금, 뛰면 넘는다. 적은 피해 없이 휘청만 — 싸우는 중인 것만(서 있는 것은 깨우지 않는다).
pub const VENT_REST: f32 = 3.4;
pub const VENT_REACH: f32 = 8.0;
/// 뿌리 구멍의 예고 소리 · 나오는 '둥'이 들리는 거리(m, 4차 QA): 퍼지는 끝 + 3 m. 문지기의 고리 예고와 같은 소리라 문지기 싸움터
/// 안에서 들리면 문지기의 예고로 헷갈린다(시험이 싸움터 바닥이 이 거리 밖인지 본다).
pub const VENT_HEARD: f32 = VENT_REACH + 3.0;
pub const VENT_BAND: f32 = 0.7;
pub const VENT_STAGGER: f32 = 1.0;
pub const VENT_KNOCK: f32 = 4.0;
/// 뿌리 구멍의 파동이 닿는 높이 차(m): 경사로는 타고 단 · 성벽길(+3 m)은 넘지 않는다.
pub const VENT_DY: f32 = 1.5;
/// 깨진 종 조각(0383 — 마을의 기믹, `world::vent::VentKind::Bell`): 매달린 종 조각이 흔들려 깨진 종지기의 울림 고리를 한 겹 혼자
/// 낸다. 쉬는 초 · 퍼지는 끝(m). 예고 초 · 빠르기는 종지기의 고리 그대로(`species::BELLKEEPER`), 맞는 띠 · 높이는 뿌리 구멍과 같다.
/// 방랑자는 한 눈금(뛰면 넘는다), 적은 건드리지 않는다 — 집 진 집게(0349)만: 엎드린 집을 흔들어 일으키고, 숨은 집을 흔들어 연다.
pub const BELL_REST: f32 = 3.6;
pub const BELL_REACH: f32 = 8.0;
/// 울림판(0384 — 울림이 머무는 곳의 기믹, `world::vent::VentKind::Plate`): 바닥의 둥근 판이 치는 이 없는 종의 박자로 위의 것을
/// 띄운다. 쉬는 초 · 예고 초(판 위의 돌이 떨며 떠오른다) · 판의 반지름(m) · 띄운 뒤 흙먼지가 판 끝까지 번지는 초(그림) · 적이 피해
/// 없이 휘청이는 초 · 띄우는 높이(m — 발이 판보다 이만큼 위까지: 뛰어서는 못 넘는다). 되울림 판은 예고의 소리가 이 초 뒤에
/// 맞은편 벽에서 닿는다(예고 1초 가운데 — 소리를 기다리면 늦다).
pub const PLATE_REST: f32 = 3.2;
pub const PLATE_TELE: f32 = 1.0;
pub const PLATE_R: f32 = 2.4;
pub const PLATE_AFTER: f32 = 0.4;
pub const PLATE_STAGGER: f32 = 1.2;
pub const PLATE_DY: f32 = 2.5;
/// 되울림 판의 소리 자리: 판들의 가운데에서 판의 맞은편으로 이 배수만큼(벽 가까이).
pub const PLATE_ECHO_FAR: f32 = 1.6;
pub const PLATE_ECHO_DELAY: f32 = 0.75;
/// 울림판의 예고 · 띄움 소리가 들리는 거리(m) — 판 끝 + 9 m(뿌리 구멍과 같은 꼴: 곁의 판만 들린다).
pub const PLATE_HEARD: f32 = PLATE_R + 9.0;
/// 당기는 뿌리(0386 — 뿌리의 안쪽의 기믹, `world::roots`): 바닥을 가로지르는 뿌리줄(폭 두 칸)이 한쪽 끝의 마디 쪽으로 그 위의
/// 것을 끈다. 쉬는 초 · 예고 초(줄 테두리가 밝아지고 잔뿌리가 마디 쪽으로 쓸린다) · 끄는 초 · 끄는 빠르기(m/s). 끄는 빠르기는
/// 걷기(`MOVE_SPEED` 6.0)의 절반 — nail 물살(0275 `STREAM_PUSH` 46 / 걷기 90 ≈ 0.51)과 같은 몫이라 거슬러 걸을 수 있다(더하는
/// 빠르기일 뿐 걷기를 빼앗지 않는다). 끌림만으로는 다치지 않는다.
pub const ROOT_REST: f32 = 3.0;
pub const ROOT_TELE: f32 = 1.0;
pub const ROOT_PULL_TIME: f32 = 1.6;
pub const ROOT_PULL: f32 = 3.0;
/// 기의 줄(0386 5절 — "들어서면 처음 한 번 끌려간다")은 판이 시작될 때 돌지 않고 기다리다가, 방랑자가 줄의 테에서 이만큼(m) 안에
/// 처음 들면 예고부터 돈다(Stage 6 QA — 줄이 판 시작부터 제 박자로 돌아 화로에서 1 ~ 4초 머물다 가면 끌리지 않고 지나갔다, 24번에
/// 11번). 걷기 6 m/s로 예고 1초 동안 6 m — 4 m 밖에서 들면 끌림이 시작될 때 폭 4 m 줄 위에 있다.
pub const ROOT_WAKE: f32 = 4.0;
/// 마디를 치면 그 줄이 멈추는 초(예고도 끌림도 없다 — 멈춘 뒤 곧바로 예고부터 다시 돈다). 끌리는 중에 치면 바로 끊긴다.
pub const ROOT_STOP: f32 = 4.0;
/// 예고 소리가 들리는 거리(m — 마디 자리에서, 뿌리 구멍과 같은 꼴: 곁의 줄만 들린다).
pub const ROOT_HEARD: f32 = 11.0;
/// 끌림이 끝날 때 마디 곁(이 반지름 m 안)에 둘 넘게 모인 적은 서로 부딪혀 피해 없이 `ROOT_BUMP`초 휘청인다.
pub const ROOT_BUMP_R: f32 = 2.0;
pub const ROOT_BUMP: f32 = 0.8;
/// 마디의 맞는 반지름(m — 몸이 아닌 혹 하나: 칼끝 · 탄이 이만큼 안에 닿으면 맞는다).
pub const ROOT_KNOT_R: f32 = 0.9;
/// 뿌리 들쥐(0386 6절 — 뿌리의 안쪽의 생명체, `Behavior::Scurry`): 이끼먹이의 몸을 이만큼 줄인다(그림 · 판정의 몸) · 줄 위를 달리는
/// 빠르기(m/s — 걷는 방랑자보다 느리다) · 줄의 두 끝에서 이만큼(m) 안쪽에서 돌아선다 · 달리는 쪽 앞 이만큼(m) 안에 방랑자가 있으면
/// 돌아선다. 줄이 끌기 `ROOT_TELE + RAT_LEAD`초 전에 줄 밖으로 뛴다 — 예고(1초)보다 조금 먼저라 들쥐가 뛰는 것이 "곧 끈다"의 첫 몸짓이다.
/// 뛰어 비키는 자리는 줄의 가장자리에서 이만큼(m) 밖(제가 앉혀진 쪽 — 막혔으면 맞은쪽).
pub const RAT_SCALE: f32 = 0.55;
pub const RAT_SPEED: f32 = 2.2;
pub const RAT_END: f32 = 0.8;
pub const RAT_SHY: f32 = 3.0;
pub const RAT_LEAD: f32 = 0.5;
pub const RAT_CLEAR: f32 = 0.8;
/// 실 거미(0388 6절 — 빈 자리의 생명체, `Behavior::Climb`): 판정의 몸을 이끼먹이의 이만큼으로(반지름 · 키 — 그림은 제 몸
/// `thread_spider.glb`를 그대로 그린다, 다리 끝까지 0.93m · 꼭대기 0.28m, Stage 7 QA 6단계 ①) · 실 위를 오가는 빠르기
/// (m/s — 들쥐보다 느리다) · 실의 두 끝에서 이만큼(m) 안쪽에서 돌아선다 · 서 있는 실벽에서는 땅에서 이만큼(m) 높이의 벽 낯을 가로로
/// 오간다(벽의 걷는 쪽 낯 — 몸은 걸리지 않는다). 실이 예고를 시작하면(벽이 쓰러지기 · 다리가 흔들리기 시작하면) `SPIDER_CLIMB`초에
/// 머리 위 `SPIDER_RISE` m까지 실을 타고 올라가 사라지고, 그 실이 다시 길이 되면(쓰러진 벽 · 다른 자리에 새로 누운 다리) 같은 초에
/// 그 길의 가운데로 내려온다. 실이 위태로워지면(매듭이 닳기 시작 · 가는 다리 곁의 방랑자 — `SPIDER_WARY`) 예고를 기다리지 않고
/// 오르니 거미가 오르는 것이 "곧 무너진다"의 첫 몸짓이다(Stage 7 QA 6단계 ②).
pub const SPIDER_SCALE: f32 = 0.4;
pub const SPIDER_SPEED: f32 = 0.9;
pub const SPIDER_END: f32 = 0.6;
pub const SPIDER_WALL_LIFT: f32 = 1.6;
pub const SPIDER_CLIMB: f32 = 0.6;
pub const SPIDER_RISE: f32 = 6.0;
/// 실 거미가 예고보다 먼저 오르는 거리(m, Stage 7 QA 6단계 ②): 가는 다리의 자리에서 방랑자가 이만큼 안으로 다가오면 오른다(올라서면
/// 다리가 흔들린다 — `MOTH_THIN_SWAY`). 매듭이 닳기 시작한 실에서도 오른다(거리와 상관없이). 해 없는 생물의 몸짓 — 규칙의 때는 그대로.
pub const SPIDER_WARY: f32 = 1.5;
/// 몸의 선행(0386 8절): 그 자리(지도 `^`)에서 이만큼(m — 평면) 안에 가만히 서면 손을 뻗는다(한 칸 남짓 — 마디 곁에 선 것).
pub const REACH_NEAR: f32 = 2.2;
/// 엮인 잔재(0386 6절 — 뿌리의 안쪽의 잡몹): 지도의 표지 하나에 셋이 선다(`World::spawn_bound`)(가운데가 이끈다 · 양끝이 따른다). 양끝이 이끄는 것의 옆
/// (바라보는 쪽에 직각)으로 떨어져 서는 거리(m — 짧은 뿌리 끈) · 한 마리의 체력 = 잔재의 이만큼(`species::BOUND`가 눈금에 맞춰 쓴다) ·
/// 가운데를 먼저 쓰러뜨리면 엮임이 끊겨 양끝이 피해 없이 휘청이는 초.
pub const BOUND_GAP: f32 = 1.4;
pub const BOUND_HP_MUL: f32 = 0.7;
pub const BOUND_SNAP: f32 = 1.5;
/// 뿌리 손(0386 6절): 바닥에 박힌 손 — 걷지도 끌리지도 않는다. 방랑자가 이 거리(m) 안에 오면 원판을 예고하고(`HAND_TELE`초 —
/// 받아친다) 잡는다: 작은 한 대(`HAND_BLOW` — 보통 잡몹 한 대, 등급으로 두 배가 되지 않는다) + `HAND_HOLD`초 못 움직인다(줄 매달이의
/// 잡기와 같은 길). 받아치면 땅속으로 들어가 `HAND_SUNK`초 못 나온다(그동안 맞지 않는다). 잡은 뒤 쉬는 초(`HAND_REST` — 잇달아
/// 잡혀 묶이지 않게).
pub const HAND_REACH: f32 = 1.8;
pub const HAND_TELE: f32 = 1.0;
pub const HAND_BLOW: i32 = MOB_BLOW;
pub const HAND_HOLD: f32 = 0.8;
pub const HAND_SUNK: f32 = 3.0;
pub const HAND_REST: f32 = 1.6;
/// 쥔 것(0386 7절 — 뿌리의 안쪽의 문지기, `world/grasp.rs`): 마당 한가운데 바닥에서 솟은 큰 뿌리 손. 손가락 다섯 = 마디 다섯 —
/// 마당의 당기는 뿌리줄 다섯을 하나씩 쥐었다(지도 `tools/maps/inner.py` — 손 곁의 줄은 제 박자로 돌지 않고 손이 당길 때만 끈다).
/// 손바닥은 피해 · 자세 피해를 받지 않고 튕긴다(`Enemy::palm`). 마디 하나가 견디는 닳음(평타 · 강타 · 탄의 피해를 그대로 —
/// 칼 한 대 ≈ 10 · 강타 ≈ 20, 평타 서른 대쯤) — 체력 띠는 다섯 마디의 남은 닳음의 합(`species::GRASP.hp`가 이 곱).
/// 스킬 · 광역은 마디를 닳게 하지 않는다(줄 마디와 같은 길 — 칼끝 · 탄만), 그래서 다른 문지기(2000)보다 작게 둔다.
pub const GRASP_FINGERS: usize = 5;
pub const GRASP_KNOT_WEAR: i32 = 300;
/// 손가락이 몇 개 펴지면 2단계(남은 둘이 함께 당기고 손바닥이 바닥을 눌러 뿌리 고리를 올린다).
pub const GRASP_ROUSE_OPEN: usize = 3;
/// 당기기 사이의 쉬는 초(앞 당김이 끝난 뒤부터 · 1단계 · 2단계) · 깨어난 뒤 첫 당김까지의 초. 당김 하나의 예고 · 끄는 초 · 빠르기는
/// 당기는 뿌리 그대로(`ROOT_TELE` 1초 → `ROOT_PULL_TIME` · `ROOT_PULL`).
pub const GRASP_PULL_GAP: f32 = 1.4;
pub const GRASP_PULL_GAP_ROUSED: f32 = 1.0;
pub const GRASP_FIRST_PULL: f32 = 1.2;

// 다시 맺힌 매듭(0388 7절 · 9절 4 — 빈 자리의 문지기, `world/knot.rs`): 빈 돌자리(맞지 않는다) 둘레 120°마다 바닥에서 솟은 큰 매듭
// 셋이 실로 삼각을 이룬다. 매듭마다 적(락온된다)이고 체력 띠는 셋의 합(`species::KNOT.hp`가 이 곱 — 빈 자리의 몸이 든다).
/// 매듭의 수 · 빈 자리에서 매듭까지(m — 셋의 실은 빈 자리에서 `KNOT_SPREAD / 2` 떨어져 지난다).
pub const KNOT_STRANDS: usize = 3;
pub const KNOT_SPREAD: f32 = 5.5;
/// 매듭 하나의 체력(평타 · 강타 · 탄 · 스킬 · 광역 모두 든다 — 마디가 아니라 적이다). 보스 모의(`balance::knot_fight_length`,
/// p 0.5 · 몸 E / F)로 맞췄다(0388 9절 4 — 앞 지역의 필드 보스 굴벌레 50% / 94%보다 한 걸음 어렵게): 처음 울타리(가장 좁게 9 m)에서
/// 600 = 16% / 62%. Stage 7 QA 6(울타리 4 m — 매듭 밖의 숨을 자리가 없어졌다) · 5단계 ⑤(빈 자리 곁의 고리) 뒤로 600 = 9% / 48%라
/// 다시 맞췄다(Stage 7 QA 5단계 ④): 550 = 22% / 61% · 560 = 22% / 57% · **570 = 18% / 58%(약 66초)** · 580 = 12% / 60%,
/// p 0.7은 570에서 88% / 99%(처음 600과 같다). 셋의 합이 피해 눈금 10의 배수여야 한다(빈 자리의 체력 띠).
/// 0404(깊은 단): 570 → **600**(+5%) — 뒤 지역 보스의 체력은 힘 여섯째 단의 몫(+25%)보다 늘 적게 올린다. 힘 6단의 몸으로 66 → 58초
/// (p 0.5), 다섯 단에 머문 몸은 69초.
pub const KNOT_HP: i32 = 600;
/// 조이기(1단계: 셋이 차례로 하나씩 · 2단계: 남은 둘이 함께): 당기는 매듭에서 남은 매듭으로 이어진 실이 길 예고(`KNOT_PULL_TELE`) 뒤
/// 팽팽해지며 그 줄 위를 친다(받지 못한다 — 비킨다 · 구른다, 뛰어도 맞는다). 깨어난 뒤 첫 당김까지 · 팽팽해진 뒤 다음 당김까지(초).
pub const KNOT_PULL_TELE: f32 = 1.0;
pub const KNOT_FIRST_PULL: f32 = 1.2;
pub const KNOT_PULL_GAP: f32 = 2.2;
pub const KNOT_PULL_GAP_ROUSED: f32 = 1.8;
/// 팽팽해진 실이 치는 띠의 반폭(m — 실의 가운데 줄에서, 방랑자 몸은 판정이 더한다).
pub const KNOT_LINE_HALF: f32 = 0.6;
/// 실의 울타리(싸움터의 가장자리 — 방랑자가 넘지 못하는 둥근 벽): 처음 반지름 · 당길 때마다 조이는 만큼 · 가장 좁은 반지름(m) ·
/// 조이고 풀리는 빠르기(m/s). 매듭 하나를 끊을 때마다 처음 넓이로 풀린다. 깨어날 때 방랑자가 처음 반지름 밖이면 그 밖에서
/// (`KNOT_FENCE_GIVE`만큼 더) 시작해 조여 온다 — 문을 들어선 자리에서 갑자기 밀리지 않게.
/// Stage 7 QA 6 · 7(2026-12-15): 처음 넓이는 싸움터 바닥 안(빈 자리에서 북쪽 벽까지 9 m — 두 겹 띠가 바닥에 다 눕게 8.5 m, 18 m는
/// 남 · 북 벽 밖이라 보이지 않았다), 가장 좁게는 **매듭(`KNOT_SPREAD` 5.5 m)보다 안쪽** 4 m — 다 조이면 방랑자는 매듭 사이 줄(빈
/// 자리에서 2.75 m + 반폭 · 몸 0.95 m)과 곁의 휘두름이 닿는 곳에만 선다. 매듭 밖 줄 사이(옛 울타리 9 m 안)는 줄이 지나지 않아 60초에
/// 한 대도 맞지 않았다. 조이는 수는 그대로 넷(8.5 → 4 m를 1.125 m씩).
pub const KNOT_FENCE_FULL: f32 = 8.5;
pub const KNOT_TIGHTEN: f32 = 1.125;
pub const KNOT_FENCE_MIN: f32 = 4.0;
/// 2단계에 빈 자리에서 퍼지는 고리의 반지름(m — 싸움터를 다 덮는다, 울타리와 따로).
pub const KNOT_WAVE_R: f32 = 18.0;
pub const KNOT_FENCE_SPEED: f32 = 2.0;
pub const KNOT_FENCE_GIVE: f32 = 1.0;
/// 울타리에 밀린 방랑자가 이만큼(m) 안쪽까지는 아직 울타리에 닿아 있는 것(닿는 소리 · 빛 `FenceTouch`는 닿기 시작할 때 한 번).
pub const KNOT_FENCE_TOUCH: f32 = 0.1;
/// 빈 자리에 붙어 서기(Stage 7 QA 5단계 ⑤ — 1단계): 빈 자리 가운데에서 이만큼(m — 몸 1.1 + 방랑자 0.45에 여유) 안에 `KNOT_HUG_WAIT`초
/// 넘게 머물면 빈 자리가 바닥을 눌러 2단계와 같은 고리(`Atk::Wave` — 예고 뒤 퍼진다, 넘는다)를 올린다. 줄 · 휘두름이 닿지 않고 매듭도
/// 칠 수 없는 쉼터였다(12방위 60초에 한 대도 맞지 않았다).
pub const KNOT_HUG_R: f32 = 2.0;
pub const KNOT_HUG_WAIT: f32 = 1.5;
/// 곁의 휘두름: 매듭 곁(이만큼 m 안)이면 실로 휘감아 쓴다(부채꼴 예고 — 받아친다) · 예고(초) · 받아치면 그 매듭이 휘청이는 초.
pub const KNOT_LASH_R: f32 = 4.0;
pub const KNOT_LASH_TELE: f32 = 0.8;
pub const KNOT_REEL: f32 = 1.2;
/// 풀림(셋이 다 끊겼다): 모였던 실이 마른 뿌리 쪽으로 흘러가는 그림의 초(렌더만 읽는다) · 지도에 마른 뿌리가 없는 마당(시험 · 모의)의
/// 흘러갈 쪽(북동 — 빈 자리에서 이만큼 m).
pub const KNOT_UNRAVEL_TIME: f32 = 2.4;
pub const KNOT_DRIFT_FAR: f32 = 20.0;

// 물길(0390 4절 — 목마른 뿌리의 기믹, `world::sluice`).
/// 수문의 손잡이를 당길 수 있는 거리(m).
pub const SLUICE_REACH: f32 = 2.0;
/// 물머리가 물길을 나아가는 빠르기(m/s) — 당긴 자리에서 틈까지 1초 안팎: 물이 가는 것이 보이되 기다리게 하지 않는다(0390 11절).
pub const SLUICE_FLOW: f32 = 14.0;
/// 앞 물길이 마른 뒤 그 틈에 가시가 솟기까지의 예고(초 — 솟을 자리의 띠, 길 예고).
pub const THORN_TELE: f32 = 1.0;
/// 가시의 높이(m — 걸음 · 탄 · 시선을 막는다).
pub const THORN_H: f32 = 2.0;
/// 솟는 가시에 찔린 적이 받는 피해 · 휘청이는 초(쓰러뜨리지는 않는다 — 문지기 · 필드 보스는 아무 일도 없다). 방랑자는 다치지 않는다
/// (0390 10절 2). 쓰러지는 실벽(`SEAM_CRUSH`)보다 가볍다: 몇 번이고 다시 쓴다.
pub const THORN_PRICK: i32 = 30;
pub const THORN_STAGGER: f32 = 1.5;
/// 솟는 가시에 밀린 몸이 틈 밖으로 띄우는 틈(m).
pub const THORN_CLEAR: f32 = 0.2;
/// 가시가 조이고 솟는 소리 · 물이 닿는 소리가 들리는 거리(m).
pub const SLUICE_HEARD: f32 = 16.0;

// 모인 실(0388 4절 — 빈 자리의 기믹, `world::seam`): 실 구덩이(막힌 바닥 — 탄은 넘는다) · 실벽(매듭을 끊으면 구덩이 쪽으로 쓰러져
// 다리가 된다) · 다리(매듭을 끊으면 내려앉고, 풀린 실이 짝 자리에 새 다리로 눕는다).
/// 매듭 하나가 견디는 닳음(평타 · 강타 · 탄의 피해를 그대로 — 칼 평타 한 대 ≈ 10이라 평타 넷쯤, 강타 둘). 스킬 · 광역은 닳게 하지
/// 않는다(마디와 같은 길 — 칼끝 · 탄만).
pub const SEAM_KNOT_WEAR: i32 = 40;
/// 매듭의 맞는 반지름(m — 당기는 뿌리의 마디와 같은 혹 하나).
pub const SEAM_KNOT_R: f32 = 0.9;
/// 실벽이 끊긴 뒤 쓰러지기까지의 예고(초 — 쓰러질 띠가 바닥에 차오른다, 길 예고 · 받지 못한다).
pub const SEAM_FALL_TELE: f32 = 1.0;
/// 쓰러지는 실벽에 깔린 적이 받는 피해 · 휘청이는 초(문지기 · 필드 보스는 피해만). 쓰러뜨리지는 않는다(체력 1은 남는다 — 0388 10.3).
pub const SEAM_CRUSH: i32 = 50;
pub const SEAM_CRUSH_STAGGER: f32 = 1.5;
/// 쓰러지는 실벽에 깔린 방랑자가 받는 한 대 — 이 지역(등급 7) 잡몹 한 대 몫(`MOB_BLOW`의 두 배 — `TIER_HEAVY_HITS`부터). 맞음 한
/// 자리(`wanderer_takes_hit`)로 — 구르기의 무적은 통한다(비킨다).
pub const SEAM_CRUSH_BLOW: i32 = MOB_BLOW * 2;
/// 다리의 매듭이 끊긴 뒤 흔들리다 내려앉기까지의 초(예고 — 다리가 늘어지며 흔들린다).
pub const SEAM_SWAY: f32 = 1.0;
/// 내려앉는 다리에 끌려 내려간 적이 받는 피해 · 가까운 끝에서 휘청이는 초(엘리트 · 문지기 · 필드 보스는 피해 반, 문지기 · 필드 보스는
/// 휘청이지 않는다 — 좀벌레만은 `MOTH_DROP_SHARE` + 휘청). 쓰러뜨리지는 않는다. 방랑자는 가까운 끝으로 내려설 뿐 다치지 않는다(0388 10.3).
pub const SEAM_DRAG: i32 = 50;
pub const SEAM_DRAG_STAGGER: f32 = 2.0;
/// 내려앉은 다리의 실이 짝 자리에 새 다리로 눕기까지의 초.
pub const SEAM_GATHER: f32 = 1.0;
/// 매듭이 끊기는 소리(팽팽한 실이 튕긴다) · 실벽이 쓰러지는 소리 · 다리가 눕는 소리가 들리는 거리(m — 그 자리에서).
pub const SEAM_HEARD: f32 = 11.0;
/// 실 구덩이를 막는 상자의 깊이(m — 땅 아래로만: 걷기 · 길찾기는 막고 탄 · 시선 · 던진 것은 위로 넘는다)와 땅에서 띄운 틈(m).
pub const SEAM_PIT_DEPTH: f32 = 2.0;
pub const SEAM_PIT_GAP: f32 = 0.05;

// 실 감긴 잔재(0388 6절 — 빈 자리의 잡몹, `world/strung.rs`): 위에서 내려온 실 한 가닥에 매달려 움직이는 잔재. 바닥에 그 실의 매듭이
// 몸 뒤를 따라다닌다 — 매듭을 끊으면 체력과 상관없이 바로 쓰러진다.
/// 매듭이 몸 뒤를 따라오는 거리(m — 몸이 걸어온 길을 따라 이만큼 뒤, 0388 11절: 2 ~ 4 m의 가운데). 몸과 마주 선 방랑자에게서 몸
/// 너머 — 칼(평타 닿는 거리 ≈ 2 m)로는 몸을 돌아가야 닿는다.
pub const STRUNG_TRAIL: f32 = 3.0;
/// 매듭이 지나온 길을 적는 간격(m)과, 한 틱에 이보다 멀리 옮겨진 몸(다리에 끌려 내려간 몸 · 다시 세운 몸)은 끌려 온 쪽 너머에 매듭을
/// 새로 놓는다(m).
pub const STRUNG_STEP: f32 = 0.3;
pub const STRUNG_SNAP: f32 = 1.5;
/// 매듭이 몸에서 떨어져 있는 가장 짧은 거리(m — Stage 7 QA 3): 맞아 밀린 몸이 제 매듭 쪽으로 물러서면 매듭은 몸 뒤로 같이 밀려난다
/// (받아쳐 멈춘 동안만 빼고). 평타가 닿는 거리(≈ 2 m) + 매듭의 반지름(`STRUNG_KNOT_R`)보다 멀어 몸 앞에서 친 칼은 매듭에 닿지 않는다 —
/// 받아치고 돌아가는 답이 남는다.
pub const STRUNG_GAP_MIN: f32 = 2.5;
/// 매듭이 구덩이 · 벽 · 높이가 다른 바닥 위에 놓이면(Stage 7 QA 5) 몸 둘레(같은 거리)를 이만큼(도)씩 양쪽으로 돌려 걸을 수 있는 바닥을
/// 찾는다(반 바퀴까지 — 없으면 몸 쪽으로 `STRUNG_STEP`씩 당긴다) · 매듭 자리가 막힌 것의 가장자리에서 떨어져야 하는 거리(m).
pub const STRUNG_SEEK_DEG: f32 = 20.0;
pub const STRUNG_KNOT_CLEAR: f32 = 0.35;
/// 받아쳐 휘청이는 초 = 그동안 매듭이 제자리에 멈추는 초(0388 11절 — 보통 받아친 휘청 1.2초보다 길게: 몸을 돌아 매듭에 닿고 칠 틈).
pub const STRUNG_HOLD: f32 = 2.0;
/// 몸이 받는 피해의 배(몸을 치면 실이 출렁일 뿐 — 휘청 · 자세 깨짐도 없다).
pub const STRUNG_TAKE: f32 = 0.5;
/// 매듭이 견디는 닳음(칼끝 · 탄의 피해 그대로 — 칼 평타 셋쯤, 모인 실의 매듭 `SEAM_KNOT_WEAR`보다 가볍다) · 맞는 반지름(m).
pub const STRUNG_KNOT_WEAR: i32 = 30;
pub const STRUNG_KNOT_R: f32 = 0.7;

// 먼지 잔재(0390 6절 — 목마른 뿌리의 잡몹, `world/dust.rs`): 맞으면 이는 먼지의 반지름(m — 평타가 닿는 거리보다 조금 좁다: 칼끝 거리에
// 서면 먼지 밖이다) · 머무는 초(포자 안개의 반) · 하나 낸 뒤 다시 낼 때까지의 초(먼지가 걷힌 뒤로도 치고 락온할 틈이 남는다).
pub const DUST_R: f32 = 1.8;
pub const DUST_TIME: f32 = 2.5;
pub const DUST_REST: f32 = 6.0;

// 물 찾는 뿌리벌레(0390 6절 — 목마른 뿌리의 잡몹, `world/grub.rs`).
/// 흐르는 물을 찾는 거리(m — 제자리의 끈 `LEASH_RANGE`보다 짧다) · 물 칸의 가운데에서 이만큼(m) 안이면 물가다 · 마시는 초.
pub const GRUB_SEEK: f32 = 14.0;
pub const GRUB_SIP: f32 = 1.5;
pub const GRUB_DRINK: f32 = 3.0;
/// 마시는 중에는 물가에서 이만큼(m) 더 밀려나도 이어 마신다 — 나란히 마시는 벌레끼리 부풀며 서로 민다.
pub const GRUB_NUDGE: f32 = 0.4;
/// 다 마신 몸: 걸음의 배 · 받는 피해의 배 · 커지는 몫(그림과 판정이 같이 — `Enemy::fit_swell`).
pub const GRUB_FULL_SPEED: f32 = 0.5;
pub const GRUB_FULL_TAKE: f32 = 0.5;
pub const GRUB_SWELL: f32 = 0.35;

// 마른 우물지기(0390 7절 — 목마른 뿌리의 문지기, `world/well.rs` · `enemy/bucket.rs`).
/// 우물: 처음 선 자리에서 북쪽으로 이만큼(m) · 반폭(m) · 벽 높이(m).
pub const WELL_BACK: f32 = 2.8;
pub const WELL_R: f32 = 1.2;
pub const WELL_WALL_H: f32 = 0.9;
/// 핵이 서는 우물가 — 우물 가운데에서(m, 우물 상자의 모서리 1.7 + 몸 하나).
pub const WELL_SIDE: f32 = 2.3;
/// 나르기(1단계): 이만큼 쳤거나 이 초가 지나면 푸러 간다 · 푸는 자리에 이만큼 가까우면 숙인다(m) · 가는 걸음의 배.
pub const WELL_CHORE_BLOWS: u32 = 3;
pub const WELL_IDLE: f32 = 7.0;
pub const WELL_SIP: f32 = 0.5;
pub const WELL_HASTE: f32 = 1.7;
/// 숙인 초: 우물의 마른 흙 · 물(가장 큰 틈). 물은 우물에서 이 거리(m) 안의 것만 본다 — 다른 방의 물길을 좇지 않는다.
pub const WELL_SCOOP: f32 = 1.1;
pub const WELL_FILL: f32 = 3.0;
/// 물을 긷느라 숙인 동안 받는 피해의 배.
pub const WELL_STOOP_TAKE: f32 = 1.6;
pub const WELL_FETCH: f32 = 26.0;
/// 물을 든 동안: 휘두름의 예고 · 닿는 거리의 배, 붓기까지 치는 수.
pub const WELL_LADEN_TELE: f32 = 1.3;
pub const WELL_LADEN_REACH: f32 = 1.3;
pub const WELL_LADEN_BLOWS: u32 = 2;
/// 붓기: 잇달아 놓는 원판의 수 · 원판마다의 예고(초).
pub const WELL_POURS: u8 = 3;
pub const WELL_POUR_TELE: f32 = 0.8;
/// 2단계: 우물에서 갈 수 있는 거리(m) · 이만큼 치면 끌려간다 · 끌리는 빠르기(m/s) · 우물가에서 버티는 초(틈).
pub const WELL_TETHER: f32 = 6.0;
pub const WELL_PULL_BLOWS: u32 = 3;
pub const WELL_PULL_SPEED: f32 = 7.0;
pub const WELL_BRACE: f32 = 1.8;
/// 우물 둘레로 뻗는 뿌리줄의 수 · 물이 흐르는 쪽에서 이 각(°) 안의 줄은 뻗지 않는다.
pub const WELL_RAYS: usize = 5;
pub const WELL_WET_DEG: f32 = 60.0;

// 놓지 못한 실(0392 5절 — 아홉째 문지기, 이름은 가칭). 첫 값은 설계의 것(팽팽히 남는 1.6초), 나머지는 모의(`balance::hold_fight`)로
// 골랐다 — 잰 값은 0392 11절.
/// 마디의 수 · 마디 하나의 칸(띠는 체력이 아니라 쥔 정도 — 모두 `HOLD_KNOTS` × `HOLD_CELLS` 칸).
pub const HOLD_KNOTS: usize = 4;
pub const HOLD_CELLS: i32 = 3;
/// 2단계가 열리는 펴진 마디의 수(체력 반이 아니다 — 0386 · 0388과 같은 꼴).
pub const HOLD_ROUSE_OPEN: usize = 2;
/// 마디가 곧은 뿌리에서 선 거리(m — 대각선 네 쪽).
pub const HOLD_SPREAD: f32 = 5.0;
/// 당김: 예고(초 — 띠, 받아칠 것) · 가닥이 뻗는 길이(m).
pub const HOLD_PULL_TELE: f32 = 1.0;
pub const HOLD_STRAND_LEN: f32 = 15.0;
/// 비킨 가닥이 바닥에 팽팽히 남는 초(0392 5절 첫 값) — 그동안만 가닥을 칠 수 있다. 칼 · 탄이 닿는 가닥의 반폭(m).
pub const HOLD_TAUT: f32 = 1.6;
pub const HOLD_STRAND_R: f32 = 0.5;
/// 받아친 가닥이 늘어져 있는 초(마디의 휘청 — 그동안 다음 수는 오지 않는다).
pub const HOLD_SLACK: f32 = 1.0;
/// 붙잡힌 방랑자가 뿌리 쪽으로 끌리는 초(빠르기는 당기는 뿌리의 `ROOT_PULL` — Stage 6의 끌림) · 뿌리 곁 이만큼(m)에서 멈춘다.
pub const HOLD_DRAG: f32 = 1.2;
pub const HOLD_DRAG_STOP: f32 = 2.6;
/// 싸움이 서고 첫 당김까지(초) · 지나온 수가 끝난 뒤 다음 당김까지의 쉼(초 — 2단계는 하나 줄어든다).
pub const HOLD_FIRST_PULL: f32 = 1.6;
pub const HOLD_REST: f32 = 1.6;
pub const HOLD_REST_ROUSED: f32 = 0.8;
/// 당김이 끝난 뒤(풀림 · 가닥이 걷힘) 지나온 수가 오기까지(초).
pub const HOLD_ACT_WAIT: f32 = 0.4;
/// 넷째 마디의 가닥 둘: 첫 가닥이 끝난 뒤 둘째 가닥의 예고까지(초).
pub const HOLD_TWIN_GAP: f32 = 0.35;
/// 지나온 수(고리 · 고리 둘 · 솟는 줄)의 예고(초) · 고리가 퍼지는 끝(m) · 고리의 빠르기(m/s).
pub const HOLD_ACT_TELE: f32 = 1.0;
pub const HOLD_RING_R: f32 = 16.0;
pub const HOLD_RING_SPEED: f32 = 9.0;
/// 마지막 가닥(0392 3절 · 5절 — 마디 넷이 다 펴진 뒤 뿌리에서 방랑자에게 오는 가장 굵은 가닥). 피해가 없고 놓칠 수 없다.
/// 넷째 마디가 펴진 뒤 첫 가닥까지의 숨(초).
pub const HOLD_LAST_WAIT: f32 = 1.4;
/// 예고(초 — 길의 띠. 끝 `HOLD_LAST_AIM`초 전까지 방랑자를 따라 돈다).
pub const HOLD_LAST_TELE: f32 = 1.2;
pub const HOLD_LAST_AIM: f32 = 0.12;
/// 가닥의 반폭(m — 마디의 가닥 `HOLD_STRAND_R`보다 굵다) · 뻗는 빠르기(m/s) · 닿는 길이(m — 싸움터의 끝까지).
pub const HOLD_LAST_R: f32 = 0.8;
pub const HOLD_LAST_SPEED: f32 = 22.0;
pub const HOLD_LAST_LEN: f32 = 22.0;
/// 비킨 가닥이 걷히고 다시 오기까지(초).
pub const HOLD_LAST_AGAIN: f32 = 0.9;
/// 쥐인 뒤 버튼 안내가 뜨기까지(초) — 쥐기는 **안내가 뜬 뒤에 새로 누른** 공격 버튼만 센다(0392 12절 3).
pub const HOLD_LAST_PROMPT: f32 = 0.8;
/// 이보다 짧게 쥐었다 떼면 놓지 않는다(초) — 스친 누름이 끝을 지나치지 않게. 다시 쥐면 된다.
pub const HOLD_GRIP_MIN: f32 = 0.4;

// 수액 찾는 사슴벌레(0390 7절 — 목마른 뿌리의 필드 보스, `world/sap.rs` · `enemy/jaws.rs`). 종의 수치는 `species::BEETLE`.
/// 턱이 기둥에 박혀 멈춘 초 · 받아쳐 뒤집힌 초(둘 다 드러난다 — 반격 한 번).
pub const BEETLE_STUCK: f32 = 2.6;
/// 박힌 동안 받는 피해의 배율.
pub const BEETLE_STUCK_TAKE: f32 = 1.6;
pub const BEETLE_FLIP: f32 = 2.0;
/// 이보다 멀면(m) 들이받는다(붙어 있을 때의 셋째 수는 빼고).
pub const BEETLE_CHARGE_MIN: f32 = 4.0;
/// 돌진이 끝난 뒤 다시 멀리서 들이받기까지의 초(쉬는 1초 포함) — 그동안 걸어와 붙는다.
pub const BEETLE_WINDED: f32 = 4.0;
/// 부서진 기둥마다 남는 토막 · 이만큼 친 뒤 토막을 집으러 간다 · 몸에서 이만큼(m) 안의 토막을 집는다 · 던지는 예고(초).
pub const BEETLE_CHUNKS: u8 = 2;
pub const BEETLE_PICK_BLOWS: u32 = 2;
pub const BEETLE_PICK: f32 = 1.2;
pub const BEETLE_THROW_TELE: f32 = 0.95;
/// 제 기둥으로 치는 반지름(m — 엎드린 자리에서).
pub const BEETLE_GROUND_R: f32 = 18.0;
/// 마른 뿌리 기둥의 반폭 · 높이(m).
pub const SAP_PILLAR_R: f32 = 0.7;
pub const SAP_PILLAR_H: f32 = 3.2;

// 모으는 것(0388 6절 — 빈 자리의 잡몹, `world/gather.rs`): 쓰러진 적의 자리로 가 실을 끌어모아 되세운다.
/// 쓰러진 지 이 초 안의 자리로만 간다 · 끌어모으는 초(그동안 맞으면 끊긴다) · 되세운 적의 체력(가득의 이만큼 — 떨굼 없음, 한 자리 한 번).
pub const GATHER_WINDOW: f32 = 5.0;
pub const GATHER_TIME: f32 = 2.0;
pub const GATHER_HP: f32 = 0.5;
/// 모으는 것 하나가 되세우는 수의 상한(0388 11절 — "한 싸움에 셋": 모으는 것 하나가 한 싸움이다, 쓰러뜨리면 끝난다).
pub const GATHER_RAISES: u8 = 3;
/// 되세울 자리를 찾는 거리(m — 곧게 갈 수 있는 곳만) · 그 자리에 닿았다고 치는 거리(m).
pub const GATHER_SEEK: f32 = 14.0;
pub const GATHER_NEAR: f32 = 1.0;
/// 되세울 것이 없으면 방랑자에게서 본 가장 가까운 동료의 뒤 이만큼(m)에 선다(할퀴는 거리 안에 오면 친다).
pub const GATHER_BEHIND: f32 = 2.0;
/// 동료 뒤의 자리에 이만큼(m) 안이면 닿은 것으로 치고 그 자리에 선다(자리 둘레에서 떨지 않게).
pub const GATHER_SETTLE: f32 = 0.3;
/// 할퀴기의 한 대 — 등급과 상관없이 보통 잡몹 한 대(약하게 친다 — 먼저 칠 것은 이것의 할퀴기가 아니라 되세우기다).
pub const GATHER_BLOW: i32 = MOB_BLOW;

// 뿌리 뜯는 굴벌레(0386 7절 · 9절 5 — 뿌리의 안쪽의 필드 보스, `world/borer.rs`). 종의 수치는 `species::BORER`, 여기는 굴과 땅속의 수.
/// 땅속에 있는 초(1단계 · 2단계): 들어간 뒤 이만큼 지나야 나올 굴을 고른다(방랑자가 그 사이에 선 자리에 가까운 굴 — 고른 뒤에는
/// 흙이 솟는 예고 동안 옮기지 않는다).
pub const BORER_UNDER: f32 = 1.6;
pub const BORER_UNDER_ROUSED: f32 = 1.0;
/// 나올 굴에 흙이 솟는 예고(초 — 2단계 예고 배율을 곱한다)와 솟구칠 때 맞는 둘레의 반지름(m — 몸 가운데부터, 방랑자 몸은 렌더 ·
/// 판정이 더한다). 원판이라 받지 못한다 — 비킨다(0187). 굴 곁에 서 있으면 솟구침에 맞고, 이어지는 돌진을 받아칠 자리다.
pub const BORER_HEAVE: f32 = 1.2;
pub const BORER_HEAVE_R: f32 = 2.4;
/// 굴에 닿았다고 치는 거리(m — 몸 가운데와 굴 가운데의 평면 거리): 이만큼 안에 오면 들어간다.
pub const BORER_HOLE_NEAR: f32 = 0.6;
/// 제 굴로 치는 반지름(m — 엎드린 자리에서): 터의 굴만 쓴다(다른 방의 굴로 가지 않는다).
pub const BORER_HOLES_R: f32 = 12.0;
/// 굴의 그림 반지름(m — 렌더만 읽는다).
pub const BORER_HOLE_SIZE: f32 = 1.0;

// 실 먹는 좀벌레(0388 7절 · 9절 5 — 빈 자리의 필드 보스, `world/moth.rs`). 종의 수치는 `species::MOTH`, 여기는 다리를 갉는 수.
/// 가는 다리(좀벌레가 지나간 다리 — `Bridge::thin`) 위에 방랑자가 서면 흔들리다 내려앉기까지(초 — 1단계 · 2단계). 내려앉는 길은 매듭이
/// 끊긴 다리와 같다(방랑자는 가까운 끝으로 내려선다 — 다치지 않는다, `World::bridge_drop`).
pub const MOTH_THIN_SWAY: f32 = 1.5;
pub const MOTH_THIN_SWAY_ROUSED: f32 = 0.9;
/// 가는 다리의 실 띠의 폭(누운 자리의 짧은 쪽에 곱한다 — 그림과 걷는 띠가 같다, Stage 7 QA 5단계 ②). 띠 밖은 구덩이 위다: 방랑자가
/// 몸 가운데로 띠 밖(옛 폭 안)에 서면 실이 받치지 못해 가까운 끝으로 내려선다(다치지 않는다 — 내려앉는 다리와 같은 길).
pub const MOTH_THIN_BAND: f32 = 0.45;
/// 내려앉는 다리에 끌려 내려간 좀벌레가 받는 피해(최대 체력의 몫 — 2400의 12% = 288)와 휘청(초): 다리로 떨군 것이 갚음이 되게(Stage 7
/// QA 5단계 ③ — 큰 몸의 반 피해 25는 체력의 1%라 다리를 쓸 까닭이 없었다). 다른 큰 몸(문지기 · 다른 필드 보스 · 엘리트)은 그대로.
pub const MOTH_DROP_SHARE: f32 = 0.12;
pub const MOTH_DROP_STAGGER: f32 = 2.0;
/// 제 다리로 치는 반지름(m — 엎드린 자리에서 다리 자리의 가운데까지): 터의 다리만 갉는다(회랑의 다리로 가지 않는다).
pub const MOTH_BRIDGES_R: f32 = 14.0;
/// 실가루 뿜기의 예고(초 — 방랑자 자리에 원판, 2단계 예고 배율을 곱한다)와 뿜은 뒤의 쉼 배율(쉼 `recover`에 곱한다).
pub const MOTH_SPIT_TELE: f32 = 0.9;
pub const MOTH_SPIT_RECOVER: f32 = 1.3;
/// 줄 매달이(0384): 천장의 줄에서 내려와 잡는 예고(초 — 판의 예고와 같은 1초) · 잡힌 방랑자가 들려 못 움직이는 초 · 받아쳐 줄이
/// 끊겨 떨어진 뒤 휘청이는 초 · 매달린 몸이 바닥에서 떠 있는 높이(m — 그림만 읽는다).
pub const HANG_TELE: f32 = 1.0;
/// 줄을 쥔 몸(0384 7절): 종줄을 쥔 동안 줄 곁(처음 선 자리)에서 이만큼(m)까지만 — 2단계의 돌진은 줄을 놓고 나가, 걸어 돌아와 다시 쥔다.
pub const ROPE_LEN: f32 = 3.0;

// 소리 삼키는 달팽이(0384 7절 — 울림이 머무는 곳의 필드 보스). 종의 수치는 `species::SNAIL`, 여기는 판 위의 수.
/// 제 판 위에 앉아 있다고 치는 거리(m — 몸 가운데와 판 가운데의 평면 거리): 판(`PLATE_R`)보다 좁다 — 들이받고 미끄러져 나오면 벗어난다.
pub const SNAIL_SEAT_R: f32 = 1.0;
/// 앉아 있는 동안 받는 피해의 배율(끝수 올림, 적어도 1): 판 위에서는 단단하다.
pub const SNAIL_SEAT_TAKE: f32 = 0.25;
/// 판을 몇 번 삼키면 고리를 내뱉나(1단계 · 2단계).
pub const SNAIL_GULPS: u8 = 2;
pub const SNAIL_GULPS_ROUSED: u8 = 1;
/// 달팽이(0384)의 고리가 제 빠르기로 퍼지는 끝(m) — 그 밖은 `FAR_RING_SPEED`로 곁방 끝까지(`SNAIL.wave_radius`, 10차 QA: 판에서
/// 10 m 밖은 들이받기도 고리도 닿지 않아 활로만 한 대도 안 맞고 이겼다).
pub const SNAIL_RING_NEAR: f32 = 8.0;
pub const HANG_HOLD: f32 = 1.5;
pub const HANG_FALL: f32 = 2.0;
pub const HANG_HIGH: f32 = 2.6;
/// 줄 매달이가 친 뒤의 쉼(`Recover` — 받아칠 틈)에서 줄을 타고 다시 올라가는 끝 몇 초(그림만): 틈 내내 올라가 보이면 판정은 땅인데
/// 몸은 머리 위로 떠, 피한 방랑자에게 틈이 일찍 닫힌 것처럼 보였다(15차 QA). 그 전까지는 땅에 선다.
pub const HANG_CLIMB: f32 = 0.4;
/// 광차 탄 것(0347): 탄 것이 선 높이(m — 수레 바닥, 그림만 읽는다) · 뒤집힐 때 굴러 나오는 자리(레일 가운데 줄에서 옆으로, m —
/// 수레 반 폭 + 몸 + 틈. 레일 두 칸(4m) 안이라 늘 바닥이다).
pub const CART_SEAT: f32 = 0.45;
pub const CART_TUMBLE: f32 = 1.75;
/// 등짐꾼(0216 W2): 짐이 깨진 뒤 걸음 배율 — 짐을 잃으면 밀고 오지 못하고 이만큼 느리다.
pub const LOAD_LOST_SPEED: f32 = 0.7;
/// 남는(0112): 쓰러진 자리에 남는 고리 — 터지기까지의 초(그동안 예고)·반지름(m).
pub const ELITE_LINGER_DELAY: f32 = 1.0;
pub const ELITE_LINGER_RADIUS: f32 = 2.6;
/// 등잔 진 잔재(0344)가 쓰러진 자리의 잔불 웅덩이: 반지름(m) · 번지는 시간(초 — 이 동안은 태우지 않는다: 쓰러뜨린 손이 물러날
/// 틈) · 다 번진 뒤 타는 시간(초).
pub const LAMP_POOL_RADIUS: f32 = 1.8;
pub const LAMP_POOL_KINDLE: f32 = 0.7;
pub const LAMP_POOL_BURN: f32 = 6.0;
/// 웅덩이에 선 방랑자가 받는 한 대(작다 — 잡몹 한 대 `MOB_BLOW` 7의 반쯤. 맞은 뒤의 무적 동안은 다시 안 탄다)와
/// 웅덩이에 선 적에게 초마다 쌓이는 잔불 게이지(가득 = 1 — 잔재(배율 1.5)는 한 초 남짓 서 있으면 불이 붙는다).
pub const LAMP_POOL_BLOW: i32 = 4;
pub const LAMP_POOL_DOSE: f32 = 0.5;
/// 웅덩이의 불이 닿는 높이(m — 발이 이보다 높이 떠 있으면 안 탄다: 뛰어 넘는다).
pub const POOL_LICK: f32 = 0.5;
/// 포자 버섯(0346): 이 거리(m) 안이면 서서 부푼다 · 터진 자리의 안개가 남는 시간(초) · 부푸는 동안 몸이 커지는 몫(예고 끝에
/// 1 + 이만큼 — 렌더). 안개의 반지름은 종 표의 예고 원판(`reach` + 방랑자 몸) 그대로다 — 예고가 곧 안개의 자리.
pub const SPORE_NEAR: f32 = 1.5;
pub const SPORE_CLOUD_TIME: f32 = 5.0;
/// 안개의 키(m): 이보다 높이 · 낮게 떨어진 자리(턱 위 · 아래)는 안개 밖이다.
pub const SPORE_CLOUD_HEIGHT: f32 = 1.6;
pub const SPORE_SWELL: f32 = 0.6;
/// 이끼 덮인 문지기의 포자 뿜기(0382 — 2단계): 둘레 원판의 반지름(몸 가운데부터 — 예고 원판 = 이것 + 방랑자 몸 = 안개의 자리)
/// · 예고(초) · 몇째 수마다(`atk_count`가 이 수로 나눈 나머지 `MOSS_PUFF_AT`) · 이 거리(m) 안일 때만. 원판은 몸 밖으로 1.35 m —
/// 칼끝이 닿는 거리에 서면 안개 밖이다(안개 밖에서 친 첫 한 대가 눈 먼 문지기의 등을 잡는다 — 0382 "결").
pub const MOSS_PUFF_R: f32 = 2.1;
pub const MOSS_PUFF_TELE: f32 = 1.0;
pub const MOSS_PUFF_EVERY: u32 = 4;
pub const MOSS_PUFF_AT: u32 = 3;
pub const MOSS_PUFF_NEAR: f32 = 6.0;
/// 수류탄(0051): 중력(m/s²), 땅에서 튕길 때 남는 위·옆 속도 비, 쇠뇌 볼트가 수류탄을 맞히는 거리(m), 폭발 고리가 보이는 초.
pub const BOMB_GRAVITY: f32 = 22.0;
/// 손이 거리를 고를 때 수류탄이 터지는 자리의 끝(m, 0307 — `Grenade::reach`). 예전 자동 조준(0051)의 7m.
pub const GRENADE_REACH: f32 = 7.0;
/// 터지는 자리를 맞출 던질 거리를 반씩 좁히는 횟수(0307 — `World::grenade_to`). 12번이면 7m를 2mm까지.
pub const GRENADE_AIM_STEPS: usize = 12;
pub const BOMB_BOUNCE: f32 = 0.4;
pub const BOMB_SKID: f32 = 0.6;
pub const BOMB_SHOT_REACH: f32 = 0.8;
pub const BLAST_SHOW: f32 = 0.45;
pub const STICK_DEADZONE: f32 = 0.2;
/// 오른쪽 스틱 튕김(0338 — 락온 대상 바꾸기): 이 기울기를 넘는 순간 한 번, 이 아래로 돌아와야 다음 튕김을 센다.
pub const FLICK_PUSH: f32 = 0.6;
pub const FLICK_REST: f32 = 0.3;

/// 랩에서 바꾸는 값. 새 값 = 여기 한 줄 + `SPECS` 한 줄.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum P {
    CamQPitch,
    CamQDist,
    CamQFov,
    CamQLag,
    CamQYaw,
    CamLFov,
    CamFDist,
    CamFHeight,
    CamFLookAhead,
    CamFLookHeight,
    CamLYawLag,
    CamBlend,
    CamCollideRadius,
    MoveSpeed,
    MoveAccel,
    TurnSpeed,
    DodgeDist,
    DodgeTime,
    AttackStartup,
    AttackActive,
    AttackRecovery,
    AttackRange,
    AttackArc,
    Hitstop,
    Knockback,
    LockRange,
    LockLose,
    Shade,
    CamLYawMax,
    CamLNear,
    CamLCatch,
    CamLCatchAt,
    CamPullOut,
    CamQLead,
    CamBlendTurn,
    CamBlendExit,
    MoveHoldMax,
    CamQYawMode,
    TurnTime,
    TurnOver,
    TurnSettle,
    TurnSnap,
    TurnPlant,
    TurnCooldown,
    SpillRange,
    SpillPerM,
    SpillMax,
    SpillOut,
    SpillStagger,
    SpillBossMass,
    SpillBossStagger,
    SlamDamage,
    SlamStagger,
    Haze,
    AimRange,
    AimCone,
    AttackLunge,
    HitStun,
    HitIframes,
    HitKnock,
    StaminaMax,
    StaminaRegen,
    StaminaDelay,
    StaminaDodge,
    StaminaAttack,
    ParryWindow,
    ParryTime,
    ParryStamina,
    ParryStagger,
    ParryBossStagger,
    ParryReach,
    ParryCrit,
    JumpHeight,
    JumpTime,
    JumpStamina,
    JumpAirControl,
    JumpClear,
    JumpLand,
    PlungeDamage,
    PlungeRange,
    PlungeLand,
    HeavyCharge,
    HeavyStartup,
    HeavyActive,
    HeavyRecovery,
    HeavyFullBonus,
    HeavyRange,
    HeavyArc,
    HeavyLunge,
    HeavyKnock,
    HeavyStagger,
    HeavyBossStagger,
    HeavyStamina,
    HeavyHoldStart,
    FlaskHeal,
    FlaskRaise,
    FlaskTime,
    FlaskLock,
    FlaskWalk,
    RenderToon,
    RenderRim,
    RenderOutline,
    AnimTailGain,
    AnimTailHz,
    AnimTailDamp,
    AnimHeadGain,
    AnimLeanGain,
    AnimSquash,
    RenderLockFade,
    RenderActorShadow,
    HeavyChargeWalk,
    CastSpeed,
    CastRange,
    CastCooldown,
    CastStartup,
    CastTime,
    CastWalk,
    ComboKeep,
    ComboLink,
    AttackBuffer,
    PoiseBase,
    PoisePerHp,
    PoiseBoss,
    PoiseBreak,
    PoiseBreakBoss,
    PoiseLock,
    PoiseDelay,
    PoiseDecay,
    ThrowStartup,
    ThrowTime,
    PoiseBreakDamage,
    CastHoldStart,
    CastCharge,
    DodgeCancel,
    LandCancel,
    RenderEdge,
    RenderEdgeDark,
    RenderEdgeLight,
    RenderEdgeDepth,
    RenderEdgeCrease,
    RenderFog,
    RenderMotes,
    RenderSky,
    RenderFlora,
    RenderResident,
    RenderRows,
    RenderSsaa,
    RenderMenuFine,
    TurnWobbleIn,
    TurnWobbleOut,
    TurnStartStagger,
    ParryStaminaGain,
    RenderFloorCalm,
    RenderKeyLight,
    RenderGrade,
    RenderBloom,
    RenderVignette,
    /// 빛나는 것의 빛(0320): 화면의 밝고 따뜻한 화소가 둘레 표면을 비춘다 — 세기(0 = 옛 그림).
    RenderGlowLight,
    /// 불빛 그림자(0321): 화로 · 횃불의 빛을 화면의 깊이로 가려 그 반대쪽에 그림자를 드리운다 — 진하기(0 = 끔).
    RenderFireShadow,
    /// 맞닿은 곳의 그늘(0329): 물체와 바닥 · 벽과 바닥이 만나는 곳을 화면의 깊이로 찾아 어둡게 — 진하기(0 = 끔).
    RenderAo,
    /// 싸움의 빛(0329): 마법탄 · 저주탄 · 눈발이 둘레를 비추고(차가운 빛도) 불티 마당까지 그림자를 드리운다 — 세기(0 = 끔).
    RenderFightLight,
    /// 상자 빛(0331): 배우 그림자의 가림판을 땅에 누인 판으로 찍는다(전단 투영 — 0 = 옛 정사영 · 번짐 없음) ·
    /// 몸에서 먼 그림자가 번지는 몫(0 = 어디나 또렷).
    RenderShadowBox,
    RenderShadowSoft,
    /// 화면을 민다(0332): 퍼지는 충격파 고리가 지나는 띠에서 화면이 굴절한다 — 세기(0 = 끔) ·
    /// 불 위의 아지랑이(0 = 끔).
    RenderShockBend,
    RenderHeatHaze,
    RenderGovernor,
    /// 배율 1로 떨어지는 화면(720 · 800줄)을 배율 2로 올린다(0335 — 0 = 옛 길: 화면의 화소를 그대로).
    RenderRowsLift,
    RenderCoarse,
    /// 프레임 시간을 화면의 박자에 맞춰 고른다(0337 `app/cadence.rs` — 0 = 잰 값 그대로).
    RenderEven,
    /// 물에 비친 빛(0322): 곁의 불이 수면에 남기는 빛길의 세기(0 = 끔).
    RenderWaterLight,
    /// 바람결(0323): 풀이 자리(육각)마다 다른 결로 눕는 몫(0 = 옛 한 방향 바람).
    RenderWindHex,
    /// 돌 쌓기(0327): 벽 옆면을 켜마다 엇갈린 돌로, 꼭대기를 갓돌로 굽는다(0 = 옛 통짜 덩어리 — 다시 굽는다).
    RenderStonework,
    /// 표면의 결(0328): 돌 · 흙의 면에 화소 크기의 결과 돋음(곱 — 0 = 끔), 돌의 가는 금(곱 — 0 = 끔),
    /// 벽 밑이 땅 빛으로 스미는 접촉 지우기(0 = 끔 — 다시 굽는다).
    RenderGrain,
    RenderCracks,
    RenderContact,
    RenderFx,
    RenderWind,
    HudHurtEdge,
    FeelZoom,
    /// 스킬(0151): 모든 대기에 곱하는 배율, 스킬이 아닌 것으로(스킬로) 쓰러뜨렸을 때 대기가 당겨지는 초("기세"),
    /// 두 버튼을 함께 누른 것으로 치는 시동 안의 창(초), 게이지가 차는 몫(맞힌 휘두르기 한 번·패링 한 번, 1 = 가득).
    SkillCooldownX,
    SkillMomentum,
    SkillMomentumOwn,
    SkillChord,
    SkillGaugeHit,
    SkillGaugeParry,
    /// 적이 바닥에서 떠 보이게(0170 — 사장 "적들도 배경색이랑 비슷해서 눈에 잘 안 띔"): 적 모델에만 곱하는 밝기와,
    /// 달빛에 물든 색을 잿빛으로 되돌리는 몫(0 = 그대로 · 1 = 다).
    RenderEnemyLift,
    RenderEnemyAsh,
    /// 시야 밖 거르기(0258): 카메라에 안 보이는 지형 덩어리·적은 그리지 않는다(0 = 옛 길, A/B 재기).
    RenderCull,
    CamLPitch,
    /// 멈춘 월드의 그림을 다시 쓴다(0292): 월드가 돌지 않는 창 아래에서 3D 패스를 건너뛴다(0 = 옛 길 — 프레임마다 다시 그린다, A/B 재기).
    RenderStill,
    /// 쉬는 동안의 프레임(0294 — 사장 "모바일에서도 유휴중에는 성능이 낮아져도 상관없지"): 멈춘 월드를 다시 쓰고(0292) 손이 쉬는
    /// 메뉴의 fps 상한(0 = 옛 길 — 상한 없음).
    RenderIdleCap,
    /// 숨은 창(PC 최소화 · macOS 가림 · X11 숨김 — miniquad `window::hidden`)의 fps(0 = 옛 길). 사장 "PC는 최소화시에만".
    RenderHiddenCap,
    /// 락온 대상 바꾸기의 대기(0298 — 십자 ←·→): 바꾼 뒤 이만큼(초)은 다시 바꾸지 않는다 — 흔들린 손이 둘을 건너뛰지 않게.
    LockSwitchCd,
    /// 락온 대상 바꾸기가 벽 · 턱 너머의 적을 건너뛰나(0298 — 1 = 적의 시야와 같은 셈 `Nav::clear`, 0 = 거르지 않는다, A/B).
    LockSwitchSight,
    /// 자유 숄더뷰의 시선 따라가기(0298 — 옆으로 걸으면 고개가 그 쪽으로): 설정의 세기(`AUTO_TURN_K`)에 곱하는 배.
    CamFAutoX,
    /// 시선 따라가기의 죽은 구역(도): 카메라 앞과 걷는 쪽의 각이 이 아래면 돌지 않고, `CamFAutoFull`에서 다 돈다.
    CamFAutoDead,
    CamFAutoFull,
    /// 카메라 쪽으로 걸을 때(도): 이 각부터 줄여 `CamFAutoBackEnd`에서 0(180° 근처에서 좌우가 뒤집히는 떨림을 끊는다).
    CamFAutoBack,
    CamFAutoBackEnd,
    /// 걷는 빠르기 문(m/s): 이 아래면 돌지 않고 `CamFAutoFullV`에서 다 돈다(서서 돌기 · 밀린 몸 · 벽에 막힌 걸음).
    CamFAutoMinV,
    CamFAutoFullV,
    /// 시선 따라가기의 상한(도/초) — 손으로 돌리는 것(`FREE_STICK_YAW_DEG`)보다 느리게.
    CamFAutoMax,
    /// 손으로 시점을 만진 뒤 기다리는 시간(초)과 그 뒤 깨어나는 시간(초).
    CamFAutoWait,
    CamFAutoRamp,
    /// 깨어 있는 적이 이 거리(m) 안에 있으면 따라가지 않는다(적을 두고 돌면 따라가기가 적을 화면 밖으로 민다).
    CamFAutoCalm,
    /// 락온 넘겨다보기(0338 — 십자 ←·→를 쥐는 동안): 시선이 대상에서 그 쪽으로 도는 각(도)과 가장 빠른 돌기(도/초).
    CamLPeek,
    CamLPeekRate,
}

/// 랩이 읽는 칸(이름·걸음·범위·내보내기 이름)은 개발판에만 쓰인다(운영판에는 랩이 없다, 0070).
#[cfg_attr(not(feature = "dev"), allow(dead_code))]
pub struct Spec {
    pub p: P,
    /// 랩 화면 이름(개발 전용 화면이라 영어 ASCII — 기본 폰트가 ASCII뿐).
    pub name: &'static str,
    /// export 때 찍을 상수 이름.
    pub konst: &'static str,
    pub def: f32,
    pub min: f32,
    pub max: f32,
    pub step: f32,
}

macro_rules! spec {
    ($p:ident, $name:literal, $konst:literal, $def:expr, $min:expr, $max:expr, $step:expr) => {
        Spec {
            p: P::$p,
            name: $name,
            konst: $konst,
            def: $def,
            min: $min,
            max: $max,
            step: $step,
        }
    };
}

/// 순서 = 랩 화면 순서. 카메라 → 이동 → 공격 → 락온 → 적.
pub const SPECS: [Spec; 207] = [
    spec!(
        CamQPitch,
        "cam.quarter.pitch deg",
        "CAM_Q_PITCH_DEG",
        40.0,
        20.0,
        85.0,
        1.0
    ),
    spec!(
        CamQDist,
        "cam.quarter.dist",
        "CAM_Q_DIST",
        15.0,
        4.0,
        30.0,
        0.5
    ),
    spec!(
        CamQFov,
        "cam.quarter.fov deg",
        "CAM_Q_FOV_DEG",
        42.0,
        15.0,
        80.0,
        1.0
    ),
    spec!(
        CamQLag,
        "cam.quarter.follow 1/s",
        "CAM_Q_LAG",
        8.0,
        1.0,
        30.0,
        0.5
    ),
    spec!(
        CamQYaw,
        "cam.quarter.yaw deg",
        "CAM_Q_YAW_DEG",
        35.0,
        -60.0,
        60.0,
        1.0
    ),
    spec!(
        CamLFov,
        "cam.lock.fov deg",
        "CAM_L_FOV_DEG",
        52.0,
        30.0,
        90.0,
        1.0
    ),
    // 자유 숄더뷰 = 뒤에서 보는 3인칭(0188, 사장 "주인공이 너무 한쪽으로 치우쳐 … 그냥 3인칭으로, 화면 세로 1/3 부근·좌우 가운데, WoW처럼"):
    // 어깨 비킴 없이 바로 뒤·위. 주시점을 앞으로·위로 두어 주인공이 화면 아래쪽 1/3에 선다. 락온도 같은 리그(방위만 대상 쪽, 0188 둘째).
    spec!(
        CamFDist,
        "cam.free.dist",
        "CAM_F_DIST",
        5.5,
        2.0,
        12.0,
        0.25
    ),
    spec!(
        CamFHeight,
        "cam.free.height",
        "CAM_F_HEIGHT",
        2.6,
        0.5,
        6.0,
        0.1
    ),
    spec!(
        CamFLookAhead,
        "cam.free.look ahead m",
        "CAM_F_LOOK_AHEAD",
        3.0,
        0.0,
        10.0,
        0.25
    ),
    spec!(
        CamFLookHeight,
        "cam.free.look height m",
        "CAM_F_LOOK_HEIGHT",
        1.6,
        0.0,
        4.0,
        0.1
    ),
    spec!(
        CamLYawLag,
        "cam.lock.yaw 1/s",
        "CAM_L_YAW_LAG",
        6.0,
        1.0,
        30.0,
        0.5
    ),
    spec!(CamBlend, "cam.blend s", "CAM_BLEND", 0.4, 0.05, 1.0, 0.05),
    spec!(
        CamCollideRadius,
        "cam.collide r",
        "CAM_COLLIDE_RADIUS",
        0.3,
        0.0,
        1.0,
        0.05
    ),
    spec!(MoveSpeed, "move.speed", "MOVE_SPEED", 6.0, 1.0, 14.0, 0.25),
    spec!(MoveAccel, "move.accel", "MOVE_ACCEL", 40.0, 5.0, 120.0, 5.0),
    spec!(
        TurnSpeed,
        "move.turn deg/s",
        "TURN_SPEED_DEG",
        720.0,
        90.0,
        1800.0,
        30.0
    ),
    spec!(DodgeDist, "dodge.dist", "DODGE_DIST", 3.0, 1.0, 8.0, 0.25),
    // 0256(사장 2026-11-19 "회피는 너무 속도가 빨라"): 0.25 → 0.32초 — 거리 3 m 그대로라 초속 12 → 9.4 m. 무적도 회피 내내라 같이 는다.
    spec!(
        DodgeTime,
        "dodge.time s",
        "DODGE_TIME",
        0.32,
        0.1,
        0.6,
        0.01
    ),
    spec!(
        AttackStartup,
        "attack.startup s",
        "ATTACK_STARTUP",
        0.08,
        0.0,
        0.4,
        0.01
    ),
    spec!(
        AttackActive,
        "attack.active s",
        "ATTACK_ACTIVE",
        0.10,
        0.02,
        0.4,
        0.01
    ),
    spec!(
        AttackRecovery,
        "attack.recovery s",
        "ATTACK_RECOVERY",
        0.25,
        0.0,
        0.8,
        0.01
    ),
    spec!(
        AttackRange,
        "attack.range",
        "ATTACK_RANGE",
        1.8,
        0.5,
        5.0,
        0.1
    ),
    spec!(
        AttackArc,
        "attack.arc deg",
        "ATTACK_ARC_DEG",
        120.0,
        30.0,
        360.0,
        10.0
    ),
    spec!(Hitstop, "feel.hitstop s", "HITSTOP", 0.06, 0.0, 0.3, 0.01),
    spec!(
        Knockback,
        "feel.knockback",
        "KNOCKBACK",
        5.0,
        0.0,
        20.0,
        0.5
    ),
    spec!(LockRange, "lock.range", "LOCK_RANGE", 18.0, 4.0, 40.0, 1.0),
    spec!(
        LockLose,
        "lock.lose dist",
        "LOCK_LOSE",
        26.0,
        4.0,
        60.0,
        1.0
    ),
    spec!(Shade, "render.face shade", "SHADE", 0.45, 0.0, 1.0, 0.05),
    spec!(
        CamLYawMax,
        "cam.lock.yaw max deg/s",
        "CAM_L_YAW_MAX_DEG",
        90.0,
        20.0,
        360.0,
        5.0
    ),
    spec!(
        CamLNear,
        "cam.lock.near slow m",
        "CAM_L_NEAR",
        3.0,
        0.0,
        8.0,
        0.25
    ),
    spec!(
        CamLCatch,
        "cam.lock.catch deg/s",
        "CAM_L_CATCH_DEG",
        200.0,
        0.0,
        360.0,
        10.0
    ),
    spec!(
        CamLCatchAt,
        "cam.lock.catch at deg",
        "CAM_L_CATCH_AT_DEG",
        45.0,
        10.0,
        120.0,
        5.0
    ),
    spec!(
        CamPullOut,
        "cam.pull out 1/s",
        "CAM_PULL_OUT",
        4.0,
        0.5,
        20.0,
        0.5
    ),
    spec!(
        CamQLead,
        "cam.quarter.lead s",
        "CAM_Q_LEAD",
        0.22,
        0.0,
        0.6,
        0.02
    ),
    spec!(
        CamBlendTurn,
        "cam.blend turn x",
        "CAM_BLEND_TURN",
        2.0,
        0.0,
        3.0,
        0.1
    ),
    spec!(
        CamBlendExit,
        "cam.blend exit x",
        "CAM_BLEND_EXIT",
        0.7,
        0.1,
        1.5,
        0.05
    ),
    spec!(
        MoveHoldMax,
        "move.hold after unlock s",
        "MOVE_HOLD_MAX",
        0.6,
        0.0,
        2.0,
        0.05
    ),
    spec!(
        CamQYawMode,
        "cam.quarter.yaw mode 0fix 1fol 2snap",
        "CAM_Q_YAW_MODE",
        2.0,
        0.0,
        2.0,
        1.0
    ),
    // 쟁반 돌리기(P6, 0012): 주인공이 땅을 90° 비튼다 — 화면이 돌고, 둘레의 적은 관성으로 반대쪽·바깥으로 쏟아져 휘청인다.
    spec!(TurnTime, "turn.camera s", "TURN_TIME", 0.8, 0.1, 1.0, 0.05),
    spec!(
        TurnOver,
        "turn.overshoot deg",
        "TURN_OVER",
        12.0,
        0.0,
        30.0,
        1.0
    ),
    spec!(
        TurnSettle,
        "turn.settle s",
        "TURN_SETTLE",
        0.15,
        0.05,
        0.6,
        0.05
    ),
    // 되돌아와 90°에 닿는 순간의 "탁"(카메라 흔들림 trauma). 0 = 없음.
    spec!(
        TurnSnap,
        "turn.snap kick",
        "TURN_SNAP",
        0.35,
        0.0,
        1.0,
        0.05
    ),
    spec!(
        TurnPlant,
        "turn.plant s",
        "TURN_PLANT",
        0.25,
        0.0,
        0.8,
        0.05
    ),
    spec!(
        TurnCooldown,
        "turn.cooldown s",
        "TURN_COOLDOWN",
        4.0,
        0.0,
        10.0,
        0.25
    ),
    spec!(
        SpillRange,
        "spill.range m",
        "SPILL_RANGE",
        8.0,
        2.0,
        20.0,
        0.5
    ),
    spec!(
        SpillPerM,
        "spill.slide per m",
        "SPILL_PER_M",
        0.05,
        0.0,
        1.5,
        0.05
    ),
    spec!(
        SpillMax,
        "spill.slide max m",
        "SPILL_MAX",
        0.25,
        0.0,
        8.0,
        0.25
    ),
    spec!(
        SpillOut,
        "spill.outward share",
        "SPILL_OUT",
        0.35,
        0.0,
        1.0,
        0.05
    ),
    spec!(
        SpillStagger,
        "spill.stagger s",
        "SPILL_STAGGER",
        0.3,
        0.0,
        3.0,
        0.1
    ),
    spec!(
        SpillBossMass,
        "spill.boss mass",
        "SPILL_BOSS_MASS",
        6.0,
        1.0,
        20.0,
        0.5
    ),
    spec!(
        SpillBossStagger,
        "spill.boss stagger s",
        "SPILL_BOSS_STAGGER",
        0.1,
        0.0,
        2.0,
        0.05
    ),
    spec!(
        SlamDamage,
        "spill.slam dmg",
        "SLAM_DAMAGE",
        0.0,
        0.0,
        50.0,
        10.0
    ),
    spec!(
        SlamStagger,
        "spill.slam stagger +s",
        "SLAM_STAGGER",
        0.0,
        0.0,
        3.0,
        0.1
    ),
    // 지평선 아지랑이(0012): 화면 위쪽 이 몫만큼 먼 곳이 하늘빛으로 옅어진다. 카메라는 기울지 않고 수직축으로만 돌아서
    // 이 띠는 진짜 지평선처럼 늘 수평이고 회전 중에도 제자리 — 땅에 고정된 지평선이 멀미를 줄인다(Hemmerich 2020). 0 = 끔.
    spec!(Haze, "render.horizon haze", "HAZE", 0.3, 0.0, 0.6, 0.05),
    // 조준(0014): 공격 순간 이 거리(적 몸 가장자리까지, m) 안의 가장 가까운 적을 본다. 조준 스틱을 쥐면 그 쪽 부채꼴(전체 각) 안에서만.
    spec!(
        AimRange,
        "aim.auto range m",
        "AIM_RANGE",
        3.0,
        0.0,
        8.0,
        0.25
    ),
    spec!(
        AimCone,
        "aim.auto cone deg",
        "AIM_CONE",
        90.0,
        10.0,
        360.0,
        5.0
    ),
    // 손맛·생존(0018): 공격은 입력한 쪽으로 이만큼(m) 내딛으며(선딜+활성 동안), 맞으면 경직(초) — 경직 중 또 맞으면 반씩 줄고,
    // 맞은 뒤 무적(초)·밀림(m). 스태미나: 최대·초당 회복·마지막 사용 뒤 회복이 시작되기까지(초)·회피/공격 값.
    spec!(
        AttackLunge,
        "attack.lunge m",
        "ATTACK_LUNGE",
        0.5,
        0.0,
        2.0,
        0.05
    ),
    // 0299 1(사장 2026-12-02 판정 144-6 "맞음경직 좀 줄여주고"): 0.35 → 0.30 — 보통 한 대에 손을 잃는 시간(맞음 히트스톱 포함)
    // 0.50 → 0.45초. 히트스톱 배 · 막기 깨짐 · 망토의 휘청임은 그대로(144-7 · 144-8은 아직 답이 없다).
    spec!(HitStun, "hurt.stun s", "HIT_STUN", 0.30, 0.0, 1.0, 0.05),
    spec!(
        HitIframes,
        "hurt.iframes s",
        "HIT_IFRAMES",
        0.15,
        0.0,
        1.0,
        0.05
    ),
    spec!(HitKnock, "hurt.knock m", "HIT_KNOCK", 0.6, 0.0, 3.0, 0.1),
    spec!(
        StaminaMax,
        "stamina.max",
        "STAMINA_MAX",
        100.0,
        10.0,
        300.0,
        5.0
    ),
    // 0117(사장 "기력 충전이 너무 빨라 행동에 제약이 없다"): 45 → 28/s, 차기 시작 0.6 → 0.8초. 빈 막대가 다 차는 데 약 2.8 → 4.4초.
    spec!(
        StaminaRegen,
        "stamina.regen /s",
        "STAMINA_REGEN",
        28.0,
        5.0,
        200.0,
        5.0
    ),
    spec!(
        StaminaDelay,
        "stamina.regen delay s",
        "STAMINA_DELAY",
        0.8,
        0.0,
        3.0,
        0.1
    ),
    // 0289 5(사장 "점프, 구르기에 사용되는 기력 조금 줄이자.. 다른 소울라이크는 어떤지 보자"): 30 → 24 — 막대의 24%(DS3 구르기 16/95 ≈ 17%,
    // 엘든 링 12/80 = 15%, Salt and Sanctuary 35~40 — 위키만, 결정 0289). 가득 찬 막대에서 넷 → 다섯.
    spec!(
        StaminaDodge,
        "stamina.dodge cost",
        "STAMINA_DODGE",
        24.0,
        0.0,
        100.0,
        1.0
    ),
    spec!(
        StaminaAttack,
        "stamina.attack cost",
        "STAMINA_ATTACK",
        12.0,
        0.0,
        100.0,
        1.0
    ),
    // 패링(0025, KB concepts/timing-parry.md): 누른 뒤 `parry.window s` 안에 앞쪽에서 닿는 근접 공격을 튕긴다. 창은 짧게
    // (KB: 0.1~0.2초, Sekiro ≈ 0.2초는 커뮤니티 측정). 헛치면 `parry.time s`까지 못 움직인다 — 연타가 공짜가 되지 않게.
    spec!(
        ParryWindow,
        "parry.window s",
        "PARRY_WINDOW",
        0.18,
        0.05,
        0.5,
        0.01
    ),
    spec!(ParryTime, "parry.time s", "PARRY_TIME", 0.5, 0.1, 1.5, 0.05),
    spec!(
        ParryStamina,
        "parry.stamina cost",
        "PARRY_STAMINA",
        // 15 → 5(0097, 사장 2026-11-07 "이미 타이밍 손해 및 뎀지 손해가 있는데 기력까지 소모하는건 너무 가혹해").
        5.0,
        0.0,
        100.0,
        1.0
    ),
    // 튕긴 적은 휘청(예고 끊김)하고 그동안 다음 한 대가 치명타(+`parry.crit`).
    spec!(
        ParryStagger,
        "parry.stagger s",
        "PARRY_STAGGER",
        1.2,
        0.0,
        3.0,
        0.05
    ),
    spec!(
        ParryBossStagger,
        "parry.boss stagger s",
        "PARRY_BOSS_STAGGER",
        0.8,
        0.0,
        3.0,
        0.05
    ),
    // 곧게 오는 돌진은 몸에 닿기 이만큼(m) 앞에서부터 받는다(nail PARRY_REACH 0258 — 닿는 순간만 받으면 늦다).
    spec!(
        ParryReach,
        "parry.reach m",
        "PARRY_REACH",
        1.0,
        0.0,
        3.0,
        0.1
    ),
    spec!(
        ParryCrit,
        "parry.crit bonus",
        "PARRY_CRIT",
        20.0,
        0.0,
        100.0,
        10.0
    ),
    // 점프(0027): 높이·체공 시간에서 처음 속도·중력을 만든다(포물선). 뛰기 전 속도를 잇고 공중에선 조금만 조종.
    // `jump.clear m`보다 높이 떠 있으면 바닥을 훑는 뿌리 파동을 넘는다(엘든 링: 점프로 낮은 공격 피하기).
    spec!(
        JumpHeight,
        "jump.height m",
        "JUMP_HEIGHT",
        0.9,
        0.2,
        3.0,
        0.05
    ),
    spec!(JumpTime, "jump.air s", "JUMP_TIME", 0.55, 0.2, 1.5, 0.05),
    // 0289 5: 12 → 10 — 막대의 10%(구르기와 같은 몫만큼 덜). 가득 찬 막대에서 아홉 → 열.
    spec!(
        JumpStamina,
        "jump.stamina cost",
        "JUMP_STAMINA",
        10.0,
        0.0,
        100.0,
        1.0
    ),
    spec!(
        JumpAirControl,
        "jump.air control x",
        "JUMP_AIR_CONTROL",
        0.3,
        0.0,
        1.0,
        0.05
    ),
    spec!(
        JumpClear,
        "jump.clear m",
        "JUMP_CLEAR",
        0.35,
        0.0,
        2.0,
        0.05
    ),
    spec!(JumpLand, "jump.land s", "JUMP_LAND", 0.1, 0.0, 1.0, 0.02),
    // 내려찍기: 공중에서 공격 → 내려앉는 순간 둘레를 친다(묵직하게 — 피해 20, 넉백, 히트스톱).
    spec!(
        PlungeDamage,
        "plunge.damage",
        "PLUNGE_DAMAGE",
        20.0,
        10.0,
        100.0,
        10.0
    ),
    spec!(
        PlungeRange,
        "plunge.range m",
        "PLUNGE_RANGE",
        1.6,
        0.5,
        4.0,
        0.1
    ),
    spec!(
        PlungeLand,
        "plunge.land s",
        "PLUNGE_LAND",
        0.35,
        0.0,
        1.5,
        0.05
    ),
    // 강공격(0030): 평타 뒤 쥐고 있으면 모으기, 떼면 강타. 다 모으는 시간.
    spec!(
        HeavyCharge,
        "heavy.charge s",
        "HEAVY_CHARGE",
        0.5,
        0.1,
        2.0,
        0.05
    ),
    spec!(
        HeavyStartup,
        "heavy.startup s",
        "HEAVY_STARTUP",
        0.06,
        0.0,
        0.4,
        0.02
    ),
    spec!(
        HeavyActive,
        "heavy.active s",
        "HEAVY_ACTIVE",
        0.12,
        0.02,
        0.4,
        0.02
    ),
    spec!(
        HeavyRecovery,
        "heavy.recovery s",
        "HEAVY_RECOVERY",
        0.4,
        0.0,
        1.2,
        0.05
    ),
    // 덜 모으고 떼도 이만큼, 다 모으면 + `heavy.full bonus`.
    spec!(
        HeavyFullBonus,
        "heavy.full bonus",
        "HEAVY_FULL_BONUS",
        10.0,
        0.0,
        50.0,
        10.0
    ),
    spec!(HeavyRange, "heavy.range", "HEAVY_RANGE", 2.2, 0.5, 5.0, 0.1),
    spec!(
        HeavyArc,
        "heavy.arc deg",
        "HEAVY_ARC",
        160.0,
        30.0,
        360.0,
        10.0
    ),
    spec!(
        HeavyLunge,
        "heavy.lunge m",
        "HEAVY_LUNGE",
        0.6,
        0.0,
        3.0,
        0.1
    ),
    // 넉백 배율(평타 `knockback` 기준).
    spec!(
        HeavyKnock,
        "heavy.knock x",
        "HEAVY_KNOCK",
        2.0,
        0.0,
        5.0,
        0.25
    ),
    // 다 모은 강타의 휘청. 덜 모으면 반.
    spec!(
        HeavyStagger,
        "heavy.stagger s",
        "HEAVY_STAGGER",
        0.8,
        0.0,
        3.0,
        0.1
    ),
    // 보스는 다 모은 강타에만.
    spec!(
        HeavyBossStagger,
        "heavy.boss stagger s",
        "HEAVY_BOSS_STAGGER",
        0.25,
        0.0,
        2.0,
        0.05
    ),
    // 떼는 순간 든다(평타 값은 이미 냈다).
    spec!(
        HeavyStamina,
        "heavy.stamina",
        "HEAVY_STAMINA",
        15.0,
        0.0,
        60.0,
        1.0
    ),
    // 한 번 누른 채 이만큼 쥐어야 모으기로(0030). 사람 톡 누름 0.08~0.15초(KB)보다 넉넉히 — 연타가 새지 않게.
    spec!(
        HeavyHoldStart,
        "heavy.hold start s",
        "HEAVY_HOLD_START",
        0.25,
        0.1,
        0.6,
        0.01
    ),
    // 등잔(0031): 한 모금에 체력, 들기(이 전에 회피·피격이면 끊기고 등잔 그대로), 전체 길이, 끝난 뒤 누름을 버리는 시간, 마시며 걷는 빠르기 배율.
    spec!(
        FlaskHeal,
        "flask.heal",
        "FLASK_HEAL",
        20.0,
        10.0,
        50.0,
        10.0
    ),
    spec!(
        FlaskRaise,
        "flask.raise s",
        "FLASK_RAISE",
        0.45,
        0.05,
        1.0,
        0.05
    ),
    spec!(FlaskTime, "flask.time s", "FLASK_TIME", 1.0, 0.2, 2.0, 0.05),
    spec!(FlaskLock, "flask.lock s", "FLASK_LOCK", 0.3, 0.0, 1.0, 0.05),
    spec!(
        FlaskWalk,
        "flask.walk x",
        "FLASK_WALK",
        0.35,
        0.0,
        1.0,
        0.05
    ),
    // 모델 다듬기 실험(0033): 빛을 단계로 끊기(달빛 2단·화로 3단 — 지형은 다시 굽는다), 배우 가장자리 빛(카메라에서 비스듬한 면),
    // 배우 외곽선 두께(내부 해상도 px, 부위 상자를 키운 뒷면 — 0 = 끔).
    spec!(
        RenderToon,
        "render.toon 0off 1on",
        "RENDER_TOON",
        1.0,
        0.0,
        1.0,
        1.0
    ),
    spec!(RenderRim, "render.rim", "RENDER_RIM", 0.35, 0.0, 1.5, 0.05),
    spec!(
        RenderOutline,
        "render.outline px",
        "RENDER_OUTLINE",
        1.0,
        0.0,
        3.0,
        0.25
    ),
    // 2차 동작 층(0039, `secondary.rs`): 꼬리·머리가 늦게 따라오고, 몸은 가속하는 쪽으로 기울고, 점프·착지에 늘어나고 찌그러진다.
    // 이득 0 = 끔. 꼬리는 출렁이게(감쇠비 낮게).
    spec!(
        AnimTailGain,
        "anim.tail gain",
        "ANIM_TAIL_GAIN",
        1.0,
        0.0,
        3.0,
        0.1
    ),
    spec!(
        AnimTailHz,
        "anim.tail hz",
        "ANIM_TAIL_HZ",
        2.4,
        0.5,
        8.0,
        0.1
    ),
    spec!(
        AnimTailDamp,
        "anim.tail damp",
        "ANIM_TAIL_DAMP",
        0.3,
        0.05,
        1.5,
        0.05
    ),
    spec!(
        AnimHeadGain,
        "anim.head gain",
        "ANIM_HEAD_GAIN",
        1.0,
        0.0,
        3.0,
        0.1
    ),
    spec!(
        AnimLeanGain,
        "anim.lean gain",
        "ANIM_LEAN_GAIN",
        1.0,
        0.0,
        3.0,
        0.1
    ),
    spec!(AnimSquash, "anim.squash", "ANIM_SQUASH", 1.0, 0.0, 3.0, 0.1),
    // 락온 중 방랑자가 과녁을 가리면 이만큼 옅게(0040, 1 = 끔). 카메라를 비켜 둬도 가까운 큰 대상은 다 못 비켜난다.
    spec!(
        RenderLockFade,
        "render.lock fade",
        "RENDER_LOCK_FADE",
        0.45,
        0.1,
        1.0,
        0.05
    ),
    // 캐릭터 실시간 그림자(0045): 1 = 달 쪽 가림판으로 바닥에 그림자, 0 = 끔(원판만 — 핸드헬드에서 무거우면).
    spec!(
        RenderActorShadow,
        "render.actor shadow",
        "RENDER_ACTOR_SHADOW",
        1.0,
        0.0,
        1.0,
        1.0
    ),
    // 강공격을 모으는 동안 걷는 빠르기(0047): 걷기의 배율 — 0이면 예전처럼 제자리(0030).
    spec!(
        HeavyChargeWalk,
        "heavy.charge walk x",
        "HEAVY_CHARGE_WALK",
        0.4,
        0.0,
        1.0,
        0.05
    ),
    // 마법(0048, RB): 피해·탄 빠르기·닿는 거리, 근접 한 대가 채우는 칸, 쏘기까지·끝까지의 시간, 쏘는 동안 걷기 배율.
    spec!(
        CastSpeed,
        "cast.speed m/s",
        "CAST_SPEED",
        16.0,
        4.0,
        40.0,
        1.0
    ),
    spec!(
        CastRange,
        "cast.range m",
        "CAST_RANGE",
        12.0,
        3.0,
        30.0,
        0.5
    ),
    // 마법 한 칸이 다시 차는 초(0111 — 수류탄과 같은 꼴, 사장 2026-11-08. 예전 `cast.per hit` 근접 명중 충전 0048을 갈음).
    spec!(
        CastCooldown,
        "cast.cooldown s",
        "CAST_COOLDOWN",
        3.0,
        0.5,
        10.0,
        0.25
    ),
    spec!(
        CastStartup,
        "cast.startup s",
        "CAST_STARTUP",
        0.12,
        0.0,
        0.6,
        0.02
    ),
    spec!(CastTime, "cast.time s", "CAST_TIME", 0.4, 0.1, 1.5, 0.05),
    spec!(CastWalk, "cast.walk x", "CAST_WALK", 0.5, 0.0, 1.0, 0.05),
    // 콤보(0051): 콤보가 끝난 뒤 이 초 안에 누르면 다음 타부터, 후딜의 이만큼(비율)이 지나야 다음 타로 잇는다, 누름을 미리 받아 두는 초.
    spec!(
        ComboKeep,
        "combo.keep s",
        "COMBO_KEEP",
        0.45,
        0.0,
        1.5,
        0.05
    ),
    spec!(ComboLink, "combo.link x", "COMBO_LINK", 0.3, 0.0, 1.0, 0.05),
    spec!(
        AttackBuffer,
        "attack.buffer s",
        "ATTACK_BUFFER",
        0.3,
        0.0,
        1.0,
        0.05
    ),
    // 자세 막대(0051): 잡몹 크기 = 바탕 + 체력(옛 눈금 — `HP_UNIT`으로 나눈 칸 수, 0158 N0: 자세는 눈금을 옮기지 않았다) × 배, 보스는 따로. 깨지면 휘청(잡몹·보스), 깬 뒤 안 차는 초, 줄기 시작까지·줄어드는 빠르기.
    spec!(PoiseBase, "poise.base", "POISE_BASE", 3.0, 0.5, 20.0, 0.5),
    spec!(
        PoisePerHp,
        "poise.per 10hp",
        "POISE_PER_HP",
        0.6,
        0.0,
        3.0,
        0.1
    ),
    spec!(PoiseBoss, "poise.boss", "POISE_BOSS", 20.0, 2.0, 80.0, 1.0),
    spec!(
        PoiseBreak,
        "poise.break s",
        "POISE_BREAK",
        1.5,
        0.2,
        4.0,
        0.1
    ),
    spec!(
        PoiseBreakBoss,
        "poise.break boss s",
        "POISE_BREAK_BOSS",
        1.0,
        0.2,
        4.0,
        0.1
    ),
    spec!(PoiseLock, "poise.lock s", "POISE_LOCK", 3.0, 0.0, 10.0, 0.5),
    spec!(
        PoiseDelay,
        "poise.delay s",
        "POISE_DELAY",
        2.0,
        0.0,
        10.0,
        0.25
    ),
    spec!(
        PoiseDecay,
        "poise.decay /s",
        "POISE_DECAY",
        1.0,
        0.0,
        10.0,
        0.25
    ),
    // 수류탄 던지기(0051, 쇠뇌의 X): 손을 떠나는 순간, 끝.
    spec!(
        ThrowStartup,
        "throw.startup s",
        "THROW_STARTUP",
        0.2,
        0.0,
        0.8,
        0.02
    ),
    spec!(ThrowTime, "throw.time s", "THROW_TIME", 0.5, 0.1, 1.5, 0.05),
    // 자세가 깨진 동안 받는 피해 배율(0055 — 폭딜 창, 올림).
    spec!(
        PoiseBreakDamage,
        "poise.break damage x",
        "POISE_BREAK_DAMAGE",
        1.5,
        1.0,
        4.0,
        0.25
    ),
    // 원거리 강공격(0056): RB를 한 번 누른 채 이만큼 쥐면(쏜 뒤) 모으기로, 다 모이는 시간.
    spec!(
        CastHoldStart,
        "cast.hold start s",
        "CAST_HOLD_START",
        0.25,
        0.05,
        1.0,
        0.05
    ),
    spec!(
        CastCharge,
        "cast.charge s",
        "CAST_CHARGE",
        0.7,
        0.1,
        2.0,
        0.05
    ),
    // 캔슬(0057): 회피는 이 비율이 지나면(무적이 그만큼 일찍 끝난다) 다음 행동으로, 착지 빈틈도 이 비율 뒤에.
    spec!(
        DodgeCancel,
        "dodge.cancel x",
        "DODGE_CANCEL",
        0.7,
        0.0,
        1.0,
        0.05
    ),
    spec!(
        LandCancel,
        "land.cancel x",
        "LAND_CANCEL",
        0.5,
        0.0,
        1.0,
        0.05
    ),
    // 화면 공간 선 둘(0061 t3ssel8r 풍): 법선 패스에서 — 깊이가 끊기는 앞쪽 픽셀은 어둡게(물체 가장자리), 법선이 꺾이는 볼록 모서리는 밝게.
    // 깊이 문턱은 거리에 대한 비(0.06 = 그 거리의 6% 넘게 뒤가 멀면 가장자리), 꺾임 문턱은 이웃 법선(화면 xy) 차의 길이.
    spec!(
        RenderEdge,
        "render.edge 0off 1on",
        "RENDER_EDGE",
        1.0,
        0.0,
        1.0,
        1.0
    ),
    spec!(
        RenderEdgeDark,
        "render.edge dark",
        "RENDER_EDGE_DARK",
        0.75,
        0.0,
        1.0,
        0.05
    ),
    spec!(
        RenderEdgeLight,
        "render.edge light",
        "RENDER_EDGE_LIGHT",
        0.45,
        0.0,
        1.0,
        0.05
    ),
    spec!(
        RenderEdgeDepth,
        "render.edge depth",
        "RENDER_EDGE_DEPTH",
        0.06,
        0.01,
        0.3,
        0.01
    ),
    spec!(
        RenderEdgeCrease,
        "render.edge crease",
        "RENDER_EDGE_CREASE",
        0.6,
        0.05,
        1.5,
        0.05
    ),
    // 주위 환경(0063): 핸드헬드 fps(P5)를 보며 하나씩 끄고 켜 본다 — 안개 판·떠다니는 것·하늘과 원경·식생(식생은 끄면 지형을 다시 굽는다).
    spec!(
        RenderFog,
        "render.fog 0off 1on",
        "RENDER_FOG",
        1.0,
        0.0,
        1.0,
        1.0
    ),
    spec!(
        RenderMotes,
        "render.motes 0off 1on",
        "RENDER_MOTES",
        1.0,
        0.0,
        1.0,
        1.0
    ),
    spec!(
        RenderSky,
        "render.sky 0off 1on",
        "RENDER_SKY",
        1.0,
        0.0,
        1.0,
        1.0
    ),
    spec!(
        RenderFlora,
        "render.flora 0off 1on",
        "RENDER_FLORA",
        1.0,
        0.0,
        1.0,
        1.0
    ),
    // 상주 지형(0186): 움직이지 않는 지형을 GPU 버퍼에 한 번 올려 둔다(0 = 옛 길 — 프레임마다 배치로 다시 올린다, A/B 재기).
    spec!(
        RenderResident,
        "render.resident 0off 1on",
        "RENDER_RESIDENT",
        1.0,
        0.0,
        1.0,
        1.0
    ),
    // 계단 현상 비교(0190, 사장 "픽셀이 너무 안 예뻐, 계단 현상이 너무 과해"): 내부 해상도의 줄 수(화면 높이 / 정수 배율이 이 값에 가장 가깝게)와
    // 2배로 그려 줄이기(도트 크기는 그대로, 경계만 부드럽게). 기본값은 지금 그대로 — 판정 뒤에 바꾼다.
    spec!(
        RenderRows,
        "render.rows",
        "RENDER_ROWS",
        540.0,
        270.0,
        720.0,
        90.0
    ),
    spec!(
        RenderSsaa,
        "render.ssaa 0off 1on",
        "RENDER_SSAA",
        1.0,
        0.0,
        1.0,
        1.0
    ),
    spec!(
        RenderMenuFine,
        "render.menu fine 0off 1on",
        "RENDER_MENU_FINE",
        1.0,
        0.0,
        1.0,
        1.0
    ),
    // 땅 돌리기 휘청(0084, 사장 2026-11-07 "회전 시작시에 작은 휘청임, 마지막에 작은 휘청임"): 화면이 돌기 시작할 때 도는 쪽으로,
    // 멈출 때 반대쪽으로 카메라가 살짝 기울었다 흔들리며 선다(굴림 각, 도). 0 = 없음.
    spec!(
        TurnWobbleIn,
        "turn.wobble in deg",
        "TURN_WOBBLE_IN",
        1.5,
        0.0,
        6.0,
        0.25
    ),
    spec!(
        TurnWobbleOut,
        "turn.wobble out deg",
        "TURN_WOBBLE_OUT",
        1.5,
        0.0,
        6.0,
        0.25
    ),
    // 땅 돌리기 시작의 휘청은 CC도(0085, 사장 "화면돌리기의 휘청은 cc 포함"): 돌기 시작하는 순간 `spill.range m` 안의 적이
    // 이만큼(초) 휘청인다(예고가 끊긴다). 보스는 `spill.boss mass`로 나눈다. 끝의 휘청은 그대로 쏟기(`spill.stagger s`). 0 = 없음.
    spec!(
        TurnStartStagger,
        "turn.start stagger s",
        "TURN_START_STAGGER",
        0.25,
        0.0,
        1.0,
        0.05
    ),
    // 패링 성공의 기력(0088, 사장 2026-11-07 "패링 성공시 어느정도 기력 회복이 되어야 반격 바로 할수 있을듯"): 튕긴 틱마다 이만큼 찬다
    // (기본 25 = 패링 값 15 + 평타 값 12 남짓 — 0까지 쓰고 튕겨도 반격·회피 하나가 남는다). Wuchang·Lies of P처럼 맞받기가 기력을 돌려준다.
    spec!(
        ParryStaminaGain,
        "parry.stamina gain",
        "PARRY_STAMINA_GAIN",
        25.0,
        0.0,
        100.0,
        5.0
    ),
    // 화면 다듬기(0140, 사장 2026-11-10 "제안 순서대로 해줘 … 그림자가 명확해야"): 켬 = 새 그림, 끔 = 예전 그림(나란히 견주려고 남긴다).
    // 조용한 바닥: 줄눈·석판마다의 밝기 차를 줄이고 큰 얼룩으로 — 화면의 대비가 바닥 격자가 아니라 배우와 빛에 가게(다시 굽는다).
    spec!(
        RenderFloorCalm,
        "render.floor calm 0off 1on",
        "RENDER_FLOOR_CALM",
        1.0,
        0.0,
        1.0,
        1.0
    ),
    // 빛 대비: 달빛(주광)을 세게·바탕빛을 낮고 차갑게 → 그림자가 또렷, 그림자 칸은 반으로 촘촘히, 소품 밑 그늘,
    // 화로 빛 웅덩이를 넓게, 그늘에 선 배우는 달빛을 덜 받는다(다시 굽는다).
    spec!(
        RenderKeyLight,
        "render.key light 0old 1new",
        "RENDER_KEY_LIGHT",
        1.0,
        0.0,
        1.0,
        1.0
    ),
    // 마무리 패스(화면에 올릴 때): 톤 곡선(어두운 중간을 올림)·빛나는 따뜻한 화소의 번짐·가장자리 어둡게. 0 = 없음.
    spec!(
        RenderGrade,
        "render.grade",
        "RENDER_GRADE",
        1.0,
        0.0,
        1.5,
        0.1
    ),
    spec!(
        RenderBloom,
        "render.bloom",
        "RENDER_BLOOM",
        1.0,
        0.0,
        2.0,
        0.1
    ),
    spec!(
        RenderVignette,
        "render.vignette",
        "RENDER_VIGNETTE",
        0.3,
        0.0,
        0.8,
        0.05
    ),
    // 빛나는 것의 빛(0320 — Path of Exile의 화면 공간 빛에서): 불꽃 · 불티 · 핵 · 눈빛이 둘레의 바닥과 몸을 비춘다. 값은 화면에 무엇이
    // 떠 있든 같다(낮은 해상도 타깃 셋). 0 = 그 패스를 건너뛴다(옛 그림과 견주기 · 무거우면).
    spec!(
        RenderGlowLight,
        "render.glow_light",
        "RENDER_GLOW_LIGHT",
        1.0,
        0.0,
        2.0,
        0.1
    ),
    // 불빛 그림자(0321 — Path of Exile의 화면 공간 점광 그림자에서): 화면의 화소에서 화로 쪽으로 깊이를 걸어 막힌 곳을 어둡게 한다.
    // 값은 화로 둘레의 화소 수에만 비례한다(배우 수 · 빛 수와 무관 — 가까운 둘까지). 0 = 그 셈을 건너뛴다.
    spec!(
        RenderFireShadow,
        "render.fire_shadow",
        "RENDER_FIRE_SHADOW",
        0.7,
        0.0,
        1.0,
        0.1
    ),
    // 맞닿은 곳의 그늘(0329 — Path of Exile의 가장 가까운 캐스케이드 = 주변광 가림): 화소 둘레 반 미터 안에서 제 면 위로 솟은 것만큼
    // 어둡게(발치 · 벽 밑 · 틈). 값은 화소 수에만 비례한다(화소마다 깊이 여덟 번). 0 = 그 셈을 건너뛴다.
    spec!(RenderAo, "render.ao", "RENDER_AO", 1.0, 0.0, 2.0, 0.25),
    // 싸움의 빛(0329): 날아가는 빛 덩이(마법탄 · 저주탄)와 놓인 마당(눈발 · 불티) 가운데 가까운 둘을 화면의 깊이로 비추고 가린다.
    // 빛나는 화소의 빛(0320)은 따뜻한 빛만 보고 가림이 없다 — 이것은 빛깔을 가리지 않고 몸 뒤에 그림자가 진다. 0 = 건너뛴다.
    spec!(
        RenderFightLight,
        "render.fight_light",
        "RENDER_FIGHT_LIGHT",
        1.0,
        0.0,
        2.0,
        0.25
    ),
    // 상자 빛(0331 — PoE의 box light): 가림판의 칸이 땅 위에서 정사각형이 되게 달빛을 따라 땅으로 민 자리로 찍는다. 0 = 옛 정사영.
    spec!(
        RenderShadowBox,
        "render.shadow_box",
        "RENDER_SHADOW_BOX",
        1.0,
        0.0,
        1.0,
        1.0
    ),
    // 먼 그림자의 번짐(0331): 드리운 것이 받는 면에서 높이 떨어질수록 반 해상도 가림판을 읽는다 — 발치는 또렷하고 머리는 번진다.
    spec!(
        RenderShadowSoft,
        "render.shadow_soft",
        "RENDER_SHADOW_SOFT",
        1.0,
        0.0,
        1.0,
        0.25
    ),
    // 화면을 민다(0332 — PoE의 "화면 한 장을 떠 두고 민다"): 마무리 패스가 읽는 자리를 민다. 빠르게 퍼지는 바닥 고리(내려 꽂히는 빛 · 스킬 · 큰 기술의
    // 터짐)가 지나는 띠에서 화면이 굴절한다. 0 = 건너뛴다.
    spec!(
        RenderShockBend,
        "render.shock_bend",
        "RENDER_SHOCK_BEND",
        1.0,
        0.0,
        2.0,
        0.25
    ),
    // 아지랑이(0332): 가까운 불 둘 위의 더운 공기가 뒤의 그림을 가로로 흔든다(내부 화소 하나 남짓). 0 = 끔.
    spec!(
        RenderHeatHaze,
        "render.heat_haze",
        "RENDER_HEAT_HAZE",
        1.0,
        0.0,
        2.0,
        0.25
    ),
    // 화질 지킴이(0333 `governor.rs`): 프레임을 못 지키는 기기에서 화면의 덤을 차례로 내려놓는다(2배 그리기 → 화면 공간의 덤 → 결).
    // 0 = 끔(늘 다 켠다) · 1 = 켬 · 2 = 헤드리스 시험(깃발이 선 페이지)에서도 켬 — 소프트웨어 GL은 늘 느려서 보통은 시험 중에 쉰다.
    spec!(
        RenderGovernor,
        "render.governor",
        "RENDER_GOVERNOR",
        1.0,
        0.0,
        2.0,
        1.0
    ),
    // 작은 화면의 줄 수(0335 `post::fit_internal_rows`): 배율이 1로 떨어지는 화면(540줄을 고른 720 · 800줄 화면)을 배율 2로 올려
    // 큰 화면과 같은 길(한 도트 2px · 2배로 그려 줄이기)로 그린다. 0 = 옛 길(화면의 화소를 그대로 — 720줄 · 2배 그리기 없음).
    spec!(
        RenderRowsLift,
        "render.rows_lift",
        "RENDER_ROWS_LIFT",
        1.0,
        0.0,
        1.0,
        1.0
    ),
    // 도트를 한 배 굵게(0336 `post::fit_internal_rows`): 화질 지킴이가 덤을 다 내려놓고도 프레임을 못 지키면 정수 배율을 하나 올린다
    // (1080줄 화면 540줄 → 360줄). 0 = 지킴이가 이 걸음을 밟지 않는다(도트 크기는 늘 고른 대로).
    spec!(
        RenderCoarse,
        "render.coarse",
        "RENDER_COARSE",
        1.0,
        0.0,
        1.0,
        1.0
    ),
    // 프레임 박자(0337 `app/cadence.rs`): 잰 프레임 시간을 화면의 박자(60Hz면 16.67ms)의 정수배로 고른다 — 재는 흔들림이 쿼터뷰의
    // 화면 흐름에 옮지 않게. 0 = 옛 길(엔진이 잰 값 그대로 — 웹이면 rAF 시각도 쓰지 않는다).
    spec!(RenderEven, "render.even", "RENDER_EVEN", 1.0, 0.0, 1.0, 1.0),
    // 물에 비친 빛(0322): 가까운 불 둘이 수면에 남기는 빛길(`post::water_lights` → `glint`)의 세기. 0 = 끈다(물결은 그대로).
    spec!(
        RenderWaterLight,
        "render.water_light",
        "RENDER_WATER_LIGHT",
        1.0,
        0.0,
        2.0,
        0.25
    ),
    // 바람결(0323): 들판을 육각으로 나눠 육각마다 다른 결의 돌풍으로 풀을 누인다(`sway_glsl!`의 `breeze`). 0 = 옛 한 방향 바람.
    spec!(
        RenderWindHex,
        "render.wind_hex",
        "RENDER_WIND_HEX",
        1.0,
        0.0,
        1.0,
        0.5
    ),
    // 돌 쌓기(0327): 벽이 통짜 덩어리가 아니라 쌓은 돌로 읽히게 — 옆면은 켜마다 엇갈린 돌, 꼭대기는 갓돌(다시 굽는다). 0 = 옛 그림.
    spec!(
        RenderStonework,
        "render.stonework",
        "RENDER_STONEWORK",
        1.0,
        0.0,
        1.0,
        1.0
    ),
    // 표면의 결(0328): 정점 색 한 장이던 돌 · 흙에 화소 크기의 결 — 육각마다 다르게 읽은 텍스처 한 장(되풀이가 안 보인다) +
    // 높이의 기울기로 달 · 불 쪽이 밝은 돋음. 곱이다(0 = 옛 민짜 면).
    spec!(
        RenderGrain,
        "render.grain",
        "RENDER_GRAIN",
        1.0,
        0.0,
        2.0,
        0.25
    ),
    // 돌의 금(0328): 화소 너비로 거른 가는 선, 군데군데만. 곱이다(0 = 끔).
    spec!(
        RenderCracks,
        "render.cracks",
        "RENDER_CRACKS",
        1.0,
        0.0,
        2.0,
        0.25
    ),
    // 접촉 지우기(0328): 벽의 맨 아래 한 뼘이 땅 빛으로 스민다 — 벽이 땅에 "놓인" 것이 아니라 땅에서 선다(다시 굽는다). 0 = 끔.
    spec!(
        RenderContact,
        "render.contact",
        "RENDER_CONTACT",
        1.0,
        0.0,
        1.0,
        1.0
    ),
    // 이펙트 다듬기(0141, 사장 2026-11-10 "각종 이펙트들도 다듬어줘"): 타격의 번쩍임·불티·먼지·재, 휘두름의 초승달, 화로 불티.
    // 0 = 그 층을 그리지 않는다(예전과 견주거나 핸드헬드에서 무거우면). 탄·불똥·별의 새 꼴은 늘 쓴다.
    spec!(
        RenderFx,
        "render.fx 0off 1on",
        "RENDER_FX",
        1.0,
        0.0,
        1.0,
        1.0
    ),
    // 살아 있는 환경(0142, 사장 2026-11-10 "Environment도 생동감 있게"): 풀 끝·잎 무더기가 바람에 흔들리는 세기(0 = 멈춤). 땅속은 이 값의 0.4배.
    spec!(RenderWind, "render.wind", "RENDER_WIND", 1.0, 0.0, 2.5, 0.1),
    spec!(HudHurtEdge, "hurt.edge", "HURT_EDGE", 1.0, 0.0, 2.0, 0.1),
    spec!(FeelZoom, "feel.zoom", "FEEL_ZOOM", 1.0, 0.0, 2.5, 0.1),
    spec!(
        SkillCooldownX,
        "skill.cooldown x",
        "SKILL_COOLDOWN_X",
        1.0,
        0.2,
        2.0,
        0.1
    ),
    spec!(
        SkillMomentum,
        "skill.momentum s",
        "SKILL_MOMENTUM_S",
        0.6,
        0.0,
        2.0,
        0.1
    ),
    spec!(
        SkillMomentumOwn,
        "skill.momentum by skill s",
        "SKILL_MOMENTUM_BY_SKILL_S",
        0.3,
        0.0,
        2.0,
        0.1
    ),
    spec!(
        SkillChord,
        "skill.chord s",
        "SKILL_CHORD_S",
        0.12,
        0.0,
        0.3,
        0.01
    ),
    spec!(
        SkillGaugeHit,
        "skill.gauge per hit",
        "SKILL_GAUGE_PER_HIT",
        0.025,
        0.0,
        0.2,
        0.005
    ),
    spec!(
        SkillGaugeParry,
        "skill.gauge per parry",
        "SKILL_GAUGE_PER_PARRY",
        0.1,
        0.0,
        0.5,
        0.01
    ),
    // 적의 가독성(0170): 잰 수로 적은 바닥과 밝기·색이 같았다(잔재 49 : 바닥 50, 색상 243° : 241°) — "색을 잃은 잿빛"(0037)이
    // 남보라 달빛을 받아 바닥색이 됐다. 적에게만 밝기를 더 곱하고(1 = 예전), 달빛의 물을 빼 잿빛으로 되돌린다(0 = 예전).
    spec!(
        RenderEnemyLift,
        "render.enemy lift",
        "RENDER_ENEMY_LIFT",
        1.45,
        1.0,
        2.5,
        0.05
    ),
    spec!(
        RenderEnemyAsh,
        "render.enemy ash",
        "RENDER_ENEMY_ASH",
        0.8,
        0.0,
        1.0,
        0.05
    ),
    // 시야 밖 거르기(0258): 지도 전체를 프레임마다 그리던 것을 카메라에 드는 것만(0 = 옛 길 — 같은 판에서 A/B).
    spec!(
        RenderCull,
        "render.cull 0off 1on",
        "RENDER_CULL",
        1.0,
        0.0,
        1.0,
        1.0
    ),
    // 락온의 내려다보기(0288 — 사장 2026-11-29 "락 온 시 조금더 위에서 보는 각도로"): 자유 숄더뷰와 같은 리그(0188)를 주인공 몸
    // 둘레로 이만큼 더 내려다본다(자유 숄더뷰의 위아래 돌리기와 같은 길). 0 = 0287까지의 락온.
    spec!(
        CamLPitch,
        "cam.lock.pitch deg",
        "CAM_L_PITCH_DEG",
        8.0,
        0.0,
        30.0,
        1.0
    ),
    // 멈춘 월드의 그림을 다시 쓴다(0292 — 사장 "일시정지 중에는 리소스 적게써야지"). 0 = 옛 길(창 아래에서도 프레임마다 다시 그린다 — A/B).
    spec!(
        RenderStill,
        "render.still 0off 1on",
        "RENDER_STILL",
        1.0,
        0.0,
        1.0,
        1.0
    ),
    // 쉬는 동안의 프레임(0294): 멈춘 월드를 다시 쓰는 메뉴(멈춤 · 화로 · 상인 · 개발 창 · 연구소 · 타이틀)의 fps 상한. 0 = 옛 길(A/B).
    spec!(
        RenderIdleCap,
        "render.idle_cap fps 0off",
        "RENDER_IDLE_CAP_FPS",
        30.0,
        0.0,
        30.0,
        30.0
    ),
    // 숨은 창의 fps(0294 — PC 최소화 · 가림만, 포커스 잃음은 아니다). 0 = 옛 길. 10 이상이어야 한 프레임이 `MAX_FRAME_DT`(0.1초)를
    // 넘지 않아 숨은 동안에도 로직 시간을 잃지 않는다(시험 `app::pace`).
    spec!(
        RenderHiddenCap,
        "render.hidden_cap fps 0off",
        "RENDER_HIDDEN_CAP_FPS",
        10.0,
        0.0,
        10.0,
        10.0
    ),
    // 락온 대상 바꾸기(0298 — 사장 "락 온시, 좌우d버튼(화면회전)으로 전/후 적들 타겟 바꿀수있어함"): 대기 · 시야 거르기(1 켬 · 0 끔).
    spec!(
        LockSwitchCd,
        "lock.switch cd s",
        "LOCK_SWITCH_CD",
        0.15,
        0.0,
        1.0,
        0.05
    ),
    spec!(
        LockSwitchSight,
        "lock.switch sight 0off",
        "LOCK_SWITCH_SIGHT",
        1.0,
        0.0,
        1.0,
        1.0
    ),
    // 자유 숄더뷰의 시선 따라가기(0298 — 사장 "숄더뷰애서 일정 각도 이상으로 정면이 아닌곳으로 이동 하면 시선을 자연스럽게
    // 옮겨야함"): 빠르기 = 세기 × 옆 속도 / 카메라 거리, 문 넷(각 · 뒤 · 빠르기 · 손 뒤 기다림)과 상한. 시작값은 조사 노트 — 판정 145.
    spec!(
        CamFAutoX,
        "cam.free.auto x",
        "CAM_F_AUTO_X",
        1.0,
        0.0,
        2.0,
        0.05
    ),
    spec!(
        CamFAutoDead,
        "cam.free.auto dead deg",
        "CAM_F_AUTO_DEAD_DEG",
        8.0,
        0.0,
        90.0,
        5.0
    ),
    spec!(
        CamFAutoFull,
        "cam.free.auto full deg",
        "CAM_F_AUTO_FULL_DEG",
        25.0,
        0.0,
        120.0,
        5.0
    ),
    spec!(
        CamFAutoBack,
        "cam.free.auto back deg",
        "CAM_F_AUTO_BACK_DEG",
        135.0,
        90.0,
        180.0,
        5.0
    ),
    spec!(
        CamFAutoBackEnd,
        "cam.free.auto back end deg",
        "CAM_F_AUTO_BACK_END_DEG",
        165.0,
        90.0,
        180.0,
        5.0
    ),
    spec!(
        CamFAutoMinV,
        "cam.free.auto min m/s",
        "CAM_F_AUTO_MIN_V",
        1.5,
        0.0,
        6.0,
        0.25
    ),
    spec!(
        CamFAutoFullV,
        "cam.free.auto full m/s",
        "CAM_F_AUTO_FULL_V",
        3.0,
        0.0,
        9.0,
        0.25
    ),
    spec!(
        CamFAutoMax,
        "cam.free.auto max deg/s",
        "CAM_F_AUTO_MAX_DEG",
        60.0,
        0.0,
        180.0,
        5.0
    ),
    spec!(
        CamFAutoWait,
        "cam.free.auto wait s",
        "CAM_F_AUTO_WAIT",
        1.0,
        0.0,
        6.0,
        0.25
    ),
    spec!(
        CamFAutoRamp,
        "cam.free.auto ramp s",
        "CAM_F_AUTO_RAMP",
        0.5,
        0.0,
        3.0,
        0.1
    ),
    spec!(
        CamFAutoCalm,
        "cam.free.auto calm m",
        "CAM_F_AUTO_CALM",
        10.0,
        0.0,
        30.0,
        1.0
    ),
    // 락온 넘겨다보기(0338 — 사장 2026-12-08 "락 온 모드에서, dpad 좌우는 시선을 좌, 우로 크게 peek"): 쥐는 동안 카메라가 몸
    // 둘레로 이 각만큼 그 쪽을 본다(놓으면 대상으로 돌아온다 — 입력 기준은 그대로 대상 쪽). 0 = 없음.
    spec!(
        CamLPeek,
        "cam.lock.peek deg",
        "CAM_L_PEEK_DEG",
        75.0,
        0.0,
        120.0,
        5.0
    ),
    spec!(
        CamLPeekRate,
        "cam.lock.peek deg/s",
        "CAM_L_PEEK_RATE",
        300.0,
        60.0,
        720.0,
        20.0
    ),
];

/// 땅 돌리기 휘청의 흔들림 빠르기(Hz)·줄어듦(/초) — 0.5초 안에 3% 아래로.
pub const TURN_WOBBLE_HZ: f32 = 3.5;
pub const TURN_WOBBLE_DAMP: f32 = 7.0;

/// 땅 돌리기의 두 구간(초): 90°+지나침까지 가는 시간, 90°로 되돌아오는 시간. 카메라(`Camera::turn`)와 월드(쏟는 때)가
/// 같은 식을 쓴다 — 월드는 카메라를 모르지만 "멈추는 순간"을 같이 알아야 한다(0012).
pub fn turn_phases(t: &Tuning) -> (f32, f32) {
    let over = t[P::TurnOver];
    let go = t[P::TurnTime] * (90.0 + over) / 90.0;
    let settle = if over > 0.0 { t[P::TurnSettle] } else { 0.0 };
    (go, settle)
}

/// 점프 포물선(0027): (처음 위 속도, 중력). 높이 h·체공 T → v = 4h/T, g = 8h/T².
pub fn jump_ballistics(t: &Tuning) -> (f32, f32) {
    let (h, air) = (t[P::JumpHeight], t[P::JumpTime].max(0.05));
    (4.0 * h / air, 8.0 * h / (air * air))
}

/// 180°로 돌 때(0023) 가는 시간을 이만큼 늘린다(90°와 같은 빠르기면 너무 빠르다 — 0.8초에 180°는 어지럽다).
pub const TURN_HALF_MUL: f32 = 1.6;
/// 카메라는 그대로고 몸만 돌아설 때(0023, 왼쪽을 보고 오른쪽 버튼): 쏟기까지 `turn.camera s`의 이만큼.
pub const TURN_SPIN_ONLY: f32 = 0.4;

/// 카메라가 `quarters`칸(90°씩) 도는 한 번의 (가는 초, 되돌아오는 초). 0칸이면 몸만(되돌아오기 없음).
pub fn turn_phases_q(t: &Tuning, quarters: i32) -> (f32, f32) {
    let (go, settle) = turn_phases(t);
    match quarters.abs() {
        0 => (t[P::TurnTime] * TURN_SPIN_ONLY, 0.0),
        1 => (go, settle),
        _ => (go * TURN_HALF_MUL, settle),
    }
}

/// `quarters`칸 돌기 시작에서 멈추기(쏟기)까지(초).
pub fn turn_land_secs_q(t: &Tuning, quarters: i32) -> f32 {
    let (go, settle) = turn_phases_q(t, quarters);
    go + settle
}

/// 실행 중 값. `SPECS`의 기본값으로 시작하고 랩이 바꾼다. 로직·카메라·렌더는 이것만 읽는다.
#[derive(Clone, PartialEq, Debug)]
pub struct Tuning {
    v: [f32; SPECS.len()],
}

impl Default for Tuning {
    fn default() -> Self {
        let mut v = [0.0; SPECS.len()];
        for (i, s) in SPECS.iter().enumerate() {
            v[i] = s.def;
        }
        Tuning { v }
    }
}

impl Index<P> for Tuning {
    type Output = f32;
    fn index(&self, p: P) -> &f32 {
        &self.v[idx(p)]
    }
}

#[cfg_attr(not(feature = "dev"), allow(dead_code))]
impl Tuning {
    pub fn get(&self, i: usize) -> f32 {
        self.v[i]
    }
    pub fn set(&mut self, i: usize, value: f32) {
        let s = &SPECS[i];
        self.v[i] = value.clamp(s.min, s.max);
    }
    /// 능력치가 휜 값(0064 M3, `stats::Stats::tune`) — 랩 범위로 묶지 않는다(장신구가 범위를 넘을 수 있다).
    pub fn bend(&mut self, p: P, value: f32) {
        self.v[idx(p)] = value;
    }
    pub fn reset(&mut self, i: usize) {
        self.v[i] = SPECS[i].def;
    }
    /// `tuning.rs`에 붙여 넣을 줄들. 기본값과 같은 값은 "(default)"를 달아 구분한다.
    pub fn export(&self) -> String {
        let mut out = String::new();
        for (i, s) in SPECS.iter().enumerate() {
            let same = if (self.v[i] - s.def).abs() < 1e-6 {
                "  // (default)"
            } else {
                ""
            };
            out.push_str(&format!(
                "pub const {}: f32 = {:.3};{}\n",
                s.konst, self.v[i], same
            ));
        }
        out
    }
}

pub fn idx(p: P) -> usize {
    // SPECS 순서로 찾는다. 57개라 선형이어도 된다(틱마다 수십 번).
    SPECS.iter().position(|s| s.p == p).expect("P not in SPECS")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn region_tier_multipliers_match_the_village_design() {
        let one = tier(1);
        assert_eq!((one.hp, one.poise, one.embers), (1.0, 1.0, 1.0));
        let two = tier(2);
        assert_eq!(
            (two.hp, two.poise, two.embers),
            (1.5, 1.3, 1.3),
            "0116 → 0123 잔불 1.3"
        );
        assert_eq!(tier(0).hp, one.hp, "tier is one-based");
        // 등급 4까지는 오를수록 모든 배율이 커지고, 그 뒤로는 줄지 않는다(표 밖은 가장 높은 줄).
        for w in TIERS[..4].windows(2) {
            assert!(w[1].hp > w[0].hp && w[1].poise > w[0].poise && w[1].embers > w[0].embers);
        }
        for w in TIERS[3..].windows(2) {
            assert!(w[1].hp >= w[0].hp && w[1].poise == w[0].poise && w[1].embers == w[0].embers);
        }
        // 0404: 앞 여섯 지역(과 일곱째)의 체력은 옛 표 그대로다.
        for t in 4..=7 {
            assert_eq!(tier(t).hp, 2.3, "tier {t}");
        }
        assert_eq!(tier(9).hp, TIERS[TIERS.len() - 1].hp);
    }

    /// 0216 W1: 도달한 몸의 검 평타(첫 타 10, 작업층은 힘 5단의 +10)로 쓰러뜨리는 대 수가 마을에 닿았을 때(등급 2)의 폭
    /// 안에 든다 — 정원(등급 3), 작업층(등급 4 · 힘 5단). 대 수는 지역마다 같고 맞는 피해만 두 눈금이 된다. 마을의 폭은 옛
    /// 벼림 0~1단(검 10~15)의 대 수 그대로 — 0308에서 벼리기를 걷고 등급 3·4의 체력을 내려 맞췄다.
    #[test]
    fn tiers_keep_the_hits_to_kill_at_arrival() {
        use crate::species::{def, Kind};
        let sword = crate::weapons::Id::Sword.def().hit(0).unwrap().damage;
        assert_eq!(sword, 10, "the probe below assumes the first sword hit");
        // 옛 벼림 1단의 검(+5) — 마을의 폭을 0216 그대로 잰다.
        let old_once = sword + 5;
        let might = crate::progression::MIGHT_DMG;
        let hits = |kind: Kind, t: u8, dmg: i32| {
            let hp = (def(kind).hp as f32 * tier(t).hp).ceil() as i32;
            (hp + dmg - 1) / dmg
        };
        for kind in [
            Kind::Husk,
            Kind::Thorn,
            Kind::Shell,
            Kind::Pod,
            Kind::Repeater,
            Kind::Packbearer,
            Kind::Lampbearer,
            Kind::Shrouded,
            Kind::Sporecap,
            Kind::Cartrider,
        ] {
            // 마을의 폭: 옛 벼림 1(적게) ~ 벼림 0(많게).
            let (few, many) = (hits(kind, 2, old_once), hits(kind, 2, sword));
            for (name, h) in [
                ("garden", hits(kind, 3, sword)),
                ("workings", hits(kind, 4, sword + might)),
            ] {
                assert!(
                    (few..=many + 1).contains(&h),
                    "{kind:?} {name}: {h} hits, village {few}..{many}"
                );
            }
        }
    }

    /// 0404(명진 "강해지는 맛이 더 좋겠는데"): 뒤 세 지역에서 힘의 깊은 단을 올리면 같은 적을 쓰러뜨리는 검 평타의 대 수가 준다 — 일곱째
    /// 단은 세 몸 모두에서 늘 한 대 넘게. 등급이 올라도 다 자란 손은 다섯 단으로 여섯째 지역에 섰을 때보다 늘 적게 친다. 그래도 한 대에
    /// 쓰러지는 몸은 없다(싱겁지 않게).
    #[test]
    fn deep_might_takes_fewer_hits() {
        use crate::progression::{Level, MAX_RANK, OPEN_RANK};
        use crate::species::{def, Kind};
        use crate::stats::Stats;
        let sword = crate::weapons::Id::Sword.def().hit(0).unwrap().damage;
        let hits = |kind: Kind, t: u8, might: u8| {
            let lv = Level {
                might,
                ..Level::default()
            };
            let st = Stats::compute(&[lv.mods()]);
            let hp = scale_up(def(kind).hp, tier(t).hp);
            let dmg = st.hit(sword + st.light_dmg);
            (hp + dmg - 1) / dmg
        };
        for kind in [Kind::Husk, Kind::Repeater, Kind::Shell] {
            let before = hits(kind, 6, OPEN_RANK);
            for t in 7..=9 {
                let (five, six, seven) = (
                    hits(kind, t, OPEN_RANK),
                    hits(kind, t, 6),
                    hits(kind, t, MAX_RANK),
                );
                assert!(
                    six <= five && seven < six,
                    "{kind:?} tier {t}: {five} {six} {seven}"
                );
                assert!(seven < before && seven >= 2, "{kind:?} tier {t}: {seven}");
                // 깊은 단을 하나도 안 올린 손도 많아야 한 대 더.
                assert!(five <= before + 1, "{kind:?} tier {t}: {five} {before}");
            }
        }
    }

    #[test]
    fn every_p_has_exactly_one_spec_and_defaults_are_in_range() {
        for s in SPECS.iter() {
            assert!(
                s.min <= s.def && s.def <= s.max,
                "{} default out of range",
                s.konst
            );
            assert!(s.step > 0.0);
            assert_eq!(
                SPECS.iter().filter(|o| o.p == s.p).count(),
                1,
                "{:?} listed twice",
                s.p
            );
        }
        let names: std::collections::HashSet<_> = SPECS.iter().map(|s| s.konst).collect();
        assert_eq!(names.len(), SPECS.len(), "duplicate const names");
    }

    /// 값 얼리기(0013): 기본값은 `docs/tuning-frozen.txt`와 같아야 한다. 바꾸려면 랩 A/B → export → 판정(사람) → 결정 기록 →
    /// 이 파일을 함께 고친다(`FREEZE_WRITE=1 cargo test frozen` 이 지금 기본값으로 다시 쓴다). 대화로 기본값이 줄줄이 바뀌던 것을 막는다.
    #[test]
    fn frozen_defaults_match_the_snapshot() {
        let now = Tuning::default().export();
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/docs/tuning-frozen.txt");
        if std::env::var("FREEZE_WRITE").is_ok() {
            std::fs::write(path, &now).unwrap();
        }
        let frozen = std::fs::read_to_string(path).expect("docs/tuning-frozen.txt");
        let diff: Vec<_> = now
            .lines()
            .zip(frozen.lines())
            .filter(|(a, b)| a != b)
            .map(|(a, b)| format!("now    {a}\nfrozen {b}"))
            .collect();
        assert!(
            diff.is_empty() && now.lines().count() == frozen.lines().count(),
            "기본값이 얼린 값과 다르다 — 판정·결정 기록 없이 바꾸지 않는다(0013):\n{}",
            diff.join("\n")
        );
    }

    /// 0158 N0: 옛 눈금의 올림 — 작은 정수에 쓰던 `ceil(d × k)`·`(d + 1) / 2`의 꼭 열 배를 낸다(눈금이 잘아졌다고 45·15가 되지 않는다).
    #[test]
    fn old_unit_rounding_gives_ten_times_the_old_small_integer_result() {
        for d in 0..=60 {
            assert_eq!(half_up(d * HP_UNIT), (d + 1) / 2 * HP_UNIT, "half of {d}");
            for k in [1.0, 1.3, 1.5, 2.0, 2.5] {
                let old = (d as f32 * k).ceil() as i32;
                assert_eq!(scale_up(d * HP_UNIT, k), old * HP_UNIT, "{d} x {k}");
            }
        }
        // 눈금 사이의 값(나중의 % 피해)도 위로 올린다 — 내려가지 않는다.
        assert_eq!(scale_up(25, 1.0), 30);
        assert_eq!(half_up(25), 10);
    }

    /// 0158 N0: 체력·피해 단위의 랩 값은 기본값·범위·걸음이 모두 눈금의 배수(옛 한 칸씩 움직인다), 나머지 값은 손대지 않았다.
    #[test]
    fn lab_values_in_health_units_step_by_the_hp_unit() {
        let hp_unit_specs = [
            P::SlamDamage,
            P::ParryCrit,
            P::PlungeDamage,
            P::HeavyFullBonus,
            P::FlaskHeal,
        ];
        for p in hp_unit_specs {
            let s = &SPECS[idx(p)];
            for v in [s.def, s.min, s.max, s.step] {
                assert_eq!(v % HP_UNIT as f32, 0.0, "{}: {v}", s.name);
            }
            assert_eq!(s.step, HP_UNIT as f32, "{}", s.name);
        }
        // 옛 기본값의 열 배(벽 쿵 0 · 치명타 덤 2 · 내려찍기 2 · 다 모은 덤 1 · 한 모금 2).
        let defs: Vec<f32> = hp_unit_specs.iter().map(|&p| SPECS[idx(p)].def).collect();
        assert_eq!(defs, vec![0.0, 20.0, 20.0, 10.0, 20.0]);
        assert_eq!((PLAYER_HP, LOW_HP, HURT_HEAVY_BLOW), (50, 10, 20));
        assert_eq!((ULT_SLAM_DAMAGE, SHARD_REFLECT_DAMAGE), (20, 30));
        // 자세·기력은 옮기지 않았다.
        assert_eq!(SPECS[idx(P::PoiseBase)].def, 3.0);
        assert_eq!(SPECS[idx(P::PoisePerHp)].def, 0.6);
        assert_eq!(SPECS[idx(P::PoiseBoss)].def, 20.0);
        assert_eq!(SPECS[idx(P::StaminaMax)].def, 100.0);
    }

    #[test]
    fn set_clamps_and_export_marks_defaults() {
        let mut t = Tuning::default();
        t.set(0, 1000.0);
        assert_eq!(t.get(0), SPECS[0].max);
        let e = t.export();
        assert!(e.contains("CAM_Q_PITCH_DEG: f32 = 85.000;\n"));
        let dist = SPECS[idx(P::CamQDist)].def;
        assert!(e.contains(&format!("CAM_Q_DIST: f32 = {dist:.3};  // (default)")));
    }
}

/// 이끼 덮인 문지기의 껍질 받기(0185): 웅크려 앞을 막는 초 · 그동안 몸이 도는 빠르기(rad/s — 옆으로 돌아 들어갈 틈) ·
/// 풀린 뒤 쉬는 틈의 배율(종의 `recover`에 곱한다).
pub const SHELL_HOLD: f32 = 1.6;
pub const SHELL_TURN: f32 = 0.7;
pub const SHELL_OPEN: f32 = 1.4;
/// 이끼 덮인 문지기의 틈새 돌진 뒤 늦게 도는 쉼(0185) — 종의 `recover`에 곱한다.
pub const MOSS_DASH_RECOVER: f32 = 1.6;

/// 기억의 자리(0392 5절 끝 · 9절 8 — 뿌리 아래의 곁방 넷): 실로 다시 맺힌 문지기의 체력. 네 기억이 같은 값이다 — "같은 몸 · 같은 수,
/// 등급은 이 지역의 것": 종의 체력(400 ~ 1600)은 제 지역의 손에 맞춘 것이라 그대로면 첫 기억은 몇 대에 끝나고, 종마다 곱하면 넷이
/// 제각각이다. 과녁은 앞 문지기 싸움의 반쯤(모의 `memory_fight_length`).
/// 0404(깊은 단): 1400 → 1600(+14%).
pub const MEMORY_HP: i32 = 1600;
/// 다시 맺힌 기억의 몸빛(그림 — 잿빛 보정 위에 곱한다): 실의 흰빛 쪽으로 바래고 푸른 기가 돈다. 같은 몸이 다른 것으로 읽히게.
pub const MEMORY_TINT: [f32; 3] = [1.25, 1.45, 1.75];

// 필드 보스(0270 D — 지역마다 하나, 길에서 벗어난 터에 엎드려 기다린다). 종마다의 수치는 `species.rs` 표, 여기는 꼴이 같은 값.
/// 엎드린 필드 보스가 일어나는 거리(m — 보이는 자리에서, 벽 너머는 아니다) · 일어서는 초(`wake` 동작의 길이) · 제자리로 돌아와
/// 다시 엎드리는 초 · 끈(m — 방랑자가 터에서 이만큼 멀어지면 제자리로 돌아가 엎드린다: 체력 가득, 타입 게이지 지움).
pub const FIELD_WAKE_R: f32 = 9.0;
pub const FIELD_WAKE: f32 = 2.4;
pub const FIELD_SETTLE: f32 = 1.6;
pub const FIELD_LEASH: f32 = 24.0;
/// 엎드린 몸에 방랑자의 탄·던진 것이 이만큼(m, 몸 가장자리부터) 안으로 오면 일어난다(잠든 몸은 맞지 않는다 — 맞힌 것으로 친다).
pub const FIELD_STIR_R: f32 = 0.6;
/// 필드 보스를 처음 쓰러뜨렸을 때 더 흩는 잔불(종의 `embers`에 더해 — 성소 문지기 30보다 뚜렷이 많게).
pub const FIELD_FIRST_EMBERS: u32 = 45;
/// 고요한 사슴(0270 D)의 내려 딛기(`Atk::Stomp`): 몸 둘레 원판의 반지름(m, 몸 가운데부터 — 받지 못한다, 물러난다) ·
/// 2단계의 뿌리 줄 셋이 벌어지는 각(도, 가운데 줄에서 양옆으로 — 45°면 원판 바로 밖부터 줄 사이에 설 틈이 있다:
/// 3.8m × sin 45° = 2.7m ≥ 맞는 폭 2.6m) · 딛고 난 뒤의 쉼(종의 `recover`에 곱한다).
pub const STOMP_R: f32 = 3.4;
pub const STOMP_FAN_DEG: f32 = 45.0;
pub const STOMP_RECOVER: f32 = 1.2;
/// 고요한 사슴의 돌진: 이보다 가까우면 달리지 않는다(m) · 긁는 동안 몸이 도는 빠르기(rad/s — 2단계에 돌아서 한 번 더 이을 때
/// 뒤로 돌 만큼) · 돌진 뒤의 긴 틈(종의 `recover`에 곱한다).
pub const STAG_CHARGE_MIN: f32 = 5.0;
pub const STAG_CHARGE_TURN: f32 = 6.0;
pub const STAG_DASH_RECOVER: f32 = 1.7;

// 집 진 집게(0349 — 떠난 마을의 필드 보스). 종의 수치는 `species::HERMIT`, 여기는 숨기와 그 끝의 수.
/// 집 속에 숨는 초(1단계 · 2단계 — 2단계는 깨기 빠듯하게) · 숨은 동안 받는 자세 피해의 배(체력은 안 깎인다 — 평타를 이어 치면
/// 숨는 동안에 깨지고, 손을 놓으면 못 깬다: 모의 `balance::hermit_hide_probe`) · 숨은 채 자세가 깨졌을 때의 휘청(초 — 보스의
/// 보통 휘청 `poise.break boss s`보다 길다: 큰 틈).
pub const HERMIT_HIDE: f32 = 3.0;
pub const HERMIT_HIDE_ROUSED: f32 = 2.0;
pub const HERMIT_HIDE_POISE: f32 = 1.75;
pub const HERMIT_PRIED: f32 = 3.0;
/// 숨기를 못 깨면 집째 돌아 둘레를 친다: 예고(초 — 단계와 상관없이, 붙어 치던 자리에서 걸어 나갈 만큼) · 반지름(m, 몸 가운데부터 —
/// 받지 못한다, 물러난다) · 돈 뒤의 쉼(종의 `recover`에 곱한다).
pub const HERMIT_SPIN_TELE: f32 = 1.0;
pub const HERMIT_SPIN_R: f32 = 4.2;
pub const HERMIT_SPIN_RECOVER: f32 = 1.3;
/// 숨는 것은 방랑자가 이 거리(m) 안일 때만(멀면 조각을 던진다) · 조각은 이보다 멀 때만 던진다(m — 그 안은 걸어 붙어 쓴다) ·
/// 조각이 벌어지는 부채꼴(도 — 2단계의 셋: 가운데와 양옆 25°).
pub const HERMIT_HIDE_NEAR: f32 = 4.5;
pub const HERMIT_THROW_MIN: f32 = 5.0;
pub const HERMIT_SHARD_ARC: f32 = 50.0;

// 씨앗 굴리기(0351 — 잔뿌리의 정원의 필드 보스). 종의 수치는 `species::ROLLER`, 여기는 공과 돌진과 모여듦의 수.
/// 공의 체력(보스의 체력과 따로 — 모의 `balance::roller_fight_length`) · 공이 가리는 앞의 각(도 — 이 안에서 든 평타 · 강타 · 탄은
/// 공을 깎는다) · 공의 반지름(m — 그림과 자리) · 공의 가운데가 몸 가운데에서 앞으로 나간 거리(m) · 공이 있는 동안 몸을 뒤로 물려
/// 그리는 거리(m — 판정의 원은 공과 몸을 함께 두른다. 0353: 제 몸(길이 1.8m)의 머리가 공에 묻히지 않게 0.9 → 1.3).
pub const SEED_BALL_HP: i32 = 300;
pub const SEED_BALL_ARC: f32 = 150.0;
pub const SEED_BALL_R: f32 = 1.1;
pub const SEED_BALL_FRONT: f32 = 0.6;
pub const SEED_BODY_BACK: f32 = 1.3;
/// 씨앗이 깨진 뒤 몸의 그림이 제자리로 돌아오는 초(0351).
pub const SEED_BODY_EASE: f32 = 0.4;
/// 씨앗이 깨지면 나동그라져 휘청이는 초(0351 — 씨앗을 깬 값: 큰 틈. 보스의 보통 휘청보다 길다).
pub const SEED_SPILL: f32 = 2.5;
/// 돌진은 이보다 멀 때만(m — 그 안은 걸어 붙어 찬다) · 공째 벽에 박혔을 때의 쉼(종의 `recover`에 곱한다 — 큰 틈: 돌아 들어가
/// 몸을 친다) · 벽에 안 닿고 멈췄을 때의 쉼(같은 꼴) · 공을 잃은 뒤(2단계)의 돌진 길이(1단계의 몫 — 짧게 잇는다).
pub const SEED_CHARGE_MIN: f32 = 4.5;
pub const SEED_STUCK: f32 = 2.6;
pub const SEED_DASH_RECOVER: f32 = 1.3;
pub const SEED_SHORT: f32 = 0.45;
/// 공이 깨진 자리로 모여드는 이끼먹이: 이 거리(m) 안의, 곧게 걸어 닿는 것만 · 싹 둘레의 이 반지름(m)에 둘러선다. 싹이 다 자라는
/// 초 · 싹이 덮는 반지름(m — 그림).
pub const SEED_GATHER_R: f32 = 18.0;
pub const SEED_GATHER_RING: f32 = 2.0;
pub const SEED_SPROUT_GROW: f32 = 2.0;
pub const SEED_SPROUT_R: f32 = 1.5;

// 고인 물의 뱀장어(0352 — 갱도의 필드 보스). 종의 수치는 `species::EEL`, 여기는 물과 자리와 수마다의 수.
/// 제 웅덩이로 치는 반지름(m — 엎드린 자리 둘레의 물 칸만 제 물이다: 배수장의 다른 물로 건너가지 않는다) · 머리를 내밀 자리에
/// 뱀장어가 가던 물가에 못 닿고 막혔다고 보는 한 틱의 걸음(m): 이보다 덜 움직였으면 그 자리에서 머리를 내민다.
pub const EEL_STUCK_STEP: f32 = 1e-3;
/// 그렇게 못 나아간 틱이 이만큼 이어지면 막힌 것이다(0.1초).
pub const EEL_STUCK_TICKS: u8 = 6;
/// 닿았다고 치는 거리(m) · 2단계에 다음 머리가 앞의 자리에서 적어도 이만큼(m) 떨어진 물가로 옮겨 나온다.
pub const EEL_POOL_R: f32 = 13.0;
pub const EEL_BERTH_NEAR: f32 = 0.35;
/// 머리를 내밀 자리는 물가에서 적어도 이만큼(m) 안쪽이다(0354 — 몸의 반지름: 마른 둑에서 솟지 않는다).
pub const EEL_BERTH_DEPTH: f32 = 0.9;
/// 깊은 자리(칸의 한가운데 · 네 귀의 가운데)에서 방랑자 쪽으로 다가서는 걸음(m)과 그 수(깊이를 지키는 데까지).
pub const EEL_BERTH_STEP: f32 = 0.2;
pub const EEL_BERTH_CREEP: usize = 8;
pub const EEL_SHIFT: f32 = 4.0;
/// 받아친 물기: 머리가 물가에 얹혀 휘청이는 초(보스의 보통 휘청 `ParryBossStagger`보다 길다 — 이 보스의 치는 때).
pub const EEL_BEACHED: f32 = 3.0;
/// 꼬리 쓸기: 몸 가운데부터의 반지름(m — 물기보다 넓다: 물러난다) · 예고(초 — 종의 `tele`를 쓰지 않는다) · 뒤의 쉼(종의 `recover`에 곱한다).
pub const EEL_TAIL_R: f32 = 4.4;
pub const EEL_TAIL_TELE: f32 = 1.1;
pub const EEL_TAIL_RECOVER: f32 = 1.2;
/// 물 뿜기: 원판의 수(방랑자 자리에 잇달아) · 원판 하나의 예고(초) · 다 뿜은 뒤의 쉼(종의 `recover`에 곱한다 — 머리를 내민 채라 길다).
pub const EEL_SPITS: u8 = 3;
pub const EEL_SPIT_TELE: f32 = 0.7;
pub const EEL_SPIT_RECOVER: f32 = 1.4;
/// 그림(코드 도형 — 몸의 모델이 서기 전까지): 등의 굽이 수 · 굽이 사이(m) · 굽이의 반지름(m) · 잠긴 동안 수면에 뜨는 물결 고리의
/// 반지름(m)과 한 번 퍼지는 초.
pub const EEL_HUMPS: usize = 3;
pub const EEL_HUMP_GAP: f32 = 1.1;
pub const EEL_HUMP_R: f32 = 0.55;
pub const EEL_RIPPLE_R: f32 = 1.6;
pub const EEL_RIPPLE_S: f32 = 1.4;

/// 물속의 걸음(0301): 고인 물 칸을 이만큼(m) 걸을 때마다 파문 하나(`Event::Wade`) — 걷기의 한 걸음쯤.
pub const WADE_STRIDE: f32 = 0.85;
/// 물속을 걷는 적의 파문 사이(틱) — 적마다 엇갈린다.
pub const WADE_FOE_TICKS: u32 = 26;
/// 이보다 느리게(m/틱) 움직이는 적은 파문을 내지 않는다(서 있는 적).
pub const WADE_FOE_MIN_STEP: f32 = 0.012;
