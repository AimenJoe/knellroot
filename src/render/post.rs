//! 화면 셈: 렌더 타깃·내부 해상도 맞추기, 법선 패스와 화면 공간 선 둘(0061), 마무리 패스(0140), 정수 배율로 올리기, 지평선 아지랑이.
use super::*;

/// 화면 공간 선 둘(0061 t3ssel8r 풍): 불투명 기하를 한 번 더 그린 법선 타깃(rg = 화면 법선 xy, ba = 선형 깊이 16비트)과 재질 둘.
pub(super) struct EdgeFx {
    rt: RenderTarget,
    size: (u32, u32),
    normal_mat: Material,
    edge_mat: Material,
    /// 같은 셰이더의 둘째 재질(0258): 2배로 그렸을 때 마무리(번짐·톤·가장자리)만 줄인 타깃에서 — 재질의 값이 패스마다 따로다.
    grade_mat: Material,
    /// 빛나는 것의 빛(0320): 낮은 해상도 타깃 셋과 재질. 못 만들면 없이(옛 그림).
    glow: Option<GlowFx>,
}

/// 빛나는 것의 빛(0320 — Path of Exile의 화면 공간 빛에서 가져온 뼈대: 화면의 화소가 광원이고 값은 화소 수에만 비례한다).
/// `a` = 내부 해상도의 1/4(가까운 빛 — 불꽃 바로 곁), `b` = 1/16, `c` = `b`를 넓게 흐린 것(먼 빛 — 몇 m). 흐린 빛일수록 낮은
/// 해상도에서 셈한다(멀리서 온 빛에는 자리 정보가 적다). rgb = 모은 빛, a = 그 빛이 놓인 깊이(0..1 = 0..64m) — 올릴 때 화소의
/// 깊이와 견줘 먼 벽·하늘로 새는 것을 줄인다. 가림(그림자)은 없다.
pub(super) struct GlowFx {
    a: RenderTarget,
    /// `a`를 3×3으로 한 번 고른 것 — 1/4 타깃을 선형으로 키우면 작은 빛(반딧불)의 둘레가 마름모로 각진다.
    soft: RenderTarget,
    b: RenderTarget,
    c: RenderTarget,
    size: (u32, u32),
    hot_mat: Material,
    down_mat: Material,
    soft_mat: Material,
    blur_mat: Material,
}

/// 가까운 빛 타깃 한 변의 나눗수(내부 해상도 ÷ 4)와 먼 빛 타깃의 나눗수(그것을 다시 ÷ 4).
const GLOW_NEAR_DIV: u32 = 4;
const GLOW_FAR_DIV: u32 = 4;
/// 올릴 때의 값(`Glow` 유니폼의 뼈대 — 세기는 연구소 `render.glow_light`가 곱한다): 가까운 빛 · 먼 빛의 몫, 깊이 차 1m마다의
/// 줄어듦, 표면색을 얼마나 입히나(0 = 흰 빛을 더한다 · 1 = 표면의 빛깔만 밝힌다).
const GLOW_NEAR: f32 = 0.5;
const GLOW_FAR: f32 = 9.0;
const GLOW_DEPTH_FALL: f32 = 0.45;
const GLOW_TINT: f32 = 0.6;

/// 맞닿은 곳의 그늘(0329 — Path of Exile의 "가장 가까운 캐스케이드만 보면 주변광 가림"): 화소 둘레 `AO_RADIUS` m 안에서 제 면보다
/// 솟은 것이 하늘빛을 가리는 몫만큼 어둡게. `AO_BIAS` = 면과 이만큼(사인)도 안 벌어진 것은 세지 않는다(같은 면 · 낮은 턱 · 깊이의
/// 끊긴 자리), `AO_GAIN` = 가린 몫을 어둠으로 옮기는 곱, `AO_DARK` = 가장 어두워도 이만큼만(세기 1에서).
const AO_RADIUS: f32 = 0.6;
const AO_BIAS: f32 = 0.12;
const AO_GAIN: f32 = 5.0;
const AO_DARK: f32 = 0.5;

/// 셰이더의 `ao_tap`과 같은 셈(시험용): 면 위의 점 `p`(법선 `n`)에서 본 둘레의 점 `q`가 가리는 몫 — 면 위로 솟은 사인에서
/// 치우침을 빼고, 반지름 끝으로 갈수록 0.
#[cfg(test)]
pub(super) fn ao_tap(p: Vec3, n: Vec3, q: Vec3) -> f32 {
    let v = q - p;
    let l = v.length();
    (n.dot(v) / l.max(0.001) - AO_BIAS).max(0.0) * (1.0 - l / AO_RADIUS).clamp(0.0, 1.0)
}

/// 불빛 그림자(0321)가 보는 불의 수(셰이더의 `Fire0` · `Fire1`) — 화면의 가운데에 가장 세게 닿는 둘.
const FIRE_COUNT: usize = 2;
/// 빛의 흔들림: 불꽃이 일렁이면 그림자도 같이 춤춘다(가로로 ± m, 초당 열두 번으로 끊은 시계 — 바람(0142)과 같은 박자).
const FIRE_WOBBLE: f32 = 0.05;

/// 싸움의 빛(0329)이 한 프레임에 보는 수(셰이더의 `Spark0` · `Spark1`) — 카메라가 보는 곳에 가장 가까운 둘.
pub(super) const SPARK_COUNT: usize = 2;
/// 탄의 빛이 닿는 거리(m — 크기 배 1에서) · 마당의 빛이 마당 둘레 밖으로 닿는 거리 · 마당의 빛이 뜬 높이.
const SPARK_BOLT_R: f32 = 3.4;
const SPARK_FIELD_R: f32 = 2.6;
const SPARK_FIELD_Y: f32 = 0.7;
/// 빛의 세기(세기 1에서 가장 밝은 자리에 더하는 몫). 빛의 몸 둘레 0.3m는 그림자를 걷지 않는다(셰이더 — 화로는 0.7m).
const SPARK_GAIN: f32 = 0.55;

/// 싸움의 빛 하나(0329): 자리 · 빛깔 · 닿는 거리. `lit` = 이 빛을 화면에 더한다 — 따뜻한 빛(불티)은 빛나는 화소의 빛(0320)이
/// 이미 비추므로 거짓(그림자만 가린다), 차가운 빛(마법탄 · 저주탄 · 눈발)은 그 잣대에 안 걸리므로 참.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Spark {
    pub pos: Vec3,
    pub color: Vec3,
    pub radius: f32,
    pub lit: bool,
}

/// 월드에서 싸움의 빛을 모은다(0329): 날아가는 빛 덩이(마법탄 · 저주탄)와 놓인 마당(불티 · 눈발). 몸으로 그리는 탄(화살 · 손도끼 ·
/// 돌 …)과 덫 · 제자리 마당은 빛이 아니다. 그리기 밖의 순수한 셈 — 시험이 붙는다.
pub(super) fn sparks(w: &World, alpha: f32) -> Vec<Spark> {
    use crate::weapons::Look;
    use crate::world::skill_tick::FieldKind;
    let mut out = Vec::new();
    for b in &w.bolts {
        let glows = match b.def.look {
            Look::Magic | Look::Curse => true,
            Look::Bolt
            | Look::Arrow
            | Look::Axe
            | Look::Light
            | Look::Javelin
            | Look::Stone
            | Look::Knife
            | Look::Shield
            | Look::Quake
            | Look::Seed => false,
        };
        if !glows {
            continue;
        }
        let (_, glow) = super::overlays::bolt_colors(b.def.look);
        out.push(Spark {
            pos: b.prev.lerp(b.pos, alpha),
            color: vec3(glow.r, glow.g, glow.b),
            radius: SPARK_BOLT_R * b.def.scale.max(0.5),
            lit: true,
        });
    }
    for f in &w.skill_fields {
        let glows = match f.kind {
            FieldKind::Embers { .. } | FieldKind::Drift { .. } => true,
            FieldKind::Still | FieldKind::Trap { .. } => false,
        };
        if !glows {
            continue;
        }
        let frost = f.dose.0 == crate::status::Kind::Frost;
        out.push(Spark {
            pos: f.pos + Vec3::Y * SPARK_FIELD_Y,
            color: if frost {
                vec3(0.55, 0.9, 1.0)
            } else {
                vec3(1.0, 0.72, 0.32)
            },
            radius: f.radius + SPARK_FIELD_R,
            lit: frost,
        });
    }
    out
}

/// 싸움의 빛 고르기(0329): 카메라가 보는 곳 `focus`에 가장 가까운 둘을 화면 자리(uv) · 깊이(m) · 닿는 거리와 빛깔 × 세기 `k`로
/// 돌려준다(넷째가 0이면 빈 칸 · 빛깔이 0이면 그림자만). 카메라 뒤의 빛은 뺀다. 그리기 밖의 순수한 셈 — 시험이 붙는다.
pub(super) fn pick_sparks(
    sparks: &[Spark],
    focus: Vec3,
    view_proj: Mat4,
    k: f32,
) -> ([Vec4; SPARK_COUNT], [Vec4; SPARK_COUNT]) {
    let mut best = [(f32::MAX, Vec4::ZERO, Vec4::ZERO); SPARK_COUNT];
    for sp in sparks {
        let far = (sp.pos - focus).length();
        if far >= best[SPARK_COUNT - 1].0 {
            continue;
        }
        let clip = view_proj * sp.pos.extend(1.0);
        if clip.w < 0.2 {
            continue;
        }
        let uv = vec2(clip.x, clip.y) / clip.w * 0.5 + vec2(0.5, 0.5);
        let c = if sp.lit {
            sp.color * (SPARK_GAIN * k)
        } else {
            Vec3::ZERO
        };
        let mut at = SPARK_COUNT - 1;
        while at > 0 && best[at - 1].0 > far {
            best[at] = best[at - 1];
            at -= 1;
        }
        best[at] = (
            far,
            vec4(uv.x, uv.y, clip.w, sp.radius),
            c.extend(GLOW_TINT),
        );
    }
    (best.map(|b| b.1), best.map(|b| b.2))
}

/// 화면을 민다(0332 — Path of Exile의 "화면 한 장을 떠 두고 민다"): 마무리 패스는 이미 다 그린 화면 한 장을 읽으니, 읽는 자리를
/// 밀기만 하면 굴절이다. 미는 것 둘 — 퍼지는 충격파 고리 · 불 위의 아지랑이.
pub(super) const SHOCK_COUNT: usize = 2;
/// 충격파로 치는 고리: 끝 반지름이 이만큼은 되고 이만큼은 자라야 한다(작은 표시 고리 · 조여드는 고리는 공기를 밀지 않는다).
const SHOCK_MIN_R: f32 = 1.3;
const SHOCK_GROW: f32 = 0.8;
/// 충격파 띠의 반 폭(m)과 미는 거리의 눈금(m — 꼴의 꼭대기가 0.29라 가장 세게 밀 때 0.14m쯤). 눈금 / 반 폭이 1에 가까우면 띠
/// 한가운데에서 그림이 접힌다(읽는 자리가 거꾸로 간다 — 찢긴 자국으로 보였다): 0.6 언저리에 둔다.
const SHOCK_BAND: f32 = 0.8;
const SHOCK_PUSH: f32 = 0.5;
/// 아지랑이가 화면을 미는 거리(m — 내부 해상도의 화소 하나 남짓).
const HEAT_PUSH: f32 = 0.035;

/// 화면을 미는 충격파 하나(0332): 땅 위의 자리 · 지금 반지름(m) · 세기(0..1 — 막 터졌을 때 세고 퍼지며 잦아든다).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Shock {
    pub pos: Vec3,
    pub r: f32,
    pub k: f32,
}

/// 이펙트의 남는 빛에서 충격파를 모은다(0332): 크게 퍼지는 바닥 고리만 — 조여드는 고리 · 작은 고리 · 고리 아닌 꼴은 아니다.
/// `feet` = 방랑자를 따르는 빛의 자리. 그리기 밖의 순수한 셈 — 시험이 붙는다.
pub(super) fn shocks(marks: &[crate::fx::Mark], feet: Vec3) -> Vec<Shock> {
    use crate::fx::MarkKind;
    marks
        .iter()
        .filter(|m| m.live())
        .filter_map(|m| match m.kind {
            MarkKind::Ring { r0, r1 } if r1 >= SHOCK_MIN_R && r1 - r0 >= SHOCK_GROW => {
                let k = m.k();
                Some(Shock {
                    pos: if m.follow { feet } else { m.pos },
                    r: super::skill_fx::ring_radius(r0, r1, k),
                    // 첫 여덟째에 차오르고(터지는 순간 화면이 튀지 않게) 끝으로 가며 잦아든다.
                    k: (1.0 - k) * (k * 8.0).min(1.0),
                })
            }
            MarkKind::Ring { .. }
            | MarkKind::Streak { .. }
            | MarkKind::Shock { .. }
            | MarkKind::Cracks { .. }
            | MarkKind::Converge { .. }
            | MarkKind::Slash { .. }
            | MarkKind::Ripple { .. } => None,
        })
        .collect()
}

/// 충격파 고르기(0332): 세기 × 크기가 큰 둘을 화면의 타원(가운데 uv · 가로세로 반지름 uv)과 (미는 몫, 띠의 반 폭 — 반지름에 대한
/// 비) 둘로 돌려준다. `right` = 카메라의 오른쪽을 땅에 누인 쪽(단위). 땅의 원은 원근에서 타원에 가깝다 — 가로 · 세로 끝 넷을
/// 비춰 가운데와 반지름을 잡는다. 끝이 카메라 뒤로 넘어가는 고리는 뺀다. 그리기 밖의 순수한 셈 — 시험이 붙는다.
pub(super) fn pick_shocks(
    shocks: &[Shock],
    view_proj: Mat4,
    right: Vec3,
    gain: f32,
) -> ([Vec4; SHOCK_COUNT], Vec4) {
    let fwd = vec3(-right.z, 0.0, right.x);
    let mut best = [(0.0f32, Vec4::ZERO, Vec2::ZERO); SHOCK_COUNT];
    for sh in shocks {
        let score = sh.k * sh.r;
        if gain <= 0.0 || sh.r <= 0.05 || score <= best[SHOCK_COUNT - 1].0 {
            continue;
        }
        let uv = |p: Vec3| {
            let c = view_proj * p.extend(1.0);
            (c.w >= 0.2).then(|| vec2(c.x, c.y) / c.w * 0.5 + vec2(0.5, 0.5))
        };
        let (Some(a), Some(b), Some(c), Some(d)) = (
            uv(sh.pos - right * sh.r),
            uv(sh.pos + right * sh.r),
            uv(sh.pos - fwd * sh.r),
            uv(sh.pos + fwd * sh.r),
        ) else {
            continue;
        };
        let (rx, ry) = ((b.x - a.x).abs() * 0.5, (d.y - c.y).abs() * 0.5);
        if rx < 1e-4 || ry < 1e-4 {
            continue;
        }
        let ell = vec4((a.x + b.x) * 0.5, (c.y + d.y) * 0.5, rx, ry);
        let k = vec2(
            gain * sh.k * SHOCK_PUSH / sh.r,
            (SHOCK_BAND / sh.r).min(0.9),
        );
        let mut at = SHOCK_COUNT - 1;
        while at > 0 && best[at - 1].0 < score {
            best[at] = best[at - 1];
            at -= 1;
        }
        best[at] = (score, ell, k);
    }
    (
        best.map(|b| b.1),
        vec4(best[0].2.x, best[0].2.y, best[1].2.x, best[1].2.y),
    )
}

fn glow_rt(w: u32, h: u32) -> RenderTarget {
    let rt = render_target(w.max(1), h.max(1));
    rt.texture.set_filter(FilterMode::Linear);
    rt
}

impl GlowFx {
    fn fit(&mut self, size: (u32, u32)) {
        if self.size != size {
            let (w, h) = size;
            self.a = glow_rt(w, h);
            self.soft = glow_rt(w, h);
            self.b = glow_rt(w / GLOW_FAR_DIV, h / GLOW_FAR_DIV);
            self.c = glow_rt(w / GLOW_FAR_DIV, h / GLOW_FAR_DIV);
            self.size = size;
        }
    }

    /// 한 타깃을 다음 타깃으로(재질 하나, 화면을 덮는 네모 하나).
    fn pass(src: &Texture2D, dst: &RenderTarget, mat: &Material, texel: Vec2) {
        let (w, h) = (dst.texture.width(), dst.texture.height());
        set_camera(&Camera2D {
            zoom: vec2(2.0 / w, 2.0 / h),
            target: vec2(w * 0.5, h * 0.5),
            render_target: Some(dst.clone()),
            ..Default::default()
        });
        mat.set_uniform("Texel", texel);
        gl_use_material(mat);
        draw_texture_ex(
            src,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(w, h)),
                ..Default::default()
            },
        );
        gl_use_default_material();
    }

    /// 색 타깃에서 빛나는 화소를 모아 세 타깃을 채운다. `k` = 색 타깃이 내부 해상도의 몇 배인가(2배로 그리면 2).
    fn gather(&self, color: &Texture2D, normals: &Texture2D, k: u32) {
        let (cw, ch) = (color.width(), color.height());
        // 네 번 읽기가 4×4 칸을 덮게: 선형 거르기로 칸 가운데에서 ±1 화소(2배 타깃이면 ±2).
        color.set_filter(FilterMode::Linear);
        self.hot_mat.set_texture("Normals", normals.clone());
        Self::pass(
            color,
            &self.a,
            &self.hot_mat,
            vec2(k as f32 / cw, k as f32 / ch),
        );
        color.set_filter(FilterMode::Nearest);
        let (aw, ah) = (self.a.texture.width(), self.a.texture.height());
        Self::pass(
            &self.a.texture,
            &self.soft,
            &self.soft_mat,
            vec2(1.0 / aw, 1.0 / ah),
        );
        Self::pass(
            &self.a.texture,
            &self.b,
            &self.down_mat,
            vec2(1.0 / aw, 1.0 / ah),
        );
        let (bw, bh) = (self.b.texture.width(), self.b.texture.height());
        Self::pass(
            &self.b.texture,
            &self.c,
            &self.blur_mat,
            vec2(1.0 / bw, 1.0 / bh),
        );
        set_default_camera();
    }
}

/// 작은 렌더 타깃을 화면 `dest`에(뒤집어서 — 렌더 타깃은 위아래가 바뀌어 나온다).
pub(super) fn blit(rt: &RenderTarget, dest: Rect) {
    draw_texture_ex(
        &rt.texture,
        dest.x,
        dest.y,
        WHITE,
        DrawTextureParams {
            dest_size: Some(vec2(dest.w, dest.h)),
            flip_y: true,
            ..Default::default()
        },
    );
}

/// 깊이 버퍼가 붙은 렌더 타깃(0033).
pub(super) fn make_rt(w: u32, h: u32) -> RenderTarget {
    // 깊이 버퍼를 붙인다(0033): `render_target`의 기본값은 깊이 없음이라, `Camera3D`가 깊이 시험을 켜도 붙은 버퍼가 없어
    // 그린 순서로만 덮였다 — 모델 부위 상자끼리도. 외곽선(키운 뒷면)도 깊이가 있어야 몸 뒤로 숨는다.
    let rt = render_target_ex(
        w,
        h,
        RenderTargetParams {
            depth: true,
            ..Default::default()
        },
    );
    rt.texture.set_filter(FilterMode::Nearest);
    rt
}

pub(super) fn make_post(w: u32, h: u32) -> RenderTarget {
    let rt = render_target(w, h);
    rt.texture.set_filter(FilterMode::Nearest);
    rt
}

/// 화면(물리 px)에 맞춘 내부 해상도와 정수 배율(0046): 배율은 높이가 `INTERNAL_H`에 가장 가깝게(반올림) 고르고,
/// 내부 해상도는 그 배율로 화면을 채우는 크기 — 픽셀은 늘 정수배로 고르고 검은 테두리는 배율보다 작다.
/// 폭은 높이의 4:3~21:9 사이로 묶는다(세로 폰·아주 넓은 창은 나머지가 테두리). 세로 시야각은 그대로라 넓은 화면은 옆을 더 본다.
#[cfg(test)]
pub fn fit_internal(sw: f32, sh: f32) -> (u32, u32, u32) {
    fit_internal_rows(sw, sh, INTERNAL_H as f32, true, false)
}

/// `fit_internal`을 줄 수 `rows`에 맞춰(0190 — 연구소 `render.rows`).
///
/// `lift`(0335 — 연구소 `render.rows_lift`): 배율이 1로 떨어지는 화면이라도 **고른 줄 수의 2/3는 지킬 수 있으면 배율 2**로 올린다
/// (540줄을 고른 720줄 화면 → 360줄 × 2, 800줄 → 400줄 × 2). 배율 1은 화면의 화소를 그대로 다 그리는 길이라 고른 줄 수보다 촘촘하고
/// (720줄), 2배로 그려 줄이기도 꺼져(0191) 그림의 결이 큰 화면과 달랐다 — 마무리 패스가 도는 화소도 1080줄 화면(960×540)보다 많았다.
/// 2/3 아래로 떨어질 화면(540줄에서 719줄 아래)은 그대로 배율 1이다.
///
/// `coarse`(0336 — 화질 지킴이의 마지막 걸음): 배율을 하나 더 올린다(도트가 한 배 굵어진다 — 1080줄 화면 540줄 → 360줄, 720줄 화면
/// 360줄 → 240줄). 고른 줄 수의 2/5 아래로 떨어질 화면은 그대로 둔다(540줄에서 216줄 — 그 아래는 몸이 읽히지 않는다).
pub fn fit_internal_rows(sw: f32, sh: f32, rows: f32, lift: bool, coarse: bool) -> (u32, u32, u32) {
    let rows = rows.max(90.0);
    let by_h = (sh / rows).round();
    let by_w = (sw / (rows * 4.0 / 3.0)).floor();
    let mut s = by_h.min(by_w).max(1.0) as u32;
    // 높이 / 2 ≥ 줄 수 × 2/3, 폭 / 2 ≥ 그 4:3 — 나눗셈 없이 견준다(720 × 3 = 540 × 4가 반올림에 걸리지 않게).
    if lift && s == 1 && sh * 3.0 >= rows * 4.0 && sw * 9.0 >= rows * 16.0 {
        s = 2;
    }
    // 높이 / (배율 + 1) ≥ 줄 수 × 2/5, 폭도 그 4:3 — 나눗셈 없이.
    let up = (s + 1) as f32;
    if coarse && sh * 5.0 >= rows * 2.0 * up && sw * 15.0 >= rows * 8.0 * up {
        s += 1;
    }
    let mut w = ((sw / s as f32).floor() as u32).max(1);
    let mut h = ((sh / s as f32).floor() as u32).max(1);
    w = w.min(h * 21 / 9).max(1);
    h = h.min(w * 3 / 4).max(1);
    (w, h, s)
}

impl Renderer {
    /// 법선 패스(0061): 모은 불투명 기하를 같은 카메라로 법선 타깃에 다시 그린다. 재질을 못 만들면 거짓(선 없이).
    pub(super) fn normal_pass(&mut self, c3: &Camera3D, size: (u32, u32)) -> bool {
        if !self.edge_tried {
            self.edge_tried = true;
            self.edge = edge_fx(size);
        }
        let Some(fx) = &mut self.edge else {
            self.batch.drop_recorded();
            return false;
        };
        if fx.size != size {
            fx.rt = edge_rt(size);
            fx.size = size;
        }
        // 빛나는 것의 빛(0320)의 타깃은 내부 해상도(2배로 그려도 그대로)의 1/4.
        let k = if self.half.is_some() { 2 } else { 1 };
        if let Some(g) = &mut fx.glow {
            g.fit((size.0 / k / GLOW_NEAR_DIV, size.1 / k / GLOW_NEAR_DIV));
        }
        let cam = Camera3D {
            position: c3.position,
            target: c3.target,
            up: c3.up,
            fovy: c3.fovy,
            aspect: c3.aspect,
            projection: c3.projection,
            render_target: Some(fx.rt.clone()),
            viewport: None,
            z_near: c3.z_near,
            z_far: c3.z_far,
        };
        set_camera(&cam);
        // 빈 곳 = 아주 먼 깊이(ba = 1)·화면을 보는 법선.
        clear_background(Color::new(0.5, 0.5, 1.0, 1.0));
        fx.normal_mat
            .set_uniform("View", Mat4::look_at_rh(c3.position, c3.target, c3.up));
        fx.normal_mat.set_uniform("Wind", self.wind_uniform);
        fx.normal_mat.set_uniform("Gust", self.gust_uniform);
        gl_use_material(&fx.normal_mat);
        let mut rec = std::mem::take(&mut self.batch.recorded);
        for (vertices, indices) in rec.drain(..) {
            let mesh = Mesh {
                vertices,
                indices,
                texture: None,
            };
            draw_mesh(&mesh);
            // 다 그린 배열은 다음 프레임의 묶음이 쓴다(0292 — 베끼지 않는다).
            self.batch.give_back((mesh.vertices, mesh.indices));
        }
        self.batch.recorded = rec;
        gl_use_default_material();
        // 상주 지형(0186)은 배치에 없으니 여기서 같은 카메라로.
        if self.resident.active {
            self.resident.draw_normals(
                &self.frustum,
                Mat4::look_at_rh(c3.position, c3.target, c3.up),
                self.wind_uniform,
                self.gust_uniform,
            );
        }
        true
    }

    /// 렌더 타깃을 지금 화면에 맞춘다(0046) — 크기가 바뀐 프레임에만 새로 만든다. 돌려주는 것은 내부 해상도.
    pub(super) fn fit_screen(&mut self) -> (u32, u32) {
        // 정수 배율은 물리 픽셀로 센다: 폰(DPR 3)의 논리 844×390에서는 논리로 세면 1배라 화면 반이 검정이었다(0006).
        let dpi = screen_dpi_scale().max(0.01);
        let (sw, sh) = (screen_width() * dpi, screen_height() * dpi);
        let fine = fit_internal_rows(sw, sh, self.rows_target, self.rows_lift, false);
        let coarse = fit_internal_rows(sw, sh, self.rows_target, self.rows_lift, true);
        // 굵게 그릴 수 있는 화면인가(지킴이가 묻는다 — 못 하면 그 걸음을 건너뛴다).
        self.coarsens = self.coarse_ok && coarse.2 > fine.2;
        let (w, h, s) = if self.coarse && self.coarsens {
            coarse
        } else {
            fine
        };
        // 2배로 그려 줄이기(0190): 그리는 타깃은 두 배, 화면에 올리기 전에 한 번 반으로 줄인다(2×2 평균) — 도트 크기는 그대로, 경계만 부드럽게.
        // 배율 1(화면 = 내부 해상도 — 720줄 화면에 540줄을 고르면 720줄 그대로)이면 키운 계단이 없다: 네 배로 그리지 않는다(0191).
        self.ssaa &= s >= 2;
        self.doubles &= s >= 2;
        let k = if self.ssaa { 2 } else { 1 };
        let fit = (w * k, h * k, s);
        if fit != self.rt_size || self.ssaa != self.half.is_some() {
            if (fit.0, fit.1) != (self.rt_size.0, self.rt_size.1) {
                self.rt = make_rt(fit.0, fit.1);
                self.post = make_post(fit.0, fit.1);
            }
            self.half = self.ssaa.then(|| make_post(w, h));
            self.rt_size = fit;
        }
        (fit.0, fit.1)
    }

    /// 화면에 올릴 자리(왼쪽 위 · 크기, 논리 px): 내부 해상도 × 정수 배율을 화면 가운데에.
    fn placement(&self) -> (f32, f32, f32, f32) {
        let (sw, sh) = (screen_width(), screen_height());
        let dpi = screen_dpi_scale().max(0.01);
        let (iw, ih, s) = self.rt_size;
        let scale = s as f32 / dpi;
        // 2배로 그렸으면 화면의 크기는 반(줄인 타깃)으로 센다.
        let k = if self.half.is_some() { 2 } else { 1 };
        let (dw, dh) = ((iw / k) as f32 * scale, (ih / k) as f32 * scale);
        let (ox, oy) = (((sw - dw) * 0.5).floor(), ((sh - dh) * 0.5).floor());
        (ox, oy, dw, dh)
    }

    /// 마무리 패스가 쓸 선 재질(법선 패스를 그렸거나 톤·번짐·가장자리가 켜졌으면).
    fn grading(&self) -> Option<&EdgeFx> {
        let g = self.grade_uniform;
        self.edge
            .as_ref()
            .filter(|_| self.edge_ready || g.x > 0.0 || g.y > 0.0 || g.z > 0.0)
    }

    /// 지난 프레임에 화면에 올린 그림을 그대로 다시 올린다(0292 — 멈춘 월드: 3D 패스 · 마무리 패스를 건너뛴다). 그림은
    /// 렌더 타깃(`half` · `post` · `rt` 중 `present`가 마지막에 읽은 것)에 남아 있다 — 화면 크기가 바뀌지 않았을 때만(앱이 본다).
    pub fn present_again(&self) -> Frame {
        set_default_camera();
        clear_background(BLACK);
        let src = match (&self.half, self.grading()) {
            (Some(half), _) => &half.texture,
            (None, Some(_)) => &self.post.texture,
            (None, None) => &self.rt.texture,
        };
        self.show(src)
    }

    /// 다 셈한 그림을 화면에(뒤집어 — 렌더 타깃은 위아래가 바뀌어 나온다).
    fn show(&self, src: &Texture2D) -> Frame {
        let (ox, oy, dw, dh) = self.placement();
        draw_texture_ex(
            src,
            ox,
            oy,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(dw, dh)),
                // 렌더 타깃은 위아래가 바뀌어 나온다 — `post`에 옮길 때는 그대로 두고(법선 타깃과 같은 방향으로 읽는다) 화면에서 한 번만 뒤집는다.
                flip_y: true,
                ..Default::default()
            },
        );
        Frame {
            ox,
            oy,
            w: dw,
            h: dh,
            // 그린 화면 높이에 비례(0046): 화면에 맞춘 내부 해상도는 높이가 360이 아닐 수 있다(브라우저 창 323줄 등).
            ui: dh / UI_REF_H,
        }
    }

    /// 렌더 타깃을 화면 가운데에 정수 배율로.
    pub(super) fn present(&self) -> Frame {
        set_default_camera();
        clear_background(BLACK);
        let (iw, ih, _) = self.rt_size;
        let k = if self.half.is_some() { 2 } else { 1 };
        // 화면 공간 선 둘(0061): 법선 패스를 그렸으면 선 재질로 올린다.
        // 화면 공간 선 둘(0061) + 마무리 패스(0140): 내부 해상도에서 한 번만 셈해 `post`에 담고, 화면에는 그것을 가장 가까운 픽셀로 키운다
        // (화면 해상도로 셈하면 배율² 배 — 2배 화면에서 화소마다 텍스처를 서른 번 가까이 읽었다). 선을 긋지 않아도 마무리 패스가
        // 켜져 있으면 같은 재질로(선은 `Grade.w`로 끈다).
        let g = self.grade_uniform;
        let edge = self.grading();
        // 2배로 그렸으면(0258) 첫 패스는 선만 — 번짐(이웃 열여섯 칸)·톤·가장자리는 줄이는 패스에서 반 크기로(화소 수 ¼).
        let split = self.half.is_some() && edge.is_some();
        let src = match edge {
            Some(fx) => {
                // 빛나는 것의 빛(0320): 법선 패스를 그린 프레임에만(깊이를 읽는다). 선을 긋는 첫 패스에서 선보다 먼저 더한다.
                let glow = fx
                    .glow
                    .as_ref()
                    .filter(|_| self.glow_k > 0.0 && self.edge_ready);
                // 2배로 그렸으면 더하기는 줄이는 패스에서(화소 수 ¼ — 빛은 흐린 것이라 2배 타깃에서 셈할 까닭이 없다). 그때는 선을
                // 그은 뒤라 선도 같이 밝아진다(선은 어두운 표면이다).
                let glow_mat = if split { &fx.grade_mat } else { &fx.edge_mat };
                if let Some(gl) = glow {
                    gl.gather(&self.rt.texture, &fx.rt.texture, k);
                }
                // 빛 타깃은 **두 재질 다에** 프레임마다 묶는다(0333): 화면 크기가 바뀌면 타깃을 다시 만들고 옛 텍스처는 지워진다 — 이번
                // 프레임에 빛을 더하지 않는 쪽 재질(1배 ↔ 2배 길이 바뀌면 더하는 쪽이 바뀐다)이 옛 것을 쥐고 있으면 그릴 때마다 지운
                // 텍스처를 묶는다(창을 전체 화면으로 바꿀 때 · 화질 단계가 바뀔 때).
                if let Some(gl) = fx.glow.as_ref() {
                    for m in [&fx.edge_mat, &fx.grade_mat] {
                        m.set_texture("GlowA", gl.soft.texture.clone());
                        m.set_texture("GlowB", gl.c.texture.clone());
                    }
                }
                let gk = if glow.is_some() { self.glow_k } else { 0.0 };
                let glow_u = vec4(GLOW_NEAR * gk, GLOW_FAR * gk, GLOW_DEPTH_FALL, GLOW_TINT);
                fx.edge_mat
                    .set_uniform("Glow", if split { Vec4::ZERO } else { glow_u });
                fx.grade_mat
                    .set_uniform("Glow", if split { glow_u } else { Vec4::ZERO });
                // 불빛 그림자(0321)도 같은 자리에서 — 깊이를 읽으니 법선 패스를 그린 프레임에만.
                let lit = self.edge_ready && self.lens.z > 0.0;
                // 아지랑이(0332)도 같은 불 둘을 읽는다 — 그림자를 꺼도 불의 자리는 넘긴다(그림자는 `Lens.z`로 꺼진다).
                let fires = if lit || (self.edge_ready && self.bend.x > 0.0) {
                    self.fires
                } else {
                    [Vec4::ZERO; FIRE_COUNT]
                };
                let on_depth = |m: &Material| self.edge_ready && std::ptr::eq(m, glow_mat);
                for m in [&fx.edge_mat, &fx.grade_mat] {
                    let on = std::ptr::eq(m, glow_mat);
                    m.set_uniform("Fire0", if on { fires[0] } else { Vec4::ZERO });
                    m.set_uniform("Fire1", if on { fires[1] } else { Vec4::ZERO });
                    // 화면을 민다(0332): 깊이를 읽는 패스에서 한 번만.
                    let bent = on_depth(m);
                    let z = Vec4::ZERO;
                    m.set_uniform("Shock0", if bent { self.shocks.0[0] } else { z });
                    m.set_uniform("Shock1", if bent { self.shocks.0[1] } else { z });
                    m.set_uniform("ShockK", if bent { self.shocks.1 } else { z });
                    m.set_uniform("Bend", if bent { self.bend } else { z });
                    m.set_uniform("Lens", self.lens);
                    // 맞닿은 곳의 그늘(0329)도 깊이를 읽는다 — 빛을 더하는 패스에서 한 번만.
                    let ao = if on_depth(m) { self.ao_k } else { 0.0 };
                    m.set_uniform("Ao", vec4(AO_DARK * ao, AO_RADIUS, AO_BIAS, AO_GAIN));
                    // 싸움의 빛(0329)도 같은 패스에서.
                    let lit = on_depth(m);
                    for (i, (at, tint)) in [("Spark0", "SparkC0"), ("Spark1", "SparkC1")]
                        .into_iter()
                        .enumerate()
                    {
                        m.set_uniform(at, if lit { self.sparks.0[i] } else { Vec4::ZERO });
                        m.set_uniform(tint, if lit { self.sparks.1[i] } else { Vec4::ZERO });
                    }
                }
                set_camera(&Camera2D {
                    zoom: vec2(2.0 / iw as f32, 2.0 / ih as f32),
                    target: vec2(iw as f32 * 0.5, ih as f32 * 0.5),
                    render_target: Some(self.post.clone()),
                    ..Default::default()
                });
                fx.edge_mat.set_texture("Normals", fx.rt.texture.clone());
                // 2배로 그렸으면 선의 이웃을 두 칸 건너 본다 — 줄인 뒤에 지금과 같은 1px 두께(부드러운 가장자리로).
                fx.edge_mat
                    .set_uniform("Texel", vec2(k as f32 / iw as f32, k as f32 / ih as f32));
                fx.edge_mat.set_uniform("Edge", self.edge_uniform);
                fx.edge_mat
                    .set_uniform("Grade", if split { vec4(0.0, 0.0, 0.0, g.w) } else { g });
                gl_use_material(&fx.edge_mat);
                draw_texture_ex(
                    &self.rt.texture,
                    0.0,
                    0.0,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(vec2(iw as f32, ih as f32)),
                        ..Default::default()
                    },
                );
                gl_use_default_material();
                set_default_camera();
                &self.post.texture
            }
            None => &self.rt.texture,
        };
        // 2배로 그렸으면 반 크기 타깃에 한 번 줄여 옮긴다: 정확히 2:1에서 선형 거르기 = 2×2 평균.
        let src = match &self.half {
            Some(half) => {
                set_camera(&Camera2D {
                    zoom: vec2(2.0 / (iw / 2) as f32, 2.0 / (ih / 2) as f32),
                    target: vec2((iw / 2) as f32 * 0.5, (ih / 2) as f32 * 0.5),
                    render_target: Some(half.clone()),
                    ..Default::default()
                });
                src.set_filter(FilterMode::Linear);
                // 줄이며 마무리(0258): 정확히 2:1이라 화소 가운데의 선형 읽기 = 2×2 평균, 이웃 읽기도 2×2 평균이 된다.
                let grade = edge.filter(|_| split);
                if let Some(fx) = grade {
                    fx.grade_mat.set_texture("Normals", fx.rt.texture.clone());
                    fx.grade_mat
                        .set_uniform("Texel", vec2(2.0 / iw as f32, 2.0 / ih as f32));
                    fx.grade_mat.set_uniform("Edge", self.edge_uniform);
                    fx.grade_mat.set_uniform("Grade", vec4(g.x, g.y, g.z, 0.0));
                    gl_use_material(&fx.grade_mat);
                }
                draw_texture_ex(
                    src,
                    0.0,
                    0.0,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(vec2((iw / 2) as f32, (ih / 2) as f32)),
                        ..Default::default()
                    },
                );
                if grade.is_some() {
                    gl_use_default_material();
                }
                src.set_filter(FilterMode::Nearest);
                set_default_camera();
                &half.texture
            }
            None => src,
        };
        self.show(src)
    }
}

/// 아지랑이 세기 배(0063): 카메라 앞 방향의 y(내려다볼수록 −)로 — 쿼터뷰(숙임 ≈ 35°, −0.57) 1, 숙이지 않은 숄더뷰 0.
/// 숄더뷰를 숙이면 이 값이 차오르므로 모드로도 가른다(`Camera::haze_weight`).
pub(super) fn haze_by_pitch(fwd_y: f32) -> f32 {
    ((-fwd_y - HAZE_PITCH.0) / (HAZE_PITCH.1 - HAZE_PITCH.0)).clamp(0.0, 1.0)
}
/// 아지랑이가 0 → 다 켜지는 카메라 숙임(앞 방향 −y).
const HAZE_PITCH: (f32, f32) = (0.36, 0.52);

/// 하늘빛 아지랑이 띠: 위 끝 진하기 0.9에서 `frac × h` 아래로 0이 된다. 렌더 타깃은 화면에 뒤집혀(`flip_y`) 나가므로
/// 이 2D 좌표의 y = h 쪽이 화면 위다(처음엔 y = 0에 그려 화면 아래에 깔렸다 — 스크린숏으로 잡음).
pub(super) fn draw_haze(w: f32, h: f32, frac: f32, tint: Color) {
    // 빛은 지역 하늘의 가장 낮은 띠(0249 — 예전엔 남보라 한 빛).
    let sky = Color::new(tint.r, tint.g, tint.b, 0.9);
    let clear = Color::new(tint.r, tint.g, tint.b, 0.0);
    let band = h * (1.0 - frac);
    let v = |x: f32, y: f32, c: Color| Vertex::new(x, y, 0.0, 0.0, 0.0, c);
    draw_mesh(&Mesh {
        vertices: vec![
            v(0.0, h, sky),
            v(w, h, sky),
            v(w, band, clear),
            v(0.0, band, clear),
        ],
        indices: vec![0, 1, 2, 0, 2, 3],
        texture: None,
    });
}

/// 법선 타깃(0061): 내부 해상도 그대로, 자기 깊이(가림)를 붙이고, 가장 가까운 픽셀로 읽는다.
fn edge_rt((w, h): (u32, u32)) -> RenderTarget {
    let rt = render_target_ex(
        w,
        h,
        RenderTargetParams {
            depth: true,
            ..Default::default()
        },
    );
    rt.texture.set_filter(FilterMode::Nearest);
    rt
}

/// 선 패스 둘(0061, GL에서만 — 외곽선 재질과 같은 조건).
/// 법선 재질: 화면(뷰) 법선 xy와 선형 깊이(0..64m를 두 바이트로 — 약 1mm)를 쓴다.
/// 선 재질: 이웃 넷(1px)을 본다 — 뒤가 거리의 `Edge.x`배 넘게 멀면 이 픽셀은 앞 물체의 가장자리 → 어둡게(`Edge.y`).
/// 같은 면 근처에서 이웃 법선과의 차가 `Edge.w`를 넘고 그 차가 이웃 쪽을 향하면(법선이 바깥으로 벌어짐 = 볼록) 가까운 쪽 픽셀만 밝게(`Edge.z`).
/// 오목 모서리는 긋지 않는다(t3ssel8r의 밝은 선은 볼록에만 — 2차).
/// 법선 패스 셰이더(0061) — 상주 지형(0186)도 같은 것을 쓴다.
pub(super) const NORMAL_VS: &str = concat!(
    r#"#version 100
    attribute vec3 position;
    attribute vec2 texcoord;
    attribute vec4 color0;
    attribute vec4 normal;
    varying highp vec3 vn;
    varying highp float vd;
    uniform mat4 Model;
    uniform mat4 Projection;
    uniform mat4 View;
"#,
    sway_glsl!(),
    r#"    void main() {
        vec4 wp = Model * vec4(position, 1.0);
        wp.xyz = sway(wp.xyz, normal.w - 1.0);
        gl_Position = Projection * wp;
        vd = -(View * wp).z;
        vn = (View * vec4(normal.xyz, 0.0)).xyz;
    }"#
);
pub(super) const NORMAL_FS: &str = r#"#version 100
    #ifdef GL_FRAGMENT_PRECISION_HIGH
    precision highp float;
    #else
    precision mediump float;
    #endif
    varying highp vec3 vn;
    varying highp float vd;
    void main() {
        vec3 n = length(vn) > 0.0001 ? normalize(vn) : vec3(0.0, 0.0, 1.0);
        float v = clamp(vd / 64.0, 0.0, 0.99998);
        float hi = floor(v * 255.0) / 255.0;
        float lo = fract(v * 255.0);
        gl_FragColor = vec4(n.xy * 0.5 + 0.5, hi, lo);
    }"#;

fn edge_fx(size: (u32, u32)) -> Option<EdgeFx> {
    let ctx = unsafe { get_internal_gl().quad_context };
    if ctx.info().backend != miniquad::Backend::OpenGl {
        return None;
    }
    const EDGE_VS: &str = r#"#version 100
    attribute vec3 position;
    attribute vec2 texcoord;
    attribute vec4 color0;
    varying lowp vec4 color;
    varying highp vec2 uv;
    uniform mat4 Model;
    uniform mat4 Projection;
    void main() {
        gl_Position = Projection * Model * vec4(position, 1.0);
        color = color0 / 255.0;
        uv = texcoord;
    }"#;
    const EDGE_FS: &str = r#"#version 100
    #ifdef GL_FRAGMENT_PRECISION_HIGH
    precision highp float;
    #else
    precision mediump float;
    #endif
    varying lowp vec4 color;
    varying highp vec2 uv;
    uniform sampler2D Texture;
    uniform sampler2D Normals;
    uniform vec2 Texel;
    uniform vec4 Edge;
    uniform vec4 Grade;
    uniform sampler2D GlowA;
    uniform sampler2D GlowB;
    uniform vec4 Glow;
    uniform vec4 Fire0;
    uniform vec4 Fire1;
    uniform vec4 Lens;
    uniform vec4 Ao;
    uniform vec4 Spark0;
    uniform vec4 Spark1;
    uniform vec4 SparkC0;
    uniform vec4 SparkC1;
    uniform vec4 Shock0;
    uniform vec4 Shock1;
    uniform vec4 ShockK;
    uniform vec4 Bend;
    // 이 화소가 읽는 화면 자리(0332): 보통은 제 자리(`uv`), 충격파 · 아지랑이가 지나는 곳에서는 밀린 자리. 빛깔 · 깊이 · 법선을
    // 모두 여기서 읽는다 — 다 지은 그림 한 장을 통째로 미는 것과 같다(선 · 빛 · 그늘이 그림과 같이 밀린다).
    vec2 at;
    // 번질 빛(0140): 밝고 따뜻한 화소만(불꽃·핵·눈·자물쇠) — 파스텔 옷·달빛 웅덩이는 번지지 않는다.
    vec3 hot(vec2 o) {
        vec3 s = texture2D(Texture, at + o * Texel).rgb;
        float l = dot(s, vec3(0.3, 0.6, 0.1));
        return s * clamp((s.r - s.b) * 4.0, 0.0, 1.0) * clamp((l - 0.42) * 4.0, 0.0, 1.0);
    }
    float dep(vec2 c) {
        vec4 n = texture2D(Normals, c);
        return (n.b + n.a / 255.0) * 64.0;
    }
    // 이웃 하나 = 읽기 하나(0333): 깊이와 법선은 같은 텍셀에 있다 — 따로 읽지 않는다.
    void probe(vec2 dir, float d, vec2 n, inout float dark, inout float light) {
        vec4 t = texture2D(Normals, at + dir * Texel);
        float dn = (t.b + t.a / 255.0) * 64.0;
        float gap = Edge.x * d;
        if (dn - d > gap) { dark = 1.0; return; }
        if (abs(dn - d) > gap) return;
        vec2 df = (t.rg * 2.0 - 1.0) - n;
        if (length(df) > Edge.w && dot(df, dir) > 0.0 && d <= dn) light = 1.0;
    }
    // 빛나는 것의 빛(0320): 가까운 빛(1/4 타깃)과 먼 빛(1/16을 흐린 타깃)을 화소의 깊이와 견줘 더한다 — 표면의 빛깔을 입혀서
    // (안개처럼 덮지 않고 그 자리의 바닥 · 몸이 밝아진다). 많이 겹쳐도 타지 않게 x/(1+x)로 누른다.
    vec3 glow_light(vec3 base, float d) {
        vec4 ga = texture2D(GlowA, at);
        vec4 gb = texture2D(GlowB, at);
        float da = (d - ga.a * 64.0) * Glow.z;
        float db = (d - gb.a * 64.0) * Glow.z;
        vec3 l = ga.rgb * (Glow.x / (1.0 + da * da)) + gb.rgb * (Glow.y / (1.0 + db * db));
        l = l / (1.0 + l);
        float m = max(base.r, max(base.g, base.b));
        return l * mix(vec3(1.0), base / max(m, 0.25), Glow.w);
    }
    // 불빛 그림자(0321 — Path of Exile의 화면 공간 점광 그림자): 이 화소에서 불 쪽으로 화면을 걸으며 깊이를 견준다. 걷는 선의
    // 깊이는 1/깊이를 화면에서 곧게 섞은 것(원근에서 곧은 선) — 그 자리에 그려진 것이 선보다 조금 앞이면(두께 안) 막힌 것이다.
    // 돌려주는 값 = 막혔나 × 그 불이 이 화소에 닿는 몫(0..1 — 불에서 멀수록 그림자도 옅다).
    vec3 vpos(vec2 c, float d) {
        return vec3((c * 2.0 - 1.0) * Lens.xy * d, d);
    }
    float fire_shade(vec4 f, float d, float jit, float inner) {
        if (f.w <= 0.0) return 0.0;
        float r = distance(vpos(at, d), vpos(f.xy, f.z));
        // 빛의 몸 안(`inner` — 화로는 불꽃 · 돌 고리 0.7m)은 걷지 않는다 — 불의 몸이 제 빛을 가리지 않게.
        if (r >= f.w || r < inner + 0.05) return 0.0;
        float att = 1.0 - r / f.w;
        att = att * att * 7.0;
        att = att / (1.0 + att);
        if (att < 0.04) return 0.0;
        float tmax = 1.0 - inner / r;
        float inv_d = 1.0 / d;
        float inv_l = 1.0 / f.z;
        for (int i = 0; i < 12; i++) {
            float s = (float(i) + 0.5 + jit) / 12.0;
            float t = s * sqrt(s) * tmax;
            vec2 c = mix(at, f.xy, t);
            if (c.x < 0.0 || c.x > 1.0 || c.y < 0.0 || c.y > 1.0) break;
            float gap = 1.0 / mix(inv_d, inv_l, t) - dep(c);
            if (gap > 0.07 && gap < 0.9) {
                // 빛나는 것(불꽃 · 불티)은 가리지 않는다 — 불꽃이 제 뒤에 그림자를 드리웠다.
                vec3 o = texture2D(Texture, c).rgb;
                float hot = clamp((o.r - o.b) * 4.0, 0.0, 1.0) * clamp((dot(o, vec3(0.3, 0.6, 0.1)) - 0.42) * 4.0, 0.0, 1.0);
                if (hot < 0.3) return att;
            }
        }
        return 0.0;
    }
    // 싸움의 빛(0329): 날아가는 마법탄 · 놓인 눈발 같은 빛을 그 자리에서 바로 셈한다 — 화소의 자리(깊이에서 되지은 점)에서 빛까지의
    // 거리로 줄이고, 면이 빛을 보는 만큼 밝히고, 빛 쪽으로 화면을 걸어 막혔으면 뺀다. 빛나는 화소의 빛(0320)과 달리 빛깔을 가리지
    // 않고(차가운 빛도), 가림이 있다. `veil` = 막힌 몫(빛나는 화소의 빛도 그만큼 덜 닿게 — 불티 마당의 그림자).
    vec3 spark_light(vec4 s, vec4 c, vec3 base, float d, vec2 nn, float jit, inout float veil) {
        if (s.w <= 0.0) return vec3(0.0);
        vec3 to = vpos(s.xy, s.z) - vpos(at, d);
        float r = length(to);
        if (r >= s.w) return vec3(0.0);
        float sh = fire_shade(s, d, jit, 0.3);
        veil = max(veil, sh);
        if (sh > 0.0 || c.r + c.g + c.b <= 0.0) return vec3(0.0);
        float att = 1.0 - r / s.w;
        vec3 n = vec3(nn, -sqrt(max(1.0 - dot(nn, nn), 0.0)));
        float facing = 0.35 + 0.65 * max(dot(n, to / max(r, 0.001)), 0.0);
        float m = max(base.r, max(base.g, base.b));
        // 빛의 몸 바로 곁은 더하지 않는다(탄 자신이 하얗게 날아가지 않게).
        return c.rgb * (att * att * facing * smoothstep(0.0, 0.35, r)) * mix(vec3(1.0), base / max(m, 0.25), c.a);
    }
    // 맞닿은 곳의 그늘(0329): 둘레 여덟 자리(반지름의 반 · 온 반지름 — 화면에서 고정된 자리라 카메라가 서 있으면 떨리지 않는다)의
    // 깊이로 그 자리의 점을 되짓고, 이 화소의 면 위로 솟은 만큼(법선과의 사인)을 가까울수록 세게 모은다. 멀리 떨어진 것(다른 물체 ·
    // 깊이가 끊긴 자리)은 반지름 밖이라 0 — 물체 둘레에 테가 서지 않는다.
    float ao_tap(vec2 o, vec3 p, vec3 n) {
        vec2 c = at + o;
        vec3 v = vpos(c, dep(c)) - p;
        float l = length(v);
        return max(dot(n, v) / max(l, 0.001) - Ao.z, 0.0) * clamp(1.0 - l / Ao.y, 0.0, 1.0);
    }
    float ambient(float d, vec2 nn) {
        // 법선 타깃의 xy는 눈 쪽(+z)을 보는 뷰 법선 — `vpos`는 앞(깊이)이 +z라 z를 뒤집는다.
        vec3 n = vec3(nn, -sqrt(max(1.0 - dot(nn, nn), 0.0)));
        vec3 p = vpos(at, d);
        vec2 r = Ao.y / (2.0 * Lens.xy * d);
        vec2 h = r * 0.5;
        vec2 g = r * 0.7071;
        float o = ao_tap(vec2(h.x, 0.0), p, n) + ao_tap(vec2(-h.x, 0.0), p, n)
            + ao_tap(vec2(0.0, h.y), p, n) + ao_tap(vec2(0.0, -h.y), p, n)
            + ao_tap(vec2(g.x, g.y), p, n) + ao_tap(vec2(-g.x, g.y), p, n)
            + ao_tap(vec2(g.x, -g.y), p, n) + ao_tap(vec2(-g.x, -g.y), p, n);
        return min(o * 0.125 * Ao.w, 1.0);
    }
    // 충격파(0332 — Path of Exile의 "화면 한 장을 떠 두고 민다"): 땅에서 퍼지는 고리는 화면에서 타원이다(가운데 · 가로세로 반지름).
    // 고리의 띠 안에서 그림을 고리 쪽으로 모은다(안쪽은 밖으로, 바깥쪽은 안으로 — 띠 한가운데와 띠 끝은 제자리) — 지나가는
    // 볼록한 공기 띠로 읽힌다. `k` = (미는 몫, 띠의 반 폭) — 둘 다 고리 반지름에 대한 비.
    vec2 shock(vec4 s, vec2 k) {
        if (k.x <= 0.0) return vec2(0.0);
        vec2 q = (uv - s.xy) / s.zw;
        float l = length(q);
        float t = (l - 1.0) / k.y;
        if (abs(t) >= 1.0) return vec2(0.0);
        float b = 1.0 - t * t;
        return q / max(l, 0.001) * s.zw * (k.x * t * b * b);
    }
    // 아지랑이(0332): 불 위로 오르는 더운 공기 — 불의 자리 위 기둥 안에서, 불보다 뒤에 그려진 것만 가로로 흔든다. 흔들림은
    // 위로 흐르는 물결 둘의 겹(한 박자로 떨지 않게). 내부 해상도의 화소 하나 남짓이라 줄마다 한 칸씩 어긋난다(도트의 아지랑이).
    vec2 heat(vec4 f, float d) {
        if (f.w <= 0.0 || d < f.z - 0.4) return vec2(0.0);
        vec2 m = (uv - f.xy) * 2.0 * Lens.xy * f.z;
        float a = (1.0 - smoothstep(0.12, 0.55, abs(m.x))) * smoothstep(-0.25, 0.25, m.y) * (1.0 - smoothstep(0.9, 2.1, m.y));
        if (a <= 0.0) return vec2(0.0);
        float w = sin(m.y * 11.0 - Bend.y * 6.0 + 1.7 * sin(m.y * 4.3 + Bend.y * 2.3) + m.x * 5.0);
        return vec2(w * a * Bend.x / (2.0 * Lens.x * f.z), 0.0);
    }
    void main() {
        at = uv;
        if (ShockK.x + ShockK.z + Bend.x > 0.0) {
            vec2 b = shock(Shock0, ShockK.xy) + shock(Shock1, ShockK.zw);
            // 불이 화면에 없으면 깊이를 읽지 않는다(0333).
            if (Bend.x > 0.0 && Fire0.w + Fire1.w > 0.0) {
                float d0 = dep(uv);
                b += heat(Fire0, d0) + heat(Fire1, d0);
            }
            at = clamp(uv + b, vec2(0.0), vec2(1.0));
        }
        vec4 col = texture2D(Texture, at) * color;
        // 이 화소의 깊이 · 법선은 한 번만 읽는다(0333 — 그늘 · 외곽선이 같이 쓴다).
        vec4 here = texture2D(Normals, at);
        float d = (here.b + here.a / 255.0) * 64.0;
        vec2 n = here.rg * 2.0 - 1.0;
        // 빛나는 화소 자신(불꽃 · 불티): 빛을 더하지도 그림자로 덮지도 않는다.
        float own = clamp((col.r - col.b) * 4.0, 0.0, 1.0)
            * clamp((dot(col.rgb, vec3(0.3, 0.6, 0.1)) - 0.42) * 4.0, 0.0, 1.0);
        if (Ao.x > 0.0 && d < 63.0) {
            col.rgb *= 1.0 - Ao.x * ambient(d, n) * (1.0 - own);
        }
        float shade = 0.0;
        // 걸음의 엇갈림: 화소마다 다른 자리에서 걷기 시작(띠가 지지 않고 가장자리가 도트로 흩어진다).
        vec2 px = floor(gl_FragCoord.xy);
        float jit = fract(52.9829189 * fract(dot(px, vec2(0.06711056, 0.00583715)))) - 0.5;
        if (Lens.z > 0.0 && Fire0.w + Fire1.w > 0.0 && d < 63.0) {
            shade = max(fire_shade(Fire0, d, jit, 0.7), fire_shade(Fire1, d, jit, 0.7)) * (1.0 - own);
            col.rgb *= 1.0 - Lens.z * shade;
        }
        // 싸움의 빛(0329): 더할 빛과, 그 빛이 막힌 몫.
        float veil = 0.0;
        vec3 spark = vec3(0.0);
        if (Spark0.w + Spark1.w > 0.0 && d < 63.0) {
            spark = spark_light(Spark0, SparkC0, col.rgb, d, n, jit, veil)
                + spark_light(Spark1, SparkC1, col.rgb, d, n, jit, veil);
        }
        if (Glow.x + Glow.y > 0.0 && d < 63.0) {
            // 그림자 안에는 불의 빛도 덜 닿는다.
            col.rgb += glow_light(col.rgb, d) * (1.0 - own) * (1.0 - 0.8 * max(shade, veil));
        }
        col.rgb += spark * (1.0 - own);
        float dark = 0.0;
        float light = 0.0;
        if (d < 63.0 && Grade.w > 0.5) {
            probe(vec2(1.0, 0.0), d, n, dark, light);
            probe(vec2(-1.0, 0.0), d, n, dark, light);
            probe(vec2(0.0, 1.0), d, n, dark, light);
            probe(vec2(0.0, -1.0), d, n, dark, light);
        }
        vec3 rgb = col.rgb;
        if (dark > 0.5) {
            rgb = mix(rgb, vec3(0.045, 0.048, 0.055), Edge.y);
        } else if (light > 0.5) {
            rgb = mix(rgb, min(rgb * 1.7 + 0.06, vec3(1.0)), Edge.z);
        }
        // 마무리 패스(0140). 번짐: 이웃 열여섯 칸(내부 px 단위 — 도트가 뭉개지지 않는다)의 밝고 따뜻한 빛을 더한다.
        if (Grade.y > 0.0) {
            vec3 g = hot(vec2(1.0, 0.0)) + hot(vec2(-1.0, 0.0)) + hot(vec2(0.0, 1.0)) + hot(vec2(0.0, -1.0));
            g += 0.7 * (hot(vec2(2.0, 1.0)) + hot(vec2(-2.0, -1.0)) + hot(vec2(-1.0, 2.0)) + hot(vec2(1.0, -2.0)));
            g += 0.4 * (hot(vec2(3.0, -2.0)) + hot(vec2(-3.0, 2.0)) + hot(vec2(2.0, 3.0)) + hot(vec2(-2.0, -3.0)));
            g += 0.22 * (hot(vec2(5.0, 1.0)) + hot(vec2(-5.0, -1.0)) + hot(vec2(-1.0, 5.0)) + hot(vec2(1.0, -5.0)));
            rgb += g * (0.085 * Grade.y);
        }
        // 톤 곡선: 어두운 중간을 올리고 밝은 끝은 그대로(x(1+a)/(1+ax) — 0과 1은 제자리).
        float a = 0.5 * Grade.x;
        rgb = rgb * (1.0 + a) / (1.0 + a * rgb);
        // 가장자리 어둡게: 가운데(주인공)로 눈이 모이게.
        vec2 q = (uv - 0.5) * vec2(1.0, 0.85);
        rgb *= 1.0 - Grade.z * smoothstep(0.28, 0.72, length(q));
        gl_FragColor = vec4(min(rgb, vec3(1.0)), col.a);
    }"#;
    let normal_mat = load_material(
        ShaderSource::Glsl {
            vertex: NORMAL_VS,
            fragment: NORMAL_FS,
        },
        MaterialParams {
            pipeline_params: PipelineParams {
                depth_write: true,
                depth_test: Comparison::LessOrEqual,
                ..Default::default()
            },
            uniforms: vec![
                UniformDesc::new("View", UniformType::Mat4),
                UniformDesc::new("Wind", UniformType::Float4),
                UniformDesc::new("Gust", UniformType::Float4),
            ],
            ..Default::default()
        },
    )
    .map_err(|e| {
        warn!("edge normal material: {e:?}");
    })
    .ok()?;
    let edge = || {
        load_material(
            ShaderSource::Glsl {
                vertex: EDGE_VS,
                fragment: EDGE_FS,
            },
            MaterialParams {
                uniforms: vec![
                    UniformDesc::new("Texel", UniformType::Float2),
                    UniformDesc::new("Edge", UniformType::Float4),
                    UniformDesc::new("Grade", UniformType::Float4),
                    UniformDesc::new("Glow", UniformType::Float4),
                    UniformDesc::new("Fire0", UniformType::Float4),
                    UniformDesc::new("Fire1", UniformType::Float4),
                    UniformDesc::new("Lens", UniformType::Float4),
                    UniformDesc::new("Ao", UniformType::Float4),
                    UniformDesc::new("Spark0", UniformType::Float4),
                    UniformDesc::new("Spark1", UniformType::Float4),
                    UniformDesc::new("SparkC0", UniformType::Float4),
                    UniformDesc::new("SparkC1", UniformType::Float4),
                    UniformDesc::new("Shock0", UniformType::Float4),
                    UniformDesc::new("Shock1", UniformType::Float4),
                    UniformDesc::new("ShockK", UniformType::Float4),
                    UniformDesc::new("Bend", UniformType::Float4),
                ],
                textures: vec![
                    "Normals".to_string(),
                    "GlowA".to_string(),
                    "GlowB".to_string(),
                ],
                ..Default::default()
            },
        )
        .map_err(|e| {
            warn!("edge material: {e:?}");
        })
        .ok()
    };
    let edge_mat = edge()?;
    let grade_mat = edge()?;
    Some(EdgeFx {
        rt: edge_rt(size),
        size,
        normal_mat,
        edge_mat,
        grade_mat,
        glow: glow_fx(EDGE_VS),
    })
}

/// 빛나는 화소 고르기(0320): 번짐(0140)과 같은 잣대(밝고 따뜻한 화소 — 불꽃 · 핵 · 눈빛)를 조금 더 좁게.
/// 네 번 읽어 4×4 칸을 모으고, 깊이는 빛의 세기로 무게를 준 평균.
const GLOW_HOT_FS: &str = r#"#version 100
    #ifdef GL_FRAGMENT_PRECISION_HIGH
    precision highp float;
    #else
    precision mediump float;
    #endif
    varying highp vec2 uv;
    uniform sampler2D Texture;
    uniform sampler2D Normals;
    uniform vec2 Texel;
    vec4 tap(vec2 o) {
        vec2 c = uv + o * Texel;
        vec3 s = texture2D(Texture, c).rgb;
        float l = dot(s, vec3(0.3, 0.6, 0.1));
        float w = clamp((s.r - s.b) * 4.0, 0.0, 1.0) * clamp((l - 0.5) * 4.0, 0.0, 1.0);
        vec4 n = texture2D(Normals, c);
        return vec4(s * w, n.b + n.a / 255.0);
    }
    void main() {
        vec4 a = tap(vec2(-1.0, -1.0));
        vec4 b = tap(vec2(1.0, -1.0));
        vec4 c = tap(vec2(-1.0, 1.0));
        vec4 d = tap(vec2(1.0, 1.0));
        vec4 w = vec4(a.r + a.g + a.b, b.r + b.g + b.b, c.r + c.g + c.b, d.r + d.g + d.b) + 0.0001;
        float z = dot(vec4(a.a, b.a, c.a, d.a), w) / dot(w, vec4(1.0));
        gl_FragColor = vec4((a.rgb + b.rgb + c.rgb + d.rgb) * 0.25, z);
    }"#;

/// 4×4 칸을 하나로(1/4 → 1/16).
const GLOW_DOWN_FS: &str = r#"#version 100
    #ifdef GL_FRAGMENT_PRECISION_HIGH
    precision highp float;
    #else
    precision mediump float;
    #endif
    varying highp vec2 uv;
    uniform sampler2D Texture;
    uniform vec2 Texel;
    void main() {
        vec4 a = texture2D(Texture, uv + vec2(-1.0, -1.0) * Texel);
        vec4 b = texture2D(Texture, uv + vec2(1.0, -1.0) * Texel);
        vec4 c = texture2D(Texture, uv + vec2(-1.0, 1.0) * Texel);
        vec4 d = texture2D(Texture, uv + vec2(1.0, 1.0) * Texel);
        vec4 w = vec4(a.r + a.g + a.b, b.r + b.g + b.b, c.r + c.g + c.b, d.r + d.g + d.b) + 0.0001;
        float z = dot(vec4(a.a, b.a, c.a, d.a), w) / dot(w, vec4(1.0));
        gl_FragColor = vec4((a.rgb + b.rgb + c.rgb + d.rgb) * 0.25, z);
    }"#;

/// 가까운 빛 고르기(1/4 타깃에서 아홉 번): 가운데 + 이웃 여덟 — 깊이는 빛의 세기로 무게를 준다.
const GLOW_SOFT_FS: &str = r#"#version 100
    #ifdef GL_FRAGMENT_PRECISION_HIGH
    precision highp float;
    #else
    precision mediump float;
    #endif
    varying highp vec2 uv;
    uniform sampler2D Texture;
    uniform vec2 Texel;
    vec3 sum;
    float zsum;
    float lsum;
    void tap(vec2 o, float k) {
        vec4 s = texture2D(Texture, uv + o * Texel);
        float l = (s.r + s.g + s.b + 0.0001) * k;
        sum += s.rgb * k;
        zsum += s.a * l;
        lsum += l;
    }
    void main() {
        sum = vec3(0.0);
        zsum = 0.0;
        lsum = 0.0;
        tap(vec2(0.0, 0.0), 0.25);
        tap(vec2(1.2, 0.0), 0.125);
        tap(vec2(-1.2, 0.0), 0.125);
        tap(vec2(0.0, 1.2), 0.125);
        tap(vec2(0.0, -1.2), 0.125);
        tap(vec2(1.2, 1.2), 0.0625);
        tap(vec2(-1.2, 1.2), 0.0625);
        tap(vec2(1.2, -1.2), 0.0625);
        tap(vec2(-1.2, -1.2), 0.0625);
        gl_FragColor = vec4(sum, zsum / lsum);
    }"#;

/// 넓게 흐리기(1/16 타깃에서 열일곱 번 — 화면으로는 반지름 쉰 화소 남짓): 가운데 + 고리 둘.
const GLOW_BLUR_FS: &str = r#"#version 100
    #ifdef GL_FRAGMENT_PRECISION_HIGH
    precision highp float;
    #else
    precision mediump float;
    #endif
    varying highp vec2 uv;
    uniform sampler2D Texture;
    uniform vec2 Texel;
    vec3 sum;
    float zsum;
    float wsum;
    float lsum;
    void tap(vec2 o, float k) {
        vec4 s = texture2D(Texture, uv + o * Texel);
        float l = (s.r + s.g + s.b) * k + 0.0001 * k;
        sum += s.rgb * k;
        wsum += k;
        zsum += s.a * l;
        lsum += l;
    }
    void main() {
        sum = vec3(0.0);
        zsum = 0.0;
        wsum = 0.0;
        lsum = 0.0;
        tap(vec2(0.0, 0.0), 1.0);
        tap(vec2(1.5, 0.0), 0.8);
        tap(vec2(-1.5, 0.0), 0.8);
        tap(vec2(0.0, 1.5), 0.8);
        tap(vec2(0.0, -1.5), 0.8);
        tap(vec2(1.1, 1.1), 0.8);
        tap(vec2(-1.1, 1.1), 0.8);
        tap(vec2(1.1, -1.1), 0.8);
        tap(vec2(-1.1, -1.1), 0.8);
        tap(vec2(3.3, 0.0), 0.4);
        tap(vec2(-3.3, 0.0), 0.4);
        tap(vec2(0.0, 3.3), 0.4);
        tap(vec2(0.0, -3.3), 0.4);
        tap(vec2(2.4, 2.4), 0.4);
        tap(vec2(-2.4, 2.4), 0.4);
        tap(vec2(2.4, -2.4), 0.4);
        tap(vec2(-2.4, -2.4), 0.4);
        gl_FragColor = vec4(sum / wsum, zsum / lsum);
    }"#;

fn glow_fx(vertex: &str) -> Option<GlowFx> {
    let mat = |fragment: &str, textures: &[&str]| {
        load_material(
            ShaderSource::Glsl { vertex, fragment },
            MaterialParams {
                uniforms: vec![UniformDesc::new("Texel", UniformType::Float2)],
                textures: textures.iter().map(|t| t.to_string()).collect(),
                ..Default::default()
            },
        )
        .map_err(|e| {
            warn!("glow material: {e:?}");
        })
        .ok()
    };
    Some(GlowFx {
        a: glow_rt(1, 1),
        soft: glow_rt(1, 1),
        b: glow_rt(1, 1),
        c: glow_rt(1, 1),
        size: (0, 0),
        hot_mat: mat(GLOW_HOT_FS, &["Normals"])?,
        down_mat: mat(GLOW_DOWN_FS, &[])?,
        soft_mat: mat(GLOW_SOFT_FS, &[])?,
        blur_mat: mat(GLOW_BLUR_FS, &[])?,
    })
}

/// 불빛 그림자(0321)의 불 고르기: 지형의 둥근 빛(화로 · 횃불 — 빛줄기는 아니다) 가운데 카메라가 보는 곳 `focus`에 가장 세게
/// 닿는 둘을 골라 화면 자리(uv) · 깊이(m) · 닿는 거리로 돌려준다(넷째가 0이면 빈 칸). 카메라 뒤의 불 · 닿지 않는 불은 뺀다.
/// 그리기 밖의 순수한 셈이다 — 시험이 붙는다.
pub(super) fn pick_fires(
    lights: &[crate::stage::Light],
    focus: Vec3,
    view_proj: Mat4,
    time: f32,
) -> [Vec4; FIRE_COUNT] {
    // 닿는 몫(1 − 거리/반지름)이 큰 차례로 둘.
    let mut best = [(0.0f32, Vec4::ZERO); FIRE_COUNT];
    let beat = (time * 12.0).floor();
    for (i, li) in lights.iter().enumerate() {
        if li.shaft {
            continue;
        }
        let reach = 1.0 - (li.pos - focus).length() / (li.radius * 1.6);
        if reach <= best[FIRE_COUNT - 1].0 {
            continue;
        }
        // 일렁임: 불마다 엇갈린 자리로(같은 박자에 다 같이 흔들리지 않게).
        let ph = beat * 2.399 + i as f32 * 1.7;
        let (sn, cs) = crate::det::Det::sin_cos_d(ph);
        let pos = li.pos + vec3(cs, 0.0, sn) * FIRE_WOBBLE;
        let clip = view_proj * pos.extend(1.0);
        if clip.w < 0.2 {
            continue;
        }
        let uv = vec2(clip.x, clip.y) / clip.w * 0.5 + vec2(0.5, 0.5);
        let f = vec4(uv.x, uv.y, clip.w, li.radius);
        let mut at = FIRE_COUNT - 1;
        while at > 0 && best[at - 1].0 < reach {
            best[at] = best[at - 1];
            at -= 1;
        }
        best[at] = (reach, f);
    }
    best.map(|(_, f)| f)
}

/// 수면이 읽는 불빛(0322): 눈의 자리(넷째 = 세기) · 가까운 불 둘의 자리(넷째 = 닿는 거리, 0이면 빈 칸) · 그 둘의 빛깔.
pub(super) type WaterLights = [Vec4; 2 + 2 * FIRE_COUNT];
/// `WaterLights`의 마지막 칸: 물에 선 방랑자(`wader`).
pub(super) const WADER: usize = 1 + 2 * FIRE_COUNT;

/// 물에 선 방랑자(0324): 발이 고인 물 칸의 바닥에 닿아 있으면 (x, z, 1, 0) — 수면이 그 둘레에 고리를 그린다. 떠 있거나 물 밖이면 0.
/// 그리기 밖의 순수한 셈.
pub(super) fn wader(ground: Option<&crate::ground::Ground>, feet: Vec3) -> Vec4 {
    match ground {
        Some(g) if g.wet(feet) && feet.y - g.height(feet) < 0.05 => vec4(feet.x, feet.z, 1.0, 0.0),
        _ => Vec4::ZERO,
    }
}

/// 물에 비친 불빛(0322)의 불 고르기: 불빛 그림자와 같은 잣대(카메라가 보는 곳 `focus`에 닿는 몫)로 둥근 빛 둘을 골라
/// **월드 자리**로 돌려준다 — 수면은 화면이 아니라 월드에서 거울 자리를 셈한다. 세기 `k`가 0이면 불을 싣지 않는다.
/// 그리기 밖의 순수한 셈이다 — 시험이 붙는다.
pub(super) fn water_lights(
    lights: &[crate::stage::Light],
    focus: Vec3,
    eye: Vec3,
    k: f32,
) -> WaterLights {
    let mut out = [Vec4::ZERO; 2 + 2 * FIRE_COUNT];
    out[0] = eye.extend(k);
    if k <= 0.0 {
        return out;
    }
    let mut best = [(0.0f32, usize::MAX); FIRE_COUNT];
    for (i, li) in lights.iter().enumerate() {
        if li.shaft {
            continue;
        }
        let reach = 1.0 - (li.pos - focus).length() / (li.radius * 1.6);
        if reach <= best[FIRE_COUNT - 1].0 {
            continue;
        }
        let mut at = FIRE_COUNT - 1;
        while at > 0 && best[at - 1].0 < reach {
            best[at] = best[at - 1];
            at -= 1;
        }
        best[at] = (reach, i);
    }
    for (n, (_, i)) in best.into_iter().enumerate() {
        if let Some(li) = lights.get(i) {
            out[1 + n] = li.pos.extend(li.radius);
            out[1 + FIRE_COUNT + n] = vec4(li.color.r, li.color.g, li.color.b, 0.0);
        }
    }
    out
}

impl Renderer {
    /// 불빛 그림자(0321)의 프레임 값: 가까운 불 둘(`pick_fires`)과 진하기 `k`(0이면 끈다)를 마무리 패스가 읽게 둔다.
    pub(super) fn aim_fires(&mut self, cam: &Camera, time: f32, k: f32, haze: f32) {
        self.fires = [Vec4::ZERO; FIRE_COUNT];
        self.lens.z = k;
        // 아지랑이(0332)도 같은 불을 읽는다 — 그림자를 꺼도 불은 고른다.
        if k <= 0.0 && haze <= 0.0 {
            return;
        }
        if let Some((_, sc)) = &self.scenery {
            self.fires = pick_fires(&sc.lights, cam.view.look, self.view_proj, time);
        }
    }

    /// 싸움의 빛(0329)의 프레임 값: 월드의 빛 덩이 · 마당 가운데 가까운 둘을 마무리 패스가 읽게 둔다(`k` 0이면 끈다).
    pub(super) fn aim_sparks(&mut self, cam: &Camera, w: &World, alpha: f32, k: f32) {
        self.sparks = ([Vec4::ZERO; SPARK_COUNT], [Vec4::ZERO; SPARK_COUNT]);
        if k > 0.0 {
            self.sparks = pick_sparks(&sparks(w, alpha), cam.view.look, self.view_proj, k);
        }
    }

    /// 화면을 미는 것들(0332)의 프레임 값: 충격파 둘 · 아지랑이의 세기와 시각. 세기가 0이면 그 갈래는 끈다.
    pub(super) fn aim_bend(&mut self, v: &View, feet: Vec3, gain: f32) {
        use crate::tuning::P;
        let t = v.t;
        self.shocks = ([Vec4::ZERO; SHOCK_COUNT], Vec4::ZERO);
        if t[P::RenderShockBend] * gain > 0.0 {
            // 카메라의 오른쪽을 땅에 누인 쪽(보는 쪽 × 위).
            let f = v.cam.view.look - v.cam.view.pos;
            let flat = vec3(-f.z, 0.0, f.x).normalize_or_zero();
            self.shocks = pick_shocks(
                &shocks(&v.fx.marks, feet),
                self.view_proj,
                flat,
                t[P::RenderShockBend],
            );
        }
        // 아지랑이의 시각은 길게 가도 정밀도를 잃지 않게 접는다(물결 둘의 공통 주기 근처).
        self.bend = vec4(
            HEAT_PUSH * t[P::RenderHeatHaze] * gain,
            v.world.time % 628.318_5,
            0.0,
            0.0,
        );
    }

    pub(super) fn horizon_haze(&self, t: &Tuning, fwd: Vec3, weight: f32, iw: u32, ih: u32) {
        // 지평선 아지랑이(0012): 렌더 타깃 위쪽을 하늘빛으로 옅게 — 화면에 고정된 수평 띠라 땅 돌리기 중에도 기울지 않는다.
        // 하늘이 보이는 숄더뷰에서는 아지랑이를 걷는다(0063 E2): 화면 위 = 하늘이라 띠가 달·산등성이를 지운다.
        // 내려다보는 쿼터뷰(화면 위 = 먼 땅)에서만 다 — 카메라 숙임으로 부드럽게(전환 중에도 튀지 않게).
        // 숄더뷰·락온은 숙여도 걷는다(`Camera::haze_weight` — 숙인 숄더뷰가 쿼터뷰의 숙임에 닿아 위쪽이 뿌옇게 덮였다, 2026-11-23).
        let haze = t[crate::tuning::P::Haze] * haze_by_pitch(fwd.y) * weight;
        if haze > 0.0 {
            set_camera(&Camera2D {
                zoom: vec2(2.0 / iw as f32, 2.0 / ih as f32),
                target: vec2(iw as f32 * 0.5, ih as f32 * 0.5),
                render_target: Some(self.rt.clone()),
                ..Default::default()
            });
            draw_haze(iw as f32, ih as f32, haze, self.backdrop.env.sky[0]);
        }
    }
}
