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
use super::*;
use crate::tuning::{
    BELL_REACH, BELL_REST, VENT_BAND, VENT_DY, VENT_KNOCK, VENT_REACH, VENT_REST, VENT_STAGGER,
};

/// 무엇이 고리를 내나.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum VentKind {
    /// 뿌리 구멍(0381 — 성소): 문지기의 뿌리 파동 — 싸우는 적을 휘청이게 한다.
    Root,
    /// 깨진 종 조각(0383 — 마을): 종지기의 울림 고리 한 겹 — 집 진 집게만 흔든다.
    Bell,
}

impl VentKind {
    /// 예고 초(문지기 · 종지기의 고리 예고 그대로).
    fn tele(self) -> f32 {
        match self {
            VentKind::Root => crate::species::WARDEN.wave_tele,
            VentKind::Bell => crate::species::BELLKEEPER.wave_tele,
        }
    }
    /// 퍼지는 빠르기(m/s).
    fn speed(self) -> f32 {
        match self {
            VentKind::Root => crate::species::WARDEN.wave_speed,
            VentKind::Bell => crate::species::BELLKEEPER.wave_speed,
        }
    }
    /// 쉬는 초.
    fn rest(self) -> f32 {
        match self {
            VentKind::Root => VENT_REST,
            VentKind::Bell => BELL_REST,
        }
    }
    /// 퍼지는 끝(m).
    pub fn reach(self) -> f32 {
        match self {
            VentKind::Root => VENT_REACH,
            VentKind::Bell => BELL_REACH,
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
        }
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
        let was_tell = self.telling().is_some();
        let was_front = self.front().is_some();
        self.t += dt;
        if self.t >= self.cycle() {
            self.t -= self.cycle();
            self.hit_player = false;
            self.hit.clear();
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
