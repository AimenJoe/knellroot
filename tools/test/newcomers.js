// 옛 지역의 새 잡몹(0343 — 0344 등잔 진 잔재 · 0345 천 쓴 것 · 0346 포자 버섯 · 0347 광차 탄 것) 헤드리스 확인 — 종마다 개발 시나리오 하나.
//   cargo build --release --target wasm32-unknown-unknown && sh tools/web/assemble.sh dist && node tools/test/newcomers.js dist shots/newcomers [lamp|shroud|spore|rail|railparry|hermit|roller|eel]
// 종마다: 1) 서 있는 장면(0348부터 제 모델 — 지게와 등잔 · 조각보 천 · 점박이 갓. 그림은 사람이 본다, 여기서는 에러 없이 그려지는지)
//         2) 걸어가 평타를 이어 친다(방랑자는 맞지 않는다) — 등잔은 깨져 웅덩이가 번지고, 천은 두들기면 벗겨진다. 몇 걸음 뒤에는
//            서서 친다(남는 것이 화면에 있게).
//            `wait`인 종(포자 버섯 · 광차 탄 것)은 치지 않고 서서 본다 — 걸어와 부풀고 터져 안개가 남는 것까지 / 레일 밖에서 수레가
//            탄 것을 싣고 오가는 것까지.
//            `shore`(뱀장어): 물가 앞에 서서 패링을 이어 누른다(물에 들어서지 않는다 — 물가가 싸움의 선이다).
//            `parry`(광차 탄 것): 레일 위로 걸어가 수레가 오는 쪽(왼쪽)을 보고 패링(K)을 이어 누른다 — 받아치면 수레가 뒤집히고
//            탄 것이 굴러 나온다(누르는 때는 재지 않는다 — 맞으면 다음 길에 다시).
// 셋째 인자로 하나만 고를 수 있다. 콘솔 에러 · 패닉이 있으면 종료 코드 1. 다른 헤드리스 스크립트와 겹쳐 돌리지 않는다.
const fs = require('fs');
const path = require('path');
const sceneKit = require('./scene');

const DIST = path.resolve(process.argv[2] || 'dist');
const OUT = path.resolve(process.argv[3] || 'shots/newcomers');
const ONLY = process.argv[4] || '';
const PORT = 8145;
const KNOWN_NOISE = [/ReferenceError: register_plugin is not defined/];
// 꼬리표 · 개발 줄 · 그 줄의 화면 이름(i18n/dev.rs).
const MOBS = [
  { tag: 'lamp', dev: 'Scenario(Lamps)', title: '등잔 진 잔재' },
  { tag: 'shroud', dev: 'Scenario(Shroud)', title: '천 쓴 것' },
  { tag: 'spore', dev: 'Scenario(Spores)', title: '포자 버섯', wait: true },
  { tag: 'rail', dev: 'Scenario(Rails)', title: '광차 탄 것', wait: true },
  { tag: 'railparry', dev: 'Scenario(Rails)', title: '광차 탄 것', parry: true },
  // 0349 필드 보스(빌린 몸): 터 안쪽까지 걸어가 깨우고 평타를 이어 친다 — 쓸기 · 숨기(체력 띠가 안 움직인다) · 열린 틈 / 둘레 치기.
  { tag: 'hermit', dev: 'Scenario(Hermit)', title: '집 진 집게', boss: true },
  // 0351 필드 보스(빌린 몸 · 공과 싹은 코드 도형): 걸어가 깨우고 앞에서 평타를 잇는다 — 공이 깎여 깨지고(싹 · 모여드는 이끼먹이 ·
  // 나동그라진 틈) 그 뒤 맨몸의 짧은 돌진. 굴림의 원판 줄 예고 · 차기의 부채꼴이 에러 없이 도는지.
  { tag: 'roller', dev: 'Scenario(Roller)', title: '씨앗 굴리기', boss: true },
  // 0352 · 0353 필드 보스: 물가 앞(물가는 5 m 앞 — 1.1초 걸으면 물가에서 1.5 m쯤)에 서서 패링(K)을 이어 누른다 — 머리가 물에서
  // 솟아 물고(받아치면 물가에 얹힌다) · 꼬리로 쓸고 · 물을 뿜고 · 다시 잠기는 것이 에러 없이 도는지. 그림은 사람이 본다.
  { tag: 'eel', dev: 'Scenario(Eel)', title: '고인 물의 뱀장어', shore: true },
];

let server = null;
async function main() {
  fs.mkdirSync(OUT, { recursive: true });
  server = await sceneKit.serve(DIST, { port: PORT });
  const browser = await sceneKit.launch();
  const errors = [];
  try {
    for (const mob of MOBS.filter((m) => !ONLY || m.tag === ONLY)) {
      const page = await browser.newPage({ viewport: { width: 1280, height: 720 } });
      page.on('console', (m) => { if (m.type() === 'error' && !KNOWN_NOISE.some((k) => k.test(m.text()))) errors.push(`${mob.tag}: ${m.text()}`); });
      page.on('pageerror', (e) => { if (!KNOWN_NOISE.some((k) => k.test(String(e)))) errors.push(`${mob.tag}: ${e}`); });
      const { until, dev, keyboardOnly } = sceneKit(page, 80);
      await sceneKit.unhurt(page);
      const shot = (name) => page.screenshot({ path: path.join(OUT, `${mob.tag}-${name}.png`) });
      await page.goto(`http://localhost:${PORT}/`);
      await until('Title', '타이틀', 60000); await page.waitForTimeout(300);
      await page.locator('#glcanvas').click({ position: { x: 4, y: 4 } });
      await keyboardOnly();
      await dev(mob.dev); await until('Sandbox', mob.title); await page.waitForTimeout(900);
      await shot('0-standing');
      if (mob.wait) {
        // 치지 않고 서서 본다(8초 — 앞의 것이 와서 터지고, 먼 것이 뒤따라 터진다).
        for (let i = 0; i < 20; i++) {
          await page.waitForTimeout(400);
          await shot('f' + String(i).padStart(2, '0'));
        }
      } else if (mob.parry) {
        // 레일(앞 5m) 위로 걸어가 왼쪽(수레가 처음 오는 쪽)을 본 뒤 패링을 이어 누른다(16초 — 수레가 두 번은 지나간다).
        await page.keyboard.down('KeyW'); await page.waitForTimeout(1000); await page.keyboard.up('KeyW');
        await page.keyboard.down('KeyA'); await page.waitForTimeout(80); await page.keyboard.up('KeyA');
        await shot('1-on-rail');
        for (let i = 0; i < 80; i++) {
          await page.keyboard.press('KeyK'); await page.waitForTimeout(200);
          if (i % 4 === 3) await shot('f' + String(i).padStart(2, '0'));
        }
      } else if (mob.shore) {
        await page.keyboard.down('KeyW'); await page.waitForTimeout(1100); await page.keyboard.up('KeyW');
        for (let i = 0; i < 120; i++) {
          await page.keyboard.press('KeyK'); await page.waitForTimeout(200);
          if (i % 3 === 2) await shot('f' + String(i).padStart(3, '0'));
        }
      } else if (mob.boss) {
        // 보스는 11m 앞에 엎드려 있다: 걸어 붙어(2.2초) 서서 평타를 잇는다(24초 — 집게의 숨기가 두 번은 온다 · 씨앗 굴리기의 공이 깨진다).
        await page.keyboard.down('KeyW'); await page.waitForTimeout(2200); await page.keyboard.up('KeyW');
        for (let i = 0; i < 120; i++) {
          await page.keyboard.press('KeyJ'); await page.waitForTimeout(200);
          if (i % 3 === 2) await shot('f' + String(i).padStart(3, '0'));
        }
      } else {
        // 앞(화면 위)으로 몇 걸음 걸으며 평타(J)를 이어 친다 — 그 뒤에는 서서 친다.
        await page.keyboard.down('KeyW');
        for (let i = 0; i < 40; i++) {
          if (i === 5) await page.keyboard.up('KeyW');
          await page.keyboard.press('KeyJ'); await page.waitForTimeout(220);
          if (i % 5 === 4) await shot('f' + String(i).padStart(2, '0'));
        }
      }
      await shot('9-after');
      await page.close();
    }
  } finally {
    await browser.close();
  }
  if (errors.length) { console.log('errors:\n' + errors.join('\n')); process.exitCode = 1; } else { console.log('newcomers ok'); }
}
main().catch((e) => { console.error(e); process.exitCode = 1; }).finally(() => server && server.close());
