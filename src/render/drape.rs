//! 땅 높낮이를 따라 접는 바닥 그림(0083): 원판·부채꼴·고리·띠·선.
use super::*;
use crate::det::Det;

/// 바닥 그림을 땅 높낮이에 접는 것(2026-11-06): 점마다 그 자리의 땅 높이(경사로·턱 — `Ground::height_in`, 벽·격자 밖이면 적의 발 높이)
/// 위로 들어 올리고, 면은 `DRAPE_STEP`마다 잘게 나눠 턱에서 꺾이게 한다. 땅이 없으면(아레나) 발 높이 평면 그대로.
pub(super) struct Drape<'a> {
    pub(super) ground: Option<&'a crate::ground::Ground>,
}

/// 빛 웅덩이의 사라짐(0325): 반지름의 몫 `u`에서의 진하기 — 가운데 1, 가장자리 0, 가장자리에서 기울기도 0(`(1 − u²)²`).
pub(super) fn pool_fade(u: f32) -> f32 {
    let k = 1.0 - u.clamp(0.0, 1.0).powi(2);
    k * k
}

/// 접는 칸 크기(m) — 턱 둘레의 기울어진 삼각형이 이보다 좁다.
const DRAPE_STEP: f32 = 0.3;

impl Drape<'_> {
    /// 점 (x, z)의 땅 높이(벽·격자 밖·땅 없음이면 None).
    fn ground_at(&self, x: f32, z: f32) -> Option<f32> {
        let p = vec3(x, 0.0, z);
        self.ground
            .and_then(|g| g.cell_of(p).and_then(|(cx, cz)| g.height_in(cx, cz, p)))
    }

    /// 그림 가운데 `c`가 그 자리 땅보다 얼마나 위인가(0083): 발밑 표시는 0, 가슴 높이 휘두름 부채꼴은 0.9 — 그 높이를 지키며 땅을 따라 접는다.
    pub(super) fn rise(&self, c: Vec3) -> f32 {
        self.ground_at(c.x, c.z).map_or(0.0, |g| c.y - g)
    }

    /// 점 (x, z)의 땅 높이 + `lift`. `base` = 그 그림의 기준(적의 발) — 벽·격자 밖이면 그것.
    pub(super) fn at(&self, x: f32, z: f32, base: f32, lift: f32) -> Vec3 {
        let y = self.ground_at(x, z).unwrap_or(base);
        vec3(x, y + lift, z)
    }

    /// 그림자(땅을 따라, 진하기 `k`배).
    pub(super) fn shadow_k(&self, p: Vec3, r: f32, k: f32) {
        self.sector(p, r, 0.0, 360.0, Color::new(0.0, 0.0, 0.0, 0.35 * k));
    }

    pub(super) fn shadow(&self, p: Vec3, r: f32) {
        self.shadow_k(p, r, 1.0);
    }

    fn mesh(vertices: Vec<Vertex>, indices: Vec<u16>) {
        draw_mesh(&Mesh {
            vertices,
            indices,
            texture: None,
        });
    }

    /// 부채꼴 면(가운데 `c`, 반지름 `r`): 반지름·각을 잘게 나눈 격자.
    pub(super) fn sector(&self, c: Vec3, r: f32, yaw: f32, arc: f32, col: Color) {
        self.disc(c, r, yaw, arc, &|_| col);
    }

    /// 바닥의 빛 웅덩이(0325): 가운데 `col` → 가장자리로 사라지는 원판(`pool_fade`) — 테두리가 또렷한 원판은 빛이 아니라 깔개로 읽힌다.
    pub(super) fn pool(&self, c: Vec3, r: f32, col: Color) {
        self.disc(c, r, 0.0, 360.0, &|u| {
            Color::new(col.r, col.g, col.b, col.a * pool_fade(u))
        });
    }

    /// `sector` · `pool`의 속: 반지름의 몫 `u`(0 = 가운데 · 1 = 가장자리)마다의 색.
    fn disc(&self, c: Vec3, r: f32, yaw: f32, arc: f32, ink: &dyn Fn(f32) -> Color) {
        if r <= 1e-3 {
            return;
        }
        let n = ((arc / 10.0).ceil() as usize).clamp(3, 48);
        let m = ((r / DRAPE_STEP).ceil() as usize).clamp(1, 24);
        let half = arc.to_radians() * 0.5;
        let mut v = Vec::with_capacity((n + 1) * m + 1);
        let mut idx = Vec::with_capacity(n * m * 6);
        let up = 0.02 + self.rise(c);
        let cv = self.at(c.x, c.z, c.y, up);
        v.push(Vertex::new(cv.x, cv.y, cv.z, 0.0, 0.0, ink(0.0)));
        for j in 1..=m {
            let u = j as f32 / m as f32;
            let (rr, col) = (r * u, ink(u));
            for i in 0..=n {
                let a = yaw - half + arc.to_radians() * (i as f32 / n as f32);
                let (s, k) = a.sin_cos_d();
                let q = self.at(c.x + s * rr, c.z + k * rr, c.y, up);
                v.push(Vertex::new(q.x, q.y, q.z, 0.0, 0.0, col));
            }
        }
        let row = |j: usize, i: usize| (1 + (j - 1) * (n + 1) + i) as u16;
        for i in 0..n {
            idx.extend_from_slice(&[0, row(1, i), row(1, i + 1)]);
        }
        for j in 2..=m {
            for i in 0..n {
                let (a, b, c2, d) = (row(j - 1, i), row(j - 1, i + 1), row(j, i), row(j, i + 1));
                idx.extend_from_slice(&[a, c2, d, a, d, b]);
            }
        }
        Self::mesh(v, idx);
    }

    /// 부채꼴 테두리 띠(폭 0.12m). 부채꼴이면 양 옆 변도.
    pub(super) fn ring(&self, c: Vec3, r: f32, yaw: f32, arc: f32, col: Color) {
        if r <= 1e-3 {
            return;
        }
        self.band(c, r - TELE_RING_W, r, yaw, arc, col);
        if arc < 360.0 {
            let half = arc.to_radians() * 0.5;
            for a in [yaw - half, yaw + half] {
                let (s, k) = a.sin_cos_d();
                self.line(c, c + vec3(s * r, 0.0, k * r), col);
            }
        }
    }

    /// 둘레의 띠 `r0..r1`(옆변 없이 — 부채꼴이면 호만).
    pub(super) fn band(&self, c: Vec3, r0: f32, r: f32, yaw: f32, arc: f32, col: Color) {
        let n = ((arc / 10.0).ceil() as usize)
            .max((arc.to_radians() * r / DRAPE_STEP).ceil() as usize)
            .clamp(3, 96);
        let half = arc.to_radians() * 0.5;
        let mut v = Vec::with_capacity((n + 1) * 2);
        let mut idx = Vec::with_capacity(n * 6);
        let up = 0.03 + self.rise(c);
        for i in 0..=n {
            let a = yaw - half + arc.to_radians() * (i as f32 / n as f32);
            let (s, k) = a.sin_cos_d();
            for rr in [r0, r] {
                let q = self.at(c.x + s * rr, c.z + k * rr, c.y, up);
                v.push(Vertex::new(q.x, q.y, q.z, 0.0, 0.0, col));
            }
        }
        for i in 0..n {
            let b = (i * 2) as u16;
            idx.extend_from_slice(&[b, b + 1, b + 2, b + 1, b + 3, b + 2]);
        }
        Self::mesh(v, idx);
    }

    /// 둘레를 날름거리는 불길(0356 — 놓인 위험): 반지름 `r`의 둘레에 `lens.len()`개의 뾰족한 혀를 바깥으로. 혀마다 가운데 줄의
    /// 밑동만 `base`이고 양옆 · 끝 · 안쪽 뿌리는 투명으로 사라진다 — 빛은 끝이 사라져야 빛이다(0325 · KB "빛나는 것은 테두리 없이":
    /// 모서리가 또렷한 삼각형은 톱니 스티커로 읽혔다). 매끈한 원은 표지 · 장판으로 읽혀서 위험은 뾰족한 가장자리로 말한다.
    /// `wide`는 밑동 반폭(혀 사이 간격의 몫 — 1이면 이웃 혀의 밑동까지 닿아 둘레가 이어진다).
    pub(super) fn tongues(&self, c: Vec3, r: f32, lens: &[f32], wide: f32, base: Color) {
        let n = lens.len();
        if n == 0 || r <= 1e-3 {
            return;
        }
        let step = std::f32::consts::TAU / n as f32;
        let up = 0.035 + self.rise(c);
        let clear = Color::new(base.r, base.g, base.b, 0.0);
        let mut v = Vec::with_capacity(n * 5);
        let mut idx = Vec::with_capacity(n * 12);
        for (i, &len) in lens.iter().enumerate() {
            let a = i as f32 * step;
            let pt = |ang: f32, rr: f32| {
                let (s, k) = ang.sin_cos_d();
                self.at(c.x + s * rr, c.z + k * rr, c.y, up)
            };
            // 밑동 가운데만 밝다 — 양옆(이웃 혀와 겹친다) · 끝 · 둘레 안쪽의 뿌리는 0.
            let ring = [
                (pt(a - step * wide, r), clear),
                (pt(a, r), base),
                (pt(a + step * wide, r), clear),
                (pt(a, r + len), clear),
                (pt(a, r - len * 0.5), clear),
            ];
            let b = v.len() as u16;
            for (q, col) in ring {
                v.push(Vertex::new(q.x, q.y, q.z, 0.0, 0.0, col));
            }
            // 바깥 둘(밑동 → 끝), 안쪽 둘(밑동 → 뿌리).
            idx.extend_from_slice(&[b, b + 1, b + 3, b + 1, b + 2, b + 3]);
            idx.extend_from_slice(&[b, b + 4, b + 1, b + 1, b + 4, b + 2]);
        }
        Self::mesh(v, idx);
    }

    /// 가장자리가 사라지는 얼룩(0356 — 그을린 자리): 반지름의 몫 `edge`부터 바깥으로 0이 된다. 또렷한 원판(`sector`)은 깔개로 읽힌다.
    pub(super) fn stain(&self, c: Vec3, r: f32, edge: f32, col: Color) {
        self.disc(c, r, 0.0, 360.0, &|u| {
            let k = ((1.0 - u) / (1.0 - edge).max(1e-3)).clamp(0.0, 1.0);
            Color::new(col.r, col.g, col.b, col.a * k * k * (3.0 - 2.0 * k))
        });
    }

    /// 띠 면(시작 `p`, 방향 `dir`, 길이 `len`, 폭 `w`): 길이를 잘게 나눈 띠.
    pub(super) fn lane(&self, p: Vec3, dir: Vec3, len: f32, w: f32, col: Color) {
        if w <= 1e-3 || len <= 1e-3 {
            return;
        }
        let side = vec3(-dir.z, 0.0, dir.x) * (w * 0.5);
        let n = ((len / DRAPE_STEP).ceil() as usize).clamp(1, 96);
        let mut v = Vec::with_capacity((n + 1) * 2);
        let mut idx = Vec::with_capacity(n * 6);
        let up = 0.02 + self.rise(p);
        for i in 0..=n {
            let o = p + dir * (len * i as f32 / n as f32);
            for q in [o - side, o + side] {
                let q = self.at(q.x, q.z, p.y, up);
                v.push(Vertex::new(q.x, q.y, q.z, 0.0, 0.0, col));
            }
        }
        for i in 0..n {
            let b = (i * 2) as u16;
            idx.extend_from_slice(&[b, b + 1, b + 3, b, b + 3, b + 2]);
        }
        Self::mesh(v, idx);
    }

    /// 띠의 테두리를 면으로(0338 — 사장 2026-12-08 "돌진공격 차오르는건 외곽선이 없어서 끝지점을 알수 없음"): 원판의 테(`ring`)와
    /// 같은 굵기 `band`의 변 셋 + 굵기 `end`의 먼 마구리(길의 끝 — 굵은 가로대로 읽힌다) — 한 화소 선(`lane_edge`)은 낮은 내부
    /// 해상도 · 옅은 잉크에서 보이지 않았다. 변끼리는 겹치지 않는다(겹치면 모서리만 진해진다): 긴 두 변은 먼 마구리 앞까지, 가까운
    /// 마구리는 그 사이만, 먼 마구리는 폭 전체.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn lane_border(
        &self,
        p: Vec3,
        dir: Vec3,
        len: f32,
        w: f32,
        band: f32,
        end: f32,
        col: Color,
    ) {
        let band = band.min(w * 0.5).min(len * 0.5);
        if band <= 1e-3 {
            return;
        }
        let end = end.clamp(band, len * 0.5);
        let side = vec3(-dir.z, 0.0, dir.x) * ((w - band) * 0.5);
        self.lane(p - side, dir, len - end, band, col);
        self.lane(p + side, dir, len - end, band, col);
        self.lane(p, dir, band, w - band * 2.0, col);
        self.lane(p + dir * (len - end), dir, end, w, col);
    }

    pub(super) fn lane_edge(&self, p: Vec3, dir: Vec3, len: f32, w: f32, col: Color) {
        let side = vec3(-dir.z, 0.0, dir.x) * (w * 0.5);
        let (a, b) = (p - side, p + side);
        let (c, d) = (b + dir * len, a + dir * len);
        // 높이는 띠의 시작 `p`(적의 발)에서 — 모서리가 낮은 단 위에 걸려도 그 자리 땅을 따른다.
        let up = 0.04 + self.rise(p);
        for (x, z) in [(a, b), (b, c), (c, d), (d, a)] {
            self.line_up(x, z, col, up);
        }
    }

    /// 땅에 접힌 선(잘게 나눈 선분들). 땅 위 높이는 `a`에서 잰다.
    pub(super) fn line(&self, a: Vec3, b: Vec3, col: Color) {
        self.line_up(a, b, col, 0.04 + self.rise(a));
    }

    /// 땅에 접힌 선, 땅 위 `up`만큼.
    fn line_up(&self, a: Vec3, b: Vec3, col: Color, up: f32) {
        let n = (((b - a).length() / DRAPE_STEP).ceil() as usize).clamp(1, 96);
        let mut prev = self.at(a.x, a.z, a.y, up);
        for i in 1..=n {
            let q = a.lerp(b, i as f32 / n as f32);
            let cur = self.at(q.x, q.z, a.y, up);
            line(prev, cur, col);
            prev = cur;
        }
    }
}
