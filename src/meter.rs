//! 프레임 재기(0292 — 사장 "일시정지 중에는 리소스 적게써야지" · "전체적으로 리소스 아낄수 있는 최적화 필요", 0287 "재고 나서 고친다").
//! 한 프레임의 우리 코드 몫을 셋으로 가른다 — 로직(틱) · 월드 그리기(`Renderer::draw`, 굴 장면이면 `draw_shaft`) · 그 밖의 그리기(HUD·창·글) —
//! 그리고 프레임 사이(엔진 몫과 기다림), 프레임당 할당 수(개발판만 — 아래 `Counting`). 60프레임마다 평균을 내어
//! 개발 줄(F3)에 셋째 줄로, 웹 개발판이면 페이지의 `window.knellPerf`에도 적는다(`screen::report_perf` → `tools/test/perf.js`).
//! 운영판(`--no-default-features`)은 할당을 세지 않고 페이지에 적지 않는다 — 시계 몇 번만 읽는다.

/// 지금 시각(ms). 웹은 페이지의 `performance.now()`(번들의 `now`는 `Date.now()`라 1ms로 끊긴다 — 1ms 안팎의 구간을 못 가른다),
/// 그 밖은 macroquad 시계.
pub fn now_ms() -> f64 {
    #[cfg(all(target_arch = "wasm32", feature = "dev"))]
    {
        extern "C" {
            fn knell_perf_now() -> f64;
        }
        // SAFETY: 인자 없이 수를 돌려주는 JS 함수(web/index.html).
        unsafe { knell_perf_now() }
    }
    #[cfg(not(all(target_arch = "wasm32", feature = "dev")))]
    {
        macroquad::time::get_time() * 1000.0
    }
}

/// 개발판의 할당 세기: 시스템 할당기를 그대로 부르고 횟수·바이트만 더한다(재는 것 말고는 하는 일이 없다).
#[cfg(feature = "dev")]
mod counting {
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

    pub static COUNT: AtomicU64 = AtomicU64::new(0);
    pub static BYTES: AtomicU64 = AtomicU64::new(0);

    pub struct Counting;

    // SAFETY: 모든 일을 `System`에 넘긴다 — 세는 것은 할당과 상관없는 원자 셈뿐.
    unsafe impl GlobalAlloc for Counting {
        unsafe fn alloc(&self, l: Layout) -> *mut u8 {
            COUNT.fetch_add(1, Relaxed);
            BYTES.fetch_add(l.size() as u64, Relaxed);
            System.alloc(l)
        }
        unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
            COUNT.fetch_add(1, Relaxed);
            BYTES.fetch_add(l.size() as u64, Relaxed);
            System.alloc_zeroed(l)
        }
        unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
            COUNT.fetch_add(1, Relaxed);
            BYTES.fetch_add(n as u64, Relaxed);
            System.realloc(p, l, n)
        }
        unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
            System.dealloc(p, l)
        }
    }

    #[global_allocator]
    static A: Counting = Counting;
}

/// 지금까지의 할당 (횟수, 바이트) — 개발판만, 운영판은 늘 0.
pub fn allocs() -> (u64, u64) {
    #[cfg(feature = "dev")]
    {
        use std::sync::atomic::Ordering::Relaxed;
        (counting::COUNT.load(Relaxed), counting::BYTES.load(Relaxed))
    }
    #[cfg(not(feature = "dev"))]
    (0, 0)
}

/// 한 프레임의 몫(ms · 수). `Meter::avg`는 60프레임 평균.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Split {
    /// 로직(고정 틱 — 그 프레임에 돈 틱 모두).
    pub tick: f64,
    /// 그 프레임에 돈 틱 수(느린 기계는 한 프레임에 여럿 — 틱당 몫은 `tick / ticks`).
    pub ticks: f64,
    /// 월드 그리기(3D 패스 · 마무리 패스 · 화면에 올리기).
    pub world: f64,
    /// 그 밖의 그리기(HUD · 창 · 글 · 터치 버튼 · 개발 줄).
    pub ui: f64,
    /// 우리 코드 전체(`App::frame`의 처음부터 끝까지).
    pub cpu: f64,
    /// 프레임 사이(지난 프레임의 시작부터 이번 시작까지 — 엔진·GL·기다림을 다 넣은 실제 간격).
    pub frame: f64,
    /// 할당 횟수 · 바이트(개발판).
    pub allocs: f64,
    pub alloc_kb: f64,
    /// 배치가 보낸 그리기 수 · 정점 수(`Renderer::batches` · `vertices`).
    pub draws: f64,
    pub verts: f64,
    /// 월드를 다시 그리지 않고 지난 그림을 다시 올린 프레임의 몫(0..1 — 멈춤 아래 얼린 월드, 0292).
    pub reused: f64,
    /// 쉬는 동안의 상한을 건 프레임의 몫(0..1 — 숨은 창 · 쉬는 메뉴, 0294).
    pub paced: f64,
    /// 프레임 시간의 흔들림(ms, 0337 — 지난 프레임과의 차의 크기): 엔진이 잰 것 · 박자에 맞춰 고른 것(누적기에 든 것).
    /// 화면이 고르게 도는데 앞의 것이 크면 재는 흔들림이고, 뒤의 것이 걷는 쿼터뷰의 화면 흐름에 옮는다.
    pub sway_raw: f64,
    pub sway: f64,
}

/// 60프레임을 모아 평균을 낸다.
#[derive(Default)]
pub struct Meter {
    sum: Split,
    n: u32,
    last_start: Option<f64>,
    pub avg: Split,
}

/// 평균을 내는 프레임 수(≈ 1초).
pub const WINDOW: u32 = 60;

impl Meter {
    /// 프레임 들머리: 지난 들머리부터의 간격을 더한다.
    pub fn start(&mut self, now: f64) {
        if let Some(t) = self.last_start.replace(now) {
            self.sum.frame += now - t;
        }
    }

    /// 프레임 하나의 몫을 더한다. 평균이 새로 났으면 참.
    pub fn add(&mut self, f: Split) -> bool {
        let s = &mut self.sum;
        s.tick += f.tick;
        s.ticks += f.ticks;
        s.world += f.world;
        s.ui += f.ui;
        s.cpu += f.cpu;
        s.allocs += f.allocs;
        s.alloc_kb += f.alloc_kb;
        s.draws += f.draws;
        s.verts += f.verts;
        s.reused += f.reused;
        s.paced += f.paced;
        s.sway_raw += f.sway_raw;
        s.sway += f.sway;
        self.n += 1;
        if self.n < WINDOW {
            return false;
        }
        let k = 1.0 / self.n as f64;
        let s = self.sum;
        self.avg = Split {
            tick: s.tick * k,
            ticks: s.ticks * k,
            world: s.world * k,
            ui: s.ui * k,
            cpu: s.cpu * k,
            // 간격은 n − 1개가 아니라 n개(첫 프레임의 간격은 앞 묶음의 끝에서 이어진다).
            frame: s.frame * k,
            allocs: s.allocs * k,
            alloc_kb: s.alloc_kb * k,
            draws: s.draws * k,
            verts: s.verts * k,
            reused: s.reused * k,
            paced: s.paced * k,
            sway_raw: s.sway_raw * k,
            sway: s.sway * k,
        };
        self.sum = Split::default();
        self.n = 0;
        true
    }

    /// 페이지에 적는 한 줄(JSON — `tools/test/perf.js`가 읽는다). 운영판은 적지 않는다(시험만 부른다).
    #[cfg_attr(not(feature = "dev"), allow(dead_code))]
    pub fn json(&self) -> String {
        let a = &self.avg;
        format!(
            "{{\"tick\":{:.3},\"ticks\":{:.2},\"world\":{:.3},\"ui\":{:.3},\"cpu\":{:.3},\"frame\":{:.3},\"allocs\":{:.1},\"alloc_kb\":{:.1},\"draws\":{:.1},\"verts\":{:.0},\"reused\":{:.2},\"paced\":{:.2},\"sway_raw\":{:.3},\"sway\":{:.3}}}",
            a.tick, a.ticks, a.world, a.ui, a.cpu, a.frame, a.allocs, a.alloc_kb, a.draws, a.verts, a.reused, a.paced, a.sway_raw, a.sway
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 평균은 `WINDOW` 프레임마다 한 번, 그 사이의 합을 프레임 수로 나눈 값이다.
    #[test]
    fn the_meter_averages_a_window_of_frames() {
        let mut m = Meter::default();
        for i in 0..WINDOW {
            m.start(i as f64 * 16.0);
            let fresh = m.add(Split {
                tick: 1.0,
                world: if i % 2 == 0 { 2.0 } else { 4.0 },
                reused: if i < WINDOW / 2 { 1.0 } else { 0.0 },
                ..Default::default()
            });
            assert_eq!(fresh, i == WINDOW - 1);
        }
        assert!((m.avg.tick - 1.0).abs() < 1e-9);
        assert!((m.avg.world - 3.0).abs() < 1e-9);
        assert!((m.avg.reused - 0.5).abs() < 1e-9);
        // 간격 59개 × 16ms / 60프레임.
        assert!((m.avg.frame - 16.0 * 59.0 / 60.0).abs() < 1e-9);
        assert!(m.json().starts_with("{\"tick\":1.000,"));
    }
}
