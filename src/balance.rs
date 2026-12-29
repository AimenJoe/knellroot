//! 보스 싸움 길이 모의(0126): 실제 `World`로 종지기와 싸우는 봇을 돌려 성공률별 싸움 시간·받은 피해를 잰다.
//! 봇은 보스 상태를 읽는다(사람이 예고를 읽는 것의 대역). 공격마다 한 번 굴려 `p`면 맞는 순간에 패링(되받을 수 있는 것)·
//! 점프(울림 고리 — 고리마다 굴림)를 정확히 하고, 아니면 아무것도 안 해 맞는다(늦거나 이른 패링 = 맞음과 같게 본다).
//! 틈(보스가 예고 중이 아니거나 예고가 많이 남았을 때)에는 붙어서 평타 콤보를 넣는다. 체력 20(두 대 몫) 이하면 틈에 등잔을 마신다.
//! 돌리기: `cargo test bellkeeper_fight_length -- --ignored --nocapture`
#![cfg(test)]

use macroquad::prelude::*;

use crate::charms::Id as Charm;
use crate::input::Actions;
use crate::progression::{Level, Tree};
use crate::species::Kind;
use crate::tuning::{Tuning, PLAYER_RADIUS};
use crate::world::{Atk, EState, PState, World};

/// 작은 결정적 난수(xorshift).
struct Rng(u64);
impl Rng {
    fn f(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
}

/// 도달 시점의 몸(성장·장신구·나무·숨은 물건).
#[derive(Clone)]
pub struct Build {
    pub name: &'static str,
    pub level: Level,
    pub worn: Vec<Charm>,
    pub finds: Vec<String>,
    pub tree: Tree,
    pub weapon: crate::weapons::Id,
    /// 보조무기 슬롯에 멘 무기(0272 1b — 그 종류의 보조특성이 능력치에 든다). 봇은 바꿔 들지 않는다.
    pub sub: Option<crate::weapons::Id>,
    /// 왼손의 방패(0274 ② — 망치도 한손이 되어 방패와 든다). 옛 봇은 막지 않는다(패링 버튼을 한 틱만 누른다) — 쥔 꼴만 바뀐다.
    /// `Kit::guard`면 막고 들이받는다(0281).
    pub shield: bool,
    /// 재기(0274 ② — 한손검의 스킬)의 레벨(0 = 없음): 끼워 두고, 틈에 체력이 한 번 돌 만큼 빠졌으면 쓴다.
    pub rally: u8,
    /// 보조무기 슬롯이 비었다고 월드에 말한다(0276 — 빈 손의 결이 켜진다. 부무기 · 방패가 있으면 결은 없다).
    pub bare: bool,
    /// 봇의 손(0276 — 빈 손의 결을 재려고): 보통(패링 · 평타 콤보) · 구르기(패링할 때 옆으로 구르고 곧장 친다 — 그림자 걸음) ·
    /// 강공격(틈에 평타 대신 다 모은 강공격 — 두 손 내려베기 · 이어 꿰뚫기).
    pub style: Style,
    /// 대검을 휘두르는 동안의 휘청 배를 바꾼다(0274 ④ — `Some(1.0)` = 휘청 줄임 없음: 그것이 보스전을 얼마나 줄이나 잰다).
    pub flinch: Option<f32>,
    /// 사람처럼 쓰는 손(0281 — 멀티클래스 방패 모의): 장착한 스킬 둘 · RB · 방패 막기. `Kit::NONE`이면 옛 봇 그대로.
    pub kit: Kit,
    /// 바꾸는 손(0293 — `kit_swap`): 보조무기가 있으면 교체 공격 · 스킬 · 탄창으로 바꿔 든다. 거짓이면 0293 전의 봇 그대로(바꿔 들지
    /// 않는다 — 옛 줄의 수가 그대로 다시 나온다).
    pub swaps: bool,
}

/// 봇이 쓰는 손(0281): 옛 봇(패링 · 평타 · 등잔)에 더하는 것.
/// - `skills`: 그 둘을 `rank` 레벨로 장착하고, 틈에 서 있을 때 쿨타임이 끝났고 붙어 있으면(`SKILL_GAP`) 쓴다.
/// - `rb`: 틈마다 한 번 RB(방패를 던지는 무기면 방패 던지기 — 날아간 동안은 막지 못한다, 평타를 누르면 돌아온다). RB가 주된 공격인
///   종류(`Quirks::rb_main` — 완드)는 틈에 칸이 있는 한 쏜다.
/// - `guard`: 패링 굴림이 실패한 받을 수 있는 공격(내려치기 · 돌진 · 종 조각)을 둘째 굴림(`SIM_GUARD`, 없으면 성공률 그대로 — 패링보다
///   쉬운 손이지만 같은 읽기로 본다)이 맞으면 — 방패가 쓰이면(`World::can_block`) 길게 눌러 막고 공격이 지나면 놓아 들이받는다, 방패가
///   없으면(또는 던져 날고 있으면) 닿기 직전에 뒤로 구른다. 사람은 패링을 놓쳐도 그냥 맞지 않는다 — 방패를 든 손과 들지 않은 손이 같은
///   둘째 손을 가져야 견줌이 바르다(방패 봇에게만 막기를 주면 방패가 손의 몫까지 얻는다).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Kit {
    pub skills: Option<[crate::skills::Id; 2]>,
    pub rank: u8,
    pub rb: bool,
    pub guard: bool,
    /// 캐스터의 거리(0282): RB가 주된 공격인 종류(`Quirks::rb_main`)를 들면 틈에 붙은 적(몸 사이 1.6 m 안)은 평타로 밀어내고, 칸이
    /// 있는 동안은 `KEEP_NEAR`..`KEEP_FAR` m에 서서 쏜다(가까우면 물러서고 멀면 다가간다). 칸이 없으면 다가가지 않고 서 있는다.
    /// 거짓이면 옛 봇(붙어서 치고 틈에 쏜다).
    pub keep: bool,
    /// 보조무기 칸의 스킬 둘(0293 — `World::set_sub_skills`, 같은 `rank`): 바꿔 들면 이 둘이 버튼에 온다(바꾸는 손 `Build::swaps`만
    /// 쓴다). 없으면 보조무기의 칸은 처음의 둘이다.
    pub sub_skills: Option<[crate::skills::Id; 2]>,
    /// 바꾸는 손이 교체 공격을 쓰지 않는다(0293 진단 — 앞섬이 교체 공격의 몫인지 둘째 스킬 쌍의 몫인지 가른다).
    pub no_strike: bool,
    /// 막고 놓아도 들이받지 않는다(0297 진단 — `SIM_NO_RUSH`: 방패의 앞섬이 들이받기의 몫인지 막기의 몫인지 가른다). 막는 손은
    /// 그대로, 모인 힘만 틱마다 비운다(`no_rush`) — 놓으면 그냥 내린다.
    pub no_rush: bool,
    /// 일부러 들이받는 손(0297 진단 — `SIM_RUSH_HAND`: 사장이 "약간 op"로 느낀 손을 봇이 쓴다): 방패가 쓰이고 틈이면 막고 다
    /// 모일 때까지 쥐었다 놓는다(`kit_rush`). 거짓이면 막은 뒤에만 들이받는다(0281).
    pub rush_hand: bool,
}

impl Kit {
    pub const NONE: Kit = Kit {
        skills: None,
        rank: 0,
        rb: false,
        guard: false,
        keep: false,
        sub_skills: None,
        no_strike: false,
        no_rush: false,
        rush_hand: false,
    };
}

/// 캐스터가 서는 거리(몸 사이 m — 0282 `Kit::keep`).
const KEEP_NEAR: f32 = 3.0;
const KEEP_FAR: f32 = 6.0;

/// 캐스터의 거리(0282 `Kit::keep`): 틈(`opening`)에만 — 지키는 움직임(물러나기 · 비키기)은 건드리지 않는다.
fn caster_stance(w: &World, b: &Build, gap: f32, opening: bool, a: &mut Actions) {
    let main = w
        .player
        .weapon
        .class()
        .is_some_and(|c| c.def().quirks.rb_main)
        && !w.shield_throws();
    if !(b.kit.keep && main && opening) || a.flask || a.dodge {
        return;
    }
    if gap <= 1.6 {
        // 붙은 적은 평타로 밀어낸다(위에서 누른 평타 그대로 — 쏘지 않는다).
        a.move_dir = Vec2::ZERO;
    } else if w.player.ranged.mana >= 1.0 {
        a.attack = false;
        a.move_dir = if gap < KEEP_NEAR {
            vec2(0.0, -1.0)
        } else if gap > KEEP_FAR {
            vec2(0.0, 1.0)
        } else {
            Vec2::ZERO
        };
    } else if gap <= KEEP_FAR {
        a.move_dir = Vec2::ZERO;
    }
}

/// 틈에 붙어 서는 거리(몸 사이 m): 1.3 m — 첫 평타가 그보다 짧게 닿는 무기(0286 — 맨손 1.26 m · 쌍단검 1.44 m, 몸 사이로는 0.86 ·
/// 1.04 m)는 그 닿는 거리 안까지 붙는다. 0285까지의 봇은 모든 무기가 1.3 m에 서서 짧은 손은 내딛기(`lunge`)로만 닿았다 — 사람은
/// 제 무기의 거리까지 붙는다.
fn close_gap(w: &World, t: &Tuning) -> f32 {
    let reach = w.player.weapon.def().hit(0).map_or(1.0, |h| h.reach);
    (t[crate::tuning::P::AttackRange] * reach - PLAYER_RADIUS - 0.1).min(1.3)
}

/// 스킬을 쓰는 거리(몸 사이 m).
const SKILL_GAP: f32 = 2.2;

/// 봇의 손(0276).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Plain,
    Dodge,
    Heavy,
}

/// 한 판의 결과.
#[derive(Clone, Copy, Debug, Default)]
pub struct Fight {
    pub won: bool,
    pub secs: f32,
    pub taken: i32,
    pub flasks: i32,
    pub boss_hp_left: i32,
    pub parries: u32,
    /// 보스에게 준 피해의 출처: 보통 타 · 패링 뒤 드러남/자세 깨짐 동안의 타 · 되받은 조각.
    pub dmg_plain: i32,
    pub dmg_opened: i32,
    pub dmg_reflect: i32,
    /// 내 공격 동작 중에 맞아 끊긴 횟수.
    pub interrupted: u32,
    /// 0281 손의 셈: 방패로 받은 타 · 들이받기 · RB · 스킬.
    pub uses: Uses,
    /// 0282 준 피해의 출처(`World::tally`): 날아간 RB 탄 · 손의 타 · 모두(적이 잃은 체력 — 스킬 · 속성 · 그 밖은 나머지).
    pub dmg_bolt: i32,
    pub dmg_melee: i32,
    pub dmg_all: i32,
    /// 부서진 마른 뿌리 기둥(0390 7절 — 다른 보스는 0).
    pub pillars: u32,
    /// 보스가 2단계로 끝났나(0351 — 씨앗 굴리기는 씨앗이 깨졌을 때만이라 "씨앗을 깼나"의 셈이다).
    pub roused: bool,
}

/// 봇이 쓴 손의 셈(0281 — 모의가 정말 그 손을 썼나 본다).
#[derive(Clone, Copy, Debug, Default)]
pub struct Uses {
    pub rolls: u32,
    pub guards: u32,
    pub rushes: u32,
    pub casts: u32,
    pub skills: u32,
    /// 0293 바꾸는 손: 바꿔 든 수 · 그 가운데 교체 공격이 나간 수.
    pub swaps: u32,
    pub strikes: u32,
}

impl Uses {
    /// 이번 틱의 사건과 구르기의 시작(`was` = 앞 틱에 구르고 있었나)을 센다.
    fn count(&mut self, ev: &[crate::world::Event], was: bool, w: &World) {
        if !was && matches!(w.player.state, PState::Dodge { .. }) {
            self.rolls += 1;
        }
        use crate::world::Event as E;
        for e in ev {
            match e {
                E::Guard { .. } => self.guards += 1,
                E::Rush { .. } => self.rushes += 1,
                E::Cast { .. } => self.casts += 1,
                E::SkillStart { .. } => self.skills += 1,
                E::WeaponSwap { .. } => self.swaps += 1,
                E::SwapStrike { .. } => self.strikes += 1,
                _ => {}
            }
        }
    }
}

/// 성공률 `p`로 한 판. `seed`마다 굴림이 다르다.
pub fn fight(b: &Build, p: f32, seed: u64, t: &Tuning) -> Fight {
    fight_vs(Kind::Bellkeeper, false, b, p, seed, t)
}

/// `kind`와 싸운다. `dummy`면 보스는 공격하지 않는다(순수 딜 시간 = 하한).
pub fn fight_vs(kind: Kind, dummy: bool, b: &Build, p: f32, seed: u64, t: &Tuning) -> Fight {
    let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut w = World::new("sim", 18.0);
    let prog = arm(&mut w, b);
    let boss = w.spawn(kind, vec3(0.0, 0.0, -7.0));
    boss_fight(w, prog, boss, dummy, b, p, &mut rng, t, Seed::Any)
}

/// 기억의 자리(0392 9절 8)의 한 판: 보스 모의의 마당 그대로, 몸만 기억으로 — 같은 종 · 같은 수, 체력은 기억의 것(`MEMORY_HP`).
/// 엎드려 기다리는 것은 건너뛴다(싸움의 길이만 잰다). 맨바닥이다 — 제 터의 장치(뿌리 구멍 · 종 · 포자 · 레일) 없이 서는지도 여기서 본다.
pub fn memory_fight(kind: Kind, dummy: bool, b: &Build, p: f32, seed: u64, t: &Tuning) -> Fight {
    let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut w = World::new("sim", 18.0);
    let prog = arm(&mut w, b);
    let boss = w.spawn(kind, vec3(0.0, 0.0, -7.0));
    let e = &mut w.enemies[boss];
    e.memory = Some(0);
    e.field = true;
    e.leash = f32::INFINITY;
    e.max_hp = crate::tuning::MEMORY_HP;
    e.hp = e.max_hp;
    boss_fight(w, prog, boss, dummy, b, p, &mut rng, t, Seed::Any)
}

/// 씨앗 굴리기(0351)를 치는 차례: 가리지 않고 틈마다(앞이면 씨앗이, 등 뒤 · 휘청이는 동안이면 몸이 맞는다) · 씨앗부터(씨앗이
/// 깨질 때까지 씨앗이 받을 타만) · 몸만(씨앗이 받을 타는 내지 않는다 — 끝까지 1단계).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seed {
    Any,
    First,
    Spare,
    /// 마른 우물지기(0390 7절): 양동이가 비어 있으면 닫힌 손잡이로 걸어가 물을 여는 손(다른 보스에는 `Any`와 같다).
    Water,
}

/// 우물지기가 지금 새 물을 길러 갈 수 있는가(빈 양동이로 할 일 없이 쫓는 중).
fn wants_water(e: &crate::enemy::Enemy) -> bool {
    use crate::enemy::{Chore, Pail};
    // 나르러 갈 차례가 다 되어서야 연다 — 그 전에 여는 것은 치던 틈을 버리는 것이다.
    e.blows_since() + 1 >= crate::tuning::WELL_CHORE_BLOWS
        && e.bucket
            .as_ref()
            .is_some_and(|b| b.pail == Pail::Empty && b.chore == Chore::None)
}

/// 수액 찾는 사슴벌레(0390 7절)와 싸운다 — 본 지도의 기둥 배치. `pillars`가 거짓이면 기둥이 하나도 없는 터(박힘 · 토막이 없다)로,
/// 기둥이 싸움을 얼마나 돕는지의 바닥값이다.
pub fn beetle_fight(b: &Build, p: f32, seed: u64, pillars: bool, t: &Tuning) -> Fight {
    let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut w = crate::scenario::build(crate::scenario::Scenario::Beetle);
    if !pillars {
        w.obstacles.clear();
        w.sap_pillars.clear();
    }
    let prog = arm(&mut w, b);
    w.enemies[0].state = EState::Chase;
    w.enemies[0].stand = 1.0;
    boss_fight(w, prog, 0, false, b, p, &mut rng, t, Seed::Any)
}

/// 마른 우물지기(0390 7절)와 싸운다 — 본 지도의 싸움터에서(문은 닫혔고 우물지기만 남긴다). `plan`이 `Seed::Water`면 물을 쓰는 손,
/// 아니면 한 번도 손잡이를 당기지 않는다. 줄인 마당에서 재면 손잡이까지의 거리가 달라 물의 값이 거꾸로 나왔다(PR #119 QA).
pub fn well_fight(b: &Build, p: f32, seed: u64, plan: Seed, t: &Tuning) -> Fight {
    let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let (_, mut w) = crate::stage::StageRun::start(&crate::stage::thirst::DEF);
    w.enemies.retain(|e| e.kind == Kind::Wellkeeper);
    // 스테이지는 돌리지 않으므로 손잡이는 월드가 바로 당긴다(시험장과 같은 길).
    w.sluices.alone = true;
    let prog = arm(&mut w, b);
    w.player.pos = w.enemies[0].pos + vec3(0.0, 0.0, 8.0);
    w.player.prev = w.player.pos;
    w.enemies[0].state = EState::Chase;
    w.enemies[0].stand = 1.0;
    boss_fight(w, prog, 0, false, b, p, &mut rng, t, plan)
}

/// 씨앗 굴리기(0351)와 싸운다 — 터의 넓이(반폭 10 m 남짓)만 한 아레나라 구르는 씨앗이 자주 벽에 박힌다. `plan` = 치는 차례.
pub fn roller_fight(b: &Build, p: f32, seed: u64, plan: Seed, t: &Tuning) -> Fight {
    let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut w = World::new("sim", 10.0);
    let prog = arm(&mut w, b);
    let boss = w.spawn(Kind::Roller, vec3(0.0, 0.0, -7.0));
    // 씨앗의 체력 훑기: `SIM_SEED_HP=700`(보스의 체력은 `SIM_BOSS_HP`).
    if let Some(hp) = std::env::var("SIM_SEED_HP")
        .ok()
        .and_then(|v| v.parse().ok())
    {
        w.enemies[boss].ball = hp;
    }
    boss_fight(w, prog, boss, false, b, p, &mut rng, t, plan)
}

/// 고인 물의 뱀장어(0352)와 싸운다 — 개발 시나리오의 물 고인 방(물가가 남쪽에 있는 10 × 8 m의 웅덩이)에서, 깨어 잠긴 채로.
/// 봇은 물가에 서서 싸운다(물에 들어서지 않는다 — `boss_fight`의 물가 줄).
pub fn eel_fight(b: &Build, p: f32, seed: u64, t: &Tuning) -> Fight {
    let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut w = crate::scenario::build(crate::scenario::Scenario::Eel);
    let prog = arm(&mut w, b);
    let boss = w
        .enemies
        .iter()
        .position(|e| e.kind == Kind::Eel)
        .expect("the eel lies in the pond");
    w.enemies[boss].state = EState::Chase;
    w.enemies[boss].stand = 1.0;
    boss_fight(w, prog, boss, false, b, p, &mut rng, t, Seed::Any)
}

/// 소리 삼키는 달팽이(0384)와 싸운다 — 터의 넓이(반폭 12 m 남짓)만 한 아레나, 달팽이는 울림판 가운데에 앉아 깨어 있다.
/// 봇은 앉은 달팽이를 치지 않고 물러나 들이받기를 끌어내고, 판 밖으로 나온 달팽이를 친다(`boss_fight`의 달팽이 줄).
pub fn snail_fight(b: &Build, p: f32, seed: u64, t: &Tuning) -> Fight {
    let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut w = World::new("sim", 12.0);
    let prog = arm(&mut w, b);
    let seat = vec3(0.0, 0.0, -7.0);
    w.vents.push(crate::world::vent::Vent::of(
        crate::world::vent::VentKind::Plate,
        seat,
        0.0,
    ));
    let boss = w.spawn(Kind::Snail, seat);
    w.seat_on_plate(boss);
    w.enemies[boss].lie_in_wait(0.0);
    w.enemies[boss].state = EState::Chase;
    w.enemies[boss].stand = 1.0;
    boss_fight(w, prog, boss, false, b, p, &mut rng, t, Seed::Any)
}

/// 뿌리 뜯는 굴벌레(0386)와 싸운다 — 터의 넓이(반폭 12 m 남짓)만 한 아레나의 네 귀에 굴 넷(지도의 `B`와 같은 꼴), 굴벌레는
/// 가운데 남쪽에 엎드렸다 깨어 있다. 봇은 땅속의 굴벌레를 치지 않고, 솟는 흙(원판)은 물러나 비키고, 돌진은 받아친다.
pub fn borer_fight(b: &Build, p: f32, seed: u64, t: &Tuning) -> Fight {
    let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut w = World::new("sim", 12.0);
    let prog = arm(&mut w, b);
    let lair = vec3(0.0, 0.0, -5.0);
    w.burrows = [(-8.0, -1.0), (8.0, -1.0), (-8.0, -9.0), (8.0, -9.0)]
        .iter()
        .map(|&(x, z)| vec3(x, 0.0, z))
        .collect();
    let boss = w.spawn(Kind::Borer, lair);
    w.enemies[boss].lie_in_wait(0.0);
    w.enemies[boss].state = EState::Chase;
    w.enemies[boss].stand = 1.0;
    boss_fight(w, prog, boss, false, b, p, &mut rng, t, Seed::Any)
}

/// 실 먹는 좀벌레(0388 9절 5)와 싸운다 — 터의 넓이(반폭 12 m 남짓)만 한 마당, 좀벌레는 가운데 남쪽에 엎드렸다 깨어 있다. 다리는
/// 없다(가늘어진 다리는 방랑자를 다치지 않게 끝에 내려 둘 뿐이라 체력이 아니라 시간을 쓴다 — 모의는 맨땅의 수만 잰다). 봇은
/// 미끄러지는 돌진을 받아치고, 뱉는 실먼지(원판)는 빠져나온다.
pub fn moth_fight(b: &Build, p: f32, seed: u64, t: &Tuning) -> Fight {
    let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut w = World::new("sim", 12.0);
    let prog = arm(&mut w, b);
    let boss = w.spawn(Kind::Moth, vec3(0.0, 0.0, -5.0));
    w.enemies[boss].lie_in_wait(0.0);
    w.enemies[boss].state = EState::Chase;
    w.enemies[boss].stand = 1.0;
    boss_fight(w, prog, boss, false, b, p, &mut rng, t, Seed::Any)
}

/// 다시 맺힌 매듭(0388 7절)과 싸운다 — 울타리(반지름 `KNOT_FENCE_FULL`)가 다 드는 아레나, 빈 자리는 깨어 있고 매듭 셋이 둘레에
/// 선다. 봇은 락온한 매듭(없으면 가장 가까운 매듭)에 붙어 치고, 당기는 줄 위면 옆으로 비키고, 2단계의 고리는 넘는다.
pub fn knot_fight(b: &Build, p: f32, seed: u64, t: &Tuning) -> Fight {
    let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut w = World::new("sim", crate::tuning::KNOT_FENCE_FULL + 2.0);
    let prog = arm(&mut w, b);
    let boss = w.spawn(Kind::Knot, vec3(0.0, 0.0, -9.0));
    // 매듭 하나의 체력 훑기: `SIM_KNOT_HP=700`(빈 자리의 띠는 셋의 합으로 따라간다).
    if let Some(hp) = std::env::var("SIM_KNOT_HP")
        .ok()
        .and_then(|v| v.parse().ok())
    {
        for e in w.enemies.iter_mut().filter(|e| e.strand.is_some()) {
            e.max_hp = hp;
            e.hp = hp;
        }
        w.enemies[boss].max_hp = hp * crate::tuning::KNOT_STRANDS as i32;
        w.enemies[boss].hp = w.enemies[boss].max_hp;
    }
    boss_fight(w, prog, boss, false, b, p, &mut rng, t, Seed::Any)
}

/// 다시 맺힌 매듭(0388 7절)에서 봇이 붙어 칠 매듭: 락온한 매듭이 살아 있으면 그것, 아니면 가장 가까운 산 매듭. 빈 자리가 아니면 없음.
fn knot_foe(w: &World, seat: usize) -> Option<usize> {
    if !w.enemies[seat].seat() {
        return None;
    }
    let alive = |i: usize| w.enemies[i].alive() && w.enemies[i].strand.is_some();
    if let Some(l) = w.lock.filter(|&l| l < w.enemies.len() && alive(l)) {
        return Some(l);
    }
    let pp = w.player.pos;
    (0..w.enemies.len()).filter(|&i| alive(i)).min_by(|&a, &b| {
        w.enemies[a]
            .pos
            .distance(pp)
            .total_cmp(&w.enemies[b].pos.distance(pp))
    })
}

/// 놓지 못한 실(0392 5절)을 푸는 손: 가닥을 받아치는 손 · 받아치기를 한 번도 쓰지 않고 비킨 뒤 팽팽한 가닥을 치는 손.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HoldHand {
    Parry,
    Strike,
}

/// 놓지 못한 실과의 한 판: 싸움의 셈(`Fight` — 체력이 아니라 칸이라 `boss_hp_left` = 남은 칸) + 가닥의 셈.
#[derive(Clone, Copy, Debug, Default)]
pub struct HoldFight {
    pub fight: Fight,
    /// 뻗어 온 가닥 · 그 가운데 방랑자를 붙잡은 가닥 · 풀린 칸 · 팽팽한 가닥을 쳐서 푼 칸.
    pub pulls: u32,
    pub caught: u32,
    pub cells: u32,
    pub struck: u32,
    /// 마디마다 펴진 때(초 — 안 펴졌으면 0).
    pub unfolded: [f32; crate::tuning::HOLD_KNOTS],
}

/// 놓지 못한 실(0392 5절)과 싸운다 — 제 봇이다(보스 봇은 "붙어서 틈에 친다"인데 이 싸움에는 칠 몸이 없다). 뿌리는 아레나 가운데,
/// 봇은 뿌리 남쪽 `HOLD_SIM_STAND` m에 서서 가닥을 기다린다. 가닥마다 한 번 굴려 `p`면 제 손대로 푼다 — 받아치는 손은 닿기 직전에
/// 받아치고, 치는 손은 길이 굳은 뒤 옆으로 비켜 팽팽히 남은 가닥으로 걸어가 친다. 실패면 서서 붙잡힌다(피해 + 끌림). 지나온 수는
/// 고리마다 · 줄마다 굴린다(고리는 넘고 줄은 비킨다). 체력이 두 눈금 아래면 쉼에 약을 마신다.
pub fn hold_fight(hand: HoldHand, b: &Build, p: f32, seed: u64, t: &Tuning) -> HoldFight {
    hold_fight_after(0, hand, b, p, seed, t)
}

/// 기억의 자리(0392 9절 8)에서 기억을 이긴 손의 한 판: `loose`의 비트마다 그 마디가 처음부터 한 칸 풀려 선다(0 = 열두 칸 그대로).
pub fn hold_fight_after(
    loose: u8,
    hand: HoldHand,
    b: &Build,
    p: f32,
    seed: u64,
    t: &Tuning,
) -> HoldFight {
    use crate::world::hold::Step;
    use crate::world::Event as E;
    /// 봇이 서는 자리(뿌리에서 남쪽으로, m) · 팽팽한 가닥에 이만큼 다가가면 친다(m).
    const HOLD_SIM_STAND: f32 = 9.0;
    const HOLD_SIM_REACH: f32 = 1.3;
    /// 마지막 가닥을 쥐고 있는 틱(쥐기의 하한 0.4초보다 넉넉히).
    const HOLD_SIM_GRIP: u32 = 36;
    let mut grip = 0;
    let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut w = World::new("sim", 20.0);
    arm(&mut w, b);
    for k in (0..crate::tuning::HOLD_KNOTS as u8).filter(|k| loose & (1 << k) != 0) {
        w.hold_start_loose(k);
    }
    let root = w.spawn(Kind::Holdfast, Vec3::ZERO);
    w.enemies[root].state = EState::Chase;
    let station = vec3(0.0, 0.0, HOLD_SIM_STAND);
    w.player.pos = station;
    w.player.prev = station;
    let flask0 = w.player.flask;
    let (mut hp_seen, mut taken) = (w.player.hp, 0);
    let mut out = HoldFight::default();
    // 이번 가닥 · 이번 수의 굴림.
    let (mut pull_ok, mut act_ok, mut ring_ok) = (false, false, [false; 4]);
    let (mut was, mut act_for) = (Step::Rest, u32::MAX);
    let limit = 60 * 300;
    let mut tick = 0;
    while tick < limit && w.enemies[root].alive() && w.player.hp > 0 {
        tick += 1;
        let pp = w.player.pos;
        let step = w.holdfast.step;
        // 새 가닥: 굴린다.
        if let Step::Pull { .. } = step {
            if !matches!(was, Step::Pull { .. }) {
                out.pulls += 1;
                pull_ok = rng.f() < p;
            }
        }
        was = step;
        let mut a = Actions::default();
        // 가고 싶은 쪽(월드) — 끝에서 스틱으로 바꾼다(락온을 쓰지 않는다: 쿼터뷰 기준).
        let mut want = Vec3::ZERO;
        let idle = matches!(w.player.state, PState::Idle);
        let mut resting = false;
        match step {
            Step::Pull { k, .. } => {
                let i = w.hold_knot(k).expect("the pulling knot");
                let e = &w.enemies[i];
                let f = e.facing_dir();
                let rel = vec3(pp.x - e.pos.x, 0.0, pp.z - e.pos.z);
                let along = rel.dot(f);
                let off = rel - f * along;
                let lane = crate::tuning::HOOK_R + PLAYER_RADIUS;
                let eta = match e.state {
                    EState::Tele { t: te } => {
                        e.tele_dur() - te + (along - e.radius) / crate::tuning::HOOK_SPEED
                    }
                    EState::Wave { t: te } => {
                        (along - e.radius - te * crate::tuning::HOOK_SPEED)
                            / crate::tuning::HOOK_SPEED
                    }
                    _ => f32::MAX,
                };
                let coming = matches!(e.state, EState::Tele { .. } | EState::Wave { .. });
                match hand {
                    HoldHand::Parry if coming => {
                        // 가닥 쪽을 본다(반 걸음) — 그리고 닿기 직전에 받아친다.
                        let to = -rel.normalize_or_zero();
                        if w.player.facing_dir().dot(to) < 0.9 && eta > 0.4 {
                            want = to;
                        }
                        a.parry = pull_ok && eta <= 0.07 && eta > -0.05;
                    }
                    HoldHand::Strike if coming => {
                        // 길이 굳은 뒤(예고의 끝) 옆으로 비킨다 — 아직 길 위인데 곧 닿으면 구른다.
                        let fixed = eta <= 0.12 + (along - e.radius) / crate::tuning::HOOK_SPEED
                            || matches!(e.state, EState::Wave { .. });
                        if pull_ok && fixed && off.length() <= lane + 0.5 {
                            want = off.normalize_or(vec3(f.z, 0.0, -f.x));
                            if eta < 0.12
                                && off.length() <= lane
                                && idle
                                && w.player.stamina >= t[crate::tuning::P::StaminaDodge]
                            {
                                a.dodge = true;
                            }
                        }
                    }
                    HoldHand::Parry | HoldHand::Strike => {}
                }
                // 팽팽히 남은 가닥: 가장 가까운 점으로 걸어가 친다(치는 손 — 받아치는 손은 놓친 가닥을 치지 않는다).
                if let (HoldHand::Strike, Some((_, s0, s1))) = (hand, w.taut_strand()) {
                    let d = s1 - s0;
                    let u = ((pp - s0).dot(d) / d.length_squared().max(1e-6)).clamp(0.05, 1.0);
                    let q = s0 + d * u;
                    let to = vec3(q.x - pp.x, 0.0, q.z - pp.z);
                    want = to.normalize_or_zero();
                    if to.length() <= HOLD_SIM_REACH && idle {
                        a.attack = true;
                    }
                }
            }
            Step::Act | Step::Wait { .. } => {
                let e = &w.enemies[root];
                if e.atk_count != act_for && matches!(e.state, EState::Tele { .. }) {
                    act_for = e.atk_count;
                    act_ok = rng.f() < p;
                    for r in &mut ring_ok {
                        *r = rng.f() < p;
                    }
                }
                let rel = vec3(pp.x - e.pos.x, 0.0, pp.z - e.pos.z);
                let dist = rel.length();
                let tele_left = match e.state {
                    EState::Tele { t: te } => e.tele_dur() - te,
                    _ => f32::MAX,
                };
                match (e.state, e.atk) {
                    // 퍼지는 고리: 고리마다 닿기 직전에 넘는다(보스 봇과 같은 때).
                    (EState::Tele { .. } | EState::Wave { .. }, Atk::Wave | Atk::Toll) => {
                        let elapsed = match e.state {
                            EState::Wave { t: wt } => wt,
                            _ => -tele_left,
                        };
                        let v = e.ring_speed_at(dist - 0.7);
                        let grounded = w.player.air <= 0.0 && idle;
                        for k in 0..e.ring_count() as usize {
                            let arrive = (dist - 0.7 - e.ring_front(elapsed, k)) / v;
                            let hit = e.rings_hit & (1 << k) != 0;
                            if ring_ok[k.min(3)]
                                && !hit
                                && grounded
                                && (0.07..0.13).contains(&arrive)
                            {
                                a.jump = true;
                            }
                        }
                    }
                    // 솟는 줄: 줄 위면 옆으로 비킨다.
                    (EState::Tele { .. } | EState::Wave { .. }, Atk::Roots) => {
                        let f = e.facing_dir();
                        let along = rel.dot(f);
                        let off = rel - f * along;
                        let on = along > 0.0
                            && off.length() <= crate::tuning::ROOTS_R + PLAYER_RADIUS + 0.4;
                        if act_ok && on {
                            want = off.normalize_or(vec3(f.z, 0.0, -f.x));
                        }
                    }
                    _ => resting = true,
                }
            }
            Step::Rest | Step::Twin { .. } => resting = true,
        }
        // 쉬는 동안: 제자리로 돌아가고, 체력이 두 눈금 아래면 약을 마신다.
        if resting && want == Vec3::ZERO && !w.enemies[root].rising() {
            let back = vec3(station.x - pp.x, 0.0, station.z - pp.z);
            if w.player.hp <= 2 * crate::tuning::HP_UNIT && w.player.flask > 0 && idle {
                a.flask = true;
            } else if back.length() > 0.6 {
                want = back.normalize();
            }
        }
        // 쿼터뷰 기준(화면 위 = -z, 오른쪽 = +x)의 스틱.
        a.move_dir = vec2(want.x, -want.z);
        // 마지막 가닥(0392 5절): 서서 쥐이고, 안내가 뜨면 쥐었다 뗀다 — 손의 솜씨(p)와 무관하다.
        if w.hold_last() {
            a = Actions::default();
            if w.hold_prompt().is_some() && grip < HOLD_SIM_GRIP {
                a.attack = grip == 0;
                a.attack_held = true;
                grip += 1;
            }
        }
        let rolling = matches!(w.player.state, PState::Dodge { .. });
        let taut_b = w.taut_strand().is_some();
        let ev = w.step(&a, t);
        for e in &ev {
            match e {
                E::Parry { .. } => out.fight.parries += 1,
                E::HoldSlack { .. } => {
                    out.cells += 1;
                    if taut_b {
                        out.struck += 1;
                    }
                }
                E::HoldUnfold { .. } => {
                    let n = w.holdfast.opened();
                    out.unfolded[(n - 1).min(crate::tuning::HOLD_KNOTS - 1)] = tick as f32 / 60.0;
                }
                _ => {}
            }
        }
        out.fight.uses.count(&ev, rolling, &w);
        if w.player.hp < hp_seen {
            taken += hp_seen - w.player.hp;
            if w.holdfast.drag > 0.0 {
                out.caught += 1;
            }
            if std::env::var("SIM_TRACE").is_ok() {
                let e = &w.enemies[root];
                eprintln!(
                    "t={:.2} hurt: step {:?} root {:?}/{:?} player {:?} at {:?}",
                    tick as f32 / 60.0,
                    step,
                    e.state,
                    e.atk,
                    w.player.state,
                    pp
                );
            }
        }
        hp_seen = w.player.hp;
    }
    let e = &w.enemies[root];
    out.fight.won = !e.alive();
    out.fight.secs = tick as f32 / 60.0;
    out.fight.taken = taken;
    out.fight.flasks = flask0 - w.player.flask;
    out.fight.boss_hp_left = w.hold_cells().iter().sum();
    out.fight.roused = e.roused;
    out
}

/// 몸 `b`를 월드에 입힌다(무기 · 보조무기 · 방패 · 빈 손 · 스킬 · 능력치 · 패시브 — 보스 싸움과 떼 싸움이 같이 쓴다). 돌려주는
/// 기록은 바꿔 들 때 능력치를 다시 합치는 데 쓴다(`sim_swapped` — 0293).
/// 몸의 레벨을 밖에서 준다: `SIM_LEVEL=생명,기력,힘`(예 `SIM_LEVEL=5,5,5`) — 같은 싸움을 레벨만 바꿔 앞뒤로 잴 때(0404).
fn sim_level() -> Option<Level> {
    let v = std::env::var("SIM_LEVEL").ok()?;
    let mut n = v.split(',').filter_map(|x| x.trim().parse().ok());
    Some(Level {
        life: n.next()?,
        stamina: n.next()?,
        might: n.next()?,
    })
}

/// 깊은 패시브(0405)를 밖에서 연다: `SIM_DEEP=beat,wheel,step`(없으면 하나도) — 같은 싸움을 그 칸만 바꿔 잴 때.
fn sim_deep() -> Vec<crate::progression::Cell> {
    use crate::progression::Cell;
    let v = std::env::var("SIM_DEEP").unwrap_or_default();
    [
        ("beat", Cell::DoubledBeat),
        ("wheel", Cell::WheelingRiposte),
        ("step", Cell::VacantStep),
    ]
    .into_iter()
    .filter(|(k, _)| v.split(',').any(|x| x == *k))
    .map(|(_, c)| c)
    .collect()
}

fn arm(w: &mut World, b: &Build) -> crate::save::Progress {
    w.set_weapon(b.weapon);
    let mut prog = crate::save::Progress::default();
    prog.level = sim_level().unwrap_or(b.level);
    // 장신구는 제 종류의 칸에(0224 — 같은 종류 둘은 앞의 것만).
    for &c in b.worn.iter() {
        let slot = &mut prog.worn[c.kind().slot()];
        if slot.is_none() {
            *slot = Some(c);
        }
    }
    prog.owned = b.worn.clone();
    prog.finds = b.finds.clone();
    prog.board.cells = b.tree;
    prog.weapon = Some(b.weapon);
    prog.sub = b.sub;
    w.set_sub(b.sub);
    if b.shield {
        w.set_shield(Some(crate::shield::Id::Pilgrim));
    }
    w.set_open_hand(b.bare);
    w.flinch_probe = b.flinch;
    if let Some(ids) = b.kit.skills {
        use crate::skills::{Loadout, Pick, Slot, Ult};
        w.set_skills(Loadout {
            slots: ids.map(|id| Slot {
                id,
                rank: b.kit.rank,
                pick: Pick::A,
            }),
            ult: 0,
            great: Ult::Flurry,
        });
        if let Some(ids) = b.kit.sub_skills {
            w.set_sub_skills(Loadout {
                slots: ids.map(|id| Slot {
                    id,
                    rank: b.kit.rank,
                    pick: Pick::A,
                }),
                ult: 0,
                great: Ult::Flurry,
            });
        }
    } else if b.rally > 0 {
        use crate::skills::{Id as Sk, Loadout, Pick, Slot, Ult};
        w.set_skills(Loadout {
            slots: [
                Slot {
                    id: Sk::Rally,
                    rank: b.rally,
                    pick: Pick::A,
                },
                Slot {
                    id: Sk::Whirl,
                    rank: 0,
                    pick: Pick::A,
                },
            ],
            ult: 0,
            great: Ult::Flurry,
        });
    }
    // 덧옷 훑기(0301): `SIM_GARB=yoke`면 그 덧옷(기록 키)을 입고 잰다(`garb_probe`).
    if let Some(g) = std::env::var("SIM_GARB")
        .ok()
        .and_then(|k| crate::garb::by_key(&k))
    {
        prog.garb = Some(g);
    }
    w.apply_stats(sim_stats(&prog), true);
    w.tree = b.tree;
    for c in sim_deep() {
        w.tree.open_cell(c);
    }
    prog
}

/// 기록의 능력치 + 훑기의 덧값(`SIM_DMG` · `SIM_REGEN` · `SIM_POISE` · `SIM_STAMINA`) — 입힐 때와 바꿔 들 때(0293)가 같은 셈.
fn sim_stats(prog: &crate::save::Progress) -> crate::stats::Stats {
    // 옵션 훑기(0223 V4): `SIM_DMG=6`이면 "주는 피해" 옵션을 얹어 잰다.
    let mut st = prog.stats();
    if let Some(d) = std::env::var("SIM_DMG")
        .ok()
        .and_then(|v| v.parse::<i32>().ok())
    {
        st.dmg += d;
    }
    // 기력 회복 훑기(0272 1b — 보조특성의 값을 고를 때): `SIM_REGEN=1.05`면 기력 회복에 그 배를 얹어 잰다.
    if let Some(k) = std::env::var("SIM_REGEN")
        .ok()
        .and_then(|v| v.parse::<f32>().ok())
    {
        st.stamina_regen *= k;
    }
    // 자세 피해 훑기(같은 까닭): `SIM_POISE=1.05`.
    if let Some(k) = std::env::var("SIM_POISE")
        .ok()
        .and_then(|v| v.parse::<f32>().ok())
    {
        st.poise *= k;
    }
    // 최대 기력 훑기(0272 2단계 — 창의 보조특성): `SIM_STAMINA=3`이면 최대 기력에 그만큼을 얹어 잰다.
    if let Some(k) = std::env::var("SIM_STAMINA")
        .ok()
        .and_then(|v| v.parse::<f32>().ok())
    {
        st.stamina_max += k;
    }
    st
}

/// 마지막 평타 뒤 박자 창이 아직 안 열렸나(`SIM_BEAT`의 손이 기다리는 동안).
fn before_the_beat(w: &World) -> bool {
    let b = &w.player.beat;
    b.since_swing < b.period && !crate::world::on_beat(b.since_swing, b.period)
}

/// 바꿔 들었다(0293 — 앱의 `App::on_weapon_swap`을 모의에 옮긴 한 곳): 월드는 무기 · 탄 · 스킬 칸을 이미 맞바꿨고, 앱이 하는 것은
/// 기록의 주무기 · 보조무기를 맞바꾸고(스킬 칸의 기록 · 가방은 모의에 없다) 능력치를 다시 합치는 것 — 주특성 · 보조특성이
/// 새로 든 무기를 따른다(`World::restat_after_swap`).
fn sim_swapped(w: &mut World, prog: &mut crate::save::Progress, to: crate::weapons::Id) {
    prog.weapon = Some(to);
    prog.sub = w.player.sub;
    w.restat_after_swap(sim_stats(prog), to);
}

/// 보스 하나와의 싸움(옛 `fight_vs`의 몸 — 무장한 월드 `w`의 `boss`번 적, `prog` = 입힌 기록).
#[allow(clippy::too_many_arguments)]
fn boss_fight(
    mut w: World,
    mut prog: crate::save::Progress,
    boss: usize,
    dummy: bool,
    b: &Build,
    p: f32,
    rng: &mut Rng,
    t: &Tuning,
    plan: Seed,
) -> Fight {
    // 체력 훑기(0127): `SIM_BOSS_HP=600`이면 보스 체력을 바꿔 잰다(자세 막대는 보스 고정값이라 그대로).
    if let Some(hp) = std::env::var("SIM_BOSS_HP")
        .ok()
        .and_then(|v| v.parse().ok())
    {
        w.enemies[boss].max_hp = hp;
        w.enemies[boss].hp = hp;
    }
    let flask0 = w.player.flask;
    let (mut hp_seen, mut taken) = (w.player.hp, 0);
    // 이번 공격의 굴림(공격 번호 → 성공), 울림 고리는 고리마다.
    let mut roll_for: u32 = u32::MAX;
    let mut ok = false;
    let mut ring_ok = [false; 4];
    let mut parries = 0u32;
    // 구르는 손(0276): 이 공격 번호의 틈에 이미 굴렀다.
    let mut dodged_for: u32 = u32::MAX;
    // 0281: 막는 손의 굴림 · 이 공격 번호의 틈에 이미 RB를 썼다.
    let mut guard_ok = false;
    let mut cast_for: u32 = u32::MAX;
    // 다시 맺힌 매듭(0388 7절): 지금 도는 당김에 굴렸나 · 그 굴림.
    let (mut pulling, mut pull_ok) = (false, false);
    let mut uses = Uses::default();
    let offbeat: f32 = std::env::var("SIM_OFFBEAT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1.0);
    // 박자를 맞추는 손(0405): `SIM_BEAT=1`이면 연타하지 않고 박자 창이 열릴 때까지 기다렸다 누른다 — 사람보다 늘 정확한 위쪽 끝이다.
    let on_the_beat = std::env::var("SIM_BEAT").is_ok();
    let (mut dmg_plain, mut dmg_opened, mut dmg_reflect, mut interrupted) = (0, 0, 0, 0u32);
    // 기력 남김: 실제 싸움은 점프 두 번 몫, 허수아비는 한 번 칠 몫만.
    let reserve = if dummy { 12.0 } else { 36.0 };
    let limit = 60 * 300;
    let mut tick = 0;
    while tick < limit {
        tick += 1;
        if dummy
            && w.enemies[boss].alive()
            && !matches!(w.enemies[boss].state, EState::Stagger { .. })
        {
            w.enemies[boss].state = EState::Recover { t: -1000.0 };
        }
        if !w.enemies[boss].alive() {
            break;
        }
        if w.player.hp <= 0 {
            break;
        }
        // 다시 맺힌 매듭(0388 7절): 빈 자리는 맞지 않는다 — 붙어 치는 것은 락온한 매듭(없으면 가장 가까운 매듭).
        let e = &w.enemies[knot_foe(&w, boss).unwrap_or(boss)];
        let pp = w.player.pos;
        let to = vec3(e.pos.x - pp.x, 0.0, e.pos.z - pp.z);
        let dist = to.length();
        let gap = dist - e.radius - PLAYER_RADIUS;
        let mut a = Actions::default();
        if w.lock.is_none() {
            a.lock = true;
        }
        // 새 공격: 굴린다.
        // 뱀장어(0352)의 이어 뿜는 원판은 원판마다 굴린다(다른 종은 `spits`가 늘 0이라 공격 번호 그대로다).
        let roll_key = e.atk_count * 4 + e.spits as u32;
        if matches!(e.state, EState::Tele { .. }) && roll_key != roll_for {
            roll_for = roll_key;
            // 엇박(0128): 지연·빠름·연속의 이어지는 타·페인트 뒤의 공격은 사람이 덜 받아낸다고 볼 때 — `SIM_OFFBEAT=0.75`면 p × 0.75.
            // 몇 배인지는 확인하지 못했다(가정 — 판정에서 잴 것). 봇 자체는 상태를 읽으니 속지 않는다.
            let off = !matches!(e.rhythm.tempo, crate::enemy::Tempo::Normal);
            let pen = if off { offbeat } else { 1.0 };
            ok = rng.f() < p * pen;
            for r in &mut ring_ok {
                *r = rng.f() < p;
            }
            // 막는 손(0281): 패링이 실패할 공격을 방패로 받을 둘째 굴림(방패 봇만 굴린다 — 옛 봇의 씨앗 차례는 그대로).
            if b.kit.guard {
                guard_ok = rng.f() < guard_p(p);
            }
        }
        let tele_left = match e.state {
            // 집 속에 숨은 집게(0349): 숨기는 치는 틈이다 — 끝까지 친다(끝나면 집째 도는 예고가 따로 선다).
            EState::Tele { .. } if e.hidden() => f32::MAX,
            EState::Tele { t: te } => e.tele_dur() - te,
            _ => f32::MAX,
        };
        let busy = !matches!(w.player.state, PState::Idle | PState::Attack { .. });
        let mut defending = false;
        let mut walking = false;
        match (e.state, e.atk) {
            // 집째 돌기(0349 집 진 집게 — 숨은 동안 자세를 못 깼을 때): 받아칠 수 없다 — 성공이면 원판 밖으로 물러나고, 실패면 맞는다.
            // 뱀장어(0352)의 꼬리 쓸기도 같다(받아칠 수 없는 둘레의 원판).
            // 굴벌레(0386)가 솟구치는 흙도 같다(받지 못하는 둘레 — 솟을 굴 곁이면 물러난다).
            (EState::Tele { .. } | EState::Swing { .. }, Atk::Smash)
                if e.spins() || e.sweeps() || e.erupts() =>
            {
                defending = true;
                let inside = dist <= crate::enemy::around_r(e.def()) + PLAYER_RADIUS + 0.5;
                if ok && inside {
                    a.move_dir = vec2(0.0, -1.0);
                }
            }
            // 뱀장어(0352)의 물 뿜기: 놓인 원판 안이면 옆으로 빠져나온다(성공이면) — 실패면 맞는다. 원판 밖이면 틈이다(머리가 나와 있다).
            // 좀벌레(0388 9절 5)가 뱉는 실먼지 · 우물지기(0390 7절)가 붓는 흙도 같다.
            (EState::Tele { .. } | EState::Swing { .. }, Atk::Plant)
                if e.swims() || e.gnaws() || e.draws_water() || e.jaws.is_some() =>
            {
                if let Some(at) = e.plant_at {
                    let inside = vec2(pp.x - at.x, pp.z - at.z).length()
                        <= e.def().plant_r + PLAYER_RADIUS + 0.3;
                    defending = inside;
                    if ok && inside {
                        a.move_dir = vec2(1.0, 0.0);
                        // 휘두르던 손이 묶여 못 걸어 나왔으면 터지기 직전에 구른다.
                        if tele_left < 0.3
                            && matches!(w.player.state, PState::Idle | PState::Attack { .. })
                            && w.player.stamina >= t[crate::tuning::P::StaminaDodge]
                        {
                            a.dodge = true;
                        }
                    }
                }
            }
            // 휘두르기: 다 차기 직전에 패링.
            (EState::Tele { .. }, Atk::Slam | Atk::Smash) => {
                defending = tele_left < 0.5;
                if ok && tele_left <= 0.07 {
                    a.parry = true;
                }
            }
            // 구르는 씨앗(0351 씨앗 굴리기): 받아칠 수 없다 — 성공이면 길 밖으로 비키고(곧 닿으면 구른다), 실패면 맞는다.
            (EState::Tele { .. }, Atk::Charge) if e.rolls() || e.rams() => {
                defending = tele_left < 0.5
            }
            (EState::Charge { dir, .. }, Atk::Charge) if e.rolls() || e.rams() => {
                defending = true;
                let rel = -to;
                let along = rel.dot(dir);
                let off = rel - dir * along;
                let on_lane = along > -e.touch() && off.length() <= e.touch() + 0.5;
                if ok && on_lane {
                    let side = off.normalize_or(vec3(dir.z, 0.0, -dir.x));
                    let fwd = to.normalize_or(Vec3::Z);
                    let right = fwd.cross(Vec3::Y);
                    a.move_dir = vec2(side.dot(right), side.dot(fwd)).normalize_or_zero();
                    let eta = (along - e.touch()) / e.def().charge_speed;
                    if eta < 0.3
                        && matches!(w.player.state, PState::Idle | PState::Attack { .. })
                        && w.player.stamina >= t[crate::tuning::P::StaminaDodge]
                    {
                        a.dodge = true;
                    }
                }
            }
            // 돌진: 닿기 직전.
            (EState::Tele { .. }, Atk::Charge) => defending = tele_left < 0.5,
            (EState::Charge { dir, .. }, Atk::Charge) => {
                defending = true;
                let closing = dir.dot(-to.normalize_or_zero()) > 0.3;
                if ok && closing && dist - e.touch() <= 1.0 {
                    a.parry = true;
                }
            }
            // 울림 고리: 고리마다 닿기 직전(공중 판정이 서는 시간만큼 앞)에 뛴다 — 예고 중에도(가까우면 첫 고리가 곧 닿는다).
            (EState::Tele { .. } | EState::Wave { .. }, Atk::Toll | Atk::Wave) => {
                defending = tele_left < 0.5 || matches!(e.state, EState::Wave { .. });
                let elapsed = match e.state {
                    EState::Wave { t: wt } => wt,
                    _ => -tele_left,
                };
                let v = e.ring_speed_at(dist - 0.7);
                let grounded = w.player.air <= 0.0
                    && matches!(w.player.state, PState::Idle | PState::Attack { .. });
                for k in 0..e.ring_count() as usize {
                    let front = e.ring_front(elapsed, k);
                    let arrive = (dist - 0.7 - front) / v;
                    let hit_already = e.rings_hit & (1 << k) != 0;
                    if ring_ok[k.min(3)]
                        && !hit_already
                        && grounded
                        && (0.07..0.13).contains(&arrive)
                    {
                        a.jump = true;
                    }
                }
            }
            (EState::Tele { .. }, Atk::Shards) => defending = tele_left < 0.5,
            // 2단계(0133) 전환: 튕기니 치지 않는다.
            (EState::Rise { .. }, _) => defending = true,
            // 뿌리 기둥 줄: 줄 위면 옆으로 비킨다(성공이면).
            (EState::Tele { .. } | EState::Wave { .. }, Atk::Roots) => {
                let f = e.facing_dir();
                let rel = -to;
                let along = rel.dot(f);
                let side = (rel - f * along).length();
                let on_line = along > 0.0 && side <= crate::tuning::ROOTS_R + PLAYER_RADIUS + 0.4;
                defending = true;
                if ok && on_line {
                    a.move_dir = vec2(1.0, 0.0);
                }
            }
            // 내려 딛기(0270 D 고요한 사슴): 성공이면 원판 밖으로 물러나고 뿌리 줄(한 줄·세 줄)에서 옆으로 비킨다(줄 사이의
            // 빈 데로 — 가까운 줄에서 멀어지는 쪽) — 실패면 맞는다.
            (EState::Tele { .. } | EState::Swing { .. } | EState::Wave { .. }, Atk::Stomp) => {
                defending = true;
                let rel = -to;
                let inside = matches!(e.state, EState::Tele { .. })
                    && dist <= crate::tuning::STOMP_R + PLAYER_RADIUS + 0.5;
                let mut want = if inside {
                    rel.normalize_or_zero()
                } else {
                    Vec3::ZERO
                };
                for (yaw, len) in e.root_lines() {
                    let f = e.dir_at(yaw);
                    let along = rel.dot(f);
                    let off = rel - f * along;
                    if along > 0.0
                        && along <= len + 1.0
                        && off.length() <= crate::tuning::ROOTS_R + PLAYER_RADIUS + 0.3
                    {
                        want += off.normalize_or(vec3(f.z, 0.0, -f.x));
                    }
                }
                if ok && want.length_squared() > 1e-4 {
                    // 락온 기준(앞 = 보스 쪽)의 스틱으로.
                    let fwd = to.normalize_or(Vec3::Z);
                    let right = fwd.cross(Vec3::Y);
                    a.move_dir = vec2(want.dot(right), want.dot(fwd)).normalize_or_zero();
                }
            }
            // 종 내던지기: 떨어질 원판 안이면 빠져나오고(성공이면), 떨어진 자리의 고리는 울림처럼 뛴다.
            (EState::Tele { .. } | EState::Swing { .. }, Atk::Hurl) => {
                defending = true;
                if let Some(at) = e.plant_at {
                    let inside = vec2(pp.x - at.x, pp.z - at.z).length()
                        <= crate::tuning::HURL_R + PLAYER_RADIUS + 0.3;
                    if ok && inside {
                        a.move_dir = vec2(1.0, 0.0);
                    }
                }
            }
            (EState::Wave { t: wt }, Atk::Hurl) => {
                defending = true;
                let c = e.wave_center();
                let from_c = vec2(pp.x - c.x, pp.z - c.z).length();
                let v = e.def().wave_speed;
                let arrive = (from_c - 0.7 - wt * v) / v;
                let grounded = w.player.air <= 0.0
                    && matches!(w.player.state, PState::Idle | PState::Attack { .. });
                if ring_ok[0] && e.rings_hit == 0 && grounded && (0.07..0.13).contains(&arrive) {
                    a.jump = true;
                }
            }
            _ => {}
        }
        // 다시 맺힌 매듭(0388 7절): 당기는 줄 위면 옆으로 비키고(당김마다 한 번 굴린다 — 성공이면), 빈 자리의 고리는 넘는다.
        if w.enemies[boss].seat() {
            if w.knot.pulls.is_empty() {
                pulling = false;
            } else {
                if !pulling {
                    pulling = true;
                    pull_ok = rng.f() < p;
                }
                let mut away = Vec3::ZERO;
                for pl in &w.knot.pulls {
                    for (x, y) in w.knot_lines(pl.from) {
                        let (Some(ia), Some(ib)) = (w.knot_strand(x), w.knot_strand(y)) else {
                            continue;
                        };
                        let (la, lb) = (w.enemies[ia].pos, w.enemies[ib].pos);
                        let ab = vec3(lb.x - la.x, 0.0, lb.z - la.z);
                        let ap = vec3(pp.x - la.x, 0.0, pp.z - la.z);
                        let k = (ap.dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
                        let off = ap - ab * k;
                        if off.length() <= crate::tuning::KNOT_LINE_HALF + PLAYER_RADIUS + 0.4 {
                            away += off.normalize_or(vec3(-ab.z, 0.0, ab.x).normalize_or_zero());
                        }
                    }
                }
                if away.length_squared() > 1e-6 {
                    defending = true;
                    if pull_ok {
                        let fwd = to.normalize_or(Vec3::Z);
                        let right = fwd.cross(Vec3::Y);
                        a.move_dir = vec2(away.dot(right), away.dot(fwd)).normalize_or_zero();
                        a.attack = false;
                    }
                }
            }
            let s = &w.enemies[boss];
            if matches!(
                (s.state, s.atk),
                (EState::Tele { .. } | EState::Wave { .. }, Atk::Wave)
            ) {
                let sd = vec2(pp.x - s.pos.x, pp.z - s.pos.z).length();
                let elapsed = match s.state {
                    EState::Wave { t: wt } => wt,
                    EState::Tele { t: te } => te - s.tele_dur(),
                    _ => 0.0,
                };
                defending |= matches!(s.state, EState::Wave { .. }) || elapsed > -0.5;
                let v = s.ring_speed_at(sd - 0.7);
                let grounded = w.player.air <= 0.0
                    && matches!(w.player.state, PState::Idle | PState::Attack { .. });
                let arrive = (sd - 0.7 - s.ring_front(elapsed, 0)) / v;
                if ring_ok[0] && s.rings_hit & 1 == 0 && grounded && (0.07..0.13).contains(&arrive)
                {
                    a.jump = true;
                }
            }
        }
        // 날아오는 조각: 가장 가까운 것이 닿기 직전에 패링.
        if let Some(near) = w
            .shards
            .iter()
            .filter(|s| !s.reflected)
            .map(|s| vec2(s.pos.x - pp.x, s.pos.z - pp.z).length())
            .reduce(f32::min)
        {
            defending = true;
            if ok && near <= 1.3 {
                a.parry = true;
            }
        }
        // 틈이면 붙어서 친다(기력이 남았을 때 — 패링 몫은 남긴다).
        let opening = !defending && tele_left > 0.55;
        if opening && gap > close_gap(&w, t) {
            a.move_dir = vec2(0.0, 1.0);
        }
        // 뱀장어(0352): 물가에서 싸운다 — 물에 들어서지 않고(들어서 있으면 나온다), 잠긴 동안에는 헛치지 않는다.
        let shore = e.swims();
        if shore {
            if let Some(g) = &w.ground {
                let fwd = to.normalize_or(Vec3::Z);
                if g.wet(pp) && a.move_dir.x == 0.0 {
                    a.move_dir = vec2(0.0, -1.0);
                } else if a.move_dir.y > 0.0 && g.wet(pp + fwd * 0.6) {
                    // 앞이 물이면 물가를 따라 미끄러진다: 뱀장어 쪽에서 가장 덜 꺾인 마른 쪽으로(물가는 굽어 있다, 0354 — 22.5°씩
                    // 옆걸음까지) — 없으면 선다.
                    const TURNS: [(f32, f32); 4] = [
                        (0.9239, 0.3827),
                        (0.7071, 0.7071),
                        (0.3827, 0.9239),
                        (0.0, 1.0),
                    ];
                    let right = fwd.cross(Vec3::Y);
                    a.move_dir = TURNS
                        .into_iter()
                        .flat_map(|(c, s)| [vec2(s, c), vec2(-s, c)])
                        .find(|d| !g.wet(pp + (right * d.x + fwd * d.y) * 0.6))
                        .unwrap_or(Vec2::ZERO);
                }
            }
        }
        // 마른 우물지기(0390 7절)의 물을 쓰는 손: 1단계에서 양동이가 비었고 하는 일이 없으면 가까운 닫힌 손잡이로 가서 당긴다.
        if plan == Seed::Water && opening && !e.roused && wants_water(e) {
            let post = w
                .sluices
                .list
                .iter()
                .enumerate()
                .filter(|(i, s)| s.gap.is_none() && w.sluices.open != Some(*i))
                .flat_map(|(_, s)| s.posts.iter())
                .min_by(|x, y| pp.distance(**x).total_cmp(&pp.distance(**y)));
            if let Some(q) = post {
                let go = vec3(q.x - pp.x, 0.0, q.z - pp.z);
                let fwd = to.normalize_or(Vec3::Z);
                let right = fwd.cross(Vec3::Y);
                a.move_dir = vec2(go.dot(right), go.dot(fwd)).normalize_or_zero();
                a.jump |= go.length() < crate::tuning::SLUICE_REACH - 0.3;
                walking = true;
            }
        }
        // 소리 삼키는 달팽이(0384): 판 위에 앉아 있으면 치지 않고 물러나 들이받기를 끌어낸다(판 위에서는 단단하다 — 들이받고
        // 미끄러져 나오면 판 밖이다). 판 밖이면 붙어서 친다(기어 돌아가는 동안이 틈).
        let lure = e.seated();
        if lure && opening {
            a.move_dir = if dist < e.def().reach + 2.5 {
                vec2(0.0, -1.0)
            } else {
                Vec2::ZERO
            };
        }
        // 땅속의 굴벌레(0386)는 맞지 않는다 — 헛치지 않는다.
        let opening = opening && !(shore && e.dived()) && !lure && !e.delved() && !walking;
        // 구르는 손(0276 — 그림자 걸음을 재려고): 틈마다 처음 한 번은 보스 쪽으로 굴러 들어가 친다(구른 뒤 첫 타). 기력은 회피 몫까지 남긴다.
        let dodge_cost = t[crate::tuning::P::StaminaDodge];
        if b.style == Style::Dodge
            && opening
            && dodged_for != e.atk_count
            && gap <= 4.0
            && gap > 0.6
            && !busy
            && matches!(w.player.state, PState::Idle)
            && w.player.stamina >= reserve + dodge_cost
        {
            dodged_for = e.atk_count;
            a.dodge = true;
            a.move_dir = vec2(0.0, 1.0);
        }
        if opening
            && gap <= 1.6
            && w.player.stamina >= reserve
            && !busy
            && !a.dodge
            && !(on_the_beat && before_the_beat(&w))
        {
            a.attack = true;
        }
        // 마른 우물지기(0390 7절)는 치는 동안에도 곁을 지나 걸어간다 — 사람처럼 스틱을 그쪽으로 민 채 친다(놓고 치면 콤보가 처음
        // 보던 쪽으로 이어져 허공을 친다).
        if e.draws_water() && opening && a.move_dir == Vec2::ZERO {
            a.move_dir = vec2(0.0, 1.0);
        }
        caster_stance(&w, b, gap, opening, &mut a);
        // 강공격의 손(0276): 평타를 누른 채 다 모을 때까지 쥐고 뗀다(지키는 때가 오면 뗀다).
        if b.style == Style::Heavy {
            let full = t[crate::tuning::P::HeavyCharge]
                * w.player.weapon.def().heavy.map_or(1.0, |h| h.charge);
            a.attack_held = match w.player.state {
                PState::Attack { .. } => !defending,
                PState::Charging { t: e } => !defending && e < full,
                _ => a.attack,
            };
        }
        // 재기(0274 ②): 틈에 체력이 한 번 돌 만큼(두 눈금) 빠졌고 쿨타임이 끝났으면 — 등잔보다 먼저.
        let rally_ready = b.rally > 0 && w.player.skill.cd[crate::skills::Id::Rally.index()] <= 0.0;
        if rally_ready
            && w.player.hp <= w.player.max_hp - 2 * crate::tuning::HP_UNIT
            && opening
            && !busy
        {
            a.skill1 = true;
            a.attack = false;
        }
        // 등잔: 체력 두 눈금(20) 이하·틈·조금 떨어져 있으면.
        if w.player.hp <= 2 * crate::tuning::HP_UNIT && w.player.flask > 0 && opening && !busy {
            a.flask = true;
            a.attack = false;
            a.move_dir = Vec2::ZERO;
        }
        // 0281: 스킬 · RB(틈에) · 방패로 막고 놓아 들이받기(패링이 실패할 받을 수 있는 공격).
        if opening && !busy && !a.flask && !a.skill1 {
            let once = cast_for != e.atk_count;
            if kit_strike(&w, b, gap, dist, once, &mut a) && a.cast {
                cast_for = e.atk_count;
            }
        }
        // 0293 바꾸는 손: 스킬을 누른 틱은 바꾸지 않는다.
        let guarded = e.guards(pp - e.pos);
        if opening && !a.flask && !a.skill1 && !a.skill2 && kit_swap(&w, b, gap, dist, guarded) {
            a.swap = true;
            a.attack = false;
            a.cast = false;
        }
        // 받아 둔 바꾸기가 나갈 때까지 평타를 누르지 않는다(바꾸기가 다음 타의 자리를 갖는다). 바꿔 든 활 · 쇠뇌의 평타 버튼은
        // 수류탄이라 누르지 않는다(쏘기는 `kit_strike`).
        if w.player.swap.buf > 0.0 || (b.swaps && w.player.weapon.is_ranged()) {
            a.attack = false;
        }
        let guardable = match (e.state, e.atk) {
            (EState::Tele { .. }, Atk::Slam | Atk::Smash | Atk::Shards) => tele_left < 0.5,
            (EState::Tele { .. }, Atk::Charge) => tele_left < 0.5,
            (EState::Swing { .. }, Atk::Slam | Atk::Smash) => true,
            (EState::Charge { .. }, Atk::Charge) => dist - e.touch() <= 2.5,
            _ => false,
        } || w
            .shards
            .iter()
            .any(|s| !s.reflected && vec2(s.pos.x - pp.x, s.pos.z - pp.z).length() <= 2.5);
        let imminent = match (e.state, e.atk) {
            (EState::Tele { .. }, Atk::Slam | Atk::Smash | Atk::Shards) => tele_left <= 0.12,
            (EState::Charge { .. }, Atk::Charge) => dist - e.touch() <= 1.2,
            _ => false,
        } || w
            .shards
            .iter()
            .any(|s| !s.reflected && vec2(s.pos.x - pp.x, s.pos.z - pp.z).length() <= 1.5);
        kit_rush(&w, b, gap, opening && !a.flask && !a.skill1, t, &mut a);
        kit_guard(&w, b, guardable && !ok && guard_ok, imminent, &mut a);
        // 치는 차례(0351): 씨앗을 아끼는 손은 씨앗이 받을 타를 내지 않고(등 뒤 · 휘청이는 동안만 친다), 씨앗부터 깨는 손은
        // 씨앗이 남은 동안 몸에 들 타를 내지 않는다.
        let hold = match plan {
            Seed::Any | Seed::Water => false,
            Seed::Spare => e.ball_takes(pp - e.pos),
            Seed::First => e.balled() && !e.ball_takes(pp - e.pos),
        };
        if hold {
            a.attack = false;
            a.attack_held = false;
            a.cast = false;
        }
        let (hp_b, opened_b) = (
            w.enemies[boss].hp,
            w.enemies[boss].exposed > 0.0 || w.enemies[boss].stance.broken > 0.0,
        );
        let back_b = w.shards.iter().filter(|s| s.reflected).count();
        let attacking = matches!(w.player.state, PState::Attack { .. });
        let rolling = matches!(w.player.state, PState::Dodge { .. });
        no_rush(&mut w, b);
        let ev = w.step(&a, t);
        swapped(&mut w, &mut prog, &ev);
        let lost = hp_b - w.enemies[boss].hp.max(0).min(hp_b);
        let back_a = w.shards.iter().filter(|s| s.reflected).count();
        let mut rest = lost;
        if back_a < back_b && rest >= crate::tuning::SHARD_REFLECT_DAMAGE {
            dmg_reflect += crate::tuning::SHARD_REFLECT_DAMAGE;
            rest -= crate::tuning::SHARD_REFLECT_DAMAGE;
        }
        if opened_b {
            dmg_opened += rest;
        } else {
            dmg_plain += rest;
        }
        if attacking && w.player.hp < hp_seen {
            interrupted += 1;
        }
        parries += ev
            .iter()
            .filter(|e| matches!(e, crate::world::Event::Parry { .. }))
            .count() as u32;
        uses.count(&ev, rolling, &w);
        if w.player.hp < hp_seen {
            taken += hp_seen - w.player.hp;
            if std::env::var("SIM_TRACE").is_ok() {
                let e = &w.enemies[boss];
                eprintln!(
                    "t={:.2} hurt: boss {:?}/{:?} dist {:.2} player {:?} air {:.2} stam {:.0} shards {} a.parry {} a.jump {}",
                    tick as f32 / 60.0, e.state, e.atk, dist, w.player.state, w.player.air, w.player.stamina, w.shards.len(), a.parry, a.jump
                );
            }
        }
        hp_seen = w.player.hp;
    }
    let e = &w.enemies[boss];
    Fight {
        won: !e.alive(),
        secs: tick as f32 / 60.0,
        taken,
        flasks: flask0 - w.player.flask,
        boss_hp_left: e.hp.max(0),
        parries,
        dmg_plain,
        dmg_opened,
        dmg_reflect,
        interrupted,
        uses,
        dmg_bolt: w.tally.bolt,
        dmg_melee: w.tally.melee,
        dmg_all: e.max_hp - e.hp.max(0),
        pillars: w.sap_pillars.iter().filter(|p| !p.up).count() as u32,
        roused: e.roused,
    }
}

/// 떼와의 싸움(0281 — 정예 무리 · 잡몹 스물): 시나리오 `scene`의 적을 다 쓰러뜨리면 이긴다. 봇은 보스 봇과 같은 손이다 — 가까운 적을
/// 락온해 붙어 치고, 적마다 공격마다 한 번 굴려 `p`면 닿기 직전에 패링(돌진은 닿기 직전), 아니면 맞는다(방패 봇은 막는 굴림).
/// 패링은 앞쪽 반원만이라 옆 · 뒤의 공격은 사람처럼 놓치기도 한다(모든 몸에 같다). 체력 두 눈금 아래면 틈에 등잔.
pub fn pack_fight(
    scene: crate::scenario::Scenario,
    b: &Build,
    p: f32,
    seed: u64,
    t: &Tuning,
) -> Fight {
    let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut w = crate::scenario::build(scene);
    let mut prog = arm(&mut w, b);
    // 구역 등급(0289 1 — `mob_blow_probe`): `SIM_TIER`가 있으면 떼의 잡몹을 그 등급으로(없으면 시나리오 그대로).
    if let Some(n) = std::env::var("SIM_TIER").ok().and_then(|v| v.parse().ok()) {
        for e in w.enemies.iter_mut() {
            e.set_tier(n);
        }
    }
    let flask0 = w.player.flask;
    let (mut hp_seen, mut taken, mut parries) = (w.player.hp, 0, 0u32);
    // 적마다: (굴린 공격 번호, 패링 굴림, 막기 굴림).
    let mut rolls: Vec<(u32, bool, bool)> = vec![(u32::MAX, false, false); w.enemies.len()];
    let mut cast_cd = 0.0f32;
    let mut uses = Uses::default();
    let reserve = 36.0;
    let limit = 60 * 300;
    let mut tick = 0;
    while tick < limit {
        tick += 1;
        if w.enemies.iter().all(|e| !e.alive()) || w.player.hp <= 0 {
            break;
        }
        let pp = w.player.pos;
        let mut a = Actions::default();
        if w.lock_target().is_none() {
            a.lock = true;
        }
        let mut defending = false;
        let mut press = false;
        let mut guard = false;
        let mut imminent = false;
        for (i, e) in w.enemies.iter().enumerate() {
            if !e.alive() {
                continue;
            }
            if matches!(e.state, EState::Tele { .. }) && rolls[i].0 != e.atk_count {
                let ok = rng.f() < p;
                let g = b.kit.guard && rng.f() < guard_p(p);
                rolls[i] = (e.atk_count, ok, g);
            }
            let (_, ok, g) = rolls[i];
            let to = vec3(e.pos.x - pp.x, 0.0, e.pos.z - pp.z);
            let dist = to.length();
            let gap = dist - e.radius - PLAYER_RADIUS;
            let tele_left = match e.state {
                EState::Tele { t: te } => e.tele_dur() - te,
                _ => f32::MAX,
            };
            let near = gap <= e.def().reach + 0.8;
            let threat = match (e.state, e.atk) {
                (EState::Tele { .. }, Atk::Smash | Atk::Slam) if near => {
                    if ok && tele_left <= 0.07 {
                        press = true;
                    }
                    tele_left < 0.5
                }
                (EState::Swing { .. }, Atk::Smash | Atk::Slam) if near => true,
                (EState::Tele { .. }, Atk::Charge) if dist < 12.0 => tele_left < 0.5,
                (EState::Charge { dir, .. }, Atk::Charge) => {
                    let closing = dir.dot(-to.normalize_or_zero()) > 0.3;
                    if ok && closing && dist - e.touch() <= 1.0 {
                        press = true;
                    }
                    closing && dist - e.touch() <= 2.5
                }
                // 심기 · 파동(받지 못한다): 원판 · 고리 안이면 성공일 때 물러나거나 뛴다.
                (EState::Tele { .. }, Atk::Plant) => {
                    if let Some(at) = e.plant_at {
                        let inside = vec2(pp.x - at.x, pp.z - at.z).length()
                            <= e.def().plant_r + PLAYER_RADIUS + 0.3;
                        if ok && inside {
                            a.move_dir = vec2(1.0, 0.0);
                        }
                    }
                    tele_left < 0.5
                }
                _ => false,
            };
            let soon = match (e.state, e.atk) {
                (EState::Tele { .. }, Atk::Smash | Atk::Slam) => near && tele_left <= 0.12,
                (EState::Charge { .. }, Atk::Charge) => dist - e.touch() <= 1.2,
                _ => false,
            };
            defending |= threat;
            guard |= threat && !ok && g;
            imminent |= soon && !ok && g;
        }
        let Some(target) = w.lock_target() else {
            no_rush(&mut w, b);
            let ev = w.step(&a, t);
            swapped(&mut w, &mut prog, &ev);
            continue;
        };
        let radius = w
            .lock
            .and_then(|i| w.enemies.get(i))
            .map_or(0.5, |e| e.radius);
        let to = vec3(target.x - pp.x, 0.0, target.z - pp.z);
        let dist = to.length();
        let gap = dist - radius - PLAYER_RADIUS;
        let busy = !matches!(w.player.state, PState::Idle | PState::Attack { .. });
        if press {
            a.parry = true;
        }
        let opening = !defending;
        if opening && gap > close_gap(&w, t) {
            a.move_dir = vec2(0.0, 1.0);
        }
        if opening && gap <= 1.6 && w.player.stamina >= reserve && !busy {
            a.attack = true;
        }
        caster_stance(&w, b, gap, opening, &mut a);
        if w.player.hp <= 2 * crate::tuning::HP_UNIT && w.player.flask > 0 && opening && !busy {
            a.flask = true;
            a.attack = false;
            a.move_dir = Vec2::ZERO;
        }
        cast_cd = (cast_cd - 1.0 / 60.0).max(0.0);
        if opening
            && !busy
            && !a.flask
            && kit_strike(&w, b, gap, dist, cast_cd <= 0.0, &mut a)
            && a.cast
        {
            cast_cd = 2.0;
        }
        // 0293 바꾸는 손(락온한 적에게): 스킬을 누른 틱은 바꾸지 않는다.
        let guarded = w
            .lock
            .and_then(|i| w.enemies.get(i))
            .is_some_and(|e| e.guards(pp - e.pos));
        if opening && !a.flask && !a.skill1 && !a.skill2 && kit_swap(&w, b, gap, dist, guarded) {
            a.swap = true;
            a.attack = false;
            a.cast = false;
        }
        // 받아 둔 바꾸기가 나갈 때까지 평타를 누르지 않는다(바꾸기가 다음 타의 자리를 갖는다). 바꿔 든 활 · 쇠뇌의 평타 버튼은
        // 수류탄이라 누르지 않는다(쏘기는 `kit_strike`).
        if w.player.swap.buf > 0.0 || (b.swaps && w.player.weapon.is_ranged()) {
            a.attack = false;
        }
        kit_rush(&w, b, gap, opening && !a.flask, t, &mut a);
        kit_guard(&w, b, guard || imminent, imminent, &mut a);
        let rolling = matches!(w.player.state, PState::Dodge { .. });
        no_rush(&mut w, b);
        let ev = w.step(&a, t);
        swapped(&mut w, &mut prog, &ev);
        parries += ev
            .iter()
            .filter(|e| matches!(e, crate::world::Event::Parry { .. }))
            .count() as u32;
        uses.count(&ev, rolling, &w);
        if w.player.hp < hp_seen {
            taken += hp_seen - w.player.hp;
        }
        hp_seen = w.player.hp;
    }
    let left: i32 = w.enemies.iter().map(|e| e.hp.max(0)).sum();
    let all: i32 = w.enemies.iter().map(|e| e.max_hp).sum::<i32>() - left;
    Fight {
        won: w.enemies.iter().all(|e| !e.alive()),
        secs: tick as f32 / 60.0,
        taken,
        flasks: flask0 - w.player.flask,
        boss_hp_left: left,
        parries,
        uses,
        dmg_bolt: w.tally.bolt,
        dmg_melee: w.tally.melee,
        dmg_all: all,
        pillars: 0,
        ..Fight::default()
    }
}

/// 막는 손의 둘째 굴림의 성공률(0281): `SIM_GUARD`가 있으면 그것, 없으면 패링의 성공률 그대로.
fn guard_p(p: f32) -> f32 {
    std::env::var("SIM_GUARD")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(p)
}

/// 틈의 스킬 · RB(0281 `Kit`): 서 있을 때만. 쿨타임이 끝난 장착 스킬(붙어 있을 때) 먼저, 다음은 RB(`once` = 이 틈에 아직 안 썼다 —
/// RB가 주된 공격인 종류는 칸이 있는 한). 눌렀으면 참(평타는 누르지 않는다).
fn kit_strike(w: &World, b: &Build, gap: f32, dist: f32, once: bool, a: &mut Actions) -> bool {
    if !matches!(w.player.state, PState::Idle) {
        return false;
    }
    // 바꾸는 손(0293)은 지금 버튼에 온 칸(바꿔 들면 보조무기의 둘)을 본다 — 바꾸지 않는 봇은 그 전대로 장착한 둘.
    let held = b
        .kit
        .skills
        .map(|ids| if b.swaps { w.player.skill.worn } else { ids });
    if let Some(ids) = held {
        for (k, id) in ids.iter().enumerate() {
            if gap <= SKILL_GAP
                && w.player.skill.rank[k] > 0
                && w.player.skill.cd[id.index()] <= 0.0
                && w.player.stamina >= 24.0
            {
                if k == 0 {
                    a.skill1 = true;
                } else {
                    a.skill2 = true;
                }
                a.attack = false;
                return true;
            }
        }
    }
    if b.kit.rb && dist <= 9.0 && !w.rb_out() {
        let main = w
            .player
            .weapon
            .class()
            .is_some_and(|c| c.def().quirks.rb_main)
            && !w.shield_throws();
        // 바꿔 든 활 · 쇠뇌(0293 — 바꾸는 손만): 탄창에 탄이 있으면 쏜다(누르면 톡 한 발).
        let shot = b.swaps && w.player.weapon.is_ranged();
        let ready = if w.shield_throws() {
            true
        } else if shot {
            w.player.ranged.ammo >= 1 && w.player.ranged.reload <= 0.0
        } else {
            w.player.weapon.toss().is_some() && w.player.ranged.mana >= 1.0
        };
        // 캐스터의 거리(0282 `Kit::keep`): 붙은 적에게는 쏘지 않고 평타로 밀어낸다.
        let pushing = main && b.kit.keep && gap <= 1.6;
        if ready && (once || main || shot) && !pushing {
            a.cast = true;
            a.attack = false;
            return true;
        }
    }
    false
}

/// 들이받지 않는 손(0297 진단 `Kit::no_rush`): 막는 동안 모인 힘을 비운다 — 놓으면 그냥 내린다.
fn no_rush(w: &mut World, b: &Build) {
    if b.kit.no_rush {
        w.player.class.rush = 0.0;
    }
}

/// 일부러 들이받는 손(0297 진단 `Kit::rush_hand`): 방패가 쓰이고 틈이면(`opening`) 서서 막고, 다 모이면(`RUSH_FULL`) 놓아 들이받는다
/// — 길에 든 적(5 m 안, `RUSH_DIST`)이 있을 때만, 들이받기 둘 값의 기력이 있을 때만. 지키는 때가 오면 놓고 지키는 손(`kit_guard`)이
/// 뒤에 덮는다.
fn kit_rush(w: &World, b: &Build, gap: f32, opening: bool, t: &Tuning, a: &mut Actions) {
    if !b.kit.rush_hand || !w.can_block() {
        return;
    }
    let charging = w.guarding() && w.player.class.rush < 1.0;
    let start = matches!(w.player.state, PState::Idle)
        && gap > 0.6
        && gap <= crate::tuning::RUSH_DIST.1 - 1.0
        && w.player.stamina >= 2.0 * t[crate::tuning::P::StaminaAttack];
    if opening && (charging || start) {
        *a = Actions {
            lock: a.lock,
            parry_held: true,
            ..Actions::default()
        };
    } else if opening && w.guarding() {
        // 다 모였다 — 놓는다(그 틱에 다른 것을 누르지 않아야 들이받는다).
        *a = Actions {
            lock: a.lock,
            ..Actions::default()
        };
    }
}

/// 패링을 놓친 뒤의 둘째 손(0281 `Kit::guard`): `want`(패링이 실패할 받을 수 있는 공격이 온다)이고 막을 수 있으면 길게 눌러 막는다 —
/// 막던 손을 놓는 틱에는 다른 것을 누르지 않는다(그래야 모인 힘으로 들이받는다, `tick_block`). 막을 수 없으면 `imminent`(곧 닿는다)에
/// 뒤로 구른다.
fn kit_guard(w: &World, b: &Build, want: bool, imminent: bool, a: &mut Actions) {
    if !b.kit.guard {
        return;
    }
    let ready = matches!(w.player.state, PState::Idle | PState::Attack { .. });
    if want && imminent && ready && !w.can_block() && !w.guarding() {
        // 방패가 없으면 구른다(뒤로 — 스틱을 놓은 회피).
        *a = Actions {
            lock: a.lock,
            dodge: true,
            ..Actions::default()
        };
        return;
    }
    if want
        && w.can_block()
        && (w.guarding() || matches!(w.player.state, PState::Idle | PState::Attack { .. }))
    {
        *a = Actions {
            lock: a.lock,
            parry_held: true,
            ..Actions::default()
        };
    } else if w.guarding() && !(b.kit.rush_hand && a.parry_held) {
        *a = Actions {
            lock: a.lock,
            ..Actions::default()
        };
    }
}

/// 바꾸는 손(0293 `Build::swaps`) — 사람이 바꿔 드는 까닭 넷을 차례로 묻는다. 참이면 바꾸기를 누른다(틈에만, 받아 둔 바꾸기가
/// 없을 때만 — 스킬을 누른 틱은 부르는 쪽이 거른다). 집 = 처음 든 주무기(`Build::weapon`) — 같은 무기 둘이면 늘 집이다.
/// 1. **교체 공격**: 창이 열렸고(`World::swap_strikes` — 내 타가 닿았거나 받아친 직후 · 잠금이 풀림 · 땅 · 기력), 들어오는 무기의 한
///    타가 닿고(대시 = 몸 사이 `SKILL_GAP` 안, 사격 = 9 m 안), 적이 그쪽을 막지 않는다(`Enemy::guards` — 등딱지 · 웅크림 · 2단계 전환).
/// 2. **스킬**: 서 있고 붙어 있고(`SKILL_GAP` · 기력 24 — `kit_strike`와 같은 문턱), 든 칸의 스킬이 다 대기 중인데 멘 칸에 쓸 것이 있다.
/// 3. **탄창**: 든 무기가 활 · 쇠뇌인데 탄창이 비었다.
/// 4. **집으로**: 보조무기를 들고 서 있는데 그 칸의 스킬이 다 대기 중이다(사격 무기는 탄이 남았으면 머문다).
fn kit_swap(w: &World, b: &Build, gap: f32, dist: f32, guarded: bool) -> bool {
    let pl = &w.player;
    let Some(stowed) = pl.sub else {
        return false;
    };
    if !b.swaps || pl.swap.buf > 0.0 {
        return false;
    }
    if w.swap_strikes() && !guarded && !b.kit.no_strike {
        let reach = match stowed.entry() {
            Some(crate::weapons::Entry::Dash) => gap <= SKILL_GAP,
            Some(crate::weapons::Entry::Shot) => dist <= 9.0,
            None => false,
        };
        if reach {
            return true;
        }
    }
    if !matches!(pl.state, PState::Idle) {
        return false;
    }
    let sk = &pl.skill;
    let held_ready = (0..2).any(|k| sk.rank[k] > 0 && sk.cd[sk.worn[k].index()] <= 0.0);
    let stowed_ready = (0..2).any(|k| sk.sub.1[k] > 0 && sk.cd[sk.sub.0[k].index()] <= 0.0);
    let loaded = pl.weapon.is_ranged() && pl.ranged.ammo >= 1;
    if gap <= SKILL_GAP && pl.stamina >= 24.0 && !held_ready && stowed_ready {
        return true;
    }
    if pl.weapon.is_ranged() && !loaded {
        return true;
    }
    pl.weapon != b.weapon && !held_ready && !loaded
}

/// 이번 틱에 바꿔 들었으면 앱의 몫을 모의에서 한다(0293 — `sim_swapped`).
fn swapped(w: &mut World, prog: &mut crate::save::Progress, ev: &[crate::world::Event]) {
    if let Some(to) = ev.iter().find_map(|e| match e {
        crate::world::Event::WeaponSwap { to } => Some(*to),
        _ => None,
    }) {
        sim_swapped(w, prog, to);
    }
}

/// 성공률 하나에서 여러 판의 평균.
pub struct Sum {
    pub win: f32,
    pub secs: f32,
    pub taken: f32,
    pub flasks: f32,
    pub left: f32,
    pub parries: f32,
    /// 이긴 판의 피해 몫(보통·열린 틈·되받은 조각, 0..1).
    pub share: (f32, f32, f32),
    pub interrupted: f32,
    /// 판마다의 손의 셈 평균(구르기 · 방패로 받은 타 · 들이받기 · RB · 스킬 · 바꿔 들기 · 교체 공격).
    pub uses: [f32; 7],
    /// 준 피해의 몫(0282): RB 탄 · 손의 타(나머지 = 스킬 · 속성 · 그 밖), 모든 판을 더해서.
    pub source: (f32, f32),
}

pub fn summary(kind: Kind, b: &Build, p: f32, runs: u64, t: &Tuning) -> Sum {
    sum_of(
        (0..runs)
            .map(|s| fight_vs(kind, false, b, p, s + 1, t))
            .collect(),
    )
}

/// 판들의 평균(`summary`와 떼 싸움이 같이 쓴다).
pub fn sum_of(fs: Vec<Fight>) -> Sum {
    let n = fs.len() as f32;
    let avg = |f: &dyn Fn(&Fight) -> f32| fs.iter().map(f).sum::<f32>() / n;
    let wins: Vec<&Fight> = fs.iter().filter(|f| f.won).collect();
    let secs = if wins.is_empty() {
        f32::NAN
    } else {
        wins.iter().map(|f| f.secs).sum::<f32>() / wins.len() as f32
    };
    let (pl, op, rf) = fs.iter().fold((0, 0, 0), |a, f| {
        (a.0 + f.dmg_plain, a.1 + f.dmg_opened, a.2 + f.dmg_reflect)
    });
    let all = (pl + op + rf).max(1) as f32;
    let (bolt, melee, dealt) = fs.iter().fold((0, 0, 0), |a, f| {
        (a.0 + f.dmg_bolt, a.1 + f.dmg_melee, a.2 + f.dmg_all)
    });
    let dealt = dealt.max(1) as f32;
    Sum {
        win: wins.len() as f32 / n,
        secs,
        taken: avg(&|f| f.taken as f32),
        flasks: avg(&|f| f.flasks as f32),
        left: avg(&|f| f.boss_hp_left as f32),
        parries: avg(&|f| f.parries as f32),
        share: (pl as f32 / all, op as f32 / all, rf as f32 / all),
        interrupted: avg(&|f| f.interrupted as f32),
        uses: [
            avg(&|f| f.uses.rolls as f32),
            avg(&|f| f.uses.guards as f32),
            avg(&|f| f.uses.rushes as f32),
            avg(&|f| f.uses.casts as f32),
            avg(&|f| f.uses.skills as f32),
            avg(&|f| f.uses.swaps as f32),
            avg(&|f| f.uses.strikes as f32),
        ],
        source: (bolt as f32 / dealt, melee as f32 / dealt),
    }
}

pub fn builds() -> Vec<Build> {
    use crate::weapons::Id as W;
    let tree = |r: u8| Tree::from_counts([0, r, 0]);
    let finds = || {
        vec![
            "sanctuary.lamp.1".to_string(),
            "sanctuary.sip.1".to_string(),
        ]
    };
    vec![
        Build {
            name: "A bare (Lv0, no charm, sword)",
            level: Level::default(),
            worn: vec![],
            finds: vec![],
            tree: tree(0),
            weapon: W::Sword,
            sub: None,
            shield: false,
            rally: 0,
            bare: false,
            style: Style::Plain,
            flinch: None,
            kit: Kit::NONE,
            swaps: false,
        },
        // 첫 도착(0127): 잔불 ≈ 280 = 레벨 셋, 성소 탑의 귀 + 문지기의 손 + 마을 상자의 꿰맨 천, 등잔·한 모금, 패시브 칸 둘.
        Build {
            name: "B first arrival (Lv3 life1/might2, Ear+Hand+Cloth, lamp+sip, Riposte2)",
            level: Level {
                life: 1,
                stamina: 0,
                might: 2,
            },
            worn: vec![Charm::Ear, Charm::Hand, Charm::Cloth],
            finds: finds(),
            tree: tree(2),
            weapon: W::Sword,
            sub: None,
            shield: false,
            rally: 0,
            bare: false,
            style: Style::Plain,
            flinch: None,
            kit: Kit::NONE,
            swaps: false,
        },
        // 둘째 판 이후(문지기 핵 둘·패시브 칸 넷): 힘 3단(강타 +1).
        Build {
            name: "C later run (Lv5 life2/might3, Ear+Hand+Cloth, lamp+sip, Riposte4)",
            level: Level {
                life: 2,
                stamina: 0,
                might: 3,
            },
            worn: vec![Charm::Ear, Charm::Hand, Charm::Cloth],
            finds: finds(),
            tree: tree(4),
            weapon: W::Sword,
            sub: None,
            shield: false,
            rally: 0,
            bare: false,
            style: Style::Plain,
            flinch: None,
            kit: Kit::NONE,
            swaps: false,
        },
        // 정원 도착(0185): 문지기 둘·마을의 잔불 — 레벨 일곱, 패시브 칸 여섯.
        Build {
            name: "D garden arrival (Lv7 life3/might4, Ear+Hand+Cloth, lamp+sip, Riposte5)",
            level: Level {
                life: 3,
                stamina: 0,
                might: 4,
            },
            worn: vec![Charm::Ear, Charm::Hand, Charm::Cloth],
            finds: finds(),
            tree: tree(5),
            weapon: W::Sword,
            sub: None,
            shield: false,
            rally: 0,
            bare: false,
            style: Style::Plain,
            flinch: None,
            kit: Kit::NONE,
            swaps: false,
        },
        // 작업층 도달(0216 W1): 문지기 셋 — 레벨 열, 힘 5단(평타 +10), 패시브 칸 여섯.
        Build {
            name: "E workings arrival (Lv10 life4/stamina1/might5, Ear+Hand+Cloth, lamp+sip, Riposte6)",
            level: Level {
                life: 4,
                stamina: 1,
                might: 5,
            },
            worn: vec![Charm::Ear, Charm::Hand, Charm::Cloth],
            finds: finds(),
            tree: tree(6),
            weapon: W::Sword,
            sub: None,
            shield: false,
            rally: 0,
            bare: false,
            style: Style::Plain,
            flinch: None,
            kit: Kit::NONE,
            swaps: false,
        },
    ]
}

/// 성소에 닿아 문지기 앞에 선 몸(0270 D 필드 보스 모의 — "성소에 갓 닿은 몸"): 잔불 ≈ 150 = 레벨 둘, 탑의 귀, 등잔·한 모금,
/// 패시브 칸 하나. 첫 도착 몸(B — 마을에 닿은 몸)보다 한 걸음 앞.
pub fn sanctuary_build() -> Build {
    Build {
        name: "S sanctuary, at the gate (Lv2 life1/might1, Ear, lamp+sip, Riposte1)",
        level: Level {
            life: 1,
            stamina: 0,
            might: 1,
        },
        worn: vec![Charm::Ear],
        finds: vec![
            "sanctuary.lamp.1".to_string(),
            "sanctuary.sip.1".to_string(),
        ],
        tree: Tree::from_counts([0, 1, 0]),
        weapon: crate::weapons::Id::Sword,
        sub: None,
        shield: false,
        rally: 0,
        bare: false,
        style: Style::Plain,
        flinch: None,
        kit: Kit::NONE,
        swaps: false,
    }
}

/// 갱도를 마친 몸(0352 뱀장어 모의의 "한 지역 뒤의 몸"): 작업층 도달(E — 레벨 열)에서 한 지역의 잔불만큼 더 — 레벨 열넷
/// (생명 5 · 기력 4 · 힘 5 — 0404: 힘 6은 깊은 단이라 옛 상한으로 고쳤다), 패시브 칸 일곱. 장신구는 그대로(그 지역의 것은 싸움의 수에 닿지 않는다).
pub fn after_workings_build() -> Build {
    Build {
        name:
            "F past the workings (Lv14 life5/stamina4/might5, Ear+Hand+Cloth, lamp+sip, Riposte7)",
        level: Level {
            life: 5,
            stamina: 4,
            might: 5,
        },
        worn: vec![Charm::Ear, Charm::Hand, Charm::Cloth],
        finds: vec![
            "sanctuary.lamp.1".to_string(),
            "sanctuary.sip.1".to_string(),
        ],
        tree: Tree::from_counts([0, 7, 0]),
        weapon: crate::weapons::Id::Sword,
        sub: None,
        shield: false,
        rally: 0,
        bare: false,
        style: Style::Plain,
        flinch: None,
        kit: Kit::NONE,
        swaps: false,
    }
}

/// 필드 보스 모의(0270 D): 고요한 사슴 — 성소에 갓 닿은 몸(S)은 드물게(25~40%), 둘째 지역을 마친 몸(D — 정원 도착)은
/// 대개(70~85%) 이기게, 싸움은 60~90초. 돌리기: `cargo test stag_fight_length -- --ignored --nocapture`
/// (`SIM_BOSS_HP`로 체력을 훑는다).
#[test]
#[ignore]
fn stag_fight_length() {
    let t = Tuning::default();
    let runs = 120;
    let all = builds();
    let bs = [
        all[0].clone(),
        sanctuary_build(),
        all[1].clone(),
        all[3].clone(),
    ];
    for b in &bs {
        let dummy = fight_vs(Kind::Stag, true, b, 1.0, 1, &t).secs;
        println!("\n## Stag — {} (dummy: {dummy:.1}s)", b.name);
        println!(
            "p    | win  | secs(win) | taken | flasks | hp left | parries | cut | dmg plain/opened"
        );
        let ps: &[f32] = if std::env::var("SIM_QUICK").is_ok() {
            &[0.5, 0.7]
        } else {
            &[0.25, 0.5, 0.7, 0.85, 1.0]
        };
        for &p in ps {
            let m = summary(Kind::Stag, b, p, runs, &t);
            println!(
                "{p:.2} | {:>3.0}% | {:>9.1} | {:>5.1} | {:>6.2} | {:>7.1} | {:>7.1} | {:>3.1} | {:.0}%/{:.0}%",
                m.win * 100.0, m.secs, m.taken, m.flasks, m.left, m.parries, m.interrupted,
                m.share.0 * 100.0, m.share.1 * 100.0
            );
        }
    }
}

/// 모의 장치가 사슴의 수를 읽는다: 다 받아내는 봇은 문지기 앞의 몸으로도 이긴다(원판에서 물러나고 뿌리 줄을 비킨다).
#[test]
fn a_perfect_bot_beats_the_stag() {
    let t = Tuning::default();
    let f = fight_vs(Kind::Stag, false, &sanctuary_build(), 1.0, 1, &t);
    assert!(f.won, "{f:?}");
    assert!(f.parries > 0);
}

/// 필드 보스 모의(0349): 집 진 집게 — 사슴과 같은 띠(반쯤 받아내는 p 0.5에서 약한 쪽 25~40% · 센 쪽 70~85%, 싸움 60~90초)를
/// 한 지역 뒤의 몸으로: 마을을 갓 마친 몸(D — 정원 도착)은 드물게, 셋째 지역을 마친 몸(E — 갱도 도착)은 대개 이기게.
/// 마을에 갓 닿은 몸(B) · 다시 온 몸(C)은 견줌으로만. 돌리기: `cargo test hermit_fight_length -- --ignored --nocapture`
/// (`SIM_BOSS_HP`로 체력을 훑는다, `SIM_QUICK`이면 p 둘만).
#[test]
#[ignore]
fn hermit_fight_length() {
    let t = Tuning::default();
    let runs = 120;
    let all = builds();
    for b in &all[1..] {
        let dummy = fight_vs(Kind::Hermit, true, b, 1.0, 1, &t).secs;
        println!("\n## Hermit — {} (dummy: {dummy:.1}s)", b.name);
        println!(
            "p    | win  | secs(win) | taken | flasks | hp left | parries | cut | dmg plain/opened/reflect"
        );
        let ps: &[f32] = if std::env::var("SIM_QUICK").is_ok() {
            &[0.5, 0.7]
        } else {
            &[0.25, 0.5, 0.7, 0.85, 1.0]
        };
        for &p in ps {
            let m = summary(Kind::Hermit, b, p, runs, &t);
            println!(
                "{p:.2} | {:>3.0}% | {:>9.1} | {:>5.1} | {:>6.2} | {:>7.1} | {:>7.1} | {:>3.1} | {:.0}%/{:.0}%/{:.0}%",
                m.win * 100.0, m.secs, m.taken, m.flasks, m.left, m.parries, m.interrupted,
                m.share.0 * 100.0, m.share.1 * 100.0, m.share.2 * 100.0
            );
        }
    }
}

/// 모의 장치가 집게의 수를 읽는다: 다 받아내는 봇은 마을을 마친 몸으로 이긴다(쓸기는 받아치고, 조각은 되돌리고, 숨은 동안
/// 계속 쳐 자세를 깨고, 집째 도는 원판에서는 물러난다).
#[test]
fn a_perfect_bot_beats_the_hermit() {
    let t = Tuning::default();
    let f = fight_vs(Kind::Hermit, false, &builds()[3], 1.0, 1, &t);
    assert!(f.won, "{f:?}");
    assert!(f.parries > 0 && f.dmg_opened > 0);
}

/// 필드 보스 모의(0351): 씨앗 굴리기 — 사슴의 띠(반쯤 받아내는 p 0.5에서 약한 쪽 25~40% · 센 쪽 70~85%, 싸움 60~90초)를 정원을
/// 도는 몸(D — 정원 도착)과 한 지역 뒤의 몸(E — 작업층 도착)으로. 손은 셋(`Seed`): 가리지 않고 틈마다 · 씨앗부터 · 몸만.
/// 띠는 가리지 않는 손으로 맞추고, 씨앗부터 · 몸만은 둘 다 길이 되는지(어느 쪽도 함정이 아닌지)를 본다. 돌리기:
/// `cargo test roller_fight_length -- --ignored --nocapture`(`SIM_BOSS_HP`로 체력을 훑는다, `SIM_QUICK`이면 p 둘만).
#[test]
#[ignore]
fn roller_fight_length() {
    let t = Tuning::default();
    let runs = 120;
    let all = builds();
    for b in &all[3..] {
        for plan in [Seed::Any, Seed::First, Seed::Spare] {
            println!("\n## Roller — {} — {plan:?}", b.name);
            println!(
                "p    | win  | secs(win) | taken | flasks | hp left | parries | rolls | seed broken | dmg plain/opened"
            );
            let ps: &[f32] = if std::env::var("SIM_QUICK").is_ok() {
                &[0.5, 0.7]
            } else {
                &[0.25, 0.5, 0.7, 0.85, 1.0]
            };
            for &p in ps {
                let fs: Vec<Fight> = (0..runs)
                    .map(|s| roller_fight(b, p, s + 1, plan, &t))
                    .collect();
                let broke = fs.iter().filter(|f| f.roused).count() as f32 / runs as f32;
                let m = sum_of(fs);
                println!(
                    "{p:.2} | {:>3.0}% | {:>9.1} | {:>5.1} | {:>6.2} | {:>7.1} | {:>7.1} | {:>5.1} | {:>10.0}% | {:.0}%/{:.0}%",
                    m.win * 100.0, m.secs, m.taken, m.flasks, m.left, m.parries, m.uses[0],
                    broke * 100.0, m.share.0 * 100.0, m.share.1 * 100.0
                );
            }
        }
    }
}

/// 필드 보스 모의(0352): 고인 물의 뱀장어 — 갱도를 도는 몸(E — 작업층 도달)은 드물게(25~40%), 한 지역 뒤의 몸(F)은 대개
/// (70~85%) 이기게. `cargo test eel_fight_length -- --ignored --nocapture`(`SIM_BOSS_HP`로 체력을 훑는다, `SIM_QUICK`이면 p 둘만).
#[test]
#[ignore]
fn eel_fight_length() {
    let t = Tuning::default();
    let runs = 120;
    for b in [builds().remove(4), after_workings_build()] {
        println!("\n## Eel — {}", b.name);
        println!(
            "p    | win  | secs(win) | taken | flasks | hp left | parries | roused | dmg plain/opened"
        );
        let ps: &[f32] = if std::env::var("SIM_QUICK").is_ok() {
            &[0.5, 0.7]
        } else {
            &[0.25, 0.5, 0.7, 0.85, 1.0]
        };
        for &p in ps {
            let fs: Vec<Fight> = (0..runs).map(|s| eel_fight(&b, p, s + 1, &t)).collect();
            let roused = fs.iter().filter(|f| f.roused).count() as f32 / runs as f32;
            let m = sum_of(fs);
            println!(
                "{p:.2} | {:>3.0}% | {:>9.1} | {:>5.1} | {:>6.2} | {:>7.1} | {:>7.1} | {:>5.0}% | {:.0}%/{:.0}%",
                m.win * 100.0, m.secs, m.taken, m.flasks, m.left, m.parries, roused * 100.0,
                m.share.0 * 100.0, m.share.1 * 100.0
            );
        }
    }
}

/// 필드 보스 모의(0384): 소리 삼키는 달팽이 — 울림이 머무는 곳에 갓 닿은 몸(F — 작업층을 지난 몸)은 드물게(25~40%) 이기게,
/// 싸움은 60~90초(뒤의 지역이 없어 센 쪽의 몸은 없다 — p가 오르면 얼마나 오르는지만 본다).
/// `cargo test snail_fight_length -- --ignored --nocapture`(`SIM_BOSS_HP`로 체력을 훑는다, `SIM_QUICK`이면 p 둘만).
#[test]
#[ignore]
fn snail_fight_length() {
    let t = Tuning::default();
    let runs = 120;
    for b in [builds().remove(4), after_workings_build()] {
        println!("\n## Snail — {}", b.name);
        println!(
            "p    | win  | secs(win) | taken | flasks | hp left | parries | roused | dmg plain/opened"
        );
        let ps: &[f32] = if std::env::var("SIM_QUICK").is_ok() {
            &[0.5, 0.7]
        } else {
            &[0.25, 0.5, 0.7, 0.85, 1.0]
        };
        for &p in ps {
            let fs: Vec<Fight> = (0..runs).map(|s| snail_fight(&b, p, s + 1, &t)).collect();
            let roused = fs.iter().filter(|f| f.roused).count() as f32 / runs as f32;
            let m = sum_of(fs);
            println!(
                "{p:.2} | {:>3.0}% | {:>9.1} | {:>5.1} | {:>6.2} | {:>7.1} | {:>7.1} | {:>5.0}% | {:.0}%/{:.0}%",
                m.win * 100.0, m.secs, m.taken, m.flasks, m.left, m.parries, roused * 100.0,
                m.share.0 * 100.0, m.share.1 * 100.0
            );
        }
    }
}

/// 필드 보스 모의(0386): 뿌리 뜯는 굴벌레 — 뿌리의 안쪽에 갓 닿은 몸(F — 작업층을 지난 몸, 뒤의 지역이 없어 센 쪽의 몸은 없다)이
/// 달팽이와 비슷하게 이기게(땅속 동안은 칠 수 없어 싸움이 길다 — p가 오르면 얼마나 오르는지를 본다).
/// `cargo test borer_fight_length -- --ignored --nocapture`(`SIM_BOSS_HP`로 체력을 훑는다, `SIM_QUICK`이면 p 둘만).
#[test]
#[ignore]
fn borer_fight_length() {
    let t = Tuning::default();
    let runs = 120;
    for b in [builds().remove(4), after_workings_build()] {
        println!("\n## Borer — {}", b.name);
        println!(
            "p    | win  | secs(win) | taken | flasks | hp left | parries | roused | dmg plain/opened"
        );
        let ps: &[f32] = if std::env::var("SIM_QUICK").is_ok() {
            &[0.5, 0.7]
        } else {
            &[0.25, 0.5, 0.7, 0.85, 1.0]
        };
        for &p in ps {
            let fs: Vec<Fight> = (0..runs).map(|s| borer_fight(&b, p, s + 1, &t)).collect();
            let roused = fs.iter().filter(|f| f.roused).count() as f32 / runs as f32;
            let m = sum_of(fs);
            println!(
                "{p:.2} | {:>3.0}% | {:>9.1} | {:>5.1} | {:>6.2} | {:>7.1} | {:>7.1} | {:>5.0}% | {:.0}%/{:.0}%",
                m.win * 100.0, m.secs, m.taken, m.flasks, m.left, m.parries, roused * 100.0,
                m.share.0 * 100.0, m.share.1 * 100.0
            );
        }
    }
}

/// 필드 보스 모의(0388 9절 5): 실 먹는 좀벌레 — 빈 자리에 갓 닿은 몸(F — 작업층을 지난 몸, 뒤의 지역이 없어 센 쪽의 몸은
/// 없다)이 굴벌레 · 달팽이와 비슷하게 이기게. `cargo test moth_fight_length -- --ignored --nocapture`(`SIM_BOSS_HP`로 체력을
/// 훑는다, `SIM_QUICK`이면 p 둘만).
#[test]
#[ignore]
fn moth_fight_length() {
    let t = Tuning::default();
    let runs = 120;
    for b in [builds().remove(4), after_workings_build()] {
        println!("\n## Moth — {}", b.name);
        println!(
            "p    | win  | secs(win) | taken | flasks | hp left | parries | roused | dmg plain/opened"
        );
        let ps: &[f32] = if std::env::var("SIM_QUICK").is_ok() {
            &[0.5, 0.7]
        } else {
            &[0.25, 0.5, 0.7, 0.85, 1.0]
        };
        for &p in ps {
            let fs: Vec<Fight> = (0..runs).map(|s| moth_fight(&b, p, s + 1, &t)).collect();
            let roused = fs.iter().filter(|f| f.roused).count() as f32 / runs as f32;
            let m = sum_of(fs);
            println!(
                "{p:.2} | {:>3.0}% | {:>9.1} | {:>5.1} | {:>6.2} | {:>7.1} | {:>7.1} | {:>5.0}% | {:.0}%/{:.0}%",
                m.win * 100.0, m.secs, m.taken, m.flasks, m.left, m.parries, roused * 100.0,
                m.share.0 * 100.0, m.share.1 * 100.0
            );
        }
    }
}

#[test]
#[ignore]
fn knot_fight_length() {
    let t = Tuning::default();
    let runs = 120;
    for b in [builds().remove(4), after_workings_build()] {
        println!("\n## Knot — {}", b.name);
        println!(
            "p    | win  | secs(win) | taken | flasks | hp left | parries | roused | dmg plain/opened"
        );
        let ps: &[f32] = if std::env::var("SIM_QUICK").is_ok() {
            &[0.5, 0.7]
        } else {
            &[0.25, 0.5, 0.7, 0.85, 1.0]
        };
        for &p in ps {
            let fs: Vec<Fight> = (0..runs).map(|s| knot_fight(&b, p, s + 1, &t)).collect();
            let roused = fs.iter().filter(|f| f.roused).count() as f32 / runs as f32;
            let m = sum_of(fs);
            println!(
                "{p:.2} | {:>3.0}% | {:>9.1} | {:>5.1} | {:>6.2} | {:>7.1} | {:>7.1} | {:>5.0}% | {:.0}%/{:.0}%",
                m.win * 100.0, m.secs, m.taken, m.flasks, m.left, m.parries, roused * 100.0,
                m.share.0 * 100.0, m.share.1 * 100.0
            );
        }
    }
}

/// 수액 찾는 사슴벌레의 체력을 잰다(0390 9절 5) — 기둥이 있는 터와 없는 터를 나란히. 돌리기:
/// `cargo test beetle_fight_length -- --ignored --nocapture`(`SIM_BOSS_HP`로 체력을 훑는다, `SIM_QUICK`이면 p 둘만).
#[test]
#[ignore]
fn beetle_fight_length() {
    let t = Tuning::default();
    let runs = 60;
    let ps: &[f32] = if std::env::var("SIM_QUICK").is_ok() {
        &[0.5, 0.7]
    } else {
        &[0.25, 0.5, 0.7, 0.85, 1.0]
    };
    // 몸 둘 × 터 둘 — 넷을 나란히 잰다(판마다 씨앗이 고정이라 값은 그대로다).
    let table = |b: &Build, pillars: bool| {
        let mut out = format!("\n## Beetle (pillars {pillars}) — {}\n", b.name);
        out += "p    | win  | secs(win) | taken | flasks | hp left | parries | roused | pillars\n";
        for &p in ps {
            let fs: Vec<Fight> = (0..runs)
                .map(|s| beetle_fight(b, p, s + 1, pillars, &t))
                .collect();
            let roused = fs.iter().filter(|f| f.roused).count() as f32 / runs as f32;
            let broke = fs.iter().map(|f| f.pillars).sum::<u32>() as f32 / runs as f32;
            let m = sum_of(fs);
            out += &format!(
                "{p:.2} | {:>3.0}% | {:>9.1} | {:>5.1} | {:>6.2} | {:>7.1} | {:>7.1} | {:>5.0}% | {broke:.1}\n",
                m.win * 100.0,
                m.secs,
                m.taken,
                m.flasks,
                m.left,
                m.parries,
                roused * 100.0
            );
        }
        out
    };
    let bodies = [builds().remove(4), after_workings_build()];
    std::thread::scope(|s| {
        let runs: Vec<_> = bodies
            .iter()
            .flat_map(|b| [false, true].map(|pillars| (b, pillars)))
            .map(|(b, pillars)| {
                let table = &table;
                s.spawn(move || table(b, pillars))
            })
            .collect();
        for r in runs {
            print!("{}", r.join().unwrap());
        }
    });
}

/// 마른 우물지기의 체력 · 틈을 잰다(0390 9절 4) — 물을 쓰는 손과 한 번도 쓰지 않는 손을 나란히. 돌리기:
/// `cargo test well_fight_length -- --ignored --nocapture`(`SIM_BOSS_HP`로 체력을 훑는다, `SIM_QUICK`이면 p 둘만).
#[test]
#[ignore]
fn well_fight_length() {
    let t = Tuning::default();
    let runs = 60;
    let ps: &[f32] = if std::env::var("SIM_QUICK").is_ok() {
        &[0.5, 0.7]
    } else {
        &[0.25, 0.5, 0.7, 0.85, 1.0]
    };
    // 몸 둘 × 손 둘 — 넷을 나란히 잰다(판마다 씨앗이 고정이라 값은 그대로다).
    let table = |b: &Build, plan: Seed| {
        let mut out = format!("\n## Wellkeeper ({plan:?}) — {}\n", b.name);
        out += "p    | win  | secs(win) | taken | flasks | hp left | parries | roused\n";
        for &p in ps {
            let fs: Vec<Fight> = (0..runs)
                .map(|s| well_fight(b, p, s + 1, plan, &t))
                .collect();
            let roused = fs.iter().filter(|f| f.roused).count() as f32 / runs as f32;
            let m = sum_of(fs);
            out += &format!(
                "{p:.2} | {:>3.0}% | {:>9.1} | {:>5.1} | {:>6.2} | {:>7.1} | {:>7.1} | {:>5.0}%\n",
                m.win * 100.0,
                m.secs,
                m.taken,
                m.flasks,
                m.left,
                m.parries,
                roused * 100.0
            );
        }
        out
    };
    let bodies = [builds().remove(4), after_workings_build()];
    std::thread::scope(|s| {
        let runs: Vec<_> = bodies
            .iter()
            .flat_map(|b| [Seed::Any, Seed::Water].map(|plan| (b, plan)))
            .map(|(b, plan)| {
                let table = &table;
                s.spawn(move || table(b, plan))
            })
            .collect();
        for r in runs {
            print!("{}", r.join().unwrap());
        }
    });
}

/// 놓지 못한 실의 싸움 길이를 잰다(0392 9절 5 · 11절) — 받아치는 손과 받아치기를 쓰지 않는 손을 나란히: 걸린 시간 · 풀린 칸 ·
/// 뻗어 온 가닥 · 붙잡힌 수 · 마디마다 펴진 때. 과녁은 앞 문지기와 같은 길이(`knot_fight_length` · `well_fight_length`). 돌리기:
/// `cargo test hold_fight_length -- --ignored --nocapture`(`SIM_QUICK`이면 p 둘만).
#[test]
#[ignore]
fn hold_fight_length() {
    let t = Tuning::default();
    let runs = 60;
    let ps: &[f32] = if std::env::var("SIM_QUICK").is_ok() {
        &[0.5, 0.7]
    } else {
        &[0.25, 0.5, 0.7, 0.85, 1.0]
    };
    let b = after_workings_build();
    // 기억 넷을 다 이긴 손(0392 9절 8 — 여덟 칸)도 나란히 잰다.
    for (hand, loose) in [
        (HoldHand::Parry, 0u8),
        (HoldHand::Strike, 0),
        (HoldHand::Parry, 0b1111),
        (HoldHand::Strike, 0b1111),
    ] {
        println!(
            "\n## Holdfast ({hand:?}, {} cells) — {}",
            crate::tuning::HOLD_KNOTS as u32 * crate::tuning::HOLD_CELLS as u32
                - loose.count_ones(),
            b.name
        );
        println!(
            "p    | win  | secs(win) | taken | flasks | cells left | pulls | caught | parries | struck | unfolded at (wins)"
        );
        for &p in ps {
            let fs: Vec<HoldFight> = (0..runs)
                .map(|s| hold_fight_after(loose, hand, &b, p, s + 1, &t))
                .collect();
            let n = fs.len() as f32;
            let avg = |f: &dyn Fn(&HoldFight) -> f32| fs.iter().map(f).sum::<f32>() / n;
            let wins: Vec<&HoldFight> = fs.iter().filter(|f| f.fight.won).collect();
            let wn = wins.len().max(1) as f32;
            let at: Vec<String> = (0..crate::tuning::HOLD_KNOTS)
                .map(|k| {
                    format!(
                        "{:.0}",
                        wins.iter().map(|f| f.unfolded[k]).sum::<f32>() / wn
                    )
                })
                .collect();
            println!(
                "{p:.2} | {:>3.0}% | {:>9.1} | {:>5.1} | {:>6.2} | {:>10.1} | {:>5.1} | {:>6.1} | {:>7.1} | {:>6.1} | {}",
                wins.len() as f32 / n * 100.0,
                wins.iter().map(|f| f.fight.secs).sum::<f32>() / wn,
                avg(&|f| f.fight.taken as f32),
                avg(&|f| f.fight.flasks as f32),
                avg(&|f| f.fight.boss_hp_left as f32),
                avg(&|f| f.pulls as f32),
                avg(&|f| f.caught as f32),
                avg(&|f| f.fight.parries as f32),
                avg(&|f| f.struck as f32),
                at.join(" / ")
            );
        }
    }
}

/// 기억의 자리(0392 9절 8)의 싸움 길이: 기억 넷을 빌드 F("past the workings" — 마지막 싸움을 잰 몸)로 잰다. 과녁은 같은 몸의 앞 문지기
/// (마른 우물지기 p 0.7에서 약 100초)의 반쯤. 체력은 넷이 같은 값 `MEMORY_HP` 하나다 — `SIM_BOSS_HP=…`로 훑는다.
/// 돌리기: `cargo test --release memory_fight_length -- --ignored --nocapture`
#[test]
#[ignore]
fn memory_fight_length() {
    let t = Tuning::default();
    let runs = 60;
    let ps: &[f32] = if std::env::var("SIM_QUICK").is_ok() {
        &[0.5, 0.7]
    } else {
        &[0.25, 0.5, 0.7, 0.85, 1.0]
    };
    let b = after_workings_build();
    for def in crate::stage::STAGES
        .iter()
        .filter(|d| !d.memories.is_empty())
    {
        for m in def.memories {
            let dummy = memory_fight(m.kind, true, &b, 1.0, 1, &t).secs;
            println!("\n## Memory {:?} — {} (dummy: {dummy:.1}s)", m.kind, b.name);
            println!("p    | win  | secs(win) | taken | flasks | hp left | parries");
            for &p in ps {
                let s = sum_of(
                    (0..runs)
                        .map(|s| memory_fight(m.kind, false, &b, p, s + 1, &t))
                        .collect(),
                );
                println!(
                    "{p:.2} | {:>3.0}% | {:>9.1} | {:>5.1} | {:>6.2} | {:>7.1} | {:>7.1}",
                    s.win * 100.0,
                    s.secs,
                    s.taken,
                    s.flasks,
                    s.left,
                    s.parries
                );
            }
        }
    }
}

/// 0392 9절 8: 기억 넷은 제 터의 장치 없이 맨바닥에서 선다 — 다 받아내는 봇은 넷을 모두 이기고(제 수를 쓰는 싸움이 끝까지 간다),
/// 기억 넷을 다 이긴 손의 마지막 싸움은 여덟 칸이다(열두 칸에서 넷이 빠진다) — 어느 손으로도 끝난다.
#[test]
fn a_perfect_bot_beats_each_memory_on_bare_ground_and_then_eight_cells() {
    let t = Tuning::default();
    let b = after_workings_build();
    for def in crate::stage::STAGES
        .iter()
        .filter(|d| !d.memories.is_empty())
    {
        for m in def.memories {
            let f = memory_fight(m.kind, false, &b, 1.0, 1, &t);
            assert!(f.won, "{:?}: {f:?}", m.kind);
            assert!(f.secs > 8.0, "{:?} falls in a few blows: {f:?}", m.kind);
        }
    }
    for hand in [HoldHand::Parry, HoldHand::Strike] {
        let all = hold_fight(hand, &b, 1.0, 1, &t);
        let after = hold_fight_after(0b1111, hand, &b, 1.0, 1, &t);
        assert!(all.fight.won && after.fight.won, "{hand:?}");
        assert_eq!((all.cells, after.cells), (12, 8), "{hand:?}");
        assert!(after.fight.secs < all.fight.secs, "{hand:?}");
    }
}

/// 0392 5절 시험 ① · ②: 놓지 못한 실은 받아치기를 한 번도 쓰지 않고 끝난다(가닥을 비킨 뒤 팽팽한 가닥을 친다 — 열두 칸이 모두
/// 그렇게 풀린다), 받아치는 손으로도 끝난다. 다 해내는 봇은 어느 손이든 피해가 0이다 — 고리는 넘고 줄은 비킨다. 2단계를 거쳐 끝난다.
#[test]
fn a_perfect_bot_lets_the_thread_go_with_or_without_a_parry_and_takes_no_harm() {
    let t = Tuning::default();
    let b = after_workings_build();
    let strike = hold_fight(HoldHand::Strike, &b, 1.0, 1, &t);
    assert!(strike.fight.won && strike.fight.roused, "{strike:?}");
    assert_eq!(strike.fight.parries, 0, "never a parry");
    assert_eq!((strike.cells, strike.struck), (12, 12));
    assert_eq!((strike.fight.taken, strike.caught), (0, 0), "{strike:?}");
    let parry = hold_fight(HoldHand::Parry, &b, 1.0, 1, &t);
    assert!(parry.fight.won && parry.fight.roused, "{parry:?}");
    assert_eq!((parry.cells, parry.fight.parries), (12, 12));
    assert_eq!((parry.fight.taken, parry.caught), (0, 0), "{parry:?}");
    // 가닥 하나에 한 칸 — 열두 칸에 가닥 열둘.
    assert_eq!((parry.pulls, strike.pulls), (12, 12));
}

/// 아무것도 못 해내는 손은 한 칸도 풀지 못하고 쓰러진다 — 시간이 풀어 주지 않는다(0392 5절 시험 ④의 앞).
#[test]
fn a_bot_that_never_answers_loosens_nothing() {
    let t = Tuning::default();
    let f = hold_fight(HoldHand::Parry, &after_workings_build(), 0.0, 1, &t);
    assert!(!f.fight.won);
    assert_eq!((f.cells, f.fight.boss_hp_left), (0, 12));
    assert!(f.caught > 0 && f.fight.taken > 0);
}

/// 모의 장치가 마른 우물지기의 수를 읽는다: 다 받아내는 봇은 물을 한 번도 열지 않아도 이기고(0390 7절 — 쓰면 유리할 뿐), 열어도 이긴다.
#[test]
fn a_perfect_bot_beats_the_wellkeeper_with_or_without_water() {
    let t = Tuning::default();
    for plan in [Seed::Any, Seed::Water] {
        let f = well_fight(&after_workings_build(), 1.0, 1, plan, &t);
        assert!(f.won && f.roused && f.parries > 0, "{plan:?}: {f:?}");
    }
}

/// 모의 장치가 다시 맺힌 매듭의 수를 읽는다: 다 받아내는 봇은 작업층을 지난 몸으로 이긴다 — 빈 자리는 치지 않고 매듭을 하나씩
/// 끊고, 당기는 줄에서 비키고, 휘두름을 받아치고, 빈 자리의 고리는 넘는다.
#[test]
fn a_perfect_bot_beats_the_knot_one_strand_at_a_time() {
    let t = Tuning::default();
    let f = knot_fight(&after_workings_build(), 1.0, 1, &t);
    assert!(f.won && f.roused, "{f:?}");
    assert!(f.parries > 0);
}

/// 수액 찾는 사슴벌레(0390 9절 5)는 기둥을 쓰지 않아도 이긴다 — 기둥은 틈이지 열쇠가 아니다.
#[test]
fn a_perfect_bot_beats_the_beetle_with_or_without_the_pillars() {
    let t = Tuning::default();
    for pillars in [false, true] {
        let f = beetle_fight(&after_workings_build(), 1.0, 1, pillars, &t);
        assert!(f.won, "pillars {pillars}: {} hp left", f.boss_hp_left);
    }
}

/// 모의 장치가 좀벌레의 수를 읽는다: 다 받아내는 봇은 작업층을 지난 몸으로 이긴다 — 미끄러지는 돌진을 받아치고, 뱉는 실먼지는
/// 빠져나온다.
#[test]
fn a_perfect_bot_beats_the_moth_on_bare_ground() {
    let t = Tuning::default();
    let f = moth_fight(&after_workings_build(), 1.0, 1, &t);
    assert!(f.won && f.roused, "{f:?}");
    assert!(f.parries > 0);
}

/// 모의 장치가 굴벌레의 수를 읽는다: 다 받아내는 봇은 작업층을 지난 몸으로 이긴다 — 땅속은 치지 않고, 솟는 흙은 물러나 비키고,
/// 갉는 돌진을 받아친다.
#[test]
fn a_perfect_bot_beats_the_borer_between_its_burrows() {
    let t = Tuning::default();
    let f = borer_fight(&after_workings_build(), 1.0, 1, &t);
    assert!(f.won && f.roused, "{f:?}");
    assert!(f.parries > 0);
}

/// 모의 장치가 달팽이의 수를 읽는다: 다 받아내는 봇은 작업층을 지난 몸으로 이긴다 — 판 위의 달팽이는 치지 않고 물러나 들이받기를
/// 받아치고, 판 밖으로 나온 달팽이를 치고, 내뱉는 고리는 넘는다.
#[test]
fn a_perfect_bot_beats_the_snail_by_drawing_it_off_its_plate() {
    let t = Tuning::default();
    let f = snail_fight(&after_workings_build(), 1.0, 1, &t);
    assert!(f.won && f.roused, "{f:?}");
    assert!(f.parries > 0);
}

/// 모의 장치가 뱀장어의 수를 읽는다: 다 받아내는 봇은 갱도를 도는 몸으로 이긴다 — 물가에 서서 물기를 받아치고(긴 틈), 꼬리 쓸기는
/// 물러나고, 뿜는 원판은 빠져나온다. 물에 들어서지 않는다(싸움 내내 마른 땅).
#[test]
fn a_perfect_bot_beats_the_eel_from_the_shore() {
    let t = Tuning::default();
    let b = &builds()[4];
    let f = eel_fight(b, 1.0, 1, &t);
    assert!(f.won && f.roused, "{f:?}");
    assert!(f.parries > 0);
    assert!(f.taken == 0, "nothing lands on a perfect read: {f:?}");
}

/// 모의 장치가 씨앗 굴리기의 수를 읽는다: 다 받아내는 봇은 정원에 닿은 몸으로 이긴다 — 씨앗부터 깨는 손(2단계까지 간다)도,
/// 씨앗을 아끼는 손(씨앗이 온전한 채 몸만 쳐서)도. 구르는 씨앗은 비키고 걷어차기 · 맨몸 돌진은 받아친다.
#[test]
fn a_perfect_bot_beats_the_roller_through_the_seed_or_around_it() {
    let t = Tuning::default();
    let b = &builds()[3];
    let f = roller_fight(b, 1.0, 1, Seed::First, &t);
    assert!(f.won && f.roused, "seed first: {f:?}");
    assert!(f.parries > 0);
    let f = roller_fight(b, 1.0, 1, Seed::Spare, &t);
    assert!(f.won && !f.roused, "body only: {f:?}");
    assert!(f.parries > 0);
    assert!(roller_fight(b, 1.0, 1, Seed::Any, &t).won);
}

/// 숨기의 값(0349 — `HERMIT_HIDE` · `HERMIT_HIDE_ROUSED` · `HERMIT_HIDE_POISE`)을 잰다: 빈 자세 막대에서 숨기 시작한 집게를
/// 몸마다 평타로만 (ㄱ) 쉬지 않고 칠 때 · (ㄴ) 앞의 반만 치고 멈출 때 — 깨졌나, 몇 초에 깨졌나, 숨기가 끝날 때 막대가 얼마였나.
/// 돌리기: `cargo test hermit_hide_probe -- --ignored --nocapture`
#[test]
#[ignore]
fn hermit_hide_probe() {
    let t = Tuning::default();
    for b in &builds() {
        println!("\n## {}", b.name);
        for roused in [false, true] {
            for stop_at in [f32::MAX, 0.5] {
                let (pried, at, frac, hp_lost) = hide_once(b, roused, stop_at, &t);
                println!(
                    "phase {} · {} | pried {pried} at {at:.2}s | bar at end {:.0}% | hp lost {hp_lost}",
                    if roused { 2 } else { 1 },
                    if stop_at > 1.0 { "keep hitting" } else { "stop halfway" },
                    frac * 100.0
                );
            }
        }
    }
}

/// 숨기 한 번(`hermit_hide_probe` · 시험): 몸 `b`가 붙어 선 채 숨기 시작한 집게를 평타로 친다 — 숨기 길이의 `stop_at` 몫이 지나면
/// 멈춘다. (깨졌나, 깨진 초, 숨기가 끝날 때의 막대 몫, 깎인 체력).
fn hide_once(b: &Build, roused: bool, stop_at: f32, t: &Tuning) -> (bool, f32, f32, i32) {
    let mut w = World::new("sim", 18.0);
    let _prog = arm(&mut w, b);
    let boss = w.spawn(Kind::Hermit, vec3(0.0, 0.0, -2.4));
    w.enemies[boss].roused = roused;
    w.enemies[boss].hide_now();
    let hp = w.enemies[boss].hp;
    let len = w.enemies[boss].tele_dur();
    let (mut tick, mut frac) = (0, 0.0);
    loop {
        tick += 1;
        let e = &w.enemies[boss];
        let secs = tick as f32 / 60.0;
        if e.stance.broken > 0.0 {
            return (true, secs, 1.0, hp - e.hp);
        }
        if std::env::var("SIM_TRACE").is_ok() && (e.stance.frac - frac).abs() > 1e-4 {
            eprintln!(
                "  t={secs:.2} hide {:.2} bar {:.0}%",
                e.hide.unwrap_or(-1.0),
                e.stance.frac * 100.0
            );
        }
        if !e.hidden() || tick > 60 * 10 {
            return (false, secs, frac, hp - e.hp);
        }
        frac = e.stance.frac;
        let mut a = Actions::default();
        if w.lock.is_none() {
            a.lock = true;
        }
        let gap = (e.pos - w.player.pos).length() - e.radius - PLAYER_RADIUS;
        if gap > close_gap(&w, t) {
            a.move_dir = vec2(0.0, 1.0);
        }
        let busy = !matches!(w.player.state, PState::Idle | PState::Attack { .. });
        if secs <= len * stop_at && gap <= 1.6 && !busy {
            a.attack = true;
        }
        w.step(&a, t);
    }
}

#[test]
#[ignore]
fn bellkeeper_fight_length() {
    let t = Tuning::default();
    let runs = 40;
    for (kind, bs) in [
        (Kind::Warden, &builds()[..3]),
        (Kind::Bellkeeper, &builds()[..4]),
        (Kind::Mossward, &builds()[2..4]),
        (Kind::Overseer, &builds()[3..]),
    ] {
        for b in bs {
            let dummy = fight_vs(kind, true, b, 1.0, 1, &t).secs;
            println!("\n## {kind:?} — {} (dummy: {dummy:.1}s)", b.name);
            println!("p    | win  | secs(win) | taken | flasks | hp left | parries | cut | dmg plain/opened/reflect");
            for p in [0.0, 0.25, 0.5, 0.7, 0.85, 1.0] {
                let m = summary(kind, b, p, runs, &t);
                println!(
                    "{p:.2} | {:>3.0}% | {:>9.1} | {:>5.1} | {:>6.2} | {:>7.1} | {:>7.1} | {:>3.1} | {:.0}%/{:.0}%/{:.0}%",
                    m.win * 100.0, m.secs, m.taken, m.flasks, m.left, m.parries, m.interrupted,
                    m.share.0 * 100.0, m.share.1 * 100.0, m.share.2 * 100.0
                );
            }
        }
    }
}

/// 보조특성 모의(0272 1b): 같은 몸·같은 씨앗으로 보조무기 슬롯만 바꿔 싸움 길이를 견준다 — 어느 보조특성도 싸움을 4% 넘게
/// 줄이지 않아야 한다. 봇은 평타 콤보만 친다(스킬·바꿔 들기 없음): 기력 회복(검)·자세 피해(망치)는 이 모의에 그대로 들고,
/// 속성 게이지(지팡이)·스킬 쿨타임(활)·등의 장전(쇠뇌)은 0으로 나온다(쓰는 길이 없다 — 상한은 문서에 셈으로 적는다).
/// 돌리기: `cargo test sub_trait_fight_length -- --ignored --nocapture`
#[test]
#[ignore]
fn sub_trait_fight_length() {
    use crate::weapons::Id as W;
    let t = Tuning::default();
    // 짧은 싸움(문지기 15~20초)은 판마다 한두 번의 주고받음이 몇 %라 60판으로는 흔들린다 — `SIM_RUNS=300`으로 좁힌다.
    let runs = std::env::var("SIM_RUNS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(60);
    let all = builds();
    let with = |b: &Build, weapon: W, sub: Option<W>| Build {
        weapon,
        sub,
        ..b.clone()
    };
    for (kind, bi) in [
        (Kind::Warden, 1),
        (Kind::Bellkeeper, 1),
        (Kind::Bellkeeper, 3),
        (Kind::Mossward, 3),
    ] {
        let b = &all[bi];
        for (main, subs) in [
            (
                W::Sword,
                &[
                    W::Hammer,
                    W::Staff,
                    W::Bow,
                    W::Crossbow,
                    W::Spear,
                    W::Daggers,
                ][..],
            ),
            (W::Hammer, &[W::Sword, W::Spear][..]),
            (W::Staff, &[W::Sword, W::Hammer, W::Spear][..]),
            // 0272 2단계: 창(주무기로도).
            (W::Spear, &[W::Sword, W::Hammer][..]),
            // 0274 ③: 쌍단검(주무기로) · 쌍단검을 멘 검(손버릇 — 잔불만이라 0%여야 한다).
            (W::Daggers, &[W::Sword][..]),
        ] {
            let base = with(b, main, None);
            let d0 = fight_vs(kind, true, &base, 1.0, 1, &t).secs;
            println!(
                "\n## {kind:?} — {} — main {main:?} (dummy {d0:.1}s)",
                b.name
            );
            println!("sub      | dummy    | p    | win  | secs(win) | Δsecs");
            for p in [0.5, 0.7, 0.85] {
                let m0 = summary(kind, &base, p, runs, &t);
                println!(
                    "none     | {d0:>6.1}s  | {p:.2} | {:>3.0}% | {:>9.1} |",
                    m0.win * 100.0,
                    m0.secs
                );
                for &sub in subs {
                    let sb = with(b, main, Some(sub));
                    let d = fight_vs(kind, true, &sb, 1.0, 1, &t).secs;
                    let m = summary(kind, &sb, p, runs, &t);
                    println!(
                        "{:<8} | {d:>6.1}s {:>+5.1}% | {p:.2} | {:>3.0}% | {:>9.1} | {:>+5.1}%",
                        format!("{sub:?}"),
                        (d / d0 - 1.0) * 100.0,
                        m.win * 100.0,
                        m.secs,
                        (m.secs / m0.secs - 1.0) * 100.0
                    );
                }
            }
        }
    }
}

/// 보조특성은 모의에 든다: 망치를 멘 검의 몸은 자세 피해가 늘어 있다(능력치를 합치는 한 곳을 지난다).
#[test]
fn the_sim_carries_the_sub_weapons_trait() {
    let t = Tuning::default();
    let b = Build {
        sub: Some(crate::weapons::Id::Hammer),
        ..builds()[0].clone()
    };
    let with = fight_vs(Kind::Warden, true, &b, 1.0, 1, &t);
    let without = fight_vs(Kind::Warden, true, &builds()[0], 1.0, 1, &t);
    assert!(with.won && without.won);
    assert!(
        with.secs <= without.secs,
        "{} vs {}",
        with.secs,
        without.secs
    );
}

/// 모의 장치가 살아 있나: 다 받아내는 봇은 맨몸으로도 이긴다.
#[test]
fn a_perfect_bot_beats_the_bellkeeper_bare_handed_with_a_sword() {
    let t = Tuning::default();
    let f = fight(&builds()[0], 1.0, 1, &t);
    assert!(f.won, "{f:?}");
    assert!(f.parries > 0);
}

/// 바꾸는 손(0293): 보조무기가 있으면 봇이 바꿔 들고 교체 공격을 내며, 바꾸지 않는 봇(`swaps` 거짓 — 0293 전의 줄)은 한 번도 바꾸지
/// 않는다. 바꿔 든 뒤의 능력치는 앱처럼 새로 든 무기를 따른다(`sim_swapped` — 주무기 · 보조무기를 맞바꾼 기록의 능력치).
#[test]
fn the_swapping_bot_swaps_and_strikes_and_the_old_bot_never_does() {
    use crate::skills::Id as Sk;
    use crate::weapons::Id as W;
    let t = Tuning::default();
    let kit = Kit {
        skills: Some([Sk::Hex, Sk::Word]),
        rank: 3,
        rb: true,
        guard: true,
        sub_skills: Some([Sk::Quake, Sk::Toll]),
        ..Kit::NONE
    };
    let b = Build {
        weapon: W::Wand,
        sub: Some(W::Hammer),
        kit,
        swaps: true,
        ..builds()[1].clone()
    };
    let f = fight(&b, 0.7, 1, &t);
    assert!(f.uses.swaps > 0 && f.uses.strikes > 0, "{f:?}");
    let old = fight(
        &Build {
            swaps: false,
            ..b.clone()
        },
        0.7,
        1,
        &t,
    );
    assert_eq!((old.uses.swaps, old.uses.strikes), (0, 0));
    // 앱의 몫: 바꿔 든 뒤의 능력치 = 맞바꾼 기록의 능력치(바꾸기 전과는 다르다 — 보조특성이 맞바뀐다).
    let mut w = World::new("sim", 18.0);
    let mut prog = arm(&mut w, &b);
    let before = w.stats;
    let to = w.swap_weapons().expect("a sub to swap to");
    sim_swapped(&mut w, &mut prog, to);
    assert_eq!((prog.weapon, prog.sub), (Some(W::Hammer), Some(W::Wand)));
    assert_eq!(w.stats, sim_stats(&prog));
    assert_ne!(w.stats, before);
}

#[test]
#[ignore]
fn jump_curve() {
    let t = Tuning::default();
    let mut w = World::new("sim", 18.0);
    let mut a = Actions {
        jump: true,
        ..Default::default()
    };
    for i in 0..50 {
        w.step(&a, &t);
        a.jump = false;
        println!("{i:>2} {:.3} {:?}", w.player.air, w.player.state);
    }
}

/// 보조특성의 값 고르기(0272 1b — 한손검의 기력 회복 `SIM_REGEN` · 망치의 자세 피해 `SIM_POISE` · 2단계 창의 최대 기력 `SIM_STAMINA`): 무기 셋으로, 가장 짧은 싸움
/// (문지기)까지 — 배를 바꿔 가며 같은 씨앗으로 견준다(보조무기 없이 능력치에 바로 얹는다).
/// 돌리기: `SIM_REGEN=1.04 SIM_RUNS=300 cargo test --release sub_knob_probe -- --ignored --nocapture`
#[test]
#[ignore]
fn sub_knob_probe() {
    use crate::weapons::Id as W;
    let t = Tuning::default();
    let runs = std::env::var("SIM_RUNS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(120);
    let all = builds();
    for (kind, bi) in [
        (Kind::Warden, 1),
        (Kind::Bellkeeper, 1),
        (Kind::Mossward, 3),
    ] {
        for main in [W::Sword, W::Hammer, W::Staff] {
            let b = Build {
                weapon: main,
                ..all[bi].clone()
            };
            let d = fight_vs(kind, true, &b, 1.0, 1, &t).secs;
            let row: Vec<String> = [0.5, 0.7, 0.85]
                .into_iter()
                .map(|p| {
                    let m = summary(kind, &b, p, runs, &t);
                    format!(
                        "{:.2}/{:.0}% (parries {:.1}, opened {:.0}%)",
                        m.secs,
                        m.win * 100.0,
                        m.parries,
                        m.share.1 * 100.0
                    )
                })
                .collect();
            println!("{kind:?} {main:?} dummy {d:.2} | {}", row.join(" | "));
        }
    }
}

/// 0274 ② 종류 모의: 한손검 · 망치(한손 3연타) · 망치와 방패 · 재기를 쓰는 한손검 · 망치를 멘 한손검(보조특성 = 등잔 회복량) · 쌍단검(0274 ③)을
/// 같은 몸·같은 씨앗으로 — 문지기(첫 도착 B) · 종지기(B) · 이끼 덮인 문지기(정원 도착 D). 성공률 0.5 · 0.7 · 0.85.
/// 돌리기: `SIM_RUNS=300 cargo test --release class_fight_probe -- --ignored --nocapture`
#[test]
#[ignore]
fn class_fight_probe() {
    use crate::weapons::Id as W;
    let t = Tuning::default();
    let runs = std::env::var("SIM_RUNS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(120);
    let all = builds();
    for (kind, bi) in [
        (Kind::Warden, 1),
        (Kind::Bellkeeper, 1),
        (Kind::Mossward, 3),
    ] {
        let b = &all[bi];
        let v = |name: &'static str, weapon: W, sub: Option<W>, shield: bool, rally: u8| Build {
            name,
            weapon,
            sub,
            shield,
            rally,
            ..b.clone()
        };
        let variants = [
            v("sword", W::Sword, None, false, 0),
            v("sword+rally1", W::Sword, None, false, 1),
            v("sword+rally5", W::Sword, None, false, 5),
            v("sword/sub hammer", W::Sword, Some(W::Hammer), false, 0),
            v("hammer", W::Hammer, None, false, 0),
            v("hammer+shield", W::Hammer, None, true, 0),
            v("hammer/sub sword", W::Hammer, Some(W::Sword), false, 0),
            // 0274 ③: 쌍단검(주무기 · 보조무기로).
            v("daggers", W::Daggers, None, false, 0),
            v("daggers/sub sword", W::Daggers, Some(W::Sword), false, 0),
            v("sword/sub daggers", W::Sword, Some(W::Daggers), false, 0),
            // 0274 ④: 대검(주무기 · 보조무기로) · 휘청 줄임을 걷은 대검(그것이 싸움을 얼마나 줄이나).
            v("greatsword", W::Greatsword, None, false, 0),
            Build {
                flinch: Some(1.0),
                ..v("gs no steady", W::Greatsword, None, false, 0)
            },
            v(
                "greatsword/sub sword",
                W::Greatsword,
                Some(W::Sword),
                false,
                0,
            ),
            v(
                "sword/sub greatsw.",
                W::Sword,
                Some(W::Greatsword),
                false,
                0,
            ),
            // 다 모은 강공격의 덤(대검을 멘 보조특성)은 쥐어 모으는 손에서만 — 강공격의 손으로도 잰다.
            Build {
                style: Style::Heavy,
                ..v("sword heavy-hand", W::Sword, None, false, 0)
            },
            Build {
                style: Style::Heavy,
                ..v(
                    "sword heavy/sub gs",
                    W::Sword,
                    Some(W::Greatsword),
                    false,
                    0,
                )
            },
            // 0274 ⑤: 낫(주무기 · 보조무기로 · 방패와 · 빈 손).
            v("scythe", W::Scythe, None, false, 0),
            v("scythe+shield", W::Scythe, None, true, 0),
            v("scythe/sub sword", W::Scythe, Some(W::Sword), false, 0),
            v("sword/sub scythe", W::Sword, Some(W::Scythe), false, 0),
            Build {
                bare: true,
                ..v("scythe empty", W::Scythe, None, false, 0)
            },
            // 0274 ⑥: 완드(주무기 · 보조무기로 · 방패와(0281부터 한손 — 이 봇은 막지 않아 쥔 꼴만, 막는 손은 `multiclass_shield_probe`) ·
            // 빈 손). 봇은 RB를 쓰지 않는다 — 주된 공격인 저주탄은 재지 못한다.
            v("wand", W::Wand, None, false, 0),
            v("wand+shield", W::Wand, None, true, 0),
            v("wand/sub sword", W::Wand, Some(W::Sword), false, 0),
            v("sword/sub wand", W::Sword, Some(W::Wand), false, 0),
            Build {
                bare: true,
                ..v("wand empty", W::Wand, None, false, 0)
            },
        ];
        println!("\n## {kind:?} — {}", b.name);
        println!("variant          | dummy  | p    | win  | secs(win) | taken | flasks");
        // `SIM_ONLY=wand` — 이름에 그 글이 든 줄만(0274 ⑥ — 한 종류만 다시 잴 때).
        let only = std::env::var("SIM_ONLY").ok();
        for bv in &variants {
            if only.as_deref().is_some_and(|o| !bv.name.contains(o)) {
                continue;
            }
            let d = fight_vs(kind, true, bv, 1.0, 1, &t).secs;
            for p in [0.5, 0.7, 0.85] {
                let m = summary(kind, bv, p, runs, &t);
                println!(
                    "{:<16} | {d:>5.1}s | {p:.2} | {:>3.0}% | {:>9.1} | {:>5.1} | {:>5.2}",
                    bv.name,
                    m.win * 100.0,
                    m.secs,
                    m.taken,
                    m.flasks
                );
            }
        }
    }
}

/// 0276 빈 손의 결 모의: 같은 무기로 보조무기 슬롯을 비운 몸(빈 손) · 무기를 멘 몸 · 방패를 든 몸을 같은 씨앗으로 — 기준은 "빈 손이
/// 가장 좋은 보조무기 조합보다 어느 싸움도 4% 넘게 빠르지 않다". 봇의 손을 결에 맞춘다(그림자 걸음 = 구르는 손 · 두 손 내려베기와
/// 이어 꿰뚫기 = 강공격의 손 · 기도하는 손 = 보통 손이 마시는 등잔). 지팡이의 칸 · 활 · 쇠뇌는 봇이 원거리를 쓰지 않아 재지 못한다.
/// 돌리기: `SIM_RUNS=300 cargo test --release bare_hand_probe -- --ignored --nocapture`
#[test]
#[ignore]
fn bare_hand_probe() {
    use crate::weapons::Id as W;
    let t = Tuning::default();
    let runs = std::env::var("SIM_RUNS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(60);
    let only = std::env::var("SIM_ONLY").ok();
    let all = builds();
    // (주무기, 봇의 손, 견줄 보조무기 슬롯 — None = 방패)
    let rows: [(W, Style, &[Option<W>]); 14] = [
        (
            W::Sword,
            Style::Plain,
            &[Some(W::Hammer), Some(W::Spear), Some(W::Daggers), None],
        ),
        (
            W::Sword,
            Style::Heavy,
            &[Some(W::Hammer), Some(W::Spear), Some(W::Daggers), None],
        ),
        (
            W::Hammer,
            Style::Plain,
            &[Some(W::Sword), Some(W::Spear), None],
        ),
        (W::Spear, Style::Plain, &[Some(W::Sword), Some(W::Hammer)]),
        (W::Spear, Style::Heavy, &[Some(W::Sword), Some(W::Hammer)]),
        (W::Daggers, Style::Plain, &[Some(W::Sword), Some(W::Hammer)]),
        (W::Daggers, Style::Dodge, &[Some(W::Sword), Some(W::Hammer)]),
        (W::Staff, Style::Plain, &[Some(W::Sword), Some(W::Hammer)]),
        // 0274 ④: 대검(남김없이 휘두른다 — 분노가 두 배로 차고 가득이면 평타가 끝나지 않는다).
        (
            W::Greatsword,
            Style::Plain,
            &[Some(W::Sword), Some(W::Hammer), Some(W::Daggers)],
        ),
        (
            W::Greatsword,
            Style::Heavy,
            &[Some(W::Sword), Some(W::Hammer), Some(W::Daggers)],
        ),
        // 0274 ⑤: 낫(땅을 짚는 손 — 뿌리 스킬 · 가시 씨앗의 범위: 봇은 스킬 · RB를 쓰지 않아 0이어야 한다).
        (
            W::Scythe,
            Style::Plain,
            &[Some(W::Sword), Some(W::Hammer), Some(W::Daggers), None],
        ),
        (
            W::Scythe,
            Style::Heavy,
            &[Some(W::Sword), Some(W::Hammer), Some(W::Daggers), None],
        ),
        // 0274 ⑥: 완드(계약의 표 — 저주탄으로 쓰러뜨린 적만: 봇은 RB를 쓰지 않아 0이어야 한다). 0281부터 방패와 들지만 이 봇은 막지 않아
        // 방패 줄을 두지 않는다 — 방패와의 견줌은 `multiclass_shield_probe`(막고 들이받는 봇).
        (
            W::Wand,
            Style::Plain,
            &[Some(W::Sword), Some(W::Hammer), Some(W::Daggers)],
        ),
        (
            W::Wand,
            Style::Heavy,
            &[Some(W::Sword), Some(W::Hammer), Some(W::Daggers)],
        ),
    ];
    let mut worst: f32 = f32::MIN;
    for (kind, bi) in [
        (Kind::Warden, 1),
        (Kind::Bellkeeper, 1),
        (Kind::Mossward, 3),
    ] {
        let b = &all[bi];
        for (main, style, subs) in rows {
            if only
                .as_deref()
                .is_some_and(|o| !format!("{main:?}").eq_ignore_ascii_case(o))
            {
                continue;
            }
            let mk = |sub: Option<W>, shield: bool, bare: bool| Build {
                weapon: main,
                sub,
                shield,
                bare,
                style,
                ..b.clone()
            };
            println!("\n## {kind:?} — {} — {main:?} / {style:?}", b.name);
            println!("off hand       | p    | win  | secs(win) | Δ vs best");
            for p in [0.5, 0.7, 0.85] {
                let bare = summary(kind, &mk(None, false, true), p, runs, &t);
                let mut best = f32::MAX;
                let mut lines = Vec::new();
                for &sub in subs {
                    let m = summary(kind, &mk(sub, sub.is_none(), false), p, runs, &t);
                    best = best.min(m.secs);
                    let name = sub.map_or("shield".to_string(), |w| format!("{w:?}"));
                    lines.push(format!(
                        "{name:<14} | {p:.2} | {:>3.0}% | {:>9.1} |",
                        m.win * 100.0,
                        m.secs
                    ));
                }
                let d = (best - bare.secs) / best * 100.0;
                worst = worst.max(d);
                for l in lines {
                    println!("{l}");
                }
                println!(
                    "{:<14} | {p:.2} | {:>3.0}% | {:>9.1} | {:+.1}% faster",
                    "EMPTY",
                    bare.win * 100.0,
                    bare.secs,
                    d
                );
            }
        }
    }
    println!("\nworst: the empty hand is {worst:+.1}% faster than the best off hand");
}

/// 0281 멀티클래스 모의: 방패를 든 한손 무기가 무기 트리와 방패 트리를 함께 쓰게 된 뒤 — 한손 종류(한손검 · 망치 · 낫 · 완드)마다
/// 세 장비(보조무기 미장착 = 빈 손의 결 · 가장 좋은 보조무기 · 방패)를 같은 몸 · 같은 씨앗으로 네 싸움(보스 종지기 · 필드 보스 사슴 ·
/// 정예 무리 · 잡몹 스물)에서 견준다. 봇은 사람처럼 쓴다(`Kit`): 종류의 스킬 둘 · RB · 방패면 막고 놓아 들이받기(던지는 무기면 던지기).
/// 패링을 놓친 공격에는 모든 줄이 같은 둘째 손을 쓴다 — 방패면 막고 놓아 들이받기, 없으면 구르기(`Kit::guard`).
/// 방패 줄은 셋: "shield old"(0281 전 — 방패 트리의 스킬 둘만: 막아치기 · 방패 돌진) · "shield class"(종류의 스킬 둘 — 무기 트리를 다
/// 쓰는 방패) · "shield mix"(종류의 첫 스킬 + 막아치기). 기준(사장 2026-11-27): 장착하나 안 하나 밸런스가 맞아야 한다 — 어느 장비도
/// 모든 싸움의 모든 잣대(이긴 몫 · 이긴 판의 싸움 초 · 받은 피해)에서 앞서지 않는다(끝의 "dominance" 줄). 봇은 무기 교체를 하지 않아
/// 보조무기 줄은 보조특성만 받는다(교체 공격 · 둘째 스킬 한 쌍은 재지 못한다) — 0276과 같은 한계.
/// 돌리기: `SIM_RUNS=60 cargo test --release multiclass_shield_probe -- --ignored --nocapture`
/// (`SIM_P=0.5` 성공률 · `SIM_GUARD=0.9` 막는 굴림 · `SIM_ONLY=wand` 한 종류만)
#[test]
#[ignore]
fn multiclass_shield_probe() {
    use crate::scenario::Scenario;
    use crate::skills::Id as Sk;
    use crate::weapons::Id as W;
    let t = Tuning::default();
    let runs: u64 = std::env::var("SIM_RUNS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(40);
    let p: f32 = std::env::var("SIM_P")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0.7);
    let only = std::env::var("SIM_ONLY").ok();
    // `SIM_GEAR=shield` — 이름에 그 글이 든 장비 줄만(방패의 수를 훑을 때 — 방패 없는 줄은 그 수와 상관없다).
    let gear_only = std::env::var("SIM_GEAR").ok();
    // 진단(0297): `SIM_NO_RUSH=1` = 막고 놓아도 들이받지 않는다(`Kit::no_rush`).
    let no_rush = std::env::var("SIM_NO_RUSH").is_ok();
    // 진단(0297): `SIM_RUSH_HAND=1` = 방패 줄이 틈마다 다 모아 들이받는다(`Kit::rush_hand`).
    let rush_hand = std::env::var("SIM_RUSH_HAND").is_ok();
    let all = builds();
    #[derive(Clone, Copy, Debug)]
    enum Bout {
        Boss(Kind),
        Pack(Scenario),
    }
    let bouts: [(&str, Bout, usize); 4] = [
        ("bellkeeper (B)", Bout::Boss(Kind::Bellkeeper), 1),
        ("stag field boss (D)", Bout::Boss(Kind::Stag), 3),
        ("elite pack (B)", Bout::Pack(Scenario::Elites), 1),
        ("horde of 20 (B)", Bout::Pack(Scenario::Horde), 1),
    ];
    // (주무기, 종류의 스킬 둘, 견줄 보조무기)
    let classes: [(W, [Sk; 2], [W; 3]); 4] = [
        (
            W::Sword,
            [Sk::Whirl, Sk::Pommel],
            [W::Hammer, W::Daggers, W::Spear],
        ),
        (
            W::Hammer,
            [Sk::Quake, Sk::Toll],
            [W::Sword, W::Daggers, W::Spear],
        ),
        (
            W::Scythe,
            [Sk::Reap, Sk::Boomerang],
            [W::Sword, W::Hammer, W::Daggers],
        ),
        (
            W::Wand,
            [Sk::Hex, Sk::Word],
            [W::Sword, W::Hammer, W::Daggers],
        ),
    ];
    const RANK: u8 = 3;
    // 한 줄의 장비: 이름 · 보조무기 · 방패 · 빈 손 · 스킬.
    type Gear = (String, Option<W>, bool, bool, [Sk; 2]);
    let mut jobs: Vec<(usize, usize, Gear)> = Vec::new();
    for (ci, &(main, pair, subs)) in classes.iter().enumerate() {
        if only
            .as_deref()
            .is_some_and(|o| !format!("{main:?}").eq_ignore_ascii_case(o))
        {
            continue;
        }
        for bi in 0..bouts.len() {
            jobs.push((bi, ci, ("empty".into(), None, false, true, pair)));
            for s in subs {
                jobs.push((bi, ci, (format!("sub {s:?}"), Some(s), false, false, pair)));
            }
            jobs.push((
                bi,
                ci,
                ("shield old".into(), None, true, false, [Sk::Bash, Sk::Ram]),
            ));
            jobs.push((bi, ci, ("shield class".into(), None, true, false, pair)));
            jobs.push((
                bi,
                ci,
                ("shield mix".into(), None, true, false, [pair[0], Sk::Bash]),
            ));
        }
    }
    jobs.retain(|j| gear_only.as_deref().is_none_or(|o| j.2 .0.contains(o)));
    let run = |&(bi, ci, ref g): &(usize, usize, Gear)| -> Sum {
        let (_, bout, body) = bouts[bi];
        let (main, ..) = classes[ci];
        let b = Build {
            weapon: main,
            sub: g.1,
            shield: g.2,
            bare: g.3,
            kit: Kit {
                skills: Some(g.4),
                rank: RANK,
                rb: true,
                guard: true,
                keep: false,
                sub_skills: None,
                no_strike: false,
                no_rush,
                rush_hand,
            },
            ..all[body].clone()
        };
        sum_of(
            (0..runs)
                .map(|s| match bout {
                    Bout::Boss(k) => fight_vs(k, false, &b, p, s + 1, &t),
                    Bout::Pack(sc) => pack_fight(sc, &b, p, s + 1, &t),
                })
                .collect(),
        )
    };
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get());
    let next = std::sync::atomic::AtomicUsize::new(0);
    let out: Vec<std::sync::Mutex<Option<Sum>>> =
        jobs.iter().map(|_| std::sync::Mutex::new(None)).collect();
    std::thread::scope(|sc| {
        for _ in 0..threads {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(job) = jobs.get(i) else { break };
                let m = run(job);
                *out[i].lock().unwrap() = Some(m);
            });
        }
    });
    let sums: Vec<Sum> = out
        .into_iter()
        .map(|m| m.into_inner().unwrap().unwrap())
        .collect();
    // 이긴 판의 싸움 초를 이긴 몫으로 나눈 것(진 판은 다시 한다 — 이길 때까지 드는 초의 대강).
    let cost = |m: &Sum| {
        if m.win > 0.0 {
            m.secs / m.win
        } else {
            f32::INFINITY
        }
    };
    println!(
        "p = {p}, runs = {runs}, skill rank {RANK}, guard roll = {}",
        guard_p(p)
    );
    for (ci, &(main, pair, _)) in classes.iter().enumerate() {
        let rows: Vec<usize> = (0..jobs.len()).filter(|&i| jobs[i].1 == ci).collect();
        if rows.is_empty() {
            continue;
        }
        println!("\n## {main:?} — skills {pair:?}");
        // 줄 이름마다 싸움마다의 (이긴 몫, 초, 받은 피해).
        let mut table: Vec<(String, Vec<(f32, f32, f32)>)> = Vec::new();
        for (bi, (name, ..)) in bouts.iter().enumerate() {
            println!("\n### {name}");
            println!("gear          | win  | secs(win) | taken | secs/win | rolls guards rushes RB skills");
            let mine: Vec<usize> = rows.iter().copied().filter(|&i| jobs[i].0 == bi).collect();
            // 가장 좋은 보조무기(싸움마다 — 이길 때까지 드는 초가 가장 적은 것).
            let best_sub = mine
                .iter()
                .copied()
                .filter(|&i| jobs[i].2 .1.is_some())
                .min_by(|&x, &y| cost(&sums[x]).total_cmp(&cost(&sums[y])));
            for &i in &mine {
                let m = &sums[i];
                let tag = if Some(i) == best_sub { " *" } else { "" };
                println!(
                    "{:<13} | {:>3.0}% | {:>9.1} | {:>5.1} | {:>8.1} | {:>5.1} {:>5.1} {:>5.1} {:>5.1} {:>5.1}{tag}",
                    jobs[i].2 .0,
                    m.win * 100.0,
                    m.secs,
                    m.taken,
                    cost(m),
                    m.uses[0],
                    m.uses[1],
                    m.uses[2],
                    m.uses[3],
                    m.uses[4]
                );
                let key = if Some(i) == best_sub {
                    "best sub".to_string()
                } else if jobs[i].2 .1.is_some() {
                    continue;
                } else {
                    jobs[i].2 .0.clone()
                };
                match table.iter_mut().find(|(k, _)| *k == key) {
                    Some((_, v)) => v.push((m.win, m.secs, m.taken)),
                    None => table.push((key, vec![(m.win, m.secs, m.taken)])),
                }
            }
        }
        // 앞섬: 줄 A가 줄 B보다 모든 싸움의 모든 잣대에서 낫다(이긴 몫 ≥ · 초 ≤ · 받은 피해 ≤, 하나는 엄밀히).
        println!("\ndominance (A beats B on every measure in every fight):");
        let mut any = false;
        for (ka, va) in &table {
            for (kb, vb) in &table {
                if ka == kb || ka.starts_with("shield") && kb.starts_with("shield") {
                    continue;
                }
                let all_ge = va
                    .iter()
                    .zip(vb)
                    .all(|(x, y)| x.0 >= y.0 && (x.1 <= y.1 || y.1.is_nan()) && x.2 <= y.2);
                if all_ge {
                    any = true;
                    println!("  {ka} dominates {kb}");
                }
            }
        }
        if !any {
            println!("  none");
        }
    }
}

/// 지팡이는 마법이 먼저(0282 — 사장 "지팡이를 어떻게 할까" → "완드처럼 바꾼다"): 지팡이를 완드 · 한손검 곁에 두고 문지기 둘 · 정예 무리 ·
/// 잡몹 스물과 싸운다. 봇은 0281의 손(종류의 스킬 둘 3레벨 · 틈의 RB · 막거나 구르기) 그대로 — RB가 주된 공격인 종류
/// (`Quirks::rb_main`)는 틈에 칸이 있는 한 쏜다. 줄마다 이긴 몫 · 이긴 판의 초 · 받은 피해 · 이길 때까지의 초 · RB 수와 **준 피해의 몫**
/// (RB 탄 · 손의 타 · 나머지 = 스킬 · 속성, `World::tally`). 장비는 보조무기를 비운 것(빈 손의 결)과 쌍단검을 멘 것(보조특성이 잔불뿐이라
/// 싸움에 닿지 않는다 — 결이 없는 바탕). `keep` 줄은 캐스터의 거리(`Kit::keep` — 칸이 있으면 3~6 m에 서서 쏘고, 없으면 붙어 온 적만
/// 친다), 아닌 줄은 옛 봇(붙어서 치고 틈에 쏜다 — 사람의 캐스터 손보다 가깝게 싸운다).
/// 돌리기: `SIM_RUNS=40 cargo test --release staff_casts_first_probe -- --ignored --nocapture` (`SIM_P` 성공률, `SIM_ONLY=staff`)
#[test]
#[ignore]
fn staff_casts_first_probe() {
    use crate::scenario::Scenario;
    use crate::skills::Id as Sk;
    use crate::weapons::Id as W;
    let t = Tuning::default();
    let runs: u64 = std::env::var("SIM_RUNS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(40);
    let p: f32 = std::env::var("SIM_P")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0.7);
    let only = std::env::var("SIM_ONLY").ok();
    let all = builds();
    #[derive(Clone, Copy, Debug)]
    enum Bout {
        Boss(Kind),
        Pack(Scenario),
    }
    let bouts: [(&str, Bout, usize); 4] = [
        ("bellkeeper (B)", Bout::Boss(Kind::Bellkeeper), 1),
        ("stag field boss (D)", Bout::Boss(Kind::Stag), 3),
        ("elite pack (B)", Bout::Pack(Scenario::Elites), 1),
        ("horde of 20 (B)", Bout::Pack(Scenario::Horde), 1),
    ];
    let classes: [(W, [Sk; 2]); 3] = [
        (W::Staff, [Sk::Snow, Sk::Flare]),
        (W::Wand, [Sk::Hex, Sk::Word]),
        (W::Sword, [Sk::Whirl, Sk::Pommel]),
    ];
    // (이름, 보조무기, 빈 손, 캐스터의 거리 `Kit::keep` — RB가 주된 공격인 종류만 다르게 움직인다).
    let gears: [(&str, Option<W>, bool, bool); 4] = [
        ("empty", None, true, false),
        ("sub Daggers", Some(W::Daggers), false, false),
        ("empty keep", None, true, true),
        ("sub Dag keep", Some(W::Daggers), false, true),
    ];
    let mut jobs: Vec<(usize, usize, usize)> = Vec::new();
    for (ci, (main, _)) in classes.iter().enumerate() {
        if only
            .as_deref()
            .is_some_and(|o| !format!("{main:?}").eq_ignore_ascii_case(o))
        {
            continue;
        }
        for bi in 0..bouts.len() {
            for (gi, g) in gears.iter().enumerate() {
                let main = main.class().is_some_and(|c| c.def().quirks.rb_main);
                if g.3 && !main {
                    continue;
                }
                jobs.push((ci, bi, gi));
            }
        }
    }
    let run = |&(ci, bi, gi): &(usize, usize, usize)| -> Sum {
        let (_, bout, body) = bouts[bi];
        let (main, pair) = classes[ci];
        let (_, sub, bare, keep) = gears[gi];
        let b = Build {
            weapon: main,
            sub,
            shield: false,
            bare,
            kit: Kit {
                skills: Some(pair),
                rank: 3,
                rb: true,
                guard: true,
                keep,
                sub_skills: None,
                no_strike: false,
                no_rush: false,
                rush_hand: false,
            },
            ..all[body].clone()
        };
        sum_of(
            (0..runs)
                .map(|s| match bout {
                    Bout::Boss(k) => fight_vs(k, false, &b, p, s + 1, &t),
                    Bout::Pack(sc) => pack_fight(sc, &b, p, s + 1, &t),
                })
                .collect(),
        )
    };
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get());
    let next = std::sync::atomic::AtomicUsize::new(0);
    let out: Vec<std::sync::Mutex<Option<Sum>>> =
        jobs.iter().map(|_| std::sync::Mutex::new(None)).collect();
    std::thread::scope(|sc| {
        for _ in 0..threads {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(job) = jobs.get(i) else { break };
                let m = run(job);
                *out[i].lock().unwrap() = Some(m);
            });
        }
    });
    let cost = |m: &Sum| {
        if m.win > 0.0 {
            m.secs / m.win
        } else {
            f32::INFINITY
        }
    };
    println!(
        "p = {p}, runs = {runs}, skill rank 3, guard roll = {}",
        guard_p(p)
    );
    for (bi, (name, ..)) in bouts.iter().enumerate() {
        println!("\n### {name}");
        println!("weapon | gear         | win  | secs(win) | taken | secs/win | RB   | RB dmg | melee dmg");
        for (i, &(ci, b2, gi)) in jobs.iter().enumerate() {
            if b2 != bi {
                continue;
            }
            let m = out[i].lock().unwrap().take().unwrap();
            println!(
                "{:<6} | {:<12} | {:>3.0}% | {:>9.1} | {:>5.1} | {:>8.1} | {:>4.1} | {:>5.0}% | {:>8.0}%",
                format!("{:?}", classes[ci].0),
                gears[gi].0,
                m.win * 100.0,
                m.secs,
                m.taken,
                cost(&m),
                m.uses[3],
                m.source.0 * 100.0,
                m.source.1 * 100.0,
            );
        }
    }
}

/// 대검의 무게(0284 — 사장 판정 p-gs "연타하면 그냥 빠른데..?"): 대검을 검 · 망치 · 창 · 낫 곁에 두고 문지기 둘 · 정예 무리 · 잡몹 스물과
/// 싸운다, 성공률 0.7 · 0.5. 봇은 0281의 손(종류의 스킬 둘 3레벨 · 틈의 RB · 막거나 구르기) — 틈에는 평타를 틱마다 누른다(마구 누름 —
/// 박자에 맞추지 않는다). 장비는 보조무기를 비운 것(빈 손의 결 — 대검은 남김없이 휘두른다)과 쌍단검을 멘 것(결이 없는 바탕). 줄마다
/// 이긴 몫 · 이긴 판의 초 · 받은 피해 · 이길 때까지의 초 · 손의 타가 준 피해의 몫.
/// 돌리기: `SIM_RUNS=40 cargo test --release greatsword_weight_probe -- --ignored --nocapture` (`SIM_ONLY=greatsword`)
#[test]
#[ignore]
fn greatsword_weight_probe() {
    use crate::scenario::Scenario;
    use crate::skills::Id as Sk;
    use crate::weapons::Id as W;
    let t = Tuning::default();
    let runs: u64 = std::env::var("SIM_RUNS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(40);
    let only = std::env::var("SIM_ONLY").ok();
    let all = builds();
    #[derive(Clone, Copy, Debug)]
    enum Bout {
        Boss(Kind),
        Pack(Scenario),
    }
    let bouts: [(&str, Bout, usize); 4] = [
        ("bellkeeper (B)", Bout::Boss(Kind::Bellkeeper), 1),
        ("stag field boss (D)", Bout::Boss(Kind::Stag), 3),
        ("elite pack (B)", Bout::Pack(Scenario::Elites), 1),
        ("horde of 20 (B)", Bout::Pack(Scenario::Horde), 1),
    ];
    let classes: [(W, [Sk; 2]); 5] = [
        (W::Greatsword, [Sk::Whirl, Sk::Sunder]),
        (W::Sword, [Sk::Whirl, Sk::Pommel]),
        (W::Hammer, [Sk::Quake, Sk::Toll]),
        (W::Spear, [Sk::Skewer, Sk::Pole]),
        (W::Scythe, [Sk::Reap, Sk::Boomerang]),
    ];
    let gears: [(&str, Option<W>, bool); 2] = [
        ("empty", None, true),
        ("sub Daggers", Some(W::Daggers), false),
    ];
    let ps = [0.7f32, 0.5];
    let mut jobs: Vec<(usize, usize, usize, usize)> = Vec::new();
    for (ci, (main, _)) in classes.iter().enumerate() {
        if only
            .as_deref()
            .is_some_and(|o| !format!("{main:?}").eq_ignore_ascii_case(o))
        {
            continue;
        }
        for pi in 0..ps.len() {
            for bi in 0..bouts.len() {
                for gi in 0..gears.len() {
                    jobs.push((pi, bi, ci, gi));
                }
            }
        }
    }
    let run = |&(pi, bi, ci, gi): &(usize, usize, usize, usize)| -> Sum {
        let (_, bout, body) = bouts[bi];
        let (main, pair) = classes[ci];
        let (_, sub, bare) = gears[gi];
        let p = ps[pi];
        let b = Build {
            weapon: main,
            sub,
            shield: false,
            bare,
            kit: Kit {
                skills: Some(pair),
                rank: 3,
                rb: true,
                guard: true,
                keep: false,
                sub_skills: None,
                no_strike: false,
                no_rush: false,
                rush_hand: false,
            },
            ..all[body].clone()
        };
        sum_of(
            (0..runs)
                .map(|s| match bout {
                    Bout::Boss(k) => fight_vs(k, false, &b, p, s + 1, &t),
                    Bout::Pack(sc) => pack_fight(sc, &b, p, s + 1, &t),
                })
                .collect(),
        )
    };
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get());
    let next = std::sync::atomic::AtomicUsize::new(0);
    let out: Vec<std::sync::Mutex<Option<Sum>>> =
        jobs.iter().map(|_| std::sync::Mutex::new(None)).collect();
    std::thread::scope(|sc| {
        for _ in 0..threads {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(job) = jobs.get(i) else { break };
                let m = run(job);
                *out[i].lock().unwrap() = Some(m);
            });
        }
    });
    let cost = |m: &Sum| {
        if m.win > 0.0 {
            m.secs / m.win
        } else {
            f32::INFINITY
        }
    };
    println!("runs = {runs}, skill rank 3, mashing bot");
    for (pi, p) in ps.iter().enumerate() {
        for (bi, (name, ..)) in bouts.iter().enumerate() {
            println!("\n### p = {p} · {name}");
            println!("weapon     | gear        | win  | secs(win) | taken | secs/win | melee dmg");
            for (i, &(p2, b2, ci, gi)) in jobs.iter().enumerate() {
                if p2 != pi || b2 != bi {
                    continue;
                }
                let m = out[i].lock().unwrap().take().unwrap();
                println!(
                    "{:<10} | {:<11} | {:>3.0}% | {:>9.1} | {:>5.1} | {:>8.1} | {:>8.0}%",
                    format!("{:?}", classes[ci].0),
                    gears[gi].0,
                    m.win * 100.0,
                    m.secs,
                    m.taken,
                    cost(&m),
                    m.source.1 * 100.0,
                );
            }
        }
    }
}

/// 몽크(0286 — 사장 "맨손 일땐, 몽크도 넣어줘. 대신 몽크는 보조무기를 들수 없어." · 밸런스는 "방패 장착이나 미장착이나 밸런스가 맞아야"):
/// 몽크(맨손 — 보조무기 슬롯이 잠겨 늘 빈 손, 손바닥 치기와 할퀴기 또는 쓸어 차기 3레벨)를 한손검(빈 손 · 가장 좋은 보조무기 · 방패) · 쌍단검(빈 손 ·
/// 한손검을 멘 것) · 망치(빈 손 · 방패) 곁에 두고 문지기 둘 · 정예 무리 · 잡몹 스물과 싸운다 — 성공률 0.7 · 0.5, 이른 몸(B 첫 도착)과
/// 늦은 몸(E 작업층 도달). 봇은 0281의 손(종류의 스킬 둘 3레벨 · 틈의 RB · 막거나 구르기, 틈에는 평타를 틱마다 누른다 — 박자에 맞추지
/// 않는다). 줄마다 이긴 몫 · 이긴 판의 초 · 받은 피해 · 이길 때까지의 초, 끝에 몽크가 그 싸움의 종류마다 가장 좋은 줄들 사이에서 몇째인지.
/// 돌리기: `SIM_RUNS=40 cargo test --release monk_probe -- --ignored --nocapture` (`SIM_ONLY=fists` 같은 무기 이름)
#[test]
#[ignore]
fn monk_probe() {
    use crate::scenario::Scenario;
    use crate::skills::Id as Sk;
    use crate::weapons::Id as W;
    let t = Tuning::default();
    let runs: u64 = std::env::var("SIM_RUNS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(40);
    let only = std::env::var("SIM_ONLY").ok();
    let all = builds();
    #[derive(Clone, Copy, Debug)]
    enum Bout {
        Boss(Kind),
        Pack(Scenario),
    }
    let bouts: [(&str, Bout); 4] = [
        ("bellkeeper", Bout::Boss(Kind::Bellkeeper)),
        ("stag field boss", Bout::Boss(Kind::Stag)),
        ("elite pack", Bout::Pack(Scenario::Elites)),
        ("horde of 20", Bout::Pack(Scenario::Horde)),
    ];
    // (이름, 주무기, 스킬 둘, 보조무기, 방패, 빈 손)
    type Gear = (&'static str, W, [Sk; 2], Option<W>, bool, bool);
    let gears: [Gear; 11] = [
        (
            "monk p+r",
            W::Fists,
            [Sk::Palm, Sk::Rake],
            None,
            false,
            true,
        ),
        (
            "monk p+s",
            W::Fists,
            [Sk::Palm, Sk::Sweep],
            None,
            false,
            true,
        ),
        (
            "sword empty",
            W::Sword,
            [Sk::Whirl, Sk::Pommel],
            None,
            false,
            true,
        ),
        (
            "sword+hammer",
            W::Sword,
            [Sk::Whirl, Sk::Pommel],
            Some(W::Hammer),
            false,
            false,
        ),
        (
            "sword+dagger",
            W::Sword,
            [Sk::Whirl, Sk::Pommel],
            Some(W::Daggers),
            false,
            false,
        ),
        (
            "sword+spear",
            W::Sword,
            [Sk::Whirl, Sk::Pommel],
            Some(W::Spear),
            false,
            false,
        ),
        (
            "sword+shield",
            W::Sword,
            [Sk::Whirl, Sk::Pommel],
            None,
            true,
            false,
        ),
        (
            "dagger empty",
            W::Daggers,
            [Sk::Stitch, Sk::Slip],
            None,
            false,
            true,
        ),
        (
            "dagger+sword",
            W::Daggers,
            [Sk::Stitch, Sk::Slip],
            Some(W::Sword),
            false,
            false,
        ),
        (
            "hammer empty",
            W::Hammer,
            [Sk::Quake, Sk::Toll],
            None,
            false,
            true,
        ),
        (
            "hammer+shield",
            W::Hammer,
            [Sk::Quake, Sk::Toll],
            None,
            true,
            false,
        ),
    ];
    let bodies = [("B early", 1usize), ("E late", 4usize)];
    let ps = [0.7f32, 0.5];
    let mut jobs: Vec<(usize, usize, usize, usize)> = Vec::new();
    for (gi, g) in gears.iter().enumerate() {
        if only
            .as_deref()
            .is_some_and(|o| !format!("{:?}", g.1).eq_ignore_ascii_case(o))
        {
            continue;
        }
        for pi in 0..ps.len() {
            for bi in 0..bodies.len() {
                for oi in 0..bouts.len() {
                    jobs.push((pi, bi, oi, gi));
                }
            }
        }
    }
    let run = |&(pi, bi, oi, gi): &(usize, usize, usize, usize)| -> Sum {
        let (_, main, pair, sub, shield, bare) = gears[gi];
        let b = Build {
            weapon: main,
            sub,
            shield,
            bare,
            kit: Kit {
                skills: Some(pair),
                rank: 3,
                rb: true,
                guard: true,
                keep: false,
                sub_skills: None,
                no_strike: false,
                no_rush: false,
                rush_hand: false,
            },
            ..all[bodies[bi].1].clone()
        };
        let p = ps[pi];
        sum_of(
            (0..runs)
                .map(|s| match bouts[oi].1 {
                    Bout::Boss(k) => fight_vs(k, false, &b, p, s + 1, &t),
                    Bout::Pack(sc) => pack_fight(sc, &b, p, s + 1, &t),
                })
                .collect(),
        )
    };
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get());
    let next = std::sync::atomic::AtomicUsize::new(0);
    let out: Vec<std::sync::Mutex<Option<Sum>>> =
        jobs.iter().map(|_| std::sync::Mutex::new(None)).collect();
    std::thread::scope(|sc| {
        for _ in 0..threads {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(job) = jobs.get(i) else { break };
                let m = run(job);
                *out[i].lock().unwrap() = Some(m);
            });
        }
    });
    let sums: Vec<Sum> = out
        .into_iter()
        .map(|m| m.into_inner().unwrap().unwrap())
        .collect();
    let cost = |m: &Sum| {
        if m.win > 0.0 {
            m.secs / m.win
        } else {
            f32::INFINITY
        }
    };
    println!("runs = {runs}, skill rank 3, mashing bot, guard roll on");
    for (pi, p) in ps.iter().enumerate() {
        for (bi, (body, _)) in bodies.iter().enumerate() {
            for (oi, (bout, _)) in bouts.iter().enumerate() {
                println!("\n### p = {p} · {body} · {bout}");
                println!("gear          | win  | secs(win) | taken | secs/win");
                let mine: Vec<usize> = (0..jobs.len())
                    .filter(|&i| jobs[i].0 == pi && jobs[i].1 == bi && jobs[i].2 == oi)
                    .collect();
                for &i in &mine {
                    let m = &sums[i];
                    println!(
                        "{:<13} | {:>3.0}% | {:>9.1} | {:>5.1} | {:>8.1}",
                        gears[jobs[i].3].0,
                        m.win * 100.0,
                        m.secs,
                        m.taken,
                        cost(m)
                    );
                }
                // 종류마다 가장 좋은 줄(이길 때까지의 초)과 몽크의 자리.
                let best = |w: W| {
                    mine.iter()
                        .copied()
                        .filter(|&i| gears[jobs[i].3].1 == w)
                        .min_by(|&x, &y| cost(&sums[x]).total_cmp(&cost(&sums[y])))
                };
                let rows: Vec<(W, usize)> = [W::Fists, W::Sword, W::Daggers, W::Hammer]
                    .into_iter()
                    .filter_map(|w| best(w).map(|i| (w, i)))
                    .collect();
                if let Some(&(_, monk)) = rows.iter().find(|(w, _)| *w == W::Fists) {
                    let m = &sums[monk];
                    let others: Vec<&Sum> = rows
                        .iter()
                        .filter(|(w, _)| *w != W::Fists)
                        .map(|&(_, i)| &sums[i])
                        .collect();
                    let rank = 1 + others.iter().filter(|o| cost(o) < cost(m)).count();
                    let best_all = others
                        .iter()
                        .all(|o| m.win >= o.win && cost(m) <= cost(o) && m.taken <= o.taken);
                    let worst_all = others
                        .iter()
                        .all(|o| m.win <= o.win && cost(m) >= cost(o) && m.taken >= o.taken);
                    println!(
                        "monk: {rank} of {} by secs/win{}{}",
                        rows.len(),
                        if best_all {
                            " · BEST ON EVERY MEASURE"
                        } else {
                            ""
                        },
                        if worst_all {
                            " · WORST ON EVERY MEASURE"
                        } else {
                            ""
                        }
                    );
                }
            }
        }
    }
}

/// 잡몹의 한 대(0289 1 — 사장 "잡몹들 데미지가 너무 강력함.."): 지역마다 닿은 몸(성소 S · 마을 B · 정원 D · 작업층 E)이 그 지역 등급의
/// 잡몹 · 정예에게 한 대에 잃는 체력과 쓰러지기까지의 대 수를, 같은 몸이 문지기에게 맞는 대 수와 견준다. 한 대는 실제 월드의 맞음 길
/// (`wanderer_takes_hit`)로 잰다 — 적을 곁에 세우고 서 있기만 해 처음 잃은 체력. 끝에 떼 싸움(잡몹 스물 · 정예 무리, 그 몸의 등급 —
/// `SIM_TIER`)을 성공률 0.5 · 0.7로.
/// 돌리기: `SIM_RUNS=20 cargo test --release mob_blow_probe -- --ignored --nocapture`
#[test]
#[ignore]
fn mob_blow_probe() {
    use crate::enemy::Affix;
    use crate::scenario::Scenario;
    let t = Tuning::default();
    let runs: u64 = std::env::var("SIM_RUNS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(20);
    let all = builds();
    let bodies = [
        (sanctuary_build(), 1u8, "sanctuary"),
        (all[1].clone(), 2, "village"),
        (all[3].clone(), 3, "garden"),
        (all[4].clone(), 4, "workings"),
    ];
    // 곁에 선 적에게 처음 맞을 때 잃는 체력(20초 안에 못 맞으면 0).
    let blow = |b: &Build, kind: Kind, tier: u8, elite: bool| -> (i32, i32) {
        let mut w = World::new("sim", 18.0);
        arm(&mut w, b);
        let i = w.spawn(kind, vec3(0.0, 0.0, -2.0));
        w.enemies[i].set_tier(tier);
        if elite {
            w.enemies[i].make_elite(Affix::Hardened);
        }
        let hp0 = w.player.hp;
        for _ in 0..60 * 20 {
            w.step(&Actions::default(), &t);
            if w.player.hp < hp0 {
                return (hp0 - w.player.hp, w.player.max_hp);
            }
        }
        (0, w.player.max_hp)
    };
    let mobs = [
        Kind::Husk,
        Kind::Thorn,
        Kind::Shell,
        Kind::Pod,
        Kind::Repeater,
        Kind::Packbearer,
    ];
    println!("\n## one blow and hits to fall (region body at its region's tier)");
    println!("region    | max hp | mob blow (husk thorn shell pod repeater packbearer) | hits | elite | boss blow | boss hits");
    for (b, tier, region) in &bodies {
        let row: Vec<(i32, i32)> = mobs.iter().map(|&k| blow(b, k, *tier, false)).collect();
        let hp = row[0].1;
        let blows: Vec<String> = row.iter().map(|r| r.0.to_string()).collect();
        let mob = row.iter().map(|r| r.0).max().unwrap_or(0).max(1);
        let elite = blow(b, Kind::Husk, *tier, true).0.max(1);
        let boss = blow(b, Kind::Warden, 1, false).0.max(1);
        println!(
            "{region:<9} | {hp:>6} | {:<51} | {:>4} | {:>2} ({:>2}) | {:>9} | {:>9}",
            blows.join(" "),
            (hp + mob - 1) / mob,
            elite,
            (hp + elite - 1) / elite,
            boss,
            (hp + boss - 1) / boss
        );
    }
    println!("\n## pack fights at the region's tier (sword, old bot)");
    println!("region    | bout   | p    | win  | secs(win) | taken | flasks");
    for (b, tier, region) in &bodies {
        std::env::set_var("SIM_TIER", tier.to_string());
        for (name, sc) in [("horde", Scenario::Horde), ("elites", Scenario::Elites)] {
            for p in [0.5, 0.7] {
                let m = sum_of((0..runs).map(|s| pack_fight(sc, b, p, s + 1, &t)).collect());
                println!(
                    "{region:<9} | {name:<6} | {p:.2} | {:>3.0}% | {:>9.1} | {:>5.1} | {:>6.2}",
                    m.win * 100.0,
                    m.secs,
                    m.taken,
                    m.flasks
                );
            }
        }
        std::env::remove_var("SIM_TIER");
    }
}

/// 등딱지짐승의 앞(0289 3 — 사장 "등껍질 적은 지금 너무강하다. 아예 무적인것 말고, 유저의 공격이 취소되지 않도록"): 무기마다 등딱지짐승
/// 앞에 서서 평타만 마구 누를 때(맞지 않는 몸 — `unhurt`) 튕겨 끊긴 수 · 자세가 깨진 수 · 쓰러뜨리기까지의 초(30초 안). 등급 1 · 2.
/// 돌리기: `cargo test --release shellback_front_probe -- --ignored --nocapture`
#[test]
#[ignore]
fn shellback_front_probe() {
    use crate::weapons::Id as W;
    let t = Tuning::default();
    println!("\n## mashing X into a shellback's front (unhurt wanderer)");
    println!("weapon     | tier | recoils | breaks | secs to fell");
    for wpn in [
        W::Sword,
        W::Hammer,
        W::Daggers,
        W::Spear,
        W::Greatsword,
        W::Fists,
    ] {
        for tier in [1u8, 2] {
            let mut w = World::new("sim", 18.0);
            w.set_weapon(wpn);
            w.unhurt = true;
            let i = w.spawn(Kind::Shell, vec3(0.0, 0.0, -1.6));
            w.enemies[i].set_tier(tier);
            let (mut recoils, mut breaks, mut secs) = (0, 0, f32::NAN);
            let mut was = false;
            for tick in 0..60 * 30 {
                let e = &w.enemies[i];
                let a = Actions {
                    attack: tick % 2 == 0,
                    move_dir: if e.pos.distance(w.player.pos) > 1.9 {
                        vec2(0.0, 1.0)
                    } else {
                        Vec2::ZERO
                    },
                    lock: w.lock_target().is_none(),
                    ..Actions::default()
                };
                let ev = w.step(&a, &t);
                let now = matches!(w.player.state, PState::Recoil { .. });
                recoils += (now && !was) as u32;
                was = now;
                breaks += ev
                    .iter()
                    .filter(|e| matches!(e, crate::world::Event::Break { .. }))
                    .count();
                if !w.enemies[i].alive() {
                    secs = tick as f32 / 60.0;
                    break;
                }
            }
            println!(
                "{:<10} | {tier:>4} | {recoils:>7} | {breaks:>6} | {secs:>5.1}",
                format!("{wpn:?}")
            );
        }
    }
}

/// 구르기 · 점프의 기력(0289 5 — 사장 "점프, 구르기에 사용되는 기력 조금 줄이자"): 가득 찬 막대에서 쉬지 않고 구를 수 있는 수 · 뛸 수 있는
/// 수, 구르기 하나 · 점프 하나가 막대의 몇 %인가, 평타 한 대와의 비, 빈 막대가 다 차는 초(맨몸 A · 작업층 E).
/// 돌리기: `cargo test --release stamina_cost_probe -- --ignored --nocapture`
#[test]
#[ignore]
fn stamina_cost_probe() {
    use crate::tuning::P;
    let t = Tuning::default();
    let all = builds();
    println!("\n## stamina: rolls and jumps from a full bar");
    println!("body | max | roll cost (% bar, × attack) | jump cost (% bar) | rolls in a row | jumps in a row | refill s");
    for b in [&all[0], &all[4]] {
        let count = |roll: bool| {
            let mut w = World::new("sim", 18.0);
            arm(&mut w, b);
            w.player.stamina = w.stats.max_stamina();
            let mut n = 0;
            for _ in 0..60 * 20 {
                let idle = matches!(w.player.state, PState::Idle);
                let a = Actions {
                    dodge: roll && idle,
                    jump: !roll && idle,
                    ..Actions::default()
                };
                let before = w.player.stamina;
                w.step(&a, &t);
                if idle && w.player.stamina < before {
                    n += 1;
                }
                if w.player.stamina <= 0.0 && idle {
                    break;
                }
            }
            n
        };
        let w = {
            let mut w = World::new("sim", 18.0);
            arm(&mut w, b);
            w
        };
        let bent = w.stats.tune(&t);
        let max = bent[P::StaminaMax];
        let (roll, jump, atk) = (
            bent[P::StaminaDodge],
            bent[P::JumpStamina],
            bent[P::StaminaAttack],
        );
        println!(
            "{:<4} | {max:>3.0} | {roll:>4.1} ({:>4.1}%, ×{:.2}) | {jump:>4.1} ({:>4.1}%) | {:>2} | {:>2} | {:.1}",
            &b.name[..1],
            roll / max * 100.0,
            roll / atk,
            jump / max * 100.0,
            count(true),
            count(false),
            bent[P::StaminaDelay] + max / bent[P::StaminaRegen]
        );
    }
}

/// 캔슬의 때(0289 2 — 사장 "공격중 캔슬 (구르기 혹은 점프 혹은 기술로), 기술중 캔슬 (구르기 혹은 점프로). 구르기 중 점프 캔슬 필요함."):
/// 한 동작을 시작하고 다음 틱에 다른 버튼을 **한 번** 누를 때(받아 두기)와 **틱마다** 누를 때(마구) 그 행동이 몇 초에 나오나(`-` = 1.5초 안에
/// 안 나옴 — 받아 둔 누름이 버려졌다). 평타 첫 타 · 강공격(다 모은 뒤 놓기) → 구르기 · 점프 · 스킬, 스킬 → 구르기 · 점프, 구르기 → 점프.
/// 끝 칸은 그 동작의 활성이 끝나는 때(평타 · 강타)와 스킬의 시동 끝 · 전체 길이.
/// 돌리기: `cargo test --release cancel_probe -- --ignored --nocapture`
#[test]
#[ignore]
fn cancel_probe() {
    use crate::skills::{Id as Sk, Loadout, Pick, Slot, Ult};
    use crate::weapons::Id as W;
    let t = Tuning::default();
    let kit = |w: &mut World, wpn: W, sk: Sk| {
        w.set_weapon(wpn);
        w.set_skills(Loadout {
            slots: [
                Slot {
                    id: sk,
                    rank: 1,
                    pick: Pick::A,
                },
                Slot {
                    id: Sk::Whirl,
                    rank: 0,
                    pick: Pick::A,
                },
            ],
            ult: 0,
            great: Ult::Flurry,
        });
        w.player.stamina = 100.0;
        w.unhurt = true;
    };
    // `first`를 누른 틱 뒤 `then`을 한 번(마구면 틱마다) 누른다 — `then`의 상태가 된 때(초).
    let when = |wpn: W,
                sk: Sk,
                first: &dyn Fn(&mut Actions),
                then: &dyn Fn(&mut Actions),
                is: &dyn Fn(&PState) -> bool,
                mash: bool| {
        let mut w = World::new("sim", 18.0);
        kit(&mut w, wpn, sk);
        let mut a = Actions::default();
        first(&mut a);
        w.step(&a, &t);
        // 강공격: 쥔 채로 다 모은 뒤 놓는다 — 놓은 틱부터 잰다.
        for tick in 1..90 {
            let mut a = Actions::default();
            if mash || tick == 1 {
                then(&mut a);
            }
            w.step(&a, &t);
            if is(&w.player.state) {
                return format!("{:.2}", tick as f32 / 60.0);
            }
        }
        "-".to_string()
    };
    let dodge = |a: &mut Actions| a.dodge = true;
    let jump = |a: &mut Actions| a.jump = true;
    let skill = |a: &mut Actions| a.skill1 = true;
    let attack = |a: &mut Actions| a.attack = true;
    let is_dodge = |s: &PState| matches!(s, PState::Dodge { .. });
    let is_jump = |s: &PState| matches!(s, PState::Jump { .. });
    let is_skill = |s: &PState| matches!(s, PState::Skill { .. });
    let pairs = [
        (W::Sword, Sk::Whirl),
        (W::Hammer, Sk::Quake),
        (W::Spear, Sk::Withdraw),
        (W::Daggers, Sk::Slip),
        (W::Greatsword, Sk::Plunge),
        (W::Scythe, Sk::Reap),
        (W::Wand, Sk::Blight),
        (W::Fists, Sk::Rake),
    ];
    println!("\n## light hit 1 → dodge / jump / skill (s after the swing starts; once | mashed)");
    println!("weapon     | active ends | dodge       | jump        | skill");
    for (wpn, sk) in pairs {
        let (s0, a0, _) = crate::world::hit_times(&t, wpn.def(), 0);
        let row: Vec<String> = [
            (
                &dodge as &dyn Fn(&mut Actions),
                &is_dodge as &dyn Fn(&PState) -> bool,
            ),
            (&jump, &is_jump),
            (&skill, &is_skill),
        ]
        .iter()
        .map(|(then, is)| {
            format!(
                "{:>4} | {:>4}",
                when(wpn, sk, &attack, *then, *is, false),
                when(wpn, sk, &attack, *then, *is, true)
            )
        })
        .collect();
        println!(
            "{:<10} | {:>11.2} | {}",
            format!("{wpn:?}"),
            s0 + a0,
            row.join(" | ")
        );
    }
    println!("\n## skill → dodge / jump (s after the skill starts; once | mashed)");
    println!("weapon     | skill    | startup | total | dodge       | jump");
    for (wpn, sk) in pairs {
        let d = sk.def();
        let total = {
            let mut w = World::new("sim", 18.0);
            kit(&mut w, wpn, sk);
            let e = w.skill_eff(sk);
            e.total()
        };
        let row: Vec<String> = [
            (
                &dodge as &dyn Fn(&mut Actions),
                &is_dodge as &dyn Fn(&PState) -> bool,
            ),
            (&jump, &is_jump),
        ]
        .iter()
        .map(|(then, is)| {
            format!(
                "{:>4} | {:>4}",
                when(wpn, sk, &skill, *then, *is, false),
                when(wpn, sk, &skill, *then, *is, true)
            )
        })
        .collect();
        println!(
            "{:<10} | {:<8} | {:>7.2} | {:>5.2} | {}",
            format!("{wpn:?}"),
            format!("{sk:?}"),
            d.startup,
            total,
            row.join(" | ")
        );
    }
    println!(
        "\n## dodge → jump (s after the roll starts; once | mashed), roll {:.2}s",
        t[crate::tuning::P::DodgeTime]
    );
    println!(
        "{} | {}",
        when(W::Sword, Sk::Whirl, &dodge, &jump, &is_jump, false),
        when(W::Sword, Sk::Whirl, &dodge, &jump, &is_jump, true)
    );
}

/// 무기 조합(0290 — 사장 "같은무기 둘은 원칙적으로 안되는건가..? 예외를 두긴 싫어서.." · "보조무기를 들면 맨손이 약해지는식" ·
/// 늘 있는 규칙 "멀티클래스가 퓨어보다 무조건적으로 쎄지면 안됨"): 한손검 · 단검 · 망치 · 완드 · 맨손마다 넷 — 혼자(보조무기 칸이 빔 =
/// 빈 손의 결) · 다른 보조무기(셋 가운데 싸움마다 가장 나은 것) · 같은 무기 둘 · 방패(방패를 드는 종류만 — 종류의 스킬 하나 + 방패
/// 판의 막아치기, 0281의 "mix"). 문지기 둘 · 정예 무리 · 잡몹 스물, 성공률 0.7 · 0.5. 봇은 0281의 손(종류의 스킬 둘 3레벨 · 틈의 RB ·
/// 막거나 구르기) — 0290의 줄은 **바꿔 들지 않는다**: 보조무기는 보조특성만 얹고 빈 손의 결을 끈다. 0293에 "swaps" 줄을 더했다 —
/// 같은 몸에 바꾸는 손(`kit_swap` — 교체 공격 · 스킬 · 탄창 · 집으로)과 보조무기 칸의 스킬 둘(다른 무기 = 그 종류의 앞 둘 `kit_of`,
/// 같은 무기 둘 = 같은 트리의 다른 둘), 그리고 "alone, 2nd pair"(혼자인데 그 둘째 쌍 — 같은 무기 둘의 몫이 쌍의 몫인지 가른다). 줄마다
/// 이긴 몫 · 이긴 판의 초 · 받은 피해 · 이길 때까지의 초 · 판마다 바꿔 든 수 · 교체 공격 수. 판정: (1) 어느 줄이 같은 종류의 다른 줄을 모든 잣대에서 앞서나(가장 센
/// 조합이 없어야 한다) · (2) 같은 무기 둘이 혼자를 모든 잣대에서 앞서나(앞서면 그 종류의 빈 손의 결을 가장 작은 걸음 올린다 — 사장 규칙 6) ·
/// (3) 맨손 + 보조무기 · 방패가 맨손 혼자를 모든 잣대에서 앞서나("들면 맨손이 약해지는식") · (4) 잡몹 스물에서 맨손의 자리(0289 136-11).
/// 돌리기: `SIM_RUNS=40 cargo test --release weapon_pair_probe -- --ignored --nocapture` (`SIM_ONLY=fists` — 한 종류만 ·
/// `SIM_SEED0=100000` — 다른 씨앗으로(흔들림 재기) · `SIM_PAIR=2` — 주무기 칸에 둘째 쌍)
#[test]
#[ignore]
fn weapon_pair_probe() {
    use crate::scenario::Scenario;
    use crate::skills::Id as Sk;
    use crate::weapons::Id as W;
    let t = Tuning::default();
    let runs: u64 = std::env::var("SIM_RUNS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(40);
    let only = std::env::var("SIM_ONLY").ok();
    // 씨앗을 밀어 낸다(0293 — 같은 판 수를 다른 씨앗으로 한 번 더 돌려 흔들림을 잰다): `SIM_SEED0=100000`.
    let seed0: u64 = std::env::var("SIM_SEED0")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    // 쌍을 맞바꾼다(0293): `SIM_PAIR=2`면 주무기 칸이 둘째 쌍 · 같은 무기 둘의 보조무기 칸이 첫 쌍 — 앞섬이 손으로 고른 쌍의 몫이 아닌지 본다.
    let flip = std::env::var("SIM_PAIR").is_ok_and(|v| v == "2");
    // 진단(0293 — 다른 보조무기의 바꾸는 손이 무엇으로 앞서나): `SIM_NO_STRIKE=1` = 교체 공격을 쓰지 않는다 · `SIM_NO_SUBKIT=1` = 보조무기
    // 칸에 스킬이 없다(같은 무기 둘의 둘째 쌍은 그대로).
    let no_strike = std::env::var("SIM_NO_STRIKE").is_ok();
    let no_subkit = std::env::var("SIM_NO_SUBKIT").is_ok();
    // 진단(0297): `SIM_NO_RUSH=1` = 방패 줄이 막고 놓아도 들이받지 않는다(`Kit::no_rush`).
    let no_rush = std::env::var("SIM_NO_RUSH").is_ok();
    // 진단(0297): `SIM_RUSH_HAND=1` = 방패 줄이 틈마다 다 모아 들이받는다(`Kit::rush_hand`).
    let rush_hand = std::env::var("SIM_RUSH_HAND").is_ok();
    let all = builds();
    #[derive(Clone, Copy, Debug)]
    enum Bout {
        Boss(Kind),
        Pack(Scenario),
    }
    // (이름, 싸움, 몸 — 0281과 같다: 문지기 · 무리는 마을의 몸 B, 수사슴은 정원의 몸 D)
    let bouts: [(&str, Bout, usize); 4] = [
        ("bellkeeper (B)", Bout::Boss(Kind::Bellkeeper), 1),
        ("stag field boss (D)", Bout::Boss(Kind::Stag), 3),
        ("elite pack (B)", Bout::Pack(Scenario::Elites), 1),
        ("horde of 20 (B)", Bout::Pack(Scenario::Horde), 1),
    ];
    let ps = [0.7f32, 0.5];
    // (주무기, 종류의 스킬 둘, 견줄 다른 보조무기 셋, 같은 무기 둘의 둘째 칸 — 0293: 같은 트리의 다른 둘)
    let classes: [(W, [Sk; 2], [W; 3], [Sk; 2]); 5] = [
        (
            W::Sword,
            [Sk::Whirl, Sk::Pommel],
            [W::Hammer, W::Daggers, W::Spear],
            [Sk::Shove, Sk::Brace],
        ),
        (
            W::Daggers,
            [Sk::Stitch, Sk::Slip],
            [W::Sword, W::Hammer, W::Bow],
            [Sk::Cut, Sk::Swallow],
        ),
        (
            W::Hammer,
            [Sk::Quake, Sk::Toll],
            [W::Sword, W::Daggers, W::Spear],
            [Sk::Swat, Sk::Ripple],
        ),
        (
            W::Wand,
            [Sk::Hex, Sk::Word],
            [W::Sword, W::Hammer, W::Staff],
            [Sk::Blight, Sk::Toll],
        ),
        (
            W::Fists,
            [Sk::Palm, Sk::Rake],
            [W::Sword, W::Daggers, W::Hammer],
            [Sk::Kick, Sk::Sweep],
        ),
    ];
    // 보조무기로 멘 무기의 칸 둘(0293 — 바꿔 들면 버튼에 온다): 그 종류의 앞 둘(주무기 줄 · 다른 모의와 같은 쌍).
    let kit_of = |w: W| -> [Sk; 2] {
        match w {
            W::Sword => [Sk::Whirl, Sk::Pommel],
            W::Daggers => [Sk::Stitch, Sk::Slip],
            W::Hammer => [Sk::Quake, Sk::Toll],
            W::Spear => [Sk::Skewer, Sk::Pole],
            W::Bow => [Sk::Snare, Sk::Roots],
            W::Staff => [Sk::Snow, Sk::Flare],
            other => panic!("no off-hand kit for {other:?}"),
        }
    };
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Load {
        Alone,
        /// 진단(판정에 들지 않는다): 보조무기 칸은 비었는데 빈 손의 결을 끈다 — 결 하나의 몫을 잰다.
        NoWay,
        Sub(W),
        Same,
        Shield,
        /// 0293: 바꾸는 손(`Build::swaps`) — 보조무기 칸에 그 무기의 스킬 둘, 같은 무기 둘이면 같은 트리의 다른 둘.
        SubSwaps(W),
        SameSwaps,
        /// 0293: 혼자인데 둘째 쌍(같은 무기 둘의 보조무기 칸의 둘)을 장착 — 같은 무기 둘의 앞섬이 그 쌍의 몫인지 가른다.
        AloneSecond,
    }
    let mut jobs: Vec<(usize, usize, usize, Load)> = Vec::new();
    for (ci, &(main, _, subs, _)) in classes.iter().enumerate() {
        if only
            .as_deref()
            .is_some_and(|o| !format!("{main:?}").eq_ignore_ascii_case(o))
        {
            continue;
        }
        let mut loads = vec![Load::Alone, Load::AloneSecond, Load::NoWay];
        loads.extend(subs.map(Load::Sub));
        loads.push(Load::Same);
        loads.extend(subs.map(Load::SubSwaps));
        loads.push(Load::SameSwaps);
        if main.takes_shield() {
            loads.push(Load::Shield);
        }
        for pi in 0..ps.len() {
            for bi in 0..bouts.len() {
                for &l in &loads {
                    jobs.push((pi, bi, ci, l));
                }
            }
        }
    }
    let run = |&(pi, bi, ci, l): &(usize, usize, usize, Load)| -> Sum {
        let (_, bout, body) = bouts[bi];
        let (main, pair, _, second) = classes[ci];
        let (pair, second) = if flip { (second, pair) } else { (pair, second) };
        let (sub, shield, bare, skills) = match l {
            Load::Alone => (None, false, true, pair),
            Load::AloneSecond => (None, false, true, second),
            Load::NoWay => (None, false, false, pair),
            Load::Sub(w) | Load::SubSwaps(w) => (Some(w), false, false, pair),
            Load::Same | Load::SameSwaps => (Some(main), false, false, pair),
            Load::Shield => (None, true, false, [pair[0], Sk::Bash]),
        };
        let (swaps, sub_skills) = match l {
            Load::SubSwaps(w) => (true, (!no_subkit).then(|| kit_of(w))),
            Load::SameSwaps => (true, Some(second)),
            Load::Alone
            | Load::AloneSecond
            | Load::NoWay
            | Load::Sub(_)
            | Load::Same
            | Load::Shield => (false, None),
        };
        let b = Build {
            weapon: main,
            sub,
            shield,
            bare,
            kit: Kit {
                skills: Some(skills),
                rank: 3,
                rb: true,
                guard: true,
                keep: false,
                sub_skills,
                no_strike,
                no_rush,
                rush_hand,
            },
            swaps,
            ..all[body].clone()
        };
        let p = ps[pi];
        sum_of(
            (0..runs)
                .map(|s| match bout {
                    Bout::Boss(k) => fight_vs(k, false, &b, p, seed0 + s + 1, &t),
                    Bout::Pack(sc) => pack_fight(sc, &b, p, seed0 + s + 1, &t),
                })
                .collect(),
        )
    };
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get());
    let next = std::sync::atomic::AtomicUsize::new(0);
    let out: Vec<std::sync::Mutex<Option<Sum>>> =
        jobs.iter().map(|_| std::sync::Mutex::new(None)).collect();
    std::thread::scope(|sc| {
        for _ in 0..threads {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(job) = jobs.get(i) else { break };
                let m = run(job);
                *out[i].lock().unwrap() = Some(m);
            });
        }
    });
    let sums: Vec<Sum> = out
        .into_iter()
        .map(|m| m.into_inner().unwrap().unwrap())
        .collect();
    let cost = |m: &Sum| {
        if m.win > 0.0 {
            m.secs / m.win
        } else {
            f32::INFINITY
        }
    };
    // A가 B를 모든 잣대에서 앞선다(이긴 몫 ≥ · 이길 때까지의 초 ≤ · 받은 피해 ≤, 하나는 엄밀히).
    let beats = |a: &Sum, b: &Sum| {
        a.win >= b.win
            && cost(a) <= cost(b)
            && a.taken <= b.taken
            && (a.win > b.win || cost(a) < cost(b) || a.taken < b.taken)
    };
    let name = |l: Load| match l {
        Load::Alone => "alone".to_string(),
        Load::NoWay => "(way off)".to_string(),
        Load::Sub(w) => format!("+{w:?}"),
        Load::Same => "same twice".to_string(),
        Load::Shield => "+shield".to_string(),
        Load::SubSwaps(w) => format!("+{w:?} swaps"),
        Load::SameSwaps => "same twice swaps".to_string(),
        Load::AloneSecond => "alone, 2nd pair".to_string(),
    };
    println!("runs = {runs}, skill rank 3, guard roll on; rows marked swaps use the swapping hand (0293 kit_swap)");
    for (ci, &(main, pair, _, second)) in classes.iter().enumerate() {
        if !jobs.iter().any(|j| j.2 == ci) {
            continue;
        }
        println!("\n## {main:?} — skills {pair:?}, second pair when held twice {second:?}");
        // 0290의 셈(바꾸지 않는 봇)과 0293의 셈(바꾸는 손)을 나란히.
        let mut same_over_alone = 0;
        let mut sub_over_alone = 0;
        let mut same_swaps_over_alone = 0;
        // 같은 무기 둘(바꾸는 손)이 혼자의 두 쌍을 다 앞서는 싸움(둘째 쌍의 몫을 뺀 것).
        let mut same_swaps_over_both = 0;
        let mut sub_swaps_over_alone = 0;
        let mut armed_over_bare = 0;
        let mut cells = 0;
        // 견주는 여섯(혼자 · 가장 나은 다른 보조무기 · 그 바꾸는 손 · 같은 무기 둘 · 그 바꾸는 손 · 방패)의 싸움마다의 값 — 0281의
        // 앞섬(모든 싸움의 모든 잣대)을 본다.
        let mut table: Vec<(&str, Vec<usize>)> = vec![
            ("alone", Vec::new()),
            ("alone, 2nd pair", Vec::new()),
            ("best other off-hand", Vec::new()),
            ("best other off-hand (swaps)", Vec::new()),
            ("same twice", Vec::new()),
            ("same twice (swaps)", Vec::new()),
            ("+shield", Vec::new()),
        ];
        for (pi, p) in ps.iter().enumerate() {
            for (bi, (bout, ..)) in bouts.iter().enumerate() {
                println!("\n### p = {p} · {bout}");
                println!("load               | win  | secs(win) | taken | secs/win | swaps/fight · strikes");
                let mine: Vec<usize> = (0..jobs.len())
                    .filter(|&i| jobs[i].0 == pi && jobs[i].1 == bi && jobs[i].2 == ci)
                    .collect();
                let best = |f: fn(Load) -> bool| {
                    mine.iter()
                        .copied()
                        .filter(|&i| f(jobs[i].3))
                        .min_by(|&x, &y| cost(&sums[x]).total_cmp(&cost(&sums[y])))
                };
                let best_sub = best(|l| matches!(l, Load::Sub(_)));
                let best_swap = best(|l| matches!(l, Load::SubSwaps(_)));
                for &i in &mine {
                    let m = &sums[i];
                    println!(
                        "{:<18} | {:>3.0}% | {:>9.1} | {:>5.1} | {:>8.1} | {:>5.1} · {:>4.1}{}",
                        name(jobs[i].3),
                        m.win * 100.0,
                        m.secs,
                        m.taken,
                        cost(m),
                        m.uses[5],
                        m.uses[6],
                        if Some(i) == best_sub || Some(i) == best_swap {
                            " *"
                        } else {
                            ""
                        }
                    );
                }
                let pick = |f: fn(Load) -> bool| mine.iter().copied().find(|&i| f(jobs[i].3));
                let (alone, same) = (pick(|l| l == Load::Alone), pick(|l| l == Load::Same));
                let same_swaps = pick(|l| l == Load::SameSwaps);
                let shield = pick(|l| l == Load::Shield);
                let second = pick(|l| l == Load::AloneSecond);
                let picked = [alone, second, best_sub, best_swap, same, same_swaps, shield];
                // 표의 줄(문서로 옮긴다): 종류 · 성공률 · 싸움 · 줄 · 이긴 몫 · 이긴 판의 초 · 받은 피해.
                for (k, i) in picked.into_iter().enumerate() {
                    if let Some(i) = i {
                        let m = &sums[i];
                        println!(
                            "ROW {main:?} | {p} | {bout} | {} | {} | {:.0}% / {:.1} / {:.1}",
                            table[k].0,
                            name(jobs[i].3),
                            m.win * 100.0,
                            m.secs,
                            m.taken
                        );
                    }
                }
                let rows: Vec<usize> = picked.into_iter().flatten().collect();
                for &a in &rows {
                    if rows.iter().all(|&b| a == b || beats(&sums[a], &sums[b])) {
                        println!("  STRONGEST: {} beats every other load", name(jobs[a].3));
                    }
                }
                for (k, i) in picked.into_iter().enumerate() {
                    if let Some(i) = i {
                        table[k].1.push(i);
                    }
                }
                cells += 1;
                let a = alone.unwrap();
                for (row, n) in [
                    (best_sub, &mut sub_over_alone),
                    (best_swap, &mut sub_swaps_over_alone),
                    (same, &mut same_over_alone),
                    (same_swaps, &mut same_swaps_over_alone),
                ] {
                    if let Some(r) = row {
                        if beats(&sums[r], &sums[a]) {
                            *n += 1;
                            println!("  {} beats alone on every measure", name(jobs[r].3));
                        }
                    }
                }
                if let (Some(r), Some(c)) = (same_swaps, second) {
                    if beats(&sums[r], &sums[a]) && beats(&sums[r], &sums[c]) {
                        same_swaps_over_both += 1;
                    }
                }
                if main == W::Fists {
                    for &r in rows.iter().filter(|&&r| r != a && Some(r) != second) {
                        if beats(&sums[r], &sums[a]) {
                            armed_over_bare += 1;
                        }
                    }
                }
            }
        }
        println!("\ndominance (A beats B on every measure in every fight — 0281):");
        let mut any = false;
        for (ka, va) in &table {
            for (kb, vb) in &table {
                if ka == kb || va.is_empty() || vb.is_empty() {
                    continue;
                }
                let all = va.iter().zip(vb).all(|(&x, &y)| {
                    let (x, y) = (&sums[x], &sums[y]);
                    x.win >= y.win && cost(x) <= cost(y) && x.taken <= y.taken
                });
                if all {
                    any = true;
                    println!("  {ka} dominates {kb}");
                }
            }
        }
        if !any {
            println!("  none");
        }
        println!(
            "{main:?}: beats alone on every measure, of {cells} fights — best other off-hand {sub_over_alone} · \
             (swaps) {sub_swaps_over_alone} · same twice {same_over_alone} · (swaps) {same_swaps_over_alone}, over both alone pairs {same_swaps_over_both}{}",
            if main == W::Fists {
                format!("; any armed row beats bare hands alone in {armed_over_bare}")
            } else {
                String::new()
            }
        );
    }
    // 0289 136-11: 잡몹 스물에서 종류마다 가장 나은 줄의 이길 때까지의 초 — 맨손의 자리.
    for (pi, p) in ps.iter().enumerate() {
        let bi = bouts.len() - 1;
        let mut best: Vec<(W, f32, f32, f32)> = Vec::new();
        for (ci, &(main, ..)) in classes.iter().enumerate() {
            if let Some(i) = (0..jobs.len())
                .filter(|&i| {
                    jobs[i].0 == pi
                        && jobs[i].1 == bi
                        && jobs[i].2 == ci
                        && jobs[i].3 != Load::NoWay
                })
                .min_by(|&x, &y| cost(&sums[x]).total_cmp(&cost(&sums[y])))
            {
                let m = &sums[i];
                best.push((main, cost(m), m.win, m.taken));
            }
        }
        best.sort_by(|a, b| a.1.total_cmp(&b.1));
        println!("\nhorde of 20, p = {p}, best load per class by secs/win:");
        for (w, c, win, taken) in best {
            println!("  {w:?}: {c:.1} s · {:.0}% · {taken:.1}", win * 100.0);
        }
    }
}

/// 덧옷 모의(0301): 같은 몸 · 같은 씨앗으로 덧옷만 바꿔(`SIM_GARB=<기록 키>`, 없으면 맨몸) 보스 싸움과 떼 싸움을 견준다 —
/// 어느 덧옷도 다른 것을 모든 줄에서 이기지 않아야 한다(주는 것과 치르는 것이 서로 다른 싸움에서 드러난다). 봇은 평타 · 패링만
/// 한다: 스킬 쿨타임(작업복) · 잔불(멜빵 조끼) · 속성 버팀(이끼 겉옷 — 이 적들은 속성을 걸지 않는다)은 여기 안 나온다 — 문서에
/// `Stats::compute`의 값으로 적는다.
/// 돌리기: `SIM_GARB=yoke cargo test garb_probe -- --ignored --nocapture`(덧옷마다 한 번씩)
#[test]
#[ignore]
fn garb_probe() {
    use crate::scenario::Scenario;
    let t = Tuning::default();
    let runs: u64 = std::env::var("SIM_RUNS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(30);
    let garb = std::env::var("SIM_GARB").unwrap_or_else(|_| "none".into());
    let bs = builds();
    let st = {
        let mut w = World::new("sim", 18.0);
        arm(&mut w, &bs[3]).stats()
    };
    println!(
        "garb {garb}: stamina_max {:+.0} regen x{:.2} dodge_cost x{:.2} parry {:+.2} ember x{:.2} skill_cd x{:.2} ail x{:.2} flinch x{:.2} knock x{:.2}",
        st.stamina_max, st.stamina_regen, st.dodge_cost, st.parry, st.ember, st.skill_cd, st.ail, st.flinch, st.knock
    );
    println!("garb | fight | p | win | secs(win) | taken | flasks | hp left | parries | cut");
    for (b, kind) in [(&bs[3], Kind::Bellkeeper), (&bs[4], Kind::Overseer)] {
        for p in [0.5, 0.7] {
            let m = summary(kind, b, p, runs, &t);
            println!(
                "{garb} | {kind:?} | {p:.1} | {:.0}% | {:.1} | {:.1} | {:.2} | {:.1} | {:.1} | {:.1}",
                m.win * 100.0, m.secs, m.taken, m.flasks, m.left, m.parries, m.interrupted
            );
        }
    }
    for (name, sc) in [("horde", Scenario::Horde), ("elites", Scenario::Elites)] {
        for p in [0.5, 0.7] {
            let m = sum_of(
                (0..runs)
                    .map(|s| pack_fight(sc, &bs[3], p, s + 1, &t))
                    .collect(),
            );
            println!(
                "{garb} | {name} | {p:.1} | {:.0}% | {:.1} | {:.1} | {:.2} | {:.1} | {:.1} | {:.1}",
                m.win * 100.0,
                m.secs,
                m.taken,
                m.flasks,
                m.left,
                m.parries,
                m.interrupted
            );
        }
    }
}
