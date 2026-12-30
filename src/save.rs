//! 기록(0064 M2): 판을 넘어 남는 것 + 판 안의 자리(마지막으로 쉰 쉼터). 설정(`prefs`)과 따로.
//!
//! - 형식: `키=값` 줄(첫 게임 nail `profile.rs` — 키 이름은 바꾸지 않는다, 모르는 키는 지우지 않고 그대로 들고 다닌다,
//!   깨진 줄은 건너뛴다). 그래서 뒤에 칸을 더해도 옛 기록이 그대로 읽힌다.
//! - 자리(슬롯 셋, 0066 — KB `roguelite-save-slots-and-continue`): 웹은 localStorage `knell.save.0`·`.1`·`.2` + 마지막 슬롯
//!   `knell.slot`(web/index.html `knell_rec_*`, 칸 번호 인자), 데스크톱·Android는 설정과 같은 폴더의 `save0.txt`·`save1.txt`·
//!   `save2.txt`·`slot.txt`(임시 파일에 쓰고 이름 바꾸기 — 쓰다 꺼져도 옛 기록이 남는다). 슬롯 1 = 옛 한 칸 그대로(옮기는 코드 없음).
//! - 든 무기도 기록에(`weapon`, 0066 — 설정 칸에 두면 슬롯 사이에 샜다).
//! - 쓰는 때는 앱이 정한다: 바뀐 것이 있을 때만(`Progress` 비교).
use std::collections::BTreeMap;

/// 키 이름(바꾸지 않는다).
pub mod key {
    /// 형식 판(지금 1).
    pub const VERSION: &str = "v";
    /// 잔불(M1, 쓰러져도 잃지 않는다).
    pub const EMBERS: &str = "embers";
    /// 스테이지를 끝낸 횟수.
    pub const CLEARS: &str = "clears";
    /// 판 안의 자리: 마지막으로 쉰 쉼터 번호(없으면 판 밖 — 다음은 입구부터).
    pub const RUN_REST: &str = "run.rest";
    /// 그 쉼터에서 다시 서면 문이 열린 뒤부터인가(1) 입구부터인가(0) — 0032의 되돌아갈 단계.
    pub const RUN_GATE: &str = "run.gate";
    /// 쉰 곳의 지역(0118, `stage::STAGES` 차례)과 이 판에 이긴 문지기 수 — 없으면 0(옛 기록 = 성소).
    pub const RUN_STAGE: &str = "run.stage";
    pub const RUN_DOWN: &str = "run.down";
    /// 이 판에 쓰러뜨린 필드 보스(0270 D): 지역마다 한 비트(`1 << 지역`) — 쉬어도·지역을 떠났다 와도·이어 해도 그 판에는 다시 서지 않는다.
    /// 없으면 0.
    pub const RUN_FIELDS: &str = "run.fields";
    /// 이 판에 거둔 떼 마당의 잔불 무더기(0310): 지역마다 네 비트(`1 << (지역 × 4 + 마당)`) — 그 판에는 다시 고이지 않는다. 없으면 0.
    pub const RUN_HOARDS: &str = "run.hoards";
    /// 이 판에 건너뛴 지역(0342): 지역마다 한 비트(`1 << 지역`) — 그 판에는 오르내리는 길이 그 지역을 비켜 간다(`ways`). 없으면 0.
    pub const RUN_SKIPPED: &str = "run.skipped";
    /// 처음 쓰러뜨린 필드 보스(0270 D): 그 지역의 기록 이름들("sanctuary,…" — `StageDef::find_prefix`). 처음의 확정 떨굼·덤은 한 번만.
    pub const FIELDS: &str = "fields";
    /// 풀어 본 기억(0392 9절 8 — 뿌리 아래의 기억의 자리): 처음 이긴 기억의 기록 이름들("below.memory.0,…" — `stage::memory_id`).
    /// 여정의 목표가 여기서 센다. **보상(마디 한 칸)은 여기서 세지 않는다** — 그것은 판의 것이다(0392 12절 2). 없으면 빈 것.
    pub const MEMORIES: &str = "memories";
    /// 장신구(M3): 가진 것("shell,ear")·낀 것(세 칸 "shell,,ear") — `charms.rs`의 키.
    pub const CHARMS_OWNED: &str = "charm.owned";
    pub const CHARMS_WORN: &str = "charm.worn";
    /// 연 상자 번호들("0,2") — 판을 넘어 남는다(한 번 연 상자는 다시 비어 있다).
    pub const CHESTS: &str = "chests";
    /// 성장(M4): 핵으로 고른 횟수(갈래마다), 가게에서 산 등잔 기름.
    pub const GROW_HP: &str = "grow.hp";
    pub const GROW_FLASK: &str = "grow.flask";
    pub const GROW_HEAL: &str = "grow.heal";
    pub const SHOP_OIL: &str = "shop.oil";
    /// 든 무기(0066: prefs 칸 21에서 옮김 — 슬롯 사이에 새지 않게).
    pub const WEAPON: &str = "weapon";
    /// 가진 방패(0223 — 키 목록, 쉼표)와 든 방패(키). 없으면 키가 없다.
    pub const SHIELDS: &str = "shields";
    pub const SHIELD_WORN: &str = "shield.worn";
    /// 부무기(0223 — 바꾸기 버튼(0261)으로 주무기와 바꿔 든다). 없으면 키가 없다.
    pub const SUB: &str = "weapon.sub";
    /// 끼운 스킬 둘(0151 — 값은 `skills::Id::key`).
    pub const SKILL1: &str = "skill.1";
    pub const SKILL2: &str = "skill.2";
    /// 부무기의 칸 둘(0223 V3 — 무기 칸마다 스킬 둘).
    pub const SKILL_SUB1: &str = "skill.sub.1";
    pub const SKILL_SUB2: &str = "skill.sub.2";
    /// 기술 판(0158): 스킬마다의 단 `skill.rank.<스킬 키>`(0~5)·3단의 고르기 `skill.pick.<스킬 키>`("a"·"b"),
    /// 큰 기술의 단 `ult.rank.<큰 기술 키>`(1~3). 뒤에 스킬 키(`skills::Id::key`·`skills::UPEND_KEY`)를 붙인다.
    /// 처음 그대로인 칸은 쓰지 않는다 — 키가 없는 옛 기록은 처음의 둘 1단·큰 기술 1단.
    pub const SKILL_RANK: &str = "skill.rank.";
    pub const SKILL_PICK: &str = "skill.pick.";
    pub const ULT_RANK: &str = "ult.rank.";
    /// 기술 판의 사본(0405 — 판의 줄들을 `;`로 이은 한 줄). 옛 판은 깊은 단(0404)과 깊은 패시브를 몰라 점수를 적게 세고, 쓴 점수가
    /// 넘친다고 보아 스킬을 비워 다시 적는다. 모르는 키는 그대로 두므로 새 판이 여기서 되찾는다(`kept_board`). 옛 판이 읽어도 판이
    /// 그대로인 기록에는 줄이 없다.
    pub const BOARD_KEPT: &str = "board.kept";
    /// 끼운 큰 기술(0158 G2 — 값은 `skills::Ult::key`). 쟁반 뒤집기(처음의 것)면 쓰지 않는다.
    pub const ULT_WORN: &str = "ult.worn";
    /// 걸친 덧옷(0176 — 값은 `garb::Def::key`). 안 걸쳤으면 쓰지 않는다. 가진 덧옷은 `finds`에서 센다.
    pub const GARB_WORN: &str = "garb.worn";
    /// 가진 덧옷(0291 — 덧옷이 아이템이 되며 떨어지고 거둔다: 키 목록, 쉼표). 키가 없는 옛 기록은 주운 숨은 물건(`finds`)에서 센다 —
    /// 거둬 내놓은 것(`codex.had`의 `garb.<키>`)은 빼고. 비었으면 쓰지 않는다.
    pub const GARBS: &str = "garbs";
    /// 벼린 단(0180 → 0308 걷음): 옛 기록의 `forge.<무기 키>` = 1~3. 이제 읽어서 그 단에 쓴 잔불을 한 번 돌려주고(`forge_refund`),
    /// 쓸 때 지운다 — 다시 읽어도 두 번 돌려주지 않는다. 다른 뜻으로 쓰지 않는다.
    pub const FORGE: &str = "forge.";
    /// 가진 무기(0117): 무기 기록 키들("sword,hammer") — 맨손은 늘 있다. 키가 없는 옛 기록(판을 한 번이라도 한 것)은 다 가진 것으로.
    pub const WEAPONS: &str = "weapons";
    /// 쌓인 플레이 시간(초, 0081 — 이어하기 목록의 "시간"). 개발 판·메뉴·타이틀에 있는 동안은 세지 않는다.
    pub const PLAY: &str = "play";
    /// 잔불 레벨(0104, v0.4.0 G1): 줄마다 올린 단 0~5.
    pub const LV_LIFE: &str = "lv.life";
    pub const LV_STAMINA: &str = "lv.stamina";
    pub const LV_MIGHT: &str = "lv.might";
    /// 깊은 단만 따로(0404 — "생명,기력,힘", 저마다 0~2). `lv.*`가 진실이고 이것은 버팀이다: 단이 다섯까지인 옛 판은 `lv.*`를 5로
    /// 깎아 다시 적지만 모르는 키는 그대로 두므로, 그 기록을 새 판이 읽으면 여기서 되찾는다. 깊은 단이
    /// 없으면 줄이 없다.
    pub const LV_DEEP: &str = "lv.deep";
    /// 숨은 물건(0105): 주운 것의 기록 이름들("sanctuary.lamp.0,sanctuary.sip.1").
    pub const FINDS: &str = "finds";
    /// 처음 쓰러뜨린 엘리트(0112): 기록 이름들("sanctuary.elite.0,…") — 처음 덤은 한 번만.
    pub const ELITES: &str = "elites";
    /// 시작한 판 수(0122 — 주민 재방문 "처음 본 판이 끝난 뒤의 다른 판").
    pub const RUNS: &str = "runs";
    /// 주민을 처음 본 판(`V01:3,…`)·재방문으로 바뀐 주민(`V01,…`, 단방향).
    pub const RESIDENTS_SEEN: &str = "residents.seen";
    pub const RESIDENTS_CHANGED: &str = "residents.changed";
    /// 도감(0130): 본 것의 이름(`codex::obs_key`, 쉼표).
    pub const CODEX: &str = "codex";
    /// 읽은 새긴 돌(0183 — 여정의 "새긴 돌을 모두 읽어라"): `<지역 앞>.<몇째>`, 쉼표.
    pub const READ: &str = "read";
    /// 받은 여정 목표(0183): 목표 아이디, 쉼표. 진행은 다른 기록에서 다시 센다 — 여기는 "받았다"만.
    pub const JOURNEY: &str = "journey";
    /// 받은 도감 칸의 보상(0265): `codex::paid_key` 이름들, 쉼표.
    pub const CODEX_PAID: &str = "codex.paid";
    /// 팔거나 내려놓아 이제는 없는 물건(0266 — 도감이 한 번 가졌던 것으로 기억한다): `codex::paid_key` 이름들, 쉼표.
    pub const CODEX_HAD: &str = "codex.had";
    /// 문 장치로 연 문(0113): 스테이지 이름 앞(`find_prefix`)들 — 한 번 열면 판을 넘어 열려 있다(지름길).
    pub const GATES: &str = "gates";
    /// 문지기 핵 점수(0105): 이긴 횟수, `progression::CORE_CAP`까지.
    pub const CORE_WARDEN: &str = "core.warden";
    /// 깨진 종지기 핵 점수(0125, v0.5.0 C3): 둘째 지역 문지기를 이긴 횟수, `CORE_CAP`까지.
    pub const CORE_BELL: &str = "core.bellkeeper";
    /// 이끼 덮인 문지기 핵 점수(0185, `CORE_CAP`까지).
    pub const CORE_MOSS: &str = "core.mossward";
    /// 넷째 문지기 핵 점수(0208, `CORE_CAP`까지 — 내부 이름 "감독", 기록 키는 바꾸지 않는다).
    pub const CORE_OVERSEER: &str = "core.overseer";
    /// 다섯째 문지기 핵 점수(0384 — 줄을 쥔 몸, `CORE_CAP`까지).
    pub const CORE_ROPE: &str = "core.rope";
    /// 여섯째 문지기 핵 점수(0386 — 쥔 것, `CORE_CAP`까지).
    pub const CORE_GRASP: &str = "core.grasp";
    /// 일곱째 문지기 핵 점수(0388 — 다시 맺힌 매듭, `CORE_CAP`까지).
    pub const CORE_KNOT: &str = "core.knot";
    /// 여덟째 문지기 핵 점수(0390 — 마른 우물지기, `CORE_CAP`까지).
    pub const CORE_WELL: &str = "core.well";
    /// 아홉째 문지기 핵 점수(0392 — 놓지 못한 실, `CORE_CAP`까지).
    pub const CORE_HOLD: &str = "core.hold";
    /// v0.4.0 옮기기를 했다(0105 — 핵 고르기 → 생명·숨은 물건·핵 점수). 한 번만.
    pub const MIGRATED_V04: &str = "migrated.v04";
    /// 0166: 처음의 둘(휘돌이·가로지르기)도 기술 점수로 배운다. 이 깃발이 없는 기록(그 전의 판)은 둘을 이미 가졌던 것이다 —
    /// 1단으로 읽고 그 값을 점수로 지닌다(`SKILL_GIFT` — 남은 점수는 그대로).
    pub const MIGRATED_V06: &str = "migrated.v06";
    /// 기록의 몫(0167 → 0169): 셈 밖에서 받은 기술 점수 — 처음의 둘을 값 없이 받았던 옛 기록은 둘(`skills::GIFT_POINTS`),
    /// 새 판은 튜토리얼의 몸 걸음 넷을 마친 상 하나(`tutorial::REWARD_POINTS`). 그 전에는 없다.
    pub const SKILL_GIFT: &str = "skill.gift";
    /// 0172: 쟁반 뒤집기(큰 기술)도 기술 점수로 배운다. 이 깃발이 없는 기록(그 전의 판)은 그것을 값 없이 가졌던 것이다 —
    /// 1단으로 읽고 그 값(`skills::ULT_LEARN`)을 점수로 지닌다(`ULT_GIFT` — 남은 점수는 그대로).
    pub const MIGRATED_ULT: &str = "migrated.ult";
    /// 0220: 검도 얻어서 쓴다(새 판은 맨손 — 깨어난 자리 곁에 떨어진 검을 줍는다). 이 깃발이 없는 기록(그 전의 판)은 검을 이미
    /// 가졌던 것이다 — 읽을 때 가진 무기에 넣는다.
    pub const MIGRATED_SWORD: &str = "migrated.sword";
    /// 옛 기록이 값 없이 받았던 쟁반 뒤집기의 몫(0172): 셈 밖에서 받은 기술 점수 — 튜토리얼의 상(`SKILL_GIFT`)과 따로 센다.
    pub const ULT_GIFT: &str = "ult.gift";
    /// 튜토리얼(0167): 지난 걸음 수(`tutorial::DONE`이면 다 지났다). 이 키가 없는 옛 기록은 `tutorial::start_for_old`.
    pub const TUTORIAL: &str = "tut.step";
    /// 상황 힌트(0209 T2 — `tutorial::Tip`)를 본 비트. 없으면 0(아무것도 안 봤다).
    pub const TIPS: &str = "tut.tips";
    /// 깨어나는 첫 장면(0171)을 보았다(1) / 아직(0). 이 키가 없는 옛 기록은 본 것으로 친다(이미 걷던 방랑자다).
    pub const WOKE: &str = "woke";
    /// 깨어난 자리의 화로에 불을 붙였다(0171 — 처음 거기서 쉴 때). 이 키가 없는 옛 기록은 붙인 것으로.
    pub const HEARTH_LIT: &str = "hearth.lit";
    /// 서막 숲(0262)을 지나 성소에 들었다(1) / 아직(0). 이 키가 없으면 `woke`를 따른다 — 이미 깨어난 기록(옛 판)은 숲을 보지 않는다.
    pub const PROLOGUE: &str = "prologue";
    /// 끝을 보았다(0392 3절 6 — 놓지 못한 실을 놓았다: 1). 보지 않은 기록에는 이 줄이 없다(없으면 0).
    pub const ENDED: &str = "ended";
    /// 기술 나무(0106)의 옛 꼴: 갈래마다 **앞에서부터** 연 칸 수. 0161부터는 `tree.cells.*`가 없을 때만 읽는다("앞에서부터 N칸").
    /// 쓸 때는 앞에서부터 이어 연 수를 적는다(옛 판이 읽어도 가진 것보다 많이 열리지 않는다). 목표 핀 `tree.pin`은 0161에서 걷었다 —
    /// 읽지도 쓰지도 않는다(옛 기록의 줄은 모르는 키처럼 그대로 지닌다).
    pub const TREE_BEAT: &str = "tree.beat";
    pub const TREE_RIPOSTE: &str = "tree.riposte";
    pub const TREE_FOOTING: &str = "tree.footing";
    /// 연 패시브 칸(0161 — 칸마다 따로): `tree.cells.<갈래>` = 연 자리들("1,2,4" — 1이 첫 칸). 연 칸이 없는 갈래는 쓰지 않는다.
    pub const TREE_CELLS: [&str; 3] = [
        "tree.cells.beat",
        "tree.cells.riposte",
        "tree.cells.footing",
    ];
    pub const TREE_COUNTS: [&str; 3] = [TREE_BEAT, TREE_RIPOSTE, TREE_FOOTING];
    /// 켠 맺음(0214 — 키 이름 `progression::Key::key`, 없으면 줄이 없다).
    pub const TREE_KEY: &str = "tree.key";
    /// 연 다리 칸(0215 — `progression::Link::key`들, 쉼표). 없으면 줄이 없다.
    pub const TREE_LINKS: &str = "tree.links";
    /// 연 결의 칸(0223 11절 — 키들, 바꾸지 않는다).
    pub const TREE_VEINS: &str = "tree.veins";
    /// 속성 패시브의 고르기 II(0274 ② — 결의 키들, 쉼표). 없으면 줄이 없다(모두 I).
    pub const TREE_VEIN_PICKS: &str = "tree.vein_picks";
    /// 숫자 칸의 고르기 II(0215 — 갈래마다 II인 칸의 자리들, `tree.cells.*`와 같은 꼴). 없으면 모두 I.
    pub const TREE_PICKS: [&str; 3] = [
        "tree.picks.beat",
        "tree.picks.riposte",
        "tree.picks.footing",
    ];
}

/// 글 기록(키 → 값). 모르는 키도 지키며 들고 다닌다.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Record {
    map: BTreeMap<String, String>,
}

impl Record {
    /// 목록 칸(`a,b,c`)을 쓴다 — 이 판이 아는 것(`known`) 뒤에, 원래 값에 있던 **이 판이 모르는 키**를 그대로 붙인다(0365 — 다음
    /// 마일스톤 판이 쓴 무기 · 방패 · 덧옷 · 장신구를 이 판이 다시 쓰며 지우지 않게. 두 갈래가 `dev`의 같은 기록을 쓴다).
    /// 붙인 것까지 비면 `None`(칸을 지울지 빈 값을 쓸지는 부르는 쪽이 정한다).
    pub fn list_keeping_unknown<'a>(
        &self,
        k: &str,
        known: impl IntoIterator<Item = &'a str>,
        knows: impl Fn(&str) -> bool,
    ) -> Option<String> {
        let mut v: Vec<&str> = known.into_iter().collect();
        for t in self.get(k).unwrap_or("").split(',').map(str::trim) {
            if !t.is_empty() && !knows(t) && !v.contains(&t) {
                v.push(t);
            }
        }
        (!v.is_empty()).then(|| v.join(","))
    }

    pub fn parse(text: &str) -> Record {
        let mut map = BTreeMap::new();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                let k = k.trim();
                if !k.is_empty() {
                    map.insert(k.to_string(), v.trim().to_string());
                }
            }
        }
        Record { map }
    }

    pub fn to_text(&self) -> String {
        let mut s = String::new();
        for (k, v) in &self.map {
            s.push_str(k);
            s.push('=');
            s.push_str(v);
            s.push('\n');
        }
        s
    }

    pub fn get(&self, k: &str) -> Option<&str> {
        self.map.get(k).map(String::as_str)
    }

    pub fn num(&self, k: &str) -> Option<u32> {
        self.get(k)?.parse().ok()
    }

    pub fn set(&mut self, k: &str, v: impl ToString) {
        self.map.insert(k.to_string(), v.to_string());
    }

    pub fn remove(&mut self, k: &str) {
        self.map.remove(k);
    }

    /// `prefix`로 시작하는 키들(키의 나머지, 값) — 수가 정해지지 않은 줄(아이템)을 읽는다.
    pub fn with_prefix<'a>(&'a self, prefix: &'a str) -> impl Iterator<Item = (&'a str, &'a str)> {
        self.map
            .iter()
            .filter_map(move |(k, v)| k.strip_prefix(prefix).map(|rest| (rest, v.as_str())))
    }

    /// `prefix`로 시작하는 키를 모두 지운다(다시 쓰기 전에 — 없어진 아이템의 줄이 남지 않게).
    pub fn remove_prefix(&mut self, prefix: &str) {
        self.map.retain(|k, _| !k.starts_with(prefix));
    }
}

/// 판 안의 자리: 쉼터 번호와 문이 열린 뒤인지, 어느 지역(0118)의 쉼터인지, 이 판에 이긴 문지기 수.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RunAt {
    pub rest: usize,
    pub gate_open: bool,
    pub stage: usize,
    pub down: usize,
    /// 이 판에 쓰러뜨린 필드 보스(0270 D — 지역마다 한 비트).
    pub fields: u32,
    /// 이 판에 거둔 잔불 무더기(0310 — 지역마다 네 비트, `hoard_bit`).
    pub hoards: u64,
    /// 이 판에 건너뛴 지역(0342 — 지역마다 한 비트, `ways::between`).
    pub skipped: u32,
}

/// 지역 `stage`의 `yard`째 떼 마당 무더기의 비트(0310 — `RunAt::hoards`). u64(0365 — 지역마다 네 비트라 u32는 계획된
/// 아홉째 지역부터 넘쳤다: 디버그는 패닉, 릴리스는 성소의 비트와 겹쳤다). 기록의 글은 같은 십진수라 옛 기록이 그대로 읽힌다.
pub const fn hoard_bit(stage: usize, yard: usize) -> u64 {
    1 << (stage * 4 + yard)
}

/// 기록에서 게임이 쓰는 것(앱이 들고 있다가 바뀌면 쓴다).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Progress {
    pub embers: u32,
    pub clears: u32,
    pub run: Option<RunAt>,
    pub owned: Vec<crate::charms::Id>,
    pub worn: [Option<crate::charms::Id>; crate::charms::SLOTS],
    pub chests: Vec<u32>,
    pub growth: crate::growth::Growth,
    /// 잔불 레벨(0104).
    pub level: crate::progression::Level,
    /// 주운 숨은 물건의 기록 이름(0105).
    pub finds: Vec<String>,
    /// 처음 쓰러뜨린 엘리트의 기록 이름(0112).
    pub elites: Vec<String>,
    /// 처음 쓰러뜨린 필드 보스의 지역 이름(0270 D — `find_prefix`).
    pub fields: Vec<String>,
    /// 처음 이긴 기억의 기록 이름(0392 9절 8 — `stage::memory_id`). 여정의 목표만 읽는다.
    pub memories: Vec<String>,
    /// 시작한 판 수·주민을 처음 본 판·바뀐 주민(0122).
    pub runs: u32,
    pub residents_seen: Vec<(String, u32)>,
    pub residents_changed: Vec<String>,
    /// 도감에 적힌 것(0130).
    pub codex: Vec<String>,
    /// 읽은 새긴 돌(0183).
    pub read: Vec<String>,
    /// 받은 여정 목표(0183).
    pub journey: Vec<String>,
    /// 받은 도감 칸의 보상(0265 — `codex::paid_key`).
    pub codex_paid: Vec<String>,
    /// 팔거나 내려놓아 이제는 없는 물건(0266 — 도감이 그대로 보인다).
    pub codex_had: Vec<String>,
    /// 문 장치로 연 문(0113).
    pub gates: Vec<String>,
    /// 성소 문지기 핵 점수(0105, `CORE_CAP`까지).
    pub cores: u32,
    /// 깨진 종지기 핵 점수(0125, `CORE_CAP`까지).
    pub bell_cores: u32,
    /// 이끼 덮인 문지기 핵 점수(0185, `CORE_CAP`까지).
    pub moss_cores: u32,
    /// 넷째 문지기 핵 점수(0208, `CORE_CAP`까지).
    pub overseer_cores: u32,
    /// 다섯째 문지기 핵 점수(0384, `CORE_CAP`까지).
    pub rope_cores: u32,
    /// 여섯째 문지기 핵 점수(0386, `CORE_CAP`까지).
    pub grasp_cores: u32,
    /// 일곱째 문지기 핵 점수(0388, `CORE_CAP`까지).
    pub knot_cores: u32,
    /// 여덟째 문지기 핵 점수(0390, `CORE_CAP`까지).
    pub well_cores: u32,
    /// 아홉째 문지기 핵 점수(0392, `CORE_CAP`까지).
    pub hold_cores: u32,
    /// 든 무기(없으면 옛 prefs 칸의 값을 쓴다).
    pub weapon: Option<crate::weapons::Id>,
    /// 부무기(0223).
    pub sub: Option<crate::weapons::Id>,
    /// 가진 방패·든 방패(0223 — 가진 것만 든다).
    pub shields: Vec<crate::shield::Id>,
    pub shield: Option<crate::shield::Id>,
    /// 가진 무기(0117 — 무기는 얻어서 쓴다). 맨손은 넣지 않는다(늘 있다).
    pub weapons: Vec<crate::weapons::Id>,
    /// 끼운 스킬 둘(0151). 기록에 없으면 처음의 둘(`skills::START`). 배운 스킬만 끼운다(0158).
    pub skills: crate::skills::Worn,
    /// 부무기 칸에 끼운 스킬 둘(0223 V3). 주무기와 부무기를 바꿔 들면 `skills`와 맞바뀐다.
    pub sub_skills: crate::skills::Worn,
    /// 가방(0223 V4b): 가진 아이템 하나하나(등급·옵션)와 낀 자리. 바탕(무엇을 가졌고 무엇을 꼈나)은 위의 옛 칸들이 말하고,
    /// 가방은 그 바탕의 **어느 것**인지를 말한다 — `settle_items`가 둘을 맞춘다(옛 기록은 바탕마다 보통 것 하나로 옮겨진다).
    pub bag: crate::items::Bag,
    /// 바닥에 둔 아이템(0226) — 지역마다, 게임을 꺼도 남는다.
    pub ground: crate::items::Ground,
    /// 상인의 짐(0291 — 지역마다 `merchant::STOCK`개, 쉬면 새로 푼다). 기록 `stock.<n>`.
    pub stock: Vec<crate::merchant::Ware>,
    /// 끼운 큰 기술(0158 G2 — 하나). 기록에 없으면 쟁반 뒤집기. 배운 것만 끼운다.
    pub ult: crate::skills::Ult,
    /// 걸친 덧옷(0176 — 하나, 가진 것만).
    pub garb: Option<crate::garb::Id>,
    /// 가진 덧옷(0291 — 표 순서, 기록 `garbs`). 줍거나 떨어진 것을 주우면 들고, 마지막 하나를 거두면 빠진다(`part_with`).
    pub garbs: Vec<crate::garb::Id>,
    /// 기술 판(0158 → 0161): 스킬마다의 단·고르기, 큰 기술의 단, 연 패시브 칸(`board.cells` — 옛 `tree`).
    pub board: crate::skills::Board,
    /// 기록의 몫(0167 → 0169): 셈 밖에서 받은 기술 점수 — 옛 기록의 처음 둘(2) 또는 튜토리얼의 상(1). 새 판은 0에서 선다.
    pub gift: u32,
    /// 옛 기록이 값 없이 받았던 쟁반 뒤집기의 몫(0172 — 기술 점수. 새 판은 0).
    pub ult_gift: u32,
    /// 튜토리얼에서 지난 걸음 수(0167). 새 판은 0.
    pub tutorial: u8,
    /// 본 상황 힌트의 비트(0209 T2 — `tutorial::Tip::bit`).
    pub tips: u16,
    /// 깨어나는 첫 장면을 보았다(0171). 새 기록은 거짓 — 첫 판이 그 장면으로 열린다.
    pub woke: bool,
    /// 깨어난 자리의 화로에 불이 붙었다(0171). 새 기록은 거짓 — 그 화로가 꺼진 채 서 있다.
    pub lit: bool,
    /// 서막 숲을 지나 성소에 들었다(0262). 새 기록은 거짓 — 첫 판이 숲에서 열린다.
    pub prologue: bool,
    /// 끝을 보았다(0392 3절 6 — 쥔 손을 폈다). 그 끝에서만 선다 — 판은 전처럼 다시 시작할 수 있다.
    pub ended: bool,
    /// 쌓인 플레이 시간(초, 0081).
    pub play: u32,
    /// 원래 기록(모르는 키를 지키려고 — 쓸 때 이 위에 덮는다).
    base: Record,
}

impl Progress {
    pub fn from_record(r: Record) -> Progress {
        let run = r.num(key::RUN_REST).map(|i| RunAt {
            rest: i as usize,
            gate_open: r.num(key::RUN_GATE) == Some(1),
            stage: r.num(key::RUN_STAGE).unwrap_or(0) as usize,
            down: r.num(key::RUN_DOWN).unwrap_or(0) as usize,
            fields: r.num(key::RUN_FIELDS).unwrap_or(0),
            hoards: r
                .get(key::RUN_HOARDS)
                .and_then(|v| v.parse().ok())
                .unwrap_or(0),
            skipped: r.num(key::RUN_SKIPPED).unwrap_or(0),
        });
        let owned = crate::charms::decode_owned(r.get(key::CHARMS_OWNED).unwrap_or(""));
        let worn = crate::charms::decode_worn(r.get(key::CHARMS_WORN).unwrap_or(""), &owned);
        let mut chests: Vec<u32> = r
            .get(key::CHESTS)
            .unwrap_or("")
            .split(',')
            .filter_map(|c| c.trim().parse().ok())
            .collect();
        chests.sort();
        chests.dedup();
        let small = |k: &str| r.num(k).unwrap_or(0).min(u8::MAX as u32) as u8;
        let growth = crate::growth::Growth {
            hp: small(key::GROW_HP),
            flask: small(key::GROW_FLASK),
            heal: small(key::GROW_HEAL),
            oil: r.num(key::SHOP_OIL) == Some(1),
        };
        let rank = |k: &str| {
            r.num(k)
                .unwrap_or(0)
                .min(crate::progression::MAX_RANK as u32) as u8
        };
        let level = crate::progression::Level {
            life: rank(key::LV_LIFE),
            stamina: rank(key::LV_STAMINA),
            might: rank(key::LV_MIGHT),
        }
        .with_deep(r.get(key::LV_DEEP).unwrap_or(""));
        let mut finds: Vec<String> = r
            .get(key::FINDS)
            .unwrap_or("")
            .split(',')
            .map(str::trim)
            .filter(|f| !f.is_empty())
            .map(str::to_string)
            .collect();
        finds.sort();
        finds.dedup();
        let mut elites: Vec<String> = r
            .get(key::ELITES)
            .unwrap_or("")
            .split(',')
            .map(str::trim)
            .filter(|f| !f.is_empty())
            .map(str::to_string)
            .collect();
        elites.sort();
        elites.dedup();
        let mut fields: Vec<String> = r
            .get(key::FIELDS)
            .unwrap_or("")
            .split(',')
            .map(str::trim)
            .filter(|f| !f.is_empty())
            .map(str::to_string)
            .collect();
        fields.sort();
        fields.dedup();
        let mut memories: Vec<String> = r
            .get(key::MEMORIES)
            .unwrap_or("")
            .split(',')
            .map(str::trim)
            .filter(|f| !f.is_empty())
            .map(str::to_string)
            .collect();
        memories.sort();
        memories.dedup();
        let mut gates: Vec<String> = r
            .get(key::GATES)
            .unwrap_or("")
            .split(',')
            .map(str::trim)
            .filter(|f| !f.is_empty())
            .map(str::to_string)
            .collect();
        gates.sort();
        gates.dedup();
        let cores = r
            .num(key::CORE_WARDEN)
            .unwrap_or(0)
            .min(crate::progression::CORE_CAP);
        let bell_cores = r
            .num(key::CORE_BELL)
            .unwrap_or(0)
            .min(crate::progression::CORE_CAP);
        let moss_cores = r
            .num(key::CORE_MOSS)
            .unwrap_or(0)
            .min(crate::progression::CORE_CAP);
        let overseer_cores = r
            .num(key::CORE_OVERSEER)
            .unwrap_or(0)
            .min(crate::progression::CORE_CAP);
        let rope_cores = r
            .num(key::CORE_ROPE)
            .unwrap_or(0)
            .min(crate::progression::CORE_CAP);
        let grasp_cores = r
            .num(key::CORE_GRASP)
            .unwrap_or(0)
            .min(crate::progression::CORE_CAP);
        let knot_cores = r
            .num(key::CORE_KNOT)
            .unwrap_or(0)
            .min(crate::progression::CORE_CAP);
        let well_cores = r
            .num(key::CORE_WELL)
            .unwrap_or(0)
            .min(crate::progression::CORE_CAP);
        let hold_cores = r
            .num(key::CORE_HOLD)
            .unwrap_or(0)
            .min(crate::progression::CORE_CAP);
        let migrated = r.num(key::MIGRATED_V04) == Some(1);
        let cells = read_tree(&r);
        let residents_seen: Vec<(String, u32)> = r
            .get(key::RESIDENTS_SEEN)
            .unwrap_or("")
            .split(',')
            .filter_map(|e| {
                let (id, n) = e.trim().split_once(':')?;
                Some((id.to_string(), n.parse().ok()?))
            })
            .collect();
        let residents_changed = read_list(&r, key::RESIDENTS_CHANGED);
        let codex = read_list(&r, key::CODEX);
        let read = read_list(&r, key::READ);
        let journey = read_list(&r, key::JOURNEY);
        let codex_paid = read_list(&r, key::CODEX_PAID);
        let codex_had = read_list(&r, key::CODEX_HAD);
        let runs = r.num(key::RUNS).unwrap_or(0);
        // 0166 전의 기록: 처음의 둘은 값 없이 가졌다 — 잃지 않게 1단으로(이미 올렸으면 그대로), 그 값은 기록의 몫
        // (`gift` 둘)으로 얹어 남은 점수는 그대로다. 한 번도 쓴 적 없는 기록(빈 슬롯·깨진 글)은 옛 기록이 아니다 — 새 판으로 읽는다.
        let before_v06 = r.num(key::VERSION).is_some() && r.num(key::MIGRATED_V06) != Some(1);
        // 0172 전의 기록: 쟁반 뒤집기(큰 기술)를 값 없이 가졌다 — 같은 꼴로 지킨다(1단 + 그 값을 기록의 몫으로).
        let before_ult = r.num(key::VERSION).is_some() && r.num(key::MIGRATED_ULT) != Some(1);
        let board = kept_board(&r, read_board(&r, cells, before_v06, before_ult));
        let r_has_no_weapons = r.get(key::WEAPONS).is_none();
        // 0220 전의 기록: 검은 처음부터 가졌다 — 잃지 않게 가진 무기에 넣는다. 한 번도 쓴 적 없는 기록은 새 판(맨손).
        let before_sword = r.num(key::VERSION).is_some() && r.num(key::MIGRATED_SWORD) != Some(1);
        let r_weapons = r.get(key::WEAPONS).map(str::to_string);
        // 덧옷(0176 → 0291): 가진 것만 걸친다(가진 것이 없으면 벗은 채).
        let garbs = read_garbs(&r, &finds, &codex_had);
        let garb = r
            .get(key::GARB_WORN)
            .and_then(crate::garb::by_key)
            .filter(|id| garbs.contains(id));
        let shields = read_shields(&r);
        let mut p = Progress {
            growth,
            level,
            finds,
            elites,
            fields,
            memories,
            runs,
            residents_seen,
            residents_changed,
            codex,
            read,
            journey,
            codex_paid,
            codex_had,
            gates,
            cores,
            bell_cores,
            moss_cores,
            overseer_cores,
            rope_cores,
            grasp_cores,
            knot_cores,
            well_cores,
            hold_cores,
            weapon: r.get(key::WEAPON).and_then(crate::weapons::Id::by_key),
            // 주무기와 같은 보조무기(0290 — 같은 무기 둘)도 읽는다: 그 바탕의 아이템이 둘 없으면 `settle_items`가 비운다.
            sub: r.get(key::SUB).and_then(crate::weapons::Id::by_key),
            // 방패는 보조무기 칸에 든다(0224): 그 칸에 무기가 있는 옛 기록은 방패를 내린다(가진 것에는 남는다).
            shield: r
                .get(key::SHIELD_WORN)
                .and_then(crate::shield::Id::by_key)
                .filter(|id| shields.contains(id))
                .filter(|_| {
                    // (주무기와 같은 보조무기는 0290 전에는 월드가 버렸다 — 그런 옛 기록의 방패는 그대로 두고, 같은 무기 둘이 서지
                    // 못하면 `settle_items`가 보조무기를 비운다 · 서면 방패를 내린다.)
                    let main = r.get(key::WEAPON).and_then(crate::weapons::Id::by_key);
                    r.get(key::SUB)
                        .and_then(crate::weapons::Id::by_key)
                        .is_none_or(|w| Some(w) == main)
                }),
            shields,
            skills: {
                let at = |k: &str, d: crate::skills::Id| {
                    r.get(k).and_then(crate::skills::Id::by_key).unwrap_or(d)
                };
                crate::skills::Worn(crate::skills::sane([
                    at(key::SKILL1, crate::skills::START[0]),
                    at(key::SKILL2, crate::skills::START[1]),
                ]))
            },
            sub_skills: {
                let at = |k: &str, d: crate::skills::Id| {
                    r.get(k).and_then(crate::skills::Id::by_key).unwrap_or(d)
                };
                crate::skills::Worn(crate::skills::sane([
                    at(key::SKILL_SUB1, crate::skills::START[0]),
                    at(key::SKILL_SUB2, crate::skills::START[1]),
                ]))
            },
            ult: r
                .get(key::ULT_WORN)
                .and_then(crate::skills::Ult::by_key)
                .unwrap_or_default(),
            garb,
            garbs,
            board,
            tutorial: match r.num(key::TUTORIAL) {
                Some(n) => n.min(crate::tutorial::DONE as u32) as u8,
                // 이 게임이 쓴 적 있는 기록(옛 판): 아는 만큼 건너뛴다. 빈 슬롯은 처음부터.
                None if r.num(key::VERSION).is_some() => {
                    crate::tutorial::start_for_old(level.total())
                }
                None => 0,
            },
            tips: r.num(key::TIPS).unwrap_or(0).min(u16::MAX as u32) as u16,
            // 0171: 이 게임이 쓴 적 있는 기록인데 키가 없으면 옛 판 — 이미 깨어나 걷던 방랑자다.
            woke: r
                .num(key::WOKE)
                .map_or(r.num(key::VERSION).is_some(), |n| n > 0),
            lit: r
                .num(key::HEARTH_LIT)
                .map_or(r.num(key::VERSION).is_some(), |n| n > 0),
            // 0262: 키가 없으면 깨어났나를 따른다 — 이미 깨어난 기록(이 키 전의 판)은 숲을 지난 것으로.
            prologue: r.num(key::PROLOGUE).map_or(
                r.num(key::WOKE)
                    .map_or(r.num(key::VERSION).is_some(), |n| n > 0),
                |n| n > 0,
            ),
            ended: r.num(key::ENDED).is_some_and(|n| n > 0),
            ult_gift: if before_ult {
                crate::skills::ULT_LEARN
            } else {
                r.num(key::ULT_GIFT)
                    .unwrap_or(0)
                    .min(crate::skills::ULT_LEARN)
            },
            gift: if before_v06 {
                crate::skills::GIFT_POINTS
            } else {
                r.num(key::SKILL_GIFT)
                    .unwrap_or(0)
                    .min(crate::skills::GIFT_POINTS)
            },
            weapons: {
                let mut v: Vec<crate::weapons::Id> = r_weapons
                    .map(|v| {
                        v.split(',')
                            .filter_map(|k| crate::weapons::Id::by_key(k.trim()))
                            .filter(|&w| w != crate::weapons::Id::Fists)
                            .collect()
                    })
                    .unwrap_or_default();
                if before_sword && !v.contains(&crate::weapons::Id::Sword) {
                    v.insert(0, crate::weapons::Id::Sword);
                }
                v
            },
            play: r.num(key::PLAY).unwrap_or(0),
            // 0308: 벼리기를 걷으며 벼린 단에 쓴 잔불을 돌려준다(옛 `forge.*` 키는 쓸 때 지운다).
            embers: r.num(key::EMBERS).unwrap_or(0) + forge_refund(&r),
            clears: r.num(key::CLEARS).unwrap_or(0),
            run,
            owned,
            worn,
            chests,
            bag: crate::items::Bag::read(&r),
            ground: crate::items::Ground::read(&r),
            stock: crate::merchant::read(&r),
            base: r,
        };
        p.migrate_after_read(migrated, r_has_no_weapons, before_v06, before_ult);
        // 가방(0223 V4b): 가진 바탕마다 아이템 하나는 있게 — 옛 기록의 무기·방패·장신구가 보통 것으로 옮겨진다.
        p.settle_items();
        p
    }

    /// 읽은 뒤의 옛 기록 옮기기(0105 · 0117 · 0158 · 0166 · 0172): 옛 칸을 지금 규칙으로 — 값은 잃지 않는다(0251 R8b).
    fn migrate_after_read(
        &mut self,
        migrated: bool,
        no_weapons: bool,
        before_v06: bool,
        before_ult: bool,
    ) {
        if !migrated {
            migrate_v04(self);
        }
        // 0117: 가진 무기 키가 없는 옛 기록은 — 판을 한 번이라도 했으면 무기를 다 가진 채로(잃는 것 없이), 새 기록은 검만.
        if no_weapons && self.has_any() {
            self.weapons = crate::weapons::IDS
                .into_iter()
                .filter(|&w| w != crate::weapons::Id::Fists)
                .collect();
        }
        // 기술 판(0158): 가진 점수 안으로 바로잡는다. 안 배운 스킬이 놓인 칸은 빈 칸으로 둔다(0166).
        let total = self.skill_points();
        // 0270 C5: 어느 판에도 서지 않는 칸은 처음으로 — 그 점수는 남은 점수로 돌아온다(나머지 산 것은 그대로). 끼운 스킬 칸은
        // 빈 칸이 되고(안 배운 스킬), 끼운 큰 기술은 아래 `wearable_ult`가 옮긴다.
        self.board = crate::plates::drop_unseated(self.board).sane(total);
        // 넘쳐서 처음으로 돌아간 옛 기록도 처음의 둘은 지닌다(그 값이 기록의 몫이다).
        if before_v06 {
            let kept = self.board.with_starters();
            if kept.spent() <= total {
                self.board = kept;
            }
            // 옛 규칙(0158): 안 배운 스킬이 끼워진 옛 기록은 처음의 둘로 — 스킬 버튼이 빈 채로 돌아오지 않게.
            if self.skills.0.iter().any(|&id| !self.board.learned(id)) {
                self.skills = crate::skills::Worn(crate::skills::START);
            }
        }
        // 넘쳐서 처음으로 돌아간 옛 기록도 쟁반 뒤집기는 지닌다(0172 — 그 값이 기록의 몫이다).
        if before_ult {
            let kept = self.board.with_upend();
            if kept.spent() <= total {
                self.board = kept;
            }
        }
        self.ult = self.board.wearable_ult(self.ult);
    }

    /// 기술 점수(0158 나 → 0161)의 합: 총 레벨 + 처음 쓰러뜨린 엘리트 수 + 핵(문지기마다 `CORE_CAP`까지) + 주운 종소리 조각 —
    /// 셈이라 옛 기록도 가진다(옛 나무 화폐 "마디" = 핵 + 조각이 그대로 점수가 된다).
    pub fn skill_points(&self) -> u32 {
        use crate::progression::{shards, CORE_CAP};
        crate::skills::points(
            self.level.total(),
            self.elites.len() as u32,
            self.cores.min(CORE_CAP)
                + self.bell_cores.min(CORE_CAP)
                + self.moss_cores.min(CORE_CAP)
                + self.overseer_cores.min(CORE_CAP)
                + self.rope_cores.min(CORE_CAP)
                + self.grasp_cores.min(CORE_CAP)
                + self.knot_cores.min(CORE_CAP)
                + self.well_cores.min(CORE_CAP)
                + self.hold_cores.min(CORE_CAP),
            shards(&self.finds),
        ) + self.gift
            + self.ult_gift
            + crate::journey::points(&self.journey)
    }

    /// 레벨의 깊은 단이 열렸나(0404): 여섯째 문지기를 이긴 적이 있다. 기록 키를 새로 만들지 않는다 — 핵이 그 기록이다.
    pub fn deep(&self) -> bool {
        self.grasp_cores > 0
    }

    /// 이 무기를 가졌나(0117 → 0220): 맨손은 늘, 그 밖은 얻은 것만 — 검도 깨어난 자리 곁에서 줍는다.
    /// 지금 낀 바탕들(가방이 자리를 맞출 때 읽는다).
    pub fn worn_bases(&self) -> crate::items::Worn {
        crate::items::Worn {
            main: self.weapon,
            sub: self.sub,
            shield: self.shield,
            charms: self.worn,
            garb: self.garb,
        }
    }

    /// 가방을 가진 것·낀 것에 맞춘다(0223 V4b — 읽은 뒤·얻은 뒤·쓰기 전에): 가진 바탕마다 아이템이 하나는 있고, 낀 자리는 낀 바탕의
    /// 아이템을 가리킨다.
    pub fn settle_items(&mut self) {
        use crate::items::Base;
        let mut owned: Vec<Base> = self.weapons.iter().map(|w| Base::Weapon(*w)).collect();
        owned.extend(self.shields.iter().map(|s| Base::Shield(*s)));
        owned.extend(self.owned.iter().map(|c| Base::Charm(*c)));
        owned.extend(self.garbs.iter().map(|g| Base::Garb(*g)));
        let worn = self.worn_bases();
        self.bag.settle(&owned, &worn);
        // 같은 무기 둘(0290)은 그 바탕의 아이템이 둘일 때만 — 보조무기 칸이 가리킬 다른 아이템이 없으면 칸을 비운다(맨손은 아이템이
        // 아니라 늘 된다). 보조무기 칸에는 하나만(0224): 무기가 서면 방패는 내린다.
        if self.sub.is_some()
            && self.sub == self.weapon
            && self.sub != Some(crate::weapons::Id::Fists)
            && self.bag.gear.sub.is_none()
        {
            self.sub = None;
        }
        if self.sub.is_some() && self.shield.is_some() {
            self.shield = None;
            self.bag.gear.shield = None;
        }
        // 양손 주무기와는 방패를 들지 않는다(0297 — 옛 기록의 양손 + 방패도 읽을 때 방패를 가방으로, 키의 뜻은 그대로).
        let main = self
            .weapon
            .filter(|&w| self.owns_weapon(w))
            .unwrap_or(crate::weapons::Id::Fists);
        self.drop_shield_unless(main);
    }

    /// 주무기 `main`이 방패와 들지 못하면(0297 — 사장 "양손무기는, 방패와 같이 장착 조차 할수없어야지") 든 방패를 내린다 — 방패
    /// 아이템은 가방에 그대로 남고 칸만 빈다. 내린 방패(알림 한 줄의 이름) — 규칙은 `weapons::Id::takes_shield` 한 곳.
    pub fn drop_shield_unless(&mut self, main: crate::weapons::Id) -> Option<crate::shield::Id> {
        let s = self.shield.filter(|_| !main.takes_shield())?;
        self.shield = None;
        self.bag.gear.shield = None;
        Some(s)
    }

    /// 보조무기 슬롯이 비었나(0276 빈 손의 결 — `App::arm_world`가 월드에): 보조무기도 방패도 없다.
    pub fn open_hand(&self) -> bool {
        self.sub.is_none() && self.shield.is_none()
    }

    /// 그 바탕의 마지막 하나를 팔거나 내려놓았다(0266): 가진 바탕에서 빼고(안 빼면 `settle_items`가 보통 것을 다시 만든다), 낀 자리가
    /// 가리켰으면 비우고, 도감은 한 번 가졌던 것으로 기억한다(`codex_had`). 가방에 같은 바탕이 남았으면 아무 일도 없다.
    pub fn part_with(&mut self, base: crate::items::Base) {
        use crate::items::Base;
        if self.bag.of(base).next().is_some() {
            return;
        }
        let had = match base {
            Base::Weapon(w) => {
                self.weapons.retain(|x| *x != w);
                if self.weapon == Some(w) {
                    self.weapon = None;
                }
                if self.sub == Some(w) {
                    self.sub = None;
                }
                crate::codex::paid_key("weapon", w.key())
            }
            Base::Shield(s) => {
                self.shields.retain(|x| *x != s);
                if self.shield == Some(s) {
                    self.shield = None;
                }
                crate::codex::paid_key("shield", s.key())
            }
            Base::Charm(c) => {
                self.owned.retain(|x| *x != c);
                for w in &mut self.worn {
                    if *w == Some(c) {
                        *w = None;
                    }
                }
                crate::codex::paid_key("charm", crate::charms::def(c).key)
            }
            Base::Garb(g) => {
                self.garbs.retain(|x| *x != g);
                if self.garb == Some(g) {
                    self.garb = None;
                }
                crate::codex::paid_key("garb", crate::garb::def(g).key)
            }
        };
        if !self.codex_had.contains(&had) {
            self.codex_had.push(had);
            self.codex_had.sort();
        }
    }

    pub fn owns_weapon(&self, w: crate::weapons::Id) -> bool {
        w == crate::weapons::Id::Fists || self.weapons.contains(&w)
    }

    /// 가진 무기(표 순서, 맨손 포함).
    pub fn owned_weapons(&self) -> Vec<crate::weapons::Id> {
        crate::weapons::IDS
            .into_iter()
            .filter(|&w| self.owns_weapon(w))
            .collect()
    }

    /// 패시브 칸(0161): 새 키는 연 자리들, 옛 키는 앞에서부터 이어 연 수(키 이름은 그대로 — 옛 판이 읽어도 터지지 않는다).
    /// 맺음·다리 칸·결·숫자 칸의 고르기(0214·0215·0223).
    fn write_tree(&self, r: &mut Record) {
        for b in 0..3 {
            let cells = self.board.cells;
            r.set(key::TREE_COUNTS[b], cells.prefix(b));
            let open: Vec<String> = (0..crate::progression::DEPTH)
                .filter(|d| cells.mask(b) & (1 << d) != 0)
                .map(|d| (d + 1).to_string())
                .collect();
            if open.is_empty() {
                r.remove(key::TREE_CELLS[b]);
            } else {
                r.set(key::TREE_CELLS[b], open.join(","));
            }
        }
        match self.board.cells.key {
            Some(k) => r.set(key::TREE_KEY, k.key()),
            None => r.remove(key::TREE_KEY),
        }
        // 다리 칸·숫자 칸의 고르기(0215).
        let links: Vec<&str> = crate::progression::LINKS
            .into_iter()
            .filter(|&l| self.board.cells.linked(l))
            .map(|l| l.key())
            .collect();
        if links.is_empty() {
            r.remove(key::TREE_LINKS);
        } else {
            r.set(key::TREE_LINKS, links.join(","));
        }
        let veins: Vec<&str> = crate::progression::VEINS
            .into_iter()
            .filter(|&v| self.board.cells.veined(v))
            .map(|v| v.key())
            .collect();
        if veins.is_empty() {
            r.remove(key::TREE_VEINS);
        } else {
            r.set(key::TREE_VEINS, veins.join(","));
        }
        let vein_picks: Vec<&str> = crate::progression::VEINS
            .into_iter()
            .filter(|&v| self.board.cells.vein_picked_b(v))
            .map(|v| v.key())
            .collect();
        if vein_picks.is_empty() {
            r.remove(key::TREE_VEIN_PICKS);
        } else {
            r.set(key::TREE_VEIN_PICKS, vein_picks.join(","));
        }
        for (&picks, k) in self.board.cells.picks.iter().zip(key::TREE_PICKS) {
            let on: Vec<String> = (0..crate::progression::DEPTH)
                .filter(|d| picks & (1 << d) != 0)
                .map(|d| (d + 1).to_string())
                .collect();
            if on.is_empty() {
                r.remove(k);
            } else {
                r.set(k, on.join(","));
            }
        }
    }

    /// 든 것: 주무기·부무기·방패·끼운 스킬(주·부무기 칸), 가방·바닥(0223·0226).
    fn write_hands(&self, r: &mut Record) {
        match self.weapon {
            Some(w) => r.set(key::WEAPON, w.key()),
            None => r.remove(key::WEAPON),
        }
        match self.sub {
            Some(w) => r.set(key::SUB, w.key()),
            None => r.remove(key::SUB),
        }
        match r.list_keeping_unknown(key::SHIELDS, self.shields.iter().map(|s| s.key()), |k| {
            crate::shield::Id::by_key(k).is_some()
        }) {
            None => r.remove(key::SHIELDS),
            Some(v) => r.set(key::SHIELDS, v),
        }
        match self.shield {
            Some(id) => r.set(key::SHIELD_WORN, id.key()),
            None => r.remove(key::SHIELD_WORN),
        }
        // 처음의 둘이면 쓰지 않는다(기록이 없는 슬롯이 "기록 있음"이 되지 않게).
        if self.skills.0 == crate::skills::START {
            r.remove(key::SKILL1);
            r.remove(key::SKILL2);
        } else {
            r.set(key::SKILL1, self.skills.0[0].key());
            r.set(key::SKILL2, self.skills.0[1].key());
        }
        self.bag.write(r);
        self.ground.write(r);
        crate::merchant::write(&self.stock, r);
        if self.sub_skills.0 == crate::skills::START {
            r.remove(key::SKILL_SUB1);
            r.remove(key::SKILL_SUB2);
        } else {
            r.set(key::SKILL_SUB1, self.sub_skills.0[0].key());
            r.set(key::SKILL_SUB2, self.sub_skills.0[1].key());
        }
    }

    /// 기술 판(0158): 처음 그대로인 칸은 쓰지 않는다(빈 슬롯이 "기록 있음"이 되지 않게, 옛 판으로 읽어도 그대로).
    fn write_board(&self, r: &mut Record) {
        use crate::skills::{Entry, Ult, IDS, PICK_RANK, ULTS};
        for (i, id) in IDS.into_iter().enumerate() {
            let (rk, pk) = (
                format!("{}{}", key::SKILL_RANK, id.key()),
                format!("{}{}", key::SKILL_PICK, id.key()),
            );
            if self.board.rank[i] == Entry::Skill(id).free() {
                r.remove(&rk);
            } else {
                r.set(&rk, self.board.rank[i]);
            }
            if self.board.rank[i] >= PICK_RANK {
                r.set(&pk, self.board.pick[i].key());
            } else {
                r.remove(&pk);
            }
        }
        for (i, u) in ULTS.into_iter().enumerate() {
            let uk = format!("{}{}", key::ULT_RANK, u.key());
            if self.board.ult[i] == Entry::Ult(u).free() {
                r.remove(&uk);
            } else {
                r.set(&uk, self.board.ult[i]);
            }
        }
        if self.ult == Ult::Upend {
            r.remove(key::ULT_WORN);
        } else {
            r.set(key::ULT_WORN, self.ult.key());
        }
    }

    /// 기술 판의 사본(`key::BOARD_KEPT`): 옛 판이 읽으면 줄어들 판에만 적는다.
    fn write_kept_board(&self, r: &mut Record) {
        let deep: u32 = crate::progression::LINES
            .iter()
            .map(|&l| {
                self.level
                    .rank(l)
                    .saturating_sub(crate::progression::OPEN_RANK) as u32
            })
            .sum();
        if before_deep(self.board).sane(self.skill_points() - deep) == self.board {
            r.remove(key::BOARD_KEPT);
            return;
        }
        let mut only = Record::default();
        self.write_tree(&mut only);
        self.write_board(&mut only);
        r.set(
            key::BOARD_KEPT,
            only.to_text().trim_end().replace('\n', ";"),
        );
    }

    pub fn to_record(&self) -> Record {
        let mut r = self.base.clone();
        r.set(key::VERSION, 1);
        r.set(key::EMBERS, self.embers);
        r.set(key::CLEARS, self.clears);
        let owned = crate::charms::encode_owned(&self.owned);
        let owned = r
            .list_keeping_unknown(
                key::CHARMS_OWNED,
                owned.split(',').filter(|k| !k.is_empty()),
                |k| crate::charms::by_key(k).is_some(),
            )
            .unwrap_or_default();
        r.set(key::CHARMS_OWNED, owned);
        r.set(key::CHARMS_WORN, crate::charms::encode_worn(&self.worn));
        let chests: Vec<String> = self.chests.iter().map(|c| c.to_string()).collect();
        r.set(key::CHESTS, chests.join(","));
        r.set(key::GROW_HP, self.growth.hp);
        r.set(key::GROW_FLASK, self.growth.flask);
        r.set(key::GROW_HEAL, self.growth.heal);
        r.set(key::SHOP_OIL, self.growth.oil as u8);
        r.set(key::PLAY, self.play);
        r.set(key::LV_LIFE, self.level.life);
        r.set(key::LV_STAMINA, self.level.stamina);
        r.set(key::LV_MIGHT, self.level.might);
        let deep = crate::progression::LINES
            .map(|l| {
                let over = self
                    .level
                    .rank(l)
                    .saturating_sub(crate::progression::OPEN_RANK);
                over.to_string()
            })
            .join(",");
        if deep == "0,0,0" {
            r.remove(key::LV_DEEP);
        } else {
            r.set(key::LV_DEEP, deep);
        }
        r.set(key::FINDS, self.finds.join(","));
        r.set(key::ELITES, self.elites.join(","));
        r.set(key::FIELDS, self.fields.join(","));
        r.set(key::MEMORIES, self.memories.join(","));
        r.set(key::RUNS, self.runs);
        r.set(
            key::RESIDENTS_SEEN,
            self.residents_seen
                .iter()
                .map(|(id, n)| format!("{id}:{n}"))
                .collect::<Vec<_>>()
                .join(","),
        );
        r.set(key::RESIDENTS_CHANGED, self.residents_changed.join(","));
        r.set(key::CODEX, self.codex.join(","));
        r.set(key::READ, self.read.join(","));
        r.set(key::JOURNEY, self.journey.join(","));
        r.set(key::CODEX_PAID, self.codex_paid.join(","));
        r.set(key::CODEX_HAD, self.codex_had.join(","));
        r.set(key::GATES, self.gates.join(","));
        r.set(key::CORE_WARDEN, self.cores);
        r.set(key::CORE_BELL, self.bell_cores);
        r.set(key::CORE_MOSS, self.moss_cores);
        r.set(key::CORE_OVERSEER, self.overseer_cores);
        r.set(key::CORE_ROPE, self.rope_cores);
        r.set(key::CORE_GRASP, self.grasp_cores);
        r.set(key::CORE_KNOT, self.knot_cores);
        r.set(key::CORE_WELL, self.well_cores);
        r.set(key::CORE_HOLD, self.hold_cores);
        r.set(key::MIGRATED_V04, 1);
        r.set(key::MIGRATED_V06, 1);
        r.set(key::MIGRATED_ULT, 1);
        r.set(key::MIGRATED_SWORD, 1);
        if self.ult_gift > 0 {
            r.set(key::ULT_GIFT, self.ult_gift);
        } else {
            r.remove(key::ULT_GIFT);
        }
        r.set(key::TUTORIAL, self.tutorial);
        r.set(key::TIPS, self.tips);
        r.set(key::WOKE, self.woke as u32);
        r.set(key::HEARTH_LIT, self.lit as u32);
        r.set(key::PROLOGUE, self.prologue as u32);
        // 끝을 본 기록에만 줄이 선다(보지 않은 기록의 글은 예전 그대로).
        if self.ended {
            r.set(key::ENDED, 1);
        } else {
            r.remove(key::ENDED);
        }
        if self.gift > 0 {
            r.set(key::SKILL_GIFT, self.gift);
        } else {
            r.remove(key::SKILL_GIFT);
        }
        self.write_tree(&mut r);
        self.write_hands(&mut r);
        self.write_board(&mut r);
        self.write_kept_board(&mut r);
        match self.garb {
            Some(id) => r.set(key::GARB_WORN, crate::garb::def(id).key),
            None => r.remove(key::GARB_WORN),
        }
        match r.list_keeping_unknown(
            key::GARBS,
            self.garbs.iter().map(|&g| crate::garb::def(g).key),
            |k| crate::garb::by_key(k).is_some(),
        ) {
            None => r.remove(key::GARBS),
            Some(v) => r.set(key::GARBS, v),
        }
        // 0308: 벼린 단은 걷었다 — 읽을 때 잔불로 돌려준 옛 키를 지운다.
        for w in crate::weapons::IDS {
            r.remove(&format!("{}{}", key::FORGE, w.key()));
        }
        let weapons = r
            .list_keeping_unknown(key::WEAPONS, self.weapons.iter().map(|w| w.key()), |k| {
                crate::weapons::Id::by_key(k).is_some()
            })
            .unwrap_or_default();
        r.set(key::WEAPONS, weapons);
        match self.run {
            Some(at) => {
                r.set(key::RUN_REST, at.rest);
                r.set(key::RUN_GATE, at.gate_open as u8);
                r.set(key::RUN_STAGE, at.stage);
                r.set(key::RUN_DOWN, at.down);
                r.set(key::RUN_FIELDS, at.fields);
                r.set(key::RUN_HOARDS, at.hoards);
                r.set(key::RUN_SKIPPED, at.skipped);
            }
            None => {
                r.remove(key::RUN_REST);
                r.remove(key::RUN_GATE);
                r.remove(key::RUN_STAGE);
                r.remove(key::RUN_DOWN);
                r.remove(key::RUN_FIELDS);
                r.remove(key::RUN_HOARDS);
                r.remove(key::RUN_SKIPPED);
            }
        }
        r
    }

    /// 이어할 것이 있나(타이틀 "이어하기"): 판 밖의 것이 하나라도 쌓였거나 판 안의 자리가 있으면.
    pub fn has_any(&self) -> bool {
        self.run.is_some()
            || self.play > 0
            || self.embers > 0
            || self.clears > 0
            || !self.owned.is_empty()
            || self.growth != crate::growth::Growth::default()
            || self.level != crate::progression::Level::default()
            || !self.finds.is_empty()
            || self.cores > 0
            || self.bell_cores > 0
            || self.moss_cores > 0
            || self.overseer_cores > 0
            || self.rope_cores > 0
            || self.grasp_cores > 0
            || self.knot_cores > 0
            || self.well_cores > 0
            || self.hold_cores > 0
            || self.board.cells.count() > 0
    }

    /// 장비(장신구·덧옷)를 뺀 능력치(성장만) — 시험이 덧옷의 몫을 가를 때(0176). 장비 창은 0261부터 지금의 수치를 다 보인다.
    #[cfg(test)]
    pub fn stats_without_charms(&self) -> crate::stats::Stats {
        crate::stats::Stats::compute(&[
            self.growth.mods(),
            self.level.mods(),
            crate::progression::find_mods(&self.finds),
        ])
    }

    /// 지금 먹는 보조특성(0272 1b): 보조무기 슬롯에 멘 무기의 종류의 것. 방패를 들었거나(슬롯에 하나만 — 0224) 슬롯이 비었으면 없다.
    pub fn sub_trait(&self) -> Option<crate::weapons::SubTrait> {
        self.sub
            .filter(|_| self.shield.is_none())
            .and_then(|w| w.sub_trait())
    }

    /// 낀 장신구 + 성장(핵 고르기·레벨)으로 합친 능력치.
    pub fn stats(&self) -> crate::stats::Stats {
        let mut mods = crate::charms::mods(&self.worn);
        mods.push(crate::garb::mods(self.garb));
        // 낀 아이템의 옵션(0223 V4b — 무기는 든 것만).
        mods.extend(self.bag.mods(&self.worn_bases()));
        // 보조특성(0272 1b): 보조무기 슬롯에 멘 종류의 한 가지 — 손에 든 무기의 것은 아니다(바꿔 들면 맞바뀐다).
        // 슬롯에 방패가 있으면 무기는 없다(0224 — 방패의 몫은 막기).
        mods.extend(self.sub_trait().map(|s| s.mods));
        mods.push(self.growth.mods());
        mods.push(self.level.mods());
        mods.push(crate::progression::find_mods(&self.finds));
        crate::stats::Stats::compute(&mods)
    }
}

/// v0.4.0 옮기기(0105, 0096 L5 "잃은 것 없이"): 핵 고르기로 얻은 것을 새 자리로 — 한 번만(깃발 `migrated.v04`).
/// - 체력 +n → 생명 n단(5단을 넘는 몫은 `growth.hp`에 남아 그대로 보정).
/// - 등잔 +n → 성소의 숨은 등잔을 주운 것으로(하나), 남는 몫은 `growth.flask`에.
/// - 한 모금 +n → 성소의 숨은 한 모금을 주운 것으로(둘까지), 남는 몫은 `growth.heal`에.
/// - 이긴 횟수 → 문지기 핵 점수(`CORE_CAP`까지).
pub fn migrate_v04(p: &mut Progress) {
    use crate::stage::{find_id, Find};
    let prefix = crate::stage::sanctuary::DEF.find_prefix;
    let room = crate::progression::OPEN_RANK.saturating_sub(p.level.life);
    let moved = p.growth.hp.min(room);
    p.level.life += moved;
    p.growth.hp -= moved;
    let mut take = |kind: Find, have: &mut u8, slots: usize| {
        for n in 0..slots {
            let id = find_id(prefix, kind, n);
            if *have > 0 && !p.finds.contains(&id) {
                p.finds.push(id);
                *have -= 1;
            }
        }
    };
    let (mut flask, mut heal) = (p.growth.flask, p.growth.heal);
    take(Find::Lamp, &mut flask, 1);
    take(Find::Sip, &mut heal, 2);
    p.growth.flask = flask;
    p.growth.heal = heal;
    p.finds.sort();
    p.cores = p.cores.max(p.clears.min(crate::progression::CORE_CAP));
}

/// 기록 슬롯 수(0066, KB `roguelite-save-slots-and-continue`, nail 0078).
pub const SLOTS: usize = 3;
/// 저장 칸: 0..SLOTS = 슬롯 기록, `LAST` = 마지막으로 쓴 슬롯 번호.
const LAST: u32 = SLOTS as u32;

#[cfg(target_arch = "wasm32")]
mod store {
    extern "C" {
        fn knell_rec_len(cell: u32) -> u32;
        fn knell_rec_read(cell: u32, ptr: *mut u8, len: u32);
        fn knell_rec_write(cell: u32, ptr: *const u8, len: u32) -> u32;
    }

    pub fn load(cell: u32) -> String {
        // SAFETY: 칸의 길이를 돌려주는 JS 함수, 그다음 그 길이만큼 이 버퍼에 바이트를 쓰는 JS 함수(web/index.html).
        let n = unsafe { knell_rec_len(cell) } as usize;
        let mut buf = vec![0u8; n];
        if n > 0 {
            unsafe { knell_rec_read(cell, buf.as_mut_ptr(), n as u32) };
        }
        // 깨진 바이트는 그 줄만(0365 — 아래 `store::load`와 같다).
        String::from_utf8_lossy(&buf).into_owned()
    }

    pub fn save(cell: u32, text: &str) -> bool {
        // SAFETY: 이 바이트를 읽기만 하는 JS 함수(web/index.html). 길이 0이면 지운다.
        unsafe { knell_rec_write(cell, text.as_ptr(), text.len() as u32) == 1 }
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod store {
    use std::path::PathBuf;

    /// 슬롯 1 = 옛 한 칸 `save0.txt` 그대로(옮기는 코드 없음), 마지막 슬롯 = `slot.txt`.
    fn path(cell: u32) -> Option<PathBuf> {
        let name = if cell == super::LAST {
            "slot.txt".to_string()
        } else {
            format!("save{cell}.txt")
        };
        crate::prefs::data_dir().map(|d| d.join(name))
    }

    pub fn load(cell: u32) -> String {
        // 바이트가 깨진 기록(디스크 · 플래시 오류, 다른 편집기)도 읽는다 — 깨진 글자는 그 줄만 못 알아보고, 나머지 줄은 그대로(0365 —
        // `read_to_string`은 UTF-8이 아니면 통째로 실패해 슬롯이 빈칸으로 보였고, 슬롯 창의 "시작"이 묻지 않고 덮어썼다).
        path(cell)
            .and_then(|p| std::fs::read(p).ok())
            .map(|b| String::from_utf8_lossy(&b).into_owned())
            .unwrap_or_default()
    }

    pub fn save(cell: u32, text: &str) -> bool {
        let Some(p) = path(cell) else { return false };
        if text.is_empty() {
            return std::fs::remove_file(&p).is_ok() || !p.exists();
        }
        let result = (|| {
            if let Some(d) = p.parent() {
                std::fs::create_dir_all(d)?;
            }
            let tmp = p.with_extension("tmp");
            std::fs::write(&tmp, text)?;
            std::fs::rename(&tmp, &p)
        })();
        result.is_ok()
    }
}

pub fn load(slot: usize) -> Progress {
    Progress::from_record(Record::parse(&store::load(slot as u32)))
}

/// 쓴다(실패하면 거짓 — 사생활 보호 모드·디스크 등).
pub fn save(slot: usize, p: &Progress) -> bool {
    store::save(slot as u32, &p.to_record().to_text())
}

/// 슬롯의 기록을 지운다(슬롯 창 "지우기"·"덮어쓰기").
pub fn wipe(slot: usize) -> bool {
    store::save(slot as u32, "")
}

/// 마지막으로 쓴 슬롯(없거나 깨졌으면 0 = 슬롯 1 — 옛 한 칸 기록이 있는 곳).
pub fn last_slot() -> usize {
    parse_slot(&store::load(LAST))
}

pub fn set_last_slot(slot: usize) -> bool {
    store::save(LAST, &slot.to_string())
}

fn parse_slot(text: &str) -> usize {
    text.trim()
        .parse::<usize>()
        .ok()
        .filter(|&s| s < SLOTS)
        .unwrap_or(0)
}

/// 슬롯 창 한 줄의 요약(기록에서 바로 계산되는 것, KB).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Summary {
    /// 마지막으로 쉰 쉼터의 지역(`stage::STAGES`의 번호 — `run.stage`). 판을 끝냈거나 아직 쉰 적이 없으면 없음.
    /// 옛 "장" 칸(늘 1)과 늘 성소이던 지역 이름을 이것으로 바꿨다(사장 2026-12-05).
    pub stage: Option<usize>,
    /// 쌓인 플레이 시간(초).
    pub play: u32,
}

impl Progress {
    /// 쓸 때인가(0365): 플레이 시간 밖의 것이 쓴 것(`saved`)과 다르면 늘, 플레이 시간만 늘었으면 `play_every`초가 쌓였을 때만
    /// (0초 = 1초라도 늘었으면 — 0374, 같으면 쓰지 않는다).
    pub fn needs_write(&mut self, saved: &Progress, play_every: u32) -> bool {
        let play = self.play;
        self.play = saved.play;
        let changed = *self != *saved;
        self.play = play;
        changed || play >= saved.play.saturating_add(play_every.max(1)) || play < saved.play
    }

    /// 기록이 있는 슬롯이면 요약(장·지역·시간, 사장 2026-11-07 — 그 밖은 뺌), 비었으면 없음.
    pub fn summary(&self) -> Option<Summary> {
        self.has_any().then_some(Summary {
            stage: self.run.as_ref().map(|r| r.stage),
            play: self.play,
        })
    }
}

/// 플레이 시간을 (시간, 분)으로(초는 뺀다 — 슬롯 줄은 대강이면 된다). 글은 앱이 단위를 붙여 쓴다 — "h:mm"은 시계 시각으로
/// 읽혔다(사장 2026-12-05 "시간은 아닌것 같은데 시간 포맷으로 보이네").
pub fn play_hm(secs: u32) -> (u32, u32) {
    (secs / 3600, secs / 60 % 60)
}

/// 슬롯 셋의 요약(타이틀 "이어하기"가 보이나, 슬롯 창의 줄).
pub fn summaries() -> [Option<Summary>; SLOTS] {
    std::array::from_fn(|i| load(i).summary())
}

/// 패시브 칸(0161): 갈래마다 `tree.cells.*`(연 자리들)가 있으면 그것, 없으면 옛 꼴(연 수 N = 앞에서부터 N칸).
fn read_tree(r: &Record) -> crate::progression::Tree {
    use crate::progression::{Tree, DEPTH, LEGACY_DEPTH};
    let mut t = Tree::default();
    let keys = key::TREE_CELLS.iter().zip(key::TREE_COUNTS);
    for (cell, (cells_key, count_key)) in t.cells.iter_mut().zip(keys) {
        *cell = match r.get(cells_key) {
            Some(list) => list
                .split(',')
                .filter_map(|c| c.trim().parse::<u8>().ok())
                .filter(|d| (1..=DEPTH).contains(d))
                .fold(0, |m, d| m | 1 << (d - 1)),
            None => {
                // 옛 꼴의 수는 그때의 칸 수(다섯)까지 — 0214의 넷째 줄 칸은 옛 수로 열리지 않는다.
                let n = r.num(count_key).unwrap_or(0).min(LEGACY_DEPTH as u32) as u8;
                Tree::from_counts([n, 0, 0]).cells[0]
            }
        };
    }
    t.key = r
        .get(key::TREE_KEY)
        .and_then(crate::progression::Key::by_key);
    t.links = r
        .get(key::TREE_LINKS)
        .unwrap_or("")
        .split(',')
        .filter_map(|k| crate::progression::Link::by_key(k.trim()))
        .fold(0, |m, l| m | 1 << l.index());
    t.veins = r
        .get(key::TREE_VEINS)
        .unwrap_or("")
        .split(',')
        .filter_map(|k| crate::progression::Vein::by_key(k.trim()))
        .fold(0, |m, v| m | 1 << v.index());
    t.vein_picks = r
        .get(key::TREE_VEIN_PICKS)
        .unwrap_or("")
        .split(',')
        .filter_map(|k| crate::progression::Vein::by_key(k.trim()))
        .fold(0, |m, v| m | 1 << v.index());
    for (pick, k) in t.picks.iter_mut().zip(key::TREE_PICKS) {
        *pick = r
            .get(k)
            .unwrap_or("")
            .split(',')
            .filter_map(|c| c.trim().parse::<u8>().ok())
            .filter(|d| (1..=DEPTH).contains(d))
            .fold(0, |m, d| m | 1 << (d - 1));
    }
    t.sane()
}

/// 쉼표 목록(정렬 · 겹치지 않게 — 같은 기록이면 같은 글).
fn read_list(r: &Record, k: &str) -> Vec<String> {
    let mut v: Vec<String> = r
        .get(k)
        .unwrap_or("")
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect();
    v.sort();
    v.dedup();
    v
}

/// 기술 판(0158): 키가 없으면 처음 그대로. 범위·점수는 `Progress::from_record`가 바로잡는다(`Board::sane`).
fn read_board(
    r: &Record,
    cells: crate::progression::Tree,
    before_v06: bool,
    before_ult: bool,
) -> crate::skills::Board {
    use crate::skills::{Board, Pick, IDS, ULTS};
    let mut b = Board::default();
    let small = |k: String| r.num(&k).map(|n| n.min(u8::MAX as u32) as u8);
    for (i, id) in IDS.into_iter().enumerate() {
        if let Some(n) = small(format!("{}{}", key::SKILL_RANK, id.key())) {
            b.rank[i] = n;
        }
        b.pick[i] = r
            .get(&format!("{}{}", key::SKILL_PICK, id.key()))
            .and_then(Pick::by_key)
            .unwrap_or_default();
    }
    for (i, u) in ULTS.into_iter().enumerate() {
        if let Some(n) = small(format!("{}{}", key::ULT_RANK, u.key())) {
            b.ult[i] = n;
        }
    }
    b.cells = cells;
    if before_v06 {
        b = b.with_starters();
    }
    if before_ult {
        b = b.with_upend();
    }
    b
}

/// 깊은 패시브를 모르는 옛 판이 읽는 판: 맨 아래 칸이 빠진다.
fn before_deep(mut b: crate::skills::Board) -> crate::skills::Board {
    let known = (1u8 << (crate::progression::DEPTH - 1)) - 1;
    for c in b.cells.cells.iter_mut().chain(b.cells.picks.iter_mut()) {
        *c &= known;
    }
    b
}

/// 사본(`key::BOARD_KEPT`)을 되찾을까: 읽은 판이 옛 판이 사본을 줄여 놓은 바로 그 꼴(깊은 칸만 빠짐 · 스킬까지 비움 · 다 비움)일
/// 때만. 옛 판에서 다시 찍은 판은 그대로 둔다. 점수를 넘는 사본은 뒤의 `Board::sane`이 바로잡는다.
fn kept_board(r: &Record, read: crate::skills::Board) -> crate::skills::Board {
    use crate::skills::Board;
    let Some(text) = r.get(key::BOARD_KEPT) else {
        return read;
    };
    let only = Record::parse(&text.replace(';', "\n"));
    let kept = read_board(&only, read_tree(&only), false, false);
    let old = before_deep(kept);
    let cells = Board {
        cells: old.cells,
        ..Board::default()
    };
    let shrunk = [old, cells, Board::default()].map(|b| b.sane(u32::MAX));
    if shrunk.contains(&read) {
        kept
    } else {
        read
    }
}

/// 방패(0223): 가진 것의 키 목록(모르는 키는 건너뛴다 — 한 번씩만).
/// 가진 덧옷(0291): 키 `garbs`가 있으면 그것(표 순서), 없으면(0291 전의 기록 · 다 거둔 기록) 주운 숨은 물건에서 — 거둬 내놓은 것
/// (도감의 "가졌던 것" `garb.<키>`)은 빼고. 0291 전에는 덧옷을 거둘 수 없었으니 옛 기록은 주운 것이 그대로 가진 것이다.
fn read_garbs(r: &Record, finds: &[String], had: &[String]) -> Vec<crate::garb::Id> {
    match r.get(key::GARBS) {
        Some(list) => crate::garb::TABLE
            .iter()
            .filter(|d| list.split(',').any(|k| k.trim() == d.key))
            .map(|d| d.id)
            .collect(),
        None => crate::garb::owned(finds)
            .into_iter()
            .filter(|&g| !had.contains(&crate::codex::paid_key("garb", crate::garb::def(g).key)))
            .collect(),
    }
}

fn read_shields(r: &Record) -> Vec<crate::shield::Id> {
    let mut shields: Vec<crate::shield::Id> = Vec::new();
    for id in r
        .get(key::SHIELDS)
        .unwrap_or("")
        .split(',')
        .filter_map(|k| crate::shield::Id::by_key(k.trim()))
    {
        if !shields.contains(&id) {
            shields.push(id);
        }
    }
    shields
}

/// 0단에서 1 · 2 · 3단까지 벼리는 데 쓴 잔불(0180의 값 60 · 100 · 140을 쌓은 것 — 0308에서 벼리기를 걷으며 돌려준다).
const FORGE_EMBERS: [u32; 4] = [0, 60, 160, 300];

/// 옛 기록의 벼린 단(`forge.<무기 키>`)에 쓴 잔불의 합(0308 — 돌려준다). 숫돌은 돌려주지 않는다 — 주운 숫돌은 이제 그대로 기술
/// 점수다(`progression::shards`).
fn forge_refund(r: &Record) -> u32 {
    crate::weapons::IDS
        .iter()
        .filter_map(|w| r.num(&format!("{}{}", key::FORGE, w.key())))
        .map(|n| FORGE_EMBERS[(n as usize).min(3)])
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_record_round_trips_keeps_unknown_keys_and_skips_broken_lines() {
        let text =
            "embers=12\nfuture.key=hello = world\n\nbroken line\n=nokey\n# comment\nclears=x\n";
        let r = Record::parse(text);
        assert_eq!(r.num("embers"), Some(12));
        assert_eq!(r.get("future.key"), Some("hello = world"));
        assert_eq!(r.num("clears"), None, "not a number");
        let again = Record::parse(&r.to_text());
        assert_eq!(again, r);
        // 게임이 쓰는 칸을 바꿔 써도 모르는 키는 남는다.
        let mut p = Progress::from_record(r);
        p.embers = 30;
        let out = p.to_record();
        assert_eq!(out.get("future.key"), Some("hello = world"));
        assert_eq!(out.num(key::EMBERS), Some(30));
        assert_eq!(out.num(key::VERSION), Some(1));
    }

    /// 0112: 처음 쓰러뜨린 엘리트는 기록에 남는다(키 `elites`, 겹치지 않게).
    /// 0130: 도감 기록은 정렬된 이름 목록으로 돌아온다(빈 기록 = 없음).
    #[test]
    fn the_codex_round_trips() {
        let p = Progress {
            codex: vec!["husk".into(), "husk.docile".into(), "warden.roused".into()],
            ..Progress::default()
        };
        let back = Progress::from_record(Record::parse(&p.to_record().to_text()));
        assert_eq!(back.codex, p.codex);
        assert!(Progress::from_record(Record::parse("v=1\n"))
            .codex
            .is_empty());
    }

    /// 0125: 깨진 종지기 핵은 따로 센다(셋까지) — 기술 점수는 두 문지기 핵을 더한다(0161). 키가 없는 옛 기록은 0.
    #[test]
    fn bellkeeper_cores_are_kept_apart_and_add_to_skill_points() {
        let p = Progress {
            cores: 2,
            bell_cores: 9,
            ..Progress::default()
        };
        let back = Progress::from_record(Record::parse(&p.to_record().to_text()));
        assert_eq!(back.cores, 2);
        assert_eq!(back.bell_cores, crate::progression::CORE_CAP, "capped");
        assert_eq!(back.skill_points(), 2 + crate::progression::CORE_CAP);
        assert!(back.has_any());
        let old = Progress::from_record(Record::parse("v=1\ncore.warden=1\n"));
        assert_eq!((old.cores, old.bell_cores), (1, 0));
    }

    /// 0117: 무기는 얻어서 쓴다 — 새 기록은 맨손·검만, 얻은 무기는 기록에 남고, 키가 없는 옛 기록(판을 한 번이라도 한)은 다 가진 채로.
    #[test]
    fn weapons_are_earned_and_old_records_keep_them_all() {
        use crate::weapons::Id;
        let fresh = Progress::default();
        assert_eq!(
            fresh.owned_weapons(),
            vec![Id::Fists],
            "0220: a new run starts bare-handed"
        );
        // 빈 목록도 키로 남아 다시 읽어도 옮기기가 돌지 않는다.
        let mut p = Progress {
            play: 3,
            ..Progress::default()
        };
        let back = Progress::from_record(Record::parse(&p.to_record().to_text()));
        assert!(!back.owns_weapon(Id::Hammer), "{:?}", back.weapons);
        p.weapons.push(Id::Hammer);
        let back = Progress::from_record(Record::parse(&p.to_record().to_text()));
        assert!(back.owns_weapon(Id::Hammer));
        assert!(!back.owns_weapon(Id::Staff) && !back.owns_weapon(Id::Crossbow));
        // 옛 기록: 무기 키 없음 + 판을 했다 → 다 가진다. 아무것도 없는 기록은 새 기록과 같다.
        let old = Progress::from_record(Record::parse(
            "v=1
embers=12
weapon=crossbow
",
        ));
        assert!(crate::weapons::IDS.iter().all(|&w| old.owns_weapon(w)));
        let empty = Progress::from_record(Record::parse(""));
        assert_eq!(empty.owned_weapons(), vec![Id::Fists]);
        // 0220: 검을 처음부터 가졌던 옛 기록(깃발 없음)은 검을 지닌다 — 한 번 쓴 기록은 깃발이 있어 줍기 전엔 맨손.
        let before = Progress::from_record(Record::parse("v=1\nweapons=crossbow\n"));
        assert!(before.owns_weapon(Id::Sword) && before.owns_weapon(Id::Crossbow));
        let kept = Progress::from_record(Record::parse(&before.to_record().to_text()));
        assert!(kept.owns_weapon(Id::Sword), "the sword stays after a save");
        let new_run =
            Progress::from_record(Record::parse(&Progress::default().to_record().to_text()));
        assert!(
            !new_run.owns_weapon(Id::Sword),
            "a new run has to pick it up"
        );
    }

    /// 0308: 벼리기를 걷었다 — 옛 기록의 `forge.<키>`는 읽을 때 그 단까지 쓴 잔불을 돌려주고(1단 60 · 2단 160 · 3단 300),
    /// 다시 쓸 때 지운다(두 번 돌려주지 않는다). 주운 숫돌은 조각으로 세어 기술 점이 된다.
    #[test]
    fn an_old_forged_record_gets_its_embers_back_and_its_stones_count_as_shards() {
        let p = Progress {
            embers: 10,
            finds: vec![
                "sanctuary.stone.0".to_string(),
                "village.shard.0".to_string(),
            ],
            ..Progress::default()
        };
        let text = format!("{}forge.sword=2\nforge.hammer=1\n", p.to_record().to_text());
        let back = Progress::from_record(Record::parse(&text));
        assert_eq!(back.embers, 10 + 160 + 60, "the forging is refunded");
        assert_eq!(
            back.stats().light_dmg,
            p.stats().light_dmg,
            "no rank counts"
        );
        let again = back.to_record().to_text();
        assert!(!again.contains("forge."), "{again}");
        assert_eq!(Progress::from_record(Record::parse(&again)).embers, 230);
        assert_eq!(crate::progression::shards(&back.finds), 2);
    }

    /// 0272 2단계: 창을 가진·든 기록이 왕복한다(가방에 창 아이템이 서고, 보조무기 슬롯의 창은
    /// 보조특성 — 쓰러뜨릴 때마다 기력 +8). 창이 생기기 전의 기록(키 `weapons`에 창이 없다)은 그대로 읽힌다 — 무기 번호는 뒤에만 붙었다.
    #[test]
    fn a_record_with_the_spear_round_trips_and_an_older_one_still_reads() {
        use crate::weapons::Id;
        let mut p = Progress {
            finds: vec!["village.stone.0".to_string(), "village.stone.1".to_string()],
            weapons: vec![Id::Sword, Id::Spear],
            weapon: Some(Id::Spear),
            sub: Some(Id::Sword),
            ..Progress::default()
        };
        p.settle_items();
        let text = p.to_record().to_text();
        assert!(text.contains("weapon=spear"), "{text}");
        let mut back = Progress::from_record(Record::parse(&text));
        back.settle_items();
        assert_eq!(back.weapons, p.weapons);
        assert_eq!((back.weapon, back.sub), (Some(Id::Spear), Some(Id::Sword)));
        assert!(back
            .bag
            .of(crate::items::Base::Weapon(Id::Spear))
            .next()
            .is_some());
        let base = Progress::default().stats();
        // 창을 보조무기로 멘 몸은 쓰러뜨릴 때마다 기력 +8.
        let swapped = Progress {
            weapon: Some(Id::Sword),
            sub: Some(Id::Spear),
            ..back.clone()
        };
        assert_eq!(swapped.stats().kill_stamina - base.kill_stamina, 8.0);
        // 창이 없던 옛 기록.
        let old = Progress::from_record(Record::parse(
            "v=1
weapon=bow
weapons=sword,bow
",
        ));
        assert_eq!(old.weapon, Some(Id::Bow));
        assert!(
            old.weapons.contains(&Id::Bow) && !old.weapons.contains(&Id::Spear),
            "{:?}",
            old.weapons
        );
        assert_eq!(
            crate::weapons::IDS[..6],
            [
                Id::Sword,
                Id::Hammer,
                Id::Staff,
                Id::Crossbow,
                Id::Fists,
                Id::Bow
            ]
        );
    }

    /// 0281: 한손검과 방패로 방패 트리의 스킬 둘을 장착한 옛 기록은 그대로 읽히고 슬롯도 그대로다(기록 키는 바뀌지 않았다) — 그 둘은
    /// 한손검과 방패로 여전히 쓰이고(방패 트리), 0281부터는 한손검 트리의 스킬과 섞어 끼울 수도 있다.
    #[test]
    fn an_old_sword_and_shield_record_keeps_its_shield_tree_slots() {
        use crate::skills::{Id as Sk, Loadout, Pick, Slot, Ult};
        use crate::weapons::Id;
        let old = Progress::from_record(Record::parse(
            "v=1
migrated.sword=1
migrated.ult=1
migrated.v04=1
migrated.v06=1
weapon=sword
weapons=sword
shields=pilgrim
shield.worn=pilgrim
skill.1=bash
skill.2=ram
",
        ));
        assert_eq!(old.weapon, Some(Id::Sword));
        assert_eq!(old.shield, Some(crate::shield::Id::Pilgrim));
        assert_eq!(old.skills.0, [Sk::Bash, Sk::Ram], "the slots stay");
        let back = Progress::from_record(Record::parse(&old.to_record().to_text()));
        assert_eq!(back.skills.0, old.skills.0);
        assert_eq!(back.shield, old.shield);
        let mut w = crate::world::World::new("test", 30.0);
        w.set_weapon(Id::Sword);
        w.set_shield(back.shield);
        let wear = |w: &mut crate::world::World, ids: [Sk; 2]| {
            w.set_skills(Loadout {
                slots: ids.map(|id| Slot {
                    id,
                    rank: 1,
                    pick: Pick::A,
                }),
                ult: 1,
                great: Ult::Bell,
            });
        };
        wear(&mut w, back.skills.0);
        assert_eq!(w.player.skill.rank, [1, 1], "both shield skills still fit");
        wear(&mut w, [Sk::Bash, Sk::Pommel]);
        assert_eq!(
            w.player.skill.rank,
            [1, 1],
            "a sword skill beside a shield skill"
        );
    }

    /// 0122: 판 수·주민을 처음 본 판·바뀐 주민은 기록에 남고, 키가 없는 옛 기록은 0·빈 것(NPC-07).
    #[test]
    fn residents_and_runs_round_trip_and_old_records_start_empty() {
        let mut p = Progress {
            runs: 4,
            ..Progress::default()
        };
        p.residents_seen = vec![("V01".into(), 2), ("V03".into(), 4)];
        p.residents_changed = vec!["V01".into()];
        let back = Progress::from_record(Record::parse(&p.to_record().to_text()));
        assert_eq!(back.runs, 4);
        assert_eq!(back.residents_seen, p.residents_seen);
        assert_eq!(back.residents_changed, p.residents_changed);
        let old = Progress::from_record(Record::parse("v=1\nembers=9\n"));
        assert_eq!(
            (
                old.runs,
                old.residents_seen.len(),
                old.residents_changed.len()
            ),
            (0, 0, 0)
        );
    }

    /// 0392 9절 8: 처음 이긴 기억은 기록에 남는다(키 `memories` — 여정의 목표가 센다, 겹치지 않게 · 정렬). 키가 없는 옛 기록 = 없음.
    /// 보상(마디 한 칸)은 기록에 없다 — `the_record_knows_nothing_of_the_knots`가 본다.
    #[test]
    fn untied_memories_round_trip() {
        assert!(Progress::from_record(Record::parse("v=1\n"))
            .memories
            .is_empty());
        let mut p = Progress::default();
        p.note_memory("below.memory.2".into());
        p.note_memory("below.memory.0".into());
        p.note_memory("below.memory.2".into());
        let r = p.to_record();
        assert_eq!(r.get(key::MEMORIES), Some("below.memory.0,below.memory.2"));
        let back = Progress::from_record(Record::parse(&r.to_text()));
        assert_eq!(back.memories, vec!["below.memory.0", "below.memory.2"]);
        // 엘리트 · 필드 보스의 칸과 섞이지 않는다(기술 점수는 받은 목표에서 센다).
        assert!(back.elites.is_empty() && back.fields.is_empty());
        assert_eq!(back.skill_points(), Progress::default().skill_points());
    }

    /// 0270 D: 처음 쓰러뜨린 필드 보스는 기록에 남는다(키 `fields` — 지역 이름, 겹치지 않게). 키가 없는 옛 기록 = 없음.
    /// 이 판에 쓰러뜨린 것은 판의 자리와 함께(`run.fields` — 판이 끝나면 지워진다).
    #[test]
    fn beaten_field_bosses_round_trip() {
        assert!(Progress::from_record(Record::parse("v=1\n"))
            .fields
            .is_empty());
        let mut p = Progress::default();
        p.fields = vec!["village".into(), "sanctuary".into()];
        let r = p.to_record();
        assert_eq!(r.get(key::FIELDS), Some("village,sanctuary"));
        let back = Progress::from_record(Record::parse(
            &(r.to_text() + "fields=sanctuary,village,sanctuary\n"),
        ));
        assert_eq!(back.fields, vec!["sanctuary", "village"]);
        // 엘리트의 칸과 섞이지 않는다(엘리트 수는 기술 점수로 센다).
        assert!(back.elites.is_empty());
        assert_eq!(back.skill_points(), Progress::default().skill_points());
        // 판 안: 쉰 곳과 함께 적히고, 판이 끝나면(쉰 곳이 없으면) 지워진다.
        p.run = Some(RunAt {
            rest: 1,
            fields: 0b1,
            ..RunAt::default()
        });
        let r = p.to_record();
        assert_eq!(r.num(key::RUN_FIELDS), Some(1));
        let back = Progress::from_record(Record::parse(&r.to_text()));
        assert_eq!(back.run.map(|at| at.fields), Some(1));
        p.run = None;
        assert_eq!(p.to_record().get(key::RUN_FIELDS), None);
        // `run.fields`가 없는 옛 판 = 0.
        let old = Progress::from_record(Record::parse("v=1\nrun.rest=0\n"));
        assert_eq!(old.run.map(|at| at.fields), Some(0));
    }

    #[test]
    fn beaten_elites_round_trip() {
        let mut p = Progress::default();
        p.elites = vec!["sanctuary.elite.1".into(), "sanctuary.elite.0".into()];
        let r = p.to_record();
        assert_eq!(
            r.get(key::ELITES),
            Some("sanctuary.elite.1,sanctuary.elite.0")
        );
        let back = Progress::from_record(Record::parse(
            &(r.to_text() + "elites=sanctuary.elite.0,sanctuary.elite.1,sanctuary.elite.0\n"),
        ));
        assert_eq!(back.elites, vec!["sanctuary.elite.0", "sanctuary.elite.1"]);
        // 0113: 문 장치로 연 문도 같은 꼴(키 `gates`).
        let mut p = Progress::default();
        p.gates = vec!["sanctuary".into()];
        let back = Progress::from_record(Record::parse(&p.to_record().to_text()));
        assert_eq!(back.gates, vec!["sanctuary"]);
    }

    #[test]
    fn progress_keeps_the_rest_site_and_drops_it_when_the_run_ends() {
        let mut p = Progress::default();
        assert!(!p.has_any(), "nothing yet");
        p.run = Some(RunAt {
            rest: 1,
            gate_open: true,
            stage: 1,
            down: 1,
            fields: 0,
            hoards: hoard_bit(1, 2) | hoard_bit(0, 0),
            skipped: 0,
        });
        let back = Progress::from_record(Record::parse(&p.to_record().to_text()));
        assert_eq!(back.run, p.run);
        assert!(back.has_any());
        // 건너뛴 지역(0342)도 판과 함께 남고, 그 키가 없는 옛 판은 건너뛴 것이 없다.
        let mut skip = p.clone();
        skip.run = skip.run.map(|at| RunAt {
            stage: 3,
            skipped: 0b110,
            ..at
        });
        let r = skip.to_record();
        assert_eq!(r.num(key::RUN_SKIPPED), Some(0b110));
        assert_eq!(Progress::from_record(r).run, skip.run);
        let old = Progress::from_record(Record::parse("v=1\nrun.rest=0\nrun.stage=2\n"));
        assert_eq!(old.run.map(|at| at.skipped), Some(0));
        // 판이 끝나면 자리는 지우고 남는 것만.
        let mut done = back.clone();
        done.run = None;
        done.clears = 1;
        let r = done.to_record();
        assert_eq!(r.get(key::RUN_REST), None);
        assert_eq!(r.get(key::RUN_GATE), None);
        assert_eq!(r.get(key::RUN_SKIPPED), None);
        let back = Progress::from_record(r);
        assert_eq!(back.run, None);
        assert!(back.has_any(), "a clear stays");
    }

    /// 0105(0096 L5): 옛 핵 고르기는 잃는 것 없이 옮겨지고, 두 번째 읽기에서는 다시 옮기지 않는다.
    #[test]
    fn v03_core_picks_move_to_levels_finds_and_core_points_once() {
        let old = "v=1\nembers=40\nclears=5\ngrow.hp=3\ngrow.flask=2\ngrow.heal=2\nshop.oil=1\n";
        let before = {
            // 옛 셈(핵 고르기 그대로): 체력 +3, 등잔 +2 + 기름, 한 모금 +2 — 기록의 수는 몫의 수 그대로, 한 몫 = 10(0158 N0).
            let g = crate::growth::Growth {
                hp: 3,
                flask: 2,
                heal: 2,
                oil: true,
            };
            crate::stats::Stats::compute(&[g.mods()])
        };
        let p = Progress::from_record(Record::parse(old));
        assert_eq!(p.level.life, 3);
        assert_eq!(p.growth.hp, 0);
        assert_eq!(
            p.finds,
            vec![
                "sanctuary.lamp.0".to_string(),
                "sanctuary.sip.0".to_string(),
                "sanctuary.sip.1".to_string()
            ]
        );
        assert_eq!(
            (p.growth.flask, p.growth.heal),
            (1, 0),
            "the second lamp stays as leftover"
        );
        assert_eq!(p.cores, crate::progression::CORE_CAP, "five wins, capped");
        let after = p.stats();
        assert_eq!(
            (after.max_hp, after.flask, after.heal),
            (before.max_hp, before.flask, before.heal),
            "nothing lost"
        );
        assert_eq!(
            (after.max_hp, after.heal),
            (80, 20),
            "old 5 + 3 hearts and +2 sip, times ten"
        );
        // 다시 읽어도 그대로(깃발).
        let again = Progress::from_record(Record::parse(&p.to_record().to_text()));
        assert_eq!(again.level, p.level);
        assert_eq!(again.finds, p.finds);
        assert_eq!(again.growth, p.growth);
        assert_eq!(again.stats(), after);

        // 생명을 이미 올렸으면 5단을 넘는 몫은 남은 보정으로.
        let p = Progress::from_record(Record::parse("v=1\ngrow.hp=3\nlv.life=4\n"));
        assert_eq!((p.level.life, p.growth.hp), (5, 2));
        // 새 기록은 옮길 것이 없다.
        let p = Progress::from_record(Record::parse(""));
        assert!(p.finds.is_empty() && p.cores == 0 && !p.has_any());
    }

    /// 0223 11절: 결의 칸(`tree.veins` = 키들)이 왕복한다 — 없으면 줄이 없고 모르는 키는 버린다.
    #[test]
    fn veins_round_trip() {
        use crate::progression::Vein;
        use crate::skills::{Entry, Id};
        let mut p = Progress {
            cores: 3,
            finds: vec!["sanctuary.shard.0".into()],
            ..Progress::default()
        };
        let total = p.skill_points();
        for e in [
            // 0270 B: 첫 줄의 뿌리 스킬(끌어모으기)이 서리가 되어 뿌리 결은 깊은 줄에서 — 왕복은 충격 하나로 본다
            // (0274 ②: 균열의 결은 단검 트리가 올 때까지 어느 트리에도 서지 않아 읽을 때 돌려받는다 — 아래).
            Entry::Skill(Id::Pommel),
            Entry::Vein(Vein::Shock),
        ] {
            assert!(p.board.buy(e, total), "{e:?}");
        }
        let r = p.to_record();
        assert_eq!(r.get(key::TREE_VEINS), Some("shock"));
        let back = Progress::from_record(Record::parse(&r.to_text()));
        assert_eq!(back.board.cells, p.board.cells);
        assert!(back.board.cells.veined(Vein::Shock) && !back.board.cells.veined(Vein::Ember));
        assert_eq!(Progress::default().to_record().get(key::TREE_VEINS), None);
        // 손댄 기록: 모르는 키는 버리고, 그 타입의 스킬을 모르는 결은 닫는다(자루 치기 = 충격만 안다).
        let odd = Progress::from_record(Record::parse(
            "v=1\ncore.warden=3\nmigrated.v06=1\nmigrated.ult=1\nskill.rank.pommel=1\ntree.veins=knell,shock,bogus\n",
        ));
        assert_eq!(odd.board.cells.veins, 1 << Vein::Shock.index());
        // 0274 ②: 한손검의 짝이 충격 · 흡수로 바뀌어도 균열의 결을 산 기록은 그대로 지닌다 — ③부터는 쌍단검 트리의 짝이다.
        // 가로지르기(균열의 스킬)도 그대로, 돌려받는 포인트 없음.
        let old = Progress::from_record(Record::parse(
            "v=1\ncore.warden=3\nmigrated.v06=1\nmigrated.ult=1\nskill.rank.cut=2\ntree.veins=rift\n",
        ));
        assert_eq!(
            old.board.cells.veins,
            1 << Vein::Rift.index(),
            "the rift passive is kept"
        );
        assert_eq!(old.board.rank[Id::Cut.index()], 2, "the rift skill stays");
        assert_eq!(old.board.spent(), 3);
        assert_eq!(
            Progress::from_record(Record::parse(&old.to_record().to_text()))
                .board
                .cells
                .veins,
            1 << Vein::Rift.index(),
            "and keeps it through a save"
        );
    }

    /// 0274 ③: 한손검 트리의 날카로움 · 균열 스킬 넷(가로지르기 · 바늘땀 · 던지기 · 제비걸음)과 균열의 결이 쌍단검 트리로 옮겨 가도
    /// 그것을 산 옛 기록(쌍단검을 아직 갖지 않은 기록)은 단 · 고르기 · 결을 그대로 지니고, 끼운 칸도 그대로다 — 돌려받는 포인트 없음
    /// (어느 트리에든 선다). 쌍단검의 기록은 `every_class_weapon_and_its_plate_round_trip`이 본다.
    #[test]
    fn the_moved_rogue_arts_keep_through_a_save() {
        use crate::progression::Vein;
        use crate::skills::{Id as Sk, Pick};
        let old = Progress::from_record(Record::parse(
            "v=1\ncore.warden=3\nlv.life=5\nmigrated.v06=1\nmigrated.ult=1\nweapon=sword\nweapons=sword\n\
             skill.rank.cut=3\nskill.pick.cut=b\nskill.rank.stitch=2\nskill.rank.throw=1\nskill.rank.swallow=1\n\
             tree.veins=rift\nskill.1=cut\nskill.2=stitch\n",
        ));
        let rank = |p: &Progress, id: Sk| p.board.rank[id.index()];
        assert_eq!(
            [Sk::Cut, Sk::Stitch, Sk::Throw, Sk::Swallow].map(|id| rank(&old, id)),
            [3, 2, 1, 1]
        );
        assert_eq!(old.board.pick[Sk::Cut.index()], Pick::B, "the pick too");
        assert!(old.board.cells.veined(Vein::Rift), "the rift passive");
        assert_eq!(old.board.spent(), 3 + 2 + 1 + 1 + 1, "nothing refunded");
        assert_eq!(
            old.skills.0,
            [Sk::Cut, Sk::Stitch],
            "still worn — empty with a sword"
        );
        let back = Progress::from_record(Record::parse(&old.to_record().to_text()));
        assert_eq!(back.board, old.board, "and through a save");
    }

    /// 0274 ③~⑥ → 0278 R19: 종류마다(종류 표를 돈다 — 새 종류도 저절로 든다) 그 종류의 무기를 가진 · 든 · 벼린 · 보조무기로 멘 기록과
    /// 그 종류의 트리에서 산 스킬 · 궁극기가 왕복한다 — 키는 무기 표 · 스킬 표의 것 그대로(`weapon=<키>`). 멘 종류의
    /// 보조특성은 보조무기 슬롯에서만 얹힌다(든 동안에는 없다 — 바꿔 들면 맞바뀐다). 옛 시험 넷(쌍단검 · 대검 · 낫 · 완드)을 한 고리로.
    #[test]
    fn every_class_weapon_and_its_plate_round_trip() {
        use crate::plates::{buy_on, Plate};
        use crate::weapons::{Id, CLASSES, IDS};
        for c in CLASSES {
            let w = IDS
                .into_iter()
                .find(|w| w.class() == Some(c.class))
                .expect("every class has a weapon");
            let other = if w == Id::Sword {
                Id::Hammer
            } else {
                Id::Sword
            };
            // 맨손(0286)은 늘 가진 것이라 기록의 무기 줄에 없다. 0290부터 맨손도 보조무기를 멘다.
            let mut p = Progress {
                finds: vec!["garden.stone.0".to_string()],
                weapons: if w == Id::Fists {
                    vec![other]
                } else {
                    vec![other, w]
                },
                weapon: Some(w),
                sub: Some(other),
                cores: 3,
                bell_cores: 3,
                moss_cores: 3,
                level: crate::progression::Level {
                    life: 5,
                    stamina: 5,
                    might: 5,
                },
                ..Progress::default()
            };
            let total = p.skill_points();
            // 줄은 그 트리에 쓴 포인트로 열린다(0 · 3 · 6) — 살 수 있는 것을 차례로.
            let plate = Plate::Class(c.class);
            for _ in 0..3 {
                for i in plate.entries() {
                    buy_on(plate, &mut p.board, crate::skills::ENTRIES[i], total);
                }
            }
            assert!(p.board.spent() > 0, "{:?}: bought nothing", c.class);
            assert!(
                p.board.ult[c.great.index()] > 0,
                "{:?}: its great skill",
                c.class
            );
            p.settle_items();
            let text = p.to_record().to_text();
            assert!(text.contains(&format!("weapon={}\n", w.key())), "{text}");
            let mut back = Progress::from_record(Record::parse(&text));
            back.settle_items();
            assert_eq!(back.weapons, p.weapons, "{w:?}");
            assert_eq!(back.weapon, Some(w));
            assert_eq!(back.board, p.board, "{:?}: the plate's arts", c.class);
            assert!(w == Id::Fists || back.bag.of(crate::items::Base::Weapon(w)).next().is_some());
            assert_eq!(back.sub, Some(other), "{w:?}: an off-hand weapon");
            // 보조특성: 멘 동안만.
            let swapped = Progress {
                weapon: Some(other),
                sub: Some(w),
                ..back.clone()
            };
            let unworn = Progress {
                sub: None,
                ..swapped.clone()
            };
            assert_eq!(swapped.sub_trait(), Some(c.sub), "{w:?}");
            assert_eq!(back.sub_trait(), other.sub_trait(), "{w:?}: not while held");
            if c.sub.mods != crate::stats::Mods::NONE {
                assert_ne!(
                    swapped.stats(),
                    unworn.stats(),
                    "{w:?}: the sub trait counts"
                );
            }
        }
    }

    /// 0274 ②: 속성 패시브의 고르기 II(`tree.vein_picks` = 결의 키들)가 왕복한다 — 울림만 고를 것이 있고, 닫힌 결·고를 것이 없는
    /// 결의 키는 걸러진다. I(기본)이면 줄이 없다.
    #[test]
    fn vein_picks_round_trip() {
        use crate::progression::Vein;
        use crate::skills::{Entry, Id};
        let mut p = Progress {
            cores: 3,
            ..Progress::default()
        };
        let total = p.skill_points();
        for e in [Entry::Skill(Id::Toll), Entry::Vein(Vein::Knell)] {
            assert!(p.board.buy(e, total), "{e:?}");
        }
        assert_eq!(
            p.to_record().get(key::TREE_VEIN_PICKS),
            None,
            "I is no line"
        );
        assert!(p.board.flip_vein(Vein::Knell));
        let r = p.to_record();
        assert_eq!(r.get(key::TREE_VEIN_PICKS), Some("knell"));
        let back = Progress::from_record(Record::parse(&r.to_text()));
        assert!(back.board.cells.vein_picked_b(Vein::Knell));
        assert_eq!(back.board.cells, p.board.cells);
        let odd = Progress::from_record(Record::parse(
            "v=1\ncore.warden=3\nmigrated.v06=1\nmigrated.ult=1\nskill.rank.toll=1\ntree.veins=knell\ntree.vein_picks=knell,root,bogus\n",
        ));
        assert_eq!(odd.board.cells.vein_picks, 1 << Vein::Knell.index());
        let shut = Progress::from_record(Record::parse(
            "v=1\ncore.warden=3\nmigrated.v06=1\nmigrated.ult=1\ntree.vein_picks=knell\n",
        ));
        assert_eq!(
            shut.board.cells.vein_picks, 0,
            "a closed passive has no pick"
        );
    }

    /// 0215: 다리 칸(`tree.links` = 키들)과 숫자 칸의 고르기 II(`tree.picks.<갈래>` = 자리들)가 왕복한다. 없으면 줄이 없고,
    /// 모르는 키·닫힌 칸의 고르기는 걸러진다.
    #[test]
    fn bridges_and_number_picks_round_trip() {
        use crate::progression::{Cell, Link, Tree};
        // 넷(칸 둘 + 다리 둘)을 가질 만큼의 점수: 핵 셋 + 조각 하나.
        let mut p = Progress {
            cores: 3,
            finds: vec!["sanctuary.shard.0".into()],
            ..Progress::default()
        };
        let mut t = Tree::with(&[Cell::Catch, Cell::GapBeat]);
        t.open_link(Link::RiposteBeat);
        t.open_link(Link::RootedRiposte);
        assert!(t.flip_cell(Cell::Catch));
        p.board.cells = t;
        let r = p.to_record();
        assert_eq!(r.get(key::TREE_LINKS), Some("riposte_beat,rooted_riposte"));
        assert_eq!(r.get("tree.picks.riposte"), Some("1"));
        assert_eq!(r.get("tree.picks.beat"), None);
        let back = Progress::from_record(Record::parse(&r.to_text()));
        assert_eq!(back.board.cells, t);
        assert!(back.board.cells.picked_b(Cell::Catch));
        // 다 지우면 줄이 없다.
        let r = Progress::default().to_record();
        assert_eq!(
            (r.get(key::TREE_LINKS), r.get("tree.picks.riposte")),
            (None, None)
        );
        // 손댄 기록: 모르는 다리는 버리고, 닫힌 칸의 고르기는 지운다.
        let odd = Record::parse("v=1\ntree.links=riposte_beat,bogus\ntree.picks.beat=1,9\n");
        let back = Progress::from_record(odd);
        assert_eq!(back.board.cells.links, 1 << Link::RiposteBeat.index());
        assert_eq!(back.board.cells.picks, [0; 3]);
    }

    /// 0405: 깊은 줄은 있던 칸을 건드리지 않는다 — 쓴 점수가 깊은 문턱(46)에 못 미치는 옛 기록도 산 칸 · 맺음이 그대로고, 깊은 칸은
    /// 여덟째 자리로 왕복한다. 깊은 줄을 모르는 옛 판이 다시 저장하면 그 자리만 빠지고 치른 점수가 남는다(다시 사면 된다).
    #[test]
    fn deep_passives_leave_old_boards_alone_and_come_back_as_points() {
        use crate::progression::{cell, Cell, Key, Tree};
        let old = "v=1\nlv.life=5\nlv.stamina=5\nlv.might=5\ncore.warden=3\ntree.cells.beat=1,2,3,4,5,6,7\n\
                   tree.cells.riposte=1,2\ntree.key=measure\nskill.rank.whirl=5\nskill.rank.cut=3\n";
        let mut p = Progress::from_record(Record::parse(old));
        assert_eq!(p.board.spent(), 9 + 1 + 5 + 3 + 2);
        assert!(p.board.cells.keyed(Key::Measure) && p.board.cells.has(Cell::GatheringBeat));
        assert!(!p.board.cells.has(Cell::DoubledBeat));
        assert_eq!(
            Progress::from_record(Record::parse(&p.to_record().to_text())).board,
            p.board
        );
        // 점수가 넉넉한 기록에 깊은 칸 하나.
        p.cores = 27;
        p.board.cells = Tree {
            key: Some(Key::Measure),
            ..Tree::with(&[Cell::FlowingBeat, Cell::DoubledBeat, Cell::VacantStep])
        };
        let spent = p.board.spent();
        assert_eq!(p.board.cells.count(), 3);
        let r = p.to_record();
        assert!(r.get(key::TREE_CELLS[0]).unwrap().ends_with('8'));
        assert_eq!(r.get(key::TREE_CELLS[2]), Some("8"));
        let back = Progress::from_record(Record::parse(&r.to_text()));
        assert_eq!(back.board, p.board);
        // 옛 판은 일곱까지만 안다: 여덟째를 버리고 다시 적는다 — 사본에서 되찾는다.
        let mut resaved = r.clone();
        resaved.set(key::TREE_CELLS[0], "2");
        resaved.remove(key::TREE_CELLS[2]);
        let back = Progress::from_record(Record::parse(&resaved.to_text()));
        assert_eq!(back.board, p.board);
        // 사본이 없는 기록(사본을 적기 전의 판)이면 치른 점수가 남는다.
        resaved.remove(key::BOARD_KEPT);
        let back = Progress::from_record(Record::parse(&resaved.to_text()));
        assert_eq!(back.board.spent(), spent - 2 * cell::DEEP_PRICE);
        assert_eq!(back.skill_points(), p.skill_points());
    }

    /// #178 QA: 점수를 다 쓴 깊은 기록을 옛 판이 다시 적으면(레벨을 다섯으로 깎아 점수를 적게 세고, 쓴 점수가 넘친다고 스킬을 비운다)
    /// 스킬 칸이 비었다 — 판의 사본에서 되찾는다. 옛 판에서 다시 찍은 판은 덮지 않고, 옛 판이 읽어도 그대로인 기록에는 사본이 없다.
    #[test]
    fn a_board_emptied_by_an_older_build_comes_back() {
        use crate::progression::{Cell, Tree};
        use crate::skills::{Board, Id, Pick, Ult};
        let mut p = Progress {
            level: crate::progression::Level {
                life: 5,
                stamina: 5,
                might: 7,
            },
            cores: 1,
            ..Progress::default()
        };
        p.board.rank[Id::Whirl.index()] = 5;
        p.board.pick[Id::Whirl.index()] = Pick::B;
        p.board.rank[Id::Cut.index()] = 5;
        p.board.ult[Ult::Upend.index()] = 1;
        let cells = p.skill_points() - p.board.spent();
        p.board.cells = Tree::from_counts([cells as u8, 0, 0]);
        // `from_counts`는 옛 꼴로 적는다 — 기록이 읽는 꼴로 맞춘다.
        p.board.cells.cells[0] = p.board.cells.mask(0);
        p.board.cells.open = [0; 3];
        assert_eq!(p.board.left(p.skill_points()), 0, "every point is spent");
        let text = p.to_record().to_text();
        assert_eq!(
            Progress::from_record(Record::parse(&text)).board,
            p.board,
            "{text}"
        );
        // 옛 판이 읽고 다시 적은 기록: 힘 5, 스킬 · 큰 기술의 줄이 지워지고 칸은 남는다.
        let mut old = Record::parse(&text);
        old.set(key::LV_MIGHT, 5);
        for k in [
            "skill.rank.whirl",
            "skill.pick.whirl",
            "skill.rank.cut",
            "skill.pick.cut",
            "ult.rank.upend",
        ] {
            assert!(old.get(k).is_some(), "{k}");
            old.remove(k);
        }
        let back = Progress::from_record(Record::parse(&old.to_text()));
        assert_eq!((back.level, back.board), (p.level, p.board));
        // 칸까지 비운 기록도.
        let mut bare = old.clone();
        bare.remove(key::TREE_CELLS[0]);
        bare.set(key::TREE_BEAT, 0);
        assert_eq!(Progress::from_record(bare).board, p.board);
        // 옛 판에서 다시 찍었으면 그 판이 산다.
        let mut again = old.clone();
        again.set("skill.rank.whirl", 2);
        let again = Progress::from_record(again).board;
        assert_eq!((again.rank[Id::Whirl.index()], again.ult[0]), (2, 0));
        // 엉뚱한 글도 견딘다(범위 밖의 단은 바로잡힌다).
        for odd in ["", ";;", "x", "skill.rank.whirl=99;tree.cells.beat=9"] {
            old.set(key::BOARD_KEPT, odd);
            let b = Progress::from_record(old.clone());
            assert!(b.board.spent() <= b.skill_points(), "{odd}");
        }
        // 되돌리면 사본도 사라진다.
        let mut undone = back.clone();
        undone.board = Board::default();
        assert_eq!(undone.to_record().get(key::BOARD_KEPT), None);
        // 옛 판이 읽어도 줄지 않는 기록에는 줄이 없다.
        let mut plain = back;
        plain.level.might = 5;
        plain.board.cells = Tree::with(&[Cell::EvenBreath]);
        assert_eq!(plain.to_record().get(key::BOARD_KEPT), None);
    }

    /// 0161: 패시브 칸은 칸마다 따로 남는다(`tree.cells.<갈래>` = 연 자리들) — 사이가 빈 나무도 그대로 왕복하고, 옛 키에는
    /// 앞에서부터 이어 연 수가 적힌다. 연 칸이 없는 갈래는 새 키를 쓰지 않는다. 고친 기록의 이상한 자리는 걸러진다.
    #[test]
    fn open_cells_round_trip_one_by_one() {
        use crate::progression::{Cell, Tree};
        // 칸 넷(쓴 점수 4)을 가질 만큼의 점수: 핵 셋 + 조각 하나.
        let rich = Progress {
            cores: 3,
            finds: vec!["sanctuary.shard.0".into()],
            ..Progress::default()
        };
        let mut p = rich.clone();
        p.board.cells = Tree::with(&[
            Cell::EvenBreath,
            Cell::FlowingBeat,
            Cell::Sidestep,
            Cell::FinalMeasure,
        ]);
        assert_eq!((p.board.spent(), p.skill_points()), (4, 4));
        let r = p.to_record();
        assert_eq!(r.get("tree.cells.beat"), Some("1,2,5"));
        assert_eq!(r.get("tree.cells.riposte"), None, "nothing open there");
        assert_eq!(r.get("tree.cells.footing"), Some("2"));
        assert_eq!(
            (
                r.num(key::TREE_BEAT),
                r.num(key::TREE_RIPOSTE),
                r.num(key::TREE_FOOTING)
            ),
            (Some(2), Some(0), Some(0)),
            "the old keys keep the leading run"
        );
        let back = Progress::from_record(Record::parse(&r.to_text()));
        assert_eq!(back.board, p.board);
        assert!(back.has_any());
        // 칸을 다 닫으면(되돌리기) 새 키가 지워지고 옛 키는 0 — 다시 읽어도 닫힌 채.
        let mut shut = back.clone();
        shut.board.cells = Tree::default();
        let r = shut.to_record();
        assert_eq!(r.get("tree.cells.beat"), None);
        assert_eq!(r.num(key::TREE_BEAT), Some(0));
        assert_eq!(
            Progress::from_record(Record::parse(&r.to_text()))
                .board
                .cells,
            Tree::default()
        );
        // 손댄 기록: 범위 밖 자리·글자는 버리고 아는 자리만.
        let mut odd = rich.to_record();
        odd.set("tree.cells.beat", "0,3,9,x,3");
        assert_eq!(
            Progress::from_record(odd).board.cells,
            Tree::with(&[Cell::ClosingBlow])
        );
    }

    /// 0161: 옛 기록(`tree.beat = N` — 갈래마다 연 수)은 앞에서부터 N칸을 연 것으로 읽히고, 그 칸들은 쓴 점수다 — 핵·조각이
    /// 이제 기술 점수라 잃는 것이 없다. 옛 목표 핀(`tree.pin`)은 읽지 않고 줄만 그대로 지닌다. 큰 수는 다섯에서 멈춘다.
    #[test]
    fn old_tree_counts_read_as_the_first_cells_and_count_as_spent_points() {
        use crate::progression::{Cell, Tree};
        // v0.5 기록: 핵 셋 + 둘째 문지기 핵 하나 + 조각 둘 = 마디 6, 박자 2칸·발걸음 3칸을 열었다(쓴 마디 5). 레벨 4.
        let old = Progress::from_record(Record::parse(
            "v=1\nmigrated.v04=1\nlv.life=2\nlv.might=2\ncore.warden=3\ncore.bellkeeper=1\n\
             finds=sanctuary.shard.0,sanctuary.shard.1,sanctuary.lamp.0\ntree.beat=2\ntree.footing=3\ntree.pin=1.3\n",
        ));
        assert_eq!(old.board.cells, Tree::from_counts([2, 0, 3]));
        for c in [
            Cell::EvenBreath,
            Cell::FlowingBeat,
            Cell::UnbrokenStride,
            Cell::Sidestep,
            Cell::TiltingGround,
        ] {
            assert!(old.board.cells.has(c), "{c:?}");
        }
        assert!(!old.board.cells.has(Cell::ClosingBlow) && !old.board.cells.has(Cell::Catch));
        // 점수: 레벨 4 + 핵 4 + 조각 2 = 10(+ 옛 기록의 몫 둘 + 쟁반 뒤집기의 몫 둘), 쓴 점수 5(연 칸) + 처음의 둘 2 +
        // 쟁반 뒤집기 2 — 남은 5는 그대로(0166·0167·0172).
        assert_eq!(old.skill_points(), 14);
        assert_eq!(old.board.rank[..2], [1, 1], "an old record keeps its two");
        assert_eq!(
            old.board.ult,
            crate::skills::ult_ranks([1]),
            "and its great skill"
        );
        assert_eq!(
            (old.board.spent(), old.board.left(old.skill_points())),
            (9, 5)
        );
        // 다시 쓰면 새 키가 생기고 옛 키·옛 핀 줄은 남는다.
        let r = old.to_record();
        assert_eq!(r.get("tree.cells.beat"), Some("1,2"));
        assert_eq!(r.get("tree.cells.footing"), Some("1,2,3"));
        assert_eq!(r.num(key::TREE_FOOTING), Some(3));
        assert_eq!(r.get("tree.pin"), Some("1.3"), "kept like any unknown key");
        assert_eq!(Progress::from_record(r).board.cells, old.board.cells);
        // 새 키가 있으면 옛 키보다 먼저다(새 판이 칸을 닫은 뒤의 기록).
        let both = Progress::from_record(Record::parse(
            "core.warden=3\ntree.beat=3\ntree.cells.beat=4\n",
        ));
        assert_eq!(both.board.cells, Tree::with(&[Cell::GapBeat]));
        // 고친 기록의 큰 수는 다섯 칸.
        let big = Progress::from_record(Record::parse(
            "core.warden=3\ncore.bellkeeper=3\ntree.riposte=40\n",
        ));
        assert_eq!(big.board.cells, Tree::from_counts([0, 5, 0]));
        // 가진 점수보다 많이 연 기록(손댄 것)은 터지지 않고 닫힌 채로 읽힌다.
        let broke = Progress::from_record(Record::parse("tree.beat=5\ntree.footing=5\n"));
        assert_eq!(broke.board, crate::skills::Board::default());
        assert_eq!(broke.skill_points(), 0);
    }

    /// 0161: 개발판 기록(0158 G0·G2 — 마디로 연 칸 + 기술 점수로 올린 단)이 새 셈에서 한두 점 넘치면(옛 "보스 첫 쓰러뜨림 +1"이
    /// 핵의 수로 바뀌어서) 스킬·큰 기술만 처음으로 돌아가고 연 패시브 칸은 남는다 — 점수는 남아 있어 다시 찍으면 된다.
    #[test]
    fn a_dev_record_one_point_over_keeps_its_cells_and_resets_the_skills() {
        use crate::progression::Tree;
        // 핵 1 + 핵 1(= 옛 마디 2 → 칸 둘) · 레벨 2 + 옛 보스 둘 +2 = 옛 점수 4를 스킬에 다 썼다. 새 점수는 레벨 2 + 핵 2 = 4
        // (+ 옛 기록의 몫 둘 + 쟁반 뒤집기의 몫 둘 = 8), 쓴 것 6(+ 처음의 둘 2 + 쟁반 뒤집기 2 = 10).
        let p = Progress::from_record(Record::parse(
            "v=1\nlv.life=2\ncore.warden=1\ncore.bellkeeper=1\ntree.beat=2\nskill.rank.whirl=3\nskill.rank.cut=3\n",
        ));
        assert_eq!(p.skill_points(), 8);
        assert_eq!(p.board.cells, Tree::from_counts([2, 0, 0]));
        assert_eq!(p.board.rank[..2], [1, 1], "back to the starters");
        assert_eq!(
            p.board.ult,
            crate::skills::ult_ranks([1]),
            "0172: the old great skill stays"
        );
        assert_eq!((p.board.spent(), p.board.left(8)), (6, 2));
    }

    /// 0104: 레벨은 `lv.*` 셋으로 남고, 고친 기록의 큰 수는 5단에서 멈춘다. 레벨만 있어도 기록이 있는 슬롯.
    #[test]
    fn levels_survive_the_record_and_clamp_to_seven() {
        let mut p = Progress::default();
        p.level = crate::progression::Level {
            life: 2,
            stamina: 5,
            might: 1,
        };
        assert!(p.has_any());
        let r = p.to_record();
        assert_eq!(
            (
                r.num(key::LV_LIFE),
                r.num(key::LV_STAMINA),
                r.num(key::LV_MIGHT)
            ),
            (Some(2), Some(5), Some(1))
        );
        let back = Progress::from_record(Record::parse(&r.to_text()));
        assert_eq!(back.level, p.level);
        assert_eq!(back.stats(), p.stats());
        let mut odd = r.clone();
        odd.set(key::LV_MIGHT, 99);
        assert_eq!(Progress::from_record(odd).level.might, 7);
    }

    /// 0404: 세 줄을 다 채운 옛 기록(15)은 단도 능력치도 그대로 읽힌다. 깊은 단은 여섯째 문지기를 이긴 기록에서만 열린다 — 이미 이겼으면
    /// 모아 둔 잔불로 바로 더 올린다. 단이 다섯까지인 옛 판이 그 기록을 다시 적어도(`lv.*`를 5로 깎고 모르는 키는 둔다) 올린 단을 잃지 않는다.
    #[test]
    fn an_old_full_record_keeps_its_ranks_and_goes_on_after_the_sixth_keeper() {
        use crate::progression::{Line, LINES};
        let text = "v=1\nembers=2600\nlv.life=5\nlv.stamina=5\nlv.might=5\nmigrated.v04=1\n";
        let shut = Progress::from_record(Record::parse(text));
        assert_eq!((shut.level.total(), shut.deep()), (15, false));
        let st = shut.stats();
        assert_eq!((st.max_hp, st.light_dmg, st.power), (100, 10, 1.0));
        assert!(LINES
            .iter()
            .all(|&l| shut.level.next_cost(l, shut.deep()).is_none()));
        let mut p = Progress::from_record(Record::parse(&format!("{text}{}=1\n", key::CORE_GRASP)));
        assert!(LINES
            .iter()
            .all(|&l| p.level.next_cost(l, p.deep()) == Some(425)));
        p.level = p.level.raised(Line::Might).raised(Line::Might);
        let mut r = p.to_record();
        assert_eq!(r.num(key::LV_MIGHT), Some(7));
        let back = Progress::from_record(Record::parse(&r.to_text()));
        assert_eq!((back.level, back.stats().power), (p.level, 1.75));
        // 옛 판이 다시 적은 기록.
        r.set(key::LV_MIGHT, 5);
        let back = Progress::from_record(Record::parse(&r.to_text()));
        assert_eq!(back.level, p.level);
        // 다섯에 못 미치는 줄에는 붙지 않고, 엉뚱한 글도 견딘다.
        r.set(key::LV_MIGHT, 4);
        assert_eq!(Progress::from_record(r.clone()).level.might, 4);
        r.set(key::LV_MIGHT, 5);
        for (odd, might) in [("0,0,9", 7), ("x", 5), ("", 5)] {
            r.set(key::LV_DEEP, odd);
            assert_eq!(Progress::from_record(r.clone()).level.might, might, "{odd}");
        }
    }

    /// 0274 ⑦: 성소의 옛 쇠뇌(1) · 지팡이(2) 상자는 이제 숫돌 · 여벌을 든다(자리 · 번호 그대로). 그 상자를 이미 연 옛 기록은 가진 쇠뇌 ·
    /// 지팡이를 그대로 지닌다 — 가진 무기는 상자 번호가 아니라 기록 `weapons`에서 읽고, 연 상자(`chests`)도 그대로다(상자가 다시 닫히지
    /// 않으니 새로 든 것을 덤으로 받지도 않는다). 가방에는 그 둘의 아이템이 서고, 다시 써도 그대로다.
    #[test]
    fn an_old_record_that_opened_the_sanctuary_weapon_chests_keeps_its_weapons() {
        use crate::weapons::Id;
        let old = "v=1
embers=40
clears=1
chests=0,1,2
weapons=sword,crossbow,staff
weapon=crossbow
weapon.sub=staff
charm.owned=ear
migrated.sword=1
migrated.v04=1
migrated.v06=1
migrated.ult=1
";
        let mut p = Progress::from_record(Record::parse(old));
        p.settle_items();
        for w in [Id::Crossbow, Id::Staff] {
            assert!(p.owns_weapon(w), "{w:?}");
            assert!(
                p.bag
                    .items
                    .iter()
                    .any(|(_, it)| it.base == crate::items::Base::Weapon(w)),
                "{w:?} in the bag"
            );
        }
        assert_eq!((p.weapon, p.sub), (Some(Id::Crossbow), Some(Id::Staff)));
        assert_eq!(p.chests, vec![0, 1, 2], "the opened chests stay opened");
        // 상자를 다시 열지 않으니 그 상자의 옛 숫돌(0308 — 조각)은 없다(셈은 주운 것만).
        assert_eq!(crate::progression::shards(&p.finds), 0);
        let mut back = Progress::from_record(Record::parse(&p.to_record().to_text()));
        back.settle_items();
        assert_eq!(back.weapons, p.weapons);
        assert_eq!((back.weapon, back.sub), (p.weapon, p.sub));
        assert_eq!(back.chests, p.chests);
    }

    /// 0291: 방패는 가게에서 빠지고 성소 뜰 남동 단의 상자(2 — 0274 ⑦의 여벌 자리)에 든다. 가게에서 방패를 산 옛 기록은 방패를 그대로
    /// 지니고(든 채로), 그 상자를 이미 연 옛 기록은 상자가 열린 채 받은 여벌을 그대로 지닌다 — 아무것도 잃지 않는다. 키는 그대로.
    #[test]
    fn an_old_record_that_bought_the_shield_or_opened_the_spare_chest_keeps_what_it_has() {
        use crate::items::{Base, Rarity};
        use crate::shield::Id as Sh;
        let bought = "v=1
embers=40
weapons=sword
weapon=sword
shields=pilgrim
shield.worn=pilgrim
item.0=w.sword|p||0
item.1=s.pilgrim|p||0
item.2=c.ear|s|hp.1|0
item.next=3
gear.main=0
gear.shield=1
charm.owned=ear
chests=0,2
migrated.sword=1
migrated.v04=1
migrated.v06=1
migrated.ult=1
";
        let mut p = Progress::from_record(Record::parse(bought));
        p.settle_items();
        assert_eq!(p.shields, vec![Sh::Pilgrim]);
        assert_eq!(p.shield, Some(Sh::Pilgrim), "still in hand");
        assert_eq!(p.bag.gear.shield, Some(1));
        assert_eq!(p.chests, vec![0, 2], "the opened chest stays opened");
        // 그 상자에서 받은 여벌(옛 0274 ⑦ — 단단한 종지기의 귀)은 그대로.
        let spare = p.bag.get(2).copied().unwrap();
        assert_eq!(
            (spare.base, spare.rarity),
            (Base::Charm(crate::charms::Id::Ear), Rarity::Sturdy)
        );
        let text = p.to_record().to_text();
        let mut back = Progress::from_record(Record::parse(&text));
        back.settle_items();
        assert_eq!(back.to_record().to_text(), text, "round trip");
    }

    /// 0291: 덧옷이 아이템이 되었다 — 0291 전의 기록(주운 숨은 물건 `finds` + 걸친 `garb.worn`, `garbs` · `gear.garb` 없음)은 주운 덧옷마다
    /// 보통 것 하나로 옮겨지고 걸친 것은 그 아이템을 가리킨다(키 `garb.worn` · `finds`는 그대로). 마지막 하나를 거두면 가진 것에서 빠지고,
    /// 다시 읽어도 되살아나지 않는다(`codex.had`).
    #[test]
    fn an_old_record_with_found_and_worn_garments_moves_them_into_the_bag() {
        use crate::garb::Id as G;
        use crate::items::Base;
        let old = "v=1
embers=40
weapons=sword
weapon=sword
finds=sanctuary.garb.0,village.garb.0,sanctuary.stone.0
garb.worn=apron
item.0=w.sword|p||0
item.next=1
gear.main=0
migrated.sword=1
migrated.v04=1
migrated.v06=1
migrated.ult=1
";
        let mut p = Progress::from_record(Record::parse(old));
        p.settle_items();
        assert_eq!(p.garbs, vec![G::Cloak, G::Apron]);
        assert_eq!(p.garb, Some(G::Apron), "still worn");
        let worn = p
            .bag
            .gear
            .garb
            .and_then(|id| p.bag.get(id))
            .map(|it| it.base);
        assert_eq!(worn, Some(Base::Garb(G::Apron)));
        assert_eq!(p.bag.of(Base::Garb(G::Cloak)).count(), 1);
        assert_eq!(crate::progression::shards(&p.finds), 1, "finds untouched");
        let text = p.to_record().to_text();
        assert!(text.contains("garb.worn=apron") && text.contains("garbs=cloak,apron"));
        let mut back = Progress::from_record(Record::parse(&text));
        back.settle_items();
        assert_eq!(back.to_record().to_text(), text, "round trip");
        // 걸치지 않은 망토를 거둔다(마지막 하나) — 가진 것에서 빠지고 다시 읽어도 그대로.
        let cloak = back.bag.of(Base::Garb(G::Cloak)).next().unwrap().0;
        back.bag.remove(cloak);
        back.part_with(Base::Garb(G::Cloak));
        back.settle_items();
        assert_eq!(back.garbs, vec![G::Apron]);
        let mut again = Progress::from_record(Record::parse(&back.to_record().to_text()));
        again.settle_items();
        assert_eq!(again.garbs, vec![G::Apron]);
        assert_eq!(again.bag.of(Base::Garb(G::Cloak)).count(), 0);
        // 다 거둬 `garbs`가 비어도(키가 없다) 주운 숨은 물건에서 되살아나지 않는다.
        let apron = again.bag.of(Base::Garb(G::Apron)).next().unwrap().0;
        again.garb = None;
        again.settle_items();
        again.bag.remove(apron);
        again.part_with(Base::Garb(G::Apron));
        let text = again.to_record().to_text();
        assert!(!text.contains("garbs="));
        let mut last = Progress::from_record(Record::parse(&text));
        last.settle_items();
        assert!(last.garbs.is_empty() && last.garb.is_none());
        assert_eq!(
            last.bag
                .items
                .iter()
                .filter(|(_, it)| matches!(it.base, Base::Garb(_)))
                .count(),
            0
        );
    }

    /// 0291: 사는 것이 화로의 가게에서 상인에게로 옮겼다 — 가게에서 산 옛 기록(장신구 · 등잔 기름)은 그대로 지니고, 상인의 진열에는
    /// "샀다"로 선다(다시 팔지 않는다). 키(`charm.owned` · `shop.oil`)는 그대로.
    #[test]
    fn an_old_record_with_shop_purchases_keeps_them_and_the_merchant_shows_them_sold() {
        use crate::charms::Id as C;
        use crate::growth::{shelf, Ware};
        let old = "v=1
embers=10
charm.owned=pouch,hunger
charm.worn=pouch,hunger,
shop.oil=1
migrated.sword=1
migrated.v04=1
migrated.v06=1
migrated.ult=1
";
        let mut p = Progress::from_record(Record::parse(old));
        p.settle_items();
        assert!(p.owned.contains(&C::Pouch) && p.owned.contains(&C::Hunger));
        assert!(p.growth.oil);
        let sold: Vec<Ware> = shelf(&p.owned, &p.growth)
            .into_iter()
            .filter(|x| x.2)
            .map(|x| x.0)
            .collect();
        assert_eq!(
            sold,
            [Ware::Charm(C::Pouch), Ware::Charm(C::Hunger), Ware::Oil]
        );
        let text = p.to_record().to_text();
        assert!(text.contains("shop.oil=1"));
        let mut back = Progress::from_record(Record::parse(&text));
        back.settle_items();
        assert_eq!(back.to_record().to_text(), text);
    }

    #[test]
    fn charms_and_opened_chests_survive_the_record() {
        use crate::charms::Id;
        let mut p = Progress::default();
        p.owned = vec![Id::Shell, Id::Ear];
        // 귀는 목걸이 — 첫 칸(0224).
        p.worn = [Some(Id::Ear), None, None];
        p.chests = vec![0, 2];
        p.growth = crate::growth::Growth {
            hp: 2,
            flask: 1,
            heal: 0,
            oil: true,
        };
        let back = Progress::from_record(Record::parse(&p.to_record().to_text()));
        assert_eq!(
            (back.owned.clone(), back.worn, back.chests.clone()),
            (p.owned, p.worn, p.chests)
        );
        assert!(back.has_any());
        assert_eq!(back.stats().parry, 0.04, "the worn charm counts");
        assert_eq!(back.growth, p.growth);
        let base = crate::stats::Stats::default();
        assert_eq!(
            back.stats().max_hp,
            base.max_hp + 20,
            "a saved count of two is still two old points (0158 N0)"
        );
        assert_eq!(
            back.stats().flask,
            base.flask + 2,
            "a core pick and the oil"
        );
    }

    #[test]
    fn an_empty_or_garbage_store_reads_as_a_fresh_start() {
        assert_eq!(
            Progress::from_record(Record::parse("")),
            Progress::default()
        );
        let p = Progress::from_record(Record::parse("\u{0}\u{1}garbage"));
        assert_eq!((p.embers, p.clears, p.run), (0, 0, None));
        assert!(p.owned.is_empty() && p.chests.is_empty());
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn the_native_store_writes_reads_and_wipes_the_file() {
        let dir = std::env::temp_dir().join(format!("knell-save-test-{}", std::process::id()));
        std::env::set_var("KNELL_SAVE_DIR", &dir);
        let mut p = Progress::default();
        p.embers = 7;
        p.run = Some(RunAt {
            rest: 0,
            gate_open: false,
            ..RunAt::default()
        });
        assert!(save(0, &p));
        let got = load(0);
        assert_eq!((got.embers, got.run), (7, p.run));
        // 슬롯 1 = 옛 한 칸 파일 그대로(옮기는 코드 없음, 0066).
        assert!(dir.join("save0.txt").exists());
        // 슬롯마다 따로: 슬롯 3에 쓴 것이 슬롯 1·2에 새지 않는다.
        let other = Progress {
            clears: 2,
            ..Progress::default()
        };
        assert!(save(2, &other));
        assert!(dir.join("save2.txt").exists());
        assert_eq!(load(2).clears, 2);
        assert_eq!(load(0).clears, 0);
        assert_eq!(load(1).summary(), None, "untouched slot is empty");
        let sums = summaries();
        assert!(sums[0].is_some() && sums[1].is_none() && sums[2].is_some());
        // 마지막 슬롯 칸.
        assert_eq!(last_slot(), 0);
        assert!(set_last_slot(2));
        assert_eq!(last_slot(), 2);
        assert!(wipe(0));
        assert!(!load(0).has_any());
        assert_eq!(load(2).clears, 2, "wiping one slot keeps the others");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 0151: 끼운 스킬 둘은 기록에 남는다 — 가장 뒤의 스킬까지 왕복하고, 기록에 없으면(옛 기록) 처음의 둘, 같은 스킬 둘이면 바로잡는다.
    /// 처음의 둘 그대로면 키를 쓰지 않는다(빈 슬롯이 "기록 있음"이 되지 않게). 0158: 끼운 것은 배운 스킬이어야 한다.
    #[test]
    fn worn_skills_round_trip_and_old_records_get_the_first_two() {
        use crate::skills::{Board, Id, Pick, Worn, IDS, START};
        assert_eq!(Progress::default().skills.0, START);
        let last = *IDS.last().unwrap();
        let learned = Progress {
            level: crate::progression::Level {
                life: 5,
                stamina: 1,
                ..Default::default()
            },
            // 여덟을 다 배운 판(쓴 점수 6 — 레벨이 그만큼 있다).
            board: Board {
                rank: [1; crate::skills::N],
                pick: [Pick::A; crate::skills::N],
                ult: crate::skills::ult_ranks([1]),
                ..Board::default()
            },
            ..Progress::default()
        };
        for worn in [[last, Id::Gather], [Id::Cut, Id::Whirl]] {
            let p = Progress {
                skills: Worn(worn),
                ..learned.clone()
            };
            let back = Progress::from_record(Record::parse(&p.to_record().to_text()));
            assert_eq!(back.skills.0, worn);
        }
        let old = Progress::from_record(Record::parse("clears=1\n"));
        assert_eq!(old.skills.0, START);
        let mut twice = learned.to_record();
        twice.set(key::SKILL1, "quake");
        twice.set(key::SKILL2, "quake");
        assert_eq!(
            Progress::from_record(twice).skills.0,
            [Id::Quake, Id::Whirl]
        );
        let text = Progress::default().to_record().to_text();
        assert!(!text.contains("skill.") && !text.contains("ult."), "{text}");
        assert_eq!(Progress::default().summary(), None);
    }

    /// 0158: 기술 판은 스킬마다의 단(`skill.rank.<키>`)·3단의 고르기(`skill.pick.<키>`)·큰 기술의 단(`ult.rank.upend`)으로 남는다.
    /// 처음 그대로인 칸은 쓰지 않고, 모르는 스킬의 키(다음 판의 것)는 그대로 지닌다.
    #[test]
    fn the_skill_board_round_trips_ranks_picks_and_the_ult_rank() {
        use crate::skills::{Board, Id, Pick, Worn};
        let p = Progress {
            level: crate::progression::Level {
                life: 5,
                stamina: 5,
                might: 5,
            },
            // 휘돌이 5·ㄴ, 가로지르기 3·ㄱ, 끌어모으기 2, 땅울림 1, 큰 기술 3 — 쓴 점수 5 + 3 + 2 + 1 + 2 = 13(레벨 15 안).
            board: Board {
                rank: crate::skills::ranks([5, 3, 2, 1]),
                pick: crate::skills::picks([Pick::B]),
                ult: crate::skills::ult_ranks([3]),
                ..Board::default()
            },
            skills: Worn([Id::Quake, Id::Gather]),
            ..Progress::default()
        };
        // 0172: 쟁반 뒤집기 3단은 넷(배움 2 + 두 단) — 스킬 11 + 4 = 15.
        assert_eq!((p.board.spent(), p.skill_points()), (15, 15));
        let mut r = p.to_record();
        let text = r.to_text();
        for line in [
            "skill.rank.whirl=5\n",
            "skill.pick.whirl=b\n",
            "skill.rank.cut=3\n",
            "skill.pick.cut=a\n",
            "skill.rank.gather=2\n",
            "skill.rank.quake=1\n",
            "ult.rank.upend=3\n",
        ] {
            assert!(text.contains(line), "{line:?} in {text}");
        }
        assert!(!text.contains("skill.pick.gather"), "no pick below rank 3");
        r.set("skill.rank.vault", 2);
        r.set("ult.rank.onrush", 2);
        let back = Progress::from_record(Record::parse(&r.to_text()));
        assert_eq!(back.board, p.board);
        assert_eq!(back.skills, p.skills);
        let again = back.to_record();
        assert_eq!(again.num("skill.rank.vault"), Some(2), "unknown keys stay");
        assert_eq!(again.num("ult.rank.onrush"), Some(2));
        // 처음 판으로 돌아가면 키가 지워진다(옛 판으로 읽어도 처음 그대로).
        let mut reset = back.clone();
        reset.board = Board::default();
        let text = reset.to_record().to_text();
        assert!(!text.contains("skill.rank.whirl") && !text.contains("ult.rank.upend"));
    }

    /// 0158: 판의 키가 없는 옛 기록은 처음의 둘 1단·나머지 0단·큰 기술 1단으로 읽히고, 점수는 셈이라 저절로 있다
    /// (총 레벨 + 처음 쓰러뜨린 엘리트 + 핵). 안 배운 스킬이 끼워져 있으면 처음의 둘로.
    /// 0166: 처음의 둘을 값 없이 주던 때의 기록(`migrated.v06`이 없는 것)만 그렇다 — 새 기록은 아무것도 모른 채로 읽힌다.
    /// 0172: 큰 기술(쟁반 뒤집기)도 같다 — `migrated.ult`가 없는 기록만 지닌다.
    #[test]
    fn a_record_without_board_keys_reads_as_the_starters_and_already_has_points() {
        use crate::skills::{Board, Id, START};
        let old = Progress::from_record(Record::parse(
            "v=1\nmigrated.v04=1\nlv.life=2\nlv.might=1\nelites=sanctuary.elite.0,hamlet.elite.1\n\
             core.warden=3\ncore.bellkeeper=1\nskill.1=gather\nskill.2=quake\n",
        ));
        assert_eq!(old.board, Board::default().with_starters().with_upend());
        assert_eq!(old.board.rank, crate::skills::ranks([1, 1]));
        assert_eq!(old.board.ult, crate::skills::ult_ranks([1]));
        assert_eq!(old.ult, crate::skills::Ult::Upend);
        assert_eq!(
            old.skills.0, START,
            "S0 let anything be worn — not learned now"
        );
        // 레벨 3 + 엘리트 2 + 핵 넷(문지기 셋 + 종지기 하나 — 0161: 핵마다 1) = 9, 쓴 것 없음.
        // 0166·0167: 옛 기록의 몫 둘이 더해지고 처음의 둘이 그 둘을 쓴 것으로 — 남은 점수는 그대로 9.
        // 0172: 쟁반 뒤집기도 같은 꼴 — 몫 둘이 더해지고 그것을 배운 값 둘이 쓴 것으로.
        assert_eq!((old.gift, old.ult_gift, old.skill_points()), (2, 2, 13));
        assert_eq!(old.board.left(old.skill_points()), 9);
        // 배운 스킬 하나 + 안 배운 스킬 하나여도 처음의 둘로.
        let half = Progress::from_record(Record::parse("v=1\nskill.1=whirl\nskill.2=gather\n"));
        assert_eq!(half.skills.0, START);
        assert!(!half.board.learned(Id::Gather));
        // 다시 쓰면 깃발이 서고 처음의 둘의 단과 몫이 적힌다 — 다시 읽어도 그대로.
        let text = old.to_record().to_text();
        assert!(text.contains("migrated.v06=1\n") && text.contains("skill.rank.whirl=1\n"));
        assert!(text.contains("skill.gift=2\n"), "{text}");
        assert!(text.contains("migrated.ult=1\n") && text.contains("ult.gift=2\n"));
        assert!(text.contains("ult.rank.upend=1\n"), "{text}");
        let again = Progress::from_record(Record::parse(&text));
        assert_eq!((again.board, again.gift, again.ult_gift), (old.board, 2, 2));
        assert_eq!(again.skill_points(), old.skill_points());
        // 새 기록(깃발이 있다): 아무것도 모르고 점수도 없다(0167) — 끼운 자리는 그대로 두되 빈 칸이다. 몫의 키도 쓰지 않는다.
        let new = Progress::from_record(Record::parse(
            "v=1\nmigrated.v06=1\nmigrated.ult=1\nskill.1=gather\nskill.2=quake\n",
        ));
        assert_eq!(new.board, Board::default());
        assert_eq!(new.skills.0, [Id::Gather, Id::Quake]);
        assert_eq!((new.gift, new.ult_gift, new.skill_points()), (0, 0, 0));
        let text = new.to_record().to_text();
        assert!(!text.contains("skill.gift") && !text.contains("ult.gift"));
        // 0166과 0172 사이의 기록(스킬은 점수로 배우던 때 — 쟁반 뒤집기는 아직 값 없이 가졌다): 스킬은 모르고, 쟁반 뒤집기와
        // 그 몫만 지닌다. 남은 점수는 그대로 0.
        let mid = Progress::from_record(Record::parse("v=1\nmigrated.v06=1\ntut.step=2\n"));
        assert_eq!(
            (mid.board.rank, mid.board.ult),
            ([0; crate::skills::N], crate::skills::ult_ranks([1]))
        );
        assert_eq!((mid.gift, mid.ult_gift), (0, 2));
        assert_eq!(mid.board.left(mid.skill_points()), 0);
        // 손댄 기록의 큰 몫은 둘에서 멈춘다.
        let big = Progress::from_record(Record::parse(
            "v=1\nmigrated.v06=1\nmigrated.ult=1\nskill.gift=99\nult.gift=99\n",
        ));
        assert_eq!(big.skill_points(), 4);
        // 한 번도 쓴 적 없는 슬롯도 새 판이다.
        assert_eq!(
            Progress::from_record(Record::parse("")).board,
            Board::default()
        );
    }

    /// 0167: 튜토리얼에서 지난 걸음 수(`tut.step`)가 기록에 남는다. 빈 슬롯은 처음부터, 이 키가 없는 옛 기록은 아는 만큼
    /// 건너뛴다(레벨을 올려 봤으면 다 지난 것, 아니면 잔불 → 레벨부터). 손댄 큰 수는 "다 지났다"에서 멈춘다.
    #[test]
    fn the_tutorial_step_round_trips_and_old_records_skip_what_they_know() {
        use crate::tutorial::{AFTER_BASICS, DONE};
        assert_eq!(Progress::default().tutorial, 0);
        assert_eq!(Progress::from_record(Record::parse("")).tutorial, 0);
        let p = Progress {
            tutorial: 5,
            ..Progress::default()
        };
        let text = p.to_record().to_text();
        assert!(text.contains("tut.step=5\n"), "{text}");
        assert_eq!(Progress::from_record(Record::parse(&text)).tutorial, 5);
        // 새 판도 0을 적는다 — 다음에 읽을 때 "옛 기록"으로 보이지 않게.
        let fresh = Progress::default().to_record().to_text();
        assert!(fresh.contains("tut.step=0\n"));
        assert_eq!(Progress::from_record(Record::parse(&fresh)).tutorial, 0);
        let old = |text: &str| Progress::from_record(Record::parse(text)).tutorial;
        assert_eq!(old("v=1\nlv.life=2\n"), DONE);
        assert_eq!(old("v=1\nembers=30\n"), AFTER_BASICS);
        assert_eq!(old("v=1\ntut.step=250\n"), DONE);
    }

    /// 0171: 깨어나는 첫 장면과 꺼진 화로는 새 기록의 것 — 새 판은 "아직"을 적어 두고(다음에 읽을 때 옛 기록으로 보이지 않게),
    /// 이 키가 없는 옛 기록(이미 걷던 방랑자)은 본 것·붙인 것으로 읽는다. 한 번 적히면 그대로 오간다.
    #[test]
    fn waking_and_the_cold_hearth_belong_to_new_records() {
        let fresh = Progress::default();
        assert!(!fresh.woke && !fresh.lit);
        let text = fresh.to_record().to_text();
        assert!(
            text.contains("woke=0\n") && text.contains("hearth.lit=0\n"),
            "{text}"
        );
        let back = Progress::from_record(Record::parse(&text));
        assert!(!back.woke && !back.lit, "still a new record after a save");
        let old = Progress::from_record(Record::parse("v=1\nembers=30\n"));
        assert!(old.woke && old.lit, "an old record already walked");
        let empty = Progress::from_record(Record::parse(""));
        assert!(!empty.woke && !empty.lit, "an empty slot is new");
        let seen = Progress {
            woke: true,
            ..Progress::default()
        };
        let back = Progress::from_record(Record::parse(&seen.to_record().to_text()));
        assert!(back.woke && !back.lit, "woke up, the hearth still cold");
    }

    /// 0262: 서막 숲은 새 기록의 것 — 새 판은 "아직"을 적고, 키가 없으면 깨어났나를 따른다: 옛 기록(키 없는 판)과 깨어난 뒤 이 키 전의
    /// 끝을 본 기록(0392 3절 6): 새 기록 · 옛 기록에는 줄이 없고(읽으면 거짓), 본 기록만 `ended=1`로 오간다.
    #[test]
    fn the_ending_seen_is_one_line_only_on_records_that_saw_it() {
        let fresh = Progress::default();
        assert!(!fresh.ended);
        assert!(!fresh.to_record().to_text().contains("ended"));
        let mut seen = Progress {
            ended: true,
            ..Progress::default()
        };
        let text = seen.to_record().to_text();
        assert!(text.contains("ended=1\n"), "{text}");
        assert!(Progress::from_record(Record::parse(&text)).ended);
        // 옛 기록(줄이 없다)은 보지 않은 것이다 — 다른 칸은 그대로 읽힌다.
        let old = Progress::from_record(Record::parse("v=1\nembers=7\n"));
        assert!(!old.ended && old.embers == 7);
        seen.ended = false;
        assert!(!seen.to_record().to_text().contains("ended"));
    }

    /// 판이 쓴 기록(`woke=1`)은 숲을 지난 것, 깨어나다 만 기록(`woke=0`)과 빈 슬롯은 아직. 깨어났지만 숲을 다 지나지 않은 판은 `woke=1`·
    /// `prologue=0` 그대로 오간다(다시 열면 깨어나는 장면 없이 숲에서).
    #[test]
    fn the_prologue_belongs_to_new_records_and_follows_waking_when_missing() {
        let fresh = Progress::default();
        assert!(!fresh.prologue);
        assert!(fresh.to_record().to_text().contains("prologue=0\n"));
        let read = |t: &str| Progress::from_record(Record::parse(t)).prologue;
        assert!(
            read("v=1\nembers=30\n"),
            "an old record never sees the wood"
        );
        assert!(read("v=1\nwoke=1\n"), "woke before this key: past the wood");
        assert!(!read("v=1\nwoke=0\n"));
        assert!(!read(""), "an empty slot is new");
        let half = Progress {
            woke: true,
            ..Progress::default()
        };
        let back = Progress::from_record(Record::parse(&half.to_record().to_text()));
        assert!(back.woke && !back.prologue, "woke in the wood, not out yet");
    }

    /// 0158: 손댄 기록 — 범위 밖의 단은 범위 안으로, 이상한 고르기는 ㄱ,
    /// 가진 점수보다 많이 쓴 판은 통째로 처음으로(터지지 않는다 — 점수는 남아 있다).
    #[test]
    fn a_hand_edited_board_is_clamped_or_ignored() {
        use crate::skills::{Board, Pick, MAX_RANK};
        let rich = "lv.life=5\nlv.stamina=5\nlv.might=5\n";
        let odd = Progress::from_record(Record::parse(&format!(
            "{rich}skill.rank.quake=99\nskill.rank.whirl=0\nskill.rank.gather=x\nult.rank.upend=0\n\
             skill.pick.quake=zzz\nskill.pick.cut=b\nskill.1=quake\nskill.2=cut\n"
        )));
        assert_eq!(odd.board.rank, crate::skills::ranks([0, 0, 0, MAX_RANK]));
        assert_eq!(
            odd.board.ult,
            crate::skills::ult_ranks([]),
            "0172: not given"
        );
        assert_eq!(
            odd.board.pick,
            [Pick::A; crate::skills::N],
            "{:?}",
            odd.board
        );
        assert_eq!(
            odd.skills.0[0],
            crate::skills::Id::Quake,
            "learned: stays worn"
        );
        // 큰 기술의 큰 수도 세 단에서 멈춘다.
        let ult = Progress::from_record(Record::parse(&format!("{rich}ult.rank.upend=250\n")));
        assert_eq!(ult.board.ult[0], crate::skills::ULT_MAX_RANK);
        // 점수가 모자란 기록에 끝 단들 → 처음 판. 끼운 자리는 그대로지만 배운 것이 없어 빈 칸이다(0166).
        let broke = Progress::from_record(Record::parse(
            "skill.rank.whirl=5\nskill.rank.cut=5\nskill.rank.gather=5\nskill.rank.quake=5\n\
             ult.rank.upend=3\nskill.pick.whirl=b\nskill.1=quake\nskill.2=gather\n",
        ));
        assert_eq!(broke.board, Board::default());
        assert!(broke.skills.0.iter().all(|&id| !broke.board.learned(id)));
        let l = broke.board.loadout(broke.skills.0, broke.ult);
        assert_eq!(l.slots.map(|s| s.rank), [0, 0], "empty slots");
        assert_eq!(broke.skill_points(), 0);
    }

    /// 0158 G2: 새 스킬 넷의 단·고르기(`skill.rank.brace` …)와 큰 기술 둘의 단(`ult.rank.flurry`·`ult.rank.line`), 끼운 큰 기술
    /// (`ult.worn`)이 기록에 남는다. 쟁반 뒤집기를 끼웠으면 키를 쓰지 않는다. 안 배운 큰 기술이 끼워진 기록은 배운 것 가운데
    /// 첫째로(0172 — 하나도 안 배웠으면 자리의 이름만 남는다: 그 단은 0이다).
    #[test]
    fn the_g2_skills_and_the_worn_great_skill_round_trip() {
        use crate::skills::{Board, Id, Pick, Ult, Worn};
        let mut board = Board::default();
        // 버팀 3·ㄴ(3) + 되울림 5·ㄱ(5) + 던지기 1(1) + 잔불 흩기 2(2) + 몰아치기 2단(3) + 한 줄기 1단(2) = 16,
        // 0172: 쟁반 뒤집기 1단도 배운 값 2 — 18.
        for (id, rank, pick) in [
            (Id::Brace, 3, Pick::B),
            (Id::Echo, 5, Pick::A),
            (Id::Throw, 1, Pick::A),
            (Id::Embers, 2, Pick::A),
        ] {
            board.rank[id.index()] = rank;
            board.pick[id.index()] = pick;
        }
        board.ult = crate::skills::ult_ranks([1, 2, 1]);
        let p = Progress {
            level: crate::progression::Level {
                life: 5,
                stamina: 5,
                might: 5,
            },
            elites: vec!["a".into(), "b".into(), "c".into()],
            board,
            skills: Worn([Id::Echo, Id::Brace]),
            ult: Ult::Flurry,
            ..Progress::default()
        };
        assert_eq!((p.board.spent(), p.skill_points()), (18, 18));
        let text = p.to_record().to_text();
        for line in [
            "skill.rank.brace=3\n",
            "skill.pick.brace=b\n",
            "skill.rank.echo=5\n",
            "skill.pick.echo=a\n",
            "skill.rank.throw=1\n",
            "skill.rank.embers=2\n",
            "ult.rank.flurry=2\n",
            "ult.rank.line=1\n",
            "ult.worn=flurry\n",
            "skill.1=echo\n",
            "skill.2=brace\n",
        ] {
            assert!(text.contains(line), "{line:?} in {text}");
        }
        assert!(text.contains("ult.rank.upend=1\n"), "0172: a learned rank");
        let back = Progress::from_record(Record::parse(&text));
        assert_eq!(
            (back.board, back.skills, back.ult),
            (p.board, p.skills, p.ult)
        );
        // 쟁반 뒤집기를 끼우면 키가 지워진다.
        let mut upend = back.clone();
        upend.ult = Ult::Upend;
        assert!(!upend.to_record().to_text().contains("ult.worn"));
        // 안 배운 큰 기술이 끼워진 기록 → 배운 것 가운데 첫째(여기서는 몰아치기뿐).
        let odd = Progress::from_record(Record::parse(
            "lv.life=5\nlv.stamina=5\nskill.rank.whirl=5\nskill.rank.cut=3\nult.rank.flurry=1\nult.worn=line\n",
        ));
        assert_eq!(
            (odd.board.ult, odd.ult),
            (crate::skills::ult_ranks([0, 1]), Ult::Flurry)
        );
        // 하나도 안 배웠으면 자리의 이름만 — 모르는 값은 쟁반 뒤집기 자리로. 어느 쪽이든 월드에 가는 단은 0이다.
        for (worn, want) in [("line", Ult::Line), ("zzz", Ult::Upend)] {
            let none =
                Progress::from_record(Record::parse(&format!("lv.life=3\nult.worn={worn}\n")));
            assert_eq!(none.ult, want, "{worn}");
            assert_eq!(none.board.loadout(none.skills.0, none.ult).ult, 0);
        }
        // G0·G1이 쓴 기록(스킬 넷 + 쟁반 뒤집기의 단)은 그대로 읽힌다 — 새 칸은 0단, 끼운 큰 기술은 쟁반 뒤집기.
        let g1 = Progress::from_record(Record::parse(
            "lv.life=5\nlv.stamina=5\nlv.might=5\nskill.rank.whirl=5\nskill.pick.whirl=b\nskill.rank.cut=3\n\
             skill.pick.cut=a\nskill.rank.gather=2\nskill.rank.quake=1\nult.rank.upend=3\nskill.1=quake\nskill.2=gather\n",
        ));
        assert_eq!(g1.board.rank, crate::skills::ranks([5, 3, 2, 1]));
        assert_eq!(g1.board.pick[..2], [Pick::B, Pick::A]);
        assert_eq!(
            (g1.board.ult, g1.ult),
            (crate::skills::ult_ranks([3]), Ult::Upend)
        );
        assert_eq!(g1.skills.0, [Id::Quake, Id::Gather]);
        // 0172: 쟁반 뒤집기 3단 = 넷(배움 2 + 두 단) — 스킬 11 + 4 = 15(레벨 15로 딱 맞는다).
        assert_eq!(g1.board.spent(), 15);
    }

    #[test]
    fn the_last_slot_cell_falls_back_to_slot_one_and_weapons_round_trip() {
        assert_eq!(parse_slot(""), 0, "no cell yet = the old single record");
        assert_eq!(parse_slot("2"), 2);
        assert_eq!(parse_slot("7"), 0, "out of range");
        assert_eq!(parse_slot(" 1\n"), 1);
        // 가장 큰 값까지 왕복(KB: 범위를 자르는 코드는 새 값에서 조용히 틀린다).
        for w in crate::weapons::IDS {
            let p = Progress {
                weapon: Some(w),
                ..Progress::default()
            };
            let back = Progress::from_record(Record::parse(&p.to_record().to_text()));
            assert_eq!(back.weapon, Some(w));
        }
        // 무기만 바꾼 슬롯은 "기록 있음"이 아니다(빈 슬롯 그대로).
        let only_weapon = Progress {
            weapon: Some(crate::weapons::Id::Staff),
            ..Progress::default()
        };
        assert_eq!(only_weapon.summary(), None);
        let some = Progress {
            clears: 1,
            embers: 9,
            owned: vec![crate::charms::Id::Ear],
            ..Progress::default()
        };
        // 요약은 장 · 시간만(0081 — 지역은 장에서 정해진다), 완주·잔불·장신구 수는 뺐다.
        assert_eq!(
            some.summary(),
            Some(Summary {
                stage: None,
                play: 0
            })
        );
        // 플레이 시간은 기록에 남고(키 `play`), 시간만 있어도 "기록 있음"이다.
        let played = Progress {
            play: 3725,
            ..Progress::default()
        };
        let back = Progress::from_record(Record::parse(&played.to_record().to_text()));
        assert_eq!(back.play, 3725);
        assert_eq!(back.summary().map(|m| m.play), Some(3725));
        assert_eq!(play_hm(3725), (1, 2));
        assert_eq!(play_hm(59), (0, 0));
        // 지역은 마지막으로 쉰 쉼터의 것(옛 요약은 늘 "1장 · 성소"였다).
        let resting = Progress {
            play: 60,
            run: Some(RunAt {
                stage: 3,
                ..RunAt::default()
            }),
            ..Progress::default()
        };
        assert_eq!(resting.summary().and_then(|m| m.stage), Some(3));
    }

    /// 0290: 같은 무기 둘은 기록에 남는다 — 키는 그대로(`weapon` · `weapon.sub` · `gear.main` · `gear.sub`), 두 칸이 다른 아이템을
    /// 가리킨다. 그 바탕의 아이템이 하나뿐인 기록(손으로 고쳤거나 0290 전에 월드가 버리던 "주무기와 같은 보조무기")은 보조무기 칸이 빈다.
    #[test]
    fn the_same_weapon_twice_round_trips_and_one_item_cannot_hold_both_slots() {
        use crate::items::{Base, Item};
        use crate::weapons::Id;
        let mut p = Progress::default();
        p.weapons = vec![Id::Daggers];
        (p.weapon, p.sub) = (Some(Id::Daggers), Some(Id::Daggers));
        p.bag.add(Item::plain(Base::Weapon(Id::Daggers)));
        p.bag.add(Item::plain(Base::Weapon(Id::Daggers)));
        p.settle_items();
        let (a, b) = (p.bag.gear.main, p.bag.gear.sub);
        assert!(a.is_some() && b.is_some() && a != b);
        let back = Progress::from_record(Record::parse(&p.to_record().to_text()));
        assert_eq!(
            (back.weapon, back.sub),
            (Some(Id::Daggers), Some(Id::Daggers))
        );
        assert_eq!((back.bag.gear.main, back.bag.gear.sub), (a, b));
        // 한 자루뿐: 보조무기 칸이 빈다(가진 무기 · 아이템은 그대로).
        let old = "weapon=daggers\nweapon.sub=daggers\nweapons=daggers\n";
        let back = Progress::from_record(Record::parse(old));
        assert_eq!((back.weapon, back.sub), (Some(Id::Daggers), None));
        assert_eq!(back.weapons, vec![Id::Daggers]);
        assert_eq!(back.bag.of(Base::Weapon(Id::Daggers)).count(), 1);
    }

    /// 0223: 가진 방패·든 방패·부무기는 기록에 남는다 — 가지지 않은 방패는 든 것으로 읽지 않고, 없으면 키를 쓰지 않는다.
    #[test]
    fn shields_and_the_off_weapon_round_trip() {
        use crate::shield::Id;
        let mut p = Progress::default();
        let text = p.to_record().to_text();
        assert!(
            !text.contains("shield") && !text.contains("weapon.sub"),
            "{text}"
        );
        p.shields = vec![Id::Pilgrim];
        p.shield = Some(Id::Pilgrim);
        let back = Progress::from_record(Record::parse(&p.to_record().to_text()));
        assert_eq!(back.shields, vec![Id::Pilgrim]);
        assert_eq!((back.shield, back.sub), (Some(Id::Pilgrim), None));
        // 0224: 방패는 보조무기 칸에 든다 — 그 칸에 무기가 있는 (옛) 기록은 방패를 내린다(가진 것에는 남는다).
        p.sub = Some(crate::weapons::Id::Crossbow);
        let back = Progress::from_record(Record::parse(&p.to_record().to_text()));
        assert_eq!(back.shields, vec![Id::Pilgrim]);
        assert_eq!(back.shield, None);
        assert_eq!(back.sub, Some(crate::weapons::Id::Crossbow));
        let stray = Progress::from_record(Record::parse("shield.worn=pilgrim\n"));
        assert_eq!(stray.shield, None, "a shield you do not own is not worn");
    }

    /// 0272 1b: 보조특성은 **보조무기 슬롯에 멘 종류의 것만** 먹는다 — 손에 든 무기의 것은 아니고, 바꿔 들면 맞바뀐다.
    /// 슬롯에 방패가 있거나 비었으면 없다. 어느 것도 받는 피해 · 패링 판정 시간 · 회피 기력을 바꾸지 않는다(랩 값까지).
    #[test]
    fn a_sub_trait_applies_only_in_the_sub_slot_and_swaps_with_the_weapons() {
        use crate::weapons::{Id as W, SUB_AIL, SUB_HEAL, SUB_REGEN, SUB_SKILL_CD};
        let arm = |main: W, sub: Option<W>| {
            let mut p = Progress {
                weapon: Some(main),
                sub,
                ..Default::default()
            };
            p.settle_items();
            p
        };
        let none = arm(W::Sword, None).stats();
        assert_eq!(none, crate::stats::Stats::default());
        assert_eq!(arm(W::Sword, None).sub_trait(), None);
        // 검을 들고 망치를 멨다: 망치의 것(등잔 회복량 — 0274 ②)만 — 검의 것(기력 회복)은 없다.
        let a = arm(W::Sword, Some(W::Hammer)).stats();
        assert_eq!((a.heal, a.stamina_regen), (SUB_HEAL, 1.0));
        // 바꿔 들었다(망치를 들고 검을 멨다): 맞바뀐다.
        let b = arm(W::Hammer, Some(W::Sword)).stats();
        assert_eq!((b.heal, b.stamina_regen), (0, SUB_REGEN));
        // 지팡이 = 속성 게이지 · 활 = 스킬 쿨타임 · 쇠뇌 = 숫자 없음(등에서 장전 — 월드의 규칙).
        assert_eq!(arm(W::Sword, Some(W::Staff)).stats().ail, SUB_AIL);
        assert_eq!(arm(W::Sword, Some(W::Bow)).stats().skill_cd, SUB_SKILL_CD);
        assert_eq!(arm(W::Sword, Some(W::Crossbow)).stats(), none);
        assert!(
            arm(W::Sword, Some(W::Crossbow))
                .sub_trait()
                .unwrap()
                .stowed_reload
        );
        // 주무기로 든 것만으로는 아무것도 없다(종류마다).
        for w in crate::weapons::IDS {
            assert_eq!(arm(w, None).stats(), none, "{w:?} in hand");
        }
        // 슬롯에 방패(0224 — 하나만): 방패의 몫은 막기, 무기의 보조특성은 없다. 맨손을 멘 것(0290)은 맨손의 보조특성(자세 피해).
        let mut shielded = arm(W::Sword, Some(W::Hammer));
        shielded.shield = Some(crate::shield::Id::Pilgrim);
        assert_eq!(shielded.sub_trait(), None);
        assert_eq!(
            arm(W::Sword, Some(W::Fists)).stats().poise,
            crate::weapons::SUB_POISE
        );
        // 방어는 손이다(0095 원칙 2): 어느 종류를 메도 받는 피해 · 패링 판정 시간 · 회피 기력 · 맞을 때의 밀림과 휘청임은 그대로.
        let t = crate::tuning::Tuning::default();
        use crate::tuning::P;
        for sub in crate::weapons::IDS {
            let s = arm(W::Sword, Some(sub)).stats();
            assert_eq!((s.taken, s.parry, s.dodge_cost), (0, 0.0, 1.0), "{sub:?}");
            let bent = s.tune(&t);
            for p in [
                P::ParryWindow,
                P::ParryTime,
                P::StaminaDodge,
                P::DodgeTime,
                P::HitKnock,
                P::HitStun,
            ] {
                assert_eq!(bent[p], t[p], "{sub:?}: {p:?}");
            }
        }
    }

    /// 0223 V4b: 옛 기록(아이템 줄이 없다)의 무기·방패·장신구는 보통 아이템 하나씩으로 옮겨지고, 다시 써도 그대로다. 새 기록은 아이템
    /// 줄을 쓰지 않는다(빈 슬롯이 "기록 있음"이 되지 않게). 낀 아이템의 옵션은 능력치에 든다.
    #[test]
    fn old_records_gain_plain_items_and_worn_affixes_reach_the_stats() {
        use crate::items::{Affix, Base, Item, Rarity, Stat};
        use crate::weapons::Id as W;
        let old = "v=1\nclears=2\nweapons=sword,hammer\nweapon=sword\nweapon.sub=hammer\n\
                   shields=pilgrim\nshield.worn=pilgrim\ncharm.owned=ear\ncharm.worn=ear,,\n";
        let p = Progress::from_record(Record::parse(old));
        assert_eq!(p.bag.items.len(), 4);
        assert!(p.bag.items.iter().all(|(_, it)| it.rarity == Rarity::Plain));
        // 보조무기 칸의 무기가 남고 방패는 내려진다(0224) — 아이템은 넷 그대로.
        assert!(
            p.bag.gear.main.is_some() && p.bag.gear.sub.is_some() && p.bag.gear.shield.is_none()
        );
        let text = p.to_record().to_text();
        assert!(text.contains("item.0=") && text.contains("gear.main="));
        let back = Progress::from_record(Record::parse(&text));
        assert_eq!(back.bag, p.bag);
        assert!(!Progress::default().to_record().to_text().contains("item."));
        // 든 검에 "주는 피해" 줄이 붙으면 능력치에 든다 — 부무기(망치)의 옵션은 들기 전에는 아니다.
        let mut p = p;
        let plain = p.stats();
        let with = |base, stat| Item {
            base,
            rarity: Rarity::Sturdy,
            affixes: [Some(Affix { stat, tier: 2 }), None],
        };
        let sword = p.bag.add(with(Base::Weapon(W::Sword), Stat::Dmg));
        let hammer = p.bag.add(with(Base::Weapon(W::Hammer), Stat::Heavy));
        p.bag.gear.main = Some(sword);
        p.bag.gear.sub = Some(hammer);
        p.settle_items();
        assert_eq!(
            (p.bag.gear.main, p.bag.gear.sub),
            (Some(sword), Some(hammer))
        );
        let st = p.stats();
        let more = Stat::Dmg.value(2) as i32;
        assert_eq!((st.dmg, st.heavy_dmg), (plain.dmg + more, plain.heavy_dmg));
    }

    /// 0266: 하나뿐인 망치를 팔면 가진 바탕에서 빠진다 — 저장 앞의 맞추기가 보통 망치를 다시 만들지 않고, 도감은 가졌던 것으로 기억한다.
    /// 같은 바탕이 남아 있으면 아무 일도 없다.
    #[test]
    fn parting_with_the_last_of_a_base_forgets_it_but_the_codex_remembers() {
        use crate::items::Base;
        use crate::weapons::Id as W;
        let mut p = Progress {
            weapons: vec![W::Sword, W::Hammer],
            weapon: Some(W::Sword),
            ..Progress::default()
        };
        p.settle_items();
        let hammer = p.bag.of(Base::Weapon(W::Hammer)).next().unwrap().0;
        let it = p.bag.remove(hammer).unwrap();
        p.part_with(it.base);
        p.settle_items();
        assert_eq!(p.weapons, vec![W::Sword]);
        assert!(
            p.bag.of(Base::Weapon(W::Hammer)).next().is_none(),
            "not made again"
        );
        assert_eq!(p.codex_had, vec!["weapon.hammer".to_string()]);
        // 검의 여벌을 팔아도 검은 남는다.
        let spare = p.bag.add(crate::items::Item::plain(Base::Weapon(W::Sword)));
        p.bag.remove(spare);
        p.part_with(Base::Weapon(W::Sword));
        assert_eq!(p.weapons, vec![W::Sword]);
        let back = Progress::from_record(p.to_record());
        assert_eq!(back.codex_had, p.codex_had);
    }

    /// 0223 V3: 부무기 칸에 끼운 스킬 둘은 기록 `skill.sub.1`·`skill.sub.2`에 남는다 — 처음의 둘이면 쓰지 않는다. 주무기의 칸과는 따로다.
    #[test]
    fn the_off_weapon_skill_slots_round_trip_apart_from_the_main_ones() {
        use crate::skills::{Id, Worn, START};
        let p = Progress {
            skills: Worn([Id::Swallow, Id::Bash]),
            sub_skills: Worn([Id::Quake, Id::Brace]),
            ..Progress::default()
        };
        let text = p.to_record().to_text();
        assert!(text.contains("skill.sub.1=quake") && text.contains("skill.sub.2=brace"));
        let back = Progress::from_record(Record::parse(&text));
        assert_eq!(back.sub_skills.0, [Id::Quake, Id::Brace]);
        let plain = Progress::default().to_record().to_text();
        assert!(!plain.contains("skill.sub"));
        assert_eq!(
            Progress::from_record(Record::parse("v=1\n")).sub_skills.0,
            START
        );
    }

    /// 0272: 판을 종류로 가르고 이름을 바꿔도 기록은 그대로다 — 기록에는 스킬마다의 단만 있고 판에 쓴 점수는 거기서 다시 센다.
    /// 옛 "원거리" 판에서 산 것이 든 기록(가르기 전의 글 그대로)을 읽으면: 산 단·고르기·끼운 칸이 그대로고, 산 칸은 모두 어느 판에든
    /// 서며(쇠뇌 또는 활 — 못 서는 칸은 `drop_unseated`가 점수로 돌려주는데 여기에는 없다), 쓴 점수는 가진 점수 안이다.
    /// 다시 적으면 같은 줄이 나온다.
    #[test]
    fn an_old_record_with_ranged_plate_purchases_stays_seated_after_the_split() {
        use crate::plates::{self, Plate};
        use crate::progression::Vein;
        use crate::skills::{Entry, Id, Pick, Ult, ENTRIES};
        use crate::weapons::Class;
        // 옛 원거리 판(서리 · 뿌리 + 한 줄기)에서 산 것: 끌어모으기 2 · 되울림 1 · 잔불 흩기 2 · 뿌리 솟기 1 · 눈발 3(ㄴ) · 뿌리 덫 2 ·
        // 결 둘(서리 · 뿌리) · 한 줄기 1단(2점) = 15점, 가진 점수 = 레벨 15.
        let old = "v=1\nmigrated.v04=1\nmigrated.v06=1\nmigrated.ult=1\nmigrated.sword=1\nplay=1\n\
                   lv.life=5\nlv.stamina=5\nlv.might=5\nweapons=sword,crossbow,bow\nweapon=crossbow\nweapon.sub=bow\n\
                   skill.rank.gather=2\nskill.rank.echo=1\nskill.rank.embers=2\nskill.rank.roots=1\n\
                   skill.rank.snow=3\nskill.pick.snow=b\nskill.rank.snare=2\nult.rank.line=1\nult.worn=line\n\
                   tree.veins=root,frost\nskill.1=embers\nskill.2=snare\nskill.sub.1=roots\nskill.sub.2=snow\n";
        let p = Progress::from_record(Record::parse(old));
        let bought = [
            (Id::Gather, 2),
            (Id::Echo, 1),
            (Id::Embers, 2),
            (Id::Roots, 1),
            (Id::Snow, 3),
            (Id::Snare, 2),
        ];
        for (id, rank) in bought {
            assert_eq!(p.board.rank[id.index()], rank, "{id:?} keeps its rank");
        }
        assert_eq!(p.board.pick[Id::Snow.index()], Pick::B);
        assert_eq!(p.board.rank(Entry::Ult(Ult::Line)), 1);
        assert!(p.board.cells.veined(Vein::Root) && p.board.cells.veined(Vein::Frost));
        assert_eq!(
            (p.board.spent(), p.skill_points()),
            (15, 15),
            "nothing refunded"
        );
        assert_eq!(p.ult, Ult::Line);
        assert_eq!(p.skills.0, [Id::Embers, Id::Snare]);
        assert_eq!(p.sub_skills.0, [Id::Roots, Id::Snow]);
        // 산 칸은 모두 어느 판에든 선다 — 옛 원거리 판의 스킬은 쇠뇌 판이나 활 판에.
        let (xbow, bow) = (Plate::Class(Class::Crossbow), Plate::Class(Class::Bow));
        for e in ENTRIES {
            assert!(p.board.rank(e) == 0 || plates::stands(e), "{e:?} is seated");
        }
        for (id, _) in bought {
            let e = Entry::Skill(id);
            assert!(
                xbow.has(e) || bow.has(e),
                "{id:?} on the crossbow or the bow"
            );
        }
        // 판에 쓴 점수는 단에서 다시 센다: 쇠뇌 = 끌어모으기 2 + 되울림 1 + 잔불 흩기 2 + 한 줄기 2, 활 = 끌어모으기 2 + 되울림 1 +
        // 뿌리 솟기 1 + 눈발 3 + 뿌리 덫 2 + 결 둘.
        assert_eq!((xbow.spent(&p.board), bow.spent(&p.board)), (7, 11));
        // 다시 적어도 같은 줄(키 이름은 바뀌지 않았다).
        let text = p.to_record().to_text();
        for line in [
            "skill.rank.gather=2\n",
            "skill.rank.embers=2\n",
            "skill.rank.snow=3\n",
            "skill.pick.snow=b\n",
            "skill.rank.snare=2\n",
            "ult.rank.line=1\n",
            "ult.worn=line\n",
            "skill.1=embers\n",
            "skill.2=snare\n",
            "skill.sub.1=roots\n",
            "skill.sub.2=snow\n",
        ] {
            assert!(text.contains(line), "{line:?} in {text}");
        }
        let again = Progress::from_record(Record::parse(&text));
        assert_eq!(
            (again.board, again.skills, again.sub_skills),
            (p.board, p.skills, p.sub_skills)
        );
        // 가진 점수보다 많이 쓴 기록(손댄 기록)도 돌려받거나 앉는다 — 쓴 점수가 가진 점수를 넘지 않는다.
        let over = Progress::from_record(Record::parse(&old.replace("lv.might=5", "lv.might=1")));
        assert!(over.board.spent() <= over.skill_points());
        for e in ENTRIES {
            assert!(over.board.rank(e) == 0 || plates::stands(e), "{e:?}");
        }
    }

    /// 0176: 걸친 덧옷은 기록 `garb.worn`에 남고, 가진 덧옷(주운 숨은 물건)이 아니면 벗은 채로 읽는다. 안 걸쳤으면 키를 쓰지 않는다.
    #[test]
    fn the_worn_garment_round_trips_only_when_owned() {
        use crate::garb::Id;
        let mut p = Progress::from_record(Record::parse(""));
        assert_eq!(p.garb, None);
        assert!(!p.to_record().to_text().contains("garb.worn"));
        p.finds = vec!["sanctuary.garb.1".to_string()];
        p.garb = Some(Id::Bark);
        let back = Progress::from_record(Record::parse(&p.to_record().to_text()));
        assert_eq!(back.garb, Some(Id::Bark));
        assert!(back.stats().knock < 1.0, "the worn garment counts");
        assert_eq!(back.stats_without_charms().knock, 1.0);
        let stray = Progress::from_record(Record::parse("garb.worn=bark\n"));
        assert_eq!(stray.garb, None, "not owned — not worn");
    }

    /// 0392 12절 1: 기록에는 놓지 못한 실의 마디의 상태가 없다 — 펴진 마디는 월드가 드는 판의 것이라(`World::holdfast`) 쉬기 ·
    /// 쓰러짐 뒤에는 남고 그만두고 이어 하면 넷이 다시 쥔다(`stage::tests::unfolded_knots_outlast_a_rest_and_a_fall_but_not_the_run`).
    /// 가득 찬 기록의 키 가운데 이 문지기를 말하는 것은 이긴 수(`core.hold`) 하나뿐이다 — 마디 · 칸 · 쥠의 키를 만들면 여기서 걸린다.
    #[test]
    fn the_record_knows_nothing_of_the_knots() {
        let keys: Vec<&str> = include_str!("save_fixture.txt")
            .lines()
            .filter_map(|l| l.split('=').next())
            .collect();
        assert!(keys.len() > 100, "the fixture lists every key");
        let about: Vec<&str> = keys
            .iter()
            .copied()
            .filter(|k| k.contains("hold") || k.contains("grip") || k.contains("unfold"))
            .collect();
        assert_eq!(about, ["core.hold"]);
        assert!(!keys.iter().any(|k| k.starts_with("run.knot")));
    }

    /// 0251 R8: 기록 한 번에 왕복 — 모든 칸이 기본값이 아닌 기록이 한 번 읽고 쓰면 고정점이다(같은 기록을 다시 읽고 쓰면 그대로).
    /// 칸마다의 왕복 시험(위)은 그 칸을 만든 날 쓴 것이라, "새 칸을 쓰기에만 더하고 읽기에는 잊은" 경우를 잡지 못했다.
    /// 아래의 풀어 쓰기(`let Progress { … } = …`)는 `..` 없이 모든 칸의 이름을 부른다 — 칸을 더하면 이 시험부터 컴파일이 깨지고,
    /// 새 칸을 여기 채워 넣어야 한다(기본값이면 아래 `assert_ne!`가 깨진다).
    /// 0278 R18 · R19: 모든 칸이 찬 기록(무기 열하나 · 장신구 열 · 방패 · 덧옷 · 무기마다 벼린 단 · 스킬 단과 고르기 · 궁극기 ·
    /// 주/부무기와 그 스킬 칸)이 쓰는 글이 고정 파일과 바이트까지 같다 — 무기 · 종류의 글과 목록을 표의 줄로 옮겨도 기록 키(무기 키 ·
    /// 장신구 키 · 스킬 키 …)와 차례는 그대로. 일부러 기록을 바꿨으면 `SAVE_FIXTURE_WRITE=1 cargo test save_fixture`로 다시 쓴다.
    #[test]
    fn a_full_record_matches_the_save_fixture() {
        use crate::skills::{Pick, Ult, Worn};
        use crate::weapons::{Id as W, IDS};
        const FILE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/save_fixture.txt");
        let mut p = Progress {
            embers: 4321,
            cores: 3,
            bell_cores: 3,
            moss_cores: 3,
            overseer_cores: 1,
            owned: crate::charms::TABLE.iter().map(|d| d.id).collect(),
            shields: crate::shield::TABLE.iter().map(|d| d.id).collect(),
            weapons: IDS.into_iter().filter(|&w| w != W::Fists).collect(),
            weapon: Some(W::Wand),
            sub: Some(W::Greatsword),
            finds: crate::garb::TABLE
                .iter()
                .filter(|d| !d.find.is_empty())
                .map(|d| d.find.to_string())
                .chain((0..30).map(|n| format!("sanctuary.stone.{n}")))
                .collect(),
            gift: crate::skills::GIFT_POINTS,
            elites: (0..40).map(|n| format!("sanctuary.elite.{n}")).collect(),
            level: crate::progression::Level {
                life: 5,
                stamina: 5,
                might: 5,
            },
            codex_had: IDS.iter().map(|w| format!("weapon.{}", w.key())).collect(),
            skills: Worn([crate::skills::Id::Hex, crate::skills::Id::Blight]),
            sub_skills: Worn([crate::skills::Id::Sunder, crate::skills::Id::Sear]),
            ult: Ult::Price,
            garb: Some(crate::garb::Id::Apron),
            stock: vec![crate::merchant::Ware {
                region: 2,
                sold: true,
                item: crate::items::Item::plain(crate::items::Base::Garb(crate::garb::Id::Bark)),
            }],
            woke: true,
            lit: true,
            prologue: true,
            ended: true,
            ..Progress::default()
        };
        // 판마다 살 수 있는 것을 차례로 산다(줄은 그 판에 쓴 포인트로 열린다) — 종류마다의 판 · 스킬 단 · 궁극기가 기록에 든다.
        let total = p.skill_points();
        for _ in 0..4 {
            for plate in crate::plates::PLATES {
                for i in plate.entries() {
                    crate::plates::buy_on(plate, &mut p.board, crate::skills::ENTRIES[i], total);
                }
            }
        }
        for (i, id) in crate::skills::IDS.into_iter().enumerate() {
            p.board.pick[id.index()] = if i % 2 == 0 { Pick::A } else { Pick::B };
        }
        p.worn = [
            Some(crate::charms::TABLE[0].id),
            Some(crate::charms::TABLE[1].id),
            Some(crate::charms::TABLE[2].id),
        ];
        p.settle_items();
        let text = Progress::from_record(Record::parse(&p.to_record().to_text()))
            .to_record()
            .to_text();
        if std::env::var("SAVE_FIXTURE_WRITE").is_ok() {
            std::fs::write(FILE, &text).expect("write save_fixture.txt");
            return;
        }
        let was = std::fs::read_to_string(FILE).expect("save_fixture.txt");
        assert_eq!(text, was, "the full record's text changed");
    }

    /// 0286: 맨손에 방패를 든 옛 기록(맨손 + 방패는 0281까지 방패 판을 쓰던 꼴) · 맨손에 보조무기를 멘 옛 기록 · 맨손을 보조무기로
    /// 멘 옛 기록은 잃는 것 없이 읽힌다 — 가진 무기 · 방패는 그대로 남고(가방에도), 몽크의 보조무기 슬롯만 빈다. 다른 무기를 들면
    /// 그 무기 · 방패를 다시 멜 수 있다. 기록 키(`weapon.sub` · `shield.worn`)와 그 뜻은 그대로다.
    #[test]
    fn an_old_save_with_fists_and_a_shield_or_off_hand_loads_with_nothing_lost() {
        use crate::weapons::Id as W;
        let read = |text: &str| {
            let mut p = Progress::from_record(Record::parse(text));
            p.settle_items();
            p
        };
        let shielded = read("weapon=fists\nweapons=sword\nshields=pilgrim\nshield.worn=pilgrim\n");
        assert_eq!(shielded.weapon, Some(W::Fists));
        assert_eq!(
            (shielded.sub, shielded.shield),
            (None, Some(crate::shield::Id::Pilgrim)),
            "0290: bare hands keep the shield"
        );
        assert_eq!(
            shielded.shields,
            vec![crate::shield::Id::Pilgrim],
            "still owned"
        );
        assert!(shielded
            .bag
            .of(crate::items::Base::Shield(crate::shield::Id::Pilgrim))
            .next()
            .is_some());
        let slung = read("weapon=fists\nweapons=sword,spear\nweapon.sub=spear\n");
        assert_eq!(
            (slung.sub, slung.shield),
            (Some(W::Spear), None),
            "0290: and the off-hand"
        );
        assert_eq!(slung.weapons, vec![W::Sword, W::Spear], "still owned");
        assert!(slung
            .bag
            .of(crate::items::Base::Weapon(W::Spear))
            .next()
            .is_some());
        // 맨손을 보조무기로 멘 옛 기록(0224~0285의 장비 탭은 맨손을 보조무기 칸에 냈다): 0290부터 그대로 — 바꿔 들면 맨손.
        let fists_slung = read("weapon=sword\nweapons=sword\nweapon.sub=fists\n");
        assert_eq!(fists_slung.weapon, Some(W::Sword));
        assert_eq!(fists_slung.sub, Some(W::Fists));
        // 그리고 다시 써도 그대로(키 · 뜻이 바뀌지 않았다).
        let again = read(&shielded.to_record().to_text());
        assert_eq!(
            (again.weapon, again.shield),
            (shielded.weapon, shielded.shield)
        );
        // 다른 종류는 그대로다.
        let other = read("weapon=sword\nweapons=sword,spear\nweapon.sub=spear\n");
        assert_eq!(other.sub, Some(W::Spear));
        let other = read("weapon=hammer\nweapons=hammer\nshields=pilgrim\nshield.worn=pilgrim\n");
        assert_eq!(other.shield, Some(crate::shield::Id::Pilgrim));
    }

    #[test]
    fn every_field_survives_one_full_round_trip() {
        use crate::items::{Base, Item};
        use crate::skills::{Board, Id as S, Pick, Ult, Worn};
        use crate::weapons::Id as W;
        let mut board = Board::default();
        for (id, rank, pick) in [
            (S::Whirl, 3, Pick::B),
            (S::Cut, 2, Pick::A),
            (S::Brace, 1, Pick::A),
        ] {
            board.rank[id.index()] = rank;
            board.pick[id.index()] = pick;
        }
        board.ult = crate::skills::ult_ranks([2, 1, 0]);
        board.cells.open_cell(crate::progression::Cell::Planted);
        board.cells.open_link(crate::progression::Link::RiposteBeat);
        board.cells.open_vein(crate::progression::Vein::Root);
        board.cells.key = Some(crate::progression::Key::Measure);
        board.cells.picks = [1, 0, 0];
        let rare = Item::decode("w.sword|r|dmg.1+swift.1|0").expect("item");
        let mut bag = crate::items::Bag::default();
        bag.add(rare.clone());
        let mut p0 = Progress {
            embers: 321,
            clears: 2,
            run: Some(RunAt {
                rest: 2,
                gate_open: true,
                stage: 1,
                down: 2,
                fields: 0b1,
                hoards: 0,
                skipped: 0,
            }),
            owned: vec![crate::charms::Id::Ear, crate::charms::Id::Shell],
            chests: vec![1, 4],
            growth: crate::growth::Growth {
                hp: 1,
                flask: 2,
                heal: 1,
                oil: true,
            },
            level: crate::progression::Level {
                life: 2,
                stamina: 3,
                might: 1,
            },
            finds: [
                "sanctuary.garb.0",
                "sanctuary.lamp.0",
                "sanctuary.stone.0",
                "sanctuary.stone.1",
                "sanctuary.stone.2",
            ]
            .map(String::from)
            .to_vec(),
            elites: vec!["sanctuary.elite.0".into()],
            fields: vec!["sanctuary".into()],
            memories: vec!["below.memory.3".into()],
            runs: 5,
            residents_seen: vec![("fire".into(), 2)],
            residents_changed: vec!["water".into()],
            codex: vec!["husk".into(), "thorn".into()],
            read: vec!["sanctuary.0".into()],
            journey: vec!["sanctuary.gates".into()],
            codex_paid: vec!["foe.husk".into()],
            codex_had: vec!["weapon.bow".into()],
            gates: vec!["sanctuary.gate.0".into()],
            cores: 1,
            bell_cores: 2,
            moss_cores: 1,
            overseer_cores: 3,
            rope_cores: 2,
            grasp_cores: 1,
            knot_cores: 2,
            well_cores: 1,
            hold_cores: 2,
            weapon: Some(W::Sword),
            sub: Some(W::Hammer),
            shields: vec![crate::shield::Id::Pilgrim],
            weapons: vec![W::Sword, W::Hammer],
            skills: Worn([S::Cut, S::Whirl]),
            sub_skills: Worn([S::Brace, S::Whirl]),
            bag,
            ground: crate::items::Ground(vec![(
                1,
                [3, 0, -4],
                Item::plain(Base::Charm(crate::charms::Id::Hand)),
            )]),
            ult: Ult::Flurry,
            garb: Some(crate::garb::Id::Cloak),
            stock: vec![crate::merchant::Ware {
                region: 0,
                sold: false,
                item: Item::plain(Base::Shield(crate::shield::Id::Pilgrim)),
            }],
            board,
            gift: 1,
            ult_gift: 2,
            tutorial: 4,
            tips: 0b101,
            woke: true,
            lit: true,
            prologue: true,
            ended: true,
            play: 777,
            ..Progress::default()
        };
        p0.worn = [Some(crate::charms::Id::Ear), None, None];
        // 한 번 읽고 쓰면 정리(옛 칸 → 가방 · 낀 자리 맞추기 · 칸에 앉히기)가 끝난다 — 그 뒤로는 고정점이어야 한다.
        let once = Progress::from_record(Record::parse(&p0.to_record().to_text()));
        let text = once.to_record().to_text();
        let twice = Progress::from_record(Record::parse(&text));
        assert_eq!(
            twice.to_record().to_text(),
            text,
            "a record read back must write the same text"
        );
        let strip = |mut p: Progress| {
            p.base = Record::default();
            p
        };
        assert_eq!(
            strip(twice),
            strip(once.clone()),
            "every field must read back as it was written"
        );
        // 모든 칸이 기본값이 아니다(기본값이면 "쓰고 안 읽는" 칸을 이 시험이 보지 못한다). 예외는 이름을 대고 까닭을 적는다.
        let d = Progress::default();
        let Progress {
            embers,
            clears,
            run,
            owned,
            worn,
            chests,
            growth,
            level,
            finds,
            elites,
            fields,
            memories,
            runs,
            residents_seen,
            residents_changed,
            codex,
            read,
            journey,
            codex_paid,
            codex_had,
            gates,
            cores,
            bell_cores,
            moss_cores,
            overseer_cores,
            rope_cores,
            grasp_cores,
            knot_cores,
            well_cores,
            hold_cores,
            weapon,
            sub,
            shields,
            shield,
            weapons,
            skills,
            sub_skills,
            bag,
            ground,
            stock,
            ult,
            garb,
            garbs,
            board,
            gift,
            ult_gift,
            tutorial,
            tips,
            woke,
            lit,
            prologue,
            ended,
            play,
            base: _,
        } = once;
        assert_ne!(embers, d.embers, "embers");
        assert_ne!(clears, d.clears, "clears");
        assert_ne!(run, d.run, "run");
        assert_ne!(owned, d.owned, "owned");
        assert_ne!(worn, d.worn, "worn");
        assert_ne!(chests, d.chests, "chests");
        assert_ne!(growth, d.growth, "growth");
        assert_ne!(level, d.level, "level");
        assert_ne!(finds, d.finds, "finds");
        assert_ne!(elites, d.elites, "elites");
        assert_ne!(fields, d.fields, "fields");
        assert_ne!(memories, d.memories, "memories");
        assert_ne!(runs, d.runs, "runs");
        assert_ne!(residents_seen, d.residents_seen, "residents_seen");
        assert_ne!(residents_changed, d.residents_changed, "residents_changed");
        assert_ne!(codex, d.codex, "codex");
        assert_ne!(read, d.read, "read");
        assert_ne!(journey, d.journey, "journey");
        assert_ne!(codex_paid, d.codex_paid, "codex_paid");
        assert_ne!(codex_had, d.codex_had, "codex_had");
        assert_ne!(gates, d.gates, "gates");
        assert_ne!(cores, d.cores, "cores");
        assert_ne!(bell_cores, d.bell_cores, "bell_cores");
        assert_ne!(moss_cores, d.moss_cores, "moss_cores");
        assert_ne!(overseer_cores, d.overseer_cores, "overseer_cores");
        assert_ne!(rope_cores, d.rope_cores, "rope_cores");
        assert_ne!(grasp_cores, d.grasp_cores, "grasp_cores");
        assert_ne!(knot_cores, d.knot_cores, "knot_cores");
        assert_ne!(well_cores, d.well_cores, "well_cores");
        assert_ne!(hold_cores, d.hold_cores, "hold_cores");
        assert_ne!(weapon, d.weapon, "weapon");
        assert_ne!(sub, d.sub, "sub");
        assert_ne!(shields, d.shields, "shields");
        // 방패를 든 것은 보조무기와 같은 칸이라(0224) 부무기를 든 이 기록에서는 늘 None — `shields_and_the_off_weapon_round_trip`이 본다.
        assert_eq!(
            shield, None,
            "shield shares the off-hand with the sub weapon"
        );
        assert_ne!(weapons, d.weapons, "weapons");
        assert_ne!(skills, d.skills, "skills");
        assert_ne!(sub_skills, d.sub_skills, "sub_skills");
        assert_ne!(bag, d.bag, "bag");
        assert!(
            bag.items.iter().any(|(_, it)| *it == rare),
            "the rare item keeps its grade and affixes"
        );
        assert_ne!(ground, d.ground, "ground");
        assert_ne!(stock, d.stock, "stock");
        assert_ne!(ult, d.ult, "ult");
        assert_ne!(garb, d.garb, "garb");
        assert_ne!(garbs, d.garbs, "garbs");
        assert_ne!(board, d.board, "board");
        assert_ne!(gift, d.gift, "gift");
        assert_ne!(ult_gift, d.ult_gift, "ult_gift");
        assert_ne!(tutorial, d.tutorial, "tutorial");
        assert_ne!(tips, d.tips, "tips");
        assert_ne!(woke, d.woke, "woke");
        assert_ne!(lit, d.lit, "lit");
        assert_ne!(prologue, d.prologue, "prologue");
        assert_ne!(ended, d.ended, "ended");
        assert_ne!(play, d.play, "play");
    }

    /// 0365: 플레이 시간만 늘면 30초가 쌓일 때만 쓴다 — 다른 것이 바뀌면 바로.
    #[test]
    fn play_time_alone_is_written_every_so_often_not_every_second() {
        let saved = Progress {
            embers: 10,
            play: 100,
            ..Progress::default()
        };
        let mut now = saved.clone();
        assert!(!now.needs_write(&saved, 30));
        now.play = 129;
        assert!(!now.needs_write(&saved, 30), "29 s of play alone");
        assert_eq!(now.play, 129, "the check leaves the clock as it was");
        now.play = 130;
        assert!(now.needs_write(&saved, 30), "30 s of play");
        now.play = 101;
        now.embers = 11;
        assert!(now.needs_write(&saved, 30), "embers changed");
        // 0374: 앱이 내려갈 때는(`persist_now` — 0초) 1초의 플레이 시간도 쓴다.
        let mut now = saved.clone();
        now.play = 101;
        assert!(
            now.needs_write(&saved, 0),
            "going away writes even 1 s of play"
        );
        assert!(
            !saved.clone().needs_write(&saved, 0),
            "nothing new, nothing written"
        );
    }

    /// 0365(2차 QA): 다음 마일스톤 갈래(release/v0.11)가 쓴 기록을 이 판이 읽고 다시 써도 이 판이 모르는 무기 · 방패 · 덧옷 ·
    /// 장신구 · 가방의 아이템은 남는다 — 두 갈래가 웹 별칭 `dev` · APK 미리 보기 `dev`의 같은 기록을 쓴다.
    #[test]
    fn a_newer_record_keeps_what_this_build_does_not_know() {
        let text = "v=1\nmigrated.v04=1\nmigrated.v06=1\nmigrated.ult=1\nmigrated.sword=1\n\
                    embers=5\nweapons=sword,futureblade\nweapon=sword\n\
                    item.0=w.sword|p||0\nitem.1=w.futureblade|p||0\nitem.next=2\n";
        let p = Progress::from_record(Record::parse(text));
        let back = p.to_record();
        assert_eq!(back.get(key::WEAPONS), Some("sword,futureblade"));
        assert_eq!(back.get("item.1"), Some("w.futureblade|p||0"));
        assert!(back.get("item.0").is_some());
        // 목록 칸은 아는 것 뒤에 모르는 것을 붙이고, 둘 다 없으면 없다.
        let mut r = Record::parse("shields=buckler,future\ngarbs=\n");
        assert_eq!(
            r.list_keeping_unknown(key::SHIELDS, ["round"], |k| k == "round" || k == "buckler"),
            Some("round,future".into())
        );
        r.set(key::GARBS, "");
        assert_eq!(r.list_keeping_unknown(key::GARBS, [], |_| true), None);
    }

    /// 0365(2차 QA): 기록 파일의 바이트 하나가 깨져 UTF-8이 아니어도 그 줄만 못 알아보고 나머지는 읽힌다 — 슬롯이 빈칸으로 보여
    /// 슬롯 창의 "시작"이 묻지 않고 덮어쓰던 것.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    #[ignore = "KNELL_SAVE_DIR를 바꾼다 — 혼자: cargo test one_bad_byte -- --ignored"]
    fn one_bad_byte_does_not_empty_the_slot() {
        let dir = std::env::temp_dir().join(format!("knell-bad-byte-{}", std::process::id()));
        std::env::set_var("KNELL_SAVE_DIR", &dir);
        let p = Progress {
            embers: 1234,
            clears: 3,
            codex: vec!["husk".into()],
            ..Progress::default()
        };
        assert!(save(1, &p));
        let file = dir.join("save1.txt");
        let mut bytes = std::fs::read(&file).unwrap();
        let at = bytes.windows(4).position(|w| w == b"husk").unwrap();
        bytes[at] = 0xFF;
        std::fs::write(&file, bytes).unwrap();
        let got = load(1);
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!((got.embers, got.clears), (1234, 3));
    }

    /// 0365(2차 QA): 떼 마당 무더기의 비트는 계획된 아홉 지역(0314)까지 서로 겹치지 않는다.
    #[test]
    fn hoard_bits_stay_distinct_for_the_planned_nine_regions() {
        use crate::stage::HORDE_YARDS;
        let mut seen = 0u64;
        for stage in 0..9 {
            for yard in 0..HORDE_YARDS {
                let b = hoard_bit(stage, yard);
                assert_eq!(seen & b, 0, "region {stage} yard {yard} shares a bit");
                seen |= b;
            }
        }
    }
}
