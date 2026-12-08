// 엘리트 성질 둘(0341) 헤드리스 확인 — 개발 시나리오 `Scenario(Kin)`: 앞의 갈라지는 꼬투리 · 오른쪽의 부르는 되풀이꾼 · 멀리 선 잔재 셋.
//   cargo build --release --target wasm32-unknown-unknown && sh tools/web/assemble.sh dist && node tools/test/kin.js dist shots/kin
// 1) 서 있는 장면: 발밑 표지 둘 · 머리 위 종이 그려진다(그림은 사람이 본다 — 여기서는 에러 없이 그려지는지).
// 2) 꼬투리에게 걸어가 평타를 이어 친다(방랑자는 맞지 않는다) — 쓰러지면 작은 둘이 나온다. 그 뒤로도 몇 초 더 싸운다.
// 콘솔 에러 · 패닉이 있으면 종료 코드 1.
const fs = require('fs');
const path = require('path');
const sceneKit = require('./scene');

const DIST = path.resolve(process.argv[2] || 'dist');
const OUT = path.resolve(process.argv[3] || 'shots/kin');
const PORT = 8143;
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
  await dev('Scenario(Kin)'); await until('Sandbox', '갈라지는 것 + 부르는 것'); await page.waitForTimeout(900);
  await shot('k0-standing');
  // 앞(화면 위)으로 걸으며 평타(J)를 이어 친다 — 꼬투리는 물러나며 심는다, 되풀이꾼이 다가와 맞으면 종을 흔든다.
  await page.keyboard.down('KeyW');
  for (let i = 0; i < 40; i++) {
    await page.keyboard.press('KeyJ'); await page.waitForTimeout(220);
    if (i === 8) await shot('k1-fight');
    if (i === 20) await shot('k2-fight');
  }
  await page.keyboard.up('KeyW');
  await shot('k3-after');
  await browser.close();
  if (errors.length) { console.log('errors:\n' + errors.join('\n')); process.exitCode = 1; } else { console.log('kin ok'); }
}
main().catch((e) => { console.error(e); process.exitCode = 1; }).finally(() => server && server.close());
