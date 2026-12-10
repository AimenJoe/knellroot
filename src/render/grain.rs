//! 표면의 결(0328): 정점 색 한 장이던 돌 · 흙에 **화소 크기의 결**을 입힌다 — 텍스처 한 장을 셈으로 만들고, 셰이더가 월드 자리에서
//! 육각마다 다른 자리 · 방향으로 읽어 섞는다(되풀이가 안 보인다). 높이의 기울기로 달 · 불 쪽이 밝은 돋음을 얹고, 돌에는 가는 금.
//! 여기는 텍스처의 화소(그리기 밖의 순수한 셈 — 시험이 붙는다)와 굽는 쪽이 정점에 싣는 종류.
use crate::curve::Curve;
use macroquad::prelude::*;

/// 결 텍스처의 한 변(화소) — 한 장이 `GRAIN_SPAN` m를 덮는다: 화소 하나 ≈ 3cm ≈ 내부 해상도의 한 화소(텍셀 밀도 = 화면 화소).
pub(super) const GRAIN_TEX: usize = 128;
/// 텍스처 한 장이 덮는 길이(m) — 셰이더의 `GS`(= 1 / 이 값)와 같아야 한다(시험이 본다).
#[cfg(test)]
pub(super) const GRAIN_SPAN: f32 = 4.0;
/// 기울기 칸에 담을 때의 곱(높이 차 / 화소 → 0.5 ± 0.5).
const GRAD_GAIN: f32 = 4.0;
/// 금의 칸 수(한 변) — 금 하나의 길이가 이 칸의 변쯤이다.
const CRACK_CELLS: usize = 6;
/// 티끌(한 화소 남짓의 얕은 자국 — 거친 면의 잔 알갱이)과 이 빠진 자국(드문드문 조금 큰 것)의 수 · 반지름(화소) · 깊이.
/// 큰 자국이 많고 깊으면 돌이 아니라 구멍 뚫린 부석으로 읽힌다(처음 지은 것이 그랬다).
const FLECKS: (usize, f32, f32, f32, f32) = (260, 0.7, 1.3, 0.08, 0.2);
const CHIPS: (usize, f32, f32, f32, f32) = (14, 1.8, 3.0, 0.12, 0.22);

/// 결의 세기(연구소 `render.grain` · `render.cracks`가 곱한다): 돌 · 흙의 결, 금, 돋음(기울기 × 빛).
pub(super) const STONE_K: f32 = 0.9;
pub(super) const SOIL_K: f32 = 0.8;
pub(super) const CRACK_K: f32 = 0.45;
pub(super) const RELIEF: f32 = 0.32;

/// 결 텍스처의 화소(이어 붙는다): r = 높이(평평한 면에 군데군데 패인 자국 — 평균 0.5), g · b = 높이의 기울기(u · v 쪽, 0.5가 평평),
/// a = 금까지의 거리(0 = 금 위 — 곧은 보로노이 칸의 경계).
pub(super) fn grain_pixels() -> Vec<u8> {
    let n = GRAIN_TEX;
    let mut seed = 0x51ED_270Bu32;
    let mut rnd = move || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 8) as f32 / 16_777_216.0
    };
    // 이어 붙는 값 잡음 넷: 파장 1m · 50cm · 25cm · 12.5cm(화소 넷 — 그보다 잔 결은 화면에서 잡음이다).
    let octaves: Vec<(usize, f32, Vec<f32>)> =
        [(4usize, 0.26f32), (8, 0.30), (16, 0.27), (32, 0.17)]
            .into_iter()
            .map(|(p, a)| (p, a, (0..p * p).map(|_| rnd()).collect()))
            .collect();
    let noise = |x: f32, y: f32| -> f32 {
        octaves
            .iter()
            .map(|(p, a, g)| {
                let (fx, fy) = (x / n as f32 * *p as f32, y / n as f32 * *p as f32);
                let (ix, iy) = (fx.floor() as usize, fy.floor() as usize);
                let s = |t: f32| t * t * (3.0 - 2.0 * t);
                let (tx, ty) = (s(fx - ix as f32), s(fy - iy as f32));
                let at = |i: usize, j: usize| g[(j % p) * p + i % p];
                let top = at(ix, iy) + (at(ix + 1, iy) - at(ix, iy)) * tx;
                let bot = at(ix, iy + 1) + (at(ix + 1, iy + 1) - at(ix, iy + 1)) * tx;
                a * (top + (bot - top) * ty)
            })
            .sum()
    };
    let mut pits: Vec<(f32, f32, f32, f32)> = Vec::new();
    for (count, r0, r1, d0, d1) in [FLECKS, CHIPS] {
        for _ in 0..count {
            pits.push((
                rnd() * n as f32,
                rnd() * n as f32,
                r0 + (r1 - r0) * rnd(),
                d0 + (d1 - d0) * rnd(),
            ));
        }
    }
    // 감싸 잰 거리(이어 붙게).
    let wrap = |d: f32| {
        let d = d.abs();
        d.min(n as f32 - d)
    };
    // 높이의 꼴(곡선 조회 — `curve.rs`): 높은 쪽은 눌러 평평한 면으로, 낮은 쪽은 벌려 패인 자국으로. 돌은 고른 잡음이 아니다.
    let shape = Curve::new([
        (0.0, 0.04),
        (0.35, 0.36),
        (0.55, 0.62),
        (0.75, 0.79),
        (1.0, 0.9),
    ]);
    let mut h = vec![0.0f32; n * n];
    for y in 0..n {
        for x in 0..n {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let mut v = noise(px, py);
            for (cx, cy, r, depth) in &pits {
                let d = (wrap(px - cx).powi(2) + wrap(py - cy).powi(2)).sqrt() / r;
                if d < 1.0 {
                    let k = 1.0 - d * d;
                    v -= depth * k * k;
                }
            }
            h[y * n + x] = shape.at(v.clamp(0.0, 1.0));
        }
    }
    // 평균을 0.5로 — 결이 면을 밝히지도 어둡히지도 않는다.
    let mean = h.iter().sum::<f32>() / h.len() as f32;
    for v in &mut h {
        *v = (*v - mean + 0.5).clamp(0.0, 1.0);
    }
    // 금: 흩은 격자 씨앗의 보로노이 — 가장 가까운 두 씨앗까지의 거리 차(0 = 칸의 경계). 물 그물(`ripple_pixels`)과 달리 휘지 않는다
    // (돌의 금은 곧게 꺾인다).
    let g = CRACK_CELLS;
    let seeds: Vec<Vec2> = (0..g * g)
        .map(|i| {
            let (cx, cy) = ((i % g) as f32, (i / g) as f32);
            vec2(cx + 0.1 + 0.8 * rnd(), cy + 0.1 + 0.8 * rnd())
        })
        .collect();
    let mut out = Vec::with_capacity(n * n * 4);
    let at = |x: usize, y: usize| h[(y % n) * n + x % n];
    for y in 0..n {
        for x in 0..n {
            let p = vec2(x as f32 + 0.5, y as f32 + 0.5) * (g as f32 / n as f32);
            let (cx, cy) = (p.x.floor() as i64, p.y.floor() as i64);
            let (mut d1, mut d2) = (f32::MAX, f32::MAX);
            for oy in -2..=2i64 {
                for ox in -2..=2i64 {
                    let (qx, qy) = (cx + ox, cy + oy);
                    let (wx, wy) = (qx.rem_euclid(g as i64), qy.rem_euclid(g as i64));
                    let s = seeds[wy as usize * g + wx as usize]
                        + vec2((qx - wx) as f32, (qy - wy) as f32);
                    let d = (s - p).length();
                    if d < d1 {
                        d2 = d1;
                        d1 = d;
                    } else if d < d2 {
                        d2 = d;
                    }
                }
            }
            // 가운데 차분의 기울기(감싸서 — 이음매에서도 이어진다).
            let dx = (at(x + 1, y) - at(x + n - 1, y)) * 0.5;
            let dy = (at(x, y + 1) - at(x, y + n - 1)) * 0.5;
            let enc = |v: f32| ((0.5 + v * GRAD_GAIN).clamp(0.0, 1.0) * 255.0).round() as u8;
            out.extend_from_slice(&[
                (at(x, y) * 255.0).round() as u8,
                enc(dx),
                enc(dy),
                ((d2 - d1).clamp(0.0, 1.0) * 255.0) as u8,
            ]);
        }
    }
    out
}

/// 결의 유니폼(`GrainK`): 돌 결 · 흙 결 · 금의 세기, 그리고 1m 앞에서 화소 하나가 덮는 너비(m — 셰이더가 거리로 곱해 화소의
/// 발자국을 안다: 미분 확장 없이 결을 멀리서 지우고 금을 화소 너비로 거른다). `half_tan` = 세로 시야각 반의 탄젠트, `rows` = 내부 줄 수.
pub(super) fn grain_uniform(stone: f32, soil: f32, cracks: f32, half_tan: f32, rows: f32) -> Vec4 {
    vec4(stone, soil, cracks, 2.0 * half_tan / rows.max(1.0))
}

/// 돋음을 비추는 달(`Moon`): 달 쪽(단위 벡터) · 돋음의 세기.
pub(super) fn moon_uniform(relief: f32) -> Vec4 {
    super::LIGHT_DIR.normalize().extend(relief)
}

/// 화소의 발자국(m)으로 본 결의 몫 — 셰이더의 `gfade`와 같은 식: 화소가 결의 가장 잔 파장(화소 넷 = 12.5cm)의 반을 넘으면 결이
/// 깜박이는 잡음이 되니 그 전에 지운다.
#[cfg(test)]
pub(super) fn fade(footprint: f32) -> f32 {
    (2.0 - footprint / 0.045).clamp(0.0, 1.0)
}

/// 화소 너비 `f`로 거른 선(반폭 `w`, 선까지의 거리 `d`)이 그 화소를 덮는 몫 — 셰이더의 `gline`과 같은 식(상자 거르기의 적분).
/// 선이 화소보다 가늘면 옅어질 뿐 깜박이지 않는다.
#[cfg(test)]
pub(super) fn line_cover(d: f32, w: f32, f: f32) -> f32 {
    (((d + 0.5 * f).min(w) - (d - 0.5 * f).max(-w)) / f).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn px() -> Vec<u8> {
        grain_pixels()
    }

    #[test]
    fn the_grain_height_averages_to_the_middle_and_uses_its_range() {
        let p = px();
        let h: Vec<f32> = p.chunks(4).map(|c| c[0] as f32 / 255.0).collect();
        let mean = h.iter().sum::<f32>() / h.len() as f32;
        assert!((mean - 0.5).abs() < 0.02, "mean {mean}");
        let (lo, hi) = h
            .iter()
            .fold((1.0f32, 0.0f32), |(a, b), v| (a.min(*v), b.max(*v)));
        assert!(lo < 0.2 && hi > 0.65, "range {lo}..{hi}");
        // 평평한 면에 패인 자국: 평균보다 높은 화소가 낮은 화소보다 많다(높은 쪽이 눌려 모였다).
        let above = h.iter().filter(|v| **v > 0.5).count();
        assert!(above * 2 > h.len(), "{above} of {}", h.len());
    }

    #[test]
    fn the_grain_slope_channels_are_the_slope_of_the_height_and_wrap_at_the_seam() {
        let p = px();
        let n = GRAIN_TEX;
        let h = |x: usize, y: usize| p[((y % n) * n + x % n) * 4] as f32 / 255.0;
        for (x, y) in [(0, 0), (n - 1, 5), (40, n - 1), (63, 64), (17, 99)] {
            let i = (y * n + x) * 4;
            let dx = (h(x + 1, y) - h(x + n - 1, y)) * 0.5 * GRAD_GAIN;
            let dy = (h(x, y + 1) - h(x, y + n - 1)) * 0.5 * GRAD_GAIN;
            let (gx, gy) = (p[i + 1] as f32 / 255.0 - 0.5, p[i + 2] as f32 / 255.0 - 0.5);
            // 높이 칸은 8비트로 끊겨 있다 — 그 한 단계의 기울기만큼은 어긋난다.
            assert!((gx - dx).abs() < 0.02 && (gy - dy).abs() < 0.02, "{x},{y}");
        }
        // 이음매: 왼쪽 끝과 오른쪽 끝의 높이 차가 안쪽 이웃끼리의 차만큼만 난다.
        let seam: f32 = (0..n).map(|y| (h(0, y) - h(n - 1, y)).abs()).sum::<f32>() / n as f32;
        let inner: f32 = (0..n).map(|y| (h(60, y) - h(61, y)).abs()).sum::<f32>() / n as f32;
        assert!(seam < inner * 2.0 + 0.01, "seam {seam} inner {inner}");
    }

    #[test]
    fn the_crack_channel_is_zero_on_thin_lines_and_grows_into_the_cells() {
        let p = px();
        let a: Vec<f32> = p.chunks(4).map(|c| c[3] as f32 / 255.0).collect();
        let on = a.iter().filter(|v| **v < 0.04).count() as f32 / a.len() as f32;
        assert!((0.02..0.2).contains(&on), "share on the line {on}");
        assert!(
            a.iter().any(|v| *v > 0.5),
            "cell interiors are far from the line"
        );
    }

    #[test]
    fn grain_fades_out_before_a_pixel_outgrows_its_finest_wave() {
        // 쿼터뷰의 방랑자 둘레(화소 하나 ≈ 2.7cm)에서는 다 보이고, 화소가 9cm(가장 잔 파장 12.5cm의 나이퀴스트를 넘는다)면 없다.
        assert_eq!(fade(0.027), 1.0);
        assert_eq!(fade(0.09), 0.0);
        assert!(fade(0.06) > 0.0 && fade(0.06) < 1.0);
        // 유니폼의 넷째 칸: 1m 앞의 화소 너비 — 세로 시야 반 탄젠트 0.5, 360줄이면 1/360m.
        let u = grain_uniform(1.0, 0.8, 0.5, 0.5, 360.0);
        assert!((u.w - 1.0 / 360.0).abs() < 1e-6);
        assert_eq!((u.x, u.y, u.z), (1.0, 0.8, 0.5));
    }

    #[test]
    fn a_filtered_line_thinner_than_a_pixel_dims_instead_of_flickering() {
        // 반폭 0.7cm의 금, 화소 3cm: 금 한가운데에서도 화소의 반쯤만 덮는다 — 그리고 화소를 옮겨 가며 더한 몫은 선의 너비 그대로.
        let (w, f) = (0.007, 0.03);
        let mid = line_cover(0.0, w, f);
        assert!((mid - 2.0 * w / f).abs() < 1e-5, "{mid}");
        let total: f32 = (-40..=40).map(|i| line_cover(i as f32 * f, w, f) * f).sum();
        assert!((total - 2.0 * w).abs() < 1e-4, "{total}");
        // 화소가 선보다 작으면 선 안은 꽉 찬다.
        assert_eq!(line_cover(0.0, 0.05, 0.01), 1.0);
        assert_eq!(line_cover(0.2, 0.05, 0.01), 0.0);
    }

    /// 셰이더의 글과 여기의 수가 같다: 텍스처 한 장의 길이, 굽는 쪽이 싣는 종류(돌 5 · 흙 6 — 셰이더는 4.5 · 5.5에서 가른다),
    /// 그리고 두 재질(바닥 · 지형)이 같은 글을 쓴다.
    #[test]
    fn the_shader_text_agrees_with_the_texture_and_the_baked_kinds() {
        let glsl = grain_glsl!();
        assert!(glsl.contains(&format!("const float GS = {:?};", 1.0 / GRAIN_SPAN)));
        assert!(glsl.contains("step(5.5, kind)"));
        assert!(crate::scenery::GRAIN_STONE > 4.5 && crate::scenery::GRAIN_STONE < 5.5);
        assert!(crate::scenery::GRAIN_SOIL > 5.5);
        // 물의 몫(2~4)과 겹치지 않는다 — 결의 정점은 물결로 오르내리지 않는다(`sway`의 첫 갈래).
        assert!(crate::scenery::GRAIN_STONE > 4.5);
        assert!(sway_glsl!().contains("if (s > 4.5) {"));
        for fs in [
            super::super::terrain::WIND_FS,
            super::super::shadow::FLOOR_FRAGMENT,
        ] {
            assert!(fs.contains("vec3 grained(") && fs.contains("wp.w > 4.5"));
        }
    }

    #[test]
    fn the_moon_uniform_points_at_the_baked_moon() {
        let m = moon_uniform(0.7);
        assert!((m.truncate().length() - 1.0).abs() < 1e-5);
        assert!(m.y > 0.0);
        assert_eq!(m.w, 0.7);
    }
}
