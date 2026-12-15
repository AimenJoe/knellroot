//! 실 감긴 잔재(0388 6절 — 빈 자리의 잡몹): 머리 위에서 내려온 실 한 가닥에 매달려 걷는 잔재. 바닥의 **매듭**이 몸이 걸어온 길을
//! 따라 `STRUNG_TRAIL` 뒤에 끌려온다(`enemy::Tether`).
//!
//! - 몸: 피해 × `STRUNG_TAKE`(`hurt_by`), 자세가 쌓이지 않고(`add_poise`) 휘청이지 않는다 — 밖에서 건 휘청은 `Enemy::tick`이 지난
//!   틱 끝의 때(`Tether::was`, 여기서 적는다)로 되돌린다. 받아쳤을 때만(`parries_land` → `Enemy::hold_knot`) `STRUNG_HOLD`초 휘청이고,
//!   그동안 매듭은 제자리에 멈춘다 — 몸을 돌아 닿을 틈.
//! - 매듭: 적이 아니다(락온 · 조준에 잡히지 않는다). 모인 실의 매듭과 같은 길 — 방랑자의 손의 타(`apply_strike`)와 날아가는 탄
//!   (`fly_bolts`)이 닿으면 그 피해만큼 닳고, 다 닳으면(`STRUNG_KNOT_WEAR`) 끊겨 몸이 체력과 상관없이 그 자리에서 쓰러진다(보통의
//!   쓰러짐 — 잔불도 그대로). 스킬 · 광역은 닳게 하지 않는다.
//! - 다리에 끌려 내려간 몸(모인 실 `bridge_drop`)처럼 한 틱에 멀리 옮겨진 몸의 매듭은 끌려 온 쪽 너머에 새로 놓인다(`Tether::follow`).
use super::seam::{blade_meets, bolt_meets};
use super::*;
use crate::enemy::Tether;
use crate::tuning::{STRUNG_KNOT_R, STRUNG_KNOT_WEAR};

impl World {
    /// 적 단계의 끝(0388 6절): 실 감긴 잔재마다 매듭을 놓거나(처음) 몸을 따라 끌고, 받아친 멈춤을 세고, 이 틱 끝의 때를 적는다.
    pub(super) fn tick_tethers(&mut self, dt: f32) {
        for en in &mut self.enemies {
            if !en.strung() || !en.alive() {
                continue;
            }
            let (pos, facing, state) = (en.pos, en.facing_dir(), en.state);
            let t = en.tether.get_or_insert_with(|| Tether::new(pos, facing));
            t.hold = (t.hold - dt).max(0.0);
            t.follow(pos);
            t.was = state;
        }
    }

    /// 매듭이 맞을 수 있는 실 감긴 잔재들(번호 · 매듭 자리) — 싸움에 낀 몸만.
    fn live_tethers(&self) -> Vec<(usize, Vec3)> {
        self.enemies
            .iter()
            .enumerate()
            .filter(|(_, en)| en.active())
            .filter_map(|(i, en)| en.tether.as_ref().map(|t| (i, t.knot)))
            .collect()
    }

    /// 매듭 하나가 `dmg`만큼 닳는다(`Hit`) — 다 닳으면 끊겨(`KnotCut`) 몸이 그 자리에서 쓰러진다(`EnemyDown` — 보통의 쓰러짐).
    fn wear_tether(&mut self, i: usize, dmg: i32, ev: &mut Vec<Event>) {
        let en = &mut self.enemies[i];
        let Some(t) = en.tether.as_mut() else { return };
        t.wear += dmg.max(1);
        let (at, cut) = (t.knot, t.wear >= STRUNG_KNOT_WEAR);
        ev.push(Event::Hit {
            at: at + Vec3::Y * 0.5,
        });
        if !cut {
            return;
        }
        ev.push(Event::KnotCut { at });
        en.hp = 0;
        en.state = EState::Dead;
        self.kills += 1;
        ev.push(Event::EnemyDown { at: en.pos });
    }

    /// 방랑자의 손의 타가 실 감긴 잔재의 매듭에 닿나(모인 실의 매듭과 같은 판정 — `strike_seam`). 한 휘두르기에 한 번.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn strike_tethers(
        &mut self,
        range: f32,
        arc: f32,
        circle: bool,
        lane: Option<f32>,
        swing: u32,
        dmg: i32,
        ev: &mut Vec<Event>,
    ) {
        let p = self.player.pos;
        let body = p.y + self.player.air;
        let f = self.player.facing_dir();
        let half = (arc * 0.5).to_radians().cos_d();
        for (i, at) in self.live_tethers() {
            let t = self.enemies[i].tether.as_mut().expect("live");
            if (at.y - body).abs() > HIT_DY || t.struck_by == swing {
                continue;
            }
            if blade_meets(p, f, half, range, circle, lane, at, STRUNG_KNOT_R) {
                t.struck_by = swing;
                self.wear_tether(i, dmg, ev);
            }
        }
    }

    /// 날아가는 탄의 이번 걸음이 실 감긴 잔재의 매듭을 지나나(`bolt_seam`과 같은 판정) — 탄은 그대로 간다.
    pub(super) fn bolt_tethers(
        &mut self,
        from: Vec3,
        dir: Vec3,
        len: f32,
        dmg: i32,
        ev: &mut Vec<Event>,
    ) {
        for (i, at) in self.live_tethers() {
            if bolt_meets(from, dir, len, at, STRUNG_KNOT_R) {
                self.wear_tether(i, dmg, ev);
            }
        }
    }
}
