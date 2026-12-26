//! 마지막 핵의 둘째 반응(0208 6절 · 0216 W3): 핵을 쥐는 순간 세계가 잠깐 멈추고, 화면 가장자리에 아주 짧은 잔상(차가운 흰빛이 두 번)과
//! 먼 종소리 한 번 — 그다음 끝 장면. 무엇인지는 말하지 않는다(lore — 글이 없다). 첫 핵의 반응(스스로 다가옴, 0105)과 다른 꼴.
//! 순수한 시간표: 앱이 틱마다 `t`를 올리고 빛의 세기·종의 순간·끝을 묻는다(`fall.rs`와 같은 꼴).

use macroquad::prelude::*;

/// 반응 전체의 초(멈춘 세계 → 끝 장면).
pub const ECHO_TIME: f32 = 2.4;
/// 마른 우물 곁에서 거둔 핵(0390 7절 끝)은 조금 더 길다 — 우물 안을 들여다볼 틈.
pub const WELL_TIME: f32 = 4.4;
/// 먼 종소리가 울리는 때(첫 잔상이 스러질 무렵).
pub const BELL_AT: f32 = 0.45;
/// 잔상 둘: (시작, 길이, 세기) — 둘째는 더 옅고 짧다("아주 짧은").
const FLASHES: [(f32, f32, f32); 2] = [(0.05, 0.42, 1.0), (1.05, 0.3, 0.55)];

/// `t`초의 잔상 세기(0..1): 빠르게 오르고 천천히 스러진다.
pub fn glow(t: f32) -> f32 {
    FLASHES
        .iter()
        .map(|&(at, len, k)| {
            let x = (t - at) / len;
            if !(0.0..1.0).contains(&x) {
                0.0
            } else if x < 0.15 {
                k * x / 0.15
            } else {
                k * (1.0 - (x - 0.15) / 0.85).powi(2)
            }
        })
        .fold(0.0, f32::max)
}

/// `a`초에서 `b`초까지 부드럽게 0 → 1.
fn ease(t: f32, a: f32, b: f32) -> f32 {
    let k = ((t - a) / (b - a)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// 마른 우물의 바닥(0390 7절 끝 — 우물이 있는 지역의 마지막 핵): (고인 물의 몫 0..1, 물 밑에 비치는 뿌리의 몫 0..1). 카메라가 다
/// 기운 뒤 물이 차오르고, 다 찬 물 밑으로 뿌리가 비치고, 끝나기 전에 물이 먼저 잦아든다("잠깐").
pub fn well(t: f32) -> (f32, f32) {
    (
        ease(t, 0.8, 1.7) * (1.0 - ease(t, 3.4, WELL_TIME)),
        ease(t, 1.6, 2.4),
    )
}

/// 우물을 들여다보는 카메라: (자리, 주시점, 몫). 거둔 사람 쪽 위에서 우물 바닥을 거의 곧게 내려다본다.
pub fn lean(at: Vec3, me: Vec3, t: f32) -> (Vec3, Vec3, f32) {
    let side = vec3(me.x - at.x, 0.0, me.z - at.z).normalize_or(Vec3::Z);
    let eye = at + side * 1.7 + Vec3::Y * 5.6;
    (eye, at - side * 0.45 + Vec3::Y * 0.4, ease(t, 0.1, 1.1))
}

/// 길목의 그림(0392 4절 — 우물이 있는 지역이 마지막이 아닐 때): 들여다본 카메라가 물이 잦아드는 동안 제자리로 돌아오는 몫(1 → 0).
/// 끝 장면이 덮지 않으므로 끝나기 전에 다 돌아와야 화면이 튀지 않는다.
pub fn lean_back(t: f32) -> f32 {
    1.0 - ease(t, GAZE_BACK_AT, WELL_TIME)
}

/// 길목의 그림에서 카메라가 돌아오기 시작하는 초 — 건너뛰면 여기로 넘어간다.
pub const GAZE_BACK_AT: f32 = WELL_TIME - 1.0;

/// 이번 틱(`t` → `t + dt`)에 종이 울리나.
pub fn bell(t: f32, dt: f32) -> bool {
    t < BELL_AT && t + dt >= BELL_AT
}

/// 다 끝났나 — `well` = 우물 곁에서 거둔 핵.
pub fn done(t: f32, well: bool) -> bool {
    t >= if well { WELL_TIME } else { ECHO_TIME }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 잔상은 둘 — 처음은 밝고 둘째는 옅다, 그 사이와 끝은 꺼져 있다. 종은 한 번, 끝은 그 뒤.
    #[test]
    fn two_flashes_one_bell_then_the_end() {
        let dt = 1.0 / 60.0;
        let samples: Vec<f32> = (0..(ECHO_TIME / dt) as usize)
            .map(|i| glow(i as f32 * dt))
            .collect();
        let peak = |a: f32, b: f32| {
            samples[(a / dt) as usize..(b / dt) as usize]
                .iter()
                .cloned()
                .fold(0.0, f32::max)
        };
        let (first, second) = (peak(0.0, 0.6), peak(1.0, 1.5));
        assert!(
            first > 0.9 && second > 0.4 && second < first,
            "{first} {second}"
        );
        assert_eq!(glow(0.8), 0.0, "dark between");
        assert_eq!(glow(ECHO_TIME - 0.1), 0.0, "dark before the end");
        let bells = (0..(ECHO_TIME / dt) as usize)
            .filter(|&i| bell(i as f32 * dt, dt))
            .count();
        assert_eq!(bells, 1);
        assert!(!done(ECHO_TIME - 0.01, false) && done(ECHO_TIME, false));
        assert!(samples.iter().all(|g| (0.0..=1.0).contains(g)));
    }

    /// 우물의 물은 차올랐다 잦아들고, 뿌리는 물이 찬 뒤에야 비친다.
    #[test]
    fn the_well_fills_before_the_root_shows_and_drains_before_the_end() {
        assert_eq!(well(0.0), (0.0, 0.0));
        assert!(well(1.5).0 > 0.8 && well(1.5).1 == 0.0);
        assert_eq!(well(3.0), (1.0, 1.0));
        assert!(!done(ECHO_TIME, true) && done(WELL_TIME, true));
        assert!(well(WELL_TIME).0 < 1e-6);
        // 카메라는 물이 차기 전에 다 기울고, 거둔 사람의 머리 위를 지난다.
        let (eye, look, k) = lean(Vec3::ZERO, vec3(0.0, 0.0, 2.3), 1.7);
        assert!(k == 1.0 && eye.y > crate::tuning::PLAYER_HEIGHT * 2.0 && eye.z > look.z);
        // 길목의 그림: 뿌리가 다 비칠 때까지는 들여다본 채고, 끝에는 다 돌아와 있다.
        assert_eq!(lean_back(3.0), 1.0);
        assert!(lean_back(WELL_TIME) < 1e-6);
    }
}
