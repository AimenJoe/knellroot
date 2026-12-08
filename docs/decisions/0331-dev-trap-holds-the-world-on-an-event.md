# 0330 — 덫: 사건이 나면 월드를 세운다(개발판)

- 날짜: 2026-12-08
- 상태: 채택(개발판 전용 — 운영판에는 코드가 없다)
- 바탕: 0141(F6 — 한 프레임 = 한 틱) · 0278 R13(이름 있는 개발 명령 `window.knellDev`) ·
  KB `reference/rendering/path-of-exile-renderer-sannikov.md` 7절("이 적이 죽으면 멈춰라" 덫 — 재현하지 않고 그 자리에서 본다)

## 왜
0329의 싸움의 빛을 판정하려고 켬/끔을 찍었는데 **두 그림의 틱이 달랐다**: F6은 월드를 멈추지 않아 탄이 그 사이 40화소를 갔고, 바닥이 밝아졌는지
탄이 옮겨 갔는지 가릴 수 없었다(0320 안내에도 "두 그림은 몇 틱 떨어져 있다"고 적어 두었던 한계). PoE의 덫은 바로 이것을 푼다 — 사건이 난 그
틱에 세계를 세우고, 선 세계를 여러 눈으로 본다.

## 지은 것
- 규칙(`app/trap.rs` `Trap` — 순수 · 시험): `set(이름)`은 사건의 갈래 이름(`Hit` · `Cast` · `EnemyDown` … — `Event::variant`, 표본
  `Event::samples`에서 안다)만 받는다(오타는 콘솔 에러 — 조용히 아무것도 안 잡는 덫이 되지 않게). `watch(이번 틱의 사건)`이 걸리면 `held`.
  덫은 놓인 채 남는다(풀고 가면 다음 것에 또 걸린다).
- 세우기(`App::frame`): `held`면 틱이 돌지 않는다 — **그림과 개발 명령은 프레임마다 그대로 돈다**(연구소 값을 바꾸면 선 세계가 새 값으로 그려진다).
  세운 동안 **F6 = 꼭 한 틱**, 멈춤 · 뒤로 키 = 풀기.
- 명령(`App::dev_command`): `Hold(1)` · `Hold(0)` · `Trap(Cast)` · `Trap()`(걷기). 웹은 브라우저 콘솔 `knellDev("Trap(Hit)")`, PC는
  `KNELL_BOOT=…,Trap(Hit)`.
- 걸린 틱은 끝까지 돈다(소리 · 이펙트 · 흔들림이 나온 뒤 다음 프레임부터 선다) — 사건의 첫 그림을 본다.

## 쓰는 법(헤드리스)
```js
await kit.dev('Trap(Cast)'); await p.keyboard.press('KeyU');   // 탄이 나가는 틱에 선다
await kit.dev('Trap()');
for (let k = 0; k < 6; k++) { await p.keyboard.press('F6'); await kit.frames(2); }   // 여섯 틱 넘긴다
await kit.dev('Lab(render.fight_light=1)'); await kit.frames(3); await p.screenshot(…);   // 같은 틱의 켬
await kit.dev('Lab(render.fight_light=0)'); await kit.frames(3); await p.screenshot(…);   // 같은 틱의 끔
```
두 그림의 차는 그 값이 바꾼 화소뿐이다(0329에서 이렇게 봤다).

## 하지 않은 것
- "이 적이 …"처럼 **대상을 겨눈** 덫(사건의 이름만 본다) · 조건식. 필요해지면 `Trap`에 술어를 더한다.
- 화면의 덫 표시(걸렸다는 것은 콘솔 한 줄로만 안다).
- 화면을 찍어 그 화소를 그린 것을 층마다 고르는 도구(PoE의 여러 겹 고르기) — 우리 그림은 배치가 적고 층이 얕아 아직 쓸 자리가 없다.
