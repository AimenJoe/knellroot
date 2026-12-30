//! 음악 · 환경음(0296 — 첫 게임 nail `music.rs`의 꼴): **무엇이 들려야 하나**는 여기의 순수한 규칙(`choose`), 트는 일은 `player`.
//! 앱만 안다 — 월드는 소리를 모르고, 앱이 장면 · 월드의 상태를 `Listen`으로 한 번 모아 묻는다(사건의 소리는 `app/cue.rs` 그대로).
//!
//! - 사장의 판정(0296, 2026-12-01): **지역은 환경음만**, 곡은 타이틀 · 화로 · 보스와의 싸움에만(+ 짧은 곡). 앞쪽 문지기 넷이 한 짝이고
//!   단계마다 다른 곡이다. 0406(2026-12-29 "추천 곡으로 넣기")부터 뒤쪽 문지기 넷 · 마지막 싸움 · 필드 보스가 제 곡을 가진다(`Fight` ·
//!   `Slot`). 화로의 곡은 둘째 듣기(0303)에서 섰다 — Regret(Wolfgang_, CC0). 0304부터 "좋다" 넷을 돌린다(`Hearth` · `Rotation` —
//!   사장 2026-12-04 "화로곡은 넷 중에 랜덤 하던 순차적으로 틀던 하자"). 화롯불은 그 밑에 그대로.
//! - 파일은 `assets/music/<이름>.ogg`(네이티브 — 바이너리 안) · `.mp3`(웹 — 들을 때 따로 받는다), `tools/audio/make_audio.py`가 만든다.
//!   이름은 `Track::file` 한 곳(`_` 없는 match — 곡을 더하면 컴파일러가 묻는다), 시험이 모든 곡의 두 파일을 본다.
//! - 환경음은 둘째 층(지역마다 고리 하나 — `StageDef::ambience`), 화롯불은 셋째 층(불 붙은 화로에 가까울수록 크게, 화로 창이 열리면 가득).
//!   합성 환경음(`sfx::ambience` — 바람 + 먼 종)은 지역이 아닌 곳(개발 아레나)과 지역의 고리를 못 읽었을 때의 대신으로만 남는다.
//! - 크기: 곡 · 짧은 곡은 설정의 "음악 크기", 환경음 · 화롯불은 "소리 크기"를 따른다.
pub mod player;

/// 소리 파일 하나(곡 · 짧은 곡 · 환경음 고리).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Track {
    /// 타이틀: Cathedral in the forest(congusbongus) — 패드와 종의 이음매 없는 고리.
    Title,
    /// 문지기 1단계: Battle Theme(Wolfgang_) — 관현악, 조용한 도입으로 시작한다.
    GateOne,
    /// 문지기 2단계: Ancient Evil Awakens(Juhani Junkala — JRPG Pack 3 Evil) — 더 촘촘하고 낮다.
    GateTwo,
    /// 뒤쪽 문지기 넷(5 ~ 8지역)의 1단계: Colossal Boss Battle Theme(Matthew Pablo, CC BY 3.0) — 합창 없는 판(0406).
    DeepOne,
    /// 같은 곡의 합창 있는 판 — 2단계. 길이도 박도 1단계와 같아 소리 없이 같이 돌다가 합창만 얹힌다(`Slot::mate`).
    DeepTwo,
    /// 마지막 싸움(놓지 못한 실): Lament for a Warrior's Soul(RandomMind, CC0) — 느리고 슬픈 관현악, 단계가 바뀌어도 이어진다(0406).
    LastFight,
    /// 필드 보스와 싸우는 동안: Cinematic percussion loop(Marwan Antonios, CC0) — 북만 도는 12초 고리(0406).
    FieldFight,
    /// 쓰러짐의 짧은 곡 셋(Robin Lamb) — 쓰러질 때마다 차례로.
    StingFall0,
    StingFall1,
    StingFall2,
    /// 문지기가 쓰러진 순간(Dark Stinger 1 — Kresiek The Furry): 싸움 곡이 내려가고 낮은 울림 하나.
    StingGateDown,
    /// 화로 곡(0303 · 0304): 넷 가운데 하나 — 어느 것이 도는지는 `Rotation`.
    Hearth(Hearth),
    /// 핵을 쥐어 아래 길이 열렸다(0303): Greta Sting(Kevin MacLeod, CC BY 4.0 — 크레딧은 설정의 "만든 이들").
    StingWon,
    /// 뒤쪽 문지기가 2단계로 넘어온 순간(0406 보탬): 그 곡의 합창이 한 번 외친다 — 두 판의 차이에서 합창만 뽑아 잘랐다.
    StingChoir,
    AmbSanctuary,
    AmbForest,
    AmbVillage,
    AmbGarden,
    AmbWorkings,
    /// 울림이 머무는 곳(0385): 낮은 웅웅임 + 멀리서 한 번씩 길 안내 종과 다른 음의 종.
    AmbResonance,
    /// 뿌리의 안쪽(0386): 낮은 웅웅임 + 뿌리가 조이는 낮은 삐걱임 + 먼 물방울 + 아주 멀리 종 하나(울림의 둘째 종보다 더 멀게).
    AmbInner,
    /// 빈 자리(0388): 팽팽한 실이 바람에 우는 높은 떨림 + 아주 가까운 종 하나(모든 지역 가운데 가장 가깝게).
    AmbSeat,
    /// 목마른 뿌리(0390): 마른 바람 + 땅과 뿌리가 갈라지는 소리 — 굴의 웅웅임도 물방울도 종도 없다.
    AmbThirst,
    /// 뿌리 아래(0392 — 회색 지도의 바탕): 첫 지역의 굴과 깊은 곳의 낮은 웅웅임 + 가장 가깝고 가장 낮은 종 하나.
    AmbBelow,
    /// 화롯불(장작불 고리 + 타닥거림).
    Fire,
    /// 흐르는 물길(0390 6절 — 물이 흐르는 물길 곁에서만).
    Water,
}

/// 어느 크기 설정 · 어느 층인가.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// 고리로 도는 곡(음악 크기).
    Music,
    /// 한 번 나는 짧은 곡(음악 크기).
    Sting,
    /// 고리로 도는 환경음 · 화롯불(소리 크기).
    Ambience,
}

/// 모든 파일(시험 · 개발판의 알림). `Track::file`의 match와 같은 수인지 시험이 본다.
pub const ALL: [Track; 29] = [
    Track::Title,
    Track::GateOne,
    Track::GateTwo,
    Track::DeepOne,
    Track::DeepTwo,
    Track::LastFight,
    Track::FieldFight,
    Track::StingFall0,
    Track::StingFall1,
    Track::StingFall2,
    Track::StingGateDown,
    Track::Hearth(Hearth::Regret),
    Track::Hearth(Hearth::Snow),
    Track::Hearth(Hearth::Harp),
    Track::Hearth(Hearth::Midvinter),
    Track::StingWon,
    Track::StingChoir,
    Track::AmbSanctuary,
    Track::AmbForest,
    Track::AmbVillage,
    Track::AmbGarden,
    Track::AmbWorkings,
    Track::AmbResonance,
    Track::AmbInner,
    Track::AmbSeat,
    Track::AmbThirst,
    Track::AmbBelow,
    Track::Fire,
    Track::Water,
];

impl Track {
    /// 파일 이름(`assets/music/<이름>.ogg|mp3` — `tools/audio/make_audio.py`의 표와 같은 이름, 출처는 `assets/LICENSES.md`).
    pub const fn file(self) -> &'static str {
        match self {
            Track::Title => "title",
            Track::GateOne => "gate_one",
            Track::GateTwo => "gate_two",
            Track::DeepOne => "deep_one",
            Track::DeepTwo => "deep_two",
            Track::LastFight => "last_fight",
            Track::FieldFight => "field_fight",
            Track::StingFall0 => "sting_fall_0",
            Track::StingFall1 => "sting_fall_1",
            Track::StingFall2 => "sting_fall_2",
            Track::StingGateDown => "sting_gate_down",
            Track::Hearth(Hearth::Regret) => "hearth_regret",
            Track::Hearth(Hearth::Snow) => "hearth_snow",
            Track::Hearth(Hearth::Harp) => "hearth_harp",
            Track::Hearth(Hearth::Midvinter) => "hearth_midvinter",
            Track::StingWon => "sting_won",
            Track::StingChoir => "sting_choir",
            Track::AmbSanctuary => "amb_sanctuary",
            Track::AmbForest => "amb_forest",
            Track::AmbVillage => "amb_village",
            Track::AmbGarden => "amb_garden",
            Track::AmbWorkings => "amb_workings",
            Track::AmbResonance => "amb_resonance",
            Track::AmbInner => "amb_inner",
            Track::AmbSeat => "amb_seat",
            Track::AmbThirst => "amb_thirst",
            Track::AmbBelow => "amb_below",
            Track::Fire => "amb_fire",
            Track::Water => "amb_water",
        }
    }

    pub const fn kind(self) -> Kind {
        match self {
            Track::Title
            | Track::GateOne
            | Track::GateTwo
            | Track::DeepOne
            | Track::DeepTwo
            | Track::LastFight
            | Track::FieldFight
            | Track::Hearth(..) => Kind::Music,
            Track::StingFall0
            | Track::StingFall1
            | Track::StingFall2
            | Track::StingGateDown
            | Track::StingWon
            | Track::StingChoir => Kind::Sting,
            Track::AmbSanctuary
            | Track::AmbForest
            | Track::AmbVillage
            | Track::AmbGarden
            | Track::AmbWorkings
            | Track::AmbResonance
            | Track::AmbInner
            | Track::AmbSeat
            | Track::AmbThirst
            | Track::AmbBelow
            | Track::Fire
            | Track::Water => Kind::Ambience,
        }
    }

    /// 화로 곡이면 그 곡(0304 — 화로 곡은 한 번에 하나만 풀어 쥔다, `player`).
    pub const fn hearth(self) -> Option<Hearth> {
        match self {
            Track::Hearth(h) => Some(h),
            Track::Title
            | Track::GateOne
            | Track::GateTwo
            | Track::DeepOne
            | Track::DeepTwo
            | Track::LastFight
            | Track::FieldFight
            | Track::StingFall0
            | Track::StingFall1
            | Track::StingFall2
            | Track::StingGateDown
            | Track::StingWon
            | Track::StingChoir
            | Track::AmbSanctuary
            | Track::AmbForest
            | Track::AmbVillage
            | Track::AmbGarden
            | Track::AmbWorkings
            | Track::AmbResonance
            | Track::AmbInner
            | Track::AmbSeat
            | Track::AmbThirst
            | Track::AmbBelow
            | Track::Fire
            | Track::Water => None,
        }
    }

    /// 네이티브(PC · Android · iOS): ogg를 바이너리에 넣는다(0295 5.3절 — 묶음에 assets 폴더를 새로 싣지 않는다). 푸는 것은 들을 때.
    /// 웹은 넣지 않는다 — mp3를 따로 받는다(`player`).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn ogg(self) -> &'static [u8] {
        match self {
            Track::Title => include_bytes!("../assets/music/title.ogg"),
            Track::GateOne => include_bytes!("../assets/music/gate_one.ogg"),
            Track::GateTwo => include_bytes!("../assets/music/gate_two.ogg"),
            Track::DeepOne => include_bytes!("../assets/music/deep_one.ogg"),
            Track::DeepTwo => include_bytes!("../assets/music/deep_two.ogg"),
            Track::LastFight => include_bytes!("../assets/music/last_fight.ogg"),
            Track::FieldFight => include_bytes!("../assets/music/field_fight.ogg"),
            Track::StingFall0 => include_bytes!("../assets/music/sting_fall_0.ogg"),
            Track::StingFall1 => include_bytes!("../assets/music/sting_fall_1.ogg"),
            Track::StingFall2 => include_bytes!("../assets/music/sting_fall_2.ogg"),
            Track::StingGateDown => include_bytes!("../assets/music/sting_gate_down.ogg"),
            Track::Hearth(Hearth::Regret) => include_bytes!("../assets/music/hearth_regret.ogg"),
            Track::Hearth(Hearth::Snow) => include_bytes!("../assets/music/hearth_snow.ogg"),
            Track::Hearth(Hearth::Harp) => include_bytes!("../assets/music/hearth_harp.ogg"),
            Track::Hearth(Hearth::Midvinter) => {
                include_bytes!("../assets/music/hearth_midvinter.ogg")
            }
            Track::StingWon => include_bytes!("../assets/music/sting_won.ogg"),
            Track::StingChoir => include_bytes!("../assets/music/sting_choir.ogg"),
            Track::AmbSanctuary => include_bytes!("../assets/music/amb_sanctuary.ogg"),
            Track::AmbForest => include_bytes!("../assets/music/amb_forest.ogg"),
            Track::AmbVillage => include_bytes!("../assets/music/amb_village.ogg"),
            Track::AmbGarden => include_bytes!("../assets/music/amb_garden.ogg"),
            Track::AmbWorkings => include_bytes!("../assets/music/amb_workings.ogg"),
            Track::AmbResonance => include_bytes!("../assets/music/amb_resonance.ogg"),
            Track::AmbInner => include_bytes!("../assets/music/amb_inner.ogg"),
            Track::AmbSeat => include_bytes!("../assets/music/amb_seat.ogg"),
            Track::AmbThirst => include_bytes!("../assets/music/amb_thirst.ogg"),
            Track::AmbBelow => include_bytes!("../assets/music/amb_below.ogg"),
            Track::Fire => include_bytes!("../assets/music/amb_fire.ogg"),
            Track::Water => include_bytes!("../assets/music/amb_water.ogg"),
        }
    }
}

/// 화로 곡(0303 · 0304): 둘째 듣기에서 "좋다"였던 넷. 파일 · 출처 · 자른 곳은 `make_audio.py`의 `MUSIC`(`hearth_<이름>`) ·
/// `assets/LICENSES.md`, CC BY 셋의 표기 줄은 설정의 "만든 이들". 화로 창에 들 때마다 다음 곡 — 차례는 `Rotation`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hearth {
    /// Regret - Short Emotional Piano(Wolfgang_, CC0) — 47초 피아노, 잦아든 끝에서 처음으로.
    Regret,
    /// A Warm Fireplace(Snowy Cozyness — MouthlessGames, CC BY 3.0) — 피아노 + 기타, 되풀이되는 마디 넷(52초)을 고리로.
    Snow,
    /// Soft Mysterious Harp Loop(VWolfdog, CC BY 3.0) — 55초 하프 고리 그대로.
    Harp,
    /// Midvinter(Scott Buckley, CC BY 4.0) — 4분 34초 가운데 첫 악구(58초, 피아노의 자장가)만.
    Midvinter,
}

impl Hearth {
    pub const ALL: [Hearth; 4] = [
        Hearth::Regret,
        Hearth::Snow,
        Hearth::Harp,
        Hearth::Midvinter,
    ];
}

/// 화로 곡의 차례(0304 — 사장 2026-12-04 "화로곡은 넷 중에 랜덤 하던 순차적으로 틀던 하자"): 넷을 섞어 그 차례로 화로에 들 때마다
/// 하나씩, 다 돌면 다시 섞는다 — 새 바퀴의 첫 곡은 지난 바퀴의 끝 곡이 아니다(같은 곡이 연달아 나지 않는다). 창이 열려 있는 동안은 같은
/// 곡이 고리로 돈다. 앱이 쥔다(그 판의 기억 — 기록 · prefs에 없다). 순수: 씨앗이 같으면 차례도 같다(시험), 씨앗은 앱이 벽시계에서.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rotation {
    order: [Hearth; 4],
    /// `order`에서 다음에 낼 자리(4 = 다 돌았다 — 다음 들름에 새로 섞는다).
    next: usize,
    /// 마지막으로 낸 곡(새 바퀴의 첫 곡과 견준다) · 지금 도는 곡(창이 열려 있으면).
    last: Option<Hearth>,
    playing: Option<Hearth>,
    seed: u32,
}

impl Rotation {
    pub const fn new(seed: u32) -> Rotation {
        Rotation {
            order: Hearth::ALL,
            next: 4,
            last: None,
            playing: None,
            // xorshift는 0에서 멈춘다.
            seed: if seed == 0 { 0x9E37_79B9 } else { seed },
        }
    }

    /// 프레임마다: 화로 창이 열려 있나. 닫혀 있다가 열리는 순간(화로에 들름) 다음 곡을 꺼낸다 — 열려 있는 동안은 그대로.
    /// 돌려주는 것 = 지금 들려야 할 화로 곡(닫혀 있으면 없다).
    pub fn visit(&mut self, open: bool) -> Option<Hearth> {
        self.playing = match (open, self.playing) {
            (false, _) => None,
            (true, Some(h)) => Some(h),
            (true, None) => Some(self.draw()),
        };
        self.playing
    }

    /// 지금 도는 화로 곡(창이 닫혀 있으면 없다 — 마지막 `visit` 그대로).
    pub const fn now(&self) -> Option<Hearth> {
        self.playing
    }

    /// 다음 곡(바퀴가 끝났으면 새로 섞는다).
    fn draw(&mut self) -> Hearth {
        if self.next >= self.order.len() {
            self.order = deal(self.last, &mut self.seed);
            self.next = 0;
        }
        let h = self.order[self.next];
        self.next += 1;
        self.last = Some(h);
        h
    }
}

impl Default for Rotation {
    fn default() -> Rotation {
        Rotation::new(0)
    }
}

/// 한 바퀴의 차례: 넷을 고르게 섞고(Fisher–Yates · xorshift32), 첫 곡이 `last`(지난 바퀴의 끝 곡)이면 남은 셋 가운데 하나와 바꾼다.
pub fn deal(last: Option<Hearth>, seed: &mut u32) -> [Hearth; 4] {
    let mut roll = |n: usize| {
        *seed ^= *seed << 13;
        *seed ^= *seed >> 17;
        *seed ^= *seed << 5;
        *seed as usize % n
    };
    let mut order = Hearth::ALL;
    let n = order.len();
    for i in (1..n).rev() {
        let j = roll(i + 1);
        order.swap(i, j);
    }
    if last == Some(order[0]) {
        let j = 1 + roll(n - 1);
        order.swap(0, j);
    }
    order
}

/// 문지기 싸움의 곡 묶음(0406) — 지역마다 하나(`StageDef::fight`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fight {
    /// 앞쪽 문지기 넷(1 ~ 4지역): 0296의 짝 그대로.
    Old,
    /// 뒤쪽 문지기 넷(5 ~ 8지역): 한 곡의 합창 없는 판 → 있는 판.
    Deep,
    /// 마지막 싸움(9지역 — 놓지 못한 실): 한 곡이 끝까지.
    Last,
}

/// 곡의 자리(0296): 어느 자리에 어느 곡이 서는지는 `Slot::track` 한 곳 — 곡을 바꾸거나 빈 자리를 채울 때 그 한 줄
/// (새 곡이면 `Track`의 갈래 · `make_audio.py`의 `MUSIC` 한 줄 · `assets/LICENSES.md` 한 줄과 함께).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Title,
    /// 화로(쉬는 창이 열려 있는 동안) — 그때 차례인 곡(0304 `Rotation`).
    Hearth(Hearth),
    /// 문지기 싸움 — 깨어날 때부터 체력 반까지.
    GateOne(Fight),
    /// 문지기가 2단계로 깨어난 뒤.
    GateTwo(Fight),
    /// 필드 보스와 싸우는 동안(0406).
    Field,
}

impl Slot {
    pub const fn track(self) -> Option<Track> {
        match self {
            Slot::Title => Some(Track::Title),
            // 0304: 둘째 듣기에서 "좋다"였던 넷을 돌린다(0303은 CC0 하나 — Regret만이었다).
            Slot::Hearth(h) => Some(Track::Hearth(h)),
            Slot::GateOne(Fight::Old) => Some(Track::GateOne),
            Slot::GateTwo(Fight::Old) => Some(Track::GateTwo),
            Slot::GateOne(Fight::Deep) => Some(Track::DeepOne),
            Slot::GateTwo(Fight::Deep) => Some(Track::DeepTwo),
            Slot::GateOne(Fight::Last) | Slot::GateTwo(Fight::Last) => Some(Track::LastFight),
            Slot::Field => Some(Track::FieldFight),
        }
    }

    /// 이 자리의 곡과 **소리 없이 같이 도는** 곡(0406): 뒤쪽 문지기의 1단계 밑에서 합창 있는 판이 같은 박으로 돈다 — 2단계에서 둘이
    /// 바뀌면 곡은 끊기지 않고 합창만 얹힌다. 다른 자리는 서로 다른 곡이라 짝이 없다.
    pub const fn mate(self) -> Option<Track> {
        match self {
            Slot::GateOne(Fight::Deep) => Slot::GateTwo(Fight::Deep).track(),
            Slot::GateOne(Fight::Old | Fight::Last)
            | Slot::GateTwo(_)
            | Slot::Title
            | Slot::Hearth(_)
            | Slot::Field => None,
        }
    }

    /// 이 자리의 앞 단계에서 울리던 같은 연주(0406 보탬): 합창 판이 같이 돌지 못했으면 2단계에도 이것을 그대로 잇는다(`Loops::play`).
    pub const fn lead(self) -> Option<Track> {
        match self {
            Slot::GateTwo(Fight::Deep) => Slot::GateOne(Fight::Deep).track(),
            Slot::GateTwo(Fight::Old | Fight::Last)
            | Slot::GateOne(_)
            | Slot::Title
            | Slot::Hearth(_)
            | Slot::Field => None,
        }
    }

    /// 앞 단계에서 이 자리로 넘어온 순간의 짧은 신호(0406 보탬): 곡이 끊기지 않고 합창만 얹히는데, 그 합창이 곡의 32 ~ 89초에서 아주
    /// 작거나 없어 바뀐 줄 모른다. 다른 자리는 곡이 통째로 바뀌거나 그대로라 신호가 없다.
    pub const fn cue(self) -> Option<Track> {
        match self {
            Slot::GateTwo(Fight::Deep) => Some(Track::StingChoir),
            Slot::GateTwo(Fight::Old | Fight::Last)
            | Slot::GateOne(_)
            | Slot::Title
            | Slot::Hearth(_)
            | Slot::Field => None,
        }
    }
}

/// 어디에 있나.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// 타이틀 쪽 화면(타이틀 · 슬롯 · 타이틀에서 연 설정 · 개발 창).
    Title,
    /// 판 위의 지역 — 그 지역의 환경음(`StageDef::ambience`).
    Region(Track),
    /// 지역이 아닌 싸움터(개발 아레나).
    Arena,
    /// 크레딧(0392 걸음 7) — 어디서 열었든.
    Credits,
}

/// 크레딧의 곡(0392 걸음 7): 새 파일 없이 있는 곡에서 고른다(따로 받는 소리의 예산이 찼다 — 0392 12절). 화로 곡 Midvinter —
/// 고리 하나가 58초라 크레딧(한 분 남짓)에 한 번 흐르고, 화로는 방랑자가 쥔 것을 내려놓고 쉬는 하나뿐인 자리라 "쥔 손을 편" 뒤의
/// 자리에 맞는다. 타이틀 곡은 크레딧이 끝나면 바로 타이틀에서 다시 울리니 겹친다.
pub const CREDITS_PIECE: Hearth = Hearth::Midvinter;

/// 문지기 싸움의 때.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gate {
    /// 문지기가 없거나 이미 쓰러졌다.
    Away,
    /// 곧 싸울 수 있다 — 곡을 미리 읽어 쥔다(네이티브는 푸는 동안 멈칫하므로 싸움 한가운데서 읽지 않는다).
    Near,
    One,
    Two,
}

/// 필드 보스와의 때(0406).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    /// 이 지역에 없거나 이미 쓰러졌다.
    Away,
    /// 서 있지만 싸우지 않는다(엎드려 기다린다 · 제 터로 돌아간다) — 곡을 읽어 쥐기만 한다(12초라 작다).
    Near,
    /// 싸우는 중 — 일어서는 순간부터, 쓰러지거나 놓아 줄 때까지.
    On,
}

/// 판의 단계 → 문지기 싸움의 때. `keeper` = 이 지역에 문지기가 있다(서막 숲은 없다), `roused` = 문지기가 2단계로 깨어났다(체력 반 —
/// 월드의 `Enemy::roused`), `eager` = 지역에 들 때부터 곡을 쥔다: 네이티브는 푸는 동안 멈칫하므로 화면이 어두운 그때 읽고(첫 게임 0081의
/// 교훈), 웹은 받는 동안 게임이 도니 문이 열린 뒤에 받는다(폰 브라우저의 메모리를 지역 내내 쓰지 않는다).
/// 깨어나는 2초(`Phase::Waking`)부터 1단계 곡이 오른다 — 따로 등장의 짧은 곡은 없다(깨어남의 땅울림이 그 자리).
pub fn gate(phase: crate::stage::Phase, keeper: bool, roused: bool, eager: bool) -> Gate {
    use crate::stage::Phase;
    match phase {
        _ if !keeper => Gate::Away,
        Phase::Entrance | Phase::Waves(_) if eager => Gate::Near,
        Phase::Entrance | Phase::Waves(_) => Gate::Away,
        Phase::GateOpen => Gate::Near,
        Phase::Waking(_) | Phase::Duel if roused => Gate::Two,
        Phase::Waking(_) | Phase::Duel => Gate::One,
        Phase::Core | Phase::Down | Phase::Cleared => Gate::Away,
    }
}

/// 곡을 고를 때 보는 것. 앱이 장면 · 판 · 월드에서 프레임마다 한 번 채운다(`App::listen`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Listen {
    pub place: Place,
    /// 화로 창이 열려 있으면 그때 차례인 화로 곡(0304 — `Rotation::visit`).
    pub hearth: Option<Hearth>,
    /// 이 지역에 화로가 있다(화롯불을 미리 읽는다).
    pub hearths: bool,
    /// 불 붙은 화로에 가까운 정도 0..1(멀면 0).
    pub fire: f32,
    /// 이 지역에 물길이 있다(물소리를 미리 읽는다 — 0390 6절).
    pub channels: bool,
    /// 흐르는 물에 가까운 정도 0..1(멀거나 다 말랐으면 0).
    pub water: f32,
    pub gate: Gate,
    /// 문지기 싸움의 곡 묶음(지역의 `StageDef::fight`, 아레나는 그 문지기의 지역).
    pub fight: Fight,
    pub field: Field,
    /// 쓰러지는 장면이 흐른다(0175).
    pub fallen: bool,
    /// 지금까지 쓰러진 수(짧은 곡 셋을 차례로 — 다음 것을 미리 읽는다).
    pub falls: u32,
    /// 싸움 화면 위에 창이 떠 있다(멈춤 · 화로 · 상인 · 결과 …).
    pub menu: bool,
}

/// 미리 읽어 쥐고 있을 것(가장 많을 때: 문지기 곡 둘 · 그 짧은 곡 둘 · 다음 쓰러짐 곡 · 화롯불 · 물소리 · 필드 보스의 북).
pub type Warm = [Option<Track>; 8];

/// 고른 결과.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Choice {
    pub music: Option<Track>,
    /// 곡과 소리 없이 같이 도는 고리(`Slot::mate`).
    pub mate: Option<Track>,
    /// 합창 판이 같이 돌지 못했을 때 그대로 이을 앞 단계의 곡(`Slot::lead`).
    pub lead: Option<Track>,
    /// 앞 단계에서 넘어온 순간의 신호(`Slot::cue` — 넘어왔는지는 `Choice::crossed`).
    pub cue: Option<Track>,
    pub ambience: Option<Track>,
    /// 화롯불의 크기 0..1.
    pub fire: f32,
    /// 흐르는 물의 크기 0..1.
    pub water: f32,
    /// 합성 환경음(지역이 아닌 싸움터의 대신).
    pub synth: bool,
    /// 곡을 낮춘다(싸움 위의 창 — 화로의 곡은 낮추지 않는다).
    pub duck_music: bool,
    /// 환경음을 낮춘다(창이 떠 있거나 쓰러지는 동안 — 짧은 곡이 들리게).
    pub duck_ambience: bool,
    pub warm: Warm,
}

impl Choice {
    /// 지난 프레임이 짝이 도는 1단계였고(`paired`) 지금 그 2단계면 낼 신호. 크레딧 창에 다녀오거나 2단계부터 시작한 판에서는 없다.
    pub fn crossed(&self, paired: bool) -> Option<Track> {
        self.cue.filter(|_| paired)
    }

    /// 읽어서 쥘 것 — 들릴 것 · 짝 · 미리 읽을 것(화롯불 · 물소리의 크기는 따로 본다). 읽기와 놓기가 같은 목록을 본다: 짝을 빠뜨리면
    /// 미리 읽지 않는 아레나에서 합창 판이 읽히지 않는다(0406).
    pub fn held(&self) -> impl Iterator<Item = Track> + '_ {
        [self.music, self.ambience, self.mate]
            .into_iter()
            .chain(self.warm)
            .flatten()
    }
}

/// 지금 들려야 할 것(0296). 타이틀 = 타이틀 곡만. 지역 = 그 지역의 환경음 + 가까운 화롯불, 곡은 보스와 싸우는 동안(문지기는 단계마다)과
/// 화로 창이 열린 동안(0303 — 화로 곡, 화롯불이 그 밑에)뿐. 쓰러지는 동안은 곡을 내린다(짧은 곡이 대신 난다 — `sting`).
pub fn choose(l: &Listen) -> Choice {
    let quiet = Choice {
        music: None,
        mate: None,
        lead: None,
        cue: None,
        ambience: None,
        fire: 0.0,
        water: 0.0,
        synth: false,
        duck_music: false,
        duck_ambience: false,
        warm: [None; 8],
    };
    // 싸움의 자리: 문지기가 먼저, 아니면 필드 보스.
    let slot = match (l.gate, l.field) {
        (Gate::One, _) => Some(Slot::GateOne(l.fight)),
        (Gate::Two, _) => Some(Slot::GateTwo(l.fight)),
        (Gate::Away | Gate::Near, Field::On) => Some(Slot::Field),
        (Gate::Away | Gate::Near, Field::Away | Field::Near) => None,
    };
    let fight = slot.and_then(Slot::track);
    let mate = slot.and_then(Slot::mate);
    let (lead, cue) = (slot.and_then(Slot::lead), slot.and_then(Slot::cue));
    let next_cue = Slot::GateTwo(l.fight).cue();
    match l.place {
        Place::Title => Choice {
            music: Slot::Title.track(),
            ..quiet
        },
        // 크레딧: 곡 하나만(환경음 · 화롯불 · 물소리는 내려간다). 화로에서 열었으면 울리던 화로 곡 그대로 — 풀어 둔 화로 곡은
        // 어느 때에도 하나다(0304).
        Place::Credits => Choice {
            music: Slot::Hearth(l.hearth.unwrap_or(CREDITS_PIECE)).track(),
            ..quiet
        },
        // 아레나: 문지기 시나리오면 그 곡, 밑에는 합성 환경음. 미리 읽지 않는다(개발판) — 신호만은 1단계 동안 읽어 둔다.
        Place::Arena => {
            let mut warm = quiet.warm;
            warm[0] = next_cue.filter(|_| mate.is_some());
            Choice {
                music: fight,
                mate,
                lead,
                cue,
                synth: true,
                duck_music: l.menu,
                duck_ambience: l.menu,
                warm,
                ..quiet
            }
        }
        Place::Region(ambience) => {
            let music = match l.hearth {
                _ if l.fallen => None,
                Some(h) => Slot::Hearth(h).track(),
                None => fight,
            };
            let keeper = !matches!(l.gate, Gate::Away);
            Choice {
                music,
                mate: mate.filter(|_| music == fight),
                lead: lead.filter(|_| music == fight),
                cue: cue.filter(|_| music == fight),
                ambience: Some(ambience),
                fire: if l.hearth.is_some() {
                    1.0
                } else {
                    l.fire.clamp(0.0, 1.0)
                },
                water: l.water.clamp(0.0, 1.0),
                synth: false,
                duck_music: l.menu && l.hearth.is_none(),
                duck_ambience: l.menu || l.fallen,
                warm: [
                    Some(sting(Moment::Fall, l.falls)),
                    l.hearths.then_some(Track::Fire),
                    l.channels.then_some(Track::Water),
                    keeper.then(|| Slot::GateOne(l.fight).track()).flatten(),
                    keeper.then(|| Slot::GateTwo(l.fight).track()).flatten(),
                    keeper.then_some(sting(Moment::GateDown, 0)),
                    next_cue.filter(|_| keeper),
                    if l.field == Field::Away {
                        None
                    } else {
                        Slot::Field.track()
                    },
                ],
            }
        }
    }
}

/// 한 번 나는 순간(짧은 곡). 이김의 곡은 0303(둘째 듣기 R2-M10-6)부터 — 핵을 쥐어 아래 길이 열릴 때.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moment {
    /// 방랑자가 쓰러졌다.
    Fall,
    /// 문지기가 쓰러졌다.
    GateDown,
    /// 핵을 쥐어 아래 길이 열렸다(0303 — 마지막 핵은 끝 장면이 따로라 없다).
    Won,
}

/// 그 순간의 짧은 곡. `nth` = 그 순간이 몇 번째인가(쓰러짐은 셋을 차례로 돈다).
pub const fn sting(m: Moment, nth: u32) -> Track {
    match m {
        Moment::Fall => match nth % 3 {
            0 => Track::StingFall0,
            1 => Track::StingFall1,
            _ => Track::StingFall2,
        },
        Moment::GateDown => Track::StingGateDown,
        Moment::Won => Track::StingWon,
    }
}

/// 화롯불 · 흐르는 물이 들리는 정도(0..1): 불 붙은 화로(물이 닿은 칸)까지 `dist` m — `full` 안이면 가득, `reach` 밖이면 0, 사이는 부드럽게.
pub fn near(dist: f32, full: f32, reach: f32) -> f32 {
    let k = ((reach - dist) / (reach - full).max(1e-3)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn region(ambience: Track) -> Listen {
        Listen {
            place: Place::Region(ambience),
            hearth: None,
            hearths: true,
            fire: 0.0,
            channels: false,
            water: 0.0,
            gate: Gate::Away,
            fight: Fight::Old,
            field: Field::Away,
            fallen: false,
            falls: 0,
            menu: false,
        }
    }

    fn title() -> Listen {
        Listen {
            place: Place::Title,
            hearths: false,
            ..region(Track::AmbSanctuary)
        }
    }

    #[test]
    fn the_title_plays_its_track_alone() {
        let c = choose(&title());
        assert_eq!(c.music, Some(Track::Title));
        assert_eq!((c.ambience, c.synth, c.fire), (None, false, 0.0));
        assert_eq!(c.warm, [None; 8], "타이틀은 판의 곡을 미리 읽지 않는다");
    }

    /// 0392 걸음 7: 크레딧은 곡 하나만 — 어디서 열었든 환경음 · 화롯불 · 물소리 · 싸움 곡은 내려가고, 미리 읽는 것도 없다.
    /// 화로에서 열었으면 울리던 화로 곡 그대로(화로 곡 둘이 한꺼번에 풀리지 않는다 — 0304).
    #[test]
    fn the_credits_play_one_piece_and_nothing_else() {
        let mut l = region(Track::AmbThirst);
        l.place = Place::Credits;
        (l.fire, l.water, l.channels, l.gate, l.menu) = (1.0, 1.0, true, Gate::Two, true);
        let c = choose(&l);
        assert_eq!(c.music, Some(Track::Hearth(CREDITS_PIECE)));
        assert_eq!(
            (c.ambience, c.synth, c.fire, c.water),
            (None, false, 0.0, 0.0)
        );
        assert!(!c.duck_music, "크레딧의 곡은 낮추지 않는다");
        assert_eq!(c.warm, [None; 8]);
        for h in Hearth::ALL {
            l.hearth = Some(h);
            assert_eq!(choose(&l).music, Some(Track::Hearth(h)), "{h:?}");
        }
    }

    #[test]
    fn every_region_has_its_own_ambience_and_no_music() {
        let mut seen = Vec::new();
        for def in crate::stage::STAGES {
            assert_eq!(def.ambience.kind(), Kind::Ambience, "{:?}", def.ambience);
            assert_ne!(def.ambience, Track::Fire, "화롯불은 지역의 환경음이 아니다");
            assert_ne!(def.ambience, Track::Water, "물소리는 물길 곁의 것이다");
            assert!(!seen.contains(&def.ambience), "지역마다 다른 환경음");
            seen.push(def.ambience);
            let c = choose(&region(def.ambience));
            assert_eq!(c.ambience, Some(def.ambience));
            assert_eq!(c.music, None, "지역은 환경음만(사장 2026-12-01)");
            assert!(!c.synth, "지역에서는 합성 환경음을 틀지 않는다");
        }
    }

    #[test]
    fn the_gatekeeper_fight_has_a_track_per_phase() {
        let mut l = region(Track::AmbVillage);
        l.gate = Gate::One;
        let one = choose(&l);
        l.gate = Gate::Two;
        let two = choose(&l);
        assert_eq!(one.music, Some(Track::GateOne));
        assert_eq!(two.music, Some(Track::GateTwo));
        assert_ne!(one.music, two.music, "단계마다 다른 곡(사장 2026-12-01)");
        assert_eq!(
            one.ambience,
            Some(Track::AmbVillage),
            "환경음은 밑에 남는다"
        );
        // 개발 아레나의 문지기 시나리오도 같은 곡.
        l.place = Place::Arena;
        assert_eq!(choose(&l).music, Some(Track::GateTwo));
    }

    /// 0406: 지역마다 제 묶음 — 앞쪽 넷은 있던 짝 그대로, 뒤쪽 넷은 합창 없는 판 → 있는 판, 마지막 싸움은 한 곡이 끝까지.
    #[test]
    fn later_keepers_and_the_last_fight_have_their_own_music() {
        use crate::stage::{REGIONS, STAGES};
        let pair = |def: &crate::stage::StageDef| {
            let mut l = region(def.ambience);
            l.fight = def.fight;
            [Gate::One, Gate::Two].map(|g| {
                l.gate = g;
                choose(&l).music.unwrap()
            })
        };
        for (i, def) in STAGES[..REGIONS].iter().enumerate() {
            let want = match i {
                0..=3 => [Track::GateOne, Track::GateTwo],
                4..=7 => [Track::DeepOne, Track::DeepTwo],
                _ => [Track::LastFight, Track::LastFight],
            };
            assert_eq!(pair(def), want, "{i}째 지역");
        }
        // 그 지역의 곡만 미리 읽는다(다른 묶음은 풀지 않는다).
        let mut l = region(Track::AmbSeat);
        (l.gate, l.fight) = (Gate::Near, Fight::Deep);
        let warm = choose(&l).warm;
        for t in [Track::DeepOne, Track::DeepTwo, Track::StingGateDown] {
            assert!(warm.contains(&Some(t)), "{t:?}");
        }
        for t in [Track::GateOne, Track::GateTwo, Track::LastFight] {
            assert!(!warm.contains(&Some(t)), "{t:?}");
        }
    }

    /// 0406: 합창 있는 판은 1단계 동안 소리 없이 같이 돈다 — 다른 자리에는 짝이 없고, 화로 · 쓰러짐이 싸움 곡을 밀어내면 짝도 없다.
    #[test]
    fn the_choir_runs_silently_under_the_first_phase() {
        let mut l = region(Track::AmbThirst);
        (l.gate, l.fight) = (Gate::One, Fight::Deep);
        let c = choose(&l);
        assert_eq!(
            (c.music, c.mate),
            (Some(Track::DeepOne), Some(Track::DeepTwo))
        );
        l.gate = Gate::Two;
        let c = choose(&l);
        assert_eq!((c.music, c.mate), (Some(Track::DeepTwo), None));
        l.gate = Gate::One;
        l.fallen = true;
        assert_eq!(choose(&l).mate, None);
        l.fallen = false;
        l.hearth = Some(Hearth::Harp);
        assert_eq!(choose(&l).mate, None);
        l.hearth = None;
        for f in [Fight::Old, Fight::Last] {
            l.fight = f;
            assert_eq!(choose(&l).mate, None, "{f:?}");
        }
        // 같이 도는 두 판은 길이가 같아야 한다(어긋나면 바뀔 때 박이 튄다) — 원본이 같은 길이의 고리다.
        let len = |t: Track| ogg_samples(t.ogg());
        assert_eq!(len(Track::DeepOne), len(Track::DeepTwo));
        // 미리 읽지 않는 아레나에서도 짝을 읽어 쥔다.
        l.place = Place::Arena;
        l.fight = Fight::Deep;
        let c = choose(&l);
        assert!(!c.warm.contains(&Some(Track::DeepTwo)));
        assert!(c.held().any(|t| t == Track::DeepTwo));
    }

    /// 0406 보탬: 1단계 → 2단계로 넘어온 그 프레임에만 합창의 외침 하나. 1단계 동안 읽어 두고, 다른 싸움에는 없다.
    #[test]
    fn the_choir_announces_itself_once_when_the_second_phase_begins() {
        for place in [Place::Region(Track::AmbThirst), Place::Arena] {
            let mut l = region(Track::AmbThirst);
            (l.place, l.gate, l.fight) = (place, Gate::One, Fight::Deep);
            let one = choose(&l);
            assert_eq!(one.crossed(true), None);
            assert!(one.held().any(|t| t == Track::StingChoir), "{place:?}");
            l.gate = Gate::Two;
            let two = choose(&l);
            assert_eq!(two.crossed(one.mate.is_some()), Some(Track::StingChoir));
            assert_eq!(two.crossed(two.mate.is_some()), None, "한 번만");
            assert_eq!(two.lead, Some(Track::DeepOne));
            // 크레딧 창에 다녀오면 다시 나지 않는다.
            l.place = Place::Credits;
            let away = choose(&l);
            assert_eq!((away.cue, away.lead), (None, None));
            assert_eq!(two.crossed(away.mate.is_some()), None);
        }
        for f in [Fight::Old, Fight::Last] {
            let mut l = region(Track::AmbSeat);
            (l.gate, l.fight) = (Gate::Two, f);
            let c = choose(&l);
            assert_eq!((c.cue, c.lead), (None, None), "{f:?}");
            assert!(!c.held().any(|t| t == Track::StingChoir), "{f:?}");
        }
    }

    /// ogg의 표본 수: 마지막 쪽 머리말의 자리(granule).
    fn ogg_samples(b: &[u8]) -> u64 {
        let at = b.windows(4).rposition(|w| w == b"OggS").unwrap();
        u64::from_le_bytes(b[at + 6..at + 14].try_into().unwrap())
    }

    /// 0406: 필드 보스의 북은 싸우는 동안만 — 엎드려 있거나 제 터로 돌아가면 없다. 문지기 싸움 · 화로 · 쓰러짐이 먼저다.
    #[test]
    fn field_drums_play_only_while_the_field_boss_fights() {
        let mut l = region(Track::AmbInner);
        assert_eq!(
            choose(&l)
                .warm
                .iter()
                .flatten()
                .filter(|t| **t == Track::FieldFight)
                .count(),
            0
        );
        l.field = Field::Near;
        let c = choose(&l);
        assert_eq!(c.music, None, "기다리는 동안은 환경음만");
        assert!(c.warm.contains(&Some(Track::FieldFight)), "미리 읽어 쥔다");
        l.field = Field::On;
        assert_eq!(choose(&l).music, Some(Track::FieldFight));
        l.gate = Gate::Two;
        assert_eq!(choose(&l).music, Some(Track::GateTwo));
        l.gate = Gate::Near;
        l.fallen = true;
        assert_eq!(choose(&l).music, None);
        l.fallen = false;
        l.hearth = Some(Hearth::Snow);
        assert_eq!(choose(&l).music, Some(Track::Hearth(Hearth::Snow)));
    }

    #[test]
    fn the_stage_phase_tells_when_the_fight_music_plays() {
        use crate::stage::Phase;
        // 깨어나는 순간부터 1단계, 체력 반에서 2단계, 쓰러지면 곡이 내려간다.
        assert_eq!(gate(Phase::Waking(0.0), true, false, false), Gate::One);
        assert_eq!(gate(Phase::Duel, true, false, true), Gate::One);
        assert_eq!(gate(Phase::Duel, true, true, true), Gate::Two);
        for p in [Phase::Core, Phase::Down, Phase::Cleared] {
            assert_eq!(gate(p, true, true, true), Gate::Away, "{p:?}");
        }
        // 미리 읽기: 네이티브는 지역에 들 때부터, 웹은 문이 열린 뒤에.
        for p in [Phase::Entrance, Phase::Waves(1)] {
            assert_eq!(gate(p, true, false, true), Gate::Near, "{p:?}");
            assert_eq!(gate(p, true, false, false), Gate::Away, "{p:?}");
        }
        assert_eq!(gate(Phase::GateOpen, true, false, false), Gate::Near);
        // 문지기가 없는 지역(서막 숲)은 어느 단계에서도 곡이 없다.
        for p in [Phase::Entrance, Phase::GateOpen, Phase::Duel] {
            assert_eq!(gate(p, false, false, true), Gate::Away, "{p:?}");
        }
    }

    #[test]
    fn the_fight_tracks_are_read_before_the_fight() {
        let mut l = region(Track::AmbSanctuary);
        assert!(!choose(&l).warm.contains(&Some(Track::GateOne)));
        for gate in [Gate::Near, Gate::One, Gate::Two] {
            l.gate = gate;
            let warm = choose(&l).warm;
            for t in [Track::GateOne, Track::GateTwo, Track::StingGateDown] {
                assert!(warm.contains(&Some(t)), "{gate:?}: {t:?}");
            }
        }
    }

    #[test]
    fn every_hearth_piece_plays_over_a_full_fire() {
        // 넷 어느 곡이든(0304): 자리의 곡이 그대로 나고, 화롯불은 가득 그 밑에.
        for h in Hearth::ALL {
            let mut l = region(Track::AmbSanctuary);
            l.hearth = Some(h);
            l.menu = true;
            let c = choose(&l);
            assert_eq!(c.music, Slot::Hearth(h).track());
            assert_eq!(c.music, Some(Track::Hearth(h)));
            assert_eq!(c.fire, 1.0, "{h:?}: 화로 창이 열리면 화롯불이 가득");
            assert!(!c.duck_music, "{h:?}: 화로의 곡은 낮추지 않는다");
            assert!(c.duck_ambience, "{h:?}: 지역의 환경음은 낮춘다");
            assert_eq!(c.ambience, Some(Track::AmbSanctuary));
            assert!(
                !c.warm.contains(&Some(Track::Hearth(h))),
                "{h:?}: 화로 곡은 미리 읽지 않는다(창을 열 때 읽는다)"
            );
        }
    }

    /// 화로에 `n`번 들른 차례(들를 때마다 창을 열고 몇 프레임 두었다 닫는다).
    fn visits(seed: u32, n: usize) -> Vec<Hearth> {
        let mut r = Rotation::new(seed);
        let mut out = Vec::new();
        for _ in 0..n {
            assert_eq!(r.visit(false), None, "닫혀 있으면 곡이 없다");
            let h = r.visit(true).unwrap();
            for _ in 0..30 {
                assert_eq!(r.visit(true), Some(h), "창이 열려 있는 동안은 같은 곡");
            }
            out.push(h);
        }
        out
    }

    #[test]
    fn each_round_of_hearth_visits_plays_all_four_once() {
        for seed in [1, 7, 0xDEAD_BEEF, 0, u32::MAX, 12_345] {
            let seen = visits(seed, 4 * 50);
            for (i, round) in seen.chunks(4).enumerate() {
                for h in Hearth::ALL {
                    assert_eq!(
                        round.iter().filter(|x| **x == h).count(),
                        1,
                        "씨앗 {seed} · {i}째 바퀴 {round:?}: 넷이 한 번씩"
                    );
                }
            }
        }
    }

    #[test]
    fn the_same_hearth_piece_never_plays_twice_in_a_row() {
        for seed in 1..200u32 {
            let seen = visits(seed, 40);
            for w in seen.windows(2) {
                assert_ne!(
                    w[0], w[1],
                    "씨앗 {seed}: 바퀴의 이음에서도 연달아 나지 않는다 {seen:?}"
                );
            }
        }
        // `deal`만으로도: 지난 끝 곡은 새 바퀴의 첫 곡이 아니다.
        for h in Hearth::ALL {
            for seed in 1..100u32 {
                let mut s = seed;
                assert_ne!(deal(Some(h), &mut s)[0], h);
            }
        }
    }

    #[test]
    fn the_hearth_order_is_shuffled_by_the_seed_and_repeats_with_it() {
        assert_eq!(visits(42, 12), visits(42, 12), "씨앗이 같으면 같은 차례");
        // 고르게 섞인다: 첫 곡이 넷 모두 나오고, 바퀴의 차례가 늘 같지 않다.
        let firsts: Vec<Hearth> = (1..400u32).map(|s| visits(s, 1)[0]).collect();
        for h in Hearth::ALL {
            let n = firsts.iter().filter(|x| **x == h).count();
            assert!((60..140).contains(&n), "{h:?}가 첫 곡인 씨앗 {n}/399");
        }
        let rounds = visits(9, 40);
        assert!(
            rounds.chunks(4).any(|r| r != &rounds[..4]),
            "바퀴마다 다시 섞는다"
        );
    }

    #[test]
    fn the_fire_is_heard_near_a_lit_hearth() {
        let mut l = region(Track::AmbGarden);
        assert_eq!(choose(&l).fire, 0.0);
        l.fire = 0.6;
        assert_eq!(choose(&l).fire, 0.6);
        // 가까움: 가득 → 0으로 고르게 준다.
        assert_eq!(near(1.0, 2.0, 12.0), 1.0);
        assert_eq!(near(12.0, 2.0, 12.0), 0.0);
        assert_eq!(near(40.0, 2.0, 12.0), 0.0);
        let mut last = 1.0;
        for d in 2..=12 {
            let k = near(d as f32, 2.0, 12.0);
            assert!(k <= last, "{d}m: {k} > {last}");
            last = k;
        }
        // 화로가 없는 지역(서막 숲)은 화롯불을 미리 읽지 않는다.
        assert!(choose(&l).warm.contains(&Some(Track::Fire)));
        l.hearths = false;
        assert!(!choose(&l).warm.contains(&Some(Track::Fire)));
    }

    #[test]
    fn running_water_is_heard_only_where_a_channel_runs() {
        let mut l = region(Track::AmbThirst);
        assert_eq!(choose(&l).water, 0.0);
        assert!(!choose(&l).warm.contains(&Some(Track::Water)));
        l.channels = true;
        assert!(choose(&l).warm.contains(&Some(Track::Water)));
        l.water = 0.4;
        assert_eq!(choose(&l).water, 0.4);
        // 물소리는 지역의 것 — 타이틀에서는 나지 않는다.
        l.place = Place::Title;
        assert_eq!(choose(&l).water, 0.0);
    }

    #[test]
    fn falling_takes_the_music_down_and_the_fall_stings_take_turns() {
        let mut l = region(Track::AmbWorkings);
        l.gate = Gate::Two;
        l.fallen = true;
        let c = choose(&l);
        assert_eq!(c.music, None, "쓰러지는 동안 싸움 곡은 내려간다");
        assert!(c.duck_ambience);
        let turns: Vec<Track> = (0..6).map(|n| sting(Moment::Fall, n)).collect();
        assert_eq!(turns[..3], turns[3..]);
        assert!(turns[0] != turns[1] && turns[1] != turns[2] && turns[0] != turns[2]);
        assert!(turns.iter().all(|t| t.kind() == Kind::Sting));
        assert_eq!(sting(Moment::GateDown, 7), Track::StingGateDown);
        assert_eq!(sting(Moment::Won, 3), Track::StingWon);
        // 다음에 날 쓰러짐 곡을 미리 읽는다.
        for n in 0..3 {
            l.falls = n;
            assert!(choose(&l).warm.contains(&Some(sting(Moment::Fall, n))));
        }
    }

    #[test]
    fn a_window_over_the_fight_ducks_the_music() {
        let mut l = region(Track::AmbSanctuary);
        l.gate = Gate::One;
        assert!(!choose(&l).duck_music);
        l.menu = true;
        let c = choose(&l);
        assert!(c.duck_music && c.duck_ambience);
        assert_eq!(c.music, Some(Track::GateOne), "멈춰도 곡은 그대로");
    }

    #[test]
    fn the_arena_keeps_the_synth_ambience() {
        let mut l = region(Track::AmbSanctuary);
        l.place = Place::Arena;
        let c = choose(&l);
        assert!(c.synth);
        assert_eq!((c.music, c.ambience), (None, None));
    }

    #[test]
    fn slots_hold_music_and_only_music() {
        let hearths = Hearth::ALL.map(Slot::Hearth);
        let fights = [Fight::Old, Fight::Deep, Fight::Last]
            .into_iter()
            .flat_map(|f| [Slot::GateOne(f), Slot::GateTwo(f)]);
        for s in [Slot::Title, Slot::Field]
            .into_iter()
            .chain(fights)
            .chain(hearths)
        {
            if let Some(t) = s.track() {
                assert_eq!(t.kind(), Kind::Music, "{s:?}");
            }
        }
    }

    /// ogg의 첫 장: "OggS" … 0x01 "vorbis" 판(4) 채널(1) 표본율(4).
    fn ogg_format(bytes: &[u8]) -> Option<(u8, u32)> {
        if bytes.get(..4)? != b"OggS" {
            return None;
        }
        let at = bytes.windows(7).position(|w| w == b"\x01vorbis")?;
        let ch = *bytes.get(at + 11)?;
        let rate = u32::from_le_bytes(bytes.get(at + 12..at + 16)?.try_into().ok()?);
        Some((ch, rate))
    }

    #[test]
    fn every_track_has_both_files_and_nothing_else_is_shipped() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/music");
        let mut names: Vec<&str> = ALL.iter().map(|t| t.file()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), ALL.len(), "파일 이름이 겹친다");
        for t in ALL {
            let ogg = std::fs::read(dir.join(format!("{}.ogg", t.file())))
                .unwrap_or_else(|_| panic!("{:?}: ogg가 없다", t));
            // 엔진(quad-snd)은 44.1kHz · 1~2채널만 제대로 푼다(KB reference/macroquad/audio.md).
            let (ch, rate) = ogg_format(&ogg).unwrap_or_else(|| panic!("{t:?}: ogg가 아니다"));
            assert_eq!(rate, 44_100, "{t:?}");
            let want = match t.kind() {
                Kind::Music | Kind::Sting => 2,
                Kind::Ambience => 1,
            };
            assert_eq!(ch, want, "{t:?}: 곡은 스테레오 · 환경음은 모노");
            #[cfg(not(target_arch = "wasm32"))]
            assert_eq!(t.ogg(), &ogg[..], "{t:?}: 바이너리에 든 것과 파일이 다르다");
            let mp3 = std::fs::metadata(dir.join(format!("{}.mp3", t.file())))
                .unwrap_or_else(|_| panic!("{:?}: mp3가 없다", t));
            assert!(mp3.len() > 10_000, "{t:?}: mp3가 비었다");
        }
        // 표에 없는 파일을 싣지 않는다(웹 배포 폴더에 그대로 복사된다).
        for e in std::fs::read_dir(&dir).unwrap() {
            let p = e.unwrap().path();
            let stem = p.file_stem().unwrap().to_str().unwrap().to_string();
            assert!(names.contains(&stem.as_str()), "표에 없는 파일 {p:?}");
        }
    }

    #[test]
    fn the_file_table_names_every_track_once() {
        // `ALL`에 빠진 갈래가 있으면 여기서 걸린다(갈래를 더하면 `file`의 match가 먼저 컴파일을 막는다).
        let count = |k: Kind| ALL.iter().filter(|t| t.kind() == k).count();
        assert_eq!(
            (
                count(Kind::Music),
                count(Kind::Sting),
                count(Kind::Ambience)
            ),
            (11, 6, 12)
        );
        // 화로 곡 넷이 다 `ALL`에 있다.
        for h in Hearth::ALL {
            assert!(ALL.contains(&Track::Hearth(h)), "{h:?}");
            assert_eq!(Track::Hearth(h).hearth(), Some(h));
        }
        assert_eq!(ALL.iter().filter(|t| t.hearth().is_some()).count(), 4);
    }
}
