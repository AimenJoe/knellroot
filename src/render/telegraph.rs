//! 바닥 예고(모양마다 옅은 면 + 테두리, nail 0186~0188)와 적 발밑의 것들(그림자·퍼지는 고리·뿌리 가시·엘리트 표지).
use super::*;
use crate::det::Det;
use crate::enemy::BeatCue;

/// 예고 색(붉은 계열 하나 — 붉은색은 위험에만, 그림 팔레트에는 없다).
pub(super) const TELE: Color = Color::new(0.85, 0.15, 0.1, 1.0);

/// 예고 잉크(채움 = 테두리) 투명도. 0.42 채움 + 0.7 테두리(겹쳐 더 진함)에서 내렸다(2026-11-07, 사장 "더 옅게").
/// 더 내리면 밝은 돌바닥에서 다 찬 순간이 흐려진다 — 그때는 투명도가 아니라 테두리 굵기·잉크 색으로 보강(KB color-vision-check).
const TELE_A: f32 = 0.3;
/// 테두리 띠(·가운데 X · 박자 표지)의 투명도(0357, 사장 2026-12-09 "응 3, 4번도 진행해"): 넓은 면(바탕 · 채움)은 위의 옅은 값
/// 그대로 두고 **테만** 진하게 — 붉은 잉크 0.21이 밝은 바닥에서 "적갈색 깔개"로 묻혔다(색이 아니라 밝기 차가 모양을 세운다,
/// KB color-vision-check · nail 0326). 띠는 덮는 넓이가 작아 싸움을 가리지 않는다. 기본 설정(50%)에서 0.75 × 5/7 ≈ 0.54.
/// 그래서 다 찬 순간의 채움은 테보다 옅다 — "다 찼다"는 채움의 앞이 테 안쪽에 닿는 것으로 읽는다.
const TELE_EDGE_A: f32 = 0.75;
/// 설정 "공격 예고"(0074)의 이 값에서 위 투명도 그대로(70%). 기본 50%면 0.3 × 5/7 ≈ 0.21.
pub(super) const TELLS_BASE: f32 = 0.7;
/// 수레·남는 엘리트의 예고(몸의 준비 동작이 없다)는 설정이 낮아도 이만큼은 보인다 — 끄면(0) 안 그린다(0269).
pub(super) const TELLS_FLOOR: f32 = 0.6;

/// 예고 면 전체에 깔린 바탕(어디까지인지만).
const TELE_BASE_A: f32 = 0.04;
/// 못 받는 공격의 가운데 X(1px 선이라 테와 같은 진하기 — 0357).
const TELE_MARK_A: f32 = TELE_EDGE_A;
/// 테두리 띠 폭(m) — `Drape::ring`과 같다. 채움은 이 안쪽까지만.
pub(super) const TELE_RING_W: f32 = 0.12;
/// 띠(돌진 · 갈고리)의 먼 마구리 굵기(m, 0338): 길의 끝은 테보다 굵은 가로대 — 옅은 잉크 · 낮은 내부 해상도에서도 "여기까지"가
/// 모양으로 남는다(투명도를 올리지 않는다 — 다 찬 순간이 한 덩어리여야 한다).
pub(super) const TELE_LANE_END_W: f32 = 0.36;

/// 테 바로 **바깥**의 어두운 테두리(0400 QA): 폭(m) · 빛깔. 밝은 바닥에서는 붉은 테의 밝기가 바닥과 비슷해 흑백 · 적록 색약의 눈에
/// 모양이 사라졌다 — 어두운 금 하나가 어느 바닥에서나 밝기 차를 만든다(어두운 바닥에서는 바닥에 묻혀 전과 같다). 안쪽에 두지 않는다:
/// 채움의 앞이 테에 닿는 순간이 "다 찼다"라(0357), 그 사이에 금이 있으면 닿지 않는다.
pub(super) const TELE_RIM_W: f32 = 0.1;
const TELE_RIM: Color = Color::new(0.03, 0.02, 0.03, 0.85);

/// 뿌리 기둥(0133): 높이(m)·가라앉는 초·빛깔(보라 뿌리 — 몸빛이 아니라 뿌리라 각지게, 0037).
pub(super) const ROOT_PILLAR_H: f32 = 1.5;

pub(super) const ROOTS_SINK: f32 = 0.6;

pub(super) const ROOT_PILLAR: Color = Color::new(0.24, 0.16, 0.30, 1.0);

pub(super) const ROOT_PILLAR_TIP: Color = Color::new(0.42, 0.30, 0.52, 1.0);

/// 엘리트 발밑 표지(0112): 옅은 뼈빛 — 예고의 붉은빛·플레이어 표지(금·민트·호박)와 겹치지 않는다.
pub(super) const ELITE_MARK: Color = Color::new(0.92, 0.88, 0.78, 0.5);

/// 바닥 예고 하나: 옅은 면 + 테두리, 채움이 자라 테두리에 닿는 순간 공격. 원판·부채꼴·고리는 가운데부터, 띠는 가운데 줄에서 양옆으로.
/// 2026-11-06: 바닥 높낮이를 따라 접어 그린다(`Drape`) — 낮은 곳의 적이 높은 곳으로 치면 예고가 높은 땅 속에 묻혀 안 보였다.
pub(super) fn telegraph(
    d: &Drape,
    p: Vec3,
    facing: f32,
    k: f32,
    shape: TeleShape,
    ink_mul: f32,
    timing: bool,
) {
    // 줄지은 원(0133 뿌리 기둥): 원 하나하나를 같은 규칙으로(원 = 피할 것).
    if let TeleShape::Row { n, r, step, start } = shape {
        let (sn, cs) = facing.sin_cos_d();
        let dir = vec3(sn, 0.0, cs);
        for i in 0..n {
            let c = p + dir * (start + i as f32 * step);
            telegraph(d, c, facing, k, TeleShape::Disc { r }, ink_mul, timing);
        }
        return;
    }
    rim(d, p, facing, shape, ink_mul);
    if !timing {
        return telegraph_density(d, p, facing, k, shape, ink_mul);
    }
    // 2026-11-07(사장 "더 옅게, 싸움에 방해되지 않게"): nail 0186·0196 꼴 — 채움과 테두리는 같은 색(0357부터 테만 진하게 `TELE_EDGE_A`),
    // 채움은 테두리 띠 안쪽까지만 자라 겹치지 않는다(겹치면 그 자리만 진해져 "다 찬 순간"이 안 온다), 바탕은 아주 옅게.
    let bg = with_a(TELE, TELE_BASE_A * ink_mul);
    let ink = with_a(TELE, (TELE_A * ink_mul).min(1.0));
    let edge = with_a(TELE, (TELE_EDGE_A * ink_mul).min(1.0));
    let inner = |r: f32| (r - TELE_RING_W).max(0.0);
    match shape {
        TeleShape::Disc { r } => {
            d.sector(p, inner(r), facing, 360.0, bg);
            d.sector(p, inner(r) * k, facing, 360.0, ink);
            d.ring(p, r, facing, 360.0, edge);
        }
        TeleShape::Sector { r, arc } => {
            d.sector(p, inner(r), facing, arc, bg);
            d.sector(p, inner(r) * k, facing, arc, ink);
            d.ring(p, r, facing, arc, edge);
        }
        TeleShape::Lane { len, w } => {
            let (s, c) = facing.sin_cos_d();
            let dir = vec3(s, 0.0, c);
            // 띠도 원판과 같은 꼴(0338): 굵기 있는 테 + 그 안쪽까지만 자라는 채움 — 테가 길의 끝과 "다 찬 순간"을 말한다.
            let (il, iw) = lane_inner(len, w);
            let from = p + dir * TELE_RING_W;
            d.lane(from, dir, il, iw, bg);
            d.lane(from, dir, il, iw * k, ink);
            d.lane_border(p, dir, len, w, TELE_RING_W, TELE_LANE_END_W, edge);
        }
        TeleShape::Ring { r } => {
            d.sector(p, inner(r), facing, 360.0, bg);
            d.ring(p, inner(r) * k, facing, 360.0, ink);
            d.ring(p, r, facing, 360.0, edge);
            // 패링으로 못 받는다 = 가운데 X(색이 아니라 모양으로, nail 0187 · KB timing-parry).
            let mark = with_a(TELE, (TELE_MARK_A * ink_mul).min(1.0));
            let x = r.min(2.0) * 0.45;
            d.line(p + vec3(-x, 0.0, -x), p + vec3(x, 0.0, x), mark);
            d.line(p + vec3(-x, 0.0, x), p + vec3(x, 0.0, -x), mark);
        }
        TeleShape::Row { .. } => {}
    }
}

/// 예고의 바깥 테두리(`TELE_RIM`) — 테와 겹치지 않게 그 밖에만.
fn rim(d: &Drape, p: Vec3, facing: f32, shape: TeleShape, ink_mul: f32) {
    let ink = with_a(TELE_RIM, (TELE_RIM.a * ink_mul).min(1.0));
    let w = TELE_RIM_W;
    match shape {
        TeleShape::Disc { r } | TeleShape::Ring { r } => d.band(p, r, r + w, facing, 360.0, ink),
        TeleShape::Sector { r, arc } => {
            d.band(p, r, r + w, facing, arc, ink);
            // 옆변: 부채꼴 밖으로 반 폭 비켜서.
            for s in [-1.0f32, 1.0] {
                let (sn, cs) = (facing + s * arc.to_radians() * 0.5).sin_cos_d();
                let out = vec3(cs, 0.0, -sn) * (s * w * 0.5);
                d.lane(p + out, vec3(sn, 0.0, cs), r + w, w, ink);
            }
        }
        TeleShape::Lane { len, w: wide } => {
            let (sn, cs) = facing.sin_cos_d();
            let dir = vec3(sn, 0.0, cs);
            d.lane_border(p - dir * w, dir, len + w * 2.0, wide + w * 2.0, w, w, ink);
        }
        // 줄지은 원은 원 하나하나가 제 테두리를 긋는다.
        TeleShape::Row { .. } => {}
    }
}

/// 띠의 테 안쪽(0338): (길이, 폭) — 가까운 마구리 · 두 변의 굵기(`TELE_RING_W`)와 먼 마구리(`TELE_LANE_END_W`)를 뺀 채움의 자리.
/// 테보다 가는 · 짧은 띠는 0.
pub(super) fn lane_inner(len: f32, w: f32) -> (f32, f32) {
    let end = TELE_LANE_END_W.min(len * 0.5);
    (
        (len - TELE_RING_W - end).max(0.0),
        (w - TELE_RING_W * 2.0).max(0.0),
    )
}

/// 타이밍을 끈 바닥 예고(0128, 사장 "공격 지점에 색의 농도가 짙어지는 식, 정해진 농도가 되었을 때 히트"): 자라는 앞이 없다 —
/// 자리 전체가 옅게(`TELE_DENSITY_START`)에서 테두리와 같은 농도로 짙어지고, 그 농도에 닿는 틱에 맞는다. 밝기 차이는 비율로만 보여
/// 닿는 순간을 정확히 잴 수 없다(KB melee-light… "진하기만 오르는 채움은 끝 느낌이 없다") — 그래서 "언제"는 몸이 맡는다.
fn telegraph_density(d: &Drape, p: Vec3, facing: f32, k: f32, shape: TeleShape, ink_mul: f32) {
    let a = TELE_A * ink_mul * (TELE_DENSITY_START + (1.0 - TELE_DENSITY_START) * k);
    let ink = with_a(TELE, a.min(1.0));
    let edge = with_a(TELE, (TELE_EDGE_A * ink_mul).min(1.0));
    let inner = |r: f32| (r - TELE_RING_W).max(0.0);
    match shape {
        TeleShape::Disc { r } => {
            d.sector(p, inner(r), facing, 360.0, ink);
            d.ring(p, r, facing, 360.0, edge);
        }
        TeleShape::Sector { r, arc } => {
            d.sector(p, inner(r), facing, arc, ink);
            d.ring(p, r, facing, arc, edge);
        }
        TeleShape::Lane { len, w } => {
            let (s, c) = facing.sin_cos_d();
            let dir = vec3(s, 0.0, c);
            let (il, iw) = lane_inner(len, w);
            d.lane(p + dir * TELE_RING_W, dir, il, iw, ink);
            d.lane_border(p, dir, len, w, TELE_RING_W, TELE_LANE_END_W, edge);
        }
        TeleShape::Ring { r } => {
            // 둘레 고리(울림·뿌리 파동)는 반지름 9m라 다 짙어지면 화면을 덮는다 — 채움은 반만 짙게, 테두리는 그대로.
            d.sector(p, inner(r), facing, 360.0, with_a(TELE, ink.a * 0.5));
            d.ring(p, r, facing, 360.0, edge);
            let mark = with_a(TELE, (TELE_MARK_A * ink_mul).min(1.0));
            let x = r.min(2.0) * 0.45;
            d.line(p + vec3(-x, 0.0, -x), p + vec3(x, 0.0, x), mark);
            d.line(p + vec3(-x, 0.0, x), p + vec3(x, 0.0, -x), mark);
        }
        TeleShape::Row { .. } => {}
    }
}

/// 박자 표지(0289 4 — `BeatCue`): 바닥 예고에 덧그리는 모양 — 색은 예고와 같은 잉크(빨강 하나, 모양으로 가른다 0150). 늦음 = 테두리
/// 안쪽에 `BEAT_LATE_GAP` m 들어온 둘째 테("두 겹 = 한 박 더 버틴다"), 빠름 = 테두리를 가로지르는 짧은 금 셋(띠는 가로 금 셋).
/// 고리 · 줄지은 원(받지 못하는 파동 · 뿌리)은 박자를 굴리지 않아 표지가 없다.
fn beat_mark(d: &Drape, p: Vec3, facing: f32, shape: TeleShape, cue: BeatCue, ink_mul: f32) {
    // 둘째 테 · 금은 테와 같은 진하기(0357).
    let ink = with_a(TELE, (TELE_EDGE_A * ink_mul).min(1.0));
    let inner = |r: f32| (r - TELE_RING_W - BEAT_LATE_GAP).max(0.1);
    // 부채꼴 · 원판의 테를 가로지르는 금(바라보는 쪽 둘레에 셋 — 원판은 앞 반원에).
    let ticks = |r: f32, arc: f32| {
        for i in 0..3 {
            let yaw = facing + ((i as f32 - 1.0) * arc.min(180.0) / 3.0).to_radians();
            let (s, c) = yaw.sin_cos_d();
            let dir = vec3(s, 0.0, c);
            d.line(
                p + dir * (r - BEAT_TICK),
                p + dir * (r + BEAT_TICK * 0.5),
                ink,
            );
        }
    };
    match (shape, cue) {
        (TeleShape::Disc { r }, BeatCue::Late) => d.ring(p, inner(r), facing, 360.0, ink),
        (TeleShape::Sector { r, arc }, BeatCue::Late) => d.ring(p, inner(r), facing, arc, ink),
        (TeleShape::Lane { len, w }, BeatCue::Late) => {
            // 띠의 둘째 테(0338): 바깥 테에서 `BEAT_LATE_GAP` 들어온 굵기 있는 테 — 너무 가는 띠는 옛 가는 선.
            let (s, c) = facing.sin_cos_d();
            let dir = vec3(s, 0.0, c);
            let inset = TELE_RING_W + BEAT_LATE_GAP;
            // 먼 쪽은 굵은 마구리(`TELE_LANE_END_W`)에서 같은 틈만큼 — 겹치면 그 자리만 진해진다.
            let far = TELE_LANE_END_W.min(len * 0.5) + BEAT_LATE_GAP;
            let (l2, w2) = (len - inset - far, w - inset * 2.0);
            if l2 > TELE_RING_W * 2.0 && w2 > TELE_RING_W * 2.0 {
                d.lane_border(p + dir * inset, dir, l2, w2, TELE_RING_W, TELE_RING_W, ink);
            } else {
                d.lane_edge(p, dir, len, w * 0.55, ink);
            }
        }
        (TeleShape::Disc { r }, BeatCue::Quick) => ticks(r, 180.0),
        (TeleShape::Sector { r, arc }, BeatCue::Quick) => ticks(r, arc),
        (TeleShape::Lane { len, w }, BeatCue::Quick) => {
            let (s, c) = facing.sin_cos_d();
            let dir = vec3(s, 0.0, c);
            let side = vec3(c, 0.0, -s) * (w * 0.5);
            for f in [0.25, 0.5, 0.75] {
                let at = p + dir * (len * f);
                d.line(at - side, at + side, ink);
            }
        }
        (TeleShape::Ring { .. } | TeleShape::Row { .. }, BeatCue::Late | BeatCue::Quick) => {}
    }
}

/// 늦음 표지의 둘째 테가 테두리에서 들어온 거리(m) · 빠름 표지의 금 길이(m).
const BEAT_LATE_GAP: f32 = 0.25;
const BEAT_TICK: f32 = 0.45;

/// 타이밍을 끈 예고가 처음 보이는 농도(다 찬 농도의 몫).
const TELE_DENSITY_START: f32 = 0.15;

pub(super) fn ground_marks(v: &View, w: &World, alpha: f32) {
    // 바닥 예고·그림자(배우보다 먼저).
    for en in &w.enemies {
        if !en.alive() {
            continue;
        }
        let p = en.prev.lerp(en.pos, alpha);
        let drape = Drape {
            ground: w.ground.as_ref(),
        };
        drape.shadow(p, en.radius * 1.2);
        if let Some((k, shape)) = en.telegraph() {
            if v.tells > 0.0 {
                // 심은 원판(꼬투리, 0120)은 몸이 아니라 심은 자리에.
                let at = en.tele_at().unwrap_or(p);
                telegraph(
                    &drape,
                    at,
                    en.facing,
                    k,
                    shape,
                    v.tells / TELLS_BASE,
                    v.tell_timing,
                );
                // 박자 표지(0289 4): 박자가 바뀐 공격은 예고 첫 틱부터 — 늦음 = 안쪽 테, 빠름 = 테를 가로지르는 금.
                if let Some(cue) = en.beat_cue() {
                    beat_mark(&drape, at, en.facing, shape, cue, v.tells / TELLS_BASE);
                }
                // 덧그릴 모양(0270 D — 내려 딛기의 뿌리 줄: 한 줄 또는 세 줄 부채꼴).
                for (yaw, more) in en.tele_more() {
                    telegraph(
                        &drape,
                        at,
                        en.facing + yaw,
                        k,
                        more,
                        v.tells / TELLS_BASE,
                        v.tell_timing,
                    );
                }
            }
        }
        // 아래 셋은 공격 자체(퍼지는 고리·솟는 뿌리 줄·날아가는 갈고리) — 예고 설정과 상관없이 늘 그린다(0074·0269).
        wave_rings(en, p, &drape);
        root_spikes(en, p, &drape);
        // 놓지 못한 실(0392 5절)의 가닥은 쇠사슬이 아니다 — `props::hold_threads`가 그린다.
        if !en.grip_knot() {
            hook_chain(en, p);
        }
        elite_mark(en, p, w, &drape);
    }
}

fn wave_rings(en: &Enemy, p: Vec3, drape: &Drape) {
    // 퍼지는 고리(뿌리 파동 하나·울림 고리 여럿, 0125)는 공격 자체다 — 예고가 아니다(0269, 사장 "바닥 웨이브는 나쁜 예"):
    // 붉은 얇은 고리(예고 빛) 대신 앞머리를 따라 땅에서 낮은 가시가 솟았다 가라앉는다(뿌리 기둥 줄 꼴 — 단단한 3D, 지나간 자리부터 걷힘).
    // 낮아서 "뛰어넘을 것"으로 읽힌다. 고리 사이가 설 자리로 읽히게 하나하나 따로. 종 내던지기(0133)의 고리는 종이 떨어진 자리가 가운데.
    let wc = if en.atk == crate::enemy::Atk::Hurl {
        en.wave_center()
    } else {
        p
    };
    // 문지기·권양지기의 뿌리 파동은 뿌리 보라, 종지기의 울림·떨어진 종은 깨진 돌.
    let (body, tip) = if en.atk == crate::enemy::Atk::Wave {
        (ROOT_PILLAR, ROOT_PILLAR_TIP)
    } else {
        (WAVE_STONE, WAVE_STONE_TIP)
    };
    for front in en.wave_fronts() {
        // 앞머리의 땅이 들린 띠(옅은 라벤더 흰빛 — 빨강 아님): 가시보다 먼저 눈에 걸린다.
        drape.ring(wc, front, 0.0, 360.0, with_a(WAVE_BAND, 0.7));
        drape.ring(
            wc,
            (front - 0.14).max(0.1),
            0.0,
            360.0,
            with_a(WAVE_BAND, 0.35),
        );
        wave_spikes(wc, front, drape, body, tip);
    }
}

/// 퍼지는 고리의 가시(0269): 높이(m) — 낮게(뛰어넘을 것), 둘레·바깥쪽 사이(m), 앞머리 뒤로 남는 폭(m), 다 솟기까지의 폭(m).
const WAVE_SPIKE_H: f32 = 0.6;
const WAVE_SPIKE_GAP: f32 = 0.75;
const WAVE_ROW_GAP: f32 = 0.6;
const WAVE_TRAIL: f32 = 1.5;
const WAVE_RISE: f32 = 0.25;
/// 울림 고리·떨어진 종의 고리 가시(깨진 돌, 0269): 바닥 석판보다 밝은 잿빛 라벤더 — 몸빛·예고 빛과 겹치지 않는다.
const WAVE_STONE: Color = Color::new(0.50, 0.48, 0.60, 1.0);
const WAVE_STONE_TIP: Color = Color::new(0.80, 0.78, 0.90, 1.0);
/// 앞머리의 들린 띠(0269).
const WAVE_BAND: Color = Color::new(0.92, 0.88, 1.0, 1.0);

/// 반지름이 정해진 줄마다(그 자리에 솟고 그 자리에서 가라앉는다 — 미끄러지지 않는다) 앞머리가 지난 만큼 솟았다 걷힌다.
fn wave_spikes(wc: Vec3, front: f32, drape: &Drape, body: Color, tip: Color) {
    let first = ((front - WAVE_TRAIL) / WAVE_ROW_GAP).ceil().max(1.0) as i32;
    let last = (front / WAVE_ROW_GAP).floor() as i32;
    for j in first..=last {
        let r = j as f32 * WAVE_ROW_GAP;
        let d = front - r;
        let rise = (d / WAVE_RISE).min(1.0)
            * (1.0 - ((d - WAVE_RISE) / (WAVE_TRAIL - WAVE_RISE)).clamp(0.0, 1.0));
        if rise <= 0.05 {
            continue;
        }
        let n = ((std::f32::consts::TAU * r / WAVE_SPIKE_GAP).round() as usize).max(6);
        let off = j as f32 * 0.61;
        for i in 0..n {
            let a = off + i as f32 * std::f32::consts::TAU / n as f32;
            let out = vec3(a.sin_d(), 0.0, a.cos_d());
            let h = WAVE_SPIKE_H * rise * [1.0, 0.7, 0.85][(i + j as usize) % 3];
            let at = drape.at(wc.x + out.x * r, wc.z + out.z * r, wc.y, 0.0);
            // 바깥으로 기운다(밀려 나오는 쪽 — 꼴은 +z로 기울이고 `turn`이 바깥으로 돌린다).
            let (faces, point) = spike_faces(0.14, 0.06, h, 0.25 * rise, Vec3::Z * 0.3);
            let turn = Quat::from_rotation_y(a);
            shaded_tris(at, &faces, body, 0.8, turn);
            shaded_tris(at, &point, tip, 0.9, turn);
        }
    }
}

/// 갈고리(0208)의 사슬(0269 — 날아가는 갈고리가 안 보였다): 손에서 앞머리까지 고리 알 + 앞머리의 갈고리 끝. 거둘 때는 줄어든다.
fn hook_chain(en: &Enemy, p: Vec3) {
    let Some(front) = en.hook_front() else {
        return;
    };
    let f = en.facing_dir();
    let hand = p + f * (en.radius * 0.7) + Vec3::Y * HOOK_HAND_H;
    let head = p + f * front.max(en.radius * 0.7) + Vec3::Y * HOOK_HEAD_H;
    let len = (head - hand).length();
    let links = (len / HOOK_LINK).floor() as usize;
    let bead = octa_faces(vec2(HOOK_BEAD, HOOK_BEAD), HOOK_BEAD * 1.3, HOOK_BEAD * 1.3);
    for i in 1..links {
        let c = hand.lerp(head, i as f32 / links as f32);
        shaded_tris(
            c,
            &bead,
            HOOK_IRON,
            0.7,
            Quat::from_rotation_y(i as f32 * 0.8),
        );
    }
    // 갈고리 끝: 날아가는 쪽으로 누운 뾰족한 쇠 + 뒤로 젖힌 가지 둘.
    let lie = Quat::from_rotation_arc(Vec3::Y, f);
    let (body, point) = spike_faces(0.2, 0.1, 0.4, 0.45, Vec3::ZERO);
    shaded_tris(head, &body, HOOK_IRON, 0.8, lie);
    shaded_tris(head, &point, HOOK_EDGE, 0.9, lie);
    let side = vec3(f.z, 0.0, -f.x);
    for s in [-1.0, 1.0] {
        let barb = Quat::from_rotation_arc(Vec3::Y, (-f + side * s * 1.2).normalize());
        let (b, t) = spike_faces(0.08, 0.04, 0.22, 0.22, Vec3::ZERO);
        let at = head + f * 0.5;
        shaded_tris(at, &b, HOOK_IRON, 0.8, barb);
        shaded_tris(at, &t, HOOK_EDGE, 0.9, barb);
    }
}

/// 갈고리 사슬(0269): 손·앞머리 높이(m), 고리 알 사이·반지름(m), 쇠빛(어두운 쇠 + 밝은 날 — 붉지 않다).
const HOOK_HAND_H: f32 = 1.4;
const HOOK_HEAD_H: f32 = 1.0;
const HOOK_LINK: f32 = 0.24;
const HOOK_BEAD: f32 = 0.11;
const HOOK_IRON: Color = Color::new(0.30, 0.30, 0.36, 1.0);
const HOOK_EDGE: Color = Color::new(0.86, 0.88, 0.96, 1.0);

fn root_spikes(en: &Enemy, p: Vec3, drape: &Drape) {
    // 뿌리 기둥 줄(0133): 앞머리까지 기둥이 솟고(지나간 자리일수록 다 솟음), 쉬는 동안 가라앉는다.
    use crate::enemy::Atk;
    let sink_k = match (en.state, en.atk) {
        (EState::Recover { t }, Atk::Roots | Atk::Stomp) => Some(1.0 - t / ROOTS_SINK),
        _ => None,
    };
    let sinking = sink_k.is_some_and(|k| k > 0.0);
    let Some(raw) = en.roots_front().or(sinking.then_some(f32::MAX)) else {
        return;
    };
    // 줄마다(0270 D — 내려 딛기 2단계는 세 줄 부채꼴): 그 줄의 끝까지만.
    for (yaw, len) in en.root_lines() {
        let front = raw.min(len);
        let f = en.dir_at(yaw);
        let mut s = en.radius + 0.5;
        let mut i = 0;
        while s <= front {
            let rise = ((front - s) / 1.6).clamp(0.0, 1.0) * sink_k.unwrap_or(1.0).max(0.0);
            let h = ROOT_PILLAR_H * rise * if i % 2 == 0 { 1.0 } else { 0.75 };
            if h > 0.02 {
                let side = if i % 2 == 0 { 0.25 } else { -0.25 };
                let at = drape.at(
                    p.x + f.x * s + f.z * side,
                    p.z + f.z * s - f.x * side,
                    p.y,
                    0.0,
                );
                // 뿌리 가시(0142 — 네모 기둥 대신): 굵은 밑동에서 가늘어지다 뾰족한 끝, 하나씩 엇갈려 기운다.
                // 각진 것은 뿌리(0037)라 면은 각진 채로. 판정(띠)은 그대로다 — 그림만.
                let lean = vec3(f.z, 0.0, -f.x) * (side * 0.5) + f * 0.08;
                let (body, tip) = spike_faces(0.21, 0.09, h, 0.42 * rise, lean);
                let turn = Quat::from_rotation_y(i as f32 * 0.9);
                shaded_tris(at, &body, ROOT_PILLAR, 0.8, turn);
                shaded_tris(at, &tip, ROOT_PILLAR_TIP, 0.9, turn);
            }
            s += 0.8;
            i += 1;
        }
    }
}

/// 겹친 성질(0392 6절)의 표지 둘 사이: 안쪽 표지의 가장 바깥 것(부르는 것의 번지는 호 `+0.28`)을 넘어 한 칸 더.
pub(super) const ELITE_MARK_GAP: f32 = 0.55;

/// 굳은 성질의 굵은 고리가 몇 겹인가. 홑이면 두 겹(0112 그대로), 성질을 둘 겹친 것이면 세 겹 — 겹친 표지는 고리끼리만 포개져
/// "굳은 + 되풀이"가 가는 고리 넷으로 읽혔다(QA 2026-12-25, 0392 12절). 띠가 줄보다 뚜렷이 넓어야 "띠 하나 + 줄 둘"로 갈린다.
/// 안쪽 칸에서도 띠의 안 끝이 몸 밖에 남는 데까지만 넓힌다(`r0 - 2 × TELE_RING_W` = 몸 반지름 + 0.11).
pub(super) const fn hardened_plies(affixes: usize) -> usize {
    if affixes > 1 {
        3
    } else {
        2
    }
}

fn elite_mark(en: &Enemy, p: Vec3, w: &World, drape: &Drape) {
    // 엘리트(0112): 발밑의 옅은 뼈빛 표지 — 성질마다 모양이 다르다(색으로 세기를 말하지 않는다, lore ecology 2).
    // 굳은 = 굵은 고리 하나, 되풀이 = 고리 둘, 남는 = 끊어진 고리(쓰러진 뒤 남을 것), 갈라지는 = 둘로 끊긴 고리와 작은 고리 둘,
    // 부르는 = 고리와 번지는 호 셋(0341).
    // 성질을 둘 겹친 것(0392 6절)은 표지 둘을 안팎으로 나란히: 첫 칸의 것이 몸 둘레에, 둘째 칸의 것이 그 밖 `ELITE_MARK_GAP`에 —
    // 둘 사이가 비어 있어 따로 읽힌다. 바깥 표지는 딸린 것(둘째 고리 · 작은 고리)을 안이 아니라 밖으로 둔다(안쪽 표지와 엉키지 않게).
    let r0 = en.radius + 0.35;
    let plies = hardened_plies(en.affixes().count());
    for (slot, affix) in en.affixes().enumerate() {
        let outer = slot > 0;
        let r = r0 + slot as f32 * ELITE_MARK_GAP;
        match affix {
            // 굳은: 줄을 맞대어 그린 굵은 띠 하나 — 겹친 성질이면 한 겹 더(`hardened_plies`).
            crate::enemy::Affix::Hardened => {
                for ply in 0..plies {
                    let off = ply as f32 * TELE_RING_W;
                    drape.ring(
                        p,
                        if outer { r + off } else { r - off },
                        0.0,
                        360.0,
                        ELITE_MARK,
                    );
                }
            }
            crate::enemy::Affix::Repeating => {
                drape.ring(p, r, 0.0, 360.0, ELITE_MARK);
                let twin = if outer { r + r0 * 0.28 } else { r * 0.72 };
                drape.ring(p, twin, 0.0, 360.0, ELITE_MARK);
            }
            crate::enemy::Affix::Lingering => {
                let spin = w.time * 0.6;
                for i in 0..6 {
                    let yaw = spin + i as f32 * std::f32::consts::TAU / 6.0;
                    drape.ring(p, r, yaw, 32.0, ELITE_MARK);
                }
            }
            // 갈라지는(0341): 둘로 끊긴 고리 + 그 안의 작은 고리 둘(쓰러지면 나올 것).
            crate::enemy::Affix::Splitting => {
                let f = en.facing_dir();
                let side = vec3(f.z, 0.0, -f.x);
                for half in [0.0, std::f32::consts::PI] {
                    drape.ring(p, r, en.facing + half + 0.26, 150.0, ELITE_MARK);
                }
                let (off, small) = if outer {
                    (r + r0 * 0.3, r0 * 0.22)
                } else {
                    (r * 0.45, r * 0.3)
                };
                for s in [1.0, -1.0] {
                    drape.ring(p + side * (s * off), small, 0.0, 360.0, ELITE_MARK);
                }
            }
            // 부르는(0341): 고리 + 밖으로 번지는 짧은 호 셋(소리). 부르려는 동안은 테가 밖으로 자란다 — 다 자라면 부른다.
            crate::enemy::Affix::Calling => {
                drape.ring(p, r, 0.0, 360.0, ELITE_MARK);
                for i in 0..3 {
                    let yaw = i as f32 * std::f32::consts::TAU / 3.0;
                    drape.ring(p, r + 0.28, yaw, 44.0, ELITE_MARK);
                }
                let k = en.calling();
                if k > 0.0 {
                    drape.ring(p, r + 0.28 + 2.2 * k, 0.0, 360.0, ELITE_MARK);
                }
            }
        }
    }
}

/// 레일 수레의 예고(0208): 떠나기 전 `CART_TELE`초 — 갈 길 전체에 띠(받아칠 수 없다 — 피할 것, 옆으로 비킨다).
pub(super) fn cart_tells(v: &View, w: &World) {
    let drape = Drape {
        ground: w.ground.as_ref(),
    };
    // 예고다 — 설정을 끄면 그리지 않는다(0269: 켰을 때만 옅게라도 `TELLS_FLOOR`까지 보인다).
    if v.tells <= 0.0 {
        return;
    }
    for c in &w.carts {
        let Some(k) = c.telling() else { continue };
        let head = c.heading();
        let p = c.pos();
        let len = if c.dir > 0.0 { 1.0 - c.at } else { c.at } * c.len();
        telegraph(
            &drape,
            p,
            head.x.atan2_d(head.z),
            k,
            TeleShape::Lane {
                len: len + crate::tuning::CART_HALF_L,
                w: crate::tuning::CART_HALF_W * 2.0,
            },
            (v.tells / TELLS_BASE).max(TELLS_FLOOR),
            v.tell_timing,
        );
    }
}

pub(super) fn linger_tells(v: &View, w: &World) {
    // 남는 엘리트의 고리(0112): 뿌리 파동과 같은 "패링 못 함" 고리 예고(가운데 X), 다 차는 순간 터진다(터짐 = `Event::Boom`).
    // 예고다 — 설정을 끄면 그리지 않는다(0269).
    if v.tells <= 0.0 {
        return;
    }
    for l in &w.lingers {
        let drape = Drape {
            ground: w.ground.as_ref(),
        };
        let k = (l.t / crate::tuning::ELITE_LINGER_DELAY).clamp(0.0, 1.0);
        telegraph(
            &drape,
            l.pos,
            0.0,
            k,
            TeleShape::Ring {
                r: crate::tuning::ELITE_LINGER_RADIUS,
            },
            (v.tells / TELLS_BASE).max(TELLS_FLOOR),
            v.tell_timing,
        );
    }
}

/// 뿌리 구멍(0381 — 성소의 기믹): 늘 보이는 구멍(땅이 갈라진 둥근 자리) + 예고(문지기 파동과 같은 고리 예고, 가운데 X) +
/// 퍼지는 고리(문지기의 뿌리 파동과 같은 그림 — 들린 띠 + 뿌리 가시). 고리는 공격 자체라 예고 설정과 상관없이 그린다(0269).
/// 깨진 종 조각(0383 — 마을): 발밑은 청동빛 둥근 자리(조각 자체는 `overlays::hanging_shards`가 매단다), 고리는 종지기의 울림
/// 고리와 같은 깨진 돌 가시.
/// 울림판(0384 — 울림이 머무는 곳): 발밑은 판 끝까지의 닳은 돌 원판(테두리 둘), 예고는 판 전체를 덮는 원판 예고(문지기의 내려찍기와
/// 같은 꼴 — 받지 못한다), 띄운 뒤에는 흙먼지 고리가 판 끝까지 번진다. 판 위에 뜨는 돌은 `overlays::plate_stones`.
fn plate(v: &View, drape: &Drape, vent: &crate::world::vent::Vent) {
    const SLAB: Color = Color::new(0.26, 0.25, 0.22, 0.55);
    const SLAB_LIP: Color = Color::new(0.55, 0.52, 0.44, 0.6);
    let p = vent.pos;
    let r = vent.reach();
    drape.sector(p, r, 0.0, 360.0, SLAB);
    drape.ring(p, r, 0.0, 360.0, SLAB_LIP);
    drape.ring(p, r * 0.55, 0.0, 360.0, with_a(SLAB_LIP, 0.35));
    if let Some(k) = vent.telling() {
        if v.tells > 0.0 {
            telegraph(
                drape,
                p,
                0.0,
                k,
                TeleShape::Disc { r },
                (v.tells / TELLS_BASE).max(TELLS_FLOOR),
                v.tell_timing,
            );
        }
    }
    if let Some(front) = vent.front() {
        drape.ring(p, front, 0.0, 360.0, with_a(WAVE_BAND, 0.6));
        drape.ring(
            p,
            (front - 0.2).max(0.1),
            0.0,
            360.0,
            with_a(WAVE_BAND, 0.3),
        );
    }
}

pub(super) fn vents(v: &View, w: &World) {
    use crate::world::vent::VentKind;
    // 구멍 테두리(어두운 뿌리 빛 — 붉은빛 아님: 위험은 예고가 말하고, 구멍은 "여기서 나온다"만 말한다).
    const HOLE: Color = Color::new(0.20, 0.13, 0.24, 0.85);
    const HOLE_LIP: Color = Color::new(0.42, 0.30, 0.52, 0.6);
    // 종 조각의 발밑(바랜 청동 — 종지기의 조각과 같은 빛).
    const BRONZE: Color = Color::new(0.30, 0.24, 0.16, 0.7);
    const BRONZE_LIP: Color = Color::new(0.62, 0.48, 0.30, 0.55);
    let drape = Drape {
        ground: w.ground.as_ref(),
    };
    for vent in &w.vents {
        let p = vent.pos;
        if vent.kind == VentKind::Plate {
            plate(v, &drape, vent);
            continue;
        }
        let bell = vent.kind == VentKind::Bell;
        let (fill, lip, body, tip) = if bell {
            (BRONZE, BRONZE_LIP, WAVE_STONE, WAVE_STONE_TIP)
        } else {
            (HOLE, HOLE_LIP, ROOT_PILLAR, ROOT_PILLAR_TIP)
        };
        drape.sector(p, 0.55, 0.0, 360.0, fill);
        drape.ring(p, 0.7, 0.0, 360.0, lip);
        if let Some(k) = vent.telling() {
            if v.tells > 0.0 {
                telegraph(
                    &drape,
                    p,
                    0.0,
                    k,
                    TeleShape::Ring { r: vent.reach() },
                    (v.tells / TELLS_BASE).max(TELLS_FLOOR),
                    v.tell_timing,
                );
            }
        }
        if let Some(front) = vent.front() {
            drape.ring(p, front, 0.0, 360.0, with_a(WAVE_BAND, 0.7));
            drape.ring(
                p,
                (front - 0.14).max(0.1),
                0.0,
                360.0,
                with_a(WAVE_BAND, 0.35),
            );
            wave_spikes(p, front, &drape, body, tip);
        }
    }
}

/// 당기는 뿌리(0386): 바닥의 뿌리줄(누운 가닥은 지형에 굽는다 — `rootwork::lines` 0400, 여기는 그 위의 옅은 물 + 테두리)과 마디(뭉친 원판 + 고리). 예고는 테두리가 밝아지고
/// 마디 쪽을 가리키는 갈매기 무늬가 줄을 따라 쓸린다, 끌리는 동안은 무늬가 더 밝고 빠르다, 마디를 맞아 멈춘 동안은 줄 전체가
/// 바랜다. 붉은빛은 쓰지 않는다 — 끌림은 다치게 하지 않는다.
pub(super) fn roots(v: &View, w: &World) {
    use crate::tuning::ROOT_KNOT_R;
    const BODY: Color = Color::new(0.20, 0.14, 0.26, 0.55);
    // 가닥이 누운 줄은 그 위의 물을 옅게 — 가닥이 비쳐 보여야 뿌리다.
    const BODY_OVER_STRANDS: f32 = 0.24;
    const EDGE: Color = Color::new(0.62, 0.52, 0.76, 0.5);
    const KNOT: Color = Color::new(0.30, 0.20, 0.38, 0.9);
    const KNOT_LIP: Color = Color::new(0.80, 0.72, 0.92, 0.7);
    const SWEEP: Color = Color::new(0.90, 0.86, 1.0, 1.0);
    // 갈매기 무늬의 간격(m)과 몸 폭에 대한 날개 몫.
    const CHEVRON_GAP: f32 = 1.6;
    const CHEVRON_WING: f32 = 0.6;
    if w.roots.is_empty() {
        return;
    }
    let strands = v.stage.is_some_and(|s| s.def.env.floor.root_strands);
    let body = with_a(BODY, if strands { BODY_OVER_STRANDS } else { BODY.a });
    let drape = Drape {
        ground: w.ground.as_ref(),
    };
    // 쥔 것(0386 7절 · 몸 0387)의 손가락이 쥔 줄: 마디에서 손가락 끝(`GRASP_TIP_R` — 모델의 옅은 끝 밑)까지 옅은 실빛 뿌리 띠(손가락
    // 끝의 빛), 마디 안의 밝은 원판이 남은 닳음만큼 줄어든다. 펴진 손가락의 줄은 옅게 남는다(놓였다 — 끊기지 않았다).
    const FINGER: Color = Color::new(0.70, 0.64, 0.80, 0.7);
    const FINGER_EDGE: Color = Color::new(0.90, 0.86, 0.96, 0.8);
    const FINGER_W: f32 = 0.6;
    const WEAR: Color = Color::new(0.86, 0.84, 0.80, 0.85);
    let hand = w.enemies.iter().find(|e| e.grasps());
    let ink = (v.tells / TELLS_BASE).clamp(TELLS_FLOOR, 1.0);
    for r in &w.roots {
        let (dir, len) = (r.dir(), r.len());
        let fade = if r.open {
            0.3
        } else if r.stopped() {
            0.4
        } else {
            1.0
        };
        if let (Some(_), Some(h), false) = (r.finger, hand, r.open) {
            let to = vec3(h.pos.x - r.knot.x, 0.0, h.pos.z - r.knot.z);
            let reach = to.length() - super::actors::GRASP_TIP_R;
            if reach > 0.1 {
                let d = to.normalize();
                drape.lane(r.knot, d, reach, FINGER_W, FINGER);
                drape.lane_edge(r.knot, d, reach, FINGER_W, FINGER_EDGE);
            }
        }
        let worn = match (r.finger, hand) {
            (Some(i), Some(h)) if !r.open => Some(
                h.fingers.get(i as usize).copied().unwrap_or(0) as f32
                    / crate::tuning::GRASP_KNOT_WEAR as f32,
            ),
            _ => None,
        };
        drape.lane(r.tail, dir, len, r.half * 2.0, with_a(body, body.a * fade));
        let tell = r.telling();
        let pull = r.pulling();
        let lit = tell.map_or(0.0, |k| k * 0.5) + pull.map_or(0.0, |_| 0.5);
        drape.lane_edge(
            r.tail,
            dir,
            len,
            r.half * 2.0,
            with_a(EDGE, (EDGE.a + lit * ink).min(1.0) * fade),
        );
        drape.sector(r.knot, ROOT_KNOT_R, 0.0, 360.0, with_a(KNOT, KNOT.a * fade));
        drape.ring(
            r.knot,
            ROOT_KNOT_R + 0.15,
            0.0,
            360.0,
            with_a(KNOT_LIP, KNOT_LIP.a * fade),
        );
        if let Some(left) = worn.filter(|&k| k > 0.0) {
            drape.sector(r.knot, ROOT_KNOT_R * left.min(1.0), 0.0, 360.0, WEAR);
        }
        // 쓸리는 무늬: 예고는 한 칸을 천천히, 끌림은 몫만큼 두 칸을 — 늘 마디 쪽으로 흐른다.
        let (shift, a) = match (tell, pull) {
            (Some(k), _) => (k, 0.35 * k * ink),
            (None, Some(k)) => (k * 2.0, 0.7 * ink),
            (None, None) => continue,
        };
        let side = vec3(-dir.z, 0.0, dir.x) * (r.half * CHEVRON_WING);
        let n = (len / CHEVRON_GAP).floor() as usize;
        for i in 0..n {
            let along = ((i as f32 + shift.fract()) * CHEVRON_GAP).min(len);
            let c = r.tail + dir * along;
            let tip = c + dir * (r.half * 0.5);
            let col = with_a(SWEEP, a);
            drape.line(c - side, tip, col);
            drape.line(c + side, tip, col);
        }
    }
}

/// 모인 실(0388 — 회색 상자): 덮이지 않은 실 구덩이는 어두운 바닥(옅은 테두리), 누운 다리 · 쓰러진 벽은 옅은 실빛 띠, 짝 자리는
/// 옅은 실 자국 두 줄(0388 11절 — 실이 모일 수 있는 자리), 매듭은 바닥의 원판 + 닳은 만큼 줄어드는 밝은 속. 실벽이 쓰러질 띠는
/// 쓰러지는 예고 동안 수레와 같은 띠 예고(맞는다 — 비킨다), 흔들리는 다리는 테두리가 깜박이며 밝아지고, 모이는 실은 짝 자리에
/// 차오른다. 서 있는 벽 · 매듭의 혹은 소품 패스(`props::seam_walls`)가 세운다.
pub(super) fn seam(v: &View, w: &World) {
    use crate::tuning::SEAM_KNOT_R;
    use crate::world::seam::{BridgeState, WallState};
    const PIT: Color = Color::new(0.02, 0.02, 0.03, 0.88);
    const PIT_LIP: Color = Color::new(0.55, 0.53, 0.5, 0.35);
    const THREAD: Color = Color::new(0.84, 0.82, 0.76, 0.7);
    const THREAD_EDGE: Color = Color::new(0.96, 0.94, 0.9, 0.85);
    const TRACE: Color = Color::new(0.86, 0.84, 0.8, 0.22);
    /// 실 자국 사다리(Stage 7 QA 2): 난간 · 가로대의 빛 · 난간 폭 · 가로대 폭 · 가로대 사이(m).
    const LADDER: Color = Color::new(0.96, 0.94, 0.88, 0.5);
    const LADDER_RAIL: f32 = 0.14;
    const LADDER_RUNG: f32 = 0.1;
    const LADDER_GAP: f32 = 1.2;
    const KNOT: Color = Color::new(0.42, 0.4, 0.37, 0.95);
    const KNOT_CORE: Color = Color::new(0.92, 0.9, 0.84, 0.9);
    let s = &w.seam;
    if s.is_empty() {
        return;
    }
    let drape = Drape {
        ground: w.ground.as_ref(),
    };
    let h = s.cell * 0.5;
    let x = vec3(1.0, 0.0, 0.0);
    for (a, b) in s.shut_runs() {
        let p = vec3(a.x - h, a.y, a.z);
        let len = b.x - a.x + s.cell;
        drape.lane(p, x, len, s.cell, PIT);
        drape.lane_edge(p, x, len, s.cell, PIT_LIP);
    }
    // 띠 하나: 가운데 `mid`, 반 크기 `half`(x, z)의 네모를 긴 쪽으로 — `k`만큼만 차오른다.
    let strip = |mid: Vec3, half: Vec2, k: f32, col: Color, edge: Option<Color>| {
        let (dir, len, wide) = if half.y >= half.x {
            (vec3(0.0, 0.0, 1.0), half.y * 2.0, half.x * 2.0)
        } else {
            (x, half.x * 2.0, half.y * 2.0)
        };
        let p = mid - dir * (len * 0.5);
        drape.lane(p, dir, len * k, wide, col);
        if let Some(e) = edge {
            drape.lane_edge(p, dir, len, wide, e);
        }
    };
    let knot = |at: Vec3, worn: f32| {
        drape.sector(at, SEAM_KNOT_R, 0.0, 360.0, KNOT);
        drape.ring(at, SEAM_KNOT_R + 0.12, 0.0, 360.0, THREAD_EDGE);
        drape.sector(at, SEAM_KNOT_R * 0.7 * (1.0 - worn), 0.0, 360.0, KNOT_CORE);
    };
    let ink = (v.tells / TELLS_BASE).clamp(TELLS_FLOOR, 1.0);
    // 가는 다리(0388 9절 5 — 실 먹는 좀벌레가 지나갔다): 실 띠가 짧은 쪽으로 좁고 옅다 — 폭은 걷는 띠 그대로(`Spot::band`, Stage 7
    // QA 5단계 ②: 띠 밖은 구덩이 위다).
    // 흔들림(Stage 7 QA 5단계 ①): 띠가 짧은 쪽으로 좌우로 흔들린다 — 폭(m)은 처음 `SWAY_AMP`의 몫 `SWAY_FROM`에서 내려앉을 때 다
    // 차고, 빠르기(rad/s)는 `SWAY_RATE`에서 `SWAY_RATE + SWAY_SPEEDUP`까지. 끊어지는 금(띠를 가로지르는 어두운 줄)이 몫만큼 늘어 가장
    // 많게 `CRACKS`개, 금의 길이는 띠 폭의 `CRACK_FROM`에서 다 찬다.
    const SWAY_AMP: f32 = 0.35;
    const SWAY_FROM: f32 = 0.2;
    const SWAY_RATE: f32 = 9.0;
    const SWAY_SPEEDUP: f32 = 16.0;
    const CRACKS: usize = 7;
    const CRACK_AT: [f32; CRACKS] = [0.5, 0.27, 0.73, 0.4, 0.6, 0.14, 0.86];
    const CRACK_FROM: f32 = 0.35;
    const CRACK_W: f32 = 0.09;
    const CRACK: Color = Color::new(0.05, 0.04, 0.05, 0.85);
    let z = vec3(0.0, 0.0, 1.0);
    for b in &s.bridges {
        for (i, spot) in b.spots.iter().enumerate() {
            let here = i == b.at;
            let half = spot.band(b.thin);
            match b.state {
                BridgeState::Lying if here && b.thin => {
                    strip(
                        spot.mid,
                        half,
                        1.0,
                        with_a(THREAD, THREAD.a * 0.7),
                        Some(THREAD_EDGE),
                    );
                    knot(spot.knot.at, spot.knot.worn());
                }
                BridgeState::Lying if here => {
                    strip(spot.mid, half, 1.0, THREAD, Some(THREAD_EDGE));
                    knot(spot.knot.at, spot.knot.worn());
                }
                BridgeState::Sway(e) if here => {
                    let k = b.swaying().unwrap_or(1.0);
                    // 흔들림: 띠가 짧은 쪽으로 좌우로 흔들리고(폭 · 빠르기가 내려앉을 때로 갈수록 커진다), 실빛이 옅어졌다
                    // 짙어졌다, 테두리는 차오르며 밝아지고, 끊어지는 금이 늘어난다. 매듭은 제자리.
                    let (along, side, wide) = if spot.half.y >= spot.half.x {
                        (z, x, half.x * 2.0)
                    } else {
                        (x, z, half.y * 2.0)
                    };
                    let long = spot.half.x.max(spot.half.y);
                    let amp = SWAY_AMP * (SWAY_FROM + (1.0 - SWAY_FROM) * k * k);
                    let swing = (e * (SWAY_RATE + SWAY_SPEEDUP * k)).sin_d();
                    let at = spot.mid + side * (amp * swing);
                    let beat = swing.abs();
                    strip(
                        at,
                        half,
                        1.0,
                        with_a(THREAD, THREAD.a * (0.45 + 0.4 * beat)),
                        None,
                    );
                    strip(
                        at,
                        half,
                        0.0,
                        THREAD,
                        Some(with_a(THREAD_EDGE, (0.4 + 0.6 * k) * ink)),
                    );
                    let n = ((k * CRACKS as f32).ceil() as usize).clamp(1, CRACKS);
                    let len = wide * (CRACK_FROM + (1.0 - CRACK_FROM) * k);
                    let col = with_a(CRACK, CRACK.a * (0.5 + 0.5 * k));
                    for f in &CRACK_AT[..n] {
                        let c = at + along * (long * (2.0 * f - 1.0));
                        drape.lane(c - side * (len * 0.5), side, len, CRACK_W, col);
                    }
                    knot(spot.knot.at, spot.knot.worn());
                }
                BridgeState::Gather(_) if !here => {
                    let k = b.gathering().unwrap_or(1.0);
                    strip(
                        spot.mid,
                        spot.half,
                        k,
                        with_a(THREAD, THREAD.a * 0.6),
                        Some(TRACE),
                    );
                }
                BridgeState::Lying | BridgeState::Sway(_) | BridgeState::Gather(_) => {
                    // 실 자국(Stage 7 QA 2): 자리의 긴 쪽으로 두 가닥 난간 + 가로대 — 다리의 그림자 사다리. 옅은 한 화소 두 줄은
                    // 구덩이 둘레의 점선과 같아 보였다: 면으로 굵고 두 배 넘게 밝게, 가로대로 꼴이 다르게.
                    let (d, len, side) = if spot.half.y >= spot.half.x {
                        (
                            vec3(0.0, 0.0, 1.0),
                            spot.half.y,
                            vec3(spot.half.x * 0.5, 0.0, 0.0),
                        )
                    } else {
                        (x, spot.half.x, vec3(0.0, 0.0, spot.half.y * 0.5))
                    };
                    for o in [-side, side] {
                        drape.lane(spot.mid + o - d * len, d, len * 2.0, LADDER_RAIL, LADDER);
                    }
                    let n = ((len * 2.0 / LADDER_GAP).floor() as usize).max(1);
                    let across = side.normalize_or_zero();
                    for i in 0..n {
                        let at = spot.mid + d * (-len + len * 2.0 * (i as f32 + 0.5) / n as f32);
                        drape.lane(at - side, across, side.length() * 2.0, LADDER_RUNG, LADDER);
                    }
                }
            }
        }
    }
    for wall in &s.walls {
        match wall.state {
            WallState::Standing => {
                for k in &wall.knots {
                    knot(k.at, k.worn());
                }
            }
            WallState::Falling(_) => {
                for k in &wall.knots {
                    knot(k.at, 1.0);
                }
                // 예고다 — 설정을 끄면 그리지 않는다(수레와 같다, 0269).
                if v.tells > 0.0 {
                    telegraph(
                        &drape,
                        wall.from,
                        wall.dir.x.atan2_d(wall.dir.z),
                        wall.telling().unwrap_or(1.0),
                        TeleShape::Lane {
                            len: wall.len,
                            w: wall.half * 2.0,
                        },
                        (v.tells / TELLS_BASE).max(TELLS_FLOOR),
                        v.tell_timing,
                    );
                }
            }
            WallState::Down => {
                let mid = wall.from + wall.dir * (wall.len * 0.5);
                let along = vec2(wall.dir.x.abs(), wall.dir.z.abs()) * (wall.len * 0.5);
                let across = vec2(wall.dir.z.abs(), wall.dir.x.abs()) * wall.half;
                strip(mid, along + across, 1.0, THREAD, Some(THREAD_EDGE));
            }
        }
    }
}

/// 빈 자리의 잡몹(0388 6절, 회색 박스): 실 감긴 잔재의 매듭 — 바닥의 어두운 원판 + 흰 테 + 남은 닳음만큼 줄어드는 밝은 속(모인 실의
/// 매듭과 같은 꼴), 매듭에서 몸의 발까지 바닥을 끄는 옅은 실. 받아쳐 멈춘 동안은 테가 맥박친다(지금 돌아 들어갈 때). 모으는 것이 모으는
/// 자리 — 쓰러진 것의 자리에 모은 만큼 자라는 옅은 실 뭉치와 그 둘레(`GATHER_NEAR`)의 옅은 테.
pub(super) fn tethers(v: &View, w: &World) {
    use crate::tuning::{GATHER_NEAR, STRUNG_KNOT_R};
    const KNOT: Color = Color::new(0.42, 0.4, 0.37, 0.95);
    const KNOT_CORE: Color = Color::new(0.92, 0.9, 0.84, 0.9);
    const EDGE: Color = Color::new(0.96, 0.94, 0.9, 0.85);
    const THREAD: Color = Color::new(0.86, 0.84, 0.8, 0.6);
    // 모으는 자리(Stage 7 QA 4): 옅은 회색 테는 바닥에 묻혔다 — 밝은 실빛 테 둘.
    const GATHER: Color = Color::new(0.95, 0.94, 0.9, 0.8);
    let drape = Drape {
        ground: w.ground.as_ref(),
    };
    let ink = (v.tells / TELLS_BASE).clamp(TELLS_FLOOR, 1.0);
    for en in w.enemies.iter().filter(|e| e.alive()) {
        if let Some(t) = &en.tether {
            drape.line(t.knot, en.pos, THREAD);
            drape.sector(t.knot, STRUNG_KNOT_R, 0.0, 360.0, KNOT);
            let edge = if t.hold > 0.0 {
                let beat = (t.hold * 12.0).sin_d().abs();
                with_a(EDGE, (0.35 + 0.65 * beat) * ink)
            } else {
                EDGE
            };
            drape.ring(t.knot, STRUNG_KNOT_R + 0.12, 0.0, 360.0, edge);
            drape.sector(
                t.knot,
                STRUNG_KNOT_R * 0.7 * (1.0 - t.worn()),
                0.0,
                360.0,
                KNOT_CORE,
            );
        }
        if let Some(g) = en.gather {
            if let Some(c) = w.enemies.get(g.corpse) {
                drape.ring(c.pos, GATHER_NEAR, 0.0, 360.0, with_a(GATHER, 0.8 * ink));
                drape.ring(
                    c.pos,
                    GATHER_NEAR + 0.2,
                    0.0,
                    360.0,
                    with_a(GATHER, 0.35 * ink),
                );
                drape.sector(c.pos, GATHER_NEAR * 0.6 * g.share(), 0.0, 360.0, GATHER);
            }
        }
    }
}

/// 다시 맺힌 매듭(0388 7절 · 11절 — 바닥의 그림, 몸은 모델 0389): 바닥의 둥근 실의 벽(울타리 — 빈 자리 둘레의 옅은 흰 띠 둘, 조여 가는 동안은 가는
/// 반지름에 옅은 금이 먼저 그어진다), 매듭 사이 삼각의 실 자국, 당기는 매듭의 줄마다 띠 예고(수레 · 쓰러지는 벽과 같은 띠 — 비킨다,
/// 예고 설정을 끄면 그리지 않는다), 막 팽팽해진 줄의 번쩍임, 풀린 뒤 매듭에서 마른 뿌리 쪽으로 길게 끌려가며 옅어지는 실 띠.
pub(super) fn knot(v: &View, w: &World) {
    use crate::tuning::{KNOT_LINE_HALF, KNOT_PULL_TELE, KNOT_STRANDS, KNOT_UNRAVEL_TIME};
    const FENCE: Color = Color::new(0.9, 0.88, 0.82, 0.55);
    const FENCE_GOAL: Color = Color::new(0.9, 0.88, 0.82, 0.22);
    const TRACE: Color = Color::new(0.86, 0.84, 0.8, 0.3);
    const SNAP: Color = Color::new(0.98, 0.96, 0.9, 0.85);
    // 풀리는 실 띠(Stage 7 QA 8): 옅고 가늘어 보이지 않았다 — 더 밝고 굵게, 가운데에 흰 심.
    const STREAK: Color = Color::new(0.96, 0.94, 0.88, 0.95);
    const STREAK_CORE: Color = Color::new(1.0, 1.0, 0.97, 1.0);
    const STREAK_W: f32 = 0.8;
    /// 팽팽해진 줄의 번쩍임(초).
    const SNAP_FLASH: f32 = 0.25;
    let Some(s) = w.knot_seat() else {
        return;
    };
    let drape = Drape {
        ground: w.ground.as_ref(),
    };
    let seat = &w.enemies[s];
    let c = seat.pos;
    let pos = |k: usize| {
        w.knot_strand(k as u8)
            .map(|i| (w.enemies[i].pos, w.enemies[i].alive()))
    };
    // 풀림: 매듭(끊긴 자리)에서 마른 뿌리 쪽으로 실 띠가 끌려가며 옅어진다.
    if !seat.alive() {
        let k = seat.dead_t / KNOT_UNRAVEL_TIME;
        if k >= 1.0 {
            return;
        }
        let to = w.knot.drift_to(c);
        for i in 0..KNOT_STRANDS {
            let Some((p, _)) = pos(i) else {
                continue;
            };
            let d = vec3(to.x - p.x, 0.0, to.z - p.z);
            let len = d.length();
            if len < 1e-3 {
                continue;
            }
            let dir = d / len;
            // 머리는 빨리 가고 꼬리는 늦게 따라간다 — 띠가 길게 늘어난다.
            let head = len * (k * 1.6).min(1.0);
            let tail = len * (k * k).min(1.0);
            let col = with_a(STREAK, STREAK.a * (1.0 - k));
            drape.lane(p + dir * tail, dir, head - tail, STREAK_W, col);
            drape.lane(
                p + dir * tail,
                dir,
                head - tail,
                STREAK_W * 0.3,
                with_a(STREAK_CORE, 1.0 - k),
            );
        }
        return;
    }
    // 울타리(잠든 동안은 없다).
    if w.knot.fence > 0.0 {
        drape.ring(c, w.knot.fence, 0.0, 360.0, FENCE);
        drape.ring(
            c,
            w.knot.fence + 0.25,
            0.0,
            360.0,
            with_a(FENCE, FENCE.a * 0.5),
        );
        if w.knot.goal + 0.05 < w.knot.fence {
            drape.ring(c, w.knot.goal, 0.0, 360.0, FENCE_GOAL);
        }
    }
    // 삼각의 실 자국(서 있는 두 매듭 사이).
    for a in 0..KNOT_STRANDS {
        for b in (a + 1)..KNOT_STRANDS {
            if let (Some((pa, true)), Some((pb, true))) = (pos(a), pos(b)) {
                drape.line(pa, pb, TRACE);
            }
        }
    }
    // 당김의 예고: 당기는 매듭에서 다른 매듭으로 띠.
    if v.tells > 0.0 {
        for p in &w.knot.pulls {
            for (from, to) in w.knot_lines(p.from) {
                let (Some((pa, _)), Some((pb, _))) = (pos(from as usize), pos(to as usize)) else {
                    continue;
                };
                let d = vec3(pb.x - pa.x, 0.0, pb.z - pa.z);
                telegraph(
                    &drape,
                    pa,
                    d.x.atan2_d(d.z),
                    (p.t / KNOT_PULL_TELE).clamp(0.0, 1.0),
                    TeleShape::Lane {
                        len: d.length(),
                        w: KNOT_LINE_HALF * 2.0,
                    },
                    (v.tells / TELLS_BASE).max(TELLS_FLOOR),
                    v.tell_timing,
                );
            }
        }
    }
    // 막 팽팽해진 줄.
    if w.knot.snap_t < SNAP_FLASH {
        let a = 1.0 - w.knot.snap_t / SNAP_FLASH;
        for &(x, y) in &w.knot.snapped {
            if let (Some((pa, _)), Some((pb, _))) = (pos(x as usize), pos(y as usize)) {
                let d = vec3(pb.x - pa.x, 0.0, pb.z - pa.z);
                let len = d.length();
                if len > 1e-3 {
                    drape.lane(
                        pa,
                        d / len,
                        len,
                        KNOT_LINE_HALF * 2.0,
                        with_a(SNAP, SNAP.a * a),
                    );
                }
            }
        }
    }
}
