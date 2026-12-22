//! 목마른 뿌리의 물길 시험장(0390 9절 1): 마당만 세운다 — 규칙은 월드(`world::sluice`)의 것이다. 두 수문 사이를 오가도 돌아오는
//! 길은 막히지 않는다.
use super::*;
use crate::ground::{Cell, Ground};
use crate::world::sluice::{Gap, Sluice, Sluices};

const WIDTH: usize = 15;
const POSTS: [Vec3; 2] = [vec3(-4., 0., 2.), vec3(4., 0., 2.)];

pub(super) fn build() -> World {
    let mut w = World::new("thirsty roots", 14.);
    w.ground = Some(Ground::new(
        WIDTH,
        WIDTH,
        2.,
        vec![Cell::Flat(0.); WIDTH * WIDTH],
    ));
    // 가로벽에 폭 2 m의 틈이 둘이다 — 틈마다 물길 하나가 지난다.
    for (left, right) in [(-16., -5.), (-3., 3.), (5., 16.)] {
        w.obstacles.push(Aabb {
            min: vec3(left, 0., -5.),
            max: vec3(right, 2., -3.),
        });
    }
    w.sluices = Sluices::new(
        POSTS
            .iter()
            .map(|p| {
                let x = ((WIDTH / 2) as i32 + (p.x / 2.) as i32) as usize;
                // 물은 북쪽 끝에서 손잡이 쪽으로 흐른다 — 틈은 그 길의 가운데(5줄).
                let channel = (2..=7)
                    .map(|z| (z * WIDTH + x, (z - 2) as f32 * 2.))
                    .collect();
                let gap = Gap {
                    body: pillar(p.x, -4., 2., crate::tuning::THORN_H),
                    along_x: false,
                    far: 6.,
                };
                Sluice::new(vec![*p, vec3(p.x, 0., -8.)], channel, Some(gap))
            })
            .collect(),
    );
    w.sluices.alone = true;
    w.sync_sluices();
    w
}

/// 목마른 뿌리의 잡몹 둘(0390 6절): 같은 마당의 남쪽(손잡이 쪽)에 먼지 잔재 하나와 뿌리벌레 셋 — 물길을 열면 벌레가 물로 간다.
pub(super) fn mobs() -> World {
    use crate::species::Kind;
    let mut w = build();
    w.spawn(Kind::DustHusk, vec3(0., 0., -1.5));
    for x in [-7., 6., 8.] {
        w.spawn(Kind::Grub, vec3(x, 0., 7.));
    }
    w
}

/// 마른 우물지기(0390 7절)의 마당: 가운데 우물, 동 · 서에 틈 없는 물길 하나씩 — 본 지도 결의 꼴을 줄인 것.
pub(crate) fn keeper() -> World {
    const W: usize = 27;
    const MID: usize = W / 2;
    let mut w = World::new("thirsty roots", 25.);
    w.ground = Some(Ground::new(W, W, 2., vec![Cell::Flat(0.); W * W]));
    w.sluices = Sluices::new(
        [-1i32, 1]
            .iter()
            .map(|&side| {
                // 벽 쪽 끝에서 안쪽으로 다섯 칸, 우물과 같은 줄(z = -4).
                let channel = (0..5usize)
                    .map(|k| {
                        let x = (MID as i32 + side * (11 - k as i32)) as usize;
                        ((MID - 2) * W + x, k as f32 * 2.)
                    })
                    .collect();
                Sluice::new(vec![vec3(side as f32 * 16., 0., 0.)], channel, None)
            })
            .collect(),
    );
    w.sluices.alone = true;
    w.sync_sluices();
    w.spawn(crate::species::Kind::Wellkeeper, KEEPER_LIP);
    w
}

/// 우물지기가 처음 서는 자리(우물은 그 북쪽).
pub(crate) const KEEPER_LIP: Vec3 = vec3(0., 0., -4.);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::enemy::EState;
    use crate::input::Actions;
    use crate::tuning::{Tuning, SLUICE_REACH, THORN_PRICK, THORN_TELE};
    use crate::world::sluice::Thorn;
    use crate::world::Event;

    fn run(w: &mut World, secs: f32) -> Vec<Event> {
        let t = Tuning::default();
        let n = (secs * 60.).round() as usize;
        (0..n)
            .flat_map(|_| w.step(&Actions::default(), &t))
            .collect()
    }

    fn barred(w: &World, i: usize) -> bool {
        let x = POSTS[i].x;
        w.obstacles
            .iter()
            .any(|b| b.min.x < x && b.max.x > x && b.min.z < -4. && b.max.z > -4.)
    }

    /// 0390 4절: 당기면 물이 흘러가 틈에 닿은 때 가시가 물러난다. 다른 것을 열면 앞 물길은 바로 마르고, 예고 뒤 가시가 돌아온다.
    #[test]
    fn water_reaches_the_gap_then_the_old_thorns_return_after_a_warning() {
        let mut w = build();
        assert_eq!(w.obstacles.len(), 5);
        w.pull_sluice(0);
        assert!(barred(&w, 0), "the water has not reached the gap yet");
        let ev = run(&mut w, 1.0);
        assert!(ev.iter().any(|e| matches!(e, Event::SluicePull { .. })));
        assert!(ev.iter().any(|e| matches!(e, Event::ThornFold { .. })));
        assert!(!barred(&w, 0) && barred(&w, 1));
        assert_eq!(wet(&w), 6);

        w.pull_sluice(1);
        assert_eq!(wet(&w), 1, "the first channel dries, the second starts");
        assert!(matches!(w.sluices.list[0].thorn, Thorn::Tell(_)));
        let ev = run(&mut w, THORN_TELE - 0.1);
        assert!(ev.iter().any(|e| matches!(e, Event::ThornTell { .. })));
        assert!(!barred(&w, 0), "the way stays open through the warning");
        let ev = run(&mut w, 0.2);
        assert!(ev.iter().any(|e| matches!(e, Event::ThornRise { .. })));
        assert!(barred(&w, 0) && !barred(&w, 1));
    }

    fn wet(w: &World) -> usize {
        let g = w.ground.as_ref().unwrap();
        g.wet.iter().filter(|v| **v).count()
    }

    /// 예고 동안 다시 당기면 가시는 그만둔다. 두 수문을 빠르게 오가도 열린 것은 많아야 하나.
    #[test]
    fn pulling_back_during_the_warning_calls_the_thorns_off() {
        let mut w = build();
        w.pull_sluice(0);
        run(&mut w, 1.0);
        w.pull_sluice(1);
        run(&mut w, 0.3);
        w.pull_sluice(0);
        assert_eq!(w.sluices.list[0].thorn, Thorn::Down);
        let ev = run(&mut w, 2.0);
        assert!(!ev.iter().any(|e| matches!(e, Event::ThornRise { .. })));
        assert!(!barred(&w, 0) && barred(&w, 1));
        assert_eq!(
            w.sluices.list.iter().filter(|s| s.front.is_some()).count(),
            1
        );
    }

    /// 0390 10절 2: 솟는 가시는 틈의 방랑자를 다치지 않게 가까운 끝으로 비켜 세우고, 적은 찌르고 휘청이게 하고 역시 민다. 쓰러뜨리지는
    /// 않고, 필드 보스는 아무 일도 없다.
    #[test]
    fn rising_thorns_set_the_wanderer_aside_and_prick_the_foes() {
        for (z, out) in [(-3.6, -3.), (-4.4, -5.)] {
            let mut w = build();
            w.sluices.settle(Some(0));
            w.sync_sluices();
            let foe = w.spawn(crate::species::Kind::Husk, vec3(POSTS[0].x, 0., z));
            w.enemies[foe].state = EState::Dormant;
            let hp = w.enemies[foe].hp;
            w.player.pos = vec3(POSTS[0].x + 0.3, 0., z);
            let mine = w.player.hp;
            w.pull_sluice(1);
            // 몸끼리 밀어 틈 밖으로 나가지 않게 솟기 직전에 자리를 다시 놓는다.
            run(&mut w, THORN_TELE - 0.05);
            w.player.pos = vec3(POSTS[0].x + 0.3, 0., z);
            w.enemies[foe].pos = vec3(POSTS[0].x - 0.3, 0., z);
            let ev = run(&mut w, 0.1);
            assert!(ev.iter().any(|e| matches!(e, Event::ThornRise { .. })));
            let past = |p: Vec3| if out > -4. { p.z > out } else { p.z < out };
            assert!(past(w.player.pos), "{:?}", w.player.pos);
            assert_eq!(w.player.hp, mine);
            assert!(past(w.enemies[foe].pos), "{:?}", w.enemies[foe].pos);
            assert_eq!(w.enemies[foe].hp, (hp - THORN_PRICK).max(1));
        }
    }

    /// 타이머가 없다(0316 3): 아무리 기다려도 열린 것은 열린 채다.
    #[test]
    fn jump_by_a_post_opens_it_and_water_stays_until_switched() {
        let mut w = build();
        let tuning = Tuning::default();
        for i in [1, 0] {
            w.player.pos = POSTS[i];
            w.step(
                &Actions {
                    jump: true,
                    ..Default::default()
                },
                &tuning,
            );
            assert!(w.interact);
            run(&mut w, 2.0);
            let before = w.sluices.clone();
            run(&mut w, 20.0);
            assert_eq!(w.sluices.open, Some(i));
            assert_eq!(w.sluices, before);
        }
    }

    /// 손잡이는 "당기기"다(쉬기가 아니다). 이미 열린 수문의 손잡이는 어느 쪽이든 할 일이 없다 — 안내가 없고 점프는 점프다.
    #[test]
    fn a_post_offers_a_pull_and_an_open_one_offers_nothing() {
        use crate::{hud::near_button, stage::Near};
        let mut w = build();
        let tuning = Tuning::default();
        w.step(&Actions::default(), &tuning);
        assert_eq!(
            Near::without_stage(&w),
            None,
            "the start is away from both posts"
        );
        for i in 0..2 {
            for post in w.sluices.list[i].posts.clone() {
                w.sluices.settle(None);
                w.sync_sluices();
                w.player.pos = post;
                w.step(&Actions::default(), &tuning);
                let button = near_button(Near::without_stage(&w).expect("a post is a task"));
                assert_eq!(button.verb, Some(crate::i18n::s().lever_verb));
                assert_eq!(button.icon, crate::touch::Near::Pull);
                w.pull_sluice(i);
                w.step(&Actions::default(), &tuning);
                assert_eq!(Near::without_stage(&w), None);
                assert!(w.player.pos.distance(post) < SLUICE_REACH);
                w.step(
                    &Actions {
                        jump: true,
                        ..Default::default()
                    },
                    &tuning,
                );
                assert!(!w.interact);
                w.step(&Actions::default(), &tuning);
                assert!(w.player.air > 0., "the button jumps again");
            }
        }
    }
}
