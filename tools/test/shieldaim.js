// 방패 조준 재현(0299 — 사장 2026-12-02 "방패 조준도 두 가지 고려해서 고쳐야해. 쿼터뷰에서 원거리 공격 조준과 겹치는점. 숄더뷰에서
//   막기모으기를 시전시작했던 방향으로 고정되는점"). 개발판(깃발 128 — `window.knellCam`에 입력 기준의 앞 `fwd` · 몸 `face` · 원거리 조준
//   `aim`(모두 atan2(x, z)의 도) · 땅 위 조준 표시 `show` · 상태 `st` · 모인 힘 `rush`를 틱마다).
//   cargo build --release --target wasm32-unknown-unknown && sh tools/web/assemble.sh dist && node tools/test/shieldaim.js dist shots/shieldaim
// 장치 셋 × 시점 둘. 패드는 `navigator.getGamepads`를 가짜 패드(표준 매핑)로 바꿔 끼운다 — 게임은 프레임마다 읽는다.
//   (A) 쿼터뷰: 막은 채 오른쪽 스틱 · 커서를 1초 돌린다 → 막는 동안 원거리 띠가 없고(`show` = None) 몸이 손이 겨눈 쪽(보조 없이)이며,
//       놓으면 몸이 본 쪽으로 들이받고, 그 뒤 원거리는 예전 그대로(스틱을 쥐면 띠 · RB = 쏘기, 스틱을 놓으면 조준이 남지 않는다).
//   (B) 자유 숄더뷰: 막은 채 시점을 90° 돌린다(패드 오른쪽 스틱 · 잡힌 마우스 · 터치 끌기) → 몸이 카메라 앞을 따르고 들이받기가 돌린 쪽.
// 콘솔 에러 · 어긋난 값이 있으면 종료 코드 1. 숫자는 콘솔에.
const fs = require('fs');
const path = require('path');
const sceneKit = require('./scene');

const DIST = path.resolve(process.argv[2] || 'dist');
const OUT = path.resolve(process.argv[3] || 'shots/shieldaim');
const PORT = 8142;
const KNOWN_NOISE = [/ReferenceError: register_plugin is not defined/, /Ignored attempt to cancel a touchstart event/];
const LB = 4, RB = 5, UP = 12;

// 가짜 패드(표준 매핑: 축 0·1 왼쪽, 2·3 오른쪽 — 아래 +, 버튼 4 LB · 5 RB · 12 십자 ↑).
function padInit() {
  const pad = {
    id: 'headless pad (STANDARD GAMEPAD)', index: 0, connected: true, mapping: 'standard', timestamp: 0,
    buttons: Array.from({ length: 17 }, () => ({ pressed: false, touched: false, value: 0 })), axes: [0, 0, 0, 0],
  };
  window.__pad = (b, on) => { pad.buttons[b] = { pressed: on, touched: on, value: on ? 1 : 0 }; pad.timestamp++; };
  window.__stick = (rx, ry, lx = 0, ly = 0) => { pad.axes = [lx, ly, rx, ry]; pad.timestamp++; };
  Object.defineProperty(navigator, 'getGamepads', { value: () => [pad, null, null, null], configurable: true });
}

const diff = (a, b) => ((((b - a + 180) % 360) + 360) % 360) - 180;
const rushDir = (st) => {
  const m = /Rush \{ t: [^,]+, dir: Vec3\(([-\d.e]+), ([-\d.e]+), ([-\d.e]+)\)/.exec(st || '');
  return m ? Math.atan2(Number(m[1]), Number(m[3])) * 180 / Math.PI : null;
};

let server = null;
async function main() {
  fs.mkdirSync(OUT, { recursive: true });
  server = await sceneKit.serve(DIST, { port: PORT });
  const browser = await sceneKit.launch();
  const errors = [];
  const fail = (m) => { console.log('  ✗ ' + m); errors.push(m); };
  const ok = (c, m) => (c ? console.log('  ✓ ' + m) : fail(m));
  const page0 = async (opts, boot) => {
    const ctx = await browser.newContext(opts);
    const page = await ctx.newPage();
    page.on('console', (m) => { if (m.type() === 'error' && !KNOWN_NOISE.some((k) => k.test(m.text()))) errors.push(m.text()); });
    page.on('pageerror', (e) => { if (!KNOWN_NOISE.some((k) => k.test(String(e)))) errors.push(String(e)); });
    const kit = sceneKit(page, 80);
    await sceneKit.cheap(page); await sceneKit.unhurt(page); await sceneKit.still(page);
    await page.addInitScript(() => { window.knellTestFlags = (window.knellTestFlags | 0) | 128; });
    await sceneKit.boot(page, ...boot);
    const cam = () => page.evaluate(() => window.knellCam || {});
    const shot = (name) => page.screenshot({ path: path.join(OUT, name + '.png') });
    return { ctx, page, kit, cam, shot };
  };
  const BOOT = ['Arm(Sword+Shield)', 'Scenario(Elites)'];

  // ── 1. 패드 ─────────────────────────────────────────────────────────
  {
    const { ctx, page, kit, cam, shot } = await page0({ viewport: { width: 1280, height: 720 } }, BOOT);
    await page.addInitScript(padInit);
    await page.goto(`http://localhost:${PORT}/`);
    await kit.until('Sandbox', '패드: 엘리트 셋', 60000); await page.waitForTimeout(1200);
    const pad = (b, on) => page.evaluate(([b, on]) => window.__pad(b, on), [b, on]);
    const stick = (rx, ry) => page.evaluate(([x, y]) => window.__stick(x, y), [rx, ry]);
    // 패드를 "쓴" 장치로(스틱을 살짝).
    await stick(0.6, 0); await page.waitForTimeout(150); await stick(0, 0); await page.waitForTimeout(400);
    console.log('패드 · 쿼터뷰(A)');
    let c = await cam();
    ok(c.mode === 'Quarter', `쿼터뷰 — ${c.mode}`);
    await pad(LB, true); await page.waitForTimeout(450);
    c = await cam();
    ok(/^Block/.test(c.st), `LB를 쥐면 막는다 — ${c.st}`);
    // 오른쪽 스틱을 1초 동안 한 바퀴(화면 오른쪽에서 반시계로 — 8쪽 × 125ms).
    const sweep = [];
    for (let k = 0; k <= 8; k++) {
      const th = k * Math.PI / 4;
      await stick(Math.cos(th), -Math.sin(th)); await page.waitForTimeout(125);
      const s = await cam(); sweep.push(s);
      if (k === 3) await shot('p1-quarter-guard-sweep');
    }
    ok(sweep.every((s) => s.show === 'None'), `막는 동안 원거리 띠가 없다 — ${[...new Set(sweep.map((s) => s.show))]}`);
    // 쪽 하나에 머물러 몸이 따라잡게 — 몸(방패) = 스틱 쪽 그대로, 원거리 조준(`aim`, 그려지지 않는다)은 보조가 붙을 수 있다.
    const holdAt = async (th, ms = 350) => { await stick(Math.cos(th), -Math.sin(th)); await page.waitForTimeout(ms); return cam(); };
    const rows = [];
    for (let k = 0; k < 16; k++) {
      const s = await holdAt(k * Math.PI / 8, 160);
      rows.push({ k, face: s.face, aim: s.aim, st: s.st.slice(0, 5), show: s.show });
    }
    const gap = rows.map((r) => (r.aim == null ? 0 : Math.abs(diff(r.face, r.aim))));
    console.log('  16쪽 — 몸과 원거리 조준(보조)의 차: ' + gap.map((g) => g.toFixed(1)).join(' '));
    ok(rows.every((r) => r.show === 'None' && r.st === 'Block'), '16쪽 내내 막는 중 · 띠 없음');
    // 오른쪽으로 쥐고 놓는다.
    c = await holdAt(0, 400);
    const faceR = c.face;
    await shot('p2-quarter-guard-right');
    await pad(LB, false); await page.waitForTimeout(50);
    c = await cam();
    const rd = rushDir(c.st);
    ok(rd != null && Math.abs(diff(faceR, rd)) < 3, `LB를 놓으면 몸이 본 쪽으로 들이받는다 — 몸 ${faceR}° 들이받기 ${rd && rd.toFixed(1)}° (${c.st.slice(0, 40)})`);
    await page.waitForTimeout(80); await shot('p3-quarter-rush');
    await page.waitForTimeout(900);
    c = await cam();
    ok(c.st === 'Idle' && c.show === 'Some(Cast)', `들이받은 뒤 스틱을 쥔 채면 예전처럼 원거리 띠 — ${c.st} ${c.show}`);
    ok(c.aim != null && Math.abs(diff(faceR, c.aim)) < 10, `원거리 조준 = 스틱 쪽(± 보조) — ${c.aim}`);
    await shot('p4-quarter-after-rush-stick');
    // 손을 떼면 조준이 남지 않는다.
    await stick(0, 0); await page.waitForTimeout(300);
    c = await cam();
    ok(c.aim == null && c.show === 'None', `스틱을 놓으면 조준 없음 — aim ${c.aim} show ${c.show}`);
    // 스틱을 쥐고 RB = 쏘기(예전 그대로).
    await stick(0, -1); await page.waitForTimeout(250);
    await pad(RB, true); await page.waitForTimeout(70);
    c = await cam();
    ok(/^Cast/.test(c.st) || /^CastCharge/.test(c.st), `스틱 + RB = 원거리 — ${c.st.slice(0, 30)}`);
    await pad(RB, false); await page.waitForTimeout(60); await shot('p5-quarter-cast-up');
    await stick(0, 0); await page.waitForTimeout(800);

    // 스틱을 먼저 쥐고 LB: 막기 전의 패링 창(`PState::Parry`) 동안 무엇이 보이나.
    await stick(1, 0); await page.waitForTimeout(300);
    await pad(LB, true);
    const pre = [];
    for (let i = 0; i < 14; i++) { await page.waitForTimeout(25); const s = await cam(); pre.push(`${s.st.split(' ')[0]}/${s.show}`); }
    console.log(`  스틱을 쥔 채 LB: ${[...new Set(pre)].join(' → ')}`);
    await pad(LB, false); await page.waitForTimeout(60); await stick(0, 0); await page.waitForTimeout(900);

    console.log('패드 · 자유 숄더뷰(B)');
    for (let i = 0; i < 4 && (await cam()).mode !== 'Free'; i++) { await pad(UP, true); await page.waitForTimeout(90); await pad(UP, false); await page.waitForTimeout(450); }
    c = await cam();
    ok(c.mode === 'Free', `십자 ↑ = 자유 숄더뷰 — ${c.mode}`);
    await page.waitForTimeout(400);
    await pad(LB, true); await page.waitForTimeout(450);
    const f0 = (await cam()).fwd;
    // 오른쪽 스틱 오른쪽으로 — 90° 돌 때까지(150°/초 ≈ 0.6초).
    await stick(1, 0);
    const lag = [];
    let midShot = false;
    for (let i = 0; i < 60; i++) {
      await page.waitForTimeout(40);
      const s = await cam();
      lag.push(Math.abs(diff(s.fwd, s.face)));
      if (!midShot && Math.abs(diff(f0, s.fwd)) > 45) { await shot('p6-free-guard-mid-turn'); midShot = true; }
      if (Math.abs(diff(f0, s.fwd)) >= 88) break;
    }
    await stick(0, 0); await page.waitForTimeout(150);
    c = await cam();
    const turned = diff(f0, c.fwd);
    console.log(`  카메라 ${turned.toFixed(1)}° 돌림 · 도는 동안 몸 - 카메라 앞의 차 최대 ${Math.max(...lag).toFixed(1)}°`);
    ok(Math.abs(turned) > 70, `막는 동안 시점이 돈다 — ${turned.toFixed(1)}°`);
    ok(/^Block/.test(c.st) && Math.abs(diff(c.fwd, c.face)) < 3, `막는 중 · 몸 = 카메라 앞 — ${c.st.slice(0, 12)} 몸 ${c.face} 앞 ${c.fwd}`);
    await shot('p7-free-guard-turned');
    await pad(LB, false); await page.waitForTimeout(50);
    c = await cam();
    const rf = rushDir(c.st);
    ok(rf != null && Math.abs(diff(c.fwd, rf)) < 3, `들이받기 = 돌린 카메라 앞 — 앞 ${c.fwd} 들이받기 ${rf && rf.toFixed(1)}° (처음 앞 ${f0})`);
    await page.waitForTimeout(80); await shot('p8-free-rush');
    await ctx.close();
  }

  // ── 2. 키보드 + 마우스 ───────────────────────────────────────────────
  {
    const { ctx, page, kit, cam, shot } = await page0({ viewport: { width: 1280, height: 720 } }, BOOT);
    await page.goto(`http://localhost:${PORT}/`);
    await kit.until('Sandbox', '마우스: 엘리트 셋', 60000); await page.waitForTimeout(1200);
    console.log('키보드 + 마우스 · 쿼터뷰(A)');
    await page.mouse.move(700, 360, { steps: 4 }); await page.waitForTimeout(300);
    await page.keyboard.down('ShiftLeft'); await page.waitForTimeout(450);
    let c = await cam();
    ok(/^Block/.test(c.st), `L-Shift를 쥐면 막는다 — ${c.st}`);
    // 몸 둘레(화면 가운데쯤)를 1초 돈다.
    const cx = 640, cy = 380, R = 220;
    const seen = [];
    for (let k = 0; k <= 16; k++) {
      const th = k * Math.PI / 8;
      await page.mouse.move(cx + R * Math.cos(th), cy - R * Math.sin(th), { steps: 2 }); await page.waitForTimeout(60);
      const s = await cam(); seen.push(s);
      if (k === 6) await shot('k1-quarter-guard-cursor');
    }
    ok(seen.every((s) => s.show === 'None'), `막는 동안 원거리 띠가 없다 — ${[...new Set(seen.map((s) => s.show))]}`);
    await page.mouse.move(cx + R, cy, { steps: 3 }); await page.waitForTimeout(400);
    c = await cam();
    ok(c.aim != null && Math.abs(diff(c.face, c.aim)) < 3, `몸 = 커서 쪽 — 몸 ${c.face} 커서 쪽 ${c.aim}`);
    const faceR = c.face;
    await page.keyboard.up('ShiftLeft'); await page.waitForTimeout(50);
    c = await cam();
    const rd = rushDir(c.st);
    ok(rd != null && Math.abs(diff(faceR, rd)) < 3, `Shift를 놓으면 커서 쪽으로 들이받는다 — ${rd && rd.toFixed(1)}°`);
    await page.waitForTimeout(80); await shot('k2-quarter-rush');
    await page.waitForTimeout(900);
    await page.mouse.down({ button: 'right' }); await page.waitForTimeout(50); await page.mouse.up({ button: 'right' });
    await page.waitForTimeout(20);
    c = await cam();
    ok(/^Cast/.test(c.st), `오른쪽 클릭 = 원거리(예전 그대로) — ${c.st.slice(0, 30)}`);
    await page.waitForTimeout(900);

    console.log('키보드 + 마우스 · 자유 숄더뷰(B)');
    for (let i = 0; i < 4 && (await cam()).mode !== 'Free'; i++) { await page.mouse.wheel(0, -120); await page.waitForTimeout(400); }
    c = await cam();
    ok(c.mode === 'Free', `휠 = 자유 숄더뷰 — ${c.mode}`);
    await page.waitForTimeout(500);
    // 잡힌 포인터의 움직임 = 캔버스의 mousemove `movementX`(번들이 `raw_mouse_move`로 넘긴다) — 헤드리스의 page.mouse는 이 값을
    // 채우지 않을 수 있어 같은 사건을 캔버스에 바로 보낸다.
    const nudge = (dx) => page.evaluate((dx) => {
      const c = document.getElementById('glcanvas');
      c.dispatchEvent(new MouseEvent('mousemove', { clientX: 640, clientY: 360, movementX: dx, movementY: 0, bubbles: true }));
    }, dx);
    for (let i = 0; i < 3; i++) { await nudge(2); await page.waitForTimeout(30); }
    {
      const a = (await cam()).fwd;
      for (let i = 0; i < 10; i++) { await nudge(5); await page.waitForTimeout(30); }
      await page.waitForTimeout(150);
      const b = (await cam()).fwd;
      console.log(`  막지 않고 마우스 50 px: 카메라 ${diff(a, b).toFixed(1)}°`);
    }
    await page.keyboard.down('ShiftLeft'); await page.waitForTimeout(450);
    const f0 = (await cam()).fwd;
    // 0.2°/px — 450 px ≈ 90°, 1초에 걸쳐(프레임마다 받는 만큼).
    const lag = [];
    for (let i = 1; i <= 15; i++) {
      for (let j = 0; j < 3; j++) { await nudge(10); await page.waitForTimeout(16); }
      await page.waitForTimeout(20);
      const s = await cam(); lag.push(Math.abs(diff(s.fwd, s.face)));
      if (i === 8) await shot('k3-free-guard-mid-turn');
    }
    await page.waitForTimeout(200);
    c = await cam();
    const turned = diff(f0, c.fwd);
    console.log(`  카메라 ${turned.toFixed(1)}° 돌림 · 몸 - 카메라 앞의 차 최대 ${Math.max(...lag).toFixed(1)}° · 마우스로 보기 ${c.gate}`);
    ok(Math.abs(turned) > 60, `막는 동안 마우스로 시점이 돈다 — ${turned.toFixed(1)}°`);
    ok(/^Block/.test(c.st) && Math.abs(diff(c.fwd, c.face)) < 3, `막는 중 · 몸 = 카메라 앞 — 몸 ${c.face} 앞 ${c.fwd}`);
    await shot('k4-free-guard-turned');
    await page.keyboard.up('ShiftLeft'); await page.waitForTimeout(50);
    c = await cam();
    const rf = rushDir(c.st);
    ok(rf != null && Math.abs(diff(c.fwd, rf)) < 3, `들이받기 = 돌린 카메라 앞 — 앞 ${c.fwd} 들이받기 ${rf && rf.toFixed(1)}° (처음 ${f0})`);
    await page.waitForTimeout(80); await shot('k5-free-rush');
    await ctx.close();
  }

  // ── 3. 터치(가로 폰) ────────────────────────────────────────────────
  {
    const W = 844, H = 390;
    const { ctx, page, kit, cam, shot } = await page0({ viewport: { width: W, height: H }, deviceScaleFactor: 2, hasTouch: true, isMobile: true }, BOOT);
    const cdp = await ctx.newCDPSession(page);
    const touch = (type, pts) => cdp.send('Input.dispatchTouchEvent', { type, touchPoints: pts.map(([x, y, id]) => ({ x, y, id })) });
    // src/touch/mod.rs layout()과 같은 식(touch.js와 같다).
    const u = Math.min(W, H, 520), r = u * 0.09;
    const atk = [W - u * 0.238, H - u * 0.21];
    const at = (deg, dist) => { const a = deg * Math.PI / 180; return [atk[0] + Math.cos(a) * u * dist, atk[1] - Math.sin(a) * u * dist]; };
    const ps = r * 0.7, pc = ps * 1.4;
    const parry = at(146, 0.26), cast = at(104, 0.26), view = [W - pc, pc];
    await page.goto(`http://localhost:${PORT}/`);
    await kit.until('Sandbox', '터치: 엘리트 셋', 60000); await page.waitForTimeout(1200);
    console.log('터치 · 쿼터뷰(A)');
    await touch('touchStart', [[...parry, 1]]); await page.waitForTimeout(450);
    let c = await cam();
    ok(/^Block/.test(c.st), `막기 버튼을 쥐면 막는다 — ${c.st}`);
    const face0 = c.face;
    await shot('t1-quarter-guard');
    // 쿼터뷰에서 겨눌 손: 원거리 버튼을 끄는 것뿐 — 끄는 동안 무엇이 보이고, 떼면 무엇이 나가나.
    const R = Math.min(W, H) * 0.14;
    await touch('touchStart', [[...parry, 1], [...cast, 2]]); await page.waitForTimeout(60);
    for (let i = 1; i <= 5; i++) { await touch('touchMove', [[...parry, 1], [cast[0] - R * 0.18 * i, cast[1], 2]]); await page.waitForTimeout(40); }
    await page.waitForTimeout(300);
    c = await cam();
    console.log(`  막은 채 원거리 버튼을 왼쪽으로 끌면: 상태 ${c.st.slice(0, 12)} · 표시 ${c.show} · 몸 ${face0} → ${c.face} · 조준 ${c.aim}`);
    await shot('t2-quarter-guard-drag-cast');
    // 두 손가락을 함께 뗀다(CDP는 손가락 하나만 떼는 길이 없다).
    await touch('touchEnd', []);
    const after = [];
    for (let i = 0; i < 12; i++) { await page.waitForTimeout(25); const s = await cam(); after.push(`${s.st.split(' ')[0]}/${s.show}`); }
    console.log(`  두 손가락을 떼면: ${[...new Set(after)].join(' → ')}`);
    await shot('t2b-quarter-guard-cast-released');
    await page.waitForTimeout(900);

    console.log('터치 · 자유 숄더뷰(B)');
    await touch('touchStart', [[...view, 1]]); await page.waitForTimeout(60); await touch('touchEnd', []); await page.waitForTimeout(900);
    c = await cam();
    ok(c.mode === 'Free', `눈 버튼 = 자유 숄더뷰 — ${c.mode}`);
    await touch('touchStart', [[...parry, 1]]); await page.waitForTimeout(450);
    const f0 = (await cam()).fwd;
    // 둘째 손가락: 화면 오른쪽 반의 빈 자리를 왼쪽으로 끈다(시점 돌리기).
    // 버튼 없는 자리(touch.js t01c와 같은 곳)에서 오른쪽으로.
    const y = H * 0.4;
    let x = W * 0.58;
    await touch('touchStart', [[...parry, 1], [x, y, 2]]); await page.waitForTimeout(40);
    const lag = [];
    for (let i = 1; i <= 12; i++) {
      x += 12; await touch('touchMove', [[...parry, 1], [x, y, 2]]); await page.waitForTimeout(60);
      const s = await cam(); lag.push(Math.abs(diff(s.fwd, s.face)));
      if (i === 6) await shot('t3-free-guard-mid-turn');
    }
    await touch('touchMove', [[...parry, 1]]); await page.waitForTimeout(200);
    c = await cam();
    const turned = diff(f0, c.fwd);
    console.log(`  카메라 ${turned.toFixed(1)}° 돌림 · 몸 - 카메라 앞의 차 최대 ${Math.max(...lag).toFixed(1)}°`);
    ok(Math.abs(turned) > 30, `막는 동안 끌어서 시점이 돈다 — ${turned.toFixed(1)}°`);
    ok(/^Block/.test(c.st) && Math.abs(diff(c.fwd, c.face)) < 3, `막는 중 · 몸 = 카메라 앞 — 몸 ${c.face} 앞 ${c.fwd}`);
    await shot('t4-free-guard-turned');
    await touch('touchEnd', []); await page.waitForTimeout(40);
    c = await cam();
    const rf = rushDir(c.st);
    ok(rf != null && Math.abs(diff(c.fwd, rf)) < 3, `들이받기 = 돌린 카메라 앞 — 앞 ${c.fwd} 들이받기 ${rf && rf.toFixed(1)}° (처음 ${f0})`);
    await page.waitForTimeout(80); await shot('t5-free-rush');
    await ctx.close();
  }

  await browser.close();
  server.close();
  console.log(errors.length ? errors.join('\n') : 'ok');
  process.exitCode = errors.length ? 1 : 0;
}
main().catch((e) => { console.error(e); process.exitCode = 1; if (server) server.close(); });
