// 깊이의 안내 시험(0398): 헤드리스 Chromium으로 새 판을 열어 서막 숲을 저절로 걷는다(시험 깃발 4 — `prologue.js`와 같은 도움).
//   1) 첫 분지의 기운 줄기 곁에서 "등 뒤에서 본다"가 뜬다 → 시점을 당기면(키보드는 휠, 터치는 눈 버튼) 걷힌다.
//   2) 다시 걸어 등성이 끝에 서면 "뛰어내린다"가 뜬다 → 뛰어내리면 둘 다 기록에 적힌다(`tut.tips` 비트 13 · 14).
//   마우스 · 키보드 1280×720과 터치 844×390 두 판. 안내의 자리와 두 시점은 그림으로 본다.
//   cargo build --release --target wasm32-unknown-unknown && sh tools/web/assemble.sh dist && node tools/test/depth.js dist shots
const fs = require('fs');
const path = require('path');
const sceneKit = require('./scene');

const DIST = path.resolve(process.argv[2] || 'dist');
const OUT = path.resolve(process.argv[3] || 'shots');
const PORT = 8171;
const KEY = 'knell.save.0';
const VIEW = 1 << 13;
const DROP = 1 << 14;

async function run(browser, touch) {
  const name = touch ? 'touch' : 'keys';
  const [w, h] = touch ? [844, 390] : [1280, 720];
  const ctx = await browser.newContext({ viewport: { width: w, height: h }, hasTouch: touch, isMobile: touch });
  const page = await ctx.newPage();
  await sceneKit.throttle(ctx, page);
  const errors = [];
  page.on('console', (m) => { if (m.type() === 'error' && !/register_plugin|cancel a touchstart event with cancelable=false/.test(m.text())) errors.push(m.text()); });
  const kit = sceneKit(page, 80);
  await sceneKit.unhurt(page);
  await sceneKit.prologue(page);
  const shot = (n) => page.screenshot({ path: path.join(OUT, `depth-${name}-${n}.png`) });
  const autopilot = (on) => page.evaluate((v) => { window.knellTestFlags = v ? (window.knellTestFlags | 4) : (window.knellTestFlags & ~4); }, on);
  // 안내가 뜬 때는 개발판이 콘솔에 적는다(`[tip] View`). 기록의 비트는 해 봤거나 세 번 떴을 때 선다(0399).
  const told = [];
  page.on('console', (m) => { const t = /\[tip\] (\w+)/.exec(m.text()); if (t) told.push(t[1]); });
  const tip = async (which, what) => {
    for (let i = 0; i < 1800; i++) {
      if (told.includes(which)) return;
      await page.waitForTimeout(50);
    }
    await shot('fail');
    throw new Error(`${name}: ${what} 안내가 뜨지 않았다 — ${told}`);
  };
  const recorded = (bit, what) => page.waitForFunction(([k, b]) => {
    const m = /tut\.tips=(\d+)/.exec(localStorage.getItem(k) || '');
    return m && (Number(m[1]) & b) !== 0;
  }, [KEY, bit], { timeout: 60000 }).catch(() => { throw new Error(`${name}: ${what} — 해 본 것이 기록되지 않았다`); });

  await page.goto(`http://localhost:${PORT}/`);
  await page.waitForFunction(() => !document.getElementById('knell-load'), null, { timeout: 60000 });
  await page.waitForTimeout(600);
  await kit.until('Title', `${name}: 타이틀`, 60000);
  await kit.press('Enter'); await kit.until('Slots', '시작하기 → 슬롯 창');
  await kit.press('Enter'); await kit.until('Play', '빈 슬롯 → 새 판');
  await page.waitForTimeout(3000);
  await kit.press('Escape');
  await page.waitForFunction((k) => /woke=1\n/.test(localStorage.getItem(k) || ''), KEY, { timeout: 90000 });
  // 터치로 이어 간다: 화면을 한 번 만지면 안내가 터치의 말로 바뀐다.
  if (touch) { await page.waitForTimeout(800); await page.touchscreen.tap(w * 0.5, h * 0.3); }
  // 시작 이야기가 걷힌 뒤에 걷는다: 이야기 · 구역 카드가 선 동안과 적이 쫓는 동안에는 이 안내들이 뜨지 않는다(저절로 걷기는 싸우지 않아
  // 등성이부터는 늘 쫓긴다) — 첫 분지의 기운 줄기 곁이 조용한 자리다.
  await page.waitForTimeout(12000);
  await autopilot(true);
  await tip('View', '시점');
  await autopilot(false);
  await page.waitForTimeout(500);
  await shot('1-view-tip');
  if (touch) {
    // 눈 버튼(오른쪽 위 구석 — `touch.js` `layout`의 view와 같은 식).
    const c = Math.min(w, h, 520) * 0.09 * 0.7 * 1.4;
    await page.touchscreen.tap(w - c, c);
  } else {
    await page.mouse.move(w / 2, h / 2);
    for (let i = 0; i < 3; i++) { await page.mouse.wheel(0, -120); await page.waitForTimeout(250); }
  }
  await page.waitForTimeout(1500);
  await shot('2-shoulder');
  // 안내 하나가 걷히면 게임의 시간으로 5초를 쉰다(`tutorial::TIP_REST`). 벽시계로 기다리면 느린 기계에서는 그 5초가 다 가기 전에 등성이를
  // 지나쳐 다음 안내가 뜨지 않았다 — 프레임으로 센다(한 프레임에 한 틱은 돈다, 330 = 5.5초). 화면이 멈추면 120초 뒤에 실패한다.
  await Promise.all([page.waitForTimeout(6000), kit.frames(330, 120000)]);
  await autopilot(true);
  await tip('Drop', '뛰어내리기');
  await autopilot(false);
  await page.waitForTimeout(400);
  await shot('3-drop-tip');
  // 뛰어내린다 → 두 안내가 다 기록된다. 벼랑 밑에서 카메라가 방랑자를 넘겨다본다(그림으로 본다, 0399).
  await autopilot(true);
  await page.waitForTimeout(1600);
  await autopilot(false);
  await page.waitForTimeout(900);
  await shot('4-below-the-ledge');
  await autopilot(true);
  await recorded(VIEW, '시점');
  await recorded(DROP, '뛰어내리기');
  await ctx.close();
  for (const e of errors) console.error(`${name}: ${e}`);
  return errors.length;
}

(async () => {
  fs.mkdirSync(OUT, { recursive: true });
  const server = await sceneKit.serve(DIST, { port: PORT });
  const browser = await sceneKit.launch();
  let bad = 0;
  try {
    for (const touch of [false, true]) bad += await run(browser, touch);
  } catch (e) { console.error(`FAIL ${e.message}`); bad += 1; }
  await browser.close();
  server.close();
  if (bad) process.exit(1);
  console.log('depth: 시점 · 뛰어내리기 안내 통과');
})();
