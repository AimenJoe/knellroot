//! 마른 우물지기(0390 7절 — 목마른 뿌리의 문지기)의 일. 몸의 상태와 수 고르기는 `enemy/bucket.rs`, 어디로 언제 걷는지는 여기.
//!
//! - 나르기(1단계): 양동이가 비었고 `WELL_CHORE_BLOWS`번 쳤거나 `WELL_IDLE`초가 지났으면 우물로 걸어가 `WELL_SCOOP`초 숙여 마른 흙을
//!   긁고, 다음 수에 붓는다(원판 `WELL_POURS`개 — 비킨다).
//! - 물(1단계): 싸움터의 물길이 새로 흐르면 하던 일을 두고 물가로 간다 — `WELL_FILL`초 숙인 동안이 가장 큰 틈이다. 물을 들면 휘두름이
//!   느리고 멀고(`Enemy::laden`), 몇 번 치고 부으면 다시 빈다. 가는 중 · 숙인 중에 다른 쪽이 열리면 돌아선다. 같은 물길에는 붓고 난 뒤
//!   제 차례(나르기의 시계)가 와야 다시 간다.
//! - 2단계(체력 반, 0133): 우물의 뿌리가 붙잡는다 — `WELL_TETHER` 밖으로 못 가고, `WELL_PULL_BLOWS`번 치면 우물가로 끌려가
//!   `WELL_BRACE`초 버틴 뒤(틈) 내려찍는다(`Atk::Stomp` — 둘레 원판 + 우물 둘레로 뻗는 뿌리줄). 물이 흐르는 쪽에는 줄이 없다.
//! - 물을 한 번도 열지 않아도 이긴다(시험 · 모의).
use super::*;
use crate::enemy::{Chore, Pail};
use crate::tuning::{
    WELL_BACK, WELL_BRACE, WELL_CHORE_BLOWS, WELL_FETCH, WELL_FILL, WELL_IDLE, WELL_PULL_BLOWS,
    WELL_PULL_SPEED, WELL_R, WELL_SCOOP, WELL_SIDE, WELL_SIP, WELL_WALL_H,
};

fn flat(a: Vec3, b: Vec3) -> f32 {
    vec2(a.x - b.x, a.z - b.z).length()
}

impl World {
    /// 우물을 세운다(우물지기가 처음 설 때 한 번 — 스테이지는 이긴 뒤에도 그 자리에 세운다): 선 자리 바로 북쪽, 몸을 막는 낮은 상자.
    pub(super) fn dig_well(&mut self, lip: Vec3) {
        if self.well.is_some() {
            return;
        }
        self.well = Some(lip - Vec3::Z * WELL_BACK);
        self.obstacles.extend(self.well_body());
    }

    /// 우물의 상자(걸음을 막는 것 — 그림은 `render/well.rs`가 따로 그린다).
    pub fn well_body(&self) -> Option<Aabb> {
        self.well.map(|at| Aabb {
            min: vec3(at.x - WELL_R, at.y, at.z - WELL_R),
            max: vec3(at.x + WELL_R, at.y + WELL_WALL_H, at.z + WELL_R),
        })
    }

    /// 우물가 — `from`에서 우물을 볼 때 이쪽 테 바로 앞(0390 7절 끝 — 핵이 서는 자리). 우물이 없으면 없음.
    pub fn well_side(&self, from: Vec3) -> Option<Vec3> {
        let at = self.well?;
        let to = vec3(from.x - at.x, 0.0, from.z - at.z).normalize_or(Vec3::Z);
        Some(vec3(at.x, from.y, at.z) + to * WELL_SIDE)
    }

    /// 자리 `lip` 둘레(`WELL_FETCH`)에 흐르는 물: 열린 수문 번호와 `from`에서 가장 가까운 물 칸.
    fn well_water(&self, lip: Vec3, from: Vec3) -> Option<(usize, Vec3)> {
        let open = self.sluices.open?;
        let at = self
            .running_water()
            .into_iter()
            .filter(|c| flat(*c, lip) <= WELL_FETCH)
            .min_by(|a, b| flat(*a, from).total_cmp(&flat(*b, from)))?;
        Some((open, at))
    }

    /// 우물지기의 한 틱(적 단계 — 길을 정하는 자리).
    pub(super) fn tick_wellkeeper(&mut self, dt: f32, ev: &mut Vec<Event>) {
        let Some(i) = self
            .enemies
            .iter()
            .position(|e| e.draws_water() && e.alive())
        else {
            return;
        };
        let en = &self.enemies[i];
        let (pos, r) = (en.pos, en.radius);
        let lip = en.home.map_or(en.anchor, |h| h.0);
        // 싸우는 중이 아니면 처음으로.
        if !en.active() || en.state == EState::Idle {
            self.enemies[i].bucket = Some(Default::default());
            return;
        }
        let water = self.well_water(lip, pos);
        let en = &mut self.enemies[i];
        let (state, roused, blows) = (en.state, en.roused, en.blows_since());
        let n = en.atk_count;
        let Some(b) = en.bucket.as_mut() else { return };
        b.wet = water.map(|(_, at)| vec3(at.x - lip.x, 0.0, at.z - lip.z).normalize_or_zero());
        // 일어서는 동안(2단계 전환): 하던 일을 놓고, 든 것을 쏟는다.
        if matches!(state, EState::Rise { .. }) {
            b.pail = Pail::Empty;
            b.chore = Chore::None;
            b.since = n;
            b.idle = 0.0;
            return;
        }
        b.idle += dt;
        if state != EState::Chase {
            return;
        }
        if roused {
            self.well_pull(i, lip, blows, dt, ev);
            return;
        }
        let due = blows >= WELL_CHORE_BLOWS || b.idle >= WELL_IDLE;
        let fresh = water.is_some_and(|(k, _)| b.drew != Some(k));
        if b.chore == Chore::None {
            if b.pail != Pail::Empty || !(due || fresh) {
                return;
            }
            b.chore = Chore::Go;
        }
        // 어디서 푸나: 흐르는 물이 있으면 물가, 없으면 우물가.
        let (from, goal, close) = match water {
            Some((k, at)) => (Some(k), at, r + WELL_SIP),
            None => (None, lip, WELL_SIP),
        };
        if flat(pos, goal) > close {
            b.chore = Chore::Go;
            let step = self.well_step(pos, goal, r);
            self.enemies[i].way = Some(step);
            return;
        }
        let t = match b.chore {
            Chore::Bend { t, from: f } if f == from => t + dt,
            _ => 0.0,
        };
        let long = if from.is_some() {
            WELL_FILL
        } else {
            WELL_SCOOP
        };
        if t >= long {
            b.pail = if from.is_some() {
                Pail::Water
            } else {
                Pail::Earth
            };
            b.drew = from.or(b.drew);
            b.chore = Chore::None;
            b.since = n;
            b.idle = 0.0;
            ev.push(Event::PailFill {
                at: goal,
                wet: from.is_some(),
            });
            return;
        }
        // 물 위로 깊이 숙인 순간 등이 드러난다 — 받아친 뒤와 같은 반격 한 번(`Enemy::exposed`).
        let bared = t == 0.0 && from.is_some();
        b.chore = Chore::Bend { t, from };
        // 물이면 물을, 우물이면 우물을 본다.
        let look = if from.is_some() {
            goal
        } else {
            self.well.unwrap_or(goal)
        };
        let en = &mut self.enemies[i];
        en.way = Some(pos);
        if bared {
            en.exposed = en.exposed.max(WELL_FILL);
        }
        if flat(look, pos) > 1e-3 {
            en.facing = (look.x - pos.x).atan2_d(look.z - pos.z);
        }
    }

    /// 2단계의 끌림: 차례가 오면 우물가로 끌려가고, 버틴 뒤 내려찍는다.
    fn well_pull(&mut self, i: usize, lip: Vec3, blows: u32, dt: f32, ev: &mut Vec<Event>) {
        let en = &mut self.enemies[i];
        let n = en.atk_count;
        let Some(b) = en.bucket.as_mut() else { return };
        match b.chore {
            Chore::None | Chore::Go | Chore::Bend { .. } => {
                b.chore = Chore::None;
                if blows >= WELL_PULL_BLOWS || b.idle >= WELL_IDLE {
                    b.chore = Chore::Pulled;
                    ev.push(Event::RootTell { at: lip });
                }
            }
            Chore::Pulled => {
                let to = vec3(lip.x - en.pos.x, 0.0, lip.z - en.pos.z);
                let step = WELL_PULL_SPEED * dt;
                if to.length() <= step {
                    en.pos.x = lip.x;
                    en.pos.z = lip.z;
                    b.chore = Chore::Brace(0.0);
                } else {
                    en.pos += to.normalize() * step;
                }
                en.way = Some(en.pos);
            }
            Chore::Brace(t) if t < WELL_BRACE => {
                b.chore = Chore::Brace(t + dt);
                en.way = Some(en.pos);
            }
            Chore::Brace(_) => {
                b.chore = Chore::None;
                // 내려찍기 자체는 다음 차례의 수에 세지 않는다.
                b.since = n + 1;
                b.idle = 0.0;
                b.rays.clear();
                en.way = None;
                en.heave();
            }
        }
    }

    /// `pos`에서 `goal`로 한 걸음 갈 자리(곧게, 막혔으면 거리 지도).
    fn well_step(&mut self, pos: Vec3, goal: Vec3, r: f32) -> Vec3 {
        let nav = self.nav.as_ref().expect("built in tick_enemies");
        if nav.clear(pos, goal, r) {
            return goal;
        }
        let Some(cell) = nav.g.cell_of(goal) else {
            return goal;
        };
        let flow = self
            .home_flows
            .entry(cell)
            .or_insert_with(|| nav.flow(goal));
        nav.waypoint(flow, pos, r).unwrap_or(goal)
    }
}
