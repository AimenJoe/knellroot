//! 엮인 잔재(0386 6절 — 뿌리의 안쪽의 잡몹): 잔재 셋이 뿌리 끈으로 엮여 한 줄로 움직인다.
//!
//! - 선다: 지도의 표지 하나에 셋(`World::spawn_bound` — 스테이지가 표지의 자리에 가운데를 세운 뒤 부른다). 가운데가 이끌고, 양끝은
//!   가운데의 바라보는 쪽에 직각으로 `BOUND_GAP`씩 옆에 선다(`Enemy::bond` — 무리의 가운데 번호와 제 자리).
//! - 움직인다: 가운데는 보통의 쫓기. 양끝은 쫓는 동안 제 손이 닿는 거리(`reach`)가 아니면 방랑자 대신 가운데의 옆자리로 걷는다
//!   (`bound_ways` — 길 지도의 `way`를 그 자리로 바꾼다: 걷기 · 퍼지기 · 벽은 쫓기의 것 그대로). 닿는 거리면 제 손으로 친다.
//!   당기는 뿌리(`world::roots`)가 끄는 줄 위의 끝은 옆자리를 찾지 않는다 — 셋 모두 줄과 함께 끌린다(끌림을 거슬러 걷지 않게).
//! - 풀린다: 하나가 쓰러지면 엮임이 풀려 나머지는 따로 쫓는다(`tick_bonds`). 가운데가 먼저 쓰러졌으면 싸우는 양끝이 피해 없이
//!   `BOUND_SNAP`초 휘청인다(사건은 뿌리 구멍 · 뿌리의 부딪힘과 같은 `VentStagger`).
//!
//! 월드의 단계: `tick_enemies`의 머리(길 지도 다음 — 엮임 풀기)와 길 다음(옆자리).
use super::*;
use crate::enemy::Bond;
use crate::tuning::{BOUND_GAP, BOUND_SNAP};

impl World {
    /// 엮인 잔재 무리를 세운다(0386): 번호 `lead`(표지의 자리에 이미 선 가운데)의 양옆에 같은 종 둘을 세우고 셋을 엮는다 — 양끝은
    /// 가운데의 등급 · 제자리(바라보는 쪽) · 끈 · 청소자 여부를 따른다. 옆자리가 벽 · 기둥에 막히면 가운데 자리에 세운다(부딪힘이
    /// 가른다). 세운 양끝의 번호(적 목록 끝에 붙는다 — 앞의 번호는 그대로).
    pub fn spawn_bound(&mut self, lead: usize) -> [usize; 2] {
        let (kind, at, f, tier, home, leash, docile, state, radius) = {
            let e = &self.enemies[lead];
            (
                e.kind,
                e.pos,
                e.facing_dir(),
                e.tier,
                e.home,
                e.leash,
                e.docile,
                e.state,
                e.radius,
            )
        };
        self.enemies[lead].bond = Some(Bond { lead, side: 0.0 });
        let side = vec3(f.z, 0.0, -f.x);
        [-1.0f32, 1.0].map(|k| {
            let spot = at + side * (k * BOUND_GAP);
            let open = self.nav.as_ref().is_none_or(|n| n.clear(at, spot, radius));
            let mut e = Enemy::new(kind, if open { spot } else { at });
            e.set_tier(tier);
            match home {
                Some((_, facing)) => e.place(facing),
                None => e.state = state,
            }
            e.leash = leash;
            e.docile = docile;
            e.bond = Some(Bond { lead, side: k });
            self.enemies.push(e);
            self.enemies.len() - 1
        })
    }

    /// 엮임 풀기(0386): 무리에 쓰러진 것이 있으면 무리 모두의 엮임을 푼다 — 가운데가 쓰러졌으면 싸우는 양끝이 `BOUND_SNAP`초
    /// 휘청인다(피해 없음). 이미 풀린 무리는 다시 휘청이지 않는다("먼저" 쓰러진 것이 가운데일 때만).
    pub(super) fn tick_bonds(&mut self, ev: &mut Vec<Event>) {
        // 쓰러진 것이 있는 무리(가운데 번호)와 가운데가 쓰러졌나.
        let mut broken: Vec<(usize, bool)> = Vec::new();
        for en in &self.enemies {
            if let Some(b) = en.bond {
                if !en.alive() && !broken.iter().any(|&(l, _)| l == b.lead) {
                    let lead_fell = self.enemies.get(b.lead).is_none_or(|l| !l.alive());
                    broken.push((b.lead, lead_fell));
                }
            }
        }
        if broken.is_empty() {
            return;
        }
        for en in &mut self.enemies {
            let Some(b) = en.bond else { continue };
            let Some(&(_, lead_fell)) = broken.iter().find(|&&(l, _)| l == b.lead) else {
                continue;
            };
            en.bond = None;
            if lead_fell && !b.leads() && en.alive() && en.fighting() {
                en.knock = Vec3::ZERO;
                en.state = EState::Stagger {
                    t: 0.0,
                    dur: BOUND_SNAP,
                };
                ev.push(Event::VentStagger {
                    at: en.pos + Vec3::Y * en.height * 0.5,
                });
            }
        }
    }

    /// 양끝의 걸음(0386): 엮인 채 쫓는 끝은 제 손이 닿는 거리가 아니면 가운데의 옆자리(가운데의 바라보는 쪽에 직각으로
    /// `BOUND_GAP`)로 걷는다 — 곧게 갈 수 있을 때만(아니면 길 지도의 길 그대로). 끄는 뿌리줄 위의 끝은 줄에 맡긴다.
    pub(super) fn bound_ways(&mut self, p: Vec3) {
        let Some(nav) = self.nav.as_ref() else { return };
        for i in 0..self.enemies.len() {
            let en = &self.enemies[i];
            let Some(b) = en.bond else { continue };
            if b.leads() || en.state != EState::Chase || en.hop.is_some() {
                continue;
            }
            let Some(lead) = self.enemies.get(b.lead).filter(|l| l.alive()) else {
                continue;
            };
            let reach = vec3(p.x - en.pos.x, 0.0, p.z - en.pos.z).length() <= en.def().reach;
            if reach || self.pulling_at(en.pos) {
                continue;
            }
            let f = lead.facing_dir();
            let spot = lead.pos + vec3(f.z, 0.0, -f.x) * (b.side * BOUND_GAP);
            if nav.clear(en.pos, spot, en.radius) {
                self.enemies[i].way = Some(spot);
            }
        }
    }
}
