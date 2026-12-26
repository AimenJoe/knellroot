//! 마른 뿌리 기둥(0390 7절 — 수액 찾는 사슴벌레의 터)의 자리들: 턱이 박힌 기둥 · 부서진 자리에 남은 토막 · 턱에 문 토막. 월드를 읽기만
//! 하고, 몸(`sap_pillar.glb` · `sap_stump.glb` · `sap_chunk.glb`)은 `things.rs`가 세운다.
use super::*;

/// 턱에 문 토막의 자리(m): 몸 가운데에서 앞으로 — 턱 끝과 머리 사이. 높이와, 던지려고 숙인 높이.
const HELD_OUT: f32 = 2.2;
const HELD_Y: f32 = 0.8;
const HELD_LOW: f32 = 0.45;
/// 밑동에서 토막까지 · 바닥에 누운 토막의 가운데 높이(m).
const CHUNK_OUT: f32 = 1.35;
const CHUNK_Y: f32 = 0.24;

/// 턱이 박힌 기둥(번호 · 박은 몸의 자리).
pub(super) fn stuck(w: &World) -> Option<(usize, Vec3)> {
    w.enemies
        .iter()
        .find_map(|e| e.jaws.and_then(|j| j.stuck).map(|k| (k, e.pos)))
}

/// 부서진 기둥 `k`의 남은 토막 `c`가 누운 자리.
pub(super) fn chunk_at(at: Vec3, k: usize, c: u8) -> Vec3 {
    let (s, co) = (k as f32 * 1.7 + c as f32 * 2.4).sin_cos_d();
    at + vec3(s, 0.0, co) * CHUNK_OUT + Vec3::Y * CHUNK_Y
}

/// 턱에 문 토막마다 (자리, 몸이 보는 각). 던지려고 고개를 숙이는 만큼 같이 내려간다(`sap_beetle.glb`의 `plant`).
pub(super) fn held(w: &World) -> Vec<(Vec3, f32)> {
    w.enemies
        .iter()
        .filter(|e| {
            e.alive() && (e.jaws.is_some_and(|j| j.chunk) || (e.jaws.is_some() && winding_up(e)))
        })
        .map(|en| {
            let k = match en.state {
                EState::Tele { t } if winding_up(en) => (t / en.tele_dur().max(1e-3)).min(1.0),
                _ => 0.0,
            };
            let y = HELD_Y + (HELD_LOW - HELD_Y) * k;
            (en.pos + en.facing_dir() * HELD_OUT + Vec3::Y * y, en.facing)
        })
        .collect()
}

/// 던지려고 젖히는 중(아직 문 채).
fn winding_up(en: &crate::enemy::Enemy) -> bool {
    en.atk == crate::enemy::Atk::Plant && matches!(en.state, EState::Tele { .. })
}
