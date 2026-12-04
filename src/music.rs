//! 음악 · 환경음(0296 — 첫 게임 nail `music.rs`의 꼴): **무엇이 들려야 하나**는 여기의 순수한 규칙(`choose`), 트는 일은 `player`.
//! 앱만 안다 — 월드는 소리를 모르고, 앱이 장면 · 월드의 상태를 `Listen`으로 한 번 모아 묻는다(사건의 소리는 `app/cue.rs` 그대로).
//!
//! - 사장의 판정(0296, 2026-12-01): **지역은 환경음만**, 곡은 타이틀 · 화로 · 문지기 싸움에만(+ 짧은 곡). 문지기 넷이 한 곡이고 단계마다
//!   다른 곡이다. 화로의 곡은 둘째 듣기(0303)에서 섰다 — Regret(Wolfgang_, CC0). 화롯불은 그 밑에 그대로.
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
    /// 쓰러짐의 짧은 곡 셋(Robin Lamb) — 쓰러질 때마다 차례로.
    StingFall0,
    StingFall1,
    StingFall2,
    /// 문지기가 쓰러진 순간(Dark Stinger 1 — Kresiek The Furry): 싸움 곡이 내려가고 낮은 울림 하나.
    StingGateDown,
    /// 화로(0303): Regret - Short Emotional Piano(Wolfgang_) — 49초 피아노, 잦아든 끝에서 처음으로.
    Hearth,
    /// 핵을 쥐어 아래 길이 열렸다(0303): Greta Sting(Kevin MacLeod, CC BY 4.0 — 크레딧은 설정의 "만든 이들").
    StingWon,
    AmbSanctuary,
    AmbForest,
    AmbVillage,
    AmbGarden,
    AmbWorkings,
    /// 화롯불(장작불 고리 + 타닥거림).
    Fire,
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
pub const ALL: [Track; 15] = [
    Track::Title,
    Track::GateOne,
    Track::GateTwo,
    Track::StingFall0,
    Track::StingFall1,
    Track::StingFall2,
    Track::StingGateDown,
    Track::Hearth,
    Track::StingWon,
    Track::AmbSanctuary,
    Track::AmbForest,
    Track::AmbVillage,
    Track::AmbGarden,
    Track::AmbWorkings,
    Track::Fire,
];

impl Track {
    /// 파일 이름(`assets/music/<이름>.ogg|mp3` — `tools/audio/make_audio.py`의 표와 같은 이름, 출처는 `assets/LICENSES.md`).
    pub const fn file(self) -> &'static str {
        match self {
            Track::Title => "title",
            Track::GateOne => "gate_one",
            Track::GateTwo => "gate_two",
            Track::StingFall0 => "sting_fall_0",
            Track::StingFall1 => "sting_fall_1",
            Track::StingFall2 => "sting_fall_2",
            Track::StingGateDown => "sting_gate_down",
            Track::Hearth => "hearth",
            Track::StingWon => "sting_won",
            Track::AmbSanctuary => "amb_sanctuary",
            Track::AmbForest => "amb_forest",
            Track::AmbVillage => "amb_village",
            Track::AmbGarden => "amb_garden",
            Track::AmbWorkings => "amb_workings",
            Track::Fire => "amb_fire",
        }
    }

    pub const fn kind(self) -> Kind {
        match self {
            Track::Title | Track::GateOne | Track::GateTwo | Track::Hearth => Kind::Music,
            Track::StingFall0
            | Track::StingFall1
            | Track::StingFall2
            | Track::StingGateDown
            | Track::StingWon => Kind::Sting,
            Track::AmbSanctuary
            | Track::AmbForest
            | Track::AmbVillage
            | Track::AmbGarden
            | Track::AmbWorkings
            | Track::Fire => Kind::Ambience,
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
            Track::StingFall0 => include_bytes!("../assets/music/sting_fall_0.ogg"),
            Track::StingFall1 => include_bytes!("../assets/music/sting_fall_1.ogg"),
            Track::StingFall2 => include_bytes!("../assets/music/sting_fall_2.ogg"),
            Track::StingGateDown => include_bytes!("../assets/music/sting_gate_down.ogg"),
            Track::Hearth => include_bytes!("../assets/music/hearth.ogg"),
            Track::StingWon => include_bytes!("../assets/music/sting_won.ogg"),
            Track::AmbSanctuary => include_bytes!("../assets/music/amb_sanctuary.ogg"),
            Track::AmbForest => include_bytes!("../assets/music/amb_forest.ogg"),
            Track::AmbVillage => include_bytes!("../assets/music/amb_village.ogg"),
            Track::AmbGarden => include_bytes!("../assets/music/amb_garden.ogg"),
            Track::AmbWorkings => include_bytes!("../assets/music/amb_workings.ogg"),
            Track::Fire => include_bytes!("../assets/music/amb_fire.ogg"),
        }
    }
}

/// 곡의 자리(0296): 어느 자리에 어느 곡이 서는지는 `Slot::track` 한 곳 — 곡을 바꾸거나 빈 자리를 채울 때 그 한 줄
/// (새 곡이면 `Track`의 갈래 · `make_audio.py`의 `MUSIC` 한 줄 · `assets/LICENSES.md` 한 줄과 함께).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Title,
    /// 화로(쉬는 창이 열려 있는 동안).
    Hearth,
    /// 문지기 싸움 — 깨어날 때부터 체력 반까지.
    GateOne,
    /// 문지기가 2단계로 깨어난 뒤.
    GateTwo,
}

impl Slot {
    pub const fn track(self) -> Option<Track> {
        match self {
            Slot::Title => Some(Track::Title),
            // 0303: 둘째 듣기에서 "좋다" 넷 가운데 CC0인 하나(R2-1 "CC0를 먼저") — 나머지 셋은 `make_audio.py` `ALTERNATES`.
            Slot::Hearth => Some(Track::Hearth),
            Slot::GateOne => Some(Track::GateOne),
            Slot::GateTwo => Some(Track::GateTwo),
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
}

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
    /// 화로 창이 열려 있다.
    pub hearth: bool,
    /// 이 지역에 화로가 있다(화롯불을 미리 읽는다).
    pub hearths: bool,
    /// 불 붙은 화로에 가까운 정도 0..1(멀면 0).
    pub fire: f32,
    pub gate: Gate,
    /// 쓰러지는 장면이 흐른다(0175).
    pub fallen: bool,
    /// 지금까지 쓰러진 수(짧은 곡 셋을 차례로 — 다음 것을 미리 읽는다).
    pub falls: u32,
    /// 싸움 화면 위에 창이 떠 있다(멈춤 · 화로 · 상인 · 결과 …).
    pub menu: bool,
}

/// 미리 읽어 쥐고 있을 것(가장 많을 때: 문지기 곡 둘 · 그 짧은 곡 · 다음 쓰러짐 곡 · 화롯불).
pub type Warm = [Option<Track>; 5];

/// 고른 결과.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Choice {
    pub music: Option<Track>,
    pub ambience: Option<Track>,
    /// 화롯불의 크기 0..1.
    pub fire: f32,
    /// 합성 환경음(지역이 아닌 싸움터의 대신).
    pub synth: bool,
    /// 곡을 낮춘다(싸움 위의 창 — 화로의 곡은 낮추지 않는다).
    pub duck_music: bool,
    /// 환경음을 낮춘다(창이 떠 있거나 쓰러지는 동안 — 짧은 곡이 들리게).
    pub duck_ambience: bool,
    pub warm: Warm,
}

/// 지금 들려야 할 것(0296). 타이틀 = 타이틀 곡만. 지역 = 그 지역의 환경음 + 가까운 화롯불, 곡은 문지기와 싸우는 동안(단계마다)과
/// 화로 창이 열린 동안(0303 — 화로 곡, 화롯불이 그 밑에)뿐. 쓰러지는 동안은 곡을 내린다(짧은 곡이 대신 난다 — `sting`).
pub fn choose(l: &Listen) -> Choice {
    let quiet = Choice {
        music: None,
        ambience: None,
        fire: 0.0,
        synth: false,
        duck_music: false,
        duck_ambience: false,
        warm: [None; 5],
    };
    let fight = match l.gate {
        Gate::One => Slot::GateOne.track(),
        Gate::Two => Slot::GateTwo.track(),
        Gate::Away | Gate::Near => None,
    };
    match l.place {
        Place::Title => Choice {
            music: Slot::Title.track(),
            ..quiet
        },
        // 아레나: 문지기 시나리오면 그 곡, 밑에는 합성 환경음. 미리 읽지 않는다(개발판).
        Place::Arena => Choice {
            music: fight,
            synth: true,
            duck_music: l.menu,
            duck_ambience: l.menu,
            ..quiet
        },
        Place::Region(ambience) => {
            let music = if l.fallen {
                None
            } else if l.hearth {
                Slot::Hearth.track()
            } else {
                fight
            };
            let keeper = !matches!(l.gate, Gate::Away);
            Choice {
                music,
                ambience: Some(ambience),
                fire: if l.hearth {
                    1.0
                } else {
                    l.fire.clamp(0.0, 1.0)
                },
                synth: false,
                duck_music: l.menu && !l.hearth,
                duck_ambience: l.menu || l.fallen,
                warm: [
                    Some(sting(Moment::Fall, l.falls)),
                    l.hearths.then_some(Track::Fire),
                    if keeper { Slot::GateOne.track() } else { None },
                    if keeper { Slot::GateTwo.track() } else { None },
                    keeper.then_some(sting(Moment::GateDown, 0)),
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

/// 화롯불이 들리는 정도(0..1): 불 붙은 화로까지 `dist` m — `full` 안이면 가득, `reach` 밖이면 0, 사이는 부드럽게.
pub fn fire_near(dist: f32, full: f32, reach: f32) -> f32 {
    let k = ((reach - dist) / (reach - full).max(1e-3)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn region(ambience: Track) -> Listen {
        Listen {
            place: Place::Region(ambience),
            hearth: false,
            hearths: true,
            fire: 0.0,
            gate: Gate::Away,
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
        assert_eq!(c.warm, [None; 5], "타이틀은 판의 곡을 미리 읽지 않는다");
    }

    #[test]
    fn every_region_has_its_own_ambience_and_no_music() {
        let mut seen = Vec::new();
        for def in crate::stage::STAGES {
            assert_eq!(def.ambience.kind(), Kind::Ambience, "{:?}", def.ambience);
            assert_ne!(def.ambience, Track::Fire, "화롯불은 지역의 환경음이 아니다");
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
    fn the_hearth_slot_takes_a_track_with_one_row_and_the_fire_burns_meanwhile() {
        let mut l = region(Track::AmbSanctuary);
        l.hearth = true;
        l.menu = true;
        let c = choose(&l);
        // 자리의 곡이 그대로 난다 — 0303부터 Regret(0296에는 비어 있었다).
        assert_eq!(c.music, Slot::Hearth.track());
        assert_eq!(c.music, Some(Track::Hearth));
        assert_eq!(c.fire, 1.0, "화로 창이 열리면 화롯불이 가득");
        assert!(!c.duck_music, "화로의 곡은 낮추지 않는다");
        assert!(c.duck_ambience, "지역의 환경음은 낮춘다");
        assert_eq!(c.ambience, Some(Track::AmbSanctuary));
    }

    #[test]
    fn the_fire_is_heard_near_a_lit_hearth() {
        let mut l = region(Track::AmbGarden);
        assert_eq!(choose(&l).fire, 0.0);
        l.fire = 0.6;
        assert_eq!(choose(&l).fire, 0.6);
        // 가까움: 가득 → 0으로 고르게 준다.
        assert_eq!(fire_near(1.0, 2.0, 12.0), 1.0);
        assert_eq!(fire_near(12.0, 2.0, 12.0), 0.0);
        assert_eq!(fire_near(40.0, 2.0, 12.0), 0.0);
        let mut last = 1.0;
        for d in 2..=12 {
            let k = fire_near(d as f32, 2.0, 12.0);
            assert!(k <= last, "{d}m: {k} > {last}");
            last = k;
        }
        // 화로가 없는 지역(서막 숲)은 화롯불을 미리 읽지 않는다.
        assert!(choose(&l).warm.contains(&Some(Track::Fire)));
        l.hearths = false;
        assert!(!choose(&l).warm.contains(&Some(Track::Fire)));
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
        for s in [Slot::Title, Slot::Hearth, Slot::GateOne, Slot::GateTwo] {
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
            (4, 5, 6)
        );
    }
}
