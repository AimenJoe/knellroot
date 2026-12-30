//! 월드 사건 → 앱의 반응(0278 R15): 사건 하나가 내는 소리 · 화면 흔들림 · 카메라 킥 · 타격 줌 · 카메라의 일을 한 표에서.
//!
//! 예전에는 같은 `Event`를 `world_sounds`(소리)와 `step_world`의 match 셋(흔들림 · 킥 · 줌)이 따로 보았고, 셋은 `_ =>`로 끝나
//! 새 사건이 빠져도 조용했다. 여기의 `cue`는 **와일드카드 없는 match 하나** — 새 `Event`는 이 함수에서 컴파일이 깨지고, 그
//! 갈래에서 네 가지를 함께 정한다. 순수하다(월드 · 카메라 · 소리 장치를 모른다 — 시험이 그대로 부른다). 스킬마다의 소리 · 흔들림은
//! 정체성이라(0278 2.3) 갈래 안의 스킬별 match로 둔다. 이펙트(`fx`의 묶음 넷)와 튜토리얼의 셈은 따로다.
use macroquad::prelude::Vec3;

use crate::sfx::Id;
use crate::skills::Id as Sk;
use crate::status::Kind;
use crate::tuning::{
    KICK_BLOW_DEG, KICK_HIT_DEG, KICK_HURT_DEG, KICK_SMASH_DEG, PLATE_HEARD, ROOT_HEARD,
    SEAM_HEARD, SHAKE_CHARGED, SHAKE_CRIT, SHAKE_DOWN, SHAKE_HIT, SHAKE_HURT, SHAKE_PARRY,
    SHAKE_PLUNGE, SHAKE_ROUSE, SHAKE_SLAM, SHAKE_SMASH, SHAKE_TURN, SLUICE_HEARD, VENT_HEARD,
    ZOOM_CRIT, ZOOM_PARRY, ZOOM_PERFECT, ZOOM_SMASH,
};
use crate::weapons::{Class, Look};
use crate::world::Event;

/// 수레 · 적의 큰 타가 화면을 흔드는 거리(m) — 멀리 있는 것이 화면을 흔들지 않게.
const NEAR_SHAKE: f32 = 14.0;
/// 수레 소리가 들리는 거리(m) — 멀리서 내내 울리지 않게.
const NEAR_SOUND: f32 = 18.0;
/// 적의 타가 둔한 '둥' · 작은 킥을 내는 거리(m, 0357) — 곁에서 친 것만(떼 전체가 울리지 않게).
const NEAR_BLOW: f32 = 6.0;

/// 사건 하나에 앱이 하는 일. 흔들림 · 킥 · 줌은 설정(흔들림)과 랩 `feel.zoom`을 곱하기 **전**의 값.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Cue {
    /// 낼 소리(`None` = 일부러 조용 — 시험의 `SILENT`가 이름을 댄다).
    pub sound: Option<Id>,
    /// 화면 흔들림(trauma에 더한다).
    pub shake: f32,
    /// 카메라 킥(2026-11-06): 그 자리 쪽으로 몇 도 찼다 돌아온다 — (자리, 도).
    pub punch: Option<(Vec3, f32)>,
    /// 타격 줌(0145 `Camera::punch_in`의 몫).
    pub zoom: f32,
    /// 카메라가 할 일(땅 돌리기 · 락온을 잃음).
    pub camera: Option<CamDo>,
}

/// 사건이 카메라에 시키는 일.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CamDo {
    /// 땅 돌리기(0012): 90° 칸 수만큼 돈다.
    Turn(i32),
    /// 락온 대상을 잃었다(0181): 풀린 뒤 자유 숄더뷰에 머문다.
    LoseLock,
}

/// `cue`가 사건 밖에서 읽는 것 — 예전 match들이 읽던 것만.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct CueCtx {
    /// 박자 타의 이음(1부터 — 잇달으면 종이 오른다).
    pub chain: u32,
    /// 방랑자 자리(가까울 때만 흔들고 들리는 것).
    pub player: Vec3,
    /// 방랑자 속도(맞음의 킥은 밀려난 쪽으로).
    pub player_vel: Vec3,
    /// 버팀이 셋을 다 받아냈다(그 터뜨림은 큰 순간 — 줌).
    pub brace_full: bool,
    /// 든 무기의 날(0303 — 맞힘 소리를 가른다).
    pub edge: Edge,
    /// 든 무기의 무게(0317 — 휘두름 소리를 가른다).
    pub heft: Heft,
    /// 깨진 종지기가 싸움에 있다(0318 — 문지기의 큰 타가 깨진 종 소리를 낸다). 사건에 종류가 없어(월드 · 트레이스를 바꾸지 않으려고)
    /// 앱이 적 목록에서 채운다.
    pub bellkeeper: bool,
}

/// 든 무기가 무엇으로 치나(0303): 맞힘 소리가 갈린다 — 날붙이는 베는 소리, 활 · 쇠뇌는 박히는 화살, 그 밖(둔기 · 지팡이 · 완드 · 맨손)은
/// 뭉툭한 맞힘(0317 — 주먹 · 탁, 그 전에는 옛 맞힘).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Edge {
    #[default]
    Blunt,
    Blade,
    Shaft,
}

impl Edge {
    /// 든 무기의 종류에서(맨손 무기 판이 없는 꼴은 둔기).
    pub(super) const fn of(class: Option<Class>) -> Edge {
        match class {
            None => Edge::Blunt,
            Some(c) => match c {
                Class::Sword | Class::Spear | Class::Dagger | Class::Greatsword | Class::Scythe => {
                    Edge::Blade
                }
                Class::Bow | Class::Crossbow => Edge::Shaft,
                Class::Hammer | Class::Staff | Class::Wand | Class::Monk => Edge::Blunt,
            },
        }
    }

    /// 이 날의 맞힘 소리(평타 · 치명타 · 강타 · 자세 깨기 — 터짐 · 큰 기술의 끝은 옛 맞힘 그대로).
    const fn hit(self) -> Id {
        match self {
            Edge::Blunt => Id::BluntHit,
            Edge::Blade => Id::BladeHit,
            Edge::Shaft => Id::ArrowHit,
        }
    }
}

/// 든 무기의 무게(0317): 휘두름 소리가 갈린다 — 대검 · 망치는 무거운 휙, 그 밖은 가벼운 휙. 첫 듣기의 Swishes 묶음이 가벼운 넷 ·
/// 무거운 아홉으로 나뉘어 있어 그대로 따랐다(어느 종류가 무거운지는 귀의 판정 163-2).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Heft {
    #[default]
    Light,
    Heavy,
}

impl Heft {
    /// 든 무기의 종류에서(맨손 무기 판이 없는 꼴은 가볍다).
    pub(super) const fn of(class: Option<Class>) -> Heft {
        match class {
            None => Heft::Light,
            Some(c) => match c {
                Class::Greatsword | Class::Hammer => Heft::Heavy,
                Class::Sword
                | Class::Spear
                | Class::Dagger
                | Class::Scythe
                | Class::Staff
                | Class::Wand
                | Class::Bow
                | Class::Crossbow
                | Class::Monk => Heft::Light,
            },
        }
    }

    /// 이 무게의 휘두름 소리(평타의 `Swing`만 — 스킬 · 던짐의 휘두름은 가벼운 휙 그대로).
    const fn swing(self) -> Id {
        match self {
            Heft::Light => Id::Swing,
            Heft::Heavy => Id::SwingHeavy,
        }
    }
}

impl Cue {
    const fn of(sound: Option<Id>, shake: f32) -> Cue {
        Cue {
            sound,
            shake,
            punch: None,
            zoom: 0.0,
            camera: None,
        }
    }
    const fn snd(id: Id, shake: f32) -> Cue {
        Cue::of(Some(id), shake)
    }
    const fn quiet(shake: f32) -> Cue {
        Cue::of(None, shake)
    }
    const fn zoom(mut self, z: f32) -> Cue {
        self.zoom = z;
        self
    }
    const fn punch(mut self, at: Vec3, deg: f32) -> Cue {
        self.punch = Some((at, deg));
        self
    }
}

/// 사건 → 반응. 와일드카드 없는 match — 새 사건은 여기서 소리 · 흔들림 · 킥 · 줌을 정해야 컴파일된다.
pub(super) fn cue(e: &Event, cx: &CueCtx) -> Cue {
    let near = |at: Vec3, d: f32| at.distance(cx.player) < d;
    match *e {
        // 0317: 휘두름 소리는 든 무기의 무게로(`Heft::swing`).
        Event::Swing => Cue::snd(cx.heft.swing(), 0.0),
        // 등딱지 튕김(0120)은 패링의 거울 — 같은 쇳소리.
        Event::Deflect { .. } => Cue::snd(Id::Parry, SHAKE_HIT),
        // 카메라 킥(2026-11-06, KB melee-light…: 작은 타격은 trauma²에서 0이 된다 — 맞은 쪽으로 2~3px 찼다 돌아온다).
        // 0303: 맞힘 소리는 든 무기의 날로(`Edge::hit`).
        Event::Hit { at } => Cue::snd(cx.edge.hit(), SHAKE_HIT).punch(at, KICK_HIT_DEG),
        Event::EnemyDown { .. } => Cue::snd(Id::Die, SHAKE_DOWN),
        // 맞음(0143): 밀려난 쪽으로 킥 — 흔들림만으로는 어디서 맞았는지가 없다.
        Event::PlayerHurt => {
            Cue::snd(Id::Hurt, SHAKE_HURT).punch(cx.player + cx.player_vel, KICK_HURT_DEG)
        }
        Event::LockOn | Event::LockOff => Cue::quiet(0.0),
        // 락온 대상을 잃으면(0181) 풀린 뒤 자유 숄더뷰에 머문다 — 버튼으로 풀면 락온한 곳(쿼터뷰·자유)으로.
        Event::LockLost => Cue {
            camera: Some(CamDo::LoseLock),
            ..Cue::quiet(0.0)
        },
        // 안개가 락온을 가렸다(0371 — 설문 174-3 "소리 + 글"): 막힌 소리 하나, 글은 앱의 알림(`on_lock_fogged`).
        Event::LockFogged => Cue::snd(Id::Deny, 0.0),
        // 땅 돌리기: 카메라가 90° 돈다(입력 기준은 다음 틱부터 새 방위 — 쥔 스틱은 월드가 그대로 둔다).
        Event::Turn { quarters } => Cue {
            camera: Some(CamDo::Turn(quarters)),
            ..Cue::quiet(SHAKE_TURN)
        },
        // 0278: 벽 쿵 = 둔한 쿵.
        Event::Slam { .. } => Cue::snd(Id::Slam, SHAKE_SLAM),
        // 수레가 떠난다(0208): 굴러가는 광차(0303 — 녹음 셋) — 소리 · 흔들림 모두 가까울 때만(흔들림은 작게).
        Event::CartGo { at } => Cue::of(
            near(at, NEAR_SOUND).then_some(Id::Cart),
            if near(at, NEAR_SHAKE) {
                SHAKE_SLAM * 0.5
            } else {
                0.0
            },
        ),
        // 0318: 떠나기 1초 전 = 바퀴가 철로를 딸깍(녹음 넷 — 돌진 예고의 휘파람을 빌려 쓰던 것), 가까울 때만.
        Event::CartWarn { at } => Cue::of(near(at, NEAR_SOUND).then_some(Id::CartWarn), 0.0),
        // 뿌리 구멍(0381): 문지기의 고리 예고와 같은 소리 · 나오는 순간 둔한 '둥'(작은 흔들림) — 고리가 닿을 만큼 가까울 때만
        // (`VENT_HEARD` — 4차 QA: 18 m였을 때는 문지기 싸움터 안에서 들려 문지기의 예고로 헷갈렸다).
        Event::VentTell { at } => Cue::of(near(at, VENT_HEARD).then_some(Id::TeleRing), 0.0),
        // 깨진 종 조각(0383): 같은 자리에 종지기의 울림 소리.
        Event::VentRise { at, bell } => Cue::of(
            near(at, VENT_HEARD).then_some(if bell { Id::Toll } else { Id::Slam }),
            if near(at, VENT_HEARD) {
                SHAKE_SLAM * 0.3
            } else {
                0.0
            },
        ),
        Event::VentStagger { .. } => Cue::quiet(0.0),
        // 울림판(0384): 예고에 치는 이 없는 종소리(곁의 판만) — 되울림 판은 판에서 울리지 않고 맞은편 벽에서 늦게(`PlateEcho`).
        // 띄우는 순간 돌무더기가 튀는 소리 + 작은 흔들림.
        Event::PlateTell { at, echo } => {
            Cue::of((!echo && near(at, PLATE_HEARD)).then_some(Id::Toll), 0.0)
        }
        // 메아리는 판 곁에서 들린다(7차 QA — 소리에 방향이 없어 벽을 잣대로 하면 제 판의 메아리를 못 들었다). 어디서 왔는지는
        // 맞은편 벽의 일렁임(`fx`)이 보인다.
        Event::PlateEcho { from, .. } => Cue::of(near(from, PLATE_HEARD).then_some(Id::Toll), 0.0),
        // 줄 매달이(0384): 받아친 소리(패링)에 이어 몸이 바닥에 떨어지는 둔한 소리.
        Event::RopeCut { .. } => Cue::snd(Id::Rubble, SHAKE_HIT * 0.5),
        // 소리 삼키는 달팽이(0384): 판이 뜨는 소리 대신 삼키는 소리(곁의 판만) — 흔들림이 없다.
        Event::PlateSwallow { at } => Cue::of(near(at, PLATE_HEARD).then_some(Id::Gulp), 0.0),
        // 당기는 뿌리(0386): 예고에 덩굴이 조이며 끌리는 소리(곁의 줄만 — 마디 자리에서). 마디를 친 순간은 나무에 박히는 둔한 탁 +
        // 아주 작은 흔들림(멈췄다는 것이 손에 오게).
        Event::RootTell { at } => Cue::of(near(at, ROOT_HEARD).then_some(Id::Pull), 0.0),
        Event::RootStop { .. } => Cue::snd(Id::ArrowHit, SHAKE_HIT * 0.5),
        // 뿌리 손(0386): 받아친 소리(패링)에 이어 손이 흙 속으로 파고드는 둔한 소리.
        Event::HandSink { .. } => Cue::snd(Id::Rubble, SHAKE_HIT * 0.5),
        // 쥔 것(0386 7절): 손가락이 펴지는 순간은 덩굴이 풀려 끌리는 소리 + 흔들림 한 대(마디를 닳게 한 한 대 한 대는 `Hit`).
        // 마지막 손가락이 펴져 빈 손이 놓이면 흙이 가라앉는 둔한 소리 + 쓰러뜨림의 흔들림(쓰러짐의 소리 `Die`는 아니다 — 놓음, 10.4).
        Event::FingerOpen { .. } => Cue::snd(Id::Pull, SHAKE_HIT),
        Event::Unclasp { .. } => Cue::snd(Id::Rubble, SHAKE_DOWN),
        // 놓지 못한 실(0392 5절 — 소리는 있는 것을 빌린다, 제 소리는 9절 9): 한 칸 풀리면 팽팽한 것이 튕기는 탁, 마디가 펴지면 덩굴이
        // 풀려 끌리는 소리 + 흔들림 한 대, 실이 놓이면 큰 종 한 번 + 쓰러뜨림의 흔들림(쓰러짐의 소리 `Die`는 아니다 — 놓임).
        Event::HoldSlack { .. } => Cue::snd(Id::ArrowHit, SHAKE_HIT * 0.5),
        Event::HoldUnfold { .. } => Cue::snd(Id::Pull, SHAKE_HIT),
        // 손이 펴진다(0392 3절 4): 맑은 울림 하나 — 종은 엔딩 장면이 꼭 두 번 친다(`letgo::BELLS_AT`), 여기서 치면 셋이 된다.
        Event::HoldRelease { .. } => Cue::snd(Id::Rest, 0.0),
        // 마지막 가닥이 쥐었다: 줄이 걸리는 소리 하나 — 흔들림은 없다(피해가 아니다).
        Event::HoldGrip { .. } => Cue::snd(Id::Pull, 0.0),
        // 모인 실(0388): 매듭이 끊기는 순간은 팽팽한 것이 튕기는 탁(곁의 매듭만 — 회색 박스, 제 소리는 0388 9절 6), 실벽이 쓰러지고
        // 다리가 내려앉는 순간은 흙 · 돌 + 흔들림(곁에서만), 실이 새 다리로 눕는 것은 덩굴이 감기는 낮은 소리.
        Event::KnotCut { at } => Cue::of(near(at, SEAM_HEARD).then_some(Id::ArrowHit), 0.0),
        Event::SeamFall { at } => Cue::of(
            near(at, SEAM_HEARD).then_some(Id::Rubble),
            if near(at, SEAM_HEARD) {
                SHAKE_SLAM * 0.5
            } else {
                0.0
            },
        ),
        Event::SeamLay { at } => Cue::of(near(at, SEAM_HEARD).then_some(Id::Pull), 0.0),
        // 물길(0390): 손잡이는 걸쇠가 걸리는 소리(문 장치와 같다), 물이 틈에 닿으면 첨벙, 가시는 마른 뿌리가 조이는 소리로 예고하고
        // 흙을 뚫고 솟는다(곁에서만).
        Event::SluicePull { .. } => Cue::snd(Id::Lever, 0.0),
        Event::ThornTell { at } => Cue::of(near(at, SLUICE_HEARD).then_some(Id::Pull), 0.0),
        Event::ThornFold { at } => Cue::of(near(at, SLUICE_HEARD).then_some(Id::Splash), 0.0),
        Event::ThornRise { at } => Cue::of(
            near(at, SLUICE_HEARD).then_some(Id::Rubble),
            if near(at, SLUICE_HEARD) {
                SHAKE_SLAM * 0.5
            } else {
                0.0
            },
        ),
        // 모으는 것(0388 6절)이 쓰러졌던 것을 되세웠다: 실이 감기는 낮은 소리(곁에서만 — 회색 박스, 제 소리는 0388 9절 6).
        Event::Regather { at } => Cue::of(near(at, SEAM_HEARD).then_some(Id::Pull), 0.0),
        // 다시 맺힌 매듭(0388 7절)이 다 끊겨 빈 자리의 실이 풀렸다: 쓰러짐의 소리(`Die`)가 아니라 풀린 실이 흘러간 마른 뿌리 쪽에서
        // 종소리 하나 + 쓰러뜨림의 흔들림(멀어도 들린다 — 끝의 소리, 제 소리는 0388 9절 6). Stage 7 QA 8: 늘 듣는 짧은 타종(`Toll`)과
        // 같고 작았다 — 큰 종 한 번(`Bell`, 길고 낮다 · 더 크다) 위에 앱이 징(`Gong`)을 한 겹 더 깐다(`App::world_sounds`).
        Event::Unravel { .. } => Cue::snd(Id::Bell, SHAKE_DOWN),
        // 실의 울타리가 방랑자를 밀기 시작했다(Stage 7 QA 7): 팽팽한 실에 튕기는 '쨍' + 가벼운 흔들림 · 닿은 쪽으로 작은 킥.
        Event::FenceTouch { at } => Cue::snd(Id::Bounce, SHAKE_HIT * 0.5).punch(at, KICK_BLOW_DEG),
        Event::PlateLift { at } => Cue::of(
            near(at, PLATE_HEARD).then_some(Id::Rubble),
            if near(at, PLATE_HEARD) {
                SHAKE_SLAM * 0.25
            } else {
                0.0
            },
        ),
        // 사슬이 끊긴다(0208 3단계): 쇠가 부서지며 쏟아지는 사슬(0318 — 녹음) + 2단계 전환보다 크게(글 한 줄은 `world_sounds`).
        Event::Unchain { .. } => Cue::snd(Id::Unchain, SHAKE_ROUSE * 1.4),
        // 적의 공격이 풀린 순간(0269): 문지기·보스가 땅을 치는 것만 가까울 때 덜컹.
        // 0318: 깨진 종지기의 큰 타(휘두름 · 땅 치기 · 돌진 · 떨어진 종)만 가까울 때 깨진 종 — 종 조각 던지기는 조용히.
        // 0357(사장 "적의 공격 이펙트가 위협적으로 보이지 않는다"): 곁(`NEAR_BLOW`)에 떨어진 땅 치기는 잡몹이든 문지기든 둔한 '둥' +
        // 그 자리 쪽으로 작은 킥 — 맞든 안 맞든. 깨진 종이 울리는 타는 종이 그 몫을 한다. 조각 · 갈고리는 조용히(날아가는 것이 말한다).
        Event::EnemyStrike { at, boss, blow, .. } => {
            use crate::enemy::Blow;
            let ground = match blow {
                Blow::Volley | Blow::Hook { .. } => false,
                Blow::Around { .. }
                | Blow::Cone { .. }
                | Blow::Spot { .. }
                | Blow::Ram
                | Blow::Quake { .. }
                | Blow::Line { .. } => true,
            };
            // 뿌리 줄(`Line`)은 종지기의 수가 아니다(땅을 치는 다른 문지기가 같이 있을 때 종이 울리지 않게).
            let bell = boss
                && ground
                && !matches!(blow, Blow::Line { .. })
                && cx.bellkeeper
                && near(at, NEAR_SOUND);
            let close = ground && near(at, NEAR_BLOW);
            let sound = if bell {
                Some(Id::CrackedBell)
            } else {
                close.then_some(Id::Blow)
            };
            Cue {
                punch: close.then_some((at, KICK_BLOW_DEG)),
                ..Cue::of(
                    sound,
                    if boss && ground && near(at, NEAR_SHAKE) {
                        SHAKE_SLAM * 0.6
                    } else {
                        0.0
                    },
                )
            }
        }
        // 지연 공격이 풀린다(0128): 짧게 들이쉬는 소리 — 이 뒤 `RELEASE_LEAD`초에 맞는다.
        Event::Release { .. } => Cue::snd(Id::TeleRelease, 0.0),
        // 0278: 2단계 = 부풀어 오르는 으르렁.
        Event::Rouse { .. } => Cue::snd(Id::Rouse, SHAKE_ROUSE),
        // 엘리트 성질 둘(0341): 갈라짐 = 나무가 갈라지는 소리, 부름 = 삐걱이는 쇠종(세계 속의 소리 — 길 안내의 종 `Knell`과 다른 종이다, 0316).
        Event::Split { .. } => Cue::snd(Id::Root, SHAKE_DOWN),
        Event::Call { .. } => Cue::snd(Id::CrackedBell, SHAKE_HIT),
        // 등잔 진 잔재(0344)의 등잔이 깨진다: 깨지는 소리 — 쓰러짐의 소리 위에 얹힌다.
        Event::LampBreak { .. } => Cue::snd(Id::Shatter, SHAKE_HIT),
        // 천 쓴 것(0345): 천이 먹은 타는 둔한 탁(흔들림 없음 — 값이 없다), 천이 벗겨질 때는 무거운 휙.
        Event::Muffle { .. } => Cue::snd(Id::BluntHit, 0.0),
        Event::Unveil { .. } => Cue::snd(Id::SwingHeavy, SHAKE_HIT),
        // 포자 버섯(0346)이 터진다: 내쉬는 숨 같은 '푸' — 피해가 없으니 흔들림도 없다.
        Event::SporeBurst { .. } => Cue::snd(Id::Breath, 0.0),
        // 먼지(0390 6절)는 맞는 소리에 묻히는 작은 것 — 보이는 것이 먼저다.
        Event::DustRise { .. } => Cue::quiet(0.0),
        // 우물지기(0390 7절)가 양동이를 채운다: 물이면 첨벙, 마른 흙이면 긁는 둔한 소리.
        Event::PailFill { wet: true, .. } => Cue::snd(Id::Splash, 0.0),
        Event::PailFill { wet: false, .. } => Cue::snd(Id::BluntHit, 0.0),
        // 사슴벌레(0390 7절)의 턱이 기둥에 박힌다(둔한 소리) · 기둥이 부서진다(벽 쿵의 무게).
        Event::SapPillar { broke: false, .. } => Cue::snd(Id::BluntHit, SHAKE_HIT),
        Event::SapPillar { broke: true, .. } => Cue::snd(Id::Slam, SHAKE_SLAM),
        // 웅덩이에 불이 붙는다(0356): 위험해지는 순간 — 확 붙는 소리(가까울 때만).
        Event::LampIgnite { at, .. } => Cue::of(near(at, NEAR_SOUND).then_some(Id::Ignite), 0.0),
        // 광차 탄 것(0347)의 수레가 뒤집힌다: 벽 쿵과 같은 무거운 '쿵'(쇠와 돌 — 같은 무게의 소리).
        Event::CartTip { .. } => Cue::snd(Id::Slam, SHAKE_SLAM),
        Event::Ember { .. } => Cue::snd(Id::Ember, 0.0),
        // 방패(0223): 받은 타는 둔한 '둥'(튕김의 맑은 소리와 갈린다), 깨지면 맞은 소리.
        Event::Guard { .. } => Cue::snd(Id::Thwack, SHAKE_HIT),
        Event::GuardBreak { .. } => Cue::snd(Id::Hurt, SHAKE_HURT),
        // 피해 타입(0223 V2): 화상이 붙음 = 불이 붙는 소리(0317), 묶임 = 뿌리가 깨는 소리, 금 = 쇳소리 — 게이지가 차는 것은 흔들지 않는다.
        Event::Ail { kind, .. } => Cue::of(ail_sound(kind), 0.0),
        // 화상이 타는 틱(초마다 — 떼에서 겹친다): 걸린 순간의 `Ail`이 불이 붙는 소리를 낸다.
        Event::Burn { .. } => Cue::quiet(0.0),
        Event::Bleed { .. } => Cue::quiet(0.0),
        // 0270 B → 0303: 언 것이 깨짐 = 유리 깨짐.
        Event::Shatter { .. } => Cue::snd(Id::Shatter, SHAKE_HIT),
        // 0278 → 0317: 흡수 = 기운을 빨아들이는 녹음(자주 나므로 `sfx`가 0.5초에 한 번만).
        Event::Drain { .. } => Cue::snd(Id::Drain, 0.0),
        // 울림·터짐은 둘레를 치는 순간이라 가볍게(울림 = 짧은 타종(0303 — 녹음), 터짐 = 타격).
        Event::Toll { .. } => Cue::snd(Id::Toll, SHAKE_HIT),
        Event::AilBurst { .. } => Cue::snd(Id::Hit, SHAKE_PLUNGE),
        // 바꾸는 딸깍은 `on_weapon_swap`이 낸다.
        Event::WeaponSwap { .. } => Cue::quiet(0.0),
        // 교체 공격(0272 1b): 바꾸는 딸깍 위에 몸이 달려드는 바람 — 그냥 바꾸기와 귀로 갈린다.
        Event::SwapStrike { .. } => Cue::snd(Id::Dodge, 0.0),
        // 타격 줌(0145): 센 타격의 순간에만.
        Event::Parry { .. } => Cue::snd(Id::Parry, SHAKE_PARRY).zoom(ZOOM_PARRY),
        Event::Crit { at } => Cue::snd(cx.edge.hit(), SHAKE_CRIT)
            .punch(at, KICK_HIT_DEG)
            .zoom(ZOOM_CRIT),
        Event::Plunge { .. } => Cue::snd(Id::Hit, SHAKE_PLUNGE),
        // 0278: 다 모임 = 짧게 오르는 '찡'(떼면 센 것).
        Event::Charged => Cue::snd(Id::Charged, SHAKE_CHARGED),
        Event::Gulp { .. } => Cue::snd(Id::Gulp, 0.0),
        Event::FlaskDenied => Cue::snd(Id::Deny, 0.0),
        Event::Smash { at } => Cue::snd(cx.edge.hit(), SHAKE_SMASH)
            .punch(at, KICK_SMASH_DEG)
            .zoom(ZOOM_SMASH),
        // 종류의 RB(0274 ②b): 꼴마다의 소리(`cast_sound`), 땅 내려찍기(0274 ④)는 땅을 친 만큼 조금 흔들린다.
        Event::Cast { look, .. } => Cue::of(
            cast_sound(look),
            if look == Look::Quake { SHAKE_HIT } else { 0.0 },
        ),
        // 신성한 빛(0274 ②b)이 꽂히는 순간 = 내리꽂는 빛(0303 — 녹음, 종을 뗐다), 여진만큼(맞은 것은 맞힘 소리가 따로).
        Event::Smite { .. } => Cue::snd(Id::Smite, SHAKE_PLUNGE),
        // 가시 씨앗(0274 ⑤): 뿌리가 깨고 솟는 소리(0303 — 녹음), 가볍게.
        Event::Sprout { .. } => Cue::snd(Id::Root, SHAKE_HIT),
        // 창이 손에 돌아옴 = 던지기의 돌아옴과 같은 탁(0318 — 녹음, 낮은 종을 빌려 쓰던 것), 조용히.
        Event::JavelinBack { .. } => Cue::snd(Id::Catch, 0.0),
        Event::CastDenied | Event::StaminaDenied => Cue::snd(Id::Deny, 0.0),
        Event::Break { at } => Cue::snd(cx.edge.hit(), SHAKE_SMASH)
            .punch(at, KICK_SMASH_DEG)
            .zoom(ZOOM_SMASH),
        Event::LoadBreak { .. } => Cue::snd(Id::Hit, SHAKE_SMASH),
        Event::Aftershock { .. } | Event::Boom { .. } => Cue::snd(Id::Hit, SHAKE_PLUNGE),
        // 딱 맞춰 떼기(0078): 쇠를 친 맑은 '팅'(0318 — 녹음, 박자의 가장 높은 종을 빌려 쓰던 것).
        Event::Perfect { .. } => Cue::snd(Id::Ping, SHAKE_CHARGED).zoom(ZOOM_PERFECT),
        // 0278: 수류탄 던짐 = 도는 휘익.
        Event::Throw => Cue::snd(Id::Throw, 0.0),
        Event::Beat => Cue::snd(crate::sfx::beat_id(cx.chain), 0.0),
        Event::SkillStart { id } => Cue::snd(skill_start_sound(id), 0.0),
        // 스킬(0151): 판정이 나간 순간에 한 번(`skill_kick`). 0158 G2의 큰 순간: 땅울림이 찍는 순간, 셋을 다 받아낸 버팀의 터뜨림.
        Event::Skill { id, .. } => {
            Cue::snd(skill_sound(id), skill_kick(id)).zoom(skill_zoom(id, cx.brace_full))
        }
        Event::SkillDenied => Cue::snd(Id::Deny, 0.0),
        // 큰 기술(0151): 시동의 세계 멈춤 동안 당겨 두고(멈춤 동안 머문다), 뒤집히는 순간 한 번 더 — 깨어나는 보스만큼 흔든다.
        // 0318: 시동 = 잦아들어 멈추는 잡음(세계가 멈춘다 — 녹음, 깨어남을 빌려 쓰던 것).
        Event::UltStart => Cue::snd(Id::UltStart, 0.0).zoom(ZOOM_SMASH),
        Event::Ult { .. } => Cue::snd(Id::Hit, SHAKE_ROUSE).zoom(ZOOM_SMASH),
        // 게이지 가득 = 칼을 뽑는 '스릉'(0318 — 녹음, 가장 높은 종을 빌려 쓰던 것).
        Event::UltReady => Cue::snd(Id::Ready, 0.0),
        Event::SkillBurst { .. } => Cue::snd(Id::Hit, SHAKE_PLUNGE),
        // 0303: 되찾는 생기 = 회복의 녹음(한 모금을 빌려 쓰던 것).
        Event::Mend { .. } => Cue::snd(Id::Mend, 0.0),
        // 0158 G2: 받아냄 = 쇳소리, 울림 = 울리는 파동(0318 — 받아냄·울림은 가볍게), 되돎 = 부메랑의 바람(0318), 터짐·한 줄기 = 타격,
        // 손에 돌아옴 = 탁(0318), 몰아치기 = 칼을 뽑는 '스릉'(0318).
        Event::Interrupt { .. } | Event::Soak { .. } => Cue::snd(Id::Parry, SHAKE_HIT),
        Event::RootSpike { .. } => Cue::quiet(0.0),
        Event::EchoRing { .. } => Cue::snd(Id::EchoRing, SHAKE_HIT),
        Event::ThrowTurn { .. } => Cue::snd(Id::Boomerang, 0.0),
        Event::ThrowBoom { .. } => Cue::snd(Id::Hit, SHAKE_PLUNGE),
        Event::ThrowBack { .. } => Cue::snd(Id::Catch, 0.0),
        // 0270 C3: 눈발 = 서리가 무는 소리, 뿌리 덫 = 뿌리가 깨는 소리, 불티 = 불이 붙는 소리(0317), 그늘의 틈 = 그늘이 무는 '슝'(0318)
        // — 흔들지 않는다.
        Event::FieldPulse { kind, .. } => Cue::snd(field_sound(kind), 0.0),
        Event::Flurry { .. } => Cue::snd(Id::Ready, 0.0),
        Event::LineCut { .. } => Cue::snd(Id::Hit, SHAKE_ROUSE).zoom(ZOOM_SMASH),
        // 0270 C3 → 0303: 큰 종 = 녹음된 큰 종(한 시 종), 눈보라 = 서리를 부름(종을 뗐다).
        Event::GreatBell { .. } => Cue::snd(Id::Bell, SHAKE_ROUSE).zoom(ZOOM_SMASH),
        Event::Blizzard { .. } => Cue::snd(Id::IceCast, SHAKE_PLUNGE),
        // 0272 → 0303: 화살비 = 날아가는 화살(녹음) — 내리는 타는 `FieldPulse`.
        Event::ArrowRain { .. } => Cue::snd(Id::Arrow, SHAKE_PLUNGE),
        // 궁극기의 여러 타(0272 2단계 · 0274 ③~⑥): 타마다 가볍게, 마지막은 큰 기술만큼(타격 · 줌).
        // 질풍 찌르기: 찌름마다 스치는 바람.
        Event::GaleThrust { last, .. } => last_or(last, Id::Hit, Id::Dodge),
        // 그림자 습격(0274 ③): 숨어듦 = 스치는 바람(조용히), 찌름마다 휘두름.
        Event::Blink { .. } => Cue::snd(Id::Dodge, 0.0),
        Event::AmbushStab { last, .. } => last_or(last, Id::Hit, Id::Swing),
        // 천 개의 손바닥(0286 — 몽크): 손바닥마다 둔한 타(맨주먹의 퍽), 마지막은 큰 기술만큼.
        Event::PalmBlow { last, .. } => last_or(last, Id::Hit, Id::Thwack),
        // 칼바람(0274 ④): 휩쓸기마다 휘두름.
        Event::TempestSweep { last, .. } => last_or(last, Id::Hit, Id::Swing),
        // 깨어나는 숲(0274 ⑤): 고리마다 뿌리가 깨고 솟는 소리(0303 — 녹음), 마지막은 둔한 소리(되찾는 소리는 `Mend`).
        Event::GrovePulse { last, .. } => last_or(last, Id::Thwack, Id::Root),
        // 치른 값(0274 ⑥): 번지는 저주 = 쇳소리(금), 터지는 울림 = 징(0318 — 녹음, 낮은 종을 빌려 쓰던 것).
        Event::PricePulse { last, .. } => last_or(last, Id::Gong, Id::Parry),
        // 저주의 표가 새겨짐: 저주 새기기의 판정 `Skill`이 쇳소리를 낸다. 옮음 = 스치는 바람, 죽음의 울림 = 가운데 종(가볍게).
        Event::Hexed { .. } => Cue::quiet(0.0),
        Event::HexJump { .. } => Cue::snd(Id::Dodge, 0.0),
        // 0303: 죽음의 울림 = 짧은 타종(녹음 — 울림과 같은 종).
        Event::DeathKnell { .. } => Cue::snd(Id::Toll, SHAKE_HIT),
        // 0276: 기도하는 손 = 징(0318 — 녹음) · 덫이 묾 = 쇳소리(둘 다 가볍게) · 덫을 놓음 = 던짐 · 방패가 튕김 = 쇠의 '쨍' · 탄이 튀는
        // '퓽'(0318 — 녹음) · 들이받기의 출발 = 스치는 바람(맞힌 타가 제 몫을 낸다).
        Event::Prayer { .. } => Cue::snd(Id::Gong, SHAKE_HIT),
        // 깊은 패시브(0405): 겹치는 박은 흔들지 않는다(평타마다 두 번 흔들리지 않게), 비운 자리는 내려찍기만큼. 소리는 저마다 — 맞은 적의
        // 맞힘 소리(`Hit`) 위에 얹혀 무엇이 쳤는지 귀로 갈린다(짧고 높은 메아리 · 낮은 터짐).
        Event::BeatEcho { .. } => Cue::snd(Id::BeatEcho, 0.0),
        Event::VacantBurst { .. } => Cue::snd(Id::VacantBurst, SHAKE_PLUNGE),
        Event::SnareSet { .. } => Cue::snd(Id::Swing, 0.0),
        Event::SnareSnap { .. } => Cue::snd(Id::Parry, SHAKE_HIT),
        Event::ShieldBounce { .. } => Cue::snd(Id::Bounce, 0.0),
        Event::Rush { .. } => Cue::snd(Id::Dodge, 0.0),
        // 0277 → 0284: 급소 = 베어 드는 소리('슉' → '푹') — 치명타만큼 읽히게(사장 판정 p-dagger "티가 안 남"): 치명타의 흔들림 ·
        // 강타의 킥 · 치명타의 줌(빛은 금이 아니라 은 — `fx`). 분노가 가득 = 낮게 차오르는 숨, 걸어 당김 = 덩굴이 감겨 끌리는
        // 소리(둘은 조용히 — 그림 · 소리가 말한다).
        Event::Sneak { at } => Cue::snd(Id::Sneak, SHAKE_CRIT)
            .punch(at, KICK_SMASH_DEG)
            .zoom(ZOOM_CRIT),
        Event::FuryFull { .. } => Cue::snd(Id::Fury, 0.0),
        Event::Pull { .. } => Cue::snd(Id::Pull, 0.0),
        // 0284: 대검의 무거운 평타 = 맞힘 소리 위에 둔한 쿵(벽 쿵의 몸) + 강타의 킥(평타의 킥보다 크게) — 줌은 없다(평타라 늘 당기면
        // 멀미, 0145).
        Event::Heft { at } => Cue::snd(Id::Slam, SHAKE_HIT).punch(at, KICK_SMASH_DEG),
        // 고인 물(0301): 방랑자의 물속 걸음 = 작은 찰박, 적의 걸음은 파문만(떼가 걸으면 소리가 겹친다). 내려앉으면 첨벙. 흔들림은 없다.
        Event::Wade { foe: false, .. } => Cue::snd(Id::Wade, 0.0),
        Event::Wade { foe: true, .. } => Cue::quiet(0.0),
        Event::Splash { .. } => Cue::snd(Id::Splash, 0.0),
    }
}

/// 여러 타의 궁극기: 마지막 타는 큰 기술만큼(흔들림 · 줌), 그 앞은 가볍게.
const fn last_or(last: bool, end: Id, each: Id) -> Cue {
    if last {
        Cue::snd(end, SHAKE_ROUSE).zoom(ZOOM_SMASH)
    } else {
        Cue::snd(each, SHAKE_HIT)
    }
}

/// 종류의 RB의 소리(0274 ②b → 0303): 던지는 것(손도끼 · 창 · 돌 · 단검 · 방패) = 휘두름 바람, 화살 · 쇠뇌 볼트 = 날아가는 화살,
/// 마법탄 · 저주탄 · 가시 씨앗 · 신성한 빛을 부름 = 저마다의 녹음(빛은 종을 뗐다), 땅 내려찍기 = 무너지는 흙. 0303 전에는 마법탄 · 저주탄 ·
/// 가시 씨앗 · 사격이 소리 없었다. 꼴마다 와일드카드 없이(0278 R17 — 소리는 앱의 것이라 `LookDef`가 아니라 여기).
fn cast_sound(look: Look) -> Option<Id> {
    Some(match look {
        Look::Axe | Look::Javelin | Look::Stone | Look::Knife | Look::Shield => Id::Swing,
        Look::Arrow | Look::Bolt => Id::Arrow,
        Look::Magic => Id::Magic,
        Look::Curse => Id::Curse,
        Look::Seed => Id::Seed,
        Look::Light => Id::Light,
        Look::Quake => Id::Rubble,
    })
}

/// 타입 게이지가 가득 찬 순간의 소리(0223 V2 · 0270 B). 물리는 게이지가 없다.
fn ail_sound(kind: Kind) -> Option<Id> {
    Some(match kind {
        // 0317: 화상이 붙음 = 확 붙는 불(잔불 줍기 소리를 빌려 쓰던 것).
        Kind::Ember => Id::Fire,
        // 0303: 묶임 = 뿌리가 깨고 솟는 소리, 얼어붙음 = 금 가는 얼음(녹음 — 종을 뗐다).
        Kind::Root => Id::Root,
        Kind::Rift => Id::Parry,
        // 0270 B: 기절 = 타격 · 상처 = 휘두름. 흡수 = 흡수의 녹음(0317 — 한 모금을 빌려 쓰던 것).
        Kind::Shock => Id::Thwack,
        Kind::Sharp => Id::Swing,
        Kind::Frost => Id::Frost,
        Kind::Drain => Id::Drain,
        // 울림은 `Toll`이 낸다.
        Kind::Physical | Kind::Knell => return None,
    })
}

/// 놓인 것이 치는 소리(0270 C3 → 0303 → 0317 → 0318): 눈발 = 서리가 무는 소리, 뿌리 덫 = 뿌리가 깨는 소리, 흡수 = 흡수의 녹음, 틈(시드는
/// 그늘 — 0318: 0317에서 그 밖에 묶여 불 소리를 냈다) = 그늘이 무는 '슝', 그 밖(불티) = 불이 붙는 소리(0317 — 잔불 줍기 소리를 빌려
/// 쓰던 것).
fn field_sound(kind: Kind) -> Id {
    match kind {
        Kind::Frost => Id::IceSnap,
        Kind::Root => Id::Root,
        Kind::Drain => Id::Drain,
        Kind::Rift => Id::ShadeHit,
        Kind::Physical | Kind::Ember | Kind::Knell | Kind::Shock | Kind::Sharp => Id::Fire,
    }
}

/// 스킬의 시동 소리(0151 — S0는 있는 소리를 겹쳐 쓴다, 0158 G2 스킬마다 다른 짝): 버팀은 발을 딛는 둔한 소리, 되울림은 낮은 종,
/// 불씨 스킬(잔불 흩기 · 불길 · 불씨 내리꽂기 · 불씨 휩쓸기 · 심지 볼트)은 불을 댕기는 소리(0317 — 잔불 줍기 소리를 빌려 쓰던 것), 나머지는
/// 휘두름.
fn skill_start_sound(id: Sk) -> Id {
    match id {
        Sk::Brace => Id::Thwack,
        // 0318: 되울림을 두름 = 싱잉볼의 울음(녹음 — 낮은 종을 빌려 쓰던 것).
        Sk::Echo => Id::EchoHum,
        Sk::Embers | Sk::Flare => Id::Ignite,
        // 0270 C3 → 0303: 눈발 = 서리를 부름(녹음 — 종을 뗐다), 뿌리 덫 = 휘두름.
        Sk::Snow => Id::IceCast,
        Sk::Bash | Sk::Ram => Id::Thwack,
        Sk::Whirl
        | Sk::Cut
        | Sk::Gather
        | Sk::Quake
        | Sk::Throw
        | Sk::Swallow
        | Sk::Roots
        | Sk::Stitch
        | Sk::Toll
        | Sk::Swat
        | Sk::Ripple
        | Sk::Snare
        | Sk::Mine
        | Sk::Skewer
        | Sk::Pole
        | Sk::Pin
        | Sk::Pommel
        | Sk::Shove
        | Sk::Slip
        | Sk::Sunder
        | Sk::Reap
        | Sk::Harvest
        | Sk::Hex
        | Sk::Withdraw
        | Sk::Boomerang
        | Sk::Rake
        | Sk::Kick
        | Sk::Sweep => Id::Swing,
        // 0286: 손바닥 치기 = 둔한 소리(손바닥이 몸에 붙는다).
        Sk::Palm => Id::Thwack,
        // 0280: 불씨 내리꽂기 = 불을 댕기는 소리(달군 날 — 0317), 끊는 말 = 거꾸로 돌린 속삭임(0318 — 녹음, 뜻 모를 말 한마디).
        Sk::Plunge => Id::Ignite,
        Sk::Word => Id::Word,
        // 0274 ⑥ → 0318: 시드는 그늘 = 유령 바람(녹음 — 깨어남을 빌려 쓰던 것).
        Sk::Blight => Id::Shade,
        // 0274 ④: 불씨 휩쓸기 = 불을 댕기는 소리(달군 날 — 0317).
        Sk::Sear => Id::Ignite,
        // 0274: 재기 = 발을 딛는 둔한 소리(숨을 몰아쉬고 선다).
        Sk::Rally => Id::Thwack,
        // 0272: 심지 볼트 = 불을 댕기는 소리(심지에 불이 붙는다).
        Sk::Fuse => Id::Ignite,
    }
}

/// 스킬의 판정이 나간 순간의 소리(0158 G2): 휘돌이 = 휘두름(바퀴마다), 가로지르기·던지기 = 스치는 바람, 끌어모으기·버팀의 터뜨림 =
/// 둔한 소리, 땅울림 = 낮은 울림, 되울림 = 가운데 종, 잔불 흩기 = 불이 붙는 소리(0317).
fn skill_sound(id: Sk) -> Id {
    match id {
        Sk::Whirl => Id::Swing,
        Sk::Cut | Sk::Throw => Id::Dodge,
        Sk::Gather | Sk::Brace => Id::Thwack,
        // 0303: 땅울림 = 무너지는 흙, 뿌리 = 뿌리가 깨고 솟는 소리(녹음 — 깨어남의 땅울림을 빌려 쓰던 것).
        Sk::Quake => Id::Rubble,
        // 0318: 되울림 = 울리는 파동(녹음 — 가운데 종을 빌려 쓰던 것).
        Sk::Echo => Id::EchoRing,
        Sk::Embers => Id::Fire,
        Sk::Swallow => Id::Dodge,
        Sk::Bash => Id::Parry,
        Sk::Roots => Id::Root,
        // 0270 C3: 바늘땀 = 땀마다 스치는 바람, 방패 돌진 = 둔한 소리, 종 치기 = 짧은 타종(0303 — 녹음, 울림은 `Toll`이 낸다).
        Sk::Stitch => Id::Dodge,
        Sk::Ram => Id::Thwack,
        Sk::Toll => Id::Toll,
        // 후려치기 = 타격, 파문 = 땅을 치는 부서짐(0303 — 녹음).
        Sk::Swat => Id::Hit,
        Sk::Ripple => Id::Earth,
        // 눈발 = 서리가 무는 소리(0303 — 녹음), 불길 = 불이 붙는 소리(0317), 뿌리 덫(심음) = 둔한 소리.
        Sk::Snow => Id::IceSnap,
        Sk::Flare => Id::Fire,
        Sk::Snare => Id::Thwack,
        // 0272: 심지 볼트(쏘는 순간) = 스치는 바람, 화약 덫(묻음) = 둔한 소리 — 터짐은 `Boom`이 낸다.
        Sk::Fuse => Id::Dodge,
        Sk::Mine => Id::Thwack,
        // 0272 2단계(창): 꿰뚫기 = 스치는 바람(내달림), 장대 휩쓸기 = 휘두름, 못 박기 = 타격(박히는 소리).
        Sk::Skewer => Id::Dodge,
        Sk::Pole => Id::Swing,
        Sk::Pin => Id::Hit,
        // 0274(한손검): 자루 치기 = 타격, 밀치기 = 둔한 소리, 재기 = 몰아쉬는 숨(0318 — 녹음, 체력이 도는 소리는 `Mend`가 낸다).
        Sk::Pommel => Id::Hit,
        Sk::Shove => Id::Thwack,
        Sk::Rally => Id::Breath,
        // 0274 ③(쌍단검): 빠지며 베기 = 스치는 바람(물러나는 걸음 — 벤 것은 맞힘 소리가 따로).
        Sk::Slip => Id::Dodge,
        // 0274 ④(대검): 땅 가르기 = 땅을 치는 부서짐(0303 — 녹음), 불씨 휩쓸기 = 휘두름(불은 `SkillStart`의 불을 댕기는 소리).
        Sk::Sunder => Id::Earth,
        Sk::Sear => Id::Swing,
        // 0274 ⑤(낫): 걸어 당기기 = 둔한 소리(끌려오는 몸), 생기 거두기 = 휘두름(되찾는 소리는 `Mend`가 낸다).
        Sk::Reap => Id::Thwack,
        Sk::Harvest => Id::Swing,
        // 0274 ⑥(완드): 저주 새기기 = 쇳소리(금이 가는 소리), 시드는 그늘 = 그늘이 무는 '슝'(0318 — 녹음, 깨어남을 빌려 쓰던 것).
        Sk::Hex => Id::Parry,
        Sk::Blight => Id::ShadeHit,
        // 0280: 찌르고 물러서기 = 타격(박히는 창끝 — 물러나는 걸음은 소리 없이), 불씨 내리꽂기 = 땅을 치는 부서짐(0303 — 녹음, 땅에
        // 꽂힌다 — 불은 시동의 불을 댕기는 소리), 돌아오는 낫 = 스치는 바람(던지기와 같은 손), 끊는 말 = 쇳소리(끊기는 소리).
        Sk::Withdraw => Id::Hit,
        Sk::Plunge => Id::Earth,
        Sk::Boomerang => Id::Dodge,
        Sk::Word => Id::Parry,
        // 0286(몽크): 손바닥 치기 = 타격(맨손의 퍽), 할퀴기 = 할퀼 때마다 스치는 바람, 날아 차기 = 둔한 소리(내려앉는 발), 쓸어 차기 =
        // 휘두름(낮게 도는 다리).
        Sk::Palm => Id::Hit,
        Sk::Rake => Id::Dodge,
        Sk::Kick => Id::Thwack,
        Sk::Sweep => Id::Swing,
    }
}

/// 스킬의 판정이 나간 순간의 타격 줌(0158 G2의 큰 순간): 땅울림이 찍는 순간, 셋을 다 받아낸 버팀의 터뜨림(받아낸 수는 다음 버팀까지
/// 남는다). 그 밖은 줌 없이.
fn skill_zoom(id: Sk, brace_full: bool) -> f32 {
    match id {
        Sk::Quake => ZOOM_CRIT,
        Sk::Brace if brace_full => ZOOM_SMASH,
        Sk::Brace
        | Sk::Whirl
        | Sk::Cut
        | Sk::Gather
        | Sk::Echo
        | Sk::Embers
        | Sk::Throw
        | Sk::Swallow
        | Sk::Bash
        | Sk::Roots
        | Sk::Stitch
        | Sk::Ram
        | Sk::Toll
        | Sk::Swat
        | Sk::Ripple
        | Sk::Snow
        | Sk::Flare
        | Sk::Snare
        | Sk::Fuse
        | Sk::Mine
        | Sk::Skewer
        | Sk::Pole
        | Sk::Pin
        | Sk::Pommel
        | Sk::Shove
        | Sk::Rally
        | Sk::Slip
        | Sk::Sunder
        | Sk::Sear
        | Sk::Reap
        | Sk::Harvest
        | Sk::Hex
        | Sk::Blight
        | Sk::Withdraw
        | Sk::Plunge
        | Sk::Boomerang
        | Sk::Word
        | Sk::Palm
        | Sk::Rake
        | Sk::Kick
        | Sk::Sweep => 0.0,
    }
}

/// 스킬의 판정이 나간 순간의 흔들림(0151). 몸에 두르는 것(되울림)·바닥에 놓는 것(`Form::info().leaves` — 불티 · 눈발 · 그늘 · 덫)은
/// 흔들지 않는다 — 울림·불티·덫의 타가 제 몫을 낸다(0278 R14: 이름 목록이던 때 화약 덫 · 시드는 그늘이 빠져 있었다). 바늘땀(0270 C3)은
/// 땀마다 — 가볍게.
pub(super) fn skill_kick(id: Sk) -> f32 {
    let form = id.def().form;
    if form.info().leaves != crate::skills::Leaves::Nothing {
        0.0
    } else if id == Sk::Stitch {
        SHAKE_HIT
    } else {
        SHAKE_PLUNGE
    }
}

/// 적이 쓰러질 때의 목소리(0319 — 옛 쓰러짐 `Die` 위에 한 겹, 앱이 쓰러진 자리의 종류를 찾아 낸다): 나무 · 뿌리의 몸 = 마른 나무가
/// 꺾임, 짐승 = 짐승의 마지막 소리, 재활동체 = 낮은 괴물 소리. 문지기는 없다 — 쓰러지면 싸움 곡이 내려가고 핵의 단계가 제 소리를 낸다.
pub(super) fn death_voice(kind: crate::species::Kind) -> Option<Id> {
    use crate::species::Kind as K;
    match kind {
        // 엮인 잔재 · 뿌리 손(0386) · 실 감긴 잔재(0388)도 나무 · 뿌리의 몸(잔재의 몸 · 뿌리의 손).
        K::Husk
        | K::Pod
        | K::Lampbearer
        | K::Shrouded
        | K::Sporecap
        | K::Bound
        | K::RootHand
        | K::Strung
        | K::DustHusk => Some(Id::VoiceWood),
        // 떨림벌레(0384) · 뿌리 뜯는 굴벌레 · 뿌리 들쥐(0386) · 실 거미 · 모으는 것(0388 — 가시짐승의 몸을 빌렸다)은 짐승의 소리(벌레 — 제 소리는 0384 · 0386 9절 6에서).
        K::Thorn
        | K::Shell
        | K::Stag
        | K::Mossgrazer
        | K::RootRat
        | K::ThreadSpider
        | K::Hermit
        | K::Roller
        | K::Eel
        | K::Snail
        | K::Tremor
        | K::Borer
        | K::Gatherer
        // 물 찾는 뿌리벌레(0390)도 벌레 — 가시짐승의 몸을 빌렸다.
        | K::Grub
        // 실 먹는 좀벌레(0388 9절 5)도 벌레 — 굴벌레의 몸을 빌렸다.
        | K::Moth
        // 수액 찾는 사슴벌레(0390 7절)도 벌레.
        | K::Beetle
        | K::WaterBearer => Some(Id::VoiceBeast),
        // 줄 매달이(0384)는 잔재의 몸을 빌린 회색 박스 — 되살아난 것의 소리(제 소리는 0384 9절 6에서).
        K::Repeater | K::Packbearer | K::Cartrider | K::Hanger => Some(Id::VoiceRisen),
        K::Warden
        | K::Bellkeeper
        | K::Mossward
        | K::Overseer
        | K::Ropeholder
        | K::Grasp
        | K::Knot
        | K::Wellkeeper
        | K::Holdfast => None,
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use macroquad::prelude::vec3;

    /// 사건마다의 반응을 적어 둔 표(0278 R15 — 옛 match 넷에서 만든 것: `the_cue_table_matches_its_snapshot`).
    /// 일부러 반응을 바꿨으면 `CUE_WRITE=1 cargo test cue_table`로 다시 쓴다.
    pub(in crate::app) const SNAPSHOT: &str =
        concat!(env!("CARGO_MANIFEST_DIR"), "/src/app/cue_snapshot.txt");

    /// 견줄 표본: 사건의 표본(`Event::samples`) + 반응이 실린 값으로 갈리는 것들(스킬 38 · 타입 · 탄의 꼴 · 적의 큰 타 · 여러 타의
    /// 마지막) × 맥락 넷(박자 이음 0·1·2·3, 가까이·14~18m·멀리, 버팀을 다 받아냄, 든 무기의 날 — 0303: 이음 0 = 둔기 · 1 = 날 ·
    /// 2 = 화살 · 3 = 날, 무게 — 0317: 이음 1만 무겁다(대검), 깨진 종지기 — 0318: 이음 1만 있다. 줄의 글에는 날 · 무게 · 종지기를 적지
    /// 않는다 — 이음이 맥락을 가른다).
    pub(in crate::app) fn cases() -> Vec<(Event, CueCtx)> {
        let events = Event::varied();
        let ctxs = [
            CueCtx {
                chain: 0,
                player: Vec3::ZERO,
                player_vel: vec3(0.5, 0.0, 0.0),
                brace_full: false,
                edge: Edge::Blunt,
                heft: Heft::Light,
                bellkeeper: false,
            },
            CueCtx {
                chain: 1,
                player: vec3(3.0, 0.0, 0.0),
                player_vel: Vec3::ZERO,
                brace_full: true,
                edge: Edge::Blade,
                heft: Heft::Heavy,
                bellkeeper: true,
            },
            CueCtx {
                chain: 2,
                player: vec3(1.0, 0.0, 14.0),
                player_vel: vec3(0.0, 0.0, -1.0),
                brace_full: false,
                edge: Edge::Shaft,
                heft: Heft::Light,
                bellkeeper: false,
            },
            CueCtx {
                chain: 3,
                player: vec3(40.0, 0.0, 0.0),
                player_vel: Vec3::ZERO,
                brace_full: true,
                edge: Edge::Blade,
                heft: Heft::Light,
                bellkeeper: false,
            },
        ];
        events
            .iter()
            .flat_map(|e| ctxs.iter().map(move |cx| (*e, *cx)))
            .collect()
    }

    pub(in crate::app) fn line(e: &Event, cx: &CueCtx, c: &Cue) -> String {
        format!(
            "{e:?} | chain {} at {:?} brace {} => sound {:?} shake {:?} punch {:?} zoom {:?} camera {:?}\n",
            cx.chain, cx.player, cx.brace_full, c.sound, c.shake, c.punch, c.zoom, c.camera
        )
    }

    /// 0303: 맞힘 소리는 든 무기의 날을 따른다 — 날붙이는 베는 소리, 활 · 쇠뇌는 박히는 화살, 그 밖은 뭉툭한 맞힘(0317 — 그 전에는 옛
    /// 맞힘). 흔들림 · 킥 · 줌은 같다.
    #[test]
    fn hits_sound_like_the_held_edge() {
        use crate::weapons::Class;
        let at = vec3(1.0, 0.0, -2.0);
        let with = |edge| CueCtx {
            edge,
            ..CueCtx::default()
        };
        for e in [
            Event::Hit { at },
            Event::Crit { at },
            Event::Smash { at },
            Event::Break { at },
        ] {
            let blunt = cue(&e, &with(Edge::Blunt));
            assert_eq!(blunt.sound, Some(Id::BluntHit));
            for (edge, id) in [(Edge::Blade, Id::BladeHit), (Edge::Shaft, Id::ArrowHit)] {
                let c = cue(&e, &with(edge));
                assert_eq!(c.sound, Some(id), "{e:?}");
                assert_eq!(
                    Cue { sound: None, ..c },
                    Cue {
                        sound: None,
                        ..blunt
                    }
                );
            }
        }
        assert_eq!(Edge::of(Some(Class::Greatsword)), Edge::Blade);
        assert_eq!(Edge::of(Some(Class::Crossbow)), Edge::Shaft);
        assert_eq!(Edge::of(Some(Class::Monk)), Edge::Blunt);
        assert_eq!(Edge::of(None), Edge::Blunt);
    }

    /// 0317: 평타의 휘두름은 든 무기의 무게를 따른다 — 대검 · 망치는 무거운 휙, 그 밖은 가벼운 휙. 스킬 · 던짐의 휘두름은 무게를 보지
    /// 않는다. 흔들림 · 킥 · 줌은 같다.
    #[test]
    fn swings_sound_like_the_held_weight() {
        let with = |heft| CueCtx {
            heft,
            ..CueCtx::default()
        };
        let light = cue(&Event::Swing, &with(Heft::Light));
        let heavy = cue(&Event::Swing, &with(Heft::Heavy));
        assert_eq!(light.sound, Some(Id::Swing));
        assert_eq!(heavy.sound, Some(Id::SwingHeavy));
        assert_eq!(
            Cue {
                sound: None,
                ..light
            },
            Cue {
                sound: None,
                ..heavy
            }
        );
        let turn = Event::ThrowTurn { at: Vec3::ZERO };
        assert_eq!(cue(&turn, &with(Heft::Heavy)).sound, Some(Id::Boomerang));
        assert_eq!(Heft::of(Some(Class::Greatsword)), Heft::Heavy);
        assert_eq!(Heft::of(Some(Class::Hammer)), Heft::Heavy);
        assert_eq!(Heft::of(Some(Class::Scythe)), Heft::Light);
        assert_eq!(Heft::of(None), Heft::Light);
    }

    /// 0318: 깨진 종지기가 싸움에 있으면 문지기의 큰 타(휘두름 · 땅 치기 · 돌진 · 떨어진 종)가 가까울 때 깨진 종을 낸다 — 종 조각
    /// 던지기 · 잡몹의 타 · 멀리서 친 것 · 다른 문지기만 있을 때는 조용하다. 흔들림은 종지기가 있든 없든 같다.
    /// 0319: 문지기가 아닌 적은 모두 쓰러질 때 목소리가 있고, 문지기 넷은 없다.
    #[test]
    fn every_foe_but_the_gatekeepers_has_a_dying_voice() {
        use crate::species::Kind as K;
        for k in [
            K::Husk,
            K::Pod,
            K::Thorn,
            K::Shell,
            K::Stag,
            K::Hermit,
            K::Roller,
            K::Eel,
            K::Mossgrazer,
            K::RootRat,
            K::ThreadSpider,
            K::Repeater,
            K::Packbearer,
            K::Lampbearer,
            K::Shrouded,
            K::Sporecap,
            K::Cartrider,
            K::Tremor,
            K::Hanger,
            K::Bound,
            K::RootHand,
            K::Strung,
            K::Gatherer,
            K::DustHusk,
            K::Grub,
        ] {
            assert!(death_voice(k).is_some(), "{k:?}");
        }
        for k in [
            K::Warden,
            K::Bellkeeper,
            K::Mossward,
            K::Overseer,
            K::Ropeholder,
            K::Grasp,
            K::Knot,
            K::Wellkeeper,
        ] {
            assert_eq!(death_voice(k), None, "{k:?}");
        }
    }

    /// 7차 QA(0384): 되울림 판 위에 선 방랑자는 제 판의 메아리를 듣는다 — 벽이 30 m 넘게 멀어도. 벽 곁에 섰어도 먼 판의
    /// 메아리는 들리지 않는다.
    #[test]
    fn an_echo_is_heard_by_its_plate_not_by_the_far_wall() {
        let on = |player| CueCtx {
            player,
            ..CueCtx::default()
        };
        let echo = Event::PlateEcho {
            at: Vec3::new(0.0, 0.0, -32.0),
            from: Vec3::ZERO,
        };
        assert_eq!(
            cue(&echo, &on(Vec3::new(1.0, 0.0, 0.0))).sound,
            Some(Id::Toll)
        );
        assert_eq!(cue(&echo, &on(Vec3::new(0.0, 0.0, -31.0))).sound, None);
    }

    #[test]
    fn the_bellkeepers_blows_ring_the_cracked_bell() {
        use crate::enemy::Blow;
        let with = |bellkeeper, player| CueCtx {
            bellkeeper,
            player,
            ..CueCtx::default()
        };
        let strike = |blow, boss| Event::EnemyStrike {
            at: Vec3::ZERO,
            dir: Vec3::Z,
            blow,
            boss,
        };
        let near = Vec3::new(3.0, 0.0, 0.0);
        let far = Vec3::new(40.0, 0.0, 0.0);
        for blow in [
            Blow::Around { r: 1.6 },
            Blow::Cone { r: 2.0, arc: 90.0 },
            Blow::Spot { r: 1.2 },
            Blow::Ram,
            Blow::Quake { r: 4.0 },
        ] {
            let rung = cue(&strike(blow, true), &with(true, near));
            assert_eq!(rung.sound, Some(Id::CrackedBell), "{blow:?}");
            // 종이 없으면 곁의 땅 치기는 둔한 '둥'(0357) — 잡몹의 타도.
            let other = cue(&strike(blow, true), &with(false, near));
            assert_eq!(other.sound, Some(Id::Blow), "{blow:?}");
            assert_eq!(rung.shake, other.shake);
            assert_eq!(
                cue(&strike(blow, false), &with(true, near)).sound,
                Some(Id::Blow)
            );
            assert_eq!(cue(&strike(blow, true), &with(true, far)).sound, None);
        }
        // 뿌리 줄은 종지기의 수가 아니다 — 곁이면 '둥'만. 조각은 늘 조용하다.
        assert_eq!(
            cue(&strike(Blow::Line { len: 6.0 }, true), &with(true, near)).sound,
            Some(Id::Blow)
        );
        assert_eq!(
            cue(&strike(Blow::Volley, true), &with(true, near)).sound,
            None
        );
    }

    /// 0357: 곁에 떨어진 적의 땅 치기는 잡몹이든 문지기든 '둥' + 그 자리 쪽 작은 킥, 멀거나 날아가는 것(조각 · 갈고리)은 아무것도 없다.
    /// 잡몹은 화면을 흔들지 않는다(떼에서 쌓인다 — 흔들림은 문지기의 몫).
    #[test]
    fn a_blow_beside_the_wanderer_thuds_and_kicks_toward_where_it_fell() {
        use crate::enemy::Blow;
        let strike = |blow, at| Event::EnemyStrike {
            at,
            dir: Vec3::Z,
            blow,
            boss: false,
        };
        let cx = CueCtx::default();
        let close = Vec3::new(2.0, 0.0, 1.0);
        for blow in [
            Blow::Around { r: 1.6 },
            Blow::Cone { r: 2.0, arc: 90.0 },
            Blow::Spot { r: 1.2 },
            Blow::Ram,
            Blow::Quake { r: 4.0 },
        ] {
            let c = cue(&strike(blow, close), &cx);
            assert_eq!(c.sound, Some(Id::Blow), "{blow:?}");
            assert_eq!(c.punch, Some((close, KICK_BLOW_DEG)), "{blow:?}");
            assert_eq!(c.shake, 0.0, "{blow:?}");
            let away = cue(&strike(blow, Vec3::new(NEAR_BLOW + 1.0, 0.0, 0.0)), &cx);
            assert_eq!((away.sound, away.punch), (None, None), "{blow:?}");
        }
        for blow in [Blow::Volley, Blow::Hook { len: 6.0 }] {
            let c = cue(&strike(blow, close), &cx);
            assert_eq!((c.sound, c.punch), (None, None), "{blow:?}");
        }
        assert!(KICK_BLOW_DEG < KICK_HIT_DEG);
    }

    /// 0278 R15: 사건마다의 반응(소리 · 흔들림 · 킥 · 줌 · 카메라)이 적어 둔 표와 같다 — 표는 옛 `sound_of`와 `step_world`의 match
    /// 셋에서 만들었다(옮기기 전에 둘을 견준 시험이 같음을 보였다).
    #[test]
    fn the_cue_table_matches_its_snapshot() {
        let now: String = cases()
            .iter()
            .map(|(e, cx)| line(e, cx, &cue(e, cx)))
            .collect();
        if std::env::var("CUE_WRITE").is_ok() {
            std::fs::write(SNAPSHOT, &now).unwrap();
            return;
        }
        let was = std::fs::read_to_string(SNAPSHOT).expect("cue_snapshot.txt");
        let diff: Vec<String> = was
            .lines()
            .zip(now.lines())
            .filter(|(a, b)| a != b)
            .map(|(a, b)| format!("was {a}\nnow {b}"))
            .take(12)
            .collect();
        assert!(
            diff.is_empty() && was.lines().count() == now.lines().count(),
            "{} lines was, {} now:\n{}",
            was.lines().count(),
            now.lines().count(),
            diff.join("\n")
        );
    }
}
