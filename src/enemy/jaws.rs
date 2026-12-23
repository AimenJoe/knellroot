//! 수액 찾는 사슴벌레(0390 7절 — 목마른 뿌리의 필드 보스)의 큰턱: 무엇에 박혔고 무엇을 물었나, 그리고 수 고르기. 기둥과 토막은 월드의
//! 것이다(`world/sap.rs`).
use super::*;
use crate::tuning::{BEETLE_CHARGE_MIN, BEETLE_FLIP, BEETLE_STUCK, BEETLE_WINDED};

/// 큰턱의 상태.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Jaws {
    /// 지금 겨누는 돌진의 길이 끝나는 기둥(월드가 예고 동안 잰다).
    pub ahead: Option<usize>,
    /// 턱이 박힌 기둥(뽑을 때까지).
    pub stuck: Option<usize>,
    /// 박히는 소리를 냈나.
    pub heard: bool,
    /// 토막을 물고 있다(다음 수에 던진다).
    pub chunk: bool,
    /// 마지막으로 던진 때의 공격 번호.
    pub threw: u32,
    /// 다시 멀리서 들이받기까지 남은 초 — 그동안은 걸어와 붙는다.
    pub winded: f32,
}

impl Enemy {
    /// 머리를 숙이고 들이받는 중인가 — 이 돌진은 받지 못한다(비킨다, 기둥 앞에서 비키면 박힌다).
    pub fn rams(&self) -> bool {
        self.jaws.is_some() && self.atk == Atk::Charge
    }

    /// 턱이 기둥에 박혀 있나(그림이 읽는다).
    pub fn jammed(&self) -> bool {
        self.jaws.is_some_and(|j| j.stuck.is_some())
    }

    /// 받아쳐 뒤집힌 휘청인가(그림이 읽는다 — 길이가 `BEETLE_FLIP`인 휘청).
    pub fn flipped(&self) -> bool {
        self.jaws.is_some()
            && !self.jammed()
            && matches!(self.state, EState::Stagger { dur, .. } if (dur - BEETLE_FLIP).abs() < 1e-3)
    }

    /// 돌진이 끝난 틱: 길 끝이 기둥이었으면 턱이 박힌다 — 그동안은 받아친 뒤처럼 드러난다.
    pub(super) fn jam(&mut self) -> Option<EState> {
        let j = self.jaws.as_mut()?;
        j.winded = BEETLE_WINDED;
        j.stuck = Some(j.ahead.take()?);
        self.exposed = BEETLE_STUCK;
        self.rhythm.chain_on = false;
        Some(EState::Stagger {
            t: 0.0,
            dur: BEETLE_STUCK,
        })
    }

    /// 수 고르기: 토막을 물었으면 던진다(원판 — 닿을 거리까지 다가가서), 붙으면 집기(좁은 부채꼴 — 받아친다) 둘에 돌진 하나,
    /// 떨어지면 돌진. 그 사이의 어중간한 거리는 걸어 붙는다. 멀리서 들이받은 뒤 `BEETLE_WINDED`초는 다시 들이받지 않는다 — 돌진은 늘
    /// 멀리 지나가 서므로, 이것이 없으면 기둥이 다 부서진 뒤 돌진만 끝없이 되풀이한다.
    pub(super) fn choose_beetle(&self, dist: f32) -> Option<Atk> {
        let d = self.def();
        if self.jaws.is_some_and(|j| j.chunk) {
            return (dist <= d.plant_range).then_some(Atk::Plant);
        }
        let close = dist <= d.reach - 0.5;
        if close && self.atk_count % 3 != 2 {
            Some(Atk::Slam)
        } else if dist <= d.charge_range
            && (close || (dist > BEETLE_CHARGE_MIN && self.jaws.is_some_and(|j| j.winded <= 0.0)))
        {
            Some(Atk::Charge)
        } else {
            None
        }
    }
}
