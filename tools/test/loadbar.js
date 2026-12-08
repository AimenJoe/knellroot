// 로딩 막대가 **화면에서** 어떻게 움직이나(0334): 화면 송출(브라우저의 합성기가 낸 프레임)을 받아 막대의 폭을 프레임마다 잰다.
//   node tools/test/loadbar.js dist [out]                       (`assemble.sh` 뒤 — 개발판 · 운영판 다 된다)
// 페이지 안에서 재면(getBoundingClientRect · 표본 타이머) 못 본다: 첫 프레임 동안 페이지는 멈춰 있고, 페이지가 아는 막대의 자리는 화면보다
// 늦다 — 막대가 뒤로 튀는 결함(52% → 8%)은 화면 송출에서만 보였다. 보는 것: ① 뒤로 가지 않는다 ② 한 자리에 오래 서지 않는다(받기 뒤의
// 컴파일 · 소리 · 첫 프레임 동안에도 움직인다) ③ 로딩 화면이 걷힌다. 헤드리스는 소프트웨어 GL이라 첫 프레임이 길다(2~3초) — 그 구간이
// 막대가 서기 가장 쉬운 곳이라 시험으로는 오히려 낫다. 다른 헤드리스 스크립트와 겹쳐 돌리지 않는다.
const fs = require('fs'); const path = require('path');
const sceneKit = require('./scene');
const DIST = path.resolve(process.argv[2] || 'dist'); const OUT = path.resolve(process.argv[3] || 'shots-loadbar');
const STUCK_MS = 1500; // 이보다 오래 같은 폭이면 "섰다"(고치기 전: 90%에서 4.5초)
(async () => {
  fs.mkdirSync(OUT, { recursive: true }); const srv = await sceneKit.serve(DIST, { port: 8169 });
  const b = await sceneKit.launch(); const ctx = await b.newContext({ viewport: { width: 640, height: 360 } });
  const p = await ctx.newPage(); const c = await ctx.newCDPSession(p);
  // 프레임의 때는 받은 때가 아니라 브라우저가 찍은 때(metadata.timestamp)로 — 받는 차례는 한두 장 뒤바뀔 수 있다(뒤로 간 것처럼 보인다).
  const frames = []; const t0 = Date.now(); let first = null;
  c.on('Page.screencastFrame', (f) => {
    const ts = f.metadata && f.metadata.timestamp ? f.metadata.timestamp * 1000 : Date.now(); if (first === null) first = ts;
    frames.push([Math.round(ts - first), f.data]); c.send('Page.screencastFrameAck', { sessionId: f.sessionId }).catch(() => {});
  });
  await c.send('Page.startScreencast', { format: 'png', everyNthFrame: 1 });
  let gone = true;
  await p.goto(srv.url);
  await p.waitForFunction(() => !document.getElementById('knell-load'), null, { timeout: 120000 }).catch(() => { gone = false; });
  const total = Date.now() - t0;
  await c.send('Page.stopScreencast').catch(() => {});
  // 프레임마다 막대의 폭(px): 막대는 화면 가운데 160px 칸 — 그 칸의 줄에서 막대 색(#f0a640)인 화소를 센다. 빈 쪽 페이지에서 그림을 푼다.
  frames.sort((x, y) => x[0] - y[0]);
  const q = await ctx.newPage();
  const widths = await q.evaluate(async (list) => {
    const out = []; const cv = document.createElement('canvas'); const g = cv.getContext('2d', { willReadFrequently: true });
    for (const [t, data] of list) {
      const bmp = await createImageBitmap(await (await fetch('data:image/png;base64,' + data)).blob());
      cv.width = bmp.width; cv.height = bmp.height; g.drawImage(bmp, 0, 0);
      const x0 = Math.round(bmp.width / 2 - 80), px = g.getImageData(x0, Math.floor(bmp.height / 2), 160, Math.floor(bmp.height / 2));
      // 로딩 화면의 바탕(#12121f)이 칸 왼쪽 위에 보일 때만 센다 — 걷힌 뒤의 게임 화면에도 호박색이 있다.
      const cover = px.data[0] < 40 && px.data[1] < 40 && px.data[2] < 60;
      let best = 0;
      for (let y = 0; y < px.height; y++) {
        let run = 0;
        for (let x = 0; x < 160; x++) { const i = (y * 160 + x) * 4; if (px.data[i] > 200 && px.data[i + 1] > 130 && px.data[i + 1] < 200 && px.data[i + 2] < 110) run++; }
        best = Math.max(best, run);
      }
      out.push([t, cover ? best : -1]);
    }
    return out;
  }, frames);
  await b.close(); await srv.close();
  // 다 찬 뒤(걷히며 흐려지는 동안)는 보지 않는다.
  const full = widths.findIndex((w) => w[1] >= 155);
  const seen = widths.slice(0, full < 0 ? widths.length : full + 1).filter((w) => w[1] >= 0);
  let back = null, stuck = 0, from = seen[0];
  for (let i = 1; i < seen.length; i++) {
    if (seen[i][1] < seen[i - 1][1] - 1 && !back) back = [seen[i - 1], seen[i]];
    if (Math.abs(seen[i][1] - from[1]) >= 1) from = seen[i]; else stuck = Math.max(stuck, seen[i][0] - from[0]);
  }
  fs.writeFileSync(path.join(OUT, 'loadbar.json'), JSON.stringify(widths));
  const last = seen.length ? seen[seen.length - 1][1] : 0;
  console.log(`loadbar: ${total} ms · 프레임 ${frames.length} · 가장 오래 선 ${stuck} ms · 다 차기 직전 ${Math.round((seen.length > 1 ? seen[seen.length - 2][1] : last) / 1.6)}%`);
  console.log('  ' + seen.filter((_, i) => i % Math.max(1, Math.floor(seen.length / 16)) === 0).map((w) => `${w[0]}:${w[1]}`).join(' '));
  const fail = (m) => { console.error('FAIL ' + m); process.exitCode = 1; };
  if (!gone) fail('로딩 화면이 걷히지 않았다');
  if (seen.length < 20) fail(`막대가 보인 프레임이 너무 적다(${seen.length}) — 페이지가 멈춘 동안 화면이 굴러가지 않는다`);
  if (back) fail(`막대가 뒤로 갔다: ${back[0][0]}ms ${back[0][1]}px → ${back[1][0]}ms ${back[1][1]}px`);
  if (stuck > STUCK_MS) fail(`막대가 한 자리에 ${stuck} ms 섰다(한도 ${STUCK_MS})`);
  if (!process.exitCode) console.log('loadbar: ok');
})().catch((e) => { console.error(e); process.exit(1); });
