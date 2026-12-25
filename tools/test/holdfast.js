// 놓지 못한 실(0392 5절 — 뿌리 아래의 문지기)의 그림을 찍는다 — 통과/실패가 아니라 그림을 보는 스크립트다(콘솔 에러만 실패).
//   cargo build --release --target wasm32-unknown-unknown && sh tools/web/assemble.sh dist
//   node tools/test/holdfast.js dist shots/holdfast [parry,strike,caught,unfold,last,stage,phone,grip,gripphone]
// 개발 창 전투 묶음의 시험장 셋(`Scenario(Holdfast)` · `Scenario(HoldfastTwo)` · `Scenario(HoldfastLast)`)과 문 앞 시작(`BelowGate`).
// 사건이 난 틱의 그림은 덫으로 세워 찍는다(`Trap(Parry)` · `Trap(HoldSlack)` · `Trap(HoldUnfold)` · `Trap(HoldRelease)` ·
// `Trap(PlayerHurt)`). 받아치기는 때를 재지 않고 이어 누른다 — 그래서 이 스크립트 안에서만 패링 창을 헛친 시간만큼 넓힌다
// (`Lab(parry.window=0.5)` — 그림을 얻으려는 것이지 손맛을 재는 것이 아니다). 덫이 걸렸는지는 페이지가 알 수 없다 — 그림으로 본다.
//   parry   가닥의 예고 → 받아친 틱(한 칸 풀림)
//   strike  옆으로 걸어 비키고 팽팽히 남은 가닥을 친다(풀린 틱)
//   caught  서서 붙잡힌다(맞는 틱 → 끌려가는 동안) — 이 장면만 방랑자가 맞는다
//   unfold  둘째 마디의 마지막 칸 → 펴지는 틱 → 조였다 풀리는 숨 → 2단계의 당김
//   last    넷째 마디의 마지막 칸 → 놓이는 틱 → 그 뒤(임시 끝의 월드 쪽)
//   stage   문 앞에서 걸어 들어가 띠 · 목표 줄을 찍고, 열두 칸을 받아쳐 판의 끝(임시 끝의 스테이지 쪽)까지
//   phone   휴대폰 크기 터치 화면(844 × 390)에서 띠 · 문지기 이름 · 목표 줄 · 터치 버튼이 겹치지 않는지
//   grip    마지막 가닥(숨 → 예고 → 쥠 → 안내) → 쥐었다 떼기 → 엔딩 장면(글 세 줄 · 종 두 번) → 크레딧 → 새벽 숲 → 결과 화면
//   gripphone  같은 흐름을 휴대폰 크기 터치 화면에서(남은 버튼은 공격 · 멈춤) — 크레딧까지
// 다른 헤드리스 스크립트와 겹쳐 돌리지 않는다.
const fs = require('fs');
const path = require('path');
const sceneKit = require('./scene');

const DIST = path.resolve(process.argv[2] || 'dist');
const OUT = path.resolve(process.argv[3] || 'shots/holdfast');
const WANT = (process.argv[4] || 'parry,strike,caught,unfold,last,stage,phone,grip,gripphone').split(',');
const PORT = 8161;
const KNOWN_NOISE = [/ReferenceError: register_plugin is not defined/];

let server = null;
let browser = null;
async function main() {
  fs.mkdirSync(OUT, { recursive: true });
  server = await sceneKit.serve(DIST, { port: PORT });
  browser = await sceneKit.launch();
  const errors = [];
  // 장면 하나 = 페이지 하나. `hurt`면 방랑자가 맞는다, `phone`이면 휴대폰 크기 터치 화면.
  const open = async ({ hurt = false, phone = false } = {}) => {
    const ctx = await browser.newContext(phone
      ? { viewport: { width: 844, height: 390 }, deviceScaleFactor: 3, hasTouch: true, isMobile: true }
      : { viewport: { width: 1280, height: 720 } });
    const page = await ctx.newPage();
    sceneKit.watch(page, errors, KNOWN_NOISE);
    const kit = sceneKit(page, 80);
    if (!hurt) await sceneKit.unhurt(page);
    await page.addInitScript(() => { window.knellTestFlags = (window.knellTestFlags | 0) | 128; });
    await page.goto(`http://localhost:${PORT}/`);
    await kit.until('Title', '타이틀', 60000); await page.waitForTimeout(300);
    if (!phone) {
      await page.locator('#glcanvas').click({ position: { x: 4, y: 4 } });
      // 장면마다 새 컨텍스트라 설정도 새것이다 — 키보드만 배치(K = 패링)를 매번 건다.
      await kit.keyboardOnly();
    }
    const shot = (name) => page.screenshot({ path: path.join(OUT, name + '.png') });
    // 받아치기를 이어 누른다(`ms` 동안) — 덫이 걸리면 월드가 서 있으므로 더 눌러도 그림은 그대로다.
    const mash = async (key, ms, gap = 90) => {
      for (let t = 0; t < ms; t += gap) { await page.keyboard.press(key); await page.waitForTimeout(gap); }
    };
    const free = async () => { await kit.dev('Trap()'); await kit.dev('Hold(0)'); };
    return { ctx, page, kit, shot, mash, free };
  };
  const yard = async (s, name, what) => {
    await s.kit.dev(`Scenario(${name})`); await s.kit.until('Sandbox', what); await s.kit.dev('Lab(parry.window=0.5)'); await s.kit.dev('Lab(parry.stamina=0)');
  };

  if (WANT.includes('parry')) {
    const s = await open();
    await yard(s, 'Holdfast', '놓지 못한 실');
    await s.page.waitForTimeout(700); await s.shot('a0-standing');
    await s.page.waitForTimeout(1500); await s.shot('a1-tell');
    await s.page.waitForTimeout(400); await s.shot('a2-tell');
    await s.kit.dev('Trap(Parry)');
    await s.mash('KeyK', 12000);
    await s.shot('a3-parried');
    await s.free(); await s.page.waitForTimeout(350); await s.shot('a4-slack');
    await s.ctx.close();
  }

  if (WANT.includes('strike')) {
    const s = await open();
    await yard(s, 'Holdfast', '놓지 못한 실');
    await s.kit.dev('Trap(HoldSlack)');
    // 왼쪽으로 걸어 비키고(가닥은 예고 끝에 굳는다 — 걷는 동안 지나간 자리에 남는다) 돌아서 오른쪽으로 걸으며 친다. 때를 모르므로
    // 되풀이한다 — 풀리면 덫이 세운다.
    for (let i = 0; i < 12; i++) {
      await s.page.keyboard.down('KeyA'); await s.page.waitForTimeout(1500); await s.page.keyboard.up('KeyA');
      await s.shot(`b${i}-aside`);
      await s.page.keyboard.down('KeyD');
      for (let k = 0; k < 4; k++) { await s.page.keyboard.press('KeyJ'); await s.page.waitForTimeout(260); }
      await s.page.keyboard.up('KeyD');
      await s.shot(`b${i}-struck`);
    }
    await s.free();
    await s.ctx.close();
  }

  if (WANT.includes('caught')) {
    const s = await open({ hurt: true });
    await yard(s, 'Holdfast', '놓지 못한 실');
    await s.kit.dev('Trap(PlayerHurt)');
    await s.page.waitForTimeout(6000);
    await s.shot('c0-caught');
    await s.free();
    await s.page.waitForTimeout(350); await s.shot('c1-dragged');
    await s.page.waitForTimeout(700); await s.shot('c2-dragged');
    await s.page.waitForTimeout(1200); await s.shot('c3-at-root');
    await s.ctx.close();
  }

  if (WANT.includes('unfold')) {
    const s = await open();
    await yard(s, 'HoldfastTwo', '놓지 못한 실 2단계');
    await s.page.waitForTimeout(700); await s.shot('d0-standing');
    await s.kit.dev('Trap(HoldUnfold)');
    await s.mash('KeyK', 14000);
    await s.shot('d1-unfold');
    await s.free();
    for (const [i, ms] of [[2, 350], [3, 500], [4, 600], [5, 1200], [6, 1500]]) { await s.page.waitForTimeout(ms); await s.shot(`d${i}-after`); }
    await s.ctx.close();
  }

  if (WANT.includes('last')) {
    const s = await open();
    await yard(s, 'HoldfastLast', '놓지 못한 실 · 마지막 한 칸');
    await s.page.waitForTimeout(700); await s.shot('e0-standing');
    await s.kit.dev('Trap(HoldRelease)');
    await s.mash('KeyK', 14000);
    await s.shot('e1-release');
    await s.free();
    for (const [i, ms] of [[2, 400], [3, 800], [4, 2000]]) { await s.page.waitForTimeout(ms); await s.shot(`e${i}-after`); }
    await s.ctx.close();
  }

  // 문 앞에서 싸움터 안으로 걷는다(문은 열려 있다 — 화면 위 = 북). 문지기가 깨어 띠가 뜰 때까지.
  const walkIn = async (s) => {
    await s.kit.dev('BelowGate'); await s.kit.until('Play', '뿌리 아래의 문 앞'); await s.page.waitForTimeout(1500);
    const z0 = (await s.page.evaluate(() => window.knellCam || null) || {}).z;
    await s.page.keyboard.down('KeyW');
    for (let i = 0; i < 80; i++) {
      await s.page.waitForTimeout(200);
      const c = await s.page.evaluate(() => window.knellCam || null);
      if (c && z0 !== undefined && c.z < z0 - 9) break;
    }
    await s.page.keyboard.up('KeyW');
  };

  if (WANT.includes('stage')) {
    const s = await open();
    await walkIn(s);
    await s.shot('f0-waking');
    await s.page.waitForTimeout(3500); await s.shot('f1-duel');
    await s.kit.dev('Lab(parry.window=0.5)'); await s.kit.dev('Lab(parry.stamina=0)');
    // 열두 칸을 받아친다 — 판의 끝(장면이 싸움 화면을 떠날 때)까지, 많아야 다섯 분.
    let left = false;
    for (let i = 0; i < 60 && !left; i++) {
      await s.mash('KeyK', 5000);
      if (i % 4 === 3) await s.shot(`f2-fight-${String(i).padStart(2, '0')}`);
      left = !(await s.kit.scene()).startsWith('Play');
    }
    console.log('stage: scene after the fight = ' + await s.kit.scene());
    await s.shot('f3-after');
    await s.page.waitForTimeout(2500); await s.shot('f4-after');
    await s.page.waitForTimeout(4000); await s.shot('f5-after');
    console.log('stage: scene at the end = ' + await s.kit.scene());
    await s.ctx.close();
  }

  if (WANT.includes('phone')) {
    const s = await open({ phone: true });
    // 싸움 앞: 목표 줄이 큰 기술 버튼의 오른쪽 칸으로 접히는지(QA #139 의견 2) — 빈 자리를 짚어 터치로 돌린 뒤 찍는다.
    await s.kit.dev('BelowGate'); await s.kit.until('Play', '뿌리 아래의 문 앞'); await s.page.waitForTimeout(4000);
    await s.page.touchscreen.tap(422, 150); await s.page.waitForTimeout(600);
    await s.shot('g-phone-objective');
    await walkIn(s);
    await s.page.waitForTimeout(3500);
    // 키보드로 걸어왔으니 터치 버튼이 걷혀 있다 — 빈 자리를 한 번 짚어 터치로 돌린다.
    await s.page.touchscreen.tap(422, 150); await s.page.waitForTimeout(500);
    await s.shot('g0-phone-duel');
    await s.page.waitForTimeout(1800);
    await s.page.touchscreen.tap(422, 150); await s.page.waitForTimeout(300);
    await s.shot('g1-phone-duel');
    await s.ctx.close();
  }

  // 마지막 가닥 → 쥐었다 떼기 → 엔딩 장면 → 크레딧 → 새벽 숲 → 결과 화면(0392 9절 6). 개발 창 "마지막 가닥"(`BelowGrip`)에서 선다.
  // 화면 위에 얹은 것(`knellNotices` — 비트 1 알림 · 2 HUD · 4 싸움 화면의 덮개)과 터치 버튼 수(`knellButtons`)를 구간마다 적는다.
  const ending = async (s, tag, { hold, release, tap }) => {
    const over = () => s.page.evaluate(() => `notices ${window.knellNotices | 0} buttons ${window.knellButtons | 0}`);
    await s.kit.dev('BelowGrip'); await s.kit.until('Play', '마지막 가닥'); await s.page.waitForTimeout(700);
    if (tap) { await s.page.touchscreen.tap(422, 150); await s.page.waitForTimeout(300); }
    await s.shot(`${tag}0-breath`);
    await s.page.waitForTimeout(1400); await s.shot(`${tag}1-tell`);
    await s.page.waitForTimeout(1500); await s.shot(`${tag}2-held`);
    // 헤드리스는 느려 가닥이 닿는 때를 시간으로 잴 수 없다 — 쥐었다(1.5초) 떼기를 엔딩 장면이 설 때까지 되풀이한다. 안내가 뜨기 전의
    // 누름은 세지 않으므로(규칙) 몇 번은 헛친다. 엔딩 장면은 화면 위에 얹은 것이 하나도 없는 것으로 안다(`knellNotices` 0).
    let gone = false;
    for (let i = 0; i < 12 && !gone; i++) {
      await s.page.waitForTimeout(700); await s.shot(`${tag}3-prompt`);
      if (i === 0) console.log(`${tag}: before the grip — ${await over()}`);
      await hold(); await s.page.waitForTimeout(1500); await s.shot(`${tag}4-gripping`);
      await release(); await s.page.waitForTimeout(500);
      gone = (await s.page.evaluate(() => window.knellNotices | 0)) === 0;
    }
    if (!gone) throw new Error(`${tag}: 쥐었다 떼도 엔딩 장면이 서지 않았다`);
    await s.shot(`${tag}5-released`);
    for (const [i, ms] of [[6, 2000], [7, 3000], [8, 4500], [9, 3000]]) { await s.page.waitForTimeout(ms); await s.shot(`${tag}${i}-ending`); }
    console.log(`${tag}: ending — ${await over()} scene ${await s.kit.scene()}`);
    // 터치: 건너뛰기 안내(아래 띠 오른쪽 끝 — 크레딧과 같은 자리)를 짚으면 어두워지는 끝 구간으로 넘어간다.
    if (tap) { await s.page.touchscreen.tap(844 - 30 * (390 / 270), 390 - 12 * (390 / 270)); await s.page.waitForTimeout(400); await s.shot(`${tag}9b-skipped`); }
    await s.kit.until('Credits', '엔딩 장면 → 크레딧', tap ? 40000 : 150000); await s.page.waitForTimeout(1500); await s.shot(`${tag}a-credits`);
    console.log(`${tag}: credits — ${await over()}`);
  };
  if (WANT.includes('grip')) {
    const s = await open();
    await ending(s, 'h', {
      hold: () => s.page.keyboard.down('KeyJ'),
      release: () => s.page.keyboard.up('KeyJ'),
    });
    // 크레딧은 멈춤 버튼으로 넘긴다 → 새벽 숲(싸움 화면) → 멈춤 버튼으로 떠난다 → 결과 화면.
    await s.page.keyboard.press('Escape');
    await s.kit.until('Play', '크레딧 → 새벽 숲', 30000); await s.page.waitForTimeout(2500); await s.shot('hb-dawn');
    console.log('grip: dawn — ' + await s.page.evaluate(() => `notices ${window.knellNotices | 0}`));
    await s.page.keyboard.down('KeyW'); await s.page.waitForTimeout(4000); await s.page.keyboard.up('KeyW'); await s.shot('hc-dawn-walk');
    await s.page.keyboard.press('Escape');
    await s.kit.until('Result', '새벽 숲 → 결과', 30000); await s.page.waitForTimeout(800); await s.shot('hd-result');
    console.log('grip: scene at the end = ' + await s.kit.scene());
    await s.ctx.close();
  }
  if (WANT.includes('gripphone')) {
    const s = await open({ phone: true });
    // 공격 버튼(오른쪽 아래 큰 버튼)을 손가락으로 누르고 있다 뗀다 — 자리는 터치 배치의 공격 버튼 가운데 어림.
    const cdp = await s.ctx.newCDPSession(s.page);
    const at = { x: 770, y: 318 };
    await ending(s, 'i', {
      tap: true,
      hold: () => cdp.send('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: [at] }),
      release: () => cdp.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] }),
    });
    await s.ctx.close();
  }

  await browser.close(); browser = null;
  if (errors.length) { console.log('errors:\n' + errors.join('\n')); process.exitCode = 1; } else { console.log(`holdfast: ${OUT}`); }
}
main().catch((e) => { console.error(e); process.exitCode = 1; }).finally(async () => {
  if (browser) await browser.close().catch(() => {});
  if (server) server.close();
});
