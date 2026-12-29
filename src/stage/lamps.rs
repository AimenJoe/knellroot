//! 화로 곁의 등불(0402): 여섯째 문지기를 이긴 뒤로 모은 잔불의 쓸 곳 — 화로마다 둘레의 자리 셋에 작은 불을 하나씩 놓는다.
//! **보이는 것만 바뀐다**: 능력치 · 충돌 · 적 · 쉬기는 등불을 모른다.
//!
//! - 놓을 자리는 늘 하나(다음 자리)다 — 고르는 창이 없다. 셋이 다 차면 가장 오래된 자리부터 다른 빛으로 바뀐다(끝없는 쓸 곳,
//!   KB `roguelite-economy-check` "돌려 바꾸기").
//! - 기록은 화로마다 놓은 수 하나(`Progress::lamps`) — 어느 자리에 어느 빛인지는 그 수에서 나온다.
use super::Level;
use crate::det::Det;
use crate::tuning::{LAMP_COST, LAMP_REACH};
use crate::world::Aabb;
use macroquad::prelude::{vec2, vec3, Vec3};

/// 화로 하나의 등불 자리.
pub const SPOTS: usize = 3;
/// 빛의 갈래(차례로 돈다): 호박 · 젖빛 · 이끼.
pub const HUES: usize = 3;
/// 등불이 열리는 문지기(지역 번호, 0부터): 여섯째 지역 — 다 깨는 첫 판이 레벨 상한에 닿는 자리(0340).
pub const AFTER: usize = 5;

/// 자리를 찾는 거리(화로에서 m — 가까운 것부터). 쉬는 자리(`REST_REACH`)의 바깥쪽 가장자리.
const RADII: [f32; 4] = [2.7, 3.0, 3.3, 2.4];
/// 바라는 방향(도 — 0 = 남쪽(카메라 쪽), 시계 반대): 화로 뒤 양옆과 앞. 앞의 것은 다시 일어서는 자리(남쪽 1.4m)를 비킨다.
const WANT: [f32; SPOTS] = [135.0, 225.0, 40.0];
const STEP: f32 = 15.0;
/// 벽 · 소품에서 떨어지는 거리, 등불끼리 떨어지는 거리, 화로와의 높이 차(m).
const CLEAR: f32 = 0.45;
const APART: f32 = 2.4;
const LEVEL_WITHIN: f32 = 0.35;

/// 판의 등불들.
#[derive(Default)]
pub struct Lamps {
    /// 이 기록에서 열렸나(여섯째 문지기를 이겼다 — 앱이 기록에서 채운다).
    pub open: bool,
    /// 화로마다의 자리(차례 = 놓는 차례).
    pub spots: Vec<Vec<Vec3>>,
    /// 화로마다 지금까지 놓은 수.
    pub laid: Vec<u32>,
    /// 곁에 선 다음 자리의 화로.
    pub near: Option<usize>,
    /// 곁이고, 값이 있고, 적이 가깝지 않다 — 이때만 버튼이 등불이 된다.
    pub ready: bool,
    /// 이번 틱에 놓은 화로(앱이 가져간다).
    pub placed: Option<usize>,
}

impl Lamps {
    /// 화로 `h`에 다음으로 놓을 자리.
    pub fn next(&self, h: usize) -> Option<Vec3> {
        let s = self.spots.get(h)?;
        s.get(next_spot(*self.laid.get(h)?, s.len())?).copied()
    }

    /// 놓인 등불들: (자리, 빛의 갈래).
    pub fn lit(&self) -> impl Iterator<Item = (Vec3, usize)> + '_ {
        self.spots.iter().zip(&self.laid).flat_map(|(s, &n)| {
            s.iter()
                .enumerate()
                .filter_map(move |(j, &p)| hue_at(n, j, s.len()).map(|h| (p, h)))
        })
    }

    /// 아직 비어 있는 다음 자리들(꺼진 받침이 서는 곳) — 다 찬 화로에는 없다.
    pub fn empty(&self) -> impl Iterator<Item = Vec3> + '_ {
        (0..self.spots.len())
            .filter(|&h| self.open && (self.laid[h] as usize) < self.spots[h].len())
            .filter_map(|h| self.next(h))
    }

    /// 곁의 화로가 다 찼나(다음 것은 빛을 바꾼다).
    pub fn full(&self, h: usize) -> bool {
        self.laid[h] as usize >= self.spots[h].len()
    }

    pub(super) fn scan(&mut self, pp: Vec3, embers: u32, safe: bool) {
        self.near = (0..self.spots.len()).filter(|_| self.open).find(|&h| {
            self.next(h)
                .is_some_and(|p| vec2(p.x - pp.x, p.z - pp.z).length() <= LAMP_REACH)
        });
        self.ready = self.near.is_some() && safe && embers >= LAMP_COST;
    }
}

/// `n`개 놓은 뒤의 다음 자리(차례로 돈다).
fn next_spot(n: u32, spots: usize) -> Option<usize> {
    (spots > 0).then(|| n as usize % spots)
}

/// `n`개 놓았을 때 자리 `j`의 빛(아직 안 놓았으면 없음): 그 자리에 놓은 횟수마다 다음 갈래로.
fn hue_at(n: u32, j: usize, spots: usize) -> Option<usize> {
    let times = (n as usize + spots - 1 - j) / spots;
    times.checked_sub(1).map(|t| t % HUES)
}

/// 화로 둘레의 등불 자리들: 바라는 방향에 가까운 쪽부터, 걸을 수 있고 · 화로와 같은 높이이고 · 벽과 소품에서 떨어지고 · 화로와의
/// 사이가 트이고 · 다른 할 일(`avoid` — 자리와 거리)과 겹치지 않는 곳. 같은 지도 = 같은 자리.
pub(super) fn spots(
    level: &Level,
    walls: &[Aabb],
    hearths: &[Vec3],
    avoid: &[(Vec3, f32)],
) -> Vec<Vec<Vec3>> {
    let ground = level.ground();
    let free = |p: Vec3, clear: f32| {
        level.cell_of(p).is_some_and(|(x, z)| level.walkable(x, z))
            && !walls.iter().any(|b| {
                p.x > b.min.x - clear
                    && p.x < b.max.x + clear
                    && p.z > b.min.z - clear
                    && p.z < b.max.z + clear
                    && b.max.y > p.y + 0.1
            })
    };
    let one = |c: Vec3| {
        let mut out: Vec<Vec3> = Vec::new();
        for want in WANT {
            let turns = (0..=(180.0 / STEP) as i32).flat_map(|k| [k, -k]);
            let found = turns
                .flat_map(|k| RADII.map(|r| (want + k as f32 * STEP, r)))
                .map(|(deg, r)| {
                    let a = deg.to_radians();
                    let p = c + vec3(a.sin_d(), 0.0, a.cos_d()) * r;
                    vec3(p.x, ground.height(p), p.z)
                })
                .find(|&p| {
                    free(p, CLEAR)
                        && (p.y - c.y).abs() <= LEVEL_WITHIN
                        // 화로를 막 벗어난 곳(화로도 소품이다)부터 그 자리까지 트였다.
                        && (4..8).all(|i| free(c.lerp(p, i as f32 / 8.0), 0.1))
                        && out.iter().all(|q| q.distance(p) >= APART)
                        && avoid
                            .iter()
                            .all(|(q, r)| vec2(q.x - p.x, q.z - p.z).length() >= r + LAMP_REACH)
                });
            out.extend(found);
        }
        out
    };
    hearths.iter().map(|&c| one(c)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lamps_fill_in_order_then_the_oldest_changes_hue() {
        let hues = |n| [0, 1, 2].map(|j| hue_at(n, j, SPOTS));
        assert_eq!(hues(0), [None; 3]);
        assert_eq!(hues(1), [Some(0), None, None]);
        assert_eq!(hues(3), [Some(0); 3]);
        assert_eq!(hues(4), [Some(1), Some(0), Some(0)], "the oldest first");
        assert_eq!(hues(9), [Some(2); 3]);
        assert_eq!(hues(10)[0], Some(0), "the hues go round: no end");
        // 다음 자리는 언제나 방금 바뀔 그 자리다.
        for n in 0..30 {
            let j = next_spot(n, SPOTS).unwrap();
            assert_ne!(hue_at(n, j, SPOTS), hue_at(n + 1, j, SPOTS));
            for k in (0..SPOTS).filter(|&k| k != j) {
                assert_eq!(hue_at(n, k, SPOTS), hue_at(n + 1, k, SPOTS));
            }
        }
        assert_eq!(next_spot(3, 0), None);
    }
}
