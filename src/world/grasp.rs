//! 쥔 것(0386 7절 — 뿌리의 안쪽의 문지기): 싸움터 한가운데 바닥에서 솟은 큰 뿌리 손. 손가락 다섯이 싸움터의 당기는 뿌리줄 다섯을
//! 하나씩 쥐었다(`roots::Root::finger` — 스테이지가 단다). 몸(손바닥)은 `Enemy`(`Behavior::Grasp`)이고, 손가락 · 줄의 규칙은 여기.
//!
//! - 손바닥: 어떤 타도 튕긴다(`Enemy::palm` — 피해 · 자세 · 타입 0, 손의 타 · 탄은 `Deflect`). 걷지 않는다 — 방랑자가 손바닥이
//!   닿는 거리(`reach`)에 오면 둘레 원판을 예고하고 내려친다(받아친다).
//! - 손가락: 그 줄의 마디를 칼끝 · 탄이 칠 때마다 그 타의 피해만큼 닳는다(`grasp_wear` — 맞을 때마다 `Hit`). 다 닳으면 손가락이 펴져
//!   (`FingerOpen`) 그 줄은 다시 끌지 않는다. 체력 띠 = 남은 닳음의 합. 마디는 끊기지 않는다 — 놓일 뿐이다(10.4).
//! - 당김(1단계): 손이 쥔 줄을 차례로 하나씩 당긴다(`tick_grasp` — 예고 `ROOT_TELE` → 끌림, 손바닥 쪽으로). 앞 당김이 끝나고
//!   `GRASP_PULL_GAP`초 뒤 다음 손가락. 휘청 · 전환 동안은 기다린다.
//! - 2단계(손가락 `GRASP_ROUSE_OPEN`개가 펴졌다 — `Enemy::clench`, 다른 문지기의 체력 반 전환과 같은 `Rise`): 남은 손가락이 제 줄을
//!   함께 당기고, 그때 손바닥이 바닥을 눌러 뿌리 고리를 올린다(`Enemy::press` → `Atk::Wave` — 넘는다).
//! - 다 펴지면 빈 손이 바닥에 놓인다(`Enemy::unclasp` · `Unclasp` — `EnemyDown`이 아니다). 살아 있지 않으니 스테이지는 다른 문지기를
//!   이긴 것과 같은 길로 간다(핵 · 여정 · 보상 · 기록).
//! - 손이 잠들었으면(처음 · 쓰러져 다시 선 뒤 새로 세운 손) 손가락은 다 쥔 채로, 줄은 쉰다.
use super::*;
use crate::tuning::{GRASP_FINGERS, GRASP_PULL_GAP, GRASP_PULL_GAP_ROUSED, GRASP_ROUSE_OPEN};

impl World {
    /// 쥔 것의 번호(살아 있든 놓였든).
    fn grasp_index(&self) -> Option<usize> {
        self.enemies.iter().position(|e| e.grasps())
    }

    /// 쥔 것의 한 틱(0386 7절 — 당기는 뿌리의 틱 앞): 줄을 손가락에 맞추고, 시계가 차면 다음 당김(2단계는 남은 줄 모두 + 누르기).
    pub(super) fn tick_grasp(&mut self, dt: f32, ev: &mut Vec<Event>) {
        let Some(h) = self.grasp_index() else {
            return;
        };
        if !self.enemies[h].alive() {
            return;
        }
        // 깨어 싸우는 중이 아니면(잠든 손 · 돌아가는 손) 처음으로: 손가락은 다 쥐고 줄은 쉰다.
        if !self.enemies[h].active() {
            self.enemies[h].regrip();
            for r in self.roots.iter_mut().filter(|r| r.finger.is_some()) {
                r.regrip();
            }
            return;
        }
        let hand = &self.enemies[h];
        for r in &mut self.roots {
            if let Some(i) = r.finger {
                if !r.open && !hand.holds(i as usize) {
                    r.release();
                }
            }
        }
        // 시계는 앞 당김이 끝난 뒤부터 · 손이 휘청이거나 일어서는 동안은 서 있다.
        let busy = self.roots.iter().any(|r| r.finger.is_some() && r.running());
        let held = matches!(
            self.enemies[h].state,
            EState::Rise { .. } | EState::Stagger { .. }
        );
        if busy || held {
            return;
        }
        let hand = &mut self.enemies[h];
        hand.grip -= dt;
        if hand.grip > 0.0 {
            return;
        }
        let roused = hand.roused;
        let mut grabbed: Vec<usize> = Vec::new();
        if roused {
            // 2단계: 남은 손가락이 함께.
            for (k, r) in self.roots.iter_mut().enumerate() {
                if r.grab() {
                    grabbed.push(k);
                }
            }
        } else {
            // 1단계: 다음 손가락부터 차례로 — 펴진 손가락은 건너뛴다.
            let next = self.enemies[h].grip_next as usize;
            let pick = (0..GRASP_FINGERS)
                .map(|o| (next + o) % GRASP_FINGERS)
                .find_map(|i| {
                    self.roots
                        .iter()
                        .position(|r| r.finger == Some(i as u8) && r.idle())
                        .map(|k| (i, k))
                });
            if let Some((i, k)) = pick {
                self.roots[k].grab();
                grabbed.push(k);
                self.enemies[h].grip_next = ((i + 1) % GRASP_FINGERS) as u8;
            }
        }
        let hand = &mut self.enemies[h];
        hand.grip = if roused {
            GRASP_PULL_GAP_ROUSED
        } else {
            GRASP_PULL_GAP
        };
        if grabbed.is_empty() {
            return;
        }
        if roused {
            hand.press();
        }
        for k in grabbed {
            ev.push(Event::RootTell {
                at: self.roots[k].knot,
            });
        }
    }

    /// 쥔 줄 `k`의 마디를 친 한 대(0386 7절 — 칼끝 · 탄의 피해 `dmg`): 손가락이 닳고, 다 닳으면 펴진다 — 셋이 펴지면 2단계, 다
    /// 펴지면 빈 손이 놓인다. 손이 깨어 있지 않으면 닳지 않는다(일어서는 동안은 마디가 튕긴다).
    pub(super) fn grasp_wear(&mut self, k: usize, dmg: i32, ev: &mut Vec<Event>) {
        let Some(i) = self.roots[k].finger else {
            return;
        };
        let Some(h) = self.grasp_index() else {
            return;
        };
        let knot = self.roots[k].knot;
        let at = knot + Vec3::Y * 0.5;
        let hand = &mut self.enemies[h];
        if !hand.knots_wear() {
            if hand.alive() && hand.rising() {
                ev.push(Event::Deflect { at });
            }
            return;
        }
        let opened = hand.wear_finger(i as usize, dmg);
        ev.push(Event::Hit { at });
        if !opened {
            return;
        }
        self.roots[k].release();
        ev.push(Event::FingerOpen { at: knot });
        let hand = &mut self.enemies[h];
        let open = hand.fingers_open();
        if open >= GRASP_FINGERS {
            hand.unclasp();
            let at = hand.pos;
            self.kills += 1;
            if self.lock == Some(h) {
                self.lock = None;
            }
            for r in self.roots.iter_mut().filter(|r| r.finger.is_some()) {
                r.release();
            }
            ev.push(Event::Unclasp { at });
        } else if open >= GRASP_ROUSE_OPEN {
            hand.clench();
        }
    }
}
