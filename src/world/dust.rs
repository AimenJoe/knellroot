//! 먼지 잔재(0390 6절 — 목마른 뿌리의 잡몹): 바싹 마른 몸이라 **맞을 때마다** 먼지가 인다 — 포자 안개(0346 · 0382)와 같은 가림을
//! 짧고 좁게(`Haze::Dust`): 락온이 풀리고 안과 밖은 서로 보이지 않는다. 한 마리에 먼지 하나 — 다시 일기까지 `DUST_REST`초를 둔다.
//! 흐르는 물길(물 칸) 위에서는 일지 않는다. 쓰러뜨린 타도 먼지를 내지 않는다. "어디서 치나"를 묻는다.
use super::*;
use crate::tuning::{DUST_R, DUST_REST};

impl World {
    /// 적 단계(안개의 틱 앞): 이번 틱에 맞은 먼지 잔재마다 먼지를 낸다. 사건은 여기서, 안개는 `World::clouds`에.
    pub(super) fn tick_dust(&mut self, dt: f32, ev: &mut Vec<Event>) {
        let ground = self.ground.as_ref();
        for en in self.enemies.iter_mut().filter(|e| e.dusty()) {
            en.dust_rest = (en.dust_rest - dt).max(0.0);
            if !std::mem::take(&mut en.dust_due) || !en.alive() || en.dust_rest > 0.0 {
                continue;
            }
            if ground.is_some_and(|g| g.wet(en.pos)) {
                continue;
            }
            en.dust_rest = DUST_REST;
            self.clouds.push(Cloud {
                pos: en.pos,
                r: DUST_R,
                t: 0.0,
                haze: Haze::Dust,
            });
            ev.push(Event::DustRise {
                at: en.pos,
                radius: DUST_R,
            });
        }
    }
}
