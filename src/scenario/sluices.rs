//! 목마른 뿌리의 물길 시험장. 두 수문 사이를 오가도 돌아오는 길은 막히지 않는다.
use super::*;
use crate::ground::{Cell, Ground};
const WIDTH: usize = 15;
const POSTS: [Vec3; 2] = [vec3(-4., 0., 2.), vec3(4., 0., 2.)];
#[derive(Clone, Copy, Debug, Default)]
pub struct Gates {
    open: Option<usize>,
}
impl Gates {
    pub fn near(self, p: Vec3) -> Option<usize> {
        POSTS.iter().position(|q| p.distance(*q) < 2.)
    }
}
pub(super) fn build() -> World {
    let mut w = World::new("thirsty roots", 14.);
    w.ground = Some(Ground::new(
        WIDTH,
        WIDTH,
        2.,
        vec![Cell::Flat(0.); WIDTH * WIDTH],
    ));
    apply(&mut w, Gates::default());
    w
}
/// 곁의 할 일: 손잡이 곁이면 당기기(쉬기가 아니다). 판정은 점프 버튼이 당기기가 되는 것과 같은 `interact_here`.
pub fn near(w: &World) -> Option<crate::stage::Near> {
    (w.sluices.is_some() && w.interact_here).then_some(crate::stage::Near::Pull)
}
pub fn pull(w: &mut World) {
    let Some(gates) = w.sluices else { return };
    if let Some(i) = gates.near(w.player.pos) {
        if gates.open != Some(i) {
            apply(w, Gates { open: Some(i) });
        }
    }
}
// 이 시험장의 가로벽에는 폭 2 m의 틈이 둘이다. 마른 쪽만 가시로 막는다.
fn apply(w: &mut World, gates: Gates) {
    let g = w.ground.as_mut().unwrap();
    w.sluices = Some(gates);
    w.obstacles.clear();
    for (left, right) in [(-16., -5.), (-3., 3.), (5., 16.)] {
        w.obstacles.push(Aabb {
            min: vec3(left, 0., -5.),
            max: vec3(right, 2., -3.),
        });
    }
    for (i, p) in POSTS.iter().enumerate() {
        let wet = gates.open == Some(i);
        let x = (WIDTH / 2) as i32 + (p.x / 2.) as i32;
        for z in 2..=7 {
            g.wet[z * WIDTH + x as usize] = wet;
        }
        if !wet {
            w.obstacles.push(pillar(p.x, -4., 2., 2.));
        }
    }
}
pub fn draw(w: &World) {
    let Some(gates) = w.sluices else { return };
    for (i, p) in POSTS.iter().enumerate() {
        let wet = gates.open == Some(i);
        let brass = Color::new(0.93, 0.64, 0.21, 1.);
        let light = if wet {
            SKYBLUE
        } else if gates.near(w.player.pos) == Some(i) {
            WHITE
        } else {
            brass
        };
        draw_cube(*p + Vec3::Y * 0.55, vec3(0.35, 1.1, 0.35), None, BROWN);
        draw_cube(*p + Vec3::Y * 1.15, vec3(1., 0.22, 0.28), None, light);
        if !wet {
            for n in -2..=2 {
                draw_cylinder(
                    vec3(p.x + n as f32 * 0.38, 1.9, -4.),
                    0.,
                    0.24,
                    if n % 2 == 0 { 0.9 } else { 0.5 },
                    None,
                    MAROON,
                );
            }
        }
    }
}
#[test]
fn switching_sluices_restores_the_old_barrier() {
    let mut w = build();
    assert_eq!(w.obstacles.len(), 5);
    pull(&mut w);
    assert_eq!(w.sluices.unwrap().open, None);
    for i in [0, 0, 1, 0] {
        w.player.pos = POSTS[i];
        pull(&mut w);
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
        assert_eq!(w.sluices.unwrap().open, Some(i));
    }
}

#[test]
fn a_post_offers_a_pull_and_never_a_rest() {
    use crate::{hud::near_button, input::Actions, tuning::Tuning};
    let mut w = build();
    let tuning = Tuning::default();
    w.step(&Actions::default(), &tuning);
    assert_eq!(near(&w), None, "the start is away from both posts");
    for p in POSTS {
        w.player.pos = p;
        w.step(&Actions::default(), &tuning);
        let button = near_button(near(&w).expect("a post is something to do"));
        assert_eq!(button.verb, Some(crate::i18n::s().lever_verb));
        assert_eq!(button.icon, crate::touch::Near::Pull);
    }
}
