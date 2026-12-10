//! 천 쓴 것(0345): 앞에서 온 평타 · 탄은 천이 먹는다(체력은 그대로, 자세만) — 뒤 · 강타는 든다, 자세가 깨지면 천이 벗겨진다.
use super::*;

/// 방랑자 앞(-z) 1.5 m에 선 천 쓴 것(`facing` — 0 = 방랑자를 본다)을 한 번 친다: (잃은 체력, 먹음, 튕김, 멈춤, 자세 막대).
fn strike_once(facing: f32, heavy: bool) -> (i32, bool, bool, bool, f32) {
    let t = Tuning::default();
    let mut w = World::new("test", 20.0);
    w.player.facing = std::f32::consts::PI;
    let i = w.spawn(Kind::Shrouded, vec3(0.0, 0.0, -1.5));
    w.enemies[i].facing = facing;
    idle(&mut w);
    let hp = w.enemies[i].hp;
    let mut ev = w.step(
        &Actions {
            attack: true,
            attack_held: heavy,
            ..Default::default()
        },
        &t,
    );
    let mut stopped = false;
    for _ in 0..90 {
        w.player.stamina = 100.0;
        let hold = Actions {
            attack_held: heavy && !matches!(w.player.state, PState::Charging { t: e } if e > 0.8),
            ..Default::default()
        };
        ev.extend(w.step(&hold, &t));
        w.enemies[i].facing = facing;
        stopped |= w.hitstop > 0.0;
        if w.enemies[i].hp < hp {
            break;
        }
    }
    (
        hp - w.enemies[i].hp,
        ev.iter().any(|e| matches!(e, Event::Muffle { .. })),
        ev.iter().any(|e| matches!(e, Event::Deflect { .. })),
        stopped,
        w.enemies[i].stance.poise,
    )
}

/// 앞의 평타: 체력은 한 눈금도 안 깎이고 자세만 쌓인다 — 튕기지도 멈추지도 않는다(값이 없는 타). 뒤의 평타 · 앞의 강타는 든다.
#[test]
fn the_cloth_swallows_a_light_blow_from_the_front_and_only_posture_builds() {
    let (lost, muffled, clang, stopped, poise) = strike_once(0.0, false);
    assert_eq!(lost, 0, "front light: nothing");
    assert!(muffled && !clang, "muffled, not deflected");
    assert!(!stopped, "no hitstop on a swallowed blow");
    assert!(poise > 0.0, "posture builds");
    let back = strike_once(std::f32::consts::PI, false);
    assert!(back.0 >= 10, "light from behind lands: {}", back.0);
    assert!(!back.1, "no cloth behind");
    // 옆(막는 각 140° 밖 — 90°)도 든다.
    let side = strike_once(std::f32::consts::FRAC_PI_2, false);
    assert!(side.0 >= 10 && !side.1, "the side is open: {}", side.0);
    // 강타를 모으는 첫 평타는 먹히고, 강타는 든다.
    assert!(strike_once(0.0, true).0 >= 10, "a heavy goes through");
}

/// 앞에서 두들기면 자세가 깨지며 천이 벗겨진다(한 번) — 그 뒤로는 앞의 평타도 든다, 휘청임이 끝난 뒤에도.
/// 자세의 두께는 잔재와 같다(천이 따로 두껍지 않다 — 앞에서 몇 대에 벗겨지는지는 무기의 자세 피해가 정한다).
#[test]
fn breaking_its_posture_takes_the_cloth_off_for_good() {
    let t = Tuning::default();
    let mut w = World::new("test", 20.0);
    w.unhurt = true;
    w.player.facing = std::f32::consts::PI;
    let i = w.spawn(Kind::Shrouded, vec3(0.0, 0.0, -1.6));
    let husk = Enemy::new(Kind::Husk, Vec3::ZERO);
    assert!(w.enemies[i].veiled());
    assert!((poise_max(&w.enemies[i], &t) - poise_max(&husk, &t)).abs() < 1e-4);
    let hp = w.enemies[i].hp;
    let (mut unveils, mut blows) = (0, 0);
    for tick in 0..60 * 12 {
        w.player.stamina = 100.0;
        w.enemies[i].facing = 0.0;
        w.enemies[i].pos = vec3(0.0, 0.0, -1.6);
        let ev = w.step(
            &Actions {
                attack: tick % 2 == 0,
                ..Default::default()
            },
            &t,
        );
        blows += ev
            .iter()
            .filter(|e| matches!(e, Event::Muffle { .. }))
            .count();
        unveils += ev
            .iter()
            .filter(|e| matches!(e, Event::Unveil { .. }))
            .count();
        if unveils > 0 {
            break;
        }
    }
    assert_eq!(unveils, 1);
    assert_eq!(w.enemies[i].hp, hp, "the cloth took every blow");
    assert!(blows >= 2, "several swallowed blows: {blows}");
    assert!(w.enemies[i].unveiled && !w.enemies[i].veiled());
    // 휘청임이 끝나도 천은 돌아오지 않는다.
    w.enemies[i].state = EState::Idle;
    w.enemies[i].stance.broken = 0.0;
    w.enemies[i].stance.lock = 0.0;
    assert!(!w.enemies[i].guards(Vec3::Z), "bared for good");
    // 다시 깨져도 사건은 한 번뿐이다.
    let mut ev = Vec::new();
    add_poise(&mut w.enemies[i], 1000.0, None, &t, &mut ev);
    assert!(ev.iter().any(|e| matches!(e, Event::Break { .. })));
    assert!(!ev.iter().any(|e| matches!(e, Event::Unveil { .. })));
}

/// 탄도 같다: 앞에서 온 탄은 천이 먹고(체력 그대로 · 자세만), 뒤에서 온 탄은 든다.
#[test]
fn the_cloth_swallows_a_bolt_from_the_front() {
    let t = Tuning::default();
    let shot = |facing: f32| {
        let mut w = World::new("test", 20.0);
        w.unhurt = true;
        w.set_weapon(crate::weapons::Id::Crossbow);
        w.player.facing = std::f32::consts::PI;
        let i = w.spawn(Kind::Shrouded, vec3(0.0, 0.0, -5.0));
        w.enemies[i].facing = facing;
        idle(&mut w);
        let hp = w.enemies[i].hp;
        let mut ev = w.step(
            &Actions {
                cast: true,
                ..Default::default()
            },
            &t,
        );
        for _ in 0..120 {
            ev.extend(w.step(&Actions::default(), &t));
            w.enemies[i].facing = facing;
            w.enemies[i].pos = vec3(0.0, 0.0, -5.0);
        }
        (
            hp - w.enemies[i].hp,
            ev.iter().any(|e| matches!(e, Event::Muffle { .. })),
            w.enemies[i].stance.poise > 0.0 || w.enemies[i].unveiled,
        )
    };
    let (lost, muffled, pressed) = shot(0.0);
    assert_eq!(lost, 0);
    assert!(muffled && pressed);
    let (lost, muffled, _) = shot(std::f32::consts::PI);
    assert!(lost > 0 && !muffled, "from behind it lands: {lost}");
}

/// 천은 이 종만 쓴다 — 등딱지짐승의 앞은 그대로 한 눈금을 받고 울린다(0289 3).
#[test]
fn only_the_shrouded_wears_a_cloth() {
    for d in crate::species::ALL {
        assert_eq!(d.veil, d.kind == Kind::Shrouded, "{:?}", d.kind);
        if d.veil {
            assert!(d.guard_arc > 0.0 && !d.boss, "{:?}", d.kind);
        }
    }
}
