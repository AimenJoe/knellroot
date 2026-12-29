use super::*;
use crate::anim::*;
use crate::det::Det;

/// 0135: 한 그리기 호출은 정점과 색인 둘 다 한도 아래 — Meshy 모델(색인 ≈ 정점 × 2.4)을 정점만 보고 모으면 색인이 넘쳐 잘렸다.
#[test]
fn a_batch_counts_indices_too() {
    assert!(fits(0, 0, 3000, 7000));
    // 정점은 넉넉해도(6,000 + 3,000 < 10,000) 색인이 넘치면(14,000 + 7,000) 먼저 보낸다.
    assert!(!fits(6000, 14_000, 3000, 7000));
    assert!(!fits(9000, 0, 1000, 10), "vertices alone still count");
    // 모델 하나는 늘 빈 배치에 들어간다 — models.rs `every_bundled_model_fits_one_draw_call`.
}

/// 0338(사장 2026-12-08 "돌진공격 차오르는건 외곽선이 없어서 끝지점을 알수 없음"): 띠의 채움은 테 안쪽에만 — 가까운 마구리 · 두 변은
/// 원판의 테와 같은 굵기, 길의 끝은 그보다 굵은 가로대. 채움이 테와 겹치지 않아야 다 찬 순간이 한 덩어리다. 테보다 가는 띠도 음수가 없다.
#[test]
fn a_lane_fills_inside_its_border_and_ends_on_a_thicker_bar() {
    use telegraph::{lane_inner, TELE_LANE_END_W, TELE_RING_W};
    assert!(
        TELE_LANE_END_W >= TELE_RING_W * 2.0,
        "the end reads as a bar, not a line"
    );
    let (len, w) = (9.0, 1.6);
    let (il, iw) = lane_inner(len, w);
    assert!((TELE_RING_W + il + TELE_LANE_END_W - len).abs() < 1e-5);
    assert!((iw + TELE_RING_W * 2.0 - w).abs() < 1e-5);
    // 짧은 · 가는 띠: 끝 가로대는 길이의 반까지만, 채움은 0 아래로 가지 않는다.
    let (il, iw) = lane_inner(0.5, 0.2);
    assert!((0.0..0.5).contains(&il) && iw == 0.0, "{il} {iw}");
    assert_eq!(lane_inner(0.0, 0.0), (0.0, 0.0));
}

/// 0145 더 큰 휘두름: 초승달은 머리에서 가장 두껍고 꼬리에서 0, 강타(`weight` > 1)가 더 두껍다 — 그래도 가운데는 비어 있다.
#[test]
fn the_slash_crescent_is_thickest_at_the_blade_and_never_fills_the_middle() {
    assert_eq!(slash_inner(0.0, SLASH_GLOW, 1.0), 1.0);
    let (light, heavy) = (
        slash_inner(1.0, SLASH_GLOW, 1.0),
        slash_inner(1.0, SLASH_GLOW, 1.5),
    );
    assert!(light < 0.5 && heavy < light, "{light} {heavy}");
    assert!(heavy >= 0.15 && slash_inner(1.0, SLASH_GLOW, 9.0) >= 0.15);
    // 밝은 날은 빛 띠보다 훨씬 가늘다(바깥 변을 따라가는 선).
    assert!(1.0 - slash_inner(1.0, SLASH_EDGE, 1.0) < (1.0 - light) * 0.4);
}

/// 0142 구운 불꽃: 밑동은 그릇에 붙어 가만히, 끝으로 갈수록 크게 일렁인다 — 몫은 늘 음수 쪽(풀의 느린 바람과 다른 박자)이고
/// 법선 칸에 실으면 0보다 크다(0은 "법선 없음"으로 읽힐 수 있다).
#[test]
fn a_baked_flame_flickers_at_the_tip_and_holds_at_the_bowl() {
    assert_eq!(flame_sway(1.0, 1.0, 1.6), 0.0);
    let (mid, tip) = (flame_sway(1.3, 1.0, 1.6), flame_sway(1.6, 1.0, 1.6));
    assert!(tip < mid && mid < 0.0, "{mid} {tip}");
    assert!(1.0 + tip > 0.0 && 1.0 + flame_sway(9.0, 1.0, 1.6) > 0.0);
    // 높이가 없는 부위(납작한 빛)도 나눗셈에서 터지지 않는다.
    assert!(flame_sway(1.0, 1.0, 1.0).is_finite());
}

/// 0142 뿌리 가시: 밑동은 땅(y = 0)에 붙고 위로 갈수록 가늘어지며 끝이 가장 높다 — 솟는 동안(높이 0에 가까워도) 면이 뒤집히지 않는다.
#[test]
fn a_root_spike_tapers_from_a_wide_foot_to_a_point() {
    let (body, tip) = spike_faces(0.2, 0.09, 1.0, 0.4, vec3(0.1, 0.0, 0.0));
    assert_eq!((body.len(), tip.len()), (8, 4));
    let foot: Vec<Vec3> = body
        .iter()
        .flatten()
        .copied()
        .filter(|p| p.y == 0.0)
        .collect();
    assert!(!foot.is_empty());
    for p in &foot {
        assert!((p.x.abs() - 0.2).abs() < 1e-6 && (p.z.abs() - 0.2).abs() < 1e-6);
    }
    let top = tip.iter().flatten().map(|p| p.y).fold(f32::MIN, f32::max);
    assert!((top - 1.4).abs() < 1e-6, "{top}");
    // 목은 밑동보다 가늘다(기운 만큼 옆으로 밀린 것은 빼고 잰다).
    for p in body.iter().flatten().filter(|p| p.y == 1.0) {
        assert!((p.x - 0.1).abs() <= 0.09 + 1e-6 && p.z.abs() <= 0.09 + 1e-6);
    }
    let (low, _) = spike_faces(0.2, 0.09, 0.02, 0.0, Vec3::ZERO);
    assert!(low.iter().flatten().all(|p| p.is_finite()));
}

/// 0142 줍는 것의 몸: 결정은 면 여덟·둥근 덩이는 면 서른둘, 꼭짓점은 준 치수 안에 있고(둥근 덩이는 모두 반지름 위)
/// 면이 찌그러지지 않았다 — 정육면체 대신 쓰는 꼴이라 크기가 어긋나면 빛기둥·발밑 고리와 안 맞는다.
#[test]
fn loot_bodies_are_a_crystal_and_a_round_bead_of_the_asked_size() {
    let octa = octa_faces(vec2(0.15, 0.1), 0.3, 0.2);
    assert_eq!(octa.len(), 8);
    for t in &octa {
        let area = (t[1] - t[0]).cross(t[2] - t[0]).length();
        assert!(area > 1e-4, "a collapsed face");
        for p in t {
            assert!(p.x.abs() <= 0.15 + 1e-6 && p.z.abs() <= 0.1 + 1e-6);
            assert!(p.y <= 0.3 + 1e-6 && p.y >= -0.2 - 1e-6);
        }
    }
    // 위·아래 길이가 다르면 위쪽이 더 길다(조각 — 종 꼴도 상자도 아니게).
    let top = octa.iter().flatten().map(|p| p.y).fold(f32::MIN, f32::max);
    let low = octa.iter().flatten().map(|p| p.y).fold(f32::MAX, f32::min);
    assert!((top - 0.3).abs() < 1e-6 && (low + 0.2).abs() < 1e-6);
    let ball = ball_faces(0.17);
    assert_eq!(ball.len(), 32);
    for t in &ball {
        assert!((t[1] - t[0]).cross(t[2] - t[0]).length() > 1e-4);
        for p in t {
            assert!((p.length() - 0.17).abs() < 1e-5, "off the sphere: {p}");
        }
    }
}

/// 0141 휘두름의 초승달: 가로 베기는 칼이 지나간 쪽에서 시작해 머리가 반대쪽 끝에 닿고(오른쪽 → 왼쪽 = 작은 각에서 큰 각으로),
/// 꼬리는 부채꼴 밖으로 나가지 않는다. 0195: 활성 뒤에는 꼬리가 머리를 따라잡아 휘두른 쪽으로 사라지고, 세로(가운데)는 머리가
/// 가운데에 있고 양 끝에서부터 가운데로 줄어 사라진다.
#[test]
fn the_slash_crescent_follows_the_blade_and_stays_inside_the_arc() {
    use crate::weapons::Sweep;
    let (yaw, arc) = (0.3f32, 2.0f32);
    for q in [0.0, 0.3, 0.7, 1.0] {
        for gone in [0.0, 0.5, 1.0] {
            for sw in [Sweep::RightToLeft, Sweep::LeftToRight, Sweep::Center] {
                for (tail, head) in slash_arcs(yaw, arc, sw, q, gone) {
                    for a in [tail, head] {
                        assert!((a - yaw).abs() <= arc * 0.5 + 1e-4, "{sw:?} {q}: {a}");
                    }
                }
            }
        }
    }
    let r2l = |q, g| slash_arcs(yaw, arc, Sweep::RightToLeft, q, g)[0];
    assert!(
        (r2l(0.0, 0.0).1 - (yaw - 1.0)).abs() < 1e-5
            && (r2l(1.0, 0.0).1 - (yaw + 1.0)).abs() < 1e-5
    );
    let l2r = |q, g| slash_arcs(yaw, arc, Sweep::LeftToRight, q, g)[0];
    assert!(l2r(1.0, 0.0).1 < l2r(0.0, 0.0).1);
    // 활성 뒤: 머리는 그 자리, 꼬리가 휘두른 쪽(머리 쪽)으로 다가가 끝에 하나가 된다.
    let pair: [&dyn Fn(f32, f32) -> (f32, f32); 2] = [&r2l, &l2r];
    for f in pair {
        let (a, b, c) = (f(1.0, 0.0), f(1.0, 0.5), f(1.0, 1.0));
        assert!(a.1 == b.1 && b.1 == c.1);
        assert!((b.0 - b.1).abs() < (a.0 - a.1).abs() && (c.0 - c.1).abs() < 1e-5);
    }
    // 세로: 머리 = 바라보는 쪽, 꼬리 = 양 끝 — 펴졌다가 양 끝에서부터 줄어든다.
    let mid = |q, g| slash_arcs(yaw, arc, Sweep::Center, q, g);
    let full = mid(1.0, 0.0);
    assert_eq!(full.len(), 2);
    assert!(full.iter().all(|(_, h)| *h == yaw));
    assert!((full[0].0 - (yaw + 1.0)).abs() < 1e-5 && (full[1].0 - (yaw - 1.0)).abs() < 1e-5);
    let spread = |v: Vec<(f32, f32)>| (v[0].0 - v[1].0).abs();
    assert!(spread(mid(0.1, 0.0)) < spread(full.clone()));
    assert!(spread(mid(1.0, 0.5)) < spread(full) && spread(mid(1.0, 1.0)) < 1e-5);
}

fn with_key<T>(key: bool, f: impl FnOnce() -> T) -> T {
    let saved = look();
    set_look(Look {
        toon: true,
        key,
        ..saved
    });
    let out = f();
    set_look(saved);
    out
}

/// 0140 빛 대비: 달빛 받는 바닥의 밝기는 그대로 두고 그늘만 어둡게 — 빛 : 그늘이 2.2배를 넘는다(예전 1.8배).
/// 그늘은 검정이 아니라 남보라(파랑이 가장 크다, 0037).
#[test]
fn key_light_darkens_the_shade_not_the_lit_floor() {
    let floor = |key: bool, gate: f32| {
        with_key(key, || {
            MOON_GATE.with(|g| g.set(gate));
            let c = lit(Vec3::ZERO, Vec3::Y, &[]);
            MOON_GATE.with(|g| g.set(1.0));
            c
        })
    };
    let (old_lit, new_lit) = (floor(false, 1.0), floor(true, 1.0));
    let (old_shade, new_shade) = (floor(false, 0.0), floor(true, 0.0));
    assert!(
        (new_lit.y / old_lit.y - 1.0).abs() < 0.06,
        "{new_lit} vs {old_lit}"
    );
    assert!(old_lit.y / old_shade.y < 2.0);
    assert!(new_lit.y / new_shade.y > 2.2, "{new_lit} / {new_shade}");
    assert!(new_shade.z > new_shade.x && new_shade.z > new_shade.y);
}

/// 0140: 캐릭터 그림자(가림판)의 진하기 = 구운 그림자의 진하기 — 둘이 다르면 그림자가 두 가지로 보인다.
#[test]
fn the_actor_shadow_is_as_dark_as_the_baked_shadow() {
    for key in [false, true] {
        with_key(key, || {
            let open = lit(Vec3::ZERO, Vec3::Y, &[]);
            MOON_GATE.with(|g| g.set(0.0));
            let shade = lit(Vec3::ZERO, Vec3::Y, &[]);
            MOON_GATE.with(|g| g.set(1.0));
            let want = 1.0 - shade.y / open.y;
            assert!(
                (floor_shade() - want).abs() < 0.01,
                "key {key}: {}",
                floor_shade()
            );
        });
    }
}

/// 0140: 그늘에 선 배우는 달빛을 덜 받지만 다 잃지는 않는다(그늘 속 적도 읽혀야 한다), 가림 지도가 없으면(개발 아레나·인형) 그대로.
#[test]
fn an_actor_in_a_baked_shadow_gets_less_moon_but_never_none() {
    assert_eq!(actor_moon(Vec3::ZERO), 1.0);
    // 20m 마당, 달 쪽(-x, +z 앞)으로 높이 6m 벽 — 그 뒤(달 반대쪽)는 그늘.
    let mut o = crate::shade::Occluders::new(vec2(-10.0, -10.0), 0.25, 80, 80);
    for j in 0..80 {
        for i in 0..80 {
            o.raise(i, j, 0.0);
        }
    }
    let l = LIGHT_DIR.normalize();
    let wall = vec2(l.x, l.z).normalize() * 2.0;
    o.raise_box(wall - vec2(1.5, 1.5), wall + vec2(1.5, 1.5), 6.0);
    set_actor_shade(Some(std::rc::Rc::new(o)));
    let shaded = actor_moon(Vec3::ZERO);
    let open =
        actor_moon(vec3(-wall.x * 4.0, 0.0, -wall.y * 4.0) + vec3(wall.y, 0.0, -wall.x) * 3.0);
    set_actor_shade(None);
    assert_eq!(shaded, ACTOR_SHADE_MIN);
    assert_eq!(open, 1.0);
    assert!(ACTOR_SHADE_MIN >= 0.3);
}

/// 0124: 빛줄기 기둥 안에 선 몸은 밖보다 뚜렷이 밝고(땅속 달빛 0.4에서도), 위를 보는 면이 더 밝다 — 높이로 줄지 않는다.
#[test]
fn a_light_shaft_lights_whoever_stands_in_it() {
    set_moonlight(0.4);
    let shaft = crate::stage::Light {
        pos: vec3(0.0, 1.0, 0.0),
        color: Color::new(0.78, 0.82, 1.0, 1.0),
        radius: crate::stage::SHAFT_R,
        shaft: true,
    };
    let side = vec3(1.0, 0.0, 0.0);
    let sum = |v: Vec3| v.x + v.y + v.z;
    let inside = sum(lit(vec3(0.2, 1.2, 0.0), side, &[shaft]));
    let outside = sum(lit(vec3(3.0, 1.2, 0.0), side, &[shaft]));
    assert!(inside > outside * 1.5, "{inside} vs {outside}");
    let head = sum(lit(vec3(0.2, 1.8, 0.0), Vec3::Y, &[shaft]));
    assert!(head > inside, "the top catches more");
    let high = sum(lit(vec3(0.2, 4.0, 0.0), side, &[shaft]));
    assert!((high - inside).abs() < 1e-4, "a column, not a bulb");
    set_moonlight(1.0);
}

/// 0091(사장 "문은 투명화되지 않아서 시야를 가림"): 닫힌 문이 카메라와 플레이어 사이에 있으면 가림으로 잡힌다(지형 덩어리와 같은 판정),
/// 문 위쪽(높은 땅 위의 문 꼭대기)을 지나는 시선도. 다 열린 문은 상자가 없다.
#[test]
fn a_closed_gate_between_camera_and_player_counts_as_an_occluder() {
    let (mut run, _) = crate::stage::StageRun::start(&crate::stage::sanctuary::DEF);
    let (g, c) = run.level.gate.unwrap();
    let b = gate_box(&run).expect("closed at the start");
    // 문 안쪽 2m에 선 플레이어, 문 바깥 위에서 내려다보는 카메라(락온 숄더뷰가 문을 등지고 물러섰을 때).
    let player = vec3(c.x, c.y, g.min.z - 2.0);
    let cam = vec3(c.x, c.y + 5.0, g.max.z + 1.5);
    let pts = crate::camera::view_points(player, PLAYER_HEIGHT, PLAYER_RADIUS + 0.15, cam, None);
    assert!(!crate::camera::occluders(&pts, cam, &[b]).is_empty());
    // 문 꼭대기 바로 아래를 지나는 시선(땅 위 4.3m — 상자를 0에 두면 4.5m에서 끝나 놓쳤다): 상자가 땅에 붙어 있어야 잡힌다.
    let head = vec3(c.x, c.y + 4.3, g.min.z - 0.1);
    let low_cam = vec3(c.x, c.y + 4.3, g.max.z + 3.0);
    assert!(!crate::camera::occluders(&[head], low_cam, &[b]).is_empty());
    run.gate_open = GATE_TIME;
    assert!(gate_box(&run).is_none(), "an open gate hides nothing");
}

/// 0073: 예고 동안 동작은 정점까지 들어 올리고(`WINDUP_REACH`), 버티다가, 마지막 `WINDUP_SNAP`초에 내리쳐
/// 예고가 끝나는 틱(= 맞는 틱)에 내리친 자세 — 맞음이 그림보다 먼저 오지 않는다.
#[test]
fn a_windup_rises_holds_at_the_peak_then_snaps_down_on_the_hit_tick() {
    let (dur, peak, impact) = (0.9, 0.9, 1.0);
    assert_eq!(windup_clock(0.0, dur, dur, peak, impact), 0.0);
    assert!((windup_clock(dur * WINDUP_REACH, dur, dur, peak, impact) - peak).abs() < 1e-4);
    let hold = dur - WINDUP_SNAP - 0.01;
    assert!(
        (windup_clock(hold, dur, dur, peak, impact) - peak).abs() < 1e-4,
        "holds"
    );
    assert!(
        (windup_clock(dur, dur, dur, peak, impact) - impact).abs() < 1e-4,
        "struck on the hit tick"
    );
    // 늘 앞으로만(되감기 없음).
    let mut last = -1.0;
    for i in 0..=90 {
        let c = windup_clock(dur * i as f32 / 90.0, dur, dur, peak, impact);
        assert!(c >= last - 1e-5);
        last = c;
    }
    // 짧은 예고도 내리침 시간이 예고의 1/4을 넘지 않는다.
    assert!((windup_clock(0.2 - 0.05 - 1e-3, 0.2, 0.2, peak, impact) - peak).abs() < 0.02);
}

/// 0073: 내리치는 열쇠 표의 동작은 모델에 있고, 정점 < 맞음 < 동작 길이.
#[test]
fn strike_keys_name_real_clips_in_order() {
    for &(model, clip, peak, impact) in STRIKE_KEYS {
        let bytes = crate::models::bytes(model).unwrap_or_else(|| panic!("{model} missing"));
        let m = crate::model::Model::from_bytes(bytes).unwrap();
        let a = m
            .anim(clip)
            .unwrap_or_else(|| panic!("{model} has no {clip}"));
        let len = m.anims[a].duration;
        assert!(
            0.0 < peak && peak < impact && impact < len,
            "{model}/{clip}"
        );
    }
}

/// 0389 빈 자리의 몸: 돌지 않는 빈 자리(`empty_seat.glb`)의 등받이는 북쪽(-z — 깊은 쪽, 회색 상자의 자리)이고 앉음돌보다 높다.
/// 매듭(`knot.glb`)의 조이기 `pull`은 줄이 팽팽해지는 초(`KNOT_PULL_SNAP`) 뒤에 튕겨 펴지는 몫이 남는다.
#[test]
fn the_empty_seat_leans_north_and_the_knot_snaps_inside_its_pull() {
    let m =
        crate::model::Model::from_bytes(crate::models::bytes("empty_seat").expect("seat")).unwrap();
    let mut pose = Vec::new();
    m.pose(None, 0.0, &mut pose);
    let centre = |name: &str| {
        let n = m.node(name).expect(name);
        let g = m.nodes[n].mesh.expect("mesh");
        let pts = &m.meshes[g].pos;
        let sum = pts
            .iter()
            .map(|p| pose[n].transform_point3(*p))
            .fold(Vec3::ZERO, |a, b| a + b);
        let top = pts
            .iter()
            .map(|p| pose[n].transform_point3(*p).y)
            .fold(f32::MIN, f32::max);
        (sum / pts.len() as f32, top)
    };
    let (back, back_top) = centre("seat_back");
    let (stone, stone_top) = centre("seat_stone");
    assert!(
        back.z < stone.z - 0.5,
        "the backrest stands north of the seat"
    );
    assert!(back_top > stone_top + 0.5);
    let k = crate::model::Model::from_bytes(crate::models::bytes("knot").expect("knot")).unwrap();
    let pull = k.anim("pull").expect("pull");
    assert!(k.anims[pull].duration > KNOT_PULL_SNAP + 0.1);
    assert!(KNOT_WORN_MIN > 0.3 && KNOT_WORN_MIN < 1.0);
}

/// 0387 쥔 것의 몸: 모델의 손가락 `finger_<k>`는 저마다 `GRASP_FINGER_BEARINGS`의 방위를 가리키고(몸은 돌지 않는다), 끝이
/// `GRASP_TIP_R`보다 조금 바깥이라 쥔 줄의 띠가 손가락 끝 밑에서 끝난다. 뿌리의 안쪽 마지막 구역의 마디 다섯은 손에서 보아 그 방위
/// 다섯에 하나씩 놓인다 — 줄의 손가락 번호가 무엇이든 마디마다 제 손가락이 하나(`grasp_finger_at`).
#[test]
fn the_grasp_fingers_point_at_the_inner_knots() {
    use crate::stage::{StageRun, STAGES};
    let m =
        crate::model::Model::from_bytes(crate::models::bytes("grasp").expect("grasp.glb")).unwrap();
    let bearing = |d: Vec3| (d.x.atan2_d(-d.z).to_degrees() + 360.0) % 360.0;
    let gap = |a: f32, b: f32| ((a - b + 540.0) % 360.0 - 180.0).abs();
    let mut pose = Vec::new();
    m.pose(None, 0.0, &mut pose);
    for (k, &want) in GRASP_FINGER_BEARINGS.iter().enumerate() {
        let n = m.node(&format!("finger_{k}")).expect("a finger");
        // 손가락 끝 = 손의 가운데에서 가장 먼 점.
        let tip = (0..m.nodes.len())
            .filter(|&i| m.is_under(i, n))
            .filter_map(|i| m.nodes[i].mesh.map(|g| (pose[i], g)))
            .flat_map(|(at, g)| m.meshes[g].pos.iter().map(move |p| at.transform_point3(*p)))
            .max_by(|a, b| vec2(a.x, a.z).length().total_cmp(&vec2(b.x, b.z).length()))
            .expect("finger mesh");
        assert!(
            gap(bearing(tip), want) < 1.5,
            "finger_{k} points at {:.0}° (want {want})",
            bearing(tip)
        );
        let far = vec2(tip.x, tip.z).length();
        assert!(
            far > GRASP_TIP_R + 0.05 && far < GRASP_TIP_R + 1.5,
            "finger_{k} reaches {far:.2}m"
        );
    }
    let (run, w) = StageRun::start(STAGES[5]);
    let hand = w.enemies[run.boss.expect("the keeper")].pos;
    let mut took = [false; crate::tuning::GRASP_FINGERS];
    for r in w.roots.iter().filter(|r| r.finger.is_some()) {
        let d = r.knot - hand;
        let k = grasp_finger_at(d);
        assert!(
            gap(bearing(d), GRASP_FINGER_BEARINGS[k]) < 3.0,
            "a knot at {:.0}°",
            bearing(d)
        );
        assert!(!took[k], "two knots on finger_{k}");
        took[k] = true;
        assert!(
            vec2(d.x, d.z).length() > GRASP_TIP_R + 1.0,
            "the held line shows between knot and fingertip"
        );
    }
    assert_eq!(took, [true; crate::tuning::GRASP_FINGERS]);
}

/// 2026-11-06: 예고는 땅 높낮이를 따라 그린다 — 높은 칸 위의 점은 그 칸 높이로, 벽·격자 밖은 적의 발 높이로.
#[test]
fn telegraphs_drape_over_the_ground_steps() {
    use crate::ground::{Cell, Ground};
    // 2×1 칸(칸 2m): 왼쪽 0m, 오른쪽 1m 턱. 가운데 = 원점.
    let g = Ground::new(2, 1, 2.0, vec![Cell::Flat(0.0), Cell::Flat(1.0)]);
    let d = Drape { ground: Some(&g) };
    assert!((d.at(-1.0, 0.0, 0.0, 0.0).y - 0.0).abs() < 1e-5);
    assert!(
        (d.at(1.0, 0.0, 0.0, 0.0).y - 1.0).abs() < 1e-5,
        "up on the step"
    );
    assert!(
        (d.at(9.0, 0.0, 0.3, 0.0).y - 0.3).abs() < 1e-5,
        "off the grid: the enemy's feet"
    );
    let flat = Drape { ground: None };
    assert!((flat.at(1.0, 0.0, 0.5, 0.02).y - 0.52).abs() < 1e-5);
    // 0083: 모든 바닥 표시가 이 길로 — 그림 가운데의 땅 위 높이를 지킨다(발밑 고리 0, 가슴 높이 휘두름 0.9).
    assert!(
        d.rise(vec3(-1.0, 0.0, 0.0)).abs() < 1e-5,
        "a mark at the feet"
    );
    assert!(
        (d.rise(vec3(-1.0, 0.9, 0.0)) - 0.9).abs() < 1e-5,
        "a swing arc at the chest"
    );
    assert!(
        (d.rise(vec3(1.0, 1.05, 0.0)) - 0.05).abs() < 1e-5,
        "standing on the step"
    );
    assert!(
        flat.rise(vec3(0.0, 0.5, 0.0)).abs() < 1e-5,
        "no ground: draw at c.y as before"
    );
    // 0.05 위 고리의 가운데가 낮은 칸이면, 턱 위로 뻗은 쪽은 턱 높이 + 0.05(예전엔 발 높이에 평평하게 그려 턱 속에 묻혔다).
    let up = d.rise(vec3(-1.0, 0.05, 0.0));
    assert!((d.at(1.0, 0.0, 0.05, up).y - 1.05).abs() < 1e-5);
}

/// 0046: 흔한 화면은 테두리 없이 정수 배율로 꽉 차고, 브라우저 창(주소창만큼 낮은 높이)도 테두리가 배율보다 작다.
#[test]
fn haze_is_full_looking_down_in_the_quarter_view_and_gone_in_the_shoulder_view() {
    let quarter = -(35f32.to_radians().sin_d());
    let shoulder = -(19f32.to_radians().sin_d());
    assert_eq!(haze_by_pitch(quarter), 1.0);
    assert_eq!(haze_by_pitch(shoulder), 0.0);
    let mid = haze_by_pitch((quarter + shoulder) * 0.5);
    assert!(mid > 0.0 && mid < 1.0);
}

#[test]
fn the_internal_resolution_fills_the_screen_with_integer_pixels() {
    assert_eq!(fit_internal(1920.0, 1080.0), (640, 360, 3));
    assert_eq!(fit_internal(1280.0, 720.0), (640, 360, 2));
    assert_eq!(fit_internal(3840.0, 2160.0), (640, 360, 6));
    // 0041의 고정 640×360은 이 창에서 ×2(1280×720)라 둘레가 넓게 검었다.
    let (w, h, s) = fit_internal(1920.0, 969.0);
    assert_eq!(s, 3);
    assert!(1920 - w * s < s && 969 - h * s < s, "{w}×{h}×{s}");
    // 20:9 폰·16:10 핸드헬드는 옆·위아래를 더 본다(세로 시야각 그대로).
    assert_eq!(fit_internal(2400.0, 1080.0), (800, 360, 3));
    assert_eq!(fit_internal(1920.0, 1200.0), (640, 400, 3));
    // 세로 폰은 4:3까지만 — 나머지는 테두리.
    let (w, h, _) = fit_internal(1170.0, 2532.0);
    assert!(h * 4 <= w * 3 + 4, "{w}×{h}");
    // 아주 작은 창도 0이 되지 않는다.
    assert!(fit_internal(10.0, 10.0).0 >= 1);
}

/// 0335: 540줄을 고른 720 · 800줄 화면은 배율 1(화면의 화소 그대로 — 고른 것보다 촘촘하고 2배 그리기도 꺼진다)이 아니라 배율 2다.
#[test]
fn a_screen_that_would_fall_to_scale_one_is_lifted_when_it_keeps_two_thirds_of_the_rows() {
    let fit = |w: f32, h: f32, lift: bool| fit_internal_rows(w, h, 540.0, lift, false);
    // 옛 길: 720줄 화면은 720줄 그대로.
    assert_eq!(fit(1280.0, 720.0, false), (1280, 720, 1));
    // 올린다: 핸드헬드 720줄 · 800줄(16:10), 4:3의 768줄.
    assert_eq!(fit(1280.0, 720.0, true), (640, 360, 2));
    assert_eq!(fit(1280.0, 800.0, true), (640, 400, 2));
    assert_eq!(fit(1024.0, 768.0, true), (512, 384, 2));
    assert_eq!(fit(1334.0, 750.0, true), (667, 375, 2));
    // 고른 줄 수의 2/3(360줄)를 못 지키는 화면은 그대로 배율 1 — 더 굵게 만들지 않는다.
    assert_eq!(fit(1278.0, 719.0, true).2, 1);
    assert_eq!(fit(960.0, 540.0, true), (960, 540, 1));
    // 폭이 모자라도(360줄의 4:3 = 480) 올리지 않는다.
    assert_eq!(fit(900.0, 720.0, true).2, 1);
    // 이미 배율 2 넘는 화면은 그대로다(1080 · 1200 · 1440줄, 가로 폰).
    for (w, h) in [
        (1920.0, 1080.0),
        (1920.0, 1200.0),
        (2560.0, 1440.0),
        (2532.0, 1170.0),
        (3840.0, 2160.0),
    ] {
        assert_eq!(fit(w, h, true), fit(w, h, false), "{w}×{h}");
        assert!(fit(w, h, true).2 >= 2);
    }
    // 줄 수를 바꿔도 같은 꼴(2/3): 720줄을 고른 1080줄 화면은 올리고(540줄 × 2), 720줄 화면은 그대로다(360줄 < 480줄).
    assert_eq!(
        fit_internal_rows(1920.0, 1080.0, 720.0, true, false),
        (960, 540, 2)
    );
    assert_eq!(
        fit_internal_rows(1280.0, 720.0, 720.0, true, false),
        (1280, 720, 1)
    );
}

/// 0336: 지킴이의 마지막 걸음은 정수 배율을 하나 올린다 — 도트가 한 배 굵어지고 화소 수가 준다. 고른 줄 수의 2/5 아래로는 가지 않는다.
#[test]
fn the_coarse_step_raises_the_scale_by_one_and_stops_at_two_fifths_of_the_rows() {
    let fit = |w: f32, h: f32, coarse: bool| fit_internal_rows(w, h, 540.0, true, coarse);
    // 큰 화면: 540줄 → 360줄(화소 4/9), 1440줄 화면 480줄 → 360줄, 4K 540줄 → 432줄.
    assert_eq!(fit(1920.0, 1080.0, true), (640, 360, 3));
    assert_eq!(fit(2560.0, 1440.0, true), (640, 360, 4));
    assert_eq!(fit(3840.0, 2160.0, true), (768, 432, 5));
    // 작은 화면(0335로 이미 2배): 720줄 → 240줄, 800줄 → 266줄.
    assert_eq!(fit(1280.0, 720.0, true), (426, 240, 3));
    assert_eq!(fit(1280.0, 800.0, true), (426, 266, 3));
    // 배율 1에 남은 화면도 한 번은 굵어진다(540줄 화면 → 270줄).
    assert_eq!(fit(960.0, 540.0, true), (480, 270, 2));
    // 바닥: 216줄(540 × 2/5) 아래로 떨어질 화면은 그대로다 — 높이로도 폭으로도.
    assert_eq!(fit(854.0, 430.0, true), fit(854.0, 430.0, false));
    assert_eq!(fit(500.0, 720.0, true), fit(500.0, 720.0, false));
    // 굵게 그리면 화소가 는 적이 없다(같거나 준다).
    for (w, h) in [
        (1920.0, 1080.0),
        (1280.0, 720.0),
        (844.0, 390.0),
        (2340.0, 1080.0),
    ] {
        let (a, b) = (fit(w, h, false), fit(w, h, true));
        assert!(
            b.0 * b.1 <= a.0 * a.1 && b.2 >= a.2,
            "{w}×{h}: {a:?} → {b:?}"
        );
    }
}

#[test]
fn a_spilled_enemy_leans_the_way_it_slides_then_rocks_back_and_settles() {
    let sway = vec3(1.0, 0.0, 0.0);
    // 처음엔 미끄러지는 쪽으로 크게(머리가 그쪽으로).
    let peak = (1..30)
        .map(|i| lean(sway, i as f32 / 60.0, 0.0, 0.0).x)
        .fold(f32::MIN, f32::max);
    assert!(peak > 0.3, "visible lean: {peak} rad");
    // 그다음 반대로 한 번 흔들린다.
    let back = (15..60)
        .map(|i| lean(sway, i as f32 / 60.0, 0.0, 0.0).x)
        .fold(f32::MAX, f32::min);
    assert!(back < -0.1, "rocks back: {back}");
    // 휘청이 끝날 즈음엔 거의 서 있다.
    assert!(lean(sway, 1.0, 0.0, 0.0).length() < 0.05);
    // 세기가 약하면(가까운 적·보스) 작게.
    let small = (1..30)
        .map(|i| lean(sway * 0.35, i as f32 / 60.0, 0.0, 0.0).x)
        .fold(f32::MIN, f32::max);
    assert!(small < peak * 0.5);
}

/// 0196: 점프 동작은 위 속도로 자리를 고른다 — 뜨는 순간 0, 꼭대기 가운데, 처음 속도로 떨어지면 끝(더 떨어져도 끝에 머문다).
/// 내려찍기는 높이로 — 점프 높이에서 0, 땅에서 1.
#[test]
fn jump_and_plunge_poses_follow_the_body_in_the_air() {
    let v0 = 5.0;
    assert_eq!(jump_phase(v0, v0), 0.0);
    assert!((jump_phase(0.0, v0) - 0.5).abs() < 1e-6);
    assert_eq!(jump_phase(-v0, v0), 1.0);
    assert_eq!(jump_phase(-3.0 * v0, v0), 1.0);
    let mut last = -1.0;
    for k in 0..=20 {
        let vy = v0 - 2.0 * v0 * k as f32 / 20.0;
        let p = jump_phase(vy, v0);
        assert!(p >= last, "the jump pose only goes forward");
        last = p;
    }
    assert_eq!(plunge_phase(1.2, 1.2), 0.0);
    assert_eq!(plunge_phase(0.0, 1.2), 1.0);
    assert!(plunge_phase(0.6, 1.2) > 0.4 && plunge_phase(0.6, 1.2) < 0.6);
}

/// 0196: 렌더가 쓰는 동작 길이·자리는 모델의 동작과 같다(동작을 다시 구우면 여기도).
#[test]
fn render_clip_lengths_match_the_wanderer_model() {
    let m = crate::model::Model::from_bytes(include_bytes!("../../assets/models/wanderer.glb"))
        .unwrap();
    let len = |n: &str| m.anims[m.anim(n).unwrap_or_else(|| panic!("{n}"))].duration;
    for (n, want) in [
        ("jump", JUMP_CLIP),
        ("land", LAND_CLIP),
        ("pickup", PICKUP_CLIP),
        ("parry_push", PARRY_PUSH_CLIP),
        ("plunge_land", PLUNGE_LAND_CLIP),
    ] {
        assert!((len(n) - want).abs() < 0.011, "{n}: {} vs {want}", len(n));
    }
    assert!(PLUNGE_STRIKE < len("plunge") && XBOW_RELEASE < len("xbow_shoot"));
    assert!(CAST_RELEASE < len("cast"));
    // 0202: 패링(방패 밀기)은 헛친 패링이 묶인 동안(`parry.time s`) 내내 돈다.
    assert!(len("parry") + 0.011 >= crate::tuning::Tuning::default()[crate::tuning::P::ParryTime]);
}

/// 0196(사장 "개발 버전처럼 보이는 성의 없는 모션"): 몸의 쪽(엉덩이)이 동작 안에서 어떻게 도는가 —
/// 평타·강타는 정면에서 시작해 정면으로 끝나고(멈추면 서기로 홱 돌지 않게, 이어 치면 같은 자리에서), 한 바퀴를 돌지 않는다(휘돌이·
/// 지팡이 강타·한 줄기처럼 도는 것이 수인 동작 빼고). 돌아서기는 몸이 스스로 돌지 않는다(게임이 쪽을 돌린다). 점프는 엉덩이를 올리지
/// 않는다(게임이 몸을 띄운다). 쇠뇌는 겨누는 쪽(몸이 옆으로 선 채)에서 쏜다.
#[test]
fn wanderer_clips_start_and_end_facing_front_and_do_not_spin() {
    use macroquad::prelude::*;
    let m = crate::model::Model::from_bytes(include_bytes!("../../assets/models/wanderer.glb"))
        .unwrap();
    let hips = m.node("mixamorig:Hips").unwrap();
    let mut rest = Vec::new();
    m.pose(None, 0.0, &mut rest);
    let r0 = Quat::from_mat4(&rest[hips]).inverse();
    let mut pose = Vec::new();
    // 동작의 시각 열한 자리에서 엉덩이 쪽(도, 풀어 이은 것)과 엉덩이 높이.
    let mut track = |name: &str| -> (Vec<f32>, Vec<f32>) {
        let i = m.anim(name).unwrap_or_else(|| panic!("{name}"));
        let d = m.anims[i].duration;
        let (mut ys, mut hs, mut last) = (Vec::new(), Vec::new(), None::<f32>);
        for k in 0..=10 {
            m.pose(Some(i), d * 0.995 * k as f32 / 10.0, &mut pose);
            let f = Quat::from_mat4(&pose[hips]) * r0 * Vec3::Z;
            let mut y = f.x.atan2_d(f.z).to_degrees();
            if let Some(l) = last {
                y = l + (y - l + 540.0).rem_euclid(360.0) - 180.0;
            }
            last = Some(y);
            ys.push(y);
            hs.push(pose[hips].w_axis.y);
        }
        (ys, hs)
    };
    let front = track("parry").0[0];
    let near = |a: f32, b: f32, tol: f32| ((a - b + 540.0).rem_euclid(360.0) - 180.0).abs() < tol;
    for w in crate::weapons::WEAPONS.iter() {
        let mut names: Vec<&str> = w.combo.iter().map(|h| h.anim).collect();
        names.extend(w.heavy.map(|h| h.anim_heavy));
        for n in names {
            let (ys, _) = track(n);
            let spins = matches!(n, "staff_release");
            assert!(
                near(*ys.last().unwrap(), front, 25.0),
                "{n} ends facing {:+.0}°",
                ys[10]
            );
            if !matches!(
                n,
                "heavy"
                    | "hammer_slam"
                    | "staff_release"
                    | "fist_heavy"
                    | "spear_lunge"
                    | "dagger_lunge"
                    | "gs_heavy"
                    | "scythe_heavy"
            ) {
                assert!(near(ys[0], front, 25.0), "{n} starts facing {:+.0}°", ys[0]);
            }
            let (lo, hi) = ys
                .iter()
                .fold((f32::MAX, f32::MIN), |(a, b), y| (a.min(*y), b.max(*y)));
            assert!(
                spins || hi - lo < 200.0,
                "{n} turns {:.0}° — a spin",
                hi - lo
            );
        }
    }
    for n in ["turn_l", "turn_r"] {
        let (ys, _) = track(n);
        assert!(ys.iter().all(|y| near(*y, front, 15.0)), "{n}: {ys:?}");
    }
    let stand = track("idle").1[0];
    for n in ["jump", "land"] {
        let (_, hs) = track(n);
        assert!(
            hs.iter().all(|h| *h <= stand + 0.01),
            "{n} lifts the hips: {hs:?}"
        );
    }
    // 0204(사장 "쇠뇌도 너무 옆으로 돌아서고"): 활쏘기 원본은 몸이 옆으로 섰다 — 쇠뇌는 몸이 정면을 보고 두 손으로 앞에 든다.
    let shoot = track("xbow_shoot").0;
    assert!(
        shoot.iter().all(|y| near(*y, front, 25.0)),
        "the crossbow is aimed facing front: {shoot:?}"
    );
    assert!(
        near(track("xbow_charge").0[10], shoot[0], 20.0),
        "aiming flows into the shot"
    );
}

/// 0196: 쇠뇌는 겨누는 동안·쏘는 순간 앞(모델 +Z)을 본다 — 몸은 옆으로 서도 쇠뇌가 탄이 나가는 쪽을 가리킨다.
#[test]
fn the_crossbow_points_where_the_bolt_goes() {
    use macroquad::prelude::*;
    let m = crate::model::Model::from_bytes(include_bytes!("../../assets/models/wanderer.glb"))
        .unwrap();
    let (grip, node) = (m.node("weapon").unwrap(), m.node("w_crossbow").unwrap());
    let mesh = &m.meshes[m.nodes[node].mesh.unwrap()];
    let mut rest = Vec::new();
    m.pose(None, 0.0, &mut rest);
    let g = rest[grip].w_axis.truncate();
    // 쇠뇌의 앞 = 쉬는 자세에서 쥔 자리에서 가장 먼 정점(활 쪽 끝).
    let far = mesh
        .pos
        .iter()
        .copied()
        .max_by(|a, b| {
            let d = |p: Vec3| rest[node].transform_point3(p).distance(g);
            d(*a).total_cmp(&d(*b))
        })
        .unwrap();
    let mut pose = Vec::new();
    // 겨누기는 끝에(들어 올리는 동안은 옮겨 간다), 쏘기는 처음부터 끝까지.
    for (clip, at) in [
        ("xbow_charge", 0.28),
        ("xbow_shoot", 0.0),
        ("xbow_shoot", XBOW_RELEASE),
        ("xbow_shoot", 0.22),
    ] {
        m.pose(Some(m.anim(clip).unwrap()), at, &mut pose);
        let d = (pose[node].transform_point3(far) - pose[grip].w_axis.truncate()).normalize();
        let yaw = d.x.atan2_d(d.z).to_degrees();
        assert!(
            yaw.abs() < 30.0 && d.y.abs() < 0.5,
            "{clip} at {at}: points {yaw:+.0}° (up {:.2})",
            d.y
        );
    }
}

/// 0197: 뒷걸음은 걷기와 같은 빠르기로 발이 간다 — 발이 가는 빠르기(엉덩이에 대한 발의 앞뒤 폭 × 2 / 주기)에
/// `WALK_BACK_RATE`를 곱하면 걷기와 15% 안(같은 땅 빠르기에서 발이 미끄러지지 않는다).
#[test]
fn walk_back_steps_keep_pace_with_the_ground() {
    let m = crate::model::Model::from_bytes(include_bytes!("../../assets/models/wanderer.glb"))
        .unwrap();
    let (hips, foot) = (
        m.node("mixamorig:Hips").unwrap(),
        m.node("mixamorig:LeftFoot").unwrap(),
    );
    let mut pose = Vec::new();
    let mut pace = |n: &str| {
        let i = m.anim(n).unwrap();
        let d = m.anims[i].duration;
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for k in 0..=40 {
            m.pose(Some(i), d * k as f32 / 40.0, &mut pose);
            let z = pose[foot].w_axis.z - pose[hips].w_axis.z;
            lo = lo.min(z);
            hi = hi.max(z);
        }
        2.0 * (hi - lo) / d
    };
    let (walk, back) = (pace("walk"), pace("walk_back"));
    let r = back * WALK_BACK_RATE / walk;
    assert!(
        (r - 1.0).abs() < 0.15,
        "walk {walk:.3} vs back {back:.3} × rate = {r:.2}"
    );
}

/// 0197: 손으로 하는 일의 몸짓 길이는 모델의 동작과 같다.
#[test]
fn gesture_lengths_match_the_model() {
    let m = crate::model::Model::from_bytes(include_bytes!("../../assets/models/wanderer.glb"))
        .unwrap();
    for n in ["pickup", "pull", "reach", "bow_head"] {
        let d = m.anims[m.anim(n).unwrap()].duration;
        assert!(
            (d - gesture_len(n)).abs() < 0.011,
            "{n}: {d} vs {}",
            gesture_len(n)
        );
    }
    assert!(m.anim("dodge_back").is_some());
    assert_eq!(gesture_len("nothing"), 0.0);
}

/// Stage 7 QA 6단계 ③: 고개 숙임 동안 몸은 카메라 쪽에서 `BOW_SIDE` 비낀 옆모습으로 돌았다가(가까운 쪽으로) 끝에 제자리로 —
/// 문(북)을 보고 선 몸은 남동의 카메라에 등을 보이니 동쪽 옆모습으로 돈다. 처음과 끝은 돌지 않는다.
#[test]
fn bowing_turns_the_body_to_a_profile_toward_the_camera_and_back() {
    use std::f32::consts::PI;
    let north = PI;
    let to_cam = 0.61; // 남동(쿼터뷰 35°)
    assert_eq!(bow_turn(0.0, north, to_cam), 0.0);
    assert!(bow_turn(BOW_CLIP, north, to_cam).abs() < 1e-6);
    let mid = bow_turn(0.5, north, to_cam);
    let shown = north + mid;
    let off = ((shown - to_cam + PI).rem_euclid(2.0 * PI) - PI).abs();
    assert!((off - BOW_SIDE).abs() < 1e-4, "{off}");
    assert!(mid < 0.0 && mid.abs() < PI * 0.5, "{mid}");
    // 이미 옆모습이면 거의 돌지 않는다.
    assert!(bow_turn(0.5, to_cam + BOW_SIDE, to_cam).abs() < 1e-4);
}

/// 0231: 활은 왼손의 `bow` 뼈에 들고 활쏘기 원본의 제 동작(`bow_draw`·`bow_shoot`)으로 겨눈다 — 겨누는 동안 화살촉(모델의
/// 가장 앞 정점)은 탄이 나가는 앞을 보고, 활대(가장 위·아래 정점 사이)는 어느 동작에서나 세로로 선다(옆으로 누운 활은 쇠뇌로 읽힌다).
/// 몸은 옆으로 서도 얼굴은 과녁을 본다(사장 "옆으로 서더라도 앞을 바라봐야지" — `look_ahead`).
#[test]
fn the_bow_stands_upright_and_its_arrow_points_where_the_shot_goes() {
    use macroquad::prelude::*;
    let m = crate::model::Model::from_bytes(include_bytes!("../../assets/models/wanderer.glb"))
        .unwrap();
    let (grip, node) = (m.node("bow").unwrap(), m.node("w_bow").unwrap());
    // 화살은 따로 선 조각(0302 `w_bow_arrow` — 활과 같은 뼈): 촉 = 그 조각의 가장 앞 정점.
    let arrow = m.node("w_bow_arrow").unwrap();
    let pick = |n: usize, f: fn(Vec3) -> f32| {
        m.meshes[m.nodes[n].mesh.unwrap()]
            .pos
            .iter()
            .copied()
            .max_by(|a, b| f(*a).total_cmp(&f(*b)))
            .unwrap()
    };
    let (tip, top, bottom) = (
        pick(arrow, |p| p.z),
        pick(node, |p| p.y),
        pick(node, |p| -p.y),
    );
    let head = m.node("mixamorig:Head").unwrap();
    let mut rest = Vec::new();
    m.pose(None, 0.0, &mut rest);
    let face = rest[head].inverse().transform_vector3(Vec3::Z); // 쉬는 자세의 얼굴 앞(모델 +Z)
    let mut pose = Vec::new();
    for (clip, at, aims) in [
        ("bow_draw", 0.28, true),
        ("bow_shoot", 0.0, true),
        ("bow_shoot", XBOW_RELEASE, true),
        ("bow_shoot", 0.22, true),
        ("idle", 0.5, false),
        ("walk", 0.3, false),
        ("run", 0.2, false),
    ] {
        m.pose(Some(m.anim(clip).unwrap()), at, &mut pose);
        let at_ = |p: Vec3| pose[node].transform_point3(p);
        let d = (pose[arrow].transform_point3(tip) - pose[grip].w_axis.truncate()).normalize();
        let yaw = d.x.atan2_d(d.z).to_degrees();
        let limb = (at_(top) - at_(bottom)).normalize();
        assert!(
            !aims || (yaw.abs() < 30.0 && d.y.abs() < 0.5),
            "{clip} at {at}: arrow points {yaw:+.0}° (up {:.2})",
            d.y
        );
        if aims {
            let f = pose[head].transform_vector3(face);
            let look = f.x.atan2_d(f.z).to_degrees();
            assert!(
                look.abs() < 30.0,
                "{clip} at {at}: looks {look:+.0}° away from the shot"
            );
        }
        assert!(
            limb.y.abs() > 0.8,
            "{clip} at {at}: the bow lies down {limb:?}"
        );
    }
}

/// 0302(사장 "게임상에서는 너무 작으니 잘 안보임"): 활은 몸에 견줘 크고(키 1.4의 여덟 할 남짓) 굵다(활대 지름 8 cm 위 — 쿼터뷰의
/// 한 화소 반), 시위와 손잡이 사이가 뚫려 있다. 쥔 자세: 서 있을 때는 몸 옆에 세워 들어(활대가 위로 · 아래 끝이 땅에 박히지 않는다)
/// 활의 넓은 면이 앞뒤를 보고, 걷고 달릴 때는 눕혀 들어(활대가 앞뒤로) 넓은 면이 하늘을 본다 — 위에서 보는 쿼터뷰에 D 꼴이 보인다.
#[test]
fn the_bow_is_big_enough_to_read_and_is_carried_where_the_quarter_view_sees_it() {
    use macroquad::prelude::*;
    let m = crate::model::Model::from_bytes(crate::models::bytes("wanderer").unwrap()).unwrap();
    let node = m.node("w_bow").unwrap();
    let mesh = &m.meshes[m.nodes[node].mesh.unwrap()];
    let span = |f: fn(Vec3) -> f32| {
        let v: Vec<f32> = mesh.pos.iter().map(|p| f(*p)).collect();
        v.iter().copied().fold(f32::MIN, f32::max) - v.iter().copied().fold(f32::MAX, f32::min)
    };
    // 조각의 제 축(쥔 자리로 돌리기 전): 활대 = y, 배와 시위 = z, 굵기 = x.
    let (tall, deep, thick) = (span(|p| p.y), span(|p| p.z), span(|p| p.x));
    assert!((1.10..=1.25).contains(&tall), "키 {tall}");
    assert!(deep > 0.26, "배에서 시위까지 {deep}");
    assert!(thick > 0.08, "활대 굵기 {thick}");
    let (top, bottom) = {
        let by = |s: f32| {
            mesh.pos
                .iter()
                .copied()
                .max_by(|a, b| (a.y * s).total_cmp(&(b.y * s)))
                .unwrap()
        };
        (by(1.0), by(-1.0))
    };
    let mut pose = Vec::new();
    for (clip, hold, at) in [
        ("idle", "hold_bow", 0.0),
        ("idle", "hold_bow", 0.9),
        ("walk", "hold_bow_walk", 0.2),
        ("run", "hold_bow_walk", 0.3),
    ] {
        assert_eq!(
            crate::anim::carry_of(crate::weapons::Id::Bow, clip),
            Some(hold)
        );
        let mut l = m.locals(m.anim(clip), at);
        for (n, v) in m.overlay_nodes(m.anim(hold).unwrap(), 0.0, &l.clone()) {
            l[n] = v;
        }
        m.pose_from_locals(&l, &[], &mut pose);
        let (a, b) = (
            pose[node].transform_point3(top),
            pose[node].transform_point3(bottom),
        );
        let limb = (a - b).normalize();
        // 활의 넓은 면이 보는 쪽 = 굵기의 축(조각의 x).
        let face = pose[node].transform_vector3(Vec3::X).normalize();
        assert!(a.y.min(b.y) > 0.02, "{clip}: 끝이 땅에 박힌다 {a} {b}");
        if hold == "hold_bow" {
            assert!(limb.y > 0.9, "{clip}: 세워 든다 {limb}");
            assert!(face.z.abs() > 0.7, "{clip}: 넓은 면이 앞뒤를 본다 {face}");
        } else {
            assert!(limb.z > 0.8, "{clip}: 앞뒤로 눕혀 든다 {limb}");
            assert!(face.y.abs() > 0.8, "{clip}: 넓은 면이 하늘을 본다 {face}");
        }
        // 몸의 왼쪽 바깥(모델 +x)에 든다 — 몸에 묻히지 않게.
        assert!((a.x + b.x) * 0.5 > 0.2, "{clip}: 몸 옆 {a} {b}");
    }
}

/// 0302: 메긴 화살(`nock` 부위)은 활의 것 하나뿐이고 모델에 있다 — 당기는 동안과 쏘기의 놓기 전 · 다시 당긴 뒤에만 보이고, 서기 ·
/// 걷기 · 달리기에서는 감춰진다(든 무기가 활이어도). 다른 무기를 들면 늘 감춰진다. 아이템 그림은 `node` 조각만이라 화살이 없다.
#[test]
fn the_nocked_arrow_shows_only_while_drawing_and_aiming() {
    use crate::weapons::{Id, WEAPONS};
    let m = crate::model::Model::from_bytes(crate::models::bytes("wanderer").unwrap()).unwrap();
    let with: Vec<_> = WEAPONS.iter().filter(|w| !w.nock.is_empty()).collect();
    assert_eq!(with.len(), 1);
    assert_eq!((with[0].id, with[0].nock), (Id::Bow, "w_bow_arrow"));
    let (arrow, bow) = (m.node("w_bow_arrow").unwrap(), m.node("w_bow").unwrap());
    assert!(
        !m.is_under(arrow, bow),
        "화살은 활 조각 밑이 아니다(아이템 그림에 들지 않게)"
    );
    let hidden = |weapon: Id, nocked: bool| {
        let mut hide = Vec::new();
        super::hide_unheld(&m, weapon, None, false, nocked, &mut hide);
        (
            hide.iter().any(|(n, ..)| *n == arrow),
            hide.iter().any(|(n, ..)| *n == bow),
        )
    };
    assert_eq!(hidden(Id::Bow, true), (false, false));
    assert_eq!(hidden(Id::Bow, false), (true, false));
    assert_eq!(hidden(Id::Sword, true), (true, true));
    use crate::anim::{nocked, BOW_RENOCK, XBOW_RELEASE};
    assert!(nocked("bow_draw", 0.0) && nocked("bow_draw", 0.3));
    assert!(nocked("bow_shoot", 0.0) && nocked("bow_shoot", crate::anim::XBOW_HOLD_AT));
    assert!(!nocked("bow_shoot", XBOW_RELEASE + 0.01) && !nocked("bow_shoot", BOW_RENOCK - 0.01));
    for clip in ["idle", "walk", "run", "xbow_shoot", "throw", "ult_rain"] {
        assert!(!nocked(clip, 0.0), "{clip}");
    }
}

/// 0396: 천 쓴 것은 천을 쓴 동안 뿔과 귀(`crown`)를, 벗겨진 뒤에는 천(`veil`)을 감춘다 — 둘은 서로 밑이 아니고, 머리와 눈은 늘 남는다.
#[test]
fn the_cloth_hides_the_horns_and_losing_it_brings_them_back() {
    let m = crate::model::Model::from_bytes(crate::models::bytes("shrouded").unwrap()).unwrap();
    let part = |veiled| m.node(super::veil_part(veiled)).unwrap();
    let (horns, cloth) = (part(true), part(false));
    assert!(m.is_under(m.node("crown_geo").unwrap(), horns));
    assert!(m.is_under(m.node("veil_geo").unwrap(), cloth));
    assert!(!m.is_under(horns, cloth) && !m.is_under(cloth, horns));
    for keep in ["head_geo", "glow_eye"] {
        let n = m.node(keep).unwrap();
        assert!(!m.is_under(n, horns) && !m.is_under(n, cloth), "{keep}");
    }
}

/// 0258 O2: 모델마다 한 번 꺼낸 빛 값(`LitCtx`)의 가장자리 빛이 정점마다 룩을 읽던 셈과 같다.
#[test]
fn lit_ctx_rim_matches_the_per_vertex_reads() {
    let mut k = look();
    k.rim = 0.7;
    k.eye = vec3(3.0, 6.0, 9.0);
    set_look(k);
    let ctx = super::light::LitCtx::now();
    for (p, n) in [
        (Vec3::ZERO, Vec3::Y),
        (vec3(1.0, 0.5, -2.0), vec3(0.6, 0.0, 0.8)),
        (vec3(-4.0, 1.2, 3.0), vec3(0.0, -1.0, 0.0)),
    ] {
        assert_eq!(ctx.rim(p, n), super::light::rim(p, n, k));
    }
    set_look(Look::default());
}

/// 0277: 키운 작은 것들도 그림이 판정보다 크지 않다(0145 "바깥 변은 닿는 거리") — 던지는 손도끼의 도는 몸 · 빛무리, 땅 내려찍기의
/// 앞머리 폭 · 돌 조각, 던진 방패의 도는 판이 모두 탄의 맞는 반지름(`BOLT_RADIUS` × 그 탄의 크기 배 — 적의 몸 겉에서 잰 거리) 안이다.
/// 옛 그림은 손도끼 0.37 m · 물결 앞머리 0.75 m × 크기 배로 판정(0.35 × 크기 배) 밖이었다.
#[test]
fn enlarged_throws_still_draw_no_wider_than_they_hit() {
    use crate::tuning::BOLT_RADIUS;
    use crate::weapons::{AXE_TOSS, QUAKE_TOSS, SHIELD_TOSS};
    // 손도끼(크기 배는 그림 · 판정에 같이 곱한다 — 배 1에서 견준다).
    let axe: Vec<(Vec3, Vec3)> = AXE_PARTS.iter().map(|(c, s, _)| (*c, *s)).collect();
    let reach = drawn_reach(&axe);
    assert!(
        reach <= BOLT_RADIUS && AXE_GLOW <= BOLT_RADIUS,
        "axe {reach}"
    );
    assert!(reach > 0.3, "big enough to read: {reach}");
    for b in [AXE_TOSS.bolt, AXE_TOSS.charged] {
        assert!(reach * b.scale <= BOLT_RADIUS * b.scale + 1e-6);
    }
    // 땅 내려찍기: 옆으로(앞머리 반 폭 · 돌 조각의 바깥 변).
    let side = QUAKE_ROCKS
        .iter()
        .map(|o| o.abs() + QUAKE_ROCK)
        .fold(QUAKE_HALF, f32::max);
    assert!(side <= BOLT_RADIUS, "quake front {side}");
    assert!(QUAKE_CREST > 2.0 * QUAKE_HALF, "it grew up, not out");
    for b in [QUAKE_TOSS.bolt, QUAKE_TOSS.charged] {
        assert_eq!(b.look, crate::weapons::Look::Quake);
    }
    // 던진 방패: 모델의 방패 부위(쉬는 자세의 경계 구) × 크기 배.
    let m = crate::model::Model::from_bytes(crate::models::bytes("wanderer").unwrap()).unwrap();
    let node = m.node(crate::shield::Id::Pilgrim.def().node).unwrap();
    let (_, r) = m.rest_bounds_under(node).unwrap();
    let drawn = r * SHIELD_SCALE;
    assert!(
        drawn <= BOLT_RADIUS * SHIELD_TOSS.bolt.scale,
        "shield {drawn}"
    );
    // 0300: 1.75배(0.33 m)는 몸통만 한 접시였다 — 든 방패(0.19 m)보다는 크게, 0277이 작다고 본 1.1배(0.21 m)보다도 크게.
    assert!(drawn > 0.23, "big enough to read: {drawn}");
    assert!(drawn < 0.3, "not a platter: {drawn}");
}

/// 0288(사장 2026-11-29 "빛줄기 너머의 공격 효과는 안보이는 문제"): 천장 틈 빛줄기(반투명한데 깊이를 쓰는 기둥)는 프레임의 차례에서
/// 배우 · 남는 빛 · 입자를 다 그린 뒤에 선다 — 앞에 그리면 기둥 너머의 이펙트가 깊이로 가려진다. 다른 반투명한 빛(`stage_glows`)도
/// 배우 뒤(0220).
#[test]
fn light_shafts_come_after_the_effects() {
    let src = include_str!("mod.rs");
    let at = |needle: &str| {
        src.find(needle)
            .unwrap_or_else(|| panic!("{needle} is in the frame"))
    };
    let shafts = at("self.stage_shafts(run, w)");
    for before in [
        "self.player(w, cam, pp, t, &lights, (v.pose, v.watch, v.hand))",
        "self.stage_glows(run, w)",
        "self.marks(w, &v.fx.marks, pp)",
        "self.particles(v, w, t, &lights, cam_right, cam_up)",
    ] {
        assert!(at(before) < shafts, "{before} comes before the shafts");
    }
    // 0399: 옅어진 벽은 그 뒤 — 먼저 그리면 보이지 않는 벽이 깊이로 빛줄기를 자른다.
    assert!(shafts < at("self.faded_terrain(run, &lights)"));
    assert!(
        at("self.player(w, cam, pp, t, &lights, (v.pose, v.watch, v.hand))")
            < at("self.stage_glows(run, w)")
    );
    let props = include_str!("props.rs");
    let glows = &props[props.find("pub(super) fn stage_glows").unwrap()..];
    let glows = &glows[..glows.find("\n    }\n").unwrap()];
    assert!(
        !glows.contains("light_shafts("),
        "the shafts left the glows"
    );
}

/// 0288(사장 2026-11-29 "벽넘어 볼때 벽이 투명해지는 넓이가 더 넓어야 함"): 옅게 그리는 넓이는 몸에서 옆으로 `SEE_THROUGH_HALF`
/// (1.3 m) — 몸 바로 앞의 벽만이 아니라 시선 옆 1 m의 덩어리도 옅어진다. 2 m 밖은 그대로.
#[test]
fn the_see_through_cut_reaches_a_meter_beside_the_body() {
    use crate::tuning::SEE_THROUGH_HALF;
    let player = Vec3::ZERO;
    let cam = vec3(0.0, 3.0, 8.0);
    let pts = crate::camera::view_points(player, PLAYER_HEIGHT, SEE_THROUGH_HALF, cam, None);
    let wall = |x: f32| Aabb {
        min: vec3(x - 0.3, 0.0, 3.0),
        max: vec3(x + 0.3, 3.0, 3.6),
    };
    assert!(
        !crate::camera::occluders(&pts, cam, &[wall(1.0)]).is_empty(),
        "1 m beside"
    );
    assert!(
        !crate::camera::occluders(&pts, cam, &[wall(0.5)]).is_empty(),
        "the gap is filled"
    );
    assert!(
        crate::camera::occluders(&pts, cam, &[wall(2.2)]).is_empty(),
        "far beside stays"
    );
    let old = crate::camera::view_points(player, PLAYER_HEIGHT, PLAYER_RADIUS + 0.15, cam, None);
    assert!(
        crate::camera::occluders(&old, cam, &[wall(1.0)]).is_empty(),
        "the old cut missed it"
    );
}

/// 0300(사장 "각 무기를 들었을때의 포즈가 어울리지 않음. 대검은 어깨에 멘다던지"): 종류 표가 부르는 쥔 자세는 모두 모델에 있고,
/// **부분 동작**이다 — 오른팔 사슬과 무기 뼈의 채널만(받는 팔은 왼팔 사슬만). 온몸 동작을 무기마다 굽지 않아 파일이 늘지 않고,
/// 서기 · 걷기 · 달리기의 몸은 그대로 둔 채 팔만 덮인다.
#[test]
fn carry_stances_are_partial_clips_of_the_weapon_arm() {
    let m = crate::model::Model::from_bytes(crate::models::bytes("wanderer").unwrap()).unwrap();
    let arm = |side: &str| -> Vec<usize> {
        ["Shoulder", "Arm", "ForeArm", "Hand"]
            .iter()
            .map(|b| m.node(&format!("mixamorig:{side}{b}")).unwrap())
            .collect()
    };
    let (weapon, bow) = (m.node("weapon").unwrap(), m.node("bow").unwrap());
    let base = m.locals(m.anim("idle"), 0.0);
    let mut seen = 0;
    for c in crate::weapons::CLASSES {
        for name in c.carry.names().into_iter().filter(|n| !n.is_empty()) {
            let i = m
                .anim(name)
                .unwrap_or_else(|| panic!("{:?}: {name} 없음", c.class));
            let over = m.overlay_nodes(i, 0.0, &base);
            // 활(0302)은 왼손의 `bow` 뼈에 든다 — 그 자세는 왼팔 사슬과 `bow` 뼈만.
            let (side, bone) = if over.iter().any(|(n, _)| *n == bow) {
                ("Left", bow)
            } else {
                ("Right", weapon)
            };
            let mut allowed = arm(side);
            allowed.push(bone);
            assert!(over.iter().any(|(n, _)| *n == bone), "{name}");
            for (n, l) in &over {
                assert!(allowed.contains(n), "{name}: {}", m.nodes[*n].name);
                // 크기는 건드리지 않는다(다른 무기 부위를 감추는 것은 `hide_unheld`의 일).
                assert_eq!(l.2, base[*n].2, "{name}");
            }
            seen += 1;
        }
    }
    assert!(seen >= 6, "대검 · 낫 · 지팡이 · 망치 · 완드 · 활");
    assert_eq!(
        crate::weapons::Class::Bow.def().carry.names(),
        ["hold_bow", "hold_bow_walk", "hold_bow_walk"]
    );
    let i = m.anim("hold_catch").unwrap();
    let left = arm("Left");
    for (n, _) in m.overlay_nodes(i, 0.0, &base) {
        assert!(left.contains(&n), "hold_catch: {}", m.nodes[n].name);
    }
}

/// 0300: 쥔 자세가 그 무기의 것으로 읽힌다 — 서기 위에 덮었을 때 대검의 날은 위 · 뒤 · 바깥으로(어깨에 멘다), 지팡이는 곧게 서 있고
/// (짚는다), 망치는 서 있을 때 머리가 아래로 · 걸을 때 위 뒤로(어깨에), 완드의 끝은 위를 보고, 낫은 앞 아래로 든다. 틀 동작의 서기에서는
/// 모두 앞을 본다. 무기가 가는 쪽 = 손(무기 뼈)에서 그 무기 조각의 가운데로.
#[test]
fn each_carry_stance_points_the_weapon_where_it_should() {
    use macroquad::prelude::*;
    let m = crate::model::Model::from_bytes(crate::models::bytes("wanderer").unwrap()).unwrap();
    let weapon = m.node("weapon").unwrap();
    let base = m.locals(m.anim("idle"), 0.0);
    let mut pose = Vec::new();
    // 그 자세에서 무기 조각 `part`가 가는 쪽(모델 공간: 왼쪽 +x · 위 +y · 앞 +z).
    let mut points = |hold: Option<&str>, part: &str| -> Vec3 {
        let mut l = base.clone();
        if let Some(name) = hold {
            for (n, v) in m.overlay_nodes(m.anim(name).unwrap(), 0.0, &base) {
                l[n] = v;
            }
        }
        m.pose_from_locals(&l, &[], &mut pose);
        let n = m.node(part).unwrap();
        let mesh = &m.meshes[m.nodes[n].mesh.unwrap()];
        let c = mesh.pos.iter().copied().sum::<Vec3>() / mesh.pos.len() as f32;
        (pose[n].transform_point3(c) - pose[weapon].w_axis.truncate()).normalize()
    };
    for part in ["w_greatsword", "w_staff", "w_hammer", "w_wand"] {
        let d = points(None, part);
        assert!(d.z > 0.8, "틀 동작의 서기에서는 앞을 본다 — {part}: {d}");
    }
    let gs = points(Some("hold_greatsword"), "w_greatsword");
    assert!(gs.y > 0.4 && gs.z < -0.4, "대검: 위 · 뒤 {gs}");
    assert!(
        gs.x < -0.15,
        "대검: 바깥(오른쪽)으로 기운다 — 두건을 지나지 않게 {gs}"
    );
    let staff = points(Some("hold_staff"), "w_staff");
    assert!(staff.y > 0.95, "지팡이: 곧게 선다 {staff}");
    assert!(points(Some("hold_staff_walk"), "w_staff").y > 0.95);
    let down = points(Some("hold_hammer"), "w_hammer");
    let up = points(Some("hold_hammer_walk"), "w_hammer");
    assert!(down.y < -0.8, "망치(서기): 머리가 아래 {down}");
    assert!(up.y > 0.4 && up.z < -0.2, "망치(걷기): 어깨에 {up}");
    let wand = points(Some("hold_wand"), "w_wand");
    assert!(wand.y > 0.7, "완드: 끝이 위 {wand}");
    let scythe = points(Some("hold_scythe"), "w_scythe");
    assert!(scythe.y < -0.3 && scythe.z > 0.3, "낫: 앞 아래로 {scythe}");
}

/// 0300(사장 "방패 날리는 모션도 이상하다"): 방패 던지기는 방패 든 왼팔의 동작이다 — 모으는 자리(`TOSS_WINDUP`)에서 왼손이 몸 앞을
/// 가로질러 오른쪽에 감겨 있고, 놓는 자리(`TOSS_RELEASE`)에서 앞으로 나가 있으며, 그 뒤 왼쪽으로 흘러 나간다. 처음과 끝은 서기 자세.
#[test]
fn the_shield_throw_winds_across_the_body_and_releases_forward() {
    use crate::anim::{TOSS_RELEASE, TOSS_WINDUP};
    let m = crate::model::Model::from_bytes(crate::models::bytes("wanderer").unwrap()).unwrap();
    let i = m.anim("shield_throw").expect("shield_throw");
    let (hand, sh) = (
        m.node("mixamorig:LeftHand").unwrap(),
        m.node("mixamorig:LeftArm").unwrap(),
    );
    let mut pose = Vec::new();
    let mut at = |t: f32| -> Vec3 {
        m.pose(Some(i), t, &mut pose);
        pose[hand].w_axis.truncate() - pose[sh].w_axis.truncate()
    };
    let (start, wound, release, after) = (at(0.0), at(TOSS_WINDUP), at(TOSS_RELEASE), at(0.29));
    assert!(
        wound.x < start.x - 0.15,
        "감는다: 손이 오른쪽으로 {start} → {wound}"
    );
    assert!(
        release.z > 0.15 && release.z > start.z + 0.1,
        "놓는다: 손이 앞에 {release}"
    );
    assert!(release.x > wound.x + 0.1, "뿌리친다: 오른쪽 → 앞");
    assert!(after.x > release.x + 0.05, "흘러 나간다: 왼쪽으로 {after}");
    let end = at(m.anims[i].duration * 0.999);
    assert!(
        (end - start).length() < 0.03,
        "서기로 돌아온다 {end} vs {start}"
    );
    assert!(
        m.anims[i].duration > TOSS_RELEASE + 0.2,
        "놓은 뒤의 흐름이 남는다"
    );
}

/// 0300(사장 "방패 날리는 모션도 이상하다 (투사체 포함)"): 던진 방패의 판은 누워서 제 판 안에서 돈다 — 어느 때에도 판의 앞면은
/// 위에서 기운 각(`SHIELD_LEAN`)만큼만 벗어나고, 앞면은 던진 이 쪽으로 기운다(나가는 길은 앞 가장자리가 들리고 돌아올 때는 내려간다). 옛 그림은 판이 선 채 세로축으로
/// 돌았다(동전처럼 — 위에서 보면 날 · 면이 번갈아 보였다).
#[test]
fn the_thrown_shield_lies_flat_and_tips_its_face_to_the_thrower() {
    let m = crate::model::Model::from_bytes(crate::models::bytes("wanderer").unwrap()).unwrap();
    let node = m.node(crate::shield::Id::Pilgrim.def().node).unwrap();
    let face = shield_face(&m, node).unwrap();
    // 판은 얇다: 앞면 쪽의 두께가 판의 지름의 1/3도 안 된다.
    let (c, r) = m.rest_bounds_under(node).unwrap();
    let mut pose = Vec::new();
    m.pose(None, 0.0, &mut pose);
    let thick = m
        .nodes
        .iter()
        .enumerate()
        .filter(|(n, nd)| nd.mesh.is_some() && m.is_under(*n, node))
        .flat_map(|(n, nd)| {
            let mat = pose[n];
            m.meshes[nd.mesh.unwrap()]
                .pos
                .iter()
                .map(move |p| (mat.transform_point3(*p) - c).dot(face).abs())
        })
        .fold(0.0, f32::max);
    assert!(thick < r * 0.67, "thin along its face: {thick} of {r}");
    // 옛 셈(마디의 쉬는 돌림을 되돌리고 x로 90°)은 판을 세웠다 — 앞면이 수평에 가까웠다.
    let old = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2) * m.rest_rotation(node).inverse();
    let stood = (old * face).y.abs();
    assert!(stood < 0.5, "the old draw stood the plate up: {stood}");
    for dir in [Vec3::Z, Vec3::X, vec3(-0.6, 0.0, 0.8), vec3(0.0, 0.0, -1.0)] {
        for k in 0..12 {
            for back in [false, true] {
                let up = thrown_shield_rot(face, dir, back, k as f32 * 0.037) * face;
                let off = up.angle_between(Vec3::Y);
                assert!((off - SHIELD_LEAN).abs() < 1e-3, "lean {off}");
                // 앞면은 던진 이 쪽으로 기운다: 나가는 길은 나는 쪽의 반대(앞 가장자리가 들린다), 돌아오는 길은 나는 쪽.
                let toward = vec3(up.x, 0.0, up.z).normalize().dot(dir);
                assert!(if back { toward > 0.99 } else { toward < -0.99 });
            }
        }
    }
}

/// 0142 · 0301: 색 패스와 법선 패스는 같은 `sway()` 글을 쓴다(한쪽만 고치면 윤곽선이 몸에서 떨어진다) — 물결의 폭도 굽는 쪽의 값과 같다.
#[test]
fn the_color_pass_and_the_normal_pass_move_vertices_the_same_way() {
    let sway = sway_glsl!();
    assert!(terrain::WIND_VS.contains(sway) && post::NORMAL_VS.contains(sway));
    assert!(sway.contains(&format!("swell(w) * {}", crate::scenery::WATER_BOB)));
}

#[test]
fn fire_shadows_follow_the_two_fires_that_reach_where_the_camera_looks() {
    use crate::stage::Light;
    let fire = |x: f32, z: f32, shaft: bool| Light {
        pos: vec3(x, 1.0, z),
        color: WHITE,
        radius: 9.0,
        shaft,
    };
    let cam = |eye: Vec3| {
        Mat4::perspective_rh_gl(0.6, 16.0 / 9.0, 0.1, 100.0)
            * Mat4::look_at_rh(eye, Vec3::ZERO, Vec3::Y)
    };
    let vp = cam(vec3(0.0, 10.0, 10.0));
    // 먼 불 · 가까운 불 · 닿지 않는 불 · 빛줄기(가장 가깝지만 불이 아니다).
    let lights = [
        fire(8.0, 0.0, false),
        fire(2.0, 0.0, false),
        fire(40.0, 0.0, false),
        fire(0.5, 0.0, true),
    ];
    let got = post::pick_fires(&lights, Vec3::ZERO, vp, 0.0);
    // 첫 칸 = 가장 세게 닿는 불(x = 2): 화면 가운데의 오른쪽, 깊이는 카메라 앞쪽 거리, 닿는 거리는 그대로.
    assert!(got[0].x > 0.5 && got[0].x < 0.75, "{:?}", got[0]);
    assert!((got[0].z - 13.43).abs() < 0.2, "{:?}", got[0]);
    assert_eq!(got[0].w, 9.0);
    // 둘째 칸 = 그다음(x = 8) — 더 오른쪽. 닿지 않는 불과 빛줄기는 없다.
    assert!(got[1].x > got[0].x && got[1].w == 9.0, "{:?}", got[1]);
    // 일렁임은 5cm 안이다(박자가 바뀌어도 깊이가 한 뼘도 안 움직인다).
    let later = post::pick_fires(&lights, Vec3::ZERO, vp, 0.5);
    assert!((later[0].z - got[0].z).abs() < 0.11 && later[0] != got[0]);
    // 카메라 뒤의 불은 닿아도 뺀다(화면 자리가 없다) · 닿는 불이 없으면 빈 칸.
    let behind = post::pick_fires(
        &[fire(0.0, 8.0, false)],
        Vec3::ZERO,
        cam(vec3(0.0, 2.0, 3.0)),
        0.0,
    );
    assert_eq!(behind, [Vec4::ZERO; 2]);
    assert_eq!(
        post::pick_fires(&lights[2..], Vec3::ZERO, vp, 0.0),
        [Vec4::ZERO; 2]
    );
}

/// 물에 비친 불빛(0322)의 불 고르기: 불빛 그림자와 같은 잣대로 둥근 빛 둘을 월드 자리 · 닿는 거리 · 빛깔로 싣는다 —
/// 빛줄기와 닿지 않는 불은 빼고, 세기가 0이면 아무 불도 싣지 않는다(수면이 건너뛴다).
#[test]
fn water_reads_the_two_fires_that_reach_where_the_camera_looks() {
    use crate::stage::Light;
    let fire = |x: f32, color: Color, shaft: bool| Light {
        pos: vec3(x, 1.2, 0.0),
        color,
        radius: 9.0,
        shaft,
    };
    let lights = [
        fire(8.0, RED, false),
        fire(2.0, GREEN, false),
        fire(40.0, WHITE, false),
        fire(0.5, WHITE, true),
    ];
    let eye = vec3(0.0, 12.0, 10.0);
    let got = post::water_lights(&lights, Vec3::ZERO, eye, 1.0);
    // 눈과 세기 · 가까운 불(x = 2) · 그다음(x = 8) · 그 둘의 빛깔.
    assert_eq!(got[0], vec4(0.0, 12.0, 10.0, 1.0));
    assert_eq!(got[1], vec4(2.0, 1.2, 0.0, 9.0));
    assert_eq!(got[2], vec4(8.0, 1.2, 0.0, 9.0));
    assert_eq!(got[3], vec4(GREEN.r, GREEN.g, GREEN.b, 0.0));
    assert_eq!(got[4], vec4(RED.r, RED.g, RED.b, 0.0));
    // 닿는 불이 없으면 빈 칸(닿는 거리 0 — 셰이더가 0을 더한다).
    let none = post::water_lights(&lights[2..], Vec3::ZERO, eye, 1.0);
    assert_eq!(none[1..], [Vec4::ZERO; 5]);
    // 끄면(세기 0) 불을 싣지 않는다.
    let off = post::water_lights(&lights, Vec3::ZERO, eye, 0.0);
    assert_eq!(off[0].w, 0.0);
    assert_eq!(off[1..], [Vec4::ZERO; 5]);
    // 마지막 칸은 물에 선 방랑자의 자리 — 불빛을 고르는 쪽은 비워 둔다.
    assert_eq!(got[post::WADER], Vec4::ZERO);
}

/// 물 그물(0324)의 텍스처: 이어 붙고(가장자리의 화소가 맞은편과 이어진다), 그물의 선(0 가까이)과 칸의 속(밝은 값)이 다 있고,
/// 선은 가늘다(화소의 적은 몫) — 넓은 면이 아니라 이어진 가는 선이어야 물빛으로 읽힌다.
#[test]
fn the_ripple_texture_tiles_and_is_a_web_of_thin_lines() {
    let n = terrain::RIPPLE_TEX;
    let px = terrain::ripple_pixels();
    assert_eq!(px.len(), n * n * 4);
    let at = |x: usize, y: usize, ch: usize| px[(y * n + x) * 4 + ch] as i32;
    // 이음매: 맞은편 가장자리와의 차이가 텍스처 안의 이웃 화소 사이의 차이만큼 작다.
    let step = |a: i32, b: i32| (a - b).abs();
    let (mut seam, mut inner) = (0, 0);
    for i in 0..n {
        for ch in 0..2 {
            seam = seam
                .max(step(at(0, i, ch), at(n - 1, i, ch)))
                .max(step(at(i, 0, ch), at(i, n - 1, ch)));
            inner = inner
                .max(step(at(n / 2, i, ch), at(n / 2 - 1, i, ch)))
                .max(step(at(i, n / 2, ch), at(i, n / 2 - 1, ch)));
        }
    }
    assert!(seam <= inner + 8, "이음매 {seam} · 안쪽 {inner}");
    let lines = px.chunks(4).filter(|p| p[0] < 16).count() as f32 / (n * n) as f32;
    let cores = px.chunks(4).filter(|p| p[0] > 110).count() as f32 / (n * n) as f32;
    assert!(lines > 0.04 && lines < 0.30, "선의 몫 {lines}");
    assert!(cores > 0.10, "칸의 속 {cores}");
    // 얼룩(g)은 어두운 곳과 밝은 곳을 다 가진다 — 선이 군데군데 끊긴다.
    let (lo, hi) = px
        .chunks(4)
        .fold((255u8, 0u8), |(lo, hi), p| (lo.min(p[1]), hi.max(p[1])));
    assert!(lo < 50 && hi > 200, "얼룩 {lo}..{hi}");
}

/// 물에 선 방랑자(0324): 발이 고인 물 칸의 바닥에 닿아 있을 때만 고리의 자리를 싣는다 — 물 밖 · 떠 있는 동안 · 지형이 없으면 0.
#[test]
fn the_wader_ring_follows_feet_that_stand_in_water() {
    use crate::ground::{Cell, Ground};
    let mut g = Ground::new(2, 1, 2.0, vec![Cell::Flat(0.0); 2]);
    g.wet[1] = true;
    let wet = vec3(1.0, 0.0, 0.0);
    assert_eq!(post::wader(Some(&g), wet), vec4(1.0, 0.0, 1.0, 0.0));
    assert_eq!(post::wader(Some(&g), vec3(-1.0, 0.0, 0.0)), Vec4::ZERO);
    assert_eq!(post::wader(Some(&g), wet + Vec3::Y * 0.6), Vec4::ZERO);
    assert_eq!(post::wader(None, wet), Vec4::ZERO);
}

/// 바람결(0323)의 유니폼: 몫은 0..1로 자르고, 주된 바람은 길이 1(셰이더가 돌리기만 한다), 육각은 화면보다 작다.
/// 색 패스와 법선 패스가 같은 `sway()`를 쓰니(위 시험) 둘 다 `Gust`를 받는다.
#[test]
fn the_gust_uniform_is_a_share_a_unit_wind_and_a_hex_size() {
    let g = gust_uniform(1.0);
    assert_eq!(g.x, 1.0);
    assert!((vec2(g.y, g.z).length() - 1.0).abs() < 1e-5);
    assert!(g.w > 2.0 && g.w < 20.0);
    assert_eq!(gust_uniform(0.0).x, 0.0);
    assert_eq!(gust_uniform(3.0).x, 1.0);
    assert_eq!(gust_uniform(-1.0).x, 0.0);
    let sway = sway_glsl!();
    assert!(sway.contains("uniform vec4 Gust;") && sway.contains("breeze(w.xz, Wind.x)"));
}

/// 부드러운 빛기둥(0325): 띠의 양 가장자리와 밑동은 0, 가운데 줄은 1 — 빛은 끝이 사라져야 빛으로 읽힌다(끝이 또렷하면 유리관이다).
/// 띠는 축을 지나고 눈을 향한다: 편 쪽은 축에도, 눈으로 가는 쪽에도 수직.
#[test]
fn a_light_column_fades_to_nothing_at_its_edges_and_foot_and_faces_the_eye() {
    let (a, b, eye) = (
        vec3(1.0, 0.0, 2.0),
        vec3(2.0, 9.0, 1.0),
        vec3(4.0, 12.0, 14.0),
    );
    let pts = column_points(a, b, 1.5, 0.5, eye);
    let n = COLUMN_ACROSS.len();
    assert_eq!(pts.len() % n, 0);
    let rows: Vec<_> = pts.chunks(n).collect();
    let mid = n / 2;
    for (j, row) in rows.iter().enumerate() {
        assert_eq!(row[0].1, 0.0, "left edge of row {j}");
        assert_eq!(row[n - 1].1, 0.0, "right edge of row {j}");
        let want = if j == 0 { 0.0 } else { 1.0 };
        assert_eq!(row[mid].1, want, "the middle of row {j}");
        // 가운데 점은 축 위에 있다.
        let on_axis = a.lerp(b, row[mid].2);
        assert!((row[mid].0 - on_axis).length() < 1e-4);
        // 편 쪽은 축과 눈 쪽 모두에 수직.
        let side = (row[n - 1].0 - row[0].0).normalize();
        assert!(side.dot((b - a).normalize()).abs() < 1e-4);
        assert!(side.dot((eye - (a + b) * 0.5).normalize()).abs() < 1e-4);
    }
    // 폭은 밑 반지름 → 끝 반지름.
    let width = |row: &[(Vec3, f32, f32)]| (row[n - 1].0 - row[0].0).length();
    assert!((width(rows[0]) - 3.0).abs() < 1e-4);
    assert!((width(rows[rows.len() - 1]) - 1.0).abs() < 1e-4);
    // 눈이 축 위에 있어도(펼 쪽이 없다) 점은 유한하다.
    for (p, _, _) in column_points(Vec3::ZERO, Vec3::Y * 4.0, 1.0, 1.0, Vec3::Y * 9.0) {
        assert!(p.is_finite());
    }
}

/// 빛기둥의 밑동(0325)이 차오르는 길이는 밑 반지름만큼 — 긴 기둥이든 짧은 기둥이든 같은 꼴로 바닥에 닿고, 몫은 `COLUMN_FOOT` 사이에 머문다.
/// 세로 몫은 0에서 1까지 늘기만 한다.
#[test]
fn a_light_column_swells_from_its_foot_over_about_its_own_radius() {
    assert!((column_rows(1.4, 9.0)[1].0 * 9.0 - 1.4).abs() < 1e-4);
    assert_eq!(column_rows(0.1, 9.0)[1].0, COLUMN_FOOT.0);
    assert_eq!(column_rows(5.0, 2.0)[1].0, COLUMN_FOOT.1);
    for rows in [
        column_rows(1.4, 9.0),
        column_rows(0.16, 2.6),
        column_rows(1.0, 0.0),
    ] {
        assert_eq!((rows[0], rows[4]), ((0.0, 0.0), (1.0, 1.0)));
        assert!(rows.windows(2).all(|w| w[0].0 < w[1].0), "{rows:?}");
    }
}

/// 바닥의 빛 웅덩이(0325): 가운데가 가장 밝고 가장자리에서 0 — 줄어들기만 하고, 가장자리로 갈수록 느리게 사라진다(끝에 금이 없다).
#[test]
fn a_light_pool_is_brightest_at_its_heart_and_gone_at_its_rim() {
    assert_eq!(drape::pool_fade(0.0), 1.0);
    assert_eq!(drape::pool_fade(1.0), 0.0);
    assert_eq!(drape::pool_fade(7.0), 0.0);
    let steps: Vec<f32> = (0..=20)
        .map(|i| drape::pool_fade(i as f32 / 20.0))
        .collect();
    assert!(steps.windows(2).all(|w| w[1] <= w[0]));
    // 가장자리의 마지막 걸음은 가운데 쪽의 걸음보다 작다 — 기울기가 0으로 닿는다.
    assert!(steps[19] - steps[20] < steps[10] - steps[11]);
}

/// 싸움의 빛(0329) 모으기: 빛 덩이로 나는 탄(마법탄 · 저주탄)만 빛이고, 몸으로 그리는 탄(화살 · 돌 …)은 아니다. 놓인 마당은
/// 눈발(차가운 빛 — 더한다)과 불티(따뜻한 빛 — 빛나는 화소의 빛이 이미 비추니 그림자만)가 빛이고, 덫 · 제자리 마당은 아니다.
#[test]
fn only_glowing_bolts_and_fields_are_fight_lights() {
    use crate::weapons::{Look, MAGIC_TOSS};
    use crate::world::skill_tick::{Field, FieldKind};
    let mut w = World::new("test", 20.0);
    let bolt = |look: Look, x: f32| crate::world::Bolt {
        pos: vec3(x, 1.0, 0.0),
        prev: vec3(x - 1.0, 1.0, 0.0),
        dir: Vec3::X,
        left: 5.0,
        def: crate::weapons::Bolt {
            look,
            ..MAGIC_TOSS.bolt
        },
        hits: 0,
        veined: [false; 5],
        back: false,
        bounce: 0,
        echo: false,
    };
    w.bolts.push(bolt(Look::Magic, 2.0));
    w.bolts.push(bolt(Look::Arrow, 3.0));
    w.bolts.push(bolt(Look::Curse, 4.0));
    w.bolts.push(bolt(Look::Stone, 5.0));
    let field = |kind: FieldKind, dose: crate::status::Kind, z: f32| Field {
        kind,
        ..Field::lay(vec3(0.0, 0.0, z), 2.0, 4.0, 0.5, 1, 0.0, (dose, 1.0))
    };
    use crate::status::Kind;
    w.skill_fields.push(field(
        FieldKind::Embers {
            follow: false,
            kindle: 0,
        },
        Kind::Ember,
        3.0,
    ));
    w.skill_fields.push(field(
        FieldKind::Drift { flow: Vec3::ZERO },
        Kind::Frost,
        6.0,
    ));
    w.skill_fields
        .push(field(FieldKind::Still, Kind::Ember, 9.0));
    let got = post::sparks(&w, 0.5);
    assert_eq!(got.len(), 4, "{got:?}");
    // 탄은 틱 사이를 이어 그린 자리에 — 빛깔은 그 탄의 빛무리.
    assert_eq!(got[0].pos, vec3(1.5, 1.0, 0.0));
    assert!(got[0].lit && got[0].color.y > got[0].color.x, "민트");
    assert!(got[1].lit && got[1].color.z > got[1].color.x, "하늘빛");
    // 불티 마당: 그림자만(따뜻한 빛은 화소가 이미 비춘다) · 눈발: 차가운 빛을 더한다. 마당의 빛은 마당 둘레 밖까지 닿는다.
    assert!(!got[2].lit && got[3].lit);
    assert!(got[2].radius > 2.0 && got[2].pos.y > 0.0);
}

/// 싸움의 빛 고르기(0329): 카메라가 보는 곳에 가까운 둘 — 화면 자리 · 깊이 · 닿는 거리, 빛깔 × 세기. 그림자만 지는 빛은 빛깔이
/// 0이고, 카메라 뒤의 빛은 빼며, 세기가 0이면 빛깔이 0이다.
#[test]
fn the_two_fight_lights_nearest_the_view_are_picked() {
    let vp = Mat4::perspective_rh_gl(0.6, 16.0 / 9.0, 0.1, 100.0)
        * Mat4::look_at_rh(vec3(0.0, 10.0, 10.0), Vec3::ZERO, Vec3::Y);
    let sp = |x: f32, lit: bool| post::Spark {
        pos: vec3(x, 1.0, 0.0),
        color: vec3(0.4, 1.0, 0.8),
        radius: 3.0,
        lit,
    };
    let all = [sp(9.0, true), sp(2.0, false), sp(4.0, true)];
    let (at, tint) = post::pick_sparks(&all, Vec3::ZERO, vp, 1.0);
    // 가까운 차례: x = 2(그림자만) → x = 4.
    assert!(at[0].x > 0.5 && at[0].x < at[1].x, "{at:?}");
    assert_eq!((at[0].w, at[1].w), (3.0, 3.0));
    assert!((at[0].z - 13.4).abs() < 0.3, "{at:?}");
    assert_eq!(tint[0].truncate(), Vec3::ZERO);
    assert!(tint[1].y > tint[1].x && tint[1].y > 0.0);
    // 세기 0 = 빛깔 0, 카메라 뒤 = 빈 칸, 빛이 없으면 빈 칸.
    let (_, off) = post::pick_sparks(&all, Vec3::ZERO, vp, 0.0);
    assert_eq!(off[1].truncate(), Vec3::ZERO);
    let behind = Mat4::perspective_rh_gl(0.6, 16.0 / 9.0, 0.1, 100.0)
        * Mat4::look_at_rh(vec3(0.0, 2.0, 3.0), Vec3::ZERO, Vec3::Y);
    let (none, _) = post::pick_sparks(
        &[sp(0.0, true)].map(|mut s| {
            s.pos.z = 8.0;
            s
        }),
        Vec3::ZERO,
        behind,
        1.0,
    );
    assert_eq!(none, [Vec4::ZERO; 2]);
    assert_eq!(
        post::pick_sparks(&[], Vec3::ZERO, vp, 1.0).0,
        [Vec4::ZERO; 2]
    );
}

/// 맞닿은 곳의 그늘(0329): 같은 면의 이웃은 가리지 않고(평평한 바닥은 그대로), 곁에 솟은 것(벽 · 발)은 가까울수록 세게 가리며,
/// 반지름 밖의 것(다른 물체 · 깊이가 끊긴 자리)은 가리지 않는다 — 물체 둘레에 테가 서지 않는다.
#[test]
fn contact_shade_comes_only_from_what_rises_close_by() {
    let (p, up) = (Vec3::ZERO, Vec3::Y);
    // 같은 면 · 면보다 낮은 곳.
    assert_eq!(post::ao_tap(p, up, vec3(0.2, 0.0, 0.1)), 0.0);
    assert_eq!(post::ao_tap(p, up, vec3(0.2, -0.3, 0.0)), 0.0);
    // 낮은 턱(면과 거의 나란한 쪽)은 세지 않는다 — 석판의 이음매가 얼룩지지 않게.
    assert_eq!(post::ao_tap(p, up, vec3(0.3, 0.02, 0.0)), 0.0);
    // 곁의 벽: 가까운 것이 먼 것보다 세다.
    let (near, far) = (
        post::ao_tap(p, up, vec3(0.1, 0.15, 0.0)),
        post::ao_tap(p, up, vec3(0.3, 0.4, 0.0)),
    );
    assert!(near > far && far > 0.0, "{near} {far}");
    // 반지름 밖(머리 위 2m의 가지 · 뒤의 먼 벽).
    assert_eq!(post::ao_tap(p, up, vec3(0.0, 2.0, 0.0)), 0.0);
}

/// 상자 빛(0331): 가림판은 땅에 누운 판이다 — 가운데 높이의 땅 `span`m 정사각형이 판을 꼭 채우고(칸이 땅 위에서 정사각형),
/// 같은 빛줄기 위의 점은 높이가 달라도 같은 칸에 떨어지며(드리운 것과 받는 면이 만난다), 깊이 칸은 높이다.
#[test]
fn the_shadow_mask_lies_on_the_ground_along_the_light() {
    let c = vec3(10.0, 2.0, -4.0);
    let l = LIGHT_DIR.normalize();
    let m = shadow::box_light(c, LIGHT_DIR, 32.0);
    let at = |p: Vec3| m.project_point3(p);
    // 땅의 정사각형 = 판의 정사각형.
    assert!((at(c) - Vec3::ZERO).length() < 1e-5);
    assert!((at(c + vec3(16.0, 0.0, 0.0)).truncate() - vec2(1.0, 0.0)).length() < 1e-5);
    assert!((at(c + vec3(0.0, 0.0, 16.0)).truncate() - vec2(0.0, 1.0)).length() < 1e-5);
    // 빛줄기를 따라 3m 올라가도 같은 칸.
    let foot = c + vec3(3.0, 0.0, -5.0);
    let up = foot + l * 3.0;
    assert!((at(foot).truncate() - at(up).truncate()).length() < 1e-5);
    // 곧게 선 1.8m 몸의 머리는 달 반대쪽 땅에 떨어진다(그림자는 달을 등진다).
    let head = at(foot + Vec3::Y * 1.8).truncate() - at(foot).truncate();
    assert!(head.dot(vec2(l.x, l.z)) < 0.0);
    // 깊이 칸 = (높이 − 가운데 높이) / BOX_DEPTH — 낮은 것이 앞(발이 머리를 이긴다).
    assert!((at(foot + Vec3::Y * 1.8).z - 1.8 / shadow::BOX_DEPTH).abs() < 1e-6);
    assert!(at(foot).z < at(foot + Vec3::Y).z);
}

/// 0331: 가림판이 높이를 싣고 바닥이 그것을 푸는 수(깊이의 눈금 · 초록 칸의 바닥과 폭 · 번지는 높이)는 셰이더 글과 Rust가 같다.
#[test]
fn the_shadow_shaders_agree_with_the_box_light_numbers() {
    let (mask, floor) = (shadow::MASK_FRAGMENT, shadow::FLOOR_FRAGMENT);
    let (d, lo, r) = (shadow::BOX_DEPTH, shadow::BOX_LOW, shadow::BOX_RANGE);
    assert!(
        mask.contains(&format!("(sp.z * {d:.1} + {lo:.1}) / {r:.1}")),
        "{mask}"
    );
    assert!(floor.contains(&format!("* {r:.1} - {lo:.1} - sp.z * {d:.1}")));
    assert!(floor.contains(&format!(
        "smoothstep({:.2}, {:.1}, h)",
        shadow::SOFT_FROM,
        shadow::SOFT_FULL
    )));
}

fn ring_mark(r0: f32, r1: f32, age: f32) -> crate::fx::Mark {
    crate::fx::Mark {
        pos: vec3(1.0, 0.0, 2.0),
        kind: crate::fx::MarkKind::Ring { r0, r1 },
        age,
        life: 0.4,
        delay: 0.0,
        color: WHITE,
        follow: false,
        hold: false,
        act: 0,
    }
}

/// 화면을 미는 충격파(0332)는 크게 퍼지는 바닥 고리뿐이다: 조여드는 고리 · 작은 고리 · 아직 뜨지 않은 고리 · 고리 아닌 꼴은
/// 공기를 밀지 않는다. 반지름은 그리는 고리와 같은 수, 세기는 터진 뒤 차올랐다가 퍼지며 잦아든다. 몸을 따르는 고리는 발밑에.
#[test]
fn only_wide_spreading_rings_push_the_screen() {
    use crate::fx::MarkKind;
    let feet = vec3(5.0, 0.0, 5.0);
    let one = |m: crate::fx::Mark| post::shocks(&[m], feet);
    // 조여드는 고리 · 작은 고리 · 조금만 자라는 고리.
    assert!(one(ring_mark(2.8, 0.4, 0.2)).is_empty());
    assert!(one(ring_mark(0.3, 1.2, 0.2)).is_empty());
    assert!(one(ring_mark(1.3, 1.9, 0.2)).is_empty());

    // 아직 뜨지 않은 고리 · 고리 아닌 꼴.
    let mut late = ring_mark(0.4, 3.0, 0.0);
    late.delay = 0.1;
    assert!(one(late).is_empty());
    let mut ripple = ring_mark(0.4, 3.0, 0.2);
    ripple.kind = MarkKind::Ripple { r0: 0.4, r1: 3.0 };
    assert!(one(ripple).is_empty());
    // 크게 퍼지는 고리: 그리는 고리와 같은 반지름.
    let mid = one(ring_mark(0.4, 3.0, 0.2));
    assert_eq!(mid.len(), 1);
    assert_eq!(mid[0].pos, vec3(1.0, 0.0, 2.0));
    assert_eq!(mid[0].r, skill_fx::ring_radius(0.4, 3.0, 0.5));
    assert!(mid[0].r > 0.4 && mid[0].r < 3.0);
    // 세기: 터진 순간 0 → 차오른다 → 끝에서 0.
    let k = |age: f32| one(ring_mark(0.4, 3.0, age))[0].k;
    assert_eq!(k(0.0), 0.0);
    assert!(k(0.05) > k(0.01) && k(0.05) > k(0.3));
    assert_eq!(k(0.4), 0.0);
    // 몸을 따르는 고리는 방랑자의 발밑에서 퍼진다.
    let mut worn = ring_mark(0.4, 3.0, 0.2);
    worn.follow = true;
    assert_eq!(one(worn)[0].pos, feet);
}

/// 충격파 고르기(0332): 땅의 원은 화면에서 타원 — 내려다보면 세로가 눌린다. 세기 × 크기가 큰 둘을 큰 차례로, 미는 몫과 띠의
/// 폭은 반지름에 대한 비(큰 고리일수록 작다). 세기 0 · 끝이 카메라 뒤로 넘어가는 고리 · 빈 목록은 빈 칸.
#[test]
fn the_two_strongest_shocks_become_screen_ellipses() {
    let vp = Mat4::perspective_rh_gl(0.6, 16.0 / 9.0, 0.1, 100.0)
        * Mat4::look_at_rh(vec3(0.0, 10.0, 10.0), Vec3::ZERO, Vec3::Y);
    let sh = |x: f32, r: f32, k: f32| post::Shock {
        pos: vec3(x, 0.0, 0.0),
        r,
        k,
    };
    let all = [sh(-3.0, 1.0, 0.2), sh(0.0, 3.0, 0.8), sh(3.0, 2.0, 0.6)];
    let (ell, k) = post::pick_shocks(&all, vp, Vec3::X, 1.0);
    // 큰 차례: 가운데(2.4) → 오른쪽(1.2). 가운데의 것은 화면 가운데에, 세로가 눌린 타원.
    assert!((ell[0].x - 0.5).abs() < 1e-4, "{ell:?}");
    assert!(ell[1].x > 0.55, "{ell:?}");
    // (uv는 가로가 16, 세로가 9 — 화소로 견준다.)
    assert!(
        ell[0].z * 16.0 > ell[0].w * 9.0 && ell[0].w > 0.0,
        "{ell:?}"
    );
    assert!(ell[0].z > ell[1].z);
    // 미는 몫 = 세기 × 눈금 / 반지름, 띠 = 폭 / 반지름.
    assert!(
        (k.x - 0.8 * 0.5 / 3.0).abs() < 1e-6 && (k.y - 0.8 / 3.0).abs() < 1e-6,
        "{k:?}"
    );
    assert!(
        (k.z - 0.6 * 0.5 / 2.0).abs() < 1e-6 && (k.w - 0.8 / 2.0).abs() < 1e-6,
        "{k:?}"
    );
    // 갓 터진 작은 고리의 띠는 고리를 넘지 않는다.
    let (_, small) = post::pick_shocks(&[sh(0.0, 0.3, 0.5)], vp, Vec3::X, 1.0);
    assert_eq!(small.y, 0.9);
    // 세기 0 · 빈 목록 · 끝이 카메라 뒤로 넘어가는 고리.
    let none = ([Vec4::ZERO; 2], Vec4::ZERO);
    assert_eq!(post::pick_shocks(&all, vp, Vec3::X, 0.0), none);
    assert_eq!(post::pick_shocks(&[], vp, Vec3::X, 1.0), none);
    assert_eq!(
        post::pick_shocks(&[sh(0.0, 30.0, 1.0)], vp, Vec3::X, 1.0),
        none
    );
}

/// 0333: 육각 섞기에서 몫이 작은 칸은 읽지 않는다 — 건너뛴 칸이 섞인 값에서 차지했을 몫이 빛깔 한 눈금(1/255)보다 작아야 그림이 같다.
/// 몫 셋(합 1)의 모든 조합에서, 문턱 아래 몫들의 거듭제곱 합 ÷ 전체가 그 아래인지 본다. 결은 거듭제곱 뒤에 높이의 몫(0.4~1)을 더 곱하니
/// 가장 나쁜 때(건너뛴 칸이 가장 높고 남은 칸이 가장 낮다 — 2.5배)로 센다. 셰이더의 문턱이 바뀌면 여기도 같이 바뀌어야 한다.
#[test]
fn skipped_hex_cells_weigh_less_than_a_colour_step() {
    let worst = |cut: f32, pow: i32, tilt: f32| {
        let mut worst = 0.0f32;
        let n = 400;
        for i in 0..=n {
            for j in 0..=(n - i) {
                let w = [
                    i as f32 / n as f32,
                    j as f32 / n as f32,
                    (n - i - j) as f32 / n as f32,
                ];
                let kept: f32 = w.iter().filter(|x| **x > cut).map(|x| x.powi(pow)).sum();
                let gone: f32 = w.iter().filter(|x| **x <= cut).map(|x| x.powi(pow)).sum();
                worst = worst.max(gone * tilt / (kept + gone * tilt));
            }
        }
        worst
    };
    let step = 1.0 / 255.0;
    // 결(`ghex` — 일곱제곱 × 높이의 몫, 문턱 0.16) · 물결(`ripple` — 여섯제곱, 문턱 0.16 = 여섯제곱 뒤 0.0000168).
    assert!(worst(0.16, 7, 2.5) < step * 0.5, "{}", worst(0.16, 7, 2.5));
    assert!(worst(0.16, 6, 1.0) < step * 0.5, "{}", worst(0.16, 6, 1.0));
    assert!((0.16f32.powi(6) - 0.000_016_8).abs() < 1e-7);
    let grain = grain_glsl!();
    assert_eq!(grain.matches("> 0.16) ").count(), 3);
    assert_eq!(super::terrain::WIND_FS.matches("> 0.0000168) ").count(), 3);
}

/// 15차 QA: 줄 매달이는 친 뒤의 쉼(받아칠 틈) 동안 땅에 서 있고, 끝 `HANG_CLIMB`초에만 줄을 타고 올라가 쉼이 끝날 때 매달린 높이에
/// 닿는다(쫓기로 바뀌는 틱에 뛰어오르지 않게 — 14차 QA).
#[test]
fn the_hanger_stays_down_through_its_opening() {
    use crate::tuning::HANG_CLIMB;
    // 15차 QA가 잰 쉼(1.5초).
    let dur = 1.5;
    assert_eq!(actors::hang_climb(0.0, dur), 0.0);
    assert_eq!(
        actors::hang_climb(dur - HANG_CLIMB - 0.01, dur),
        0.0,
        "on the ground until the last bit"
    );
    let mid = actors::hang_climb(dur - HANG_CLIMB * 0.5, dur);
    assert!(mid > 0.3 && mid < 0.7, "{mid}");
    assert!((actors::hang_climb(dur, dur) - 1.0).abs() < 1e-5);
    // 짧은 쉼도 끝에는 다 올라간다.
    assert!((actors::hang_climb(0.2, 0.2) - 1.0).abs() < 1e-5);
}

/// iPad mini 홈 화면 앱(가로 1133×744, 상태 바 24 · 홈 막대 20): 창·HUD의 자리는 상태 바 밑, 홈 막대 위에 선다.
/// 배율은 줄인 높이에 맞고, 다시 줄여도 그대로다(창 위의 묻는 창이 한 번 더 부른다). PC(0)와 터무니없는 값은 그대로.
#[test]
fn ui_frame_stays_below_the_status_bar() {
    let whole = Frame {
        ox: 0.0,
        oy: 0.0,
        w: 1133.0,
        h: 744.0,
        ui: 744.0 / crate::tuning::UI_REF_H,
    };
    let f = whole.inside([0.0, 24.0, 0.0, 20.0], 1133.0, 744.0);
    assert_eq!((f.ox, f.oy, f.w, f.h), (0.0, 24.0, 1133.0, 700.0));
    assert!((f.ui - 700.0 / crate::tuning::UI_REF_H).abs() < 1e-4);
    let again = f.inside([0.0, 24.0, 0.0, 20.0], 1133.0, 744.0);
    assert_eq!((again.oy, again.h, again.ui), (f.oy, f.h, f.ui));
    // 가운데 놓인 그림(위아래 검은 띠가 안전 영역보다 넓다)은 줄지 않는다.
    let boxed = Frame {
        oy: 40.0,
        h: 664.0,
        ..whole
    };
    let b = boxed.inside([0.0, 24.0, 0.0, 20.0], 1133.0, 744.0);
    assert_eq!((b.oy, b.h, b.ui), (boxed.oy, boxed.h, boxed.ui));
    // iPhone 가로: 노치 쪽 옆과 홈 막대.
    let p = whole.inside([47.0, 0.0, 47.0, 21.0], 1133.0, 744.0);
    assert_eq!((p.ox, p.w, p.oy, p.h), (47.0, 1039.0, 0.0, 723.0));
    let pc = whole.inside([0.0; 4], 1133.0, 744.0);
    assert_eq!(
        (pc.ox, pc.oy, pc.w, pc.h, pc.ui),
        (whole.ox, whole.oy, whole.w, whole.h, whole.ui)
    );
    let silly = whole.inside([0.0, 600.0, 0.0, f32::NAN], 1133.0, 744.0);
    assert_eq!((silly.oy, silly.h), (0.0, 744.0));
}

/// 0388 9절 6 꺾임의 그림: 마른 뿌리는 바닥(빈 자리 쪽 — 남)에서 일어나 북벽(깊은 쪽) 안으로 꺾여 들어간다 — 마디마다 높아지고,
/// 끝은 뿌리의 칸에서 북쪽으로 한 칸(벽) 가까이, 사람 키보다 높다.
#[test]
fn the_bent_root_rises_from_the_floor_into_the_north_wall() {
    let at = vec3(10.0, 0.0, -20.0);
    let pts = super::props::bent_root(at);
    assert!(pts[0].y < 0.5 && pts[0].z > at.z, "바닥에서, 빈 자리 쪽");
    for ab in pts.windows(2) {
        assert!(ab[1].y >= ab[0].y, "올라간다 {ab:?}");
    }
    let end = pts[pts.len() - 1];
    assert!(end.z <= at.z - 1.8 && end.y > 1.8, "벽 안으로 {end:?}");
}

/// 0393 놓지 못한 실의 몸: 마디 `k`가 당기면 몸은 `pull_<k>`를 튼다 — 예고의 끝(1.0)에는 그 마디의 **반대쪽**으로 젖혀 조이고,
/// 가닥이 뻗은 뒤(1.1)에는 **그 마디 쪽**으로 쏠린다. 마디 번호는 걸음 5의 자리(`Enemy::grip_knot_at` — 0 남동 · 1 북동 · 2 북서 ·
/// 3 남서)다: 모델의 번호와 월드의 번호가 어긋나면 여기서 걸린다. 몸은 돌리지 않고 세운다(모델의 +z = 월드의 남쪽).
#[test]
fn the_holdfast_leans_to_the_knot_that_pulls() {
    let m = crate::model::Model::from_bytes(crate::models::bytes("holdfast").expect("holdfast"))
        .unwrap();
    let head = m.node("head").expect("head");
    let at = |anim: Option<usize>, t: f32| {
        let mut pose = Vec::new();
        m.pose(anim, t, &mut pose);
        pose[head].transform_point3(Vec3::ZERO)
    };
    let still = at(None, 0.0);
    for (k, name) in HOLD_PULL.iter().enumerate() {
        let a = m.anim(name).unwrap_or_else(|| panic!("no {name}"));
        assert!(m.anims[a].duration > crate::tuning::HOLD_PULL_TELE + 0.1);
        let knot = crate::world::Enemy::grip_knot_at(k as u8, Vec3::ZERO).normalize();
        let lean = |t: f32| {
            let d = at(Some(a), t) - still;
            vec3(d.x, 0.0, d.z).dot(knot)
        };
        let (back, toward) = (lean(crate::tuning::HOLD_PULL_TELE), lean(1.1));
        assert!(
            back < -0.01,
            "{name}: winds up away from knot {k} ({back:.3})"
        );
        assert!(
            toward > 0.01,
            "{name}: lunges toward knot {k} ({toward:.3})"
        );
        // 다른 마디 쪽으로는 이만큼 쏠리지 않는다.
        for j in (0..crate::tuning::HOLD_KNOTS).filter(|j| *j != k) {
            let other = crate::world::Enemy::grip_knot_at(j as u8, Vec3::ZERO).normalize();
            let d = at(Some(a), 1.1) - still;
            assert!(
                vec3(d.x, 0.0, d.z).dot(other) < toward - 1e-3,
                "{name} vs {j}"
            );
        }
    }
}

/// 0393: 몸이 트는 당김은 당기는 마디 가운데 가장 늦게 시작한 것(가닥 둘이 잇따르면 새 가닥)이고, 당기는 마디가 없으면 없다.
#[test]
fn the_body_follows_the_newest_pull() {
    use crate::world::hold::{HoldView, KnotView};
    let knot = |pull: Option<f32>| {
        Some(KnotView {
            at: Vec3::ZERO,
            grips: true,
            cells: 3,
            open_t: 0.0,
            strand: None,
            pull,
        })
    };
    let view = |pulls: [Option<f32>; 4]| HoldView {
        root: Vec3::ZERO,
        roused: false,
        released: false,
        knots: pulls.map(knot),
        drag: None,
        last: None,
    };
    assert_eq!(hold_pull_of(&view([None; 4])), None);
    assert_eq!(
        hold_pull_of(&view([None, Some(0.4), None, None])),
        Some((1, 0.4))
    );
    assert_eq!(
        hold_pull_of(&view([None, Some(1.2), None, Some(0.3)])),
        Some((3, 0.3))
    );
}

/// 0393: 마디의 남은 칸 3 · 2 · 1 · 0 = 바닥을 짚은 손가락 셋 · 둘 · 하나 · 없음. 앞의 둘이 먼저 들리고 뿌리 쪽(뒤 `finger_0`)이
/// 마지막이다. 부분 동작 `open_<k>`는 모델의 손가락 번호 그대로다.
#[test]
fn freed_cells_lift_the_knots_fingers_front_first() {
    assert_eq!(knot_open_of(3), [false, false, false]);
    assert_eq!(knot_open_of(2), [false, true, false]);
    assert_eq!(knot_open_of(1), [false, true, true]);
    assert_eq!(knot_open_of(0), [true, true, true]);
    assert_eq!(knot_open_of(-1), [true, true, true]);
    assert_eq!(knot_open_of(9), [false, false, false]);
    let m = crate::model::Model::from_bytes(
        crate::models::bytes(HOLD_KNOT_MODEL).expect("holdfast_knot"),
    )
    .unwrap();
    for name in HOLD_KNOT_OPEN {
        assert!(m.anim(name).is_some(), "{name}");
    }
    for clip in ["idle", "hurt", "hook", "release"] {
        assert!(m.anim(clip).is_some(), "{clip}");
    }
    // 마디의 몸은 뿌리를 등진다 — 어느 마디든 앞(+z)이 밖을 본다.
    for k in 0..crate::tuning::HOLD_KNOTS as u8 {
        let root = vec3(3.0, 0.0, -7.0);
        let at = crate::world::Enemy::grip_knot_at(k, root);
        let f = knot_facing(at - root);
        assert!((f.length() - 1.0).abs() < 1e-4 && f.dot(at - root) > 0.0);
    }
    assert_eq!(knot_facing(Vec3::ZERO), Vec3::Z);
}

/// 0393: 종 표의 몸이 제 모델이다(빌린 `grasp`가 아니다). 곧은 뿌리의 키가 시야 거르기가 쓰는 값(`TAPROOT_TOP`)을 넘지 않고,
/// 몸에는 이 싸움이 고르는 동작이 다 있다.
#[test]
fn the_holdfast_wears_its_own_body() {
    assert_eq!(crate::species::HOLDFAST.model, "holdfast");
    let top = |name: &str| {
        crate::model::Model::from_bytes(crate::models::bytes(name).expect(name))
            .unwrap()
            .rest_top()
            .expect("top")
    };
    let root = top(TAPROOT_MODEL);
    assert!(root > 10.0 && root <= TAPROOT_TOP + 0.05, "taproot {root}");
    let m = crate::model::Model::from_bytes(crate::models::bytes("holdfast").expect("holdfast"))
        .unwrap();
    for clip in [
        "idle", "wake", "hurt", "wave", "roots", "rise", "release", "rest",
    ] {
        assert!(m.anim(clip).is_some(), "{clip}");
    }
}

/// 0392 7절(몸의 반응 — 뿌리 아래의 도착): 제 손을 내려다보는 덧돌림은 선 자세에서 **왼손을 가슴 앞 가운데로 들고**(앞으로 · 위로 ·
/// 몸 가운데 쪽으로) **얼굴을 그 손 쪽으로 숙인다**. 든 몫 0이면 선 자세 그대로다. 오른팔(무기를 쥔 손)은 건드리지 않는다.
#[test]
fn looking_at_the_hand_raises_the_left_hand_before_the_chest_and_bows_the_face_to_it() {
    use super::actors::{hand_turn, HAND_TURNS};
    let m = crate::model::Model::from_bytes(crate::models::bytes("wanderer").unwrap()).unwrap();
    let idle = m.anim("idle").expect("idle");
    let (hand, arm, head, right) = (
        m.node("mixamorig:LeftHand").unwrap(),
        m.node("mixamorig:LeftArm").unwrap(),
        m.node("mixamorig:Head").unwrap(),
        m.node("mixamorig:RightHand").unwrap(),
    );
    let mut rest = Vec::new();
    m.pose(None, 0.0, &mut rest);
    let face = rest[head].inverse().transform_vector3(Vec3::Z);
    let locals = m.locals(Some(idle), 0.4);
    let at = |k: f32| {
        let extra: Vec<(usize, Quat, Vec3)> = HAND_TURNS
            .iter()
            .filter_map(|(name, turn)| Some((m.node(name)?, hand_turn(*turn, k), Vec3::ONE)))
            .collect();
        assert_eq!(extra.len(), HAND_TURNS.len(), "every bone is on the body");
        let mut pose = Vec::new();
        m.pose_from_locals(&locals, &extra, &mut pose);
        (
            pose[hand].w_axis.truncate(),
            pose[arm].w_axis.truncate(),
            pose[head].w_axis.truncate(),
            pose[head].transform_vector3(face).normalize(),
            pose[right].w_axis.truncate(),
        )
    };
    let (h0, s0, _, f0, r0) = at(0.0);
    let (h1, s1, head1, f1, r1) = at(1.0);
    let mut plain = Vec::new();
    m.pose_from_locals(&locals, &[], &mut plain);
    assert!(
        (plain[hand].w_axis.truncate() - h0).length() < 1e-4,
        "0 = standing"
    );
    let (d0, d1) = (h0 - s0, h1 - s1);
    assert!(d1.z > d0.z + 0.15, "앞으로: {d0} → {d1}");
    assert!(d1.y > d0.y + 0.15, "위로: {d0} → {d1}");
    assert!(
        h1.x.abs() < 0.15 && h1.x.abs() < h0.x.abs() - 0.1,
        "가운데 쪽으로: {h0} → {h1}"
    );
    assert!(
        h1.y < head1.y - 0.1,
        "얼굴 아래 · 가슴 앞에: 손 {h1} · 머리 {head1} · 얼굴 {f0} → {f1}"
    );
    assert!(f1.y < f0.y - 0.3, "얼굴을 숙인다: {f0} → {f1}");
    let to_hand = (h1 - head1).normalize();
    assert!(
        f1.dot(to_hand) > 0.6,
        "얼굴이 손 쪽을 본다: 얼굴 {f1} · 손 쪽 {to_hand}"
    );
    assert!(
        (r1 - r0).length() < 0.06,
        "오른손은 거의 그대로: {r0} → {r1}"
    );
}

#[test]
fn a_stacked_hardened_mark_is_a_band_wider_than_a_line_and_clear_of_the_body_and_the_other_mark() {
    use telegraph::{hardened_plies, ELITE_MARK_GAP, TELE_RING_W};
    // 홑 성질의 굵은 고리는 그대로 두 겹(0112) — 지난 지역의 정예는 바뀌지 않는다.
    assert_eq!(hardened_plies(1), 2);
    // 겹친 성질에서는 한 겹 더: 되풀이의 두 줄(줄 하나 = 한 겹)과 "띠 하나 + 줄 둘"로 갈린다.
    let plies = hardened_plies(2);
    assert!(plies >= 3, "a band, not a line");
    let reach = (plies - 1) as f32 * TELE_RING_W;
    // 안쪽 칸: 띠는 몸 쪽으로 넓어진다 — 표지의 시작(`radius + 0.35`)에서 몸까지 남아야 한다.
    assert!(reach < 0.35, "the band stays outside the body");
    // 바깥 칸: 띠는 밖으로 넓어진다. 안쪽 칸: 띠의 바깥 끝은 제자리 — 어느 쪽이든 두 표지 사이의 빈 칸은 그대로다.
    assert!(
        ELITE_MARK_GAP > 2.0 * TELE_RING_W,
        "the two marks keep a clear gap between them"
    );
}
