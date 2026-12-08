// 싸움의 빛(0329)을 켠 그림과 끈 그림을 **같은 틱**에서 찍는다 — 통과/실패가 아니라 그림을 보는 스크립트다(콘솔 에러만 실패).
//   node tools/test/spark.js dist shots-spark        (개발판 빌드 + `assemble.sh` 뒤)
// 무기마다(`ARMS=Staff,Wand`) 성소 어귀(`ARENA=…` — 실제 스테이지여야 한다: 놀이터의 바닥은 깊이 타깃에 없다)에서 덫 `Trap(Cast)`를 놓고
// RB를 눌러 탄이 나가는 틱에 월드를 세운 뒤, F6으로 몇 틱씩 넘기며 `<무기>-<번호>-on.png` · `-off.png`를 찍는다.
// 다른 연구소 값은 `LAB=render.ao`처럼. 1280×720은 0335부터 2배로 그리는 길(360줄 × 2)이다 — 1배 길은 `ROWS=720`.
const fs = require('fs'); const path = require('path');
const sceneKit = require('./scene');
const DIST = path.resolve(process.argv[2] || 'dist'); const OUT = path.resolve(process.argv[3] || 'shots-spark');
const KEY = process.env.LAB || 'render.fight_light';
const ARENA = process.env.ARENA || 'Entrance';
(async () => {
  fs.mkdirSync(OUT, { recursive: true }); const srv = await sceneKit.serve(DIST, { port: 8157 });
  const b = await sceneKit.launch(); const ctx = await b.newContext({ viewport: { width: 1280, height: 720 } });
  const errors = []; let first = true;
  for (const arm of (process.env.ARMS || 'Staff,Wand').split(',')) {
    const p = await ctx.newPage(); const kit = sceneKit(p, 70);
    await sceneKit.unhurt(p); sceneKit.watch(p, errors);
    await p.goto(srv.url); await kit.until('Title', '타이틀', 60000); await p.waitForTimeout(300); await p.locator('#glcanvas').click({ position: { x: 4, y: 4 } });
    if (first) { first = false; await kit.keyboardOnly(); }
    await kit.dev(`Arm(${arm})`); await kit.dev(ARENA); await kit.until(['Play', 'Sandbox'], ARENA);
    if (process.env.ROWS) await kit.dev(`Lab(render.rows=${+process.env.ROWS})`);
    // 지역 이름 카드가 걷히기를 기다린다.
    await p.waitForTimeout(9000);
    await p.keyboard.press('ArrowUp'); await p.waitForTimeout(700);
    await kit.dev('Trap(Cast)'); await kit.frames(2);
    await p.keyboard.press('KeyU'); await p.waitForTimeout(1500);
    await kit.dev('Trap()');
    const tick = async (n) => { for (let k = 0; k < n; k++) { await p.keyboard.press('F6'); await kit.frames(2); } };
    await tick(6);
    for (let i = 0; i < 4; i++) {
      await kit.dev(`Lab(${KEY}=1)`); await kit.frames(3); await p.screenshot({ path: path.join(OUT, `${arm}-${i}-on.png`) });
      await kit.dev(`Lab(${KEY}=0)`); await kit.frames(3); await p.screenshot({ path: path.join(OUT, `${arm}-${i}-off.png`) });
      await kit.dev(`Lab(${KEY}=1)`);
      await tick(5);
    }
    await kit.dev('Hold(0)');
    await p.close();
  }
  await b.close(); await srv.close();
  if (errors.length) { console.error(errors.join('\n')); process.exit(1); }
  console.log(`spark: ${OUT}`);
})().catch((e) => { console.error(e); process.exit(1); });
