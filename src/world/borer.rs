//! 뿌리 뜯는 굴벌레(0386 7절 · 9절 5 — 뿌리의 안쪽의 필드 보스)의 굴: 땅 위에서는 어느 굴로 기어가고, 땅속에서는 어느 굴로 나오나.
//! 굴은 무대가 채운 `World::burrows`(지도 `B`) 가운데 엎드린 자리 둘레 `BORER_HOLES_R` 안의 것 — 터의 굴만 쓴다. 굴이 둘 못 되면
//! (땅이 없는 시험 · 모의) 굴벌레는 들어가지 않고 땅 위의 수만 쓴다.
use super::*;
use crate::tuning::{BORER_HOLES_R, BORER_HOLE_NEAR};

fn flat(a: Vec3, b: Vec3) -> f32 {
    vec2(a.x - b.x, a.z - b.z).length()
}

/// 나올 굴: 들어간 굴(`from`)이 아닌 굴 가운데 방랑자 `p`에게 가장 가까운 것(같으면 앞의 것). 굴이 그것 하나뿐이면 없음.
pub fn exit_hole(holes: &[Vec3], from: Vec3, p: Vec3) -> Option<Vec3> {
    holes
        .iter()
        .copied()
        .filter(|h| flat(*h, from) > BORER_HOLE_NEAR)
        .min_by(|a, b| flat(*a, p).total_cmp(&flat(*b, p)))
}

impl World {
    /// 굴벌레(0386 9절 5)의 굴: 엎드린 자리 둘레의 굴(`BORER_HOLES_R`)만.
    fn holes_of(&self, home: Vec3) -> Vec<Vec3> {
        self.burrows
            .iter()
            .copied()
            .filter(|h| flat(*h, home) <= BORER_HOLES_R)
            .collect()
    }

    /// 굴벌레(0386 9절 5)의 한 틱 — 쫓는 적의 길찾기(`enemy_ways`)가 준 길을 덮는다:
    /// - 땅속에서 고를 때가 됐으면(`Delve::left` = 0, 쫓는 중) 나올 굴(`exit_hole`)로 옮겨 흙이 솟는 예고를 연다(`Enemy::erupt_at`).
    /// - 땅 위에서 쫓는 중이면: 아직 물지 않았고 방랑자가 닿는 거리면 길을 비운다(문다 — `choose`). 아니면 가장 가까운 굴로 가는 길을
    ///   주고, 굴에 닿았으면 들어간다(`Enemy::delve_into` — 흙 튀는 소리 `Event::HandSink`, 뿌리 손이 땅에 드는 것과 같은 소리 · 흙).
    ///
    /// 그림이 읽는 `aired`(땅 위로 나온 뒤 지난 초 — 솟는 몸)도 여기서 센다.
    pub(super) fn tick_borers(&mut self, p: Vec3, ev: &mut Vec<Event>) {
        for i in 0..self.enemies.len() {
            let en = &self.enemies[i];
            if !en.bores() || !en.alive() {
                continue;
            }
            let home = en.home.map_or(en.anchor, |h| h.0);
            let holes = self.holes_of(home);
            let en = &mut self.enemies[i];
            if en.delved() {
                en.aired = 0.0;
            } else {
                en.aired += TICK_DT;
            }
            if holes.len() < 2 {
                // 굴이 모자란 마당: 땅속에 있었다면(굴이 사라졌다) 그 자리에서 나온다.
                en.delve = None;
                continue;
            }
            if en.state != EState::Chase {
                continue;
            }
            if let Some(dv) = en.delve {
                en.way = None;
                if dv.left <= 0.0 {
                    if let Some(h) = exit_hole(&holes, dv.from, p) {
                        en.erupt_at(h);
                    }
                }
                continue;
            }
            let reach = en.def().reach - 0.3;
            if !en.gnawed && flat(p, en.pos) <= reach {
                en.way = None;
                continue;
            }
            let Some(h) = holes
                .iter()
                .copied()
                .min_by(|a, b| flat(*a, en.pos).total_cmp(&flat(*b, en.pos)))
            else {
                continue;
            };
            if flat(h, en.pos) <= BORER_HOLE_NEAR {
                en.delve_into(h);
                ev.push(Event::HandSink { at: h });
            } else {
                en.way = Some(h);
            }
        }
    }
}
