//! 가운데 위의 글은 한 번에 하나(0397). 시작 이야기 · 새긴 돌 글 판 · 구역 카드 · 알림이 저마다의 시계로 떠서 서로 겹쳤다 —
//! 틱마다 여기서 하나를 고르고(`Centre`), 나머지는 시계를 세워 두었다가 차례가 오면 제 시간만큼 뜬다(잃지 않는다, 조금 늦을 뿐).
//! 글이 서는 자리와 접기는 `places`가 맡는다. 엔진을 부르지 않는다 — 규칙은 아래 시험이 말한다.

/// 가운데 위에 서는 글의 갈래.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Line {
    /// 새긴 돌 · 살핀 글 판(0129).
    Stone,
    /// 시작 이야기(지역 이름 + 두 줄).
    Intro,
    /// 구역 카드 · 깨어나는 줄.
    Card,
    /// 알림(0064 M3).
    Toast,
}

/// 이 틱에 가운데에 서고 싶은 글들과 지금이 보스와의 싸움인가(띠가 떠 있나).
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(super) struct Wants {
    pub stone: bool,
    pub intro: bool,
    pub card: bool,
    pub toast: bool,
    pub fight: bool,
}

impl Wants {
    fn has(self, l: Line) -> bool {
        match l {
            Line::Stone => self.stone,
            Line::Intro => self.intro,
            Line::Card => self.card,
            Line::Toast => self.toast,
        }
    }

    /// 다음에 설 글. 보스가 일어나는 줄은 무엇보다 먼저(위험은 늦으면 뜻이 없다), 그다음은 막 읽은 글 판(누른 답은 바로),
    /// 그 밖에는 떠 있던 글이 끝까지 — 그리고 이야기 · 카드 · 알림의 차례.
    fn choose(self, now: Option<Line>) -> Option<Line> {
        if self.fight && self.card {
            return Some(Line::Card);
        }
        if self.stone {
            return Some(Line::Stone);
        }
        now.filter(|&l| self.has(l)).or_else(|| {
            [Line::Intro, Line::Card, Line::Toast]
                .into_iter()
                .find(|&l| self.has(l))
        })
    }
}

/// 새 글이 들어서며 짙어지는 초.
const FADE_IN: f32 = 0.15;

/// 지금 가운데에 선 글과 선 지 몇 초.
#[derive(Clone, Copy, Default, Debug)]
pub(super) struct Centre {
    now: Option<Line>,
    since: f32,
}

impl Centre {
    pub fn tick(&mut self, wants: Wants, dt: f32) {
        let next = wants.choose(self.now);
        self.since = if next == self.now {
            self.since + dt
        } else {
            0.0
        };
        self.now = next;
    }

    pub fn shows(&self, l: Line) -> bool {
        self.now == Some(l)
    }

    /// 그 글은 다른 글의 차례가 끝나기를 기다린다 — 시계를 세운다.
    pub fn holds(&self, l: Line) -> bool {
        self.now.is_some_and(|n| n != l)
    }

    pub fn free(&self) -> bool {
        self.now.is_none()
    }

    /// 들어서는 진하기(0..1).
    pub fn fade(&self) -> f32 {
        (self.since / FADE_IN).clamp(0.0, 1.0)
    }
}

/// 알림 하나: 글 · 남은 초 · 보인 초.
struct Toast {
    text: String,
    left: f32,
    shown: f32,
    /// 떠나온 지역의 알림(`Notices::leave`).
    behind: bool,
    /// 지역의 소식이 아니다(저장 실패) — 지역을 옮겨도 걷지 않는다.
    lasting: bool,
}

impl Toast {
    fn new(text: String, secs: f32) -> Self {
        Self {
            text,
            left: secs,
            shown: 0.0,
            behind: false,
            lasting: false,
        }
    }
}

/// 뒤에 기다리는 알림이 있으면 앞의 것은 이만큼 보인 뒤 물러난다(끝 `TOAST_OUT`에 옅어지는 몫까지).
const TOAST_READ: f32 = 1.4;
/// 알림이 옅어지는 끝의 초.
pub(super) const TOAST_OUT: f32 = 0.6;

/// 잠깐 뜨는 알림과 그 뒤에 뜰 것(0278 R24 · 0223 V4).
#[derive(Default)]
pub(super) struct Notices {
    toast: Option<Toast>,
    wait: Vec<Toast>,
}

impl Notices {
    /// 알림을 띄운다. 싸움 화면(`queue`)에서는 앞의 알림을 덮지 않고 뒤에 잇는다(같은 글이면 시간만 새로). 창에서는 방금 누른 일의
    /// 답이라 바로 바꾼다.
    pub fn say(&mut self, text: String, secs: f32, queue: bool) {
        match &mut self.toast {
            Some(t) if t.text == text => t.left = t.left.max(secs),
            Some(_) if queue => self.after(text, secs),
            _ => self.toast = Some(Toast::new(text, secs)),
        }
    }

    /// 지역의 소식이 아닌 알림(저장 실패 — 실패가 시작될 때 한 번만 뜬다): 줄을 서되 지역을 옮겨도 걷히지 않는다(#164 QA).
    pub fn say_lasting(&mut self, text: String, secs: f32, queue: bool) {
        self.say(text.clone(), secs, queue);
        for t in self.toast.iter_mut().chain(&mut self.wait) {
            t.lasting |= t.text == text;
        }
    }

    /// 지금 알림이 끝난 뒤에(어느 화면에서나). 이미 기다리는 글은 두 번 넣지 않는다.
    pub fn after(&mut self, text: String, secs: f32) {
        if !self.wait.iter().any(|t| t.text == text) {
            self.wait.push(Toast::new(text, secs));
        }
    }

    /// 지역을 떠났다: 지금까지의 알림은 앞 지역의 것이다. 굴을 지나는 동안 마저 뜨고, 닿으면 `arrive`가 걷는다.
    pub fn leave(&mut self) {
        for t in self.toast.iter_mut().chain(&mut self.wait) {
            t.behind = !t.lasting;
        }
    }

    /// 새 지역에 닿았다: 기다리던 앞 지역의 알림은 걷고, 떠 있던 것은 옅어지며 물러난다. 새 지역의 알림은 그대로다.
    pub fn arrive(&mut self) {
        self.wait.retain(|t| !t.behind);
        if let Some(t) = self.toast.as_mut().filter(|t| t.behind) {
            t.left = t.left.min(TOAST_OUT);
        }
    }

    pub fn clear(&mut self) {
        self.toast = None;
        self.wait.clear();
    }

    /// `run` = 지금 보이고 있나(기다리거나 가려진 동안은 시간을 세지 않는다).
    pub fn tick(&mut self, dt: f32, run: bool) {
        if let Some(t) = self.toast.as_mut().filter(|_| run) {
            t.left -= dt;
            t.shown += dt;
            if !self.wait.is_empty() && t.shown >= TOAST_READ {
                t.left = t.left.min(TOAST_OUT);
            }
        }
        if self.toast.as_ref().is_some_and(|t| t.left <= 0.0) {
            self.toast = None;
        }
        if self.toast.is_none() && !self.wait.is_empty() {
            self.toast = Some(self.wait.remove(0));
        }
    }

    pub fn any(&self) -> bool {
        self.toast.is_some()
    }

    pub fn text(&self) -> Option<&str> {
        self.toast.as_ref().map(|t| t.text.as_str())
    }

    /// 글과 진하기.
    pub fn shown(&self) -> Option<(&str, f32)> {
        self.toast
            .as_ref()
            .map(|t| (t.text.as_str(), (t.left / TOAST_OUT).clamp(0.0, 1.0)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    /// 네 글이 한꺼번에 와도 늘 하나만 서고, 저마다 제 시간을 다 채운다 — 아무것도 잃지 않는다.
    #[test]
    fn everything_at_once_shows_one_at_a_time_and_loses_nothing() {
        let all = [Line::Stone, Line::Intro, Line::Card, Line::Toast];
        let mut left = [6.0_f32, 6.0, 3.0, 3.5];
        let (mut seen, mut order) = ([0.0_f32; 4], Vec::new());
        let mut c = Centre::default();
        for _ in 0..(20.0 / DT) as usize {
            let w = Wants {
                stone: left[0] > 0.0,
                intro: left[1] > 0.0,
                card: left[2] > 0.0,
                toast: left[3] > 0.0,
                fight: false,
            };
            c.tick(w, DT);
            assert!(all.iter().filter(|&&l| c.shows(l)).count() <= 1);
            for (i, &l) in all.iter().enumerate() {
                if !c.holds(l) && left[i] > 0.0 {
                    left[i] -= DT;
                    seen[i] += DT;
                    if order.last() != Some(&l) {
                        order.push(l);
                    }
                }
            }
        }
        assert_eq!(order, all);
        for (s, full) in seen.iter().zip([6.0, 6.0, 3.0, 3.5]) {
            assert!((s - full).abs() < 0.05, "{s} of {full}");
        }
        assert!(c.free());
    }

    /// 떠 있던 글은 끝까지 간다 — 카드가 와도 알림을 끊지 않는다. 막 읽은 글 판과 보스가 일어나는 줄만 끼어든다.
    #[test]
    fn only_a_read_stone_and_a_waking_boss_cut_in() {
        let toast = Wants {
            toast: true,
            ..Wants::default()
        };
        let now = Some(Line::Toast);
        let card = Wants {
            card: true,
            ..toast
        };
        assert_eq!(card.choose(now), now);
        let stone = Wants {
            stone: true,
            ..card
        };
        assert_eq!(stone.choose(now), Some(Line::Stone));
        let boss = Wants {
            fight: true,
            ..stone
        };
        assert_eq!(boss.choose(Some(Line::Stone)), Some(Line::Card));
        // 싸움 중이라도 카드가 없으면 글 판 그대로.
        let calm = Wants {
            card: false,
            ..boss
        };
        assert_eq!(calm.choose(Some(Line::Stone)), Some(Line::Stone));
    }

    /// 싸움 화면의 알림 셋은 덮이지 않고 차례로 선다 — 밀려 있으면 앞의 것이 일찍 물러난다. 가려진 동안은 시간이 흐르지 않는다.
    #[test]
    fn notices_in_play_queue_up_instead_of_covering_each_other() {
        let mut n = Notices::default();
        for t in ["a", "b", "b", "c"] {
            n.say(t.into(), 3.5, true);
        }
        for _ in 0..600 {
            n.tick(DT, false);
        }
        assert_eq!(n.text(), Some("a"), "held while another line stands");
        let mut seen: Vec<(String, f32)> = Vec::new();
        while let Some(t) = n.text().map(str::to_string) {
            match seen.last_mut() {
                Some(s) if s.0 == t => s.1 += DT,
                _ => seen.push((t, DT)),
            }
            n.tick(DT, true);
        }
        let names: Vec<&str> = seen.iter().map(|s| s.0.as_str()).collect();
        assert_eq!(names, ["a", "b", "c"]);
        assert!((seen[0].1 - (TOAST_READ + TOAST_OUT)).abs() < 0.1);
        assert!((seen[2].1 - 3.5).abs() < 0.1, "the last one takes its time");
    }

    /// 저장 실패는 앞 지역의 소식이 아니다: 셋째로 밀려 있어도 새 지역에서 뜬다.
    #[test]
    fn a_failed_save_is_still_told_after_moving_on() {
        let mut n = Notices::default();
        for t in ["core", "memory"] {
            n.say(t.into(), 3.5, true);
        }
        n.say_lasting("save".into(), 3.5, true);
        n.leave();
        n.arrive();
        let mut seen = Vec::new();
        while let Some(t) = n.text().map(str::to_string) {
            if seen.last() != Some(&t) {
                seen.push(t);
            }
            n.tick(DT, true);
        }
        assert_eq!(seen, ["core", "save"]);
    }

    /// 지역을 옮기면(#164 QA): 줄 서 있던 앞 지역의 알림 둘은 굴 장면 안에서 다 뜨고, 셋째부터는 새 지역에 따라오지 않는다.
    /// 새 지역에서 생긴 알림은 남는다.
    #[test]
    fn notices_of_the_region_left_behind_end_with_the_descent() {
        let shaft = crate::descent::SHAFT_DOWN;
        let mut n = Notices::default();
        for t in ["core", "memory", "third"] {
            n.say(t.into(), 3.5, true);
        }
        n.leave();
        n.say("arrived".into(), 3.5, true);
        let (mut core, mut memory) = (0.0, 0.0);
        for _ in 0..(shaft / DT) as usize {
            match n.text() {
                Some("core") => core += DT,
                Some("memory") => memory += DT,
                _ => {}
            }
            n.tick(DT, true);
        }
        assert!(core >= TOAST_READ && memory >= 1.2, "{core} {memory}");
        n.arrive();
        let mut late = 0.0;
        while n.text() != Some("arrived") {
            assert_ne!(n.text(), Some("third"));
            late += DT;
            n.tick(DT, true);
        }
        assert!(late <= TOAST_OUT + DT * 2.0, "{late}");
        for _ in 0..60 {
            n.arrive();
            n.tick(DT, true);
        }
        assert_eq!(n.text(), Some("arrived"));
    }

    /// 창에서는 방금 누른 일의 답이 바로 선다.
    #[test]
    fn notices_in_a_window_answer_at_once() {
        let mut n = Notices::default();
        n.say("bought".into(), 3.5, false);
        n.say("too poor".into(), 1.6, false);
        assert_eq!(n.text(), Some("too poor"));
        n.after("item".into(), 3.5);
        n.clear();
        assert!(!n.any());
        n.tick(DT, true);
        assert!(!n.any());
    }
}
