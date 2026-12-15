//! 당기는 뿌리(0386 — 뿌리의 안쪽의 기믹): 바닥을 가로지르는 뿌리줄(폭 두 칸 = 4 m, 길이 6 ~ 14 칸)과 그 한쪽 끝의 마디(뿌리가
//! 굵게 뭉친 혹). 뿌리 구멍(`vent`)과 같은 틀(쉼 → 예고 → 터짐)이지만 터짐이 한 순간이 아니라 **끌림**이다 — 쉬고(`ROOT_REST`) ·
//! 예고(`ROOT_TELE` — 줄 테두리가 밝아지고 잔뿌리가 마디 쪽으로 쓸린다, 마디 곁 `ROOT_HEARD` 안이면 조이는 소리) · 끌림
//! (`ROOT_PULL_TIME` — 줄 위에 몸 가운데가 있는 것을 줄의 길이 방향으로 마디 쪽에 `ROOT_PULL` m/s 끈다, 마디에서 멈춘다).
//!
//! - 방랑자: 땅에 서 있으면 끌린다 — 걷기에 **더하는** 빠르기라 거슬러 걸으면 느리게 나아간다. 구르는 동안 · 뛰어 떠 있는 동안은
//!   끌리지 않는다. 끌림만으로는 다치지 않는다(끌려간 끝에 있는 것이 친다).
//! - 적: 걷는 적 · 서 있는 적 · 쉬는 적 모두 끌린다 — **깨우지 않는다**(자리만 옮긴다). 문지기 · 필드 보스(`boss`) · 탄 것 ·
//!   2단계로 일어나는 것 · 잠긴 것 · 매달린 것 · 바닥에 박힌 뿌리 손 · 뛰는 몸 · 뿌리 들쥐(`tick_rats` — 끌기 전에 줄 밖으로 뛴다)는
//!   끌리지 않는다. 엮인 잔재(`world::bound`)는 셋 다
//!   제 몸으로 끌린다(엮임이 끌림을 거스르지 않는다). 끌림이 끝날 때 마디 곁 `ROOT_BUMP_R` 안에 끌릴 수 있는
//!   적이 둘 이상 모였으면 서로 부딪힌다: 그 가운데 싸우는 중인 것이 피해 없이 `ROOT_BUMP`초 휘청인다(서 있던 것은 깨우지 않고
//!   그대로 — 뿌리 구멍과 같은 규칙, 사건은 같은 `VentStagger`).
//! - 마디를 친다: 방랑자의 손의 타(평타 · 강타 — `apply_strike`가 부른다)와 날아가는 탄(`fly_bolts`가 부른다)이 마디(`ROOT_KNOT_R`)에
//!   닿으면 그 줄이 `ROOT_STOP`초 멈춘다(예고도 끌림도 없다, 끌리는 중이면 바로 끊긴다) — 멈춤이 끝나면 곧바로 예고부터 다시 돈다.
//!   마디는 적이 아니다: 락온 · 조준에 잡히지 않고 부서지지 않는다. 탄은 마디를 지나간다(멈추지 않는다).
//! - 쥔 것의 줄(0386 7절 — `finger`): 문지기 싸움터의 줄은 쥔 것의 손가락이 하나씩 쥐었다. 제 박자로 돌지 않고 손이 당길 때만
//!   (`grab` — `world/grasp.rs`) 한 번 예고하고 끈다. 그 마디를 치면 줄이 멈추는 대신 손가락이 닳고(`Enemy::wear_finger`), 다
//!   닳아 펴지면(`open`) 그 줄은 다시 끌지 않는다. 마디는 끊기지 않는다 — 놓일 뿐이다(0386 10.4).
//!
//! - 기다리는 줄(`waits` — 스테이지가 기의 줄에 단다, Stage 6 QA): 판이 시작될 때 돌지 않다가 방랑자가 줄의 테에서 `ROOT_WAKE`
//!   안에 처음 들면 예고부터 돈다 — 들어서면 처음 한 번 꼭 끌린다(0386 5절). 그 뒤로는 제 박자. 기다리는 동안 마디를 치면 그때부터 돈다.
//!
//! 월드의 단계 `tick_roots`(뿌리 구멍 뒤 · 부딪힘 앞 — 옮긴 자리는 `collide`가 벽 · 턱 밖으로 민다).
use super::*;
use crate::tuning::{
    ROOT_BUMP, ROOT_BUMP_R, ROOT_KNOT_R, ROOT_PULL, ROOT_PULL_TIME, ROOT_REST, ROOT_STOP,
    ROOT_TELE, ROOT_WAKE, VENT_DY,
};

/// 뿌리줄 하나.
#[derive(Clone, Debug)]
pub struct Root {
    /// 줄의 꼬리 끝(마디 반대쪽 끝의 가장자리, 가운데 줄 위).
    pub tail: Vec3,
    /// 마디의 자리(땅 위) — 끌림이 멈추는 곳.
    pub knot: Vec3,
    /// 줄의 반폭(m).
    pub half: f32,
    /// 한 바퀴 안의 시각: 0 ~ `ROOT_REST` 쉼, 그다음 `ROOT_TELE` 예고, 그다음 `ROOT_PULL_TIME` 끌림.
    pub t: f32,
    /// 마디를 맞아 멈춘 남은 초(0이면 돈다).
    pub stop: f32,
    /// 마디를 친 마지막 휘두르기(한 휘두르기에 한 번).
    pub struck_by: u32,
    /// 쥔 것(0386 7절)의 손가락이 쥔 줄이면 그 손가락의 번호(스테이지가 문지기 싸움터의 줄에 단다) — 제 박자로 돌지 않는다.
    pub finger: Option<u8>,
    /// 손가락이 펴졌다(월드가 손의 마디를 보고 맞춘다) — 그 줄은 다시 끌지 않는다.
    pub open: bool,
    /// 손이 당긴 한 번이 도는 중(예고 → 끌림 — 끝나면 쉼으로 돌아와 멈춘다).
    live: bool,
    /// 방랑자가 처음 곁에 들기를 기다린다(기의 줄 — `waiting`): 그때까지 돌지 않는다.
    pub waits: bool,
}

impl Root {
    /// 꼬리 끝 · 마디 · 반폭 — `phase`초만큼 박자를 앞당겨 둔다(줄이 여럿이면 엇갈리게).
    pub fn new(tail: Vec3, knot: Vec3, half: f32, phase: f32) -> Self {
        Root {
            tail,
            knot,
            half,
            t: phase.rem_euclid(Self::cycle()),
            stop: 0.0,
            struck_by: 0,
            finger: None,
            open: false,
            live: false,
            waits: false,
        }
    }

    /// 기의 줄로 단다(Stage 6 QA): 쉼에서 멈춰 방랑자가 처음 곁(`ROOT_WAKE`)에 들기를 기다린다 — 들면 예고부터(`wake`).
    pub fn waiting(mut self) -> Self {
        self.waits = true;
        self.t = 0.0;
        self
    }

    /// `p`가 줄의 테에서 `r` m 안(바닥 — 꼬리 · 마디 끝 너머로도 `r`까지)인가.
    pub fn near(&self, p: Vec3, r: f32) -> bool {
        let d = vec3(p.x - self.tail.x, 0.0, p.z - self.tail.z);
        let f = self.dir();
        let along = d.dot(f);
        let off = (d - f * along).length();
        (-r..=self.len() + self.half * 0.5 + r).contains(&along)
            && off <= self.half + r
            && (p.y - self.knot.y).abs() <= VENT_DY
    }

    /// 기다리던 줄이 깬다: 예고의 첫머리부터 돈다 — 깼으면 참(이미 돌면 거짓).
    pub fn wake(&mut self) -> bool {
        if !self.waits {
            return false;
        }
        self.waits = false;
        self.t = ROOT_REST;
        true
    }

    /// 쥔 것의 손가락 `i`가 쥔 줄로 단다(0386 7절): 쉼에서 멈춰 손의 당김을 기다린다.
    pub fn held_by(mut self, i: u8) -> Self {
        self.finger = Some(i);
        self.t = 0.0;
        self
    }

    /// 쥔 것의 손이 이 줄을 당긴다(0386 7절): 쥔 채 쉬고 있으면 예고부터 한 번 돈다 — 당겼으면 참.
    pub fn grab(&mut self) -> bool {
        if self.finger.is_none() || self.open || self.live {
            return false;
        }
        self.live = true;
        self.t = ROOT_REST;
        true
    }

    /// 쥔 줄이 손을 기다리나(쥔 채 쉬는 중 — 당길 수 있다).
    pub fn idle(&self) -> bool {
        self.finger.is_some() && !self.open && !self.live
    }

    /// 쥔 줄을 처음으로(0386 7절 — 손이 잠들었다 · 다시 섰다): 손가락이 쥔 채 쉰다.
    pub fn regrip(&mut self) {
        self.open = false;
        self.live = false;
        self.t = 0.0;
        self.stop = 0.0;
    }

    /// 손가락이 펴졌다(0386 7절): 도는 당김도 그 자리에서 놓는다 — 다시 끌지 않는다.
    pub fn release(&mut self) {
        self.open = true;
        self.live = false;
        self.t = 0.0;
    }

    /// 한 바퀴의 초.
    pub fn cycle() -> f32 {
        ROOT_REST + ROOT_TELE + ROOT_PULL_TIME
    }

    /// 꼬리에서 마디까지의 길이(m, 바닥).
    pub fn len(&self) -> f32 {
        vec2(self.knot.x - self.tail.x, self.knot.z - self.tail.z).length()
    }

    /// 끄는 쪽(꼬리 → 마디, 바닥의 단위 벡터).
    pub fn dir(&self) -> Vec3 {
        vec3(self.knot.x - self.tail.x, 0.0, self.knot.z - self.tail.z).normalize_or_zero()
    }

    /// 멈춰 있나(마디를 맞았다).
    pub fn stopped(&self) -> bool {
        self.stop > 0.0
    }

    /// 예고 중이면 채움(0 → 1).
    pub fn telling(&self) -> Option<f32> {
        let e = self.t - ROOT_REST;
        (!self.stopped() && !self.open && (0.0..ROOT_TELE).contains(&e)).then(|| e / ROOT_TELE)
    }

    /// 끄는 중이면 지난 몫(0 → 1).
    pub fn pulling(&self) -> Option<f32> {
        let e = self.t - ROOT_REST - ROOT_TELE;
        (!self.stopped() && !self.open && (0.0..ROOT_PULL_TIME).contains(&e))
            .then(|| e / ROOT_PULL_TIME)
    }

    /// 끌림이 시작되기까지 남은 초(끄는 중이면 0) — 끌 일이 없으면(펴진 줄 · 손을 기다리는 쥔 줄) `None`. 뿌리 들쥐(0386 6절)가
    /// 이것을 보고 미리 비킨다. 멈춘 줄은 멈춤이 끝나면 예고부터 돈다.
    pub fn due(&self) -> Option<f32> {
        if self.open || self.waits || (self.finger.is_some() && !self.live) {
            return None;
        }
        if self.pulling().is_some() {
            return Some(0.0);
        }
        if self.stopped() {
            return Some(self.stop + ROOT_TELE);
        }
        let start = ROOT_REST + ROOT_TELE;
        Some(if self.t < start {
            start - self.t
        } else {
            start + Self::cycle() - self.t
        })
    }

    /// 손이 당긴 한 번이 아직 도나(쥔 줄 — 예고 또는 끌림).
    pub fn running(&self) -> bool {
        self.live
    }

    /// `p`가 줄 위(몸 가운데가 줄의 네모 안 — 마디의 칸까지)면 꼬리에서 길이 방향으로 간 거리(m).
    pub fn along(&self, p: Vec3) -> Option<f32> {
        let d = vec3(p.x - self.tail.x, 0.0, p.z - self.tail.z);
        let f = self.dir();
        let along = d.dot(f);
        let off = (d - f * along).length();
        (along >= 0.0 && along <= self.len() + self.half * 0.5 && off <= self.half)
            .then_some(along)
            .filter(|_| (p.y - self.knot.y).abs() <= VENT_DY)
    }

    /// 이번 틱에 `p`를 옮길 만큼(마디를 넘지 않게) — 줄 밖이거나 이미 마디면 0.
    fn drag(&self, p: Vec3, dt: f32) -> Vec3 {
        match self.along(p) {
            Some(a) if a < self.len() => self.dir() * (ROOT_PULL * dt).min(self.len() - a),
            _ => Vec3::ZERO,
        }
    }

    /// 마디를 맞았다: `ROOT_STOP`초 멈추고, 멈춤이 끝나면 예고부터 다시 돈다(끌리는 중이었으면 바로 끊긴다).
    pub fn strike(&mut self) {
        self.waits = false;
        self.stop = ROOT_STOP;
        self.t = ROOT_REST;
    }

    /// 한 틱: (예고가 막 시작했나, 끌림이 막 끝났나).
    fn step(&mut self, dt: f32) -> (bool, bool) {
        // 쥔 줄(0386 7절): 손이 당긴 한 번만 돈다 — 예고의 시작은 당긴 손이 알린다(`grab`이 시각을 예고의 첫머리에 둔다).
        if self.finger.is_some() {
            if !self.live {
                return (false, false);
            }
            let was_pull = self.pulling().is_some();
            self.t += dt;
            if self.t >= Self::cycle() {
                self.t = 0.0;
                self.live = false;
            }
            return (false, was_pull && self.pulling().is_none());
        }
        if self.waits {
            return (false, false);
        }
        if self.stopped() {
            self.stop = (self.stop - dt).max(0.0);
            // 멈춤이 끝나는 틱 — `strike`가 시각을 예고의 첫머리에 두었으니 예고가 지금 시작한다.
            return (!self.stopped(), false);
        }
        let was_tell = self.telling().is_some();
        let was_pull = self.pulling().is_some();
        self.t += dt;
        if self.t >= Self::cycle() {
            self.t -= Self::cycle();
        }
        let told = !was_tell && self.telling().is_some();
        // 줄이 처음 돌기 시작한 자리가 예고 한가운데여도 다음 바퀴부터는 쉼에서 시작한다.
        let ended = was_pull && self.pulling().is_none();
        (told, ended)
    }
}

impl World {
    /// 뿌리 들쥐(0386 6절)를 가장 가까운 뿌리줄(쥔 것의 줄은 빼고)에 앉힌다: 그 줄을 길로 주고 가운데 줄 위로 옮긴다. 비키는 쪽은
    /// 들쥐가 서 있던 쪽(지도의 표지가 줄 곁에 있다). 줄이 없으면 그대로 — 앉혔으면 참.
    pub fn seat_rat(&mut self, i: usize) -> bool {
        let p = self.enemies[i].pos;
        let best = self
            .roots
            .iter()
            .enumerate()
            .filter(|(_, r)| r.finger.is_none())
            .map(|(k, r)| {
                let rail = crate::enemy::Rail {
                    root: k,
                    tail: r.tail,
                    knot: r.knot,
                    half: r.half,
                    side: 1.0,
                    off: false,
                    run: 1.0,
                };
                let on = rail.at(rail.along(p));
                (vec2(p.x - on.x, p.z - on.z).length(), rail)
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((_, mut rail)) = best else {
            return false;
        };
        let on = rail.at(rail.along(p));
        let d = rail.dir();
        if vec3(p.x - on.x, 0.0, p.z - on.z).dot(vec3(d.z, 0.0, -d.x)) < 0.0 {
            rail.side = -1.0;
        }
        let en = &mut self.enemies[i];
        en.pos = vec3(on.x, en.pos.y, on.z);
        en.prev = en.pos;
        en.home = Some((en.pos, d.x.atan2_d(d.z)));
        en.facing = d.x.atan2_d(d.z);
        en.rail = Some(rail);
        true
    }

    /// 뿌리 들쥐의 한 틱(0386 6절 — 적의 틱 앞): 제 줄이 끌기 `ROOT_TELE + RAT_LEAD`초 안이면 줄 밖으로 한 번 뛰고(비키는 쪽이
    /// 막혔으면 맞은쪽 — 둘 다 막혔으면 그대로), 끌림이 지나 다음 끌림이 멀면 다시 줄 위로 뛰어 든다. 사건은 없다 — 몸짓만.
    pub(super) fn tick_rats(&mut self) {
        use crate::tuning::{RAT_CLEAR, RAT_LEAD};
        let warn = ROOT_TELE + RAT_LEAD;
        for i in 0..self.enemies.len() {
            let en = &self.enemies[i];
            let Some(mut rail) = en.rail else { continue };
            if !en.alive() || en.hop.is_some() {
                continue;
            }
            let Some(root) = self.roots.get(rail.root) else {
                continue;
            };
            let soon = root.due().is_some_and(|d| d <= warn);
            let (from, radius) = (en.pos, en.radius);
            let on = rail.at(rail.along(from));
            let land = |to: Vec3| -> Option<Vec3> {
                match &self.nav {
                    Some(nav) => (nav.g.cell_of(to).is_some() && nav.clear(from, to, radius))
                        .then(|| vec3(to.x, nav.g.height(to), to.z)),
                    None => Some(vec3(to.x, from.y, to.z)),
                }
            };
            let to = if soon && !rail.off {
                let out = rail.half + RAT_CLEAR + radius;
                let first = land(on + rail.aside() * out);
                let spot = first.or_else(|| {
                    rail.side = -rail.side;
                    land(on + rail.aside() * out)
                });
                rail.off = spot.is_some();
                spot
            } else if !soon && rail.off && root.pulling().is_none() {
                rail.off = false;
                Some(land(on).unwrap_or(vec3(on.x, from.y, on.z)))
            } else {
                None
            };
            let en = &mut self.enemies[i];
            if let Some(to) = to {
                en.hop = Some(crate::enemy::Hop::new(from, to));
            }
            en.rail = Some(rail);
        }
    }

    /// 당기는 뿌리의 한 틱(0386): 예고 · 끌림 · 끌림 끝의 부딪힘.
    pub(super) fn tick_roots(&mut self, t: &Tuning, dt: f32, ev: &mut Vec<Event>) {
        if self.roots.is_empty() {
            return;
        }
        for k in 0..self.roots.len() {
            // 기다리던 줄: 방랑자가 처음 곁에 들면 예고부터(그 틱의 `step`은 예고 안에서 걸으니 알림은 여기서).
            let woke = self.roots[k].waits
                && self.roots[k].near(self.player.pos, ROOT_WAKE)
                && self.roots[k].wake();
            let (told, ended) = self.roots[k].step(dt);
            let knot = self.roots[k].knot;
            if told || woke {
                ev.push(Event::RootTell { at: knot });
            }
            if self.roots[k].pulling().is_some() {
                let r = &self.roots[k];
                // 방랑자: 땅에 서 있을 때만(구르기 · 뛰기는 땅에서 떨어진다).
                let pl = &self.player;
                let grounded = pl.air <= t[P::JumpClear]
                    && !matches!(pl.state, PState::Dodge { .. } | PState::Jump { .. });
                if grounded {
                    let d = r.drag(pl.pos, dt);
                    self.player.pos += d;
                }
                for i in 0..self.enemies.len() {
                    if !pulled(&self.enemies[i]) {
                        continue;
                    }
                    let d = self.roots[k].drag(self.enemies[i].pos, dt);
                    self.enemies[i].pos += d;
                }
            }
            if ended {
                self.roots_bump(k, ev);
            }
        }
    }

    /// 끌림이 끝났다: 마디 곁에 끌릴 수 있는 적이 둘 이상 모였으면 싸우는 것들이 피해 없이 휘청인다.
    fn roots_bump(&mut self, k: usize, ev: &mut Vec<Event>) {
        let knot = self.roots[k].knot;
        let near = |en: &Enemy| {
            pulled(en)
                && vec2(en.pos.x - knot.x, en.pos.z - knot.z).length() <= ROOT_BUMP_R + en.radius
                && (en.pos.y - knot.y).abs() <= VENT_DY
        };
        if self.enemies.iter().filter(|e| near(e)).count() < 2 {
            return;
        }
        for en in &mut self.enemies {
            if !near(en) || !en.fighting() {
                continue;
            }
            en.knock = Vec3::ZERO;
            en.state = EState::Stagger {
                t: 0.0,
                dur: ROOT_BUMP,
            };
            ev.push(Event::VentStagger {
                at: en.pos + Vec3::Y * en.height * 0.5,
            });
        }
    }

    /// `p`가 지금 끄는 줄 위인가(0386 — 엮인 잔재의 끝은 그동안 옆자리를 찾지 않는다).
    pub(super) fn pulling_at(&self, p: Vec3) -> bool {
        self.roots
            .iter()
            .any(|r| r.pulling().is_some() && r.along(p).is_some())
    }

    /// 방랑자의 손의 타가 마디에 닿나(0386): 칼끝의 거리(`range`) · 부채꼴(`arc`도, 둥근 타면 무시) · 길 모양이면 길의 반폭 안 · 같은 높이.
    /// 닿은 줄은 멈추고 `RootStop`. 한 휘두르기에 한 번. 쥔 것의 줄이면 멈추는 대신 그 손가락이 이 타의 피해(`dmg`)만큼 닳는다
    /// (`grasp_wear`).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn strike_knots(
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
        let mut worn: Vec<usize> = Vec::new();
        for (k, r) in self.roots.iter_mut().enumerate() {
            if r.struck_by == swing || r.open || (r.knot.y - body).abs() > HIT_DY {
                continue;
            }
            let d = vec3(r.knot.x - p.x, 0.0, r.knot.z - p.z);
            let hit = match lane {
                Some(w) => {
                    let along = d.dot(f);
                    let off = (d - f * along).length();
                    along + ROOT_KNOT_R >= 0.0
                        && along - ROOT_KNOT_R <= range
                        && off <= w + ROOT_KNOT_R
                }
                None => {
                    let dir = if d.length() > 1e-4 { d.normalize() } else { f };
                    d.length() - ROOT_KNOT_R <= range && (circle || dir.dot(f) >= half)
                }
            };
            if hit {
                r.struck_by = swing;
                if r.finger.is_some() {
                    worn.push(k);
                    continue;
                }
                r.strike();
                ev.push(Event::RootStop { at: r.knot });
            }
        }
        for k in worn {
            self.grasp_wear(k, dmg, ev);
        }
    }

    /// 날아가는 탄의 이번 걸음(`from`에서 `dir`로 `len` m)이 마디에 닿나(0386) — 닿은 줄은 멈춘다. 탄은 그대로 간다. 쥔 것의 줄이면
    /// 그 손가락이 탄의 피해(`dmg`)만큼 닳는다 — 탄이 마디에 가장 가까이 지나는 걸음에서 한 번(걸음마다 세지 않게).
    pub(super) fn bolt_knots(
        &mut self,
        from: Vec3,
        dir: Vec3,
        len: f32,
        dmg: i32,
        ev: &mut Vec<Event>,
    ) {
        let mut worn: Vec<usize> = Vec::new();
        for (i, r) in self.roots.iter_mut().enumerate() {
            let c = vec3(r.knot.x, from.y, r.knot.z);
            if (from.y - r.knot.y) < -HIT_DY || (from.y - r.knot.y) > HIT_DY + BOLT_HEIGHT {
                continue;
            }
            let along = (c - from).dot(dir);
            let k = along.clamp(0.0, len);
            if (from + dir * k).distance(c) > ROOT_KNOT_R + BOLT_RADIUS {
                continue;
            }
            if r.finger.is_some() {
                if !r.open && (0.0..len).contains(&along) {
                    worn.push(i);
                }
            } else if !r.stopped() {
                r.strike();
                ev.push(Event::RootStop { at: r.knot });
            }
        }
        for i in worn {
            self.grasp_wear(i, dmg, ev);
        }
    }
}

/// 이 적을 뿌리가 끄나: 살아 있고 땅을 걷는 몸(문지기 · 필드 보스 · 탄 것 · 일어나는 것 · 잠긴 것 · 매달린 것 · 바닥에 박힌 것
/// (뿌리 손 0386 — `Enemy::embedded`) · 뛰는 몸 · 뿌리 들쥐(제가 비킨다)는 아니다).
fn pulled(en: &Enemy) -> bool {
    en.alive()
        && !en.boss
        && !en.riding
        && !en.rising()
        && !en.sunk()
        && !en.rope
        && !en.embedded()
        && en.hop.is_none()
        && en.def().behavior != crate::species::Behavior::Scurry
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 0386 6절(뿌리 들쥐가 본다): 끌림까지 남은 초 — 쉬는 동안은 쉼 + 예고의 남은 몫, 끄는 동안은 0, 멈춘 줄은 멈춤 + 예고,
    /// 펴진 줄 · 손을 기다리는 쥔 줄은 끌 일이 없다.
    #[test]
    fn a_root_knows_how_long_until_it_pulls() {
        let r = Root::new(Vec3::ZERO, vec3(10.0, 0.0, 0.0), 2.0, 1.0);
        assert!((r.due().unwrap() - (ROOT_REST + ROOT_TELE - 1.0)).abs() < 1e-5);
        let r = Root::new(
            Vec3::ZERO,
            vec3(10.0, 0.0, 0.0),
            2.0,
            ROOT_REST + ROOT_TELE + 0.1,
        );
        assert_eq!(r.due(), Some(0.0));
        let mut r = Root::new(Vec3::ZERO, vec3(10.0, 0.0, 0.0), 2.0, 0.0);
        r.strike();
        assert!((r.due().unwrap() - (ROOT_STOP + ROOT_TELE)).abs() < 1e-5);
        let mut held = Root::new(Vec3::ZERO, vec3(10.0, 0.0, 0.0), 2.0, 0.0).held_by(0);
        assert_eq!(held.due(), None);
        assert!(held.grab());
        assert!((held.due().unwrap() - ROOT_TELE).abs() < 1e-5);
        held.release();
        assert_eq!(held.due(), None);
    }

    /// Stage 6 QA(기의 첫 끌림): 기다리는 줄은 오래 지나도 돌지 않다가(끌 일이 없다) 깨면 예고의 첫머리부터 — 예고 `ROOT_TELE` 뒤에
    /// 끈다. 곁은 줄의 테에서 재고(끝 너머로도), 기다리는 동안 마디를 치면 기다림이 풀린다.
    #[test]
    fn a_waiting_root_holds_until_woken_then_tells_first() {
        let mut r = Root::new(Vec3::ZERO, vec3(10.0, 0.0, 0.0), 2.0, 2.5).waiting();
        let dt = 1.0 / 60.0;
        for _ in 0..600 {
            assert_eq!(r.step(dt), (false, false));
            assert!(r.telling().is_none() && r.pulling().is_none());
        }
        assert_eq!(r.due(), None);
        assert!(r.near(vec3(5.0, 0.0, 2.0 + 3.9), 4.0) && !r.near(vec3(5.0, 0.0, 2.0 + 4.1), 4.0));
        assert!(r.near(vec3(-3.9, 0.0, 0.0), 4.0) && !r.near(vec3(-4.1, 0.0, 0.0), 4.0));
        assert!(r.wake() && !r.wake());
        assert_eq!(r.telling(), Some(0.0));
        assert!((r.due().unwrap() - ROOT_TELE).abs() < 1e-5);
        let mut struck = Root::new(Vec3::ZERO, vec3(10.0, 0.0, 0.0), 2.0, 0.0).waiting();
        struck.strike();
        assert!(!struck.waits);
    }

    #[test]
    fn a_root_rests_tells_pulls_then_starts_over() {
        let mut r = Root::new(Vec3::ZERO, vec3(10.0, 0.0, 0.0), 2.0, 0.0);
        let dt = 1.0 / 60.0;
        let (mut told, mut ended, mut pulled) = (0, 0, 0);
        let n = (Root::cycle() * 2.0 / dt).round() as usize + 1;
        for _ in 0..n {
            let (a, b) = r.step(dt);
            told += a as i32;
            ended += b as i32;
            pulled += r.pulling().is_some() as i32;
            assert!(
                !(r.telling().is_some() && r.pulling().is_some()),
                "never both"
            );
        }
        assert_eq!((told, ended), (2, 2), "twice round");
        let want = (2.0 * ROOT_PULL_TIME / dt).round() as i32;
        assert!((pulled - want).abs() <= 2, "{pulled} vs {want}");
    }
}
