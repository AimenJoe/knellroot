//! 놓지 못한 실(0392 5절 — 뿌리 아래의 문지기, 이름은 가칭): 싸움터 한가운데의 곧은 뿌리와 그 둘레에서 바닥을 쥔 마디 넷. 몸은
//! 모두 `Kind::Holdfast`의 `Enemy`다 — 곧은 뿌리(`Enemy::taproot`, `strand` 없음)는 스테이지가 드는 문지기이고 마디 넷(`strand`
//! 0 ~ 3, `Enemy::grip_knot`)은 `World::spawn`이 뿌리 바로 뒤에 세운다. 쥠 · 당김 · 펴짐의 규칙은 여기.
//!
//! - **띠는 체력이 아니라 쥔 정도다**: 마디마다 `HOLD_CELLS` 칸, 뿌리의 `hp` = 남은 칸의 합(이 틱이 맞춘다 — 스테이지의 띠 · 끝이
//!   뿌리 하나를 본다). 뿌리도 마디도 무엇으로 쳐도 튕긴다(`Enemy::palm`) — 체력 · 자세 · 타입이 들지 않는다.
//! - **당김**: 쥐고 있는 마디에서 가닥 하나가 방랑자 쪽으로 뻗는다(`Enemy::pull` → `Atk::Hook`: 길 예고 = 받아칠 것).
//!   - 받아치면 가닥이 늘어지고(`HOLD_SLACK` 휘청) 그 마디가 한 칸 풀린다(`parries_land`가 `hold_parried`를 부른다).
//!   - 비키면(막아도) 가닥이 `HOLD_TAUT`초 바닥에 팽팽히 남는다 — 그동안 손의 타 · 탄이 가닥에 닿으면 한 칸 풀린다(`strike_strand` ·
//!     `bolt_strand`). 칠 수 있는 것은 팽팽한 가닥뿐이다. 가닥 하나에 한 칸.
//!   - 붙잡히면 피해 + 뿌리 쪽으로 끌린다(`HOLD_DRAG`초, 당기는 뿌리의 빠르기 `ROOT_PULL` — 구르기 · 뛰기는 땅에서 떨어져 안 끌린다).
//!     풀린 칸은 되조이지 않는다(칸을 올리는 코드는 싸움을 처음부터 세우는 `hold_reset` 하나뿐).
//! - **지나온 수**: 당김이 끝나면 곧은 뿌리가 그 마디의 수를 쓴다(`Enemy::act` — 있는 수를 빌린다): 첫째 마디 퍼지는 고리(넘는다) ·
//!   둘째 고리 둘(넘는다) · 셋째 방랑자 쪽으로 솟는 줄(비킨다) · 넷째는 수 대신 가닥 둘을 차례로(받아친다).
//! - **펴짐**: 칸이 다 풀린 마디는 바닥을 놓는다(`Enemy::unfold` — 쓰러짐이 아니다: 잔불 · 쓰러뜨린 수 없음). 펴진 마디는 그 판에서
//!   다시 쥐지 않는다 — 쉬어도 쓰러졌다 돌아와도(`Hold::open`은 월드가 드는 판의 것이라 스테이지가 문지기를 새로 세워도 남는다).
//!   **기록에는 쓰지 않는다**(0392 12절 1). 덜 풀린 마디의 칸은 싸움이 다시 서면 처음으로(쥔 것의 손가락과 같다).
//! - **2단계**(마디 `HOLD_ROUSE_OPEN`개가 펴진 순간 — 체력 반이 아니다): 곧은 뿌리가 전환의 길(`Rise`)을 빌려 둘레의 가닥을 한 번
//!   조였다 푼다(곁의 방랑자가 피해 없이 밀려난다). 그 뒤로는 남은 마디가 번갈아 당기고 쉼이 준다(`HOLD_REST_ROUSED`).
//! - **마지막 가닥**(0392 3절 · 5절 — 넷이 다 펴진 뒤, `Last`): 뿌리에서 가장 굵은 가닥이 방랑자에게 온다(길의 예고 → 뻗음). 피해가
//!   없고 쓰러뜨리지 못하고 놓칠 수 없다 — 구르거나 뛰어 비키면 걷혔다 다시 온다. 닿으면 받아치는 중이든 아니든 결과는 같다:
//!   실이 방랑자를 쥐고 방랑자가 가닥을 쥔다(`Last::Held` — 걷기 · 다른 동작이 멎는다, 끌려가지 않는다).
//! - **쥐었다 떼기**(175-3): 쥐인 뒤 `HOLD_LAST_PROMPT`초에 안내가 뜬다. 그 뒤에 **새로 누른** 공격 버튼만 쥐기다(앞에서부터 누르고
//!   있던 손은 한 번 떼었다 다시 눌러야 한다 — 12절 3). 누르고 있는 동안 쥔다(시간 제한 없음 — 아무것도 바뀌지 않는다). 떼면 손이
//!   펴지고 실이 놓인다(`release`). `HOLD_GRIP_MIN`초보다 짧게 스친 누름은 놓지 않는다.
//! - **끝**: 놓인다(`release` — 쓰러짐이 아니다). 넷째 마디가 펴진 때부터 공격 버튼은 타를 내지 않는다(`hold_mask`).
use super::*;
use crate::tuning::{
    BOLT_RADIUS, HOLD_ACT_WAIT, HOLD_CELLS, HOLD_DRAG, HOLD_DRAG_STOP, HOLD_FIRST_PULL,
    HOLD_GRIP_MIN, HOLD_KNOTS, HOLD_LAST_AGAIN, HOLD_LAST_AIM, HOLD_LAST_LEN, HOLD_LAST_PROMPT,
    HOLD_LAST_R, HOLD_LAST_SPEED, HOLD_LAST_TELE, HOLD_LAST_WAIT, HOLD_REST, HOLD_REST_ROUSED,
    HOLD_ROUSE_OPEN, HOLD_STRAND_R, HOLD_TWIN_GAP, ROOT_PULL,
};

/// 팽팽한 가닥을 재는 걸음(m) — 가닥을 이만큼씩 끊어 칼끝 · 탄에 닿는지 본다.
const STRAND_STEP: f32 = 0.5;
/// 팽팽한 가닥이 떠 있는 높이(m — 맞은 자리의 불똥이 나는 곳. 그림도 이 높이에 가닥을 건다).
pub const STRAND_HIT_Y: f32 = 0.6;

/// 그림이 읽는 놓지 못한 실(0392 9절 10 — 몸을 끼울 자리): **몸(곧은 뿌리 기둥) · 마디 넷 · 가닥 · 끄는 줄**을 따로 그릴 수 있게
/// 싸움의 상태를 한 곳에 모은다. 그리기는 월드의 칸을 뒤지지 않고 이것만 읽는다(`World::hold_view`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HoldView {
    /// 곧은 뿌리(몸)의 자리.
    pub root: Vec3,
    /// 둘이 펴진 뒤(2단계)인가.
    pub roused: bool,
    /// 넷이 다 펴져 놓였나.
    pub released: bool,
    /// 마디 넷(차례는 `Enemy::grip_knot_at`의 번호 — 몸에서 `HOLD_SPREAD` m의 대각 넷: (+x, +z) · (+x, −z) · (−x, −z) · (−x, +z).
    /// 쿼터뷰의 화면으로는 오른쪽 아래 → 오른쪽 위 → 왼쪽 위 → 왼쪽 아래).
    pub knots: [Option<KnotView>; HOLD_KNOTS],
    /// 붙잡힌 방랑자를 끄는 줄의 끝(방랑자의 자리) — 끌리는 동안만.
    pub drag: Option<Vec3>,
    /// 마지막 가닥(넷이 다 펴진 뒤 — 예고 · 뻗음 · 쥠).
    pub last: Option<LastView>,
}

/// 마지막 가닥의 모습: 뿌리 `from`에서 `to`까지.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LastView {
    pub from: Vec3,
    pub to: Vec3,
    /// 예고 중이면 그 진행(0 ~ 1 — 길의 띠, 가닥은 아직 없다).
    pub tell: Option<f32>,
    /// 방랑자를 쥐었나.
    pub held: bool,
    /// 방랑자도 쥐고 있나(공격 버튼을 누르고 있다).
    pub gripped: bool,
}

/// 마지막 입력의 안내(HUD가 곁의 할 일 자리에 띄운다 — 0392 12절 4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HoldPrompt {
    /// 공격 버튼을 누르고 있는다(쥔다).
    Grip,
    /// 뗀다(손을 편다).
    Open,
}

/// 마지막 가닥의 걸음(0392 3절 · 5절).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Last {
    /// 아직 마디가 쥐고 있다.
    #[default]
    No,
    /// 숨: 시계가 차면 예고.
    Wait { t: f32 },
    /// 예고: 뿌리에서 `dir` 쪽으로 길의 띠가 선다(지난 초).
    Tell { t: f32, dir: f32 },
    /// 뻗는 중: 앞머리가 뿌리에서 `reach` m.
    Reach { reach: f32, dir: f32 },
    /// 쥐었다: 지난 초 · 안내 뒤에 손이 떼어져 있는 것을 봤나 · 쥔 초(누르고 있는 동안).
    Held {
        t: f32,
        armed: bool,
        grip: Option<f32>,
    },
}

/// 마디 하나.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KnotView {
    pub at: Vec3,
    /// 쥐고 있나(아니면 펴져 바닥에 놓였다).
    pub grips: bool,
    /// 남은 칸(0 ..= `HOLD_CELLS`).
    pub cells: i32,
    /// 펴진 지(초 — 빛깔이 돌아오는 데 쓴다). 쥐고 있으면 0.
    pub open_t: f32,
    /// 이 마디가 내민 가닥(예고가 끝나 뻗는 동안 · 팽팽히 남은 동안 · 걷히는 동안).
    pub strand: Option<StrandView>,
    /// 이 마디의 당김 시계(초 — 그림이 몸의 `pull_k`를 튼다, 0393): 예고 동안 0 … `HOLD_PULL_TELE`(끝 = 가닥이 뻗는 틱), 뻗는 동안
    /// 그 뒤로 흐른다. 당기는 중이 아니면 없다.
    pub pull: Option<f32>,
}

/// 가닥 하나: 마디 곁 `from`에서 `to`까지.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StrandView {
    pub from: Vec3,
    pub to: Vec3,
    /// 살아 있는 가닥인가(뻗는 중이거나 팽팽하다 — 닿으면 붙잡히거나, 치면 풀린다). 아니면 값을 치르고 바닥에 늘어졌다.
    pub live: bool,
}

/// 싸움의 걸음(월드가 건다 — 마디와 뿌리는 스스로 고르지 않는다).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Step {
    /// 쉼: 시계가 차면 다음 당김.
    #[default]
    Rest,
    /// 마디 `k`가 당기는 중(예고 · 뻗음 · 팽팽히 남음 · 늘어짐). `more` = 이 가닥 뒤에 같은 마디가 이어 뻗을 가닥의 수.
    Pull { k: u8, more: u8 },
    /// 가닥 사이(넷째 마디): 시계가 차면 다음 가닥.
    Twin { k: u8, more: u8 },
    /// 당김이 끝났다: 시계가 차면 마디 `k`의 지나온 수.
    Wait { k: u8 },
    /// 곧은 뿌리가 지나온 수를 쓰는 중 — 끝나면 쉼.
    Act,
}

/// 놓지 못한 실의 판(월드가 든다 — 이 문지기가 없는 지역에서는 늘 처음 그대로).
#[derive(Clone, Debug, Default)]
pub struct Hold {
    /// 펴진 마디 — 이 판 내내 남는다(쉬기 · 쓰러짐 뒤에도). 기록에는 없다(0392 12절 1).
    pub open: [bool; HOLD_KNOTS],
    pub step: Step,
    /// 지금 걸음의 시계(초 — 쉼 · 가닥 사이 · 지나온 수까지).
    pub clock: f32,
    /// 이번 가닥이 이미 값을 치렀다(받아쳐졌다 · 맞았다 · 방랑자를 붙잡았다) — 그 뒤로는 팽팽하지 않다.
    pub spent: bool,
    /// 붙잡힌 방랑자가 끌리는 남은 초.
    pub drag: f32,
    /// 2단계에서 번갈아 당기는 차례.
    turn: u8,
    /// 싸움이 서 있나(잠든 뿌리가 깨어난 첫 틱에 시계를 건다).
    live: bool,
    /// 마디가 펴진 뒤 지난 초(그림 — 빛깔이 돌아온다).
    pub open_t: [f32; HOLD_KNOTS],
    /// 마지막 가닥의 걸음(넷이 다 펴진 뒤).
    pub last: Last,
    /// 처음부터 한 칸 풀려 서는 마디(0392 5절 끝 · 9절 8 — 기억의 자리에서 이긴 기억의 몫): 싸움이 설 때마다 그 마디는
    /// `HOLD_CELLS - 1`칸이다. 펴진 마디처럼 판 내내 남고(쉬기 · 쓰러짐 뒤에도) 기록에는 없다(0392 12절 2).
    pub loose: [bool; HOLD_KNOTS],
}

impl Hold {
    /// 펴진 마디의 수.
    pub fn opened(&self) -> usize {
        self.open.iter().filter(|o| **o).count()
    }

    /// 싸움을 처음으로 — 펴진 마디만 남긴다.
    fn rest(&mut self) {
        *self = Hold {
            open: self.open,
            open_t: self.open_t,
            loose: self.loose,
            ..Hold::default()
        };
    }
}

impl World {
    /// 놓지 못한 실의 곧은 뿌리 번호(살아 있든 놓였든).
    pub fn hold_root(&self) -> Option<usize> {
        self.enemies.iter().position(|e| e.taproot())
    }

    /// 놓지 못한 실의 `k`째 마디 번호(쥐고 있든 펴졌든).
    pub fn hold_knot(&self, k: u8) -> Option<usize> {
        self.enemies
            .iter()
            .position(|e| e.grip_knot() && e.strand == Some(k))
    }

    /// 기억의 자리에서 기억 하나를 이겼다(0392 9절 8 — 스테이지가 알린다): 마디 `k`는 이 판 내내 처음부터 한 칸 풀린 채 선다.
    /// 지금 서 있는 싸움의 칸은 건드리지 않는다 — 싸움이 (다시) 설 때 `hold_reset`이 맞춘다.
    pub fn hold_start_loose(&mut self, k: u8) {
        if let Some(l) = self.holdfast.loose.get_mut(k as usize) {
            *l = true;
        }
    }

    /// 마디마다 남은 칸(띠 · 도감 · 모의가 읽는다 — 마디가 없으면 0).
    pub fn hold_cells(&self) -> [i32; HOLD_KNOTS] {
        let mut cells = [0; HOLD_KNOTS];
        for (k, c) in cells.iter_mut().enumerate() {
            if let Some(i) = self.hold_knot(k as u8) {
                *c = self.enemies[i].hp.max(0);
            }
        }
        cells
    }

    /// 지금 팽팽히 남은 가닥: 마디 번호와 바닥의 두 끝(마디 → 가닥 끝). 다 뻗은 뒤 걷히기 전, 값을 치르지 않은 가닥만.
    pub fn taut_strand(&self) -> Option<(usize, Vec3, Vec3)> {
        let Step::Pull { k, .. } = self.holdfast.step else {
            return None;
        };
        if self.holdfast.spent {
            return None;
        }
        let i = self.hold_knot(k)?;
        let e = &self.enemies[i];
        if !e.alive() || !matches!(e.state, EState::Recover { .. }) {
            return None;
        }
        let len = e.strand_reach()?;
        Some((i, e.pos, e.pos + e.facing_dir() * len))
    }

    /// 그림이 읽는 싸움의 모습(`HoldView`) — 놓지 못한 실이 없는 판이면 없다. `alpha` = 틱 사이의 보간.
    pub fn hold_view(&self, alpha: f32) -> Option<HoldView> {
        let r = self.hold_root()?;
        let b = &self.enemies[r];
        let taut = self.taut_strand().map(|(i, ..)| i);
        let mut knots = [None; HOLD_KNOTS];
        for (k, slot) in knots.iter_mut().enumerate() {
            let Some(i) = self.hold_knot(k as u8) else {
                continue;
            };
            let e = &self.enemies[i];
            let at = e.prev.lerp(e.pos, alpha);
            let grips = e.alive();
            let strand = e.strand_reach().filter(|_| grips).map(|reach| {
                let f = e.facing_dir();
                StrandView {
                    from: at + f * e.radius.min(reach),
                    to: at + f * reach,
                    live: taut == Some(i) || matches!(e.state, EState::Wave { .. }),
                }
            });
            let pull = match e.state {
                _ if !grips || e.atk != crate::enemy::Atk::Hook => None,
                EState::Tele { t } => {
                    Some(t / e.tele_dur().max(1e-3) * crate::tuning::HOLD_PULL_TELE)
                }
                EState::Wave { t } => Some(crate::tuning::HOLD_PULL_TELE + t),
                _ => None,
            };
            *slot = Some(KnotView {
                at,
                grips,
                cells: e.hp.clamp(0, HOLD_CELLS),
                open_t: if grips { 0.0 } else { self.holdfast.open_t[k] },
                strand,
                pull,
            });
        }
        Some(HoldView {
            root: b.prev.lerp(b.pos, alpha),
            roused: b.roused,
            released: b.released(),
            knots,
            drag: (self.holdfast.drag > 0.0).then(|| self.player.prev.lerp(self.player.pos, alpha)),
            last: self.last_view(alpha),
        })
    }

    /// 마지막 가닥의 모습(예고 · 뻗음 · 쥠) — 숨을 고르는 동안과 놓인 뒤에는 없다.
    fn last_view(&self, alpha: f32) -> Option<LastView> {
        let r = self.hold_root()?;
        let b = &self.enemies[r];
        if !b.alive() {
            return None;
        }
        let from = b.pos;
        let along = |dir: f32, len: f32| {
            let (sn, cs) = dir.sin_cos_d();
            from + vec3(sn, 0.0, cs) * len
        };
        match self.holdfast.last {
            Last::No | Last::Wait { .. } => None,
            Last::Tell { t, dir } => Some(LastView {
                from,
                to: along(dir, HOLD_LAST_LEN),
                tell: Some((t / HOLD_LAST_TELE).clamp(0.0, 1.0)),
                held: false,
                gripped: false,
            }),
            Last::Reach { reach, dir } => Some(LastView {
                from,
                to: along(dir, reach),
                tell: None,
                held: false,
                gripped: false,
            }),
            Last::Held { grip, .. } => Some(LastView {
                from,
                to: self.player.prev.lerp(self.player.pos, alpha),
                tell: None,
                held: true,
                gripped: grip.is_some(),
            }),
        }
    }

    /// 마지막 가닥이 걸렸나(넷이 다 펴졌고 실이 아직 놓이지 않았다) — 그때부터 공격 버튼은 타를 내지 않는다.
    pub fn hold_last(&self) -> bool {
        self.holdfast.last != Last::No
    }

    /// 실이 방랑자를 쥐고 있나(마지막 가닥이 닿았다 — 걷기 · 다른 동작이 멎는다).
    #[cfg(test)]
    pub fn hold_held(&self) -> bool {
        matches!(self.holdfast.last, Last::Held { .. })
    }

    /// 지금 띄울 마지막 입력의 안내: 쥐인 뒤 `HOLD_LAST_PROMPT`초부터 "쥔다", 쥐고 있는 동안은 "뗀다".
    pub fn hold_prompt(&self) -> Option<HoldPrompt> {
        match self.holdfast.last {
            Last::Held { grip: Some(_), .. } => Some(HoldPrompt::Open),
            Last::Held { t, grip: None, .. } if t >= HOLD_LAST_PROMPT => Some(HoldPrompt::Grip),
            _ => None,
        }
    }

    /// 이 틱의 입력에서 놓지 못한 실이 걷어 내는 것(0392 12절 3): 넷째 마디가 펴진 때부터 공격 버튼은 타를 내지 않고, 쥐인
    /// 동안은 아무 동작도 나가지 않는다(쥐기 · 떼기는 `attack_down`으로 따로 읽는다). 걷어 낼 것이 없으면 없음.
    pub(super) fn hold_mask(&self, a: &Actions) -> Option<Actions> {
        match self.holdfast.last {
            Last::No => None,
            Last::Held { .. } => Some(Actions::default()),
            Last::Wait { .. } | Last::Tell { .. } | Last::Reach { .. } => Some(Actions {
                attack: false,
                attack_held: false,
                ..*a
            }),
        }
    }

    /// 방랑자의 손의 타가 팽팽한 가닥에 닿나(0392 5절 — 당기는 뿌리의 마디 `strike_knots`와 같은 꼴: 칼끝의 거리 · 부채꼴 · 길).
    /// 닿으면 그 마디가 한 칸 풀리고 가닥이 걷힌다.
    pub(super) fn strike_strand(
        &mut self,
        range: f32,
        arc: f32,
        circle: bool,
        lane: Option<f32>,
        ev: &mut Vec<Event>,
    ) {
        let Some((i, a, b)) = self.taut_strand() else {
            return;
        };
        let p = self.player.pos;
        let body = p.y + self.player.air;
        if (a.y - body).abs() > HIT_DY {
            return;
        }
        let f = self.player.facing_dir();
        let half = (arc * 0.5).to_radians().cos_d();
        let n = ((b - a).length() / STRAND_STEP).ceil().max(1.0) as usize;
        // 닿은 토막 가운데 방랑자에게 가장 가까운 것 — 거기서 불똥이 튄다.
        let hit = (0..=n).map(|s| a.lerp(b, s as f32 / n as f32)).filter(|c| {
            let d = vec3(c.x - p.x, 0.0, c.z - p.z);
            match lane {
                Some(w) => {
                    let along = d.dot(f);
                    let off = (d - f * along).length();
                    along + HOLD_STRAND_R >= 0.0
                        && along - HOLD_STRAND_R <= range
                        && off <= w + HOLD_STRAND_R
                }
                None => {
                    let dir = if d.length() > 1e-4 { d.normalize() } else { f };
                    d.length() - HOLD_STRAND_R <= range && (circle || dir.dot(f) >= half)
                }
            }
        });
        let near = hit.min_by(|x, y| x.distance(p).total_cmp(&y.distance(p)));
        if let Some(c) = near {
            self.strand_struck(i, c, ev);
        }
    }

    /// 팽팽한 가닥이 `at`에서 맞았다: 값을 아직 치르지 않은 가닥이면 맞은 자리에 타격의 사건(소리 · 불똥은 평타의 것을 빌린다 —
    /// 마디가 화면 밖이어도 손끝에서 읽힌다)을 내고 한 칸 풀린다. 가닥은 걷힌다.
    fn strand_struck(&mut self, i: usize, at: Vec3, ev: &mut Vec<Event>) {
        if !self.holdfast.spent {
            ev.push(Event::Hit {
                at: vec3(at.x, at.y + STRAND_HIT_Y, at.z),
            });
        }
        self.hold_loosen(i, ev);
        self.enemies[i].slacken();
    }

    /// 날아가는 탄의 이번 걸음(`from`에서 `dir`로 `len` m)이 팽팽한 가닥에 닿나 — 닿으면 한 칸 풀린다. 탄은 그대로 간다.
    pub(super) fn bolt_strand(&mut self, from: Vec3, dir: Vec3, len: f32, ev: &mut Vec<Event>) {
        let Some((i, a, b)) = self.taut_strand() else {
            return;
        };
        if (from.y - a.y) < -HIT_DY || (from.y - a.y) > HIT_DY + BOLT_HEIGHT {
            return;
        }
        let n = ((b - a).length() / STRAND_STEP).ceil().max(1.0) as usize;
        let hit = (0..=n).map(|s| a.lerp(b, s as f32 / n as f32)).find(|c| {
            let c = vec3(c.x, from.y, c.z);
            let along = (c - from).dot(dir).clamp(0.0, len);
            (from + dir * along).distance(c) <= HOLD_STRAND_R + BOLT_RADIUS
        });
        if let Some(c) = hit {
            self.strand_struck(i, c, ev);
        }
    }

    /// 받아친 적이 놓지 못한 실의 마디면 한 칸 풀린다(`parries_land`가 부른다 — 휘청은 거기서 건다).
    pub(super) fn hold_parried(&mut self, i: usize, ev: &mut Vec<Event>) {
        if self.enemies[i].grip_knot() {
            self.hold_loosen(i, ev);
        }
    }

    /// 가닥이 방랑자를 붙잡았다(받아내지도 막지도 못했다): 뿌리 쪽으로 끌린다. 그 가닥은 팽팽히 남지 않는다. 칸은 그대로다.
    pub(super) fn hold_caught(&mut self) {
        self.holdfast.drag = HOLD_DRAG;
        self.holdfast.spent = true;
    }

    /// 마디 `i`가 한 칸 풀린다 — 이번 가닥이 아직 값을 치르지 않았을 때만(가닥 하나에 한 칸). 다 풀렸으면 펴지고, 펴진 수에 따라
    /// 2단계 · 놓임.
    fn hold_loosen(&mut self, i: usize, ev: &mut Vec<Event>) {
        if self.holdfast.spent || !self.enemies[i].grip_knot() || !self.enemies[i].alive() {
            return;
        }
        self.holdfast.spent = true;
        let at = self.enemies[i].pos;
        let left = self.enemies[i].loosen();
        ev.push(Event::HoldSlack { at });
        if left > 0 {
            return;
        }
        self.enemies[i].unfold();
        if let Some(k) = self.enemies[i].strand {
            self.holdfast.open[k as usize] = true;
            self.holdfast.open_t[k as usize] = 0.0;
        }
        if self.lock == Some(i) {
            self.lock = None;
        }
        ev.push(Event::HoldUnfold { at });
        let Some(r) = self.hold_root() else {
            return;
        };
        if self.holdfast.opened() >= HOLD_KNOTS {
            self.last_begin(r);
        } else if self.holdfast.opened() >= HOLD_ROUSE_OPEN {
            self.enemies[r].tighten();
        }
    }

    /// 시험 · 개발 창의 지름길: 마디 `k`를 가닥 없이 다 푼다(풀림 · 펴짐 · 2단계 · 놓임의 규칙은 `hold_loosen` 그대로) — 그동안의 사건.
    #[cfg(any(test, feature = "dev"))]
    pub fn hold_unfold(&mut self, k: u8) -> Vec<Event> {
        let mut ev = Vec::new();
        while let Some(i) = self.hold_knot(k).filter(|i| self.enemies[*i].alive()) {
            self.holdfast.spent = false;
            self.hold_loosen(i, &mut ev);
        }
        ev
    }

    /// 넷째 마디가 펴졌다: 마지막 가닥의 숨을 건다(0392 5절). 뿌리가 하던 수는 접고, 모으던 강타는 나가지 않고 풀린다(12절 3 —
    /// 마지막에 쥐는 손이 강타의 쥐기와 같다: 앞에서부터 쥐고 있던 손이 끝을 건드리지 않게).
    fn last_begin(&mut self, r: usize) {
        let b = &mut self.enemies[r];
        if b.alive() && !matches!(b.state, EState::Dormant | EState::Rise { .. }) {
            b.state = EState::Chase;
        }
        if self.lock.is_some_and(|l| self.enemies[l].holdfast()) {
            self.lock = None;
        }
        self.holdfast.step = Step::Rest;
        self.holdfast.drag = 0.0;
        self.holdfast.last = Last::Wait { t: 0.0 };
        if matches!(self.player.state, PState::Charging { .. }) {
            self.player.state = PState::Idle;
        }
    }

    /// 마지막 가닥의 한 틱(0392 3절 · 5절): 숨 → 예고 → 뻗음 → (비켰으면 다시) → 쥠 → 쥐었다 떼면 놓인다.
    fn tick_last(&mut self, r: usize, t: &Tuning, dt: f32, ev: &mut Vec<Event>) {
        let root = self.enemies[r].pos;
        let pl = self.player.pos;
        let to = vec3(pl.x - root.x, 0.0, pl.z - root.z);
        let aim = if to.length() > 1e-3 {
            to.x.atan2_d(to.z)
        } else {
            self.enemies[r].facing
        };
        match self.holdfast.last {
            Last::No => self.last_begin(r),
            Last::Wait { t: at } => {
                let at = at + dt;
                self.holdfast.last = if at >= HOLD_LAST_WAIT {
                    ev.push(Event::RootTell { at: root });
                    Last::Tell { t: 0.0, dir: aim }
                } else {
                    Last::Wait { t: at }
                };
            }
            Last::Tell { t: at, dir } => {
                let at = at + dt;
                // 끝 `HOLD_LAST_AIM`초 전까지 방랑자를 따라 돈다 — 그 뒤로는 굳는다(구르면 비켜진다).
                let dir = if at < HOLD_LAST_TELE - HOLD_LAST_AIM {
                    aim
                } else {
                    dir
                };
                self.enemies[r].facing = dir;
                self.holdfast.last = if at >= HOLD_LAST_TELE {
                    Last::Reach {
                        reach: self.enemies[r].radius,
                        dir,
                    }
                } else {
                    Last::Tell { t: at, dir }
                };
            }
            Last::Reach { reach, dir } => {
                let reach = reach + HOLD_LAST_SPEED * dt;
                let (sn, cs) = dir.sin_cos_d();
                let f = vec3(sn, 0.0, cs);
                let along = to.dot(f);
                let off = (to - f * along).length();
                let p = &self.player;
                // 구르는 중 · 뛰어오른 동안은 닿지 않는다(비킨 것) — 걷혔다 다시 온다.
                let away = p.air > t[P::JumpClear]
                    || matches!(p.state, PState::Dodge { .. } | PState::Jump { .. });
                let touch = along >= 0.0
                    && reach + PLAYER_RADIUS >= along
                    && off <= HOLD_LAST_R + PLAYER_RADIUS;
                self.holdfast.last = if touch && !away {
                    self.last_hold(r, ev);
                    Last::Held {
                        t: 0.0,
                        armed: false,
                        grip: None,
                    }
                } else if reach >= HOLD_LAST_LEN {
                    Last::Wait {
                        t: HOLD_LAST_WAIT - HOLD_LAST_AGAIN,
                    }
                } else {
                    Last::Reach { reach, dir }
                };
            }
            Last::Held { t: at, armed, grip } => {
                let at = at + dt;
                let down = self.attack_down;
                // 방랑자는 선 자리에 그대로(끌려가지 않는다 · 밀리지 않는다).
                self.player.vel = Vec3::ZERO;
                let (armed, grip) = match (armed, grip) {
                    // 안내가 뜬 뒤에 손이 떼어져 있는 것을 본 다음부터 누름을 센다.
                    (false, _) => (at >= HOLD_LAST_PROMPT && !down, None),
                    (true, None) => (true, down.then_some(0.0)),
                    (true, Some(g)) if down => (true, Some(g + dt)),
                    (true, Some(g)) => {
                        if g >= HOLD_GRIP_MIN {
                            self.release(r, ev);
                            return;
                        }
                        (true, None)
                    }
                };
                self.holdfast.last = Last::Held { t: at, armed, grip };
            }
        }
    }

    /// 마지막 가닥이 닿았다: 실이 방랑자를 쥔다 — 하던 동작을 접고 뿌리를 보고 선다. 피해는 없다.
    fn last_hold(&mut self, r: usize, ev: &mut Vec<Event>) {
        let root = self.enemies[r].pos;
        let pl = &mut self.player;
        let to = vec3(root.x - pl.pos.x, 0.0, root.z - pl.pos.z);
        if to.length() > 1e-3 {
            pl.facing = to.x.atan2_d(to.z);
        }
        pl.vel = Vec3::ZERO;
        pl.state = PState::Idle;
        pl.pending = None;
        self.lock = None;
        ev.push(Event::HoldGrip { at: pl.pos });
    }

    /// 실이 놓인다(0392 3절 — 쥐고 있던 손을 뗐다): 쓰러짐(`EnemyDown`)이 아니라 놓임이라 쓰러짐의 목소리 · 잔불은 없다
    /// (쓰러뜨린 수는 다른 문지기처럼 하나).
    fn release(&mut self, r: usize, ev: &mut Vec<Event>) {
        let b = &mut self.enemies[r];
        b.let_go();
        // 문지기의 몫(잔불)은 없다 — 거둘 것이 아니라 풀어 줄 것이 손에 있다(0392 5절).
        b.dropped = true;
        let at = b.pos;
        self.kills += 1;
        if self.lock.is_some_and(|l| self.enemies[l].holdfast()) {
            self.lock = None;
        }
        self.holdfast.step = Step::Rest;
        self.holdfast.last = Last::No;
        ev.push(Event::HoldRelease { at });
    }

    /// 싸움 밖(잠든 뿌리 · 돌아가는 뿌리 · 새로 세운 뿌리): 마디를 판의 기억대로 다시 세운다 — 펴진 마디는 펴진 채, 쥔 마디는 칸이
    /// 가득 찬 채 잠들어. 뿌리의 띠는 남은 칸의 합, 둘이 펴져 있으면 2단계 그대로(전환의 숨은 다시 쉬지 않는다).
    fn hold_reset(&mut self, r: usize) {
        // 오던 마지막 가닥은 걷힌다(다시 깨면 숨부터 다시).
        self.holdfast.last = Last::No;
        let root = self.enemies[r].pos;
        let waking = self.enemies[r].waking;
        for k in 0..HOLD_KNOTS as u8 {
            let open = self.holdfast.open[k as usize];
            let Some(i) = self.hold_knot(k) else {
                continue;
            };
            let e = &self.enemies[i];
            // 처음의 칸: 기억을 이긴 마디는 한 칸 풀린 채(0392 9절 8).
            let full = e.max_hp - i32::from(self.holdfast.loose[k as usize]);
            let fresh = if open {
                !e.alive()
            } else {
                e.state == EState::Dormant && e.hp == full
            };
            if !fresh {
                if self.lock == Some(i) {
                    self.lock = None;
                }
                self.enemies[i] = Enemy::grip_knot_of(k, root, open, true);
                if self.holdfast.loose[k as usize] {
                    self.enemies[i].start_loose();
                }
            }
            self.enemies[i].waking = waking && !open;
        }
        let cells: i32 = self.hold_cells().iter().sum();
        let roused = self.holdfast.opened() >= HOLD_ROUSE_OPEN;
        let b = &mut self.enemies[r];
        b.hp = cells.max(1);
        b.roused = roused;
        self.holdfast.rest();
    }

    /// 놓지 못한 실의 한 틱(0392 5절 — 적이 움직인 뒤 · 부딪힘 앞): 마디를 깨우고, 띠를 맞추고, 붙잡힌 방랑자를 끌고, 걸음을 넘긴다.
    pub(super) fn tick_hold(&mut self, t: &Tuning, dt: f32, ev: &mut Vec<Event>) {
        let Some(r) = self.hold_root() else {
            if self.holdfast.live || self.holdfast.opened() > 0 {
                self.holdfast = Hold {
                    loose: self.holdfast.loose,
                    ..Hold::default()
                };
            }
            return;
        };
        for (k, o) in self.holdfast.open.iter().enumerate() {
            if *o {
                self.holdfast.open_t[k] += dt;
            }
        }
        if !self.enemies[r].alive() {
            self.holdfast.drag = 0.0;
            return;
        }
        if !self.enemies[r].active() {
            self.hold_reset(r);
            return;
        }
        if !self.holdfast.live {
            self.holdfast.live = true;
            self.holdfast.clock = HOLD_FIRST_PULL;
            self.holdfast.step = Step::Rest;
            // 둘이 펴진 채 깨어난 싸움은 2단계 그대로다(전환의 숨은 다시 쉬지 않는다).
            if self.holdfast.opened() >= HOLD_ROUSE_OPEN {
                self.enemies[r].roused = true;
            }
        }
        // 뿌리가 깨면 쥔 마디도 깬다.
        for k in 0..HOLD_KNOTS as u8 {
            if let Some(i) = self.hold_knot(k) {
                let e = &mut self.enemies[i];
                if matches!(e.state, EState::Dormant | EState::Idle) {
                    e.state = EState::Chase;
                }
                e.waking = false;
            }
        }
        // 넷이 다 펴졌다: 마지막 가닥. 띠는 비었지만 뿌리는 아직 놓이지 않았다(놓임은 손을 뗄 때 — `release`).
        if self.holdfast.opened() >= HOLD_KNOTS {
            self.enemies[r].hp = 1;
            if !self.enemies[r].rising() {
                self.tick_last(r, t, dt, ev);
            }
            return;
        }
        // 띠 = 남은 칸의 합.
        self.enemies[r].hp = self.hold_cells().iter().sum();
        self.hold_drag(r, t, dt);
        self.hold_step(r, dt, ev);
    }

    /// 붙잡힌 방랑자를 뿌리 쪽으로 끈다(Stage 6의 끌림 — 땅에 서 있을 때만, 걷는 것에 더해진다). 뿌리 곁에서 멈춘다.
    fn hold_drag(&mut self, r: usize, t: &Tuning, dt: f32) {
        if self.holdfast.drag <= 0.0 {
            return;
        }
        self.holdfast.drag = (self.holdfast.drag - dt).max(0.0);
        let root = self.enemies[r].pos;
        let pl = &self.player;
        let grounded = pl.air <= t[P::JumpClear]
            && !matches!(pl.state, PState::Dodge { .. } | PState::Jump { .. });
        let to = vec3(root.x - pl.pos.x, 0.0, root.z - pl.pos.z);
        let d = to.length();
        if grounded && d > HOLD_DRAG_STOP {
            let step = (ROOT_PULL * dt).min(d - HOLD_DRAG_STOP);
            self.player.pos += to / d * step;
        }
    }

    /// 다음에 당길 마디: 1단계는 쥐고 있는 첫 마디(차례로 푼다), 2단계는 남은 마디가 번갈아.
    fn hold_next(&mut self, roused: bool) -> Option<u8> {
        let left: Vec<u8> = (0..HOLD_KNOTS as u8)
            .filter(|k| !self.holdfast.open[*k as usize])
            .collect();
        if left.is_empty() {
            return None;
        }
        if !roused {
            return left.first().copied();
        }
        let k = left[self.holdfast.turn as usize % left.len()];
        self.holdfast.turn = self.holdfast.turn.wrapping_add(1);
        Some(k)
    }

    /// 걸음을 넘긴다: 쉼 → 당김 → (넷째 마디는 가닥 하나 더) → 지나온 수 → 쉼.
    fn hold_step(&mut self, r: usize, dt: f32, ev: &mut Vec<Event>) {
        // 전환의 숨 동안은 서 있다(하던 걸음은 접는다 — 숨이 끝나면 쉼부터).
        if self.enemies[r].rising() {
            if self.holdfast.step != Step::Rest {
                self.holdfast.step = Step::Rest;
            }
            self.holdfast.clock = HOLD_REST_ROUSED;
            return;
        }
        let roused = self.enemies[r].roused;
        let aim = self.player.pos;
        match self.holdfast.step {
            Step::Rest => {
                self.holdfast.clock -= dt;
                if self.holdfast.clock > 0.0 {
                    return;
                }
                let Some(k) = self.hold_next(roused) else {
                    return;
                };
                // 넷째 마디는 가닥 둘을 차례로(0392 5절).
                let more = u8::from(k as usize == HOLD_KNOTS - 1);
                self.hold_pull(k, more, aim, ev);
            }
            Step::Pull { k, more } => {
                let done = self.hold_knot(k).is_none_or(|i| {
                    !self.enemies[i].alive() || self.enemies[i].state == EState::Chase
                });
                if !done {
                    return;
                }
                let gripping = !self.holdfast.open[k as usize];
                if more > 0 && gripping {
                    self.holdfast.step = Step::Twin { k, more };
                    self.holdfast.clock = HOLD_TWIN_GAP;
                } else {
                    self.holdfast.step = Step::Wait { k };
                    self.holdfast.clock = HOLD_ACT_WAIT;
                }
            }
            Step::Twin { k, more } => {
                self.holdfast.clock -= dt;
                if self.holdfast.clock <= 0.0 {
                    self.hold_pull(k, more - 1, aim, ev);
                }
            }
            Step::Wait { k } => {
                self.holdfast.clock -= dt;
                if self.holdfast.clock > 0.0 {
                    return;
                }
                // 지나온 수(있는 수를 빌린다): 첫째 고리 · 둘째 고리 둘 · 셋째 솟는 줄 · 넷째는 가닥 둘이 그 수였다.
                let atk = match k {
                    0 => Some(Atk::Wave),
                    1 => Some(Atk::Toll),
                    2 => Some(Atk::Roots),
                    _ => None,
                };
                match atk {
                    Some(atk) => {
                        if self.enemies[r].act(atk, aim) {
                            self.holdfast.step = Step::Act;
                            ev.push(Event::RootTell {
                                at: self.enemies[r].pos,
                            });
                        }
                    }
                    None => self.hold_rest(roused),
                }
            }
            Step::Act => {
                if matches!(
                    self.enemies[r].state,
                    EState::Chase | EState::Recover { .. }
                ) {
                    self.hold_rest(roused);
                }
            }
        }
    }

    /// 쉼으로(2단계는 쉼이 하나 준다).
    fn hold_rest(&mut self, roused: bool) {
        self.holdfast.step = Step::Rest;
        self.holdfast.clock = if roused { HOLD_REST_ROUSED } else { HOLD_REST };
    }

    /// 마디 `k`가 가닥을 뻗기 시작한다(못 뻗는 때면 다음 틱에 다시 — 걸음은 그대로).
    fn hold_pull(&mut self, k: u8, more: u8, aim: Vec3, ev: &mut Vec<Event>) {
        let Some(i) = self.hold_knot(k) else {
            self.holdfast.step = Step::Rest;
            return;
        };
        if self.enemies[i].pull(aim) {
            self.holdfast.step = Step::Pull { k, more };
            self.holdfast.spent = false;
            ev.push(Event::RootTell {
                at: self.enemies[i].pos,
            });
        }
    }
}
