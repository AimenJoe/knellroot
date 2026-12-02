//! 앱이 내려갔다(0257, nail 0298 꼴): 엔진이 내는 "최소화" 사건 — Android onPause, iOS 비활성, 웹 탭 숨김·창 포커스 잃음,
//! PC 창 최소화. macroquad 입력 구독 하나로 듣고, 앱은 프레임마다 `take`로 한 번 묻는다(구독은 매 프레임 비워야 쌓이지 않는다).
//! 싸움 중이면 멈춤 창을 연다(`tick_play`) — 돌아왔을 때 적이 먼저 움직이지 않는다. 기록은 바뀔 때마다 이미 적는다(`persist`).

pub(super) struct Away {
    sub: usize,
    went: bool,
    /// 내려가거나 돌아온 일이 있었나(0292 — 멈춘 월드의 지난 그림을 다시 쓰지 않고 한 번 새로 그린다: 표면을 다시 만든 기기에서도 안전하게).
    stirred: bool,
}

impl Away {
    pub(super) fn new() -> Self {
        Self {
            sub: macroquad::input::utils::register_input_subscriber(),
            went: false,
            stirred: false,
        }
    }

    /// 지난 물음 뒤로 내려간 적이 있나.
    pub(super) fn take(&mut self) -> bool {
        let sub = self.sub;
        macroquad::input::utils::repeat_all_miniquad_input(self, sub);
        std::mem::take(&mut self.went)
    }

    /// 지난 물음 뒤로 내려가거나 돌아온 적이 있나(`take`가 사건을 읽은 뒤에 묻는다).
    pub(super) fn stirred(&mut self) -> bool {
        std::mem::take(&mut self.stirred)
    }
}

impl macroquad::miniquad::EventHandler for Away {
    fn update(&mut self) {}
    fn draw(&mut self) {}
    fn window_minimized_event(&mut self) {
        self.went = true;
        self.stirred = true;
    }
    fn window_restored_event(&mut self) {
        self.stirred = true;
    }
}
