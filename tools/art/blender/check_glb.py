#!/usr/bin/env python3
"""assets/models/*.glb 검사(블렌더 없이 python3만). 게임 로더(`src/model.rs`)가 기대하는 꼴인지 본다.

    python3 tools/art/blender/check_glb.py [glb ...]

파일마다: 노드 이름, 애니메이션 이름 + 가장 늦은 입력 시각(= 게임이 보는 길이), 이미지 수(정확히 1),
스킨 수(아마추어에서 생길 수 있음 — 괜찮다), 메시에 JOINTS_0/WEIGHTS_0이 없는지, 정점 수(노드가 쓰는 메시마다 합),
glow_ 노드, 텍스처 표본이 NEAREST인지, 삼각형 감김이 법선과 맞는지(뒤집힌 면).
문제가 하나라도 있으면 종료 코드 1.
"""
import glob
import json
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.abspath(os.path.join(HERE, "..", "..", ".."))

# 정점 예산(캐릭터 700, 보스 1600, 소품 400)
# wanderer: 0051 무기 넷(검·망치·지팡이·쇠뇌)이 한 모델에 있고 게임은 든 것만 보인다(나머지 크기 0). 0153: 몸을 정점 2,800·텍스처 512로 다시
# 줄이고 두건 꼬리·주머니를 더했다 — 보이는 정점은 약 3,200(한 그리기 호출 10,000 미만, 0135).
# 0155: 무기 넷·등잔을 상자 조합에서 제 꼴(잎 꼴 날·통 머리·굽은 활)로, 두건 꼭지 — 4,524(무기 넷이 1,233). 색인은 13,668 — 한 호출 15,000 아래를 지킨다.
# 0193: 스킨 몸(Meshy 리깅, 줄여 정점 2,963) + 무기 넷·등잔 그대로 — 4,196.
# 0272 2단계: 창(자루·촉·끈·천 조각 — 정점 백 남짓)을 더해 4,800 → 5,000(한 그리기 호출의 상한 10,000 · 색인 15,000은 그대로 지킨다).
# 0274 ④: 대검(긴 날 · 코등이 · 감긴 잔뿌리 · 두 손 손잡이 — 정점 232)을 더해 5,300 → 5,500(삼각형 4,885 = 색인 14,655 —
# 모든 부위를 합쳐도 한 그리기 호출의 색인 15,000 밑, 게임은 든 무기 하나만 그린다).
# 0274 ⑤: 낫(휜 날 여섯 마디 · 자루 · 고리 · 잔뿌리 — 정점 144, 삼각형 80)을 더해 5,500 → 5,650(삼각형 4,965 = 색인 14,895 —
# 모든 부위를 합쳐도 한 그리기 호출의 색인 15,000 밑을 지키려고 날의 밝은 선 · 자루 끝 구슬은 넣지 않았다).
# 0274 ⑥: 완드(막대 · 다섯 모의 잿빛 돌 — 삼각형 서른)를 더해 5,650 → 5,700(삼각형 4,995 = 색인 14,985 — 모든 부위를 합쳐도 한 그리기
# 호출의 색인 15,000 밑).
# charms: 0155에서 돌린 꼴·꺾인 관으로 다시(1,939) — 한 번에 하나만 그린다(아이콘은 캐시).
BUDGET = {"hermit": 4500, "sporecap": 800, "lampbearer": 1900, "shrouded": 1450, "hushed_stag": 8800, "mossgrazer": 900, "packbearer": 1000, "repeater": 1650, "mossward": 2600, "winchkeeper": 2600, "wanderer": 5700, "root_husk": 760, "thorn_beast": 780, "gatekeeper": 2600, "shellback": 780, "pod": 800, "bellkeeper": 1700, "res_hearth": 780, "res_water": 800, "res_cloth": 800,
          # 0068 장신구 여섯이 한 파일(게임은 하나씩만 그린다) — 하나 280 안팎. 2026-11-23 디테일(사장 "싸구려"): 장신구 아홉 + 덧옷 셋,
          # 메뉴는 파일 한 벌을 그리기 한 번에 넘긴다(다른 부위 크기 0) — 그래서 덧옷은 `garbs`로 나눴다(뿌리껍질 덧옷 1,500 안팎).
          "charms": 4600, "garbs": 3400,
          # 0301: 덧옷 다섯은 `garbs2`에(여덟 벌을 한 파일에 두면 색인 15,780 — 그리기 한 번의 한도 15,000을 넘는다).
          "garbs2": 2800,
          # 0139 다듬은 소품: 깎은 돌 하나가 정점 64(면마다 따로 — 각진 음영), 스테이지에 60개 안쪽이라 넉넉히.
          # 문은 하나뿐이고 널 여덟 + 띠 + 설주 돌이라 크다.
          "wall_segment": 960, "pillar_broken": 560, "root_clump": 480, "brazier": 440, "gate": 1900, "core_crystal": 400,
          "bell": 800, "rubble": 480, "chest": 560, "stone_tablet": 1100,  # 0242: 종 무늬·글 줄·금·이끼·조약돌(맵에 몇 개뿐)
          # 0142 주민의 생활 물건: 주민 하나에 하나(마을에 셋) — 돌 다섯 + 장작 + 불꽃, 장대 둘 + 천 두 벌.
          "work_fire": 520, "work_tent": 480,
          # 0265 무너진 아치(지도에 둘 — 숲 끝·성소 남쪽 벽) · 0267 쉬는 곳의 화톳불(지역에 몇 개 — 돌 고리·장작·불꽃).
          "arch_ruin": 1900, "hearth": 1150,
          # 0315 K3: 녹슨 방울이 남은 문은 마을에 하나 — 방울 몸·속 둘을 더해 문(400)보다 조금 크다.
          "burrow_door_bell": 480,
          # 0392 9절 9 실이 쥔 것 셋(뿌리 아래에 하나씩): 물건 + 바닥에서 올라온 가닥 + 감은 실(세모 단면의 나선 — 마디마다 면 셋).
          "held_bucket": 1250, "held_shard": 1800, "held_wheel": 1650,
          # 0394 받은 메시로 지은 소품(회색 상자였던 것): 받은 삼각형 그대로 — 수레는 짐과 바퀴 넷까지, 한 화면에 몇 개뿐.
          "rail_cart": 2300, "well_ring": 1050, "sap_pillar": 1000, "sap_stump": 600, "sap_chunk": 500, "sluice_handle": 560,
          "seam_knot": 750, "dirt_fall": 720,
          "thread_wall": 1050,
          # 0351 씨앗 굴리기(필드 보스 — 판에 하나): 몸은 Meshy가 부위마다 따로 지어 온 덩어리 그대로(삼각형 3,092 — 색인 9,276).
          # 씨앗 공도 하나뿐: 공 453 + 금 세 줄(`crack_geo` — 닳았을 때만 보인다) 234.
          "seedroller": 3500, "seedball": 800,
          # 고인 물의 뱀장어(0352 — 필드 보스): 받은 메시(정점 2,771)를 머리 · 굽이 · 꼬리로 잘라 다시 세운 것 — 굽이 둘은 같은 반쪽의 거울상 넷.
          "eel": 3500,
          # 울림이 머무는 곳(0385): 줄을 쥔 몸(문지기 — 정점 3,934)과 소리 삼키는 달팽이(필드 보스 — 3,565), 받은 메시 그대로
          # (부위로 가르며 솔기 정점이 갈라져 조금 는다 — 삼각형 3,790 · 3,665, 색인은 한 호출 15,000 밑).
          "ropeholder": 4100, "snail": 3700,
          # 떨림벌레 · 줄 매달이(0385 — Meshy 웹 Agent의 저폴리, 받은 그대로): 정점 1,292 · 1,476에 솔기가 조금 더한다.
          "tremor": 1450, "hanger": 1650,
          # 뿌리의 안쪽(0387): 쥔 것(문지기 — 받은 메시 정점 4,094에서 여섯째 손가락을 버리고 자른 자리를 메운 것)과 뿌리 뜯는
          # 굴벌레(필드 보스 — 정점 2,812), 받은 메시 그대로(부위로 가르며 솔기가 조금 는다).
          "grasp": 4200, "borer": 3200,
          # 빈 자리(0389): 다시 맺힌 매듭(문지기 — 받은 메시 정점 3,791)과 실 먹는 좀벌레(필드 보스 — 정점 3,698), 받은 메시 그대로
          # (부위로 가르며 솔기가 조금 는다) + 스크립트로 깎은 빈 자리(돌 — 정점 1,040, 깎은 면마다 정점을 따로 쓴다).
          "knot": 3900, "moth": 3850, "empty_seat": 1100,
          # 실 거미(0388 6절 · Stage 7 QA 6단계 ① — 코드로 깎은 몸): 배 · 머리가슴 · 눈 넷 · 다리 여덟(다섯 모 관) — 정점 478.
          "thread_spider": 520,
          # 목마른 뿌리(0391): 잡몹 둘 · 생명체(Meshy API 저폴리 1,450 — 받은 메시 그대로, 부위로 가르며 솔기가 조금 는다).
          "dust_husk": 1650, "root_weevil": 1650, "water_bearer": 1650,
          # 목마른 뿌리의 보스 둘(0391): 마른 우물지기(받은 메시 정점 3,574)와 수액 찾는 사슴벌레(3,073) — 받은 메시
          # 그대로, 부위로 가르며 솔기가 는다(4,013 · 3,399).
          "wellkeeper": 4100, "sap_beetle": 3500,
          # 뿌리 아래(0393): 놓지 못한 실(문지기 — 받은 메시에서 기둥 · 다리 넷을 버리고 감긴 몸 · 머리만 쓴 것 + 새 관으로 두른 두 팔
          # + 깎은 눈 · 호박빛, 정점 2,570) · 바닥을 쥔 마디(판에 넷 — 받은 메시 그대로 1,604) · 곧은 뿌리(깎은 기둥 하나 — 면마다 정점을
          # 따로 쓴다, 525).
          "holdfast": 2800, "holdfast_knot": 1750, "taproot": 600}
PROP_BUDGET = 400
# 동작 이름과 길이(초) — 명세 그대로인지 본다.
EXPECT = {
    # 0193 스킨 몸 + Meshy 동작(`wanderer_skin.py`): 게임 상태에 맞춘 동작은 옛 길이 그대로. 서기·몸짓은 원본 길이(되풀이·몸짓
    # 시계가 모델의 길이를 읽는다), 뒷걸음은 한 주기(1.2), 달리기 `run`이 새로 생겼다. 옆걸음·종 몸짓은 원본이 없다(걷기·건너뜀).
    "wanderer": {"block": 0.2, "idle": 1.87, "idle_look": 1.83, "idle_shake": 1.12, "run": 0.63, "wake": 4.0, "fall": 1.3, "walk": 0.8, "attack": 0.43, "dodge": 0.32, "dodge_rise": 0.2, "hurt": 0.35, "turn_r": 0.25, "turn_l": 0.25,
                 "walk_back": 1.67, "charge": 0.3, "heavy": 0.58, "drink": 0.8,
                 # 0196: 점프는 체공의 앞뒤 반(게임이 위 속도로 자리를 고른다), 줍기 0.9, 쇠뇌(활쏘기 원본) 겨누기 0.3 · 쏘기 0.24.
                 "jump": 0.5, "land": 0.15, "pickup": 0.9, "xbow_charge": 0.3, "xbow_shoot": 0.24, "bow_draw": 0.3, "bow_shoot": 0.24,
                 # 0197: 뒤로 뛰기 회피(회피와 같다 — 0256에 0.25 → 0.32), 장치 당기기 0.65.
                 "dodge_back": 0.32, "pull": 0.65,
                 # 0386 8절: 몸의 선행(마디 쪽으로 손을 뻗는다 — 지은 동작) 0.6.
                 "reach": 0.6,
                 # 0388 10.7: 몸의 반응(고개를 들었다 숙인다 — 지은 동작) 0.8.
                 "bow_head": 0.8,
                 # 0198 넷째 묶음: 맨손 잽 둘(0.258)·어퍼컷(0.344)·차기 모으기·차기(0.464), 패링 막기·마법은 옛 길이 그대로.
                 "fist1": 0.26, "fist2": 0.26, "fist3": 0.34, "fist_charge": 0.3, "fist_heavy": 0.46, "parry": 0.5, "cast": 0.4,
                 "cast_charge": 0.3,
                 # 0199: 맨손 달리기 앞차기 0.3, 패링 성공의 밀쳐내기 0.4.
                 "fist_dash": 0.3, "parry_push": 0.4, "plunge_land": 0.35,
                 # 0200: 망치 달리기 앞차기(망치 대시 구간 0.688).
                 "hammer_dash": 0.69,
                 # 0274: 한손 망치 3연타(0.4945 · 0.4945 · 0.602).
                 "hammer1": 0.49, "hammer2": 0.49, "hammer3": 0.6,
                 # 0158 G2 스킬 동작 — 길이 = 시동 + 이어짐 + 후딜(`skills/table.rs` 표의 바탕값).
                 "sk_whirl": 0.67, "sk_cut": 0.57, "sk_gather": 0.5, "sk_quake": 0.7, "sk_brace": 1.65, "sk_echo": 0.45,
                 "sk_throw": 0.53, "sk_embers": 0.55, "ult_upend": 1.0, "ult_flurry": 0.5, "ult_line": 0.9,
                 # 0270 C3.
                 "sk_stitch": 0.55, "sk_ram": 0.7, "sk_swat": 0.57, "sk_toll": 0.5, "sk_ripple": 0.9, "sk_snow": 0.55,
                 "sk_flare": 0.5, "sk_snare": 0.43, "ult_bell": 0.9, "ult_blizzard": 0.9,
                 # 0272.
                 "sk_fuse": 0.5, "sk_mine": 0.43, "ult_rain": 0.95,
                 # 0272 2단계 창: 평타 셋 · 달리며 찌르기 · 모으기 · 강타(판정 구간 + 후딜) · 기술 셋 · 질풍 찌르기.
                 "spear1": 0.5, "spear2": 0.5, "spear3": 0.58, "spear_dash": 0.43, "spear_charge": 0.3, "spear_lunge": 0.67,
                 "sk_skewer": 0.66, "sk_pin": 0.46, "sk_pole": 0.55, "ult_gale": 1.45,
                 # 0274 한손검: 자루 치기 · 밀치기 · 재기.
                 "sk_pommel": 0.4, "sk_shove": 0.44, "sk_rally": 0.55,
                 # 0274 ③ 쌍단검: 평타 넷 · 달려들며 찌르기 · 모으기 · 강타 · 빠지며 베기 · 그림자 습격.
                 "dagger1": 0.34, "dagger2": 0.34, "dagger3": 0.37, "dagger4": 0.45, "dagger_dash": 0.34, "dagger_charge": 0.3,
                 "dagger_lunge": 0.47, "sk_slip": 0.48, "ult_ambush": 1.21,
                 # 0274 ④ 대검: 휩쓸기 다섯 · 달려들며 올려 베기 · 모으기 · 강타 · 땅 가르기 · 불씨 휩쓸기 · 칼바람(휘돌이와 같은 한 바퀴).
                 "gs1": 0.56, "gs2": 0.56, "gs3": 0.56, "gs4": 0.6, "gs5": 0.69, "gs_dash": 0.47, "gs_charge": 0.3, "gs_heavy": 0.81,
                 "sk_sunder": 0.7, "sk_sear": 0.53, "ult_tempest": 0.67,
                 # 0274 ⑤ 낫: 걸어 당기며 베기 · 걸어 당기기 · 생기 거두기(휘돌이와 같은 한 바퀴) · 깨어나는 숲(땅을 짚는다).
                 "staff_cast": 0.4, "scythe1": 0.43, "scythe2": 0.43, "scythe_dash": 0.43, "wand_dash": 0.34, "scythe3": 0.56, "scythe_charge": 0.3, "scythe_heavy": 0.58, "sk_reap": 0.48, "sk_withdraw": 0.66, "sk_plunge": 0.9, "sk_boomerang": 0.53, "sk_word": 0.5, "sk_harvest": 0.67, "ult_grove": 1.49,
                 # 0300: 쥔 자세(오른팔 사슬 + 무기 뼈만 든 부분 동작 — 키 둘) 일곱 · 돌아오는 방패를 받는 왼팔 · 왼팔 방패 던지기(지은 동작).
                 "hold_greatsword": 0.1, "hold_scythe": 0.1, "hold_staff": 0.1, "hold_staff_walk": 0.1, "hold_hammer": 0.1,
                 "hold_hammer_walk": 0.1, "hold_wand": 0.1, "hold_catch": 0.1, "hold_bow": 0.1, "hold_bow_walk": 0.1, "shield_throw": 0.5,
                 # 0274 ⑥ 완드: 저주 새기기 · 시드는 그늘(손을 내미는 시전) · 치른 값(들어 올렸다 내리꽂고 머문다).
                 "sk_hex": 0.52, "sk_blight": 0.55, "ult_price": 1.5,
                 # 0286 몽크: 손바닥 치기 · 할퀴기 · 날아 차기 · 쓸어 차기 · 천 개의 손바닥.
                 "sk_palm": 0.4, "sk_rake": 0.55, "sk_kick": 0.82, "sk_sweep": 0.67, "ult_palms": 1.45},
    "root_husk": {"idle": 1.6, "walk": 1.0, "attack": 1.3, "hurt": 0.3},
    "thorn_beast": {"idle": 1.4, "run": 0.5, "charge_windup": 0.6, "charge": 0.4, "recover": 0.7, "hurt": 0.3},
    "gatekeeper": {"idle": 2.0, "walk": 1.4, "slam": 1.5, "charge_windup": 0.8, "charge": 0.5,
                   "wave": 1.6, "hurt": 0.4, "wake": 2.0},
    "shellback": {"idle": 1.6, "walk": 1.0, "attack": 1.3, "hurt": 0.3},
    "pod": {"idle": 1.4, "walk": 0.5, "hop": 0.4, "plant": 1.0, "hurt": 0.3},
    "sporecap": {"idle": 1.8, "walk": 0.7, "attack": 1.0, "recover": 0.6, "hurt": 0.4},
    "lampbearer": {"idle": 1.6, "walk": 1.0, "attack": 1.3, "hurt": 0.3},
    "shrouded": {"idle": 1.6, "walk": 1.0, "attack": 1.3, "hurt": 0.3},
    "mossgrazer": {"idle": 1.8, "walk": 0.4, "hurt": 0.3},
    "dust_husk": {"idle": 1.6, "walk": 1.0, "attack": 1.3, "hurt": 0.3},
    "root_weevil": {"idle": 1.2, "walk": 0.32, "attack": 1.0, "drink": 1.0, "hurt": 0.3},
    "water_bearer": {"idle": 1.6, "walk": 0.48, "hurt": 0.3},
    "thread_spider": {"idle": 1.6, "walk": 0.48, "climb": 0.6, "hurt": 0.3},
    "packbearer": {"idle": 1.4, "run": 0.5, "charge_windup": 0.6, "charge": 0.4, "recover": 0.7, "hurt": 0.3},
    "repeater": {"idle": 1.6, "walk": 1.0, "attack": 1.3, "hurt": 0.3},
    "mossward": {"idle": 2.0, "walk": 1.4, "slam": 1.5, "charge_windup": 0.8, "charge": 0.5, "shell": 1.6,
                 "recover": 0.8, "hurt": 0.4, "wake": 2.0},
    "winchkeeper": {"idle": 2.0, "walk": 1.4, "slam": 1.5, "charge_windup": 0.8, "charge": 0.5,
                    "wave": 1.6, "hurt": 0.4, "wake": 2.0, "hook": 1.3, "hurl": 1.5},
    "bellkeeper": {"idle": 2.0, "walk": 1.4, "toll": 1.6, "slam": 1.5, "throw": 1.2, "charge_windup": 0.8,
                   "charge": 0.5, "recover": 0.8, "hurt": 0.4, "wake": 2.0},
    "res_hearth": {"work": 3.2, "look": 2.4},
    "res_water": {"work": 3.6, "look": 2.2},
    "res_cloth": {"work": 2.8, "look": 2.6},
    "gate": {"open": 1.5},
    "core_crystal": {"pulse": 1.0},
    "bell": {"toll": 2.0},
    "chest": {"open": 0.4},
    "hushed_stag": {"idle": 2.4, "walk": 1.2, "slam": 1.5, "charge_windup": 0.9, "charge": 0.5, "rear": 1.6,
                    "recover": 0.9, "hurt": 0.4, "wake": 2.4},
    # 0349 집 진 집게: shell은 숨는 동안(3초 · 2초) 렌더가 정점 2.5까지 천천히 드는 길이, spin은 숨은 자세에서 시작해 한 바퀴(맞음 1.1 + 0.2).
    "hermit": {"idle": 2.4, "walk": 1.2, "slam": 1.5, "throw": 1.3, "shell": 3.0, "spin": 1.3, "rise": 1.4,
               "hurt": 0.4, "wake": 2.4},
    "lever": {"pull": 0.4},
    # 0351 씨앗 굴리기: 굴리기 예고 1.0 = `charge_tele`, 뒷발 차기는 정점 0.9 · 맞음 1.0 + 휘두름 0.2(남은 반 바퀴를 마저 돈다),
    # 나동그라짐 2.5 = `tuning::SEED_SPILL`.
    "seedroller": {"idle": 2.4, "walk": 0.6, "charge_windup": 1.0, "charge": 0.4, "slam": 1.2, "recover": 0.9, "hurt": 0.4,
                   "spill": 2.5, "wake": 2.4},
    # 0385 줄을 쥔 몸: 종지기의 표에서 던지기를 뺀 것(당김 toll · 휘감아 쓸기 slam · 줄을 놓고 돌진 charge).
    "ropeholder": {"idle": 2.0, "walk": 1.4, "toll": 1.6, "slam": 1.5, "charge_windup": 0.8, "charge": 0.5, "recover": 0.8,
                   "hurt": 0.4, "wake": 2.0},
    # 0385 소리 삼키는 달팽이: 껍질 쓸기 slam(예고 0.9) · 미끄러져 들이받기(`charge_tele` 0.9) · 내뱉는 고리 wave(1.0) · 쉼 1.1(`recover`).
    "snail": {"idle": 2.4, "walk": 1.6, "slam": 1.5, "charge_windup": 0.9, "charge": 0.5, "wave": 1.6, "recover": 1.1,
              "hurt": 0.4, "wake": 2.4},
    # 0385 떨림벌레: 둘레 내려치기 attack(`Atk::Smash` — 예고 1.0, 정점 0.5 · 맞음 0.6). 줄 매달이: 잔재의 박자 + 매달림 hang.
    "tremor": {"idle": 1.6, "walk": 0.4, "attack": 1.0, "hurt": 0.3},
    "hanger": {"idle": 2.0, "walk": 1.0, "attack": 1.3, "hurt": 0.3, "hang": 2.0},
    # 0387 쥔 것: 손바닥 내려치기 slam(`Atk::Smash` 예고 1.0 — 정점 0.9 · 맞음 1.0) · 2단계 누르기 wave(정점 1.0 · 맞음 1.12) · 쉼 1.4
    # (`recover`) · 놓인 손 release(다 펴진 뒤 눕는다) · 손가락마다 펴지는 부분 동작 open_0 … open_4.
    "grasp": {"idle": 2.0, "slam": 1.5, "wave": 1.6, "recover": 1.4, "hurt": 0.4, "wake": 2.0, "release": 1.2,
              **{f"open_{k}": 0.5 for k in range(5)}},
    # 0387 뿌리 뜯는 굴벌레: 솟구침 attack(`Atk::Smash` — 땅속 예고 뒤 정점 0.9 · 맞음 1.0, 휘두름 0.2) · 물기 slam(예고 0.8 — 정점 0.9 ·
    # 맞음 1.0) · 갉으며 돌진(`charge_tele` 0.7) · 쉼 1.2(`recover`).
    "borer": {"idle": 2.2, "walk": 0.8, "attack": 1.4, "slam": 1.5, "charge_windup": 0.7, "charge": 0.4, "recover": 1.2, "hurt": 0.4,
              "wake": 2.0},
    # 0389 다시 맺힌 매듭: 곁의 휘두름 slam(`Atk::Slam` 예고 0.8 — 정점 0.9 · 맞음 1.0) · 조이기 pull(당김의 예고 1.0 + 튕김) · 쉼 1.2
    # (`recover`) · 끊김 cut(끝 자세에서 멈춘다).
    "knot": {"idle": 2.4, "slam": 1.5, "pull": 1.25, "recover": 1.2, "hurt": 0.4, "wake": 2.0, "cut": 1.2},
    # 0389 실 먹는 좀벌레: 기기 walk · 미끄러지는 돌진(`charge_tele` 0.75) · 실가루 뿜기 plant(`Atk::Plant` 예고 0.9 — 정점 0.9 · 맞음
    # 1.0) · 쉼 1.3(`MOTH_SPIT_RECOVER`).
    "moth": {"idle": 2.0, "walk": 0.6, "charge_windup": 0.75, "charge": 0.4, "plant": 1.4, "recover": 1.3, "hurt": 0.4, "wake": 2.0},
    # 0391 마른 우물지기: 휘두르기 slam · 고리 wave(정점 1.0 · 맞음 1.12) · 붓기 plant · 2단계 우물가 내려찍기 rear · 푸기 bend(`WELL_FILL` 3.0보다
    # 길다) · 버티기 brace. 수액 찾는 사슴벌레: 집기 slam · 들이받기(`charge_tele` 0.85) · 던지기 plant · 박힘 stuck · 뒤집힘 flip.
    "wellkeeper": {"idle": 2.4, "walk": 1.4, "slam": 1.5, "wave": 1.6, "plant": 1.4, "rear": 1.6, "bend": 3.4, "brace": 0.8, "recover": 1.0,
                   "hurt": 0.4, "wake": 2.0},
    "sap_beetle": {"idle": 2.2, "walk": 0.6, "slam": 1.5, "charge_windup": 0.85, "charge": 0.3, "plant": 1.4, "stuck": 0.6, "flip": 0.5,
                   "recover": 1.0, "hurt": 0.4, "wake": 2.0},
    # 0393 놓지 못한 실(**어느 동작이 어느 수인지는 걸음 5 · 6이 정한다** — 이름은 `enemy_anim`이 고르는 것, 길이는 첫 값): 지나온 수의
    # 고리 wave(`Atk::Wave` — 예고 `HOLD_ACT_TELE` 1.0: 정점 1.0 · 맞음 1.12) · 솟는 줄 roots(같은 박자) · 마디 k의 당김에 몸이 쏠리는
    # pull_k(0 … 1.0 = 예고 `HOLD_PULL_TELE`, 1.0 = 가닥이 뻗는 틱) · 2단계의 조였다 풀리는 숨 rise(`EState::Rise` — 0 = 가장 조인 자세,
    # 끝 = 쉬는 자세. 길이는 `RISE_TIME`) · 두 팔이 펴지는 release(끝 자세에서 멈춘다) · 놓인 뒤의 쉼 rest. 쓰러짐은 없다.
    "holdfast": {"idle": 4.8, "wake": 2.0, "hurt": 0.4, "wave": 1.6, "roots": 1.6, **{f"pull_{k}": 1.6 for k in range(4)}, "rise": 2.0,
                 "release": 3.2, "rest": 6.0},
    # 0393 바닥을 쥔 마디: 당김 hook(`Atk::Hook` — 예고 1.0: 정점 1.0 · 가닥이 뻗는 틱 1.1) · 칸마다 손가락 하나가 펴지는 부분 동작
    # open_0 … open_2(`HOLD_CELLS` 3) · 놓인 마디 release(끝 자세에서 멈춘다).
    "holdfast_knot": {"idle": 3.2, "hurt": 0.4, "hook": 1.6, **{f"open_{k}": 0.5 for k in range(3)}, "release": 1.4},
    # 0389 빈 자리: 누르기 wave(`Atk::Wave` — 정점 1.0 · 맞음 1.12) · 2단계에 터지며 일어섬 rise.
    "empty_seat": {"wave": 1.6, "rise": 2.0},
    "eel": {"idle": 3.2, "walk": 1.6, "wake": 1.4, "rise": 0.6, "sink": 0.6, "slam": 1.6, "attack": 1.9, "plant": 1.0,
            "recover": 1.2, "hurt": 1.0},
}
MUST_NODES = {"rail_cart": ["cart_geo", "load_geo", "axle_f", "axle_b"], "sluice_handle": ["post_geo", "glow_bar"],
              "hushed_stag": ["glow_core", "glow_eyes", "head_geo", "antler_geo", "bell_geo", "antlers", "bell"],
              "hermit": ["glow_eye", "glow_window", "crab", "house", "house_geo", "roof_off", "roof_off_geo", "roots", "claw_l", "claw_r",
                         "legs", "eyes"],
              "mossward": ["glow_core", "glow_eyes", "head_geo", "shell_geo"],
              "winchkeeper": ["glow_core", "glow_eyes", "head_geo", "club"], "packbearer": ["glow_eyes", "head_geo", "load_geo", "load"],
              "repeater": ["glow_eyes", "head_geo", "pick"], "mossgrazer": ["head_geo", "ear_l", "ear_r"],
              "thread_spider": ["head_geo", "eyes_geo", "abdomen_geo", "abdomen"] + [f"leg_{s}{k}" for s in "lr" for k in range(1, 5)], "gate": ["door_l", "door_r"], "gatekeeper": ["glow_core", "glow_eyes"], "wanderer": ["body", "root", "sword", "w_hammer", "w_staff", "w_crossbow", "w_bow", "w_bow_arrow", "bow", "w_spear", "spear", "w_daggers", "w_dagger_l", "dagger_l", "w_greatsword", "w_scythe", "w_wand", "glow_lamp", "lamp", "shield"],
              "dust_husk": ["glow_eye"], "root_weevil": ["glow_eyes", "head"] + [f"leg_{s}{k}" for s in "lr" for k in range(3)],
              "water_bearer": ["head", "tail"],
              "wellkeeper": ["glow_eyes", "glow_core", "shell_geo", "bucket_geo", "earth_geo", "water_geo", "head", "arm_l", "arm_r", "bucket",
                             "earth", "water", "leg_l", "leg_r"],
              "sap_beetle": ["glow_eyes", "glow_sap", "head", "jaw_l", "jaw_r"] + [f"leg_{s}{k}" for s in "lr" for k in range(3)],
              "root_husk": ["glow_eye"], "thorn_beast": ["glow_eyes"], "shellback": ["glow_eyes", "head_geo"], "pod": ["glow_eyes", "head_geo", "seed_geo"],
              "sporecap": ["glow_eyes", "cap_geo", "cap"],
              "lampbearer": ["glow_eyes", "glow_lamp", "head_geo", "frame_geo", "frame"],
              "shrouded": ["glow_eye", "glow_veil", "veil_geo", "veil", "crown_geo", "crown"],
              "bellkeeper": ["glow_eyes", "glow_core", "bell_geo", "head_geo"], "res_hearth": ["head_geo"], "res_water": ["head_geo"], "res_cloth": ["head_geo"], "brazier": ["glow_flame"],
              "core_crystal": ["glow_core"], "bell": ["bell", "bell_frame"],
              "chest": ["lid", "glow_lock"], "stone_tablet": ["glow_carve"],
              "held_bucket": ["glow_thread"], "held_shard": ["glow_thread"], "held_wheel": ["glow_thread"], "lever": ["handle", "glow_grip"],
              "work_fire": ["fire", "glow_fire"], "work_jar": ["jar"], "hearth_lamp": ["lamp_dish", "glow_flame"], "work_tent": ["torn", "whole"],
              "charms": ["shell", "feet", "ear", "hunger", "hand", "pouch"], "garbs": ["garb_cloak", "garb_bark", "garb_apron"],
              "garbs2": ["garb_yoke", "garb_moss", "garb_harness", "garb_smock", "garb_sleeves"],
              "seedroller": ["glow_eyes", "glow_crack", "shell_geo", "head_geo", "sprout_geo", "root_geo", "leg_bl_geo", "leg_br_geo",
                             "shell", "head", "sprouts", "roots", "leg_bl", "leg_br"],
              "seedball": ["ball_geo", "crack_geo"],
              "ropeholder": ["glow_eyes", "glow_core", "head_geo", "arm_l_geo", "arm_r_geo", "arm_l", "arm_r"],
              "tremor": ["glow_eyes", "shell_geo", "shell", "ant_l", "ant_r", "leg_l", "leg_r"],
              "hanger": ["glow_eyes", "head_geo", "arm_l_geo", "arm_r_geo", "arm_l", "arm_r"],
              "snail": ["glow_shell", "glow_eye_l", "glow_eye_r", "shell_geo", "head_geo", "shell", "head", "eye_l", "eye_r"],
              "grasp": ["glow_core", "palm_geo", "palm"] + [f"finger_{k}{s}" for k in range(5) for s in ("", "_geo")],
              "borer": ["glow_eye_l", "glow_eye_r", "head_geo", "cap_geo", "jaw_l_geo", "jaw_r_geo", "neck_geo", "lift_geo", "mid_geo",
                        "back_geo", "tail_geo", "head", "jaw_l", "jaw_r", "neck", "lift", "mid", "back", "tail"],
              "knot": ["glow_core", "body_geo", "base_geo", "loop_geo", "end_l_geo", "end_r_geo", "body", "loop", "end_l", "end_r"],
              "moth": ["glow_eyes", "head_geo", "ant_l_geo", "ant_r_geo", "front_geo", "body_geo", "rear_geo", "tail_geo", "head", "ant_l",
                       "ant_r", "front", "body", "rear", "tail"] + [f"leg_{s}{i}{g}" for s in "lr" for i in range(3) for g in ("", "_geo")],
              "empty_seat": ["glow_crack", "seat_stone", "seat_back", "seat", "back"],
              # 0393: 몸(머리 + 감긴 실) · 두 팔(위팔 · 아래팔 — 엔딩에서 펴진다) · 가운데 호박빛 · 감은 눈 / 마디의 덩어리 · 손가락 셋.
              "holdfast": ["glow_core", "eyes_geo", "head_geo", "body_geo", "coil_geo", "ring_geo", "body", "head", "core"]
                          + [f"{p}_{s}{g}" for p in ("arm", "fore") for s in "lr" for g in ("", "_geo")],
              "holdfast_knot": ["lump_geo", "lump"] + [f"finger_{k}{g}" for k in range(3) for g in ("", "_geo")],
              "taproot": ["taproot_geo"],
              "eel": ["glow_eye", "glow_crack", "head_geo", "jaw_geo", "hump_a_geo", "hump_b_geo", "tail_geo",
                      "head", "jaw", "hump_a", "hump_b", "tail"]}

CT = {5120: ("b", 1), 5121: ("B", 1), 5122: ("h", 2), 5123: ("H", 2), 5125: ("I", 4), 5126: ("f", 4)}
NC = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4, "MAT4": 16}


def read_glb(path):
    data = open(path, "rb").read()
    magic, ver, length = struct.unpack_from("<4sII", data, 0)
    assert magic == b"glTF" and ver == 2, "glb 머리가 아니다"
    off = 12
    js, bin_ = None, b""
    while off < length:
        clen, ctype = struct.unpack_from("<II", data, off)
        chunk = data[off + 8 : off + 8 + clen]
        if ctype == 0x4E4F534A:
            js = json.loads(chunk)
        elif ctype == 0x004E4942:
            bin_ = chunk
        off += 8 + clen
    return js, bin_


def accessor(js, bin_, i):
    a = js["accessors"][i]
    bv = js["bufferViews"][a["bufferView"]]
    fmt, size = CT[a["componentType"]]
    n = NC[a["type"]]
    stride = bv.get("byteStride", size * n)
    base = bv.get("byteOffset", 0) + a.get("byteOffset", 0)
    out = []
    for k in range(a["count"]):
        vals = struct.unpack_from("<" + fmt * n, bin_, base + k * stride)
        out.append(vals if n > 1 else vals[0])
    return out


def check(path):
    name = os.path.splitext(os.path.basename(path))[0]
    js, bin_ = read_glb(path)
    problems = []
    nodes = js.get("nodes", [])
    node_names = [n.get("name", "") for n in nodes]
    meshes = js.get("meshes", [])
    verts = 0
    flipped = 0
    tris = 0
    for n in nodes:
        if "mesh" not in n:
            continue
        for p in meshes[n["mesh"]]["primitives"]:
            at = p["attributes"]
            # 0193: 스킨 몸(노드에 skin이 있음)만 뼈 가중치를 갖는다 — 게임이 CPU에서 휜다(`model::skin_into`, 정점마다 넷까지).
            for bad in ("JOINTS_0", "WEIGHTS_0"):
                if bad in at and "skin" not in n:
                    problems.append(f"메시 {n.get('name')}에 {bad}")
            if "skin" in n and not ("JOINTS_0" in at and "WEIGHTS_0" in at):
                problems.append(f"스킨 메시 {n.get('name')}에 가중치 없음")
            if "JOINTS_1" in at:
                problems.append(f"메시 {n.get('name')}에 JOINTS_1(영향 다섯 이상 — 로더는 넷까지)")
            for need in ("POSITION", "NORMAL", "TEXCOORD_0"):
                if need not in at:
                    problems.append(f"메시 {n.get('name')}에 {need} 없음")
            if "targets" in p:
                problems.append(f"메시 {n.get('name')}에 모프 타깃")
            pos = accessor(js, bin_, at["POSITION"])
            nrm = accessor(js, bin_, at["NORMAL"])
            verts += len(pos)
            idx = accessor(js, bin_, p["indices"]) if "indices" in p else list(range(len(pos)))
            for t in range(0, len(idx), 3):
                a, b, c = (pos[idx[t + k]] for k in range(3))
                e1 = [b[i] - a[i] for i in range(3)]
                e2 = [c[i] - a[i] for i in range(3)]
                cr = (e1[1] * e2[2] - e1[2] * e2[1], e1[2] * e2[0] - e1[0] * e2[2], e1[0] * e2[1] - e1[1] * e2[0])
                nn = nrm[idx[t]]
                tris += 1
                if sum(cr[i] * nn[i] for i in range(3)) < 0:
                    flipped += 1
    if flipped:
        problems.append(f"뒤집힌 삼각형 {flipped}/{tris}")
    images = js.get("images", [])
    if len(images) != 1:
        problems.append(f"이미지 {len(images)}개(1이어야)")
    for im in images:
        if im.get("mimeType") != "image/png":
            problems.append(f"이미지 형식 {im.get('mimeType')}")
    for s in js.get("samplers", []):
        if s.get("magFilter") != 9728:
            problems.append(f"표본 magFilter {s.get('magFilter')}(NEAREST 9728이어야)")
    if len(js.get("materials", [])) != 1:
        problems.append(f"재질 {len(js.get('materials', []))}개(1이어야)")
    anims = {}
    for a in js.get("animations", []):
        tmax = 0.0
        for smp in a["samplers"]:
            tmax = max(tmax, js["accessors"][smp["input"]]["max"][0])
        anims[a.get("name", "")] = round(tmax, 4)
    for an, dur in EXPECT.get(name, {}).items():
        if an not in anims:
            problems.append(f"동작 {an} 없음")
        elif abs(anims[an] - dur) > 0.006:
            problems.append(f"동작 {an} 길이 {anims[an]} (명세 {dur})")
    for nn in MUST_NODES.get(name, []):
        if nn not in node_names:
            problems.append(f"노드 {nn} 없음")
    budget = BUDGET.get(name, PROP_BUDGET)
    if verts > budget:
        problems.append(f"정점 {verts} > 예산 {budget}")
    glow = [n for n in node_names if n.startswith("glow_")]
    print(f"== {name}  ({os.path.getsize(path)} B)")
    print(f"   정점 {verts} / 예산 {budget}, 삼각형 {tris}, 이미지 {len(images)}, 스킨 {len(js.get('skins', []))}, 재질 {len(js.get('materials', []))}")
    print(f"   노드: {', '.join(node_names)}")
    print(f"   glow: {', '.join(glow) or '-'}")
    if anims:
        print("   동작: " + ", ".join(f"{k} {v:g}s" for k, v in anims.items()))
    for p in problems:
        print(f"   !! {p}")
    return name, verts, anims, glow, problems


def main(paths):
    if not paths:
        paths = sorted(glob.glob(os.path.join(REPO, "assets", "models", "*.glb")))
    bad = 0
    for p in paths:
        _, _, _, _, probs = check(p)
        bad += len(probs)
    print(f"\n{len(paths)}개 파일, 문제 {bad}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
