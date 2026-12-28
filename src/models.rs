//! 모델 목록(0019): `assets/models/*.glb`가 빌드 때 그대로 들어온다(`build.rs`). 이름으로 찾고, 처음 쓸 때 읽어 텍스처를 올린다.
//! 없는 이름은 `None` — 렌더가 상자로 대신 그린다(모델이 아직 없는 종류도 게임은 돈다).
//!
//! 이름 약속(Blender 스크립트 `tools/art/blender/*.py`와 같다):
//! - 부위 노드 이름이 `glow_`로 시작하면 빛을 받지 않고 스스로 빛난다(눈·핵·불꽃).
//! - 동작 이름: 공통 `idle`·`walk`·`attack`·`hurt`, 종류마다 더(`charge_windup`·`charge`·`slam`·`wave`·`wake` …).
//!   렌더는 상태 → 동작 이름 후보를 차례로 찾고(`pick`), 없으면 다음 후보, 다 없으면 첫 자세.
use std::collections::HashMap;

use macroquad::prelude::*;

use crate::model::Model;

include!(concat!(env!("OUT_DIR"), "/models_table.rs"));

pub struct Entry {
    pub model: Model,
    pub tex: Texture2D,
    /// 노드마다 스스로 빛나나(`glow_`).
    pub glow: Vec<bool>,
}

impl Entry {
    /// 후보 이름 중 처음 있는 동작.
    pub fn pick(&self, names: &[&str]) -> Option<usize> {
        names.iter().find_map(|n| self.model.anim(n))
    }

    /// 동작 길이(초). 없으면 1.
    pub fn duration(&self, anim: Option<usize>) -> f32 {
        anim.and_then(|i| self.model.anims.get(i))
            .map(|a| a.duration.max(1e-3))
            .unwrap_or(1.0)
    }
}

impl crate::anim::Clips for Entry {
    fn dur(&self, name: &str) -> Option<f32> {
        self.model.anim(name).map(|i| self.duration(Some(i)))
    }
}

/// 모델 파일 바이트(이름 = 파일 이름) — 시험이 부위 이름을 확인할 때.
#[cfg(test)]
pub fn bytes(name: &str) -> Option<&'static [u8]> {
    FILES.iter().find(|(n, _)| *n == name).map(|(_, b)| *b)
}

#[derive(Default)]
pub struct Library {
    loaded: HashMap<&'static str, Option<Entry>>,
}

impl Library {
    /// 모델 없이(시험 — 텍스처는 GL이 있어야 만들어진다): 무엇을 찾아도 없다.
    #[cfg(test)]
    pub fn bare() -> Library {
        Library {
            loaded: FILES.iter().map(|(n, _)| (*n, None)).collect(),
        }
    }

    pub fn get(&mut self, name: &'static str) -> Option<&Entry> {
        self.loaded
            .entry(name)
            .or_insert_with(|| {
                let bytes = FILES.iter().find(|(n, _)| *n == name)?.1;
                match Model::from_bytes(bytes) {
                    Ok(model) => {
                        let tex = match &model.texture_png {
                            Some(png) => {
                                Texture2D::from_file_with_format(png, Some(ImageFormat::Png))
                            }
                            None => Texture2D::from_rgba8(1, 1, &[255, 255, 255, 255]),
                        };
                        tex.set_filter(FilterMode::Nearest);
                        let glow = model
                            .nodes
                            .iter()
                            .map(|n| n.name.starts_with("glow_"))
                            .collect();
                        Some(Entry { model, tex, glow })
                    }
                    Err(e) => {
                        error!("model {name}: {e}");
                        None
                    }
                }
            })
            .as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 0036: 모델 한 벌이 그리기 한 번의 용량 안에 든다 — 넘치면 macroquad가 조용히 잘라 뒤쪽 부위가 사라진다
    /// (둥근 방랑자의 몸·다리가 그랬다, 인덱스 ≈ 7,800 > 기본 5,000).
    #[test]
    fn every_bundled_model_fits_one_draw_call() {
        for (name, bytes) in FILES {
            let m = Model::from_bytes(bytes).unwrap();
            let v: usize = m.meshes.iter().map(|x| x.pos.len()).sum();
            let i: usize = m.meshes.iter().map(|x| x.idx.len()).sum();
            assert!(v < crate::render::MAX_DRAW_VERTICES, "{name}: {v} vertices");
            assert!(i < crate::render::MAX_DRAW_INDICES, "{name}: {i} indices");
        }
    }

    /// 0139: 렌더가 이름으로 찾는 부위·동작이 모델에 있다 — 없으면 상자가 안 열리거나(동작), 자물쇠·쥘 곳·종 틀을
    /// 못 감춰(부위) 조용히 틀린 그림이 된다.
    #[test]
    fn stage_object_models_have_the_parts_the_renderer_asks_for() {
        for (name, parts, anims) in [
            ("chest", &["lid", "glow_lock"][..], &["open"][..]),
            ("stone_tablet", &["glow_carve"][..], &[][..]),
            // 0392 7절: 실이 쥔 것 셋 — 감은 실이 스스로 빛난다(곁에 서면 밝게).
            ("held_bucket", &["glow_thread"][..], &[][..]),
            ("held_wheel", &["glow_thread"][..], &[][..]),
            ("held_shard", &["glow_thread"][..], &[][..]),
            ("lever", &["handle", "glow_grip"][..], &["pull"][..]),
            // 0394 받은 메시로 지은 소품: 구르는 축 둘과 누가 타면 감추는 짐 / 기둥은 그대로 두고 가로대만 내리고 밝힌다.
            ("rail_cart", &["axle_f", "axle_b", "load_geo"][..], &[][..]),
            ("sluice_handle", &["post_geo", "glow_bar"][..], &[][..]),
            ("bell", &["bell", "bell_frame"][..], &["toll"][..]),
            ("gate", &["door_l", "door_r"][..], &["open"][..]),
            ("core_crystal", &["glow_core"][..], &["pulse"][..]),
            ("brazier", &["glow_flame"][..], &[][..]),
            ("work_fire", &["fire", "glow_fire"][..], &[][..]),
            ("work_jar", &["jar"][..], &[][..]),
            ("work_tent", &["torn", "whole"][..], &[][..]),
            // 0353 필드 보스의 제 몸: 2단계에 감추는 지붕 반쪽 · 집째 돌기와 다시 일어서기 / 닳았을 때만 보이는 공의 금 /
            // 나동그라짐 / 뱀장어의 수마다의 동작.
            ("hermit", &["roof_off"][..], &["shell", "spin", "rise"][..]),
            ("seedball", &["crack_geo"][..], &[][..]),
            (
                "seedroller",
                &[][..],
                &["spill", "charge_windup", "charge"][..],
            ),
            (
                "eel",
                &[][..],
                &["wake", "rise", "slam", "attack", "plant", "recover", "hurt"][..],
            ),
            // 0385 울림이 머무는 곳의 몸: 문지기의 당김 · 쓸기 · 줄을 놓은 돌진 / 달팽이의 쓸기 · 들이받기 · 내뱉는 고리.
            (
                "ropeholder",
                &[][..],
                &["toll", "slam", "charge_windup", "charge", "recover", "wake"][..],
            ),
            (
                "snail",
                &["glow_shell"][..],
                &["slam", "charge_windup", "charge", "wave", "recover", "wake"][..],
            ),
            // 0391 목마른 뿌리의 작은 몸: 먼지 잔재(한쪽 눈의 불씨) · 뿌리벌레(찌르기 · 마시기) · 물 나르는 작은 것(물을 인 걸음).
            (
                "dust_husk",
                &["glow_eye"][..],
                &["attack", "walk", "hurt"][..],
            ),
            (
                "root_weevil",
                &["glow_eyes", "head"][..],
                &["attack", "drink", "walk", "hurt"][..],
            ),
            ("water_bearer", &["head", "tail"][..], &["walk", "hurt"][..]),
            // 0391 마른 우물지기(양동이에 든 흙 · 물, 푸기 · 버티기)와 수액 찾는 사슴벌레(박힘 · 뒤집힘).
            (
                "wellkeeper",
                &["glow_eyes", "glow_core", "bucket", "earth", "water"][..],
                &[
                    "slam", "wave", "plant", "rear", "bend", "brace", "recover", "wake",
                ][..],
            ),
            (
                "sap_beetle",
                &["glow_eyes", "glow_sap", "jaw_l", "jaw_r"][..],
                &[
                    "slam",
                    "charge_windup",
                    "charge",
                    "plant",
                    "stuck",
                    "flip",
                    "recover",
                    "wake",
                ][..],
            ),
            // 0385 떨림벌레(종을 엎어 치는 둘레 내려치기)와 줄 매달이(매달림 · 긴 팔로 내리치기).
            (
                "tremor",
                &["glow_eyes", "shell_geo"][..],
                &["attack", "walk", "hurt"][..],
            ),
            (
                "hanger",
                &["glow_eyes", "head_geo"][..],
                &["hang", "attack", "walk", "hurt"][..],
            ),
            // 0387 뿌리의 안쪽의 몸: 쥔 것의 손가락 다섯(저마다 펴지는 부분 동작) · 손바닥 내려치기 · 누르기 · 놓인 손 / 굴벌레의
            // 솟구침 · 물기 · 갉으며 돌진 · 큰 턱.
            (
                "grasp",
                &[
                    "palm",
                    "glow_core",
                    "finger_0",
                    "finger_1",
                    "finger_2",
                    "finger_3",
                    "finger_4",
                ][..],
                &[
                    "slam", "wave", "recover", "wake", "release", "open_0", "open_1", "open_2",
                    "open_3", "open_4",
                ][..],
            ),
            (
                "borer",
                &["glow_eye_l", "glow_eye_r", "head", "jaw_l", "jaw_r"][..],
                &[
                    "attack",
                    "slam",
                    "charge_windup",
                    "charge",
                    "walk",
                    "recover",
                    "wake",
                ][..],
            ),
            // 0389 빈 자리의 몸: 매듭의 곁의 휘두름 · 조이기 · 끊김(끊긴 끝 · 위 고리) / 빈 자리의 누르기 · 2단계에 터지며 일어섬 /
            // 좀벌레의 기기 · 미끄러지는 돌진 · 실가루 뿜기(더듬이 · 다리 여섯).
            (
                "knot",
                &["glow_core", "body", "loop", "end_l", "end_r"][..],
                &["slam", "pull", "recover", "hurt", "wake", "cut"][..],
            ),
            (
                "empty_seat",
                &["glow_crack", "seat", "back"][..],
                &["wave", "rise"][..],
            ),
            (
                "moth",
                &[
                    "glow_eyes",
                    "head",
                    "ant_l",
                    "ant_r",
                    "leg_l0",
                    "leg_l1",
                    "leg_l2",
                    "leg_r0",
                    "leg_r1",
                    "leg_r2",
                ][..],
                &[
                    "walk",
                    "charge_windup",
                    "charge",
                    "plant",
                    "recover",
                    "hurt",
                    "wake",
                ][..],
            ),
            // 0393 뿌리 아래의 몸: 놓지 못한 실(감은 눈 · 호박빛 · 엔딩에 펴지는 두 팔 — 수마다의 동작과 놓인 뒤의 쉼) / 바닥을 쥔 마디
            // (칸마다 펴지는 손가락 셋) / 곧은 뿌리(움직이지 않는다).
            (
                "holdfast",
                &[
                    "glow_core",
                    "eyes_geo",
                    "body",
                    "head",
                    "core",
                    "arm_l",
                    "fore_l",
                    "arm_r",
                    "fore_r",
                ][..],
                &[
                    "idle", "wake", "hurt", "wave", "roots", "pull_0", "pull_1", "pull_2",
                    "pull_3", "rise", "release", "rest",
                ][..],
            ),
            (
                "holdfast_knot",
                &["lump", "finger_0", "finger_1", "finger_2"][..],
                &[
                    "idle", "hurt", "hook", "open_0", "open_1", "open_2", "release",
                ][..],
            ),
            ("taproot", &["taproot_geo"][..], &[][..]),
        ] {
            let m = Model::from_bytes(bytes(name).unwrap_or_else(|| panic!("{name} missing")))
                .unwrap_or_else(|e| panic!("{name}: {e}"));
            for p in parts {
                assert!(m.node(p).is_some(), "{name}: no part {p}");
            }
            for a in anims {
                assert!(m.anim(a).is_some(), "{name}: no action {a}");
            }
        }
    }

    /// 부위 `part` 밑의 모든 점(자세 `pose`에서, 게임 축 — y 위).
    fn points_under(m: &Model, pose: &[Mat4], part: &str) -> Vec<Vec3> {
        let n = m.node(part).unwrap_or_else(|| panic!("no part {part}"));
        (0..m.nodes.len())
            .filter(|&i| m.is_under(i, n))
            .filter_map(|i| m.nodes[i].mesh.map(|g| (pose[i], g)))
            .flat_map(|(at, g)| m.meshes[g].pos.iter().map(move |p| at.transform_point3(*p)))
            .collect()
    }

    /// 0393 놓지 못한 실의 몸: 모델의 원점이 곧은 뿌리의 축이다 — 쉬는 자세의 두 팔은 그 축을 한 바퀴 가까이 감싸고(곧은 뿌리
    /// `taproot.glb`의 그 높이 굵기 바로 밖), `release`의 끝에서는 뿌리를 놓고 바닥에 늘어져 놓인다(`rest`가 그 자세에서 숨 쉰다).
    /// 감은 눈은 남쪽(+z — 화면 앞)을 본다. 쓰러지는 동작은 없다.
    #[test]
    fn the_holdfast_rings_the_taproot_and_lets_go_onto_the_floor() {
        use crate::det::Det;
        let m = Model::from_bytes(bytes("holdfast").expect("holdfast.glb")).unwrap();
        let root = Model::from_bytes(bytes("taproot").expect("taproot.glb")).unwrap();
        let flat = |p: &Vec3| vec2(p.x, p.z).length();
        let mut pose = Vec::new();
        root.pose(None, 0.0, &mut pose);
        let trunk = points_under(&root, &pose, "taproot_geo");
        // 끌어안는 높이(0.6 … 1.9 m)의 굵기와 뿌리의 키(어둠 속으로 올라간다).
        let girth = trunk
            .iter()
            .filter(|p| (0.6..=1.9).contains(&p.y))
            .map(flat)
            .fold(0.0, f32::max);
        assert!(
            (0.25..0.45).contains(&girth),
            "the taproot is {girth:.2} m thick"
        );
        assert!(trunk.iter().map(|p| p.y).fold(0.0, f32::max) > 10.0);
        m.pose(None, 0.0, &mut pose);
        let mut seen = [false; 12];
        for part in ["arm_l", "arm_r"] {
            for p in points_under(&m, &pose, part) {
                let r = flat(&p);
                // 실의 안쪽은 뿌리에 조금 묻힌다(꼭 쥔다).
                assert!(r > girth - 0.15 && r < girth + 0.6, "{part} at {r:.2} m");
                let deg = (p.x.atan2_d(p.z).to_degrees() + 360.0) % 360.0;
                seen[((deg / 30.0) as usize).min(11)] = true;
            }
        }
        assert!(
            seen.iter().filter(|&&s| s).count() >= 11,
            "the arms go round the taproot: {seen:?}"
        );
        let eyes = points_under(&m, &pose, "eyes_geo");
        let head = points_under(&m, &pose, "head_geo");
        let mid = |v: &[Vec3]| v.iter().fold(Vec3::ZERO, |a, b| a + *b) / v.len() as f32;
        assert!(
            mid(&eyes).z > mid(&head).z + 0.3,
            "the shut eyes face south"
        );
        let release = m.anim("release").expect("release");
        let end = m.anims[release].duration * 0.999;
        m.pose(Some(release), end, &mut pose);
        for part in ["fore_l", "fore_r"] {
            let pts = points_under(&m, &pose, part);
            let low = pts.iter().map(|p| p.y).fold(f32::MAX, f32::min);
            let far = pts.iter().map(flat).fold(0.0, f32::max);
            assert!((-0.05..0.12).contains(&low), "{part} rests at {low:.2} m");
            assert!(far > 1.2, "{part} let go: {far:.2} m");
        }
        let rest = m.anim("rest").expect("rest");
        let mut still = Vec::new();
        m.pose(Some(rest), 0.0, &mut still);
        let (a, b) = (
            points_under(&m, &pose, "fore_l"),
            points_under(&m, &still, "fore_l"),
        );
        assert!(a.iter().zip(&b).all(|(p, q)| p.distance(*q) < 0.02));
        assert!(m.anim("die").is_none() && m.anim("death").is_none());
    }

    /// 0393 바닥을 쥔 마디: 손가락 셋(= 마디의 칸 `HOLD_CELLS`)은 뒤(뿌리 쪽) · 앞 왼쪽 · 앞 오른쪽으로 뻗어 바닥을 쥐고, 저마다의
    /// 부분 동작 `open_<k>`의 끝에서 그 손가락만 바닥을 떠난다.
    #[test]
    fn the_holdfast_knot_opens_one_finger_at_a_time() {
        use crate::det::Det;
        let m = Model::from_bytes(bytes("holdfast_knot").expect("holdfast_knot.glb")).unwrap();
        let low = |pose: &[Mat4], k: usize| {
            points_under(&m, pose, &format!("finger_{k}"))
                .iter()
                .map(|p| p.y)
                .fold(f32::MAX, f32::min)
        };
        let mut rest = Vec::new();
        m.pose(None, 0.0, &mut rest);
        // 방위(북 = -z에서 시계 방향): 모델의 앞은 +z — 마디는 뿌리를 등지고 선다.
        for (k, want) in [0.0_f32, 120.0, 240.0].into_iter().enumerate() {
            let tip = points_under(&m, &rest, &format!("finger_{k}"))
                .into_iter()
                .max_by(|a, b| vec2(a.x, a.z).length().total_cmp(&vec2(b.x, b.z).length()))
                .expect("a finger");
            let deg = (tip.x.atan2_d(-tip.z).to_degrees() + 360.0) % 360.0;
            let gap = ((deg - want + 540.0) % 360.0 - 180.0).abs();
            assert!(gap < 12.0, "finger_{k} points at {deg:.0}°");
            assert!(low(&rest, k) < 0.05, "finger_{k} holds the floor");
            let reach = vec2(tip.x, tip.z).length();
            assert!(
                reach > 0.8 && reach < 1.2,
                "finger_{k} reaches {reach:.2} m"
            );
        }
        let mut pose = Vec::new();
        for k in 0..3 {
            let a = m.anim(&format!("open_{k}")).expect("open");
            m.pose(Some(a), m.anims[a].duration * 0.999, &mut pose);
            for j in 0..3 {
                let up = low(&pose, j);
                assert_eq!(up > 0.3, j == k, "open_{k}: finger_{j} at {up:.2} m");
            }
        }
    }

    /// 들어 있는 모든 모델이 읽히고, 동작 길이가 0보다 크다(Blender에서 내보낸 꼴이 로더와 맞는지).
    #[test]
    fn every_bundled_model_parses() {
        for (name, bytes) in FILES {
            let m = Model::from_bytes(bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert!(!m.meshes.is_empty(), "{name}: no meshes");
            for a in &m.anims {
                assert!(a.duration > 0.0, "{name}/{}: zero length", a.name);
            }
        }
    }
}
