//! 크레딧(0392 7절 · 9절 걸음 7): 만든 이들의 **표 하나**와 그것이 흐르는 시간표.
//!
//! - 표(`lines`)는 설정의 "만든 이들"(오른쪽 칸의 고정 목록 — `app/settings.rs`)과 흐르는 크레딧(`app/credits_screen.rs`)이 같이 읽는다.
//!   손으로 지키는 둘째 목록은 없다. 옮기는 글(머리말 · 문장)은 `i18n` 표에, 고유명사(이름 · 도구 · 라이선스가 정한 표기 줄)는
//!   여기 한 곳에 원문 그대로 — 두 언어가 같은 줄을 본다(전에는 표기 줄 일곱이 `ko.rs` · `en.rs`에 두 번 적혀 있었다).
//! - 시험이 표를 출처와 맞춘다: `tools/audio/make_audio.py`의 `credit=` 줄(CC BY) 전부 · `author=` 이름 전부가 표에 있어야 한다 —
//!   출처를 더하고 크레딧을 빠뜨리면 거기서 걸린다.
//! - 놓기(`lay`)와 시간표(`Roll`)는 순수하다: 폭과 글 재는 함수만 받고, 흐른 자리 · 글의 진하기 · 끝났는지는 초의 함수다(60Hz
//!   장면 시계 — 앱이 틱마다 `TICK_DT`를 더한다). GL 없이 시험한다(`app::text_fit`의 자로 실제 길이를 잰다).
use crate::i18n::Strings;

/// 만든 곳(175-9 — 한 줄, 사람 이름 없음).
pub const STUDIO: &str = "Beardworks";
/// 만든 도구. AI 도구는 적지 않는다(사장 2026-12-23 "크레딧은 ai 도구 적지말어" — 175-8을 뒤집었다): 표 어디에도 없다
/// (`no_ai_tool_is_named`). 모델의 CC BY 표기는 지금까지처럼 `assets/LICENSES.md`와 소개 페이지에 있다.
pub const TOOLS: &str = "Rust · macroquad · Blender";
/// 곡을 만든 이들(타이틀 · 문지기 · 짧은 곡 · 화로 — `music::Track`의 곡).
pub const MUSIC: &str = "congusbongus · Wolfgang_ · Juhani Junkala (SubspaceAudio) · Robin Lamb · \
                         Kresiek The Furry · Kevin MacLeod · MouthlessGames · VWolfdog · Scott Buckley · \
                         Matthew Pablo · RandomMind · Marwan Antonios";
/// 효과음 · 환경음을 만든 이들(`make_audio.py`의 나머지 출처).
pub const SOUNDS: &str = "JaggedStone · Luke.RUSTLTD · Ogrebane · isaiah658 · SketchMan3 · qubodup · \
                          Independent.nu · LokiF · bart · BMacZero · cinameng · PagDev · Paul Wortmann · Some Weirdo · \
                          Umplix · AntumDeluge · Craig Smith (USC Optical Sound Effects Library) · \
                          Joseph SARDIN (BigSoundBank) · remaxim · CYBERDEViL · Spring Spring · Till Behrend · ViRiX · \
                          leohpaz · spookymodem · StarNinjas · artisticdude · themightyglider · TinyWorlds · Fantozzi · \
                          Kenney · MentalSanityOff · rubberduck · trazzz123 · bonebrah · MouseBYTE · Joth";
/// 글꼴(`assets/fonts/GowunBatang-OFL.txt`).
pub const FONT: &str = "Gowun Batang · Yanghee Ryu (SIL OFL 1.1)";
/// CC BY 곡 · 소리의 표기 줄(0303 · 0304) — 줄의 글은 라이선스가 정한 꼴 그대로(`make_audio.py`의 `credit`와 같은지 시험이 본다).
pub const BY: [&str; 8] = [
    "Greta Sting Kevin MacLeod (incompetech.com) / Licensed under Creative Commons: By Attribution 4.0 / https://creativecommons.org/licenses/by/4.0/ (shortened, faded, loudness matched)",
    "Some of the sounds in this project were created by ViRiX Dreamcore (David Mckee) www.soundcloud.com/virix - \"Magic SFX Sample\", CC BY 3.0, https://opengameart.org/content/magic-sfx-sample (trimmed, loudness matched)",
    "\"8 Magic Attacks\" by leohpaz, CC BY 4.0, https://opengameart.org/content/8-magic-attacks (trimmed, loudness matched)",
    "\"Magic Smite\" by spookymodem, CC BY 3.0, https://opengameart.org/content/magic-smite (trimmed, loudness matched)",
    "\"A Warm Fireplace\" from \"Snowy Cozyness (Calm Piano/Guitar)\" by MouthlessGames, CC BY 3.0, https://opengameart.org/content/snowy-cozyness-calm-pianoguitar (cut to a loop, loudness matched)",
    "\"Soft Mysterious Harp Loop\" by VWolfdog, CC BY 3.0, https://opengameart.org/content/soft-mysterious-harp-loop (loudness matched)",
    "'Midvinter' by Scott Buckley - released under CC-BY 4.0. www.scottbuckley.com.au (first passage cut to a loop, loudness matched)",
    "\"Colossal Boss Battle Theme\" - Music by Matthew Pablo, www.matthewpablo.com, CC BY 3.0, https://opengameart.org/content/colossal-boss-battle-theme (loudness matched, one choir shout cut out)",
];

/// 줄의 갈래(그리는 꼴이 갈린다 — `Kind::look`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// 게임 이름.
    Title,
    /// 만든 곳.
    Studio,
    /// 묶음의 머리말.
    Head,
    /// 이름 · 도구(본문 빛).
    Names,
    /// 작은 글(풀이 · 라이선스가 정한 표기 줄).
    Note,
    /// 마지막 한 줄.
    Last,
}

/// 줄의 꼴: 글 크기의 배 · 빛 · 앞 줄과의 틈(기준 px — 480×270).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Look {
    pub k: f32,
    pub ink: Ink,
    pub above: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ink {
    Body,
    Dim,
    Amber,
}

impl Kind {
    pub const fn look(self) -> Look {
        match self {
            Kind::Title => Look {
                k: 2.0,
                ink: Ink::Body,
                above: 0.0,
            },
            Kind::Studio => Look {
                k: 1.1,
                ink: Ink::Amber,
                above: 10.0,
            },
            Kind::Head => Look {
                k: 0.75,
                ink: Ink::Amber,
                above: 26.0,
            },
            Kind::Names => Look {
                k: 0.9,
                ink: Ink::Body,
                above: 6.0,
            },
            Kind::Note => Look {
                k: 0.7,
                ink: Ink::Dim,
                above: 7.0,
            },
            // 마지막 줄은 혼자 선다: 앞 줄들이 띠 밖으로 다 나간 뒤에 가운데에 닿게 띠의 반보다 넓게 띄운다.
            Kind::Last => Look {
                k: 1.0,
                ink: Ink::Body,
                above: 124.0,
            },
        }
    }
}

/// 표의 한 줄.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Line {
    pub kind: Kind,
    pub text: &'static str,
}

const fn line(kind: Kind, text: &'static str) -> Line {
    Line { kind, text }
}

/// 만든 이들의 표(차례 그대로): 게임 이름 · 만든 곳 · 도구 · 음악 · 소리 · 글꼴 · 표기(곡 · 소리의 CC BY 줄 전부) · 마지막 한 줄.
pub fn lines(s: &Strings) -> Vec<Line> {
    let mut v = vec![
        line(Kind::Title, s.game_title),
        line(Kind::Studio, STUDIO),
        line(Kind::Head, s.credits_tools),
        line(Kind::Names, TOOLS),
        line(Kind::Head, s.credits_music),
        line(Kind::Names, MUSIC),
        line(Kind::Head, s.credits_sounds),
        line(Kind::Names, SOUNDS),
        line(Kind::Head, s.credits_font),
        line(Kind::Names, FONT),
        line(Kind::Head, s.credits_by),
        line(Kind::Note, s.set_credits_d),
    ];
    v.extend(BY.iter().map(|b| line(Kind::Note, b)));
    v.push(line(Kind::Last, s.credits_last));
    v
}

/// 글 줄 사이(글 높이의 배) — `Ui::text_center_wrapped`와 같다.
pub const PITCH: f32 = 1.45;
/// 글 기둥의 폭: 화면 폭의 이 몫, 넓은 화면에서는 `COLUMN`까지(기준 px).
pub const COLUMN_SHARE: f32 = 0.84;
pub const COLUMN: f32 = 380.0;

/// 화면 폭(기준 px) → 글 기둥의 폭.
pub fn column(view_w: f32) -> f32 {
    (view_w * COLUMN_SHARE).min(COLUMN)
}

/// 놓인 한 줄(접은 뒤): 종이의 위에서부터의 자리(기준 px).
#[derive(Clone, PartialEq, Debug)]
pub struct Row {
    pub y: f32,
    pub kind: Kind,
    pub text: String,
}

/// 놓인 종이: 줄들 · 마지막 줄의 가운데 · 온 높이(기준 px).
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Sheet {
    pub rows: Vec<Row>,
    pub last_mid: f32,
    pub h: f32,
}

/// 표를 폭 `width`(기준 px)의 기둥에 놓는다. `measure(글, 배)` = 그 글의 폭(기준 px) — 그릴 때는 `Ui::width`, 시험은 글꼴만 읽은 자.
pub fn lay(lines: &[Line], width: f32, glyph: f32, measure: impl Fn(&str, f32) -> f32) -> Sheet {
    let mut sheet = Sheet::default();
    let mut y = 0.0;
    for (i, l) in lines.iter().enumerate() {
        let look = l.kind.look();
        if i > 0 {
            y += look.above;
        }
        let px = glyph * look.k;
        for text in wrap(l.text, width, |t| measure(t, look.k)) {
            sheet.last_mid = y + px * 0.5;
            sheet.rows.push(Row {
                y,
                kind: l.kind,
                text,
            });
            y += px * PITCH;
        }
    }
    sheet.h = y;
    sheet
}

/// 이름들을 잇는 표지(가운뎃점) — 이 표지가 든 줄은 이름의 목록이다.
pub const SEP: &str = " · ";

/// 한 줄을 폭에 맞게 접는다. 이름의 목록(`SEP`으로 이은 줄)은 이름 사이에서만 접는다 — "Robin / Lamb"처럼 이름이 두 줄에 갈리지
/// 않고, 줄 끝에 표지가 매달리지 않는다. 그 밖의 글은 낱말에서(`ui::wrap_with` — 긴 주소는 `/` 뒤에서).
pub fn wrap(text: &str, width: f32, measure: impl Fn(&str) -> f32) -> Vec<String> {
    if !text.contains(SEP) {
        return crate::ui::wrap_with(text, width, measure);
    }
    let mut out: Vec<String> = Vec::new();
    let mut line = String::new();
    for name in text.split(SEP) {
        let joined = if line.is_empty() {
            name.to_string()
        } else {
            format!("{line}{SEP}{name}")
        };
        if line.is_empty() || measure(&joined) <= width {
            line = joined;
        } else {
            out.push(std::mem::replace(&mut line, name.to_string()));
        }
        // 이름 하나가 줄보다 넓으면 그 이름만 낱말에서 접는다.
        if measure(&line) > width {
            let mut parts = crate::ui::wrap_with(&line, width, &measure);
            line = parts.pop().unwrap_or_default();
            out.extend(parts);
        }
    }
    if !line.is_empty() {
        out.push(line);
    }
    out
}

/// 첫 줄이 서는 높이(글이 흐르는 띠의 위에서부터의 몫) — 띠의 아래 끝에서 시작하면 검은 화면을 몇 초 본다.
pub const ENTER: f32 = 0.8;
/// 흐르는 빠르기(기준 px/초). 이름 줄이 초에 한 줄 남짓 — 16:9 화면에서 온 길이가 58초쯤(4:3은 줄이 더 접혀 65초쯤,
/// `app::text_fit`의 `the_credits_roll_for_about_a_minute`가 글꼴로 잰다). 천천히 읽을 목록은 설정의 "만든 이들" 칸에 있다.
pub const SPEED: f32 = 19.0;
/// 마지막 줄이 가운데 선 뒤 머무는 시간(초).
pub const HOLD: f32 = 4.0;
/// 처음에 글이 떠오르는 · 끝에 꺼지는 시간(초).
pub const FADE_IN: f32 = 0.8;
pub const FADE_OUT: f32 = 1.2;
/// 검은 바탕이 덮이는 시간(초).
pub const VEIL: f32 = 0.5;

/// 흐르는 시간표: 종이가 `travel`(기준 px)만큼 오르면 마지막 줄이 띠의 가운데에 서고, `HOLD` 뒤에 끝난다.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Roll {
    travel: f32,
}

impl Roll {
    /// `band_h` = 글이 흐르는 띠(위아래 띠 사이)의 높이(기준 px).
    pub fn new(sheet: &Sheet, band_h: f32) -> Roll {
        Roll {
            travel: (band_h * (ENTER - 0.5) + sheet.last_mid).max(0.0),
        }
    }

    /// `t`초에 종이가 오른 거리(기준 px) — 띠의 위에서 `band_h * ENTER − offset`이 종이의 위다.
    pub fn offset(&self, t: f32) -> f32 {
        (t.max(0.0) * SPEED).min(self.travel)
    }

    /// 온 길이(초).
    pub fn length(&self) -> f32 {
        self.travel / SPEED + HOLD
    }

    pub fn done(&self, t: f32) -> bool {
        t >= self.length()
    }

    /// 글의 진하기 0..1: 처음에 떠오르고 끝에 꺼진다.
    pub fn ink(&self, t: f32) -> f32 {
        let up = (t / FADE_IN).clamp(0.0, 1.0);
        let down = ((self.length() - t) / FADE_OUT).clamp(0.0, 1.0);
        up.min(down)
    }
}

/// 검은 바탕의 진하기 0..1(연 화면 위로 덮인다).
pub fn veil(t: f32) -> f32 {
    (t / VEIL).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Lang;

    fn text_of(lang: Lang) -> Vec<&'static str> {
        lines(lang.strings()).iter().map(|l| l.text).collect()
    }

    /// 표의 차례(0392 9절 걸음 7): 게임 이름 → 만든 곳 → 도구 → 음악 → 소리 → 글꼴 → 표기 → 마지막 한 줄.
    #[test]
    fn the_table_runs_from_the_name_to_the_last_line() {
        for l in Lang::ALL {
            let s = l.strings();
            let t = text_of(l);
            let at = |x: &str| {
                t.iter()
                    .position(|y| *y == x)
                    .unwrap_or_else(|| panic!("{l:?}: {x}"))
            };
            let order = [
                s.game_title,
                STUDIO,
                s.credits_tools,
                TOOLS,
                s.credits_music,
                MUSIC,
                s.credits_sounds,
                SOUNDS,
                s.credits_font,
                FONT,
                s.credits_by,
                BY[0],
                BY[BY.len() - 1],
                s.credits_last,
            ];
            let places: Vec<usize> = order.iter().map(|x| at(x)).collect();
            assert!(places.windows(2).all(|w| w[0] < w[1]), "{l:?}: {places:?}");
            assert_eq!(places[0], 0);
            assert_eq!(
                *places.last().unwrap(),
                t.len() - 1,
                "the last line closes the table"
            );
            // 사람 이름은 없다(175-9): 만든 곳은 한 줄.
            assert_eq!(t.iter().filter(|x| x.contains(STUDIO)).count(), 1);
        }
        // 도구 줄: 셋.
        assert_eq!(
            TOOLS.split(SEP).collect::<Vec<_>>(),
            ["Rust", "macroquad", "Blender"]
        );
    }

    /// AI 도구는 적지 않는다(사장 2026-12-23): 표(두 언어)의 어느 줄에도 "Meshy" · "Claude" · "Gemini" · "AI"가 낱말로 없다 —
    /// 낱말 경계로 본다("Blender" · "Craig" 같은 낱말 속의 글자에는 걸리지 않고, "AI로"처럼 한글에 붙은 것은 걸린다).
    #[test]
    fn no_ai_tool_is_named() {
        fn has_word(text: &str, word: &str) -> bool {
            let (t, w) = (text.to_lowercase(), word.to_lowercase());
            t.match_indices(&w).any(|(i, _)| {
                let edge = |c: Option<char>| c.is_none_or(|c| !c.is_ascii_alphanumeric());
                edge(t[..i].chars().next_back()) && edge(t[i + w.len()..].chars().next())
            })
        }
        assert!(has_word("made with AI.", "AI") && has_word("AI로 그린", "AI"));
        assert!(has_word("(Meshy)", "meshy"));
        assert!(!has_word("Craig · Blender · MAIN · said", "AI"));
        for l in Lang::ALL {
            for text in text_of(l) {
                for word in ["Meshy", "Claude", "Gemini", "AI"] {
                    assert!(!has_word(text, word), "{l:?}: \"{word}\" in: {text}");
                }
            }
        }
    }

    /// `make_audio.py`의 `credit=` 뒤의 이어 붙인 파이썬 문자열들.
    fn py_strings(py: &str, key: &str) -> Vec<String> {
        let mut out = Vec::new();
        for (at, _) in py.match_indices(key) {
            let mut rest = py[at + key.len()..].chars().peekable();
            let mut text = String::new();
            loop {
                while rest.peek().is_some_and(|c| c.is_whitespace()) {
                    rest.next();
                }
                if rest.peek() != Some(&'"') {
                    break;
                }
                rest.next();
                while let Some(c) = rest.next() {
                    match c {
                        '\\' => text.push(rest.next().unwrap()),
                        '"' => break,
                        c => text.push(c),
                    }
                }
            }
            out.push(text);
        }
        out
    }

    /// 0303 · 0304 → 0392: `tools/audio/make_audio.py`의 CC-BY 출처마다의 표기 줄(`credit=`)이 표에 한 줄로 그대로 있고(두 언어 —
    /// 설정의 "만든 이들"과 흐르는 크레딧이 이 표를 읽는다), `assets/LICENSES.md`에도 그대로 있다. 출처를 더하고 크레딧을 빠뜨리면
    /// 여기서 걸린다.
    #[test]
    fn every_cc_by_credit_is_in_the_credits_and_the_licence_table() {
        let root = env!("CARGO_MANIFEST_DIR");
        let py = std::fs::read_to_string(format!("{root}/tools/audio/make_audio.py")).unwrap();
        let table = std::fs::read_to_string(format!("{root}/assets/LICENSES.md")).unwrap();
        let credits = py_strings(&py, "credit=");
        assert_eq!(
            credits.len(),
            BY.len(),
            "CC-BY 출처 여덟(0303 넷 + 0304 화로 곡 셋 + 0406 문지기 곡 하나): {credits:?}"
        );
        for c in &credits {
            for l in Lang::ALL {
                assert!(
                    text_of(l).iter().any(|p| p == c),
                    "{l:?}: 크레딧에 없다 — {c}"
                );
            }
            assert!(
                table.contains(c.as_str()),
                "assets/LICENSES.md에 없다 — {c}"
            );
        }
    }

    fn names(list: &str) -> Vec<String> {
        list.split(" · ").map(|n| n.replace(' ', "")).collect()
    }

    /// 곡 · 소리의 출처(`make_audio.py`의 `author=`)는 모두 이름 줄에 있고, 이름 줄에 출처 없는 이름은 없다(CC0라 의무는 아니지만
    /// 고마운 이들이다 — 출처를 더하면 여기서 묻는다). 괄호가 붙은 출처("모음(사람)")는 "사람 (모음)"으로 적는다.
    #[test]
    fn every_audio_source_is_named_once() {
        let root = env!("CARGO_MANIFEST_DIR");
        let py = std::fs::read_to_string(format!("{root}/tools/audio/make_audio.py")).unwrap();
        let mut authors = py_strings(&py, "author=");
        authors.sort();
        authors.dedup();
        assert!(authors.len() > 40, "{}", authors.len());
        let listed: Vec<String> = names(MUSIC).into_iter().chain(names(SOUNDS)).collect();
        let key = |a: &str| match a.split_once('(') {
            // "SubspaceAudio(Juhani Junkala)" → "JuhaniJunkala(SubspaceAudio)" · "Joseph SARDIN(BigSoundBank)"는 그대로.
            Some((outer, inner)) => {
                let (outer, inner) = (
                    outer.replace(' ', ""),
                    inner.trim_end_matches(')').replace(' ', ""),
                );
                [format!("{outer}({inner})"), format!("{inner}({outer})")]
            }
            None => [a.replace(' ', ""), a.replace(' ', "")],
        };
        for a in &authors {
            let k = key(a);
            assert_eq!(
                listed.iter().filter(|n| k.contains(n)).count(),
                1,
                "{a}: 이름 줄에 한 번 있어야 한다"
            );
        }
        assert_eq!(listed.len(), authors.len(), "출처 없는 이름이 있다");
    }

    /// 표의 글자는 모두 UI 글꼴에 있다(고유명사는 `i18n` 표 밖이라 `i18n`의 글꼴 시험이 보지 않는다).
    #[test]
    fn every_line_is_drawable_with_the_font() {
        for font in [
            &include_bytes!("../assets/fonts/GowunBatang-UI-Regular.ttf")[..],
            include_bytes!("../assets/fonts/GowunBatang-UI-Bold.ttf"),
        ] {
            let face = ttf_parser::Face::parse(font, 0).unwrap();
            for l in Lang::ALL {
                for text in text_of(l) {
                    for c in text.chars() {
                        assert!(
                            c.is_whitespace() || face.glyph_index(c).is_some(),
                            "{l:?}: {c:?} in {text:?} not in the UI font"
                        );
                    }
                    // 화면의 글에는 줄표를 쓰지 않는다(0273).
                    assert!(!text.contains('—'), "{l:?}: {text:?}");
                }
            }
        }
    }

    fn sheet(h: f32) -> Sheet {
        Sheet {
            rows: Vec::new(),
            last_mid: h,
            h: h + 10.0,
        }
    }

    /// 흐른 자리는 초의 함수다: 0에서 시작해 한결같은 빠르기로 오르고, 마지막 줄이 가운데 서면 멈춘다. 끝은 그 `HOLD` 뒤.
    #[test]
    fn the_roll_is_a_function_of_time() {
        let band = 200.0;
        let r = Roll::new(&sheet(900.0), band);
        assert_eq!(r.offset(0.0), 0.0);
        assert_eq!(r.offset(-1.0), 0.0);
        assert!((r.offset(10.0) - 10.0 * SPEED).abs() < 1e-3);
        // 한 틱씩 더해 가도 같은 자리(누적이 아니라 시각의 함수).
        let dt = 1.0 / 60.0;
        let mut t = 0.0;
        for _ in 0..600 {
            t += dt;
        }
        assert!((r.offset(t) - 10.0 * SPEED).abs() < 0.05);
        // 마지막 줄의 가운데가 띠의 가운데에 선다: 종이의 위 = band·ENTER − offset.
        let stop = r.length() - HOLD;
        let last = band * ENTER - r.offset(stop) + 900.0;
        assert!((last - band * 0.5).abs() < 1e-3, "{last}");
        assert_eq!(r.offset(stop + 1.0), r.offset(stop), "holds");
        assert!(!r.done(stop + HOLD - 0.01));
        assert!(r.done(stop + HOLD));
        assert!(r.done(1.0e6));
    }

    /// 글은 처음에 떠오르고 끝에 꺼진다 — 그 사이에는 다 보인다. 검은 바탕은 반 초에 덮인다.
    #[test]
    fn the_text_fades_in_and_out() {
        let r = Roll::new(&sheet(900.0), 200.0);
        assert_eq!(r.ink(0.0), 0.0);
        assert!(r.ink(FADE_IN * 0.5) > 0.0 && r.ink(FADE_IN * 0.5) < 1.0);
        assert_eq!(r.ink(r.length() * 0.5), 1.0);
        assert!(r.ink(r.length() - FADE_OUT * 0.5) < 1.0);
        assert!(r.ink(r.length()) <= 0.0);
        assert_eq!(veil(0.0), 0.0);
        assert_eq!(veil(VEIL), 1.0);
        assert_eq!(veil(60.0), 1.0);
    }

    /// 놓기: 줄은 위에서 아래로, 접힌 줄은 같은 갈래로 이어지고, 갈래의 틈이 앞에 선다.
    #[test]
    fn lines_are_laid_top_to_bottom_and_wrapped() {
        let table = [
            line(Kind::Title, "AB"),
            line(Kind::Head, "H"),
            line(Kind::Names, "aaaa bbbb cccc"),
            line(Kind::Last, "Z"),
        ];
        // 글자 하나가 배 × 10 폭: 본문(0.9배)은 한 줄에 아홉 글자 남짓.
        let s = lay(&table, 85.0, 13.0, |t, k| {
            t.chars().count() as f32 * 10.0 * k
        });
        let texts: Vec<&str> = s.rows.iter().map(|r| r.text.as_str()).collect();
        assert_eq!(texts, ["AB", "H", "aaaa bbbb", "cccc", "Z"]);
        // 이름의 목록은 이름 사이에서(`name_lists_break_between_names`).
        let names = [line(Kind::Names, "aa bb · cc dd")];
        let n = lay(&names, 85.0, 13.0, |t, k| {
            t.chars().count() as f32 * 10.0 * k
        });
        assert_eq!(n.rows.len(), 2);
        assert_eq!(
            (n.rows[0].text.as_str(), n.rows[1].text.as_str()),
            ("aa bb", "cc dd")
        );
        assert_eq!(s.rows[0].y, 0.0);
        assert!(s.rows.windows(2).all(|w| w[0].y < w[1].y));
        let px = |k: Kind| 13.0 * k.look().k;
        let near = |a: f32, b: f32| (a - b).abs() < 1e-3;
        assert!(near(
            s.rows[1].y,
            px(Kind::Title) * PITCH + Kind::Head.look().above
        ));
        assert!(near(s.rows[3].y - s.rows[2].y, px(Kind::Names) * PITCH));
        assert_eq!(s.rows[3].kind, Kind::Names);
        assert!(near(s.last_mid, s.rows[4].y + px(Kind::Last) * 0.5));
        assert!(near(s.h, s.rows[4].y + px(Kind::Last) * PITCH));
    }

    /// 이름의 목록은 이름 사이에서만 접힌다: 이름이 두 줄에 갈리지 않고, 줄 끝에 가운뎃점이 매달리지 않는다. 줄보다 넓은 이름
    /// 하나만은 낱말에서 접힌다.
    #[test]
    fn name_lists_break_between_names() {
        let w = |t: &str| t.chars().count() as f32;
        assert_eq!(
            wrap("Ann Lee · Bo · Cy Dee Eff · Gil", 14.0, w),
            ["Ann Lee · Bo", "Cy Dee Eff", "Gil"]
        );
        assert_eq!(wrap("Ann · Bo", 40.0, w), ["Ann · Bo"]);
        assert_eq!(
            wrap("Ann · A Very Long Name Indeed · Bo", 12.0, w),
            ["Ann", "A Very Long", "Name Indeed", "Bo"]
        );
        // 실제 표의 이름 줄: 어느 폭에서도 접은 줄을 다시 이으면 처음의 목록이고, 줄마다 이름이 온전하다.
        for list in [TOOLS, MUSIC, SOUNDS, FONT] {
            for width in [50.0, 60.0, 90.0] {
                let rows = wrap(list, width, w);
                assert_eq!(rows.join(SEP), list, "{width}");
                assert!(rows
                    .iter()
                    .all(|r| !r.ends_with('·') && !r.starts_with('·')));
            }
        }
    }

    #[test]
    fn the_column_is_capped_on_wide_screens() {
        assert_eq!(column(360.0), 360.0 * COLUMN_SHARE);
        assert_eq!(column(480.0), COLUMN);
        assert_eq!(column(584.0), COLUMN);
    }
}
