//! 모으는 것(0388 6절 — 빈 자리의 잡몹): 빠르고 약한 몸. `GATHER_WINDOW`초 안에 쓰러진 것의 자리로 달려가 `GATHER_TIME`초 동안
//! 흩어진 실을 끌어모으면(그동안 맞으면 끊긴다 — `Enemy::struck`) 그것이 체력 `GATHER_HP`로 다시 일어선다(`Enemy::raise_up` — 잔불은
//! 다시 남기지 않는다). 한 자리는 한 번만, 모으는 것 하나가 한 싸움에 `GATHER_RAISES`번까지. 되세울 것이 없으면 방랑자에게서 본
//! 가장 가까운 동료의 뒤(`GATHER_BEHIND`)에 물러나 있고, 곁에 오면 할퀸다(`Enemy::choose` — 받아친다).
//!
//! 어디로 갈지는 다른 길(`bound_ways`)처럼 쫓는 적의 길(`way`)로 준다 — 길이 있는 동안 적은 공격을 고르지 않는다(`tick_chase`).
//! 곧게 갈 수 없는 자리(벽 · 구덩이 너머)는 고르지 않는다.
use super::*;
use crate::enemy::Gather;
use crate::tuning::{
    GATHER_BEHIND, GATHER_NEAR, GATHER_RAISES, GATHER_SEEK, GATHER_SETTLE, GATHER_TIME,
    GATHER_WINDOW,
};

fn flat(a: Vec3, b: Vec3) -> f32 {
    vec2(a.x - b.x, a.z - b.z).length()
}

impl World {
    /// 모으는 것이 되세울 수 있는 주검인가: `GATHER_WINDOW` 안에 쓰러졌고, 되세운 적이 없고, 잡몹이다(문지기 · 필드 보스 · 정예 ·
    /// 터져 사라진 것 · 해 없는 것 · 다른 모으는 것은 빼고).
    fn raisable(&self, i: usize) -> bool {
        let en = &self.enemies[i];
        !en.alive()
            && en.fell.is_some_and(|f| self.time - f <= GATHER_WINDOW)
            && !en.raised
            && !en.boss
            && !en.field
            && en.elite.is_none()
            && !en.popped
            && !en.harmless()
            && !en.gathers()
            && !en.riding
    }

    /// 적 단계(길을 정하는 자리 — `bound_ways` 뒤): 모으는 것마다 모으기를 잇거나, 갈 주검을 고르거나, 동료 뒤로 물러난다.
    pub(super) fn tick_gatherers(&mut self, p: Vec3, dt: f32, ev: &mut Vec<Event>) {
        let Some(nav) = self.nav.as_ref() else { return };
        for i in 0..self.enemies.len() {
            let en = &self.enemies[i];
            if !en.gathers() || !en.alive() {
                continue;
            }
            if en.state != EState::Chase || en.hop.is_some() {
                self.enemies[i].gather = None;
                continue;
            }
            let (pos, r) = (en.pos, en.radius);
            // 모으는 중: 그 자리에 서서 시계를 잇는다 — 다 차면 일어선다.
            if let Some(g) = en.gather {
                if !self.raisable(g.corpse) {
                    self.enemies[i].gather = None;
                } else {
                    let t = g.t + dt;
                    let en = &mut self.enemies[i];
                    en.way = Some(pos);
                    if t < GATHER_TIME {
                        en.gather = Some(Gather { t, ..g });
                        continue;
                    }
                    en.gather = None;
                    en.gathered += 1;
                    let up = &mut self.enemies[g.corpse];
                    up.raise_up();
                    ev.push(Event::Regather { at: up.pos });
                    continue;
                }
            }
            // 갈 주검: 아직 셀 수가 남았으면, 다른 모으는 것이 모으지 않는 · 곧게 갈 수 있는 가장 가까운 것.
            let corpse = (self.enemies[i].gathered < GATHER_RAISES)
                .then(|| {
                    (0..self.enemies.len())
                        .filter(|&c| self.raisable(c))
                        .filter(|&c| {
                            !self
                                .enemies
                                .iter()
                                .any(|o| o.gather.is_some_and(|g| g.corpse == c))
                        })
                        .map(|c| (c, self.enemies[c].pos))
                        .filter(|&(_, at)| flat(pos, at) <= GATHER_SEEK)
                        .filter(|&(_, at)| flat(pos, at) <= GATHER_NEAR || nav.clear(pos, at, r))
                        .min_by(|a, b| flat(pos, a.1).total_cmp(&flat(pos, b.1)))
                })
                .flatten();
            if let Some((c, at)) = corpse {
                let en = &mut self.enemies[i];
                if flat(pos, at) <= GATHER_NEAR {
                    en.gather = Some(Gather { corpse: c, t: 0.0 });
                    en.way = Some(pos);
                } else {
                    en.way = Some(at);
                }
                continue;
            }
            // 할 것이 없다: 곁에 온 방랑자는 할퀸다(길을 비운다 — 쫓아 고른다).
            if flat(pos, p) <= self.enemies[i].def().reach {
                self.enemies[i].way = None;
                continue;
            }
            // 방랑자에게서 본 가장 가까운 동료의 뒤로. 동료가 없으면 보통처럼 쫓는다.
            let ally = self
                .enemies
                .iter()
                .filter(|o| o.alive() && o.fighting() && !o.gathers())
                .map(|o| o.pos)
                .min_by(|a, b| flat(pos, *a).total_cmp(&flat(pos, *b)));
            let Some(ally) = ally else { continue };
            let away = vec3(ally.x - p.x, 0.0, ally.z - p.z).normalize_or_zero();
            let spot = ally + away * GATHER_BEHIND;
            if flat(pos, spot) <= GATHER_SETTLE {
                self.enemies[i].way = Some(pos);
            } else if nav.clear(pos, spot, r) {
                self.enemies[i].way = Some(spot);
            }
        }
    }
}
