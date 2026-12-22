//! 물길(0390 4절 — 목마른 뿌리의 기믹): **수문**의 손잡이를 당기면 그 **물길**(바닥의 마른 홈)에 물이 흘러가고, 물이 틈에 닿으면
//! 틈을 막은 **가시**(마른 뿌리)가 물러난다. 열린 수문은 하나뿐 — 다른 것을 열면 앞 물길이 마르고, 예고(`THORN_TELE`) 뒤 그 틈에
//! 가시가 돌아온다. 타이머는 없다: 연 물길은 다른 수문을 열 때까지 흐른다(0316).
//!
//! 물은 땅의 물 칸(`Ground::wet` — 고인 물과 같은 칸)이고, 가시는 월드의 상자(`World::obstacles`)다 — 걸음 · 탄 · 길찾기가 저마다
//! 이미 읽는 것만 바꾼다. 스테이지가 지도의 글자에서 세우고(`stage::channels::sluices_of`) 손잡이도 스테이지가 본다(`alone`이 아니면).
use super::*;
use crate::tuning::{
    SLUICE_FLOW, SLUICE_REACH, THORN_CLEAR, THORN_PRICK, THORN_STAGGER, THORN_TELE,
};

/// 틈의 가시.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Thorn {
    /// 서 있다 — 막는다.
    Up,
    /// 물러났다 — 지나간다.
    Down,
    /// 돌아오는 예고(초) — 아직 지나간다.
    Tell(f32),
}

/// 물길이 지나는 틈 하나: 가시의 몸(걸음 · 탄을 막는 상자)과 지나는 쪽(`along_x`면 동서, 아니면 남북).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Gap {
    pub body: Aabb,
    pub along_x: bool,
    /// 물이 수문에서 이 틈에 닿기까지의 길(m).
    pub far: f32,
}

impl Gap {
    pub fn mid(&self) -> Vec3 {
        let m = (self.body.min + self.body.max) * 0.5;
        vec3(m.x, self.body.min.y, m.z)
    }

    /// 몸 가운데가 `p`(반지름 `r`)인 것이 틈에 걸쳐 있나(가시가 솟으면 닿는다).
    pub fn holds(&self, p: Vec3, r: f32) -> bool {
        let b = &self.body;
        (b.min.x - r..=b.max.x + r).contains(&p.x)
            && (b.min.z - r..=b.max.z + r).contains(&p.z)
            && p.y < b.max.y
            && p.y > b.min.y - 1.0
    }

    /// `p`에서 가까운 끝 — 틈의 바깥(몸 `r` + `THORN_CLEAR`). 옆은 틈 안쪽으로 당긴다(양옆은 벽이다).
    pub fn nearest_end(&self, p: Vec3, r: f32) -> Vec3 {
        let b = &self.body;
        let out = |lo: f32, hi: f32, v: f32| {
            if v < (lo + hi) * 0.5 {
                lo - r - THORN_CLEAR
            } else {
                hi + r + THORN_CLEAR
            }
        };
        let side = |lo: f32, hi: f32, v: f32| {
            let mid = (lo + hi) * 0.5;
            v.clamp((lo + r).min(mid), (hi - r).max(mid))
        };
        if self.along_x {
            vec3(out(b.min.x, b.max.x, p.x), p.y, side(b.min.z, b.max.z, p.z))
        } else {
            vec3(side(b.min.x, b.max.x, p.x), p.y, out(b.min.z, b.max.z, p.z))
        }
    }
}

/// 수문 하나: 손잡이들(틈의 양쪽에 하나씩 — 둘이 같은 수문을 연다) · 물길의 칸(`Ground::wet`의 번호, 수문에서의 길 m) · 틈(문지기
/// 싸움터의 수문에는 없다).
#[derive(Clone, Debug, PartialEq)]
pub struct Sluice {
    pub posts: Vec<Vec3>,
    pub channel: Vec<(usize, f32)>,
    pub gap: Option<Gap>,
    /// 물가 — 물길의 가장 긴 곧은 구간 곁의 바닥(두 끝). 물 나르는 작은 것(0390 6절)이 물이 흐르는 동안 오간다.
    pub bank: Option<(Vec3, Vec3)>,
    pub thorn: Thorn,
    /// 물머리가 수문에서 나아간 길(m) — 말랐으면 `None`.
    pub front: Option<f32>,
}

impl Sluice {
    pub fn new(posts: Vec<Vec3>, channel: Vec<(usize, f32)>, gap: Option<Gap>) -> Self {
        Sluice {
            posts,
            channel,
            gap,
            bank: None,
            thorn: Thorn::Up,
            front: None,
        }
    }

    /// 물길의 끝까지의 길(m).
    pub fn reach(&self) -> f32 {
        self.channel.iter().map(|c| c.1).fold(0.0, f32::max)
    }
}

/// 한 지역의 수문들. 비어 있으면 아무 일도 하지 않는다.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sluices {
    pub list: Vec<Sluice>,
    /// 열린 수문 — 많아야 하나.
    pub open: Option<usize>,
    /// 스테이지가 없는 마당(개발 시험장): 월드가 손잡이를 스스로 본다(`World::step`).
    pub alone: bool,
    /// 지금 월드의 상자에 넣어 둔 가시 — 바뀌면 빼고 새로 넣는다.
    boxes: Vec<Aabb>,
}

impl Sluices {
    pub fn new(list: Vec<Sluice>) -> Self {
        Sluices {
            list,
            ..Sluices::default()
        }
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    /// 자리 `p` 곁(`SLUICE_REACH`)의 손잡이로 **열 수 있는** 수문. 이미 열린 수문의 손잡이에는 할 일이 없다 — 안내가 뜨지 않고
    /// 점프는 점프다(0390 4절).
    pub fn near(&self, p: Vec3) -> Option<usize> {
        self.list.iter().enumerate().position(|(i, s)| {
            self.open != Some(i) && s.posts.iter().any(|q| p.distance(*q) < SLUICE_REACH)
        })
    }

    /// 지금 막고 있는 가시의 상자.
    pub fn blocking(&self) -> Vec<Aabb> {
        self.list
            .iter()
            .filter(|s| s.thorn == Thorn::Up)
            .filter_map(|s| s.gap.map(|g| g.body))
            .collect()
    }

    /// 물길 `i`가 다 흐르고 가시가 다 자리를 잡은 모습으로 놓는다(시험 — 시간 없이 상태만).
    #[cfg(test)]
    pub fn settle(&mut self, open: Option<usize>) {
        self.open = open;
        for (i, s) in self.list.iter_mut().enumerate() {
            let on = open == Some(i);
            s.thorn = if on { Thorn::Down } else { Thorn::Up };
            s.front = on.then(|| s.reach());
        }
    }
}

impl World {
    /// 물머리가 아직 물길을 따라 나아가는 중인가.
    pub fn water_moving(&self) -> bool {
        self.flowing()
            .is_some_and(|(one, front)| front < one.reach())
    }

    /// 물머리의 자리(물이 닿은 가장 먼 칸 — 바닥). 흐르는 물이 없으면 없음.
    pub fn water_front(&self) -> Option<Vec3> {
        let g = self.ground.as_ref()?;
        let (one, front) = self.flowing()?;
        one.channel
            .iter()
            .filter(|(_, d)| *d <= front)
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|&(c, _)| g.center(c % g.w, c / g.w))
    }

    fn flowing(&self) -> Option<(&Sluice, f32)> {
        let one = self.sluices.list.get(self.sluices.open?)?;
        Some((one, one.front?))
    }

    /// `p`에서 물이 닿은 가장 가까운 물길 칸까지(m — 바닥에서). 흐르는 물이 없으면 없음(물소리 · 몸의 반응 0390 6절).
    pub fn nearest_water(&self, p: Vec3) -> Option<f32> {
        let g = self.ground.as_ref()?;
        let (one, front) = self.flowing()?;
        one.channel
            .iter()
            .filter(|(_, d)| *d <= front)
            .map(|&(c, _)| {
                let at = g.center(c % g.w, c / g.w);
                vec2(at.x - p.x, at.z - p.z).length()
            })
            .min_by(f32::total_cmp)
    }

    /// 수문 `i`를 연다: 물이 흐르기 시작하고, 앞서 열린 것은 마르며 물러나 있던 가시가 돌아올 예고를 건다. 이미 열려 있으면 그대로.
    /// 사건은 이 틱(스테이지가 당기면 다음 틱)에 나간다 — 스테이지의 틱은 월드의 틱 뒤라 사건의 목록이 없다.
    pub fn pull_sluice(&mut self, i: usize) {
        if self.sluices.open == Some(i) {
            return;
        }
        if let Some(old) = self.sluices.open.replace(i) {
            let s = &mut self.sluices.list[old];
            s.front = None;
            if s.thorn == Thorn::Down {
                s.thorn = Thorn::Tell(0.0);
                if let Some(g) = s.gap {
                    self.skill_ev.push(Event::ThornTell { at: g.mid() });
                }
            }
        }
        let s = &mut self.sluices.list[i];
        s.front = Some(0.0);
        // 돌아오던 가시(예고 중)는 다시 여는 순간 그만둔다 — 물이 닿기를 기다리지 않는다.
        if matches!(s.thorn, Thorn::Tell(_)) {
            s.thorn = Thorn::Down;
        }
        let near = |a: &&Vec3, b: &&Vec3| {
            let p = self.player.pos;
            a.distance(p).total_cmp(&b.distance(p))
        };
        if let Some(at) = s.posts.iter().min_by(near).copied() {
            self.skill_ev.push(Event::SluicePull { at });
        }
        self.sync_sluices();
    }

    /// 물길의 한 틱(0390): 물머리가 나아가 틈에 닿으면 가시가 물러나고, 예고가 다한 가시는 솟는다.
    pub(super) fn tick_sluices(&mut self, dt: f32, ev: &mut Vec<Event>) {
        let mut changed = false;
        for i in 0..self.sluices.list.len() {
            let s = &mut self.sluices.list[i];
            let end = s.reach();
            if let Some(f) = s.front.filter(|f| *f < end) {
                let f = (f + SLUICE_FLOW * dt).min(end);
                s.front = Some(f);
                changed = true;
                if let Some(g) = s.gap.filter(|g| s.thorn == Thorn::Up && f >= g.far) {
                    s.thorn = Thorn::Down;
                    ev.push(Event::ThornFold { at: g.mid() });
                }
            }
            if let Thorn::Tell(e) = s.thorn {
                let e = e + dt;
                if e < THORN_TELE {
                    s.thorn = Thorn::Tell(e);
                    continue;
                }
                s.thorn = Thorn::Up;
                changed = true;
                if let Some(g) = s.gap {
                    self.thorn_rise(g, ev);
                }
            }
        }
        if changed {
            self.sync_sluices();
        }
    }

    /// 가시가 솟는다: 틈의 방랑자는 다치지 않고 가까운 끝으로 비켜 서고, 적은 찔려 휘청이며 역시 가까운 끝으로 밀린다(쓰러뜨리지는
    /// 않는다). 문지기 · 필드 보스는 아무 일도 없다.
    fn thorn_rise(&mut self, g: Gap, ev: &mut Vec<Event>) {
        ev.push(Event::ThornRise { at: g.mid() });
        let pl = &mut self.player;
        if g.holds(pl.pos, PLAYER_RADIUS) {
            pl.pos = g.nearest_end(pl.pos, PLAYER_RADIUS);
            pl.prev = pl.pos;
        }
        for en in &mut self.enemies {
            if !en.alive() || en.riding || en.boss || en.field || !g.holds(en.pos, en.radius) {
                continue;
            }
            en.pos = g.nearest_end(en.pos, en.radius);
            en.prev = en.pos;
            en.hp = (en.hp - THORN_PRICK).max(1);
            en.struck();
            if !en.rising() {
                en.knock = Vec3::ZERO;
                en.state = EState::Stagger {
                    t: 0.0,
                    dur: THORN_STAGGER,
                };
            }
            ev.push(Event::Slam {
                at: en.pos + Vec3::Y * en.height * 0.5,
            });
        }
    }

    /// 땅의 물 칸과 월드의 상자를 수문의 상태에 맞춘다(세운 뒤 · 물머리가 나아갈 때 · 가시가 바뀔 때).
    pub fn sync_sluices(&mut self) {
        let old = std::mem::take(&mut self.sluices.boxes);
        self.obstacles.retain(|o| !old.contains(o));
        let s = &mut self.sluices;
        if let Some(g) = &mut self.ground {
            for one in &s.list {
                for &(c, d) in &one.channel {
                    g.wet[c] = one.front.is_some_and(|f| d <= f);
                }
            }
        }
        s.boxes = s.blocking();
        self.obstacles.extend(s.boxes.iter().copied());
    }
}
