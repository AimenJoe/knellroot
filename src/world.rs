//! 게임 규칙 하나. 카메라도 소리도 메뉴도 모른다 — `Actions`와 `Basis`(입력 기준)만 받고 `Event`를 내놓는다.
//! 틱은 단계 메서드 순서(nail 0169 R1): tick_lock → tick_player → apply_strike → apply_turn → tick_enemies → collide → cleanup.
use crate::det::Det;
use macroquad::prelude::*;

use crate::ground::Ground;
use crate::input::Actions;
use crate::progression::{cell, link, Cell, Link};
use crate::skills;
use crate::tuning::{
    Tuning, AIR_SHOT_HOVER, AIR_SHOT_MIN, AIR_SHOT_REACH, AIR_VOLLEY, AIR_VOLLEY_SPREAD_DEG,
    BEAT_CUE_MIN, BEAT_CUE_SHOT_ARC, BEAT_CUE_SHOT_REACH, BEAT_WINDOW, BEAT_WINDOW_MIN, BLAST_SHOW,
    BOLT_HEIGHT, BOLT_RADIUS, BOMB_BOUNCE, BOMB_GRAVITY, BOMB_SHOT_REACH, BOMB_SKID, CAST_CHARGES,
    DASH_ATTACK_LATE, DUST_TIME, ELITE_HARD_POISE, ELITE_LINGER_DELAY, ELITE_LINGER_RADIUS,
    FLASK_CHARGES, GROUND_STEP, HEAVY_SWAY, HIT_DY, HIT_HITSTOP, HIT_SWAY, HP_UNIT, LOCK_BOSS_M,
    LOCK_FACE_M, LOCK_HANDOFF, LOCK_LINE_DEG, P, PERFECT_RELEASE, PLAYER_HP, PLAYER_RADIUS,
    RUN_SPEED_X, RUN_STAMINA, SHARD_R, SHARD_RANGE, SHARD_REFLECT_DAMAGE, SHARD_REFLECT_SPEED,
    SHARD_SPEED, STAMINA_DENIED_SHOW, STUN_CHAIN_GRACE, STUN_CHAIN_MAX, TICK_DT,
};
use crate::tuning::{ALERT_RADIUS, HEAR_RANGE, SIGHT_DY, SIGHT_RANGE};
use crate::tuning::{
    LAMP_POOL_BLOW, LAMP_POOL_BURN, LAMP_POOL_DOSE, LAMP_POOL_KINDLE, LAMP_POOL_RADIUS, POOL_LICK,
    SPORE_CLOUD_HEIGHT, SPORE_CLOUD_TIME,
};
use crate::tuning::{PARRY_CHAIN, PARRY_CHAIN_DECAY, PARRY_CHAIN_WIDEN_DEG, RIPOSTE_WINDOW};
use crate::tuning::{SHIELD_BOUNCES, SHIELD_BOUNCE_R};
use crate::weapons::{self, Rb, Shape};

/// 날아가는 것·늦게 터지는 것의 틱 — 단계마다 메서드(0159 R2).
mod ail_tick;
mod bolt_tick;
/// 적 틱 — 단계마다 메서드(0159 R2).
mod borer;
mod bound;
/// 레일 수레(0208 — 작업층의 기믹).
pub mod cart;
/// 모으는 것(0388 6절 — 빈 자리의 잡몹): 갓 쓰러진 것을 되세운다.
mod dust;
pub mod eel;
mod enemy_tick;
mod gather;
/// 쥔 것(0386 7절 — 뿌리의 안쪽의 문지기)의 손가락 · 당김.
mod grasp;
mod grub;
/// 놓지 못한 실(0392 5절 — 뿌리 아래의 문지기)의 마디 · 당김 · 펴짐.
pub mod hold;
pub mod knot;
/// 실 먹는 좀벌레(0388 9절 5 — 빈 자리의 필드 보스)의 다리 갉기.
mod moth;
/// 플레이어 틱 — 단계·상태마다 메서드(0103).
mod player_tick;
/// 당기는 뿌리(0386 — 뿌리의 안쪽의 기믹).
pub mod roots;
pub mod sap;
/// 모인 실(0388 — 빈 자리의 기믹): 실 구덩이 · 실벽 · 다리 · 매듭.
pub mod seam;
pub mod skill_tick;
/// 물길(0390 — 목마른 뿌리의 기믹): 수문 · 물길 · 가시.
pub mod sluice;
mod spider;
/// 플레이어 스윙의 판정 — 단계마다 메서드(0159 R2).
mod strike;
/// 실 감긴 잔재(0388 6절 — 빈 자리의 잡몹): 끌려오는 매듭 · 끊기.
mod strung;
pub mod vent;
mod wade;
mod well;

/// 축 정렬 상자(기둥·벽). 충돌·카메라 당기기에 쓴다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

impl Aabb {
    pub fn center(&self) -> Vec3 {
        (self.min + self.max) * 0.5
    }
    pub fn size(&self) -> Vec3 {
        self.max - self.min
    }
    /// 광선(`from`, 단위 `dir`)이 상자에 들어가는 거리. 안에서 시작하면 0.
    pub fn ray(&self, from: Vec3, dir: Vec3) -> Option<f32> {
        let mut tmin = 0.0f32;
        let mut tmax = f32::INFINITY;
        for i in 0..3 {
            let (o, d, lo, hi) = (from[i], dir[i], self.min[i], self.max[i]);
            if d.abs() < 1e-6 {
                if o < lo || o > hi {
                    return None;
                }
            } else {
                let (mut t1, mut t2) = ((lo - o) / d, (hi - o) / d);
                if t1 > t2 {
                    std::mem::swap(&mut t1, &mut t2);
                }
                tmin = tmin.max(t1);
                tmax = tmax.min(t2);
                if tmin > tmax {
                    return None;
                }
            }
        }
        Some(tmin)
    }
    /// XZ 평면의 원(`p`, `r`)을 상자 밖으로 밀어낸 자리.
    pub fn push_circle(&self, p: Vec3, r: f32) -> Vec3 {
        let cx = p.x.clamp(self.min.x, self.max.x);
        let cz = p.z.clamp(self.min.z, self.max.z);
        let d = vec2(p.x - cx, p.z - cz);
        let len = d.length();
        if len >= r {
            return p;
        }
        if len < 1e-5 {
            // 가운데에 들어갔다: 가장 가까운 면으로.
            let c = self.center();
            let h = self.size() * 0.5;
            let dx = h.x - (p.x - c.x).abs();
            let dz = h.z - (p.z - c.z).abs();
            return if dx < dz {
                vec3(c.x + (h.x + r) * (p.x - c.x).signum(), p.y, p.z)
            } else {
                vec3(p.x, p.y, c.z + (h.z + r) * (p.z - c.z).signum())
            };
        }
        let n = d / len;
        vec3(cx + n.x * r, p.y, cz + n.y * r)
    }
}

/// 입력 기준. 락온이면 스틱 앞 = 대상 쪽, 옆 = 대상 둘레. 카메라가 늦게 도착해도 기준은 즉시 바뀐다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Basis {
    /// 쿼터뷰: 화면 위 = 카메라 요(도)가 가리키는 쪽. 요는 `tuning`의 값이라 월드가 직접 읽는다.
    Quarter {
        yaw: f32,
    },
    Lock(Vec3),
    /// 락온을 푼 뒤 스틱을 쥐고 있는 동안: 풀던 순간의 락온 앞(대상 쪽)을 그대로 쓴다(0010). 화면은 아직 숄더뷰에서
    /// 돌아오는 중이라 곧바로 쿼터뷰 기준으로 바꾸면 쥔 그대로의 스틱이 최대 170° 다른 쪽을 가리켰다.
    Frozen(Vec3),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Swing,
    /// 등딱지가 평타·탄을 튕겼다(0120).
    Deflect {
        at: Vec3,
    },
    Hit {
        at: Vec3,
    },
    EnemyDown {
        at: Vec3,
    },
    PlayerHurt,
    LockOn,
    LockOff,
    /// 락온이 버튼 없이 풀렸다(대상이 쓰러지고 넘길 적이 없음·사라짐·너무 멀어짐, 0181): 카메라는 숄더뷰에 머문다(자유 숄더뷰).
    LockLost,
    /// 락온을 눌렀지만 포자 안개(0346)가 가려 아무도 못 잡았다(0371 — 사장 설문 174-3 "소리 + 글"): 방랑자가 안개 안이거나, 닿는
    /// 거리 안의 적이 모두 안개 안이다. 안개 밖에서 잡을 적이 없을 때는 이것이 아니다(말없이 아무 일도 없다).
    LockFogged,
    /// 땅을 비틀었다(0012·0023). `quarters` = 카메라가 도는 90° 칸 수(+ = 요 +90°, 화면에서 땅이 시계 방향 —
    /// 0이면 캐릭터만 돌아선다, ±2면 180°). 앱이 카메라를 돌린다.
    Turn {
        quarters: i32,
    },
    /// 쏟아진 적이 벽·기둥·아레나 끝에 부딪혔다.
    Slam {
        at: Vec3,
    },
    /// 레일 수레가 떠났다(0208 — 앱이 덜컹 소리).
    CartGo {
        at: Vec3,
    },
    /// 3단계(0208 권양지기): 사슬이 끊겼다 — 앱이 연출(흔들림·소리·글).
    Unchain {
        at: Vec3,
    },
    /// 레일 수레의 예고가 시작했다(0208 — 띠 예고와 같은 소리).
    CartWarn {
        at: Vec3,
    },
    /// 뿌리 구멍(0381)의 고리 예고가 시작했다 — 문지기의 고리 예고와 같은 소리(가까울 때만).
    VentTell {
        at: Vec3,
    },
    /// 뿌리 구멍의 고리가 땅을 뚫고 나왔다(앱이 흙 튐 · 둔한 소리). `bell` = 깨진 종 조각(0383)이 울렸다(종소리 · 울림 빛).
    VentRise {
        at: Vec3,
        bell: bool,
    },
    /// 뿌리 구멍의 고리가 싸우던 적을 휘청이게 했다(피해 없음 — 앱이 맞은 자리에 작은 튐). 울림판(0384)이 띄운 적도.
    VentStagger {
        at: Vec3,
    },
    /// 울림판(0384)의 예고가 시작했다 — 판 위의 돌이 떤다. `echo` = 되울림 판(소리는 판에서 나지 않고 `PlateEcho`가 늦게 낸다).
    PlateTell {
        at: Vec3,
        echo: bool,
    },
    /// 되울림 판의 종소리가 맞은편 벽(`at`)에서 늦게 닿았다(0384 — 앱이 벽의 일렁임 · 소리). `from` = 울린 판: 소리는 그 판 곁
    /// (`PLATE_HEARD`)에서 들린다 — 벽은 판에서 30 m 넘게 떨어져 벽을 잣대로 하면 제 판 위에서 제 판의 메아리를 못 들었다(7차 QA).
    PlateEcho {
        at: Vec3,
        from: Vec3,
    },
    /// 울림판이 위의 것을 띄웠다(0384 — 앱이 돌 튐 · 둔한 소리).
    PlateLift {
        at: Vec3,
    },
    /// 소리 삼키는 달팽이(0384)가 앉은 울림판(`at`)이 뜨는 것을 삼켰다 — 판은 아무것도 띄우지 않았다(앱이 안으로 오므라드는 고리 ·
    /// 삼키는 소리).
    PlateSwallow {
        at: Vec3,
    },
    /// 받아친 줄 매달이(0384)의 줄이 끊겨 몸이 `at`(바닥)에 떨어졌다 — 앱이 흙 · 떨어지는 소리.
    RopeCut {
        at: Vec3,
    },
    /// 당기는 뿌리(0386)의 예고가 시작했다 — `at` = 마디(앱이 곁의 줄만 조이는 소리, 그림은 줄의 테두리가 맡는다).
    RootTell {
        at: Vec3,
    },
    /// 방랑자가 마디(`at`)를 쳐 그 줄이 멈췄다(0386 — 앱이 둔한 탁 · 오므라드는 고리). 끌림이 끝날 때 서로 부딪힌 적의 휘청은
    /// 뿌리 구멍과 같은 `VentStagger`.
    RootStop {
        at: Vec3,
    },
    /// 받아친 뿌리 손(0386)이 땅속으로 들어갔다 — `at` = 손의 자리(앱이 흙 · 둔한 소리). 엮인 잔재의 엮임이 끊겨 양끝이 휘청이는
    /// 것은 뿌리 구멍과 같은 `VentStagger`.
    HandSink {
        at: Vec3,
    },
    /// 쥔 것(0386 7절)의 손가락 마디가 다 닳아 손가락이 펴졌다 — `at` = 그 마디(앱이 풀리는 소리 · 흩어지는 잔뿌리). 그 줄은 다시
    /// 끌지 않는다. 마디를 닳게 한 한 대 한 대는 `Hit`.
    FingerOpen {
        at: Vec3,
    },
    /// 쥔 것의 마지막 손가락이 펴져 빈 손이 바닥에 놓였다(0386 10.4 — 쓰러짐 `EnemyDown`이 아니라 놓음, 그래도 문지기를 이긴 것):
    /// `at` = 손의 자리(앱이 낮게 가라앉는 소리 · 흙).
    Unclasp {
        at: Vec3,
    },
    /// 모인 실(0388)의 매듭이 다 닳아 끊겼다 — `at` = 매듭(앱이 팽팽한 실이 튕기는 소리, `SEAM_HEARD` 안). 실벽이면 쓰러지는 예고,
    /// 다리면 흔들리는 예고가 시작한다(그림이 맡는다). 매듭을 닳게 한 한 대 한 대는 `Hit`.
    KnotCut {
        at: Vec3,
    },
    /// 실벽이 쓰러졌다(띠의 가운데) · 다리가 내려앉았다(자리의 가운데) — 앱이 둔한 쿵 · 흙. 깔린 · 끌려 내려간 적은 저마다 `Slam`.
    SeamFall {
        at: Vec3,
    },
    /// 풀린 실이 짝 자리에 새 다리로 누웠다 — `at` = 자리의 가운데(앱이 실이 감기는 낮은 소리).
    SeamLay {
        at: Vec3,
    },
    /// 수문의 손잡이를 당겼다(0390) — `at` = 손잡이(앱이 걸쇠 소리). 물은 이제 흐르기 시작한다.
    SluicePull {
        at: Vec3,
    },
    /// 앞 물길이 말라 틈에 가시가 돌아오려 한다(예고 `THORN_TELE`의 시작) — `at` = 틈의 가운데(앱이 마른 뿌리가 조이는 소리).
    ThornTell {
        at: Vec3,
    },
    /// 물이 틈에 닿아 가시가 물러났다 — `at` = 틈의 가운데(앱이 물소리).
    ThornFold {
        at: Vec3,
    },
    /// 가시가 솟았다 — `at` = 틈의 가운데(앱이 흙 · 흔들림). 찔린 적은 저마다 `Slam`.
    ThornRise {
        at: Vec3,
    },
    /// 모으는 것(0388 6절)이 다 모아 쓰러졌던 것이 다시 일어섰다 — `at` = 일어선 자리(앱이 실이 감기는 낮은 소리 · 솟는 고리).
    Regather {
        at: Vec3,
    },
    /// 다시 맺힌 매듭(0388 7절)의 마지막 매듭이 끊겨 빈 자리의 실이 풀렸다(쓰러짐 `EnemyDown`이 아니라 풀림 — 그래도 문지기를 이긴
    /// 것): `at` = 빈 자리, `to` = 풀린 실이 흘러가는 곳(싸움터 북동쪽의 마른 뿌리 — 앱이 그쪽에서 종소리 하나, 실 띠는 그림이 맡는다).
    Unravel {
        at: Vec3,
        to: Vec3,
    },
    /// 다시 맺힌 매듭(0388 7절)의 실의 울타리가 방랑자를 안쪽으로 밀기 시작했다(Stage 7 QA 7 — 닿은 동안은 한 번): `at` = 닿은
    /// 울타리의 자리(앱이 실이 튕기는 작은 소리 · 가벼운 흔들림, 그 자리의 띠가 잠깐 빛난다).
    FenceTouch {
        at: Vec3,
    },
    /// 적의 공격이 풀렸다(0269 — 예고와 따로, 맞든 안 맞든 판정이 나간 틱): `at` = 그 공격이 떨어진 바닥(몸·심은 자리·돌진이 닿은 자리),
    /// `dir` = 적이 바라보는 쪽, `blow` = 꼴과 크기(판정과 같은 값), `boss` = 문지기·보스(더 크게). 앱이 이펙트로만 쓴다.
    EnemyStrike {
        at: Vec3,
        dir: Vec3,
        blow: crate::enemy::Blow,
        boss: bool,
    },
    /// 지연 공격이 곧 풀린다(0128 — 정점에서 버티던 적이 내리치기 직전, 앱이 소리를 낸다).
    Release {
        at: Vec3,
    },
    /// 보스가 체력 반 아래로 깨어났다(핵이 밝아지고 빨라진다).
    Rouse {
        at: Vec3,
    },
    /// 잔불을 주웠다(0064 M1) — 조각 하나의 값.
    Ember {
        value: u32,
    },
    /// 방패로 막았다(0223): 체력 대신 기력이 깎였다.
    Guard {
        at: Vec3,
    },
    /// 막기가 깨졌다(0223): 기력이 바닥나 휘청인다.
    GuardBreak {
        at: Vec3,
    },
    /// 타입 게이지가 가득 찼다(0223 V2): 화상이 붙음·묶임·금 감(울림은 `Toll`, 터짐은 `AilBurst`).
    Ail {
        at: Vec3,
        kind: crate::status::Kind,
    },
    /// 화상이 탔다(초마다 — 0223 V2).
    Burn {
        at: Vec3,
    },
    /// 날카로움의 상처에서 피가 샜다(움직인 만큼 — 0270 B). `dir` = 걸어가던 쪽.
    Bleed {
        at: Vec3,
        dir: Vec3,
    },
    /// 언 적이 깨졌다(0270 B 서리).
    Shatter {
        at: Vec3,
    },
    /// 흡수: 표지가 붙은 적을 쳐서 방랑자에게 돌아왔다(0270 B — `from` = 그 적, 틱에 한 번).
    Drain {
        from: Vec3,
    },
    /// 울렸다(0223 V2): `at` 둘레 `radius` m의 적을 치고 게이지를 나눠 줬다.
    Toll {
        at: Vec3,
        radius: f32,
    },
    /// 화상 중에 묶여 터졌다(0223 V2 겹침).
    AilBurst {
        at: Vec3,
        radius: f32,
    },
    /// 주무기와 부무기를 바꿔 들었다(0223 → 0261 바꾸기 버튼). `to` = 새로 든 주무기.
    WeaponSwap {
        to: weapons::Id,
    },
    /// 교체 공격(0272 1b): 바꿔 든 무기 `to`가 들어오며 한 타를 냈다(`WeaponSwap`과 같은 틱) — 앱이 이펙트·소리·힌트로 쓴다.
    SwapStrike {
        at: Vec3,
        dir: Vec3,
        to: weapons::Id,
    },
    /// 패링 성공(0025): 적의 근접 공격을 튕겼다.
    Parry {
        at: Vec3,
    },
    /// 패링으로 드러난 적에게 치명타(0025).
    Crit {
        at: Vec3,
    },
    /// 내려찍기가 땅에 닿았다(0027).
    Plunge {
        at: Vec3,
    },
    /// 강공격이 다 모였다(0030) — 떼면 센 것이 나간다는 신호.
    Charged,
    /// 등잔을 삼켰다(0031) — 체력이 올랐다.
    Gulp {
        at: Vec3,
    },
    /// 등잔을 눌렀지만 못 마신다(가득이거나 0) — HUD가 횟수를 깜빡인다.
    FlaskDenied,
    /// 강타가 맞았다(0030).
    Smash {
        at: Vec3,
    },
    /// RB가 나갔다(0048 마법 탄 → 0274 ②b 종류마다): `look` = 탄의 꼴(`weapons::Bolt::look` — 소리·번쩍임이 꼴로 갈린다).
    Cast {
        at: Vec3,
        look: weapons::Look,
    },
    /// 신성한 빛이 내려 꽂혔다(0274 ②b — 망치의 RB): 그 자리 둘레 `radius` m를 쳤다.
    Smite {
        at: Vec3,
        radius: f32,
    },
    /// 가시 씨앗이 떨어져 뿌리가 솟았다(0274 ⑤ — 낫의 RB): 그 자리 둘레 `radius` m를 찔렀다.
    Sprout {
        at: Vec3,
        radius: f32,
    },
    /// 던진 창이 손에 돌아왔다(0274 ②b — 날아 돌아왔거나 평타로 불러들였다).
    JavelinBack {
        at: Vec3,
    },
    /// 칸이 모자라 마법을 못 쐈다(0048) — HUD 칸이 깜빡인다.
    CastDenied,
    /// 기력이 모자라 행동이 막혔다(0088) — 막대가 깜빡이며 떨리고, 머리 위 땀방울, "안 됨" 소리.
    StaminaDenied,
    /// 적의 자세가 깨졌다(0051) — 휘청 + 드러남.
    Break {
        at: Vec3,
    },
    /// 등짐꾼의 짐이 깨졌다(0216 W2 — 자세가 처음 깨질 때).
    LoadBreak {
        at: Vec3,
    },
    /// 망치 강타의 금 간 땅이 여진으로 터졌다(0051).
    Aftershock {
        at: Vec3,
    },
    /// 수류탄이 터졌다(0051).
    Boom {
        at: Vec3,
    },
    /// 모으기 공격을 딱 맞춰 뗐다(0051 지팡이 → 0078 모든 무기의 강타·쇠뇌 모은 사격).
    Perfect {
        at: Vec3,
    },
    /// 수류탄을 던졌다(0051).
    Throw,
    /// 박자에 맞춘 평타가 나갔다 — 스태미나를 쓰지 않았다(2026-11-07).
    Beat,
    /// 스킬(0151)을 눌러 시동이 걸렸다 — 앱이 휘두르는 소리를 낸다.
    SkillStart {
        id: skills::Id,
    },
    /// 스킬의 판정이 나간 순간(휘돌이는 바퀴마다, 가로지르기는 내딛는 순간) — 이펙트의 자리와 쪽.
    Skill {
        id: skills::Id,
        at: Vec3,
        dir: Vec3,
    },
    /// 스킬을 눌렀지만 아직 대기 중 — HUD 칸이 깜빡인다.
    SkillDenied,
    /// 큰 기술(0151)의 시동(세계가 멈춘다)과 땅이 뒤집힌 순간.
    UltStart,
    Ult {
        at: Vec3,
    },
    /// 큰 기술 게이지가 가득 찼다.
    UltReady,
    /// 끌어모으기의 "모인 자리"(0158 G1)가 터졌다.
    SkillBurst {
        at: Vec3,
    },
    /// 되찾는 생기(0214): 패링 셋으로 체력 한 눈금이 돌아왔다.
    Mend {
        at: Vec3,
    },
    /// 막아치기(0214)가 적의 준비하던 공격을 끊었다.
    Interrupt {
        at: Vec3,
    },
    /// 뿌리 솟기(0214): 뿌리 하나가 솟았다.
    RootSpike {
        at: Vec3,
    },
    /// 버팀(0158 G2)이 한 대를 받아냈다 — 받아낸 수(`n`번째).
    Soak {
        at: Vec3,
        n: u8,
    },
    /// 되울림(0158 G2): 패링이 둘레 `radius` m를 울렸다.
    EchoRing {
        at: Vec3,
        radius: f32,
    },
    /// 던지기(0158 G2): 든 것이 끝에서 되돌았다 / 끝에서 터졌다(박힌 자리) / 손으로 돌아왔다.
    ThrowTurn {
        at: Vec3,
    },
    ThrowBoom {
        at: Vec3,
        radius: f32,
    },
    ThrowBack {
        at: Vec3,
    },
    /// 잔불 흩기(0158 G2): 불티가 그 안의 적을 한 번 태웠다(`every`초마다). 눈발·뿌리 덫(0270 C3)도 같은 길 — `kind` = 그 타입
    /// (그림·소리가 가른다).
    FieldPulse {
        at: Vec3,
        radius: f32,
        kind: crate::status::Kind,
    },
    /// 큰 기술 몰아치기(0158 G2)가 시작됐다(시동이 끝난 순간).
    Flurry {
        at: Vec3,
    },
    /// 큰 기술 한 줄기(0158 G2)가 앞 `len` m(반 폭 `half` m)를 갈랐다.
    LineCut {
        at: Vec3,
        dir: Vec3,
        len: f32,
        half: f32,
    },
    /// 큰 기술 큰 종(0270 C3)이 둘레 `radius` m를 울렸다.
    GreatBell {
        at: Vec3,
        radius: f32,
    },
    /// 큰 기술 눈보라(0270 C3)가 일었다(둘레 `radius` m — 그 뒤는 따르는 마당의 `FieldPulse`).
    Blizzard {
        at: Vec3,
        radius: f32,
    },
    /// 큰 기술 화살비(0272)가 `at` 둘레 `radius` m에 내리기 시작했다(`from` = 쏜 자리 — 그 뒤는 놓인 마당의 `FieldPulse`).
    ArrowRain {
        from: Vec3,
        at: Vec3,
        radius: f32,
    },
    /// 큰 기술 질풍 찌르기(0272 2단계)의 찌름 하나 — 앞 `len` m(반 폭 `half` m), 마지막 찌름이면 `last`.
    GaleThrust {
        at: Vec3,
        dir: Vec3,
        len: f32,
        half: f32,
        last: bool,
    },
    /// 천 개의 손바닥(0286 — 몽크)의 타 하나 — `at`(방랑자) 앞 `dir`으로 `reach` m의 부채꼴, 마지막 타면 `last`.
    PalmBlow {
        at: Vec3,
        dir: Vec3,
        reach: f32,
        last: bool,
    },
    /// 그림자 습격(0274 ③): 방랑자가 `from`에서 `to`(그 적의 등 뒤)로 숨어들었다.
    Blink {
        from: Vec3,
        to: Vec3,
    },
    /// 그림자 습격의 찌름 하나 — `at`(방랑자) 앞 `dir`, 마지막 찌름이면 `last`.
    AmbushStab {
        at: Vec3,
        dir: Vec3,
        last: bool,
    },
    /// 칼바람(0274 ④)의 휩쓸기 하나 — `at`(방랑자) 둘레 `radius` m, 마지막 휩쓸기면 `last`.
    TempestSweep {
        at: Vec3,
        radius: f32,
        last: bool,
    },
    /// 깨어나는 숲(0274 ⑤)의 고리 하나 — `at`(방랑자) 둘레 `radius` m까지 가시 뿌리가 솟았다, 마지막 고리면 `last`.
    GrovePulse {
        at: Vec3,
        radius: f32,
        last: bool,
    },
    /// 치른 값(0274 ⑥ — 완드 판의 큰 기술)의 한 박 — `at`(방랑자) 둘레 `radius` m: 첫 박 = 번지는 저주(균열), 마지막 박(`last`) = 터지는 울림.
    PricePulse {
        at: Vec3,
        radius: f32,
        last: bool,
    },
    /// 저주 새기기(0274 ⑥): `at`의 적에게 저주의 표가 새겨졌다.
    Hexed {
        at: Vec3,
    },
    /// 저주가 옮았다(0274 ⑥): 표를 지닌 채 쓰러진 `from`에서 `to`의 적으로.
    HexJump {
        from: Vec3,
        to: Vec3,
    },
    /// 죽음의 울림(0274 ⑥ — 완드의 주특성 치른 값): 금 간 채 쓰러진 `at`의 둘레로 울림이 번졌다.
    DeathKnell {
        at: Vec3,
    },
    /// 기도하는 손(0276 — 망치의 빈 손): 한 모금을 삼킨 순간 둘레 `radius` m에 울림 고리가 퍼졌다.
    Prayer {
        at: Vec3,
        radius: f32,
    },
    /// 겹치는 박(0405): 박자 타가 맞은 자리를 한 번 더 쳤다.
    BeatEcho {
        at: Vec3,
    },
    /// 비운 자리(0405): 회피로 공격을 흘린 자리 `at`의 둘레 `radius` m가 터졌다.
    VacantBurst {
        at: Vec3,
        radius: f32,
    },
    /// 덫을 놓았다(0276 — 쇠뇌의 빈 손).
    SnareSet {
        at: Vec3,
    },
    /// 덫이 물었다(밟은 적이 묶였다).
    SnareSnap {
        at: Vec3,
    },
    /// 던진 방패가 적에서 다음 적으로 튕겼다(0276 — 하데스의 방패).
    ShieldBounce {
        at: Vec3,
    },
    /// 들이받기가 나갔다(0276): 방랑자 자리 · 쪽 · 모인 힘 0..1.
    Rush {
        at: Vec3,
        dir: Vec3,
        power: f32,
    },
    /// 급소가 들었다(0277 — 쌍단검의 주특성 `Art::sneak` · 그림자 걸음): `at`의 적에게 이 타가 급소로 들어갔다(`wound` 한 곳).
    /// 앱이 맞은 자리의 날카로운 번쩍임과 짧은 소리로.
    Sneak {
        at: Vec3,
    },
    /// 분노가 가득 찼다(0277 — 대검의 주특성 `Art::fury`): 아래에서 1로 넘어선 틱에 한 번, `FURY_REARM` 밑으로 내려가야 다시(`watch_fury`).
    FuryFull {
        at: Vec3,
    },
    /// 걸어 당겼다(0277 — 낫의 셋째 타 · 강공격 · 걸어 당기기): `at`의 적이 방랑자 쪽으로 끌려온다(그동안 `Enemy::tug`).
    Pull {
        at: Vec3,
    },
    /// 무거운 평타가 맞았다(0284 — 대검의 휩쓸기, 무기 표의 `Hit::windup` > 1): 맞힌 휘두르기마다 한 번, 처음 맞은 적의 발밑 `at`.
    /// 앱이 둔한 쿵 · 큰 킥 · 발밑 먼지로(평타의 `Hit`은 그대로 함께 난다).
    Heft {
        at: Vec3,
    },
    /// 고인 물 칸을 걷는 발밑의 파문(0301 — 방랑자는 `tuning::WADE_STRIDE`마다, `foe`는 물속을 걷는 적). 규칙은 없다(그림 · 소리만).
    Wade {
        at: Vec3,
        foe: bool,
    },
    /// 고인 물 칸에 내려앉았다(0301 — 구르기의 끝 · 뛰어내린 착지): 물 튀김.
    Splash {
        at: Vec3,
    },
    /// 갈라지는 엘리트(0341)가 쓰러진 자리에서 작은 것 둘이 나왔다.
    Split {
        at: Vec3,
    },
    /// 부르는 엘리트(0341)가 불렀다: 둘레 `radius`의 서 있는 적이 깼다.
    Call {
        at: Vec3,
        radius: f32,
    },
    /// 등잔 진 잔재(0344)가 쓰러져 등잔이 깨졌다: 그 자리에 잔불 웅덩이가 번진다(`radius`까지).
    LampBreak {
        at: Vec3,
        radius: f32,
    },
    /// 잔불 웅덩이(0344)가 다 번져 불이 붙었다 — 이제부터 그 안에 선 것을 태운다(0356: 위험해지는 순간을 소리 · 불길로 알린다).
    LampIgnite {
        at: Vec3,
        radius: f32,
    },
    /// 포자 버섯(0346)이 터졌다: 몸은 사라지고 그 자리에 안개가 남는다(`radius`까지 — 피해 없음, 락온을 가린다).
    SporeBurst {
        at: Vec3,
        radius: f32,
    },
    /// 먼지 잔재(0390 6절)가 맞아 먼지가 일었다(`radius`까지 — 피해 없음, 안개처럼 락온과 눈을 가린다).
    DustRise {
        at: Vec3,
        radius: f32,
    },
    /// 마른 우물지기(0390 7절)가 양동이를 채웠다: 물(`wet`)이거나 우물 바닥의 마른 흙.
    PailFill {
        at: Vec3,
        wet: bool,
    },
    /// 마른 뿌리 기둥(0390 7절): 사슴벌레의 턱이 박혔거나(`broke` 거짓) 뽑히며 부서졌다.
    SapPillar {
        at: Vec3,
        broke: bool,
    },
    /// 놓지 못한 실(0392 5절)의 마디가 한 칸 풀렸다(받아친 가닥 · 팽팽히 남은 가닥을 친 타): `at` = 그 마디.
    HoldSlack {
        at: Vec3,
    },
    /// 놓지 못한 실의 마디가 펴졌다(세 칸이 다 풀렸다 — 쓰러짐이 아니다): `at` = 그 마디.
    HoldUnfold {
        at: Vec3,
    },
    /// 놓지 못한 실의 마디 넷이 다 펴져 실이 놓였다(쓰러짐 `EnemyDown`이 아니라 놓임 — 그래도 문지기를 이긴 것): `at` = 곧은 뿌리.
    HoldRelease {
        at: Vec3,
    },
    /// 놓지 못한 실의 마지막 가닥이 방랑자를 쥐었다(0392 3절 — 피해 없음, 여기서부터는 싸움이 아니다): `at` = 방랑자.
    HoldGrip {
        at: Vec3,
    },
    /// 광차 탄 것(0347)의 수레가 뒤집혔다: 탄 것이 휘청여 굴러 나왔다 — 수레는 그 자리에 넘어져 다시 돌지 않는다.
    CartTip {
        at: Vec3,
    },
    /// 천 쓴 것(0345)의 천이 타를 먹었다: 체력은 그대로, 자세만 깎였다(튕김 `Deflect`의 자리 — 소리 · 이펙트가 다르다).
    Muffle {
        at: Vec3,
    },
    /// 천 쓴 것(0345)의 천이 벗겨졌다(자세가 처음 깨질 때) — 그 뒤로는 보통 잔재다.
    Unveil {
        at: Vec3,
    },
}

#[cfg(any(test, feature = "dev"))]
impl Event {
    /// 갈래의 수(0278 R12 — 사건 덮개 시험).
    #[cfg(test)]
    pub const COUNT: usize = 131;

    /// 갈래의 번호(0278 R12): 와일드카드 없는 match라 새 갈래는 여기서 컴파일이 깨진다 — 다음 번호 + `samples`에 표본 한 줄 +
    /// `COUNT`. 사건 덮개 시험(소리 `app::play` · 이펙트 `fx`)이 표본을 돈다.
    #[cfg(test)]
    pub fn ordinal(&self) -> usize {
        match self {
            Event::Swing => 0,
            Event::Deflect { .. } => 1,
            Event::Hit { .. } => 2,
            Event::EnemyDown { .. } => 3,
            Event::PlayerHurt => 4,
            Event::LockOn => 5,
            Event::LockOff => 6,
            Event::LockLost => 7,
            Event::Turn { .. } => 8,
            Event::Slam { .. } => 9,
            Event::CartGo { .. } => 10,
            Event::Unchain { .. } => 11,
            Event::CartWarn { .. } => 12,
            Event::EnemyStrike { .. } => 13,
            Event::Release { .. } => 14,
            Event::Rouse { .. } => 15,
            Event::Ember { .. } => 16,
            Event::Guard { .. } => 17,
            Event::GuardBreak { .. } => 18,
            Event::Ail { .. } => 19,
            Event::Burn { .. } => 20,
            Event::Bleed { .. } => 21,
            Event::Shatter { .. } => 22,
            Event::Drain { .. } => 23,
            Event::Toll { .. } => 24,
            Event::AilBurst { .. } => 25,
            Event::WeaponSwap { .. } => 26,
            Event::SwapStrike { .. } => 27,
            Event::Parry { .. } => 28,
            Event::Crit { .. } => 29,
            Event::Plunge { .. } => 30,
            Event::Charged => 31,
            Event::Gulp { .. } => 32,
            Event::FlaskDenied => 33,
            Event::Smash { .. } => 34,
            Event::Cast { .. } => 35,
            Event::Smite { .. } => 36,
            Event::Sprout { .. } => 37,
            Event::JavelinBack { .. } => 38,
            Event::CastDenied => 39,
            Event::StaminaDenied => 40,
            Event::Break { .. } => 41,
            Event::LoadBreak { .. } => 42,
            Event::Aftershock { .. } => 43,
            Event::Boom { .. } => 44,
            Event::Perfect { .. } => 45,
            Event::Throw => 46,
            Event::Beat => 47,
            Event::SkillStart { .. } => 48,
            Event::Skill { .. } => 49,
            Event::SkillDenied => 50,
            Event::UltStart => 51,
            Event::Ult { .. } => 52,
            Event::UltReady => 53,
            Event::SkillBurst { .. } => 54,
            Event::Mend { .. } => 55,
            Event::Interrupt { .. } => 56,
            Event::RootSpike { .. } => 57,
            Event::Soak { .. } => 58,
            Event::EchoRing { .. } => 59,
            Event::ThrowTurn { .. } => 60,
            Event::ThrowBoom { .. } => 61,
            Event::ThrowBack { .. } => 62,
            Event::FieldPulse { .. } => 63,
            Event::Flurry { .. } => 64,
            Event::LineCut { .. } => 65,
            Event::GreatBell { .. } => 66,
            Event::Blizzard { .. } => 67,
            Event::ArrowRain { .. } => 68,
            Event::GaleThrust { .. } => 69,
            Event::Blink { .. } => 70,
            Event::AmbushStab { .. } => 71,
            Event::TempestSweep { .. } => 72,
            Event::GrovePulse { .. } => 73,
            Event::PricePulse { .. } => 74,
            Event::Hexed { .. } => 75,
            Event::HexJump { .. } => 76,
            Event::DeathKnell { .. } => 77,
            Event::Prayer { .. } => 78,
            Event::SnareSet { .. } => 79,
            Event::SnareSnap { .. } => 80,
            Event::ShieldBounce { .. } => 81,
            Event::Rush { .. } => 82,
            Event::Sneak { .. } => 83,
            Event::FuryFull { .. } => 84,
            Event::Pull { .. } => 85,
            Event::Heft { .. } => 86,
            Event::PalmBlow { .. } => 87,
            Event::Wade { .. } => 88,
            Event::Splash { .. } => 89,
            Event::Split { .. } => 90,
            Event::Call { .. } => 91,
            Event::LampBreak { .. } => 92,
            Event::Muffle { .. } => 93,
            Event::Unveil { .. } => 94,
            Event::SporeBurst { .. } => 95,
            Event::CartTip { .. } => 96,
            Event::LampIgnite { .. } => 97,
            Event::LockFogged => 98,
            Event::VentTell { .. } => 99,
            Event::VentRise { .. } => 100,
            Event::VentStagger { .. } => 101,
            Event::PlateTell { .. } => 102,
            Event::PlateEcho { .. } => 103,
            Event::PlateLift { .. } => 104,
            Event::RopeCut { .. } => 105,
            Event::PlateSwallow { .. } => 106,
            Event::RootTell { .. } => 107,
            Event::RootStop { .. } => 108,
            Event::HandSink { .. } => 109,
            Event::FingerOpen { .. } => 110,
            Event::Unclasp { .. } => 111,
            Event::KnotCut { .. } => 112,
            Event::SeamFall { .. } => 113,
            Event::SeamLay { .. } => 114,
            Event::Regather { .. } => 115,
            Event::Unravel { .. } => 116,
            Event::FenceTouch { .. } => 117,
            Event::SluicePull { .. } => 118,
            Event::ThornTell { .. } => 119,
            Event::ThornFold { .. } => 120,
            Event::ThornRise { .. } => 121,
            Event::DustRise { .. } => 122,
            Event::PailFill { .. } => 123,
            Event::SapPillar { .. } => 124,
            Event::HoldSlack { .. } => 125,
            Event::HoldUnfold { .. } => 126,
            Event::HoldRelease { .. } => 127,
            Event::HoldGrip { .. } => 128,
            Event::BeatEcho { .. } => 129,
            Event::VacantBurst { .. } => 130,
        }
    }

    /// 갈래마다 표본 하나(0278 R12) — 번호 차례로. 개발판의 덫(0330 `app/trap.rs`)이 사건의 이름을 여기서 안다.
    pub fn samples() -> Vec<Event> {
        let at = vec3(1.0, 0.0, -2.0);
        let dir = Vec3::Z;
        vec![
            Event::Swing,
            Event::Deflect { at },
            Event::Hit { at },
            Event::EnemyDown { at },
            Event::PlayerHurt,
            Event::LockOn,
            Event::LockOff,
            Event::LockLost,
            Event::Turn { quarters: 1 },
            Event::Slam { at },
            Event::CartGo { at },
            Event::Unchain { at },
            Event::CartWarn { at },
            Event::EnemyStrike {
                at,
                dir,
                blow: crate::enemy::Blow::Around { r: 1.6 },
                boss: false,
            },
            Event::Release { at },
            Event::Rouse { at },
            Event::Ember { value: 3 },
            Event::Guard { at },
            Event::GuardBreak { at },
            Event::Ail {
                at,
                kind: crate::status::Kind::Ember,
            },
            Event::Burn { at },
            Event::Bleed { at, dir },
            Event::Shatter { at },
            Event::Drain { from: at },
            Event::Toll { at, radius: 3.0 },
            Event::AilBurst { at, radius: 2.5 },
            Event::WeaponSwap {
                to: weapons::Id::Hammer,
            },
            Event::SwapStrike {
                at,
                dir,
                to: weapons::Id::Hammer,
            },
            Event::Parry { at },
            Event::Crit { at },
            Event::Plunge { at },
            Event::Charged,
            Event::Gulp { at },
            Event::FlaskDenied,
            Event::Smash { at },
            Event::Cast {
                at,
                look: weapons::Look::Axe,
            },
            Event::Smite { at, radius: 1.4 },
            Event::Sprout { at, radius: 1.6 },
            Event::JavelinBack { at },
            Event::CastDenied,
            Event::StaminaDenied,
            Event::Break { at },
            Event::LoadBreak { at },
            Event::Aftershock { at },
            Event::Boom { at },
            Event::Perfect { at },
            Event::Throw,
            Event::Beat,
            Event::SkillStart {
                id: skills::Id::Whirl,
            },
            Event::Skill {
                id: skills::Id::Whirl,
                at,
                dir,
            },
            Event::SkillDenied,
            Event::UltStart,
            Event::Ult { at },
            Event::UltReady,
            Event::SkillBurst { at },
            Event::Mend { at },
            Event::Interrupt { at },
            Event::RootSpike { at },
            Event::Soak { at, n: 2 },
            Event::EchoRing { at, radius: 4.0 },
            Event::ThrowTurn { at },
            Event::ThrowBoom { at, radius: 2.5 },
            Event::ThrowBack { at },
            Event::FieldPulse {
                at,
                radius: 4.0,
                kind: crate::status::Kind::Ember,
            },
            Event::Flurry { at },
            Event::LineCut {
                at,
                dir,
                len: 12.0,
                half: 1.2,
            },
            Event::GreatBell { at, radius: 6.0 },
            Event::Blizzard { at, radius: 5.0 },
            Event::ArrowRain {
                from: Vec3::ZERO,
                at,
                radius: 3.0,
            },
            Event::GaleThrust {
                at,
                dir,
                len: 6.0,
                half: 0.8,
                last: false,
            },
            Event::Blink {
                from: Vec3::ZERO,
                to: at,
            },
            Event::AmbushStab {
                at,
                dir,
                last: false,
            },
            Event::TempestSweep {
                at,
                radius: 3.0,
                last: false,
            },
            Event::GrovePulse {
                at,
                radius: 3.0,
                last: false,
            },
            Event::PricePulse {
                at,
                radius: 3.0,
                last: false,
            },
            Event::Hexed { at },
            Event::HexJump {
                from: Vec3::ZERO,
                to: at,
            },
            Event::DeathKnell { at },
            Event::Prayer { at, radius: 3.0 },
            Event::SnareSet { at },
            Event::SnareSnap { at },
            Event::ShieldBounce { at },
            Event::Rush {
                at,
                dir,
                power: 0.6,
            },
            Event::Sneak { at },
            Event::FuryFull { at },
            Event::Pull { at },
            Event::Heft { at },
            Event::PalmBlow {
                at,
                dir,
                reach: 2.6,
                last: false,
            },
            Event::Wade { at, foe: false },
            Event::Splash { at },
            Event::Split { at },
            Event::Call { at, radius: 14.0 },
            Event::LampBreak { at, radius: 1.8 },
            Event::Muffle { at },
            Event::Unveil { at },
            Event::SporeBurst { at, radius: 2.5 },
            Event::CartTip { at },
            Event::LampIgnite { at, radius: 1.8 },
            Event::LockFogged,
            Event::VentTell { at },
            Event::VentRise { at, bell: false },
            Event::VentStagger { at },
            Event::PlateTell { at, echo: false },
            Event::PlateEcho { at, from: at },
            Event::PlateLift { at },
            Event::RopeCut { at },
            Event::PlateSwallow { at },
            Event::RootTell { at },
            Event::RootStop { at },
            Event::HandSink { at },
            Event::FingerOpen { at },
            Event::Unclasp { at },
            Event::KnotCut { at },
            Event::SeamFall { at },
            Event::SeamLay { at },
            Event::Regather { at },
            Event::Unravel { at, to: at },
            Event::FenceTouch { at },
            Event::SluicePull { at },
            Event::ThornTell { at },
            Event::ThornFold { at },
            Event::ThornRise { at },
            Event::DustRise { at, radius: 1.8 },
            Event::PailFill { at, wet: true },
            Event::SapPillar { at, broke: true },
            Event::HoldSlack { at },
            Event::HoldUnfold { at },
            Event::HoldRelease { at },
            Event::HoldGrip { at },
            Event::BeatEcho { at },
            Event::VacantBurst { at, radius: 2.8 },
        ]
    }

    /// 시험의 표본(0278 R15 · R25 준비): 표본(`samples`) + 반응이 실린 값으로 갈리는 것들(스킬 34 · 타입 · 탄의 꼴 · 적의 큰 타 ·
    /// 여러 타의 마지막) — 소리 표(`app::cue`)와 이펙트 트레이스(`fx::traces`)가 같이 쓴다.
    #[cfg(test)]
    pub fn varied() -> Vec<Event> {
        use crate::enemy::Blow;
        use Event as E;
        let at = vec3(1.0, 0.0, -2.0);
        let dir = Vec3::Z;
        let mut events = Event::samples();
        for id in crate::skills::IDS {
            events.push(E::SkillStart { id });
            events.push(E::Skill { id, at, dir });
        }
        let kinds = [
            crate::status::Kind::Physical,
            crate::status::Kind::Ember,
            crate::status::Kind::Root,
            crate::status::Kind::Knell,
            crate::status::Kind::Rift,
            crate::status::Kind::Shock,
            crate::status::Kind::Sharp,
            crate::status::Kind::Frost,
            crate::status::Kind::Drain,
        ];
        for kind in kinds {
            events.push(E::Ail { at, kind });
            events.push(E::FieldPulse {
                at,
                radius: 4.0,
                kind,
            });
        }
        for look in crate::weapons::Look::ALL {
            events.push(E::Cast { at, look });
        }
        let blows = [
            Blow::Around { r: 1.6 },
            Blow::Cone { r: 2.0, arc: 90.0 },
            Blow::Spot { r: 1.2 },
            Blow::Ram,
            Blow::Quake { r: 4.0 },
            Blow::Line { len: 6.0 },
            Blow::Hook { len: 5.0 },
            Blow::Volley,
        ];
        for blow in blows {
            for boss in [false, true] {
                events.push(E::EnemyStrike {
                    at,
                    dir,
                    blow,
                    boss,
                });
            }
        }
        for last in [false, true] {
            events.push(E::GaleThrust {
                at,
                dir,
                len: 6.0,
                half: 0.8,
                last,
            });
            events.push(E::AmbushStab { at, dir, last });
            events.push(E::TempestSweep {
                at,
                radius: 3.0,
                last,
            });
            events.push(E::GrovePulse {
                at,
                radius: 3.0,
                last,
            });
            events.push(E::PricePulse {
                at,
                radius: 3.0,
                last,
            });
        }
        events.push(E::Turn { quarters: -2 });
        // 0286: 몽크의 큰 기술 — 끝에 붙인다(앞의 표본 차례가 그대로이게).
        events.push(E::PalmBlow {
            at,
            dir,
            reach: 2.6,
            last: true,
        });
        // 깨진 종 조각(0383)의 고리: 종소리 · 울림 빛(뿌리 구멍의 것은 표본에 있다). 끝에 붙인다.
        events.push(E::VentRise { at, bell: true });
        events
    }

    /// 갈래의 이름(Debug의 머리) — 덮개 시험의 목록이 읽는다.
    pub fn variant(&self) -> String {
        let d = format!("{self:?}");
        d.split([' ', '{', '(']).next().unwrap_or("").to_string()
    }
}

/// 0278 R12: 표본이 갈래마다 하나씩, 번호 차례로 빠짐없이 있다.
#[cfg(test)]
#[test]
fn event_samples_cover_every_variant_once() {
    let s = Event::samples();
    assert_eq!(s.len(), Event::COUNT, "one sample per variant");
    for (i, e) in s.iter().enumerate() {
        assert_eq!(e.ordinal(), i, "{e:?} out of order");
    }
}

/// 금 간 땅(0051, 망치 여진): `left`초 뒤 둘레를 친다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crack {
    pub pos: Vec3,
    pub left: f32,
    pub radius: f32,
    pub damage: i32,
    pub poise: f32,
}

/// 신성한 빛(0274 ②b — 망치의 RB): 겨눈 자리에 `left`초 뒤 내려 꽂혀 둘레 `radius` m를 친다(울림을 쌓는다). 렌더가 그동안 모이는 빛을 그린다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Smite {
    pub pos: Vec3,
    pub left: f32,
    pub radius: f32,
    pub damage: i32,
    pub poise: f32,
    pub dose: crate::status::Dose,
    /// 꽂혔다(그 뒤 `SMITE_SHOW`초 동안 빛기둥이 남아 옅어진다 — 그림만, `left`는 음수로 흐른다).
    pub struck: bool,
    /// 탄의 꼴(`Look::Light` 신성한 빛 · `Look::Seed` 가시 씨앗 0274 ⑤)과 떠난 자리(씨앗이 날아가는 포물선의 처음 — 그림만).
    pub look: weapons::Look,
    pub from: Vec3,
}

/// 수류탄(0051): 포물선으로 날아 땅에서 튕기다 도화선이 다하면(또는 쇠뇌 볼트에 맞으면) 터진다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bomb {
    pub pos: Vec3,
    pub prev: Vec3,
    pub vel: Vec3,
    pub fuse: f32,
    pub radius: f32,
    pub damage: i32,
    pub poise: f32,
    /// 뿌리 씨앗(0231 — 활): 터진 자리의 적에게 쌓는 뿌리 게이지. 0 = 화약.
    pub root: f32,
}

/// 맞힌 자리의 불똥(그림만 — 렌더가 읽는다, 2026-11-06): 맞은 쪽으로 튀어 떨어지며 짧게 산다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spark {
    pub pos: Vec3,
    pub vel: Vec3,
    pub age: f32,
    /// 강타·치명타의 큰 불똥.
    pub big: bool,
}

/// 불똥이 사는 시간(초).
pub const SPARK_LIFE: f32 = 0.22;

/// 맞힌 자리 `at`에서 맞은 쪽 `dir`로 퍼지는 불똥(같은 스윙 = 같은 무늬, 난수 없이).
pub fn sparks_at(at: Vec3, dir: Vec3, swing: u32, big: bool) -> Vec<Spark> {
    let n = if big { 9 } else { 6 };
    let side = vec3(-dir.z, 0.0, dir.x);
    (0..n)
        .map(|i| {
            let h = (swing
                .wrapping_mul(2654435761)
                .wrapping_add(i as u32 * 40503)
                >> 8)
                & 0xffff;
            let r = h as f32 / 65535.0;
            let spread = (i as f32 / (n - 1) as f32 - 0.5) * 1.6 + (r - 0.5) * 0.4;
            let speed = if big { 9.0 } else { 6.5 } * (0.7 + 0.6 * r);
            let v = (dir + side * spread).normalize_or_zero() * speed + Vec3::Y * (1.5 + 3.0 * r);
            Spark {
                pos: at,
                vel: v,
                age: 0.0,
                big,
            }
        })
        .collect()
}

/// 폭발 고리(그림만 — 렌더가 읽는다).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blast {
    pub pos: Vec3,
    pub radius: f32,
    pub age: f32,
    /// 뿌리 씨앗이 터진 자리(0231) — 고리를 뿌리 빛으로.
    pub root: bool,
}

/// 남는 엘리트(0112)가 쓰러진 자리의 고리 — `ELITE_LINGER_DELAY` 동안 예고, 다 차면 둘레를 친다(패링 못 함).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Linger {
    pub pos: Vec3,
    pub t: f32,
}

/// 포자 버섯(0346)이 터진 자리의 안개: `SPORE_CLOUD_TIME` 동안 남는다. 피해는 없다 — 그 안에 든 것은 락온에 잡히지 않는다
/// (`World::fogged` · `lock_sees`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cloud {
    pub pos: Vec3,
    /// 반지름(m) — 터진 것의 예고 원판 그대로.
    pub r: f32,
    /// 생긴 뒤 지난 초.
    pub t: f32,
    pub haze: Haze,
}

/// 무엇이 가리나 — 가리는 규칙은 같고 머무는 초와 빛깔만 다르다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Haze {
    /// 포자 버섯 · 이끼 덮인 문지기의 안개(0346 · 0382).
    Spore,
    /// 먼지 잔재의 먼지(0390 6절).
    Dust,
}

impl Cloud {
    /// 머무는 초.
    pub fn life(&self) -> f32 {
        match self.haze {
            Haze::Spore => SPORE_CLOUD_TIME,
            Haze::Dust => DUST_TIME,
        }
    }

    /// 걷혔나.
    pub fn spent(&self) -> bool {
        self.t >= self.life()
    }

    /// 남은 몫 1 → 0(렌더가 옅게 한다).
    pub fn left(&self) -> f32 {
        (1.0 - self.t / self.life()).clamp(0.0, 1.0)
    }

    /// 이 자리를 덮었나(바닥의 원 + 안개의 키 `SPORE_CLOUD_HEIGHT` — 턱 위 · 아래는 다른 층이다).
    pub fn covers(&self, at: Vec3) -> bool {
        let flat = vec3(at.x - self.pos.x, 0.0, at.z - self.pos.z).length();
        flat <= self.r && (at.y - self.pos.y).abs() <= SPORE_CLOUD_HEIGHT
    }
}

/// 이 자리를 덮은 안개가 있나(0346 — `World::fogged`의 몸: 적 목록을 빌린 채로도 묻게).
pub fn fog_at(clouds: &[Cloud], at: Vec3) -> bool {
    clouds.iter().any(|c| c.covers(at))
}

/// 안개가 두 자리를 가르나(0382): 하나는 안개 안, 하나는 밖이다 — 안과 밖은 서로 보이지 않는다(적의 알아차림 · 쫓기 —
/// `enemy_tick`). 같은 안개 안이거나 둘 다 밖이면 가르지 않는다.
pub fn veiled(clouds: &[Cloud], a: Vec3, b: Vec3) -> bool {
    fog_at(clouds, a) != fog_at(clouds, b)
}

/// 등잔 진 잔재(0344)가 쓰러진 자리의 잔불 웅덩이: `LAMP_POOL_KINDLE` 동안 번지고(안 태운다) 그 뒤 `LAMP_POOL_BURN` 동안 탄다 —
/// 그 안에 선 방랑자는 작은 한 대(`LAMP_POOL_BLOW`), 적은 잔불 게이지가 쌓인다(`LAMP_POOL_DOSE`/초). 누구 편도 아니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pool {
    pub pos: Vec3,
    /// 생긴 뒤 지난 초.
    pub t: f32,
}

impl Pool {
    /// 다 번져 타고 있나(번지는 동안은 그림만).
    pub fn burning(&self) -> bool {
        self.t >= LAMP_POOL_KINDLE
    }

    /// 지금 덮은 반지름(번지는 동안 0 → `LAMP_POOL_RADIUS`).
    pub fn radius(&self) -> f32 {
        LAMP_POOL_RADIUS * (self.t / LAMP_POOL_KINDLE).clamp(0.0, 1.0)
    }

    /// 꺼졌나.
    pub fn spent(&self) -> bool {
        self.t >= LAMP_POOL_KINDLE + LAMP_POOL_BURN
    }
}

/// 깨진 종지기의 종 조각(0125): 곧게 날아간다 — 앞에서 패링하면 종지기 쪽으로 되돌아가(`reflected`) 종지기를 깎는다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shard {
    pub pos: Vec3,
    pub dir: Vec3,
    pub went: f32,
    pub reflected: bool,
    /// 던진 종지기(적 번호).
    pub from: usize,
}

/// 미리 받아 두는 다음 행동(0057).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Next {
    Attack,
    Dodge,
    Parry,
    Jump,
    Cast,
    Flask,
    /// 스킬 칸(0 = 스킬 1, 1 = 스킬 2)과 큰 기술(0151).
    Skill(u8),
    Ult,
}

/// 마법 탄(0048): 곧게 날아 처음 닿는 깨어 있는 적 하나를 치고 사라진다. 벽·기둥·높은 땅에 닿아도 사라진다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bolt {
    pub pos: Vec3,
    pub prev: Vec3,
    /// 단위 방향(수평).
    pub dir: Vec3,
    /// 남은 거리(m).
    pub left: f32,
    /// 무기 표의 탄 모양(피해·자세 피해·꿰뚫기·휘청·색, 0051).
    pub def: weapons::Bolt,
    /// 이미 맞힌 적(꿰뚫는 탄, 번호 비트).
    pub hits: u64,
    /// 결(0223 11절)의 몫을 이미 줬다(뿌리의 숨 · 금을 따라 · 흔들린 머리 · 흐르는 걸음 · 한 모금씩 — 꿰뚫는 탄도 탄 하나에 한 번).
    pub veined: [bool; 5],
    /// 던진 창(0274 ②b) · 방패(0276)가 손으로 돌아오는 길이다(벽을 가리지 않는다 — 창은 치지 않고, 방패는 오는 길의 적을 친다
    /// 사장 2026-12-05).
    pub back: bool,
    /// 던진 방패(0276)가 이미 튕긴 수(`SHIELD_BOUNCES`까지).
    pub bounce: u8,
    /// 겹치는 박(0405)을 실은 박자 사격이다 — 처음 맞힌 적에게 한 번.
    pub echo: bool,
}

/// 준 피해의 출처(시험 · 모의만, 0282 — `World::tally`).
#[cfg(test)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Tally {
    /// 날아가는 RB 탄(마법 탄 · 저주탄 · 손도끼 …)이 깎은 체력.
    pub bolt: i32,
    /// 손의 타(평타 · 대시 · 강공격 · 반격)가 깎은 체력.
    pub melee: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PState {
    Idle,
    Dodge {
        t: f32,
        dir: Vec3,
    },
    /// 휘두르기. `dir` = 내딛는 쪽(누른 순간의 입력, 없으면 바라보는 쪽, 0018).
    Attack {
        t: f32,
        swing: u32,
        dir: Vec3,
        /// 콤보의 몇째 타(0051, 무기 표 `combo`).
        hit: u8,
    },
    /// 맞아서 경직(0018): 못 움직이고 못 친다. 밀려난 속도는 빠르게 준다.
    Hurt {
        t: f32,
        dur: f32,
    },
    /// 등딱지에 튕겼다(0120): 짧게 뒤로 튀고 콤보가 끊긴다(`RECOIL_TIME` 동안 못 움직이고 못 친다). 패링당한 것보다 짧다.
    Recoil {
        t: f32,
    },
    /// 패링(0025): `parry.window s` 동안 앞쪽 근접 공격을 튕긴다. 헛치면 `parry.time s`까지 못 움직인다. 튕기면 바로 풀린다.
    Parry {
        t: f32,
    },
    /// 방패 막기(0223 — 한손 무기 + 방패, 패링 버튼을 쥔 동안): 앞에서 오는 받을 수 있는 공격을 체력 대신 기력으로 받는다.
    /// 느리게 걷고 기력이 차지 않는다. 기력이 바닥나는 타에 막기가 깨진다(`BLOCK_BREAK_STUN`). `t` = 막은 지.
    Block {
        t: f32,
    },
    /// 들이받기(0276 — 하데스의 방패): 막다가 패링 버튼을 놓으면 모인 힘(`power` 0..1 — 막는 동안 `ClassState::rush`)만큼 앞으로
    /// 내달린다(`tuning::RUSH_*`). 잡몹은 밀려 넘어지고 문지기는 자세만 깎인다(문지기에 닿으면 멈춘다). 무적은 없다 — 받는 피해 그대로.
    /// `swing` = 한 번 들이받기에 한 적 한 번.
    Rush {
        t: f32,
        dir: Vec3,
        power: f32,
        swing: u32,
    },
    /// 공중(0027): 뛰기 전 속도를 잇고 조금만 조종한다. `plunge`면 내려앉을 때 둘레를 친다.
    Jump {
        t: f32,
        plunge: bool,
    },
    /// 내려앉은 뒤 짧은 빈틈(`jump.land s`, 내려찍기면 `plunge.land s`).
    Land {
        t: f32,
        dur: f32,
        /// 내려찍기로 내려앉았다(0202 — 렌더가 내려찍은 뒤의 웅크림 `plunge_land`를 튼다).
        plunge: bool,
    },
    /// 강공격 모으기(0030): 평타의 활성 구간이 끝날 때 아직 공격을 쥐고 있으면. 서서(돌아볼 수는 있다) `heavy.charge s`까지 모은다.
    /// 떼면 늘 강타(덜 모았으면 약하게). 회피·패링으로 끊는다.
    Charging {
        t: f32,
    },
    /// 등잔 마시기(0031): `flask.raise s` 동안 들고 그 순간 삼킨다(`gulped`), `flask.time s`에 끝. 느리게 걷는다.
    /// 삼키기 전에 회피·피격이면 끊기고 등잔은 그대로. 마시는 동안의 누름은 버린다(연타가 쌓이지 않게).
    Drink {
        t: f32,
        gulped: bool,
    },
    /// 강타. `full` = 다 모았다(피해 + 덤, 휘청 길게, 보스도 휘청).
    Heavy {
        t: f32,
        swing: u32,
        dir: Vec3,
        full: bool,
        /// 딱 맞춰 뗐다(지팡이, 0051).
        perfect: bool,
    },
    /// 원거리 강공격 모으기(0056): RB로 한 발 쏜 뒤에도 쥐고 있으면. `cast.charge s`에 다 모인다, 떼면 모은 탄(덜 모았으면 약하게).
    /// 느리게 걷고 겨누는 쪽으로 돈다. 회피로 끊는다(칸·볼트는 떼는 순간에만 쓴다).
    CastCharge {
        t: f32,
    },
    /// 수류탄 던지기(0051, 원거리 무기의 X): `throw.startup s`에 손을 떠난다.
    Throw {
        t: f32,
        to: Vec3,
        thrown: bool,
    },
    /// 마법(0048): `cast.startup s`에 탄이 나가고(`fired`) `cast.time s`에 끝. 쏘는 동안 느리게 걷고 몸은 쏘는 쪽에 고정,
    /// 나간 뒤에는 회피로 끊는다.
    Cast {
        t: f32,
        dir: Vec3,
        fired: bool,
    },
    /// 스킬(0151, `skills.rs`): 시동 → 판정(모양마다) → 후딜. `dir` = 누른 순간에 정한 쪽, `swing` = 이 스킬의 타 번호
    /// (한 번 맞은 적을 다시 치지 않는다 — 휘돌이는 바퀴마다 새 번호).
    Skill {
        id: skills::Id,
        t: f32,
        dir: Vec3,
        swing: u32,
    },
    /// 큰 기술(0151 → 0158 G2: 끼운 하나 `kind`): 시동 뒤 터지고(`done` — 땅이 뒤집힌다·몰아치기가 시작된다·한 줄을 가른다) 후딜.
    Ult {
        kind: skills::Ult,
        t: f32,
        done: bool,
    },
    /// 땅 돌리기: 발을 딛고 비튼다(`turn.plant s` 동안 못 움직인다 — 공짜가 아니다). 그동안 몸이 `from` → `to`(요)로 돈다(0023).
    Turn {
        t: f32,
        from: f32,
        to: f32,
    },
}

pub struct Player {
    pub pos: Vec3,
    pub prev: Vec3,
    /// 요(라디안). 0 = +z를 본다. `facing_dir()`로 벡터.
    pub facing: f32,
    pub vel: Vec3,
    pub state: PState,
    pub hp: i32,
    /// 맞은 뒤(0143): 무적 시간, 맞은 뒤 흐른 시간과 그 타의 세기(그림이 읽는다), 이어 맞음.
    pub hurt: HurtState,
    pub dodge_cd: f32,
    /// 땅 돌리기 대기(초).
    pub turn_cd: f32,
    /// 스태미나(0018)와 마지막으로 쓴 뒤 지난 초, 모자라서 막혔을 때 HUD 막대를 깜빡이는 남은 초.
    pub stamina: f32,
    /// 최대 체력·등잔 횟수(0064 M3 — `World::stats`가 정한다, `apply_stats`).
    pub max_hp: i32,
    pub flask_max: i32,
    pub stamina_idle: f32,
    pub stamina_denied: f32,
    /// 이번 틱에 기력이 모자라 막혔다(0088 — 새로 막힌 때만, 받아 둔 누름이 다시 막혀도 한 번) → `Event::StaminaDenied`.
    pub denied_new: bool,
    /// 마지막 쏟음(땅 돌리기가 멈춘 순간)에서 지난 초 — 렌더의 쟁반 테.
    pub since_spill: f32,
    /// 끼운 스킬·큰 기술의 상태(0151·0158): 끼운 것과 단, 대기, 게이지, 스킬마다의 진행(버팀·되울림·몰아치기 …).
    pub skill: SkillState,
    /// 패링과 그 뒤(0076~0090·0107): 마지막 패링 뒤의 시간, 이어 패링, 떼기 지킴, 패링이 연 다음 타(강공격·반격·맞받기·맺음타).
    pub parry: ParryState,
    /// 회피가 적 등 뒤에서 끝났나(비껴서기, 0107)와 그 대시 공격의 스윙 번호.
    pub flank: bool,
    pub flank_swing: u32,
    /// 무기 박자(0071·0076): 마지막 평타 뒤의 시간과 그 타의 박자, 박자에 맞았나, 이어 맞춘 수.
    pub beat: BeatState,
    /// 달리는 중(0076): 회피가 끝날 때 회피 버튼을 쥐고 있었다 — 떼거나 스틱을 놓거나 스태미나가 다하거나 다른 동작을 하면 끝.
    pub running: bool,
    /// 몸이 걷는 쪽이 아니라 다른 것을 보고 있다(0235): 락온 대상 · 쥔 조준(스틱·커서·터치 끌기 — 수류탄·사격을 겨누는 동안) ·
    /// 방패 막기. 렌더가 이것으로 걷는 동작을 고른다(옆으로 가면 다리를 돌리고 뒤로 가면 뒷걸음 — `render::move_anim`).
    pub faces_away: bool,
    /// 마지막으로 무언가를 맞힌 스윙 번호(맞히면 그 스윙의 내딛기를 멈춘다, 2026-11-06).
    pub connected: u32,
    /// 대시 공격을 받는 남은 시간(회피를 끊었거나 막 끝난 뒤, 2026-11-06).
    pub dash_left: f32,
    /// 공격 버튼을 한 번 누른 뒤 놓지 않고 쥔 시간(초, 0030). 연타 중 휘두르기 도중에 누른 짧은 누름이 모으기로 새지 않게.
    pub attack_hold: f32,
    /// 남은 등잔(0031), 끝난 뒤 누름을 버리는 남은 초, 못 마셔 깜빡이는 남은 초(HUD).
    pub flask: i32,
    pub flask_lock: f32,
    pub flask_denied: f32,
    /// 땅에서 뜬 높이(m)와 위 속도(0027). 충돌·카메라는 땅 자리(`pos`, y = 0)를 쓰고 렌더만 띄운다.
    pub air: f32,
    pub vy: f32,
    pub swings: u32,
    /// 마법·사격·수류탄(0048·0051·0111): 마법 칸, 공중 사격과 체공, 쇠뇌의 탄과 재장전, 수류탄.
    pub ranged: RangedState,
    /// 든 무기(0051, `weapons.rs` 표) — 주무기.
    pub weapon: weapons::Id,
    /// 부무기(0223): 바꾸기 버튼(0261)을 누르면 주무기와 바꿔 든다. 없으면 바꾸지 않는다.
    pub sub: Option<weapons::Id>,
    /// 부무기의 탄·수류탄·장전(바꿔 들 때 남겨 둔 것 — 바꾸기로 탄창을 채우지 못하게). 처음 드는 것이면 없음.
    pub sub_load: Option<Stowed>,
    /// 무기 바꾸기(0261)와 교체 공격(0272 1b — 0278 R24에서 한 묶음으로).
    pub swap: SwapState,
    /// 든 방패(0223 — 한손 무기일 때만 쓰인다, `World::can_block`).
    pub shield: Option<crate::shield::Id>,
    /// 빈 손의 결(0276): 앱이 말한 "보조무기 슬롯이 비었다"와 결이 틱을 넘어 기억하는 것(그림자 걸음 · 이어 꿰뚫기).
    pub bare: BareHand,
    /// 종류마다의 손이 틱을 넘어 기억하는 것(0278 R24): 대검의 분노 · 쪼개기, 방패의 들이받기에 모인 힘.
    pub class: ClassState,
    /// 미리 받아 둔 다음 행동과 남은 초(0057 — 후딜레이를 끊는 캔슬 시점에 나간다).
    pub pending: Option<Next>,
    pub pending_left: f32,
    /// 콤보: 다음 타 번호와 그 타를 이어 갈 남은 초.
    pub combo_next: u8,
    pub combo_left: f32,
}

/// 빈 손의 결(0276 — `Player::bare`): 앱이 말한 빈 보조무기 슬롯과 결(`World::bare`)이 틱을 넘어 기억하는 것.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BareHand {
    /// 앱이 말한 "보조무기 슬롯이 비었다"(`World::set_open_hand`).
    pub open: bool,
    /// 그림자 걸음(쌍단검): 회피가 끝난 뒤 남은 창(초)과 그때의 스윙 번호 — 그 뒤 첫 휘두르기(`shadow_swing`)는 급소로 친다.
    pub shadow: f32,
    pub shadow_from: u32,
    pub shadow_swing: u32,
    /// 자루를 길게(창): 이어 나간 둘째 꿰뚫기의 스윙 번호(한 번 더만 — 셋째는 없다).
    pub relunge: u32,
}

/// 종류마다의 손이 틱을 넘어 기억하는 것(0278 R24 — `Player::class`, 전엔 박자 · 보조 손 · 플레이어에 흩어져 있었다).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ClassState {
    /// 분노(0274 ④ 대검).
    pub fury: Fury,
    /// 쪼개기(0274 ④ 대검): 지금 휘두르기의 번호와 그것이 이미 맞힌 적의 수(`Hit::cleave`까지).
    pub cleaved: (u32, u8),
    /// 들이받기(방패 0276): 막는 동안 모인 힘 0..1(`RUSH_FULL`초에 가득) — 막기를 놓으면 0.
    pub rush: f32,
    /// 온 힘이 이미 닿은 들이받기의 휘두르기 번호(0299): 들이받기 하나에 넘어뜨리는 것은 처음 닿은 적 하나 — 그 뒤의 적은 밀려날
    /// 뿐(`RUSH_SHOVE_DAMAGE`).
    pub rammed: u32,
    /// 흐름(0286 몽크 — `World::flow`).
    pub flow: Flow,
}

/// 흐름(0286 몽크의 주특성 `Art::flow` — `ClassState::flow`): 맞힌 손의 타마다 `weapons::FLOW_STEP`씩 차고(한 휘두르기에 한 번),
/// 방랑자가 맞으면 0, 손의 타가 `FLOW_HOLD`초 닿지 않으면 초당 `FLOW_FADE`씩 빠진다. 열린 손(빈 손의 결)은 패링에 가득.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Flow {
    pub level: f32,
    /// 마지막으로 손의 타가 닿은 뒤(또는 차오른 뒤) 흐른 초.
    pub idle: f32,
}

/// 분노(0274 ④ 대검 — `ClassState::fury`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Fury {
    /// 이 휘두르기의 평타 빠르기에 얹힌 덤(0 = 그대로, 0.2 = ×1.2) — 휘두르기를 시작한 틱에 정하고 그 휘두르기 동안 머문다
    /// (`World::latch_fury`).
    pub boost: f32,
    /// 가득 찼다고 알렸다(0277 — `World::watch_fury`): 분노가 `weapons::FURY_REARM` 밑으로 내려가야 다시 알린다.
    pub full: bool,
}

/// 무기 바꾸기(0261)와 교체 공격(0272 1b — `Player::swap`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SwapState {
    /// 받아 둔 바꾸기의 남은 초(0261 — 다른 동작 중에 누른 바꾸기는 서는 순간 나간다).
    pub buf: f32,
    /// 교체 공격: 내 타가 닿았거나 받아친 뒤 열려 있는 창의 남은 초(`SWAP_LINK`) — 그 안의 바꾸기는 들어오는 무기의 한 타와
    /// 함께 나간다. `lock` = 교체 공격 뒤 다음 교체 공격까지의 잠금(그동안의 바꾸기는 그냥 바꾼다), `link_swing` = 창을 연 마지막
    /// 스윙(한 번 휘두르기에 한 번), `entry` = 이번 틱에 들어오는 무기가 칠 차례다(바꾼 틱의 플레이어 단계가 걷는다).
    pub link: f32,
    pub lock: f32,
    pub link_swing: u32,
    pub entry: bool,
}

/// 멘 무기의 탄(0223 — `Player::sub_load`): 내려놓을 때의 탄창·수류탄·장전. 멘 동안 시계는 흐르지 않는다 — 쇠뇌의 장전만 돈다
/// (보조특성, 0272 1b).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stowed {
    pub ammo: u8,
    pub grenades: f32,
    pub reload: f32,
    /// 등에서 시작한 장전(쇠뇌 — 덜 찬 탄창을 멨다): 다 차기 전에 꺼내면 버린다 — 손에 든 쇠뇌는 비워야 장전되므로
    /// (두 번 바꿔 손에서 미리 장전하는 길을 막는다). 비워서 시작한 장전은 꺼내도 이어 간다.
    pub topping: bool,
    /// 등에서 다 장전됐다 — 꺼내면 가득(탄창의 크기는 그때 정한다: 벼려 늘린 몫은 든 무기의 것).
    pub full: bool,
}

/// 끼운 스킬·큰 기술의 상태(0151·0158): 끼운 것과 단, 대기, 게이지, 스킬마다의 진행(버팀·되울림·몰아치기 …). `Player::skill`.
pub struct SkillState {
    /// 스킬(0151): 끼운 둘, 스킬마다 남은 대기(초, `skills::IDS`의 자리), 큰 기술 게이지(0..1), 게이지를 채운 마지막 휘두르기
    /// (한 번 휘두르기에 한 번만), 대기 중에 눌러 칸이 깜빡이는 남은 초.
    pub worn: [skills::Id; 2],
    pub cd: [f32; skills::N],
    pub gauge: f32,
    pub gauge_swing: u32,
    /// 결(0223 11절)의 몫을 준 마지막 휘두르기(한 번 휘두르기에 한 번만 — 뿌리의 숨 · 금을 따라 저마다).
    /// 0270 C3: + 흔들린 머리 · 흐르는 걸음 · 한 모금씩.
    pub vein_swing: [u32; 5],
    /// 흐르는 걸음(결, 0270 C3)의 남은 초 — 걷는 빠르기에 배.
    pub stride: f32,
    /// 한 모금씩(결, 0270 C3): 등잔에 찬 몫(1이면 등잔 하나).
    pub sip: f32,
    /// 울려서 되찾기(울림의 결 II, 0274 ②): 다음 되찾기까지 남은 초.
    pub mend_rest: f32,
    pub denied: f32,
    /// 지난 스킬 버튼 누름(칸, 남은 초 — 2026-11-24): 두 버튼 "함께"를 한 틱 어긋나도 받는다. 시동이 선 스킬이면 시동 안의
    /// 바꿔치기(`skill.chord s`)가 잇지만, 든 무기로 못 쓰는 칸·빈 칸은 시동이 서지 않아 큰 기술이 안 나갔다(지팡이 판).
    pub chord: Option<(u8, f32)>,
    /// 기술 판(0158): 끼운 칸의 단·고르기, 큰 기술의 단 — 앱이 `set_skills`로 넣는다(월드는 기록을 모른다).
    /// `rank`는 **지금 든 무기로 쓸 수 있는** 단이다(0223 V3): 갈래가 안 맞는 스킬이 놓인 칸은 0 = 빈 칸. 배운 단은 `known`.
    pub rank: [u8; 2],
    pub pick: [skills::Pick; 2],
    pub known: [u8; 2],
    /// 부무기의 칸 둘(0223 V3 — 무기 칸마다 스킬 둘): 스킬·배운 단·고르기. 바꿔 들면 주무기의 칸과 맞바뀐다.
    pub sub: ([skills::Id; 2], [u8; 2], [skills::Pick; 2]),
    pub ult_rank: u8,
    /// 끼운 큰 기술(0158 G2 — 하나).
    pub ult: skills::Ult,
    /// 버팀(0158 G2): 이번 틱에 버티는 중이면 타마다 덜어내는 피해(0 = 버티지 않는다 — 스킬 틱이 틱마다 적는다), 받아낸 조각을
    /// 되쏘나(ㄴ), 이번 버팀에서 받아낸 타 수와 그 상한(터뜨림의 덤 — 다음 버팀까지 남아 앱이 읽는다).
    pub brace: i32,
    pub reflect: bool,
    pub brace_soaked: u8,
    pub brace_most: u8,
    /// 되울림(0158 G2): 남은 초와 처음 길이(HUD 칸).
    pub echo_left: f32,
    pub echo_total: f32,
    /// 몰아치기(0158 G2): 남은 초·처음 길이(+ 더해진 몫 — HUD가 줄어드는 게이지로 그린다)·쓰러뜨려 더한 초(상한까지).
    pub flurry_left: f32,
    pub flurry_total: f32,
    pub flurry_added: f32,
    /// 지금 스킬의 덤 상태(0158 G1): 뛰어드는 거리(땅울림 ㄱ — 누른 순간에 정한다), 대기를 이미 돌려받았나(가로지르기 맺음),
    /// 지나는 동안 맞지 않는 중인가(가로지르기 ㄴ — 스킬 틱이 틱마다 적는다).
    pub leap: f32,
    /// 놓는 스킬(눈발 · 덫)을 놓을 거리(0288 — 숄더뷰가 겨눈 자리까지, 누른 순간에 정한다). 없으면 꼴의 `ahead`.
    pub place: Option<f32>,
    pub refunded: bool,
    pub ghost: bool,
    /// 제비걸음(0214): 이번 걸음이 떠난 자리·닿을 자리, 처음 자리(돌아오는 걸음), 첫 적(한 곳만 — 적의 자리 번호).
    pub hop_from: Vec3,
    pub hop_to: Vec3,
    pub hop_home: Vec3,
    pub hop_first: Option<usize>,
    /// 화살비(0272)가 내릴 자리 — 누른 순간에 정한다(세계가 멈춘 동안 그 자리의 테가 먼저 선다).
    pub rain_at: Vec3,
    /// 그림자 습격(0274 ③)이 찌르는 적(누른 순간에 정한다 — 없으면 앞을 찌른다).
    pub ambush_on: Option<usize>,
    /// 칼바람(0274 ④): 맞아도 휘청이지 않는 남은 초(시작에서 `TEMPEST.steady` — 받는 피해는 그대로).
    pub steady: f32,
}

impl SkillState {
    /// 싸움의 몸에 붙은 덤을 끝낸다(0364 — 쓰러져 다시 서면): 몰아치기 · 되울림 · 칼바람 · 흐르는 걸음의 남은 초. 대기 · 게이지는 그대로.
    pub fn end_fight_buffs(&mut self) {
        self.flurry_left = 0.0;
        self.flurry_total = 0.0;
        self.flurry_added = 0.0;
        self.echo_left = 0.0;
        self.echo_total = 0.0;
        self.steady = 0.0;
        self.stride = 0.0;
    }
}

/// 솟은 뿌리 하나(0214 뿌리 솟기 — 그림만): 자리·지난 초·쪽(기울기).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spike {
    pub pos: Vec3,
    pub age: f32,
    pub lean: Vec3,
}

/// 솟은 뿌리가 솟았다 가라앉는 초.
pub const SPIKE_LIFE: f32 = 0.9;

/// 패링과 그 뒤(0076~0090·0107): 마지막 패링 뒤의 시간, 이어 패링, 떼기 지킴, 패링이 연 다음 타(강공격·반격·맞받기·맺음타). `Player::parry`.
pub struct ParryState {
    /// 마지막 패링 성공에서 지난 초(렌더의 번쩍임).
    pub since: f32,
    /// 방패로 마지막으로 막아 낸 뒤 지난 초(0300 — 렌더의 막은 반동: 방패 든 팔과 윗몸이 밀렸다 돌아온다. 규칙은 읽지 않는다).
    pub guarded: f32,
    /// 이어 패링(0081 → 0086): 남은 창(초)과 이번 이음에서 더 튕긴 수(0 = 첫 튕김만). 창이 닫히면 0으로.
    pub chain_left: f32,
    pub chain_n: u32,
    /// 모으기 공격의 패링(0089, 사장 "모으기 공격에는 패링도 달려있어야 함. 리스크가 있는 공격이라 보상"): 모은 공격(강타·모은 사격)을
    /// 뗀 뒤 남은 패링 창(초, 시작 = `parry.window s`). 그 공격 동작 안에서만 열린다.
    pub release_guard: f32,
    /// 나무 칸 동작(0107)의 표지: 마지막 타 뒤 박자로 이은 스윙(맺음타), 다음 강타가 다 모여 있다(끝맺음), 반격 스윙(되돌려 치기),
    /// 모으기 패링으로 튕긴 강타 스윙(모은 맞받기).
    pub closing_swing: u32,
    pub closing_ready: bool,
    pub primed_heavy: bool,
    pub riposte_swing: u32,
    pub gathered_swing: u32,
    /// 되찾는 생기(0214): 체력으로 바꾸지 않은 패링 수.
    pub mends: u32,
    /// 받아 넘기기(0215 — 받아내기 II): 패링 뒤 받는 피해가 줄어 있는 남은 초.
    pub deflect: f32,
}

/// 무기 박자(0071·0076): 마지막 평타 뒤의 시간과 그 타의 박자, 박자에 맞았나, 이어 맞춘 수. `Player::beat`.
pub struct BeatState {
    /// 박자(2026-11-07): 마지막 평타가 시작된 뒤 흐른 시간, 그 타의 한 스윙 시간(= 그 무기의 박자, 0 = 없음),
    /// 이번 공격 누름이 박자 창 안이었나(누른 순간에 판정 — 받아 둔 이른 누름은 거짓).
    pub since_swing: f32,
    pub period: f32,
    pub on: bool,
    /// 마지막 평타의 타 번호(대시 = `weapons::DASH`) — 박자 부채꼴(0087)이 그 타의 모양·휘두르는 쪽을 끝까지 그린다.
    pub swing_hit: u8,
    /// 박자 맞춤 피드백(0076): 잇달아 박자에 맞춘 타 수(박자를 놓친 타·새 콤보면 0), 마지막 박자 타에서 지난 초,
    /// 지금 스윙이 박자 타인가(렌더가 금빛 고리·음표·금빛 휘두름, HUD가 스태미나 막대 반짝임, 앱이 오르는 종소리).
    pub chain: u32,
    pub since: f32,
    pub swing_beat: bool,
    /// 마지막 딱 맞춰 떼기(0078)에서 지난 초 — 렌더가 발밑에 크게 퍼지는 금빛 고리.
    pub since_perfect: f32,
    /// 이어지는 숨(0214): 다음 회피가 기력을 쓰지 않는다.
    pub free_dodge: bool,
    /// 겹치는 박(0405): 둘째 타를 이미 낸 스윙.
    pub echoed: u32,
}

/// 손이 고른 거리(0306 — 사장 2026-12-05 "망치 들었을때, 터치스크린으로 원거리 조준 하면 제일 먼곳으로 조준됨", "원하는 방식은
/// 브롤스타즈 같은 조작감"): 땅 위의 자리를 가지는 일(신성한 빛 · 가시 씨앗 · 눈발 · 뿌리 덫 · 화살비 · 땅울림의 뛰어들기)이 어디에
/// 내리나. 곧게 나는 탄 · 길 · 부채꼴은 쪽만 쓴다. 풀어 쓰는 곳은 `World::far_spot` 한 곳(쏠 때와 미리보기가 같은 셈).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Far {
    /// 터치로 끈 몫(0..=1, `Actions::aim_far`) — 그 일의 닿는 거리에 곱한다.
    Share(f32),
    /// 가리킨 땅 위의 점: 락온 대상의 발밑 · 커서가 비춘 땅 · 숄더뷰 크로스헤어의 적 발밑, 아니면 크로스헤어 조금 아래의 땅
    /// (`Actions::aim_spot`).
    At(Vec3),
}

/// 마법·사격·수류탄(0048·0051·0111): 마법 칸, 공중 사격과 체공, 쇠뇌의 탄과 재장전, 수류탄. `Player::ranged`.
pub struct RangedState {
    /// 마법 칸(0048 → 0111, 0..=`CAST_CHARGES`): `cast.cooldown s`마다 한 칸 차고 쏘면 1 준다. 못 쏴서 깜빡이는 남은 초(HUD).
    pub mana: f32,
    pub cast_denied: f32,
    /// 수류탄이 없어 못 던져 수류탄 칸이 깜빡이는 남은 초(HUD) — RB를 못 쏜 `cast_denied`와 따로(사장 2026-12-05 "쇠뇌, 탄약이
    /// 부족해서 발사할수 없을때 수류탄 인디케이터를 깜빡이는 버그" — 둘이 한 칸이라 탄창이 비어도 수류탄 칸이 깜빡였다).
    pub grenade_denied: f32,
    /// 공중 RB(0111): 이번 점프에 이미 쐈나(땅에 서면 지운다), 떨어지기를 멈춘 남은 초(체공).
    pub air_shot: bool,
    pub hover: f32,
    /// RB를 한 번 누른 뒤 쥔 시간(0056, `attack_hold`와 같은 셈).
    pub cast_hold: f32,
    /// 원거리 무기: 탄창의 볼트, 장전 남은 초(0 = 장전 중 아님), 수류탄(소수 = 다시 차는 중).
    pub ammo: u8,
    pub reload: f32,
    pub grenades: f32,
    /// 쇠뇌의 덧장전 시계(0274 ②b — `Rhythm::Crank`): 쏘지 않고 멈춰 선 초(`wait`를 넘으면 `each`초마다 한 발).
    pub topup: f32,
    /// 쏘는 동작에 들어선 순간 손이 고른 거리(0306): 탄은 시동 뒤에 나가니(손가락은 이미 떨어졌다) 누른 · 뗀 순간의 것을 붙든다.
    pub far: Option<Far>,
}

/// 맞은 뒤(0143): 무적 시간, 맞은 뒤 흐른 시간과 그 타의 세기(그림이 읽는다), 이어 맞음. `Player::hurt`.
pub struct HurtState {
    pub left: f32,
    /// 마지막으로 맞은 뒤 지난 초·그때 잃은 체력(0143) — HUD가 맞음 테·부서지는 체력 칸을 그린다(로직 시계: 히트스톱 동안 멈춰 있다).
    pub since: f32,
    pub blow: i32,
    /// 경직 이음(0018 → 0099): 이음 안에서 또 맞은 횟수(0 = 첫 경직) — 경직 길이가 반씩 준다 — 와 남은 이음 창(초,
    /// 경직 + `STUN_CHAIN_GRACE`, 맞을 때마다 새로). 창이 닫히면 다음 경직은 다시 처음 길이.
    pub stun_chain: i32,
    pub stun_window: f32,
    /// 뿌리내린 몸(0214 맺음): 땅에 서서 움직이지 않은 초.
    pub still: f32,
    /// 비운 자리(0405): 이번 회피가 이미 한 타를 흘려 자리를 남겼다.
    pub vacated: bool,
}

impl Player {
    pub fn facing_dir(&self) -> Vec3 {
        let (s, c) = self.facing.sin_cos_d();
        vec3(s, 0.0, c)
    }
    /// 공중에 떠 있나.
    #[cfg(test)]
    pub fn airborne(&self) -> bool {
        matches!(self.state, PState::Jump { .. })
    }
    pub fn invulnerable(&self) -> bool {
        // 큰 기술(0151)은 땅이 뒤집히기까지 끊기지 않는다 — 가득 모은 게이지가 한 대에 날아가지 않게.
        // 가로지르기 ㄴ(0158): 지나는 동안.
        matches!(
            self.state,
            PState::Dodge { .. } | PState::Ult { done: false, .. }
        ) || (self.skill.ghost && matches!(self.state, PState::Skill { .. }))
            || self.hurt.left > 0.0
    }
}

pub use crate::enemy::{Affix, Atk, EState, Enemy, TeleShape};
use crate::species::Kind;

/// 이번 틱의 쪽지(0278 R24 — `World::notes`): 플레이어 단계가 적고 뒤의 단계(`apply_strike` · `tick_bolts` · `apply_turn` ·
/// `skill_books`)가 걷는다. 걷는 자리는 저마다고 스킬의 타(`skill_hit`)만 틱 들머리에서 지운다 — 옛 칸의 차례 그대로.
#[derive(Default)]
struct TickNotes {
    /// 이번 틱에 땅을 돌렸다(카메라 칸 수, 쏟는 쪽 `cw`) — `apply_turn`이 쏟는다.
    turn: Option<(i32, bool)>,
    /// 이번 틱에 내려찍기가 땅에 닿았다 — `apply_strike`가 친다(0027).
    plunge: bool,
    /// 이어지는 박자(0107): 이번 틱에 박자 셋째 타가 나갔다 — 둘레 충격.
    shock: bool,
    /// 이번 틱에 강공격이 다 모였다(`Event::Charged`를 `apply_strike`가 낸다).
    charged: bool,
    cast_denied: bool,
    /// 이번 틱에 쏜 쪽과 세기(0 = 보통, 1 = 덜 모음, 2 = 다 모음, 0056) — `tick_bolts`가 탄을 세운다.
    cast_fire: Option<(Vec3, u8)>,
    /// 공중 RB(0111): 이번 틱에 공중에서 쏜 쪽(수평) — `tick_bolts`가 내려 쏘는 탄을 만든다.
    air_fire: Option<Vec3>,
    /// 이번 틱에 손을 떠난 수류탄(던질 자리).
    throw_to: Option<Vec3>,
    skill_hit: bool,
    /// 이번 틱에 방랑자의 탄이 적을 맞혔다(게이지 — `skill_books`).
    bolt_hit: bool,
    /// 이번 틱에 박자에 맞춘 평타가 나갔다(`Event::Beat`).
    beat: bool,
    /// 이번 틱에 등잔을 삼켰다·못 마셨다(사건은 `apply_strike`가 낸다).
    gulp: bool,
    /// 이번 틱에 기도하는 손(0276 망치의 빈 손)의 한 모금을 삼켰다 — `apply_strike`가 울림 고리를 낸다.
    prayer: bool,
    flask_denied: bool,
}

/// 결의 이번 틱(0223 11절 · 0270 C3 — `World::veins`): 무기의 타가 묶인 적 · 금 간 적 · 기절한 적(그 자리) · 피 흘리는 적 ·
/// 흡수 걸린 적에 닿았나, 울린 수 · 깨진 얼음 수 — `skill_books`가 한꺼번에 걷는다.
#[derive(Default)]
struct VeinTick {
    /// 결(0223 11절): 이번 틱에 무기의 타가 묶인 적·금 간 적에 닿았다, 이번 틱에 울린 수 — `skill_books`가 걷는다.
    bound: bool,
    cracked: bool,
    tolls: u8,
    /// 0270 C3: 이번 틱에 무기의 타가 기절한 적(그 자리)·피 흘리는 적·흡수 걸린 적에 닿았다, 이번 틱에 깨진 얼음 수.
    rattle: Option<Vec3>,
    bled: bool,
    sipped: bool,
    shards: u8,
}

pub struct World {
    pub name: &'static str,
    pub player: Player,
    pub enemies: Vec<Enemy>,
    pub lock: Option<usize>,
    /// 락온 대상 바꾸기(0298)의 남은 대기(초)와 대상이 마지막으로 바뀐 때(`time` — 표지가 잠깐 부푼다, 그림만 읽는다).
    lock_cd: f32,
    pub lock_at: f32,
    /// 대상 바꾸기가 벽 · 턱 너머를 건너뛰나 — 랩 값의 틱 복사본(`lock.switch sight`, 앱의 터치 버튼도 같은 후보를 센다).
    lock_sight: bool,
    pub obstacles: Vec<Aabb>,
    /// 걸을 수 있는 높낮이(0043). None = 평평한 땅(y 0). 있으면 배우의 `pos.y` = 발밑 땅 높이(`collide`가 맞춘다),
    /// 플레이어의 몸 높이 = `pos.y + air`.
    pub ground: Option<Ground>,
    /// 적 길찾기 격자(0076) — 땅 + 상자가 덮은 칸. 상자가 바뀌면(문) 다시 만든다.
    nav: Option<crate::nav::Nav>,
    /// 거리 지도 캐시(0100): (플레이어 칸, 지도) — 플레이어가 칸을 옮기거나 길 격자를 다시 만들 때만 새로 잰다(다익스트라는 틱마다 돌리기엔 무겁다).
    flow: Option<((usize, usize), Vec<u16>)>,
    /// 제자리로 가는 거리 지도(0113) — 제자리 칸마다 한 번 만들어 둔다(제자리는 움직이지 않는다).
    home_flows: std::collections::HashMap<(usize, usize), Vec<u16>>,
    /// 아레나 반폭(정사각형, 원점 가운데).
    pub arena: f32,
    pub hitstop: f32,
    pub time: f32,
    pub kills: u32,
    /// 랩 값의 틱 복사본(step이 받은 Tuning에서).
    lock_range: f32,
    lock_lose: f32,
    /// 쿼터뷰 화면 위를 정하는 카메라 방위(도). 앱이 매 틱 카메라에서 넘긴다(0011 — 락온을 풀면 돌 수 있다). None = 랩 값.
    pub view_yaw: Option<f32>,
    /// 락온 넘겨다보기(0338)로 카메라가 대상에서 돌아 본 각(라디안, + = 오른쪽). 앱이 매 틱 카메라에서 넘긴다 — 락온 중의 걸음
    /// 앞이 화면의 앞을 따른다(0368). 바라보는 쪽은 그대로 대상이다.
    pub lock_peek: f32,
    /// 헤드리스 시험만(개발판 웹 `window.knellTestFlags` 1): 방랑자가 맞지 않는다 — 긴 터치·메뉴 스크립트가 도중에 쓰러져
    /// 엉뚱한 화면을 찍지 않게. 운영판에서는 앱이 켜지 않는다.
    pub unhurt: bool,
    /// 시험 · 모의만(0274 ④): 대검을 휘두르는 동안 맞을 때 휘청 · 밀림의 배를 바꾼다(`None` = 표의 `GREATSWORD_FLINCH` ·
    /// `GREATSWORD_KNOCK`) — 휘청 줄임이 보스전을 얼마나 빠르게 하나 재려고(`balance::class_fight_probe`).
    #[cfg(test)]
    pub flinch_probe: Option<f32>,
    /// 시험 · 모의만(0282): 방랑자가 준 피해를 출처로 센다 — 날아가는 RB 탄 · 손의 타(평타 · 대시 · 강공격 · 패링 반격). 지팡이가
    /// 마법을 주로 쓰나(피해가 근접에서 탄으로 옮겨 갔나) 재려고(`balance::staff_casts_first_probe`). 동작에는 닿지 않는다.
    #[cfg(test)]
    pub tally: Tally,
    /// 지난 틱의 락온 앞(수평 단위), 락온이 아니면 None — 풀리는 틱에 `hold`로 넘긴다.
    last_lock_fwd: Option<Vec3>,
    /// 풀린 뒤 쥔 스틱의 기준(앞, 경과 초). 스틱을 놓거나 `move.hold after unlock s`가 지나면 끝.
    hold: Option<(Vec3, f32)>,
    /// 돌리는 중: (방향, 멈추기까지 남은 초). 0이 되는 틱에 쏟는다 — 히트스톱 중에도 줄어든다(카메라 시계와 맞춘다).
    spill_at: Option<(bool, f32)>,
    /// 착지의 순간(0107): 늦은 바깥 고리까지 남은 초.
    late_ring: Option<f32>,
    /// 이번 틱에 상호작용을 눌렀고 손이 비어 있다(0032) — 스테이지가 읽는다(월드는 쉼터를 모른다).
    pub interact: bool,
    /// 지금 점프 버튼이 상호작용이 되는 자리인가(0048) — 스테이지가 매 틱 적는다(쉼터 곁이고 깨어 있는 적이 가까이 없다).
    pub interact_here: bool,
    /// 날고 있는 마법 탄(0048).
    pub bolts: Vec<Bolt>,
    /// 잔불(0064 M1): 가진 수(쓰러져도 잃지 않는다 — 앱이 기록에서 넣고 기록으로 옮긴다)와 바닥에 떨어진 조각.
    /// 지갑은 메서드로만(0278 R24 — 앱 여덟 파일이 칸을 바로 고치던 것): `embers()` · `earn` · `spend` · 기록에서 되놓는 `set_embers`.
    embers: u32,
    pub drops: Vec<crate::ember::Ember>,
    /// 남는 엘리트의 고리(0112).
    pub lingers: Vec<Linger>,
    /// 등잔 진 잔재가 남긴 잔불 웅덩이(0344).
    pub pools: Vec<Pool>,
    /// 포자 버섯이 터진 자리의 안개(0346).
    pub clouds: Vec<Cloud>,
    /// 레일 수레(0208) — 스테이지가 지도의 레일 `|`에서 세운다.
    pub carts: Vec<cart::Cart>,
    /// 뿌리 구멍(0381 — 성소): 문지기의 뿌리 파동을 땅이 혼자 낸다. 무대가 채운다.
    pub vents: Vec<vent::Vent>,
    /// 굴(0386 9절 5 — 뿌리 뜯는 굴벌레의 터, 지도 `B`): 바닥에 난 구멍의 가운데. 굴벌레가 들어가고 나온다(`world/borer.rs`). 무대가 채운다.
    pub burrows: Vec<Vec3>,
    /// 당기는 뿌리(0386 — 뿌리의 안쪽): 바닥의 뿌리줄이 마디 쪽으로 위의 것을 끈다. 무대가 채운다.
    pub roots: Vec<roots::Root>,
    /// 모인 실(0388 — 빈 자리): 실 구덩이 · 실벽 · 다리 · 매듭. 무대가 채운다(`World::sync_seam`이 상자를 맞춘다).
    pub seam: seam::Seam,
    /// 물길(0390 — 목마른 뿌리): 수문 · 물길 · 틈의 가시. 무대가 채운다(`World::sync_sluices`가 물 칸과 상자를 맞춘다).
    pub sluices: sluice::Sluices,
    /// 다시 맺힌 매듭(0388 7절 — 빈 자리의 문지기)의 판: 울타리 · 당김 · 끊긴 매듭(`world/knot.rs`). 매듭이 없으면 처음 그대로.
    pub knot: knot::Ring,
    /// 놓지 못한 실(0392 5절 — 뿌리 아래의 문지기)의 판: 펴진 마디 · 당김의 걸음 · 끌림(`world/hold.rs`). 펴진 마디는 이 판 내내
    /// 남는다(쉬기 · 쓰러짐 뒤에도) — 기록에는 쓰지 않는다(0392 12절 1).
    pub holdfast: hold::Hold,
    /// 마른 우물(0390 7절)의 가운데 — 우물지기가 처음 설 때 세운다(`world/well.rs`). 다른 지역은 없음.
    pub well: Option<Vec3>,
    /// 마른 뿌리 기둥(0390 7절 — 수액 찾는 사슴벌레의 터, `world/sap.rs`).
    pub sap_pillars: Vec<sap::SapPillar>,
    /// 날아가는 종 조각(0125).
    pub shards: Vec<Shard>,
    /// 방랑자만 밀어내는 둥근 몸(0122 — 주민): 적·탄·공격은 지나간다(싸움에 끼지 않는다). (가운데, 반지름).
    pub bodies: Vec<(Vec3, f32)>,
    /// 합친 능력치(0064 M3 — 장신구·성장). 앱이 `apply_stats`로 넣는다.
    pub stats: crate::stats::Stats,
    /// 연 기술 나무(0106) — 칸 동작은 그 동사 자리에서 `tree.has`(0107). 앱이 기록에서 넣는다.
    pub tree: crate::progression::Tree,
    /// 마지막으로 잔불을 주운 시각(`time`) — HUD가 수를 잠깐 키운다.
    pub ember_at: f32,
    /// 금 간 땅(망치 여진)·날고 있는 수류탄·폭발 고리(0051).
    pub cracks: Vec<Crack>,
    /// 곧 내려 꽂힐 신성한 빛(0274 ②b).
    pub smites: Vec<Smite>,
    pub bombs: Vec<Bomb>,
    pub blasts: Vec<Blast>,
    /// 맞힌 자리의 불똥(2026-11-06).
    pub sparks: Vec<Spark>,
    /// 원거리가 지금 겨누는 쪽(0217 → 0219 — 수평, 길이 1): 터치로 끈 쪽·패드 스틱(보조를 붙인 뒤)·숄더뷰의 카메라 앞·커서.
    /// 렌더가 땅 위 미리보기를 그린다(무엇을 그릴지는 앱이 `View::aim_show`로). 손이 겨누지 않으면 None.
    pub aim_line: Option<Vec3>,
    /// 지금 손이 고른 거리(0306 — 이번 틱의 `Ctx::far`): 미리보기가 쏠 때와 같은 자리를 그린다(`far_spot`).
    pub aim_far: Option<Far>,
    /// 스킬(0151): 플레이어 틱이 낸 사건(틱 끝에 내보낸다), 이번 틱에 스킬의 타가 맞았나·스킬이 남긴 처치로 치는 남은 초
    /// (기세의 몫을 가른다 — 스킬로 쓰러뜨리면 덜 당겨진다).
    skill_ev: Vec<Event>,
    /// 방금 바꿔 든 무기가 가득 찬 탄창으로 나왔다(처음 드는 것 · 등에서 다 장전된 쇠뇌 — 0272 1b): 앱이 새 능력치를 넣은 뒤
    /// 벼려 늘린 탄창까지 가득으로 맞춘다(`on_weapon_swap`). 그 밖에는 바꿔 든 탄 그대로.
    pub swap_full: bool,
    skill_kill_left: f32,
    /// 스킬이 남긴 것(0158 G1): 곧 터질 "모인 자리"(끌어모으기 ㄱ), 남은 갈라진 땅(땅울림 ㄴ — 렌더가 읽는다).
    pub skill_bursts: Vec<skill_tick::Burst>,
    pub skill_zones: Vec<skill_tick::Zone>,
    /// 이 틱에 막 쓰러진 적의 자리 번호(0274 ⑥ — `tick_embers`가 채우고 `after_deaths`가 그 자리의 표를 읽는다).
    fallen: Vec<usize>,
    /// 0158 G2: 던진 무기(던지기 — 렌더가 그 자리에 무기를 그린다), 남은 불티(잔불 흩기), 버티는 동안 받아낸 조각을 던진 적(버팀 ㄴ).
    pub skill_blades: Vec<skill_tick::Blade>,
    pub skill_fields: Vec<skill_tick::Field>,
    brace_caught: Vec<usize>,
    /// 제비걸음(0214): 이번에 이미 뛰어든 적(자리 번호).
    hop_seen: Vec<usize>,
    /// 뿌리 솟기(0214): 솟은 뿌리(그림).
    pub skill_spikes: Vec<Spike>,
    /// 이번 틱의 쪽지(0278 R24 — 한 단계가 적고 뒤의 단계가 걷는 것: 땅 돌리기 · 내려찍기 · 쏜 쪽 · 맞힘 · 박자 · 등잔 …).
    /// 걷는 자리는 저마다다(`take` — 한 곳에서 지우지 않는다).
    notes: TickNotes,
    /// 물속의 걸음(0301 — `world/wade.rs`).
    wade: wade::Wade,
    /// 결(0223 11절 · 0270 C3)의 이번 틱 — 무기의 타가 닿은 것들, `skill_books`가 한꺼번에 걷는다.
    veins: VeinTick,
    /// 히트스톱 동안 들어온 눌림(공격·회피·락온·돌리기). 멈춤이 풀리는 틱에 낸다 — 버리면 멈춘 순간 누른 버튼이 사라진다.
    held: Actions,
    /// 이 틱에 공격을 쥐고 있나(0120 — 등딱지 튕김이 모으기를 끊지 않게).
    attack_down: bool,
}

impl World {
    pub fn new(name: &'static str, arena: f32) -> Self {
        World {
            name,
            player: Player {
                pos: Vec3::ZERO,
                prev: Vec3::ZERO,
                facing: std::f32::consts::PI, // -z(화면 위)를 본다
                vel: Vec3::ZERO,
                state: PState::Idle,
                hp: PLAYER_HP,
                hurt: HurtState {
                    left: 0.0,
                    stun_chain: 0,
                    stun_window: 0.0,
                    since: f32::MAX,
                    blow: 0,
                    still: 0.0,
                    vacated: false,
                },
                dodge_cd: 0.0,
                turn_cd: 0.0,
                stamina: crate::tuning::SPECS[crate::tuning::idx(P::StaminaMax)].def,
                max_hp: PLAYER_HP,
                flask_max: FLASK_CHARGES,
                stamina_idle: 0.0,
                stamina_denied: 0.0,
                denied_new: false,
                since_spill: f32::MAX,
                skill: SkillState {
                    worn: skills::START,
                    cd: [0.0; skills::N],
                    gauge: 0.0,
                    gauge_swing: 0,
                    vein_swing: [0; 5],
                    stride: 0.0,
                    sip: 0.0,
                    mend_rest: 0.0,
                    denied: 0.0,
                    chord: None,
                    rank: [1; 2],
                    pick: [skills::Pick::A; 2],
                    known: [1; 2],
                    sub: (skills::START, [0; 2], [skills::Pick::A; 2]),
                    ult_rank: 1,
                    ult: skills::Ult::Upend,
                    brace: 0,
                    reflect: false,
                    brace_soaked: 0,
                    brace_most: 0,
                    echo_left: 0.0,
                    echo_total: 0.0,
                    flurry_left: 0.0,
                    flurry_total: 0.0,
                    flurry_added: 0.0,
                    leap: 0.0,
                    place: None,
                    refunded: false,
                    ghost: false,
                    hop_from: Vec3::ZERO,
                    hop_to: Vec3::ZERO,
                    hop_home: Vec3::ZERO,
                    hop_first: None,
                    rain_at: Vec3::ZERO,
                    ambush_on: None,
                    steady: 0.0,
                },
                parry: ParryState {
                    since: f32::MAX,
                    guarded: f32::MAX,
                    chain_left: 0.0,
                    chain_n: 0,
                    release_guard: 0.0,
                    closing_swing: 0,
                    closing_ready: false,
                    primed_heavy: false,
                    riposte_swing: 0,
                    gathered_swing: 0,
                    mends: 0,
                    deflect: 0.0,
                },
                flank: false,
                flank_swing: 0,
                dash_left: 0.0,
                connected: 0,
                beat: BeatState {
                    since_swing: f32::MAX,
                    swing_hit: 0,
                    period: 0.0,
                    on: false,
                    chain: 0,
                    since: f32::MAX,
                    swing_beat: false,
                    since_perfect: f32::MAX,
                    free_dodge: false,
                    echoed: 0,
                },
                running: false,
                faces_away: false,
                attack_hold: 0.0,
                flask: FLASK_CHARGES,
                flask_lock: 0.0,
                flask_denied: 0.0,
                air: 0.0,
                vy: 0.0,
                swings: 0,
                ranged: RangedState {
                    mana: CAST_CHARGES,
                    cast_denied: 0.0,
                    grenade_denied: 0.0,
                    air_shot: false,
                    hover: 0.0,
                    cast_hold: 0.0,
                    ammo: 0,
                    reload: 0.0,
                    grenades: 0.0,
                    topup: 0.0,
                    far: None,
                },
                weapon: weapons::Id::Sword,
                sub: None,
                sub_load: None,
                swap: SwapState::default(),
                shield: None,
                bare: BareHand::default(),
                class: ClassState::default(),
                pending: None,
                pending_left: 0.0,
                combo_next: 0,
                combo_left: 0.0,
            },
            enemies: Vec::new(),
            lock: None,
            lock_cd: 0.0,
            lock_at: f32::NEG_INFINITY,
            lock_sight: true,
            obstacles: Vec::new(),
            ground: None,
            nav: None,
            flow: None,
            home_flows: std::collections::HashMap::new(),
            arena,
            hitstop: 0.0,
            skill_ev: Vec::new(),
            swap_full: false,
            skill_kill_left: 0.0,
            skill_bursts: Vec::new(),
            fallen: Vec::new(),
            skill_zones: Vec::new(),
            skill_blades: Vec::new(),
            skill_fields: Vec::new(),
            brace_caught: Vec::new(),
            hop_seen: Vec::new(),
            skill_spikes: Vec::new(),
            time: 0.0,
            kills: 0,
            lock_range: 18.0,
            lock_lose: 26.0,
            view_yaw: None,
            lock_peek: 0.0,
            unhurt: false,
            #[cfg(test)]
            flinch_probe: None,
            #[cfg(test)]
            tally: Tally::default(),
            last_lock_fwd: None,
            hold: None,
            spill_at: None,
            notes: TickNotes::default(),
            wade: wade::Wade::default(),
            veins: VeinTick::default(),
            held: Actions::default(),
            attack_down: false,
            late_ring: None,
            interact: false,
            interact_here: false,
            bolts: Vec::new(),
            embers: 0,
            drops: Vec::new(),
            lingers: Vec::new(),
            pools: Vec::new(),
            clouds: Vec::new(),
            carts: Vec::new(),
            vents: Vec::new(),
            burrows: Vec::new(),
            roots: Vec::new(),
            seam: seam::Seam::default(),
            sluices: sluice::Sluices::default(),
            well: None,
            sap_pillars: Vec::new(),
            knot: knot::Ring::default(),
            holdfast: hold::Hold::default(),
            shards: Vec::new(),
            bodies: Vec::new(),
            stats: crate::stats::Stats::default(),
            tree: crate::progression::Tree::default(),
            ember_at: f32::MIN,
            cracks: Vec::new(),
            smites: Vec::new(),
            bombs: Vec::new(),
            blasts: Vec::new(),
            sparks: Vec::new(),
            aim_line: None,
            aim_far: None,
        }
    }

    /// 락온할 깨어 있는 적이 락온 거리 안에 있나(0053 — 터치 락온 버튼을 띄울지).
    pub fn lock_candidate(&self) -> bool {
        self.enemies
            .iter()
            .any(|e| self.lock_sees(e) && e.pos.distance(self.player.pos) <= self.lock_range)
    }

    /// 이 자리가 포자 안개(0346) 안인가.
    pub fn fogged(&self, at: Vec3) -> bool {
        fog_at(&self.clouds, at)
    }

    /// 락온이 이 적을 잡을 수 있나: 락온에 드는 적(`Enemy::lockable`)이고, 포자 안개(0346)가 가리지 않는다 — 방랑자가 안개
    /// 안이면 아무것도 못 잡고, 안개 안의 적은 밖에서도 못 잡는다. 잡기 · 바꾸기 · 넘기기 · 붙들기가 다 이것을 묻는다.
    fn lock_sees(&self, e: &Enemy) -> bool {
        e.lockable() && !self.fogged(e.pos) && !self.fogged(self.player.pos)
    }

    /// 캔슬(0057, KB `action-roguelite-for-solo-dev` "캔슬 창이 곧 무기 성격"): 새 누름(회피 > 패링 > 점프 > 공격 > 마법 > 등잔)을
    /// `attack.buffer s` 동안 받아 둔다. 지금 동작이 그 행동을 직접 받는 자리(서 있음, 모으는 중의 회피·패링, 공중의 공격 = 내려찍기,
    /// 삼키기 전 회피)면 그대로 넘기고, 아니면 동작의 **캔슬 시점**이 오고 그 행동을 지금 할 수 있을 때 후딜레이를 끊어(서 있음으로)
    /// 넘긴다. 캔슬 시점: 평타 = 활성 뒤 + 후딜 × 타의 `cancel`(다음 타는 `combo.link`도), 강타 = 활성 뒤 + 후딜 × 강타의 `cancel`,
    /// 회피 = `dodge.cancel x`, 쏘기·던지기 = 손을 떠난 뒤, 착지 = `land.cancel x`, 마시기 = 삼킨 뒤(등잔은 빼고). 패링 헛침·맞음·돌리기·공중은 못 끊는다.
    fn cancel_or_buffer(&mut self, a: &Actions, t: &Tuning, dt: f32) -> Actions {
        let wpn = self.player.weapon.def();
        let pressed = if a.dodge {
            Some(Next::Dodge)
        } else if let Some(n) = self.skill_press(a, t) {
            Some(n)
        } else if a.parry {
            Some(Next::Parry)
        } else if a.jump {
            Some(Next::Jump)
        } else if a.attack {
            Some(Next::Attack)
        } else if a.cast {
            Some(Next::Cast)
        } else if a.flask {
            Some(Next::Flask)
        } else {
            None
        };
        // 버팀(0158 G2)은 버티는 동안 회피를 직접 받는다(터뜨림 없이 끊는다).
        let brace_hold = match self.player.state {
            PState::Skill { id, t: e, .. } => {
                let d = self.skill_eff(id);
                let end = d.skill.startup + d.active();
                let hold = matches!(d.skill.form, skills::Form::Brace { .. });
                hold && e >= d.skill.startup && e < end
            }
            _ => false,
        };
        // 던진 창 · 방패가 날고 있으면(0274 ②b · 0276) RB를 받아 둘 수 없다.
        let javelin = self.rb_out();
        let pl = &mut self.player;
        // 박자(2026-11-07): 공격을 누른 **그 순간**이 박자 창 안이었나. 받아 뒀다 나중에 나가는 이른 누름은 창 밖으로 친다
        // (연타가 박자를 공짜로 얻지 못하게 — KB melee-light-and-charged-attack-feel "먼저 누른 것이 남아야 창을 긁지 못한다").
        // 원거리 무기는 사격 버튼(RB)이 같은 박자를 탄다(사장 2026-11-07 "원거리 무기도 박자 있는거야. 근데 버튼이 다를뿐").
        let beat_press = if matches!(wpn.rb, Rb::Shot { .. }) {
            a.cast
        } else {
            a.attack
        };
        if beat_press {
            pl.beat.on = on_beat(pl.beat.since_swing, pl.beat.period);
        }
        pl.pending_left = (pl.pending_left - dt).max(0.0);
        if pressed.is_some() {
            pl.pending = pressed;
            pl.pending_left = t[P::AttackBuffer];
        }
        // 빠져나가는 누름(0289 2 — 구르기 · 점프 · 스킬)은 지금 동작의 캔슬 시점까지 버리지 않는다: 대검의 들어 올림처럼 받아 두는
        // 시간(`attack.buffer s`)보다 캔슬 시점이 늦으면 들어 올리는 동안 누른 구르기가 사라졌다. 캔슬 시점은 활성 · 시동 끝이라
        // 머무는 시간에는 끝이 있다.
        // 경직 중의 구르기 · 점프(0297 — 사장 "주인공 피격시 경직이 너무 큰 부분이 있는것 같은데"): 경직은 끊지 못하지만(0018) 그 동안
        // 누른 것은 경직이 끝나는 첫 틱까지 살아 있다 — 받아 두는 시간(0.3초)이 경직(0.35초 · 망토 0.42초 · 막기 깨짐 0.8초)보다 짧아
        // 맞자마자 누른 구르기가 사라졌다.
        let held = match pl.pending {
            Some(Next::Dodge | Next::Jump) if matches!(pl.state, PState::Hurt { .. }) => true,
            Some(n @ (Next::Dodge | Next::Jump | Next::Skill(_))) => {
                escapes_from(&pl.state, n) && !self.cancel_ready(n, t)
            }
            _ => false,
        };
        let pl = &mut self.player;
        if held {
            // 캔슬 시점이 오는 틱에도 남아 있게(그 틱의 줄이기 뒤에도 0보다 크게).
            pl.pending_left = pl.pending_left.max(2.0 * dt);
        }
        if pl.pending_left <= 0.0 {
            pl.pending = None;
        }
        // 마시는 동안의 등잔 누름은 버린다(0031 — 연타가 쌓이지 않게).
        if matches!(pl.state, PState::Drink { .. }) && pl.pending == Some(Next::Flask) {
            pl.pending = None;
        }
        // 경직 중의 패링 누름은 받아 두지 않는다(0110, 사장 2026-11-08): 풀린 뒤 늦게 나가면 창은 엇나가고
        // 헛침 굳음(`parry.time s`)만 남는다. 패링은 누른 그 순간의 행동 — 회피 등은 그대로 받아 둔다(경직에서 빠져나가기, 0099).
        if matches!(pl.state, PState::Hurt { .. }) && pl.pending == Some(Next::Parry) {
            pl.pending = None;
        }
        let mut out = Actions {
            attack: false,
            dodge: false,
            parry: false,
            jump: false,
            cast: false,
            flask: false,
            skill1: false,
            skill2: false,
            ult: false,
            ..*a
        };
        let Some(n) = pl.pending else {
            return out;
        };
        let set = |out: &mut Actions| match n {
            Next::Attack => out.attack = true,
            Next::Dodge => out.dodge = true,
            Next::Parry => out.parry = true,
            Next::Jump => out.jump = true,
            Next::Cast => out.cast = true,
            Next::Flask => out.flask = true,
            Next::Skill(0) => out.skill1 = true,
            Next::Skill(_) => out.skill2 = true,
            Next::Ult => out.ult = true,
        };
        // 지금 동작이 직접 받는 누름.
        let own = match pl.state {
            // 막는 동안(0223)도 서 있을 때처럼 바로 받는다 — 막다가 치기·피하기가 늦지 않게.
            PState::Idle | PState::Block { .. } => true,
            PState::Charging { .. } => matches!(n, Next::Dodge | Next::Parry),
            PState::CastCharge { .. } => n == Next::Dodge,
            PState::Drink { gulped: false, .. } => n == Next::Dodge,
            // 공중: 공격 = 내려찍기(0027), RB = 내려 쏘기(0111).
            PState::Jump { plunge: false, .. } => matches!(n, Next::Attack | Next::Cast),
            // 스킬의 시동 안에 들어온 큰 기술(두 버튼 함께, 0151) — 스킬 틱이 바꿔친다.
            PState::Skill { t: e, .. } => {
                (n == Next::Ult && e < t[P::SkillChord]) || (n == Next::Dodge && brace_hold)
            }
            _ => false,
        };
        if own {
            // 직접 받는 자리면 한 번만 넘긴다(되든 막히든 — 막힌 누름을 계속 다시 넣으면 스태미나가 차는 순간 원치 않은 회피가 나갔다).
            set(&mut out);
            pl.pending = None;
            return out;
        }
        // 그 행동을 지금 할 수 있나(못 하면 끊지 않고 기다린다 — 끊고 아무것도 안 나가면 손해).
        let can = match n {
            Next::Dodge => pl.dodge_cd <= 0.0 && pl.stamina > 0.0,
            Next::Parry | Next::Jump => pl.stamina > 0.0,
            Next::Attack => {
                if wpn.grenade.is_some() {
                    pl.ranged.grenades >= 1.0
                } else {
                    pl.stamina > 0.0
                }
            }
            Next::Cast => match wpn.rb {
                Rb::Toss => pl.ranged.mana >= 1.0 && !javelin,
                Rb::Shot { .. } => pl.ranged.ammo >= 1,
            },
            Next::Flask => pl.flask > 0 && pl.hp < pl.max_hp && pl.flask_lock <= 0.0,
            Next::Skill(slot) => pl.skill.cd[pl.skill.worn[slot as usize % 2].index()] <= 0.0,
            Next::Ult => pl.skill.gauge >= 1.0,
        };
        let ready = self.cancel_ready(n, t);
        // 스킬에서 빠져나가는가(0358): 시동 안이면(아직 아무것도 나가지 않았다) 쓴 대기를 돌려준다 — 두 버튼 함께의 바꿔치기와 같은 셈.
        // 시동 동안 뛰어드는 것(땅울림 ㄱ의 멀리 뛰기)은 시동이 이미 무엇을 준 것이라 돌려주지 않는다(0366 — 시동 끝에서 끊기를
        // 되풀이하면 대기 없이 6m씩 내달렸다).
        let skill_exit = match self.player.state {
            PState::Skill { id, t: e, .. } => {
                let d = self.skill_eff(id);
                let leaps = matches!(d.twist, Some(skills::Twist::Leap { .. }));
                Some((id, e < d.skill.startup && !leaps))
            }
            _ => None,
        };
        // 남김없이 휘두르는 대검(0274 ④)은 끝 타 뒤에도 잇는다 — `next_hit` 한 곳.
        let next = match self.player.state {
            PState::Attack { hit, .. } => Some(self.next_hit(hit)),
            _ => None,
        };
        let closing_cell = self.tree.has(Cell::ClosingBlow);
        let pl = &mut self.player;
        if ready && can {
            if let Some(after) = next {
                // 다음 타로 잇는다(마지막 타 뒤면 처음부터). 맺음타(0107·0108)는 마지막 타 뒤에도 콤보를 기억한다 —
                // 박자에 누른 마지막 타 뒤의 누름은 대개 이 캔슬 길로 나간다(끝까지 기다리지 않는다).
                let closing = after.is_none() && closing_cell;
                pl.combo_next = after.unwrap_or(0);
                pl.parry.closing_ready = closing;
                pl.combo_left = if after.is_some() || closing {
                    t[P::ComboKeep]
                } else {
                    0.0
                };
            }
            // 회피를 끊고 나가는 공격 = 대시 공격(2026-11-06).
            if matches!(pl.state, PState::Dodge { .. }) && n == Next::Attack {
                pl.dash_left = DASH_ATTACK_LATE;
            }
            if matches!(pl.state, PState::Drink { .. }) {
                pl.flask_lock = t[P::FlaskLock];
            }
            // 스킬을 끊고 나가면(0358 — 판정 중의 방어 동작) 스킬 틱이 틱마다 적던 것(꿰뚫어 지나감 · 버팀)을 거둔다 — 끊은 뒤까지 남지 않게.
            if let Some((id, unspent)) = skill_exit {
                pl.skill.ghost = false;
                pl.skill.brace = 0;
                if unspent {
                    pl.skill.cd[id.index()] = 0.0;
                }
            }
            pl.state = PState::Idle;
            set(&mut out);
        }
        out
    }

    /// 지금 동작의 **캔슬 시점**이 왔나(0057 — `n`으로 끊으려 할 때): 받아 둔 누름(`cancel_or_buffer`)과 교체 공격(`weapon_swap`)이
    /// 같은 자리를 읽는다. 평타 = 활성 뒤 + 후딜 × 타의 `cancel`(다음 타는 `combo.link`도), 강타 = 활성 뒤 + 후딜 × 강타의 `cancel`,
    /// 회피 = `dodge.cancel x`, 쏘기·던지기 = 손을 떠난 뒤, 착지 = `land.cancel x`, 마시기 = 삼킨 뒤, 스킬·큰 기술 = 판정이 끝난 뒤
    /// (스킬을 방어 동작 — 패링 · 구르기 · 점프 — 로 끊는 것만은 언제든, 0358).
    ///
    /// 빠져나가는 캔슬(0289 2 — 사장 "공격중 캔슬 (구르기 혹은 점프 혹은 기술로), 기술중 캔슬 (구르기 혹은 점프로). 구르기 중 점프 캔슬
    /// 필요함."): 평타 · 강타 → 구르기 · 점프 · 스킬은 **활성이 끝나면**(후딜의 몫 `cancel`을 기다리지 않는다 — 선딜 · 들어 올림 ·
    /// 활성은 끊지 못한다), 스킬 → 패링 · 구르기 · 점프는 누른 틱에(0358 — 0289 2의 "판정이 끝나면"을 바꿈: 판정 중에 끊으면
    /// 그림은 다 나가고 타는 반만 드는 것을 방어를 고른 값으로 둔다), 구르기 → 점프는 `DODGE_JUMP_CANCEL`. 셋 모두 누른 것은 그 때까지 남는다
    /// (`escapes_from`). 다음 평타로 잇는 때(무기의 박자 · 대검의 거둠 0284)는 그대로.
    fn cancel_ready(&self, n: Next, t: &Tuning) -> bool {
        let pl = &self.player;
        let wpn = pl.weapon.def();
        let evade = matches!(n, Next::Dodge | Next::Jump);
        let escape = evade || matches!(n, Next::Skill(_));
        match pl.state {
            PState::Attack { t: e, hit, .. } if escape => {
                let (s0, a0, _) = hit_times(t, wpn, hit);
                e >= s0 + a0
            }
            PState::Heavy { t: e, .. } if escape => {
                let (s0, a0, _) = heavy_times(t, wpn);
                e >= s0 + a0
            }
            PState::Dodge { t: e, .. } if n == Next::Jump => {
                e >= t[P::DodgeTime] * crate::tuning::DODGE_JUMP_CANCEL
            }
            PState::Attack { t: e, hit, .. } => {
                let (s0, a0, r0) = hit_times(t, wpn, hit);
                let k = wpn.hit(hit).map_or(0.0, |h| h.cancel);
                let base = s0 + a0 + r0 * k;
                let last = self.next_hit(hit).is_none();
                if n == Next::Attack && !last {
                    e >= base.max(s0 + a0 + r0 * t[P::ComboLink])
                } else {
                    e >= base
                }
            }
            PState::Heavy { t: e, .. } => {
                let (s0, a0, r0) = heavy_times(t, wpn);
                e >= s0 + a0 + r0 * wpn.heavy.map_or(0.0, |h| h.cancel)
            }
            PState::Dodge { t: e, .. } => e >= t[P::DodgeTime] * t[P::DodgeCancel],
            PState::Cast { fired, .. } => fired,
            PState::Throw { thrown, .. } => thrown,
            PState::Land { t: e, dur, .. } => e >= dur * t[P::LandCancel],
            PState::Drink { gulped, .. } => gulped,
            // 방어 동작(패링 · 구르기 · 점프)은 스킬을 언제든 끊는다(0358, 사장 2026-12-09 "기술중이 패링으로 기술 취소 할수는
            // 있어야지" · "구르기도 마찬가지로 하자" · "점프도 캔슬 시켜. 다 방어행동이니까") — 시동 · 판정 중에도. 0289 2의 "판정이
            // 끝나면"을 바꾼다: 막고 피하는 손이 기술에 묶여 떼 속에서 받아치지도 빠지지도 못했다. 판정 중에 끊으면 그림은 나갔는데
            // 타는 반만 드는 것은 방어를 고른 값이다. 같은 동작으로 같은 동작을 끊지는 않는다(헛친 패링은 그대로 굳는다).
            // 큰 기술은 아니다(세계를 멈추고 거는 수).
            PState::Skill { .. } if matches!(n, Next::Parry | Next::Dodge | Next::Jump) => true,
            // 스킬·큰 기술의 후딜(0151): 판정이 끝나면(그 단의 실제 길이로 — 바퀴가 늘거나 길을 되돌아가면 길어진다, 0158)
            // 회피·다른 스킬·평타로 끊는다.
            PState::Skill { id, t: e, .. } => {
                let d = self.skill_eff(id);
                e >= d.skill.startup + d.active()
            }
            PState::Ult { done, .. } => done,
            // 들이받기(0276): 내달린 뒤.
            PState::Rush { t: e, .. } => e >= crate::tuning::RUSH_TIME,
            _ => false,
        }
    }

    /// 무기를 바꾼다(0051): 콤보는 처음부터, 원거리 무기는 탄창·수류탄 가득.
    /// 방패를 정한다(0223 — 기록에서 앱이).
    pub fn set_shield(&mut self, shield: Option<crate::shield::Id>) {
        self.player.shield = shield;
        // 방패가 한손 무기의 쥔 꼴을 가른다(0225 — 방패 기술 · 결투 기술).
        self.refit_skills();
    }

    /// 지금 손에 쥔 꼴(0225 → 0272): 든 무기의 종류, 한손 계열은 방패와 함께인가로 갈린다(맨손은 무기 판이 없다).
    pub fn grip(&self) -> weapons::Grip {
        self.player.weapon.grip(self.player.shield.is_some())
    }

    /// 날카로움의 덤을 받는 손인가(0270 C5 — `hurt_by`의 `Knack::keen`): 0274 ③부터 날카로움을 대표로 삼는 쌍단검(도적의 손 — 종류
    /// 표의 `Quirks::keen`)과 맨손(0286부터 몽크 — 같은 칸), 방패 없이. 한손검은 0274 ②에서 전사(충격 · 흡수)가 되어 이 덤을 쌍단검에 넘겼다.
    pub fn keen(&self) -> bool {
        self.player
            .weapon
            .class()
            .is_none_or(|c| c.def().quirks.keen)
            && self.player.shield.is_none()
    }

    /// 방랑자의 타가 싣는 손의 덤(`hurt_by` 한 곳 — 0270 C5 날카로움 · 0274 ③ 급소): 급소는 든 무기의 주특성(`Art::sneak`, 쌍단검)이
    /// 있을 때 지금 방랑자의 자리에서 본다(등 뒤인가).
    pub fn knack(&self) -> Knack {
        let sneak = self.player.weapon.art().sneak();
        Knack {
            keen: self.keen(),
            sneak: (sneak > 1.0).then_some((self.player.pos, sneak)),
            sure: false,
            hex: self.player.weapon.art().hex(),
        }
    }

    /// 지금 막을 수 있나(0223): 방패가 쓰인다(`shield_guards`) — 던진 방패가 날고 있는 동안(0276)은 막지 못한다
    /// (누르는 순간의 패링은 그대로 — 패링 판정 시간을 건드리지 않는다).
    pub fn can_block(&self) -> bool {
        self.shield_guards() && !self.shield_out()
    }

    /// 방패가 쓰이나(0223 · 0276): 방패를 들었고 든 무기가 한손이다(두 손 무기면 방패는 쉰다) — 길게 눌러 막기 · 놓아 들이받기.
    pub fn shield_guards(&self) -> bool {
        self.player.shield.is_some() && self.player.weapon.takes_shield()
    }

    /// 방패가 RB를 맡나(0276 → 0281): 방패가 쓰이고, 든 종류의 RB가 주된 공격이 아니다(`Quirks::rb_main` — 완드는 방패를 들어도
    /// RB가 저주탄 그대로: 방패는 막고 들이받을 뿐 날지 않는다). 날아가 있어도 참이다 — 그동안 RB는 막히고 평타가 방패를 불러들인다.
    pub fn shield_throws(&self) -> bool {
        self.player.shield.is_some() && self.player.weapon.throws_shield()
    }

    /// 방랑자가 놓거나 던진 것을 모두 치운다(0278 고침 — 쉬기 · 쓰러져 다시 서기가 부른다): 날고 있는 탄(던진 창 · 방패도 — 날고 있는
    /// 것을 지우면 곧 손에 있는 것이다: `rb_out` · `shield_out`은 날고 있는 탄을 볼 뿐), 꽂히기 전의 신성한 빛 · 수류탄 · 폭발 고리(남는
    /// 엘리트가 터뜨린 것도) · 금 간 땅 · 불똥, 스킬이 남긴 것(모인 자리 · 갈라진 땅 · 던진 무기 · 마당과 덫 · 솟은 뿌리)과 그 스킬이
    /// 기억하던 적 번호(적은 다시 세워지면 번호가 바뀐다). 다시 선 방랑자 곁에서 지난 싸움의 것이 터지거나 남지 않게.
    /// 적이 던진 것(종 조각 `shards`)과 남는 엘리트의 고리(`lingers`)는 부르는 쪽이 적을 다시 세우며 지운다.
    pub fn clear_placed(&mut self) {
        self.bolts.clear();
        self.smites.clear();
        self.bombs.clear();
        self.blasts.clear();
        self.cracks.clear();
        self.sparks.clear();
        self.skill_bursts.clear();
        self.skill_zones.clear();
        self.skill_blades.clear();
        self.skill_fields.clear();
        self.skill_spikes.clear();
        self.brace_caught.clear();
        self.hop_seen.clear();
    }

    /// 적을 지운 뒤 월드가 든 적 번호를 새 번호로 당긴다(0364 — `drop_keeper`가 문지기를 지운 뒤 부른다). `moved(i)`는 옛 번호 i의
    /// 새 번호, 지운 적이면 `None`. 적 번호를 드는 칸을 월드에 새로 만들면 여기에 한 줄 — 안 그러면 그 칸이 옆의 적을 가리킨다(#46의
    /// 엘리트 · 마당, 2차 QA의 종 치기가 20m 옆 적에게서 울던 것). 지운 적이 던진 종 조각은 같이 지운다.
    pub fn reindex_enemies(&mut self, moved: impl Fn(usize) -> Option<usize>) {
        let remap = |ids: &mut Vec<usize>| *ids = ids.iter().filter_map(|&i| moved(i)).collect();
        self.lock = self.lock.and_then(&moved);
        for c in &mut self.carts {
            c.rider = c.rider.and_then(&moved);
            remap(&mut c.hit);
        }
        // 뿌리 구멍 · 종 조각(0381 · 0383)의 고리가 이번에 친 것(4차 QA).
        for v in &mut self.vents {
            remap(&mut v.hit);
        }
        remap(&mut self.fallen);
        // 엮인 잔재(0386)의 이끄는 것 — 지워졌으면 엮임도 풀린다.
        for en in &mut self.enemies {
            en.bond = en
                .bond
                .and_then(|b| moved(b.lead).map(|lead| crate::enemy::Bond { lead, ..b }));
            // 모으는 것(0388 6절)이 모으던 주검 — 지워졌으면 모으기도 끊긴다.
            en.gather = en
                .gather
                .and_then(|g| moved(g.corpse).map(|corpse| crate::enemy::Gather { corpse, ..g }));
        }
        remap(&mut self.brace_caught);
        remap(&mut self.hop_seen);
        let sk = &mut self.player.skill;
        sk.hop_first = sk.hop_first.and_then(&moved);
        sk.ambush_on = sk.ambush_on.and_then(&moved);
        for b in &mut self.skill_bursts {
            match &mut b.kind {
                skill_tick::BurstKind::Toll { on } => *on = on.and_then(&moved),
                skill_tick::BurstKind::Blast
                | skill_tick::BurstKind::Echo
                | skill_tick::BurstKind::Vacant => {}
            }
        }
        self.shards.retain_mut(|s| match moved(s.from) {
            Some(n) => {
                s.from = n;
                true
            }
            None => false,
        });
    }

    /// 놓이거나 날고 있는 것의 가짓수마다 수(시험 — `clear_placed`가 치우는 것과 같은 차례).
    #[cfg(test)]
    pub fn placed_counts(&self) -> [usize; 11] {
        [
            self.bolts.len(),
            self.smites.len(),
            self.bombs.len(),
            self.blasts.len(),
            self.cracks.len(),
            self.sparks.len(),
            self.skill_bursts.len(),
            self.skill_zones.len(),
            self.skill_blades.len(),
            self.skill_fields.len(),
            self.skill_spikes.len(),
        ]
    }

    /// 던진 방패가 날고 있나(0276 — 가는 길이든 돌아오는 길이든). 그동안 왼손에는 방패가 없다(렌더 `hide_unheld`).
    pub fn shield_out(&self) -> bool {
        self.bolts
            .iter()
            .any(|b| b.def.look == weapons::Look::Shield)
    }

    /// 손으로 돌아올 RB가 날고 있나(던진 창 0274 ②b · 던진 방패 0276) — 그동안 RB는 막힌다.
    pub fn rb_out(&self) -> bool {
        self.bolts.iter().any(|b| b.def.returns())
    }

    /// 지금 RB의 원거리 수단(0274 ②b → 0276): 방패가 맡으면 방패 던지기(`SHIELD_TOSS` — 종류의 RB 칸보다 앞선다), 아니면 든 무기의 것.
    pub fn rb_toss(&self) -> Option<weapons::Toss> {
        if self.shield_throws() {
            Some(weapons::SHIELD_TOSS)
        } else {
            self.player.weapon.toss()
        }
    }

    /// 지금 RB의 탄 둘(보통 · 모은 것) — 쏠 때 · 미리보기 · 그림이 같이 읽는다. 땅을 짚는 손(0274 ⑤ — 낫의 빈 손)이면 가시 씨앗이
    /// 솟는 둘레가 넓다(`BARE_GROUND_REACH` — 솟는 둘레는 탄의 `scale`이다).
    pub fn rb_bolts(&self) -> (weapons::Bolt, weapons::Bolt) {
        let (mut a, mut b) = self.rb_bolts_plain();
        // 입에 붙은 말(0274 ⑥ — 완드를 멘 보조특성): 종류의 원거리 수단(사격 무기의 볼트 · 화살은 아니다)의 피해 +.
        if !a.is_shot() {
            a.damage += self.stats.toss_dmg;
            b.damage += self.stats.toss_dmg;
        }
        (a, b)
    }

    fn rb_bolts_plain(&self) -> (weapons::Bolt, weapons::Bolt) {
        if self.shield_throws() {
            (weapons::SHIELD_TOSS.bolt, weapons::SHIELD_TOSS.charged)
        } else {
            let (mut a, mut b) = self.player.weapon.bolts();
            if self.bare() == Some(weapons::Bare::GroundHand) {
                for x in [&mut a, &mut b] {
                    if x.look == weapons::Look::Seed {
                        x.scale *= weapons::BARE_GROUND_REACH;
                    }
                }
            }
            (a, b)
        }
    }

    /// 빈 손의 결(0276): 앱이 보조무기 슬롯이 비었다고 했고(`set_open_hand`) 부무기(`set_sub`)도 방패(`set_shield`)도 없으면 — 든 무기
    /// 종류의 결. 월드가 묻는 곳은 여기 하나다(앱은 장비를 바꿀 때마다 `arm_world`로 넘기고, 바꿔 들기는 부무기가 있을 때만 된다 —
    /// 바꿔 든 뒤에도 부무기 칸에 옛 무기가 있으니 결은 없다). 맨손은 없다.
    pub fn bare(&self) -> Option<weapons::Bare> {
        let pl = &self.player;
        // 맨손(0290 — 사장 "보조무기를 들면 맨손이 약해지는식")도 다른 종류와 같다: 보조무기 · 방패를 들면 열린 손이 꺼진다.
        if !pl.bare.open || pl.sub.is_some() || pl.shield.is_some() {
            return None;
        }
        pl.weapon.bare()
    }

    /// 보조무기 슬롯이 비었다고 앱이 말한다(0276 — 장비가 바뀔 때마다 `App::arm_world` 한 곳에서). 월드는 장비를 모르니 처음은
    /// 거짓이다(시험 · 시나리오의 `World::new`는 빈 손의 결 없이 무기 표 그대로). 참이어도 부무기 · 방패가 있으면 결은 없다(`bare`).
    pub fn set_open_hand(&mut self, open: bool) {
        self.player.bare.open = open;
    }

    /// 지금 쥔 꼴의 평타 한 타(무기 표 + 빈 손의 결 0276 — 두 손으로 쥔 한손검의 넓어진 끝 타 · 길게 잡은 창의 닿는 거리).
    /// 판정(`apply_strike`)과 그림(`overlays`)이 같이 읽는다 — 그림이 판정보다 크지 않게.
    pub fn hit_of(&self, i: u8) -> Option<weapons::Hit> {
        let wpn = self.player.weapon.def();
        let mut h = *wpn.hit(i)?;
        // 결마다(와일드카드 없이 — 0278 R14): 타의 꼴을 바꾸는 결만 여기, 나머지는 제 동사의 자리에서.
        use weapons::Bare;
        match self.bare() {
            Some(Bare::TwoHands) => {
                if i != weapons::DASH && wpn.after(i).is_none() {
                    h.arc *= weapons::BARE_SWORD_LAST_ARC;
                }
            }
            Some(Bare::LongGrip) => h.reach *= weapons::BARE_SPEAR_REACH,
            Some(
                Bare::Prayer
                | Bare::Weave
                | Bare::Snare
                | Bare::LightStep
                | Bare::ShadowStep
                | Bare::Reckless
                | Bare::GroundHand
                | Bare::PactMark
                | Bare::OpenHand,
            )
            | None => {}
        }
        Some(h)
    }

    /// 지금 쥔 꼴의 강공격(무기 표 + 빈 손의 결 0276 — 두 손으로 쥔 한손검은 두 손 내려베기: 망치의 내려치기 동작, 자세 피해 ↑).
    pub fn heavy_of(&self) -> Option<weapons::Heavy> {
        let mut h = self.player.weapon.def().heavy?;
        // 자세 피해의 배는 적마다(잡몹 · 문지기) — `strike_lands`가 얹는다.
        if self.bare() == Some(weapons::Bare::TwoHands) {
            h.reach *= weapons::BARE_SWORD_HEAVY_REACH;
            h.anim_charge = "hammer_charge";
            h.anim_heavy = "hammer_slam";
        }
        // 휘도는 반격(0405): 패링 반격은 앞이 아니라 둘레를 친다 — 판정 · 초승달이 같이 이 꼴을 읽는다.
        if self.wheeling() {
            h.shape = Shape::Circle;
        }
        Some(h)
    }

    /// RB 칸의 수(0111 — 종류의 칸 `Toss::charges`(0274 ⑥ 완드 · 0282 지팡이는 많다), 두 손으로 엮는 지팡이 0276은 그 위에 하나 더).
    pub fn cast_charges(&self) -> f32 {
        let own = self.rb_toss().map_or(CAST_CHARGES, |r| r.charges);
        if self.bare() == Some(weapons::Bare::Weave) {
            own + weapons::BARE_STAFF_EXTRA
        } else {
            own
        }
    }

    /// RB를 다 모으는 초(0056 `cast.charge s` — 두 손으로 엮는 지팡이 0276은 짧다).
    pub fn cast_full(&self, t: &Tuning) -> f32 {
        t[P::CastCharge]
            * if self.bare() == Some(weapons::Bare::Weave) {
                weapons::BARE_STAFF_CHARGE
            } else {
                1.0
            }
    }

    /// 지금 막고 있나.
    pub fn guarding(&self) -> bool {
        matches!(self.player.state, PState::Block { .. })
    }

    /// 부무기를 정한다(0223 — 기록에서 앱이). 주무기와 같은 무기도 된다(0290 — 같은 무기 둘: 앱이 다른 아이템을 멘다). 탄은 처음
    /// 드는 것처럼(가득).
    pub fn set_sub(&mut self, sub: Option<weapons::Id>) {
        let pl = &mut self.player;
        pl.sub = sub;
        pl.sub_load = None;
    }

    /// 주무기와 부무기를 바꿔 든다(0223). 내려놓는 무기의 탄·수류탄·장전은 남겨 두고, 드는 무기는 남겨 둔 것이 있으면 그것으로 —
    /// 바꿔 들어 탄창을 채우는 길이 없게. 장전 시계는 내려놓은 동안 흐르지 않는다 — **쇠뇌만은 등에서도 장전된다**(보조특성,
    /// 0272 1b `SubTrait::stowed_reload`): 덜 찬 탄창으로 메면 장전이 돌기 시작하고(이미 돌고 있으면 이어서), 제 장전 시간이 지나면
    /// 가득이다(`tick_player_clocks`). 손에 든 동안의 장전은 그대로다.
    pub fn swap_weapons(&mut self) -> Option<weapons::Id> {
        let pl = &mut self.player;
        let to = pl.sub?;
        let from = pl.weapon;
        let mut keep = Stowed {
            ammo: pl.ranged.ammo,
            grenades: pl.ranged.grenades,
            reload: pl.ranged.reload,
            topping: false,
            full: false,
        };
        let load = pl.sub_load.take();
        // 스킬 칸도 무기를 따라 통째로 바뀐다(0223 V3) — 대기는 스킬마다라 그대로 흐른다.
        let sk = &mut pl.skill;
        std::mem::swap(&mut sk.worn, &mut sk.sub.0);
        std::mem::swap(&mut sk.known, &mut sk.sub.1);
        std::mem::swap(&mut sk.pick, &mut sk.sub.2);
        if let (true, Rb::Shot { reload, .. }) = (
            from.sub_trait().is_some_and(|s| s.stowed_reload),
            from.def().rb,
        ) {
            if keep.ammo < self.mag_of(from) && keep.reload <= 0.0 {
                keep.reload = reload;
                keep.topping = true;
            }
        }
        self.set_weapon(to);
        // 처음 드는 것(가득) · 등에서 다 장전된 것은 가득 — 앱이 새 능력치의 탄창으로 맞춘다(`swap_full`).
        self.swap_full = load.is_none_or(|l| l.full);
        let pl = &mut self.player;
        if let Some(l) = load.filter(|l| !l.full) {
            pl.ranged.ammo = l.ammo;
            pl.ranged.grenades = l.grenades;
            pl.ranged.reload = if l.topping { 0.0 } else { l.reload };
        } else if let Some(l) = load {
            // 가득(등에서 다 장전됨): 탄창은 `set_weapon`이 채운 그대로, 수류탄은 내려놓은 그대로.
            pl.ranged.grenades = l.grenades;
        }
        pl.sub = Some(from);
        pl.sub_load = Some(keep);
        Some(to)
    }

    /// 지금 바꾸면 교체 공격이 나가나(0272 1b): 창이 열려 있고(내 타가 닿은 직후 · 받아친 직후 — `SWAP_LINK`), 잠금이 풀렸고
    /// (`SWAP_STRIKE_LOCK`), 땅에 서 있고, 한 타의 값을 치를 수 있다(기력 — 사격 무기는 멘 탄창에 탄도). HUD의 보조무기 그림이 같이 읽는다.
    pub fn swap_strikes(&self) -> bool {
        let pl = &self.player;
        let Some(to) = pl.sub else {
            return false;
        };
        if pl.swap.link <= 0.0 || pl.swap.lock > 0.0 || pl.stamina <= 0.0 || pl.air > 0.0 {
            return false;
        }
        match to.entry() {
            Some(weapons::Entry::Dash) => true,
            // 멘 탄창(처음 드는 것이면 가득).
            Some(weapons::Entry::Shot) => pl.sub_load.is_none_or(|l| l.full || l.ammo >= 1),
            None => false,
        }
    }

    /// 주/부무기 바꾸기(0223 → 0261): 배치표의 바꾸기 버튼(패드 L3·키보드 X·터치의 바꾸기 버튼) 하나로. 서 있거나 막는 동안이면 바로,
    /// 다른 동작 중이면 받아 두었다가(`SWAP_BUFFER`) 서는 순간 바꾼다 — 휘두르는 끝에 누른 바꾸기가 사라지지 않게.
    /// 0223의 "패링 + 평타 = 바꾸기" 조합은 걷었다(사장 2026-11-20 "조합 할 필요 없는 듯").
    ///
    /// **교체 공격(0272 1b)**: 내 타가 닿은 직후나 받아친 직후(`swap_strikes`)의 바꾸기는 들어오는 무기의 한 타와 함께 나간다 —
    /// 이어 치기의 한 갈래라 내 공격 동작(평타 · 강공격 · 쏘기) 중이면 다음 타로 잇는 그 캔슬 시점(`cancel_ready`)에서 후딜을 끊는다
    /// (판정 시간 · 무적은 없다, 0095 원칙 2). 그 밖의 바꾸기는 지금까지와 같다. 한 번 나가면 `SWAP_STRIKE_LOCK` 동안은 그냥 바꾼다.
    fn weapon_swap(&mut self, a: &Actions, t: &Tuning, dt: f32, ev: &mut Vec<Event>) {
        let pl = &mut self.player;
        pl.swap.link = (pl.swap.link - dt).max(0.0);
        pl.swap.lock = (pl.swap.lock - dt).max(0.0);
        pl.swap.buf = (pl.swap.buf - dt).max(0.0);
        if a.swap {
            // 교체 공격이 될 누름은 창이 닫힐 때까지 받아 둔다 — 느린 무기(망치)의 캔슬 시점은 맞힌 뒤 0.3초를 넘는다.
            let link = if self.swap_strikes() {
                self.player.swap.link
            } else {
                0.0
            };
            self.player.swap.buf = link.max(crate::tuning::SWAP_BUFFER);
        }
        let pl = &mut self.player;
        if pl.swap.buf <= 0.0 || pl.sub.is_none() {
            return;
        }
        let standing = matches!(pl.state, PState::Idle | PState::Block { .. });
        let own_move = matches!(
            pl.state,
            PState::Attack { .. } | PState::Heavy { .. } | PState::Cast { .. }
        );
        let strike = self.swap_strikes();
        if !(standing || (strike && own_move && self.cancel_ready(Next::Attack, t))) {
            return;
        }
        let pl = &mut self.player;
        pl.swap.buf = 0.0;
        pl.state = PState::Idle;
        if let Some(to) = self.swap_weapons() {
            ev.push(Event::WeaponSwap { to });
            if strike {
                let pl = &mut self.player;
                pl.swap.entry = true;
                pl.swap.link = 0.0;
                pl.swap.lock = crate::tuning::SWAP_STRIKE_LOCK;
            }
        }
    }

    pub fn set_weapon(&mut self, id: weapons::Id) {
        let pl = &mut self.player;
        pl.weapon = id;
        pl.combo_next = 0;
        pl.combo_left = 0.0;
        // 박자도 새로(0087 — 앞 무기의 박자 부채꼴이 남지 않게).
        pl.beat.period = 0.0;
        pl.ranged.reload = 0.0;
        let w = id.def();
        let mag = self.mag_of(id);
        let pl = &mut self.player;
        pl.ranged.ammo = mag;
        pl.ranged.grenades = w.grenade.map_or(0.0, |g| g.count as f32);
        if !matches!(pl.state, PState::Hurt { .. } | PState::Jump { .. }) {
            pl.state = PState::Idle;
        }
        self.refit_skills();
    }

    /// 끼운 칸을 지금 쥔 꼴에 맞춘다(0223 V3 → 0225): 그 꼴로 쓸 수 없는 스킬이 놓인 칸은 빈 칸(단 0)이 된다 — 누름·HUD·터치가 모두
    /// `rank`를 본다. 무기를 들 때·바꿔 들 때·방패를 들고 내릴 때·칸을 끼울 때 부른다.
    pub(crate) fn refit_skills(&mut self) {
        let grip = self.grip();
        let pl = &mut self.player;
        for i in 0..2 {
            pl.skill.rank[i] = if pl.skill.worn[i].def().fits(grip) {
                pl.skill.known[i]
            } else {
                0
            };
        }
    }

    /// 그 무기의 탄창(0180 — 표의 탄창 + 능력치의 몫 `Stats::mag`, 사격 무기가 아니면 0).
    pub fn mag_of(&self, id: weapons::Id) -> u8 {
        match id.def().rb {
            Rb::Shot { mag, .. } => (mag as i32 + self.stats.mag).clamp(1, u8::MAX as i32) as u8,
            Rb::Toss => 0,
        }
    }

    /// 쇠뇌의 덧장전(0274 ②b — `Rhythm::Crank`)이 다음 한 발을 얼마나 채웠나(0..1): 멈춰 선 지 `wait`초 뒤부터 `each`초에 걸쳐
    /// 차오르고, 한 발이 들면 0으로(틱이 `topup`을 `wait`로 되돌린다 — `player_tick`). 다른 리듬 · 사격 무기가 아니면 0.
    /// HUD의 탄창이 읽는다(0278 R25c — 그리기가 규칙을 다시 세지 않게).
    pub fn topup_share(&self) -> f32 {
        let pl = &self.player;
        match pl.weapon.rhythm() {
            Some(weapons::Rhythm::Crank { wait, each }) => {
                ((pl.ranged.topup - wait) / each.max(0.01)).clamp(0.0, 1.0)
            }
            Some(weapons::Rhythm::Draw { .. }) | None => 0.0,
        }
    }

    /// 종류 표(`species.rs`)의 적 하나를 세운다.
    /// 가진 잔불.
    pub fn embers(&self) -> u32 {
        self.embers
    }

    /// 잔불을 얻는다(상자 · 받은 보상 · 거둔 것).
    pub fn earn(&mut self, n: u32) {
        self.embers += n;
    }

    /// 길을 건넌다(0118): 끌려오던 잔불과 끌릴 거리 안의 잔불은 손에 들어온다 — 바닥의 것은 지역과 함께 사라지므로,
    /// 곧 주웠을 것을 건너는 순간에 잃지 않게. 끌릴 거리 밖에 두고 온 것은 그대로 두고 간다. 얻은 값을 돌려준다.
    pub fn gather_embers(&mut self) -> u32 {
        let to = self.player.pos + Vec3::Y * 0.9;
        let mut got = 0;
        self.drops.retain(|e| {
            let near = e.pulled || (to - e.pos).length() <= crate::tuning::EMBER_MAGNET_R;
            if near {
                got += e.value;
            }
            !near
        });
        self.embers += got;
        got
    }

    /// 잔불을 쓴다 — 모자라면 쓰지 않고 거짓. 부르는 쪽은 먼저 값을 견주고 알린다(가게 · 레벨), 이것은 그 뒤의 셈.
    pub fn spend(&mut self, n: u32) -> bool {
        if self.embers < n {
            return false;
        }
        self.embers -= n;
        true
    }

    /// 기록 · 옛 월드에서 가진 수를 되놓는다(판을 세울 때 · 지역을 옮길 때 — 얻거나 쓰는 것이 아니다).
    pub fn set_embers(&mut self, n: u32) {
        self.embers = n;
    }

    /// 바꿔 든 뒤 능력치를 다시 합친다(0272 1b — 든 무기의 옵션 · 보조특성이 바뀐다): 탄창은 바꿔 든 그대로, 가득으로 나온 것
    /// (처음 드는 것 · 등에서 다 장전된 쇠뇌 — `swap_full`)만 새 탄창까지 가득. `held` = 이제 든 무기(0278 R24 — 앱 두 곳이 같은
    /// 셈으로 탄창을 바로 고치던 것).
    pub fn restat_after_swap(&mut self, s: crate::stats::Stats, held: weapons::Id) {
        let ammo = if self.swap_full {
            u8::MAX
        } else {
            self.player.ranged.ammo
        };
        self.apply_stats(s, false);
        self.player.ranged.ammo = ammo.min(self.mag_of(held));
    }

    /// 능력치를 바꾼다(0064 M3 — 장신구를 갈아 끼우거나 성장했을 때). 체력·등잔은 새 최대를 넘지 않게, `refill`이면 가득.
    pub fn apply_stats(&mut self, s: crate::stats::Stats, refill: bool) {
        // 탄창(0180): 가득이었거나 `refill`이면 새 탄창으로 가득, 아니면 새 탄창 안으로.
        let was_full = self.player.ranged.ammo >= self.mag_of(self.player.weapon);
        self.stats = s;
        let mag = self.mag_of(self.player.weapon);
        let pl = &mut self.player;
        pl.ranged.ammo = if refill || was_full {
            mag
        } else {
            pl.ranged.ammo.min(mag)
        };
        pl.max_hp = s.max_hp;
        pl.flask_max = s.flask;
        if refill {
            pl.hp = s.max_hp;
            pl.flask = s.flask;
            pl.stamina = s.max_stamina();
        } else {
            pl.hp = pl.hp.min(s.max_hp);
            pl.flask = pl.flask.min(s.flask);
            pl.stamina = pl.stamina.min(s.max_stamina());
        }
    }

    pub fn spawn(&mut self, kind: Kind, pos: Vec3) -> usize {
        self.enemies.push(Enemy::new(kind, pos));
        let i = self.enemies.len() - 1;
        // 마른 우물지기(0390 7절): 선 자리 곁에 우물.
        if crate::species::def(kind).behavior == crate::species::Behavior::Wellkeeper {
            self.dig_well(pos);
        }
        // 다시 맺힌 매듭(0388 7절): 빈 자리 바로 뒤에 둘레의 매듭 셋(빈 자리가 잠들면 같이 잠든다 — `tick_knot`).
        if crate::species::def(kind).behavior == crate::species::Behavior::Knot {
            for k in 0..crate::tuning::KNOT_STRANDS as u8 {
                self.enemies.push(Enemy::strand_of(k, pos, false));
            }
        }
        // 놓지 못한 실(0392 5절): 곧은 뿌리 바로 뒤에 둘레의 마디 넷 — 이 판에 이미 펴진 마디는 펴진 채(`tick_hold`가 맞춘다).
        if crate::species::def(kind).behavior == crate::species::Behavior::Holdfast {
            for k in 0..crate::tuning::HOLD_KNOTS as u8 {
                let open = self.holdfast.open[k as usize];
                let mut knot = Enemy::grip_knot_of(k, pos, open, false);
                // 기억을 이긴 마디는 한 칸 풀린 채 선다(0392 9절 8).
                if self.holdfast.loose[k as usize] {
                    knot.start_loose();
                }
                self.enemies.push(knot);
            }
        }
        i
    }

    /// 잡몹(뿌리의 잔재) — 개발 시나리오·시험용.
    #[cfg(any(test, feature = "dev"))]
    pub fn spawn_mob(&mut self, pos: Vec3) {
        self.spawn(Kind::Husk, pos);
    }

    /// 보스(문지기) — 개발 시나리오·시험용.
    #[cfg(any(test, feature = "dev"))]
    pub fn spawn_boss(&mut self, pos: Vec3) {
        self.spawn(Kind::Warden, pos);
    }

    /// 점 `p` 자리의 땅 높이(땅이 없는 개발 아레나는 0) — 그림 쪽(이펙트·바닥 표시)이 묻는다.
    pub fn ground_y(&self, p: Vec3) -> f32 {
        self.ground.as_ref().map_or(0.0, |g| g.height(p))
    }

    pub fn lock_target(&self) -> Option<Vec3> {
        self.lock
            .and_then(|i| self.enemies.get(i))
            .filter(|e| e.alive())
            .map(|e| e.pos)
    }

    /// 땅 돌리기 준비 0..1(1 = 쓸 수 있음). 락온 중엔 0 — 숄더뷰에서는 돌리지 않는다(0012).
    pub fn turn_ready(&self, t: &Tuning) -> f32 {
        if self.lock_target().is_some() {
            return 0.0;
        }
        let cd = t[P::TurnCooldown];
        if cd <= 0.0 {
            1.0
        } else {
            1.0 - (self.player.turn_cd / cd).clamp(0.0, 1.0)
        }
    }

    /// 곧은 길(창의 찌르기 · 0272 2단계)이 `from`(발)에서 `dir`(수평) 쪽으로 닿는 거리: `max`까지 가되 벽 상자 · 걸을 수 없는 칸 ·
    /// 발보다 걸음(`GROUND_STEP`) 넘게 높은 칸에서 멈춘다 — 벽 너머 · 단 위의 적은 꿰뚫지 않는다. 낮은 칸은 막지 않는다(층이 다른
    /// 적은 `HIT_DY`가 거른다).
    pub fn lane_reach(&self, from: Vec3, dir: Vec3, max: f32) -> f32 {
        let dir = vec3(dir.x, 0.0, dir.z).normalize_or_zero();
        if dir == Vec3::ZERO {
            return max;
        }
        let eye = from + Vec3::Y * 1.0;
        let mut len = max;
        for o in &self.obstacles {
            if let Some(d) = o.ray(eye, dir) {
                len = len.min(d);
            }
        }
        if let Some(g) = &self.ground {
            const STEP: f32 = 0.1;
            let mut k = STEP;
            while k < len {
                let q = from + dir * k;
                let wall = match g.cell_of(q) {
                    None => true,
                    Some((x, z)) => g
                        .height_in(x, z, q)
                        .is_none_or(|h| h > from.y + GROUND_STEP),
                };
                if wall {
                    len = (k - STEP).max(0.0);
                    break;
                }
                k += STEP;
            }
        }
        len
    }

    /// 내달리는 강타(창 — 길 모양의 강타, 0272 2단계)가 다음 걸음에 벼랑 · 턱 아래로 떨어지려 하나: 그 앞의 땅이 발보다 걸음 넘게
    /// 낮으면 참 — 걸음을 멈춘다(벽은 부딪힘이 막는다). 다른 무기의 내딛기는 그대로다.
    pub fn lunge_stops(&self, dir: Vec3, ahead: f32) -> bool {
        let Some(g) = &self.ground else {
            return false;
        };
        let p = self.player.pos;
        let q = p + vec3(dir.x, 0.0, dir.z).normalize_or_zero() * (PLAYER_RADIUS + ahead);
        match g.cell_of(q) {
            None => true,
            Some((x, z)) => g.height_in(x, z, q).is_some_and(|h| h < p.y - GROUND_STEP),
        }
    }

    /// 내려찍기(0027): 내려앉은 자리 둘레 `plunge.range m` 안의 적을 친다 — 드러난 적이면 치명타도.
    fn plunge(&mut self, t: &Tuning, ev: &mut Vec<Event>) {
        let p = self.player.pos;
        self.player.swings += 1;
        let swing = self.player.swings;
        let mut hit = false;
        let knack = self.knack();
        for en in &mut self.enemies {
            if !en.active() || (en.pos.y - p.y).abs() > HIT_DY {
                continue;
            }
            let d = vec3(en.pos.x - p.x, 0.0, en.pos.z - p.z);
            if d.length() - en.radius > t[P::PlungeRange] {
                continue;
            }
            let crit = en.exposed > 0.0;
            en.hp -= wound(
                en,
                self.stats.hit(t[P::PlungeDamage] as i32),
                crit,
                self.stats.opened_dmg,
                knack,
                t,
                ev,
            );
            en.exposed = 0.0;
            en.hit_by = swing;
            add_poise(en, 2.0 * self.stats.poise, None, t, ev);
            en.struck();
            en.knock = d.normalize_or_zero() * t[P::Knockback] * if en.boss { 0.25 } else { 1.2 };
            if en.hp <= 0 {
                en.state = EState::Dead;
                self.kills += 1;
                ev.push(Event::EnemyDown { at: en.pos });
            }
            let at = en.pos + Vec3::Y * en.height * 0.6;
            ev.push(if crit {
                Event::Crit { at }
            } else {
                Event::Hit { at }
            });
            hit = true;
        }
        ev.push(Event::Plunge { at: p });
        if hit {
            // 맞힌 내려찍기도 휘두르기 한 번(게이지 — `skill_books`).
            self.player.connected = swing;
            self.hitstop = self.hitstop.max(t[P::Hitstop] * 1.5);
        }
    }

    /// 패링 창이 열려 있나(0025).
    /// 패링 창이 열려 있나: 패링 동작의 창 안이거나, 막 튕긴 뒤 이어 패링 시간 안(0081).
    pub fn parry_open(&self, t: &Tuning) -> bool {
        let pl = &self.player;
        matches!(pl.state, PState::Parry { t: e } if e < t[P::ParryWindow])
            || pl.parry.chain_left > 0.0
            || (pl.parry.release_guard > 0.0
                && matches!(pl.state, PState::Heavy { .. } | PState::Cast { .. }))
    }

    #[cfg(test)]
    pub fn basis(&self) -> Basis {
        match self.lock_target() {
            Some(p) => Basis::Lock(p),
            None => Basis::Quarter { yaw: 0.0 },
        }
    }

    /// 이 틱의 랩 값: 장신구·성장이 휜 것(`Stats::tune`) + 몰아치기(0158 G2) 동안의 평타 빠르기(공격 속도 장신구와 같은 길 —
    /// 평타의 선딜·활성·후딜을 `FLURRY.speed`로 나눈다).
    pub fn tuned(&self, t: &Tuning) -> Tuning {
        let mut o = self.stats.tune(t);
        // 맺음(0214)의 값: 벼린 손은 패링 창이 좁고, 뿌리내린 몸은 회피가 짧다.
        use crate::progression::{key, Key};
        if self.tree.keyed(Key::Edge) {
            o.bend(P::ParryWindow, o[P::ParryWindow] * key::EDGE_WINDOW);
        }
        if self.tree.keyed(Key::Rooted) {
            o.bend(P::DodgeDist, o[P::DodgeDist] * key::ROOTED_DODGE);
        }
        let rate = self.swing_rate();
        if rate != 1.0 {
            for p in [P::AttackStartup, P::AttackActive, P::AttackRecovery] {
                o.bend(p, o[p] / rate);
            }
        }
        o
    }

    /// 평타의 빠르기 배(아니면 1): 몰아치기(0158 G2) × 이 휘두르기에 얹힌 분노(0274 ④ 대검 — `latch_fury`). 렌더가 평타 동작을
    /// 같은 배로 돌린다.
    pub fn swing_rate(&self) -> f32 {
        let flurry = if self.player.skill.flurry_left > 0.0 {
            skills::FLURRY.speed
        } else {
            1.0
        };
        flurry * (1.0 + self.player.class.fury.boost)
    }

    /// 분노(0274 ④ — 대검의 주특성 `Art::fury`) 0..1: 둘레 `FURY_RADIUS` m의 깨어 있는 적 수 ÷ `FURY_CROWD` + 잃은 체력의 몫, 1에서
    /// 멈춘다. 남김없이 휘두르는 손(빈 손의 결 — `Bare::Reckless`)은 곱절로 찬다. 분노가 없는 종류는 0.
    pub fn fury(&self) -> f32 {
        let pl = &self.player;
        if pl.weapon.art().fury() <= 1.0 {
            return 0.0;
        }
        let p = pl.pos;
        let crowd = self
            .enemies
            .iter()
            .filter(|en| {
                en.active()
                    && !en.harmless()
                    && (en.pos.y - p.y).abs() <= HIT_DY
                    && vec3(en.pos.x - p.x, 0.0, en.pos.z - p.z).length() - en.radius
                        <= weapons::FURY_RADIUS
            })
            .count() as f32;
        let wound = 1.0 - pl.hp.max(0) as f32 / pl.max_hp.max(1) as f32;
        let rate = if self.bare() == Some(weapons::Bare::Reckless) {
            weapons::BARE_FURY_RATE
        } else {
            1.0
        };
        ((crowd / weapons::FURY_CROWD + wound) * rate).clamp(0.0, 1.0)
    }

    /// 분노를 이 휘두르기의 빠르기에 얹는다(틱 들머리 — `step`): 평타가 아닌 동안과 막 시작한 평타(시각 0)에서만 다시 재고, 휘두르는
    /// 동안은 그대로 둔다(동작 시계 · 판정 · 캔슬 시점이 한 휘두르기 안에서 흔들리지 않게).
    fn latch_fury(&mut self) {
        if matches!(self.player.state, PState::Attack { t, .. } if t > 0.0) {
            return;
        }
        let k = self.player.weapon.art().fury() - 1.0;
        // 흐름(0286 몽크)도 같은 걸쇠로 — 종류마다 주특성은 하나라 둘이 겹치지 않는다.
        let f = self.player.weapon.art().flow() - 1.0;
        self.player.class.fury.boost = if k > 0.0 {
            k * self.fury()
        } else if f > 0.0 {
            f * self.flow()
        } else {
            0.0
        };
    }

    /// 흐름(0286 — 몽크의 주특성 `Art::flow`) 0..1. 흐름이 없는 종류는 0.
    pub fn flow(&self) -> f32 {
        if self.player.weapon.art().flow() <= 1.0 {
            return 0.0;
        }
        self.player.class.flow.level
    }

    /// 흐름이 찬다(0286): 손의 타가 닿은 휘두르기마다 한 번(`apply_strike`) — 흐름이 없는 종류는 아무것도 하지 않는다.
    pub(crate) fn flow_gain(&mut self, amount: f32) {
        if self.player.weapon.art().flow() <= 1.0 {
            return;
        }
        let f = &mut self.player.class.flow;
        f.level = (f.level + amount).min(1.0);
        f.idle = 0.0;
    }

    /// 흐름이 끊긴다(0286): 방랑자가 맞았다(`wanderer_takes_hit` — 피해를 받은 타만).
    pub(crate) fn flow_break(&mut self) {
        self.player.class.flow = Flow::default();
    }

    /// 분노가 가득 찬 순간을 알린다(0277): 아래에서 1로 넘어선 틱에 `Event::FuryFull` 한 번 — `weapons::FURY_REARM` 밑으로 내려가야 다시
    /// 울린다(둘레의 적이 끈 가장자리를 드나들어도 되풀이되지 않게). 분노가 없는 종류는 늘 0이라 조용하다.
    fn watch_fury(&mut self, ev: &mut Vec<Event>) {
        let f = self.fury();
        let at = self.player.pos;
        let fury = &mut self.player.class.fury;
        if f >= 1.0 && !fury.full {
            fury.full = true;
            ev.push(Event::FuryFull { at });
        } else if f < weapons::FURY_REARM {
            fury.full = false;
        }
    }

    /// 평타 `hit` 다음에 이을 타(마지막이면 None): 무기 표 그대로 — 남김없이 휘두르는 대검(빈 손의 결 `Bare::Reckless`)은 분노가 가득
    /// 차 있으면 끝 타 뒤에 둘째 타로 되돌아 이어진다(평타가 끝나지 않는다).
    pub fn next_hit(&self, hit: u8) -> Option<u8> {
        let wpn = self.player.weapon.def();
        wpn.after(hit).or_else(|| {
            (self.bare() == Some(weapons::Bare::Reckless)
                && hit != weapons::DASH
                && wpn.combo.len() > 1
                && self.fury() >= 1.0)
                .then_some(1)
        })
    }

    /// 휘두르는 동안 덜 휘청이는 종류가 휘두르는 동안이면 그 (휘청, 밀림)의 배(0274 ④ 대검 — 종류 표의 `Quirks::steady_swing`):
    /// 평타 · 모으기 · 강공격.
    pub fn steady_swing(&self) -> Option<(f32, f32)> {
        self.player
            .weapon
            .class()
            .and_then(|c| c.def().quirks.steady_swing)
            .filter(|_| {
                matches!(
                    self.player.state,
                    PState::Attack { .. } | PState::Charging { .. } | PState::Heavy { .. }
                )
            })
    }

    /// 한 틱. 히트스톱 중엔 로직 시계만 멈춘다.
    pub fn step(&mut self, a: &Actions, t: &Tuning) -> Vec<Event> {
        // 분노(0274 ④): 이 휘두르기의 빠르기를 먼저 정한다 — 휜 랩 값이 읽는다.
        self.latch_fury();
        // 장신구·성장이 휜 랩 값(0064 M3) — 이 틱의 로직은 이것만 읽는다.
        let tuned = self.tuned(t);
        let t = &tuned;
        let mut ev = Vec::new();
        self.watch_fury(&mut ev);
        let dt = TICK_DT;
        self.attack_down = a.attack_held;
        if let Some((_, left)) = &mut self.spill_at {
            *left -= dt;
        }
        if self.hitstop > 0.0 {
            self.hitstop -= dt;
            self.held = Actions {
                move_dir: a.move_dir,
                attack: self.held.attack | a.attack,
                dodge: self.held.dodge | a.dodge,
                parry: self.held.parry | a.parry,
                jump: self.held.jump | a.jump,
                cast: self.held.cast | a.cast,
                lock: self.held.lock | a.lock,
                turn_right: self.held.turn_right | a.turn_right,
                turn_left: self.held.turn_left | a.turn_left,
                switch: if self.held.switch != 0 {
                    self.held.switch
                } else {
                    a.switch
                },
                skill1: self.held.skill1 | a.skill1,
                skill2: self.held.skill2 | a.skill2,
                ult: self.held.ult | a.ult,
                // 바꾸기(0272 1b): 맞힌 순간의 멈춤 동안 누른 바꾸기가 교체 공격의 손이다 — 버리지 않는다.
                swap: self.held.swap | a.swap,
                ..Actions::default()
            };
            // 보간이 미끄러지지 않게 prev를 지금으로.
            self.player.prev = self.player.pos;
            for e in &mut self.enemies {
                e.prev = e.pos;
            }
            return ev;
        }
        let held = std::mem::take(&mut self.held);
        let merged = Actions {
            attack: a.attack | held.attack,
            dodge: a.dodge | held.dodge,
            parry: a.parry | held.parry,
            jump: a.jump | held.jump,
            cast: a.cast | held.cast,
            lock: a.lock | held.lock,
            turn_right: a.turn_right | held.turn_right,
            turn_left: a.turn_left | held.turn_left,
            switch: if a.switch != 0 { a.switch } else { held.switch },
            skill1: a.skill1 | held.skill1,
            skill2: a.skill2 | held.skill2,
            ult: a.ult | held.ult,
            swap: a.swap | held.swap,
            ..*a
        };
        // 놓지 못한 실의 마지막 가닥(0392 12절 3): 넷째 마디가 펴진 때부터 공격 버튼은 타를 내지 않고, 쥐인 동안은 아무 동작도
        // 나가지 않는다 — 쥐기 · 떼기는 위의 `attack_down`이 읽는다.
        let merged = self.hold_mask(&merged).unwrap_or(merged);
        let idle = matches!(self.player.state, PState::Idle);
        // 점프 버튼이 상호작용도 한다(0048): 쉼터 곁이고 안전하면 쉬기, 아니면 점프.
        // 스테이지가 없는 마당의 수문(0390 — 개발 시험장)은 월드가 손잡이를 스스로 본다.
        let post = self
            .sluices
            .near(self.player.pos)
            .filter(|_| self.sluices.alone);
        if self.sluices.alone {
            self.interact_here = post.is_some();
        }
        let via_jump = merged.jump && self.interact_here && idle;
        self.interact = (merged.interact || via_jump) && idle;
        if let (true, Some(i)) = (self.interact, post) {
            self.pull_sluice(i);
        }
        let merged = Actions {
            jump: merged.jump && !via_jump,
            ..merged
        };
        // 무기의 버튼 길(0213 → 0223): 월드의 `attack` = 콤보·수류탄, `cast` = 마법·사격. 평타 버튼(RB)이 어느 쪽인지는 앱이
        // 넘기기 전에 맞바꾼다(`input::weapon_buttons`). 주/부무기 바꾸기는 따로 붙인 버튼(`weapon_swap`, 0261).
        self.weapon_swap(&merged, t, dt, &mut ev);
        let a = &merged;
        self.time += dt;
        self.player.prev = self.player.pos;
        for e in &mut self.enemies {
            e.prev = e.pos;
        }
        self.notes.skill_hit = false;
        self.skill_kill_left = (self.skill_kill_left - dt).max(0.0);
        self.tick_lock(a, t, &mut ev);
        self.tick_player(a, t, dt);
        self.tick_skill_fields(t, dt);
        self.tick_ails(t, dt);
        ev.append(&mut self.skill_ev);
        self.apply_strike(t, &mut ev);
        self.tick_bolts(t, dt, &mut ev);
        self.apply_turn(t, &mut ev);
        self.tick_rats();
        self.tick_spiders(dt);
        self.tick_enemies(t, dt, &mut ev);
        self.tick_carts(t, dt, &mut ev);
        self.tick_vents(t, dt, &mut ev);
        self.tick_grasp(dt, &mut ev);
        self.tick_roots(t, dt, &mut ev);
        self.tick_hold(t, dt, &mut ev);
        self.tick_seam(t, dt, &mut ev);
        self.tick_sluices(dt, &mut ev);
        self.collide(t, &mut ev);
        self.tick_knot(t, dt, &mut ev);
        self.cleanup(&mut ev);
        self.tick_embers(t, dt, &mut ev);
        self.skill_books(t, &mut ev);
        self.tick_wade(&mut ev);
        ev
    }

    /// 잔불(0064 M1): 막 쓰러진 적은 제 값을 흩고, 바닥의 조각은 튀고·끌리고·주워진다.
    /// 이 틱에 막 쓰러진 적의 번호(0291 — 스테이지가 잡몹의 떨굼을 센다). 다음 틱에 비워진다.
    pub fn fallen(&self) -> &[usize] {
        &self.fallen
    }

    /// 갈라지는 엘리트(0341)가 쓰러진 자리: 바라보던 쪽의 양옆 `SPLIT_GAP`에 작은 것 둘(`Enemy::brood_of`) — 그 자리가 벽 · 턱
    /// 너머면 쓰러진 자리에 그대로 선다(겹친 몸은 `collide`가 민다). 적의 번호는 뒤에 붙어 앞의 번호가 그대로다.
    fn split(&mut self, i: usize, ev: &mut Vec<Event>) {
        use crate::tuning::SPLIT_GAP;
        let Some(parent) = self.enemies.get(i) else {
            return;
        };
        let at = parent.pos;
        let f = parent.facing_dir();
        let side = vec3(f.z, 0.0, -f.x);
        let kids: Vec<Enemy> = [side, -side]
            .into_iter()
            .map(|d| {
                let spot = at + d * SPLIT_GAP;
                let open = self
                    .nav
                    .as_ref()
                    .is_none_or(|n| n.clear(at, spot, parent.radius));
                Enemy::brood_of(parent, if open { spot } else { at }, d)
            })
            .collect();
        self.enemies.extend(kids);
        ev.push(Event::Split { at });
    }

    fn tick_embers(&mut self, t: &Tuning, dt: f32, ev: &mut Vec<Event>) {
        // 이 틱에 막 쓰러진 적(0274 ⑥ — `after_deaths`가 그 자리의 표를 읽는다).
        self.fallen.clear();
        // 갈라지는 엘리트(0341): 이 틱에 쓰러진 것의 번호 — 돌고 난 뒤 그 자리에 작은 것 둘을 세운다.
        let mut splits: Vec<usize> = Vec::new();
        for (i, en) in self.enemies.iter_mut().enumerate() {
            if !en.alive() && !en.dropped {
                en.dropped = true;
                // 모으는 것(0388 6절)이 되세울 수 있는 때를 재는 시계.
                en.fell = Some(self.time);
                self.fallen.push(i);
                let seed = (self.time * 1000.0) as u32 ^ (i as u32).wrapping_mul(2654435761);
                // 값은 `Enemy::ember_worth` 한 곳(벌이를 재는 시험 `stage::economy`가 같은 식을 쓴다).
                let value = en.ember_worth(self.stats.ember);
                // 남는 엘리트(0112): 쓰러진 자리에 고리가 남는다.
                if en.has(Affix::Lingering) {
                    self.lingers.push(Linger {
                        pos: en.pos,
                        t: 0.0,
                    });
                }
                if en.has(Affix::Splitting) {
                    splits.push(i);
                }
                // 등잔 진 잔재(0344): 등잔이 깨져 그 자리에 잔불 웅덩이가 번진다.
                if en.kind == Kind::Lampbearer {
                    self.pools.push(Pool {
                        pos: en.pos,
                        t: 0.0,
                    });
                    ev.push(Event::LampBreak {
                        at: en.pos,
                        radius: LAMP_POOL_RADIUS,
                    });
                }
                self.drops
                    .extend(crate::ember::scatter(en.pos, value, seed));
                // 굶주린 뿌리: 쓰러질 때마다 스태미나.
                if self.stats.kill_stamina > 0.0 {
                    let pl = &mut self.player;
                    pl.stamina = (pl.stamina + self.stats.kill_stamina).min(t[P::StaminaMax]);
                }
                // 거두는 손(0274 ⑤ — 낫을 멘 보조특성): 쓰러질 때마다 체력(받는 피해는 그대로 — 되찾을 뿐).
                if self.stats.kill_heal > 0 {
                    let pl = &mut self.player;
                    pl.hp = (pl.hp + self.stats.kill_heal).min(pl.max_hp);
                }
            }
        }
        for i in splits {
            self.split(i, ev);
        }
        // 쓰러진 자리에서 일어나는 것(0274 ⑥ — 완드): 죽음의 울림 · 옮는 저주 · 계약의 표.
        self.after_deaths(t, ev);
        let to = self.player.pos + Vec3::Y * 0.9;
        let ground = self.ground.as_ref();
        let mut got = 0;
        self.drops.retain_mut(|e| {
            let g = ground.map_or(0.0, |g| g.height(e.pos));
            if crate::ember::step(e, to, g, dt) {
                got += e.value;
                ev.push(Event::Ember { value: e.value });
                false
            } else {
                true
            }
        });
        if got > 0 {
            self.embers += got;
            self.ember_at = self.time;
        }
    }

    fn tick_lock(&mut self, a: &Actions, t: &Tuning, ev: &mut Vec<Event>) {
        self.lock_cd = (self.lock_cd - TICK_DT).max(0.0);
        self.lock_sight = t[P::LockSwitchSight] >= 0.5;
        // 대상이 쓰러지면 조준 기준(락온 중에는 그 대상 자리) 가까이의 다음 적으로 넘어간다 — 둘레 `LOCK_HANDOFF` 안에
        // 아무도 없으면 풀린다(사장 2026-11-06, 소울류의 "다음 적으로 넘기기"). 사라진 대상은 버튼 없이 풀린다.
        if let Some(i) = self.lock {
            match self.enemies.get(i) {
                // 제자리로 돌아가는 적(0338)도 놓는다 — 맞지 않는 몸을 붙들고 있지 않게(곁에 다른 적이 있으면 그리로).
                // 포자 안개(0346)가 가려도 놓는다 — 방랑자가 안개에 들었거나 대상이 안개에 들었거나.
                // 잠긴 뱀장어(0352)는 새로 잡히지는 않아도 걸어 둔 락온은 그대로다(물결을 따라간다 — 잠길 때마다 풀리면
                // 시점이 오락가락한다).
                Some(e) if e.alive() && !e.retreating() && (self.lock_sees(e) || e.submerged()) => {
                }
                dead => {
                    // 안개가 가린 것(대상은 살아 그 자리에 있다)은 잃은 것이 아니다 — 버튼으로 푼 것처럼 락온한 곳(쿼터뷰 · 자유)으로
                    // 돌아간다(0368 — 옛것은 쿼터뷰에서 걸어 들어가도 숄더뷰로 튀었다).
                    let fogged = dead.is_some_and(|e| e.alive() && !e.retreating());
                    let at = dead.map(|e| e.pos);
                    self.lock = at.and_then(|at| self.handoff_target(at));
                    if self.lock.is_none() {
                        ev.push(if fogged {
                            Event::LockOff
                        } else {
                            Event::LockLost
                        });
                    } else {
                        self.lock_at = self.time;
                    }
                }
            }
        }
        if !a.lock {
            // 대상 바꾸기(0298 → 0338): 락온 중의 `Actions::switch`(오른쪽 스틱 튕김 · 키보드 ←·→ · 휠 · 터치 ◀ ▶) — 십자 ←·→
            // (돌리기 버튼)는 0338부터 넘겨다보기다(카메라만, 월드는 모른다).
            if self.lock.is_some() && a.switch != 0 && self.lock_cd <= 0.0 {
                if let Some(i) = self.switch_target(a.switch > 0) {
                    self.lock = Some(i);
                    self.lock_at = self.time;
                    self.lock_cd = t[P::LockSwitchCd];
                    ev.push(Event::LockOn);
                }
            }
            return;
        }
        if self.lock.is_some() {
            self.lock = None;
            ev.push(Event::LockOff);
            return;
        }
        // 가장 가까운 적(사장 2026-11-19 "락온 할 때 가장 가까운 적을 고르는 게 아닌 것 같아" — 옛 셈은 등 뒤를 락온 거리
        // 하나만큼(18m) 벌해 뒤의 3m 적보다 앞의 15m 적을 골랐다). 점수 = 거리(m) + 바라보는 쪽 덤(등 뒤면 `LOCK_FACE_M`의 두 배)
        // − 보스 우대 `LOCK_BOSS_M`. 낮을수록 좋다.
        let p = self.player.pos;
        let f = self.player.facing_dir();
        let mut best: Option<(f32, usize)> = None;
        for (i, e) in self.enemies.iter().enumerate() {
            // 깨어나는 중인 보스도 잡힌다(0149) — 아니면 그 2초 동안 락온이 범위 안의 다른 적으로 간다.
            if !self.lock_sees(e) {
                continue;
            }
            let d = e.pos - p;
            let dist = d.length();
            if dist > self.range_lock() {
                continue;
            }
            let cos = if dist > 1e-4 { d.dot(f) / dist } else { 1.0 };
            let score = dist + (1.0 - cos) * LOCK_FACE_M - if e.boss { LOCK_BOSS_M } else { 0.0 };
            if best.is_none_or(|(s, _)| score < s) {
                best = Some((score, i));
            }
        }
        if let Some((_, i)) = best {
            self.lock = Some(i);
            self.lock_at = self.time;
            ev.push(Event::LockOn);
        } else if self.fog_hides_lock() {
            ev.push(Event::LockFogged);
        }
    }

    /// 락온이 아무도 못 잡은 까닭이 포자 안개(0346)인가(0371): 닿는 거리 안에 락온에 드는 적이 있는데 방랑자나 그 적이 안개 안이다.
    fn fog_hides_lock(&self) -> bool {
        let p = self.player.pos;
        let range = self.range_lock();
        self.enemies.iter().any(|e| {
            e.lockable() && e.pos.distance(p) <= range && (self.fogged(e.pos) || self.fogged(p))
        })
    }

    /// 대상 바꾸기의 후보(0298): 지금 대상이 아닌 락온할 수 있는 적(`lockable` — 깨어 있거나 깨어나는 보스, 싸우지 않는 생물은
    /// 빼고) 가운데 방랑자에게서 락온 거리 안, 랩 `lock.switch sight`가 켜져 있으면 적의 시야와 같은 셈(`Nav::clear` — 벽 · 턱
    /// 너머는 못 본다, 0113)으로 보이는 것. (번호, 부호 각 δ — 방랑자에서 잰 지금 대상 쪽에서 후보 쪽까지, + = 대상을 보는 눈의
    /// 오른쪽). 높이는 보지 않는다. 지금 대상과 한 줄에 선 적(|δ| < `LOCK_LINE_DEG`)은 더 먼 것이 오른쪽(+), 가까운 것이 왼쪽(−) —
    /// 사장의 "전/후"(앞뒤로 늘어선 적)도 닿게.
    fn switch_choices(&self) -> Vec<(usize, f32)> {
        let Some(cur) = self.lock.and_then(|i| self.enemies.get(i)) else {
            return Vec::new();
        };
        let p = self.player.pos;
        let flat = |q: Vec3| vec3(q.x - p.x, 0.0, q.z - p.z);
        let to_cur = flat(cur.pos);
        let bearing = |d: Vec3| d.x.atan2_d(d.z);
        let (b_cur, d_cur) = (bearing(to_cur), to_cur.length());
        let line = LOCK_LINE_DEG.to_radians();
        let nav = self.nav.as_ref().filter(|_| self.lock_sight);
        let mut v = self
            .enemies
            .iter()
            .enumerate()
            .filter(|&(i, e)| Some(i) != self.lock && self.lock_sees(e))
            .filter(|(_, e)| e.pos.distance(p) <= self.range_lock())
            .filter(|(_, e)| nav.is_none_or(|n| n.clear(p, e.pos, 0.0)))
            .filter_map(|(i, e)| {
                let d = flat(e.pos);
                // 방위(atan2(x, z))는 왼쪽으로 돌수록 커진다 — 오른쪽 + 로 뒤집는다.
                let delta = angle_diff(b_cur, bearing(d));
                if delta.abs() >= line {
                    return Some((i, delta));
                }
                // 한 줄 안에서는 지금 대상에서 거리로 가까운 것이 먼저(각이 작은 것이 먼저이므로 거리 차를 줄의 반 각 안에 눕힌다).
                let farther = d.length() - d_cur;
                let k = farther.abs() / (farther.abs() + 1.0);
                (farther.abs() > 1e-3).then(|| (i, line * 0.5 * k * farther.signum()))
            })
            .collect::<Vec<_>>();
        unroll_ring(&mut v);
        v
    }

    /// 십자 →(`right`)이면 지금 대상의 오른쪽에서 가장 가까운 각의 후보, ←이면 왼쪽에서(0298). 그 쪽에 없으면 없음 — 반대편으로
    /// 돌아 넘어가지 않는다(화면 밖 적으로 카메라가 휙 도는 것이 다른 게임에서 가장 흔한 불만이다). 거리 · 보스 우대는 섞지 않는다
    /// (누른 사람이 정한 쪽이 먼저 — 보스 우대는 처음 걸 때만).
    fn switch_target(&self, right: bool) -> Option<usize> {
        let side = if right { 1.0 } else { -1.0 };
        self.switch_choices()
            .into_iter()
            .map(|(i, d)| (i, d * side))
            .filter(|(_, d)| *d > 0.0)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }

    /// 락온 중이고 바꿀 대상이 하나라도 있나(0298 — 터치의 ◀ ▶ 버튼 · 상황 힌트가 읽는다).
    pub fn can_switch_lock(&self) -> bool {
        !self.switch_choices().is_empty()
    }

    /// 쓰러진 락온 대상 자리 `at`에서 가장 가까운 깨어 있는 적(둘레 `LOCK_HANDOFF` 안, 플레이어에게서 락온 거리 안).
    fn handoff_target(&self, at: Vec3) -> Option<usize> {
        let p = self.player.pos;
        self.enemies
            .iter()
            .enumerate()
            .filter(|(_, e)| self.lock_sees(e) && e.pos.distance(p) <= self.range_lock())
            .map(|(i, e)| (vec3(e.pos.x - at.x, 0.0, e.pos.z - at.z).length(), i))
            .filter(|(d, _)| *d <= LOCK_HANDOFF)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, i)| i)
    }

    fn range_lock(&self) -> f32 {
        // 틱 안에서 Tuning을 들고 다니지 않으려고 여기만 상수로 읽는다 — 랩 값은 step()에서 받은 t.
        self.lock_range
    }
}

impl World {
    /// 둘레 피해(수류탄·여진): 반지름 안의 깨어 있는 적(높이 차 `HIT_DY` 안)에게 피해·자세 피해·바깥으로 밀기.
    #[allow(clippy::too_many_arguments)]
    fn burst(
        &mut self,
        at: Vec3,
        radius: f32,
        damage: i32,
        poise: f32,
        dose: crate::status::Dose,
        t: &Tuning,
        ev: &mut Vec<Event>,
    ) {
        let knack = self.knack();
        for en in &mut self.enemies {
            if !en.active() || (en.pos.y - at.y).abs() > HIT_DY + 0.3 {
                continue;
            }
            let d = vec3(en.pos.x - at.x, 0.0, en.pos.z - at.z);
            if d.length() - en.radius > radius {
                continue;
            }
            let crit = en.exposed > 0.0;
            en.hp -= wound(
                en,
                self.stats.hit(damage),
                crit,
                self.stats.opened_dmg,
                knack,
                t,
                ev,
            );
            en.exposed = 0.0;
            en.struck();
            en.knock = d.normalize_or_zero() * t[P::Knockback] * if en.boss { 0.2 } else { 1.4 };
            let hit_at = en.pos + Vec3::Y * en.height * 0.6;
            ev.push(if crit {
                Event::Crit { at: hit_at }
            } else {
                Event::Hit { at: hit_at }
            });
            add_poise(en, poise * self.stats.poise, None, t, ev);
            // 뿌리 씨앗(0231): 터진 둘레를 묶는다 — 걸리는 법은 하나(`afflict`, 0223 V2).
            afflict(en, dose, ev);
            if en.hp <= 0 {
                en.state = EState::Dead;
                self.kills += 1;
                ev.push(Event::EnemyDown { at: en.pos });
            }
        }
        self.hitstop = self.hitstop.max(t[P::Hitstop]);
    }

    /// 등딱지에 튕겼다(0120): 콤보·받아 둔 누름을 끊고 짧게 뒤로 튄다. 소리·불똥은 앱이 `Event::Deflect`로.
    /// 공격을 쥐고 있으면(강타를 모으려는 평타) 튀지 않는다 — 강타가 등딱지를 뚫는 길이라 첫 평타의 튕김이 모으기를 끊으면 안 된다.
    fn recoil(&mut self, at: Vec3, ev: &mut Vec<Event>) {
        ev.push(Event::Deflect { at });
        if self.attack_down {
            return;
        }
        let pl = &mut self.player;
        let back = vec3(pl.pos.x - at.x, 0.0, pl.pos.z - at.z).normalize_or_zero();
        pl.vel = back * crate::tuning::RECOIL_PUSH;
        pl.state = PState::Recoil { t: 0.0 };
        pl.pending = None;
    }

    /// 맞힌 스윙 뒤의 나무 칸(0107): 되돌려 치기(반격이 둘레도 휘청) · 길을 여는 발(대시 공격이 맞힌 적을 지나쳐 등 뒤에).
    fn strike_cells(
        &mut self,
        t: &Tuning,
        s: &Strike,
        first: Option<(Vec3, f32, Vec3)>,
        ev: &mut Vec<Event>,
    ) {
        let _ = (t, ev);
        if s.swing == self.player.parry.riposte_swing && self.tree.has(Cell::TurnItBack) {
            let p = self.player.pos;
            for en in &mut self.enemies {
                let d = vec3(en.pos.x - p.x, 0.0, en.pos.z - p.z);
                if en.active()
                    && en.hit_by != s.swing
                    && d.length() - en.radius <= cell::TURN_BACK_RADIUS
                {
                    en.state = EState::Stagger {
                        t: 0.0,
                        dur: cell::TURN_BACK_STAGGER,
                    };
                    en.sway = d.normalize_or_zero() * 0.6;
                    en.sway_t = 0.0;
                }
            }
        }
        if s.dash && self.tree.has(Cell::PathOpeningStep) {
            if let Some((at, r, dir)) = first {
                let to = at + dir * (r + PLAYER_RADIUS + 0.2);
                self.player.pos = vec3(to.x, self.player.pos.y, to.z);
                self.player.vel = Vec3::ZERO;
            }
        }
    }

    /// 착지의 순간(0107): 내려찍기의 늦은 바깥 고리 — 처음 고리 밖, `LANDING_RANGE`배 안의 적만.
    fn outer_ring(&mut self, t: &Tuning, ev: &mut Vec<Event>) {
        let p = self.player.pos;
        let (inner, outer) = (t[P::PlungeRange], t[P::PlungeRange] * cell::LANDING_RANGE);
        let knack = self.knack();
        for en in &mut self.enemies {
            if !en.active() || (en.pos.y - p.y).abs() > HIT_DY {
                continue;
            }
            let d = vec3(en.pos.x - p.x, 0.0, en.pos.z - p.z).length() - en.radius;
            if d <= inner || d > outer {
                continue;
            }
            en.hp -= wound(
                en,
                self.stats.hit(t[P::PlungeDamage] as i32),
                false,
                self.stats.opened_dmg,
                knack,
                t,
                ev,
            );
            add_poise(en, 2.0 * self.stats.poise, None, t, ev);
            en.struck();
            if en.hp <= 0 {
                en.state = EState::Dead;
                self.kills += 1;
                ev.push(Event::EnemyDown { at: en.pos });
            }
            ev.push(Event::Hit {
                at: en.pos + Vec3::Y * en.height * 0.6,
            });
        }
        ev.push(Event::Plunge { at: p });
    }

    /// 땅 돌리기(0012). 누른 틱에 `Event::Turn`(카메라가 돈다), 그리고 카메라가 90°에 닿아 **멈추는 순간** 쏟는다:
    /// 돌던 쟁반이 급정거하면 위의 물건은 관성으로 돌던 쪽으로 계속 간다(버스가 서면 몸이 앞으로 쏠리듯 — 사장 "시작할 때가 아니라
    /// 멈출 때 흔들리는 것"). 축(주인공)에서 멀수록 많이 미끄러진다(속도 = 각속도 × 거리), 바깥 몫(`spill.outward share`)을 섞어
    /// "쏟아지게". 범위 안의 적은 모두 휘청 — 가까운 적은 덜 밀려 바로 칠 수 있고, 먼 적은 멀리 밀려 벽에 부딪힐 수 있다. 보스는 무거워서 덜.
    fn apply_turn(&mut self, t: &Tuning, ev: &mut Vec<Event>) {
        if let Some((quarters, cw)) = self.notes.turn.take() {
            ev.push(Event::Turn { quarters });
            // 도는 동안 적은 그대로 움직인다(0029: 예전엔 범위 안의 적을 실어 붙잡았다 — 1초 가까이 묶는 CC였다).
            self.spill_at = Some((cw, crate::tuning::turn_land_secs_q(t, quarters)));
            // 시작 휘청(0085): 화면이 돌기 시작하는 순간 범위 안의 적이 짧게 휘청인다(예고가 끊긴다) — 땅이 비틀리는 첫 흔들림.
            // 몸은 도는 쪽(둘레 방향)으로 젖힌다. 0029처럼 묶어 두지는 않는다(짧은 휘청 하나).
            let p = self.player.pos;
            for en in &mut self.enemies {
                if !en.active() {
                    continue;
                }
                let d = vec3(en.pos.x - p.x, 0.0, en.pos.z - p.z);
                if d.length() > t[P::SpillRange] {
                    continue;
                }
                let mass = if en.boss { t[P::SpillBossMass] } else { 1.0 };
                let dur = t[P::TurnStartStagger] / mass.max(1.0);
                if dur <= 0.0 {
                    continue;
                }
                en.state = EState::Stagger { t: 0.0, dur };
                en.sway = spill_dir(d, cw, 0.0) * 0.5;
                en.sway_t = 0.0;
            }
        }
        let Some((cw, left)) = self.spill_at else {
            return;
        };
        if left > 1e-6 {
            return;
        }
        self.spill_at = None;
        self.player.since_spill = 0.0;
        // 멈추는 순간 세상이 한 박자 멈춘다(카메라의 "탁"과 같은 틱 — KB special-move-impact "시간").
        self.hitstop = self.hitstop.max(t[P::Hitstop]);
        let p = self.player.pos;
        let tilt = self.tree.has(Cell::TiltingGround);
        for en in &mut self.enemies {
            if !en.active() {
                continue;
            }
            let d = vec3(en.pos.x - p.x, 0.0, en.pos.z - p.z);
            let r = d.length();
            if r > t[P::SpillRange] {
                continue;
            }
            let mass = if en.boss { t[P::SpillBossMass] } else { 1.0 };
            let slide = (r * t[P::SpillPerM]).min(t[P::SpillMax]) / mass;
            if r > 1e-3 {
                let dir = spill_dir(d, cw, t[P::SpillOut]);
                en.knock = dir * slide * KNOCK_DECAY;
                // 기우는 땅(0107): 바깥으로 1m 더 — 둘러싼 대형이 흩어진다.
                if tilt {
                    en.knock += d / r * cell::TILT_PUSH * KNOCK_DECAY;
                }
                en.spilling = slide > 0.05;
                // 몸짓 세기: 많이 미끄러질수록 크게, 가까운 적·보스도 보일 만큼은(0.35).
                let max = t[P::SpillMax].max(1e-3);
                en.sway = dir * (slide / max).clamp(0.35, 1.0);
                en.sway_t = 0.0;
            }
            let dur = if en.boss {
                t[P::SpillBossStagger]
            } else {
                t[P::SpillStagger]
            };
            en.state = if dur > 0.0 {
                EState::Stagger { t: 0.0, dur }
            } else {
                EState::Chase
            };
        }
    }

    /// 버팀(0158 G2)으로 버티는 중인가 — 스킬 틱이 이번 틱에 적어 둔 것(상태가 스킬일 때만).
    pub fn bracing(&self) -> bool {
        self.player.skill.brace > 0 && matches!(self.player.state, PState::Skill { .. })
    }

    /// 겹침 풀기(적끼리·플레이어와), 기둥·아레나 경계. 쏟아지던 적이 벽에 막히면 벽 쿵(피해 + 휘청 연장, 0012).
    fn collide(&mut self, t: &Tuning, ev: &mut Vec<Event>) {
        let n = self.enemies.len();
        for i in 0..n {
            for j in (i + 1)..n {
                if !self.enemies[i].alive() || !self.enemies[j].alive() {
                    continue;
                }
                // 물 밑의 뱀장어(0352)는 몸이 걸리지 않는다(아래의 방랑자도).
                // 줄에 매달린 줄 매달이(0384)도 — 천장에 있거나 줄을 타고 내려와 있다. 땅속에 든 뿌리 손(0386)도.
                if self.enemies[i].sunk()
                    || self.enemies[j].sunk()
                    || self.enemies[i].rope
                    || self.enemies[j].rope
                    || self.enemies[i].buried()
                    || self.enemies[j].buried()
                    || self.enemies[i].aloft()
                    || self.enemies[j].aloft()
                {
                    continue;
                }
                let d = self.enemies[j].pos - self.enemies[i].pos;
                let d = vec3(d.x, 0.0, d.z);
                let min = self.enemies[i].radius + self.enemies[j].radius;
                let len = d.length();
                if len < min && len > 1e-4 {
                    // 바닥에 박힌 뿌리 손 · 쥔 것(0386)은 밀리지 않는다 — 곁의 몸이 다 비킨다.
                    let (a, b) = match (self.enemies[i].fixed(), self.enemies[j].fixed()) {
                        (false, false) => (0.5, 0.5),
                        (true, false) => (0.0, 1.0),
                        (false, true) => (1.0, 0.0),
                        (true, true) => (0.0, 0.0),
                    };
                    let push = d / len * (min - len);
                    self.enemies[i].pos -= push * a;
                    self.enemies[j].pos += push * b;
                }
            }
            // 회피 중에는 적을 뚫고 지나간다(0020: 떼 사이에 끼어 죽지 않게). 끝났을 때 겹쳐 있으면 다음 틱에 밀려 나온다.
            // 가로지르기(0151)·꿰뚫기(0272 2단계)도 길 위의 적을 뚫고 간다.
            // 창의 내달려 꿰뚫기(0272 2단계 — 길 모양 강타)도 내달리는 동안.
            let lunging = matches!(self.player.state, PState::Heavy { .. })
                && self
                    .player
                    .weapon
                    .def()
                    .heavy
                    .is_some_and(|h| h.shape.lane_half().is_some());
            let passing = lunging
                || matches!(
                    self.player.state,
                    PState::Dodge { .. }
                        | PState::Skill {
                            id: skills::Id::Cut | skills::Id::Skewer,
                            ..
                        }
                );
            if self.enemies[i].alive()
                && !passing
                && !self.enemies[i].sunk()
                && !self.enemies[i].rope
                && !self.enemies[i].buried()
                && !self.enemies[i].aloft()
            {
                let d = self.player.pos - self.enemies[i].pos;
                let d = vec3(d.x, 0.0, d.z);
                let min = self.enemies[i].radius + PLAYER_RADIUS;
                let len = d.length();
                if len < min && len > 1e-4 {
                    self.player.pos += d / len * (min - len);
                }
            }
        }
        // 주민(0122): 방랑자만 밀어낸다.
        for &(c, r) in &self.bodies {
            let d = vec3(self.player.pos.x - c.x, 0.0, self.player.pos.z - c.z);
            let min = r + PLAYER_RADIUS;
            let len = d.length();
            if len < min && len > 1e-4 {
                self.player.pos += d / len * (min - len);
            }
        }
        // 쉬는 수레(0208)는 몸이 걸린다 — 적이 뚫고 지나가지 않는다(4차 QA). 달리는 수레는 치고 민다(`tick_carts`).
        for c in self.carts.iter().filter(|c| !c.moving() && !c.tipped()) {
            for (i, en) in self.enemies.iter_mut().enumerate() {
                if en.alive() && !en.riding && c.rider != Some(i) && !en.sunk() {
                    en.pos = c.push_out(en.pos, en.radius);
                }
            }
        }
        let arena = self.arena;
        let obstacles = &self.obstacles;
        let ground = self.ground.as_ref();
        // 높낮이(0043): 발 높이 `feet`에서 걸을 수 없는 칸 밖으로 민 뒤, y = 그 자리 땅 높이.
        let clamp = |p: Vec3, r: f32, feet: f32, step_up: f32, can_drop: bool| -> Vec3 {
            let mut q = p;
            for b in obstacles {
                q = b.push_circle(q, r);
            }
            if let Some(g) = ground {
                q = g.push_circle(q, r, feet, step_up, can_drop);
            }
            let q = vec3(
                q.x.clamp(-arena + r, arena - r),
                0.0,
                q.z.clamp(-arena + r, arena - r),
            );
            vec3(q.x, ground.map_or(0.0, |g| g.height(q)), q.z)
        };
        let pl = &mut self.player;
        let old = pl.pos.y;
        let feet = old + pl.air;
        let step_up = if pl.air > 0.0 { 0.0 } else { GROUND_STEP };
        pl.pos = clamp(pl.pos, PLAYER_RADIUS, feet, step_up, true);
        // 몸 높이는 이어진다: 땅이 꺼지면(뛰어내림) 그만큼 떠서 떨어지고, 단에 뛰어오르면 그 위에 선다.
        let jumping = matches!(pl.state, PState::Jump { .. });
        if jumping || pl.air > 0.0 {
            pl.air = (feet - pl.pos.y).max(0.0);
        } else if pl.pos.y < old - GROUND_STEP {
            pl.air = old - pl.pos.y;
            pl.vy = 0.0;
            if matches!(pl.state, PState::Idle | PState::Land { .. }) {
                pl.state = PState::Jump {
                    t: TICK_DT,
                    plunge: false,
                };
            }
        }
        for en in &mut self.enemies {
            // 뛰는 몸(0100)은 포물선이 자리를 정한다 — 턱·땅에 밀지 않는다. 벽 낯 · 실 위의 실 거미(0388 6절)도 — 자리는 실이 정한다.
            if en.hop.is_some() || en.aloft() {
                continue;
            }
            let feet = en.pos.y;
            let q = clamp(en.pos, en.radius, feet, GROUND_STEP, false);
            let blocked = vec2(q.x - en.pos.x, q.z - en.pos.z).length() > 1e-3;
            en.pos = q;
            if !(blocked && en.spilling && en.alive()) {
                continue;
            }
            en.spilling = false;
            en.knock = Vec3::ZERO;
            if en.rising() || en.hidden() || en.palm() {
                continue;
            }
            // 몸은 부딪힌 쪽에서 되튄다.
            en.sway = -en.sway.normalize_or_zero();
            en.sway_t = 0.0;
            en.hp -= t[P::SlamDamage].round() as i32 + std::mem::take(&mut en.slam_bonus);
            en.struck();
            if let EState::Stagger { t: e, dur } = en.state {
                en.state = EState::Stagger {
                    t: e,
                    dur: dur + t[P::SlamStagger],
                };
            }
            ev.push(Event::Slam {
                at: en.pos + Vec3::Y * en.height * 0.5,
            });
            if en.hp <= 0 {
                en.state = EState::Dead;
                self.kills += 1;
                ev.push(Event::EnemyDown { at: en.pos });
            }
        }
    }

    fn cleanup(&mut self, ev: &mut Vec<Event>) {
        if let Some(i) = self.lock {
            if let Some(d) = self
                .enemies
                .get(i)
                .filter(|e| e.alive())
                .map(|e| e.pos.distance(self.player.pos))
            {
                if d > self.lock_lose {
                    self.lock = None;
                    ev.push(Event::LockLost);
                }
            }
        }
    }
}

/// 땅 돌리기 계획(0028): 카메라가 도는 90° 칸 수와 캐릭터의 새 요.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TurnPlan {
    /// + = 요 +90°(화면에서 땅이 시계 방향 — 왼쪽 버튼), - = 요 -90°(오른쪽 버튼). 늘 ±1.
    pub quarters: i32,
    /// 캐릭터의 새 요 = 누르기 전 캐릭터의 오른쪽(왼쪽) 면.
    pub facing: f32,
}

/// 땅 돌리기에서 몸이 오른쪽으로 도나(위에서 보아 시계 = 요가 준다) — 렌더가 `turn_r`·`turn_l`을 고른다(0034).
pub fn turn_is_right(from: f32, to: f32) -> bool {
    let mut d = (to - from) % std::f32::consts::TAU;
    if d > std::f32::consts::PI {
        d -= std::f32::consts::TAU;
    } else if d < -std::f32::consts::PI {
        d += std::f32::consts::TAU;
    }
    d < 0.0
}

/// 캐릭터 기준으로 90°(0028, 0023을 고침): 오른쪽 버튼이면 캐릭터가 제 오른쪽으로 90° 돌아서고, 화면도 같은 쪽으로 90° 돈다
/// (화면 오른쪽에 있던 것이 위로). 몸과 화면이 같은 각만큼 도니 캐릭터가 화면에서 보는 쪽은 그대로 — 쥔 스틱 그대로 새 정면으로
/// 직진한다. 0023은 "오른쪽 면이 화면 위"로 맞춰서 걷던 쪽에 따라 화면이 0°·90°·180°, 도는 쪽도 바뀌었다.
pub fn plan_turn(right: bool, facing: f32) -> TurnPlan {
    use std::f32::consts::FRAC_PI_2;
    // 요가 줄면 오른쪽으로 돈다(위에서 보아 시계): 북(π) → 동(π/2). 카메라 요 -90°도 같은 회전(화면 오른쪽 → 위).
    let (quarters, turn) = if right {
        (-1, -FRAC_PI_2)
    } else {
        (1, FRAC_PI_2)
    };
    TurnPlan {
        quarters,
        facing: angle_diff(facing + turn, 0.0),
    }
}

/// 방랑자 둘레를 두른 대상 바꾸기 후보를 한 줄로 편다(0298): 지금 대상(각 0)과 후보들의 각 사이에서 가장 넓은 틈에 이음매를 둔다 —
/// 그 틈이 지금 대상의 바로 뒤(±180°)가 아니면 이음매 너머의 후보를 반대편 끝으로 옮긴다. 그래서 사방에 적이 있어도 오른쪽 끝에서
/// 한 번 더 누르면 그대로이고(등 뒤를 돌아 왼쪽 끝 적으로 넘어가지 않는다), ←·→가 늘 서로를 되돌린다. 틈이 같으면 등 뒤.
fn unroll_ring(v: &mut [(usize, f32)]) {
    let tau = std::f32::consts::TAU;
    let mut a: Vec<f32> = v.iter().map(|x| x.1).chain([0.0]).collect();
    a.sort_by(f32::total_cmp);
    let mut best = a[0] + tau - a[a.len() - 1];
    let mut seam = None;
    for w in a.windows(2) {
        if w[1] - w[0] > best {
            best = w[1] - w[0];
            seam = Some((w[0], w[1]));
        }
    }
    let Some((lo, hi)) = seam else {
        return;
    };
    for x in v.iter_mut() {
        // 0(지금 대상)은 늘 틈의 한쪽 끝이거나 바깥이다: 틈이 오른쪽(+)이면 그 너머를 왼쪽 끝으로, 왼쪽이면 오른쪽 끝으로.
        if lo >= 0.0 && x.1 >= hi {
            x.1 -= tau;
        } else if hi <= 0.0 && x.1 <= lo {
            x.1 += tau;
        }
    }
}

/// `a - b`를 -π..π로.
fn angle_diff(a: f32, b: f32) -> f32 {
    let mut d = (a - b) % std::f32::consts::TAU;
    if d > std::f32::consts::PI {
        d -= std::f32::consts::TAU;
    } else if d < -std::f32::consts::PI {
        d += std::f32::consts::TAU;
    }
    d
}

/// 한 번의 휘두르기(평타·강타, 0030).
struct Strike {
    e: f32,
    swing: u32,
    startup: f32,
    active: f32,
    range: f32,
    arc: f32,
    /// 몸 둘레 원(회전·내려찍기, 0051) — 각을 보지 않는다.
    circle: bool,
    /// 곧은 길(창, 0272 2단계)이면 그 반 폭(m) — 각 대신 길 위의 적을 모두.
    lane: Option<f32>,
    damage: i32,
    poise: f32,
    knock: f32,
    /// 강타면 Some(다 모았나).
    heavy: Option<bool>,
    perfect: bool,
    /// 박자에 맞춘 평타인가·대시 공격인가(나무 칸, 0107).
    beat: bool,
    dash: bool,
    /// 쪼개기(0274 ④ 대검): 한 휘두르기가 맞히는 적의 수 상한(가까운 것부터 — 0 = 상한 없음).
    cleave: u8,
    /// 걸어 당기기(0274 ⑤ 낫): 맞은 적을 이만큼(m) 끌어온다(0 = 넉백 그대로).
    pull: f32,
    /// 맞은 적에게 쌓는 속성 게이지(0274 ⑥ 완드 — 저주를 새기는 찌르기 · 쥐었다 터뜨린 저주 = 균열). 없으면 `NO_DOSE`.
    dose: crate::status::Dose,
    /// 들어 올림이 있는 무거운 평타(0284 — 대검, 무기 표의 `Hit::windup` > 1): 맞히면 `Event::Heft`.
    heft: bool,
}

/// 콤보 한 타의 선딜·활성·후딜(0051: 랩 평타 × 무기 표의 `time`).
/// 이어 패링 한 번 더(0086): (남은 창, 더 튕긴 수) → 다음. 창이 닫혀 있으면 첫 튕김(창 `PARRY_CHAIN`, 수 0),
/// 열려 있으면 수 + 1, 남은 창 + `PARRY_CHAIN × PARRY_CHAIN_DECAY^수`.
pub fn parry_chain_add(left: f32, n: u32) -> (f32, u32) {
    if left <= 0.0 {
        (PARRY_CHAIN, 0)
    } else {
        let n = n + 1;
        (left + PARRY_CHAIN * PARRY_CHAIN_DECAY.powi(n as i32), n)
    }
}

/// 패링이 받는 반원의 경계(바라보는 쪽과의 내적이 이것보다 커야): 평소 `PARRY_FRONT`, 이어 패링이 열려 있으면 더 튕긴 수만큼
/// 반각을 넓힌다 — 둘레를 다 덮으면 −1 아래(뒤에서 오는 것도).
pub fn parry_front_cos(chain_open: bool, n: u32) -> f32 {
    if !chain_open || n == 0 {
        return PARRY_FRONT;
    }
    let half = PARRY_FRONT.acos_d() + (PARRY_CHAIN_WIDEN_DEG * n as f32).to_radians();
    if half >= std::f32::consts::PI {
        -1.01
    } else {
        half.cos_d()
    }
}

/// 경직 이음(0099): 남은 이음 창 `window`·지금까지 이은 수 `n`, 첫 경직 `stun` → (새 이은 수, 새 창).
/// 창이 열려 있으면 하나 더(경직 = 처음 × 0.5ⁿ, n은 `STUN_CHAIN_MAX`까지 — 바닥 = 처음의 1/4), 닫혀 있으면 처음부터.
/// 창은 이번 경직 + `STUN_CHAIN_GRACE`.
pub fn stun_chain_next(window: f32, n: i32, stun: f32) -> (i32, f32) {
    let n = if window > 0.0 {
        (n + 1).min(STUN_CHAIN_MAX)
    } else {
        0
    };
    (n, stun * 0.5f32.powi(n) + STUN_CHAIN_GRACE)
}

/// 박자 부채꼴(0087, 사장 2026-11-07 "공격시 나오는 부채꼴이 타이밍에 맞게 줄어들면, 가장 작아졌을때가 올바른 타이밍"):
/// 스윙 시작 뒤 `since`초, 부채꼴이 나타난 때 `start`(평타 = 활성 시작, 사격 = 0), 박자 `beat`.
/// (남은 몫 1 → `BEAT_CUE_MIN`, 박자 창 안인가). 나타나기 전·창이 닫힌 뒤는 없음. 박자 순간에 가장 작고, 창이 닫힐 때까지 그대로.
pub fn beat_shrink(since: f32, start: f32, beat: f32) -> Option<(f32, bool)> {
    let close = beat + (beat * BEAT_WINDOW).max(BEAT_WINDOW_MIN);
    if beat <= 0.0 || since < start || since > close {
        return None;
    }
    let p = ((since - start) / (beat - start).max(1e-3)).clamp(0.0, 1.0);
    Some((1.0 - p * (1.0 - BEAT_CUE_MIN), on_beat(since, beat)))
}

/// 박자 부채꼴 한 장(0087): 렌더가 이대로 그린다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BeatCue {
    /// 거리(m)·각(도, 원 = 360).
    pub reach: f32,
    pub arc: f32,
    /// 칼이 지나간 쪽부터 사라진다.
    pub sweep: weapons::Sweep,
    /// 남은 몫(1 → `BEAT_CUE_MIN`).
    pub left: f32,
    /// 지금 누르면 박자(창 안).
    pub ripe: bool,
}

impl World {
    /// 지금 그릴 박자 부채꼴(0087): 다음 누름이 박자를 탈 수 있을 때만.
    /// 평타 — 이을 타가 있는 타의 활성 시작부터(마지막 타·반격·모으기·강타엔 없음, 맞거나 넘어지면 없음, 구르는 동안은 박자 창
    /// 안에서만 — 0297),
    /// 사격 — 쏜 순간부터 앞으로 좁은 부채꼴(가운데로 줄어든다).
    pub fn beat_cue(&self, t: &Tuning) -> Option<BeatCue> {
        let pl = &self.player;
        let wpn = pl.weapon.def();
        if let Rb::Shot { .. } = wpn.rb {
            let (left, ripe) = beat_shrink(pl.beat.since_swing, 0.0, pl.beat.period)?;
            return Some(BeatCue {
                reach: BEAT_CUE_SHOT_REACH,
                arc: BEAT_CUE_SHOT_ARC,
                sweep: weapons::Sweep::Center,
                left,
                ripe,
            });
        }
        let live = match pl.state {
            PState::Attack { hit, .. } => {
                hit == pl.beat.swing_hit
                    && (self.next_hit(hit).is_some() || self.tree.has(Cell::ClosingBlow))
            }
            PState::Idle | PState::Dodge { .. } | PState::Parry { .. } => pl.combo_left > 0.0,
            _ => false,
        };
        if !live {
            return None;
        }
        let h = self.hit_of(pl.beat.swing_hit)?;
        let (s0, _, _) = hit_times(t, wpn, pl.beat.swing_hit);
        let (left, ripe) = beat_shrink(pl.beat.since_swing, s0, pl.beat.period)?;
        // 0297 5(사장 "공격 캔슬 했을때는 공격 시각효과도 없어져야함"): 구르기로 끊으면 줄어드는 휘두름의 부채꼴은 거둔다 — 구르는 동안은
        // 박자 창이 열린 때(지금 누르면 박자)만 보인다.
        if matches!(pl.state, PState::Dodge { .. }) && !ripe {
            return None;
        }
        Some(BeatCue {
            reach: t[P::AttackRange] * h.reach,
            arc: swing_arc(
                h.shape,
                t[P::AttackArc] * h.arc,
                t[P::AttackRange] * h.reach,
            ),
            sweep: weapons::sweep_of(h.anim),
            left,
            ripe,
        })
    }
}

/// 판정 모양을 그림의 부채꼴 각(도)으로(박자 부채꼴 · 초승달): 원 = 360, 곧은 길 = 닿는 거리 `reach`에서 그 폭이 되는 좁은 각,
/// 그 밖에는 표의 각 `arc`.
pub fn swing_arc(shape: weapons::Shape, arc: f32, reach: f32) -> f32 {
    match shape {
        weapons::Shape::Circle => 360.0,
        weapons::Shape::Lane { half } => 2.0 * (half / reach.max(0.1)).atan_d().to_degrees(),
        weapons::Shape::Arc => arc,
    }
}

/// 빠져나가는 누름 `n`(구르기 · 점프 · 스킬)이 끊으려는 동작인가(0289 2): 평타 · 강타는 셋 다, 스킬은 구르기 · 점프(0358부터 누른
/// 틱에 끊어 받아 둘 일이 없다 — 패링도), 구르기는 점프.
/// 이 동작들 동안은 받아 둔 그 누름을 캔슬 시점까지 버리지 않는다(`cancel_or_buffer`).
fn escapes_from(state: &PState, n: Next) -> bool {
    match state {
        PState::Attack { .. } | PState::Heavy { .. } => true,
        PState::Skill { .. } => matches!(n, Next::Dodge | Next::Jump),
        PState::Dodge { .. } => n == Next::Jump,
        _ => false,
    }
}

/// 박자 창 안인가(2026-11-07): 마지막 평타가 시작된 뒤 `since`초, 그 무기의 박자(그 타의 한 스윙 시간) `beat` ± `BEAT_WINDOW` × 박자.
pub fn on_beat(since: f32, beat: f32) -> bool {
    beat > 0.0 && (since - beat).abs() <= (beat * BEAT_WINDOW).max(BEAT_WINDOW_MIN)
}

pub fn hit_times(t: &Tuning, w: &weapons::Weapon, hit: u8) -> (f32, f32, f32) {
    let (k, windup) = w.hit(hit).map_or((1.0, 1.0), |h| (h.time, h.windup));
    (
        // 들어 올림(0284 — 대검)은 선딜에만.
        t[P::AttackStartup] * k * windup,
        t[P::AttackActive] * k,
        t[P::AttackRecovery] * k,
    )
}

/// 강타의 선딜·활성·후딜(랩 강타 × 무기 표의 `time`).
pub fn heavy_times(t: &Tuning, w: &weapons::Weapon) -> (f32, f32, f32) {
    let k = w.heavy.map_or(1.0, |h| h.time);
    (
        t[P::HeavyStartup] * k,
        t[P::HeavyActive] * k,
        t[P::HeavyRecovery] * k,
    )
}

/// 자세 막대의 크기(0051): 잡몹 = 바탕 + 체력(옛 눈금 — `HP_UNIT`으로 나눈 칸 수) × 배, 보스는 따로.
/// 자세는 눈금을 옮기지 않았다(0158 N0) — 체력이 ×10이 되어도 막대는 그대로.
pub fn poise_max(en: &Enemy, t: &Tuning) -> f32 {
    if en.boss {
        t[P::PoiseBoss]
    } else {
        let hard = if en.has(Affix::Hardened) {
            ELITE_HARD_POISE
        } else {
            1.0
        };
        // 등급(0112): 체력이 커진 몫에 더해 × 등급 자세 배율(정본의 계산 순서).
        (t[P::PoiseBase] + en.max_hp as f32 / HP_UNIT as f32 * t[P::PoisePerHp])
            * hard
            * crate::tuning::tier(en.tier).poise
    }
}

/// 플레이어가 주는 피해(0055): 드러난 적은 치명타 덤, 자세가 깨진 동안은 × `poise.break damage x`(옛 눈금으로 올림 —
/// `tuning::scale_up`, 0158 N0: 옛 3 × 1.5 → 5가 30 × 1.5 → 50) — 폭딜 창.
/// `opened` = 열린 틈의 타 덤(장신구 "깨진 종 조각", 0127) — 드러났거나(치명타) 자세가 깨진 적에게만.
/// `knack` = 손의 덤(`World::knack`): 방랑자의 타(평타·강타·내려찍기·탄·스킬·큰 기술)는 `World::knack()`을, 타입이 스스로 낸 피해
/// (새는 피·화상·`Touch::flat`)는 `Knack::NONE`을 넘긴다 — 날카로움(0270 C5 — 피 흘리는 적) · 급소(0274 ③ — 등 뒤 · 휘청 · 기절 · 묶임).
///
/// 배의 규칙 하나: `max(표지, 금) × 날카로움 × 급소 × 얼음` — 더 다치는 적의 표지 둘은 큰 하나만, 손의 덤 둘과 얼음(한 번뿐)은 곱한다.
fn hurt_by(en: &Enemy, base: i32, crit: bool, opened: i32, knack: Knack, t: &Tuning) -> i32 {
    // 보스 2단계 전환(0133) 동안은 들어가지 않는다(근접·탄은 `guards`가 튕긴다 — 나머지 넓은 타도 0).
    // 집 속에 숨은 집게(0349)도 체력은 안 깎인다 — 튕기지는 않는다(타는 닿고 자세만 쌓인다, `add_poise`).
    // 쥔 것의 손바닥(0386 7절)도 — 닳는 것은 손가락 마디뿐(`Enemy::wear_finger`).
    if en.rising() || en.hidden() || en.palm() {
        return 0;
    }
    let open = crit || en.stance.broken > 0.0;
    let d = base + if crit { t[P::ParryCrit] as i32 } else { 0 } + if open { opened } else { 0 };
    let d = if en.stance.broken > 0.0 {
        crate::tuning::scale_up(d, t[P::PoiseBreakDamage])
    } else {
        d
    };
    // 더 다치는 적: 끌어모으기 맺음(0158 G1)의 표지와 균열의 금(0223 V2) — 둘 가운데 큰 배 하나만(곱하지 않는다).
    let frail = if en.marks.frail > 0.0 {
        en.marks.frail_mult
    } else {
        1.0
    };
    // 치른 값(0274 ⑥ — 완드의 손): 금이 키우는 덤만 × 배(금이 없으면 1 그대로).
    let rift = 1.0 + (rift_mult(en) - 1.0) * knack.hex.max(1.0);
    let k = frail.max(rift);
    // 날카로움(0270 C5): 피 흘리는 적을 결투의 손이 치면 ×`SHARP_CUT_MULT` — 타마다 한 번(겹치지 않는다).
    let k = if knack.keen && en.ail.bleed > 0.0 {
        k * crate::tuning::SHARP_CUT_MULT
    } else {
        k
    };
    // 급소(0274 ③ — 쌍단검의 주특성): 등 뒤에서 · 드러난 몸(휘청 · 기절 · 묶임)에 × 주특성의 배 — 타마다 한 번.
    let k = match knack.sneak {
        Some((_, mult)) if sneak_lands(en, knack) => k * mult,
        _ => k,
    };
    // 언 적(0270 B 서리)을 치면 깨진다: 그 한 대는 크게(금·표지와 곱한다 — 얼음은 한 번뿐이다).
    let k = if en.ail.frozen > 0.0 {
        k * crate::tuning::SHATTER_MULT
    } else {
        k
    };
    let d = if k > 1.0 { skills::scaled(d, k) } else { d };
    // 소리 삼키는 달팽이(0384)는 제 판 위에 앉은 동안 단단하다 — 모든 배를 다 곱한 뒤에 × `SNAIL_SEAT_TAKE`(끝수 올림, 적어도 1).
    // 실 감긴 잔재(0388 6절)의 몸도 같은 자리에서 × `STRUNG_TAKE` — 칠 곳은 몸이 아니라 바닥의 매듭이다.
    if en.seated() && d > 0 {
        ((d as f32 * crate::tuning::SNAIL_SEAT_TAKE).ceil() as i32).max(1)
    } else if en.strung() && d > 0 {
        ((d as f32 * crate::tuning::STRUNG_TAKE).ceil() as i32).max(1)
    } else if en.sated() && d > 0 {
        // 다 마셔 부푼 뿌리벌레(0390 6절)도 같은 자리에서 × `GRUB_FULL_TAKE`.
        ((d as f32 * crate::tuning::GRUB_FULL_TAKE).ceil() as i32).max(1)
    } else if en.stoops() && d > 0 {
        // 물을 긷느라 깊이 숙인 우물지기(0390 7절): 등이 무방비다 — 가장 큰 틈.
        ((d as f32 * crate::tuning::WELL_STOOP_TAKE).ceil() as i32).max(1)
    } else if en.jammed() && d > 0 {
        // 기둥에 턱이 박힌 사슴벌레(0390 7절): 껍질 밑이 드러난다 — 기둥 앞에 선 값.
        ((d as f32 * crate::tuning::BEETLE_STUCK_TAKE).ceil() as i32).max(1)
    } else {
        d
    }
}

/// 이 손의 덤에 급소가 들어가나(0274 ③ — `hurt_by`의 급소 갈래와 같은 셈): 등 뒤 · 드러난 몸(`sneak_open`)이거나, 그림자 걸음(`sure`)의
/// 타다(문지기는 `SHADOW_STEP_BOSS`일 때만).
pub fn sneak_lands(en: &Enemy, knack: Knack) -> bool {
    match knack.sneak {
        Some((from, _)) => sneak_open(en, from) || (knack.sure && (!en.boss || SHADOW_STEP_BOSS)),
        None => false,
    }
}

/// 방랑자의 손의 타가 주는 피해(`hurt_by`) — 급소가 들었으면 그 자리에 `Event::Sneak`(0277: 급소가 화면 · 귀에 읽히게). 손의 덤을 싣는
/// 타는 모두 이것을 지난다(타입이 스스로 낸 피해 `Knack::NONE`은 `hurt_by` 그대로).
fn wound(
    en: &Enemy,
    base: i32,
    crit: bool,
    opened: i32,
    knack: Knack,
    t: &Tuning,
    ev: &mut Vec<Event>,
) -> i32 {
    let d = hurt_by(en, base, crit, opened, knack, t);
    if d > 0 && knack.sneak.is_some_and(|(_, m)| m > 1.0) && sneak_lands(en, knack) {
        ev.push(Event::Sneak {
            at: en.pos + Vec3::Y * en.height * 0.6,
        });
    }
    d
}

/// 손의 덤(`hurt_by`): 날카로움(피 흘리는 적에게 — `World::keen`)과 급소(치는 방랑자의 자리 · 배 — 쌍단검의 `Art::sneak`).
/// `sure` = 그림자 걸음(0276 — 쌍단검의 빈 손): 이 타는 자리와 상관없이 급소다(문지기는 `SHADOW_STEP_BOSS`일 때만).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Knack {
    pub keen: bool,
    pub sneak: Option<(Vec3, f32)>,
    pub sure: bool,
    /// 치른 값(0274 ⑥ — 완드의 주특성 `Art::hex`): 금(균열)이 키우는 피해의 덤에 곱하는 배(1 = 그대로 — 0은 1로 읽는다).
    pub hex: f32,
}

impl Knack {
    /// 덤 없음 — 타입이 스스로 낸 피해(새는 피 · 화상 · 터짐).
    pub const NONE: Knack = Knack {
        keen: false,
        sneak: None,
        sure: false,
        hex: 1.0,
    };
    /// 날카로움만(시험).
    #[cfg(test)]
    pub const KEEN: Knack = Knack {
        keen: true,
        sneak: None,
        sure: false,
        hex: 1.0,
    };
}

/// 그림자 걸음(0276)의 급소가 문지기에게도 드나(보스의 급소는 등 뒤에서만 — 0274 ③). 모의로 정했다(`balance::bare_hand_probe`,
/// 0276 "만든 것").
pub const SHADOW_STEP_BOSS: bool = false;

/// 급소가 열린 적인가(0274 ③): `from`(치는 방랑자의 자리)이 그 적의 등 뒤(보는 쪽에서 `SNEAK_BACK_DEG`° 넘게 돌아선 자리)이거나,
/// 잡몹이 드러나 있다 — 휘청이거나 · 기절했거나 · 묶였다(뿌리 속박 · 못 박기의 묶임). 보스(문지기)는 **등 뒤에서만**: 보스의 휘청은
/// 자세가 깨진 틈이라 이미 × `poise.break damage x`이고, 거기에 급소까지 얹으면 자세를 깎지 못하는 쌍단검이 보스에게 가장 센 무기가
/// 되었다(모의 — 0274 "③ 만든 것").
pub fn sneak_open(en: &Enemy, from: Vec3) -> bool {
    if !en.boss
        && (matches!(en.state, EState::Stagger { .. })
            || en.ail.stun > 0.0
            || en.ail.bound > 0.0
            || en.marks.bind > 0.0)
    {
        return true;
    }
    let d = vec3(from.x - en.pos.x, 0.0, from.z - en.pos.z);
    d.length_squared() > 1e-6
        && en.facing_dir().dot(d.normalize()) < weapons::SNEAK_BACK_DEG.to_radians().cos_d()
}

/// 금 간 적이 받는 피해의 배(0223 V2 — 보스는 낮게). 금이 없으면 1.
pub fn rift_mult(en: &Enemy) -> f32 {
    if en.ail.rift <= 0.0 {
        1.0
    } else if en.boss {
        crate::tuning::RIFT_BOSS_MULT
    } else {
        crate::tuning::RIFT_MULT
    }
}

/// 타입 게이지를 쌓는다(0223 V2 — 규칙은 `status::Ail::build`): 타입 있는 스킬의 타가 닿은 자리마다 부른다. 가득 차면 그 타입의 일 —
/// 화상·묶임·금은 그 자리에서, 울림과 터짐(화상 중에 묶임)은 `tick_ails`가 둘레를 친다. 전환 중인 보스에게는 쌓이지 않는다.
fn afflict(en: &mut Enemy, dose: crate::status::Dose, ev: &mut Vec<Event>) {
    use crate::status::{Proc, Who};
    // 이 타에 쓰러진 적(체력 0 — 상태는 부른 쪽이 곧 바꾼다)에는 걸리지 않는다: 주검 위에 상태 표지·소리가 뜨지 않게.
    if dose.1 <= 0.0 || !en.alive() || en.hp <= 0 || en.rising() || en.hidden() || en.palm() {
        return;
    }
    let who = Who {
        boss: en.boss,
        elite: en.elite.is_some(),
        mult: en.def().ail,
    };
    let at = en.pos + Vec3::Y * en.height * 0.6;
    match en.ail.build(dose.0, dose.1, &who) {
        Some(Proc::Burn(_) | Proc::Bind | Proc::Rift | Proc::Bleed | Proc::Drain) => {
            ev.push(Event::Ail { at, kind: dose.0 })
        }
        // 기절·얼어붙음(0270 B): 하던 것을 끊고 그 초만큼 선다(휘청과 같은 상태 — 패링할 것도 없다). 문지기는 휘청이지 않는다 —
        // 그 짧은 초 동안 느려지기만(묶임과 같은 꼴, `tick_ails`).
        Some(Proc::Stun(secs) | Proc::Freeze(secs)) => {
            if !en.boss {
                en.state = EState::Stagger { t: 0.0, dur: secs };
            }
            ev.push(Event::Ail { at, kind: dose.0 });
        }
        Some(Proc::Toll | Proc::Burst(_)) | None => {}
    }
}

/// 자세 피해를 준다(0051). 다 차면(또는 `primed` 비율을 넘은 적을 무거운 타가 치면) 깨진다: 휘청 + 드러남(다음 한 대 치명타).
fn add_poise(en: &mut Enemy, amount: f32, primed: Option<f32>, t: &Tuning, ev: &mut Vec<Event>) {
    // 실 감긴 잔재(0388 6절)는 휘청이지 않는다 — 자세도 쌓이지 않는다(깨지지 않는다).
    if amount <= 0.0
        || en.stance.lock > 0.0
        || !en.alive()
        || en.rising()
        || en.palm()
        || en.strung()
    {
        return;
    }
    // 묶인 적(0223 V2 뿌리)·충격이 쌓인 적(0270 B — 게이지만큼, 기절한 동안은 다)은 자세가 더 깎인다.
    let amount = if en.ail.bound > 0.0 {
        amount * crate::tuning::ROOT_POISE
    } else {
        amount
    };
    let shock = if en.ail.stun > 0.0 {
        1.0
    } else {
        en.ail.gauge[4].min(1.0)
    };
    let amount = amount * (1.0 + (crate::tuning::SHOCK_POISE - 1.0) * shock);
    // 집 속에 숨은 집게(0349): 체력 대신 자세가 깎인다 — 숨은 동안은 `HERMIT_HIDE_POISE`배, 깨지면 집이 들려 길게 휘청인다.
    let hidden = en.hidden();
    let amount = if hidden {
        amount * crate::tuning::HERMIT_HIDE_POISE
    } else {
        amount
    };
    let max = poise_max(en, t);
    let was_primed = primed.is_some_and(|k| en.stance.poise >= max * k);
    en.stance.poise += amount;
    en.stance.idle = 0.0;
    if en.stance.poise >= max || was_primed {
        en.stance.poise = 0.0;
        en.stance.lock = t[P::PoiseLock];
        let dur = if hidden {
            crate::tuning::HERMIT_PRIED
        } else if en.boss {
            t[P::PoiseBreakBoss]
        } else {
            t[P::PoiseBreak]
        };
        en.state = EState::Stagger { t: 0.0, dur };
        en.exposed = en.exposed.max(dur);
        en.stance.broken = dur;
        ev.push(Event::Break {
            at: en.pos + Vec3::Y * en.height * 0.7,
        });
        // 등짐꾼(0216 W2): 처음 깨지는 자세가 짐을 깬다 — 그 뒤로는 밀고 오지 못하고 느리다.
        if en.kind == Kind::Packbearer && !en.load_lost {
            en.load_lost = true;
            ev.push(Event::LoadBreak {
                at: en.pos + Vec3::Y * (en.height + 0.2),
            });
        }
        // 천 쓴 것(0345): 처음 깨지는 자세가 천을 벗긴다 — 그 뒤로는 앞도 막지 못한다.
        if en.veiled() {
            en.unveiled = true;
            ev.push(Event::Unveil {
                at: en.pos + Vec3::Y * en.height * 0.7,
            });
        }
    }
}

/// 강타의 히트스톱 = 타격 히트스톱 × 이만큼(평타보다 무겁게, 패링보다는 짧게).
const HEAVY_HITSTOP: f32 = 2.0;

/// 내려찍기는 이만큼 빨리 떨어진다(공중에서 누르면 곧장 내리꽂게).
const PLUNGE_FALL: f32 = 2.5;

/// 패링: 바라보는 쪽과 적 쪽의 내적이 이보다 커야 막는다(≈ 앞 156°).
const PARRY_FRONT: f32 = 0.2;
/// 떼 퍼지기(0076): 몸 사이가 이만큼(m) 안이면 서로 비킨다.
const SPREAD_GAP: f32 = 0.9;
/// 튕긴 적을 미는 거리(m).
const PARRY_PUSH: f32 = 0.8;
/// 패링 성공의 히트스톱 = 타격 히트스톱 × 이만큼(명중보다 크게).
const PARRY_HITSTOP: f32 = 2.5;

/// 이보다 빠르게(m/s) 움직이던 중이면 입력을 놓았어도 그 쪽으로 내딛는다.
const LUNGE_MOVING: f32 = 1.0;

/// 조준 스틱이 이보다 세면 "겨누는 중".
const AIM_STICK: f32 = 0.35;
/// 커서 점이 플레이어에게서 이만큼(m) 안이면 겨누지 않는다(0058 — 발밑을 가리키면 방향이 마구 돈다).
const CURSOR_DEAD_M: f32 = 0.5;

/// `reach` 안의 가장 가까운 산 적 쪽(XZ 단위). `cone`이 있으면 (방향, cos 반각) 안의 적만. 쥔 것의 손바닥(0386 7절 — 어떤 타도
/// 튕긴다)은 겨누지 않는다: 손 곁의 마디를 치려는 칼 · 탄이 손바닥으로 돌아서지 않게(락온은 그대로 잡힌다).
fn nearest_in_reach(
    enemies: &[Enemy],
    from: Vec3,
    reach: f32,
    cone: Option<(Vec3, f32)>,
) -> Option<Vec3> {
    enemies
        .iter()
        .filter(|e| e.active() && !e.palm())
        .filter_map(|e| {
            let d = vec3(e.pos.x - from.x, 0.0, e.pos.z - from.z);
            let dist = d.length() - e.radius;
            let dir = d.normalize_or_zero();
            let ok =
                dist <= reach && dir != Vec3::ZERO && cone.is_none_or(|(c, cos)| dir.dot(c) >= cos);
            ok.then_some((dist, dir))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, d)| d)
}

/// 패링이 향할 쪽(0360 — 사장 "가장 정답에 가까운 곳을 바라보도록 … 패링 범위 안에 있다면"): 받아칠 공격을 걸어 오는 적 가운데
/// **가장 먼저 닿을** 적 쪽(XZ 단위) — 같으면 가까운 쪽. 그 공격이 닿는 자리 + `slack`(`parry.reach`) 밖의 적은 고르지 않는다
/// (`Enemy::parry_eta`). 없으면 None — 그때는 예전대로(가장 가까운 적 · 조준).
pub(crate) fn soonest_blow(enemies: &[Enemy], from: Vec3, slack: f32) -> Option<Vec3> {
    enemies
        .iter()
        .filter_map(|e| {
            let eta = e.parry_eta(from, slack)?;
            let d = vec3(e.pos.x - from.x, 0.0, e.pos.z - from.z);
            let dir = d.normalize_or_zero();
            (dir != Vec3::ZERO).then_some((eta, d.length(), dir))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)))
        .map(|(_, _, d)| d)
}

/// 넉백 속도가 초당 이만큼씩 줄어든다(틱마다 `1 - k·dt`) — 그래서 처음 속도 v의 넉백은 모두 합쳐 v/k만큼 민다.
pub const KNOCK_DECAY: f32 = 10.0;

/// 걸어 당기기(0274 ⑤ — 낫의 셋째 타 · 강공격 · 걸어 당기기 스킬)가 적을 끌어오는 거리(m): 방랑자에게서 `dist` m(가운데끼리), 몸
/// 반지름 `radius`인 적을 많아야 `pull` m — 몸 앞(`PLAYER_RADIUS` + `weapons::PULL_STOP`)을 넘어서 끌지 않는다.
pub fn pull_slide(dist: f32, radius: f32, pull: f32) -> f32 {
    (dist - radius - PLAYER_RADIUS - weapons::PULL_STOP)
        .max(0.0)
        .min(pull)
}

/// 걸어 당김의 표지(0277): 끌려오는 거리가 있으면(`MIN_TUG` m 넘게) 그 적에 `Enemy::tug`를 걸고 `Event::Pull` — 몸 앞에 이미 붙은 적은 조용하다.
pub fn tug(en: &mut Enemy, slide: f32, ev: &mut Vec<Event>) {
    if slide > MIN_TUG {
        en.tug = weapons::PULL_SHOW;
        ev.push(Event::Pull {
            at: en.pos + Vec3::Y * en.height * 0.5,
        });
    }
}

/// 이보다 짧게 끌리면(m) 덩굴 · 소리를 내지 않는다(이미 몸 앞).
const MIN_TUG: f32 = 0.05;

/// 쏟아지는 방향(XZ 단위). `d` = 축(주인공) → 적. 화면 시계 방향 돌리기의 접선은 (−d.z, d.x)라(카메라 요 +90°와 같은 회전),
/// 멈출 때 관성으로 계속 가는 쪽이 그 접선. 반시계면 반대. 바깥 몫 `out`을 섞는다.
pub fn spill_dir(d: Vec3, cw: bool, out: f32) -> Vec3 {
    let r = vec3(d.x, 0.0, d.z).length().max(1e-6);
    let n = vec3(d.x, 0.0, d.z) / r;
    let along = if cw {
        vec3(-n.z, 0.0, n.x)
    } else {
        vec3(n.z, 0.0, -n.x)
    };
    (along * (1.0 - out) + n * out).normalize_or_zero()
}

/// 락온이 풀린 뒤 이만큼보다 세게 쥐고 있으면 "쥔 그대로"로 본다(놓으면 쿼터뷰 기준).
const HOLD_STICK: f32 = 0.3;

/// 스틱 벡터(x 오른쪽, y 앞)를 월드 이동 벡터로. 쿼터뷰: 화면 위 = -z. 락온: 앞 = 대상 쪽, 오른쪽 = 그 둘레.
pub fn move_to_world(stick: Vec2, basis: Basis, player: Vec3) -> Vec3 {
    if stick.length_squared() < 1e-6 {
        return Vec3::ZERO;
    }
    let (fwd, right) = match basis {
        Basis::Quarter { yaw } => {
            let f = crate::camera::quarter_forward(yaw);
            (f, f.cross(Vec3::Y))
        }
        Basis::Frozen(f) => (f, f.cross(Vec3::Y)),
        Basis::Lock(tg) => {
            let d = vec3(tg.x - player.x, 0.0, tg.z - player.z);
            let f = if d.length_squared() > 1e-4 {
                d.normalize()
            } else {
                vec3(0.0, 0.0, -1.0)
            };
            (f, f.cross(Vec3::Y))
        }
    };
    right * stick.x + fwd * stick.y
}

#[cfg(test)]
mod tests;
