//! 폰 진동(0379 — 사장 3차 QA "진동"): 맞음 · 막기가 깨짐은 묵직하게, 패링 성공은 가볍게 한 번. 터치로 할 때만(패드 · 키보드로
//! 하는 폰은 떨지 않는다), 설정의 "진동"이 켜져 있을 때만. 한 프레임에 여러 사건이면 가장 센 것 하나.
//!
//! 기기마다: Android 네이티브 `MainActivity.vibrate`(VibrationEffect — 매니페스트의 VIBRATE, 설치 때 주는 보통 권한) ·
//! iOS `UIImpactFeedbackGenerator`(권한 없음 — 휴대폰의 시스템 햅틱 설정을 따른다) · 웹 `navigator.vibrate`(Android 브라우저.
//! iOS Safari에는 없어 설정 줄도 숨긴다). PC는 없다.
use crate::world::Event;

/// 떨림의 세기.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Buzz {
    Light,
    Heavy,
}

impl Buzz {
    /// (길이 ms, 세기 1..255) — 길이는 Android · 웹, 세기는 세기를 고를 수 있는 Android 기기만. iOS는 시스템이 정한 짧은 탁.
    pub fn feel(self) -> (u32, u32) {
        match self {
            Buzz::Light => (18, 90),
            Buzz::Heavy => (45, 220),
        }
    }
}

/// 사건이 폰을 떨게 하나. 몇 가지만 — 맞힘마다 떨면 손이 지친다.
pub fn of(e: &Event) -> Option<Buzz> {
    match e {
        Event::PlayerHurt | Event::GuardBreak { .. } => Some(Buzz::Heavy),
        Event::Parry { .. } => Some(Buzz::Light),
        _ => None,
    }
}

/// 이 프레임의 사건들에서 낼 떨림(가장 센 것 하나).
pub fn strongest<'a>(events: impl IntoIterator<Item = &'a Event>) -> Option<Buzz> {
    events.into_iter().filter_map(of).max()
}

/// 이 기기가 떨 수 있나(설정 줄을 보일지).
pub fn available() -> bool {
    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        true
    }
    #[cfg(target_arch = "wasm32")]
    {
        extern "C" {
            fn knell_can_vibrate() -> u32;
        }
        // SAFETY: 정수를 돌려주는 JS 함수(web/index.html).
        unsafe { knell_can_vibrate() != 0 }
    }
    #[cfg(not(any(target_os = "android", target_os = "ios", target_arch = "wasm32")))]
    {
        false
    }
}

/// 한 번 떤다.
pub fn pulse(b: Buzz) {
    let (ms, amp) = b.feel();
    #[cfg(target_os = "android")]
    macroquad::miniquad::native::vibrate(ms as i32, amp as i32);
    #[cfg(target_os = "ios")]
    {
        let _ = (ms, amp);
        macroquad::miniquad::native::ios::impact(b == Buzz::Heavy);
    }
    #[cfg(target_arch = "wasm32")]
    {
        extern "C" {
            fn knell_vibrate(ms: u32);
        }
        let _ = amp;
        // SAFETY: 정수 하나를 받는 JS 함수(web/index.html).
        unsafe { knell_vibrate(ms) }
    }
    #[cfg(not(any(target_os = "android", target_os = "ios", target_arch = "wasm32")))]
    let _ = (ms, amp);
}

#[cfg(test)]
mod tests {
    use super::*;
    use macroquad::prelude::Vec3;

    #[test]
    fn hurt_outweighs_parry_and_hits_do_not_buzz() {
        let at = Vec3::ZERO;
        assert_eq!(strongest(&[Event::Hit { at }, Event::Swing]), None);
        assert_eq!(strongest(&[Event::Parry { at }]), Some(Buzz::Light));
        assert_eq!(
            strongest(&[Event::Parry { at }, Event::PlayerHurt]),
            Some(Buzz::Heavy)
        );
        assert_eq!(strongest(&[Event::GuardBreak { at }]), Some(Buzz::Heavy));
    }
}
