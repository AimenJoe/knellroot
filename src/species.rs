//! 적 종류 표(0019, nail 0021과 같은 꼴). 새 적 = 표 한 줄 + (새 행동이면) `enemy.rs`의 수 하나 + 모델 하나.
//! 종류별 수치는 여기 한 곳(손맛 공통 값은 `tuning.rs`). 컨셉: 뿌리의 잔재(근접·느림·수로 압박) → 가시짐승(돌진) →
//! 첫 보스 잠들지 않는 문지기(내려치기·돌진·뿌리 파동, 체력 반 아래 핵이 밝아지며 빨라짐) — `docs/concept.md`.
use crate::i18n::{Strings, Tr};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Husk,
    Thorn,
    Warden,
    /// 등딱지짐승(0116 이름, 0120): 앞을 등딱지로 막는다.
    Shell,
    /// 꼬투리(0116 이름, 0120): 멀리서 바닥에 예고를 심는다.
    Pod,
    /// 깨진 종지기(0116 이름, 0125 — 둘째 문지기): 울림 고리·종 조각·종 끌기 돌진.
    Bellkeeper,
    /// 이끼먹이(0185 — 비적대 생명체 한 종): 젖은 바닥에서 이끼를 뜯고, 다가오면 바위 틈 쪽으로 달아난다. 치지 않는다.
    Mossgrazer,
    /// 이끼 덮인 문지기(0185 — 셋째 문지기, 설계 내부 작업명 "문턱지기"): 쓸기·껍질 받기·틈새 돌진.
    Mossward,
    /// 넷째 문지기(0208 — 작업층 권양기 갱도, 이름은 후보에서 고른다: 내부 이름 "감독", 기록 `core.overseer`): 사슬 휘두르기·
    /// 갈고리 끌기·추 떨어뜨리기, 2단계 레일 수레, 3단계 사슬이 끊겨 쫓는다(S4-5). 회색 박스(S4-1)는 이끼 덮인 문지기의 수를 빌린다.
    Overseer,
    /// 되풀이꾼(0208 — 작업층의 재활동체, 곡괭이): 같은 박자로 세 번 내려찍기를 되풀이한다(연속 공격 늘, 지연·빠름 없음 —
    /// 패링하면 박자가 끊긴다). 일부(`docile` 자리)는 끝까지 벽만 판다.
    Repeater,
    /// 등짐꾼(0208 — 작업층의 재활동체, 짐 진 몸): 짐을 앞세워 곧게 밀고 온다(띠 예고 — 레일 수레와 같은 꼴). 느리고 무겁다.
    Packbearer,
    /// 고요한 사슴(0270 D — 성소의 필드 보스): 길에서 벗어난 터에 엎드려 기다린다. 뿔 쓸기·돌진·내려 딛기. 문지기가 아니다
    /// (문·핵과 상관없다 — `field`).
    Stag,
    /// 등잔 진 잔재(0344 — 성소의 새 잡몹): 잔재의 수 그대로 — 쓰러지면 등의 등잔이 깨져 그 자리에 잔불 웅덩이가 남는다
    /// (`World::pools` — 방랑자도 적도 태운다). "어디서 쓰러뜨리나"를 묻는다.
    Lampbearer,
    /// 천 쓴 것(0345): 꿰맨 천을 뒤집어쓴 잔재 — 앞에서 온 평타 · 탄은 천이 먹는다(자세만 깎인다), 자세가 깨지면 천이 벗겨진다.
    Shrouded,
    /// 포자 버섯(0346 — 잔뿌리의 정원): 걸어 다니는 버섯. 다가와 부풀다 터진다 — 몸은 사라지고 그 자리에 포자 안개가 남는다
    /// (`World::clouds` — 피해는 없다, 안개에 든 것은 락온에 잡히지 않는다). 터지기 전에 쓰러뜨리면 안개도 없고 잔불을 떨군다.
    Sporecap,
    /// 광차 탄 것(0347 — 닳은 작업층): 레일 수레에 올라탄 되풀이꾼. 타고 있는 동안은 제 발로 아무것도 하지 않는다 — 수레가 박자대로
    /// 레일을 오가며 친다(`world/cart` — `Cart::rider`). 휘청이면(수레를 받아치거나 · 강타 · 자세 깨짐) 수레가 뒤집혀 굴러 나오고,
    /// 그 뒤로는 되풀이꾼과 같다. "레일 위에 서 있나"를 묻는다.
    Cartrider,
    /// 집 진 집게(0349 — 떠난 마을의 필드 보스): 무너진 지붕 한 채를 등에 진 큰 집게. 집게발 쓸기 · 지붕 조각 던지기 · 셋째마다
    /// 집 속에 숨는다(숨은 동안은 체력이 안 깎이고 자세만 — 자세가 깨지면 집이 들린다). "숨은 것을 어떻게 여나"를 묻는다.
    Hermit,
    /// 씨앗 굴리기(0351 — 잔뿌리의 정원의 필드 보스): 제 몸보다 큰 씨앗 공을 앞세워 굴리는 큰 쇠똥구리. 공을 앞세운 긴 돌진(못
    /// 받는다 — 비킨다, 벽에 박히면 길게 멈춘다) · 붙으면 뒷발 차기. 앞에서 든 타는 공이 받고 옆 · 뒤에서 든 타만 몸에 든다. 공이
    /// 깨지면 그 자리에 싹이 트고 이끼먹이가 모여들며, 빨라져 짧은 돌진을 잇는다. "무엇을 먼저 치나"를 묻는다.
    Roller,
    /// 고인 물의 뱀장어(0352 — 갱도의 필드 보스): 배수장 곁 고인 웅덩이에 잠겨 사는 긴 것. 잠긴 동안은 맞지 않고 수면의 물결만
    /// 자리를 알린다. 물가의 방랑자에게 머리를 내밀어 물고(받아치면 머리가 물가에 얹힌다 — 치는 때), 꼬리로 물가를 쓸고(물러난다),
    /// 셋째마다 물을 뿜는다(원판 셋). 물에서 멀리 서면 나오지 않는다. "어디에 서나"를 묻는다 — 물가가 싸움의 선이다.
    Eel,
    /// 다섯째 문지기(0384 — 울림이 머무는 곳의 둘째 종의 자리, 가칭 "줄을 쥔 몸", 기록 `core.rope`): 늘어진 종줄을 쥐고, 당기면 땅이
    /// 울리고 싸움터의 울림판이 함께 운다(2단계는 두 번 당기고 되울림). 회색 박스(0384 9절 2)는 깨진 종지기의 수와 몸을 빌린다.
    Ropeholder,
    /// 떨림벌레(0384 — 울림이 머무는 곳의 잡몹): 울림판 곁에 붙어 사는 낮은 벌레. 혼자서는 느리게 기어 다가올 뿐 — 들리는
    /// 종소리(판의 예고 소리 · 되울림)에 맞춰 제 둘레를 친다(`Behavior::Tremor`). "박자가 언제인가"를 묻는다.
    Tremor,
    /// 줄 매달이(0384 — 울림이 머무는 곳의 잡몹): 천장의 삼베 줄에 매달린 몸. 아래를 지나는 방랑자에게 내려와 붙잡아 들어 올린다
    /// (`Behavior::Hanger`). 받아치면 줄이 끊겨 떨어지고, 그 뒤로는 땅의 적이다. "위를 보았나"를 묻는다.
    Hanger,
    /// 소리 삼키는 달팽이(0384 — 울림이 머무는 곳의 필드 보스): 회랑 서쪽 곁방의 울림판 위에 앉은 큰 달팽이. 앉은 판이 뜨는 것을
    /// 삼키고(판이 들지 않는다) 그만큼 차올라, 차면 둘레로 고리를 내뱉는다. 판 위에서는 단단하고, 판 밖에서는 느리고 무르다
    /// (`Behavior::Snail`). "어디서 싸우나"를 묻는다 — 판에서 끌어내어 친다.
    Snail,
    /// 여섯째 문지기(0386 — 뿌리의 안쪽의 쥔 것의 자리, "쥔 것", 기록 `core.grasp`): 싸움터 한가운데 바닥에서 솟은 큰 뿌리의 손.
    /// 손가락 다섯(마디 다섯)이 싸움터의 뿌리줄을 쥐고 당긴다 — 손가락 마디를 닳게 할 때마다 손가락이 펴진다(0386 7절 · 9절 4,
    /// `Behavior::Grasp`). 몸은 제 것(0387 `grasp.glb`).
    Grasp,
    /// 엮인 잔재(0386 6절 — 뿌리의 안쪽의 잡몹): 잔재 셋이 뿌리 끈으로 엮여 한 줄로 움직인다 — 가운데가 이끌고 양끝이 그 옆을 따른다
    /// (`Behavior::Bound`, 지도의 표지 하나에 셋 — `World::spawn_bound`). 하나가 쓰러지면 엮임이 풀려 나머지는 따로 쫓고, 가운데가
    /// 먼저 쓰러지면 양끝이 휘청인다. "어느 것부터"를 묻는다.
    Bound,
    /// 뿌리 손(0386 6절 — 뿌리의 안쪽의 잡몹): 바닥에 묻힌 손. 걷지도 끌리지도 않는다 — 곁을 지나는 방랑자를 원판 예고 뒤 붙잡는다
    /// (`Behavior::Hand`). 받아치면 땅속으로 들어가 한동안 못 나온다. "어디를 지나나"를 묻는다.
    RootHand,
    /// 뿌리 뜯는 굴벌레(0386 7절 · 9절 5 — 뿌리의 안쪽의 필드 보스): 회랑 서쪽 곁방의 바닥에 굴이 여럿 난 방. 한 굴로 들어가 다른
    /// 굴에서 나온다 — 땅속 동안은 맞지 않고, 나올 굴에 흙이 솟는다(`Behavior::Borer`). "어디서 나오나"를 묻는다. 이기면 그것이 판
    /// 굴 하나가 지름길로 남는다(`StageRun::tunnel`).
    Borer,
    /// 뿌리 들쥐(0386 6절 — 뿌리의 안쪽의 생명체, 비적대): 뿌리줄 위를 오가는 작은 것. 덤비지 않는다 — 줄이 끌기 조금 전에 줄 밖으로
    /// 뛰어 비켰다가 끌림이 지나면 돌아온다(`Behavior::Scurry` — 예고를 알려 주는 몸짓). 도감에만 든다.
    RootRat,
    /// 일곱째 문지기(0388 — 빈 자리, "다시 맺힌 매듭", 기록 `core.knot`): 빈 돌자리 둘레에 다시 맺힌 큰 실의 매듭 셋(`Behavior::Knot`
    /// — 0388 7절 · 9절 4). 한 종에 몸 둘: 빈 자리(`Enemy::strand`가 없다 — 싸움을 이끄는 몸, 맞지 않는다)와 매듭 셋(`strand` 0 ~ 2 —
    /// 락온되는 적). 첫 매듭이 끊긴 순간이 2단계, 셋이 다 끊기면 풀린다(쓰러짐이 아니다).
    Knot,
    /// 실 감긴 잔재(0388 6절 — 빈 자리의 잡몹): 머리 위 높은 곳에서 내려온 실 한 가닥에 매달려 조종되는 듯 움직이는 잔재. 바닥에 그
    /// 실의 매듭 하나가 몸 뒤를 따라다닌다 — 몸은 단단하고(받는 피해 반 · 휘청하지 않는다), 매듭을 끊으면 바로 쓰러진다
    /// (`Behavior::Strung`). "줄을 노린다"를 묻는다.
    Strung,
    /// 모으는 것(0388 6절 — 빈 자리의 잡몹): 쓰러진 적의 자리로 가서 실을 끌어모아 되세운다(`Behavior::Gather`). 빠르고 무르다.
    /// "먼저 쳐야 하는 적"을 묻는다.
    Gatherer,
    /// 실 먹는 좀벌레(0388 7절 · 9절 5 — 빈 자리의 필드 보스): 회랑 서쪽 곁방, 엉킨 다리의 터. 다리 위를 기어 다니며 실을 갉는다 —
    /// 지나간 다리는 가늘어지고, 방랑자가 가는 다리 위에 서면 흔들리다 내려앉는다(`Behavior::Moth`). "어느 다리에 서나"를 묻는다.
    Moth,
    /// 실 거미(0388 6절 — 빈 자리의 생명체, 비적대): 실벽 · 다리 위를 오가는 작은 것. 덤비지 않는다 — 매듭이 끊겨 실이 예고를
    /// 시작하면 실을 타고 위로 올라가 사라졌다가, 쓰러진 벽 · 새로 누운 다리 위로 내려온다(`Behavior::Climb`). 도감에만 든다.
    ThreadSpider,
    /// 여덟째 문지기 마른 우물지기(0390 7절 — 목마른 뿌리, 기록 `core.well`): 말라붙은 우물 곁에서 빈 양동이를 나르기를 되풀이하는 큰 몸.
    /// 물길이 흐르면 길으러 가고, 2단계에는 우물의 뿌리에 붙잡힌다(`enemy/bucket.rs` · `world/well.rs`).
    Wellkeeper,
    /// 먼지 잔재(0390 6절 — 목마른 뿌리의 잡몹): 바싹 마른 몸의 잔재. 맞을 때마다 먼지가 일어 둘레를 잠깐 가린다 — 물길 위에서는 일지
    /// 않는다(`Behavior::Dusty`). "어디서 치나"를 묻는다.
    DustHusk,
    /// 물 찾는 뿌리벌레(0390 6절 — 목마른 뿌리의 잡몹): 흐르는 물이 가까우면 방랑자를 두고 물로 간다. 다 마시면 부풀어 느리고 단단해진다
    /// (`Behavior::Thirsty`). "어느 쪽에 물을 둘까, 마시기 전에 칠까"를 묻는다.
    Grub,
    /// 수액 찾는 사슴벌레(0390 7절 — 목마른 뿌리의 필드 보스): 갈라진 물길 서쪽 곁방에서 마른 뿌리 기둥을 큰턱으로 뜯는 큰 벌레
    /// (`Behavior::Beetle`). "어느 기둥 앞에 서나"를 묻는다.
    Beetle,
    /// 물 나르는 작은 것(0390 6절 — 목마른 뿌리의 생명체, 비적대): 물이 흐를 때만 나와 물방울을 이고 물가를 오간다. 물이 마르면 틈으로
    /// 들어간다(`Behavior::Climb` — 길이 물가다). 도감에만 든다.
    WaterBearer,
    /// 아홉째 문지기 놓지 못한 실(0392 5절 — 뿌리 아래, 기록 `core.hold`, 이름은 가칭 — 설문 175-7). 싸움터 한가운데 박힌 곧은
    /// 뿌리와 그 둘레에서 바닥을 쥔 마디 넷 — 띠는 체력이 아니라 쥔 정도다(`Behavior::Holdfast`, 규칙은 `world/hold.rs`). 몸은 아직
    /// 빌린 것이다(제 몸은 0392 9절 10).
    Holdfast,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Behavior {
    /// 다가와 예고(둘레 원판) 뒤 내려친다.
    Melee,
    /// 거리를 두고 예고(앞으로 곧은 띠) 뒤 곧게 돌진한다.
    Charger,
    /// 문지기: 가까우면 내려치기(부채꼴), 멀면 돌진, 세 번째마다 뿌리 파동(퍼지는 고리). 체력 반 아래 빨라짐.
    Warden,
    /// 심기(꼬투리, 0120): `plant_range` 안이면 플레이어 자리에 원판 예고를 심고(끝 = 판정), 너무 가까우면(`retreat`) 깡충 물러난다.
    Planter,
    /// 풀 뜯기(이끼먹이, 0185): 공격이 없다. 제자리 둘레에서 뜯고, 방랑자가 `GRAZE_FLEE_R` 안이면 반대쪽으로 달아나고(제자리에서
    /// `GRAZE_LEASH`까지), 멀어지면 돌아온다. 락온·알아차림에 잡히지 않는다.
    Grazer,
    /// 깨진 종지기(0125): 가까우면 땅을 쳐 울림 고리(`rings`겹 — 사이에 서거나 뛰어넘는다), 멀면 종 조각 부채꼴(`shards`개 —
    /// 패링하면 되돌아가 종지기를 깎는다)과 종 끌기 돌진을 번갈아. 체력 반 아래 고리·조각이 하나·둘 는다.
    Bellkeeper,
    /// 마른 우물지기(0390 7절): 붙으면 양동이 휘두르기(부채꼴 — 받아친다)와 내려찍기(고리 — 넘는다)를 번갈아. 몇 번 치면 우물로
    /// 걸어가 마른 흙을 퍼 와 붓는다(원판 셋 — 비킨다). 싸움터의 물길이 열리면 물을 채우러 간다(숙인 동안이 가장 큰 틈) — 물을 들면
    /// 휘두름이 느리고 멀다. 2단계: 우물의 뿌리에 붙잡혀 멀리 못 가고, 끌려가 버틴 뒤 우물가를 내려찍어 둘레로 뿌리줄을 뻗는다
    /// (물이 흐르는 쪽은 빼고). 일은 월드가 옮긴다(`world/well.rs`).
    Wellkeeper,
    /// 수액 찾는 사슴벌레(0390 7절): 붙으면 집기(좁은 부채꼴 — 받아치면 뒤집힌다) 둘에 돌진 하나, 떨어지면 돌진(길 — 받지 못한다,
    /// 비킨다). 돌진의 길이 마른 뿌리 기둥에서 끝나면 턱이 박혀 멈추고, 뽑으며 그 기둥을 부순다. 2단계: 부서진 기둥의 토막을 집어
    /// 방랑자 자리에 던진다(원판 — 비킨다). 기둥 · 토막은 월드의 것(`world/sap.rs`).
    Beetle,
    /// 이끼 덮인 문지기(0185): 붙으면 몸을 낮춰 앞을 쓸고(넓은 부채꼴), 셋째마다 웅크려 껍질로 앞을 받는다(`guard_arc` —
    /// 껍질인 동안만, 평타는 튕기고 옆·뒤·강타는 든다, 몸은 느리게 돈다 → 풀린 뒤 틈), 떨어지면 곧게 돌진하고 늦게 돈다.
    /// 2단계(0133): 쉬는 틈이 짧고 쓸기 뒤 돌진을 잇는다.
    Mossward,
    /// 사슬에 묶인 권양지기(0208): 사슬 끈 안(`CHAIN_LEN`)에서만 움직인다 — 붙으면 내려치기(부채꼴)·셋째마다 사슬 휘두르기(고리),
    /// 떨어지면 갈고리 끌기(띠 — 받아친다)와 추 떨어뜨리기(원판 + 고리)를 번갈아. 2단계: 빨라지고 갱도 레일의 수레가 돈다(월드).
    /// 3단계(체력 넷에 하나): 사슬이 끊긴다 — 끈 없이 쫓으며 내려치기·돌진(수레는 멈춘다).
    Overseer,
    /// 고요한 사슴(0270 D): 붙으면 뿔로 앞을 넓게 쓸고(부채꼴 — 받아친다), 떨어지면 땅을 긁다 곧게 돌진하고(띠 — 받아친다, 끝에
    /// 틈이 길다), 셋째마다 뒷발로 일어섰다 내려 딛는다(`Atk::Stomp` — 몸 둘레 원판은 물러나고, 딛은 자리에서 방랑자 쪽으로 솟는
    /// 뿌리 기둥 줄은 옆으로 비킨다). 2단계: 쉬는 틈이 짧고, 돌진을 돌아서 한 번 더 잇고, 뿌리 줄이 세 줄 부채꼴.
    Stag,
    /// 터지는 것(0346 — 포자 버섯): 느리게 다가와 `SPORE_NEAR` 안이면 서서 부푼다(둘레 원판 예고 = 남을 안개의 자리). 예고가
    /// 끝나면 터진다 — 치지 않는다(피해 없음), 몸이 사라지고 월드가 그 자리에 안개를 남긴다(`World::clouds`). 받아칠 것이 없다.
    Burster,
    /// 소리에 맞춰 치는 것(0384 — 떨림벌레): 스스로는 공격을 고르지 않고 느리게 다가온다. 쫓는 중에 곁의 종소리가 들리면(월드 —
    /// 울림판의 예고 소리는 판 자리에서, 되울림 판은 맞은편 벽에서) 그 박자로 둘레 원판을 예고하고 내려친다(`Enemy::hear`).
    /// 판의 예고(`PLATE_TELE`)와 같은 길이라 판 곁의 벌레는 판이 뜨는 순간 친다 — 메아리를 따른 벌레는 늦게, 엉뚱한 곳을 친다.
    Tremor,
    /// 매달려 잡는 것(0384 — 줄 매달이): 줄에 매달린 동안(`Enemy::rope`)은 제자리에서 걷지 않고 맞지도 락온되지도 않는다(`Enemy::hung`).
    /// 방랑자가 아래(`reach` 안)에 오면 내려오며 둘레 원판을 예고하고(`HANG_TELE`) 잡는다 — 잡힌 방랑자는 `HANG_HOLD`초 들려 못
    /// 움직인다(월드). 내려온 동안(예고 · 잡기 · 쉼)은 맞는다. 받아치면 줄이 끊겨 떨어져 `HANG_FALL`초 휘청이고, 그 뒤로는 땅의
    /// 적(내려치기 — `Melee`의 수).
    Hanger,
    /// 줄을 쥔 몸(0384 7절 — 다섯째 문지기): 싸움터 한가운데 늘어진 종줄을 쥐고 줄 곁(`ROPE_LEN`)에서만 움직인다. 줄을 당기면
    /// (`Atk::Toll` — 예고는 몸을 젖히는 울림 고리의 것) 울림 고리가 퍼지고(넘는다) 방랑자에게 가장 가까운 싸움터의 줄 판이 뜬다
    /// (월드 — 비킨다). 붙으면 당김과 줄 휘감아 쓸기(`Atk::Slam` — 받아친다)를 번갈아, 떨어지면 당긴다. 2단계(0133): 당김마다
    /// 고리 둘 · 판 둘(둘째 판은 되울림 — 소리는 늦게 맞은편 벽에서), 떨어지면 당김과 짧은 돌진(줄을 놓는다 — 받아친다)을
    /// 번갈아, 돌진 뒤에는 걸어 돌아와 다시 쥔다(`Enemy::regrip`).
    Ropeholder,
    /// 집 진 집게(0349): 붙으면 집게발로 앞을 쓸고(부채꼴 — 받아친다), 떨어지면 지붕 조각을 던진다(`shards`개 — 받아치면
    /// 되돌아가 깎는다), 셋째마다 집 속에 숨는다(`Atk::Shell`의 자리 — `Enemy::hidden`: 어느 쪽 어떤 타도 체력은 못 깎고 자세만
    /// 깎는다). 숨은 동안 자세가 깨지면 길게 휘청이고(`HERMIT_PRIED`), 못 깨면 집째 돌아 둘레를 친다(`Atk::Smash` — 받지 못한다,
    /// 물러난다). 2단계: 숨는 시간이 짧고 조각이 셋.
    Hermit,
    /// 씨앗 굴리기(0351): 떨어지면 공을 앞세워 길게 돌진하고(띠 — 공이 있는 동안은 받지 못한다 `Enemy::rolls`, 벽에 박히면
    /// `SEED_STUCK`배로 길게 쉰다), 붙으면 뒷발로 찬다(짧은 부채꼴 — 받아친다). 공(`Enemy::ball` — 제 체력)이 앞을 가린다: 앞
    /// `SEED_BALL_ARC` 안에서 든 평타 · 강타 · 탄은 공을 깎고, 옆 · 뒤에서 든 타만 몸을 깎는다. 2단계는 체력 반이 아니라 **공이 깨질 때**
    /// 온다: 빨라지고, 돌진이 짧아지고(`SEED_SHORT`) 한 번 더 잇고, 공이 없어 받아칠 수 있다. 공을 두고 몸만 쳐도 이긴다(끝까지 1단계).
    Roller,
    /// 고인 물의 뱀장어(0352): 쫓는 동안은 **물속에 잠겨 있다**(`Enemy::dived` — 맞지 않고 새로 락온되지 않는다). 월드가 제 웅덩이의
    /// 물 칸 가운데 방랑자에게 가장 가까운 자리로 헤엄치게 하고(`World::tick_eels`), 닿으면 머리를 내민다: 물가의 방랑자가 닿는
    /// 거리면 물기(좁은 부채꼴 — 받아친다: 받아치면 `EEL_BEACHED`초 얹힌다)와 꼬리 쓸기(둘레 원판 `EEL_TAIL_R` — 받지 못한다,
    /// 물러난다)를 번갈아, 셋째마다 · 닿지 않는 거리면 물 뿜기(방랑자 자리에 원판 `EEL_SPITS`개를 잇달아). 방랑자가 물에 들어서
    /// 있으면 물지 않고 꼬리로만 쓴다(받아칠 틈이 없다 — 치는 때는 물가에서만 온다). 뿜는 거리보다 멀면 나오지 않는다.
    /// 2단계: 한 번 나온 자리에서 `EEL_SHIFT` 넘게 떨어진 물가로 옮겨 나온다(물결이 가는 쪽을 읽는다).
    Eel,
    /// 소리 삼키는 달팽이(0384 7절): 제 판(`Enemy::home` — 엎드린 자리가 판 가운데다) 위에 앉아 있는 동안(`Enemy::seated`)은
    /// 받는 피해가 `SNAIL_SEAT_TAKE`배이고, 판이 뜨는 것을 삼켜(`World::tick_plate` — 띄움이 들지 않는다) 한 번씩 차오른다
    /// (`Enemy::gulps`). `SNAIL_GULPS`번(2단계 `SNAIL_GULPS_ROUSED`) 차면 둘레로 고리를 내뱉는다(`Atk::Wave` — 넘는다). 붙으면
    /// 껍질로 앞을 쓸고(부채꼴 — 받아친다), 앉은 채 떨어진 방랑자에게는 판에서 미끄러져 나오며 들이받는다(`Atk::Charge` — 받아친다).
    /// 판 밖에서는 느리게 기어 제 판으로 돌아간다(닿는 거리의 방랑자만 쓸고, 들이받지 않는다). 껍질에 숨지 않는다(집 진 집게와 다르다).
    Snail,
    /// 엮여 함께 쫓는 것(0386 — 엮인 잔재): 수는 `Melee`(다가와 둘레 원판 뒤 내려친다). 엮여 있는 동안(`Enemy::bond`) 양끝은 제
    /// 손이 닿는 거리가 아니면 방랑자 대신 이끄는 것의 옆자리(`BOUND_GAP`)로 걷는다(월드 — `bound_ways`). 엮임은 하나가 쓰러지면
    /// 풀리고, 가운데가 먼저 쓰러졌으면 양끝이 `BOUND_SNAP`초 휘청인다(`World::tick_bonds`).
    Bound,
    /// 박힌 손(0386 — 뿌리 손): 걷지 않고 밀리지 않고 끌리지 않는다(`Enemy::embedded` — 늘 처음 선 자리). `reach`(`HAND_REACH`) 안에
    /// 방랑자가 오면 둘레 원판을 예고하고(`HAND_TELE` — 받아친다) 잡는다 — 작은 한 대(`HAND_BLOW`) + `HAND_HOLD`초 못 움직인다(줄
    /// 매달이의 잡기와 같은 길, 월드). 받아치면 땅속으로 들어가 `HAND_SUNK`초 맞지 않는다(`Enemy::buried`).
    Hand,
    /// 쥔 것(0386 7절): 걷지 않고 밀리지 않는다(`Enemy::fixed`). 손바닥은 어떤 타도 튕긴다(`Enemy::palm` — 체력 · 자세 · 타입이
    /// 들지 않는다). 체력은 손가락 다섯의 마디가 견디는 닳음의 합(`Enemy::fingers` — 마디는 칼끝 · 탄으로만 닳는다, `world/grasp.rs`).
    /// 손이 제 줄을 차례로 당겨(월드 — `World::tick_grasp`) 방랑자를 손바닥 쪽으로 끌고, `reach` 안이면 손바닥으로 내려친다(둘레
    /// 원판 — 받아친다). 손가락이 `GRASP_ROUSE_OPEN`개 펴지면 2단계(체력 반이 아니다): 남은 줄이 함께 당기고 손바닥이 바닥을 눌러
    /// 뿌리 고리를 올린다(`Atk::Wave` — 넘는다). 다 펴지면 빈 손이 바닥에 놓인다(`Enemy::unclasp` — 쓰러짐이 아니라 놓음, 0386 10.4).
    Grasp,
    /// 굴벌레(0386 7절 · 9절 5): 땅 위에서는 가까운 굴로 기어가(월드 — `World::tick_borers`가 `way`를 준다) 들어간다(`Enemy::delve`
    /// — 들어간 굴 · 남은 초). 땅속 동안(`Enemy::delved`)은 0352 뱀장어의 잠김과 같은 틀 — 어떤 타도 들지 않고 새로 락온되지 않는다.
    /// `BORER_UNDER`초 뒤 들어간 굴이 아닌 굴 가운데 방랑자에게 가장 가까운 굴 밑으로 옮겨, 그 굴에 흙이 솟는 예고를 띄운다(`Atk::Smash`
    /// 둘레 원판 — 못 받는다 `erupts()`, 아직 땅속). 예고가 끝나면 솟구쳐(둘레가 맞는다) 곧장 뿌리를 갉으며 돌진한다(`Atk::Charge` —
    /// 받아친다). 땅 위에서 닿는 거리의 방랑자는 한 번 문다(`Atk::Slam` 부채꼴 — 받아친다, 나올 때마다 한 번 `gnawed`) — 그 뒤로는
    /// 다시 굴로 간다. 2단계(체력 반): 땅속이 짧고(`BORER_UNDER_ROUSED`) 돌진을 한 번 더 잇는다(`link_after`). 굴이 둘 못 되는 마당
    /// (땅이 없는 시험 · 모의)에서는 들어가지 않고 땅 위의 수만 쓴다.
    Borer,
    /// 줄 위를 오가는 것(0386 6절 — 뿌리 들쥐): 공격이 없다. 스테이지가 곁의 뿌리줄 하나를 길로 준다(`Enemy::rail` — 줄의 가운데 줄
    /// 위로 옮겨 앉힌다, `World::seat_rat`). 그 줄 위를 꼬리 ↔ 마디로 오가고(`RAT_SPEED`), 달리는 쪽 앞 `RAT_SHY` 안에 방랑자가 있으면
    /// 돌아선다. 줄이 끌기 `ROOT_TELE + RAT_LEAD`초 전(예고보다 조금 먼저)이면 줄 밖으로 한 번 뛰어(`Hop` — 끌리지 않는다) 기다리고,
    /// 끌림이 지나면 다시 뛰어 들어온다(`World::tick_rats`). 이끼먹이처럼 락온 · 알아차림 · 쫓기에 들지 않는다(`Enemy::harmless`).
    Scurry,
    /// 실에 매달린 것(0388 — 실 감긴 잔재): 수는 `Melee`(다가와 둘레 원판 뒤 내려친다). 실의 매듭(`Enemy::tether`)이 몸이 걸어온 길을
    /// 따라 `STRUNG_TRAIL` 뒤에 끌려온다(월드 — `World::tick_tethers`). 받는 피해 `STRUNG_TAKE`배 · 자세가 쌓이지 않고 휘청하지 않는다
    /// (받아친 휘청만 — 그동안 매듭이 멈춘다 `STRUNG_HOLD`). 매듭이 칼끝 · 탄에 `STRUNG_KNOT_WEAR`만큼 닳으면 바로 쓰러진다.
    Strung,
    /// 되세우는 것(0388 — 모으는 것): 쓰러진 지 `GATHER_WINDOW`초 안의 자리로 가서 `GATHER_TIME`초 실을 끌어모아(그동안 맞으면 끊긴다)
    /// 그 적을 체력 반으로 되세운다(월드 — `World::tick_gatherers`, 떨굼 없음 · 한 자리 한 번 · 하나가 `GATHER_RAISES`번까지). 되세울
    /// 것이 없으면 다른 적 뒤(`GATHER_BEHIND`)에 선다. 닿는 거리의 방랑자는 할퀸다(`Atk::Slam` 부채꼴 — 받아친다, 작은 한 대 `GATHER_BLOW`).
    Gather,
    /// 다시 맺힌 매듭(0388 7절 · 9절 4): 걷지 않고 밀리지 않는다(`Enemy::fixed`). 빈 자리의 몸(`Enemy::seat` — 스테이지가 문지기로 드는
    /// 몸, 체력 띠 = 매듭 셋의 합)은 어떤 타도 튕기고 락온되지 않는다(`Enemy::palm`) — 스스로는 치지 않고, 2단계에 월드가 누르면
    /// 고리를 올린다(`Atk::Wave` — 넘는다). 매듭 셋(`Enemy::strand`)은 보통의 적처럼 맞고 락온된다 — `reach` 안의 방랑자를 실로
    /// 휘감아 쓴다(`Atk::Slam` 부채꼴 — 받아치면 `KNOT_REEL` 휘청). 조이기 · 울타리 · 끊김 · 2단계 · 풀림은 월드(`World::tick_knot`).
    Knot,
    /// 놓지 못한 실(0392 5절 — 아홉째 문지기): 싸움터 한가운데의 곧은 뿌리(몸 — `strand` 없음)와 둘레의 마디 넷(`strand` 0 ~ 3,
    /// `World::spawn`이 뿌리 바로 뒤에 세운다). 어느 것도 걷지 않고 밀리지 않고 스스로 고르지 않는다 — 당김(마디의 `Atk::Hook`, 띠 —
    /// 받아친다)과 지나온 수(뿌리의 고리 · 고리 둘 · 솟는 줄)는 월드가 건다(`world/hold.rs`). 무엇으로 쳐도 튕긴다(`Enemy::palm`) —
    /// 줄어드는 것은 마디의 칸뿐이다(받아친 가닥 · 팽팽히 남은 가닥을 친 타).
    Holdfast,
    /// 실 먹는 좀벌레(0388 7절 · 9절 5): 한 번 친 뒤로는(`Enemy::gnawed`가 거짓) 터의 다리(엎드린 자리 둘레 `MOTH_BRIDGES_R`) 가운데
    /// 아직 가늘지 않은 누운 다리로 기어가 그 위를 지난다(월드 — `World::tick_moths`가 `way`를 준다). 몸이 누운 다리 위에 있으면 그
    /// 다리가 가늘어진다(`Bridge::thin` — 방랑자가 그 위에 서면 `MOTH_THIN_SWAY`초 흔들리다 내려앉는다, `World::tick_seam`). 다리를
    /// 하나 갉으면 다시 친다: `charge_range` 안이면 미끄러지듯 돌진(`Atk::Charge` 띠 — 받아친다), 셋째마다 · 그보다 멀면 실가루
    /// 뿜기(방랑자 자리의 원판 `Atk::Plant` — 못 받는다, 비킨다). 2단계(체력 반): 가는 다리가 빨리 내려앉고(`MOTH_THIN_SWAY_ROUSED`)
    /// 돌진을 한 번 더 잇는다(`link_after`). 다리가 없는 마당(시험 · 모의)에서는 기어가지 않고 치기만 한다.
    Moth,
    /// 길 하나를 오가는 생명체 — 물 나르는 작은 것(0390 6절 — 길이 물가다: 물이 흐르는 동안만 나온다)과
    /// 실 위를 오가는 것(0388 6절 — 실 거미): 공격이 없다. 스테이지가 곁의 실 하나(실벽 · 다리)를 길로 준다(`Enemy::perch`,
    /// `World::seat_spider`). 서 있는 벽은 걷는 쪽 낯을 `SPIDER_WALL_LIFT` 높이로, 쓰러진 벽 · 누운 다리는 그 위를 오간다
    /// (`SPIDER_SPEED`). 그 실이 예고를 시작하면(벽이 쓰러지기 · 다리가 흔들리기 시작) 실을 타고 올라가 사라지고(`SPIDER_CLIMB`),
    /// 그 실이 다시 길이 되면 그 길의 가운데로 내려온다(`World::tick_spiders`). 올라가 있는 동안 · 벽 낯에 있는 동안은 맞지 않고 몸이
    /// 걸리지 않는다(`Enemy::aloft`). 들쥐처럼 락온 · 알아차림 · 쫓기에 들지 않는다(`Enemy::harmless`).
    Climb,
    /// 먼지 이는 것(0390 6절 — 먼지 잔재): 수는 `Melee`. 맞으면 그 자리에 먼지가 선다(월드 — `World::tick_dust`, 안개와 같은 가림
    /// `Haze::Dust`) — 하나 낸 뒤 `DUST_REST`초는 안 내고, 물 칸 위에서도 안 낸다.
    Dusty,
    /// 물 찾는 것(0390 6절 — 뿌리벌레): 닿는 거리면 문다(`Atk::Slam` 부채꼴 — 받아친다). 흐르는 물이 `GRUB_SEEK` 안이면 물로 가서
    /// 마시고(`Enemy::thirst` — 월드가 길을 준다 `World::tick_grubs`), 다 마시면 걸음 × `GRUB_FULL_SPEED` · 받는 피해 × `GRUB_FULL_TAKE`.
    Thirsty,
}

/// 공격 박자 변주(0128, 사장 "정박에만 때리면 난이도가 확 내려간다"): 같은 공격을 다른 박자로.
/// 지연 = 들어 올림은 같고 정점에서 더 버틴다(몸이 더 젖히고 떨림 + 내리치기 직전 소리), 빠름 = 예고가 짧다,
/// 연속 = 첫 타 뒤 같은 공격이 고르지 않은 간격(`gaps` = 예고 배율)으로 더, 페인트 = 체력 반 아래 보스가 들다가 다른 공격으로.
/// 외울 수 있게 길이는 몇 가지로만(`tuning::DELAY_HOLDS`). 확률은 공격을 시작할 때 한 번 굴린다.
#[derive(Clone, Copy, Debug)]
pub struct Rhythm {
    pub delay: f32,
    pub fast: f32,
    pub chain: f32,
    pub gaps: &'static [f32],
    pub feint: f32,
}

/// 변주 없음(꼬투리 — 심는 것이 이미 늦게 터진다).
pub const STEADY: Rhythm = Rhythm {
    delay: 0.0,
    fast: 0.0,
    chain: 0.0,
    gaps: &[],
    feint: 0.0,
};

pub struct Def {
    /// 공격 박자 변주(0128).
    pub rhythm: Rhythm,
    pub kind: Kind,
    pub name: Tr,
    pub hp: i32,
    pub radius: f32,
    pub height: f32,
    /// 걷는 빠르기(m/s).
    pub speed: f32,
    /// 근접 공격이 닿는 거리(m, 몸 가운데에서).
    pub reach: f32,
    /// 근접 예고(초).
    pub tele: f32,
    /// 공격 뒤 쉬기(초).
    pub recover: f32,
    /// 문지기 내려치기 부채꼴(도). 360 = 둘레.
    pub arc: f32,
    /// 돌진: 시작 거리(m)·예고(초)·빠르기(m/s)·길이(초).
    pub charge_range: f32,
    pub charge_tele: f32,
    pub charge_speed: f32,
    pub charge_time: f32,
    /// 뿌리 파동(문지기): 예고(초)·닿는 반지름(m)·퍼지는 빠르기(m/s).
    pub wave_tele: f32,
    pub wave_radius: f32,
    pub wave_speed: f32,
    /// 앞 막기(등딱지, 0120): 바라보는 쪽 이 각(도) 안에서 온 평타·탄을 튕긴다. 0 = 막지 않는다.
    pub guard_arc: f32,
    /// 막는 것이 천이다(천 쓴 것, 0345): 막힌 타는 체력을 깎지 못하고 자세만 깎는다.
    /// 자세가 처음 깨지면 천이 벗겨지고(`Enemy::unveiled`) 그 뒤로는 막지 못한다.
    pub veil: bool,
    /// 심기(꼬투리, 0120): 심는 거리(m)·원판 반지름(m), 이보다 가까우면 물러난다(m).
    pub plant_range: f32,
    pub plant_r: f32,
    pub retreat: f32,
    /// 깨진 종지기(0125): 울림 고리 겹 수·종 조각 수(체력 반 아래 +1·+2).
    pub rings: u8,
    pub shards: u8,
    pub behavior: Behavior,
    pub boss: bool,
    /// 쓰러지면 떨구는 잔불(0064 M1).
    pub embers: u32,
    /// 타입 게이지가 쌓이는 배율(0223 V2 → 0270 B — 잔불·뿌리·울림·균열·충격·날카로움·서리·흡수 순, `status::TYPED`): 0.5~1.5,
    /// 면역은 없다(시험).
    /// 1이 아닌 칸은 도감이 한 줄로 알린다.
    pub ail: [f32; crate::status::N],
    /// 모델(`assets/models/<이름>.glb`).
    pub model: &'static str,
    /// 필드 보스(0270 D): 문지기가 아니라 제 터에 엎드려 기다리는 보스 — 지역의 문지기 수에 들지 않는다. `boss`와 함께 선다.
    pub field: bool,
}

pub static HUSK: Def = Def {
    kind: Kind::Husk,
    name: |s: &Strings| s.enemy_husk,
    hp: 30,
    radius: 0.4,
    height: 1.5,
    speed: 2.6,
    reach: 1.4,
    tele: 0.55,
    recover: 0.7,
    arc: 360.0,
    charge_range: 0.0,
    charge_tele: 0.0,
    charge_speed: 0.0,
    charge_time: 0.0,
    wave_tele: 0.0,
    wave_radius: 0.0,
    wave_speed: 0.0,
    guard_arc: 0.0,
    veil: false,
    plant_range: 0.0,
    plant_r: 0.0,
    retreat: 0.0,
    rings: 0,
    shards: 0,
    rhythm: Rhythm {
        delay: 0.25,
        fast: 0.0,
        chain: 0.0,
        gaps: &[],
        feint: 0.0,
    },
    behavior: Behavior::Melee,
    boss: false,
    embers: 1,
    ail: [1.5, 0.75, 1.0, 1.0, 1.0, 0.75, 1.25, 1.0],
    model: "root_husk",
    field: false,
};

pub static THORN: Def = Def {
    kind: Kind::Thorn,
    name: |s: &Strings| s.enemy_thorn,
    hp: 20,
    radius: 0.45,
    height: 1.1,
    speed: 3.8,
    reach: 1.2,
    tele: 0.5,
    recover: 0.9,
    arc: 360.0,
    charge_range: 7.0,
    charge_tele: 0.65,
    charge_speed: 13.0,
    charge_time: 0.5,
    wave_tele: 0.0,
    wave_radius: 0.0,
    wave_speed: 0.0,
    guard_arc: 0.0,
    veil: false,
    plant_range: 0.0,
    plant_r: 0.0,
    retreat: 0.0,
    rings: 0,
    shards: 0,
    rhythm: Rhythm {
        delay: 0.15,
        fast: 0.15,
        chain: 0.0,
        gaps: &[],
        feint: 0.0,
    },
    behavior: Behavior::Charger,
    boss: false,
    embers: 2,
    ail: [1.25, 0.5, 1.0, 1.0, 1.0, 1.5, 1.0, 1.0],
    model: "thorn_beast",
    field: false,
};

pub static WARDEN: Def = Def {
    kind: Kind::Warden,
    name: |s: &Strings| s.boss_warden,
    hp: 400,
    radius: 1.0,
    height: 3.2,
    speed: 2.6,
    reach: 3.4,
    tele: 0.9,
    recover: 1.0,
    arc: 110.0,
    charge_range: 11.0,
    charge_tele: 0.8,
    charge_speed: 11.0,
    charge_time: 0.6,
    wave_tele: 1.0,
    wave_radius: 9.0,
    wave_speed: 9.0,
    guard_arc: 0.0,
    veil: false,
    plant_range: 0.0,
    plant_r: 0.0,
    retreat: 0.0,
    rings: 0,
    shards: 0,
    rhythm: Rhythm {
        delay: 0.3,
        fast: 0.15,
        chain: 0.35,
        gaps: &[0.45, 1.25],
        feint: 0.3,
    },
    behavior: Behavior::Warden,
    boss: true,
    embers: 30,
    ail: [1.25, 0.5, 1.0, 1.0, 1.0, 1.0, 0.75, 1.0],
    model: "gatekeeper",
    field: false,
};

/// 등딱지짐승(0120, 막는 적 — 0069 "웅크린 것"): 앞 120°에서 온 평타·탄을 튕긴다(방랑자는 짧게 튀고 콤보가 끊긴다).
/// 뚫는 길 셋 — 강타(자세), 땅 돌리기·돌아 들어가 옆·뒤, 내려찍기. 느리고 단단하다, 둘레 내려치기는 잔재보다 조금 넓고 느리게.
pub static SHELL: Def = Def {
    kind: Kind::Shell,
    name: |s: &Strings| s.enemy_shell,
    hp: 50,
    radius: 0.55,
    height: 1.2,
    speed: 1.9,
    reach: 1.6,
    tele: 0.7,
    recover: 0.9,
    arc: 360.0,
    charge_range: 0.0,
    charge_tele: 0.0,
    charge_speed: 0.0,
    charge_time: 0.0,
    wave_tele: 0.0,
    wave_radius: 0.0,
    wave_speed: 0.0,
    guard_arc: 120.0,
    veil: false,
    plant_range: 0.0,
    plant_r: 0.0,
    retreat: 0.0,
    rings: 0,
    shards: 0,
    rhythm: Rhythm {
        delay: 0.25,
        fast: 0.0,
        chain: 0.0,
        gaps: &[],
        feint: 0.0,
    },
    behavior: Behavior::Melee,
    boss: false,
    embers: 3,
    ail: [0.5, 1.0, 1.25, 1.5, 1.5, 0.5, 1.0, 1.0],
    model: "shellback",
    field: false,
};

/// 꼬투리(0120, 심는 적 — 0069 "씨앗"): 몸은 약하고 느리다. 9m 안이면 플레이어 자리에 원판을 심고(1.1초 — 끝 = 판정),
/// 3.5m 안으로 오면 한 번 깡충 물러난다(다시 뛰기까지 쉼). 구석에 몰면 잡힌다 — "다가갈까 피할까".
pub static POD: Def = Def {
    kind: Kind::Pod,
    name: |s: &Strings| s.enemy_pod,
    hp: 20,
    radius: 0.35,
    height: 0.9,
    speed: 1.6,
    reach: 0.0,
    tele: 1.1,
    recover: 1.4,
    arc: 360.0,
    charge_range: 0.0,
    charge_tele: 0.0,
    charge_speed: 0.0,
    charge_time: 0.0,
    wave_tele: 0.0,
    wave_radius: 0.0,
    wave_speed: 0.0,
    guard_arc: 0.0,
    veil: false,
    plant_range: 9.0,
    plant_r: 1.4,
    retreat: 3.5,
    rings: 0,
    shards: 0,
    rhythm: STEADY,
    behavior: Behavior::Planter,
    boss: false,
    embers: 2,
    ail: [1.5, 0.5, 1.0, 1.0, 1.0, 1.25, 1.5, 1.0],
    model: "pod",
    field: false,
};

/// 깨진 종지기(0116 이름·3절 싸움 꼴, 0125): 둘째 문지기 — 거리·공간형. 마을의 깨진 종을 끌고 다닌다(종이 왜 깨졌는지는 말하지 않는다).
/// 가까우면(5m 안) 울림 고리 두 겹(7m/s, 9m까지 — 사이 2.6m에 서거나 뛰어넘기), 멀면 종 조각 부채꼴 셋(50°, 되받아치기)과 종 끌기 돌진(띠)을 번갈아.
pub static BELLKEEPER: Def = Def {
    kind: Kind::Bellkeeper,
    name: |s: &Strings| s.boss_bellkeeper,
    hp: 580,
    radius: 1.0,
    height: 3.0,
    speed: 2.2,
    reach: 5.0,
    tele: 0.9,
    recover: 1.1,
    arc: 50.0,
    charge_range: 13.0,
    charge_tele: 0.85,
    charge_speed: 10.0,
    charge_time: 0.75,
    wave_tele: 1.0,
    wave_radius: 9.0,
    wave_speed: 7.0,
    guard_arc: 0.0,
    veil: false,
    plant_range: 0.0,
    plant_r: 0.0,
    retreat: 0.0,
    rings: 2,
    shards: 3,
    rhythm: Rhythm {
        delay: 0.35,
        fast: 0.2,
        chain: 0.4,
        gaps: &[0.4, 1.3],
        feint: 0.35,
    },
    behavior: Behavior::Bellkeeper,
    boss: true,
    embers: 30,
    ail: [1.0, 1.0, 0.5, 1.5, 0.5, 0.75, 1.25, 1.0],
    model: "bellkeeper",
    field: false,
};

/// 이끼 덮인 문지기(0185 — 셋째 문지기, 잔뿌리의 정원 문턱 아래). 지역 생태의 큰 몸: 낮게 나아가 앞을 쓸고, 웅크려 정면을 흘리고
/// (등딱지짐승의 앞 막기 — 옆·뒤·강타로 연다), 거리가 벌어지면 틈새 돌진. 체력 반 아래 간격이 짧아지고 쓸기 뒤 돌진을 잇는다.
pub static MOSSWARD: Def = Def {
    kind: Kind::Mossward,
    name: |s: &Strings| s.boss_mossward,
    hp: 960,
    radius: 1.1,
    height: 2.6,
    speed: 2.4,
    reach: 3.6,
    tele: 0.85,
    recover: 1.0,
    arc: 150.0,
    charge_range: 10.0,
    charge_tele: 0.8,
    charge_speed: 12.0,
    charge_time: 0.55,
    wave_tele: 1.0,
    wave_radius: 8.0,
    wave_speed: 8.0,
    // 껍질(0185): 웅크린 동안만 막는 앞쪽 각.
    guard_arc: 160.0,
    veil: false,
    plant_range: 0.0,
    plant_r: 0.0,
    retreat: 0.0,
    rings: 0,
    shards: 0,
    rhythm: Rhythm {
        delay: 0.35,
        fast: 0.2,
        chain: 0.4,
        gaps: &[0.45, 1.2],
        feint: 0.0,
    },
    behavior: Behavior::Mossward,
    boss: true,
    embers: 30,
    ail: [0.5, 1.0, 1.0, 1.25, 1.25, 1.0, 1.0, 0.75],
    model: "mossward",
    field: false,
};

/// 이끼먹이(0185 — 정상 피식자): 작고 둥근 몸, 공격·보상 없음(잔불 0). 맞으면 아프지만 싸우지 않고 달아난다.
pub static MOSSGRAZER: Def = Def {
    kind: Kind::Mossgrazer,
    name: |s: &Strings| s.creature_mossgrazer,
    hp: 20,
    radius: 0.32,
    height: 0.6,
    speed: 3.4,
    reach: 0.0,
    tele: 0.0,
    recover: 0.0,
    arc: 0.0,
    charge_range: 0.0,
    charge_tele: 0.0,
    charge_speed: 0.0,
    charge_time: 0.0,
    wave_tele: 0.0,
    wave_radius: 0.0,
    wave_speed: 0.0,
    guard_arc: 0.0,
    veil: false,
    plant_range: 0.0,
    plant_r: 0.0,
    retreat: 0.0,
    rings: 0,
    shards: 0,
    rhythm: STEADY,
    behavior: Behavior::Grazer,
    boss: false,
    embers: 0,
    ail: [0.5, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0],
    model: "mossgrazer",
    field: false,
};

/// 넷째 문지기(0208, 회색 박스 S4-1 — 모델은 0234에서 제 몸 `winchkeeper`). 체력 1200 → 1600(0216 W4 보스 모의 —
/// 작업층 도달 몸 E가 반쯤 받아내면 88% · 53초: 셋째 문지기(D 92%)와 종지기(B 65%) 사이, 마지막 싸움이라 더 길게).
pub static OVERSEER: Def = Def {
    kind: Kind::Overseer,
    name: |s: &Strings| s.boss_overseer,
    hp: 1600,
    radius: 1.2,
    height: 2.8,
    speed: 2.6,
    reach: 3.8,
    tele: 0.85,
    recover: 0.95,
    arc: 140.0,
    // 갈고리가 닿는 거리(띠 길이)·3단계 돌진.
    charge_range: 13.0,
    charge_tele: 0.8,
    charge_speed: 12.0,
    charge_time: 0.6,
    // 사슬 휘두르기(고리)의 끝·빠르기, 추 떨어뜨리기의 예고.
    wave_tele: 0.95,
    wave_radius: 7.5,
    wave_speed: 9.0,
    guard_arc: 0.0,
    veil: false,
    plant_range: 0.0,
    plant_r: 0.0,
    retreat: 0.0,
    rings: 0,
    shards: 0,
    rhythm: Rhythm {
        delay: 0.3,
        fast: 0.2,
        chain: 0.4,
        gaps: &[0.5, 1.1],
        feint: 0.0,
    },
    behavior: Behavior::Overseer,
    boss: true,
    embers: 30,
    ail: [1.0, 0.75, 1.5, 1.0, 1.0, 1.25, 1.0, 1.0],
    // 0234: 제 몸(늙은 오소리 — 문지기의 두 발 동작 + 갈고리·추).
    model: "winchkeeper",
    field: false,
};

/// 되풀이꾼(0208): 잔재의 몸에 같은 박자의 세 번 내려찍기. 모델은 그림이 나오기 전까지 잔재의 것.
pub static REPEATER: Def = Def {
    kind: Kind::Repeater,
    name: |s: &Strings| s.enemy_repeater,
    hp: 40,
    radius: 0.45,
    height: 1.6,
    speed: 2.4,
    reach: 1.6,
    tele: 0.6,
    recover: 1.0,
    arc: 120.0,
    rhythm: Rhythm {
        delay: 0.0,
        fast: 0.0,
        // 늘 셋을 같은 박자로(앞 타와 같은 예고 길이 둘 더).
        chain: 1.0,
        gaps: &[1.0, 1.0],
        feint: 0.0,
    },
    embers: 2,
    // 같은 박자로 되풀이하는 몸 — 울림이 잘 든다.
    ail: [1.0, 1.0, 1.5, 1.0, 1.0, 1.0, 0.75, 1.25],
    model: "repeater",
    ..HUSK
};

/// 등짐꾼(0208): 가시짐승의 돌진 꼴을 무겁게 — 예고가 길고 느리게 오래 민다, 몸이 크고 단단하다. 모델은 등딱지짐승의 것.
pub static PACKBEARER: Def = Def {
    kind: Kind::Packbearer,
    name: |s: &Strings| s.enemy_packbearer,
    hp: 60,
    radius: 0.65,
    height: 1.5,
    speed: 1.9,
    reach: 1.5,
    tele: 0.7,
    recover: 1.2,
    charge_range: 9.0,
    charge_tele: 0.95,
    charge_speed: 9.0,
    charge_time: 0.9,
    rhythm: Rhythm {
        delay: 0.2,
        fast: 0.0,
        chain: 0.0,
        gaps: &[],
        feint: 0.0,
    },
    embers: 3,
    ail: [1.0, 0.75, 1.0, 1.5, 1.5, 1.0, 1.0, 1.0],
    model: "packbearer",
    ..THORN
};

/// 고요한 사슴(0270 D — 성소의 필드 보스): 뿌리에 먹힌 큰 사슴, 뿔은 넓은 뿌리 왕관, 목의 종은 울리지 않는다. 성소 문지기(400)보다
/// 한두 등급 위 — 체력은 보스 모의로(0270 "D 만든 것" — 한 대는 문지기와 같은 한 눈금): 성소에 갓 닿은 몸으로는 드물게,
/// 둘째 지역을 마친 몸이면 해 볼 만하게. 타입: 달리는 몸이라 피가 잘 새고(날카로움 1.5) 마른 뿌리 뿔이 타고(잔불 1.25) 충격이 든다
/// (1.25) / 이미 뿌리라 묶이지 않고(0.5) 고요해 울리지 않고(0.5) 오래 식은 몸이라 얼지 않는다(0.5).
pub static STAG: Def = Def {
    kind: Kind::Stag,
    name: |s: &Strings| s.boss_stag,
    hp: 1500,
    radius: 1.1,
    height: 2.4,
    speed: 3.0,
    // 뿔 쓸기: 넓은 부채꼴(뿔 폭 3.4m).
    reach: 3.8,
    tele: 0.9,
    recover: 1.1,
    arc: 160.0,
    // 돌진: 땅을 긁고(0.9초) 곧게 — 터(18m) 안에서 한 번에 가로지르지 않을 만큼.
    charge_range: 13.0,
    charge_tele: 0.9,
    charge_speed: 14.0,
    charge_time: 0.7,
    // 내려 딛기: 뒷발로 일어서는 예고(`rear` 동작 — 1.0초에 앞발이 닿는다). 고리는 쓰지 않는다(뿌리 줄은 `ROOTS_*`).
    wave_tele: 1.1,
    wave_radius: 0.0,
    wave_speed: 0.0,
    guard_arc: 0.0,
    veil: false,
    plant_range: 0.0,
    plant_r: 0.0,
    retreat: 0.0,
    rings: 0,
    shards: 0,
    rhythm: Rhythm {
        delay: 0.3,
        fast: 0.15,
        chain: 0.3,
        gaps: &[0.5],
        feint: 0.0,
    },
    behavior: Behavior::Stag,
    boss: true,
    // 다시 쓰러뜨릴 때의 잔불 — 처음에는 스테이지가 `FIELD_FIRST_EMBERS`를 더 흩는다(합이 문지기 30의 두 배 남짓).
    embers: 20,
    ail: [1.25, 0.5, 0.5, 1.0, 1.25, 1.5, 0.5, 1.0],
    model: "hushed_stag",
    field: true,
};

/// 집 진 집게(0349 — 떠난 마을의 필드 보스): 체력 2100은 보스 모의로(`balance::hermit_fight_length` — 반쯤 받아내는 p 0.5에서
/// 마을을 갓 마친 몸 27% · 셋째 지역을 마친 몸 84%). 사슴(1500)보다 높은 것은 숨은 집을 깨면 긴 틈이 열리기 때문이다(피해의
/// 넷에 셋이 그 틈에서 나온다) — 숨기를 못 깨는 손에게는 훨씬 길다. 몸은 제 것(0353 `hermit.glb` — 게와 집이 한 몸:
/// 숨기 · 집째 돌기 · 일어서기는 모델의 동작, 2단계에 떨어져 나가는 지붕 반쪽은 `roof_off` 부위). 숨기 · 휘청 · 둘레의 수는
/// `tuning::HERMIT_*`. 타입: 집(기와 · 들보)을 진 몸이라 충격이 잘 들고(1.5) 울림이 집 안을 돈다(1.25) / 껍데기라 피가 덜 새고
/// (날카로움 0.75) 젖은 들보라 불이 덜 붙고(잔불 0.75) 뿌리가 감을 데가 적다(0.75).
pub static HERMIT: Def = Def {
    kind: Kind::Hermit,
    name: |s: &Strings| s.boss_hermit,
    hp: 2100,
    radius: 1.1,
    height: 2.6,
    speed: 2.3,
    // 집게발 쓸기: 앞 부채꼴.
    reach: 3.6,
    tele: 0.9,
    recover: 1.1,
    arc: 140.0,
    // 지붕 조각을 던지는 거리(돌진은 없다 — 빠르기 · 길이는 0).
    charge_range: 12.0,
    charge_tele: 0.0,
    charge_speed: 0.0,
    charge_time: 0.0,
    wave_tele: 0.0,
    wave_radius: 0.0,
    wave_speed: 0.0,
    guard_arc: 0.0,
    veil: false,
    plant_range: 0.0,
    plant_r: 0.0,
    retreat: 0.0,
    rings: 0,
    // 한 장 — 2단계에 둘이 는다(`Enemy::shard_count`): 부채꼴 셋.
    shards: 1,
    rhythm: Rhythm {
        delay: 0.3,
        fast: 0.15,
        chain: 0.3,
        gaps: &[0.5],
        feint: 0.0,
    },
    behavior: Behavior::Hermit,
    boss: true,
    embers: 20,
    ail: [0.75, 0.75, 1.25, 1.0, 1.5, 0.75, 1.0, 1.0],
    model: "hermit",
    field: true,
};

/// 등잔 진 잔재(0344): 잔재와 같은 몸 · 같은 수 — 짐(키보다 높은 순례 등잔 틀) 때문에 조금 느리다. 체력 · 잔불은 잔재와 같다
/// (성소의 벌이 0340이 그대로다). 쓰러지면 남는 웅덩이의 값은 `tuning::LAMP_POOL_*`. 타입: 잔불을 진 몸이라 불이 덜 붙는다
/// (잔재 1.5 → 0.75 — 제 웅덩이에 선 다른 잔재는 타도, 등잔 진 것끼리는 덜 탄다). 모델은 제 것(0348 `lampbearer.glb` — 등의 틀과
/// 등잔까지 한 몸, 틀 끝은 판정의 키보다 높다. 등잔 둘레의 빛무리만 렌더가 얹는다 — `overlays::lamp_glows`).
/// 씨앗 굴리기(0351 — 잔뿌리의 정원의 필드 보스): 체력은 보스 모의로(`balance::roller_fight_length`). 몸은 제 것(0353 `seedroller.glb`),
/// 씨앗 공은 따로 한 모델(`seedball.glb` — 렌더가 구른 만큼 돌린다). 반지름 1.3은 공과 몸을 함께 두른 원이다: 공은 가운데에서 앞으로,
/// 몸은 뒤로 물려 그린다(`Enemy::ball_at` · `body_back`). 공 · 돌진 · 모여듦의 수는 `tuning::SEED_*`. 타입: 마른 씨앗과 껍데기라
/// 불이 잘 붙고(잔불 1.25) 충격이 잘 든다(1.25) / 딱지라 피가 덜 새고(날카로움 0.75) 뿌리와 한 식구라 덜 감긴다(0.75).
pub static ROLLER: Def = Def {
    kind: Kind::Roller,
    name: |s: &Strings| s.boss_roller,
    hp: 1750,
    radius: 1.3,
    height: 2.1,
    speed: 2.4,
    // 뒷발 차기: 짧고 좁은 부채꼴.
    reach: 3.0,
    tele: 0.8,
    recover: 1.1,
    arc: 100.0,
    // 돌진: 공을 앞세워 길게(18m 남짓 — 터를 거의 가로지른다: 벽에 박히는 것이 이 보스의 틈이다).
    charge_range: 16.0,
    charge_tele: 1.0,
    charge_speed: 13.0,
    charge_time: 1.4,
    wave_tele: 0.0,
    wave_radius: 0.0,
    wave_speed: 0.0,
    guard_arc: 0.0,
    veil: false,
    plant_range: 0.0,
    plant_r: 0.0,
    retreat: 0.0,
    rings: 0,
    shards: 0,
    rhythm: Rhythm {
        delay: 0.3,
        fast: 0.15,
        chain: 0.0,
        gaps: &[],
        feint: 0.0,
    },
    behavior: Behavior::Roller,
    boss: true,
    embers: 20,
    ail: [1.25, 0.75, 1.0, 1.0, 1.25, 0.75, 1.0, 1.0],
    model: "seedroller",
    field: true,
};

/// 고인 물의 뱀장어(0352 — 갱도의 필드 보스): 체력은 보스 모의로(`balance::eel_fight_length`). 몸은 제 것(0353 `eel.glb` —
/// 물 위의 머리 · 굽이 둘 · 꼬리: 원점이 수면이다). 잠긴 동안은 그리지 않고(`Enemy::unseen`) 물결 고리와 엎드린 동안의 굽이만
/// 코드 도형이다(`overlays::eel_backs`). 반지름 0.9는 물가의 칸 가운데(물가에서 1 m)에 선 머리를 뭍에서 칠 수 있는 크기다. 빠르기는 헤엄
/// (잠긴 채 제 물 안에서만 움직인다). 물 · 자리 · 수마다의 수는 `tuning::EEL_*`. 타입: 젖은 몸이라 불이 덜 붙고(잔불 0.5) 번개가
/// 잘 통하고(충격 1.5) 미끄러운 살갗이라 뿌리가 덜 감긴다(0.75) / 찬 물에 사는 것이라 서리가 덜 든다(0.75).
pub static EEL: Def = Def {
    kind: Kind::Eel,
    name: |s: &Strings| s.boss_eel,
    hp: 1450,
    radius: 0.9,
    height: 1.7,
    speed: 4.6,
    // 물기: 물가까지 닿는 좁은 부채꼴.
    reach: 3.6,
    tele: 0.85,
    recover: 1.2,
    arc: 60.0,
    charge_range: 0.0,
    charge_tele: 0.0,
    charge_speed: 0.0,
    charge_time: 0.0,
    wave_tele: 0.0,
    wave_radius: 0.0,
    wave_speed: 0.0,
    guard_arc: 0.0,
    veil: false,
    // 물 뿜기: 이 거리 안의 방랑자 자리에 원판(그보다 멀면 나오지 않는다).
    plant_range: 9.5,
    plant_r: 1.6,
    retreat: 0.0,
    rings: 0,
    shards: 0,
    rhythm: Rhythm {
        delay: 0.3,
        fast: 0.15,
        chain: 0.0,
        gaps: &[],
        feint: 0.0,
    },
    behavior: Behavior::Eel,
    boss: true,
    embers: 20,
    ail: [0.5, 0.75, 1.0, 1.0, 1.5, 1.0, 0.75, 1.0],
    model: "eel",
    field: true,
};

pub static LAMPBEARER: Def = Def {
    kind: Kind::Lampbearer,
    name: |s: &Strings| s.enemy_lampbearer,
    speed: 2.2,
    ail: [0.75, 0.75, 1.0, 1.0, 1.0, 0.75, 1.25, 1.0],
    model: "lampbearer",
    ..HUSK
};

/// 천 쓴 것(0345 — 떠난 마을): 꿰맨 천을 뒤집어쓴 잔재. 몸 · 수 · 체력 · 잔불은 잔재와 같다(마을의 벌이가 그대로다). 천은 앞 140°의
/// 평타 · 탄을 먹는다 — 체력은 안 깎이고 자세만(`veil`). 자세가 깨지면 천이 벗겨져 그 뒤로는 보통 잔재다. 등딱지짐승(끝까지 막는다 —
/// 돌아가거나 강타)과 달리 "돌아가거나 두들겨 벗긴다". 모델은 제 것(0348 `shrouded.glb` — 잔재의 몸 + 천 부위 `veil`: 벗겨지면
/// 렌더가 그 부위를 숨긴다. 천은 앞만 덮고 뒤 아랫단이 트여 있다 — 그림이 막는 쪽을 말한다).
pub static SHROUDED: Def = Def {
    kind: Kind::Shrouded,
    name: |s: &Strings| s.enemy_shrouded,
    guard_arc: 140.0,
    veil: true,
    model: "shrouded",
    ..HUSK
};

/// 포자 버섯(0346 — 잔뿌리의 정원): 꼬투리만 한 몸(0.9m)이 느리게 걸어온다. `SPORE_NEAR` 안이면 서서 1초 부풀고 터진다 —
/// 둘레 원판 예고(`reach` + 방랑자 몸 = 2.5m)가 곧 남을 안개의 자리다. 안개는 피해가 없고 락온만 가린다(월드). 몸이 약해(잔재보다
/// 낮다) 부푸는 1초 안에 쓰러뜨릴 수 있다 — 그러면 안개가 없고 잔불을 떨군다. 터지면 아무것도 떨구지 않는다. "먼저 잡을까, 물러날까".
/// 박자 변주는 없다(늘 같은 1초 — 외우는 것이 아니라 고르는 것). 모델은 제 것(0348 `sporecap.glb` — 부푸는 것은 렌더의 배율과 몸빛).
pub static SPORECAP: Def = Def {
    kind: Kind::Sporecap,
    name: |s: &Strings| s.enemy_sporecap,
    hp: 20,
    radius: 0.35,
    height: 0.9,
    speed: 1.9,
    reach: 2.15,
    tele: 1.0,
    recover: 1.0,
    rhythm: STEADY,
    behavior: Behavior::Burster,
    ail: [1.5, 0.75, 1.0, 1.0, 1.0, 1.25, 1.5, 1.0],
    model: "sporecap",
    ..HUSK
};

/// 광차 탄 것(0347): 수는 되풀이꾼 그대로(내린 뒤에 쓴다) — 타고 있는 동안은 수레가 친다(`world/cart`). 모델도 되풀이꾼의 것
/// (새 모델 없이 — 수레는 코드 상자, 0343 4절). 잔불은 하나 더(수레를 뒤집어야 조용해지는 값).
pub static CARTRIDER: Def = Def {
    kind: Kind::Cartrider,
    name: |s: &Strings| s.enemy_cartrider,
    embers: 3,
    ..REPEATER
};

/// 다섯째 문지기(0384 7절): 줄을 쥔 몸(`Behavior::Ropeholder`). 몸 · 빠르기 · 고리 · 돌진의 수치는 깨진 종지기의 것을 빌리고
/// (몸은 제 것 — 0385 `ropeholder.glb`, 키는 종지기와 같은 3 m), 고리는 당김마다 하나(2단계 둘). 체력은 넷째(1600)에서 한 걸음 더
/// (등급 5 — 0384 10절: 3 → 4의 기울기를 잇는다). 고리만은 제 것: 줄에서 나오지 않으니 당김의 고리가 싸움터 끝까지 간다(9차 QA —
/// 종지기의 9 m면 줄에서 10 ~ 13 m의 자리에서 원거리로 한 대도 안 맞고 이겼다).
pub static ROPEHOLDER: Def = Def {
    kind: Kind::Ropeholder,
    name: |s: &Strings| s.boss_ropeholder,
    hp: 1800,
    radius: 1.1,
    wave_radius: 27.0,
    rings: 1,
    shards: 3,
    embers: 34,
    behavior: Behavior::Ropeholder,
    model: "ropeholder",
    ..BELLKEEPER
};

/// 떨림벌레(0384): 판 곁의 낮은 벌레(키 0.6 m). 체력은 잔재의 0.6배 → 눈금에 맞춰 20(포자 버섯과 같다 — 무리로 둔다), 느리다. 내려치기는 둘레 원판(1.8 m)이고 예고는
/// 울림판의 예고와 같다(`PLATE_TELE` — 판 곁이면 판과 한 박자). 박자 변주는 없다(들리는 소리가 곧 박자). 몸은 제 것(0385
/// `tremor.glb` — 등이 엎어 놓은 작은 종인 공벌레, 내려치기는 종째 엎어 친다).
pub static TREMOR: Def = Def {
    kind: Kind::Tremor,
    name: |s: &Strings| s.enemy_tremor,
    hp: 20,
    radius: 0.4,
    height: 0.6,
    speed: 1.5,
    reach: 1.8,
    tele: crate::tuning::PLATE_TELE,
    recover: 1.0,
    rhythm: STEADY,
    behavior: Behavior::Tremor,
    model: "tremor",
    ..HUSK
};

/// 줄 매달이(0384): 잔재의 체력(30) · 키(1.5 m)를 빌린다. 매달린 동안의 잡기는 몸 둘레 원판(1.6 m), 예고는 판과 같은 1초(`HANG_TELE`),
/// 잡은 뒤의 쉼은 들어 올린 동안(`HANG_HOLD`) — 땅에 떨어진 뒤의 내려치기도 같은 박자다(늦고 길다 — 떨어진 몸). 박자 변주는 없다.
/// 몸은 제 것(0385 `hanger.glb` — 긴 팔의 늘보원숭이, 매달린 동안은 두 팔로 줄을 쥔다).
pub static HANGER: Def = Def {
    kind: Kind::Hanger,
    name: |s: &Strings| s.enemy_hanger,
    hp: 30,
    speed: 2.2,
    reach: 1.6,
    tele: crate::tuning::HANG_TELE,
    recover: crate::tuning::HANG_HOLD,
    rhythm: STEADY,
    behavior: Behavior::Hanger,
    model: "hanger",
    ..HUSK
};

/// 소리 삼키는 달팽이(0384 7절 — 울림이 머무는 곳의 필드 보스): 체력은 보스 모의로(`balance::snail_fight_length`). 몸은 제 것
/// (0385 `snail.glb` — 귓바퀴 같은 나선 껍질 안의 호박빛, 껍질에 숨지 않는다). 판 위의 수는 `tuning::SNAIL_*`. 반지름 1.2는 판(반지름
/// `PLATE_R`) 가운데에 앉아도 판 가장자리에 선 방랑자가 쓸기에 닿는 크기다. 빠르기는 판 밖의 기는 빠르기(방랑자보다 한참 느리다).
/// 타입: 젖은 살이라 불이 덜 붙고(잔불 0.75) 소리를 먹는 몸이라 울림이 덜 들고(0.5) 무른 살이라 날카로운 것이 잘 든다(1.25).
pub static SNAIL: Def = Def {
    kind: Kind::Snail,
    name: |s: &Strings| s.boss_snail,
    hp: 3000,
    radius: 1.2,
    height: 1.8,
    speed: 1.4,
    // 껍질 쓸기: 몸 앞의 넓은 부채꼴.
    reach: 3.0,
    tele: 0.9,
    recover: 1.1,
    arc: 120.0,
    // 미끄러져 들이받기: 판 위에서 떨어진 방랑자에게(예고 길게 — 판에서 미끄러져 나온다).
    charge_range: 10.0,
    charge_tele: 0.9,
    charge_speed: 9.0,
    charge_time: 0.8,
    // 내뱉는 고리: 곁방 끝까지(판에서 가장 먼 바닥 18.9 m — 10차 QA), 8 m 밖은 빨라진다(`tuning::SNAIL_RING_NEAR`).
    wave_tele: 1.0,
    wave_radius: 20.0,
    wave_speed: 7.0,
    guard_arc: 0.0,
    veil: false,
    plant_range: 0.0,
    plant_r: 0.0,
    retreat: 0.0,
    rings: 0,
    shards: 0,
    rhythm: Rhythm {
        delay: 0.3,
        fast: 0.1,
        chain: 0.0,
        gaps: &[],
        feint: 0.0,
    },
    behavior: Behavior::Snail,
    boss: true,
    embers: 20,
    ail: [0.75, 0.5, 1.0, 1.0, 1.0, 1.25, 1.0, 1.0],
    model: "snail",
    field: true,
};

/// 여섯째 문지기 쥔 것(0386 7절 · 9절 4). 체력 = 마디 다섯의 닳음의 합(`GRASP_KNOT_WEAR` × `GRASP_FINGERS` = 1500 — 다른 문지기보다
/// 작은 것은 스킬 · 광역이 마디를 닳게 하지 않아서다). 걷지 않는다(빠르기 0). 손바닥 내려치기는 둘레 원판 `reach`(서쪽 · 동쪽 줄의
/// 마디 4 m를 덮는다 — 끌려와 마디에 닿으면 손바닥 밑이다), 예고 1초(받아친다), 쉼 1.4초. 2단계의 뿌리 고리는 싸움터를 덮는
/// 16 m를 7 m/s로 — 예고 1.3초는 2단계 배율(0.75)을 곱해 줄의 예고 1초와 거의 함께 끝난다(고리가 퍼질 때 끌림이 시작한다).
/// 박자 변주는 늦음만 조금(손이 무겁다). 몸은 제 것(0387 `grasp.glb` — 바닥에서 솟은 큰 뿌리 손, 손가락 다섯이 마디 쪽을 쥔다, 높이
/// 3.0m — 키 · 반지름은 종지기의 것 그대로 맞는다).
pub static GRASP: Def = Def {
    kind: Kind::Grasp,
    name: |s: &Strings| s.boss_grasp,
    hp: crate::tuning::GRASP_KNOT_WEAR * crate::tuning::GRASP_FINGERS as i32,
    radius: 1.4,
    speed: 0.0,
    reach: 4.5,
    tele: 1.0,
    recover: 1.4,
    charge_range: 0.0,
    wave_tele: 1.3,
    wave_radius: 16.0,
    wave_speed: 7.0,
    rings: 1,
    shards: 0,
    rhythm: Rhythm {
        delay: 0.3,
        fast: 0.0,
        chain: 0.0,
        gaps: &[],
        feint: 0.0,
    },
    behavior: Behavior::Grasp,
    embers: 38,
    model: "grasp",
    ..BELLKEEPER
};

/// 엮인 잔재(0386 6절): 잔재의 몸 · 수를 빌린다(회색 박스 — 0386 9절 7). 체력은 잔재의 `BOUND_HP_MUL`배를 눈금(`HP_UNIT`)에
/// 맞춰(30 × 0.7 = 21 → 20) — 셋이 한 무리라 하나는 가볍다.
pub static BOUND: Def = Def {
    kind: Kind::Bound,
    name: |s: &Strings| s.enemy_bound,
    hp: (HUSK.hp as f32 * crate::tuning::BOUND_HP_MUL / crate::tuning::HP_UNIT as f32).round()
        as i32
        * crate::tuning::HP_UNIT,
    behavior: Behavior::Bound,
    ..HUSK
};

/// 뿌리 손(0386 6절): 체력은 가시짐승과 같은 20. 걷지 않는다(빠르기 0 — 늘 처음 선 자리). 잡기는 몸 둘레 원판(`HAND_REACH`), 예고
/// `HAND_TELE`, 잡은 뒤 쉬는 `HAND_REST`(잇달아 잡히지 않게). 박자 변주는 없다. 몸은 가시짐승을 빌린다(회색 박스 — 낮은 몸이 바닥에서
/// 솟은 손으로 읽힌다, 0386 9절 7).
pub static ROOT_HAND: Def = Def {
    kind: Kind::RootHand,
    name: |s: &Strings| s.enemy_root_hand,
    hp: 20,
    radius: 0.45,
    height: 1.1,
    speed: 0.0,
    reach: crate::tuning::HAND_REACH,
    tele: crate::tuning::HAND_TELE,
    recover: crate::tuning::HAND_REST,
    rhythm: STEADY,
    behavior: Behavior::Hand,
    model: "thorn_beast",
    ..HUSK
};

/// 뿌리 뜯는 굴벌레(0386 7절 · 9절 5 — 뿌리의 안쪽의 필드 보스): 체력은 바로 앞 지역의 필드 보스(달팽이 3000)와 같게 — 보스 모의
/// (`balance::borer_fight_length`)로 2000 · 2400 · 3000 · 3600을 훑어 달팽이의 이기는 몫에 가장 가까운 것(그래도 조금 쉽다 — 땅속 동안은
/// 치지 못해 싸움이 길다, 0386 9절 5에 수를 적었다). 몸은 제 것(0387 `borer.glb` — 뒤로 눕고 앞몸을 세운 굼벵이, 높이 1.7m · 길이
/// 2.4m, 원점이 바닥이라 굴에서 솟는 동안 선 앞몸이 바닥 밑에서 나온다). 땅속의
/// 수는 `tuning::BORER_*`. 빠르기는 땅 위에서 굴로 기어가는 빠르기(방랑자보다 느리다 — 굴로 가는 동안이 치는 때). 물기는 좁은 부채꼴,
/// 돌진은 굴에서 솟구친 자리에서 곧게(받아친다 — 10 m 남짓). 박자 변주는 늦음 조금 · 빠름 조금(돌진은 굴리지 않는다).
/// 타입: 뿌리를 먹고 사는 몸이라 뿌리가 덜 들고(0.5) 땅의 울림이 몸을 흔든다(1.25).
pub static BORER: Def = Def {
    kind: Kind::Borer,
    name: |s: &Strings| s.boss_borer,
    hp: 3000,
    radius: 0.9,
    height: 1.7,
    speed: 3.2,
    // 물기: 몸 앞의 좁은 부채꼴.
    reach: 3.0,
    tele: 0.8,
    recover: 1.2,
    arc: 70.0,
    // 솟구쳐 갉으며 돌진: 굴에서 곧장(고르는 수가 아니라 솟구침에 잇는다 — `charge_range`는 쓰지 않는다).
    charge_range: 0.0,
    charge_tele: 0.7,
    charge_speed: 11.0,
    charge_time: 0.9,
    wave_tele: 0.0,
    wave_radius: 0.0,
    wave_speed: 0.0,
    guard_arc: 0.0,
    veil: false,
    plant_range: 0.0,
    plant_r: 0.0,
    retreat: 0.0,
    rings: 0,
    shards: 0,
    rhythm: Rhythm {
        delay: 0.25,
        fast: 0.1,
        chain: 0.0,
        gaps: &[],
        feint: 0.0,
    },
    behavior: Behavior::Borer,
    boss: true,
    embers: 20,
    ail: [1.0, 0.5, 1.25, 1.0, 1.0, 1.0, 1.0, 1.0],
    model: "borer",
    field: true,
};

/// 뿌리 들쥐(0386 6절 — 생명체): 이끼먹이처럼 공격도 잔불도 없다. 몸은 이끼먹이를 빌려 `RAT_SCALE`배로 줄여 그린다(`Enemy::body_scale`
/// — 회색 박스, 0386 9절 7). 판정의 몸도 그만큼 작다. 빠르기는 `Enemy::scurry`가 `RAT_SPEED`로 쓴다(여기 값은 쓰지 않는다).
pub static ROOT_RAT: Def = Def {
    kind: Kind::RootRat,
    name: |s: &Strings| s.creature_root_rat,
    hp: 10,
    radius: 0.32 * crate::tuning::RAT_SCALE,
    height: 0.6 * crate::tuning::RAT_SCALE,
    speed: crate::tuning::RAT_SPEED,
    behavior: Behavior::Scurry,
    ..MOSSGRAZER
};

/// 실 거미(0388 6절 — 생명체): 들쥐처럼 공격도 잔불도 없다. 몸은 제 몸 `thread_spider`(Stage 7 QA 6단계 ① — 빌린 이끼먹이의
/// 0.4배는 15px 남짓이라 거미로 읽히지 않았다: 둥근 배 + 다리 여덟, 다리 끝까지 0.93m). 판정의 몸은 그대로 이끼먹이의 `SPIDER_SCALE`배
/// (해 없는 생물 — 몸이 걸리는 데가 없다). 빠르기는 `World::tick_spiders`가 읽는다.
pub static THREAD_SPIDER: Def = Def {
    kind: Kind::ThreadSpider,
    name: |s: &Strings| s.creature_thread_spider,
    hp: 10,
    radius: 0.32 * crate::tuning::SPIDER_SCALE,
    height: 0.6 * crate::tuning::SPIDER_SCALE,
    speed: crate::tuning::SPIDER_SPEED,
    behavior: Behavior::Climb,
    model: "thread_spider",
    ..MOSSGRAZER
};

/// 일곱째 문지기 다시 맺힌 매듭(0388 7절 · 9절 4). 체력 = 매듭 셋의 합(`KNOT_HP` × `KNOT_STRANDS` — 빈 자리의 몸이 든다, 매듭마다
/// `KNOT_HP`는 `World::spawn`이 매듭을 세울 때 넣는다). 걷지 않는다(빠르기 0). 곁의 휘두름은 매듭 곁 `KNOT_LASH_R`의 부채꼴(예고
/// `KNOT_LASH_TELE` — 받아친다), 쉼 1.2초. 2단계의 고리는 빈 자리에서 울타리의 처음 넓이까지 7 m/s — 예고는 2단계 배율(0.75)을
/// 곱해 조이기의 길 예고(`KNOT_PULL_TELE`)와 함께 끝난다(실이 팽팽해지는 순간 고리가 퍼진다). 박자 변주는 늦음만 조금(실이 무겁다).
/// 몸은 `knot.glb`(0389 — 감긴 실의 큰 매듭, 도감 그림도 이것). 빈 자리는 렌더가 제 돌 몸 `empty_seat.glb`로 그린다.
pub static KNOT: Def = Def {
    kind: Kind::Knot,
    name: |s: &Strings| s.boss_knot,
    hp: crate::tuning::KNOT_HP * crate::tuning::KNOT_STRANDS as i32,
    radius: 1.1,
    height: 3.0,
    speed: 0.0,
    reach: crate::tuning::KNOT_LASH_R,
    tele: crate::tuning::KNOT_LASH_TELE,
    recover: 1.2,
    arc: 120.0,
    charge_range: 0.0,
    wave_tele: crate::tuning::KNOT_PULL_TELE / crate::enemy::ROUSED_TELE,
    wave_radius: crate::tuning::KNOT_WAVE_R,
    wave_speed: 7.0,
    rings: 1,
    shards: 0,
    rhythm: Rhythm {
        delay: 0.25,
        fast: 0.0,
        chain: 0.0,
        gaps: &[],
        feint: 0.0,
    },
    behavior: Behavior::Knot,
    embers: 40,
    model: "knot",
    ..BELLKEEPER
};

/// 실 감긴 잔재(0388 6절): 잔재의 몸 · 수 · 체력을 빌린다(회색 박스 — 실은 렌더가 긋는다, 0388 9절 7). 단단함은 체력이 아니라
/// 받는 피해의 배(`STRUNG_TAKE`)와 휘청하지 않는 몸이다.
pub static STRUNG: Def = Def {
    kind: Kind::Strung,
    name: |s: &Strings| s.enemy_strung,
    behavior: Behavior::Strung,
    ..HUSK
};

/// 모으는 것(0388 6절): 체력은 한 눈금(무르다 — 등급이 곱한다), 잔재보다 빠르다. 할퀴기는 좁은 부채꼴(받아친다). 박자 변주는 없다.
/// 몸은 가시짐승을 빌린다(회색 박스 — 낮고 작은 몸, 0388 9절 7).
pub static GATHERER: Def = Def {
    kind: Kind::Gatherer,
    name: |s: &Strings| s.enemy_gatherer,
    hp: 10,
    radius: 0.45,
    height: 1.1,
    speed: 4.0,
    reach: 1.3,
    tele: 0.5,
    recover: 0.9,
    arc: 100.0,
    rhythm: STEADY,
    behavior: Behavior::Gather,
    model: "thorn_beast",
    ..HUSK
};

/// 먼지 잔재(0390 6절): 잔재의 수 · 체력 그대로, 몸은 제 것(0391 `dust_husk.glb` — 동작은 잔재의 표). 마른 몸이라 잔불이 잘 붙는 것은 잔재 그대로.
pub static DUST_HUSK: Def = Def {
    kind: Kind::DustHusk,
    name: |s: &Strings| s.enemy_dust_husk,
    behavior: Behavior::Dusty,
    model: "dust_husk",
    ..HUSK
};

/// 물 찾는 뿌리벌레(0390 6절): 마른 동안의 수 — 여리고(잔재보다 낮다) 잔재보다 빠르다. 물기는 좁은 부채꼴(받아친다). 박자 변주는
/// 없다. 몸은 제 것(0391 `root_weevil.glb` — 주둥이가 긴 바구미).
pub static GRUB: Def = Def {
    kind: Kind::Grub,
    name: |s: &Strings| s.enemy_grub,
    hp: 20,
    radius: 0.45,
    height: 1.1,
    speed: 3.8,
    reach: 1.3,
    tele: 0.5,
    recover: 0.9,
    arc: 100.0,
    rhythm: STEADY,
    behavior: Behavior::Thirsty,
    model: "root_weevil",
    ..HUSK
};

/// 실 먹는 좀벌레(0388 7절 · 9절 5 — 빈 자리의 필드 보스). 체력은 모의(`balance::moth_fight`)로 앞 필드 보스들 곁에 맞췄다
/// (0388 9절 5의 표). 미끄러지는 돌진은 다리 하나를 건너는 길이(10 m 남짓 — 받아친다), 실가루 뿜기는 그보다 멀리서 방랑자 자리에
/// 원판(예고 `MOTH_SPIT_TELE`). 기는 빠르기는 방랑자보다 느리다(뒤쫓아 친다 — 다만 그 다리는 곧 가늘어진다). 타입: 마른 실을
/// 먹는 몸이라 잔불이 잘 붙고(1.25) 솜털이 칼끝을 무디게 한다(0.75). 몸은 `moth.glb`(0389 — 바랜 은빛의 큰 좀).
pub static MOTH: Def = Def {
    kind: Kind::Moth,
    name: |s: &Strings| s.boss_moth,
    // 0404: 2400 → 2600(+8% — `tuning::KNOT_HP`와 같은 원칙).
    hp: 2600,
    radius: 0.9,
    height: 1.7,
    speed: 2.8,
    // 닿는 거리(돌진이 붙은 몸을 치는 폭의 잣대 · 시험) — 무는 수는 없다.
    reach: 2.6,
    tele: 0.8,
    recover: 1.1,
    arc: 70.0,
    charge_range: 10.0,
    charge_tele: 0.75,
    charge_speed: 10.0,
    charge_time: 1.0,
    wave_tele: 0.0,
    wave_radius: 0.0,
    wave_speed: 0.0,
    guard_arc: 0.0,
    veil: false,
    plant_range: 14.0,
    plant_r: 1.8,
    retreat: 0.0,
    rings: 0,
    shards: 0,
    // 휘두르지 않으니 박자를 굴리지 않는다(돌진 · 뿜기 — 예고의 길이는 2단계 배율만).
    rhythm: STEADY,
    behavior: Behavior::Moth,
    boss: true,
    embers: 20,
    ail: [1.25, 1.0, 1.0, 1.0, 1.0, 0.75, 1.0, 1.0],
    model: "moth",
    field: true,
};

/// 여덟째 문지기 마른 우물지기(0390 7절 · 9절 4). 체력은 모의(`balance::well_fight`)로 골랐다. 몸은 `wellkeeper.glb`(0391).
pub static WELLKEEPER: Def = Def {
    kind: Kind::Wellkeeper,
    name: |s: &Strings| s.boss_well,
    // 0404: 2600 → 3000(+15% — `tuning::KNOT_HP`와 같은 원칙).
    hp: 3000,
    radius: 1.1,
    speed: 3.0,
    reach: 4.0,
    tele: 0.85,
    recover: 1.0,
    arc: 110.0,
    // 돌진하지 않는다 — 떨어진 방랑자에게는 흙을 붓는다.
    charge_range: 0.0,
    charge_tele: 0.0,
    charge_speed: 0.0,
    charge_time: 0.0,
    // 내려찍기의 고리(와 2단계 우물가 내려찍기의 예고).
    wave_tele: 1.0,
    wave_radius: 8.5,
    wave_speed: 8.0,
    // 붓기: 닿는 거리와 원판.
    plant_range: 20.0,
    plant_r: 2.0,
    rings: 1,
    shards: 0,
    rhythm: Rhythm {
        delay: 0.3,
        fast: 0.2,
        chain: 0.3,
        gaps: &[0.5],
        feint: 0.0,
    },
    behavior: Behavior::Wellkeeper,
    embers: 45,
    model: "wellkeeper",
    ..BELLKEEPER
};

/// 물 나르는 작은 것(0390 6절 — 생명체): 들쥐처럼 공격도 잔불도 없다. 몸은 제 것(0391 `water_bearer.glb` — 새끼 도롱뇽), 머리에 물방울을
/// 인다(렌더가 얹는다).
pub static WATER_BEARER: Def = Def {
    kind: Kind::WaterBearer,
    name: |s: &Strings| s.creature_water_bearer,
    hp: 10,
    radius: 0.18,
    height: 0.5,
    speed: 1.1,
    behavior: Behavior::Climb,
    model: "water_bearer",
    ..MOSSGRAZER
};

/// 수액 찾는 사슴벌레(0390 7절 · 9절 5 — 목마른 뿌리의 필드 보스). 체력은 모의(`balance::beetle_fight`)로 앞 필드 보스들 곁에
/// 맞췄다(0390 9절 5의 표). 타입: 마른 껍질이라 잔불이 잘 붙고(1.25) 칼끝이 미끄러진다(0.75).
pub static BEETLE: Def = Def {
    kind: Kind::Beetle,
    name: |s: &Strings| s.boss_beetle,
    // 0404: 2400 → 2800(+17% — `tuning::KNOT_HP`와 같은 원칙).
    hp: 2800,
    radius: 1.2,
    height: 1.9,
    speed: 3.0,
    // 집기: 멀지만 좁다 — 옆으로 비켜도 빈다.
    reach: 3.6,
    tele: 0.75,
    recover: 1.0,
    arc: 60.0,
    // 들이받기: 터(26 m)의 반을 건넌다.
    charge_range: 13.0,
    charge_tele: 0.85,
    charge_speed: 12.0,
    charge_time: 1.2,
    wave_tele: 0.0,
    wave_radius: 0.0,
    wave_speed: 0.0,
    guard_arc: 0.0,
    veil: false,
    // 토막 던지기.
    plant_range: 16.0,
    plant_r: 2.2,
    retreat: 0.0,
    rings: 0,
    shards: 0,
    rhythm: Rhythm {
        delay: 0.3,
        fast: 0.15,
        chain: 0.25,
        gaps: &[0.55],
        feint: 0.0,
    },
    behavior: Behavior::Beetle,
    boss: true,
    embers: 20,
    ail: [1.25, 1.0, 1.0, 1.0, 1.0, 0.75, 1.0, 1.0],
    model: "sap_beetle",
    field: true,
};

/// 아홉째 문지기 놓지 못한 실(0392 5절 — 가칭). 곧은 뿌리(몸)와 마디 넷이 같은 종이다(`Behavior::Holdfast`). **체력 칸은 체력이
/// 아니라 쥔 정도다**: 몸의 `hp` = 남은 칸의 합(마디 넷 × 세 칸 = 열둘 — 월드가 맞춘다), 마디 하나는 `HOLD_CELLS`. 어떤 타도 들지
/// 않는다(`Enemy::palm`). 수는 월드가 건다: 마디의 당김(`Atk::Hook` — `charge_*` 칸이 예고 · 길이), 뿌리의 고리(`wave_*`) · 고리 둘
/// (`rings`) · 솟는 줄. 박자 변주는 없다(예고의 모양과 답은 처음 배운 그대로 — 0392 5절). 몸은 쥔 것의 것을 빌린다(제 몸은 9절 10).
pub static HOLDFAST: Def = Def {
    kind: Kind::Holdfast,
    name: |s: &Strings| s.boss_hold,
    hp: crate::tuning::HOLD_CELLS * crate::tuning::HOLD_KNOTS as i32,
    radius: 1.4,
    speed: 0.0,
    reach: 0.0,
    recover: 0.5,
    charge_range: 0.0,
    charge_tele: crate::tuning::HOLD_PULL_TELE,
    charge_speed: crate::tuning::HOLD_STRAND_LEN,
    charge_time: 1.0,
    wave_tele: crate::tuning::HOLD_ACT_TELE,
    wave_radius: crate::tuning::HOLD_RING_R,
    wave_speed: crate::tuning::HOLD_RING_SPEED,
    rings: 2,
    rhythm: Rhythm {
        delay: 0.0,
        fast: 0.0,
        chain: 0.0,
        gaps: &[],
        feint: 0.0,
    },
    behavior: Behavior::Holdfast,
    embers: 50,
    ail: [1.0; crate::status::N],
    model: "holdfast",
    ..WARDEN
};

pub static ALL: [&Def; 39] = [
    &HUSK,
    &THORN,
    &WARDEN,
    &SHELL,
    &POD,
    &BELLKEEPER,
    &MOSSWARD,
    &OVERSEER,
    &REPEATER,
    &PACKBEARER,
    &MOSSGRAZER,
    &STAG,
    &LAMPBEARER,
    &SHROUDED,
    &SPORECAP,
    &CARTRIDER,
    &HERMIT,
    &ROLLER,
    &EEL,
    &ROPEHOLDER,
    &TREMOR,
    &HANGER,
    &SNAIL,
    &GRASP,
    &BOUND,
    &ROOT_HAND,
    &BORER,
    &ROOT_RAT,
    &KNOT,
    &STRUNG,
    &GATHERER,
    &MOTH,
    &THREAD_SPIDER,
    &WELLKEEPER,
    &DUST_HUSK,
    &GRUB,
    &BEETLE,
    &WATER_BEARER,
    &HOLDFAST,
];

/// 종류의 줄(표 `ALL`에서 찾는다 — 새 종류 = `Kind` 한 줄 + 표 한 줄, 빠뜨리면 시험이 잡는다).
pub fn def(kind: Kind) -> &'static Def {
    ALL.iter()
        .find(|d| d.kind == kind)
        .copied()
        .unwrap_or(&HUSK)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 0270 D: 고요한 사슴의 모델은 뿔 때문에 판정의 키(머리까지 2.4m)보다 훨씬 크다(뿔 끝 3.6m) — 도감 그림은 모델의 꼭대기에
    /// 맞춘다(`render::items::TALL_MODEL`). 등잔 진 잔재(0348)도 그렇다: 등의 틀이 키(1.5m)보다 높다(1.98m). 다른 종의 모델은
    /// 판정의 키와 거의 같다(보던 그림이 바뀌지 않는다).
    #[test]
    fn only_antlers_and_the_lamp_frame_tower_over_the_hit_height() {
        for d in ALL {
            let top = crate::models::bytes(d.model)
                .and_then(|b| crate::model::Model::from_bytes(b).ok())
                .and_then(|m| m.rest_top())
                .unwrap_or_else(|| panic!("{:?}: no model {}", d.kind, d.model));
            // 뿌리 들쥐(0386 6절)는 빌린 이끼먹이의 몸을 줄여 그린다(`Enemy::body_scale`).
            // 실 거미는 제 몸(Stage 7 QA 6단계 ①)이라 줄이지 않는다 — 다리는 옆으로 펼쳐지고 꼭대기는 판정의 키 밑.
            let top = top
                * match d.behavior {
                    Behavior::Scurry => crate::tuning::RAT_SCALE,
                    _ => 1.0,
                };
            let tall = top > d.height * crate::render::items::TALL_MODEL;
            assert_eq!(
                tall,
                matches!(d.kind, Kind::Stag | Kind::Lampbearer),
                "{:?}: {top} vs {}",
                d.kind,
                d.height
            );
        }
        assert!((STAG.height - 2.4).abs() < 0.01);
    }

    #[test]
    fn every_kind_has_one_row_with_sane_numbers() {
        for d in ALL {
            assert_eq!(def(d.kind).kind, d.kind);
            assert!(d.hp > 0 && d.radius > 0.0 && d.height > 0.0);
            // 박힌 손 · 쥔 것(0386) · 다시 맺힌 매듭(0388) · 놓지 못한 실(0392)만 걷지 않는다.
            assert_eq!(
                d.speed > 0.0,
                !matches!(
                    d.behavior,
                    Behavior::Hand | Behavior::Grasp | Behavior::Knot | Behavior::Holdfast
                ),
                "{:?}",
                d.kind
            );
            match d.behavior {
                Behavior::Melee => assert!(d.reach > d.radius, "{:?}", d.kind),
                // 엮인 잔재(0386): 잔재의 수 그대로, 체력만 잔재보다 가볍다(셋이 한 무리) — 눈금(`HP_UNIT`) 위.
                Behavior::Bound => {
                    assert!(d.reach > d.radius && !d.boss);
                    assert_eq!(d.hp, 20);
                    assert!(d.hp < HUSK.hp && d.hp % crate::tuning::HP_UNIT == 0);
                }
                // 실 감긴 잔재(0388): 잔재의 수 · 체력 그대로 — 단단함은 받는 피해의 배. 매듭은 칼끝이 닿는 거리보다 멀리 따라온다.
                Behavior::Strung => {
                    use crate::tuning::{STRUNG_KNOT_R, STRUNG_TAKE, STRUNG_TRAIL};
                    assert!(d.reach > d.radius && !d.boss && d.hp == HUSK.hp);
                    assert!(STRUNG_TAKE < 1.0 && STRUNG_TRAIL - STRUNG_KNOT_R > d.reach);
                    assert!((2.0..=4.0).contains(&STRUNG_TRAIL));
                }
                // 모으는 것(0388): 무르고(한 눈금) 잔재보다 빠르다. 끌어모으기는 쓰러진 자리를 찾는 시간 안에 끝난다.
                Behavior::Gather => {
                    use crate::tuning::{GATHER_TIME, GATHER_WINDOW, HP_UNIT};
                    assert!(d.reach > d.radius && !d.boss && d.hp == HP_UNIT);
                    assert!(d.speed > HUSK.speed && d.arc < 180.0);
                    assert!(GATHER_TIME < GATHER_WINDOW);
                }
                // 먼지 잔재(0390): 잔재의 수 그대로. 먼지는 걷힌 뒤에 다시 인다 — 한 마리가 화면을 덮지 않는다.
                Behavior::Dusty => {
                    use crate::tuning::{DUST_R, DUST_REST, DUST_TIME};
                    assert!(d.reach > d.radius && !d.boss && d.hp == HUSK.hp);
                    assert!(DUST_REST > DUST_TIME * 2.0 && DUST_R > d.reach);
                }
                // 뿌리벌레(0390): 마른 동안 잔재보다 여리고 빠르다. 다 마시면 잔재보다 느리고 단단하다.
                Behavior::Thirsty => {
                    use crate::tuning::{GRUB_FULL_SPEED, GRUB_FULL_TAKE, GRUB_SEEK, LEASH_RANGE};
                    assert!(d.reach > d.radius && !d.boss && d.hp < HUSK.hp);
                    assert!(d.speed > HUSK.speed && d.speed * GRUB_FULL_SPEED < HUSK.speed);
                    assert!(d.hp as f32 / GRUB_FULL_TAKE > HUSK.hp as f32);
                    assert!(GRUB_SEEK < LEASH_RANGE && d.arc < 180.0);
                }
                // 뿌리 손(0386): 잡기가 몸보다 넓고, 잡은 뒤 쉬는 틈이 잡혀 있는 동안보다 길다(잇달아 묶이지 않는다).
                Behavior::Hand => {
                    use crate::tuning::{HAND_HOLD, HAND_REACH, HAND_REST, HAND_SUNK};
                    assert!(d.reach > d.radius && !d.boss);
                    assert_eq!(d.reach, HAND_REACH);
                    assert!(HAND_REST > HAND_HOLD && HAND_SUNK > HAND_REST);
                }
                // 굴벌레(0386 9절 5): 물기가 몸보다 멀리 닿고, 돌진이 물기보다 멀리 · 솟구치는 둘레가 몸보다 넓다. 땅속은 2단계가 짧고,
                // 굴에 닿았다고 치는 거리는 몸보다 작다. 땅 위에서 기는 빠르기는 방랑자보다 느리다.
                Behavior::Borer => {
                    use crate::tuning::{
                        BORER_HEAVE, BORER_HEAVE_R, BORER_HOLE_NEAR, BORER_UNDER,
                        BORER_UNDER_ROUSED,
                    };
                    assert!(d.boss && d.field && d.reach > d.radius && d.speed < 4.0);
                    assert!(d.charge_speed * d.charge_time > d.reach + 4.0 && d.charge_tele > 0.0);
                    assert!(BORER_HEAVE_R > d.radius + 1.0 && BORER_HEAVE > 0.5);
                    assert!(BORER_UNDER > BORER_UNDER_ROUSED && BORER_UNDER_ROUSED > 0.0);
                    assert!(BORER_HOLE_NEAR < d.radius);
                }
                // 실 먹는 좀벌레(0388 7절): 돌진이 몸보다 멀리 가고 실가루는 돌진보다 멀리서 · 원판이 몸보다 넓다. 기는 빠르기는
                // 방랑자보다 느리고, 가는 다리는 2단계가 빨리 내려앉는다(처음 흔들림 `SEAM_SWAY`와 같은 결 — 한 걸음 비킬 틈은 남는다).
                Behavior::Moth => {
                    use crate::tuning::{MOTH_SPIT_TELE, MOTH_THIN_SWAY, MOTH_THIN_SWAY_ROUSED};
                    assert!(d.boss && d.field && d.reach > d.radius && d.speed < 4.0);
                    assert!(d.charge_speed * d.charge_time > d.reach + 4.0 && d.charge_tele > 0.0);
                    assert!(d.plant_range > d.charge_range && d.plant_r > d.radius);
                    assert!(MOTH_THIN_SWAY > MOTH_THIN_SWAY_ROUSED && MOTH_THIN_SWAY_ROUSED >= 0.5);
                    assert!(MOTH_SPIT_TELE > 0.5);
                }
                // 쥔 것(0386 7절): 손바닥 원판이 서쪽 · 동쪽 줄의 마디(손에서 4 m)를 덮고, 고리가 손바닥보다 넓고, 체력은 마디 닳음의
                // 합 — 2단계는 손가락이 반 넘게 펴진 뒤(남은 둘이 함께 당긴다).
                Behavior::Grasp => {
                    use crate::tuning::{GRASP_FINGERS, GRASP_KNOT_WEAR, GRASP_ROUSE_OPEN};
                    assert!(d.boss && !d.field && d.reach > 4.0 + crate::tuning::ROOT_KNOT_R * 0.5);
                    assert!(d.wave_radius > d.reach && d.wave_tele > 0.0);
                    assert_eq!(d.hp, GRASP_KNOT_WEAR * GRASP_FINGERS as i32);
                    assert_eq!(GRASP_FINGERS - GRASP_ROUSE_OPEN, 2);
                }
                // 다시 맺힌 매듭(0388 7절): 휘두름이 몸보다 멀리 닿고(곁 4 m), 2단계의 고리는 울타리의 처음 넓이까지 — 예고는 2단계
                // 배율을 곱하면 조이기의 길 예고와 같다. 체력은 매듭 셋의 합.
                Behavior::Knot => {
                    use crate::tuning::{KNOT_HP, KNOT_PULL_TELE, KNOT_STRANDS};
                    assert!(d.boss && !d.field && d.reach > d.radius + 2.0);
                    assert!(d.wave_radius >= crate::tuning::KNOT_FENCE_FULL);
                    assert!(
                        (d.wave_tele * crate::enemy::ROUSED_TELE - KNOT_PULL_TELE).abs() < 1e-4
                    );
                    assert_eq!(d.hp, KNOT_HP * KNOT_STRANDS as i32);
                }
                // 놓지 못한 실(0392 5절): 띠는 칸의 합(마디 넷 × 세 칸)이고 체력이 아니다. 스스로 치지 않는다(닿는 거리 0). 가닥은
                // 마디가 선 자리에서 뿌리 너머까지 닿고, 팽팽히 남는 동안이 받아친 가닥이 늘어진 동안보다 길다(받아치기를 안 쓰는
                // 길이 좁지 않다). 2단계는 쉼이 준다.
                Behavior::Holdfast => {
                    use crate::tuning::{
                        HOLD_CELLS, HOLD_KNOTS, HOLD_REST, HOLD_REST_ROUSED, HOLD_ROUSE_OPEN,
                        HOLD_SLACK, HOLD_SPREAD, HOLD_TAUT,
                    };
                    assert!(d.boss && !d.field && d.reach == 0.0);
                    assert_eq!(d.hp, HOLD_CELLS * HOLD_KNOTS as i32);
                    assert_eq!(d.hp, 12);
                    assert!(d.charge_speed * d.charge_time > HOLD_SPREAD * 2.0);
                    assert!(HOLD_TAUT > HOLD_SLACK && HOLD_REST_ROUSED < HOLD_REST);
                    assert!(HOLD_ROUSE_OPEN * 2 == HOLD_KNOTS && d.rings == 2);
                }
                // 터지는 것(0346): 예고 원판(= 안개)이 부풀기 시작하는 거리보다 넓다 — 부풀 때 선 자리는 늘 안개 안.
                Behavior::Burster => {
                    assert!(d.reach > crate::tuning::SPORE_NEAR && d.tele > 0.0 && !d.boss);
                }
                // 떨림벌레(0384): 둘레가 몸보다 넓고, 예고가 판의 예고와 같다(판 곁이면 한 박자).
                Behavior::Tremor => {
                    assert!(d.reach > d.radius && !d.boss);
                    assert_eq!(d.tele, crate::tuning::PLATE_TELE);
                }
                // 줄 매달이(0384): 잡기가 몸보다 넓고, 잡은 뒤 쉬는 동안이 들어 올린 동안이다(잡은 채 내려와 있다).
                Behavior::Hanger => {
                    assert!(d.reach > d.radius && !d.boss);
                    assert_eq!(d.recover, crate::tuning::HANG_HOLD);
                }
                // 소리 삼키는 달팽이(0384): 쓸기가 몸보다 멀리 닿고, 들이받기는 쓸기보다 먼 데서 · 내뱉는 고리는 판보다 넓다. 판 밖의
                // 기는 빠르기는 방랑자보다 한참 느리다(끌어내어 치는 틈).
                Behavior::Snail => {
                    use crate::tuning::{PLATE_R, SNAIL_GULPS, SNAIL_GULPS_ROUSED, SNAIL_SEAT_R};
                    assert!(
                        d.reach > d.radius && d.charge_range > d.reach + 1.0 && d.boss && d.field
                    );
                    assert!(d.wave_radius > PLATE_R && d.wave_tele > 0.0 && d.speed < 2.0);
                    assert!(SNAIL_GULPS > SNAIL_GULPS_ROUSED && SNAIL_GULPS_ROUSED > 0);
                    assert!(SNAIL_SEAT_R < PLATE_R);
                }
                // 마른 우물지기(0390 7절): 물을 든 휘두름도 고리보다는 가깝고, 붓기는 2단계의 끈 밖까지 닿는다. 끌려가 버티는 틈은 흙을 풀
                // 때보다 길고 물을 풀 때보다 짧다(물이 가장 큰 틈).
                Behavior::Wellkeeper => {
                    use crate::tuning::{
                        WELL_BRACE, WELL_FILL, WELL_LADEN_REACH, WELL_SCOOP, WELL_TETHER,
                    };
                    assert!(d.boss && !d.field && d.reach > d.radius + 1.0);
                    assert!(d.reach * WELL_LADEN_REACH < d.wave_radius && d.plant_r > 0.0);
                    assert!(d.plant_range > WELL_TETHER * 2.0);
                    assert!(WELL_SCOOP < WELL_BRACE && WELL_BRACE < WELL_FILL);
                }
                // 수액 찾는 사슴벌레(0390 7절): 집기는 좁고 돌진은 기둥 사이를 다 건널 만큼 길다. 토막은 돌진보다 멀리서 던진다.
                // 박힌 틈이 뒤집힌 틈보다 길다(자리를 잡아야 얻는 것이 더 크게).
                Behavior::Beetle => {
                    use crate::tuning::{BEETLE_CHARGE_MIN, BEETLE_FLIP, BEETLE_STUCK};
                    assert!(d.boss && d.field && d.arc <= 90.0 && d.reach > d.radius + 1.0);
                    assert!(
                        d.charge_speed * d.charge_time >= d.charge_range && d.charge_tele > 0.5
                    );
                    assert!(d.charge_range > BEETLE_CHARGE_MIN && BEETLE_CHARGE_MIN > d.reach);
                    assert!(d.plant_range > d.charge_range && d.plant_r > d.radius);
                    assert!(BEETLE_STUCK > BEETLE_FLIP);
                }
                Behavior::Charger
                | Behavior::Warden
                | Behavior::Bellkeeper
                | Behavior::Ropeholder
                | Behavior::Mossward
                | Behavior::Stag
                | Behavior::Overseer => {
                    assert!(d.reach > d.radius, "{:?}", d.kind);
                    assert!(d.charge_speed > 0.0 && d.charge_time > 0.0 && d.charge_tele > 0.0);
                }
                // 심는 적(0120): 멀리서 심고, 물러나는 거리는 심는 거리 안·원판보다 바깥.
                Behavior::Planter => {
                    assert!(d.plant_range > d.retreat && d.retreat > d.plant_r && d.plant_r > 0.0);
                }
                // 집 진 집게(0349): 쓸기가 몸보다 멀리 닿고, 조각을 던지는 거리는 쓸기보다 멀고, 둘레(숨기 끝)는 쓸기보다 넓다.
                Behavior::Hermit => {
                    assert!(d.reach > d.radius && d.charge_range > d.reach && d.shards > 0);
                    assert!(crate::tuning::HERMIT_SPIN_R > d.reach && d.boss && d.field);
                }
                // 씨앗 굴리기(0351): 차기가 몸(공까지 두른 원)보다 멀리 닿고, 돌진은 차기보다 먼 데서 시작해 그보다 길게 간다.
                Behavior::Roller => {
                    assert!(d.reach > d.radius && d.charge_range > d.reach && d.boss && d.field);
                    assert!(d.charge_speed * d.charge_time > d.charge_range && d.charge_tele > 0.0);
                    assert!(crate::tuning::SEED_CHARGE_MIN > d.reach);
                    assert!(crate::tuning::SEED_BALL_HP > 0);
                }
                // 고인 물의 뱀장어(0352): 물기가 물가(칸 가운데에서 1 m)를 넘어 닿고, 꼬리 쓸기는 그보다 넓고, 물 뿜기는 그보다
                // 멀리 닿는다 — 걷지 않고(돌진 없음) 헤엄만 친다.
                Behavior::Eel => {
                    use crate::tuning::{EEL_SPITS, EEL_TAIL_R};
                    assert!(d.reach > d.radius + 1.0 && EEL_TAIL_R > d.reach && d.boss && d.field);
                    assert!(d.plant_range > EEL_TAIL_R && d.plant_r > 0.0 && EEL_SPITS > 0);
                    assert!(d.charge_range == 0.0 && d.speed > 0.0);
                }
                // 이끼먹이(0185) · 뿌리 들쥐(0386) · 실 거미(0388): 치지 않고(닿는 거리 0) 잔불도 없다.
                Behavior::Grazer | Behavior::Scurry | Behavior::Climb => {
                    assert!(d.reach == 0.0 && d.embers == 0 && !d.boss)
                }
            }
            assert!((0.0..=180.0).contains(&d.guard_arc), "{:?}", d.kind);
            // 타입 배율(0223 V2): 0.5~1.5 — 면역도, 한 방도 없다.
            assert!(
                d.ail.iter().all(|m| (0.5..=1.5).contains(m)),
                "{:?}",
                d.kind
            );
        }
        // 문지기는 지역마다 하나(성소 문지기·깨진 종지기·이끼 덮인 문지기 0185) — 필드 보스(0270 D)는 따로 센다: 보스이되
        // 문지기가 아니고, 지역의 표(`StageDef::field`)에 선 것만큼.
        let keepers = ALL.iter().filter(|d| d.boss && !d.field).count();
        assert_eq!(keepers, crate::stage::REGIONS);
        let fields = ALL.iter().filter(|d| d.field).count();
        assert!(ALL.iter().filter(|d| d.field).all(|d| d.boss));
        assert_eq!(
            fields,
            crate::stage::STAGES
                .iter()
                .filter(|s| s.field.is_some())
                .count()
        );
    }
}
