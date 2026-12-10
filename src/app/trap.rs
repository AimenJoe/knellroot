//! 덫(0330 — 개발판): 정한 사건이 나면 월드를 세우고 한 틱씩 넘긴다. "이 적이 맞는 그 틱"을 다시 재현하지 않고 그 자리에서 본다
//! — 멈춘 동안에도 그림은 프레임마다 다시 그리므로 연구소 값을 켜고 끈 같은 틱의 두 그림을 견줄 수 있다.
//! 사건의 이름은 갈래의 이름(`Hit` · `EnemyDown` … — `Event::variant`). 규칙만 여기에(무엇이 덫에 걸리나) — 틱을 세우는 일은 `App::frame`, 명령은 `App::dev_command`(`Hold(1)` · `Trap(이름)`).

use crate::world::Event;

#[derive(Default)]
pub(super) struct Trap {
    /// 월드가 서 있나: 틱이 돌지 않는다(그림 · 개발 명령은 그대로).
    pub held: bool,
    want: Option<String>,
}

impl Trap {
    /// 덫을 놓는다. 빈 이름이면 걷는다. 그런 사건이 없으면 거짓(덫은 그대로).
    pub fn set(&mut self, name: &str) -> bool {
        if name.is_empty() {
            self.want = None;
            return true;
        }
        let known = Event::samples().iter().any(|e| e.variant() == name);
        if known {
            self.want = Some(name.to_string());
        }
        known
    }

    /// 이번 틱의 사건을 본다: 덫의 사건이 있으면 월드를 세우고 그 이름을 돌려준다. 덫은 놓인 채로 남는다(풀고 가면 다음 것에 또 걸린다).
    pub fn watch(&mut self, events: &[Event]) -> Option<&str> {
        let want = self.want.as_deref()?;
        if !events.iter().any(|e| e.variant() == want) {
            return None;
        }
        self.held = true;
        Some(want)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use macroquad::prelude::Vec3;

    /// 덫은 정한 사건이 난 틱에만 월드를 세우고, 풀고 가도 놓인 채라 다음 것에 또 걸린다.
    #[test]
    fn a_trap_holds_the_world_on_its_event_and_stays_set() {
        let mut t = Trap::default();
        let hit = Event::Hit { at: Vec3::ZERO };
        assert_eq!(t.watch(&[hit]), None, "no trap set");
        assert!(t.set("Hit"));
        assert_eq!(t.watch(&[Event::Swing]), None);
        assert!(!t.held);
        assert_eq!(t.watch(&[Event::Swing, hit]), Some("Hit"));
        assert!(t.held);
        t.held = false;
        assert_eq!(t.watch(&[hit]), Some("Hit"));
        assert!(t.set(""));
        t.held = false;
        assert_eq!(t.watch(&[hit]), None);
    }

    /// 없는 사건의 이름은 받지 않는다(오타가 조용히 아무것도 안 잡는 덫이 되지 않게) — 이름은 사건 표본에서 선다.
    #[test]
    fn a_trap_takes_only_names_of_real_events() {
        let mut t = Trap::default();
        assert!(!t.set("NoSuchEvent"));
        assert!(!t.set("hit"));
        for e in Event::samples() {
            let n = e.variant();
            assert!(!n.is_empty() && t.set(&n), "{e:?}");
        }
    }
}
