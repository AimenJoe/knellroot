// 놓지 못한 실의 몸(0393 — `holdfast.glb` · `taproot.glb` · `holdfast_knot.glb`)이 게임에 어떻게 서는지 찍는다 — 통과/실패가 아니라
// 그림을 보는 스크립트다(콘솔 에러만 실패). 규칙의 그림은 `holdfast.js`가 찍는다 — 여기는 몸만 본다.
//   cargo build --release --target wasm32-unknown-unknown && sh tools/web/assemble.sh dist
//   node tools/test/holdfast_body.js dist shots/holdfast_body [stand,taut,two,last,lock,phone]
// 개발 창 전투 묶음의 시험장 셋(`Scenario(Holdfast)` · `Scenario(HoldfastTwo)` · `Scenario(HoldfastLast)`). 사건이 난 틱은 덫으로 세워
// 찍는다(`Trap(Parry)` · `Trap(HoldSlack)` · `Trap(HoldUnfold)` · `Trap(HoldRelease)`). 받아치기는 때를 재지 않고 이어 누른다 — 그래서 이
// 스크립트 안에서만 패링 창을 넓힌다(`Lab(parry.window=0.5)`).
//   stand   서 있는 몸 · 곧은 뿌리 · 마디 넷(쿼터뷰 전체) → 당김의 예고(몸이 그 마디 반대로 젖힌다 → 그 마디 쪽으로 쏠린다) → 받아친 틱
//           (마디의 손가락 하나가 들린다) → 늘어진 가닥
//   taut    옆으로 걸어 비키고 팽팽히 남은 가닥(밝은 줄)을 본다
//   two     2단계 시험장: 펴진 마디 둘(빛깔이 돌아왔다) → 셋째가 펴지는 틱 → 조였다 푸는 숨(`rise`) → 번갈아 당김
//   last    마지막 한 칸: 놓이는 틱 → 두 팔이 뿌리를 놓고(`release`) → 쉰다(`rest`)
//   lock    락온 숄더뷰에서 본 몸(크기 · 띠 · 조준점)
//   phone   휴대폰 크기(844 × 390)의 쿼터뷰
// 다른 헤드리스 스크립트와 겹쳐 돌리지 않는다. 장면은 하나씩 돌린다.
const fs = require('fs');
const path = require('path');
const sceneKit = require('./scene');

const DIST = path.resolve(process.argv[2] || 'dist');
const OUT = path.resolve(process.argv[3] || 'shots/holdfast_body');
const WANT = (process.argv[4] || 'stand,taut,two,last,lock,phone').split(',');
const PORT = 8163;
const KNOWN_NOISE = [/ReferenceError: register_plugin is not defined/];

let server = null;
let browser = null;
async function main() {
  fs.mkdirSync(OUT, { recursive: true });
  server = await sceneKit.serve(DIST, { port: PORT });
  browser = await sceneKit.launch();
  const errors = [];
  const open = async ({ phone = false } = {}) => {
    const ctx = await browser.newContext(phone
      ? { viewport: { width: 844, height: 390 }, deviceScaleFactor: 3, hasTouch: true, isMobile: true }
      : { viewport: { width: 1280, height: 720 } });
    const page = await ctx.newPage();
    sceneKit.watch(page, errors, KNOWN_NOISE);
    const kit = sceneKit(page, 80);
    await sceneKit.unhurt(page);
    await page.addInitScript(() => { window.knellTestFlags = (window.knellTestFlags | 0) | 128; });
    await page.goto(`http://localhost:${PORT}/`);
    await kit.until('Title', '타이틀', 60000); await page.waitForTimeout(300);
    if (!phone) {
      await page.locator('#glcanvas').click({ position: { x: 4, y: 4 } });
      await kit.keyboardOnly();
    }
    const shot = (name) => page.screenshot({ path: path.join(OUT, name + '.png') });
    const mash = async (key, ms, gap = 90) => {
      for (let t = 0; t < ms; t += gap) { await page.keyboard.press(key); await page.waitForTimeout(gap); }
    };
    // 이어 찍기: `n`장을 `gap` ms마다(예고의 흐름).
    const burst = async (name, n, gap) => {
      for (let i = 0; i < n; i++) { await shot(`${name}-${String(i).padStart(2, '0')}`); await page.waitForTimeout(gap); }
    };
    const free = async () => { await kit.dev('Trap()'); await kit.dev('Hold(0)'); };
    return { ctx, page, kit, shot, mash, burst, free };
  };
  const yard = async (s, name, what) => {
    await s.kit.dev(`Scenario(${name})`); await s.kit.until('Sandbox', what);
    await s.kit.dev('Lab(parry.window=0.5)'); await s.kit.dev('Lab(parry.stamina=0)');
  };

  if (WANT.includes('stand')) {
    const s = await open();
    await yard(s, 'Holdfast', '놓지 못한 실');
    await s.page.waitForTimeout(600); await s.shot('a0-standing');
    // 첫 당김까지 이어 찍는다(쉼 → 예고 1초 → 뻗음).
    await s.burst('a1-pull', 16, 220);
    await s.kit.dev('Trap(Parry)');
    await s.mash('KeyK', 12000);
    await s.shot('a2-parried');
    await s.free(); await s.page.waitForTimeout(400); await s.shot('a3-slack');
    await s.page.waitForTimeout(600); await s.shot('a4-finger-up');
    // 둘째 · 셋째 칸까지 — 손가락 둘 · 마디 하나가 펴진다.
    await s.kit.dev('Trap(HoldUnfold)');
    await s.mash('KeyK', 40000);
    await s.shot('a5-unfold');
    await s.free(); await s.page.waitForTimeout(700); await s.shot('a6-unfolded');
    await s.page.waitForTimeout(1500); await s.shot('a7-unfolded');
    await s.ctx.close();
  }

  if (WANT.includes('taut')) {
    const s = await open();
    await yard(s, 'Holdfast', '놓지 못한 실');
    for (let i = 0; i < 4; i++) {
      await s.page.keyboard.down('KeyA'); await s.page.waitForTimeout(1500); await s.page.keyboard.up('KeyA');
      await s.shot(`b${i}-a`);
      await s.page.keyboard.down('KeyD'); await s.page.waitForTimeout(1500); await s.page.keyboard.up('KeyD');
      await s.shot(`b${i}-d`);
    }
    await s.ctx.close();
  }

  if (WANT.includes('two')) {
    const s = await open();
    await yard(s, 'HoldfastTwo', '놓지 못한 실 2단계');
    await s.page.waitForTimeout(700); await s.shot('d0-standing');
    await s.kit.dev('Trap(HoldUnfold)');
    await s.mash('KeyK', 14000);
    await s.shot('d1-unfold');
    await s.free();
    await s.burst('d2-breath', 14, 180);
    await s.burst('d3-roused', 10, 300);
    await s.ctx.close();
  }

  if (WANT.includes('last')) {
    const s = await open();
    await yard(s, 'HoldfastLast', '놓지 못한 실 · 마지막 한 칸');
    await s.page.waitForTimeout(700); await s.shot('e0-standing');
    await s.kit.dev('Trap(HoldRelease)');
    await s.mash('KeyK', 14000);
    await s.shot('e1-release');
    await s.free();
    await s.burst('e2-letting-go', 12, 350);
    await s.page.waitForTimeout(2500); await s.shot('e3-rest');
    await s.page.waitForTimeout(2500); await s.shot('e4-rest');
    await s.ctx.close();
  }

  if (WANT.includes('lock')) {
    const s = await open();
    await yard(s, 'Holdfast', '놓지 못한 실');
    await s.page.waitForTimeout(500);
    await s.page.keyboard.press('KeyL'); await s.page.waitForTimeout(1200);
    await s.shot('h0-lock');
    await s.burst('h1-lock-pull', 10, 300);
    // 뿌리 곁으로 걸어가 올려다본다.
    await s.page.keyboard.down('KeyW'); await s.page.waitForTimeout(900); await s.page.keyboard.up('KeyW');
    await s.shot('h2-lock-near');
    await s.ctx.close();
  }

  if (WANT.includes('phone')) {
    const s = await open({ phone: true });
    await yard(s, 'Holdfast', '놓지 못한 실');
    await s.page.waitForTimeout(900); await s.shot('g0-phone');
    await s.page.waitForTimeout(2200); await s.shot('g1-phone');
    await s.ctx.close();
  }

  if (errors.length) { console.error('콘솔 에러:\n' + errors.join('\n')); process.exitCode = 1; }
  console.log('holdfast_body: ' + WANT.join(',') + ' → ' + OUT);
}
main().catch((e) => { console.error(e); process.exitCode = 1; })
  .finally(async () => { if (browser) await browser.close(); if (server) await server.close(); });
