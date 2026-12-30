//! 음악 · 환경음을 트는 쪽(0296): 읽기(들을 때 읽고 다 내려가면 놓는다) · 고리 셋의 교차(곡 · 환경음 · 화롯불) · 한 번 나는 짧은 곡.
//! 무엇이 들려야 하나는 `music::choose`가 정한다 — 여기는 그대로 한다.
//!
//! - **읽기**: 네이티브는 바이너리 안의 ogg(`Track::ogg`)를 통째로 푼다(1분 ≈ 21MB, 푸는 동안 멈칫 — KB `reference/macroquad/audio.md`).
//!   그래서 한 프레임에 하나만 풀기 시작하고, 문지기 곡은 지역에 들 때(화면이 어두울 때) 미리 읽어 쥔다(`Choice::warm`).
//!   웹은 `music/<이름>.mp3`를 따로 받아 브라우저가 뒤에서 푼다(게임은 돈다) — 서비스 워커가 받은 것만 캐시한다(`web/sw.js`).
//! - **교차**: 고리마다 크기 0..1이 목표로 고르게 간다(`Loops` — 순수, 시험이 있다). 아직 못 읽은 고리는 0에 머물고 읽히면 올라온다.
//! - **쉬는 프레임**(0292 · 0294): 프레임마다 엔진에 크기를 다시 보내지 않는다 — 바뀐 값만(`Player::send`). 할당도 없다.
//!   시간은 프레임의 dt라 10 · 30 fps로 내려가도 교차의 길이는 같다.
//! - 창이 숨으면(PC 최소화 — `screen::window_hidden`) 모두 내린다. Android는 엔진이 소리 장치를 멈추고, 웹은 `web/index.html`이
//!   숨은 탭의 오디오 컨텍스트를 재운다.
use super::{Choice, Kind, Track, ALL};
use crate::tuning::{
    AMB_DUCK, AMB_FADE, AMB_GAIN, AUDIO_DECODE_WAIT, FIRE_GAIN, MATE_WAIT, MUSIC_DUCK, MUSIC_FADE,
    MUSIC_GAIN, STING_HOLD, STING_WAIT, WATER_GAIN,
};
use macroquad::audio::{
    load_sound_from_bytes, play_sound, set_sound_volume, stop_sound, PlaySoundParams, Sound,
};
use macroquad::experimental::coroutines::{start_coroutine, stop_coroutine, Coroutine};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// 고리 하나의 크기를 바꾸며 엔진에 할 일.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    /// 처음부터 고리로 튼다(크기 0에서 — 이어서 올라온다).
    Start(Track),
    Stop(Track),
}

/// 고리가 틀 수 있게 됐나.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Load {
    /// 읽는 중이거나 아직 줄에 서지 않았다.
    Reading,
    Ready,
    /// 읽지 못했다 — 기다려도 오지 않는다.
    Failed,
}

/// 고리들의 크기(0..1) — 순수. 목표가 있는 고리는 올라가고, 없는 고리는 내려가 0에서 멈춘다.
#[derive(Default)]
pub struct Loops {
    v: Vec<(Track, f32)>,
    /// 짝이 읽히기를 기다린 초(기다리지 않는 프레임에 0으로).
    waited: f32,
}

impl Loops {
    /// 한 프레임. `targets` = (고리, 목표 크기), `load` = 다 읽었나, `step` = 고리의 한 프레임 몫(dt / 교차 시간).
    /// 내려가던 고리가 다시 불리면 그 자리에서 올라온다(처음부터 다시 틀지 않는다).
    /// `mate` = (곡, 짝): 곡이 시작하는 그 프레임에 짝도 소리 없이 시작해 같은 박으로 돈다(0406). 짝이 아직 안 읽혔으면 `MATE_WAIT`초까지
    /// 곡도 기다렸다 같이 시작하고, 넘기거나 못 읽었으면 곡만 튼다 — 그 싸움은 끝까지 그 곡이다(`play`). 짝으로 불리는 동안은 크기 0에서도
    /// 멈추지 않는다.
    pub fn step(
        &mut self,
        targets: &[(Track, f32)],
        mate: Option<(Track, Track)>,
        dt: f32,
        load: impl Fn(Track) -> Load,
        step: impl Fn(Track) -> f32,
        ops: &mut Vec<Op>,
    ) {
        let mut waiting = false;
        for &(t, want) in targets {
            if want <= 0.0 || load(t) != Load::Ready || self.holds(t) {
                continue;
            }
            let pair = mate.filter(|&(lead, _)| lead == t).map(|(_, m)| m);
            if pair.is_some_and(|m| load(m) == Load::Reading) && self.waited < MATE_WAIT {
                waiting = true;
                continue;
            }
            self.v.push((t, 0.0));
            ops.push(Op::Start(t));
            if let Some(m) = pair.filter(|&m| load(m) == Load::Ready && !self.holds(m)) {
                self.v.push((m, 0.0));
                ops.push(Op::Start(m));
            }
        }
        self.waited = if waiting { self.waited + dt } else { 0.0 };
        let paired = |t: Track| mate.is_some_and(|(_, m)| m == t);
        for (t, level) in self.v.iter_mut() {
            let want = targets
                .iter()
                .find(|(x, _)| x == t)
                .map_or(0.0, |(_, w)| w.clamp(0.0, 1.0));
            let s = step(*t);
            *level = if *level < want {
                (*level + s).min(want)
            } else {
                (*level - s).max(want)
            };
            if want <= 0.0 && *level <= 0.0 && !paired(*t) {
                ops.push(Op::Stop(*t));
            }
        }
        self.v.retain(|&(t, level)| {
            level > 0.0 || paired(t) || targets.iter().any(|&(x, w)| x == t && w > 0.0)
        });
    }

    /// 실제로 틀 곡(0406 보탬): 앞 단계의 곡(`lead`)이 아직 울리는데 `music`이 같이 돌고 있지 않으면 앞 단계의 곡을 그대로 잇는다 — 합창 판이
    /// 싸움 한가운데서 처음부터 시작하지 않는다. 같이 돌았거나 앞 단계 없이 시작한 싸움이면 고른 그대로다.
    pub fn play(&self, music: Option<Track>, lead: Option<Track>) -> Option<Track> {
        match (music, lead) {
            (Some(m), Some(l)) if self.holds(l) && !self.holds(m) => Some(l),
            _ => music,
        }
    }

    #[cfg(any(test, feature = "dev"))]
    pub fn level(&self, t: Track) -> f32 {
        self.v
            .iter()
            .find(|(x, _)| *x == t)
            .map_or(0.0, |(_, l)| *l)
    }

    pub fn holds(&self, t: Track) -> bool {
        self.v.iter().any(|(x, _)| *x == t)
    }
}

enum Slot {
    /// 읽는 중: 코루틴 · 파일을 다 받았나(웹) · 받은 뒤 푸는 데 쓴 초.
    Loading(Coroutine<Option<Sound>>, Arc<AtomicBool>, f32),
    Ready(Sound),
    /// 읽거나 풀 수 없었다 — 다시 찾지 않는다(콘솔에 한 번).
    Failed,
}

/// 설정의 크기 둘(0..1): 곡 · 짧은 곡은 "음악 크기", 환경음 · 화롯불은 "소리 크기".
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Volumes {
    pub music: f32,
    pub sound: f32,
}

#[derive(Default)]
pub struct Player {
    /// 읽는 중이거나 읽은 파일.
    bank: Vec<(Track, Slot)>,
    /// 읽기를 기다리는 것(네이티브는 한 프레임에 하나씩 푼다).
    queue: Vec<Track>,
    loops: Loops,
    /// 지난 프레임에 짝이 있는 자리였나(1단계 → 2단계의 신호를 한 번만 — `Choice::crossed`).
    paired: bool,
    ops: Vec<Op>,
    /// 엔진에 마지막으로 보낸 크기(바뀐 값만 다시 보낸다).
    sent: Vec<(Track, f32)>,
    /// 울리는 짧은 곡과 남은 초(다 울릴 때까지 놓지 않는다 — 놓으면 소리가 끊긴다).
    shots: Vec<(Track, f32)>,
    /// 아직 못 읽어 기다리는 짧은 곡(남은 초 — 넘기면 버린다, 때를 놓친 소리는 내지 않는다).
    pending: Option<(Track, f32)>,
    /// 낮춘 정도(곡 · 환경음, 1 = 그대로) · 숨은 창의 내림(1 = 그대로).
    duck: (f32, f32),
    hush: f32,
    /// 낸 짧은 곡의 수와 마지막 것(개발판의 알림).
    stings: u32,
    last_sting: Option<Track>,
    #[cfg(feature = "dev")]
    told: Option<Told>,
}

/// 개발판이 페이지에 알린 것(바뀔 때만 다시 알린다).
#[cfg(feature = "dev")]
type Told = (
    [Option<Track>; 4],
    [u8; 2],
    [bool; 2],
    u32,
    Option<Track>,
    u32,
    u32,
    u32,
    (u8, u8),
);

impl Player {
    pub fn new() -> Player {
        Player {
            duck: (1.0, 1.0),
            hush: 1.0,
            ..Player::default()
        }
    }

    fn slot(&self, t: Track) -> Option<&Slot> {
        self.bank.iter().find(|(x, _)| *x == t).map(|(_, s)| s)
    }

    fn sound(&self, t: Track) -> Option<&Sound> {
        match self.slot(t) {
            Some(Slot::Ready(s)) => Some(s),
            _ => None,
        }
    }

    /// 이 파일을 읽지 못했다(앱이 지역의 환경음 대신 합성 환경음을 튼다).
    pub fn failed(&self, t: Track) -> bool {
        matches!(self.slot(t), Some(Slot::Failed))
    }

    /// 아직 안 읽은 파일이면 읽을 줄에 세운다. 화로 곡은 한 번에 하나만 풀어 쥔다(0304 — 하나가 16~20MB): 다른 화로 곡이 읽히는
    /// 중이거나 쥐어져 있으면(앞 곡이 내려가는 동안) 기다린다 — 다 내려가 놓이면 다음 프레임에 읽는다.
    fn request(&mut self, t: Track) {
        if self.slot(t).is_some() || self.queue.contains(&t) {
            return;
        }
        if t.hearth().is_some()
            && (self.holds_hearth() || self.queue.iter().any(|q| q.hearth().is_some()))
        {
            return;
        }
        self.queue.push(t);
    }

    /// 풀린(또는 푸는 중인) 화로 곡이 있다 — 못 읽은 것은 쥔 것이 없으니 세지 않는다.
    fn holds_hearth(&self) -> bool {
        self.bank
            .iter()
            .any(|(t, s)| t.hearth().is_some() && !matches!(s, Slot::Failed))
    }

    /// 읽기 시작한다. 웹은 받는 동안 게임이 도니 줄에 선 것을 모두, 네이티브는 그 프레임에 통째로 푸니 하나만.
    fn start_loads(&mut self) {
        let n = if cfg!(target_arch = "wasm32") {
            self.queue.len()
        } else {
            self.queue.len().min(1)
        };
        for t in self.queue.drain(..n) {
            let fetched = Arc::new(AtomicBool::new(false));
            let flag = fetched.clone();
            let co = start_coroutine(async move {
                #[cfg(target_arch = "wasm32")]
                let sound = {
                    let path = format!("music/{}.mp3", t.file());
                    match macroquad::file::load_file(&path).await {
                        Ok(bytes) => {
                            flag.store(true, Ordering::Relaxed);
                            load_sound_from_bytes(&bytes).await.ok()
                        }
                        Err(e) => {
                            macroquad::logging::warn!("music {path}: {e}");
                            None
                        }
                    }
                };
                #[cfg(not(target_arch = "wasm32"))]
                let sound = {
                    flag.store(true, Ordering::Relaxed);
                    load_sound_from_bytes(t.ogg()).await.ok()
                };
                sound
            });
            self.bank.push((t, Slot::Loading(co, fetched, 0.0)));
        }
    }

    /// 읽기가 끝난 것을 거둔다. 웹에서 브라우저가 풀지 못한 파일은 끝내 "다 읽음"이 되지 않는다(번들은 콘솔에만 적는다) —
    /// 받은 뒤 `AUDIO_DECODE_WAIT`초를 넘기면 못 읽은 것으로 친다.
    fn poll_loads(&mut self, dt: f32) {
        for (t, slot) in self.bank.iter_mut() {
            let Slot::Loading(co, fetched, wait) = slot else {
                continue;
            };
            if co.is_done() {
                *slot = match co.retrieve().flatten() {
                    Some(s) => Slot::Ready(s),
                    None => Slot::Failed,
                };
                continue;
            }
            if fetched.load(Ordering::Relaxed) {
                *wait += dt;
                if *wait > AUDIO_DECODE_WAIT {
                    macroquad::logging::warn!("music {}: decode timed out", t.file());
                    if let Slot::Loading(co, ..) = std::mem::replace(slot, Slot::Failed) {
                        stop_coroutine(co);
                    }
                }
            }
        }
    }

    /// 한 번 나는 짧은 곡. 읽혀 있으면 이 프레임에, 아니면 `STING_WAIT`초까지 기다렸다 낸다.
    pub fn sting(&mut self, t: Track) {
        debug_assert_eq!(t.kind(), Kind::Sting);
        self.request(t);
        self.pending = Some((t, STING_WAIT));
    }

    /// 엔진에 크기를 보낸다 — 지난 값과 다를 때만.
    fn send(&mut self, t: Track, v: f32) {
        let v = (v * 1000.0).round() / 1000.0;
        match self.sent.iter_mut().find(|(x, _)| *x == t) {
            Some((_, last)) if *last == v => return,
            Some((_, last)) => *last = v,
            None => self.sent.push((t, v)),
        }
        if let Some(s) = self.sound(t) {
            set_sound_volume(s, v);
        }
    }

    /// 한 프레임: 들려야 할 것(`music::choose`의 답) · 설정의 크기 · 창이 숨었나.
    pub fn update(&mut self, c: &Choice, vol: Volumes, hidden: bool, dt: f32) {
        // 읽을 것: 지금 들릴 것이 먼저, 짝과 미리 쥘 것이 그 뒤.
        for t in [c.music, c.ambience].into_iter().flatten() {
            self.request(t);
        }
        if c.fire > 0.0 {
            self.request(Track::Fire);
        }
        if c.water > 0.0 {
            self.request(Track::Water);
        }
        for t in c.held() {
            self.request(t);
        }
        if let Some(t) = c.crossed(std::mem::replace(&mut self.paired, c.mate.is_some())) {
            self.sting(t);
        }
        self.start_loads();
        self.poll_loads(dt);

        // 고리 넷의 목표.
        let mut targets = [(Track::Fire, 0.0); 4];
        let mut n = 0;
        let music = self.loops.play(c.music, c.lead);
        for t in [music, c.ambience].into_iter().flatten() {
            targets[n] = (t, 1.0);
            n += 1;
        }
        for t in [(Track::Fire, c.fire), (Track::Water, c.water)] {
            targets[n] = t;
            n += 1;
        }
        let mut ops = std::mem::take(&mut self.ops);
        ops.clear();
        let bank = &self.bank;
        self.loops.step(
            &targets[..n],
            music.zip(c.mate),
            dt,
            |t| match bank.iter().find(|(x, _)| *x == t) {
                Some((_, Slot::Ready(_))) => Load::Ready,
                Some((_, Slot::Failed)) => Load::Failed,
                Some((_, Slot::Loading(..))) | None => Load::Reading,
            },
            |t| match t.kind() {
                Kind::Music | Kind::Sting => dt / MUSIC_FADE,
                Kind::Ambience => dt / AMB_FADE,
            },
            &mut ops,
        );
        for op in &ops {
            match *op {
                Op::Start(t) => {
                    if let Some(s) = self.sound(t) {
                        play_sound(
                            s,
                            PlaySoundParams {
                                looped: true,
                                volume: 0.0,
                            },
                        );
                    }
                    self.sent.retain(|(x, _)| *x != t);
                    self.sent.push((t, 0.0));
                }
                Op::Stop(t) => {
                    if let Some(s) = self.sound(t) {
                        stop_sound(s);
                    }
                    self.sent.retain(|(x, _)| *x != t);
                }
            }
        }
        self.ops = ops;

        // 낮추기 · 숨은 창: 부드럽게 따라간다.
        let k = (dt * 6.0).min(1.0);
        let ease = |now: &mut f32, want: f32| {
            *now += (want - *now) * k;
            if (*now - want).abs() < 0.002 {
                *now = want;
            }
        };
        ease(
            &mut self.duck.0,
            if c.duck_music { MUSIC_DUCK } else { 1.0 },
        );
        ease(
            &mut self.duck.1,
            if c.duck_ambience { AMB_DUCK } else { 1.0 },
        );
        ease(&mut self.hush, if hidden { 0.0 } else { 1.0 });
        let music = MUSIC_GAIN * vol.music * self.hush;
        let sound = vol.sound * self.hush;
        for i in 0..self.loops.v.len() {
            let (t, level) = self.loops.v[i];
            let gain = match t {
                // 화롯불은 낮추지 않는다(화로 창이 열려 있을 때 가득 들려야 한다).
                Track::Fire => FIRE_GAIN * sound,
                Track::Water => WATER_GAIN * sound * self.duck.1,
                _ => match t.kind() {
                    Kind::Music | Kind::Sting => music * self.duck.0,
                    Kind::Ambience => AMB_GAIN * sound * self.duck.1,
                },
            };
            self.send(t, gain * level);
        }

        // 짧은 곡: 읽혔으면 낸다.
        if let Some((t, left)) = self.pending {
            if let Some(s) = self.sound(t) {
                if music > 0.0 {
                    play_sound(
                        s,
                        PlaySoundParams {
                            looped: false,
                            volume: music,
                        },
                    );
                }
                self.shots.retain(|(x, _)| *x != t);
                self.shots.push((t, STING_HOLD));
                self.stings += 1;
                self.last_sting = Some(t);
                self.pending = None;
            } else if left <= dt || self.failed(t) {
                self.pending = None;
            } else {
                self.pending = Some((t, left - dt));
            }
        }
        for (_, left) in self.shots.iter_mut() {
            *left -= dt;
        }
        self.shots.retain(|(_, left)| *left > 0.0);

        // 놓는다(`Sound`를 버리면 푼 데이터도 지워진다): 울리지도, 곧 필요하지도 않은 것. 읽는 중 · 못 읽은 것은 그대로 둔다.
        let (loops, shots, pending) = (&self.loops, &self.shots, self.pending);
        self.bank.retain(|(t, s)| {
            !matches!(s, Slot::Ready(_))
                || loops.holds(*t)
                || shots.iter().any(|(x, _)| x == t)
                || pending.is_some_and(|(x, _)| x == *t)
                || c.held().any(|x| x == *t)
        });
    }

    /// 개발판: 지금 들리는 것을 JSON 한 줄로 — 지난번과 다를 때만(`screen::report_audio` → `window.knellAudio`, `tools/test/audio.js`).
    /// `music` · `ambience` = 읽혀서 울리는 것, `want` · `want_ambience` = 규칙이 고른 것, `vol` = 설정의 [음악 크기, 소리 크기](0..1),
    /// `paired` = 짝(뒤쪽 문지기의 합창 판)이 소리 없이 같이 돈다.
    #[cfg(feature = "dev")]
    pub fn status(&mut self, c: &Choice, vol: Volumes) -> Option<String> {
        let bits = |f: &dyn Fn(Track) -> bool| -> u32 {
            ALL.iter()
                .enumerate()
                .filter(|(_, t)| f(**t))
                .fold(0, |m, (i, _)| m | 1 << i)
        };
        let up = |t: Option<Track>| t.filter(|t| self.loops.level(*t) > 0.0);
        let music = self.loops.play(c.music, c.lead);
        let paired = c.mate.is_some_and(|m| self.loops.holds(m));
        let fire = (self.loops.level(Track::Fire) * 10.0).round() as u8;
        let water = (self.loops.level(Track::Water) * 10.0).round() as u8;
        let ready = bits(&|t| matches!(self.slot(t), Some(Slot::Ready(_))));
        let loading = bits(&|t| matches!(self.slot(t), Some(Slot::Loading(..))));
        let failed = bits(&|t| self.failed(t));
        let now: Told = (
            [c.music, up(music), c.ambience, up(c.ambience)],
            [fire, water],
            [c.synth, paired],
            self.stings,
            self.last_sting,
            ready,
            loading,
            failed,
            (
                (vol.music * 10.0).round() as u8,
                (vol.sound * 10.0).round() as u8,
            ),
        );
        if self.told == Some(now) {
            return None;
        }
        self.told = Some(now);
        let name = |t: Option<Track>| t.map_or("null".to_string(), |t| format!("\"{}\"", t.file()));
        let list = |m: u32| {
            ALL.iter()
                .enumerate()
                .filter(|(i, _)| m >> i & 1 == 1)
                .map(|(_, t)| format!("\"{}\"", t.file()))
                .collect::<Vec<_>>()
                .join(",")
        };
        Some(format!(
            "{{\"want\":{},\"music\":{},\"want_ambience\":{},\"ambience\":{},\"fire\":{:.1},\"water\":{:.1},\"synth\":{},\"paired\":{},\"stings\":{},\"sting\":{},\"vol\":[{:.1},{:.1}],\"ready\":[{}],\"loading\":[{}],\"failed\":[{}]}}",
            name(now.0[0]),
            name(now.0[1]),
            name(now.0[2]),
            name(now.0[3]),
            fire as f32 / 10.0,
            water as f32 / 10.0,
            c.synth,
            paired,
            self.stings,
            name(self.last_sting),
            now.8 .0 as f32 / 10.0,
            now.8 .1 as f32 / 10.0,
            list(ready),
            list(loading),
            list(failed),
        ))
    }
}

// 파일 표의 수가 알림의 비트 칸(u32)에 든다.
const _: () = assert!(ALL.len() <= 32);

#[cfg(test)]
mod tests {
    use super::*;

    fn run(l: &mut Loops, targets: &[(Track, f32)], ready: &[Track], frames: usize) -> Vec<Op> {
        let mut all = Vec::new();
        for _ in 0..frames {
            l.step(targets, None, DT, load(ready), |_| 0.25, &mut all);
        }
        all
    }

    /// 시험의 한 프레임(초) — 0.5라 `MATE_WAIT`가 네 프레임이다.
    const DT: f32 = 0.5;

    fn load(ready: &[Track]) -> impl Fn(Track) -> Load + '_ {
        |t| {
            if ready.contains(&t) {
                Load::Ready
            } else {
                Load::Reading
            }
        }
    }

    #[test]
    fn a_loop_fades_in_and_the_old_one_fades_out_then_stops_once() {
        let mut l = Loops::default();
        let ready = [Track::GateOne, Track::GateTwo];
        let ops = run(&mut l, &[(Track::GateOne, 1.0)], &ready, 4);
        assert_eq!(ops, [Op::Start(Track::GateOne)]);
        assert_eq!(l.level(Track::GateOne), 1.0);
        // 2단계: 새 곡이 오르는 동안 옛 곡이 내려간다 — 둘이 겹친다.
        let ops = run(&mut l, &[(Track::GateTwo, 1.0)], &ready, 2);
        assert_eq!(ops, [Op::Start(Track::GateTwo)]);
        assert_eq!(
            (l.level(Track::GateOne), l.level(Track::GateTwo)),
            (0.5, 0.5)
        );
        let ops = run(&mut l, &[(Track::GateTwo, 1.0)], &ready, 6);
        assert_eq!(ops, [Op::Stop(Track::GateOne)], "다 내려가면 한 번 멈춘다");
        assert!(!l.holds(Track::GateOne));
        assert_eq!(l.level(Track::GateTwo), 1.0);
    }

    /// 0406: 합창 있는 판은 1단계 곡과 같은 프레임에 소리 없이 시작해, 2단계에서 다시 틀지 않고 오르기만 한다. 두 크기의 합은 늘 1 —
    /// 같은 연주라 바뀌는 동안 작아지지도 커지지도 않는다.
    #[test]
    fn the_mate_starts_with_the_piece_and_only_rises_later() {
        let (one, two) = (Track::DeepOne, Track::DeepTwo);
        let ready = [one, two];
        let mut l = Loops::default();
        let mut ops = Vec::new();
        let mut go = |l: &mut Loops, t: Track, mate, ready: &[Track], n: usize| {
            ops.clear();
            for _ in 0..n {
                l.step(&[(t, 1.0)], mate, DT, load(ready), |_| 0.25, &mut ops);
            }
            ops.clone()
        };
        let first = go(&mut l, one, Some((one, two)), &ready, 20);
        assert_eq!(first, [Op::Start(one), Op::Start(two)]);
        assert_eq!((l.level(one), l.level(two)), (1.0, 0.0));
        assert!(l.holds(two), "소리가 없어도 돈다");
        for _ in 0..3 {
            assert!(
                go(&mut l, two, None, &ready, 1).is_empty(),
                "다시 틀지 않는다"
            );
            assert_eq!(l.level(one) + l.level(two), 1.0);
        }
        assert_eq!(go(&mut l, two, None, &ready, 3), [Op::Stop(one)]);
        assert_eq!(l.level(two), 1.0);
        // 1단계에서 싸움이 끝나면 둘 다 멈춘다.
        let mut l = Loops::default();
        go(&mut l, one, Some((one, two)), &ready, 4);
        let mut end = Vec::new();
        for _ in 0..6 {
            l.step(&[], None, DT, |_| Load::Ready, |_| 0.25, &mut end);
        }
        assert_eq!(end, [Op::Stop(two), Op::Stop(one)]);
    }

    /// 0406 보탬: 짝이 늦으면 `MATE_WAIT`초까지 곡도 기다렸다 같이 시작한다. 넘기거나 못 읽었으면 곡만 틀고, 그 싸움은 2단계에도 그 곡이다 —
    /// 합창 판이 싸움 한가운데서 처음부터 시작하지 않는다.
    #[test]
    fn a_late_mate_is_waited_for_and_never_starts_alone_mid_fight() {
        let (one, two) = (Track::DeepOne, Track::DeepTwo);
        let mate = Some((one, two));
        let frames = |l: &mut Loops, load: &dyn Fn(Track) -> Load, n: usize| {
            let mut ops = Vec::new();
            for _ in 0..n {
                l.step(&[(one, 1.0)], mate, DT, load, |_| 0.25, &mut ops);
            }
            ops
        };
        let (lead_only, pair) = ([one], [one, two]);
        let (late, both) = (load(&lead_only), load(&pair));
        let wait = (MATE_WAIT / DT) as usize;
        // 기다리는 사이에 읽혔다: 같은 프레임에 둘이 시작한다.
        let mut l = Loops::default();
        assert_eq!(frames(&mut l, &late, wait), []);
        assert_eq!(frames(&mut l, &both, 1), [Op::Start(one), Op::Start(two)]);
        assert_eq!(l.play(Some(two), Some(one)), Some(two));
        // 끝내 안 읽혔다: 곡만. 뒤늦게 읽혀도 2단계에 그 곡을 잇는다.
        let mut l = Loops::default();
        assert_eq!(frames(&mut l, &late, wait + 1), [Op::Start(one)]);
        assert_eq!(frames(&mut l, &both, 4), []);
        assert_eq!(l.play(Some(two), Some(one)), Some(one));
        // 못 읽은 것은 기다리지 않는다.
        let mut l = Loops::default();
        let failed = |t: Track| if t == one { Load::Ready } else { Load::Failed };
        assert_eq!(frames(&mut l, &failed, 1), [Op::Start(one)]);
        // 앞 단계 없이 2단계부터 시작한 판은 고른 그대로.
        assert_eq!(Loops::default().play(Some(two), Some(one)), Some(two));
        assert_eq!(l.play(None, None), None);
    }

    #[test]
    fn a_loop_that_is_not_read_yet_waits_and_comes_up_when_it_is() {
        let mut l = Loops::default();
        assert!(run(&mut l, &[(Track::Title, 1.0)], &[], 5).is_empty());
        assert_eq!(l.level(Track::Title), 0.0);
        let ops = run(&mut l, &[(Track::Title, 1.0)], &[Track::Title], 1);
        assert_eq!(ops, [Op::Start(Track::Title)]);
        assert_eq!(l.level(Track::Title), 0.25);
    }

    #[test]
    fn a_loop_called_back_while_fading_resumes_where_it_was() {
        let mut l = Loops::default();
        let ready = [Track::AmbForest, Track::AmbSanctuary];
        run(&mut l, &[(Track::AmbForest, 1.0)], &ready, 4);
        run(&mut l, &[(Track::AmbSanctuary, 1.0)], &ready, 1);
        assert_eq!(l.level(Track::AmbForest), 0.75);
        let ops = run(&mut l, &[(Track::AmbForest, 1.0)], &ready, 1);
        // 잠깐 올랐던 고리는 내려가 멈추고, 내려가던 고리는 다시 틀지 않는다.
        assert_eq!(ops, [Op::Stop(Track::AmbSanctuary)]);
        assert_eq!(l.level(Track::AmbForest), 1.0);
    }

    #[test]
    fn the_fire_follows_its_closeness_and_stops_when_far() {
        let mut l = Loops::default();
        let ready = [Track::Fire];
        assert!(run(&mut l, &[(Track::Fire, 0.0)], &ready, 3).is_empty());
        let ops = run(&mut l, &[(Track::Fire, 0.5)], &ready, 4);
        assert_eq!(ops, [Op::Start(Track::Fire)]);
        assert_eq!(l.level(Track::Fire), 0.5, "목표를 넘지 않는다");
        run(&mut l, &[(Track::Fire, 1.0)], &ready, 1);
        assert_eq!(l.level(Track::Fire), 0.75);
        let ops = run(&mut l, &[(Track::Fire, 0.0)], &ready, 5);
        assert_eq!(ops, [Op::Stop(Track::Fire)]);
        assert!(!l.holds(Track::Fire));
    }

    #[test]
    fn frame_rate_does_not_change_how_long_a_fade_takes() {
        // 60 fps와 10 fps(쉬는 창 0294): 같은 1초 뒤에 같은 크기.
        for fps in [60usize, 30, 10] {
            let mut l = Loops::default();
            let mut ops = Vec::new();
            for _ in 0..fps {
                l.step(
                    &[(Track::Title, 1.0)],
                    None,
                    1.0 / fps as f32,
                    |_| Load::Ready,
                    |_| 1.0 / fps as f32 / 2.0,
                    &mut ops,
                );
            }
            assert!((l.level(Track::Title) - 0.5).abs() < 1e-3, "{fps} fps");
        }
    }
}
