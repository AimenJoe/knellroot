//! 적의 틱 — 상태마다의 몸(0278 R20b: `Enemy::tick`의 `match self.state` 갈래를 상태마다 이름 있는 메서드로 옮겼다, 몸은 그대로).
//! `tick`은 머리(시계 · 넉백 · 산 것 · 2·3단계 전환 · 쫓는 쪽과 빠르기)와 꼬리(사슬)만 하고, 갈래마다 한 줄로 여기를 부른다.
//! 새 상태 = `EState` 한 갈래 + `tick`의 빠짐없는 match 한 줄 + 여기 메서드 하나.
use super::*;
use crate::det::Det;

/// 틱 밖의 형편: 방랑자 자리 · 틱 길이 · 종의 표 · 방랑자까지의 거리와 쪽 · 이번 틱의 빠르기(2단계 · 사슬 · 느려짐 · 짐).
#[derive(Clone, Copy)]
pub(super) struct Ctx {
    pub player: Vec3,
    pub dt: f32,
    pub d: &'static Def,
    pub dist: f32,
    pub dir: Vec3,
    pub speed: f32,
}

/// 상태의 몸이 틱을 거기서 끝내나(옛 `return out` — 꼬리의 사슬도 건너뛴다).
pub(super) enum Flow {
    On,
    Stop,
}

/// 떼 퍼지기(0076): 가는 쪽의 옆으로만 비킨다(뒤로 물러서지 않는다), 앞이 막혔으면 조금 늦춘다.
pub(super) fn steer(go: Vec3, spread: Vec3) -> (Vec3, f32) {
    let side = spread - go * spread.dot(go);
    let slow = if spread.dot(go) < 0.0 {
        (1.0 + spread.dot(go) * 0.5).max(0.5)
    } else {
        1.0
    };
    ((go + side * SPREAD_STEER).normalize_or(go), slow)
}

impl Enemy {
    /// 엎드린 필드 보스(0270 D): 깨우면(`stir`) `FIELD_WAKE` 동안 일어서 쫓고, 아니면 엎드린 채(돌아와 눕는 중이면 마저 눕는다).
    pub(super) fn tick_dormant(&mut self, cx: &Ctx) {
        let Ctx { dt, dir, .. } = *cx;
        if self.waking {
            self.turn_toward(dir, 1.5, dt);
            self.stand = (self.stand + dt / crate::tuning::FIELD_WAKE).min(1.0);
            if self.stand >= 1.0 {
                self.waking = false;
                self.state = EState::Chase;
            }
        } else {
            self.stand = (self.stand - dt / crate::tuning::FIELD_SETTLE).max(0.0);
        }
    }

    pub(super) fn tick_idle(&mut self, cx: &Ctx) {
        let Ctx { dt, speed, .. } = *cx;
        if let Some((_, face)) = self.home {
            let (s, c) = face.sin_cos_d();
            self.turn_toward(vec3(s, 0.0, c), 2.0, dt);
        }
        // 청소자(0120): 싸움이 없으면 먹는다 — `EAT_TIME`마다 체력 한 눈금(`HP_UNIT`, lore ecology 청소자 "잔해를 먹고 회복").
        if self.docile && self.hp < self.max_hp {
            self.eat_t += dt;
            if self.eat_t >= crate::tuning::EAT_TIME {
                self.eat_t = 0.0;
                self.hp = (self.hp + crate::tuning::HP_UNIT).min(self.max_hp);
            }
        }
        // 0242(사장 설문 2-3 "너무 고정적으로 서 있다"): 청소자는 한 자리에서 먹다가(`GRAZE_STAY`) 제자리 둘레
        // `GRAZE_R` 안의 다음 자리로 느릿느릿 옮겨 간다 — 싸움 규칙(보고도 덤비지 않음)은 그대로.
        if self.docile {
            if let Some((home, _)) = self.home {
                self.forage(home, speed, dt);
            }
        }
    }

    pub(super) fn tick_return(&mut self, cx: &Ctx) -> Flow {
        let Ctx { dt, speed, .. } = *cx;
        let Some((home, face)) = self.home else {
            self.state = EState::Chase;
            return Flow::Stop;
        };
        let goal = self.way.unwrap_or(home);
        let to = vec3(goal.x - self.pos.x, 0.0, goal.z - self.pos.z);
        let l = to.length();
        if l > 0.05 {
            self.turn_toward(to / l, 6.0, dt);
            self.pos += to / l * (speed * dt).min(l);
        }
        // 돌아가는 동안 체력이 차오른다(0338 — `RETURN_MEND_S`초에 가득): 싸움 밖이라 맞지는 않는다(`retreating`).
        use crate::tuning::{RETURN_GIVE_S, RETURN_MEND_S};
        self.retreat.0 += dt;
        self.retreat.1 += self.max_hp as f32 * dt / RETURN_MEND_S;
        let whole = self.retreat.1.floor();
        self.retreat.1 -= whole;
        self.hp = (self.hp + whole as i32).min(self.max_hp);
        // 길이 막혀 끝내 못 닿으면(닫힌 문 너머) 제자리에 선다 — 맞지 않는 몸이 길에 남지 않게.
        if self.retreat.0 >= RETURN_GIVE_S {
            self.pos = home;
            self.prev = home;
        }
        if vec3(home.x - self.pos.x, 0.0, home.z - self.pos.z).length() <= 0.4 {
            // 제자리에 닿으면 가득 찬다(끌고 가서 조금씩 깎는 꼼수를 막는다 — 소울의 돌아가는 적).
            self.state = EState::Idle;
            self.facing = face;
            self.hp = self.max_hp;
            self.stance.poise = 0.0;
            // 타입 상태(0223 V2)도 걷힌다 — 가득 찬 적이 화상으로 다시 깎이지 않게.
            self.ail = Default::default();
            self.rhythm.repeated = false;
            // 필드 보스(0270 D)는 서서 기다리지 않는다 — 다시 엎드린다(처음부터: 1단계·공격 차례·드러남도 지운다).
            if self.field {
                self.state = EState::Dormant;
                self.waking = false;
                self.roused = false;
                self.atk_count = 0;
                self.linked = false;
                self.exposed = 0.0;
                self.stance = Stance::default();
                self.knock = Vec3::ZERO;
                // 씨앗 굴리기(0351): 새 공을 굴려 온다(싹은 남는다).
                self.ball = Self::ball_of(self.kind);
                // 고인 물의 뱀장어(0352): 머리를 내밀던 자리도 잊는다.
                self.rose = None;
                // 굴벌레(0386 9절 5): 문 것도 잊는다(땅속은 돌아가는 틱에 이미 걷혔다).
                self.gnawed = false;
            }
        }
        Flow::On
    }

    pub(super) fn tick_chase(&mut self, cx: &Ctx) {
        let Ctx {
            player,
            dt,
            dist,
            dir,
            speed,
            ..
        } = *cx;
        // 땅속의 굴벌레(0386 9절 5)는 굴 사이를 지나는 중 — 걷지도 고르지도 않는다(나올 굴은 월드가 고른다, `World::tick_borers`).
        if self.delved() {
            return;
        }
        // 줄을 놓은 줄을 쥔 몸(0384): 치지 않고 줄 곁으로 걸어 돌아가 다시 쥔다.
        if self.regrip {
            let to = vec3(self.anchor.x - self.pos.x, 0.0, self.anchor.z - self.pos.z);
            let l = to.length();
            if l <= crate::tuning::ROPE_LEN {
                self.regrip = false;
            } else {
                self.turn_toward(to / l, 6.0, dt);
                self.pos += to / l * (speed * dt).min(l);
                return;
            }
        }
        // 줄을 쥔 몸(0384)은 돌아가는 길(`way`)을 걷지 않는다 — 줄(`ROPE_LEN`)에 묶여 기둥을 돌아 나갈 수 없으니, 기둥이 곧은 길을
        // 막아도 그 자리에서 고르고 당긴다(10차 QA — 기둥 뒤 13 ~ 17 m에서 고리가 안 나와 원거리로 한 대도 안 맞고 이겼다).
        // 벽이 가리면(`walled` — 문 남쪽 방으로 물러났다, 12차 QA) 그 전처럼 길을 걷는다: 벽 너머로 울리지 않는다.
        let way = self
            .way
            .filter(|_| self.def().behavior != Behavior::Ropeholder || self.walled);
        if let Some(w) = way {
            let to = vec3(w.x - self.pos.x, 0.0, w.z - self.pos.z);
            let l = to.length();
            if l > 0.05 {
                let (go, slow) = steer(to / l, self.spread);
                self.turn_toward(go, 6.0, dt);
                self.pos += go * (speed * slow * dt).min(l);
            }
        } else {
            self.turn_toward(dir, 6.0, dt);
            match self.choose(dist) {
                Some(atk) => {
                    self.linked = false;
                    self.start(atk);
                    if matches!(atk, Atk::Plant | Atk::Hurl) {
                        self.plant_at = Some(vec3(player.x, self.pos.y, player.z));
                    }
                    if self.swims() && atk == Atk::Plant && !self.bites_at(dist) {
                        self.spits_once();
                    }
                }
                // 고인 물의 뱀장어(0352)는 뭍으로 쫓아 나오지 않는다 — 머리를 내밀 자리(월드가 준 `way`)에 닿았으면 잠긴 채
                // 기다린다(뿜는 거리보다 먼 방랑자).
                None if self.swims() => {}
                // 소리 삼키는 달팽이(0384)는 쫓아오지 않는다 — 제 판으로 기어 돌아가 앉는다(앉아 있으면 그대로).
                None if self.def().behavior == Behavior::Snail => {
                    if let Some((h, _)) = self.home {
                        let to = vec3(h.x - self.pos.x, 0.0, h.z - self.pos.z);
                        let l = to.length();
                        if l > crate::tuning::SNAIL_SEAT_R * 0.5 {
                            self.turn_toward(to / l, 3.0, dt);
                            self.pos += to / l * (speed * dt).min(l);
                        }
                    }
                }
                None => {
                    let (go, slow) = steer(dir, self.spread);
                    self.pos += go * speed * slow * dt;
                }
            }
        }
    }

    pub(super) fn tick_tele(&mut self, e: f32, cx: &Ctx, out: &mut Out) -> Flow {
        let Ctx {
            player, dt, d, dir, ..
        } = *cx;
        // 페인트(0128): 들어 올림의 `FEINT_AT`에서 끊고 다른 공격의 예고로(그 예고는 그 공격의 모양·소리).
        if let Some(next) = self.rhythm.feint {
            if e >= self.lift_dur() * crate::tuning::FEINT_AT {
                self.begin(next);
                return Flow::Stop;
            }
        }
        // 집 속에 숨은 시각(0349) — 밖에서 건 휘청이 끊어도 여기로 돌아온다(`Enemy::tick`의 머리).
        if self.hide.is_some() {
            self.hide = Some(e);
        }
        let dur = self.tele_dur();
        // 지연이 풀리기 직전 소리(0128 "몸 + 소리") — 맞기 `RELEASE_LEAD`초 전, 한 번.
        if matches!(self.rhythm.tempo, Tempo::Delayed(_))
            && !self.cued
            && dur - (e + dt) <= crate::tuning::RELEASE_LEAD
        {
            self.cued = true;
            out.release = true;
        }
        if e < dur - TELE_LOCK {
            let rate = match self.atk {
                // 고요한 사슴(0270 D): 긁는 동안 빨리 돈다 — 2단계에 지나친 뒤 돌아서 한 번 더 이을 만큼.
                Atk::Charge if d.behavior == Behavior::Stag => crate::tuning::STAG_CHARGE_TURN,
                Atk::Charge => 4.0,
                // 웅크린 껍질은 느리게 돈다(0185) — 옆으로 돌아 들어갈 틈.
                Atk::Shell => crate::tuning::SHELL_TURN,
                _ => 2.0,
            };
            self.turn_toward(dir, rate, dt);
            // 방향이 굳기 전까지는 닿는 때를 다시 잰다(굳은 뒤엔 그대로 — 채움이 일정한 빠르기로).
            if self.atk == Atk::Charge {
                self.charge.aim = true;
                self.charge.eta = self.eta_to(player);
            }
        }
        self.state = if e + dt < dur {
            EState::Tele { t: e + dt }
        } else {
            match self.atk {
                Atk::Smash | Atk::Slam | Atk::Plant | Atk::Shards | Atk::Hurl | Atk::Stomp => {
                    EState::Swing { t: 0.0 }
                }
                Atk::Toll | Atk::Roots | Atk::Hook => EState::Wave { t: 0.0 },
                Atk::Charge => EState::Charge {
                    t: 0.0,
                    dir: self.facing_dir(),
                },
                Atk::Wave => EState::Wave { t: 0.0 },
                // 집 진 집게(0349): 숨기를 못 깼다 — 집째 돌아 둘레를 친다(원판 예고가 뜬다). 숨기 하나에 딸린 수라 공격 차례에는
                // 세지 않는다(셋째마다 숨는 박자가 그대로 — 차례를 둘 더 넘긴다).
                Atk::Shell if d.behavior == Behavior::Hermit => {
                    self.begin(Atk::Smash);
                    self.atk_count += 2;
                    self.state
                }
                // 껍질을 푼다 — 곧장 쉰다(틈).
                Atk::Shell => EState::Recover { t: 0.0 },
            }
        };
        Flow::On
    }

    pub(super) fn tick_stomp(&mut self, cx: &Ctx, out: &mut Out) {
        let Ctx { dist, .. } = *cx;
        // 내려 딛기(0270 D): 앞발이 닿는 틱 — 몸 둘레 원판 안이면 맞는다(받지 못한다). 다음 틱부터 뿌리 줄이 솟는다.
        if dist <= STOMP_R + PLAYER_RADIUS {
            out.hit = true;
        }
        out.blow = self.blow_at(self.pos);
        self.state = EState::Wave { t: 0.0 };
    }

    pub(super) fn tick_shards(&mut self, e: f32, cx: &Ctx, out: &mut Out) {
        let Ctx { dt, .. } = *cx;
        // 종 조각(0125): 휘두르는 첫 틱에 던진다(탄은 월드가 날린다).
        if e == 0.0 {
            out.shards = self.shard_count();
            out.blow = self.blow_at(self.pos);
        }
        self.state = if e + dt >= 0.25 {
            self.after_attack()
        } else {
            EState::Swing { t: e + dt }
        };
    }

    pub(super) fn tick_hurl(&mut self, e: f32, cx: &Ctx, out: &mut Out) {
        let Ctx { player, dt, .. } = *cx;
        // 종이 떨어진다(0133): 그 순간 원판 안이면 맞고, 곧 떨어진 자리에서 고리 한 겹이 퍼진다.
        if e == 0.0 {
            if let Some(at) = self.plant_at {
                if vec2(player.x - at.x, player.z - at.z).length() <= HURL_R + PLAYER_RADIUS {
                    out.hit = true;
                }
                out.blow = self.blow_at(at);
            }
        }
        self.state = if e + dt >= 0.2 {
            EState::Wave { t: 0.0 }
        } else {
            EState::Swing { t: e + dt }
        };
    }

    pub(super) fn tick_plant(&mut self, e: f32, cx: &Ctx, out: &mut Out) {
        let Ctx { player, dt, d, .. } = *cx;
        // 심은 원판이 터진다(0120): 그 순간 플레이어 가운데가 원판 안이면 맞는다.
        if e == 0.0 {
            if let Some(at) = self.plant_at {
                if vec2(player.x - at.x, player.z - at.z).length() <= d.plant_r {
                    out.hit = true;
                }
                out.blow = self.blow_at(at);
            }
        }
        self.state = if e + dt < 0.2 {
            EState::Swing { t: e + dt }
        } else if self.spits + 1 < self.spits_in_a_row() {
            // 고인 물의 뱀장어(0352)의 물 뿜기 · 마른 우물지기(0390 7절)의 흙 붓기: 방랑자의 지금 자리에 다음 원판을 잇는다 — 한 수에 딸린 것이라 공격 차례에는
            // 세지 않는다(셋째마다 뿜는 박자가 그대로).
            let (spits, count) = (self.spits + 1, self.atk_count);
            self.begin(Atk::Plant);
            self.spits = spits;
            self.atk_count = count;
            self.plant_at = Some(vec3(player.x, self.pos.y, player.z));
            self.state
        } else {
            self.plant_at = None;
            self.poured();
            self.after_attack()
        };
    }

    /// 원판 하나에 잇달아 놓는 원판의 수(`Atk::Plant`) — 뿜는 뱀장어(0352) · 붓는 우물지기(0390 7절), 다른 종은 하나.
    fn spits_in_a_row(&self) -> u8 {
        match self.def().behavior {
            Behavior::Eel => crate::tuning::EEL_SPITS,
            Behavior::Wellkeeper => crate::tuning::WELL_POURS,
            _ => 1,
        }
    }

    pub(super) fn tick_swing(&mut self, e: f32, cx: &Ctx, out: &mut Out) {
        let Ctx {
            dt, d, dist, dir, ..
        } = *cx;
        if e == 0.0 {
            let arc = if self.atk == Atk::Slam {
                (d.arc * 0.5).to_radians().cos_d()
            } else {
                -1.0
            };
            let reach = if self.atk == Atk::Smash {
                around_r(d)
            } else {
                self.slam_reach()
            };
            if dist <= reach + PLAYER_RADIUS && dir.dot(self.facing_dir()) >= arc {
                out.hit = true;
            }
            out.blow = self.blow_at(self.pos);
        }
        self.state = if e + dt >= 0.2 {
            self.after_attack()
        } else {
            EState::Swing { t: e + dt }
        };
    }

    pub(super) fn tick_charge(&mut self, e: f32, cdir: Vec3, cx: &Ctx, out: &mut Out) {
        let Ctx { player, dt, d, .. } = *cx;
        // 벽·기둥·턱 앞(`charge_len`)에서 멈춘다. 닿았나는 움직인 뒤의 몸으로(마지막 자리도 맞는다 — 띠 끝과 같게).
        let went = (e * d.charge_speed).min(self.charge.len);
        let step = (d.charge_speed * dt).min(self.charge.len - went).max(0.0);
        let from = self.pos;
        self.pos += cdir * step;
        // 이번 틱에 몸이 쓸고 간 선분과 플레이어 사이 — 틱마다 점으로 재면 띠 가장자리에 빈틈이 생긴다.
        let to_p = vec3(player.x - from.x, 0.0, player.z - from.z);
        let k = to_p.dot(cdir).clamp(0.0, step);
        let near = (to_p - cdir * k).length();
        if !self.landed && near <= self.touch() {
            self.landed = true;
            out.hit = true;
            // 닿은 자리(몸 앞, 방랑자 쪽) — 0269.
            out.blow = self.blow_at(self.pos + cdir * self.radius);
        }
        let done = went + step >= self.charge.len - 1e-4;
        let over = e + dt >= d.charge_time || done;
        // 닿지 않고 멈췄다 — 멈춘 자리에서 쿵(0269: 빗나간 돌진도 끝이 보인다).
        if over && !self.landed {
            out.blow = self.blow_at(self.pos + cdir * self.radius);
        }
        self.state = if over {
            // 사슴벌레(0390 7절)는 길 끝이 기둥이면 턱이 박힌다.
            self.jam().unwrap_or_else(|| self.after_attack())
        } else {
            EState::Charge {
                t: e + dt,
                dir: cdir,
            }
        };
    }

    pub(super) fn tick_hook(&mut self, e: f32, cx: &Ctx, out: &mut Out) {
        let Ctx { player, dt, .. } = *cx;
        if e == 0.0 {
            out.blow = self.blow_at(self.pos);
        }
        // 갈고리(0208): 앞머리가 지나는 자리의 방랑자를 한 번 걸어(`pull` — 월드가 끌어당긴다), 끝까지 가면 거둔다.
        let f = self.facing_dir();
        let to = vec3(player.x - self.pos.x, 0.0, player.z - self.pos.z);
        let along = to.dot(f);
        let side = (to - f * along).length();
        let speed = crate::tuning::HOOK_SPEED;
        let front = (self.radius + (e + dt) * speed).min(self.charge.len);
        if self.rings_hit == 0
            && along > 0.0
            && side <= crate::tuning::HOOK_R + PLAYER_RADIUS
            && along <= front
            && along >= front - speed * 0.12 - 0.6
        {
            self.rings_hit = 1;
            out.hit = true;
            out.pull = true;
        }
        self.state = if front >= self.charge.len {
            EState::Recover { t: 0.0 }
        } else {
            EState::Wave { t: e + dt }
        };
    }

    pub(super) fn tick_roots(&mut self, e: f32, cx: &Ctx, out: &mut Out) {
        let Ctx { player, dt, .. } = *cx;
        if e == 0.0 {
            // 내려 딛기(0270 D)의 뿌리 줄: 딛는 순간(`Around`)은 이미 말했다 — 줄이 솟기 시작하는 것을 따로.
            // 우물지기(0390 7절)는 뻗을 줄이 하나도 없을 수 있다(그때는 말할 것도 없다).
            out.blow = if self.atk == Atk::Stomp && self.root_lines().is_empty() {
                None
            } else if self.atk == Atk::Stomp {
                Some((
                    self.pos,
                    Blow::Line {
                        len: self.charge.len,
                    },
                ))
            } else {
                self.blow_at(self.pos)
            };
        }
        // 뿌리 기둥 줄(0133): 앞머리가 지나는 자리의 방랑자를 한 번 친다 — 줄 위(옆 `ROOTS_R` 안). 줄이 여럿이어도
        // (0270 D 세 줄 부채꼴) 한 번만.
        let to = vec3(player.x - self.pos.x, 0.0, player.z - self.pos.z);
        let reach = self.roots_reach();
        let raw = self.radius + (e + dt) * ROOTS_SPEED;
        for (yaw, len) in self.root_lines() {
            let f = self.dir_at(yaw);
            let along = to.dot(f);
            let side = (to - f * along).length();
            let front = raw.min(len);
            if self.rings_hit == 0
                && raw <= len + ROOTS_SPEED * dt
                && along > 0.0
                && side <= ROOTS_R + PLAYER_RADIUS
                && along <= front
                && along >= front - ROOTS_SPEED * 0.12 - 0.6
            {
                self.rings_hit = 1;
                out.hit = true;
            }
        }
        self.state = if raw >= reach {
            EState::Recover { t: 0.0 }
        } else {
            EState::Wave { t: e + dt }
        };
    }

    pub(super) fn tick_wave(&mut self, e: f32, cx: &Ctx, out: &mut Out) {
        let Ctx { player, dt, .. } = *cx;
        // 땅을 친 순간(0269) — 종 내던지기의 고리는 떨어진 순간(`Spot`)이 이미 말했다.
        if e == 0.0 && self.atk != Atk::Hurl {
            out.blow = self.blow_at(self.pos);
        }
        // 고리마다 한 번(울림 고리는 여럿 — 뒤 고리는 `TOLL_GAP`만큼 늦다, 0125). 마지막 고리가 끝까지 가면 쉰다.
        let n = self.ring_count();
        let reach = self.wave_reach();
        // 종 내던지기(0133)의 고리는 종이 떨어진 자리가 가운데.
        let c = self.wave_center();
        let from_c = vec2(player.x - c.x, player.z - c.z).length();
        for k in 0..n {
            let front = self.ring_front(e + dt, k as usize);
            if front > 0.0
                && front <= reach
                && self.rings_hit & (1 << k) == 0
                && (from_c - front).abs() <= 0.7
                && !self.walled
            {
                self.rings_hit |= 1 << k;
                out.hit = true;
            }
        }
        let last = self.ring_front(e + dt, n.max(1) as usize - 1);
        self.state = if last >= reach {
            if self.atk == Atk::Hurl {
                self.plant_at = None;
            }
            EState::Recover { t: 0.0 }
        } else {
            EState::Wave { t: e + dt }
        };
    }

    pub(super) fn tick_recover(&mut self, e: f32, cx: &Ctx) {
        let Ctx { dt, .. } = *cx;
        self.state = if e + dt >= self.recover_dur() {
            EState::Chase
        } else {
            EState::Recover { t: e + dt }
        };
    }

    pub(super) fn tick_rise(&mut self, e: f32, cx: &Ctx, out: &mut Out) {
        let Ctx { dt, dir, .. } = *cx;
        // 2단계 전환(0133): 방랑자 쪽을 보며 무릎 꿇고 버틴다 — 체력은 시작한 값 아래로 깎이지 않는다. 터지는 틱에 한 번 밀쳐낸다.
        self.turn_toward(dir, 3.0, dt);
        self.hp = self.hp.max(self.rise_hp);
        // 다시 맺힌 매듭(0388 7절)의 매듭은 소리 없이 같이 무릎 꿇는다 — 터짐(밀쳐냄 · `Rouse`)은 빈 자리 하나.
        if e < RISE_BURST && e + dt >= RISE_BURST && self.strand.is_none() {
            out.burst = true;
            out.roused = true;
        }
        self.state = if e + dt >= RISE_TIME {
            EState::Chase
        } else {
            EState::Rise { t: e + dt }
        };
    }

    pub(super) fn tick_stagger(&mut self, e: f32, dur: f32, cx: &Ctx) {
        let Ctx { dt, .. } = *cx;
        self.state = if e + dt >= dur {
            EState::Chase
        } else {
            EState::Stagger { t: e + dt, dur }
        };
    }
}
