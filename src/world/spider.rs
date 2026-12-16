//! 실 거미(0388 6절 — 빈 자리의 생명체, 비적대): 실벽 · 다리 위를 오가는 작은 것. 덤비지 않는다. 오가는 실이 예고를 시작하면
//! (매듭이 끊겨 벽이 쓰러지기 · 다리가 흔들리기 시작하면) 실을 타고 위로 올라가 사라지고, 그 실이 다시 길이 되면(쓰러진 벽 · 다른
//! 자리에 새로 누운 다리) 그 길의 가운데로 내려온다 — 거미가 오르는 것이 "곧 무너진다"의 첫 몸짓이다(뿌리 들쥐 0386과 같은 꼴).
//!
//! 길: 서 있는 벽은 걷는 쪽 낯(쓰러지는 쪽의 반대)을 `SPIDER_WALL_LIFT` 높이로 가로지르고, 쓰러진 벽은 그 띠를, 누운 다리는 자리의
//! 긴 쪽을 따라 오간다(두 끝에서 `SPIDER_END` 안쪽). 사건은 없다 — 몸짓만. 월드의 단계는 적의 틱 앞(들쥐의 `tick_rats` 곁).
use super::seam::{BridgeState, Seam, WallState};
use super::*;
use crate::enemy::{Perch, Strand};
use crate::tuning::{SPIDER_CLIMB, SPIDER_END, SPIDER_SPEED, SPIDER_WALL_LIFT};

impl Seam {
    /// 실 거미가 오갈 길(0388 6절): 실 `on`의 두 끝(땅 위) · 땅에서의 높이 — 그 실이 예고 중(쓰러지는 벽 · 흔들리는 다리 · 모이는
    /// 실)이거나 없으면 없음.
    pub fn strand_lane(&self, on: Strand) -> Option<(Vec3, Vec3, f32)> {
        match on {
            Strand::Wall(k) => {
                let w = self.walls.get(k)?;
                let side = vec3(w.dir.z, 0.0, -w.dir.x);
                match w.state {
                    WallState::Standing => {
                        let c = w.body.center();
                        let ext = w.body.max - w.body.min;
                        let deep = (ext.x * w.dir.x).abs() + (ext.z * w.dir.z).abs();
                        let wide = (ext.x * side.x).abs() + (ext.z * side.z).abs();
                        let face = vec3(c.x, w.from.y, c.z) - w.dir * (deep * 0.5);
                        let reach = (wide * 0.5 - SPIDER_END).max(0.0);
                        let lift = SPIDER_WALL_LIFT.min((w.body.max.y - w.from.y) * 0.5);
                        Some((face - side * reach, face + side * reach, lift))
                    }
                    WallState::Down => {
                        let inset = SPIDER_END.min(w.len * 0.5);
                        Some((
                            w.from + w.dir * inset,
                            w.from + w.dir * (w.len - inset),
                            0.0,
                        ))
                    }
                    WallState::Falling(_) => None,
                }
            }
            Strand::Bridge(k) => {
                let b = self.bridges.get(k)?;
                match b.state {
                    BridgeState::Lying => {
                        let spot = &b.spots[b.at];
                        let (axis, long) = if spot.half.y >= spot.half.x {
                            (Vec3::Z, spot.half.y)
                        } else {
                            (Vec3::X, spot.half.x)
                        };
                        let reach = (long - SPIDER_END).max(0.0);
                        Some((spot.mid - axis * reach, spot.mid + axis * reach, 0.0))
                    }
                    BridgeState::Sway(_) | BridgeState::Gather(_) => None,
                }
            }
        }
    }
}

/// 길 위에서 `p`를 내린 몫(0 → 1).
fn share_on(a: Vec3, b: Vec3, p: Vec3) -> f32 {
    let d = vec3(b.x - a.x, 0.0, b.z - a.z);
    let len2 = d.length_squared();
    if len2 < 1e-6 {
        return 0.5;
    }
    (vec3(p.x - a.x, 0.0, p.z - a.z).dot(d) / len2).clamp(0.0, 1.0)
}

impl World {
    /// 실 거미(0388 6절)를 가장 가까운 실(실벽 — 벽 상자의 가운데 · 다리 — 지금 누운 자리의 가운데)에 앉힌다: 그 실을 길로 주고 길
    /// 위로 옮긴다. 실이 지금 예고 중이면 올라가 있는 채로 둔다(다시 길이 되면 내려온다). 실이 없으면 그대로 — 앉혔으면 참.
    pub fn seat_spider(&mut self, i: usize) -> bool {
        let p = self.enemies[i].pos;
        let flat = |q: Vec3| vec2(q.x - p.x, q.z - p.z).length();
        let walls = self
            .seam
            .walls
            .iter()
            .enumerate()
            .map(|(k, w)| (flat(w.body.center()), Strand::Wall(k)));
        let bridges = self
            .seam
            .bridges
            .iter()
            .enumerate()
            .map(|(k, b)| (flat(b.spots[b.at].mid), Strand::Bridge(k)));
        let Some((_, on)) = walls.chain(bridges).min_by(|a, b| a.0.total_cmp(&b.0)) else {
            return false;
        };
        let mut perch = Perch {
            on,
            s: 0.5,
            run: 1.0,
            lift: 0.0,
            up: 1.0,
            leaving: true,
        };
        let en = &mut self.enemies[i];
        if let Some((a, b, lift)) = self.seam.strand_lane(on) {
            perch.s = share_on(a, b, p);
            perch.lift = lift;
            perch.up = 0.0;
            perch.leaving = false;
            let at = a.lerp(b, perch.s);
            en.pos = vec3(at.x, at.y, at.z);
            let d = b - a;
            en.facing = d.x.atan2_d(d.z);
        }
        en.prev = en.pos;
        en.home = Some((en.pos, en.facing));
        en.perch = Some(perch);
        true
    }

    /// 실 거미의 한 틱(0388 6절 — 적의 틱 앞): 제 실이 예고 중이면 실을 타고 올라가고(`SPIDER_CLIMB`초에 다 — 사라진다), 다 올라간 뒤
    /// 그 실이 다시 길이면 그 길의 가운데로 옮겨 같은 초에 내려온다. 길 위에 있으면 두 끝 사이를 오간다(`SPIDER_SPEED`, 느려짐은 곱한다).
    pub(super) fn tick_spiders(&mut self, dt: f32) {
        for i in 0..self.enemies.len() {
            let en = &self.enemies[i];
            let Some(mut perch) = en.perch else { continue };
            if !en.alive() {
                continue;
            }
            let slow = en.marks.slow;
            let lane = self.seam.strand_lane(perch.on);
            let step = dt / SPIDER_CLIMB.max(1e-3);
            let en = &mut self.enemies[i];
            match lane {
                // 실이 예고를 시작했다 — 올라간다(다 올라갈 때까지는 실이 돌아와도 내려오지 않는다).
                None => {
                    perch.leaving = true;
                    perch.up = (perch.up + step).min(1.0);
                }
                Some(_) if perch.leaving && perch.up < 1.0 => {
                    perch.up = (perch.up + step).min(1.0);
                }
                Some((a, b, lift)) => {
                    if perch.leaving {
                        // 다시 길이 된 실의 가운데 위로 옮긴다(아직 머리 위 — 그리지 않는 높이에서).
                        perch.leaving = false;
                        perch.s = 0.5;
                        let at = a.lerp(b, 0.5);
                        en.pos = at;
                        en.prev = at;
                    }
                    perch.lift = lift;
                    if perch.up > 0.0 {
                        perch.up = (perch.up - step).max(0.0);
                    } else {
                        let len = vec2(b.x - a.x, b.z - a.z).length().max(1e-3);
                        if (perch.s >= 1.0 && perch.run > 0.0)
                            || (perch.s <= 0.0 && perch.run < 0.0)
                        {
                            perch.run = -perch.run;
                        }
                        perch.s =
                            (perch.s + perch.run * SPIDER_SPEED * slow * dt / len).clamp(0.0, 1.0);
                    }
                    en.pos = a.lerp(b, perch.s);
                    let d = (b - a) * perch.run;
                    if d.length_squared() > 1e-6 {
                        en.facing = d.x.atan2_d(d.z);
                    }
                }
            }
            en.perch = Some(perch);
        }
    }
}
