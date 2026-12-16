//! 다시 맺힌 매듭(0388 7절 — 빈 자리의 문지기): 싸움터 한가운데의 빈 돌자리와 그 둘레 120°마다 솟은 큰 매듭 셋. 몸은 모두
//! `Kind::Knot`의 `Enemy`다 — 빈 자리(`Enemy::seat`, `strand` 없음)는 스테이지가 드는 문지기이고 매듭 셋(`strand` 0 ~ 2)은
//! `World::spawn`이 빈 자리 바로 뒤에 세운다. 매듭 · 줄 · 울타리의 규칙은 여기.
//!
//! - 빈 자리: 맞지 않는다(`Enemy::palm` — 튕긴다) · 락온되지 않는다 · 스스로 치지 않는다. 체력 = 남은 매듭 체력의 합(이 틱이 맞춘다 —
//!   스테이지의 체력 띠 · 전환 · 핵이 빈 자리 하나를 본다).
//! - 매듭: 락온되는 적(체력 `KNOT_HP`). 걷지 않고 밀리지 않는다(`fixed`). 곁(`KNOT_LASH_R`)에 오면 부채꼴로 휘감아 쓴다(받아친다 —
//!   받아치면 `KNOT_REEL` 휘청, `Enemy::reel`).
//! - 조이기(1단계): 매듭이 차례로 실을 당긴다 — 당기는 매듭에서 끊기지 않은 다른 매듭으로 이어진 줄마다 길 예고(`KNOT_PULL_TELE`) 뒤
//!   줄이 팽팽해지며 그 위를 친다(비킨다 · 구른다, 받아치지 못한다 · 뛰어도 맞는다). 당길 때마다 울타리(빈 자리 둘레의 둥근 실의 벽)가
//!   `KNOT_TIGHTEN` 조여 온다(`KNOT_FENCE_MIN`까지) — 울타리는 방랑자만 안쪽으로 민다. 매듭 하나가 끊길 때마다 처음 넓이로 풀린다.
//! - 2단계(첫 매듭이 끊긴 순간 — `Enemy::retie`, 다른 문지기의 체력 반 전환과 같은 `Rise`): 남은 매듭이 함께 당기고, 그 당김 끝에 빈
//!   자리에서 고리가 퍼진다(`Enemy::press` → `Atk::Wave` — 넘는다).
//! - 붙어 서기(1단계, Stage 7 QA 5단계 ⑤): 빈 자리 곁(`KNOT_HUG_R`)에 `KNOT_HUG_WAIT`초 머문 방랑자에게는 빈 자리가 같은 고리를
//!   올린다 — 줄도 휘두름도 닿지 않는 쉼터였다.
//! - 끊김: 매듭은 쓰러지지 않고 끊긴다(`KnotCut` — `EnemyDown` · 잔불 없음, 쓰러뜨린 수에도 세지 않는다). 셋이 다 끊기면 빈 자리의
//!   실이 풀린다(`Enemy::unravel` · `Unravel` — 쓰러뜨린 수 하나): 살아 있지 않으니 스테이지는 다른 문지기를 이긴 것과 같은 길로 간다.
//! - 빈 자리가 깨어 싸우는 중이 아니면(처음 · 돌아가 잠든 뒤 · 쓰러져 다시 선 뒤 새로 세운 빈 자리) 매듭은 새것으로 잠들고 줄 · 울타리는
//!   쉰다.
use super::*;
use crate::tuning::{
    KNOT_DRIFT_FAR, KNOT_FENCE_FULL, KNOT_FENCE_GIVE, KNOT_FENCE_MIN, KNOT_FENCE_SPEED,
    KNOT_FENCE_TOUCH, KNOT_FIRST_PULL, KNOT_HUG_R, KNOT_HUG_WAIT, KNOT_LINE_HALF, KNOT_PULL_GAP,
    KNOT_PULL_GAP_ROUSED, KNOT_PULL_TELE, KNOT_STRANDS, KNOT_TIGHTEN,
};

/// 틱을 더한 시계의 끝자리 어긋남(예고가 꼭 `KNOT_PULL_TELE` 초 — 한 틱 늦지 않게).
const SNAP_EPS: f32 = 1e-4;

/// 당김 하나(매듭 `from`이 실을 당기는 중 — 경과 `t`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pull {
    pub from: u8,
    pub t: f32,
}

/// 다시 맺힌 매듭의 판(월드가 든다 — 매듭이 없는 지역에서는 늘 처음 그대로).
#[derive(Clone, Debug, Default)]
pub struct Ring {
    /// 울타리의 반지름(빈 자리에서, m). 0 = 아직 서지 않았다(빈 자리가 잠들었다).
    pub fence: f32,
    /// 울타리가 가는 반지름(조이면 줄고, 매듭이 끊기면 처음 넓이).
    pub goal: f32,
    /// 지금 도는 당김.
    pub pulls: Vec<Pull>,
    /// 다음 당김까지(초). 당김이 도는 동안 · 빈 자리가 일어서는 동안은 서 있다.
    pub clock: f32,
    /// 1단계에서 다음에 당길 매듭.
    pub next: u8,
    /// 막 팽팽해진 줄(양끝 매듭)과 그 뒤 지난 초 — 그림이 잠깐 번쩍인다.
    pub snapped: Vec<(u8, u8)>,
    pub snap_t: f32,
    /// 풀린 실이 흘러가는 곳(0388 3절 — 싸움터 북동쪽의 마른 뿌리). 스테이지가 단다 — 없으면 빈 자리에서 북동쪽 `KNOT_DRIFT_FAR`.
    pub drift: Option<Vec3>,
    /// 끊긴 매듭(잔불 · 사건을 한 번만).
    pub cut: [bool; KNOT_STRANDS],
    /// 울타리가 지난 틱에 방랑자를 밀었나(닿기 시작한 틱에만 `FenceTouch`).
    pub touching: bool,
    /// 방랑자가 빈 자리 곁(`KNOT_HUG_R`)에 머문 초(1단계 — 차면 빈 자리가 고리를 올린다, 떠나면 처음으로).
    pub hug: f32,
}

impl Ring {
    /// 판을 처음으로(울타리 · 당김 · 끊김) — 흘러갈 곳은 지도의 것이라 남긴다.
    fn reset(&mut self) {
        *self = Ring {
            drift: self.drift,
            ..Ring::default()
        };
    }

    /// 풀린 실이 흘러가는 곳(빈 자리가 `seat`일 때).
    pub fn drift_to(&self, seat: Vec3) -> Vec3 {
        self.drift
            .unwrap_or_else(|| seat + vec3(1.0, 0.0, -1.0).normalize() * KNOT_DRIFT_FAR)
    }
}

impl World {
    /// 다시 맺힌 매듭의 빈 자리 번호(살아 있든 풀렸든).
    pub fn knot_seat(&self) -> Option<usize> {
        self.enemies.iter().position(|e| e.seat())
    }

    /// 다시 맺힌 매듭의 `k`째 매듭 번호.
    pub fn knot_strand(&self, k: u8) -> Option<usize> {
        self.enemies
            .iter()
            .position(|e| e.knots() && e.strand == Some(k))
    }

    /// 당기는 매듭 `from`이 팽팽하게 할 줄들(양끝 매듭 번호 — 끊기지 않은 다른 매듭으로). 그림 · 판정이 같이 쓴다.
    pub fn knot_lines(&self, from: u8) -> Vec<(u8, u8)> {
        (0..KNOT_STRANDS as u8)
            .filter(|&k| k != from && !self.knot.cut[k as usize])
            .map(|k| (from, k))
            .collect()
    }

    /// 다시 맺힌 매듭의 한 틱(0388 7절 — 몸이 부딪힌 뒤, 쓰러진 것을 거두기 앞): 끊긴 매듭을 거두고, 빈 자리의 체력을 맞추고,
    /// 울타리를 옮기고, 시계가 차면 다음 당김(2단계는 남은 매듭 모두 + 빈 자리의 고리).
    pub(super) fn tick_knot(&mut self, t: &Tuning, dt: f32, ev: &mut Vec<Event>) {
        let Some(s) = self.knot_seat() else {
            if self.knot.fence > 0.0 || !self.knot.pulls.is_empty() {
                self.knot.reset();
            }
            return;
        };
        if !self.enemies[s].alive() {
            self.knot.pulls.clear();
            return;
        }
        let seat = self.enemies[s].pos;
        // 깨어 싸우는 중이 아니면 처음으로: 매듭은 새것으로 잠들고(깨어나는 빈 자리와 같이 락온에 잡힌다) 줄 · 울타리는 쉰다.
        if !self.enemies[s].active() {
            let waking = self.enemies[s].waking;
            for k in 0..KNOT_STRANDS as u8 {
                if let Some(i) = self.knot_strand(k) {
                    let e = &self.enemies[i];
                    if e.state != EState::Dormant || e.hp < e.max_hp || e.roused {
                        self.enemies[i] = Enemy::strand_of(k, seat, true);
                    }
                    self.enemies[i].waking = waking;
                }
            }
            let b = &mut self.enemies[s];
            b.hp = b.max_hp;
            b.roused = false;
            self.knot.reset();
            return;
        }
        // 빈 자리가 깨면 매듭도 깬다.
        for k in 0..KNOT_STRANDS as u8 {
            if let Some(i) = self.knot_strand(k) {
                let e = &mut self.enemies[i];
                if e.state == EState::Dormant {
                    e.state = EState::Chase;
                }
                e.waking = false;
            }
        }
        self.knot_cuts(s, ev);
        if !self.enemies[s].alive() {
            return;
        }
        // 빈 자리의 체력 = 남은 매듭의 합.
        let sum: i32 = (0..KNOT_STRANDS as u8)
            .filter_map(|k| self.knot_strand(k))
            .map(|i| self.enemies[i].hp.max(0))
            .sum();
        self.enemies[s].hp = sum;
        self.knot_fence(seat, dt, ev);
        self.knot_hug(s, dt, ev);
        self.knot_pulls(s, t, dt, ev);
    }

    /// 빈 자리에 붙어 선 방랑자(Stage 7 QA 5단계 ⑤ — 1단계만, 2단계는 당길 때마다 고리가 온다): 곁(`KNOT_HUG_R`)에
    /// `KNOT_HUG_WAIT`초 머물면 빈 자리가 바닥을 눌러 고리를 올린다(`Enemy::press` — 2단계의 고리와 같은 수, 넘는다) + 삐걱이는
    /// 소리(`RootTell`). 누를 수 없는 때(이미 누르는 중 · 일어서는 중)는 기다린다. 곁을 떠나면 시계는 처음으로.
    fn knot_hug(&mut self, s: usize, dt: f32, ev: &mut Vec<Event>) {
        let seat = self.enemies[s].pos;
        let p = self.player.pos;
        let near = vec2(p.x - seat.x, p.z - seat.z).length() <= KNOT_HUG_R;
        if self.enemies[s].roused || !near {
            self.knot.hug = 0.0;
            return;
        }
        self.knot.hug += dt;
        if self.knot.hug >= KNOT_HUG_WAIT && self.enemies[s].press() {
            self.knot.hug = 0.0;
            ev.push(Event::RootTell { at: seat });
        }
    }

    /// 이 틱에 끊긴 매듭을 거둔다: 쓰러짐(`EnemyDown` · 잔불 · 쓰러뜨린 수)을 끊김(`KnotCut`)으로 바꾸고, 울타리를 풀고, 첫 끊김이면
    /// 2단계, 다 끊겼으면 빈 자리가 풀린다.
    fn knot_cuts(&mut self, s: usize, ev: &mut Vec<Event>) {
        let mut any = false;
        for k in 0..KNOT_STRANDS as u8 {
            let Some(i) = self.knot_strand(k) else {
                continue;
            };
            if self.enemies[i].alive() || self.knot.cut[k as usize] {
                continue;
            }
            self.knot.cut[k as usize] = true;
            any = true;
            let e = &mut self.enemies[i];
            let at = e.pos;
            // 잔불 · 떨굼은 없다(`tick_embers`가 건너뛴다) — 문지기의 몫은 풀릴 때 한 번.
            e.dropped = true;
            e.hp = 0;
            if let Some(n) = ev
                .iter()
                .position(|x| matches!(x, Event::EnemyDown { at: a } if a.distance(at) < 1e-3))
            {
                ev.remove(n);
                self.kills = self.kills.saturating_sub(1);
            }
            if self.lock == Some(i) {
                self.lock = None;
            }
            ev.push(Event::KnotCut { at });
        }
        if !any {
            return;
        }
        // 당김은 끊긴 순간 모두 멈춘다 — 울타리는 처음 넓이로.
        self.knot.pulls.clear();
        self.knot.goal = KNOT_FENCE_FULL;
        let left: Vec<usize> = (0..KNOT_STRANDS as u8)
            .filter(|k| !self.knot.cut[*k as usize])
            .filter_map(|k| self.knot_strand(k))
            .collect();
        if left.is_empty() {
            let b = &mut self.enemies[s];
            b.unravel();
            let at = b.pos;
            self.kills += 1;
            if self.lock.is_some_and(|l| self.enemies[l].knots()) {
                self.lock = None;
            }
            let to = self.knot.drift_to(at);
            self.knot.cut = [true; KNOT_STRANDS];
            ev.push(Event::Unravel { at, to });
            return;
        }
        if !self.enemies[s].roused {
            self.enemies[s].retie();
            for i in left {
                self.enemies[i].retie();
            }
            self.knot.clock = KNOT_FIRST_PULL;
        }
    }

    /// 울타리(둥근 실의 벽): 가는 반지름으로 `KNOT_FENCE_SPEED`씩 옮기고, 그 밖의 방랑자를 안쪽으로 민다 — 밀기 시작한 틱에
    /// `FenceTouch`(닿은 자리 — Stage 7 QA 7). 처음 선 틱에는 방랑자가 밖에 있어도 끌려 들지 않게 방랑자 너머에 선다.
    fn knot_fence(&mut self, seat: Vec3, dt: f32, ev: &mut Vec<Event>) {
        let flat = |p: Vec3| vec3(p.x - seat.x, 0.0, p.z - seat.z);
        let off = flat(self.player.pos);
        if self.knot.fence <= 0.0 {
            self.knot.fence = KNOT_FENCE_FULL.max(off.length() + KNOT_FENCE_GIVE);
            self.knot.goal = KNOT_FENCE_FULL;
            self.knot.clock = KNOT_FIRST_PULL;
        }
        let r = self.knot.fence;
        let g = self.knot.goal;
        self.knot.fence = if r > g {
            (r - KNOT_FENCE_SPEED * dt).max(g)
        } else {
            (r + KNOT_FENCE_SPEED * dt).min(g)
        };
        let room = self.knot.fence - PLAYER_RADIUS;
        let d = off.length();
        let pushed = d > room && d > 1e-4;
        if pushed {
            let p = seat + off / d * room;
            self.player.pos.x = p.x;
            self.player.pos.z = p.z;
            if !self.knot.touching {
                let at = seat + off / d * self.knot.fence;
                ev.push(Event::FenceTouch {
                    at: vec3(at.x, self.player.pos.y, at.z),
                });
            }
        }
        // 밀려 울타리에 붙어 선 동안은 닿아 있는 것(다음 틱에 또 밀려도 소리를 다시 내지 않는다) — 안쪽으로 비켜서면 풀린다.
        self.knot.touching = pushed || (self.knot.touching && d >= room - KNOT_FENCE_TOUCH);
    }

    /// 당김: 시계가 차면 다음 매듭(1단계) · 남은 매듭 모두 + 빈 자리의 고리(2단계), 예고가 차면 줄이 팽팽해지며 그 위를 친다.
    fn knot_pulls(&mut self, s: usize, t: &Tuning, dt: f32, ev: &mut Vec<Event>) {
        self.knot.snap_t += dt;
        // 도는 당김.
        let mut snapped: Vec<(u8, u8)> = Vec::new();
        for p in &mut self.knot.pulls {
            p.t += dt;
        }
        let done: Vec<u8> = self
            .knot
            .pulls
            .iter()
            .filter(|p| p.t >= KNOT_PULL_TELE - SNAP_EPS)
            .map(|p| p.from)
            .collect();
        self.knot.pulls.retain(|p| p.t < KNOT_PULL_TELE - SNAP_EPS);
        for from in &done {
            for (a, b) in self.knot_lines(*from) {
                let key = (a.min(b), a.max(b));
                if !snapped.contains(&key) {
                    snapped.push(key);
                }
            }
        }
        if !done.is_empty() {
            let mut hit = false;
            let blow = self.enemies[s].blow();
            for &(a, b) in &snapped {
                let (Some(ia), Some(ib)) = (self.knot_strand(a), self.knot_strand(b)) else {
                    continue;
                };
                let (pa, pb) = (self.enemies[ia].pos, self.enemies[ib].pos);
                let along = vec3(pb.x - pa.x, 0.0, pb.z - pa.z);
                ev.push(Event::EnemyStrike {
                    at: pa,
                    dir: along.normalize_or_zero(),
                    blow: crate::enemy::Blow::Line {
                        len: along.length(),
                    },
                    boss: true,
                });
                if !hit && on_line(self.player.pos, pa, pb, KNOT_LINE_HALF + PLAYER_RADIUS) {
                    hit = true;
                    self.wanderer_takes_hit(t, ev, Some(pa), blow);
                }
            }
            self.knot.goal = (self.knot.goal - KNOT_TIGHTEN).max(KNOT_FENCE_MIN);
            self.knot.snapped = snapped;
            self.knot.snap_t = 0.0;
            self.knot.clock = if self.enemies[s].roused {
                KNOT_PULL_GAP_ROUSED
            } else {
                KNOT_PULL_GAP
            };
        }
        // 시계는 앞 당김이 끝난 뒤부터 · 빈 자리가 일어서는 동안은 서 있다.
        if !self.knot.pulls.is_empty() || self.enemies[s].rising() {
            return;
        }
        self.knot.clock -= dt;
        if self.knot.clock > 0.0 {
            return;
        }
        let left: Vec<u8> = (0..KNOT_STRANDS as u8)
            .filter(|k| !self.knot.cut[*k as usize])
            .collect();
        let roused = self.enemies[s].roused;
        let pullers: Vec<u8> = if roused {
            left
        } else {
            let next = self.knot.next as usize;
            (0..KNOT_STRANDS)
                .map(|o| ((next + o) % KNOT_STRANDS) as u8)
                .find(|k| !self.knot.cut[*k as usize])
                .into_iter()
                .collect()
        };
        if let Some(&k) = pullers.first() {
            if !roused {
                self.knot.next = ((k as usize + 1) % KNOT_STRANDS) as u8;
            }
        }
        // 기다리는 동안 다시 재지 않게(당김이 없으면 다음 틱에 또 찾는다).
        self.knot.clock = KNOT_PULL_GAP;
        if pullers.is_empty() {
            return;
        }
        if roused {
            self.enemies[s].press();
        }
        for k in pullers {
            self.knot.pulls.push(Pull { from: k, t: 0.0 });
            if let Some(i) = self.knot_strand(k) {
                ev.push(Event::RootTell {
                    at: self.enemies[i].pos,
                });
            }
        }
    }
}

/// 점 `p`가 바닥의 선분 `a`–`b`에서 `half` 안인가(높이는 보지 않는다).
fn on_line(p: Vec3, a: Vec3, b: Vec3, half: f32) -> bool {
    let ab = vec3(b.x - a.x, 0.0, b.z - a.z);
    let ap = vec3(p.x - a.x, 0.0, p.z - a.z);
    let l2 = ab.length_squared();
    let s = if l2 > 1e-6 {
        (ap.dot(ab) / l2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (ap - ab * s).length() <= half
}
