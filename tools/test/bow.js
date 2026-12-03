// 든 무기가 어떻게 보이나(0302 — 활): 판에서(쿼터뷰 네 쪽의 서기 · 달리기, 당기기 · 놓기, 한 단계 가까운 쿼터뷰, 숄더뷰) ·
// 멈춤의 장비 탭(인형 + 칸의 그림) · 가방(무기 열의 그림 — 앞뒤로 견주는 한 장) · 기록의 무기 묶음 · 터치 버튼을 찍는다.
// 그림을 보는 스크립트다 — 통과/실패는 콘솔 에러뿐. 무기는 ARM=<개발 명령의 무기 이름>(기본 Bow)로 바꾼다(판 · 터치만).
//   cargo build --release --target wasm32-unknown-unknown && sh tools/web/assemble.sh dist && node tools/test/bow.js dist shots [play,menu,touch]
const fs = require('fs');
const path = require('path');
const sceneKit = require('./scene');
const DIST = path.resolve(process.argv[2] || 'dist');
const OUT = path.resolve(process.argv[3] || 'shots');
const only = process.argv[4] ? process.argv[4].split(',') : null;
const want = (n) => !only || only.includes(n);
const ARM = process.env.ARM || 'Bow';
const KEY = 'knell.save.0';
const SEED = 'v=1\nembers=900\nclears=1\nrun.rest=0\nrun.gate=1\nweapons=sword,hammer,staff,crossbow,bow,spear,daggers,greatsword,scythe,wand\nweapon=bow\nmigrated.v04=1\n'
  + 'item.0=w.bow|p||0\nitem.1=w.crossbow|p||0\nitem.2=w.sword|p||0\nitem.3=w.staff|p||0\nitem.4=w.spear|p||0\nitem.5=w.daggers|p||0\nitem.6=w.greatsword|p||0\nitem.7=w.scythe|p||0\nitem.8=w.wand|p||0\nitem.9=w.hammer|p||0\nitem.next=10\ngear.main=0\n';
(async () => {
  fs.mkdirSync(OUT, { recursive: true });
  const srv = await sceneKit.serve(DIST, { port: 8177 });
  const browser = await sceneKit.launch();
  const errors = [];
  const hold = async (p, k, ms) => { await p.keyboard.down(k); await p.waitForTimeout(ms); await p.keyboard.up(k); };
  if (want('play')) {
    const ctx = await browser.newContext({ viewport: { width: 1280, height: 720 }, deviceScaleFactor: 2 });
    const p = await ctx.newPage();
    const kit = sceneKit(p, 70);
    await sceneKit.unhurt(p); await sceneKit.still(p);
    sceneKit.watch(p, errors);
    await p.goto(srv.url); await kit.until('Title', '타이틀', 90000); await p.waitForTimeout(300); await p.locator('#glcanvas').click({ position: { x: 4, y: 4 } });
    await kit.keyboardOnly();
    await kit.dev(`Arm(${ARM})`); await kit.dev('Scenario(Line)'); await kit.until(['Play', 'Sandbox'], '판');
    await p.waitForTimeout(1500);
    const clip = { x: 490, y: 210, width: 300, height: 300 };
    const shot = (n, c = clip) => p.screenshot({ path: path.join(OUT, `${n}.png`), clip: c });
    await p.screenshot({ path: path.join(OUT, 'q-full.png') });
    await hold(p, 'KeyS', 700); await p.waitForTimeout(700);
    for (const [k, n] of [['KeyS', 'front'], ['KeyA', 'left'], ['KeyW', 'back'], ['KeyD', 'right']]) {
      await p.keyboard.down(k); await p.waitForTimeout(450); await shot(`q-run-${n}`); await p.keyboard.up(k);
      await p.waitForTimeout(900); await shot(`q-idle-${n}`);
    }
    await p.screenshot({ path: path.join(OUT, 'q-full-idle.png') });
    // 겨누기: 줄에서 물러나 줄 쪽(위)을 보고, 두 단계 가까운 쿼터뷰에서
    await hold(p, 'KeyS', 900); await hold(p, 'KeyW', 150); await p.waitForTimeout(500);
    await p.keyboard.press('ArrowUp'); await p.waitForTimeout(900);
    await shot('q2-idle-back0');
    for (const [k, n] of [['KeyA', 'left'], ['KeyS', 'front'], ['KeyD', 'right'], ['KeyW', 'back']]) {
      await p.keyboard.down(k); await p.waitForTimeout(450); await shot(`q2-run-${n}`); await p.keyboard.up(k);
      await p.waitForTimeout(900); await shot(`q2-idle-${n}`);
    }
    await p.keyboard.down('KeyU'); await p.waitForTimeout(900); await shot('q-draw'); await p.keyboard.up('KeyU');
    await shot('q-loose0'); await p.waitForTimeout(120); await shot('q-loose1'); await p.waitForTimeout(700); await shot('q-after');
    await hold(p, 'KeyD', 150); await p.waitForTimeout(400);
    await p.keyboard.down('KeyU'); await p.waitForTimeout(900); await shot('q-draw-right'); await p.keyboard.up('KeyU'); await p.waitForTimeout(900);
    // 숄더뷰
    for (let i = 0; i < 1; i++) { await p.keyboard.press('ArrowUp'); await p.waitForTimeout(350); }
    await p.waitForTimeout(900);
    const big = { x: 390, y: 190, width: 500, height: 500 };
    await shot('s-idle', big);
    await p.keyboard.down('KeyW'); await p.waitForTimeout(500); await shot('s-run', big); await p.keyboard.up('KeyW'); await p.waitForTimeout(700);
    await p.keyboard.down('KeyU'); await p.waitForTimeout(900); await shot('s-draw', big); await p.keyboard.up('KeyU'); await p.waitForTimeout(800);
    await p.keyboard.down('KeyU'); await p.waitForTimeout(900); await p.keyboard.up('KeyU'); await p.waitForTimeout(60); await shot('s-loose', big); await p.waitForTimeout(250); await shot('s-held', big); await p.waitForTimeout(1500); await shot('s-idle2', big);
    await ctx.close();
  }
  if (want('menu')) {
    const ctx = await browser.newContext({ viewport: { width: 1280, height: 720 }, deviceScaleFactor: 2 });
    const p = await ctx.newPage();
    const kit = sceneKit(p, 90);
    sceneKit.watch(p, errors);
    const ready = () => p.waitForFunction(() => !document.getElementById('knell-load'), null, { timeout: 90000 });
    await p.goto(srv.url); await ready();
    await p.evaluate(([k, v]) => localStorage.setItem(k, v), [KEY, SEED]);
    await p.reload(); await ready(); await p.waitForTimeout(600);
    await p.locator('#glcanvas').click({ position: { x: 4, y: 4 } });
    await kit.until('Title', '타이틀');
    await kit.press('Enter'); await kit.until('Slots', '슬롯');
    await kit.press('Enter'); await kit.until('Play', '판'); await p.waitForTimeout(1500);
    const shot = (n) => p.screenshot({ path: path.join(OUT, `${n}.png`) });
    await kit.press('Escape'); await kit.until('Equip { host: Pause', '장비 탭'); await p.waitForTimeout(600);
    await shot('m-equip');
    await kit.press('Enter'); await p.waitForTimeout(500); await shot('m-equip-list');
    for (let i = 0; i < 3; i++) { await kit.press('ArrowDown'); await p.waitForTimeout(300); await shot(`m-equip-list${i}`); }
    await kit.press('Escape'); await p.waitForTimeout(300);
    await kit.press('KeyE'); await kit.until('Bag { host: Pause', '가방'); await p.waitForTimeout(400); await shot('m-bag');
    await kit.press('KeyE'); await kit.until('Skills { host: Pause', '기술');
    await kit.press('KeyE'); await kit.until('Codex { host: Pause, tab: 0', '기록');
    for (let i = 1; i <= 4; i++) { await kit.press('ArrowRight'); await kit.until(`Codex { host: Pause, tab: ${i}`, `묶음 ${i}`); }
    await p.waitForTimeout(400); await shot('m-codex0');
    for (let i = 1; i < 11; i++) { await kit.press('ArrowDown'); await p.waitForTimeout(250); await shot(`m-codex${i}`); }
    await ctx.close();
  }
  if (want('touch')) {
    const ctx = await browser.newContext({ viewport: { width: 844, height: 390 }, deviceScaleFactor: 2, hasTouch: true, isMobile: true });
    const p = await ctx.newPage();
    const kit = sceneKit(p, 70);
    await sceneKit.unhurt(p); await sceneKit.still(p);
    sceneKit.watch(p, errors);
    await p.goto(srv.url); await kit.until('Title', '타이틀', 90000); await p.waitForTimeout(300);
    await p.touchscreen.tap(400, 200); await p.waitForTimeout(300);
    await kit.dev(`Arm(${ARM})`); await kit.dev('Scenario(Line)'); await kit.until(['Play', 'Sandbox'], '판');
    await p.waitForTimeout(1500);
    await p.screenshot({ path: path.join(OUT, 't-play.png') });
    await ctx.close();
  }
  await browser.close(); srv.close();
  if (errors.length) { console.error('bow: FAILED\n' + errors.slice(0, 8).join('\n')); process.exit(1); }
  console.log('bow: ok — ' + OUT);
})().catch((e) => { console.error(e); process.exit(1); });
