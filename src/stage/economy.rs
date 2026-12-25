//! 벌이를 잰다(KB `guides/roguelite-economy-check` 꼴): 잔불(레벨 값)과 기술 점수(스킬 레벨 값)의 들어오는 곳을 **실제 배치**에서
//! 세어 지역마다의 벌이 · 도착 레벨 · 기술 점수의 상한을 찍는다. 수치를 바꾸지 않는다 — 재기만 한다(무시 시험).
//!   cargo test economy_probe -- --ignored --nocapture
//! 셈의 가정: 지역마다 서 있는 것을 한 번씩 다 쓰러뜨리고(떼 마당 · 엘리트 · 문지기 · 필드 보스), 여정과 도감 보상을 다 받는다.
//! 여벌을 거둔 잔불 · 잔불 주머니(× 1.25) · 불티 속 남는 불씨는 빼고 센다(덤). 시간은 재지 않는다.
//! 0291: 아이템의 셈도 — 지역마다 처음 얻는 바탕(상자 · 숨은 덧옷 · 보스의 장신구 · 시작의 검)과 떨굼의 기댓값(잡몹 `MOB_ITEM_DROP` ·
//! 엘리트 · 문지기 · 필드 보스), 가방(`BAG_CAP`)이 처음 다 깨기에서 넘치나.
use super::*;
use crate::journey::{Reward, GOALS};
use crate::progression::{Level, CORE_CAP, LINES};
use crate::tuning::{ELITE_FIRST_EMBERS, FIELD_FIRST_EMBERS};

/// 지역 하나의 벌이(잔불).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Take {
    /// 서 있는 적과 떼 마당(쉬면 다시 선다): 수 · 잔불.
    mobs: (u32, u32),
    /// 엘리트(판마다 한 번): 수 · 잔불(처음 보상 빼고).
    elites: (u32, u32),
    keeper: u32,
    field: u32,
    /// 떼 마당의 잔불 무더기(0310 — 판마다 마당마다 한 번): 마당 수 · 잔불.
    hoards: (u32, u32),
    /// 기록에서 처음일 때만: 엘리트마다 `ELITE_FIRST_EMBERS` + 필드 보스 `FIELD_FIRST_EMBERS`.
    firsts: u32,
    /// 여정의 잔불 · 기술 점수.
    journey: (u32, u32),
    shards: u32,
    /// 떨굼을 셀 잡몹(해치지 않는 이끼먹이 빼고 — 0291).
    foes: u32,
}

impl Take {
    /// 쉬고 다시 돌기(서 있는 적만).
    fn lap(&self) -> u32 {
        self.mobs.1
    }
    /// 다음 판에 다시 다 깨기(처음 보상 없이).
    fn rerun(&self) -> u32 {
        self.mobs.1 + self.elites.1 + self.keeper + self.field + self.hoards.1
    }
    /// 처음 다 깨기.
    fn first(&self) -> u32 {
        self.rerun() + self.firsts
    }
}

fn take(stage: usize) -> Take {
    let def = STAGES[stage];
    let (run, w) = StageRun::start(def);
    let mut t = Take::default();
    for en in &w.enemies {
        let v = en.ember_worth(1.0);
        // 기억의 자리의 기억(0392 9절 8)은 아무것도 주지 않는다 — 필드 보스의 처음 덤에도 들지 않는다.
        if en.memory.is_some() {
            assert_eq!(v, 0);
            continue;
        }
        if en.boss && en.field {
            t.field += v;
            t.firsts += FIELD_FIRST_EMBERS;
        } else if en.boss {
            t.keeper += v;
        } else if en.elite.is_some() {
            t.elites = (t.elites.0 + 1, t.elites.1 + v);
            t.firsts += ELITE_FIRST_EMBERS;
        } else {
            t.mobs = (t.mobs.0 + 1, t.mobs.1 + v);
            t.foes += u32::from(!en.harmless());
        }
    }
    for g in GOALS.iter().filter(|g| g.stage == stage) {
        match g.reward {
            Reward::Embers(n) => t.journey.0 += n,
            Reward::Point => t.journey.1 += 1,
        }
    }
    // 조각 = 지도 `K` + 옛 숫돌 자리 `O` + 상자의 옛 숫돌(0308 — `Find::counts_as`).
    t.shards = Find::ALL
        .into_iter()
        .filter(|f| f.counts_as() == Find::Shard)
        .map(|f| run.level.marks_of(f.glyph()).count() as u32)
        .sum::<u32>()
        + def
            .chest_loot
            .iter()
            .filter(|l| matches!(l, Loot::Stone))
            .count() as u32;
    let yards = run.yards.len() as u32;
    t.hoards = (yards, yards * crate::tuning::HORDE_HOARD_EMBERS);
    t
}

/// `embers`로 닿는 총 레벨과 남는 잔불(어느 줄이든 값은 총 레벨로 — 0109).
fn level_for(mut embers: u32) -> (u32, u32) {
    let mut lv = Level::default();
    loop {
        let next = LINES.iter().find_map(|&l| lv.next_cost(l).map(|c| (l, c)));
        match next {
            Some((l, c)) if embers >= c => {
                embers -= c;
                lv = lv.raised(l);
            }
            _ => return (lv.total(), embers),
        }
    }
}

/// 총 레벨 `n`까지의 값.
fn cost_to(n: u32) -> u32 {
    let mut lv = Level::default();
    let mut sum = 0;
    while lv.total() < n {
        let Some((l, c)) = LINES.iter().find_map(|&l| lv.next_cost(l).map(|c| (l, c))) else {
            break;
        };
        sum += c;
        lv = lv.raised(l);
    }
    sum
}

/// 도감 보상의 합(적 · 물건 — 맨손은 도감에 없다).
fn codex_total() -> u32 {
    let things =
        crate::charms::TABLE.len() + crate::garb::TABLE.len() + crate::weapons::IDS.len() - 1;
    crate::codex::FOE_EMBERS * crate::species::ALL.len() as u32
        + crate::codex::THING_EMBERS * things as u32
}

/// 재는 식이 실제 규칙과 같은가: 잔재 하나의 값은 등급 배율의 올림이고, 레벨 값의 합은 표와 같다.
#[test]
fn the_probe_counts_with_the_games_own_rules() {
    assert_eq!(cost_to(1), crate::progression::LEVEL_BASE);
    assert_eq!(level_for(cost_to(7)), (7, 0));
    assert_eq!(level_for(cost_to(7) - 1).0, 6);
    let sanctuary = take(0);
    // 서막 밖 첫 지역: 엘리트 셋 · 문지기 · 필드 보스가 선다.
    assert_eq!(sanctuary.elites.0, 3);
    assert!(sanctuary.keeper > 0 && sanctuary.field > 0);
    assert_eq!(
        sanctuary.firsts,
        3 * ELITE_FIRST_EMBERS + FIELD_FIRST_EMBERS
    );
    assert!(sanctuary.first() > sanctuary.rerun() && sanctuary.rerun() > sanctuary.lap());
}

/// 맺음 하나를 켜는 가장 싼 점수(0291 — 순수한 판의 셈으로): 시작 무기(한손검)의 판에서 스킬 둘을 다 올리고(사장 "기술 두 개 마스터"),
/// 맺음 셋마다 그 갈래의 길을 위에서부터 사서(그 갈래의 칸 · 스킬 · 큰 기술 — 싼 것 · 위 줄 먼저, 줄이 잠겼으면 아무 데나 싼 것) 맺음이
/// 켜질 때까지 — 셋 가운데 가장 싼 것.
fn first_key_cost() -> u32 {
    use crate::skills::{Board, Entry, Offer, ENTRIES};
    const ALL: u32 = 999;
    let plate = crate::plates::Plate::Class(crate::weapons::Class::Sword);
    let mastered: Vec<Entry> = plate
        .entries()
        .into_iter()
        .map(|i| ENTRIES[i])
        .filter(|e| matches!(e, Entry::Skill(_)))
        .take(2)
        .collect();
    let mut best = u32::MAX;
    for k in crate::progression::KEYS {
        let key = Entry::Key(k);
        let mut b = Board::default();
        for &e in &mastered {
            while b.rank(e) < e.max() {
                if !crate::plates::buy_on(plate, &mut b, e, ALL) {
                    break;
                }
            }
        }
        let body: Vec<Entry> = crate::plates::Plate::Body
            .entries()
            .into_iter()
            .map(|i| ENTRIES[i])
            .collect();
        for _ in 0..80 {
            if b.offer(key, ALL) == Offer::Ready {
                b.buy(key, ALL);
                break;
            }
            // 몸의 판에서 이 갈래의 살 수 있는 것(위 줄 · 싼 것 먼저), 없으면 몸의 판 어디서든 싼 것(줄을 열려고).
            let ready = |e: &Entry| b.offer(*e, ALL) == Offer::Ready && !matches!(e, Entry::Key(_));
            let pick = body
                .iter()
                .filter(|e| {
                    ready(e)
                        && e.branch() == key.branch()
                        && !matches!(e, Entry::Link(_) | Entry::Vein(_))
                })
                .min_by_key(|e| (e.line(), e.price(b.rank(**e))))
                .or_else(|| {
                    body.iter()
                        .filter(|e| ready(e))
                        .min_by_key(|e| (e.price(b.rank(**e)), e.line()))
                })
                .copied();
            match pick {
                Some(e) => {
                    b.buy(e, ALL);
                }
                None => break,
            }
        }
        if b.cells.key == Some(k) {
            best = best.min(b.spent());
        }
    }
    best
}

/// 지역 `stage`에서 처음 얻는 바탕(0291): 상자의 무기 · 장신구 · 방패(옛 숫돌 — 0308 조각 — 빼고, 앞 지역에서 이미 나온 것 빼고) · 숨은 덧옷 · 문지기와
/// 필드 보스의 장신구 · 시작의 검. 상인의 장신구는 사는 것이라 따로(`merchant`).
fn new_bases(stage: usize) -> (u32, u32) {
    use crate::drops::{all_bases, first};
    let def = STAGES[stage];
    let firsts = all_bases()
        .into_iter()
        .filter(|&b| first(b).is_some_and(|(r, _)| r == stage))
        .filter(|&b| match b {
            crate::items::Base::Charm(c) => {
                def.chest_loot.contains(&Loot::Charm(c))
                    || def.boss_charm == Some(c)
                    || def.field.as_ref().is_some_and(|f| f.charm == Some(c))
            }
            _ => true,
        })
        .count() as u32;
    let sold = if crate::drops::merchant_region() == Some(stage) {
        crate::growth::SHOP
            .iter()
            .filter(|(w, _)| crate::growth::needs_room(*w))
            .count() as u32
    } else {
        0
    };
    (firsts, sold)
}

/// 떨굼의 기댓값(0291): (처음 다 깨기, 다음 판에 다시 다 깨기, 쉬고 한 바퀴).
fn expected_drops(t: &Take, field: bool) -> (f32, f32, f32) {
    use crate::tuning::{ELITE_REPEAT_SPARE, HORDE_HOARD_ITEM, MOB_ITEM_DROP};
    let mobs = t.foes as f32 * MOB_ITEM_DROP;
    let boss = 1.0 + f32::from(field) + t.hoards.0 as f32 * HORDE_HOARD_ITEM;
    let elites = t.elites.0 as f32;
    (
        mobs + elites + boss,
        mobs + elites * ELITE_REPEAT_SPARE + boss,
        mobs,
    )
}

#[test]
#[ignore = "재는 시험 — cargo test economy_probe -- --ignored --nocapture"]
fn economy_probe() {
    // 지역마다 한 줄(0392 — 넷에서 멈춰 있어 다섯째 지역부터는 재다 멈췄다: 아홉으로 맞춘다).
    let names = [
        "성소",
        "마을",
        "정원",
        "작업층",
        "울림",
        "안쪽",
        "빈 자리",
        "목마른",
        "아래",
    ];
    assert_eq!(names.len(), REGIONS, "a name per region");
    let takes: Vec<Take> = (0..REGIONS).map(take).collect();
    let prologue = take(PROLOGUE).first();
    println!("\n== 지역마다의 잔불(등급 · 적 수 · 값) ==");
    println!("지역     등급  서 있는 적(수/잔불)  엘리트  문지기  필드  무더기  처음 보상 | 처음 다 깨기  쉬고 한 바퀴  다음 판 | 여정");
    for (i, t) in takes.iter().enumerate() {
        println!(
            "{:<6} {:>4} {:>10}/{:<6} {:>6} {:>6} {:>5} {:>6} {:>8} | {:>10} {:>10} {:>8} | {:>4}",
            names[i],
            STAGES[i].tier,
            t.mobs.0,
            t.mobs.1,
            t.elites.1,
            t.keeper,
            t.field,
            t.hoards.1,
            t.firsts,
            t.first(),
            t.lap(),
            t.rerun(),
            t.journey.0
        );
    }
    println!("서막 숲: {prologue}");
    let codex = codex_total();
    let journey: u32 = takes.iter().map(|t| t.journey.0).sum();
    let firsts: u32 = takes.iter().map(Take::first).sum::<u32>() + prologue;
    let rerun: u32 = takes.iter().map(Take::rerun).sum();
    println!("\n== 한 번씩 받는 것 ==");
    println!(
        "쓰러뜨림 {firsts} + 여정 {journey} + 도감 {codex} = {}",
        firsts + journey + codex
    );
    println!("다음 판을 다 깨면 +{rerun}");

    println!("\n== 도착 레벨(전부 잡고 여정을 다 받고 모두 레벨에 — 도감은 따로) ==");
    let mut sum = prologue;
    for (i, t) in takes.iter().enumerate() {
        sum += t.first() + t.journey.0;
        let (lv, left) = level_for(sum);
        let next = names.get(i + 1).copied().unwrap_or("끝");
        println!(
            "{} 뒤({next} 도착): 누적 {sum} → Lv{lv}(남는 잔불 {left}) · 쉬고 한 바퀴 더 돌면 +{}",
            names[i],
            t.lap()
        );
    }
    println!("도감을 다 받으면 +{codex}(지역에 고르게 들지는 않는다)");

    println!("\n== 쓸 곳 ==");
    let top = level_for(u32::MAX).0;
    let levels = cost_to(top);
    let shop: u32 = crate::growth::SHOP.iter().map(|&(_, p)| p).sum();
    println!("레벨 {top}까지 {levels} · 상인의 진열 전부 {shop}");
    for lv in [5, 7, 10, top] {
        println!("  Lv{lv}까지 {}", cost_to(lv));
    }
    // 상인의 짐(0291): 지역마다 짐 셋의 값(굴린 것의 평균 — 씨앗 200) — 그 지역을 처음 다 깨는 벌이와 견준다.
    for (i, t) in takes.iter().enumerate() {
        let pool = crate::drops::pool(i, |_, _| true);
        let (mut sum, mut n, mut lo, mut hi) = (0u32, 0u32, u32::MAX, 0u32);
        for seed in 0..200u64 {
            for it in
                crate::merchant::roll_stock(i, &pool, seed.wrapping_mul(0x9E37_79B9_7F4A_7C15))
            {
                let p = crate::merchant::price(&it);
                sum += p;
                n += 1;
                lo = lo.min(p);
                hi = hi.max(p);
            }
        }
        println!(
            "  상인의 짐({}): 하나 평균 {} (싼 것 {lo} · 비싼 것 {hi}) — 처음 다 깨기 {} · 다음 판 {}",
            names[i],
            sum / n.max(1),
            t.first(),
            t.rerun()
        );
    }
    let once = firsts + journey + codex;
    let need = levels + shop;
    println!(
        "레벨 + 상인의 진열 = {need}: 한 번씩 받는 것 {once} + 다음 판 {:.1}번",
        need.saturating_sub(once) as f32 / rerun as f32
    );

    println!(
        "\n== 아이템(0291 — 처음 얻는 바탕 + 떨굼의 기댓값, 가방 {}) ==",
        crate::items::BAG_CAP
    );
    println!("지역     잡몹  처음 바탕(+상인) | 떨굼 처음 다 깨기  다음 판  쉬고 한 바퀴 | 가방: 지역 끝(정리 안 함)  지역마다 정리하면 최고");
    let (mut bases, mut untidy) = (0.0f32, 0.0f32);
    let (mut first_total, mut rerun_total) = (0.0f32, 0.0f32);
    for (i, t) in takes.iter().enumerate() {
        let (got, sold) = new_bases(i);
        let (first, rerun, lap) = expected_drops(t, STAGES[i].field.is_some());
        let peak = bases + (got + sold) as f32 + first;
        bases += (got + sold) as f32;
        untidy += (got + sold) as f32 + first;
        first_total += first;
        rerun_total += rerun;
        println!(
            "{:<6} {:>5} {:>8}(+{}) | {:>14.1} {:>8.1} {:>11.2} | {:>22.1} {:>18.1}",
            names[i], t.foes, got, sold, first, rerun, lap, untidy, peak
        );
    }
    println!(
        "한 바퀴(처음 다 깨기)의 떨굼 {first_total:.1} · 다음 판 {rerun_total:.1} — 바탕 {bases:.0}(무기 · 방패 · 장신구 · 덧옷 {})",
        crate::drops::all_bases().len()
    );

    println!("\n== 핵심 패시브(맺음)까지 — 0291 \"핵심 패시브 열기 위한 여정 너무 빡빡해\" ==");
    let first_key = first_key_cost();
    println!(
        "맺음 하나를 켜는 가장 싼 길(스킬 둘을 다 올리고 — 사장 \"패시브 얻고 기술 두 개 마스터 하는동안\"): {first_key}점 (줄 {} · 그 갈래 {})",
        crate::skills::ROW_NEEDS[crate::skills::KEY_ROW],
        crate::skills::KEY_BRANCH
    );
    let mut sum = prologue;
    let mut fixed = crate::tutorial::REWARD_POINTS;
    for (i, t) in takes.iter().enumerate() {
        sum += t.first() + t.journey.0;
        fixed += t.elites.0 + 1 + t.shards + t.journey.1;
        let (lv, _) = level_for(sum);
        let have = lv + fixed;
        let next = names.get(i + 1).copied().unwrap_or("끝");
        let laps = if have >= first_key {
            "켤 수 있다".to_string()
        } else {
            // 모자라면 쉬고 한 바퀴씩(서 있는 적만 다시 선다)으로 몇 바퀴에 레벨이 닿나.
            let mut extra = 0;
            let mut s2 = sum;
            while level_for(s2).0 + fixed < first_key && extra < 99 {
                s2 += t.lap();
                extra += 1;
            }
            if level_for(s2).0 + fixed >= first_key {
                format!("{}점 모자람 — 쉬고 한 바퀴 {extra}번", first_key - have)
            } else {
                format!("{}점 모자람 — 레벨만으로는 닿지 않는다", first_key - have)
            }
        };
        println!(
            "{} 뒤({next} 도착): 기술 점수 {have} = 레벨 {lv} + 그 밖 {fixed}(튜토리얼 · 엘리트 · 핵 · 조각 · 여정) → {laps}",
            names[i]
        );
    }

    println!("\n== 기술 점수 ==");
    let elites: u32 = takes.iter().map(|t| t.elites.0).sum();
    let shards: u32 = takes.iter().map(|t| t.shards).sum();
    let jp: u32 = takes.iter().map(|t| t.journey.1).sum();
    let cores = CORE_CAP * REGIONS as u32;
    println!(
        "상한 {} = 레벨 {top} + 엘리트 {elites} + 핵 {cores}(문지기마다 {CORE_CAP}) + 조각 {shards} + 여정 {jp}",
        top + elites + cores + shards + jp
    );
    println!(
        "첫 판(문지기 한 번씩): 레벨 + {}",
        elites + REGIONS as u32 + shards + jp
    );
    for p in crate::plates::PLATES {
        let max: u32 = crate::skills::ENTRIES
            .iter()
            .filter(|&&e| p.has(e))
            .map(|&e| e.paid(e.max()))
            .sum();
        println!("  트리 {:<10} 다 올리면 {max}", crate::i18n::tr(p.name()));
    }
}

/// 아홉 지역의 셈(0316 6 · 162-6 — v0.11의 첫 걸음): 지금 네 지역의 **잰 값**을 Stage 5 ~ 9로 늘려, 지역 넷을 전제로 짠 숫자(적 등급
/// `tuning::TIERS` · 레벨 상한 `MAX_RANK` × 줄 셋 · 기술 점수의 샘)가 어디서 막히는지 찍는다. 값을 바꾸지 않는다 — 재기만 한다.
///   cargo test nine_regions_probe -- --ignored --nocapture
/// 가정(적어 둔다): 새 지역 하나 = 지금 넷의 등급 1 환산 평균(서 있는 적 · 엘리트 셋 · 문지기 · 떼 마당 · 여정 · 조각), Stage 5 ~ 8은
/// 필드 보스 하나(계획 2절) · Stage 9는 문지기만. v0.11의 넓히기는 마을 · 정원 · 작업층에 필드 보스 하나씩. 다 쓰러뜨리고 다 받는 판과
/// 열에 여섯만 쓰러뜨리는 판(문지기 · 여정은 그대로)을 나란히.
#[test]
#[ignore = "재는 시험 — cargo test nine_regions_probe -- --ignored --nocapture"]
fn nine_regions_probe() {
    use crate::tuning::{tier, TIERS};
    const ALL: usize = 9;
    let names = [
        "1 성소",
        "2 마을",
        "3 정원",
        "4 작업층",
        "5 울림",
        "6 안쪽",
        "7 빈 자리",
        "8 목마른",
        "9 아래",
    ];
    let takes: Vec<Take> = (0..REGIONS).map(take).collect();
    let prologue = take(PROLOGUE).first();
    let n = REGIONS as f32;
    // 등급 1로 환산한 평균(새 지역의 틀).
    let per = |f: &dyn Fn(&Take) -> u32| -> f32 {
        takes
            .iter()
            .enumerate()
            .map(|(i, t)| f(t) as f32 / tier(STAGES[i].tier).embers)
            .sum::<f32>()
            / n
    };
    let mobs1 = per(&|t| t.mobs.1);
    let elites1 = per(&|t| t.elites.1);
    let field1 = takes[0].field as f32 / tier(STAGES[0].tier).embers;
    let keeper = takes.iter().map(|t| t.keeper).sum::<u32>() as f32 / n;
    let hoards = takes.iter().map(|t| t.hoards.1).sum::<u32>() as f32 / n;
    let journey = takes.iter().map(|t| t.journey.0).sum::<u32>() as f32 / n;
    let shards = takes.iter().map(|t| t.shards).sum::<u32>() as f32 / n;
    let jpoints = takes.iter().map(|t| t.journey.1).sum::<u32>() as f32 / n;
    println!("\n== 새 지역의 틀(지금 넷의 등급 1 환산 평균) ==");
    println!(
        "서 있는 적 {mobs1:.0} · 엘리트 셋 {elites1:.0} · 문지기 {keeper:.0} · 필드 보스 {field1:.0} · 무더기 {hoards:.0} · 여정 {journey:.0} · 조각 {shards:.1} · 여정의 점수 {jpoints:.1}"
    );

    // 잔불 배율의 두 길: 표 그대로(등급 4에서 멈춘다 — 지금 코드의 `tuning::tier`) · 기울기를 잇는다(등급 3 → 4의 차).
    let top = TIERS.len();
    let slope = TIERS[top - 1].embers - TIERS[top - 2].embers;
    let mul = |stage: usize, carry: bool| -> f32 {
        let t = stage + 1;
        if t <= top {
            TIERS[t - 1].embers
        } else if carry {
            TIERS[top - 1].embers + slope * (t - top) as f32
        } else {
            TIERS[top - 1].embers
        }
    };
    // 지역 하나의 처음 벌이(잔불 · 여정 포함) — `share`만큼만 쓰러뜨린다(문지기 · 여정은 그대로).
    let region = |stage: usize, carry: bool, share: f32| -> f32 {
        if stage < REGIONS {
            let t = &takes[stage];
            // v0.11: 필드 보스가 없는 옛 지역(마을 · 정원 · 작업층)에 하나씩.
            let add = if t.field == 0 {
                field1 * mul(stage, carry) + FIELD_FIRST_EMBERS as f32
            } else {
                0.0
            };
            (t.first() - t.keeper) as f32 * share
                + add * share
                + t.keeper as f32
                + t.journey.0 as f32
        } else {
            let m = mul(stage, carry);
            let field = if stage < ALL - 1 {
                field1 * m + FIELD_FIRST_EMBERS as f32
            } else {
                0.0
            };
            let firsts = 3.0 * ELITE_FIRST_EMBERS as f32;
            ((mobs1 + elites1) * m + hoards + firsts + field) * share + keeper + journey
        }
    };
    // 레벨 값은 상한 없이도 같은 식으로 이어진다고 보고(`LEVEL_BASE + LEVEL_STEP × 레벨`) 닿는 레벨을 낸다.
    let open_level = |embers: f32| -> u32 {
        let (mut lv, mut left) = (0u32, embers);
        loop {
            let c = (crate::progression::LEVEL_BASE + crate::progression::LEVEL_STEP * lv) as f32;
            if left < c {
                return lv;
            }
            left -= c;
            lv += 1;
        }
    };
    let cap = level_for(u32::MAX).0;
    let cap_cost = cost_to(cap);
    for (label, carry) in [
        ("표 그대로(등급 4의 배율에서 멈춘다)", false),
        ("기울기를 잇는다(등급마다 +0.4)", true),
    ] {
        println!("\n== 잔불과 레벨 — {label} ==");
        println!("지역        배율 | 처음 벌이(다 · 여섯 할) | 누적(다) → 레벨(상한 {cap} · 상한 없으면) 남는 잔불 | 누적(여섯 할) → 레벨");
        let (mut full, mut part) = (prologue as f32, prologue as f32);
        for (s, name) in names.iter().enumerate() {
            let (a, b) = (region(s, carry, 1.0), region(s, carry, 0.6));
            full += a;
            part += b;
            let over = (full - cap_cost as f32).max(0.0);
            println!(
                "{name:<10} {:>4.1} | {a:>6.0} · {b:>6.0} | {full:>6.0} → Lv{:>2} · Lv{:>2}  남음 {over:>5.0} | {part:>6.0} → Lv{:>2} · Lv{:>2}",
                mul(s, carry),
                open_level(full).min(cap),
                open_level(full),
                open_level(part).min(cap),
                open_level(part),
            );
        }
        println!(
            "상한 {cap}까지 {cap_cost} · 상인의 진열 {} — 그 뒤의 잔불은 떠돌이 상인의 짐(하나 97 ~ 103)뿐",
            crate::growth::SHOP.iter().map(|&(_, p)| p).sum::<u32>()
        );
    }

    println!("\n== 기술 점수(첫 판 — 문지기마다 핵 하나) ==");
    let trees: Vec<(String, u32)> = crate::plates::PLATES
        .iter()
        .map(|p| {
            (
                crate::i18n::tr(p.name()).to_string(),
                crate::skills::ENTRIES
                    .iter()
                    .filter(|&&e| p.has(e))
                    .map(|&e| e.paid(e.max()))
                    .sum(),
            )
        })
        .collect();
    let body = trees[0].1;
    let (lo, hi) = trees[1..]
        .iter()
        .fold((u32::MAX, 0), |(lo, hi), (_, c)| (lo.min(*c), hi.max(*c)));
    println!(
        "쓸 곳: 몸의 판 {body} · 무기 판 하나 {lo} ~ {hi} → 든 무기 하나 + 몸 {} ~ {} · 든 무기 둘 + 몸 {} ~ {}",
        body + lo,
        body + hi,
        body + 2 * lo,
        body + 2 * hi
    );
    println!("지역        이 지역의 점수(엘리트 + 핵 + 조각 + 여정) | 누적 + 레벨(상한 {cap}) = 가진 점수 | 레벨 상한이 없으면");
    let mut fixed = crate::tutorial::REWARD_POINTS as f32;
    let mut full = prologue as f32;
    for (s, name) in names.iter().enumerate() {
        let here = if s < REGIONS {
            let t = &takes[s];
            (t.elites.0 + 1 + t.shards + t.journey.1) as f32
        } else {
            3.0 + 1.0 + shards + jpoints
        };
        fixed += here;
        full += region(s, true, 1.0);
        let lv = open_level(full);
        println!(
            "{name:<10} {here:>5.1} | {fixed:>5.1} + {:>2} = {:>5.1} | {:>5.1}",
            lv.min(cap),
            fixed + lv.min(cap) as f32,
            fixed + lv as f32
        );
    }
    println!(
        "다시 도는 판의 핵(문지기마다 {CORE_CAP}까지)으로 +{} 더",
        (CORE_CAP - 1) * ALL as u32
    );

    println!(
        "\n== 대 수(검 평타로 쓰러뜨리기까지 — 닿은 몸: 힘 다섯 단이면 평타 {}) ==",
        { crate::weapons::Id::Sword.def().hit(0).unwrap().damage + crate::progression::MIGHT_DMG }
    );
    let dmg =
        crate::weapons::Id::Sword.def().hit(0).unwrap().damage + crate::progression::MIGHT_DMG;
    let hp_slope = TIERS[top - 1].hp - TIERS[top - 2].hp;
    println!("등급   체력 배율(표 그대로 · 반 기울기 · 기울기 그대로) | 껍데기(30) · 등딱지(50) · 짐꾼(60)의 대 수(세 길마다)");
    for t in top..=ALL {
        let k = (t - top) as f32;
        let muls = [
            TIERS[top - 1].hp,
            TIERS[top - 1].hp + hp_slope * 0.5 * k,
            TIERS[top - 1].hp + hp_slope * k,
        ];
        let hits = |hp: i32, m: f32| ((hp as f32 * m).ceil() as i32 + dmg - 1) / dmg;
        let row: Vec<String> = [30, 50, 60]
            .iter()
            .map(|&hp| {
                format!(
                    "{}/{}/{}",
                    hits(hp, muls[0]),
                    hits(hp, muls[1]),
                    hits(hp, muls[2])
                )
            })
            .collect();
        println!(
            "{t:>4}   {:.2} · {:.2} · {:.2} | {}",
            muls[0],
            muls[1],
            muls[2],
            row.join("   ")
        );
    }
    println!(
        "방랑자의 몸: 체력 {} + 생명 다섯 단 {} = {} · 잡몹 한 대 {}(등급 {}부터 두 배) → 등급 4 위로 한 대가 더 커지면 버티는 대 수가 준다",
        crate::tuning::PLAYER_HP,
        crate::progression::LIFE_PER_RANK * crate::progression::MAX_RANK as i32,
        crate::tuning::PLAYER_HP + crate::progression::LIFE_PER_RANK * crate::progression::MAX_RANK as i32,
        crate::tuning::MOB_BLOW,
        crate::tuning::TIER_HEAVY_HITS
    );
}
