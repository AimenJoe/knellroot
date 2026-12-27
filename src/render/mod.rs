//! 그리기. 월드를 읽기만 한다. 3D 패스는 내부 해상도 렌더 타깃(PS1 느낌)에, 글·메뉴는 화면 패스(`hud.rs`·`app`).
//!
//! 스테이지(0019): 굽힌 지형(`scenery.rs`) + 모델(`models.rs` 목록, 상태 → 동작 이름) + 빛(달빛 + 화로, 정점 색). 모델이 없는 종류는
//! 상자로. 개발 시나리오(스테이지 없음)는 PoC의 회색 아레나 그대로.
//! 바닥 예고는 모양마다(원판·부채꼴·띠·고리, `TeleShape`) 옅은 면 + 테두리, 채움이 자라 테두리에 닿는 순간 공격(nail 0186~0188).
use crate::det::Det;
use crate::progression::Cell;
use macroquad::camera::Camera as _;
use macroquad::prelude::*;
use miniquad::{UniformDesc, UniformType};

use crate::camera::{occlusion, Camera, Mode, CAM_MIN_DIST};
use crate::models::{Entry, Library};
use crate::scenery::Scenery;
use crate::secondary::{Rig, Secondary};
use crate::stage::{Light, Phase, StageRun};
use crate::tuning::{Tuning, INTERNAL_H, INTERNAL_W, PLAYER_HEIGHT, PLAYER_RADIUS, UI_REF_H};
use crate::world::{Aabb, Atk, EState, Enemy, PState, TeleShape, World};

/// 바람 · 물의 정점 움직임(GLSL, 0142 · 0301) — 색 패스(`terrain::WIND_VS`)와 법선 패스(`post::NORMAL_VS`)가 **같은 글**을 쓴다
/// (따로 베껴 두면 한쪽만 고쳐 윤곽선이 몸에서 떨어진다 — `render.md` "바람"). 상주 지형(0186)도 두 상수를 그대로 쓴다.
macro_rules! sway_glsl {
    () => {
        r#"    // 바람(0142): 법선 칸 넷째 값 − 1 = 흔들리는 몫. 양수 = 풀·잎(느린 돌풍 + 플레이어가 밟으면 눕는다), 음수 = 불꽃(빠른 일렁임).
    // Wind = (끊은 시각, 세기, 플레이어 x, 플레이어 z).
    uniform vec4 Wind;
    // 바람결(0323): Gust = (몫 0..1 — 0이면 옛 한 방향 바람, 주된 바람의 x, z, 육각 크기 m).
    uniform vec4 Gust;
    float whash(vec2 p) {
        vec3 q = fract(p.xyx * 0.1031);
        q += dot(q, q.yzx + 33.33);
        return fract((q.x + q.y) * q.z);
    }
    // 육각 하나의 바람: 그 육각의 결(주된 바람에서 ±50° 틀어진 쪽)로 늘 조금 눕고, 그 결을 따라 지나가는 돌풍의 마루에서 크게 눕는다.
    vec2 gust(vec2 p, vec2 v, float t) {
        vec2 c = vec2(v.x, 0.5 * v.x + 0.8660254 * v.y) * Gust.w;
        float h = whash(v);
        float a = (h - 0.5) * 1.8;
        float cs = cos(a);
        float sn = sin(a);
        vec2 d = vec2(Gust.y * cs - Gust.z * sn, Gust.y * sn + Gust.z * cs);
        float pulse = 0.5 + 0.5 * sin(dot(p - c, d) * 0.55 - t * 1.3 + h * 6.2831853);
        return d * (0.25 + 0.75 * pulse * pulse);
    }
    // 가까운 육각 중심 셋의 바람을 섞는다(Path of Exile의 육각 섞기 — 물결 0322와 같은 격자 셈).
    vec2 breeze(vec2 p, float t) {
        vec2 sk = vec2(p.x, -0.57735027 * p.x + 1.15470054 * p.y) / Gust.w;
        vec2 b = floor(sk);
        vec2 tf = sk - b;
        float tw = 1.0 - tf.x - tf.y;
        float s = step(tw, 0.0);
        float s2 = 2.0 * s - 1.0;
        vec3 k = max(vec3(-tw * s2, s - tf.y * s2, s - tf.x * s2), 0.0);
        k = k * k;
        return (k.x * gust(p, b + vec2(s, s), t) + k.y * gust(p, b + vec2(s, 1.0 - s), t) + k.z * gust(p, b + vec2(1.0 - s, s), t)) / (k.x + k.y + k.z);
    }
    // 물(0301): 몫 2 이상 = 수면(2.x — 소수는 물가까지의 부호 있는 거리, 0354) · 떠 있는 것(4) — 같은 물결로 오르내린다
    // (±`scenery::WATER_BOB`).
    float swell(vec3 w) {
        return sin(Wind.x * 1.3 + w.x * 1.7 + w.z * 0.6) * 0.6 + sin(Wind.x * 2.1 - w.x * 0.8 + w.z * 2.3) * 0.4;
    }
    vec3 sway(vec3 w, float s) {
        float ph = w.x * 0.9 + w.z * 0.7;
        if (s > 4.5) {
            // 결의 종류(0328 — `grain::STONE` · `SOIL`): 같은 칸에 실린 표시일 뿐, 움직이지 않는다.
        } else if (s > 1.5) {
            w.y += swell(w) * 0.022;
        } else if (s > 0.0) {
            float g = sin(Wind.x * 1.7 + ph) * 0.6 + sin(Wind.x * 3.3 + ph * 1.9) * 0.4;
            // 0242(사장 설문 12-5·12-6 "잘 표현되지 않는다"): 돌풍을 크게 + 잎마다 잔떨림 + 밟힘을 넓고 깊게.
            float fl = sin(Wind.x * 7.0 + ph * 6.0) * 0.25;
            vec2 lean = vec2(g * 0.12 + fl * 0.05, g * 0.07 + fl * 0.04);
            if (Gust.x > 0.0) {
                // 바람결(0323): 자리마다 다른 결로 눕는다 — 잔떨림은 그대로 얹는다. 누운 만큼 끝이 조금 내려간다.
                vec2 hex = breeze(w.xz, Wind.x) * 0.2 + vec2(fl * 0.05, fl * 0.04);
                w.y -= length(hex) * 0.3 * Gust.x * min(s, 1.0) * Wind.y;
                lean = mix(lean, hex, Gust.x);
            }
            w.xz += lean * s * Wind.y;
            vec2 d = w.xz - Wind.zw;
            float push = clamp(1.0 - length(d) / 1.1, 0.0, 1.0) * min(s, 1.0);
            w.xz += normalize(d + vec2(0.0001, 0.0)) * push * 0.34;
            w.y -= push * 0.2;
        } else if (s < 0.0) {
            float f = -s;
            float g = sin(Wind.x * 9.0 + ph * 5.0) * 0.6 + sin(Wind.x * 14.3 + ph * 3.0) * 0.4;
            w.x += g * 0.07 * f;
            w.z += g * 0.05 * f;
            w.y += (sin(Wind.x * 11.0 + ph) * 0.5 + 0.5) * 0.12 * f;
        }
        return w;
    }
"#
    };
}

/// 표면의 결(GLSL, 0328 — `grain.rs`) — 바닥 재질(`shadow::FLOOR_FRAGMENT`)과 지형 재질(`terrain::WIND_FS`)이 **같은 글**을 쓴다.
/// 앞에 `Eye`(눈) · `Lamp0` · `Lamp1`(가까운 불 둘 — 0322)이 선언돼 있어야 한다.
macro_rules! grain_glsl {
    () => {
        r#"    // 결(0328): r = 높이 · g, b = 높이의 기울기 · a = 금까지의 거리. 월드 자리에서 읽는다(지형에는 텍스처 좌표가 없다).
    uniform sampler2D Grain;
    // 돌 결 · 흙 결 · 금의 세기 · 1m 앞에서 화소 하나가 덮는 너비(m).
    uniform vec4 GrainK;
    // 달 쪽(xyz) · 돋음의 세기.
    uniform vec4 Moon;
    // 육각의 크기(m) · 텍스처 한 장이 덮는 길이의 역수(`grain::GRAIN_SPAN`).
    const float GH = 1.3;
    const float GS = 0.25;
    float ghash(vec2 p) {
        vec3 q = fract(p.xyx * 0.1031);
        q += dot(q, q.yzx + 33.33);
        return fract((q.x + q.y) * q.z);
    }
    // 육각 하나가 읽는 결: 그 육각만의 자리 · 방향으로 읽고, 돌려 읽은 기울기는 되돌린다 — (높이, 기울기 둘).
    vec3 gcell(vec2 p, vec2 v) {
        float h = ghash(v);
        float h2 = ghash(v.yx + vec2(17.0, -5.0));
        vec2 r = vec2(h, h2) - 0.5;
        vec2 d = r / (length(r) + 0.001);
        vec2 e = vec2(-d.y, d.x);
        vec3 t = texture2D(Grain, vec2(dot(p, d), dot(p, e)) * GS + vec2(h2 * 7.0, h * 3.0)).rgb;
        vec2 g = t.gb * 2.0 - 1.0;
        return vec3(t.r, g.x * d + g.y * e);
    }
    // 가까운 육각 셋을 섞는다(Mikkelsen 2022 — Path of Exile의 육각 섞기): 몫의 일곱제곱 × 높이의 몫(높은 쪽이 이긴다 — 섞이는
    // 자리가 흐려지지 않는다), 섞은 높이는 S 곡선으로 대비를 되찾는다. 기울기는 그대로 섞는다(곧은 값이다).
    vec3 ghex(vec2 p) {
        vec2 sk = vec2(p.x, -0.57735027 * p.x + 1.15470054 * p.y) / GH;
        vec2 b = floor(sk);
        vec2 tf = sk - b;
        float tw = 1.0 - tf.x - tf.y;
        float s = step(tw, 0.0);
        float s2 = 2.0 * s - 1.0;
        vec3 w = max(vec3(-tw * s2, s - tf.y * s2, s - tf.x * s2), 0.0);
        // 몫이 작은 육각은 읽지 않는다(0333): 몫 셋의 합은 1이라, 0.16 아래의 몫은 일곱제곱 × 높이의 몫(0.4~1) 뒤에도 섞인 값의
        // 1/255의 반도 안 된다(시험 `skipped_hex_cells_weigh_less_than_a_colour_step`) — 화소 넷에 셋 꼴로 읽기 하나가 준다.
        vec3 a = vec3(0.0);
        vec3 c = vec3(0.0);
        vec3 e = vec3(0.0);
        if (w.x > 0.16) a = gcell(p, b + vec2(s, s));
        if (w.y > 0.16) c = gcell(p, b + vec2(s, 1.0 - s));
        if (w.z > 0.16) e = gcell(p, b + vec2(1.0 - s, s));
        vec3 w2 = w * w;
        w = w2 * w2 * w2 * w * (0.4 + 0.6 * vec3(a.x, c.x, e.x));
        w /= w.x + w.y + w.z + 0.000001;
        vec3 g = a * w.x + c * w.y + e * w.z;
        float h = g.x;
        g.x = h < 0.5 ? 0.5 * pow(2.0 * h, 1.737) : 1.0 - 0.5 * pow(2.0 - 2.0 * h, 1.737);
        return g;
    }
    // 축 하나에 수직인 평면의 두 좌표(0 = x축 · 1 = y축 · 2 = z축).
    vec2 gplane(vec3 v, float ax) {
        return ax < 0.5 ? v.zy : (ax < 1.5 ? v.xz : v.xy);
    }
    // 화소 너비 `f`로 거른 선(반폭 `w`, 선까지 `d`)이 화소를 덮는 몫 — 상자 거르기의 적분(Quilez). 가는 선이 깜박이지 않고 옅어진다.
    float gline(float d, float w, float f) {
        return clamp((min(d + 0.5 * f, w) - max(d - 0.5 * f, -w)) / f, 0.0, 1.0);
    }
    // 색에 결을 입힌다: `kind` 5 = 돌(평평한 면 + 패인 자국 + 금) · 6 = 흙(뒤집어 읽는다 — 도드라진 덩이). `seed`는 금을 읽는 자리를
    // 덩어리마다 민다(금이 이웃 돌로 이어지지 않게).
    vec3 grained(vec3 c, vec3 p, vec3 n, float kind, vec2 seed) {
        float fp = distance(Eye.xyz, p) * GrainK.w;
        // 화소가 결의 가장 잔 파장을 못 담을 만큼 멀면 지운다(밉맵이 없다 — 깜박이는 잡음이 되기 전에).
        float fade = clamp(2.0 - fp / 0.045, 0.0, 1.0);
        float soil = step(5.5, kind);
        float k = mix(GrainK.x, GrainK.y, soil) * fade;
        // 평면: 법선의 가장 큰 축이 고른다. 비스듬한 면은 둘째 축의 평면과 섞는다(Quilez의 두 평면 섞기).
        vec3 a = abs(n);
        float ax = (a.y >= a.x && a.y >= a.z) ? 1.0 : (a.x >= a.z ? 0.0 : 2.0);
        if (k > 0.0) {
            // 빛: 달 + 가까운 불(불 곁의 돋음은 불 쪽이 밝다).
            vec3 l = Moon.xyz;
            if (Lamp0.w > 0.0) {
                vec3 d = Lamp0.xyz - p;
                l += normalize(d) * (1.2 * clamp(1.0 - length(d) / Lamp0.w, 0.0, 1.0));
            }
            if (Lamp1.w > 0.0) {
                vec3 d = Lamp1.xyz - p;
                l += normalize(d) * (1.2 * clamp(1.0 - length(d) / Lamp1.w, 0.0, 1.0));
            }
            vec3 g = ghex(gplane(p, ax));
            float rel = dot(g.yz, gplane(l, ax));
            float w1 = max(a.x, max(a.y, a.z));
            float bx = ax < 0.5 ? (a.y >= a.z ? 1.0 : 2.0) : (ax < 1.5 ? (a.x >= a.z ? 0.0 : 2.0) : (a.x >= a.y ? 0.0 : 1.0));
            float w2 = ax < 0.5 ? max(a.y, a.z) : (ax < 1.5 ? max(a.x, a.z) : max(a.x, a.y));
            float k2 = clamp((w2 - 0.5773) / 0.4227, 0.0, 1.0);
            if (k2 > 0.02) {
                float k1 = clamp((w1 - 0.5773) / 0.4227, 0.0, 1.0);
                vec3 g2 = ghex(gplane(p, bx));
                g.x = (g.x * k1 + g2.x * k2) / (k1 + k2);
                rel = (rel * k1 + dot(g2.yz, gplane(l, bx)) * k2) / (k1 + k2);
            }
            float sgn = 1.0 - 2.0 * soil;
            c *= 1.0 + k * sgn * ((g.x - 0.5) * 0.34 - rel * Moon.w);
        }
        if (GrainK.z > 0.0 && soil < 0.5) {
            // 금: 군데군데만(느린 얼룩이 쉬는 자리를 남긴다), 화소 너비로 걸러 한 화소 선으로.
            vec2 q = gplane(p, ax);
            float gate = clamp((0.44 - texture2D(Grain, q * 0.031 + 0.37).r) / 0.06, 0.0, 1.0);
            if (gate > 0.0) {
                float d = texture2D(Grain, q * 0.2 + seed).a * 0.417;
                c *= 1.0 - GrainK.z * gate * gline(d, 0.007, max(fp, 0.004));
            }
        }
        return c;
    }
"#
    };
}

/// 주된 바람의 쪽(xz) — 옛 한 방향 바람의 물결이 가던 쪽 그대로.
const WIND_DIR: Vec2 = Vec2::new(0.789, 0.614);
/// 바람결의 육각 크기(m): 풀밭 한 뙈기가 한 결로 눕고 이웃 뙈기는 다른 결로 — 화면(가로 20m쯤)에 육각 서넛.
const WIND_HEX: f32 = 7.0;

/// 바람결(0323)의 유니폼: (몫 0..1, 주된 바람의 x, z, 육각 크기). 몫은 연구소 `render.wind_hex`(0 = 옛 한 방향 바람).
pub(crate) fn gust_uniform(k: f32) -> Vec4 {
    let d = WIND_DIR.normalize();
    vec4(k.clamp(0.0, 1.0), d.x, d.y, WIND_HEX)
}

mod actors;
mod batch;
mod cull;
mod descent;
mod drape;
mod grain;
pub(crate) mod items;
mod light;
mod overlays;
mod post;
mod props;
mod resident;
mod sap;
mod shadow;
mod shapes;
mod skill_fx;
mod sluice;
mod telegraph;
mod terrain;
#[cfg(test)]
mod tests;
mod things;
mod well;

pub use actors::*;
pub use batch::*;
pub use cull::{bounds, Frustum};
use drape::*;
pub use light::*;
pub use overlays::*;
pub use post::*;
use props::*;
pub use shapes::*;
use telegraph::*;
use terrain::*;

/// 천 쓴 것(`Def::veil`)에서 감출 부위: 천을 쓴 동안은 뿌리 뿔과 귀(`crown` — 천보다 높아 고개를 숙이면 뚫고 나온다, 0396), 벗겨진
/// 뒤에는 천(`veil` — 천 + 천의 눈). 도감도 천을 쓴 모습이라 이것을 쓴다.
pub(crate) fn veil_part(veiled: bool) -> &'static str {
    if veiled {
        "crown"
    } else {
        "veil"
    }
}

/// 손에 든 것만 보인다(0051 · 0223): 다른 무기 부위와 들지 않은 방패는 크기 0 — `away`면(던진 동안) 든 무기도.
/// 방패는 한손 무기일 때만 팔에 있다(두 손을 쓰는 무기면 등에 멘 셈 — 그리지 않는다).
/// 겨누는 동안만 보이는 부위(0302 — 무기 표의 `nock`: 활의 메긴 화살)는 든 무기의 것이라도 `nocked`일 때만 보인다(`anim::nocked`).
pub(crate) fn hide_unheld(
    model: &crate::model::Model,
    weapon: crate::weapons::Id,
    shield: Option<crate::shield::Id>,
    away: bool,
    nocked: bool,
    hide: &mut Vec<(usize, Quat, Vec3)>,
) {
    for w in crate::weapons::WEAPONS.iter() {
        let held = w.id == weapon && !away;
        // 왼손의 짝(0274 ③ 쌍단검)도 함께 — 빈 이름은 부위가 없다.
        let parts = [(w.node, held), (w.off_hand, held), (w.nock, held && nocked)];
        for (name, shown) in parts {
            if let Some(n) = model.node(name).filter(|_| !shown && !name.is_empty()) {
                hide.push((n, Quat::IDENTITY, Vec3::ZERO));
            }
        }
    }
    let one = weapon.takes_shield();
    for d in crate::shield::TABLE.iter() {
        if !(one && shield == Some(d.id)) {
            if let Some(n) = model.node(d.node) {
                hide.push((n, Quat::IDENTITY, Vec3::ZERO));
            }
        }
    }
}

pub struct Renderer {
    /// 상주 지형(0186): 움직이지 않는 지형 덩어리의 GPU 버퍼.
    resident: resident::Resident,
    /// 이 프레임 카메라의 보기 사다리꼴(0258 — 시야 밖의 지형·적은 그리지 않는다). 프레임 들머리에 넣는다.
    frustum: Frustum,
    /// 이 프레임 카메라의 눈 자리(`cam.view.pos`) — 바닥의 실 거미가 오를 때 등을 카메라 쪽으로 세운다(`actors::spider_turn`). 프레임 들머리에 넣는다.
    eye: Vec3,
    /// 시야 거르기를 하나(연구소 `render.cull`, 끄면 옛 길 — A/B).
    cull: bool,
    rt: RenderTarget,
    /// 선·번짐·톤을 내부 해상도에서 한 번 셈해 담는 타깃(0140) — 화면에는 이것을 가장 가까운 픽셀로 키운다.
    post: RenderTarget,
    /// 렌더 타깃 크기와 정수 배율(물리 px) — 화면에 맞춰 바뀐다(0046).
    rt_size: (u32, u32, u32),
    /// 내부 해상도 줄 수·2배로 그려 줄이기(0190 — 연구소 `render.rows`·`render.ssaa`, 프레임 들머리에 넣는다).
    rows_target: f32,
    /// 도트를 한 배 굵게(0336): 연구소가 허락하나 · 이번 프레임에 그렇게 그리나(지킴이의 `Coarse`) · 이 화면이 그럴 수 있나.
    coarse_ok: bool,
    coarse: bool,
    coarsens: bool,
    /// 배율 1로 떨어지는 화면을 배율 2로 올린다(0335 — 연구소 `render.rows_lift`).
    rows_lift: bool,
    ssaa: bool,
    /// 화질을 내리지 않았다면 이 화면이 2배로 그리나(연구소 값 · 정수 배율 2 이상 — 0333, 화질 지킴이가 읽는다).
    doubles: bool,
    /// 메뉴 그림(인형·아이템·도감 생명체)을 화면의 물리 픽셀 × 2로 그려 줄인다(0250 — 연구소 `render.menu fine`, 끄면 게임 도트).
    menu_fine: bool,
    /// 2배로 그렸을 때 줄여 옮기는 반 크기 타깃.
    half: Option<RenderTarget>,
    /// 시나리오 상자마다 지금 진하기(1 = 불투명). 가리면 부드럽게 옅어지고 풀리면 돌아온다(0008).
    fade: Vec<f32>,
    pub lib: Library,
    /// 든 방패(0223 — 앱이 프레임마다 기록에서. 인형·굴의 방랑자가 읽는다 — 싸움의 방랑자는 월드의 `Player::shield`).
    pub shield: Option<crate::shield::Id>,
    /// 굽힌 스테이지(어느 레벨인지 = 지도 글의 주소).
    scenery: Option<(usize, Scenery)>,
    pose: Vec<Mat4>,
    batch: Batch,
    /// 방랑자의 2차 동작 층(0039): 상태·부위(처음 그릴 때 모델에서 찾음)·이번 프레임 덧붙이기.
    sec: Secondary,
    /// 방랑자의 동작 고르기가 프레임을 넘어 쥐는 것(숨 고리·걸음 시계·겨눈 채 머묾·구른 뒤 일어나기 — 0251 R9 `anim.rs`).
    anim: crate::anim::Memory,
    /// 동작 섞기(0175): 지난 프레임의 동작, 보여 준 자세, 섞기 시작할 때의 자세와 남은 초.
    shown_anim: Option<usize>,
    shown: Vec<(Vec3, Quat, Vec3)>,
    blend_from: Vec<(Vec3, Quat, Vec3)>,
    blend_left: f32,
    /// 이번 섞기의 길이(초 — 겨눈 자세에서 내릴 때는 길다, 0197).
    blend_len: f32,
    /// 락온 중 걸을 때 다리를 가는 쪽으로 돌린 각(라디안, 부드럽게 따라간다, 0197).
    leg_turn: f32,
    /// 고개의 돌림(라디안 — 따라가는 중).
    gaze: f32,
    /// 손을 든 몫(0 ~ 1 — 따라가는 중, 0392 7절).
    hand: f32,
    /// 동작 위의 층(0300 — `layers.rs`): 쥔 자세(무기 종류마다 오른팔 · 무기) · 돌아오는 방패를 받는 왼팔, 막으며 걷는 아랫몸의 몫과
    /// 마지막으로 깐 걸음(동작 · 시각 — 멈춰 선 뒤 아랫몸이 막는 자세로 돌아가는 동안 그 자세에서).
    carry: crate::layers::Hold,
    catch: crate::layers::Hold,
    guard_legs: f32,
    guard_walk: Option<(usize, f32)>,
    sec_rig: Option<Rig>,
    sec_extra: Vec<(usize, Quat, Vec3)>,
    /// 락온 중 과녁을 가릴 때의 진하기(0040, 부드럽게 따라간다).
    lock_fade: f32,
    /// 발소리(0319 — `gait::footfalls`): 지난 프레임에 걷던 동작과 그 시각(걷지 않았으면 없다), 앱이 아직 가져가지 않은 딛음의 수.
    stride: Option<(Option<usize>, f32)>,
    footfalls: u32,
    /// 휘돌이의 전용 동작(`sk_whirl` — 몸의 한 바퀴를 담고 있다)이 모델에 있나(0158 G2 — `player`가 적고 빛이 같이 읽는다).
    whirl_clip: bool,
    /// 스테이지 문의 진하기(0091): 지형 덩어리와 같은 규칙으로 플레이어·락온 대상을 가리면 옅어진다(문은 굽는 지형이 아니라 따로 그린다).
    gate_fade: f32,
    /// 쥔 것(0387)의 손가락(모델 `finger_<k>`)마다 펴진 몫(0 = 쥠 … 1 = 다 폄) — 마디의 닳음을 부드럽게 따라간다(`grasp_fingers`).
    grasp_open: [f32; crate::tuning::GRASP_FINGERS],
    /// 놓지 못한 실(0393)의 마디마다 손가락이 들린 몫(0 = 바닥을 짚음 … 1 = 다 들림) — `Renderer::knot_fingers`가 부드럽게 따라간다.
    hold_open: [[f32; crate::tuning::HOLD_CELLS as usize]; crate::tuning::HOLD_KNOTS],
    /// 캐릭터 실시간 그림자(0045): 달 쪽 정사영으로 찍은 가림판(저해상도, 가장 가까운 픽셀) + 그 재질 둘.
    shadow_rt: Option<RenderTarget>,
    /// 번진 가림판(0331 — 반 해상도) · 지금 가림판이 상자 빛(전단 투영)으로 찍혔나(아니면 번짐을 읽지 않는다).
    shadow_soft: Option<RenderTarget>,
    shadow_boxed: bool,
    /// 방랑자(와 던진 무기)의 실루엣 — 적의 묶음과 따로 찍는다(0331).
    hero_casters: (Vec<Vertex>, Vec<u16>),
    shadow_soft_k: f32,
    mask_mat: Option<Material>,
    floor_mat: Option<Material>,
    shadow_tried: bool,
    /// 바람 재질(0142)과 이번 프레임의 바람 값 — 지형 덩어리와 법선 패스가 같이 읽는다.
    wind_mat: Option<Material>,
    /// 물 그물 텍스처(0324 — `terrain::ripple_pixels`), 바람 재질과 같이 한 번 만든다.
    ripple_tex: Option<Texture2D>,
    /// 결 텍스처(0328 — `grain::grain_pixels`)와 이번 프레임의 결 · 달 유니폼 — 바닥 재질과 지형 재질이 같이 읽는다.
    grain_tex: Option<Texture2D>,
    grain_uniform: Vec4,
    moon_uniform: Vec4,
    wind_tried: bool,
    wind_uniform: Vec4,
    /// 바람결(0323)의 프레임 값 — `gust_uniform`.
    gust_uniform: Vec4,
    /// 이번 프레임 가림판의 빛 공간 행렬(없으면 바닥은 그림자 없이).
    light_vp: Option<Mat4>,
    /// 가림판 가운데(지난 프레임의 플레이어 자리).
    shadow_center: Vec3,
    /// 화면 공간 선 둘(0061): 법선 패스 타깃·재질과 선 재질. 못 만들면(Metal 등) 끈다.
    edge: Option<EdgeFx>,
    /// 이번 프레임의 피격 밝기(`View::hit_flash`를 옮겨 둔 것 — 몸을 그리는 길이 읽는다).
    hit_flash: f32,
    edge_tried: bool,
    /// 이번 프레임에 법선 패스를 그렸나(선 재질을 쓸까).
    edge_ready: bool,
    edge_uniform: Vec4,
    grade_uniform: Vec4,
    /// 빛나는 것의 빛(0320)의 세기(연구소 `render.glow_light` — 0이면 그 패스를 건너뛴다).
    glow_k: f32,
    /// 맞닿은 곳의 그늘(0329)의 세기(연구소 `render.ao` — 0이면 건너뛴다).
    ao_k: f32,
    /// 불빛 그림자(0321): 이번 프레임의 가까운 불 둘(화면 uv · 깊이 m · 닿는 거리 — 넷째가 0이면 없음)과 렌즈
    /// (`tan(fov/2)`의 가로 · 세로, 진하기). 프레임 들머리에 카메라로 셈해 두고 마무리 패스가 읽는다.
    fires: [Vec4; 2],
    lens: Vec4,
    /// 싸움의 빛(0329): 이번 프레임의 가까운 빛 둘(화면 uv · 깊이 m · 닿는 거리)과 그 빛깔 × 세기.
    sparks: ([Vec4; 2], [Vec4; 2]),
    /// 화면을 미는 것들(0332 — `post::aim_bend`): 충격파 둘(타원 · 세기) · (아지랑이의 거리, 시각).
    shocks: ([Vec4; 2], Vec4),
    bend: Vec4,
    /// 화질 단계(0333 — 앱의 지킴이가 정한다): 이 단계가 내려놓은 것은 연구소 값과 상관없이 끈다.
    quality: crate::governor::Quality,
    /// 이번 프레임의 카메라(월드 → 클립) — 불의 화면 자리를 낸다.
    view_proj: Mat4,
    /// 주위 환경(0063): 높이 안개 등.
    backdrop: crate::backdrop::Backdrop,
    /// 장비 창 인형(0067 D): 방랑자만 그리는 작은 렌더 타깃(처음 쓸 때 만든다).
    doll_rt: Option<RenderTarget>,
    /// 모션 보기의 동작마다 담을 틀(`items::sweep_box` — 아래 끝·위 끝·가로 반지름, 개발판).
    doll_fit: std::collections::HashMap<String, (f32, f32, f32)>,
    /// 도감 그림의 키(0270 D): 모델이 판정의 키보다 훨씬 큰 종(뿔)의 모델 꼭대기 — 종마다 한 번 잰다(`draw_creature`).
    creature_top: std::collections::HashMap<&'static str, f32>,
    /// 도감 생명체(0130).
    creature_rt: Option<RenderTarget>,
    /// 아이템 그림(0068): 아이콘은 아이템마다 한 번 찍어 둔 타깃, 고른 것 하나는 도는 큰 타깃.
    icons: std::collections::HashMap<(&'static str, u32), RenderTarget>,
    item_rt: Option<RenderTarget>,
    /// 지역 사이 전환의 굴(0174) — 전환마다 한 번 짓는다.
    shaft: Option<descent::ShaftMesh>,
    /// 지난 월드 그림에 벽시계로 움직이는 것이 있었나(0292 — 맞은 순간 · 준비 동작의 떨림은 `get_time`으로 떤다: 월드가 멈춰도
    /// 움직이니 그 그림은 다시 쓰지 않는다, `moves_by_clock`).
    clock_motion: bool,
}

/// 아이템 아이콘·도는 그림의 타깃 크기(내부 px, 정사각).
pub const ICON_PX: u32 = 32;
pub const ITEM_PX: u32 = 56;
/// 메뉴 그림 타깃 한 변의 상한(0250 — 4K 화면의 큰 인형이 타깃을 끝없이 키우지 않게).
pub const MENU_MAX_PX: u32 = 1536;

/// 인형 렌더 타깃 크기(내부 px) — 게임 화면과 같은 도트 굵기로 보이게 작게 굽고 정수배로 늘린다.
pub const DOLL_W: u32 = 64;
pub const DOLL_H: u32 = 96;

/// 측정값(개발 줄, P5): 우리 코드가 한 프레임에 쓴 CPU 시간(평균·최대, 지난 1초), 그리기 호출 수, 모델 정점 수.
#[derive(Clone, Copy, Default, Debug)]
pub struct Perf {
    pub cpu_avg_ms: f32,
    pub cpu_max_ms: f32,
    pub frame_avg_ms: f32,
    /// 배치가 보낸 횟수(모델·지형). 예전엔 macroquad telemetry로 셌다 — 그게 텍스처를 흘렸다(0020).
    pub draws: usize,
    pub draws_max: usize,
}

/// 그린 화면의 자리(글·메뉴가 같은 배율로 붙는다).
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub ox: f32,
    pub oy: f32,
    pub w: f32,
    pub h: f32,
    /// UI 배율(글·HUD): 그린 화면 높이(논리 px) / `UI_REF_H`(0046 — 전에는 렌더 정수 배율 × INTERNAL_H / `UI_REF_H`).
    /// 480×270 기준으로 짠 UI가 화면에서 같은 크기로 보인다(0041).
    pub ui: f32,
}

impl Frame {
    /// 안전 영역(노치·상태 바·홈 막대 — `screen::safe_insets`) 안으로 줄인 자리: 창·메뉴·HUD가 선다(2026-12-15 — 명진, iPad mini
    /// PWA에서 멈춤 창이 화면 위에 너무 붙었다: 웹 껍데기가 `black-translucent` + `viewport-fit=cover`라 캔버스가 상태 바 밑까지 그리고,
    /// iOS 홈 화면 앱은 상태 바를 숨길 수 없다). 바탕 그림·덮는 어둠·화면에 붙은 표시는 그대로 `Frame`을 쓴다.
    /// 배율 `ui`는 줄인 높이에 맞춘다 — `ui`가 늘 그린 높이 / `UI_REF_H`인 것처럼(창의 짜임이 낮은 화면과 똑같이 줄어든다).
    /// 줄일 게 없으면 그대로, 터무니없는 값(남는 자리가 반도 안 됨)이면 무시한다.
    pub fn inside(self, safe: [f32; 4], sw: f32, sh: f32) -> Frame {
        let [l, t, r, b] = safe.map(|v| if v.is_finite() { v.max(0.0) } else { 0.0 });
        let (x0, y0) = (self.ox.max(l), self.oy.max(t));
        let (x1, y1) = (
            (self.ox + self.w).min(sw - r),
            (self.oy + self.h).min(sh - b),
        );
        let (w, h) = (x1 - x0, y1 - y0);
        if w < self.w * 0.5 || h < self.h * 0.5 || self.h <= 0.0 {
            return self;
        }
        Frame {
            ox: x0,
            oy: y0,
            w,
            h,
            ui: self.ui * h / self.h,
        }
    }

    /// 지금 화면의 안전 영역 안(`inside`).
    pub fn safe(self) -> Frame {
        self.inside(
            crate::screen::safe_insets(),
            screen_width(),
            screen_height(),
        )
    }
}

/// 한 프레임에 그릴 것.
pub struct View<'a> {
    pub world: &'a World,
    pub cam: &'a Camera,
    pub alpha: f32,
    pub t: &'a Tuning,
    pub stage: Option<&'a StageRun>,
    /// 바닥 공격 예고 진하기(설정 0..1, 0 = 끔 — 0074).
    pub tells: f32,
    /// 피격 밝기(설정 0..1, 0 = 끔): 맞은 몸의 흰 번쩍임 · 물에 잠긴 뱀장어의 등 · 맞힌 자리의 불똥에 곱한다.
    pub hit_flash: f32,
    /// 바닥 예고의 "언제"(0128): 켬 = 채움이 테두리에 닿는 순간(0186 꼴), 끔(기본) = 자리가 점점 짙어지다 정해진 농도에서 맞는다.
    pub tell_timing: bool,
    /// 그림 이펙트(0141 — 앱이 사건을 듣고 채운다).
    pub fx: &'a crate::fx::Fx,
    /// 장면이 정하는 방랑자의 자세(동작 이름, 그 동작의 초) — 깨어나는 첫 장면(0171 `wake`)·쓰러짐(0175 `fall` → `wake`).
    /// 상태와 상관없이 그 자세로 그린다(월드는 모른다).
    pub pose: Option<(&'static str, f32)>,
    /// 처음 흐르는 물을 고개로 따라 보는 초(0390 8절 — `gaze`).
    pub watch: Option<f32>,
    /// 제 손을 내려다보는 초(0392 7절 — `gaze::hand`).
    pub hand: Option<f32>,
    /// 마지막 핵의 반응(`core_echo`)의 초 — 마른 우물의 바닥(0390 7절 끝)이 읽는다.
    pub echo: Option<f32>,
    /// 터치로 끌어 겨누는 버튼의 일(0217) — 땅 위 미리보기의 꼴. 쪽은 `World::aim_line`.
    pub aim_show: Option<AimShow>,
}

/// 끌어 겨누는 일(0217): 쏘기(마법·사격)·수류탄·끼운 스킬 칸.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AimShow {
    Cast,
    Grenade,
    Skill(usize),
}
/// 화로의 빛은 바닥 1.2m 위(`stage` 지도 읽기), 그릇 테는 0.86m(`props.py`) — 불티가 그릇에서 오르게.
const BRAZIER_LIGHT_ABOVE_BOWL: f32 = 1.2 - 0.86;

impl Renderer {
    pub fn new() -> Self {
        let rt = make_rt(INTERNAL_W, INTERNAL_H);
        Renderer {
            rt,
            post: make_post(INTERNAL_W, INTERNAL_H),
            rt_size: (INTERNAL_W, INTERNAL_H, 1),
            rows_target: INTERNAL_H as f32,
            coarse_ok: true,
            coarse: false,
            coarsens: false,
            rows_lift: true,
            ssaa: false,
            doubles: false,
            menu_fine: true,
            half: None,
            fade: Vec::new(),
            lib: Library::default(),
            shield: None,
            scenery: None,
            pose: Vec::new(),
            batch: Batch::default(),
            sec: Secondary::default(),
            anim: Default::default(),
            shown_anim: None,
            shown: Vec::new(),
            blend_from: Vec::new(),
            blend_left: 0.0,
            blend_len: crate::gait::BLEND,
            leg_turn: 0.0,
            gaze: 0.0,
            hand: 0.0,
            carry: crate::layers::Hold::default(),
            catch: crate::layers::Hold::default(),
            guard_legs: 0.0,
            guard_walk: None,
            sec_rig: None,
            sec_extra: Vec::new(),
            lock_fade: 1.0,
            stride: None,
            footfalls: 0,
            whirl_clip: false,
            gate_fade: 1.0,
            grasp_open: [0.0; crate::tuning::GRASP_FINGERS],
            hold_open: [[0.0; crate::tuning::HOLD_CELLS as usize]; crate::tuning::HOLD_KNOTS],
            shadow_rt: None,
            shadow_soft: None,
            shadow_boxed: false,
            hero_casters: Default::default(),
            shadow_soft_k: 0.0,
            mask_mat: None,
            floor_mat: None,
            shadow_tried: false,
            wind_mat: None,
            ripple_tex: None,
            grain_tex: None,
            grain_uniform: Vec4::ZERO,
            moon_uniform: Vec4::ZERO,
            wind_tried: false,
            wind_uniform: Vec4::ZERO,
            gust_uniform: Vec4::ZERO,
            light_vp: None,
            shadow_center: Vec3::ZERO,
            edge: None,
            hit_flash: 1.0,
            edge_tried: false,
            resident: resident::Resident::new(),
            edge_ready: false,
            edge_uniform: Vec4::ZERO,
            grade_uniform: Vec4::ZERO,
            glow_k: 0.0,
            ao_k: 0.0,
            fires: [Vec4::ZERO; 2],
            lens: Vec4::ZERO,
            sparks: ([Vec4::ZERO; 2], [Vec4::ZERO; 2]),
            shocks: ([Vec4::ZERO; 2], Vec4::ZERO),
            bend: Vec4::ZERO,
            quality: crate::governor::Quality::Full,
            view_proj: Mat4::IDENTITY,
            backdrop: Default::default(),
            doll_rt: None,
            doll_fit: Default::default(),
            creature_top: Default::default(),
            creature_rt: None,
            icons: Default::default(),
            item_rt: None,
            shaft: None,
            frustum: Frustum::all(),
            eye: Vec3::ZERO,
            cull: true,
            clock_motion: false,
        }
    }

    /// 지난 그림부터 방랑자가 발을 딛은 수(0319 — 앱이 바닥의 발소리를 낸다). 가져가면 0.
    pub fn take_footfalls(&mut self) -> u32 {
        std::mem::take(&mut self.footfalls)
    }

    /// 지난 월드 그림이 벽시계로 움직이는 것을 그렸나(0292 — 그렇다면 멈춘 월드라도 다시 그린다).
    pub fn moves_by_clock(&self) -> bool {
        self.clock_motion
    }

    /// 지난 프레임에 보낸 모델 정점 수(개발 줄).
    /// 화질 단계를 정한다(0333 — 다음 프레임부터).
    pub fn set_quality(&mut self, q: crate::governor::Quality) {
        self.quality = q;
    }

    /// 화질을 내리지 않았다면 이 화면이 2배로 그리나(지난 프레임 기준 — 배율 1인 화면은 연구소 값이 켜져 있어도 아니다).
    pub fn doubles(&self) -> bool {
        self.doubles
    }

    /// 이 화면이 도트를 한 배 굵게 그릴 수 있나(0336 — 지난 프레임 기준: 연구소가 허락하고, 줄 수의 바닥 위에 배율 하나가 더 있다).
    pub fn coarsens(&self) -> bool {
        self.coarsens
    }

    pub fn vertices(&self) -> usize {
        self.batch.last_vertices
    }

    /// GPU에 상주한 지형 정점 수(0186 — 프레임마다 올리지 않는다, 개발 줄).
    pub fn resident_vertices(&self) -> usize {
        if self.resident.active {
            self.resident.verts
        } else {
            0
        }
    }

    /// 지난 프레임에 배치가 보낸 횟수(그리기 호출의 큰 몫, 개발 줄). 진짜 GL 호출 수는 `tools/test/leak.js`가 잰다.
    pub fn batches(&self) -> usize {
        self.batch.last_sends
    }

    /// 3D 패스를 렌더 타깃에 그리고 화면에 정수 배율로 올린다. 글은 돌려준 `Frame`에 맞춰 바깥에서.
    pub fn draw(&mut self, v: &View) -> Frame {
        self.hit_flash = v.hit_flash;
        let (w, cam, alpha, t) = (v.world, v.cam, v.alpha, v.t);
        self.clock_motion = false;
        let p_begin = crate::prof::span("begin(shadow·rt)");
        let (iw, ih, c3) = self.begin_frame(v, w, cam, t);
        drop(p_begin);
        // 원경(0063 E2): 하늘 띠·달·산등성이 — 스테이지에서만, 땅보다 먼저(법선 패스에는 넣지 않는다).
        let fwd = (c3.target - c3.position).normalize_or_zero();
        let cam_right = fwd.cross(Vec3::Y).normalize_or_zero();
        let cam_up = cam_right.cross(fwd);
        if let Some(run) = v.stage.filter(|_| t[crate::tuning::P::RenderSky] >= 0.5) {
            let base = self.scenery.as_ref().map_or(-2.5, |(_, sc)| sc.void_y);
            self.backdrop.sky(
                &mut self.batch,
                c3.position,
                cam_right,
                cam_up,
                run.level.half_extent(),
                base,
            );
        }

        // 가림 판정점: 플레이어 몸(발·허리·머리 × 좌우)과 락온 대상.
        let tg = w
            .lock
            .and_then(|i| w.enemies.get(i))
            .filter(|e| e.alive())
            .map(|e| (e.pos, e.height));
        let pts = crate::camera::view_points(
            w.player.pos,
            PLAYER_HEIGHT,
            crate::tuning::SEE_THROUGH_HALF,
            cam.view.pos,
            tg,
        );
        let k = 1.0 - (-10.0 * get_frame_time()).exp_d();
        // 법선 패스에 다시 그릴 불투명 기하를 모은다(0061) — 지형·소품·배우까지, 옅은 덩어리·효과는 빼고.
        let edges_on = t[crate::tuning::P::RenderEdge] >= 0.5;
        self.batch.record = edges_on;
        self.batch.drop_recorded();
        self.resident.active = false;
        let p_terrain = crate::prof::span("terrain");
        let lights: Vec<Light> = match v.stage {
            Some(run) => self.terrain(run, w, cam, &pts, k, t),
            None => {
                self.sandbox_floor(w, &pts, cam.view.pos, k, t);
                Vec::new()
            }
        };

        drop(p_terrain);
        let p_marks = crate::prof::span("marks·props");
        ground_marks(v, w, alpha);
        linger_tells(v, w);
        cart_tells(v, w);
        vents(v, w);
        roots(v, w);
        seam(v, w);
        tethers(v, w);
        knot(v, w);
        let pp = w.player.prev.lerp(w.player.pos, alpha);
        // 그림자는 땅에, 높이 뜰수록 작고 옅게 — 쿼터뷰에서 높이를 읽는 단서(0027).
        let lift = (w.player.air / JUMP_SHADOW_H).clamp(0.0, 1.0);
        Drape {
            ground: w.ground.as_ref(),
        }
        .shadow_k(
            pp,
            PLAYER_RADIUS * 1.3 * (1.0 - 0.45 * lift),
            1.0 - 0.5 * lift,
        );

        // 스테이지 물건: 문·핵.
        if let Some(run) = v.stage {
            // 문이 시야를 가리면 옅게(0091, 사장 "문은 투명화되지 않아서 시야를 가림") — 지형 덩어리와 같은 판정점·같은 빠르기.
            let want = match gate_box(run) {
                Some(b) if !crate::camera::occluders(&pts, cam.view.pos, &[b]).is_empty() => FADED,
                _ => 1.0,
            };
            self.gate_fade += (want - self.gate_fade) * k;
            self.stage_props(run, w, &lights);
        }

        drop(p_marks);
        // 적·플레이어는 그림자 가림판의 실루엣도 남긴다(0045 — 다음 프레임 가림판).
        let p_enemies = crate::prof::span("enemies");
        self.batch.casting = true;
        self.shadow_center = w.player.pos;
        // 다시 맺힌 매듭(0388 7절)의 매듭 사이 실 · 꺾인 뿌리 · 풀린 실의 자국(몸은 아래 적의 줄 — 0389 `knot.glb` · `empty_seat.glb`).
        knot_threads(w, alpha);
        // 놓지 못한 실(0392 5절 · 몸 0393)의 가닥 — 뿌리에서 마디로 가는 굵은 실 · 당기는 가닥 · 끄는 줄. 몸(`holdfast.glb`) · 곧은
        // 뿌리(`taproot.glb`) · 마디 넷(`holdfast_knot.glb`)은 아래 적의 줄이 다른 적처럼 그린다.
        hold_threads(w, alpha);
        // 월드가 든 소품(0394): 수레 · 우물의 테 · 수액 기둥 · 수문 손잡이 · 실의 매듭 · 막힌 흙.
        self.things(w, v.stage, alpha, &lights);
        // 적.
        for en in &w.enemies {
            // 놓인 빈 손(0386 10.4 — 쥔 것)은 쓰러져 가라앉지 않는다: 넘어짐의 반에서 멈춰 바닥에 남는다(몸은 넘어지지 않고 제 동작
            // `release`로 눕는다 — 0387).
            // 다시 맺힌 매듭(0389)의 끊긴 매듭 · 다 풀린 빈 자리도 넘어지지 않는다 — 끊긴 매듭은 제 동작 `cut`으로 바닥에 퍼진 뭉치로,
            // 빈 자리는 돌 그대로 남는다.
            // 놓지 못한 실의 펴진 마디(0393)도 넘어지지 않는다 — 제 동작 `release`로 바닥에 놓인다.
            let fall = if en.alive() || en.knots() || en.grip_knot() {
                0.0
            } else if en.released() {
                (en.dead_t / DEATH_TIME).min(RELEASED_LIE)
            } else {
                (en.dead_t / DEATH_TIME).min(1.0)
            };
            // 터져 사라진 것(0346 — 포자 버섯)은 몸이 남지 않는다.
            if fall >= 1.0 || en.popped {
                continue;
            }
            // 물 밑의 뱀장어(0352)는 몸을 그리지 않는다 — 등의 굽이와 물결만(`overlays::eel_backs`).
            if en.alive() && en.unseen() {
                continue;
            }
            // 시야 밖이면 자세·정점 복사를 건너뛴다(0258) — 몸 높이만 한 구 + 그림자·흔들림 몫.
            // 곧은 뿌리(0393 `taproot.glb`)는 몸보다 훨씬 높다 — 몸이 화면 밖이어도 기둥은 화면을 지난다.
            let (mid, r) = if en.taproot() {
                (TAPROOT_TOP * 0.5, TAPROOT_TOP * 0.5 + ENEMY_CULL_PAD)
            } else {
                (
                    en.height * 0.5,
                    en.height.max(en.radius * 2.0) + ENEMY_CULL_PAD,
                )
            };
            if !self.frustum.sphere(en.pos + Vec3::Y * mid, r) {
                continue;
            }
            self.enemy(en, w, alpha, v.stage, &lights, fall);
        }
        drop(p_enemies);
        // 플레이어.
        let p_player = crate::prof::span("player");
        // 방랑자의 실루엣은 제 몫의 묶음에(0331): 가림판의 한 묶음이 적으로 다 차도 방랑자의 그림자는 빠지지 않는다.
        let crowd = (
            std::mem::take(&mut self.batch.casters),
            std::mem::take(&mut self.batch.caster_idx),
        );
        self.player(w, cam, pp, t, &lights, (v.pose, v.watch, v.hand));
        // 던진 무기(0158 G2): 날아가는 자리에 돌며.
        self.blades(w, alpha, &lights);
        self.batch.casting = false;
        self.hero_casters = (
            std::mem::replace(&mut self.batch.casters, crowd.0),
            std::mem::replace(&mut self.batch.caster_idx, crowd.1),
        );
        drop(p_player);
        let p_flush = crate::prof::span("batch flush");
        self.batch.flush();
        drop(p_flush);
        self.batch.record = false;
        let p_over = crate::prof::span("glows·overlays·fx");
        // 반투명한 스테이지 빛은 배우 뒤에(`stage_glows` — 먼저 그리면 빛 속의 몸이 깊이에 가려졌다).
        if let Some(run) = v.stage {
            self.stage_glows(run, w);
        }
        // 쓰러지는 실벽(Stage 7 QA 1)도 반투명이라 배우 뒤에 — 그 뒤의 띠 예고와 깔릴 적이 비쳐 보인다.
        falling_walls(w);

        // 스테이지 밖(개발 시나리오)의 고인 물(0352 — 스테이지에서는 지형이 그린다).
        if v.stage.is_none() {
            overlays::sandbox_water(w);
        } else {
            sluice::running_water(w);
        }
        sluice::sluices(v, w);
        well::well(w, v.echo);
        self.overlays(w, pp, alpha, t);
        aim_preview(w, pp, t, v.aim_show);
        // 스킬이 남긴 빛(0158 G2 — `fx::Mark`)과 이어지는 것들(울림·불티·몰아치기의 기운).
        if t[crate::tuning::P::RenderFx] >= 0.5 {
            self.marks(w, &v.fx.marks, pp);
        }
        self.skill_auras(w, pp, alpha, t);
        // 모아 둔 선(윤곽선·예고 옆선)을 한꺼번에 — 옅은 덩어리보다 먼저(그 뒤의 선이 가려지지 않게).
        flush_lines();

        drop(p_over);
        // 옅어진 덩어리는 맨 나중에: 면은 거의 투명하게.
        let p_faded = crate::prof::span("faded·particles·haze");
        match v.stage {
            Some(run) => {
                self.faded_terrain(run, w, t, &lights, cam_right, cam_up);
            }
            None => self.sandbox_faded(w, t),
        }
        let p_parts = crate::prof::span("particles");
        self.particles(v, w, t, &lights, cam_right, cam_up);
        drop(p_parts);
        // 천장 틈 빛줄기는 이펙트 · 입자 뒤에(0288 — 먼저 그리면 기둥 너머의 이펙트가 깊이로 가려졌다).
        if let Some(run) = v.stage {
            self.stage_shafts(run, w);
        }
        let p_haze = crate::prof::span("haze");
        self.horizon_haze(t, fwd, cam.haze_weight(), iw, ih);
        drop(p_haze);
        set_actor_shade(None);
        drop(p_faded);
        let p_normal = crate::prof::span("normal pass");
        self.edge_ready = edges_on && self.normal_pass(&c3, (iw, ih));
        drop(p_normal);
        self.edge_uniform = vec4(
            t[crate::tuning::P::RenderEdgeDepth],
            t[crate::tuning::P::RenderEdgeDark],
            t[crate::tuning::P::RenderEdgeLight],
            t[crate::tuning::P::RenderEdgeCrease],
        );
        // 마무리 패스(0140): 톤 곡선·빛 번짐·가장자리 어둡게 — 끝 칸은 "선을 긋나"(법선 패스를 그린 프레임만).
        self.grade_uniform = vec4(
            t[crate::tuning::P::RenderGrade],
            t[crate::tuning::P::RenderBloom],
            t[crate::tuning::P::RenderVignette],
            if self.edge_ready { 1.0 } else { 0.0 },
        );
        self.glow_k = t[crate::tuning::P::RenderGlowLight];
        // 화면 공간의 덤(0333): 화질 단계가 내려놓았으면 연구소 값과 상관없이 끈다.
        let extras = if self.quality.keeps().extras {
            1.0
        } else {
            0.0
        };
        self.ao_k = t[crate::tuning::P::RenderAo] * extras;
        self.aim_fires(
            v.cam,
            v.world.time,
            t[crate::tuning::P::RenderFireShadow] * extras,
            t[crate::tuning::P::RenderHeatHaze] * extras,
        );
        self.aim_sparks(
            v.cam,
            v.world,
            v.alpha,
            t[crate::tuning::P::RenderFightLight] * extras,
        );
        self.aim_bend(v, vec3(pp.x, w.ground_y(pp), pp.z), extras);
        let _p = crate::prof::span("present(post)");
        self.present()
    }

    /// 프레임 머리: 그림자 가림판, 렌더 타깃 맞추기, 카메라·보는 눈(`Look`)·바람·지역 환경. 돌려주는 것은 내부 해상도와 카메라.
    fn begin_frame(
        &mut self,
        v: &View,
        w: &World,
        cam: &Camera,
        t: &Tuning,
    ) -> (u32, u32, Camera3D) {
        // 캐릭터 그림자 가림판(0045): 지난 프레임에 모은 배우 실루엣을 달 쪽에서 찍는다(한 프레임 늦음 — 16ms는 안 보인다).
        self.light_vp = None;
        if t[crate::tuning::P::RenderActorShadow] >= 0.5 && v.stage.is_some() {
            self.shadow_pass(t[crate::tuning::P::RenderShadowBox] >= 0.5);
            self.shadow_soft_k = t[crate::tuning::P::RenderShadowSoft];
        }
        self.batch.casters.clear();
        self.batch.caster_idx.clear();
        self.hero_casters.0.clear();
        self.hero_casters.1.clear();
        self.rows_target = t[crate::tuning::P::RenderRows];
        self.rows_lift = t[crate::tuning::P::RenderRowsLift] >= 0.5;
        self.doubles = t[crate::tuning::P::RenderSsaa] >= 0.5;
        self.ssaa = self.doubles && self.quality.keeps().ssaa;
        self.coarse_ok = t[crate::tuning::P::RenderCoarse] >= 0.5;
        self.coarse = !self.quality.keeps().fine;
        self.menu_fine = t[crate::tuning::P::RenderMenuFine] >= 0.5;
        // 헤드리스 시험의 "싸게 그리기"(깃발 8 — 개발판만): 흐름만 보는 스크립트는 화소를 줄인다. CI의 소프트웨어 GL은 화소 수가
        // 곧 시간이다(1280×720 화면 = 2배 그리기로 패스마다 2560×1440) — 화면 크기·UI 배치는 그대로, 월드의 줄 수만 내린다.
        #[cfg(feature = "dev")]
        if crate::screen::test_flags() & 8 != 0 {
            self.rows_target = 270.0;
            self.ssaa = false;
            self.doubles = false;
            self.coarse_ok = false;
            self.menu_fine = false;
        }
        let (iw, ih) = self.fit_screen();
        let aspect = iw as f32 / ih as f32;
        let c3 = cam.to_camera3d(self.rt.clone(), aspect);
        self.view_proj = c3.matrix();
        let half = crate::det::Det::tan_d(c3.fovy * 0.5);
        self.lens = vec4(half * aspect, half, 0.0, 0.0);
        self.cull = t[crate::tuning::P::RenderCull] >= 0.5;
        self.eye = cam.view.pos;
        self.frustum = if self.cull {
            Frustum::from_matrix(c3.matrix())
        } else {
            Frustum::all()
        };
        set_look(Look {
            toon: t[crate::tuning::P::RenderToon] >= 0.5,
            rim: t[crate::tuning::P::RenderRim],
            outline_px: t[crate::tuning::P::RenderOutline],
            eye: c3.position,
            fovy: c3.fovy,
            // 외곽선 두께는 화면에 나가는 줄 수로 센다(2배로 그리면 반 — 줄인 뒤 지금과 같은 두께).
            rows: ih as f32 / if self.ssaa { 2.0 } else { 1.0 },
            calm: t[crate::tuning::P::RenderFloorCalm] >= 0.5,
            stone: t[crate::tuning::P::RenderStonework] >= 0.5,
            contact: t[crate::tuning::P::RenderContact] >= 0.5,
            key: t[crate::tuning::P::RenderKeyLight] >= 0.5,
            enemy_lift: t[crate::tuning::P::RenderEnemyLift],
            enemy_ash: t[crate::tuning::P::RenderEnemyAsh],
        });
        set_camera(&c3);
        // 바람(0142): 시각은 초당 열두 번으로 끊는다(낮은 해상도에서 풀이 기어가지 않고 "도트 움직임"으로), 땅속은 약하게.
        if !self.wind_tried {
            self.wind_tried = true;
            self.wind_mat = wind_material();
            let n = terrain::RIPPLE_TEX as u16;
            let tex = Texture2D::from_rgba8(n, n, &terrain::ripple_pixels());
            tex.set_filter(FilterMode::Linear);
            self.ripple_tex = Some(tex);
            // 결(0328): 감싸 읽는다(텍스처가 이어 붙게 만들어져 있다 — 한 변이 2의 거듭제곱이라 WebGL1에서도 된다).
            let n = grain::GRAIN_TEX as u16;
            let tex = Texture2D::from_rgba8(n, n, &grain::grain_pixels());
            tex.set_filter(FilterMode::Linear);
            unsafe { get_internal_gl() }.quad_context.texture_set_wrap(
                tex.raw_miniquad_id(),
                miniquad::TextureWrap::Repeat,
                miniquad::TextureWrap::Repeat,
            );
            self.grain_tex = Some(tex);
        }
        let grain_on = if self.quality.keeps().grain { 1.0 } else { 0.0 };
        let gk = t[crate::tuning::P::RenderGrain] * grain_on;
        self.grain_uniform = grain::grain_uniform(
            grain::STONE_K * gk,
            grain::SOIL_K * gk,
            grain::CRACK_K * t[crate::tuning::P::RenderCracks] * grain_on,
            half,
            ih as f32,
        );
        self.moon_uniform = grain::moon_uniform(grain::RELIEF);
        let breeze = t[crate::tuning::P::RenderWind]
            * v.stage
                .map_or(1.0, |r| if r.def.env.moon { 1.0 } else { 0.4 });
        self.wind_uniform = vec4(
            (w.time * 12.0).floor() / 12.0,
            breeze,
            w.player.pos.x,
            w.player.pos.z,
        );
        self.gust_uniform = gust_uniform(t[crate::tuning::P::RenderWindHex]);
        // 지역 환경(0118 T2): 스테이지면 그 지역의 것, 개발 놀이터는 땅 위.
        self.backdrop.env = v.stage.map_or(&crate::backdrop::SURFACE, |r| r.def.env);
        set_moonlight(self.backdrop.env.moonlight);
        set_sky(self.backdrop.env.light);
        clear_background(self.backdrop.env.zenith);
        (iw, ih, c3)
    }

    fn particles(
        &mut self,
        v: &View,
        w: &World,
        t: &Tuning,
        lights: &[Light],
        cam_right: Vec3,
        cam_up: Vec3,
    ) {
        // 잔불 조각(0064 M1) — 스테이지·개발 시나리오 둘 다.
        self.backdrop
            .embers(&mut self.batch, &w.drops, cam_right, cam_up, w.time);
        // 떼 마당의 잔불 무더기(0310): 아직 고인 것만 — 같은 잔불 조각을 낮은 더미로(그림만, 줍지 않는다).
        if let Some(r) = v.stage {
            let pile = r.hoard_motes(w.time);
            self.backdrop
                .embers(&mut self.batch, &pile, cam_right, cam_up, w.time);
        }
        // 이펙트 입자(0141): 사건의 입자·화로 불티는 랩 `render.fx`로 끄고 켠다, 맞힌 자리의 불똥은 늘.
        let fx_on = t[crate::tuning::P::RenderFx] >= 0.5;
        // 꺼진 화로의 빛은 굽는 지형이 이미 뺐다(불티도 없다). 쉬는 곳의 화톳불(0267)은 불이 커서 불티가 두 배.
        let rests: &[Vec3] = v.stage.map_or(&[], |r| &r.rests);
        let mut braziers: Vec<Vec3> = Vec::new();
        for l in lights
            .iter()
            .filter(|l| fx_on && !l.shaft && l.pos.distance(w.player.pos) < 26.0)
        {
            let at = l.pos - Vec3::Y * BRAZIER_LIGHT_ABOVE_BOWL;
            braziers.push(at);
            if rests
                .iter()
                .any(|r| vec2(r.x - l.pos.x, r.z - l.pos.z).length() < 0.1)
            {
                braziers.push(at);
            }
        }
        // 무더기에서도 불티가 오른다(0310 — 화로의 불티와 같은 것, 가까울 때만).
        if let Some(r) = v.stage.filter(|_| fx_on) {
            braziers.extend(
                r.yards
                    .iter()
                    .filter(|y| !y.taken && y.center.distance(w.player.pos) < 26.0)
                    .map(|y| y.center + Vec3::Y * 0.3),
            );
        }
        self.backdrop.fx(
            &mut self.batch,
            if fx_on { &v.fx.parts } else { &[] },
            &w.sparks,
            v.hit_flash,
            &braziers,
            cam_right,
            cam_up,
            w.time,
        );
    }
}

/// 적 시야 거르기의 덤(m, 0258): 그림자 가림판(달빛에 길게 눕는 그림자)·맞아 밀림·큰 몸짓이 구 밖으로 나가도 그리게.
const ENEMY_CULL_PAD: f32 = 3.0;

/// 이 높이(m)에서 그림자가 가장 작다.
const JUMP_SHADOW_H: f32 = 1.2;
