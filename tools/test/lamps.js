// 화로 곁의 등불(0402): 놓기 · 잔불이 줄기 · 다 찬 화로의 빛 바꾸기 · 모자랄 때 버튼이 점프로 남는 것을 눈으로 본다.
//   node tools/test/lamps.js dist shots/lamps
// 지역 7의 첫 화로(개발 줄 `Lamps` — 잔불 280 = 일곱 개). 자리는 화로에서 (±1.9, -1.9) · (1.7, 2.1) — `stage::lamps::spots`.
// 콘솔 에러·패닉이 있으면 종료 코드 1. 눈으로 볼 것: 0 = 꺼진 받침 하나, 1~3 = 등불이 하나씩, 4 = 첫 등불의 빛이 바뀐다,
// 7 = 잔불 0 — 버튼 이름 없이 값만.
const fs = require('fs');
const path = require('path');
const sceneKit = require('./scene');

const DIST = path.resolve(process.argv[2] || 'dist');
const OUT = path.resolve(process.argv[3] || 'shots/lamps');
// `sceneKit.still`은 걸지 않는다 — 자던 필드 보스까지 깨워 화로 곁의 방랑자가 맞는다.
const [W, H] = [+(process.argv[4] || 1280), +(process.argv[5] || 720)];
const HEARTH = [-13, 57];
const SPOTS = [[1.9, -1.9], [-1.9, -1.9], [1.7, 2.1]];

(async () => {
  fs.mkdirSync(OUT, { recursive: true });
  const server = await sceneKit.serve(DIST);
  const browser = await sceneKit.launch();
  const page = await browser.newPage({ viewport: { width: W, height: H } });
  const errors = [];
  sceneKit.watch(page, errors);
  const kit = sceneKit(page, 80);
  await sceneKit.unhurt(page);
  await page.goto(server.url);
  await kit.until('Title', '타이틀', 90000);
  await page.locator('#glcanvas').click({ position: { x: 4, y: 4 } });
  await kit.dev('Lamps');
  await kit.until(/^Play$/, '등불 줄', 60000);
  await page.waitForTimeout(3500);
  const shot = (name) => page.screenshot({ path: path.join(OUT, `${name}.png`) });
  const stand = async (n, view = 'q') => {
    const [dx, dz] = SPOTS[n % 3];
    await kit.dev(`At ${HEARTH[0] + dx} ${HEARTH[1] + dz + 0.7} 180 ${view}`);
    await page.waitForTimeout(1500);
  };
  await shot('0-before');
  for (let n = 0; n < 7; n++) {
    await stand(n);
    await shot(`${n + 1}-stand`);
    await kit.press('KeyF');
    await page.waitForTimeout(250);
    if (n < 4) await shot(`${n + 1}-lit`);
    await page.waitForTimeout(900);
  }
  await stand(7);
  await shot('8-poor');
  await stand(2, 'f');
  await shot('9-shoulder');
  console.log(errors.length ? errors.join('\n') : 'ok');
  process.exitCode = errors.length ? 1 : 0;
  await browser.close();
  server.close();
})().catch((e) => { console.error(e); process.exit(1); });
