//! 스테이지 0의 튜토리얼(0167 → 0169): 한 번에 하나, 화면 아래 힌트 두 줄("[n/N] 키 할 일" + 작은 풀이) — nail 0023의 꼴에서
//! 안내자와 대화창을 뺀 것. 싸움을 멈추지 않는다(상황이 가르친다 — KB `action-roguelite-for-solo-dev`).
//!
//! 규칙은 순수하다: 본 것(`Seen` — 걸은 거리·맞힌 타·회피·패링·쓴 스킬)과 지금의 사실(`Facts` — 잔불·레벨·기술 판)에서
//! 지금 걸음이 끝났는지를 본다. 걸음은 차례대로지만 본 것은 처음부터 쌓이므로 앞질러 한 일은 그 걸음에 닿는 순간 지나간다.
//!
//! **상(0169)**: 몸의 걸음 넷(걷기·공격·회피·패링)을 마치면 기술 점수 하나를 받는다(`REWARD_POINTS` — 앱이 기록의 몫에 적는다).
//! 새 판은 스킬도 점수도 없이 서는데(0166·0167) 잔불로 사는 첫 레벨은 한 판이 걸린다(0109·0123 "한 판 ≈ 한 레벨") — 첫 스킬을
//! 그 뒤로 미루지 않으려고 튜토리얼이 준다. 레벨의 값은 건드리지 않는다. 그 뒤의 걸음은 쉬고 배우기 → 쓰기, 그리고 잔불이
//! 첫 레벨 값의 반쯤 모였을 때 뜨는 "한 단 올리기"(`GATHER_FROM`, 0213).
//!
//! 지난 걸음 수는 기록에 남는다(`save::key::TUTORIAL`) — 이어하면 그 걸음부터. 개발 창에서 시작한 판·놀이터에서는 돌지 않는다.

use crate::i18n::Strings;
use crate::input::Bind;
use macroquad::prelude::Vec3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Move,
    Attack,
    Dodge,
    /// 실패가 잦다 — 곁에서 적의 예고를 `PARRY_TELLS`번 보면(맞든 피하든) 넘어간다(막히면 뒤의 걸음이 다 멈춘다, nail 0023).
    /// 0209 T3: 옛 "곁에 20초"는 그 사이 쓰러질 수 있었다 — 시간이 아니라 본 공격의 수로.
    Parry,
    /// 쉼터 화로에서 쉬고 기술 판에서 하나를 배운다(상으로 받은 점수로).
    Learn,
    /// 배운 스킬을 한 번 쓴다.
    Skill,
    /// 쉼터 화로에서 쉬고 한 단을 올린다 — 잔불이 값의 반(`GATHER_FROM`)을 넘어야 뜬다("잔불을 모은다 n / 값"), 다 모이면 "쉰다".
    Level,
}

pub const STEPS: [Step; 7] = [
    Step::Move,
    Step::Attack,
    Step::Dodge,
    Step::Parry,
    Step::Learn,
    Step::Skill,
    Step::Level,
];

/// 다 지났다(기록의 값).
pub const DONE: u8 = STEPS.len() as u8;
/// 몸의 걸음(걷기·공격·회피·패링)을 지난 자리 — 상을 받는 자리이고, 옛 기록은 여기부터(`start_for_old`).
pub const AFTER_BASICS: u8 = 4;
/// 몸의 걸음 넷을 마친 상: 기술 점수(0169). 기록의 몫(`Progress::gift`)에 적힌다 — 판마다 한 번.
pub const REWARD_POINTS: u32 = 1;

/// 걷기: 이만큼(m).
pub const MOVE_M: f32 = 4.0;
/// 공격: 맞힌 타 수.
pub const HITS: u32 = 3;
/// 패링: 깨어 있는 적 곁에서 이만큼(초) 못 하면 넘어간다. 0169에서 40 → 20: 이 걸음 뒤에 상(첫 기술 점수)이 걸려 있다 —
/// 적 두엇과 싸우는 길이면 넉넉하다(연습 상대를 따로 세우지 않으니 nail의 30초보다 짧게).
pub const PARRY_GIVE_UP: f32 = 20.0;
/// "싸움 속"의 거리(m): 깨어 있는 적이 이 안에 있을 때만 패링의 시계가 간다.
pub const FIGHT_RANGE: f32 = 10.0;
/// 패링: 곁에서(`FIGHT_RANGE`) 시작한 적의 공격 예고를 이만큼 보면 넘어간다(0209 T3).
pub const PARRY_TELLS: u32 = 3;
/// 한 단 올리기 걸음이 뜨는 잔불의 몫(값에 대해, 0213): 스킬을 쓰자마자 "잔불을 모은다 0 / 40"이 오래 떠 있었다(사장 "잔불
/// 모으는게 너무 일찍 나오고") — 반쯤 모였을 때 띄워 곧 닿을 목표로. 그 전에는 조용하다.
pub const GATHER_FROM: f32 = 0.5;
/// 걸음이 바뀐 뒤 힌트가 밝게 뜨는 시간(초).
pub const FRESH_TIME: f32 = 1.2;

/// 본 것 — 이 판을 켠 뒤로 쌓인다(기록에 남지 않는다. 남는 것은 지난 걸음 수뿐).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Seen {
    pub moved: f32,
    pub hits: u32,
    pub dodges: u32,
    pub parries: u32,
    /// 패링 걸음에서 깨어 있는 적 곁에 있던 시간.
    pub parry_wait: f32,
    /// 곁에서 시작한 적의 공격 예고(0209 T3).
    pub tells: u32,
    pub skills: u32,
    /// 다 모은 강타·모은 사격(0209 T2 — 모으기를 아직 모르면 한 번 알린다).
    pub charged: u32,
    /// 등잔을 마셨다(0213 — 마셔 보기 전까지는 체력이 반 아래로 갈 때마다 등잔을 알린다).
    pub gulps: u32,
    /// 0223: 무기를 바꿔 들었다 · 방패로 막았다 · 타입의 일이 걸렸다(상황 힌트가 본다).
    pub swaps: u32,
    pub blocks: u32,
    pub ails: u32,
    /// 0272 1b: 교체 공격을 냈다.
    pub swap_strikes: u32,
    /// 0274 ⑥: 저주탄을 날렸다(완드의 상황 힌트가 본다).
    pub curses: u32,
    /// 0398: 쿼터뷰에서 숄더뷰로 바꿨다 · 1m 넘는 턱을 내려섰다.
    pub views: u32,
    pub drops: u32,
}

/// 지금의 사실(앱이 기록·월드에서 모은다).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Facts {
    pub embers: u32,
    /// 다음 레벨 값(다 올렸으면 없음).
    pub cost: Option<u32>,
    /// 총 레벨.
    pub level: u32,
    /// 기술 판에 쓴 점수가 있다(스킬이든 패시브든).
    pub spent: bool,
    pub knows_skill: bool,
    /// 지금 기술 판에서 살 수 있는 것이 있다(남은 점수 + 열린 칸).
    pub can_learn: bool,
    /// 기록의 몫(옛 기록 2 · 튜토리얼의 상 1 · 아직이면 0).
    pub gift: u32,
}

impl Step {
    /// 이 걸음이 끝났나.
    pub fn met(self, s: &Seen, f: &Facts) -> bool {
        match self {
            Step::Move => s.moved >= MOVE_M,
            Step::Attack => s.hits >= HITS,
            Step::Dodge => s.dodges >= 1,
            Step::Parry => {
                s.parries >= 1 || s.tells >= PARRY_TELLS || s.parry_wait >= PARRY_GIVE_UP
            }
            Step::Learn => f.spent,
            // 아는 스킬이 없으면(패시브만 열었다) 쓸 것이 없다 — 붙잡지 않는다.
            Step::Skill => s.skills >= 1 || !f.knows_skill,
            Step::Level => f.level >= 1 || f.cost.is_none(),
        }
    }

    /// 이 걸음의 힌트를 지금 보이나 — 할 수 없는 일을 시키지 않는다: 배울 점수가 없으면 "배운다"를 띄우지 않는다.
    /// 한 단 올리기는 값의 반부터 뜬다 — "잔불을 모은다 n / 값"으로(0209 T4: 다 모일 때까지 숨으면 끝난 줄 알았다 · 0213:
    /// 처음부터 띄우면 너무 일렀다).
    pub fn shown(self, f: &Facts) -> bool {
        match self {
            Step::Learn => f.can_learn,
            Step::Level => f
                .cost
                .is_some_and(|c| f.embers as f32 >= c as f32 * GATHER_FROM),
            _ => true,
        }
    }

    /// 한 단 올리기 걸음에서 아직 잔불을 모으는 중인가(값까지 모자란다).
    pub fn gathering(self, f: &Facts) -> bool {
        self == Step::Level && f.cost.is_some_and(|c| f.embers < c)
    }

    /// 힌트에 붙는 버튼(지금 배치의 이름 — 글에 키 이름을 박지 않는다). `slot` = 배운 스킬이 놓인 칸.
    pub fn bind(self, slot: usize) -> Option<Bind> {
        match self {
            Step::Attack => Some(Bind::Attack),
            Step::Dodge => Some(Bind::Dodge),
            Step::Parry => Some(Bind::Parry),
            Step::Skill => Some(if slot == 1 {
                Bind::Skill2
            } else {
                Bind::Skill1
            }),
            Step::Move | Step::Learn | Step::Level => None,
        }
    }

    /// 힌트의 글 둘(버튼 이름 없이 — 동작의 이름으로): 할 일 한마디 + 작은 풀이. 풀이는 기능의 설명이 아니라 **몸의
    /// 기억**으로 말한다(0171 — 과거를 잃은 방랑자: 잊었지만 몸은 안다).
    pub fn text(self, st: &Strings, f: &Facts) -> (&'static str, &'static str) {
        if self.gathering(f) {
            return (st.tut_gather, st.tut_gather_d);
        }
        match self {
            Step::Move => (st.tut_move, st.tut_move_d),
            Step::Attack => (st.tut_attack, st.tut_attack_d),
            Step::Dodge => (st.tut_dodge, st.tut_dodge_d),
            Step::Parry => (st.tut_parry, st.tut_parry_d),
            // 쉬는 것까지는 같은 말, 화로에서 할 일이 다르다.
            Step::Learn => (st.tut_rest, st.tut_learn_d),
            Step::Skill => (st.tut_skill, st.tut_skill_d),
            Step::Level => (st.tut_rest, st.tut_level_d),
        }
    }

    /// 세는 걸음의 (지금, 목표) — 머리 줄 곁에 따로 그린다(0171: 글 속의 "(0/3)"이 아니라 제 빛의 수).
    pub fn count(self, s: &Seen, f: &Facts) -> Option<(u32, u32)> {
        match self {
            Step::Attack => Some((s.hits.min(HITS), HITS)),
            Step::Level if self.gathering(f) => f.cost.map(|c| (f.embers.min(c), c)),
            _ => None,
        }
    }
}

/// 힌트 한 장(0171 — 판 위에): 걸음 점의 자리, 버튼의 표시(없으면 빈 글), 할 일, 세는 수, 풀이.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hint {
    /// 지금 걸음의 자리(0부터) — 그 앞은 지난 점, 뒤는 남은 점. 모두 `DONE`개. 상황 힌트(`Tip`)는 없음 — 점을 그리지 않는다.
    pub at: Option<u8>,
    pub key: String,
    pub text: &'static str,
    pub count: Option<(u32, u32)>,
    pub more: &'static str,
}

/// 판에 붙은 튜토리얼의 상태: 지난 걸음 수(기록과 같은 값) + 본 것.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tutor {
    pub at: u8,
    pub seen: Seen,
    /// 걸음이 막 바뀌었다(남은 시간 — 힌트가 잠깐 밝다).
    pub fresh: f32,
    /// 지난 틱에 구르고 있었나(회피의 시작을 센다 — 사건이 없는 몸짓이라 상태 변화로).
    pub dodging: bool,
    /// 마지막으로 땅을 딛고 선 높이(m, 0398 — 다음에 디딘 높이와 견줘 내려선 것을 센다).
    pub stood: Option<f32>,
    /// 땅 · 시점의 안내가 뜬 횟수(시점, 뛰어내리기).
    pub told: [u8; 2],
    /// 그 안내가 마지막으로 뜬 자리.
    pub told_at: [Vec3; 2],
}

impl Tutor {
    pub fn new(at: u8) -> Self {
        Tutor {
            at: at.min(DONE),
            ..Tutor::default()
        }
    }

    /// 땅을 딛고 선 높이를 적는다(공중이면 부르지 않는다): 지난번보다 `DROP_M` 넘게 낮으면 뛰어내린 것이다. 경사로는 틱마다 조금씩이라
    /// 세지 않는다.
    pub fn stand(&mut self, y: f32) {
        if self.stood.is_some_and(|was| was - y > DROP_M) {
            self.seen.drops += 1;
        }
        self.stood = Some(y);
    }

    /// 땅 · 시점의 안내를 `at`에서 띄웠다.
    pub fn tell(&mut self, t: Tip, at: Vec3) {
        if let Some(i) = t.place() {
            self.told[i] += 1;
            self.told_at[i] = at;
        }
    }

    /// 땅 · 시점의 안내가 끝났나 — 해 봤거나 `PLACE_TIP_TRIES`번 떴다(기록의 비트는 이때 선다).
    pub fn learned(&self, t: Tip) -> bool {
        t.place().is_some_and(|i| {
            [self.seen.views, self.seen.drops][i] > 0 || self.told[i] >= PLACE_TIP_TRIES
        })
    }

    /// 안내가 뜬 자리를 떠났나 — 그 자리에서 몸을 돌렸다 다시 돌리는 것으로는 다시 뜨지 않는다.
    pub fn moved_on(&self, t: Tip, now: Vec3) -> bool {
        t.place()
            .is_some_and(|i| self.told_at[i].distance(now) > PLACE_TIP_APART)
    }

    /// 지금 걸음(다 지났으면 없음).
    pub fn step(&self) -> Option<Step> {
        STEPS.get(self.at as usize).copied()
    }

    /// 한 틱: 패링 걸음의 기다림을 쌓고(`fight` = 깨어 있는 적이 곁에 있다), 끝난 걸음을 넘긴다 — 이미 끝나 있는 다음
    /// 걸음들도 한꺼번에. 걸음이 바뀌었으면 참.
    pub fn tick(&mut self, f: &Facts, fight: bool, dt: f32) -> bool {
        self.fresh = (self.fresh - dt).max(0.0);
        if self.step() == Some(Step::Parry) && fight {
            self.seen.parry_wait += dt;
        }
        let was = self.at;
        while self.step().is_some_and(|st| st.met(&self.seen, f)) {
            self.at += 1;
        }
        if self.at != was {
            self.fresh = FRESH_TIME;
        }
        self.at != was
    }

    /// 상을 줄 때인가(0169): 몸의 걸음을 지났고 아직 걸음이 남았고 기록의 몫이 비어 있다. 지난 일이 아니라 **지금의 상태**로
    /// 본다 — 이어한 판·옛 꼴의 기록에서도 한 번은 주고, 두 번은 주지 않는다(받으면 몫이 찬다. 옛 기록은 몫이 이미 있다).
    pub fn owes_reward(&self, f: &Facts) -> bool {
        self.at >= AFTER_BASICS && self.step().is_some() && f.gift == 0
    }

    /// 힌트(0171 — 걸음 점 + 키캡 + 할 일 + 세는 수 + 풀이): 다 지났거나 지금은 보일 것이 없으면(`Step::shown`) 없음.
    /// `key`가 버튼의 표시를 만든다 — 앱은 키캡(`ui::key`)으로 감싸 넘긴다(이름이 없는 걸음·장치는 빈 글).
    pub fn hint(
        &self,
        st: &Strings,
        f: &Facts,
        slot: usize,
        key: impl Fn(Bind) -> String,
    ) -> Option<Hint> {
        let step = self.step().filter(|s| s.shown(f))?;
        let (text, more) = step.text(st, f);
        Some(Hint {
            at: Some(self.at),
            key: step.bind(slot).map(key).unwrap_or_default(),
            text,
            count: step.count(&self.seen, f),
            more,
        })
    }
}

/// 상황 힌트(0209 T2): 걸음 줄에 넣지 않는 핵심 조작 셋 — 처음 그 상황이 오면 같은 판에 한 번(점 없이), 막지 않는다.
/// 본 것은 기록의 비트(`save::key::TIPS`)에 남아 판을 넘어 한 번뿐이다.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tip {
    /// 체력이 처음 반 아래로 — 등잔.
    Flask,
    /// 엘리트·문지기가 처음 깼다 — 락온.
    Lock,
    /// 평타를 여럿 맞혔는데 아직 모아 친 적이 없다 — 쥐었다 떼기.
    Charge,
    /// 부무기가 생겼는데 아직 바꿔 든 적이 없다 — 바꾸기 버튼(0261). (비트 3은 비워 둔다 — 잠깐 있던 "버튼이 바뀌었다" 알림의 자리:
    /// 공개 전이라 옛 손이 없어 걷었다, 0223 10절.)
    Swap = 4,
    /// 한손 무기에 방패를 들었는데 아직 막아 본 적이 없다 — 패링을 쥔다.
    Block,
    /// 배운 스킬이 지금 든 무기로는 안 나간다 — 흐린 칸의 뜻.
    Unfit,
    /// 타입의 일이 처음 걸렸다 — 머리 위 표지의 뜻.
    Type,
    /// 여벌이 처음 가방에 들었다 — 견주는 곳·잔불로 바꾸는 곳.
    Spare,
    /// 가방이 가득이라 떨어진 것을 못 줍는다(0226) — 자리를 만드는 법.
    Full,
    /// 바꿔 들어 보았고 평타도 여럿 맞혔는데 아직 교체 공격을 낸 적이 없다(0272 1b) — 맞힌 직후·패링 직후의 바꾸기.
    SwapStrike,
    /// 완드를 처음 쥐었는데 아직 저주탄을 날린 적이 없다(0274 ⑥ — 계약은 잊혔지만 손이 그 말을 안다: 0171 풀이 줄의 결).
    Curse,
    /// 락온 중 바꿀 대상이 처음 생겼다(0298) — 좌우 돌리기 버튼이 그 쪽의 다음 적으로 겨눔을 옮긴다. 알리기만(제 시간만큼).
    Switch,
    /// 쿼터뷰로 길 위에 걸친 것(0398) 곁에 처음 왔다 — 시점을 바꾸면 보인다. 서막 숲의 첫 줄기 앞에서 배운다.
    View = 13,
    /// 1m 넘는 턱 앞에 처음 섰다(0398) — 걸어 나가면 내려선다.
    Drop,
}

pub const TIPS: [Tip; 14] = [
    Tip::Flask,
    Tip::View,
    Tip::Drop,
    Tip::Lock,
    Tip::Switch,
    Tip::Charge,
    Tip::Swap,
    Tip::Block,
    Tip::Unfit,
    Tip::Type,
    Tip::Spare,
    Tip::Full,
    Tip::SwapStrike,
    Tip::Curse,
];
/// 상황 힌트가 떠 있는 시간(초) — 그 일을 하면 먼저 걷힌다.
pub const TIP_TIME: f32 = 6.0;
/// 힌트 하나가 걷힌 뒤 다음 힌트까지의 쉼(초) — 여럿이 때를 맞아도 줄지어 덮지 않는다.
pub const TIP_REST: f32 = 5.0;
/// 시점 안내: 길 위에 걸친 것이 이 안(가로 m)에 들면.
pub const VIEW_TIP_M: f32 = 14.0;
/// 뛰어내리기 안내: 바라보는 쪽 이만큼(m) 안의 땅이 `DROP_M` 넘게 꺼지면. 내려선 것도 같은 높이로 센다.
pub const DROP_LOOK_M: f32 = 3.0;
pub const DROP_M: f32 = 1.0;
/// 모으기 힌트: 이만큼 맞혀도 한 번도 모아 치지 않았으면.
pub const CHARGE_TIP_HITS: u32 = 12;
/// 교체 공격 힌트(0272 1b): 바꿔 든 적이 있고 이만큼 맞혔는데 한 번도 교체 공격이 없었으면 — 바꾸기를 배운 바로 뒤가 아니라
/// 손에 익은 뒤에(바꾸기 힌트와 줄지어 뜨지 않게).
pub const SWAP_STRIKE_TIP_HITS: u32 = 8;

/// 지금의 상황(앱이 월드에서 모은다).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Situation {
    pub hp_low: bool,
    pub has_flask: bool,
    /// 깨어 있는 엘리트·문지기가 곁에 있다.
    pub big_foe: bool,
    pub locked: bool,
    /// 부무기가 있다 · 한손 무기에 방패를 들었다 · 배운 스킬이 든 무기로 안 나가는 칸이 있다 · 가방에 여벌이 있다(0223).
    pub has_sub: bool,
    pub can_block: bool,
    pub unfit: bool,
    pub spare: bool,
    /// 곁에 떨어진 것이 있는데 가방이 가득이다(0226).
    pub bag_blocked: bool,
    /// 완드를 들었다(0274 ⑥).
    pub wand: bool,
    /// 락온 중이고 바꿀 대상이 있다(0298 — `World::can_switch_lock`).
    pub switch: bool,
    /// 쿼터뷰로 보는 중이고 길 위에 걸친 것이 곁에 있다 · 바라보는 쪽이 꺼져 있다 · 깨어 있는 적이 곁에 있다(0398).
    pub under: bool,
    pub ledge: bool,
    pub fight: bool,
}

impl Tip {
    /// 몸의 걸음을 기다리지 않는 것: 등잔(살아남는 일이 먼저, 0213)과 땅·시점(0398 — 그 자리가 걸음보다 먼저 온다).
    fn early(self) -> bool {
        matches!(self, Tip::Flask | Tip::View | Tip::Drop)
    }

    /// 자리를 옮겨 다시 뜨는 것(땅 · 시점)의 번호.
    pub fn place(self) -> Option<usize> {
        [Tip::View, Tip::Drop].iter().position(|t| *t == self)
    }

    pub fn bit(self) -> u16 {
        1 << self as u16
    }

    /// 이 힌트를 띄울 때인가. 몸의 걸음(걷기~패링) 동안은 그 판과 겹치지 않게 기다린다(`at` = 튜토리얼의 지난 걸음 수) —
    /// `early`는 기다리지 않는다(등잔 — 0213, 사장 "물약 먹는 안내가 없음": 처음 크게 맞는 때가 바로 패링 걸음이다. 살아남는 일이 먼저).
    pub fn due(self, at: u8, now: &Situation, s: &Seen) -> bool {
        if at < AFTER_BASICS && !self.early() {
            return false;
        }
        match self {
            Tip::Flask => now.hp_low && now.has_flask && s.gulps == 0,
            Tip::Lock => now.big_foe && !now.locked,
            Tip::Charge => s.hits >= CHARGE_TIP_HITS && s.charged == 0,
            Tip::Swap => now.has_sub && s.swaps == 0,
            Tip::Block => now.can_block && s.blocks == 0,
            Tip::Unfit => now.unfit,
            Tip::Type => s.ails > 0,
            Tip::Spare => now.spare,
            Tip::Full => now.bag_blocked,
            Tip::SwapStrike => {
                now.has_sub && s.swaps > 0 && s.hits >= SWAP_STRIKE_TIP_HITS && s.swap_strikes == 0
            }
            Tip::Curse => now.wand && s.curses == 0,
            Tip::Switch => now.switch,
            // 싸우는 동안에는 말을 걸지 않는다 — 땅과 시점은 급하지 않다.
            Tip::View => now.under && !now.fight && s.views == 0,
            Tip::Drop => now.ledge && !now.fight && s.drops == 0,
        }
    }

    /// 할 일을 했다 — 일찍 걷는다. 알리기만 하는 힌트(타입·여벌)는 제 시간만큼 떠 있다.
    pub fn done(self, now: &Situation, s: &Seen) -> bool {
        match self {
            Tip::Flask => !now.hp_low || s.gulps > 0,
            Tip::Lock => now.locked,
            Tip::Charge => s.charged > 0,
            Tip::Swap => s.swaps > 0,
            Tip::Block => s.blocks > 0,
            Tip::Unfit => !now.unfit,
            Tip::Type | Tip::Spare => false,
            Tip::Full => !now.bag_blocked,
            Tip::SwapStrike => s.swap_strikes > 0,
            Tip::Curse => s.curses > 0 || !now.wand,
            Tip::Switch => !now.locked,
            Tip::View => s.views > 0,
            Tip::Drop => s.drops > 0,
        }
    }

    /// 이 힌트의 버튼들(차례대로 — 둘이면 함께 누른다, 없으면 버튼 없는 알림).
    pub fn binds(self) -> &'static [Bind] {
        match self {
            Tip::Flask => &[Bind::Flask],
            Tip::Lock => &[Bind::Lock],
            Tip::Charge => &[Bind::Attack],
            Tip::Swap | Tip::SwapStrike => &[Bind::Swap],
            Tip::Curse => &[Bind::Cast],
            Tip::Block => &[Bind::Parry],
            // 대상 바꾸기(0338)의 손은 배치표 밖(오른쪽 스틱 · 휠 · 화살표) — 키캡은 앱이 `input::switch_prompt`로 붙인다.
            // 시점(0398)도 같다 — `input::view_prompt`.
            Tip::Switch
            | Tip::Unfit
            | Tip::Type
            | Tip::Spare
            | Tip::Full
            | Tip::View
            | Tip::Drop => &[],
        }
    }

    pub fn text(self, st: &Strings) -> (&'static str, &'static str) {
        match self {
            Tip::Flask => (st.tip_flask, st.tip_flask_d),
            Tip::Lock => (st.tip_lock, st.tip_lock_d),
            Tip::Charge => (st.tip_charge, st.tip_charge_d),
            Tip::Swap => (st.tip_swap, st.tip_swap_d),
            Tip::Block => (st.tip_block, st.tip_block_d),
            Tip::Unfit => (st.tip_unfit, st.tip_unfit_d),
            Tip::Type => (st.tip_type, st.tip_type_d),
            Tip::Spare => (st.tip_spare, st.tip_spare_d),
            Tip::Full => (st.tip_full, st.tip_full_d),
            Tip::SwapStrike => (st.tip_swapstrike, st.tip_swapstrike_d),
            Tip::Curse => (st.tip_curse, st.tip_curse_d),
            Tip::Switch => (st.tip_switch, st.tip_switch_d),
            Tip::View => (st.tip_view, st.tip_view_d),
            Tip::Drop => (st.tip_drop, st.tip_drop_d),
        }
    }

    /// 판에 그릴 한 장(점 없음). 버튼이 둘이면 키캡을 나란히(함께 누른다 — HUD의 부무기 칸과 같은 꼴).
    pub fn hint(self, st: &Strings, key: impl Fn(Bind) -> String) -> Hint {
        let (text, more) = self.text(st);
        Hint {
            at: None,
            key: self.binds().iter().map(|b| key(*b)).collect(),
            text,
            count: None,
            more,
        }
    }
}

/// 땅 · 시점의 안내는 해 볼 때까지 자리를 옮겨 다시 뜬다 — 이만큼 떴으면 그만둔다(#165 QA: 첫 자리에서 놓치면 다시 못 봤다).
pub const PLACE_TIP_TRIES: u8 = 3;
/// 다시 뜨려면 앞서 뜬 자리에서 이만큼(m) 떠나 있어야 한다.
pub const PLACE_TIP_APART: f32 = 16.0;

/// 다음에 띄울 상황 힌트(본 것 `shown` 비트에 없는 것 가운데 표 차례로 처음 때가 된 것).
pub fn next_tip(shown: u16, at: u8, now: &Situation, s: &Seen) -> Option<Tip> {
    TIPS.into_iter()
        .find(|t| shown & t.bit() == 0 && t.due(at, now, s))
}

/// 이 값이 없는 옛 기록이 설 자리: 이미 레벨을 올려 본 방랑자에게는 가르칠 것이 없다. 한 번도 안 올렸으면 몸의 걸음은
/// 건너뛴다 — 스킬은 이미 가졌으니 한 번 써 보고, 잔불이 모이면 "한 단 올리기"가 뜬다(그 길을 못 찾은 판이다).
pub fn start_for_old(level: u32) -> u8 {
    if level >= 1 {
        DONE
    } else {
        AFTER_BASICS
    }
}

/// 판에 설 수 있는 힌트 전부(시험 — 자리에 드는가): 걸음마다(사실에 따라 갈리는 글까지) + 상황 힌트.
#[cfg(test)]
pub fn every_hint(st: &Strings) -> Vec<Hint> {
    let mut out = Vec::new();
    for at in 0..DONE {
        for (can_learn, embers) in [(true, 25), (true, 50), (false, 50)] {
            let f = Facts {
                embers,
                cost: Some(50),
                level: 0,
                spent: false,
                knows_skill: true,
                can_learn,
                gift: 1,
            };
            out.extend(Tutor::new(at).hint(st, &f, 0, |_| String::new()));
        }
    }
    out.extend(TIPS.iter().map(|t| t.hint(st, |_| String::new())));
    // 터치의 시점 안내(0398)는 풀이만 다르다.
    let mut touch = Tip::View.hint(st, |_| String::new());
    touch.more = st.tip_view_touch_d;
    out.push(touch);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 새 판의 사실: 잔불도 레벨도 점수도 없다.
    fn facts() -> Facts {
        Facts {
            embers: 0,
            cost: Some(50),
            level: 0,
            spent: false,
            knows_skill: false,
            can_learn: false,
            gift: 0,
        }
    }

    fn at(t: &Tutor) -> Option<Step> {
        t.step()
    }

    /// 걸음은 차례대로 — 걷기 → 공격 세 타 → 회피 → 패링 → (상) → 쉬고 배우기 → 쓰기 → 한 단 올리기. 걸음마다 그 일을
    /// 해야 넘어간다.
    #[test]
    fn the_steps_go_in_order_and_each_waits_for_its_deed() {
        let mut t = Tutor::new(0);
        let mut f = facts();
        assert_eq!(at(&t), Some(Step::Move));
        assert!(!t.tick(&f, false, 0.1));
        t.seen.moved = MOVE_M;
        assert!(t.tick(&f, false, 0.1));
        assert_eq!(at(&t), Some(Step::Attack));
        assert_eq!(t.fresh, FRESH_TIME, "a new step shows bright");
        t.seen.hits = HITS - 1;
        assert!(!t.tick(&f, false, 0.1));
        t.seen.hits = HITS;
        t.tick(&f, false, 0.1);
        assert_eq!(at(&t), Some(Step::Dodge));
        t.seen.dodges = 1;
        t.tick(&f, false, 0.1);
        assert_eq!(at(&t), Some(Step::Parry));
        assert!(!t.owes_reward(&f), "not before the body steps are done");
        t.seen.parries = 1;
        t.tick(&f, false, 0.1);
        assert_eq!((at(&t), t.at), (Some(Step::Learn), AFTER_BASICS));
        // 상: 한 번 — 받으면(몫이 찬다) 다시 주지 않는다.
        assert!(t.owes_reward(&f));
        f.gift = REWARD_POINTS;
        f.can_learn = true;
        assert!(!t.owes_reward(&f));
        assert!(
            !t.tick(&f, false, 0.1),
            "resting and learning is up to them"
        );
        f.spent = true;
        f.knows_skill = true;
        f.can_learn = false;
        t.tick(&f, false, 0.1);
        assert_eq!(at(&t), Some(Step::Skill));
        t.seen.skills = 1;
        t.tick(&f, false, 0.1);
        assert_eq!(at(&t), Some(Step::Level));
        f.embers = 50;
        assert!(!t.tick(&f, false, 0.1), "having the embers is not raising");
        f.embers = 0;
        f.level = 1;
        f.cost = Some(75);
        t.tick(&f, false, 0.1);
        assert_eq!((at(&t), t.at), (None, DONE));
        assert!(!t.tick(&f, false, 0.1), "done stays done");
    }

    /// 앞질러 한 일은 그 걸음에 닿는 순간 지나간다(본 것은 처음부터 쌓인다) — 걷다 말고 구르고 벤 사람에게 다시 시키지 않는다.
    #[test]
    fn deeds_done_early_are_not_asked_again() {
        let mut t = Tutor::new(0);
        t.seen = Seen {
            moved: 1.0,
            hits: 5,
            dodges: 2,
            ..Seen::default()
        };
        assert!(!t.tick(&facts(), true, 0.1), "still has to walk");
        t.seen.moved = 9.0;
        assert!(t.tick(&facts(), true, 0.1));
        assert_eq!(at(&t), Some(Step::Parry), "attack and dodge went by");
    }

    /// 0209 T3: 패링은 곁에서 적의 공격 예고를 `PARRY_TELLS`번 보면 넘어간다(맞든 피하든 — 20초를 버티다 쓰러지지 않게).
    #[test]
    fn parry_passes_after_seeing_a_few_attacks() {
        let mut t = Tutor::new(3);
        t.seen.tells = PARRY_TELLS - 1;
        t.tick(&facts(), true, 0.1);
        assert_eq!(at(&t), Some(Step::Parry));
        t.seen.tells = PARRY_TELLS;
        t.tick(&facts(), true, 0.1);
        assert_eq!(at(&t), Some(Step::Learn));
    }

    /// 0209 T2: 상황 힌트 — 몸의 걸음 동안은 기다리고, 때가 오면 표 차례로 하나, 본 것(비트)은 다시 띄우지 않는다.
    /// 할 일을 하면 일찍 걷힌다. 판에 점이 없다.
    #[test]
    fn situational_tips_come_once_when_their_moment_comes() {
        let low = Situation {
            hp_low: true,
            has_flask: true,
            ..Situation::default()
        };
        let s = Seen::default();
        // 0213: 등잔은 몸의 걸음 동안에도 — 처음 크게 맞는 때가 패링 걸음이다.
        assert_eq!(
            next_tip(0, AFTER_BASICS - 1, &low, &s),
            Some(Tip::Flask),
            "the lamp does not wait for the body steps"
        );
        assert_eq!(next_tip(0, AFTER_BASICS, &low, &s), Some(Tip::Flask));
        let drank = Seen { gulps: 1, ..s };
        assert_eq!(next_tip(0, DONE, &low, &drank), None, "drunk once — known");
        assert!(Tip::Flask.done(&low, &drank), "drinking clears it");
        assert_eq!(
            next_tip(0, DONE, &low, &s),
            Some(Tip::Flask),
            "after the tutorial too"
        );
        assert_eq!(next_tip(Tip::Flask.bit(), DONE, &low, &s), None, "once");
        let dry = Situation {
            has_flask: false,
            ..low
        };
        assert_eq!(
            next_tip(0, DONE, &dry, &s),
            None,
            "no lamp left, nothing to say"
        );
        let big = Situation {
            big_foe: true,
            ..Situation::default()
        };
        assert_eq!(
            next_tip(0, AFTER_BASICS - 1, &big, &s),
            None,
            "the others wait for the body steps"
        );
        assert_eq!(next_tip(0, DONE, &big, &s), Some(Tip::Lock));
        assert!(Tip::Lock.done(
            &Situation {
                locked: true,
                ..big
            },
            &s
        ));
        let mashing = Seen {
            hits: CHARGE_TIP_HITS,
            ..Seen::default()
        };
        assert_eq!(
            next_tip(0, DONE, &Situation::default(), &mashing),
            Some(Tip::Charge)
        );
        let charged = Seen {
            charged: 1,
            ..mashing
        };
        assert_eq!(next_tip(0, DONE, &Situation::default(), &charged), None);
        for st in [&crate::i18n::KO, &crate::i18n::EN] {
            for t in TIPS {
                let h = t.hint(st, |_| "K".into());
                assert!(h.at.is_none() && !h.text.is_empty() && !h.more.is_empty());
            }
        }
        // 비트는 서로 겹치지 않는다(기록 하나에 셋).
        let bits: u16 = TIPS.iter().map(|t| t.bit()).fold(0, |a, b| {
            assert_eq!(a & b, 0);
            a | b
        });
        assert_eq!(bits.count_ones(), TIPS.len() as u32);
    }

    /// 0223의 새 것들: 부무기가 생기면 바꿔 들기(바꿔 들면 걷힌다), 방패를 들면 막기, 안 맞는 스킬 칸, 처음 걸린 타입, 처음 든 여벌 —
    /// 저마다 그 때에 한 번.
    #[test]
    fn the_new_arms_and_loot_get_their_one_tip_each() {
        let s = Seen::default();
        let none = Situation::default();
        let with = |f: fn(&mut Situation)| {
            let mut n = none;
            f(&mut n);
            n
        };
        let sub = with(|n| n.has_sub = true);
        assert_eq!(next_tip(0, DONE, &sub, &s), Some(Tip::Swap));
        assert_eq!(Tip::Swap.binds(), [Bind::Swap]);
        let swapped = Seen { swaps: 1, ..s };
        assert_eq!(next_tip(0, DONE, &sub, &swapped), None, "already knows");
        assert!(Tip::Swap.done(&sub, &swapped));
        let shield = with(|n| n.can_block = true);
        assert_eq!(next_tip(0, DONE, &shield, &s), Some(Tip::Block));
        assert!(Tip::Block.done(&shield, &Seen { blocks: 1, ..s }));
        let unfit = with(|n| n.unfit = true);
        assert_eq!(next_tip(0, DONE, &unfit, &s), Some(Tip::Unfit));
        assert!(Tip::Unfit.done(&none, &s), "fits again — gone");
        assert_eq!(
            next_tip(0, DONE, &none, &Seen { ails: 1, ..s }),
            Some(Tip::Type)
        );
        let spare = with(|n| n.spare = true);
        assert_eq!(next_tip(0, DONE, &spare, &s), Some(Tip::Spare));
        // 0226: 가방이 가득이라 못 줍는 것 곁에서 — 자리를 만들거나 떠나면 걷힌다.
        let blocked = with(|n| n.bag_blocked = true);
        assert_eq!(next_tip(0, DONE, &blocked, &s), Some(Tip::Full));
        assert!(Tip::Full.done(&none, &s) && !Tip::Full.done(&blocked, &s));
        // 몸의 걸음 동안은 모두 기다린다.
        assert_eq!(next_tip(0, AFTER_BASICS - 1, &sub, &s), None);
    }

    /// 0398: 땅과 시점의 안내 둘 — 몸의 걸음을 기다리지 않고(그 자리가 먼저 온다) 싸우는 동안에는 조용하다. 해 보면 걷힌다.
    #[test]
    fn the_ground_and_view_tips_come_early_but_never_in_a_fight() {
        let s = Seen::default();
        let under = Situation {
            under: true,
            ..Default::default()
        };
        let ledge = Situation {
            ledge: true,
            ..Default::default()
        };
        for (now, tip) in [(under, Tip::View), (ledge, Tip::Drop)] {
            assert_eq!(next_tip(0, 0, &now, &s), Some(tip), "before the basics");
            assert_eq!(next_tip(0, DONE, &now, &s), Some(tip), "an old record too");
            assert_eq!(next_tip(tip.bit(), 0, &now, &s), None, "once");
            assert_eq!(next_tip(0, 0, &Situation { fight: true, ..now }, &s), None);
            assert!(!tip.done(&now, &s));
        }
        assert!(Tip::View.done(&under, &Seen { views: 1, ..s }));
        assert!(Tip::Drop.done(&ledge, &Seen { drops: 1, ..s }));
        // 옛 기록의 비트를 건드리지 않는다.
        assert_eq!((Tip::View.bit(), Tip::Drop.bit()), (1 << 13, 1 << 14));
    }

    /// 0399: 땅 · 시점의 안내는 해 볼 때까지 다음 자리에서 다시 뜬다(같은 자리에서는 아니다) — 세 번이면 그만둔다.
    #[test]
    fn a_missed_place_tip_comes_again_further_on_until_it_is_tried() {
        let at = |x: f32| Vec3::new(x, 0.0, 0.0);
        let mut t = Tutor::new(0);
        t.tell(Tip::View, at(0.0));
        assert!(!t.learned(Tip::View));
        assert!(!t.moved_on(Tip::View, at(5.0)));
        assert!(t.moved_on(Tip::View, at(PLACE_TIP_APART + 1.0)));
        let mut tried = t;
        tried.seen.views = 1;
        assert!(tried.learned(Tip::View) && !tried.learned(Tip::Drop));
        for i in 1..PLACE_TIP_TRIES {
            t.tell(Tip::View, at(20.0 * i as f32));
        }
        assert!(t.learned(Tip::View), "told often enough");
        // 다른 안내는 전처럼 뜨는 순간 기록된다.
        assert!(TIPS.iter().filter(|t| t.place().is_some()).count() == 2);
    }

    /// 경사로로 내려온 것은 세지 않고, 한 번에 1m 넘게 내려선 것만 센다.
    #[test]
    fn walking_down_a_ramp_is_not_a_drop() {
        let mut t = Tutor::new(0);
        for i in 0..40 {
            t.stand(2.0 - 0.05 * i as f32);
        }
        assert_eq!(t.seen.drops, 0);
        t.stand(-2.0);
        assert_eq!(t.seen.drops, 1);
        t.stand(-2.0);
        assert_eq!(t.seen.drops, 1);
    }

    /// 0272 1b: 교체 공격의 힌트 — 바꿔 들 줄 알고(바꾸기 힌트는 걷혔다) 평타도 손에 익었는데 한 번도 교체 공격이 없었을 때 한 번.
    /// 내면 걷힌다. 보조무기가 없으면 뜨지 않는다. 버튼은 바꾸기.
    #[test]
    fn the_swap_attack_tip_waits_for_a_swap_and_some_hits_and_goes_when_done() {
        let sub = Situation {
            has_sub: true,
            ..Default::default()
        };
        let knows = Seen {
            swaps: 1,
            hits: SWAP_STRIKE_TIP_HITS,
            ..Default::default()
        };
        assert_eq!(next_tip(0, DONE, &sub, &knows), Some(Tip::SwapStrike));
        assert_eq!(Tip::SwapStrike.binds(), [Bind::Swap]);
        // 아직 바꿔 든 적이 없으면 바꾸기 힌트가 먼저, 맞힌 수가 모자라면 조용하다.
        let fresh = Seen { swaps: 0, ..knows };
        assert_eq!(next_tip(0, DONE, &sub, &fresh), Some(Tip::Swap));
        let few = Seen { hits: 2, ..knows };
        assert_eq!(next_tip(0, DONE, &sub, &few), None);
        assert_eq!(next_tip(0, DONE, &Situation::default(), &knows), None);
        // 냈다 — 걷힌다. 본 것은 한 번뿐(비트는 다른 힌트와 겹치지 않는다).
        let did = Seen {
            swap_strikes: 1,
            ..knows
        };
        assert!(Tip::SwapStrike.done(&sub, &did) && !Tip::SwapStrike.done(&sub, &knows));
        assert_eq!(next_tip(0, DONE, &sub, &did), None);
        assert_eq!(next_tip(Tip::SwapStrike.bit(), DONE, &sub, &knows), None);
        for t in TIPS {
            assert_eq!(
                TIPS.iter().filter(|o| o.bit() == t.bit()).count(),
                1,
                "{t:?}"
            );
        }
    }

    /// 0274 ⑥: 완드를 처음 쥐면 한 번 — "손이 아는 말이 있다"(계약은 잊혔지만 손이 저주의 꼴을 안다). 버튼은 원거리 공격,
    /// 저주탄을 날리거나 완드를 내리면 걷힌다. 날려 본 적이 있으면(다른 판에서라도 — 비트) 다시 뜨지 않는다.
    #[test]
    fn the_curse_tip_comes_once_when_a_wand_is_first_held() {
        let wand = Situation {
            wand: true,
            ..Default::default()
        };
        let s = Seen::default();
        assert_eq!(next_tip(0, DONE, &wand, &s), Some(Tip::Curse));
        assert_eq!(Tip::Curse.binds(), [Bind::Cast]);
        assert_eq!(next_tip(0, DONE, &Situation::default(), &s), None);
        let cast = Seen { curses: 1, ..s };
        assert!(Tip::Curse.done(&wand, &cast) && !Tip::Curse.done(&wand, &s));
        assert!(
            Tip::Curse.done(&Situation::default(), &s),
            "put the wand away"
        );
        assert_eq!(next_tip(Tip::Curse.bit(), DONE, &wand, &s), None);
        // 몸의 걸음 동안은 기다린다.
        assert_eq!(next_tip(0, AFTER_BASICS - 1, &wand, &s), None);
        let (head, more) = Tip::Curse.text(crate::i18n::s());
        assert!(!head.is_empty() && !more.is_empty());
    }

    /// 0298: 락온 중 바꿀 대상이 처음 생기면 한 번 — 손은 배치표 밖(0338 — 오른쪽 스틱 · 휠 · 화살표), 락온을 놓으면 걷힌다.
    /// 비트는 겹치지 않는다.
    #[test]
    fn the_switch_tip_comes_once_when_a_lock_first_has_another_foe() {
        let s = Seen::default();
        let two = Situation {
            locked: true,
            switch: true,
            ..Default::default()
        };
        assert_eq!(next_tip(0, DONE, &two, &s), Some(Tip::Switch));
        assert!(Tip::Switch.binds().is_empty(), "the hand is off the table");
        let alone = Situation {
            switch: false,
            ..two
        };
        assert_eq!(
            next_tip(0, DONE, &alone, &s),
            None,
            "nobody else to switch to"
        );
        assert!(!Tip::Switch.done(&two, &s) && Tip::Switch.done(&Situation::default(), &s));
        assert_eq!(next_tip(Tip::Switch.bit(), DONE, &two, &s), None);
        assert_eq!(next_tip(0, AFTER_BASICS - 1, &two, &s), None);
        assert_eq!(Tip::Switch.bit(), 1 << 12);
    }

    /// 패링은 막히지 않는다: 깨어 있는 적 곁에서 `PARRY_GIVE_UP`초를 못 하면 넘어간다(상도 받는다 — 해 본 것으로 친다).
    /// 적이 없는 동안은 세지 않는다.
    #[test]
    fn parry_gives_up_after_a_while_in_a_fight() {
        let mut t = Tutor::new(3);
        assert_eq!(at(&t), Some(Step::Parry));
        for _ in 0..1000 {
            t.tick(&facts(), false, 0.1);
        }
        assert_eq!(at(&t), Some(Step::Parry), "no fight, no clock");
        let ticks = (PARRY_GIVE_UP / 0.1) as usize;
        for _ in 0..ticks - 2 {
            t.tick(&facts(), true, 0.1);
        }
        assert_eq!(at(&t), Some(Step::Parry));
        for _ in 0..4 {
            t.tick(&facts(), true, 0.1);
        }
        assert_eq!(at(&t), Some(Step::Learn));
        assert!(t.owes_reward(&facts()));
    }

    /// 0169 상의 규칙: 지금의 상태로 본다 — 몸의 걸음을 지났고(이어한 판도), 걸음이 남았고, 기록의 몫이 비었을 때 한 번.
    /// 옛 기록(몫 둘)·다 지난 판에는 주지 않는다.
    #[test]
    fn the_reward_is_owed_once_after_the_body_steps() {
        assert_eq!(REWARD_POINTS, 1);
        let f = facts();
        for i in 0..AFTER_BASICS {
            assert!(!Tutor::new(i).owes_reward(&f), "step {i}");
        }
        for i in AFTER_BASICS..DONE {
            assert!(Tutor::new(i).owes_reward(&f), "step {i} — a resumed run");
            assert!(!Tutor::new(i).owes_reward(&Facts { gift: 1, ..f }));
            assert!(!Tutor::new(i).owes_reward(&Facts { gift: 2, ..f }));
        }
        assert!(!Tutor::new(DONE).owes_reward(&f));
    }

    /// 할 수 없는 일은 시키지 않는다: 배울 점수가 없으면 "배운다" 힌트가, 잔불이 첫 레벨 값에 못 미치면 "올린다" 힌트가
    /// 뜨지 않는다(걸음은 그대로 기다린다 — 0123: 첫 레벨은 한 판이 걸린다, 그동안 힌트가 화면에 머물지 않게).
    #[test]
    fn a_hint_shows_only_when_its_deed_can_be_done() {
        let st = &crate::i18n::KO;
        let key = |_: Bind| String::new();
        let f = facts();
        let learn = Tutor::new(4);
        assert_eq!(learn.hint(st, &f, 0, key), None, "no point yet");
        let ready = Facts {
            can_learn: true,
            gift: 1,
            ..f
        };
        assert!(learn.hint(st, &ready, 0, key).is_some());
        let level = Tutor::new(6);
        assert_eq!(level.step(), Some(Step::Level));
        // 0213: 값의 반이 모이기 전에는 조용하다(스킬을 쓰자마자 "0 / 50"이 떠 있지 않게).
        assert_eq!(level.hint(st, &Facts { embers: 24, ..f }, 0, key), None);
        // 0209 T4: 반부터는 판이 남는다 — "잔불을 모은다 n / 값"으로. 모이면 "쉼터에서 쉰다".
        let half = level.hint(st, &Facts { embers: 25, ..f }, 0, key).unwrap();
        assert_eq!((half.text, half.count), (st.tut_gather, Some((25, 50))));
        let short = level.hint(st, &Facts { embers: 49, ..f }, 0, key).unwrap();
        assert_eq!((short.text, short.count), (st.tut_gather, Some((49, 50))));
        let full = level.hint(st, &Facts { embers: 50, ..f }, 0, key).unwrap();
        assert_eq!((full.text, full.count), (st.tut_rest, None));
        // 다 올린 판(값이 없다)은 지난 것.
        assert!(Step::Level.met(&Seen::default(), &Facts { cost: None, ..f }));
        // 몸의 걸음은 늘 보인다.
        for i in 0..AFTER_BASICS {
            assert!(Tutor::new(i).hint(st, &f, 0, key).is_some(), "step {i}");
        }
    }

    /// 뒤쪽 걸음은 사실로 본다: 이미 배운 기술·이미 올린 레벨은 지나가고, 패시브만 연 판은 "스킬 쓰기"에 붙잡히지 않는다.
    #[test]
    fn the_later_steps_read_the_facts() {
        let f = facts();
        let passive_only = Facts { spent: true, ..f };
        let mut t = Tutor::new(AFTER_BASICS);
        t.tick(&passive_only, false, 0.1);
        assert_eq!(at(&t), Some(Step::Level), "nothing to use — on to the last");
        let knows = Facts {
            spent: true,
            knows_skill: true,
            ..f
        };
        let mut t = Tutor::new(AFTER_BASICS);
        t.tick(&knows, false, 0.1);
        assert_eq!(at(&t), Some(Step::Skill), "use it once");
        let leveled = Facts {
            level: 2,
            cost: Some(100),
            ..knows
        };
        t.seen.skills = 1;
        t.tick(&leveled, false, 0.1);
        assert_eq!(t.at, DONE);
    }

    /// 옛 기록: 레벨을 올려 본 판은 다 지난 것으로, 한 번도 안 올린 판은 몸의 걸음을 건너뛴다(스킬은 이미 가졌다).
    #[test]
    fn an_old_record_skips_what_it_already_knows() {
        assert_eq!(start_for_old(3), DONE);
        assert_eq!(start_for_old(0), AFTER_BASICS);
        assert_eq!(STEPS[AFTER_BASICS as usize], Step::Learn);
        assert_eq!(Tutor::new(200).at, DONE, "a hand-edited record");
        // 옛 기록의 사실(처음의 둘을 가졌고 몫이 둘): 상은 없고, 스킬을 한 번 쓰면 마지막 걸음이 조용히 기다린다.
        let old = Facts {
            spent: true,
            knows_skill: true,
            gift: 2,
            ..facts()
        };
        let mut t = Tutor::new(start_for_old(0));
        assert!(!t.owes_reward(&old));
        t.tick(&old, false, 0.1);
        assert_eq!(at(&t), Some(Step::Skill));
    }

    /// 힌트 한 장(0171): 걸음 점의 자리 · 버튼(키캡) · 할 일 · 세는 수는 글 밖에 따로 · 풀이. 글에 "{0}"·"[n/N]"이 남지
    /// 않는다 — 걸음은 점이, 세는 수는 제 칸이 말한다.
    #[test]
    fn the_hint_carries_the_step_the_button_the_deed_and_the_count() {
        let key = |b: Bind| format!("<{}>", b as usize);
        // 어느 걸음이든 보이게: 배울 점수도, 올릴 잔불도 있다.
        let f = Facts {
            can_learn: true,
            embers: 50,
            ..facts()
        };
        for st in [&crate::i18n::KO, &crate::i18n::EN] {
            let mut t = Tutor::new(0);
            let h = t.hint(st, &f, 0, key).unwrap();
            assert!(
                (h.at, h.key.as_str(), h.count) == (Some(0), "", None),
                "{h:?}"
            );
            t.at = 1;
            t.seen.hits = 9;
            let h = t.hint(st, &f, 0, key).unwrap();
            assert_eq!(h.key, format!("<{}>", Bind::Attack as usize));
            assert_eq!((h.at, h.count), (Some(1), Some((HITS, HITS))), "capped");
            assert!(!h.more.is_empty());
            // 터치: 버튼 이름이 비면 글만.
            let bare = t.hint(st, &f, 0, |_| String::new()).unwrap();
            assert!(bare.key.is_empty() && bare.text == h.text);
            t.at = 4;
            let learn = t.hint(st, &f, 0, key).unwrap();
            t.at = 6;
            let level = t.hint(st, &f, 0, key).unwrap();
            assert_eq!(level.text, learn.text, "both say: rest at a hearth");
            assert_ne!(level.more, learn.more);
            t.at = 5;
            for (slot, b) in [(0, Bind::Skill1), (1, Bind::Skill2)] {
                let h = t.hint(st, &f, slot, key).unwrap();
                assert_eq!(h.key, format!("<{}>", b as usize));
            }
            for i in 0..DONE {
                t.at = i;
                let h = t.hint(st, &f, 0, key).unwrap();
                let clean = |s: &str| !s.contains('{') && !s.contains('[') && !s.contains('(');
                assert!(clean(h.text) && h.text.chars().count() >= 2, "{h:?}");
                assert!(clean(h.more) && !h.more.is_empty(), "{h:?}");
                assert_eq!(h.count.is_some(), STEPS[i as usize] == Step::Attack);
            }
            t.at = DONE;
            assert_eq!(t.hint(st, &f, 0, key), None);
        }
    }
}
