//! 스테이지 그림(0019): 레벨(`stage::Level`)을 한 번 굽는다 — 바닥 석판·벽 덩어리·소품 모델을 정점으로 만들고 빛(달빛 + 화로)을
//! 정점 색에 미리 곱해 둔다(움직이지 않으니 매 프레임 다시 셀 까닭이 없다). 기본 셰이더가 법선을 안 읽어 빛은 정점 색이 전부다
//! (KB reference/macroquad/3d-rendering.md).
//!
//! 가림: 벽 칸·소품마다 상자를 들고 있어, 카메라와 플레이어 사이를 막으면 그 덩어리만 옅게 그린다(0008의 기둥 옅어짐 그대로).
use crate::det::Det;
use macroquad::prelude::*;

use crate::ground::Ground;
use crate::models::Library;
use crate::render::{lit, Batch};
use crate::shade::Occluders;
use crate::shore::{Shore, SHORE_BANK, SHORE_DEPTH};
use crate::stage::{Level, Light, PropKind, CELL, WALL_H};
use crate::tread::{Grid, Tread, Wear, Weave};
use crate::tuning::GROUND_STEP;
use crate::world::Aabb;

/// 굽힌 덩어리 하나(정점은 이미 빛을 받았다).
pub struct Piece {
    pub verts: Vec<Vertex>,
    pub idx: Vec<u16>,
    pub tex: Option<Texture2D>,
    /// 가림 판정 상자(None이면 가리지 않는다 — 바닥).
    pub aabb: Option<Aabb>,
    pub fade: f32,
    /// 빛 지도 바닥(0044) — 캐릭터 그림자 재질로 그린다(0045).
    pub lightmap: bool,
}

impl Piece {
    /// 빈 덩어리(가림 상자 없음).
    pub fn empty() -> Piece {
        empty(None)
    }
}

pub struct Scenery {
    /// 머리 위의 것(0398 — `overhead`): 시점의 몫으로 옅어지므로 상주 묶음에 들지 않고 늘 배치로 그린다.
    pub over: Vec<crate::overhead::Bit>,
    pub pieces: Vec<Piece>,
    pub lights: Vec<Light>,
    /// 바깥 허공 판의 반폭.
    pub extent: f32,
    /// 허공 판의 높이(가장 깊은 꺼진 땅보다 아래, 0035).
    pub void_y: f32,
    /// 걸을 수 있는 가장 낮은 땅(높이 안개는 이보다 아래에만, 0063).
    pub walk_min: f32,
    /// 달빛 가림 높이 지도(0044) — 구운 뒤에도 둔다: 그늘에 선 배우가 달빛을 덜 받게(0140, `render::actor_moon`).
    pub occ: std::rc::Rc<Occluders>,
    /// 덩어리마다 시야 거르기 상자(0258 — `pieces`와 같은 차례): 구운 정점의 범위 + 바람에 흔들리는 몫(`SWAY_PAD`).
    pub bounds: Vec<(Vec3, Vec3)>,
}

/// 바람에 흔들리는 정점이 구운 자리에서 벗어나는 가장 큰 거리(m, `WIND_VS` — 밟혀 눕기 0.34 + 돌풍 0.17)보다 넉넉히.
pub const SWAY_PAD: f32 = 0.6;

/// 칸 자리로 정하는 0..1 값(같은 지도 = 같은 그림).
fn hash(x: usize, z: usize, k: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(73_856_093)
        ^ (z as u32).wrapping_mul(19_349_663)
        ^ k.wrapping_mul(83_492_791);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^= h >> 15;
    (h & 0xffff) as f32 / 65535.0
}

/// 꺼진 화로의 불씨 빛 반지름 몫(2026-11-23).
const COLD_REACH: f32 = 0.35;

/// 조용한 바닥(0140): 줄눈(`FloorLook::mortar_calm`)을 석판의 2/3 밝기로(예전 0.3배 — 화면에서 가장 센 대비가 바닥 격자였다),
/// 석판마다의 밝기 차는 ±6%로 줄이고 대신 여러 칸에 걸친 큰 얼룩(±10%)으로, 석판 옆면도 덜 어둡게.
const SLAB_SIDE_CALM: f32 = 0.82;
/// 큰 얼룩의 한 마디(칸).
const PATCH_CELLS: f32 = 5.0;
/// 빛 대비(0140): 화로 빛 반지름 배율, 소품 밑 그늘(세기·닿는 거리 m), 그림자 칸(m — 예전 0.25).
const FIRE_REACH: f32 = 1.3;
const PROP_AO: f32 = 0.4;
const PROP_AO_R: f32 = 0.45;
const SHADE_RES: f32 = 0.125;
/// 옛 물자국(0401)의 어두운 몫 · 그 위 소금기 띠의 밝은 몫과 높이(m).
const TIDE_WET: f32 = 0.62;
const TIDE_SALT: f32 = 1.18;
const TIDE_SALT_H: f32 = 0.4;

/// 칸 하나(±1m)의 석판들(0268): 칸을 칼질로 나눈다 — 첫 칼은 가로·세로를 칸마다 고르고, 자리는 조각 길이의 36~64%, 남은 조각이
/// 1.3m를 넘으면 또 자르고(1.2m를 넘으면 가끔), 판 사이에 줄눈 0.05m씩. 이웃 칸과 칼 자리가 달라 줄눈이 바닥 전체로 곧게 이어지지
/// 않는다(같은 1m 넷이면 1m 격자였다). (판 가운데, 반폭, 판 번호 — 번호는 판마다의 굴림 씨앗).
fn slab_cuts(x: usize, z: usize) -> Vec<(Vec3, Vec2, u32)> {
    let mut out = Vec::new();
    let mut todo = vec![(vec2(-1.0, -1.0), vec2(1.0, 1.0), 0u32)];
    let mut n = 0u32;
    while let Some((lo, hi, depth)) = todo.pop() {
        let size = hi - lo;
        let long = size.x.max(size.y);
        let cut = depth < 4 && (long > 1.3 || (long > 1.2 && hash(x, z, 200 + n * 3) < 0.4));
        if cut {
            let along_x = if (size.x - size.y).abs() < 0.05 {
                hash(x, z, 201 + n * 3) < 0.5
            } else {
                size.x > size.y
            };
            let t = 0.36 + 0.28 * hash(x, z, 202 + n * 3);
            n += 1;
            if along_x {
                let m = lo.x + size.x * t;
                todo.push((lo, vec2(m, hi.y), depth + 1));
                todo.push((vec2(m, lo.y), hi, depth + 1));
            } else {
                let m = lo.y + size.y * t;
                todo.push((lo, vec2(hi.x, m), depth + 1));
                todo.push((vec2(lo.x, m), hi, depth + 1));
            }
            continue;
        }
        let mid = (lo + hi) * 0.5;
        let i = out.len() as u32;
        out.push((vec3(mid.x, 0.0, mid.y), size * 0.5 - vec2(0.05, 0.05), i));
    }
    out
}

/// 여러 칸에 걸쳐 천천히 바뀌는 0..1 값(격자 마디의 `hash`를 부드럽게 이음) — 석판 색의 큰 얼룩.
fn patch(x: usize, z: usize) -> f32 {
    let (fx, fz) = (x as f32 / PATCH_CELLS, z as f32 / PATCH_CELLS);
    let (ix, iz) = (fx.floor(), fz.floor());
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (tx, tz) = (s(fx - ix), s(fz - iz));
    let h = |dx: usize, dz: usize| hash(ix as usize + dx, iz as usize + dz, 77);
    let a = h(0, 0) + (h(1, 0) - h(0, 0)) * tx;
    let b = h(0, 1) + (h(1, 1) - h(0, 1)) * tx;
    a + (b - a) * tz
}

/// 지역마다의 땅 빛(0185 바닥 → 0249 바닥·벽·바위·턱까지): 석판 빛·이끼 빛, 석판 자리의 몇이 이끼인가(`moss`), 몇이 빠져 흙 + 풀인가(`bare`),
/// 줄눈(옛 그림·조용한 바닥), 벽(옆면·윗면), 배경 바위 단(옆면·이끼 낀 윗면), 꺼진 땅 바닥, 걸을 수 있는 층의 옹벽(0043)과 턱 가장자리의
/// 밝은 테(쿼터뷰에서 턱이 읽히게).
///
/// **색상대(0249)**: 주인공의 망토·적의 뿌리(보라 250~340°)·위험 예고(빨강 345~15°)는 세계가 쓰지 않는다. 불빛·눈빛·갈 곳의 호박색
/// (15~55°)은 채도 0.25 아래로만(흙빛) — 시험 `world_colors_keep_off_the_creatures_hues`. 값은 옛 남보라 값의 밝기(선형 휘도)를
/// 그대로 두고 색상·채도만 바꿨다(0140의 대비를 잃지 않게).
#[derive(Clone, Copy, Debug)]
pub struct FloorLook {
    pub slab: Color,
    pub moss_slab: Color,
    pub moss: f32,
    pub bare: f32,
    pub dirt: Color,
    pub mortar: Color,
    pub mortar_calm: Color,
    pub wall: Color,
    pub wall_top: Color,
    pub rock: Color,
    pub rock_top: Color,
    pub pit: Color,
    pub ledge: Color,
    pub edge: Color,
    /// 풀 다발의 [밑동, 끝] — 벽 밑과 맨흙에 난다(마른 지역은 짚빛, 0390).
    pub grass: [Color; 2],
    /// 벽을 타는 뿌리 — 거의 모든 지역이 침식의 보라(`flora::ROOT`)다.
    pub root: Color,
    /// 땅(0270 A — 사장 2026-11-23 "바닥은 무조건 타일이 있어야 하는거야?"): 있으면 석판 대신 칸 경계 없이 이어진 땅
    /// (얼룩 · 섬처럼 남은 석판 · 자갈 · 풀). 없으면 석판(0268).
    pub ground: Option<Soil>,
    /// 벽의 꼴(0400) — 쌓은 돌(0327) 또는 뿌리.
    pub walling: Walling,
    /// 바닥에 밴 자국(0400 — 걸어 다닌 길 · 지역의 무늬)의 세기.
    pub wear: Wear,
    /// 옛 물자국(0401 — 목마른 뿌리): 걷는 땅에서 이 높이(m)까지 벽이 젖었던 빛으로 어둡다. 0이면 없다.
    pub tide: f32,
    /// 뿌리줄(`%`)을 누운 가닥으로 그리나(0400 · 0401) — 아니면 옛 그림(짙은 띠).
    pub root_strands: bool,
}

/// 벽의 꼴(0400): 지역의 벽이 무엇으로 되어 있나. 부딪힘은 어느 쪽이나 칸의 상자 그대로다.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Walling {
    /// 켜마다 엇갈린 돌(가로 결, 0327).
    Stone,
    /// 바닥에서 꼭대기로 선 뿌리 다발(세로 결) — 흑백으로도 돌벽과 갈린다.
    Roots,
}

/// 타일 없는 땅의 꼴(0270 A): 흙(`FloorLook::dirt`) 위에 이끼 얼룩(`moss` 빛, 몫 `moss_amt`), 자갈(`gravel` 빛, 칸마다 평균 `pebbles`개),
/// 풀 다발(칸마다 확률 `grass`), 부서진 석판이 남은 칸(확률 `islands` — 그 칸의 판 몇만 남는다).
#[derive(Clone, Copy, Debug)]
pub struct Soil {
    pub moss: Color,
    pub moss_amt: f32,
    pub gravel: Color,
    pub pebbles: f32,
    pub grass: f32,
    pub islands: f32,
}

/// 성소(땅 위, 달빛 해 질 녘): 푸른 잿빛 석판(212°) — 다듬은 석판(0060 W2 그대로 — 이끼 두 칸에 하나쯤, 빠진 판 7%), 이끼는 청록, 흙은 옅은 갈색.
pub const SANCTUARY_FLOOR: FloorLook = FloorLook {
    moss: 0.2,
    bare: 0.07,
    slab: Color::new(0.282, 0.315, 0.353, 1.0),
    moss_slab: Color::new(0.218, 0.311, 0.287, 1.0),
    dirt: Color::new(0.214, 0.198, 0.182, 1.0),
    mortar: Color::new(0.084, 0.096, 0.11, 1.0),
    mortar_calm: Color::new(0.177, 0.203, 0.233, 1.0),
    wall: Color::new(0.337, 0.377, 0.422, 1.0),
    wall_top: Color::new(0.209, 0.234, 0.262, 1.0),
    rock: Color::new(0.245, 0.274, 0.307, 1.0),
    rock_top: Color::new(0.19, 0.272, 0.251, 1.0),
    pit: Color::new(0.108, 0.128, 0.155, 1.0),
    ledge: Color::new(0.301, 0.336, 0.377, 1.0),
    edge: Color::new(0.58, 0.618, 0.645, 1.0),
    grass: GRASS,
    root: crate::flora::ROOT,
    ground: Some(Soil {
        moss: Color::new(0.2, 0.29, 0.262, 1.0),
        moss_amt: 0.4,
        gravel: Color::new(0.33, 0.35, 0.37, 1.0),
        pebbles: 0.8,
        grass: 0.12,
        islands: 0.45,
    }),
    walling: Walling::Stone,
    wear: Wear::NONE,
    tide: 0.0,
    root_strands: false,
};

/// 떠난 마을(지하 40m): 흙빛 동굴 — 바랜 황토 석판(38°, 채도 0.16), 마른 올리브 이끼, 갈색 흙.
pub const VILLAGE_FLOOR: FloorLook = FloorLook {
    moss: 0.2,
    bare: 0.07,
    slab: Color::new(0.329, 0.31, 0.276, 1.0),
    moss_slab: Color::new(0.274, 0.302, 0.236, 1.0),
    dirt: Color::new(0.223, 0.196, 0.174, 1.0),
    mortar: Color::new(0.102, 0.094, 0.081, 1.0),
    mortar_calm: Color::new(0.215, 0.198, 0.172, 1.0),
    wall: Color::new(0.393, 0.37, 0.33, 1.0),
    wall_top: Color::new(0.244, 0.23, 0.205, 1.0),
    rock: Color::new(0.286, 0.269, 0.24, 1.0),
    rock_top: Color::new(0.24, 0.264, 0.206, 1.0),
    pit: Color::new(0.139, 0.125, 0.106, 1.0),
    ledge: Color::new(0.351, 0.33, 0.295, 1.0),
    edge: Color::new(0.628, 0.611, 0.577, 1.0),
    grass: GRASS,
    root: crate::flora::ROOT,
    ground: Some(Soil {
        moss: Color::new(0.255, 0.28, 0.215, 1.0),
        moss_amt: 0.2,
        gravel: Color::new(0.37, 0.35, 0.31, 1.0),
        pebbles: 1.6,
        grass: 0.08,
        islands: 0.25,
    }),
    walling: Walling::Stone,
    wear: Wear::NONE,
    tide: 0.0,
    root_strands: false,
};

/// 잔뿌리의 정원(0185, 지하 75m): 옛 석재는 조각만 남고(판의 반이 빠져 흙·풀), 남은 판의 반 넘게 이끼 — 물기 머금은 청록(155~185°).
pub const GARDEN_FLOOR: FloorLook = FloorLook {
    moss: 0.6,
    bare: 0.5,
    slab: Color::new(0.284, 0.32, 0.323, 1.0),
    moss_slab: Color::new(0.206, 0.317, 0.271, 1.0),
    dirt: Color::new(0.168, 0.191, 0.187, 1.0),
    mortar: Color::new(0.08, 0.098, 0.098, 1.0),
    mortar_calm: Color::new(0.17, 0.208, 0.208, 1.0),
    wall: Color::new(0.338, 0.381, 0.384, 1.0),
    wall_top: Color::new(0.21, 0.236, 0.239, 1.0),
    rock: Color::new(0.246, 0.277, 0.28, 1.0),
    rock_top: Color::new(0.179, 0.275, 0.235, 1.0),
    pit: Color::new(0.103, 0.132, 0.131, 1.0),
    ledge: Color::new(0.302, 0.34, 0.343, 1.0),
    edge: Color::new(0.573, 0.623, 0.615, 1.0),
    grass: GRASS,
    root: crate::flora::ROOT,
    ground: Some(Soil {
        moss: Color::new(0.19, 0.3, 0.25, 1.0),
        moss_amt: 0.65,
        gravel: Color::new(0.3, 0.33, 0.33, 1.0),
        pebbles: 0.4,
        grass: 0.35,
        islands: 0.15,
    }),
    walling: Walling::Stone,
    wear: Wear::NONE,
    tide: 0.0,
    root_strands: false,
};

/// 작업층(0208, 지하 110m): 닳은 철판·돌판 — 올리브빛 쇳빛(70°, 채도 0.08), 이끼 대신 녹(22°)·녹 슨 흙(빛이 없다).
pub const WORKS_FLOOR: FloorLook = FloorLook {
    moss: 0.25,
    bare: 0.22,
    slab: Color::new(0.309, 0.313, 0.288, 1.0),
    moss_slab: Color::new(0.32, 0.274, 0.248, 1.0),
    dirt: Color::new(0.213, 0.182, 0.162, 1.0),
    mortar: Color::new(0.094, 0.096, 0.084, 1.0),
    mortar_calm: Color::new(0.199, 0.203, 0.178, 1.0),
    wall: Color::new(0.37, 0.375, 0.345, 1.0),
    wall_top: Color::new(0.23, 0.233, 0.214, 1.0),
    rock: Color::new(0.269, 0.273, 0.251, 1.0),
    rock_top: Color::new(0.258, 0.258, 0.219, 1.0),
    pit: Color::new(0.125, 0.129, 0.109, 1.0),
    ledge: Color::new(0.331, 0.335, 0.309, 1.0),
    edge: Color::new(0.615, 0.615, 0.578, 1.0),
    grass: GRASS,
    root: crate::flora::ROOT,
    ground: Some(Soil {
        moss: Color::new(0.3, 0.262, 0.236, 1.0),
        moss_amt: 0.25,
        gravel: Color::new(0.34, 0.34, 0.32, 1.0),
        pebbles: 2.2,
        grass: 0.0,
        islands: 0.2,
    }),
    walling: Walling::Stone,
    wear: Wear::NONE,
    tide: 0.0,
    root_strands: false,
};

/// 울림이 머무는 곳(0384 8절, 지하 150m): 남빛 잿돌(222°, 채도 0.09 아래) — 녹 대신 돌가루, 결은 갱도의 것(판 · 자갈)을 따른다.
pub const RESONANCE_FLOOR: FloorLook = FloorLook {
    moss: 0.25,
    bare: 0.22,
    slab: Color::new(0.289, 0.294, 0.306, 1.0),
    moss_slab: Color::new(0.302, 0.308, 0.320, 1.0),
    dirt: Color::new(0.243, 0.247, 0.257, 1.0),
    mortar: Color::new(0.097, 0.099, 0.103, 1.0),
    mortar_calm: Color::new(0.204, 0.208, 0.216, 1.0),
    wall: Color::new(0.222, 0.226, 0.235, 1.0),
    wall_top: Color::new(0.170, 0.173, 0.180, 1.0),
    rock: Color::new(0.194, 0.197, 0.205, 1.0),
    rock_top: Color::new(0.170, 0.173, 0.180, 1.0),
    pit: Color::new(0.074, 0.075, 0.078, 1.0),
    ledge: Color::new(0.260, 0.265, 0.275, 1.0),
    edge: Color::new(0.472, 0.481, 0.500, 1.0),
    grass: GRASS,
    root: crate::overhead::HEMP,
    ground: Some(Soil {
        moss: Color::new(0.280, 0.286, 0.297, 1.0),
        moss_amt: 0.25,
        gravel: Color::new(0.323, 0.329, 0.342, 1.0),
        pebbles: 2.2,
        grass: 0.0,
        islands: 0.2,
    }),
    walling: Walling::Stone,
    wear: Wear {
        path: 0.12,
        mark: 0.2,
        weave: Weave::None,
    },
    tide: 0.0,
    root_strands: false,
};

/// 뿌리의 안쪽(0400): 재 섞인 살구빛 뿌리(채도 0.1) — 벽이 바닥보다 밝다(울림은 거꾸로 — 밝은 바닥에 어두운 돌벽). 벽은 쌓은 돌이
/// 아니라 세로로 선 뿌리 다발이고, 바닥은 다져진 흙에 갈비뼈의 띠가 가로지른다.
pub const INNER_FLOOR: FloorLook = FloorLook {
    moss: 0.25,
    bare: 0.22,
    slab: Color::new(0.275, 0.249, 0.243, 1.0),
    moss_slab: Color::new(0.284, 0.257, 0.251, 1.0),
    dirt: Color::new(0.248, 0.224, 0.219, 1.0),
    mortar: Color::new(0.093, 0.084, 0.082, 1.0),
    mortar_calm: Color::new(0.203, 0.184, 0.180, 1.0),
    wall: Color::new(0.360, 0.326, 0.319, 1.0),
    wall_top: Color::new(0.190, 0.172, 0.168, 1.0),
    rock: Color::new(0.235, 0.213, 0.208, 1.0),
    rock_top: Color::new(0.190, 0.172, 0.168, 1.0),
    pit: Color::new(0.078, 0.071, 0.069, 1.0),
    ledge: Color::new(0.275, 0.249, 0.243, 1.0),
    edge: Color::new(0.500, 0.453, 0.443, 1.0),
    grass: GRASS,
    root: Color::new(0.500, 0.462, 0.449, 1.0),
    ground: Some(Soil {
        moss: Color::new(0.272, 0.246, 0.241, 1.0),
        moss_amt: 0.25,
        gravel: Color::new(0.320, 0.290, 0.283, 1.0),
        pebbles: 2.2,
        grass: 0.0,
        islands: 0.2,
    }),
    walling: Walling::Roots,
    wear: Wear {
        path: 0.07,
        mark: 0.14,
        weave: Weave::None,
    },
    tide: 0.0,
    root_strands: true,
};

/// 빈 자리(0388 2절 · 11절): 빛깔이 빠진 잿돌(울림의 남빛을 걷어 낸 무채 — 채도 0.03 아래), 결은 울림의 것(판 · 자갈)을 따른다.
/// 구덩이는 조금 더 깊게(실 구덩이 — 흰 실이 그 위에서 떠 보이게).
pub const SEAT_FLOOR: FloorLook = FloorLook {
    moss: 0.25,
    bare: 0.22,
    slab: Color::new(0.290, 0.285, 0.288, 1.0),
    moss_slab: Color::new(0.295, 0.290, 0.293, 1.0),
    dirt: Color::new(0.232, 0.228, 0.230, 1.0),
    mortar: Color::new(0.095, 0.093, 0.094, 1.0),
    mortar_calm: Color::new(0.195, 0.192, 0.193, 1.0),
    wall: Color::new(0.240, 0.236, 0.238, 1.0),
    wall_top: Color::new(0.165, 0.162, 0.164, 1.0),
    rock: Color::new(0.215, 0.211, 0.213, 1.0),
    rock_top: Color::new(0.170, 0.167, 0.169, 1.0),
    pit: Color::new(0.050, 0.049, 0.050, 1.0),
    ledge: Color::new(0.290, 0.285, 0.288, 1.0),
    edge: Color::new(0.560, 0.550, 0.556, 1.0),
    grass: GRASS,
    root: crate::flora::ROOT,
    ground: Some(Soil {
        moss: Color::new(0.276, 0.271, 0.274, 1.0),
        moss_amt: 0.25,
        gravel: Color::new(0.335, 0.329, 0.332, 1.0),
        pebbles: 2.2,
        grass: 0.0,
        islands: 0.2,
    }),
    walling: Walling::Stone,
    wear: Wear {
        path: 0.0,
        mark: 0.0,
        weave: Weave::Drawn(0.6),
    },
    tide: 0.0,
    root_strands: false,
};

/// 목마른 뿌리(0390): 갈라진 마른 흙 — 석판은 드문드문(반쯤 흙), 이끼는 없다시피 마른 갈색. 마른 흙은 젖은 흙보다 밝다 —
/// 흙이 석판과 거의 같은 밝기라 바닥이 한 장으로 읽히고, 물길의 홈만 어둡다.
pub const THIRST_FLOOR: FloorLook = FloorLook {
    moss: 0.1,
    bare: 0.42,
    slab: Color::new(0.325, 0.294, 0.265, 1.0),
    moss_slab: Color::new(0.331, 0.300, 0.270, 1.0),
    dirt: Color::new(0.314, 0.284, 0.256, 1.0),
    mortar: Color::new(0.085, 0.077, 0.069, 1.0),
    mortar_calm: Color::new(0.256, 0.232, 0.209, 1.0),
    wall: Color::new(0.425, 0.385, 0.346, 1.0),
    wall_top: Color::new(0.200, 0.181, 0.163, 1.0),
    rock: Color::new(0.250, 0.226, 0.204, 1.0),
    rock_top: Color::new(0.200, 0.181, 0.163, 1.0),
    pit: Color::new(0.070, 0.063, 0.057, 1.0),
    ledge: Color::new(0.260, 0.235, 0.212, 1.0),
    edge: Color::new(0.500, 0.453, 0.407, 1.0),
    grass: DRY_GRASS,
    // 말라 물도 침식의 보라도 빠진 뿌리(0390 2절 — 재 빛).
    root: Color::new(0.300, 0.285, 0.262, 1.0),
    ground: Some(Soil {
        moss: Color::new(0.300, 0.272, 0.244, 1.0),
        moss_amt: 0.1,
        gravel: Color::new(0.375, 0.339, 0.306, 1.0),
        pebbles: 3.0,
        grass: 0.0,
        islands: 0.2,
    }),
    walling: Walling::Stone,
    wear: Wear {
        path: 0.05,
        mark: 0.0,
        // 금은 옅게(0401 QA): 0.6이면 흑백 · 색약 흉내에서 예고 고리의 검은 테두리와 한 줄로 이어져 보였다.
        weave: Weave::Cracked(0.4),
    },
    tide: 1.3,
    root_strands: false,
};

/// 뿌리 아래(0392 7절): 빛깔을 잃은 잿돌 — 빈 자리의 결(판 · 자갈)을 따르되 한 톤 어둡고(0.92배) 아주 조금 차다(채도 0.035).
/// 구덩이는 가장 깊게(실 구덩이 — 흰 실과 가장 짙은 보라가 그 위에서 떠 보이게), 벽을 타는 뿌리는 침식의 보라가 아니라 **빛깔 잃은
/// 잿빛**이다 — 살아 있지 않은 뿌리. 풀은 없다.
pub const BELOW_FLOOR: FloorLook = FloorLook {
    moss: 0.2,
    bare: 0.26,
    slab: Color::new(0.212, 0.213, 0.222, 1.0),
    moss_slab: Color::new(0.216, 0.217, 0.226, 1.0),
    dirt: Color::new(0.170, 0.171, 0.178, 1.0),
    mortar: Color::new(0.063, 0.063, 0.066, 1.0),
    mortar_calm: Color::new(0.145, 0.146, 0.152, 1.0),
    wall: Color::new(0.196, 0.197, 0.205, 1.0),
    wall_top: Color::new(0.129, 0.130, 0.135, 1.0),
    rock: Color::new(0.167, 0.168, 0.175, 1.0),
    rock_top: Color::new(0.129, 0.130, 0.135, 1.0),
    pit: Color::new(0.032, 0.033, 0.034, 1.0),
    ledge: Color::new(0.205, 0.206, 0.215, 1.0),
    edge: Color::new(0.477, 0.480, 0.500, 1.0),
    grass: GRASS,
    root: Color::new(0.255, 0.251, 0.264, 1.0),
    ground: Some(Soil {
        moss: Color::new(0.202, 0.203, 0.211, 1.0),
        moss_amt: 0.2,
        gravel: Color::new(0.246, 0.248, 0.258, 1.0),
        pebbles: 2.0,
        grass: 0.0,
        islands: 0.16,
    }),
    walling: Walling::Stone,
    wear: Wear {
        path: 0.10,
        mark: 0.0,
        weave: Weave::OneLine(0.6),
    },
    tide: 0.0,
    root_strands: true,
};

/// 서막 숲(0262, 땅 위): 석판은 옛 길의 조각만(판의 반이 빠져 흙 + 풀), 남은 판은 이끼. 흙은 어두운 부엽토(채도 낮게 —
/// 호박색대 밖), 바위 단 윗면은 이끼(나무가 선다) — 갈색 길이 초록 둘레와 갈려 읽힌다. 밝기는 성소 값의 휘도 그대로.
pub const FOREST_FLOOR: FloorLook = FloorLook {
    moss: 0.65,
    bare: 0.5,
    slab: Color::new(0.276, 0.31, 0.296, 1.0),
    moss_slab: Color::new(0.214, 0.31, 0.25, 1.0),
    dirt: Color::new(0.226, 0.204, 0.178, 1.0),
    mortar: Color::new(0.088, 0.098, 0.09, 1.0),
    mortar_calm: Color::new(0.186, 0.205, 0.19, 1.0),
    wall: Color::new(0.33, 0.37, 0.35, 1.0),
    wall_top: Color::new(0.2, 0.236, 0.214, 1.0),
    rock: Color::new(0.235, 0.262, 0.245, 1.0),
    rock_top: Color::new(0.176, 0.262, 0.2, 1.0),
    pit: Color::new(0.098, 0.124, 0.114, 1.0),
    ledge: Color::new(0.3, 0.33, 0.31, 1.0),
    edge: Color::new(0.57, 0.62, 0.59, 1.0),
    grass: GRASS,
    root: crate::flora::ROOT,
    ground: Some(Soil {
        moss: Color::new(0.2, 0.29, 0.232, 1.0),
        moss_amt: 0.55,
        gravel: Color::new(0.33, 0.33, 0.31, 1.0),
        pebbles: 0.5,
        grass: 0.4,
        islands: 0.22,
    }),
    walling: Walling::Stone,
    wear: Wear::NONE,
    tide: 0.0,
    root_strands: false,
};

/// 고인 물(`~`, 0185 → 0301): 빛 지도 바닥에서 떼어 낸 제 덩어리 — 바람 재질이 정점의 "물" 몫(`WATER_SURFACE`…)을 읽어
/// 오르내리고 윤기 띠가 흐른다. 물가는 얕고 밝게(바닥이 비친다), 가운데는 깊고 푸르게. 색은 0249의 빈 색상대 밖(청록~파랑).
/// 0324: 얕은 곳과 깊은 곳을 더 벌렸다 — 물가는 밝은 청록(바닥이 비치는 얕은 물), 가운데는 짙은 남색(속이 있는 물).
pub(crate) const WATER_DEEP: Color = Color::new(0.07, 0.18, 0.32, 0.94);
pub(crate) const WATER_SHALLOW: Color = Color::new(0.24, 0.43, 0.44, 0.72);
/// 물 위의 이끼 잎(0185).
const WATER_PAD: Color = Color::new(0.20, 0.33, 0.25, 1.0);
/// 물이 받는 빛의 바닥(정점 빛의 세 색 평균) — 어두운 굴에서도 수면은 주위 바닥보다 한 걸음 밝다(먼 빛을 되비친다).
const WATER_MIN_LIGHT: f32 = 0.5;
/// 수면의 높이(걷는 면 아래) — 물결(`WATER_BOB`)이 내려가도 줄눈판(`MORTAR_Y`) 위, 올라가도 걷는 면 아래.
const WATER_Y: f32 = -0.045;
/// 물결이 오르내리는 폭(m) — 셰이더(`sway_glsl!`)의 값과 같다(시험 `water_stays_between_the_bed_and_the_walk_plane`).
#[cfg(test)]
pub(crate) const WATER_BOB: f32 = 0.022;
/// 물 칸의 한 변을 나누는 수: 정점마다 윤기가 달라 띠가 흐른다(칸 2m → 0.5m 조각).
const WATER_CUTS: usize = 4;
/// 좁은 물이 흐르는 빠르기(m/s)와 넓은 물을 찾는 거리(칸) — 0322.
pub(crate) const FLOW_SPEED: f32 = 0.35;
const FLOW_REACH: i64 = 8;
/// 정점의 물 몫(법선 칸 넷째 값 − 1, `sway`): 2.x = 수면(x = 물가까지의 부호 있는 거리 — `water_cell`) · 4 = 떠 있는 것(같이 오르내리기만).
/// (3 = 물가 거품 띠는 0354에서 걷었다 — 물가가 칸의 변을 떠났다.)
pub const WATER_SURFACE: f32 = 2.0;
pub const WATER_FLOATING: f32 = 4.0;
/// 마른 물길(`=`, 0185): 물이 지나던 자리 — 석판 없이 마른 흙과 잔돌.
const CHANNEL: Color = Color::new(0.26, 0.23, 0.22, 1.0);
const PEBBLE: Color = Color::new(0.40, 0.38, 0.40, 1.0);
/// 레일(`|`, 0208): 자갈 바닥 · 가로 침목 · 세로 쇠 레일 한 줄(두 칸이 한 짝 — 수레 폭 2m).
const BALLAST: Color = Color::new(0.20, 0.19, 0.20, 1.0);
const SLEEPER: Color = Color::new(0.27, 0.20, 0.16, 1.0);
const RAIL: Color = Color::new(0.46, 0.44, 0.46, 1.0);
// 0242(사장 설문 12-6 "풀이 있는지도 잘 모르겠다"): 끝을 노란 연두로 밝게 — 남보라 달빛 아래 바닥과 같은 청록이라 묻혔다.
const GRASS: [Color; 2] = [
    Color::new(0.19, 0.30, 0.25, 1.0),
    Color::new(0.66, 0.84, 0.50, 1.0),
];
/// 마른 풀(목마른 뿌리, 0390 8절 — 빛깔이 빠진 곳).
const DRY_GRASS: [Color; 2] = [
    Color::new(0.22, 0.20, 0.17, 1.0),
    Color::new(0.52, 0.47, 0.40, 1.0),
];
/// 석판 옆면 어둡기, 벽 밑 그늘(세기·닿는 거리 m).
/// 바닥은 걷는 면(0) 아래로 판다 — 예고·그림자·고리(바닥 위 2~3cm)가 석판에 묻히지 않게. 회반죽 깊이, 석판 꼭대기 범위(음수), 들린 변(0을 넘지 않는다).
const MORTAR_Y: f32 = -0.08;
const SLAB_LOW: f32 = -0.05;
/// 땅의 면(0270 A): 줄눈판 위, 석판 꼭대기 아래 — 섬처럼 남은 판이 땅에서 솟는다.
const GROUND_Y: f32 = -0.056;
/// 섬(남은 석판 무리)의 얼룩 크기, m(0270 A).
const ISLAND_SCALE: f32 = 6.0;
const SLAB_HIGH: f32 = -0.015;
const SLAB_LIFT: f32 = 0.03;
const SLAB_SIDE: f32 = 0.62;
/// 높낮이의 결(0399): 둘레 `RELIEF_R` m의 평균 땅보다 `RELIEF_M` m 낮으면 `RELIEF_LOW`만큼 어둡고, 높으면 `RELIEF_HIGH`만큼 밝다 —
/// 쿼터뷰에서는 멀어지는 쪽 벼랑의 옆면이 보이지 않아 위아래 바닥이 한 장으로 읽혔다. 둘레는 넓게 잡는다: 11m로 재면
/// 벼랑에서 4m만 멀어져도 아래 바닥이 도로 평지였고, 가장 어두운 앞 3m는 쿼터뷰에서 벼랑에 가려졌다.
const RELIEF_R: f32 = 30.0;
const RELIEF_M: f32 = 2.0;
const RELIEF_LOW: f32 = 0.45;
const RELIEF_HIGH: f32 = 0.22;
/// 벼랑 밑 그늘(0399): 벼랑 `drop` m마다 `1 + CLIFF_REACH × drop` m까지 번진다(쿼터뷰가 벼랑 너머로 가리는 띠보다 넓게).
const CLIFF_AO: f32 = 0.5;
const CLIFF_REACH: f32 = 2.4;
const CLIFF_REACH_MAX: f32 = 7.5;
/// 벼랑 위 모서리의 테(0043 → 0399): 가는 밝은 줄은 쿼터뷰에서 끊긴 흰 점선이었다 — 넓고 눅은 돌 턱으로.
const RIM_W: f32 = 0.3;
const RIM_TONE: f32 = 0.7;
const WALL_AO: f32 = 0.45;
const WALL_AO_R: f32 = 0.6;
/// 식생(0063 E3): 바위 단 칸마다 나무·덤불이 설 몫, 걸을 수 있는 쪽 벽 면마다 뿌리가 탈 몫.
pub const TREE_SHARE: f32 = 0.22;

/// 쓰러진 통나무(0262)의 반지름·표지 너머로 뻗는 길이(m — 길 양옆 덤불 단에 조금 걸치고 잘린 면은 보이게)·턱 쪽으로 붙는 몫(칸 가장자리에서 m).
/// 처음 0.36m는 쿼터뷰에서 턱의 테처럼 가늘게 읽혔다(스크린숏).
const LOG_R: f32 = 0.48;
const LOG_PAST: f32 = 0.9;
const LOG_IN: f32 = 0.22;

/// 통나무 자리(0262): 지도 `J` 짝마다 (밑동, 우듬지, 씨앗) — 두 표지를 잇는 줄을 턱(높은 이웃 칸) 쪽 칸 가장자리로 옮기고, 낮은 땅에
/// 반지름의 0.8만큼 묻히게 눕힌다. 높은 이웃이 없으면 표지 줄 그대로.
fn log_spans(lv: &Level, gnd: &Ground) -> Vec<(Vec3, Vec3, u32)> {
    let marks: Vec<Vec3> = lv.marks_of(crate::stage::LOG_GLYPH).collect();
    let mut out = Vec::new();
    for (k, pair) in marks.chunks(2).enumerate() {
        let [a, b] = pair else { continue };
        let Some((x, z)) = gnd.cell_of(*a) else {
            continue;
        };
        let here = gnd.center(x, z).y;
        let higher = |nz: usize| lv.walkable(x, nz) && gnd.center(x, nz).y > here + 0.2;
        let toward = if z > 0 && higher(z - 1) {
            -1.0
        } else if higher(z + 1) {
            1.0
        } else {
            0.0
        };
        let shift = vec3(0.0, LOG_R * 0.8, toward * (CELL * 0.5 - LOG_IN));
        let d = (*b - *a).normalize_or_zero();
        out.push((
            vec3(a.x, here, a.z) - d * LOG_PAST + shift,
            vec3(b.x, here, b.z) + d * LOG_PAST + shift,
            (x * 131 + z * 977 + k) as u32,
        ));
    }
    out
}

/// 지역의 나무(0262 — `backdrop::Env::woods`): 바위 단 칸에 나무가 서는 몫(0 = 없음 — 땅속), 살아 있는(푸른 잎) 나무의 몫.
/// 빽빽한 숲(`share`가 `TREE_SHARE`보다 크면)은 걷는 땅 바로 곁 칸에 덤불만 — 나무는 한 칸 뒤에 서서 길을 덮지 않고 둘레를 이룬다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Woods {
    pub share: f32,
    pub live: f32,
}

impl Woods {
    pub const NONE: Woods = Woods {
        share: 0.0,
        live: 0.0,
    };

    pub fn dense(&self) -> bool {
        self.share > TREE_SHARE
    }
}
const BUSH_SHARE: f32 = 0.35;
const ROOT_SHARE: f32 = 0.16;

fn mul(c: Color, k: f32) -> Color {
    Color::new(c.r * k, c.g * k, c.b * k, c.a)
}

fn quad(p: &mut Piece, corners: [Vec3; 4], n: Vec3, col: Color, lights: &[Light]) {
    let base = p.verts.len() as u16;
    for c in corners {
        let l = lit(c, n, lights);
        p.verts.push(with_normal(
            Vertex::new(
                c.x,
                c.y,
                c.z,
                0.0,
                0.0,
                Color::new(col.r * l.x, col.g * l.y, col.b * l.z, col.a),
            ),
            n,
        ));
    }
    p.idx
        .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
}

/// 축 정렬 상자(바닥면 없음). 윗면은 `top` 색.
fn block(p: &mut Piece, min: Vec3, max: Vec3, side: Color, top: Color, lights: &[Light]) {
    column(p, min, max, side, top, lights, [false; 4]);
}

/// 가려진 옆면의 윗변 · 옆변을 이만큼 들인다(0326): 붙어 선 덩어리의 맞닿은 옆면은 변이 이음매 금과 겹쳐 보이는 면과 깊이를 다퉜다
/// (렌더 타깃의 깊이는 16비트 — 12m에서 한 단계가 2cm쯤) — 이음매마다 옆면이 한 화소씩 새어 점선이 됐다.
/// 면은 남긴다(앞 덩어리가 옅어지면 뒤의 옆면이 보여야 한다 — 0288).
pub(crate) const SEAM_DROP: f32 = 0.1;

/// 옆 칸(+z · −z · +x · −x 차례 — `column`의 `hidden`)이 이 덩어리의 꼭대기 `top`만큼 높거나 더 높은 덩어리인가.
/// `tops`는 그 네 칸의 꼭대기(덩어리가 아니면 `None`).
pub(crate) fn hidden_sides(top: f32, tops: [Option<f32>; 4]) -> [bool; 4] {
    tops.map(|t| t.is_some_and(|t| t >= top - 1e-3))
}

/// 덩어리 하나(`block`) — `hidden`인 옆면(+z · −z · +x · −x)은 윗변과 양 옆변을 `SEAM_DROP`만큼 들인다.
fn column(
    p: &mut Piece,
    min: Vec3,
    max: Vec3,
    side: Color,
    top: Color,
    lights: &[Light],
    hidden: [bool; 4],
) {
    let (a, b) = (min, max);
    quad(
        p,
        [
            vec3(a.x, b.y, a.z),
            vec3(b.x, b.y, a.z),
            vec3(b.x, b.y, b.z),
            vec3(a.x, b.y, b.z),
        ],
        Vec3::Y,
        top,
        lights,
    );
    // 옆면은 아래로 갈수록 어둡게(바닥에 닿는 그늘) — 위 모서리와 아래 모서리를 따로 빛 계산하고 아래만 곱한다.
    let faces = [
        (
            Vec3::Z,
            [
                vec3(a.x, a.y, b.z),
                vec3(b.x, a.y, b.z),
                vec3(b.x, b.y, b.z),
                vec3(a.x, b.y, b.z),
            ],
        ),
        (
            Vec3::NEG_Z,
            [
                vec3(b.x, a.y, a.z),
                vec3(a.x, a.y, a.z),
                vec3(a.x, b.y, a.z),
                vec3(b.x, b.y, a.z),
            ],
        ),
        (
            Vec3::X,
            [
                vec3(b.x, a.y, b.z),
                vec3(b.x, a.y, a.z),
                vec3(b.x, b.y, a.z),
                vec3(b.x, b.y, b.z),
            ],
        ),
        (
            Vec3::NEG_X,
            [
                vec3(a.x, a.y, a.z),
                vec3(a.x, a.y, b.z),
                vec3(a.x, b.y, b.z),
                vec3(a.x, b.y, a.z),
            ],
        ),
    ];
    for ((n, mut c), hid) in faces.into_iter().zip(hidden) {
        if hid {
            // 윗변을 낮추고 양 옆변을 안으로 들인다 — 가려진 면의 변이 보이는 면의 이음매 금(꼭대기 · 세운 면) 어디와도 겹치지 않게.
            let y = (b.y - SEAM_DROP).max(a.y);
            c[2].y = y;
            c[3].y = y;
            let along = (c[1] - c[0]).normalize_or_zero() * SEAM_DROP;
            c[0] += along;
            c[3] += along;
            c[1] -= along;
            c[2] -= along;
        }
        let base = p.verts.len() as u16;
        for (i, v) in c.iter().enumerate() {
            let l = lit(*v, n, lights) * if i < 2 { 0.55 } else { 1.0 };
            p.verts.push(with_normal(
                Vertex::new(
                    v.x,
                    v.y,
                    v.z,
                    0.0,
                    0.0,
                    Color::new(side.r * l.x, side.g * l.y, side.b * l.z, 1.0),
                ),
                n,
            ));
        }
        p.idx
            .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
}

/// 돌 쌓기(0327): 벽이 통짜 덩어리가 아니라 **쌓은 돌**로 읽히게 한다. 무늬(텍스처)가 아니라 덩어리의 경계로 —
/// 옆면은 켜(가로 줄)마다 엇갈린 돌, 꼭대기는 갓돌. 돌 하나의 값은 가장자리 규칙(KB "표면 결과 텍스처" 2절)을 따른다:
/// 틈은 어둡고(밑의 면 = 줄눈), 위 모서리가 가장 밝고, 아래로 갈수록 어둡다.
///
/// 켜의 높이(m): `COURSE_MIN` ~ `COURSE_MIN + COURSE_VAR`. 켜의 경계는 **월드 높이**에만 달려 있어 높이가 다른 벽 칸끼리도 줄이 이어진다.
const COURSE_MIN: f32 = 0.55;
const COURSE_VAR: f32 = 0.35;
/// 켜를 세기 시작하는 높이(가장 깊은 꺼진 바닥보다 아래).
const COURSE_BASE: f32 = -8.0;
/// 이보다 낮은 토막 켜는 곁의 켜에 붙인다(벽 꼭대기 · 발치의 얇은 띠).
const COURSE_SLIVER: f32 = 0.3;
/// 돌의 평균 길이(m)와 줄눈 자리의 흔들림(길이의 몫 — 0.5보다 작아야 위아래 켜의 줄눈이 겹치지 않는다).
const STONE_LEN: f32 = 1.3;
const STONE_JITTER: f32 = 0.3;
/// 돌은 밑의 면에서 이만큼 나와 있다(m). 밑의 면과 깊이를 다투지 않을 만큼 — 16비트 깊이의 한 단계가 20m에서 6cm쯤(0326).
const STONE_PROUD: f32 = 0.08;
/// 세로 줄눈의 너비(m)와 줄눈(밑의 면)의 밝기 — 돌의 이만큼(조용한 바닥 0140의 2/3과 같은 눈금).
const STONE_JOINT: f32 = 0.05;
const STONE_MORTAR: f32 = 0.68;
/// 뿌리 벽(0400)의 가닥 사이 골(밑의 면)의 밝기.
const ROOT_GULLY: f32 = 0.4;
/// 앞줄 벽 위로 이만큼(m) 넘게 솟은 턱에만 뿌리 가닥을 세운다.
const ROOT_LEDGE: f32 = 0.5;
/// 돌마다의 밝기 차(±)와, 돌 하나의 위 모서리 · 아래 모서리의 밝기.
const STONE_TONE: f32 = 0.07;
const STONE_TOP: f32 = 1.1;
const STONE_FOOT: f32 = 0.88;
/// 갓돌: 꼭대기 면에서 뜬 높이(m).
const CAP_LIFT: f32 = 0.06;

/// 정수 셋의 굴림(0..1) — 켜 · 돌 번호는 음수일 수 있다.
fn hash_i(a: i32, b: i32, k: u32) -> f32 {
    hash(
        (a.wrapping_mul(73) & 0xffff) as usize,
        (b.wrapping_mul(131) & 0xffff) as usize,
        k,
    )
}

/// 높이 `lo..hi`를 덮는 켜들(아래, 위, 켜 번호). 경계는 월드 높이의 함수라 어느 벽에서나 같다. 얇은 토막은 곁의 켜에 붙는다.
pub(crate) fn courses(lo: f32, hi: f32) -> Vec<(f32, f32, i32)> {
    let mut out: Vec<(f32, f32, i32)> = Vec::new();
    if hi - lo < 1e-3 {
        return out;
    }
    let (mut y, mut k) = (COURSE_BASE, 0i32);
    while y < hi {
        let top = y + COURSE_MIN + COURSE_VAR * hash_i(k, 7, 301);
        if top > lo {
            out.push((y.max(lo), top.min(hi), k));
        }
        y = top;
        k += 1;
    }
    // 꼭대기 · 발치의 얇은 토막은 곁의 켜가 삼킨다.
    if out.len() > 1 && out[out.len() - 1].1 - out[out.len() - 1].0 < COURSE_SLIVER {
        let last = out.pop().unwrap();
        out.last_mut().unwrap().1 = last.1;
    }
    if out.len() > 1 && out[0].1 - out[0].0 < COURSE_SLIVER {
        let first = out.remove(0);
        out[0].0 = first.0;
    }
    out
}

/// 켜 `k`의 `j`째 세로 줄눈의 자리(면을 따라가는 월드 좌표 m). 켜마다 반 돌씩 엇갈리고 조금씩 흔들린다 — 위아래 켜의 줄눈은 겹치지 않는다.
pub(crate) fn stone_joint(j: i32, k: i32, plane: i32) -> f32 {
    let stagger = 0.5 * (k & 1) as f32;
    let jitter = STONE_JITTER * (hash_i(j, k.wrapping_mul(31).wrapping_add(plane), 302) - 0.5);
    (j as f32 + stagger + jitter) * STONE_LEN
}

/// 켜 `k`에서 `u0..u1`(칸 하나의 면)을 덮는 돌들: (왼, 오른, 돌 번호, 왼쪽 끝이 줄눈인가, 오른쪽 끝이 줄눈인가).
/// 줄눈은 월드 좌표에 놓여 있어 돌이 칸의 경계를 넘어 이어진다 — 칸 경계에서 잘린 끝은 줄눈이 아니다.
pub(crate) fn stones(u0: f32, u1: f32, k: i32, plane: i32) -> Vec<(f32, f32, i32, bool, bool)> {
    let mut out = Vec::new();
    let mut j = (u0 / STONE_LEN).floor() as i32 - 2;
    loop {
        let (a, b) = (stone_joint(j, k, plane), stone_joint(j + 1, k, plane));
        if a >= u1 {
            break;
        }
        if b > u0 {
            out.push((a.max(u0), b.min(u1), j, a > u0, b < u1));
        }
        j += 1;
    }
    out
}

/// 벽 칸의 옆면 하나(`dir`: +z · −z · +x · −x — `column`의 차례)에 돌을 쌓는다. `lo`부터 꼭대기까지(가려진 아래쪽은 빼고).
/// 돌은 밑의 면(줄눈 색)에서 `STONE_PROUD`만큼 나온 판이다 — 켜끼리는 맞닿고(위 밝게 · 아래 어둡게가 켜의 줄을 긋는다), 세로 줄눈만 틈이다.
/// `contact` = (땅의 높이, 땅의 빛) — 발치가 그 빛으로 스민다(접촉 지우기 0328). 없으면 스미지 않는다.
#[allow(clippy::too_many_arguments)]
fn masonry(
    p: &mut Piece,
    min: Vec3,
    max: Vec3,
    dir: usize,
    lo: f32,
    col: Color,
    contact: Option<(f32, Color)>,
    lights: &[Light],
) {
    let (a, b) = (min, max);
    let n = [Vec3::Z, Vec3::NEG_Z, Vec3::X, Vec3::NEG_X][dir];
    // 면을 따라가는 좌표 u(±z 면은 x, ±x 면은 z)와 면의 자리.
    let along_x = dir < 2;
    let (u0, u1) = if along_x { (a.x, b.x) } else { (a.z, b.z) };
    // 면의 자리에서 바깥으로 `STONE_PROUD`.
    let at = match dir {
        0 => b.z + STONE_PROUD,
        1 => a.z - STONE_PROUD,
        2 => b.x + STONE_PROUD,
        _ => a.x - STONE_PROUD,
    };
    let plane = (at / (CELL * 0.5)).round() as i32 * 2 + along_x as i32;
    let point = |u: f32, y: f32| -> Vec3 {
        if along_x {
            vec3(u, y, at)
        } else {
            vec3(at, y, u)
        }
    };
    // 벽 전체의 그늘(발치가 어둡다 — `column`의 0.55 → 1.0)을 돌의 높이에서 읽는다.
    let foot_shade = |y: f32| 0.55 + 0.45 * ((y - a.y) / (b.y - a.y).max(1e-3)).clamp(0.0, 1.0);
    for (y0, y1, k) in courses(lo.max(a.y), b.y) {
        for (s0, s1, j, jl, jr) in stones(u0, u1, k, plane) {
            let s0 = s0 + if jl { STONE_JOINT * 0.5 } else { 0.0 };
            let s1 = s1 - if jr { STONE_JOINT * 0.5 } else { 0.0 };
            if s1 - s0 < STONE_JOINT {
                continue;
            }
            let tone = 1.0
                + STONE_TONE * 2.0 * (hash_i(j, k.wrapping_mul(17).wrapping_add(plane), 303) - 0.5);
            // 덩어리마다의 씨앗(금을 읽는 자리 — `seed_last`).
            let seed = vec2(
                hash_i(j, k.wrapping_mul(13).wrapping_add(plane), 304),
                hash_i(j, k.wrapping_mul(7).wrapping_add(plane), 305),
            );
            // 접촉 띠에 걸린 돌은 가로 줄로 나눈다 — 줄마다 땅 빛의 몫이 다르다.
            let mut rows = vec![y0];
            if let Some((gy, _)) = contact {
                for r in 1..=CONTACT_ROWS {
                    let y = gy + CONTACT_H * r as f32 / CONTACT_ROWS as f32;
                    if y > y0 + 0.02 && y < y1 - 0.02 {
                        rows.push(y);
                    }
                }
            }
            rows.push(y1);
            let shade = |u: f32, y: f32| -> Color {
                let v = point(u, y);
                // 켜의 아래는 어둡고 위는 밝다 — 줄로 나눠도 같은 기울기.
                let edge = STONE_FOOT + (STONE_TOP - STONE_FOOT) * ((y - y0) / (y1 - y0).max(1e-3));
                let l = lit(v, n, lights) * (foot_shade(y) * edge * tone);
                let (mut r, mut g, mut b) = (col.r, col.g, col.b);
                if let Some((gy, ground)) = contact {
                    let t = contact_share(y - gy);
                    r += (ground.r - r) * t;
                    g += (ground.g - g) * t;
                    b += (ground.b - b) * t;
                }
                Color::new(r * l.x, g * l.y, b * l.z, 1.0)
            };
            for w in rows.windows(2) {
                let base = p.verts.len() as u16;
                for (u, y) in [(s0, w[0]), (s1, w[0]), (s1, w[1]), (s0, w[1])] {
                    let v = point(u, y);
                    let mut vx = with_normal(Vertex::new(v.x, v.y, v.z, 0.0, 0.0, shade(u, y)), n);
                    vx.uv = seed;
                    p.verts.push(vx);
                }
                p.idx
                    .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
            }
        }
    }
}

/// 벽 칸 꼭대기의 갓돌(칸 가운데 기준의 낮은 귀 · 높은 귀, 돌 번호): 칸을 한 번 자르거나(열에 일곱) 통째로 둔다 —
/// 바닥 석판(`slab_cuts`, 칸에 넷쯤)보다 큰 돌이라 꼭대기가 바닥과 헷갈리지 않는다.
pub(crate) fn cap_cuts(x: usize, z: usize) -> Vec<(Vec2, Vec2, u32)> {
    let (lo, hi) = (vec2(-1.0, -1.0), vec2(1.0, 1.0));
    if hash(x, z, 310) > 0.7 {
        return vec![(lo, hi, 0)];
    }
    let t = -0.28 + 0.56 * hash(x, z, 311);
    if hash(x, z, 312) < 0.5 {
        vec![(lo, vec2(t, hi.y), 0), (vec2(t, lo.y), hi, 1)]
    } else {
        vec![(lo, vec2(hi.x, t), 0), (vec2(lo.x, t), hi, 1)]
    }
}

/// 갓돌을 얹는다. `open`(+z · −z · +x · −x)인 변은 돌 쌓은 옆면 위로 `STONE_PROUD`만큼 내밀고, 아닌 변(곁 덩어리와 맞닿은 변)과
/// 갓돌끼리의 사이는 줄눈 반만큼 들인다.
fn capstones(
    p: &mut Piece,
    c: Vec3,
    top: f32,
    open: [bool; 4],
    col: Color,
    cell: (usize, usize),
    lights: &[Light],
) {
    let (x, z) = cell;
    let g = STONE_JOINT * 0.5;
    let big = 0.9 + 0.2 * patch(x, z);
    for (lo, hi, i) in cap_cuts(x, z) {
        // 칸의 변에 닿은 쪽은 열렸으면 내밀고 닫혔으면 들인다. 칸 안의 칼 자리는 들인다.
        let edge = |v: f32, at_edge: bool, open: bool, sign: f32| -> f32 {
            if at_edge && open {
                v + sign * STONE_PROUD
            } else {
                v - sign * g
            }
        };
        let x0 = edge(lo.x, lo.x <= -1.0 + 1e-3, open[3], -1.0);
        let x1 = edge(hi.x, hi.x >= 1.0 - 1e-3, open[2], 1.0);
        let z0 = edge(lo.y, lo.y <= -1.0 + 1e-3, open[1], -1.0);
        let z1 = edge(hi.y, hi.y >= 1.0 - 1e-3, open[0], 1.0);
        let y = top + CAP_LIFT;
        let tone = big * (1.0 + STONE_TONE * 2.0 * (hash(x, z, 320 + i) - 0.5));
        quad(
            p,
            [
                vec3(c.x + x0, y, c.z + z0),
                vec3(c.x + x1, y, c.z + z0),
                vec3(c.x + x1, y, c.z + z1),
                vec3(c.x + x0, y, c.z + z1),
            ],
            Vec3::Y,
            mul(col, tone),
            lights,
        );
        seed_last(p, vec2(hash(x, z, 330 + i), hash(x, z, 334 + i)));
    }
}

/// 결의 종류(0328 — `render/grain.rs`): 정점의 법선 넷째 칸(− 1)에 싣는다 — 바람 · 물과 같은 칸(물 2~4 다음). 지형 재질과 바닥
/// 재질이 이 면에 화소 크기의 결을 입힌다: 돌 = 평평한 면 + 패인 자국 + 가는 금, 흙 = 도드라진 덩이.
pub const GRAIN_STONE: f32 = 5.0;
pub const GRAIN_SOIL: f32 = 6.0;

/// `from`째 정점부터 끝까지 결의 종류를 싣는다 — 흔들리는 정점(풀 · 잎 · 물)은 제 몫을 지킨다.
fn grain(p: &mut Piece, from: usize, kind: f32) {
    for v in &mut p.verts[from..] {
        if v.normal.w == 1.0 {
            v.normal.w = 1.0 + kind;
        }
    }
}

/// 방금 넣은 판(정점 넷)에 결의 종류를 싣는다.
fn grain_last(p: &mut Piece, kind: f32) {
    let n = p.verts.len();
    grain(p, n.saturating_sub(4), kind);
}

/// 마지막 판(정점 넷)의 텍스처 좌표 칸에 덩어리마다의 씨앗을 싣는다(0328): 정점 빛으로 그리는 면은 흰 텍스처라 그 칸이 비어 있다 —
/// 지형 재질이 금을 읽는 자리를 이만큼 밀어, 금이 이웃 돌로 이어지지 않는다.
fn seed_last(p: &mut Piece, seed: Vec2) {
    let n = p.verts.len();
    for v in &mut p.verts[n.saturating_sub(4)..] {
        v.uv = seed;
    }
}

/// 접촉 지우기(0328 — Path of Exile의 "땅에 닿는 자리를 땅 빛으로"): 벽의 발치 `CONTACT_H` m가 땅 빛으로 스민다 — 벽이 바닥 위에
/// 놓인 상자가 아니라 땅에서 선다. 몫은 곡선(`curve.rs`)에서 읽는다: 발치에서 짙고 위로 갈수록 빨리 빠진다.
pub(crate) const CONTACT_H: f32 = 0.45;
/// 띠 안에 넣는 가로 줄의 수(정점 색은 곧게만 섞인다 — 줄이 있어야 곡선이 보인다).
const CONTACT_ROWS: usize = 2;

/// 땅에서 `h` m 위의 접촉 몫(0..1 — 1이면 다 땅 빛).
pub(crate) fn contact_share(h: f32) -> f32 {
    thread_local! {
        static TABLE: Vec<f32> =
            crate::curve::Curve::new([(0.0, 0.8), (0.25, 0.55), (0.6, 0.18), (1.0, 0.0)]).table(33);
    }
    let t = (h / CONTACT_H).clamp(0.0, 1.0) * 32.0;
    TABLE.with(|tb| {
        let i = (t.floor() as usize).min(31);
        tb[i] + (tb[i + 1] - tb[i]) * (t - i as f32)
    })
}

fn empty(aabb: Option<Aabb>) -> Piece {
    Piece {
        verts: Vec::new(),
        idx: Vec::new(),
        tex: None,
        aabb,
        fade: 1.0,
        lightmap: false,
    }
}

impl Scenery {
    /// `woods` = 바위 단 칸에 나무가 서는 몫(0118 T2 — 땅속은 0: 벽 뿌리만, 0262 — 서막 숲은 빽빽하게).
    pub fn bake(
        lv: &Level,
        lib: &mut Library,
        flora: bool,
        woods: Woods,
        floor: &FloorLook,
        tread: &Tread,
    ) -> Scenery {
        let look = crate::render::look();
        // 빛 대비(0140): 화로 빛 웅덩이를 넓게(빛줄기는 그대로) — 따뜻한 자리가 화면에서 더 큰 덩어리가 되게.
        // 꺼진 화로(0171): 그 자리의 빛은 굽지 않는다(불꽃 부위도 — 아래 소품).
        let cold = |p: Vec3| {
            lv.cold
                .is_some_and(|c| vec2(c.x - p.x, c.z - p.z).length() < 0.1)
        };
        let lights: Vec<Light> = lv
            .lights
            .iter()
            .map(|l| {
                let reach = if look.key && !l.shaft {
                    l.radius * FIRE_REACH
                } else {
                    l.radius
                };
                // 꺼진 화로(0171)는 꺼져 가는 불씨의 작은 빛만(2026-11-23 — 그 전엔 빛을 뺐다: 어둠 속의 돌 고리가 보이지 않았다).
                if cold(l.pos) {
                    Light {
                        radius: reach * COLD_REACH,
                        color: Color::new(l.color.r * 0.8, l.color.g * 0.55, l.color.b * 0.4, 1.0),
                        ..*l
                    }
                } else {
                    Light {
                        radius: reach,
                        ..*l
                    }
                }
            })
            .collect();
        let mut pieces = Vec::new();
        let gnd = lv.ground();
        // 벽 칸 꼭대기(곁 바닥이 올라가 있으면 그만큼 높게, 0043) — 벽 그림과 달빛 가림이 같이 쓴다.
        let wall_top = |x: usize, z: usize| -> f32 {
            let floor = neighbors(x, z)
                .filter(|&(nx, nz)| lv.walkable(nx, nz))
                .map(|(nx, nz)| gnd.center(nx, nz).y)
                .fold(0.0f32, f32::max);
            lv.height(x, z)
                .unwrap_or(floor + WALL_H * (0.8 + 0.35 * hash(x, z, 3)))
                .max(floor + 0.5)
        };
        // 칸의 덩어리 꼭대기(벽 · 바위 단 — 아니면 없음)와 네 이웃의 것(+z · −z · +x · −x): 맞닿은 옆면을 가린다(0326 `hidden_sides`).
        let solid_top = |x: i32, z: i32| -> Option<f32> {
            if x < 0 || z < 0 || x as usize >= lv.w || z as usize >= lv.h {
                return None;
            }
            let (x, z) = (x as usize, z as usize);
            match lv.cell(x, z) {
                b'#' => Some(wall_top(x, z)),
                b' ' => lv.height(x, z).filter(|h| *h > 0.0),
                _ => None,
            }
        };
        let solid_tops = |x: usize, z: usize| -> [Option<f32>; 4] {
            let (x, z) = (x as i32, z as i32);
            [
                solid_top(x, z + 1),
                solid_top(x, z - 1),
                solid_top(x + 1, z),
                solid_top(x - 1, z),
            ]
        };
        // 달빛 가림 높이 지도(0044): 0.25m 칸마다 가장 높은 단단한 것. 빛 대비(0140)면 0.125m — 그림자 가장자리의 계단이
        // 쿼터뷰에서 6px → 3px(캐릭터 그림자 가림판과 같은 칸).
        let res = if look.key { SHADE_RES } else { 0.25 };
        let origin = vec2(-(lv.w as f32) * CELL * 0.5, -(lv.h as f32) * CELL * 0.5);
        let (ow, oh) = (
            (lv.w as f32 * CELL / res) as usize,
            (lv.h as f32 * CELL / res) as usize,
        );
        let mut occ = Occluders::new(origin, res, ow, oh);
        for j in 0..oh {
            for i in 0..ow {
                let c = occ.center(i, j);
                let (x, z) = (
                    ((c.x - origin.x) / CELL) as usize,
                    ((c.y - origin.y) / CELL) as usize,
                );
                let y = match lv.cell(x, z) {
                    _ if lv.walkable(x, z) => gnd.height_in(x, z, vec3(c.x, 0.0, c.y)),
                    b'#' => Some(wall_top(x, z)),
                    _ => lv.height(x, z),
                };
                if let Some(y) = y {
                    occ.raise(i, j, y);
                }
            }
        }
        for pr in &lv.props {
            let half = pr.kind.half();
            if half != Vec2::ZERO {
                let c = vec2(pr.pos.x, pr.pos.z);
                occ.raise_box(c - half, c + half, pr.pos.y + pr.kind.height());
            }
        }
        // 통나무(0262)도 달빛을 가린다(그림자 · 그 곁에 선 배우).
        let logs = log_spans(lv, &gnd);
        for (a, b, _) in &logs {
            let r = Vec2::splat(LOG_R);
            let (lo, hi) = (
                vec2(a.x.min(b.x), a.z.min(b.z)),
                vec2(a.x.max(b.x), a.z.max(b.z)),
            );
            occ.raise_box(lo - r, hi + r, a.y.max(b.y) + LOG_R);
        }
        let prop_boxes: Vec<(Vec2, Vec2)> = lv
            .props
            .iter()
            .filter(|pr| pr.kind.half() != Vec2::ZERO)
            .map(|pr| {
                let c = vec2(pr.pos.x, pr.pos.z);
                (c - pr.kind.half(), c + pr.kind.half())
            })
            .collect();
        // 바닥 빛 지도(0044): 칸마다 달빛(가림)·화로를 미리 — 바닥은 색 × 이 텍스처(가장 가까운 픽셀 → 또렷한 그림자 경계).
        // 텍스처는 0..1이라 빛의 반을 담고 바닥 색을 두 배로 칠한다(화로 곁은 1보다 밝다).
        crate::render::set_bake_shade(Some(occ.clone()));
        let relief = relief(lv, &gnd);
        let cliffs = cliffs(lv, &gnd);
        // 바닥에 밴 자국(0400): 걸어 다닌 길 · 지역의 무늬 — 빛에 곱한다.
        let worn = Grid::new(lv, tread);
        let mut lm = vec![0u8; ow * oh * 4];
        for j in 0..oh {
            for i in 0..ow {
                let c = occ.center(i, j);
                let (x, z) = (
                    ((c.x - origin.x) / CELL) as usize,
                    ((c.y - origin.y) / CELL) as usize,
                );
                if !lv.walkable(x, z) {
                    continue;
                }
                let p = vec3(
                    c.x,
                    gnd.height_in(x, z, vec3(c.x, 0.0, c.y)).unwrap_or(0.0),
                    c.y,
                );
                // 벽 밑 그늘(0060 W2): 이웃이 벽 칸이면 그 변까지의 거리로 어둡게 — 바닥이 벽에 닿는 자리가 읽히게.
                let cc = lv.at(x, z);
                let (fx, fz) = (c.x - (cc.x - CELL * 0.5), c.y - (cc.z - CELL * 0.5));
                let wall = |dx: i32, dz: i32| {
                    let (nx, nz) = (x as i32 + dx, z as i32 + dz);
                    nx >= 0 && nz >= 0 && lv.cell(nx as usize, nz as usize) == b'#'
                };
                let mut near = f32::MAX;
                for (dx, dz, d) in [
                    (-1, 0, fx),
                    (1, 0, CELL - fx),
                    (0, -1, fz),
                    (0, 1, CELL - fz),
                ] {
                    if wall(dx, dz) {
                        near = near.min(d);
                    }
                }
                let mut ao = 1.0 - WALL_AO * (1.0 - (near / WALL_AO_R).min(1.0));
                // 소품 밑 그늘(0140): 부딪힘 상자까지의 거리로 — 기둥·벽 조각·화로가 바닥에 "놓여" 보이게.
                if look.key {
                    for (lo, hi) in &prop_boxes {
                        let d = (*lo - c).max(c - *hi).max(Vec2::ZERO).length();
                        if d < PROP_AO_R {
                            ao *= 1.0 - PROP_AO * (1.0 - d / PROP_AO_R);
                        }
                    }
                }
                ao *= cliff_shade(&cliffs[z * lv.w + x], c);
                ao *= relief_tone(p.y - mean_at(lv, &relief, c, origin));
                if let Some(g) = &worn {
                    ao *= g.at(c);
                }
                ao *= tread.weave(c);
                let l = lit(p, slope_normal(&gnd, x, z), &lights) * 0.5 * ao;
                let k = (j * ow + i) * 4;
                lm[k] = to_u8(l.x);
                lm[k + 1] = to_u8(l.y);
                lm[k + 2] = to_u8(l.z);
                lm[k + 3] = 255;
            }
        }
        // 0242(사장 설문 10-2 "그림자가 실제처럼 보이지 않음"): 가장 가까운 픽셀의 계단 경계 → 걷는 칸끼리만 [1 2 1] 흐리기 +
        // 선형 거르기 — 툰의 두 단은 그대로 두고 경계만 반그림자처럼 부드럽게(0.25m 남짓). 걷지 못하는 칸(검정)은 섞지 않는다.
        let lm = soften_lightmap(&lm, ow, oh);
        // 시험에는 GL이 없다 — 덩어리만 센다.
        let lightmap = (!cfg!(test)).then(|| Texture2D::from_rgba8(ow as u16, oh as u16, &lm));
        if let Some(t) = &lightmap {
            t.set_filter(FilterMode::Linear);
        }
        let uv_of = |v: Vec3| {
            vec2(
                (v.x - origin.x) / (ow as f32 * res),
                (v.z - origin.y) / (oh as f32 * res),
            )
        };
        // 바닥: 칸마다 1m 석판 넷(틈 = 회반죽 판), 몇 칸은 이끼. 땅 높이를 따른다(경사로는 기운다, 0043). 정점 한도 아래로 줄마다 덩어리.
        // 빛은 빛 지도 텍스처(0044) — 바닥 판은 색만(두 배), 옹벽·테는 정점 빛(따로 덩어리).
        let gy = |x: usize, z: usize, p: Vec3| gnd.height_in(x, z, p).unwrap_or(0.0);
        // 바닥 표지(0185): 고인 물 `~`·마른 물길 `=` 칸은 석판 대신 제 그림.
        let mut wet = vec![0u8; lv.w * lv.h];
        for (c, at) in &lv.marks {
            if let (Some(k), Some((x, z))) = (
                match c {
                    '~' => Some(1u8),
                    c if crate::stage::channels::is_channel(*c) => Some(2u8),
                    '|' => Some(3u8),
                    _ => None,
                },
                gnd.cell_of(*at),
            ) {
                wet[z * lv.w + x] = k;
            }
        }
        // 물에 둘러싸인 필드 보스의 자리(0352 — `Level::waters`)도 물의 그림이다.
        for at in lv.waters() {
            if let Some((x, z)) = gnd.cell_of(at) {
                wet[z * lv.w + x] = 1;
            }
        }
        let mut waters: Vec<Piece> = Vec::new();
        for z in 0..lv.h {
            let mut p = empty(None);
            p.tex = lightmap.clone();
            p.lightmap = true;
            let mut sides = empty(None);
            for x in 0..lv.w {
                if !lv.walkable(x, z) {
                    continue;
                }
                let c = lv.at(x, z);
                let h = CELL * 0.5;
                let on = |v: Vec3| vec3(v.x, v.y + gy(x, z, v), v.z);
                quad_lm(
                    &mut p,
                    [
                        on(c + vec3(-h, MORTAR_Y, -h)),
                        on(c + vec3(h, MORTAR_Y, -h)),
                        on(c + vec3(h, MORTAR_Y, h)),
                        on(c + vec3(-h, MORTAR_Y, h)),
                    ],
                    if look.calm {
                        floor.mortar_calm
                    } else {
                        floor.mortar
                    },
                    &uv_of,
                );
                // 결(0328): 줄눈 · 흙 · 자갈밭은 흙의 결, 석판 윗면은 돌의 결(아래에서).
                grain_last(&mut p, GRAIN_SOIL);
                let mark = wet[z * lv.w + x];
                if mark == 1 {
                    // 고인 물(0301): 줄눈판이 물 밑바닥으로 남고(방랑자의 그림자가 비친다), 수면은 제 덩어리로.
                    if waters
                        .last()
                        .is_none_or(|w| w.verts.len() > WATER_PIECE_VERTS)
                    {
                        waters.push(empty(None));
                    }
                    let is_water = |cx: i64, cz: i64| {
                        cx >= 0
                            && cz >= 0
                            && (cx as usize) < lv.w
                            && (cz as usize) < lv.h
                            && wet[cz as usize * lv.w + cx as usize] == 1
                    };
                    water_cell(
                        waters.last_mut().unwrap(),
                        (x, z),
                        c,
                        &is_water,
                        &gnd.shore_of(x, z),
                        &on,
                        &|p| lit(p, Vec3::Y, &lights),
                    );
                    continue;
                }
                if mark == 3 {
                    // 레일(0208): 자갈 바닥 + 침목 셋(가로) + 쇠 레일(세로, 칸 가운데).
                    let flat = |y: f32, x0: f32, x1: f32, z0: f32, z1: f32| {
                        [
                            on(c + vec3(x0, y, z0)),
                            on(c + vec3(x1, y, z0)),
                            on(c + vec3(x1, y, z1)),
                            on(c + vec3(x0, y, z1)),
                        ]
                    };
                    quad_lm(
                        &mut p,
                        flat(MORTAR_Y + 0.02, -h, h, -h, h),
                        mul(BALLAST, 0.9 + 0.2 * hash(x, z, 63)),
                        &uv_of,
                    );
                    grain_last(&mut p, GRAIN_SOIL);
                    for t in 0..3 {
                        let zc = -h + (t as f32 + 0.5) * (2.0 * h / 3.0);
                        quad_lm(
                            &mut p,
                            flat(SLAB_LOW, -h * 0.95, h * 0.95, zc - 0.13, zc + 0.13),
                            mul(SLEEPER, 0.85 + 0.25 * hash(x, z, 64 + t)),
                            &uv_of,
                        );
                    }
                    quad_lm(
                        &mut p,
                        flat(SLAB_HIGH + 0.005, -0.07, 0.07, -h, h),
                        RAIL,
                        &uv_of,
                    );
                    continue;
                }
                if mark == 2 {
                    // 마른 물길: 마른 흙 + 잔돌 몇(석판 없음).
                    quad_lm(
                        &mut p,
                        [
                            on(c + vec3(-h, MORTAR_Y + 0.02, -h)),
                            on(c + vec3(h, MORTAR_Y + 0.02, -h)),
                            on(c + vec3(h, MORTAR_Y + 0.02, h)),
                            on(c + vec3(-h, MORTAR_Y + 0.02, h)),
                        ],
                        mul(CHANNEL, 0.9 + 0.2 * hash(x, z, 61)),
                        &uv_of,
                    );
                    grain_last(&mut p, GRAIN_SOIL);
                    for t in 0..4u32 {
                        let o = c + vec3(
                            (hash(x, z, 70 + t) - 0.5) * 1.6,
                            0.0,
                            (hash(x, z, 74 + t) - 0.5) * 1.6,
                        );
                        let r = 0.08 + 0.1 * hash(x, z, 78 + t);
                        quad_lm(
                            &mut p,
                            [
                                on(o + vec3(-r, MORTAR_Y + 0.05, -r)),
                                on(o + vec3(r, MORTAR_Y + 0.05, -r)),
                                on(o + vec3(r, MORTAR_Y + 0.05, r)),
                                on(o + vec3(-r, MORTAR_Y + 0.05, r)),
                            ],
                            mul(PEBBLE, 0.8 + 0.3 * hash(x, z, 82 + t)),
                            &uv_of,
                        );
                    }
                    continue;
                }
                // 땅(0270 A): 석판 대신 칸 경계 없이 이어진 얼룩 — 칸을 2×2로 나눠 정점 색을 월드 자리에서 고른다(이웃 칸의 같은 자리 =
                // 같은 색이라 이음이 없다). 그 위에 자갈 몇·풀 다발, 몇 칸에만 부서진 석판이 섬처럼 남는다(아래 석판 길이 `island`만).
                let island = match floor.ground {
                    Some(g) => {
                        for (i, j) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
                            let (x0, z0) = (-h + i * h, -h + j * h);
                            let corners = [(x0, z0), (x0 + h, z0), (x0 + h, z0 + h), (x0, z0 + h)]
                                .map(|(a, b)| on(c + vec3(a, GROUND_Y, b)));
                            let cols = corners.map(|v| ground_color(floor, &g, v));
                            quad_lm_cols(&mut p, corners, cols, &uv_of);
                            grain_last(&mut p, GRAIN_SOIL);
                        }
                        let n = (g.pebbles * 2.0 * hash(x, z, 210)).round() as u32;
                        for t in 0..n.min(6) {
                            let o = c + vec3(
                                (hash(x, z, 211 + t) - 0.5) * 1.8,
                                0.0,
                                (hash(x, z, 217 + t) - 0.5) * 1.8,
                            );
                            let r = 0.05 + 0.09 * hash(x, z, 223 + t);
                            let y = GROUND_Y + 0.02;
                            quad_lm(
                                &mut p,
                                [
                                    on(o + vec3(0.0, y, -r)),
                                    on(o + vec3(r, y, 0.0)),
                                    on(o + vec3(0.0, y, r)),
                                    on(o + vec3(-r, y, 0.0)),
                                ],
                                mul(g.gravel, 0.8 + 0.35 * hash(x, z, 229 + t)),
                                &uv_of,
                            );
                        }
                        if hash(x, z, 235) < g.grass {
                            let a = vec3(hash(x, z, 236) - 0.5, 0.0, hash(x, z, 237) - 0.5);
                            tuft(
                                &mut sides,
                                on(c + a * 1.6 + Vec3::Y * GROUND_Y),
                                x * 13 + 3,
                                z * 7 + 1,
                                &lights,
                                &floor.grass,
                            );
                        }
                        // 섬은 칸마다 따로가 아니라 큰 얼룩 안에 무리로(폐허의 깔린 터) — 판 하나하나는 아래에서 얼룩 가장자리를 따라 거른다.
                        field(c.x, c.z, ISLAND_SCALE, 239) > 1.0 - g.islands - 0.06
                    }
                    None => true,
                };
                // 석판(0060 W2·0061): 칸마다 1m 넷 — 짝 둘은 가끔 하나로 붙고(긴 판), 꼭대기는 걷는 면 아래 1.5~5cm로 들쭉날쭉, 몇은 한쪽이 들리고,
                // 몇은 빠져 흙 + 풀. 옆면이 있어 카메라 쪽 모서리에 밝은 선(0061 화면 공간 선)이 붙는다.
                // 0268(사장 2026-11-22 "바닥의 격자… 좀 어떻게 못하나"): 칸마다 같은 1m 넷이면 줄눈이 바닥 전체에 곧은 격자로 이어졌다 —
                // 칸마다 칼 자리가 다른 크고 작은 판으로(`slab_cuts`).
                let slabs = if island { slab_cuts(x, z) } else { Vec::new() };
                for (off, half, i) in slabs {
                    // 땅 위의 섬(0270 A): 칸의 판 몇만 남는다(부서진 폐허).
                    if let Some(g) = floor.ground {
                        let o = c + off;
                        let inside = field(o.x, o.z, ISLAND_SCALE, 239) - (1.0 - g.islands);
                        if inside < 0.1 * hash(x, z, i + 240) || hash(x, z, i + 241) < 0.15 {
                            continue;
                        }
                    }
                    let r = hash(x, z, i);
                    let o = c + off;
                    let g = half - vec2(0.03, 0.03) * hash(x, z, i + 7);
                    if hash(x, z, i + 31) > 1.0 - floor.bare {
                        // 빠진 석판: 흙 + 풀 두 다발.
                        quad_lm(
                            &mut p,
                            [
                                on(o + vec3(-g.x, MORTAR_Y + 0.01, -g.y)),
                                on(o + vec3(g.x, MORTAR_Y + 0.01, -g.y)),
                                on(o + vec3(g.x, MORTAR_Y + 0.01, g.y)),
                                on(o + vec3(-g.x, MORTAR_Y + 0.01, g.y)),
                            ],
                            floor.dirt,
                            &uv_of,
                        );
                        grain_last(&mut p, GRAIN_SOIL);
                        for t in 0..3 {
                            let a = vec3(
                                hash(x, z, i + 40 + t) - 0.5,
                                0.0,
                                hash(x, z, i + 44 + t) - 0.5,
                            );
                            tuft(
                                &mut sides,
                                on(o + a * g.x + Vec3::Y * MORTAR_Y),
                                x * 7 + i as usize,
                                z * 3 + t as usize,
                                &lights,
                                &floor.grass,
                            );
                        }
                        continue;
                    }
                    let base = if hash(x / 2, z / 2, 99) > 1.0 - floor.moss && r > 0.4 {
                        floor.moss_slab
                    } else {
                        floor.slab
                    };
                    let col = if look.calm {
                        mul(base, (0.94 + 0.12 * r) * (0.90 + 0.20 * patch(x, z)))
                    } else {
                        mul(base, 0.8 + 0.35 * r)
                    };
                    // 0242(사장 설문 10-5 "전체 색이 너무 단조롭다"): 큰 얼룩(3칸 묶음)으로 따뜻한 돌(모래빛)을 섞는다 —
                    // 칸마다의 밝기 차는 키우지 않고(0140) 색의 결만 남보라 하나에서 둘로.
                    let col = if hash(x / 3, z / 3, 77) > 0.62 {
                        Color::new(col.r * 1.16, col.g * 1.02, col.b * 0.84, col.a)
                    } else {
                        col
                    };
                    let top = SLAB_LOW + (SLAB_HIGH - SLAB_LOW) * hash(x, z, i + 13);
                    // 몇은 한쪽 변이 들린다(빛 띠가 달라지고 모서리가 선다).
                    let lift = if hash(x, z, i + 17) > 0.85 {
                        SLAB_LIFT
                    } else {
                        0.0
                    };
                    let tilt_x = hash(x, z, i + 19) > 0.5;
                    let ys = |sx: f32, sz: f32| {
                        let up = if tilt_x { sx } else { sz };
                        (top + if up > 0.0 { lift } else { 0.0 }).min(0.0)
                    };
                    let corner = |sx: f32, sz: f32| on(o + vec3(sx * g.x, ys(sx, sz), sz * g.y));
                    let foot = |sx: f32, sz: f32| on(o + vec3(sx * g.x, MORTAR_Y, sz * g.y));
                    let tops = [
                        corner(-1.0, -1.0),
                        corner(1.0, -1.0),
                        corner(1.0, 1.0),
                        corner(-1.0, 1.0),
                    ];
                    quad_lm(&mut p, tops, col, &uv_of);
                    grain_last(&mut p, GRAIN_STONE);
                    let side = mul(col, if look.calm { SLAB_SIDE_CALM } else { SLAB_SIDE });
                    for (a, b, n) in [
                        ((-1.0, -1.0), (1.0, -1.0), Vec3::NEG_Z),
                        ((1.0, -1.0), (1.0, 1.0), Vec3::X),
                        ((1.0, 1.0), (-1.0, 1.0), Vec3::Z),
                        ((-1.0, 1.0), (-1.0, -1.0), Vec3::NEG_X),
                    ] {
                        quad_lm_n(
                            &mut p,
                            [
                                foot(a.0, a.1),
                                foot(b.0, b.1),
                                corner(b.0, b.1),
                                corner(a.0, a.1),
                            ],
                            side,
                            &uv_of,
                            n,
                        );
                    }
                }
                // 벽 밑 풀(0060 W2): 벽 칸에 닿은 변마다 반쯤, 변을 따라 아무 자리에.
                for (k, (dx, dz)) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)]
                    .into_iter()
                    .enumerate()
                {
                    let (nx, nz) = (x as i32 + dx, z as i32 + dz);
                    if nx < 0 || nz < 0 || lv.cell(nx as usize, nz as usize) != b'#' {
                        continue;
                    }
                    if hash(x, z, 60 + k as u32) > 0.5 {
                        continue;
                    }
                    let along = (hash(x, z, 64 + k as u32) - 0.5) * (CELL - 0.4);
                    let d = vec3(dx as f32, 0.0, dz as f32);
                    let pos = c + d * (h - 0.15) + vec3(d.z, 0.0, d.x) * along;
                    tuft(
                        &mut sides,
                        on(pos + Vec3::Y * MORTAR_Y),
                        x * 5 + k,
                        z * 11 + k,
                        &lights,
                        &floor.grass,
                    );
                }
                // 옹벽과 턱 테(0043): 이웃 칸(걷는 칸·허공)보다 높으면 그 변에 이웃을 바라보는 면, 걸음보다 높으면 위 모서리에 밝은 테.
                for (nx, nz) in neighbors(x, z) {
                    let d = vec3(nx as f32 - x as f32, 0.0, nz as f32 - z as f32);
                    let e = c + d * h;
                    let side = vec3(d.z, 0.0, -d.x) * h;
                    let (a, b) = (e - side, e + side);
                    let below = |v: Vec3| -> Option<f32> {
                        if lv.walkable(nx, nz) {
                            Some(gy(nx, nz, v))
                        } else if lv.cell(nx, nz) == b' ' && lv.height(nx, nz).is_none() {
                            Some(0.0f32.min(gy(x, z, v)) - 0.5)
                        } else {
                            None // 벽·바위 단·꺼진 땅은 제 그림이 맡는다.
                        }
                    };
                    let (Some(la), Some(lb)) = (below(a), below(b)) else {
                        continue;
                    };
                    let (ha, hb) = (gy(x, z, a), gy(x, z, b));
                    if ha <= la + 1e-3 && hb <= lb + 1e-3 {
                        continue;
                    }
                    let ledge_from = sides.verts.len();
                    wall_face(
                        &mut sides,
                        [
                            a + Vec3::Y * la,
                            b + Vec3::Y * lb,
                            b + Vec3::Y * hb,
                            a + Vec3::Y * ha,
                        ],
                        d,
                        floor.ledge,
                        &lights,
                    );
                    if (ha - la).max(hb - lb) > GROUND_STEP {
                        let inset = -d * RIM_W;
                        quad(
                            &mut sides,
                            [
                                a + Vec3::Y * (ha + 0.03),
                                b + Vec3::Y * (hb + 0.03),
                                b + inset + Vec3::Y * (hb + 0.03),
                                a + inset + Vec3::Y * (ha + 0.03),
                            ],
                            Vec3::Y,
                            mul(floor.edge, RIM_TONE),
                            &lights,
                        );
                    }
                    grain(&mut sides, ledge_from, GRAIN_STONE);
                }
            }
            if !p.verts.is_empty() {
                pieces.push(p);
            }
            if !sides.verts.is_empty() {
                pieces.push(sides);
            }
        }
        // 수면(0301)은 바닥 뒤에 — 가리지 않는 덩어리라 상주 지형의 바람 묶음으로 간다(반투명 — 밑바닥 위에 섞인다).
        pieces.append(&mut waters);
        // 뿌리줄의 가닥(0400) — 규칙과 예고는 `world::roots` · `telegraph::roots`, 여기는 누워 있는 몸만.
        if floor.root_strands {
            pieces.append(&mut crate::rootwork::lines(lv, &gnd, &lights));
        }
        // 벽: 칸마다 덩어리 하나(높이를 조금씩 — 무너진 성벽). 칸마다 가림 상자.
        for z in 0..lv.h {
            for x in 0..lv.w {
                if lv.cell(x, z) != b'#' {
                    continue;
                }
                let c = lv.at(x, z);
                let h = CELL * 0.5;
                let top = wall_top(x, z);
                // 곁에 꺼진 땅이 있으면 벽도 그 바닥까지 내려 그린다(0035).
                let foot = neighbors(x, z)
                    .filter_map(|(nx, nz)| {
                        (lv.cell(nx, nz) == b' ')
                            .then(|| lv.height(nx, nz))
                            .flatten()
                    })
                    .fold(0.0f32, f32::min);
                let min = vec3(c.x - h, foot, c.z - h);
                let max = vec3(c.x + h, top, c.z + h);
                let mut p = empty(Some(Aabb { min, max }));
                let shade = 0.85 + 0.25 * hash(x, z, 5);
                let tops = solid_tops(x, z);
                let hidden = hidden_sides(top, tops);
                // 돌 쌓기(0327): 덩어리는 줄눈 색의 밑이 되고, 보이는 옆면에 켜마다 엇갈린 돌을, 꼭대기에 갓돌을 얹는다.
                // 갓돌은 드러난 옆면이 하나라도 있는 칸에만 — 넓은 벽 덩어리의 속은 통짜 지붕으로 쉰다(다 깔면 포장한 바닥으로 읽혔다).
                let roots = floor.walling == Walling::Roots;
                let stone = look.stone && !roots;
                let rim = stone && hidden.iter().any(|h| !h);
                let under = match (roots, stone) {
                    (true, _) => ROOT_GULLY,
                    (false, true) => STONE_MORTAR,
                    (false, false) => 1.0,
                };
                column(
                    &mut p,
                    min,
                    max,
                    mul(floor.wall, shade * under),
                    mul(floor.wall_top, if rim { STONE_MORTAR } else { 1.0 }),
                    &lights,
                    hidden,
                );
                if stone || roots {
                    // 이웃 넷(+z · −z · +x · −x — `column`의 차례).
                    let near = [(0i32, 1i32), (0, -1), (1, 0), (-1, 0)];
                    for (i, (dx, dz)) in near.into_iter().enumerate() {
                        if hidden[i] {
                            continue;
                        }
                        // 곁의 낮은 덩어리 · 올라온 바닥에 가려진 아래쪽에는 쌓지 않는다.
                        let (nx, nz) = (x as i32 + dx, z as i32 + dz);
                        let ground = (nx >= 0 && nz >= 0 && lv.walkable(nx as usize, nz as usize))
                            .then(|| gnd.center(nx as usize, nz as usize).y - 0.15);
                        let lo = tops[i].or(ground).unwrap_or(min.y);
                        // 뿌리 가닥은 걷는 쪽에서 보이는 면에만(0400 QA): 걷는 칸에 맞닿은 면과, 그 앞줄 벽 위로 넘겨다보이는 턱.
                        // 바깥의 빈 곳 · 벽 덩어리 속의 턱은 어두운 밑의 면으로 남는다.
                        if roots && ground.is_none() {
                            let front = tops[i].is_some()
                                && neighbors(nx as usize, nz as usize)
                                    .any(|(a, b)| lv.walkable(a, b));
                            if !front || top - lo < ROOT_LEDGE {
                                continue;
                            }
                        }
                        // 접촉 지우기(0328): 걷는 땅에 선 면의 발치는 그 땅의 빛으로 — 낮은 덩어리 위에 선 면은 그대로.
                        let contact = match (look.contact, tops[i], ground) {
                            (true, None, Some(g)) => {
                                let at = lv.at(nx as usize, nz as usize);
                                let tint = match floor.ground {
                                    Some(soil) => ground_color(floor, &soil, at),
                                    None => floor.dirt,
                                };
                                Some((g + 0.15, tint))
                            }
                            _ => None,
                        };
                        let raise = if roots {
                            crate::rootwork::wall
                        } else {
                            masonry
                        };
                        raise(
                            &mut p,
                            min,
                            max,
                            i,
                            lo,
                            mul(floor.wall, shade),
                            contact,
                            &lights,
                        );
                    }
                }
                if rim {
                    capstones(
                        &mut p,
                        c,
                        top,
                        hidden.map(|h| !h),
                        floor.wall_top,
                        (x, z),
                        &lights,
                    );
                }
                // 위에 얹힌 돌 하나(몇 칸만).
                if !roots && hash(x, z, 9) > 0.6 {
                    let s = 0.35 + 0.3 * hash(x, z, 11);
                    let o = vec3(
                        c.x + (hash(x, z, 12) - 0.5),
                        top + if rim { CAP_LIFT } else { 0.0 },
                        c.z + (hash(x, z, 13) - 0.5),
                    );
                    block(
                        &mut p,
                        o - vec3(s, 0.0, s),
                        o + vec3(s, s * 0.9, s),
                        mul(floor.wall, shade * 0.9),
                        floor.wall_top,
                        &lights,
                    );
                }
                // 옛 물자국(0401): 젖었던 켜는 어둡고, 물이 멎은 윗줄은 마른 소금기로 조금 밝다.
                if floor.tide > 0.0 {
                    let low = neighbors(x, z)
                        .filter(|(nx, nz)| lv.walkable(*nx, *nz))
                        .map(|(nx, nz)| gnd.center(nx, nz).y)
                        .fold(f32::MAX, f32::min);
                    for v in &mut p.verts {
                        let k = match v.position.y - low - floor.tide {
                            d if d < 0.0 => TIDE_WET,
                            d if d < TIDE_SALT_H => TIDE_SALT,
                            _ => 1.0,
                        };
                        for c in &mut v.color[..3] {
                            *c = (*c as f32 * k).min(255.0) as u8;
                        }
                    }
                }
                // 결(0328): 여기까지가 돌이다(덩어리 · 쌓은 돌 · 갓돌 · 얹힌 돌) — 뿌리는 아니다.
                if !roots {
                    grain(&mut p, 0, GRAIN_STONE);
                }
                // 벽을 타는 뿌리(0063 E3): 걸을 수 있는 쪽 면에 몇 줄기 — 벽과 같은 덩어리라 같이 옅어진다.
                for (i, (nx, nz)) in neighbors(x, z).enumerate() {
                    if !flora
                        || roots
                        || !lv.walkable(nx, nz)
                        || hash(x, z, 40 + i as u32) > ROOT_SHARE
                    {
                        continue;
                    }
                    let out = (lv.at(nx, nz) - c).normalize_or_zero();
                    let along = Vec3::Y.cross(out) * (hash(x, z, 50 + i as u32) - 0.5) * CELL * 0.6;
                    let face = c + out * (h + if look.stone { STONE_PROUD } else { 0.0 }) + along;
                    crate::flora::wall_root(
                        &mut p,
                        vec3(face.x, top, face.z),
                        out,
                        gnd.center(nx, nz).y,
                        (x * 131 + z * 17 + i) as u32,
                        floor.root,
                        &lights,
                    );
                }
                pieces.push(p);
            }
        }
        // 배경 높낮이(0035): 바깥 칸마다 높으면 바위 단(가림 상자 — 앞을 막으면 옅게), 낮으면 꺼진 바닥 + 이웃보다 낮은 쪽 벼랑면.
        let mut void_y: f32 = -0.03;
        for z in 0..lv.h {
            for x in 0..lv.w {
                if lv.cell(x, z) != b' ' {
                    continue;
                }
                let Some(hgt) = lv.height(x, z) else { continue };
                let c = lv.at(x, z);
                let hh = CELL * 0.5;
                if hgt > 0.0 {
                    let min = vec3(c.x - hh, 0.0, c.z - hh);
                    let max = vec3(c.x + hh, hgt, c.z + hh);
                    let mut p = empty(Some(Aabb { min, max }));
                    let shade = 0.85 + 0.25 * hash(x, z, 21);
                    column(
                        &mut p,
                        min,
                        max,
                        mul(floor.rock, shade),
                        mul(floor.rock_top, shade),
                        &lights,
                        hidden_sides(hgt, solid_tops(x, z)),
                    );
                    if hash(x, z, 22) > 0.55 {
                        let s = 0.25 + 0.35 * hash(x, z, 23);
                        let o = vec3(
                            c.x + (hash(x, z, 24) - 0.5),
                            hgt,
                            c.z + (hash(x, z, 25) - 0.5),
                        );
                        block(
                            &mut p,
                            o - vec3(s, 0.0, s),
                            o + vec3(s, s, s),
                            mul(floor.rock, shade * 0.9),
                            floor.rock_top,
                            &lights,
                        );
                    }
                    grain(&mut p, 0, GRAIN_STONE);
                    // 식생(0063 E3): 바위 단 위에 나무 몇 그루·덤불. 나무는 가림 상자를 넓혀 앞을 막으면 같이 옅어진다.
                    let on = vec3(
                        c.x + (hash(x, z, 32) - 0.5) * CELL * 0.5,
                        hgt,
                        c.z + (hash(x, z, 33) - 0.5) * CELL * 0.5,
                    );
                    let seed = (x * 977 + z * 131) as u32;
                    // 빽빽한 숲(0262): 걷는 땅 바로 곁(8방향) 칸은 덤불만.
                    let by_path = woods.dense()
                        && (-1i32..=1).any(|dz| {
                            (-1i32..=1).any(|dx| {
                                let (nx, nz) = (x as i32 + dx, z as i32 + dz);
                                nx >= 0 && nz >= 0 && lv.walkable(nx as usize, nz as usize)
                            })
                        });
                    if !flora || woods.share <= 0.0 {
                    } else if !by_path && hash(x, z, 30) < woods.share {
                        let b = crate::flora::tree(&mut p, on, seed, woods.live, &lights);
                        if let Some(a) = p.aabb.as_mut() {
                            a.min = a.min.min(b.min);
                            a.max = a.max.max(b.max);
                        }
                    } else if hash(x, z, 31) < BUSH_SHARE {
                        let size = 0.5 + 0.4 * hash(x, z, 34);
                        crate::flora::bush(&mut p, on, seed, size, woods.live, &lights);
                    }
                    pieces.push(p);
                } else {
                    void_y = void_y.min(hgt - 0.5);
                    let mut p = empty(None);
                    let k = 0.7 + 0.3 * hash(x, z, 26);
                    quad(
                        &mut p,
                        [
                            vec3(c.x - hh, hgt, c.z - hh),
                            vec3(c.x + hh, hgt, c.z - hh),
                            vec3(c.x + hh, hgt, c.z + hh),
                            vec3(c.x - hh, hgt, c.z + hh),
                        ],
                        Vec3::Y,
                        mul(floor.pit, k),
                        &lights,
                    );
                    // 떨어진 돌덩이 몇 개(깊이 단서).
                    if hash(x, z, 27) > 0.5 {
                        let s = 0.2 + 0.3 * hash(x, z, 28);
                        let o = vec3(
                            c.x + (hash(x, z, 29) - 0.5) * 1.2,
                            hgt,
                            c.z + (hash(x, z, 30) - 0.5) * 1.2,
                        );
                        block(
                            &mut p,
                            o - vec3(s, 0.0, s),
                            o + vec3(s, s * 0.8, s),
                            mul(floor.wall, 0.6 * k),
                            mul(floor.wall_top, k),
                            &lights,
                        );
                    }
                    // 벼랑면: 이웃이 더 높으면(걷는 바닥 0·덜 꺼진 땅) 그 경계에 이 칸을 바라보는 면.
                    for (nx, nz) in neighbors(x, z) {
                        let top = match lv.cell(nx, nz) {
                            b' ' => match lv.height(nx, nz) {
                                Some(v) => v.min(0.0),
                                None => continue,
                            },
                            _ if lv.walkable(nx, nz) => gnd.center(nx, nz).y,
                            _ => 0.0,
                        };
                        if top <= hgt + 1e-3 {
                            continue;
                        }
                        let d = vec3(nx as f32 - x as f32, 0.0, nz as f32 - z as f32);
                        let e = c + d * hh;
                        let side = vec3(d.z, 0.0, -d.x) * hh;
                        // 위 모서리는 벽돌빛 그대로, 바닥 쪽은 어둡게 — 깊이가 읽히게.
                        let base = p.verts.len() as u16;
                        let corners = [
                            e - side + Vec3::Y * hgt,
                            e + side + Vec3::Y * hgt,
                            e + side + Vec3::Y * top,
                            e - side + Vec3::Y * top,
                        ];
                        for (i, v) in corners.iter().enumerate() {
                            let l = lit(*v, -d, &lights) * if i < 2 { 0.3 } else { 1.0 };
                            let col = mul(floor.wall, 0.9 * k);
                            p.verts.push(with_normal(
                                Vertex::new(
                                    v.x,
                                    v.y,
                                    v.z,
                                    0.0,
                                    0.0,
                                    Color::new(col.r * l.x, col.g * l.y, col.b * l.z, 1.0),
                                ),
                                -d,
                            ));
                        }
                        p.idx.extend_from_slice(&[
                            base,
                            base + 1,
                            base + 2,
                            base,
                            base + 2,
                            base + 3,
                        ]);
                    }
                    pieces.push(p);
                }
            }
        }
        // 소품: 모델이 있으면 첫 자세를 굽고, 없으면 상자.
        let mut pose = Vec::new();
        for pr in &lv.props {
            let half = pr.kind.half();
            let hh = pr.kind.height();
            let aabb = (half != Vec2::ZERO).then(|| Aabb {
                min: vec3(pr.pos.x - half.x, pr.pos.y, pr.pos.z - half.y),
                max: vec3(pr.pos.x + half.x, pr.pos.y + hh, pr.pos.z + half.y),
            });
            let mut p = empty(aabb);
            if let Some(e) = lib.get(pr.kind.model()) {
                e.model.pose(e.pick(&["idle"]), 0.0, &mut pose);
                let inst = Mat4::from_translation(pr.pos) * Mat4::from_rotation_y(pr.yaw);
                if matches!(pr.kind, PropKind::Brazier | PropKind::Hearth) && cold(pr.pos) {
                    Batch::bake_model_dark(
                        &mut p.verts,
                        &mut p.idx,
                        e,
                        &pose,
                        inst,
                        WHITE,
                        &lights,
                    );
                } else {
                    Batch::bake_model(&mut p.verts, &mut p.idx, e, &pose, inst, WHITE, &lights);
                }
                p.tex = Some(e.tex.clone());
            } else {
                let s = if half == Vec2::ZERO {
                    vec2(0.4, 0.4)
                } else {
                    half
                };
                block(
                    &mut p,
                    vec3(pr.pos.x - s.x, pr.pos.y, pr.pos.z - s.y),
                    vec3(pr.pos.x + s.x, pr.pos.y + hh, pr.pos.z + s.y),
                    prop_color(pr.kind),
                    floor.wall_top,
                    &lights,
                );
            }
            // 가림 상자(0094) = 구운 정점의 실제 범위 — 부딪힘 상자(종류별 반폭)는 회전(yaw)을 모르고 모델보다 좁을 수 있다
            // (벽 조각 깊이 0.4 대 0.83m, 부러진 기둥 조각 0.6 대 1.07m). 지나가는 소품(돌무더기)도 가리면 옅어진다.
            p.aabb = vert_bounds(&p.verts).or(p.aabb);
            pieces.push(p);
        }
        // 쓰러진 통나무(0262): 정점마다 매끈한 법선의 관(`flora::log`) — 식생을 꺼도 굽는다(뛰어넘는 턱의 그림이다).
        for (a, b, seed) in logs {
            let mut p = empty(None);
            crate::flora::log(&mut p, a, b, LOG_R, seed, &lights);
            p.aabb = vert_bounds(&p.verts);
            pieces.push(p);
        }
        crate::render::set_bake_shade(None);
        let bounds = pieces
            .iter()
            .map(|p| {
                let (lo, hi) = crate::render::bounds(p.verts.iter().map(|v| v.position));
                (lo - Vec3::splat(SWAY_PAD), hi + Vec3::splat(SWAY_PAD))
            })
            .collect();
        Scenery {
            over: Vec::new(),
            bounds,
            pieces,
            occ: std::rc::Rc::new(occ),
            lights,
            extent: lv.half_extent() * 3.0,
            void_y,
            walk_min: walk_min(&lv.ground()),
        }
    }
}

/// 정점들을 감싸는 상자(없으면 없음).
fn vert_bounds(v: &[Vertex]) -> Option<Aabb> {
    let mut it = v.iter().map(|q| q.position);
    let first = it.next()?;
    let (mut lo, mut hi) = (first, first);
    for q in it {
        lo = lo.min(q);
        hi = hi.max(q);
    }
    Some(Aabb { min: lo, max: hi })
}

/// 걸을 수 있는 칸 가운데 가장 낮은 땅(경사로는 낮은 끝). 걸을 칸이 없으면 0.
fn walk_min(g: &Ground) -> f32 {
    use crate::ground::Cell;
    g.cells
        .iter()
        .filter_map(|c| match *c {
            Cell::Solid => None,
            Cell::Flat(h) => Some(h),
            Cell::Ramp { from, to, .. } => Some(from.min(to)),
        })
        .reduce(f32::min)
        .unwrap_or(0.0)
}

/// 빛 지도를 입은 세운 면(석판 옆면, 0060 W2): 법선을 주는 판.
fn quad_lm_n(p: &mut Piece, corners: [Vec3; 4], col: Color, uv: &dyn Fn(Vec3) -> Vec2, n: Vec3) {
    let base = p.verts.len() as u16;
    let c2 = Color::new(
        (col.r * 2.0).min(1.0),
        (col.g * 2.0).min(1.0),
        (col.b * 2.0).min(1.0),
        col.a,
    );
    for c in corners {
        let t = uv(c);
        p.verts
            .push(with_normal(Vertex::new(c.x, c.y, c.z, t.x, t.y, c2), n));
    }
    p.idx
        .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
}

/// 풀 한 다발(0060 W2, t3ssel8r 풍): 굵은 세모 잎 일곱(화면에서 1px = 약 3.5cm라 잎 폭 10cm·키 30~50cm) — 밑동은 어둡고 끝은 밝게, 법선은 위(바닥과 같은 빛, 잎끼리 선이 서지 않게).
/// `sx`·`sz`는 모양을 고르는 씨앗(같은 지도 = 같은 풀).
fn tuft(p: &mut Piece, at: Vec3, sx: usize, sz: usize, lights: &[Light], look: &[Color; 2]) {
    for b in 0..7u32 {
        let ang = std::f32::consts::TAU * (b as f32 / 7.0 + hash(sx, sz, 200 + b) * 0.3);
        let (s, c) = ang.sin_cos_d();
        let dir = vec3(c, 0.0, s);
        let side = vec3(-s, 0.0, c) * 0.07;
        let r = 0.03 + 0.12 * hash(sx, sz, 210 + b);
        // 0242: 키 30~50cm → 40~65cm(쿼터뷰에서 바닥 결이 아니라 풀로 읽히게).
        let hgt = 0.4 + 0.25 * hash(sx, sz, 220 + b);
        let lean = 0.08 + 0.12 * hash(sx, sz, 230 + b);
        let foot = at + dir * r;
        let tip = foot + dir * lean + Vec3::Y * hgt;
        let base = p.verts.len() as u16;
        // 풀 끝만 바람에 흔들린다(밑동은 땅에 박혀 있다, 0142).
        for (q, col, tip_sway) in [
            (foot - side, look[0], 0.0),
            (foot + side, look[0], 0.0),
            (tip, look[1], 1.0),
        ] {
            let l = lit(q, Vec3::Y, lights);
            let mut v = with_normal(
                Vertex::new(
                    q.x,
                    q.y,
                    q.z,
                    0.0,
                    0.0,
                    Color::new(col.r * l.x, col.g * l.y, col.b * l.z, 1.0),
                ),
                Vec3::Y,
            );
            sway(&mut v, tip_sway);
            p.verts.push(v);
        }
        p.idx.extend_from_slice(&[base, base + 1, base + 2]);
    }
}

/// 빛 지도를 입은 바닥 판(0044): 정점 색 = 바탕색 × 2(빛 지도가 빛의 반을 담는다), UV = 월드 XZ.
/// `quad_lm`에 꼭짓점마다의 색(땅의 얼룩 — 0270 A).
fn quad_lm_cols(p: &mut Piece, corners: [Vec3; 4], cols: [Color; 4], uv: &dyn Fn(Vec3) -> Vec2) {
    let base = p.verts.len() as u16;
    let mut n = (corners[1] - corners[0])
        .cross(corners[2] - corners[0])
        .normalize_or(Vec3::Y);
    if n.y < 0.0 {
        n = -n;
    }
    for (c, col) in corners.into_iter().zip(cols) {
        let t = uv(c);
        let c2 = Color::new(
            (col.r * 2.0).min(1.0),
            (col.g * 2.0).min(1.0),
            (col.b * 2.0).min(1.0),
            col.a,
        );
        p.verts
            .push(with_normal(Vertex::new(c.x, c.y, c.z, t.x, t.y, c2), n));
    }
    p.idx
        .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
}

/// 월드 자리의 매끈한 0..1 값(`scale` m 격자의 `hash`를 부드럽게 이음 — 칸과 상관없이 이어진다, 0270 A).
fn field(x: f32, z: f32, scale: f32, k: u32) -> f32 {
    let (fx, fz) = (x / scale + 1000.0, z / scale + 1000.0);
    let (ix, iz) = (fx.floor(), fz.floor());
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (tx, tz) = (s(fx - ix), s(fz - iz));
    let h = |dx: usize, dz: usize| hash(ix as usize + dx, iz as usize + dz, k);
    let a = h(0, 0) + (h(1, 0) - h(0, 0)) * tx;
    let b = h(0, 1) + (h(1, 1) - h(0, 1)) * tx;
    a + (b - a) * tz
}

/// 땅의 색(0270 A): 흙에 자갈 빛을 조금 섞고, 큰 얼룩으로 이끼(몫 `moss_amt` 남짓), 작은 얼룩으로 밝기 — 칸마다 튀지 않는다(0140).
fn ground_color(f: &FloorLook, g: &Soil, v: Vec3) -> Color {
    let lerp = |a: Color, b: Color, t: f32| {
        Color::new(
            a.r + (b.r - a.r) * t,
            a.g + (b.g - a.g) * t,
            a.b + (b.b - a.b) * t,
            1.0,
        )
    };
    let base = lerp(f.dirt, g.gravel, 0.3 * field(v.x, v.z, 3.0, 253));
    let t = field(v.x, v.z, 5.5, 251);
    let m = ((t - (1.0 - g.moss_amt)) / 0.18 + 0.5).clamp(0.0, 1.0);
    let m = m * m * (3.0 - 2.0 * m);
    mul(lerp(base, g.moss, m), 0.9 + 0.2 * field(v.x, v.z, 1.6, 252))
}

fn quad_lm(p: &mut Piece, corners: [Vec3; 4], col: Color, uv: &dyn Fn(Vec3) -> Vec2) {
    let base = p.verts.len() as u16;
    let c2 = Color::new(
        (col.r * 2.0).min(1.0),
        (col.g * 2.0).min(1.0),
        (col.b * 2.0).min(1.0),
        col.a,
    );
    // 법선은 판 모서리에서(경사로는 기운다) — 위를 보게.
    let mut n = (corners[1] - corners[0])
        .cross(corners[2] - corners[0])
        .normalize_or(Vec3::Y);
    if n.y < 0.0 {
        n = -n;
    }
    for c in corners {
        let t = uv(c);
        p.verts
            .push(with_normal(Vertex::new(c.x, c.y, c.z, t.x, t.y, c2), n));
    }
    p.idx
        .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
}

/// 수면 덩어리 하나가 이 정점 수를 넘으면 새 덩어리(한 그리기 호출 10,000 정점 · 15,000 색인 아래 — 칸 하나는 많아야 132 정점).
const WATER_PIECE_VERTS: usize = 8000;

/// 물길의 흐름(0322 — 칸 하나, m/s · 월드 xz): **좁은 물**(2×2 물 덩이에 들지 않는 칸 — 배수로 · 못의 가는 팔)은 가까운 **넓은 물**
/// 쪽으로 제 길(물인 이웃 칸)을 따라 흐른다. 넓은 물은 고여 있고, 넓은 물이 `FLOW_REACH` 칸 안에 없는 웅덩이도 고여 있다.
/// 지도를 손대지 않고 생김새에서 읽는다 — 물 셰이더가 이 방향으로 물결의 결을 눕히고 흘린다.
pub(crate) fn water_flow(is_water: &dyn Fn(i64, i64) -> bool, x: i64, z: i64) -> Vec2 {
    let wide = |x: i64, z: i64| {
        [(-1, -1), (0, -1), (-1, 0), (0, 0)]
            .iter()
            .any(|(ox, oz)| (0..2).all(|a| (0..2).all(|b| is_water(x + ox + a, z + oz + b))))
    };
    if !is_water(x, z) || wide(x, z) {
        return Vec2::ZERO;
    }
    const DIRS: [(i64, i64); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
    // 물길로 이어진 넓은 물: 둘레(`FLOW_REACH` 칸)의 넓은 물에서 물 칸을 따라 번져 온 걸음 수 — 걸음이 줄어드는 이웃 쪽으로 흐른다.
    let n = (2 * FLOW_REACH + 1) as usize;
    let at = |dx: i64, dz: i64| ((dz + FLOW_REACH) as usize) * n + (dx + FLOW_REACH) as usize;
    let inside = |dx: i64, dz: i64| dx.abs() <= FLOW_REACH && dz.abs() <= FLOW_REACH;
    let mut steps = vec![u16::MAX; n * n];
    let mut queue = std::collections::VecDeque::new();
    let mut near: Option<(i64, i64, i64)> = None;
    for dz in -FLOW_REACH..=FLOW_REACH {
        for dx in -FLOW_REACH..=FLOW_REACH {
            if wide(x + dx, z + dz) {
                steps[at(dx, dz)] = 0;
                queue.push_back((dx, dz));
                let d = dx * dx + dz * dz;
                if near.is_none_or(|n| d < n.0) {
                    near = Some((d, dx, dz));
                }
            }
        }
    }
    while let Some((dx, dz)) = queue.pop_front() {
        let here = steps[at(dx, dz)];
        for (ox, oz) in DIRS {
            let (nx, nz) = (dx + ox, dz + oz);
            if inside(nx, nz) && steps[at(nx, nz)] == u16::MAX && is_water(x + nx, z + nz) {
                steps[at(nx, nz)] = here + 1;
                queue.push_back((nx, nz));
            }
        }
    }
    let toward = |ox: i64, oz: i64| vec2(ox as f32, oz as f32) * FLOW_SPEED;
    let here = steps[at(0, 0)];
    if here != u16::MAX {
        let mut best = (here, Vec2::ZERO);
        for (ox, oz) in DIRS {
            if steps[at(ox, oz)] < best.0 {
                best = (steps[at(ox, oz)], toward(ox, oz));
            }
        }
        return best.1;
    }
    // 넓은 물과 끊긴 물길(사이에 턱 · 쇠살대): 곧은 거리로 가장 가까운 넓은 물 쪽 — 가까워지는 물 이웃이 없으면(막힌 끝) 고여 있다.
    let Some((far, dx, dz)) = near else {
        return Vec2::ZERO;
    };
    let mut best = (far, Vec2::ZERO);
    for (ox, oz) in DIRS {
        let d = (dx - ox) * (dx - ox) + (dz - oz) * (dz - oz);
        if d < best.0 && is_water(x + ox, z + oz) {
            best = (d, toward(ox, oz));
        }
    }
    best.1
}

/// 물 정점 하나: 색 × 그 자리의 빛(정점 빛 — 빛 지도를 읽지 않는다: 윤기 · 거품이 어두운 굴에서도 묻히지 않게, 빛은
/// `WATER_MIN_LIGHT` 아래로 내려가지 않는다) + 위를 보는 법선 + 물 몫.
fn water_vert(
    p: &mut Piece,
    at: Vec3,
    col: Color,
    share: f32,
    flow: Vec2,
    light: &dyn Fn(Vec3) -> Vec3,
) {
    let mut l = light(at);
    let k = (l.x + l.y + l.z) / 3.0;
    if k < WATER_MIN_LIGHT {
        l = if k > 1e-4 {
            l * (WATER_MIN_LIGHT / k)
        } else {
            Vec3::splat(WATER_MIN_LIGHT)
        };
    }
    let c = Color::new(col.r * l.x, col.g * l.y, col.b * l.z, col.a);
    // 물은 텍스처가 없다(흰 칸) — uv 칸에 흐름(m/s, 월드 xz)을 싣는다(0322).
    let mut v = with_normal(Vertex::new(at.x, at.y, at.z, flow.x, flow.y, c), Vec3::Y);
    sway(&mut v, share);
    p.verts.push(v);
}

fn water_quad(p: &mut Piece) {
    let base = p.verts.len() as u16 - 4;
    p.idx
        .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
}

/// 물 칸 하나(0301 → 0354): 수면을 `WATER_CUTS`² 조각으로 — 정점마다 물가까지의 부호 있는 거리(`Shore::at`)를 싣는다: 물가에서 먼
/// 정점일수록 깊은 색, 물가 밖(젖은 둑 `SHORE_BANK`까지)은 셰이더가 젖은 흙으로 칠하고, 그 밖의 조각은 만들지 않는다. 몇 칸에는
/// 떠 있는 이끼 잎. 정점의 색 · 몫은 자리만으로 정해져 이웃 칸과 이음매가 없다.
fn water_cell(
    p: &mut Piece,
    cell: (usize, usize),
    c: Vec3,
    is_water: &dyn Fn(i64, i64) -> bool,
    shore: &Shore,
    on: &dyn Fn(Vec3) -> Vec3,
    light: &dyn Fn(Vec3) -> Vec3,
) {
    let (x, z) = cell;
    let h = CELL * 0.5;
    let n = WATER_CUTS;
    let step = CELL / n as f32;
    // 큰 얼룩(칸 모서리의 값을 칸 안에서 잇는다 — 이웃 칸과 같은 모서리는 같은 값).
    let tone = |i: usize, j: usize| {
        let (u, v) = (i as f32 / n as f32, j as f32 / n as f32);
        let a = patch(x, z) + (patch(x + 1, z) - patch(x, z)) * u;
        let b = patch(x, z + 1) + (patch(x + 1, z + 1) - patch(x, z + 1)) * u;
        0.94 + 0.12 * (a + (b - a) * v)
    };
    // 흐름(0322): 이 칸과 이웃 여덟 칸의 것을 한 번 셈해 두고, 정점마다 둘레 네 칸(물인 것만)의 것을 섞는다 — 이웃 칸과 같은 점은 같은 값.
    let mut flows = [[None; 3]; 3];
    for (dz, row) in flows.iter_mut().enumerate() {
        for (dx, f) in row.iter_mut().enumerate() {
            let (cx, cz) = (x as i64 + dx as i64 - 1, z as i64 + dz as i64 - 1);
            *f = is_water(cx, cz).then(|| water_flow(is_water, cx, cz));
        }
    }
    let flow = |i: usize, j: usize| {
        let side = |t: f32| {
            if t < 0.5 {
                (0usize, 0.5 - t)
            } else {
                (2, t - 0.5)
            }
        };
        let ((ox, wx), (oz, wz)) = (side(i as f32 / n as f32), side(j as f32 / n as f32));
        let (mut sum, mut all) = (Vec2::ZERO, 0.0);
        for (cx, kx) in [(1, 1.0 - wx), (ox, wx)] {
            for (cz, kz) in [(1, 1.0 - wz), (oz, wz)] {
                if let Some(f) = flows[cz][cx] {
                    sum += f * (kx * kz);
                    all += kx * kz;
                }
            }
        }
        sum / all.max(1e-4)
    };
    let spot = |i: usize, j: usize| c + vec3(-h + i as f32 * step, WATER_Y, -h + j as f32 * step);
    let surf = |i: usize, j: usize| {
        let s = shore.at(spot(i, j));
        let lin = (s / SHORE_DEPTH).clamp(0.0, 1.0);
        let k = lin * lin * (3.0 - 2.0 * lin);
        let mix = |a: f32, b: f32| a + (b - a) * k;
        let tone = tone(i, j);
        let col = Color::new(
            mix(WATER_SHALLOW.r, WATER_DEEP.r) * tone,
            mix(WATER_SHALLOW.g, WATER_DEEP.g) * tone,
            mix(WATER_SHALLOW.b, WATER_DEEP.b) * tone,
            mix(WATER_SHALLOW.a, WATER_DEEP.a),
        );
        // 몫의 소수 = 물가까지의 부호 있는 거리(곧은 값, 둑 `-SHORE_BANK`부터 — 셰이더가 물가 선 · 깊이 · 젖은 둑을 화소마다 다시
        // 셈한다, 0324 → 0354. `render::terrain::WIND_FS`의 풀이와 짝이다).
        let share = WATER_SURFACE + 0.25 + 0.7 * (s + SHORE_BANK) / (SHORE_DEPTH + SHORE_BANK);
        (on(spot(i, j)), col, share, flow(i, j))
    };
    for j in 0..n {
        for i in 0..n {
            let quad = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)];
            // 네 점이 다 둑 밖이면 그릴 것이 없다.
            if quad
                .iter()
                .all(|&(a, b)| shore.at(spot(a, b)) <= -SHORE_BANK + 1e-4)
            {
                continue;
            }
            for (a, b) in quad {
                let (at, col, share, flow) = surf(a, b);
                water_vert(p, at, col, share, flow, light);
            }
            water_quad(p);
        }
    }
    // 떠 있는 이끼 잎(0185) — 물결을 따라 오르내린다. 물가 밖 · 물가에 걸친 것은 두지 않는다.
    let o = vec3(
        (hash(x, z, 85) - 0.5) * 0.5,
        WATER_Y + 0.01,
        (hash(x, z, 86) - 0.5) * 0.5,
    );
    if hash(x, z, 84) < 0.22 && shore.at(c + o) > 0.5 {
        let r = 0.14 + 0.08 * hash(x, z, 87);
        for d in [
            vec3(0.0, 0.0, -r),
            vec3(r, 0.0, 0.0),
            vec3(0.0, 0.0, r),
            vec3(-r, 0.0, 0.0),
        ] {
            water_vert(
                p,
                on(c + o + d),
                WATER_PAD,
                WATER_FLOATING,
                Vec2::ZERO,
                light,
            );
        }
        water_quad(p);
    }
}

/// 정점에 면 법선을 싣는다(0061 화면 공간 선 — 법선 패스가 읽는다, macroquad 기본 셰이더는 안 읽는 칸).
pub fn with_normal(mut v: Vertex, n: Vec3) -> Vertex {
    v.normal = n.normalize_or(Vec3::Y).extend(1.0);
    v
}

/// 바람에 흔들리는 몫(0142)을 정점에 싣는다 — 법선 칸의 넷째 값: 1 = 가만히, 1 + `s` = 바람에 `s`만큼(풀 끝 1·잎 무더기 0.3),
/// 1 − `f` = 불꽃처럼 빠르게 일렁임(`f` 0..0.9). 지형 재질(`render` 바람 셰이더)과 법선 패스가 같은 식으로 읽는다.
pub fn sway(v: &mut Vertex, s: f32) {
    v.normal.w = 1.0 + s;
}

fn to_u8(x: f32) -> u8 {
    (x.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// 칸 바닥의 법선(경사로는 기운다).
fn slope_normal(g: &Ground, x: usize, z: usize) -> Vec3 {
    match g.at(x, z) {
        crate::ground::Cell::Ramp { x_axis, from, to } => {
            let s = (to - from) / CELL;
            if x_axis {
                vec3(-s, 1.0, 0.0).normalize()
            } else {
                vec3(0.0, 1.0, -s).normalize()
            }
        }
        _ => Vec3::Y,
    }
}

/// 세운 면 하나(바깥 `out` 쪽을 본다): 아래 두 점이 어둡고 위가 밝게 — 깊이가 읽히게(꺼진 땅 벼랑과 같은 식).
fn wall_face(p: &mut Piece, c: [Vec3; 4], out: Vec3, col: Color, lights: &[Light]) {
    let base = p.verts.len() as u16;
    for (i, v) in c.iter().enumerate() {
        let l = lit(*v, out, lights) * if i < 2 { 0.55 } else { 1.0 };
        p.verts.push(with_normal(
            Vertex::new(
                v.x,
                v.y,
                v.z,
                0.0,
                0.0,
                Color::new(col.r * l.x, col.g * l.y, col.b * l.z, 1.0),
            ),
            out,
        ));
    }
    p.idx.extend_from_slice(&[
        base,
        base + 1,
        base + 2,
        base,
        base + 2,
        base + 3,
        base,
        base + 2,
        base + 1,
        base,
        base + 3,
        base + 2,
    ]);
}

/// 위·아래·왼·오른 이웃 칸(지도 밖은 뺀다 — `cell`이 바깥을 ' '로 돌려주지만 높이가 없어 건너뛴다).
/// 칸마다 둘레의 평균 땅 높이(걷는 칸끼리, 가까울수록 무겁게). 걷지 못하는 칸은 0 — 읽지 않는다.
fn relief(lv: &Level, gnd: &Ground) -> Vec<f32> {
    let r = (RELIEF_R / CELL).ceil() as i32;
    let floor: Vec<Option<f32>> = (0..lv.w * lv.h)
        .map(|i| (i % lv.w, i / lv.w))
        .map(|(x, z)| lv.walkable(x, z).then(|| gnd.center(x, z).y))
        .collect();
    let mut out = vec![0.0; floor.len()];
    for z in 0..lv.h as i32 {
        for x in 0..lv.w as i32 {
            let (mut sum, mut w) = (0.0, 0.0);
            for dz in -r..=r {
                for dx in -r..=r {
                    let (nx, nz) = (x + dx, z + dz);
                    let near = 1.0 - vec2(dx as f32, dz as f32).length() * CELL / RELIEF_R;
                    if near <= 0.0 || nx < 0 || nz < 0 || nx >= lv.w as i32 || nz >= lv.h as i32 {
                        continue;
                    }
                    if let Some(h) = floor[nz as usize * lv.w + nx as usize] {
                        sum += h * near;
                        w += near;
                    }
                }
            }
            if w > 0.0 {
                out[z as usize * lv.w + x as usize] = sum / w;
            }
        }
    }
    out
}

/// 월드 자리 `c`의 평균 땅 — 칸 가운데 넷 사이를 잇는다(칸마다 계단이 지지 않게). 걷지 못하는 칸은 빼고.
fn mean_at(lv: &Level, mean: &[f32], c: Vec2, origin: Vec2) -> f32 {
    let g = (c - origin) / CELL - Vec2::splat(0.5);
    let (x0, z0) = (g.x.floor(), g.y.floor());
    let (mut sum, mut w) = (0.0, 0.0);
    for (dx, dz) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
        let (x, z) = (x0 + dx, z0 + dz);
        if x < 0.0 || z < 0.0 || x >= lv.w as f32 || z >= lv.h as f32 {
            continue;
        }
        let (x, z) = (x as usize, z as usize);
        if !lv.walkable(x, z) {
            continue;
        }
        let k = (1.0 - (g.x - x as f32).abs()) * (1.0 - (g.y - z as f32).abs()) + 1e-4;
        sum += mean[z * lv.w + x] * k;
        w += k;
    }
    if w > 0.0 {
        sum / w
    } else {
        0.0
    }
}

/// 둘레보다 `d` m 높은(낮은) 바닥의 밝기 배.
fn relief_tone(d: f32) -> f32 {
    let k = (d / RELIEF_M).clamp(-1.0, 1.0);
    1.0 + k * if k < 0.0 { RELIEF_LOW } else { RELIEF_HIGH }
}

/// 벼랑의 변 하나: 낮은 쪽을 보는 줄의 두 끝과 높이 차.
#[derive(Clone, Copy)]
struct Cliff {
    a: Vec2,
    b: Vec2,
    out: Vec2,
    drop: f32,
}

/// 칸마다 그 바닥에 그늘을 드리우는 벼랑들.
fn cliffs(lv: &Level, gnd: &Ground) -> Vec<Vec<Cliff>> {
    let mut out = vec![Vec::new(); lv.w * lv.h];
    let reach = (CLIFF_REACH_MAX / CELL).ceil() as i32;
    for z in 0..lv.h {
        for x in 0..lv.w {
            if !lv.walkable(x, z) {
                continue;
            }
            let c = lv.at(x, z);
            for (nx, nz) in neighbors(x, z) {
                if !lv.walkable(nx, nz) {
                    continue;
                }
                let d = vec2(nx as f32 - x as f32, nz as f32 - z as f32);
                let e = vec2(c.x, c.z) + d * CELL * 0.5;
                let mid = vec3(e.x, 0.0, e.y);
                let y = |x, z| gnd.height_in(x, z, mid).unwrap_or(0.0);
                let drop = y(x, z) - y(nx, nz);
                if drop <= GROUND_STEP {
                    continue;
                }
                let side = vec2(-d.y, d.x) * CELL * 0.5;
                let cliff = Cliff {
                    a: e - side,
                    b: e + side,
                    out: d,
                    drop,
                };
                for j in (z as i32 - reach).max(0)..=(z as i32 + reach).min(lv.h as i32 - 1) {
                    for i in (x as i32 - reach).max(0)..=(x as i32 + reach).min(lv.w as i32 - 1) {
                        let (i, j) = (i as usize, j as usize);
                        // 그 벼랑보다 낮은 바닥에만.
                        if lv.walkable(i, j) && gnd.center(i, j).y < y(x, z) - GROUND_STEP {
                            out[j * lv.w + i].push(cliff);
                        }
                    }
                }
            }
        }
    }
    out
}

/// 바닥 한 점이 벼랑 밑 그늘에서 남기는 밝기(가장 짙은 벼랑 하나).
fn cliff_shade(list: &[Cliff], p: Vec2) -> f32 {
    let mut dark = 0.0f32;
    for c in list {
        if (p - c.a).dot(c.out) < 0.0 {
            continue;
        }
        let ab = c.b - c.a;
        let k = ((p - c.a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
        let reach = (1.0 + CLIFF_REACH * c.drop).min(CLIFF_REACH_MAX);
        let near = 1.0 - (c.a + ab * k).distance(p) / reach;
        dark = dark.max(near * (c.drop / 1.5).min(1.0));
    }
    1.0 - CLIFF_AO * dark.max(0.0)
}

fn neighbors(x: usize, z: usize) -> impl Iterator<Item = (usize, usize)> {
    [(0i32, -1i32), (0, 1), (-1, 0), (1, 0)]
        .into_iter()
        .filter_map(move |(dx, dz)| {
            let (nx, nz) = (x as i32 + dx, z as i32 + dz);
            (nx >= 0 && nz >= 0).then_some((nx as usize, nz as usize))
        })
}

fn prop_color(k: PropKind) -> Color {
    match k {
        PropKind::Pillar | PropKind::WallPiece | PropKind::Rubble => {
            Color::new(0.38, 0.36, 0.34, 1.0)
        }
        PropKind::Root => Color::new(0.30, 0.20, 0.25, 1.0),
        PropKind::Brazier | PropKind::Hearth => Color::new(0.9, 0.6, 0.25, 1.0),
        PropKind::Bell => Color::new(0.45, 0.42, 0.30, 1.0),
        PropKind::Arch => Color::new(0.38, 0.36, 0.34, 1.0),
        PropKind::Mound => Color::new(0.42, 0.33, 0.27, 1.0),
        PropKind::Door | PropKind::DoorBell => Color::new(0.32, 0.25, 0.24, 1.0),
    }
}

/// 빛 지도 흐리기(0242): 가로·세로 [1 2 1]을 걷는 칸(투명도 255)끼리만. 걷지 못하는 칸은 그대로 0.
fn soften_lightmap(lm: &[u8], w: usize, h: usize) -> Vec<u8> {
    let pass = |src: &[u8], dx: usize, dy: usize| -> Vec<u8> {
        let mut out = src.to_vec();
        for j in 0..h {
            for i in 0..w {
                let k = (j * w + i) * 4;
                if src[k + 3] == 0 {
                    continue;
                }
                let mut sum = [0u32; 3];
                let mut wt = 0u32;
                let taps = [
                    (i.checked_sub(dx), j.checked_sub(dy), 1u32),
                    (Some(i), Some(j), 2),
                    (Some(i + dx), Some(j + dy), 1),
                ];
                for (x, y, f) in taps {
                    let (Some(x), Some(y)) = (x, y) else { continue };
                    if x >= w || y >= h {
                        continue;
                    }
                    let q = (y * w + x) * 4;
                    if src[q + 3] == 0 {
                        continue;
                    }
                    for c in 0..3 {
                        sum[c] += src[q + c] as u32 * f;
                    }
                    wt += f;
                }
                for c in 0..3 {
                    out[k + c] = ((sum[c] + wt / 2) / wt) as u8;
                }
            }
        }
        out
    };
    let a = pass(lm, 1, 0);
    let mut out = pass(&a, 0, 1);
    // 선형 거르기는 이웃 칸을 섞는다: 걷지 못하는 칸이 검정·투명(바닥 셰이더는 빛 지도의 투명도도 곱한다)이면 바닥 끝이
    // 어둡고 반투명해진다 — 걷는 칸에 닿은 걷지 못하는 칸은 이웃 걷는 칸의 빛으로 채우고 불투명하게.
    let src = out.clone();
    for j in 0..h {
        for i in 0..w {
            let k = (j * w + i) * 4;
            if src[k + 3] != 0 {
                continue;
            }
            let (mut sum, mut n) = ([0u32; 3], 0u32);
            for (dx, dy) in [
                (-1i32, 0i32),
                (1, 0),
                (0, -1),
                (0, 1),
                (-1, -1),
                (1, -1),
                (-1, 1),
                (1, 1),
            ] {
                let (x, y) = (i as i32 + dx, j as i32 + dy);
                if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
                    continue;
                }
                let q = (y as usize * w + x as usize) * 4;
                if src[q + 3] == 0 {
                    continue;
                }
                for c in 0..3 {
                    sum[c] += src[q + c] as u32;
                }
                n += 1;
            }
            for c in 0..3 {
                if let Some(v) = sum[c].checked_div(n) {
                    out[k + c] = v as u8;
                    out[k + 3] = 255;
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn zz_dump() {
        let lv = crate::stage::StageRun::start(&crate::stage::forest::DEF)
            .0
            .level;
        let gnd = lv.ground();
        let r = relief(&lv, &gnd);
        let cl = cliffs(&lv, &gnd);
        let origin = vec2(-(lv.w as f32), -(lv.h as f32));
        for z in [9.0, 7.0, 5.0, 3.5, 2.5, 1.0, 0.0, -1.0, -3.0, -6.0, -9.0f32] {
            for x in [-3.0, 1.0, 5.0f32] {
                let (cx, cz) = lv.cell_of(vec3(x, 0.0, z)).unwrap();
                let y = gnd.height_in(cx, cz, vec3(x, 0.0, z)).unwrap_or(-99.0);
                let m = mean_at(&lv, &r, vec2(x, z), origin);
                print!(
                    "({x},{z}) y{y:.1} m{m:.2} r{:.2} c{:.2} | ",
                    relief_tone(y - m),
                    cliff_shade(&cl[cz * lv.w + cx], vec2(x, z))
                );
            }
            println!();
        }
    }

    #[test]
    fn low_ground_reads_darker_than_the_ground_above_it() {
        assert!(relief_tone(-2.0) < 0.7 && relief_tone(2.0) > 1.1);
        assert_eq!(relief_tone(0.0), 1.0, "flat regions keep their tone");
        let cliff = Cliff {
            a: vec2(-1.0, 0.0),
            b: vec2(1.0, 0.0),
            out: vec2(0.0, -1.0),
            drop: 2.0,
        };
        let at = |z: f32| cliff_shade(&[cliff], vec2(0.0, z));
        assert!(at(-0.2) < at(-3.0) && at(-3.0) < at(-5.0) && at(-5.0) < 1.0);
        assert_eq!(at(-8.0), 1.0, "it ends");
        assert_eq!(at(0.5), 1.0, "never on the high side");
    }

    #[test]
    fn softening_the_light_map_blurs_edges_but_never_pulls_in_unwalkable_black() {
        // 3×1: 밝은 칸 · 어두운 칸 · 걷지 못하는 칸(검정, 투명도 0).
        let lm = [200, 200, 200, 255, 40, 40, 40, 255, 0, 0, 0, 0];
        let out = soften_lightmap(&lm, 3, 1);
        assert!(
            out[0] < 200 && out[0] > 120,
            "밝은 쪽 경계가 조금 어두워진다: {}",
            out[0]
        );
        assert!(
            out[4] > 40 && out[4] < 120,
            "어두운 쪽 경계가 조금 밝아진다: {}",
            out[4]
        );
        // 걷지 못하는 칸의 검정은 어두운 칸에 섞이지 않는다(두 칸만의 평균 = (200 + 2·40)/3 ≈ 93),
        // 그 칸은 이웃 걷는 칸의 빛으로 채워 불투명하게 — 선형 거르기에서 바닥 끝이 검게·반투명해지지 않게.
        assert_eq!(&out[8..12], &[out[4], out[5], out[6], 255]);
        assert_eq!(out[4], 93);
    }
    use super::*;

    /// 0268: 칸의 석판들은 칸 안에서 겹치지 않고 줄눈만 남기고 덮으며(넓이), 너무 가는 판이 없고, 이웃 칸과 칼 자리가 대개 다르다
    /// (곧은 줄눈이 칸을 넘어 이어지지 않게) — 1m 넷의 격자가 아니다.
    #[test]
    fn slabs_tile_each_cell_with_offset_cuts() {
        let (mut same, mut total) = (0, 0);
        for x in 0..30 {
            for z in 0..30 {
                let sl = slab_cuts(x, z);
                assert!((2..=8).contains(&sl.len()), "{x},{z}: {}", sl.len());
                let mut area = 0.0;
                for (i, (c, h, _)) in sl.iter().enumerate() {
                    assert!(h.x >= 0.15 && h.y >= 0.15, "thin slab {h:?}");
                    assert!(
                        c.x.abs() + h.x <= 1.0 && c.z.abs() + h.y <= 1.0,
                        "inside the cell"
                    );
                    area += (h.x + 0.05) * (h.y + 0.05) * 4.0;
                    for (d, g, _) in &sl[i + 1..] {
                        let apart =
                            (c.x - d.x).abs() >= h.x + g.x || (c.z - d.z).abs() >= h.y + g.y;
                        assert!(apart, "overlap at {x},{z}");
                    }
                }
                assert!((area - 4.0).abs() < 1e-3, "covers the cell: {area}");
                // 이웃(오른쪽) 칸과 판 모양이 같은가 — 같은 칼 자리가 이어지면 격자가 된다.
                let key = |v: &Vec<(Vec3, Vec2, u32)>| {
                    let mut k: Vec<(i32, i32)> = v
                        .iter()
                        .map(|(c, _, _)| ((c.x * 20.0) as i32, (c.z * 20.0) as i32))
                        .collect();
                    k.sort();
                    k
                };
                total += 1;
                same += (key(&sl) == key(&slab_cuts(x + 1, z))) as u32;
            }
        }
        assert!(
            same * 10 < total,
            "neighbours mostly cut differently: {same}/{total}"
        );
    }

    /// 0140 조용한 바닥: 석판 색의 큰 얼룩은 0..1 안이고 이웃 칸끼리는 조금씩만 바뀐다(칸마다 튀면 다시 격자 잡음이 된다),
    /// 줄눈은 석판의 반보다 밝다(예전 0.3배 — 화면에서 가장 센 대비가 바닥이었다).
    #[test]
    fn the_calm_floor_varies_in_big_patches_and_keeps_its_joints_soft() {
        let mut spread = 0.0f32;
        for z in 0..60 {
            for x in 0..60 {
                let a = patch(x, z);
                assert!((0.0..=1.0).contains(&a));
                assert!((a - patch(x + 1, z)).abs() < 0.3 && (a - patch(x, z + 1)).abs() < 0.3);
                spread = spread.max((a - patch(30, 30)).abs());
            }
        }
        assert!(spread > 0.3, "얼룩이 거의 없다: {spread}");
        for f in [
            SANCTUARY_FLOOR,
            VILLAGE_FLOOR,
            GARDEN_FLOOR,
            WORKS_FLOOR,
            RESONANCE_FLOOR,
            INNER_FLOOR,
            SEAT_FLOOR,
            THIRST_FLOOR,
            BELOW_FLOOR,
        ] {
            assert!(f.mortar_calm.g / f.slab.g > 0.5 && f.mortar.g / f.slab.g < 0.35);
        }
    }

    /// 뿌리 벽(0400 QA): 같은 지도를 돌벽으로 구웠을 때와 견줘 정점 · 색인이 크게 늘지 않는다 — 처음에는 색인이 네 배였다.
    #[test]
    fn root_walls_cost_about_what_stone_walls_do() {
        crate::render::set_look(crate::render::Look {
            stone: true,
            contact: true,
            calm: true,
            key: true,
            ..crate::render::look()
        });
        let run = crate::stage::StageRun::start(crate::stage::STAGES[5]).0;
        let count = |walling: Walling| {
            let floor = FloorLook {
                walling,
                ..INNER_FLOOR
            };
            let mut lib = Library::bare();
            let tread = Tread::new(&run.level, run.def.over, floor.wear, None);
            let sc = Scenery::bake(&run.level, &mut lib, true, Woods::NONE, &floor, &tread);
            let n = |f: &dyn Fn(&Piece) -> usize| sc.pieces.iter().map(f).sum::<usize>();
            (n(&|p| p.verts.len()), n(&|p| p.idx.len()))
        };
        let (stone, roots) = (count(Walling::Stone), count(Walling::Roots));
        assert!(
            roots.0 as f32 <= stone.0 as f32 * 1.1,
            "{stone:?} {roots:?}"
        );
        assert!(
            roots.1 as f32 <= stone.1 as f32 * 1.5,
            "{stone:?} {roots:?}"
        );
    }

    /// 0142 바람: 풀 다발은 끝만 흔들린다(밑동은 땅에 박혀 있다) — 바람 몫은 법선 칸의 넷째 값, 1 = 가만히.
    #[test]
    fn grass_sways_at_the_tip_and_stays_rooted_at_the_foot() {
        let mut p = Piece {
            verts: Vec::new(),
            idx: Vec::new(),
            tex: None,
            aabb: None,
            fade: 1.0,
            lightmap: false,
        };
        let at = vec3(4.0, 1.0, -3.0);
        tuft(&mut p, at, 4, 3, &[], &GRASS);
        let (mut tips, mut feet) = (0, 0);
        for v in &p.verts {
            if v.normal.w > 1.5 {
                tips += 1;
                assert!(
                    v.position.y > at.y + 0.25,
                    "a swaying vertex near the ground"
                );
            } else {
                feet += 1;
                assert_eq!(v.normal.w, 1.0);
                assert!(v.position.y < at.y + 0.01, "a still vertex up in the air");
            }
        }
        assert!(tips >= 7 && feet >= 14, "{tips} tips, {feet} feet");
        // 도우미: 몫은 1에 더한다(음수 = 불꽃의 일렁임).
        let mut v = Vertex::new(0.0, 0.0, 0.0, 0.0, 0.0, WHITE);
        sway(&mut v, -0.5);
        assert_eq!(v.normal.w, 0.5);
    }

    /// 0322: 좁은 물은 가까운 넓은 물 쪽으로 제 길을 따라 흐르고, 넓은 물 · 넓은 물이 곁에 없는 웅덩이는 고여 있다.
    #[test]
    fn narrow_water_flows_toward_the_wide_water_and_wide_water_stands_still() {
        // 3×3 못(10..=12)의 동쪽으로 한 칸 너비의 물길(13..=17, z = 11)이 뻗고 그 끝에서 남쪽으로 꺾인다(17, 12..=13).
        let map = |x: i64, z: i64| {
            ((10..=12).contains(&x) && (10..=12).contains(&z))
                || ((13..=17).contains(&x) && z == 11)
                || (x == 17 && (12..=13).contains(&z))
        };
        // 못은 고여 있다.
        for (x, z) in [(10, 10), (11, 11), (12, 12)] {
            assert_eq!(water_flow(&map, x, z), Vec2::ZERO);
        }
        // 물길은 못 쪽(서쪽)으로, 꺾인 팔은 물길을 따라 북쪽으로 — 늘 물인 이웃 쪽이다.
        for x in 13..=17 {
            assert_eq!(water_flow(&map, x, 11), vec2(-FLOW_SPEED, 0.0), "x = {x}");
        }
        assert_eq!(water_flow(&map, 17, 13), vec2(0.0, -FLOW_SPEED));
        assert_eq!(water_flow(&map, 17, 12), vec2(0.0, -FLOW_SPEED));
        // 못과 끊긴 물길(사이에 마른 칸 하나)도 못 쪽으로 흐른다 — 못에 가장 가까운 끝 칸만 고여 있다(더 갈 물이 없다).
        let cut = |x: i64, z: i64| {
            ((10..=12).contains(&x) && (10..=12).contains(&z))
                || ((14..=17).contains(&x) && z == 11)
        };
        assert_eq!(water_flow(&cut, 16, 11), vec2(-FLOW_SPEED, 0.0));
        assert_eq!(water_flow(&cut, 14, 11), Vec2::ZERO);
        // 넓은 물이 없는 웅덩이(ㄱ자 세 칸)는 고여 있다 · 물이 아닌 칸은 흐름이 없다.
        let puddle = |x: i64, z: i64| [(3, 3), (3, 4), (4, 4)].contains(&(x, z));
        for (x, z) in [(3, 3), (3, 4), (4, 4), (5, 5)] {
            assert_eq!(water_flow(&puddle, x, z), Vec2::ZERO);
        }
        // 정점에는 둘레 칸의 흐름이 섞여 실린다: 물길 칸의 수면 정점은 서쪽으로 흐르고, 못 한가운데 칸은 0이다.
        let id = |v: Vec3| v;
        let lit = |_: Vec3| Vec3::ONE;
        let at = |x: usize, z: usize| vec3(x as f32 * CELL, 0.0, z as f32 * CELL);
        let is_surf = |v: &Vertex| (WATER_SURFACE..WATER_FLOATING).contains(&(v.normal.w - 1.0));
        let dry = |_: i64, _: i64| false;
        let mut lane = empty(None);
        water_cell(
            &mut lane,
            (15, 11),
            at(15, 11),
            &map,
            &Shore::new((15, 11), at(15, 11), CELL, &map, &dry),
            &id,
            &lit,
        );
        for v in lane.verts.iter().filter(|v| is_surf(v)) {
            assert!(
                (v.uv.x + FLOW_SPEED).abs() < 1e-4 && v.uv.y == 0.0,
                "{:?}",
                v.uv
            );
        }
        let mut still = empty(None);
        water_cell(
            &mut still,
            (11, 11),
            at(11, 11),
            &map,
            &Shore::new((11, 11), at(11, 11), CELL, &map, &dry),
            &id,
            &lit,
        );
        assert!(still.verts.iter().all(|v| v.uv == Vec2::ZERO));
        // 이웃 칸과 맞닿은 점은 같은 흐름을 싣는다(이음매가 없다): 물길이 못에 닿는 칸(13)과 못의 동쪽 칸(12).
        let (mut a, mut b) = (empty(None), empty(None));
        water_cell(
            &mut a,
            (13, 11),
            at(13, 11),
            &map,
            &Shore::new((13, 11), at(13, 11), CELL, &map, &dry),
            &id,
            &lit,
        );
        water_cell(
            &mut b,
            (12, 11),
            at(12, 11),
            &map,
            &Shore::new((12, 11), at(12, 11), CELL, &map, &dry),
            &id,
            &lit,
        );
        let mut shared = 0;
        for va in a.verts.iter().filter(|v| is_surf(v)) {
            for vb in b.verts.iter().filter(|v| is_surf(v)) {
                if (va.position - vb.position).length() < 1e-4 {
                    assert!((va.uv - vb.uv).length() < 1e-4, "{:?} {:?}", va.uv, vb.uv);
                    shared += 1;
                }
            }
        }
        assert!(shared >= WATER_CUTS + 1);
    }

    /// 0301 → 0354: 물 칸 하나 — 수면 조각 · 모든 정점이 물 몫을 싣고, 물가는 얕고 옅게 · 가운데는 깊고 짙게. 물가는 칸의 변에
    /// 있지 않다: 변의 정점은 둑 밖이고, 둑 밖의 조각은 만들지 않는다.
    #[test]
    fn a_water_cell_is_cut_fine_and_deepens_inward_from_a_shore_inside_the_cell() {
        let id = |v: Vec3| v;
        let uv = |_: Vec3| Vec3::ONE;
        let dry = |_: i64, _: i64| false;
        // 3×3 못의 가운데 칸과 서쪽 가장자리 칸(칸 좌표 10..=12).
        let pond = |x: i64, z: i64| (10..=12).contains(&x) && (10..=12).contains(&z);
        let at = |x: usize, z: usize| vec3(x as f32 * CELL, 0.0, z as f32 * CELL);
        let mut mid = empty(None);
        water_cell(
            &mut mid,
            (11, 11),
            at(11, 11),
            &pond,
            &Shore::new((11, 11), at(11, 11), CELL, &pond, &dry),
            &id,
            &uv,
        );
        let mut west = empty(None);
        water_cell(
            &mut west,
            (10, 11),
            at(10, 11),
            &pond,
            &Shore::new((10, 11), at(10, 11), CELL, &pond, &dry),
            &id,
            &uv,
        );
        let is_surf = |v: &Vertex| (WATER_SURFACE..WATER_FLOATING).contains(&(v.normal.w - 1.0));
        let count = |p: &Piece| p.verts.iter().filter(|v| is_surf(v)).count();
        // 가운데 칸은 조각이 다 있다. 가장자리 칸은 둑 밖의 것만 빠진다.
        assert_eq!(count(&mid), 4 * WATER_CUTS * WATER_CUTS);
        assert!(count(&west) <= count(&mid) && count(&west) >= 4 * WATER_CUTS * (WATER_CUTS - 2));
        // 못의 모서리 칸은 굽이가 깎여 둑 밖의 조각이 빠진다.
        let mut corner = empty(None);
        water_cell(
            &mut corner,
            (10, 10),
            at(10, 10),
            &pond,
            &Shore::new((10, 10), at(10, 10), CELL, &pond, &dry),
            &id,
            &uv,
        );
        assert!(count(&corner) < count(&mid) && count(&corner) > 0);
        for p in [&mid, &west] {
            assert_eq!(p.idx.len() * 4, p.verts.len() * 6);
            for v in &p.verts {
                assert!(
                    v.normal.w - 1.0 >= WATER_SURFACE,
                    "a water vertex without its share"
                );
                assert_eq!(v.normal.truncate(), Vec3::Y);
            }
        }
        // 물가(몫이 0을 지나는 자리)는 칸의 변이 아니라 칸의 안이다: 가장 서쪽에 남은 정점은 둑 밖(몫이 물가의 값 아래).
        let dry_share = WATER_SURFACE + 0.25 + 0.7 * SHORE_BANK / (SHORE_DEPTH + SHORE_BANK);
        let shore = west
            .verts
            .iter()
            .filter(|v| is_surf(v))
            .min_by(|a, b| a.position.x.total_cmp(&b.position.x))
            .unwrap();
        assert!(
            shore.normal.w - 1.0 < dry_share,
            "the cell edge is past the shore"
        );
        // 물가의 정점은 얕고(옅다 · 몫이 작다), 못 한가운데는 깊다.
        let deep = mid
            .verts
            .iter()
            .filter(|v| is_surf(v))
            .find(|v| v.position == at(11, 11) + Vec3::Y * WATER_Y)
            .unwrap();
        assert!(shore.color[3] < deep.color[3] && shore.normal.w < deep.normal.w);
        assert!(shore.color[1] > deep.color[1], "the shallows are lighter");
        assert!(deep.normal.w - 1.0 > dry_share + 0.3, "the middle is deep");
        // 이웃 칸과 맞닿은 변의 정점은 색이 같다(이음매 없음).
        let seam = at(10, 11) + vec3(CELL * 0.5, WATER_Y, 0.0);
        let a = west
            .verts
            .iter()
            .find(|v| is_surf(v) && v.position == seam)
            .unwrap();
        let b = mid
            .verts
            .iter()
            .find(|v| is_surf(v) && v.position == seam)
            .unwrap();
        assert_eq!((a.color, a.normal.w), (b.color, b.normal.w));
    }

    /// 0301: 수면은 물결이 내려가도 밑바닥(줄눈판) 위, 올라가도 걷는 면 아래 — 잎(수면 위 1cm)까지.
    #[test]
    fn water_stays_between_the_bed_and_the_walk_plane() {
        assert!(WATER_Y - WATER_BOB > MORTAR_Y + 0.005);
        assert!(WATER_Y + 0.01 + WATER_BOB < 0.0);
    }

    /// 0301 · 0249: 물빛은 청록~파랑(170~230°) — 생물의 색상대(보라 · 빨강 · 호박) 밖.
    #[test]
    fn water_colors_stay_in_the_blue_green_band() {
        for c in [WATER_DEEP, WATER_SHALLOW, WATER_PAD] {
            let (mx, mn) = (c.r.max(c.g).max(c.b), c.r.min(c.g).min(c.b));
            let h = if mx == c.g {
                60.0 * ((c.b - c.r) / (mx - mn) + 2.0)
            } else {
                60.0 * ((c.r - c.g) / (mx - mn) + 4.0)
            };
            assert!(mx != c.r && (130.0..230.0).contains(&h), "{c:?} hue {h}");
        }
    }

    /// 0094: 소품의 가림 상자는 구운 정점을 다 감싼다(돌린 모델·상자보다 큰 모델도).
    #[test]
    fn prop_occlusion_box_wraps_every_baked_vertex() {
        assert_eq!(vert_bounds(&[]), None);
        let v: Vec<Vertex> = [
            vec3(1.0, 0.0, -2.0),
            vec3(-0.5, 3.0, 0.8),
            vec3(0.2, 1.0, 0.0),
        ]
        .iter()
        .map(|p| Vertex::new(p.x, p.y, p.z, 0.0, 0.0, WHITE))
        .collect();
        let b = vert_bounds(&v).unwrap();
        assert_eq!(b.min, vec3(-0.5, 0.0, -2.0));
        assert_eq!(b.max, vec3(1.0, 3.0, 0.8));
    }

    /// 맞닿은 덩어리의 가려진 옆면(0326): 옆 칸이 이 덩어리만큼 높거나 더 높은 덩어리일 때만 가려졌다 — 낮은 덩어리 · 바닥 · 지도 밖은 아니다.
    #[test]
    fn a_side_is_hidden_only_by_a_neighbour_block_at_least_as_tall() {
        let tops = [Some(3.0), Some(2.9), None, Some(4.5)];
        assert_eq!(hidden_sides(3.0, tops), [true, false, false, true]);
        assert_eq!(hidden_sides(3.0, [None; 4]), [false; 4]);
    }

    /// 켜(0327)는 벽의 발치에서 꼭대기까지 빈틈없이 덮고, 얇은 토막(꼭대기 · 발치의 띠)은 곁의 켜가 삼킨다.
    #[test]
    fn courses_cover_a_wall_from_foot_to_top_and_swallow_thin_slivers() {
        for (lo, hi) in [
            (0.0f32, 3.0f32),
            (-1.3, 2.47),
            (0.4, 3.45),
            (0.0, 0.62),
            (1.0, 1.2),
        ] {
            let c = courses(lo, hi);
            assert!(!c.is_empty());
            assert_eq!(c[0].0, lo);
            assert_eq!(c[c.len() - 1].1, hi);
            for w in c.windows(2) {
                assert_eq!(w[0].1, w[1].0, "courses touch");
                assert!(w[0].2 < w[1].2, "numbered upward");
            }
            if c.len() > 1 {
                for (a, b, _) in &c {
                    assert!(
                        b - a >= COURSE_SLIVER - 1e-4,
                        "no sliver in {lo}..{hi}: {a}..{b}"
                    );
                }
            }
        }
        assert!(courses(1.0, 1.0).is_empty());
    }

    /// 켜의 경계는 월드 높이에만 달려 있다 — 높이가 다른 벽 칸끼리도 가로 줄이 이어진다.
    #[test]
    fn courses_sit_at_the_same_heights_on_every_wall() {
        let (low, tall) = (courses(0.0, 2.4), courses(-2.0, 3.45));
        // 낮은 벽의 속 경계(발치 · 꼭대기 빼고)는 높은 벽에도 있다.
        for (_, top, _) in &low[..low.len() - 1] {
            assert!(
                tall.iter().any(|(_, t, _)| (t - top).abs() < 1e-5),
                "{top} is a joint of the tall wall too"
            );
        }
    }

    /// 돌(0327)은 켜를 빈틈없이 덮고 칸의 경계를 넘어 이어진다(잘린 끝은 줄눈이 아니다), 위아래 켜의 줄눈은 겹치지 않는다.
    #[test]
    fn stones_run_across_cell_borders_and_joints_never_line_up_between_courses() {
        for k in [-3i32, 0, 1, 6] {
            let (left, right) = (stones(4.0, 6.0, k, 5), stones(6.0, 8.0, k, 5));
            for row in [&left, &right] {
                for w in row.windows(2) {
                    assert_eq!(w[0].1, w[1].0, "stones touch");
                    assert!(w[0].4 && w[1].3, "a cut inside the cell is a joint");
                }
                assert!(
                    !row[0].3 && !row[row.len() - 1].4,
                    "cell borders are not joints"
                );
            }
            assert_eq!(left[0].0, 4.0);
            assert_eq!(right[right.len() - 1].1, 8.0);
            // 경계에 걸친 돌은 양쪽에서 같은 돌이다(번호 = 색의 씨앗).
            assert_eq!(left[left.len() - 1].2, right[0].2);
            // 위 켜의 줄눈과 한 뼘 넘게 떨어져 있다.
            for j in -4..12 {
                for i in -4..12 {
                    let d = (stone_joint(j, k, 5) - stone_joint(i, k + 1, 5)).abs();
                    assert!(d > 0.2, "joints {j}@{k} and {i}@{} are {d} apart", k + 1);
                }
            }
        }
    }

    /// 돌 쌓은 면(0327): 돌은 밑의 면보다 밖에 있고 벽의 높이 안에 든다, 돌 하나는 위 모서리가 아래보다 밝다.
    #[test]
    fn masonry_stands_proud_of_the_face_and_each_stone_is_brighter_at_its_top() {
        let (min, max) = (vec3(4.0, 0.0, 4.0), vec3(6.0, 3.0, 6.0));
        for dir in 0..4 {
            let mut p = empty(None);
            masonry(&mut p, min, max, dir, 0.0, WHITE, None, &[]);
            assert!(p.verts.len() >= 4 * 4, "several courses of stones");
            let n = [Vec3::Z, Vec3::NEG_Z, Vec3::X, Vec3::NEG_X][dir];
            let face = [max.z, min.z, max.x, min.x][dir];
            for q in p.verts.chunks(4) {
                for v in q {
                    let out = v.position.dot(n.abs()) - face;
                    assert!(
                        (out * n.dot(n.abs()) - STONE_PROUD).abs() < 1e-5,
                        "proud of the face"
                    );
                    assert!(v.position.y >= -1e-5 && v.position.y <= 3.0 + 1e-5);
                    assert_eq!(v.normal.truncate(), n);
                }
                assert!(
                    q[2].color[1] > q[0].color[1],
                    "top edge brighter than the foot"
                );
            }
        }
        // 가려진 아래쪽에는 쌓지 않는다.
        let mut p = empty(None);
        masonry(&mut p, min, max, 0, 2.0, WHITE, None, &[]);
        assert!(p.verts.iter().all(|v| v.position.y >= 2.0 - 1e-5));
    }

    /// 접촉 지우기(0328): 발치에서 땅 빛이 가장 짙고 위로 갈수록 줄어 한 뼘 위에서 없다 — 곡선이라 발치에서 빨리 빠진다.
    #[test]
    fn contact_is_strongest_at_the_foot_and_gone_a_handspan_up() {
        assert!((contact_share(0.0) - 0.8).abs() < 1e-4);
        assert_eq!(contact_share(CONTACT_H), 0.0);
        assert_eq!(contact_share(CONTACT_H + 1.0), 0.0);
        assert_eq!(contact_share(-0.2), contact_share(0.0));
        let steps: Vec<f32> = (0..=20)
            .map(|i| contact_share(CONTACT_H * i as f32 / 20.0))
            .collect();
        assert!(steps.windows(2).all(|w| w[1] <= w[0] + 1e-6), "{steps:?}");
        // 곧은 선보다 아래에 있다(가운데 높이에서 반보다 덜 남는다).
        assert!(contact_share(CONTACT_H * 0.5) < 0.4);
    }

    /// 접촉 지우기(0328): 땅에 선 면의 발치만 땅 빛으로 물들고, 띠 위의 돌은 그대로다. 띠에 걸린 돌은 가로 줄로 나뉜다.
    #[test]
    fn masonry_takes_the_ground_colour_at_its_foot_and_keeps_its_own_above() {
        let (min, max) = (vec3(4.0, 0.0, 4.0), vec3(6.0, 3.0, 6.0));
        let ground = Color::new(1.0, 0.2, 0.2, 1.0);
        let (mut plain, mut worn) = (empty(None), empty(None));
        masonry(&mut plain, min, max, 0, 0.0, WHITE, None, &[]);
        masonry(&mut worn, min, max, 0, 0.0, WHITE, Some((0.0, ground)), &[]);
        assert!(worn.verts.len() > plain.verts.len(), "the band adds rows");
        // 초록 칸: 땅 빛은 초록이 적다 — 발치에서 줄고, 띠 위에서는 그대로.
        let green = |p: &Piece, y: f32| -> Vec<u8> {
            p.verts
                .iter()
                .filter(|v| (v.position.y - y).abs() < 1e-4)
                .map(|v| v.color[1])
                .collect()
        };
        let (a, b) = (green(&plain, 0.0), green(&worn, 0.0));
        assert!(!a.is_empty() && a.len() == b.len());
        assert!(a.iter().zip(&b).all(|(p, w)| w < p), "the foot is tinted");
        // 빨강 칸은 땅 빛과 같아(1.0) 그대로다 — 빛은 벽의 것 그대로 받는다.
        let red = |p: &Piece| {
            p.verts
                .iter()
                .find(|v| v.position.y.abs() < 1e-4)
                .unwrap()
                .color[0]
        };
        assert_eq!(red(&plain), red(&worn));
        for v in worn
            .verts
            .iter()
            .filter(|v| v.position.y > CONTACT_H + 1e-3)
        {
            let same = plain
                .verts
                .iter()
                .any(|p| p.position == v.position && p.color == v.color);
            assert!(same, "above the band nothing changes: {:?}", v.position);
        }
        // 줄마다 물이 빠진다: 띠 안의 높이가 높을수록 초록이 돌아온다(같은 켜 안에서는 위가 더 밝기도 하다).
        let mid = CONTACT_H * 0.5;
        assert!(!green(&worn, mid).is_empty(), "a row inside the band");
    }

    /// 0328: 돌 하나의 네 정점은 같은 씨앗을 싣고(텍스처 좌표 칸), 돌마다 다르다 — 금이 이웃 돌로 이어지지 않는다.
    #[test]
    fn every_stone_carries_its_own_seed_for_the_cracks() {
        let (min, max) = (vec3(4.0, 0.0, 4.0), vec3(6.0, 3.0, 6.0));
        let mut p = empty(None);
        masonry(&mut p, min, max, 2, 0.0, WHITE, None, &[]);
        let mut seeds = Vec::new();
        for q in p.verts.chunks(4) {
            assert!(q.iter().all(|v| v.uv == q[0].uv));
            seeds.push((q[0].uv.x, q[0].uv.y));
        }
        seeds.sort_by(|a, b| a.partial_cmp(b).unwrap());
        seeds.dedup();
        assert!(seeds.len() >= p.verts.len() / 4 - 1, "seeds differ");
        let mut caps = empty(None);
        capstones(
            &mut caps,
            vec3(5.0, 0.0, 5.0),
            3.0,
            [true; 4],
            WHITE,
            (3, 9),
            &[],
        );
        assert!(caps.verts.iter().all(|v| v.uv != Vec2::ZERO));
    }

    /// 0328: 결의 종류는 가만히 있는 정점에만 싣는다 — 풀 · 잎 · 물의 몫은 그대로다.
    #[test]
    fn grain_marks_only_the_still_vertices() {
        let mut p = empty(None);
        quad(
            &mut p,
            [Vec3::ZERO, Vec3::X, Vec3::X + Vec3::Z, Vec3::Z],
            Vec3::Y,
            WHITE,
            &[],
        );
        sway(&mut p.verts[1], 1.0);
        sway(&mut p.verts[2], WATER_SURFACE + 0.5);
        grain(&mut p, 0, GRAIN_STONE);
        assert_eq!(p.verts[0].normal.w, 1.0 + GRAIN_STONE);
        assert_eq!(p.verts[1].normal.w, 2.0);
        assert_eq!(p.verts[2].normal.w, 1.0 + WATER_SURFACE + 0.5);
        assert_eq!(p.verts[3].normal.w, 1.0 + GRAIN_STONE);
        // 법선은 그대로다(선 패스가 읽는다).
        assert!(p.verts.iter().all(|v| v.normal.truncate() == Vec3::Y));
        grain_last(&mut p, GRAIN_SOIL);
        assert_eq!(p.verts[0].normal.w, 1.0 + GRAIN_STONE, "already marked");
    }

    /// 갓돌(0327)은 칸을 한두 장으로 덮는다 — 바닥 석판보다 큰 돌이다. 열린 변은 옆면의 돌 위로 내밀고 닫힌 변은 들인다.
    #[test]
    fn capstones_are_bigger_than_floor_slabs_and_overhang_only_the_open_sides() {
        let (mut one, mut two) = (0, 0);
        for z in 0..12 {
            for x in 0..12 {
                let caps = cap_cuts(x, z);
                let area: f32 = caps
                    .iter()
                    .map(|(lo, hi, _)| (hi.x - lo.x) * (hi.y - lo.y))
                    .sum();
                assert!((area - 4.0).abs() < 1e-4, "caps tile the cell");
                assert!(
                    caps.len() < slab_cuts(x, z).len(),
                    "bigger than the floor slabs"
                );
                for (lo, hi, _) in &caps {
                    assert!((*hi - *lo).min_element() > 0.6, "no thin strip");
                }
                match caps.len() {
                    1 => one += 1,
                    _ => two += 1,
                }
            }
        }
        assert!(one > 10 && two > one);
        let mut p = empty(None);
        // +z만 열렸다.
        capstones(
            &mut p,
            vec3(5.0, 0.0, 5.0),
            3.0,
            [true, false, false, false],
            WHITE,
            (2, 2),
            &[],
        );
        let (lo, hi) = p.verts.iter().fold((Vec3::MAX, Vec3::MIN), |(l, h), v| {
            (l.min(v.position), h.max(v.position))
        });
        assert!(
            (hi.z - (6.0 + STONE_PROUD)).abs() < 1e-5,
            "over the open side"
        );
        assert!(
            lo.z > 4.0 && lo.x > 4.0 && hi.x < 6.0,
            "inside the closed sides"
        );
        assert!(p
            .verts
            .iter()
            .all(|v| (v.position.y - (3.0 + CAP_LIFT)).abs() < 1e-5));
    }

    /// 가려진 옆면은 보이는 면의 이음매 금에 닿지 않는다(0326): 윗변은 꼭대기 아래로, 양 옆변은 모서리 안으로 `SEAM_DROP`만큼 —
    /// 변이 겹치면 16비트 깊이에서 다퉈 이음매가 점선이 됐다. 보이는 옆면과 꼭대기는 덩어리의 모서리까지 그대로 간다.
    #[test]
    fn a_hidden_side_keeps_clear_of_the_seams_and_an_open_side_reaches_the_corners() {
        let (min, max) = (vec3(0.0, 0.0, 0.0), vec3(2.0, 3.0, 2.0));
        let mut p = empty(None);
        // +z · −z · +x · −x 가운데 +x만 가려졌다.
        column(
            &mut p,
            min,
            max,
            WHITE,
            WHITE,
            &[],
            [false, false, true, false],
        );
        let face = |n: Vec3| -> Vec<Vec3> {
            p.verts
                .iter()
                .filter(|v| v.normal.truncate() == n)
                .map(|v| v.position)
                .collect()
        };
        let hid = face(Vec3::X);
        assert_eq!(hid.len(), 4);
        for v in &hid {
            assert_eq!(v.x, 2.0, "the face stays on its plane");
            assert!(v.y <= 3.0 - SEAM_DROP + 1e-5, "below the top seam: {v}");
            assert!(
                v.z >= SEAM_DROP - 1e-5 && v.z <= 2.0 - SEAM_DROP + 1e-5,
                "inside the upright seams: {v}"
            );
        }
        // 가려져도 면은 남는다(앞 덩어리가 옅어지면 보인다) — 넓이가 거의 그대로.
        let (lo, hi) = hid
            .iter()
            .fold((Vec3::MAX, Vec3::MIN), |(l, h), v| (l.min(*v), h.max(*v)));
        assert!((hi.z - lo.z) > 2.0 - 2.5 * SEAM_DROP && (hi.y - lo.y) > 3.0 - 1.5 * SEAM_DROP);
        for n in [Vec3::Z, Vec3::NEG_Z, Vec3::NEG_X] {
            let open = face(n);
            assert!(open.iter().any(|v| v.y == 3.0) && open.iter().any(|v| v.y == 0.0));
            let (lo, hi) = open
                .iter()
                .fold((Vec3::MAX, Vec3::MIN), |(l, h), v| (l.min(*v), h.max(*v)));
            assert_eq!((hi - lo).max_element(), 3.0);
            assert_eq!((hi - lo).min_element(), 0.0);
        }
        let top = face(Vec3::Y);
        assert!(top.iter().all(|v| v.y == 3.0) && top.len() == 4);
    }
}
