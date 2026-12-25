// 기억의 자리(0392 9절 8 — 뿌리 아래의 곁방 넷)의 그림을 찍는다 — 통과/실패가 아니라 그림을 보는 스크립트다(콘솔 에러만 실패).
//   cargo build --release --target wasm32-unknown-unknown && sh tools/web/assemble.sh dist
//   node tools/test/memory.js dist shots/memory [rooms,loose,phone]
// 개발 창 지역 묶음의 줄 다섯: 방 문 안쪽 `BelowMemory(0..3)`(권양지기 · 종지기 · 이끼 문지기 · 문지기)와 기억 하나를 이긴 판의 문 앞
// `BelowGateLoose`.
//   rooms  방마다: 문 안쪽에 서서 일어나는 동안(띠 · 카드) → 싸우는 동안(빛깔이 다른 몸) → 락온한 어깨 너머
//   loose  기억 하나를 이긴 판: 문 앞에서 마지막 자리로 걸어 들어가 첫 마디가 한 칸 비어 선 것
//   phone  휴대폰 크기 터치 화면(844 × 390)에서 방 하나 — 띠 · 이름 · 터치 버튼이 겹치지 않는지
// 다른 헤드리스 스크립트와 겹쳐 돌리지 않는다.
const fs = require('fs');
const path = require('path');
const sceneKit = require('./scene');

const DIST = path.resolve(process.argv[2] || 'dist');
const OUT = path.resolve(process.argv[3] || 'shots/memory');
const WANT = (process.argv[4] || 'rooms,loose,phone').split(',');
const PORT = 8163;
const KNOWN_NOISE = [/ReferenceError: register_plugin is not defined/];
// 방마다의 이름(지역의 `memories` 표의 차례).
const ROOMS = ['overseer', 'bellkeeper', 'mossward', 'warden'];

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
    return { ctx, page, kit, shot };
  };
  const enter = async (s, k) => {
    await s.kit.dev(`BelowMemory(${k})`); await s.kit.until('Play', `기억의 자리 ${k}`); await s.page.waitForTimeout(900);
  };

  if (WANT.includes('rooms')) {
    for (let k = 0; k < ROOMS.length; k++) {
      const name = ROOMS[k];
      const s = await open();
      await enter(s, k);
      await s.shot(`a${k}-${name}-1-waking`);
      await s.page.waitForTimeout(2600); await s.shot(`a${k}-${name}-2-fight`);
      await s.page.keyboard.press('KeyL'); await s.page.waitForTimeout(900); await s.shot(`a${k}-${name}-3-locked`);
      await s.page.waitForTimeout(2500); await s.shot(`a${k}-${name}-4-locked`);
      console.log(`room ${k} (${name}): cam ${JSON.stringify(await s.page.evaluate(() => window.knellCam || null))}`);
      await s.ctx.close();
    }
  }

  if (WANT.includes('loose')) {
    const s = await open();
    await s.kit.dev('BelowGateLoose'); await s.kit.until('Play', '기억 하나를 이긴 판의 문 앞'); await s.page.waitForTimeout(1500);
    await s.shot('b0-gate');
    const z0 = (await s.page.evaluate(() => window.knellCam || null) || {}).z;
    await s.page.keyboard.down('KeyW');
    for (let i = 0; i < 80; i++) {
      await s.page.waitForTimeout(200);
      const c = await s.page.evaluate(() => window.knellCam || null);
      if (c && z0 !== undefined && c.z < z0 - 9) break;
    }
    await s.page.keyboard.up('KeyW');
    await s.shot('b1-waking');
    await s.page.waitForTimeout(3500); await s.shot('b2-one-hold-loose');
    await s.page.waitForTimeout(2500); await s.shot('b3-one-hold-loose');
    await s.ctx.close();
  }

  if (WANT.includes('phone')) {
    const s = await open({ phone: true });
    await enter(s, 3);
    await s.page.waitForTimeout(3200);
    // 키보드로 걸어왔으니 터치 버튼이 걷혀 있다 — 빈 자리를 한 번 짚어 터치로 돌린다.
    await s.page.touchscreen.tap(422, 150); await s.page.waitForTimeout(500);
    await s.shot('c0-phone-fight');
    await s.page.waitForTimeout(1800);
    await s.page.touchscreen.tap(422, 150); await s.page.waitForTimeout(300);
    await s.shot('c1-phone-fight');
    await s.ctx.close();
  }

  await browser.close(); browser = null;
  if (errors.length) { console.log('errors:\n' + errors.join('\n')); process.exitCode = 1; } else { console.log(`memory: ${OUT}`); }
}
main().catch((e) => { console.error(e); process.exitCode = 1; }).finally(async () => {
  if (browser) await browser.close().catch(() => {});
  if (server) server.close();
});
