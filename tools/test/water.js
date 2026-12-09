// 물(0301 → 0354): 수면이 움직이는지 · 물가의 굽이(칸의 변을 따르지 않는다)와 젖은 둑 · 깊이 색 · 물속을 걸을 때의 파문과 구르기
// 착지의 물 튀김을 눈으로 본다.
//   cargo build --release --target wasm32-unknown-unknown && sh tools/web/assemble.sh dist && node tools/test/water.js dist shots/water
// 정원의 못과 작업층 배수장의 웅덩이, 쿼터뷰 · 숄더뷰. 콘솔 에러·패닉이 있으면 종료 코드 1.
// 눈으로 볼 것: m0~m3(0.25초 간격)에서 윤기 띠가 옮겨 가는지, 물가의 밝은 띠, 가운데가 더 짙은지, r*에서 발밑의 고리.
const fs = require('fs');
const path = require('path');
const sceneKit = require('./scene');

const DIST = path.resolve(process.argv[2] || 'dist');
const OUT = path.resolve(process.argv[3] || 'shots/water');
const PORT = 8147;
const KNOWN_NOISE = [/ReferenceError: register_plugin is not defined/];

let server = null;
async function main() {
  fs.mkdirSync(OUT, { recursive: true });
  server = await sceneKit.serve(DIST, { port: PORT });
  const browser = await sceneKit.launch();
  const errors = [];
  for (const [tag, start] of [['garden', 'Water { works: false }'], ['works', 'Water { works: true }']]) {
    const page = await browser.newPage({ viewport: { width: 1280, height: 720 } });
    page.on('console', (m) => { if (m.type() === 'error' && !KNOWN_NOISE.some((k) => k.test(m.text()))) errors.push(m.text()); });
    page.on('pageerror', (e) => { if (!KNOWN_NOISE.some((k) => k.test(String(e)))) errors.push(String(e)); });
    const { press, until, dev, keyboardOnly } = sceneKit(page, 80);
    await sceneKit.unhurt(page);
    await sceneKit.still(page);
    await page.goto(`http://localhost:${PORT}/`);
    await until('Title', '타이틀', 60000); await page.waitForTimeout(300);
    await page.locator('#glcanvas').click({ position: { x: 4, y: 4 } });
    await keyboardOnly();
    const shot = (name) => page.screenshot({ path: path.join(OUT, `${tag}-${name}.png`) });
    const hold = async (key, ms) => { await page.keyboard.down(key); await page.waitForTimeout(ms); await page.keyboard.up(key); };
    await dev(start); await until(/^Play$/, start, 60000); await page.waitForTimeout(2500);
    // 쿼터뷰: 선 채로 네 장(0.25초 간격) — 윤기 띠가 옮겨 간다.
    for (let i = 0; i < 4; i++) { await shot(`quarter-m${i}`); await page.waitForTimeout(250); }
    // 물속을 걷는다(화면 오른쪽 아래 = 못의 긴 쪽) → 발밑의 파문, 구르기 → 착지의 물 튀김. 그리고 제자리로.
    await page.keyboard.down('KeyD'); await page.keyboard.down('KeyS');
    await page.waitForTimeout(450); await shot('quarter-r0-walk'); await page.waitForTimeout(250); await shot('quarter-r1-walk');
    await page.keyboard.up('KeyD'); await page.keyboard.up('KeyS'); await page.waitForTimeout(300);
    await press('Space'); await page.waitForTimeout(520); await shot('quarter-r2-roll'); await page.waitForTimeout(200); await shot('quarter-r3-after');
    await page.keyboard.down('KeyA'); await page.keyboard.down('KeyW'); await page.waitForTimeout(700);
    await page.keyboard.up('KeyA'); await page.keyboard.up('KeyW'); await page.waitForTimeout(500);
    // 숄더뷰(가장 가까운 쿼터뷰에서 한 번 더).
    await press('ArrowUp', 3); await page.waitForTimeout(1200);
    for (let i = 0; i < 4; i++) { await shot(`shoulder-m${i}`); await page.waitForTimeout(250); }
    await page.keyboard.down('KeyW'); await page.waitForTimeout(600); await shot('shoulder-r0-walk'); await page.keyboard.up('KeyW');
    await page.close();
  }
  await browser.close();
  server.close();
  console.log(errors.length ? errors.join('\n') : 'ok');
  process.exitCode = errors.length ? 1 : 0;
}
main().catch((e) => { console.error(e); process.exitCode = 1; if (server) server.close(); });
