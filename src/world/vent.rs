//! 뿌리 구멍(0381 — 성소의 기믹): 땅의 구멍이 문지기의 뿌리 파동(0027)을 혼자 낸다. 정해진 박자로 쉬고(`VENT_REST`) · 문지기와 같은
//! 고리 예고(`WARDEN.wave_tele`, 가운데 X — 받지 못한다) · 같은 빠르기로 `VENT_REACH`까지 퍼진다. 앞머리의 띠에 선 몸은 한 번씩 맞는다:
//! 방랑자는 한 눈금(맞음 한 자리 `wanderer_takes_hit`, 높이 뛰면 넘는다 — 문지기의 파동과 같은 규칙), **싸우는 중인 적은 피해 없이
//! 휘청인다**(`VENT_STAGGER` — 끌어들여 쓰는 수; 맞음이 아니라 붉게 번쩍이지도 · 엘리트가 부르지도 않는다). 서 있는 적(`Idle`) · 문지기 · 탄 것은 건드리지 않는다(파동이 구역을 깨우지 않는다).
//! 박자는 일정하다 — 배우고 나면 사이로 지나간다. 월드의 단계 `tick_vents`(수레 뒤).
//!
//! 깨진 종 조각(0383 — 마을의 기믹, `VentKind::Bell`): 같은 틀로 매달린 종 조각이 깨진 종지기의 울림 고리를 한 겹 낸다(종지기의 예고 ·
//! 빠르기, `BELL_REST` · `BELL_REACH`). 방랑자에게는 같다(한 눈금, 뛰면 넘는다). 적은 건드리지 않는다 — **집 진 집게(0349)만**:
//! 엎드린 집에 고리가 닿으면(방랑자가 터의 끈 안 · 보이는 자리에 있을 때) 집째 일어나고, 싸우다 집 속에 숨은 집에 닿으면 자세가
//! 단번에 깨져 집이 들린다(`HERMIT_PRIED`). 집게는 다가가거나 쏘아서는 일어나지 않는다 — 고리가 깨운다(`Enemy::bell_woken`).
//!
//! 울림판(0384 — 울림이 머무는 곳의 기믹, `VentKind::Plate`): 같은 틀이지만 퍼지는 고리가 아니라 **제자리 원판**이다. 쉬고
//! (`PLATE_REST`) · 예고(`PLATE_TELE` — 판 위의 돌이 떨며 떠오른다) · 띄움(그 순간 판 위의 것을 띄운다 — `PLATE_R` 안). 방랑자는 한
//! 눈금(뛰어서는 못 넘는다 — 비키거나 구르기의 무적으로 지난다), 싸우는 적은 피해 없이 `PLATE_STAGGER`초 휘청. 퍼짐(`front`)은
//! 띄운 뒤 흙먼지가 번지는 그림의 몫이다. 되울림 판(`Vent::echo`)은 예고의 소리를 내지 않고 `PLATE_ECHO_DELAY`초 뒤 맞은편 벽의
//! 자리에서 `Event::PlateEcho`가 운다 — 소리를 기다리면 늦다(예고 그림은 제자리).
//!
//! 줄 판(0384 7절 — 줄을 쥔 몸의 싸움터, `Vent::pulled`): 같은 울림판이지만 혼자 돌지 않는다 — 쉼의 처음에 멈춰 서 있다가
//! 문지기가 줄을 당기면(`pull`) 곧장 예고 · 띄움을 한 번 하고 다시 멈춘다. 2단계의 둘째 판은 그 한 번만 되울림이다.
use super::*;
use crate::tuning::{
    BELL_REACH, BELL_REST, PLATE_AFTER, PLATE_DY, PLATE_ECHO_DELAY, PLATE_HEARD, PLATE_R,
    PLATE_REST, PLATE_STAGGER, PLATE_TELE, VENT_BAND, VENT_DY, VENT_KNOCK, VENT_REACH, VENT_REST,
    VENT_STAGGER,
};

/// 무엇이 고리를 내나.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum VentKind {
    /// 뿌리 구멍(0381 — 성소): 문지기의 뿌리 파동 — 싸우는 적을 휘청이게 한다.
    Root,
    /// 깨진 종 조각(0383 — 마을): 종지기의 울림 고리 한 겹 — 집 진 집게만 흔든다.
    Bell,
    /// 울림판(0384 — 울림이 머무는 곳): 제자리 원판 — 위의 것을 띄운다.
    Plate,
}

impl VentKind {
    /// 예고 초(문지기 · 종지기의 고리 예고 그대로).
    fn tele(self) -> f32 {
        match self {
            VentKind::Root => crate::species::WARDEN.wave_tele,
            VentKind::Bell => crate::species::BELLKEEPER.wave_tele,
            VentKind::Plate => PLATE_TELE,
        }
    }
    /// 퍼지는 빠르기(m/s). 울림판은 띄운 뒤 흙먼지가 판 끝까지 번지는 빠르기.
    fn speed(self) -> f32 {
        match self {
            VentKind::Root => crate::species::WARDEN.wave_speed,
            VentKind::Bell => crate::species::BELLKEEPER.wave_speed,
            VentKind::Plate => PLATE_R / PLATE_AFTER,
        }
    }
    /// 쉬는 초.
    fn rest(self) -> f32 {
        match self {
            VentKind::Root => VENT_REST,
            VentKind::Bell => BELL_REST,
            VentKind::Plate => PLATE_REST,
        }
    }
    /// 퍼지는 끝(m).
    pub fn reach(self) -> f32 {
        match self {
            VentKind::Root => VENT_REACH,
            VentKind::Bell => BELL_REACH,
            VentKind::Plate => PLATE_R,
        }
    }
}

/// 땅의 구멍(또는 매달린 종 조각) 하나.
#[derive(Clone, Debug)]
pub struct Vent {
    pub kind: VentKind,
    /// 구멍의 자리(땅 위).
    pub pos: Vec3,
    /// 한 바퀴 안의 시각: 0 ~ `VENT_REST` 쉼, 그다음 `tele()` 예고, 그다음 퍼짐(앞머리 = 지난 초 × 빠르기).
    pub t: f32,
    /// 이번 고리가 이미 친 것(방랑자 · 적 번호).
    pub hit_player: bool,
    pub hit: Vec<usize>,
    /// 되울림(0384 — 울림판만): 예고의 소리가 이 자리(맞은편 벽)에서 늦게 닿는다. 없으면 판 자리에서 곧바로.
    pub echo: Option<Vec3>,
    /// 이번 예고의 되울림을 냈나.
    pub echoed: bool,
    /// 줄 판(0384 7절): 혼자 돌지 않고 문지기의 당김(`pull`)을 기다린다.
    pub pulled: bool,
    /// 줄 판이 당겨져 이번 한 바퀴(예고 → 띄움)를 도는 중.
    pub armed: bool,
}

impl Vent {
    /// `phase`초만큼 박자를 앞당겨 둔 구멍(구멍이 여럿이면 엇갈리게).
    #[cfg(test)]
    pub fn new(pos: Vec3, phase: f32) -> Self {
        Self::of(VentKind::Root, pos, phase)
    }

    /// 갈래를 정해 세운다.
    pub fn of(kind: VentKind, pos: Vec3, phase: f32) -> Self {
        let cycle = kind.rest() + kind.tele() + kind.reach() / kind.speed();
        Vent {
            kind,
            pos,
            t: phase.rem_euclid(cycle),
            hit_player: false,
            hit: Vec::new(),
            echo: None,
            echoed: false,
            pulled: false,
            armed: false,
        }
    }

    /// 줄 판(0384 7절): 멈춰 선 채 당김을 기다린다(쉼의 처음).
    pub fn rope(pos: Vec3) -> Self {
        let mut v = Self::of(VentKind::Plate, pos, 0.0);
        v.pulled = true;
        v
    }

    /// 당길 수 있나 — 줄 판이고 지금 멈춰 서 있다.
    pub fn idle_rope(&self) -> bool {
        self.pulled && !self.armed
    }

    /// 문지기가 줄을 당겼다(0384 7절): 다음 틱에 예고가 시작한다. `echo`면 이번 한 번의 예고 소리가 그 자리(맞은편 벽)에서 늦게 닿는다.
    pub fn pull(&mut self, echo: Option<Vec3>) {
        self.armed = true;
        self.t = (self.kind.rest() - 1e-4).max(0.0);
        self.echo = echo;
        self.echoed = false;
        self.hit_player = false;
        self.hit.clear();
    }

    /// 한 바퀴의 초(쉼 + 예고 + 퍼짐).
    pub fn cycle(&self) -> f32 {
        let k = self.kind;
        k.rest() + k.tele() + k.reach() / k.speed()
    }

    /// 퍼지는 끝(m).
    pub fn reach(&self) -> f32 {
        self.kind.reach()
    }

    /// 예고 중이면 채움(0 → 1).
    pub fn telling(&self) -> Option<f32> {
        let (rest, tele) = (self.kind.rest(), self.kind.tele());
        let e = self.t - rest;
        (0.0..tele).contains(&e).then(|| e / tele)
    }

    /// 퍼지는 중이면 앞머리의 반지름(m).
    pub fn front(&self) -> Option<f32> {
        let k = self.kind;
        let e = self.t - k.rest() - k.tele();
        let r = e * k.speed();
        (e >= 0.0 && r <= k.reach()).then_some(r)
    }

    /// 앞머리의 띠에 닿나(바닥 거리만 — 높이는 부르는 쪽이 본다).
    fn touches(&self, front: f32, p: Vec3, r: f32) -> bool {
        let d = vec2(p.x - self.pos.x, p.z - self.pos.z).length();
        (d - front).abs() <= VENT_BAND + r
    }

    /// 한 틱: (예고가 막 시작했나, 고리가 막 나왔나).
    fn step(&mut self, dt: f32) -> (bool, bool) {
        if self.pulled && !self.armed {
            return (false, false);
        }
        let was_tell = self.telling().is_some();
        let was_front = self.front().is_some();
        self.t += dt;
        if self.t >= self.cycle() {
            self.t -= self.cycle();
            self.hit_player = false;
            self.hit.clear();
            self.echoed = false;
            // 줄 판은 한 바퀴만 돌고 다시 멈춘다.
            if self.pulled {
                self.armed = false;
                self.t = 0.0;
                self.echo = None;
            }
        }
        (
            !was_tell && self.telling().is_some(),
            !was_front && self.front().is_some(),
        )
    }
}

impl World {
    pub(super) fn tick_vents(&mut self, t: &Tuning, dt: f32, ev: &mut Vec<Event>) {
        if self.vents.is_empty() {
            return;
        }
        let mut hurt_from = None;
        let p = self.player.pos;
        for k in 0..self.vents.len() {
            if self.vents[k].kind == VentKind::Plate {
                if let Some(from) = self.tick_plate(k, dt, ev) {
                    hurt_from = Some(from);
                }
                continue;
            }
            let (tell, rise) = self.vents[k].step(dt);
            let at = self.vents[k].pos;
            if tell {
                ev.push(Event::VentTell { at });
            }
            let bell = self.vents[k].kind == VentKind::Bell;
            if rise {
                ev.push(Event::VentRise { at, bell });
            }
            let Some(front) = self.vents[k].front() else {
                continue;
            };
            // 방랑자: 땅에 있으면 맞는다(바닥을 훑는 파동 — 높이 뛰면 넘는다, 문지기의 것과 같다). 파동은 땅을 따라 번진다:
            // 경사로는 타지만 단(`VENT_DY` 넘는 높이) · 벽 너머(길이 막힌 곳)는 닿지 않는다.
            let v = &self.vents[k];
            if !v.hit_player
                && self.player.air <= t[P::JumpClear]
                && (p.y - at.y).abs() <= VENT_DY
                && v.touches(front, p, PLAYER_RADIUS)
                && self.nav.as_ref().is_none_or(|n| n.clear(at, p, 0.1))
            {
                self.vents[k].hit_player = true;
                hurt_from = Some(at);
            }
            if bell {
                self.bell_shakes(k, front, p, t, ev);
                continue;
            }
            // 적: 싸우는 중인 것만 휘청인다(피해 없음).
            for i in 0..self.enemies.len() {
                let v = &self.vents[k];
                let en = &self.enemies[i];
                if !en.fighting()
                    || en.boss
                    || en.riding
                    || en.rising()
                    || v.hit.contains(&i)
                    || (en.pos.y - at.y).abs() > VENT_DY
                    || !v.touches(front, en.pos, en.radius)
                    || self.nav.as_ref().is_some_and(|n| !n.clear(at, en.pos, 0.1))
                {
                    continue;
                }
                self.vents[k].hit.push(i);
                let en = &mut self.enemies[i];
                let out = vec3(en.pos.x - at.x, 0.0, en.pos.z - at.z).normalize_or_zero();
                en.knock = out * VENT_KNOCK;
                en.state = EState::Stagger {
                    t: 0.0,
                    dur: VENT_STAGGER,
                };
                ev.push(Event::VentStagger {
                    at: en.pos + Vec3::Y * en.height * 0.5,
                });
            }
        }
        if hurt_from.is_some() {
            self.wanderer_takes_hit(t, ev, hurt_from, HP_UNIT);
        }
    }
}

impl World {
    /// 울림판 하나의 한 틱(0384): 예고 · 되울림 · 띄움. 방랑자가 띄워졌으면 판의 자리.
    fn tick_plate(&mut self, k: usize, dt: f32, ev: &mut Vec<Event>) -> Option<Vec3> {
        let (tell, rise) = self.vents[k].step(dt);
        let v = &self.vents[k];
        let at = v.pos;
        if tell {
            let echo = v.echo.is_some();
            ev.push(Event::PlateTell { at, echo });
            // 떨림벌레(0384)는 들리는 소리에 맞춰 친다 — 보통 판은 판 자리에서 울린다.
            if !echo {
                self.tremors_hear(at);
            }
        }
        let v = &self.vents[k];
        if let (Some(wall), Some(e)) = (v.echo, v.telling()) {
            if !v.echoed && e * PLATE_TELE >= PLATE_ECHO_DELAY {
                self.vents[k].echoed = true;
                ev.push(Event::PlateEcho { at: wall, from: at });
                // 전(0384): 되울림 판의 소리는 맞은편 벽에서 — 그쪽 벌레가 늦게, 판이 아닌 자리를 친다.
                self.tremors_hear(wall);
            }
        }
        if !rise {
            return None;
        }
        // 소리 삼키는 달팽이(0384)가 앉은 판은 뜨지 않는다 — 달팽이가 삼키고(싸우는 중이면 차오른다) 아무것도 띄우지 않는다.
        let on_seat = |p: Vec3| {
            vec2(p.x - at.x, p.z - at.z).length() <= crate::tuning::SNAIL_SEAT_R
                && (p.y - at.y).abs() <= VENT_DY
        };
        if let Some(en) = self
            .enemies
            .iter_mut()
            .find(|e| e.seated() && on_seat(e.pos))
        {
            en.swallow();
            ev.push(Event::PlateSwallow { at });
            return None;
        }
        ev.push(Event::PlateLift { at });
        let on = |p: Vec3, r: f32| {
            vec2(p.x - at.x, p.z - at.z).length() <= PLATE_R + r
                && p.y - at.y <= PLATE_DY
                && at.y - p.y <= VENT_DY
        };
        // 방랑자: 판 위면 맞는다 — 뛰어서는 못 넘는다(떠 있는 높이 `PLATE_DY` 안), 구르기의 무적은 통한다(`wanderer_takes_hit`).
        let p = self.player.pos;
        let hurt = (!self.vents[k].hit_player && on(p, PLAYER_RADIUS)).then(|| {
            self.vents[k].hit_player = true;
            at
        });
        // 적: 싸우는 중인 것만 피해 없이 띄워 휘청(문지기 · 필드 보스 · 탄 것 · 일어나는 것은 그대로).
        for i in 0..self.enemies.len() {
            let en = &self.enemies[i];
            if !en.fighting()
                || en.boss
                || en.riding
                || en.rising()
                || self.vents[k].hit.contains(&i)
                || !on(en.pos, en.radius)
            {
                continue;
            }
            self.vents[k].hit.push(i);
            let en = &mut self.enemies[i];
            en.knock = Vec3::ZERO;
            en.state = EState::Stagger {
                t: 0.0,
                dur: PLATE_STAGGER,
            };
            ev.push(Event::VentStagger {
                at: en.pos + Vec3::Y * en.height * 0.5,
            });
        }
        hurt
    }

    /// 줄을 쥔 몸이 줄을 당겼다(0384 7절): 멈춰 선 줄 판 가운데 방랑자에게 가까운 것부터 `n`개를 당긴다. 둘째부터는 되울림 —
    /// 소리는 줄(`from` — 싸움터 가운데)을 지나 판의 맞은편 벽 쪽(`PLATE_ECHO_FAR`배)에서 늦게 닿는다.
    pub(super) fn pull_plates(&mut self, from: Vec3, n: usize) {
        let p = self.player.pos;
        let flat = |a: Vec3| vec2(a.x - p.x, a.z - p.z).length();
        let mut idle: Vec<usize> = (0..self.vents.len())
            .filter(|&k| self.vents[k].idle_rope())
            .collect();
        idle.sort_by(|&a, &b| flat(self.vents[a].pos).total_cmp(&flat(self.vents[b].pos)));
        for (j, &k) in idle.iter().take(n).enumerate() {
            let at = self.vents[k].pos;
            let echo = (j > 0).then(|| {
                let far = from - (at - from) * crate::tuning::PLATE_ECHO_FAR;
                vec3(far.x, at.y, far.z)
            });
            self.vents[k].pull(echo);
        }
    }

    /// 소리 삼키는 달팽이(0384)를 가장 가까운 울림판(`PLATE_R` 안 — 터의 판) 가운데에 앉힌다: 엎드린 자리가 판 가운데라 앉은 자리
    /// (`Enemy::seated`)와 돌아갈 자리가 같다. 판이 곁에 없으면 그대로(앉지 못한 달팽이 — 늘 판 밖이다).
    pub fn seat_on_plate(&mut self, i: usize) {
        let at = self.enemies[i].pos;
        let flat = |p: Vec3| vec2(p.x - at.x, p.z - at.z).length();
        let seat = self
            .vents
            .iter()
            .filter(|v| v.kind == VentKind::Plate && flat(v.pos) <= PLATE_R * 2.0)
            .map(|v| v.pos)
            .min_by(|a, b| flat(*a).total_cmp(&flat(*b)));
        if let Some(p) = seat {
            self.enemies[i].pos = vec3(p.x, at.y, p.z);
        }
    }

    /// 종소리가 `at`에서 울린다(0384): 그 소리가 들리는 거리(`PLATE_HEARD` — 방랑자가 듣는 거리와 같다) 안의 떨림벌레가 그 박자로
    /// 둘레를 친다(`Enemy::hear` — 쫓는 중인 것만).
    pub(super) fn tremors_hear(&mut self, at: Vec3) {
        for en in &mut self.enemies {
            if vec2(en.pos.x - at.x, en.pos.z - at.z).length() <= PLATE_HEARD
                && (en.pos.y - at.y).abs() <= VENT_DY + PLATE_DY
            {
                en.hear();
            }
        }
    }

    /// 종 조각의 고리(0383)가 집 진 집게만 흔든다: 엎드린 집은 일으키고(방랑자가 터의 끈 안 · 같은 높이 · 보이는 자리에 있을
    /// 때 — 아무도 없는 터에서 혼자 일어났다 돌아가 눕지 않게), 숨은 집은 자세를 단번에 깨 연다(`add_poise` — 숨은 동안의
    /// 깨짐이라 `HERMIT_PRIED`만큼 휘청인다). 다른 적은 지나간다.
    fn bell_shakes(&mut self, k: usize, front: f32, p: Vec3, t: &Tuning, ev: &mut Vec<Event>) {
        let at = self.vents[k].pos;
        for i in 0..self.enemies.len() {
            let v = &self.vents[k];
            let en = &self.enemies[i];
            if !en.bell_woken()
                || v.hit.contains(&i)
                || (en.pos.y - at.y).abs() > VENT_DY
                || !v.touches(front, en.pos, en.radius)
                || self.nav.as_ref().is_some_and(|n| !n.clear(at, en.pos, 0.1))
            {
                continue;
            }
            if en.lying() {
                let near = en.home.is_some_and(|(home, _)| {
                    vec3(p.x - home.x, 0.0, p.z - home.z).length() <= en.leash
                }) && (p.y - en.pos.y).abs() <= crate::tuning::SIGHT_DY
                    && self.nav.as_ref().is_none_or(|n| n.clear(en.pos, p, 0.1));
                if near {
                    let mid = en.pos + Vec3::Y * en.height * 0.5;
                    self.vents[k].hit.push(i);
                    self.enemies[i].stir();
                    ev.push(Event::VentStagger { at: mid });
                }
            } else if en.hidden() {
                self.vents[k].hit.push(i);
                let en = &mut self.enemies[i];
                en.stance.lock = 0.0;
                let all = poise_max(en, t) * 2.0;
                add_poise(en, all, None, t, ev);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_vent_rests_tells_then_spreads_to_its_reach_and_starts_over() {
        let mut v = Vent::new(Vec3::ZERO, 0.0);
        let dt = 1.0 / 60.0;
        let mut told = 0;
        let mut rose = 0;
        let mut far: f32 = 0.0;
        let n = (v.cycle() * 2.0 / dt).round() as usize;
        for _ in 0..n {
            let (a, b) = v.step(dt);
            told += a as i32;
            rose += b as i32;
            if let Some(f) = v.front() {
                far = far.max(f);
                assert!(v.telling().is_none(), "never both");
            }
        }
        assert_eq!(
            (told, rose),
            (2, 2),
            "twice round, one tell and one ring each"
        );
        assert!(far > VENT_REACH - 0.2 && far <= VENT_REACH);
    }
}
