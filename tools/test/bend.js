// 화면을 미는 것(0332)을 켠 그림과 끈 그림을 **같은 틱**에서 찍는다 — 통과/실패가 아니라 그림을 보는 스크립트다(콘솔 에러만 실패).
//   node tools/test/bend.js dist shots-bend        (개발판 빌드 + `assemble.sh` 뒤)
//   ROWS=720 node tools/test/bend.js dist shots-bend-1x   (1배 길 — 720줄을 고르면 이 화면은 배율 1: 화면의 화소 그대로, 2배 그리기 없음)
// 성소 어귀에서 둘: 아지랑이(`heat-<n>-on.png` · `-off.png` — 월드를 세우고 `render.heat_haze`를 켜고 끈다, 화톳불 위 기둥만 달라야 한다),
// 충격파(`shock-<n>-…` — 망치의 RB "내려 꽂히는 빛"에 덫 `Trap(Smite)`를 놓고, 꽂힌 틱부터 두 틱씩 넘기며 `render.shock_bend`를 켜고 끈다:
// 퍼지는 고리의 띠만 달라야 한다). 두 그림의 차이는 `python3 tools/test/imgdiff.py a.png b.png diff.png`.
const fs = require('fs'); const path = require('path');
const sceneKit = require('./scene');
const DIST = path.resolve(process.argv[2] || 'dist'); const OUT = path.resolve(process.argv[3] || 'shots-bend');
(async () => {
  fs.mkdirSync(OUT, { recursive: true }); const srv = await sceneKit.serve(DIST, { port: 8161 });
  const b = await sceneKit.launch(); const ctx = await b.newContext({ viewport: { width: 1280, height: 720 } });
  const errors = [];
  const p = await ctx.newPage(); const kit = sceneKit(p, 70);
  await sceneKit.unhurt(p); sceneKit.watch(p, errors);
  let held = false; p.on('console', (m) => { if (/덫 Smite/.test(m.text())) held = true; });
  await p.goto(srv.url); await kit.until('Title', '타이틀', 60000); await p.waitForTimeout(300); await p.locator('#glcanvas').click({ position: { x: 4, y: 4 } });
  await kit.keyboardOnly();
  await kit.dev('Arm(Hammer)'); await kit.dev('Entrance'); await kit.until(['Play'], 'Entrance');
  // 1280×720 화면은 0335부터 **2배로 그리는 길**이다(360줄 × 배율 2 — 1080p 화면과 같은 길, 깊이 패스 = 줄이는 패스). 1배 길(배율 1 — 깊이 패스 = 외곽선 패스)은 `ROWS=720`.
  if (process.env.ROWS) await kit.dev(`Lab(render.rows=${+process.env.ROWS})`);
  // 지역 이름 카드가 걷히기를 기다린다.
  await p.waitForTimeout(16000);
  const pair = async (key, name) => {
    for (const [v, tag] of [[1, 'on'], [0, 'off']]) { await kit.dev(`Lab(${key}=${v})`); await kit.frames(3); await p.screenshot({ path: path.join(OUT, `${name}-${tag}.png`) }); }
    await kit.dev(`Lab(${key}=1)`);
  };
  // 세운 월드의 F6 = 꼭 한 틱. 누름과 뗌이 한 프레임에 들면 못 듣는다 — 프레임을 사이에 둔다.
  const tick = async (n) => { for (let k = 0; k < n; k++) { await p.keyboard.down('F6'); await kit.frames(2); await p.keyboard.up('F6'); await kit.frames(2); } };
  await kit.dev('Hold(1)'); await kit.frames(3);
  for (let i = 0; i < 3; i++) { await pair('render.heat_haze', `heat-${i}`); await tick(4); }
  await kit.dev('Hold(0)');
  await kit.dev('Trap(Smite)'); await kit.frames(2); await p.keyboard.press('KeyU');
  for (let k = 0; k < 400 && !held; k++) await p.waitForTimeout(100);
  await kit.dev('Trap()');
  if (!held) errors.push('bend: 빛이 꽂히지 않았다(덫 Smite가 서지 않았다)');
  for (let i = 0; held && i < 6; i++) { await tick(2); await pair('render.shock_bend', `shock-${i}`); }
  await kit.dev('Hold(0)');
  await b.close(); await srv.close();
  if (errors.length) { console.error(errors.join('\n')); process.exit(1); }
  console.log(`bend: ${OUT}`);
})().catch((e) => { console.error(e); process.exit(1); });
