//! 실 먹는 좀벌레(0388 7절 · 9절 5 — 빈 자리의 필드 보스)의 다리 갉기: 몸이 누운 다리 위를 지나면 그 다리가 가늘어지고
//! (`Seam::gnaw` — 방랑자가 서면 흔들리다 내려앉는다, `World::tick_seam`), 한 번 친 뒤로는 아직 가늘지 않은 누운 다리로 기어간다.
//! 다리는 엎드린 자리 둘레 `MOTH_BRIDGES_R` 안의 것 — 터의 다리만 쓴다. 다리가 없는 마당(시험 · 모의)에서는 기어가지 않는다.
use super::*;
use crate::tuning::MOTH_BRIDGES_R;

fn flat(a: Vec3, b: Vec3) -> f32 {
    vec2(a.x - b.x, a.z - b.z).length()
}

impl World {
    /// 좀벌레의 한 틱 — 쫓는 적의 길찾기(`enemy_ways`)가 준 길을 덮는다:
    /// - 몸이 다 올라선 누운 다리가 아직 가늘지 않으면 가늘어진다 — 갉은 것으로 친다(`Enemy::gnawed`, 다음 공격까지).
    /// - 쫓는 중이고 지난 공격 뒤로 아직 갉지 않았으면: 터의 누운 다리 가운데 가늘지 않은 것(가장 가까운 것)의 가운데로 가는 길을
    ///   준다(곧게 못 가면 거리 지도 — 구덩이는 길찾기도 막는다). 그런 다리가 없으면 그대로 친다(`choose`).
    pub(super) fn tick_moths(&mut self) {
        for i in 0..self.enemies.len() {
            let en = &self.enemies[i];
            if !en.gnaws() || !en.alive() || en.riding {
                continue;
            }
            let (pos, r) = (en.pos, en.radius);
            if self.seam.gnaw(pos, r) {
                self.enemies[i].gnawed = true;
            }
            let en = &self.enemies[i];
            if en.state != EState::Chase || en.gnawed {
                continue;
            }
            let home = en.home.map_or(en.anchor, |h| h.0);
            let Some(to) = self
                .seam
                .bridges
                .iter()
                .filter(|b| b.state == seam::BridgeState::Lying && !b.thin)
                .map(|b| b.spots[b.at].mid)
                .filter(|m| flat(*m, home) <= MOTH_BRIDGES_R)
                .min_by(|a, b| flat(*a, pos).total_cmp(&flat(*b, pos)))
            else {
                continue;
            };
            let nav = self.nav.as_ref().expect("built in tick_enemies");
            let way = if nav.clear(pos, to, r) {
                to
            } else {
                let cell = nav.g.cell_of(to).unwrap_or((0, 0));
                let flow = self.home_flows.entry(cell).or_insert_with(|| nav.flow(to));
                nav.waypoint(flow, pos, r).unwrap_or(to)
            };
            self.enemies[i].way = Some(way);
        }
    }
}
