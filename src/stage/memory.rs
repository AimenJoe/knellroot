//! 기억의 자리(0392 5절 끝 · 9절 8 — 사장 2026-12-23 설문 175-6 "넷"): 뿌리 아래의 본 길에서 벗어난 곁방마다 지나온 문지기 하나가
//! 실로 다시 맺혀 엎드려 있다. 같은 몸 · 같은 수에 빛깔만 다르고(`Enemy::memory`), 체력은 이 지역의 것(`tuning::MEMORY_HP`).
//!
//! - **들어서야 깬다**: 방(지도 `MEMORY_GLYPH`를 품은 터의 네모 — 문 칸은 터 밖이다)에 발을 들이면 일어난다. 다가가거나 문 밖에서
//!   쏘아서는 깨지 않는다(월드의 필드 보스 깨우기에서 빠진다).
//! - **나서면 잠든다**: 방을 나서면 쫓지 않고 제자리로 돌아가 다시 엎드린다(돌아가는 동안 맞지 않고 체력이 가득 찬다 — 필드 보스의
//!   돌아감 그대로). 본 길을 막지 않고, 본 길의 싸움에 끼지 않는다.
//! - **스테이지의 단계를 바꾸지 않는다**: 문 · 문지기 · 핵의 단계(`Phase`)와 구역은 이 싸움을 모른다 — 방은 필드 보스의 터처럼 구역
//!   밖이다(`StageRun::on_field_ground`가 같이 본다).
//! - **떨구지 않는다**: 잔불(`Enemy::ember_worth` 0) · 아이템 · 핵 · 처음의 덤 · 기록이 없다. 띠와 락온은 필드 보스의 것을 빌린다
//!   (곡은 없다 — 곡은 문지기 싸움에만).
//! - **보상**: 이긴 기억마다 마지막 자리의 마디 하나(`Memory::knot`)가 이 판 내내 처음부터 한 칸 풀린 채 선다
//!   (`World::hold_start_loose`). 이긴 기억은 그 판에 다시 서지 않는다(쉬어도). 판의 것이다 — 기록에는 없다(0392 12절 2, 앱이
//!   판의 기억으로 든다: 지역을 떠났다 와도 남고, 그만두고 이어 하면 넷이 다시 선다).
use super::*;

/// 기억의 자리(지도 글자 — 방마다 하나, 위에서부터 차례가 지역의 `memories` 표의 차례다).
pub const MEMORY_GLYPH: char = 'p';

/// 기억 하나: 다시 맺힌 문지기의 종 · 띠에 뜨는 이름("다시 맺힌 …") · 이기면 한 칸 풀려 서는 마디 · 엎드려 바라보는 쪽(문 쪽).
pub struct Memory {
    pub kind: Kind,
    pub name: Tr,
    /// 마지막 자리의 마디 번호(`Enemy::grip_knot_at` — 막의 차례: 0 문지기 · 1 종지기 · 2 이끼 문지기 · 3 권양지기).
    pub knot: u8,
    /// 엎드려 바라보는 쪽(rad — 0 = 남(+z), π/2 = 동, π = 북).
    pub face: f32,
}

/// 기억의 자리의 판 안 상태. 적 번호는 들지 않는다(월드에서 `Enemy::memory`로 찾는다).
#[derive(Default)]
pub struct Remembered {
    /// 방마다의 터(칸 `x0..=x1` × `z0..=z1` — `Level::clearing`).
    pub grounds: Vec<(usize, usize, usize, usize)>,
    /// 이 판에 이긴 기억 — 다시 서지 않는다.
    pub won: Vec<bool>,
    /// 이번 틱에 이긴 기억(표의 자리 — 앱이 가져가 판에 적는다).
    new: Vec<usize>,
    /// 이번 틱에 일어나기 시작한 기억이 있다(앱이 가져가 소리를 낸다).
    woke: bool,
}

impl StageRun {
    /// 지도에서 방마다의 터를 한 번 잰다(`start`).
    pub(super) fn measure_memories(&mut self) {
        let at: Vec<Vec3> = self.level.marks_of(MEMORY_GLYPH).collect();
        self.memories.grounds = at
            .iter()
            .take(self.def.memories.len())
            .filter_map(|p| self.level.clearing(*p))
            .collect();
        self.memories.won = vec![false; self.def.memories.len()];
    }

    /// `k`째 방의 문: (문 칸의 가운데 — 터 밖, 그 바로 안쪽 칸의 가운데). 방마다 문은 하나다(지도 시험이 본다).
    #[cfg(any(test, feature = "dev"))]
    pub fn memory_door(&self, k: usize) -> Option<(Vec3, Vec3)> {
        let (x0, x1, z0, z1) = *self.memories.grounds.get(k)?;
        let inside = |x: usize, z: usize| (x0..=x1).contains(&x) && (z0..=z1).contains(&z);
        for z in z0..=z1 {
            for x in x0..=x1 {
                for (dx, dz) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)] {
                    let (nx, nz) = (x as i32 + dx, z as i32 + dz);
                    if nx < 0 || nz < 0 {
                        continue;
                    }
                    let (nx, nz) = (nx as usize, nz as usize);
                    if !inside(nx, nz) && self.level.walkable(nx, nz) {
                        return Some((self.level.at(nx, nz), self.level.at(x, z)));
                    }
                }
            }
        }
        None
    }

    /// 개발 창: `k`째 기억의 방 문 바로 안쪽에 선다(기억을 바라본다) — 들어선 것이라 기억이 곧 일어난다.
    #[cfg(feature = "dev")]
    pub fn dev_stand_at_memory(&mut self, w: &mut World, k: usize) {
        let (Some((_, inside)), Some(home)) = (
            self.memory_door(k),
            self.level.marks_of(MEMORY_GLYPH).nth(k),
        ) else {
            return;
        };
        w.player.pos = inside;
        w.player.prev = inside;
        w.player.facing = (home.x - inside.x).atan2_d(home.z - inside.z);
        w.lock = None;
        self.intro = 0.0;
        self.first_card = true;
        self.zone = self.zone_at(inside);
    }

    /// 아직 이기지 않은 기억을 제 방에 엎드려 세운다(`populate`의 맨 끝 — 다른 적의 번호가 밀리지 않게).
    pub(super) fn stand_memories(&mut self, w: &mut World) {
        let at: Vec<Vec3> = self.level.marks_of(MEMORY_GLYPH).collect();
        for (k, (m, p)) in self.def.memories.iter().zip(at).enumerate() {
            if self.memories.won.get(k).copied().unwrap_or(false) {
                continue;
            }
            let i = w.spawn(m.kind, p);
            w.enemies[i].make_memory(k as u8, m.face);
        }
    }

    /// 기억의 방 안인가(몇째 방).
    pub fn memory_ground(&self, p: Vec3) -> Option<usize> {
        let (x, z) = self.level.cell_of(p)?;
        self.memories
            .grounds
            .iter()
            .position(|&(x0, x1, z0, z1)| (x0..=x1).contains(&x) && (z0..=z1).contains(&z))
    }

    /// 기억의 자리를 지켜본다: 방에 들어서면 깨우고, 나서면 돌려보내고, 쓰러지면 한 번 — 마디 하나를 풀어 두고 앱에 알린다.
    pub(super) fn tick_memories(&mut self, w: &mut World) {
        if self.def.memories.is_empty() {
            return;
        }
        let here = (w.player.hp > 0)
            .then(|| self.memory_ground(w.player.pos))
            .flatten();
        let mut gone = None;
        for (i, e) in w.enemies.iter_mut().enumerate() {
            let Some(k) = e.memory.map(usize::from) else {
                continue;
            };
            if !e.alive() {
                if let Some(won) = self.memories.won.get_mut(k).filter(|won| !**won) {
                    *won = true;
                    self.memories.new.push(k);
                }
                continue;
            }
            if here == Some(k) {
                if e.stir() {
                    self.card = Some((self.def.memory_wakes, CARD_TIME));
                    self.memories.woke = true;
                }
            } else if e.waking {
                // 일어서다 만 기억: 도로 엎드린다.
                e.waking = false;
                gone = Some(i);
            } else if e.active() {
                e.give_up();
                gone = Some(i);
            }
        }
        if gone.is_some() && w.lock == gone {
            w.lock = None;
        }
        for &k in &self.memories.new {
            w.hold_start_loose(self.def.memories[k].knot);
        }
    }

    /// 이번 틱에 이긴 기억들(표의 자리) — 앱이 한 번 가져간다.
    pub fn take_memories_won(&mut self) -> Vec<usize> {
        std::mem::take(&mut self.memories.new)
    }

    /// 이번 틱에 기억이 일어나기 시작했나 — 앱이 한 번 가져간다(소리).
    pub fn take_memory_woke(&mut self) -> bool {
        std::mem::take(&mut self.memories.woke)
    }

    /// 이 판에 이미 이긴 기억들(앱이 판의 기억에서 알린다 — 지역을 떠났다 와도 남는다): 다시 서지 않고, 그 마디는 한 칸 풀려 선다.
    pub fn set_memories_won(&mut self, w: &mut World, bits: u32) {
        for (k, m) in self.def.memories.iter().enumerate() {
            if bits >> k & 1 == 0 {
                continue;
            }
            if let Some(won) = self.memories.won.get_mut(k) {
                *won = true;
            }
            w.hold_start_loose(m.knot);
        }
        // 뒤의 적 번호가 밀리지 않는다 — 기억은 맨 끝에 선다(`stand_memories`).
        let won = &self.memories.won;
        w.enemies.retain(|e| {
            !e.memory
                .is_some_and(|k| won.get(k as usize).copied().unwrap_or(false))
        });
    }

    /// 이 판에 이긴 기억의 수 · 기억의 수.
    #[cfg(test)]
    pub fn memories_won(&self) -> (usize, usize) {
        (
            self.memories.won.iter().filter(|w| **w).count(),
            self.def.memories.len(),
        )
    }

    /// 띠에 뜨는 이름: 다시 맺힌 기억이면 "다시 맺힌 …", 아니면 종의 이름.
    pub fn bar_name(&self, e: &crate::enemy::Enemy) -> Tr {
        e.memory
            .and_then(|k| self.def.memories.get(k as usize))
            .map_or(e.def().name, |m| m.name)
    }
}
