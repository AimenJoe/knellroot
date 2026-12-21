// 필수 웹 연기 시험: 새 판, 키보드 이동·멈춤, 보스 락온을 실제 WASM에서 확인한다.
// 전체 스크린숏 갤러리는 수동으로: node tools/test/shot.js dist shots
const fs = require('fs');
const path = require('path');
const sceneKit = require('./scene');

const DIST = path.resolve(process.argv[2] || 'dist');
const OUT = path.resolve(process.argv[3] || 'shots');
const PORT = 8131;
const KNOWN_NOISE = /ReferenceError: register_plugin is not defined/;

async function main() {
  fs.mkdirSync(OUT, { recursive: true });
  const server = await sceneKit.serve(DIST, { port: PORT });
  let browser;
  let page;
  const errors = [];
  const recordError = (message) => {
    if (!KNOWN_NOISE.test(message)) errors.push(message);
  };
  try {
    browser = await sceneKit.launch();
    page = await browser.newPage({ viewport: { width: 1280, height: 720 } });
    page.on('console', (message) => {
      if (message.type() === 'error') recordError(message.text());
    });
    page.on('pageerror', (error) => recordError(String(error)));
    const { press, until, dev, keyboardOnly, frames } = sceneKit(page, 80);
    await sceneKit.cheap(page);
    await sceneKit.unhurt(page);
    await sceneKit.still(page);
    await page.addInitScript(() => { window.knellTestFlags = (window.knellTestFlags | 0) | 128; });

    async function openTitle() {
      await page.goto(`http://localhost:${PORT}/`);
      await until('Title', '타이틀', 60000);
      await page.locator('#glcanvas').click({ position: { x: 4, y: 4 } });
    }

    await openTitle();
    await keyboardOnly();
    await press('ArrowUp');
    await press('Enter');
    await until('Slots { load: false', '시작하기 → 슬롯 창');
    await press('Enter');
    await until('Play', '빈 슬롯 → 새 판');

    await openTitle();
    await dev('Gate');
    await until('Play', '개발 시나리오 → 문 앞');
    await press('Escape');
    await until('Equip { host: Pause', '멈춤 → 장비');
    await press('Escape');
    await until('Play', '멈춤 닫기 → 문 앞');
    await dev('Scenario(Boss)');
    await until('Sandbox', '개발 시나리오 → 보스 아레나');
    await frames(2); // 이전 스테이지의 카메라 값 대신 아레나의 틱을 읽는다.
    await page.waitForFunction(() => Number.isFinite(window.knellCam?.x), null, { timeout: 20000 });
    const origin = await page.evaluate(() => ({ x: window.knellCam.x, z: window.knellCam.z }));
    await page.keyboard.down('KeyW');
    try {
      await page.waitForFunction(
        ({ x, z }) => Math.hypot(window.knellCam?.x - x, window.knellCam?.z - z) > 0.5,
        origin, { timeout: 20000 },
      );
    } finally {
      await page.keyboard.up('KeyW');
    }

    await press('KeyL');
    await page.waitForFunction(() => window.knellCam?.mode === 'Lock' && window.knellCam.lock >= 0,
      null, { timeout: 20000 });
    await page.screenshot({ path: path.join(OUT, 'play-boss-lock.png') });
    if (errors.length) throw new Error(errors.join('\n'));
    console.log('새 판 · 키보드 이동 · 보스 락온 · 멈춤 통과');
  } catch (error) {
    if (page) await page.screenshot({ path: path.join(OUT, 'play-failure.png'), timeout: 10000 }).catch(() => {});
    throw error;
  } finally {
    await browser?.close();
    server.close();
  }
}

main().catch((error) => { console.error(error); process.exitCode = 1; });
