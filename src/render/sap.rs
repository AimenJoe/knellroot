//! 마른 뿌리 기둥(0390 7절 — 수액 찾는 사슴벌레의 터)의 그림: 선 기둥 · 턱이 박혀 기운 기둥 · 부서진 밑동과 토막 · 턱에 문 토막. 월드를
//! 읽기만 한다.
use super::*;
use crate::tuning::{SAP_PILLAR_H, SAP_PILLAR_R};

const BARK: Color = Color::new(0.45, 0.41, 0.34, 1.0);
const GNAWED: Color = Color::new(0.62, 0.55, 0.43, 1.0);
/// 기둥의 마디 수.
const JOINTS: usize = 6;
/// 박힌 동안 떠는 폭(m).
const SHUDDER: f32 = 0.05;
/// 턱에 문 토막의 자리(m): 몸 가운데에서 앞으로 — 턱 끝과 머리 사이. 높이와, 던지려고 숙인 높이.
const HELD_OUT: f32 = 2.2;
const HELD_Y: f32 = 0.8;
const HELD_LOW: f32 = 0.45;

pub(super) fn pillars(w: &World) {
    let stuck = w
        .enemies
        .iter()
        .find_map(|e| e.jaws.and_then(|j| j.stuck).map(|k| (k, e.pos)));
    for (k, p) in w.sap_pillars.iter().enumerate() {
        let seed = k as f32 * 1.7;
        if p.up {
            // 박히면 턱에서 먼 쪽으로 밀려 떤다.
            let lean = stuck.filter(|s| s.0 == k).map_or(Vec3::ZERO, |(_, from)| {
                let away = vec3(p.at.x - from.x, 0.0, p.at.z - from.z).normalize_or_zero();
                away * (0.25 + SHUDDER * (w.time * 40.0).sin_d())
            });
            for j in 0..JOINTS {
                let f = (j as f32 + 0.5) / JOINTS as f32;
                // 밑과 위가 굵고 허리가 뜯겨 가늘다 — 턱이 닿는 높이만 속살 빛.
                let girth = SAP_PILLAR_R * 2.0 * (0.62 + 0.38 * (2.0 * f - 1.0).abs());
                let wob = vec3(
                    (seed + f * 5.0).sin_d(),
                    0.0,
                    (seed * 2.0 + f * 4.0).cos_d(),
                );
                let at = p.at + wob * 0.08 + lean * f + Vec3::Y * SAP_PILLAR_H * f;
                let c = if (0.2..0.5).contains(&f) {
                    GNAWED
                } else {
                    BARK
                };
                let h = SAP_PILLAR_H / JOINTS as f32 + 0.04;
                shaded_box(at, vec3(girth, h, girth), c, 0.6);
            }
            continue;
        }
        // 밑동과 남은 토막.
        let g = SAP_PILLAR_R * 1.6;
        shaded_box(p.at + Vec3::Y * 0.15, vec3(g, 0.3, g), BARK, 0.6);
        shaded_box(
            p.at + Vec3::Y * 0.32,
            vec3(g * 0.7, 0.08, g * 0.7),
            GNAWED,
            0.6,
        );
        for c in 0..p.chunks {
            let (s, co) = (seed + c as f32 * 2.4).sin_cos_d();
            chunk(p.at + vec3(s, 0.0, co) * 1.1 + Vec3::Y * 0.28);
        }
    }
    for en in w.enemies.iter().filter(|e| e.alive()) {
        if en.jaws.is_some_and(|j| j.chunk) || (en.jaws.is_some() && winding_up(en)) {
            // 던지려고 고개를 숙이는 만큼 같이 내려간다(`sap_beetle.glb`의 `plant`).
            let k = match en.state {
                EState::Tele { t } if winding_up(en) => (t / en.tele_dur().max(1e-3)).min(1.0),
                _ => 0.0,
            };
            let y = HELD_Y + (HELD_LOW - HELD_Y) * k;
            chunk(en.pos + en.facing_dir() * HELD_OUT + Vec3::Y * y);
        }
    }
}

/// 던지려고 젖히는 중(아직 문 채).
fn winding_up(en: &crate::enemy::Enemy) -> bool {
    en.atk == crate::enemy::Atk::Plant && matches!(en.state, EState::Tele { .. })
}

fn chunk(at: Vec3) {
    shaded_box(at, vec3(0.7, 0.55, 0.55), GNAWED, 0.6);
    shaded_box(at, vec3(0.5, 0.6, 0.6), BARK, 0.6);
}
