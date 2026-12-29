//! 주위 환경(0063): 놀이 칸 밖·아래를 채우는 것. 월드를 읽기만 하고(렌더의 일부), 로직은 모른다.
//!
//! - **높이 안개(E1)**: 걸을 수 있는 가장 낮은 땅보다 아래에 옅은 안개 판을 몇 장 겹친다. 깊이 버퍼가 땅 위의 판을 가리므로
//!   낭떠러지·꺼진 바닥·벽 너머만 깊을수록 판을 더 많이 지나 안개에 묻힌다(셰이더 없이 높이 안개). 판마다 다른 쪽으로 천천히 흐르는
//!   점 무늬(가장 가까운 픽셀) — 검은 허공 대신 "깊다"로 읽히게.
//! - **떠다니는 것(E4)**: 반딧불(따뜻한 노랑, 깜빡이며 풀 높이에서 헤맨다)·달빛 먼지(옅은 라벤더, 천천히 가라앉는다).
//!   상태 없이 시각만으로 자리를 정한다 — 플레이어를 가운데 둔 상자에서 감아 돈다(끝없는 들판, 가장자리는 옅게).
//! - **원경(E2)**: 하늘 띠(카메라 둘레 원통, 높이각마다 한 빛 — 계단진 해 질 녘), 달빛이 오는 쪽의 달, 스테이지 둘레 세 겹 산등성이
//!   (멀수록 하늘빛에 가깝게 — 공기 원근, 꼭대기에 달빛 테)와 가운데 겹의 거대한 뿌리 아치("뿌리에 먹힌 땅"을 한 장에).
//!   먼저 그린다(땅·벽이 깊이로 가린다). 법선 패스에는 넣지 않는다 — 먼 것엔 선이 없다.
//!   하늘 원통은 먼 클립(200m) 안에 들게 높이각 34°까지만, 그 위는 지우는 빛(`ZENITH`)이 이어 준다.
use crate::det::Det;
use macroquad::prelude::*;

use crate::ground::Ground;
use crate::render::Batch;

/// 성소의 안개 빛(달빛 해 질 녘의 푸른 잿빛 — 0249, 아지랑이·하늘과 같은 계열).
pub const FOG: Color = Color::new(0.256, 0.307, 0.365, 1.0);
/// 허공 판 빛 = 안개 가장 깊은 곳(옛 검정 0.06·0.06·0.10 대신).
pub const FOG_DEEP: Color = Color::new(0.175, 0.21, 0.25, 1.0);
/// 걷는 땅보다 이만큼 아래부터 안개(걷는 땅·배우는 안개 밖).
const FOG_CLEAR: f32 = 0.3;
/// 판 사이 간격(m)·판 하나의 진하기.
const FOG_GAP: f32 = 0.5;
const FOG_ALPHA: f32 = 0.3;
/// 판은 이 크기의 바둑판(무늬 한 장)으로, 카메라가 보는 곳 둘레 `FOG_REACH` 안만 깐다(정점 한도).
const FOG_TILE: f32 = 8.0;
const FOG_REACH: f32 = 42.0;
/// 무늬 한 장의 텍셀 수(한 텍셀 = 25cm — 게임 거리에서 2px 안팎).
const FOG_TEX: u16 = 32;
/// 판마다 흐르는 빠르기(m/s)·쪽(판 번호로 돌린다).
const FOG_DRIFT: f32 = 0.25;

pub struct Backdrop {
    fog_tex: Option<Texture2D>,
    halo_tex: Option<Texture2D>,
    /// 먼지·재 덩이 한 장(0141 — 빛무리보다 진한 계단진 원판).
    puff_tex: Option<Texture2D>,
    /// 지금 지역의 환경(0118 T2 — 렌더가 프레임마다 스테이지에서 넣는다).
    pub env: &'static Env,
    /// 카메라의 눈 자리(렌더가 프레임마다 넣는다) — 코앞의 입자를 지운다(`near_share`).
    pub eye: Vec3,
}

/// 카메라 코앞의 입자가 남는 몫(0399): 1.8m 밖 1 → 0.9m 0. 숄더뷰의 카메라가 화로 위를 지나면 7cm 불티 하나가 화면을 덮는 판이 되었다.
fn near_share(p: Vec3, eye: Vec3) -> f32 {
    ((p.distance(eye) - 0.9) / 0.9).clamp(0.0, 1.0)
}

impl Default for Backdrop {
    fn default() -> Self {
        Self {
            fog_tex: None,
            halo_tex: None,
            puff_tex: None,
            env: &SURFACE,
            eye: Vec3::MAX,
        }
    }
}

/// 지역 환경(0118 T2, 0114 표): 땅 위(하늘·달·반딧불)와 땅속(동굴 원경·약한 달빛·떨어지는 흙)을 한 표로.
/// 원경 꼴(하늘 원통·산등성이 세 겹·뿌리 아치)은 같고 빛만 바꾼다 — 땅속에선 산등성이가 높아져 동굴 벽, 아치는 뿌리 천장.
pub struct Env {
    /// 하늘 띠 빛(`SKY_BANDS` 높이각 차례)·원통 위를 지우는 빛.
    pub sky: [Color; 6],
    pub zenith: Color,
    /// 산등성이 세 겹의 (몸빛, 꼭대기 테)와 높이 배율(땅속 = 동굴 벽).
    pub ridges: [(Color, Color); 3],
    pub ridge_h: f32,
    /// 달을 그리나, 달빛 세기(굽는 지형·배우의 `lit` 달빛 몫에 곱한다).
    pub moon: bool,
    pub moonlight: f32,
    /// 안개 빛·허공 판 빛.
    pub fog: Color,
    pub fog_deep: Color,
    /// 반딧불, 떨어지는 흙(천장에서), 나무·덤불(벽 뿌리는 둘 다).
    pub fireflies: bool,
    pub falling: bool,
    pub trees: bool,
    /// 바위 단의 나무(`trees`일 때 — 0262: 서막 숲은 빽빽하고 푸르게, 성소는 듬성듬성 잿빛).
    pub woods: crate::scenery::Woods,
    /// 땅(0185 — 굽는 지형의 석판·이끼·흙, 0249 — 벽·바위·턱까지).
    pub floor: crate::scenery::FloorLook,
    /// 빛 색(0249 — 바탕빛·달빛·배우 가장자리 빛). 지역마다 분위기를 바꾸되 주인공·생물의 색상대(보라·빨강·짙은 호박)는 피한다.
    pub light: crate::render::SkyLight,
}

/// 땅 위(성소): 달빛 해 질 녘 — 푸른 잿빛 하늘·달, 지평선 위는 옅은 물빛(0063 꼴 그대로, 색은 0249 — 옛 남보라는 주인공 망토와 같은 색상이었다).
pub static SURFACE: Env = Env {
    sky: [
        Color::new(0.175, 0.222, 0.282, 1.0),
        Color::new(0.291, 0.345, 0.363, 1.0),
        Color::new(0.25, 0.299, 0.334, 1.0),
        Color::new(0.193, 0.242, 0.297, 1.0),
        Color::new(0.144, 0.185, 0.248, 1.0),
        Color::new(0.098, 0.129, 0.189, 1.0),
    ],
    zenith: ZENITH,
    ridges: [
        (
            Color::new(0.209, 0.249, 0.317, 1.0),
            Color::new(0.284, 0.336, 0.395, 1.0),
        ),
        (
            Color::new(0.153, 0.182, 0.233, 1.0),
            Color::new(0.227, 0.268, 0.316, 1.0),
        ),
        (
            Color::new(0.104, 0.124, 0.158, 1.0),
            Color::new(0.171, 0.202, 0.237, 1.0),
        ),
    ],
    ridge_h: 1.0,
    moon: true,
    moonlight: 1.0,
    fog: FOG,
    fog_deep: FOG_DEEP,
    fireflies: true,
    falling: false,
    trees: true,
    woods: crate::scenery::Woods {
        share: crate::scenery::TREE_SHARE,
        live: crate::flora::LIVE_SHARE,
    },
    floor: crate::scenery::SANCTUARY_FLOOR,
    light: crate::render::SkyLight {
        ambient: Vec3::new(0.191, 0.228, 0.28),
        moon: Vec3::new(0.59, 0.664, 0.738),
        rim: Vec3::new(0.541, 0.642, 0.693),
    },
};

/// 땅속(떠난 마을, 지하 40m): 하늘 대신 흙빛이 아래로 짙어지는 동굴, 높은 동굴 벽, 뿌리 천장(아치), 달 없음·달빛은 천장 틈으로 조금,
/// 흙이 떨어진다(KB conveying-descent "방 안의 위"). 색은 바랜 황토·흙빛(0249 — 성소의 푸른 밤과 갈리게, 채도는 낮게 두어 불빛의 호박색과도 갈린다).
pub static UNDERGROUND: Env = Env {
    sky: [
        Color::new(0.097, 0.087, 0.074, 1.0),
        Color::new(0.157, 0.14, 0.119, 1.0),
        Color::new(0.122, 0.11, 0.093, 1.0),
        Color::new(0.097, 0.087, 0.074, 1.0),
        Color::new(0.073, 0.065, 0.055, 1.0),
        Color::new(0.054, 0.049, 0.041, 1.0),
    ],
    zenith: Color::new(0.043, 0.038, 0.033, 1.0),
    ridges: [
        (
            Color::new(0.146, 0.13, 0.111, 1.0),
            Color::new(0.215, 0.194, 0.163, 1.0),
        ),
        (
            Color::new(0.107, 0.095, 0.082, 1.0),
            Color::new(0.166, 0.15, 0.126, 1.0),
        ),
        (
            Color::new(0.072, 0.064, 0.055, 1.0),
            Color::new(0.12, 0.108, 0.091, 1.0),
        ),
    ],
    ridge_h: 2.2,
    moon: false,
    moonlight: 0.4,
    fog: Color::new(0.156, 0.141, 0.119, 1.0),
    fog_deep: Color::new(0.09, 0.081, 0.068, 1.0),
    fireflies: false,
    falling: true,
    trees: false,
    woods: crate::scenery::Woods::NONE,
    floor: crate::scenery::VILLAGE_FLOOR,
    light: crate::render::SkyLight {
        ambient: Vec3::new(0.245, 0.222, 0.184),
        moon: Vec3::new(0.602, 0.664, 0.708),
        rim: Vec3::new(0.646, 0.626, 0.568),
    },
};

/// 땅속 더 깊은 곳(잔뿌리의 정원, 지하 75m — 0185): 마을의 흙빛 동굴에서 물기·이끼의 옅은 초록이 섞인다(설계 — 생명색은 물기·이끼·작은
/// 생명체에 나눠 둔다, 보라 뿌리와 잿빛만으로 채우지 않는다). 천장 틈이 드물어 달빛은 더 약하고, 떨어지는 것은 흙 대신 물방울로 읽힌다.
pub static GARDEN: Env = Env {
    sky: [
        Color::new(0.068, 0.091, 0.087, 1.0),
        Color::new(0.105, 0.141, 0.135, 1.0),
        Color::new(0.084, 0.112, 0.107, 1.0),
        Color::new(0.062, 0.083, 0.079, 1.0),
        Color::new(0.046, 0.062, 0.059, 1.0),
        Color::new(0.032, 0.042, 0.041, 1.0),
    ],
    zenith: Color::new(0.026, 0.037, 0.036, 1.0),
    ridges: [
        (
            Color::new(0.105, 0.14, 0.136, 1.0),
            Color::new(0.173, 0.24, 0.218, 1.0),
        ),
        (
            Color::new(0.076, 0.101, 0.098, 1.0),
            Color::new(0.123, 0.171, 0.155, 1.0),
        ),
        (
            Color::new(0.049, 0.066, 0.064, 1.0),
            Color::new(0.087, 0.121, 0.109, 1.0),
        ),
    ],
    ridge_h: 2.4,
    moon: false,
    moonlight: 0.32,
    fog: Color::new(0.109, 0.151, 0.144, 1.0),
    fog_deep: Color::new(0.062, 0.086, 0.082, 1.0),
    fireflies: false,
    falling: true,
    trees: false,
    woods: crate::scenery::Woods::NONE,
    floor: crate::scenery::GARDEN_FLOOR,
    light: crate::render::SkyLight {
        ambient: Vec3::new(0.167, 0.239, 0.227),
        moon: Vec3::new(0.579, 0.673, 0.681),
        rim: Vec3::new(0.55, 0.647, 0.623),
    },
};

/// 작업층(0208, 지하 110m): 낡은 쇳빛 — 올리브빛 등잔 그늘과 녹(0249 — 정원의 청록과 갈리게, 옛 0208은 차가운 청록), 어둡게, 높은 갱 벽(×2.6), 녹 가루·물방울이 떨어진다. 달빛은 환기 구멍으로만.
pub static WORKS: Env = Env {
    sky: [
        Color::new(0.072, 0.078, 0.055, 1.0),
        Color::new(0.109, 0.118, 0.082, 1.0),
        Color::new(0.091, 0.099, 0.069, 1.0),
        Color::new(0.065, 0.07, 0.049, 1.0),
        Color::new(0.047, 0.051, 0.036, 1.0),
        Color::new(0.034, 0.037, 0.026, 1.0),
    ],
    zenith: Color::new(0.029, 0.031, 0.022, 1.0),
    ridges: [
        (
            Color::new(0.12, 0.129, 0.093, 1.0),
            Color::new(0.2, 0.17, 0.152, 1.0),
        ),
        (
            Color::new(0.084, 0.09, 0.065, 1.0),
            Color::new(0.141, 0.12, 0.107, 1.0),
        ),
        (
            Color::new(0.056, 0.06, 0.043, 1.0),
            Color::new(0.094, 0.08, 0.071, 1.0),
        ),
    ],
    ridge_h: 2.6,
    moon: false,
    moonlight: 0.3,
    fog: Color::new(0.126, 0.138, 0.099, 1.0),
    fog_deep: Color::new(0.073, 0.079, 0.057, 1.0),
    fireflies: false,
    falling: true,
    trees: false,
    woods: crate::scenery::Woods::NONE,
    floor: crate::scenery::WORKS_FLOOR,
    light: crate::render::SkyLight {
        ambient: Vec3::new(0.31, 0.33, 0.232),
        moon: Vec3::new(0.609, 0.666, 0.677),
        rim: Vec3::new(0.627, 0.634, 0.539),
    },
};

/// 울림이 머무는 곳(0384 8절, 지하 150m): 갱도보다 어둡고 푸른 잿빛(228° — 성소의 214°보다 남빛, 채도는 낮게), 천장이 높다(×3.0 — 종의
/// 자리). 바탕빛은 247°(다른 지역과 30° 넘게). 녹 가루 대신 돌가루가 떨어진다(떨어지는 것은 갱도와 같은 틀). 달빛은 차갑게.
pub static RESONANCE: Env = Env {
    sky: [
        Color::new(0.058, 0.060, 0.069, 1.0),
        Color::new(0.087, 0.091, 0.104, 1.0),
        Color::new(0.073, 0.076, 0.087, 1.0),
        Color::new(0.052, 0.054, 0.062, 1.0),
        Color::new(0.038, 0.039, 0.045, 1.0),
        Color::new(0.027, 0.028, 0.033, 1.0),
    ],
    zenith: Color::new(0.023, 0.024, 0.027, 1.0),
    ridges: [
        (
            Color::new(0.095, 0.099, 0.114, 1.0),
            Color::new(0.148, 0.153, 0.176, 1.0),
        ),
        (
            Color::new(0.067, 0.069, 0.079, 1.0),
            Color::new(0.104, 0.108, 0.124, 1.0),
        ),
        (
            Color::new(0.044, 0.046, 0.053, 1.0),
            Color::new(0.069, 0.072, 0.083, 1.0),
        ),
    ],
    ridge_h: 3.0,
    moon: false,
    moonlight: 0.4,
    fog: Color::new(0.102, 0.106, 0.121, 1.0),
    fog_deep: Color::new(0.058, 0.061, 0.070, 1.0),
    fireflies: false,
    falling: true,
    trees: false,
    woods: crate::scenery::Woods::NONE,
    floor: crate::scenery::RESONANCE_FLOOR,
    light: crate::render::SkyLight {
        ambient: Vec3::new(0.348, 0.337, 0.420),
        moon: Vec3::new(0.694, 0.745, 0.771),
        rim: Vec3::new(0.571, 0.597, 0.634),
    },
};

/// 뿌리의 안쪽(0386 8절 → 0400, 지하 190m): 뿌리의 속 — 울림보다 좁고(천장 ×1.8) 따뜻하고 한 단 밝다. 빛깔은 재 섞인 살구(채도 0.1 —
/// 빨강 · 보라의 색상대에 들지 않는 옅음). 짙은 보라는 뿌리줄에만 남는다(0316 4 — 그래서 뿌리줄이 이 지역에서 가장 짙은 색이다).
pub static INNER: Env = Env {
    sky: [
        Color::new(0.077, 0.071, 0.070, 1.0),
        Color::new(0.116, 0.107, 0.105, 1.0),
        Color::new(0.097, 0.089, 0.088, 1.0),
        Color::new(0.069, 0.064, 0.063, 1.0),
        Color::new(0.050, 0.046, 0.046, 1.0),
        Color::new(0.037, 0.034, 0.033, 1.0),
    ],
    zenith: Color::new(0.030, 0.028, 0.027, 1.0),
    ridges: [
        (
            Color::new(0.128, 0.117, 0.116, 1.0),
            Color::new(0.197, 0.181, 0.178, 1.0),
        ),
        (
            Color::new(0.088, 0.081, 0.080, 1.0),
            Color::new(0.139, 0.127, 0.126, 1.0),
        ),
        (
            Color::new(0.059, 0.054, 0.054, 1.0),
            Color::new(0.093, 0.085, 0.084, 1.0),
        ),
    ],
    ridge_h: 1.8,
    moon: false,
    moonlight: 0.44,
    fog: Color::new(0.136, 0.124, 0.123, 1.0),
    fog_deep: Color::new(0.078, 0.072, 0.071, 1.0),
    fireflies: false,
    falling: true,
    trees: false,
    woods: crate::scenery::Woods::NONE,
    floor: crate::scenery::INNER_FLOOR,
    light: crate::render::SkyLight {
        ambient: Vec3::new(0.527, 0.508, 0.508),
        moon: Vec3::new(0.816, 0.806, 0.794),
        rim: Vec3::new(0.640, 0.625, 0.620),
    },
};

/// 빈 자리(0388 2절 · 11절, 지하 230m): 실이 모두 모인 끝 — 빛깔이 빠진 옅은 잿빛(울림의 남빛을 걷어 낸 무채, 아주 조금 분홍 쪽으로
/// 기운 회색 — 바탕빛 309°, 채도 0.06 아래라 보라의 색상대에 들지 않는다). 천장이 더 높다(×4.0 — 실이 머리 위 높은 데서 내려온다).
/// 안개는 울림보다 한 톤 밝게(흰 실이 그 안에서 떠 보이게), 떨어지는 것은 실 보푸라기(떨어지는 틀은 같다). 달빛은 빛깔 없이.
pub static SEAT: Env = Env {
    sky: [
        Color::new(0.083, 0.079, 0.083, 1.0),
        Color::new(0.122, 0.117, 0.122, 1.0),
        Color::new(0.104, 0.099, 0.104, 1.0),
        Color::new(0.074, 0.071, 0.074, 1.0),
        Color::new(0.054, 0.051, 0.054, 1.0),
        Color::new(0.039, 0.037, 0.039, 1.0),
    ],
    zenith: Color::new(0.033, 0.031, 0.033, 1.0),
    ridges: [
        (
            Color::new(0.135, 0.130, 0.135, 1.0),
            Color::new(0.213, 0.205, 0.211, 1.0),
        ),
        (
            Color::new(0.095, 0.091, 0.095, 1.0),
            Color::new(0.150, 0.144, 0.149, 1.0),
        ),
        (
            Color::new(0.062, 0.060, 0.062, 1.0),
            Color::new(0.100, 0.096, 0.100, 1.0),
        ),
    ],
    ridge_h: 4.0,
    moon: false,
    moonlight: 0.32,
    fog: Color::new(0.151, 0.146, 0.151, 1.0),
    fog_deep: Color::new(0.083, 0.080, 0.083, 1.0),
    fireflies: false,
    falling: true,
    trees: false,
    woods: crate::scenery::Woods::NONE,
    floor: crate::scenery::SEAT_FLOOR,
    light: crate::render::SkyLight {
        ambient: Vec3::new(0.2940, 0.2784, 0.2916),
        moon: Vec3::new(0.6650, 0.6559, 0.6610),
        rim: Vec3::new(0.612, 0.604, 0.609),
    },
};

/// 목마른 뿌리(0390 8절, 지하 270m): 빛깔이 빠진 마른 흙 — 빈 자리(옅은 잿빛)보다 따뜻하고 어둡다. 바탕빛은 아주 옅은 붉은 흙빛(5°,
/// 채도 0.11 — 붉은 색상대에 들지 않는 옅음), 바닥 · 산등성이는 마른 갈색(30°, 호박색대에 못 미치는 채도). 물길에 물이 흐르는 곳만
/// 푸르다 — 그 대비가 이 지역의 얼굴이다. 떨어지는 것은 마른 흙가루.
pub static THIRST: Env = Env {
    sky: [
        Color::new(0.109, 0.100, 0.092, 1.0),
        Color::new(0.156, 0.145, 0.131, 1.0),
        Color::new(0.133, 0.122, 0.112, 1.0),
        Color::new(0.095, 0.088, 0.080, 1.0),
        Color::new(0.070, 0.065, 0.058, 1.0),
        Color::new(0.051, 0.048, 0.043, 1.0),
    ],
    zenith: Color::new(0.043, 0.039, 0.036, 1.0),
    ridges: [
        (
            Color::new(0.170, 0.155, 0.139, 1.0),
            Color::new(0.265, 0.241, 0.218, 1.0),
        ),
        (
            Color::new(0.119, 0.109, 0.097, 1.0),
            Color::new(0.187, 0.170, 0.153, 1.0),
        ),
        (
            Color::new(0.078, 0.071, 0.065, 1.0),
            Color::new(0.126, 0.114, 0.104, 1.0),
        ),
    ],
    ridge_h: 3.2,
    moon: false,
    moonlight: 0.38,
    fog: Color::new(0.190, 0.175, 0.160, 1.0),
    fog_deep: Color::new(0.102, 0.093, 0.085, 1.0),
    fireflies: false,
    falling: true,
    trees: false,
    woods: crate::scenery::Woods::NONE,
    floor: crate::scenery::THIRST_FLOOR,
    light: crate::render::SkyLight {
        ambient: Vec3::new(0.3458, 0.3108, 0.3080),
        moon: Vec3::new(0.6878, 0.6531, 0.6048),
        rim: Vec3::new(0.612, 0.581, 0.539),
    },
};

/// 뿌리 아래(0392 2절 · 7절, 지하 320m): 가장 깊고 가장 어둡다 — 해 질 녘 남보라의 끝. 하늘 · 산등성이 · 안개는 짙은 남빛(242° — 보라의
/// 색상대 250° 앞에서 멈춘다)으로 빈 자리보다 한 톤 넘게 어둡고, 땅과 뿌리는 빛깔을 잃은 잿빛이다(`BELOW_FLOOR`). 바탕빛은 색상
/// 278°(채도 0.11 — 보라의 색상대에 들지 않는 옅음)로 울림(247°)과 빈 자리(309°) 사이의 남은 자리에 선다. 천장은 가장 높다
/// (×4.6 — 곧은 뿌리가 위에서 내려온다). 앞 지역의 장치는 저마다의 빛깔 그대로고(장치는 바탕을 따르지 않는다), 적의 색상 몫(0140)은
/// 비워 둔다. 떨어지는 것은 실 보푸라기(틀은 같다).
pub static BELOW: Env = Env {
    sky: [
        Color::new(0.040, 0.039, 0.056, 1.0),
        Color::new(0.058, 0.057, 0.082, 1.0),
        Color::new(0.050, 0.049, 0.070, 1.0),
        Color::new(0.035, 0.035, 0.050, 1.0),
        Color::new(0.026, 0.025, 0.036, 1.0),
        Color::new(0.018, 0.018, 0.026, 1.0),
    ],
    zenith: Color::new(0.015, 0.015, 0.021, 1.0),
    ridges: [
        (
            Color::new(0.064, 0.063, 0.086, 1.0),
            Color::new(0.099, 0.098, 0.134, 1.0),
        ),
        (
            Color::new(0.044, 0.044, 0.060, 1.0),
            Color::new(0.069, 0.069, 0.094, 1.0),
        ),
        (
            Color::new(0.029, 0.028, 0.039, 1.0),
            Color::new(0.046, 0.045, 0.062, 1.0),
        ),
    ],
    ridge_h: 4.6,
    moon: false,
    moonlight: 0.24,
    fog: Color::new(0.069, 0.069, 0.094, 1.0),
    fog_deep: Color::new(0.037, 0.036, 0.050, 1.0),
    fireflies: false,
    falling: true,
    trees: false,
    woods: crate::scenery::Woods::NONE,
    floor: crate::scenery::BELOW_FLOOR,
    light: crate::render::SkyLight {
        ambient: Vec3::new(0.2355, 0.2184, 0.2454),
        moon: Vec3::new(0.6323, 0.6301, 0.6633),
        rim: Vec3::new(0.5935, 0.5916, 0.6195),
    },
};

/// 서막 숲(0262, 땅 위 — 성소 바깥): 밤 숲의 이끼빛(바탕빛 132° — 성소의 푸른 잿빛 214°·정원의 청록 170°와 갈리게), 하늘은 짙은 물빛,
/// 산등성이는 겹겹의 검푸른 숲 그림자, 달·반딧불, 바위 단마다 나무가 빽빽하다. 밝기(선형 휘도)는 성소와 같게(0249 — 0.22).
pub static FOREST: Env = Env {
    sky: [
        Color::new(0.128, 0.176, 0.186, 1.0),
        Color::new(0.219, 0.283, 0.276, 1.0),
        Color::new(0.181, 0.24, 0.24, 1.0),
        Color::new(0.14, 0.19, 0.199, 1.0),
        Color::new(0.102, 0.142, 0.158, 1.0),
        Color::new(0.069, 0.099, 0.118, 1.0),
    ],
    zenith: Color::new(0.052, 0.076, 0.094, 1.0),
    ridges: [
        (
            Color::new(0.142, 0.193, 0.182, 1.0),
            Color::new(0.205, 0.268, 0.25, 1.0),
        ),
        (
            Color::new(0.099, 0.138, 0.13, 1.0),
            Color::new(0.158, 0.209, 0.193, 1.0),
        ),
        (
            Color::new(0.066, 0.094, 0.09, 1.0),
            Color::new(0.115, 0.155, 0.144, 1.0),
        ),
    ],
    ridge_h: 1.3,
    moon: true,
    moonlight: 0.95,
    fog: Color::new(0.2, 0.262, 0.252, 1.0),
    fog_deep: Color::new(0.128, 0.17, 0.166, 1.0),
    fireflies: true,
    falling: false,
    trees: true,
    woods: crate::scenery::Woods {
        share: 0.7,
        live: 0.8,
    },
    floor: crate::scenery::FOREST_FLOOR,
    light: crate::render::SkyLight {
        ambient: Vec3::new(0.185, 0.235, 0.195),
        moon: Vec3::new(0.585, 0.672, 0.66),
        rim: Vec3::new(0.552, 0.66, 0.602),
    },
};

/// 엔딩 뒤의 숲(0392 3절 6 — 같은 숲의 새벽): **빛과 하늘만 다르다** — 지평선이 살구빛으로 밝고 위로 갈수록 푸르다, 달과
/// 반딧불은 없다. 나무 · 바닥 · 산등성이의 꼴은 `FOREST` 그대로.
pub static FOREST_DAWN: Env = Env {
    sky: [
        Color::new(0.3, 0.27, 0.3, 1.0),
        Color::new(0.78, 0.56, 0.46, 1.0),
        Color::new(0.62, 0.52, 0.52, 1.0),
        Color::new(0.44, 0.46, 0.54, 1.0),
        Color::new(0.32, 0.38, 0.5, 1.0),
        Color::new(0.24, 0.3, 0.44, 1.0),
    ],
    zenith: Color::new(0.18, 0.24, 0.38, 1.0),
    ridges: [
        (
            Color::new(0.2, 0.22, 0.26, 1.0),
            Color::new(0.42, 0.36, 0.34, 1.0),
        ),
        (
            Color::new(0.15, 0.17, 0.21, 1.0),
            Color::new(0.3, 0.27, 0.28, 1.0),
        ),
        (
            Color::new(0.11, 0.13, 0.17, 1.0),
            Color::new(0.2, 0.2, 0.23, 1.0),
        ),
    ],
    moon: false,
    moonlight: 0.0,
    fog: Color::new(0.46, 0.4, 0.4, 1.0),
    fog_deep: Color::new(0.26, 0.26, 0.3, 1.0),
    fireflies: false,
    light: crate::render::SkyLight {
        ambient: Vec3::new(0.3, 0.3, 0.3),
        moon: Vec3::new(0.95, 0.8, 0.66),
        rim: Vec3::new(0.8, 0.62, 0.52),
    },
    ..FOREST
};

/// 이어 붙여도 이음매가 없는 점 무늬(정수 주파수 사인 합) → 세 단 알파(픽셀 그림처럼 계단).
fn fog_pixels(n: u16) -> Vec<u8> {
    let n = n as usize;
    let mut px = vec![255u8; n * n * 4];
    let tau = std::f32::consts::TAU;
    for y in 0..n {
        for x in 0..n {
            let (u, v) = (x as f32 / n as f32, y as f32 / n as f32);
            let f = 0.5
                + 0.22 * (tau * (2.0 * u + v)).sin_d()
                + 0.16 * (tau * (3.0 * u - 2.0 * v) + 1.3).sin_d()
                + 0.12 * (tau * (5.0 * v + u) + 2.1).sin_d();
            let a = if f > 0.74 {
                1.0
            } else if f > 0.5 {
                0.55
            } else {
                0.12
            };
            px[(y * n + x) * 4 + 3] = (a * 255.0) as u8;
        }
    }
    px
}

/// 판 하나: `y` 높이, 가운데 `c` 둘레를 바둑판으로, 무늬는 `shift`만큼 밀려 있다(바둑판째 민다 — 텍스처 감기 없이 흐름).
fn fog_layer(
    verts: &mut Vec<Vertex>,
    idx: &mut Vec<u16>,
    c: Vec2,
    y: f32,
    shift: Vec2,
    col: Color,
) {
    let n = (FOG_REACH / FOG_TILE).ceil() as i32;
    let ox = (c.x / FOG_TILE).floor() * FOG_TILE + shift.x.rem_euclid(FOG_TILE);
    let oz = (c.y / FOG_TILE).floor() * FOG_TILE + shift.y.rem_euclid(FOG_TILE);
    for j in -n..n {
        for i in -n..n {
            let x0 = ox + i as f32 * FOG_TILE;
            let z0 = oz + j as f32 * FOG_TILE;
            let base = verts.len() as u16;
            for (dx, dz) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)] {
                verts.push(Vertex::new(
                    x0 + dx * FOG_TILE,
                    y,
                    z0 + dz * FOG_TILE,
                    dx,
                    dz,
                    col,
                ));
            }
            idx.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        }
    }
}

/// 안개 판이 몇 장, 어느 높이에(위 → 아래). 걷는 땅 아래에 허공이 없으면 없다.
pub fn fog_heights(walk_min: f32, void_y: f32) -> Vec<f32> {
    let top = walk_min - FOG_CLEAR;
    let mut out = Vec::new();
    let mut y = top;
    while y > void_y + 0.05 {
        out.push(y);
        y -= FOG_GAP;
    }
    out
}

impl Backdrop {
    /// 높이 안개(E1). 불투명한 것을 다 그린 뒤에 — 깊은 판부터(위 판이 아래 판을 깊이로 막지 않게).
    pub fn fog(&mut self, batch: &mut Batch, center: Vec3, walk_min: f32, void_y: f32, time: f32) {
        let heights = fog_heights(walk_min, void_y);
        if heights.is_empty() {
            return;
        }
        let tex = self
            .fog_tex
            .get_or_insert_with(|| {
                let t = Texture2D::from_rgba8(FOG_TEX, FOG_TEX, &fog_pixels(FOG_TEX));
                t.set_filter(FilterMode::Nearest);
                t
            })
            .clone();
        let f = self.env.fog;
        let col = Color::new(f.r, f.g, f.b, FOG_ALPHA);
        for (k, &y) in heights.iter().enumerate().rev() {
            let a = k as f32 * 2.4 + 0.7;
            let shift = vec2(a.cos_d(), a.sin_d()) * FOG_DRIFT * time;
            let mut verts = Vec::new();
            let mut idx = Vec::new();
            fog_layer(
                &mut verts,
                &mut idx,
                vec2(center.x, center.z),
                y,
                shift,
                col,
            );
            batch.raw(&verts, &idx, Some(&tex), 1.0);
            batch.send();
        }
    }
}

/// 떠다니는 것 한 무리.
struct Drift {
    count: u32,
    /// 감아 도는 상자의 가로 반폭(m)·높이 범위.
    half: f32,
    y: (f32, f32),
    /// 흐름(m/s, 무리 전체)·흔들림 크기(m)·빠르기.
    flow: Vec3,
    wobble: f32,
    wobble_hz: f32,
    /// 점 크기(m)·빛무리 크기(0이면 없음)·빛.
    size: f32,
    halo: f32,
    color: Color,
    /// 깜빡임: 0이면 늘 켜짐, 아니면 켜지는 빠르기(Hz).
    blink_hz: f32,
    seed: u32,
    /// 바닥이 없는 칸(벽·허공) 위에서는 보이지 않는다(떨어지는 흙 — 천장에서 바닥으로 떨어지는 것).
    hide_off_ground: bool,
}

/// 흩날리는 잎(0142 — 나무가 있는 지역): 바람 쪽으로 비스듬히 흘러 내려오며 크게 흔들린다. 드물게(스물넷) — 바람이 "보이게"만.
const LEAVES: Drift = Drift {
    count: 24,
    half: 13.0,
    y: (0.2, 5.0),
    flow: Vec3::new(0.55, -0.45, 0.3),
    wobble: 0.5,
    wobble_hz: 0.33,
    size: 0.1,
    halo: 0.0,
    color: Color::new(0.50, 0.70, 0.60, 0.9),
    blink_hz: 0.0,
    seed: 47,
    hide_off_ground: false,
};

/// 반딧불: 풀 높이(0.3~1.8m), 바람 없이 헤매고, 몇 초마다 켜졌다 꺼진다. 빛무리로 둘레를 살짝 밝힌다.
const FIREFLIES: Drift = Drift {
    count: 40,
    half: 13.0,
    y: (0.3, 1.8),
    flow: Vec3::new(0.05, 0.0, 0.03),
    wobble: 0.6,
    wobble_hz: 0.18,
    size: 0.12,
    halo: 0.7,
    color: Color::new(1.0, 0.86, 0.42, 1.0),
    blink_hz: 0.22,
    seed: 11,
    hide_off_ground: false,
};
/// 달빛 먼지: 공중 높이까지(0.2~4m), 옅고 작게, 달 반대쪽으로 천천히 흐르며 가라앉는다.
const MOTES: Drift = Drift {
    count: 70,
    half: 14.0,
    y: (0.2, 4.0),
    flow: Vec3::new(0.12, -0.05, 0.06),
    wobble: 0.25,
    wobble_hz: 0.1,
    size: 0.07,
    halo: 0.0,
    color: Color::new(0.82, 0.82, 1.0, 0.7),
    blink_hz: 0.0,
    seed: 23,
    hide_off_ground: false,
};

/// 떨어지는 흙(땅속, 0118 T2): 천장 높이(6m)에서 곧게 떨어지는 작은 흙빛 점 — 위에 땅이 있다는 신호.
const FALLING: Drift = Drift {
    count: 36,
    half: 13.0,
    y: (0.1, 6.0),
    flow: Vec3::new(0.0, -0.9, 0.0),
    wobble: 0.05,
    wobble_hz: 0.3,
    size: 0.06,
    halo: 0.0,
    color: Color::new(0.62, 0.50, 0.42, 0.85),
    blink_hz: 0.0,
    seed: 31,
    hide_off_ground: true,
};

fn h01(i: u32, k: u32) -> f32 {
    let mut h = i.wrapping_mul(0x9E37_79B9) ^ k.wrapping_mul(0x85EB_CA6B);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    (h & 0xffff) as f32 / 65535.0
}

/// 무리의 `i`번째가 시각 `t`에 어디·얼마나 밝은가(0..1). 플레이어 `c`를 가운데 둔 상자에서 감아 돈다.
fn drift_at(d: &Drift, i: u32, c: Vec3, t: f32, ground: Option<&Ground>) -> (Vec3, f32) {
    let s = d.seed.wrapping_mul(1000) + i;
    let span = d.half * 2.0;
    let base = vec3(h01(s, 1) * span, 0.0, h01(s, 2) * span);
    let ph = h01(s, 3) * std::f32::consts::TAU;
    let w = d.wobble_hz * std::f32::consts::TAU * t;
    let wob = vec3((w + ph).sin_d(), 0.0, (w * 0.83 + ph * 1.7).cos_d()) * d.wobble;
    let moved = base + d.flow * t * (0.7 + 0.6 * h01(s, 4)) + wob;
    // 가로는 상자에서 감고(플레이어 기준), 높이는 범위 안에서 감는다(가라앉으면 위에서 다시).
    let lo = vec2(c.x - d.half, c.z - d.half);
    let x = lo.x + (moved.x - lo.x).rem_euclid(span);
    let z = lo.y + (moved.z - lo.y).rem_euclid(span);
    let hspan = d.y.1 - d.y.0;
    let y0 = h01(s, 5) * hspan + d.flow.y * t + 0.2 * (w * 1.3 + ph).sin_d();
    // 높이는 그 자리의 바닥에서 잰다(마을은 구역마다 바닥이 −1 ~ +4m, 성소 성벽길 +3m — 월드 0에서 재면 바닥에 묻혔다).
    // 바닥이 없는 칸(벽·허공): 떨어지는 흙은 만들지 않고(`hide_off_ground`), 다른 것은 월드 0 기준(허공 위 먼지·반딧불).
    let floor = ground.and_then(|g| {
        let p = vec3(x, 0.0, z);
        let (gx, gz) = g.cell_of(p)?;
        g.height_in(gx, gz, p)
    });
    if d.hide_off_ground && ground.is_some() && floor.is_none() {
        return (vec3(x, 0.0, z), 0.0);
    }
    let y = floor.unwrap_or(0.0) + d.y.0 + y0.rem_euclid(hspan);
    // 가장자리는 옅게(감아 돌 때 튀지 않게): 상자 끝 15%·높이 끝에서 0으로.
    let edge =
        |v: f32, a: f32, span: f32| ((v - a).min(a + span - v) / (span * 0.15)).clamp(0.0, 1.0);
    let mut k = edge(x, lo.x, span) * edge(z, lo.y, span) * edge(y, d.y.0, hspan);
    if d.blink_hz > 0.0 {
        let b = (d.blink_hz * std::f32::consts::TAU * t + ph * 3.0).sin_d();
        k *= ((b - 0.1) / 0.5).clamp(0.0, 1.0);
    }
    (vec3(x, y, z), k)
}

/// 카메라를 보는 판 하나.
fn billboard(
    verts: &mut Vec<Vertex>,
    idx: &mut Vec<u16>,
    p: Vec3,
    r: Vec3,
    u: Vec3,
    size: f32,
    col: Color,
) {
    let base = verts.len() as u16;
    let (r, u) = (r * size * 0.5, u * size * 0.5);
    for (q, uv) in [
        (p - r - u, vec2(0.0, 1.0)),
        (p + r - u, vec2(1.0, 1.0)),
        (p + r + u, vec2(1.0, 0.0)),
        (p - r + u, vec2(0.0, 0.0)),
    ] {
        verts.push(Vertex::new(q.x, q.y, q.z, uv.x, uv.y, col));
    }
    idx.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
}

/// 불똥의 빛깔: 나이 `k`(0..1)가 들수록 흰빛에서 호박빛으로 식으며 옅어진다. 피격 밝기(설정 0..1)는 진하기에 곱한다.
fn spark_color(k: f32, hit_flash: f32) -> Color {
    let k = k.clamp(0.0, 1.0);
    Color::new(
        1.0,
        1.0 - 0.35 * k,
        0.85 - 0.6 * k,
        (1.0 - k * k) * hit_flash,
    )
}

/// 날아가는 쪽으로 늘어난 빛줄 하나(0141): `a`(머리, 빛 `ca`)에서 `b`(꼬리, `cb`)까지, 폭 `w` — 카메라를 본다(`view` = 화면 안쪽).
#[allow(clippy::too_many_arguments)]
fn streak(
    verts: &mut Vec<Vertex>,
    idx: &mut Vec<u16>,
    a: Vec3,
    b: Vec3,
    w: f32,
    view: Vec3,
    ca: Color,
    cb: Color,
) {
    let side = (a - b).cross(view).normalize_or(Vec3::Y) * (w * 0.5);
    let base = verts.len() as u16;
    for (q, c) in [
        (a - side, ca),
        (a + side, ca),
        (b + side, cb),
        (b - side, cb),
    ] {
        verts.push(Vertex::new(q.x, q.y, q.z, 0.0, 0.0, c));
    }
    idx.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
}

/// 네 갈래 번쩍임(0141): 끝이 뾰족한 가로·세로 마름모 둘(가운데가 두껍다 — 네모 팔보다 "반짝"으로 읽힌다). `size` = 끝에서 끝.
fn star(
    verts: &mut Vec<Vertex>,
    idx: &mut Vec<u16>,
    p: Vec3,
    r: Vec3,
    u: Vec3,
    size: f32,
    col: Color,
) {
    // 팔 두께 = 크기의 6%(0242 — 사장 설문 "별(십자형태)이 너무 두꺼운듯": 13%는 십자 덩어리로 읽혔다).
    let (h, t) = (size * 0.5, size * 0.06);
    for (long, thin) in [(r, u), (u, r)] {
        let base = verts.len() as u16;
        for q in [p - long * h, p - thin * t, p + long * h, p + thin * t] {
            verts.push(Vertex::new(q.x, q.y, q.z, 0.0, 0.0, col));
        }
        idx.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
}

/// 먼지·재 덩이 한 장(0141): 속이 찬 원판 + 한 단 옅은 테 — 빛무리(가운데도 0.7)로 그리면 어두운 바닥에서 안 보였다.
fn puff_pixels(n: u16) -> Vec<u8> {
    let n = n as usize;
    let mut px = vec![255u8; n * n * 4];
    for y in 0..n {
        for x in 0..n {
            let d = vec2(
                x as f32 + 0.5 - n as f32 * 0.5,
                y as f32 + 0.5 - n as f32 * 0.5,
            )
            .length()
                / (n as f32 * 0.5);
            let a = if d < 0.62 {
                1.0
            } else if d < 0.95 {
                0.55
            } else {
                0.0
            };
            px[(y * n + x) * 4 + 3] = (a * 255.0) as u8;
        }
    }
    px
}

/// 빛무리 한 장(가운데 진하고 가장자리 0, 세 단 계단 — 픽셀 그림처럼).
fn halo_pixels(n: u16) -> Vec<u8> {
    let n = n as usize;
    let mut px = vec![255u8; n * n * 4];
    for y in 0..n {
        for x in 0..n {
            let d = vec2(
                x as f32 + 0.5 - n as f32 * 0.5,
                y as f32 + 0.5 - n as f32 * 0.5,
            )
            .length()
                / (n as f32 * 0.5);
            let a = if d < 0.3 {
                0.7
            } else if d < 0.6 {
                0.35
            } else if d < 1.0 {
                0.14
            } else {
                0.0
            };
            px[(y * n + x) * 4 + 3] = (a * 255.0) as u8;
        }
    }
    px
}

impl Backdrop {
    /// 떠다니는 것(E4): 반딧불·먼지. `right`·`up`은 카메라 화면의 오른쪽·위(월드).
    pub fn motes(
        &mut self,
        batch: &mut Batch,
        c: Vec3,
        right: Vec3,
        up: Vec3,
        time: f32,
        ground: Option<&Ground>,
    ) {
        let mut verts = Vec::new();
        let mut idx = Vec::new();
        let mut halos = Vec::new();
        let mut halo_idx = Vec::new();
        let env = self.env;
        let kinds = [
            Some(&MOTES),
            env.fireflies.then_some(&FIREFLIES),
            env.falling.then_some(&FALLING),
            env.trees.then_some(&LEAVES),
        ];
        for d in kinds.into_iter().flatten() {
            for i in 0..d.count {
                let (p, k) = drift_at(d, i, c, time, ground);
                let k = k * near_share(p, self.eye);
                if k <= 0.02 {
                    continue;
                }
                let col = Color::new(d.color.r, d.color.g, d.color.b, d.color.a * k);
                billboard(&mut verts, &mut idx, p, right, up, d.size, col);
                if d.halo > 0.0 {
                    billboard(&mut halos, &mut halo_idx, p, right, up, d.halo, col);
                }
            }
        }
        if !halos.is_empty() {
            let tex = self
                .halo_tex
                .get_or_insert_with(|| {
                    let t = Texture2D::from_rgba8(8, 8, &halo_pixels(8));
                    t.set_filter(FilterMode::Nearest);
                    t
                })
                .clone();
            batch.raw(&halos, &halo_idx, Some(&tex), 1.0);
            batch.send();
        }
        batch.raw(&verts, &idx, None, 1.0);
        batch.send();
    }
}

/// 화로 불티의 빛(밝게 떠올라 호박빛으로 식는다).
const SPARK_HOT: Color = Color::new(1.0, 0.92, 0.62, 1.0);
const SPARK_COOL: Color = Color::new(1.0, 0.55, 0.2, 1.0);

impl Backdrop {
    /// 이펙트 입자(0141): 사건의 입자(`parts` — 번쩍임·불티·먼지·재), 맞힌 자리의 불똥(월드 `sparks`), 화로에서 오르는 불티
    /// (`braziers` = 그릇 꼭대기 자리, 상태 없음). 모두 카메라를 보는 판 — 먼지·재만 계단진 원판 텍스처, 나머지는 네모 화소.
    /// 법선 패스 밖(선이 붙지 않는다). 따뜻하고 밝은 것은 마무리 패스(0140)가 번지게 한다.
    #[allow(clippy::too_many_arguments)]
    pub fn fx(
        &mut self,
        batch: &mut Batch,
        parts: &[crate::fx::Part],
        sparks: &[crate::world::Spark],
        hit_flash: f32,
        braziers: &[Vec3],
        right: Vec3,
        up: Vec3,
        time: f32,
    ) {
        use crate::fx::Shape;
        let view = right.cross(up);
        let (mut verts, mut idx) = (Vec::new(), Vec::new());
        let (mut puffs, mut puff_idx) = (Vec::new(), Vec::new());
        for p in parts {
            let (size, col) = (p.size_now(), p.color_now());
            match p.shape {
                Shape::Dot => billboard(&mut verts, &mut idx, p.pos, right, up, size, col),
                Shape::Puff => billboard(&mut puffs, &mut puff_idx, p.pos, right, up, size, col),
                Shape::Star => star(&mut verts, &mut idx, p.pos, right, up, size, col),
                // 진액 방울(0182): 빛줄과 같은 꼴이되 꼬리가 짧다(물방울이 늘어난 만큼만).
                Shape::Drop => {
                    let tail = p.pos - p.vel * 0.035;
                    let end = Color::new(col.r, col.g, col.b, col.a * 0.6);
                    streak(&mut verts, &mut idx, p.pos, tail, size, view, col, end);
                }
                // 바닥 얼룩(0182): 땅에 눕힌 계단진 원판 — 떨어질 때 가던 쪽으로 길쭉하게.
                Shape::Splat => {
                    let d = p.vel.normalize_or(Vec3::X);
                    let long = 1.0 + (p.vel.length() * 0.18).min(0.9);
                    let side = vec3(-d.z, 0.0, d.x);
                    billboard(&mut puffs, &mut puff_idx, p.pos, d * long, side, size, col);
                }
                Shape::Streak => {
                    let tail = p.pos - p.vel * 0.045;
                    let end = Color::new(col.r, col.g, col.b, 0.0);
                    streak(&mut verts, &mut idx, p.pos, tail, size, view, col, end);
                }
            }
        }
        // 불똥(2026-11-06 → 0141): 1px 선이던 것을 두 화소 굵기의 빛줄로 — 흰빛에서 호박빛으로 식으며 꼬리가 옅어진다.
        // 피격 밝기(설정)를 따른다 — 0이면 그리지 않는다.
        for sp in sparks.iter().filter(|_| hit_flash > 0.0) {
            let col = spark_color(sp.age / crate::world::SPARK_LIFE, hit_flash);
            let (w, tail) = if sp.big { (0.11, 0.055) } else { (0.08, 0.04) };
            let end = Color::new(col.r, col.g * 0.8, col.b * 0.6, 0.0);
            streak(
                &mut verts,
                &mut idx,
                sp.pos,
                sp.pos - sp.vel * tail,
                w,
                view,
                col,
                end,
            );
        }
        for (k, b) in braziers.iter().enumerate() {
            for i in 0..crate::fx::BRAZIER_EMBERS {
                let (off, a) = crate::fx::brazier_ember(k, i, time);
                let a = a * near_share(*b + off, self.eye);
                if a <= 0.02 {
                    continue;
                }
                // 위로 갈수록(주기의 뒤쪽) 식는다.
                let cool = (off.y / 1.6).clamp(0.0, 1.0);
                let col = Color::new(
                    SPARK_HOT.r + (SPARK_COOL.r - SPARK_HOT.r) * cool,
                    SPARK_HOT.g + (SPARK_COOL.g - SPARK_HOT.g) * cool,
                    SPARK_HOT.b + (SPARK_COOL.b - SPARK_HOT.b) * cool,
                    a,
                );
                billboard(&mut verts, &mut idx, *b + off, right, up, 0.07, col);
            }
        }
        if !puffs.is_empty() {
            let tex = self
                .puff_tex
                .get_or_insert_with(|| {
                    // 16칸: 락온 거리(1m ≈ 46px)에서 0.7m 덩이의 텍셀이 2px — 8칸이면 네모 벽돌처럼 보였다.
                    let t = Texture2D::from_rgba8(16, 16, &puff_pixels(16));
                    t.set_filter(FilterMode::Nearest);
                    t
                })
                .clone();
            // 입자 수 상한(`fx::HARD_CAP`)이라 한 번의 그리기 용량 안이다.
            batch.raw(&puffs, &puff_idx, Some(&tex), 1.0);
            batch.send();
        }
        if !verts.is_empty() {
            batch.raw(&verts, &idx, None, 1.0);
            batch.send();
        }
    }
}

/// 하늘 꼭대기 = 렌더 타깃을 지우는 빛(원통 위는 이것).
pub const ZENITH: Color = Color::new(0.07, 0.091, 0.14, 1.0);
/// 하늘 띠: (아래 높이각°, 위 높이각°) — 빛은 지역 환경(`Env::sky`). 땅 위는 지평선 바로 위가 가장 밝은 해 질 녘 띠.
const SKY_BANDS: [(f32, f32); 6] = [
    (-25.0, -3.0),
    (-3.0, 2.0),
    (2.0, 6.0),
    (6.0, 12.0),
    (12.0, 20.0),
    (20.0, 34.0),
];
const SKY_R: f32 = 160.0;
const SKY_SEGS: usize = 32;
/// 달: 거리·크기(m)·높이각(달빛이 오는 쪽 — 높이는 낮춘다: 빛 방향 45°는 어느 카메라에도 화면 밖이다).
/// 산등성이(가장 먼 겹 100m, 꼭대기 ≈ 11°)보다 멀어 그 뒤에 숨으므로, 달 쪽 둘레는 골짜기로 판다(`MOON_VALLEY`).
const MOON_DIST: f32 = 150.0;
const MOON_SIZE: f32 = 24.0;
const MOON_ELEV: f32 = 6.5;
/// 달 쪽 골짜기: 이 각(°) 안에서 산등성이가 낮아진다(가운데에서 높이 × `MOON_VALLEY_K`).
const MOON_VALLEY: f32 = 26.0;
const MOON_VALLEY_K: f32 = 0.25;

/// 달이 뜬 둘레 각(라디안, x = cos·z = sin) — 달빛이 오는 쪽.
fn moon_azimuth() -> f32 {
    let l = crate::render::LIGHT_DIR;
    l.z.atan2_d(l.x)
}
/// 산등성이 세 겹(스테이지 가운데 둘레): 반지름 = 스테이지 반폭 × 배, 땅 위 높이 범위(m). 빛은 `Env::ridges`.
struct Ridge {
    radius_k: f32,
    low: f32,
    high: f32,
    seed: u32,
}
const RIDGES: [Ridge; 3] = [
    Ridge {
        radius_k: 2.7,
        low: 11.0,
        high: 24.0,
        seed: 3,
    },
    Ridge {
        radius_k: 1.95,
        low: 7.0,
        high: 17.0,
        seed: 5,
    },
    Ridge {
        radius_k: 1.38,
        low: 3.0,
        high: 9.0,
        seed: 7,
    },
];
const RIDGE_SEGS: usize = 120;
const RIDGE_RIM: f32 = 0.7;
/// 뿌리 아치(가운데 겹): (가운데 쪽°, 벌어진 폭°, 높이 m, 굵기 m).
/// 높이는 숄더뷰 화면 위 끝(높이각 ≈ 12°, 72m에서 ≈ 20m) 안에 아치 꼭대기가 들게.
const ARCHES: [(f32, f32, f32, f32); 4] = [
    (-100.0, 24.0, 18.0, 4.8),
    (-66.0, 14.0, 12.0, 3.6),
    (40.0, 26.0, 20.0, 5.4),
    (160.0, 18.0, 15.0, 4.2),
];

/// 고리 둘레 높이: 주기 `n`칸의 값 잡음(이웃 칸 부드럽게 잇기) 두 겹 — 0..1.
fn ridge_noise(seed: u32, a: f32) -> f32 {
    let tau = std::f32::consts::TAU;
    let u = a.rem_euclid(tau) / tau;
    let oct = |n: u32, k: u32| {
        let x = u * n as f32;
        let i = x.floor() as u32 % n;
        let f = x - x.floor();
        let f = f * f * (3.0 - 2.0 * f);
        let a = h01(seed * 97 + k, i);
        let b = h01(seed * 97 + k, (i + 1) % n);
        a + (b - a) * f
    };
    (0.65 * oct(14, 1) + 0.35 * oct(41, 2)).clamp(0.0, 1.0)
}

/// 달(카메라를 보는 판 위의 다각형 — 텍스처 없이): 바깥부터 빛무리 세 단(옅게), 원판, 얼룩 둘. 지름 = `size`의 40%.
/// (처음엔 32칸 텍스처 판이었는데 이 자리(하늘 원통 바로 앞)에서 그려지지 않았다 — 같은 판을 텍스처 없이 그리면 보였다. 까닭은 못 찾음.)
fn moon_mesh(
    verts: &mut Vec<Vertex>,
    idx: &mut Vec<u16>,
    c: Vec3,
    right: Vec3,
    up: Vec3,
    size: f32,
) {
    let n = 16;
    let tau = std::f32::consts::TAU;
    let at = |o: Vec3, r: f32, k: usize| {
        let a = k as f32 / n as f32 * tau;
        o + (right * a.cos_d() + up * a.sin_d()) * r
    };
    // 고리(r0..r1)를 띠로.
    let mut ring = |o: Vec3, r0: f32, r1: f32, col: Color| {
        for k in 0..n {
            quad(
                verts,
                idx,
                [
                    at(o, r0, k),
                    at(o, r1, k),
                    at(o, r1, k + 1),
                    at(o, r0, k + 1),
                ],
                col,
            );
        }
    };
    let h = size * 0.5;
    ring(c, h * 0.75, h, Color::new(0.50, 0.58, 0.75, 0.07));
    ring(c, h * 0.55, h * 0.75, Color::new(0.56, 0.63, 0.80, 0.16));
    ring(c, h * 0.4, h * 0.55, Color::new(0.66, 0.72, 0.86, 0.35));
    ring(c, 0.0, h * 0.4, Color::new(0.93, 0.96, 1.0, 1.0));
    // 얼룩(원판 위, 카메라 쪽으로 조금 — 150m에서는 깊이 한 칸이 몇 m라 같은 칸이면 그리는 차례로 덮는다).
    let toward = right.cross(up);
    for (dx, dy, r) in [(-0.16, -0.09, 0.16), (0.19, 0.19, 0.11)] {
        let o = c + (right * dx + up * dy) * h + toward * 2.0;
        ring(o, 0.0, h * r, Color::new(0.78, 0.82, 0.90, 1.0));
    }
}

fn quad(verts: &mut Vec<Vertex>, idx: &mut Vec<u16>, q: [Vec3; 4], col: Color) {
    let base = verts.len() as u16;
    for p in q {
        verts.push(Vertex::new(p.x, p.y, p.z, 0.0, 0.0, col));
    }
    idx.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
}

/// 뿌리 아치 하나: 원 둘레(반지름 `rad`)를 따라 펼친 면에서 사인 곡선, 굵기는 곡선에 수직으로(가파른 다리가 실처럼 가늘어지지 않게),
/// 밑동이 굵고 꼭대기가 가늘다. 두 다리는 `bottom`까지 내린다. 위쪽 가장자리에 달빛 테.
fn arch_quads(
    verts: &mut Vec<Vertex>,
    idx: &mut Vec<u16>,
    (c, span, h, w): (f32, f32, f32, f32),
    rad: f32,
    bottom: f32,
    body: Color,
    rim: Color,
) {
    let pi = std::f32::consts::PI;
    let len = rad * span.to_radians();
    let n = 24;
    // 곡선 위 점(둘레 거리 x, 높이 y)과 위쪽 법선.
    let at = |s: f32| -> (Vec2, Vec2, f32) {
        let p = vec2((s - 0.5) * len, (pi * s).sin_d() * h);
        let t = vec2(len, pi * h * (pi * s).cos_d()).normalize();
        let nrm = vec2(-t.y, t.x);
        let th = w * (1.0 - 0.45 * (pi * s).sin_d());
        (p, nrm, th)
    };
    let to3 = |q: Vec2| {
        let a = c.to_radians() + q.x / rad;
        vec3(a.cos_d() * rad, q.y, a.sin_d() * rad)
    };
    let edge = |s: f32| {
        let (p, nrm, th) = at(s);
        let mut lo = p - nrm * th * 0.5;
        if s <= 0.0 || s >= 1.0 {
            lo.y = bottom;
        }
        let hi = p + nrm * th * 0.5;
        let rim_lo = p + nrm * (th * 0.5 - 0.6);
        (to3(lo), to3(rim_lo), to3(hi))
    };
    let mut prev = edge(0.0);
    for j in 1..=n {
        let cur = edge(j as f32 / n as f32);
        quad(verts, idx, [prev.0, cur.0, cur.1, prev.1], body);
        quad(verts, idx, [prev.1, cur.1, cur.2, prev.2], rim);
        prev = cur;
    }
}

/// 산등성이 한 겹의 꼭대기 높이(땅 위 m) — `a`는 둘레 각(라디안).
fn ridge_top(r: &Ridge, a: f32) -> f32 {
    let tau = std::f32::consts::TAU;
    let d = ((a - moon_azimuth()).rem_euclid(tau) - tau * 0.5).abs();
    let off = (tau * 0.5 - d).to_degrees(); // 달 쪽에서 몇 도
    let t = (1.0 - off / MOON_VALLEY).clamp(0.0, 1.0);
    let valley = 1.0 - (1.0 - MOON_VALLEY_K) * t * t * (3.0 - 2.0 * t);
    (r.low + (r.high - r.low) * ridge_noise(r.seed, a)) * valley
}

impl Backdrop {
    /// 원경(E2). 땅·벽보다 먼저 그린다. `eye`는 카메라 자리, `right`·`up`은 화면 오른쪽·위, `half`는 스테이지 반폭(가운데 = 원점).
    pub fn sky(
        &mut self,
        batch: &mut Batch,
        eye: Vec3,
        right: Vec3,
        up: Vec3,
        half: f32,
        base_y: f32,
    ) {
        let tau = std::f32::consts::TAU;
        // 하늘 띠.
        let mut verts = Vec::new();
        let mut idx = Vec::new();
        let env = self.env;
        for (b, &(e0, e1)) in SKY_BANDS.iter().enumerate() {
            let col = env.sky[b];
            let (y0, y1) = (
                SKY_R * e0.to_radians().tan_d(),
                SKY_R * e1.to_radians().tan_d(),
            );
            for i in 0..SKY_SEGS {
                let (a0, a1) = (
                    i as f32 / SKY_SEGS as f32 * tau,
                    (i + 1) as f32 / SKY_SEGS as f32 * tau,
                );
                let p = |a: f32, y: f32| eye + vec3(a.cos_d() * SKY_R, y, a.sin_d() * SKY_R);
                quad(
                    &mut verts,
                    &mut idx,
                    [p(a0, y0), p(a1, y0), p(a1, y1), p(a0, y1)],
                    col,
                );
            }
        }
        batch.raw(&verts, &idx, None, 1.0);
        batch.send();
        // 달(달빛이 오는 쪽) — 땅속엔 없다.
        if !env.moon {
            self.ridges(batch, half, base_y);
            return;
        }
        let az = moon_azimuth();
        let flat = vec2(az.cos_d(), az.sin_d());
        let e = MOON_ELEV.to_radians();
        let dir = vec3(flat.x * e.cos_d(), e.sin_d(), flat.y * e.cos_d());
        let mut mv = Vec::new();
        let mut mi = Vec::new();
        moon_mesh(
            &mut mv,
            &mut mi,
            eye + dir * MOON_DIST,
            right,
            up,
            MOON_SIZE,
        );
        batch.raw(&mv, &mi, None, 1.0);
        batch.send();
        self.ridges(batch, half, base_y);
    }

    /// 산등성이 세 겹(먼 것부터) + 뿌리 아치(가운데 겹 앞). 빛·높이는 지역 환경에서.
    fn ridges(&mut self, batch: &mut Batch, half: f32, base_y: f32) {
        let tau = std::f32::consts::TAU;
        let env = self.env;
        let bottom = base_y - 6.0;
        for (k, r) in RIDGES.iter().enumerate() {
            let mut verts = Vec::new();
            let mut idx = Vec::new();
            let rad = half * r.radius_k;
            for i in 0..RIDGE_SEGS {
                let (a0, a1) = (
                    i as f32 / RIDGE_SEGS as f32 * tau,
                    (i + 1) as f32 / RIDGE_SEGS as f32 * tau,
                );
                let at = |a: f32, y: f32| vec3(a.cos_d() * rad, y, a.sin_d() * rad);
                let (t0, t1) = (
                    ridge_top(r, a0) * env.ridge_h,
                    ridge_top(r, a1) * env.ridge_h,
                );
                quad(
                    &mut verts,
                    &mut idx,
                    [
                        at(a0, bottom),
                        at(a1, bottom),
                        at(a1, t1 - RIDGE_RIM),
                        at(a0, t0 - RIDGE_RIM),
                    ],
                    env.ridges[k].0,
                );
                quad(
                    &mut verts,
                    &mut idx,
                    [
                        at(a0, t0 - RIDGE_RIM),
                        at(a1, t1 - RIDGE_RIM),
                        at(a1, t1),
                        at(a0, t0),
                    ],
                    env.ridges[k].1,
                );
            }
            if k == 1 {
                for &arch in &ARCHES {
                    arch_quads(
                        &mut verts,
                        &mut idx,
                        arch,
                        rad * 0.97,
                        bottom,
                        env.ridges[k].0,
                        env.ridges[k].1,
                    );
                }
            }
            batch.raw(&verts, &idx, None, 1.0);
            batch.send();
        }
    }
}

/// 잔불 조각(0064 M1): 도는 작은 팔면체(위는 밝은 호박, 아래는 짙게) + 빛무리 판. 스스로 빛나는 것이라 빛을 받지 않는다.
const EMBER_SIZE: f32 = 0.13;
const EMBER_HALO: f32 = 0.55;
const EMBER_TOP: Color = Color::new(1.0, 0.78, 0.32, 1.0);
const EMBER_BOTTOM: Color = Color::new(0.85, 0.42, 0.14, 1.0);
const EMBER_GLOW: Color = Color::new(1.0, 0.7, 0.3, 0.9);

impl Backdrop {
    /// 떨어진 잔불 조각들(월드 `drops`).
    pub fn embers(
        &mut self,
        batch: &mut Batch,
        drops: &[crate::ember::Ember],
        right: Vec3,
        up: Vec3,
        time: f32,
    ) {
        if drops.is_empty() {
            return;
        }
        let mut verts = Vec::new();
        let mut idx = Vec::new();
        let mut halos = Vec::new();
        let mut halo_idx = Vec::new();
        for (k, e) in drops.iter().enumerate() {
            let spin = time * 3.0 + k as f32 * 1.7;
            let (sx, sz) = (spin.cos_d() * EMBER_SIZE, spin.sin_d() * EMBER_SIZE);
            let ring = [
                e.pos + vec3(sx, 0.0, sz),
                e.pos + vec3(-sz, 0.0, sx),
                e.pos + vec3(-sx, 0.0, -sz),
                e.pos + vec3(sz, 0.0, -sx),
            ];
            let (top, bottom) = (
                e.pos + Vec3::Y * EMBER_SIZE * 1.4,
                e.pos - Vec3::Y * EMBER_SIZE * 1.4,
            );
            for i in 0..4 {
                let (a, b) = (ring[i], ring[(i + 1) % 4]);
                let base = verts.len() as u16;
                for (p, c) in [
                    (top, EMBER_TOP),
                    (a, EMBER_TOP),
                    (b, EMBER_TOP),
                    (bottom, EMBER_BOTTOM),
                    (b, EMBER_BOTTOM),
                    (a, EMBER_BOTTOM),
                ] {
                    verts.push(Vertex::new(p.x, p.y, p.z, 0.0, 0.0, c));
                }
                idx.extend_from_slice(&[base, base + 1, base + 2, base + 3, base + 4, base + 5]);
            }
            billboard(
                &mut halos,
                &mut halo_idx,
                e.pos,
                right,
                up,
                EMBER_HALO,
                EMBER_GLOW,
            );
        }
        let tex = self
            .halo_tex
            .get_or_insert_with(|| {
                let t = Texture2D::from_rgba8(8, 8, &halo_pixels(8));
                t.set_filter(FilterMode::Nearest);
                t
            })
            .clone();
        batch.raw(&halos, &halo_idx, Some(&tex), 1.0);
        batch.send();
        batch.raw(&verts, &idx, None, 1.0);
        batch.send();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 맞힌 자리의 불똥은 피격 밝기를 따른다: 100%는 원래 빛 그대로, 줄이면 빛깔은 두고 옅어지기만, 0%면 보이지 않는다.
    /// 0399: 카메라 코앞의 불티 · 티끌은 사라지고, 몇 m 밖의 것은 그대로다.
    #[test]
    fn motes_vanish_right_before_the_lens() {
        let eye = vec3(1.0, 2.0, 3.0);
        assert_eq!(near_share(eye + Vec3::X * 0.5, eye), 0.0);
        assert_eq!(near_share(eye + Vec3::X * 2.0, eye), 1.0);
        assert_eq!(near_share(eye, Vec3::MAX), 1.0);
    }

    #[test]
    fn hit_sparks_follow_the_hit_flash_setting() {
        assert_eq!(spark_color(0.0, 1.0), Color::new(1.0, 1.0, 0.85, 1.0));
        let (full, half) = (spark_color(0.3, 1.0), spark_color(0.3, 0.5));
        assert_eq!((full.r, full.g, full.b), (half.r, half.g, half.b));
        assert!((half.a - full.a * 0.5).abs() < 1e-6);
        assert_eq!(spark_color(0.3, 0.0).a, 0.0);
    }

    #[test]
    fn height_fog_stays_below_the_lowest_walkable_ground_and_above_the_void() {
        // 걷는 땅 0, 허공 −2.5: 판은 −0.3부터 0.5m마다, 허공 판 위에서 멈춘다.
        let h = fog_heights(0.0, -2.5);
        assert_eq!(h.len(), 5);
        assert!((h[0] + FOG_CLEAR).abs() < 1e-6);
        assert!(h.iter().all(|&y| y < 0.0 && y > -2.5));
        assert!(h.windows(2).all(|w| w[0] > w[1]));
        // 꺼진 광장(−1m)을 걸을 수 있으면 그 아래부터.
        assert!(fog_heights(-1.0, -2.5)
            .iter()
            .all(|&y| y <= -1.0 - FOG_CLEAR + 1e-6));
        // 걷는 땅 바로 아래가 허공 판이면 없다.
        assert!(fog_heights(0.0, -0.03).is_empty());
    }

    #[test]
    fn the_fog_pattern_tiles_without_a_seam() {
        let n = FOG_TEX as usize;
        let px = fog_pixels(FOG_TEX);
        let a = |x: usize, y: usize| px[((y % n) * n + (x % n)) * 4 + 3] as i32;
        // 오른쪽 끝 → 왼쪽 처음, 아래 끝 → 위 처음이 이웃끼리처럼 이어진다(세 단 계단이라 한 단까지만 차이).
        let jump = (0..n).map(|y| (a(n - 1, y) - a(0, y)).abs()).max().unwrap();
        let inner = (0..n)
            .map(|y| (a(n / 2, y) - a(n / 2 + 1, y)).abs())
            .max()
            .unwrap();
        assert!(jump <= inner.max(120), "seam {jump} vs inner {inner}");
        // 세 단만.
        let mut levels: Vec<i32> = (0..n * n).map(|i| px[i * 4 + 3] as i32).collect();
        levels.sort();
        levels.dedup();
        assert!(levels.len() <= 3);
    }

    #[test]
    fn drifting_specks_stay_in_a_box_around_the_player_and_fade_at_its_edges() {
        for d in [&MOTES, &FIREFLIES, &FALLING] {
            for c in [Vec3::ZERO, vec3(37.0, 0.0, -12.5)] {
                for t in [0.0, 13.7, 600.0] {
                    for i in 0..d.count {
                        let (p, k) = drift_at(d, i, c, t, None);
                        assert!(
                            (p.x - c.x).abs() <= d.half + 1e-3
                                && (p.z - c.z).abs() <= d.half + 1e-3
                        );
                        assert!(p.y >= d.y.0 - 1e-3 && p.y <= d.y.1 + 1e-3);
                        assert!((0.0..=1.0).contains(&k));
                    }
                }
            }
        }
        // 감아 도는 자리(상자 끝)에서는 보이지 않는다 — 튀어 나타나지 않게.
        let edge_k: f32 = (0..2000)
            .map(|n| drift_at(&MOTES, 3, Vec3::ZERO, n as f32 * 0.37, None))
            .filter(|(p, _)| p.x.abs() > MOTES.half * 0.99)
            .map(|(_, k)| k)
            .fold(0.0, f32::max);
        assert!(edge_k < 0.1, "{edge_k}");
    }

    #[test]
    fn falling_dust_tracks_each_walkable_surface_and_stays_below_its_ceiling() {
        for floor in [-1.0, 0.0, 2.5, 4.0] {
            let ground = Ground::new(1, 1, 100.0, vec![crate::ground::Cell::Flat(floor)]);
            for t in [0.0, 13.7, 600.0] {
                for i in 0..FALLING.count {
                    let (p, k) = drift_at(&FALLING, i, Vec3::ZERO, t, Some(&ground));
                    assert!(p.y >= floor + 0.1 - 1e-4, "floor={floor}, y={}", p.y);
                    assert!(p.y <= floor + 6.0 + 1e-4, "floor={floor}, y={}", p.y);
                    assert!((0.0..=1.0).contains(&k));
                }
            }
        }
    }

    /// 달빛 먼지·반딧불도 바닥을 따른다(높은 단에서 바닥에 묻히지 않게) — 바닥 없는 칸에서도 보인다(허공 위 먼지).
    #[test]
    fn every_drift_rises_from_the_local_floor() {
        let high = Ground::new(1, 1, 100.0, vec![crate::ground::Cell::Flat(4.0)]);
        let solid = Ground::new(1, 1, 100.0, vec![crate::ground::Cell::Solid]);
        for d in [&MOTES, &FIREFLIES] {
            for i in 0..d.count {
                let (p, _) = drift_at(d, i, Vec3::ZERO, 7.3, Some(&high));
                assert!(p.y >= 4.0 + d.y.0 - 1e-4, "seed {}: {}", d.seed, p.y);
            }
            let shown = (0..d.count).any(|i| drift_at(d, i, Vec3::ZERO, 7.3, Some(&solid)).1 > 0.0);
            assert!(shown, "seed {}: not hidden over solid cells", d.seed);
        }
    }

    #[test]
    fn falling_dust_is_hidden_over_solid_cells() {
        let ground = Ground::new(1, 1, 100.0, vec![crate::ground::Cell::Solid]);
        let (_, alpha) = drift_at(&FALLING, 0, Vec3::ZERO, 0.0, Some(&ground));
        assert_eq!(alpha, 0.0);
    }

    #[test]
    fn fireflies_blink_and_are_not_all_lit_at_once() {
        let lit = |t: f32| {
            (0..FIREFLIES.count)
                .filter(|&i| drift_at(&FIREFLIES, i, vec3(0.0, 0.0, 0.0), t, None).1 > 0.5)
                .count()
        };
        let counts: Vec<usize> = (0..40).map(|n| lit(n as f32 * 0.5)).collect();
        assert!(
            counts.iter().all(|&n| n < FIREFLIES.count as usize),
            "{counts:?}"
        );
        assert!(counts.iter().any(|&n| n > 0), "{counts:?}");
    }

    #[test]
    fn the_backdrop_stays_inside_the_far_clip_from_anywhere_on_the_stage() {
        // 먼 클립 200m(camera.rs). 스테이지 끝(반폭 37m) + 카메라 거리 ~12m에서도 가장 먼 산등성이·하늘 원통 위 끝·달이 안에.
        let half = 37.0;
        let cam_off = half * 2f32.sqrt() + 12.0;
        let far = RIDGES.iter().map(|r| half * r.radius_k).fold(0.0, f32::max) + cam_off;
        assert!(far < 195.0, "{far}");
        let top = SKY_BANDS
            .iter()
            .map(|b| b.1)
            .fold(-90.0, f32::max)
            .to_radians();
        assert!(SKY_R / top.cos_d() < 198.0);
        assert!(MOON_DIST + MOON_SIZE < SKY_R + 20.0 && MOON_DIST < SKY_R);
        // 산등성이는 겹마다 멀수록 높다(뒤 겹이 앞 겹 위로 보인다), 하늘 띠는 빈틈 없이 이어진다.
        assert!(RIDGES
            .windows(2)
            .all(|w| w[0].radius_k > w[1].radius_k && w[0].high > w[1].high));
        assert!(SKY_BANDS.windows(2).all(|w| (w[0].1 - w[1].0).abs() < 1e-6));
        // 가장 가까운 겹도 스테이지 모서리 밖.
        let corner = (25.0f32.powi(2) + 37.0f32.powi(2)).sqrt();
        assert!(half * RIDGES[2].radius_k > corner);
    }

    #[test]
    fn the_moon_rises_in_a_valley_above_every_ridge() {
        // 달 아래 끝(높이각 − 반지름)이 그 쪽 산등성이 꼭대기들보다 높다(카메라 높이 4.5m, 스테이지 가운데에서).
        let az = moon_azimuth();
        let moon_low = MOON_ELEV - (MOON_SIZE * 0.2 / MOON_DIST).atan_d().to_degrees();
        for r in &RIDGES {
            let rad = 37.0 * r.radius_k;
            let top = ((ridge_top(r, az) - 4.5) / rad).atan_d().to_degrees();
            assert!(
                top < moon_low,
                "ridge {} top {top}° vs moon {moon_low}°",
                r.seed
            );
        }
        // 골짜기 밖은 원래 높이.
        let far = &RIDGES[0];
        let a = az + std::f32::consts::PI;
        assert!(
            (ridge_top(far, a) - (far.low + (far.high - far.low) * ridge_noise(far.seed, a))).abs()
                < 1e-4
        );
    }

    /// 0249: 세계(하늘·안개·땅·빛)는 주인공과 생물의 색상대를 밟지 않는다 — 망토·침식 뿌리의 보라(250~340°)와 위험 예고의 빨강
    /// (345~15°)은 채도 0.12 위로 쓰지 않고, 불빛·눈빛·갈 곳의 호박색(15~55°)은 흙빛(채도 0.26 아래)으로만.
    /// (생물 쪽 값은 모델 텍스처에서 잰 것: 방랑자 270~330°, 적·보스의 뿌리 270~300°·눈과 핵 30~60°, 결정 0249.)
    #[test]
    fn world_colors_keep_off_the_creatures_hues() {
        fn hsv(r: f32, g: f32, b: f32) -> (f32, f32) {
            let (mx, mn) = (r.max(g).max(b), r.min(g).min(b));
            let s = if mx > 0.0 { (mx - mn) / mx } else { 0.0 };
            if mx - mn < 1e-6 {
                return (0.0, s);
            }
            let h = if mx == r {
                60.0 * ((g - b) / (mx - mn)).rem_euclid(6.0)
            } else if mx == g {
                60.0 * ((b - r) / (mx - mn) + 2.0)
            } else {
                60.0 * ((r - g) / (mx - mn) + 4.0)
            };
            (h, s)
        }
        for (name, env) in [
            ("성소", &SURFACE),
            ("마을", &UNDERGROUND),
            ("정원", &GARDEN),
            ("작업층", &WORKS),
            ("숲", &FOREST),
            ("울림", &RESONANCE),
            ("안쪽", &INNER),
            ("빈 자리", &SEAT),
            ("목마른 뿌리", &THIRST),
            ("뿌리 아래", &BELOW),
        ] {
            let f = env.floor;
            let l = env.light;
            let mut all: Vec<(&str, f32, f32, f32)> = vec![
                ("zenith", env.zenith.r, env.zenith.g, env.zenith.b),
                ("fog", env.fog.r, env.fog.g, env.fog.b),
                ("fog_deep", env.fog_deep.r, env.fog_deep.g, env.fog_deep.b),
                ("ambient", l.ambient.x, l.ambient.y, l.ambient.z),
                ("moon", l.moon.x, l.moon.y, l.moon.z),
                ("rim", l.rim.x, l.rim.y, l.rim.z),
            ];
            for c in env.sky {
                all.push(("sky", c.r, c.g, c.b));
            }
            for (a, b) in env.ridges {
                all.push(("ridge", a.r, a.g, a.b));
                all.push(("ridge top", b.r, b.g, b.b));
            }
            for (k, c) in [
                ("slab", f.slab),
                ("moss_slab", f.moss_slab),
                ("dirt", f.dirt),
                ("mortar", f.mortar),
                ("mortar_calm", f.mortar_calm),
                ("wall", f.wall),
                ("wall_top", f.wall_top),
                ("rock", f.rock),
                ("rock_top", f.rock_top),
                ("pit", f.pit),
                ("ledge", f.ledge),
                ("edge", f.edge),
            ] {
                all.push((k, c.r, c.g, c.b));
            }
            if let Some(g) = f.ground {
                all.push(("ground moss", g.moss.r, g.moss.g, g.moss.b));
                all.push(("gravel", g.gravel.r, g.gravel.g, g.gravel.b));
            }
            for (k, r, g, b) in all {
                let (h, s) = hsv(r, g, b);
                let violet = (250.0..=340.0).contains(&h) && s > 0.12;
                let red = (h >= 345.0 || h <= 15.0) && s > 0.12;
                let amber = (15.0..=55.0).contains(&h) && s > 0.26;
                assert!(
                    !(violet || red || amber),
                    "{name} {k}: {h:.0}° 채도 {s:.2} — 생물의 색상대"
                );
            }
        }
    }

    /// 0249: 지역마다 분위기가 다르다 — 바탕빛(땅속에서 화면을 물들이는 빛)의 색상이 서로 30° 넘게 떨어져 있다.
    #[test]
    fn each_region_has_its_own_light() {
        let hue = |v: Vec3| {
            let (mx, mn) = (v.max_element(), v.min_element());
            let d = mx - mn;
            if mx == v.x {
                60.0 * ((v.y - v.z) / d).rem_euclid(6.0)
            } else if mx == v.y {
                60.0 * ((v.z - v.x) / d + 2.0)
            } else {
                60.0 * ((v.x - v.y) / d + 4.0)
            }
        };
        let envs = [
            &SURFACE,
            &UNDERGROUND,
            &GARDEN,
            &WORKS,
            &FOREST,
            &RESONANCE,
            &INNER,
            &SEAT,
            &THIRST,
            &BELOW,
        ];
        for (i, a) in envs.iter().enumerate() {
            for b in &envs[i + 1..] {
                let d = (hue(a.light.ambient) - hue(b.light.ambient)).abs();
                let d = d.min(360.0 - d);
                // 색상환은 아홉 지역이 다 찼다(0400): 색상이 가까우면 밝기로 갈린다.
                let k = floor_light(a) / floor_light(b);
                assert!(
                    d > 30.0 || k.max(1.0 / k) >= 1.25,
                    "바탕빛 색상이 {d:.0}° · 바닥 밝기가 {k:.2}배만 다르다"
                );
            }
        }
    }

    /// 달빛을 받는 바닥의 밝기(휘도) — 석판과 흙을 드러난 몫(`bare`)대로 섞고 바탕빛 + 위를 보는 면의 달빛을 곱한다.
    fn floor_light(e: &Env) -> f32 {
        let lum = |r: f32, g: f32, b: f32| 0.2126 * r + 0.7152 * g + 0.0722 * b;
        let up = crate::render::LIGHT_DIR.normalize().y;
        let l = e.light.ambient + e.light.moon * (e.moonlight * up);
        let f = e.floor;
        let of = |c: Color| lum(c.r * l.x, c.g * l.y, c.b * l.z);
        of(f.slab) * (1.0 - f.bare) + of(f.dirt) * f.bare
    }

    /// 이어진 지역은 바닥의 밝기가 갈린다(0400): 흑백으로 보아도 문을 지나면 다른 곳이다.
    #[test]
    fn neighbouring_regions_differ_in_floor_brightness() {
        for (name, a, b) in [
            ("작업층 → 울림", &WORKS, &RESONANCE),
            ("울림 → 안쪽", &RESONANCE, &INNER),
            ("안쪽 → 빈 자리", &INNER, &SEAT),
            ("빈 자리 → 목마른 뿌리", &SEAT, &THIRST),
            ("목마른 뿌리 → 뿌리 아래", &THIRST, &BELOW),
        ] {
            let k = floor_light(b) / floor_light(a);
            assert!(k.max(1.0 / k) >= 1.2, "{name}: {k:.2}배");
        }
    }

    /// 벽과 바닥의 차례가 두 지역에서 거꾸로다(0400): 울림은 바닥이 벽보다 밝고(어두운 돌벽), 안쪽은 벽이 바닥보다 밝다(뿌리 벽).
    #[test]
    fn walls_and_floors_trade_places_between_the_two_regions() {
        let v = |c: Color| c.r.max(c.g).max(c.b);
        assert!(v(RESONANCE.floor.slab) > v(RESONANCE.floor.wall) * 1.3);
        assert!(v(INNER.floor.wall) > v(INNER.floor.slab) * 1.05);
    }
}
