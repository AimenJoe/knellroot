//! 여정(0183 — 사장 2026-11-14 "좋은 건 넣어야지"): 지역마다의 목표 표. 큰 창의 여정 탭이 그리고, 이룬 것은 "받기"로 작은 보상.
//!
//! 꼴은 nail 저널(KB `roguelite-journal-goals`)과 같다 — 표 하나 + 진행은 **이미 있는 기록에서 다시 센다**(문·핵·숨은 물건·엘리트·
//! 도감·읽은 새긴 돌) + 기록에는 "받았다"만(`save::key::JOURNEY`). 목표를 더하거나 수를 바꿔도 쌓인 기록으로 바로 맞춰진다.
//!
//! 두 갈래(PR 21 리뷰): 주요 = 지역의 길(화면 목표 글과 같은 일 — 문·문지기), 발견 = 놓쳐도 길이 막히지 않는 것(숨은 것·관찰·새긴 돌).
//! 주민은 목표에 넣지 않는다(lore — 주민은 보상·진행의 수단이 아니다). 새 화폐는 없다: 보상은 잔불 또는 기술 점수 하나.
use crate::codex::{obs_key, Obs};
use crate::i18n::Tr;
use crate::save::Progress;
use crate::species::Kind;
use crate::stage::{elite_id, find_id, Find, StageDef, STAGES};

/// 목표의 갈래.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Branch {
    /// 지역의 길(놓칠 수 없다).
    Main,
    /// 놓쳐도 길이 막히지 않는 것.
    Find,
}

/// 받으면 얻는 것(새 화폐는 만들지 않는다 — lore growth).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reward {
    /// 잔불(지금 지닌 것에 더한다).
    Embers(u32),
    /// 기술 점수 하나(기록의 셈 `Progress::skill_points`가 받은 목표에서 센다).
    Point,
}

/// 무엇을 세나(모두 이미 있는 기록에서).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Need {
    /// 이 지역의 문을 장치로 열었다(`gates`).
    Gate,
    /// 이 지역의 문지기를 넘었다(핵 점수 ≥ 1).
    Keeper,
    /// 이 지역의 숨은 물건(이 종류)을 다 찾았다.
    Finds(Find),
    /// 이 지역의 엘리트를 다 넘었다(처음 쓰러뜨린 것).
    Elites,
    /// 이 지역의 새긴 돌을 다 읽었다.
    Read,
    /// 도감에 이 관찰이 적혔다(종·관찰).
    Seen(Kind, Obs),
    /// 이 지역의 필드 보스를 쓰러뜨렸다(0270 D — 기록 `fields`).
    Field,
    /// 이 지역의 기억의 자리에서 기억을 다 이겼다(0392 9절 8 — 기록 `memories`, 판을 넘어 모인다).
    Memories,
}

pub struct Goal {
    /// 기록 이름(바꾸지 않는다 — 받은 목표가 이것으로 남는다). 쉼표를 넣지 않는다.
    pub id: &'static str,
    /// 지역(`stage::STAGES`의 몇째, 0-based).
    pub stage: usize,
    pub kind: Branch,
    pub title: Tr,
    /// 오른쪽 칸의 풀이(어디서·무엇을 — 정답을 다 말하지 않는다).
    pub hint: Tr,
    pub need: Need,
    pub reward: Reward,
}

/// 여정 목표(지역 차례 · 주요 먼저). 새 지역 = 이 표에 줄을 더한다(아이디는 `<지역>.<무엇>`).
pub static GOALS: [Goal; 47] = [
    Goal {
        id: "s.gate",
        stage: 0,
        kind: Branch::Main,
        title: |s| s.jg_s_gate,
        hint: |s| s.jg_s_gate_d,
        need: Need::Gate,
        reward: Reward::Embers(30),
    },
    Goal {
        id: "s.warden",
        stage: 0,
        kind: Branch::Main,
        title: |s| s.jg_s_warden,
        hint: |s| s.jg_s_warden_d,
        need: Need::Keeper,
        reward: Reward::Embers(60),
    },
    Goal {
        id: "s.shards",
        stage: 0,
        kind: Branch::Find,
        title: |s| s.jg_s_shards,
        hint: |s| s.jg_s_shards_d,
        need: Need::Finds(Find::Shard),
        reward: Reward::Point,
    },
    Goal {
        id: "s.elites",
        stage: 0,
        kind: Branch::Find,
        title: |s| s.jg_s_elites,
        hint: |s| s.jg_s_elites_d,
        need: Need::Elites,
        reward: Reward::Embers(30),
    },
    Goal {
        id: "s.roused",
        stage: 0,
        kind: Branch::Find,
        title: |s| s.jg_s_roused,
        hint: |s| s.jg_s_roused_d,
        need: Need::Seen(Kind::Warden, Obs::Roused),
        reward: Reward::Embers(20),
    },
    // 필드 보스(0270 D "강함을 시험하라"): 길에는 필요 없는 발견 — 잔불만(기술 점수는 지역마다 하나까지, 성소는 조각이 준다).
    Goal {
        id: "s.stag",
        stage: 0,
        kind: Branch::Find,
        title: |s| s.jg_s_stag,
        hint: |s| s.jg_s_stag_d,
        need: Need::Field,
        reward: Reward::Embers(60),
    },
    Goal {
        id: "v.keeper",
        stage: 1,
        kind: Branch::Main,
        title: |s| s.jg_v_keeper,
        hint: |s| s.jg_v_keeper_d,
        need: Need::Keeper,
        reward: Reward::Embers(70),
    },
    Goal {
        id: "v.stones",
        stage: 1,
        kind: Branch::Find,
        title: |s| s.jg_v_stones,
        hint: |s| s.jg_v_stones_d,
        need: Need::Read,
        reward: Reward::Point,
    },
    Goal {
        id: "v.feeding",
        stage: 1,
        kind: Branch::Find,
        title: |s| s.jg_v_feeding,
        hint: |s| s.jg_v_feeding_d,
        need: Need::Seen(Kind::Husk, Obs::Docile),
        reward: Reward::Embers(20),
    },
    Goal {
        id: "v.elites",
        stage: 1,
        kind: Branch::Find,
        title: |s| s.jg_v_elites,
        hint: |s| s.jg_v_elites_d,
        need: Need::Elites,
        reward: Reward::Embers(30),
    },
    Goal {
        id: "v.whet",
        stage: 1,
        kind: Branch::Find,
        title: |s| s.jg_v_whet,
        hint: |s| s.jg_v_whet_d,
        // 0308: 옛 "마을의 숫돌" — 숫돌 자리가 조각이 되어 마을의 조각(옛 숫돌 셋 + 조각 하나). 아이디는 그대로.
        need: Need::Finds(Find::Shard),
        reward: Reward::Embers(20),
    },
    // 필드 보스(0349 — 집 진 집게): 성소의 사슴과 같은 꼴 · 같은 값(잔불만 — 마을의 기술 점수는 새긴 돌이 준다).
    Goal {
        id: "v.hermit",
        stage: 1,
        kind: Branch::Find,
        title: |s| s.jg_v_hermit,
        hint: |s| s.jg_v_hermit_d,
        need: Need::Field,
        reward: Reward::Embers(60),
    },
    Goal {
        id: "g.keeper",
        stage: 2,
        kind: Branch::Main,
        title: |s| s.jg_g_keeper,
        hint: |s| s.jg_g_keeper_d,
        need: Need::Keeper,
        reward: Reward::Embers(70),
    },
    Goal {
        id: "g.shards",
        stage: 2,
        kind: Branch::Find,
        title: |s| s.jg_g_shards,
        hint: |s| s.jg_g_shards_d,
        need: Need::Finds(Find::Shard),
        reward: Reward::Point,
    },
    Goal {
        id: "g.elites",
        stage: 2,
        kind: Branch::Find,
        title: |s| s.jg_g_elites,
        hint: |s| s.jg_g_elites_d,
        need: Need::Elites,
        reward: Reward::Embers(30),
    },
    Goal {
        id: "g.grazer",
        stage: 2,
        kind: Branch::Find,
        title: |s| s.jg_g_grazer,
        hint: |s| s.jg_g_grazer_d,
        need: Need::Seen(Kind::Mossgrazer, Obs::Seen),
        reward: Reward::Embers(20),
    },
    // 필드 보스(0351 — 씨앗 굴리기): 사슴 · 집게와 같은 꼴 · 같은 값(잔불만 — 정원의 기술 점수는 조각이 준다).
    Goal {
        id: "g.roller",
        stage: 2,
        kind: Branch::Find,
        title: |s| s.jg_g_roller,
        hint: |s| s.jg_g_roller_d,
        need: Need::Field,
        reward: Reward::Embers(60),
    },
    Goal {
        id: "w.keeper",
        stage: 3,
        kind: Branch::Main,
        title: |s| s.jg_w_keeper,
        hint: |s| s.jg_w_keeper_d,
        need: Need::Keeper,
        reward: Reward::Embers(70),
    },
    Goal {
        id: "w.lift",
        stage: 3,
        kind: Branch::Find,
        title: |s| s.jg_w_lift,
        hint: |s| s.jg_w_lift_d,
        need: Need::Gate,
        reward: Reward::Embers(30),
    },
    Goal {
        id: "w.stones",
        stage: 3,
        kind: Branch::Find,
        title: |s| s.jg_w_stones,
        hint: |s| s.jg_w_stones_d,
        need: Need::Read,
        reward: Reward::Point,
    },
    Goal {
        id: "w.elites",
        stage: 3,
        kind: Branch::Find,
        title: |s| s.jg_w_elites,
        hint: |s| s.jg_w_elites_d,
        need: Need::Elites,
        reward: Reward::Embers(40),
    },
    // 필드 보스(0352 — 고인 물의 뱀장어): 사슴 · 집게 · 씨앗 굴리기와 같은 꼴 · 같은 값. 표의 끝에 둔다(있던 줄의 자리 그대로).
    Goal {
        id: "w.eel",
        stage: 3,
        kind: Branch::Find,
        title: |s| s.jg_w_eel,
        hint: |s| s.jg_w_eel_d,
        need: Need::Field,
        reward: Reward::Embers(60),
    },
    // 다섯째 지역(0384 — 울림이 머무는 곳): 문지기와 새긴 돌 셋(지역마다의 기술 점수 하나). 나머지(문 · 엘리트 · 필드 보스)는 아래.
    Goal {
        id: "r.keeper",
        stage: 4,
        kind: Branch::Main,
        title: |s| s.jg_r_keeper,
        hint: |s| s.jg_r_keeper_d,
        need: Need::Keeper,
        reward: Reward::Embers(70),
    },
    Goal {
        id: "r.stones",
        stage: 4,
        kind: Branch::Find,
        title: |s| s.jg_r_stones,
        hint: |s| s.jg_r_stones_d,
        need: Need::Read,
        reward: Reward::Point,
    },
    // 0384 9절 6: 문(되울림 방의 장치) · 엘리트 셋 · 필드 보스(소리 삼키는 달팽이) — 갱도와 같은 꼴 · 같은 값.
    Goal {
        id: "r.gate",
        stage: 4,
        kind: Branch::Find,
        title: |s| s.jg_r_gate,
        hint: |s| s.jg_r_gate_d,
        need: Need::Gate,
        reward: Reward::Embers(30),
    },
    Goal {
        id: "r.elites",
        stage: 4,
        kind: Branch::Find,
        title: |s| s.jg_r_elites,
        hint: |s| s.jg_r_elites_d,
        need: Need::Elites,
        reward: Reward::Embers(40),
    },
    Goal {
        id: "r.snail",
        stage: 4,
        kind: Branch::Find,
        title: |s| s.jg_r_snail,
        hint: |s| s.jg_r_snail_d,
        need: Need::Field,
        reward: Reward::Embers(60),
    },
    // 여섯째 지역(0386 — 뿌리의 안쪽): 문지기(쥔 것)와 새긴 돌 셋(지역마다의 기술 점수 하나). 나머지(문 · 엘리트 · 필드 보스)는 아래.
    Goal {
        id: "n.keeper",
        stage: 5,
        kind: Branch::Main,
        title: |s| s.jg_n_keeper,
        hint: |s| s.jg_n_keeper_d,
        need: Need::Keeper,
        reward: Reward::Embers(70),
    },
    Goal {
        id: "n.stones",
        stage: 5,
        kind: Branch::Find,
        title: |s| s.jg_n_stones,
        hint: |s| s.jg_n_stones_d,
        need: Need::Read,
        reward: Reward::Point,
    },
    // 0386 9절 6(8절의 목록): 문(곁방의 장치) · 엘리트 셋 · 필드 보스(뿌리 뜯는 굴벌레) — 울림 · 갱도와 같은 꼴 · 같은 값(0208 2절의
    // 틀 — 잔불 20 ~ 70).
    Goal {
        id: "n.gate",
        stage: 5,
        kind: Branch::Find,
        title: |s| s.jg_n_gate,
        hint: |s| s.jg_n_gate_d,
        need: Need::Gate,
        reward: Reward::Embers(30),
    },
    Goal {
        id: "n.elites",
        stage: 5,
        kind: Branch::Find,
        title: |s| s.jg_n_elites,
        hint: |s| s.jg_n_elites_d,
        need: Need::Elites,
        reward: Reward::Embers(40),
    },
    Goal {
        id: "n.borer",
        stage: 5,
        kind: Branch::Find,
        title: |s| s.jg_n_borer,
        hint: |s| s.jg_n_borer_d,
        need: Need::Field,
        reward: Reward::Embers(60),
    },
    // 일곱째 지역(0388 — 빈 자리): 문지기(다시 맺힌 매듭) · 새긴 돌 셋(지역마다의 기술 점수 하나) · 문(셋째 화로 곁방의 장치) · 엘리트 셋
    // · 필드 보스(실 먹는 좀벌레 — 9절 5). 값은 뿌리의 안쪽의 같은 목표와 같다(0208 2절의 틀, 문 · 엘리트는 0388 9절 6).
    Goal {
        id: "e.keeper",
        stage: 6,
        kind: Branch::Main,
        title: |s| s.jg_e_keeper,
        hint: |s| s.jg_e_keeper_d,
        need: Need::Keeper,
        reward: Reward::Embers(70),
    },
    Goal {
        id: "e.stones",
        stage: 6,
        kind: Branch::Find,
        title: |s| s.jg_e_stones,
        hint: |s| s.jg_e_stones_d,
        need: Need::Read,
        reward: Reward::Point,
    },
    Goal {
        id: "e.gate",
        stage: 6,
        kind: Branch::Find,
        title: |s| s.jg_e_gate,
        hint: |s| s.jg_e_gate_d,
        need: Need::Gate,
        reward: Reward::Embers(30),
    },
    Goal {
        id: "e.elites",
        stage: 6,
        kind: Branch::Find,
        title: |s| s.jg_e_elites,
        hint: |s| s.jg_e_elites_d,
        need: Need::Elites,
        reward: Reward::Embers(40),
    },
    Goal {
        id: "e.moth",
        stage: 6,
        kind: Branch::Find,
        title: |s| s.jg_e_moth,
        hint: |s| s.jg_e_moth_d,
        need: Need::Field,
        reward: Reward::Embers(60),
    },
    // 여덟째 지역(0390 8절 — 목마른 뿌리).
    Goal {
        id: "t.keeper",
        stage: 7,
        kind: Branch::Main,
        title: |s| s.jg_t_keeper,
        hint: |s| s.jg_t_keeper_d,
        need: Need::Keeper,
        reward: Reward::Embers(70),
    },
    Goal {
        id: "t.stones",
        stage: 7,
        kind: Branch::Find,
        title: |s| s.jg_t_stones,
        hint: |s| s.jg_t_stones_d,
        need: Need::Read,
        reward: Reward::Point,
    },
    Goal {
        id: "t.gate",
        stage: 7,
        kind: Branch::Find,
        title: |s| s.jg_t_gate,
        hint: |s| s.jg_t_gate_d,
        need: Need::Gate,
        reward: Reward::Embers(30),
    },
    Goal {
        id: "t.elites",
        stage: 7,
        kind: Branch::Find,
        title: |s| s.jg_t_elites,
        hint: |s| s.jg_t_elites_d,
        need: Need::Elites,
        reward: Reward::Embers(40),
    },
    Goal {
        id: "t.beetle",
        stage: 7,
        kind: Branch::Find,
        title: |s| s.jg_t_beetle,
        hint: |s| s.jg_t_beetle_d,
        need: Need::Field,
        reward: Reward::Embers(60),
    },
    // 아홉째 지역(0392 7절 — 뿌리 아래): 마지막 자리 · 실이 쥔 것 셋(새긴 돌의 자리 — 앞 지역과 같은 기술 점수 하나) · 문 · 엘리트 셋.
    // 기억의 자리(9절 8)를 두면 그것도 하나 — 여기 끝에 더한다. 필드 보스는 없다.
    Goal {
        id: "b.keeper",
        stage: 8,
        kind: Branch::Main,
        title: |s| s.jg_b_keeper,
        hint: |s| s.jg_b_keeper_d,
        need: Need::Keeper,
        reward: Reward::Embers(75),
    },
    Goal {
        id: "b.held",
        stage: 8,
        kind: Branch::Find,
        title: |s| s.jg_b_held,
        hint: |s| s.jg_b_held_d,
        need: Need::Read,
        reward: Reward::Point,
    },
    Goal {
        id: "b.gate",
        stage: 8,
        kind: Branch::Find,
        title: |s| s.jg_b_gate,
        hint: |s| s.jg_b_gate_d,
        need: Need::Gate,
        reward: Reward::Embers(30),
    },
    Goal {
        id: "b.elites",
        stage: 8,
        kind: Branch::Find,
        title: |s| s.jg_b_elites,
        hint: |s| s.jg_b_elites_d,
        need: Need::Elites,
        reward: Reward::Embers(40),
    },
    // 기억의 자리(0392 9절 8): 곁방 넷의 다시 맺힌 문지기를 다 이겼다 — 판을 넘어 모인다(기록 `memories`). 떨구는 것이 없는 싸움의
    // 값은 여기 하나다. 기술 점수는 아니다 — 지역마다 하나까지이고(0183 `rewards_stay_small`) 이 지역의 것은 실이 쥔 것 셋이 이미
    // 준다. 잔불의 가장 큰 값(문지기의 목표와 같다).
    Goal {
        id: "b.memory",
        stage: 8,
        kind: Branch::Find,
        title: |s| s.jg_b_memory,
        hint: |s| s.jg_b_memory_d,
        need: Need::Memories,
        reward: Reward::Embers(75),
    },
];

/// 지도에 이 글자가 몇 개.
fn glyphs(def: &StageDef, c: char) -> u32 {
    def.map.chars().filter(|&x| x == c).count() as u32
}

/// 읽은 새긴 돌의 기록 이름.
pub fn read_id(prefix: &str, nth: usize) -> String {
    format!("{prefix}.{nth}")
}

/// (지금, 목표) — 바 대신 "n/m"으로 보인다(한 번에 끝나는 것은 0/1·1/1).
pub fn count(g: &Goal, p: &Progress) -> (u32, u32) {
    let def = STAGES[g.stage];
    let pre = def.find_prefix;
    let has = |n: u32, f: &dyn Fn(usize) -> String, list: &[String]| {
        (0..n as usize).filter(|&k| list.contains(&f(k))).count() as u32
    };
    match g.need {
        Need::Gate => (p.gates.iter().any(|x| x == pre) as u32, 1),
        Need::Keeper => {
            let cores = p.keeper_cores(g.stage).unwrap_or(0);
            ((cores > 0) as u32, 1)
        }
        // 같은 것으로 치는 갈래를 함께 센다(0308 — 조각 = 조각 + 옛 숫돌 자리, `Find::counts_as`).
        Need::Finds(kind) => Find::ALL
            .into_iter()
            .filter(|f| f.counts_as() == kind)
            .fold((0, 0), |(a, b), f| {
                let n = glyphs(def, f.glyph());
                (a + has(n, &|k| find_id(pre, f, k), &p.finds), b + n)
            }),
        Need::Elites => {
            let n = def.elites.len() as u32;
            (has(n, &|k| elite_id(pre, k), &p.elites), n)
        }
        Need::Read => {
            let n = def.stones.len() as u32;
            (has(n, &|k| read_id(pre, k), &p.read), n)
        }
        Need::Seen(k, o) => (p.codex.contains(&obs_key(k, o)) as u32, 1),
        // 필드 보스가 없는 지역이면 셀 것이 없다(0 — 시험이 잡는다).
        Need::Field => (
            p.fields.iter().any(|x| x == pre) as u32,
            def.field.is_some() as u32,
        ),
        // 기억의 자리가 없는 지역이면 셀 것이 없다(0 — 시험이 잡는다).
        Need::Memories => {
            let n = def.memories.len() as u32;
            (has(n, &|k| crate::stage::memory_id(pre, k), &p.memories), n)
        }
    }
}

pub fn done(g: &Goal, p: &Progress) -> bool {
    let (a, b) = count(g, p);
    b > 0 && a >= b
}

pub fn claimed(g: &Goal, p: &Progress) -> bool {
    p.journey.iter().any(|x| x == g.id)
}

/// 이룬 채 아직 받지 않았다.
pub fn ready(g: &Goal, p: &Progress) -> bool {
    done(g, p) && !claimed(g, p)
}

/// 그 지역에 닿았나(목록에 보이나): 첫 지역은 늘, 다음 지역은 앞 지역의 문지기를 넘은 뒤(내려가는 길이 그때 열린다).
pub fn reached(stage: usize, p: &Progress) -> bool {
    match stage {
        0 => true,
        s => p.keeper_cores(s - 1).is_some_and(|c| c > 0),
    }
}

/// 보이는 목표(표 차례).
pub fn visible(p: &Progress) -> Vec<&'static Goal> {
    GOALS.iter().filter(|g| reached(g.stage, p)).collect()
}

/// 받은 목표의 기술 점수(`Progress::skill_points`의 몫).
pub fn points(claimed: &[String]) -> u32 {
    GOALS
        .iter()
        .filter(|g| g.reward == Reward::Point && claimed.iter().any(|c| c == g.id))
        .count() as u32
}

/// 받을 것이 있나(탭 머리의 점).
pub fn any_ready(p: &Progress) -> bool {
    visible(p).iter().any(|g| ready(g, p))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 아이디는 겹치지 않고 쉼표가 없다(기록 칸이 쉼표 목록), 모든 목표는 닿을 수 있다(세는 수가 0이 아니다 — 지도에 그 글자가 있다).
    #[test]
    fn goals_have_unique_ids_and_every_goal_can_be_reached() {
        for (i, g) in GOALS.iter().enumerate() {
            assert!(!g.id.contains(','), "{}", g.id);
            assert!(GOALS[..i].iter().all(|h| h.id != g.id), "{}", g.id);
            assert!(g.stage < STAGES.len(), "{}", g.id);
            let (_, n) = count(g, &Progress::default());
            assert!(n > 0, "{}: nothing to count", g.id);
            assert!(!crate::i18n::tr(g.title).is_empty());
        }
        // 모든 지역에 닿을 수 있다(11차 QA): 지역마다 앞 지역의 문지기만 넘은 기록이면 그 지역이 보이고, 넘기 전에는 안 보인다.
        for st in 1..crate::stage::REGIONS {
            let mut p = Progress::default();
            assert!(!reached(st, &p), "stage {st} before its way opens");
            // 앞 지역의 핵을 쥔다(지역과 기록 칸의 짝은 `Progress::keeper_cores` 한 곳).
            p.take_core(st - 1);
            assert!(reached(st, &p), "stage {st} after the keeper before it");
        }
        // 지역마다 주요 목표가 먼저 하나 이상.
        // 0262: 서막 숲(판의 차례 밖)에는 목표가 없다.
        for st in 0..crate::stage::REGIONS {
            let mine: Vec<_> = GOALS.iter().filter(|g| g.stage == st).collect();
            assert!(
                !mine.is_empty() && mine[0].kind == Branch::Main,
                "stage {st}"
            );
        }
    }

    /// 진행은 기록에서 다시 센다: 빈 기록은 아무것도 이루지 않았고, 문을 연 기록은 문 목표를, 셋 다 읽으면 새긴 돌 목표를 이룬다.
    /// 받은 것은 다시 받을 수 없고, 기술 점수 목표를 받으면 기술 점수가 하나 는다.
    #[test]
    fn progress_is_counted_from_the_record_and_a_claim_counts_once() {
        let mut p = Progress::default();
        assert!(GOALS.iter().all(|g| !done(g, &p)));
        p.gates.push("sanctuary".into());
        let gate = &GOALS[0];
        assert!(ready(gate, &p));
        let stones = GOALS.iter().find(|g| g.id == "v.stones").unwrap();
        for k in 0..2 {
            p.read.push(read_id("village", k));
        }
        assert_eq!(count(stones, &p), (2, 3));
        p.read.push(read_id("village", 2));
        assert!(done(stones, &p));
        let before = p.skill_points();
        p.journey.push(stones.id.into());
        assert!(!ready(stones, &p));
        assert_eq!(p.skill_points(), before + 1);
        // 성소의 기술 점수 목표만 받아도 하나.
        assert_eq!(points(&["s.shards".into(), "s.gate".into()]), 1);
        // 0270 D: 필드 보스의 목표는 기록 `fields`에서 센다 — 받아도 기술 점수는 아니다(잔불).
        let stag = GOALS.iter().find(|g| g.id == "s.stag").unwrap();
        assert_eq!(count(stag, &p), (0, 1));
        p.fields.push("sanctuary".into());
        assert!(ready(stag, &p));
        let before = p.skill_points();
        p.journey.push(stag.id.into());
        assert_eq!(p.skill_points(), before);
        // 0349: 마을의 필드 보스도 같은 꼴 — 제 지역의 기록(`fields`의 "village")에서만 세고, 값도 사슴과 같다.
        let hermit = GOALS.iter().find(|g| g.id == "v.hermit").unwrap();
        assert_eq!((hermit.stage, hermit.reward), (1, stag.reward));
        assert_eq!(count(hermit, &p), (0, 1));
        p.fields.push("village".into());
        assert!(ready(hermit, &p));
        let before = p.skill_points();
        p.journey.push(hermit.id.into());
        assert_eq!(p.skill_points(), before);
        // 0351: 정원의 필드 보스도 같은 꼴 — 제 지역의 기록(`fields`의 "garden")에서만 센다.
        let roller = GOALS.iter().find(|g| g.id == "g.roller").unwrap();
        assert_eq!((roller.stage, roller.reward), (2, stag.reward));
        assert_eq!(count(roller, &p), (0, 1));
        p.fields.push("garden".into());
        assert!(ready(roller, &p));
        let before = p.skill_points();
        p.journey.push(roller.id.into());
        assert_eq!(p.skill_points(), before);
        // 0352: 갱도의 필드 보스도 같은 꼴 — 제 지역의 기록(`fields`의 "works")에서만 센다.
        let eel = GOALS.iter().find(|g| g.id == "w.eel").unwrap();
        assert_eq!((eel.stage, eel.reward), (3, stag.reward));
        assert_eq!(count(eel, &p), (0, 1));
        p.fields.push("works".into());
        assert!(ready(eel, &p));
        let before = p.skill_points();
        p.journey.push(eel.id.into());
        assert_eq!(p.skill_points(), before);
    }

    /// 뿌리의 안쪽(0386 8절)의 목표는 핵(쥔 것) · 필드 보스 · 새긴 돌 셋 · 문 · 엘리트 셋 — 제 지역의 기록(`"root"`)에서만 세고, 울림의
    /// 같은 목표와 같은 값이다. 기술 점수는 새긴 돌 하나.
    #[test]
    fn the_inner_roots_goals_are_its_core_field_stones_gate_and_elites() {
        let mine: Vec<&Goal> = GOALS.iter().filter(|g| g.stage == 5).collect();
        let needs: Vec<Need> = mine.iter().map(|g| g.need).collect();
        assert_eq!(
            needs,
            [
                Need::Keeper,
                Need::Read,
                Need::Gate,
                Need::Elites,
                Need::Field
            ]
        );
        for g in &mine {
            let twin = GOALS
                .iter()
                .find(|h| h.stage == 4 && h.need == g.need)
                .unwrap();
            assert_eq!(g.reward, twin.reward, "{}", g.id);
        }
        let mut p = Progress::default();
        p.rope_cores = 1;
        assert!(mine.iter().all(|g| !done(g, &p)));
        p.gates.push("root".into());
        p.fields.push("root".into());
        p.grasp_cores = 1;
        for k in 0..3 {
            p.read.push(read_id("root", k));
            p.elites.push(elite_id("root", k));
        }
        assert!(mine.iter().all(|g| ready(g, &p)), "모두 이뤘다");
        assert_eq!(count(mine[3], &p), (3, 3));
    }

    /// 빈 자리(0388 9절 6)의 목표는 핵(다시 맺힌 매듭) · 새긴 돌 셋 · 문 · 엘리트 셋 · 필드 보스 — 제 지역의 기록(`"seat"`)에서만 세고,
    /// 뿌리의 안쪽의 같은 목표와 같은 값이다. 기술 점수는 새긴 돌 하나.
    #[test]
    fn the_empty_seats_goals_are_its_core_stones_gate_elites_and_field() {
        let mine: Vec<&Goal> = GOALS.iter().filter(|g| g.stage == 6).collect();
        let needs: Vec<Need> = mine.iter().map(|g| g.need).collect();
        assert_eq!(
            needs,
            [
                Need::Keeper,
                Need::Read,
                Need::Gate,
                Need::Elites,
                Need::Field
            ]
        );
        for g in &mine {
            let twin = GOALS
                .iter()
                .find(|h| h.stage == 5 && h.need == g.need)
                .unwrap();
            assert_eq!(g.reward, twin.reward, "{}", g.id);
        }
        let mut p = Progress::default();
        p.grasp_cores = 1;
        p.gates.push("root".into());
        for k in 0..3 {
            p.elites.push(elite_id("root", k));
        }
        assert!(
            mine.iter().all(|g| !done(g, &p)),
            "남의 지역 기록은 세지 않는다"
        );
        let pre = STAGES[6].find_prefix;
        p.gates.push(pre.into());
        p.fields.push(pre.into());
        p.knot_cores = 1;
        for k in 0..3 {
            p.read.push(read_id(pre, k));
            p.elites.push(elite_id(pre, k));
        }
        assert!(mine.iter().all(|g| ready(g, &p)), "모두 이뤘다");
        assert_eq!(count(mine[3], &p), (3, 3));
    }

    /// 빈 자리(0388 9절 5)의 필드 보스 목표: 제 지역의 기록(`fields`의 "seat")에서만 세고, 뿌리의 안쪽의 굴벌레와 같은 값이다.
    #[test]
    fn the_empty_seats_field_goal_counts_its_own_moth() {
        let g = GOALS.iter().find(|g| g.id == "e.moth").unwrap();
        let twin = GOALS.iter().find(|g| g.id == "n.borer").unwrap();
        assert_eq!((g.stage, g.need, g.reward), (6, Need::Field, twin.reward));
        let mut p = Progress::default();
        p.fields.push("root".into());
        assert!(!done(g, &p));
        p.fields.push(STAGES[6].find_prefix.into());
        assert!(ready(g, &p));
    }

    /// 마을의 목표는 성소의 문지기를 넘은 뒤에 보인다(내려가는 길이 그때 열린다).
    #[test]
    fn the_next_regions_goals_appear_after_its_way_down_opens() {
        let mut p = Progress::default();
        assert!(visible(&p).iter().all(|g| g.stage == 0));
        p.cores = 1;
        assert!(visible(&p).iter().any(|g| g.stage == 1));
    }

    /// 보상은 작다(0183 — 새 화폐 없음, 잔불은 한 단 값(50 + 25×레벨)을 넘지 않는다, 기술 점수는 지역마다 하나까지).
    #[test]
    fn rewards_stay_small() {
        for g in &GOALS {
            if let Reward::Embers(n) = g.reward {
                assert!(
                    n <= crate::progression::LEVEL_BASE + crate::progression::LEVEL_STEP,
                    "{}",
                    g.id
                );
            }
        }
        for st in 0..crate::stage::REGIONS {
            let pts = GOALS
                .iter()
                .filter(|g| g.stage == st && g.reward == Reward::Point)
                .count();
            assert!(pts <= 1, "stage {st}");
        }
    }
}
