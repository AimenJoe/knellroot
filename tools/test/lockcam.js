// 락온 대상 바꾸기 · 숄더뷰 시선 따라가기(0298) 헤드리스 확인 — 개발판(깃발 128이 `window.knellCam`에 카메라 · 락온을 틱마다 적는다).
//   cargo build --release --target wasm32-unknown-unknown && sh tools/web/assemble.sh dist && node tools/test/lockcam.js dist shots/lockcam
// 1) "키보드만 배치로"(L 락온 · Z/C 땅 돌리기) → 엘리트 셋(앞 · 오른쪽 · 왼쪽 — 적은 세워 둔다): 락온 → C(→) 오른쪽 적 → C 그대로(돌아
//    넘어가지 않는다) → Z(←) 앞 → Z 왼쪽 → Z 그대로.
// 2) 빈 방에서 자유 숄더뷰(↑ 둘) → 기다림이 지난 뒤 D를 2초 쥔다(옆걸음) → 방위가 기대만큼 돈다(보통: 0.6 × 6 m/s / 5.5 m ≈ 37°/초).
// 3) 설정 "시점 자동 회전"을 끔(prefs 칸 43 = 1)으로 다시 불러 같은 걸음 → 방위 그대로.
// 4) 터치(가로 폰): 락온 중 돌리기 자리에 ◀ ▶가 뜨고 ▶ 탭이 대상을 바꾼다.
// 콘솔 에러 · 패닉 · 어긋난 값이 있으면 종료 코드 1.
const fs = require('fs');
const path = require('path');
const sceneKit = require('./scene');

const DIST = path.resolve(process.argv[2] || 'dist');
const OUT = path.resolve(process.argv[3] || 'shots/lockcam');
const PORT = 8141;
const KNOWN_NOISE = [/ReferenceError: register_plugin is not defined/];

let server = null;
async function main() {
  fs.mkdirSync(OUT, { recursive: true });
  server = await sceneKit.serve(DIST, { port: PORT });
  const browser = await sceneKit.launch();
  const page = await browser.newPage({ viewport: { width: 1280, height: 720 } });
  const errors = [];
  const fail = (m) => { console.log('  ✗ ' + m); errors.push(m); };
  const ok = (c, m) => (c ? console.log('  ✓ ' + m) : fail(m));
  page.on('console', (m) => { if (m.type() === 'error' && !KNOWN_NOISE.some((k) => k.test(m.text()))) errors.push(m.text()); });
  page.on('pageerror', (e) => { if (!KNOWN_NOISE.some((k) => k.test(String(e)))) errors.push(String(e)); });
  const { press, until, dev, keyboardOnly } = sceneKit(page, 80);
  await sceneKit.cheap(page);
  await sceneKit.unhurt(page);
  await sceneKit.still(page);
  await page.addInitScript(() => { window.knellTestFlags = (window.knellTestFlags | 0) | 128; });
  const shot = (name) => page.screenshot({ path: path.join(OUT, name + '.png') });
  const cam = () => page.evaluate(() => window.knellCam || null);
  const turned = (a, b) => ((b - a + 540) % 360) - 180;
  const open = async () => {
    await page.goto(`http://localhost:${PORT}/`);
    await until('Title', '타이틀', 60000); await page.waitForTimeout(300);
    await page.locator('#glcanvas').click({ position: { x: 4, y: 4 } });
  };

  // 1) 락온 대상 바꾸기.
  await open();
  await keyboardOnly();
  await dev('Scenario(Elites)'); await until('Sandbox', '엘리트 셋'); await page.waitForTimeout(800);
  await press('KeyL'); await page.waitForTimeout(500);
  let c = await cam();
  ok(c && c.lock >= 0 && c.mode === 'Lock', `락온 — ${JSON.stringify(c)}`);
  ok(c && c.switch === true, '바꿀 대상이 있다(터치 버튼 · 힌트의 조건)');
  const first = c.lock;
  await shot('l0-locked');
  const step = async (key, name) => { await press(key); await page.waitForTimeout(450); const n = await cam(); await shot(name); return n.lock; };
  const r1 = await step('KeyC', 'l1-right');
  ok(r1 !== first, `C(→) = 다른 대상 ${first} → ${r1}`);
  const r2 = await step('KeyC', 'l2-right-end');
  ok(r2 === r1, `오른쪽 끝에서 C = 그대로(돌아 넘어가지 않는다) ${r2}`);
  const l1 = await step('KeyZ', 'l3-left');
  ok(l1 === first, `Z(←) = 처음 대상으로 돌아온다 ${l1}`);
  const l2 = await step('KeyZ', 'l4-left-more');
  ok(l2 !== first && l2 !== r1, `Z 한 번 더 = 셋째 대상 ${l2}`);
  const l3 = await step('KeyZ', 'l5-left-end');
  ok(l3 === l2, `왼쪽 끝에서 Z = 그대로 ${l3}`);

  // 2) 시선 따라가기(보통 — 기본).
  const sidestep = async (label) => {
    await dev('Scenario(Empty)'); await until('Sandbox', '빈 방'); await page.waitForTimeout(600);
    for (let i = 0; i < 4 && ((await cam()) || {}).mode !== 'Free'; i++) { await press('ArrowUp'); await page.waitForTimeout(500); }
    ok(((await cam()) || {}).mode === 'Free', `${label}: 자유 숄더뷰`);
    await page.waitForTimeout(2600);   // 숄더뷰에 든 뒤의 기다림(1.5초) + 깨어남(0.5초)이 지나게
    const a = await cam();
    await page.keyboard.down('KeyD'); await page.waitForTimeout(1000);
    console.log('  ' + label + ' mid: ' + JSON.stringify(await cam()));
    await shot(`f-${label}-mid`);
    await page.waitForTimeout(1000); await page.keyboard.up('KeyD');
    const b = await cam();
    await shot(`f-${label}-end`);
    return turned(a.yaw, b.yaw);
  };
  const on = await sidestep('normal');
  console.log(`  보통: 옆걸음 2초에 ${on.toFixed(1)}°`);
  ok(Math.abs(on) > 40 && Math.abs(on) < 90, `보통이면 2초 옆걸음에 40~90° 돈다(기대 ≈ 37°/초 − 차오름) — ${on.toFixed(1)}°`);

  // 3) 끔: prefs 칸 43 = 1(끔 + 1).
  await page.evaluate(() => localStorage.setItem('knell.pref.43', '1'));
  await open();
  const off = await sidestep('off');
  console.log(`  끔: 옆걸음 2초에 ${off.toFixed(1)}°`);
  ok(Math.abs(off) < 0.5, `끔이면 돌지 않는다 — ${off.toFixed(1)}°`);

  // 4) 터치(가로 폰 844×390): 락온 중 바꿀 대상이 있으면 돌리기 자리에 ◀ ▶ — ▶를 탭하면 대상이 바뀐다.
  {
    const W = 844, H = 390;
    const ctx = await browser.newContext({ viewport: { width: W, height: H }, deviceScaleFactor: 2, hasTouch: true, isMobile: true });
    const tp = await ctx.newPage();
    tp.on('pageerror', (e) => { if (!KNOWN_NOISE.some((k) => k.test(String(e)))) errors.push(String(e)); });
    const kit = sceneKit(tp, 80);
    await sceneKit.cheap(tp); await sceneKit.unhurt(tp); await sceneKit.still(tp);
    await tp.addInitScript(() => { window.knellTestFlags = (window.knellTestFlags | 0) | 128; });
    await sceneKit.boot(tp, 'Scenario(Elites)');
    const cdp = await ctx.newCDPSession(tp);
    const touch = (type, pts) => cdp.send('Input.dispatchTouchEvent', { type, touchPoints: pts.map(([x, y], i) => ({ x, y, id: i + 1 })) });
    const tap = async ([x, y]) => { await touch('touchStart', [[x, y]]); await tp.waitForTimeout(60); await touch('touchEnd', []); await tp.waitForTimeout(60); };
    // src/touch/mod.rs layout()과 같은 식(touch.js와 같다): 락온 = 엄지 호 80°, 대상 바꾸기 = 돌리기 자리.
    const u = Math.min(W, H, 520), r = u * 0.09;
    const atk = [W - u * 0.238, H - u * 0.21];
    const at = (deg, dist) => { const a = deg * Math.PI / 180; return [atk[0] + Math.cos(a) * u * dist, atk[1] - Math.sin(a) * u * dist]; };
    const ps = r * 0.7, pc = ps * 1.4;
    const lockBtn = at(80, 0.44), right = [W - pc - ps * 2.9, pc];
    await tp.goto(`http://localhost:${PORT}/`);
    await kit.until('Sandbox', '터치: 엘리트 셋', 60000); await tp.waitForTimeout(1200);
    await tap(lockBtn); await tp.waitForTimeout(600);
    const c0 = await tp.evaluate(() => window.knellCam || null);
    ok(c0 && c0.lock >= 0 && c0.switch, `터치: 락온 + 바꿀 대상 — ${JSON.stringify(c0)}`);
    await tp.screenshot({ path: path.join(OUT, 't-locked-switch-buttons.png') });
    await tap(right); await tp.waitForTimeout(500);
    const c1 = await tp.evaluate(() => window.knellCam || null);
    ok(c1 && c1.lock >= 0 && c1.lock !== c0.lock, `터치: ▶ = 다른 대상 ${c0 && c0.lock} → ${c1 && c1.lock}`);
    await tp.screenshot({ path: path.join(OUT, 't-after-right.png') });
    await ctx.close();
  }

  await browser.close();
  server.close();
  console.log(errors.length ? errors.join('\n') : 'ok');
  process.exitCode = errors.length ? 1 : 0;
}
main().catch((e) => { console.error(e); process.exitCode = 1; if (server) server.close(); });
