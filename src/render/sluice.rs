//! 물길(0390 — `world::sluice`)의 그림: 손잡이와 틈의 가시. 월드를 읽기만 한다.
use super::*;

pub(super) fn sluices(w: &World) {
    for (i, s) in w.sluices.list.iter().enumerate() {
        let wet = w.sluices.open == Some(i);
        let light = if wet {
            SKYBLUE
        } else if w.sluices.near(w.player.pos) == Some(i) {
            WHITE
        } else {
            Color::new(0.93, 0.64, 0.21, 1.)
        };
        for p in &s.posts {
            draw_cube(*p + Vec3::Y * 0.55, vec3(0.35, 1.1, 0.35), None, BROWN);
            draw_cube(*p + Vec3::Y * 1.15, vec3(1., 0.22, 0.28), None, light);
        }
        if !wet {
            let mid = (s.gap.min + s.gap.max) * 0.5;
            for n in -2..=2 {
                draw_cylinder(
                    vec3(mid.x + n as f32 * 0.38, 1.9, mid.z),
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
