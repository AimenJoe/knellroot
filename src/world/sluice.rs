//! 물길(0390 4절 — 목마른 뿌리의 기믹): **수문**의 손잡이를 당기면 그 **물길**(바닥의 마른 홈)에 물이 흐르고, 물길이 지나는 틈을
//! 막은 **가시**(마른 뿌리)가 물러난다. 열린 수문은 하나뿐 — 다른 것을 열면 앞 물길이 마르고 그 틈에 가시가 돌아온다. 타이머는
//! 없다: 연 물길은 다른 수문을 열 때까지 흐른다(0316).
//!
//! 물은 땅의 물 칸(`Ground::wet` — 고인 물과 같은 칸)이고, 가시는 월드의 상자(`World::obstacles`)다 — 걸음 · 탄 · 길찾기가 저마다
//! 이미 읽는 것만 바꾼다. 스테이지가 지도의 글자에서 세우고 손잡이도 스테이지가 본다(`alone`이 아니면).
use super::*;
use crate::tuning::SLUICE_REACH;

/// 수문 하나: 손잡이들 · 물길의 칸(`Ground::wet`의 번호) · 가시가 막는 틈.
#[derive(Clone, Debug, PartialEq)]
pub struct Sluice {
    pub posts: Vec<Vec3>,
    pub channel: Vec<usize>,
    pub gap: Aabb,
}

/// 한 지역의 수문들. 비어 있으면 아무 일도 하지 않는다.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sluices {
    pub list: Vec<Sluice>,
    /// 열린 수문 — 많아야 하나.
    pub open: Option<usize>,
    /// 스테이지가 없는 마당(개발 시험장): 월드가 손잡이를 스스로 본다(`World::step`).
    pub alone: bool,
    /// 지금 월드의 상자에 넣어 둔 가시 — 바뀌면 빼고 새로 넣는다.
    boxes: Vec<Aabb>,
}

impl Sluices {
    pub fn new(list: Vec<Sluice>) -> Self {
        Sluices {
            list,
            ..Sluices::default()
        }
    }

    /// 자리 `p` 곁(`SLUICE_REACH`)에 손잡이가 있는 수문.
    pub fn near(&self, p: Vec3) -> Option<usize> {
        self.list
            .iter()
            .position(|s| s.posts.iter().any(|q| p.distance(*q) < SLUICE_REACH))
    }
}

impl World {
    /// 수문 `i`를 연다: 앞서 열린 것은 마르고 그 틈에 가시가 돌아온다. 이미 열려 있으면 그대로.
    pub fn pull_sluice(&mut self, i: usize) {
        if self.sluices.open != Some(i) {
            self.sluices.open = Some(i);
            self.sync_sluices();
        }
    }

    /// 땅의 물 칸과 월드의 상자를 수문의 상태에 맞춘다(세운 뒤 · 열 때).
    pub fn sync_sluices(&mut self) {
        let old = std::mem::take(&mut self.sluices.boxes);
        self.obstacles.retain(|o| !old.contains(o));
        let s = &mut self.sluices;
        for (i, one) in s.list.iter().enumerate() {
            let wet = s.open == Some(i);
            if let Some(g) = &mut self.ground {
                for &c in &one.channel {
                    g.wet[c] = wet;
                }
            }
            if !wet {
                s.boxes.push(one.gap);
            }
        }
        self.obstacles.extend(s.boxes.iter().copied());
    }
}
