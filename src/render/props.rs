//! 스테이지 물건: 문·새긴 돌·상자·문 장치·남은 주민과 생활 물건·빛줄기·떨어진 아이템·숨은 물건·쉼터·갈 곳 빛기둥·핵.
use super::*;
use crate::det::Det;

impl Renderer {
    /// 문(열리면 땅으로 가라앉거나 `open` 동작)과 핵(문지기가 남긴 것, 떠서 돈다).
    /// 스테이지 문(진하기 `a` — 1 = 불투명, 옅으면 외곽선·그림자 실루엣 없이).
    pub(super) fn draw_gate(&mut self, run: &StageRun, lights: &[Light], a: f32) {
        let Some((g, c)) = run.level.gate else {
            return;
        };
        let k = (run.gate_open / GATE_TIME).clamp(0.0, 1.0);
        if k >= 1.0 {
            return;
        }
        match self.lib.get("gate") {
            Some(e) => {
                let open = e.pick(&["open"]);
                let sink = if open.is_some() { 0.0 } else { k * 4.6 };
                e.model
                    .pose(open, k * e.duration(open) * 0.999, &mut self.pose);
                let inst = Mat4::from_translation(c - Vec3::Y * sink);
                // 문은 건물이다(0140): 배우의 밝기 올림(`ACTOR_LIFT`)을 되돌려 벽·기둥과 같은 밝기로 — 센 달빛에서 돌 문이 방랑자보다 밝게 떴다.
                let k = 1.0 / ACTOR_LIFT;
                self.batch
                    .model(e, &self.pose, inst, Color::new(k, k, k, a), lights, 1.0);
            }
            None => {
                let mut b = g;
                b.max.y -= k * 4.5;
                shaded_box(b.center(), b.size(), Color::new(0.25, 0.2, 0.22, a), 0.6);
            }
        }
    }

    pub(super) fn stage_props(&mut self, run: &StageRun, w: &World, lights: &[Light]) {
        // 바닥 표시는 모두 땅 높낮이를 따라 접는다(0083 — 경사로·턱에서 묻히거나 뜨던 것).
        let fl = Drape {
            ground: w.ground.as_ref(),
        };
        // 문: 가리지 않을 때만 여기서(불투명). 옅어진 문은 옅은 지형과 함께 맨 나중에(`draw_gate`, 0091).
        if self.gate_fade >= 0.98 {
            self.draw_gate(run, lights, 1.0);
        }
        seam_walls(w);
        self.stone_tablets(run, lights, &fl);
        self.chests(run, w, lights, &fl);
        self.gate_lever(run, w, lights, &fl);
        self.residents(run, w, lights, &fl);
        self.core_crystal(run, w, lights, &fl);
        self.hearth_lamps(run, w, lights, &fl);
        self.drop_models(run, w, lights);
    }

    /// 바닥에 떨어진 아이템의 몸(0226 — 사장 "바닥에 떨어지고 비주얼적인 효과가 있어야 해"): **그 아이템의 모델**(장비 창의 그림과
    /// 같은 부위 — 떨어진 것이 무엇인지 줍기 전에 보인다)이 솟았다 내려앉아 떠서 천천히 돈다. 단단한 것이라 배우 앞에(`stage_props`),
    /// 빛기둥·빛무리는 빛 패스(`item_drops`). 모델이 없는 바탕은 빛 패스가 결정으로 그린다(`drop_has_model`).
    fn drop_models(&mut self, run: &StageRun, w: &World, lights: &[Light]) {
        for (j, d) in run.item_drops.iter().enumerate() {
            let Some(item) = crate::item_view::of_base(d.item.base) else {
                continue;
            };
            let v = crate::item_view::view(item);
            let Some(e) = self.lib.get(v.model) else {
                continue;
            };
            let Some(i) = e.model.node(v.node) else {
                continue;
            };
            let Some((c, rad)) = e.model.rest_bounds_under(i) else {
                continue;
            };
            // 같은 모델의 다른 부위는 크기 0(장비 창의 아이템 그림과 같은 길 — `render_item`).
            let hide: Vec<(usize, Quat, Vec3)> = e
                .model
                .nodes
                .iter()
                .enumerate()
                .filter(|(n, node)| node.mesh.is_some() && !e.model.is_under(*n, i))
                .map(|(n, _)| (n, Quat::IDENTITY, Vec3::ZERO))
                .collect();
            e.model.pose_with(None, 0.0, &hide, &mut self.pose);
            // 장비 창의 그림과 같은 각도(실루엣이 가장 잘 읽히는 쪽)를 **카메라 쪽으로** 세운다 — 제자리에서 빙빙 돌리면 얇은 무기는
            // 반은 날만 보인다. 대신 좌우로 느리게 흔들린다.
            let at = drop_float(d, w.time, j);
            let to_eye = (look().eye - at).normalize_or(Vec3::Z);
            let sway = 0.45 * (w.time * 1.3 + 1.7 * j as f32).sin_d();
            let rot = Quat::from_rotation_arc(Vec3::Z, to_eye)
                * Quat::from_rotation_y(sway)
                * Quat::from_rotation_z(v.roll.to_radians())
                * Quat::from_rotation_x(v.pitch.to_radians())
                * Quat::from_rotation_y(v.yaw.to_radians());
            let undo = match item {
                crate::item_view::Item::Weapon(_) => e.model.rest_rotation(i).inverse(),
                _ => Quat::IDENTITY,
            };
            let inst = Mat4::from_translation(at)
                * Mat4::from_quat(rot * undo)
                * Mat4::from_scale(Vec3::splat(DROP_MODEL_R / rad.max(0.01)))
                * Mat4::from_translation(-c);
            // 어두운 곳에서도 제 색이 보이게: 카메라 쪽 위에서 비추는 제 빛 하나(등급의 빛을 조금 섞어).
            let [r, g, b] = d.item.rarity.glow();
            let mut lit: Vec<Light> = lights.to_vec();
            lit.push(Light {
                pos: at + to_eye * 1.2 + Vec3::Y * 0.6,
                color: Color::new(0.6 + 0.4 * r, 0.6 + 0.4 * g, 0.6 + 0.4 * b, 1.0),
                radius: 3.5,
                shaft: false,
            });
            self.batch.model(e, &self.pose, inst, WHITE, &lit, 1.0);
        }
    }

    /// 그 바탕의 아이템을 모델로 그릴 수 있나(없으면 결정으로).
    fn drop_has_model(&mut self, base: crate::items::Base) -> bool {
        crate::item_view::of_base(base).is_some_and(|item| {
            let v = crate::item_view::view(item);
            self.lib
                .get(v.model)
                .is_some_and(|e| e.model.node(v.node).is_some())
        })
    }

    /// 천장 틈 빛줄기(0288 — 사장 2026-11-29 "빛줄기 너머의 공격 효과는 안보이는 문제"): 반투명한 기둥도 깊이를 써서, 먼저 그리면
    /// 그 뒤에서 나는 이펙트(남는 빛 · 입자)가 기둥의 앞면에 깊이로 가려 사라졌다 — 그래서 배우 · 이펙트 · 입자를 다 그린 **뒤에**
    /// (`Renderer::draw_world`의 차례, 시험 `light_shafts_come_after_the_effects`). "반투명한 것은 배우 뒤에"(0220)도 그대로 지킨다.
    pub(super) fn stage_shafts(&mut self, run: &StageRun, w: &World) {
        let fl = Drape {
            ground: w.ground.as_ref(),
        };
        light_shafts(run, w, &fl);
    }

    /// 반투명한 빛(빛줄기·빛기둥·바닥 빛 웅덩이·떠 있는 줍는 것)은 배우를 그린 **뒤에**(사장 "환경 빛줄기 속에서 더 잘 안 보이는 버그"):
    /// 반투명 면도 깊이를 쓴다 — 배우보다 먼저 그리면 기둥의 앞면 뒤에 선 배우의 화소가 깊이 시험에서 버려져, 빛 속에 선 몸이 옅은
    /// 빛 색으로만 남았다. 뒤에 그리면 배우는 이미 그려져 있고 빛은 그 위에 얹힌다.
    pub(super) fn stage_glows(&mut self, run: &StageRun, w: &World) {
        let fl = Drape {
            ground: w.ground.as_ref(),
        };
        way_down(run, w, &fl);
        way_up(run, w, &fl);
        chest_drops(run, w, &fl);
        let solid: Vec<bool> = run
            .item_drops
            .iter()
            .map(|d| self.drop_has_model(d.item.base))
            .collect();
        item_drops(run, w, &fl, &solid);
        hidden_finds(run, w, &fl);
        rest_rings(run, w, &fl);
        lamp_glows(run, w, &fl);
        hoard_glow(run, w, &fl);
        guide_beam(run, w, &fl);
    }

    /// 새긴 돌 — 뿌리 아래에서는 실이 쥔 것(`StageDef::held`).
    fn stone_tablets(&mut self, run: &StageRun, lights: &[Light], fl: &Drape) {
        // 새긴 돌(0129 C4): 조금 기운 선돌 + 새긴 줄 셋 + 밑동 이끼 — 곁에 서면 줄이 옅게 밝아진다(읽을 수 있다는 표시, 호박빛은 쓰지 않는다).
        for (i, st) in run.stones.iter().enumerate() {
            fl.shadow(*st, 0.45);
            let near = run.near_stone == Some(i);
            let yaw = (st.x * 1.7 + st.z * 0.9).sin_d() * 0.6;
            let lean = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(0.08);
            let base = *st;
            // 실이 쥔 것(0392 7절 — 뿌리 아래): 새긴 돌의 자리에 가닥에 감긴 물건이 선다. 기울이지 않고(물건마다 제 기울기가 모델에
            // 있다) 감은 실(`glow_thread`)만 스스로 빛난다 — 곁에 서면 밝게(살필 수 있다는 표시), 아니면 가장 짙은 보라로 가라앉는다.
            if let Some(e) = run.def.held.get(i).and_then(|h| self.lib.get(h.model())) {
                e.model.pose(None, 0.0, &mut self.pose);
                let inst = Mat4::from_translation(base)
                    * Mat4::from_rotation_y(yaw * HELD_YAW)
                    * Mat4::from_scale(Vec3::splat(HELD_SCALE));
                let thread = if near { HELD_NEAR } else { HELD_FAR };
                self.batch.model(e, &self.pose, inst, WHITE, lights, thread);
                continue;
            }
            // 모델(0139): 새긴 줄(`glow_carve`)은 스스로 빛나는 부위 — 곁에 서면 밝게, 아니면 돌보다 조금 어둡게.
            if let Some(e) = self.lib.get("stone_tablet") {
                e.model.pose(None, 0.0, &mut self.pose);
                let inst = Mat4::from_translation(base) * Mat4::from_quat(lean);
                let carve = if near { 1.15 } else { 0.42 };
                self.batch.model(e, &self.pose, inst, WHITE, lights, carve);
                continue;
            }
            let stone = Color::new(0.47, 0.48, 0.46, 1.0);
            shaded_box_rot(
                base + Vec3::Y * 0.55,
                vec3(0.62, 1.1, 0.2),
                stone,
                0.85,
                lean,
                base,
            );
            let carve = if near {
                Color::new(0.86, 0.84, 0.78, 1.0)
            } else {
                Color::new(0.3, 0.3, 0.3, 1.0)
            };
            for k in 0..3 {
                let y = 0.78 - k as f32 * 0.2;
                shaded_box_rot(
                    base + vec3(0.0, y, 0.105),
                    vec3(0.42 - k as f32 * 0.08, 0.04, 0.02),
                    carve,
                    1.0,
                    lean,
                    base,
                );
            }
            shaded_box(
                base + Vec3::Y * 0.05,
                vec3(0.75, 0.1, 0.32),
                Color::new(0.33, 0.42, 0.3, 1.0),
                0.85,
            );
        }
    }

    fn chests(&mut self, run: &StageRun, w: &World, lights: &[Light], fl: &Drape) {
        // 장신구 상자(0064 M3): 짙은 나무 궤 + 호박빛 자물쇠(닫힌 것만 숨 쉬듯), 열리면 뚜껑이 뒤로 젖혀지고 빛이 꺼진다.
        for (i, c) in run.chest.at.iter().enumerate() {
            let open = run.chest.open.get(i).copied().unwrap_or(false);
            fl.shadow(*c, 0.6);
            let pulse = 0.75 + 0.25 * (w.time * 2.4 + i as f32).sin_d();
            // 모델(0139): 열린 상자 = `open` 동작의 끝 자세 + 자물쇠 감춤, 닫힌 상자는 자물쇠(`glow_lock`)가 숨 쉰다.
            if let Some(e) = self.lib.get("chest") {
                let anim = e.pick(&["open"]);
                let at = if open { e.duration(anim) * 0.999 } else { 0.0 };
                let hide = open
                    .then(|| e.model.node("glow_lock"))
                    .flatten()
                    .map(|n| (n, Quat::IDENTITY, Vec3::ZERO));
                e.model.pose_with(anim, at, hide.as_slice(), &mut self.pose);
                self.batch.model(
                    e,
                    &self.pose,
                    Mat4::from_translation(*c),
                    WHITE,
                    lights,
                    0.55 + 0.6 * pulse,
                );
                if !open {
                    fl.ring(
                        *c,
                        0.9,
                        0.0,
                        360.0,
                        Color::new(1.0, 0.75, 0.35, 0.3 * pulse),
                    );
                }
                continue;
            }
            let body = Color::new(0.36, 0.25, 0.22, 1.0);
            let band = Color::new(0.55, 0.42, 0.3, 1.0);
            shaded_box(*c + Vec3::Y * 0.27, vec3(0.86, 0.54, 0.56), body, 0.85);
            shaded_box(*c + Vec3::Y * 0.27, vec3(0.9, 0.12, 0.6), band, 0.85);
            let lid_c = *c + Vec3::Y * 0.6;
            if open {
                let hinge = *c + vec3(0.0, 0.54, -0.28);
                shaded_box_rot(
                    lid_c,
                    vec3(0.88, 0.14, 0.58),
                    body,
                    0.85,
                    Quat::from_rotation_x(-1.9),
                    hinge,
                );
            } else {
                shaded_box(lid_c, vec3(0.88, 0.14, 0.58), body, 0.85);
                let lock = Color::new(1.0, 0.72 * pulse + 0.1, 0.3, 1.0);
                shaded_box(
                    *c + vec3(0.0, 0.46, 0.29),
                    vec3(0.14, 0.16, 0.04),
                    lock,
                    1.0,
                );
                fl.ring(
                    *c,
                    0.9,
                    0.0,
                    360.0,
                    Color::new(1.0, 0.75, 0.35, 0.3 * pulse),
                );
            }
        }
    }

    fn gate_lever(&mut self, run: &StageRun, w: &World, lights: &[Light], fl: &Drape) {
        // 문 장치(0113): 돌 기둥 + 쇠 손잡이. 당기기 전엔 손잡이가 위로 서 있고 호박빛이 숨 쉰다(닫힌 상자와 같은 "할 수 있다" 빛),
        // 당긴 뒤엔 손잡이가 내려가고 빛이 꺼진다.
        if let Some(l) = run.lever {
            fl.shadow(l, 0.5);
            let pulse = 0.75 + 0.25 * (w.time * 2.4).sin_d();
            // 모델(0139): 당긴 뒤 = `pull` 동작의 끝 자세 + 쥘 곳(`glow_grip`) 감춤.
            if let Some(e) = self.lib.get("lever") {
                let anim = e.pick(&["pull"]);
                let at = if run.gate_opened {
                    e.duration(anim) * 0.999
                } else {
                    0.0
                };
                let hide = run
                    .gate_opened
                    .then(|| e.model.node("glow_grip"))
                    .flatten()
                    .map(|n| (n, Quat::IDENTITY, Vec3::ZERO));
                e.model.pose_with(anim, at, hide.as_slice(), &mut self.pose);
                self.batch.model(
                    e,
                    &self.pose,
                    Mat4::from_translation(l),
                    WHITE,
                    lights,
                    0.55 + 0.6 * pulse,
                );
            } else {
                let stone = Color::new(0.42, 0.4, 0.44, 1.0);
                let iron = Color::new(0.3, 0.28, 0.27, 1.0);
                shaded_box(l + Vec3::Y * 0.45, vec3(0.5, 0.9, 0.5), stone, 0.85);
                let hinge = l + vec3(0.0, 0.8, 0.27);
                let tilt = if run.gate_opened { 1.0 } else { -0.5 };
                shaded_box_rot(
                    hinge + vec3(0.0, 0.32, 0.0),
                    vec3(0.1, 0.64, 0.1),
                    iron,
                    0.9,
                    Quat::from_rotation_x(tilt),
                    hinge,
                );
                if !run.gate_opened {
                    let grip = Color::new(1.0, 0.72 * pulse + 0.1, 0.3, 1.0);
                    let top = hinge + Quat::from_rotation_x(tilt) * vec3(0.0, 0.66, 0.0);
                    shaded_box(top, vec3(0.16, 0.12, 0.16), grip, 1.0);
                }
            }
            if !run.gate_opened {
                fl.ring(l, 0.9, 0.0, 360.0, Color::new(1.0, 0.75, 0.35, 0.3 * pulse));
            }
        }
    }

    fn residents(&mut self, run: &StageRun, w: &World, lights: &[Light], fl: &Drape) {
        // 남은 주민(0122): 모델(0132, `Resident::model`)이 없으면 상자 배우 — 둥근 몸 + 큰 머리 + 귀 둘(작은 동물), 바라보는 쪽으로 코.
        // 곁의 생활 물건이 재방문 변화를 보인다 — 아궁이 불빛이 살아남 · 항아리가 바로 섬 · 천막이 꿰매짐.
        for (k, &(i, at)) in run.folk.list.iter().enumerate() {
            let r = &crate::residents::RESIDENTS[i];
            let face = run.folk.face.get(k).copied().unwrap_or(0.0);
            let changed = run.folk.changed.get(k).copied().unwrap_or(false);
            let q = Quat::from_rotation_y(face);
            let breath = (w.time * 1.3 + at.x).sin_d() * 0.02;
            fl.shadow(at, 0.5);
            // 모델(0132)이 있으면: 방랑자가 멀면 제 일(`work`), 돌아볼 거리 안이면 돌아본 자세(`look`). 자리마다 박자를 어긋낸다.
            if let Some(e) = self.lib.get(r.model) {
                let near = vec2(w.player.pos.x - at.x, w.player.pos.z - at.z).length()
                    <= crate::residents::GLANCE_RANGE;
                let anim = e.pick(if near {
                    &["look", "idle"]
                } else {
                    &["work", "idle"]
                });
                let clock = w.time + at.x * 0.37 + at.z * 0.61;
                e.model.pose(
                    anim,
                    clock.rem_euclid(e.duration(anim).max(1e-3)),
                    &mut self.pose,
                );
                let inst = Mat4::from_translation(at) * Mat4::from_rotation_y(face);
                self.batch.model(e, &self.pose, inst, r.tint, lights, 0.0);
            } else {
                shaded_box_rot(
                    at + Vec3::Y * 0.35,
                    vec3(0.6, 0.7 + breath, 0.5),
                    r.body,
                    0.85,
                    q,
                    at,
                );
                let head = at + Vec3::Y * (0.95 + breath);
                shaded_box_rot(head, vec3(0.62, 0.52, 0.56), r.body, 0.9, q, at);
                for side in [-1.0f32, 1.0] {
                    shaded_box_rot(
                        head + vec3(0.2 * side, 0.32, 0.0),
                        vec3(0.14, 0.2, 0.1),
                        r.body,
                        0.8,
                        q,
                        at,
                    );
                }
                shaded_box_rot(
                    head + vec3(0.0, -0.05, 0.3),
                    vec3(0.14, 0.1, 0.08),
                    Color::new(0.25, 0.2, 0.2, 1.0),
                    1.0,
                    q,
                    at,
                );
            }
            // 생활 물건은 제 일 쪽(옆)에.
            let spot = at + vec3(0.95, 0.0, 0.0);
            match r.work {
                crate::residents::Work::Fire => {
                    let glow = if changed { 1.5 } else { 0.8 };
                    let flick = 0.85 + 0.15 * (w.time * 7.0 + at.z).sin_d();
                    fl.sector(
                        spot,
                        glow,
                        0.0,
                        360.0,
                        Color::new(1.0, 0.6, 0.25, 0.22 * flick),
                    );
                    // 모델(0142): 돌을 두른 화덕 + 불꽃(뼈 `fire`, 밑동 피벗) — 꺼져 가는 불은 낮고 가늘게, 다시 찾으면 살아난 불.
                    if let Some(e) = self.lib.get("work_fire") {
                        let size = if changed { 1.0 } else { 0.5 };
                        let lick = (w.time * 11.0 + at.x).sin_d() * 0.06;
                        let grow = e.model.node("fire").map(|n| {
                            (
                                n,
                                Quat::from_rotation_y(w.time * 0.6),
                                vec3(
                                    size * (1.0 - lick),
                                    size * (flick + lick) * 1.05,
                                    size * (1.0 - lick),
                                ),
                            )
                        });
                        e.model
                            .pose_with(None, 0.0, grow.as_slice(), &mut self.pose);
                        fl.shadow(spot, 0.5);
                        self.batch.model(
                            e,
                            &self.pose,
                            Mat4::from_translation(spot),
                            WHITE,
                            lights,
                            if changed { 1.0 } else { 0.75 } * flick,
                        );
                        continue;
                    }
                    shaded_box(
                        spot + Vec3::Y * 0.15,
                        vec3(0.7, 0.3, 0.6),
                        Color::new(0.35, 0.32, 0.33, 1.0),
                        0.85,
                    );
                    let fh = if changed { 0.3 } else { 0.16 };
                    shaded_box(
                        spot + Vec3::Y * (0.3 + fh * 0.5),
                        vec3(0.22, fh * flick, 0.22),
                        Color::new(1.0, 0.65, 0.3, 1.0),
                        1.0,
                    );
                }
                crate::residents::Work::Water => {
                    // 모델(0142): 질항아리 — 엎어진 채 누워 물이 샌 자리 / 다시 찾으면 바로 서고 아가리에 물빛.
                    if let Some(e) = self.lib.get("work_jar") {
                        e.model.pose(None, 0.0, &mut self.pose);
                        let inst = if changed {
                            fl.sector(
                                spot + Vec3::Y * 0.56,
                                0.1,
                                0.0,
                                360.0,
                                Color::new(0.5, 0.7, 0.9, 0.5),
                            );
                            Mat4::from_translation(spot)
                        } else {
                            fl.sector(
                                spot + vec3(-0.62, 0.0, 0.05),
                                0.42,
                                0.0,
                                360.0,
                                Color::new(0.4, 0.55, 0.75, 0.25),
                            );
                            Mat4::from_translation(spot + Vec3::Y * JAR_LIE_LIFT)
                                * Mat4::from_rotation_y(0.3)
                                * Mat4::from_rotation_z(JAR_LIE)
                        };
                        fl.shadow(spot, 0.34);
                        self.batch.model(e, &self.pose, inst, WHITE, lights, 0.0);
                        continue;
                    }
                    let tilt = if changed { 0.0 } else { 0.55 };
                    let jar = Color::new(0.55, 0.4, 0.32, 1.0);
                    shaded_box_rot(
                        spot + Vec3::Y * 0.28,
                        vec3(0.38, 0.55, 0.38),
                        jar,
                        0.85,
                        Quat::from_rotation_z(tilt),
                        spot,
                    );
                    if changed {
                        fl.sector(spot, 0.3, 0.0, 360.0, Color::new(0.5, 0.7, 0.9, 0.35));
                    } else {
                        fl.sector(
                            spot + vec3(-0.45, 0.0, 0.0),
                            0.45,
                            0.0,
                            360.0,
                            Color::new(0.4, 0.55, 0.75, 0.25),
                        );
                    }
                }
                crate::residents::Work::Trade => {
                    // 상인의 짐(0291 — 단단한 소품은 코드 도형으로, art.md): 바닥에 펼친 천 + 짐 꾸러미 + 작은 상자 · 단지 · 등잔.
                    // 다시 만나면 짐이 하나 는다(재방문). 등잔이 작은 빛을 내 "여기서 판다"가 어둠에서도 읽힌다.
                    let mat = Color::new(0.46, 0.36, 0.52, 1.0);
                    let sack = Color::new(0.62, 0.50, 0.36, 1.0);
                    let wood = Color::new(0.40, 0.30, 0.22, 1.0);
                    let clay = Color::new(0.66, 0.44, 0.34, 1.0);
                    fl.shadow(spot, 0.7);
                    shaded_box(spot + Vec3::Y * 0.02, vec3(1.3, 0.04, 0.9), mat, 0.9);
                    shaded_box(
                        spot + vec3(0.35, 0.32, -0.2),
                        vec3(0.5, 0.6, 0.45),
                        sack,
                        0.85,
                    );
                    shaded_box(
                        spot + vec3(-0.3, 0.14, 0.15),
                        vec3(0.34, 0.24, 0.3),
                        wood,
                        0.85,
                    );
                    shaded_box(
                        spot + vec3(0.0, 0.13, 0.25),
                        vec3(0.16, 0.22, 0.16),
                        clay,
                        0.9,
                    );
                    if changed {
                        shaded_box(
                            spot + vec3(-0.35, 0.36, 0.1),
                            vec3(0.26, 0.2, 0.24),
                            wood,
                            0.85,
                        );
                    }
                    let flick = 0.85 + 0.15 * (w.time * 5.0 + at.x).sin_d();
                    let lamp = spot + vec3(-0.45, 0.0, -0.3);
                    shaded_box(lamp + Vec3::Y * 0.1, vec3(0.12, 0.2, 0.12), wood, 0.9);
                    shaded_box(
                        lamp + Vec3::Y * 0.24,
                        vec3(0.07, 0.09 * flick, 0.07),
                        Color::new(1.0, 0.72, 0.36, 1.0),
                        1.0,
                    );
                    fl.sector(
                        lamp,
                        0.9,
                        0.0,
                        360.0,
                        Color::new(1.0, 0.65, 0.3, 0.18 * flick),
                    );
                }
                crate::residents::Work::Cloth => {
                    // 모델(0142): 장대 둘 + 줄 + 천 두 벌 — 찢어져 늘어진 두 조각(`torn`) / 다시 찾으면 꿰맨 한 장(`whole`). 하나만 보인다.
                    if let Some(e) = self.lib.get("work_tent") {
                        let hide = e
                            .model
                            .node(if changed { "torn" } else { "whole" })
                            .map(|n| (n, Quat::IDENTITY, Vec3::ZERO));
                        e.model
                            .pose_with(None, 0.0, hide.as_slice(), &mut self.pose);
                        self.batch.model(
                            e,
                            &self.pose,
                            Mat4::from_translation(spot),
                            WHITE,
                            lights,
                            0.0,
                        );
                        continue;
                    }
                    let cloth = Color::new(0.7, 0.55, 0.45, 1.0);
                    let pole = Color::new(0.35, 0.28, 0.22, 1.0);
                    for dx in [-0.55f32, 0.55] {
                        shaded_box(spot + vec3(dx, 0.6, 0.0), vec3(0.08, 1.2, 0.08), pole, 0.85);
                    }
                    if changed {
                        shaded_box(spot + Vec3::Y * 0.95, vec3(1.1, 0.5, 0.04), cloth, 0.9);
                    } else {
                        shaded_box(
                            spot + vec3(-0.3, 1.05, 0.0),
                            vec3(0.5, 0.3, 0.04),
                            cloth,
                            0.9,
                        );
                        shaded_box(
                            spot + vec3(0.32, 0.88, 0.0),
                            vec3(0.45, 0.22, 0.04),
                            cloth,
                            0.9,
                        );
                    }
                }
            }
        }
    }

    /// 핵(문지기가 남긴 것): 떠서 돈다 + 발밑 고리.
    /// 화로 곁의 등불(0402): 놓인 것은 받침 위에 작은 불(자리마다의 빛), 다음에 놓을 자리는 꺼진 받침 하나 — 비어 있는 자리가
    /// 무엇을 하는 곳인지 스스로 말한다. 불은 받침과 따로 그린다(빛의 갈래가 돌을 물들이지 않게).
    fn hearth_lamps(&mut self, run: &StageRun, w: &World, lights: &[Light], fl: &Drape) {
        let Some(e) = self.lib.get("hearth_lamp") else {
            return;
        };
        let (Some(dish), Some(flame)) = (e.model.node("lamp_dish"), e.model.node("glow_flame"))
        else {
            return;
        };
        let gone = |i: usize| [(i, Quat::IDENTITY, Vec3::ZERO)];
        e.model.pose_with(None, 0.0, &gone(flame), &mut self.pose);
        let lit = run.lamps.lit().map(|(p, _)| p);
        for p in lit.chain(run.lamps.empty()) {
            fl.shadow(p, 0.24);
            let inst = Mat4::from_translation(p);
            self.batch.model(e, &self.pose, inst, WHITE, lights, 0.0);
        }
        e.model.pose_with(None, 0.0, &gone(dish), &mut self.pose);
        for (p, hue) in run.lamps.lit() {
            let (tall, sway) = lamp_flicker(w.time, p);
            let inst = Mat4::from_translation(p + Vec3::Y * LAMP_WICK)
                * Mat4::from_rotation_z(sway)
                * Mat4::from_scale(vec3(1.0, tall, 1.0))
                * Mat4::from_translation(Vec3::Y * -LAMP_WICK);
            self.batch
                .model(e, &self.pose, inst, LAMP_HUES[hue], lights, 1.0);
        }
    }

    fn core_crystal(&mut self, run: &StageRun, w: &World, lights: &[Light], fl: &Drape) {
        if let (Some(core), Phase::Core) = (run.core, run.phase) {
            let bob = (w.time * 2.0).sin_d() * 0.15;
            let p = core + Vec3::Y * (0.9 + bob);
            match self.lib.get("core_crystal") {
                Some(e) => {
                    let a = e.pick(&["pulse", "idle"]);
                    e.model.pose(a, w.time, &mut self.pose);
                    let inst = Mat4::from_translation(p) * Mat4::from_rotation_y(w.time * 1.2);
                    self.batch.model(e, &self.pose, inst, WHITE, lights, 1.0);
                }
                None => shaded_box(p, Vec3::splat(0.45), Color::new(1.0, 0.7, 0.3, 1.0), 0.2),
            }
            fl.ring(
                core,
                1.0 + 0.15 * (w.time * 3.0).sin_d(),
                0.0,
                360.0,
                Color::new(1.0, 0.75, 0.35, 0.6),
            );
        }
    }
}

fn way_down(run: &StageRun, w: &World, fl: &Drape) {
    // 지역 잇기(0118): 열린 바닥 길은 아래로 빠지는 어두운 구멍(겹 원판 — 가장자리 흙빛 → 안쪽 검정) + 바닥에서 올라오는 옅은 남보라 빛,
    // 오르는 길은 마을 어귀 바닥의 빛 웅덩이(위에서 새는 빛 — 갈 곳 빛기둥과 같은 호박색, 낮게).
    if let (Some(d), Phase::Down) = (run.down_at, run.phase) {
        // 겹 원판은 바닥보다 조금 띄운다(같은 높이면 석판 면에 묻혔다 — 0118 헤드리스).
        let d = d + Vec3::Y * 0.05;
        fl.sector(d, 1.5, 0.0, 360.0, Color::new(0.24, 0.18, 0.16, 0.95));
        fl.sector(d, 1.15, 0.0, 360.0, Color::new(0.08, 0.06, 0.1, 1.0));
        fl.sector(d, 0.7, 0.0, 360.0, Color::new(0.02, 0.01, 0.04, 1.0));
        let pulse = 0.5 + 0.5 * (w.time * 1.6).sin_d();
        let glow = Color::new(0.55, 0.45, 0.9, 0.16 + 0.12 * pulse);
        glow_column(d, d + Vec3::Y * 1.6, 1.0, 0.8, glow, with_a(glow, 0.0));
    }
}

fn light_shafts(run: &StageRun, w: &World, fl: &Drape) {
    // 천장 틈 빛줄기(0118 T2, KB conveying-descent "방 안의 위"): 위는 좁고 아래는 넓은 비스듬한 기둥(위가 밝다) + 바닥 빛 웅덩이.
    // 기울기는 달빛 쪽 — 땅속의 옅은 달빛과 같은 빛이 틈으로 든다.
    let lean = vec3(-LIGHT_DIR.x, 0.0, -LIGHT_DIR.z).normalize_or_zero() * 2.2;
    for s in run.level.marks_of(crate::stage::SHAFT_GLYPH) {
        let breath = 0.85 + 0.15 * (w.time * 0.7 + s.x * 0.3).sin_d();
        // 0325: 테두리가 또렷한 원판 둘 · 원뿔대 대신 가장자리로 사라지는 웅덩이와 기둥 — 빛은 끝이 없다.
        fl.pool(s, 2.4, Color::new(0.78, 0.8, 0.98, 0.34 * breath));
        let top = s + lean + Vec3::Y * 9.0;
        glow_column(
            s,
            top,
            1.7,
            0.55,
            Color::new(0.75, 0.78, 0.95, 0.2 * breath),
            Color::new(0.8, 0.82, 1.0, 0.46 * breath),
        );
        // 심: 틈에서 곧게 떨어지는 가장 밝은 줄(껍질만으로는 어두운 굴에서 묻혔다).
        glow_column(
            s,
            top,
            0.8,
            0.25,
            Color::new(0.8, 0.83, 1.0, 0.1 * breath),
            Color::new(0.86, 0.88, 1.0, 0.34 * breath),
        );
    }
}

/// 오르는 길(0118): 마을 어귀 바닥의 빛 웅덩이 — 위에서 새는 빛(갈 곳 빛기둥과 같은 호박색, 낮게).
fn way_up(run: &StageRun, w: &World, fl: &Drape) {
    if let Some(u) = run.up_at {
        let pulse = 0.5 + 0.5 * (w.time * 1.2).sin_d();
        // 0325: 고리 안의 판판한 원판 대신 고리 밖으로 번지는 웅덩이(빛은 고리에서 끊기지 않는다). 고리는 기둥보다 먼저.
        fl.pool(u, 2.4, with_a(GUIDE_COLOR, 0.3 + 0.1 * pulse));
        fl.ring(u, 1.3, 0.0, 360.0, with_a(GUIDE_COLOR, 0.45));
        glow_column(
            u,
            u + Vec3::Y * 4.0,
            1.15,
            0.9,
            with_a(GUIDE_COLOR, 0.12 + 0.08 * pulse),
            with_a(GUIDE_COLOR, 0.0),
        );
    }
}

fn chest_drops(run: &StageRun, w: &World, fl: &Drape) {
    // 떨어진 아이템(0131): 상자에서 포물선으로 튀어나와 내려앉고, 내려앉은 뒤 천천히 돌며 떠 있는 흰 마름모 + 흰 빛기둥.
    for (j, (p, chest, age)) in run.drops.iter().enumerate() {
        let k = (age / crate::stage::DROP_SETTLE).clamp(0.0, 1.0);
        let from = run.chest.at.get(*chest).copied().unwrap_or(*p) + Vec3::Y * 0.7;
        let to = *p + Vec3::Y * 0.45;
        let arc = from.lerp(to, k) + Vec3::Y * (4.0 * k * (1.0 - k)) * 1.0;
        let bob = if k >= 1.0 {
            0.06 * (w.time * 2.4 + j as f32).sin_d()
        } else {
            0.0
        };
        let c = arc + Vec3::Y * bob;
        fl.shadow(*p, 0.22);
        let rot = Quat::from_rotation_y(w.time * 1.4 + j as f32)
            * Quat::from_rotation_z(std::f32::consts::FRAC_PI_4)
            * Quat::from_rotation_x(std::f32::consts::FRAC_PI_4);
        // 몸은 결정(팔면체 — 0142: 정육면체는 디버그 상자로 읽혔다) + 카메라를 보는 둥근 빛무리.
        // 빛기둥 앞에 둔다(`loot_front`) — 기둥 속에 두면 흰 기둥에 흰 몸이 묻혔다.
        let c = loot_front(c);
        loot_body(
            c,
            &octa_faces(vec2(0.15, 0.15), 0.23, 0.23),
            LOOT_CHEST,
            rot,
        );
        glow_disc(c, 0.3, with_a(LOOT_CHEST, 0.3));
        if k >= 1.0 {
            loot_beam(
                fl,
                *p,
                LOOT_CHEST,
                loot_fade(*p, w.player.pos),
                w.time,
                7.0 + j as f32,
            );
        }
    }
}

/// 떨어진 아이템의 몸이 뜨는 높이(m)와 모델의 반지름(m — 부위를 이 크기로 맞춘다: 작은 장신구도 검도 같은 눈에 띄는 크기).
const DROP_FLOAT: f32 = 0.7;
const DROP_MODEL_R: f32 = 0.6;
/// 빛기둥이 서는 높이(몸 위에서 — 반투명한 기둥이 몸을 덮으면 몸의 색이 기둥 색으로 물든다).
const DROP_BEAM_FROM: f32 = 1.35;

/// 떨어진 아이템의 몸 자리: 제자리에서 솟았다 내려앉고(떨어지는 동안은 줍지 못한다), 내려앉은 뒤에는 떠서 숨 쉰다.
fn drop_float(d: &crate::stage::ItemDrop, time: f32, j: usize) -> Vec3 {
    let k = (d.age / crate::stage::DROP_SETTLE).clamp(0.0, 1.0);
    let bob = if k >= 1.0 {
        0.06 * (time * 2.4 + 1.7 * j as f32).sin_d()
    } else {
        0.0
    };
    d.pos + Vec3::Y * (DROP_FLOAT + 2.4 * k * (1.0 - k) + bob)
}

fn item_drops(run: &StageRun, w: &World, fl: &Drape, solid: &[bool]) {
    // 떨어진 아이템 하나하나(0226 — 엘리트·문지기의 것 · 내려놓은 것)의 빛: 등급의 빛 기둥 + 빛무리 — 드물수록 기둥이 굵고 높다.
    // 몸은 그 아이템의 모델(`drop_models`), 모델이 없는 것만 여기서 결정으로.
    for (j, d) in run.item_drops.iter().enumerate() {
        let p = d.pos;
        let k = (d.age / crate::stage::DROP_SETTLE).clamp(0.0, 1.0);
        let [r, g, b] = d.item.rarity.glow();
        let col = Color::new(r, g, b, 1.0);
        let rank = d.item.rarity.rank() as f32;
        let c = drop_float(d, w.time, j);
        let has_model = solid.get(j).copied().unwrap_or(false);
        fl.shadow(p, 0.22);
        if !has_model {
            let rot = Quat::from_rotation_y(w.time * 1.4 + 1.7 * j as f32)
                * Quat::from_rotation_z(std::f32::consts::FRAC_PI_4)
                * Quat::from_rotation_x(std::f32::consts::FRAC_PI_4);
            loot_body(
                loot_front(c),
                &octa_faces(vec2(0.15, 0.15), 0.23, 0.23),
                col,
                rot,
            );
        }
        // 빛무리는 몸의 **뒤에**(카메라에서 먼 쪽 — 몸이 가려 준다: 앞에 두면 몸이 빛 색으로 물든다).
        let back = c - (look().eye - c).normalize_or_zero() * 0.5;
        glow_disc(back, 0.5 + 0.07 * rank, with_a(col, 0.3 + 0.05 * rank));
        if k >= 1.0 {
            let fade = loot_fade(p, w.player.pos);
            if fade > 0.01 {
                // 바닥의 고리 + 몸 위에서 솟는 기둥(드물수록 굵고 높다) + 기둥을 타고 오르는 빛 알갱이.
                let pulse = 0.85 + 0.15 * (w.time * 2.0 + j as f32).sin_d();
                let top = p + Vec3::Y * DROP_BEAM_FROM;
                fl.ring(p, 0.42 + 0.06 * rank, 0.0, 360.0, with_a(col, 0.5 * fade));
                let end = with_a(col, 0.0);
                glow_column(
                    top,
                    top + Vec3::Y * (1.8 + 0.5 * rank),
                    0.15 + 0.03 * rank,
                    0.1,
                    with_a(col, 0.9 * fade * pulse),
                    end,
                );
                glow_column(
                    top,
                    top + Vec3::Y * (1.4 + 0.5 * rank),
                    0.4 + 0.1 * rank,
                    0.3,
                    with_a(col, 0.3 * fade),
                    end,
                );
                for n in 0..3 {
                    let u = (w.time * 0.55 + n as f32 / 3.0 + j as f32 * 0.37).fract();
                    let x = (j as f32 * 1.3 + n as f32 * 2.1 + w.time).sin_d() * 0.1;
                    gem(
                        top + vec3(x, u * (1.6 + 0.5 * rank), -x),
                        0.09,
                        with_a(col, (1.0 - u) * fade),
                    );
                }
                // 드문 것·고유한 것: 바닥의 큰 고리 한 겹 더 — 멀리서도 "좋은 것이 떨어졌다".
                if rank >= 2.0 {
                    fl.ring(
                        p,
                        0.62 + 0.1 * rank,
                        0.0,
                        360.0,
                        with_a(col, 0.28 * fade * pulse),
                    );
                }
            }
        }
    }
}

fn hidden_finds(run: &StageRun, w: &World, fl: &Drape) {
    // 숨은 물건(0105): 흔적 자리의 작은 빛 — 등잔 +1은 금빛, 한 모금 +1은 민트(0037 생명 색). 살짝 떠서 숨 쉬고 발밑에 옅은 테.
    // 생김새는 성소의 종과 닮지 않게(lore — 울리는 종은 보이지 않는다): 둥근 덩어리 하나.
    for (i, (p, kind, _)) in run.hidden.list.iter().enumerate() {
        if run.hidden.found.get(i).copied().unwrap_or(true) {
            continue;
        }
        // 떨어진 아이템의 빛기둥(0131): 종류 색, 가까이 와야 서서히 — 뒤지는 맛은 남긴다.
        let beam_col = match kind {
            crate::stage::Find::Lamp => LOOT_LAMP,
            crate::stage::Find::Sip => LOOT_SIP,
            crate::stage::Find::Shard | crate::stage::Find::Stone => LOOT_SHARD,
            crate::stage::Find::Garb => LOOT_GARB,
        };
        loot_beam(
            fl,
            *p,
            beam_col,
            loot_fade(*p, w.player.pos),
            w.time,
            i as f32,
        );
        let k = 0.5 + 0.5 * (w.time * 2.2 + i as f32 * 1.7).sin_d();
        // 종소리 조각(0106): 가늘고 긴 크림빛 조각이 천천히 돌며 떤다 — 덩어리(등잔·한 모금)와 모양부터 다르게, 종 꼴은 아니게.
        // 옛 숫돌 자리도 조각이다(0308 — `Find::counts_as`).
        if kind.counts_as() == crate::stage::Find::Shard {
            let col = Color::new(0.96, 0.92, 0.82, 1.0);
            let c = *p + Vec3::Y * (0.55 + 0.06 * k);
            fl.shadow(*p, 0.2);
            let tremble = (w.time * 23.0 + i as f32).sin_d() * 0.04;
            // 깨진 조각(0142): 한쪽이 길고 납작한 결정 — 위가 길고 아래가 짧아 종 꼴도 상자도 아니다.
            let c = loot_front(c);
            // 가는 꼴이라 테는 배율이 아니라 두께로(같은 배율이면 1px도 안 됐다).
            loot_rimmed(
                c,
                &octa_faces(vec2(0.13, 0.085), 0.34, 0.16),
                &octa_faces(vec2(0.18, 0.135), 0.4, 0.22),
                col,
                Quat::from_rotation_y(w.time * 0.9 + i as f32)
                    * Quat::from_rotation_z(0.35 + tremble),
            );
            glow_disc(c, 0.26, with_a(col, 0.14 + 0.1 * k));
            fl.ring(
                *p,
                0.5 + 0.12 * k,
                0.0,
                360.0,
                with_a(Color::new(0.95, 0.81, 0.49, 1.0), 0.2 + 0.25 * k),
            );
            continue;
        }
        // 덧옷(0176): 개어 놓은 천 — 납작하고 넓은 둥근 덩이가 바닥 가까이에서 천천히 돈다(빛나는 덩이·조각과 키부터 다르게).
        if *kind == crate::stage::Find::Garb {
            let col = Color::new(0.84, 0.78, 0.92, 1.0);
            let c = loot_front(*p + Vec3::Y * (0.32 + 0.04 * k));
            fl.shadow(*p, 0.32);
            let folded: Vec<[Vec3; 3]> = ball_faces(0.2)
                .into_iter()
                .map(|t| t.map(|v| vec3(v.x * 1.35, v.y * 0.42, v.z)))
                .collect();
            loot_body(
                c,
                &folded,
                col,
                Quat::from_rotation_y(w.time * 0.5 + i as f32),
            );
            glow_disc(c, 0.3, with_a(col, 0.18 + 0.12 * k));
            fl.ring(
                *p,
                0.62 + 0.12 * k,
                0.0,
                360.0,
                with_a(col, 0.22 + 0.22 * k),
            );
            continue;
        }
        let col = match kind {
            crate::stage::Find::Lamp => Color::new(0.95, 0.81, 0.49, 1.0),
            _ => Color::new(0.65, 0.86, 0.78, 1.0),
        };
        let c = *p + Vec3::Y * (0.45 + 0.08 * k);
        fl.shadow(*p, 0.25);
        // 둥근 덩이(0142, 0037 둥근 것 = 산 것) + 숨 쉬는 빛무리.
        let c = loot_front(c);
        loot_body(
            c,
            &ball_faces(0.17),
            col,
            Quat::from_rotation_y(w.time * 0.8 + i as f32),
        );
        glow_disc(c, 0.3 + 0.04 * k, with_a(col, 0.25 + 0.2 * k));
        fl.ring(*p, 0.6 + 0.15 * k, 0.0, 360.0, with_a(col, 0.25 + 0.25 * k));
    }
}

/// 떼 마당의 잔불 무더기(0310): 고인 동안 바닥에 호박빛 테가 숨 쉰다(쉼터의 테보다 붉고 작게 — 화로와 헷갈리지 않게, 테 하나는 넓고
/// 옅게 무리가 선 둘레까지). 거둔 자리는 재처럼 어두운 테 하나.
fn hoard_glow(run: &StageRun, w: &World, fl: &Drape) {
    for (k, y) in run.yards.iter().enumerate() {
        if y.taken {
            fl.ring(y.center, 0.7, 0.0, 360.0, Color::new(0.25, 0.2, 0.18, 0.35));
            continue;
        }
        let b = 0.5 + 0.5 * (w.time * 1.6 + k as f32 * 2.1).sin_d();
        fl.ring(
            y.center,
            0.7 + 0.1 * b,
            0.0,
            360.0,
            Color::new(1.0, 0.45, 0.15, 0.45 + 0.3 * b),
        );
        fl.ring(
            y.center,
            1.4 + 0.2 * b,
            0.0,
            360.0,
            Color::new(1.0, 0.55, 0.2, 0.12 + 0.1 * b),
        );
    }
}

fn rest_rings(run: &StageRun, w: &World, fl: &Drape) {
    // 쉼터(0032): 발밑 테 — 아직 안 쉰 곳은 옅게, 다시 일어설 곳은 금빛으로 숨 쉬듯. 쉬는 순간 빛이 퍼진다.
    for (i, r) in run.rests.iter().enumerate() {
        let home = run.rest_at.is_some_and(|(j, _)| j == i);
        // 잔불로 살 것이 있으면(0064 M4) 쉼터마다 호박빛 테가 하나 더 숨 쉰다 — 쓸 곳이 보이게.
        if run.shop_ready {
            let k = 0.5 + 0.5 * (w.time * 3.0 + i as f32).sin_d();
            fl.ring(
                *r,
                1.5 + 0.3 * k,
                0.0,
                360.0,
                Color::new(1.0, 0.7, 0.3, 0.25 + 0.3 * k),
            );
        }
        let col = if home {
            Color::new(1.0, 0.8, 0.4, 0.55 + 0.25 * (w.time * 2.0).sin_d())
        } else {
            Color::new(0.9, 0.7, 0.45, 0.25)
        };
        fl.ring(*r, 1.0, 0.0, 360.0, col);
        if home && run.since_rest < 0.8 {
            let k = run.since_rest / 0.8;
            fl.ring(
                *r + Vec3::Y * (0.6 * k),
                1.0 + 2.5 * k,
                0.0,
                360.0,
                Color::new(1.0, 0.85, 0.5, 0.9 * (1.0 - k)),
            );
        }
    }
}

/// 등불의 빛(0402 — `lamps::HUES`): 호박 · 젖빛 · 이끼. 붉은빛(위험 예고) · 푸른빛과 보랏빛(아이템 등급 · 실)은 쓰지 않는다.
const LAMP_HUES: [Color; crate::stage::lamps::HUES] = [
    Color::new(1.0, 0.72, 0.36, 1.0),
    Color::new(1.0, 0.95, 0.84, 1.0),
    Color::new(0.74, 0.92, 0.5, 1.0),
];
/// 심지의 높이(m — 모델 `hearth_lamp`의 불꽃 밑동).
const LAMP_WICK: f32 = 0.3;

/// 등불 하나의 흔들림: (키, 기울기) — 자리마다 박자가 다르다.
fn lamp_flicker(time: f32, p: Vec3) -> (f32, f32) {
    let t = time + p.x * 1.7 + p.z * 0.9;
    (
        1.0 + 0.1 * (t * 7.0).sin_d() + 0.06 * (t * 11.3).sin_d(),
        0.07 * (t * 2.3).sin_d(),
    )
}

/// 등불의 빛(0402): 놓인 등불의 발밑에 옅은 웅덩이, 손이 닿는 다음 자리에는 고리 하나.
fn lamp_glows(run: &StageRun, w: &World, fl: &Drape) {
    for (p, hue) in run.lamps.lit() {
        let k = lamp_flicker(w.time, p).0;
        fl.pool(p, LAMP_POOL * k, with_a(LAMP_HUES[hue], LAMP_POOL_A));
    }
    let near = run.lamps.near.filter(|_| run.lamps.ready);
    if let Some(p) = near.and_then(|h| run.lamps.next(h)) {
        fl.ring(p, 0.5, 0.0, 360.0, with_a(GUIDE_COLOR, 0.6));
    }
}

/// 발밑 빛 웅덩이의 반지름(m)과 진하기.
const LAMP_POOL: f32 = 1.5;
const LAMP_POOL_A: f32 = 0.3;

fn guide_beam(run: &StageRun, w: &World, fl: &Drape) {
    // 갈 곳의 빛기둥(0060 W1): 멀리서도 보이는 세로 기둥 둘(바깥 옅게·안쪽 밝게) + 발밑 고리, 숨 쉬듯.
    // 열린 바닥 길(0118)은 가까이 오면 기둥을 걷는다 — 밝은 기둥 밑동이 어두운 구멍을 덮었다(헤드리스). 멀리서는 그대로 길 안내.
    let near_hole = run.phase == Phase::Down
        && run
            .goal()
            .is_some_and(|g| vec2(g.x - w.player.pos.x, g.z - w.player.pos.z).length() < 8.0);
    if let Some(g) = run.goal().filter(|_| !near_hole) {
        let pulse = 0.5 + 0.5 * (w.time * GUIDE_PULSE).sin_d();
        // 0325: 원통 둘(유리관으로 읽혔다) 대신 가장자리로 사라지는 기둥 둘 + 발밑의 부드러운 웅덩이. 고리는 그대로(멀리서의 표지).
        let top = with_a(GUIDE_COLOR, 0.0);
        fl.pool(
            g,
            GUIDE_BEAM_R * 2.0,
            with_a(GUIDE_COLOR, 0.3 + 0.1 * pulse),
        );
        // 고리는 기둥보다 먼저(기둥의 띠도 깊이를 쓴다 — 뒤에 그리면 고리의 먼 반쪽이 띠에 가린다).
        fl.ring(
            g,
            GUIDE_BEAM_R + 0.4 + 0.3 * pulse,
            0.0,
            360.0,
            with_a(GUIDE_COLOR, 0.7),
        );
        glow_column(
            g,
            g + Vec3::Y * GUIDE_BEAM_H,
            GUIDE_BEAM_R * 1.25,
            GUIDE_BEAM_R * 0.9,
            with_a(GUIDE_COLOR, 0.3 + 0.12 * pulse),
            top,
        );
        glow_column(
            g,
            g + Vec3::Y * (GUIDE_BEAM_H * 0.8),
            GUIDE_BEAM_R * 0.55,
            GUIDE_BEAM_R * 0.35,
            with_a(GUIDE_COLOR, 0.5 + 0.2 * pulse),
            top,
        );
    }
}

/// 갈 곳 빛(0060 W1): 색(화로와 같은 호박색 — 스테이지 내내 "이 빛 = 갈 길"), 숨 쉬는 빠르기(rad/s), 빛기둥 반지름·높이(m), 곁 모델을 물들이는 빛 반지름(m).
pub(super) const GUIDE_COLOR: Color = Color::new(1.0, 0.68, 0.3, 1.0);

pub(super) const GUIDE_PULSE: f32 = 2.4;

/// 실이 쥔 것(0392 7절)의 감은 실의 밝기(모델 칸 빛에 곱한다): 멀리서는 가장 짙은 보라로 가라앉고, 곁에 서면 밝아진다.
/// 그리는 크기(모델의 배): 모델은 물건의 실제 크기(양동이 0.45m)로 지었다 — 방랑자 곁에서 한눈에 읽히게 키운다(화면 판정).
const HELD_SCALE: f32 = 1.5;
/// 새긴 돌의 틀어짐 가운데 물건이 받는 몫: 물건의 낯(바퀴의 살 · 종 조각의 굽은 벽)이 화면 쪽을 보아야 무엇인지 읽힌다 — 다 받으면
/// 바퀴가 날로 서서 막대로 보였다(화면 판정).
const HELD_YAW: f32 = 0.2;
const HELD_FAR: f32 = 0.62;
const HELD_NEAR: f32 = 1.25;
const GUIDE_BEAM_R: f32 = 1.4;
const GUIDE_BEAM_H: f32 = 9.0;

pub(super) const GUIDE_LIGHT_R: f32 = 8.0;

/// 문이 다 열리는 초(스테이지가 `gate_open`을 이만큼까지 올린다).
pub(super) const GATE_TIME: f32 = crate::stage::GATE_OPEN_TIME;

/// 문 모델의 문틀이 막는 상자보다 앞뒤로 더 나온 만큼(m, `gate.glb` ±0.62 − 상자 ±0.4).
const GATE_FRAME_EXTRA: f32 = 0.22;

/// 닫힌(또는 열리는 중인) 스테이지 문의 지금 상자 — 다 열렸으면 없음(0091). 열리며 가라앉는 만큼 위가 낮아진다.
pub(super) fn gate_box(run: &StageRun) -> Option<Aabb> {
    let (g, _) = run.level.gate?;
    let k = (run.gate_open / GATE_TIME).clamp(0.0, 1.0);
    (k < 1.0).then(|| {
        let mut b = g;
        b.max.y -= k * 4.5;
        // 모델의 문틀은 막는 상자보다 두껍다(±0.62m 대 ±0.4m) — 가림 판정은 보이는 두께로.
        b.min.z -= GATE_FRAME_EXTRA;
        b.max.z += GATE_FRAME_EXTRA;
        b
    })
}

/// 떨어진 아이템의 빛기둥 색(0131 — 종류마다, 갈 곳의 호박빛 `GUIDE_COLOR`는 쓰지 않는다: KB wayfinding "그 색 = 갈 길").
const LOOT_LAMP: Color = Color::new(0.98, 0.9, 0.62, 1.0);
const LOOT_SIP: Color = Color::new(0.62, 0.92, 0.8, 1.0);
const LOOT_SHARD: Color = Color::new(0.96, 0.94, 0.86, 1.0);
/// 덧옷(0176): 옅은 라벤더 — 금빛(등잔)·민트(한 모금)·크림(조각)과 갈린다.
const LOOT_GARB: Color = Color::new(0.86, 0.8, 0.98, 1.0);
const LOOT_CHEST: Color = Color::new(0.9, 0.93, 1.0, 1.0);
/// 빛기둥이 다 보이는 거리·사라지는 거리(m) — 가까이 와야 서서히(사장 2026-11-09 "가까이서만 서서히").
const LOOT_NEAR: f32 = 10.0;
const LOOT_FAR: f32 = 14.0;

/// 방랑자와의 거리로 빛기둥의 세기 0..1.
fn loot_fade(at: Vec3, player: Vec3) -> f32 {
    let d = vec2(at.x - player.x, at.z - player.z).length();
    ((LOOT_FAR - d) / (LOOT_FAR - LOOT_NEAR)).clamp(0.0, 1.0)
}

/// 떨어진 아이템의 빛기둥(0131, 디아블로식 — 갈 곳 기둥보다 훨씬 가늘고 낮게): 안쪽 밝은 심 + 바깥 옅은 껍질 + 위로 오르는 반짝임 셋 + 발밑 테.
fn loot_beam(fl: &Drape, p: Vec3, col: Color, fade: f32, time: f32, seed: f32) {
    if fade <= 0.01 {
        return;
    }
    let pulse = 0.85 + 0.15 * (time * 2.0 + seed).sin_d();
    // 0325: 가는 심 + 옅은 껍질 — 둘 다 가장자리로 사라지는 기둥.
    let top = with_a(col, 0.0);
    glow_column(
        p,
        p + Vec3::Y * 2.6,
        0.16,
        0.1,
        with_a(col, 0.9 * fade * pulse),
        top,
    );
    glow_column(
        p,
        p + Vec3::Y * 2.0,
        0.42,
        0.3,
        with_a(col, 0.3 * fade),
        top,
    );
    fl.ring(p, 0.42, 0.0, 360.0, with_a(col, 0.45 * fade));
    for k in 0..3 {
        let u = (time * 0.55 + k as f32 / 3.0 + seed * 0.37).fract();
        let a = (1.0 - u) * fade;
        let x = (seed * 1.3 + k as f32 * 2.1 + time).sin_d() * 0.08;
        gem(p + vec3(x, 0.2 + u * 2.3, -x), 0.09, with_a(col, a));
    }
}

/// 줍는 것의 몸 음영(0142): 스스로 빛나는 것이라 그늘진 면도 조금은 남긴다(면이 읽힐 만큼은 진하게).
const LOOT_SHADE: f32 = 0.5;
/// 줍는 것의 몸을 빛기둥 앞으로 당기는 거리(m — 기둥 바깥 반지름보다 조금 더)·어두운 테의 두께(몸의 배율)·테를 뒤로 미는 거리.
const LOOT_FRONT: f32 = 0.3;
const LOOT_RIM: f32 = 1.35;
const LOOT_RIM_BACK: f32 = 0.06;

/// 빛기둥 앞(카메라 쪽)의 자리 — 줍는 것의 몸이 기둥의 빛에 묻히지 않게.
fn loot_front(p: Vec3) -> Vec3 {
    p + (look().eye - p).normalize_or_zero() * LOOT_FRONT
}

/// 줍는 것의 몸(0142): 면마다 음영 + 뒤에 깔린 어두운 같은 꼴(조금 크게 — 밝은 빛기둥·바닥 위에서 테가 된다).
fn loot_body(c: Vec3, faces: &[[Vec3; 3]], col: Color, rot: Quat) {
    let grown: Vec<[Vec3; 3]> = faces.iter().map(|t| t.map(|p| p * LOOT_RIM)).collect();
    loot_rimmed(c, faces, &grown, col, rot);
}

/// `loot_body`의 속: 테의 꼴(`rim`)을 따로 받는다.
fn loot_rimmed(c: Vec3, faces: &[[Vec3; 3]], rim: &[[Vec3; 3]], col: Color, rot: Quat) {
    let back = c - (look().eye - c).normalize_or_zero() * LOOT_RIM_BACK;
    let dark = Color::new(col.r * 0.2, col.g * 0.17, col.b * 0.28, 1.0);
    shaded_tris(back, rim, dark, 0.0, rot);
    shaded_tris(c, faces, col, LOOT_SHADE, rot);
}
/// 엎어진 항아리(0142): 눕힌 각(라디안)·배가 땅에 닿게 올리는 높이(m).
const JAR_LIE: f32 = 1.38;
const JAR_LIE_LIFT: f32 = 0.2;

/// 모인 실(0388 — 회색 상자): 서 있는 실벽은 옅은 실빛 상자. 맞을 수 있는 매듭은 모델(`things.rs`)이 그린다. 쓰러지는
/// 예고 동안의 벽은 여기서 그리지 않는다(`falling_walls` — 배우 뒤에 비쳐 보이게). 바닥의 구덩이 · 다리 · 띠 예고는 `telegraph::seam`.
fn seam_walls(w: &World) {
    use crate::world::seam::WallState;
    for wall in w
        .seam
        .walls
        .iter()
        .filter(|w| w.state == WallState::Standing)
    {
        // 줄 묶음(`thread_wall.glb`, 0394 — `things.rs`)의 속: 틈으로 뒤가 비치지 않게 조금 작은 상자.
        let (c, s) = (wall.body.center(), wall.body.size());
        let (x, z) = if s.x >= s.z {
            (0.84, 0.46)
        } else {
            (0.46, 0.84)
        };
        let core = s * vec3(x, 0.9, z);
        shaded_box(c - Vec3::Y * ((s.y - core.y) * 0.5), core, SEAM_CORE, 0.6);
    }
}

/// 실벽의 빛깔(쓰러질 때의 비치는 상자 — 옅은 실빛).
const SEAM_WALL: Color = Color::new(0.8, 0.78, 0.72, 1.0);
/// 실벽 속의 빛깔(줄 사이의 그늘).
const SEAM_CORE: Color = Color::new(0.5, 0.48, 0.43, 1.0);
/// 쓰러지는 예고 동안 실벽이 옅어지는 끝(Stage 7 QA 1) · 그만큼 옅어지기까지의 예고 몫.
const SEAM_WALL_SEE: f32 = 0.28;
const SEAM_WALL_FADE: f32 = 0.2;

/// 쓰러지는 실벽(Stage 7 QA 1 — 회색 상자): 벽은 쓰러질 쪽(북 = 화면 위)으로 기울어 낮아지며, 예고가 시작되면 곧 옅어져 그 뒤 바닥의
/// 띠 예고와 깔릴 적이 비쳐 보인다 — 쓰러질 띠가 벽 바로 뒤(화면 위)에 누워 벽 높이(= 띠 길이)의 상자가 띠를 다 가렸다. 반투명이라
/// 배우 · 바닥 예고 뒤에 그린다(`stage_glows`와 같은 자리 — 0220).
pub(super) fn falling_walls(w: &World) {
    use crate::world::seam::WallState;
    for wall in &w.seam.walls {
        let WallState::Falling(_) = wall.state else {
            continue;
        };
        let tip = wall.telling().unwrap_or(1.0);
        // 기울기는 높이를 낮추고 쓰러질 쪽으로 미는 것으로(회색 상자 — 돌리지 않는다).
        let mut b = wall.body;
        let tall = b.max.y - b.min.y;
        b.max.y -= tall * 0.35 * tip * tip;
        let lean = wall.dir * (tall * 0.15 * tip * tip);
        let a = 1.0 - (1.0 - SEAM_WALL_SEE) * (tip / SEAM_WALL_FADE).min(1.0);
        shaded_box(b.center() + lean, b.size(), with_a(SEAM_WALL, a), 0.6);
    }
}

/// 꺾임(0388 3절 · 9절 6 — 끝 장면의 그림): 풀린 실이 흘러가는 마른 굵은 뿌리(`Ring::drift` — 싸움터 북쪽 끝의 `r`)가 바닥에서 일어나
/// 북벽(깊은 쪽) 안으로 꺾여 들어가는 마디들. 그림(빛깔 없는 옅은 잿빛 굵은 뿌리)과 풀린 뒤의 실 자국이 같이 쓴다.
pub(super) fn bent_root(at: Vec3) -> [Vec3; 5] {
    [
        at + vec3(-0.6, 0.25, 1.5),
        at + vec3(-0.1, 0.45, 0.4),
        at + vec3(0.2, 1.1, -0.5),
        at + vec3(0.35, 2.1, -1.2),
        at + vec3(0.4, 3.4, -2.0),
    ]
}

/// 꺾임의 뿌리 한 그루(`bent_root`의 마디마다 굵기가 줄어드는 상자) — 빛깔 없는 옅은 잿빛(0388 2절 — 실은 옅은 흰빛, 꺾임 뒤의
/// 마른 뿌리는 잿빛).
fn draw_bent_root(at: Vec3) {
    const ASH: Color = Color::new(0.7, 0.69, 0.66, 1.0);
    let pts = bent_root(at);
    for (n, ab) in pts.windows(2).enumerate() {
        let (a, b) = (ab[0], ab[1]);
        let d = b - a;
        let len = d.length();
        if len < 1e-3 {
            continue;
        }
        let thick = 1.0 - 0.13 * n as f32;
        let mid = (a + b) * 0.5;
        let rot = Quat::from_rotation_arc(Vec3::Z, d / len);
        // 마디가 이어 보이게 조금 겹친다.
        shaded_box_rot(
            mid,
            vec3(thick, thick * 0.85, len + thick * 0.4),
            ASH,
            0.55,
            rot,
            mid,
        );
    }
}

/// 놓지 못한 실(0392 5절 · 몸 0393)의 **실** — 몸(`holdfast.glb`) · 곧은 뿌리(`taproot.glb`) · 마디 넷(`holdfast_knot.glb`)은 모델이고
/// (`Renderer::enemy`), 여기서는 그 사이를 잇는 것만 긋는다:
/// - 뿌리 → 마디의 굵은 실: 몸 쪽 끝은 아래팔의 고리 밑(`HOLD_THREAD_ROOT_Y`)에서 나와, 마디의 뒤 손가락이 덩어리에서 나오는 자리
///   (`HOLD_THREAD_KNOT_Y`)에 닿는다. 쥔 마디는 굵고 짙게, 펴진 마디는 가늘고 옅게(빛깔이 짙은 보라에서 옅은 볏짚빛으로 — `open_t`).
/// - 당기는 가닥: 뻗는 동안 · 팽팽히 남은 동안은 무릎 높이의 밝고 굵은 줄(칠 수 있다), 받아쳐졌거나 값을 치른 뒤에는 바닥에 늘어진
///   옅은 세 줄. 마디의 덩어리 꼭대기(`HOLD_STRAND_KNOT_Y`)에서 가닥으로 내려오는 토막이 잇는다.
/// - 붙잡힌 방랑자를 끄는 줄(뿌리의 팔 밑 → 허리).
pub(super) fn hold_threads(w: &World, alpha: f32) {
    const THREAD: Color = Color::new(0.4, 0.34, 0.5, 1.0);
    // 펴진 마디로 가는 실: 흐린 볏짚빛 — 밝은 흰빛은 칠 수 있는 팽팽한 가닥의 것이다.
    const OPEN: Color = Color::new(0.6, 0.55, 0.46, 1.0);
    const TAUT: Color = Color::new(0.96, 0.94, 0.88, 1.0);
    const SLACK: Color = Color::new(0.7, 0.66, 0.74, 0.7);
    /// 팽팽한 가닥의 높이(m — 맞는 자리와 같다) · 굵기(m).
    const STRAND_H: f32 = crate::world::hold::STRAND_HIT_Y;
    const STRAND_THICK: f32 = 0.16;
    // 상태는 한 곳에서 읽는다(`HoldView` — 몸 · 마디 · 가닥 · 끄는 줄이 따로 든다).
    let Some(v) = w.hold_view(alpha) else {
        return;
    };
    let root = v.root;
    let mix = |a: Color, b: Color, k: f32| {
        Color::new(
            a.r + (b.r - a.r) * k,
            a.g + (b.g - a.g) * k,
            a.b + (b.b - a.b) * k,
            a.a + (b.a - a.a) * k,
        )
    };
    for knot in v.knots.iter().flatten() {
        let at = knot.at;
        let out = vec3(at.x - root.x, 0.0, at.z - root.z);
        let len = out.length();
        if len < 1e-3 {
            continue;
        }
        let dir = out / len;
        let grips = knot.grips;
        let back = (knot.open_t / HOLD_OPEN_FADE).clamp(0.0, 1.0);
        let col = mix(THREAD, OPEN, back);
        // 뿌리 → 마디: 뿌리의 겉에서 마디의 뒤 손가락까지. 펴진 마디 쪽은 바닥으로 늘어진다.
        let thick = if grips { 0.3 } else { 0.3 - 0.2 * back };
        let from = root + dir * HOLD_THREAD_ROOT_OUT + Vec3::Y * HOLD_THREAD_ROOT_Y;
        let knot_y = HOLD_THREAD_KNOT_Y + (thick * 0.5 - HOLD_THREAD_KNOT_Y) * back;
        let to = at - dir * HOLD_THREAD_KNOT_IN + Vec3::Y * knot_y;
        let run = to - from;
        let mid = from + run * 0.5;
        let rot = Quat::from_rotation_arc(Vec3::Z, run.normalize());
        shaded_box_rot(mid, vec3(thick, thick, run.length()), col, 0.6, rot, mid);
        // 당기는 가닥.
        let Some(st) = knot.strand else {
            continue;
        };
        let (a, b) = (st.from, st.to);
        let run = b - a;
        if run.length() < 1e-3 {
            continue;
        }
        let f = run.normalize();
        if st.live {
            let m = (a + b) * 0.5 + Vec3::Y * STRAND_H;
            let lie = Quat::from_rotation_arc(Vec3::Z, f);
            shaded_box_rot(
                m,
                vec3(STRAND_THICK, STRAND_THICK, run.length()),
                TAUT,
                0.9,
                lie,
                m,
            );
            // 마디의 덩어리에서 가닥으로 내려오는 토막(굵은 줄 — 가닥이 어느 마디의 것인지).
            let top = at + Vec3::Y * HOLD_STRAND_KNOT_Y;
            let low = a + Vec3::Y * STRAND_H;
            let d = low - top;
            if d.length() > 1e-3 {
                let m = top + d * 0.5;
                let lie = Quat::from_rotation_arc(Vec3::Z, d.normalize());
                shaded_box_rot(
                    m,
                    vec3(STRAND_THICK, STRAND_THICK, d.length()),
                    TAUT,
                    0.9,
                    lie,
                    m,
                );
            }
        } else {
            for s in [-0.12, 0.0, 0.12] {
                let o = vec3(f.z, 0.0, -f.x) * s + Vec3::Y * 0.06;
                line(a + o, b + o, SLACK);
            }
        }
    }
    // 붙잡힌 방랑자를 끄는 가닥(뿌리의 팔 밑 → 허리): 어디로 끌려가는지가 보이게.
    if let Some(p) = v.drag {
        let p = p + Vec3::Y * 0.9;
        let to = vec3(p.x - root.x, 0.0, p.z - root.z);
        let from = root
            + to.try_normalize().unwrap_or(Vec3::Z) * HOLD_THREAD_ROOT_OUT
            + Vec3::Y * HOLD_THREAD_ROOT_Y;
        let d = p - from;
        if d.length() > 1e-3 {
            let m = from + d * 0.5;
            let lie = Quat::from_rotation_arc(Vec3::Z, d.normalize());
            shaded_box_rot(
                m,
                vec3(STRAND_THICK, STRAND_THICK, d.length()),
                TAUT,
                0.9,
                lie,
                m,
            );
        }
    }
    // 마지막 가닥(0392 5절 — 가장 굵은 가닥): 예고는 바닥의 길(두 가장자리 + 뿌리에서 차오르는 가운데 줄), 뻗는 동안은 허리 높이의
    // 굵은 줄, 쥔 뒤에는 뿌리와 방랑자의 손을 잇는다(방랑자가 맞쥐면 빛깔이 돌아온다).
    if let Some(l) = v.last {
        let d = vec3(l.to.x - l.from.x, 0.0, l.to.z - l.from.z);
        if d.length() > 1e-3 {
            let f = d.normalize();
            match l.tell {
                Some(k) => {
                    let side = vec3(f.z, 0.0, -f.x) * crate::tuning::HOLD_LAST_R;
                    let up = Vec3::Y * 0.06;
                    line(l.from + side + up, l.from + d + side + up, SLACK);
                    line(l.from - side + up, l.from + d - side + up, SLACK);
                    line(l.from + up, l.from + d * k + up, TAUT);
                }
                None => {
                    let h = if l.held { 0.9 } else { STRAND_H };
                    let m = l.from + d * 0.5 + Vec3::Y * h;
                    let lie = Quat::from_rotation_arc(Vec3::Z, f);
                    let col = if l.gripped { OPEN } else { TAUT };
                    let thick = STRAND_THICK * 2.2;
                    shaded_box_rot(m, vec3(thick, thick, d.length()), col, 0.9, lie, m);
                }
            }
        }
    }
}

/// 굵은 실의 몸 쪽 끝: 뿌리의 축에서 밖으로(m — 뿌리의 겉) · 높이(m — 아래팔의 고리(밑 ≈ 0.5 m) 밑).
const HOLD_THREAD_ROOT_OUT: f32 = 0.55;
const HOLD_THREAD_ROOT_Y: f32 = 0.2;
/// 굵은 실의 마디 쪽 끝: 마디의 가운데에서 뿌리 쪽으로(m) · 높이(m — 뒤 손가락이 덩어리에서 나오는 자리).
const HOLD_THREAD_KNOT_IN: f32 = 0.3;
const HOLD_THREAD_KNOT_Y: f32 = 0.6;
/// 당기는 가닥이 마디에서 나오는 높이(m — 덩어리의 꼭대기).
const HOLD_STRAND_KNOT_Y: f32 = 1.0;

/// 풀린 실 자국이 뿌리를 타는 마디 수(바닥 → 무릎 높이 1.1 m의 셋째 마디까지 — Stage 7 QA 6단계 ⑤)와 뿌리 등에서 띄운 높이(m).
const KNOT_TRAIL_JOINTS: usize = 3;
const KNOT_TRAIL_UP: f32 = 0.15;

/// 다시 맺힌 매듭(0388 7절)의 매듭 사이 실(허리 높이 세 가닥 — 팽팽하면 밝고 곧게, 당기는 매듭의 실은 예고 동안 더 밝게, 끊긴
/// 매듭 쪽은 늘어져 바닥에 닿는다) · 꺾인 뿌리 · 풀린 뒤의 실 자국. 몸은 모델이다(0389 — 빈 자리 `empty_seat.glb` · 매듭 `knot.glb`,
/// `Renderer::enemy`가 다른 적처럼 그린다 — 닳음 · 끊김도 거기서). 바닥의 줄 · 예고 · 울타리 · 풀림은 `telegraph::knot`.
pub(super) fn knot_threads(w: &World, alpha: f32) {
    use crate::tuning::{KNOT_STRANDS, KNOT_UNRAVEL_TIME};
    const TAUT: Color = Color::new(0.94, 0.92, 0.86, 0.95);
    const SLACK: Color = Color::new(0.8, 0.78, 0.72, 0.6);
    let Some(s) = w.knot_seat() else {
        return;
    };
    let seat = &w.enemies[s];
    let gone = if seat.alive() {
        0.0
    } else {
        (seat.dead_t / KNOT_UNRAVEL_TIME).clamp(0.0, 1.0)
    };
    // 꺾임: 마른 뿌리는 늘 그 자리에(싸움 전에도 — 먼 예고). 풀린 뒤로는 실이 끊긴 매듭 자리에서 그 뿌리로 흘러가 뿌리를 타고 벽
    // 안으로 들어간 자국이 남는다(옅은 흰 실 세 가닥 — 풀림의 띠가 다 지나간 만큼 짙어진다). Stage 7 QA 6단계 ⑤: 뿌리 꼭대기(3.9 m)까지
    // 오르던 자국은 싸움 화면의 오른쪽 위 가장자리(빈 자리에서 y ≈ 40px · 남쪽에서는 화면 밖)에 걸렸다 — 뿌리의 아래 마디(벽에 들기
    // 전 `KNOT_TRAIL_JOINTS`)까지만, 뿌리 등에 붙여(`KNOT_TRAIL_UP`) 긋는다. 그 위는 뿌리 몸이 벽 안으로 데려간다.
    if let Some(root) = w.knot.drift {
        draw_bent_root(root);
        if gone > 0.0 {
            const LEFT: Color = Color::new(0.95, 0.93, 0.88, 0.5);
            let col = with_a(LEFT, LEFT.a * gone);
            let path = bent_root(root);
            for k in 0..KNOT_STRANDS as u8 {
                let Some(i) = w.knot_strand(k) else {
                    continue;
                };
                let p = w.enemies[i].pos + Vec3::Y * 0.06;
                line(p, path[0], col);
            }
            for side in [-0.18, 0.0, 0.18] {
                let o = vec3(side, KNOT_TRAIL_UP, 0.0);
                for ab in path[..KNOT_TRAIL_JOINTS].windows(2) {
                    line(ab[0] + o, ab[1] + o, col);
                }
            }
        }
    }
    let mut at: [Option<(Vec3, bool)>; KNOT_STRANDS] = [None; KNOT_STRANDS];
    for k in 0..KNOT_STRANDS as u8 {
        let Some(i) = w.knot_strand(k) else {
            continue;
        };
        let e = &w.enemies[i];
        at[k as usize] = Some((e.prev.lerp(e.pos, alpha), e.alive()));
    }
    // 매듭 사이의 실: 둘 다 서 있으면 팽팽하게(당기는 매듭의 실은 예고 동안 더 밝게), 한쪽이 끊겼으면 늘어진 두 토막.
    for a in 0..KNOT_STRANDS {
        for b in (a + 1)..KNOT_STRANDS {
            let (Some((pa, la)), Some((pb, lb))) = (at[a], at[b]) else {
                continue;
            };
            if la && lb {
                let tell = w
                    .knot
                    .pulls
                    .iter()
                    .filter(|p| p.from as usize == a || p.from as usize == b)
                    .map(|p| p.t / crate::tuning::KNOT_PULL_TELE)
                    .fold(0.0f32, f32::max);
                let col = with_a(TAUT, (0.6 + 0.4 * tell).min(1.0));
                for h in [1.0, 1.2, 1.4] {
                    let up = Vec3::Y * h;
                    line(pa + up, pb + up, col);
                }
            } else if gone <= 0.0 {
                let mid = (pa + pb) * 0.5;
                for (p, live) in [(pa, la), (pb, lb)] {
                    let top = Vec3::Y * if live { 1.2 } else { 0.25 };
                    line(p + top, mid + Vec3::Y * 0.05, SLACK);
                }
            }
        }
    }
}
