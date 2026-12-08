//! 손으로 놓은 점을 지나는 곡선(0328): Path of Exile이 셰이더의 `smoothstep` · `pow` 사슬 대신 쓰는 "곡선 조회 텍스처"의 CPU 판.
//! 조절점 몇 개(`x`가 커지는 차례)를 단조 3차 보간(Fritsch–Carlson)으로 잇는다 — 점 사이에서 넘치거나 되돌아가지 않는다.
//! 이 게임은 색 · 결을 굽는 쪽이라 곡선을 텍스처로 읽지 않고, 굽는 자리(결 텍스처의 높이 · 접촉 지우기의 몫)에서 바로 읽는다.
//! 그리기 밖의 순수한 셈 — 시험이 붙는다.

/// 조절점을 지나는 단조 곡선. 범위 밖은 끝 값으로 이어진다.
pub struct Curve<const N: usize> {
    pts: [(f32, f32); N],
    /// 조절점마다의 기울기(단조가 깨지지 않게 누른 것).
    slope: [f32; N],
}

impl<const N: usize> Curve<N> {
    /// `pts`는 `x`가 엄격히 커지는 차례여야 한다(둘 이상).
    pub fn new(pts: [(f32, f32); N]) -> Self {
        assert!(N >= 2, "a curve needs two points");
        let mut d = [0.0f32; N];
        for (i, s) in d.iter_mut().enumerate().take(N - 1) {
            let (a, b) = (pts[i], pts[i + 1]);
            assert!(b.0 > a.0, "curve points must run left to right");
            *s = (b.1 - a.1) / (b.0 - a.0);
        }
        let mut slope = [0.0f32; N];
        slope[0] = d[0];
        slope[N - 1] = d[N - 2];
        for i in 1..N - 1 {
            // 양옆 기울기의 부호가 다르면(꼭대기 · 골) 평평하게 — 넘치지 않는다.
            slope[i] = if d[i - 1] * d[i] <= 0.0 {
                0.0
            } else {
                (d[i - 1] + d[i]) * 0.5
            };
        }
        // Fritsch–Carlson: 기울기가 구간 기울기의 세 배를 넘지 않게 누른다.
        for i in 0..N - 1 {
            if d[i] == 0.0 {
                slope[i] = 0.0;
                slope[i + 1] = 0.0;
                continue;
            }
            let (a, b) = (slope[i] / d[i], slope[i + 1] / d[i]);
            let s = a * a + b * b;
            if s > 9.0 {
                let k = 3.0 / s.sqrt();
                slope[i] = k * a * d[i];
                slope[i + 1] = k * b * d[i];
            }
        }
        Curve { pts, slope }
    }

    pub fn at(&self, x: f32) -> f32 {
        if x <= self.pts[0].0 {
            return self.pts[0].1;
        }
        if x >= self.pts[N - 1].0 {
            return self.pts[N - 1].1;
        }
        let i = (0..N - 1).find(|i| x < self.pts[i + 1].0).unwrap_or(N - 2);
        let (a, b) = (self.pts[i], self.pts[i + 1]);
        let h = b.0 - a.0;
        let t = (x - a.0) / h;
        let (t2, t3) = (t * t, t * t * t);
        (2.0 * t3 - 3.0 * t2 + 1.0) * a.1
            + (t3 - 2.0 * t2 + t) * h * self.slope[i]
            + (-2.0 * t3 + 3.0 * t2) * b.1
            + (t3 - t2) * h * self.slope[i + 1]
    }

    /// 0..1을 `n` 칸으로 고르게 읽은 표(조회 텍스처의 한 줄).
    pub fn table(&self, n: usize) -> Vec<f32> {
        (0..n)
            .map(|i| self.at(i as f32 / (n - 1).max(1) as f32))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_curve_passes_through_its_points_and_holds_the_end_values_outside() {
        let c = Curve::new([(0.0, 0.2), (0.3, 0.9), (0.7, 1.0), (1.0, 0.1)]);
        for (x, y) in [(0.0, 0.2), (0.3, 0.9), (0.7, 1.0), (1.0, 0.1)] {
            assert!((c.at(x) - y).abs() < 1e-5, "{x}: {}", c.at(x));
        }
        assert_eq!(c.at(-3.0), 0.2);
        assert_eq!(c.at(9.0), 0.1);
    }

    #[test]
    fn a_curve_never_overshoots_between_points() {
        // 가파르게 오른 뒤 평평한 점들: 보통의 3차 보간은 평평한 곳에서 1을 넘는다.
        let c = Curve::new([(0.0, 0.0), (0.1, 0.0), (0.2, 1.0), (0.6, 1.0), (1.0, 1.0)]);
        let t = c.table(201);
        assert!(t.iter().all(|v| (-1e-4..=1.0 + 1e-4).contains(v)));
        // 오르는 점들은 내내 오른다.
        let up = Curve::new([(0.0, 0.0), (0.2, 0.05), (0.5, 0.8), (1.0, 1.0)]);
        let t = up.table(101);
        assert!(t.windows(2).all(|w| w[1] >= w[0] - 1e-5));
    }

    #[test]
    fn a_table_reads_the_curve_from_end_to_end() {
        let c = Curve::new([(0.0, 1.0), (1.0, 0.0)]);
        let t = c.table(5);
        assert_eq!(t.len(), 5);
        for (i, v) in t.iter().enumerate() {
            assert!((v - (1.0 - i as f32 * 0.25)).abs() < 1e-5);
        }
    }
}
