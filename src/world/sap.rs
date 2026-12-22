//! 수액 찾는 사슴벌레(0390 7절 · 9절 5 — 목마른 뿌리의 필드 보스)의 마른 뿌리 기둥.
//!
//! - 기둥은 몸을 막는 상자다(`World::obstacles`). 돌진의 길이 기둥에서 끝나면(`pillar_ahead`) 큰턱이 박혀 `BEETLE_STUCK`초 멈춘다
//!   (틈). 턱을 뽑으면 그 기둥이 부서진다 — 한 싸움에 기둥마다 한 번.
//! - 부서진 자리에는 토막이 `BEETLE_CHUNKS`개 남는다. 2단계의 사슴벌레는 `BEETLE_PICK_BLOWS`번 친 뒤 가까운 토막으로 가서 집어 들고,
//!   방랑자 자리에 던진다(원판 — 비킨다). 1단계에 틈으로 쓴 기둥이 2단계의 던질 것이 된다.
//! - 사슴벌레가 싸우고 있지 않으면(엎드렸거나 제자리로 돌아갔다) 기둥은 다시 서 있다.
use super::*;
use crate::tuning::{
    BEETLE_CHUNKS, BEETLE_GROUND_R, BEETLE_PICK, BEETLE_PICK_BLOWS, SAP_PILLAR_H, SAP_PILLAR_R,
};

fn flat(a: Vec3, b: Vec3) -> f32 {
    vec2(a.x - b.x, a.z - b.z).length()
}

/// 마른 뿌리 기둥 하나.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SapPillar {
    pub at: Vec3,
    pub up: bool,
    /// 부서진 자리에 남은 토막.
    pub chunks: u8,
}

impl SapPillar {
    pub fn body(&self) -> Aabb {
        Aabb {
            min: vec3(
                self.at.x - SAP_PILLAR_R,
                self.at.y,
                self.at.z - SAP_PILLAR_R,
            ),
            max: vec3(
                self.at.x + SAP_PILLAR_R,
                self.at.y + SAP_PILLAR_H,
                self.at.z + SAP_PILLAR_R,
            ),
        }
    }
}

/// 돌진이 멈추는 곳(`from`에서 `dir`로 `room`)이 선 기둥 앞이면 그 기둥의 번호 — 벽이나 다른 것이 먼저 막으면 없음.
pub fn pillar_ahead(
    pillars: &[SapPillar],
    from: Vec3,
    dir: Vec3,
    r: f32,
    room: f32,
) -> Option<usize> {
    pillars.iter().position(|p| {
        let b = p.body();
        let fat = Aabb {
            min: vec3(b.min.x - r, -1e4, b.min.z - r),
            max: vec3(b.max.x + r, 1e4, b.max.z + r),
        };
        p.up && fat
            .ray(vec3(from.x, 0.0, from.z), dir)
            .is_some_and(|d| d > 1e-3 && (d - room).abs() < 0.05)
    })
}

impl World {
    /// 기둥을 세운다(지도의 `4` 자리 — `stage::SAP_GLYPH` — 시험 · 모의는 바로).
    pub fn raise_sap_pillars(&mut self, at: impl IntoIterator<Item = Vec3>) {
        for at in at {
            let p = SapPillar {
                at,
                up: true,
                chunks: 0,
            };
            self.obstacles.push(p.body());
            self.sap_pillars.push(p);
        }
    }

    fn break_sap_pillar(&mut self, k: usize, ev: &mut Vec<Event>) {
        let p = &mut self.sap_pillars[k];
        if !p.up {
            return;
        }
        p.up = false;
        p.chunks = BEETLE_CHUNKS;
        let (body, at) = (p.body(), p.at);
        self.obstacles.retain(|o| *o != body);
        ev.push(Event::SapPillar { at, broke: true });
    }

    /// 앞의 `n`개를 이미 부서진 채로(개발 시나리오).
    #[cfg(any(test, feature = "dev"))]
    pub fn break_sap_pillars(&mut self, n: usize) {
        for k in 0..n.min(self.sap_pillars.len()) {
            self.break_sap_pillar(k, &mut Vec::new());
        }
    }

    fn mend_sap_pillars(&mut self) {
        for p in self.sap_pillars.iter_mut().filter(|p| !p.up) {
            p.up = true;
            p.chunks = 0;
            self.obstacles.push(p.body());
        }
    }

    /// 사슴벌레의 한 틱(적 단계 — 길을 정하는 자리).
    pub(super) fn tick_beetle(&mut self, dt: f32, ev: &mut Vec<Event>) {
        let Some(i) = self.enemies.iter().position(|e| e.jaws.is_some()) else {
            return;
        };
        let en = &mut self.enemies[i];
        let home = en.home.map_or(en.anchor, |h| h.0);
        let (pos, r, state, roused) = (en.pos, en.radius, en.state, en.roused);
        let alive = en.alive();
        let blows = en.atk_count;
        let Some(jaws) = en.jaws.as_mut() else { return };
        jaws.winded = (jaws.winded - dt).max(0.0);
        // 박힌 턱: 처음 한 틱은 박히는 소리, 휘청이 끝나면(또는 쓰러지면) 뽑으며 부순다.
        if let Some(k) = jaws.stuck {
            let held = alive && matches!(state, EState::Stagger { .. });
            if held {
                if !jaws.heard {
                    jaws.heard = true;
                    ev.push(Event::SapPillar {
                        at: self.sap_pillars[k].at,
                        broke: false,
                    });
                }
            } else {
                jaws.stuck = None;
                jaws.heard = false;
                self.break_sap_pillar(k, ev);
            }
            return;
        }
        if !alive {
            return;
        }
        if matches!(state, EState::Dormant | EState::Idle) {
            *jaws = Default::default();
            self.mend_sap_pillars();
            return;
        }
        if !roused
            || state != EState::Chase
            || jaws.chunk
            || blows.saturating_sub(jaws.threw) < BEETLE_PICK_BLOWS
        {
            return;
        }
        let Some((k, to)) = self
            .sap_pillars
            .iter()
            .enumerate()
            .filter(|(_, p)| !p.up && p.chunks > 0 && flat(p.at, home) <= BEETLE_GROUND_R)
            .map(|(k, p)| (k, p.at))
            .min_by(|a, b| flat(a.1, pos).total_cmp(&flat(b.1, pos)))
        else {
            return;
        };
        if flat(to, pos) <= r + BEETLE_PICK {
            jaws.chunk = true;
            self.sap_pillars[k].chunks -= 1;
            self.enemies[i].way = None;
            return;
        }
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
