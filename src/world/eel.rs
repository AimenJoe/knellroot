//! 고인 물의 뱀장어(0352 — 갱도의 필드 보스)의 물: 잠긴 동안 어디로 헤엄쳐 어느 물가에 머리를 내미나. 뱀장어는 제 웅덩이
//! (엎드린 자리 둘레 `EEL_POOL_R` 안의 물 칸 — `Ground::wet`, 지도 기호 `~`) 안에서만 움직인다: 뭍으로 쫓아 나오지 않는다.
//! 물이 없는 마당(땅이 없는 시험 · 모의)에서는 선 자리에서 머리를 내민다.
use super::*;
use crate::tuning::{EEL_BERTH_NEAR, EEL_POOL_R, EEL_SHIFT, EEL_STUCK_STEP, EEL_STUCK_TICKS};

/// 머리를 내밀 자리: `pool` 둘레 `EEL_POOL_R` 안의 물 칸 가운데 방랑자 `p`에게 가장 가까운 칸의 한가운데. `shun`이 있으면
/// (2단계 — 앞서 머리를 내민 자리) 거기서 `EEL_SHIFT` 넘게 떨어진 칸만 — 그런 칸이 없으면(작은 웅덩이) 가리지 않는다.
/// 제 물이 없으면 없음.
pub fn berth(g: &Ground, pool: Vec3, p: Vec3, shun: Option<Vec3>) -> Option<Vec3> {
    let flat = |a: Vec3, b: Vec3| vec2(a.x - b.x, a.z - b.z).length();
    // 가리지 않은 것 가운데 · 앞의 자리를 비킨 것 가운데 가장 가까운 칸.
    let mut any: Option<(f32, Vec3)> = None;
    let mut apart: Option<(f32, Vec3)> = None;
    for z in 0..g.h {
        for x in 0..g.w {
            if !g.wet[z * g.w + x] {
                continue;
            }
            let c = g.center(x, z);
            if flat(c, pool) > EEL_POOL_R {
                continue;
            }
            let d = flat(c, p);
            if any.is_none_or(|(b, _)| d < b) {
                any = Some((d, c));
            }
            if shun.is_some_and(|s| flat(c, s) >= EEL_SHIFT) && apart.is_none_or(|(b, _)| d < b) {
                apart = Some((d, c));
            }
        }
    }
    apart.or(any).map(|(_, c)| c)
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
