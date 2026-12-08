//! 깬 지역 건너뛰기(0342 — 0314 7의 규칙): 내려가는 길에서 고를 수 있는 곳과, 건너뛴 지역을 비켜 가는 오르내림.
//! 기록("이 지역의 문지기를 이긴 적 있나")과 판의 수(지금 지역 · 건너뛴 지역의 비트)만 받는 순수한 규칙이다 —
//! 창(`app/way.rs`)과 전환(`app/play.rs`)이 이것을 읽는다.

/// 지역 `stage`에서 내려갈 수 있는 곳(얕은 것부터). 바로 아래 지역은 늘 든다. 그 아래는 **건너뛰는 지역도 닿는 지역도
/// 문지기를 이긴 적 있을 때**만 — 처음 가는 지역은 건너뛰지도, 건너뛰어 닿지도 못한다.
pub fn ways(stage: usize, regions: usize, beaten: impl Fn(usize) -> bool) -> Vec<usize> {
    let mut v = Vec::new();
    for d in stage + 1..regions {
        if d > stage + 1 && !(beaten(d - 1) && beaten(d)) {
            break;
        }
        v.push(d);
    }
    v
}

/// `from`에서 `to`로 내려갈 때 건너뛰는 지역의 비트(사이의 것만 — 두 끝은 아니다).
pub fn between(from: usize, to: usize) -> u32 {
    (from + 1..to).fold(0, |m, r| m | 1 << r)
}

fn open(skipped: u32, r: usize) -> bool {
    skipped >> r & 1 == 0
}

/// 이 판에 건너뛴 지역을 비켜 내려가면 닿는 곳(없으면 맨 아래 지역이다).
pub fn next_down(stage: usize, regions: usize, skipped: u32) -> Option<usize> {
    (stage + 1..regions).find(|&r| open(skipped, r))
}

/// 이 판에 건너뛴 지역을 비켜 올라가면 닿는 곳(없으면 맨 위 지역이다).
pub fn next_up(stage: usize, skipped: u32) -> Option<usize> {
    (0..stage).rev().find(|&r| open(skipped, r))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 처음 가는 길에는 고를 것이 없다: 이긴 적이 없으면 바로 아래 지역 하나뿐이고, 맨 아래 지역에서는 갈 곳이 없다.
    #[test]
    fn a_first_journey_only_ever_has_the_next_region() {
        for s in 0..3 {
            assert_eq!(ways(s, 4, |_| false), vec![s + 1]);
        }
        assert!(ways(3, 4, |_| true).is_empty());
        // 지금 선 지역을 이겼다는 것만으로는 아래가 열리지 않는다.
        assert_eq!(ways(0, 4, |r| r == 0), vec![1]);
    }

    /// 이긴 적 있는 지역은 건너뛸 수 있고, 닿는 곳도 이긴 적 있는 지역까지다 — 처음 가는 지역 앞에서 멈춘다.
    #[test]
    fn beaten_regions_can_be_skipped_up_to_the_last_beaten_one() {
        // 0 · 1 · 2를 이겼고 3은 처음: 1(다음) · 2(1을 건너뛴다)까지 — 3은 2를 거쳐서 간다.
        assert_eq!(ways(0, 4, |r| r <= 2), vec![1, 2]);
        // 다 이겼다: 어디든.
        assert_eq!(ways(0, 4, |_| true), vec![1, 2, 3]);
        assert_eq!(ways(1, 4, |_| true), vec![2, 3]);
        // 사이에 못 이긴 지역이 끼면 그 너머는 닫힌다(옛 기록 · 개발 판의 구멍).
        assert_eq!(ways(0, 4, |r| r != 2), vec![1]);
        assert_eq!(ways(0, 9, |r| r != 5), vec![1, 2, 3, 4]);
    }

    /// 건너뛴 지역은 그 판 내내 길에서 빠진다: 오르는 길도 내려가는 길도 그 위 · 아래의 열린 지역으로 잇는다.
    #[test]
    fn skipped_regions_drop_out_of_the_road_both_ways() {
        let skipped = between(0, 3);
        assert_eq!(skipped, 0b110);
        assert_eq!(between(1, 2), 0, "the next region skips nothing");
        assert_eq!(next_up(3, skipped), Some(0));
        assert_eq!(next_down(0, 4, skipped), Some(3));
        // 건너뛴 것이 없으면 옛 길 그대로(0118).
        assert_eq!(next_up(2, 0), Some(1));
        assert_eq!(next_down(2, 4, 0), Some(3));
        assert_eq!(next_up(0, 0), None);
        assert_eq!(next_down(3, 4, 0), None);
        // 아래가 다 건너뛴 지역이면 갈 곳이 없다(생기지 않는 꼴이지만 터지지 않는다).
        assert_eq!(next_down(2, 4, 0b1000), None);
    }
}
