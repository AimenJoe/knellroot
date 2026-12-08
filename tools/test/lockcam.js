// 락온 대상 바꾸기 · 넘겨다보기(0338) · 숄더뷰 시선 따라가기(0298) 헤드리스 확인 — 개발판(깃발 128이 `window.knellCam`에 카메라 · 락온을 틱마다 적는다).
//   cargo build --release --target wasm32-unknown-unknown && sh tools/web/assemble.sh dist && node tools/test/lockcam.js dist shots/lockcam
// 1) "키보드만 배치로"(L 락온 · Z/C 돌리기 · ←/→ 대상 바꾸기) → 엘리트 셋(앞 · 오른쪽 · 왼쪽 — 적은 세워 둔다): 락온 → →(오른쪽 적) → → 그대로
//    (돌아 넘어가지 않는다) → ← 앞 → ← 왼쪽 → ← 그대로. 그 다음 C를 쥔다: 대상은 그대로고 눈만 오른쪽으로 넘겨다본다 — 놓으면 돌아온다.
//    자유 숄더뷰에서 락온했다 풀면 높이 각이 락온의 것 그대로다(고개를 들지 않는다).
// 2) 빈 방에서 자유 숄더뷰(↑ 둘) → 기다림이 지난 뒤 D를 2초 쥔다(옆걸음) → 방위가 기대만큼 돈다(보통: 0.8 × 6 m/s / 5.5 m ≈ 50°/초).
// 3) 설정 "시점 자동 회전"을 끔(prefs 칸 43 = 1)으로 다시 불러 같은 걸음 → 방위 그대로.
// 4) 터치(가로 폰): 락온 중 돌리기 자리에 ◀ ▶가 뜨고 ▶ 탭이 대상을 바꾼다.
// 5) 기본 배치(키보드 + 마우스): 휠 클릭 락온 → 휠을 아래로 한 칸 = 오른쪽 대상, 위로 한 칸 = 돌아온다. 마우스를 움직여서는 바뀌지 않는다.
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
  const r1 = await step('ArrowRight', 'l1-right');
  ok(r1 !== first, `→ = 다른 대상 ${first} → ${r1}`);
  const r2 = await step('ArrowRight', 'l2-right-end');
  ok(r2 === r1, `오른쪽 끝에서 → = 그대로(돌아 넘어가지 않는다) ${r2}`);
  const l1 = await step('ArrowLeft', 'l3-left');
  ok(l1 === first, `← = 처음 대상으로 돌아온다 ${l1}`);
  const l2 = await step('ArrowLeft', 'l4-left-more');
  ok(l2 !== first && l2 !== r1, `← 한 번 더 = 셋째 대상 ${l2}`);
  const l3 = await step('ArrowLeft', 'l5-left-end');
  ok(l3 === l2, `왼쪽 끝에서 ← = 그대로 ${l3}`);
  // 넘겨다보기(0338): 돌리기 버튼(C)을 쥐는 동안 눈만 오른쪽으로 — 대상 · 입력 기준은 그대로, 놓으면 돌아온다.
  await step('ArrowRight', 'l6-front-again');
  const before = await cam();
  await page.keyboard.down('KeyC'); await page.waitForTimeout(700);
  const held = await cam(); await shot('p1-peek-right');
  await page.keyboard.up('KeyC'); await page.waitForTimeout(700);
  const let_go = await cam(); await shot('p2-peek-released');
  ok(held.lock === before.lock && held.mode === 'Lock', `쥐어도 대상은 그대로 ${before.lock} → ${held.lock}`);
  ok(held.peek > 55, `C를 쥐면 오른쪽으로 넘겨다본다 — ${held.peek}°`);
  ok(Math.abs(turned(before.fwd, held.fwd)) < 1, `입력 기준은 돌지 않는다 — ${before.fwd} → ${held.fwd}`);
  ok(Math.abs(let_go.peek) < 2 && let_go.lock === before.lock, `놓으면 돌아온다 — ${let_go.peek}°`);
  await page.keyboard.down('KeyZ'); await page.waitForTimeout(700);
  const heldL = await cam(); await shot('p3-peek-left');
  await page.keyboard.up('KeyZ'); await page.waitForTimeout(500);
  ok(heldL.peek < -55 && heldL.lock === before.lock, `Z를 쥐면 왼쪽으로 — ${heldL.peek}°`);
  // 풀림의 높이 각(0338): 자유 숄더뷰 → 락온 → 풀기 = 락온이 내려다보던 각 그대로.
  await press('KeyL'); await page.waitForTimeout(700);
  for (let i = 0; i < 4 && ((await cam()) || {}).mode !== 'Free'; i++) { await press('ArrowUp'); await page.waitForTimeout(500); }
  await press('KeyL'); await page.waitForTimeout(900);
  const lk = await cam();
  await shot('u1-locked-from-free');
  await press('KeyL'); await page.waitForTimeout(900);
  const fr = await cam();
  await shot('u2-unlocked');
  ok(lk.mode === 'Lock' && fr.mode === 'Free', `자유 숄더뷰에서 락온 → 풀기 — ${lk.mode} → ${fr.mode}`);
  ok(lk.pitch > 1 && Math.abs(fr.pitch - lk.pitch) < 0.2, `풀려도 높이 각은 그대로 — ${lk.pitch}° → ${fr.pitch}°`);

  // 2) 시선 따라가기(보통 — 기본).
  const sidestep = async (label) => {
    await dev('Scenario(Empty)'); await until('Sandbox', '빈 방'); await page.waitForTimeout(600);
    for (let i = 0; i < 4 && ((await cam()) || {}).mode !== 'Free'; i++) { await press('ArrowUp'); await page.waitForTimeout(500); }
    ok(((await cam()) || {}).mode === 'Free', `${label}: 자유 숄더뷰`);
    await page.waitForTimeout(2600);   // 숄더뷰에 든 뒤의 기다림(1초) + 깨어남(0.5초)이 지나게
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
  ok(Math.abs(on) > 70 && Math.abs(on) < 140, `보통이면 2초 옆걸음에 70~140° 돈다(기대 ≈ 50°/초 — 찍는 틈만큼 더 걷는다) — ${on.toFixed(1)}°`);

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

  // 5) 기본 배치(키보드 + 마우스): 휠 = 대상 바꾸기. 마우스를 움직이는 것으로는 바뀌지 않는다.
  {
    const ctx = await browser.newContext({ viewport: { width: 1280, height: 720 } });
    const mp = await ctx.newPage();
    mp.on('pageerror', (e) => { if (!KNOWN_NOISE.some((k) => k.test(String(e)))) errors.push(String(e)); });
    const kit = sceneKit(mp, 80);
    await sceneKit.cheap(mp); await sceneKit.unhurt(mp); await sceneKit.still(mp);
    await mp.addInitScript(() => { window.knellTestFlags = (window.knellTestFlags | 0) | 128; });
    await sceneKit.boot(mp, 'Scenario(Elites)');
    await mp.goto(`http://localhost:${PORT}/`);
    await kit.until('Sandbox', '마우스: 엘리트 셋', 60000); await mp.waitForTimeout(1200);
    const mcam = () => mp.evaluate(() => window.knellCam || null);
    await mp.mouse.move(640, 300); await mp.waitForTimeout(200);
    await mp.mouse.click(640, 300, { button: 'middle' }); await mp.waitForTimeout(700);
    const m0 = await mcam();
    ok(m0 && m0.lock >= 0 && m0.mode === 'Lock', `마우스: 휠 클릭 락온 — ${JSON.stringify(m0 && { lock: m0.lock, mode: m0.mode })}`);
    await mp.mouse.wheel(0, 120); await mp.waitForTimeout(600);
    const m1 = await mcam();
    ok(m1 && m1.lock >= 0 && m1.lock !== m0.lock && m1.mode === 'Lock', `마우스: 휠 아래 = 다른 대상 ${m0 && m0.lock} → ${m1 && m1.lock}`);
    await mp.mouse.wheel(0, -120); await mp.waitForTimeout(600);
    const m2 = await mcam();
    ok(m2 && m2.lock === m0.lock, `마우스: 휠 위 = 돌아온다 ${m2 && m2.lock}`);
    for (let i = 0; i < 12; i++) { await mp.mouse.move(640 + (i % 2 ? 260 : -260), 300); await mp.waitForTimeout(40); }
    await mp.waitForTimeout(300);
    const m3 = await mcam();
    ok(m3 && m3.lock === m2.lock, `마우스: 움직여서는 바뀌지 않는다 ${m3 && m3.lock}`);
    await mp.screenshot({ path: path.join(OUT, 'm-wheel.png') });
    await ctx.close();
  }

  await browser.close();
  server.close();
  console.log(errors.length ? errors.join('\n') : 'ok');
  process.exitCode = errors.length ? 1 : 0;
}
main().catch((e) => { console.error(e); process.exitCode = 1; if (server) server.close(); });
