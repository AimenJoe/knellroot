//! 모인 실(0388 4절 — 빈 자리의 기믹): 바닥을 끊는 **실 구덩이**와 그 가장자리 · 위의 두 가지 실, 그리고 실을 붙든 **매듭**.
//!
//! - 실 구덩이: 막힌 바닥 — 걸어 들어갈 수 없고(뛰어도) 적의 길찾기도 막힌다. 탄 · 시선 · 던진 것은 위로 넘는다. 땅 아래에만 있는
//!   상자(`SEAM_PIT_DEPTH`)를 월드의 상자(`World::obstacles`)에 넣어 막는다 — 몸 밀기(`Aabb::push_circle`)는 높이를 보지 않고, 탄 ·
//!   시선의 광선은 높이를 본다. 다리가 덮은 칸은 상자에서 빠진다(`World::sync_seam`).
//! - 실벽: 구덩이 가장자리에 선 실의 벽(걷기 · 탄을 막는다). 양끝 발치의 매듭 가운데 어느 하나가 끊기면 예고(`SEAM_FALL_TELE` — 쓰러질
//!   띠가 바닥에 차오른다) 뒤 구덩이 쪽으로 쓰러져 다리가 된다(그 띠 아래 구덩이 칸이 열린다). 쓰러지는 띠 안의 방랑자는 한 대
//!   (`SEAM_CRUSH_BLOW` — 맞음 한 자리 `wanderer_takes_hit`, 구르기의 무적은 통한다), 적은 큰 피해(`SEAM_CRUSH`) + 휘청
//!   (`SEAM_CRUSH_STAGGER`), 문지기 · 필드 보스는 피해만. 쓰러뜨리지는 않는다(체력 1은 남는다 — 0388 10.3). 쓰러진 벽은 다시 서지 않는다.
//! - 다리: 구덩이 위에 누운 실 — 자리 둘(처음 자리 · 짝 자리, 같은 틈을 잇는다) 가운데 하나에 눕는다. 누운 자리의 매듭이 끊기면
//!   흔들리다(`SEAM_SWAY`) 내려앉는다(그 칸은 다시 구덩이): 위의 방랑자는 가까운 끝으로 내려선다(다치지 않는다), 적은 끌려 내려가
//!   가까운 끝에서 큰 피해(`SEAM_DRAG`) + 휘청(`SEAM_DRAG_STAGGER`) — 엘리트 · 문지기 · 필드 보스는 피해 반(뒤의 둘은 휘청이지 않는다).
//!   풀린 실은 `SEAM_GATHER`초 뒤 다른 자리에 새 다리로 눕는다(그 자리의 매듭은 새것). 다시 끊으면 처음 자리로 — 실은 늘 어딘가에 모인다.
//! - 가는 다리(0388 9절 5 — 실 먹는 좀벌레가 지나간 다리, `Bridge::thin`): 매듭은 그대로인데 실이 갉혀 가늘다. 방랑자가 그 위에 서면
//!   흔들리기 시작해(`MOTH_THIN_SWAY`초 — 좀벌레가 깨어났으면 `MOTH_THIN_SWAY_ROUSED`) 매듭이 끊긴 다리와 같은 길로 내려앉는다(방랑자는
//!   가까운 끝으로 — 다치지 않는다). 다른 자리에 새로 누운 다리는 가늘지 않다. 가는 다리의 걷는 폭은 그림의 폭(`Spot::band`) —
//!   띠 밖(구덩이 위)에 선 방랑자는 가까운 끝으로 내려선다. 내려앉는 다리에 끌린 좀벌레는 최대 체력의 `MOTH_DROP_SHARE` + 휘청.
//! - 매듭: 적이 아니다(락온 · 조준에 잡히지 않는다). 방랑자의 손의 타(평타 · 강타 — `apply_strike`가 부른다)와 날아가는 탄
//!   (`fly_bolts`)이 닿으면 그 타의 피해만큼 닳고(`Hit`), 다 닳으면(`SEAM_KNOT_WEAR`) 끊긴다(`KnotCut`). 당기는 뿌리의 마디와 같은 길 —
//!   스킬 · 광역은 닳게 하지 않는다. 서 있는 벽의 매듭 둘 · 누운 다리의 매듭 하나만 맞는다.
//!
//! 월드의 단계 `tick_seam`(당기는 뿌리 뒤 · 부딪힘 앞 — 옮긴 자리는 `collide`가 상자 밖으로 민다). 스테이지가 지도의 글자
//! (`stage::PIT_GLYPH` …)에서 세운다.
use super::*;
use crate::tuning::{
    MOTH_DROP_SHARE, MOTH_DROP_STAGGER, MOTH_THIN_BAND, MOTH_THIN_SWAY, MOTH_THIN_SWAY_ROUSED,
    SEAM_CRUSH, SEAM_CRUSH_BLOW, SEAM_CRUSH_STAGGER, SEAM_DRAG, SEAM_DRAG_STAGGER, SEAM_FALL_TELE,
    SEAM_GATHER, SEAM_KNOT_R, SEAM_KNOT_WEAR, SEAM_PIT_DEPTH, SEAM_PIT_GAP, SEAM_SWAY, VENT_DY,
};

/// 매듭 하나(땅 위의 자리 · 닳음 · 이 매듭을 친 마지막 휘두르기).
#[derive(Clone, Debug, PartialEq)]
pub struct SeamKnot {
    pub at: Vec3,
    pub wear: i32,
    struck_by: u32,
}

impl SeamKnot {
    pub fn new(at: Vec3) -> Self {
        SeamKnot {
            at,
            wear: 0,
            struck_by: 0,
        }
    }

    /// 닳은 몫(0 → 1 — 그림이 읽는다).
    pub fn worn(&self) -> f32 {
        (self.wear as f32 / SEAM_KNOT_WEAR as f32).clamp(0.0, 1.0)
    }
}

/// 실벽의 때.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WallState {
    Standing,
    /// 매듭이 끊겨 쓰러지는 중(지난 초).
    Falling(f32),
    /// 쓰러져 다리가 되었다.
    Down,
}

/// 실벽 하나.
#[derive(Clone, Debug, PartialEq)]
pub struct ThreadWall {
    /// 서 있는 벽의 상자(땅에서 벽 높이 = 쓰러질 띠의 길이까지).
    pub body: Aabb,
    pub knots: Vec<SeamKnot>,
    /// 쓰러질 띠: 벽 발의 구덩이 쪽 가장자리 가운데(땅 위) · 쓰러지는 쪽(바닥의 단위 벡터) · 길이(m) · 반폭(m).
    pub from: Vec3,
    pub dir: Vec3,
    pub len: f32,
    pub half: f32,
    /// 쓰러지면 열리는 구덩이 칸(`Seam::pits`의 번호).
    cells: Vec<usize>,
    pub state: WallState,
}

impl ThreadWall {
    /// 쓰러질 띠 안(몸 가운데가 띠의 네모에서 `r` 안 · 같은 높이)인가.
    pub fn in_lane(&self, p: Vec3, r: f32) -> bool {
        let d = vec3(p.x - self.from.x, 0.0, p.z - self.from.z);
        let along = d.dot(self.dir);
        let off = (d - self.dir * along).length();
        (-r..=self.len + r).contains(&along)
            && off <= self.half + r
            && (p.y - self.from.y).abs() <= VENT_DY
    }

    /// 쓰러지는 예고의 채움(0 → 1) — 서 있거나 쓰러졌으면 없음.
    pub fn telling(&self) -> Option<f32> {
        match self.state {
            WallState::Falling(t) => Some((t / SEAM_FALL_TELE).clamp(0.0, 1.0)),
            WallState::Standing | WallState::Down => None,
        }
    }
}

/// 다리가 누울 자리 하나: 덮는 구덩이 칸 · 매듭 · 두 끝(자리의 긴 쪽 양끝 너머 바닥의 가운데).
#[derive(Clone, Debug, PartialEq)]
pub struct Spot {
    cells: Vec<usize>,
    pub knot: SeamKnot,
    pub ends: [Vec3; 2],
    /// 자리의 가운데(그림 · 사건의 자리)와 바닥의 반 크기(x, z).
    pub mid: Vec3,
    pub half: Vec2,
}

impl Spot {
    /// 몸 가운데가 자리의 네모 안(가장자리에서 `r`까지)인가.
    pub fn holds(&self, p: Vec3, r: f32) -> bool {
        (p.x - self.mid.x).abs() <= self.half.x + r
            && (p.z - self.mid.z).abs() <= self.half.y + r
            && (p.y - self.mid.y).abs() <= VENT_DY
    }

    /// 걷는 띠의 반 크기(x, z): 가는 다리면 짧은 쪽이 `MOTH_THIN_BAND`배(Stage 7 QA 5단계 ② — 그림이 같은 폭을 읽는다).
    pub fn band(&self, thin: bool) -> Vec2 {
        match (thin, self.half.y >= self.half.x) {
            (false, _) => self.half,
            (true, true) => vec2(self.half.x * MOTH_THIN_BAND, self.half.y),
            (true, false) => vec2(self.half.x, self.half.y * MOTH_THIN_BAND),
        }
    }

    /// 몸 가운데가 걷는 띠 안인가(가는 다리면 좁은 띠 — 띠 밖의 자리는 구덩이 위다).
    pub fn on_band(&self, p: Vec3, thin: bool) -> bool {
        let b = self.band(thin);
        (p.x - self.mid.x).abs() <= b.x
            && (p.z - self.mid.z).abs() <= b.y
            && (p.y - self.mid.y).abs() <= VENT_DY
    }

    /// `p`에서 가까운 끝.
    pub fn nearest_end(&self, p: Vec3) -> Vec3 {
        let d = |e: Vec3| vec2(e.x - p.x, e.z - p.z).length();
        if d(self.ends[0]) <= d(self.ends[1]) {
            self.ends[0]
        } else {
            self.ends[1]
        }
    }
}

/// 다리의 때.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BridgeState {
    Lying,
    /// 매듭이 끊겨 흔들리는 중(지난 초) — 아직 걸을 수 있다.
    Sway(f32),
    /// 내려앉아 실이 다른 자리로 모이는 중(지난 초) — 두 자리 모두 구덩이.
    Gather(f32),
}

/// 다리 하나(실 한 다발): 자리 둘 가운데 `at`에 눕는다.
#[derive(Clone, Debug, PartialEq)]
pub struct Bridge {
    pub spots: [Spot; 2],
    pub at: usize,
    pub state: BridgeState,
    /// 실 먹는 좀벌레(0388 9절 5)가 지나가 가늘어졌다 — 방랑자가 서면 흔들린다. 내려앉으면 걷힌다(새로 누운 다리는 가늘지 않다).
    pub thin: bool,
    /// 지금 흔들림이 내려앉기까지의 초(매듭이 끊기면 `SEAM_SWAY`, 가는 다리를 밟으면 `MOTH_THIN_SWAY` …).
    pub sway: f32,
}

impl Bridge {
    /// 흔들리는 예고의 채움(0 → 1).
    pub fn swaying(&self) -> Option<f32> {
        match self.state {
            BridgeState::Sway(t) => Some((t / self.sway).clamp(0.0, 1.0)),
            BridgeState::Lying | BridgeState::Gather(_) => None,
        }
    }

    /// 실이 모이는 몫(0 → 1 — 다음 자리 `1 - at`에 눕기까지).
    pub fn gathering(&self) -> Option<f32> {
        match self.state {
            BridgeState::Gather(t) => Some((t / SEAM_GATHER).clamp(0.0, 1.0)),
            BridgeState::Lying | BridgeState::Sway(_) => None,
        }
    }
}

/// 모인 실 한 지역 몫. 비어 있으면 아무 일도 하지 않는다.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Seam {
    /// 구덩이 칸의 가운데(땅 위) — 칸 크기 `cell`.
    pub pits: Vec<Vec3>,
    /// 칸마다 지금 걸을 수 있나(쓰러진 벽 · 누운 다리가 덮었다).
    pub open: Vec<bool>,
    pub cell: f32,
    pub walls: Vec<ThreadWall>,
    pub bridges: Vec<Bridge>,
    /// 지금 월드의 상자에 넣어 둔 이 실의 상자(구덩이 · 서 있는 벽) — 바뀌면 빼고 새로 넣는다.
    boxes: Vec<Aabb>,
}

impl Seam {
    /// 구덩이 칸들(땅 위의 가운데)과 칸 크기로.
    pub fn new(pits: Vec<Vec3>, cell: f32) -> Self {
        let n = pits.len();
        Seam {
            pits,
            open: vec![false; n],
            cell,
            ..Seam::default()
        }
    }

    pub fn is_empty(&self) -> bool {
        self.pits.is_empty() && self.walls.is_empty()
    }

    /// 자리 `p`의 구덩이 칸 번호.
    fn pit_at(&self, p: Vec3) -> Option<usize> {
        let near = self.cell * 0.25;
        self.pits
            .iter()
            .position(|c| (c.x - p.x).abs() < near && (c.z - p.z).abs() < near)
    }

    /// 실벽 하나: 발 칸들(땅 위의 가운데) · 매듭 자리 · 쓰러지는 쪽(바닥의 단위 벡터) · 쓰러질 띠의 길이(m — 벽 높이).
    pub fn add_wall(&mut self, feet: &[Vec3], knots: &[Vec3], dir: Vec3, len: f32) {
        let h = self.cell * 0.5;
        let (lo, hi) = feet.iter().fold(
            (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
            |(lo, hi), p| (lo.min(*p), hi.max(*p)),
        );
        let ground = lo.y;
        let mid = (lo + hi) * 0.5;
        let across = vec3(dir.z, 0.0, -dir.x);
        let half = feet
            .iter()
            .map(|p| (*p - mid).dot(across).abs())
            .fold(0.0, f32::max)
            + h;
        let from = vec3(mid.x, ground, mid.z) + dir * h;
        let mut wall = ThreadWall {
            body: Aabb {
                min: vec3(lo.x - h, ground, lo.z - h),
                max: vec3(hi.x + h, ground + len, hi.z + h),
            },
            knots: knots.iter().map(|&k| SeamKnot::new(k)).collect(),
            from,
            dir,
            len,
            half,
            cells: Vec::new(),
            state: WallState::Standing,
        };
        wall.cells = (0..self.pits.len())
            .filter(|&i| wall.in_lane(self.pits[i], -h * 0.5))
            .collect();
        self.walls.push(wall);
    }

    /// 다리 하나: 자리 둘(덮는 칸들 · 매듭) — 처음에는 첫 자리에 눕는다.
    pub fn add_bridge(&mut self, first: (&[Vec3], Vec3), pair: (&[Vec3], Vec3)) {
        let spots = [self.spot(first.0, first.1), self.spot(pair.0, pair.1)];
        for &c in &spots[0].cells {
            self.open[c] = true;
        }
        self.bridges.push(Bridge {
            spots,
            at: 0,
            state: BridgeState::Lying,
            thin: false,
            sway: SEAM_SWAY,
        });
    }

    fn spot(&self, cells: &[Vec3], knot: Vec3) -> Spot {
        let h = self.cell * 0.5;
        let (lo, hi) = cells.iter().fold(
            (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
            |(lo, hi), p| (lo.min(*p), hi.max(*p)),
        );
        let mid = (lo + hi) * 0.5;
        let half = vec2((hi.x - lo.x) * 0.5 + h, (hi.z - lo.z) * 0.5 + h);
        // 끝은 긴 쪽의 양끝 너머 바닥 한 칸의 가운데.
        let ends = if half.y >= half.x {
            [
                vec3(mid.x, mid.y, mid.z - half.y - h),
                vec3(mid.x, mid.y, mid.z + half.y + h),
            ]
        } else {
            [
                vec3(mid.x - half.x - h, mid.y, mid.z),
                vec3(mid.x + half.x + h, mid.y, mid.z),
            ]
        };
        Spot {
            cells: cells.iter().filter_map(|&p| self.pit_at(p)).collect(),
            knot: SeamKnot::new(knot),
            ends,
            mid,
            half,
        }
    }

    /// 덮이지 않은 구덩이 칸을 같은 줄의 이웃끼리 묶은 토막들(첫 칸 · 끝 칸의 가운데) — 막는 상자와 그림(어두운 바닥)이 같이 쓴다.
    pub fn shut_runs(&self) -> Vec<(Vec3, Vec3)> {
        let h = self.cell * 0.5;
        let mut shut: Vec<usize> = (0..self.pits.len()).filter(|&i| !self.open[i]).collect();
        shut.sort_by(|&a, &b| {
            let (p, q) = (self.pits[a], self.pits[b]);
            p.z.total_cmp(&q.z).then(p.x.total_cmp(&q.x))
        });
        let mut out: Vec<(Vec3, Vec3)> = Vec::new();
        let mut run: Option<(Vec3, Vec3)> = None;
        for i in shut {
            let p = self.pits[i];
            run = match run {
                Some((a, b))
                    if (b.z - p.z).abs() < h * 0.5
                        && (p.x - b.x - self.cell).abs() < h * 0.5
                        && (p.y - b.y).abs() < 1e-3 =>
                {
                    Some((a, p))
                }
                Some(r) => {
                    out.push(r);
                    Some((p, p))
                }
                None => Some((p, p)),
            };
        }
        out.extend(run);
        out
    }

    /// 지금 막아야 할 상자: 덮이지 않은 구덩이 토막 · 서 있는(쓰러지는 중까지) 벽.
    fn blocks(&self) -> Vec<Aabb> {
        let h = self.cell * 0.5;
        let mut out: Vec<Aabb> = self
            .shut_runs()
            .into_iter()
            .map(|(a, b)| Self::pit_box(a, b, h))
            .collect();
        out.extend(
            self.walls
                .iter()
                .filter(|w| w.state != WallState::Down)
                .map(|w| w.body),
        );
        out
    }

    fn pit_box(a: Vec3, b: Vec3, h: f32) -> Aabb {
        Aabb {
            min: vec3(a.x - h, a.y - SEAM_PIT_DEPTH, a.z - h),
            max: vec3(b.x + h, a.y - SEAM_PIT_GAP, b.z + h),
        }
    }

    /// 몸 가운데가 `p`(반지름 `r` — 몸이 다 올라선 때만)인 것이 누운 다리 위를 지난다: 아직 가늘지 않은 그 다리가 가늘어진다
    /// (0388 9절 5 — 실 먹는 좀벌레). 새로 가늘어진 다리가 있었으면 참.
    pub fn gnaw(&mut self, p: Vec3, r: f32) -> bool {
        let mut any = false;
        for b in &mut self.bridges {
            if b.state == BridgeState::Lying && !b.thin && b.spots[b.at].holds(p, -r) {
                b.thin = true;
                any = true;
            }
        }
        any
    }

    /// 매듭의 닳음이 다 찼나(끊긴다).
    fn cut(k: &mut SeamKnot, dmg: i32) -> bool {
        k.wear += dmg.max(1);
        k.wear >= SEAM_KNOT_WEAR
    }
}

#[cfg(test)]
impl Seam {
    /// 시험: 벽 `i`가 쓰러져 누운 것으로(예고 · 깔림 없이).
    pub fn felled(&mut self, i: usize) {
        let w = &mut self.walls[i];
        w.state = WallState::Down;
        for &c in &w.cells {
            self.open[c] = true;
        }
    }

    /// 시험: 다리 `i`가 자리 `at`에 누운 것으로.
    pub fn laid(&mut self, i: usize, at: usize) {
        let b = &mut self.bridges[i];
        for &c in &b.spots[b.at].cells {
            self.open[c] = false;
        }
        b.at = at;
        b.state = BridgeState::Lying;
        b.thin = false;
        for &c in &b.spots[at].cells {
            self.open[c] = true;
        }
    }

    /// 시험: 지금 막는 상자.
    pub fn blocking(&self) -> Vec<Aabb> {
        self.blocks()
    }
}

/// 맞을 수 있는 매듭 하나의 자리: (벽이면 `Ok(벽, 매듭)`, 다리면 `Err(다리)`).
type KnotRef = Result<(usize, usize), usize>;

impl World {
    /// 모인 실의 상자를 월드의 상자에 맞춘다(스테이지가 세운 뒤 · 벽이 쓰러지고 다리가 눕고 내려앉을 때). 길찾기는 상자 목록이
    /// 바뀐 것을 보고 다시 만든다(`Nav::stale`).
    pub fn sync_seam(&mut self) {
        let old = std::mem::take(&mut self.seam.boxes);
        if !old.is_empty() {
            self.obstacles.retain(|o| !old.contains(o));
        }
        let new = self.seam.blocks();
        self.obstacles.extend(new.iter().copied());
        self.seam.boxes = new;
    }

    /// 맞을 수 있는 매듭들(서 있는 벽의 둘 · 누운 다리의 하나).
    fn live_knots(&self) -> Vec<(KnotRef, Vec3)> {
        let mut out = Vec::new();
        for (i, w) in self.seam.walls.iter().enumerate() {
            if w.state == WallState::Standing {
                out.extend(w.knots.iter().enumerate().map(|(k, n)| (Ok((i, k)), n.at)));
            }
        }
        for (i, b) in self.seam.bridges.iter().enumerate() {
            if b.state == BridgeState::Lying {
                out.push((Err(i), b.spots[b.at].knot.at));
            }
        }
        out
    }

    fn knot_mut(&mut self, r: KnotRef) -> &mut SeamKnot {
        match r {
            Ok((i, k)) => &mut self.seam.walls[i].knots[k],
            Err(i) => {
                let b = &mut self.seam.bridges[i];
                &mut b.spots[b.at].knot
            }
        }
    }

    /// 매듭 하나가 `dmg`만큼 닳는다(`Hit`) — 다 닳으면 끊겨 벽이 쓰러지기 시작하고 다리가 흔들리기 시작한다(`KnotCut`).
    fn wear_knot(&mut self, r: KnotRef, dmg: i32, ev: &mut Vec<Event>) {
        let k = self.knot_mut(r);
        let at = k.at;
        ev.push(Event::Hit {
            at: at + Vec3::Y * 0.5,
        });
        if !Seam::cut(k, dmg) {
            return;
        }
        ev.push(Event::KnotCut { at });
        match r {
            Ok((i, _)) => self.seam.walls[i].state = WallState::Falling(0.0),
            Err(i) => {
                let b = &mut self.seam.bridges[i];
                b.state = BridgeState::Sway(0.0);
                b.sway = SEAM_SWAY;
            }
        }
    }

    /// 방랑자의 손의 타가 매듭에 닿나(0388 — 당기는 뿌리의 마디와 같은 판정: 칼끝의 거리 · 부채꼴(둥근 타면 무시) · 길 모양이면 반폭 ·
    /// 같은 높이). 닿은 매듭은 이 타의 피해(`dmg`)만큼 닳는다 — 한 휘두르기에 한 번.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn strike_seam(
        &mut self,
        range: f32,
        arc: f32,
        circle: bool,
        lane: Option<f32>,
        swing: u32,
        dmg: i32,
        ev: &mut Vec<Event>,
    ) {
        if self.seam.is_empty() {
            return;
        }
        let p = self.player.pos;
        let body = p.y + self.player.air;
        let f = self.player.facing_dir();
        let half = (arc * 0.5).to_radians().cos_d();
        for (r, at) in self.live_knots() {
            if (at.y - body).abs() > HIT_DY || self.knot_mut(r).struck_by == swing {
                continue;
            }
            if blade_meets(p, f, half, range, circle, lane, at, SEAM_KNOT_R) {
                self.knot_mut(r).struck_by = swing;
                self.wear_knot(r, dmg, ev);
            }
        }
    }

    /// 날아가는 탄의 이번 걸음(`from`에서 `dir`로 `len` m)이 매듭에 닿나(0388) — 탄이 매듭에 가장 가까이 지나는 걸음에서 한 번 닳는다
    /// (`dmg`). 탄은 그대로 간다(매듭은 몸이 아니다).
    pub(super) fn bolt_seam(
        &mut self,
        from: Vec3,
        dir: Vec3,
        len: f32,
        dmg: i32,
        ev: &mut Vec<Event>,
    ) {
        if self.seam.is_empty() {
            return;
        }
        for (r, at) in self.live_knots() {
            if bolt_meets(from, dir, len, at, SEAM_KNOT_R) {
                self.wear_knot(r, dmg, ev);
            }
        }
    }

    /// 모인 실의 한 틱(0388): 쓰러지는 벽 · 흔들리는 다리 · 모이는 실 · 가는 다리를 밟은 방랑자.
    pub(super) fn tick_seam(&mut self, t: &Tuning, dt: f32, ev: &mut Vec<Event>) {
        if self.seam.is_empty() {
            return;
        }
        self.tread_thin(ev);
        let mut changed = false;
        for i in 0..self.seam.walls.len() {
            let WallState::Falling(e) = self.seam.walls[i].state else {
                continue;
            };
            let e = e + dt;
            if e < SEAM_FALL_TELE {
                self.seam.walls[i].state = WallState::Falling(e);
                continue;
            }
            self.seam.walls[i].state = WallState::Down;
            for c in self.seam.walls[i].cells.clone() {
                self.seam.open[c] = true;
            }
            self.wall_crush(i, t, ev);
            changed = true;
        }
        for i in 0..self.seam.bridges.len() {
            match self.seam.bridges[i].state {
                BridgeState::Lying => {}
                BridgeState::Sway(e) => {
                    let e = e + dt;
                    if e < self.seam.bridges[i].sway {
                        self.seam.bridges[i].state = BridgeState::Sway(e);
                        continue;
                    }
                    self.bridge_drop(i, ev);
                    changed = true;
                }
                BridgeState::Gather(e) => {
                    let e = e + dt;
                    if e < SEAM_GATHER {
                        self.seam.bridges[i].state = BridgeState::Gather(e);
                        continue;
                    }
                    let b = &mut self.seam.bridges[i];
                    b.at = 1 - b.at;
                    b.state = BridgeState::Lying;
                    b.thin = false;
                    let spot = &mut b.spots[b.at];
                    spot.knot = SeamKnot::new(spot.knot.at);
                    let (cells, mid) = (spot.cells.clone(), spot.mid);
                    for c in cells {
                        self.seam.open[c] = true;
                    }
                    ev.push(Event::SeamLay { at: mid });
                    changed = true;
                }
            }
        }
        if changed {
            self.sync_seam();
        }
    }

    /// 가는 다리(0388 9절 5) 위에 방랑자가 섰다: 흔들리기 시작한다(실이 삐걱이는 소리 `RootTell` — 당기는 뿌리가 팽팽해지는 소리와
    /// 같다). 좀벌레가 깨어났으면(2단계) 빨리 내려앉는다. 내려앉는 길은 매듭이 끊긴 다리와 같다(`bridge_drop`).
    /// 가는 다리의 걷는 폭은 그림의 폭(`Spot::band` — Stage 7 QA 5단계 ②): 몸 가운데가 띠 밖(옛 폭 안 — 구덩이 위)이면 실이 받치지
    /// 못해 가까운 끝으로 내려선다(다치지 않는다 — 내려앉는 다리 위의 방랑자와 같은 길, 삐걱이는 소리 하나).
    fn tread_thin(&mut self, ev: &mut Vec<Event>) {
        let p = self.player.pos;
        let roused = self
            .enemies
            .iter()
            .any(|e| e.gnaws() && e.alive() && e.roused);
        for b in &mut self.seam.bridges {
            let lying = b.state == BridgeState::Lying;
            let swaying = matches!(b.state, BridgeState::Sway(_));
            let spot = &b.spots[b.at];
            if !b.thin || !(lying || swaying) || !spot.holds(p, 0.0) {
                continue;
            }
            let off = !spot.on_band(p, true);
            if off {
                let to = spot.nearest_end(p);
                let pl = &mut self.player;
                pl.pos = vec3(to.x, pl.pos.y, to.z);
                pl.prev = pl.pos;
            }
            if lying {
                b.state = BridgeState::Sway(0.0);
                b.sway = if roused {
                    MOTH_THIN_SWAY_ROUSED
                } else {
                    MOTH_THIN_SWAY
                };
            }
            if lying || off {
                ev.push(Event::RootTell { at: p });
            }
        }
    }

    /// 벽이 쓰러졌다: 띠 안의 방랑자는 한 대, 적은 큰 피해 + 휘청(문지기 · 필드 보스는 피해만) — 쓰러뜨리지는 않는다.
    fn wall_crush(&mut self, i: usize, t: &Tuning, ev: &mut Vec<Event>) {
        let w = &self.seam.walls[i];
        let (from, dir, len) = (w.from, w.dir, w.len);
        ev.push(Event::SeamFall {
            at: from + dir * (len * 0.5),
        });
        let hurt = w.in_lane(self.player.pos, PLAYER_RADIUS).then_some(from);
        for k in 0..self.enemies.len() {
            let en = &self.enemies[k];
            // 실 거미(0388 6절)는 예고에 올라가 있다 — 깔리지 않는다.
            if !en.alive()
                || en.riding
                || en.perch.is_some()
                || !self.seam.walls[i].in_lane(en.pos, en.radius)
            {
                continue;
            }
            let en = &mut self.enemies[k];
            let big = en.boss || en.field;
            en.hp = (en.hp - SEAM_CRUSH).max(1);
            en.struck();
            if !big && !en.rising() {
                en.knock = Vec3::ZERO;
                en.state = EState::Stagger {
                    t: 0.0,
                    dur: SEAM_CRUSH_STAGGER,
                };
            }
            ev.push(Event::Slam {
                at: en.pos + Vec3::Y * en.height * 0.5,
            });
        }
        if hurt.is_some() {
            self.wanderer_takes_hit(t, ev, hurt, SEAM_CRUSH_BLOW);
        }
    }

    /// 흔들리던 다리가 내려앉는다: 그 칸은 다시 구덩이, 위의 방랑자는 가까운 끝으로 내려서고(다치지 않는다) 적은 끌려 내려가 가까운
    /// 끝에서 큰 피해 + 휘청(엘리트 · 문지기 · 필드 보스는 피해 반, 뒤의 둘은 휘청이지 않는다). 실은 모이기 시작한다.
    /// 좀벌레만은 다리로 떨군 것이 갚음이다(Stage 7 QA 5단계 ③): 최대 체력의 `MOTH_DROP_SHARE` + 휘청 `MOTH_DROP_STAGGER`.
    fn bridge_drop(&mut self, i: usize, ev: &mut Vec<Event>) {
        let b = &mut self.seam.bridges[i];
        b.state = BridgeState::Gather(0.0);
        let spot = b.spots[b.at].clone();
        for &c in &spot.cells {
            self.seam.open[c] = false;
        }
        ev.push(Event::SeamFall { at: spot.mid });
        let pl = &mut self.player;
        if spot.holds(pl.pos, 0.0) {
            let to = spot.nearest_end(pl.pos);
            pl.pos = vec3(to.x, pl.pos.y, to.z);
            pl.prev = pl.pos;
        }
        for en in &mut self.enemies {
            // 실 거미(0388 6절)는 흔들림에 올라가 있다 — 끌려 내려가지 않는다.
            if !en.alive() || en.riding || en.perch.is_some() || !spot.holds(en.pos, 0.0) {
                continue;
            }
            let big = en.boss || en.field;
            let moth = en.gnaws();
            let to = spot.nearest_end(en.pos);
            en.pos = vec3(to.x, en.pos.y, to.z);
            en.prev = en.pos;
            let dmg = if moth {
                (en.max_hp as f32 * MOTH_DROP_SHARE).round() as i32
            } else if big || en.elite.is_some() {
                SEAM_DRAG / 2
            } else {
                SEAM_DRAG
            };
            en.hp = (en.hp - dmg).max(1);
            en.struck();
            let reel = if moth {
                Some(MOTH_DROP_STAGGER)
            } else {
                (!big).then_some(SEAM_DRAG_STAGGER)
            };
            if let Some(dur) = reel.filter(|_| !en.rising()) {
                en.knock = Vec3::ZERO;
                en.state = EState::Stagger { t: 0.0, dur };
            }
            ev.push(Event::Slam {
                at: en.pos + Vec3::Y * en.height * 0.5,
            });
        }
    }
}

/// 방랑자의 손의 타(`p`에서 `f`를 보고, 부채꼴 반각의 cos `half`)가 바닥의 매듭(`at`, 반지름 `r`)에 닿나 — 칼끝의 거리 · 부채꼴(둥근
/// 타면 무시) · 길 모양이면 반폭. 높이는 부르는 쪽이 본다. 모인 실의 매듭과 실 감긴 잔재의 매듭(0388 6절)이 같이 쓴다.
#[allow(clippy::too_many_arguments)]
pub(super) fn blade_meets(
    p: Vec3,
    f: Vec3,
    half: f32,
    range: f32,
    circle: bool,
    lane: Option<f32>,
    at: Vec3,
    r: f32,
) -> bool {
    let d = vec3(at.x - p.x, 0.0, at.z - p.z);
    match lane {
        Some(w) => {
            let along = d.dot(f);
            let off = (d - f * along).length();
            along + r >= 0.0 && along - r <= range && off <= w + r
        }
        None => {
            let dir = if d.length() > 1e-4 { d.normalize() } else { f };
            d.length() - r <= range && (circle || dir.dot(f) >= half)
        }
    }
}

/// 날아가는 탄의 이번 걸음(`from`에서 `dir`로 `len` m)이 바닥의 매듭(`at`, 반지름 `r`)을 지나나 — 높이가 맞고, 매듭에 가장 가까이
/// 지나는 자리가 이 걸음 안일 때만(걸음마다 한 번).
pub(super) fn bolt_meets(from: Vec3, dir: Vec3, len: f32, at: Vec3, r: f32) -> bool {
    if (from.y - at.y) < -HIT_DY || (from.y - at.y) > HIT_DY + BOLT_HEIGHT {
        return false;
    }
    let c = vec3(at.x, from.y, at.z);
    let along = (c - from).dot(dir);
    (0.0..len).contains(&along) && (from + dir * along).distance(c) <= r + BOLT_RADIUS
}
