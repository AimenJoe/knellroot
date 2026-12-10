//! 캐릭터 그림자 가림판(0045): 지난 프레임의 배우 실루엣을 달 쪽에서 찍고, 빛 지도 바닥이 그것을 읽는다.
//! 상자 빛(0331): 가림판은 달을 마주 보는 판이 아니라 **땅에 누운 판**이다 — 달빛을 따라 땅으로 민 자리(전단 투영)로 찍는다.
use super::*;

/// 그림자 가림판(0045): 한 변 칸 수와 덮는 넓이(m). 0.125m 칸 — 바닥 빛 지도(0.25m)보다 촘촘해 캐릭터 실루엣이 읽힌다.
const SHADOW_RES: u32 = 256;
const SHADOW_SPAN: f32 = 32.0;
/// 번진 가림판(0331): 또렷한 판의 반(0.25m 칸) — 몸에서 먼 그림자(머리 · 든 무기)는 여기서 읽는다.
const SOFT_RES: u32 = 128;
/// 가림판이 높이를 싣는 눈금(0331): 깊이 칸 = (높이 − 가운데의 높이) / `BOX_DEPTH`, 초록 칸 = 그 높이를 `BOX_LOW`m 아래부터
/// `BOX_RANGE`m에 걸쳐 0..1로. 셰이더(`MASK_FRAGMENT` · `FLOOR_FRAGMENT`)의 수와 같아야 한다(시험).
pub(super) const BOX_DEPTH: f32 = 40.0;
#[cfg(test)]
pub(super) const BOX_LOW: f32 = 2.0;
#[cfg(test)]
pub(super) const BOX_RANGE: f32 = 8.0;
/// 그림자가 번지기 시작하는 · 다 번지는 높이(m — 드리운 것이 받는 면보다 이만큼 위).
#[cfg(test)]
pub(super) const SOFT_FROM: f32 = 0.35;
#[cfg(test)]
pub(super) const SOFT_FULL: f32 = 1.5;

/// 상자 빛(0331 — PoE의 box light): 월드 자리를 **빛을 따라 땅(가운데의 높이)으로 민 자리**로 옮기는 전단 투영.
/// 가림판의 칸이 땅 위에서 늘 정사각형이다(`span`m를 한 변으로) — 달을 마주 보는 정사영은 빛 쪽 축이 1/sin(고도)배 늘어나
/// 그만큼 흐렸다. 같은 빛줄기 위의 점은 높이가 달라도 같은 칸에 떨어진다(드리운 것과 받는 면이 같은 행렬을 쓴다).
/// 깊이 칸은 높이(낮은 것이 이긴다 — 발이 머리를 가린다: 받는 면에 가까운 것이 또렷함을 정한다).
pub(super) fn box_light(center: Vec3, to_light: Vec3, span: f32) -> Mat4 {
    let l = to_light.normalize();
    let (kx, kz) = (l.x / l.y, l.z / l.y);
    let s = 2.0 / span;
    // 열(col) 차례: x · y · z · 옮김.
    Mat4::from_cols(
        vec4(s, 0.0, 0.0, 0.0),
        vec4(-kx * s, -kz * s, 1.0 / BOX_DEPTH, 0.0),
        vec4(0.0, s, 0.0, 0.0),
        vec4(
            (kx * center.y - center.x) * s,
            (kz * center.y - center.z) * s,
            -center.y / BOX_DEPTH,
            1.0,
        ),
    )
}

/// 가림판을 찍는 눈: 행렬 하나(정사영 · 전단 어느 쪽이든).
struct MaskEye {
    m: Mat4,
    pass: RenderPass,
}

impl macroquad::camera::Camera for MaskEye {
    fn matrix(&self) -> Mat4 {
        self.m
    }
    fn depth_enabled(&self) -> bool {
        true
    }
    fn render_pass(&self) -> Option<RenderPass> {
        Some(self.pass.clone())
    }
    fn viewport(&self) -> Option<(i32, i32, i32, i32)> {
        None
    }
}

impl Renderer {
    /// 지난 프레임의 배우 실루엣을 달 쪽에서 가림판에 찍는다. 재질을 못 만들면(Metal 등) 끈다 — 바닥은 그림자 없이.
    /// `boxed` = 상자 빛(0331 — 연구소 `render.shadow_box`): 끄면 옛 정사영(달을 마주 보는 판 · 번짐 없음).
    pub(super) fn shadow_pass(&mut self, boxed: bool) {
        if !self.shadow_tried {
            self.shadow_tried = true;
            self.mask_mat = flat_material(MASK_FRAGMENT, &[], &[]);
            self.floor_mat = flat_material(
                FLOOR_FRAGMENT,
                &[
                    UniformDesc::new("LightVP", UniformType::Mat4),
                    UniformDesc::new("Shade", UniformType::Float1),
                    UniformDesc::new("Soft", UniformType::Float1),
                    UniformDesc::new("Eye", UniformType::Float4),
                    UniformDesc::new("Lamp0", UniformType::Float4),
                    UniformDesc::new("Lamp1", UniformType::Float4),
                    UniformDesc::new("GrainK", UniformType::Float4),
                    UniformDesc::new("Moon", UniformType::Float4),
                ],
                &["ShadowMask", "Grain", "ShadowSoft"],
            );
            if self.mask_mat.is_some() && self.floor_mat.is_some() {
                // 0242: 선형 + 바닥 셰이더의 네 점(PCF) — 0.125m 칸의 계단 대신 부드러운 가장자리.
                let target = |res: u32| {
                    let rt = render_target_ex(
                        res,
                        res,
                        RenderTargetParams {
                            sample_count: 1,
                            depth: true,
                        },
                    );
                    rt.texture.set_filter(FilterMode::Linear);
                    rt
                };
                self.shadow_rt = Some(target(SHADOW_RES));
                self.shadow_soft = Some(target(SOFT_RES));
            }
        }
        let (Some(rt), Some(soft), Some(mask)) =
            (&self.shadow_rt, &self.shadow_soft, &self.mask_mat)
        else {
            return;
        };
        let c = self.shadow_center;
        let m = if boxed {
            box_light(c, LIGHT_DIR, SHADOW_SPAN)
        } else {
            Camera3D {
                position: c + LIGHT_DIR.normalize() * 40.0,
                target: c,
                up: Vec3::Y,
                fovy: SHADOW_SPAN,
                aspect: Some(1.0),
                projection: Projection::Orthographics,
                ..Default::default()
            }
            .matrix()
        };
        // 적의 묶음 · 방랑자의 묶음(0331 — 따로: 적이 묶음을 다 채워도 방랑자의 그림자는 남는다).
        let meshes: Vec<Mesh> = [
            (&self.batch.casters, &self.batch.caster_idx),
            (&self.hero_casters.0, &self.hero_casters.1),
        ]
        .into_iter()
        .filter(|(v, _)| !v.is_empty())
        .map(|(v, i)| Mesh {
            vertices: v.clone(),
            indices: i.clone(),
            texture: None,
        })
        .collect();
        // 가림판의 초록 칸(높이)은 빛 공간의 깊이에서 선다 — 찍는 재질도 같은 행렬을 읽는다.
        mask.set_uniform("LightVP", m);
        // 또렷한 판 · 번진 판(0331 — 같은 실루엣을 반 해상도에: 흐림은 뭉개서가 아니라 **낮은 해상도에 찍어서** 얻는다).
        for t in [rt, soft] {
            set_camera(&MaskEye {
                m,
                pass: t.render_pass.clone(),
            });
            clear_background(Color::new(0.0, 0.0, 0.0, 0.0));
            gl_use_material(mask);
            for mesh in &meshes {
                draw_mesh(mesh);
            }
            gl_use_default_material();
        }
        self.light_vp = Some(m);
        self.shadow_boxed = boxed;
    }
}

/// 가림판: 빨강 = 가림, 초록 = 드리운 것의 높이(0331 — 빛 공간의 깊이 칸에서: `BOX_DEPTH` · `BOX_LOW` · `BOX_RANGE`).
pub(super) const MASK_FRAGMENT: &str = r#"#version 100
precision mediump float;
varying lowp vec4 color;
varying lowp vec2 uv;
varying mediump vec3 sp;
void main() {
    gl_FragColor = vec4(1.0, clamp((sp.z * 40.0 + 2.0) / 8.0, 0.0, 1.0), 0.0, 1.0);
}"#;

/// 바닥: 색 × 빛 지도(0044) × 캐릭터 그림자(가림판, 빛 공간 자리로 읽는다).
/// 결(0328): 돌 · 흙의 윗면에 화소 크기의 결을 입힌다 — 지형 재질과 같은 글(`grain_glsl!`). 조각 셰이더가 높은 정밀도를 못 쓰는
/// 기기에서는 월드 자리를 못 믿으니 결 없이 그린다.
pub(super) const FLOOR_FRAGMENT: &str = concat!(
    r#"#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying lowp vec4 color;
varying lowp vec2 uv;
varying mediump vec3 sp;
varying vec4 wp;
uniform sampler2D Texture;
uniform sampler2D ShadowMask;
uniform sampler2D ShadowSoft;
uniform float Shade;
uniform float Soft;
uniform vec4 Eye;
uniform vec4 Lamp0;
uniform vec4 Lamp1;
"#,
    grain_glsl!(),
    r#"void main() {
    vec4 c = color * texture2D(Texture, uv);
    #ifdef GL_FRAGMENT_PRECISION_HIGH
    if (wp.w > 4.5) {
        // 윗면만 표시돼 있다 — 평면은 늘 xz. 금을 읽는 자리는 높이로 민다(석판마다 꼭대기 높이가 다르다 — 금이 이웃 판으로 안 이어진다).
        c.rgb = grained(c.rgb, wp.xyz, vec3(0.0, 1.0, 0.0), wp.w, vec2(wp.y * 8.0, wp.y * 5.0));
    }
    #endif
    float s = 0.0;
    if (sp.x > 0.0 && sp.x < 1.0 && sp.y > 0.0 && sp.y < 1.0) {
        // 0242: 네 점 거르기(가림판 한 칸 = 1/256) — 계단 경계가 실제 그림자처럼 부드럽게.
        float d = 0.75 / 256.0;
        s = 0.25 * (texture2D(ShadowMask, sp.xy + vec2(d, d)).r + texture2D(ShadowMask, sp.xy + vec2(-d, d)).r
            + texture2D(ShadowMask, sp.xy + vec2(d, -d)).r + texture2D(ShadowMask, sp.xy + vec2(-d, -d)).r);
        if (Soft > 0.0) {
            // 0331: 드리운 것이 이 면에서 높이 떨어져 있을수록 번진 판(반 해상도 · 네 점)을 읽는다 — 발치는 또렷하고 머리는 번진다.
            float e = 1.0 / 128.0;
            vec2 f = 0.25 * (texture2D(ShadowSoft, sp.xy + vec2(e, e)).rg + texture2D(ShadowSoft, sp.xy + vec2(-e, e)).rg
                + texture2D(ShadowSoft, sp.xy + vec2(e, -e)).rg + texture2D(ShadowSoft, sp.xy + vec2(-e, -e)).rg);
            float h = f.g / max(f.r, 0.02) * 8.0 - 2.0 - sp.z * 40.0;
            s = mix(s, f.r, Soft * smoothstep(0.35, 1.5, h));
        }
    }
    gl_FragColor = vec4(c.rgb * (1.0 - Shade * s), c.a);
}"#
);

/// 두 재질이 같이 쓰는 꼭짓점 셰이더: 월드 자리를 빛 공간(`LightVP`, 없으면 단위)으로도 넘긴다.
pub(super) const SHADOW_VERTEX: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
attribute vec4 normal;
varying lowp vec4 color;
varying lowp vec2 uv;
varying mediump vec3 sp;
// 월드 자리 · 결의 종류(0328 — 법선 칸 넷째 값 − 1).
varying highp vec4 wp;
uniform mat4 Model;
uniform mat4 Projection;
uniform mat4 LightVP;
void main() {
    vec4 w = Model * vec4(position, 1.0);
    wp = vec4(w.xyz, normal.w - 1.0);
    gl_Position = Projection * w;
    color = color0 / 255.0;
    uv = texcoord;
    vec4 l = LightVP * w;
    sp = vec3(l.xy * 0.5 + 0.5, l.z);
}"#;

fn flat_material(fragment: &str, uniforms: &[UniformDesc], textures: &[&str]) -> Option<Material> {
    let mut u = uniforms.to_vec();
    if !u.iter().any(|d| d.name == "LightVP") {
        u.push(UniformDesc::new("LightVP", UniformType::Mat4));
    }
    load_material(
        ShaderSource::Glsl {
            vertex: SHADOW_VERTEX,
            fragment,
        },
        MaterialParams {
            pipeline_params: PipelineParams {
                depth_write: true,
                depth_test: Comparison::LessOrEqual,
                ..Default::default()
            },
            uniforms: u,
            textures: textures.iter().map(|t| t.to_string()).collect(),
        },
    )
    .map_err(|e| {
        warn!("shadow material: {e:?}");
    })
    .ok()
}
