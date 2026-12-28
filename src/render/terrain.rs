//! 땅: 구운 지형(가린 덩어리는 옅게, 바람 재질)과 개발 아레나의 바닥·기둥.
use super::*;
use crate::det::Det;

impl Renderer {
    /// 개발 시나리오의 바닥(PoC 아레나): 판 + 격자 + 낮은 턱 + 회색 기둥(가리면 옅게).
    pub(super) fn sandbox_floor(
        &mut self,
        w: &World,
        pts: &[Vec3],
        cam_pos: Vec3,
        k: f32,
        t: &Tuning,
    ) {
        let a = w.arena;
        draw_plane(
            Vec3::Y * -0.02,
            vec2(a * 4.0, a * 4.0),
            None,
            Color::new(0.11, 0.1, 0.09, 1.0),
        );
        draw_plane(
            Vec3::ZERO,
            vec2(a, a),
            None,
            Color::new(0.22, 0.2, 0.18, 1.0),
        );
        // 법선 패스(0061)에도 바닥을 싣는다(0353): `draw_plane`은 배치 밖이라 선의 깊이에 바닥이 없었다 — 바닥 아래로 내려간
        // 몸(물 밑의 뱀장어)의 선이 바닥을 뚫고 비쳤다. 스테이지는 지형이 배치에 있어 가린다.
        if self.batch.record {
            let h = a * 2.0;
            let v = |x: f32, z: f32| {
                crate::scenery::with_normal(Vertex::new(x, 0.0, z, 0.0, 0.0, WHITE), Vec3::Y)
            };
            self.batch.recorded.push((
                vec![v(-h, -h), v(h, -h), v(h, h), v(-h, h)],
                vec![0, 1, 2, 0, 2, 3, 0, 2, 1, 0, 3, 2],
            ));
        }
        draw_grid_ex(
            ((a * 2.0) as u32).max(2),
            1.0,
            Color::new(0.3, 0.27, 0.24, 1.0),
            Color::new(0.26, 0.24, 0.21, 1.0),
            Vec3::Y * 0.005,
            Quat::IDENTITY,
        );
        for (x, z, sx, sz) in [
            (0.0, -a, a * 2.0, 0.3),
            (0.0, a, a * 2.0, 0.3),
            (-a, 0.0, 0.3, a * 2.0),
            (a, 0.0, 0.3, a * 2.0),
        ] {
            draw_cube(
                vec3(x, 0.3, z),
                vec3(sx, 0.6, sz),
                None,
                Color::new(0.16, 0.14, 0.13, 1.0),
            );
        }
        let shade = t[crate::tuning::P::Shade];
        let hidden = crate::camera::occluders(pts, cam_pos, &w.obstacles);
        if self.fade.len() != w.obstacles.len() {
            self.fade = vec![1.0; w.obstacles.len()];
        }
        for (i, f) in self.fade.iter_mut().enumerate() {
            let want = if hidden.contains(&i) { FADED } else { 1.0 };
            *f += (want - *f) * k;
        }
        for (i, b) in w.obstacles.iter().enumerate() {
            // 우물(0390 7절)은 제 그림이 있다(`well.rs`).
            if self.fade[i] < 0.98
                || w.well_body() == Some(*b)
                || w.sap_pillars.iter().any(|p| p.body() == *b)
            {
                continue;
            }
            shaded_box(
                b.center(),
                b.size(),
                Color::new(0.35, 0.32, 0.3, 1.0),
                shade,
            );
            box_wires(
                b.center(),
                b.size(),
                Color::new(0.12, 0.1, 0.1, 1.0),
                Quat::IDENTITY,
                b.center(),
            );
        }
    }

    pub(super) fn sandbox_faded(&self, w: &World, t: &Tuning) {
        let shade = t[crate::tuning::P::Shade];
        for (i, b) in w.obstacles.iter().enumerate() {
            let f = self.fade.get(i).copied().unwrap_or(1.0);
            if f >= 0.98 {
                continue;
            }
            shaded_box(b.center(), b.size(), Color::new(0.35, 0.32, 0.3, f), shade);
            let edge = (1.0 - f) / (1.0 - FADED);
            draw_cube_wires(
                b.center(),
                b.size(),
                Color::new(0.9, 0.85, 0.8, 0.12 + 0.2 * edge),
            );
        }
    }
}

/// 바람 재질의 셰이더(0142) — 상주 지형(0186)도 같은 것을 쓴다.
pub(super) const WIND_VS: &str = concat!(
    r#"#version 100
    attribute vec3 position;
    attribute vec2 texcoord;
    attribute vec4 color0;
    attribute vec4 normal;
    varying lowp vec4 color;
    varying lowp vec2 uv;
    // 수면(0322): 월드 xz · 윤기의 몫(0이면 물이 아니다) · 시각. 물의 uv 칸은 흐름(m/s)이다.
    varying highp vec4 wsurf;
    // 월드 자리 · 법선 칸 넷째 값 − 1(결의 종류 0328 — 5 = 돌 · 6 = 흙), 그리고 면의 법선(결을 입힐 평면을 고른다).
    varying highp vec4 wp;
    varying mediump vec3 wn;
    uniform mat4 Model;
    uniform mat4 Projection;
"#,
    sway_glsl!(),
    r#"    void main() {
        vec4 w = Model * vec4(position, 1.0);
        float s = normal.w - 1.0;
        color = color0 / 255.0;
        wsurf = vec4(0.0);
        wp = vec4(w.xyz, s);
        wn = normal.xyz;
        if (s > 1.5) {
            if (s < 2.999) {
                // 수면의 물결은 화소마다(조각 셰이더) — 여기서는 자리와 몫만 넘긴다. 시각은 512초마다 되감는다(정밀도).
                wsurf = vec4(w.x, w.z, s - 2.0, mod(Wind.x, 512.0));
            }
        }
        w.xyz = sway(w.xyz, s);
        gl_Position = Projection * w;
        uv = texcoord;
    }"#
);
/// 물 그물 텍스처의 한 변(화소)과 그 안의 칸 수 — 텍스처 한 장이 `1 / RIPPLE_SCALE` m를 덮는다.
pub(super) const RIPPLE_TEX: usize = 256;
const RIPPLE_CELLS: usize = 6;

/// 물 그물(0324)의 화소: 이어 붙는(가장자리가 맞물리는) 보로노이. r = 가장 가까운 두 씨앗까지의 거리 차(0 = 칸의 경계 = 그물의 선,
/// 클수록 칸의 속), g = 느린 얼룩(선이 군데군데 옅어지게 · 물가 선이 끊기게). 씨앗은 흩은 격자라 칸 크기가 고르다.
/// 그리기 밖의 순수한 셈 — 시험이 붙는다.
pub(super) fn ripple_pixels() -> Vec<u8> {
    let (n, g) = (RIPPLE_TEX, RIPPLE_CELLS);
    let mut seed = 0x9E37_79B9u32;
    let mut rnd = move || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 8) as f32 / 16_777_216.0
    };
    let pts: Vec<Vec2> = (0..g * g)
        .map(|i| {
            let (cx, cy) = ((i % g) as f32, (i / g) as f32);
            vec2(cx + 0.15 + 0.7 * rnd(), cy + 0.15 + 0.7 * rnd())
        })
        .collect();
    // 얼룩: 8×8 격자의 값을 부드럽게 잇는다(이어 붙는다).
    const B: usize = 8;
    let blot: Vec<f32> = (0..B * B).map(|_| rnd()).collect();
    let mut out = Vec::with_capacity(n * n * 4);
    for y in 0..n {
        for x in 0..n {
            // 읽는 자리를 느린 사인으로 휜다(주기가 텍스처에 꼭 맞아 이어 붙는다) — 곧은 금이 아니라 굽은 물빛이 된다.
            let (u, v) = (
                (x as f32 + 0.5) / n as f32 * std::f32::consts::TAU,
                (y as f32 + 0.5) / n as f32 * std::f32::consts::TAU,
            );
            let bend = vec2(
                0.24 * (v * 3.0 + 1.3).sin_d() + 0.13 * ((u + v) * 5.0).sin_d(),
                0.24 * (u * 3.0 + 4.1).sin_d() + 0.13 * ((u - v) * 4.0 + 2.0).sin_d(),
            );
            let p = vec2(x as f32 + 0.5, y as f32 + 0.5) * (g as f32 / n as f32) + bend;
            let (cx, cy) = (p.x.floor() as i64, p.y.floor() as i64);
            let (mut d1, mut d2) = (f32::MAX, f32::MAX);
            for oy in -2..=2i64 {
                for ox in -2..=2i64 {
                    let (qx, qy) = (cx + ox, cy + oy);
                    let i = qy.rem_euclid(g as i64) as usize * g + qx.rem_euclid(g as i64) as usize;
                    let wrap = vec2(
                        (qx - qx.rem_euclid(g as i64)) as f32,
                        (qy - qy.rem_euclid(g as i64)) as f32,
                    );
                    let d = (pts[i] + wrap - p).length();
                    if d < d1 {
                        d2 = d1;
                        d1 = d;
                    } else if d < d2 {
                        d2 = d;
                    }
                }
            }
            let q = vec2(x as f32, y as f32) * (B as f32 / n as f32);
            let (bx, by) = (q.x.floor() as usize, q.y.floor() as usize);
            let (fx, fy) = (q.x - bx as f32, q.y - by as f32);
            let (fx, fy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
            let at = |i: usize, j: usize| blot[(j % B) * B + i % B];
            let top = at(bx, by) + (at(bx + 1, by) - at(bx, by)) * fx;
            let bot = at(bx, by + 1) + (at(bx + 1, by + 1) - at(bx, by + 1)) * fx;
            let b = top + (bot - top) * fy;
            out.extend_from_slice(&[
                ((d2 - d1).clamp(0.0, 1.0) * 255.0) as u8,
                (b * 255.0) as u8,
                0,
                255,
            ]);
        }
    }
    out
}

/// 수면(0322 → 0324): **물로 읽히게 하는 것은 무늬가 아니라 단서다** — 얕은 곳은 밝고 깊은 곳은 짙다 · 물가를 흰 선이 두른다 ·
/// 윤기는 흩어진 토막이 아니라 **이어진 그물**(빛이 물결에 꺾여 바닥에 그리는 무늬)이다. 그물은 텍스처 한 장(`ripple_pixels`)을
/// 육각마다 다른 방향 · 자리로 읽어 섞는다(Path of Exile의 육각 섞기 — 같은 무늬가 되풀이되지 않고, 방향이 자리마다 달라도 늘어나지
/// 않는다). 고인 물은 그물이 제자리에서 일렁이고, 흐르는 물은 흐름 쪽으로 길쭉해져 흘러간다.
pub(super) const WIND_FS: &str = concat!(
    r#"#version 100
    #ifdef GL_FRAGMENT_PRECISION_HIGH
    precision highp float;
    #else
    precision mediump float;
    #endif
    varying lowp vec4 color;
    varying lowp vec2 uv;
    varying vec4 wsurf;
    varying vec4 wp;
    varying mediump vec3 wn;
    uniform sampler2D Texture;
    // 물 그물(0324): r = 그물의 선까지의 거리 · g = 느린 얼룩.
    uniform sampler2D Ripple;
    // 물에 비친 불빛(0322 — `post::water_lights`): 눈(xyz, 세기) · 가까운 불 둘(xyz, 닿는 거리 — 0이면 없다) · 그 빛깔.
    uniform vec4 Eye;
    uniform vec4 Lamp0;
    uniform vec4 Lamp1;
    uniform vec4 Tint0;
    uniform vec4 Tint1;
    // 물에 선 방랑자(0324 — `post::wader`): 발의 자리(x, z) · 몫(0이면 물 밖).
    uniform vec4 Wader;
"#,
    grain_glsl!(),
    r#"    const float H = 1.6;
    const float S = 0.238;
    // 삼각함수 없는 해시.
    float hsh(vec2 p) {
        vec3 q = fract(p.xyx * 0.1031);
        q += dot(q, q.yzx + 33.33);
        return fract((q.x + q.y) * q.z);
    }
    // 육각 하나가 읽는 그물: 그 육각의 방향(고인 물은 제멋대로 · 흐르는 물은 흐름 쪽)으로 돌리고, 흐름 쪽으로 늘이고 흘려 보낸 뒤,
    // 느리게 일렁이게 읽는 자리를 흔든다.
    float net(vec2 p, vec2 v, vec2 df, float sp, float spd, float t) {
        vec2 c = vec2(v.x, 0.5 * v.x + 0.8660254 * v.y) * H;
        float h = hsh(v);
        float h2 = hsh(v.yx + vec2(17.0, -5.0));
        vec2 r = vec2(h, h2) - 0.5;
        vec2 d = normalize(mix(r / (length(r) + 0.001), df, sp) + vec2(0.0001, 0.0));
        vec2 l = p - c;
        vec2 q = vec2((dot(l, d) - t * spd * 1.5) * (1.0 - 0.45 * sp), dot(l, vec2(-d.y, d.x))) * S + vec2(h2 * 7.0, h * 3.0);
        q.x += 0.045 * sin(q.y * 11.0 + t * 1.1 + h * 6.0);
        q.y += 0.045 * sin(q.x * 10.0 - t * 0.9 + h2 * 6.0);
        return texture2D(Ripple, fract(q)).r;
    }
    float ripple(vec2 p, vec2 f, float t) {
        vec2 sk = vec2(p.x, -0.57735027 * p.x + 1.15470054 * p.y) / H;
        vec2 b = floor(sk);
        vec2 tf = sk - b;
        float tw = 1.0 - tf.x - tf.y;
        float s = step(tw, 0.0);
        float s2 = 2.0 * s - 1.0;
        vec3 w = max(vec3(-tw * s2, s - tf.y * s2, s - tf.x * s2), 0.0);
        w = w * w * w;
        w = w * w;
        float spd = length(f);
        float sp = clamp(spd / 0.3, 0.0, 1.0);
        vec2 df = f / (spd + 0.00001);
        // 몫이 작은 육각은 읽지 않는다(0333 — 결의 `ghex`와 같은 생각): 여섯제곱 앞의 몫이 0.16 아래면 가장 큰 몫의 1/250도 안 된다.
        float g = 0.0;
        if (w.x > 0.0000168) g += w.x * net(p, b + vec2(s, s), df, sp, spd, t);
        if (w.y > 0.0000168) g += w.y * net(p, b + vec2(s, 1.0 - s), df, sp, spd, t);
        if (w.z > 0.0000168) g += w.z * net(p, b + vec2(1.0 - s, s), df, sp, spd, t);
        return g / (w.x + w.y + w.z);
    }
    // 불 하나가 수면에 남기는 빛길: 불이 눈에 거울로 비치는 자리(불의 발치에서 눈 쪽으로 — 불이 높을수록 멀리)를 가운데로,
    // 눈을 향해 길쭉한 타원. 잔물결이 그 타원 안에서 불을 조각조각 되비추니 그물의 선만 밝힌다 — 화면이 아니라 월드에서 셈한다.
    vec3 glint(vec3 p, vec4 lamp, vec3 tint, float crest, float g) {
        float hf = max(lamp.y - p.y, 0.3);
        float he = max(Eye.y - p.y, 0.3);
        vec2 ax = Eye.xz - lamp.xz;
        vec2 a = ax / (length(ax) + 0.0001);
        vec2 d = p.xz - (lamp.xz + ax * (hf / (hf + he))) + vec2(g, -g) * 0.12;
        float da = dot(d, a);
        float dc = dot(d, vec2(-a.y, a.x));
        float sc = 0.45 + 0.3 * hf;
        float sa = sc * 2.6;
        float lobe = exp(-(da * da / (sa * sa) + dc * dc / (sc * sc)));
        float reach = clamp(1.0 - distance(p, lamp.xyz) / (lamp.w + 0.0001), 0.0, 1.0);
        return tint * (lobe * reach * (0.2 + 0.8 * crest));
    }
    void main() {
        vec4 c = color * texture2D(Texture, uv);
        #ifdef GL_FRAGMENT_PRECISION_HIGH
        if (wp.w > 4.5) {
            // 결(0328): 돌 · 흙의 면. 덩어리마다의 씨앗은 텍스처 좌표 칸에(이 면들은 흰 텍스처라 그 칸이 비어 있다).
            c.rgb = grained(c.rgb, wp.xyz, normalize(wn), wp.w, uv * 7.0);
        }
        #endif
        if (wsurf.z > 0.0) {
            // 물가까지의 부호 있는 거리(m) — 굽는 쪽(`scenery::water_cell`)이 정점에 곧은 값으로 실었다(둑 −0.35 … 깊은 곳 1.5).
            // 물가는 칸의 변이 아니라 이 값이 0을 지나는 자리다(0354).
            float d = clamp((wsurf.z - 0.25) / 0.7, 0.0, 1.0) * 1.85 - 0.35;
            if (d < 0.0) {
                // 젖은 둑: 물가 밖의 밑바닥을 어둡게 적신다 — 물가에서 멀수록 마른다.
                float damp = clamp(1.0 + d / 0.35, 0.0, 1.0);
                gl_FragColor = vec4(c.rgb * 0.1, 0.55 * damp * damp);
                return;
            }
            float lin = clamp(d / 1.5, 0.0, 1.0);
            float k = lin * lin * (3.0 - 2.0 * lin);
            float e = ripple(wsurf.xy, uv, wsurf.w);
            float blot = texture2D(Ripple, fract(wsurf.xy * 0.07 + vec2(wsurf.w * 0.004, 0.0))).g;
            // 그물: 가는 선(군데군데 옅어진다) + 선 둘레의 옅은 번짐. 얕은 곳에서 더 또렷하다(바닥에 닿은 빛). 칸의 속은 조금 가라앉는다.
            float brk = smoothstep(0.22, 0.62, blot);
            float line = 1.0 - clamp((e - 0.015) / (0.05 + 0.10 * brk), 0.0, 1.0);
            line = line * line * brk;
            float soft = 1.0 - clamp(e / 0.45, 0.0, 1.0);
            float amp = 0.55 + 0.45 * (1.0 - k);
            c.rgb += vec3(0.16, 0.22, 0.24) * ((line * 0.8 + soft * 0.16) * amp);
            c.rgb -= vec3(0.03, 0.04, 0.04) * clamp((e - 0.5) * 1.5, 0.0, 1.0);
            // 물가의 선: 둑에 붙은 흰 선 하나 + 조금 안쪽에서 밀려왔다 물러나는 선 하나(군데군데 끊긴다).
            float edge = clamp(1.0 - d / 0.05, 0.0, 1.0);
            float at = 0.16 + 0.09 * sin(wsurf.w * 0.8 + wsurf.x * 0.7 + wsurf.y * 0.5);
            float lap = clamp(1.0 - abs(d - at) / 0.035, 0.0, 1.0) * step(0.42, blot);
            float foam = clamp(edge + lap * 0.8, 0.0, 1.0) * 0.75;
            // 물에 선 몸 둘레의 고리(0324): 발목에 붙은 선 하나 + 번갈아 퍼져 사라지는 고리 둘 — 몸이 물 **위**가 아니라 **안**에 있다.
            if (Wader.z > 0.0) {
                float r = distance(wsurf.xy, Wader.xy);
                float ph = fract(wsurf.w * 0.45);
                float ph2 = fract(ph + 0.5);
                float ring = clamp(1.0 - abs(r - 0.25) / 0.03, 0.0, 1.0) * 0.7
                    + clamp(1.0 - abs(r - 0.28 - 0.55 * ph) / 0.03, 0.0, 1.0) * (1.0 - ph)
                    + clamp(1.0 - abs(r - 0.28 - 0.55 * ph2) / 0.03, 0.0, 1.0) * (1.0 - ph2);
                foam = max(foam, clamp(ring, 0.0, 1.0) * 0.8 * Wader.z);
            }
            c.rgb = mix(c.rgb, c.rgb * 2.3 + 0.06, foam);
            c.a = mix(c.a, 0.96, foam);
            if (Eye.w > 0.0) {
                // 불빛은 그물의 선과 그 번짐으로 받고, 겹쳐도 타지 않게 눌러 담는다.
                float wide = clamp(line + soft * 0.7, 0.0, 1.0);
                float g = e * 2.0 - 1.0;
                vec3 p = vec3(wsurf.x, wp.y, wsurf.y);
                vec3 l = vec3(0.0);
                if (Lamp0.w > 0.0) {
                    l += glint(p, Lamp0, Tint0.rgb, wide, g);
                }
                if (Lamp1.w > 0.0) {
                    l += glint(p, Lamp1, Tint1.rgb, wide, g);
                }
                c.rgb += min(l * Eye.w, vec3(0.45));
            }
        }
        gl_FragColor = c;
    }"#
);

/// 지형 재질(0142): 기본 재질과 같되 꼭짓점을 바람으로 민다(풀 끝·잎 무더기·불꽃 — `scenery::sway`가 실은 몫). 못 만들면 없음(바람 없이).
pub(super) fn wind_material() -> Option<Material> {
    load_material(
        ShaderSource::Glsl {
            vertex: WIND_VS,
            fragment: WIND_FS,
        },
        MaterialParams {
            pipeline_params: PipelineParams {
                depth_write: true,
                depth_test: Comparison::LessOrEqual,
                color_blend: Some(miniquad::BlendState::new(
                    miniquad::Equation::Add,
                    miniquad::BlendFactor::Value(miniquad::BlendValue::SourceAlpha),
                    miniquad::BlendFactor::OneMinusValue(miniquad::BlendValue::SourceAlpha),
                )),
                ..Default::default()
            },
            uniforms: vec![
                UniformDesc::new("Wind", UniformType::Float4),
                UniformDesc::new("Gust", UniformType::Float4),
                UniformDesc::new("Eye", UniformType::Float4),
                UniformDesc::new("Lamp0", UniformType::Float4),
                UniformDesc::new("Lamp1", UniformType::Float4),
                UniformDesc::new("Tint0", UniformType::Float4),
                UniformDesc::new("Tint1", UniformType::Float4),
                UniformDesc::new("Wader", UniformType::Float4),
                UniformDesc::new("GrainK", UniformType::Float4),
                UniformDesc::new("Moon", UniformType::Float4),
            ],
            textures: vec!["Ripple".to_string(), "Grain".to_string()],
        },
    )
    .map_err(|e| {
        warn!("wind material: {e:?}");
    })
    .ok()
}

/// 가린 기둥의 면 진하기(0 = 안 보임). 윤곽선은 따로 남는다.
pub(super) const FADED: f32 = 0.08;

impl Renderer {
    /// 구운 지형(0033): 필요하면 다시 굽고, 빛 지도 바닥 → 나머지(가린 덩어리는 옅어지게 두고 건너뛴다). 돌려주는 것은 이 프레임의 빛(화로 + 갈 곳).
    pub(super) fn terrain(
        &mut self,
        run: &StageRun,
        w: &World,
        cam: &Camera,
        pts: &[Vec3],
        k: f32,
        t: &Tuning,
    ) -> Vec<Light> {
        // 툰을 켜고 끄면 지형을 다시 굽는다(빛이 정점에 구워져 있다, 0033).
        // 식생(0063)을 끄고 켜도 다시 굽는다.
        let flora = t[crate::tuning::P::RenderFlora] >= 0.5;
        // 조용한 바닥·빛 대비(0140)도 굽는 것이라 바꾸면 다시 굽는다.
        let key = run.def.map.as_ptr() as usize
            + look().toon as usize
            + 2 * flora as usize
            + 4 * look().calm as usize
            + 8 * look().key as usize
            // 돌 쌓기(0327)도 굽는 것이다.
            + 32 * look().stone as usize
            // 접촉 지우기(0328)도.
            + 64 * look().contact as usize
            // 꺼진 화로(0171)에 불이 붙으면 다시 굽는다(빛·불꽃이 정점에 구워져 있다).
            + 16 * run.level.cold.is_some() as usize;
        if self.scenery.as_ref().is_none_or(|(k, _)| *k != key) {
            let woods = if run.def.env.trees {
                run.def.env.woods
            } else {
                crate::scenery::Woods::NONE
            };
            let floor = &run.def.env.floor;
            // 굽는 빛은 그 지역의 것(0249 — 렌더가 프레임 들머리에 넣지만 굽기는 그것에 기대지 않는다).
            set_sky(run.def.env.light);
            let goal = run.level.marks_of(run.def.boss.0).next();
            let tread = crate::tread::Tread::new(&run.level, run.def.over, floor.wear, goal);
            let mut sc = Scenery::bake(&run.level, &mut self.lib, flora, woods, floor, &tread);
            // 머리 위의 뿌리는 뿌리 벽의 지역에서는 그 벽의 빛, 그 밖에서는 침식의 보라.
            let root = match floor.walling {
                crate::scenery::Walling::Roots => floor.root,
                crate::scenery::Walling::Stone => crate::flora::ROOT,
            };
            sc.over = crate::overhead::bake(
                &run.level,
                run.def.over,
                woods.live,
                (floor.wall, root),
                &sc.lights,
            );
            self.scenery = Some((key, sc));
        }
        // 물에 비친 불빛(0322): 가까운 불 둘을 수면이 월드에서 읽는다 — 세기 0이면 싣지 않는다.
        let mut water = post::water_lights(
            &self.scenery.as_ref().unwrap().1.lights,
            cam.view.look,
            cam.view.pos,
            t[crate::tuning::P::RenderWaterLight],
        );
        water[post::WADER] = post::wader(w.ground.as_ref(), w.player.prev.lerp(w.player.pos, k));
        let sc = &mut self.scenery.as_mut().unwrap().1;
        // 그늘에 선 배우는 달빛을 덜 받는다(0140) — 구운 그림자와 같은 가림 지도.
        set_actor_shade(look().key.then(|| sc.occ.clone()));
        draw_plane(
            Vec3::Y * sc.void_y,
            vec2(sc.extent, sc.extent),
            None,
            self.backdrop.env.fog_deep,
        );
        let boxes: Vec<Aabb> = sc.pieces.iter().filter_map(|p| p.aabb).collect();
        let hidden = crate::camera::occluders(pts, cam.view.pos, &boxes);
        // 빛 지도 바닥(0044)은 캐릭터 그림자 가림판을 읽는 재질로(0045). 가림판이 없으면 기본 재질 그대로.
        // 번짐(0331)은 상자 빛으로 찍은 가림판에서만 읽는다(옛 정사영의 깊이 칸은 높이가 아니다).
        let soft_k = if self.shadow_boxed {
            self.shadow_soft_k
        } else {
            0.0
        };
        let floor = match (&self.floor_mat, &self.shadow_rt, self.light_vp) {
            (Some(m), Some(rt), Some(vp)) => {
                m.set_uniform("LightVP", vp);
                m.set_uniform("Shade", floor_shade());
                m.set_uniform("Soft", soft_k);
                m.set_texture("ShadowMask", rt.texture.clone());
                if let Some(soft) = &self.shadow_soft {
                    m.set_texture("ShadowSoft", soft.texture.clone());
                }
                // 결(0328): 바닥도 지형 재질과 같은 눈 · 불 · 달로 읽는다.
                for (name, v) in ["Eye", "Lamp0", "Lamp1"].into_iter().zip(water) {
                    m.set_uniform(name, v);
                }
                m.set_uniform("GrainK", self.grain_uniform);
                m.set_uniform("Moon", self.moon_uniform);
                if let Some(g) = &self.grain_tex {
                    m.set_texture("Grain", g.clone());
                }
                Some(m)
            }
            _ => None,
        };
        if let Some(m) = floor {
            gl_use_material(m);
        }
        // 상주 지형(0186): 움직이지 않는 덩어리는 GPU에 올려 둔 버퍼로(바닥 + 가리지 않는 덩어리), 나머지만 배치로.
        let resident = t[crate::tuning::P::RenderResident] >= 0.5 && self.resident.ready();
        self.resident.active = resident;
        if resident {
            self.resident.sync(key, sc);
            if floor.is_some() {
                gl_use_default_material();
            }
            let mask = self
                .shadow_rt
                .as_ref()
                .zip(self.shadow_soft.as_ref())
                .map(|(rt, soft)| (&rt.texture, &soft.texture));
            self.resident.draw_floor(
                &self.frustum,
                self.light_vp,
                mask,
                (floor_shade(), soft_k),
                &water,
                resident::Grain {
                    tex: self.grain_tex.as_ref(),
                    k: self.grain_uniform,
                    moon: self.moon_uniform,
                },
            );
        } else {
            for (p, (lo, hi)) in sc.pieces.iter().zip(&sc.bounds) {
                if p.lightmap && self.frustum.aabb(*lo, *hi) {
                    self.batch.raw(&p.verts, &p.idx, p.tex.as_ref(), 1.0);
                }
            }
        }
        self.batch.send();
        if floor.is_some() {
            gl_use_default_material();
        }
        // 가린 덩어리는 옅게(0091) — 그리기 전에 다 셈한다: 상주 묶음은 "덩어리가 다 불투명한가"를 보고 버퍼로 그리고(0355),
        // 옅어진 덩어리가 섞인 묶음의 불투명한 덩어리만 아래에서 배치로(`spill`).
        let mut bi = 0;
        for p in sc.pieces.iter_mut() {
            if p.lightmap {
                continue;
            }
            let want = match p.aabb {
                Some(_) => {
                    let h = hidden.contains(&bi);
                    bi += 1;
                    if h {
                        FADED
                    } else {
                        1.0
                    }
                }
                None => 1.0,
            };
            p.fade += (want - p.fade) * k;
        }
        // 머리 위의 것(0398): 시점의 몫 + 가림.
        let quarter = crate::overhead::quarter_share(cam.view.pos, cam.view.look);
        let over: Vec<Aabb> = sc.over.iter().filter_map(|b| b.piece.aabb).collect();
        let hides = crate::camera::occluders(pts, cam.view.pos, &over);
        for (i, b) in sc.over.iter_mut().enumerate() {
            let want = crate::overhead::want(quarter, b.ghost(), hides.contains(&i), FADED);
            b.piece.fade += (want - b.piece.fade) * k;
        }
        let mut spill = Vec::new();
        if resident {
            self.resident
                .pick_fading(&self.frustum, |i| sc.pieces[i].fade >= 0.98, &mut spill);
            self.resident.draw_still(
                &self.frustum,
                self.wind_uniform,
                self.gust_uniform,
                &water,
                self.ripple_tex.as_ref(),
                resident::Grain {
                    tex: self.grain_tex.as_ref(),
                    k: self.grain_uniform,
                    moon: self.moon_uniform,
                },
            );
        }
        // 바람(0142): 풀 끝·잎·불꽃이 흔들린다 — 그 몫이 실린 정점만 움직이고 나머지 지형은 그대로.
        if let Some(m) = &self.wind_mat {
            m.set_uniform("Wind", self.wind_uniform);
            m.set_uniform("Gust", self.gust_uniform);
            if let Some(r) = &self.ripple_tex {
                m.set_texture("Ripple", r.clone());
            }
            if let Some(g) = &self.grain_tex {
                m.set_texture("Grain", g.clone());
            }
            m.set_uniform("GrainK", self.grain_uniform);
            m.set_uniform("Moon", self.moon_uniform);
            for (name, v) in ["Eye", "Lamp0", "Lamp1", "Tint0", "Tint1", "Wader"]
                .into_iter()
                .zip(water)
            {
                m.set_uniform(name, v);
            }
            gl_use_material(m);
        }
        let view = self.frustum;
        if resident {
            for &i in &spill {
                let (p, (lo, hi)) = (&sc.pieces[i], sc.bounds[i]);
                if p.fade >= 0.98 && view.aabb(lo, hi) {
                    self.batch.raw(&p.verts, &p.idx, p.tex.as_ref(), 1.0);
                }
            }
        } else {
            for (p, (lo, hi)) in sc.pieces.iter().zip(&sc.bounds) {
                if !p.lightmap && p.fade >= 0.98 && view.aabb(*lo, *hi) {
                    self.batch.raw(&p.verts, &p.idx, p.tex.as_ref(), 1.0);
                }
            }
        }
        for b in &sc.over {
            let (p, a) = (&b.piece, b.piece.aabb.unwrap());
            if p.fade >= 0.98 && view.aabb(a.min, a.max) {
                self.batch.raw(&p.verts, &p.idx, p.tex.as_ref(), 1.0);
            }
        }
        self.batch.send();
        if self.wind_mat.is_some() {
            gl_use_default_material();
        }
        let mut lights = sc.lights.clone();
        // 갈 곳(0060 W1)에 호박색 빛 — 곁의 모델이 같이 물든다("호박색 불빛 = 갈 길").
        if let Some(g) = run.goal() {
            let pulse = 0.85 + 0.15 * (w.time * GUIDE_PULSE).sin_d();
            lights.push(Light {
                pos: g + Vec3::Y * 1.5,
                color: Color::new(
                    GUIDE_COLOR.r * pulse,
                    GUIDE_COLOR.g * pulse,
                    GUIDE_COLOR.b * pulse,
                    1.0,
                ),
                radius: GUIDE_LIGHT_R,
                shaft: false,
            });
        }
        lights
    }

    /// 바닥 안개와 떠다니는 것 — 입자 · 빛줄기보다 먼저.
    pub(super) fn fog_and_motes(&mut self, w: &World, t: &Tuning, cam_right: Vec3, cam_up: Vec3) {
        let sc = &self.scenery.as_ref().unwrap().1;
        // 높이 안개(0063 E1): 걷는 땅 아래만 — 카메라가 보는 곳(플레이어) 둘레.
        let _p = crate::prof::span("fog·motes");
        if t[crate::tuning::P::RenderFog] >= 0.5 {
            self.backdrop.fog(
                &mut self.batch,
                w.player.pos,
                sc.walk_min,
                sc.void_y,
                w.time,
            );
        }
        // 떠다니는 것(0063 E4): 반딧불·달빛 먼지 — 카메라를 보는 작은 판.
        if t[crate::tuning::P::RenderMotes] >= 0.5 {
            self.backdrop.motes(
                &mut self.batch,
                w.player.pos,
                cam_right,
                cam_up,
                w.time,
                w.ground.as_ref(),
            );
        }
    }

    /// 옅어진 문·지형 덩어리(면은 거의 투명하게). 입자 · 빛줄기 뒤, 맨 나중에(0399): 거의 투명해진 벽도 깊이는 남겨, 먼저 그리면
    /// 보이지 않는 벽의 금이 빛줄기를 잘랐다.
    pub(super) fn faded_terrain(&mut self, run: &StageRun, lights: &[Light]) {
        if self.gate_fade < 0.98 {
            let a = self.gate_fade;
            self.draw_gate(run, lights, a);
        }
        let sc = &self.scenery.as_ref().unwrap().1;
        if let Some(m) = &self.wind_mat {
            gl_use_material(m);
        }
        for (p, (lo, hi)) in sc.pieces.iter().zip(&sc.bounds) {
            // 카메라가 그 안에 든 것(화로 위를 지날 때의 불꽃)은 그리지 않는다 — 안쪽 면이 화면을 덮는다(0399).
            let inside = p.fade < 0.5 && self.eye.clamp(*lo, *hi).distance(self.eye) < 0.4;
            if p.fade < 0.98 && !inside && self.frustum.aabb(*lo, *hi) {
                self.batch.raw(&p.verts, &p.idx, p.tex.as_ref(), p.fade);
            }
        }
        for b in &sc.over {
            let (p, a) = (&b.piece, b.piece.aabb.unwrap());
            if p.fade < 0.98 && p.fade > 0.02 && self.frustum.aabb(a.min, a.max) {
                self.batch.raw(&p.verts, &p.idx, p.tex.as_ref(), p.fade);
            }
        }
        self.batch.send();
        if self.wind_mat.is_some() {
            gl_use_default_material();
        }
    }
}
