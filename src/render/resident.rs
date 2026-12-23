//! 상주 지형(0186): 구운 지형 가운데 움직이지 않는 덩어리(빛 지도 바닥 + 가리지 않는 덩어리)를 GPU 버퍼에 **한 번** 올려 두고
//! 프레임마다 "그려라"만 보낸다. macroquad의 `draw_mesh`는 부를 때마다 정점을 다시 올린다(GPU에 머무는 메시가 없다, KB
//! `reference/macroquad/3d-rendering.md`) — 정원에서 프레임마다 약 30만 정점(≈ 12MB)을 색 패스·법선 패스에 두 번 복사·업로드했다.
//! macroquad는 그대로 두고 그 아래의 miniquad를 직접 부른다(`get_internal_gl`): 쌓인 macroquad 그리기를 먼저 보내고(`flush`),
//! 같은 렌더 패스·같은 투영으로 우리 파이프라인을 그린다. 셰이더는 원래 재질과 같은 원본(`WIND_VS`·`SHADOW_VERTEX`·`NORMAL_VS` …).
//! 가려지면 옅어지는 덩어리(벽·기둥 — 덩어리마다 투명도)도 상주로 둔다(0355): 묶음의 덩어리가 다 불투명한 프레임에만 버퍼로 그리고,
//! 하나라도 옅어진 묶음은 그 프레임만 불투명한 덩어리를 옛 배치로 보낸다(`pick_fading`) — 옅어진 덩어리는 늘 `faded_terrain`이 배치로.
//! 지역마다 이 덩어리가 460~780개 · 정점 8.6만~15만이라 상주 바닥보다 많았다. GL이 아닌 백엔드(Metal)는 만들지 않는다(옛 길).
use super::*;
use miniquad::{
    BlendFactor, BlendState, BlendValue, BufferId, BufferLayout, BufferSource, BufferType,
    BufferUsage, Equation, PassAction, Pipeline, ShaderMeta, ShaderSource as MqShader, TextureId,
    UniformBlockLayout, VertexAttribute, VertexFormat,
};

/// 한 번에 그리는 묶음: 같은 텍스처의 덩어리들을 u16 색인 한도 안에서 이어 붙인 것.
struct Chunk {
    vb: BufferId,
    ib: BufferId,
    n: i32,
    tex: Option<TextureId>,
    /// 묶음의 시야 거르기 상자(0258) — 덩어리 상자들을 합친 것.
    lo: Vec3,
    hi: Vec3,
    /// 묶음에 든 지형 덩어리 번호(`Scenery::pieces`의 자리) — 옅어지는 덩어리 묶음이 "다 불투명한가"를 묻는다.
    members: Vec<usize>,
}

/// 상주 묶음의 땅 칸(m, 0258): 같은 텍스처라도 이 칸이 다르면 다른 묶음 — 시야 밖 칸의 묶음은 그리지 않는다.
/// 작을수록 덜 그리지만 그리기 호출이 는다(정원 ≈ 120m 판 → 칸 100개 안팎 × 텍스처 몇).
pub(super) const CELL_M: f32 = 12.0;

/// 덩어리 상자의 가운데가 든 땅 칸.
pub(super) fn cell_of(lo: Vec3, hi: Vec3) -> (i32, i32) {
    let c = (lo + hi) * 0.5;
    ((c.x / CELL_M).floor() as i32, (c.z / CELL_M).floor() as i32)
}

struct Pipes {
    floor: Pipeline,
    wind: Pipeline,
    normal: Pipeline,
}

pub(super) struct Resident {
    /// 이 버퍼를 만든 지형의 열쇠(`Renderer::scenery`의 것과 같으면 그대로 쓴다).
    key: Option<usize>,
    floor: Vec<Chunk>,
    still: Vec<Chunk>,
    /// 가려지면 옅어지는 덩어리(0355) — 그 프레임에 다 불투명한 묶음만 그린다(`picked`).
    fading: Vec<Chunk>,
    /// 이번 프레임에 버퍼로 그릴 `fading`의 묶음 번호(`pick_fading`이 고르고, 색 패스 · 법선 패스가 같이 쓴다).
    picked: Vec<usize>,
    pipes: Option<Pipes>,
    tried: bool,
    white: Option<Texture2D>,
    /// 올려 둔 정점 수(개발 줄).
    pub verts: usize,
    /// 이 프레임에 상주 지형으로 그렸나(법선 패스가 같이 그린다) — 프레임 들머리에 끈다.
    pub active: bool,
}

/// 늘 그리는 상주 덩어리인가: 빛 지도 바닥이거나, 가림 상자가 없는(옅어지지 않는) 덩어리. 아니면 옅어지는 덩어리 묶음(`fading`, 0355).
pub(super) fn is_resident(p: &crate::scenery::Piece) -> bool {
    p.lightmap || p.aabb.is_none()
}

fn attrs() -> [VertexAttribute; 4] {
    [
        VertexAttribute::new("position", VertexFormat::Float3),
        VertexAttribute::new("texcoord", VertexFormat::Float2),
        VertexAttribute::new("color0", VertexFormat::Byte4),
        VertexAttribute::new("normal", VertexFormat::Float4),
    ]
}

fn pipeline(
    ctx: &mut dyn miniquad::RenderingBackend,
    vs: &str,
    fs: &str,
    uniforms: &[(&str, UniformType)],
    images: &[&str],
    blend: bool,
) -> Option<Pipeline> {
    let meta = ShaderMeta {
        uniforms: UniformBlockLayout {
            uniforms: uniforms
                .iter()
                .map(|(n, t)| UniformDesc::new(n, *t))
                .collect(),
        },
        images: images.iter().map(|s| s.to_string()).collect(),
    };
    let shader = ctx
        .new_shader(
            MqShader::Glsl {
                vertex: vs,
                fragment: fs,
            },
            meta,
        )
        .map_err(|e| {
            warn!("resident shader: {:?}", e);
        })
        .ok()?;
    Some(ctx.new_pipeline(
        &[BufferLayout::default()],
        &attrs(),
        shader,
        miniquad::PipelineParams {
            depth_write: true,
            depth_test: miniquad::Comparison::LessOrEqual,
            color_blend: blend.then(|| {
                BlendState::new(
                    Equation::Add,
                    BlendFactor::Value(BlendValue::SourceAlpha),
                    BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                )
            }),
            ..Default::default()
        },
    ))
}

/// 결(0328)을 그리는 데 드는 것: 텍스처 · 세기(`GrainK`) · 달(`Moon`).
#[derive(Clone, Copy)]
pub(super) struct Grain<'a> {
    pub tex: Option<&'a Texture2D>,
    pub k: Vec4,
    pub moon: Vec4,
}

fn mat(m: Mat4) -> [f32; 16] {
    m.to_cols_array()
}

impl Resident {
    pub(super) fn new() -> Resident {
        Resident {
            key: None,
            floor: Vec::new(),
            still: Vec::new(),
            fading: Vec::new(),
            picked: Vec::new(),
            pipes: None,
            tried: false,
            white: None,
            verts: 0,
            active: false,
        }
    }

    /// 쓸 수 있나(GL에서 파이프라인 셋을 만들었나) — 처음 부를 때 한 번 만들어 본다.
    pub(super) fn ready(&mut self) -> bool {
        if !self.tried {
            self.tried = true;
            let ctx = unsafe { get_internal_gl().quad_context };
            if ctx.info().backend == miniquad::Backend::OpenGl {
                use UniformType::{Float1, Float4, Mat4 as M4};
                let floor = pipeline(
                    ctx,
                    super::shadow::SHADOW_VERTEX,
                    super::shadow::FLOOR_FRAGMENT,
                    &[
                        ("Projection", M4),
                        ("Model", M4),
                        ("LightVP", M4),
                        ("Shade", Float1),
                        ("Soft", Float1),
                        ("Eye", Float4),
                        ("Lamp0", Float4),
                        ("Lamp1", Float4),
                        ("GrainK", Float4),
                        ("Moon", Float4),
                    ],
                    &["Texture", "ShadowMask", "Grain", "ShadowSoft"],
                    false,
                );
                let wind = pipeline(
                    ctx,
                    WIND_VS,
                    WIND_FS,
                    &[
                        ("Projection", M4),
                        ("Model", M4),
                        ("Wind", Float4),
                        ("Gust", Float4),
                        ("Eye", Float4),
                        ("Lamp0", Float4),
                        ("Lamp1", Float4),
                        ("Tint0", Float4),
                        ("Tint1", Float4),
                        ("Wader", Float4),
                        ("GrainK", Float4),
                        ("Moon", Float4),
                    ],
                    &["Texture", "Ripple", "Grain"],
                    true,
                );
                let normal = pipeline(
                    ctx,
                    super::post::NORMAL_VS,
                    super::post::NORMAL_FS,
                    &[
                        ("Projection", M4),
                        ("Model", M4),
                        ("View", M4),
                        ("Wind", Float4),
                        ("Gust", Float4),
                    ],
                    &[],
                    false,
                );
                if let (Some(floor), Some(wind), Some(normal)) = (floor, wind, normal) {
                    self.pipes = Some(Pipes {
                        floor,
                        wind,
                        normal,
                    });
                    self.white = Some(Texture2D::from_rgba8(1, 1, &[255, 255, 255, 255]));
                }
            }
        }
        self.pipes.is_some()
    }

    /// 지형이 바뀌었으면(열쇠) 버퍼를 지우고 새로 올린다.
    pub(super) fn sync(&mut self, key: usize, sc: &Scenery) {
        if self.key == Some(key) {
            return;
        }
        let ctx = unsafe { get_internal_gl().quad_context };
        self.picked.clear();
        for c in self
            .floor
            .drain(..)
            .chain(self.still.drain(..))
            .chain(self.fading.drain(..))
        {
            ctx.delete_buffer(c.vb);
            ctx.delete_buffer(c.ib);
        }
        self.key = Some(key);
        self.verts = 0;
        let pick = |keep: &dyn Fn(&crate::scenery::Piece) -> bool| -> Vec<Placed> {
            sc.pieces
                .iter()
                .zip(sc.bounds.iter().copied())
                .enumerate()
                .filter(|(_, (p, _))| keep(p))
                .map(|(i, (p, b))| (i, p, b))
                .collect()
        };
        let floor = pick(&|p| p.lightmap);
        let still = pick(&|p| !p.lightmap && is_resident(p));
        let fading = pick(&|p| !is_resident(p));
        self.floor = chunks(ctx, &floor, &mut self.verts);
        self.still = chunks(ctx, &still, &mut self.verts);
        self.fading = chunks(ctx, &fading, &mut self.verts);
    }

    /// 옅어지는 덩어리 묶음 가운데 이번 프레임에 버퍼로 그릴 것을 고른다(0355): 시야 안이고 덩어리가 다 불투명(`opaque`)한 묶음.
    /// 시야 안인데 옅어진 덩어리가 섞인 묶음은 그 덩어리 번호를 모두 `spill`에 — 부르는 쪽이 불투명한 것만 배치로 보낸다.
    pub(super) fn pick_fading(
        &mut self,
        view: &Frustum,
        opaque: impl Fn(usize) -> bool,
        spill: &mut Vec<usize>,
    ) {
        self.picked.clear();
        for (ci, c) in self.fading.iter().enumerate() {
            if !view.aabb(c.lo, c.hi) {
                continue;
            }
            if c.members.iter().all(|&i| opaque(i)) {
                self.picked.push(ci);
            } else {
                spill.extend_from_slice(&c.members);
            }
        }
    }

    /// 이번 프레임에 그릴 옅어지는 덩어리 묶음(`pick_fading`이 고른 것).
    fn picked(&self) -> impl Iterator<Item = &Chunk> + '_ {
        self.picked.iter().map(|&i| &self.fading[i])
    }

    /// 빛 지도 바닥: 캐릭터 그림자 가림판을 읽는다(없으면 그늘 0 — 원래의 기본 재질과 같은 색).
    pub(super) fn draw_floor(
        &self,
        view: &Frustum,
        light_vp: Option<Mat4>,
        mask: Option<(&Texture2D, &Texture2D)>,
        (shade, soft): (f32, f32),
        water: &post::WaterLights,
        grain: Grain,
    ) {
        let (Some(p), Some(white)) = (&self.pipes, &self.white) else {
            return;
        };
        let lv = light_vp.unwrap_or(Mat4::IDENTITY);
        let (shade, soft) = if light_vp.is_some() && mask.is_some() {
            (shade, soft)
        } else {
            (0.0, 0.0)
        };
        // 또렷한 가림판 · 번진 가림판(0331).
        let (mask, soft_tex) = mask.unwrap_or((white, white));
        let (mask, soft_tex) = (mask.raw_miniquad_id(), soft_tex.raw_miniquad_id());
        // 결(0328): 텍스처가 없으면 흰 칸 + 세기 0(결 없이).
        let (gtex, gk) = match grain.tex {
            Some(t) => (t.raw_miniquad_id(), grain.k),
            None => (white.raw_miniquad_id(), Vec4::ZERO),
        };
        self.draw(
            view,
            &p.floor,
            self.floor.iter(),
            &[mask, gtex, soft_tex],
            |proj| {
                let mut u = Vec::with_capacity(70);
                u.extend(mat(proj));
                u.extend(mat(Mat4::IDENTITY));
                u.extend(mat(lv));
                u.push(shade);
                u.push(soft);
                // 눈 · 가까운 불 둘(`WaterLights`의 앞 세 칸).
                for v in &water[..3] {
                    u.extend(v.to_array());
                }
                u.extend(gk.to_array());
                u.extend(grain.moon.to_array());
                u
            },
        );
    }

    /// 가리지 않는 덩어리 + 이번 프레임에 다 불투명한 옅어지는 덩어리 묶음(0355): 바람 재질(풀 끝·잎·불꽃이 흔들린다).
    /// `water` = 수면이 읽는 불빛(0322 — `post::water_lights`).
    pub(super) fn draw_still(
        &self,
        view: &Frustum,
        wind: Vec4,
        gust: Vec4,
        water: &post::WaterLights,
        ripple: Option<&Texture2D>,
        grain: Grain,
    ) {
        let (Some(p), Some(white)) = (&self.pipes, &self.white) else {
            return;
        };
        // 물 그물(0324): 없으면 흰 칸(그물의 선이 어디에도 없다).
        let ripple = ripple.unwrap_or(white).raw_miniquad_id();
        let (gtex, gk) = match grain.tex {
            Some(t) => (t.raw_miniquad_id(), grain.k),
            None => (white.raw_miniquad_id(), Vec4::ZERO),
        };
        let list = self.still.iter().chain(self.picked());
        self.draw(view, &p.wind, list, &[ripple, gtex], |proj| {
            let mut u = Vec::with_capacity(68);
            u.extend(mat(proj));
            u.extend(mat(Mat4::IDENTITY));
            u.extend(wind.to_array());
            u.extend(gust.to_array());
            for v in water {
                u.extend(v.to_array());
            }
            u.extend(gk.to_array());
            u.extend(grain.moon.to_array());
            u
        });
    }

    /// 법선 패스(0061): 상주한 것 모두를 법선·깊이 타깃에.
    pub(super) fn draw_normals(&self, sees: &Frustum, view: Mat4, wind: Vec4, gust: Vec4) {
        let Some(p) = &self.pipes else { return };
        let u = |proj: Mat4| {
            let mut u = Vec::with_capacity(56);
            u.extend(mat(proj));
            u.extend(mat(Mat4::IDENTITY));
            u.extend(mat(view));
            u.extend(wind.to_array());
            u.extend(gust.to_array());
            u
        };
        let list = self
            .floor
            .iter()
            .chain(self.still.iter())
            .chain(self.picked());
        self.draw(sees, &p.normal, list, &[], u);
    }

    /// 쌓인 macroquad 그리기를 먼저 보내고, 지금 카메라의 렌더 패스·투영으로 묶음들을 그린다.
    fn draw<'a>(
        &self,
        view: &Frustum,
        pipe: &Pipeline,
        list: impl IntoIterator<Item = &'a Chunk>,
        extra: &[TextureId],
        uniforms: impl Fn(Mat4) -> Vec<f32>,
    ) {
        let mut list = list.into_iter().peekable();
        if list.peek().is_none() {
            return;
        }
        let Some(white) = &self.white else { return };
        let mut gl = unsafe { get_internal_gl() };
        gl.flush();
        let proj = gl.quad_gl.get_projection_matrix();
        let pass = gl.quad_gl.get_active_render_pass();
        let ctx = gl.quad_context;
        let (w, h) = match pass {
            Some(rp) => {
                let t = ctx.render_pass_texture(rp);
                ctx.texture_size(t)
            }
            None => {
                let (w, h) = miniquad::window::screen_size();
                (w as u32, h as u32)
            }
        };
        ctx.begin_pass(pass, PassAction::Nothing);
        ctx.apply_pipeline(pipe);
        ctx.apply_viewport(0, 0, w as i32, h as i32);
        ctx.apply_scissor_rect(0, 0, w as i32, h as i32);
        let data = uniforms(proj);
        let white = white.raw_miniquad_id();
        // 묶음은 한 벌만 만들어 칸을 바꿔 쓴다 — 묶음마다 배열 둘을 새로 만들었다(0355).
        let mut bind: Option<miniquad::Bindings> = None;
        for c in list.filter(|c| view.aabb(c.lo, c.hi)) {
            // 이 패스의 투영·조명은 모든 묶음에 같다. 텍스처/버퍼 바인딩은 이 값들을 덮지 않는다.
            if bind.is_none() {
                ctx.apply_uniforms_from_bytes(data.as_ptr() as *const u8, data.len() * 4);
            }
            let tex = c.tex.unwrap_or(white);
            let b = bind.get_or_insert_with(|| {
                let mut images = vec![tex];
                images.extend_from_slice(extra);
                miniquad::Bindings {
                    vertex_buffers: vec![c.vb],
                    index_buffer: c.ib,
                    images,
                }
            });
            (b.vertex_buffers[0], b.index_buffer, b.images[0]) = (c.vb, c.ib, tex);
            ctx.apply_bindings(b);
            ctx.draw(0, c.n, 1);
        }
        ctx.end_render_pass();
    }
}

/// 묶음 나누기(순수): (텍스처, 정점 수) 목록 → 묶음마다 (텍스처, 덩어리 번호들). 같은 텍스처끼리만, 묶음의 정점 합은 u16 색인 한도
/// (65,535) 안 — 덩어리를 쪼개지 않는다(한 덩어리는 굽는 쪽이 이미 한도 아래로 나눴다, `Batch::raw`).
pub(super) fn plan<T: PartialEq + Copy>(pieces: &[(T, usize)]) -> Vec<(T, Vec<usize>)> {
    let mut groups: Vec<(T, Vec<usize>)> = Vec::new();
    for (i, (t, _)) in pieces.iter().enumerate() {
        match groups.iter_mut().find(|(g, _)| g == t) {
            Some((_, v)) => v.push(i),
            None => groups.push((*t, vec![i])),
        }
    }
    let mut out = Vec::new();
    for (t, list) in groups {
        let (mut cur, mut n) = (Vec::new(), 0usize);
        for i in list {
            let v = pieces[i].1;
            if n + v > u16::MAX as usize && !cur.is_empty() {
                out.push((t, std::mem::take(&mut cur)));
                n = 0;
            }
            cur.push(i);
            n += v;
        }
        if !cur.is_empty() {
            out.push((t, cur));
        }
    }
    out
}

/// 올릴 덩어리 하나: 지형 덩어리 번호 · 덩어리 · 시야 거르기 상자.
type Placed<'a> = (usize, &'a crate::scenery::Piece, (Vec3, Vec3));

/// 계획대로 이어 붙여 올린다.
fn chunks(
    ctx: &mut dyn miniquad::RenderingBackend,
    pieces: &[Placed],
    count: &mut usize,
) -> Vec<Chunk> {
    type Key = (Option<TextureId>, (i32, i32));
    let keys: Vec<(Key, usize)> = pieces
        .iter()
        .map(|(_, p, (lo, hi))| {
            (
                (
                    p.tex.as_ref().map(|t| t.raw_miniquad_id()),
                    cell_of(*lo, *hi),
                ),
                p.verts.len(),
            )
        })
        .collect();
    plan(&keys)
        .into_iter()
        .filter_map(|((tex, _), list)| {
            let (mut vs, mut is): (Vec<Vertex>, Vec<u16>) = (Vec::new(), Vec::new());
            let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
            let mut members = Vec::with_capacity(list.len());
            for i in list {
                let (at, p, (a, b)) = pieces[i];
                members.push(at);
                lo = lo.min(a);
                hi = hi.max(b);
                let base = vs.len() as u16;
                vs.extend_from_slice(&p.verts);
                is.extend(p.idx.iter().map(|&j| base + j));
            }
            if is.is_empty() {
                return None;
            }
            *count += vs.len();
            Some(Chunk {
                vb: ctx.new_buffer(
                    BufferType::VertexBuffer,
                    BufferUsage::Immutable,
                    BufferSource::slice(&vs[..]),
                ),
                ib: ctx.new_buffer(
                    BufferType::IndexBuffer,
                    BufferUsage::Immutable,
                    BufferSource::slice(&is[..]),
                ),
                n: is.len() as i32,
                tex,
                lo,
                hi,
                members,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::plan;

    /// 0186: 묶음은 같은 텍스처끼리, 정점 합이 u16 한도 안, 덩어리는 모두 정확히 한 번 — 순서는 텍스처 안에서 그대로.
    #[test]
    fn chunks_group_by_texture_stay_under_the_u16_limit_and_keep_every_piece_once() {
        let pieces: Vec<(Option<u8>, usize)> = (0..300)
            .map(|i| {
                (
                    if i % 3 == 0 {
                        None
                    } else {
                        Some((i % 2) as u8)
                    },
                    900 + (i * 37) % 6000,
                )
            })
            .collect();
        let out = plan(&pieces);
        let mut seen = vec![0; pieces.len()];
        for (t, list) in &out {
            let sum: usize = list.iter().map(|&i| pieces[i].1).sum();
            assert!(sum <= u16::MAX as usize, "{sum}");
            assert!(list.iter().all(|&i| pieces[i].0 == *t));
            assert!(list.windows(2).all(|w| w[0] < w[1]));
            for &i in list {
                seen[i] += 1;
            }
        }
        assert!(seen.iter().all(|&n| n == 1));
        // 묶음 수는 정점 합을 한도로 나눈 것에 가깝다(조각이 흩어지지 않는다).
        let total: usize = pieces.iter().map(|p| p.1).sum();
        assert!(out.len() <= total / u16::MAX as usize + 6, "{}", out.len());
        // 한 덩어리가 한도와 같아도 혼자 한 묶음.
        assert_eq!(plan(&[(1u8, 65_535), (1u8, 1)]).len(), 2);
    }
}
