// 빛나는 것의 빛(0320)을 켠 그림과 끈 그림을 나란히 찍는다 — 통과/실패가 아니라 그림을 보는 스크립트다(콘솔 에러만 실패).
//   cargo build --release --target wasm32-unknown-unknown && sh tools/web/assemble.sh dist && node tools/test/glow.js dist shots-glow [장면,…]
// 장면: 성소 어귀 · 지역 셋(뿌리 굴을 다 내려간 뒤) · 결투(마법) · 떼. 장면마다 한 프레임 = 한 틱(F6)으로 늦춘 뒤 월드를 세우고(덫 0330 `Hold(1)`)
// `<이름>-on.png` → 개발 명령 `Lab(render.glow_light=0)` → `<이름>-off.png` → 다시 켜고 푼다. 두 그림은 같은 틱이다.
// 세기를 바꿔 보려면 `GLOW=1.5 node tools/test/glow.js …`.
const fs = require('fs'); const path = require('path');
const sceneKit = require('./scene');
const DIST = path.resolve(process.argv[2] || 'dist'); const OUT = path.resolve(process.argv[3] || 'shots-glow');
const K = process.env.GLOW || '1';
// 다른 연구소 값을 같은 길로 켜고 끈다: `LAB=render.fire_shadow GLOW=0.7 node tools/test/glow.js …`(불빛 그림자 0321).
const KEY = process.env.LAB || 'render.glow_light';
(async () => {
  fs.mkdirSync(OUT, { recursive: true }); const srv = await sceneKit.serve(DIST, { port: 8147 });
  const b = await sceneKit.launch(); const ctx = await b.newContext({ viewport: { width: 1280, height: 720 } });
  const errors = []; let first = true;
  const fresh = async () => {
    const p = await ctx.newPage(); const kit = sceneKit(p, 70); p.kit = kit;
    await sceneKit.unhurt(p); sceneKit.watch(p, errors);
    await p.goto(srv.url); await kit.until('Title', '타이틀', 60000); await p.waitForTimeout(300); await p.locator('#glcanvas').click({ position: { x: 4, y: 4 } });
    if (first) { first = false; await kit.keyboardOnly(); }
    return p;
  };
  const pair = async (p, name) => {
    // 덫(0330)으로 월드를 세운다 — 두 그림은 같은 틱이다(차는 그 값이 바꾼 화소뿐).
    await p.kit.dev('Hold(1)');
    await p.kit.dev(`Lab(${KEY}=${K})`); await p.waitForTimeout(250);
    await p.screenshot({ path: path.join(OUT, `${name}-on.png`) });
    await p.kit.dev(`Lab(${KEY}=0)`); await p.waitForTimeout(250);
    await p.screenshot({ path: path.join(OUT, `${name}-off.png`) });
    await p.kit.dev(`Lab(${KEY}=${K})`);
    await p.kit.dev('Hold(0)');
  };
  const only = process.argv[4] ? process.argv[4].split(',') : null;
  const want = (n) => !only || only.includes(n);
  // 서 있는 장면: 열고 → 잠깐 기다려(불티가 오른다) → 멈추고 찍는다.
  for (const [name, cmd, wait] of [['entrance', 'Entrance', 2500], ['village', 'Village', 9000], ['garden', 'Garden', 9000], ['works', 'Works', 9000], ['water', 'Water { works: false }', 4000], ['drain', 'Water { works: true }', 4000]]) {
    if (!want(name)) continue;
    const p = await fresh(); await p.kit.dev(cmd); await p.kit.until(['Play', 'Sandbox'], cmd); await p.waitForTimeout(wait);
    await p.keyboard.press('F6'); await p.waitForTimeout(300);
    await pair(p, name); await p.close();
  }
  if (want('duel')) {
    // 결투: 락온 → 틱마다 → 마법을 쏘고 날아가는 탄 · 맞는 순간.
    const p = await fresh(); await p.kit.dev('Scenario(Duel)'); await p.kit.until(['Play', 'Sandbox'], 'Duel'); await p.waitForTimeout(900);
    await p.keyboard.press('KeyL'); await p.waitForTimeout(600); await p.keyboard.press('F6'); await p.waitForTimeout(300);
    await p.keyboard.press('KeyU');
    for (let i = 0; i < 4; i++) { for (let k = 0; k < 4; k++) await p.kit.frames(2); await pair(p, `duel-cast${i}`); }
    await p.keyboard.press('KeyJ'); for (let k = 0; k < 5; k++) await p.kit.frames(2); await pair(p, 'duel-hit');
    await p.close();
  }
  if (want('horde')) {
    const p = await fresh(); await p.kit.dev('Scenario(Horde)'); await p.kit.until(['Play', 'Sandbox'], 'Horde'); await p.waitForTimeout(1500);
    await p.keyboard.press('F6'); await p.waitForTimeout(300);
    await p.keyboard.press('KeyJ'); for (let k = 0; k < 4; k++) await p.kit.frames(2); await pair(p, 'horde-hit');
    await p.close();
  }
  await b.close(); await srv.close();
  if (errors.length) { console.error(errors.join('\n')); process.exit(1); }
  console.log('glow: 찍음 → ' + OUT);
})().catch((e) => { console.error(e); process.exit(1); });
