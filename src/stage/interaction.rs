//! 매 틱 할 수 있는 행동을 찾고, 같은 버튼의 우선순위대로 한 가지를 실행한다.
use super::{
    Phase, StageRun, CARD_TIME, CHEST_REACH, DROP_OUT, DROP_SETTLE, DROP_SIDE, FIND_REACH,
    LEVER_REACH, REST_REACH, REST_SAFE, START_SWORD, STONE_REACH,
};
use crate::det::Det;
use crate::world::{EState, World};
use macroquad::prelude::{vec2, vec3, Vec3};

impl StageRun {
    pub(super) fn scan_interactions(&mut self, w: &mut World, pp: Vec3, dt: f32) {
        self.near_rest = self
            .rests
            .iter()
            .position(|r| vec2(r.x - pp.x, r.z - pp.z).length() <= REST_REACH);
        // 쉴 수 있나: 싸우는 중인 적이 가까우면 막는다 — 제자리에서 제 일을 하는 적(0113)은 세지 않는다.
        self.rest_safe = !w.enemies.iter().any(|e| {
            (e.active() || e.submerged())
                && !matches!(e.state, EState::Idle | EState::Return)
                && vec2(e.pos.x - pp.x, e.pos.z - pp.z).length() <= REST_SAFE
        });
        // 상자(0064 M3): 곁의 닫힌 상자는 적이 가까워도 연다(쉬기와 달리 몸이 묶이지 않는다).
        self.chest.near = self.chest.at.iter().enumerate().position(|(i, c)| {
            !self.chest.open[i] && vec2(c.x - pp.x, c.z - pp.z).length() <= CHEST_REACH
        });
        self.observe_foes(w, pp);
        // 새긴 돌(0129): 곁이면 읽기(싸움 중에도 — 글 판은 멈추지 않는다).
        self.near_stone = self
            .stones
            .iter()
            .position(|s| vec2(s.x - pp.x, s.z - pp.z).length() <= STONE_REACH);
        self.scan_drops(pp, dt);
        // 숨은 물건(0105): 상자와 같은 꼴 — 곁이면 점프 버튼이 줍기.
        self.hidden.near = self
            .hidden
            .list
            .iter()
            .enumerate()
            .position(|(i, (p, _, _))| {
                !self.hidden.found[i] && vec2(p.x - pp.x, p.z - pp.z).length() <= FIND_REACH
            });
        // 문 장치(0113): 문이 닫혀 있을 때만 곁이면 당기기.
        self.near_lever = !self.gate_opened
            && self
                .lever
                .is_some_and(|l| vec2(l.x - pp.x, l.z - pp.z).length() <= LEVER_REACH);
        self.near_post = w.sluices.near(pp);
        self.update_folk(pp, dt);
        self.lamps.scan(pp, w.embers(), self.rest_safe);
        // 점프 버튼이 다음 틱부터 쉬기·열기·줍기가 되는 자리(0048): 곁이고(쉬기는 안전할 때만) — 아니면 그대로 점프.
        w.interact_here = (self.near_rest.is_some() && self.rest_safe)
            || self.near_drop.is_some()
            || self.near_item.is_some()
            || self.chest.near.is_some()
            || self.hidden.near.is_some()
            || self.near_lever
            || self.near_post.is_some()
            || self.folk.near.is_some()
            || self.near_stone.is_some()
            || self.lamps.ready;
    }

    fn observe_foes(&mut self, w: &World, pp: Vec3) {
        // 도감(0130): 깨어난 적을 가까이(적 시야만큼) 보면 그 종·역할·성질·깨어남을 한 번씩 알린다. 해 없는 생물은 상태와 상관없이
        // 보이는 동안(`Enemy::observable` — Stage 7 QA 6단계 ④: 벽 낯의 실 거미).
        for e in w.enemies.iter().filter(|e| e.observable()) {
            if vec2(e.pos.x - pp.x, e.pos.z - pp.z).length() > crate::codex::SEE {
                continue;
            }
            for k in crate::codex::seen_keys(e, self.def.deepest()) {
                if !self.codex_told.contains(&k) {
                    self.codex_told.push(k.clone());
                    self.codex_new.push(k);
                }
            }
        }
    }

    fn scan_drops(&mut self, pp: Vec3, dt: f32) {
        // 떨어진 아이템(0131): 튀어나온 뒤 잠깐(`DROP_SETTLE`)은 줍지 못한다 — 여는 누름이 곧바로 줍지 않게.
        for d in &mut self.drops {
            d.2 += dt;
        }
        let reach = |p: &Vec3, age: f32| {
            age >= DROP_SETTLE && vec2(p.x - pp.x, p.z - pp.z).length() <= FIND_REACH
        };
        for d in &mut self.item_drops {
            d.age += dt;
            // 내려놓은 것: 한 번 곁을 떠나면 여느 떨어진 것과 같다.
            if d.wait && !reach(&d.pos, d.age.max(DROP_SETTLE)) {
                d.wait = false;
            }
        }
        // 가방이 가득이면(0226) 칸이 드는 것은 줍지 못한다 — 바닥에 남는다. 잔불이 될 상자의 것은 줍는다.
        let (full, block, sword) = (self.bag_full, self.chest_block, self.start_block);
        let held = |chest: usize| {
            full && if chest == START_SWORD {
                sword
            } else {
                chest < 64 && block >> chest & 1 == 1
            }
        };
        self.near_drop = self
            .drops
            .iter()
            .position(|(p, chest, age)| reach(p, *age) && !held(*chest));
        let by_item = self
            .item_drops
            .iter()
            .position(|d| !d.wait && reach(&d.pos, d.age));
        self.near_item = by_item.filter(|_| !full);
        self.near_blocked = (full && by_item.is_some())
            || self
                .drops
                .iter()
                .any(|(p, chest, age)| reach(p, *age) && held(*chest));
    }

    fn update_folk(&mut self, pp: Vec3, dt: f32) {
        let flat = |a: Vec3| vec2(a.x - pp.x, a.z - pp.z).length();
        // 주민(0122): 보면 기록, 가까이 오면 돌아보고(무심한 경계 — 천천히), 멀어지면 제 일 쪽으로. 곁이면 말 걸기.
        self.folk.near = None;
        for (k, &(_, at)) in self.folk.list.iter().enumerate() {
            let d = flat(at);
            if d <= crate::residents::SEE_RANGE && !self.folk.seen[k] {
                self.folk.seen[k] = true;
                self.folk.seen_new.push(k);
            }
            let home = crate::residents::WORK_FACE;
            let want = if d <= crate::residents::GLANCE_RANGE {
                (pp.x - at.x).atan2_d(pp.z - at.z)
            } else {
                home
            };
            let f = &mut self.folk.face[k];
            let diff = (want - *f + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
                - std::f32::consts::PI;
            *f += diff.clamp(-1.5 * dt, 1.5 * dt);
            if d <= crate::residents::TALK_RANGE && self.folk.near.is_none() {
                self.folk.near = Some(k);
            }
        }
    }

    pub(super) fn apply_interaction(&mut self, w: &mut World, pp: Vec3) {
        if !w.interact {
            return;
        }
        // 같은 버튼: 줍기(떨어진 것 · 숨은 물건) > 열기 > 당기기 > 말하기 > 읽기 > 등불 > 쉬기(HUD 안내와 같은 차례).
        if let Some(k) = self.near_drop {
            let (_, chest, _) = self.drops.remove(k);
            self.looted = Some(chest);
            self.near_drop = None;
        } else if let Some(k) = self.near_item {
            let d = self.item_drops.remove(k);
            self.taken = Some(d.item);
            self.taken_at = Some(d.pos);
            self.near_item = None;
        } else if let Some(i) = self.hidden.near {
            self.hidden.found[i] = true;
            self.hidden.picked = Some(i);
        } else if let Some(i) = self.chest.near {
            self.chest.open[i] = true;
            self.chest.opened = Some(i);
            // 상자 앞(방랑자 쪽)으로 튀어나와 떨어진다(0131) — 기록은 주울 때.
            let c = self.chest.at[i];
            // 방랑자 쪽에서 옆으로 비껴(발밑에 떨어지면 몸에 가려 빛기둥이 안 보였다, 헤드리스).
            let to = vec3(pp.x - c.x, 0.0, pp.z - c.z).normalize_or(Vec3::Z);
            let side = crate::det::turn_y(to, DROP_SIDE.to_radians());
            self.drops.push((c + side * DROP_OUT, i, 0.0));
        } else if self.near_lever {
            self.gate_opened = true;
            self.gate_new = true;
            self.pulled = true;
            self.near_lever = false;
            self.set_gate(w, false);
            if self.phase == Phase::Entrance {
                self.phase = Phase::GateOpen;
                self.objective = Some(self.def.obj_gate);
            }
            self.card = Some((self.def.card_lever, CARD_TIME));
        } else if let Some(i) = self.near_post {
            w.pull_sluice(i);
            self.near_post = None;
            self.tug = true;
            // 이 틱의 당김을 다음 틱의 점프로 남기지 않는다(손잡이는 이제 할 일이 없다).
            w.interact_here = false;
        } else if let Some(k) = self.folk.near {
            // 말 걸기(0122): 멈추지 않는다 — 앱이 머리 위 말풍선을 띄운다(다시 누르면 다음 줄).
            self.folk.talked = Some(k);
        } else if let Some(k) = self.near_stone {
            self.read = Some(k);
        } else if let (Some(h), true) = (self.lamps.near, self.lamps.ready) {
            if w.spend(crate::tuning::LAMP_COST) {
                self.lamps.laid[h] += 1;
                self.lamps.placed = Some(h);
                self.lamps.ready = false;
                // 이 틱의 누름을 다음 틱의 점프로 남기지 않는다(다음 자리는 다른 곳이다).
                w.interact_here = false;
            }
        } else if let Some(i) = self.near_rest {
            if self.rest_safe {
                // 꺼진 화로(0171)에서 처음 쉰다: 불이 붙는다 — 지형이 다시 구워진다(빛·불꽃).
                if self
                    .level
                    .cold
                    .is_some_and(|c| c.distance(self.rests[i]) < 0.1)
                {
                    self.level.cold = None;
                    self.kindled = true;
                }
                self.rest(w, i);
                self.rested = true;
            } else {
                self.card = Some((|s| s.rest_blocked, 1.6));
            }
        }
    }
}
