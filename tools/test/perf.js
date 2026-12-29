// 프레임 재기(0292 — 사장 "일시정지 중에는 리소스 적게써야지" · "전체적으로 리소스 아낄수 있는 최적화 필요", "재고 나서 고친다"):
//   node tools/test/perf.js dist [out] [장면,…] → out/perf.json + 표 + 멈춤·화로 창 스크린숏(out/perf-*.png)
// 장면마다 게임의 60프레임 평균(src/meter.rs → window.knellPerf: 로직 · 월드 그리기 · 그 밖의 그리기 · 우리 코드 전체 ms, 할당, 배치 그리기 수 ·
// 정점, 지난 그림을 다시 올린 몫)과 페이지가 센 것(WebGL 그리기 호출 · 버퍼에 올린 KB · 텍스처 올리기 · 셰이더 바꾸기 · 숫자 uniform 호출 — 프레임당, rAF 간격)을
// 두 창(≈ 120프레임) 모아 적는다. 장면: 타이틀 · 네 지역의 어귀(Entrance · Village · Garden · Works) · 정원의 못 안(water, 0301) · 무리 20(Horde) · 부하 40 · 부하 80 ·
// 화로의 큰 창 · 멈춤 창(정원 위) · 개발 창(정원 위). 멈춤 · 화로는 같은 장면을 옛 길(깃발 32 — 프레임마다 다시 그린다)로도 재고 찍는다
// (`*-redraw` — 다시 쓴 그림과 화소로 견준다: tools/test/imgdiff.py), 쉬는 메뉴의 상한 없이(`*-uncapped`)로도 잰다(0294 — fps · 초당
// 우리 코드 ms · WebGL 그리기 · 올린 KB). 헤드리스의 소프트웨어 GL은 1280×720에서 멈춤 창 한 프레임이 30 fps 간격(33ms)보다 길어 상한이
// 닿지 않는다 — 장면 `idle`은 작은 화면(480×270) · 싸게 그리기(깃발 8)로 프레임을 짧게 해 같은 멈춤 창을 상한 ↔ 없음으로 잰다(`idle-small*`).
// 헤드리스 Chromium은 소프트웨어 GL(SwiftShader)이고 vsync가 없다 — ms의 절대값은 기기 숫자가 아니다. 같은 기계 · 같은 빌드끼리의 비(앞 ↔ 뒤,
// 장면끼리)만 본다. GPU 몫(화소 채우기)은 이 숫자에 거의 다 "frame"(프레임 사이)으로 들어간다.
// 실제 Play의 반복 가능한 기준선(선택): node tools/test/perf.js dist out seat-gate,hoard-play,resonance-play,inner-play,seat-play,thirst-play,below-play
// 판/장비를 개발 시작점으로 고정하고, 새 브라우저 컨텍스트로 각각 잰다. Sandbox 부하 시험과는 구별한다.
// 개발판 무적 깃발로 래스터 화질을 고정한다(기본 자동 화질은 깃발이 꺼진 실제 기기에서 별도로 잰다).
// rAF 꼬리(p95/p99·33ms 초과)는 브라우저 콜백 간격이며 게임 프레임 평균(frame)과 별개다.
// 메모리 값은 WASM 페이지 용량/Chromium JS 힙의 시작·끝만 기록한다(실사용 WASM 힙·GPU 메모리 아님).
// 개발판 빌드만(`window.knellPerf`·`knellDev`는 개발판에만 있다). 다른 헤드리스 스크립트와 겹쳐 돌리지 않는다(코어를 다 쓴다).
const fs = require('fs'), path = require('path');
const sceneKit = require('./scene');
const DIST = path.resolve(process.argv[2] || 'dist');
const OUT = path.resolve(process.argv[3] || 'shots');
const ONLY = process.argv[4] ? process.argv[4].split(',') : null;
const want = (n) => !ONLY || ONLY.includes(n);
// 이름으로 부를 때만 재는 견줌(기본 목록에는 없다): `<장면>-noglow` = 빛나는 것의 빛(0320)을 끄고 같은 자리에서 한 번 더, `<장면>-noshadow` = 불빛 그림자(0321)를 끄고.
const asked = (n) => !!ONLY && ONLY.includes(n);
// 문 앞 쉼터(0)에서 쉰 기록 — hearth.js의 SEED와 같은 꼴(화로 창을 연다).
const SEED = 'v=1\nembers=700\nclears=1\nrun.rest=0\nrun.gate=1\ncharm.owned=shell\ncharm.worn=shell,,\nlv.life=1\nlv.stamina=4\nlv.might=4\ncore.warden=1\nfinds=sanctuary.garb.1,sanctuary.shard.0,sanctuary.stone.0,village.stone.0\ngarb.worn=bark\nmigrated.v04=1\nweapon=sword\n';

// 페이지가 세는 것(leak.js의 감싸기와 같은 꼴 — 여기서는 프레임당 평균만).
const PROBE = () => {
  const s = { frames: 0, gap: 0, last: null, over33: 0, draws: 0, upKB: 0, tex: 0, progs: 0, uniforms: 0 };
  const gaps = new Float32Array(16384);
  window.__perf = s;
  window.__perfReset = () => { Object.assign(s, { frames: 0, gap: 0, last: null, over33: 0, draws: 0, upKB: 0, tex: 0, progs: 0, uniforms: 0 }); };
  for (const C of [window.WebGLRenderingContext, window.WebGL2RenderingContext]) {
    if (!C) continue;
    const P = C.prototype;
    const wrap = (name, fn) => { const o = P[name]; if (!o) return; P[name] = function (...a) { fn(a); return o.apply(this, a); }; };
    wrap('drawElements', () => { s.draws++; });
    wrap('drawArrays', () => { s.draws++; });
    wrap('drawElementsInstanced', () => { s.draws++; });
    wrap('bufferData', (a) => { s.upKB += (typeof a[1] === 'number' ? 0 : (a[1] ? a[1].byteLength : 0)) / 1024; });
    wrap('bufferSubData', (a) => { s.upKB += (a[2] ? a[2].byteLength : 0) / 1024; });
    wrap('texImage2D', () => { s.tex++; });
    wrap('texSubImage2D', () => { s.tex++; });
    wrap('useProgram', () => { s.progs++; });
    // miniquad 값 전송은 벡터/행렬 API를 쓴다. 텍스처 바인딩의 uniform1i는 별개다.
    for (const name of ['uniform1fv', 'uniform2fv', 'uniform3fv', 'uniform4fv',
      'uniform1iv', 'uniform2iv', 'uniform3iv', 'uniform4iv', 'uniformMatrix4fv']) {
      wrap(name, () => { s.uniforms++; });
    }
  }
  const ge = WebGLRenderingContext.prototype.getExtension;
  WebGLRenderingContext.prototype.getExtension = function (name) {
    const e = ge.call(this, name);
    if (e && name === 'ANGLE_instanced_arrays' && !e.__wrapped) {
      const o = e.drawElementsInstancedANGLE.bind(e);
      e.drawElementsInstancedANGLE = (...a) => { s.draws++; return o(...a); };
      e.__wrapped = true;
    }
    return e;
  };
  window.__perfRead = () => {
    const sorted = s.frames > 0 && s.frames <= gaps.length ? gaps.slice(0, s.frames).sort() : null;
    const percentile = (p) => sorted ? sorted[Math.ceil(p * sorted.length) - 1] : null;
    return { ...s, p95: percentile(0.95), p99: percentile(0.99) };
  };
  const tick = (t) => {
    if (s.last !== null) {
      const gap = t - s.last;
      if (s.frames < gaps.length) gaps[s.frames] = gap;
      s.gap += gap;
      if (gap > 33) s.over33++;
      s.frames++;
    }
    s.last = t;
    requestAnimationFrame(tick);
  };
  requestAnimationFrame(tick);
};

const rows = [];
const memory = (page) => page.evaluate(() => ({
  wasmBytes: typeof wasm_memory !== 'undefined' ? (wasm_memory?.buffer.byteLength ?? null) : null,
  jsHeapBytes: performance.memory?.usedJSHeapSize ?? null,
}));
async function sample(page, name, shot) {
  // 장면이 자리 잡을 때까지 한 창을 버리고, 다음 두 창을 잰다(게임의 창 ≈ 60프레임).
  const fresh = async () => {
    await page.evaluate(() => { window.knellPerf = null; });
    await page.waitForFunction(() => window.knellPerf, null, { timeout: 120000, polling: 100 });
    return page.evaluate(() => window.knellPerf);
  };
  await fresh();
  const memoryStart = await memory(page);
  await page.evaluate(() => window.__perfReset());
  const a = await fresh();
  const b = await fresh();
  const js = await page.evaluate(() => window.__perfRead());
  const memoryEnd = await memory(page);
  const n = Math.max(js.frames, 1);
  const avg = (k) => (a[k] + b[k]) / 2;
  const row = {
    scene: name,
    tick: avg('tick'), ticks: avg('ticks'), world: avg('world'), ui: avg('ui'), cpu: avg('cpu'), frame: avg('frame'),
    allocs: avg('allocs'), allocKB: avg('alloc_kb'), batches: avg('draws'), verts: avg('verts'), reused: avg('reused'),
    gl: js.draws / n, upKB: js.upKB / n, tex: js.tex / n, progs: js.progs / n, raf: js.gap / n,
    // 0294: 쉬는 동안의 상한을 건 프레임의 몫, 게임 fps, 1초당 우리 코드 ms · WebGL 그리기 · 올린 KB(상한을 걸면 rAF는 그대로 돌고
    // 게임 프레임만 준다 — 프레임당이 아니라 초당으로 견준다).
    uniformCalls: js.frames ? js.uniforms / js.frames : null,
    rafSamples: js.frames, rafP95Ms: js.p95, rafP99Ms: js.p99,
    rafOver33Pct: js.frames ? 100 * js.over33 / js.frames : null,
    memoryStart, memoryEnd,
    paced: avg('paced'), fps: 1000 / Math.max(avg('frame'), 1e-3),
  };
  const secs = Math.max(js.gap, 1) / 1000;
  row.cpuPerSec = row.cpu * row.fps; row.glPerSec = js.draws / secs; row.upKBPerSec = js.upKB / secs;
  rows.push(row);
  console.log(`${name.padEnd(10)} cpu ${row.cpu.toFixed(2).padStart(6)} (tick ${row.tick.toFixed(2)} · world ${row.world.toFixed(2)} · ui ${row.ui.toFixed(2)})`
    + ` frame ${row.frame.toFixed(1).padStart(6)}  gl ${row.gl.toFixed(0).padStart(4)}  up ${row.upKB.toFixed(0).padStart(5)}KB  uniform ${row.uniformCalls?.toFixed(1) ?? "-"}/rAF`
    + `  rAF p95/p99 ${row.rafP95Ms?.toFixed(1) ?? "-"}/${row.rafP99Ms?.toFixed(1) ?? "-"}ms · >33ms ${row.rafOver33Pct?.toFixed(1) ?? "-"}%`
    + `  alloc ${row.allocs.toFixed(0).padStart(5)}/f  reused ${(row.reused * 100).toFixed(0)}%`
    + `  paced ${(row.paced * 100).toFixed(0)}%  fps ${row.fps.toFixed(1)}  cpu/s ${row.cpuPerSec.toFixed(0)}ms  gl/s ${row.glPerSec.toFixed(0)}  up/s ${row.upKBPerSec.toFixed(0)}KB`);
  if (shot) await page.screenshot({ path: path.join(OUT, `perf-${shot}.png`) });
}

// 같은 장면을 옛 길로(깃발 32 — 멈춘 월드도 프레임마다 다시 그린다, 연구소 render.still 0과 같다): 다시 쓴 그림 ↔ 새로 그린 그림을
// 같은 멈춘 월드에서 견준다(스크린숏 둘 — 창의 움직이는 것 말고는 같아야 한다 · 숫자 둘).
async function redrawn(page, name) {
  await page.evaluate(() => { window.knellTestFlags = (window.knellTestFlags | 0) | 32; });
  await sample(page, `${name}-redraw`, `${name}-redraw`);
  await page.evaluate(() => { window.knellTestFlags = (window.knellTestFlags | 0) & ~32; });
}

// 빛나는 것의 빛(0320)의 값: 같은 장면 · 같은 자리에서 연구소 값 render.glow_light만 0으로 두고 한 번 더 잰다. 헤드리스는 소프트웨어 GL이라
// 화소 셰이더의 값이 `frame`(프레임 간격)에 나온다 — `cpu`(우리 코드)는 타깃 넷을 더 그리는 호출만큼만 다르다.
async function noglow(page, kit, name) {
  if (!asked(`${name}-noglow`)) return;
  await kit.dev('Lab(render.glow_light=0)');
  await sample(page, `${name}-noglow`);
  await kit.dev('Lab(render.glow_light=1)');
}
// 불빛 그림자(0321)의 값: `<장면>-noshadow` = render.fire_shadow만 0으로. 곁에 불이 없는 장면은 차이가 없어야 한다(화소마다 일찍 나간다).
async function noshadow(page, kit, name) {
  if (!asked(`${name}-noshadow`)) return;
  await kit.dev('Lab(render.fire_shadow=0)');
  await sample(page, `${name}-noshadow`);
  await kit.dev('Lab(render.fire_shadow=0.7)');
}

// 쉬는 메뉴의 fps 상한(0294): 같은 장면을 상한 없이(깃발 64 — 연구소 render.idle_cap 0과 같다)도 잰다.
async function uncapped(page, name) {
  await page.evaluate(() => { window.knellTestFlags = (window.knellTestFlags | 0) | 64; });
  await sample(page, `${name}-uncapped`);
  await page.evaluate(() => { window.knellTestFlags = (window.knellTestFlags | 0) & ~64; });
}

(async () => {
  fs.mkdirSync(OUT, { recursive: true });
  const server = await sceneKit.serve(DIST, { port: 8153 });
  const browser = await sceneKit.launch();
  const errors = [];
  const open = async () => {
    const ctx = await browser.newContext({ viewport: { width: 1280, height: 720 } });
    const page = await ctx.newPage();
    sceneKit.watch(page, errors);
    await page.addInitScript(PROBE);
    await sceneKit.unhurt(page);
    return { ctx, page, kit: sceneKit(page) };
  };
  {
    const { ctx, page, kit } = await open();
    const { until, dev, press } = kit;
    await page.goto(server.url); await until('Title', '타이틀', 60000);
    if (want('title')) { await page.waitForTimeout(1500); await sample(page, 'title'); }
    // 물(0301): 정원의 못 안 — 수면 덩어리 · 파문이 화면에 든 채로.
    if (want('water')) {
      await dev('Water { works: false }'); await until(/^Play$/, 'Water', 60000); await page.waitForTimeout(2000);
      await sample(page, 'water');
    }
    for (const st of ['Entrance', 'Village', 'Garden', 'Works']) {
      if (!want(st.toLowerCase()) && !(st === 'Garden' && (want('pause') || want('dev')))) continue;
      await dev(st); await until(/^Play$/, st, 60000); await page.waitForTimeout(2000);
      if (want(st.toLowerCase())) { await sample(page, st.toLowerCase()); await noglow(page, kit, st.toLowerCase()); await noshadow(page, kit, st.toLowerCase()); }
      if (st === 'Garden' && want('pause')) {
        // 지역에 들어선 연출 동안은 멈춤이 듣지 않는다 — 열릴 때까지 누른다.
        for (let i = 0; i < 20 && !/host: Pause/.test(await kit.scene()); i++) { await press('Escape'); await page.waitForTimeout(500); }
        await until(/host: Pause/, '멈춤'); await page.waitForTimeout(1500);
        await sample(page, 'pause', 'pause');
        await redrawn(page, 'pause');
        await uncapped(page, 'pause');
        await press('Escape'); await until(/^Play$/, '멈춤 닫기');
      }
      if (st === 'Garden' && want('dev')) {
        await dev('Dev(PerfLine)'); await until('Dev {', '개발 창'); await page.waitForTimeout(1500);
        await sample(page, 'devmenu');
        await press('Escape'); await until(/^Play$/, '개발 창 닫기');
      }
    }
    for (const [row, name] of [['Scenario(Horde)', 'horde20'], ['Scenario(Stress40)', 'stress40'], ['Scenario(Stress80)', 'stress80']]) {
      if (!want(name)) continue;
      await dev(row); await until('Sandbox', row, 60000); await page.waitForTimeout(2000);
      await sample(page, name); await noglow(page, kit, name); await noshadow(page, kit, name);
    }
    await ctx.close();
  }
  // 실전 월드와 렌더를 쓰는 실제 Play. 재현할 장면만 이름으로 골라서 잰다.
  for (const [entry, label] of [['SeatGate', 'seat-gate'], ['Hoard', 'hoard-play'], ['Resonance', 'resonance-play'], ['Inner', 'inner-play'], ['Seat', 'seat-play'], ['Thirst', 'thirst-play'], ['Below', 'below-play']]) {
    if (!asked(label)) continue;
    const { ctx, page, kit } = await open();
    await page.goto(server.url); await kit.until('Title', '타이틀', 60000);
    await kit.dev(entry); await kit.until(/^Play$/, entry, 60000);
    await sample(page, label);
    await kit.until(/^Play$/, entry, 1000);
    await ctx.close();
  }
  if (want('idle')) {
    const ctx = await browser.newContext({ viewport: { width: 480, height: 270 } });
    const page = await ctx.newPage();
    sceneKit.watch(page, errors);
    await page.addInitScript(PROBE);
    await sceneKit.unhurt(page);
    await page.addInitScript(() => { window.knellTestFlags = (window.knellTestFlags | 0) | 8; });
    const kit = sceneKit(page);
    const { until, dev, press } = kit;
    await page.goto(server.url); await until('Title', '타이틀', 60000);
    await dev('Garden'); await until(/^Play$/, 'Garden', 60000); await page.waitForTimeout(2000);
    await sample(page, 'idle-small-play');
    for (let i = 0; i < 20 && !/host: Pause/.test(await kit.scene()); i++) { await press('Escape'); await page.waitForTimeout(500); }
    await until(/host: Pause/, '멈춤'); await page.waitForTimeout(1500);
    await sample(page, 'idle-small', 'idle-small');
    await uncapped(page, 'idle-small');
    await ctx.close();
  }
  if (want('hearth')) {
    const { ctx, page, kit } = await open();
    const { until, press } = kit;
    await page.goto(server.url); await until('Title', '타이틀', 60000);
    await page.evaluate((v) => localStorage.setItem('knell.save.0', v), SEED);
    await page.reload(); await until('Title', '타이틀(다시)', 60000);
    await press('Enter'); await until('Slots', '이어하기 → 슬롯 창');
    await press('Enter'); await until(/^Play/, '슬롯 → 판', 60000); await page.waitForTimeout(2500);
    await press('KeyF'); await until(/host: Hearth/, '화로에서 쉬기'); await page.waitForTimeout(1500);
    await sample(page, 'hearth', 'hearth');
    await redrawn(page, 'hearth');
    await uncapped(page, 'hearth');
    await ctx.close();
  }
  await browser.close(); server.close();
  fs.writeFileSync(path.join(OUT, 'perf.json'), JSON.stringify(rows, null, 1));
  if (errors.length) { console.error('console errors:\n' + errors.join('\n')); process.exit(1); }
  console.log('ok');
})().catch((e) => { console.error(e); process.exit(1); });
