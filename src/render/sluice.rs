//! 물길(0390 — `world::sluice`)의 그림: 손잡이 · 틈의 가시 · 가시가 솟을 띠(예고) · 흐르는 물. 월드를 읽기만 한다. 회색 상자 — 몸은
//! 0390 9절 7에서.
use super::*;
use crate::world::sluice::{Gap, Thorn};

/// 마른 뿌리의 잿빛 갈색(0390 2절 — 붉은빛은 예고 전용).
const THORN: Color = Color::new(0.4, 0.37, 0.31, 1.0);
const THORN_TIP: Color = Color::new(0.62, 0.58, 0.5, 1.0);
const POST: Color = Color::new(0.36, 0.33, 0.28, 1.0);
/// 손잡이의 가로대: 닫힘(마른 나무) · 곁에 섬 · 열림(물빛).
const BAR: Color = Color::new(0.6, 0.54, 0.42, 1.0);
const BAR_NEAR: Color = Color::new(0.95, 0.92, 0.84, 1.0);
const BAR_OPEN: Color = Color::new(0.42, 0.72, 0.8, 1.0);
/// 가시 하나가 차지하는 폭(m) · 물러났을 때 땅 위로 남는 밑동의 몫 · 예고 동안 고개를 드는 끝의 몫.
const THORN_GAP: f32 = 0.8;
const STUB: f32 = 0.08;
const PEEK: f32 = 0.22;

pub(super) fn sluices(v: &View, w: &World) {
    if w.sluices.is_empty() {
        return;
    }
    let near = w.sluices.near(w.player.pos);
    for (i, s) in w.sluices.list.iter().enumerate() {
        let open = w.sluices.open == Some(i);
        let bar = if open {
            BAR_OPEN
        } else if near == Some(i) {
            BAR_NEAR
        } else {
            BAR
        };
        for p in &s.posts {
            shaded_box(*p + Vec3::Y * 0.55, vec3(0.32, 1.1, 0.32), POST, 0.6);
            // 열린 수문의 가로대는 내려가 있다(빛깔 말고 꼴로도).
            let up = if open { 0.8 } else { 1.15 };
            shaded_box(*p + Vec3::Y * up, vec3(1.0, 0.22, 0.28), bar, 0.5);
        }
        let Some(g) = &s.gap else { continue };
        let tall = match s.thorn {
            Thorn::Up => 1.0,
            Thorn::Down => STUB,
            Thorn::Tell(e) => STUB + (PEEK - STUB) * (e / crate::tuning::THORN_TELE).min(1.0),
        };
        thorns(g, tall);
        if let Thorn::Tell(e) = s.thorn {
            thorn_tell(v, w, g, e / crate::tuning::THORN_TELE);
        }
    }
}

/// 틈을 채운 가시 — 자리마다 조금씩 다른 높이와 기울기(자리만으로 정해진다).
fn thorns(g: &Gap, tall: f32) {
    let b = &g.body;
    let size = b.size();
    let (nx, nz) = (
        (size.x / THORN_GAP).round().max(1.0) as usize,
        (size.z / THORN_GAP).round().max(1.0) as usize,
    );
    for iz in 0..nz {
        for ix in 0..nx {
            let at = vec3(
                b.min.x + size.x * (ix as f32 + 0.5) / nx as f32,
                b.min.y,
                b.min.z + size.z * (iz as f32 + 0.5) / nz as f32,
            );
            let r = |n: f32| ((at.x * 12.99 + at.z * 78.23 + n * 37.7).sin_d() * 43758.5).fract();
            let h = size.y * tall * (0.75 + 0.35 * r(1.0).abs());
            let lean = vec3(r(2.0) * 0.25, 0.0, r(3.0) * 0.25);
            let (body, tip) = spike_faces(0.24, 0.13, h * 0.6, h * 0.4, lean);
            shaded_tris(at, &body, THORN, 0.7, Quat::IDENTITY);
            shaded_tris(at, &tip, THORN_TIP, 0.7, Quat::IDENTITY);
        }
    }
}

/// 가시가 솟을 띠(길 예고 — 비킨다): 틈 전체. 설정을 끄면 그리지 않는다(0269 — 가시 끝이 고개를 드는 것은 남는다).
fn thorn_tell(v: &View, w: &World, g: &Gap, k: f32) {
    if v.tells <= 0.0 {
        return;
    }
    let drape = Drape {
        ground: w.ground.as_ref(),
    };
    let size = g.body.size();
    let (dir, len, wide) = if g.along_x {
        (vec3(1.0, 0.0, 0.0), size.x, size.z)
    } else {
        (vec3(0.0, 0.0, 1.0), size.z, size.x)
    };
    telegraph(
        &drape,
        g.mid() - dir * (len * 0.5),
        dir.x.atan2_d(dir.z),
        k.clamp(0.0, 1.0),
        TeleShape::Lane { len, w: wide },
        (v.tells / TELLS_BASE).max(TELLS_FLOOR),
        v.tell_timing,
    );
}

/// 물길에 흐르는 물(스테이지 — 마당에서는 `overlays::sandbox_water`가 물 칸을 모두 그린다).
pub(super) fn running_water(w: &World) {
    let Some(g) = &w.ground else { return };
    let cells = w
        .sluices
        .list
        .iter()
        .filter(|s| s.front.is_some())
        .flat_map(|s| s.channel.iter())
        .map(|&(c, _)| (c % g.w, c / g.w));
    overlays::water_cells(w, cells);
}
