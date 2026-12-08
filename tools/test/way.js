// 깬 지역 건너뛰기(0342) 헤드리스 확인 — 개발 줄 `WayDown`: 첫 지역의 아래 길이 열린 채 그 곁에 서고, 둘째 · 셋째 문지기는 이긴 적
// 있는 기록인 셈이다. 깃발 128의 `window.knellCam`이 지금 지역(`stage`)과 건너뛴 지역의 비트(`skipped`)를 틱마다 적는다.
//   cargo build --release --target wasm32-unknown-unknown && sh tools/web/assemble.sh dist && node tools/test/way.js dist shots/way
// 1) 길을 밟으면 내려갈 곳을 묻는다(`Way`) — 닫으면 내려가지 않고, 표지 위에 서 있어도 다시 뜨지 않는다.
// 2) 한 번 벗어났다 다시 밟아 둘째 줄(정원)을 고르면 마을을 건너뛰어 셋째 지역에 선다(stage 2 · skipped 2).
// 3) 정원의 오르는 길은 마을을 비켜 성소로 간다(stage 0), 성소의 아래 길은 묻지 않고 다시 정원으로 간다.
// 콘솔 에러 · 패닉이 있으면 종료 코드 1. 다른 헤드리스 스크립트와 겹쳐 돌리지 않는다.
const fs = require('fs');
const path = require('path');
const sceneKit = require('./scene');

const DIST = path.resolve(process.argv[2] || 'dist');
const OUT = path.resolve(process.argv[3] || 'shots/way');
const PORT = 8144;
const KNOWN_NOISE = [/ReferenceError: register_plugin is not defined/];

let server = null;
let browser = null;
async function main() {
  fs.mkdirSync(OUT, { recursive: true });
  server = await sceneKit.serve(DIST, { port: PORT });
  browser = await sceneKit.launch();
  const page = await browser.newPage({ viewport: { width: 1280, height: 720 } });
  const errors = [];
  page.on('console', (m) => { if (m.type() === 'error' && !KNOWN_NOISE.some((k) => k.test(m.text()))) errors.push(m.text()); });
  page.on('pageerror', (e) => { if (!KNOWN_NOISE.some((k) => k.test(String(e)))) errors.push(String(e)); });
  const { scene, until, press, dev, keyboardOnly } = sceneKit(page, 80);
  await sceneKit.unhurt(page);
  await page.addInitScript(() => { window.knellTestFlags = (window.knellTestFlags | 0) | 128; });
  const shot = (name) => page.screenshot({ path: path.join(OUT, name + '.png') });
  const cam = () => page.evaluate(() => window.knellCam || null);
  const fail = (what) => { throw new Error(what); };
  // 땅 위의 한 점으로 걷는다(쿼터뷰는 돌아 있을 수 있다 — `knellCam.fwd` = 화면 위쪽의 월드 각도로 여덟 방향 가운데 가장 가까운
  // 키를 고른다). `stop(c, scene)`이 참이면 멈춘다. `enter`면 걷는 동안 확인을 눌러 뿌리 굴을 건너뛴다(0174 — 확인은 싸움 화면에서
  // 아무 일도 하지 않는다).
  const KEYS = ['KeyW', 'KeyD', 'KeyS', 'KeyA'];
  const steer = async (target, stop, what, { enter = false, ms = 40000 } = {}) => {
    const held = new Set();
    const hold = async (want) => {
      for (const k of KEYS) {
        if (want.includes(k) && !held.has(k)) { await page.keyboard.down(k); held.add(k); }
        if (!want.includes(k) && held.has(k)) { await page.keyboard.up(k); held.delete(k); }
      }
    };
    const t0 = Date.now();
    try {
      for (let n = 0; ; n++) {
        const c = await cam(); const sc = await scene();
        if (c && await stop(c, sc)) return c;
        if (Date.now() - t0 > ms) fail(`${what}: 오지 않았다 — 지금 ${JSON.stringify(c)} · 장면 "${sc}"`);
        if (c) {
          const [tx, tz] = target(c);
          const dx = tx - c.x, dz = tz - c.z, len = Math.hypot(dx, dz);
          if (len < 0.15) { await hold([]); } else {
            const a = c.fwd * Math.PI / 180; const f = [Math.sin(a), Math.cos(a)]; const r = [-f[1], f[0]];
            const u = dx / len * f[0] + dz / len * f[1], v = dx / len * r[0] + dz / len * r[1];
            const want = [];
            if (u > 0.38) want.push('KeyW'); if (u < -0.38) want.push('KeyS');
            if (v > 0.38) want.push('KeyD'); if (v < -0.38) want.push('KeyA');
            await hold(want);
          }
        }
        if (enter && n % 3 === 0) await page.keyboard.press('Enter');
        await page.waitForTimeout(90);
      }
    } finally { await hold([]); }
  };
  const far = (c, m) => Math.hypot(c.x - m[0], c.z - m[1]);
  await page.goto(`http://localhost:${PORT}/`);
  await until('Title', '타이틀', 60000); await page.waitForTimeout(300);
  await page.locator('#glcanvas').click({ position: { x: 4, y: 4 } });
  await keyboardOnly();
  await dev('WayDown'); await until('Play', '내려가는 길 곁'); await page.waitForTimeout(900);
  let c = await cam();
  if (!c || c.stage !== 0 || c.skipped !== 0) fail(`처음: ${JSON.stringify(c)}`);
  await shot('w0-beside');
  // 내려가는 길의 표지: 아래에서 올라와 닿은 자리의 북쪽 2.2 m(`StageRun::arrive_from_below`).
  const down0 = [c.x, c.z - 2.2];
  // 표지에서 한 번 벗어났다(2.6 m 밖 — `PASSAGE_ARM`) 다시 밟는다. `stop`이 참이 될 때까지.
  const stepOn = async (mark, stop, what, opt) => {
    await steer(() => [mark[0], mark[1] + 4.0], (cc) => far(cc, mark) > 3.2, `${what}: 벗어나기`);
    return steer(() => mark, stop, what, opt);
  };

  // 1) 밟는다 → 묻는다. 닫으면 그대로.
  await stepOn(down0, (_, sc) => sc.startsWith('Way'), '1 길을 밟으면 묻는다');
  await page.waitForTimeout(300); await shot('w1-ask');
  await press('Escape'); await until('Play', '1 닫기');
  // 표지 위에 선 채로 다시 뜨지 않는다.
  await steer(() => down0, (cc) => far(cc, down0) < 0.3, '1 표지 한가운데로', { ms: 6000 }).catch(() => {});
  await page.waitForTimeout(600);
  if (!(await scene()).startsWith('Play')) fail(`1 닫은 뒤 표지 위에서 다시 떴다: "${await scene()}"`);
  c = await cam();
  if (c.stage !== 0 || c.skipped !== 0) fail(`1 닫았는데 바뀌었다: ${JSON.stringify(c)}`);

  // 2) 벗어났다 다시 밟고 둘째 줄(정원)을 고른다 → 마을을 건너뛴다.
  await stepOn(down0, (_, sc) => sc.startsWith('Way'), '2 다시 밟으면 다시 묻는다');
  await page.waitForTimeout(200);
  await press('ArrowDown'); await page.waitForTimeout(200); await shot('w2-deeper');
  await press('Enter'); await until('Play', '2 고름');
  // 뿌리 굴(확인으로 건너뛴다) → 정원.
  c = await steer((cc) => [cc.x, cc.z], (cc) => cc.stage === 2, '2 정원에 선다', { enter: true });
  if (c.skipped !== 2) fail(`2 건너뛴 지역: ${JSON.stringify(c)}`);
  await page.waitForTimeout(2500); await shot('w3-garden');

  // 3) 정원의 오르는 길(시작 자리의 남쪽 두 칸 = 4 m) → 마을을 비켜 성소로.
  c = await cam();
  const up2 = [c.x, c.z + 4.0];
  const noAsk = (want) => (cc, sc) => { if (sc.startsWith('Way')) fail('3 묻지 않아야 할 자리에서 물었다'); return cc.stage === want; };
  c = await steer(() => up2, noAsk(0), '3 오르는 길은 성소로', { enter: true });
  if (c.skipped !== 2) fail(`3 오른 뒤 건너뛴 지역: ${JSON.stringify(c)}`);
  await page.waitForTimeout(2500); await shot('w4-sanctuary');
  // 성소의 아래 길: 묻지 않고 정원으로.
  c = await cam();
  const down1 = [c.x, c.z - 2.2];
  c = await stepOn(down1, noAsk(2), '3 아래 길은 묻지 않고 정원으로', { enter: true });
  if (!(await scene()).startsWith('Play')) fail(`3 건너뛴 뒤에 또 물었다: "${await scene()}"`);

  await browser.close();
  if (errors.length) { console.log('errors:\n' + errors.join('\n')); process.exitCode = 1; } else { console.log('way ok'); }
}
// 실패해도 브라우저 · 서버를 닫는다(안 닫으면 노드가 끝나지 않아 뒤의 스크립트가 못 돈다).
main().catch((e) => { console.error(e); process.exitCode = 1; })
  .finally(async () => { if (browser) await browser.close().catch(() => {}); if (server) server.close(); });
