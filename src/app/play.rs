//! 싸움 한 틱과 그 둘레(0019): 월드·스테이지·카메라·조준·랩, 길 안내 화살, 개발 줄, 월드 소리(0066 R3에서 옮김).
use super::centre::Line;
use super::*;

/// 새긴 돌 글 판이 떠 있는 초(0129).
const STONE_TIME: f32 = 6.0;
/// 안개가 락온을 가렸다는 글(0371)이 떠 있는 시간(초) — 버튼을 거듭 눌러도 짧게, 가게의 "잔불이 모자라다"(1.6초)와 같이.
const LOCK_FOG_TOAST: f32 = 1.6;

impl App {
    /// 싸움 한 틱(0251 R5에서 단계로): 연출 → 멈춤·장비 창 → 월드 → 쓰러짐 문 → 스테이지 → 말풍선·새긴 돌 → 스테이지가 낸 것.
    pub(super) fn tick_play(&mut self, a: Actions) {
        // 연출(0251 R5 — 굴·핵의 반응·쓰러짐·깨어남·불 붙음): 그동안 조작이 없다. 깨어나는 장면만 세로 폰이면 멈춤이 먼저(0082).
        if self.tick_interlude(&a) {
            return;
        }
        // 세로로 든 폰(0082): 회전 안내가 덮인 동안 싸움이 흐르지 않게 멈춤으로(nail 0269 꼴).
        // 앱이 내려갔다 오면(0257, nail 0298) 멈춤 창이 열려 있다 — 소리 없이(돌아온 순간 확인음이 나지 않게).
        // 엔딩 뒤의 숲(0392 3절 6): 멈춤 버튼 · 건너뛰기 안내를 짚음 = 결과 화면으로(멈춤 창은 열지 않는다 — 끝난 판이다).
        if self.run.epilogue
            && (a.pause || a.tap.is_some_and(|p| self.hit_at(p) == Some(Hit::Close)))
        {
            self.leave_epilogue();
            return;
        }
        if a.pause || crate::screen::portrait_blocked() || std::mem::take(&mut self.went_away) {
            self.show(flow::pause(self.scene(), self.this_run.pause_tab));
            return;
        }
        // Select(Tab) = 큰 창의 장비 탭 바로(0070 6 A → 0164, 닫으면 싸움으로).
        if a.equip {
            self.show(Go::Open(flow::SELECT_OPENS));
            return;
        }
        self.play_world(a);
        if self.play_fell() {
            return;
        }
        self.tell_bag();
        let out = self.run.tick(&mut self.world, TICK_DT);
        self.play_talk();
        self.play_lamp();
        self.play_stage_out(out);
    }

    /// 월드의 수평 방향 → 지금 입력 기준의 스틱(쿼터뷰 위 = `quarter_forward`, 오른쪽 = 앞 × 위 — `world::move_to_world`의 거꾸로).
    fn stick_toward(&self, want: Vec3) -> Vec2 {
        let fwd = crate::camera::quarter_forward(self.cam.basis_yaw_deg(&self.t));
        let right = fwd.cross(Vec3::Y);
        let want = vec3(want.x, 0.0, want.z).normalize_or_zero();
        vec2(want.dot(right), want.dot(fwd))
    }

    /// 헤드리스 시험의 도움(0262 — 개발판, 시험 깃발 4): 서막 숲에서 방랑자가 숲 끝까지 저절로 걷는다 — 적의 길찾기 거리 지도를
    /// 따라가고 턱 앞에서는 뛴다. 키보드로 숲길(쿼터뷰가 35° 돌아 있다)을 시간으로 걷게 하면 느린 러너에서 어긋난다.
    #[cfg(feature = "dev")]
    fn prologue_autopilot(&self, a: &mut Actions) {
        if crate::screen::test_flags() & 4 == 0 || !self.run.def.prologue {
            return;
        }
        let Some(exit) = self.run.exit_at else { return };
        let nav = crate::nav::Nav::build(
            self.world.ground.as_ref(),
            &self.world.obstacles,
            self.run.level.half_extent(),
        );
        let dist = nav.flow(exit);
        let p = self.world.player.pos;
        let r = crate::tuning::PLAYER_RADIUS;
        let to = match nav.hop(&dist, p, r) {
            Some((land, _)) => {
                a.jump = self.world.player.air <= 0.0;
                land
            }
            None => nav.waypoint(&dist, p, r).unwrap_or(exit),
        };
        a.move_dir = self.stick_toward(to - p);
    }

    /// 월드 한 틱 + 줍기 몸짓 + 플레이 시간.
    fn play_world(&mut self, a: Actions) {
        #[cfg(feature = "dev")]
        let a = {
            let mut a = a;
            self.prologue_autopilot(&mut a);
            a
        };
        let a = self.camera_input(a);
        let a = self.cursor_aim(a);
        self.step_world(&a, true);
        // 줍기 몸짓(0196): 서서 가만히 있는 동안만 흐르고, 다 돌았거나 움직이면 그친다.
        let pl = &self.world.player;
        let still =
            matches!(pl.state, crate::world::PState::Idle) && pl.pos.distance(pl.prev) < 1e-4;
        self.gesture = gesture_step(self.gesture, still);
        self.watch = crate::gaze::step(self.watch, still, TICK_DT);
        self.hand = crate::gaze::step_hand(self.hand, still, TICK_DT);
        // 플레이 시간(0081): 싸움 화면의 로직 틱만 센다(멈춤·메뉴·타이틀·개발 판은 빼고). 기록에는 다음 저장 때 같이 들어간다.
        if !self.dev_run_now() {
            self.book.play_acc += TICK_DT;
            if self.book.play_acc >= 1.0 {
                self.book.play_acc -= 1.0;
                self.progress.play = self.progress.play.saturating_add(1);
            }
        }
    }

    /// 체력이 다했으면 쓰러짐을 연다 — 그 틱의 스테이지는 흐르지 않는다.
    fn play_fell(&mut self) -> bool {
        // 체력이 다했다(0175): 쓰러짐을 연다 — 쉼터로 옮기는 것(스테이지가 하던 것)은 그 장면의 어둠 속에서(`rise_after_fall`).
        if self.world.player.hp <= 0 {
            self.interlude = Some(interlude::Interlude::Fall(crate::fall::Fall::default()));
            // 쓰러짐의 짧은 곡(0296 — 싸움 곡은 내려간다, `music::choose`).
            self.moment(crate::music::Moment::Fall);
            return true;
        }
        false
    }

    /// 주민 말풍선·새긴 돌 글 판(스테이지가 이 틱에 알린 것).
    /// 화로 곁에 등불을 놓았다(0402): 값은 판이 냈다 — 여기서는 기록하고, 붙는 소리와 불티를 낸다. 그 화로가 다 찬 순간만 한 줄 알린다.
    fn play_lamp(&mut self) {
        let Some(h) = self.run.take_lamp() else {
            return;
        };
        self.progress
            .lay_lamp(crate::save::lamp_id(self.run.def.find_prefix, h));
        self.progress.embers = self.world.embers();
        self.snd(crate::sfx::Id::Ignite);
        let (n, spots) = (self.run.lamps.laid[h] as usize, &self.run.lamps.spots[h]);
        if let Some(at) = spots.get((n - 1) % spots.len().max(1)) {
            self.fx.lamp(*at);
        }
        if n == spots.len() {
            self.say(s().toast_lamps_full, TOAST_TIME);
        }
        self.persist();
    }

    fn play_talk(&mut self) {
        // 주민 말풍선(0122): 같은 주민에게 말풍선이 떠 있는 동안 다시 누르면 다음 말, 아니면 처음 말.
        if let Some(k) = self.run.take_talked() {
            let n = match self.bubble {
                Some((b, n, _)) if b == k => n + 1,
                _ => 0,
            };
            self.bubble = Some((k, n, crate::residents::BUBBLE_TIME));
            // 상인(0291): 한마디를 하고 사는 창을 연다(창을 닫으면 말풍선이 남은 시간만큼 떠 있다).
            let trades = self
                .run
                .folk
                .list
                .get(k)
                .is_some_and(|&(i, _)| crate::residents::RESIDENTS[i].trades());
            if trades {
                self.open_merchant();
            }
        }
        // 새긴 돌(0129): 읽으면 글 판, 떠 있는 동안 같은 돌을 다시 누르면 닫힌다.
        if let Some(k) = self.run.take_read() {
            // 여정(0183): 읽은 새긴 돌을 기록에(판을 넘어 남는다).
            let id = crate::journey::read_id(self.run.def.find_prefix, k);
            if !self.progress.read.contains(&id) {
                self.progress.read.push(id);
                self.progress.read.sort();
            }
            self.stone_card = match self.stone_card {
                Some((b, _)) if b == k => None,
                _ => Some((k, STONE_TIME)),
            };
        }
        // 보스가 일어나는 줄이 끼어든 동안은 기다린다(0397).
        if let Some((_, t)) = self.stone_card.as_mut() {
            if !self.centre.holds(Line::Stone) {
                *t -= TICK_DT;
            }
        }
        self.stone_card = self.stone_card.filter(|c| c.1 > 0.0);
        if let Some((_, _, t)) = self.bubble.as_mut() {
            *t -= TICK_DT;
        }
        self.bubble = self.bubble.filter(|b| b.2 > 0.0);
    }

    /// 지역 사이의 뿌리 굴 전환(0174)을 연다: 지금 지역의 깊이에서 `to`의 깊이로. 지역 밖의 번호면 아무 일도 없다.
    pub(super) fn start_passage(&mut self, to: usize, up: bool) {
        if to >= crate::stage::REGIONS {
            return;
        }
        self.snd(crate::sfx::Id::Wake);
        self.interlude = Some(interlude::Interlude::Passage(crate::descent::Passage::new(
            to,
            up,
            self.run.def.depth_m,
            crate::stage::STAGES[to].depth_m,
        )));
    }

    /// 스테이지가 낸 것: 다른 지역에서 다시 서기 · 기록 · 뿌리 굴 · 화로 · 문지기 깸 · 끝.
    fn play_stage_out(&mut self, mut out: crate::stage::StageOut) {
        // 이 지역에서 쉰 적이 없어도 이 판에 다른 지역에서 쉬었으면 거기서 다시 선다(0118).
        if out == crate::stage::StageOut::Defeated && self.respawn_elsewhere() {
            out = crate::stage::StageOut::Respawned;
        }
        // 길을 밟았다: 끌려오던 잔불은 건너기 전에 손에 들어온다(기록에 적히게 `sync_progress` 앞에서).
        if matches!(
            out,
            crate::stage::StageOut::Descend | crate::stage::StageOut::Ascend
        ) {
            self.world.gather_embers();
        }
        self.sync_progress(out);
        // 내려가는 길·오르는 길(0118 → 0174): 뿌리 굴 전환을 연다. 닿을 곳은 `ways`가 정한다(0342 — 이긴 적 있는 더 깊은
        // 지역이 있으면 내려가기 전에 묻고, 이 판에 건너뛴 지역은 오르내릴 때 비켜 간다).
        let cross = match out {
            crate::stage::StageOut::Descend => self.way_down().map(|s| (s, false)),
            crate::stage::StageOut::Ascend => self.way_up().map(|s| (s, true)),
            _ => None,
        };
        if let Some((to, up)) = cross {
            self.start_passage(to, up);
        }
        // 서막 숲 끝(0262): "성소에 들다" — 다 어두울 때 지역을 성소로(`arrive_sanctuary`).
        if out == crate::stage::StageOut::Onward && self.interlude.is_none() && !self.run.epilogue {
            self.interlude = Some(interlude::Interlude::Arrive(Default::default()));
        }
        // 쉼터 화로(0064 M4 → 0104): 쉬면 화로(레벨 · 기술)가 열린다. 올릴 단 · 살 점수가 있으면 쉼터가 빛난다
        // (0291: 사는 것은 상인에게로 옮겼다 · 0308: 벼리기는 걷었다 — 화로의 빛에 들지 않는다).
        self.run.shop_ready = self.progress.level.can_raise(self.world.embers())
            || crate::plates::can_buy(&self.progress.board, self.progress.skill_points());
        if self.run.take_rested() {
            self.snd(crate::sfx::Id::Rest);
            // 상인의 짐(0291): 쉬면 새로 푼다.
            self.restock();
            // 등불(0402): 놓을 수 있게 된 뒤 하나도 놓지 않은 동안만, 놓을 잔불이 있을 때 한 줄로 알린다.
            let can = self.world.embers() >= crate::tuning::LAMP_COST;
            if self.run.lamps.open && can && self.progress.lamps.is_empty() {
                self.say(s().toast_lamps_open, TOAST_TIME);
            }
            if self.run.take_kindled() {
                // 꺼진 화로에서 처음 쉰다(0171): 불이 붙는다 — 기록에 적고, 그 순간을 본 뒤에 창을 연다.
                self.progress.lit = true;
                self.persist();
                if let Some((i, _)) = self.run.rest_at {
                    self.fx.kindle(self.run.rests[i]);
                }
                self.interlude = Some(interlude::Interlude::Kindle(interlude::KINDLE_TIME));
            } else {
                self.open_hearth();
            }
        }
        // 문지기가 깨어나는 순간(0064 M5): 낮은 땅울림 + 포효(0319 — 필드 보스 사슴은 땅울림만).
        let waking = matches!(self.run.phase, crate::stage::Phase::Waking(_));
        if waking && !self.heard.was_waking {
            self.snd(crate::sfx::Id::Wake);
            self.snd(crate::sfx::Id::Roar);
        }
        self.heard.was_waking = waking;
        // 문지기가 쓰러진 순간(0296): 싸움 곡이 내려가고 낮은 울림 하나 — 싸움 → 핵의 단계가 넘어간 틱에만.
        let duel = self.run.phase == crate::stage::Phase::Duel;
        if self.heard.was_duel && self.run.phase == crate::stage::Phase::Core {
            self.moment(crate::music::Moment::GateDown);
        }
        self.heard.was_duel = duel;
        // 핵을 쥐어 아래 길이 열렸다(0303): 이김의 짧은 곡(마지막 핵은 끝 장면이 따로 — `Cleared`).
        if out == crate::stage::StageOut::CoreTaken {
            self.moment(crate::music::Moment::Won);
            // 마른 우물 곁의 핵(0392 4절): 내려가기 전에 우물 안을 들여다본다 — 엔딩이던 그림이 길목의 그림으로 남았다.
            if self.world.well.is_some() {
                self.interlude = Some(interlude::Interlude::Gaze(0.0));
            }
        }
        // 필드 보스가 일어난다(0270 D): 같은 낮은 땅울림 — 목의 종은 울리지 않는다(종소리를 내지 않는다, lore ECO-08).
        if self.run.take_field_woke() {
            self.snd(crate::sfx::Id::Wake);
        }
        // 기억의 자리(0392 9절 8)의 기억이 일어난다: 같은 낮은 땅울림.
        if self.run.take_memory_woke() {
            self.snd(crate::sfx::Id::Wake);
        }
        if out == crate::stage::StageOut::Respawned {
            // 쉼터에서 다시 일어섰다(0032): 카메라를 그 자리로 바로(멀리서 날아오지 않게).
            self.cam = self.cam.renew(self.world.player.pos, &self.t);
        }
        // 놓지 못한 실이 놓였다(0392 3절): 엔딩 장면 — 글 세 줄과 종 두 번, 그 끝에서 크레딧. 쌓여 있던 알림은 걷는다(끝
        // 장면 위에도, 그 뒤의 숲에도 얹히지 않게).
        if out == crate::stage::StageOut::LetGo {
            self.this_run.ended = Some(hud::clear_line(&self.run, &self.world));
            self.notice.clear();
            self.interlude = Some(interlude::Interlude::LetGo(0.0));
            return;
        }
        // 엔딩 뒤의 숲(0392 3절 6) 끝에 닿았다: 결과 화면으로.
        if out == crate::stage::StageOut::Onward && self.run.epilogue {
            self.leave_epilogue();
            return;
        }
        // 마지막 핵을 쥐었다(0216 W3): 끝 장면 전에 핵의 반응 — 세계가 멈추고 잔상·먼 종소리.
        if out == crate::stage::StageOut::Cleared {
            self.interlude = Some(interlude::Interlude::Echo {
                t: 0.0,
                well: self.world.well.is_some(),
            });
            return;
        }
        if let Some(next) = flow::after_stage(out) {
            self.ending = 0.0;
            self.go(Go::Root(next));
        }
    }

    /// 연출 칸 한 틱(0251 R5): 무엇을 할지는 순수한 `Interlude::step`이 정하고, 여기서는 그 차례대로 한다.
    /// 연출이 이 틱을 가졌으면 참(싸움은 흐르지 않는다). 깨어나는 장면은 세로 폰이면 쉬고(멈춤 창이 먼저 — 예전 차례 그대로).
    fn tick_interlude(&mut self, a: &Actions) -> bool {
        let Some(now) = self.interlude else {
            return false;
        };
        if now.waits_for_landscape() && crate::screen::portrait_blocked() {
            return false;
        }
        let touch = crate::input::device() == crate::input::Device::Touch;
        // 엔딩 장면의 건너뛰기 안내를 짚었나(크레딧과 같은 손 — 그린 자리는 `draw_letgo`가 남긴다).
        let skip = matches!(now, interlude::Interlude::LetGo(_))
            && a.tap.is_some_and(|p| self.hit_at(p) == Some(Hit::Close));
        let input = interlude::Input {
            actions: *a,
            touch,
            skip,
        };
        let (next, beat) = now.step(input, TICK_DT);
        // 다음 칸을 세계를 움직이기 전에 둔다(깨어나는 동안의 튜토리얼·종소리 길 안내가 "깨어나는 중"을 읽는다 — 예전 차례).
        self.interlude = next;
        if let Some((to, up)) = beat.cross {
            self.cross_to(to, up);
        }
        if beat.arrive {
            self.arrive_sanctuary();
        }
        // "성소에 들다"(0262)의 카메라 자리 — 그 장면이 아니면 없다.
        self.cam.shot = match self.interlude {
            Some(interlude::Interlude::Arrive(ar)) if !ar.arrived() => {
                // 아치 앞(0265): 표지 뒤 낮은 자리에서 아치를 올려다본다.
                let at = self.run.exit_at.unwrap_or(self.world.player.pos);
                let gate = self.run.level.arch().unwrap_or(at + Vec3::NEG_Z * 4.0);
                let (eye, look) = ar.gate_eye(at, gate);
                Some((eye, look, ar.gate_weight()))
            }
            Some(interlude::Interlude::Arrive(ar)) if ar.arrived() => {
                let at = self
                    .run
                    .level
                    .marks_of(crate::stage::ARRIVE_GLYPH)
                    .next()
                    .unwrap_or(self.run.level.player_start);
                let far = self.run.level.gate.map_or(at + Vec3::NEG_Z * 60.0, |g| g.1);
                let (eye, look) = ar.eye(at, far);
                Some((eye, look, ar.weight()))
            }
            // 마른 우물(0390 7절 끝): 핵을 거둔 사람과 함께 우물 안을 들여다본다.
            Some(interlude::Interlude::Echo { t, .. }) => self
                .world
                .well
                .map(|at| crate::core_echo::lean(at, self.world.player.pos, t)),
            // 길목의 그림(0392 4절): 같은 자리에서 들여다보고, 끝나기 전에 제자리로 돌아온다(끝 장면이 덮지 않는다).
            Some(interlude::Interlude::Gaze(t)) => self.world.well.map(|at| {
                let (eye, look, k) = crate::core_echo::lean(at, self.world.player.pos, t);
                (eye, look, k * crate::core_echo::lean_back(t))
            }),
            // 그대로 끝 장면이 덮는다 — 제자리로 튀지 않게 둔다(다음 판은 새 카메라로 시작한다).
            None if beat.then == interlude::Then::Ending => self.cam.shot,
            _ => None,
        };
        if let Some(id) = beat.sound {
            self.snd(id);
        }
        if beat.rootlets {
            self.fx.rootlets(self.world.player.pos);
        }
        // 엔딩의 빛(0392 3절 4 — 그림만: 기록의 핵 · 성장 · 잔불은 그대로다).
        if let Some(root) = self.world.hold_view(1.0).map(|v| v.root) {
            if beat.mote {
                self.fx
                    .letgo_mote(self.world.player.pos + Vec3::Y * 1.1, root);
            }
            if beat.climb {
                self.fx.letgo_climb(root);
            }
        }
        if let Some(c) = beat.close {
            self.cam.close = c;
        }
        if beat.hold_intro {
            self.run.intro = crate::stage::INTRO_TIME;
        }
        match beat.hold {
            interlude::Hold::Untouched => {}
            interlude::Hold::Freeze => {
                // 세계가 멈춘 동안: 보간이 지난 틱과 이번 틱 사이를 오가지 않게 서 있는 자리로(KB 고정 타임스텝 — 히트스톱과 같다).
                self.world.player.prev = self.world.player.pos;
                for e in &mut self.world.enemies {
                    e.prev = e.pos;
                }
                self.follow_camera();
            }
            interlude::Hold::Idle => self.step_world(&Actions::default(), false),
            interlude::Hold::Walk(k) => {
                // 성소 쪽(북, 월드 −z)으로 걷는다 — 아치가 있으면 그 가운데로 향해(아치 앞 마당 옆에서 트리거됐어도 설주에 걸리지 않게,
                // 2026-11-23), 아치를 지나면 곧장 북쪽.
                let p = self.world.player.pos;
                let want = match self.run.level.arch() {
                    Some(a) if p.z > a.z + 0.5 => vec3(a.x - p.x, 0.0, (a.z - 1.0) - p.z),
                    _ => Vec3::NEG_Z,
                };
                let a = Actions {
                    move_dir: self.stick_toward(want) * k,
                    ..Actions::default()
                };
                self.step_world(&a, false);
            }
            interlude::Hold::IdleStage => {
                self.step_world(&Actions::default(), false);
                let _ = self.run.tick(&mut self.world, TICK_DT);
            }
        }
        match beat.then {
            interlude::Then::Nothing => {}
            interlude::Then::Rise => {
                // 쓰러짐의 어둠 속: 쉼터 곁으로. 쉰 적이 없으면 끝 장면으로 갔다 — 연출은 거기서 끝.
                self.rise_after_fall();
                if self.scene() != Scene::Play {
                    self.interlude = None;
                }
                return true;
            }
            interlude::Then::Hearth => self.open_hearth(),
            interlude::Then::Ending => {
                self.ending = 0.0;
                self.go(Go::Root(Scene::Ending { won: true }));
            }
            interlude::Then::Woke => {
                self.progress.woke = true;
                self.persist();
            }
            // 엔딩 장면 끝(0392 3절 6): 크레딧 — 그 뒤는 `flow::after_credits`.
            interlude::Then::Credits => self.go(Go::Open(Scene::Credits {
                then: flow::AfterCredits::Ending,
            })),
        }
        if beat.release_close {
            self.cam.close = 0.0;
        }
        true
    }

    /// 쓰러짐의 어둠 속(0175): 스테이지가 쉼터 곁으로 옮긴다(쉰 적이 없으면 다른 지역의 쉼터 · 거기도 없으면 끝 장면).
    /// 그전에는 쓰러진 그 틱에 이 일을 했다 — 이제 쓰러짐 장면이 다 어두워진 순간에.
    fn rise_after_fall(&mut self) {
        let mut out = self.run.tick(&mut self.world, TICK_DT);
        if out == crate::stage::StageOut::Defeated && self.respawn_elsewhere() {
            out = crate::stage::StageOut::Respawned;
        }
        self.sync_progress(out);
        if out == crate::stage::StageOut::Respawned {
            let close = self.cam.close;
            self.cam = self.cam.renew(self.world.player.pos, &self.t);
            self.cam.close = close;
        }
        if let Some(next) = flow::after_stage(out) {
            self.ending = 0.0;
            self.go(Go::Root(next));
        }
    }

    /// 쉬었다: 큰 창이 화로로 열린다(0164 — 아는 스킬이 없고 배울 점수가 있으면 기술 탭에서, 0166).
    fn open_hearth(&mut self) {
        let (board, total) = (self.board(), self.progress.skill_points());
        self.show(Go::Open(flow::hearth_opens(
            board.knows_a_skill(),
            crate::plates::can_buy(&board, total),
        )));
    }

    /// 놀이터의 무기(개발 창이 정한 것 — 든 무기 0223 V3 · 보조무기 0272 1b): 든 무기와 같은 보조무기도 멘다(0290 — 같은 무기 둘).
    /// 기록은 그대로.
    #[cfg(feature = "dev")]
    pub(super) fn arm_sandbox(&mut self) {
        self.arm_world();
        if let Some(sub) = self.dev.sub {
            // 보조무기 슬롯에는 하나만(0224): 무기를 메면 방패는 내린다.
            self.world.set_shield(None);
            self.renderer.shield = None;
            self.world.set_sub(Some(sub));
            self.sandbox_stats();
        }
        // 놀이터의 보조무기 슬롯(0276): 개발 창이 멘 것 · 든 방패가 없으면 빈 손 — "보조무기 비우기"를 켜면 둘 다 내린다.
        if self.dev.bare {
            self.world.set_sub(None);
            self.world.set_shield(None);
            self.renderer.shield = None;
            self.sandbox_stats();
        }
        let pl = &self.world.player;
        let open = pl.sub.is_none() && pl.shield.is_none();
        self.world.set_open_hand(open);
    }

    /// 놀이터의 능력치: 기록의 것에 놀이터의 보조무기 슬롯만 얹는다(보조특성 — 바꿔 들면 맞바뀐다).
    #[cfg(feature = "dev")]
    fn sandbox_stats(&mut self) {
        let mut p = self.progress.clone();
        p.sub = self.world.player.sub;
        if p.sub.is_some() {
            p.shield = None;
        }
        let held = self.world.player.weapon;
        self.world.restat_after_swap(p.stats(), held);
    }

    /// 개발 아레나(PoC) 한 틱: 숫자 키로 시나리오, 멈춤 = 개발 메뉴로.
    #[cfg(feature = "dev")]
    pub(super) fn tick_sandbox(&mut self, a: Actions) {
        if a.pause {
            self.go(Go::Root(Scene::Title));
            self.go(Go::Open(Scene::Dev { tab: 0 }));
            return;
        }
        if let Some(n) = a.scenario {
            self.dev.sc = if n == 0 {
                scenario::next(self.dev.sc)
            } else {
                scenario::by_number(n).unwrap_or(self.dev.sc)
            };
            self.world = scenario::build(self.dev.sc);
            self.fx.clear();
            self.arm_sandbox();
            self.apply_board();
            self.cam = self.cam.renew(self.world.player.pos, &self.t);
        }
        let a = self.camera_input(a);
        let a = self.cursor_aim(a);
        self.step_world(&a, true);
    }

    /// 시점 입력(0181): 거리 단계(십자 ↑·↓ · 키보드 ↑·↓ · 휠 · 꼬집기)를 카메라에, 자유 숄더뷰면 오른쪽 스틱·키보드 ←·→·잡힌 마우스·
    /// 화면 끌기를 시점 돌리기로 — 그때 오른쪽 스틱은 조준이 아니다(월드에 넘기지 않는다). 입력에 지금이 자유 숄더뷰인지 알린다(커서 잡기).
    pub(super) fn camera_input(&mut self, mut a: Actions) -> Actions {
        use crate::tuning::{
            FREE_MOUSE_DEG_PER_PX, FREE_STICK_PITCH_DEG, FREE_STICK_YAW_DEG, FREE_TOUCH_DEG_PER_PX,
        };
        let player = self.world.player.pos;
        let was = self.cam.mode;
        for _ in 0..a.zoom.unsigned_abs().min(3) {
            self.cam.step_zoom(a.zoom.signum(), player);
        }
        if a.view {
            self.cam.toggle_view(player);
        }
        // 시점 안내(0398)가 세는 것: 손으로 쿼터뷰에서 숄더뷰로 옮겼다.
        if was == Mode::Quarter && self.cam.mode == Mode::Free {
            self.this_run.tutor.seen.views += 1;
        }
        // 락온 넘겨다보기(0338): 돌리기 버튼을 쥔 쪽 — 락온이 아니면 0(카메라가 스스로도 걷는다).
        self.cam.peek_dir = if self.cam.mode == Mode::Lock {
            a.peek
        } else {
            0
        };
        if self.cam.mode == Mode::Free {
            let px = if crate::input::device() == crate::input::Device::Touch {
                FREE_TOUCH_DEG_PER_PX
            } else {
                FREE_MOUSE_DEG_PER_PX
            }
            .to_radians();
            // 설정의 민감도(0191 — 스틱·마우스·끌기 모두에 같은 배율).
            let sens = |i: u8| crate::prefs::LOOK_SENS[i as usize] as f32 / 100.0;
            let (ky, kp) = (sens(self.opts.look_sens.0), sens(self.opts.look_sens.1));
            // 터치로 끌어 겨누는 손가락(0217)은 시점이 아니라 조준이다 — 숄더뷰에서도 그대로 넘긴다.
            let stick = if a.aim_drag { Vec2::ZERO } else { a.aim };
            let dyaw = (stick.x * FREE_STICK_YAW_DEG.to_radians() * TICK_DT + a.look.x * px) * ky;
            let dpitch =
                (-stick.y * FREE_STICK_PITCH_DEG.to_radians() * TICK_DT + a.look.y * px) * kp;
            self.cam.look(dyaw, dpitch);
            if !a.aim_drag {
                a.aim = Vec2::ZERO;
            }
            a.cursor = None;
            // 숄더뷰의 원거리는 카메라가 보는 쪽으로(0219 — 사장 "지금은 캐릭터가 움직이는 방향으로 쏘니까 이상함").
            a.aim_ahead = true;
        }
        // 패드 조준 보조(0219): 엄지로 겨눈 것만 — 마우스·터치 끌기는 손이 정확하다.
        a.aim_assist = if crate::input::device() == crate::input::Device::Pad {
            crate::tuning::PAD_AIM_ASSIST_DEG
        } else {
            0.0
        };
        crate::input::set_free_look(self.cam.mode == Mode::Free);
        a.zoom = 0;
        a.look = Vec2::ZERO;
        a.view = false;
        a
    }

    /// 커서 → 땅 위의 점(0058): 지난 프레임 화면 자리로 NDC, 카메라 리그의 시선이 플레이어 발 높이 면에 닿는 점.
    /// 락온 중이면 쓰지 않는다(오른쪽 스틱처럼 — 대상을 본다). 화면 밖이면 없음.
    pub(super) fn cursor_aim(&self, mut a: Actions) -> Actions {
        a.aim_at = None;
        a.aim_sight = None;
        a.aim_spot = None;
        // 숄더뷰 크로스헤어(0222): 화면 가운데의 시선이 닿는 적이 있으면 그 적 쪽으로 — 원거리가 "그곳으로" 간다.
        // 커서(`aim_at`)가 아니라 `aim_sight`로(0227): `aim_at`은 몸을 돌리고 근접 자동 조준의 원뿔을 정한다 — 크로스헤어가 적을
        // 지날 때마다 걷던 몸이 그 적에게 돌아갔다.
        if self.cam.mode == Mode::Free {
            a.aim_sight = self.crosshair_target().map(|p| vec2(p.x, p.z));
            a.aim_spot = a.aim_sight.or_else(|| self.crosshair_ground());
            return a;
        }
        let (Some(c), Some(f)) = (a.cursor, self.frame) else {
            return a;
        };
        if self.world.lock_target().is_some() || f.w < 1.0 || f.h < 1.0 {
            return a;
        }
        let ndc = vec2(
            (c.x - f.ox) / f.w * 2.0 - 1.0,
            1.0 - (c.y - f.oy) / f.h * 2.0,
        );
        if ndc.x.abs() > 1.0 || ndc.y.abs() > 1.0 {
            return a;
        }
        let rig = &self.cam.rig;
        let dir = crate::camera::screen_ray(rig, f.w / f.h, ndc);
        a.aim_at = crate::camera::ground_hit(rig.pos, dir, self.world.player.pos.y)
            .map(|p| vec2(p.x, p.z));
        a
    }

    /// 자유 숄더뷰의 크로스헤어가 닿는 땅(0288 — XZ): 화면 가운데의 시선을 `CROSSHAIR_DIP_DEG`만큼 숙인 줄이 방랑자 발 높이 면에
    /// 닿는 점(0306 — 사장 "그외의 조준이라면 조준점이 바라보는 약간 아래쪽의 바닥"). 수평선 위를 보면 카메라 앞 쪽 먼 곳(월드가
    /// 그 일의 닿는 거리로 자른다 — `World::far_spot`).
    fn crosshair_ground(&self) -> Option<Vec2> {
        let f = self.frame?;
        if f.w < 1.0 || f.h < 1.0 {
            return None;
        }
        let rig = &self.cam.rig;
        let dir = dip(
            crate::camera::screen_ray(rig, f.w / f.h, Vec2::ZERO),
            crate::tuning::CROSSHAIR_DIP_DEG,
        );
        let far = || {
            let flat = vec3(dir.x, 0.0, dir.z).normalize_or_zero();
            (flat.length_squared() > 0.5).then(|| self.world.player.pos + flat * 100.0)
        };
        crate::camera::ground_hit(rig.pos, dir, self.world.player.pos.y)
            .or_else(far)
            .map(|p| vec2(p.x, p.z))
    }

    /// 숄더뷰 크로스헤어(0222)가 겨누는 적: 화면 가운데에서 나가는 시선(카메라 리그)이 지나는 깨어 있는 적의 몸(가운데 높이,
    /// 반지름 몸 + 볼트 몫) 가운데 가장 가까운 것 — 지금 원거리의 사거리 안. 없으면 None(카메라 앞으로 곧게 쏜다, `aim_ahead`).
    pub(super) fn crosshair_target(&self) -> Option<Vec3> {
        let f = self.frame?;
        if f.w < 1.0 || f.h < 1.0 || self.world.lock_target().is_some() {
            return None;
        }
        let rig = &self.cam.rig;
        let dir = crate::camera::screen_ray(rig, f.w / f.h, Vec2::ZERO);
        let w = &self.world;
        let range = w.rb_bolts().0.range;
        let reach = self.t[crate::tuning::P::CastRange] * range;
        let pp = w.player.pos;
        w.enemies
            .iter()
            .filter(|en| en.active() && !en.harmless())
            .filter(|en| vec2(en.pos.x - pp.x, en.pos.z - pp.z).length() <= reach + en.radius)
            .filter_map(|en| {
                let c = en.pos + Vec3::Y * (en.height * 0.5);
                let t = (c - rig.pos).dot(dir);
                let miss = (rig.pos + dir * t - c).length();
                (t > 0.0 && miss <= en.radius + crate::tuning::BOLT_RADIUS).then_some((t, en))
            })
            // 벽 너머의 적은 잡지 않는다(0228) — 크로스헤어가 호박빛으로 "맞는다"고 말하면 탄이 거기 닿아야 한다.
            .filter(|(_, en)| w.shot_clear(en.pos, en.radius, &self.t))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, en)| en.pos)
    }

    fn on_weapon_swap(&mut self, to: crate::weapons::Id) {
        self.weapon = to;
        // 개발 놀이터(아레나): 든 무기는 개발 창이 정한 것(가진 것이 아닐 수 있다) — 기록의 무기·칸·가방을 건드리지 않는다.
        // 능력치만은 맞춘다(보조특성 0272 1b — 멘 종류가 바뀌었다).
        #[cfg(feature = "dev")]
        if self.stack.base() == Scene::Sandbox {
            self.dev.sub = self.world.player.sub;
            self.sandbox_stats();
            self.snd(crate::sfx::Id::Swap);
            return;
        }
        self.progress.weapon = Some(to);
        self.progress.sub = self.world.player.sub;
        // 스킬 칸도 무기를 따라 맞바뀐다(0223 V3 — 월드는 이미 바꿨다).
        std::mem::swap(&mut self.progress.skills, &mut self.progress.sub_skills);
        self.progress.bag.swap_weapons();
        // 든 무기의 옵션은 든 것에만 — 바꿔 든 무기의 것으로 능력치를 다시 합친다.
        // 탄창은 월드가 바꿔 든 그대로(가득이었나를 옛 무기의 능력치로 재면, 늘린 탄창이 바꿔 들 때마다 차오른다).
        // 가득으로 나온 것(처음 드는 것 · 등에서 다 장전된 쇠뇌 — 0272 1b `World::swap_full`)만 새 탄창까지 가득이다.
        // 보조특성(0272 1b)도 여기서 맞바뀐다 — 능력치를 합치는 곳이 보조무기 슬롯의 종류를 본다.
        self.world.restat_after_swap(self.progress.stats(), to);
        self.persist();
        // 칼을 뽑는 소리(0319 — 메뉴의 확인을 빌려 쓰던 것).
        self.snd(crate::sfx::Id::Swap);
    }

    /// `hand` = 사람의 입력으로 걷는 틱(판 · 놀이터) — 연출이 걸리는 틱(깨어남 · 성소에 들다 · 쓰러짐)은 아니다(0298 시선 따라가기).
    pub(super) fn step_world(&mut self, a: &Actions, hand: bool) {
        // 버튼 → 월드의 일(0255): 근접 공격(패드 X·왼쪽 클릭·J) = `attack`, 원거리 공격(RB·오른쪽 클릭·U) = `cast` — 무기와 상관없이.
        // 원거리 무기의 `attack`은 수류탄이다. 터치만 든 무기 버튼이 사격이라 `input`이 터치의 둘을 맞바꿔 넘긴다.
        let (cam, t) = (&mut self.cam, &self.t);
        // 입력 기준(0011 → 0181): 쿼터뷰는 그 방위, 자유 숄더뷰는 카메라가 보는 쪽.
        self.world.view_yaw = Some(cam.basis_yaw_deg(t));
        self.world.lock_peek = cam.peek_rad();
        #[cfg(feature = "dev")]
        {
            let flags = crate::screen::test_flags();
            self.world.unhurt = flags & 1 != 0;
            // 16: 적을 세워 둔다(동작·이펙트를 틱마다 찍는 스크립트 — 몰려든 적이 방랑자를 가리지 않게, `tools/test/swap.js`).
            // 휘청이는 적은 그대로 둔다(맞은 반응은 보인다).
            if flags & 16 != 0 {
                use crate::world::EState;
                for e in &mut self.world.enemies {
                    if e.alive() && !matches!(e.state, EState::Stagger { .. }) {
                        e.state = EState::Recover { t: -1000.0 };
                    }
                }
            }
        }
        let events = self.world.step(a, t);
        #[cfg(feature = "dev")]
        if let Some(n) = self.dev.trap.watch(&events) {
            macroquad::logging::info!(
                "knellDev: 덫 {} — 월드를 세웠다(F6 한 틱 · 멈춤 키로 풀기)",
                n
            );
        }
        // 바꿔 든 무기를 기록에(0223 — 다음 판·멈춤의 장비 탭도 그것으로).
        if let Some(to) = events.iter().find_map(|e| match e {
            Event::WeaponSwap { to } => Some(*to),
            _ => None,
        }) {
            self.on_weapon_swap(to);
        }
        // 사건 → 흔들림 · 카메라 킥 · 타격 줌 · 카메라의 일(0278 R15 — 와일드카드 없는 표 `cue::cue`, 소리는 `world_sounds`가 같은 표에서).
        // 폰 진동(0379): 터치로 할 때만, 이 프레임의 가장 센 떨림 하나.
        if self.opts.vibrate && input::device() == input::Device::Touch {
            if let Some(b) = crate::haptic::strongest(&events) {
                crate::haptic::pulse(b);
            }
        }
        let cx = self.cue_ctx();
        let (cam, t) = (&mut self.cam, &self.t);
        let shake = self.opts.shake as f32 / 10.0;
        for e in &events {
            let c = super::cue::cue(e, &cx);
            match c.camera {
                Some(super::cue::CamDo::Turn(quarters)) => cam.turn(quarters, t),
                Some(super::cue::CamDo::LoseLock) => cam.lose_lock(),
                None => {}
            }
            // 화면 흔들림 설정(0052): 0..=10 → 0..100%.
            cam.trauma = (cam.trauma + c.shake * shake).min(1.0);
            // 카메라 킥(2026-11-06): 맞은 쪽으로 찼다 돌아온다.
            if let Some((at, deg)) = c.punch {
                let d = at - cx.player;
                cam.kick(vec3(d.x, 0.0, d.z), deg * shake);
            }
            // 타격 줌(0145): 센 타격의 순간에만 — 흔들림 설정과 랩 `feel.zoom`을 따른다.
            if c.zoom > 0.0 {
                cam.punch_in(c.zoom * t[crate::tuning::P::FeelZoom] * shake);
            }
        }
        self.world_sounds(&events);
        // 안개가 락온을 가렸다(0371 — 설문 174-3 "소리 + 글"): 막힌 소리(`cue`)와 짧은 글 한 줄.
        if events.iter().any(|e| matches!(e, Event::LockFogged)) {
            // 누른 답이라 늦게 뜨면 뜻이 없다 — 가운데에 다른 글이 서 있으면 소리만(이 글이 이미 떠 있으면 시간만 새로).
            let text = crate::i18n::s().toast_lock_fog;
            if self.centre.free() || self.notice.text() == Some(text) {
                self.say(text, LOCK_FOG_TOAST);
            }
        }
        self.tutor_watch(&events);
        self.knell_watch();
        // 그림 이펙트(0141): 사건·상태 변화 → 입자. 히트스톱 동안은 입자도 느리게(맞힌 순간의 번쩍임·불티가 멈춘 몸과 함께 남는다).
        self.fx.set_hit_flash(self.opts.hit_flash as f32 / 10.0);
        self.fx.on_events(&events, &self.world);
        self.fx.watch(&self.world, TICK_DT);
        let slow = if self.world.hitstop > 0.0 { 0.25 } else { 1.0 };
        self.fx.tick(TICK_DT * slow);
        let w = &self.world;
        self.fx.settle(|p| w.ground_y(p));
        // 자유 숄더뷰 시선 따라가기의 세기(0298): 설정 × 랩 배 — 몸이 걷기만 하고(구르기 · 치기 · 맞음 · 스킬 · 모으기 · 막기 ·
        // 들이받기는 아니다, 0297의 막는 동안 몸이 카메라 앞을 따르는 것과 다투지 않게) · 겨누지 않고 · 깨어 있는 적이 멀고 ·
        // 마우스로 보지 않고 · 보는 장면이 아닐 때만. 월드는 카메라를 모르니 앱이 묻는다.
        let pl = &self.world.player;
        let calm = self.t[crate::tuning::P::CamFAutoCalm];
        use crate::world::PState;
        let gate = crate::camera::AutoGate {
            setting: self.opts.auto_turn,
            walking: hand
                && matches!(
                    pl.state,
                    PState::Idle | PState::Drink { .. } | PState::Jump { .. } | PState::Land { .. }
                ),
            aiming: a.aim_drag || a.aim_hold || a.cast_held,
            foe_near: self
                .world
                .enemies
                .iter()
                .any(|e| e.fighting() && e.pos.distance(pl.pos) < calm),
            mouse: self.input.mouse_looks(),
        };
        self.cam.auto = gate.strength(&self.t);
        #[cfg(feature = "dev")]
        let auto = self.cam.auto;
        self.follow_camera();
        #[cfg(feature = "dev")]
        if crate::screen::test_flags() & 128 != 0 {
            let w = &self.world;
            // 방패 조준(0299 — `tools/test/shieldaim.js`): 입력 기준의 앞 · 몸 · 원거리 조준(`aim_line`)의 쪽(모두 atan2(x, z)의 도),
            // 땅 위 조준 표시(`aim_show`), 몸의 상태, 들이받기에 모인 힘,
            // 막아 낸 뒤 지난 초(`guard` — 0300).
            let deg = |d: Vec3| d.x.atan2_d(d.z).to_degrees();
            let fwd = crate::camera::quarter_forward(self.cam.basis_yaw_deg(&self.t));
            let aim = w
                .aim_line
                .map_or("null".to_string(), |d| format!("{:.2}", deg(d)));
            crate::screen::report_cam(&format!(
                r#"{{"mode":"{:?}","yaw":{:.3},"lock":{},"switch":{},"auto":{:.3},"gate":"{:?}","x":{:.2},"z":{:.2},"fwd":{:.2},"face":{:.2},"aim":{},"show":"{:?}","st":"{:?}","rush":{:.2},"guard":{:.3},"peek":{:.1},"pitch":{:.1},"stage":{},"skipped":{}}}"#,
                self.cam.mode,
                self.cam.basis_yaw_deg(&self.t),
                w.lock.map_or(-1, |i| i as i64),
                w.can_switch_lock(),
                auto,
                gate,
                w.player.pos.x,
                w.player.pos.z,
                deg(fwd),
                w.player.facing.to_degrees(),
                aim,
                self.aim_show(),
                w.player.state,
                w.player.class.rush,
                // 막은 반동(0300 — 판정 스크린숏이 막은 틱을 찾는다): 마지막으로 막아 낸 뒤 지난 초(없으면 -1).
                if w.player.parry.guarded < 1e6 {
                    w.player.parry.guarded
                } else {
                    -1.0
                },
                // 락온 넘겨다보기 · 풀린 뒤의 높이 각(0338 — 도).
                self.cam.peek_pitch_deg().0,
                self.cam.peek_pitch_deg().1,
                // 지금 지역과 이 판에 건너뛴 지역의 비트(0342 — `tools/test/way.js`).
                self.this_run.stage,
                self.this_run.skipped
            ));
        }
    }

    pub(super) fn follow_camera(&mut self) {
        let target = self.world.lock_target();
        self.cam.freeze = self.world.hitstop > 0.0;
        // 락온 = 숄더뷰. 풀리면 락온한 곳으로(잃었으면 자유 숄더뷰 — `lose_lock`), 아니면 지금 모드(쿼터뷰 · 자유) 그대로(0181).
        let mode = match (target, self.cam.mode) {
            (Some(_), _) => Mode::Lock,
            (None, Mode::Lock) => self.cam.unlock_mode(),
            (None, m) => m,
        };
        self.cam.set_mode(mode, target, self.world.player.pos);
        self.cam
            .see_over(TICK_DT, &self.t, self.world.ground.as_ref());
        self.cam.update(
            TICK_DT,
            &self.t,
            self.world.player.pos,
            target,
            &self.world.obstacles,
        );
        // 시선 따라가기의 세기는 그 틱의 판(`step_world`)만 정한다 — 멈춤 · 보는 장면 · 창 밑의 카메라는 돌지 않는다(0298).
        self.cam.auto = 0.0;
    }

    /// 튜토리얼(0167)이 이 판에서 보나: 슬롯의 판이고(개발 창의 판·놀이터가 아니다) 깨어나는 첫 장면(0171)이 끝났다.
    /// 걸음을 다 지났어도 본 것은 쌓인다 — 상황 힌트(0209 T2)가 읽는다.
    fn tutor_live(&self) -> bool {
        // 엔딩 뒤의 숲(0392 3절 6)에는 가르치는 글이 없다.
        !self.dev_run_now()
            && self.stack.base() == Scene::Play
            && !self.cutscene()
            && !self.run.epilogue
    }

    /// 튜토리얼의 걸음이 도나: 위 + 걸음이 남았다.
    fn tutor_on(&self) -> bool {
        self.tutor_live() && self.this_run.tutor.step().is_some()
    }

    /// 튜토리얼이 읽는 지금의 사실 — 잔불·다음 레벨 값·총 레벨·기술 판.
    fn tutor_facts(&self) -> crate::tutorial::Facts {
        let (level, board) = (self.progress.level, self.progress.board);
        crate::tutorial::Facts {
            embers: self.world.embers(),
            cost: crate::progression::LINES
                .iter()
                .find_map(|&l| level.next_cost(l)),
            level: level.total(),
            spent: board.spent() > 0,
            // 쓸 수 있는 스킬(0225): 배웠어도 지금 쥔 꼴과 안 맞으면 누를 것이 없다 — "쓰기" 걸음이 막히지 않게.
            knows_skill: board.knows_a_skill()
                && self.world.player.skill.rank.iter().any(|r| *r > 0),
            can_learn: crate::plates::can_buy(&board, self.progress.skill_points()),
            gift: self.progress.gift,
        }
    }

    /// 한 틱의 월드를 튜토리얼이 본다(0167): 걸은 거리·맞힌 타·회피·패링·쓴 스킬을 쌓고 끝난 걸음을 넘긴다. 걸음이
    /// 바뀌면 기록에 적는다(이어하면 그 걸음부터). 월드는 튜토리얼을 모른다 — 소리·이펙트와 같은 길.
    fn tutor_watch(&mut self, events: &[Event]) {
        // 길 안내(0170)는 틱마다 다시 정한다 — 튜토리얼이 꺼졌으면 걷는다.
        self.run.guide = None;
        if !self.tutor_live() {
            self.this_run.tip = None;
            return;
        }
        // 다 지난 판도 맞힌 타·모으기는 센다(상황 힌트 0209 T2).
        for e in events {
            match e {
                Event::Hit { .. } | Event::Crit { .. } => self.this_run.tutor.seen.hits += 1,
                Event::Charged => self.this_run.tutor.seen.charged += 1,
                // 0223의 새 것들(상황 힌트가 본다): 바꿔 듦 · 방패로 받음 · 타입의 일이 걸림.
                Event::WeaponSwap { .. } => self.this_run.tutor.seen.swaps += 1,
                Event::SwapStrike { .. } => self.this_run.tutor.seen.swap_strikes += 1,
                Event::Guard { .. } => self.this_run.tutor.seen.blocks += 1,
                Event::Ail { .. } | Event::Toll { .. } => self.this_run.tutor.seen.ails += 1,
                // 0274 ⑥: 저주탄을 날렸다(완드의 상황 힌트).
                Event::Cast {
                    look: crate::weapons::Look::Curse,
                    ..
                } => self.this_run.tutor.seen.curses += 1,
                // 등잔을 한 번 마셔 보면 그 뒤로는 알리지 않는다(기록의 비트 — 판을 넘어, 0213).
                Event::Gulp { .. } => {
                    self.this_run.tutor.seen.gulps += 1;
                    let bit = crate::tutorial::Tip::Flask.bit();
                    if self.progress.tips & bit == 0 {
                        self.progress.tips |= bit;
                        self.persist();
                    }
                }
                _ => {}
            }
        }
        self.tip_watch();
        if !self.tutor_on() {
            return;
        }
        let pl = &self.world.player;
        let step = pl.pos - pl.prev;
        let dodging = matches!(pl.state, crate::world::PState::Dodge { .. });
        // 패링 걸음의 시계는 깨어 있는 적이 곁에 있을 때만 간다(적이 없는데 "못 했다"고 넘기지 않는다).
        let fight = self
            .world
            .enemies
            .iter()
            .any(|e| e.active() && (e.pos - pl.pos).length() < crate::tutorial::FIGHT_RANGE);
        // 곁에서 시작한 적의 공격 예고(0209 T3 — 공격 번호로 한 번씩, 소리와 같은 셈).
        self.this_run
            .tell_seen
            .resize(self.world.enemies.len(), u32::MAX);
        let mut tells = 0;
        for (i, en) in self.world.enemies.iter().enumerate() {
            if en.telegraph().is_some() && self.this_run.tell_seen[i] != en.atk_count {
                self.this_run.tell_seen[i] = en.atk_count;
                if (en.pos - pl.pos).length() < crate::tutorial::FIGHT_RANGE {
                    tells += 1;
                }
            }
        }
        let seen = &mut self.this_run.tutor.seen;
        seen.tells += tells;
        seen.moved += vec2(step.x, step.z).length();
        if dodging && !self.this_run.tutor.dodging {
            seen.dodges += 1;
        }
        for e in events {
            match e {
                Event::Parry { .. } => seen.parries += 1,
                Event::SkillStart { .. } => seen.skills += 1,
                _ => {}
            }
        }
        self.this_run.tutor.dodging = dodging;
        let facts = self.tutor_facts();
        if self.this_run.tutor.tick(&facts, fight, TICK_DT) {
            self.progress.tutorial = self.this_run.tutor.at;
            self.persist();
            // 걸음이 넘어갔다(0171) — 빛만 바뀌던 것에 소리 하나. 상이 오는 틱은 상의 소리가 대신한다.
            if !self.this_run.tutor.owes_reward(&facts) {
                self.snd(crate::sfx::Id::Recall);
            }
        }
        // 길 안내(0170 — KB wayfinding: 갈 곳이 화면에 말한다): 걸음이 쉼터에서 할 일이면 가장 가까운 쉼터에 갈 곳의
        // 빛기둥·화살을 얹는다. 싸우는 동안은 비운다(화살이 싸움을 가리지 않게).
        let to_hearth = matches!(
            self.this_run.tutor.step(),
            Some(crate::tutorial::Step::Learn | crate::tutorial::Step::Level)
        ) && self
            .this_run
            .tutor
            .step()
            .is_some_and(|s| s.shown(&facts) && !s.gathering(&facts));
        if to_hearth && !fight {
            let at = self.world.player.pos;
            self.run.guide = self
                .run
                .rests
                .iter()
                .copied()
                .min_by(|a, b| a.distance(at).total_cmp(&b.distance(at)));
        }
        // 상(0169): 몸의 걸음 넷을 마쳤다 — 기술 점수 하나. 기록의 몫에 적어 한 번만(이어한 판도 지금의 상태로 본다).
        // 잔불·레벨은 건드리지 않는다(0109·0123의 "한 판 ≈ 한 레벨"은 그대로 — 첫 스킬만 그 뒤로 밀리지 않게).
        if self.this_run.tutor.owes_reward(&facts) {
            self.progress.gift = crate::tutorial::REWARD_POINTS;
            self.say(crate::i18n::s().tut_reward.to_string(), TOAST_TIME);
            self.snd(crate::sfx::Id::Buy);
            self.persist();
        }
    }

    /// 상황 힌트(0209 T2): 떠 있으면 시간을 줄이고(할 일을 하면 먼저 걷힌다), 없으면 때가 된 첫 것을 띄운다 — 띄우는
    /// 순간 기록의 비트에 적어 판을 넘어 한 번뿐.
    fn tip_watch(&mut self) {
        use crate::tutorial::{next_tip, Situation, Tip, TIP_TIME};
        let pl = &self.world.player;
        if pl.air <= 0.0 {
            self.this_run.tutor.stand(pl.pos.y);
        }
        // 땅 · 시점의 안내(0398)는 판이 보일 때만(엔딩 뒤의 숲 · 보는 장면에서 한 번뿐인 것을 쓰지 않는다).
        let live = self.tutor_live();
        let near_foe = |e: &crate::enemy::Enemy| {
            e.active() && (e.pos - pl.pos).length() < crate::tutorial::FIGHT_RANGE
        };
        let now = Situation {
            under: live
                && self.cam.mode == Mode::Quarter
                && crate::overhead::near(
                    &self.run.level,
                    self.run.def.over,
                    pl.pos,
                    crate::tutorial::VIEW_TIP_M,
                ),
            ledge: live
                && pl.air <= 0.0
                && self.world.ground.as_ref().is_some_and(|g| {
                    let (s, c) = pl.facing.sin_cos_d();
                    g.drop_ahead(pl.pos, vec3(s, 0.0, c), crate::tutorial::DROP_LOOK_M)
                        > crate::tutorial::DROP_M
                }),
            fight: self.world.enemies.iter().any(near_foe),
            hp_low: pl.hp * 2 < pl.max_hp,
            has_flask: pl.flask > 0,
            big_foe: self
                .world
                .enemies
                .iter()
                .any(|e| near_foe(e) && (e.boss || e.elite.is_some())),
            locked: self.world.lock.is_some(),
            has_sub: pl.sub.is_some(),
            can_block: self.world.can_block(),
            unfit: (0..2).any(|i| pl.skill.rank[i] == 0 && pl.skill.known[i] > 0),
            spare: !self.progress.bag.extras().is_empty(),
            bag_blocked: self.run.near_blocked,
            // 저주탄이 RB인 무기(0274 ⑥ 완드 — 탄의 꼴로 본다, 종류의 이름이 아니라).
            wand: pl.weapon.bolts().0.look == crate::weapons::Look::Curse,
            switch: self.world.lock.is_some() && self.world.can_switch_lock(),
        };
        // 등잔은 체력이 반 위로 돌아오면 다시 알릴 수 있다(마셔 보기 전까지 — 기록의 비트는 마실 때 선다, 0213).
        let flask = Tip::Flask.bit();
        if !now.hp_low {
            self.this_run.tips_now &= !flask;
        }
        // 땅 · 시점의 안내(0399)도 같다: 그 자리를 떠나면 다음 자리에서 다시 알릴 수 있다. 해 봤거나 세 번 떴으면 기록에 적는다.
        for t in [Tip::View, Tip::Drop] {
            if self.progress.tips & t.bit() != 0 {
                continue;
            }
            let up = self
                .this_run
                .tip
                .is_some_and(|(s, left)| s == t && left > 0.0);
            if self.this_run.tutor.learned(t) && !up {
                self.progress.tips |= t.bit();
            } else if !up && self.this_run.tutor.moved_on(t, pl.pos) {
                self.this_run.tips_now &= !t.bit();
            }
        }
        // 판이 가려진 동안(시작 이야기·구역 카드·보스 띠 — `hud::draw`가 판을 그리지 않는다)에는 힌트의 시계를 세우고 새로
        // 띄우지도 않는다: 안 보이는 사이에 한 번뿐인 힌트가 지나가 버렸다(구역 카드 밑에서 "바꿔 든다"가 사라졌다).
        if self.run.intro > 0.0
            || self.run.card.is_some()
            || self.run.boss_bar(&self.world).is_some()
        {
            return;
        }
        if let Some((t, left)) = self.this_run.tip {
            // 떠 있는 동안(남은 시간 > 0) 할 일을 하면 걷히고, 걷힌 뒤에는 `TIP_REST`만큼 쉰다(남은 시간이 0 아래로 —
            // 여럿이 때를 맞아도 줄지어 덮지 않는다). 급한 것(등잔)은 쉼을 기다리지 않는다.
            let left = if left > 0.0 && t.done(&now, &self.this_run.tutor.seen) {
                0.0
            } else {
                left - TICK_DT
            };
            let urgent = left <= 0.0
                && (self.progress.tips | self.this_run.tips_now) & flask == 0
                && Tip::Flask.due(self.this_run.tutor.at, &now, &self.this_run.tutor.seen);
            self.this_run.tip = (left > -crate::tutorial::TIP_REST && !urgent).then_some((t, left));
            if !urgent {
                return;
            }
        }
        let shown = self.progress.tips | self.this_run.tips_now;
        if let Some(t) = next_tip(
            shown,
            self.this_run.tutor.at,
            &now,
            &self.this_run.tutor.seen,
        ) {
            self.this_run.tip = Some((t, TIP_TIME));
            self.this_run.tips_now |= t.bit();
            self.this_run.tutor.tell(t, self.world.player.pos);
            // 헤드리스가 듣는다(`tools/test/depth.js`).
            #[cfg(feature = "dev")]
            info!("[tip] {:?}", t);
            if t != Tip::Flask && t.place().is_none() {
                self.progress.tips |= t.bit();
                self.persist();
            }
            self.snd(crate::sfx::Id::Recall);
        }
    }

    /// 튜토리얼이 큰 창 안에서 시키는 일의 탭(0209 — 창을 열어 하는 걸음에 반짝임): 배우기 = 기술 탭, 올리기 = 상태 탭
    /// (잔불이 모였을 때만). 그 탭의 머리와 할 수 있는 칸·줄이 반짝인다.
    pub(super) fn tutor_menu(&self) -> Option<crate::app::flow::Tab> {
        use crate::app::flow::Tab;
        use crate::tutorial::Step;
        if !self.tutor_on() {
            return None;
        }
        let f = self.tutor_facts();
        match self.this_run.tutor.step()? {
            Step::Learn if f.can_learn => Some(Tab::Skills),
            Step::Level if Step::Level.shown(&f) && !Step::Level.gathering(&f) => Some(Tab::Status),
            _ => None,
        }
    }

    /// 지금 보일 튜토리얼의 힌트 줄(없으면 그리지 않는다). 스킬 걸음의 버튼은 배운 스킬이 놓인 칸의 것. 상황 힌트가
    /// 떠 있으면 그것이 먼저다(몇 초뿐).
    pub(super) fn tutor_hint(&self) -> Option<crate::tutorial::Hint> {
        // 버튼 이름은 키캡으로(사장 2026-11-13 "버튼처럼") — 터치는 이름이 없다(화면 버튼이 곧 안내).
        let cap = |b| {
            let name = crate::input::bind_prompt(b);
            if name.is_empty() {
                name
            } else {
                crate::ui::key(&name)
            }
        };
        if let (Some((t, left)), true) = (self.this_run.tip, self.tutor_live()) {
            // 걷힌 뒤의 쉼(남은 시간 0 아래)에는 그리지 않는다 — 걸음의 힌트가 그 자리에 돌아온다.
            if left > 0.0 {
                // 쇠뇌는 모으기가 RB(사격)에 있다(0213) — 모으기 힌트만: 바꿔 들기의 평타는 손의 버튼 그대로다.
                let shots = t == crate::tutorial::Tip::Charge
                    && matches!(
                        self.world.player.weapon.def().rb,
                        crate::weapons::Rb::Shot { .. }
                    );
                let mut hint = t.hint(crate::i18n::s(), |b| {
                    cap(match b {
                        crate::input::Bind::Attack if shots => crate::input::Bind::Cast,
                        b => b,
                    })
                });
                // 대상 바꾸기(0338 — 오른쪽 스틱 · 휠 · 화살표)와 시점(0398 — 십자 ↑ · 휠 · 화살표 ↑)의 손은 배치표 밖.
                let name = match t {
                    crate::tutorial::Tip::Switch => crate::input::switch_prompt(),
                    crate::tutorial::Tip::View => crate::input::view_prompt(),
                    _ => String::new(),
                };
                if !name.is_empty() {
                    hint.key = crate::ui::key(&name);
                }
                if t == crate::tutorial::Tip::View
                    && crate::input::device() == crate::input::Device::Touch
                {
                    hint.more = crate::i18n::s().tip_view_touch_d;
                }
                return Some(hint);
            }
        }
        if !self.tutor_on() {
            return None;
        }
        let board = self.progress.board;
        let slot = self
            .progress
            .skills
            .0
            .iter()
            .position(|&id| board.learned(id))
            .unwrap_or(0);
        self.this_run
            .tutor
            .hint(crate::i18n::s(), &self.tutor_facts(), slot, cap)
    }

    pub(super) fn in_stage(&self) -> bool {
        match self.scene() {
            #[cfg(feature = "dev")]
            Scene::Sandbox => false,
            _ => true,
        }
    }

    /// 튜토리얼이 벨 상대를 찾게 하는 걸음(공격·패링)에서 가장 가까운 적의 자리(0170) — 곁에 깨어 있는 적이 없을 때만
    /// (싸우는 동안은 화살이 필요 없다). 갈 곳(`StageRun::goal`)이 따로 있으면 그것이 먼저다.
    fn tutor_foe(&self) -> Option<Vec3> {
        use crate::tutorial::{Step, FIGHT_RANGE};
        if !self.tutor_on()
            || !matches!(self.this_run.tutor.step(), Some(Step::Attack | Step::Parry))
        {
            return None;
        }
        let at = self.world.player.pos;
        let near = |e: &&crate::enemy::Enemy| e.pos.distance(at) < FIGHT_RANGE;
        if self.world.enemies.iter().filter(near).any(|e| e.active()) {
            return None;
        }
        self.world
            .enemies
            .iter()
            .filter(|e| e.alive())
            .map(|e| e.pos)
            .min_by(|a, b| a.distance(at).total_cmp(&b.distance(at)))
    }

    pub(super) fn draw_goal_arrow(&mut self, f: &Frame) {
        // 갈 곳(호박색)이 먼저, 없으면 튜토리얼의 벨 상대(잿빛 — 갈 길의 색을 쓰지 않는다).
        let (target, ink) = match (self.run.goal(), self.tutor_foe()) {
            (Some(g), _) => (Some(g), AMBER),
            (None, foe) => (foe, hud::FOE_INK),
        };
        let mark = target.and_then(|g| {
            let (ndc, front) =
                crate::camera::world_to_ndc(&self.cam.view, f.w / f.h.max(1.0), g + Vec3::Y);
            crate::camera::edge_marker(ndc, front, GOAL_ARROW_INSET)
        });
        self.goal_off = match mark {
            Some(_) => self.goal_off + get_frame_time(),
            None => 0.0,
        };
        if let (Some((at, ang)), true) = (mark, self.goal_off > GOAL_ARROW_DELAY) {
            let p = vec2(
                f.ox + (at.x + 1.0) * 0.5 * f.w,
                f.oy + (1.0 - at.y) * 0.5 * f.h,
            );
            // 노치 · 홈 막대 밑에 들지 않게(16차 QA) — 안전 영역 끝에서도 같은 만큼 안쪽.
            let p = hud::off_the_notch(p, f, &f.safe(), GOAL_ARROW_INSET);
            // 체력 줄 · 목표 글 · 터치 버튼과도 겹치지 않게 끝을 따라 비킨다(17차 QA).
            let buttons = self.input.overlay().map(|o| o.buttons).unwrap_or_default();
            let keep = hud::edge_keep_out(&self.ui, f, &self.world, Some(&self.run), &buttons);
            let bounds = hud::notch_bounds(f, &f.safe(), GOAL_ARROW_INSET);
            let p = hud::off_the_hud(p, bounds, &keep, GOAL_ARROW_PAD * f.ui);
            hud::draw_edge_arrow(f, self.above_hint(f, p), -ang, self.world.time, ink);
        }
    }

    /// 화면 가장자리의 표지(화살·물결)가 튜토리얼의 힌트 판에 걸리면 판 바로 위로 올린다(0171 — 판과 화살이 서로를 가렸다).
    fn above_hint(&self, f: &Frame, p: Vec2) -> Vec2 {
        let Some(h) = self.tutor_hint() else { return p };
        let r = hud::hint_rect(&self.ui, f, &h);
        let m = 10.0 * f.ui;
        if p.x > r.x - m && p.x < r.x + r.w + m && p.y > r.y - m {
            vec2(p.x, r.y - m)
        } else {
            p
        }
    }

    /// 종소리의 길 안내(0171): 닫힌 문의 장치를 찾는 동안 — 다른 길 안내(갈 곳의 빛기둥·튜토리얼의 쉼터)가 없고 장치가
    /// 멀 때만 — 가끔 종이 운다. 싸우는 동안은 울리지 않는다(`knell::Knell`). 월드는 모른다(소리·이펙트와 같은 길).
    fn knell_watch(&mut self) {
        let at = self.world.player.pos;
        let lost = self.stack.base() == Scene::Play
            && !self.cutscene()
            && self.run.goal().is_none()
            && self
                .run
                .bell_from()
                .is_some_and(|b| b.distance(at) > crate::knell::NEAR);
        let fight = self
            .world
            .enemies
            .iter()
            .any(|e| e.active() && e.pos.distance(at) < crate::tutorial::FIGHT_RANGE);
        if self.this_run.knell.tick(TICK_DT, lost, fight) {
            self.snd(crate::sfx::Id::Knell);
        }
    }

    /// 종이 운 뒤 잠깐, 소리가 온 쪽의 화면 가장자리에 물결(화면 안이면 그 자리에 고리). 소리는 좌우로 나뉘지 않으니
    /// (모노) 방향은 그림이 말한다.
    pub(super) fn draw_knell(&self, f: &Frame) {
        let (Some(k), Some(from)) = (self.this_run.knell.wave(), self.run.bell_from()) else {
            return;
        };
        let (ndc, front) =
            crate::camera::world_to_ndc(&self.cam.view, f.w / f.h.max(1.0), from + Vec3::Y);
        let px = |n: Vec2| {
            vec2(
                f.ox + (n.x + 1.0) * 0.5 * f.w,
                f.oy + (1.0 - n.y) * 0.5 * f.h,
            )
        };
        let keep = hud::read_keep_out(&self.ui, f, &self.world, Some(&self.run));
        match crate::camera::edge_marker(ndc, front, 0.0) {
            Some((at, ang)) => hud::draw_knell(f, self.above_hint(f, px(at)), Some(-ang), k, &keep),
            None => hud::draw_knell(f, px(ndc), None, k, &keep),
        }
    }

    /// 주민 말풍선(0122, nail 말 걸기 말풍선 꼴): 그 주민 머리 위, 판 + 테두리 + 짧은 말. 처음·끝에 옅게.
    pub(super) fn draw_bubble(&mut self, f: &Frame) {
        let Some((k, n, t)) = self.bubble else { return };
        // 알림이 떠 있는 동안은 비킨다(0291 — 상인에게서 산 뒤의 "얻었다" 알림과 상인의 말풍선이 겹쳤다): 알림이 더 알아야 하는 것.
        if self.centre.shows(Line::Toast) {
            return;
        }
        let Some(&(i, at)) = self.run.folk.list.get(k) else {
            return;
        };
        let r = &crate::residents::RESIDENTS[i];
        let changed = self.run.folk.changed.get(k).copied().unwrap_or(false);
        let text = tr(crate::residents::line(r, changed, n));
        let (ndc, front) =
            crate::camera::world_to_ndc(&self.cam.view, f.w / f.h.max(1.0), at + Vec3::Y * 1.75);
        if !front {
            return;
        }
        let a = (t / 0.25)
            .min((crate::residents::BUBBLE_TIME - t) / 0.15)
            .clamp(0.0, 1.0);
        let k = 1.0;
        let (tw, th) = (self.ui.width(text, k), self.ui.px(k));
        let pad = 5.0 * f.ui;
        let cx = (f.ox + (ndc.x + 1.0) * 0.5 * f.w)
            .clamp(f.ox + tw * 0.5 + pad, f.ox + f.w - tw * 0.5 - pad);
        let bottom = (f.oy + (1.0 - ndc.y) * 0.5 * f.h).max(f.oy + th + pad * 3.0);
        let rect = Rect::new(
            cx - tw * 0.5 - pad,
            bottom - th - pad * 2.0,
            tw + pad * 2.0,
            th + pad * 2.0,
        );
        draw_rectangle(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            Color::new(0.08, 0.07, 0.11, 0.86 * a),
        );
        draw_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            1.5 * f.ui,
            Color::new(0.85, 0.72, 0.5, 0.9 * a),
        );
        // 꼬리(말하는 쪽 아래로).
        draw_triangle(
            vec2(cx - 4.0 * f.ui, rect.bottom()),
            vec2(cx + 4.0 * f.ui, rect.bottom()),
            vec2(cx, rect.bottom() + 5.0 * f.ui),
            Color::new(0.85, 0.72, 0.5, 0.9 * a),
        );
        self.ui
            .text_center(text, cx, rect.y + pad, k, Color::new(0.95, 0.92, 0.85, a));
    }

    /// 새긴 돌 글 판(0129 C4): 화면 위쪽 가운데, 돌빛 판 + 글(줄 바꿈), 들어오고 나갈 때 옅게. 멈추지 않는다.
    pub(super) fn draw_stone_card(&mut self, f: &Frame) {
        let Some((k, t)) = self.stone_card.filter(|_| self.centre.shows(Line::Stone)) else {
            return;
        };
        let Some(&text) = self.run.def.stones.get(k) else {
            return;
        };
        drew(DREW_STONE);
        let a = (t / 0.3).clamp(0.0, 1.0) * self.centre.fade();
        // 화면 위쪽(목표 글 아래) — 가운데의 방랑자 몸을 가리지 않게. 새긴 줄(`\n`)마다 끊고, 그 안에서만 폭에 맞춰 나눈다
        // (`Place::stone`).
        let b = Place::now(f, self.ui.px(1.0)).stone(tr(text), &|t, k| self.ui.width(t, k));
        let r = b.rect;
        draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.16, 0.15, 0.17, 0.88 * a));
        draw_rectangle_lines(
            r.x,
            r.y,
            r.w,
            r.h,
            1.5 * f.ui,
            Color::new(0.62, 0.6, 0.58, 0.9 * a),
        );
        hud::draw_block(&self.ui, &b, |_| Color::new(0.88, 0.86, 0.82, a));
    }

    /// 플레이어 머리 위의 화면 자리(카메라 뒤면 없음).
    fn head_on_screen(&self, f: &Frame) -> Option<Vec2> {
        let pl = &self.world.player;
        let head = pl.pos + Vec3::Y * (pl.air + 1.9);
        let (ndc, front) = crate::camera::world_to_ndc(&self.cam.view, f.w / f.h.max(1.0), head);
        front.then(|| {
            vec2(
                f.ox + (ndc.x + 1.0) * 0.5 * f.w,
                f.oy + (1.0 - ndc.y) * 0.5 * f.h,
            )
        })
    }

    /// 잡몹 체력 막대(0288): 싸움에 낀 적 · 맞은 적의 머리 위 — 진하기는 프레임마다 옮기고(`hud::foe_bar_ease`), 멀거나 화면 밖이면
    /// 그리지 않는다. 문지기 · 필드 보스는 아래 띠(`hud::draw_boss_bar`).
    pub(super) fn draw_foe_bars(&mut self, f: &Frame) {
        let dt = get_frame_time().min(0.1);
        // 적 목록이 바뀌면(새 지역 · 새 판) 처음부터 — 옛 자리의 진하기가 새 적에 남지 않게.
        let n = self.world.enemies.len();
        if self.foe_bars.len() != n {
            self.foe_bars.clear();
            self.foe_bars.resize(n, 0.0);
        }
        let pp = self.world.player.pos;
        let aspect = f.w / f.h.max(1.0);
        for (i, en) in self.world.enemies.iter().enumerate() {
            let a = hud::foe_bar_ease(self.foe_bars[i], hud::foe_bar_on(en), dt);
            self.foe_bars[i] = a;
            if a <= 0.01 || en.max_hp <= 0 || en.pos.distance(pp) > hud::FOE_BAR_FAR {
                continue;
            }
            let head = en.pos + Vec3::Y * (en.height + 0.35);
            let (ndc, front) = crate::camera::world_to_ndc(&self.cam.view, aspect, head);
            if !front || ndc.x.abs() > 1.05 || ndc.y.abs() > 1.05 {
                continue;
            }
            let at = vec2(
                f.ox + (ndc.x + 1.0) * 0.5 * f.w,
                f.oy + (1.0 - ndc.y) * 0.5 * f.h,
            );
            hud::draw_foe_bar(f, at, en.hp.max(0) as f32 / en.max_hp as f32, a);
        }
    }

    /// 머리 위 표시: 박자 타의 음표(0076), 기력이 모자라 막힌 땀방울(0088).
    pub(super) fn draw_beat_note(&mut self, f: &Frame) {
        let Some(p) = self.head_on_screen(f) else {
            return;
        };
        let pl = &self.world.player;
        if pl.beat.since < hud::BEAT_NOTE_LIFE {
            hud::draw_beat_note(f, p, pl.beat.since / hud::BEAT_NOTE_LIFE, pl.beat.chain);
        }
        if pl.stamina_denied > 0.0 {
            let k = 1.0 - pl.stamina_denied / crate::tuning::STAMINA_DENIED_SHOW;
            hud::draw_sweat(f, p, k.clamp(0.0, 1.0));
        }
    }

    /// 사건의 반응표(`cue::cue`)가 사건 밖에서 읽는 것 — 방금 틱을 마친 월드에서.
    fn cue_ctx(&self) -> super::cue::CueCtx {
        let pl = &self.world.player;
        super::cue::CueCtx {
            chain: pl.beat.chain,
            player: pl.pos,
            player_vel: pl.vel,
            brace_full: pl.skill.brace_soaked >= pl.skill.brace_most && pl.skill.brace_most > 0,
            edge: super::cue::Edge::of(pl.weapon.class()),
            heft: super::cue::Heft::of(pl.weapon.class()),
            bellkeeper: self
                .world
                .enemies
                .iter()
                .any(|en| en.kind == crate::species::Kind::Bellkeeper && en.active()),
        }
    }

    /// 월드 사건·상태 변화 → 소리(0064 M5). 월드는 소리를 모른다 — 여기서만 듣는다. 사건의 소리는 반응표 `cue::cue`(0278 R15).
    pub(super) fn world_sounds(&mut self, events: &[Event]) {
        use crate::sfx::Id;
        let cx = self.cue_ctx();
        let mut typed: Vec<Id> = Vec::new();
        for e in events {
            // 사슬이 끊긴다(0208 3단계): 깊은 울림(`cue::cue`) + 글 한 줄.
            if matches!(e, Event::Unchain { .. }) {
                self.run.card = Some((|s| s.overseer_unchained, crate::stage::CARD_TIME));
            }
            let Some(id) = super::cue::cue(e, &cx).sound else {
                continue;
            };
            // 타입의 일(0223 V2)은 떼에서 한 틱에 여럿이 겹친다(스물이 한꺼번에 울린다) — 같은 소리는 틱에 한 번만.
            if matches!(
                e,
                Event::Ail { .. }
                    | Event::DeathKnell { .. }
                    | Event::HexJump { .. }
                    | Event::Toll { .. }
                    | Event::AilBurst { .. }
                    | Event::Shatter { .. }
            ) {
                if typed.contains(&id) {
                    continue;
                }
                typed.push(id);
            }
            self.snd(id);
            // 맞힘의 둘째 층(둔한 '둥')은 날 · 화살(0303) · 뭉툭한 것(0317)의 맞힘에도.
            if matches!(id, Id::Hit | Id::BladeHit | Id::ArrowHit | Id::BluntHit) {
                self.snd(Id::Thwack);
            }
            // 끝의 종(Stage 7 QA 8 — 다시 맺힌 매듭이 풀렸다)의 둘째 층: 큰 종 밑에 낮고 긴 징 — 늘 듣는 종들과 갈리게.
            if matches!(e, Event::Unravel { .. }) {
                self.snd(Id::Gong);
            }
            // 쓰러짐의 둘째 층(0319): 몸의 갈래마다의 목소리 — 사건에 종류를 싣지 않고 그 자리의 쓰러진 적을 찾는다.
            if let Event::EnemyDown { at } = e {
                let voice = self
                    .world
                    .enemies
                    .iter()
                    .filter(|en| !en.alive() && en.pos.distance(*at) < 1.0)
                    .min_by(|a, b| a.pos.distance(*at).total_cmp(&b.pos.distance(*at)))
                    .and_then(|en| super::cue::death_voice(en.kind));
                if let Some(v) = voice {
                    self.snd(v);
                }
            }
        }
        // 회피를 시작한 틱.
        let dodging = matches!(self.world.player.state, crate::world::PState::Dodge { .. });
        if dodging && !self.heard.was_dodging {
            self.snd(Id::Dodge);
        }
        self.heard.was_dodging = dodging;
        // 마른 땅에 내려앉은 틱(0319): 둔한 착지 + 그 바닥의 발소리(착지의 무게는 300Hz 아래뿐 — 작은 스피커엔 발소리가 남는다).
        // 내려찍기는 제 소리(`Plunge`), 물에 내려앉으면 첨벙(`Splash`).
        let landing = matches!(
            self.world.player.state,
            crate::world::PState::Land { plunge: false, .. }
        );
        if landing && !self.heard.was_landing {
            if let Some(step) = self.step_sound() {
                self.snd(Id::Land);
                self.snd(step);
            }
        }
        self.heard.was_landing = landing;
        // 적의 예고가 시작한 틱: 모양마다 다른 소리(소리만 듣고도 가르게, 0064 R4).
        let n = self.world.enemies.len();
        self.heard.tele_was.resize(n, u32::MAX);
        let mut cues = Vec::new();
        for (i, en) in self.world.enemies.iter().enumerate() {
            let tele = en.telegraph();
            // 껍질 받기(0185)는 예고 모양이 없다 — 웅크리는 첫 틱에 돌 소리 하나.
            if en.shelled() && self.heard.tele_was[i] != en.atk_count {
                self.heard.tele_was[i] = en.atk_count;
                cues.push(Id::Shell);
            }
            // 공격 번호로 센다(0128): 연속 공격의 다음 타·페인트로 바뀐 공격도 제 소리를 낸다.
            let fresh = tele.is_some() && self.heard.tele_was[i] != en.atk_count;
            if let (Some((_, shape)), true) = (tele, fresh) {
                cues.push(match shape {
                    crate::enemy::TeleShape::Disc { .. } => Id::TeleDisk,
                    crate::enemy::TeleShape::Sector { .. } => Id::TeleFan,
                    crate::enemy::TeleShape::Lane { .. } => Id::TeleLane,
                    // 줄지은 원(0133 뿌리 기둥)도 피할 것 — 고리와 같은 소리.
                    crate::enemy::TeleShape::Ring { .. } | crate::enemy::TeleShape::Row { .. } => {
                        Id::TeleRing
                    }
                });
            }
            if tele.is_some() {
                self.heard.tele_was[i] = en.atk_count;
            }
        }
        for id in cues {
            self.snd(id);
        }
    }

    /// 발소리(0319 — 프레임마다, 그린 뒤): 렌더의 걸음 시계가 발을 딛었으면 지역 바닥의 소리 하나(`sfx::STEP_GAP` 안에는 한 번).
    pub(super) fn footsteps(&mut self) {
        if self.renderer.take_footfalls() > 0 {
            if let Some(id) = self.step_sound() {
                self.snd(id);
            }
        }
    }

    /// 지금 발밑의 발소리(0319): 지역의 바닥(`StageDef::steps`) — 물 칸(찰박 `Wade`가 따로 난다) · 떠 있는 동안은 없다.
    fn step_sound(&self) -> Option<crate::sfx::Id> {
        let p = self.world.player.pos;
        let (wet, floor) = match &self.world.ground {
            Some(g) => (g.wet(p), g.height(p)),
            None => (false, 0.0),
        };
        (!wet && p.y - floor <= 0.05).then_some(self.run.def.steps)
    }

    pub(super) fn dev_sandbox(&self) -> bool {
        #[cfg(feature = "dev")]
        {
            self.scene() == Scene::Sandbox
        }
        #[cfg(not(feature = "dev"))]
        {
            false
        }
    }

    /// 개발 줄(기본 글꼴, 영어 — 개발 전용 화면은 예외, 첫 게임 0013): 측정·시나리오.
    pub(super) fn draw_dev(&self, f: &Frame) {
        let p = &self.perf;
        let mode = match self.cam.mode {
            Mode::Quarter => "QUARTER",
            Mode::Lock => "LOCK-ON",
            Mode::Free => "FREE",
        };
        let y = f.oy + f.h - 40.0;
        #[cfg(feature = "dev")]
        if self.scene() == Scene::Sandbox {
            let e = scenario::entry(self.dev.sc);
            draw_text(
                format!(
                    "{} [{}]  checks: {}  (1-9 scenario, ESC title)",
                    e.name, mode, e.checks
                ),
                f.ox + 10.0,
                y - (9.0 * f.ui).max(16.0) * 2.0 - 16.0,
                16.0,
                GRAY,
            );
        }
        // 기기에서 읽히게(사장 2026-11-20 "성능줄은 작아서 잘 안 보임"): 크기는 UI 배율을 따르고(폰의 물리 화소에서 16px는 깨알),
        // 중요한 수(fps·frame·cpu)는 윗줄에 따로, 어두운 판 위에.
        let size = (9.0 * f.ui).max(16.0);
        let lines = [
            format!(
                "fps {}  frame {:.1}ms  cpu {:.1}ms (max {:.1})  q{}{}  late {:.0}",
                get_fps(),
                p.frame_avg_ms,
                p.cpu_avg_ms,
                p.cpu_max_ms,
                self.governor.level().step(),
                if self.governor.locked() { "!" } else { "" },
                self.governor.late(),
            ),
            format!(
                "{} {mode}{} cam {:.0}deg  batches {} (max {})  verts {} (+{} resident)",
                self.world.name,
                self.cam
                    .blending()
                    .map(|e| format!(" blend {e:.2}s"))
                    .unwrap_or_default(),
                self.cam.azimuth_deg(),
                p.draws,
                p.draws_max,
                self.renderer.vertices(),
                self.renderer.resident_vertices()
            ),
            // 프레임 재기(0292 — `meter`): 로직 · 월드 그리기 · 그 밖의 그리기, 프레임당 할당, 지난 그림을 다시 올린 몫.
            {
                let m = &self.meter.avg;
                format!(
                    "tick {:.2}  world {:.2}  ui {:.2}ms  alloc {:.0}/f ({:.0}KB)  reused {:.0}%  sway {:.1}ms (raw {:.1})",
                    m.tick,
                    m.world,
                    m.ui,
                    m.allocs,
                    m.alloc_kb,
                    m.reused * 100.0,
                    m.sway,
                    m.sway_raw
                )
            },
        ];
        let pad = size * 0.3;
        let w = lines
            .iter()
            .map(|l| measure_text(l, None, size as u16, 1.0).width)
            .fold(0.0, f32::max);
        let top = y - size * lines.len() as f32 - pad + size * 0.25;
        draw_rectangle(
            f.ox + 10.0 - pad,
            top,
            w + pad * 2.0,
            size * lines.len() as f32 + pad * 2.0,
            Color::new(0.0, 0.0, 0.0, 0.6),
        );
        for (i, l) in lines.iter().enumerate() {
            draw_text(
                l,
                f.ox + 10.0,
                top + pad + size * (i as f32 + 0.8),
                size,
                if i == 0 { YELLOW } else { LIGHTGRAY },
            );
        }
    }
}

/// 시선 `dir`(길이 1)을 같은 쪽을 본 채 `deg`도 숙인다(0306 — 숄더뷰가 겨누는 땅은 크로스헤어 조금 아래). 곧게 아래를 보면 그대로.
fn dip(dir: Vec3, deg: f32) -> Vec3 {
    use crate::det::Det;
    let down = Vec3::NEG_Y - dir * dir.dot(Vec3::NEG_Y);
    if down.length_squared() < 1e-6 {
        return dir;
    }
    let (s, c) = deg.to_radians().sin_cos_d();
    (dir * c + down.normalize() * s).normalize()
}

/// 손으로 하는 일의 몸짓 한 틱(0196 — 줍기 · 당기기 · 몸의 선행 0386 8절): 서서 가만히 있는 동안만 흐르고, 다 돌았거나 움직였으면
/// (걷기 · 치기 · 구르기 — 방랑자가 `Idle`이 아니거나 자리가 바뀌었다) 그친다.
fn gesture_step(g: Option<(&'static str, f32)>, still: bool) -> Option<(&'static str, f32)> {
    g.map(|(n, t)| (n, t + TICK_DT))
        .filter(|(n, t)| still && *t < crate::render::gesture_len(n))
}

#[cfg(test)]
mod tests {
    use super::super::cue::{cue, skill_kick, CueCtx};
    use super::*;

    /// 0386 8절: 몸의 선행(`reach`)은 가만히 서 있으면 제 길이(0.6초)만큼 흐르고 끝나며, 걷기 · 치기(가만히가 아니다)가 오면 그
    /// 틱에 끊긴다.
    #[test]
    fn the_reach_runs_its_length_while_still_and_input_cuts_it() {
        let len = crate::render::gesture_len("reach");
        assert!((len - 0.6).abs() < 1e-6);
        let mut g = Some(("reach", 0.0));
        let mut ticks = 0;
        while g.is_some() {
            g = gesture_step(g, true);
            ticks += 1;
            assert!(ticks < 100);
        }
        assert!(
            (ticks as f32 * TICK_DT - len).abs() <= TICK_DT * 1.01,
            "{ticks}"
        );
        let g = gesture_step(Some(("reach", 0.0)), true);
        assert!(g.is_some());
        assert_eq!(gesture_step(g, false), None, "움직이면 바로 끊긴다");
    }

    /// 0388 10.7: 몸의 반응(`bow_head`)도 같은 꼴 — 제 길이(0.8초)만큼 흐르고, 움직이면 그 틱에 끊긴다.
    #[test]
    fn the_bow_runs_its_length_while_still_and_input_cuts_it() {
        let len = crate::render::gesture_len("bow_head");
        assert!((len - 0.8).abs() < 1e-6);
        let mut g = Some(("bow_head", 0.0));
        let mut ticks = 0;
        while g.is_some() {
            g = gesture_step(g, true);
            ticks += 1;
            assert!(ticks < 100);
        }
        assert!(
            (ticks as f32 * TICK_DT - len).abs() <= TICK_DT * 1.01,
            "{ticks}"
        );
        let g = gesture_step(Some(("bow_head", 0.0)), true);
        assert_eq!(gesture_step(g, false), None, "움직이면 바로 끊긴다");
    }

    /// 0278 R12 → R15: 일부러 소리가 없는 사건(표본 그대로 — 갈래의 이름). 소리는 다른 길이 내거나(무기 바꾸기 = `on_weapon_swap`의
    /// 딸깍, 회피·예고 = 상태 변화) 이펙트·HUD만 쓰는 것 — `Cue::sound`가 `None`인 사건이 꼭 이것들이다.
    const SILENT: &[&str] = &[
        "LockOn",
        "LockOff",
        "LockLost",
        "Turn",
        "Bleed",
        "WeaponSwap",
        "RootSpike",
        // 화상이 타는 틱(초마다 — 떼에서 겹친다): 걸린 순간의 `Ail`이 잔불 소리를 낸다.
        "Burn",
        // 저주의 표가 새겨짐: 저주 새기기의 판정 `Skill`이 쇳소리를 낸다.
        "Hexed",
        // 뿌리 구멍(0381)의 고리가 적을 휘청이게 함: 고리가 나올 때의 `VentRise`가 소리를 낸다.
        "VentStagger",
        // 먼지 잔재의 먼지(0390 6절): 맞을 때 이니 맞는 소리에 묻힌다 — 보이는 것이 먼저다.
        "DustRise",
    ];

    /// 0278 R12 사건 덮개(소리): 모든 사건은 소리가 나거나 `SILENT`에 있다 — 그리고 `SILENT`의 것은 정말 소리가 없다.
    #[test]
    fn every_event_sounds_or_is_silent_on_purpose() {
        let cx = CueCtx {
            chain: 1,
            ..CueCtx::default()
        };
        let mut bad = Vec::new();
        for e in Event::samples() {
            let name = e.variant();
            let sound = cue(&e, &cx).sound;
            let silent = SILENT.contains(&name.as_str());
            if sound.is_some() == silent {
                bad.push(format!("{name}: sound {sound:?}, listed silent {silent}"));
            }
        }
        assert!(
            bad.is_empty(),
            "give these a sound or list them in SILENT:\n{}",
            bad.join("\n")
        );
        for n in SILENT {
            assert!(
                Event::samples().iter().any(|e| e.variant() == *n),
                "{n} is no event"
            );
        }
    }

    /// 0278 R14: 바닥에 놓는 스킬(불티 · 눈발 · 덫 · 화약 덫 · 시드는 그늘)과 되울림의 판정은 화면을 흔들지 않는다 — 이름 목록이던 때
    /// 화약 덫 · 시드는 그늘이 빠져 놓는 순간 흔들렸다.
    #[test]
    fn placing_skills_do_not_shake_the_screen() {
        use crate::skills::Id as Sk;
        for id in [
            Sk::Echo,
            Sk::Embers,
            Sk::Snow,
            Sk::Snare,
            Sk::Mine,
            Sk::Blight,
        ] {
            assert_eq!(skill_kick(id), 0.0, "{id:?}");
        }
        assert_eq!(skill_kick(Sk::Stitch), crate::tuning::SHAKE_HIT);
        for id in [Sk::Whirl, Sk::Quake, Sk::Hex, Sk::Flare] {
            assert_eq!(skill_kick(id), crate::tuning::SHAKE_PLUNGE, "{id:?}");
        }
    }
}
