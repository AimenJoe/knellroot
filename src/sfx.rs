//! 소리 첫 층(0064 M5): 효과음 + 성소 환경음 하나. 앱만 안다 — 월드는 소리를 모르고(`Event`·상태 변화만), 앱이 그것을 듣고 낸다.
//!
//! - **파일 소리**(`assets/sfx/<이름>_<n>.wav`, 바이너리에 넣는다): 첫 게임 nail의 CC0 소리를 그대로(출처는 `assets/LICENSES.md` —
//!   Kenney·OpenGameArt, 크레딧 의무 없음). 변형이 여럿이면 바로 전과 다른 것.
//! - **합성 소리**(시작할 때 만든다, 이 레포의 코드): 패링(맑은 쇳소리), 예고 넷(모양마다 다른 소리 — 소리만 듣고도 부채꼴·돌진·
//!   파동·둘레를 가르게, 0064 R4), 문지기 깨어남(낮은 울림), 쉼터(따뜻한 화륵 + 종), 등잔 한 모금, 성소 환경음(낮은 바람 + 먼 종 — Knell).
//! - **녹음 소리**(0303 — 둘째 듣기, `assets/sfx/<이름>_<n>.ogg`(네이티브) · `.mp3`(웹), 바이너리에 넣는다): 활 · 날 · 마법 · 회복 · 얼음 ·
//!   뿌리 · 흙 · 광차 · 종. `tools/audio/make_audio.py`의 `SFX` 표가 만든다. 마법의 넷(`Magic` · `Curse` · `Seed` · `Light` · `Smite`)은
//!   CC-BY — 크레딧이 설정의 "크레딧" 줄에 있다(`assets/LICENSES.md`). 0317(첫 듣기의 "좋다" 가운데 짓지 않았던 것 — 모두 CC0):
//!   뭉툭한 맞힘 · 휘두름(가벼움 · 무거움) · 불(붙음 · 댕김) · 흡수. 0318(셋째 듣기 — 모두 CC0): 딱 맞춤 · 가득 · 손에 돌아옴 ·
//!   돌아섬 · 방패의 튐 · 되울림 · 징 · 숨 · 말 · 사슬이 끊김 · 큰 기술의 시동 · 그늘 · 광차의 예고 · 종지기의 종, 회복 · 얼음의 다른 결.
//!   0319(첫 듣기의 "좋다" 가운데 남은 것 — 모두 CC0): 바닥마다의 발소리 · 착지 · 적이 쓰러질 때의 목소리 · 문지기의 포효 · 장치 ·
//!   돌문 · 상자 · 무기 바꾸기 · 레벨 · 배움, 줍기와 UI 넷(고르기 · 확인 · 뒤로 · 안 됨 — 첫 게임의 WAV를 바꿨다).
//! - 같은 소리는 `SAME_GAP`초 안에 겹쳐 내지 않는다(떼를 한 번에 맞혀도 귀가 아프지 않게). 흡수(`Id::Drain`)는 `DRAIN_GAP`초(0278).
use crate::det::Det;
use std::cell::{Cell, RefCell};

use macroquad::audio::{load_sound_from_bytes, play_sound, stop_sound, PlaySoundParams, Sound};

const SR: u32 = 44_100;
/// 전체 크기(설정 0..10에 곱한다).
const MASTER: f32 = 0.7;
const SAME_GAP: f64 = 0.045;
/// 발소리(0319)는 이 간격(초) 안에 한 번만 — 달리기의 빠른 걸음 · 걷다 서다를 되풀이해도 다닥다닥 붙지 않게.
pub const STEP_GAP: f64 = 0.2;
/// 흡수의 소리(`Id::Drain`)는 떼를 치는 동안 틱마다 날 수 있다 — 이 간격(초) 안에는 한 번만(0278).
/// 0317부터 녹음(0.7초)이라 0.5초 — 겹쳐도 둘까지.
const DRAIN_GAP: f64 = 0.5;

/// 같은 소리를 다시 내기까지 쉬는 시간(초).
fn same_gap(id: Id) -> f64 {
    match id {
        Id::Drain => DRAIN_GAP,
        Id::StepStone | Id::StepEarth | Id::StepLeaves | Id::StepMoss => STEP_GAP,
        _ => SAME_GAP,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Id {
    Swing,
    Hit,
    Die,
    Hurt,
    Dodge,
    Ember,
    Chest,
    Buy,
    Deny,
    UiMove,
    UiConfirm,
    UiBack,
    Parry,
    /// 예고: 부채꼴(문지기 내려치기) — 낮게 부풀어 오르는 소리.
    TeleFan,
    /// 예고: 띠(돌진) — 높아지는 휘파람.
    TeleLane,
    /// 예고: 고리(뿌리 파동) — 깊게 떨리는 울림.
    TeleRing,
    /// 예고: 둘레 원판(잔재 내려찍기) — 짧은 두 번 딱딱.
    TeleDisk,
    Wake,
    /// 화로에서 쉰다: 0303부터 녹음(맑은 풍경 소리 — BigSoundBank Chimes 'Dream').
    Rest,
    Gulp,
    /// 맞힘의 둘째 층(2026-11-06, KB: 둔한 것 + 짧고 높은 것): 낮은 둥 + 4ms 딱. 파일 맞힘 소리와 함께 낸다.
    Thwack,
    /// 박자에 맞춘 평타(2026-11-07): 맑은 종 '팅' — 스태미나를 쓰지 않았다는 신호.
    /// 잇달아 맞추면 한 음씩 오른다(0076, KB 오르는 종소리 — nail 0180): Beat → Beat2 → Beat3.
    Beat,
    Beat2,
    Beat3,
    /// 지연 공격이 풀린다(0128): 짧게 들이쉬는 바람 + 낮은 딸깍 — 이 뒤 0.22초에 맞는다.
    TeleRelease,
    /// 튜토리얼의 걸음이 넘어간다(0171): 낮고 부드러운 두 음 — 박자의 '팅'(높다)·사는 소리와 다르게, 무언가 떠오르듯.
    Recall,
    /// 종소리의 길 안내(0171): 땅 밑의 큰 종 한 번 — 환경음의 먼 종보다 가깝고 낮다. 문을 찾는 동안 가끔. 0303부터 녹음(교회 종의
    /// 마지막 한 번과 그 꼬리 — 0296 142-4a "녹음된 종으로").
    Knell,
    /// 껍질 받기(0185 — 이끼 덮인 문지기가 웅크린다): 돌이 갈리며 닫히는 낮은 소리 + 끝의 둔한 탁. 예고가 아니다(치지 않는다).
    Shell,
    /// 급소(0277 → 0284 — 쌍단검): 날이 급소에 베어 드는 소리 — 가르는 '슉' → 박히는 낮은 '푹' + 살결, 위에 작은 반짝임 하나.
    /// 쇳빛 울림은 없다(0277의 높은 '칭'은 패링 · 튕김처럼 "막힌" 소리로 들렸다 — 사장 판정 p-dagger).
    Sneak,
    /// 분노가 가득(0277 — 대검): 낮게 차오르는 숨(걸러 낸 숨소리가 부풀고 밑에 낮은 웅이 오른다) — 한 번, 0.55초.
    Fury,
    /// 걸어 당김(0277 — 낫): 덩굴이 감겨 끌리는 소리 — 내려가는 휘익(채찍처럼) + 끝의 둔한 덜컥.
    Pull,
    /// 강공격이 다 모였다(0278 — 빠진 소리): 짧게 위로 미끄러져 맑게 서는 '찡' — 지금 떼면 센 것이 나간다는 박자 신호. 박자의 종(0.32초)·
    /// 패링(0.5초)보다 짧고, 급소의 '칭'보다 낮다. 크기는 패링 아래.
    Charged,
    /// 문지기가 2단계로 깨어난다(0278 — 빠진 소리): 낮게 부풀어 오르는 으르렁(톱니 55 → 82Hz + 걸러 낸 숨) 1초 — 깨어남(2초 땅울림)보다
    /// 짧고 높게, 겹이 300Hz 위에도 있어 폰에서도 들린다.
    Rouse,
    /// 적이 벽에 부딪힌다(0278 — 빠진 소리): 둔한 쿵(90 → 48Hz) + 부딪히는 순간의 흙 부서짐 — 맞힘 둘째 층의 '둥'보다 무겁고 길다.
    Slam,
    /// 수류탄을 던진다(0278 — 빠진 소리): 가볍게 도는 휘익 — 걸러 낸 바람이 초당 22번 끊겨 돈다(휘두름의 한 줄기 바람과 갈린다).
    Throw,
    /// 흡수로 체력이 돌아온다 · 흡수 타입이 문다(0278 합성 → 0317 녹음 — qubodup Energy Drain의 앞 0.7초): 자주 나므로 `DRAIN_GAP`초에
    /// 한 번만.
    Drain,
    /// 고인 물을 걷는 한 걸음(0301): 작은 찰박 — 걸러 낸 물소리 한 줌 + 떨어지는 '폴'. 걸음마다 나므로 작고 짧게(0.18초).
    Wade,
    /// 고인 물에 내려앉는다(0301 — 구르기의 끝 · 착지): 첨벙 — 밝은 터짐이 낮은 물소리로 잦아들고 물방울 셋이 뒤따른다(0.55초).
    Splash,
    // ---- 0303 녹음 소리(둘째 듣기) — 어느 사건이 무엇을 내는지는 `app/cue.rs`.
    /// 활 · 쇠뇌의 탄이 날아간다(USC 화살 셋).
    Arrow,
    /// 활 · 쇠뇌를 든 손의 맞힘: 나무에 박히는 둔한 탁.
    ArrowHit,
    /// 날붙이(한손검 · 창 · 단검 · 대검 · 낫)를 든 손의 맞힘: 찌름 · 벰 여섯.
    BladeHit,
    /// 마법탄(CC-BY ViRiX).
    Magic,
    /// 저주탄(CC-BY leohpaz — 어두운 바람).
    Curse,
    /// 가시 씨앗을 던진다(CC-BY leohpaz — 흙).
    Seed,
    /// 신성한 빛을 부른다(CC-BY leohpaz — 모이는 빛).
    Light,
    /// 신성한 빛이 꽂힌다(CC-BY spookymodem).
    Smite,
    /// 되찾는 생기(Spring Spring).
    Mend,
    /// 얼어붙음: 금 가는 얼음 셋.
    Frost,
    /// 서리를 부른다(눈발 · 눈보라).
    IceCast,
    /// 서리가 무는 순간(놓인 눈발의 타 · 눈발의 판정).
    IceSnap,
    /// 언 것이 깨진다: 유리 깨짐.
    Shatter,
    /// 뿌리가 깨고 솟는다: 나무 갈라짐 셋.
    Root,
    /// 땅을 친다: 부서짐 넷.
    Earth,
    /// 땅이 무너진다: 흙과 돌 둘(땅울림 · 땅 내려찍기).
    Rubble,
    /// 광차가 떠난다: 굴러가는 수레 셋.
    Cart,
    /// 큰 기술 큰 종: 한 시 종.
    Bell,
    /// 울림: 짧은 타종 셋.
    Toll,
    // ---- 0317 녹음 소리(첫 듣기 0296의 "좋다" 가운데 짓지 않았던 것).
    /// 뭉툭한 것(망치 · 지팡이 · 완드 · 맨손 · 빈손)을 든 손의 맞힘: 주먹 다섯 · 판지를 친 탁 하나.
    BluntHit,
    /// 무거운 무기(대검 · 망치)의 휘두름: 무거운 휙 둘(`Swing`은 가벼운 휙 셋).
    SwingHeavy,
    /// 불이 붙는다(화상 · 불길 · 불티): 확 붙는 불(themightyglider Catching fire). 잔불 줍기(`Ember`)와 갈랐다.
    Fire,
    /// 불을 댕긴다(불씨 스킬의 시동): 불꽃 점화(qubodup Flare ignition).
    Ignite,
    // ---- 0318 녹음 소리(셋째 듣기 — 합성 · 빌려 쓰던 소리를 바꾼다).
    /// 딱 맞춰 떼기: 쇠를 친 맑은 '팅' 둘(박자의 가장 높은 종을 빌려 쓰던 것).
    Ping,
    /// 큰 기술 게이지가 가득 · 몰아치기가 시작: 칼을 뽑는 '스릉'(가장 높은 종을 빌려 쓰던 것).
    Ready,
    /// 창 · 던진 것이 손에 돌아온다: 가죽 · 나무 · 쇠의 탁 둘(낮은 종을 빌려 쓰던 것).
    Catch,
    /// 던진 것이 돌아선다: 부메랑이 지나가는 바람(휘두름을 빌려 쓰던 것).
    Boomerang,
    /// 방패가 튄다: 쇠의 '쨍' 둘 · 탄이 튀는 '퓽' 둘(낮은 종을 빌려 쓰던 것).
    Bounce,
    /// 되울림을 두른다: 싱잉볼의 긴 울음(4초 — 낮은 종을 빌려 쓰던 것).
    EchoHum,
    /// 되울림이 돌려준다 · 되울림의 판정: 울리는 파동 둘(가운데 종을 빌려 쓰던 것).
    EchoRing,
    /// 기도하는 손 · 치른 값의 마지막 울림: 징(가운데 · 낮은 종을 빌려 쓰던 것).
    Gong,
    /// 끊는 말을 연다: 거꾸로 돌린 속삭임(뜻을 알아들을 수 없게 — 가운데 종을 빌려 쓰던 것).
    Word,
    /// 재기의 판정: 들이쉬고 내쉬는 숨(가운데 종을 빌려 쓰던 것).
    Breath,
    /// 사슬이 끊긴다: 쇠가 부서지는 한 방 + 쏟아지는 사슬(깨어남의 땅울림을 빌려 쓰던 것).
    Unchain,
    /// 큰 기술의 시동: 잦아들어 멈추는 잡음(세계가 멈춘다 — 깨어남을 빌려 쓰던 것).
    UltStart,
    /// 시드는 그늘을 부른다: 유령 바람(깨어남을 빌려 쓰던 것).
    Shade,
    /// 그늘이 문다 · 그늘의 틈 고동: 순간이동 '슝'(깨어남 · 불을 빌려 쓰던 것).
    ShadeHit,
    /// 광차가 떠나기 1초 전(가까울 때만): 바퀴가 철로를 딸깍 · 서는 쇳소리 넷(돌진 예고의 휘파람을 빌려 쓰던 것).
    CartWarn,
    /// 깨진 종지기가 종을 휘두르거나 땅을 친다 · 종을 끌고 돌진 · 던진 종이 떨어진다: 삐걱이는 쇠종 둘(전에는 종 소리가 없었다).
    CrackedBell,
    // ---- 0319: 첫 듣기(0296)의 "좋다" 가운데 남은 것.
    /// 발소리 — 지역의 바닥마다(`StageDef::steps`, 렌더의 걸음 시계가 발을 딛는 때 — `gait::footfalls`): 돌(성소 · 작업층).
    StepStone,
    /// 발소리: 흙(떠난 마을).
    StepEarth,
    /// 발소리: 낙엽(이름 없는 숲).
    StepLeaves,
    /// 발소리: 이끼 · 모래(잔뿌리의 정원).
    StepMoss,
    /// 마른 땅에 내려앉는다(내려찍기는 제 소리 — 물이면 첨벙): 둔한 착지 + 그 바닥의 발소리.
    Land,
    /// 적이 쓰러질 때의 목소리(옛 쓰러짐 위에 한 겹): 나무 · 뿌리의 몸(잔재 · 꼬투리) — 마른 나무가 꺾인다.
    VoiceWood,
    /// 짐승(가시짐승 · 등딱지짐승 · 사슴 · 이끼먹이)의 마지막 소리.
    VoiceBeast,
    /// 재활동체(되풀이꾼 · 등짐꾼)의 낮은 괴물 소리.
    VoiceRisen,
    /// 문지기가 깨어난다: 깊은 포효(땅울림 위에 — 필드 보스 사슴은 땅울림만).
    Roar,
    /// 장치를 당긴다: 쇠 걸쇠.
    Lever,
    /// 장치를 당겨 문이 열린다: 돌문이 밀린다(상자 소리를 빌려 쓰던 것 — 같은 틱에 걸쇠 `Lever`).
    StoneDoor,
    /// 상자가 열린다: 자물쇠(얻는 소리 `Chest`를 빌려 쓰던 것).
    ChestOpen,
    /// 무기를 바꿔 든다: 칼을 뽑는 소리 둘(메뉴의 확인을 빌려 쓰던 것).
    Swap,
    /// 레벨을 올린다(화로의 "올리기"): 짧은 오름 가락(사는 소리를 빌려 쓰던 것).
    LevelUp,
    /// 기술을 배운다 · 올린다: 짧은 반짝임(사는 소리를 빌려 쓰던 것).
    Learn,
    /// 적의 타가 곁의 땅에 떨어진다(0357 — 맞든 안 맞든, 잡몹 · 종 없는 문지기): 둔한 '둥'(70 → 42Hz) + 흙이 튀는 짧은 '퍽'.
    /// 벽 쿵(`Slam`)보다 짧고 가볍다 — 떼가 치면 자주 나므로 작게(합성, 라이선스 없음).
    Blow,
    /// 겹치는 박(0405)의 둘째 타: 짧고 높은 메아리 — 박자의 종보다 한 단 높은 음이 똑, 곧바로 작게 한 번 더(합성).
    BeatEcho,
    /// 비운 자리(0405)가 터진다: 낮은 터짐 — 부풀지 않고 바로 터져 떨어지는 몸 + 흩어지는 바람(합성).
    VacantBurst,
}

/// 잇단 박자 수(1부터) → 종소리(셋째부터는 가장 높은 것).
pub fn beat_id(chain: u32) -> Id {
    match chain {
        0 | 1 => Id::Beat,
        2 => Id::Beat2,
        _ => Id::Beat3,
    }
}

/// 0303 녹음 소리 하나: 네이티브는 ogg, 웹은 mp3(Safari의 ogg는 판마다 다르다 — 0296 곡과 같은 까닭). `assets/sfx/<이름>.<ogg|mp3>`.
#[cfg(not(target_arch = "wasm32"))]
macro_rules! clip {
    ($name:literal) => {
        include_bytes!(concat!("../assets/sfx/", $name, ".ogg"))
    };
}
#[cfg(target_arch = "wasm32")]
macro_rules! clip {
    ($name:literal) => {
        include_bytes!(concat!("../assets/sfx/", $name, ".mp3"))
    };
}

/// 파일 소리 표: (소리, 이름 — 파일 `<이름>_<n>`, 변형들, 크기). 0303의 녹음은 가장 큰 50ms가 맞힘(`enemy_hit`)과 같게 만들었다 —
/// 크기 칸은 "맞힘(0.6)보다 얼마나"로 읽는다.
const FILES: &[(Id, &str, &[&[u8]], f32)] = &[
    // 0317: 휘두름 = 가벼운 휙 셋(artisticdude Swishes — 옛 `swing_0.wav`(같은 작가의 RPG Sound Pack)를 바꿨다). 만든 크기가
    // 맞힘보다 4.4dB 작다 — 0.38이면 옛 휘두름(0.45)과 같은 크기로 들린다.
    (
        Id::Swing,
        "swing",
        &[clip!("swing_0"), clip!("swing_1"), clip!("swing_2")],
        0.38,
    ),
    // 무거운 휙은 맞힘보다 1.3dB 작다 — 가벼운 것보다 1dB 크게 들리게.
    (
        Id::SwingHeavy,
        "swing_heavy",
        &[clip!("swing_heavy_0"), clip!("swing_heavy_1")],
        0.3,
    ),
    (
        Id::Hit,
        "enemy_hit",
        &[
            include_bytes!("../assets/sfx/enemy_hit_0.wav"),
            include_bytes!("../assets/sfx/enemy_hit_1.wav"),
        ],
        0.6,
    ),
    (
        Id::Die,
        "enemy_die",
        &[
            include_bytes!("../assets/sfx/enemy_die_0.wav"),
            include_bytes!("../assets/sfx/enemy_die_1.wav"),
            include_bytes!("../assets/sfx/enemy_die_2.wav"),
        ],
        0.6,
    ),
    (
        Id::Hurt,
        "hurt",
        &[
            include_bytes!("../assets/sfx/hurt_0.wav"),
            include_bytes!("../assets/sfx/hurt_1.wav"),
        ],
        0.8,
    ),
    (
        Id::Dodge,
        "dodge",
        &[include_bytes!("../assets/sfx/dodge_0.wav")],
        0.4,
    ),
    // 0319: 줍기 · UI 넷은 녹음(Joth · Robin Lamb · MouseBYTE)으로 — 크기 칸은 옛 WAV와 같은 크기로 들리게(바꾼 소리마다 옛 것의 크기를
    // 재어 맞췄다, 0319 4절). 줍기는 옛 것과 같은 크기.
    (Id::Ember, "pickup", &[clip!("pickup_0")], 0.2),
    (
        Id::Chest,
        "chest",
        &[include_bytes!("../assets/sfx/chest_0.wav")],
        0.7,
    ),
    (
        Id::Buy,
        "buy",
        &[include_bytes!("../assets/sfx/buy_0.wav")],
        0.6,
    ),
    (Id::Deny, "deny", &[clip!("deny_0")], 0.3),
    // 고르기는 자주 난다 — 짧은 딸깍 둘을 번갈아.
    (
        Id::UiMove,
        "ui_move",
        &[clip!("ui_move_0"), clip!("ui_move_1")],
        0.28,
    ),
    // 확인은 옛 것(0.28초)보다 길어(0.5초) 1dB쯤 작게.
    (Id::UiConfirm, "ui_confirm", &[clip!("ui_confirm_0")], 0.42),
    (Id::UiBack, "ui_back", &[clip!("ui_back_0")], 0.17),
    // ---- 0303 녹음 소리(둘째 듣기).
    // 탄은 휘두름(0.45)보다 조금 작게 — 떼를 쏘면 잇달아 난다.
    (
        Id::Arrow,
        "arrow",
        &[clip!("arrow_0"), clip!("arrow_1"), clip!("arrow_2")],
        0.35,
    ),
    // 맞힘의 둘(날 · 화살)은 옛 맞힘(0.6)과 같은 크기로 들리게(만든 크기가 맞힘보다 1~2dB 작다).
    (Id::ArrowHit, "arrow_hit", &[clip!("arrow_hit_0")], 0.65),
    (
        Id::BladeHit,
        "blade_hit",
        &[
            clip!("blade_hit_0"),
            clip!("blade_hit_1"),
            clip!("blade_hit_2"),
            clip!("blade_hit_3"),
            clip!("blade_hit_4"),
            clip!("blade_hit_5"),
        ],
        0.75,
    ),
    // 0317: 뭉툭한 맞힘은 맞힘보다 2.3dB 작게 만들어졌다 — 옛 맞힘(0.6)과 같은 크기로 들리게.
    (
        Id::BluntHit,
        "blunt_hit",
        &[
            clip!("blunt_hit_0"),
            clip!("blunt_hit_1"),
            clip!("blunt_hit_2"),
            clip!("blunt_hit_3"),
            clip!("blunt_hit_4"),
            clip!("blunt_hit_5"),
        ],
        0.8,
    ),
    // 마법(CC-BY): 시전은 휘두름 언저리, 꽂힘은 맞힘만큼.
    (Id::Magic, "magic", &[clip!("magic_0")], 0.35),
    (Id::Curse, "curse", &[clip!("curse_0")], 0.4),
    (Id::Seed, "seed", &[clip!("seed_0")], 0.4),
    (Id::Light, "light", &[clip!("light_0")], 0.35),
    (Id::Smite, "smite", &[clip!("smite_0")], 0.6),
    // 회복: 한 모금(0.4)보다 조금 크게 · 쉼은 옛 합성 쉼과 같게.
    // 0318: 탄산수의 보글거림(I-4)이 번갈아 난다 — 뾰족해 맞힘보다 5.5dB 작게 만들어졌고 옛 생기도 그 크기로 맞췄다. 0.8이면 0303의
    // 생기(0.45)와 같은 크기로 들린다.
    (Id::Mend, "mend", &[clip!("mend_0"), clip!("mend_1")], 0.8),
    (Id::Rest, "rest", &[clip!("rest_0")], 0.55),
    // 얼음: 금 · 서리는 뾰족해 맞힘의 크기까지 올리지 못했다(리미터 6dB에서 멈춤 — 맞힘보다 11dB 작다) — 크기 칸을 끝까지.
    (
        Id::Frost,
        "frost",
        &[
            clip!("frost_0"),
            clip!("frost_1"),
            clip!("frost_2"),
            clip!("frost_3"),
        ],
        1.0,
    ),
    (Id::IceCast, "ice_cast", &[clip!("ice_cast_0")], 0.7),
    (Id::IceSnap, "ice_snap", &[clip!("ice_snap_0")], 0.8),
    // 0318: 도자기 둘 · 둔한 유리판이 유리 깨짐과 번갈아 난다(넷 다 맞힘보다 1.2dB 작게 — 0303과 같은 크기).
    (
        Id::Shatter,
        "shatter",
        &[
            clip!("shatter_0"),
            clip!("shatter_1"),
            clip!("shatter_2"),
            clip!("shatter_3"),
        ],
        0.6,
    ),
    // 뿌리 · 흙: 뿌리는 떼에서 틱마다 겹치므로 맞힘보다 작게, 땅은 맞힘만큼.
    (
        Id::Root,
        "root",
        &[clip!("root_0"), clip!("root_1"), clip!("root_2")],
        0.5,
    ),
    (
        Id::Earth,
        "earth",
        &[
            clip!("earth_0"),
            clip!("earth_1"),
            clip!("earth_2"),
            clip!("earth_3"),
        ],
        0.6,
    ),
    (
        Id::Rubble,
        "rubble",
        &[clip!("rubble_0"), clip!("rubble_1")],
        0.6,
    ),
    // 광차: 가까울 때만(`cue::NEAR_SOUND`).
    (
        Id::Cart,
        "cart",
        &[clip!("cart_0"), clip!("cart_1"), clip!("cart_2")],
        0.5,
    ),
    // 종: 길 안내는 들려야 한다(0175 — 옛 합성 0.95), 큰 종 · 울림은 그 아래.
    (Id::Knell, "knell", &[clip!("knell_0")], 0.85),
    (Id::Bell, "bell", &[clip!("bell_0")], 0.7),
    (
        Id::Toll,
        "toll",
        &[clip!("toll_0"), clip!("toll_1"), clip!("toll_2")],
        0.5,
    ),
    // 0317 불 · 흡수: 불은 맞힘 위에 겹쳐 나므로 맞힘보다 작게(불 −1.9dB · 댕김 −2.7dB로 만들어졌다), 흡수는 떼에서 잦으므로 옛 합성
    // 흡수(0.3)만큼 작게.
    (Id::Fire, "fire", &[clip!("fire_0")], 0.45),
    (Id::Ignite, "ignite", &[clip!("ignite_0")], 0.45),
    (Id::Drain, "drain", &[clip!("drain_0")], 0.3),
    // ---- 0318 셋째 듣기. 크기는 "맞힘(0.6)보다 몇 dB"로 적는다(만든 크기 + 이 칸).
    // 딱 맞춤은 큰 순간이라 맞힘 바로 아래(−1.6dB), 가득 · 몰아치기의 '스릉'은 신호라 그 아래(−2.5dB).
    (Id::Ping, "ping", &[clip!("ping_0"), clip!("ping_1")], 0.5),
    (Id::Ready, "ready", &[clip!("ready_0")], 0.45),
    // 손에 돌아옴 · 돌아섬은 조용히(옛 낮은 종처럼 — 맞힘보다 6~7dB 작게).
    (
        Id::Catch,
        "catch",
        &[clip!("catch_0"), clip!("catch_1")],
        0.3,
    ),
    (Id::Boomerang, "boomerang", &[clip!("boomerang_0")], 0.3),
    // 방패의 튐은 적 사이를 잇달아 튀므로 맞힘보다 4.6dB 작게(만든 크기가 −2.1dB — 쇠의 '쨍'이 뾰족하다).
    (
        Id::Bounce,
        "bounce",
        &[
            clip!("bounce_0"),
            clip!("bounce_1"),
            clip!("bounce_2"),
            clip!("bounce_3"),
        ],
        0.45,
    ),
    // 되울림: 4초 두르는 울음은 싸움 밑에 깔리므로 작게(−4.7dB), 돌려주는 파동은 그보다 조금 크게(−4dB).
    (Id::EchoHum, "echo_hum", &[clip!("echo_hum_0")], 0.35),
    (
        Id::EchoRing,
        "echo_ring",
        &[clip!("echo_ring_0"), clip!("echo_ring_1")],
        0.45,
    ),
    (Id::Gong, "gong", &[clip!("gong_0")], 0.45),
    // 숨 · 말은 몸 가까이의 소리 — 휘두름 언저리.
    (Id::Word, "word", &[clip!("word_0")], 0.4),
    (Id::Breath, "breath", &[clip!("breath_0")], 0.4),
    // 사슬이 끊김 · 큰 기술의 시동은 옛 깨어남(합성 0.7)만큼 큰 순간.
    (Id::Unchain, "unchain", &[clip!("unchain_0")], 0.7),
    (Id::UltStart, "ult_start", &[clip!("ult_start_0")], 0.6),
    // 그늘: 바람은 2초 깔리므로 작게, 무는 '슝'은 틈이 고동칠 때마다 나므로 휘두름 언저리.
    (Id::Shade, "shade", &[clip!("shade_0")], 0.4),
    (Id::ShadeHit, "shade_hit", &[clip!("shade_hit_0")], 0.4),
    // 광차의 예고: 떠나는 수레(0.5)와 같은 칸 — 가까울 때만(`cue::NEAR_SOUND`).
    (
        Id::CartWarn,
        "cart_warn",
        &[
            clip!("cart_warn_0"),
            clip!("cart_warn_1"),
            clip!("cart_warn_2"),
            clip!("cart_warn_3"),
        ],
        0.5,
    ),
    // 종지기의 종은 문지기의 큰 타 — 맞힘만큼.
    (
        Id::CrackedBell,
        "cracked_bell",
        &[clip!("cracked_bell_0"), clip!("cracked_bell_1")],
        0.6,
    ),
    // ---- 0319. 발소리는 맞힘보다 18dB쯤 작게(바닥마다 만든 크기가 달라 크기 칸으로 맞췄다) — 걷는 내내 나니 싸움 소리를 덮지 않게.
    (
        Id::StepStone,
        "step_stone",
        &[
            clip!("step_stone_0"),
            clip!("step_stone_1"),
            clip!("step_stone_2"),
            clip!("step_stone_3"),
        ],
        0.13,
    ),
    (
        Id::StepEarth,
        "step_earth",
        &[
            clip!("step_earth_0"),
            clip!("step_earth_1"),
            clip!("step_earth_2"),
            clip!("step_earth_3"),
        ],
        0.17,
    ),
    (
        Id::StepLeaves,
        "step_leaves",
        &[
            clip!("step_leaves_0"),
            clip!("step_leaves_1"),
            clip!("step_leaves_2"),
        ],
        0.17,
    ),
    (
        Id::StepMoss,
        "step_moss",
        &[
            clip!("step_moss_0"),
            clip!("step_moss_1"),
            clip!("step_moss_2"),
        ],
        0.22,
    ),
    // 착지는 맞힘보다 10dB쯤 작게(그 바닥의 발소리가 같이 난다).
    (Id::Land, "land", &[clip!("land_0")], 0.3),
    // 쓰러질 때의 목소리는 옛 쓰러짐(0.6 — 맞힘보다 2dB 작다)보다 조금 작게 — 몸이 먼저, 목소리가 그 위에.
    (
        Id::VoiceWood,
        "voice_wood",
        &[
            clip!("voice_wood_0"),
            clip!("voice_wood_1"),
            clip!("voice_wood_2"),
        ],
        0.42,
    ),
    (
        Id::VoiceBeast,
        "voice_beast",
        &[
            clip!("voice_beast_0"),
            clip!("voice_beast_1"),
            clip!("voice_beast_2"),
        ],
        0.38,
    ),
    (
        Id::VoiceRisen,
        "voice_risen",
        &[
            clip!("voice_risen_0"),
            clip!("voice_risen_1"),
            clip!("voice_risen_2"),
        ],
        0.5,
    ),
    // 포효는 맞힘만큼(깨어남의 땅울림 0.7과 함께).
    (Id::Roar, "roar", &[clip!("roar_0")], 0.8),
    (Id::Lever, "lever", &[clip!("lever_0")], 0.47),
    // 돌문 · 상자는 옛 상자 소리(0.7)와 같은 크기로.
    (Id::StoneDoor, "stone_door", &[clip!("stone_door_0")], 0.57),
    (Id::ChestOpen, "chest_open", &[clip!("chest_open_0")], 0.76),
    // 무기 바꾸기는 싸움 가운데에도 난다 — 맞힘보다 6dB 작게.
    (Id::Swap, "swap", &[clip!("swap_0"), clip!("swap_1")], 0.31),
    // 레벨 · 배움은 옛 사는 소리(0.6)와 같은 크기로.
    (Id::LevelUp, "level_up", &[clip!("level_up_0")], 0.32),
    (Id::Learn, "learn", &[clip!("learn_0")], 0.31),
];

/// 합성 소리의 크기.
fn synth_gain(id: Id) -> f32 {
    match id {
        Id::Parry => 0.55,
        Id::TeleFan | Id::TeleRing => 0.5,
        Id::TeleLane => 0.4,
        Id::TeleDisk => 0.3,
        Id::TeleRelease => 0.5,
        Id::Wake => 0.7,
        Id::Gulp => 0.4,
        Id::Thwack => 0.5,
        // 휘두르는 소리(0.45)와 같은 틱에 나도 묻히지 않게(0076 — 0.35는 안 들렸다).
        Id::Beat | Id::Beat2 | Id::Beat3 => 0.6,
        Id::Recall => 0.4,
        Id::Shell => 0.6,
        // 0284: 같은 틱의 맞힘(파일 0.6 + 둘째 층 0.5) 위로 들리게 — 처음 0.12초의 크기가 맞힘의 것보다 크다(시험).
        Id::Sneak => 0.9,
        Id::Fury => 0.55,
        Id::Pull => 0.45,
        // 0278: 다 모임은 박자 신호라 들려야 하지만 패링(0.55)보다 작게 · 2단계는 깨어남(0.7) 아래 · 벽 쿵은 맞힘 둘째 층과 같게 ·
        // 던짐은 휘두름(0.45) 아래 · 흡수는 자주 나므로 한 모금(0.4) 아래.
        Id::Charged => 0.42,
        Id::Rouse => 0.6,
        Id::Slam => 0.5,
        Id::Throw => 0.35,
        // 0357: 적의 타는 맞힘(0.6)·벽 쿵(0.5) 아래 — 떼에서 겹쳐도 방랑자의 소리를 덮지 않게.
        Id::Blow => 0.3,
        // 0405: 메아리는 평타마다 날 수 있어 박자의 종(0.6)의 절반 — 맞힘(0.6)이 위에 있다. 터짐은 회피에 한 번이라 맞힘만큼.
        Id::BeatEcho => 0.3,
        Id::VacantBurst => 0.6,
        // 0301: 걸음마다의 찰박은 휘두름(0.45)의 반 아래 · 첨벙은 흡수보다 크고 휘두름 아래.
        Id::Wade => 0.2,
        Id::Splash => 0.4,
        _ => 0.5,
    }
}

const SYNTHS: [Id; 26] = [
    Id::BeatEcho,
    Id::VacantBurst,
    Id::Blow,
    Id::Wade,
    Id::Splash,
    Id::Charged,
    Id::Rouse,
    Id::Slam,
    Id::Throw,
    Id::Sneak,
    Id::Fury,
    Id::Pull,
    Id::Shell,
    Id::Recall,
    Id::TeleRelease,
    Id::Thwack,
    Id::Beat,
    Id::Beat2,
    Id::Beat3,
    Id::Parry,
    Id::TeleFan,
    Id::TeleLane,
    Id::TeleRing,
    Id::TeleDisk,
    Id::Wake,
    Id::Gulp,
];

/// 환경음 크기(설정에 곱한다).
const AMBIENCE_GAIN: f32 = 0.35;

pub struct Sfx {
    files: Vec<(Id, Vec<Sound>, f32)>,
    synths: Vec<(Id, Sound)>,
    ambience: Option<Sound>,
    ambience_on: Cell<bool>,
    /// 설정의 크기 0..1.
    volume: Cell<f32>,
    last: RefCell<Vec<(Id, f64, usize)>>,
    /// 지금까지 낸 소리 수(앱의 메뉴 소리가 겹치지 않게 본다).
    played: Cell<u32>,
}

/// 여럿을 한꺼번에 기다린다 — 돌려주는 차례는 맡긴 차례 그대로. 다 끝난 것은 다시 건드리지 않는다.
async fn all<F: std::future::Future>(futs: Vec<F>) -> Vec<F::Output> {
    use std::task::Poll;
    let mut futs: Vec<_> = futs.into_iter().map(Box::pin).collect();
    let mut out: Vec<Option<F::Output>> = futs.iter().map(|_| None).collect();
    std::future::poll_fn(|cx| {
        let mut waiting = false;
        for (f, o) in futs.iter_mut().zip(out.iter_mut()) {
            if o.is_none() {
                match f.as_mut().poll(cx) {
                    Poll::Ready(v) => *o = Some(v),
                    Poll::Pending => waiting = true,
                }
            }
        }
        if waiting {
            Poll::Pending
        } else {
            Poll::Ready(())
        }
    })
    .await;
    out.into_iter().flatten().collect()
}

impl Sfx {
    /// 모두 올린다(웹은 브라우저가 뒤에서 푼다). **한꺼번에 맡긴다**(`all`): 웹의 `load_sound_from_bytes`는 브라우저가 다 풀 때까지 프레임을
    /// 넘기며 기다려서, 하나씩 기다리면 소리 수만큼 프레임이 든다(160개 = 60Hz에서 2.6초 — 기기가 빨라도 줄지 않는다, 로딩 막대가 끝에서 섰다).
    pub async fn load() -> Sfx {
        let made: Vec<Vec<u8>> = SYNTHS.iter().map(|id| wav_bytes(&synth(*id))).collect();
        let hum = wav_bytes(&ambience());
        let mut jobs: Vec<&[u8]> = Vec::new();
        for (_, _, variants, _) in FILES {
            jobs.extend(variants.iter().copied());
        }
        jobs.extend(made.iter().map(Vec::as_slice));
        jobs.push(&hum);
        let mut done = all(jobs.into_iter().map(load_sound_from_bytes).collect())
            .await
            .into_iter();
        // 맡긴 차례 그대로 돌려받는다: 파일(갈래마다) → 합성 → 바탕 소리.
        let mut files = Vec::new();
        for (id, _, variants, gain) in FILES {
            let v = done
                .by_ref()
                .take(variants.len())
                .filter_map(Result::ok)
                .collect();
            files.push((*id, v, *gain));
        }
        let mut synths = Vec::new();
        for id in SYNTHS {
            if let Some(Ok(s)) = done.next() {
                synths.push((id, s));
            }
        }
        let ambience = done.next().and_then(Result::ok);
        Sfx {
            files,
            synths,
            ambience,
            ambience_on: Cell::new(false),
            volume: Cell::new(0.8),
            last: RefCell::new(Vec::new()),
            played: Cell::new(0),
        }
    }

    pub fn set_volume(&self, v: f32) {
        self.volume.set(v.clamp(0.0, 1.0));
        // 환경음은 고리라 크기를 다시 맞추려면 다시 튼다.
        if self.ambience_on.get() {
            self.ambience(false);
            self.ambience(true);
        }
    }

    pub fn played(&self) -> u32 {
        self.played.get()
    }

    pub fn play(&self, id: Id) {
        self.played.set(self.played.get().wrapping_add(1));
        let vol = self.volume.get();
        if vol <= 0.0 {
            return;
        }
        let now = macroquad::time::get_time();
        let mut last = self.last.borrow_mut();
        let prev = last.iter().position(|(k, _, _)| *k == id);
        if let Some(i) = prev {
            if now - last[i].1 < same_gap(id) {
                return;
            }
        }
        let (sound, gain, pick) =
            if let Some((_, v, g)) = self.files.iter().find(|(k, _, _)| *k == id) {
                if v.is_empty() {
                    return;
                }
                // 바로 전과 다른 변형.
                let pick = prev.map_or(0, |i| (last[i].2 + 1) % v.len());
                (&v[pick], *g, pick)
            } else if let Some((_, s)) = self.synths.iter().find(|(k, _)| *k == id) {
                (s, synth_gain(id), 0)
            } else {
                return;
            };
        match prev {
            Some(i) => last[i] = (id, now, pick),
            None => last.push((id, now, pick)),
        }
        play_sound(
            sound,
            PlaySoundParams {
                looped: false,
                volume: MASTER * vol * gain,
            },
        );
    }

    /// 성소 환경음을 켜고 끈다(고리).
    pub fn ambience(&self, on: bool) {
        let Some(s) = &self.ambience else { return };
        if on == self.ambience_on.get() {
            return;
        }
        self.ambience_on.set(on);
        if on && self.volume.get() > 0.0 {
            play_sound(
                s,
                PlaySoundParams {
                    looped: true,
                    volume: MASTER * self.volume.get() * AMBIENCE_GAIN,
                },
            );
        } else {
            stop_sound(s);
        }
    }
}

// ---------- 합성(순수 함수 — 시험은 여기서) ----------

fn rng(state: &mut u32) -> f32 {
    *state ^= *state << 13;
    *state ^= *state >> 17;
    *state ^= *state << 5;
    (*state as f32 / u32::MAX as f32) * 2.0 - 1.0
}

/// 소리 하나의 표본(−1..1 → i16, 봉우리 −1dBFS로 맞춘다).
fn normalize(v: &[f32]) -> Vec<i16> {
    let peak = v.iter().fold(0.0f32, |m, x| m.max(x.abs())).max(1e-6);
    let k = 0.89 / peak;
    v.iter().map(|x| (x * k * 32767.0) as i16).collect()
}

fn len(secs: f32) -> usize {
    (secs * SR as f32) as usize
}

/// 합성 소리(파일이 아닌 것).
pub fn synth(id: Id) -> Vec<i16> {
    use std::f32::consts::TAU;
    let mut seed = 0x9E37_79B9u32 ^ id as u32;
    let v: Vec<f32> = match id {
        // 패링: 맑은 쇳소리 — 어긋난 배음 셋이 빠르게 사라지고, 처음 5ms 쇠 긁힘.
        Id::Parry => (0..len(0.5))
            .map(|i| {
                let t = i as f32 / SR as f32;
                let e = (-t * 9.0).exp_d();
                let ring = (TAU * 1320.0 * t).sin_d()
                    + 0.6 * (TAU * 2051.0 * t).sin_d()
                    + 0.35 * (TAU * 3170.0 * t).sin_d();
                let scrape = if t < 0.005 { rng(&mut seed) * 0.8 } else { 0.0 };
                ring * e + scrape
            })
            .collect(),
        // 부채꼴: 낮게 부풀어 오른다(90 → 140Hz, 크기가 커지다 끊긴다).
        Id::TeleFan => {
            let n = len(0.45);
            let mut ph = 0.0f32;
            (0..n)
                .map(|i| {
                    let k = i as f32 / n as f32;
                    ph += (90.0 + 50.0 * k) / SR as f32;
                    let saw = (ph.fract() * 2.0 - 1.0) * 0.6 + (TAU * ph).sin_d() * 0.4;
                    saw * k.powf_d(1.5) * (1.0 - ((k - 0.92) / 0.08).max(0.0))
                })
                .collect()
        }
        // 띠(돌진): 높아지는 휘파람(600 → 1400Hz) + 바람 소음.
        Id::TeleLane => {
            let n = len(0.4);
            let mut ph = 0.0f32;
            (0..n)
                .map(|i| {
                    let k = i as f32 / n as f32;
                    ph += (600.0 + 800.0 * k * k) / SR as f32;
                    ((TAU * ph).sin_d() * 0.7 + rng(&mut seed) * 0.15)
                        * (k * 3.0).min(1.0)
                        * (1.0 - k * 0.3)
                })
                .collect()
        }
        // 고리(파동): 깊게 떨리는 울림(55Hz, 7Hz로 떨림), 길게.
        Id::TeleRing => (0..len(0.9))
            .map(|i| {
                let t = i as f32 / SR as f32;
                let am = 0.6 + 0.4 * (TAU * 7.0 * t).sin_d();
                let body = (TAU * 55.0 * t).sin_d() + 0.5 * (TAU * 110.0 * t).sin_d();
                body * am * (t / 0.15).min(1.0) * (1.0 - t / 0.9)
            })
            .collect(),
        // 지연이 풀린다(0128): 0.12초 들이쉬는 바람(오르는 잡음) + 끝에 낮은 딸깍 — 예고 소리들과 다른 결(숨 → 친다).
        Id::TeleRelease => (0..len(0.18))
            .map(|i| {
                let t = i as f32 / SR as f32;
                let breath = rng(&mut seed)
                    * (t / 0.12).min(1.0).powf_d(2.0)
                    * (1.0 - ((t - 0.12) / 0.06).max(0.0))
                    * 0.7;
                let d = t - 0.12;
                let click = if d < 0.0 {
                    0.0
                } else {
                    (TAU * 180.0 * d).sin_d() * (-d * 70.0).exp_d()
                };
                breath + click
            })
            .collect(),
        // 둘레 원판(잔재): 짧은 나무 딱 두 번.
        Id::TeleDisk => (0..len(0.22))
            .map(|i| {
                let t = i as f32 / SR as f32;
                let tick = |t0: f32| {
                    let d = t - t0;
                    if d < 0.0 {
                        0.0
                    } else {
                        (TAU * 520.0 * d).sin_d() * (-d * 60.0).exp_d()
                    }
                };
                tick(0.0) + 0.8 * tick(0.11)
            })
            .collect(),
        // 문지기 깨어남: 낮은 땅울림(낮은 소음 + 40Hz), 2초.
        Id::Wake => {
            let mut lp = 0.0f32;
            (0..len(2.0))
                .map(|i| {
                    let t = i as f32 / SR as f32;
                    lp += (rng(&mut seed) - lp) * 0.02;
                    let env = (t / 0.6).min(1.0) * (1.0 - (t - 1.4).max(0.0) / 0.6);
                    ((TAU * 40.0 * t).sin_d() * 0.6 + lp * 3.0) * env
                })
                .collect()
        }
        // 등잔 한 모금: 꿀꺽(낮아지는 짧은 사인 둘).
        Id::Gulp => (0..len(0.3))
            .map(|i| {
                let t = i as f32 / SR as f32;
                let g = |t0: f32, f: f32| {
                    let d = t - t0;
                    if d < 0.0 {
                        0.0
                    } else {
                        (TAU * (f - 300.0 * d) * d).sin_d() * (-d * 25.0).exp_d()
                    }
                };
                g(0.0, 380.0) + g(0.13, 320.0)
            })
            .collect(),
        // 맞힘 둘째 층: 120 → 70Hz로 떨어지는 둥(80ms) + 처음 4ms 딱(높은 소음).
        Id::Thwack => {
            let mut ph = 0.0f32;
            (0..len(0.12))
                .map(|i| {
                    let t = i as f32 / SR as f32;
                    ph += (120.0 - 400.0 * t).max(70.0) / SR as f32;
                    let thud = (TAU * ph).sin_d() * (-t * 30.0).exp_d();
                    let click = if t < 0.004 {
                        rng(&mut seed) * (1.0 - t / 0.004)
                    } else {
                        0.0
                    };
                    thud * 0.9 + click * 0.8
                })
                .collect()
        }
        // 박자: 종처럼 바탕음 + 2.76배 배음(작은 종의 맑은 겹)이 0.32초에 사라지는 '팅'. 잇달으면 G6 → B6 → D7.
        Id::Beat | Id::Beat2 | Id::Beat3 => {
            let f0 = match id {
                Id::Beat => 1568.0,
                Id::Beat2 => 1976.0,
                _ => 2349.0,
            };
            (0..len(0.32))
                .map(|i| {
                    let t = i as f32 / SR as f32;
                    let e = (-t * 13.0).exp_d();
                    let strike = (-t * 60.0).exp_d();
                    ((TAU * f0 * t).sin_d() + 0.35 * (TAU * f0 * 2.76 * t).sin_d() * strike) * e
                })
                .collect()
        }
        // 껍질: 돌 긁힘(띠 걸러진 잡음 — 작은 스피커에도 들리게 300~900Hz) + 낮은 웅(70Hz)이 0.35초 자라고, 끝에 둔한 탁.
        Id::Shell => {
            let n = len(0.5);
            let (mut lp, mut hp) = (0.0f32, 0.0f32);
            (0..n)
                .map(|i| {
                    let t = i as f32 / SR as f32;
                    let x = rng(&mut seed);
                    lp += (x - lp) * 0.12;
                    hp += (lp - hp) * 0.02;
                    let grind = (lp - hp) * 2.2 * (1.0 + 0.5 * (TAU * 23.0 * t).sin_d());
                    let rise = (t / 0.35).min(1.0);
                    let hum = (TAU * 70.0 * t).sin_d() * 0.5;
                    let body = (grind + hum) * rise * (1.0 - ((t - 0.36) / 0.04).clamp(0.0, 1.0));
                    let d = t - 0.36;
                    let clunk = if d >= 0.0 {
                        ((TAU * 110.0 * d).sin_d() + 0.4 * (TAU * 420.0 * d).sin_d())
                            * (-d * 28.0).exp_d()
                    } else {
                        0.0
                    };
                    body + clunk
                })
                .collect()
        }
        // 떠오름: E5 → A5 두 음이 0.09초 사이로 겹친다(부드러운 시작 — 딱 소리 없이, 0.5초에 사라진다).
        Id::Recall => (0..len(0.55))
            .map(|i| {
                let t = i as f32 / SR as f32;
                let note = |t0: f32, f: f32| {
                    let d = t - t0;
                    if d < 0.0 {
                        0.0
                    } else {
                        ((TAU * f * d).sin_d() + 0.25 * (TAU * f * 2.0 * d).sin_d())
                            * (d / 0.012).min(1.0)
                            * (-d * 7.0).exp_d()
                    }
                };
                note(0.0, 659.3) + 0.9 * note(0.09, 880.0)
            })
            .collect(),
        // 급소(0284 — 사장 "소리는 챙 하는데 막히는듯한 챙"): 쇳소리가 아니라 **베어 드는** 소리. 0~40ms 날이 가르는 '슉'(걸러 낸
        // 잡음 — 띠의 위 끝이 1.8 → 9kHz로 열리며 부풀었다 끊긴다) → 38ms에 날이 박히는 부드러운 '푹'(150 → 62Hz로 떨어지는 몸) +
        // 살결(200~900Hz로 거른 잡음, 짧게) → 그 위에 작은 반짝임 하나(3.1kHz, 몸의 5분의 1 · 25ms 안에 사라진다 — "급소였다"의 표지).
        // 길게 우는 쇳빛 배음은 없다(패링 · 튕김 · 받아냄의 맑은 쇳소리와 갈린다). 0.32초(낮은 몸이 잦아드는 꼬리까지).
        Id::Sneak => {
            let (mut lp, mut hp, mut flo, mut fhi, mut ph) =
                (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
            (0..len(0.32))
                .map(|i| {
                    let t = i as f32 / SR as f32;
                    let x = rng(&mut seed);
                    // 슉: 1차 저역의 문이 열린다(0.25 → 0.75) − 900Hz 아래를 덜어낸 띠.
                    lp += (x - lp) * (0.25 + 0.5 * (t / 0.04).min(1.0));
                    hp += (lp - hp) * 0.12;
                    let swish = (lp - hp)
                        * 2.4
                        * (t / 0.03).min(1.0).powf_d(2.0)
                        * (1.0 - ((t - 0.032) / 0.008).clamp(0.0, 1.0));
                    let d = t - 0.038;
                    let (thud, flesh, glint) = if d >= 0.0 {
                        ph += (62.0 + 88.0 * (-d * 30.0).exp_d()) / SR as f32;
                        flo += (x - flo) * 0.12;
                        fhi += (flo - fhi) * 0.03;
                        (
                            (TAU * ph).sin_d() * (-d * 16.0).exp_d() * (d / 0.002).min(1.0) * 0.8,
                            (flo - fhi) * 4.0 * (-d * 40.0).exp_d(),
                            (TAU * 3100.0 * d).sin_d() * (-d * 120.0).exp_d() * 0.2,
                        )
                    } else {
                        (0.0, 0.0, 0.0)
                    };
                    swish + thud + flesh + glint
                })
                .collect()
        }
        // 분노: 걸러 낸 숨이 0.35초 부풀었다 잦아들고, 밑에서 낮은 웅(65 → 95Hz)이 함께 오른다 — 숨을 몰아쉬는 소리.
        Id::Fury => {
            let n = len(0.55);
            let (mut lp, mut lp2, mut ph) = (0.0f32, 0.0f32, 0.0f32);
            (0..n)
                .map(|i| {
                    let k = i as f32 / n as f32;
                    // 두 번 거른 숨(바람 같은 낮은 잡음 — 쉿 소리가 아니라 몰아쉼).
                    lp += (rng(&mut seed) - lp) * 0.02;
                    lp2 += (lp - lp2) * 0.02;
                    ph += (65.0 + 30.0 * k) / SR as f32;
                    let swell =
                        (k / 0.64).min(1.0).powf_d(1.5) * (1.0 - ((k - 0.64) / 0.36).max(0.0));
                    let growl = ((ph.fract() * 2.0 - 1.0) * 0.5 + (TAU * ph).sin_d() * 0.5) * 0.7;
                    (lp2 * 12.0 + growl) * swell
                })
                .collect()
        }
        // 걸어 당김: 1,100 → 260Hz로 떨어지는 휘익(거친 잡음 섞음, 0.16초) + 0.17초에 둔한 덜컥(120Hz).
        Id::Pull => {
            let n = len(0.3);
            let mut ph = 0.0f32;
            (0..n)
                .map(|i| {
                    let t = i as f32 / SR as f32;
                    let k = (t / 0.16).min(1.0);
                    ph += (1100.0 - 840.0 * k) / SR as f32;
                    let whip = if t < 0.16 {
                        ((TAU * ph).sin_d() * 0.6 + rng(&mut seed) * 0.25)
                            * (t / 0.02).min(1.0)
                            * (1.0 - k * 0.5)
                    } else {
                        0.0
                    };
                    let d = t - 0.17;
                    let thunk = if d >= 0.0 {
                        ((TAU * 120.0 * d).sin_d() + 0.3 * (TAU * 380.0 * d).sin_d())
                            * (-d * 30.0).exp_d()
                    } else {
                        0.0
                    };
                    whip + thunk
                })
                .collect()
        }
        // 다 모임(0278): 0.05초에 700 → 1,400Hz로 미끄러져 올라 맑게 서고(2배 겹이 빨리 사라진다) 0.16초에 사라지는 '찡' — 처음 3ms만
        // 부드럽게(딱 소리 없이).
        Id::Charged => {
            let mut ph = 0.0f32;
            (0..len(0.16))
                .map(|i| {
                    let t = i as f32 / SR as f32;
                    let k = (t / 0.05).min(1.0);
                    let f = 700.0 + 700.0 * (1.0 - (1.0 - k) * (1.0 - k));
                    ph += f / SR as f32;
                    let tone =
                        (TAU * ph).sin_d() + 0.35 * (TAU * 2.0 * ph).sin_d() * (-t * 30.0).exp_d();
                    let env = (t / 0.003).min(1.0)
                        * if t < 0.05 {
                            1.0
                        } else {
                            (-(t - 0.05) * 22.0).exp_d()
                        };
                    tone * env
                })
                .collect()
        }
        // 2단계(0278): 톱니(55 → 82Hz — 겹이 300~700Hz에도 있다) + 두 번 거른 숨이 0.75초 부풀고 0.25초에 잦아든다, 4Hz로 떨린다.
        Id::Rouse => {
            let n = len(1.0);
            let (mut lp, mut lp2, mut ph) = (0.0f32, 0.0f32, 0.0f32);
            (0..n)
                .map(|i| {
                    let t = i as f32 / SR as f32;
                    let k = i as f32 / n as f32;
                    lp += (rng(&mut seed) - lp) * 0.06;
                    lp2 += (lp - lp2) * 0.06;
                    ph += (55.0 + 27.0 * k) / SR as f32;
                    let saw = (ph.fract() * 2.0 - 1.0) * 0.7 + (TAU * ph).sin_d() * 0.3;
                    let shake = 0.8 + 0.2 * (TAU * 4.0 * t).sin_d();
                    let swell =
                        (k / 0.75).min(1.0).powf_d(1.8) * (1.0 - ((k - 0.75) / 0.25).max(0.0));
                    (saw + lp2 * 5.0) * shake * swell
                })
                .collect()
        }
        // 벽 쿵(0278): 90 → 48Hz로 떨어지는 몸(0.22초) + 처음 30ms의 흙 부서짐(걸러 낸 잡음 — 몸보다 높은 결이 작은 스피커에 남는다).
        Id::Slam => {
            let mut ph = 0.0f32;
            let mut lp = 0.0f32;
            (0..len(0.24))
                .map(|i| {
                    let t = i as f32 / SR as f32;
                    ph += (90.0 - 300.0 * t).max(48.0) / SR as f32;
                    let body =
                        ((TAU * ph).sin_d() + 0.3 * (TAU * 3.0 * ph).sin_d()) * (-t * 14.0).exp_d();
                    lp += (rng(&mut seed) - lp) * 0.15;
                    let crunch = lp * 2.5 * (-t * 60.0).exp_d();
                    (body + crunch) * (t / 0.002).min(1.0)
                })
                .collect()
        }
        // 적의 타(0357): 닿는 순간 바로 둔한 둥(70 → 42Hz, 벽 쿵보다 빨리 사라진다) + 4ms 딱 + 흙이 튀는 거친 소음(작은 스피커에도
        // 들리게 300Hz 위가 있다) — 0.17초.
        Id::Blow => {
            let mut ph = 0.0f32;
            let (mut lp, mut slow) = (0.0f32, 0.0f32);
            (0..len(0.17))
                .map(|i| {
                    let t = i as f32 / SR as f32;
                    ph += (70.0 - 220.0 * t).max(42.0) / SR as f32;
                    let thud = (TAU * ph).sin_d() * (-t * 24.0).exp_d();
                    lp += (rng(&mut seed) - lp) * 0.35;
                    slow += (lp - slow) * 0.05;
                    let grit = (lp - slow) * 1.6 * (-t * 45.0).exp_d();
                    let click = if t < 0.004 { rng(&mut seed) * 0.7 } else { 0.0 };
                    (thud + grit + click)
                        * (t / 0.001).min(1.0)
                        * (1.0 - ((t - 0.15) / 0.02).max(0.0))
                })
                .collect()
        }
        // 겹치는 박(0405): 2,794Hz의 짧은 '똑'(0.06초에 사라진다) + 0.055초 뒤 같은 음이 반으로 — 두 번 겹친 것이 들리게.
        Id::BeatEcho => {
            let ping = |t: f32| {
                if t < 0.0 {
                    return 0.0;
                }
                let tone = (TAU * 2794.0 * t).sin_d() + 0.25 * (TAU * 5588.0 * t).sin_d();
                tone * (-t * 55.0).exp_d() * (t / 0.001).min(1.0)
            };
            (0..len(0.14))
                .map(|i| {
                    let t = i as f32 / SR as f32;
                    ping(t) + 0.5 * ping(t - 0.055)
                })
                .collect()
        }
        // 비운 자리(0405): 130 → 38Hz로 떨어지는 몸(0.45초 — 벽 쿵보다 길고 깊다) + 처음의 '펑'과 흩어지는 바람(걸러 낸 잡음 — 작은
        // 스피커에 남는 결).
        Id::VacantBurst => {
            let mut ph = 0.0f32;
            let (mut lp, mut slow) = (0.0f32, 0.0f32);
            (0..len(0.45))
                .map(|i| {
                    let t = i as f32 / SR as f32;
                    ph += (38.0 + 92.0 * (-t * 16.0).exp_d()) / SR as f32;
                    let body =
                        ((TAU * ph).sin_d() + 0.25 * (TAU * 2.0 * ph).sin_d()) * (-t * 9.0).exp_d();
                    lp += (rng(&mut seed) - lp) * 0.12;
                    slow += (lp - slow) * 0.03;
                    let puff = (lp - slow) * (2.6 * (-t * 38.0).exp_d() + 0.7 * (-t * 9.0).exp_d());
                    (body + puff) * (t / 0.002).min(1.0) * (1.0 - ((t - 0.4) / 0.05).max(0.0))
                })
                .collect()
        }
        // 던짐(0278): 걸러 낸 바람(가운데가 높아졌다 낮아진다)이 초당 22번 끊겨 도는 휘익 0.22초 — 가볍게.
        Id::Throw => {
            let n = len(0.22);
            let (mut lp, mut hp) = (0.0f32, 0.0f32);
            (0..n)
                .map(|i| {
                    let t = i as f32 / SR as f32;
                    let k = i as f32 / n as f32;
                    let a = 0.08 + 0.22 * (std::f32::consts::PI * k).sin_d();
                    lp += (rng(&mut seed) - lp) * a;
                    hp += (lp - hp) * 0.03;
                    let air = (lp - hp) * 3.0;
                    let spin = 0.55 + 0.45 * (TAU * 22.0 * t).sin_d();
                    let env = (k / 0.25).min(1.0) * (1.0 - ((k - 0.4) / 0.6).max(0.0));
                    air * spin * env
                })
                .collect()
        }
        // 물속의 한 걸음(0301): 띠로 거른 소음 한 줌(빠르게 사라진다) + 위로 미끄러지는 작은 '폴'.
        Id::Wade => {
            let (mut lp, mut slow) = (0.0f32, 0.0f32);
            (0..len(0.18))
                .map(|i| {
                    let t = i as f32 / SR as f32;
                    lp += (rng(&mut seed) - lp) * 0.3;
                    slow += (lp - slow) * 0.04;
                    let env = (t / 0.01).min(1.0) * (-t * 24.0).exp_d();
                    let plip = (TAU * (480.0 + 1100.0 * t) * t).sin_d() * (-t * 38.0).exp_d();
                    (lp - slow) * 2.2 * env + plip * 0.35
                })
                .collect()
        }
        // 첨벙(0301): 밝은 터짐(30ms) → 낮게 거른 물소리가 0.4초 잦아든다 + 뒤따르는 물방울 셋(위로 미끄러지는 짧은 음).
        Id::Splash => {
            let (mut bright, mut body) = (0.0f32, 0.0f32);
            (0..len(0.55))
                .map(|i| {
                    let t = i as f32 / SR as f32;
                    let n = rng(&mut seed);
                    bright += (n - bright) * 0.55;
                    body += (n - body) * 0.07;
                    let drip = |at: f32, hz: f32| {
                        let d = t - at;
                        if d < 0.0 {
                            0.0
                        } else {
                            (TAU * (hz + 2600.0 * d) * d).sin_d() * (-d * 55.0).exp_d()
                        }
                    };
                    bright * (-t * 30.0).exp_d() * 1.1
                        + body * 2.6 * (t / 0.02).min(1.0) * (-t * 7.5).exp_d()
                        + 0.22 * (drip(0.17, 950.0) + drip(0.28, 1250.0) + drip(0.37, 820.0))
                })
                .collect()
        }
        _ => vec![0.0; 64],
    };
    // 끝 5ms를 줄인다(딸깍 없이).
    let mut v = v;
    let fade = len(0.005).min(v.len());
    let n = v.len();
    for (j, x) in v[n - fade..].iter_mut().enumerate() {
        *x *= 1.0 - j as f32 / fade as f32;
    }
    normalize(&v)
}

/// 성소 환경음 12초 고리: 낮은 바람(걸러 낸 소음, 천천히 오르내림) + 먼 종 한 번(6초에, 길게 사라진다).
/// 처음과 끝을 이어 붙여도 튀지 않게 바람은 고리 길이로 감고, 종은 끝나기 전에 사라진다.
pub fn ambience() -> Vec<i16> {
    use std::f32::consts::TAU;
    let n = len(12.0);
    let mut seed = 0x1234_5678u32;
    // 바람: 두 번 거른 소음.
    let mut a = 0.0f32;
    let mut b = 0.0f32;
    let mut wind: Vec<f32> = (0..n)
        .map(|_| {
            a += (rng(&mut seed) - a) * 0.03;
            b += (a - b) * 0.03;
            b
        })
        .collect();
    // 고리 이음매: 끝 0.5초를 처음과 섞는다.
    let x = len(0.5);
    for j in 0..x {
        let k = j as f32 / x as f32;
        let tail = n - x + j;
        wind[tail] = wind[tail] * (1.0 - k) + wind[j] * k;
    }
    let v: Vec<f32> = (0..n)
        .map(|i| {
            let t = i as f32 / SR as f32;
            let swell = 0.6 + 0.4 * (TAU * t / 12.0).sin_d();
            let w = wind[i] * 6.0 * swell;
            let d = t - 6.0;
            let bell = if d >= 0.0 {
                ((TAU * 196.0 * d).sin_d()
                    + 0.5 * (TAU * 392.7 * d).sin_d()
                    + 0.25 * (TAU * 589.0 * d).sin_d())
                    * (-d * 0.8).exp_d()
                    * 0.35
            } else {
                0.0
            };
            w + bell
        })
        .collect();
    normalize(&v)
}

/// 16비트 모노 PCM WAV.
pub fn wav_bytes(samples: &[i16]) -> Vec<u8> {
    let data = samples.len() as u32 * 2;
    let mut b = Vec::with_capacity(44 + data as usize);
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + data).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&SR.to_le_bytes());
    b.extend_from_slice(&(SR * 2).to_le_bytes());
    b.extend_from_slice(&2u16.to_le_bytes());
    b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&data.to_le_bytes());
    for s in samples {
        b.extend_from_slice(&s.to_le_bytes());
    }
    b
}

#[cfg(test)]
mod tests {

    /// 0303: 녹음 소리는 표의 이름 그대로 `assets/sfx/<이름>_<n>.ogg|mp3` 둘 다 있고(바이너리에 든 것이 그 파일이다), 엔진이 제대로
    /// 푸는 꼴(모노 · 44.1kHz Vorbis)이며, 표에 없는 파일은 싣지 않는다. 길 안내의 종이 폰 스피커에서 들리는지(0175 — 300Hz 위의 몫)는
    /// 파일을 만드는 `make_audio.py`가 잰다(교회 종 0.92 · 옛 합성 종 0.58).
    #[test]
    fn recorded_clips_are_the_files_the_table_names_and_nothing_else() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/sfx");
        let mut names = Vec::new();
        for (id, name, variants, gain) in FILES {
            assert!(*gain > 0.0 && *gain <= 1.0, "{id:?} gain {gain}");
            for (i, bytes) in variants.iter().enumerate() {
                let stem = format!("{name}_{i}");
                if bytes.starts_with(b"RIFF") {
                    assert_eq!(
                        *bytes,
                        &std::fs::read(dir.join(format!("{stem}.wav"))).unwrap()[..]
                    );
                    names.push(format!("{stem}.wav"));
                    continue;
                }
                let ogg = std::fs::read(dir.join(format!("{stem}.ogg"))).unwrap();
                let mp3 = std::fs::read(dir.join(format!("{stem}.mp3"))).unwrap();
                let shipped = if cfg!(target_arch = "wasm32") {
                    &mp3
                } else {
                    &ogg
                };
                assert_eq!(
                    *bytes,
                    &shipped[..],
                    "{stem}: 바이너리에 든 것과 파일이 다르다"
                );
                // Vorbis 첫 머리: "\x01vorbis" + 판(4) + 채널(1) + 표본율(4, LE).
                let at = ogg
                    .windows(7)
                    .position(|w| w == b"\x01vorbis")
                    .expect("vorbis")
                    + 11;
                assert_eq!(ogg[at], 1, "{stem}: 모노");
                let rate = u32::from_le_bytes([ogg[at + 1], ogg[at + 2], ogg[at + 3], ogg[at + 4]]);
                assert_eq!(rate, 44_100, "{stem}");
                assert!(mp3.len() > 1000, "{stem}: mp3가 비었다");
                names.push(format!("{stem}.ogg"));
                names.push(format!("{stem}.mp3"));
            }
        }
        for e in std::fs::read_dir(&dir).unwrap() {
            let f = e.unwrap().file_name().into_string().unwrap();
            assert!(names.contains(&f), "표에 없는 파일 {f}");
        }
        assert_eq!(names.len(), std::fs::read_dir(&dir).unwrap().count());
    }

    use super::*;

    /// 몇 번 미뤄진 뒤에 끝나는 일(웹에서 브라우저가 소리를 푸는 동안 프레임을 넘기는 것의 본).
    struct After(u32, u32);
    impl std::future::Future for After {
        type Output = u32;
        fn poll(
            mut self: std::pin::Pin<&mut Self>,
            _: &mut std::task::Context,
        ) -> std::task::Poll<u32> {
            if self.0 == 0 {
                std::task::Poll::Ready(self.1)
            } else {
                self.0 -= 1;
                std::task::Poll::Pending
            }
        }
    }

    /// 소리를 한꺼번에 맡기면 드는 프레임은 소리 수가 아니라 가장 늦은 하나만큼이다 — 그리고 돌려받는 차례는 맡긴 차례다.
    #[test]
    fn loading_many_at_once_waits_for_the_slowest_not_for_the_sum() {
        let waits = [3u32, 0, 5, 1, 5, 2];
        let jobs: Vec<After> = waits
            .iter()
            .enumerate()
            .map(|(i, w)| After(*w, i as u32))
            .collect();
        let mut fut = Box::pin(all(jobs));
        let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
        let mut frames = 0;
        let got = loop {
            match std::future::Future::poll(fut.as_mut(), &mut cx) {
                std::task::Poll::Ready(v) => break v,
                std::task::Poll::Pending => frames += 1,
            }
        };
        assert_eq!(got, vec![0, 1, 2, 3, 4, 5]);
        assert_eq!(
            frames,
            5,
            "하나씩 기다리면 {}프레임이다",
            waits.iter().sum::<u32>()
        );
    }

    #[test]
    fn every_sound_has_a_file_or_a_synth_and_synths_are_loud_but_not_clipped() {
        // 첫 게임의 옛 WAV(0319부터 줍기 · UI 넷은 녹음).
        for id in [Id::Hit, Id::Die, Id::Hurt, Id::Dodge, Id::Chest, Id::Buy] {
            let f = FILES.iter().find(|(k, ..)| *k == id).expect("a file row");
            for bytes in f.2 {
                assert_eq!(&bytes[0..4], b"RIFF", "{:?}", id);
            }
        }
        for id in SYNTHS {
            assert!(FILES.iter().all(|(k, ..)| *k != id), "{id:?} is not both");
            let s = synth(id);
            assert!(s.len() > 1000);
            let peak = s.iter().map(|x| x.unsigned_abs()).max().unwrap();
            assert!(peak > 20000 && peak < 32700, "{id:?} peak {peak}");
            assert!(
                s.last().unwrap().unsigned_abs() < 200,
                "{id:?} ends quietly"
            );
        }
    }

    #[test]
    fn beats_in_a_row_ring_higher() {
        let pitch = |id| {
            let s = synth(id);
            s.windows(2).filter(|w| (w[0] < 0) != (w[1] < 0)).count()
        };
        assert_eq!(beat_id(1), Id::Beat);
        assert_eq!(beat_id(5), Id::Beat3);
        assert!(pitch(Id::Beat) < pitch(Id::Beat2) && pitch(Id::Beat2) < pitch(Id::Beat3));
    }

    #[test]
    fn the_four_warnings_sound_different() {
        // 소리만 듣고 가르게(0064 R4): 길이·높이(영점 교차 수 — 대략의 음높이)가 서로 다르다.
        let feat = |id| {
            let s = synth(id);
            let crossings = s.windows(2).filter(|w| (w[0] < 0) != (w[1] < 0)).count() as f32;
            let secs = s.len() as f32 / SR as f32;
            (secs, crossings / secs)
        };
        let fan = feat(Id::TeleFan);
        let lane = feat(Id::TeleLane);
        let ring = feat(Id::TeleRing);
        let disk = feat(Id::TeleDisk);
        assert!(
            lane.1 > fan.1 * 3.0,
            "charge whistle is much higher than the fan swell"
        );
        assert!(
            ring.0 > fan.0 && ring.0 > lane.0,
            "the ripple rings longest"
        );
        assert!(ring.1 < lane.1, "the ripple is low");
        assert!(disk.0 < fan.0, "the husk ticks are short");
    }

    /// 0284(사장 판정 p-dagger "막히는듯한 챙"): 급소는 **베어 드는** 소리다 — 패링(튕김 · 받아냄 · 덫이 묾 · 금도 같은 쇳소리)보다
    /// 쇳빛 울림이 다섯 배 넘게 적고, 패링에 없는 낮은 몸(300Hz 아래 몫 0.3 넘게)이 있다. 방패 막기 · 맞힘 둘째 층(같은 '둥')과는 가르는
    /// '슉'(2kHz 위 몫)과 길이로 갈리고, 같은 틱에 함께 나는 맞힘(파일 0.6 + 둘째 층 0.5)보다 처음 0.12초가 크다(묻히지 않는다).
    /// 분노 · 걸어 당김은 0277 그대로: 분노는 길지만 문지기 깨어남보다 짧고, 걸어 당김은 분노보다 높다.
    #[test]
    fn the_vital_cue_cuts_in_instead_of_clanging_and_fury_and_pull_sound_apart() {
        let sneak = feel_of(&synth_f32(Id::Sneak));
        let parry = feel_of(&synth_f32(Id::Parry));
        let thwack = feel_of(&synth_f32(Id::Thwack));
        assert!(
            sneak.ring < parry.ring * 0.2,
            "no metal ring: {sneak:?} vs parry {parry:?}"
        );
        assert!(
            sneak.low > 0.3 && parry.low < 0.05,
            "a low body the parry lacks"
        );
        assert!(
            sneak.high > thwack.high + 0.2 && sneak.secs > thwack.secs * 2.0,
            "the swish and the length part it from a guard thud"
        );
        let hit = file_f32(include_bytes!("../assets/sfx/enemy_hit_0.wav"));
        let thw = synth_f32(Id::Thwack);
        let plain: Vec<f32> = (0..hit.len().max(thw.len()))
            .map(|i| {
                hit.get(i).copied().unwrap_or(0.0) * 0.6
                    + thw.get(i).copied().unwrap_or(0.0) * synth_gain(Id::Thwack)
            })
            .collect();
        assert!(
            sneak.head_rms * synth_gain(Id::Sneak) > feel_of(&plain).head_rms,
            "heard over the plain hit of the same tick"
        );
        let (fury, pull, wake) = (feat(Id::Fury), feat(Id::Pull), feat(Id::Wake));
        assert!(
            fury.0 > sneak.secs && fury.0 < wake.0,
            "the fury breath is long but not a boss waking"
        );
        assert!(
            pull.1 > fury.1,
            "middle whip · low breath: {pull:?} {fury:?}"
        );
    }

    /// 소리의 대략의 결(0064 R4 · 0277과 같은 잣대): (길이 초, 초당 영점 교차 — 대략의 높이).
    fn feat(id: Id) -> (f32, f32) {
        let s = synth(id);
        let crossings = s.windows(2).filter(|w| (w[0] < 0) != (w[1] < 0)).count() as f32;
        let secs = s.len() as f32 / SR as f32;
        (secs, crossings / secs)
    }

    /// 300Hz 1차 고역 통과를 지난 에너지의 몫(0175 — 폰·노트북 스피커가 내는 대역).
    fn above_300(id: Id) -> f64 {
        let x: Vec<f32> = synth(id).iter().map(|&v| v as f32).collect();
        let dt = 1.0 / SR as f32;
        let rc = 1.0 / (std::f32::consts::TAU * 300.0);
        let k = rc / (rc + dt);
        let (mut y, mut prev, mut hi, mut all) = (0.0f32, 0.0f32, 0.0f64, 0.0f64);
        for &v in &x {
            y = k * (y + v - prev);
            prev = v;
            hi += (y as f64).powi(2);
            all += (v as f64).powi(2);
        }
        hi / all
    }

    /// 0278: 빠진 소리 다섯(다 모임 · 2단계 · 벽 쿵 · 던짐 · 흡수)은 서로, 그리고 가까운 소리(패링 · 맞힘 둘째 층 · 분노 · 급소 · 걸어 당김 ·
    /// 깨어남 · 한 모금 · 박자)와 귀로 갈린다 — 길이나 높이가 한쪽이 1.25배 넘게 다르다. 신호인 것(다 모임 · 2단계)은 몸이 작은
    /// 스피커의 대역에도 있고, 다 모임은 패링보다 크지 않다. 흡수는 0317부터 녹음이라 남은 넷을 견준다(흡수의 쉬는 간격은 그대로 본다).
    #[test]
    fn the_five_new_cues_sound_apart() {
        // 흡수는 0317부터 녹음이다(파일 — 여기서 뺐다).
        let new = [Id::Charged, Id::Rouse, Id::Slam, Id::Throw];
        let near = [
            Id::Parry,
            Id::Thwack,
            Id::Fury,
            Id::Sneak,
            Id::Pull,
            Id::Wake,
            Id::Gulp,
            Id::Beat,
            Id::Shell,
            Id::Recall,
            Id::TeleRelease,
        ];
        let apart = |a: (f32, f32), b: (f32, f32)| {
            let r = |x: f32, y: f32| x.max(y) / x.min(y).max(1e-6);
            r(a.0, b.0) > 1.25 || r(a.1, b.1) > 1.25
        };
        for (i, &a) in new.iter().enumerate() {
            for &b in new[i + 1..].iter().chain(near.iter()) {
                assert!(
                    apart(feat(a), feat(b)),
                    "{a:?} {:?} sounds like {b:?} {:?}",
                    feat(a),
                    feat(b)
                );
            }
        }
        assert!(above_300(Id::Charged) > 0.5, "{}", above_300(Id::Charged));
        assert!(above_300(Id::Rouse) > 0.15, "{}", above_300(Id::Rouse));
        assert!(synth_gain(Id::Charged) < synth_gain(Id::Parry));
        // 흡수는 떼를 치는 동안 자주 난다 — 다른 소리보다 길게 쉰다.
        assert!(same_gap(Id::Drain) >= 0.25 && same_gap(Id::Hit) < same_gap(Id::Drain));
    }

    /// 0357: 적의 타는 벽 쿵 · 맞힘 둘째 층 · 껍질 받기와 귀로 갈리고(길이나 높이가 1.25배 넘게), 작은 스피커에도 남고, 맞힘보다 작다.
    #[test]
    fn an_enemy_blow_sounds_apart_and_stays_under_the_wanderers_hits() {
        let apart = |a: (f32, f32), b: (f32, f32)| {
            let r = |x: f32, y: f32| x.max(y) / x.min(y).max(1e-6);
            r(a.0, b.0) > 1.25 || r(a.1, b.1) > 1.25
        };
        for b in [
            Id::Slam,
            Id::Thwack,
            Id::Shell,
            Id::Gulp,
            Id::TeleDisk,
            Id::Throw,
        ] {
            assert!(
                apart(feat(Id::Blow), feat(b)),
                "{:?} vs {b:?} {:?}",
                feat(Id::Blow),
                feat(b)
            );
        }
        assert!(above_300(Id::Blow) > 0.15, "{}", above_300(Id::Blow));
        assert!(synth_gain(Id::Blow) < synth_gain(Id::Slam));
        assert!(synth_gain(Id::Blow) < synth_gain(Id::Thwack));
    }

    /// 0405: 겹치는 박의 메아리와 비운 자리의 터짐은 서로, 그리고 가까운 소리와 귀로 갈린다(길이나 높이가 1.25배 넘게). 메아리는 높고
    /// 짧고 박자의 종보다 작다, 터짐은 낮고 길고 작은 스피커에도 남는다.
    #[test]
    fn the_deep_passives_sound_apart_from_a_hit_and_from_each_other() {
        let apart = |a: Id, b: Id| {
            let r = |x: f32, y: f32| x.max(y) / x.min(y).max(1e-6);
            let (a, b) = (feat(a), feat(b));
            r(a.0, b.0) > 1.25 || r(a.1, b.1) > 1.25
        };
        let near = [
            Id::Thwack,
            Id::Slam,
            Id::Blow,
            Id::Parry,
            Id::Charged,
            Id::Beat,
            Id::Beat2,
            Id::Beat3,
            Id::Sneak,
            Id::Wake,
            Id::Rouse,
        ];
        for a in [Id::BeatEcho, Id::VacantBurst] {
            for b in near {
                assert!(apart(a, b), "{a:?} {:?} vs {b:?} {:?}", feat(a), feat(b));
            }
        }
        let (echo, burst) = (feat(Id::BeatEcho), feat(Id::VacantBurst));
        assert!(
            echo.1 > burst.1 * 4.0 && echo.0 * 2.0 < burst.0,
            "{echo:?} {burst:?}"
        );
        assert!(synth_gain(Id::BeatEcho) < synth_gain(Id::Beat));
        let small = above_300(Id::VacantBurst);
        assert!((0.15..0.6).contains(&small), "low, yet heard: {small}");
    }

    /// 소리의 잣대(0284 — 귀로 듣지 못하니 수로 견준다): 웰치 평균 스펙트럼(한 틀 2,048 표본 · 해닝 창 · 반씩 겹침)에서 무게 중심(Hz)과
    /// 대역의 몫(300Hz 아래 · 300~2,000 · 2,000 위), 쇳소리의 울림 `ring` = 첫 40ms 뒤 꼬리의 1kHz 위 에너지 몫 × (1 − 그 대역 스펙트럼의
    /// 평탄도 — 기하 평균 ÷ 산술 평균: 맑게 우는 음은 0에 가깝고 잡음은 0.3 넘게), 봉우리 포락선(5ms RMS)이 −20dB 밑으로 내려가 다시
    /// 오르지 않는 때(ms), 크기(처음 0.12초의 RMS, 받은 표본 그대로 — 앱은 여기에 `synth_gain`을 곱한다)와 300Hz 1차 고역 통과를 지난 몫(작은 스피커).
    #[derive(Clone, Copy, Debug)]
    pub(super) struct Feel {
        pub secs: f32,
        pub centroid: f32,
        pub low: f32,
        pub mid: f32,
        pub high: f32,
        pub ring: f32,
        pub decay_ms: f32,
        /// 처음 0.12초의 RMS(같은 틱에 함께 나는 맞힘 소리와 견주는 크기).
        pub head_rms: f32,
        pub above_300: f32,
    }

    /// 표본(−1..1)의 한 틀 파워 스펙트럼(빈 0..n/2) — 단순 DFT(회전 곱으로 비틀기를 잇는다).
    fn power(x: &[f32]) -> Vec<f64> {
        let n = x.len();
        let w: Vec<f64> = (0..n)
            .map(|i| {
                let h = 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / n as f64).cos_d();
                x[i] as f64 * h
            })
            .collect();
        (0..=n / 2)
            .map(|k| {
                let (s, c) = (std::f64::consts::TAU * k as f64 / n as f64).sin_cos_d();
                let (mut re, mut im, mut cr, mut ci) = (0.0, 0.0, 1.0f64, 0.0f64);
                for &v in &w {
                    re += v * cr;
                    im -= v * ci;
                    let nr = cr * c - ci * s;
                    ci = cr * s + ci * c;
                    cr = nr;
                }
                re * re + im * im
            })
            .collect()
    }

    /// 틀을 겹쳐 평균한 스펙트럼(웰치).
    fn welch(x: &[f32]) -> Vec<f64> {
        const N: usize = 2048;
        let mut padded = x.to_vec();
        if padded.len() < N {
            padded.resize(N, 0.0);
        }
        let mut acc = vec![0.0; N / 2 + 1];
        let mut frames = 0;
        let mut at = 0;
        while at + N <= padded.len() {
            for (a, p) in acc.iter_mut().zip(power(&padded[at..at + N])) {
                *a += p;
            }
            frames += 1;
            at += N / 2;
        }
        acc.iter().map(|a| a / frames.max(1) as f64).collect()
    }

    pub(super) fn feel_of(s: &[f32]) -> Feel {
        let peak = s.iter().fold(0.0f32, |m, v| m.max(v.abs())).max(1e-9);
        let x: Vec<f32> = s.iter().map(|v| v / peak).collect();
        let hz = |k: usize| k as f64 * SR as f64 / 2048.0;
        let spec = welch(&x);
        let all: f64 = spec.iter().sum::<f64>().max(1e-12);
        let band = |lo: f64, hi: f64| {
            spec.iter()
                .enumerate()
                .filter(|(k, _)| hz(*k) >= lo && hz(*k) < hi)
                .map(|(_, p)| p)
                .sum::<f64>()
                / all
        };
        let centroid = spec.iter().enumerate().map(|(k, p)| hz(k) * p).sum::<f64>() / all;
        let e = |v: &[f32]| v.iter().map(|a| (*a as f64).powi(2)).sum::<f64>();
        let cut = len(0.04).min(x.len());
        let tail = e(&x[cut..]) / e(&x).max(1e-12);
        let tail_spec = welch(&x[cut..]);
        let bins: Vec<f64> = tail_spec
            .iter()
            .enumerate()
            .filter(|(k, _)| hz(*k) >= 1000.0 && hz(*k) < 8000.0)
            .map(|(_, p)| p.max(1e-18))
            .collect();
        let geo = (bins.iter().map(|p| libm::log(*p)).sum::<f64>() / bins.len() as f64).exp_d();
        let ari = bins.iter().sum::<f64>() / bins.len() as f64;
        let tail_hi = bins.iter().sum::<f64>() / tail_spec.iter().sum::<f64>().max(1e-12);
        let ring = tail * tail_hi * (1.0 - geo / ari);
        // 300Hz 1차 고역 통과(0175와 같은 잣대).
        let rc = 1.0 / (std::f32::consts::TAU * 300.0);
        let kk = rc / (rc + 1.0 / SR as f32);
        let (mut y, mut prev, mut hi) = (0.0f32, 0.0f32, 0.0f64);
        for &v in &x {
            y = kk * (y + v - prev);
            prev = v;
            hi += (y as f64).powi(2);
        }
        let win = len(0.005);
        let env: Vec<f32> = x
            .chunks(win)
            .map(|c| (e(c) / c.len() as f64).sqrt() as f32)
            .collect();
        let top = env.iter().fold(0.0f32, |m, v| m.max(*v));
        let last_loud = env.iter().rposition(|v| *v >= top * 0.1).unwrap_or(0);
        Feel {
            secs: x.len() as f32 / SR as f32,
            centroid: centroid as f32,
            low: band(0.0, 300.0) as f32,
            mid: band(300.0, 2000.0) as f32,
            high: band(2000.0, 30000.0) as f32,
            ring: ring as f32,
            decay_ms: (last_loud + 1) as f32 * 5.0,
            head_rms: {
                let h = &s[..len(0.12).min(s.len())];
                (e(h) / h.len() as f64).sqrt() as f32
            },
            above_300: (hi / e(&x).max(1e-12)) as f32,
        }
    }

    pub(super) fn synth_f32(id: Id) -> Vec<f32> {
        synth(id).iter().map(|&v| v as f32 / 32767.0).collect()
    }

    /// 파일 소리(16비트 모노 44.1kHz)의 표본.
    pub(super) fn file_f32(bytes: &[u8]) -> Vec<f32> {
        let at = bytes.windows(4).position(|w| w == b"data").unwrap() + 8;
        bytes[at..]
            .chunks_exact(2)
            .map(|c| i16::from_le_bytes([c[0], c[1]]) as f32 / 32767.0)
            .collect()
    }

    /// 0284 재는 도구: 급소 · 패링(= 튕김 · 받아냄) · 방패 막기(= 맞힘 둘째 층) · 껍질 · 맞힘(파일 + 둘째 층) · 다 모임의 잣대와, 급소가 나는
    /// 틱에 함께 나는 소리(맞힘 파일 0.6 + 둘째 층 0.5)에 견준 크기. 돌리기: `cargo test vital_cue_probe -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn vital_cue_probe() {
        let hit = file_f32(include_bytes!("../assets/sfx/enemy_hit_0.wav"));
        let thw = synth_f32(Id::Thwack);
        // 같은 틱의 평타 맞힘: 파일(크기 0.6) + 둘째 층(0.5) — 앱이 내는 그대로 더한다.
        let n = hit.len().max(thw.len());
        let plain: Vec<f32> = (0..n)
            .map(|i| {
                hit.get(i).copied().unwrap_or(0.0) * 0.6
                    + thw.get(i).copied().unwrap_or(0.0) * synth_gain(Id::Thwack)
            })
            .collect();
        let row = |name: &str, s: &[f32], gain: f32| {
            let f = feel_of(s);
            println!(
                "{name:<14} | {:>5.0} ms | {:>6.0} Hz | {:>4.2} {:>4.2} {:>4.2} | ring {:>5.3} | decay {:>4.0} ms | head rms×gain {:>5.3} | >300Hz {:>4.2}",
                f.secs * 1000.0,
                f.centroid,
                f.low,
                f.mid,
                f.high,
                f.ring,
                f.decay_ms,
                f.head_rms * gain,
                f.above_300
            );
        };
        println!("sound          | length  | centroid  | <300 mid >2k | metal ring | -20 dB      | loudness       | small speaker");
        row("Sneak", &synth_f32(Id::Sneak), synth_gain(Id::Sneak));
        row(
            "Parry/Deflect",
            &synth_f32(Id::Parry),
            synth_gain(Id::Parry),
        );
        row("Guard(Thwack)", &thw, synth_gain(Id::Thwack));
        row("Shell", &synth_f32(Id::Shell), synth_gain(Id::Shell));
        row("Charged", &synth_f32(Id::Charged), synth_gain(Id::Charged));
        row("Hit file", &hit, 0.6);
        row("Hit+Thwack", &plain, 1.0);
    }

    #[test]
    fn the_ambience_loops_without_a_seam() {
        let s = ambience();
        assert_eq!(s.len(), (12.0 * SR as f32) as usize);
        let jump = (s[s.len() - 1] as i32 - s[0] as i32).abs();
        let typical = s
            .windows(2)
            .map(|w| (w[1] as i32 - w[0] as i32).abs())
            .max()
            .unwrap();
        assert!(jump <= typical, "seam {jump} vs largest step {typical}");
    }

    #[test]
    fn a_wav_header_matches_its_data() {
        let b = wav_bytes(&[0, 1000, -1000]);
        assert_eq!(&b[0..4], b"RIFF");
        assert_eq!(u32::from_le_bytes([b[40], b[41], b[42], b[43]]), 6);
        assert_eq!(b.len(), 44 + 6);
    }
}
