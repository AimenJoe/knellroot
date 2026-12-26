//! 적 하나의 상태와 행동(0019). 종류별 수치는 `species.rs` 표, 여기는 행동 방식(근접·돌진·문지기)의 상태 기계.
//! 월드는 `Enemy::tick`을 부르고, 플레이어를 쳤는지·깨어났는지를 받아 피해·이벤트로 바꾼다(월드 경계는 그대로).
use crate::det::Det;
use macroquad::prelude::*;

use crate::species::{self, Behavior, Def, Kind};
use crate::tuning::{
    HURL_R, HURL_RING, PLAYER_RADIUS, RISE_BURST, RISE_TIME, ROOTS_LEN, ROOTS_R, ROOTS_SPEED,
    STOMP_R,
};

/// 넉백 속도가 초당 이만큼씩 준다(월드와 같은 값).
pub use crate::world::KNOCK_DECAY;
/// 쏟아지는 적이 이보다 느려지면 멈춘 것으로 본다.
const SLAM_SPEED: f32 = 2.0;
/// 예고 끝 이만큼(초)은 방향을 고정한다 — 읽은 대로 맞는다.
const TELE_LOCK: f32 = 0.12;
/// 돌진이 닿았다고 보는 여유(몸 반지름 + 플레이어 반지름에 더한다).
const CHARGE_TOUCH: f32 = 0.15;
/// 떼 퍼지기(0076): 옆으로 비키는 세기(가는 쪽 단위 벡터에 더한다).
const SPREAD_STEER: f32 = 0.8;
/// 체력 반 아래(문지기): 예고·쉬기 배율, 걸음 배율.
pub const ROUSED_TELE: f32 = 0.75;
const ROUSED_RECOVER: f32 = 0.7;
const ROUSED_SPEED: f32 = 1.15;
/// 갈고리(0208)가 끝까지 날아간 뒤 감겨 돌아오는 초(그림만 — 0269, 판정 없음).
pub const HOOK_REEL: f32 = 0.25;
/// 놓지 못한 실(0392 5절)의 마디 하나의 몸(반지름 · 높이, m) — 곧은 뿌리보다 작다(종의 표는 뿌리의 것).
pub const HOLD_KNOT_RADIUS: f32 = 0.8;
pub const HOLD_KNOT_HEIGHT: f32 = 1.4;

/// 엘리트의 성질(0112, KB — 디아블로식 "있는 종 + 성질 하나"). 이름은 lore 생태(`docs/lore/ecology.md` 3) 관찰과 맞춘다:
/// 몸이 바뀐 것(변형) · 같은 동작을 되풀이하는 것(재활동) · 끝난 자리에 무언가 남는 것(잔류). 색으로 세기를 말하지 않는다(ecology 2).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Affix {
    /// 굳은: 자세 막대 × `ELITE_HARD_POISE`, 밀려나기 × `ELITE_HARD_KNOCK` — 힘 레벨의 자세 피해로 쉽게 깨지지 않는다.
    Hardened,
    /// 되풀이: 한 번 친 뒤 쉬지 않고 같은 공격을 한 번 더(예고부터 다시 — 읽을 수 있게).
    Repeating,
    /// 남는: 쓰러진 자리에 고리 예고가 남고 `ELITE_LINGER_DELAY` 뒤 터진다(패링 못 함 — 피한다).
    Lingering,
    /// 갈라지는(0341): 쓰러지면 같은 종의 작은 것 둘로(`Enemy::brood_of`) — 작은 것은 아무것도 떨구지 않는다.
    Splitting,
    /// 부르는(0341): 맞으면 `CALL_WINDUP`초 뒤 둘레 `CALL_RADIUS`의 서 있는 적을 깨운다 — 그 전에 휘청이게 하거나 쓰러뜨리면 못 부른다.
    Calling,
}

/// 공격 종류 — 예고 모양과 맞는 방식이 여기서 갈린다.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Atk {
    /// 둘레 내려치기(잔재).
    Smash,
    /// 앞 부채꼴 내려치기(문지기).
    Slam,
    /// 곧은 돌진(가시짐승·문지기).
    Charge,
    /// 퍼지는 뿌리 파동(문지기).
    Wave,
    /// 바닥에 심기(꼬투리, 0120): 예고를 시작할 때의 플레이어 자리(`plant_at`)에 원판 — 끝 = 판정.
    Plant,
    /// 울림 고리(깨진 종지기, 0125): 땅을 쳐 고리가 여러 겹 퍼진다(사이 `TOLL_GAP`) — 사이에 서거나 뛰어넘는다, 받지 못한다.
    Toll,
    /// 종 조각 부채꼴(깨진 종지기, 0125): 예고 끝에 조각을 던진다(월드의 탄) — 패링하면 되돌아간다.
    Shards,
    /// 뿌리 기둥 줄(문지기 2단계, 0133): 바라보는 쪽으로 기둥이 줄지어 솟는다 — 옆으로 비킨다(받지 못한다, 뛰어도 맞는다).
    Roots,
    /// 종 내던지기(종지기 2단계, 0133): 예고 첫 틱의 방랑자 자리(`plant_at`)에 종이 떨어지고(원판), 거기서 고리 한 겹.
    Hurl,
    /// 갈고리 끌기(권양지기, 0208): 바라보는 쪽 곧은 띠로 갈고리가 날아간다(앞머리가 지나는 자리 한 번) — 닿으면 몸 쪽으로 끌려온다.
    /// 띠라서 받아친다(0187) — 패링하면 갈고리가 튕겨 권양지기가 드러난다.
    Hook,
    /// 껍질 받기(이끼 덮인 문지기, 0185): 공격이 아니다 — 예고 동안 웅크려 앞을 막고(`Enemy::guards`), 끝나면 풀며 쉰다(틈).
    /// 바닥 예고·소리는 없다(몸이 말한다).
    Shell,
    /// 내려 딛기(고요한 사슴, 0270 D): 뒷발로 일어섰다 쿵 — 예고 끝에 몸 둘레 원판(`STOMP_R`, 받지 못한다 — 물러난다), 곧이어
    /// 딛은 자리에서 바라보는 쪽으로 뿌리 기둥 줄(`Roots`와 같은 길 — 옆으로 비킨다). 2단계는 세 줄 부채꼴(`root_lines`).
    Stomp,
}

/// 바닥 예고 모양(렌더가 그린다).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum TeleShape {
    Disc {
        r: f32,
    },
    Sector {
        r: f32,
        arc: f32,
    },
    Lane {
        len: f32,
        w: f32,
    },
    Ring {
        r: f32,
    },
    /// 줄지은 원(0133 뿌리 기둥): 바라보는 쪽으로 `start`부터 `n`개, 반지름 `r`, 가운데 사이 `step` — 원 = 피할 것(0187).
    Row {
        n: u8,
        r: f32,
        step: f32,
        start: f32,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EState {
    /// 잠든 문지기(스테이지가 깨운다). 움직이지도 치지도 않는다.
    Dormant,
    /// 지도에 서 있는 적(0113)이 제자리에서 제 일을 한다 — 맞을 수는 있다(싸움에 낀 것). 월드가 알아차리면 쫓는다.
    Idle,
    /// 제자리에서 너무 멀어져 돌아가는 중(0113) — 닿으면 가득 차고 제자리로.
    Return,
    Chase,
    /// 공격 예고(`Enemy::atk`). 다 차면 친다.
    Tele {
        t: f32,
    },
    Swing {
        t: f32,
    },
    /// 돌진 중(방향은 예고 끝에 고정).
    Charge {
        t: f32,
        dir: Vec3,
    },
    /// 뿌리 파동이 퍼지는 중.
    Wave {
        t: f32,
    },
    Recover {
        t: f32,
    },
    /// 보스 2단계 전환(0133): 체력 반에서 하던 공격을 멈추고 `RISE_TIME` 동안 맞지 않는다 — `RISE_BURST`에 둘레를 밀쳐낸다.
    Rise {
        t: f32,
    },
    /// 휘청(CC).
    Stagger {
        t: f32,
        dur: f32,
    },
    Dead,
}

/// 이번 공격의 박자(0128).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tempo {
    Normal,
    /// 예고가 짧다(`FAST_TELE`, 바닥 `TELE_FLOOR`).
    Fast,
    /// 정점에서 이만큼(초) 더 버틴다 — 들어 올림은 같다.
    Delayed(f32),
    /// 연속 공격의 이어지는 타: 예고 배율.
    Chain(f32),
}

/// 박자가 바뀐 공격의 보이는 표지(0289 4 — 사장 "동일한 공격모션이라면 늘 해당 박자를 지켜야한다. … 속이는 박자 여도 그 힌트가 눈에
/// 보여야 한다"): 같은 몸짓 · 같은 예고 모양이 다른 박자로 올 때만 붙는다. 늦음 = 지연(정점에서 더 버틴다) · 연속의 긴 간격,
/// 빠름 = 빠른 변형 · 연속의 짧은 간격. 렌더는 예고 첫 틱부터 바닥 예고에 덧그린다(늦음 = 안쪽 테 하나 더, 빠름 = 테를 가로지르는 짧은 금).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BeatCue {
    Late,
    Quick,
}

pub struct Enemy {
    pub kind: Kind,
    pub pos: Vec3,
    pub prev: Vec3,
    pub facing: f32,
    pub hp: i32,
    pub max_hp: i32,
    pub boss: bool,
    pub radius: f32,
    pub height: f32,
    pub state: EState,
    /// 지금(또는 마지막) 공격.
    pub atk: Atk,
    /// 공격 횟수(문지기 패턴 돌리기).
    pub atk_count: u32,
    /// 체력 반 아래로 깨어났다(문지기 — 핵이 밝아지고 빨라진다).
    pub roused: bool,
    /// 잠에서 깨어나는 중(0149 — 스테이지가 켠다): 아직 맞지도 움직이지도 않지만 **락온에는 잡힌다**. 깨어나는 2초 동안
    /// 보스가 락온 후보에서 빠져, 락온을 누르면 범위 안의 엉뚱한 적이 잡혔다(사장 2026-11-11).
    pub waking: bool,
    /// 이번 고리들 가운데 이미 맞힌 것(울림 고리 0125 — 고리마다 한 번).
    pub rings_hit: u8,
    /// 이번 돌진·파동이 이미 맞혔다(한 번만).
    pub landed: bool,
    pub hurt: f32,
    /// 이번 틱에 방랑자의 무엇에 맞았다(0270 B — 얼음 깨기·흡수가 다음 `tick_ails`에서 읽고 지운다). `struck`만 세운다.
    pub struck_now: bool,
    pub knock: Vec3,
    /// 마지막으로 맞은 스윙 번호(한 스윙에 한 번만).
    pub hit_by: u32,
    /// 땅 돌리기로 쏟아지는 중 — 이때 벽에 부딪히면 벽 쿵(한 번).
    pub spilling: bool,
    /// 큰 기술(0151)로 쏟긴 동안: 벽·기둥에 박히면 `spill.slam dmg`에 더해지는 피해. 쏟김이 끝나면 0.
    pub slam_bonus: i32,
    /// 휘청 몸짓(렌더가 기울인다).
    pub sway: Vec3,
    pub sway_t: f32,
    /// 걸어 당겨지는 중(0277 — 낫): 남은 초(`weapons::PULL_SHOW`에서 0으로) — 렌더가 방랑자와 이 적을 덩굴로 잇는다. 그림만 읽는다.
    pub tug: f32,
    /// 죽은 뒤 지난 초(렌더가 쓰러뜨리고 지운다).
    /// 잔불을 떨궜나(0064 M1 — 쓰러진 틱에 한 번).
    pub dropped: bool,
    pub dead_t: f32,
    /// 터져 사라졌나(0346 — 포자 버섯): 쓰러진 것이 아니다. 몸이 남지 않는다(렌더가 그리지 않는다).
    pub popped: bool,
    /// 안개 너머로도 방랑자를 안다(0382): 안개의 안과 밖은 서로 보이지 않는데(`World::veiled`), 그 사이에 맞았으면 친 쪽을
    /// 안다 — 쫓기를 이어 간다. 안개가 둘을 가르지 않게 되면 지운다(월드 `enemy_ways`).
    pub fog_wise: bool,
    /// 벽이 방랑자를 가린다(0384 12차 QA — 월드 `enemy_ways`가 틱마다, 멀리 가는 고리를 가진 종만): 줄을 쥔 몸 · 소리 삼키는
    /// 달팽이의 고리는 벽 너머를 치지 않고, 줄을 쥔 몸은 가려지면 그 자리에서 치지 않고 돌아가는 길을 걷는다.
    pub walled: bool,
    /// 수레에 타고 있다(0347 — 광차 탄 것, 월드가 태운다 `World::mount`): 제 발로 걷지도 치지도 않는다 — 자리와 보는 쪽은 수레가
    /// 정한다(`World::tick_carts`). 휘청이면 월드가 내린다(수레가 뒤집힌다) — 그 뒤로는 종의 수 그대로.
    pub riding: bool,
    /// 패링당해 드러난 남은 초(0025) — 이동안 맞는 한 대가 치명타.
    pub exposed: f32,
    /// 자세 막대(0051 · 0055 — `Stance`).
    pub stance: Stance,
    /// 높낮이(0043): 곧게 못 가면 월드가 주는 다음 칸 가운데(거리 지도) — 그쪽으로 걷고 공격을 고르지 않는다.
    pub way: Option<Vec3>,
    /// 돌진의 길이·닿는 때(2026-11-06 · 0076 — `Charge`).
    pub charge: Charge,
    /// 떼 퍼지기(0076): 곁의 적에게서 비키는 쪽(월드가 매 틱 준다) — 한 줄로 늘어서지 않고 둘러싼다.
    pub spread: Vec3,
    /// 엘리트(0112): 성질. 없으면 보통 개체 — "엘리트인가"(체력 · 몸 · 잔불 · 박자)는 이 칸 하나가 정한다.
    pub elite: Option<Affix>,
    /// 겹친 둘째 성질(0392 6절 — 뿌리 아래의 엘리트): `elite`가 있을 때만 찬다. 성질을 묻는 곳은 칸을 보지 않고 `Enemy::has` ·
    /// `Enemy::affixes`로 읽는다.
    pub elite_also: Option<Affix>,
    /// 구역 등급(0112, 1부터 — 스테이지가 세울 때 `set_tier`).
    pub tier: u8,
    /// 갈라져 나온 작은 것(0341 — 갈라지는 엘리트가 쓰러진 자리에서): 몸이 `SPLIT_SCALE`배, 잔불 · 아이템을 떨구지 않는다.
    pub brood: bool,
    /// 부르는 엘리트(0341)의 부름: 맞은 뒤 지난 초(0 = 부르려 하지 않는다 — `CALL_WINDUP`에 닿으면 월드가 깨운다) · 다시 부르기까지
    /// 남은 초.
    pub call: f32,
    pub call_rest: f32,
    /// 심은 자리(꼬투리, 0120)·다시 깡충 물러나기까지 남은 초.
    pub plant_at: Option<Vec3>,
    pub hop_cd: f32,
    /// 청소자(0120 — 마을의 잔재, 0116 ECO-10): 보고도 덤비지 않고 제자리에서 먹는다(먹으면 체력이 찬다). 맞거나 곁의 동료가 싸우면 싸운다.
    pub docile: bool,
    pub eat_t: f32,
    /// 청소자가 먹는 자리를 옮기는 시계·몇째 자리(0242 — 사장 설문 2-3 "너무 고정적으로 서 있다").
    pub graze_t: f32,
    pub graze_n: u32,
    /// 공격의 박자(0112 되풀이 · 0128 박자 변주 — `Rhythm`).
    pub rhythm: Rhythm,
    /// 2단계 전환을 시작한 체력(0133) — 전환 동안 이 아래로 깎이지 않는다.
    pub rise_hp: i32,
    /// 3단계(0208 — 권양지기): 사슬이 끊겨 끈 없이 쫓는다. 체력 넷에 하나 아래에서 한 번(두 번째 `Rise`).
    pub unchained: bool,
    /// 처음 선 자리(0208 — 사슬에 묶인 권양지기의 끈 가운데).
    pub anchor: Vec3,
    /// 2단계 잇기(0133): 돌진 끝에 곧장 이은 공격을 이미 했다(한 번만, 다음에 새로 고를 때 풀린다).
    pub linked: bool,
    pub cued: bool,
    pub dice: u32,
    pub steady: bool,
    /// 지도에 서 있는 적의 제자리·바라보는 쪽(0113). 없으면(물결·시나리오) 처음부터 쫓는다.
    pub home: Option<(Vec3, f32)>,
    /// 턱을 뛰어오르거나 뛰어내리는 중(0100) — 그동안 몸은 포물선을 따라가고 생각하지도 치지도 않는다.
    pub hop: Option<Hop>,
    /// 스킬이 남긴 것(0158 G1 · 0214 — `Marks`).
    pub marks: Marks,
    /// 타입 상태(0223 V2 — 게이지·화상 겹·묶임·금·울림): 규칙은 `status.rs`, 번지는 일은 월드(`world/ail_tick.rs`).
    pub ail: crate::status::Ail,
    /// 등짐꾼의 짐이 깨졌다(0216 W2 — 자세 막대가 처음 깨질 때): 더는 밀고 오지 못하고 느리게 걷는다.
    pub load_lost: bool,
    /// 줄에 매달려 있다(0384 — 줄 매달이): 받아쳐 줄이 끊기면 거짓 — 그 뒤로는 땅의 적.
    pub rope: bool,
    /// 엮인 잔재(0386)의 엮임 — 무리의 가운데(이끄는 것)의 번호와 제 자리. 하나가 쓰러지면 월드가 풀어 `None`(`World::tick_bonds`).
    pub bond: Option<Bond>,
    /// 뿌리 들쥐(0386 6절)의 길 — 곁의 뿌리줄 하나(`World::seat_rat`가 단다). 없으면 제자리에 선다.
    pub rail: Option<Rail>,
    /// 실 거미(0388 6절)의 자리 — 곁의 실 하나(실벽 · 다리, `World::seat_spider`가 단다). 없으면 제자리에 선다.
    pub perch: Option<Perch>,
    /// 뿌리 손(0386)이 땅속에 든 남은 초(받아치면 `HAND_SUNK`): 그동안은 맞지도 락온되지도 않고 몸이 걸리지 않는다(`buried`).
    pub sink: f32,
    /// 줄을 놓았다(0384 — 줄을 쥔 몸): 2단계의 돌진이 줄을 놓고 나간다 — 줄 곁(`ROPE_LEN`)으로 걸어 돌아와 다시 쥘 때까지 참.
    pub regrip: bool,
    /// 소리 삼키는 달팽이(0384)가 제 판을 삼킨 수 — 차면(`SNAIL_GULPS`) 고리를 내뱉고 비운다(`begin`).
    pub gulps: u8,
    /// 천 쓴 것의 천이 벗겨졌다(0345 — 자세 막대가 처음 깨질 때): 그 뒤로는 앞도 막지 못한다(다시 쓰지 않는다).
    pub unveiled: bool,
    /// 집 속에 숨은 지 몇 초(집 진 집게, 0349 — `Atk::Shell`의 예고를 빌린다). 숨은 동안 밖에서 건 휘청(강타 · 스킬)은 틱 머리에서
    /// 이 시각의 숨기로 되돌린다 — 집은 자세가 깨져야만 열린다(`hidden`).
    pub hide: Option<f32>,
    /// 씨앗 공의 남은 체력(씨앗 굴리기, 0351 — 다른 종은 0): 앞에서 든 타는 이것을 깎는다(`ball_takes` · `hit_ball`). 0이 되면
    /// 공이 깨지고 2단계다(`break_ball`). 제 터로 돌아가 다시 엎드리면 새 공을 굴려 온다.
    pub ball: i32,
    /// 공이 이번에 깨진 자리(0351 — 월드가 가져가 싹을 틔우고 이끼먹이를 부른다: `World::tick_seeds`).
    pub seeded: Option<Vec3>,
    /// 공이 깨져 싹이 튼 자리와 그때의 월드 시각(0351 — 렌더가 싹을 그린다, 싸움이 끝나도 남는다).
    pub sprout: Option<(Vec3, f32)>,
    /// 마지막으로 머리를 내민 자리(고인 물의 뱀장어, 0352 — 다른 종은 없음): 2단계에는 여기서 `EEL_SHIFT` 넘게 떨어진 물가로 옮겨
    /// 나온다(`World::tick_eels`가 읽는다).
    pub rose: Option<Vec3>,
    /// 방랑자가 물에 들어서 있다(0352 — 월드가 틱마다 적어 준다: 뱀장어는 물속의 방랑자를 물지 않고 꼬리로만 쓴다).
    pub prey_wet: bool,
    /// 이번 물 뿜기에 이미 터진 원판 수(0352).
    pub spits: u8,
    /// 잠겨 헤엄치다 막혔나(0352): 지난 틱의 자리 · 거기서 못 나아간 틱 수(`EEL_STUCK_TICKS`가 차면 그 자리에서 머리를 내민다).
    pub stalled: (Vec3, u8),
    /// 머리를 물 밖으로 내민 뒤 지난 초(0353 — 렌더만 읽는다: 내민 첫 순간 몸이 물 밑에서 솟는다). 잠긴 동안은 0.
    pub aired: f32,
    /// 땅속에 들었다(뿌리 뜯는 굴벌레, 0386 9절 5 — 다른 종은 없음): 들어간 굴 · 나올 굴을 고르기까지 남은 초. 나올 굴로 옮겨 흙이
    /// 솟는 예고 동안도 땅속이다(남은 초 0) — 솟구치는 틱에 걷힌다(`tick`의 끝: 쫓기 · 예고가 아니면 땅 위).
    pub delve: Option<Delve>,
    /// 이번에 땅 위로 나와 이미 물었다(굴벌레, 0386 9절 5): 그 뒤로는 방랑자가 곁에 있어도 굴로 간다. 굴에 들면 걷힌다.
    /// 실 먹는 좀벌레(0388 9절 5)는 거꾸로 — 지난 공격 뒤로 다리 하나를 이미 갉았다(참이면 다시 친다, 공격을 시작하면 걷힌다).
    pub gnawed: bool,
    /// 남는 불씨(0158 G2, 잔불 흩기 ㄴ): 지금 선 자리의 불티가 쓰러질 때 더 남기는 잔불 수(월드가 틱마다 적는다, 0 = 없음).
    pub kindled: u32,
    /// 끈(m, 0113 — 제자리에서 이만큼 넘게 멀어지면 돌아간다). 보통 `LEASH_RANGE`, 서막 숲의 잔재는 짧게(0262 — 해 보는 상대).
    pub leash: f32,
    /// 돌아가는 길(0338): (돌아가기 시작한 뒤 지난 초, 아직 체력 한 눈금이 못 된 회복의 나머지).
    pub retreat: (f32, f32),
    /// 필드 보스(0270 D — 종 표의 `field`): 제 터에 엎드려 기다리는 보스(`lie_in_wait`). 스테이지의 문지기 셈(`boss`만 보는
    /// 자리)에서 빠진다.
    pub field: bool,
    /// 기억의 자리(0392 5절 끝 · 9절 8)에 실로 다시 맺힌 문지기 — 지역의 `memories` 표의 자리. 몸 · 수는 제 종 그대로고, 제 방에
    /// 엎드려 기다리는 것은 필드 보스의 길을 빌린다(`field`도 참 — 스테이지의 문지기 셈에서 빠지고 띠가 뜬다). 다른 것: 방에
    /// 들어서야만 일어나고(스테이지가 깨운다), 방을 나서면 돌아가 엎드리고, 쓰러져도 아무것도 떨구지 않는다(`ember_worth` 0).
    pub memory: Option<u8>,
    /// 필드 보스가 일어선 만큼(0 = 다리를 접고 엎드림 … 1 = 다 섰다 — 렌더가 `wake` 동작의 진행으로): 깨어나는 동안 오르고
    /// (`waking`), 제자리로 돌아와 엎드리는 동안 내린다.
    pub stand: f32,
    /// 내려 딛기 2단계(0270 D)의 양옆 뿌리 줄 길이(m — 왼쪽·오른쪽, 월드가 벽·기둥 앞까지로 줄인다 `set_fan_room`).
    /// 가운데 줄은 `charge.len`.
    pub fan: [f32; 2],
    /// 쥔 것(0386 7절)의 손가락 다섯 — 마디마다 남은 닳음(0 = 펴졌다, 그 줄은 다시 끌지 않는다). 체력은 이 합이다
    /// (`wear_finger`). 다른 종은 모두 0.
    pub fingers: [i32; crate::tuning::GRASP_FINGERS],
    /// 쥔 것의 다음 당김까지 남은 초(월드가 센다 — 줄이 끄는 동안 · 휘청 · 전환 동안은 멈춘다) · 1단계에서 다음에 당길 손가락.
    pub grip: f32,
    pub grip_next: u8,
    /// 실 감긴 잔재(0388 6절)의 실과 바닥의 매듭 — 월드가 첫 틱에 놓는다(`tick_tethers`). 다른 종은 없음.
    pub tether: Option<Tether>,
    /// 마른 우물지기(0390 7절)의 양동이와 일(`enemy/bucket.rs` — 월드 `world/well.rs`가 옮긴다). 다른 종은 없음.
    pub bucket: Option<Bucket>,
    /// 수액 찾는 사슴벌레(0390 7절)의 큰턱(`enemy/jaws.rs` — 기둥은 월드 `world/sap.rs`). 다른 종은 없다.
    pub jaws: Option<Jaws>,
    /// 모으는 것(0388 6절)이 지금 끌어모으는 주검 — 맞으면 끊긴다(`struck`).
    pub gather: Option<Gather>,
    /// 모으는 것이 이 싸움에서 되세운 수(`GATHER_RAISES`까지).
    pub gathered: u8,
    /// 먼지 잔재(0390 6절)가 이번에 맞았다 — 월드가 먼지를 낸다(`World::tick_dust`) · 다시 낼 때까지 남은 초.
    pub dust_due: bool,
    pub dust_rest: f32,
    /// 뿌리벌레(0390 6절)의 목마름 — 월드가 옮긴다(`World::tick_grubs`).
    pub thirst: Thirst,
    /// 뿌리벌레가 맞았다 — 제자리로 돌아갈 때까지 물보다 방랑자를 먼저 쫓는다.
    pub spurred: bool,
    /// 뿌리벌레가 방랑자가 아니라 물에 끌려 일어났다 — 갈 물이 없어지면 제자리로 돌아간다.
    pub drawn: bool,
    /// 쓰러진 때(월드 시계의 초 — 잔불을 흩는 틱에 적는다): 모으는 것은 `GATHER_WINDOW` 안에 쓰러진 것만 되세운다.
    pub fell: Option<f32>,
    /// 모으는 것이 되세운 몸(0388 6절): 다시 쓰러져도 잔불을 남기지 않고, 그 자리는 다시 모으지 않는다.
    pub raised: bool,
    /// 다시 맺힌 매듭(0388 7절)의 몇째 매듭인가(0 ~ `KNOT_STRANDS` - 1 — `World::spawn`이 빈 자리 둘레에 세운다). 빈 자리의 몸과
    /// 다른 종은 없음.
    pub strand: Option<u8>,
}

/// 자세 막대(0051, PoE2 Heavy Stun — 0251 R10에서 묶음).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stance {
    /// 막대(0051, PoE2 Heavy Stun): 자세 피해로 차고, 다 차면 깨진다(휘청 + 드러남). 깬 뒤 `poise_lock`초는 안 찬다,
    /// 맞지 않은 지 `poise.delay s`가 지나면 줄어든다.
    pub poise: f32,
    pub lock: f32,
    pub idle: f32,
    /// 자세가 깨진 동안 남은 초 — 그동안 받는 피해 × `poise.break damage x`(폭딜 창, 0055). 막대가 찬 비율(HUD, 매 틱).
    pub broken: f32,
    pub frac: f32,
}

/// 돌진(2026-11-06 · 0076 — 0251 R10에서 묶음).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Charge {
    /// 돌진(2026-11-06): 돌진을 시작한 뒤 몸이 플레이어에 닿기까지의 초(예고를 굳힐 때 잰다, 길 밖이면 돌진 끝까지).
    /// 띠 예고의 채움이 예고 끝이 아니라 **닿는 순간**에 다 찬다 — 거리마다 박자가 달라 헷갈리지 않게.
    pub eta: f32,
    /// 돌진이 갈 수 있는 길이(m, 0076): 월드가 벽·기둥·턱까지 재어 준다(`nav::charge_room`). 기본은 끝까지(`charge_speed × charge_time`).
    /// 몸은 여기서 멈추고 예고 띠도 여기까지 — 띠가 벽을 뚫고 그려지는데 몸은 벽에서 멈추던 것.
    pub len: f32,
    /// 이번 틱에 돌진 예고가 아직 방향을 겨누고 있었다(월드가 길이·닿는 때를 다시 재라고).
    pub aim: bool,
}

/// 공격의 박자(0112 · 0128 — 0251 R10에서 묶음).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rhythm {
    /// 되풀이(0112): 이번 공격이 되풀이한 둘째 번인가.
    pub repeated: bool,
    /// 박자 변주(0128): 이번 공격의 박자, 연속 공격(켜졌나·다음 간격 차례), 페인트(바꿀 공격), 지연 소리를 냈나, 결정적 굴림, 변주 끔(시험).
    pub tempo: Tempo,
    pub chain_on: bool,
    pub chain_i: u8,
    pub feint: Option<Atk>,
}

impl Default for Rhythm {
    fn default() -> Self {
        Rhythm {
            repeated: false,
            tempo: Tempo::Normal,
            chain_on: false,
            chain_i: 0,
            feint: None,
        }
    }
}

/// 스킬이 남긴 것(0158 G1 · 0214 — 0251 R10에서 묶음).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Marks {
    /// 스킬이 남긴 것(0158 G1): 더 다치는 남은 초와 그 배(끌어모으기 맺음), 걷는 빠르기의 배(갈라진 땅 — 월드가 틱마다 적는다, 1 = 그대로).
    pub frail: f32,
    pub frail_mult: f32,
    pub slow: f32,
    /// 엉킨 뿌리(0214 패시브): 스킬에 맞아 느리게 걷는 남은 초.
    pub snare: f32,
    /// 묶는 뿌리(0214 뿌리 솟기 ㄴ): 걷지 못하는 남은 초.
    pub bind: f32,
    /// 오금(0274 ②b — 끝까지 당긴 화살): 느리게 걷는 남은 초(문지기도 — 묶임·기절과 같은 `ROOT_BOSS_SLOW`로 덜).
    pub hamstring: f32,
    /// 저주 새기기(0274 ⑥ — 완드): 저주의 표가 남은 초 — 표를 지닌 채 쓰러지면 둘레의 가까운 적에게 옮는다(`World::tick_embers`).
    pub hex: f32,
    /// 계약의 표(0274 ⑥ — 완드의 빈 손): 저주탄에 맞은 표가 남은 초 — 그동안 쓰러지면 친 손에 값이 돌아온다(빈 손일 때만).
    pub pact: f32,
}

impl Marks {
    /// 더 다치는 표지를 건다(끌어모으기 · 부채꼴의 맺음, 막아치기 · 빠지며 베기의 드러난 틈): 남은 초는 긴 쪽이 남고(다른 표지와
    /// 같다 — 짧은 것이 긴 것을 줄이지 않는다), 배는 이번 것(0278 R20 — 둘은 덮어쓰고 둘은 긴 쪽이던 것을 하나로).
    pub fn mark_frail(&mut self, secs: f32, mult: f32) {
        self.frail = self.frail.max(secs);
        self.frail_mult = mult;
    }
}

impl Default for Marks {
    fn default() -> Self {
        Marks {
            frail: 0.0,
            frail_mult: 1.0,
            slow: 1.0,
            snare: 0.0,
            bind: 0.0,
            hamstring: 0.0,
            hex: 0.0,
            pact: 0.0,
        }
    }
}

/// 엮인 잔재(0386)의 엮임: 무리의 가운데(이끄는 것 — `lead`, 가운데는 제 번호)와 제 자리(`side` — 가운데 0, 양끝 -1 · +1: 이끄는
/// 것의 바라보는 쪽에서 왼쪽 · 오른쪽으로 `BOUND_GAP`). 번호는 월드의 적 목록 번호다(지울 때 `World::reindex_enemies`가 당긴다).
/// 굴벌레(0386 9절 5)의 땅속: 들어간 굴(`from` — 나올 굴은 이것이 아니다)과 나올 굴을 고르기까지 남은 초(`left`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Delve {
    pub from: Vec3,
    pub left: f32,
}

/// 뿌리 들쥐의 길(0386 6절): 길로 받은 뿌리줄(월드의 번호 — 끌 때를 월드가 본다)의 꼬리 · 마디 · 반폭, 비키는 쪽, 지금 줄 밖에
/// 비켜 있나, 달리는 쪽(+1 = 마디 쪽).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rail {
    pub root: usize,
    pub tail: Vec3,
    pub knot: Vec3,
    pub half: f32,
    /// 줄 밖으로 뛰는 쪽: 줄 방향의 오른쪽(`(dir.z, 0, -dir.x)`)에 곱하는 ±1.
    pub side: f32,
    pub off: bool,
    pub run: f32,
}

impl Rail {
    /// 꼬리 → 마디 단위 벡터(바닥).
    pub fn dir(&self) -> Vec3 {
        vec3(self.knot.x - self.tail.x, 0.0, self.knot.z - self.tail.z).normalize_or(Vec3::X)
    }

    pub fn len(&self) -> f32 {
        vec2(self.knot.x - self.tail.x, self.knot.z - self.tail.z).length()
    }

    /// `p`를 줄의 가운데 줄에 내린 자리까지 꼬리에서 간 거리(m — 줄 안으로 자른다).
    pub fn along(&self, p: Vec3) -> f32 {
        vec3(p.x - self.tail.x, 0.0, p.z - self.tail.z)
            .dot(self.dir())
            .clamp(0.0, self.len())
    }

    /// 꼬리에서 `a` m 간 가운데 줄 위의 자리(높이는 마디의 것).
    pub fn at(&self, a: f32) -> Vec3 {
        let d = self.dir();
        vec3(self.tail.x + d.x * a, self.knot.y, self.tail.z + d.z * a)
    }

    /// 줄 밖으로 비키는 쪽(바닥의 단위 벡터 — `side`를 곱했다).
    pub fn aside(&self) -> Vec3 {
        let d = self.dir();
        vec3(d.z, 0.0, -d.x) * self.side
    }
}

/// 실 거미가 오가는 실(0388 6절 — 월드의 `seam` 번호).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Strand {
    Wall(usize),
    Bridge(usize),
    /// 물길의 물가(0390 6절 — `World::sluices`의 번호).
    Channel(usize),
}

/// 실 거미의 자리(0388 6절): 오가는 실 · 그 실의 길 위에서 간 몫(0 → 1) · 달리는 쪽(±1) · 길의 땅에서의 높이(m — 서 있는 벽의
/// 낯이면 `SPIDER_WALL_LIFT`, 누운 실이면 0) · 실을 타고 올라간 몫(0 = 길 위, 1 = 머리 위 `SPIDER_RISE` — 사라졌다) · 떠나는 중(실이
/// 예고를 시작했다 — 다 올라가기 전에는 내려오지 않는다).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Perch {
    pub on: Strand,
    pub s: f32,
    pub run: f32,
    pub lift: f32,
    pub up: f32,
    pub leaving: bool,
}

impl Perch {
    /// 사라졌다(다 올라갔다 — 그리지 않는다).
    pub fn gone(&self) -> bool {
        self.up >= 1.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bond {
    pub lead: usize,
    pub side: f32,
}

impl Bond {
    /// 이끄는 것인가(가운데).
    pub fn leads(&self) -> bool {
        self.side == 0.0
    }
}

/// 뛰기 한 번(0100): 어디서 어디로, 지난 초·걸리는 초·포물선 높이.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hop {
    pub from: Vec3,
    pub to: Vec3,
    pub t: f32,
    pub dur: f32,
    pub arc: f32,
}

impl Hop {
    /// 뛰어오르기는 조금 길고 높게(턱 위로 넘어가게), 뛰어내리기는 짧게.
    pub fn new(from: Vec3, to: Vec3) -> Hop {
        let up = (to.y - from.y).max(0.0);
        Hop {
            from,
            to,
            t: 0.0,
            dur: if up > 0.0 { 0.42 } else { 0.32 },
            arc: if up > 0.0 { 0.35 + up * 0.25 } else { 0.25 },
        }
    }

    /// 진행 `k`(0..1)의 자리: 옆으로는 곧게, 높이는 두 끝을 잇는 줄 + 포물선(가운데에서 `arc`), 오를 때는 일찍 올라선다.
    pub fn at(&self, k: f32) -> Vec3 {
        let k = k.clamp(0.0, 1.0);
        let up = self.to.y > self.from.y;
        // 오를 때는 높이가 먼저 오른다(턱 모서리에 발이 걸려 보이지 않게).
        let ky = if up {
            1.0 - (1.0 - k) * (1.0 - k)
        } else {
            k * k
        };
        let mut p = self.from.lerp(self.to, k);
        p.y = self.from.y + (self.to.y - self.from.y) * ky + self.arc * 4.0 * k * (1.0 - k);
        p
    }
}

/// 적의 공격이 풀린 순간의 꼴(0269 — 예고와 따로, 맞든 안 맞든 그 틱에 하나): 이펙트가 모양마다 다른 타격을 고른다.
/// 크기는 판정과 같은 값(그림이 판정보다 크게 말하지 않는다).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Blow {
    /// 몸 둘레 내려치기(`Smash`) — `r` = 닿는 거리.
    Around { r: f32 },
    /// 앞 부채꼴 내려치기(`Slam`) — `r` = 닿는 거리, `arc` = 벌어짐(°).
    Cone { r: f32, arc: f32 },
    /// 한 자리가 터진다(꼬투리가 심은 원판 `Plant`·종이 떨어진 자리 `Hurl`) — 자리는 몸이 아니라 그 자리.
    Spot { r: f32 },
    /// 돌진이 몸에 닿았거나(그 자리) 닿지 않고 멈췄다(멈춘 자리) — `Charge`.
    Ram,
    /// 땅을 쳐 고리가 퍼지기 시작한다(`Wave`·`Toll`) — `r` = 고리가 닿는 끝.
    Quake { r: f32 },
    /// 뿌리 기둥 줄이 솟기 시작한다(`Roots`) — `len` = 줄의 길이.
    Line { len: f32 },
    /// 갈고리가 날아가기 시작한다(`Hook`) — `len` = 닿는 끝.
    Hook { len: f32 },
    /// 종 조각을 던졌다(`Shards`).
    Volley,
}

/// 둘레 내려치기(`Atk::Smash`)가 닿는 반지름(몸 가운데부터): 종의 닿는 거리 — 집 진 집게(0349)만 집째 도는 둘레
/// (`HERMIT_SPIN_R` — 집게발 쓸기보다 넓다).
pub fn around_r(d: &Def) -> f32 {
    match d.behavior {
        Behavior::Hermit => crate::tuning::HERMIT_SPIN_R,
        // 고인 물의 뱀장어(0352): 꼬리 쓸기 — 물기보다 넓다.
        Behavior::Eel => crate::tuning::EEL_TAIL_R,
        // 이끼 덮인 문지기(0382): 2단계의 포자 뿜기 — 둘레 치기가 아니라 안개가 설 자리.
        Behavior::Mossward => crate::tuning::MOSS_PUFF_R,
        // 굴벌레(0386 9절 5): 굴에서 솟구치는 둘레.
        Behavior::Borer => crate::tuning::BORER_HEAVE_R,
        Behavior::Melee
        | Behavior::Moth
        | Behavior::Charger
        | Behavior::Warden
        | Behavior::Planter
        | Behavior::Bellkeeper
        | Behavior::Grazer
        | Behavior::Scurry
        | Behavior::Climb
        | Behavior::Overseer
        | Behavior::Stag
        | Behavior::Burster
        | Behavior::Tremor
        | Behavior::Hanger
        | Behavior::Bound
        | Behavior::Hand
        | Behavior::Grasp
        | Behavior::Ropeholder
        | Behavior::Snail
        | Behavior::Roller
        | Behavior::Strung
        | Behavior::Gather
        | Behavior::Dusty
        | Behavior::Thirsty
        | Behavior::Wellkeeper
        | Behavior::Beetle
        | Behavior::Holdfast
        | Behavior::Knot => d.reach,
    }
}

impl Blow {
    /// 이 공격이 풀릴 때의 꼴 — 공격이 아닌 수(껍질 `Shell`)만 없다. `_` 없는 match: 새 공격은 여기서 꼴을 정해야 컴파일된다.
    pub fn of(atk: Atk, d: &Def, reach: f32, len: f32) -> Option<Blow> {
        Some(match atk {
            Atk::Smash => Blow::Around { r: around_r(d) },
            Atk::Slam => Blow::Cone {
                r: d.reach,
                arc: d.arc,
            },
            Atk::Plant => Blow::Spot { r: d.plant_r },
            Atk::Hurl => Blow::Spot { r: HURL_R },
            Atk::Charge => Blow::Ram,
            Atk::Wave | Atk::Toll => Blow::Quake { r: reach },
            Atk::Roots => Blow::Line { len },
            Atk::Hook => Blow::Hook { len },
            Atk::Shards => Blow::Volley,
            // 내려 딛기(0270 D): 딛는 순간은 둘레 — 이어 솟는 뿌리 줄은 `Line`을 따로 말한다(`Enemy::tick`).
            Atk::Stomp => Blow::Around { r: STOMP_R },
            Atk::Shell => return None,
        })
    }
}

/// 한 틱의 결과(월드가 피해·이벤트로 바꾼다).
#[derive(Default, Debug, PartialEq)]
pub struct Out {
    /// 공격이 이번 틱에 풀렸다(0269) — 그 자리(바닥)와 꼴. 맞았나와 상관없다(`hit`은 따로).
    pub blow: Option<(Vec3, Blow)>,
    /// 지연 공격이 곧 풀린다(0128 — 앱이 소리를 낸다).
    pub release: bool,
    /// 플레이어를 쳤다.
    pub hit: bool,
    /// 이번 틱에 체력 반 아래로 깨어났다.
    pub roused: bool,
    /// 이번 틱에 던진 종 조각 수(0125 — 월드가 부채꼴로 날린다).
    pub shards: u8,
    /// 2단계 전환이 터졌다(0133 — 월드가 둘레의 방랑자를 밀어낸다).
    pub burst: bool,
    /// 갈고리가 방랑자를 걸었다(0208 — 월드가 몸 쪽으로 끌어당긴다, `hit`과 같이).
    pub pull: bool,
    /// 3단계(0208 권양지기): 이번 틱에 사슬이 끊겼다.
    pub unchained: bool,
}

impl Enemy {
    /// 청소자의 먹는 자리 옮기기(0242 — 이끼먹이의 `graze`와 다른 일): 머물기 `GRAZE_STAY`초 → 둘레의 다음 자리(제자리 기준, 몇째 자리로 정해진다 — 같은 판 = 같은 길)로 걷기.
    fn forage(&mut self, home: Vec3, speed: f32, dt: f32) {
        use crate::tuning::{GRAZE_R, GRAZE_SPEED, GRAZE_STAY};
        self.graze_t += dt;
        if self.graze_t < GRAZE_STAY {
            return;
        }
        let k = (self.graze_n as f32 * 2.399 + home.x * 0.71 + home.z * 0.37).sin_cos_d();
        let r = GRAZE_R * (0.4 + 0.6 * (self.graze_n as f32 * 1.7 + home.x).sin_d().abs());
        let to = home + vec3(k.0, 0.0, k.1) * r - self.pos;
        let to = vec3(to.x, 0.0, to.z);
        let l = to.length();
        if l <= 0.06 {
            self.graze_t = 0.0;
            self.graze_n = self.graze_n.wrapping_add(1);
            return;
        }
        self.turn_toward(to / l, 4.0, dt);
        self.pos += to / l * (speed * GRAZE_SPEED * dt).min(l);
    }

    pub fn new(kind: Kind, pos: Vec3) -> Enemy {
        let d = species::def(kind);
        Enemy {
            kind,
            pos,
            prev: pos,
            facing: 0.0,
            hp: d.hp,
            max_hp: d.hp,
            boss: d.boss,
            radius: d.radius,
            height: d.height,
            state: EState::Chase,
            atk: Atk::Smash,
            atk_count: 0,
            roused: false,
            waking: false,
            landed: false,
            rings_hit: 0,
            hurt: 0.0,
            struck_now: false,
            knock: Vec3::ZERO,
            hit_by: 0,
            spilling: false,
            slam_bonus: 0,
            sway: Vec3::ZERO,
            sway_t: 0.0,
            tug: 0.0,
            dead_t: 0.0,
            popped: false,
            fog_wise: false,
            walled: false,
            riding: false,
            dropped: false,
            exposed: 0.0,
            stance: Stance::default(),
            way: None,
            charge: Charge {
                eta: 0.0,
                len: d.charge_speed * d.charge_time,
                aim: false,
            },
            spread: Vec3::ZERO,
            hop: None,
            elite: None,
            elite_also: None,
            tier: 1,
            brood: false,
            call: 0.0,
            call_rest: 0.0,
            plant_at: None,
            hop_cd: 0.0,
            docile: false,
            eat_t: 0.0,
            graze_t: 0.0,
            graze_n: 0,
            rhythm: Rhythm::default(),
            rise_hp: 0,
            unchained: false,
            anchor: pos,
            linked: false,
            cued: false,
            dice: (pos.x.to_bits()
                ^ pos.z.to_bits().rotate_left(13)
                ^ (kind as u32).wrapping_mul(0x9E37_79B9))
                | 1,
            steady: false,
            home: None,
            marks: Marks::default(),
            ail: crate::status::Ail::default(),
            load_lost: false,
            rope: d.behavior == Behavior::Hanger,
            bond: None,
            rail: None,
            perch: None,
            sink: 0.0,
            regrip: false,
            gulps: 0,
            unveiled: false,
            hide: None,
            ball: Self::ball_of(kind),
            seeded: None,
            sprout: None,
            rose: None,
            prey_wet: false,
            spits: 0,
            stalled: (pos, 0),
            aired: 0.0,
            delve: None,
            gnawed: false,
            kindled: 0,
            leash: crate::tuning::LEASH_RANGE,
            retreat: (0.0, 0.0),
            field: d.field,
            memory: None,
            stand: 1.0,
            fan: [ROOTS_LEN; 2],
            fingers: if d.behavior == Behavior::Grasp {
                [crate::tuning::GRASP_KNOT_WEAR; crate::tuning::GRASP_FINGERS]
            } else {
                [0; crate::tuning::GRASP_FINGERS]
            },
            grip: crate::tuning::GRASP_FIRST_PULL,
            grip_next: 0,
            tether: None,
            bucket: (d.behavior == Behavior::Wellkeeper).then(Bucket::default),
            jaws: (d.behavior == Behavior::Beetle).then(Jaws::default),
            gather: None,
            gathered: 0,
            dust_due: false,
            dust_rest: 0.0,
            thirst: Thirst::Dry,
            spurred: false,
            drawn: false,
            fell: None,
            raised: false,
            strand: None,
        }
    }

    /// 필드 보스로 세운다(0270 D): 이 자리·이 쪽이 제 터 — 다리를 접고 엎드려 기다린다(`Dormant`: 맞지도, 락온·조준에 잡히지도
    /// 않는다). 방랑자가 다가오거나 치면 월드가 깨우고(`stir`), 터에서 멀리 달아나면 돌아와 다시 엎드린다(`tick`의 `Return`).
    pub fn lie_in_wait(&mut self, facing: f32) {
        self.home = Some((self.pos, facing));
        self.facing = facing;
        self.leash = crate::tuning::FIELD_LEASH;
        self.state = EState::Dormant;
        self.waking = false;
        self.stand = 0.0;
    }

    /// 기억의 자리의 문지기로 세운다(0392 9절 8): 지역의 표 `k`째 기억, 체력은 기억의 것(`MEMORY_HP` — 이 지역의 등급으로 맞춘 하나의
    /// 값: 앞 문지기 싸움의 반쯤), 제 방 한가운데에 엎드려 기다린다. 끈은 없다 — 방을 나섰는지는 스테이지가 본다.
    pub fn make_memory(&mut self, k: u8, facing: f32) {
        self.memory = Some(k);
        self.field = true;
        self.max_hp = crate::tuning::MEMORY_HP;
        self.hp = self.max_hp;
        self.lie_in_wait(facing);
        self.leash = f32::INFINITY;
    }

    /// 엎드린 필드 보스를 깨운다(0270 D): 일어서는 동안(`FIELD_WAKE`)은 아직 맞지 않지만 락온에는 잡힌다(`waking` — 0149).
    /// 이미 깨어나는 중·깨어 있으면 거짓.
    pub fn stir(&mut self) -> bool {
        if self.field && self.state == EState::Dormant && !self.waking {
            self.waking = true;
            true
        } else {
            false
        }
    }

    /// 종 조각의 고리로만 일어나는 필드 보스인가(0383 — 집 진 집게): 다가가거나 쏘아서는 일어나지 않는다. 고리가 숨은 집도 연다.
    pub fn bell_woken(&self) -> bool {
        self.field && self.def().behavior == Behavior::Hermit
    }

    /// 엎드려 기다리는 필드 보스인가(0270 D) — 일어서는 중은 아니다.
    pub fn lying(&self) -> bool {
        self.field && self.state == EState::Dormant && !self.waking
    }

    /// 지도에 세운다(0113): 이 자리·이 쪽이 제자리, 알아차리기 전엔 제 일(`Idle`).
    pub fn place(&mut self, facing: f32) {
        self.home = Some((self.pos, facing));
        self.facing = facing;
        self.state = EState::Idle;
    }

    /// 알아차렸다(0113): 제자리에 선 적이면 쫓기 시작. 이미 싸우는 중이면 그대로 — 돌아가는 중(0338)에도 그대로다:
    /// 제자리에 닿아야 다시 알아차린다(끈 끝에서 불러냈다 돌려보냈다 하며 깎지 못하게).
    pub fn notice(&mut self) -> bool {
        if self.harmless() {
            return false;
        }
        if self.state == EState::Idle {
            self.state = EState::Chase;
            true
        } else {
            false
        }
    }

    /// 쫓기를 그만두고 제자리로 돌아간다(0338 — 사장 2026-12-08 "제자리로 갈때까지 체력을 회복하며(무적) 제자리로 돌아간 후에
    /// 다시 어그로"): 그 순간부터 싸움 밖이다(`retreating` — 맞지 않고 락온 · 조준에 잡히지 않는다). 걸린 타입 상태 · 쌓인 자세도 걷힌다.
    pub fn give_up(&mut self) {
        self.state = EState::Return;
        self.retreat = (0.0, 0.0);
        self.ail = Default::default();
        self.stance.poise = 0.0;
    }

    /// 제자리로 돌아가는 중인가(0338) — 싸우지 않는 생물(이끼먹이)의 달아남은 아니다(같은 `Return`을 쓰지만 맞는다).
    pub fn retreating(&self) -> bool {
        self.state == EState::Return && !self.harmless()
    }

    /// 구역 등급(0112): 잡몹만 — 체력을 올림으로 키운다(자세·잔불은 등급을 보고 월드가 곱한다). 보스는 그대로.
    /// 올림은 옛 눈금으로(`tuning::scale_up`, 0158 N0 — 옛 3 × 1.5 → 5가 30 → 50, 눈금이 잘아져도 결과는 열 배 그대로).
    pub fn set_tier(&mut self, n: u8) {
        if self.boss {
            return;
        }
        let tier = n.max(1);
        if self.tier == tier {
            return;
        }
        self.tier = tier;
        // 늘 종 바탕에서 다시 센다(등급을 바꿔도 배율이 겹치지 않게, 엘리트면 엘리트 배율까지 — 엘리트 뒤에 불러도 같다).
        let mut hp = crate::tuning::scale_up(self.def().hp, crate::tuning::tier(tier).hp);
        if self.elite.is_some() {
            hp = crate::tuning::scale_up(hp, crate::tuning::ELITE_HP);
        }
        self.max_hp = hp;
        self.hp = self.max_hp;
    }

    /// 쓰러지면 떨구는 잔불(0064 M1): 종 값 × 구역 등급 배율(올림, 0112) × 엘리트 `ELITE_EMBERS` × 잔불 주머니의 배(`mul`,
    /// 반올림) + 불티 속에서 쓰러졌으면 남는 불씨(0158 G2).
    pub fn ember_worth(&self, mul: f32) -> u32 {
        let elite = if self.elite.is_some() {
            crate::tuning::ELITE_EMBERS
        } else {
            1
        };
        // 갈라져 나온 작은 것(0341)은 제 값이 없다 — 엘리트가 이미 냈다. 불티 속에서 남는 불씨만.
        if self.brood {
            return self.kindled;
        }
        // 다시 맺힌 기억(0392 9절 8)은 아무것도 떨구지 않는다 — 남는 불씨도.
        if self.memory.is_some() {
            return 0;
        }
        let base = (self.def().embers as f32 * crate::tuning::tier(self.tier).embers).ceil();
        (base * elite as f32 * mul).round() as u32 + self.kindled
    }

    /// 몸 그림의 배율: 엘리트 `ELITE_SCALE`, 갈라져 나온 작은 것 `SPLIT_SCALE`(0341), 부푸는 포자 버섯(0346) — 렌더가 읽는다(판정의 `radius` · `height`는
    /// 세울 때 이미 곱했다).
    pub fn body_scale(&self) -> f32 {
        let base = if self.elite.is_some() {
            crate::tuning::ELITE_SCALE
        } else if self.brood {
            crate::tuning::SPLIT_SCALE
        } else if self.def().behavior == Behavior::Scurry {
            // 뿌리 들쥐(0386 6절)는 이끼먹이의 몸을 줄여 그린다.
            crate::tuning::RAT_SCALE
        } else {
            1.0
        };
        // 터지는 것(0346)은 예고를 채운 만큼 부푼다.
        // 뿌리벌레(0390)는 마신 만큼 부푼다.
        base * (1.0 + crate::tuning::SPORE_SWELL * self.swell())
            * (1.0 + crate::tuning::GRUB_SWELL * self.soaked())
    }

    /// 갈라지는 엘리트(0341)가 쓰러진 자리에서 나오는 작은 것 하나: 같은 종 · 같은 등급, 체력 `SPLIT_HP`배(올림) · 몸 `SPLIT_SCALE`배.
    /// 어미의 제자리 · 끈을 물려받고(멀어지면 같이 돌아간다, 0338), `push` 쪽으로 튕겨 나와 한 번 쉰 뒤 쫓는다. 어미를 쓰러뜨린
    /// 스윙에는 맞지 않는다(`hit_by`).
    pub fn brood_of(parent: &Enemy, pos: Vec3, push: Vec3) -> Enemy {
        use crate::tuning::{SPLIT_HP, SPLIT_POP, SPLIT_SCALE};
        let mut en = Enemy::new(parent.kind, pos);
        en.set_tier(parent.tier);
        en.max_hp = crate::tuning::scale_up(en.max_hp, SPLIT_HP).max(1);
        en.hp = en.max_hp;
        en.radius *= SPLIT_SCALE;
        en.height *= SPLIT_SCALE;
        en.brood = true;
        en.facing = parent.facing;
        en.home = parent.home;
        en.leash = parent.leash;
        en.hit_by = parent.hit_by;
        en.knock = push * SPLIT_POP;
        en.state = EState::Recover { t: 0.0 };
        en
    }

    /// 이 성질을 가졌나(0392 6절 — 첫 칸이든 겹친 둘째 칸이든). 성질마다의 규칙 · 그림은 모두 이것으로 묻는다.
    pub fn has(&self, affix: Affix) -> bool {
        self.elite == Some(affix) || self.elite_also == Some(affix)
    }

    /// 가진 성질들(첫 칸 · 둘째 칸의 차례 — 발밑 표지 · 도감이 이 차례로 읽는다).
    pub fn affixes(&self) -> impl Iterator<Item = Affix> {
        self.elite.into_iter().chain(self.elite_also)
    }

    /// 엘리트로(0112): 체력 × `ELITE_HP`(올림), 몸 × `ELITE_SCALE`, 성질 하나. 보스는 엘리트가 되지 않는다.
    /// 이미 엘리트면(0392 6절) 성질만 둘째 칸에 겹친다 — 체력 · 몸은 **한 번만** 오른다(잔불 · 박자도 `elite` 한 칸이 정한다).
    /// 이미 가진 성질과 셋째 성질은 받지 않는다(칸은 둘).
    pub fn make_elite(&mut self, affix: Affix) {
        if self.boss {
            return;
        }
        if self.elite.is_some() {
            if self.elite_also.is_none() && !self.has(affix) {
                self.elite_also = Some(affix);
            }
            return;
        }
        use crate::tuning::{ELITE_HP, ELITE_SCALE};
        self.elite = Some(affix);
        self.max_hp = crate::tuning::scale_up(self.max_hp, ELITE_HP);
        self.hp = self.max_hp;
        self.radius *= ELITE_SCALE;
        self.height *= ELITE_SCALE;
    }

    /// 공격이 끝난 뒤: 되풀이(0112)면 한 번 더 같은 공격을 예고부터, 아니면 쉰다.
    fn after_attack(&mut self) -> EState {
        // 연속 공격(0128): 같은 공격이 고르지 않은 간격으로 더(굴림 없이 — 묶음 안에서는 간격이 박자다).
        let gaps = self.rhythm().gaps;
        if self.rhythm.chain_on && (self.rhythm.chain_i as usize) < gaps.len() {
            let m = gaps[self.rhythm.chain_i as usize];
            self.rhythm.chain_i += 1;
            let atk = self.atk;
            self.begin(atk);
            self.rhythm.tempo = Tempo::Chain(m);
            return self.state;
        }
        self.rhythm.chain_on = false;
        // 굴벌레(0386 9절 5): 굴에서 솟구치면(둘레) 곧장 뿌리를 갉으며 돌진한다(받아친다) — 단계와 상관없이 늘.
        if self.erupts() {
            self.start(Atk::Charge);
            return self.state;
        }
        // 2단계 잇기(0133): 돌진이 끝나면 쉬지 않고 곧장 한 수 더(문지기 = 앞 내려치기, 종지기 = 울림 고리) — 한 번만.
        if let Some(next) = self.link_after() {
            self.linked = true;
            self.start(next);
            return self.state;
        }
        if self.has(Affix::Repeating) && !self.rhythm.repeated {
            self.rhythm.repeated = true;
            let atk = self.atk;
            self.start(atk);
            self.state
        } else {
            self.rhythm.repeated = false;
            EState::Recover { t: 0.0 }
        }
    }

    pub fn def(&self) -> &'static Def {
        species::def(self.kind)
    }

    /// 2단계(0133)에서 돌진 끝에 곧장 이을 공격(없으면 None — 1단계, 보스 아님, 이미 이었음).
    fn link_after(&self) -> Option<Atk> {
        if !(self.boss && self.roused) || self.linked {
            return None;
        }
        match (self.def().behavior, self.atk) {
            (Behavior::Warden, Atk::Charge) => Some(Atk::Slam),
            (Behavior::Bellkeeper, Atk::Charge) => Some(Atk::Toll),
            // 이끼 덮인 문지기(0185): 쓸기 뒤 곧장 돌진.
            (Behavior::Mossward, Atk::Slam) => Some(Atk::Charge),
            // 고요한 사슴(0270 D): 돌진 끝에 돌아서 한 번 더.
            (Behavior::Stag, Atk::Charge) => Some(Atk::Charge),
            // 씨앗 굴리기(0351): 공을 잃은 뒤의 짧은 돌진을 한 번 더 잇는다(2단계는 공이 깨져야 온다).
            (Behavior::Roller, Atk::Charge) => Some(Atk::Charge),
            // 굴벌레(0386 9절 5): 솟구쳐 갉으며 돌진한 끝에 돌아서 한 번 더.
            (Behavior::Borer, Atk::Charge) => Some(Atk::Charge),
            // 실 먹는 좀벌레(0388 7절): 미끄러진 끝에 돌아서 한 번 더.
            (Behavior::Moth, Atk::Charge) => Some(Atk::Charge),
            _ => None,
        }
    }

    /// 2단계 전환 중(0133) — 맞지 않는다(튕긴다), 자세도 안 쌓인다.
    pub fn rising(&self) -> bool {
        matches!(self.state, EState::Rise { .. })
    }

    /// 방랑자의 무엇(타·탄·스킬·수레)에 맞았다: 흰 번쩍임(`hurt`)과 이번 틱의 표지(0270 B). 맞는 길은 모두 이것을 부른다.
    pub fn struck(&mut self) {
        self.hurt = 0.15;
        self.struck_now = true;
        // 모으는 것(0388 6절): 맞으면 모으던 실이 끊긴다(그 자리는 아직 남아 다시 모을 수 있다).
        self.gather = None;
        // 먼지 잔재(0390 6절): 맞으면 먼지가 인다 — 낼지 말지(사이 · 물길 위)는 월드가 정한다.
        self.dust_due = self.dusty();
        // 뿌리벌레(0390 6절): 맞으면 마시기를 그만두고 방랑자를 먼저 쫓는다. 이미 다 마신 몸은 그대로 부풀어 있다.
        if self.thirsty() && self.thirst != Thirst::Full {
            self.thirst = Thirst::Dry;
            self.fit_swell();
            self.spurred = true;
        }
        // 부르는 엘리트(0341): 맞으면 부르기 시작한다(쉬는 중 · 이미 부르는 중이 아니면) — 깨우는 일은 월드(`tick_calls`).
        if self.has(Affix::Calling) && self.call == 0.0 && self.call_rest <= 0.0 {
            self.call = f32::MIN_POSITIVE;
        }
    }

    /// 부르는 엘리트(0341)의 한 틱: 부르는 중이면 시계가 가고, 다 차면 참(월드가 깨운다). 휘청이거나 돌아가는 중이면 끊긴다.
    pub fn tick_call(&mut self, dt: f32) -> bool {
        use crate::tuning::{CALL_REST, CALL_WINDUP};
        self.call_rest = (self.call_rest - dt).max(0.0);
        if self.call == 0.0 {
            return false;
        }
        if !self.alive() {
            self.call = 0.0;
            return false;
        }
        if matches!(self.state, EState::Stagger { .. }) || self.retreating() {
            self.call = 0.0;
            self.call_rest = CALL_REST;
            return false;
        }
        self.call += dt;
        if self.call >= CALL_WINDUP {
            self.call = 0.0;
            self.call_rest = CALL_REST;
            true
        } else {
            false
        }
    }

    /// 부름이 찬 만큼(0 = 부르지 않는다 … 1 = 부른다) — 렌더의 머리 위 종이 읽는다.
    pub fn calling(&self) -> f32 {
        (self.call / crate::tuning::CALL_WINDUP).clamp(0.0, 1.0)
    }

    pub fn alive(&self) -> bool {
        self.state != EState::Dead
    }

    /// 이 적이 방랑자에게 주는 한 대(0289 1 — 사장 "잡몹들 데미지가 너무 강력함.."): 문지기 · 필드 보스 · 정예는 한 눈금(`HP_UNIT`),
    /// 보통 잡몹은 `MOB_BLOW` — 높은 등급(`TIER_HEAVY_HITS`, 0112)이면 둘 다 두 배. 맞는 한 자리(`wanderer_takes_hit`)가 이것을 받는다.
    pub fn blow(&self) -> i32 {
        use crate::tuning::{HP_UNIT, MOB_BLOW, TIER_HEAVY_HITS};
        let heavy = if self.tier >= TIER_HEAVY_HITS { 2 } else { 1 };
        // 뿌리 손(0386)의 잡기는 작은 한 대 — 등급으로 커지지 않는다(잡혀 못 움직이는 것이 몫이다).
        if self.embedded() && self.elite.is_none() {
            return crate::tuning::HAND_BLOW;
        }
        // 모으는 것(0388 6절)의 할퀴기는 약하다 — 등급으로 커지지 않는다(먼저 칠 것은 되세우기다).
        if self.gathers() && self.elite.is_none() {
            return crate::tuning::GATHER_BLOW;
        }
        if self.boss || self.elite.is_some() {
            HP_UNIT * heavy
        } else {
            MOB_BLOW * heavy
        }
    }

    /// 싸움에 끼어 있나 — 잠든 적(`Dormant`)은 몸은 있어도(부딪힘) 맞지도, 락온·조준·땅 돌리기에 잡히지도 않는다.
    /// 제자리로 돌아가는 적(0338 — `retreating`)도 같다: 닿을 때까지 싸움 밖.
    /// 물속에 잠긴 뱀장어(0352 — `dived`)도 같다: 머리를 내민 동안만 싸움에 낀다.
    pub fn active(&self) -> bool {
        !matches!(self.state, EState::Dead | EState::Dormant)
            && !self.retreating()
            && !self.dived()
            && !self.delved()
            && !self.hung()
            && !self.buried()
            && !self.aloft()
    }

    /// 도감이 이 몸을 볼 수 있나(0130 · Stage 7 QA 6단계 ④): 싸우는 적은 깨어나 싸움에 든 동안(`active` · 물 밑 · 땅속 `submerged`),
    /// 해 없는 생물(`harmless` — 이끼먹이 · 뿌리 들쥐 · 실 거미)은 상태와 상관없이 보이는 동안 — 벽 낯 · 실 위의 실 거미도 곁에서 보인다
    /// (다 올라가 사라진 때만 빼고). 쓰러진 것은 보지 않는다.
    pub fn observable(&self) -> bool {
        if !self.alive() {
            return false;
        }
        if self.harmless() {
            return !self.perch.is_some_and(|p| p.gone());
        }
        self.active() || self.submerged()
    }

    /// 실 거미(0388 6절)가 땅 위의 길에 있지 않다 — 서 있는 실벽의 낯에 있거나 실을 타고 올라가 있다: 맞지 않고 몸이 걸리지 않는다.
    pub fn aloft(&self) -> bool {
        self.perch.is_some_and(|p| p.up > 0.0 || p.lift > 0.0)
    }

    /// 바닥에 박혀 있나(0386 — 뿌리 손): 걷지 않고(빠르기 0) 밀리지 않고 뿌리에 끌리지 않는다 — 늘 처음 선 자리(`anchor`).
    /// 실 감긴 잔재인가(0388 6절): 몸은 피해를 반만 받고 휘청이지 않는다 — 바닥의 매듭을 끊으면 쓰러진다.
    pub fn strung(&self) -> bool {
        self.def().behavior == Behavior::Strung
    }

    /// 모으는 것인가(0388 6절): 갓 쓰러진 것의 자리로 가서 실을 모아 되세운다.
    pub fn gathers(&self) -> bool {
        self.def().behavior == Behavior::Gather
    }

    /// 먼지 잔재인가(0390 6절): 맞을 때마다 먼지가 인다.
    pub fn dusty(&self) -> bool {
        self.def().behavior == Behavior::Dusty
    }

    /// 물 찾는 뿌리벌레인가(0390 6절).
    pub fn thirsty(&self) -> bool {
        self.def().behavior == Behavior::Thirsty
    }

    /// 다 마셔 부푼 뿌리벌레인가(0390 6절): 느리고(`GRUB_FULL_SPEED`) 받는 피해가 준다(`GRUB_FULL_TAKE` — `world::hurt_by`).
    pub fn sated(&self) -> bool {
        self.thirst == Thirst::Full
    }

    /// 부푼 몫 0..1: 마시는 동안 차오르고 다 마시면 1(몸 그림 — `body_scale`).
    pub fn soaked(&self) -> f32 {
        match self.thirst {
            Thirst::Dry => 0.0,
            Thirst::Drink(t) => (t / crate::tuning::GRUB_DRINK).clamp(0.0, 1.0),
            Thirst::Full => 1.0,
        }
    }

    /// 부푼 만큼 판정도 커진다(그림의 배율 `body_scale`과 같은 몫) — 그림만 크면 몸을 친 칼이 빗나가고 서로 겹친다. 마신 몫이 바뀔 때마다.
    pub fn fit_swell(&mut self) {
        if self.thirsty() {
            let (d, k) = (self.def(), self.body_scale());
            self.radius = d.radius * k;
            self.height = d.height * k;
        }
    }

    /// 받아쳐 휘청일 때(0388 6절): 실 감긴 잔재면 매듭이 제자리에 멈추고(`STRUNG_HOLD`) 그 초만큼 휘청인다. 다른 종은 `None`.
    pub fn hold_knot(&mut self) -> Option<f32> {
        if !self.strung() {
            return None;
        }
        let hold = crate::tuning::STRUNG_HOLD;
        let facing = vec3(self.facing.sin_d(), 0.0, self.facing.cos_d());
        let pos = self.pos;
        self.tether
            .get_or_insert_with(|| Tether::new(pos, facing))
            .hold = hold;
        Some(hold)
    }

    /// 모으는 것이 되세운다(0388 6절): 체력 `GATHER_HP`로, 쓰러졌을 때 지니던 것(맞음 · 기울기 · 타입 · 표지 · 끈 …)은 다 걷고 숨을
    /// 고르는 데서 시작한다. 잔불은 이미 흩었으니(`dropped`) 다시 쓰러져도 남기지 않는다.
    pub fn raise_up(&mut self) {
        let mut up = Enemy::new(self.kind, self.pos);
        up.facing = self.facing;
        up.tier = self.tier;
        up.elite = self.elite;
        up.brood = self.brood;
        up.radius = self.radius;
        up.height = self.height;
        // 되세운 몸은 마른 몸이다.
        up.fit_swell();
        up.leash = self.leash;
        up.home = self.home;
        up.anchor = self.anchor;
        up.max_hp = self.max_hp;
        up.hp = ((self.max_hp as f32 * crate::tuning::GATHER_HP).ceil() as i32).max(1);
        up.dropped = self.dropped;
        up.state = EState::Recover { t: 0.0 };
        up.raised = true;
        *self = up;
    }

    pub fn embedded(&self) -> bool {
        self.def().behavior == Behavior::Hand
    }

    /// 쥔 것인가(0386 7절 — 여섯째 문지기).
    pub fn grasps(&self) -> bool {
        self.def().behavior == Behavior::Grasp
    }

    /// 움직이지 않는 몸인가: 바닥에 박힌 뿌리 손 · 바닥에서 솟은 쥔 것(0386) · 다시 맺힌 매듭의 빈 자리와 매듭(0388) · 놓지 못한
    /// 실의 곧은 뿌리와 마디(0392) — 밀리지
    /// 않고(넉백 0) 다른 적에게 밀리지도 않고 늘 처음 선 자리(`anchor`). 잡기 · 작은 한 대(`embedded`)와는 따로 묻는다.
    pub fn fixed(&self) -> bool {
        self.embedded() || self.grasps() || self.knots() || self.holdfast()
    }

    /// 쥔 것의 손바닥(0386 7절): 살아 있는 동안 어느 쪽에서 든 어떤 타도 튕긴다 — 체력 · 자세 · 타입이 들지 않는다(`world::hurt_by` ·
    /// `add_poise` · `afflict`, 손의 타 · 탄은 `Deflect`로 튕긴다). 닳는 것은 손가락 마디뿐이다(`wear_finger`).
    /// 다시 맺힌 매듭의 빈 자리(0388 7절 — 돌자리, 맞지 않는다)도 같은 길이다 — 깎이는 것은 둘레의 매듭 셋이다.
    /// 놓지 못한 실(0392 5절)의 곧은 뿌리와 마디도 — 무엇으로 쳐도 깎이지 않는다(줄어드는 것은 마디의 칸, 월드가 센다).
    pub fn palm(&self) -> bool {
        (self.grasps() || self.seat() || self.holdfast()) && self.alive()
    }

    /// 놓지 못한 실(0392 5절 — 아홉째 문지기)의 몸인가(곧은 뿌리든 마디든).
    pub fn holdfast(&self) -> bool {
        self.def().behavior == Behavior::Holdfast
    }

    /// 놓지 못한 실의 곧은 뿌리인가(0392 5절): 스테이지가 문지기로 드는 몸 — 띠는 남은 칸의 합(월드가 맞춘다), 맞지 않고(`palm`)
    /// 락온되지 않는다(잡히는 것은 쥐고 있는 마디). 지나온 수(고리 · 고리 둘 · 솟는 줄)는 월드가 건다(`act`).
    pub fn taproot(&self) -> bool {
        self.holdfast() && self.strand.is_none()
    }

    /// 놓지 못한 실의 마디인가(0392 5절): 뿌리 둘레에서 바닥을 쥔 굵은 가닥 — `hp` = 남은 칸(`HOLD_CELLS`에서 0까지).
    pub fn grip_knot(&self) -> bool {
        self.holdfast() && self.strand.is_some()
    }

    /// 놓지 못한 실의 마디 `k`가 서는 자리(0392 5절): 뿌리 `root`에서 `HOLD_SPREAD`, 대각선 네 쪽 — 첫째가 남동(들어서는 쪽의
    /// 오른편), 시계 반대로.
    pub fn grip_knot_at(k: u8, root: Vec3) -> Vec3 {
        let a = 45.0_f32.to_radians()
            + k as f32 * std::f32::consts::TAU / crate::tuning::HOLD_KNOTS as f32;
        let (sn, cs) = a.sin_cos_d();
        root + vec3(sn, 0.0, cs) * crate::tuning::HOLD_SPREAD
    }

    /// 놓지 못한 실의 마디 하나를 세운다(0392 5절): 쥐고 있으면 칸이 가득(`HOLD_CELLS`), 펴졌으면(`open`) 바닥에 놓인 채
    /// (살아 있지 않다 — 잔불 · 떨굼 없음). 뿌리가 잠들었으면 쥔 마디도 같이 잠든다.
    pub fn grip_knot_of(k: u8, root: Vec3, open: bool, dormant: bool) -> Enemy {
        let at = Enemy::grip_knot_at(k, root);
        let mut e = Enemy::new(Kind::Holdfast, at);
        e.strand = Some(k);
        e.max_hp = crate::tuning::HOLD_CELLS;
        e.hp = e.max_hp;
        e.radius = HOLD_KNOT_RADIUS;
        e.height = HOLD_KNOT_HEIGHT;
        // 뿌리를 등지고 선다(가닥은 밖으로 뻗는다).
        e.facing = (at.x - root.x).atan2_d(at.z - root.z);
        if open {
            e.unfold();
        } else if dormant {
            e.state = EState::Dormant;
        }
        e
    }

    /// 쥔 마디를 처음부터 한 칸 풀린 채 세운다(0392 5절 끝 · 9절 8 — 기억의 자리에서 이긴 기억의 몫). 칸의 수(`max_hp`)는 그대로라
    /// 띠에는 빈 칸 하나로 보인다. 펴진 마디에는 아무 일도 없다.
    pub fn start_loose(&mut self) {
        if self.grip_knot() && self.alive() {
            self.hp = self.max_hp - 1;
        }
    }

    /// 마디가 한 칸 풀린다(0392 5절 — 받아친 가닥 · 팽팽히 남은 가닥을 친 타): 남은 칸을 돌려준다. 풀린 칸은 되조이지 않는다 —
    /// 칸을 올리는 길은 싸움을 처음부터 세울 때(`grip_knot_of`)뿐이다.
    pub fn loosen(&mut self) -> i32 {
        if self.grip_knot() && self.alive() {
            self.struck();
            self.hp = (self.hp - 1).max(0);
        }
        self.hp
    }

    /// 마디가 펴진다(0392 5절 — 세 칸이 다 풀렸다): 쓰러짐이 아니라 바닥을 놓는 것 — 잔불 · 떨굼 · 쓰러뜨린 수가 없다.
    pub fn unfold(&mut self) {
        self.hp = 0;
        self.state = EState::Dead;
        self.dropped = true;
        self.knock = Vec3::ZERO;
    }

    /// 마디가 가닥을 뻗는다(0392 5절 — 당김, 월드가 건다): 방랑자 쪽(`toward`)으로 돌아서 길 예고(`Atk::Hook` — 띠, 받아칠 것)를
    /// 연다. 쥐고 있고 쫓는 중 · 쉬는 중일 때만 — 열었으면 참. 박자 변주는 없다.
    pub fn pull(&mut self, toward: Vec3) -> bool {
        if !self.grip_knot() || !matches!(self.state, EState::Chase | EState::Recover { .. }) {
            return false;
        }
        let to = vec3(toward.x - self.pos.x, 0.0, toward.z - self.pos.z);
        if to.length() > 1e-3 {
            self.facing = to.x.atan2_d(to.z);
        }
        self.begin(Atk::Hook);
        self.rhythm.tempo = Tempo::Normal;
        self.rhythm.feint = None;
        self.rhythm.chain_on = false;
        self.state = EState::Tele { t: 0.0 };
        true
    }

    /// 마디의 가닥이 지금 뻗어 있나 — 끝이 마디에서 몇 m인가(0392 5절): 날아가는 중이면 앞머리, 다 뻗은 뒤 쉬는 동안(월드가
    /// 팽팽한지 늘어졌는지 안다)은 끝까지. 그림과 팽팽한 가닥의 판정이 같이 쓴다.
    pub fn strand_reach(&self) -> Option<f32> {
        if !self.grip_knot() || self.atk != Atk::Hook {
            return None;
        }
        match self.state {
            EState::Wave { t } => {
                Some((self.radius + t * crate::tuning::HOOK_SPEED).min(self.charge.len))
            }
            EState::Recover { .. } | EState::Stagger { .. } => Some(self.charge.len),
            _ => None,
        }
    }

    /// 가닥이 걷힌다(0392 5절 — 팽팽한 가닥이 맞았거나 방랑자를 붙잡았다): 마디는 곧장 다음을 기다린다.
    pub fn slacken(&mut self) {
        if self.grip_knot() && self.alive() {
            self.state = EState::Chase;
        }
    }

    /// 곧은 뿌리가 지나온 수 하나를 건다(0392 5절 — 월드가 고른다): 퍼지는 고리(`Atk::Wave`) · 고리 둘(`Atk::Toll`) · 방랑자
    /// 쪽으로 솟는 줄(`Atk::Roots`). 쫓는 중 · 쉬는 중일 때만 — 걸었으면 참. 박자 변주 없이 처음 배운 그대로.
    pub fn act(&mut self, atk: Atk, toward: Vec3) -> bool {
        if !self.taproot() || !matches!(self.state, EState::Chase | EState::Recover { .. }) {
            return false;
        }
        let to = vec3(toward.x - self.pos.x, 0.0, toward.z - self.pos.z);
        if to.length() > 1e-3 {
            self.facing = to.x.atan2_d(to.z);
        }
        self.begin(atk);
        self.rhythm.tempo = Tempo::Normal;
        self.rhythm.feint = None;
        self.rhythm.chain_on = false;
        self.state = EState::Tele { t: 0.0 };
        true
    }

    /// 놓지 못한 실의 2단계(0392 5절 — 마디 둘이 펴진 순간): 다른 문지기의 전환과 같은 길(`Rise`)을 빌린다 — 둘레의 가닥이 한 번
    /// 조였다 풀리는 숨(터지는 틱에 곁의 방랑자가 피해 없이 밀려난다). 이미 2단계면 아무것도 안 한다.
    pub fn tighten(&mut self) {
        if self.taproot() && !self.roused && self.alive() {
            self.rouse();
        }
    }

    /// 마디 넷이 다 펴졌다(0392 5절): 실이 놓인다 — 쓰러짐이 아니라 놓임이지만 문지기를 이긴 것과 같다(`alive`가 거짓 → 스테이지의
    /// 여정 · 보상 · 기록은 다른 문지기와 같은 길, 쥔 것의 `unclasp` · 매듭의 `unravel`과 같은 꼴).
    pub fn let_go(&mut self) {
        self.hp = 0;
        self.state = EState::Dead;
        self.knock = Vec3::ZERO;
    }

    /// 다시 맺힌 매듭(0388 7절 — 일곱째 문지기)의 몸인가(빈 자리든 매듭이든).
    pub fn knots(&self) -> bool {
        self.def().behavior == Behavior::Knot
    }

    /// 다시 맺힌 매듭의 빈 자리인가(0388 7절): 스테이지가 문지기로 드는 몸 — 체력 띠는 매듭 셋의 합(월드가 맞춘다), 맞지 않고
    /// (`palm`) 락온되지 않는다. 스스로는 치지 않는다(2단계의 고리는 월드가 누른다 — `press`).
    pub fn seat(&self) -> bool {
        self.knots() && self.strand.is_none()
    }

    /// 다시 맺힌 매듭의 매듭 하나를 세운다(0388 7절): 빈 자리 `seat`에서 `KNOT_SPREAD`, 몇째(`k`)에 따라 120°씩 — 첫째가 북쪽(깊은
    /// 쪽). 체력은 `KNOT_HP`, 빈 자리를 바라본다. 빈 자리가 잠들었으면 같이 잠든다.
    pub fn strand_of(k: u8, seat: Vec3, dormant: bool) -> Enemy {
        use crate::tuning::{KNOT_HP, KNOT_SPREAD, KNOT_STRANDS};
        let a = 180.0_f32.to_radians() + k as f32 * std::f32::consts::TAU / KNOT_STRANDS as f32;
        let (sn, cs) = a.sin_cos_d();
        let at = seat + vec3(sn, 0.0, cs) * KNOT_SPREAD;
        let mut e = Enemy::new(Kind::Knot, at);
        e.strand = Some(k);
        e.hp = KNOT_HP;
        e.max_hp = KNOT_HP;
        e.facing = (seat.x - at.x).atan2_d(seat.z - at.z);
        if dormant {
            e.state = EState::Dormant;
        }
        e
    }

    /// 다시 맺힌 매듭의 2단계(0388 7절 — 첫 매듭이 끊긴 순간): 다른 문지기의 체력 반 전환과 같은 길(`Rise` — 맞지 않고 무릎 꿇는다).
    /// 빈 자리가 터지며 일어서고(`Rouse`), 남은 매듭은 소리 없이 같이 무릎 꿇는다(`tick_rise`). 이미 2단계면 아무것도 안 한다.
    pub fn retie(&mut self) {
        if self.knots() && !self.roused && self.alive() {
            self.rouse();
        }
    }

    /// 다시 맺힌 매듭이 다 끊겼다(0388 7절 · 10.5): 빈 자리의 실이 풀린다 — 쓰러짐이 아니라 풀림이지만 문지기를 이긴 것과 같다
    /// (`alive`가 거짓 → 스테이지의 핵 · 여정 · 보상 · 기록은 다른 문지기와 같은 길, 쥔 것의 `unclasp`과 같은 꼴).
    pub fn unravel(&mut self) {
        self.hp = 0;
        self.state = EState::Dead;
        self.knock = Vec3::ZERO;
    }

    /// 받아친 매듭의 휘청(0388 7절 — `KNOT_REEL`, 보스의 보통 휘청보다 길다: 그동안 더 깎인다). 매듭이 아니면 없음.
    pub fn reel(&self) -> Option<f32> {
        (self.knots() && self.strand.is_some()).then_some(crate::tuning::KNOT_REEL)
    }

    /// 쥔 것의 펴진 손가락 수(다른 종은 0).
    pub fn fingers_open(&self) -> usize {
        if !self.grasps() {
            return 0;
        }
        self.fingers.iter().filter(|&&w| w <= 0).count()
    }

    /// 쥔 것의 손가락 `i`가 아직 줄을 쥐고 있나.
    pub fn holds(&self, i: usize) -> bool {
        self.grasps() && self.fingers.get(i).is_some_and(|&w| w > 0)
    }

    /// 손가락 마디가 지금 닳나(0386 7절): 깨어 싸우는 동안만 — 잠든 동안 · 돌아가는 동안 · 2단계 전환 동안은 닳지 않는다.
    pub fn knots_wear(&self) -> bool {
        self.grasps() && self.active() && !self.rising()
    }

    /// 손가락 `i`의 마디를 `dmg`만큼 닳게 한다(0386 7절 — 칼끝 · 탄의 피해 그대로): 체력은 남은 닳음의 합. 이 타로 펴졌으면 참.
    /// 이미 펴진 손가락 · 닳지 않는 때(`knots_wear`)는 거짓.
    pub fn wear_finger(&mut self, i: usize, dmg: i32) -> bool {
        if !self.knots_wear() || !self.holds(i) {
            return false;
        }
        self.struck();
        self.fingers[i] = (self.fingers[i] - dmg.max(1)).max(0);
        self.hp = self.fingers.iter().sum();
        self.fingers[i] == 0
    }

    /// 쥔 것의 2단계(0386 7절 — 손가락이 `GRASP_ROUSE_OPEN`개 펴졌다): 다른 문지기의 체력 반 전환과 같은 길(`Rise` — 맞지 않고
    /// 터지며 일어선다). 이미 2단계면 아무것도 안 한다.
    pub fn clench(&mut self) {
        if self.grasps() && !self.roused && self.alive() {
            self.rouse();
        }
    }

    /// 쥔 것의 2단계 누르기(0386 7절): 손바닥이 바닥을 눌러 뿌리 고리를 올린다(`Atk::Wave` — 받지 못한다, 넘는다). 쫓는 중 · 쉬는
    /// 중일 때만(치는 중 · 휘청 · 전환은 끊지 않는다) — 눌렀으면 참. 박자 변주 없이 제 박자(줄의 예고와 함께 끝난다).
    pub fn press(&mut self) -> bool {
        // 다시 맺힌 매듭의 빈 자리(0388 7절 2단계)도 같은 길 — 빈 자리에서 고리가 퍼진다.
        if !(self.grasps() || self.seat())
            || !matches!(self.state, EState::Chase | EState::Recover { .. })
        {
            return false;
        }
        self.begin(Atk::Wave);
        self.rhythm.tempo = Tempo::Normal;
        self.rhythm.feint = None;
        self.rhythm.chain_on = false;
        self.state = EState::Tele { t: 0.0 };
        true
    }

    /// 마지막 손가락이 펴졌다(0386 7절 · 10.4): 빈 손이 바닥에 놓인다 — 쓰러짐이 아니라 놓음이지만, 문지기를 이긴 것과 같다
    /// (`alive`가 거짓 → 스테이지의 핵 · 여정 · 보상 · 기록은 다른 문지기와 같은 길). 렌더는 쓰러지는 몸 대신 누운 손을 남긴다.
    pub fn unclasp(&mut self) {
        self.hp = 0;
        self.fingers = [0; crate::tuning::GRASP_FINGERS];
        self.state = EState::Dead;
        self.knock = Vec3::ZERO;
    }

    /// 쥔 것을 처음으로(0386 7절 — 잠든 손 · 돌아간 손): 손가락은 다 쥐고 가득, 1단계, 첫 당김의 시계부터.
    pub fn regrip(&mut self) {
        if !self.grasps() || !self.alive() {
            return;
        }
        self.fingers = [crate::tuning::GRASP_KNOT_WEAR; crate::tuning::GRASP_FINGERS];
        self.hp = self.max_hp;
        self.roused = false;
        self.grip = crate::tuning::GRASP_FIRST_PULL;
        self.grip_next = 0;
    }

    /// 놓인 빈 손인가(0386 10.4 — 렌더가 쓰러짐 대신 누운 손을 그린다).
    pub fn released(&self) -> bool {
        // 놓인 실(0392 5절 — 빌린 몸이 쥔 것의 것이라 같은 그림을 탄다, 제 몸은 9절 10).
        (self.grasps() || self.taproot()) && !self.alive()
    }

    /// 땅속에 들었나(0386 — 받아친 뿌리 손, `sink`): 그동안은 어떤 타도 들지 않고(`active`가 거짓) 몸이 걸리지 않는다.
    pub fn buried(&self) -> bool {
        self.sink > 0.0
    }

    /// 친 것이 닿으면 방랑자를 붙잡나 — 붙잡으면 못 움직이는 초(월드가 밀림 대신 잡힘으로): 매달린 줄 매달이(0384 `HANG_HOLD`) ·
    /// 뿌리 손(0386 `HAND_HOLD`).
    pub fn grip(&self) -> Option<f32> {
        if self.rope {
            Some(crate::tuning::HANG_HOLD)
        } else if self.embedded() {
            Some(crate::tuning::HAND_HOLD)
        } else {
            None
        }
    }

    /// 받아쳐 땅속으로 들어간다(0386 — 뿌리 손): 박힌 것이면 참(`HAND_SUNK`초 — 휘청이는 길이도 같다, 월드).
    pub fn sink_in(&mut self) -> bool {
        if self.embedded() {
            self.sink = crate::tuning::HAND_SUNK;
        }
        self.embedded()
    }

    /// 천장의 줄에 매달려 올라가 있나(0384 — 줄 매달이): 줄이 있고 서 있거나 · 쫓거나 · 돌아가는 동안. 그동안은 어떤 타도 들지 않고
    /// (`active`가 거짓) 몸이 걸리지 않는다(아래를 지나간다). 잡으러 내려온 동안(예고 · 잡기 · 쉼 · 휘청)은 맞는다.
    pub fn hung(&self) -> bool {
        self.rope && matches!(self.state, EState::Idle | EState::Chase | EState::Return)
    }

    /// 받아쳐 줄이 끊긴다(0384 — 줄 매달이): 매달려 있었으면 참(떨어져 휘청이는 길이는 월드가 정한다 — `HANG_FALL`).
    pub fn cut_rope(&mut self) -> bool {
        std::mem::replace(&mut self.rope, false)
    }

    /// 소리 삼키는 달팽이(0384)가 제 판 위에 앉아 있나: 엎드린 자리(`home` — 판 가운데)에서 `SNAIL_SEAT_R` 안. 앉은 동안은 판을
    /// 삼키고(`World::tick_plate`) 단단하다(`World::hurt_by`).
    pub fn seated(&self) -> bool {
        self.def().behavior == Behavior::Snail
            && self.alive()
            && self.home.is_some_and(|(h, _)| {
                vec3(self.pos.x - h.x, 0.0, self.pos.z - h.z).length()
                    <= crate::tuning::SNAIL_SEAT_R
            })
    }

    /// 앉은 판이 뜨는 것을 삼켰다(0384): 싸우는 중이면 한 번 차오른다(엎드린 동안은 삼키기만 — 차지 않는다).
    pub fn swallow(&mut self) {
        if self.fighting() {
            self.gulps = self.gulps.saturating_add(1);
        }
    }

    /// 고리를 내뱉기까지 삼킬 수(0384): 2단계는 덜 삼키고 뱉는다.
    pub fn gulps_needed(&self) -> u8 {
        if self.roused {
            crate::tuning::SNAIL_GULPS_ROUSED
        } else {
            crate::tuning::SNAIL_GULPS
        }
    }

    /// 제 물 안에서만 사는 것인가(고인 물의 뱀장어, 0352): 걷지 않고 헤엄친다 — 월드가 머리를 내밀 자리를 정해 준다(`World::tick_eels`).
    pub fn swims(&self) -> bool {
        self.def().behavior == Behavior::Eel
    }

    /// 물속에 잠겼나(0352): 뱀장어는 쫓는 동안 잠겨 있다 — 어떤 타도 들지 않고(`active`가 거짓: 타 · 탄 · 스킬 · 타입이 다 이것을
    /// 본다) 새로 락온되지 않는다(걸려 있던 락온은 남는다 — 물결을 따라간다). 예고 · 치기 · 쉼 · 휘청 · 전환 동안은 머리가 나와 있다.
    pub fn dived(&self) -> bool {
        self.swims() && self.state == EState::Chase
    }

    /// 몸이 물 밑에 있어 그리지 않나(0352 — 렌더가 읽는다): 잠겼거나, 엎드려 기다리거나(일어서는 중에도), 제 터로 돌아가는 중.
    /// 그 동안은 등의 굽이와 물결만 보인다(`overlays::eel_backs`).
    /// 땅속의 굴벌레(0386 9절 5 — `delved`)도 몸이 바닥 밑에 있다: 그리지 않고 부딪히지 않는다(굴과 솟는 흙만 보인다).
    pub fn sunk(&self) -> bool {
        (self.swims() && matches!(self.state, EState::Chase | EState::Dormant | EState::Return))
            || self.delved()
    }

    /// 굴벌레(0386 9절 5 — `Behavior::Borer`)인가.
    pub fn bores(&self) -> bool {
        self.def().behavior == Behavior::Borer
    }

    /// 실 먹는 좀벌레(0388 9절 5 — `Behavior::Moth`)인가: 다리를 갉는다(`World::tick_moths`).
    pub fn gnaws(&self) -> bool {
        self.def().behavior == Behavior::Moth
    }

    /// 땅속에 있나(굴벌레, 0386 9절 5): 굴 사이를 지나는 동안과 나올 굴에 흙이 솟는 예고 동안. 0352 뱀장어의 잠김과 같은 틀 —
    /// 어떤 타도 들지 않고(`active`가 거짓) 새로 락온되지 않는다(걸려 있던 락온은 남는다 — 솟는 흙으로 옮겨 간다).
    pub fn delved(&self) -> bool {
        self.delve.is_some() && self.alive()
    }

    /// 물 밑이나 땅속에 있어 맞지 않아도 싸우는 중인가(0352 뱀장어의 잠김 · 0386 굴벌레의 땅속): 싸움 표시 · 체력 띠 · 걸어 둔
    /// 락온이 이것을 본다.
    pub fn submerged(&self) -> bool {
        self.dived() || self.delved()
    }

    /// 굴벌레가 나올 굴에서 솟구치려는 예고인가(0386 9절 5 — 둘레 원판 `Atk::Smash`, 아직 땅속): 받지 못한다(비킨다).
    pub fn erupts(&self) -> bool {
        self.bores() && self.atk == Atk::Smash
    }

    /// 굴벌레(0386 9절 5)가 굴 `hole`로 들어간다: 그 자리로 몸을 옮기고(평면만) 땅속의 초를 잰다(2단계는 짧다). 물었던 것은 걷힌다.
    pub fn delve_into(&mut self, hole: Vec3) {
        self.pos.x = hole.x;
        self.pos.z = hole.z;
        self.way = None;
        self.gnawed = false;
        self.knock = Vec3::ZERO;
        self.delve = Some(Delve {
            from: hole,
            left: if self.roused {
                crate::tuning::BORER_UNDER_ROUSED
            } else {
                crate::tuning::BORER_UNDER
            },
        });
    }

    /// 굴벌레(0386 9절 5)가 나올 굴 `hole` 밑으로 옮겨 흙이 솟는 예고를 연다(땅속 그대로 — 솟구치는 틱에 땅 위). 예고의 박자는 굴리지
    /// 않는다(언제 솟는지는 흙이 솟는 길이 그대로).
    pub fn erupt_at(&mut self, hole: Vec3) {
        self.pos.x = hole.x;
        self.pos.z = hole.z;
        self.prev = self.pos;
        self.way = None;
        if let Some(dv) = &mut self.delve {
            dv.from = hole;
            dv.left = 0.0;
        }
        self.linked = false;
        self.begin(Atk::Smash);
    }

    /// 몸을 그리지 않나(0353 — 렌더가 읽는다): 물 밑(`sunk`)이되, 엎드렸다 일어서는 동안(`stand` > 0)은 몸이 물에서 솟는 것을
    /// 그린다(모델의 `wake`).
    pub fn unseen(&self) -> bool {
        self.sunk() && !(self.state == EState::Dormant && self.stand > 0.0)
    }

    /// 고인 물의 뱀장어(0352)가 물고 쓸 수 있는 거리인가(머리를 내민 자리에서 방랑자까지).
    pub fn bites_at(&self, dist: f32) -> bool {
        dist <= self.def().reach - 0.3
    }

    /// 고인 물의 뱀장어(0352)의 한 번 뿜기: 무는 거리 밖의 방랑자에게는 원판 하나만 뿜고 다시 잠긴다 — 물가에서 도는 차례
    /// (물기 → 꼬리 → 세 번 뿜기)에는 세지 않는다. 방금 연 물 뿜기(`start(Atk::Plant)`)를 그렇게 고친다.
    pub(crate) fn spits_once(&mut self) {
        self.spits = crate::tuning::EEL_SPITS - 1;
        self.atk_count -= 1;
    }

    /// 꼬리로 둘레를 쓰는 중인가(0352 — 뱀장어의 `Atk::Smash`): 받지 못한다, 물러난다.
    pub fn sweeps(&self) -> bool {
        self.atk == Atk::Smash && self.swims()
    }

    /// 깨어 싸우는 중인가(0338): 싸움에 낀 적 가운데 아직 방랑자를 모르고 제자리에 선 것(`Idle`)과 싸우지 않는 생물은 뺀다 —
    /// 숄더뷰 시선 따라가기가 "싸움 중"을 이것으로 잰다(곁에 서 있기만 하는 적 때문에 꺼지지 않게).
    pub fn fighting(&self) -> bool {
        // 잠긴 뱀장어(0352) · 땅속의 굴벌레(0386)는 맞지 않아도 싸우는 중이다.
        (self.active() || self.submerged()) && !self.harmless() && self.state != EState::Idle
    }

    /// 락온에 잡히나(0149): 싸움에 낀 적 + 깨어나는 중인 잠든 적. 그냥 잠든 적은 아니다(싸울 것이 아직 아니다).
    pub fn lockable(&self) -> bool {
        // 다시 맺힌 매듭의 빈 자리(0388 7절)는 잡히지 않는다 — 둘레의 매듭 셋이 잡힌다.
        // 놓지 못한 실의 곧은 뿌리(0392 5절)도 — 쥐고 있는 마디가 잡힌다.
        !self.harmless()
            && !self.seat()
            && !self.taproot()
            && (self.active() || (self.waking && self.state == EState::Dormant))
    }

    /// 싸우지 않는 생명체(0185 — 이끼먹이): 맞을 수는 있어도 락온·알아차림·쫓기에 들지 않는다.
    pub fn harmless(&self) -> bool {
        matches!(
            self.def().behavior,
            Behavior::Grazer | Behavior::Scurry | Behavior::Climb
        )
    }

    pub fn facing_dir(&self) -> Vec3 {
        let (s, c) = self.facing.sin_cos_d();
        vec3(s, 0.0, c)
    }

    fn tele_mul(&self) -> f32 {
        if self.unchained {
            ROUSED_TELE * crate::tuning::UNCHAIN_TELE
        } else if self.roused {
            ROUSED_TELE
        } else {
            1.0
        }
    }

    /// 받아칠 공격이 방랑자에게 닿기까지 남은 초(0360 — 패링이 향할 적을 고른다): 받아칠 수 있는 공격(`parryable`)을 예고하거나
    /// 돌진하는 중이고, 방랑자가 그 공격이 닿는 자리(바닥 예고의 반지름 · 띠의 길이 — 몸 둘레가 들어 있다) + `slack` 안일 때만.
    /// 돌진은 예고 뒤 달려와 닿기까지(`charge.eta`)를 더한다. 피할 것(고리 · 줄지은 원)과 공격이 아닌 웅크림은 없다.
    pub fn parry_eta(&self, player: Vec3, slack: f32) -> Option<f32> {
        if !self.alive() || !self.active() || !self.parryable() {
            return None;
        }
        let left = match self.state {
            EState::Tele { .. } if self.atk == Atk::Shell => return None,
            EState::Tele { t: e } => {
                let run = if self.atk == Atk::Charge {
                    self.charge.eta
                } else {
                    0.0
                };
                (self.tele_dur() - e).max(0.0) + run
            }
            EState::Charge { t: e, .. } if !self.landed => (self.charge.eta - e).max(0.0),
            _ => return None,
        };
        let span = match self.tele_shape() {
            TeleShape::Disc { r } | TeleShape::Sector { r, .. } => r,
            TeleShape::Lane { len, .. } => len,
            TeleShape::Ring { .. } | TeleShape::Row { .. } => return None,
        };
        let d = vec3(player.x - self.pos.x, 0.0, player.z - self.pos.z).length();
        (d <= span + slack).then_some(left)
    }

    /// 패링으로 튕길 수 있는 공격인가(0025). 퍼지는 뿌리 파동은 못 받는다 — 피해야 한다(예고 고리 가운데 X, nail 0187).
    pub fn parryable(&self) -> bool {
        !matches!(
            self.atk,
            Atk::Wave | Atk::Plant | Atk::Toll | Atk::Roots | Atk::Hurl | Atk::Stomp
        ) && !self.bursts()
            && !self.erupts()
            && !self.puffs()
            && !self.spins()
            && !self.rolls()
            && !self.rams()
            && !self.sweeps()
    }

    /// 공을 앞세워 돌진하는 중인가(씨앗 굴리기, 0351 — 공이 있는 동안의 `Atk::Charge`): 받지 못한다, 옆으로 비킨다. 공을 잃은
    /// 뒤의 돌진은 받아친다.
    pub fn rolls(&self) -> bool {
        self.atk == Atk::Charge && self.balled()
    }

    /// 종이 굴리는 공의 체력(0351 — 씨앗 굴리기만).
    fn ball_of(kind: Kind) -> i32 {
        if kind == Kind::Roller {
            crate::tuning::SEED_BALL_HP
        } else {
            0
        }
    }

    /// 공을 굴리고 있나(0351).
    pub fn balled(&self) -> bool {
        self.ball > 0
    }

    /// 공의 가운데(0351 — 바닥 높이): 몸 가운데에서 바라보는 쪽으로 `SEED_BALL_FRONT`.
    pub fn ball_at(&self) -> Vec3 {
        self.pos + self.facing_dir() * crate::tuning::SEED_BALL_FRONT
    }

    /// 몸을 뒤로 물려 그리는 거리(0351 — 렌더가 읽는다, `now` = 월드의 시각): 씨앗이 있는 동안 `SEED_BODY_BACK`, 씨앗이
    /// 깨지면 `SEED_BODY_EASE`에 걸쳐 제자리로(싹이 돋은 시각부터 잰다).
    pub fn body_back(&self, now: f32) -> f32 {
        use crate::tuning::{SEED_BODY_BACK, SEED_BODY_EASE};
        if self.kind != Kind::Roller {
            0.0
        } else if self.balled() {
            SEED_BODY_BACK
        } else if let Some((_, born)) = self.sprout {
            SEED_BODY_BACK * (1.0 - (now - born) / SEED_BODY_EASE).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    /// 이 타를 공이 받나(0351): `from` = 적에게서 친 쪽으로의 방향. 공이 있고, 바라보는 쪽 `SEED_BALL_ARC` 안에서 든 타 — 엎드려
    /// 기다리는 동안 · 휘청이는 동안 · 자세가 깨진 동안은 아니다(받아친 차기 · 깨진 자세는 몸을 연다 — 등딱지 `guards`와 같은 꼴).
    pub fn ball_takes(&self, from: Vec3) -> bool {
        self.balled()
            && self.alive()
            && self.stance.broken <= 0.0
            && !matches!(self.state, EState::Stagger { .. } | EState::Dormant)
            && self.facing_dir().dot(from.normalize_or_zero())
                >= (crate::tuning::SEED_BALL_ARC * 0.5).to_radians().cos_d()
    }

    /// 공이 맞았다(0351): 공의 체력을 깎는다 — 이 타에 깨졌으면 참(공이 깨진 자리를 남기고 2단계로 넘어간다).
    pub fn hit_ball(&mut self, dmg: i32) -> bool {
        if !self.balled() {
            return false;
        }
        self.ball = (self.ball - dmg.max(0)).max(0);
        if self.ball == 0 {
            self.break_ball();
            true
        } else {
            false
        }
    }

    /// 씨앗이 깨진다(0351): 그 자리를 남기고(`seeded` — 월드가 싹을 틔운다), 하던 것을 버리고 나동그라져 길게 휘청인다
    /// (`SEED_SPILL` — 씨앗을 깬 값: 큰 틈). 일어서면 2단계다 — 이 보스의 2단계는 체력 반이 아니라 여기서 오고, 보스 공통의
    /// 전환(`Rise` — 맞지 않는 2초)은 거치지 않는다.
    pub fn break_ball(&mut self) {
        self.ball = 0;
        self.seeded = Some(self.ball_at());
        self.roused = true;
        self.state = EState::Stagger {
            t: 0.0,
            dur: crate::tuning::SEED_SPILL,
        };
        self.plant_at = None;
        self.rhythm.feint = None;
        self.rhythm.chain_on = false;
        self.knock = Vec3::ZERO;
    }

    /// 2단계 전환을 연다(0133): 하던 공격을 버리고 `RISE_TIME` 동안 무릎 꿇었다 터지며 일어선다.
    fn rouse(&mut self) {
        self.roused = true;
        // 전환은 살아서 맞는다 — 적어도 옛 한 칸(`HP_UNIT`).
        self.rise_hp = self.hp.max(crate::tuning::HP_UNIT);
        self.state = EState::Rise { t: 0.0 };
        self.plant_at = None;
        self.rhythm.feint = None;
        self.rhythm.chain_on = false;
        self.knock = Vec3::ZERO;
    }

    /// 씨앗이 깨져 나동그라진 휘청인가(0351 — 렌더가 읽는다: 길이가 `SEED_SPILL`인 씨앗 굴리기의 휘청).
    pub fn spilled(&self, dur: f32) -> bool {
        self.kind == Kind::Roller && (dur - crate::tuning::SEED_SPILL).abs() < 1e-3
    }

    /// 공째 벽에 박혔나(0351): 벽 · 기둥 · 턱 앞에서 끊긴 돌진(`set_charge_room`이 줄인 길이)의 끝 — 공이 있는 동안만.
    pub fn stuck(&self) -> bool {
        let d = self.def();
        self.rolls() && self.charge.len + 0.05 < d.charge_speed * d.charge_time
    }

    /// 집째 돌아 둘레를 치는 중인가(집 진 집게, 0349 — 숨기를 못 깼을 때의 `Atk::Smash`): 받지 못한다, 물러난다.
    pub fn spins(&self) -> bool {
        self.atk == Atk::Smash && self.def().behavior == Behavior::Hermit
    }

    /// 집 속에 숨었나(집 진 집게, 0349): 숨은 동안은 어느 쪽에서 든 어떤 타도 체력을 못 깎고(`world::hurt_by`) 타입도 안 걸린다
    /// (`world::afflict`) — 자세만 깎인다(`world::add_poise`가 `HERMIT_HIDE_POISE`배로). 자세가 깨지면 그 순간부터 숨은 것이 아니다.
    pub fn hidden(&self) -> bool {
        self.hide.is_some() && self.stance.broken <= 0.0 && self.alive()
    }

    /// 조각이 벌어지는 부채꼴(도): 종의 쓸기 각 — 집 진 집게(0349)는 쓸기는 넓고 던지기는 좁다(`HERMIT_SHARD_ARC`).
    pub fn shard_arc(&self) -> f32 {
        let d = self.def();
        if d.behavior == Behavior::Hermit {
            crate::tuning::HERMIT_SHARD_ARC
        } else {
            d.arc
        }
    }

    /// 터지는 것인가(0346 — 포자 버섯): 예고 끝에 치지 않고 터져 사라진다(월드가 안개를 남긴다). 받아칠 것이 없다.
    pub fn bursts(&self) -> bool {
        self.def().behavior == Behavior::Burster
    }

    /// 터진 자리에 남을 안개의 반지름(0346): 예고 원판 그대로(`tele_shape` — 둘레 치기가 닿는 반지름 + 방랑자 몸). 문지기의 포자
    /// 뿜기(0382)도 같은 셈이다(`around_r` — `MOSS_PUFF_R`).
    pub fn cloud_radius(&self) -> f32 {
        around_r(self.def()) + PLAYER_RADIUS
    }

    /// 포자를 뿜는 수인가(0382 — 이끼 덮인 문지기 2단계): 둘레 내려치기(`Atk::Smash`)의 자리를 빌린다 — 예고 원판이 끝나면 치지
    /// 않고 그 자리에 안개가 선다(월드 `enemies_act`). 몸은 그대로 남는다(포자 버섯의 터짐과 다르다). 받아칠 것이 없다.
    pub fn puffs(&self) -> bool {
        self.atk == Atk::Smash && self.def().behavior == Behavior::Mossward
    }

    /// 터져 사라진다(0346): 쓰러뜨린 것이 아니라서 잔불도 물건도 떨구지 않고(`dropped`), 몸도 남지 않는다(`popped`).
    pub fn pop(&mut self) {
        self.hp = 0;
        self.state = EState::Dead;
        self.dropped = true;
        self.popped = true;
    }

    /// 부푼 몫 0..1(0346): 터지는 것이 예고를 채운 만큼 — 렌더가 몸을 키운다(`SPORE_SWELL`). 그 밖에는 0.
    pub fn swell(&self) -> f32 {
        match self.state {
            EState::Tele { t } if self.bursts() => (t / self.tele_dur().max(1e-3)).clamp(0.0, 1.0),
            _ => 0.0,
        }
    }

    /// 이번 공격의 고리 겹 수(뿌리 파동 1, 울림 고리 `rings` — 체력 반 아래 +1).
    pub fn ring_count(&self) -> u8 {
        match self.atk {
            Atk::Toll => self.def().rings + self.roused as u8,
            _ => 1,
        }
    }

    /// 이번에 던질 종 조각 수(체력 반 아래 +2).
    pub fn shard_count(&self) -> u8 {
        self.def().shards + 2 * self.roused as u8
    }

    /// 앞을 막나(등딱지, 0120): `from` = 적에게서 친 쪽으로의 방향. 바라보는 쪽 `guard_arc` 안이고, 휘청·자세가 깨진 동안이 아니면.
    pub fn guards(&self, from: Vec3) -> bool {
        // 2단계 전환(0133) 동안은 어느 쪽에서 와도 튕긴다.
        if self.rising() {
            return true;
        }
        let d = self.def();
        // 이끼 덮인 문지기(0185)의 껍질은 웅크린 동안만.
        let arc = if d.behavior == Behavior::Mossward && !self.shelled() {
            0.0
        } else {
            d.guard_arc
        };
        arc > 0.0
            && !self.unveiled
            && self.alive()
            && self.stance.broken <= 0.0
            && !matches!(self.state, EState::Stagger { .. } | EState::Dormant)
            && self.facing_dir().dot(from.normalize_or_zero()) >= (arc * 0.5).to_radians().cos_d()
    }

    /// 천을 쓰고 있나(천 쓴 것, 0345) — 막힌 타가 체력을 못 깎고, 렌더가 천을 그린다.
    pub fn veiled(&self) -> bool {
        self.def().veil && !self.unveiled
    }

    /// 껍질로 웅크렸나(이끼 덮인 문지기, 0185).
    pub fn shelled(&self) -> bool {
        self.atk == Atk::Shell && matches!(self.state, EState::Tele { .. })
    }

    /// 예고를 그릴 자리: 심은 원판(꼬투리)·종이 떨어질 자리(종지기 2단계)면 그 자리, 아니면 몸.
    pub fn tele_at(&self) -> Option<Vec3> {
        matches!(self.atk, Atk::Plant | Atk::Hurl)
            .then_some(self.plant_at)
            .flatten()
    }

    /// 퍼지는 고리의 가운데(종 내던지기는 종이 떨어진 자리, 0133 — 아니면 몸).
    pub fn wave_center(&self) -> Vec3 {
        match self.atk {
            Atk::Hurl => self.plant_at.unwrap_or(self.pos),
            _ => self.pos,
        }
    }

    /// 퍼지는 고리가 닿는 끝(m).
    fn wave_reach(&self) -> f32 {
        match self.atk {
            Atk::Hurl => HURL_RING,
            _ => self.def().wave_radius,
        }
    }

    /// 지금 공격이 풀리는 순간의 꼴(0269)과 자리 — `at` = 바닥의 자리(몸·심은 자리·돌진이 닿은 자리).
    fn blow_at(&self, at: Vec3) -> Option<(Vec3, Blow)> {
        let b = Blow::of(self.atk, self.def(), self.wave_reach(), self.charge.len)?;
        // 물을 든 우물지기(0390 7절)의 휘두름은 제 닿는 거리로.
        let b = match b {
            Blow::Cone { arc, .. } => Blow::Cone {
                r: self.slam_reach(),
                arc,
            },
            b => b,
        };
        Some((at, b))
    }

    /// 갈고리(0208)의 앞머리: 몸에서 바라보는 쪽으로 몇 m까지 날아갔나(날아가는 중) · 거두는 중이면 줄어든다(`HOOK_REEL`초). 렌더가 사슬을 그린다(0269).
    pub fn hook_front(&self) -> Option<f32> {
        if self.atk != Atk::Hook {
            return None;
        }
        match self.state {
            EState::Wave { t } => {
                Some((self.radius + t * crate::tuning::HOOK_SPEED).min(self.charge.len))
            }
            EState::Recover { t } if t < HOOK_REEL => {
                Some(self.charge.len * (1.0 - t / HOOK_REEL).max(0.0))
            }
            _ => None,
        }
    }

    /// 뿌리 기둥 줄(0133)의 앞머리: 몸에서 바라보는 쪽으로 몇 m까지 솟았나(솟는 중일 때만). 줄이 여럿이면(0270 D 내려 딛기
    /// 2단계) 가장 긴 줄의 끝까지 — 줄마다의 끝은 `root_lines`.
    pub fn roots_front(&self) -> Option<f32> {
        match (self.state, self.atk) {
            (EState::Wave { t }, Atk::Roots | Atk::Stomp) => {
                Some((self.radius + t * ROOTS_SPEED).min(self.roots_reach()))
            }
            _ => None,
        }
    }

    /// 뿌리 기둥 줄들(0133 · 0270 D): (바라보는 쪽에서 비낀 각 rad, 그 줄의 길이 m). 문지기의 뿌리 줄·사슴의 내려 딛기는 한 줄,
    /// 사슴 2단계의 내려 딛기는 세 줄 부채꼴(`STOMP_FAN_DEG`). 판정·예고·그림이 같은 줄을 쓴다.
    pub fn root_lines(&self) -> Vec<(f32, f32)> {
        // 마른 우물지기(0390 7절): 우물 둘레로 뻗는 줄들 — 물이 흐르는 쪽은 없다(`ray_yaws`).
        if let Some(b) = &self.bucket {
            return b.rays.clone();
        }
        let mut v = vec![(0.0, self.charge.len)];
        if self.atk == Atk::Stomp && self.roused {
            let a = crate::tuning::STOMP_FAN_DEG.to_radians();
            v.push((-a, self.fan[0]));
            v.push((a, self.fan[1]));
        }
        v
    }

    /// 가장 긴 뿌리 줄의 끝(m).
    fn roots_reach(&self) -> f32 {
        self.root_lines()
            .into_iter()
            .map(|(_, len)| len)
            .fold(0.0, f32::max)
    }

    /// 월드가 잰 양옆 뿌리 줄의 길이(0270 D — 벽·기둥 앞까지, 가운데 줄은 `set_charge_room`).
    pub fn set_fan_room(&mut self, left: f32, right: f32) {
        self.fan = [left, right];
    }

    /// 바라보는 쪽에서 `yaw`(rad)만큼 비낀 쪽.
    pub fn dir_at(&self, yaw: f32) -> Vec3 {
        let (s, c) = (self.facing + yaw).sin_cos_d();
        vec3(s, 0.0, c)
    }

    /// 지금 공격의 예고 길이(초) = 들어 올림 + 지연 버팀(0128).
    /// 이번 예고의 박자 표지(0289 4 — `BeatCue`): 박자가 종의 그 공격 그대로면 없다.
    /// 지금 박자의 예고 길이를 그 공격의 제 박자(`base_tele` — 2단계 · 사슬이 끊긴 3단계는 그 단계의 제 박자)와 견준다: 같으면(연속의 같은
    /// 간격 · 바닥에 걸린 빠름) 없다.
    pub fn beat_cue(&self) -> Option<BeatCue> {
        if self.rhythm.tempo == Tempo::Normal {
            return None;
        }
        let (now, own) = (self.tele_dur(), self.base_tele());
        if (now - own).abs() < 1e-4 {
            None
        } else if now > own {
            Some(BeatCue::Late)
        } else {
            Some(BeatCue::Quick)
        }
    }

    pub fn tele_dur(&self) -> f32 {
        self.lift_dur()
            + match self.rhythm.tempo {
                Tempo::Delayed(h) => h,
                _ => 0.0,
            }
    }

    /// 들어 올려 정점에 닿기까지의 예고(지연 버팀 빼고) — 렌더가 준비 동작을 이 길이로 든다.
    pub fn lift_dur(&self) -> f32 {
        let base = self.base_tele();
        match self.rhythm.tempo {
            Tempo::Fast => (base * crate::tuning::FAST_TELE)
                .max(crate::tuning::TELE_FLOOR)
                .min(base),
            Tempo::Chain(m) => (base * m).max(crate::tuning::TELE_FLOOR),
            _ => base,
        }
    }

    /// 종의 예고 길이(공격마다, 반 아래면 짧게).
    fn base_tele(&self) -> f32 {
        let d = self.def();
        // 집 진 집게(0349): 숨는 길이 · 집째 돌기의 예고는 단계마다 정한 수 그대로(2단계의 예고 배율을 또 곱하지 않는다).
        if d.behavior == Behavior::Hermit {
            use crate::tuning::{HERMIT_HIDE, HERMIT_HIDE_ROUSED, HERMIT_SPIN_TELE};
            match self.atk {
                Atk::Shell if self.roused => return HERMIT_HIDE_ROUSED,
                Atk::Shell => return HERMIT_HIDE,
                Atk::Smash => return HERMIT_SPIN_TELE,
                Atk::Slam
                | Atk::Charge
                | Atk::Wave
                | Atk::Plant
                | Atk::Toll
                | Atk::Shards
                | Atk::Roots
                | Atk::Hurl
                | Atk::Hook
                | Atk::Stomp => {}
            }
        }
        self.tele_mul()
            * match self.atk {
                // 고인 물의 뱀장어(0352): 꼬리 쓸기 · 물 뿜기는 제 예고(물기만 종의 `tele`).
                Atk::Smash if d.behavior == Behavior::Eel => crate::tuning::EEL_TAIL_TELE,
                Atk::Plant if d.behavior == Behavior::Eel => crate::tuning::EEL_SPIT_TELE,
                // 실 먹는 좀벌레(0388 7절): 실가루 뿜기 — 몸을 젖혀 부푸는 예고.
                Atk::Plant if d.behavior == Behavior::Moth => crate::tuning::MOTH_SPIT_TELE,
                // 이끼 덮인 문지기(0382): 포자 뿜기 — 몸을 웅크려 부푸는 예고.
                Atk::Smash if d.behavior == Behavior::Mossward => crate::tuning::MOSS_PUFF_TELE,
                // 굴벌레(0386 9절 5): 나올 굴에 흙이 솟는 예고.
                Atk::Smash if d.behavior == Behavior::Borer => crate::tuning::BORER_HEAVE,
                // 마른 우물지기(0390 7절): 물을 든 양동이는 무겁다 · 붓기는 제 예고.
                Atk::Slam if self.laden() => d.tele * crate::tuning::WELL_LADEN_TELE,
                Atk::Plant if d.behavior == Behavior::Wellkeeper => crate::tuning::WELL_POUR_TELE,
                // 수액 찾는 사슴벌레(0390 7절): 토막을 문 채 몸을 젖혔다 던진다.
                Atk::Plant if d.behavior == Behavior::Beetle => crate::tuning::BEETLE_THROW_TELE,
                Atk::Smash | Atk::Slam => d.tele,
                Atk::Charge => d.charge_tele,
                Atk::Wave => d.wave_tele,
                Atk::Plant | Atk::Shards => d.tele,
                Atk::Toll | Atk::Roots | Atk::Hurl | Atk::Stomp => d.wave_tele,
                Atk::Hook => d.charge_tele,
                Atk::Shell => crate::tuning::SHELL_HOLD,
            }
    }

    pub fn recover_dur(&self) -> f32 {
        let d = self.def();
        // 놓지 못한 실의 마디(0392 5절): 다 뻗은 가닥은 `HOLD_TAUT` 동안 바닥에 남는다(그동안이 가닥을 칠 때 — 월드가 센다).
        if self.grip_knot() {
            return crate::tuning::HOLD_TAUT;
        }
        // 이끼 덮인 문지기(0185): 돌진 뒤엔 늦게 돌고, 껍질을 푼 뒤엔 틈이 길다 — 둘 다 쉬는 동안이 반격 창.
        let after = match (d.behavior, self.atk) {
            (Behavior::Mossward, Atk::Charge) => crate::tuning::MOSS_DASH_RECOVER,
            (Behavior::Mossward, Atk::Shell) => crate::tuning::SHELL_OPEN,
            // 고요한 사슴(0270 D): 돌진 끝의 틈이 길고(2단계에 이은 둘째 돌진 뒤도), 내려 딛은 뒤에도 조금 길다.
            (Behavior::Stag, Atk::Charge) => crate::tuning::STAG_DASH_RECOVER,
            (Behavior::Stag, Atk::Stomp) => crate::tuning::STOMP_RECOVER,
            // 집 진 집게(0349): 집째 돌고 난 뒤 집을 고쳐 지는 틈.
            (Behavior::Hermit, Atk::Smash) => crate::tuning::HERMIT_SPIN_RECOVER,
            // 씨앗 굴리기(0351): 공째 벽에 박히면 길게 멈춘다(큰 틈 — 돌아 들어가 몸을 친다), 벽에 안 닿은 돌진 뒤도 조금 길다.
            (Behavior::Roller, Atk::Charge) if self.stuck() => crate::tuning::SEED_STUCK,
            (Behavior::Roller, Atk::Charge) => crate::tuning::SEED_DASH_RECOVER,
            // 고인 물의 뱀장어(0352): 꼬리를 거둔 뒤 · 물을 다 뿜은 뒤의 쉼(머리가 나와 있다 — 치는 때).
            (Behavior::Eel, Atk::Smash) => crate::tuning::EEL_TAIL_RECOVER,
            (Behavior::Eel, Atk::Plant) => crate::tuning::EEL_SPIT_RECOVER,
            // 실 먹는 좀벌레(0388 7절): 실가루를 다 뿜은 뒤 숨을 고른다(치는 때).
            (Behavior::Moth, Atk::Plant) => crate::tuning::MOTH_SPIT_RECOVER,
            _ => 1.0,
        };
        d.recover * after * if self.roused { ROUSED_RECOVER } else { 1.0 }
    }

    /// 지금 공격의 예고 모양.
    pub fn tele_shape(&self) -> TeleShape {
        let d = self.def();
        match self.atk {
            Atk::Smash => TeleShape::Disc {
                r: around_r(d) + PLAYER_RADIUS,
            },
            Atk::Slam => TeleShape::Sector {
                r: self.slam_reach() + PLAYER_RADIUS,
                arc: d.arc,
            },
            // 띠 = 플레이어 가운데가 들어가면 맞는 곳(0076): 몸이 지나는 길 + 닿는 거리(몸 + 플레이어 + 여유) — 폭도 끝도.
            // 예전 띠는 폭이 여유만큼 좁고 끝이 짧아, 띠 밖에 섰는데 맞았다.
            // 구르는 씨앗(0351)은 못 받는다 — 띠가 아니라 줄지은 원으로(받아칠 것 = 띠 · 부채꼴, 피할 것 = 원, 0187): 몸이 닿는
            // 폭의 원을 길 끝(+ 닿는 거리)까지 겹쳐 놓는다.
            Atk::Charge if self.rolls() => {
                let r = self.touch();
                let step = r * 1.3;
                TeleShape::Row {
                    n: (self.charge.len / step).ceil().max(1.0) as u8 + 1,
                    r,
                    step,
                    start: 0.0,
                }
            }
            Atk::Charge => TeleShape::Lane {
                len: self.charge.len + self.touch(),
                w: self.touch() * 2.0,
            },
            Atk::Wave => TeleShape::Ring { r: d.wave_radius },
            // 심은 원판 = 플레이어 가운데가 들어가면 맞는 곳.
            Atk::Plant => TeleShape::Disc { r: d.plant_r },
            Atk::Toll => TeleShape::Ring { r: d.wave_radius },
            // 조각이 나가는 부채꼴(되받아칠 수 있는 것 = 띠·부채꼴 모양, 0187 — 피할 것은 고리).
            Atk::Shards => TeleShape::Sector {
                r: crate::tuning::SHARD_SHOW,
                arc: self.shard_arc(),
            },
            // 줄지은 원(0133): 플레이어 가운데가 들어가면 맞는 곳 — 원끼리 겹치게(사이로 빠질 틈이 있어 보이지 않게).
            Atk::Roots => self.row_shape(self.charge.len),
            Atk::Hurl => TeleShape::Disc {
                r: HURL_R + PLAYER_RADIUS,
            },
            // 갈고리(0208): 날아가는 길 = 띠(받아침).
            Atk::Hook => TeleShape::Lane {
                len: self.charge.len,
                w: (crate::tuning::HOOK_R + PLAYER_RADIUS) * 2.0,
            },
            // 내려 딛기(0270 D): 몸 둘레 원판(플레이어 가운데가 들어가면 맞는 곳) — 뿌리 줄은 `tele_more`.
            Atk::Stomp => TeleShape::Disc {
                r: STOMP_R + PLAYER_RADIUS,
            },
            // 껍질은 공격이 아니다 — `telegraph`가 그리지 않는다.
            Atk::Shell => TeleShape::Disc { r: 0.0 },
        }
    }

    /// 뿌리 기둥 줄 하나의 예고(줄지은 원, 0133): 길이 `len`의 줄 — 원끼리 겹치게(사이로 빠질 틈이 있어 보이지 않게).
    fn row_shape(&self, len: f32) -> TeleShape {
        let r = ROOTS_R + PLAYER_RADIUS;
        let step = r * 1.3;
        TeleShape::Row {
            n: ((len - self.radius) / step).ceil().max(1.0) as u8,
            r,
            step,
            start: self.radius + r * 0.5,
        }
    }

    /// 예고에 덧그릴 모양들(0270 D — 내려 딛기의 뿌리 줄): (바라보는 쪽에서 비낀 각 rad, 모양). 진행은 `telegraph`와 같다.
    /// 다른 공격은 없다 — 모양 하나가 한 공격을 말한다.
    pub fn tele_more(&self) -> Vec<(f32, TeleShape)> {
        if self.atk != Atk::Stomp || !matches!(self.state, EState::Tele { .. }) {
            return Vec::new();
        }
        self.root_lines()
            .into_iter()
            .map(|(yaw, len)| (yaw, self.row_shape(len)))
            .collect()
    }

    /// 예고 진행 0..1과 모양(없으면 None). 렌더가 바닥 예고를 채운다.
    /// 돌진은 예고 + 달려오는 동안까지 한 번에 차서 **몸이 닿는 순간** 다 찬다(띠는 남은 길만, 닿으면 사라짐).
    pub fn telegraph(&self) -> Option<(f32, TeleShape)> {
        let charge = self.atk == Atk::Charge;
        let whole = self.tele_dur() + if charge { self.charge.eta } else { 0.0 };
        let k = |e: f32| (e / whole.max(1e-3)).clamp(0.0, 1.0);
        match self.state {
            EState::Tele { .. } if self.atk == Atk::Shell => None,
            EState::Tele { t: e } => Some((k(e), self.tele_shape())),
            EState::Charge { t: e, .. } if !self.landed => {
                let d = self.def();
                let TeleShape::Lane { len, w } = self.tele_shape() else {
                    return None;
                };
                let left = len - (e * d.charge_speed).min(self.charge.len);
                (left > self.touch() * 0.5)
                    .then(|| (k(self.tele_dur() + e), TeleShape::Lane { len: left, w }))
            }
            _ => None,
        }
    }

    /// 돌진이 닿는 거리(몸 가운데 ↔ 플레이어 가운데).
    pub fn touch(&self) -> f32 {
        self.radius + PLAYER_RADIUS + CHARGE_TOUCH
    }

    /// 돌진이 지금 방향으로 나가면 몸이 플레이어에 닿기까지의 초(`charge_eta`). 길 밖이면 돌진 끝까지.
    fn eta_to(&self, player: Vec3) -> f32 {
        let d = self.def();
        let f = self.facing_dir();
        let to = vec3(player.x - self.pos.x, 0.0, player.z - self.pos.z);
        let along = to.dot(f);
        let side = (to - f * along).length();
        let touch = self.touch();
        let end = self.charge.len / d.charge_speed;
        if along <= 0.0 || side > touch {
            return end;
        }
        // 옆으로 비켜 서 있으면 몸 가장자리가 닿는 때(가운데 줄 위가 아니면 조금 늦다).
        let reach = (touch * touch - side * side).max(0.0).sqrt();
        ((along - reach).max(0.0) / d.charge_speed).min(end)
    }

    /// 월드가 잰 돌진 길이(`charge_len`)를 넣는다. 아직 겨누는 중(`charge_aim`)이면 닿는 때도 다시 잰다.
    pub fn set_charge_room(&mut self, room: f32, player: Vec3) {
        self.charge.len = room;
        if self.charge.aim {
            self.charge.eta = self.eta_to(player);
        }
    }

    /// 고리가 빨라지기 시작하는 반지름(m): 싸움터 끝까지 가는 고리는 몸 곁의 박자는 그대로 두고, 그 밖에서 `FAR_RING_SPEED`로
    /// 빨라진다(10차 QA). 줄을 쥔 몸(0384)은 종지기의 고리 끝(9 m), 소리 삼키는 달팽이(0384)는 처음 고리 끝(`SNAIL_RING_NEAR`).
    /// 고리가 싸움터 끝까지 가나(`ring_near`가 있는 종) — 벽 가림(`walled`)을 보는 종.
    pub fn far_rings(&self) -> bool {
        self.ring_near().is_some()
    }

    fn ring_near(&self) -> Option<f32> {
        match self.def().behavior {
            Behavior::Ropeholder => Some(crate::species::BELLKEEPER.wave_radius),
            Behavior::Snail => Some(crate::tuning::SNAIL_RING_NEAR),
            _ => None,
        }
    }

    /// 고리 `k`가 퍼지기 시작해 `t`초 뒤의 반지름(m) — 뒤 고리는 `TOLL_GAP`만큼(같은 시간) 늦다. 줄을 쥔 몸 · 달팽이의 고리는
    /// `ring_near`까지는 제 빠르기로, 그 밖(싸움터 · 곁방 끝까지)은 `FAR_RING_SPEED`로 퍼진다 — 붙어 싸우는 방랑자가 보는 고리의
    /// 박자는 그대로, 고리가 끝까지 가는 동안 몸이 서 있는 시간만 줄인다(10차 QA: 줄을 쥔 몸의 고리를 27 m로 넓힌 뒤 붙어 싸울 때
    /// 고리 상태가 두 배로 길어져 공격 수가 20 ~ 26% 줄었다).
    pub fn ring_front(&self, t: f32, k: usize) -> f32 {
        let v = self.def().wave_speed;
        let flat = t * v - k as f32 * crate::tuning::TOLL_GAP;
        match self.ring_near() {
            Some(near) if flat > near => near + (flat - near) / v * crate::tuning::FAR_RING_SPEED,
            _ => flat,
        }
    }

    /// 고리가 반지름 `r`(m)을 지날 때의 빠르기(m/s) — `ring_front`의 기울기.
    #[cfg(test)]
    pub fn ring_speed_at(&self, r: f32) -> f32 {
        match self.ring_near() {
            Some(near) if r > near => crate::tuning::FAR_RING_SPEED,
            _ => self.def().wave_speed,
        }
    }

    /// 퍼지는 고리들의 지금 반지름(뿌리 파동 하나, 울림 고리 여럿 — 뒤 고리는 `TOLL_GAP`만큼 늦다). 아직 안 나온 고리는 없다.
    pub fn wave_fronts(&self) -> Vec<f32> {
        match self.state {
            // 뿌리 기둥 줄·갈고리도 `Wave` 상태를 빌리지만 고리가 아니다(0269 — 갈고리 동안 몸 둘레에 고리가 그려졌다).
            EState::Wave { .. } if matches!(self.atk, Atk::Roots | Atk::Hook | Atk::Stomp) => {
                Vec::new()
            }
            EState::Wave { t } => (0..self.ring_count())
                .map(|k| self.ring_front(t, k as usize))
                .filter(|&r| r > 0.0 && r <= self.wave_reach())
                .collect(),
            _ => Vec::new(),
        }
    }

    fn turn_toward(&mut self, dir: Vec3, rate: f32, dt: f32) {
        let want = dir.x.atan2_d(dir.z);
        let mut diff = want - self.facing;
        while diff > std::f32::consts::PI {
            diff -= std::f32::consts::TAU;
        }
        while diff < -std::f32::consts::PI {
            diff += std::f32::consts::TAU;
        }
        self.facing += diff.clamp(-rate * dt, rate * dt);
    }

    fn start(&mut self, atk: Atk) {
        self.begin(atk);
        self.spits = 0;
        self.rhythm.chain_on = false;
        self.rhythm.chain_i = 0;
        if !self.steady {
            self.roll_tempo();
        }
    }

    /// 시험 · 모의의 손(0349): 셋째 수를 기다리지 않고 지금 숨는다(집 진 집게).
    #[cfg(test)]
    pub fn hide_now(&mut self) {
        self.begin(Atk::Shell);
    }

    /// 돌진이 벽에 막히지 않으면 가는 길이(m): 빠르기 × 길이 — 공을 잃은 씨앗 굴리기(0351)는 짧게(`SEED_SHORT`).
    pub fn charge_reach(&self) -> f32 {
        let d = self.def();
        let full = d.charge_speed * d.charge_time;
        if d.behavior == Behavior::Roller && !self.balled() {
            full * crate::tuning::SEED_SHORT
        } else {
            full
        }
    }

    /// 공격 하나를 연다(박자는 보통 — 굴림은 `start`가).
    fn begin(&mut self, atk: Atk) {
        let d = self.def();
        self.atk = atk;
        self.atk_count += 1;
        self.landed = false;
        self.rings_hit = 0;
        // 돌진 길이 칸은 뿌리 기둥 줄(0133)의 길이로도 쓴다 — 월드가 벽·기둥 앞까지로 줄인다(`set_charge_room`).
        self.charge.len = if matches!(atk, Atk::Roots | Atk::Stomp) {
            ROOTS_LEN
        } else {
            self.charge_reach()
        };
        self.fan = [ROOTS_LEN; 2];
        // 집 진 집게(0349)가 집 속에 숨는다: 자세 막대의 잠김을 푼다 — 숨은 동안은 늘 깰 수 있어야 한다(방금 깨진 뒤라도).
        self.hide = (atk == Atk::Shell && d.behavior == Behavior::Hermit).then_some(0.0);
        if self.hide.is_some() {
            self.stance.lock = 0.0;
        }
        // 줄을 쥔 몸(0384)의 돌진은 줄을 놓고 나간다 — 끝나면 걸어 돌아와 다시 쥔다.
        if d.behavior == Behavior::Ropeholder && atk == Atk::Charge {
            self.regrip = true;
        }
        // 소리 삼키는 달팽이(0384)가 고리를 내뱉으면 삼킨 것이 빈다.
        if d.behavior == Behavior::Snail && atk == Atk::Wave {
            self.gulps = 0;
        }
        // 굴벌레(0386 9절 5)는 나올 때마다 한 번만 문다 — 그 뒤로는 굴로 간다.
        if d.behavior == Behavior::Borer && atk == Atk::Slam {
            self.gnawed = true;
        }
        // 실 먹는 좀벌레(0388 9절 5)는 한 번 칠 때마다 다리 하나를 갉으러 간다.
        if d.behavior == Behavior::Moth {
            self.gnawed = false;
        }
        // 수액 찾는 사슴벌레(0390 7절)가 토막을 던지면 턱이 빈다.
        let n = self.atk_count;
        if let (Some(j), Atk::Plant) = (self.jaws.as_mut(), atk) {
            j.chunk = false;
            j.threw = n;
        }
        // 고인 물의 뱀장어(0352)가 머리를 내민 자리 — 2단계의 다음 머리는 여기서 떨어진 물가로 옮겨 나온다.
        if d.behavior == Behavior::Eel {
            self.rose = Some(self.pos);
        }
        self.state = EState::Tele { t: 0.0 };
        self.rhythm.tempo = Tempo::Normal;
        self.rhythm.feint = None;
        self.cued = false;
    }

    /// 떨림벌레(0384)가 곁의 종소리를 듣는다: 쫓는 중이면 그 박자로 둘레 내려치기를 연다(예고 = 판의 예고). 열었으면 참.
    /// 서 있는 것 · 돌아가는 것 · 이미 치는 중인 것 · 휘청이는 것은 듣지 않는다.
    pub fn hear(&mut self) -> bool {
        if self.def().behavior != Behavior::Tremor || !self.alive() || self.state != EState::Chase {
            return false;
        }
        self.begin(Atk::Smash);
        true
    }

    /// 결정적 굴림 0..1(xorshift — 같은 자리·같은 순서면 같은 박자, 시험이 잰다).
    fn roll(&mut self) -> f32 {
        let mut x = self.dice;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.dice = x;
        (x >> 8) as f32 / (1u32 << 24) as f32
    }

    /// 이 적의 박자 변주(엘리트는 지연이 잦고 연속 공격을 한다, 0128 "보스·엘리트 많이, 잡몹 조금").
    pub fn rhythm(&self) -> species::Rhythm {
        let mut r = self.def().rhythm;
        if self.elite.is_some() {
            r.delay += crate::tuning::ELITE_DELAY_BONUS;
            if r.chain < crate::tuning::ELITE_CHAIN {
                r.chain = crate::tuning::ELITE_CHAIN;
                r.gaps = crate::tuning::ELITE_GAPS;
            }
        }
        r
    }

    /// 공격을 시작할 때 박자를 굴린다(0128): 페인트(반 아래 보스) → 지연·빠름 → 연속.
    fn roll_tempo(&mut self) {
        let r = self.rhythm();
        let swing = matches!(self.atk, Atk::Smash | Atk::Slam);
        if !(swing || self.atk == Atk::Shards) {
            return;
        }
        if swing && self.boss && self.roused && self.roll() < r.feint {
            self.rhythm.feint = match self.def().behavior {
                Behavior::Warden => Some(Atk::Wave),
                Behavior::Bellkeeper | Behavior::Ropeholder => Some(Atk::Toll),
                _ => None,
            };
            if self.rhythm.feint.is_some() {
                return;
            }
        }
        let x = self.roll();
        if x < r.delay {
            let long = self.roll() < 0.5;
            self.rhythm.tempo = Tempo::Delayed(crate::tuning::DELAY_HOLDS[long as usize]);
        } else if x < r.delay + r.fast {
            self.rhythm.tempo = Tempo::Fast;
        }
        if swing && !r.gaps.is_empty() && self.roll() < r.chain {
            self.rhythm.chain_on = true;
        }
    }

    /// 쫓다가 어떤 공격을 고를까(행동 방식마다).
    fn choose(&self, dist: f32) -> Option<Atk> {
        let d = self.def();
        match d.behavior {
            Behavior::Melee | Behavior::Bound | Behavior::Strung | Behavior::Dusty => {
                (dist <= d.reach - 0.3).then_some(Atk::Smash)
            }
            // 모으는 것(0388 6절): 곁에 오면 할퀸다(부채꼴 — 받아친다). 어디로 갈지(주검 · 동료 뒤)는 월드가 길(`way`)로 정한다.
            Behavior::Gather => (dist <= d.reach - 0.3).then_some(Atk::Slam),
            // 뿌리벌레(0390 6절): 닿는 거리면 문다. 언제 물로 가는지는 월드가 길(`way`)로 정한다.
            Behavior::Thirsty => (dist <= d.reach - 0.3).then_some(Atk::Slam),
            // 굴벌레(0386 9절 5): 땅 위에서 닿는 거리면 문다(부채꼴 — 받아친다). 언제 굴로 가는지는 월드가 길(`way`)로 정한다 — 길이
            // 있는 동안은 고르지 않는다(`tick_chase`).
            Behavior::Borer => (dist <= d.reach - 0.3).then_some(Atk::Slam),
            // 실 먹는 좀벌레(0388 7절): 돌진 거리 안이면 다리를 미끄러지듯 들이받고(띠 — 받아친다), 셋째마다 · 그보다 멀면 방랑자
            // 자리에 실가루를 뿜는다(원판 — 비킨다). 언제 다리로 기어가는지는 월드가 길(`way`)로 정한다.
            Behavior::Moth => {
                if dist <= d.charge_range && self.atk_count % 3 != 2 {
                    Some(Atk::Charge)
                } else if dist <= d.plant_range {
                    Some(Atk::Plant)
                } else {
                    None
                }
            }
            // 뿌리 손(0386): 닿는 거리(`HAND_REACH`) 안에 오면 잡으러 원판을 연다 — 걷지 않으니 그 밖이면 기다린다.
            Behavior::Hand => (dist <= d.reach).then_some(Atk::Smash),
            // 쥔 것(0386 7절): 손바닥이 닿는 거리 안이면 내려친다(둘레 원판 — 받아친다). 걷지 않는다 — 그 밖이면 줄이 끌어오기를
            // 기다린다(당김 · 2단계의 누르기는 월드가 연다, `World::tick_grasp`).
            Behavior::Grasp => (dist <= d.reach).then_some(Atk::Smash),
            // 다시 맺힌 매듭(0388 7절): 매듭은 곁(`reach`)에 온 방랑자를 실로 휘감아 쓴다(부채꼴 — 받아친다). 빈 자리는 치지 않는다
            // (조이기는 월드가, 2단계의 고리는 월드가 누른다 — `World::tick_knot`).
            Behavior::Knot if self.seat() => None,
            Behavior::Knot => (dist <= d.reach).then_some(Atk::Slam),
            // 놓지 못한 실(0392 5절): 뿌리도 마디도 스스로 고르지 않는다 — 당김과 지나온 수는 월드가 건다(`World::tick_hold`).
            Behavior::Holdfast => None,
            // 터지는 것(0346): 가까이 와서야 부푼다 — 수는 둘레 내려치기의 자리를 빌린다(원판 예고), 끝은 월드가 터짐으로 바꾼다.
            Behavior::Burster => (dist <= crate::tuning::SPORE_NEAR).then_some(Atk::Smash),
            // 떨림벌레(0384): 스스로는 치지 않는다 — 들리는 종소리가 연다(`hear`).
            Behavior::Tremor => None,
            // 줄 매달이(0384): 매달린 동안은 아래에 온 방랑자를 잡고(걷지 않는다), 떨어진 뒤로는 땅의 내려치기.
            Behavior::Hanger if self.rope => (dist <= d.reach).then_some(Atk::Smash),
            Behavior::Hanger => (dist <= d.reach - 0.3).then_some(Atk::Smash),
            Behavior::Charger => {
                if dist <= d.reach - 0.2 {
                    Some(Atk::Smash)
                } else if dist <= d.charge_range && dist > 2.5 && !self.load_lost {
                    Some(Atk::Charge)
                } else {
                    None
                }
            }
            // 깨진 종지기(0125): 가까우면 울림 고리, 멀면 조각과 돌진을 번갈아.
            Behavior::Bellkeeper => {
                // 2단계(0133): 떨어져 있으면 셋에 한 번 종 내던지기.
                if self.roused
                    && dist > d.reach
                    && dist <= d.charge_range
                    && self.atk_count % 3 == 1
                {
                    return Some(Atk::Hurl);
                }
                // 붙어 있으면 울림 고리와 종 휘두르기(앞 부채꼴 — 옆으로 비키면 빈다)를 번갈아: 고리만 이어지면 뛰기만 하게 된다(0125 헤드리스).
                if dist <= d.reach {
                    Some(if self.atk == Atk::Toll {
                        Atk::Slam
                    } else {
                        Atk::Toll
                    })
                } else if dist <= d.charge_range {
                    Some(if self.atk_count.is_multiple_of(2) {
                        Atk::Shards
                    } else {
                        Atk::Charge
                    })
                } else {
                    None
                }
            }
            // 줄을 쥔 몸(0384 7절): 붙으면 당김과 줄 휘감아 쓸기를 번갈아, 떨어지면 당긴다 — 2단계는 떨어지면 당김과 짧은
            // 돌진(줄을 놓는다)을 번갈아. 줄을 놓은 동안(`regrip`)은 치지 않는다(줄로 돌아가는 길 — `tick_chase`).
            Behavior::Ropeholder if self.regrip => None,
            // 소리 삼키는 달팽이(0384): 다 삼켰으면 고리를 내뱉고(어디에 있든), 붙으면 껍질로 쓸고, 판 위에 앉은 채 떨어진 방랑자에게는
            // 미끄러져 나오며 들이받는다. 판 밖에서는 들이받지 않는다(제 판으로 기어 돌아간다 — `tick_chase`).
            Behavior::Snail => {
                if self.gulps >= self.gulps_needed() {
                    Some(Atk::Wave)
                } else if dist <= d.reach - 0.3 {
                    Some(Atk::Slam)
                } else if self.seated() && dist > d.reach + 1.0 && dist <= d.charge_range {
                    Some(Atk::Charge)
                } else {
                    None
                }
            }
            Behavior::Ropeholder => {
                if dist <= d.reach {
                    Some(if self.atk == Atk::Toll {
                        Atk::Slam
                    } else {
                        Atk::Toll
                    })
                } else if self.roused && dist <= d.charge_range && self.atk == Atk::Toll {
                    Some(Atk::Charge)
                } else {
                    Some(Atk::Toll)
                }
            }
            // 심기(0120): 거리 안이면 심는다(물러나기는 월드가 길을 보고 뛴다 — `hop_cd`).
            Behavior::Planter => (dist <= d.plant_range).then_some(Atk::Plant),
            // 이끼먹이(0185)는 치지 않는다.
            // 뿌리 들쥐(0386) · 실 거미(0388)도.
            Behavior::Grazer | Behavior::Scurry | Behavior::Climb => None,
            // 이끼 덮인 문지기(0185): 붙으면 쓸기 둘에 껍질 하나, 떨어지면 틈새 돌진.
            // 사슬에 묶인 권양지기(0208): 사슬이 끊기기 전(1·2단계)은 붙으면 내려치기 둘에 사슬 휘두르기 하나, 떨어지면 갈고리와
            // 추를 번갈아. 끊긴 뒤(3단계)는 끈 없이 쫓으며 내려치기·돌진(넷에 한 번 사슬 휘두르기).
            Behavior::Overseer => {
                if self.unchained {
                    if self.atk_count % 4 == 3 && dist <= d.wave_radius - 1.0 {
                        Some(Atk::Wave)
                    } else if dist <= d.reach - 0.5 {
                        Some(Atk::Slam)
                    } else if dist <= d.charge_range && dist > 4.5 {
                        Some(Atk::Charge)
                    } else {
                        None
                    }
                } else if dist <= d.reach - 0.5 {
                    Some(if self.atk_count % 3 == 2 {
                        Atk::Wave
                    } else {
                        Atk::Slam
                    })
                } else if dist <= d.charge_range && dist > 4.0 {
                    Some(if self.atk_count.is_multiple_of(2) {
                        Atk::Hook
                    } else {
                        Atk::Hurl
                    })
                } else {
                    None
                }
            }
            Behavior::Wellkeeper => self.choose_wellkeeper(dist),
            Behavior::Beetle => self.choose_beetle(dist),
            Behavior::Mossward => {
                // 2단계(0382): 넷째 수마다 가까우면 포자를 뿜는다 — 제 둘레에 안개를 세워 락온을 가린다.
                use crate::tuning::{MOSS_PUFF_AT, MOSS_PUFF_EVERY, MOSS_PUFF_NEAR};
                if self.roused
                    && self.atk_count % MOSS_PUFF_EVERY == MOSS_PUFF_AT
                    && dist <= MOSS_PUFF_NEAR
                {
                    return Some(Atk::Smash);
                }
                if dist <= d.reach - 0.5 {
                    Some(if self.atk_count % 3 == 2 {
                        Atk::Shell
                    } else {
                        Atk::Slam
                    })
                } else if dist <= d.charge_range && dist > 4.5 {
                    Some(Atk::Charge)
                } else {
                    None
                }
            }
            // 고요한 사슴(0270 D): 셋째마다 내려 딛기(뿌리 줄이 닿을 거리면 — 붙어 있든 떨어져 있든), 붙으면 뿔 쓸기,
            // 떨어지면 돌진.
            // 집 진 집게(0349): 셋째마다 집 속에 숨는다(방랑자가 닿을 만한 거리일 때만 — 멀면 숨어도 묻는 것이 없다), 붙으면
            // 집게발 쓸기, 떨어지면 지붕 조각. 그 사이의 어중간한 거리는 걸어 붙는다.
            Behavior::Hermit => {
                use crate::tuning::{HERMIT_HIDE_NEAR, HERMIT_THROW_MIN};
                if self.atk_count % 3 == 2 && dist <= HERMIT_HIDE_NEAR {
                    Some(Atk::Shell)
                } else if dist <= d.reach - 0.5 {
                    Some(Atk::Slam)
                } else if dist <= d.charge_range && dist > HERMIT_THROW_MIN {
                    Some(Atk::Shards)
                } else {
                    None
                }
            }
            // 씨앗 굴리기(0351): 붙으면 씨앗을 걷어차고(받아친다), 떨어지면 씨앗을 굴려 온다(못 받는다) — 붙어만 있어도 셋째마다는
            // 굴린다(걷어차기만 되풀이하지 않게: 구르는 씨앗이 이 보스의 얼굴이다). 씨앗을 잃으면 닿는 데서만 짧게 들이받고
            // (받아친다, 한 번 더 잇는다) 걷어찬 다음에는 붙어 있어도 들이받는다. 어중간한 거리는 걸어 붙는다.
            Behavior::Roller => {
                let close = dist <= d.reach - 0.5;
                let apart = !close && dist > crate::tuning::SEED_CHARGE_MIN;
                let (far, turn) = if self.balled() {
                    (d.charge_range, self.atk_count % 3 == 2)
                } else {
                    (
                        self.charge_reach(),
                        self.atk == Atk::Slam && self.atk_count > 0,
                    )
                };
                if dist <= far && (apart || (close && turn)) {
                    Some(Atk::Charge)
                } else if close {
                    Some(Atk::Slam)
                } else {
                    None
                }
            }
            // 고인 물의 뱀장어(0352): 방랑자가 물에 들어서 있으면 닿는 거리에서 꼬리로만 쓴다(받아칠 틈을 주지 않는다 — 치는 때는
            // 물가에서만 온다). 물가의 방랑자에게는 물기와 꼬리 쓸기를 번갈아, 셋째마다 물을 뿜는다(원판 셋). 무는 거리 밖이면
            // 뿜는 거리 안에서 물을 한 번만 뿜고(차례에 세지 않는다 — `spits_once`), 그보다 멀면 나오지 않는다(잠긴 채
            // 기다린다 — `tick_chase`가 걷지 않는다).
            Behavior::Eel => {
                let near = self.bites_at(dist);
                if near && self.prey_wet {
                    Some(Atk::Smash)
                } else if dist > d.plant_range {
                    None
                } else if !near || self.atk_count % 3 == 2 {
                    Some(Atk::Plant)
                } else if self.atk_count % 3 == 1 {
                    Some(Atk::Smash)
                } else {
                    Some(Atk::Slam)
                }
            }
            Behavior::Stag => {
                if self.atk_count % 3 == 2 && dist <= ROOTS_LEN - 1.0 {
                    Some(Atk::Stomp)
                } else if dist <= d.reach - 0.5 {
                    Some(Atk::Slam)
                } else if dist <= d.charge_range && dist > crate::tuning::STAG_CHARGE_MIN {
                    Some(Atk::Charge)
                } else {
                    None
                }
            }
            Behavior::Warden => {
                // 2단계(0133): 넷에 한 번 뿌리 기둥 줄 — 바로 붙어 있을 땐 아니다(내려치기가 낫다).
                if self.roused && self.atk_count % 4 == 1 && dist > 3.0 && dist <= ROOTS_LEN - 1.0 {
                    return Some(Atk::Roots);
                }
                if self.atk_count % 3 == 2 && dist <= d.wave_radius - 1.0 {
                    Some(Atk::Wave)
                } else if dist <= d.reach - 0.5 {
                    Some(Atk::Slam)
                } else if dist <= d.charge_range && dist > 5.0 {
                    Some(Atk::Charge)
                } else {
                    None
                }
            }
        }
    }

    /// 한 틱. `player` = 플레이어 자리.
    /// 이끼먹이(0185): 가까우면 달아나고(제자리 끈 안), 아니면 제자리로 돌아가 뜯는다. 그림은 움직이면 `walk`, 서면 `idle`(뜯기).
    fn graze(&mut self, player: Vec3, dt: f32) {
        use crate::tuning::{
            GRAZE_FLEE_R, GRAZE_FLEE_SPEED, GRAZE_LEASH, GRAZE_SHUFFLE, GRAZE_SHUFFLE_T,
        };
        let Some((home, face)) = self.home else {
            return;
        };
        // 묶이거나(뿌리 0223 V2) 느려진 몸은 달아날 때도 그만큼 — 걷는 적과 같은 `slow`.
        let speed = self.def().speed * self.marks.slow;
        let away = vec3(self.pos.x - player.x, 0.0, self.pos.z - player.z);
        let near = away.length() < GRAZE_FLEE_R;
        let from_home = vec3(self.pos.x - home.x, 0.0, self.pos.z - home.z);
        // 맞았거나 다가오면 달아난다 — 끈 밖으로는 나가지 않고 옆으로 비킨다.
        if near || self.hurt > 0.0 {
            let mut go = away.normalize_or(Vec3::X);
            if from_home.length() > GRAZE_LEASH && go.dot(from_home) > 0.0 {
                let side = vec3(-go.z, 0.0, go.x);
                go = if side.dot(from_home) < 0.0 {
                    side
                } else {
                    -side
                };
            }
            self.turn_toward(go, 9.0, dt);
            self.pos += go * speed * GRAZE_FLEE_SPEED * dt;
            self.state = EState::Return;
            return;
        }
        if from_home.length() > 0.4 {
            let to = -from_home.normalize_or(Vec3::X);
            self.turn_toward(to, 5.0, dt);
            self.pos += to * (speed * 0.45 * dt).min(from_home.length());
            self.state = EState::Return;
            return;
        }
        // 뜯기: 가끔 머리를 돌려 곁의 자리로(제자리 둘레 반 걸음).
        self.state = EState::Idle;
        self.eat_t += dt;
        if self.eat_t >= GRAZE_SHUFFLE_T {
            self.eat_t = 0.0;
            let a = (self.pos.x * 12.9898 + self.pos.z * 78.233).sin_d() * 43_758.547;
            let t = a.fract().abs() * std::f32::consts::TAU;
            self.facing = face + t;
            self.pos += vec3(t.sin_d(), 0.0, t.cos_d()) * GRAZE_SHUFFLE * 0.3;
        }
    }

    /// 뿌리 들쥐(0386 6절): 길(뿌리줄)의 가운데 줄 위를 오간다 — 두 끝(`RAT_END` 안쪽)에서, 그리고 달리는 쪽 앞 `RAT_SHY` 안에
    /// 방랑자가 있으면 돌아선다. 줄 밖에 비켜 있는 동안(`Rail::off` — 월드가 뛰게 한다)은 줄 쪽을 보고 선다. 길이 없으면 선다.
    fn scurry(&mut self, player: Vec3, dt: f32) {
        use crate::tuning::{RAT_END, RAT_SHY, RAT_SPEED};
        let Some(mut r) = self.rail else {
            self.state = EState::Idle;
            return;
        };
        self.state = EState::Idle;
        if r.off {
            self.turn_toward(-r.aside(), 6.0, dt);
            return;
        }
        let a = r.along(self.pos);
        let len = r.len();
        let lo = RAT_END.min(len * 0.5);
        let hi = (len - RAT_END).max(len * 0.5);
        if (a >= hi && r.run > 0.0) || (a <= lo && r.run < 0.0) {
            r.run = -r.run;
        }
        let ahead = r.dir() * r.run;
        let to_p = vec3(player.x - self.pos.x, 0.0, player.z - self.pos.z);
        let along_p = to_p.dot(ahead);
        if along_p > 0.0 && along_p < RAT_SHY && (to_p - ahead * along_p).length() < r.half + 1.0 {
            r.run = -r.run;
        }
        let speed = RAT_SPEED * self.marks.slow;
        let next = (a + r.run * speed * dt).clamp(0.0, len);
        let goal = r.at(next);
        self.turn_toward(r.dir() * r.run, 10.0, dt);
        self.pos.x = goal.x;
        self.pos.z = goal.z;
        self.rail = Some(r);
    }

    pub fn tick(&mut self, player: Vec3, dt: f32) -> Out {
        let mut out = Out::default();
        if !self.alive() {
            self.dead_t += dt;
            return out;
        }
        let d = self.def();
        self.hurt = (self.hurt - dt).max(0.0);
        self.hop_cd = (self.hop_cd - dt).max(0.0);
        self.exposed = (self.exposed - dt).max(0.0);
        self.marks.frail = (self.marks.frail - dt).max(0.0);
        self.sway_t += dt;
        self.tug = (self.tug - dt).max(0.0);
        self.sink = (self.sink - dt).max(0.0);
        if let Some(dv) = &mut self.delve {
            dv.left = (dv.left - dt).max(0.0);
        }
        // 넉백은 빠르게 줄어든다. 굳은 엘리트(0112)는 덜 밀린다.
        let budge = if self.has(Affix::Hardened) {
            crate::tuning::ELITE_HARD_KNOCK
        } else {
            1.0
        };
        // 고인 물의 뱀장어(0352)는 밀리지 않는다 — 제 물 밖으로 밀려 나오면 안 된다(머리만 내민 몸이다).
        // 뿌리 손(0386)도 — 바닥에 박혀 있다.
        if d.behavior == Behavior::Eel || self.fixed() {
            self.knock = Vec3::ZERO;
        }
        self.pos += self.knock * budge * dt;
        self.knock *= (1.0 - KNOCK_DECAY * dt).max(0.0);
        if self.knock.length() < SLAM_SPEED {
            self.spilling = false;
            self.slam_bonus = 0;
        }
        if d.behavior == Behavior::Grazer {
            self.graze(player, dt);
            return out;
        }
        if d.behavior == Behavior::Scurry {
            self.scurry(player, dt);
            return out;
        }
        // 실 거미(0388 6절): 자리는 월드가 옮긴다(`World::tick_spiders` — 실의 때를 월드가 안다). 몸은 늘 쉼.
        if d.behavior == Behavior::Climb {
            self.state = EState::Idle;
            return out;
        }
        // 집 속에 숨은 집게(0349): 밖에서 건 휘청(강타 · 지면 돌리기 · 스킬)에는 열리지 않는다 — 숨던 시각으로 되돌린다. 자세가
        // 깨졌거나(`stance.broken`) 숨기가 끝났으면(다른 상태) 숨은 것이 아니다.
        if let Some(e) = self.hide {
            match self.state {
                EState::Tele { .. } if self.atk == Atk::Shell => {}
                EState::Stagger { .. } if self.stance.broken <= 0.0 && self.atk == Atk::Shell => {
                    self.state = EState::Tele { t: e };
                }
                _ => self.hide = None,
            }
        }
        // 실 감긴 잔재(0388 6절): 몸은 휘청이지 않는다 — 받아쳐 매듭이 멈춘 동안(`hold`)이 아닌 휘청(강타 · 자세 · 기절 · 벽에 깔림 …)은
        // 지난 틱 끝의 때로 되돌린다.
        if let Some(t) = &self.tether {
            if matches!(self.state, EState::Stagger { .. }) && t.hold <= 0.0 {
                self.state = match t.was {
                    EState::Stagger { .. } | EState::Dead | EState::Dormant => EState::Chase,
                    was => was,
                };
            }
        }
        // 수레에 탄 동안(0347)은 생각하지 않는다 — 휘청임만 남긴다(다음 `tick_carts`가 보고 내린다).
        if self.riding {
            if !matches!(self.state, EState::Stagger { .. }) {
                self.state = EState::Idle;
            }
            return out;
        }
        // 2단계 전환(0133): 체력 반에서 한 번 — 하던 공격을 버리고 `RISE_TIME` 동안 무릎 꿇었다 터지며 일어선다.
        // 씨앗 굴리기(0351)는 체력 반이 아니라 공이 깨질 때 넘어간다(`break_ball`) — 공을 두고 몸만 치면 끝까지 1단계다.
        // 쥔 것(0386 7절)도 체력 반이 아니라 손가락이 `GRASP_ROUSE_OPEN`개 펴질 때(`clench` — 월드가 부른다).
        // 다시 맺힌 매듭(0388 7절)도 — 첫 매듭이 끊긴 순간(`retie` — 월드가 부른다).
        // 놓지 못한 실(0392 5절)도 — 마디 둘이 펴진 순간(`tighten` — 월드가 부른다).
        if d.boss
            && !matches!(
                d.behavior,
                Behavior::Roller | Behavior::Grasp | Behavior::Knot | Behavior::Holdfast
            )
            && !self.roused
            && self.hp * 2 <= self.max_hp
            && self.state != EState::Dormant
            && !self.delved()
        {
            self.rouse();
        }
        let to = vec3(player.x - self.pos.x, 0.0, player.z - self.pos.z);
        let dist = to.length();
        let dir = if dist > 1e-4 { to / dist } else { Vec3::Z };
        // 3단계(0208 권양지기): 체력 넷에 하나 아래에서 한 번 — 사슬이 끊긴다(두 번째 전환, 2단계와 같은 꼴: 맞지 않고 터지며 일어선다).
        if d.behavior == Behavior::Overseer
            && self.roused
            && !self.unchained
            && self.hp * 4 <= self.max_hp
            && !self.rising()
        {
            self.unchained = true;
            out.unchained = true;
            self.rise_hp = self.hp.max(crate::tuning::HP_UNIT);
            self.state = EState::Rise { t: 0.0 };
            self.plant_at = None;
            self.rhythm.feint = None;
            self.rhythm.chain_on = false;
            self.knock = Vec3::ZERO;
        }
        // 줄에 매달린 줄 매달이(0384)는 걷지 않는다 — 제자리 위에서 아래를 기다린다.
        let speed = d.speed
            * if self.rope { 0.0 } else { 1.0 }
            * if self.roused { ROUSED_SPEED } else { 1.0 }
            * if self.unchained {
                crate::tuning::UNCHAIN_SPEED
            } else {
                1.0
            }
            * self.marks.slow
            * if self.chore() == Chore::Go {
                crate::tuning::WELL_HASTE
            } else {
                1.0
            }
            * if self.sated() {
                crate::tuning::GRUB_FULL_SPEED
            } else {
                1.0
            }
            * if self.load_lost {
                crate::tuning::LOAD_LOST_SPEED
            } else {
                1.0
            };
        self.charge.aim = false;
        // 틱 밖의 형편(0278 R20b — 상태마다의 몸은 `enemy/states.rs`의 `tick_<상태>`).
        let cx = Ctx {
            player,
            dt,
            d,
            dist,
            dir,
            speed,
        };
        match self.state {
            EState::Dormant if self.field => self.tick_dormant(&cx),
            EState::Dormant | EState::Dead => {}
            EState::Idle => self.tick_idle(&cx),
            EState::Return => {
                if let Flow::Stop = self.tick_return(&cx) {
                    return out;
                }
            }
            EState::Chase => self.tick_chase(&cx),
            EState::Tele { t: e } => {
                if let Flow::Stop = self.tick_tele(e, &cx, &mut out) {
                    return out;
                }
            }
            EState::Swing { .. } if self.atk == Atk::Stomp => self.tick_stomp(&cx, &mut out),
            EState::Swing { t: e } if self.atk == Atk::Shards => self.tick_shards(e, &cx, &mut out),
            EState::Swing { t: e } if self.atk == Atk::Hurl => self.tick_hurl(e, &cx, &mut out),
            EState::Swing { t: e } if self.atk == Atk::Plant => self.tick_plant(e, &cx, &mut out),
            EState::Swing { t: e } => self.tick_swing(e, &cx, &mut out),
            EState::Charge { t: e, dir: cdir } => self.tick_charge(e, cdir, &cx, &mut out),
            EState::Wave { t: e } if self.atk == Atk::Hook => self.tick_hook(e, &cx, &mut out),
            EState::Wave { t: e } if matches!(self.atk, Atk::Roots | Atk::Stomp) => {
                self.tick_roots(e, &cx, &mut out)
            }
            EState::Wave { t: e } => self.tick_wave(e, &cx, &mut out),
            EState::Recover { t: e } => self.tick_recover(e, &cx),
            EState::Rise { t: e } => self.tick_rise(e, &cx, &mut out),
            EState::Stagger { t: e, dur } => self.tick_stagger(e, dur, &cx),
        }
        // 굴벌레(0386 9절 5): 땅속은 굴 사이를 지나는 쫓기와 흙이 솟는 예고뿐 — 다른 상태로 넘어간 틱(솟구침 · 돌아감)에 땅 위로.
        if self.delve.is_some() && !matches!(self.state, EState::Chase | EState::Tele { .. }) {
            self.delve = None;
        }
        // 사슬(0208 권양지기): 끊기기 전에는 처음 선 자리에서 `CHAIN_LEN`까지만 — 더 가려 하면 사슬이 붙잡는다.
        if d.behavior == Behavior::Overseer && !self.unchained {
            let off = vec3(self.pos.x - self.anchor.x, 0.0, self.pos.z - self.anchor.z);
            let len = off.length();
            if len > crate::tuning::CHAIN_LEN {
                let back = off * (crate::tuning::CHAIN_LEN / len) - off;
                self.pos += back;
            }
        }
        // 뿌리 손 · 쥔 것(0386): 바닥에 박혀 있다 — 무엇이 밀거나 끌어도(스킬의 당김 · 부딪힘) 처음 선 자리 그대로.
        if self.fixed() {
            self.pos.x = self.anchor.x;
            self.pos.z = self.anchor.z;
        }
        // 마른 우물지기(0390 7절 2단계): 우물의 뿌리에 붙잡혀 `WELL_TETHER` 밖으로 못 간다(전환에서 터져 일어서는 동안은 두고, 그 뒤로).
        if d.behavior == Behavior::Wellkeeper && self.roused && !self.rising() {
            let off = vec3(self.pos.x - self.anchor.x, 0.0, self.pos.z - self.anchor.z);
            let len = off.length();
            // 멀리서 넘어왔으면 뿌리가 끌어들인다(순간이동하지 않는다).
            let to = crate::tuning::WELL_TETHER.max(len - crate::tuning::WELL_PULL_SPEED * dt);
            if len > to {
                self.pos += off * (to / len) - off;
            }
        }
        // 종줄(0384 줄을 쥔 몸): 쥔 동안은 줄 곁(`ROPE_LEN`)까지만 — 놓은 동안(`regrip`)은 붙잡지 않는다.
        if d.behavior == Behavior::Ropeholder && !self.regrip {
            let off = vec3(self.pos.x - self.anchor.x, 0.0, self.pos.z - self.anchor.z);
            let len = off.length();
            if len > crate::tuning::ROPE_LEN {
                self.pos += off * (crate::tuning::ROPE_LEN / len) - off;
            }
        }
        out
    }
}

mod bucket;
mod jaws;
mod states;
mod tether;
pub use bucket::{Bucket, Chore, Pail};
pub use jaws::Jaws;
use states::{Ctx, Flow};
pub use tether::{Gather, Tether, Thirst};

#[cfg(test)]
mod tests {
    use super::*;

    fn run(en: &mut Enemy, player: Vec3, ticks: usize) -> usize {
        (0..ticks)
            .filter(|_| en.tick(player, 1.0 / 60.0).hit)
            .count()
    }

    /// 0269: 공격 `atk` 하나를 `player` 쪽으로 처음부터 쉴 때까지 돌려, 풀린 순간(`Out::blow`)과 맞은 틱을 모은다.
    /// 심기·종 내던지기는 `SPOT`에 심는다.
    fn blows_of(kind: Kind, atk: Atk, player: Vec3) -> (Vec<(Vec3, Blow)>, usize) {
        let mut en = Enemy::new(kind, Vec3::ZERO);
        en.steady = true;
        en.facing = 0.0; // +z
        en.start(atk);
        if matches!(atk, Atk::Plant | Atk::Hurl) {
            en.plant_at = Some(SPOT);
        }
        let (mut blows, mut hits) = (Vec::new(), 0);
        for _ in 0..600 {
            let out = en.tick(player, 1.0 / 60.0);
            blows.extend(out.blow);
            hits += out.hit as usize;
            if matches!(en.state, EState::Recover { .. } | EState::Chase) {
                break;
            }
        }
        (blows, hits)
    }

    /// 0269(사장 "공격예고와 공격 이펙트는 다른 것 … 켜고 끄고와는 상관없이"): 공격이 아닌 껍질 빼고 모든 공격은 풀리는 순간을
    /// 한 번 말한다 — 방랑자가 멀리 있어 빗나가도. 꼴은 공격마다 정해져 있고(`Blow::of`), 심은 자리·떨어진 종은 몸이 아니라 그 자리.
    const SPOT: Vec3 = vec3(0.0, 0.0, 6.0);

    #[test]
    fn every_attack_announces_the_moment_it_lands_hit_or_miss() {
        use Atk::*;
        let cases = [
            (Kind::Husk, Smash),
            (Kind::Warden, Slam),
            (Kind::Thorn, Charge),
            (Kind::Warden, Wave),
            (Kind::Pod, Plant),
            (Kind::Bellkeeper, Toll),
            (Kind::Bellkeeper, Shards),
            (Kind::Warden, Roots),
            (Kind::Bellkeeper, Hurl),
            (Kind::Overseer, Hook),
        ];
        let far = vec3(0.5, 0.0, 40.0);
        for (kind, atk) in cases {
            let (blows, hits) = blows_of(kind, atk, far);
            assert_eq!(hits, 0, "{atk:?}: 멀리 있으면 안 맞는다");
            assert_eq!(blows.len(), 1, "{atk:?}: 풀린 순간 하나 — {blows:?}");
            let (at, blow) = blows[0];
            assert_eq!(
                Some(blow),
                Blow::of(atk, Enemy::new(kind, Vec3::ZERO).def(), 0.0, 0.0).map(|b| {
                    match (b, blow) {
                        // 크기는 판정의 값(고리의 끝·줄의 길이는 월드가 줄인다) — 꼴만 견준다.
                        (Blow::Quake { .. }, Blow::Quake { .. })
                        | (Blow::Line { .. }, Blow::Line { .. })
                        | (Blow::Hook { .. }, Blow::Hook { .. }) => blow,
                        _ => b,
                    }
                }),
                "{atk:?}"
            );
            if matches!(atk, Plant | Hurl) {
                assert!(at.distance(SPOT) < 1e-3, "{atk:?}: 심은 자리에서");
            }
        }
        // 가까이 있으면 맞고, 맞아도 풀린 순간은 하나.
        for (kind, atk) in cases {
            let near = match atk {
                Plant | Hurl => SPOT,
                _ => vec3(0.0, 0.0, 1.6),
            };
            let (blows, hits) = blows_of(kind, atk, near);
            assert_eq!(blows.len(), 1, "{atk:?} 가까이: {blows:?}");
            // 조각은 월드의 탄이 친다 — 몸의 수는 던지기만.
            assert!(hits >= 1 || atk == Shards, "{atk:?} 가까이면 맞는다");
        }
        // 갈고리가 나는 동안은 고리가 없다(상태는 `Wave`를 빌린다) — 사슬은 `hook_front`.
        let mut hook = Enemy::new(Kind::Overseer, Vec3::ZERO);
        hook.start(Hook);
        hook.state = EState::Wave { t: 0.2 };
        assert!(hook.wave_fronts().is_empty() && hook.hook_front().is_some());
        // 껍질 받기는 공격이 아니다 — 아무것도 풀리지 않는다.
        let (blows, hits) = blows_of(Kind::Mossward, Shell, vec3(0.0, 0.0, 1.6));
        assert!(blows.is_empty() && hits == 0);
    }

    /// 0125: 깨진 종지기 — 가까우면 울림 고리와 종 휘두르기를 번갈아, 멀면 조각과 돌진을 번갈아, 아주 멀면 쫓기만.
    #[test]
    fn the_bellkeeper_alternates_toll_and_swing_up_close_and_shards_and_charge_afar() {
        let mut en = Enemy::new(Kind::Bellkeeper, Vec3::ZERO);
        let near = en.def().reach - 0.5;
        let mut seen = Vec::new();
        for _ in 0..4 {
            let a = en.choose(near).unwrap();
            seen.push(a);
            en.start(a);
        }
        assert_eq!(seen, vec![Atk::Toll, Atk::Slam, Atk::Toll, Atk::Slam]);
        // 휘두르기는 앞 부채꼴(둘레 원판이 아니다) — 옆으로 비키면 빈다.
        assert!(matches!(en.tele_shape(), TeleShape::Sector { .. }) || en.atk != Atk::Slam);
        let far = en.def().charge_range - 1.0;
        let a = en.choose(far).unwrap();
        en.start(a);
        let b = en.choose(far).unwrap();
        assert!(
            matches!(
                (a, b),
                (Atk::Shards, Atk::Charge) | (Atk::Charge, Atk::Shards)
            ),
            "{a:?} {b:?}"
        );
        assert_eq!(en.choose(en.def().charge_range + 1.0), None);
    }

    /// 0128: 지연 = 들어 올림은 같고 버팀만 길다, 풀리기 `RELEASE_LEAD`초 전에 소리 한 번. 빠름 = 짧되 바닥 위.
    #[test]
    fn delayed_swings_hold_longer_and_cue_before_the_hit_and_fast_ones_keep_a_floor() {
        use crate::tuning::{DELAY_HOLDS, RELEASE_LEAD, TELE_FLOOR};
        let mut en = Enemy::new(Kind::Bellkeeper, Vec3::ZERO);
        en.steady = true;
        en.start(Atk::Slam);
        let normal = en.tele_dur();
        en.rhythm.tempo = Tempo::Delayed(DELAY_HOLDS[1]);
        assert_eq!(en.lift_dur(), normal, "the lift is the same");
        assert!((en.tele_dur() - normal - DELAY_HOLDS[1]).abs() < 1e-5);
        let p = vec3(0.0, 0.0, -3.0);
        let (mut cue_at, mut hit_at, mut t) = (None, None, 0.0);
        for _ in 0..200 {
            let out = en.tick(p, 1.0 / 60.0);
            t += 1.0 / 60.0;
            if out.release {
                assert!(cue_at.is_none(), "one cue");
                cue_at = Some(t);
            }
            if matches!(en.state, EState::Swing { .. }) && hit_at.is_none() {
                hit_at = Some(t);
            }
        }
        let lead = hit_at.unwrap() - cue_at.unwrap();
        assert!(
            (lead - RELEASE_LEAD).abs() < 0.04,
            "cue {lead:.3}s before the hit"
        );
        en.rhythm.tempo = Tempo::Fast;
        assert!(en.tele_dur() < normal && en.tele_dur() >= TELE_FLOOR - 1e-5);
    }

    /// 0128: 연속 공격 = 같은 공격이 표의 간격(예고 배율) 차례로 더, 다 치면 쉰다. 페인트 = 반 아래 보스가 들다가 다른 공격으로.
    #[test]
    fn chains_follow_the_gap_table_and_feints_switch_the_attack_mid_lift() {
        let mut en = Enemy::new(Kind::Warden, Vec3::ZERO);
        en.steady = true;
        en.start(Atk::Slam);
        en.rhythm.chain_on = true;
        let p = vec3(0.0, 0.0, -2.0);
        let mut tempos = Vec::new();
        for _ in 0..600 {
            let was = en.atk_count;
            en.tick(p, 1.0 / 60.0);
            if en.atk_count != was {
                tempos.push(en.rhythm.tempo);
            }
            if matches!(en.state, EState::Recover { .. }) {
                break;
            }
        }
        let gaps = en.def().rhythm.gaps;
        let want: Vec<Tempo> = gaps.iter().map(|&m| Tempo::Chain(m)).collect();
        assert_eq!(tempos, want, "hits after the first follow the uneven gaps");
        assert!(matches!(en.state, EState::Recover { .. }), "then rests");

        let mut b = Enemy::new(Kind::Bellkeeper, Vec3::ZERO);
        b.steady = true;
        b.roused = true;
        b.start(Atk::Slam);
        b.rhythm.feint = Some(Atk::Toll);
        let lift = b.lift_dur();
        let mut switched_at = None;
        for i in 0..120 {
            b.tick(p, 1.0 / 60.0);
            if b.atk == Atk::Toll && switched_at.is_none() {
                switched_at = Some(i as f32 / 60.0);
            }
        }
        let at = switched_at.expect("feinted into the toll");
        assert!(
            (at - lift * crate::tuning::FEINT_AT).abs() < 0.05,
            "{at} vs {lift}"
        );
    }

    /// 0128 "보스·엘리트 많이, 잡몹 조금": 굴림의 몫이 표대로 — 잡몹은 지연만 가끔, 엘리트는 연속 공격도, 보스는 넷 다(페인트는 반 아래만).
    #[test]
    fn rhythm_odds_follow_the_table_mobs_little_bosses_much() {
        let sample = |kind: Kind, elite: bool, roused: bool| {
            let mut en = Enemy::new(kind, vec3(1.3, 0.0, 2.7));
            if elite {
                en.make_elite(Affix::Hardened);
            }
            en.roused = roused;
            let n = 2000;
            let (mut delay, mut fast, mut chain, mut feint) = (0, 0, 0, 0);
            for _ in 0..n {
                en.start(Atk::Slam);
                delay += matches!(en.rhythm.tempo, Tempo::Delayed(_)) as i32;
                fast += (en.rhythm.tempo == Tempo::Fast) as i32;
                chain += en.rhythm.chain_on as i32;
                feint += en.rhythm.feint.is_some() as i32;
            }
            let f = |c: i32| c as f32 / n as f32;
            (f(delay), f(fast), f(chain), f(feint))
        };
        let (d, f, c, x) = sample(Kind::Husk, false, false);
        assert!(
            (d - 0.25).abs() < 0.04 && f == 0.0 && c == 0.0 && x == 0.0,
            "husk {d} {f} {c} {x}"
        );
        let (d, _, c, _) = sample(Kind::Husk, true, false);
        assert!(
            d > 0.38 && c > 0.2,
            "elite husk delays more and chains: {d} {c}"
        );
        let (_, _, _, x) = sample(Kind::Bellkeeper, false, false);
        assert_eq!(x, 0.0, "no feints before half health");
        let (d, f, c, x) = sample(Kind::Bellkeeper, false, true);
        assert!(
            d > 0.1 && f > 0.05 && c > 0.2 && x > 0.25,
            "bellkeeper roused {d} {f} {c} {x}"
        );
        let mut steady = Enemy::new(Kind::Bellkeeper, Vec3::ZERO);
        steady.steady = true;
        steady.start(Atk::Slam);
        assert_eq!(steady.rhythm.tempo, Tempo::Normal);
    }

    /// 0116 T3: 등급 배율은 한 번만 적용한다(재설정 호출로 체력이 누적 증가하지 않게).
    #[test]
    fn setting_the_same_region_tier_twice_does_not_stack_health() {
        let mut en = Enemy::new(Kind::Husk, Vec3::ZERO);
        let base = en.max_hp;
        en.set_tier(2);
        // 올림은 옛 눈금으로(0158 N0): 잔재 30 × 1.5 = 옛 3 × 1.5 → 5의 열 배 = 50(45가 아니다).
        let tier_two = crate::tuning::scale_up(base, crate::tuning::tier(2).hp);
        assert_eq!((base, tier_two), (30, 50));
        assert_eq!(en.max_hp, tier_two);
        en.hp -= 10;
        en.set_tier(2);
        assert_eq!(en.max_hp, tier_two);
        assert_eq!(
            en.hp,
            tier_two - 10,
            "reapplying the tier must not refill health"
        );
        // 등급을 바꾸면 종 바탕에서 다시 센다(겹치지 않는다), 엘리트 뒤에 불러도 같다.
        en.set_tier(1);
        assert_eq!(en.max_hp, base);
        let mut elite = Enemy::new(Kind::Husk, Vec3::ZERO);
        elite.set_tier(2);
        elite.make_elite(Affix::Hardened);
        let mut late = Enemy::new(Kind::Husk, Vec3::ZERO);
        late.make_elite(Affix::Hardened);
        late.set_tier(2);
        assert_eq!(elite.max_hp, late.max_hp, "order does not matter");
        assert_eq!(elite.max_hp, 100, "old 3 → 5 → 10, times ten");
    }

    /// 0112: 엘리트 = 체력 × `ELITE_HP`(올림)·몸 × `ELITE_SCALE`·성질 하나. 보스는 엘리트가 되지 않는다.
    #[test]
    fn an_elite_has_more_life_a_bigger_body_and_one_affix() {
        use crate::tuning::{ELITE_HP, ELITE_SCALE};
        let mut en = Enemy::new(Kind::Husk, Vec3::ZERO);
        let (hp, r) = (en.max_hp, en.radius);
        en.make_elite(Affix::Hardened);
        assert_eq!(en.max_hp, crate::tuning::scale_up(hp, ELITE_HP));
        assert_eq!((hp, en.max_hp), (30, 60));
        assert_eq!(en.hp, en.max_hp);
        assert!((en.radius - r * ELITE_SCALE).abs() < 1e-5);
        assert_eq!(en.elite, Some(Affix::Hardened));
        let mut boss = Enemy::new(Kind::Warden, Vec3::ZERO);
        let bhp = boss.max_hp;
        boss.make_elite(Affix::Repeating);
        assert_eq!((boss.elite, boss.max_hp), (None, bhp));
    }

    /// 0392 6절: 성질을 둘 겹쳐도 체력 · 몸 · 잔불은 한 번만 오른다 — 둘째로 부른 `make_elite`는 성질만 둘째 칸에 얹는다. 같은 성질을
    /// 또 주거나 셋째를 주면 아무 일도 없다. 등급을 뒤에 바꿔도 엘리트 배율은 한 번이다.
    #[test]
    fn a_second_affix_stacks_without_raising_life_or_body_again() {
        let mut one = Enemy::new(Kind::Husk, Vec3::ZERO);
        one.make_elite(Affix::Splitting);
        let mut two = Enemy::new(Kind::Husk, Vec3::ZERO);
        two.make_elite(Affix::Splitting);
        two.make_elite(Affix::Lingering);
        assert_eq!(
            (two.elite, two.elite_also),
            (Some(Affix::Splitting), Some(Affix::Lingering))
        );
        assert!(
            two.has(Affix::Splitting) && two.has(Affix::Lingering) && !two.has(Affix::Hardened)
        );
        assert_eq!(two.affixes().count(), 2);
        assert_eq!((two.max_hp, two.hp), (one.max_hp, one.hp));
        assert_eq!((two.radius, two.height), (one.radius, one.height));
        assert_eq!(two.body_scale(), one.body_scale());
        assert_eq!(two.ember_worth(1.0), one.ember_worth(1.0));
        assert_eq!(two.rhythm().delay, one.rhythm().delay);
        // 같은 성질 · 셋째 성질은 받지 않는다.
        one.make_elite(Affix::Splitting);
        assert_eq!(one.elite_also, None);
        two.make_elite(Affix::Hardened);
        assert_eq!(
            two.affixes().collect::<Vec<_>>(),
            vec![Affix::Splitting, Affix::Lingering]
        );
        assert_eq!(two.max_hp, one.max_hp);
        // 등급을 뒤에 바꿔도 같다.
        one.set_tier(9);
        two.set_tier(9);
        assert_eq!(two.max_hp, one.max_hp);
        // 보통 개체에는 둘째 칸이 없다.
        let plain = Enemy::new(Kind::Husk, Vec3::ZERO);
        assert_eq!(plain.affixes().count(), 0);
    }

    /// 0112 되풀이: 한 번 친 뒤 쉬지 않고 같은 공격을 예고부터 한 번 더 — 그다음엔 쉰다. 두 번 다 맞힌다.
    #[test]
    fn a_repeating_elite_strikes_twice_then_rests() {
        let mut en = Enemy::new(Kind::Husk, vec3(0.0, 0.0, -1.0));
        en.make_elite(Affix::Repeating);
        let player = Vec3::ZERO;
        let mut teles = 0;
        let mut hits = 0;
        let mut was_tele = false;
        let mut rested = false;
        for _ in 0..240 {
            let out = en.tick(player, 1.0 / 60.0);
            hits += out.hit as usize;
            let tele = matches!(en.state, EState::Tele { .. });
            if tele && !was_tele {
                teles += 1;
            }
            was_tele = tele;
            if matches!(en.state, EState::Recover { .. }) {
                rested = true;
                break;
            }
        }
        assert!(rested);
        assert_eq!(
            (teles, hits),
            (2, 2),
            "two telegraphed blows before resting"
        );
        // 보통 개체는 한 번 치고 쉰다.
        let mut plain = Enemy::new(Kind::Husk, vec3(0.0, 0.0, -1.0));
        let mut hits = 0;
        for _ in 0..240 {
            hits += plain.tick(player, 1.0 / 60.0).hit as usize;
            if matches!(plain.state, EState::Recover { .. }) {
                break;
            }
        }
        assert_eq!(hits, 1);
    }

    /// 0112 굳은: 같은 밀어내기에 덜 밀린다.
    #[test]
    fn a_hardened_elite_budges_less() {
        let mut a = Enemy::new(Kind::Husk, Vec3::ZERO);
        let mut b = Enemy::new(Kind::Husk, Vec3::ZERO);
        b.make_elite(Affix::Hardened);
        for en in [&mut a, &mut b] {
            en.state = EState::Stagger { t: 0.0, dur: 1.0 };
            en.knock = vec3(8.0, 0.0, 0.0);
            for _ in 0..10 {
                en.tick(vec3(0.0, 0.0, 20.0), 1.0 / 60.0);
            }
        }
        assert!(b.pos.x < a.pos.x * 0.5, "{} vs {}", b.pos.x, a.pos.x);
    }

    #[test]
    fn a_husk_walks_up_telegraphs_a_disc_and_smashes_once() {
        let mut en = Enemy::new(Kind::Husk, vec3(0.0, 0.0, -5.0));
        let mut seen_tele = false;
        let mut hits = 0;
        for _ in 0..400 {
            if let Some((_, TeleShape::Disc { .. })) = en.telegraph() {
                seen_tele = true;
            }
            hits += en.tick(Vec3::ZERO, 1.0 / 60.0).hit as usize;
            if hits > 0 {
                break;
            }
        }
        assert!(seen_tele && hits == 1);
    }

    #[test]
    fn a_thornbeast_charges_in_a_straight_line_from_range_and_hits_once() {
        let mut en = Enemy::new(Kind::Thorn, vec3(0.0, 0.0, -6.0));
        en.tick(Vec3::ZERO, 1.0 / 60.0);
        assert_eq!(en.atk, Atk::Charge);
        assert!(matches!(en.telegraph(), Some((_, TeleShape::Lane { .. }))));
        let hits = run(&mut en, Vec3::ZERO, 120);
        assert_eq!(hits, 1, "one hit per charge");
        // 지나쳐 간다(곧게).
        assert!(en.pos.z > -1.0 && en.pos.x.abs() < 0.1, "{:?}", en.pos);
    }

    /// 2026-11-06: 돌진 띠의 채움은 예고 끝이 아니라 몸이 플레이어에 닿는 틱에 다 찬다 — 거리가 달라도.
    #[test]
    fn a_charge_lane_fills_up_exactly_when_the_body_reaches_you() {
        for far in [3.5_f32, 5.0, 6.5] {
            let mut en = Enemy::new(Kind::Thorn, vec3(0.0, 0.0, -far));
            let mut last_k = 0.0;
            let mut hit_k = None;
            for _ in 0..240 {
                let k = en.telegraph().map(|(k, _)| k);
                if let Some(k) = k {
                    assert!(
                        k + 1e-4 >= last_k,
                        "the fill never goes back: {k} < {last_k}"
                    );
                    last_k = k;
                }
                if en.tick(Vec3::ZERO, 1.0 / 60.0).hit {
                    hit_k = Some(last_k);
                    break;
                }
            }
            let k = hit_k.expect("the charge lands");
            assert!(k > 0.96, "{far} m: full when it lands, got {k}");
            assert!(en.telegraph().is_none(), "the lane goes away once it lands");
        }
    }

    #[test]
    fn the_warden_cycles_slam_and_wave_and_wakes_up_faster_at_half_hp() {
        let mut en = Enemy::new(Kind::Warden, vec3(0.0, 0.0, -2.0));
        let mut atks = Vec::new();
        for _ in 0..1200 {
            if let EState::Tele { t: 0.0 } = en.state {
                atks.push(en.atk);
            }
            en.tick(Vec3::ZERO, 1.0 / 60.0);
        }
        assert!(
            atks.contains(&Atk::Slam) && atks.contains(&Atk::Wave),
            "{atks:?}"
        );
        let calm = en.tele_dur();
        en.hp = en.max_hp / 2;
        en.tick(Vec3::ZERO, 1.0 / 60.0);
        // 2단계 전환(0133): 반에서 전환이 시작되고, 터지는 틱에 한 번 `roused`가 나간다.
        assert!(en.roused && en.rising());
        let mut bursts = 0;
        for _ in 0..(crate::tuning::RISE_TIME * 60.0) as usize + 5 {
            bursts += en.tick(Vec3::ZERO, 1.0 / 60.0).roused as u32;
        }
        assert_eq!(bursts, 1);
        assert!(!en.rising());
        assert!(en.tele_dur() < calm || en.atk != Atk::Slam);
    }

    /// 0133: 반에서 하던 공격을 버리고 전환 — 그동안 튕기고(사방), 체력이 시작한 값 아래로 안 깎이고, 터지는 틱에 한 번 밀쳐낸다.
    #[test]
    fn a_boss_at_half_hp_kneels_untouchable_then_bursts_once_and_rises() {
        for kind in [Kind::Warden, Kind::Bellkeeper, Kind::Mossward] {
            let mut en = Enemy::new(kind, vec3(0.0, 0.0, -3.0));
            en.state = EState::Tele { t: 0.1 };
            en.hp = en.max_hp / 2;
            en.tick(Vec3::ZERO, 1.0 / 60.0);
            assert!(en.rising(), "{kind:?}: the attack is dropped");
            assert!(
                en.guards(Vec3::X) && en.guards(-Vec3::Z),
                "{kind:?}: deflects from any side"
            );
            let start = en.hp;
            let mut bursts = Vec::new();
            for i in 0..200 {
                en.hp -= 10; // 어디서 깎여도(넓은 타·되받아친 조각) 전환 동안은 되돌아온다
                let out = en.tick(Vec3::ZERO, 1.0 / 60.0);
                if out.burst {
                    bursts.push(i);
                }
                if en.rising() {
                    assert!(en.hp >= start, "{kind:?}: hp held during the rise");
                }
            }
            assert_eq!(bursts.len(), 1, "{kind:?}: one burst");
            let at = bursts[0] as f32 / 60.0;
            assert!(
                (at - crate::tuning::RISE_BURST).abs() < 0.05,
                "{kind:?}: burst at {at}"
            );
            assert!(!en.rising() && en.roused, "{kind:?}: phase two");
            // 잡몹은 전환하지 않는다.
            let mut mob = Enemy::new(Kind::Husk, Vec3::ZERO);
            mob.hp = 10;
            mob.tick(vec3(0.0, 0.0, 5.0), 1.0 / 60.0);
            assert!(!mob.rising());
        }
    }

    /// 0133 잇기: 2단계의 돌진이 끝나면 쉬지 않고 곧장 한 수(문지기 = 앞 내려치기, 종지기 = 울림) — 한 번만.
    #[test]
    fn phase_two_links_a_follow_up_straight_after_a_charge_once() {
        for (kind, next) in [(Kind::Warden, Atk::Slam), (Kind::Bellkeeper, Atk::Toll)] {
            let mut en = Enemy::new(kind, Vec3::ZERO);
            en.roused = true;
            en.atk = Atk::Charge;
            assert_eq!(en.after_attack(), EState::Tele { t: 0.0 }, "{kind:?}");
            assert_eq!(en.atk, next, "{kind:?}");
            // 이은 공격이 끝나면 쉰다(돌진이 아니니 더 잇지 않고, 이미 이었다).
            assert!(
                matches!(en.after_attack(), EState::Recover { .. }),
                "{kind:?}"
            );
            // 1단계에서는 잇지 않는다.
            let mut calm = Enemy::new(kind, Vec3::ZERO);
            calm.atk = Atk::Charge;
            assert!(
                matches!(calm.after_attack(), EState::Recover { .. }),
                "{kind:?}"
            );
        }
    }

    /// 0185 이끼 덮인 문지기: 2단계에서는 쓸기 뒤 곧장 돌진(돌진 뒤엔 잇지 않는다), 1단계는 쉰다.
    #[test]
    fn the_moss_clad_warden_links_a_dash_after_a_sweep_in_phase_two() {
        let mut en = Enemy::new(Kind::Mossward, Vec3::ZERO);
        en.roused = true;
        en.atk = Atk::Slam;
        assert_eq!(en.after_attack(), EState::Tele { t: 0.0 });
        assert_eq!(en.atk, Atk::Charge);
        assert!(matches!(en.after_attack(), EState::Recover { .. }));
        let mut calm = Enemy::new(Kind::Mossward, Vec3::ZERO);
        calm.atk = Atk::Slam;
        assert!(matches!(calm.after_attack(), EState::Recover { .. }));
    }

    /// 0185 껍질 받기: 붙어 있으면 쓸기 둘 뒤 웅크린다 — 그동안 앞만 막고(옆·뒤는 든다), 바닥 예고·타격이 없고, 느리게 돈다.
    /// 풀리면 보통 쉼보다 긴 틈. 껍질이 아닐 때는 앞도 막지 않는다.
    #[test]
    fn the_moss_clad_warden_shells_its_front_after_two_sweeps_then_opens() {
        let dt = 1.0 / 60.0;
        let player = vec3(0.0, 0.0, 2.0);
        let mut en = Enemy::new(Kind::Mossward, Vec3::ZERO);
        en.state = EState::Chase;
        en.facing = 0.0;
        assert!(!en.guards(vec3(0.0, 0.0, 1.0)), "no shell while not curled");
        let mut seen = Vec::new();
        let mut shell_ticks = 0;
        let mut hits_in_shell = 0;
        for _ in 0..1800 {
            let out = en.tick(player, dt);
            if !seen.contains(&en.atk_count) && matches!(en.state, EState::Tele { .. }) {
                seen.push(en.atk_count);
            }
            if en.shelled() {
                shell_ticks += 1;
                hits_in_shell += out.hit as u32;
                assert!(en.telegraph().is_none(), "no floor tell for the shell");
                let f = en.facing_dir();
                assert!(en.guards(f), "front deflects");
                assert!(!en.guards(-f), "back goes in");
                assert!(!en.guards(vec3(f.z, 0.0, -f.x)), "side goes in");
            }
            if en.atk_count >= 3
                && matches!(en.state, EState::Recover { .. })
                && en.atk == Atk::Shell
            {
                break;
            }
        }
        assert_eq!(en.atk, Atk::Shell, "third move up close is the shell");
        assert_eq!(hits_in_shell, 0);
        let held = shell_ticks as f32 * dt;
        assert!(
            (held - crate::tuning::SHELL_HOLD).abs() < 0.05,
            "held {held}"
        );
        let d = en.def();
        assert!(
            en.recover_dur() > d.recover * 1.2,
            "a clear opening after the shell"
        );
        // 웅크린 동안은 느리게 돈다: 뒤로 돌아간 방랑자를 1초 안에 다 따라오지 못한다.
        let mut c = Enemy::new(Kind::Mossward, Vec3::ZERO);
        c.facing = 0.0;
        c.begin(Atk::Shell);
        for _ in 0..60 {
            c.tick(vec3(0.0, 0.0, -2.0), dt);
        }
        assert!(
            c.shelled() && c.facing_dir().z > -0.5,
            "still facing away-ish: {:?}",
            c.facing_dir()
        );
    }

    /// 0185 틈새 돌진: 돌진 뒤의 쉼이 쓸기 뒤보다 길다(늦게 돈다 — 반격 창).
    #[test]
    fn the_moss_clad_warden_turns_late_after_a_dash() {
        let mut en = Enemy::new(Kind::Mossward, Vec3::ZERO);
        en.atk = Atk::Charge;
        let dash = en.recover_dur();
        en.atk = Atk::Slam;
        assert!(dash > en.recover_dur() * 1.3);
    }

    /// 0133 문지기 2단계: 뿌리 기둥 줄 — 바라보는 쪽 줄 위의 방랑자를 앞머리가 지날 때 한 번 친다, 옆으로 비키면 빈다. 받지 못한다.
    #[test]
    fn warden_roots_hit_along_its_line_once_and_miss_a_step_aside() {
        let run = |player: Vec3| -> u32 {
            let mut en = Enemy::new(Kind::Warden, Vec3::ZERO);
            en.roused = true;
            en.facing = 0.0; // +Z
            en.atk = Atk::Roots;
            en.charge.len = ROOTS_LEN;
            en.state = EState::Wave { t: 0.0 };
            let mut hits = 0;
            for _ in 0..120 {
                hits += en.tick(player, 1.0 / 60.0).hit as u32;
                if !matches!(en.state, EState::Wave { .. }) {
                    break;
                }
            }
            hits
        };
        assert_eq!(run(vec3(0.0, 0.0, 6.0)), 1, "on the line");
        assert_eq!(run(vec3(0.6, 0.0, 9.0)), 1, "near the line, far along");
        assert_eq!(run(vec3(2.5, 0.0, 6.0)), 0, "a step aside");
        assert_eq!(run(vec3(0.0, 0.0, -4.0)), 0, "behind");
        let mut en = Enemy::new(Kind::Warden, Vec3::ZERO);
        en.begin(Atk::Roots);
        assert!(!en.parryable());
        assert!(matches!(en.tele_shape(), TeleShape::Row { n, .. } if n >= 5));
        // 벽·기둥 앞에서 멈춘다(월드가 길이를 줄인다 — 돌진과 같은 칸): 줄도 짧고, 그 너머는 안 맞는다.
        en.set_charge_room(4.0, Vec3::ZERO);
        let TeleShape::Row { n, .. } = en.tele_shape() else {
            unreachable!()
        };
        assert!(n <= 3, "short row before a pillar: {n}");
        en.facing = 0.0;
        en.state = EState::Wave { t: 0.0 };
        let mut hits = 0;
        for _ in 0..120 {
            hits += en.tick(vec3(0.0, 0.0, 7.0), 1.0 / 60.0).hit as u32;
        }
        assert_eq!(hits, 0, "beyond the pillar");
        // 2단계에서만 고른다.
        let mut seen = false;
        let mut w = Enemy::new(Kind::Warden, vec3(0.0, 0.0, -7.0));
        w.roused = true;
        for _ in 0..3000 {
            if w.atk == Atk::Roots {
                seen = true;
                break;
            }
            w.tick(Vec3::ZERO, 1.0 / 60.0);
            w.pos = vec3(0.0, 0.0, -7.0);
        }
        assert!(seen, "phase two picks roots");
    }

    /// 0133 종지기 2단계: 종 내던지기 — 예고 첫 틱의 자리에 떨어지고(원판), 떨어진 자리가 가운데인 고리 한 겹.
    #[test]
    fn bellkeeper_hurls_the_bell_to_where_you_stood_then_rings_from_there() {
        let mut en = Enemy::new(Kind::Bellkeeper, Vec3::ZERO);
        en.roused = true;
        en.atk_count = 1; // 셋에 한 번
        let target = vec3(0.0, 0.0, 8.0);
        en.tick(target, 1.0 / 60.0);
        assert_eq!(en.atk, Atk::Hurl);
        assert_eq!(en.plant_at.map(|p| (p.x, p.z)), Some((0.0, 8.0)));
        assert_eq!(en.tele_at(), en.plant_at);
        // 자리를 떠나도 떨어지는 곳은 그대로 — 원판 밖이면 안 맞는다.
        let mut hit_disc = false;
        let away = vec3(5.0, 0.0, 8.0);
        while matches!(en.state, EState::Tele { .. }) {
            hit_disc |= en.tick(away, 1.0 / 60.0).hit;
        }
        hit_disc |= en.tick(away, 1.0 / 60.0).hit;
        assert!(!hit_disc, "stepped out of the disc");
        // 그다음 고리는 떨어진 자리에서 퍼진다: 거기서 5m = 고리가 닿는다(몸에서는 9m 넘게 떨어져 있어도).
        assert_eq!(en.wave_center(), target);
        let mut ring = false;
        for _ in 0..240 {
            ring |= en.tick(away, 1.0 / 60.0).hit;
            if matches!(en.state, EState::Recover { .. }) {
                break;
            }
        }
        assert!(ring, "the ring from the landing reaches");
        assert!(en.plant_at.is_none(), "cleared after");
        // 원판 안이면 떨어지는 순간 맞는다.
        let mut en = Enemy::new(Kind::Bellkeeper, Vec3::ZERO);
        en.roused = true;
        en.atk_count = 1;
        en.tick(target, 1.0 / 60.0);
        let mut hit = false;
        for _ in 0..120 {
            hit |= en.tick(target, 1.0 / 60.0).hit;
            if matches!(en.state, EState::Wave { .. }) {
                break;
            }
        }
        assert!(hit, "under the bell");
    }

    #[test]
    fn a_pod_plants_where_you_stood_and_only_hits_if_you_stay() {
        // 0120: 심는 순간의 플레이어 자리에 원판 — 끝 = 판정. 비켜 서면 맞지 않는다.
        for (stay, want) in [(true, 1), (false, 0)] {
            let mut en = Enemy::new(Kind::Pod, vec3(0.0, 0.0, -7.0));
            let mut hits = 0;
            let mut p = Vec3::ZERO;
            for _ in 0..240 {
                if en.plant_at.is_some() && !stay {
                    p = vec3(3.0, 0.0, 0.0);
                }
                hits += en.tick(p, 1.0 / 60.0).hit as usize;
                if en.state == (EState::Recover { t: 0.0 }) {
                    break;
                }
            }
            assert_eq!(hits, want, "stay {stay}");
            assert!(
                !en.parryable() || en.atk != Atk::Plant,
                "a planted disc is to be avoided, not parried"
            );
        }
        // 멀면 다가오기만 한다.
        let mut far = Enemy::new(Kind::Pod, vec3(0.0, 0.0, -20.0));
        assert_eq!(run(&mut far, Vec3::ZERO, 60), 0);
        assert!(far.plant_at.is_none() && far.pos.z > -20.0);
    }

    #[test]
    fn a_shellback_guards_its_front_only_and_not_while_broken() {
        let mut en = Enemy::new(Kind::Shell, vec3(0.0, 0.0, -1.5));
        en.facing = 0.0; // +z = 플레이어 쪽
        assert!(en.guards(vec3(0.0, 0.0, 1.0)), "front");
        assert!(en.guards(vec3(0.5, 0.0, 1.0)), "inside 120°");
        assert!(!en.guards(vec3(1.0, 0.0, 0.0)), "side");
        assert!(!en.guards(vec3(0.0, 0.0, -1.0)), "back");
        en.stance.broken = 1.0;
        assert!(
            !en.guards(vec3(0.0, 0.0, 1.0)),
            "broken poise drops the guard"
        );
        assert!(
            !Enemy::new(Kind::Husk, Vec3::ZERO).guards(Vec3::Z),
            "husks never guard"
        );
    }

    #[test]
    fn a_dormant_warden_does_nothing() {
        let mut en = Enemy::new(Kind::Warden, vec3(0.0, 0.0, -2.0));
        en.state = EState::Dormant;
        assert_eq!(run(&mut en, Vec3::ZERO, 300), 0);
        assert_eq!(en.state, EState::Dormant);
    }
}

/// 사슬에 묶인 권양지기(0208)의 수.
#[cfg(test)]
mod overseer_tests {
    use super::*;

    fn awake() -> Enemy {
        let mut en = Enemy::new(Kind::Overseer, Vec3::ZERO);
        en.state = EState::Chase;
        en
    }

    /// 사슬이 끊기기 전: 붙으면 내려치기 둘에 사슬 휘두르기(고리) 하나, 떨어지면 갈고리(띠 — 받아친다)와 추(원판)를 번갈아.
    /// 끊긴 뒤: 떨어지면 돌진.
    #[test]
    fn the_overseer_slams_and_sweeps_up_close_and_hooks_or_drops_the_weight_afar() {
        let mut en = awake();
        let d = en.def();
        let near = d.reach - 0.6;
        let mut seen = Vec::new();
        for _ in 0..3 {
            seen.push(en.choose(near).unwrap());
            en.atk_count += 1;
        }
        assert_eq!(seen, [Atk::Slam, Atk::Slam, Atk::Wave]);
        en.atk_count = 0;
        let far = 9.0;
        let a = en.choose(far).unwrap();
        en.atk_count += 1;
        let b = en.choose(far).unwrap();
        assert_eq!((a, b), (Atk::Hook, Atk::Hurl));
        en.atk = Atk::Hook;
        assert!(en.parryable(), "the hook is a lane — parry it");
        en.unchained = true;
        en.atk_count = 0;
        assert_eq!(
            en.choose(far),
            Some(Atk::Charge),
            "unchained, it runs at you"
        );
    }

    /// 사슬: 끊기기 전에는 처음 자리에서 `CHAIN_LEN` 밖으로 못 간다 — 끊긴 뒤에는 쫓아온다.
    #[test]
    fn the_chain_holds_it_until_it_snaps() {
        let mut en = awake();
        let far = vec3(0.0, 0.0, -40.0);
        for _ in 0..600 {
            en.tick(far, 1.0 / 60.0);
        }
        assert!(
            vec3(en.pos.x, 0.0, en.pos.z).length() <= crate::tuning::CHAIN_LEN + 1e-3,
            "{:?}",
            en.pos
        );
        en.unchained = true;
        en.roused = true;
        for _ in 0..600 {
            en.tick(far, 1.0 / 60.0);
        }
        assert!(
            en.pos.length() > crate::tuning::CHAIN_LEN + 3.0,
            "free to chase"
        );
    }

    /// 단계: 반 아래에서 2단계(`roused`), 넷에 하나 아래에서 사슬이 끊긴다(3단계 — 두 번째 전환, 그동안 맞지 않는다).
    #[test]
    fn the_overseer_has_three_phases() {
        let mut en = awake();
        let max = en.max_hp;
        en.hp = max / 2 - 1;
        en.tick(vec3(0.0, 0.0, -3.0), 1.0 / 60.0);
        assert!(en.roused && !en.unchained && en.rising());
        for _ in 0..600 {
            en.tick(vec3(0.0, 0.0, -3.0), 1.0 / 60.0);
        }
        assert!(!en.rising());
        en.hp = max / 4 - 1;
        let out = en.tick(vec3(0.0, 0.0, -3.0), 1.0 / 60.0);
        assert!(out.unchained && en.unchained && en.rising());
        // 다른 문지기는 3단계가 없다.
        let mut moss = Enemy::new(Kind::Mossward, Vec3::ZERO);
        moss.state = EState::Chase;
        moss.roused = true;
        moss.hp = moss.max_hp / 5;
        moss.tick(vec3(0.0, 0.0, -3.0), 1.0 / 60.0);
        assert!(!moss.unchained);
    }
}

/// 작업층의 재활동체(0208 S4-3).
#[cfg(test)]
mod works_tests {
    use super::*;

    /// 되풀이꾼: 붙으면 내려찍기를 같은 박자로 셋 — 세 타의 예고 길이가 같다(지연·빠름이 없다).
    #[test]
    fn the_repeater_strikes_three_times_on_the_same_beat() {
        let mut en = Enemy::new(Kind::Repeater, Vec3::ZERO);
        en.state = EState::Chase;
        let p = vec3(0.0, 0.0, -1.2);
        let mut hits: Vec<usize> = Vec::new();
        let mut teles = Vec::new();
        let mut was_tele = false;
        for k in 0..600 {
            let out = en.tick(p, 1.0 / 60.0);
            let tele = matches!(en.state, EState::Tele { .. });
            if tele && !was_tele {
                teles.push(en.tele_dur());
            }
            was_tele = tele;
            if out.hit {
                hits.push(k);
            }
            if hits.len() >= 3 {
                break;
            }
        }
        assert_eq!(hits.len(), 3, "three blows");
        assert!(teles.len() >= 3);
        assert!(
            teles[..3].iter().all(|t| (t - teles[0]).abs() < 1e-4),
            "the same beat: {teles:?}"
        );
        // 세 타 사이가 쉬기 없이 이어진다(되풀이 — 같은 간격).
        let (a, b) = (hits[1] - hits[0], hits[2] - hits[1]);
        assert!(a.abs_diff(b) <= 1, "{hits:?}");
    }

    /// 등짐꾼: 떨어져 있으면 띠 예고 뒤 곧게 밀고 온다(받아친다 — 돌진은 띠). 짐이 깨지면(0216 W2) 밀고 오지 못한다.
    #[test]
    fn the_packbearer_drives_its_load_straight_at_you() {
        let en = Enemy::new(Kind::Packbearer, Vec3::ZERO);
        assert_eq!(en.choose(6.0), Some(Atk::Charge));
        assert_eq!(en.choose(1.0), Some(Atk::Smash));
        let mut en = en;
        en.atk = Atk::Charge;
        assert!(en.parryable());
        assert!(matches!(en.tele_shape(), TeleShape::Lane { .. }));
        en.load_lost = true;
        assert_eq!(en.choose(6.0), None, "no load to drive");
        assert_eq!(en.choose(1.0), Some(Atk::Smash));
    }
}

/// 필드 보스 — 고요한 사슴(0270 D).
#[cfg(test)]
mod stag_tests {
    use super::*;
    use crate::tuning::{FIELD_SETTLE, FIELD_WAKE, STAG_CHARGE_MIN, STOMP_FAN_DEG};

    const DT: f32 = 1.0 / 60.0;

    fn stag() -> Enemy {
        let mut en = Enemy::new(Kind::Stag, Vec3::ZERO);
        en.steady = true;
        en.facing = 0.0; // +z
        en
    }

    /// 수 고르기: 붙으면 뿔 쓸기(부채꼴 — 받아친다), 떨어지면 돌진(띠 — 받아친다), 셋째마다 내려 딛기(원판 + 뿌리 줄 —
    /// 받지 못한다). 어중간한 거리에서는 다가가고, 돌진이 닿지 않을 만큼 멀면 쫓기만 한다.
    #[test]
    fn the_stag_sweeps_up_close_charges_from_afar_and_stomps_every_third() {
        let mut en = stag();
        let d = en.def();
        let near = d.reach - 1.0;
        // 돌진할 만큼 멀고 뿌리 줄은 닿는 거리.
        let far = 8.0;
        assert!(far > STAG_CHARGE_MIN && far < ROOTS_LEN - 1.0 && far < d.charge_range);
        let mut seen = Vec::new();
        for dist in [near, far, near, near, far, far, near, near, far] {
            let a = en.choose(dist).unwrap();
            seen.push(a);
            en.start(a);
        }
        use Atk::{Charge, Slam, Stomp};
        assert_eq!(
            seen,
            vec![Slam, Charge, Stomp, Slam, Charge, Stomp, Slam, Slam, Stomp]
        );
        let mut en = stag();
        assert_eq!(en.choose(STAG_CHARGE_MIN - 0.2), None, "walks closer");
        assert_eq!(en.choose(d.charge_range + 1.0), None, "too far to run");
        // 읽는 법은 있는 꼴 그대로: 부채꼴·띠는 받아치고, 원판(+ 줄지은 원)은 피한다.
        en.start(Slam);
        assert!(en.parryable());
        assert!(matches!(en.tele_shape(), TeleShape::Sector { arc, .. } if arc >= 120.0));
        assert!(en.tele_more().is_empty());
        en.start(Charge);
        assert!(en.parryable());
        assert!(matches!(en.tele_shape(), TeleShape::Lane { .. }));
        en.start(Stomp);
        assert!(!en.parryable());
        assert_eq!(
            en.tele_shape(),
            TeleShape::Disc {
                r: STOMP_R + PLAYER_RADIUS
            }
        );
        let more = en.tele_more();
        assert_eq!(more.len(), 1, "one line of roots in phase one");
        assert!(matches!(more[0], (yaw, TeleShape::Row { .. }) if yaw == 0.0));
        // 셋째 차례여도 뿌리 줄이 닿지 않을 만큼 멀면 딛지 않는다.
        let mut en = stag();
        en.atk_count = 2;
        assert_eq!(en.choose(ROOTS_LEN + 1.0), Some(Charge));
    }

    /// 앞발이 막 닿는 틱부터 쉴 때까지, `p`에 선 방랑자가 맞은 횟수(원판 + 뿌리 줄).
    fn landing_hits(en: &mut Enemy, p: Vec3) -> usize {
        en.start(Atk::Stomp);
        en.state = EState::Swing { t: 0.0 };
        let mut n = 0;
        while !matches!(en.state, EState::Recover { .. }) {
            n += en.tick(p, DT).hit as usize;
        }
        n
    }

    /// 내려 딛기를 `player(틱)`의 자리로 처음부터 쉴 때까지 돌린다 — (풀린 순간들, 맞은 틱들, 예고가 끝난 틱).
    fn stomp(en: &mut Enemy, player: impl Fn(usize) -> Vec3) -> (Vec<Blow>, Vec<usize>, usize) {
        en.start(Atk::Stomp);
        let (mut blows, mut hits, mut landed) = (Vec::new(), Vec::new(), 0);
        for k in 0..600 {
            let tele = matches!(en.state, EState::Tele { .. });
            let out = en.tick(player(k), DT);
            if tele && !matches!(en.state, EState::Tele { .. }) {
                landed = k + 1;
            }
            blows.extend(out.blow.map(|b| b.1));
            if out.hit {
                hits.push(k);
            }
            if matches!(en.state, EState::Recover { .. }) {
                break;
            }
        }
        (blows, hits, landed)
    }

    /// 내려 딛기: 앞발이 닿는 틱에 몸 둘레 원판 안이면 맞고(어느 쪽에 서 있든), 곧이어 딛은 자리에서 바라보는 쪽으로 뿌리 줄이
    /// 솟아 줄 위의 방랑자를 한 번 친다 — 원판 밖·줄 옆이면 맞지 않는다. 풀린 순간은 둘(둘레 쿵 → 줄).
    #[test]
    fn the_stomp_shakes_a_disc_around_the_body_then_roots_rise_in_a_line() {
        // 원판 밖·줄 옆(멀리): 안 맞는다.
        let (blows, hits, _) = stomp(&mut stag(), |_| vec3(30.0, 0.0, 30.0));
        assert!(hits.is_empty());
        assert!(
            matches!(
                blows[..],
                [Blow::Around { r }, Blow::Line { len }] if r == STOMP_R && len == ROOTS_LEN
            ),
            "{blows:?}"
        );
        // 등 뒤(−z)의 원판 안: 딛는 틱에 맞는다 — 예고가 끝난 바로 그 틱.
        let mut en = stag();
        let behind = vec3(0.0, 0.0, -(STOMP_R - 0.5));
        // 방랑자 쪽으로 돌지 않게 붙들어 둔다(등 뒤도 원판이다).
        let (_, hits, landed) = stomp(&mut en, move |_| behind);
        assert_eq!(hits.first().copied(), Some(landed), "{hits:?} at {landed}");
        // 원판 바로 밖은 딛는 틱에 안 맞는다.
        let just_out = vec3(STOMP_R + PLAYER_RADIUS + 0.2, 0.0, 0.0);
        assert_eq!(landing_hits(&mut stag(), just_out), 0);
        assert_eq!(landing_hits(&mut stag(), just_out - vec3(0.4, 0.0, 0.0)), 1);
        // 줄 위(원판 밖 7m 앞): 딛는 틱이 아니라 앞머리가 닿을 때 한 번.
        let ahead = vec3(0.0, 0.0, 7.0);
        let (_, hits, landed) = stomp(&mut stag(), move |_| ahead);
        assert_eq!(hits.len(), 1, "{hits:?}");
        let want = landed + ((7.0 - 1.8) / ROOTS_SPEED / DT) as usize;
        assert!(
            hits[0] > landed && hits[0] <= want + 12,
            "{hits:?} {landed}"
        );
        // 줄에서 옆으로 2m 비켜 서 있으면 안 맞는다 — 옆으로 비킨다.
        assert_eq!(landing_hits(&mut stag(), vec3(2.0, 0.0, 7.0)), 0);
        // 고리는 없다(상태는 `Wave`를 빌린다) — 뿌리 줄의 앞머리만.
        let mut en = stag();
        en.start(Atk::Stomp);
        en.state = EState::Wave { t: 0.3 };
        assert!(en.wave_fronts().is_empty() && en.roots_front().is_some());
    }

    /// 2단계(체력 반 아래): 쉬는 틈이 짧고, 돌진 끝에 돌아서 한 번 더 잇고(한 번만 — 그 뒤는 긴 틈), 내려 딛기의 뿌리 줄이
    /// 세 줄 부채꼴이 된다(양옆 `STOMP_FAN_DEG`). 1단계에는 옆 줄이 없다.
    #[test]
    fn in_phase_two_the_stag_rests_less_links_a_second_charge_and_fans_three_root_lines() {
        let mut one = stag();
        one.atk = Atk::Slam;
        let mut two = stag();
        two.atk = Atk::Slam;
        two.roused = true;
        assert!(two.recover_dur() < one.recover_dur());
        // 돌진 뒤의 틈은 길다(쓸기 뒤보다).
        one.atk = Atk::Charge;
        assert!(one.recover_dur() > one.def().recover * 1.5);
        // 잇기: 1단계는 돌진 뒤 쉰다, 2단계는 곧장 돌진 하나 더 — 그 뒤는 쉰다.
        let mut en = stag();
        en.start(Atk::Charge);
        assert_eq!(en.after_attack(), EState::Recover { t: 0.0 });
        let mut en = stag();
        en.roused = true;
        en.start(Atk::Charge);
        let n = en.atk_count;
        assert!(matches!(en.after_attack(), EState::Tele { .. }));
        assert_eq!((en.atk, en.atk_count), (Atk::Charge, n + 1), "a second run");
        assert_eq!(en.after_attack(), EState::Recover { t: 0.0 }, "only once");
        // 세 줄 부채꼴: 예고도, 판정도.
        let fan = STOMP_FAN_DEG.to_radians();
        let mut en = stag();
        en.start(Atk::Stomp);
        assert_eq!(en.root_lines().len(), 1);
        en.roused = true;
        let lines = en.root_lines();
        assert_eq!(lines.len(), 3);
        assert!((lines[1].0 + fan).abs() < 1e-5 && (lines[2].0 - fan).abs() < 1e-5);
        assert_eq!(en.tele_more().len(), 3);
        // 옆 줄 위 7m: 2단계에는 맞고 1단계에는 안 맞는다.
        let on_side = vec3(fan.sin_d(), 0.0, fan.cos_d()) * 7.0;
        let hit_by = |roused: bool| {
            let mut en = stag();
            en.roused = roused;
            landing_hits(&mut en, on_side)
        };
        assert_eq!(hit_by(true), 1);
        assert_eq!(hit_by(false), 0);
        // 벽 앞까지만: 월드가 줄인 옆 줄은 그 끝을 넘어 치지 않는다.
        let mut en = stag();
        en.roused = true;
        en.start(Atk::Stomp);
        en.set_fan_room(4.0, 4.0);
        en.state = EState::Swing { t: 0.0 };
        let mut n = 0;
        while !matches!(en.state, EState::Recover { .. }) {
            n += en.tick(on_side, DT).hit as usize;
        }
        assert_eq!(n, 0, "the side lines stop at the wall");
    }

    /// 기다림: 제 터에 다리를 접고 엎드려 있다(맞지도 락온에 잡히지도 않는다). 깨우면 일어서는 동안(`FIELD_WAKE`)은 아직
    /// 맞지 않지만 락온에는 잡히고(0149), 다 서면 쫓는다. 제자리로 돌아오면 다시 엎드린다 — 체력 가득·타입 게이지 지움·1단계부터.
    #[test]
    fn the_stag_lies_in_wait_rises_when_stirred_and_lies_down_again_at_home_made_whole() {
        let home = vec3(4.0, 0.0, -2.0);
        let mut en = Enemy::new(Kind::Stag, home);
        assert!(en.field && en.boss);
        en.lie_in_wait(1.0);
        let far = home + vec3(0.0, 0.0, 40.0);
        assert!(en.lying() && !en.active() && !en.lockable());
        assert_eq!(en.stand, 0.0);
        // 깨우지 않으면 엎드린 채 — 곁에 와도 제 틱만으로는 일어나지 않는다(월드가 깨운다: 보이는 자리·맞힘).
        for _ in 0..120 {
            en.tick(home + vec3(1.0, 0.0, 0.0), DT);
        }
        assert!(en.lying() && en.pos == home);
        assert!(en.stir());
        assert!(!en.stir(), "already rising");
        assert!(!en.lying() && !en.active() && en.lockable());
        let ticks = (FIELD_WAKE / DT).ceil() as usize;
        for _ in 0..ticks - 2 {
            en.tick(far, DT);
        }
        assert!(
            en.state == EState::Dormant && en.stand > 0.9,
            "{}",
            en.stand
        );
        for _ in 0..4 {
            en.tick(far, DT);
        }
        assert_eq!(en.state, EState::Chase);
        assert!(en.active() && !en.waking && en.stand == 1.0);
        // 싸우다 다쳐 2단계가 된 뒤, 돌아가게 되면(월드의 끈) 걸어서 제자리로.
        en.pos = home + vec3(0.0, 0.0, 6.0);
        en.hp = en.max_hp / 3;
        en.roused = true;
        en.atk_count = 7;
        en.exposed = 1.0;
        let who = crate::status::Who {
            boss: true,
            elite: false,
            mult: en.def().ail,
        };
        en.ail.build(crate::status::Kind::Sharp, 10.0, &who);
        assert_ne!(en.ail, crate::status::Ail::default());
        en.state = EState::Return;
        let mut k = 0;
        while en.state == EState::Return && k < 2000 {
            en.tick(far, DT);
            k += 1;
        }
        assert!(en.lying(), "lies down again: {:?}", en.state);
        assert!(vec3(en.pos.x - home.x, 0.0, en.pos.z - home.z).length() <= 0.4);
        assert_eq!(en.hp, en.max_hp, "made whole");
        assert_eq!(en.ail, crate::status::Ail::default(), "ailments cleared");
        assert!(!en.roused && en.atk_count == 0 && en.exposed == 0.0);
        assert_eq!(en.facing, 1.0, "faces the way it lay");
        // 다시 눕는다(`FIELD_SETTLE`) — 그 사이에 깨우면 그 자리에서 다시 일어선다.
        assert_eq!(en.stand, 1.0);
        for _ in 0..(FIELD_SETTLE / DT * 0.5) as usize {
            en.tick(far, DT);
        }
        assert!(en.stand > 0.3 && en.stand < 0.7, "{}", en.stand);
        for _ in 0..(FIELD_SETTLE / DT) as usize {
            en.tick(far, DT);
        }
        assert_eq!(en.stand, 0.0);
        // 엎드린 채로는 체력 반 아래의 전환(2단계)도 시작하지 않는다.
        en.hp = 1;
        en.tick(far, DT);
        assert!(en.lying() && !en.roused);
    }
}

/// 필드 보스 — 집 진 집게(0349).
#[cfg(test)]
mod roller_tests {
    use super::*;
    use crate::tuning::{
        SEED_BALL_HP, SEED_BODY_BACK, SEED_BODY_EASE, SEED_CHARGE_MIN, SEED_DASH_RECOVER,
        SEED_SHORT, SEED_SPILL, SEED_STUCK,
    };

    const DT: f32 = 1.0 / 60.0;

    fn roller() -> Enemy {
        let mut en = Enemy::new(Kind::Roller, Vec3::ZERO);
        en.steady = true;
        en.facing = 0.0; // +z
        en
    }

    /// 수 고르기: 붙으면 씨앗 걷어차기(부채꼴 — 받아친다), 떨어지면 씨앗을 굴려 온다(줄지은 원 — 받지 못한다). 어중간한 거리에서는
    /// 다가가고, 구를 길이 닿지 않을 만큼 멀면 쫓기만 한다.
    #[test]
    fn the_roller_kicks_up_close_and_rolls_the_seed_in_from_afar() {
        let en = roller();
        let d = en.def();
        assert!(en.balled() && en.ball == SEED_BALL_HP);
        assert_eq!(en.choose(d.reach - 1.0), Some(Atk::Slam));
        assert_eq!(en.choose(8.0), Some(Atk::Charge));
        assert_eq!(en.choose(d.charge_range - 0.5), Some(Atk::Charge));
        assert_eq!(en.choose(SEED_CHARGE_MIN - 0.2), None, "walks closer");
        assert_eq!(en.choose(d.charge_range + 1.0), None, "too far to roll");
        // 붙어만 있어도 셋째마다는 굴린다(걷어차기 둘 · 굴리기 하나).
        let mut en = roller();
        let mut seen = Vec::new();
        for _ in 0..6 {
            let a = en.choose(d.reach - 1.0).unwrap();
            seen.push(a);
            en.start(a);
        }
        use Atk::{Charge, Slam};
        assert_eq!(seen, vec![Slam, Slam, Charge, Slam, Slam, Charge]);
        // 읽는 법은 있는 꼴 그대로: 부채꼴은 받아치고, 원(줄지은 원)은 피한다.
        let mut en = roller();
        en.start(Atk::Slam);
        assert!(en.parryable() && !en.rolls());
        assert!(matches!(en.tele_shape(), TeleShape::Sector { .. }));
        en.start(Atk::Charge);
        assert!(en.rolls() && !en.parryable());
        let TeleShape::Row { n, r, step, start } = en.tele_shape() else {
            panic!("the roll reads as a row of discs");
        };
        // 원들이 길 끝(+ 닿는 거리)까지 겹쳐 덮는다.
        assert!(r == en.touch() && step < 2.0 * r && start == 0.0);
        assert!((n - 1) as f32 * step >= en.charge.len);
    }

    /// 벽에 끊긴 굴리기는 길게 멈춘다(`SEED_STUCK` — 돌아 들어가 몸을 치는 틈), 벽에 안 닿고 다 구른 뒤의 틈은 그보다 짧다.
    #[test]
    fn a_roll_cut_short_by_a_wall_holds_the_roller_far_longer_than_a_free_one() {
        let mut free = roller();
        free.start(Atk::Charge);
        assert_eq!(free.charge.len, free.charge_reach());
        assert!(!free.stuck());
        let mut held = roller();
        held.start(Atk::Charge);
        held.set_charge_room(5.0, vec3(0.0, 0.0, 8.0));
        assert!(held.stuck());
        let d = held.def();
        assert_eq!(free.recover_dur(), d.recover * SEED_DASH_RECOVER);
        assert_eq!(held.recover_dur(), d.recover * SEED_STUCK);
        assert!(held.recover_dur() > free.recover_dur() + 1.0);
        // 걷어차기 뒤의 틈은 그대로다.
        held.start(Atk::Slam);
        assert_eq!(held.recover_dur(), d.recover);
    }

    /// 앞의 타는 씨앗이 받는다(바라보는 쪽 `SEED_BALL_ARC` 안) — 옆 · 뒤는 몸이다. 휘청이는 동안 · 자세가 깨진 동안 · 엎드린
    /// 동안에는 앞의 타도 몸에 든다.
    #[test]
    fn the_seed_takes_blows_from_the_front_and_the_body_takes_the_rest() {
        let mut en = roller();
        let front = vec3(0.0, 0.0, 1.0);
        assert!(en.ball_takes(front));
        assert!(
            en.ball_takes(vec3(0.9, 0.0, 0.5).normalize()),
            "front quarter"
        );
        assert!(!en.ball_takes(vec3(1.0, 0.0, 0.0)), "the side is the body");
        assert!(!en.ball_takes(-front), "the back is the body");
        en.state = EState::Stagger { t: 0.0, dur: 1.0 };
        assert!(!en.ball_takes(front), "a staggered roller is open");
        en.state = EState::Chase;
        en.stance.broken = 1.0;
        assert!(!en.ball_takes(front), "so is a broken posture");
        en.stance.broken = 0.0;
        en.lie_in_wait(0.0);
        assert!(!en.ball_takes(front), "and one lying in wait");
    }

    /// 2단계는 체력 반이 아니라 씨앗이 깨질 때 온다: 몸만 쳐서 체력이 바닥나도 전환은 없고, 씨앗이 깨지면 그 자리를 남기고
    /// (`seeded`) 나동그라져 길게 휘청인다(`SEED_SPILL`) — 그 뒤의 돌진은 짧고(`SEED_SHORT`), 한 번 더 잇고, 받아칠 수 있는 띠다.
    #[test]
    fn only_the_broken_seed_brings_phase_two_and_then_the_charge_is_short_chained_and_parryable() {
        let far = vec3(0.0, 0.0, 30.0);
        let mut en = roller();
        en.hp = en.max_hp / 5;
        for _ in 0..30 {
            en.tick(far, DT);
        }
        assert!(!en.roused && !matches!(en.state, EState::Rise { .. }));
        assert!(en.balled(), "the seed is whole");
        let full = en.charge_reach();
        // 씨앗을 깎는다: 마지막 타에 깨진다.
        assert!(!en.hit_ball(SEED_BALL_HP - 1));
        assert!(en.balled() && en.seeded.is_none());
        assert!(en.hit_ball(1));
        assert!(!en.balled() && en.roused);
        // 보스 공통의 전환(맞지 않는 `Rise`)이 아니라 긴 휘청이다 — 씨앗을 깬 값.
        assert_eq!(
            en.state,
            EState::Stagger {
                t: 0.0,
                dur: SEED_SPILL
            }
        );
        let at = en.seeded.expect("the broken seed leaves its spot");
        assert!(at.distance(en.pos) > 0.1, "ahead of the body");
        assert!(!en.hit_ball(50), "nothing left to break");
        // 몸의 그림은 싹이 돋은 시각부터 제자리로 돌아온다.
        assert_eq!(roller().body_back(0.0), SEED_BODY_BACK);
        en.sprout = Some((at, 10.0));
        assert_eq!(en.body_back(10.0), SEED_BODY_BACK);
        assert_eq!(en.body_back(10.0 + SEED_BODY_EASE * 1.5), 0.0);
        // 일어선 뒤: 짧은 맨몸 돌진 — 띠(받아친다), 한 번 더 잇는다.
        en.state = EState::Chase;
        assert_eq!(en.charge_reach(), full * SEED_SHORT);
        assert_eq!(en.choose(en.charge_reach() - 0.5), Some(Atk::Charge));
        assert_eq!(en.choose(en.charge_reach() + 0.5), None, "walks closer");
        en.start(Atk::Charge);
        assert!(!en.rolls() && en.parryable() && !en.stuck());
        assert!(matches!(en.tele_shape(), TeleShape::Lane { .. }));
        assert_eq!(en.charge.len, full * SEED_SHORT);
        assert_eq!(en.link_after(), Some(Atk::Charge));
        // 붙어 있으면 걷어차고, 걷어찬 다음에는 붙어 있어도 들이받는다.
        let near = en.def().reach - 1.0;
        assert_eq!(en.choose(near), Some(Atk::Slam));
        en.start(Atk::Slam);
        assert_eq!(en.choose(near), Some(Atk::Charge));
        en.start(Atk::Charge);
        // 씨앗이 있는 동안은 잇지 않는다(2단계가 아니다).
        let mut whole = roller();
        whole.start(Atk::Charge);
        assert_eq!(whole.link_after(), None);
    }

    /// 끈 밖으로 달아나 제자리로 돌아가 다시 엎드리면 씨앗도 새것이다(가득 찬 체력과 함께 — 깎다 만 씨앗으로 다시 싸우지
    /// 않는다).
    #[test]
    fn a_roller_that_goes_home_lies_down_behind_a_whole_seed_again() {
        let home = vec3(2.0, 0.0, -3.0);
        let mut en = Enemy::new(Kind::Roller, home);
        en.lie_in_wait(0.0);
        en.state = EState::Chase;
        en.stand = 1.0;
        en.hit_ball(SEED_BALL_HP);
        assert!(en.roused && !en.balled());
        en.pos = home + vec3(0.0, 0.0, 5.0);
        en.state = EState::Return;
        let far = home + vec3(0.0, 0.0, 60.0);
        let mut k = 0;
        while en.state == EState::Return && k < 2000 {
            en.tick(far, DT);
            k += 1;
        }
        assert!(en.lying(), "{:?}", en.state);
        assert!(en.balled() && en.ball == SEED_BALL_HP && !en.roused);
        assert_eq!(en.hp, en.max_hp);
    }
}

#[cfg(test)]
mod hermit_tests {
    use super::*;
    use crate::tuning::{
        HERMIT_HIDE, HERMIT_HIDE_NEAR, HERMIT_HIDE_ROUSED, HERMIT_SHARD_ARC, HERMIT_SPIN_R,
        HERMIT_SPIN_TELE, HERMIT_THROW_MIN,
    };

    const DT: f32 = 1.0 / 60.0;

    fn hermit() -> Enemy {
        let mut en = Enemy::new(Kind::Hermit, Vec3::ZERO);
        en.steady = true;
        en.facing = 0.0; // +z
        en
    }

    /// 수 고르기: 붙으면 집게발 쓸기(부채꼴 — 받아친다), 떨어지면 지붕 조각 던지기(좁은 부채꼴), 셋째마다 집 속에 숨는다 —
    /// 방랑자가 가까울 때만(멀면 셋째 차례여도 던진다). 어중간한 거리에서는 다가가고, 너무 멀면 쫓기만 한다.
    #[test]
    fn the_hermit_sweeps_up_close_throws_from_afar_and_hides_every_third() {
        let mut en = hermit();
        let d = en.def();
        let near = d.reach - 1.0;
        let far = 8.0;
        assert!(far > HERMIT_THROW_MIN && far > HERMIT_HIDE_NEAR && far < d.charge_range);
        let mut seen = Vec::new();
        for dist in [near, far, near, near, near, far, far, near, near] {
            let a = en.choose(dist).unwrap();
            seen.push(a);
            en.start(a);
        }
        use Atk::{Shards, Shell, Slam};
        assert_eq!(
            seen,
            vec![Slam, Shards, Shell, Slam, Slam, Shards, Shards, Slam, Shell]
        );
        let en = hermit();
        assert_eq!(en.choose(HERMIT_THROW_MIN - 0.2), None, "walks closer");
        assert_eq!(en.choose(d.charge_range + 1.0), None, "too far to throw");
        // 읽는 법: 쓸기는 넓은 부채꼴(받아친다), 던지기는 좁은 부채꼴, 숨는 동안은 예고 그림이 없다(몸이 말한다).
        let mut en = hermit();
        en.start(Slam);
        assert!(en.parryable() && !en.hidden());
        assert!(matches!(en.tele_shape(), TeleShape::Sector { arc, .. } if arc >= 120.0));
        en.start(Shards);
        assert!(
            matches!(en.tele_shape(), TeleShape::Sector { arc, .. } if arc == HERMIT_SHARD_ARC)
        );
        assert!(HERMIT_SHARD_ARC < d.arc);
        en.start(Shell);
        assert!(en.hidden() && en.telegraph().is_none());
        assert_eq!(en.tele_dur(), HERMIT_HIDE);
    }

    /// 숨기를 못 깨면(그냥 두면) 집째 돌아 둘레를 친다: 원판 예고(받지 못한다 — 물러난다), 등 뒤에 서 있어도 맞고 원판 밖은
    /// 안 맞는다. 숨기에 딸린 수라 "셋째마다"의 차례는 그대로다.
    #[test]
    fn a_hide_left_unbroken_ends_in_a_spin_that_reaches_all_around_and_cannot_be_parried() {
        let spin = |at: Vec3| {
            let mut en = hermit();
            en.start(Atk::Slam);
            en.start(Atk::Slam);
            en.start(Atk::Shell);
            let n = en.atk_count;
            let mut k = 0;
            while en.hidden() {
                assert!(!en.tick(at, DT).hit, "nothing strikes while it hides");
                k += 1;
                assert!(k < 600);
            }
            assert!((k as f32 * DT - HERMIT_HIDE).abs() < 2.0 * DT, "{k} ticks");
            assert!(en.hide.is_none(), "out of the house");
            assert_eq!(en.atk, Atk::Smash);
            assert!(matches!(en.state, EState::Tele { .. }));
            assert!(en.spins() && !en.parryable());
            assert_eq!(en.tele_dur(), HERMIT_SPIN_TELE, "its own telegraph");
            assert_eq!(
                en.tele_shape(),
                TeleShape::Disc {
                    r: HERMIT_SPIN_R + PLAYER_RADIUS
                }
            );
            assert_eq!(en.atk_count % 3, n % 3, "the spin does not shift the count");
            let mut hits = 0;
            while !matches!(en.state, EState::Recover { .. }) {
                hits += en.tick(at, DT).hit as usize;
            }
            // 돈 뒤의 다음 두 수는 보통 수, 그다음이 다시 숨기.
            assert_eq!(en.choose(1.5), Some(Atk::Slam));
            hits
        };
        assert!(HERMIT_SPIN_R > hermit().def().reach);
        assert_eq!(spin(vec3(0.0, 0.0, -(HERMIT_SPIN_R - 0.2))), 1, "behind");
        assert_eq!(spin(vec3(HERMIT_SPIN_R - 0.2, 0.0, 0.0)), 1, "beside");
        let out = HERMIT_SPIN_R + PLAYER_RADIUS + 0.3;
        assert_eq!(spin(vec3(0.0, 0.0, out)), 0, "outside the disc");
    }

    /// 숨은 동안 밖에서 건 휘청(강타 · 스킬 · 패링의 것)은 집을 열지 못한다 — 다음 틱에 숨은 자리로 돌아온다(숨은 시각은
    /// 그대로). 집을 여는 것은 자세가 깨지는 것 하나다: 그때부터는 숨은 것이 아니다.
    #[test]
    fn only_a_broken_posture_opens_the_house() {
        let far = vec3(0.0, 0.0, 30.0);
        let mut en = hermit();
        en.start(Atk::Shell);
        for _ in 0..30 {
            en.tick(far, DT);
        }
        let hid = en.hide.unwrap();
        assert!(hid > 0.4);
        en.state = EState::Stagger { t: 0.0, dur: 1.0 };
        assert!(en.hidden(), "a stagger alone does not open it");
        en.tick(far, DT);
        assert!(matches!(en.state, EState::Tele { t } if t >= hid));
        assert!(en.hidden() && en.atk == Atk::Shell);
        // 자세가 깨졌다(월드 `add_poise`가 하는 일): 휘청은 그대로 가고, 숨은 것이 아니다.
        en.stance.broken = 2.0;
        en.state = EState::Stagger { t: 0.0, dur: 2.0 };
        assert!(!en.hidden());
        en.tick(far, DT);
        assert!(matches!(en.state, EState::Stagger { .. }));
        assert!(en.hide.is_none());
    }

    /// 2단계(체력 반 아래): 숨는 시간이 짧고(예고 배율을 또 곱하지 않는다 — 정한 수 그대로), 조각이 셋이다. 집째 도는 예고는
    /// 단계와 상관없이 같다(물러날 틈).
    #[test]
    fn in_phase_two_the_hermit_hides_for_less_and_throws_three_pieces() {
        let mut one = hermit();
        let mut two = hermit();
        two.roused = true;
        assert_eq!((one.shard_count(), two.shard_count()), (1, 3));
        one.start(Atk::Shell);
        two.start(Atk::Shell);
        assert_eq!(one.tele_dur(), HERMIT_HIDE);
        assert_eq!(two.tele_dur(), HERMIT_HIDE_ROUSED);
        assert!(HERMIT_HIDE_ROUSED < HERMIT_HIDE);
        one.atk = Atk::Smash;
        two.atk = Atk::Smash;
        assert_eq!(one.tele_dur(), two.tele_dur());
        one.atk = Atk::Slam;
        two.atk = Atk::Slam;
        assert!(two.recover_dur() < one.recover_dur(), "shorter rests");
    }
}

/// 0289 4(사장 "동일한 공격모션이라면 늘 해당 박자를 지켜야한다. 난이도를 높이기 위해 박자를 바꾸고 싶다면 약간이라도 구분될수있는
/// 모션이 보여야 한다"): 박자의 감사.
#[cfg(test)]
mod eel_tests {
    use super::*;
    use crate::tuning::{
        EEL_SPIT_RECOVER, EEL_SPIT_TELE, EEL_TAIL_R, EEL_TAIL_RECOVER, EEL_TAIL_TELE,
    };

    fn eel() -> Enemy {
        let mut en = Enemy::new(Kind::Eel, Vec3::ZERO);
        en.steady = true;
        en.state = EState::Chase;
        en
    }

    /// 수 고르기(0352): 물가의 방랑자(무는 거리 안)에게는 물기 → 꼬리 쓸기 → 물 뿜기를 돈다. 물에 들어선 방랑자는 차례와 상관없이
    /// 꼬리만 받는다. 무는 거리 밖 · 뿜는 거리 안이면 물 뿜기, 그보다 멀면 수가 없다(나오지 않는다).
    #[test]
    fn it_picks_by_where_the_wanderer_stands() {
        let mut en = eel();
        let d = en.def();
        let near = d.reach - 0.5;
        let mut seen = Vec::new();
        for n in 0..6 {
            en.atk_count = n;
            seen.push(en.choose(near).unwrap());
        }
        assert_eq!(
            seen,
            [
                Atk::Slam,
                Atk::Smash,
                Atk::Plant,
                Atk::Slam,
                Atk::Smash,
                Atk::Plant
            ]
        );
        en.prey_wet = true;
        for n in 0..6 {
            en.atk_count = n;
            assert_eq!(en.choose(near), Some(Atk::Smash), "wading: {n}");
        }
        // 물에 있어도 닿지 않으면 뿜는다.
        for wet in [false, true] {
            en.prey_wet = wet;
            for n in 0..3 {
                en.atk_count = n;
                assert_eq!(en.choose(d.reach + 1.0), Some(Atk::Plant));
                assert_eq!(en.choose(d.plant_range + 0.5), None);
            }
        }
        assert!(en.bites_at(near) && !en.bites_at(d.reach + 1.0));
    }

    /// 잠긴 몸(0352): 쫓는(헤엄치는) 동안에는 싸움에 낀 몸이 아니다 — 맞지도 새로 락온되지도 않는다. 머리를 내민 동안(예고 ·
    /// 휘두름 · 후딜 · 휘청)은 보통의 몸이다. 엎드린 · 돌아가는 동안에도 물 밑이다(그림이 몸을 감춘다 — `sunk`). 그래도 싸움은
    /// 이어진다(`fighting` — 화로에서 쉬지 못한다).
    #[test]
    fn it_is_out_of_the_fight_only_while_it_swims() {
        let mut en = eel();
        assert!(en.swims() && en.dived() && en.sunk());
        assert!(!en.active() && !en.lockable() && en.fighting());
        for st in [
            EState::Tele { t: 0.0 },
            EState::Swing { t: 0.0 },
            EState::Recover { t: 0.0 },
            EState::Stagger { t: 0.0, dur: 3.0 },
        ] {
            en.state = st;
            assert!(
                !en.dived() && !en.sunk() && en.active() && en.lockable(),
                "{st:?}"
            );
        }
        for st in [EState::Dormant, EState::Return] {
            en.state = st;
            assert!(en.sunk() && !en.dived() && !en.active(), "{st:?}");
        }
        // 다른 종은 쫓는 동안에도 싸움에 낀 몸이다.
        let mut stag = Enemy::new(Kind::Stag, Vec3::ZERO);
        stag.state = EState::Chase;
        assert!(!stag.swims() && !stag.dived() && !stag.sunk() && stag.active());
    }

    /// 수마다의 예고 · 후딜 · 넓이: 꼬리 쓸기는 닿는 거리보다 넓은 원판에 제 예고 · 후딜을, 물 뿜기도 제 예고 · 후딜을 가진다.
    /// 꼬리 쓸기만 받아칠 수 없다(`sweeps`). 수를 열면 그 자리가 머리를 내민 자리(`rose`)다.
    #[test]
    fn each_move_has_its_own_tell_and_room() {
        let mut en = eel();
        let d = en.def();
        en.pos = vec3(3.0, 0.0, -2.0);
        en.start(Atk::Slam);
        assert_eq!(en.rose, Some(en.pos));
        assert!(en.parryable() && !en.sweeps());
        assert!((en.tele_dur() - d.tele).abs() < 1e-5);
        en.start(Atk::Smash);
        assert!(en.sweeps() && !en.parryable());
        assert!((en.tele_dur() - EEL_TAIL_TELE).abs() < 1e-5);
        assert_eq!(en.recover_dur(), d.recover * EEL_TAIL_RECOVER);
        assert!(around_r(d) == EEL_TAIL_R && EEL_TAIL_R > d.reach);
        en.start(Atk::Plant);
        assert!(!en.parryable());
        assert!((en.tele_dur() - EEL_SPIT_TELE).abs() < 1e-5);
        assert_eq!(en.recover_dur(), d.recover * EEL_SPIT_RECOVER);
    }

    /// 한 번 뿜기(무는 거리 밖의 방랑자에게): 차례를 올리지 않고 이어 뿜지도 않는다. 물가의 세 번 뿜기는 차례를 한 번만 올린다.
    #[test]
    fn a_lone_spit_is_not_counted_and_a_volley_counts_once() {
        use crate::tuning::EEL_SPITS;
        let mut en = eel();
        en.atk_count = 1;
        en.start(Atk::Plant);
        en.spits_once();
        assert_eq!((en.atk_count, en.spits), (1, EEL_SPITS - 1));
        let mut en = eel();
        en.atk_count = 2;
        en.start(Atk::Plant);
        assert_eq!((en.atk_count, en.spits), (3, 0));
    }

    /// 밀리지 않는다: 물속의 큰 몸은 밀침을 받지 않는다(틱의 머리에서 지운다).
    #[test]
    fn a_shove_does_not_move_it() {
        let mut en = eel();
        en.state = EState::Recover { t: 0.0 };
        en.knock = vec3(6.0, 0.0, 0.0);
        en.tick(vec3(0.0, 0.0, 5.0), 1.0 / 60.0);
        assert_eq!(en.knock, Vec3::ZERO);
        assert!(en.pos.length() < 1e-4);
    }
}

#[cfg(test)]
mod beat_tests {
    use super::*;
    use crate::tuning::{DELAY_HOLDS, ELITE_GAPS};

    /// 같은 몸짓(종 · 공격 · 단계 — 2단계의 밝은 핵 · 사슬이 끊긴 3단계는 보이는 다른 몸이다) 안에서 박자가 다른 변주는 늘 이름 있는
    /// 표지(`BeatCue`)를 지니고, 표지는 박자를 거짓으로 말하지 않는다(늦음 = 더 길게, 빠름 = 더 짧게, 표지가 없으면 제 박자 그대로).
    #[test]
    fn the_same_motion_keeps_its_beat_unless_the_variant_carries_a_cue() {
        let mut checked = 0;
        for d in crate::species::ALL.iter() {
            let r = d.rhythm;
            for atk in [Atk::Smash, Atk::Slam, Atk::Shards] {
                for (roused, unchained) in [(false, false), (true, false), (true, true)] {
                    let mut en = Enemy::new(d.kind, Vec3::ZERO);
                    en.atk = atk;
                    en.roused = roused;
                    en.unchained = unchained;
                    en.rhythm.tempo = Tempo::Normal;
                    let own = en.tele_dur();
                    let mut tempos = vec![
                        Tempo::Fast,
                        Tempo::Delayed(DELAY_HOLDS[0]),
                        Tempo::Delayed(DELAY_HOLDS[1]),
                    ];
                    tempos.extend(r.gaps.iter().chain(ELITE_GAPS).map(|&m| Tempo::Chain(m)));
                    for tempo in tempos {
                        en.rhythm.tempo = tempo;
                        let now = en.tele_dur();
                        let tag = format!("{:?} {atk:?} roused {roused} {tempo:?}", d.kind);
                        match en.beat_cue() {
                            None => assert!(
                                (now - own).abs() < 1e-4,
                                "{tag}: a changed beat without a cue"
                            ),
                            Some(BeatCue::Late) => {
                                assert!(now > own, "{tag}: late cue, {now} vs {own}")
                            }
                            Some(BeatCue::Quick) => {
                                assert!(now < own, "{tag}: quick cue, {now} vs {own}")
                            }
                        }
                        checked += 1;
                    }
                    en.rhythm.tempo = Tempo::Normal;
                    assert_eq!(en.beat_cue(), None);
                }
            }
        }
        assert!(checked > 100, "{checked}");
        // 지연은 들어 올림이 같고(같은 빠르기로 정점에) 버팀만 길다 — 표지는 버팀이 시작되기 전, 예고 첫 틱부터 붙는다.
        let mut en = Enemy::new(Kind::Husk, Vec3::ZERO);
        en.atk = Atk::Smash;
        en.rhythm.tempo = Tempo::Delayed(DELAY_HOLDS[0]);
        let lift = en.lift_dur();
        en.rhythm.tempo = Tempo::Normal;
        assert_eq!(lift, en.lift_dur());
    }

    /// 감사 표(결정 0289 4): 종 · 박자를 굴리는 공격 · 단계마다 제 박자와 변주의 예고 길이(초), 그 변주의 표지.
    /// 돌리기: `cargo test beat_audit -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn beat_audit() {
        println!("kind | attack | phase | own | fast | delay .35/.6 | chain (species · elite) | rates delay/fast/chain/feint");
        for d in crate::species::ALL.iter() {
            let r = d.rhythm;
            // 박자를 굴리는 공격(`roll_tempo` — 휘두르기 · 종 조각)만, 그 종이 고르는 것(`choose`).
            let atks: Vec<Atk> = match d.behavior {
                Behavior::Melee
                | Behavior::Charger
                | Behavior::Burster
                | Behavior::Tremor
                | Behavior::Hanger
                | Behavior::Bound
                | Behavior::Hand
                | Behavior::Grasp
                | Behavior::Strung
                | Behavior::Dusty => {
                    vec![Atk::Smash]
                }
                Behavior::Gather | Behavior::Knot | Behavior::Thirsty => vec![Atk::Slam],
                Behavior::Bellkeeper => vec![Atk::Shards],
                Behavior::Hermit => vec![Atk::Slam, Atk::Shards],
                Behavior::Roller => vec![Atk::Slam],
                Behavior::Eel | Behavior::Snail | Behavior::Borer => vec![Atk::Slam],
                Behavior::Warden
                | Behavior::Mossward
                | Behavior::Overseer
                | Behavior::Stag
                | Behavior::Wellkeeper
                | Behavior::Beetle
                | Behavior::Ropeholder => {
                    vec![Atk::Slam]
                }
                // 실 먹는 좀벌레(0388 7절)는 휘두르지 않는다 — 돌진 · 뿜기만(박자를 굴리지 않는다).
                Behavior::Planter
                | Behavior::Grazer
                | Behavior::Scurry
                | Behavior::Climb
                | Behavior::Holdfast
                | Behavior::Moth => vec![],
            };
            for atk in atks {
                for (roused, phase) in [(false, "1"), (true, "2")] {
                    if roused && !d.boss {
                        continue;
                    }
                    let mut en = Enemy::new(d.kind, Vec3::ZERO);
                    en.atk = atk;
                    en.roused = roused;
                    let at = |en: &mut Enemy, t: Tempo| {
                        en.rhythm.tempo = t;
                        let c = match en.beat_cue() {
                            None => "",
                            Some(BeatCue::Late) => "L",
                            Some(BeatCue::Quick) => "Q",
                        };
                        format!("{:.2}{c}", en.tele_dur())
                    };
                    let own = at(&mut en, Tempo::Normal);
                    let fast = at(&mut en, Tempo::Fast);
                    let dl: Vec<String> = DELAY_HOLDS
                        .iter()
                        .map(|&h| at(&mut en, Tempo::Delayed(h)))
                        .collect();
                    let ch: Vec<String> = r
                        .gaps
                        .iter()
                        .chain(ELITE_GAPS)
                        .map(|&m| at(&mut en, Tempo::Chain(m)))
                        .collect();
                    println!(
                        "{:?} | {atk:?} | {phase} | {own} | {fast} | {} | {} | {:.2}/{:.2}/{:.2}/{:.2}",
                        d.kind,
                        dl.join(" "),
                        ch.join(" "),
                        r.delay,
                        r.fast,
                        r.chain,
                        r.feint
                    );
                }
            }
        }
    }

    /// 페인트(체력 반 아래 보스): 바뀐 공격은 제 모양의 예고를 새로 낸다 — 들던 공격의 박자는 오지 않고, 오는 것은 다른 모양이다.
    #[test]
    fn a_feint_turns_into_an_attack_of_another_shape() {
        for (kind, from) in [(Kind::Warden, Atk::Slam), (Kind::Bellkeeper, Atk::Smash)] {
            let mut en = Enemy::new(kind, Vec3::ZERO);
            en.atk = from;
            let before = std::mem::discriminant(&en.tele_shape());
            let to = match en.def().behavior {
                Behavior::Warden => Atk::Wave,
                Behavior::Bellkeeper => Atk::Toll,
                _ => unreachable!(),
            };
            en.atk = to;
            assert_ne!(before, std::mem::discriminant(&en.tele_shape()), "{kind:?}");
        }
    }

    /// 0384 7절: 줄을 쥔 몸 — 붙으면 당김과 쓸기를 번갈아, 떨어지면 당기기만(1단계). 2단계는 떨어지면 당김과 돌진을 번갈아.
    #[test]
    fn the_ropeholder_pulls_and_sweeps_close_and_pulls_afar_then_charges_too_when_roused() {
        let mut en = Enemy::new(Kind::Ropeholder, Vec3::ZERO);
        let near = en.def().reach - 0.5;
        let mut seen = Vec::new();
        for _ in 0..4 {
            let a = en.choose(near).unwrap();
            seen.push(a);
            en.start(a);
        }
        assert_eq!(seen, vec![Atk::Toll, Atk::Slam, Atk::Toll, Atk::Slam]);
        let far = en.def().charge_range - 1.0;
        for _ in 0..4 {
            let a = en.choose(far).unwrap();
            assert_eq!(a, Atk::Toll, "phase 1 only pulls from afar");
            en.start(a);
        }
        assert_eq!(en.ring_count(), 1);
        en.roused = true;
        let mut seen = Vec::new();
        for _ in 0..4 {
            let a = en.choose(far).unwrap();
            seen.push(a);
            en.start(a);
            en.regrip = false;
        }
        assert_eq!(seen, vec![Atk::Charge, Atk::Toll, Atk::Charge, Atk::Toll]);
        assert_eq!(en.ring_count(), 2, "two rings a pull when roused");
        // 아주 멀어도 당긴다(줄을 쥔 채 — 쫓아오지 않는다).
        assert_eq!(en.choose(80.0), Some(Atk::Toll));
    }

    /// 종줄: 쥔 동안은 줄 곁(`ROPE_LEN`) 밖으로 못 간다. 2단계의 돌진은 줄을 놓고 나가고, 끝나면 걸어 돌아와 다시 쥔다
    /// (돌아가는 동안은 치지 않는다).
    #[test]
    fn the_ropeholder_stays_by_its_rope_and_walks_back_after_a_charge() {
        use crate::tuning::ROPE_LEN;
        let flat = |p: Vec3| vec3(p.x, 0.0, p.z).length();
        let mut en = Enemy::new(Kind::Ropeholder, Vec3::ZERO);
        en.state = EState::Chase;
        en.steady = true;
        let far = vec3(0.0, 0.0, -40.0);
        for _ in 0..900 {
            en.tick(far, 1.0 / 60.0);
            assert!(flat(en.pos) <= ROPE_LEN + 1e-3, "{:?}", en.pos);
        }
        // 2단계: 가까이(돌진 거리 안) 선 방랑자에게 돌진한다 — 줄을 놓는다.
        en.roused = true;
        en.state = EState::Chase;
        en.atk = Atk::Toll;
        let mark = vec3(0.0, 0.0, -11.0);
        let mut went = 0.0f32;
        let mut k = 0;
        while k < 600 && !(en.atk == Atk::Charge && en.regrip) {
            en.tick(mark, 1.0 / 60.0);
            k += 1;
        }
        assert!(en.regrip, "the charge lets go of the rope");
        let mut back = false;
        for _ in 0..1200 {
            en.tick(mark, 1.0 / 60.0);
            went = went.max(flat(en.pos));
            if en.regrip {
                assert!(
                    !matches!(en.state, EState::Tele { .. }) || en.atk == Atk::Charge,
                    "no new attack before it grips again"
                );
            } else {
                back = true;
                break;
            }
        }
        assert!(went > ROPE_LEN + 2.0, "it ran out {went:.1}m");
        assert!(back && flat(en.pos) <= ROPE_LEN + 1e-3, "and gripped again");
    }

    /// 0384 7절: 소리 삼키는 달팽이 — 붙으면 쓸고, 판 위에 앉은 채 떨어진 방랑자는 들이받는다. 판 밖에서는 들이받지 않는다(기어
    /// 돌아간다). 다 삼켰으면 어디서든 고리를 내뱉는다.
    #[test]
    fn the_snail_sweeps_close_rams_only_from_its_plate_and_spits_when_full() {
        let mut en = Enemy::new(Kind::Snail, Vec3::ZERO);
        en.lie_in_wait(0.0);
        let d = en.def();
        assert!(en.seated());
        assert_eq!(en.choose(d.reach - 0.5), Some(Atk::Slam));
        assert_eq!(en.choose(d.reach + 2.0), Some(Atk::Charge));
        assert_eq!(en.choose(d.charge_range + 1.0), None);
        en.pos = vec3(crate::tuning::SNAIL_SEAT_R + 2.0, 0.0, 0.0);
        assert!(!en.seated());
        assert_eq!(en.choose(d.reach - 0.5), Some(Atk::Slam));
        assert_eq!(en.choose(d.reach + 2.0), None);
        en.gulps = en.gulps_needed();
        assert_eq!(en.choose(d.charge_range + 1.0), Some(Atk::Wave));
        en.start(Atk::Wave);
        assert_eq!(en.gulps, 0);
    }
}
