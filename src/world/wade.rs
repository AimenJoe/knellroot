//! 고인 물(0301): 물 칸을 걷는 발밑의 파문과 내려앉을 때의 물 튀김 — **사건만** 낸다. 걸음 · 구르기 · 피해의 규칙은 건드리지 않는다
//! (물은 느리게 하지 않는다 — 사장 피드백은 "물표현"이다). 물 칸은 스테이지가 땅에 싣는다(`Ground::wet`, 지도 기호 `~`).
use super::*;
use crate::tuning::{WADE_FOE_MIN_STEP, WADE_FOE_TICKS, WADE_STRIDE};

/// 틱 사이에 남는 것: 지난 틱에 떠 있었나 · 구르고 있었나, 물속을 걸은 거리(m).
#[derive(Clone, Copy, Debug, Default)]
pub struct Wade {
    air: bool,
    dodging: bool,
    walked: f32,
}

impl World {
    /// 틱의 끝(자리가 다 정해진 뒤)에: 방랑자가 물 칸에 내려앉았으면 `Splash`, 물속을 한 걸음 걸을 때마다 `Wade`,
    /// 물속을 걷는 적은 적마다 엇갈린 틱에 `Wade { foe: true }`.
    pub(super) fn tick_wade(&mut self, ev: &mut Vec<Event>) {
        let Some(g) = &self.ground else {
            return;
        };
        let pl = &self.player;
        let air = matches!(pl.state, PState::Jump { .. }) || pl.pos.y - g.height(pl.pos) > 0.05;
        let dodging = matches!(pl.state, PState::Dodge { .. });
        let was = std::mem::replace(
            &mut self.wade,
            Wade {
                air,
                dodging,
                walked: 0.0,
            },
        );
        if !air && g.wet(pl.pos) {
            let at = vec3(pl.pos.x, g.height(pl.pos), pl.pos.z);
            if (was.air && !air) || (was.dodging && !dodging) {
                ev.push(Event::Splash { at });
            } else {
                let step = vec2(pl.pos.x - pl.prev.x, pl.pos.z - pl.prev.z).length();
                self.wade.walked = was.walked + step;
                if self.wade.walked >= WADE_STRIDE {
                    self.wade.walked = 0.0;
                    ev.push(Event::Wade { at, foe: false });
                }
            }
        }
        let tick = (self.time / TICK_DT).round() as u32;
        for (i, en) in self.enemies.iter().enumerate() {
            if !en.alive() || !(tick.wrapping_add(i as u32 * 7)).is_multiple_of(WADE_FOE_TICKS) {
                continue;
            }
            let step = vec2(en.pos.x - en.prev.x, en.pos.z - en.prev.z).length();
            if step >= WADE_FOE_MIN_STEP && g.wet(en.pos) && en.pos.y - g.height(en.pos) < 0.05 {
                ev.push(Event::Wade {
                    at: vec3(en.pos.x, g.height(en.pos), en.pos.z),
                    foe: true,
                });
            }
        }
    }
}
