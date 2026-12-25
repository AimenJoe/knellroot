// 소개 페이지(site/) 그림의 후보를 찍는다(0362) — 개발판 웹 빌드를 헤드리스 Chromium 1280×720으로. 장면마다 개발 명령으로 서서
// 앞으로(화면 위) 걸으며 몇 장, 문 앞은 문지기가 깨면 락온(L — "키보드만 배치로")을 걸고 몇 장. 방랑자는 맞지 않는다(unhurt).
//   cargo build --release --target wasm32-unknown-unknown && sh tools/web/assemble.sh dist && node tools/site/shots.js dist shots/site [이름]
// 고르기는 사람이 한다 — 고른 것을 site/img/에 옮기고(`python3 tools/site/subset_font.py`와 같이) 페이지의 alt를 고친다.
// 다른 헤드리스 스크립트와 겹쳐 돌리지 않는다.
const fs = require('fs');
const path = require('path');
const sceneKit = require('../test/scene');

const DIST = path.resolve(process.argv[2] || 'dist');
const OUT = path.resolve(process.argv[3] || 'shots/site');
const ONLY = process.argv[4] || '';
const PORT = 8151;
// 이름 · 개발 명령 · 기다릴 장면 · 걸음(쥘 키, 쥘 ms의 차례 — 한 걸음마다 한 장) · 락온할지.
const SHOTS = [
  // 지역 카드: 들어서며 뜨는 지역 · 구역 이름 카드가 걷힌 뒤(settle)에 찍는다. 정원 · 갱도는 그 지역다운 물가(0301)에서.
  { tag: 'sanctuary', dev: 'Entrance', until: 'Play', settle: 7000, walk: [['KeyW', 1500], ['KeyW', 1500], ['KeyW', 1500], ['KeyW', 1500], ['KeyW', 1500], ['KeyW', 1500]] },
  { tag: 'gate', dev: 'Gate', until: 'Play', walk: [['KeyW', 1200], ['KeyW', 1200], ['KeyW', 1200], ['KeyW', 1200]], lock: true },
  { tag: 'village', dev: 'Residents', until: 'Play', settle: 7000, walk: [['KeyW', 800], ['KeyA', 800], ['KeyW', 1200], ['KeyD', 1500], ['KeyS', 1500]] },
  { tag: 'garden', dev: 'Water { works: false }', until: 'Play', settle: 7000, walk: [['KeyS', 1200], ['KeyA', 1200], ['KeyW', 1200], ['KeyD', 1500]] },
  { tag: 'works', dev: 'Water { works: true }', until: 'Play', settle: 7000, walk: [['KeyS', 1200], ['KeyA', 1200], ['KeyW', 1200], ['KeyD', 1500]] },
  // 다섯째 ~ 여덟째 지역. 문 앞(…Gate)은 문지기가 깨면 락온까지.
  { tag: 'resonance', dev: 'Resonance', until: 'Play', settle: 7000, walk: [['KeyW', 2600], ['KeyD', 2200], ['KeyW', 1200], ['KeyD', 1200], ['KeyW', 1200], ['KeyD', 1200], ['KeyW', 1500], ['KeyW', 1500]] },
  { tag: 'inner', dev: 'Inner', until: 'Play', settle: 7000, walk: [['KeyW', 5500], ['KeyD', 1200], ['KeyW', 1200], ['KeyD', 1500], ['KeyW', 1500], ['KeyW', 1500]] },
  { tag: 'seat', dev: 'SeatGate', until: 'Play', settle: 7000, walk: [['KeyW', 1200], ['KeyW', 1200], ['KeyW', 1200], ['KeyW', 1200]], lock: true },
  { tag: 'thirst', dev: 'ThirstSluice', until: 'Play', settle: 7000, walk: [['KeyW', 700], ['KeyF', 100], ['KeyW', 700], ['KeyF', 100], ['KeyW', 1500]] },
  // 아홉째 지역: 도착한 자리(곧은 뿌리가 처음 보인다)와 문 앞(놓지 못한 실 — 락온).
  { tag: 'below', dev: 'Below', until: 'Play', settle: 9000, walk: [['KeyW', 1500], ['KeyW', 1500], ['KeyW', 1500], ['KeyW', 1500], ['KeyW', 1500], ['KeyW', 1500]] },
  { tag: 'belowgate', dev: 'BelowGate', until: 'Play', settle: 7000, walk: [['KeyW', 1200], ['KeyW', 1200], ['KeyW', 1200], ['KeyW', 1200]], lock: true },
  { tag: 'hermit', dev: 'Scenario(Hermit)', until: 'Sandbox', walk: [['KeyW', 1000], ['KeyW', 800], ['KeyW', 600]], lock: true },
  { tag: 'roller', dev: 'Scenario(Roller)', until: 'Sandbox', walk: [['KeyW', 1000], ['KeyW', 800], ['KeyW', 600]], lock: true },
  { tag: 'eel', dev: 'Scenario(Eel)', until: 'Sandbox', walk: [['KeyW', 900], ['KeyK', 100], ['KeyK', 100]] },
];

let server = null;
async function main() {
  fs.mkdirSync(OUT, { recursive: true });
  server = await sceneKit.serve(DIST, { port: PORT });
  const browser = await sceneKit.launch();
  const errors = [];
  try {
    for (const s of SHOTS.filter((x) => !ONLY || x.tag === ONLY)) {
      const page = await browser.newPage({ viewport: { width: 1280, height: 720 } });
      page.on('pageerror', (e) => { if (!/register_plugin is not defined/.test(String(e))) errors.push(`${s.tag}: ${e}`); });
      const { until, dev, press, keyboardOnly } = sceneKit(page, 80);
      await sceneKit.unhurt(page);
      const shot = (name) => page.screenshot({ path: path.join(OUT, `${s.tag}-${name}.png`) });
      await page.goto(`http://localhost:${PORT}/`);
      await until('Title', '타이틀', 60000); await page.waitForTimeout(300);
      await page.locator('#glcanvas').click({ position: { x: 4, y: 4 } });
      await keyboardOnly();
      await dev(s.dev); await until(s.until, s.dev, 60000); await page.waitForTimeout(s.settle || 2500);
      await shot('0');
      let i = 1;
      for (const [key, ms] of s.walk) {
        await page.keyboard.down(key); await page.waitForTimeout(ms); await page.keyboard.up(key);
        await page.waitForTimeout(500);
        await shot(String(i++));
        if (s.lock) {
          await press('KeyL'); await page.waitForTimeout(900);
          await shot(`${i - 1}-lock`);
          await press('KeyL'); await page.waitForTimeout(400);
        }
      }
      await page.close();
    }
  } finally {
    await browser.close();
    server.close();
  }
  if (errors.length) { console.log(errors.join('\n')); process.exit(1); }
  console.log('site shots ok →', OUT);
}
main().catch((e) => { console.error(e); if (server) server.close(); process.exit(1); });
