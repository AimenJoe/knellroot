//! 지도의 물길 글자(0390 4절)에서 수문을 세운다 — 규칙은 `world::sluice`, 글자의 그림은 생성기 `tools/maps/thirst.py` 머리말.
//!
//! 물길 하나 = 이어진 칸 한 묶음(네 이웃): 마른 홈 `=` · 물이 나오는 칸 `0`(하나) · 틈의 가시 `z`(없거나 한 묶음). 손잡이 `9`는 가장
//! 가까운 물길의 것이다. 손잡이가 없는 지도의 `=`(정원 — 0185)는 그림일 뿐이다.
use super::{Level, CELL};
use crate::tuning::THORN_H;
use crate::world::sluice::{Gap, Sluice, Sluices};
use crate::world::Aabb;
use macroquad::prelude::*;

/// 마른 물길 · 물이 나오는 칸 · 틈의 가시 · 수문의 손잡이.
pub const CHANNEL_GLYPH: char = '=';
pub const SPOUT_GLYPH: char = '0';
pub const THORN_GLYPH: char = 'z';
pub const POST_GLYPH: char = '9';

/// 이 글자의 칸이 물길의 바닥인가(지형 굽기가 석판 대신 마른 홈을 그린다).
pub fn is_channel(c: char) -> bool {
    matches!(c, CHANNEL_GLYPH | SPOUT_GLYPH | THORN_GLYPH)
}

/// 물길의 칸(x, z)과 물이 나오는 칸에서의 길(m).
type Run = Vec<((usize, usize), f32)>;

/// 지도의 수문들. `seat`는 칸 자리를 땅 높이에 앉힌다. 손잡이가 없으면 빈 것.
pub fn sluices_of(level: &Level, seat: impl Fn(Vec3) -> Vec3) -> Sluices {
    let posts: Vec<Vec3> = level.marks_of(POST_GLYPH).map(&seat).collect();
    if posts.is_empty() {
        return Sluices::default();
    }
    let g = level.ground();
    let cells: Vec<(char, (usize, usize))> = level
        .marks
        .iter()
        .filter(|(c, _)| is_channel(*c))
        .filter_map(|(c, p)| g.cell_of(*p).map(|at| (*c, at)))
        .collect();
    let glyph = |at: (usize, usize)| cells.iter().find(|c| c.1 == at).map(|c| c.0);
    // 물이 나오는 칸마다 물길 하나 — 거기서부터 네 이웃으로 퍼지며 길(m)을 잰다.
    let mut runs: Vec<(Run, Vec<Vec3>)> = Vec::new();
    for &(c, spout) in &cells {
        if c != SPOUT_GLYPH {
            continue;
        }
        let mut seen = vec![(spout, 0.0)];
        let mut k = 0;
        while k < seen.len() {
            let ((x, z), d) = seen[k];
            k += 1;
            let around = [
                (x + 1, z),
                (x.wrapping_sub(1), z),
                (x, z + 1),
                (x, z.wrapping_sub(1)),
            ];
            for n in around {
                if glyph(n).is_some() && !seen.iter().any(|s| s.0 == n) {
                    seen.push((n, d + CELL));
                }
            }
        }
        runs.push((seen, Vec::new()));
    }
    let flat = |a: Vec3, b: Vec3| vec2(a.x - b.x, a.z - b.z).length();
    for p in posts {
        let near = |run: &[((usize, usize), f32)]| {
            run.iter()
                .map(|((x, z), _)| flat(g.center(*x, *z), p))
                .fold(f32::MAX, f32::min)
        };
        if let Some(run) = runs
            .iter_mut()
            .min_by(|a, b| near(&a.0).total_cmp(&near(&b.0)))
        {
            run.1.push(p);
        }
    }
    let list = runs
        .into_iter()
        .map(|(run, posts)| {
            let thorns: Vec<((usize, usize), f32)> = run
                .iter()
                .copied()
                .filter(|(at, _)| glyph(*at) == Some(THORN_GLYPH))
                .collect();
            let gap = (!thorns.is_empty()).then(|| {
                let h = CELL * 0.5;
                let mut lo = Vec3::MAX;
                let mut hi = Vec3::MIN;
                for ((x, z), _) in &thorns {
                    let c = seat(g.center(*x, *z));
                    lo = lo.min(c);
                    hi = hi.max(c);
                }
                // 지나는 쪽 = 틈 밖으로 물길이 이어지는 쪽.
                let along_x = thorns.iter().any(|((x, z), _)| {
                    [(x + 1, *z), (x.wrapping_sub(1), *z)]
                        .iter()
                        .any(|n| matches!(glyph(*n), Some(CHANNEL_GLYPH | SPOUT_GLYPH)))
                });
                Gap {
                    body: Aabb {
                        min: vec3(lo.x - h, lo.y, lo.z - h),
                        max: vec3(hi.x + h, hi.y + THORN_H, hi.z + h),
                    },
                    along_x,
                    far: thorns.iter().map(|t| t.1).fold(f32::MAX, f32::min),
                }
            });
            let bank = bank_of(&g, &run, |at| glyph(at).is_some()).map(|(a, b)| (seat(a), seat(b)));
            let channel = run.iter().map(|((x, z), d)| (z * g.w + x, *d)).collect();
            Sluice {
                bank,
                ..Sluice::new(posts, channel, gap)
            }
        })
        .collect();
    Sluices::new(list)
}

/// 물길의 물가(0390 6절): 홈의 바깥 한 칸을 따라 가장 길게 이어진 곧은 바닥(두 끝 — 칸 가운데). 틈 · 벽 · 다른 홈은 끊는다.
fn bank_of(
    g: &crate::ground::Ground,
    run: &[((usize, usize), f32)],
    wet: impl Fn((usize, usize)) -> bool,
) -> Option<(Vec3, Vec3)> {
    let mine = |x: i32, z: i32| run.iter().any(|r| r.0 == (x as usize, z as usize));
    let dry = |x: i32, z: i32| {
        x >= 0
            && z >= 0
            && (x as usize) < g.w
            && (z as usize) < g.h
            && matches!(g.at(x as usize, z as usize), crate::ground::Cell::Flat(_))
            && !wet((x as usize, z as usize))
    };
    type At = (i32, i32);
    let mut best: Option<(i32, At, At)> = None;
    // 홈의 칸마다 네 옆으로 한 칸 나가 보고, 그 자리에서 홈을 따라(옆의 수직으로) 이어진 물가의 길이를 잰다.
    for &((x, z), _) in run {
        let (x, z) = (x as i32, z as i32);
        for (sx, sz) in [(1_i32, 0_i32), (-1, 0), (0, 1), (0, -1)] {
            let along = (sz.abs(), sx.abs());
            let ok = |n: i32| {
                let (cx, cz) = (x + along.0 * n, z + along.1 * n);
                mine(cx, cz) && dry(cx + sx, cz + sz)
            };
            // 이 구간의 첫 칸에서만 센다.
            if !ok(0) || ok(-1) {
                continue;
            }
            let len = (1..).take_while(|n| ok(*n)).count() as i32;
            if len >= BANK_MIN && best.is_none_or(|b| len > b.0) {
                let a = (x + sx, z + sz);
                best = Some((len, a, (a.0 + along.0 * len, a.1 + along.1 * len)));
            }
        }
    }
    best.map(|(_, a, b)| {
        (
            g.center(a.0 as usize, a.1 as usize),
            g.center(b.0 as usize, b.1 as usize),
        )
    })
}

/// 물가로 치는 가장 짧은 구간(칸의 사이 수).
const BANK_MIN: i32 = 2;

#[cfg(test)]
mod tests {
    use super::super::*;
    use super::*;
    use crate::ground::{Cell, Ground};
    use crate::input::Actions;
    use crate::world::sluice::Thorn;

    fn thirst() -> &'static StageDef {
        STAGES
            .iter()
            .copied()
            .find(|d| d.find_prefix == "thirst")
            .unwrap()
    }

    /// 칸마다 이어진 땅의 번호(걸어서 오가는 묶음) — 벽 · 지금 막는 상자를 피하고, 문은 열린 것으로 친다.
    fn lands(g: &Ground, boxes: &[Aabb]) -> Vec<Option<usize>> {
        let shut = |x: usize, z: usize| {
            let c = g.center(x, z);
            boxes
                .iter()
                .any(|b| (b.min.x..=b.max.x).contains(&c.x) && (b.min.z..=b.max.z).contains(&c.z))
        };
        let free = |x: usize, z: usize| !matches!(g.at(x, z), Cell::Solid) && !shut(x, z);
        let mut out = vec![None; g.w * g.h];
        let mut n = 0;
        for z0 in 0..g.h {
            for x0 in 0..g.w {
                if out[z0 * g.w + x0].is_some() || !free(x0, z0) {
                    continue;
                }
                let mut q = vec![(x0, z0)];
                out[z0 * g.w + x0] = Some(n);
                while let Some((x, z)) = q.pop() {
                    for (nx, nz) in [
                        (x + 1, z),
                        (x.wrapping_sub(1), z),
                        (x, z + 1),
                        (x, z.wrapping_sub(1)),
                    ] {
                        if nx < g.w && nz < g.h && out[nz * g.w + nx].is_none() && free(nx, nz) {
                            out[nz * g.w + nx] = Some(n);
                            q.push((nx, nz));
                        }
                    }
                }
                n += 1;
            }
        }
        out
    }

    /// 0390 4절 ②(굳은 규칙): 어느 수문이 열린 상태든(없음 포함) · 어디에 서 있든, 걸어 닿는 손잡이만 당겨 도착 · 화로 셋 · 문 장치 ·
    /// 문지기 · 상자 · 숨은 물건 · 새긴 돌 · 필드 보스 터까지 모두 오갈 수 있다. 처음 상태에서 아무것도 당기지 않으면 문지기에
    /// 닿지 않는다(가시가 정말 길을 막는다).
    #[test]
    fn no_order_of_sluices_ever_traps_the_wanderer() {
        let (run, w) = StageRun::start(thirst());
        let lv = &run.level;
        let g = lv.ground();
        let n = w.sluices.list.len();
        assert!(n >= 6, "{n} sluices");
        let cell = |p: Vec3| {
            let (x, z) = g.cell_of(p).unwrap();
            z * g.w + x
        };
        let mut anchors = vec![("start", lv.player_start)];
        for (name, c) in [
            ("rest", 'R'),
            ("lever", LEVER_GLYPH),
            ("keeper", 'W'),
            ("chest", 'C'),
            ("stone", 'N'),
            ("shard", 'K'),
            ("whetstone", 'O'),
            ("sip", 'H'),
            ("field", FIELD_GLYPH), // 0390 9절 5부터
        ] {
            anchors.extend(lv.marks_of(c).map(|p| (name, p)));
        }
        // 상태 0 = 모두 닫힘, k = 수문 k-1이 열림.
        let land: Vec<Vec<Option<usize>>> = (0..=n)
            .map(|k| {
                let mut s = w.sluices.clone();
                s.settle(k.checked_sub(1));
                lands(&g, &s.blocking())
            })
            .collect();
        assert_ne!(
            land[0][cell(anchors[0].1)],
            land[0][cell(lv.marks_of('W').next().unwrap())],
            "the thorns cut the way at first"
        );
        for k in 0..=n {
            for (from, a) in &anchors {
                let mut seen = vec![(k, land[k][cell(*a)].expect("on the floor"))];
                let mut i = 0;
                while i < seen.len() {
                    let (s, here) = seen[i];
                    i += 1;
                    for (j, one) in w.sluices.list.iter().enumerate() {
                        for post in &one.posts {
                            if s != j + 1 && land[s][cell(*post)] == Some(here) {
                                let next = (j + 1, land[j + 1][cell(*post)].unwrap());
                                if !seen.contains(&next) {
                                    seen.push(next);
                                }
                            }
                        }
                    }
                }
                for (to, b) in &anchors {
                    assert!(
                        seen.iter().any(|(s, l)| land[*s][cell(*b)] == Some(*l)),
                        "open {k}: {from} {a:?} cannot reach {to} {b:?}"
                    );
                }
            }
        }
    }

    fn below() -> &'static StageDef {
        STAGES
            .iter()
            .copied()
            .find(|d| d.find_prefix == "below")
            .unwrap()
    }

    /// 0392 4절(갇힘 시험): 뿌리 아래의 "하나를 살리면"은 두 상태가 함께 길을 정한다 — 다리가 어느 자리에 누웠나(매듭) × 어느 수문이
    /// 열렸나(없음 포함). **모든 짝**에서, 그 상태의 어느 땅에 서 있든, 걸어 닿는 손잡이를 당기고 손이 닿는 매듭을 끊는 것만으로 도착 ·
    /// 화로 셋 · 문 장치 · 문지기 · 상자 · 숨은 물건까지 모두 오갈 수 있다. (멀리서 쏘아 끊은 매듭 · 무엇이든 한 차례는 "모든 짝 ×
    /// 모든 땅"에서 시작해 보는 것으로 덮는다.) 처음 상태에서 아무것도 하지 않으면 문지기에 닿지 않는다(가시가 정말 길을 막는다).
    #[test]
    fn no_bridge_and_sluice_together_ever_trap_the_wanderer() {
        let (run, w) = StageRun::start(below());
        let lv = &run.level;
        let g = lv.ground();
        let (nb, ns) = (w.seam.bridges.len(), w.sluices.list.len());
        assert!(nb >= 1 && ns >= 3, "bridges {nb}, sluices {ns}");
        assert!(
            w.seam.walls.is_empty(),
            "no thread walls here — add them to the states if any"
        );
        let cell = |p: Vec3| {
            let (x, z) = g.cell_of(p).unwrap();
            z * g.w + x
        };
        let mut anchors = vec![("start", lv.player_start)];
        for (name, c) in [
            ("rest", 'R'),
            ("lever", LEVER_GLYPH),
            ("keeper", 'W'),
            ("chest", 'C'),
            ("shard", 'K'),
            ("whetstone", 'O'),
            ("sip", 'H'),
        ] {
            anchors.extend(lv.marks_of(c).map(|p| (name, p)));
        }
        assert_eq!(
            anchors.len(),
            10,
            "start, three rests, lever, keeper, chest, three finds"
        );
        // 상태 = (다리마다 누운 자리의 비트, 열린 수문 — 0 = 모두 닫힘, k = 수문 k-1).
        let states: Vec<(u32, usize)> = (0..1u32 << nb)
            .flat_map(|at| (0..=ns).map(move |k| (at, k)))
            .collect();
        let index = |at: u32, k: usize| at as usize * (ns + 1) + k;
        let land: Vec<Vec<Option<usize>>> = states
            .iter()
            .map(|&(at, k)| {
                let mut seam = w.seam.clone();
                for i in 0..nb {
                    seam.laid(i, ((at >> i) & 1) as usize);
                }
                let mut sl = w.sluices.clone();
                sl.settle(k.checked_sub(1));
                let mut boxes = seam.blocking();
                boxes.extend(sl.blocking());
                lands(&g, &boxes)
            })
            .collect();
        // 처음 상태(지도 그대로 · 수문은 모두 닫힘)에서는 길이 끊겨 있다.
        let first = {
            let at = (0..nb).fold(0u32, |m, i| m | ((w.seam.bridges[i].at as u32) << i));
            index(at, 0)
        };
        assert_ne!(
            land[first][cell(anchors[0].1)],
            land[first][cell(lv.marks_of('W').next().unwrap())],
            "the thorns cut the way at first"
        );
        // 땅 `l`(상태 `s`)에서 한 번의 손으로 갈 수 있는 (상태, 땅)들.
        let moves = |s: usize, l: usize| -> Vec<(usize, usize)> {
            let (at, k) = states[s];
            let mut out = Vec::new();
            for (j, one) in w.sluices.list.iter().enumerate() {
                for post in &one.posts {
                    if k != j + 1 && land[s][cell(*post)] == Some(l) {
                        let to = index(at, j + 1);
                        out.push((to, land[to][cell(*post)].unwrap()));
                    }
                }
            }
            for (i, b) in w.seam.bridges.iter().enumerate() {
                let knot = b.spots[((at >> i) & 1) as usize].knot.at;
                let to = index(at ^ (1 << i), k);
                // 매듭에 손이 닿는 자리(한 칸 안)에 선 채 끊는다 — 그 자리는 다리가 옮겨 가도 그대로 땅이다.
                for z in 0..g.h {
                    for x in 0..g.w {
                        let c = g.center(x, z);
                        if land[s][z * g.w + x] == Some(l)
                            && vec2(c.x - knot.x, c.z - knot.z).length() <= CELL + 1e-3
                        {
                            if let Some(next) = land[to][z * g.w + x] {
                                out.push((to, next));
                            }
                        }
                    }
                }
            }
            out
        };
        let mut starts = 0;
        for s in 0..states.len() {
            let mut here: Vec<usize> = land[s].iter().flatten().copied().collect();
            here.sort_unstable();
            here.dedup();
            for l in here {
                starts += 1;
                let mut seen = vec![(s, l)];
                let mut i = 0;
                while i < seen.len() {
                    let (s1, l1) = seen[i];
                    i += 1;
                    for next in moves(s1, l1) {
                        if !seen.contains(&next) {
                            seen.push(next);
                        }
                    }
                }
                for (to, b) in &anchors {
                    assert!(
                        seen.iter().any(|(s2, l2)| land[*s2][cell(*b)] == Some(*l2)),
                        "bridges {:b}, open {}: land {l} cannot reach {to} {b:?}",
                        states[s].0,
                        states[s].1
                    );
                }
            }
        }
        // 짝마다 땅이 여럿이다(시험이 한 덩어리 땅만 보고 지나가지 않았다): 상태 여덟 × 땅 둘 넘게.
        assert!(
            starts >= states.len() * 2,
            "{starts} starts over {} states",
            states.len()
        );
    }

    /// 0390 4절: 손잡이는 틈의 양쪽에 하나씩이고 둘 다 제 틈 바로 앞(물길 곁)에 있다. 문지기 싸움터의 둘은 틈이 없다. 물이 틈에 닿기까지는
    /// 짧고(2초 안), 물길끼리는 닿지 않는다. 다른 지역에는 수문이 없다(정원의 마른 물길은 그림일 뿐이다) — 뿌리 아래만 예외다
    /// (0392 4절 — 지나온 장치가 되돌아온다: 같은 규칙을 그대로 지킨다, 싸움터에는 물길이 없다).
    #[test]
    fn every_gap_has_a_handle_on_each_side_and_only_the_thirsty_roots_have_sluices() {
        for def in STAGES {
            let (run, w) = StageRun::start(def);
            if !["thirst", "below"].contains(&def.find_prefix) {
                assert!(w.sluices.is_empty(), "{}", def.find_prefix);
                continue;
            }
            let last = def.zones.len() - 1;
            let mut cells: Vec<usize> = Vec::new();
            for (i, s) in w.sluices.list.iter().enumerate() {
                cells.extend(s.channel.iter().map(|c| c.0));
                let Some(g) = s.gap else {
                    assert_eq!(s.posts.len(), 1, "sluice {i}");
                    assert_eq!(run.zone_at(s.posts[0]), last, "only the arena has no gap");
                    continue;
                };
                assert_eq!(s.posts.len(), 2, "sluice {i}");
                let along = |p: Vec3| if g.along_x { p.x } else { p.z };
                let mid = along(g.mid());
                let (a, b) = (along(s.posts[0]), along(s.posts[1]));
                assert!((a - mid) * (b - mid) < 0.0, "sluice {i}: one on each side");
                for p in &s.posts {
                    assert!(p.distance(g.mid()) < 10.0, "sluice {i}: {p:?} by its gap");
                    assert!(!g.holds(*p, 0.5));
                }
                assert!(g.far / crate::tuning::SLUICE_FLOW < 2.0, "sluice {i}");
                // 틈의 두 끝은 걷는 바닥이다(가시가 밀어 놓는 자리).
                let r = crate::tuning::PLAYER_RADIUS;
                for d in [-1.0, 1.0] {
                    let p = if g.along_x {
                        g.mid() + vec3(d, 0.0, 0.0)
                    } else {
                        g.mid() + vec3(0.0, 0.0, d)
                    };
                    assert!(run.level.on_floor(g.nearest_end(p, r)));
                }
            }
            let all = cells.len();
            cells.sort_unstable();
            cells.dedup();
            assert_eq!(all, cells.len(), "channels never touch");
        }
    }

    fn step(run: &mut StageRun, w: &mut World, a: Actions) {
        w.step(&a, &crate::tuning::Tuning::default());
        run.tick(w, crate::tuning::TICK_DT);
    }

    /// 스테이지의 손잡이: 곁에 서면 "당기기"고 점프 버튼이 당긴다. 열린 뒤에는 양쪽 손잡이 모두 할 일이 없다 — 안내가 없고 점프는
    /// 점프다(시험장과 같은 규칙, 0390 4절).
    #[test]
    fn the_first_handle_opens_the_way_and_then_offers_nothing() {
        let (mut run, mut w) = StageRun::start(thirst());
        w.enemies.clear();
        run.boss = None;
        // 가장 남쪽의 틈(기)과 남쪽 손잡이.
        let i = (0..w.sluices.list.len())
            .filter(|&i| w.sluices.list[i].gap.is_some())
            .max_by(|&a, &b| {
                let z = |i: usize| w.sluices.list[i].gap.unwrap().mid().z;
                z(a).total_cmp(&z(b))
            })
            .unwrap();
        let mut posts = w.sluices.list[i].posts.clone();
        posts.sort_by(|a, b| b.z.total_cmp(&a.z));
        w.player.pos = posts[0];
        step(&mut run, &mut w, Actions::default());
        assert_eq!(run.near(), Some(Near::Pull));
        let jump = Actions {
            jump: true,
            ..Actions::default()
        };
        step(&mut run, &mut w, jump);
        assert_eq!(w.sluices.open, Some(i));
        assert_eq!(w.player.air, 0.0, "the button pulled");
        for _ in 0..120 {
            step(&mut run, &mut w, Actions::default());
        }
        assert_eq!(w.sluices.list[i].thorn, Thorn::Down);
        for p in posts {
            w.player.pos = p;
            step(&mut run, &mut w, Actions::default());
            step(&mut run, &mut w, Actions::default());
            assert_eq!(run.near(), None);
            step(&mut run, &mut w, jump);
            step(&mut run, &mut w, Actions::default());
            assert!(w.player.air > 0.0, "the button jumps");
            for _ in 0..90 {
                step(&mut run, &mut w, Actions::default());
            }
        }
    }

    /// 0390 4절: 수문의 상태는 화로에서 쉬어도 쓰러져도 그대로다 — 판을 새로 세울 때만 처음으로.
    #[test]
    fn resting_leaves_the_sluices_as_they_were() {
        let (mut run, mut w) = StageRun::start(thirst());
        assert_eq!(w.sluices.open, None);
        let i = 2;
        w.pull_sluice(i);
        for _ in 0..180 {
            w.step(&Actions::default(), &crate::tuning::Tuning::default());
        }
        let before = w.sluices.clone();
        let rest = run.rests[0];
        w.player.pos = rest + vec3(0.0, 0.0, 1.0);
        w.enemies.clear();
        run.boss = None;
        for _ in 0..3 {
            step(&mut run, &mut w, Actions::default());
        }
        step(
            &mut run,
            &mut w,
            Actions {
                interact: true,
                ..Actions::default()
            },
        );
        for _ in 0..240 {
            step(&mut run, &mut w, Actions::default());
        }
        assert!(run.rest_at.is_some(), "rested");
        assert_eq!(w.sluices, before);
    }

    /// 0390 7절: 우물지기는 싸움터의 두 물길에는 — 어느 쪽이든 — 가서 양동이를 채우고, 문 밖의 물이 흘러도 우물을 지킨다. 우물은
    /// 싸움터에 하나 서 있다.
    #[test]
    fn the_wellkeeper_draws_from_both_arena_channels_and_from_no_other() {
        use crate::enemy::{EState, Pail};
        let t = crate::tuning::Tuning::default();
        let (_, w) = StageRun::start(thirst());
        let n = w.sluices.list.len();
        let mut drawn = Vec::new();
        for i in 0..n {
            let (_, mut w) = StageRun::start(thirst());
            let k = w.enemies.iter().position(|e| e.draws_water()).unwrap();
            assert!(w.well.is_some_and(|at| at.distance(w.enemies[k].pos) < 4.0));
            let at = w.enemies[k].pos + vec3(0.0, 0.0, 5.0);
            w.enemies[k].state = EState::Chase;
            w.sluices.settle(Some(i));
            w.sync_sluices();
            for _ in 0..(11.0 / crate::tuning::TICK_DT) as usize {
                w.player.pos = at;
                w.player.hp = w.player.max_hp;
                w.step(&Actions::default(), &t);
                if w.enemies[k].bucket.as_ref().unwrap().pail == Pail::Water {
                    drawn.push(i);
                    break;
                }
            }
        }
        let arena: Vec<usize> = (0..n)
            .filter(|&i| w.sluices.list[i].gap.is_none())
            .collect();
        assert_eq!(arena.len(), 2);
        assert_eq!(drawn, arena);
        // 손잡이는 물길의 안쪽 끝 — 멀면 오가는 손해가 숙임의 이득보다 커 물을 여는 쪽이 진다(PR #119 QA).
        let lip = w.enemies.iter().find(|e| e.draws_water()).unwrap().pos;
        for &i in &arena {
            for q in &w.sluices.list[i].posts {
                assert!(vec2(q.x - lip.x, q.z - lip.z).length() < 15.0, "{q:?}");
            }
        }
    }

    /// 0390 6절(승 — 갈라진 물길): 두 물길 사이의 뿌리벌레는 물을 연 쪽으로 몰린다 — 어느 쪽을 열어도.
    #[test]
    fn the_grubs_between_the_two_channels_gather_where_the_water_runs() {
        let t = crate::tuning::Tuning::default();
        for west in [true, false] {
            let (mut run, mut w) = StageRun::start(thirst());
            let i = w
                .sluices
                .list
                .iter()
                .position(|s| {
                    // 승의 두 물길: 가로벽 남쪽 손잡이가 방(남북 44 ~ 54줄)에 있는 것 가운데 서쪽 · 동쪽.
                    let g = w.ground.as_ref().unwrap();
                    s.posts.iter().any(|p| {
                        g.cell_of(*p)
                            .is_some_and(|c| c.1 == 45 && (c.0 < 25) == west)
                    })
                })
                .unwrap();
            let grubs: Vec<usize> = (0..w.enemies.len())
                .filter(|&k| {
                    let c = w
                        .ground
                        .as_ref()
                        .unwrap()
                        .cell_of(w.enemies[k].pos)
                        .unwrap();
                    w.enemies[k].thirsty()
                        && (21..30).contains(&c.0)
                        && (44..54).contains(&c.1)
                        && !run
                            .horde_at
                            .iter()
                            .any(|h| h.distance(w.enemies[k].pos) < 0.1)
                })
                .collect();
            assert_eq!(grubs.len(), 3);
            w.pull_sluice(i);
            for _ in 0..(12.0 / crate::tuning::TICK_DT) as usize {
                w.step(&Actions::default(), &t);
                run.tick(&mut w, crate::tuning::TICK_DT);
            }
            let water = &w.sluices.list[i].channel;
            for k in grubs {
                let en = &w.enemies[k];
                let near = water
                    .iter()
                    .map(|&(c, _)| {
                        let g = w.ground.as_ref().unwrap();
                        g.center(c % g.w, c / g.w).distance(en.pos)
                    })
                    .fold(f32::MAX, f32::min);
                assert!(en.sated() && near < 2.5, "west {west}: {k} at {near} m");
            }
        }
    }

    /// 물 나르는 작은 것(0390 6절): 물이 끝까지 닿아야 물가로 나오고, 다른 수문을 열어 마르면 다시 들어간다 — 제 물길의 것만.
    #[test]
    fn the_water_bearer_walks_the_bank_only_while_its_own_channel_runs() {
        use crate::enemy::Strand;
        use crate::species::Kind;
        let (_, mut w) = StageRun::start(thirst());
        let bearers: Vec<(usize, usize)> = w
            .enemies
            .iter()
            .enumerate()
            .filter(|(_, e)| e.kind == Kind::WaterBearer)
            .map(|(i, e)| match e.perch.expect("seated").on {
                Strand::Channel(k) => (i, k),
                other => panic!("{other:?}"),
            })
            .collect();
        assert_eq!(bearers.len(), 3);
        let t = crate::tuning::Tuning::default();
        let out = |w: &World, i: usize| w.enemies[i].perch.unwrap().up == 0.0;
        let run = |w: &mut World| {
            for _ in 0..60 * 6 {
                w.step(&Actions::default(), &t);
            }
        };
        run(&mut w);
        assert!(bearers.iter().all(|b| !out(&w, b.0)), "dry: all hidden");
        for &(i, k) in &bearers {
            w.pull_sluice(k);
            run(&mut w);
            for &(j, _) in &bearers {
                assert_eq!(out(&w, j), i == j, "channel {k} runs");
            }
            // 물가의 바닥 위 — 홈에도 벽에도 있지 않다.
            let en = &w.enemies[i];
            let (a, b) = w.sluices.list[k].bank.unwrap();
            let at = en.perch.unwrap().s;
            assert!(en.pos.distance(a.lerp(b, at)) < 0.01);
            assert!(a.distance(b) >= 2.0 * CELL);
            assert!(en.harmless() && !en.aloft());
        }
    }

    /// 몸의 반응(0390 8절): 이 판에 처음 물이 흐를 때 가만히 서 있으면 한 번 — 걷는 중이면 미뤄지고, 두 번째 물에는 없다.
    #[test]
    fn the_first_water_is_watched_once_a_run_and_only_while_standing() {
        let t = crate::tuning::Tuning::default();
        let (mut run, mut w) = StageRun::start(thirst());
        let mut seen = |w: &mut World, walk: bool| {
            let mut a = Actions::default();
            if walk {
                a.move_dir = vec2(1.0, 0.0);
            }
            let mut n = 0;
            for _ in 0..30 {
                w.step(&a, &t);
                run.tick(w, crate::tuning::TICK_DT);
                n += run.take_watch() as u32;
            }
            n
        };
        assert_eq!(seen(&mut w, false), 0, "아직 물이 없다");
        w.pull_sluice(0);
        assert_eq!(seen(&mut w, true), 0, "걷는 동안은 보지 않는다");
        w.pull_sluice(1);
        assert_eq!(seen(&mut w, false), 1);
        w.pull_sluice(2);
        assert_eq!(seen(&mut w, false), 0, "한 판에 한 번");
        assert!(w.water_front().is_some());
        assert!(w.nearest_water(w.water_front().unwrap()).unwrap() < 0.01);
    }

    /// 0390 7절 끝: 우물지기가 어디서 쓰러지든 핵은 우물가에 서고, 걸어가 거둘 수 있다.
    #[test]
    fn the_core_stands_by_the_well_wherever_the_keeper_falls() {
        let (_, w) = StageRun::start(thirst());
        let at = w.well.unwrap();
        for from in [
            vec3(0.0, 0.0, 9.0),
            vec3(-7.0, 0.0, 2.0),
            vec3(3.0, 0.0, -5.0),
        ] {
            let c = w.well_side(at + from).unwrap();
            assert!((c.distance(at) - crate::tuning::WELL_SIDE).abs() < 1e-3);
            assert!((c - at).dot(from) > 0.0, "쓰러진 쪽의 우물가");
            let g = w.ground.as_ref().unwrap();
            let (x, z) = g.cell_of(c).unwrap();
            assert!(matches!(g.at(x, z), crate::ground::Cell::Flat(_)));
            let r = crate::tuning::PLAYER_RADIUS;
            assert!(
                w.well_body().is_some_and(|b| c.x + r < b.min.x
                    || c.x - r > b.max.x
                    || c.z + r < b.min.z
                    || c.z - r > b.max.z),
                "우물에 묻히지 않는다"
            );
        }
        // 우물이 없는 지역의 핵은 쓰러진 자리 그대로.
        assert_eq!(World::new("test", 10.0).well_side(Vec3::ZERO), None);
    }
}
