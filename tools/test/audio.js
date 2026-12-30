// 음악 · 환경음 시험(0296): 장면마다 맞는 곡 · 환경음이 골라지고, 따로 받는 파일(music/<이름>.mp3)이 다 받아지고 풀리는지.
//   cargo build --release --target wasm32-unknown-unknown && sh tools/web/assemble.sh dist && node tools/test/audio.js dist shots
// 게임이 지금 들리는 것을 페이지에 적는다(개발판 — src/music/player.rs status → window.knellAudio):
//   want · want_ambience = 규칙(src/music.rs choose)이 고른 것, music · ambience = 읽혀서 울리는 것, fire = 화롯불의 크기(0..1),
//   synth = 합성 환경음, paired = 짝(뒤쪽 문지기의 합창 판)이 소리 없이 같이 돈다, stings · sting = 낸 짧은 곡의 수와 마지막 것, vol = [음악 크기, 소리 크기], ready · loading · failed = 파일의 상태.
// 보는 것:
//   1) 타이틀 = 타이틀 곡만 — 그때까지 받은 음악 파일은 title.mp3 하나(첫 받기의 몫).
//   2) 설정의 "음악 크기"를 한 칸 내리면 그 프레임부터 vol[0]이 바뀌고 prefs 칸 42에 적힌다(소리 크기 칸 25는 그대로).
//   3) 성소(이어하기 — 문 앞 화로 곁): 성소의 환경음 · 곡 없음 · 화롯불이 들린다 → 화로 창을 열면 화롯불 가득.
//      문이 열린 기록이라 문지기 곡 둘 · 쓰러진 순간의 짧은 곡을 미리 받는다.
//      화로 곡(0304 — 넷을 돌린다): 화로에 세 번 든다(둘째는 닫자마자 — 앞 곡이 내려가는 동안). 들를 때마다 앞과 다른 곡이 화롯불 가득
//      위에 오르고, 풀려 있는(또는 푸는 중인) 화로 곡은 어느 때에도 하나뿐이다.
//   4) 지역마다(마을 · 정원 · 작업층 · 서막 숲) 제 환경음, 곡 없음, 합성 환경음 꺼짐.
//   5) 문지기: 문 앞에서 문 안으로 걸어 들면 깨어나며 1단계 곡(성소의 환경음은 밑에 남는다).
//   6) 서 있으면 문지기가 쓰러뜨린다 — 짧은 곡 하나(첫째), 싸움 곡은 내려간다.
//      이어 아레나의 문지기 시나리오: 1단계 곡 → 2단계 시나리오(시작하자마자 깨어난다)에서 2단계 곡, 밑은 합성 환경음.
//      뒤쪽 문지기(우물지기 — 한 싸움 안에서 1단계 → 2단계) · 마지막 싸움 · 필드 보스는 저마다 제 곡(0406).
//   7) 받은 음악 파일은 모두 200, 못 읽은 파일 없음, 콘솔 에러 없음.
// 소리가 어떻게 들리는지(크기의 균형 · 고리의 이음매)는 이 시험이 보지 못한다 — 체크리스트 143.
// 개발판 빌드만(`window.knellAudio` · `knellDev`). 다른 헤드리스 스크립트와 겹쳐 돌리지 않는다.
const fs = require('fs');
const path = require('path');
const sceneKit = require('./scene');

const DIST = path.resolve(process.argv[2] || 'dist');
const OUT = path.resolve(process.argv[3] || 'shots');
const KEY = 'knell.save.0';
// 문 앞 쉼터(0)에서 쉰 기록 — hearth.js의 SEED와 같은 꼴(문이 열려 있다 `run.gate=1`).
const SEED = 'v=1\nembers=700\nclears=1\nrun.rest=0\nrun.gate=1\ncharm.owned=shell\ncharm.worn=shell,,\nlv.life=1\nlv.stamina=4\nlv.might=4\ncore.warden=1\nfinds=sanctuary.garb.1,sanctuary.shard.0,sanctuary.stone.0,village.stone.0\ngarb.worn=bark\nmigrated.v04=1\nweapon=sword\n';

async function main() {
  fs.mkdirSync(OUT, { recursive: true });
  const srv = await sceneKit.serve(DIST);
  const browser = await sceneKit.launch(['--autoplay-policy=no-user-gesture-required']);
  const page = await browser.newPage({ viewport: { width: 960, height: 540 } });
  const errors = [];
  sceneKit.watch(page, errors);
  const fail = (msg) => { console.error('FAIL ' + msg); process.exitCode = 1; };
  const ok = (cond, msg) => { if (!cond) fail(msg); return cond; };
  // 받은 음악 파일(이름 → 상태 · 바이트).
  const got = new Map();
  page.on('response', async (res) => {
    const m = res.url().match(/\/music\/([a-z0-9_]+)\.mp3$/);
    if (!m) return;
    let bytes = 0;
    try { bytes = (await res.body()).length; } catch (e) { /* 캐시에서 온 응답 */ }
    got.set(m[1], { status: res.status(), bytes });
  });
  const { until, press, dev } = sceneKit(page, 60);
  await sceneKit.cheap(page);
  const audio = () => page.evaluate(() => window.knellAudio || null);
  // 조건이 될 때까지(게임이 바뀔 때만 적는다) — 못 오면 지금 적힌 것을 말하며 실패.
  const hear = async (what, cond, ms = 45000) => {
    try {
      await page.waitForFunction(`(() => { const a = window.knellAudio; return !!a && (${cond}); })()`, null, { timeout: ms, polling: 100 });
      return true;
    } catch (e) {
      fail(`${what}: (${cond}) — 지금 ${JSON.stringify(await audio())}`);
      return false;
    }
  };
  const ready = () => page.waitForFunction(() => !document.getElementById('knell-load'), null, { timeout: 60000 });

  await page.goto(srv.url);
  await ready();
  await page.evaluate(([k, v]) => localStorage.setItem(k, v), [KEY, SEED]);
  await page.reload();
  await ready();
  await page.locator('#glcanvas').click({ position: { x: 4, y: 4 } });
  await until('Title', '타이틀', 60000);

  // 1) 타이틀.
  await hear('타이틀 곡', `a.want === 'title' && a.music === 'title'`);
  let a = await audio();
  ok(a.want_ambience === null && a.ambience === null && !a.synth && a.fire === 0, `타이틀은 곡만 ${JSON.stringify(a)}`);
  ok(got.size === 1 && got.has('title'), `타이틀까지 받은 음악 파일은 title.mp3 하나 — ${JSON.stringify([...got.keys()])}`);
  const first = got.get('title') || { bytes: 0 };
  await page.screenshot({ path: path.join(OUT, 'audio-title.png') });

  // 2) 음악 크기: 타이틀(이어하기 · 시작하기 · 설정 · 개발) → 설정 → 위로 아홉(조작 · 크레딧(0303) · 조준 표시 · 커서 쉼 · 마우스 조준 · 시점 자동 회전 · 세로 · 가로 민감도 · 음악 크기).
  const pref = (i) => page.evaluate((k) => localStorage.getItem('knell.pref.' + k), i);
  await press('ArrowDown', 2); await press('Enter'); await until('Settings { host: Title', '타이틀 → 설정');
  const before = a.vol;
  await press('ArrowUp', 9);
  await press('ArrowLeft');
  await hear('음악 크기를 한 칸 내림', `Math.abs(a.vol[0] - ${before[0] - 0.1}) < 0.01 && a.vol[1] === ${before[1]}`, 10000);
  ok(await pref(42) === String(Math.round(before[0] * 10) - 1 + 1), `prefs 칸 42 = 음악 크기 + 1 — ${await pref(42)}`);
  ok(await pref(25) === String(Math.round(before[1] * 10) + 1), `소리 크기 칸(25)은 그대로 — ${await pref(25)}`);
  await page.screenshot({ path: path.join(OUT, 'audio-settings.png') });
  await press('ArrowRight');
  await hear('음악 크기를 되돌림', `Math.abs(a.vol[0] - ${before[0]}) < 0.01`, 10000);
  // 2b) 크레딧(0392 걸음 7): 음악 크기에서 아래로 일곱 = 만든 이들 → 고르면 크레딧. 곡 하나(화로 곡 Midvinter — 새 파일 없음)만 울리고
  // 타이틀 곡은 내려간다. 건너뛰면 설정으로 돌아와 타이틀 곡이 다시 오르고, 크레딧의 곡은 놓인다(풀어 둔 화로 곡은 뒤의 화로에서 하나뿐).
  await press('ArrowDown', 7); await press('Enter'); await until('Credits { then: Back }', '만든 이들 → 크레딧');
  await hear('크레딧의 곡', `a.want === 'hearth_midvinter' && a.music === 'hearth_midvinter' && a.want_ambience === null && a.ambience === null && !a.synth && a.fire === 0`, 60000);
  await page.screenshot({ path: path.join(OUT, 'audio-credits.png') });
  await press('Escape'); await until('Settings { host: Title', '크레딧 건너뛰기 → 설정');
  await hear('타이틀 곡이 돌아오고 크레딧의 곡은 놓인다', `a.want === 'title' && a.music === 'title' && !a.ready.includes('hearth_midvinter') && !a.loading.includes('hearth_midvinter')`);
  await press('Escape'); await until('Title', '설정 → 타이틀');
  await press('ArrowUp', 2);

  // 3) 성소: 이어하기 → 슬롯 → 판(문 앞 화로 곁).
  await press('Enter'); await until('Slots', '이어하기 → 슬롯 창');
  await press('Enter'); await until('Play', '슬롯 → 판');
  await hear('성소의 환경음', `a.want_ambience === 'amb_sanctuary' && a.ambience === 'amb_sanctuary' && a.want === null && !a.synth`);
  await hear('타이틀 곡이 내려간다', `a.music === null && !a.ready.includes('title')`);
  await hear('화로 곁의 화롯불', `a.fire > 0 && a.ready.includes('amb_fire')`);
  await hear('문이 열린 기록: 문지기 곡을 미리 받는다', `['gate_one', 'gate_two', 'sting_gate_down', 'sting_fall_0'].every((t) => a.ready.includes(t))`, 60000);
  // 풀려 있는 화로 곡의 수를 50ms마다 잰다(0304 — 한 번에 하나).
  await page.evaluate(() => {
    window.__hearthMax = 0;
    setInterval(() => {
      const a = window.knellAudio;
      if (!a) return;
      const n = new Set(a.ready.concat(a.loading).filter((t) => t.startsWith('hearth_'))).size;
      window.__hearthMax = Math.max(window.__hearthMax, n);
    }, 50);
  });
  // 0303 · 0304: 화로 곡이 화롯불 위에 — 창을 열 때 받는다(미리 쥐지 않는다). 들를 때마다 다음 곡.
  const pieces = [];
  for (let visit = 0; visit < 3; visit++) {
    await press('KeyF'); await until(/host: Hearth/, `화로에서 쉬기(${visit + 1}번째)`);
    const prev = pieces.length ? `'${pieces[pieces.length - 1]}'` : 'null';
    await hear(`화로 창이 열리면 화롯불 가득 · 앞과 다른 화로 곡(${visit + 1}번째)`,
      `a.fire === 1 && /^hearth_/.test(a.want) && a.want !== ${prev} && a.music === a.want && a.ambience === 'amb_sanctuary'`, 60000);
    pieces.push((await audio()).music);
    await page.screenshot({ path: path.join(OUT, `audio-hearth-${visit + 1}.png`) });
    // 창이 열려 있는 동안은 같은 곡(고리로 돈다).
    await page.waitForTimeout(1500);
    a = await audio();
    ok(a.music === pieces[visit] && a.fire === 1, `창이 열려 있는 동안 같은 곡 · 화롯불 가득 — ${JSON.stringify(a)}`);
    await press('Escape'); await until('Play', '화로 창 닫기');
    // 둘째 들름은 닫자마자(앞 곡이 내려가는 동안 — 다음 곡은 앞 곡을 놓은 뒤에 읽는다), 셋째는 앞 곡이 놓인 뒤에.
    if (visit === 1) await hear('닫은 화로 곡을 놓는다', `!a.ready.some((t) => t.startsWith('hearth_'))`, 15000);
  }
  ok(new Set(pieces).size >= 2 && pieces[0] !== pieces[1] && pieces[1] !== pieces[2], `들를 때마다 다른 곡 — ${JSON.stringify(pieces)}`);
  const hearthMax = await page.evaluate(() => window.__hearthMax);
  ok(hearthMax === 1, `풀려 있는 화로 곡은 한 번에 하나 — 가장 많을 때 ${hearthMax}`);
  console.log(`audio: hearth visits ${JSON.stringify(pieces)} · most hearth pieces held at once ${hearthMax}`);

  // 4) 지역마다.
  for (const [cmd, amb] of [['Village', 'amb_village'], ['Garden', 'amb_garden'], ['Works', 'amb_workings'], ['Resonance', 'amb_resonance'], ['Inner', 'amb_inner'], ['Seat', 'amb_seat'], ['Thirst', 'amb_thirst'], ['Below', 'amb_below'], ['Prologue', 'amb_forest'], ['Entrance', 'amb_sanctuary']]) {
    await dev(cmd); await until('Play', `개발 명령 ${cmd}`);
    await hear(`${cmd}의 환경음`, `a.want_ambience === '${amb}' && a.ambience === '${amb}' && a.want === null && !a.synth`);
  }
  // 서막 숲에는 화로가 없다 — 성소 어귀로 돌아온 지금 숲의 고리는 내려갔다.
  await hear('지난 지역의 고리를 놓는다', `!a.ready.includes('amb_forest') && !a.ready.includes('amb_village')`);
  await hear('화로 창을 닫은 뒤 화로 곡을 놓는다', `!a.ready.some((t) => t.startsWith('hearth_'))`);

  // 5) 문지기(판 위에서): 문 앞 → 곡 둘을 미리 받는다 → 문 안으로 걸어 들면 깨어나며 1단계 곡. 성소의 환경음은 밑에 남는다.
  await dev('Gate'); await until('Play', '개발 명령 Gate');
  await hear('문 앞: 문지기 곡을 미리 받는다', `['gate_one', 'gate_two', 'sting_gate_down'].every((t) => a.ready.includes(t)) && a.want === null`, 60000);
  await page.keyboard.down('KeyW'); await page.waitForTimeout(2500); await page.keyboard.up('KeyW');
  await hear('문지기가 깨어나면 1단계 곡', `a.want === 'gate_one' && a.music === 'gate_one' && a.ambience === 'amb_sanctuary' && !a.synth`);
  await page.screenshot({ path: path.join(OUT, 'audio-gate-one.png') });
  // 6) 쓰러짐: 서 있으면 문지기가 쓰러뜨린다 — 짧은 곡 하나(첫 쓰러짐 = 셋 가운데 첫째), 싸움 곡은 내려간다.
  const stings0 = (await audio()).stings;
  await hear('쓰러지면 짧은 곡 · 싸움 곡은 내려간다', `a.stings === ${stings0 + 1} && a.sting === 'sting_fall_0' && a.want === null`, 240000);
  await page.screenshot({ path: path.join(OUT, 'audio-fall.png') });
  // 아레나의 문지기 시나리오: 1단계 → 2단계 시나리오(시작하자마자 깨어난다)에서 2단계 곡. 밑은 합성 환경음.
  await dev('Scenario(Boss)'); await until('Sandbox', '문지기 시나리오');
  await hear('아레나: 1단계 곡 · 합성 환경음', `a.want === 'gate_one' && a.music === 'gate_one' && a.synth && a.want_ambience === null`);
  await dev('Scenario(WardenTwo)'); await until('Sandbox', '문지기 2단계 시나리오');
  await hear('문지기 2단계 곡', `a.want === 'gate_two' && a.music === 'gate_two'`);
  await page.screenshot({ path: path.join(OUT, 'audio-gate-two.png') });
  // 보스전 곡(0406): 뒤쪽 문지기는 제 짝 — 1단계 동안 합창 있는 판도 읽혀 있다. 마지막 싸움은 단계가 바뀌어도 한 곡. 필드 보스는 깨어 있는 동안 북.
  await dev('Scenario(Wellkeeper)'); await until('Sandbox', '우물지기 시나리오');
  await hear('우물지기 1단계: 합창 없는 판', `a.want === 'deep_one' && a.music === 'deep_one' && a.ready.includes('deep_two')`, 60000);
  // 0406 보탬: 합창 판이 곡과 같은 프레임에 시작해 소리 없이 같이 돈다 · 2단계의 외침을 미리 읽어 둔다.
  await hear('우물지기 1단계: 합창 판이 같이 돌고 외침이 읽혀 있다', `a.paired && a.ready.includes('sting_choir')`, 10000);
  // 같은 싸움 안에서 넘어간다(#183 QA): 판을 새로 열지 않고 체력만 반으로 — 다음 틱에 우물지기가 제 규칙으로 2단계가 된다.
  const shouts = (await audio()).stings;
  await dev('Half');
  await hear('같은 싸움에서 2단계: 합창 있는 판', `a.want === 'deep_two' && a.music === 'deep_two'`);
  await hear('넘어온 순간의 외침 하나', `a.stings === ${shouts + 1} && a.sting === 'sting_choir'`, 10000);
  await page.waitForTimeout(3000);
  a = await audio();
  ok(a.stings === shouts + 1 && a.music === 'deep_two', `외침은 한 번뿐이고 곡은 그대로 — ${JSON.stringify(a)}`);
  await dev('Scenario(Holdfast)'); await until('Sandbox', '놓지 못한 실 시나리오');
  await hear('마지막 싸움의 곡', `a.want === 'last_fight' && a.music === 'last_fight' && !a.ready.includes('deep_two')`, 60000);
  await dev('Scenario(HoldfastTwo)'); await until('Sandbox', '놓지 못한 실 2단계 시나리오');
  await hear('마지막 싸움은 2단계에도 같은 곡', `a.want === 'last_fight' && a.music === 'last_fight'`);
  await dev('Scenario(StagTwo)'); await until('Sandbox', '필드 보스 시나리오');
  await hear('필드 보스와 싸우는 동안 북', `a.want === 'field_fight' && a.music === 'field_fight'`, 60000);
  await hear('읽기가 다 끝나고, 아레나에서는 지역의 고리를 놓는다', `a.loading.length === 0 && !a.ready.includes('amb_sanctuary')`, 30000);

  // 7) 받은 파일 · 못 읽은 파일 · 콘솔.
  a = await audio();
  const bad = [...got].filter(([, r]) => r.status !== 200);
  ok(bad.length === 0, `음악 파일 응답 ${JSON.stringify(bad)}`);
  ok(a.failed.length === 0, `못 읽은 파일 ${JSON.stringify(a.failed)}`);
  const want = ['title', 'gate_one', 'gate_two', 'deep_one', 'deep_two', 'last_fight', 'field_fight', 'sting_fall_0', 'sting_gate_down', 'sting_choir', 'amb_sanctuary', 'amb_forest', 'amb_village', 'amb_garden', 'amb_workings', 'amb_resonance', 'amb_inner', 'amb_seat', 'amb_thirst', 'amb_below', 'amb_fire', 'amb_water'];
  const missing = want.concat(pieces).filter((t) => !got.has(t));
  ok(missing.length === 0, `받지 않은 파일 ${JSON.stringify(missing)}`);
  if (errors.length) fail(`콘솔 에러 ${JSON.stringify(errors)}`);
  const total = [...got.values()].reduce((s, r) => s + r.bytes, 0);
  console.log(`audio: title ${(first.bytes / 1e6).toFixed(2)}MB first · ${got.size} files ${(total / 1e6).toFixed(2)}MB in all · last ${JSON.stringify(a)}`);
  await browser.close(); srv.close();
}
main().catch((e) => { console.error(e); process.exit(1); });
