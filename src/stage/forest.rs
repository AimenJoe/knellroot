//! 서막 "이름 없는 숲"(0262 — 사장 2026-11-20 "숲에서 일어나서 저 침묵의 성소에 들어가는 컷씬"): 새 기록의 방랑자가 깨어나는 곳.
//! 성소 바깥, 땅 위. 남쪽 깨어난 빈터(`P`) → 쓰러진 통나무(`J` 짝 — `flora::log`, 그림만)를 넘는 턱(뛰기 0.5m) → 좁은 숲길 → 잔재 둘(`a` — 공격·피하기·받아치기를
//! 해 보는 상대, 끈이 짧다) → 북쪽 숲 끝(`E` — 옛 길의 기둥 둘이 표지, 밟으면 "성소에 들다" `arrive`).
//!
//! 지역 표(`STAGES`)의 **끝**에 붙고 판의 차례 밖이다(`StageDef::prologue`) — 기록의 지역 번호·상자 번호가 그대로다.
//! 문지기·핵·문·화로·상자·숨은 물건이 없다(기록 키를 늘리지 않는다). 쓰러지면 깨어난 자리에서 다시 선다. 종소리는 숲 끝에서.
//! 숲의 가장자리는 벽이 아니라 바위 단 + 나무(`flora`, 지역 환경 `backdrop::FOREST`의 `woods`).
//! 지도는 생성기(`tools/maps/forest.py`)가 MAP·HEIGHTS를 함께 쓴다. 한 칸 = 2m, 위 = 북(-z).
use super::StageDef;
use crate::overhead::Over;
use crate::species::Kind;

pub static DEF: StageDef = StageDef {
    name: |s| s.forest_name,
    map: MAP,
    heights: Some(HEIGHTS),
    zones: &[(|s| s.zone_woodpath, usize::MAX)],
    waves: &[],
    horde: (&[], 0),
    spawns: &[('a', Kind::Husk)],
    docile: &[],
    obj_explore: |s| s.obj_follow_bell,
    // 문지기 표지(`W`)가 지도에 없다 — 문지기는 서지 않는다.
    boss: ('W', Kind::Warden),
    intro: (|s| s.intro_1, |s| s.intro_2),
    obj_waves: |s| s.obj_follow_bell,
    obj_gate: |s| s.obj_follow_bell,
    obj_core: |s| s.obj_follow_bell,
    boss_wakes: |s| s.boss_wakes,
    chest_loot: &[],
    boss_charm: None,
    stones: &[],
    held: &[],
    find_prefix: "forest",
    card_lever: |s| s.card_gate_opened,
    depth_m: 0,
    tier: 1,
    env: &crate::backdrop::FOREST,
    ambience: crate::music::Track::AmbForest,
    fight: crate::music::Fight::Old,
    // 낙엽 깔린 숲길.
    steps: crate::sfx::Id::StepLeaves,
    elites: &[],
    shortcut: false,
    prologue: true,
    // 머리 위의 것(0398): 통나무 앞의 기운 줄기 → 오르막 어귀의 뿌리 → 아래 빈터의 고목들 → 윗길의 큰 뿌리 아치 둘.
    over: &[
        Over::Lean {
            foot: (7.0, 36.0),
            tip: (17.4, 35.0),
            top: 4.8,
            r: 0.55,
        },
        Over::Tree {
            at: (18.6, 29.0),
            top: 8.5,
            r: 0.6,
        },
        Over::Tree {
            at: (4.4, 24.0),
            top: 9.0,
            r: 0.7,
        },
        Over::Root {
            a: (8.6, 18.6),
            b: (15.8, 17.6),
            top: 4.6,
            r: 0.6,
        },
        Over::Root {
            a: (7.6, 11.2),
            b: (17.0, 11.6),
            top: 5.2,
            r: 0.55,
        },
        Over::Tree {
            at: (7.0, 8.4),
            top: 8.0,
            r: 0.6,
        },
    ],
    field: None,
    memories: &[],
    memory_wakes: |s| s.memory_wakes,
};

/// 엔딩 뒤에 다시 서는 숲(0392 3절 6 — `StageRun::epilogue`): 같은 지도에 새벽빛(`backdrop::FOREST_DAWN`). 잔재는 서지 않는다.
/// 지역 표(`STAGES`)에는 없다 — 기록의 번호를 쓰지 않는다.
pub static DAWN: StageDef = StageDef {
    spawns: &[],
    env: &crate::backdrop::FOREST_DAWN,
    field: None,
    ..DEF
};

const MAP: &str = "
#                       #
           ...           
           b.b           
           ...           
           ...           
           ...           
           .n.           
         w.....w         
         ...E...         
         .i...i.         
          .....          
          .....          
          .....          
          ......         
          .....a.        
          ......         
           ...           
           ...           
           ...           
           ...           
         .....           
       .........         
      ...a........       
      ............       
      ............       
       ...........       
       ...........       
        ....... ..       
         .........       
         .........       
         .........       
          .....          
          .....          
          .....          
          .....          
          .....          
          .....          
          J...J          
          .....          
          .....          
         .......         
        .........        
       ..u........       
      .............      
      .............      
      ....d........      
       .....P...u.       
        .........        
         .......         
#                       #
#                       #
#                       #
";

/// 높낮이(0035·0043): `MAP`과 같은 칸. 둥치 북쪽의 땅은 +0.5m(뛰어 넘는 턱), 걷는 땅에서 멀어질수록 높아지는 바위 단(+0.5 → +2.5m) 위에 나무.
const HEIGHTS: &str = "
iiiiiiiigecccccegiiiiiiii
iiiiiiiigecbbbcegiiiiiiii
iiiiiiiigecbbbcegiiiiiiii
iiiiiiiigecbbbcegiiiiiiii
iiiiiigggecbbbcegggiiiiii
iiiiiigeeecbbbceeegiiiiii
iiiiiigecccbbbcccegiiiiig
iiiiiigecbbbbbbbcegiiiigg
iiiiiigecbbbbbbbcegiiiggg
iiiiiigecbbbbbbbcegiigggg
iiiiiigeccbbbbbccegiggggg
iiiiiigeeb/////bdegeggggg
iiiiiiggdb/////bacceggggg
ciiiiiifda999999aaceggggg
cciiiihfca9999999aceggggg
cccichheca999999aaceggggc
ccccccgeca9///9aaccegggcc
ccccccaecc8///8acceeggccc
ccccaaa88a8///8aceeggcccc
cccaa888667///7988aaacccc
ccca8866655555666888acccc
ccca8665555555556668acccc
ccca8655555555555568acccc
ccca8655555555555568acccc
ccca865555555555//79bdddd
ccca866555555555//8aceeee
ccca886555555555//8aceeee
cccaa00055555559//9bdffff
cccca0000999999999acegggg
cccc00000999999999acegggg
cccc00000999999999acegggg
cccc000000/////9aaacegggg
cccc000000/////8acccegggg
ccccg00000/////8aceeegggg
cccgg00000/////79bdgggggg
bbbggge0965555568accggggg
bbbbbbeb865555568acbbbggg
bbbbbb9a85.....5799bbbbbb
bbbbb99775.....57799bbbbb
bbbb997755.....557799bbbb
bbb997755.......557799bbb
bbb97755.........55779bbb
bbb9755...........5579bbb
bbb975.............579bbb
bbb975.............579bbb
bbb975.............579bbb
bbb9755...........5579bbb
bbb97755.........55779bbb
bbb997755.......557799bbb
bbbb99775555555557799bbbb
bbbbb997777777777799bbbbb
bbbbbb9999999999999bbbbbb
";
