//! 마른 우물지기(0390 7절 — 목마른 뿌리의 문지기)의 양동이와 일: 무엇이 들었나 · 지금 무엇을 하러 가나 · 2단계의 뿌리줄.
//! 어디로 걷는지 · 언제 푸고 끌려가는지는 월드가 안다(`world/well.rs` — 물길을 보는 쪽). 여기는 몸이 읽는 상태와 수 고르기.
use super::*;
use crate::tuning::{WELL_LADEN_BLOWS, WELL_LADEN_REACH};

/// 양동이에 든 것.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Pail {
    #[default]
    Empty,
    /// 우물 바닥을 긁은 마른 흙 — 다음 수에 붓는다.
    Earth,
    /// 물 — 무겁다: 휘두름이 느리고 멀다. `WELL_LADEN_BLOWS`번 치고 붓는다.
    Water,
}

/// 싸움 사이의 일(쫓는 상태 안에서 — 그동안은 공격을 고르지 않는다).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Chore {
    #[default]
    None,
    /// 채우러 걸어간다(물이 흐르면 물가로, 아니면 우물로).
    Go,
    /// 허리를 숙여 푼다 — 지난 초, 어느 수문의 물인가(`None` = 우물의 마른 흙).
    Bend { t: f32, from: Option<usize> },
    /// 2단계: 우물의 뿌리에 끌려간다.
    Pulled,
    /// 2단계: 우물가에서 버틴다 — 지난 초. 다 버티면 내려찍고 뿌리줄이 뻗는다.
    Brace(f32),
}

/// 우물지기의 일(다른 종은 없음 — `Enemy::bucket`).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Bucket {
    pub pail: Pail,
    pub chore: Chore,
    /// 마지막으로 물을 길은 수문 — 새로 열린 다른 물에만 하던 일을 두고 간다.
    pub drew: Option<usize>,
    /// 지난 일을 마친 때의 공격 번호와 그 뒤 지난 초(다음 일의 시계).
    pub since: u32,
    pub idle: f32,
    /// 우물에서 본 물 쪽(열린 물길이 싸움터에 흐르는 동안) — 2단계의 뿌리줄이 뻗지 않는 쪽.
    pub wet: Option<Vec3>,
    /// 이번 뿌리줄들: (바라보는 쪽에서 비낀 각 rad, 길이 m) — 월드가 잰다.
    pub rays: Vec<(f32, f32)>,
}

impl Enemy {
    /// 물을 길어 무거운가(휘두름이 느리고 멀다).
    pub fn laden(&self) -> bool {
        self.bucket.as_ref().is_some_and(|b| b.pail == Pail::Water)
    }

    /// 양동이를 드는 몸인가(붓는 원판 · 우물 둘레의 뿌리줄).
    pub fn draws_water(&self) -> bool {
        self.bucket.is_some()
    }

    /// 지금 하는 일(우물지기가 아니면 `None`).
    pub fn chore(&self) -> Chore {
        self.bucket.as_ref().map_or(Chore::None, |b| b.chore)
    }

    /// 물을 긷느라 숙였나(우물의 마른 흙이 아니라) — 받는 피해가 크다(`WELL_STOOP_TAKE` — `world::hurt_by`).
    pub fn stoops(&self) -> bool {
        matches!(self.chore(), Chore::Bend { from: Some(_), .. })
    }

    /// 앞 부채꼴(`Atk::Slam`)이 닿는 거리: 종의 것 — 물을 든 우물지기는 멀다.
    pub fn slam_reach(&self) -> f32 {
        self.def().reach * if self.laden() { WELL_LADEN_REACH } else { 1.0 }
    }

    /// 지난 일 뒤로 몇 번 쳤나.
    pub fn blows_since(&self) -> u32 {
        self.bucket
            .as_ref()
            .map_or(0, |b| self.atk_count.wrapping_sub(b.since))
    }

    /// 우물지기의 수(0390 7절): 흙이 들었으면 붓고, 물이 들었으면 멀리 휘두르다 붓고, 비었으면 휘두르기와 내려찍기를 번갈아.
    /// 2단계에는 우물에 붙잡혀 멀리 못 가므로, 닿지 않는 방랑자에게는 바닥의 흙을 퍼 붓는다.
    pub(super) fn choose_wellkeeper(&self, dist: f32) -> Option<Atk> {
        let d = self.def();
        let b = self.bucket.as_ref()?;
        let near = dist <= self.slam_reach() - 0.5;
        let pour = (dist <= d.plant_range).then_some(Atk::Plant);
        match b.pail {
            Pail::Earth => pour,
            Pail::Water if self.blows_since() >= WELL_LADEN_BLOWS => pour,
            Pail::Water => near.then_some(Atk::Slam),
            Pail::Empty if self.roused && !near && self.at_tether_end() => pour,
            Pail::Empty if self.blows_since() % 2 == 1 && dist <= d.wave_radius - 1.0 => {
                Some(Atk::Wave)
            }
            Pail::Empty => near.then_some(Atk::Slam),
        }
    }

    /// 2단계의 우물지기가 갈 수 있는 끝(`WELL_TETHER`)에 섰나.
    fn at_tether_end(&self) -> bool {
        let off = vec3(self.pos.x - self.anchor.x, 0.0, self.pos.z - self.anchor.z);
        off.length() >= crate::tuning::WELL_TETHER - 0.3
    }

    /// 다 부었다: 양동이가 빈다. 다음 일의 시계는 여기부터.
    pub(super) fn poured(&mut self) {
        let n = self.atk_count;
        if let Some(b) = self.bucket.as_mut().filter(|b| b.pail != Pail::Empty) {
            b.pail = Pail::Empty;
            b.since = n;
            b.idle = 0.0;
        }
    }

    /// 뿌리에 끌려가 버티던 몸이 우물가를 내려찍는다(월드가 부른다 — 제 박자로).
    pub fn heave(&mut self) {
        self.begin(Atk::Stomp);
    }

    /// 다음 뿌리줄이 뻗을 쪽들(바라보는 쪽에서 비낀 각 rad): 우물 둘레로 `WELL_RAYS`줄 — 물이 흐르는 쪽은 뺀다.
    pub fn ray_yaws(&self) -> Vec<f32> {
        use crate::tuning::{WELL_RAYS, WELL_WET_DEG};
        let Some(b) = &self.bucket else {
            return Vec::new();
        };
        let cos = WELL_WET_DEG.to_radians().cos_d();
        (0..WELL_RAYS)
            .map(|k| k as f32 * std::f32::consts::TAU / WELL_RAYS as f32)
            .filter(|&yaw| b.wet.is_none_or(|w| self.dir_at(yaw).dot(w) < cos))
            .collect()
    }

    /// 월드가 잰 뿌리줄(벽 · 기둥 앞까지).
    pub fn set_rays(&mut self, rays: Vec<(f32, f32)>) {
        if let Some(b) = &mut self.bucket {
            b.rays = rays;
        }
    }
}
