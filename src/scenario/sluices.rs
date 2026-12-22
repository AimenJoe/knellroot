//! 목마른 뿌리의 물길 시험장(0390 9절 1): 마당만 세운다 — 규칙은 월드(`world::sluice`)의 것이다. 두 수문 사이를 오가도 돌아오는
//! 길은 막히지 않는다.
use super::*;
use crate::ground::{Cell, Ground};
use crate::world::sluice::{Sluice, Sluices};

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
                Sluice {
                    posts: vec![*p],
                    channel: (2..=7).map(|z| z * WIDTH + x).collect(),
                    gap: pillar(p.x, -4., 2., 2.),
                }
            })
            .collect(),
    );
    w.sluices.alone = true;
    w.sync_sluices();
    w
}

#[test]
fn switching_sluices_restores_the_old_barrier() {
    let mut w = build();
    assert_eq!(w.obstacles.len(), 5);
    assert_eq!(w.sluices.near(w.player.pos), None);
    for i in [0, 0, 1, 0] {
        assert_eq!(w.sluices.near(POSTS[i]), Some(i));
        w.pull_sluice(i);
        assert_eq!(w.obstacles.len(), 4);
        let g = w.ground.as_ref().unwrap();
        assert_eq!(g.wet.iter().filter(|v| **v).count(), 6);
        for (j, p) in POSTS.iter().enumerate() {
            assert_eq!(g.wet[5 * WIDTH + 5 + j * 4], i == j);
            assert_eq!(
                w.obstacles.iter().any(|b| b.min.x < p.x && b.max.x > p.x),
                i != j
            );
        }
    }
}

#[test]
fn jump_by_a_post_opens_it_and_water_stays_until_switched() {
    use crate::{input::Actions, tuning::Tuning};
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
        for _ in 0..600 {
            w.step(&Actions::default(), &tuning);
        }
        assert_eq!(w.sluices.open, Some(i));
    }
}

#[test]
fn a_post_offers_a_pull_and_never_a_rest() {
    use crate::{hud::near_button, input::Actions, stage::Near, tuning::Tuning};
    let mut w = build();
    let tuning = Tuning::default();
    w.step(&Actions::default(), &tuning);
    assert_eq!(
        Near::without_stage(&w),
        None,
        "the start is away from both posts"
    );
    for p in POSTS {
        w.player.pos = p;
        w.step(&Actions::default(), &tuning);
        let button = near_button(Near::without_stage(&w).expect("a post is something to do"));
        assert_eq!(button.verb, Some(crate::i18n::s().lever_verb));
        assert_eq!(button.icon, crate::touch::Near::Pull);
    }
}
