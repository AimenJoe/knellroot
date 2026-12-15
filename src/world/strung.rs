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
//! - 매듭은 몸에서 `STRUNG_GAP_MIN` 안으로 오지 않고(맞아 밀린 몸 뒤로 같이 밀려난다) 구덩이 · 벽 위에 놓이지 않는다(`settle_knot` —
//!   Stage 7 QA 3 · 5).
use super::seam::{blade_meets, bolt_meets};
use super::*;
use crate::enemy::Tether;
use crate::tuning::{
    STRUNG_KNOT_CLEAR, STRUNG_KNOT_R, STRUNG_KNOT_WEAR, STRUNG_SEEK_DEG, STRUNG_STEP, VENT_DY,
};

impl World {
    /// 적 단계의 끝(0388 6절): 실 감긴 잔재마다 매듭을 놓거나(처음) 몸을 따라 끌고, 받아친 멈춤을 세고, 이 틱 끝의 때를 적는다.
    pub(super) fn tick_tethers(&mut self, dt: f32) {
        for i in 0..self.enemies.len() {
            let en = &mut self.enemies[i];
            if !en.strung() || !en.alive() {
                continue;
            }
            let (pos, facing, state) = (en.pos, en.facing_dir(), en.state);
            let mut t = en.tether.take().unwrap_or_else(|| Tether::new(pos, facing));
            t.hold = (t.hold - dt).max(0.0);
            t.follow(pos);
            self.settle_knot(&mut t, pos, -facing);
            t.was = state;
            self.enemies[i].tether = Some(t);
        }
    }

    /// 매듭을 몸에서 떨어진 걸을 수 있는 바닥에(Stage 7 QA 3 · 5): 몸에 밀려 가까워졌으면 몸 뒤로 `STRUNG_GAP_MIN`(`Tether::wanted`),
    /// 그 자리가 구덩이 · 서 있는 실벽 · 높이가 다른 바닥(벽 칸)이면 같은 거리로 몸 둘레를 `STRUNG_SEEK_DEG`씩 양쪽으로 돌려 찾고, 반
    /// 바퀴에 없으면 몸 쪽으로 `STRUNG_STEP`씩 당긴다. 받아쳐 멈춘 동안은 손대지 않는다(돌아갈 틈).
    fn settle_knot(&self, t: &mut Tether, body: Vec3, back: Vec3) {
        if t.hold > 0.0 {
            return;
        }
        let (want, dir) = t.wanted(body, back);
        let ok = |p: Vec3| self.knot_ground(p, body.y);
        if ok(want) {
            if want != t.knot {
                t.place(want, body);
            }
            return;
        }
        let r = vec2(want.x - body.x, want.z - body.z).length();
        let turns = (180.0 / STRUNG_SEEK_DEG).ceil() as i32;
        for k in 1..=turns {
            for sign in [1.0, -1.0] {
                let a = (k as f32 * STRUNG_SEEK_DEG * sign).to_radians();
                let p = body + crate::det::turn_y(dir, a) * r;
                if ok(p) {
                    t.place(p, body);
                    return;
                }
            }
        }
        let mut s = r - STRUNG_STEP;
        while s > 0.0 {
            let p = body + dir * s;
            if ok(p) {
                t.place(p, body);
                return;
            }
            s -= STRUNG_STEP;
        }
        if want != t.knot {
            t.place(want, body);
        }
    }

    /// 매듭이 놓일 수 있는 바닥인가: 막는 상자(덮이지 않은 구덩이 · 서 있는 실벽 …)에서 `STRUNG_KNOT_CLEAR` 밖이고 땅 높이가 몸과 같다.
    fn knot_ground(&self, p: Vec3, y: f32) -> bool {
        let c = STRUNG_KNOT_CLEAR;
        (self.ground_y(p) - y).abs() <= VENT_DY
            && !self.obstacles.iter().any(|o| {
                p.x > o.min.x - c && p.x < o.max.x + c && p.z > o.min.z - c && p.z < o.max.z + c
            })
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
