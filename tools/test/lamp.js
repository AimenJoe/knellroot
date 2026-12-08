// 등잔 진 잔재(0344) 헤드리스 확인 — 개발 시나리오 `Scenario(Lamps)`: 앞의 등잔 진 잔재 · 곁의 잔재 둘 · 뒤의 하나 더.
//   cargo build --release --target wasm32-unknown-unknown && sh tools/web/assemble.sh dist && node tools/test/lamp.js dist shots/lamp
// 1) 서 있는 장면: 등 뒤의 불씨가 그려진다(그림은 사람이 본다 — 여기서는 에러 없이 그려지는지).
// 2) 걸어가 평타를 이어 친다(방랑자는 맞지 않는다) — 쓰러지면 등잔이 깨져 웅덩이가 번지고 탄다. 그 뒤로도 몇 초 더 싸운다.
// 콘솔 에러 · 패닉이 있으면 종료 코드 1.
const fs = require('fs');
const path = require('path');
const sceneKit = require('./scene');

const DIST = path.resolve(process.argv[2] || 'dist');
const OUT = path.resolve(process.argv[3] || 'shots/lamp');
const PORT = 8145;
const KNOWN_NOISE = [/ReferenceError: register_plugin is not defined/];

let server = null;
async function main() {
  fs.mkdirSync(OUT, { recursive: true });
  server = await sceneKit.serve(DIST, { port: PORT });
  const browser = await sceneKit.launch();
  const page = await browser.newPage({ viewport: { width: 1280, height: 720 } });
  const errors = [];
  page.on('console', (m) => { if (m.type() === 'error' && !KNOWN_NOISE.some((k) => k.test(m.text()))) errors.push(m.text()); });
  page.on('pageerror', (e) => { if (!KNOWN_NOISE.some((k) => k.test(String(e)))) errors.push(String(e)); });
  const { until, dev, keyboardOnly } = sceneKit(page, 80);
  await sceneKit.unhurt(page);
  const shot = (name) => page.screenshot({ path: path.join(OUT, name + '.png') });
  await page.goto(`http://localhost:${PORT}/`);
  await until('Title', '타이틀', 60000); await page.waitForTimeout(300);
  await page.locator('#glcanvas').click({ position: { x: 4, y: 4 } });
  await keyboardOnly();
  await dev('Scenario(Lamps)'); await until('Sandbox', '등잔 진 잔재'); await page.waitForTimeout(900);
  await shot('l0-standing');
  // 앞(화면 위)으로 걸으며 평타(J)를 이어 친다 — 등잔 진 잔재가 쓰러지면 웅덩이가 번지고, 뒤따르던 잔재가 그 위에서 탄다.
  // 오래 걷지 않는다 — 웅덩이가 화면에 남아 있게 첫 싸움 자리에서 멈춘다.
  await page.keyboard.down('KeyW');
  for (let i = 0; i < 40; i++) {
    if (i === 5) await page.keyboard.up('KeyW');
    await page.keyboard.press('KeyJ'); await page.waitForTimeout(220);
    if (i % 5 === 4) await shot('l-' + String(i).padStart(2, '0'));
    if (i === 8) await shot('l1-fight');
    if (i === 20) await shot('l2-fight');
  }
  await page.keyboard.up('KeyW');
  await shot('l3-after');
  await browser.close();
  if (errors.length) { console.log('errors:\n' + errors.join('\n')); process.exitCode = 1; } else { console.log('lamp ok'); }
}
main().catch((e) => { console.error(e); process.exitCode = 1; }).finally(() => server && server.close());
