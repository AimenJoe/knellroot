//! 물 찾는 뿌리벌레(0390 6절 — 목마른 뿌리의 잡몹): 마른 동안은 빠르고 여리다. 흐르는 물길이 가까우면(`GRUB_SEEK`) 방랑자를 두고
//! **물로 간다** — 닿으면 물을 보고(등을 보인다) `GRUB_DRINK`초 마시고, 다 마시면 부풀어 느리고 단단해진다(`Thirst::Full`). 마시기
//! 전에 물이 마르면 다음 물로 간다. 맞으면 마시기를 그만두고 방랑자를 먼저 쫓는다(`Enemy::spurred` — 제자리로 돌아가면 잊는다).
//!
//! 어디로 갈지는 모으는 것(`gather.rs`)처럼 쫓는 적의 길(`way`)로 준다 — 길이 있는 동안 적은 공격을 고르지 않는다(`tick_chase`).
//! 물에 끌려 일어난 벌레(`Enemy::drawn`)는 방랑자를 본 것이 아니다: 갈 물이 없어지고 방랑자도 안 보이면 제자리로 돌아간다.
use super::*;
use crate::enemy::Thirst;
use crate::tuning::{GRUB_DRINK, GRUB_NUDGE, GRUB_SEEK, GRUB_SIP, SIGHT_RANGE};

fn flat(a: Vec3, b: Vec3) -> f32 {
    vec2(a.x - b.x, a.z - b.z).length()
}

impl World {
    /// 지금 물이 흐르는 물길의 칸 가운데 — 틈의 칸은 뺀다(틈에 모여 길을 막지 않게).
    pub(super) fn running_water(&self) -> Vec<Vec3> {
        let Some(g) = self.ground.as_ref() else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for s in &self.sluices.list {
            let Some(front) = s.front else { continue };
            for &(c, _) in s.channel.iter().filter(|c| c.1 <= front) {
                let at = g.center(c % g.w, c / g.w);
                if !s.gap.is_some_and(|gap| gap.holds(at, 0.0)) {
                    out.push(at);
                }
            }
        }
        out
    }

    /// 적 단계(길을 정하는 자리 — `tick_gatherers` 뒤): 목마른 벌레마다 갈 물을 고르거나, 마시기를 잇거나, 다 마셨으면 부푼다.
    pub(super) fn tick_grubs(&mut self, p: Vec3, dt: f32) {
        if !self.enemies.iter().any(|e| e.thirsty() && e.alive()) {
            return;
        }
        let water = self.running_water();
        let Some(nav) = self.nav.as_ref() else { return };
        for en in self.enemies.iter_mut().filter(|e| e.thirsty() && e.alive()) {
            // 제자리에 돌아왔으면(또는 돌아가는 중이면) 맞은 것도, 물에 끌린 것도 잊는다.
            if matches!(en.state, EState::Idle | EState::Return) {
                en.spurred = false;
                en.drawn = false;
            }
            if en.thirst == Thirst::Full
                || en.spurred
                || en.hop.is_some()
                || !matches!(en.state, EState::Idle | EState::Chase)
            {
                continue;
            }
            // 갈 물: 제자리의 끈 안, 가장 가까운 것 — 곧게 가거나 돌아가는 길이 있어야 한다.
            let (pos, r) = (en.pos, en.radius);
            let near = water
                .iter()
                .copied()
                .filter(|&c| flat(pos, c) <= GRUB_SEEK && (c.y - pos.y).abs() <= HIT_DY)
                .filter(|&c| en.home.is_none_or(|(h, _)| flat(h, c) <= en.leash))
                .min_by(|a, b| flat(pos, *a).total_cmp(&flat(pos, *b)));
            let sip = match en.thirst {
                Thirst::Drink(_) => GRUB_SIP + GRUB_NUDGE,
                Thirst::Dry | Thirst::Full => GRUB_SIP,
            };
            let way = near.and_then(|c| {
                if flat(pos, c) <= sip || nav.clear(pos, c, r) {
                    return Some((c, c));
                }
                let cell = nav.g.cell_of(c)?;
                let flow = self.home_flows.entry(cell).or_insert_with(|| nav.flow(c));
                nav.waypoint(flow, pos, r).map(|w| (c, w))
            });
            let Some((c, step)) = way else {
                en.thirst = Thirst::Dry;
                en.fit_swell();
                if en.drawn {
                    en.drawn = false;
                    let seen = flat(pos, p) <= SIGHT_RANGE && nav.clear(pos, p, 0.1);
                    if en.home.is_some() && !seen {
                        en.give_up();
                    }
                }
                continue;
            };
            en.drawn |= en.notice();
            if flat(pos, c) > sip {
                en.thirst = Thirst::Dry;
                en.fit_swell();
                en.way = Some(step);
                continue;
            }
            // 물가: 물을 보고 서서 마신다.
            en.way = Some(pos);
            if flat(pos, c) > 1e-3 {
                en.facing = (c.x - pos.x).atan2_d(c.z - pos.z);
            }
            let t = match en.thirst {
                Thirst::Drink(t) => t + dt,
                Thirst::Dry | Thirst::Full => 0.0,
            };
            if t < GRUB_DRINK {
                en.thirst = Thirst::Drink(t);
                en.fit_swell();
                continue;
            }
            // 다 마셨다: 부풀고, 이제 이 물가가 제자리다. 방랑자가 안 보이면 거기 머문다.
            en.thirst = Thirst::Full;
            en.fit_swell();
            en.way = None;
            let seen = flat(pos, p) <= SIGHT_RANGE && nav.clear(pos, p, 0.1);
            if en.home.is_some() {
                en.home = Some((pos, en.facing));
                if en.drawn && !seen {
                    en.state = EState::Idle;
                }
            }
            en.drawn = false;
        }
    }
}
