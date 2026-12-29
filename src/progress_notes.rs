//! 판에서 일어난 것을 기록(`save::Progress`)에 적는 규칙(0251 R7 — `App::sync_progress`에서 뺐다).
//!
//! 앱은 스테이지가 이 틱에 알린 것(주운 것·처음 본 것·연 문·쓰러뜨린 엘리트·쥔 핵 …)을 여기에 넘기고, 돌아온 값으로 소리·몸짓·알림만 낸다.
//! 기록의 목록은 정렬하고 겹치지 않게 둔다(같은 판이면 같은 글 — 저장은 바뀌었을 때만 쓴다).
use crate::save::Progress;

/// 핵을 쥐었을 때(0105 · 0125 · 0185 · 0208): 문지기마다 `CORE_CAP`까지.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CoreTaken {
    /// 새 수(상한이면 None — "더는 스미지 않는다").
    pub count: Option<u32>,
    /// 이 문지기를 처음 이겼다(핵이 몸에 스민다는 카드).
    pub first: bool,
}

/// 숨은 물건을 주웠을 때(0105 · 0176).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Found {
    /// 덧옷이면 그 덧옷.
    pub garb: Option<crate::garb::Id>,
    /// 아무것도 안 걸쳤어서 바로 걸쳤다(장신구가 빈 칸에 끼워지는 것과 같은 꼴).
    pub put_on: bool,
}

fn add_sorted(list: &mut Vec<String>, id: String) {
    if !list.contains(&id) {
        list.push(id);
        list.sort();
    }
}

impl Progress {
    /// 도감(0130): 처음 본 것들.
    pub fn note_codex(&mut self, seen: Vec<String>) {
        if seen.is_empty() {
            return;
        }
        for k in seen {
            if !self.codex.contains(&k) {
                self.codex.push(k);
            }
        }
        self.codex.sort();
    }

    /// 주민(0122): 처음 본 판(재방문 규칙 — 그 판이 끝난 뒤의 다른 판).
    pub fn note_resident_seen(&mut self, id: &str) {
        if !self.residents_seen.iter().any(|(s, _)| s == id) {
            self.residents_seen.push((id.to_string(), self.runs));
        }
    }

    /// 숨은 물건(0105): 기록 이름 — 덧옷(0176)은 아무것도 안 걸쳤으면 바로 걸친다.
    pub fn note_find(&mut self, id: String) -> Found {
        let garb = crate::garb::of_find(&id);
        add_sorted(&mut self.finds, id);
        // 0291: 덧옷은 가진 것(`garbs`)에 — 아이템은 `settle_items`가(또는 앱이 굴린 것을 먼저) 가방에 넣는다.
        if let Some(g) = garb {
            self.gain_garb(g);
        }
        let put_on = garb.is_some() && self.garb.is_none();
        if put_on {
            self.garb = garb;
        }
        Found { garb, put_on }
    }

    /// 덧옷을 가진 것에 넣는다(0291 — 표 순서, 겹치지 않게).
    pub fn gain_garb(&mut self, g: crate::garb::Id) {
        if !self.garbs.contains(&g) {
            self.garbs.push(g);
            self.garbs
                .sort_by_key(|x| crate::garb::TABLE.iter().position(|d| d.id == *x));
        }
    }

    /// 문 장치(0113): 처음 연 문(판을 넘어 열려 있다).
    pub fn note_gate(&mut self, id: String) {
        add_sorted(&mut self.gates, id);
    }

    /// 엘리트(0112): 처음 쓰러뜨린 것들.
    pub fn note_elites(&mut self, new: Vec<String>) {
        for id in new {
            if !self.elites.contains(&id) {
                self.elites.push(id);
            }
        }
        self.elites.sort();
    }

    /// 필드 보스를 처음 쓰러뜨렸다(0270 D): 그 지역의 기록 이름을 적는다(겹치지 않게, 정렬).
    pub fn note_field(&mut self, prefix: &str) {
        add_sorted(&mut self.fields, prefix.to_string());
    }

    /// 기억의 자리에서 기억 하나를 이겼다(0392 9절 8): 그 기억의 기록 이름을 적는다(겹치지 않게, 정렬) — 여정의 목표가 센다.
    pub fn note_memory(&mut self, id: String) {
        add_sorted(&mut self.memories, id);
    }

    /// 핵을 쥐었다(지역 `stage`의 문지기): 그 문지기의 핵 수를 하나(상한까지). 첫 지역은 끝낸 판 수(`clears`)도 센다 —
    /// "처음"은 첫 지역만 끝낸 판 수로, 다른 지역은 그 문지기의 핵이 0이었나로 본다(예전 그대로).
    pub fn take_core(&mut self, stage: usize) -> CoreTaken {
        let cap = crate::progression::CORE_CAP;
        let first = if stage == 0 {
            self.clears == 0
        } else {
            self.keeper_cores(stage) == Some(0)
        };
        let count = self.cores_of(stage).and_then(|cores| {
            (*cores < cap).then(|| {
                *cores += 1;
                *cores
            })
        });
        if stage == 0 {
            self.clears += 1;
        }
        CoreTaken { count, first }
    }

    /// 놓지 못한 실을 놓았다(0392 3절 6 · 5절 "핵은 남지 않는다"): 문지기의 셈은 핵을 쥔 것과 **같다**(`take_core` — 기술 점수 · 이긴
    /// 기록), 판은 끝나고(이어 할 자리가 없다), 끝을 본 기록이 선다. **끝을 본 기록이 서는 곳은 여기 하나다.**
    pub fn let_go(&mut self, stage: usize) -> CoreTaken {
        let taken = self.take_core(stage);
        self.run = None;
        self.ended = true;
        taken
    }

    /// 떨굼의 문(0291 `drops::Gate`)이 열렸나: 지역 `r`의 문지기 · 필드 보스를 기록에서 쓰러뜨렸나(지역의 문은 늘 열려 있다).
    pub fn beaten(&self, r: usize, gate: crate::drops::Gate) -> bool {
        use crate::drops::Gate;
        match gate {
            Gate::Region => true,
            Gate::Keeper => match r {
                0 => self.clears > 0 || self.cores > 0,
                r => self.keeper_cores(r).is_some_and(|c| c > 0),
            },
            Gate::Field => crate::stage::STAGES
                .get(r)
                .is_some_and(|d| self.fields.iter().any(|f| f == d.find_prefix)),
        }
    }

    /// 화로 곁에 등불을 놓을 수 있는 기록인가(0402): 여섯째 문지기를 한 번이라도 이겼다.
    pub fn lamps_open(&self) -> bool {
        self.keeper_cores(crate::stage::lamps::AFTER)
            .is_some_and(|n| n > 0)
    }

    /// 그 화로에 지금까지 놓은 등불의 수.
    pub fn lamps_at(&self, id: &str) -> u32 {
        let at = self.lamps.iter().find(|(l, _)| l == id);
        at.map_or(0, |(_, n)| *n)
    }

    /// 그 화로에 등불을 하나 더 놓았다.
    pub fn lay_lamp(&mut self, id: String) {
        match self.lamps.iter_mut().find(|(l, _)| *l == id) {
            Some((_, n)) => *n += 1,
            None => {
                self.lamps.push((id, 1));
                self.lamps.sort();
            }
        }
    }

    /// 지역 `region`의 문지기 핵 점수(0392 — 지역과 기록 칸을 짝짓는 한 곳). 판의 차례 밖(서막 숲)은 문지기가 없어 `None`.
    /// 새 지역 = 이 줄과 아래 `cores_of`의 줄 하나씩(빠뜨리면 시험 `every_region_has_its_own_keeper_slot`이 잡는다).
    pub fn keeper_cores(&self, region: usize) -> Option<u32> {
        match region {
            0 => Some(self.cores),
            1 => Some(self.bell_cores),
            2 => Some(self.moss_cores),
            3 => Some(self.overseer_cores),
            4 => Some(self.rope_cores),
            5 => Some(self.grasp_cores),
            6 => Some(self.knot_cores),
            7 => Some(self.well_cores),
            8 => Some(self.hold_cores),
            _ => None,
        }
    }

    fn cores_of(&mut self, stage: usize) -> Option<&mut u32> {
        match stage {
            0 => Some(&mut self.cores),
            1 => Some(&mut self.bell_cores),
            2 => Some(&mut self.moss_cores),
            3 => Some(&mut self.overseer_cores),
            4 => Some(&mut self.rope_cores),
            5 => Some(&mut self.grasp_cores),
            6 => Some(&mut self.knot_cores),
            7 => Some(&mut self.well_cores),
            8 => Some(&mut self.hold_cores),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 지역마다 제 문지기 칸이 있다(0392): 판의 차례에 든 지역은 모두 칸이 있고, 그 지역의 핵을 쥐면 그 칸만 오른다. 판의 차례 밖
    /// (서막 숲)은 칸이 없다 — 핵을 쥐어도 아무것도 오르지 않는다.
    #[test]
    fn every_region_has_its_own_keeper_slot() {
        let all = |p: &Progress| -> Vec<Option<u32>> {
            (0..crate::stage::STAGES.len())
                .map(|r| p.keeper_cores(r))
                .collect()
        };
        for r in 0..crate::stage::REGIONS {
            let mut p = Progress::default();
            let before = all(&p);
            assert_eq!(before[r], Some(0), "region {r}");
            let taken = p.take_core(r);
            assert!(taken.first && taken.count == Some(1), "region {r}");
            let after = all(&p);
            for (k, (a, b)) in before.iter().zip(&after).enumerate() {
                let want = if k == r { a.map(|c| c + 1) } else { *a };
                assert_eq!(*b, want, "region {r} slot {k}");
            }
        }
        let mut p = Progress::default();
        assert_eq!(p.keeper_cores(crate::stage::PROLOGUE), None);
        let taken = p.take_core(crate::stage::PROLOGUE);
        assert!(!taken.first && taken.count.is_none());
        assert_eq!(all(&p), all(&Progress::default()));
    }

    #[test]
    fn notes_are_sorted_and_never_doubled() {
        let mut p = Progress::default();
        p.note_codex(vec!["thorn".into(), "husk".into(), "thorn".into()]);
        p.note_codex(vec!["husk".into()]);
        assert_eq!(p.codex, vec!["husk", "thorn"]);
        p.note_gate("village".into());
        p.note_gate("sanctuary".into());
        p.note_gate("village".into());
        assert_eq!(p.gates, vec!["sanctuary", "village"]);
        p.note_elites(vec!["b".into(), "a".into()]);
        p.note_elites(vec!["a".into()]);
        assert_eq!(p.elites, vec!["a", "b"]);
    }

    /// 주민을 처음 본 판은 한 번만 적힌다(그 뒤의 판에서 다시 봐도 처음 본 판 그대로).
    #[test]
    fn a_resident_keeps_the_run_it_was_first_seen_in() {
        let mut p = Progress::default();
        p.runs = 2;
        p.note_resident_seen("fire");
        p.runs = 5;
        p.note_resident_seen("fire");
        assert_eq!(p.residents_seen, vec![("fire".to_string(), 2)]);
    }

    /// 덧옷: 아무것도 안 걸쳤으면 주운 것을 바로 걸치고, 걸친 게 있으면 그대로 둔다(가진 것에는 든다).
    #[test]
    fn a_found_garment_is_worn_only_when_nothing_is() {
        let cloak = crate::garb::TABLE[0].find;
        let bark = crate::garb::TABLE[1].find;
        let mut p = Progress::default();
        let f = p.note_find(cloak.into());
        assert!(f.put_on && f.garb.is_some());
        assert_eq!(p.garb, f.garb);
        let g = p.note_find(bark.into());
        assert!(!g.put_on && g.garb.is_some());
        assert_eq!(p.garb, f.garb, "the first one stays on");
        let h = p.note_find("sanctuary.lamp.0".into());
        assert_eq!((h.garb, h.put_on), (None, false));
        assert_eq!(p.finds.len(), 3);
    }

    /// 0392 3절 6 · 9절 6: 실을 놓은 끝의 셈은 다른 문지기의 핵과 같다 — 기술 점수 · 이긴 기록 · 핵의 수가 `take_core`와 한 치도
    /// 다르지 않고, 잔불 · 레벨 · 얻은 것은 그대로다. 다른 것은 둘뿐이다: 판이 끝난다(이어 할 자리 없음) · 끝을 본 기록이 선다.
    /// 끝을 본 기록은 이 끝에서만 선다(다른 문지기의 핵을 아무리 쥐어도 서지 않는다).
    #[test]
    fn letting_go_counts_like_any_keeper_and_only_it_marks_the_ending_seen() {
        let last = crate::stage::STAGES.len() - 2;
        assert_eq!(
            crate::stage::STAGES[last].boss.1,
            crate::species::Kind::Holdfast
        );
        let mut base = Progress::default();
        base.embers = 321;
        base.run = Some(crate::save::RunAt {
            stage: last,
            ..Default::default()
        });
        for r in 0..last {
            base.take_core(r);
        }
        assert!(!base.ended, "no other keeper marks the ending");
        let (mut took, mut let_go) = (base.clone(), base.clone());
        let a = took.take_core(last);
        let b = let_go.let_go(last);
        assert_eq!(a, b);
        assert_eq!(took.skill_points(), let_go.skill_points());
        assert!(let_go.skill_points() > base.skill_points());
        assert!(let_go.beaten(last, crate::drops::Gate::Keeper));
        assert_eq!(
            (let_go.embers, let_go.level, let_go.owned.len()),
            (base.embers, base.level, base.owned.len())
        );
        assert!(let_go.ended && let_go.run.is_none());
        // 다른 것은 그 둘뿐이다.
        took.run = None;
        took.ended = true;
        assert!(took == let_go);
        // 두 번째로 놓아도 셈은 상한을 따른다(다른 문지기와 같다).
        for _ in 0..crate::progression::CORE_CAP + 1 {
            let_go.let_go(last);
            took.take_core(last);
        }
        assert_eq!(took.skill_points(), let_go.skill_points());
    }

    /// 핵: 문지기마다 상한까지, 그 뒤로는 수가 없다. 첫 지역만 끝낸 판 수를 센다. "처음"은 그 문지기의 첫 승리.
    #[test]
    fn cores_count_per_warden_up_to_the_cap_and_only_the_first_region_counts_clears() {
        let cap = crate::progression::CORE_CAP;
        let mut p = Progress::default();
        let first = p.take_core(0);
        assert_eq!(
            first,
            CoreTaken {
                count: Some(1),
                first: true
            }
        );
        for _ in 1..cap {
            assert!(!p.take_core(0).first);
        }
        assert_eq!(
            p.take_core(0),
            CoreTaken {
                count: None,
                first: false
            }
        );
        assert_eq!(p.cores, cap);
        assert_eq!(
            p.clears,
            cap + 1,
            "every win in the first region is a clear"
        );
        let bell = p.take_core(1);
        assert_eq!(
            bell,
            CoreTaken {
                count: Some(1),
                first: true
            }
        );
        assert_eq!((p.bell_cores, p.moss_cores, p.overseer_cores), (1, 0, 0));
        assert_eq!(p.clears, cap + 1, "deeper wins are not clears");
        assert!(p.take_core(2).first);
        assert!(p.take_core(3).first);
        assert_eq!((p.moss_cores, p.overseer_cores), (1, 1));
    }
}
