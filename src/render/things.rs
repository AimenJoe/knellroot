//! 받은 메시로 지은 소품(0394 — `tools/art/blender/mesh_props.py`): 레일 수레 · 우물의 테 · 수액 기둥 · 수문 손잡이 · 모인 실의 매듭 ·
//! 지름길을 막은 흙. 배우와 같은 묶음에 그려 빛 · 외곽선 · 그림자를 같이 받는다. 월드를 읽기만 한다.
use super::*;
use crate::det::Det;
use crate::world::cart::Cart;

/// 수레 바퀴의 반지름(m — `rail_cart.glb`의 바퀴): 간 길만큼 굴린다.
const CART_WHEEL_R: f32 = 0.32;
/// 뒤집힌 수레를 바닥에 얹는 높이(몸 반폭의 몫 — 0347).
const CART_LIE: f32 = 0.9;
/// 열린 수문의 가로대: 물빛(빛깔 말고 꼴로도 — 이만큼 내려간다).
const BAR_OPEN: Color = Color::new(0.4, 0.66, 2.4, 1.0);
const BAR_DROP: f32 = 0.35;
/// 수액 기둥이 박힌 턱에서 밀려 기우는 폭 · 떠는 폭(m, 꼭대기).
const SAP_LEAN: f32 = 0.25;
const SAP_SHUDDER: f32 = 0.05;
/// 실벽 한 단의 크기(m — `thread_wall.glb`의 폭 · 높이 · 두께)와, 단과 단이 겹치는 높이.
const ROPES: Vec3 = vec3(4.0, 4.5, 2.0);
const ROPES_LAP: f32 = 0.5;
/// 닳은 매듭이 작아지는 몫.
const KNOT_WORN: f32 = 0.5;
/// 막힌 흙 한 무더기가 덮는 폭(m — `dirt_fall.glb`)과, 다음 무더기까지의 몫(서로 겹쳐 틈이 없다).
const DIRT_W: f32 = 4.4;
const DIRT_STEP: f32 = 0.62;
/// 시야 밖을 건너뛰는 구의 반지름(m — 가장 큰 소품과 그 그림자).
const CULL_R: f32 = 5.0;

/// 소품을 그리는 꼴: 얹는 빛깔 · 스스로 빛나는 부위의 밝기 · 감출 부위 · 제 축으로 돌릴 부위.
struct Look<'a> {
    tint: Color,
    glow: f32,
    hide: &'a [&'a str],
    turn: &'a [(&'a str, Quat)],
}

/// 모델 그대로.
const PLAIN: Look<'static> = Look {
    tint: WHITE,
    glow: 1.0,
    hide: &[],
    turn: &[],
};

impl Renderer {
    /// 소품 하나를 `inst`에.
    fn thing(&mut self, name: &'static str, inst: Mat4, look: &Look, lights: &[Light]) {
        if !self.frustum.sphere(inst.transform_point3(Vec3::Y), CULL_R) {
            return;
        }
        let Some(e) = self.lib.get(name) else {
            return;
        };
        let node = |n: &str, q: Quat, s: Vec3| e.model.node(n).map(|i| (i, q, s));
        let extra: Vec<(usize, Quat, Vec3)> = look
            .hide
            .iter()
            .filter_map(|n| node(n, Quat::IDENTITY, Vec3::ZERO))
            .chain(look.turn.iter().filter_map(|(n, q)| node(n, *q, Vec3::ONE)))
            .collect();
        e.model.pose_with(None, 0.0, &extra, &mut self.pose);
        self.batch
            .model(e, &self.pose, inst, look.tint, lights, look.glow);
    }

    /// 월드가 든 소품 모두.
    pub(super) fn things(
        &mut self,
        w: &World,
        run: Option<&StageRun>,
        alpha: f32,
        lights: &[Light],
    ) {
        for c in &w.carts {
            self.cart(c, w, alpha, lights);
        }
        if let Some(at) = w.well {
            self.thing("well_ring", Mat4::from_translation(at), &PLAIN, lights);
        }
        self.sluice_handles(w, lights);
        self.sap_pillars(w, lights);
        self.thread_walls(w, lights);
        self.seam_knots(w, lights);
        if let Some(b) = run.filter(|r| !r.tunnel_open).and_then(|r| r.tunnel) {
            self.fallen_dirt(b, lights);
        }
    }

    /// 레일 수레(0208 · 0347): 녹슨 짐칸 + 바퀴 넷 + 짐(돌). 땅 높이를 따르고, 간 길만큼 바퀴가 구른다. 짐은 빈 수레만 — 누가 탔던
    /// 수레에는 없다. 뒤집힌 수레는 레일 축으로 굴러 옆으로 눕는다.
    fn cart(&mut self, c: &Cart, w: &World, alpha: f32, lights: &[Light]) {
        let k = c.prev + (c.at - c.prev) * alpha;
        let mut p = c.pos_at(k);
        p.y = w.ground.as_ref().map_or(p.y, |g| g.height(p));
        let run = c.b - c.a;
        let along = run.normalize_or_zero();
        let mut inst = Mat4::from_translation(p);
        if c.tipped() {
            let lift = crate::tuning::CART_BODY_W * CART_LIE;
            let roll = Quat::from_axis_angle(along, -c.tip * std::f32::consts::FRAC_PI_2);
            inst *= Mat4::from_translation(Vec3::Y * lift) * Mat4::from_quat(roll);
        }
        // 모델의 긴 쪽(+X)을 레일의 a → b로.
        inst *= Mat4::from_rotation_y((-along.z).atan2_d(along.x));
        let spin = Quat::from_rotation_z(-(k * run.length() / CART_WHEEL_R));
        let hide: &[&str] = if c.seat { &["load_geo"] } else { &[] };
        let wheels = [("axle_f", spin), ("axle_b", spin)];
        let look = Look {
            hide,
            turn: &wheels,
            ..PLAIN
        };
        self.thing("rail_cart", inst, &look, lights);
    }

    /// 수문 손잡이(0390): 기둥은 그대로, 가로대만 상태를 말한다 — 곁에 서면 밝게, 열리면 물빛으로 내려앉는다. 가로대는 스스로
    /// 빛나는 부위(`glow_bar`)다: 우물지기와 싸우는 동안 어두운 터의 14 m 밖에서도 어디 있는지 보여야 한다.
    fn sluice_handles(&mut self, w: &World, lights: &[Light]) {
        let near = w.sluices.near(w.player.pos);
        let still = Look {
            hide: &["glow_bar"],
            ..PLAIN
        };
        for (i, s) in w.sluices.list.iter().enumerate() {
            let (bar, glow, drop) = if w.sluices.open == Some(i) {
                (BAR_OPEN, 0.85, BAR_DROP)
            } else if near == Some(i) {
                (WHITE, 1.25, 0.0)
            } else {
                (WHITE, 0.62, 0.0)
            };
            let bar = Look {
                tint: bar,
                glow,
                hide: &["post_geo"],
                ..PLAIN
            };
            for p in &s.posts {
                let post = Mat4::from_translation(*p);
                let low = Mat4::from_translation(*p - Vec3::Y * drop);
                self.thing("sluice_handle", post, &still, lights);
                self.thing("sluice_handle", low, &bar, lights);
            }
        }
    }

    /// 마른 뿌리 기둥(0390 7절): 선 기둥(턱이 박히면 먼 쪽으로 기울어 떤다) · 부서진 밑동과 남은 토막 · 턱에 문 토막.
    fn sap_pillars(&mut self, w: &World, lights: &[Light]) {
        let stuck = sap::stuck(w);
        for (k, p) in w.sap_pillars.iter().enumerate() {
            // 기둥마다 돌려 세워 같은 것이 나란하지 않게.
            let seed = k as f32 * 1.7;
            let at = Mat4::from_translation(p.at);
            let turn = Mat4::from_rotation_y(seed);
            if p.up {
                let lean = stuck
                    .filter(|s| s.0 == k)
                    .map_or(Quat::IDENTITY, |(_, from)| {
                        let away = vec3(p.at.x - from.x, 0.0, p.at.z - from.z).normalize_or_zero();
                        let push = SAP_LEAN + SAP_SHUDDER * (w.time * 40.0).sin_d();
                        let top = Vec3::Y * crate::tuning::SAP_PILLAR_H + away * push;
                        Quat::from_rotation_arc(Vec3::Y, top.normalize())
                    });
                let inst = at * Mat4::from_quat(lean) * turn;
                self.thing("sap_pillar", inst, &PLAIN, lights);
                continue;
            }
            self.thing("sap_stump", at * turn, &PLAIN, lights);
            for c in 0..p.chunks {
                let c = sap::chunk_at(p.at, k, c);
                let inst = Mat4::from_translation(c) * Mat4::from_rotation_y(c.x * 2.3 + c.z);
                self.thing("sap_chunk", inst, &PLAIN, lights);
            }
        }
        for (at, facing) in sap::held(w) {
            // 긴 쪽이 턱을 가로지르게 문다.
            let inst = Mat4::from_translation(at) * Mat4::from_rotation_y(facing);
            self.thing("sap_chunk", inst, &PLAIN, lights);
        }
    }

    /// 서 있는 실벽(0388): 굵은 줄을 묶은 폭을 두 단으로 쌓는다 — 틈으로 보이는 속은 `props::seam_walls`의 상자가 메운다.
    fn thread_walls(&mut self, w: &World, lights: &[Light]) {
        use crate::world::seam::WallState;
        for wall in w
            .seam
            .walls
            .iter()
            .filter(|w| w.state == WallState::Standing)
        {
            let (c, s) = (wall.body.center(), wall.body.size());
            let along_x = s.x >= s.z;
            let (long, thick) = if along_x { (s.x, s.z) } else { (s.z, s.x) };
            let yaw = if along_x {
                0.0
            } else {
                std::f32::consts::FRAC_PI_2
            };
            let n = (s.y / ROPES.y).round().max(1.0) as usize;
            let tall = (s.y + ROPES_LAP * (n - 1) as f32) / n as f32;
            for i in 0..n {
                let at = vec3(c.x, wall.body.min.y + (tall - ROPES_LAP) * i as f32, c.z);
                // 단마다 뒤집어 같은 무늬가 되풀이되지 않게.
                let flip = (i % 2) as f32 * std::f32::consts::PI;
                let inst = Mat4::from_translation(at)
                    * Mat4::from_rotation_y(yaw + flip)
                    * Mat4::from_scale(vec3(long, tall, thick) / ROPES);
                self.thing("thread_wall", inst, &PLAIN, lights);
            }
        }
    }

    /// 모인 실의 매듭(0388): 실벽의 발치와 다리의 끝 — 닳은 만큼 작아진다.
    fn seam_knots(&mut self, w: &World, lights: &[Light]) {
        for (n, (at, worn)) in seam_knots(w).into_iter().enumerate() {
            let inst = Mat4::from_translation(at)
                * Mat4::from_rotation_y(n as f32 * 2.1)
                * Mat4::from_scale(Vec3::splat(1.0 - KNOT_WORN * worn));
            self.thing("seam_knot", inst, &PLAIN, lights);
        }
    }

    /// 굴벌레가 판 지름길(0386 9절 5)을 막은 흙: 막는 상자의 긴 쪽을 따라 겹쳐 쌓인 무더기.
    fn fallen_dirt(&mut self, b: Aabb, lights: &[Light]) {
        let (c, s) = (b.center(), b.size());
        let along_x = s.x >= s.z;
        let (long, wide) = if along_x { (s.x, s.z) } else { (s.z, s.x) };
        let k = wide * 1.08 / DIRT_W;
        let n = (long / (DIRT_W * k * DIRT_STEP)).ceil().max(1.0) as usize;
        for i in 0..n {
            let f = (i as f32 + 0.5) / n as f32 - 0.5;
            let o = if along_x { Vec3::X } else { Vec3::Z } * (f * long);
            let inst = Mat4::from_translation(vec3(c.x, b.min.y, c.z) + o)
                * Mat4::from_rotation_y(i as f32 * std::f32::consts::FRAC_PI_2)
                * Mat4::from_scale(vec3(k, 1.0, k));
            self.thing("dirt_fall", inst, &PLAIN, lights);
        }
    }
}

/// 보이는 매듭(자리 · 닳은 몫): 선 실벽의 것과 누운 다리의 것.
fn seam_knots(w: &World) -> Vec<(Vec3, f32)> {
    use crate::world::seam::{BridgeState, WallState};
    let s = &w.seam;
    let walls = s
        .walls
        .iter()
        .filter(|w| w.state == WallState::Standing)
        .flat_map(|w| w.knots.iter());
    let bridges = s
        .bridges
        .iter()
        .filter(|b| b.state == BridgeState::Lying)
        .map(|b| &b.spots[b.at].knot);
    walls.chain(bridges).map(|k| (k.at, k.worn())).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 쉬는 자세의 상자(작은 끝 · 큰 끝).
    fn bounds(name: &str) -> (Vec3, Vec3) {
        let m = crate::model::Model::from_bytes(crate::models::bytes(name).unwrap()).unwrap();
        let mut pose = Vec::new();
        m.pose(None, 0.0, &mut pose);
        let mut b = (Vec3::MAX, Vec3::MIN);
        for (n, node) in m.nodes.iter().enumerate() {
            for p in node.mesh.iter().flat_map(|&i| &m.meshes[i].pos) {
                let p = pose[n].transform_point3(*p);
                b = (b.0.min(p), b.1.max(p));
            }
        }
        b
    }

    /// 0394: 보이는 몸이 막는 크기와 맞는다 — 받은 메시의 비례가 아니라 부딪힘의 치수가 먼저다(다르면 허공에 막히거나 몸이 파묻힌다).
    #[test]
    fn things_are_as_big_as_what_they_block() {
        use crate::tuning::{CART_BODY_W, CART_HALF_L, SAP_PILLAR_H, SAP_PILLAR_R, WELL_R};
        let near = |name: &str, what: &str, seen: f32, want: f32, slack: f32| {
            assert!(
                (seen - want).abs() <= slack,
                "{name} {what}: {seen} vs {want}"
            );
        };
        let (lo, hi) = bounds("rail_cart");
        near("rail_cart", "length", hi.x - lo.x, CART_HALF_L * 2.0, 0.4);
        near("rail_cart", "width", hi.z - lo.z, CART_BODY_W * 2.0, 0.4);
        near("rail_cart", "foot", lo.y, 0.0, 0.06);
        let (lo, hi) = bounds("well_ring");
        near("well_ring", "radius", (hi.x - lo.x) * 0.5, WELL_R, 0.1);
        let (lo, hi) = bounds("sap_pillar");
        near("sap_pillar", "height", hi.y - lo.y, SAP_PILLAR_H, 0.05);
        assert!(
            hi.x - lo.x < SAP_PILLAR_R * 2.0 + 0.8,
            "발이 너무 멀리 나온다"
        );
        let (lo, hi) = bounds("thread_wall");
        assert!(
            (hi - lo - ROPES).abs().max_element() < 0.05,
            "{:?}",
            hi - lo
        );
        let (lo, hi) = bounds("dirt_fall");
        near("dirt_fall", "width", hi.x - lo.x, DIRT_W, 0.05);
    }

    /// 수레의 바퀴는 땅에 닿아 구른다: 축의 높이가 굴리는 반지름과 같다.
    #[test]
    fn cart_wheels_roll_on_the_rail() {
        let m =
            crate::model::Model::from_bytes(crate::models::bytes("rail_cart").unwrap()).unwrap();
        let mut pose = Vec::new();
        m.pose(None, 0.0, &mut pose);
        for n in ["axle_f", "axle_b"] {
            let at = pose[m.node(n).unwrap()].transform_point3(Vec3::ZERO);
            assert!((at.y - CART_WHEEL_R).abs() < 0.04, "{n} {at}");
        }
    }

    /// 실벽 · 막힌 흙이 실제 지역에서 그 자리를 다 덮는다(폭 4 m — 모델을 크게 늘이지 않는다: 외곽선이 같이 굵어진다).
    #[test]
    fn walls_and_dirt_are_drawn_near_their_own_size() {
        let mut walls = 0;
        for def in crate::stage::STAGES {
            let (run, w) = StageRun::start(def);
            for l in &w.seam.walls {
                let s = l.body.size();
                let (long, thick) = (s.x.max(s.z), s.x.min(s.z));
                assert!((long / ROPES.x - 1.0).abs() < 0.3 && (thick / ROPES.z - 1.0).abs() < 0.3);
                walls += 1;
            }
            if let Some(b) = run.tunnel {
                let s = b.size();
                assert!((s.x.min(s.z) / DIRT_W - 1.0).abs() < 0.3);
            }
        }
        assert!(walls > 0);
    }
}
