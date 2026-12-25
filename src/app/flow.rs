//! 장면 흐름(0019) — 순수 함수. 앱은 여기서 정한 대로만 바꾼다(첫 게임 `app/flow.rs`, nail 0230 R15).
//! 흐름을 바꾸면 여기 시험을 더한다.
use crate::stage::StageOut;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scene {
    Title,
    Play,
    /// 스테이지가 끝나고 장면이 멈춰 보이는 동안(쓰러짐·종소리) — 이어서 `Result`.
    Ending {
        won: bool,
    },
    Result {
        won: bool,
    },
    /// 조작 설정(0024). 설정에서 연다(0052).
    Controls,
    /// 크레딧(0392 걸음 7): 만든 이들의 표(`credits.rs`)가 아래에서 위로 흐른다 — 혼자 서는 장면. 끝나거나 건너뛰면 `then`이
    /// 정한 곳으로(`after_credits`). 설정의 "만든 이들"이 언제든 연다(엔딩 뒤에 잠그지 않는다).
    Credits {
        then: AfterCredits,
    },
    /// 큰 창의 상태 탭(0164 — 옛 레벨 창 0104가 여기로): 인형·막대, 레벨 셋(생명·기력·힘), 지금의 수치와 끼운 장신구.
    /// 화로에서는 확인 = 올리기(묻는 창), 멈춤에서는 읽기만. 멈춤과 화로가 이 탭에서 열린다.
    Status {
        host: Host,
    },
    /// 큰 창의 장비 탭(0064 M3 → 0067 D 인형 → 0164): 무기 + 장신구 세 칸. Select는 싸움에서 이 탭을 바로 연다(0070).
    Equip {
        host: Host,
    },
    /// 장비 칸의 후보 목록(0067): 장비 탭 위에 얹는다 — 닫으면 그 칸으로.
    EquipPick {
        slot: u8,
    },
    /// 큰 창의 가방 탭(0226): 가진 무기·방패·장신구 아이템 전부 — 왼쪽 6×5 칸(빈 칸이 보인다 = 한도), 오른쪽 고른 것의 상세.
    /// 끼기·지키기·내려놓기는 어디서나, 잔불로 바꾸기·여벌 정리는 화로에서만.
    Bag {
        host: Host,
    },
    /// 가방 탭에서 고른 아이템에 할 수 있는 일의 작은 목록(0226 — `SkillAct`와 같은 꼴): 가방 탭 위에 얹는다.
    BagAct,
    /// 내려갈 곳 고르기(0342 — 깬 지역 건너뛰기): 내려가는 길을 밟았는데 이긴 적 있는 더 깊은 지역이 있으면 싸움 화면 위에
    /// 얹는 작은 목록. 고르면 뿌리 굴 전환, 닫으면 내려가지 않는다.
    Way,
    /// 큰 창의 기록 탭(0130 C5 → 0164 도감 → 0261 기록): 몸 안의 묶음(`tab`: 적 · 장신구 · 덧옷 · 무기 · 여정 — 여정 0183은
    /// 0261에 탭에서 묶음으로 들어왔다), 왼쪽 목록 · 오른쪽 그림과 관찰(여정은 풀이와 받을 것, 이룬 것은 확인 = 받기).
    Codex {
        host: Host,
        tab: u8,
    },
    /// 큰 창의 기술 탭(0161 → 0164): 갈래 셋 × 줄 셋의 칸 그림 + 고른 칸의 상세. 화로에서는 올리기·고르기 바꾸기·되돌리기까지
    /// (`Host::edits`), 멈춤에서는 읽기와 끼우기만.
    Skills {
        host: Host,
    },
    /// 기술 화면에서 고른 칸에 할 수 있는 일의 작은 목록(0161): 올리기·열기 / 칸에 끼우기 / 고르기 바꾸기 — 되는 줄만.
    /// 기술 화면 위에 얹는다(칸은 아래 칸의 커서) — 닫으면 그 칸으로.
    SkillAct,
    /// 상인의 창(0064 M4 → 0164 화로의 가게 탭 → 0291 상인): 잔불로 장신구 · 등잔 기름 · 그 지역의 짐을 산다. 세계의 상인에게 말을 걸면
    /// 열린다(`Host::Merchant` — 탭 하나).
    Shop,
    /// 묻는 창(KB `controller-layout-and-remapping` "되돌릴 수 없는 메뉴 항목은 한 번 묻는다", nail 0274·가게 묻는 창):
    /// 줄 둘(하는 일 이름 / 취소) + 무엇을 잃는지 한 줄. 뒤로 = 취소(온 곳).
    Ask(Ask),
    /// 큰 창의 설정 탭(0052 → 0164): 언어·전체 화면·화면 흔들림·조작. 멈춤에서는 끝에 [개발] · 처음부터 · 타이틀로.
    /// 타이틀에서 열면 탭이 이것 하나.
    Settings {
        host: Host,
    },
    /// 슬롯 창(0066, KB `roguelite-save-slots-and-continue`): `load`면 이어하기(기록 있는 슬롯만 · 이어하기/지우기), 아니면 새로 시작(빈 슬롯은 시작, 기록 있으면 덮어쓰기). 둘 다 두 번 눌러야 지운다.
    Slots {
        load: bool,
    },
    /// 개발 창(0052 → 0075 → 0083, nail `Scene::Dev`·0269 구조): 묶음 `tab`(`dev::DEV_CATS`)의 시작할 것 목록. 개발판에만.
    #[cfg(feature = "dev")]
    Dev {
        tab: u8,
    },
    /// 개발 시나리오(PoC 아레나). 개발판에만.
    #[cfg(feature = "dev")]
    Sandbox,
    /// 모션 보기(개발, 2026-11-15): 무기(`weapons::IDS`의 자리)를 든 방랑자의 동작을 하나씩 — 빠르기(0 = 1×, 1 = ½, 2 = ¼, 3 = 멈춤)·
    /// 돌린 칸(30°씩)·재생 시각(ms)을 장면이 들고 다닌다(`App`에 화면 필드를 두지 않는다). 고른 동작 = 칸의 커서.
    #[cfg(feature = "dev")]
    Motions {
        weapon: u8,
        speed: u8,
        spin: i8,
        t_ms: u32,
    },
    /// 연구소(랩, 0070·0079, 개발판): 묶음 목록 + A/B·내보내기. 개발 창의 도구 탭·F1에서 연다. 게임은 멈추고 값은 바로 들어간다.
    #[cfg(feature = "dev")]
    Lab,
    /// 랩의 한 묶음(`lab::GROUPS[g]`): 줄 = 이름 ◀ 값 ▶.
    #[cfg(feature = "dev")]
    LabGroup {
        g: u8,
    },
}

/// 큰 창을 연 곳(0164 — 0160 3절 "멈춤과 화로가 같은 창을 연다"): 탭 목록과 켜지는 일이 여기서 갈린다. 장면 칸이 들고 다닌다 —
/// 탭을 넘기면 맨 위 칸을 바꾸므로(쌓지 않는다) 연 곳은 칸의 값이어야 남는다.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Host {
    /// 타이틀의 설정: 탭 하나.
    Title,
    /// 싸움 중 멈춤(Esc·Start): 읽기와 끼우기만. 처음부터·타이틀로는 여기 설정 탭의 끝 줄.
    Pause,
    /// 쉼터 화로(쉬면 열린다): 올리기 · 되돌리기가 켜진다(벼리기 탭은 0308에서 걷었다).
    Hearth,
    /// 상인(0291): 말을 걸면 열리는 사는 창 — 탭 하나(가게).
    Merchant,
    /// 개발 창의 "기술 끼우기"(타이틀 위에서도 열린다): 기술 탭 하나 — 다른 탭으로 넘어가 판의 줄(처음부터·타이틀로)에 닿지 않게.
    #[cfg(feature = "dev")]
    Dev,
}

impl Host {
    /// 올리기·사기·되돌리기가 켜지나(쉬는 동안에만 — 0104·0161의 규칙 그대로).
    pub fn edits(self) -> bool {
        self == Host::Hearth
    }
}

/// 큰 창의 탭(0164). 차례는 `tabs`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    /// 상태(0164) — 0261부터 화로에만 서는 "성장"(레벨 올리기 · 끼운 기술 묶음 · 지금의 수치).
    Status,
    Equip,
    Bag,
    Skills,
    /// 기록(0261 — 도감 + 여정 묶음).
    Codex,
    /// 상인의 가게(0291 — 상인의 창에만).
    Shop,
    Settings,
}

/// 연 곳마다의 탭 줄(0261 → 0263): 멈춤 = 장비 · 가방 · 기술(끼우기) · 기록 · 설정, 화로 = 성장 · 장비 · 가방 · 기술(배우기·되돌리기) ·
/// 가게 · 설정(0263, 사장 "화톳불 메뉴에 장비 정도는 들어가야겠다. 따로 링크로 들어가는게 더 헷갈려" — 0261의 "화로 위에 멈춤 창을
/// 연다" 링크를 걷고 장비·가방을 화로의 탭으로), 타이틀 = 설정 하나. 화로의 Select(Tab)는 그 창의 장비 탭으로(`hearth_select`).
pub fn tabs(host: Host) -> &'static [Tab] {
    match host {
        Host::Title => &[Tab::Settings],
        #[cfg(feature = "dev")]
        Host::Dev => &[Tab::Skills],
        Host::Pause => &[Tab::Equip, Tab::Bag, Tab::Skills, Tab::Codex, Tab::Settings],
        Host::Hearth => &[
            Tab::Status,
            Tab::Equip,
            Tab::Bag,
            Tab::Skills,
            Tab::Settings,
        ],
        Host::Merchant => &[Tab::Shop],
    }
}

/// 화로 창에서 Select(Tab)를 눌렀다(0263): 같은 창의 장비 탭으로 넘긴다(이미 장비면 그대로). 화로 창이 아니면 `None`.
pub fn hearth_select(scene: Scene, select: bool) -> Option<Go> {
    match tab_of(scene) {
        Some((Host::Hearth, tab)) if select => Some(if tab == Tab::Equip {
            Go::Stay
        } else {
            Go::Swap(Scene::Equip { host: Host::Hearth })
        }),
        _ => None,
    }
}

/// 탭의 장면(가게는 화로에만 있어 연 곳을 들지 않는다).
pub fn tab_scene(host: Host, tab: Tab) -> Scene {
    match tab {
        Tab::Status => Scene::Status { host },
        Tab::Equip => Scene::Equip { host },
        Tab::Bag => Scene::Bag { host },
        Tab::Skills => Scene::Skills { host },
        Tab::Codex => Scene::Codex { host, tab: 0 },
        Tab::Shop => Scene::Shop,
        Tab::Settings => Scene::Settings { host },
    }
}

/// 이 장면이 큰 창의 탭이면 (연 곳, 탭). `_` 없는 match — 새 장면이면 컴파일러가 묻는다.
pub fn tab_of(scene: Scene) -> Option<(Host, Tab)> {
    match scene {
        Scene::Status { host } => Some((host, Tab::Status)),
        Scene::Equip { host } => Some((host, Tab::Equip)),
        Scene::Bag { host } => Some((host, Tab::Bag)),
        Scene::Skills { host } => Some((host, Tab::Skills)),
        Scene::Codex { host, .. } => Some((host, Tab::Codex)),
        Scene::Shop => Some((Host::Merchant, Tab::Shop)),
        Scene::Settings { host } => Some((host, Tab::Settings)),
        Scene::Title
        | Scene::Play
        | Scene::Ending { .. }
        | Scene::Result { .. }
        | Scene::Controls
        | Scene::Credits { .. }
        | Scene::EquipPick { .. }
        | Scene::BagAct
        | Scene::Way
        | Scene::SkillAct
        | Scene::Ask(_)
        | Scene::Slots { .. } => None,
        #[cfg(feature = "dev")]
        Scene::Dev { .. }
        | Scene::Sandbox
        | Scene::Lab
        | Scene::LabGroup { .. }
        | Scene::Motions { .. } => None,
    }
}

/// 탭 줄에서의 자리(그림의 "지금 탭").
pub fn tab_index(scene: Scene) -> Option<usize> {
    let (host, tab) = tab_of(scene)?;
    tabs(host).iter().position(|&t| t == tab)
}

/// 탭 넘기기(스킬 버튼 둘 — `dir` ±1): 맨 위 칸을 옆 탭의 장면으로 **바꾼다**(쌓지 않는다 — 뒤로 한 번에 닫힌다).
/// 한 줄 목록이라 끝에서 돈다(KB: Xbox 112). 탭이 하나면(타이틀의 설정) 그대로.
pub fn tab_step(scene: Scene, dir: i32) -> Go {
    let Some((host, _)) = tab_of(scene) else {
        return Go::Stay;
    };
    let (list, at) = (tabs(host), tab_index(scene).unwrap_or(0));
    let to = (at as i32 + dir).rem_euclid(list.len() as i32) as usize;
    tab_pick(scene, to)
}

/// 탭 머리를 눌렀다(터치·마우스): 그 탭으로 바꾼다. 지금 탭이면 그대로.
pub fn tab_pick(scene: Scene, i: usize) -> Go {
    let Some((host, now)) = tab_of(scene) else {
        return Go::Stay;
    };
    match tabs(host).get(i) {
        Some(&t) if t != now => Go::Swap(tab_scene(host, t)),
        _ => Go::Stay,
    }
}

/// 화로가 여는 탭(상태 — 화로의 첫 일은 레벨 올리기) · Select가 여는 탭(장비, 0070).
pub const HEARTH_OPENS: Scene = Scene::Status { host: Host::Hearth };

/// 쉬었을 때 화로가 여는 탭(0166): 아는 스킬이 하나도 없고 배울 점수가 있으면 기술 탭 — 새 판의 첫 쉼에서 빈 스킬 칸을
/// 채우는 길을 놓치지 않게. 그 밖에는 늘 상태(`HEARTH_OPENS`).
pub fn hearth_opens(knows_a_skill: bool, can_learn: bool) -> Scene {
    if !knows_a_skill && can_learn {
        Scene::Skills { host: Host::Hearth }
    } else {
        HEARTH_OPENS
    }
}
pub const SELECT_OPENS: Scene = Scene::Equip { host: Host::Pause };

/// 멈춤이 여는 탭: 이 판에서 멈춤 창이 마지막에 보던 탭(`last` — 판에 붙은 한 칸, 새 판이면 장비). 멈춤에 없는 탭이면 장비.
pub fn pause_opens(last: Tab) -> Scene {
    let tab = if tabs(Host::Pause).contains(&last) {
        last
    } else {
        Tab::Equip
    };
    tab_scene(Host::Pause, tab)
}

/// 이 장면을 보았으면 적어 둘 탭: 멈춤에서 연 창의 탭만(화로·타이틀의 창은 멈춤이 열 곳을 바꾸지 않는다).
pub fn remembered(scene: Scene) -> Option<Tab> {
    match tab_of(scene) {
        Some((Host::Pause, tab)) => Some(tab),
        _ => None,
    }
}

impl Scene {
    /// 메뉴 입력을 받는 장면(터치는 탭만, 패드 십자키는 커서, 메뉴 소리) = **싸움 화면이 아닌 모든 장면**.
    /// 예전에는 장면을 하나씩 적은 목록이었고 도감(0130)이 빠져 있었다 — 도감에 들어가면 터치가 싸움 조작(스틱·버튼)으로 읽혀
    /// 탭이 안 먹었다(사장 2026-11-11). `layer()`는 `_` 없는 match라 새 장면을 빠뜨릴 수 없다 — 거기서 끌어온다.
    pub fn is_menu(self) -> bool {
        self.layer() != Layer::Game
    }

    /// 다른 화면 위에 잠깐 뜨는 작은 창(칸 곁의 후보·할 일 목록, 묻는 창) — 그 창 밖을 누르면 닫힌다.
    pub fn is_popup(self) -> bool {
        self.layer() == Layer::Modal || matches!(self, Scene::EquipPick { .. })
    }

    /// 무엇 위에 그리나(0066, nail 0235 R21 — `_` 없는 match: 새 장면이면 컴파일러가 묻는다).
    pub fn layer(self) -> Layer {
        match self {
            // 크레딧(0392 걸음 7)은 검은 바탕으로 화면을 다 덮는다 — HUD도 터치 버튼도 없다(12절 5).
            Scene::Title | Scene::Credits { .. } => Layer::Screen,
            Scene::Play | Scene::Ending { .. } => Layer::Game,
            #[cfg(feature = "dev")]
            Scene::Sandbox => Layer::Game,
            // 큰 창(0164)은 화면을 거의 다 쓰고 잔불·기술 점수를 제가 보인다(KB hud-readability: 창이 같은 정보면 밑 HUD를 그리지 않는다).
            Scene::Status { .. }
            | Scene::Equip { .. }
            | Scene::EquipPick { .. }
            | Scene::Bag { .. }
            | Scene::Skills { .. }
            | Scene::Codex { .. }
            | Scene::Shop
            | Scene::Settings { .. }
            | Scene::Result { .. }
            | Scene::Way
            | Scene::Controls
            | Scene::Slots { .. } => Layer::Window { hud: false },
            #[cfg(feature = "dev")]
            Scene::Dev { .. } | Scene::Motions { .. } => Layer::Window { hud: false },
            #[cfg(feature = "dev")]
            Scene::Lab | Scene::LabGroup { .. } => Layer::Window { hud: true },
            Scene::Ask(_) | Scene::SkillAct | Scene::BagAct => Layer::Modal,
        }
    }

    /// 손이 쉬어도 제 시계로 움직이는 화면(크레딧) — 쉬는 메뉴의 프레임 상한(0294 `pace.rs`)을 받지 않는다. 다른 창은 입력이 없으면
    /// 그림이 그대로라 반으로 줄여도 같지만, 흐르는 글은 끊겨 보인다.
    pub fn rolls(self) -> bool {
        matches!(self, Scene::Credits { .. })
    }

    /// 화면 위 가운데의 알림 글(`App::draw_toast`)을 그리는 장면: 싸움 · 엔딩 · 타이틀. 큰 창은 알림을 제 오른쪽 칸의 상태 줄에
    /// 보이고, 화면을 다 쓰는 장면(크레딧 · 결과)은 그리지 않는다.
    pub fn toasts(self) -> bool {
        matches!(self, Scene::Play | Scene::Ending { .. } | Scene::Title)
    }

    /// 월드가 도는 장면.
    pub fn ticks_world(self) -> bool {
        match self {
            Scene::Play => true,
            #[cfg(feature = "dev")]
            Scene::Sandbox => true,
            _ => false,
        }
    }
}

/// 장면이 그리는 자리(0066).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Layer {
    /// 화면 하나를 다 쓴다(타이틀: 키 아트 위 목록).
    Screen,
    /// 싸움 화면(HUD).
    Game,
    /// 창: 판 위에서 열렸으면 밑에 HUD를 깐다(`hud`일 때).
    Window { hud: bool },
    /// 묻는 창: 아래 칸을 그대로 깔고 어둡게, 그 위에.
    Modal,
}

/// 장면을 바꾸는 방법(0066, 장면 스택 — Nystrom "pushdown automata"): 위에 얹기 · 꺼내기(뒤로) · 처음부터.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Go {
    Stay,
    /// 지금 장면 위에 연다(닫으면 지금 장면 · 지금 커서로 돌아온다).
    Open(Scene),
    /// 맨 위 칸을 이 장면으로 바꾼다(0164 — 큰 창의 탭 넘기기: 쌓지 않으니 뒤로 한 번에 닫힌다). 커서는 처음 자리에서.
    Swap(Scene),
    /// 위 칸을 닫는다. 맨 아래 칸이면 그대로.
    Back,
    /// 스택을 비우고 이 장면부터.
    Root(Scene),
}

/// 창을 열 때 처음 포커스(0066 — Microsoft 패드 지침 "처음 포커스는 뜻이 있는 자리"): 묻는 창은 `ask_default`, 그 밖은 첫 줄.
pub fn focus(scene: Scene) -> usize {
    match scene {
        Scene::Ask(k) => ask_default(k),
        _ => 0,
    }
}

/// 묻는 일.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ask {
    /// 멈춤의 설정 탭 "처음부터": 쉼터 자리를 버린다.
    Restart,
    /// 멈춤의 설정 탭 "타이틀로": 마지막 쉼 뒤의 진행을 버린다.
    ToTitle,
    /// 화로 가게: 이 물건(살 수 있는 것 목록의 자리)을 산다.
    Buy(usize),
    /// 화로의 상태 탭(0104 → 0164): 이 줄(`progression::LINES`의 자리)을 한 단 올린다.
    Level(u8),
    /// 기술(0158 → 0161): 이 칸(`skills::ENTRIES`의 자리 — 스킬·큰 기술·패시브)의 다음 단을 산다·칸을 연다(기술 점수).
    Skill(u8),
    /// 기술: 잔불을 내고 쓴 점수를 모두 돌려받는다(패시브 칸까지).
    Respec,
    /// 화로 가게의 아이템 거두기(0223 V4): 가방의 이 여벌(번호)을 잔불로 바꾼다 — 되돌릴 수 없다.
    Salvage(u32),
    /// 가방 탭의 여벌 정리(0226): 지키지 않는 여벌을 한꺼번에 잔불로 — 되돌릴 수 없다.
    Tidy,
    /// 슬롯 창(0192 — 사장 "덮어쓸 때 얼럿이 나와야 해, 텍스트만 바꾸는 것으로는 인지가 잘 안 됨"): 기록 있는 슬롯에 새로 시작.
    Overwrite(u8),
    /// 슬롯 창의 지우기(0192 — 덮어쓰기와 같은 꼴).
    Erase(u8),
}

/// 묻는 창의 커서 처음 자리: 버리는 일은 "취소"(1)에서 — 연타가 실행되지 않게(KB). 사기는 nail 가게처럼 "사기"(0)에서.
/// 되돌리기(0158)는 찍은 것을 버리는 일이라 취소에서.
pub fn ask_default(k: Ask) -> usize {
    match k {
        Ask::Buy(_) | Ask::Level(_) | Ask::Skill(_) => 0,
        // 거두기는 쓴 잔불을 버린다 — 취소에서.
        Ask::Restart | Ask::ToTitle | Ask::Respec | Ask::Salvage(_) | Ask::Tidy => 1,
        // 기록을 지우는 일 — 취소에서.
        Ask::Overwrite(_) | Ask::Erase(_) => 1,
    }
}

/// 묻는 창의 답 → (어디로, 판을 다시 세우나). 취소 = 닫기(온 곳).
pub fn answer(k: Ask, yes: bool) -> (Go, bool) {
    if !yes {
        return (Go::Back, false);
    }
    match k {
        Ask::Restart => (Go::Root(Scene::Play), true),
        Ask::ToTitle => (Go::Root(Scene::Title), true),
        Ask::Buy(_)
        | Ask::Level(_)
        | Ask::Skill(_)
        | Ask::Respec
        | Ask::Salvage(_)
        | Ask::Tidy
        | Ask::Erase(_) => (Go::Back, false),
        // 판을 여는 일은 앱이 한다(`App::enter_slot`이 장면을 바꾼다) — 여기서는 그대로.
        Ask::Overwrite(_) => (Go::Stay, false),
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TitleItem {
    /// 이어하기(기록 있는 슬롯이 하나라도 있을 때만, 맨 위) → 슬롯 창(이어하기).
    Continue,
    /// 시작하기(늘) → 슬롯 창(새로 시작). KB: 처음 하는 사람은 이어하기가 안 보여 헷갈릴 일이 없다.
    Start,
    /// 설정(0052): 언어·전체 화면·흔들림·조작이 여기로 모였다(타이틀에 흩어져 있었다).
    Settings,
    /// 개발 메뉴(0052). 개발판에만 — 설정 바로 아래(0094: 연구소는 바깥 메뉴에 없고 개발 창의 도구 탭에서만).
    #[cfg(feature = "dev")]
    Dev,
    /// 끝내기(PC만, 0135 — nail 0240): 맨 끝. 전체 화면·패드로 하면 창 ✕가 없다. 기록은 바뀔 때마다 이미 썼다(`persist`).
    Quit,
}

/// 타이틀 줄(0066·0094): [이어하기(기록이 있으면)] · 시작하기 · 설정 · [개발(개발판)] · [끝내기(PC)]. 기록이 없으면 설정은 둘째(헤드리스 시험의 길).
pub fn title_items(has_save: bool) -> Vec<TitleItem> {
    let mut v = Vec::new();
    if has_save {
        v.push(TitleItem::Continue);
    }
    v.extend([TitleItem::Start, TitleItem::Settings]);
    #[cfg(feature = "dev")]
    v.push(TitleItem::Dev);
    if crate::DESKTOP {
        v.push(TitleItem::Quit);
    }
    v
}

/// 슬롯 창을 열 때의 포커스(KB): 이어하기는 마지막 슬롯(비었으면 첫 기록), 새로 시작은 첫 빈 슬롯(다 찼으면 첫째).
pub fn slot_focus(load: bool, filled: &[bool], last: usize) -> usize {
    if load {
        if filled.get(last).copied().unwrap_or(false) {
            last
        } else {
            filled.iter().position(|&f| f).unwrap_or(0)
        }
    } else {
        filled.iter().position(|&f| !f).unwrap_or(0)
    }
}

/// 이어하기 창에서 위아래: 빈 슬롯은 건너뛴다(고를 수 없는 줄에 서지 않게). 기록이 하나도 없으면 그대로.
pub fn slot_step(from: usize, dir: i32, filled: &[bool]) -> usize {
    let n = filled.len() as i32;
    let mut i = from as i32;
    for _ in 0..n {
        i = (i + dir).rem_euclid(n);
        if filled[i as usize] {
            return i as usize;
        }
    }
    from
}

/// 슬롯 줄에서 고르면.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SlotDo {
    /// 아무것도(이어하기 창의 빈 슬롯).
    Nothing,
    /// 묻는 창을 연다(덮어쓰기·지우기 — 0192: 단추 글을 바꾸던 "두 번 누르기"는 알아채기 어려웠다).
    Ask(Ask),
    /// 이 슬롯을 비우고(이미 비었으면 그대로) 새로 시작.
    Fresh,
    /// 이 슬롯의 기록으로 이어한다.
    Load,
}

/// 고름 → 할 일(`col`: 이어하기 창의 단추 0 = 이어하기 · 1 = 지우기, `slot`: 고른 슬롯).
pub fn slot_pick(load: bool, filled: bool, col: usize, slot: usize) -> SlotDo {
    match (load, filled, col) {
        (true, false, _) => SlotDo::Nothing,
        (true, true, 0) => SlotDo::Load,
        (true, true, _) => SlotDo::Ask(Ask::Erase(slot as u8)),
        (false, false, _) => SlotDo::Fresh,
        (false, true, _) => SlotDo::Ask(Ask::Overwrite(slot as u8)),
    }
}

/// 설정 줄(0052). 값 줄은 좌우·확인으로 바꾸고, 누르는 줄은 확인으로 들어간다.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SettingsRow {
    Language,
    /// 쓸 수 있는 기기에서만(웹·데스크톱, 0046).
    Fullscreen,
    /// 화면 흔들림 0..=10.
    Shake,
    /// 피격 밝기 0..=10 — 맞은 순간의 빛(몸의 흰 번쩍임 · 화면 테 · 튀는 불똥). 공격 예고 · 한 대 남은 테는 그대로다.
    HitFlash,
    /// 소리 크기 0..=10(0064 M5) — 효과음 · 환경음.
    Volume,
    /// 음악 크기 0..=10(0296) — 곡 · 짧은 곡. 소리 크기 바로 아래.
    Music,
    /// 바닥 공격 예고 진하기 0..=10, 0 = 끔(0074, nail 0198 꼴).
    Tells,
    /// 바닥 예고의 "언제"(채움) 켬/끔(0128).
    TellTiming,
    /// 자유 시점 돌리기 민감도 가로·세로(0191 — 오른쪽 스틱·마우스·화면 끌기, `prefs::LOOK_SENS`).
    LookYaw,
    LookPitch,
    /// 자유 숄더뷰 시점 자동 회전(0298 — 끔 · 약 · 보통 · 강, `tuning::AUTO_TURN_K`) — 민감도 바로 아래.
    AutoTurn,
    /// 터치 버튼 크기(0236 — `prefs::TOUCH_SIZES`) — 마우스가 없을 법한(터치가 주인) 기기에서만.
    TouchSize,
    /// 폰 진동 켬/끔(0379) — 떨 수 있는 기기(Android · iOS · 진동이 있는 브라우저)이고 터치가 주인일 때만, 터치 버튼 크기 바로 아래.
    Vibrate,
    /// 마우스 조준 켬/끔·커서 쉼 시간·조준 표시 크기(0058) — 마우스가 있을 법한 기기에서만.
    MouseAim,
    CursorRest,
    Reticle,
    Controls,
    /// 크레딧(0303 — CC-BY 곡 · 소리의 표기 줄): 오른쪽 칸에 글만, 여는 창은 없다. 어느 창의 설정에나 조작 설정 바로 위.
    Credits,
    /// 개발 메뉴(0075 → 0090 → 0164) — 개발판의 멈춤에서만, 조작 설정 바로 아래.
    #[cfg(feature = "dev")]
    Dev,
    /// 처음부터 · 타이틀로(0164 — 옛 멈춤 목록의 끝 두 줄): 멈춤에서만, 맨 끝. 둘 다 묻는 창을 거친다.
    Restart,
    ToTitle,
}

/// 설정 탭의 줄: 값 줄들 · 크레딧(0303) · 조작 설정, 멈춤에서 열었으면 끝에 [개발(개발판)] · 처음부터 · 타이틀로(0164 — 화로·타이틀에는 없다).
/// "돌아가기" 줄은 없다 — 창의 ✕·뒤로·창 밖이 닫는다. 조작 설정은 값 줄들 바로 다음(타이틀·화로에서는 맨 끝 = 위로 한 번).
pub fn settings_rows(fullscreen: bool, mouse: bool, buzz: bool, host: Host) -> Vec<SettingsRow> {
    let mut v = vec![SettingsRow::Language];
    if fullscreen {
        v.push(SettingsRow::Fullscreen);
    }
    v.extend([SettingsRow::Shake, SettingsRow::HitFlash]);
    v.push(SettingsRow::Tells);
    v.push(SettingsRow::TellTiming);
    v.extend([SettingsRow::Volume, SettingsRow::Music]);
    v.extend([
        SettingsRow::LookYaw,
        SettingsRow::LookPitch,
        SettingsRow::AutoTurn,
    ]);
    if !mouse {
        v.push(SettingsRow::TouchSize);
        if buzz {
            v.push(SettingsRow::Vibrate);
        }
    }
    if mouse {
        v.extend([
            SettingsRow::MouseAim,
            SettingsRow::CursorRest,
            SettingsRow::Reticle,
        ]);
    }
    // 크레딧(0303)은 조작 설정 바로 위 — 조작 설정이 타이틀 · 화로에서 맨 끝(위로 한 번)인 자리를 지킨다(헤드리스 스크립트가 센다).
    v.extend([SettingsRow::Credits, SettingsRow::Controls]);
    // 판 위에서 연 창(멈춤·화로)의 설정은 같다(0261, 사장 "설정은 공통이어야") — 처음부터·타이틀로는 둘 다 끝 줄에.
    if matches!(host, Host::Pause | Host::Hearth) {
        #[cfg(feature = "dev")]
        v.push(SettingsRow::Dev);
        v.extend([SettingsRow::Restart, SettingsRow::ToTitle]);
    }
    v
}

/// 설정 탭에서 다른 창을 여는 줄 → 어디로(값 줄은 `None` — 화면이 값을 바꾼다). 버리는 일은 묻는 창을 거친다(KB).
pub fn choose_settings(row: SettingsRow) -> Option<Go> {
    match row {
        SettingsRow::Controls => Some(Go::Open(Scene::Controls)),
        // 만든 이들(0392 걸음 7): 크레딧을 설정 위에 얹는다 — 끝나거나 건너뛰면 이 줄로 돌아온다.
        SettingsRow::Credits => Some(Go::Open(Scene::Credits {
            then: AfterCredits::Back,
        })),
        #[cfg(feature = "dev")]
        SettingsRow::Dev => Some(Go::Open(Scene::Dev { tab: 0 })),
        SettingsRow::Restart => Some(Go::Open(Scene::Ask(Ask::Restart))),
        SettingsRow::ToTitle => Some(Go::Open(Scene::Ask(Ask::ToTitle))),
        SettingsRow::Language
        | SettingsRow::Fullscreen
        | SettingsRow::Shake
        | SettingsRow::HitFlash
        | SettingsRow::Volume
        | SettingsRow::Music
        | SettingsRow::Tells
        | SettingsRow::TellTiming
        | SettingsRow::LookYaw
        | SettingsRow::LookPitch
        | SettingsRow::AutoTurn
        | SettingsRow::TouchSize
        | SettingsRow::Vibrate
        | SettingsRow::MouseAim
        | SettingsRow::CursorRest
        | SettingsRow::Reticle => None,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ResultItem {
    Retry,
    ToTitle,
}

pub const RESULT_ITEMS: [ResultItem; 2] = [ResultItem::Retry, ResultItem::ToTitle];

/// 스테이지가 이렇게 끝나면 어디로. 이어지는 중이면 그대로.
pub fn after_stage(out: StageOut) -> Option<Scene> {
    match out {
        // 지역 잇기(0118)는 앱이 판 안에서 한다 — 장면은 그대로.
        StageOut::Playing
        | StageOut::Respawned
        | StageOut::CoreTaken
        | StageOut::Descend
        | StageOut::Ascend
        | StageOut::Onward
        // 놓인 실(0392 3절): 엔딩 장면은 앱의 연출 칸(`Interlude::LetGo`)이 맡고, 그 끝에서 크레딧이 열린다.
        | StageOut::LetGo => None,
        StageOut::Cleared => Some(Scene::Ending { won: true }),
        StageOut::Defeated => Some(Scene::Ending { won: false }),
    }
}

/// 끝 장면을 이만큼(초) 보여 준 뒤 결과 창.
pub const ENDING_TIME: f32 = 1.6;

/// 끝 장면 뒤: 결과(핵 고르기는 0105에서 걷었다 — 핵은 기술 나무 점수, 알림만).
pub fn after_ending(won: bool) -> Scene {
    Scene::Result { won }
}

/// 크레딧이 끝나면(다 흘렀거나 건너뛰었거나) 무엇을 하나 — **크레딧에서 나가는 문은 이것 하나다**(0392 걸음 7).
/// 크레딧을 여는 쪽이 `Scene::Credits { then }`에 실어 보낸다.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AfterCredits {
    /// 연 곳으로 돌아간다(설정의 "만든 이들").
    Back,
    /// 엔딩 뒤의 흐름을 잇는다(0392 3절 6): 엔딩 장면이 글 세 줄 뒤에 이것으로 크레딧을 열고, 크레딧이 끝나면 새벽빛의 서막 숲 →
    /// 결과 화면(`after_credits` · `after_epilogue`). 개발 창의 "크레딧" 줄도 이것이다.
    Ending,
}

/// 크레딧 뒤에 갈 곳.
pub fn after_credits(then: AfterCredits) -> Go {
    match then {
        AfterCredits::Back => Go::Back,
        // 엔딩 뒤(0392 3절 6): 새벽빛의 서막 숲에 다시 선다 — 숲을 세우는 것은 크레딧을 닫는 쪽(`App::tick_credits` →
        // `enter_epilogue`), 그 숲에서 나가는 문은 `after_epilogue`.
        AfterCredits::Ending => Go::Root(Scene::Play),
    }
}

/// 엔딩 뒤의 숲에서 나가면(숲 끝에 닿았거나 건너뛰었거나) 이긴 판의 결과 화면이다.
pub fn after_epilogue() -> Go {
    Go::Root(after_ending(true))
}

/// 크레딧을 건너뛰나(0392 7절 — 서막의 "건너뛰기"와 같은 손): 멈춤 버튼, 그리고 화면의 건너뛰기 안내를 짚음(`tapped`). 연 곳으로
/// 돌아가는 크레딧(설정에서 연 것)은 뒤로 버튼으로도 닫힌다 — 다른 창과 같은 손. 엔딩 뒤의 크레딧은 뒤로 · 공격 같은 싸움 버튼으로는
/// 넘어가지 않는다(마지막 입력을 막 뗀 손이 크레딧을 넘기지 않게).
pub fn skips_credits(then: AfterCredits, pause: bool, back: bool, tapped: bool) -> bool {
    pause || tapped || (back && then == AfterCredits::Back)
}

/// 뒤로(B·Esc): 연 창은 닫는다(스택에서 꺼내 연 곳으로 — 큰 창의 탭은 어느 탭에서든 한 번에 닫힌다, 0164).
/// 골라야 끝나는 창(결과)·타이틀·싸움은 그대로(0066).
pub fn back(scene: Scene) -> Go {
    match scene {
        Scene::Status { .. }
        | Scene::Equip { .. }
        | Scene::EquipPick { .. }
        | Scene::Bag { .. }
        | Scene::BagAct
        | Scene::Way
        | Scene::Skills { .. }
        | Scene::SkillAct
        | Scene::Codex { .. }
        | Scene::Shop
        | Scene::Ask(_)
        | Scene::Controls
        | Scene::Settings { .. }
        | Scene::Slots { .. } => Go::Back,
        #[cfg(feature = "dev")]
        Scene::Dev { .. } | Scene::Lab | Scene::LabGroup { .. } | Scene::Motions { .. } => Go::Back,
        Scene::Title | Scene::Play | Scene::Ending { .. } | Scene::Result { .. } => Go::Stay,
        // 크레딧에서 나가는 길은 제 틱의 건너뛰기뿐(`skips_credits` → `after_credits`).
        Scene::Credits { .. } => Go::Stay,
        #[cfg(feature = "dev")]
        Scene::Sandbox => Go::Stay,
    }
}

/// 멈춤 버튼: 싸움 중이면 큰 창을 바로 열고(목록을 거치지 않는다 — 마지막에 보던 탭 `last`), 멈춤에서 연 창이면 닫는다
/// ("계속" = 닫기, 0164).
pub fn pause(scene: Scene, last: Tab) -> Go {
    match (scene, tab_of(scene)) {
        (Scene::Play, _) => Go::Open(pause_opens(last)),
        (_, Some((Host::Pause, _))) => Go::Back,
        _ => Go::Stay,
    }
}

pub fn choose_result(item: ResultItem) -> (Go, bool) {
    match item {
        ResultItem::Retry => (Go::Root(Scene::Play), true),
        ResultItem::ToTitle => (Go::Root(Scene::Title), true),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_finished_stage_shows_its_ending_before_the_result() {
        assert_eq!(after_stage(StageOut::Playing), None);
        assert_eq!(
            after_stage(StageOut::Cleared),
            Some(Scene::Ending { won: true })
        );
        assert_eq!(
            after_stage(StageOut::Defeated),
            Some(Scene::Ending { won: false })
        );
        assert!(!Scene::Ending { won: true }.ticks_world());
        assert!(!Scene::Ending { won: true }.is_menu());
    }

    #[test]
    fn pause_opens_the_window_and_back_closes_it_from_any_tab() {
        // 멈춤 = 큰 창을 바로(0164 — 목록이 없다). 어느 탭에서든 뒤로·멈춤 버튼 한 번에 닫힌다("계속" 줄이 없다).
        assert_eq!(
            pause(Scene::Play, Tab::Status),
            Go::Open(Scene::Equip { host: Host::Pause }),
            "0261: the pause has no status tab — it opens on the gear"
        );
        for &t in tabs(Host::Pause) {
            let sc = tab_scene(Host::Pause, t);
            assert_eq!(pause(sc, Tab::Status), Go::Back, "{sc:?}");
            assert_eq!(back(sc), Go::Back, "{sc:?}");
        }
        // 화로·타이틀에서 연 창은 멈춤 버튼으로 닫는 것이 아니다(뒤로가 닫는다 — 몰이꾼은 둘 다 닫기로 읽는다).
        assert_eq!(pause(HEARTH_OPENS, Tab::Status), Go::Stay);
        assert_eq!(back(HEARTH_OPENS), Go::Back);
        // 0166: 아는 스킬이 없고 배울 점수가 있을 때만 화로가 기술 탭에서 열린다 — 하나라도 배웠거나 점수가 없으면 상태.
        let skills = Scene::Skills { host: Host::Hearth };
        assert_eq!(hearth_opens(false, true), skills);
        assert_eq!(hearth_opens(true, true), HEARTH_OPENS);
        assert_eq!(hearth_opens(false, false), HEARTH_OPENS);
        assert_eq!(hearth_opens(true, false), HEARTH_OPENS);
        assert_eq!(pause(Scene::Title, Tab::Status), Go::Stay);
        // 0263: 화로 창의 Select = 같은 창의 장비 탭(장비면 그대로). 멈춤 창·싸움에서는 아니다(그쪽은 `SELECT_OPENS`).
        for &t in tabs(Host::Hearth) {
            let sc = tab_scene(Host::Hearth, t);
            let want = if t == Tab::Equip {
                Go::Stay
            } else {
                Go::Swap(Scene::Equip { host: Host::Hearth })
            };
            assert_eq!(hearth_select(sc, true), Some(want), "{t:?}");
            assert_eq!(hearth_select(sc, false), None);
        }
        assert_eq!(hearth_select(Scene::Play, true), None);
        assert_eq!(hearth_select(SELECT_OPENS, true), None);
    }

    /// 0164: 멈춤은 이 판에서 마지막에 보던 탭에서 다시 열린다 — 적어 두는 것은 멈춤의 탭뿐(화로에서 가게를 보았다고
    /// 멈춤이 가게에서 열리지는 않는다 — 멈춤에는 가게가 없다).
    #[test]
    fn pause_reopens_on_the_tab_last_seen_while_paused() {
        for &t in tabs(Host::Pause) {
            assert_eq!(pause_opens(t), tab_scene(Host::Pause, t));
            assert_eq!(remembered(tab_scene(Host::Pause, t)), Some(t));
            assert_eq!(pause(Scene::Play, t), Go::Open(tab_scene(Host::Pause, t)));
        }
        assert_eq!(pause_opens(Tab::Shop), Scene::Equip { host: Host::Pause });
        assert_eq!(pause_opens(Tab::Status), Scene::Equip { host: Host::Pause });
        for &t in tabs(Host::Hearth) {
            assert_eq!(remembered(tab_scene(Host::Hearth, t)), None, "{t:?}");
        }
        assert_eq!(remembered(Scene::Settings { host: Host::Title }), None);
        assert_eq!(remembered(Scene::Play), None);
        // 도감은 안의 묶음이 어디든 도감으로 적힌다.
        let codex = Scene::Codex {
            host: Host::Pause,
            tab: 1,
        };
        assert_eq!(remembered(codex), Some(Tab::Codex));
        // Select로 연 장비 탭도 멈춤의 탭이다.
        assert_eq!(remembered(SELECT_OPENS), Some(Tab::Equip));
    }

    /// 0164 → 0261 → 0263 → 0291: 탭 줄 — 멈춤 다섯(장비·가방·기술·기록·설정), 화로 다섯(성장·장비·가방·기술·설정 — 벼리기는 0308에서 걷었다), 타이틀은
    /// 설정 하나, 상인은 가게 하나.
    /// 탭마다 장면이 하나고 장면에서 탭이 되읽힌다.
    #[test]
    fn each_host_has_its_tab_row_and_every_tab_maps_to_one_scene() {
        use Tab::*;
        assert_eq!(tabs(Host::Pause), [Equip, Bag, Skills, Codex, Settings]);
        assert_eq!(tabs(Host::Hearth), [Status, Equip, Bag, Skills, Settings]);
        assert_eq!(tabs(Host::Title), [Settings]);
        assert_eq!(tabs(Host::Merchant), [Shop]);
        for host in [Host::Title, Host::Pause, Host::Hearth, Host::Merchant] {
            for (i, &t) in tabs(host).iter().enumerate() {
                let sc = tab_scene(host, t);
                assert_eq!(tab_of(sc), Some((host, t)), "{sc:?}");
                assert_eq!(tab_index(sc), Some(i));
                assert!(sc.is_menu(), "{sc:?} takes taps");
                assert_eq!(
                    sc.layer(),
                    Layer::Window { hud: false },
                    "{sc:?}: one window, always the same"
                );
                assert_eq!(focus(sc), 0);
            }
        }
        // 가게는 상인에게만 선다(0291 — 화로의 벼리기 탭은 0308에서 걷었다).
        assert_eq!(tab_of(Scene::Shop), Some((Host::Merchant, Shop)));
        assert!(!tabs(Host::Pause).contains(&Shop) && !tabs(Host::Hearth).contains(&Shop));
        assert!(!Host::Merchant.edits(), "buying is the shop's own act");
        // 탭 위에 얹는 작은 창·싸움 화면은 탭이 아니다(넘기는 버튼을 먹지 않는다).
        for sc in [
            Scene::Play,
            Scene::Title,
            Scene::SkillAct,
            Scene::EquipPick { slot: 1 },
            Scene::Ask(Ask::Respec),
            Scene::Controls,
        ] {
            assert_eq!(tab_of(sc), None, "{sc:?}");
            assert_eq!(tab_step(sc, 1), Go::Stay);
            assert_eq!(tab_pick(sc, 0), Go::Stay);
        }
    }

    /// 0164: 넘기면 맨 위 칸을 바꾼다(쌓지 않는다) — 끝에서 돌고, 연 곳은 그대로 따라가고, 탭이 하나면 그대로.
    #[test]
    fn stepping_tabs_swaps_the_top_scene_wraps_and_keeps_the_host() {
        for host in [Host::Pause, Host::Hearth] {
            let list = tabs(host);
            let n = list.len();
            for (i, &t) in list.iter().enumerate() {
                let sc = tab_scene(host, t);
                let next = tab_scene(host, list[(i + 1) % n]);
                let prev = tab_scene(host, list[(i + n - 1) % n]);
                assert_eq!(tab_step(sc, 1), Go::Swap(next));
                assert_eq!(tab_step(sc, -1), Go::Swap(prev));
                // 탭 머리 누르기: 다른 탭이면 그 탭으로, 지금 탭·없는 자리면 그대로.
                assert_eq!(tab_pick(sc, i), Go::Stay);
                assert_eq!(tab_pick(sc, n), Go::Stay);
                assert_eq!(tab_pick(sc, (i + 1) % n), Go::Swap(next));
            }
        }
        // 도감은 안의 묶음(적·장신구)이 어디에 있든 같은 탭이다 — 넘기면 옆 탭으로.
        let codex = Scene::Codex {
            host: Host::Pause,
            tab: 1,
        };
        assert_eq!(tab_of(codex), Some((Host::Pause, Tab::Codex)));
        assert_eq!(
            tab_step(codex, 1),
            Go::Swap(Scene::Settings { host: Host::Pause })
        );
        assert_eq!(
            tab_step(codex, -1),
            Go::Swap(Scene::Skills { host: Host::Pause })
        );
        // 멈춤의 끝(설정)에서 오른쪽 = 처음(장비).
        assert_eq!(
            tab_step(Scene::Settings { host: Host::Pause }, 1),
            Go::Swap(Scene::Equip { host: Host::Pause })
        );
        // 타이틀의 설정은 탭이 하나 — 넘길 곳이 없다.
        let only = Scene::Settings { host: Host::Title };
        assert_eq!(tab_step(only, 1), Go::Stay);
        assert_eq!(tab_step(only, -1), Go::Stay);
    }

    /// 0164: 올리기·사기·되돌리기는 화로에서만 켜진다(멈춤은 읽기·끼우기). 처음부터·타이틀로·개발은 멈춤의 설정 탭 끝에만.
    #[test]
    fn only_the_hearth_edits_and_settings_on_the_run_end_the_run() {
        assert!(Host::Hearth.edits());
        assert!(!Host::Pause.edits());
        assert!(!Host::Title.edits());
        // 개발 창의 "기술 끼우기"(0164 다듬기): 기술 탭 하나 — 넘길 탭이 없고, 올리기·사기는 꺼져 있고, 멈춤이 열 탭을 바꾸지 않는다.
        #[cfg(feature = "dev")]
        {
            assert_eq!(tabs(Host::Dev), [Tab::Skills]);
            assert!(!Host::Dev.edits());
            assert_eq!(remembered(Scene::Skills { host: Host::Dev }), None);
        }
        for (f, m, b) in [
            (false, false, true),
            (true, true, false),
            (true, false, false),
        ] {
            let pause = settings_rows(f, m, b, Host::Pause);
            assert_eq!(
                pause[pause.len() - 2..],
                [SettingsRow::Restart, SettingsRow::ToTitle]
            );
            // 0261: 화로의 설정 = 멈춤의 설정(판 위에서 연 창은 설정이 같다 — 처음부터·타이틀로까지).
            assert_eq!(settings_rows(f, m, b, Host::Hearth), pause);
            let r = settings_rows(f, m, b, Host::Title);
            assert_eq!(
                r[r.len() - 2..],
                [SettingsRow::Credits, SettingsRow::Controls]
            );
            assert!(!r.contains(&SettingsRow::Restart));
            assert!(!r.contains(&SettingsRow::ToTitle));
            // 멈춤의 줄 = 타이틀의 줄 + 끝 줄들(값 줄의 차례는 어디서 열어도 같다).
            assert_eq!(pause[..r.len()], r[..]);
        }
        assert!(!settings_rows(false, true, false, Host::Title).contains(&SettingsRow::Fullscreen));
        assert!(!settings_rows(true, false, false, Host::Title).contains(&SettingsRow::MouseAim));
        // 터치 버튼 크기(0236)는 터치가 주인인 기기에서만 — 마우스 줄과 엇갈린다.
        assert!(settings_rows(true, false, false, Host::Title).contains(&SettingsRow::TouchSize));
        assert!(!settings_rows(true, true, false, Host::Title).contains(&SettingsRow::TouchSize));
        // 진동(0379)은 떨 수 있는 기기 + 터치가 주인일 때만, 터치 버튼 크기 바로 아래.
        let t = settings_rows(true, false, true, Host::Title);
        let at = t.iter().position(|r| *r == SettingsRow::TouchSize).unwrap();
        assert_eq!(t[at + 1], SettingsRow::Vibrate);
        assert!(!settings_rows(true, false, false, Host::Title).contains(&SettingsRow::Vibrate));
        assert!(!settings_rows(true, true, true, Host::Title).contains(&SettingsRow::Vibrate));
        // 버리는 일은 한 번 묻는다(KB): 처음부터·타이틀로 → 묻는 창, 답해야 판을 다시 세운다. 값 줄은 어디로도 가지 않는다.
        assert_eq!(
            choose_settings(SettingsRow::Restart),
            Some(Go::Open(Scene::Ask(Ask::Restart)))
        );
        assert_eq!(
            choose_settings(SettingsRow::ToTitle),
            Some(Go::Open(Scene::Ask(Ask::ToTitle)))
        );
        assert_eq!(
            choose_settings(SettingsRow::Controls),
            Some(Go::Open(Scene::Controls)),
            "the run is kept"
        );
        // 만든 이들(0392 걸음 7): 크레딧을 설정 위에 얹는다 — 끝나면 돌아온다.
        assert_eq!(
            choose_settings(SettingsRow::Credits),
            Some(Go::Open(Scene::Credits {
                then: AfterCredits::Back
            }))
        );
        assert_eq!(choose_settings(SettingsRow::Volume), None);
        assert_eq!(choose_settings(SettingsRow::Music), None);
        assert_eq!(choose_settings(SettingsRow::Language), None);
    }

    #[test]
    fn asks_answer_and_results_rebuild_the_stage() {
        assert_eq!(answer(Ask::Restart, true), (Go::Root(Scene::Play), true));
        assert_eq!(answer(Ask::ToTitle, true), (Go::Root(Scene::Title), true));
        assert_eq!(
            answer(Ask::Buy(2), true),
            (Go::Back, false),
            "back to the shop"
        );
        // 0104: 레벨도 가게처럼 "올리기"에서, 답하면 상태 탭으로.
        assert_eq!(answer(Ask::Level(1), true), (Go::Back, false));
        assert_eq!(ask_default(Ask::Level(0)), 0);
        // 싸움 화면만 메뉴가 아니다.
        assert!(!Scene::Play.is_menu());
        // 0158 → 0161: 기술 화면 — 단을 사는 것·칸을 여는 것은 "올리기"에서, 되돌리기는 "취소"에서. 답하면 화면으로 돌아온다.
        assert_eq!(ask_default(Ask::Skill(0)), 0);
        assert_eq!(ask_default(Ask::Respec), 1);
        assert_eq!(answer(Ask::Skill(3), true), (Go::Back, false));
        assert_eq!(answer(Ask::Respec, true), (Go::Back, false));
        // 칸의 동작 목록·후보 목록은 탭 위에 얹는 창(닫으면 그 칸으로).
        assert_eq!(Scene::SkillAct.layer(), Layer::Modal);
        assert_eq!(focus(Scene::SkillAct), 0, "the primary row");
        assert!(Scene::SkillAct.is_menu());
        assert_eq!(back(Scene::SkillAct), Go::Back);
        // 내려갈 곳 고르기(0342): 싸움 화면 위의 닫을 수 있는 창 — 떠 있는 동안 월드는 돌지 않는다.
        assert!(Scene::Way.is_menu() && !Scene::Way.ticks_world());
        assert_eq!(back(Scene::Way), Go::Back);
        assert_eq!(focus(Scene::Way), 0, "the next region — the road as it was");
        assert_eq!(back(Scene::EquipPick { slot: 0 }), Go::Back);
        for k in [
            Ask::Restart,
            Ask::ToTitle,
            Ask::Buy(0),
            Ask::Level(2),
            Ask::Skill(1),
            Ask::Respec,
        ] {
            assert_eq!(answer(k, false), (Go::Back, false), "cancel closes");
            assert_eq!(back(Scene::Ask(k)), Go::Back);
            assert_eq!(Scene::Ask(k).layer(), Layer::Modal);
        }
        // 커서: 버리는 일은 취소에서, 사기는 사기에서 — 여는 순간의 포커스(0066).
        assert_eq!(focus(Scene::Ask(Ask::Restart)), 1);
        assert_eq!(focus(Scene::Ask(Ask::Buy(0))), 0);
        assert_eq!(
            choose_result(ResultItem::Retry),
            (Go::Root(Scene::Play), true)
        );
        // 0066: 기록이 없으면 시작하기·설정(설정은 둘째), 있으면 이어하기가 맨 위에.
        assert_eq!(
            title_items(false)[..2],
            [TitleItem::Start, TitleItem::Settings]
        );
        assert!(!title_items(false).contains(&TitleItem::Continue));
        assert_eq!(
            title_items(true)[..3],
            [TitleItem::Continue, TitleItem::Start, TitleItem::Settings]
        );
        // 0135: 끝내기는 PC에만, 늘 맨 끝(시험은 PC에서 돈다). 웹·Android 줄은 그대로라 헤드리스 시험의 길이 같다.
        for has in [false, true] {
            let v = title_items(has);
            assert_eq!(v.last() == Some(&TitleItem::Quit), crate::DESKTOP);
            assert_eq!(
                v.iter().filter(|&&i| i == TitleItem::Quit).count(),
                crate::DESKTOP as usize
            );
        }
        // 0105: 핵 고르기는 없다 — 이겨도 져도 결과.
        assert_eq!(after_ending(true), Scene::Result { won: true });
        assert_eq!(after_ending(false), Scene::Result { won: false });
        assert!(Scene::Controls.is_menu());
    }

    #[test]
    fn layers_put_the_hud_only_under_windows_that_lack_it() {
        assert_eq!(Scene::Title.layer(), Layer::Screen);
        assert_eq!(Scene::Play.layer(), Layer::Game);
        assert_eq!(
            Scene::Shop.layer(),
            Layer::Window { hud: false },
            "shows its own embers"
        );
        #[cfg(feature = "dev")]
        assert_eq!(Scene::Lab.layer(), Layer::Window { hud: true });
    }

    #[test]
    fn slot_windows_focus_skip_and_need_two_presses_to_destroy() {
        let filled = [true, false, true];
        // 이어하기: 마지막 슬롯(기록이 있으면), 없으면 첫 기록. 새로 시작: 첫 빈 슬롯.
        assert_eq!(slot_focus(true, &filled, 2), 2);
        assert_eq!(slot_focus(true, &filled, 1), 0);
        assert_eq!(slot_focus(false, &filled, 0), 1);
        assert_eq!(slot_focus(false, &[true; 3], 2), 0, "all full: first");
        // 이어하기 창의 위아래는 빈 슬롯을 건너뛴다(끝에서 돈다).
        assert_eq!(slot_step(0, 1, &filled), 2);
        assert_eq!(slot_step(2, 1, &filled), 0);
        assert_eq!(slot_step(0, -1, &filled), 2);
        assert_eq!(slot_step(1, 1, &[false; 3]), 1, "nothing to stand on");
        // 덮어쓰기·지우기는 묻는 창(0192 — 커서는 취소에서, 예는 기록을 지운다), 이어하기·빈 슬롯 시작은 바로.
        assert_eq!(slot_pick(false, false, 0, 1), SlotDo::Fresh);
        assert_eq!(slot_pick(false, true, 0, 1), SlotDo::Ask(Ask::Overwrite(1)));
        assert_eq!(slot_pick(true, true, 0, 2), SlotDo::Load);
        assert_eq!(slot_pick(true, true, 1, 2), SlotDo::Ask(Ask::Erase(2)));
        assert_eq!(slot_pick(true, false, 0, 0), SlotDo::Nothing);
        assert_eq!(
            focus(Scene::Ask(Ask::Overwrite(0))),
            1,
            "overwrite asks from cancel"
        );
        assert_eq!(
            focus(Scene::Ask(Ask::Erase(0))),
            1,
            "erase asks from cancel"
        );
        assert_eq!(answer(Ask::Erase(0), false), (Go::Back, false));
        assert_eq!(answer(Ask::Overwrite(0), true), (Go::Stay, false));
        assert_eq!(back(Scene::Slots { load: true }), Go::Back);
        assert_eq!(
            Scene::Slots { load: false }.layer(),
            Layer::Window { hud: false }
        );
    }

    /// 0094(사장 2026-11-07 "연구소 메뉴가 바깥(첫 화면 메뉴나 멈춤 화면 메뉴)에서도 표시됨"): 바깥 메뉴엔 연구소가 없고
    /// 타이틀은 설정 바로 아래가 개발 — 연구소는 개발 창 도구 탭에서만(`app/dev.rs`). 멈춤의 개발 줄은 설정 탭의 끝 묶음(0164).
    #[cfg(feature = "dev")]
    #[test]
    fn menus_have_dev_below_settings_and_no_lab() {
        for has_save in [false, true] {
            let t = title_items(has_save);
            let i = t.iter().position(|x| *x == TitleItem::Settings).unwrap();
            assert_eq!(t.get(i + 1), Some(&TitleItem::Dev));
            // + 끝내기(PC, 0135 — 맨 끝).
            assert_eq!(t.len(), 3 + has_save as usize + crate::DESKTOP as usize);
        }
        // 멈춤의 설정 탭: … 조작 설정 · 개발 · 처음부터 · 타이틀로(헤드리스 스크립트가 끝에서 위로 센다).
        let p = settings_rows(true, true, false, Host::Pause);
        assert_eq!(
            p[p.len() - 5..],
            [
                SettingsRow::Credits,
                SettingsRow::Controls,
                SettingsRow::Dev,
                SettingsRow::Restart,
                SettingsRow::ToTitle
            ]
        );
        assert_eq!(
            choose_settings(SettingsRow::Dev),
            Some(Go::Open(Scene::Dev { tab: 0 }))
        );
        // 타이틀의 설정에는 개발 줄이 없다(타이틀은 제 줄이 있다). 화로는 멈춤과 같다(0261).
        assert!(!settings_rows(true, true, false, Host::Title).contains(&SettingsRow::Dev));
    }

    /// 0392 걸음 7: 크레딧은 화면을 다 쓰는 메뉴 장면이다 — 월드가 돌지 않고(싸움 입력 · 터치 버튼이 없다), 탭도 작은 창도 아니고,
    /// 뒤로(`back`)로는 닫히지 않는다(제 틱의 건너뛰기만). 쉬는 메뉴의 프레임 상한은 받지 않는다.
    #[test]
    fn credits_are_a_full_screen_scene_of_their_own() {
        for then in [AfterCredits::Back, AfterCredits::Ending] {
            let c = Scene::Credits { then };
            assert_eq!(c.layer(), Layer::Screen);
            assert!(c.is_menu() && !c.ticks_world() && !c.is_popup());
            assert!(c.rolls());
            assert_eq!(tab_of(c), None);
            assert_eq!(back(c), Go::Stay);
        }
        for quiet in [
            Scene::Title,
            Scene::Play,
            Scene::Controls,
            Scene::Settings { host: Host::Title },
            Scene::Result { won: true },
        ] {
            assert!(!quiet.rolls(), "{quiet:?}");
        }
    }

    /// 크레딧 위에는 아무것도 얹히지 않는다(0392 12절 5 · QA — 우물 들여다보기 위에 터치 버튼과 "스킬 포인트 +1"이 남았다):
    /// 터치 버튼 · 조준점 · 잡몹 체력 막대는 월드가 도는 장면에만, HUD(목표 줄 · 보스 띠 · 구역 카드)는 싸움 층과 판 위의 창에만,
    /// 알림 글은 `toasts`인 장면에만 그린다 — 크레딧은 셋 다 아니다. 화면에서 세는 것은 `tools/test/touch.js`(`knellNotices`).
    #[test]
    fn nothing_is_drawn_over_the_credits() {
        for then in [AfterCredits::Back, AfterCredits::Ending] {
            let c = Scene::Credits { then };
            assert!(!c.ticks_world(), "no touch buttons, reticle or foe bars");
            assert!(
                !matches!(c.layer(), Layer::Game | Layer::Window { hud: true }),
                "no HUD: objective line, boss band, zone card"
            );
            assert!(!c.toasts(), "no toast");
        }
        // 알림 글이 서는 장면은 셋뿐이다 — 새 장면은 스스로 넣어야 선다.
        assert!(Scene::Play.toasts() && Scene::Title.toasts());
        assert!(Scene::Ending { won: true }.toasts());
        for s in [
            Scene::Result { won: true },
            Scene::Controls,
            Scene::Settings { host: Host::Pause },
        ] {
            assert!(!s.toasts(), "{s:?}");
        }
    }

    /// 크레딧에서 나가는 문은 하나(`after_credits`): 설정에서 연 것은 연 곳으로, 엔딩 뒤의 것은 엔딩 뒤의 흐름으로(0392 3절 6 —
    /// 새벽빛의 숲: 싸움 화면. 그 숲에서 나가는 문 `after_epilogue`가 이긴 판의 결과 화면이다).
    #[test]
    fn credits_end_where_their_opener_said() {
        assert_eq!(after_credits(AfterCredits::Back), Go::Back);
        assert_eq!(after_credits(AfterCredits::Ending), Go::Root(Scene::Play));
        assert_eq!(after_epilogue(), Go::Root(Scene::Result { won: true }));
    }

    /// 건너뛰기(서막과 같은 손): 멈춤 버튼 · 안내를 짚음. 설정에서 연 크레딧은 뒤로로도 닫힌다 — 엔딩 뒤의 것은 아니다.
    #[test]
    fn credits_skip_like_the_prologue() {
        for then in [AfterCredits::Back, AfterCredits::Ending] {
            assert!(
                !skips_credits(then, false, false, false),
                "rolls on its own"
            );
            assert!(skips_credits(then, true, false, false), "pause");
            assert!(skips_credits(then, false, false, true), "tap on the prompt");
        }
        assert!(skips_credits(AfterCredits::Back, false, true, false));
        assert!(!skips_credits(AfterCredits::Ending, false, true, false));
    }
}
