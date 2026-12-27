// 휴대폰 글 검사(0397): 휴대폰 크기 × 두 언어로 글이 몰리는 장면을 지나며 글자 넘침 검사(`ui::check` — 화면 밖 · 글끼리 겹침 · 터치 버튼에
// 걸림 · 잘림)를 켜 두고, 가운데 위의 글 넷(이야기 · 글 판 · 구역 카드 · 알림)이 한 프레임에 하나만 서는지 센다. `[ui-check]` 줄이 하나라도
// 있으면 실패. 글 전부 × 휴대폰 넷은 `cargo test`의 `app::text_fit`이 자리로 보고, 여기서는 실제로 그린 화면을 본다.
// 말풍선처럼 움직이는 글은 검사에서 뺀다.
//   node tools/test/phone-text.js <dist> <스크린숏 폴더>
const fs = require('fs'); const path = require('path');
const DIST = path.resolve(process.argv[2] || 'dist'); const OUT = path.resolve(process.argv[3] || 'shots');
const sceneKit = require('./scene');
const SIZES = [[667, 375], [844, 390]];
const LANGS = [['ko', 1], ['en', 2]];
const NAMES = { 1: '알림', 8: '이야기', 16: '카드', 32: '글 판' };
const CENTRE = 1 | 8 | 16 | 32;

(async () => {
  fs.mkdirSync(OUT, { recursive: true });
  const server = await sceneKit.serve(DIST); const browser = await sceneKit.launch(); const errors = [];
  try {
    for (const [w, h] of SIZES) for (const [lang, code] of LANGS) {
      const at = `${w}x${h} ${lang}`;
      const ctx = await browser.newContext({ viewport: { width: w, height: h }, hasTouch: true, isMobile: true });
      const page = await ctx.newPage(); sceneKit.watch(page, errors);
      page.on('console', (m) => {
        const t = m.text();
        if (/\[ui-check\]/.test(t) && !/\[ui-check\] (on|off)$/.test(t)) errors.push(`${at}: ${t}`);
      });
      const kit = sceneKit(page); await sceneKit.unhurt(page); await sceneKit.cheap(page);
      // 얹은 것의 비트가 바뀔 때마다 적어 둔다(지나간 프레임을 놓치지 않게).
      await page.addInitScript((c) => {
        localStorage.setItem('knell.pref.0', String(0x4B4E0005)); localStorage.setItem('knell.pref.1', String(c));
        let now = 0; window.__centre = [];
        Object.defineProperty(window, 'knellNotices', { get: () => now, set: (v) => { now = v; window.__centre.push(v); } });
      }, code);
      await page.goto(server.url); await kit.until('Title', '타이틀', 60000);
      await kit.dev('Check');
      // 터치 장치로(왼쪽 아래를 톡 — 스틱 자리라 아무것도 누르지 않는다).
      const touch = async () => { await page.touchscreen.tap(w * 0.2, h * 0.6); await kit.frames(3); };
      const shot = (n) => page.screenshot({ path: path.join(OUT, `phone-${w}-${lang}-${n}.png`) });
      const seen = () => page.evaluate(() => window.__centre.splice(0));
      // 넷(+ 알림 하나 더)을 한꺼번에 몰아 넣고, 다 지나갈 때까지 본다.
      const crowd = async (name, want) => {
        // 지역 사이의 굴 장면이 끝나 HUD가 설 때까지.
        await kit.frames(10); await page.waitForFunction(() => window.knellNotices & 2, null, { timeout: 60000 });
        await touch(); await kit.dev('Crowd'); await seen();
        const order = [];
        const end = Date.now() + 90000; let quiet = 0;
        while (Date.now() < end && quiet < 4) {
          await page.waitForTimeout(250);
          const all = await seen(); const now = (await page.evaluate(() => window.knellNotices)) & CENTRE;
          for (const v of [...all, now]) {
            const c = v & CENTRE;
            if (c & (c - 1)) errors.push(`${at} ${name}: 가운데 글이 겹쳐 섰다 (비트 ${c})`);
            if (c && order[order.length - 1] !== c) { order.push(c); await shot(`${name}-${order.length}`); }
          }
          quiet = now ? 0 : quiet + 1;
        }
        console.log(`${at} ${name}: ${order.map((c) => NAMES[c] || c).join(' → ')}`);
        for (const bit of want) if (!order.includes(bit)) errors.push(`${at} ${name}: ${NAMES[bit]} 글이 서지 않았다`);
      };
      await kit.dev('Stones'); await kit.until('Play', '새긴 돌 곁'); await crowd('stones', [32, 8, 1]);
      // 기억이 다시 일어나는 자리(보스 띠가 뜬다) · 긴 목표 줄의 지역 · 곁의 할 일.
      if (w < 700) { await kit.dev('BelowMemory(0)'); await kit.until('Play', '기억의 자리'); await crowd('memory', [16, 1]); }
      await kit.dev('Works'); await kit.until('Play', '긴 목표 줄'); await crowd('works', [32, 8, 16, 1]);
      // 알림 둘이 줄 선 채 지역을 옮긴다(#164 QA): 앞 지역의 알림은 굴 장면(HUD가 없다)에서 마저 뜨고, 새 지역의 이야기 뒤에는 없다.
      if (w < 700) {
        await seen(); await kit.dev('Crowd'); await kit.dev('Thirst');
        await page.waitForFunction(() => !(window.knellNotices & 2), null, { timeout: 60000 }); await shot('shaft');
        await page.waitForFunction(() => window.knellNotices & 2, null, { timeout: 60000 });
        const shaft = await seen(); if (!shaft.some((v) => (v & 3) === 1)) errors.push(`${at} 굴: 앞 지역의 알림이 뜨지 않았다`);
        await page.waitForFunction(() => (window.knellNotices & 58) === 2, null, { timeout: 60000 }); await page.waitForTimeout(4000);
        if ((await seen()).some((v) => v & 1)) errors.push(`${at} 굴: 앞 지역의 알림이 새 지역에 떴다`);
        console.log(`${at} 굴: 앞 지역 알림 확인`);
      }
      await kit.dev('Residents'); await kit.until('Play', '주민 곁'); await touch(); await page.waitForTimeout(800); await shot('residents');
      await ctx.close();
    }
  } finally { await browser.close(); server.close(); }
  const bad = [...new Set(errors)];
  if (bad.length) { console.error(bad.join('\n')); process.exit(1); }
  console.log('phone text ok');
})().catch((e) => { console.error(e); process.exit(1); });
