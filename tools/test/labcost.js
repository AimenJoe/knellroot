// 연구소 값의 값(0333): 같은 장면 · 같은 페이지에서 값을 켠 때와 끈 때의 프레임을 **번갈아** 잰다 — 통과/실패가 아니라 표를 보는 스크립트다.
//   node tools/test/labcost.js dist [out]                       (개발판 빌드 + `assemble.sh` 뒤)
//   SC=Works,Garden KEYS=render.grain,render.ao node tools/test/labcost.js dist out
// 장면마다: 묶음 전체(`KEYS` — 기본은 화면의 결 · 빛 · 그림자 묶음 `ALL`)를 켬 → 끔 → 켬 → 끔으로 재고(`all`), 그 다음 하나씩만 끄고 잰다
// (`-<값>` — 나머지는 켠 채: 그 값 하나가 덜어 주는 몫). `ONE=0`이면 하나씩은 건너뛴다. `ROWS=360`이면 줄 수 360 × 배율 2 = 2배로 그리는 길
// (1280×720은 기본 줄 수 540에서 배율 1 — 1배 길 · 720줄이다. 1080p 화면이 타는 길은 2배 길).
// 읽는 것은 `window.knellPerf`(src/meter.rs — 60프레임 평균)의 `frame`(프레임 사이 ms) · `world`(월드 그리기의 우리 코드 ms) · `verts`.
// 헤드리스 Chromium은 소프트웨어 GL이고 vsync가 없다 — `frame`은 거의 화소 채우기의 값이고 기기의 숫자가 아니다. 같은 기계 · 같은 빌드끼리의
// **비**만 본다(같은 장면도 ±10% 흔들린다 — 그래서 번갈아 두 번). 다른 헤드리스 스크립트와 겹쳐 돌리지 않는다.
const fs = require('fs'); const path = require('path');
const sceneKit = require('./scene');
const DIST = path.resolve(process.argv[2] || 'dist'); const OUT = path.resolve(process.argv[3] || 'shots-labcost');
const ALL = ['render.glow_light', 'render.fire_shadow', 'render.water_light', 'render.wind_hex', 'render.grain', 'render.cracks', 'render.ao',
  'render.fight_light', 'render.shadow_box', 'render.shadow_soft', 'render.shock_bend', 'render.heat_haze'];
const KEYS = (process.env.KEYS || ALL.join(',')).split(',');
const SCENES = (process.env.SC || 'Entrance,Garden,Works').split(',');
(async () => {
  fs.mkdirSync(OUT, { recursive: true }); const srv = await sceneKit.serve(DIST, { port: 8163 });
  const b = await sceneKit.launch(); const ctx = await b.newContext({ viewport: { width: 1280, height: 720 } });
  // 한 창(60프레임)을 버리고 다음 창을 읽는다 — 값을 바꾼 직후의 창에는 앞의 값이 섞여 있다.
  const read = async (p) => {
    for (let k = 0; k < 2; k++) { await p.evaluate(() => { window.knellPerf = null; }); await p.waitForFunction(() => window.knellPerf, null, { timeout: 180000, polling: 100 }); }
    return p.evaluate(() => window.knellPerf);
  };
  const rows = [];
  for (const sc of SCENES) {
    const p = await ctx.newPage(); const kit = sceneKit(p, 70); await sceneKit.unhurt(p);
    await p.goto(srv.url); await kit.until('Title', '타이틀', 60000); await p.waitForTimeout(300); await p.locator('#glcanvas').click({ position: { x: 4, y: 4 } });
    await kit.dev(sc); await kit.until(['Play', 'Sandbox'], sc); await p.waitForTimeout(8000);
    if (process.env.ROWS) await kit.dev(`Lab(render.rows=${+process.env.ROWS})`);
    const set = async (keys, v) => { for (const k of keys) await kit.dev(`Lab(${k}=${v})`); await kit.frames(3); };
    const one = async (name) => { const m = await read(p); rows.push({ scene: sc, what: name, frame: m.frame, world: m.world, verts: m.verts }); console.log(sc, name, m.frame.toFixed(1), m.world.toFixed(2), m.verts); return m.frame; };
    const on = [], off = [];
    for (let r = 0; r < 2; r++) { await set(KEYS, 1); on.push(await one('on')); await set(KEYS, 0); off.push(await one('off')); }
    await set(KEYS, 1);
    const avg = (a) => a.reduce((x, y) => x + y, 0) / a.length;
    console.log(`${sc}: 켬 ${avg(on).toFixed(0)}ms · 끔 ${avg(off).toFixed(0)}ms · 켬/끔 ${(avg(on) / avg(off)).toFixed(2)}`);
    if (process.env.ONE !== '0') {
      for (const k of KEYS) { await set([k], 0); const f = await one(`-${k}`); await set([k], 1); console.log(`${sc}: ${k} 하나를 끄면 ${(100 * (1 - f / avg(on))).toFixed(0)}% 준다`); }
    }
    await p.close();
  }
  fs.writeFileSync(path.join(OUT, 'labcost.json'), JSON.stringify(rows, null, 1));
  await b.close(); await srv.close();
  console.log(`labcost: ${path.join(OUT, 'labcost.json')}`);
})().catch((e) => { console.error(e); process.exit(1); });
