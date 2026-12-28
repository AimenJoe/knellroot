//! 배우: 적·방랑자·던진 무기 — 상태 → 동작 이름과 시각, 준비 동작의 몸 신호, 휘청 기울기, 모델이 없을 때의 상자 배우.
use super::*;
use crate::det::Det;

/// 줄 매달이가 친 뒤의 쉼(`t` / `dur`초)에서 줄을 타고 올라간 정도(0 = 땅, 1 = 매달린 높이): 끝 `HANG_CLIMB`초 동안만 부드럽게.
pub(super) fn hang_climb(t: f32, dur: f32) -> f32 {
    let climb = crate::tuning::HANG_CLIMB.min(dur).max(1e-3);
    let k = ((t - (dur - climb)) / climb).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// 설정 0은 평소 색, 100은 기존 피격 색을 그대로 쓴다. 공격 예고의 색은 이 길을 거치지 않는다.
fn hit_tint(base: Color, bright: Color, hit: bool, intensity: f32) -> Color {
    if !hit || intensity <= 0.0 {
        return base;
    }
    if intensity >= 1.0 {
        return bright;
    }
    let mix = |lo, hi| lo + (hi - lo) * intensity;
    Color::new(
        mix(base.r, bright.r),
        mix(base.g, bright.g),
        mix(base.b, bright.b),
        mix(base.a, bright.a),
    )
}

#[test]
fn hit_flash_is_visual_only_and_keeps_both_endpoints() {
    let base = Color::new(0.3, 0.4, 0.5, 0.75);
    let bright = Color::new(1.8, 1.8, 1.8, 0.75);
    assert_eq!(hit_tint(base, bright, true, 0.0), base);
    assert_eq!(hit_tint(base, bright, true, 1.0), bright);
    assert_eq!(hit_tint(base, bright, false, 1.0), base);
    let half = hit_tint(base, bright, true, 0.5);
    assert!(half.r > base.r && half.r < bright.r);
    assert_eq!(half.a, base.a);
}

impl Renderer {
    pub(super) fn enemy(
        &mut self,
        en: &Enemy,
        w: &World,
        alpha: f32,
        stage: Option<&StageRun>,
        lights: &[Light],
        fall: f32,
    ) {
        let mut p = en.prev.lerp(en.pos, alpha);
        // 수레에 탄 것(0347)은 수레 바닥에 선다 — 다리는 짐칸에 가린다.
        if en.riding {
            p.y += crate::tuning::CART_SEAT;
        }
        // 줄 매달이(0384): 매달린 동안은 천장 가까이(`HANG_HIGH`) 떠 있고, 잡으러 내려오는 예고 동안 줄을 타고 내려온다 — 줄은
        // 머리 위로 곧게(꼰 삼베 줄, 0400). 줄이 끊긴 뒤는 땅의 몸.
        if en.rope && fall == 0.0 {
            let up = match en.state {
                EState::Tele { t } => 1.0 - (t / en.tele_dur().max(1e-3)).clamp(0.0, 1.0),
                // 치고 난 뒤(`Recover`)는 줄을 타고 다시 올라간다 — 쫓기로 바뀌는 틱에 2.6 m를 한 번에 뛰어올라 순간이동처럼
                // 보였다(14차 QA). 다만 쉼의 끝 `HANG_CLIMB`초만: 쉼은 받아칠 틈이라 그동안은 땅에 선다(15차 QA, `hang_climb`).
                EState::Recover { t } => hang_climb(t, en.recover_dur()),
                _ if en.hung() => 1.0,
                _ => 0.0,
            };
            p.y += crate::tuning::HANG_HIGH * up;
            let top = en.pos.y + crate::tuning::HANG_HIGH + en.height + 1.5;
            let foot = p.y + en.height;
            if top > foot {
                hemp(vec3(p.x, foot, p.z), top - foot, 0.045, lights, false);
            }
        }
        // 뿌리 손(0386): 받아쳐 땅속에 든 동안(`buried`)은 몸이 바닥 아래로 — 들어갈 때 · 나올 때 끝 `HAND_DIG_S`초만 움직여 보인다.
        if en.buried() && fall == 0.0 {
            let gone = crate::tuning::HAND_SUNK - en.sink;
            let k = (gone.min(en.sink) / HAND_DIG_S).clamp(0.0, 1.0);
            p.y -= (en.height + 0.2) * k;
        }
        // 실 거미(0388 6절): 서 있는 벽의 낯이면 그 높이에, 실을 타고 오르내리는 동안은 머리 위(`SPIDER_RISE`)로 — 오르내리는 동안
        // 머리 위에서 몸까지 실 한 가닥. 다 올라갔으면(사라졌다) 그리지 않는다. Stage 7 QA 6단계: 몸은 벽의 낯에 배를 대고 붙고, 오를
        // 때는 머리를 위로 세운다(`spider_turn`). 실은 굵고 밝게(`SPIDER_THREAD_W` — 1px 실은 경고로 읽히지 않았다), 몸 앞에서.
        let mut turn = None;
        if let Some(pc) = en.perch.filter(|_| fall == 0.0 && en.alive()) {
            if pc.gone() {
                return;
            }
            let k = pc.up * pc.up * (3.0 - 2.0 * pc.up);
            // 물 나르는 작은 것(0390 6절): 바닥의 틈으로 가라앉는다. 나와 있는 동안 머리에 물방울을 인다.
            let dips = matches!(pc.on, crate::enemy::Strand::Channel(_));
            if dips {
                p.y -= en.height * 1.3 * k;
                let bob = (w.time * 5.0 + en.pos.x).sin_d() * 0.02;
                let at = p + Vec3::Y * (en.height + BEARER_DROP * 0.4 + bob);
                shaded_box(at, Vec3::splat(BEARER_DROP), BEARER_WATER, 0.8);
            } else {
                p.y += pc.lift + crate::tuning::SPIDER_RISE * k;
            }
            let (rot, out) = spider_turn(&pc, w, p, en.facing, en.facing_dir(), self.eye);
            turn = if dips { None } else { rot };
            if pc.up > 0.0 && !dips {
                let top = en.pos.y + pc.lift + crate::tuning::SPIDER_RISE + 1.0;
                let at = p + out * SPIDER_THREAD_OUT;
                let foot = p.y + SPIDER_THREAD_FOOT;
                if top > foot {
                    draw_cube(
                        vec3(at.x, (top + foot) * 0.5, at.z),
                        vec3(SPIDER_THREAD_W, top - foot, SPIDER_THREAD_W),
                        None,
                        SPIDER_THREAD_INK,
                    );
                }
            }
        }
        // 엮인 잔재(0386): 엮인 동안 양끝에서 가운데로 뿌리 끈(회색 박스 — 허리 높이의 옅은 보라 줄 세 가닥, 빨강 없음).
        if let Some(b) = en.bond.filter(|b| !b.leads() && en.alive()) {
            if let Some(lead) = w.enemies.get(b.lead).filter(|l| l.alive()) {
                let q = lead.prev.lerp(lead.pos, alpha);
                let ink = Color::new(0.74, 0.64, 0.86, 1.0);
                for k in 0..3 {
                    let up = Vec3::Y * (en.height * 0.55 + k as f32 * 0.04);
                    line(p + up, q + up, ink);
                }
            }
        }
        // 실 감긴 잔재(0388 6절, 회색 박스): 머리 위 높은 데서 내려온 가는 흰 실 한 가닥(바닥의 매듭 · 끄는 실은
        // `telegraph::tethers`). 모으는 것: 모으는 동안 쓰러진 것의 자리에서 허리로 감겨 오는 옅은 회색 실 세 가닥.
        if en.strung() && en.alive() {
            let foot = p.y + en.height;
            let top = foot + STRUNG_THREAD_UP;
            draw_cube(
                vec3(p.x, (top + foot) * 0.5, p.z),
                vec3(0.03, top - foot, 0.03),
                None,
                Color::new(0.9, 0.88, 0.84, 0.9),
            );
        }
        // 모으는 실(Stage 7 QA 4): 쓰러진 것의 자리에서 허리로 오던 회색 실은 몸에 가렸다 — 모으는 자리의 테 둘레 세 곳에서
        // 머리 위로 모여드는 밝은 실빛 두 겹 가닥(몸 바깥으로 비껴 지나 보인다).
        if let Some(g) = en.gather.filter(|_| en.alive()) {
            if let Some(c) = w.enemies.get(g.corpse) {
                let ink = Color::new(0.96, 0.95, 0.9, 0.5 + 0.5 * g.share());
                let crown = p + Vec3::Y * (en.height + 0.4);
                for k in 0..3 {
                    let (s, co) = (k as f32 * 120.0 + 30.0).to_radians().sin_cos_d();
                    let foot = c.pos + vec3(co, 0.0, s) * (crate::tuning::GATHER_NEAR * 0.9);
                    let beside = vec3(-s, 0.0, co) * 0.05;
                    for o in [-beside, beside] {
                        line(foot + o + Vec3::Y * 0.05, crown + o, ink);
                    }
                }
            }
        }
        // 줄을 쥔 몸(0384 7절): 천장에서 늘어진 굵은 종줄(꼰 삼베 줄, 0400 — 위로 갈수록 어둠에 든다). 쥔 동안은 줄이 두 손(0385 `ropeholder.glb` —
        // 가슴 앞의 두 벙어리장갑)을 지난다: 기둥이 처음 선 자리에 있으면 그 자리에 선 몸의 머리 꼭대기를 뚫고 들어가 손에 쥔 줄로
        // 읽히지 않았다(14차 QA). 줄을 놓고 돌진한 동안 · 쓰러진 뒤는 처음 선 자리에 늘어져 있다.
        if en.def().behavior == crate::species::Behavior::Ropeholder {
            let a = en.anchor;
            let held = en.alive() && !en.regrip;
            let at = if held {
                let hand = p + en.facing_dir() * ROPE_HAND_AHEAD;
                vec3(hand.x, a.y, hand.z)
            } else {
                a
            };
            let top = a.y + ROPE_TOP;
            hemp(vec3(at.x, a.y, at.z), top - a.y, 0.13, lights, true);
        }
        let mut tilt = Quat::IDENTITY;
        let mut squash = 1.0;
        // 몸이 보는 쪽: 쥔 것(0387 — 바닥에서 솟은 손)은 돌지 않는다 — 손가락이 늘 제 마디(`GRASP_FINGER_BEARINGS`)를 쥐고 있게 같은
        // 쪽으로 그린다(손목이 남쪽).
        // 빈 자리(0389 `empty_seat.glb`)도 돌지 않는다 — 등받이가 늘 북쪽(깊은 쪽).
        // 놓지 못한 실(0392 5절 · 몸 0393 `holdfast.glb`)도 돌지 않는다 — 몸은 뿌리의 서쪽, 얼굴은 남쪽. 그 마디(`holdfast_knot.glb`)는
        // 가닥을 내밀 때 방랑자 쪽으로 돌지만(`Enemy::pull`) 몸은 늘 뿌리를 등진다 — 뒤 손가락(`finger_0`)이 뿌리 쪽, 바닥을 짚은
        // 손가락이 미끄러지지 않게.
        let knot_out = en
            .grip_knot()
            .then(|| w.hold_root())
            .flatten()
            .map(|r| knot_facing(en.pos - w.enemies[r].pos));
        let fixed = en.grasps() || en.seat() || en.taproot();
        let yaw = match knot_out {
            Some(dir) => dir.x.atan2_d(dir.z),
            None if fixed => 0.0,
            None => en.facing,
        };
        let face = match knot_out {
            Some(dir) => dir,
            None if fixed => Vec3::Z,
            None => en.facing_dir(),
        };
        // 맞은 순간(2026-11-06, KB 사쿠라이): 세상이 멈춘 동안 맞은 축으로 떨고, 몸이 맞은 쪽으로 젖었다 돌아온다.
        let struck = (en.hurt / 0.15).clamp(0.0, 1.0);
        if struck > 0.0 && en.sway.length() > 1e-4 {
            if w.hitstop > 0.0 {
                // 벽시계로 떤다 — 월드가 멈춰도 움직이는 그림이다(0292 `clock_motion`).
                self.clock_motion = true;
                let shake =
                    (get_time() as f32 * 90.0).sin_d() * crate::tuning::HIT_TREMBLE * struck;
                p += en.sway.normalize() * shake;
            }
            if !matches!(en.state, EState::Stagger { .. }) {
                let v = en.sway * 0.6 * struck;
                tilt = Quat::from_axis_angle(Vec3::Y.cross(v).normalize(), v.length());
                squash = 1.0 - 0.12 * struck;
            }
        }
        if let EState::Stagger { t: e, dur } = en.state {
            let left = ((dur - e) / 0.25).clamp(0.0, 1.0);
            let v = lean(en.sway, en.sway_t, w.time, left);
            if v.length() > 1e-4 {
                tilt = Quat::from_axis_angle(Vec3::Y.cross(v).normalize(), v.length());
            }
            // 움찔: 처음 순간 눌렸다 펴진다.
            squash = 1.0 - 0.2 * en.sway.length() * (-12.0 * en.sway_t).exp_d();
        }
        // 수액 찾는 사슴벌레(0390 7절): 받아치면 배를 드러내고 뒤집힌다.
        let mut flip = 0.0;
        if let (true, EState::Stagger { t, dur }) = (en.flipped(), en.state) {
            let k = (t / BEETLE_ROLL_S)
                .min((dur - t) / BEETLE_ROLL_S)
                .clamp(0.0, 1.0);
            tilt = Quat::from_axis_angle(face, k * std::f32::consts::PI);
            flip = k * en.height * 0.8;
        }
        // 죽음: 뒤로 넘어지며 가라앉는다. 놓인 빈 손(0387)은 넘어지지 않는다 — 제 동작(`release`)으로 바닥에 눕는다.
        if fall > 0.0 && !en.released() {
            let back = -face;
            tilt = Quat::from_axis_angle(Vec3::Y.cross(back).normalize(), fall.min(0.5) * 2.6);
        }
        let mut sink = Vec3::Y * (flip - 0.6 * (fall - 0.5).max(0.0) * 2.0);
        // 고인 물의 뱀장어(0353): 머리를 내민 첫 `EEL_EMERGE`초 동안 물 밑에서 솟고, 쉼 · 휘청의 끝 `EEL_SINK`초 동안 다시 잠긴다
        // (그 뒤는 그리지 않는다 — `Enemy::unseen`). 몸이 갑자기 나타나고 사라지지 않게.
        // 뿌리 뜯는 굴벌레(0386 9절 5 · 몸 0387 `borer.glb`)도 같은 틀 — 굴에서 솟구친 첫 `EEL_EMERGE`초 동안 바닥 밑에서 솟는다(원점이
        // 바닥이라 선 앞몸이 굴에서 나온다, 그동안 솟구침의 `attack`이 곧추 선 자세를 튼다). 땅 위에서는 잠기지 않는다 — 굴에 들면 그
        // 틱부터 그리지 않는다.
        if (en.swims() || en.bores()) && fall == 0.0 {
            let left = match en.state {
                _ if en.bores() => f32::MAX,
                EState::Recover { t } => en.recover_dur() - t,
                EState::Stagger { t, dur } => dur - t,
                EState::Dormant
                | EState::Idle
                | EState::Return
                | EState::Chase
                | EState::Tele { .. }
                | EState::Swing { .. }
                | EState::Charge { .. }
                | EState::Wave { .. }
                | EState::Rise { .. }
                | EState::Dead => f32::MAX,
            };
            let up = (en.aired / EEL_EMERGE).clamp(0.0, 1.0);
            let down = (1.0 - left / EEL_SINK).clamp(0.0, 1.0);
            // 엎드렸다 일어서는 동안은 모델의 `wake`가 솟는다 — 여기서는 밀지 않는다.
            let under = if en.state == EState::Dormant {
                0.0
            } else {
                ((1.0 - up) * (1.0 - up)).max(down * down)
            };
            sink -= Vec3::Y * (EEL_DEPTH * under);
        }
        // 끌린 자국: 미끄러지는 동안 발 뒤에 흙.
        let speed = en.knock.length();
        if speed > 1.5 && fall == 0.0 {
            let back = -en.knock / speed;
            for i in 1..=3 {
                let k = i as f32;
                draw_cube(
                    p + back * (0.22 * k) + Vec3::Y * 0.03,
                    vec3(0.22, 0.05, 0.22) * (1.0 - 0.2 * k),
                    None,
                    Color::new(0.45, 0.4, 0.33, 0.8 - 0.2 * k),
                );
            }
        }
        let flash = en.hurt > 0.0;
        // 다시 맺힌 매듭(0388 7절 · 몸 0389): 빈 자리는 제 돌 몸(`empty_seat`), 매듭 셋은 종의 몸(`knot`). 서 있는 매듭은 남은 체력만큼
        // 줄어든다(회색 상자의 세 겹 혹과 같은 뜻 — `KNOT_WORN_MIN`), 끊긴 매듭은 제 동작 `cut`으로 바닥에 퍼진 뭉치로 남고(쓰러져
        // 가라앉지 않는다 — `mod.rs`가 넘어짐을 0으로), 빈 자리의 실이 다 풀리면 그 뭉치가 실이 흘러간 만큼 옅게 줄어든다.
        // 놓지 못한 실(0393)의 마디도 종의 몸이 아니라 제 몸(`holdfast_knot`)이다.
        let model = if en.seat() {
            "empty_seat"
        } else if en.grip_knot() {
            HOLD_KNOT_MODEL
        } else {
            en.def().model
        };
        let knot_scale = if en.knots() && !en.seat() {
            knot_scale(en, w)
        } else {
            1.0
        };
        // 문지기가 깨어나는 동안 눈·핵이 밝아진다.
        let mut glow = match (en.state, stage) {
            // 엎드린 필드 보스(0270 D)의 눈·핵은 일어선 만큼.
            (EState::Dormant, _) if en.field => 0.15 + 0.85 * en.stand,
            (EState::Dormant, Some(run)) => 0.15 + 0.85 * run.wake_progress(),
            // 제자리로 돌아가는 적(0338): 눈·핵이 사그라든다 — 싸움 밖이라 맞지 않는다는 것을 몸으로.
            _ if en.retreating() => 0.3,
            // 끊긴 매듭 · 다 풀린 빈 자리(0389)의 호박빛은 꺼진다.
            _ if en.knots() && !en.alive() => 0.0,
            // 놓인 실(0393)의 호박빛은 사그라들되 꺼지지 않는다 — 쓰러진 것이 아니라 쉬는 것이다.
            _ if en.taproot() && !en.alive() => HOLD_REST_GLOW,
            _ if en.roused => 1.0,
            _ => 0.85,
        };
        // 준비 동작(0073): 예고 동안 눈·핵이 차오르고, 정점에서 버티는 동안 힘을 주어 떨고, 닿는 순간 한 번 번쩍인다.
        if let EState::Tele { t } = en.state {
            let k = (t / en.tele_dur().max(1e-3)).clamp(0.0, 1.0);
            glow += WINDUP_GLOW * k;
            // 빠른 박자(0289 4 — `BeatCue::Quick`): 들기 시작하는 순간 눈 · 핵이 한 번 번쩍인다(바닥 예고를 끈 사람에게도 — 늦은
            // 박자는 아래의 더 젖히고 떠는 버팀이 말한다).
            if en.beat_cue() == Some(crate::enemy::BeatCue::Quick) {
                glow += WINDUP_GLINT_GAIN * (1.0 - t / QUICK_GLINT).max(0.0);
            }
        }
        // 들어 올리는 동안 몸이 늘어나며(부피 그대로 — KB believable-cute-character-motion) 뒤로 젖고, 내리칠 때 바로 돌아온다.
        let mut stretch = 1.0;
        // 지연 공격(0128): 들어 올림은 같은 빠르기(`lift_dur`), 정점에서 더 젖히고 더 떨며 버틴다 — 늦게 친다는 것이 몸에 보이게.
        let delayed = matches!(en.rhythm.tempo, crate::enemy::Tempo::Delayed(_));
        if let EState::Tele { t } = en.state {
            let dur = en.tele_dur().max(1e-3);
            let lift = en.lift_dur().max(1e-3);
            let snap = WINDUP_SNAP.min(dur * 0.25);
            let u = if t < dur - snap {
                let r = (t / (lift * WINDUP_REACH)).min(1.0);
                let held = if delayed {
                    1.0 + (DELAY_LEAN - 1.0) * ((t - lift * WINDUP_REACH) / 0.2).clamp(0.0, 1.0)
                } else {
                    1.0
                };
                (1.0 - (1.0 - r) * (1.0 - r)) * held
            } else {
                1.0 - (t - (dur - snap)) / snap
            };
            stretch = 1.0 + WINDUP_STRETCH * u;
            if tilt == Quat::IDENTITY {
                let back = -face;
                tilt = Quat::from_axis_angle(Vec3::Y.cross(back).normalize(), WINDUP_LEAN * u);
            }
        }
        if let Some(h) = windup_hold(en) {
            let tremble = WINDUP_TREMBLE * if delayed { DELAY_TREMBLE } else { 1.0 };
            self.clock_motion = true;
            let shake = (get_time() as f32 * 70.0).sin_d() * tremble;
            p += vec3(en.facing.cos_d(), 0.0, -en.facing.sin_d()) * shake;
            // 번쩍임은 눈·핵만(몸 전체가 밝아지면 맞았을 때의 흰 번쩍임과 헷갈린다).
            glow += WINDUP_GLINT_GAIN * (1.0 - h / WINDUP_GLINT).max(0.0);
        }
        // 2단계 전환(0133): 무릎 꿇은 동안 핵·눈이 차오르다 터지는 틱에 가장 밝고, 일어서며 2단계 밝기로.
        if let EState::Rise { t } = en.state {
            use crate::tuning::{RISE_BURST, RISE_TIME};
            glow += if t < RISE_BURST {
                RISE_GLOW * (t / RISE_BURST)
            } else {
                RISE_GLOW * (1.0 - (t - RISE_BURST) / (RISE_TIME - RISE_BURST))
            };
        }
        // 쥔 것(0387)의 손가락마다 펴진 몫 — 모델을 빌리기 전에(제 칸을 고친다).
        let fingers = en.grasps().then(|| self.grasp_fingers(en, w));
        // 놓지 못한 실의 마디(0393)의 손가락마다 들린 몫 — 풀린 칸마다 하나.
        let knot_open = en.grip_knot().then(|| self.knot_fingers(en));
        // 놓지 못한 실의 몸과 마디는 제 동작이 쏠림 · 조임을 말한다 — 예고의 젖힘 · 늘어남 · 맞은 기울임을 얹지 않는다(몸이 기울면
        // 뿌리를 감은 두 팔이 기둥을 파고든다).
        if en.holdfast() {
            tilt = Quat::IDENTITY;
            squash = 1.0;
            stretch = 1.0;
        }
        let hold = en.holdfast().then(|| w.hold_view(alpha)).flatten();
        if let Some(e) = self.lib.get(model) {
            let (anim, at) = knot_pull(en, w, e)
                .or_else(|| hold.as_ref().and_then(|v| hold_anim(en, v, e)))
                .unwrap_or_else(|| enemy_anim(en, model, e, w.time, stage));
            // 종 내던지기(0133): 종이 손을 떠난 뒤엔 손의 종을 감춘다(날아가는·떨어진 종은 따로 그린다).
            let mut hide: Vec<(usize, Quat, Vec3)> = hurl_bell(en)
                .and(e.model.node("bell"))
                .map(|n| (n, Quat::IDENTITY, Vec3::ZERO))
                .into_iter()
                .collect();
            // 등짐꾼의 짐(0216 W2 → 0234): 모델의 `load` 부위 — 자세가 처음 깨지면 깨져 사라진다.
            if en.load_lost {
                hide.extend(
                    e.model
                        .node("load")
                        .map(|n| (n, Quat::IDENTITY, Vec3::ZERO)),
                );
            }
            // 천 쓴 것(0345 → 0348): 자세가 깨져 벗겨지면 천을, 쓴 동안에는 천을 뚫는 뿔과 귀를 감춘다(0396).
            if en.def().veil {
                hide.extend(
                    e.model
                        .node(super::veil_part(en.veiled()))
                        .map(|n| (n, Quat::IDENTITY, Vec3::ZERO)),
                );
            }
            // 집 진 집게의 지붕 반쪽(0353): 2단계에 떨어져 나간다 — 모델의 `roof_off` 부위.
            if en.def().behavior == crate::species::Behavior::Hermit && en.roused {
                hide.extend(
                    e.model
                        .node("roof_off")
                        .map(|n| (n, Quat::IDENTITY, Vec3::ZERO)),
                );
            }
            // 마른 우물지기의 양동이(0391): 든 것만 보인다 — 모델의 `earth` · `water` 부위.
            if let Some(b) = &en.bucket {
                use crate::enemy::Pail;
                let empty = match b.pail {
                    Pail::Empty => &["earth", "water"][..],
                    Pail::Earth => &["water"][..],
                    Pail::Water => &["earth"][..],
                };
                hide.extend(
                    empty
                        .iter()
                        .filter_map(|n| e.model.node(n))
                        .map(|n| (n, Quat::IDENTITY, Vec3::ZERO)),
                );
            }
            let p_pose = crate::prof::span("e.pose");
            match fingers.filter(|_| en.alive()) {
                // 쥔 것(0387): 펴지는 손가락은 제 부분 동작(`open_<k>` — 그 손가락의 채널만)을 펴진 몫만큼 얹는다. 다 펴져 놓인 손은
                // `release`가 다 편 채 눕힌다.
                Some(open) => {
                    let mut local = e.model.locals(anim, at);
                    for (k, &o) in open.iter().enumerate() {
                        let Some(a) = e.model.anim(GRASP_OPEN[k]).filter(|_| o > 1e-3) else {
                            continue;
                        };
                        let t = o * e.duration(Some(a));
                        for (n, l) in e.model.overlay_nodes(a, t, &local) {
                            local[n] = l;
                        }
                    }
                    e.model.pose_from_locals(&local, &hide, &mut self.pose);
                }
                // 놓지 못한 실의 마디(0393): 풀린 칸마다 손가락 하나가 제 부분 동작(`open_<k>`)으로 바닥을 놓는다. 다 펴진 마디는
                // `release`가 다 든 채 눕힌다.
                None if en.alive() && knot_open.is_some_and(|o| o.iter().any(|x| *x > 1e-3)) => {
                    let open = knot_open.unwrap_or_default();
                    let mut local = e.model.locals(anim, at);
                    for (k, &o) in open.iter().enumerate() {
                        let Some(a) = e.model.anim(HOLD_KNOT_OPEN[k]).filter(|_| o > 1e-3) else {
                            continue;
                        };
                        let t = o * e.duration(Some(a));
                        for (n, l) in e.model.overlay_nodes(a, t, &local) {
                            local[n] = l;
                        }
                    }
                    e.model.pose_from_locals(&local, &hide, &mut self.pose);
                }
                None => e.model.pose_with(anim, at, &hide, &mut self.pose),
            }
            drop(p_pose);
            // 씨앗 굴리기(0351)의 몸은 씨앗 뒤에 선다 — 씨앗이 깨지면 제자리로 돌아온다.
            let inst = Mat4::from_translation(p + sink - face * en.body_back(w.time))
                * Mat4::from_quat(tilt)
                * Mat4::from_quat(turn.unwrap_or_else(|| Quat::from_rotation_y(yaw)))
                * Mat4::from_scale(
                    vec3(1.0 / stretch.sqrt(), squash * stretch, 1.0 / stretch.sqrt())
                        * en.body_scale()
                        * knot_scale,
                );
            // 산 것(0185 — 이끼먹이)은 제 파스텔 그대로: 잿빛 보정은 침식된 적의 몫이다(0037·0170).
            let base = if en.harmless() {
                WHITE
            } else if en.ail.frozen > 0.0 {
                // 언 적(0270 C5): 몸이 얼음빛으로 — 잿빛보다 밝게(바닥에서 떠 보이게, 0170). 얼음 조각은 `overlays::ice_coats`.
                frozen_tint(super::light::enemy_tint())
            } else if en.bursts() {
                ripe_tint(super::light::enemy_tint(), en.swell())
            } else if en.memory.is_some() {
                // 다시 맺힌 기억(0392 9절 8): 같은 몸이 실의 빛으로 — 바랜 푸른 흰빛.
                memory_tint(super::light::enemy_tint())
            } else {
                super::light::enemy_tint()
            };
            let tint = hit_tint(base, Color::new(1.8, 1.8, 1.8, 1.0), flash, self.hit_flash);
            self.batch.model(e, &self.pose, inst, tint, lights, glow);
            // 곧은 뿌리(0393 `taproot.glb`): 몸의 원점이 뿌리의 축이다 — 같은 자리에 돌리지 않고 세운다(두 팔의 고리가 감싼다).
            // 떨림 · 번쩍임은 몸의 것이다(뿌리는 맞지 않는다).
            if en.taproot() {
                if let Some(t) = self.lib.get(TAPROOT_MODEL) {
                    t.model.pose_with(None, 0.0, &[], &mut self.pose);
                    let at = en.prev.lerp(en.pos, alpha);
                    self.batch.model(
                        t,
                        &self.pose,
                        Mat4::from_translation(at),
                        TAPROOT_TINT,
                        lights,
                        0.0,
                    );
                }
            }
            // 씨앗 공(0351 → 0353 `seedball.glb`): 몸 앞에서 구른 만큼 돈다(나아간 쪽의 자리 ÷ 반지름 — 도는 축은 나아가는 쪽의
            // 오른쪽). 겉의 금(`crack_geo`)은 공이 `SEED_BALL_WORN` 밑으로 닳았을 때만 보인다.
            if en.balled() {
                if let Some(b) = self.lib.get("seedball") {
                    use crate::tuning::{SEED_BALL_FRONT, SEED_BALL_HP, SEED_BALL_R};
                    let f = en.facing_dir();
                    let whole = en.ball as f32 / SEED_BALL_HP as f32 > SEED_BALL_WORN;
                    let crack = b
                        .model
                        .node("crack_geo")
                        .filter(|_| whole)
                        .map(|n| (n, Quat::IDENTITY, Vec3::ZERO));
                    b.model
                        .pose_with(None, 0.0, crack.as_slice(), &mut self.pose);
                    let roll = Quat::from_axis_angle(
                        Vec3::Y.cross(f).normalize_or(Vec3::X),
                        p.dot(f) / SEED_BALL_R,
                    );
                    let inst = Mat4::from_translation(
                        p + sink + f * SEED_BALL_FRONT + Vec3::Y * SEED_BALL_R,
                    ) * Mat4::from_quat(roll)
                        * Mat4::from_rotation_y(en.facing);
                    // 씨앗은 살아 있다 — 제 밀짚빛 그대로(침식된 몸의 잿빛 보정을 얹으면 하얗게 뜬다). 맞은 번쩍임만 몸과 같이.
                    let seed =
                        hit_tint(WHITE, Color::new(1.8, 1.8, 1.8, 1.0), flash, self.hit_flash);
                    self.batch.model(b, &self.pose, inst, seed, lights, 0.0);
                }
            }
            // 손을 떠난 종(0133): 성소 종 소품의 종 몸만(나무 틀은 감춘다), 날아가는 동안 돈다.
            if let (Some(q), Some(b)) = (hurl_bell(en), self.lib.get("bell")) {
                let frame = b
                    .model
                    .node("bell_frame")
                    .map(|n| (n, Quat::IDENTITY, Vec3::ZERO));
                b.model
                    .pose_with(None, 0.0, frame.as_slice(), &mut self.pose);
                let spin = if matches!(en.state, EState::Tele { .. }) {
                    w.time * 9.0
                } else {
                    0.0
                };
                let inst = Mat4::from_translation(q - Vec3::Y * (1.05 * HURL_BELL_SCALE))
                    * Mat4::from_rotation_y(spin)
                    * Mat4::from_scale(Vec3::splat(HURL_BELL_SCALE));
                self.batch.model(b, &self.pose, inst, WHITE, lights, 0.0);
            }
        } else {
            let base = if en.boss {
                Color::new(0.45, 0.2, 0.5, 1.0)
            } else {
                Color::new(0.5, 0.35, 0.25, 1.0)
            };
            let col = hit_tint(base, WHITE, flash, self.hit_flash);
            let crouch = matches!(en.state, EState::Tele { .. });
            let h = en.height * if crouch { 0.85 } else { 1.0 } * squash;
            actor(p + sink, en.facing_dir(), en.radius, h, col, 0.6, tilt);
            // 깨진 종지기(0125, 상자 단계): 등 뒤에 끄는 깨진 종 — 울리기 예고 동안 들어 올린다. 모델(0132 `bellkeeper.glb`)이 있으면 쓰지 않는다.
            if en.kind == crate::species::Kind::Bellkeeper {
                let lift = match (en.state, en.atk) {
                    (EState::Tele { t }, crate::enemy::Atk::Toll) => {
                        (t / en.tele_dur().max(1e-3)).clamp(0.0, 1.0) * 1.2
                    }
                    _ => 0.0,
                };
                let at = p + sink - en.facing_dir() * (en.radius + 0.7) + Vec3::Y * (0.6 + lift);
                let bronze = hit_tint(
                    Color::new(0.55, 0.42, 0.26, 1.0),
                    WHITE,
                    flash,
                    self.hit_flash,
                );
                draw_cube(at, vec3(1.2, 1.2, 1.2), None, bronze);
                draw_cube(at + Vec3::Y * 0.75, vec3(0.7, 0.3, 0.7), None, bronze);
                draw_cube_wires(at, vec3(1.22, 1.22, 1.22), Color::new(0.2, 0.14, 0.1, 1.0));
            }
        }
    }

    pub(super) fn player(
        &mut self,
        w: &World,
        cam: &Camera,
        pp: Vec3,
        t: &Tuning,
        lights: &[Light],
        (scene, watch, hand): (Option<(&'static str, f32)>, Option<f32>, Option<f32>),
    ) {
        let pl = &w.player;
        // 무적 깜빡임: 짝수 프레임은 밝게.
        let blink = pl.hurt.left > 0.0 && (w.time * 20.0) as i32 % 2 == 0;
        // 카메라가 몸에 닿을 만큼 가까우면 옅게(가림 당기기의 마지막 수단).
        let close = (cam.closeness(pp) - CAM_MIN_DIST).clamp(0.0, 1.0);
        // 락온 중 몸이 과녁을 가리면 옅게(0040): 카메라를 어깨 너머로 비켜 둬도 가까운 큰 대상은 다 비켜나지 못한다.
        let hide = match w.lock.and_then(|i| w.enemies.get(i)).filter(|e| e.alive()) {
            Some(e) if cam.mode == Mode::Lock => occlusion(
                cam.view.pos,
                pp + Vec3::Y * (pl.air + PLAYER_HEIGHT * 0.45),
                PLAYER_RADIUS * 1.2,
                e.pos + Vec3::Y * (e.height * 0.5),
                e.radius.max(e.height * 0.4),
            ),
            _ => 0.0,
        };
        let want =
            1.0 - (1.0 - t[crate::tuning::P::RenderLockFade]) * (hide / 0.35).clamp(0.0, 1.0);
        self.lock_fade += (want - self.lock_fade) * (1.0 - (-10.0 * get_frame_time()).exp_d());
        let a = (0.25 + 0.75 * close) * self.lock_fade;
        if let Some(e) = self.lib.get("wanderer") {
            // 상태 → 동작 이름·시각은 렌더 밖의 순수한 셈(0251 R9 — `anim.rs`, 시험).
            let pick = self.anim.pick(w, t, e);
            let wdt = self.anim.dt;
            let (names, at) = (pick.names(), pick.at);
            // 장면의 자세(0171 깨어남 · 0175 쓰러짐): 장면의 시계가 그 동작을 튼다. 그 동작이 없는 모델이면 상태대로.
            let scene_clip: [&str; 1];
            let (names, at): (&[&str], f32) = match scene {
                Some((clip, at)) if e.model.anim(clip).is_some() => {
                    scene_clip = [clip];
                    (&scene_clip, at)
                }
                _ => (names, at),
            };
            let wake = scene;
            let anim = e.pick(names);
            let looped = pick.looped && wake.is_none();
            let dur = e.duration(anim);
            let at = if looped { at } else { at.min(dur * 0.999) };
            // 발소리(0319): 걷는 동작(막으며 걸으면 아랫몸의 걸음)이 발을 딛는 때를 센다 — 앱이 `take_footfalls`로 가져가 바닥의 소리를
            // 낸다. 걷기가 바뀌면(걷기 ↔ 달리기) 그 프레임은 세지 않는다(시각의 눈금이 다르다).
            let stride = match pick.legs {
                Some(l) => Some((e.pick(l.names), l.at)),
                None if matches!(
                    names.first(),
                    Some(&("walk" | "run" | "strafe_l" | "strafe_r" | "walk_back"))
                ) =>
                {
                    Some((anim, at))
                }
                None => None,
            }
            .filter(|_| wake.is_none() && crate::anim::walking(w));
            if let Some((clip, now)) = stride {
                let period = e.duration(clip);
                self.footfalls += match self.stride {
                    None => crate::gait::footfalls(None, now, period),
                    Some((c, was)) if c == clip => crate::gait::footfalls(Some(was), now, period),
                    Some(_) => 0,
                };
            }
            self.stride = stride;
            // 키프레임 동작 위에 2차 동작(0039): 꼬리·머리가 늦게 따라오고 몸은 가속하는 쪽으로, 점프·착지에 늘어나고 찌그러진다.
            let rig = *self.sec_rig.get_or_insert_with(|| Rig::of(&e.model));
            self.sec.update(
                &rig,
                get_frame_time(),
                pp,
                pl.facing,
                pl.air,
                pl.vy,
                t,
                &mut self.sec_extra,
            );
            // 든 무기만 보인다(0051): 다른 무기 부위는 크기 0.
            // 던진 동안(0158 G2 던지기)은 든 것도 손에 없다 — 날아가는 자리에 그린다(`blades`).
            let away = w.weapon_away();
            // 던진 방패(0276)가 날고 있는 동안은 왼손에도 없다 — 날아가는 자리에 그린다(`shields`).
            let shield = pl.shield.filter(|_| !w.shield_out());
            // 메긴 화살(0302): 당기고 겨누는 동작에서만 보인다 — 놓은 뒤 다시 당긴 자리까지는 날아간 화살의 틈.
            let nocked = anim
                .and_then(|i| e.model.anims.get(i))
                .is_some_and(|c| crate::anim::nocked(&c.name, at));
            super::hide_unheld(
                &e.model,
                pl.weapon,
                shield,
                away,
                nocked,
                &mut self.sec_extra,
            );
            // 락온 중 옆·비스듬히 걸을 때(0197): 다리(엉덩이)를 가는 쪽으로 돌리고 윗몸(첫 등뼈)을 되돌려 과녁을 본다 — 부드럽게 따라간다.
            let leg_want = if crate::anim::walking(w) {
                crate::anim::move_anim(pl.pos - pl.prev, pl.facing_dir(), pl.faces_away).1
            } else {
                0.0
            };
            self.leg_turn += (leg_want - self.leg_turn) * (1.0 - (-LEG_TURN_RATE * wdt).exp_d());
            if self.leg_turn.abs() > 1e-3 {
                if let (Some(h), Some(sp)) = (
                    e.model.node("mixamorig:Hips"),
                    e.model.node("mixamorig:Spine"),
                ) {
                    self.sec_extra
                        .push((h, Quat::from_rotation_y(self.leg_turn), Vec3::ONE));
                    self.sec_extra
                        .push((sp, Quat::from_rotation_y(-self.leg_turn), Vec3::ONE));
                }
            }
            // 처음 흐르는 물을 고개로 따라 본다(0390 8절, `gaze.rs`): 목과 머리에 나누고 어깨가 조금 거든다. 움직이면 시계가 끊기고 고개는
            // 부드럽게 돌아온다.
            let look = watch
                .zip(w.water_front())
                .map_or(0.0, |(at, to)| crate::gaze::turn(at, pl.facing, pp, to));
            self.gaze += (look - self.gaze) * (1.0 - (-GAZE_RATE * wdt).exp_d());
            if self.gaze.abs() > 1e-3 {
                for (name, share) in GAZE_SHARE {
                    if let Some(n) = e.model.node(name) {
                        self.sec_extra.push((
                            n,
                            Quat::from_rotation_y(self.gaze * share),
                            Vec3::ONE,
                        ));
                    }
                }
            }
            // 제 손을 내려다본다(0392 7절, `gaze::hand`): 왼팔을 앞으로 들어 팔꿈치를 접고 손바닥을 위로, 목과 머리를 숙인다 — 무기를
            // 쥐지 않은 손이다. 덧돌림은 모델 공간(앞 = +z, 위 = +y, 왼손 = +x)에서 그 관절 둘레로 든다. 깨어나는 장면 동안은 하지 않는다.
            let want = hand
                .filter(|_| wake.is_none())
                .map_or(0.0, crate::gaze::hand);
            self.hand += (want - self.hand) * (1.0 - (-HAND_RATE * wdt).exp_d());
            if self.hand > 1e-3 {
                for (name, turn) in HAND_TURNS {
                    if let Some(n) = e.model.node(name) {
                        self.sec_extra
                            .push((n, hand_turn(turn, self.hand), Vec3::ONE));
                    }
                }
            }
            // 막은 반동(0300): 방패로 막아 낸 순간 윗몸이 방패 쪽 어깨부터 뒤로 밀리고 방패 든 팔이 들렸다가 돌아온다(그림만 —
            // 월드는 막은 뒤 지난 초만 적는다 `ParryState::guarded`).
            let give = crate::layers::give(pl.parry.guarded);
            if give > 0.0 && wake.is_none() {
                if let (Some(sp), Some(arm)) = (
                    e.model.node("mixamorig:Spine1"),
                    e.model.node("mixamorig:LeftArm"),
                ) {
                    let lean = Quat::from_rotation_y(GIVE_TWIST * give)
                        * Quat::from_rotation_x(-GIVE_LEAN * give);
                    self.sec_extra.push((sp, lean, Vec3::ONE));
                    self.sec_extra
                        .push((arm, Quat::from_rotation_x(-GIVE_ARM * give), Vec3::ONE));
                }
            }
            // 조용한 동작(서기·걷기·달리기·몸짓)으로 들어갈 때는 지난 자세에서 짧게 섞는다(0175, `gait.rs`) — 누르는 순간 보여야 하는
            // 동작(공격·회피·패링 …)은 바로. 깨어나는 장면 동안은 섞지 않는다.
            let mut target = e.model.locals(anim, at);
            let clip = anim
                .and_then(|i| e.model.anims.get(i))
                .map_or("", |a| a.name.as_str());
            let calm = crate::gait::calm(clip);
            // 막으며 걷기(0300): 윗몸은 막는 자세 그대로, 아랫몸(엉덩이 · 다리 · 꼬리)만 걸음으로 — 멈추면 그 걸음 자세에서 돌아온다.
            let legs = pick
                .legs
                .filter(|_| wake.is_none())
                .and_then(|l| Some((e.pick(l.names)?, l.at)));
            if legs.is_some() {
                self.guard_walk = legs;
            }
            self.guard_legs = if !matches!(pl.state, PState::Block { .. }) || wake.is_some() {
                0.0
            } else if legs.is_some() {
                (self.guard_legs + wdt / crate::layers::GUARD_LEGS).min(1.0)
            } else {
                (self.guard_legs - wdt / crate::layers::GUARD_LEGS).max(0.0)
            };
            if self.guard_legs > 0.0 {
                if let (Some((li, lat)), Some(h), Some(sp)) = (
                    self.guard_walk,
                    e.model.node("mixamorig:Hips"),
                    e.model.node("mixamorig:Spine"),
                ) {
                    let walk = e.model.locals(Some(li), lat);
                    let lower = e.model.under_but(h, sp);
                    crate::layers::walk_under(&mut target, &walk, &lower, h, sp, self.guard_legs);
                }
            }
            if anim != self.shown_anim {
                let from = self
                    .shown_anim
                    .and_then(|i| e.model.anims.get(i))
                    .map_or("", |a| a.name.as_str());
                // 겨눈 자세(옆으로 선 몸)에서 내릴 때는 천천히(0197).
                let from_aim = from.starts_with("xbow_");
                // 막기 자세로 바로 들어갈 때(0300 — 쥔 채 다른 동작이 끝났다)는 짧게 섞는다: 패링의 민 자리에서는 이어져 있어 그대로.
                let guard_in = clip == "block" && from != "parry";
                self.blend_len = if from_aim {
                    AIM_BLEND
                } else if guard_in {
                    crate::layers::GUARD_IN
                } else {
                    crate::gait::BLEND
                };
                self.blend_left =
                    if (calm || guard_in) && wake.is_none() && self.shown.len() == target.len() {
                        self.blend_from = self.shown.clone();
                        self.blend_len
                    } else {
                        0.0
                    };
                self.shown_anim = anim;
            }
            let mut shown = if self.blend_left > 0.0 {
                let k = crate::gait::weight_over(self.blend_left, self.blend_len);
                self.blend_left = (self.blend_left - wdt).max(0.0);
                crate::model::blend_locals(&self.blend_from, &target, k)
            } else {
                target
            };
            // 쥔 자세(0300): 조용한 동작 위에 무기 종류의 부분 동작(오른팔 사슬 · 무기 뼈)을 덮는다 — 대검은 어깨에, 지팡이는 짚고.
            // 공격 · 회피 · 맞음으로 넘어가면 몸은 바로 그 동작이고 쥔 팔만 짧게 따라간다(`layers::Hold`).
            {
                use crate::layers::{CARRY_IN, CARRY_OUT, CATCH_IN, CATCH_OUT};
                let over = |name: Option<&str>, base: &[(Vec3, Quat, Vec3)]| {
                    name.filter(|_| wake.is_none())
                        .and_then(|n| e.model.anim(n))
                        .map(|c| e.model.overlay_nodes(c, 0.0, base))
                };
                let want = over(crate::anim::carry(w, clip), &shown);
                self.carry
                    .apply(&mut shown, want.as_deref(), wdt, CARRY_IN, CARRY_OUT);
                // 돌아오는 방패를 받는 팔(0300): 방패가 손으로 날아오는 동안 왼팔을 앞으로 든다 — 받으면 방패가 그 팔에 붙고 내린다.
                let want = over(crate::anim::catching(w).then_some("hold_catch"), &shown);
                self.catch
                    .apply(&mut shown, want.as_deref(), wdt, CATCH_IN, CATCH_OUT);
            }
            self.shown = shown;
            e.model
                .pose_from_locals(&self.shown, &self.sec_extra, &mut self.pose);
            // 맞으면 몸이 밀리는 쪽으로 젖혀졌다 떨며 돌아온다(0020) — 발을 축으로, 경직 동안.
            let recoil = match pl.state {
                PState::Hurt { t: e, dur } => {
                    let left = (1.0 - e / dur.max(1e-3)).clamp(0.0, 1.0);
                    let away = vec3(pl.vel.x, 0.0, pl.vel.z).normalize_or_zero();
                    let jitter = (w.time * 70.0).sin_d() * 0.08 * left;
                    let ang = RECOIL * left * left + jitter;
                    if away.length() > 0.5 {
                        Quat::from_axis_angle(Vec3::Y.cross(away).normalize(), ang)
                    } else {
                        Quat::IDENTITY
                    }
                }
                _ => Quat::IDENTITY,
            };
            // 강공격이 다 모이면 몸이 잘게 떤다(떼라는 신호, 0034).
            let tremble = match pl.state {
                PState::Charging { t: e } if e >= t[crate::tuning::P::HeavyCharge] => {
                    vec3((w.time * 61.0).sin_d(), 0.0, (w.time * 47.0).cos_d()) * 0.018
                }
                _ => Vec3::ZERO,
            };
            // 휘돌이(0158 G2): 전용 동작이 몸의 한 바퀴를 제 안에 담고 있다 — 그때는 몸을 누른 순간의 쪽에 세워 두고 동작이 돌린다
            // (월드의 바라보는 쪽까지 돌리면 두 번 돈다). 빌린 동작이면 예전대로 월드의 쪽을 따라 돈다.
            self.whirl_clip = e
                .model
                .anim(crate::skills::Id::Whirl.def().clip.name)
                .is_some();
            let yaw = match pl.state {
                PState::Skill {
                    id: crate::skills::Id::Whirl,
                    dir,
                    ..
                } if self.whirl_clip => dir.x.atan2_d(dir.z),
                // 고개 숙임(Stage 7 QA 6단계 ③): 카메라 쪽에서 비낀 옆모습으로 돌아 숙인다.
                _ => match scene {
                    Some(("bow_head", at)) => {
                        let to_cam = cam.view.pos - pp;
                        pl.facing + bow_turn(at, pl.facing, to_cam.x.atan2_d(to_cam.z))
                    }
                    _ => pl.facing,
                },
            };
            let inst = Mat4::from_translation(pp + Vec3::Y * pl.air + tremble)
                * Mat4::from_quat(recoil)
                * Mat4::from_rotation_y(yaw);
            // 맞은 순간(0143): 몸 전체가 희게 — 히트스톱 동안 그대로 멈춰 있다(KB: 흰 실루엣 → 맞은 자세). 그 뒤는 무적 깜빡임.
            let tint = if wake.is_some() {
                // 장면의 자세 동안(쓰러짐 — 월드가 멈춰 맞은 시계가 서 있다)은 흰 몸·깜빡임 없이.
                Color::new(1.0, 1.0, 1.0, a)
            } else if pl.hurt.since < HURT_WHITE {
                Color::new(3.0, 3.0, 3.0, a)
            } else if blink {
                Color::new(1.8, 1.8, 1.8, a)
            } else {
                Color::new(1.0, 1.0, 1.0, a)
            };
            let tint = hit_tint(Color::new(1.0, 1.0, 1.0, a), tint, true, self.hit_flash);
            self.batch.model(e, &self.pose, inst, tint, lights, 1.0);
        } else {
            let pcol = match pl.state {
                PState::Dodge { .. } => Color::new(0.6, 0.9, 1.0, 0.6),
                PState::Hurt { .. } => Color::new(0.95, 0.45, 0.4, 1.0),
                PState::Attack { .. } => Color::new(1.0, 0.85, 0.5, 1.0),
                PState::Charging { .. } => Color::new(1.0, 0.7, 0.35, 1.0),
                PState::Heavy { .. } => Color::new(1.0, 0.6, 0.3, 1.0),
                PState::Drink { .. } => Color::new(0.75, 0.9, 0.6, 1.0),
                PState::Turn { .. } => Color::new(0.7, 0.95, 0.75, 1.0),
                PState::Parry { .. }
                | PState::Recoil { .. }
                | PState::Block { .. }
                | PState::Rush { .. } => Color::new(0.7, 0.85, 1.0, 1.0),
                PState::Cast { .. } | PState::Throw { .. } | PState::CastCharge { .. } => {
                    Color::new(0.75, 0.7, 1.0, 1.0)
                }
                PState::Jump { .. } | PState::Land { .. } => Color::new(0.9, 0.8, 0.6, 1.0),
                PState::Skill { .. } | PState::Ult { .. } => Color::new(0.6, 1.0, 0.85, 1.0),
                PState::Idle => Color::new(0.85, 0.75, 0.55, 1.0),
            };
            let pcol = hit_tint(pcol, WHITE, blink, self.hit_flash);
            actor(
                pp + Vec3::Y * pl.air,
                pl.facing_dir(),
                PLAYER_RADIUS,
                PLAYER_HEIGHT,
                with_a(pcol, pcol.a * a),
                t[crate::tuning::P::Shade],
                Quat::IDENTITY,
            );
        }
    }

    /// 던진 무기(0158 G2, 던지기): 든 무기의 부위만(다른 부위는 크기 0) 날아가는 자리에 눕혀 돌린다. 모델·부위가 없으면(맨손)
    /// 그리지 않는다 — 빛(`skill_auras`)이 대신 보인다.
    pub(super) fn blades(&mut self, w: &World, alpha: f32, lights: &[Light]) {
        self.javelins(w, alpha, lights);
        self.shields(w, alpha, lights);
        if w.skill_blades.is_empty() {
            return;
        }
        let wpn = w.player.weapon.def();
        let Some(e) = self.lib.get("wanderer") else {
            return;
        };
        let Some(node) = e.model.node(wpn.node) else {
            return;
        };
        let Some((c, _)) = e.model.rest_bounds_under(node) else {
            return;
        };
        let hide: Vec<(usize, Quat, Vec3)> = e
            .model
            .nodes
            .iter()
            .enumerate()
            .filter(|(n, nd)| nd.mesh.is_some() && !e.model.is_under(*n, node))
            .map(|(n, _)| (n, Quat::IDENTITY, Vec3::ZERO))
            .collect();
        e.model.pose_with(None, 0.0, &hide, &mut self.pose);
        let undo = e.model.rest_rotation(node).inverse();
        for b in &w.skill_blades {
            let p = b.prev.lerp(b.pos, alpha);
            // 눕혀서(긴 축이 수평) 세로축으로 빠르게 — 부메랑처럼.
            let rot = Quat::from_rotation_y(b.age * BLADE_SPIN)
                * Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
            let inst = Mat4::from_translation(p)
                * Mat4::from_scale(Vec3::splat(BLADE_SCALE))
                * Mat4::from_quat(rot * undo)
                * Mat4::from_translation(-c);
            self.batch.model(
                e,
                &self.pose,
                inst,
                Color::new(1.6, 1.5, 1.3, 1.0),
                lights,
                1.0,
            );
        }
    }

    /// 던진 창(0274 ②b): 방랑자 모델의 창 부위(`w_spear` — 손에서는 감춘다 `weapon_away`)를 날아가는 쪽으로 곧게 눕혀 그린다 —
    /// 촉(부위의 +z)이 앞, 촉 끝이 탄의 자리. 돌아오는 길은 손 쪽을 향해 꼬리부터 날아온다(촉은 여전히 바깥을 본다).
    fn javelins(&mut self, w: &World, alpha: f32, lights: &[Light]) {
        if !w.javelin_out() {
            return;
        }
        let Some(e) = self.lib.get("wanderer") else {
            return;
        };
        let Some(node) = e.model.node(crate::weapons::Id::Spear.def().node) else {
            return;
        };
        let Some((c, rad)) = e.model.rest_bounds_under(node) else {
            return;
        };
        let hide: Vec<(usize, Quat, Vec3)> = e
            .model
            .nodes
            .iter()
            .enumerate()
            .filter(|(n, nd)| nd.mesh.is_some() && !e.model.is_under(*n, node))
            .map(|(n, _)| (n, Quat::IDENTITY, Vec3::ZERO))
            .collect();
        e.model.pose_with(None, 0.0, &hide, &mut self.pose);
        let undo = e.model.rest_rotation(node).inverse();
        for b in w
            .bolts
            .iter()
            .filter(|b| b.def.look == crate::weapons::Look::Javelin)
        {
            let p = b.prev.lerp(b.pos, alpha);
            // 돌아오는 길은 꼬리가 앞(촉은 던진 쪽을 본 채 당겨 오듯).
            let tip = if b.back { -b.dir } else { b.dir };
            let rot = Quat::from_rotation_arc(Vec3::Z, tip.normalize_or(Vec3::Z));
            let k = JAVELIN_SCALE * b.def.scale;
            let inst = Mat4::from_translation(p - tip * rad * k * 0.85)
                * Mat4::from_scale(Vec3::splat(k))
                * Mat4::from_quat(rot * undo)
                * Mat4::from_translation(-c);
            self.batch.model(
                e,
                &self.pose,
                inst,
                Color::new(1.4, 1.35, 1.25, 1.0),
                lights,
                1.0,
            );
        }
    }
}

impl Renderer {
    /// 던진 방패(0276 — 하데스의 방패): 방랑자 모델의 방패 부위(왼손에서는 감춘다)를 날아가는 자리에 눕혀 돌린다 — 원반처럼.
    /// 0300(사장 "방패 날리는 모션도 이상하다 (투사체 포함)" — 선 채 팽이처럼 도는 큰 판이었다): 판을 눕혀 제 판 안에서 돌리고
    /// 던진 이 쪽으로 조금 기울인다(`thrown_shield_rot`).
    fn shields(&mut self, w: &World, alpha: f32, lights: &[Light]) {
        let Some(id) = w.player.shield.filter(|_| w.shield_out()) else {
            return;
        };
        let Some(e) = self.lib.get("wanderer") else {
            return;
        };
        let Some(node) = e.model.node(id.def().node) else {
            return;
        };
        let Some((c, _)) = e.model.rest_bounds_under(node) else {
            return;
        };
        let hide: Vec<(usize, Quat, Vec3)> = e
            .model
            .nodes
            .iter()
            .enumerate()
            .filter(|(n, nd)| nd.mesh.is_some() && !e.model.is_under(*n, node))
            .map(|(n, _)| (n, Quat::IDENTITY, Vec3::ZERO))
            .collect();
        e.model.pose_with(None, 0.0, &hide, &mut self.pose);
        let Some(normal) = shield_face(&e.model, node) else {
            return;
        };
        for b in w
            .bolts
            .iter()
            .filter(|b| b.def.look == crate::weapons::Look::Shield)
        {
            let p = b.prev.lerp(b.pos, alpha);
            let inst = Mat4::from_translation(p)
                * Mat4::from_scale(Vec3::splat(SHIELD_SCALE))
                * Mat4::from_quat(thrown_shield_rot(normal, b.dir, b.back, w.time))
                * Mat4::from_translation(-c);
            self.batch.model(
                e,
                &self.pose,
                inst,
                Color::new(1.5, 1.45, 1.35, 1.0),
                lights,
                1.0,
            );
        }
    }
}

/// 받아친 뿌리 손(0386)이 땅속으로 드는 · 다시 솟는 그림의 초(그 사이는 바닥 아래에 있다).
/// 사슴벌레(0390 7절)가 뒤집히고 다시 엎드리는 초.
const BEETLE_ROLL_S: f32 = 0.25;
/// 마른 우물지기(0390 7절)가 푸느라 숙이는 각(rad) · 다 숙이기까지(초) · 끌려가 버티는 각(rad).
const HAND_DIG_S: f32 = 0.25;
/// 물 나르는 작은 것(0390 6절)이 인 물방울의 크기(m) · 빛.
const BEARER_DROP: f32 = 0.17;
const BEARER_WATER: Color = Color::new(0.5, 0.8, 0.88, 1.0);
/// 실 거미(Stage 7 QA 6단계)가 오르기 시작해 머리를 위로 다 세우는 몫(오름 `up`의 이만큼 — 0.6초 오름의 첫 0.12초).
const SPIDER_TURN: f32 = 0.2;
/// 오르는 실 거미의 실: 굵기(m — 1280×720에서 약 3px) · 몸의 바깥쪽으로 비낀 자리(m — 몸 앞을 지나 보이게) · 실이 시작하는 높이(m,
/// 몸의 자리에서) · 색(밝은 실빛, 불투명 — 빨강은 예고의 몫이라 쓰지 않는다).
const SPIDER_THREAD_W: f32 = 0.07;
const SPIDER_THREAD_OUT: f32 = 0.16;
const SPIDER_THREAD_FOOT: f32 = 0.2;
const SPIDER_THREAD_INK: Color = Color::new(1.0, 0.98, 0.9, 1.0);
/// 줄을 쥔 몸(0384)의 종줄이 바닥에서 올라가는 높이(m — 싸움터의 벽보다 높게, 천장 어둠 속으로).
const ROPE_TOP: f32 = 14.0;
/// 줄을 쥔 몸의 두 손(0385 `ropeholder.glb` — 쉬는 자세에서 잰 벙어리장갑 사이): 몸 가운데에서 앞으로 1.4 m. 쥔 동안 종줄이 지난다.
const ROPE_HAND_AHEAD: f32 = 1.4;
/// 던진 방패(0276): 도는 빠르기(라디안/초) · 기운 각(라디안 ≈ 20°, 0300 — `thrown_shield_rot`) · 크기 배. 0277: 1.1 → 1.75 — 쿼터뷰에서
/// 손바닥만 했다(122-6). 0300: 1.75 → 1.3(그린 반지름 0.33 m → 0.25 m, 든 방패 0.19 m) — 1.75는 몸통만 한 접시였고, 작아 보인
/// 까닭의 반은 판이 선 채 돌아 날만 보였기 때문이다: 눕히니 1.3에서도 면이 늘 보인다(헤드리스로 1.3 · 1.5 · 1.75를 견줬다).
/// 도는 판의 반지름은 탄의 맞는 반지름(`BOLT_RADIUS` × 방패 던지기의 크기 배) 안이다(시험 — 그림이 판정보다 크지 않게).
const SHIELD_SPIN: f32 = 22.0;
pub(super) const SHIELD_LEAN: f32 = 0.35;

/// 방패 판의 앞면이 보는 쪽(쉬는 자세 · 모델 공간): 판이 가장 얇은 쪽 가운데 팔(방패 마디의 자리)에서 멀어지는 쪽.
pub(super) fn shield_face(m: &crate::model::Model, node: usize) -> Option<Vec3> {
    let n = m.rest_thin_axis_under(node)?;
    let c = m.rest_centroid_under(node)?;
    let mut pose = Vec::new();
    m.pose(None, 0.0, &mut pose);
    let arm = pose.get(node)?.w_axis.truncate();
    Some(if n.dot(c - arm) < 0.0 { -n } else { n })
}

/// 던진 방패의 돌림(0300): 판을 눕히고(앞면 `face`를 위로) 그 축으로 돌린 뒤(`time` — 제 판 안에서 돈다) `SHIELD_LEAN`만큼 기울인다 —
/// **앞면이 던진 이 쪽을 보게**: 나가는 길(`back` 거짓)은 앞 가장자리가 들리고(떠오르는 원반), 돌아오는 길은 앞 가장자리가 내려간다
/// (손으로 내려꽂힌다). 처음에는 나가는 길도 앞을 숙였는데, 숄더뷰와 쿼터뷰의 위쪽으로 던질 때(카메라에서 멀어진다) 판이 날로만
/// 보였다(헤드리스로 견줬다) — 던진 이 쪽으로 기울이면 숄더뷰에서는 늘 면이 보인다.
/// 0276의 그림은 방패 마디의 축을 눕힌다고 믿고 x로 90° 돌렸는데, 판의 법선은 그 축이 아니었다 — 판이 선 채 세로축으로 돌아
/// 동전 · 팽이처럼 보였다(사장 "방패 날리는 모션도 이상하다 (투사체 포함)").
pub(super) fn thrown_shield_rot(face: Vec3, dir: Vec3, back: bool, time: f32) -> Quat {
    let flat = vec3(dir.x, 0.0, dir.z).normalize_or(Vec3::Z);
    let tip = if back { SHIELD_LEAN } else { -SHIELD_LEAN };
    let lean = Quat::from_axis_angle(Vec3::Y.cross(flat), tip);
    lean * Quat::from_rotation_y(time * SHIELD_SPIN) * Quat::from_rotation_arc(face, Vec3::Y)
}
pub(super) const SHIELD_SCALE: f32 = 1.3;

/// 준비 동작 단서(0073): 예고 끝까지 눈·핵 빛 +, 버티는 동안 떨림(m, 몸 옆으로), 정점 번쩍임 길이(초)·세기.
const WINDUP_GLOW: f32 = 0.6;
/// 2단계 전환(0133)이 터지는 틱의 눈·핵 밝기 더함.
const RISE_GLOW: f32 = 2.2;

/// 종 내던지기(0133): 날아가는 종이 그리는 포물선 높이(m)·크기(성소 종 소품의 종 몸을 키워 쓴다).
const HURL_ARC: f32 = 4.5;
const HURL_BELL_SCALE: f32 = 1.2;

/// 종 내던지기(0133)에서 종이 손을 떠났다면 그 종의 자리(날아가는 중 = 포물선, 떨어진 뒤 = 떨어진 자리). 아니면 None.
fn hurl_bell(en: &Enemy) -> Option<Vec3> {
    if en.atk != crate::enemy::Atk::Hurl {
        return None;
    }
    let target = en.plant_at?;
    let hand = en.pos + en.facing_dir() * 0.9 + Vec3::Y * 2.6;
    match en.state {
        EState::Tele { t } => {
            let k = t / en.tele_dur().max(1e-3);
            let throw = crate::tuning::HURL_THROW;
            if k < throw {
                return None;
            }
            let u = ((k - throw) / (1.0 - throw)).clamp(0.0, 1.0);
            let mut q = hand.lerp(target, u);
            q.y += HURL_ARC * 4.0 * u * (1.0 - u);
            Some(q)
        }
        EState::Swing { .. } | EState::Wave { .. } => Some(target),
        _ => None,
    }
}
/// 들어 올리는 동안 키 늘림(배)·뒤로 젖힘(라디안).
const WINDUP_STRETCH: f32 = 0.06;
const WINDUP_LEAN: f32 = 0.1;
const WINDUP_TREMBLE: f32 = 0.025;
/// 지연 공격(0128)의 몸 신호: 더 젖힘(배)·더 떨림(배).
const DELAY_LEAN: f32 = 1.8;
const DELAY_TREMBLE: f32 = 2.0;
const WINDUP_GLINT: f32 = 0.1;
/// 빠른 박자의 들기 첫 번쩍임이 사라지는 초(0289 4).
const QUICK_GLINT: f32 = 0.15;
const WINDUP_GLINT_GAIN: f32 = 1.2;
/// 맞았을 때 몸이 젖혀지는 각(라디안, 경직 처음).
const RECOIL: f32 = 0.35;
/// 막은 반동(0300 — `layers::give`의 몫에 곱하는 각, 라디안): 윗몸이 방패 쪽(왼) 어깨부터 뒤로 틀리고 · 뒤로 젖혀지고 ·
/// 방패 든 팔이 들린다.
const GIVE_TWIST: f32 = 0.22;
const GIVE_LEAN: f32 = 0.12;
const GIVE_ARM: f32 = 0.3;
/// 씨앗 공의 금이 보이기 시작하는 남은 체력의 몫(0353 — 이 밑으로 닳으면 `crack_geo`를 그린다).
const SEED_BALL_WORN: f32 = 0.6;
/// 뱀장어(0353)가 물에서 솟는 초 · 다시 잠기는 초 · 그 동안 몸을 내리는 깊이(m — 머리의 키보다 조금 깊게).
const EEL_EMERGE: f32 = 0.25;
const EEL_SINK: f32 = 0.3;
const EEL_DEPTH: f32 = 2.0;
/// 죽은 적이 넘어져 사라지는 데 걸리는 초.
/// 실 감긴 잔재(0388 6절)의 실이 머리 위로 뻗는 길이(m — 그림만).
const STRUNG_THREAD_UP: f32 = 6.0;
pub(super) const DEATH_TIME: f32 = 1.2;
/// 놓인 빈 손(0386 10.4 — 쥔 것)이 멈추는 넘어짐의 몫: 반 = 가라앉기 전(몸은 넘어지지 않고 `release`로 눕는다 — 0387). 이 몫에서
/// 멈추어 몸이 사라지지 않고 바닥에 남는다.
pub(super) const RELEASED_LIE: f32 = 0.5;
/// 쥔 것(0387 `grasp.glb`)의 손가락 `finger_<k>`가 가리키는 방위(도 — 북 = -z에서 시계 방향, 몸은 돌지 않는다): 동 · 남동 · 남서 · 서 · 북.
/// 뿌리의 안쪽 마지막 구역의 마디 다섯(손에서 본 자리 — `tools/art/blender/grasp.py`의 `FINGER_BEARINGS`와 같다, 시험
/// `the_grasp_fingers_point_at_the_inner_knots`).
pub(super) const GRASP_FINGER_BEARINGS: [f32; crate::tuning::GRASP_FINGERS] =
    [76.0, 128.7, 231.3, 284.0, 344.1];
/// 손가락마다 펴지는 부분 동작의 이름(차례 = `finger_<k>`).
const GRASP_OPEN: [&str; crate::tuning::GRASP_FINGERS] =
    ["open_0", "open_1", "open_2", "open_3", "open_4"];
/// 쥔 것의 손가락 끝(바닥을 움켜쥔 옅은 끝)이 손의 가운데에서 떨어진 거리(m — 모델의 끝 1.86 … 2.24의 조금 안쪽): 쥔 줄의 띠가
/// 마디에서 여기까지 온다(`telegraph::roots`).
pub(super) const GRASP_TIP_R: f32 = 1.8;
/// 아직 쥔 손가락이 마디의 닳음만큼 들썩이는 몫의 끝(다 닳기 직전 — 펴지는 동작의 이만큼): 닳아 가는 것이 손가락에 보이게.
const GRASP_LOOSEN: f32 = 0.25;
/// 펴진 몫이 따라가는 빠르기(1/초 — 다 닳은 손가락이 0.4초 남짓에 펴진다).
const GRASP_OPEN_RATE: f32 = 7.0;

/// 손에서 본 마디의 자리 `d`(xz) → 그 마디를 쥔 손가락(`finger_<k>`): 방위가 가장 가까운 것.
pub(super) fn grasp_finger_at(d: Vec3) -> usize {
    let d = vec3(d.x, 0.0, d.z).normalize_or(Vec3::Z);
    (0..GRASP_FINGER_BEARINGS.len())
        .max_by(|&a, &b| {
            let dir = |k: usize| {
                let (s, c) = GRASP_FINGER_BEARINGS[k].to_radians().sin_cos_d();
                vec3(s, 0.0, -c)
            };
            d.dot(dir(a)).total_cmp(&d.dot(dir(b)))
        })
        .unwrap_or(0)
}
/// 언 몸(0270 C5 — `frozen_tint`): 서리 빛으로 섞는 몫 · 그 빛의 밝기(잿빛보다 밝게 — 0170).
const ICE_TINT: f32 = 0.8;
const ICE_LIFT: f32 = 2.0;

/// 적 상태 → (동작, 그 동작의 몇 초). 후보 이름을 차례로 찾고(모델마다 가진 동작이 다르다), 예고 동안은 진행에 맞춰 든다:
/// `_windup` 동작이면 예고 전체에, 한 동작(`attack`)이면 앞 절반이 예고 · 뒤 절반이 치기.
fn enemy_anim(
    en: &Enemy,
    model: &str,
    e: &Entry,
    clock: f32,
    stage: Option<&StageRun>,
) -> (Option<usize>, f32) {
    let phase = (en.pos.x * 0.37 + en.pos.z * 0.61).rem_euclid(1.0);
    let moving = (en.pos - en.prev).length() > 0.005;
    let windup: &[&str] = match en.atk {
        Atk::Charge => &["charge_windup", "attack"],
        Atk::Slam => &["slam", "attack"],
        Atk::Wave => &["wave", "slam", "attack"],
        // 집 진 집게(0349 → 0353)의 집째 돌기는 제 동작 `spin`(숨은 자세에서 한 바퀴) — 다른 몸의 둘레 치기는 `attack`.
        Atk::Smash => &["spin", "attack", "slam"],
        Atk::Plant => &["plant", "attack"],
        Atk::Toll => &["toll", "wave", "slam", "attack"],
        Atk::Shards => &["throw", "attack", "slam"],
        Atk::Roots => &["roots", "slam", "attack"],
        Atk::Hurl => &["hurl", "toll", "throw", "attack"],
        Atk::Hook => &["hook", "charge_windup", "throw", "attack"],
        Atk::Shell => &["shell", "guard", "idle"],
        // 내려 딛기(0270 D): 뒷발로 일어섰다 앞발로 쿵.
        Atk::Stomp => &["rear", "slam", "attack"],
    };
    let once = |names: &[&str], k: f32| {
        let a = e.pick(names);
        (a, k.clamp(0.0, 0.999) * e.duration(a))
    };
    let is_windup =
        |a: Option<usize>| a.is_some_and(|i| e.model.anims[i].name.ends_with("_windup"));
    // 뛰기(턱 오르내림 0100 · 꼬투리 물러나기 0120): 모델에 `hop`이 있으면 뛰기 진행대로 한 번(0132), 없으면 상태대로.
    // 줄 매달이(0385): 천장의 줄에 매달린 동안은 두 팔로 줄을 쥐고 흔들린다(`hang`이 있는 몸만 — 없으면 상태대로).
    if en.hung() && e.pick(&["hang"]).is_some() {
        return (e.pick(&["hang"]), clock + phase);
    }
    // 실 거미(Stage 7 QA 6단계 ①): 실을 오르내리는 동안은 다리를 모아 실을 쥐고 당긴다(`climb`이 있는 몸만).
    if en.perch.is_some_and(|pc| pc.up > 0.0) && e.pick(&["climb"]).is_some() {
        return (e.pick(&["climb"]), clock + phase);
    }
    // 뿌리벌레(0391): 물가에서 마시는 동안은 주둥이를 담그고 꿀꺽인다.
    if matches!(en.thirst, crate::enemy::Thirst::Drink(_)) && matches!(en.state, EState::Chase) {
        if let Some(a) = e.pick(&["drink"]) {
            return (Some(a), clock + phase);
        }
    }
    // 마른 우물지기(0391): 푸는 동안은 허리를 숙여 양동이를 담그고(일의 초대로), 뿌리에 끌려가 버티는 동안은 앞을 긁으며 버틴다.
    if matches!(en.state, EState::Chase) {
        match en.chore() {
            crate::enemy::Chore::Bend { t, .. } => {
                let a = e.pick(&["bend"]);
                return (a, t.min(e.duration(a) * 0.999));
            }
            crate::enemy::Chore::Pulled | crate::enemy::Chore::Brace(_) => {
                return (e.pick(&["brace"]), clock);
            }
            crate::enemy::Chore::None | crate::enemy::Chore::Go => {}
        }
    }
    // 수액 찾는 사슴벌레(0391): 턱이 기둥에 박힌 동안은 물린 채 몸만 당기고, 받아쳐 뒤집힌 동안은 다리를 젓는다.
    if en.jammed() {
        return (e.pick(&["stuck"]), clock);
    }
    if en.flipped() {
        return (e.pick(&["flip"]), clock);
    }
    if let Some(h) = en.hop {
        if e.pick(&["hop"]).is_some() {
            return once(&["hop"], h.t / h.dur.max(1e-3));
        }
    }
    match en.state {
        EState::Dormant => {
            // 필드 보스(0270 D)는 제 시계로 일어서고 눕는다(`Enemy::stand`) — 문지기는 스테이지의 깨어남.
            let w = if en.field {
                en.stand
            } else {
                stage.map(|s| s.wake_progress()).unwrap_or(0.0)
            };
            match e.pick(&["wake"]) {
                Some(a) => (Some(a), w.clamp(0.0, 0.999) * e.duration(Some(a))),
                None => (e.pick(&["idle"]), 0.0),
            }
        }
        // 0242: 청소자가 먹는 자리를 옮기는 동안은 걷는다.
        EState::Idle if moving => (e.pick(&["walk", "idle"]), clock * 0.6 + phase),
        EState::Idle => (e.pick(&["idle", "walk"]), clock * 0.7 + phase),
        EState::Return => (e.pick(&["walk", "run", "idle"]), clock + phase),
        EState::Chase if moving => (e.pick(&["walk", "run", "idle"]), clock * 1.0 + phase),
        EState::Chase => (e.pick(&["idle", "walk"]), clock + phase),
        EState::Tele { t } => {
            let dur = en.tele_dur().max(1e-3);
            let lift = en.lift_dur().max(1e-3);
            let a = e.pick(windup);
            if is_windup(a) {
                // 지연(0128): 들어 올림까지는 같은 빠르기로 85%, 버팀, 마지막 순간 끝까지.
                let snap = WINDUP_SNAP.min(dur * 0.25);
                let k = if t < dur - snap {
                    (t / (lift - snap).max(1e-3)).min(1.0) * 0.85
                } else {
                    0.85 + 0.15 * ((t - (dur - snap)) / snap).clamp(0.0, 1.0)
                };
                once(windup, k)
            } else {
                // 2026-11-07(0073): 들어 올림 → 정점에서 버팀 → 마지막 순간 내리침. 내리친 자세 = 맞는 틱.
                let (peak, impact) = strike_keys(model, a, e);
                (a, windup_clock(t, dur, lift, peak, impact))
            }
        }
        EState::Swing { t } => {
            let a = e.pick(windup);
            if is_windup(a) {
                once(&["attack"], 0.5 + t * 2.0)
            } else {
                // 맞는 틱부터 제 빠르기로 끝맺음.
                let (_, impact) = strike_keys(model, a, e);
                (a, (impact + t).min(e.duration(a) * 0.999))
            }
        }
        EState::Charge { .. } => (e.pick(&["charge", "run", "walk"]), clock * 1.5),
        // 울림 고리(0125 `Atk::Toll`)도 이 상태 — 예고에서 고른 동작(`toll` …)을 이어 튼다(0132).
        EState::Wave { t } => {
            let a = e.pick(windup);
            let (_, impact) = strike_keys(model, a, e);
            (a, (impact + t).min(e.duration(a) * 0.999))
        }
        // 집 진 집게(0353): 집째 돈 뒤의 쉼은 내려앉은 집에서 다시 일어서는 동안이다(`rise`를 처음부터 쉼의 길이에 맞춰).
        EState::Recover { t } if en.spins() && e.pick(&["rise"]).is_some() => {
            once(&["rise"], t / en.recover_dur().max(1e-3))
        }
        EState::Recover { t } => match e.pick(&["recover"]) {
            Some(a) => (Some(a), t.min(e.duration(Some(a)) * 0.999)),
            None => (e.pick(&["idle"]), clock + phase),
        },
        // 2단계 전환(0133): 깨어남 동작을 거꾸로 무릎 꿇고(0.5초) 버티다가, 터지는 틱부터 일어선다.
        EState::Rise { t } => {
            use crate::tuning::{RISE_BURST, RISE_TIME};
            let k = if t < 0.5 {
                1.0 - t / 0.5
            } else if t < RISE_BURST {
                0.0
            } else {
                (t - RISE_BURST) / (RISE_TIME - RISE_BURST)
            };
            once(&["rise", "wake", "hurt"], k)
        }
        // 씨앗 굴리기(0353): 씨앗이 깨져 나동그라진 휘청(`SEED_SPILL`)은 제 동작으로 처음부터 끝까지.
        EState::Stagger { t, dur } if en.spilled(dur) && e.pick(&["spill"]).is_some() => {
            once(&["spill"], t / dur.max(1e-3))
        }
        EState::Stagger { .. } => once(&["hurt", "idle"], 0.3),
        // 놓인 빈 손(0387 — 쥔 것): 다 편 손이 손목째 가라앉아 눕고 거기서 멈춘다.
        EState::Dead if en.released() && e.pick(&["release"]).is_some() => {
            once(&["release"], en.dead_t / DEATH_TIME)
        }
        // 끊긴 매듭(0389): 감긴 실이 풀려 낮은 뭉치로 퍼지고 거기서 멈춘다. 다 풀린 빈 자리는 돌 그대로(쉼 자세).
        EState::Dead if en.knots() && e.pick(&["cut"]).is_some() => {
            let a = e.pick(&["cut"]);
            (a, en.dead_t.min(e.duration(a) * 0.999))
        }
        EState::Dead if en.seat() => (None, 0.0),
        EState::Dead => once(&["hurt", "idle"], 0.999),
    }
}

/// 서 있는 매듭(0389 `knot.glb`)이 남은 체력만큼 줄어든 크기의 바닥 — 다 깎인 매듭은 이만큼(회색 상자의 세 겹 혹과 같은 뜻).
pub(super) const KNOT_WORN_MIN: f32 = 0.55;
/// 빈 자리의 실이 다 풀린 뒤 끊긴 매듭의 뭉치가 줄어드는 몫(풀림의 띠가 다 지나간 만큼 — 회색 상자 그대로).
const KNOT_GONE_SHRINK: f32 = 0.6;

/// 매듭 하나의 그림 크기(0389): 서 있으면 남은 체력만큼(`KNOT_WORN_MIN` … 1), 끊겼으면 빈 자리의 실이 풀린 만큼 옅게 줄어든다.
fn knot_scale(en: &Enemy, w: &World) -> f32 {
    if en.alive() {
        let worn = (en.hp as f32 / en.max_hp.max(1) as f32).clamp(0.0, 1.0);
        return KNOT_WORN_MIN + (1.0 - KNOT_WORN_MIN) * worn;
    }
    let gone = w
        .knot_seat()
        .map(|s| &w.enemies[s])
        .filter(|s| !s.alive())
        .map_or(0.0, |s| {
            (s.dead_t / crate::tuning::KNOT_UNRAVEL_TIME).clamp(0.0, 1.0)
        });
    1.0 - KNOT_GONE_SHRINK * gone
}

/// 놓지 못한 실(0393)의 마디 · 곧은 뿌리의 모델.
pub(super) const HOLD_KNOT_MODEL: &str = "holdfast_knot";
pub(super) const TAPROOT_MODEL: &str = "taproot";
/// 곧은 뿌리의 꼭대기(m — `taproot.glb`의 키. 시야 거르기가 쓴다, 모델 시험이 맞춘다).
pub(super) const TAPROOT_TOP: f32 = 14.0;
/// 곧은 뿌리의 빛깔 몫(제 빛 그대로 — 침식된 몸의 잿빛 보정을 얹지 않는다: 뿌리는 적이 아니라 세계다).
const TAPROOT_TINT: Color = WHITE;
/// 몸의 당김 동작(마디 번호 = `Enemy::grip_knot_at`의 번호 — 0 남동 · 1 북동 · 2 북서 · 3 남서. 모델의 `pull_<k>`가 그 마디 쪽으로
/// 쏠리는지는 `the_holdfast_leans_to_the_knot_that_pulls`가 본다).
pub(super) const HOLD_PULL: [&str; crate::tuning::HOLD_KNOTS] =
    ["pull_0", "pull_1", "pull_2", "pull_3"];
/// 마디의 손가락을 드는 부분 동작(손가락 번호 = 모델의 `finger_<k>` — 0이 뒤(뿌리 쪽), 1 · 2가 앞).
pub(super) const HOLD_KNOT_OPEN: [&str; crate::tuning::HOLD_CELLS as usize] =
    ["open_0", "open_1", "open_2"];
/// 칸이 풀리는 차례대로 들리는 손가락: 앞의 둘(밖을 짚은 것)이 먼저, 뿌리에서 온 굵은 실이 닿는 뒤 손가락이 마지막 — 마지막 칸까지
/// 뿌리 쪽이 쥐고 있다.
pub(super) const HOLD_KNOT_ORDER: [usize; crate::tuning::HOLD_CELLS as usize] = [1, 2, 0];
/// 놓인 실의 호박빛(쉬는 밝기).
const HOLD_REST_GLOW: f32 = 0.35;
/// 펴진 마디로 가는 굵은 실이 가늘고 옅어지는 데 걸리는 초(`props::hold_threads`). 마디의 몸빛은 바꾸지 않는다 — 빛깔의 몫은 모델을
/// 밝히지 못한다(정점 색은 1에서 잘린다: 화소는 텍스처보다 밝아지지 않는다). 펴진 것은 자세(`release`의 끝)와 실이 말한다.
pub(super) const HOLD_OPEN_FADE: f32 = 1.2;

/// 마디의 몸이 보는 쪽(뿌리 → 마디의 수평 방향 — 모델의 앞이 뿌리를 등진다). 뿌리와 겹치면 남쪽.
pub(super) fn knot_facing(out: Vec3) -> Vec3 {
    vec3(out.x, 0.0, out.z).try_normalize().unwrap_or(Vec3::Z)
}

/// 남은 칸 → 손가락마다 들 것인가(손가락 번호 차례): 풀린 칸 수만큼 `HOLD_KNOT_ORDER`의 앞에서부터. 순수 — 시험.
pub(super) fn knot_open_of(cells: i32) -> [bool; crate::tuning::HOLD_CELLS as usize] {
    let n = crate::tuning::HOLD_CELLS as usize;
    let freed = (crate::tuning::HOLD_CELLS - cells).clamp(0, crate::tuning::HOLD_CELLS) as usize;
    let mut open = [false; crate::tuning::HOLD_CELLS as usize];
    for &f in HOLD_KNOT_ORDER.iter().take(freed.min(n)) {
        open[f] = true;
    }
    open
}

/// 몸이 틀 당김: 당기는 마디 가운데 가장 늦게 시작한 것(시계가 가장 이른 것 — 가닥 둘이 잇따르면 새 가닥을 따른다)의 번호와 시계.
/// 순수 — 시험.
pub(super) fn hold_pull_of(v: &crate::world::hold::HoldView) -> Option<(usize, f32)> {
    v.knots
        .iter()
        .enumerate()
        .filter_map(|(k, kn)| kn.and_then(|kn| kn.pull).map(|t| (k, t)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

/// 이 마디의 모습(`HoldView`에서 — 마디가 아니면 없다).
fn knot_view(en: &Enemy, v: &crate::world::hold::HoldView) -> Option<crate::world::hold::KnotView> {
    let k = en.strand.filter(|_| en.grip_knot())?;
    v.knots.get(k as usize).copied().flatten()
}

/// 놓지 못한 실(0393)의 제 동작 — 다른 적의 길(`enemy_anim`)에 없는 것만:
/// - 몸: 놓인 뒤 `release`(제 빠르기로 끝까지) → `rest`(그 자세의 숨). 쉬는 동안 마디 k가 당기면 `pull_<k>`(당김 시계 그대로 —
///   1.0 = 가닥이 뻗는 틱). 지나온 수 · 휘청 · 2단계 전환 · 깨어남은 `enemy_anim`이 고른다(`wave` · `roots` · `hurt` · `rise` · `wake`).
/// - 마디: 다 펴진 뒤 `release`(펴진 지 `open_t`초 — 끝 자세에서 멈춘다). 당김 `hook` · 휘청 `hurt`는 `enemy_anim`.
fn hold_anim(
    en: &Enemy,
    v: &crate::world::hold::HoldView,
    e: &Entry,
) -> Option<(Option<usize>, f32)> {
    if en.taproot() {
        if !en.alive() {
            let a = e.pick(&["release"])?;
            let dur = e.duration(Some(a));
            return Some(match e.pick(&["rest"]) {
                Some(r) if en.dead_t >= dur => (Some(r), en.dead_t - dur),
                _ => (Some(a), en.dead_t.min(dur * 0.999)),
            });
        }
        if !matches!(
            en.state,
            EState::Idle | EState::Chase | EState::Return | EState::Recover { .. }
        ) {
            return None;
        }
        let (k, t) = hold_pull_of(v)?;
        let a = e.pick(&[HOLD_PULL[k]])?;
        return (t < e.duration(Some(a))).then_some((Some(a), t));
    }
    let k = knot_view(en, v).filter(|k| !k.grips)?;
    let a = e.pick(&["release"])?;
    Some((Some(a), k.open_t.min(e.duration(Some(a)) * 0.999)))
}

/// 조이기(0388 7절 · 몸 0389): 당기는 매듭은 제 동작 `pull`을 당김의 예고 시계대로(1.0 = 줄이 팽팽해지는 틱), 막 팽팽해진 줄의 양끝
/// 매듭은 그 뒤 튕겨 펴진다(`pull`의 1.0 … 끝). 쫓기 · 쉼 · 제자리일 때만 — 휘두름 · 휘청 · 2단계 전환이 먼저다.
fn knot_pull(en: &Enemy, w: &World, e: &Entry) -> Option<(Option<usize>, f32)> {
    let k = en.strand.filter(|_| en.knots() && en.alive())?;
    if !matches!(
        en.state,
        EState::Idle | EState::Chase | EState::Return | EState::Recover { .. }
    ) {
        return None;
    }
    let a = e.pick(&["pull"])?;
    let dur = e.duration(Some(a));
    if let Some(p) = w.knot.pulls.iter().find(|p| p.from == k) {
        return Some((
            Some(a),
            (p.t / crate::tuning::KNOT_PULL_TELE).min(1.0) * KNOT_PULL_SNAP,
        ));
    }
    let snapped = w.knot.snapped.iter().any(|&(x, y)| x == k || y == k);
    let left = dur - KNOT_PULL_SNAP;
    (snapped && w.knot.snap_t < left)
        .then(|| (Some(a), (KNOT_PULL_SNAP + w.knot.snap_t).min(dur * 0.999)))
}

/// `knot.glb`의 `pull`에서 줄이 팽팽해지는 초(Blender 스크립트 `tools/art/blender/knot.py`의 키와 같다).
pub(super) const KNOT_PULL_SNAP: f32 = 1.0;

/// 한 동작(`attack`·`slam`·`wave`)의 내리치는 열쇠(0073): (정점 = 다 들어 올린 초, 맞음 = 내리친 초).
/// Blender 스크립트(`tools/art/blender/<모델>.py`)의 키 시각과 같다 — 동작을 고치면 여기도. 표에 없으면 동작의 40%·50%.
pub(super) const STRIKE_KEYS: &[(&str, &str, f32, f32)] = &[
    ("root_husk", "attack", 0.5, 0.62),
    ("repeater", "attack", 0.5, 0.62), // 잔재의 동작 표 그대로(0234)
    ("gatekeeper", "slam", 0.9, 1.0),
    ("gatekeeper", "wave", 1.0, 1.12),
    ("shellback", "attack", 0.6, 0.72),
    ("pod", "plant", 0.45, 0.6),
    // 포자 버섯(0348): 0.5에 납작 웅크려 갓을 치켜들고 버틴다(부푸는 것은 `Enemy::body_scale`) → 0.62 위로 퐁(= 터지는 틱).
    ("sporecap", "attack", 0.5, 0.62),
    ("bellkeeper", "toll", 1.0, 1.12),
    ("bellkeeper", "slam", 0.9, 1.0),
    ("bellkeeper", "throw", 0.6, 0.7),
    ("mossward", "slam", 0.9, 1.0),
    // 껍질(0185): 0.5에 다 웅크리고 거기서 버틴다 — 맞음은 거의 같은 자세(풀기는 `recover`).
    ("mossward", "shell", 0.5, 0.55),
    // 권양지기(0234): 문지기의 두 발 표 + 갈고리(오른팔 내던지기)·추(두 팔로 들어 던지기).
    ("winchkeeper", "slam", 0.9, 1.0),
    ("winchkeeper", "wave", 1.0, 1.12),
    ("winchkeeper", "hook", 0.8, 0.9),
    ("winchkeeper", "hurl", 0.9, 1.0),
    // 고요한 사슴(0270 D): 뿔 쓸기 · 뒷발로 일어섰다 내려 딛기(앞발이 닿는 1.0).
    ("hushed_stag", "slam", 0.9, 1.0),
    ("hushed_stag", "rear", 0.9, 1.0),
    // 집 진 집게(0353): 집게발 쓸기 · 지붕 조각 던지기 · 숨기(집을 내려앉히고 2.5에 다 숨는다 — 거기서 버틴다) · 집째 돌기
    // (숨은 자세에서 감았다 1.0에 한 바퀴째가 닿는다).
    ("hermit", "slam", 0.9, 1.0),
    ("hermit", "throw", 0.6, 0.7),
    ("hermit", "shell", 2.5, 2.6),
    ("hermit", "spin", 1.0, 1.1),
    // 씨앗 굴리기(0353): 뒷발 차기(몸을 돌려 뒷발이 닿는 1.0).
    ("seedroller", "slam", 0.9, 1.0),
    // 고인 물의 뱀장어(0353): 물기(머리를 젖혔다 내리꽂는 1.0) · 꼬리로 둘레 쓸기 · 물 뿜기.
    ("eel", "slam", 0.9, 1.0),
    ("eel", "attack", 0.9, 1.0),
    ("eel", "plant", 0.45, 0.6),
    // 줄을 쥔 몸(0385): 당김(두 손을 높이 뻗어 쥐었다 1.12에 끌어내리며 젖힌다) · 줄 휘감아 쓸기(종지기의 꼴).
    ("ropeholder", "toll", 1.0, 1.12),
    ("ropeholder", "slam", 0.9, 1.0),
    // 소리 삼키는 달팽이(0385): 껍질 쓸기 · 내뱉는 고리(머리를 젖혀 부푼 껍질을 1.12에 내리누른다).
    ("snail", "slam", 0.9, 1.0),
    ("snail", "wave", 1.0, 1.12),
    // 떨림벌레(0385): 앞을 들어 종을 들었다 엎어 친다. 줄 매달이(0385): 두 팔을 머리 위로 뻗었다 긴 팔로 내리친다(잔재와 같은 박자).
    ("tremor", "attack", 0.5, 0.6),
    ("hanger", "attack", 0.5, 0.62),
    // 쥔 것(0387): 손바닥 내려치기(손째 젖혀 들었다 1.0에 내리친다) · 2단계 누르기(부푼 손등이 1.12에 바닥을 누른다).
    ("grasp", "slam", 0.9, 1.0),
    ("grasp", "wave", 1.0, 1.12),
    // 놓지 못한 실(0393): 지나온 수의 고리 · 솟는 줄(예고 `HOLD_ACT_TELE` 1.0), 마디의 당김(예고 `HOLD_PULL_TELE` 1.0 — 뻗는 틱 1.1).
    ("holdfast", "wave", 1.0, 1.12),
    ("holdfast", "roots", 1.0, 1.12),
    ("holdfast_knot", "hook", 1.0, 1.1),
    // 뿌리 뜯는 굴벌레(0387): 솟구침(땅속에서 모았다 1.0에 곧추 서서 치솟는다 — 휘두름 0.2초가 그 뒤를 튼다) · 물기(젖혔다 1.0에 내리꽂는다).
    ("borer", "attack", 0.9, 1.0),
    ("borer", "slam", 0.9, 1.0),
    // 마른 우물지기(0391): 양동이 휘두르기 · 내려찍는 고리 · 붓기 · 2단계 우물가 내려찍기.
    ("wellkeeper", "slam", 0.9, 1.0),
    ("wellkeeper", "wave", 1.0, 1.12),
    ("wellkeeper", "plant", 0.9, 1.0),
    ("wellkeeper", "rear", 0.9, 1.0),
    // 수액 찾는 사슴벌레(0391): 턱을 벌렸다 다물기 · 문 토막 던지기.
    ("sap_beetle", "slam", 0.9, 1.0),
    ("sap_beetle", "plant", 0.9, 1.0),
    // 다시 맺힌 매듭(0389): 곁의 휘두름(몸째 젖혀 감아올렸다 1.0에 휘감아 쓴다) · 빈 자리의 누르기(가라앉으며 등받이가 숙어 1.12에 쿵).
    ("knot", "slam", 0.9, 1.0),
    ("empty_seat", "wave", 1.0, 1.12),
    // 실 먹는 좀벌레(0389): 실가루 뿜기(앞몸을 쳐들어 젖혔다 1.0에 내밀며 뿜는다).
    ("moth", "plant", 0.9, 1.0),
    // 먼지 잔재(0391): 잔재의 동작 표 그대로. 뿌리벌레(0391): 앞을 들어 주둥이를 쳐들었다 0.42에 찌른다.
    ("dust_husk", "attack", 0.5, 0.62),
    ("root_weevil", "attack", 0.3, 0.42),
];

fn strike_keys(model: &str, a: Option<usize>, e: &Entry) -> (f32, f32) {
    let Some(i) = a else { return (0.0, 0.0) };
    let name = e.model.anims[i].name.as_str();
    STRIKE_KEYS
        .iter()
        .find(|(m, n, _, _)| *m == model && *n == name)
        .map(|&(_, _, p, h)| (p, h))
        .unwrap_or_else(|| {
            let d = e.duration(a);
            (d * 0.4, d * 0.5)
        })
}

/// 예고가 다 들어 올리는 진행(0073): 예고의 이만큼에서 정점에 닿고, 그 뒤는 버팀.
pub(crate) const WINDUP_REACH: f32 = 0.6;
/// 마지막 내리침(초) — 정점 → 맞음. 이 동안은 이미 늦다(KB: 적의 공격 자체는 빠르고 짧게).
pub(crate) const WINDUP_SNAP: f32 = 0.08;

/// 예고 `t`초(길이 `dur`)의 동작 시각: 들어 올림(천천히 들어가고 멈추게) → 정점에서 버팀 → 마지막 `WINDUP_SNAP` 동안 내리침.
pub(super) fn windup_clock(t: f32, dur: f32, lift: f32, peak: f32, impact: f32) -> f32 {
    let snap = WINDUP_SNAP.min(dur * 0.25);
    let reach = (lift * WINDUP_REACH).min(dur - snap);
    if t < reach {
        // 천천히 들어가고 천천히 멈춘다(smoothstep) — 들기 전 움츠림(동작 앞쪽 키)이 눈에 남게. 처음엔 빠르게 들었더니 움츠림이 3프레임에 지나갔다.
        let u = t / reach.max(1e-3);
        peak * u * u * (3.0 - 2.0 * u)
    } else if t < dur - snap {
        peak
    } else {
        let u = ((t - (dur - snap)) / snap).clamp(0.0, 1.0);
        peak + (impact - peak) * u
    }
}

/// 버팀(0073): 예고에서 정점에 닿은 뒤 흐른 초(아니면 None). 이 동안 몸이 떨리고, 닿는 순간 눈·핵이 한 번 번쩍인다 —
/// 바닥 예고 그림이 없어도 몸으로 읽히게.
fn windup_hold(en: &Enemy) -> Option<f32> {
    let EState::Tele { t } = en.state else {
        return None;
    };
    let start = en.lift_dur().max(1e-3) * WINDUP_REACH;
    (t >= start).then_some(t - start)
}

/// 다리 돌림이 따라가는 빠르기(1/초).
const LEG_TURN_RATE: f32 = 12.0;
/// 고개가 따라가는 빠르기 · 고개의 돌림을 나누는 뼈와 몫(합 1, 0390 8절).
const GAZE_RATE: f32 = 10.0;
const GAZE_SHARE: [(&str, f32); 3] = [
    ("mixamorig:Spine2", 0.2),
    ("mixamorig:Neck", 0.3),
    ("mixamorig:Head", 0.5),
];
/// 제 손을 내려다볼 때(0392 7절) 뼈마다의 덧돌림(라디안 — 다 들었을 때, 모델 공간의 x · y · z 축 차례로): 위팔을 앞으로, 아래팔을 접어
/// 가슴 앞 가운데로, 손바닥을 위로, 목 · 머리를 숙인다. 값은 화면으로 맞췄다(헤드리스 — 도착 직후의 한 장).
const HAND_RATE: f32 = 9.0;
pub(super) const HAND_TURNS: [(&str, Vec3); 6] = [
    ("mixamorig:LeftArm", Vec3::new(-0.55, -0.3, 0.0)),
    ("mixamorig:LeftForeArm", Vec3::new(-1.3, -0.95, 0.0)),
    ("mixamorig:LeftHand", Vec3::new(0.0, 0.0, -1.2)),
    ("mixamorig:Spine2", Vec3::new(0.08, 0.0, 0.0)),
    ("mixamorig:Neck", Vec3::new(0.22, 0.08, 0.0)),
    ("mixamorig:Head", Vec3::new(0.34, 0.1, 0.0)),
];
/// 한 뼈의 덧돌림: 든 몫 `k`만큼, x(앞뒤로 들기 · 숙이기) → z(손목 돌리기) → y(안팎으로) 차례.
pub(super) fn hand_turn(turn: Vec3, k: f32) -> Quat {
    Quat::from_rotation_y(turn.y * k)
        * Quat::from_rotation_z(turn.z * k)
        * Quat::from_rotation_x(turn.x * k)
}
/// 겨눈 자세에서 서기로 섞는 초(보통은 `gait::BLEND`).
const AIM_BLEND: f32 = 0.35;

/// 휘청 기울기(가장 큰 각, 라디안). 세기 1(가장 멀리 미끄러진 적)이 이만큼 꺾인다.
const LEAN_MAX: f32 = 0.6;
/// 비틀비틀 작은 원 흔들림(라디안).
const DIZZY: f32 = 0.1;

/// 휘청 몸짓: 머리가 기우는 쪽(XZ) × 각(라디안). 버스가 급정거할 때처럼 발은 바닥에 끌리고 몸은 미끄러지는 쪽으로 꺾인다 —
/// 빠르게 기울었다 앞뒤로 두어 번 흔들리며 잦아들고(감쇠 진동), 휘청이 끝날 때까지 작게 원을 그린다(`left` 1 → 0이면 사라짐).
/// `sway` = 쏟아진 쪽 × 세기, `t` = 그때부터 지난 초, `clock` = 원 흔들림 위상.
pub fn lean(sway: Vec3, t: f32, clock: f32, left: f32) -> Vec3 {
    let k = sway.length();
    if k < 1e-4 {
        return Vec3::ZERO;
    }
    let dir = sway / k;
    // 감쇠 진동(초당 두 번): 0.125초에 가장 크게(≈ 0.7), 0.375초에 반대로 한 번, 1초면 거의 선다.
    let swing = (-3.0 * t).exp_d() * (std::f32::consts::TAU * 2.0 * t).sin_d();
    let (s, c) = (clock * 9.0).sin_cos_d();
    dir * (LEAN_MAX * k * swing) + vec3(c, 0.0, s) * (DIZZY * left)
}

/// 실 거미(Stage 7 QA 6단계 ①)의 몸 돌림과 몸의 바깥쪽(수평 단위 벡터): 서 있는 벽의 낯(`lift` > 0)이면 배를 낯에 대고(등 = 벽의
/// 걷는 쪽 −`dir`) 걷는 쪽을 앞으로, 바닥이면 보는 쪽(`None` — 여느 몸처럼 `facing`). 오르는 동안(`up` > 0)은 첫 `SPIDER_TURN` 몫에
/// 머리를 위로 세운다 — 등은 벽이면 벽 바깥, 바닥이면 카메라 쪽(`eye`)이라 오르는 몸이 화면에서 납작하게 보이지 않는다.
fn spider_turn(
    pc: &crate::enemy::Perch,
    w: &World,
    p: Vec3,
    facing: f32,
    ahead: Vec3,
    eye: Vec3,
) -> (Option<Quat>, Vec3) {
    let wall = match pc.on {
        crate::enemy::Strand::Wall(k) => w.seam.walls.get(k).filter(|_| pc.lift > 0.0),
        crate::enemy::Strand::Bridge(_) | crate::enemy::Strand::Channel(_) => None,
    };
    let out = match wall {
        Some(wl) => -wl.dir,
        None => vec3(eye.x - p.x, 0.0, eye.z - p.z).normalize_or(Vec3::Z),
    };
    let walk = wall.map(|_| face_basis(out, ahead));
    if pc.up <= 0.0 {
        return (walk, out);
    }
    let k = (pc.up / SPIDER_TURN).clamp(0.0, 1.0);
    let k = k * k * (3.0 - 2.0 * k);
    let from = walk.unwrap_or_else(|| Quat::from_rotation_y(facing));
    (Some(from.slerp(face_basis(out, Vec3::Y), k)), out)
}

/// 몸의 위(+Y)를 `top`으로, 앞(+Z)을 `ahead`(위에 수직인 몫)로 돌리는 돌림.
fn face_basis(top: Vec3, ahead: Vec3) -> Quat {
    let f = (ahead - top * ahead.dot(top)).normalize_or(Vec3::Z);
    Quat::from_mat3(&Mat3::from_cols(top.cross(f), top, f))
}

/// 상자 몸 + 작은 코. `dir`은 바라보는 단위 벡터(XZ). `tilt`는 발(바닥 가운데)을 축으로 몸 전체를 기울인다.
fn actor(p: Vec3, dir: Vec3, r: f32, h: f32, col: Color, shade: f32, tilt: Quat) {
    let body = vec3(r * 2.0, h, r * 2.0);
    let center = p + Vec3::Y * (h * 0.5);
    shaded_box_rot(center, body, col, shade, tilt, p);
    box_wires(center, body, Color::new(0.05, 0.05, 0.05, 1.0), tilt, p);
    shaded_box_rot(
        p + dir * (r + 0.1) + Vec3::Y * (h * 0.8),
        vec3(0.2, 0.2, 0.2),
        Color::new(0.1, 0.1, 0.1, 1.0),
        shade,
        tilt,
        p,
    );
}

/// 맞은 순간 방랑자의 몸이 희게 뜨는 시간(초, 로직 시계 — 히트스톱 동안은 멈춰 있어 실제로는 그만큼 더 길다).
const HURT_WHITE: f32 = 0.05;

/// 던진 무기(0158 G2)가 도는 빠르기(rad/s)와 손에 든 때보다 크게 보이는 배(날아가는 것은 작게 읽힌다).
pub(super) const BLADE_SPIN: f32 = 26.0;

const BLADE_SCALE: f32 = 1.25;
/// 던진 창(0274 ②b)을 그리는 배 — 손에 든 것과 같은 크기(창은 길어 날아가도 읽힌다).
const JAVELIN_SCALE: f32 = 1.0;

/// 줍기·상자 열기 몸짓의 길이(초, 0196 — 앱이 이만큼 흐르면 그친다).
pub const PICKUP_CLIP: f32 = 0.9;
/// 장치 당기기 몸짓의 길이(초, 0197).
pub const PULL_CLIP: f32 = 0.65;
/// 몸의 선행 — 마디 쪽으로 손을 뻗는 몸짓의 길이(초, 0386 8절).
pub const REACH_CLIP: f32 = 0.6;
/// 몸의 반응 — 빈 자리 앞에서 고개를 들었다 숙이는 몸짓의 길이(초, 0388 10.7).
pub const BOW_CLIP: f32 = 0.8;

/// 고개 숙임의 몸 돌림(Stage 7 QA 6단계 ③): 문을 보고 선 방랑자는 쿼터뷰 카메라에 등을 보여 고개가 두건에 가렸다 — 몸짓 동안 몸을
/// 카메라 쪽에서 이만큼(라디안) 비낀 옆모습으로 돌린다(정면이면 숙인 고개가 겹쳐 줄고, 옆에 가까울수록 숙임이 실루엣으로 읽힌다).
/// 처음 `BOW_TURN_IN`초에 돌고 끝 `BOW_TURN_OUT`초에 돌아온다(몸짓의 길이 · 한 번 · 입력이 끊는 규칙은 그대로 — 그림만).
pub const BOW_SIDE: f32 = 1.13;
pub const BOW_TURN_IN: f32 = 0.2;
pub const BOW_TURN_OUT: f32 = 0.16;

/// 고개 숙임 몸짓의 `at`초에 몸을 더 돌리는 각(라디안): 보는 쪽 `facing`에서 카메라 쪽 방위 `to_cam` ± `BOW_SIDE` 가운데 가까운
/// 쪽으로, 들어가고 나오는 몫만큼(순수 — 시험 있음).
pub fn bow_turn(at: f32, facing: f32, to_cam: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    let wrap = |a: f32| (a + PI).rem_euclid(TAU) - PI;
    let a = wrap(to_cam + BOW_SIDE - facing);
    let b = wrap(to_cam - BOW_SIDE - facing);
    let turn = if a.abs() <= b.abs() { a } else { b };
    let ease = |k: f32| {
        let k = k.clamp(0.0, 1.0);
        k * k * (3.0 - 2.0 * k)
    };
    let k = ease(at / BOW_TURN_IN).min(ease((BOW_CLIP - at) / BOW_TURN_OUT));
    turn * k
}

/// 손으로 하는 일의 몸짓 길이(초) — 모르는 이름은 0(바로 그친다).
pub fn gesture_len(name: &str) -> f32 {
    match name {
        "pickup" => PICKUP_CLIP,
        "pull" => PULL_CLIP,
        "reach" => REACH_CLIP,
        "bow_head" => BOW_CLIP,
        _ => 0.0,
    }
}

/// 부푸는 포자 버섯의 몸빛(0346 → 0348): 부푼 몫 `k`만큼 포자 빛(누런 풀빛)으로 익는다 — 터질 때가 가깝다. 갓을 코드로 그리던 때의
/// 빛을 모델의 몸빛으로 옮긴 것(안개 `overlays::spore_clouds`와 같은 빛깔 쪽).
fn ripe_tint(ash: Color, k: f32) -> Color {
    const RIPE: [f32; 3] = [1.35, 1.4, 0.8];
    let mix = |a: f32, m: f32| a * (1.0 + (m - 1.0) * k);
    Color::new(
        mix(ash.r, RIPE[0]),
        mix(ash.g, RIPE[1]),
        mix(ash.b, RIPE[2]),
        1.0,
    )
}

/// 다시 맺힌 기억의 몸빛(0392 9절 8): 잿빛 보정에 실의 빛(`MEMORY_TINT`)을 곱한다 — 몸 · 동작은 지나온 문지기 그대로다.
fn memory_tint(ash: Color) -> Color {
    let [r, g, b] = crate::tuning::MEMORY_TINT;
    Color::new(ash.r * r, ash.g * g, ash.b * b, 1.0)
}

/// 언 적의 몸빛(0270 C5): 잿빛 보정(`enemy_tint`)을 밝은 서리 빛(`status::INK` 서리 × `ICE_LIFT`) 쪽으로 `ICE_TINT`만큼 — 빨강은 덜,
/// 초록·파랑은 더, 밝기는 잿빛보다 위(바닥에서 떠 보여야 한다, 0170).
fn frozen_tint(ash: Color) -> Color {
    let [r, g, b] = crate::status::INK[crate::status::Kind::Frost.slot().unwrap_or(6)];
    let ice = |a: f32, c: f32| a + (c * ICE_LIFT - a) * ICE_TINT;
    Color::new(ice(ash.r, r), ice(ash.g, g), ice(ash.b, b), 1.0)
}

impl Renderer {
    /// 쥔 것(0387)의 손가락 `finger_<k>`마다 펴진 몫(0 = 쥠 … 1 = 다 폄): 줄을 쥔 손가락은 마디의 닳음만큼 `GRASP_LOOSEN`까지 들썩이고,
    /// 다 닳아 펴지면 끝까지 — 몫은 `GRASP_OPEN_RATE`로 부드럽게 따라간다(다시 쥐면 오므린다). 줄의 손가락 번호(`Root::finger`)와 모델의
    /// 손가락은 마디의 방위로 잇는다(`grasp_finger_at`).
    fn grasp_fingers(&mut self, en: &Enemy, w: &World) -> [f32; crate::tuning::GRASP_FINGERS] {
        use crate::tuning::{GRASP_FINGERS, GRASP_KNOT_WEAR};
        let mut want = [0.0; GRASP_FINGERS];
        if en.alive() {
            for r in &w.roots {
                let Some(i) = r.finger else { continue };
                let wear = en.fingers.get(i as usize).copied().unwrap_or(0);
                want[grasp_finger_at(r.knot - en.pos)] = if wear <= 0 {
                    1.0
                } else {
                    GRASP_LOOSEN * (1.0 - wear as f32 / GRASP_KNOT_WEAR as f32).clamp(0.0, 1.0)
                };
            }
        } else {
            want = [1.0; GRASP_FINGERS];
        }
        let k = 1.0 - (-GRASP_OPEN_RATE * get_frame_time()).exp_d();
        for (o, t) in self.grasp_open.iter_mut().zip(want) {
            *o += (t - *o) * k;
        }
        self.grasp_open
    }

    /// 놓지 못한 실(0393)의 마디 `en`의 손가락 `finger_<k>`마다 들린 몫(0 = 바닥을 짚음 … 1 = 다 들림): 풀린 칸마다 하나
    /// (`knot_open_of`), 다 펴진 마디는 셋 다 — 몫은 `GRASP_OPEN_RATE`로 부드럽게 따라간다(싸움을 다시 세워 칸이 차면 다시 짚는다).
    fn knot_fingers(&mut self, en: &Enemy) -> [f32; crate::tuning::HOLD_CELLS as usize] {
        let Some(slot) = en.strand.and_then(|k| self.hold_open.get_mut(k as usize)) else {
            return [0.0; crate::tuning::HOLD_CELLS as usize];
        };
        let want = knot_open_of(if en.alive() { en.hp } else { 0 });
        let k = 1.0 - (-GRASP_OPEN_RATE * get_frame_time()).exp_d();
        for (o, w) in slot.iter_mut().zip(want) {
            *o += (f32::from(u8::from(w)) - *o) * k;
        }
        *slot
    }
}

/// 곧게 선 삼베 줄(0400): `foot`에서 `len` m 위로, 반지름 `r`. 지형의 종줄(`overhead::rope_mesh`)과 같은 그림이고 빛을 받는다 — 옛 상자는
/// 제 빛으로 밝아 번짐까지 얻어 노란 막대로 보였다. 땅에 선 줄보다 조금 밝다: 줄 끝에 적이 있다는 것이 멀리서도 읽혀야 한다.
fn hemp(foot: Vec3, len: f32, r: f32, lights: &[Light], fade: bool) {
    let h = crate::overhead::HEMP;
    let col = Color::new(h.r * HEMP_ACTOR, h.g * HEMP_ACTOR, h.b * HEMP_ACTOR, 1.0);
    let p = crate::overhead::rope_mesh(&[(foot, r), (foot + Vec3::Y * len, r)], col, lights, fade);
    draw_mesh(&Mesh {
        vertices: p.verts,
        indices: p.idx,
        texture: None,
    });
}
const HEMP_ACTOR: f32 = 2.4;
