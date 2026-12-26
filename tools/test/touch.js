// 터치 연기 시험(0006): 가로 폰(844×390, DPR 3, 터치)으로 웹 빌드를 띄워 가상 스틱·버튼·랩 터치판을 눌러 보고 스크린숏을 남긴다.
//   node tools/test/touch.js dist shots
// 볼 것: 첫 화면부터 버튼이 보이는지(pointer: coarse), 스틱으로 걷는지, 락온 버튼이 노랗게 차는지, 랩 줄이 폰에 들어가는지.
// 손가락 끌기는 CDP Input.dispatchTouchEvent(Playwright touchscreen은 탭만 한다). 콘솔 에러가 있으면 종료 코드 1.
// 화면의 버튼 수(0392 12절 5): 게임이 그 프레임에 그린 터치 버튼의 수를 window.knellButtons에 적는다(개발판 — src/screen.rs
// report_buttons). 깨어나는 장면과 크레딧에서는 0이어야 한다 — 크레딧은 장면이 흐르는 동안 프레임마다 세어 가장 큰 값을 본다.
// 화면 위에 얹은 것(window.knellNotices — report_notices): 비트 1 알림 글 · 2 HUD(목표 줄 · 보스 띠 · 구역 카드) · 4 싸움 화면의
// 덧그림. 알림 글을 띄운 채(개발 명령 `Toast`) 크레딧을 열어, 흐르는 동안 어느 프레임에도 0인지 본다.
const sceneKit = require('./scene');
const fs = require('fs');
const path = require('path');

const DIST = path.resolve(process.argv[2] || 'dist');
const OUT = path.resolve(process.argv[3] || 'shots');
const PORT = 8132;
const W = 844, H = 390;
// 둘째: CDP로 오래 누른 touchStart에 Chromium이 다는 개입 경고(우리 코드가 아니라 브라우저의 스크롤 판정, 무해).
const KNOWN_NOISE = [/ReferenceError: register_plugin is not defined/, /Ignored attempt to cancel a touchstart event with cancelable=false/];

// src/touch/mod.rs layout()과 같은 식(논리 px, 0053). 바꾸면 함께. 락온·등잔은 상황 버튼(뜰 때만) — 자리는 늘 같다.
function layout() {
  const u = Math.min(W, H, 520), r = u * 0.09;
  const atk = [W - u * 0.238, H - u * 0.21];
  const at = (deg, dist) => { const a = deg * Math.PI / 180; return [atk[0] + Math.cos(a) * u * dist, atk[1] - Math.sin(a) * u * dist]; };
  // 0151: 예전 돌리기 캡슐 자리 = 스킬 둘, 돌리기는 오른쪽 위(멈춤과 마주 본다 — `touch::layout`).
  const skill = at(118, 0.44);
  const ps = r * 0.7, pc = ps * 1.4;
  const b = {
    attack: atk,
    dodge: at(188, 0.26),
    parry: at(146, 0.26),
    cast: at(104, 0.26),
    jump: at(62, 0.26),
    skill1: [skill[0] - u * 0.08, skill[1]],
    skill2: [skill[0] + u * 0.08, skill[1]],
    // 시점(0184 → 0238): 오른쪽 위 구석(늘 쓸 수 있다), 돌리기 둘은 그 왼쪽 — 쿼터뷰 + 락온 아닐 때만(0236).
    view: [W - pc, pc],
    turn_right: [W - pc - ps * 2.9, pc],
    turn_left: [W - pc - ps * 5.4, pc],
    // 락온 중 바꿀 대상이 있으면 같은 자리에 대상 바꾸기 둘(0298 — 돌리기와 같은 입력).
    lock_right: [W - pc - ps * 2.9, pc],
    lock_left: [W - pc - ps * 5.4, pc],
    lock: at(80, 0.44),
    flask: at(150, 0.44),
    // 바꾸기(0223): 부무기가 있을 때만 — 회피 왼쪽 바깥 호.
    swap: at(176, 0.44),
    // 멈춤은 왼쪽 위(2026-11-06), 랩·시나리오 터치 버튼은 없다(랩 = 타이틀·개발 창 도구 탭).
    pause: [r * 0.7 * 1.4, r * 0.7 * 1.4],
  };
  return b;
}

async function main() {
  fs.mkdirSync(OUT, { recursive: true });
  const server = await sceneKit.serve(DIST, { port: PORT });
  const browser = await sceneKit.launch();
  const ctx = await browser.newContext({ viewport: { width: W, height: H }, deviceScaleFactor: 3, hasTouch: true, isMobile: true });
  const page = await ctx.newPage();
  const errors = [];
  page.on('console', (m) => { if (m.type() === 'error' && !KNOWN_NOISE.some((k) => k.test(m.text()))) errors.push(m.text()); });
  page.on('pageerror', (e) => { if (!KNOWN_NOISE.some((k) => k.test(String(e)))) errors.push(String(e)); });
  const cdp = await ctx.newCDPSession(page);
  // CI 러너처럼 느린 CPU를 흉내(THROTTLE=4 — 실패를 집에서 재현할 때만).
  if (process.env.THROTTLE) await cdp.send('Emulation.setCPUThrottlingRate', { rate: Number(process.env.THROTTLE) });
  // 장면이 바뀌는 탭 뒤에는 시간이 아니라 장면을 기다린다(tools/test/scene.js).
  const { until, scene, dev } = sceneKit(page);
  await sceneKit.cheap(page);
  // 도중에 쓰러지면 멈춤·장비 탭을 못 본다 — 맞지 않게(개발판).
  await sceneKit.unhurt(page);
  const touch = (type, pts) => cdp.send('Input.dispatchTouchEvent', { type, touchPoints: pts.map(([x, y], i) => ({ x, y, id: i + 1 })) });
  const tap = async ([x, y]) => { await touch('touchStart', [[x, y]]); await page.waitForTimeout(60); await touch('touchEnd', []); await page.waitForTimeout(60); };
  const shot = (n) => page.screenshot({ path: path.join(OUT, n + '.png') });

  await page.goto(`http://localhost:${PORT}/`);
  await until('Title', '타이틀', 60000);
  await page.waitForTimeout(300);
  let b = layout();
  await shot('t00-title');
  // 타이틀(0019): 첫 줄 "시작"을 탭(뗄 때 누른다). 자리는 `app::draw_title`·`ui::menu`와 같은 셈.
  {
    // 화면에 맞춘 내부 해상도(0046, render::fit_internal): 배율 = 높이/360 반올림, 줄 수 = 높이/배율, UI 배율 = 그린 높이/270.
    const dpi = 3, s = Math.max(1, Math.min(Math.round(H * dpi / 360), Math.floor(W * dpi / 480)));
    const w = Math.floor(W * dpi / s), rows = Math.min(Math.floor(H * dpi / s), Math.floor(w * 3 / 4));
    const dh = rows * s / dpi, oy = Math.floor((H - dh) / 2), px = 13 * dh / 270;  // ui::GLYPH × Frame::ui
    await tap([W / 2, oy + dh * 0.37 + px * 0.5]);  // app::TITLE_MENU_Y
    await until('Slots', '타이틀 시작 탭 → 슬롯 창');
    // 시작하기 → 슬롯 창(0066): 첫 줄(슬롯 1, 비어 있음 = 시작)을 탭. 창은 480×270 기준 높이 106 —
    // 위 6·아래 안내 줄(2.8글) 사이 가운데, 제목 줄 뒤 첫 줄 가운데 ≈ 108/270(`app::menu` `draw_menu`·`ui::list`).
    await page.waitForTimeout(200);
    await tap([W / 2, oy + dh * 108 / 270]);
    await until('Play', '슬롯 1 탭 → 새 판');
  }
  // 빈 기록의 첫 판은 깨어나는 장면(0171): 화면 버튼은 걷혀 있고(덮개만), 싸움 버튼 자리를 누르면 건너뛴다 — 안내 글이 선
  // 오른쪽 아래가 공격 버튼 자리다. 건너뛴 뒤에야 버튼들이 선다.
  await page.waitForTimeout(4200);
  await shot('t01a-wake');
  const buttons = () => page.evaluate(() => window.knellButtons);
  if ((await buttons()) !== 0) errors.push(`the waking scene shows no touch buttons: ${await buttons()}`);
  await tap(b.attack);
  {
    // 장면이 끝나 기록에 적힐 때까지(느린 러너에서는 프레임이 길어 고정 시간으로는 모자란다 — 0191 v0.6.2 CI).
    let rec = null;
    for (let i = 0; i < 40 && !/woke=1\n/.test(rec || ''); i++) {
      await page.waitForTimeout(250);
      rec = await page.evaluate(() => localStorage.getItem('knell.save.0'));
    }
    if (process.env.THROTTLE) console.log('woke after', JSON.stringify(rec && rec.slice(0, 40)));
    if (!/woke=1\n/.test(rec || '')) errors.push(`a touch on the attack spot must skip the waking scene: ${JSON.stringify(rec)}`);
  }
  await shot('t01-first-screen');
  if (!((await buttons()) > 0)) errors.push(`the fight screen shows its touch buttons: ${await buttons()}`);
  // 시점 버튼(0184 — 적이 아직 먼 첫 화면에서): 눈 버튼 = 자유 숄더뷰 → 오른쪽 반을 끌면 시점이 돈다 → 다시 눈 버튼 = 쿼터뷰.
  await tap(b.view); await page.waitForTimeout(800);
  await shot('t01b-shoulder');
  {
    const y = H * 0.4, x0 = W * 0.62;
    await touch('touchStart', [[x0, y]]); await page.waitForTimeout(40);
    for (let i = 1; i <= 8; i++) { await touch('touchMove', [[x0 + i * 20, y]]); await page.waitForTimeout(30); }
    await touch('touchEnd', []); await page.waitForTimeout(300);
  }
  await shot('t01c-shoulder-dragged');
  // 숄더뷰에서 겨누는 버튼(특수)을 끌면 시점이 돈다(0229 — 겨누는 것은 크로스헤어). 끄는 동안 땅에는 아무것도 안 그린다.
  {
    const c = b.cast, R = Math.min(W, H) * 0.14;
    await touch('touchStart', [c]); await page.waitForTimeout(50);
    for (let i = 1; i <= 8; i++) { await touch('touchMove', [[c[0] - R * 0.15 * i, c[1]]]); await page.waitForTimeout(30); }
    await page.waitForTimeout(150);
    await shot('t01c2-shoulder-aim-drag');
    await touch('touchEnd', []); await page.waitForTimeout(300);
  }
  // 숄더뷰에서 버튼(패링)을 누른 채 끌어도 시점이 돈다(0236 — 버튼이 오른쪽을 덮어도 돌릴 자리가 모자라지 않게).
  {
    const c = b.parry;
    await touch('touchStart', [c]); await page.waitForTimeout(50);
    for (let i = 1; i <= 8; i++) { await touch('touchMove', [[c[0] - 18 * i, c[1] - 4 * i]]); await page.waitForTimeout(30); }
    await page.waitForTimeout(150);
    await shot('t01c3-shoulder-button-drag');
    await touch('touchEnd', []); await page.waitForTimeout(300);
  }
  await tap(b.view); await page.waitForTimeout(800);
  await shot('t01d-back-to-quarter');
  // 스틱: 왼쪽 아래에 대고 위로 끌어 0.8초 걷기.
  const s0 = [W * 0.2, H * 0.7];
  await touch('touchStart', [s0]);
  for (let i = 1; i <= 6; i++) { await touch('touchMove', [[s0[0], s0[1] - i * 10]]); await page.waitForTimeout(30); }
  await page.waitForTimeout(800);
  await shot('t02-stick-walk');
  // 스틱을 쥔 채 공격(두 손가락).
  await touch('touchMove', [[s0[0], s0[1] - 60], b.attack]); await page.waitForTimeout(80);
  await touch('touchMove', [[s0[0], s0[1] - 60]]); await page.waitForTimeout(50);
  await touch('touchEnd', []); await page.waitForTimeout(100);
  await tap(b.lock); await page.waitForTimeout(700);
  await shot('t03-lock-on');
  await tap(b.dodge); await page.waitForTimeout(100);
  await shot('t04-dodge');
  // 끌어 조준(0217 — 브롤스타즈 꼴): 원거리 버튼을 짚고 왼쪽 위(화면 안쪽)로 끈다 → 버튼 둘레 고리 + 손잡이 + 땅 위의 줄(락온이어도 끈 쪽).
  // 쥔 채 찍고, 가운데로 되돌리면 취소(✕), 다시 끌어 뗀다(쏜다).
  {
    const c = b.cast, R = Math.min(W, H) * 0.14;
    await touch('touchStart', [c]); await page.waitForTimeout(50);
    for (let i = 1; i <= 5; i++) { await touch('touchMove', [[c[0] - R * 0.12 * i, c[1] - R * 0.16 * i]]); await page.waitForTimeout(30); }
    await page.waitForTimeout(150);
    await shot('t05-drag-aim');
    await touch('touchMove', [c]); await page.waitForTimeout(80);
    await shot('t06-drag-cancel');
    await touch('touchMove', [[c[0] - R * 0.9, c[1]]]); await page.waitForTimeout(80);
    await touch('touchEnd', []); await page.waitForTimeout(300);
  }
  // 땅 돌리기 오른쪽 ↷(0012·0017 — 카메라가 오른쪽으로): 도는 중 · 다 돈 뒤(버튼이 대기로 옅어짐).
  // 락온 중에는 돌리기 버튼이 숨는다(0236 — 월드가 막는다) — 락온을 풀고 누른다.
  await tap(b.lock); await page.waitForTimeout(500);
  await tap(b.turn_right); await page.waitForTimeout(120);
  await shot('t08-turn-cw');
  await page.waitForTimeout(600);
  await shot('t09-after-turn');
  // 멈춤(2026-11-06): 버튼을 누른 채 창이 열리고 나서 떼도 창이 남아야 한다(뗀 자리가 "창 밖 탭"이 되어 닫히던 것).
  await touch('touchStart', [b.pause]); await until('Equip { host: Pause', '멈춤 버튼 → 큰 창(장비 탭 — 0261)');
  await page.waitForTimeout(200);
  await touch('touchEnd', []); await page.waitForTimeout(400);
  await until('Equip { host: Pause', '멈춤 버튼을 뗀 뒤에도 창이 남는다');
  await shot('t10-pause-stays');
  // 장비 탭 터치(2026-11-06 → 0164 → 0261): 멈춤 = 큰 창(새 판은 장비 탭에서 열린다) → 탭 머리 "가방"·"장비"를 차례로 누른다 → 칸은 두 걸음(누르면 고르기,
  // 다시 누르면 그 칸 곁에 후보의 작은 목록) → 후보도 두 걸음(고르기 = 미리 보기, 다시 = 끼우기).
  // 0076·0077 → 0117 → 0220: 새 기록의 무기 후보 = 맨손(착용 중)뿐 — 검도 줍는다. 바꿀 것이 없으면 칸을 다시 눌러도 목록이 뜨지 않는다(후보를 끼우는 길은 여벌이 든 기록으로 키보드 스크립트가 본다).
  // 자리는 코드와 같은 셈(480×270 기준 단위 u): 창 464×228(`app::frame` — 위 6u와 아래 안내 줄(2.8글) 사이 가운데), 머리 줄 22,
  // 몸의 원점 = 창 + (8, 27). 탭 머리는 왼쪽 10부터 폭 44씩(두 글자 26 + 여백 18, 틈 2 — `ui::window`).
  // 장비 탭의 칸(`app::equip`): 장신구 상자 34 × 3(오른쪽 끝에서 8 들여, 사이 6 — 세로 가운데), 무기 상자 40은 왼쪽 8에 장신구 열의
  // 위 끝과 같은 높이(그 밑은 덧옷 상자 — 0176), 후보 목록은 무기 상자 오른쪽 5에 상자와 같은 높이부터 폭 170 — 줄 높이 13 × 1.75, 위 여백 4.
  const u = H / 270;
  const win = (() => {
    const top = 6 * u, bottom = H - 13 * u * 2.8;
    const x = (W - 464 * u) / 2, y = top + (bottom - top - 228 * u) / 2;
    const body = (bx, by) => [x + (8 + bx) * u, y + (27 + by) * u];
    const boxesTop = (196 - (34 * 3 + 6 * 2)) / 2;
    return {
      tab: (i) => [x + (10 + 44 * i + 22) * u, y + 12 * u],
      weapon: body(8 + 20, boxesTop + 20),
      charm: (i) => body(270 - 8 - 17, boxesTop + (34 + 6) * i + 17),
    };
  })();
  const SWORD_BOX = win.weapon, CHARM_BOX = win.charm(0);
  await shot('t10a-pause-equip');
  await tap(win.tab(1)); await until('Bag { host: Pause', '탭 머리 "가방"');   // 탭 머리 "가방"(장비 · 가방 · 기술 · 기록 · 설정의 둘째, 0261)
  await shot('t10a1-bag-tab');
  await tap(win.tab(0)); await until('Equip { host: Pause', '탭 머리 "장비"');   // 첫째 = 장비
  await shot('t10b-equip-tab');
  await tap(CHARM_BOX); await page.waitForTimeout(300);    // 고르기만(설명이 바뀜)
  await tap(SWORD_BOX); await page.waitForTimeout(300);    // 무기 칸 고르기
  // 0220: 새 판은 맨손뿐이라 바꿀 것이 없다 — 고른 칸을 다시 눌러도 후보 목록이 뜨지 않고(`equip::has_choice` → 안 됨 소리) 장비 탭에 머문다.
  await tap(SWORD_BOX); await page.waitForTimeout(400);
  if (!(await scene()).startsWith('Equip {')) errors.push('touch equip: nothing to swap on a new run, the slot must not open a list: ' + (await scene()));
  await shot('t12-equip-nothing-to-swap');
  const rec = await page.evaluate(() => Object.keys(localStorage).filter((k) => k.startsWith('knell.save')).map((k) => localStorage.getItem(k)).join('\n'));
  // 0220: 새 판은 맨손으로 깨어난다(검은 깨어난 자리 곁에 떨어져 있다 — 주워야 가진다). 후보는 맨손 하나라 두 번 눌러도 맨손 그대로.
  if (/weapon=(?!fists)/i.test(rec)) errors.push('touch equip: a new run holds bare hands: ' + JSON.stringify(rec));
  if (/weapons=[^\n]*sword/i.test(rec)) errors.push('touch equip: the sword is not owned until picked up: ' + JSON.stringify(rec));
  // 창 밖을 누르면 창이 닫힌다(어느 탭에서든 한 번에 — 0164).
  await tap([W - 4, H - 4]); await until('Play', '창 밖 탭 → 닫힘');
  await shot('t11-pause-closed');
  // 크레딧(0392 걸음 7 · 12절 5): 버튼이 하나도 없고 건너뛰기 안내만 — 흐르는 동안 프레임마다 센다. 빈 자리 · 싸움 버튼 자리를 눌러도
  // 넘어가지 않고(서막과 달리 글이 흐르는 화면이다), 오른쪽 아래의 안내를 짚으면 엔딩 뒤의 흐름(지금은 이긴 판의 결과 화면)으로.
  {
    if (!((await buttons()) > 0)) errors.push(`back on the fight screen the buttons stand again: ${await buttons()}`);
    // 알림 글을 띄운 채로 연다: 싸움 화면에는 알림 글(1)과 HUD(2)가 서 있다 — 세는 자가 도는지부터 본다.
    await dev('Toast');
    await page.waitForFunction(() => (window.knellNotices & 3) === 3, null, { timeout: 20000 })
      .catch(() => errors.push('the fight screen shows the toast and the HUD (knellNotices & 3)'));
    await shot('t16a-toast-before-credits');
    await page.evaluate(() => {
      window.__creditButtons = -1; window.__creditNotices = 0; window.__creditFrames = 0;
      const tick = () => {
        if ((window.knellScene || '').startsWith('Credits')) {
          window.__creditButtons = Math.max(window.__creditButtons, window.knellButtons);
          window.__creditNotices |= window.knellNotices;
          window.__creditFrames += 1;
        }
        requestAnimationFrame(tick);
      };
      requestAnimationFrame(tick);
    });
    await dev('Credits'); await until('Credits { then: Ending }', '개발 명령 → 크레딧');
    await page.waitForTimeout(2500);
    await shot('t16-credits');
    await tap([W / 2, H / 2]); await tap(b.attack); await tap(b.pause); await page.waitForTimeout(300);
    if (!(await scene()).startsWith('Credits')) errors.push('credits: only the skip prompt skips, not a tap elsewhere: ' + (await scene()));
    const seen = await page.evaluate(() => [window.__creditButtons, window.__creditFrames, window.__creditNotices]);
    if (seen[0] !== 0 || seen[1] < 10) errors.push(`credits: no touch buttons on any frame (max, frames) = ${JSON.stringify(seen)}`);
    if (seen[2] !== 0) errors.push(`credits: no toast, HUD or fight overlay on any frame (bits) = ${seen[2]}`);
    // 건너뛰기 안내: 아래 띠 안 오른쪽 끝(`hud::draw_skip` — 서막과 같은 자리), 둘레 16u까지 짚는 자리.
    await tap([W - 30 * (H / 270), H - 12 * (H / 270)]);
    // 엔딩 뒤의 흐름(0392 걸음 6): 크레딧 → 새벽빛의 서막 숲(싸움 화면 — 터치 버튼은 멈춤 하나, 알림 · HUD 없음) → 결과 화면.
    await until('Play', '건너뛰기 안내를 짚음 → 새벽 숲');
    await page.waitForTimeout(1500);
    await shot('t17a-dawn-forest');
    if ((await buttons()) !== 1) errors.push(`the dawn forest shows the pause button only: ${await buttons()}`);
    if (((await page.evaluate(() => window.knellNotices)) & 3) !== 0) errors.push('the dawn forest shows no toast or HUD');
    // 하나 남은 멈춤 버튼이 숲을 떠나는 손이다(멈춤 창은 열지 않는다 — 끝난 판이다).
    await tap(b.pause);
    await until('Result { won: true }', '새벽 숲의 멈춤 버튼 → 결과 화면');
    await shot('t17-credits-skipped');
    if ((await buttons()) !== 0) errors.push(`the result screen shows no touch buttons: ${await buttons()}`);
    if ((await page.evaluate(() => window.knellNotices)) !== 0) errors.push('the result screen shows no toast or HUD');
  }
  // 세로로 든 폰(0082): 회전 안내(#rotate)가 덮인다. 누르면 전체 화면 + 가로 잠금을 해 보고, 잠금이 안 되면(헤드리스·iPhone) 세로로 계속.
  {
    const pctx = await browser.newContext({ viewport: { width: H, height: W }, deviceScaleFactor: 3, hasTouch: true, isMobile: true });
    const pp = await pctx.newPage();
    await pp.goto(`http://localhost:${PORT}/`);
    // 회전 안내는 로딩 덮개 위에 뜬다(z 11 — 로딩 중에도 "돌려 주세요"). 고정 4초 → 덮개가 걷히길 기다리기(30초)는 느린 러너의
    // 큰 세로 캔버스(DPR 3)에서 첫 프레임이 늦어 깨졌다(v0.6.4·v0.6.5 PR, 2026-11-15) — 안내가 덮이는 것만 기다린다.
    await pp.waitForFunction(() => document.getElementById('rotate').classList.contains('on'), null, { timeout: 30000 });
    await pp.waitForTimeout(300);
    const on = () => pp.evaluate(() => document.getElementById('rotate').classList.contains('on'));
    if (!(await on())) errors.push('portrait: the rotate hint should cover the game');
    await pp.screenshot({ path: path.join(OUT, 't14-portrait-rotate.png') });
    await pp.tap('#rotate');
    // 누른 뒤 0.7초 타이머가 안내를 걷는다 — 로딩(wasm 컴파일·첫 프레임)이 메인 스레드를 잡고 있는 느린 러너에서는 그 타이머가
    // 1초 안에 못 돈다(고정 1초 대기가 2026-11-16 개발판 배포를 깼다). 걷히는 것을 기다린다.
    await pp.waitForFunction(() => !document.getElementById('rotate').classList.contains('on'), null, { timeout: 30000 }).catch(() => {});
    if (await on()) errors.push('portrait: tapping the hint should rotate or, if it cannot lock, let it go on upright');
    // 아래는 번들의 크기 처리기를 쓴다 — 게임이 첫 프레임을 그린 뒤에(느린 러너는 오래 걸린다).
    await pp.waitForFunction(() => !document.getElementById('knell-load'), null, { timeout: 120000 });
    // 돌린 뒤 늦은 크기(0187): 폰은 회전 때 resize를 레이아웃이 끝나기 전에 보내기도 한다 — 번들의 처리기가 그 이벤트를 놓친(옛 크기를
    // 읽은) 것처럼, 처리기를 잠시 떼고 가로로 돌린 뒤 되돌린다. 조금 뒤 캔버스의 그리기 크기가 화면의 크기와 같아야 한다(안 그러면 늘어난다).
    await pp.evaluate(() => document.fullscreenElement ? document.exitFullscreen().catch(() => {}) : null);
    await pp.waitForTimeout(300);
    await pp.evaluate(() => { window.__mqResize = window.onresize; window.onresize = null; });
    await pp.setViewportSize({ width: W, height: H });
    await pp.waitForTimeout(30);
    await pp.evaluate(() => { window.onresize = window.__mqResize; });
    await pp.waitForTimeout(1500);
    const fit = await pp.evaluate(() => {
      const c = document.getElementById('glcanvas'); const d = window.high_dpi ? devicePixelRatio : 1;
      return [c.width, c.height, Math.floor(c.clientWidth * d), Math.floor(c.clientHeight * d)];
    });
    if (fit[0] !== fit[2] || fit[1] !== fit[3]) errors.push('rotate: canvas size ' + fit.slice(0, 2) + ' != box ' + fit.slice(2) + ' after a late resize (stretched)');
    await pp.screenshot({ path: path.join(OUT, 't15-landscape-after-rotate.png') });
    await pctx.close();
  }
  await browser.close();
  server.close();
  for (const n of fs.readdirSync(OUT).filter((n) => /^t\d/.test(n))) console.log(`${n}\t${fs.statSync(path.join(OUT, n)).size} bytes`);
  if (errors.length) { console.error('console errors:\n' + errors.join('\n')); process.exit(1); }
  console.log('ok');
}
main().catch((e) => { console.error(e); process.exit(1); });
