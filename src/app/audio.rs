//! 음악 · 환경음의 앱 쪽(0296): 장면 · 판 · 월드에서 "지금 어디에 있고 무슨 일이 있나"를 한 번 모아(`App::listen`) 순수한 규칙
//! (`music::choose`)에 묻고, 답을 그대로 튼다(`music::player`). 월드는 소리를 모른다 — 사건을 새로 만들지 않고 상태를 읽는다.
use super::{flow::Host, interlude::Interlude, App, Scene};
use crate::music::{self, Gate, Listen, Moment, Place};
use crate::tuning::{FIRE_FULL, FIRE_REACH, MAX_FRAME_DT, WATER_FULL, WATER_REACH};

impl App {
    /// 개발 아레나(놀이터 · 시나리오) 위인가.
    fn on_arena(&self) -> bool {
        #[cfg(feature = "dev")]
        return self.stack.any(|s| s == Scene::Sandbox);
        #[cfg(not(feature = "dev"))]
        false
    }

    /// 화로 창(화로가 연 탭 어느 것이든)이 열려 있다.
    fn hearth_open(&self) -> bool {
        self.stack
            .any(|s| super::flow::tab_of(s).is_some_and(|(h, _)| h == Host::Hearth))
    }

    /// 곡을 고를 때 보는 것(0296). 화로 곡은 이 프레임의 차례(`audio_frame`이 먼저 `Rotation::visit`).
    pub(super) fn listen(&self) -> Listen {
        let on_run = self
            .stack
            .any(|s| matches!(s, Scene::Play | Scene::Ending { .. } | Scene::Result { .. }));
        // 크레딧(0392 걸음 7)은 어디서 열었든 제 곡 하나다(`music::choose`).
        let place = if matches!(self.scene(), Scene::Credits { .. }) {
            Place::Credits
        } else if self.on_arena() {
            Place::Arena
        } else if on_run {
            Place::Region(self.run.def.ambience)
        } else {
            Place::Title
        };
        let gate = match place {
            Place::Title | Place::Credits => Gate::Away,
            // 아레나: 깨어 있는 문지기가 있으면 그 단계의 곡.
            Place::Arena => self
                .world
                .enemies
                .iter()
                .find(|e| e.boss && !e.field && e.alive() && e.active())
                .map_or(Gate::Away, |b| if b.roused { Gate::Two } else { Gate::One }),
            Place::Region(_) => {
                let roused = self
                    .run
                    .boss
                    .and_then(|i| self.world.enemies.get(i))
                    .is_some_and(|b| b.roused);
                music::gate(
                    self.run.phase,
                    !self.run.def.prologue,
                    roused,
                    !cfg!(target_arch = "wasm32"),
                )
            }
        };
        // 문지기 싸움의 곡 묶음: 지역의 것, 아레나는 그 문지기의 지역 것(0406).
        let fight = match place {
            Place::Arena => self
                .world
                .enemies
                .iter()
                .find(|e| e.boss && !e.field && e.alive())
                .and_then(|b| {
                    let home = crate::stage::STAGES.iter().find(|d| d.boss.1 == b.kind);
                    home.map(|d| d.fight)
                })
                .unwrap_or(music::Fight::Old),
            Place::Title | Place::Credits | Place::Region(_) => self.run.def.fight,
        };
        // 필드 보스(0406): 일어서는 순간부터 쓰러지거나 제 터로 돌아설 때까지 싸움이다 — 물속 · 땅속 · 공중에 있는 동안도. 기억의 자리의
        // 문지기(0392)는 필드 보스가 아니다 — 곡 없이 그대로.
        let field = match place {
            Place::Title | Place::Credits => music::Field::Away,
            Place::Arena | Place::Region(_) => self
                .world
                .enemies
                .iter()
                .find(|e| e.boss && e.field && e.memory.is_none() && e.alive())
                .map_or(music::Field::Away, |b| {
                    if b.lying() || b.retreating() {
                        music::Field::Near
                    } else {
                        music::Field::On
                    }
                }),
        };
        // 불 붙은 화로까지의 거리(꺼진 화로 0171은 타지 않는다).
        let me = self.world.player.pos;
        let cold = self.run.level.cold;
        let fire = self
            .run
            .rests
            .iter()
            .filter(|r| cold.is_none_or(|c| c.distance(**r) >= 0.1))
            .map(|r| music::near(r.distance(me), FIRE_FULL, FIRE_REACH))
            .fold(0.0, f32::max);
        // 물이 닿은 가장 가까운 칸까지(0390 6절).
        let water = self
            .world
            .nearest_water(me)
            .map_or(0.0, |d| music::near(d, WATER_FULL, WATER_REACH));
        Listen {
            place,
            hearth: self.heard.hearths.now(),
            hearths: !self.run.rests.is_empty(),
            fire,
            channels: !self.world.sluices.list.is_empty(),
            water,
            gate,
            fight,
            field,
            fallen: matches!(self.interlude, Some(Interlude::Fall(_))),
            falls: self.heard.falls,
            menu: self.scene().is_menu(),
        }
    }

    /// 한 프레임의 음악 · 환경음. 첫 프레임은 건너뛴다 — 타이틀이 먼저 그려진 뒤에 곡을 읽는다(네이티브는 푸는 동안 멈칫한다).
    pub(super) fn audio_frame(&mut self) {
        if !std::mem::replace(&mut self.heard.begun, true) {
            return;
        }
        let dt = macroquad::time::get_frame_time().min(MAX_FRAME_DT);
        // 화로 곡(0304): 화로 창이 열리는 순간 다음 곡으로 — 열려 있는 동안은 그대로.
        let open = self.hearth_open();
        self.heard.hearths.visit(open);
        let listen = self.listen();
        for m in std::mem::take(&mut self.heard.moments)
            .into_iter()
            .flatten()
        {
            let nth = match m {
                Moment::Fall => {
                    self.heard.falls += 1;
                    self.heard.falls - 1
                }
                Moment::GateDown | Moment::Won => 0,
            };
            self.music.sting(music::sting(m, nth));
        }
        let choice = music::choose(&listen);
        let vol = music::player::Volumes {
            music: self.opts.music as f32 / 10.0,
            sound: self.opts.volume as f32 / 10.0,
        };
        self.music
            .update(&choice, vol, crate::screen::window_hidden(), dt);
        // 합성 환경음(바람 + 먼 종): 지역이 아닌 싸움터, 그리고 지역의 고리를 읽지 못했을 때의 대신.
        let synth = choice.synth || choice.ambience.is_some_and(|t| self.music.failed(t));
        if let Some(s) = &self.sfx {
            s.ambience(synth);
        }
        #[cfg(feature = "dev")]
        if let Some(json) = self.music.status(&choice, vol) {
            crate::screen::report_audio(&json);
        }
    }

    /// 이 틱에 난 한 번의 순간(쓰러짐 · 문지기 쓰러짐 · 핵을 쥠)을 적어 둔다 — 프레임이 짧은 곡을 낸다.
    pub(super) fn moment(&mut self, m: Moment) {
        if let Some(slot) = self.heard.moments.iter_mut().find(|s| s.is_none()) {
            *slot = Some(m);
        }
    }
}
