//! 고인 물의 뱀장어(0352 — 갱도의 필드 보스)의 물: 잠긴 동안 어디로 헤엄쳐 어느 물가에 머리를 내미나. 뱀장어는 제 웅덩이
//! (엎드린 자리 둘레 `EEL_POOL_R` 안의 물 — `Ground::wet` · `shore`, 지도 기호 `~`) 안에서만 움직인다: 뭍으로 쫓아 나오지 않는다.
//! 물이 없는 마당(땅이 없는 시험 · 모의)에서는 선 자리에서 머리를 내민다.
use super::*;
use crate::tuning::{
    EEL_BERTH_CREEP, EEL_BERTH_DEPTH, EEL_BERTH_NEAR, EEL_BERTH_STEP, EEL_POOL_R, EEL_SHIFT,
    EEL_STUCK_STEP, EEL_STUCK_TICKS,
};

/// 머리를 내밀 자리: `pool` 둘레 `EEL_POOL_R` 안의 물 가운데 방랑자 `p`에게 가장 가까운, 몸이 잠길 만큼 깊은 자리
/// (물가에서 `EEL_BERTH_DEPTH` 안쪽 — 물가는 칸의 변이 아니다, 0354: 칸마다 한가운데와 네 귀의 가운데를 본다). `shun`이 있으면
/// (2단계 — 앞서 머리를 내민 자리) 거기서 `EEL_SHIFT` 넘게 떨어진 자리만 — 그런 자리가 없으면(작은 웅덩이) 가리지 않는다.
/// 그만큼 깊은 데가 없는 얕은 물(한 칸짜리 · 물길)이면 물 칸의 한가운데. 제 물이 없으면 없음.
pub fn berth(g: &Ground, pool: Vec3, p: Vec3, shun: Option<Vec3>) -> Option<Vec3> {
    let flat = |a: Vec3, b: Vec3| vec2(a.x - b.x, a.z - b.z).length();
    // 깊은 자리 · 얕은 물의 칸 가운데, 저마다 가리지 않은 것 · 앞의 자리를 비킨 것 가운데 가장 가까운 것.
    let mut deep: [Option<(f32, Vec3)>; 2] = [None; 2];
    let mut shoal: [Option<(f32, Vec3)>; 2] = [None; 2];
    let take = |best: &mut [Option<(f32, Vec3)>; 2], c: Vec3| {
        let d = flat(c, p);
        if best[0].is_none_or(|(b, _)| d < b) {
            best[0] = Some((d, c));
        }
        if shun.is_some_and(|s| flat(c, s) >= EEL_SHIFT) && best[1].is_none_or(|(b, _)| d < b) {
            best[1] = Some((d, c));
        }
    };
    // 제 웅덩이의 물 칸을 방랑자에게 가까운 차례로 본다 — 찾은 자리보다 가까울 수 없는 칸부터는 보지 않는다(칸마다 물가를
    // 세우는 값이 든다: 틱마다 부른다).
    // 지도 전체가 아니라 웅덩이를 덮는 네모만 훑는다(0370 — 2차 QA: 갱도 지도 2,880칸을 틱마다 훑었다).
    let mut cells: Vec<(f32, usize, usize)> = Vec::new();
    for (x, z) in g.cells_near(pool, EEL_POOL_R + g.cell) {
        if g.wet_cell(x, z) && flat(g.center(x, z), pool) <= EEL_POOL_R + g.cell {
            cells.push((flat(g.center(x, z), p), x, z));
        }
    }
    cells.sort_by(|a, b| a.0.total_cmp(&b.0));
    let q = g.cell * 0.25;
    for (d, x, z) in cells {
        let found = if shun.is_some() { deep[1] } else { deep[0] };
        if found.is_some_and(|(best, _)| d - g.cell > best) {
            break;
        }
        let c = g.center(x, z);
        let shore = g.shore_of(x, z);
        for o in [(0.0, 0.0), (-q, -q), (q, -q), (-q, q), (q, q)] {
            let at = c + vec3(o.0, 0.0, o.1);
            if flat(at, pool) <= EEL_POOL_R && shore.at(at) >= EEL_BERTH_DEPTH {
                take(&mut deep, at);
            }
        }
        if flat(c, pool) <= EEL_POOL_R {
            take(&mut shoal, c);
        }
    }
    if deep[0].is_none() {
        let [any, apart] = shoal;
        return apart.or(any).map(|(_, c)| c);
    }
    // 고른 깊은 자리에서 방랑자 쪽으로 다가선다 — 깊이를 지키는 데까지(물가에 바짝: 몸은 잠기고 머리는 물가에 닿는다).
    let [any, apart] = deep;
    let (_, mut at) = apart.or(any)?;
    let to = vec3(p.x - at.x, 0.0, p.z - at.z);
    let dir = to.normalize_or_zero();
    for _ in 0..(to.length() / EEL_BERTH_STEP).min(EEL_BERTH_CREEP as f32) as usize {
        let next = at + dir * EEL_BERTH_STEP;
        let kept = flat(next, pool) <= EEL_POOL_R
            && shun.is_none_or(|s| apart.is_none() || flat(next, s) >= EEL_SHIFT);
        if !kept || g.shore(next) < EEL_BERTH_DEPTH {
            break;
        }
        at = next;
    }
    Some(at)
}

impl World {
    /// 뱀장어(0352)의 헤엄: 잠긴 동안(`Enemy::dived`) 틱마다 머리를 내밀 자리(`berth`)를 다시 잡아 그리로 가게 한다(`Enemy::way` —
    /// 쫓는 적의 길찾기가 준 길을 덮는다: 뱀장어는 방랑자가 아니라 물가로 간다). 닿았으면 길을 비운다 — 거기서 수를 고른다
    /// (`Enemy::choose`). 방랑자가 물에 들어서 있는지도 적어 준다(`prey_wet` — 물속의 방랑자는 물지 않고 꼬리로 쓴다).
    pub(super) fn tick_eels(&mut self, p: Vec3) {
        let g = self.ground.as_ref();
        let wet = g.is_some_and(|g| g.wet(p));
        for en in self.enemies.iter_mut().filter(|e| e.swims()) {
            en.prey_wet = wet;
            if !en.dived() {
                en.stalled = (en.pos, 0);
                en.aired += TICK_DT;
                continue;
            }
            en.aired = 0.0;
            let pool = en.home.map_or(en.anchor, |h| h.0);
            let shun = en.rose.filter(|_| en.roused);
            // 가던 길이 막혀 더 못 가면(벽 · 기둥에 붙은 물 칸) 닿은 것으로 친다 — 잠긴 채 영영 못 나오지 않게.
            // (잠긴 첫 틱은 아직 안 움직였으니 몇 틱을 센다.)
            let (was, n) = en.stalled;
            let still = vec2(en.pos.x - was.x, en.pos.z - was.z).length() < EEL_STUCK_STEP;
            en.stalled = (en.pos, if still { n.saturating_add(1) } else { 0 });
            let stuck = en.stalled.1 >= EEL_STUCK_TICKS;
            en.way = g.and_then(|g| berth(g, pool, p, shun)).filter(|b| {
                !stuck && vec2(b.x - en.pos.x, b.z - en.pos.z).length() > EEL_BERTH_NEAR
            });
        }
    }
}

#[cfg(test)]
mod pool_tests {
    use super::*;

    /// 2차 QA(0370): `berth`는 웅덩이를 덮는 네모의 칸만 훑는다 — 그 안의 물 칸은 지도 전체를 훑을 때와 같고 같은 차례다.
    #[test]
    fn berth_scans_only_the_cells_around_its_pool() {
        let (_run, w) = crate::stage::StageRun::start(crate::stage::STAGES[3]);
        let g = w.ground.as_ref().expect("the workings have ground");
        let eel = w
            .enemies
            .iter()
            .find(|e| e.swims())
            .expect("the workings' eel");
        let pool = eel.home.map_or(eel.anchor, |h| h.0);
        let r = EEL_POOL_R + g.cell;
        let flat = |a: Vec3, b: Vec3| vec2(a.x - b.x, a.z - b.z).length();
        let near: Vec<_> = g.cells_near(pool, r).collect();
        let side = (2.0 * r / g.cell).ceil() as usize + 2;
        assert!(near.len() <= side * side, "{} of {}", near.len(), g.w * g.h);
        assert!(
            near.len() * 2 <= g.w * g.h,
            "{} of {}",
            near.len(),
            g.w * g.h
        );
        let all: Vec<_> = (0..g.h)
            .flat_map(|z| (0..g.w).map(move |x| (x, z)))
            .filter(|&(x, z)| g.wet_cell(x, z) && flat(g.center(x, z), pool) <= r)
            .collect();
        let mine: Vec<_> = near
            .into_iter()
            .filter(|&(x, z)| g.wet_cell(x, z) && flat(g.center(x, z), pool) <= r)
            .collect();
        assert!(!all.is_empty());
        assert_eq!(mine, all);
    }
}
