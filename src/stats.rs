//! 능력치 합치기(0064 M3, KB `concepts/action-rpg-stats-and-equipment.md`): `Stats = 기본 + Σ장신구 + 성장` 한 곳.
//! 더하기(체력·등잔·피해)는 합, 배율(공격 속도·회피 비용·잔불)은 곱, 끝에 상한·하한으로 극단 조합을 막는다.
//! 월드는 `Stats`만 읽는다 — 체력·등잔 수는 여기서, 랩 값(회피 비용·패링 창·공격 시간)은 `tune`이 휘어서 넘긴다
//! (회피 비용을 쓰는 곳이 여덟이라 한 곳에서 휜다).
use crate::tuning::{Tuning, FLASK_CHARGES, P, PLAYER_HP};

/// 보정 하나(장신구 한 줄·성장 한 칸). 기본값 = 아무것도 안 바꿈.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mods {
    /// 최대 체력 +.
    pub hp: i32,
    /// 등잔 횟수 +.
    pub flask: i32,
    /// 등잔 한 모금 회복 +.
    pub heal: i32,
    /// 주는 피해 +(타마다).
    pub dmg: i32,
    /// 받는 피해 +(맞을 때마다).
    pub taken: i32,
    /// 공격 빠르기 배(1 = 그대로, 0.85 = 15% 느림 — 선딜·활성·후딜·모으기 시간이 1/배).
    pub atk_speed: f32,
    /// 회피 스태미나 배.
    pub dodge_cost: f32,
    /// 패링 창 +(초).
    pub parry: f32,
    /// 적이 쓰러질 때마다 스태미나 +.
    pub kill_stamina: f32,
    /// 잔불 배.
    pub ember: f32,
    /// 최대 스태미나 +(레벨 기력, 0102).
    pub stamina_max: f32,
    /// 스태미나 차는 빠르기 배(레벨 기력 3·5단).
    pub stamina_regen: f32,
    /// 주는 자세 피해 배(레벨 힘).
    pub poise: f32,
    /// 강타 피해 +(레벨 힘 3단) — 강타·패링 반격만.
    pub heavy_dmg: i32,
    /// 다 모은 강공격 피해 +(0274 ④ 대검의 보조특성 "어깨에 걸친 날의 무게") — 쥐어 다 모은 강공격만(패링 반격 · 덜 모은 것은 아니다).
    pub charged_dmg: i32,
    /// 적이 쓰러질 때마다 체력 +(0274 ⑤ 낫의 보조특성 "거두는 손").
    pub kill_heal: i32,
    /// 종류의 원거리 수단(RB — 사격 무기의 볼트 · 화살은 아니다) 피해 +(0274 ⑥ 완드의 보조특성 "입에 붙은 말").
    pub toss_dmg: i32,
    /// 평타 피해 +(레벨 힘 5단) — 콤보·대시 공격만.
    pub light_dmg: i32,
    /// 열린 틈의 타 피해 +(0127 "깨진 종 조각") — 패링으로 드러났거나 자세가 깨진 적을 칠 때만.
    pub opened_dmg: i32,
    /// 맞을 때 밀리는 배(0176 덧옷 — 1 = 그대로, 0.5 = 반만 밀린다).
    pub knock: f32,
    /// 맞을 때 휘청이는(경직) 시간의 배(0176 덧옷).
    pub flinch: f32,
    /// 쇠뇌 볼트·모은 사격·수류탄 피해 +(0180 — 아이템 옵션).
    pub shot_dmg: i32,
    /// 탄창 +(0180 — 벼린 쇠뇌가 주던 칸, 0308부터 주는 곳은 없다).
    pub mag: i32,
    /// 스킬 대기 배(0223 V4 아이템 옵션 — 1 = 그대로, 0.9 = 10% 짧게).
    pub skill_cd: f32,
    /// 타입 게이지가 쌓이는 배(0223 V4 아이템 옵션 — 1 = 그대로).
    pub ail: f32,
    /// 모든 공격의 기본 피해 배(0404 레벨 힘 6·7단 — 평타 · 강공격 · 탄 · 스킬 · 큰 기술 · 내려찍기). 1 = 그대로.
    pub power: f32,
    /// 최대 체력의 상한 +(0404 레벨 생명 6·7단 — 앞 다섯 단까지의 상한은 그대로 두고 더 연 단만큼만 올린다).
    pub hp_cap: i32,
}

impl Mods {
    /// 아무것도 안 바꾸는 보정 — 상수 표(장신구 `charms::TABLE` · 덧옷 `garb::TABLE` · 종류의 보조특성 `weapons::CLASSES`)가 `..Mods::NONE`으로 쓴다.
    pub const NONE: Mods = Mods {
        hp: 0,
        flask: 0,
        heal: 0,
        dmg: 0,
        taken: 0,
        atk_speed: 1.0,
        dodge_cost: 1.0,
        parry: 0.0,
        kill_stamina: 0.0,
        ember: 1.0,
        stamina_max: 0.0,
        stamina_regen: 1.0,
        poise: 1.0,
        heavy_dmg: 0,
        charged_dmg: 0,
        kill_heal: 0,
        toss_dmg: 0,
        light_dmg: 0,
        opened_dmg: 0,
        knock: 1.0,
        flinch: 1.0,
        shot_dmg: 0,
        mag: 0,
        skill_cd: 1.0,
        ail: 1.0,
        power: 1.0,
        hp_cap: 0,
    };
}

impl Default for Mods {
    fn default() -> Self {
        Mods::NONE
    }
}

/// 합친 능력치.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stats {
    pub max_hp: i32,
    pub flask: i32,
    pub heal: i32,
    pub dmg: i32,
    pub taken: i32,
    pub atk_speed: f32,
    pub dodge_cost: f32,
    pub parry: f32,
    pub kill_stamina: f32,
    pub ember: f32,
    /// 최대 스태미나 +(랩 `stamina.max`에 더한다).
    pub stamina_max: f32,
    pub stamina_regen: f32,
    pub poise: f32,
    pub heavy_dmg: i32,
    pub charged_dmg: i32,
    pub kill_heal: i32,
    pub toss_dmg: i32,
    pub light_dmg: i32,
    pub opened_dmg: i32,
    /// 맞을 때 밀리는 배(0176 덧옷 — 1 = 그대로, 0.5 = 반만 밀린다).
    pub knock: f32,
    /// 맞을 때 휘청이는(경직) 시간의 배(0176 덧옷).
    pub flinch: f32,
    /// 쇠뇌 볼트·모은 사격·수류탄 피해 +(0180 — 아이템 옵션).
    pub shot_dmg: i32,
    /// 탄창 +(0180 — 0308부터 주는 곳은 없다).
    pub mag: i32,
    /// 스킬 대기 배 · 타입 게이지가 쌓이는 배(0223 V4 아이템 옵션).
    pub skill_cd: f32,
    pub ail: f32,
    /// 모든 공격의 기본 피해 배(0404) — 읽는 곳은 `Stats::hit` 하나.
    pub power: f32,
}

/// 상한·하한(극단 조합을 막는다 — KB).
/// 체력 상한 120(0104, 눈금 0158 N0): 생명 5단(50 → 100) 위에 장신구 "단단한 껍질"이 여전히 한 몫(+10) — 상한이 100이면 다 올린 뒤 껍질이 아무것도 안 한다.
const HP_RANGE: (i32, i32) = (10, 120);
const FLASK_RANGE: (i32, i32) = (0, 8);
const ATK_SPEED_RANGE: (f32, f32) = (0.6, 1.8);
const DODGE_COST_RANGE: (f32, f32) = (0.3, 2.0);
const PARRY_MAX: f32 = 0.15;
/// 밀림·휘청임 배의 범위(0176 — 맞아도 아예 안 밀리고 안 휘청이는 몸은 만들지 않는다: 맞음이 읽혀야 한다).
const KNOCK_RANGE: (f32, f32) = (0.35, 1.8);

impl Default for Stats {
    fn default() -> Self {
        Stats::compute(&[])
    }
}

impl Stats {
    pub fn compute(mods: &[Mods]) -> Stats {
        let mut s = Stats {
            max_hp: PLAYER_HP,
            flask: FLASK_CHARGES,
            heal: 0,
            dmg: 0,
            taken: 0,
            atk_speed: 1.0,
            dodge_cost: 1.0,
            parry: 0.0,
            kill_stamina: 0.0,
            ember: 1.0,
            stamina_max: 0.0,
            stamina_regen: 1.0,
            poise: 1.0,
            heavy_dmg: 0,
            charged_dmg: 0,
            kill_heal: 0,
            toss_dmg: 0,
            light_dmg: 0,
            opened_dmg: 0,
            knock: 1.0,
            flinch: 1.0,
            shot_dmg: 0,
            mag: 0,
            skill_cd: 1.0,
            ail: 1.0,
            power: 1.0,
        };
        let mut hp_cap = HP_RANGE.1;
        for m in mods {
            hp_cap += m.hp_cap;
            s.max_hp += m.hp;
            s.flask += m.flask;
            s.heal += m.heal;
            s.dmg += m.dmg;
            s.taken += m.taken;
            s.atk_speed *= m.atk_speed;
            s.dodge_cost *= m.dodge_cost;
            s.parry += m.parry;
            s.kill_stamina += m.kill_stamina;
            s.ember *= m.ember;
            s.stamina_max += m.stamina_max;
            s.stamina_regen *= m.stamina_regen;
            s.poise *= m.poise;
            s.heavy_dmg += m.heavy_dmg;
            s.charged_dmg += m.charged_dmg;
            s.kill_heal += m.kill_heal;
            s.toss_dmg += m.toss_dmg;
            s.light_dmg += m.light_dmg;
            s.opened_dmg += m.opened_dmg;
            s.knock *= m.knock;
            s.flinch *= m.flinch;
            s.shot_dmg += m.shot_dmg;
            s.mag += m.mag;
            s.skill_cd *= m.skill_cd;
            s.ail *= m.ail;
            s.power *= m.power;
        }
        s.max_hp = s.max_hp.clamp(HP_RANGE.0, hp_cap);
        s.flask = s.flask.clamp(FLASK_RANGE.0, FLASK_RANGE.1);
        s.heal = s.heal.max(0);
        s.dmg = s.dmg.max(0);
        s.taken = s.taken.max(0);
        s.atk_speed = s.atk_speed.clamp(ATK_SPEED_RANGE.0, ATK_SPEED_RANGE.1);
        s.dodge_cost = s.dodge_cost.clamp(DODGE_COST_RANGE.0, DODGE_COST_RANGE.1);
        s.parry = s.parry.clamp(0.0, PARRY_MAX);
        s.kill_stamina = s.kill_stamina.max(0.0);
        s.ember = s.ember.max(0.0);
        s.stamina_max = s.stamina_max.max(0.0);
        s.stamina_regen = s.stamina_regen.max(0.1);
        s.poise = s.poise.max(0.0);
        s.heavy_dmg = s.heavy_dmg.max(0);
        s.charged_dmg = s.charged_dmg.max(0);
        s.kill_heal = s.kill_heal.max(0);
        s.toss_dmg = s.toss_dmg.max(0);
        s.light_dmg = s.light_dmg.max(0);
        s.opened_dmg = s.opened_dmg.max(0);
        s.knock = s.knock.clamp(KNOCK_RANGE.0, KNOCK_RANGE.1);
        s.flinch = s.flinch.clamp(KNOCK_RANGE.0, KNOCK_RANGE.1);
        s.shot_dmg = s.shot_dmg.max(0);
        s.mag = s.mag.max(0);
        // 옵션을 다 모아도 스킬이 반보다 빨리 돌지 않고, 게이지가 배보다 빨리 차지 않는다.
        s.skill_cd = s.skill_cd.clamp(0.5, 1.5);
        s.ail = s.ail.clamp(0.5, 2.0);
        s
    }

    /// 방랑자의 타 하나의 기본 피해(0404): (모든 타의 덤 `dmg` + 그 타의 피해) × `power`, 반올림. 방랑자가 주는 피해는 모두 이 한 곳을
    /// 지난다 — 치명타 · 열린 틈 · 급소 · 타입의 배는 그 뒤에(`hurt_by`). 타입이 스스로 내는 피해(화상 · 피 흘림)는 지나지 않는다.
    pub fn hit(&self, damage: i32) -> i32 {
        ((self.dmg + damage) as f32 * self.power).round() as i32
    }

    /// 최대 스태미나(랩 기본값 + 레벨). HUD 막대·쉬기·다시 서기가 쓴다(로직은 `tune`의 휜 값).
    pub fn max_stamina(&self) -> f32 {
        crate::tuning::SPECS[crate::tuning::idx(P::StaminaMax)].def + self.stamina_max
    }

    /// 랩 값을 이 능력치로 휜 사본(로직은 이것을 읽는다). 기본 능력치면 그대로.
    pub fn tune(&self, t: &Tuning) -> Tuning {
        let mut o = t.clone();
        if *self == Stats::default() {
            return o;
        }
        o.bend(P::StaminaDodge, t[P::StaminaDodge] * self.dodge_cost);
        o.bend(P::ParryWindow, t[P::ParryWindow] + self.parry);
        o.bend(P::FlaskHeal, t[P::FlaskHeal] + self.heal as f32);
        o.bend(P::StaminaMax, t[P::StaminaMax] + self.stamina_max);
        o.bend(P::StaminaRegen, t[P::StaminaRegen] * self.stamina_regen);
        // 덧옷(0176): 맞을 때의 밀림·휘청임 — 맞음을 받는 한 자리(`wanderer_takes_hit`)가 이 값을 읽는다.
        o.bend(P::HitKnock, t[P::HitKnock] * self.knock);
        o.bend(P::HitStun, t[P::HitStun] * self.flinch);
        for p in [
            P::AttackStartup,
            P::AttackActive,
            P::AttackRecovery,
            P::HeavyCharge,
            P::HeavyStartup,
            P::HeavyActive,
            P::HeavyRecovery,
        ] {
            o.bend(p, t[p] / self.atk_speed);
        }
        o
    }
}

/// 장비 창의 상태 줄(0067): 무엇을 보이나·어느 쪽이 좋은가. 글·단위는 앱이(i18n).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Line {
    MaxHp,
    Flask,
    Heal,
    Dmg,
    Taken,
    AtkSpeed,
    DodgeCost,
    Parry,
    KillStamina,
    Ember,
    /// 레벨(0104): 최대 스태미나 +·차는 빠르기·자세 피해·강타·평타.
    StaminaMax,
    StaminaRegen,
    Poise,
    HeavyDmg,
    LightDmg,
    /// 모든 공격의 피해 배(0404 힘 6·7단).
    Power,
    /// 열린 틈의 타 피해(0127).
    OpenedDmg,
    /// 맞을 때 밀림·휘청임(0176 덧옷 — 배).
    Knock,
    Flinch,
}

pub const LINES: [Line; 19] = [
    Line::MaxHp,
    Line::Flask,
    Line::Heal,
    Line::StaminaMax,
    Line::StaminaRegen,
    Line::Power,
    Line::Dmg,
    Line::LightDmg,
    Line::HeavyDmg,
    Line::OpenedDmg,
    Line::Poise,
    Line::Taken,
    Line::Knock,
    Line::Flinch,
    Line::AtkSpeed,
    Line::DodgeCost,
    Line::Parry,
    Line::KillStamina,
    Line::Ember,
];

/// 바꾸면 어떻게 되나(좋아짐·나빠짐 — 화면은 색 + 화살표 + 숫자로, 색만으로 말하지 않는다).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Change {
    Same,
    Better,
    Worse,
}

impl Line {
    pub fn value(self, s: &Stats) -> f32 {
        match self {
            Line::MaxHp => s.max_hp as f32,
            Line::Flask => s.flask as f32,
            Line::Heal => s.heal as f32,
            Line::Dmg => s.dmg as f32,
            Line::Taken => s.taken as f32,
            Line::AtkSpeed => s.atk_speed,
            Line::DodgeCost => s.dodge_cost,
            Line::Parry => s.parry,
            Line::KillStamina => s.kill_stamina,
            Line::Ember => s.ember,
            Line::StaminaMax => s.stamina_max,
            Line::StaminaRegen => s.stamina_regen,
            Line::Poise => s.poise,
            Line::HeavyDmg => s.heavy_dmg as f32,
            Line::LightDmg => s.light_dmg as f32,
            Line::Power => s.power,
            Line::OpenedDmg => s.opened_dmg as f32,
            Line::Knock => s.knock,
            Line::Flinch => s.flinch,
        }
    }

    /// 늘 보이는 줄(나머지는 보정이 있을 때만 — KB: 줄이 늘면 칸이 넘친다).
    pub fn always(self) -> bool {
        // 공격 속도는 무기 숫자 줄(한 스윙 초 = 박자)이 맡는다 — 여기는 장신구 배율이 있을 때만(2026-11-07).
        matches!(self, Line::MaxHp | Line::Flask)
    }

    /// 작을수록 좋은 줄(받는 피해·회피 기력).
    fn lower_is_better(self) -> bool {
        matches!(
            self,
            Line::Taken | Line::DodgeCost | Line::Knock | Line::Flinch
        )
    }

    pub fn change(self, now: &Stats, then: &Stats) -> Change {
        let (a, b) = (self.value(now), self.value(then));
        if (a - b).abs() < 1e-4 {
            Change::Same
        } else if (b > a) != self.lower_is_better() {
            Change::Better
        } else {
            Change::Worse
        }
    }
}

/// 보일 줄: 늘 보이는 줄 + 지금(또는 바꾼 뒤) 기본값과 다른 줄. `then`이 있으면 줄마다 바꾼 뒤 값과 변화.
/// 상태 한 줄: 줄 · 지금 값 · (바꾼 뒤 값, 변화).
pub type Row = (Line, f32, Option<(f32, Change)>);

pub fn lines(now: &Stats, then: Option<&Stats>) -> Vec<Row> {
    lines_from(&Stats::default(), now, then)
}

/// `lines`와 같되 "기본값과 다른 줄"의 기본값을 준다 — 장비 창은 장신구를 뺀 능력치를 기본값으로(0104).
pub fn lines_from(base: &Stats, now: &Stats, then: Option<&Stats>) -> Vec<Row> {
    LINES
        .into_iter()
        .filter(|l| {
            let differs = |s: &Stats| (l.value(s) - l.value(base)).abs() > 1e-4;
            l.always() || differs(now) || then.is_some_and(differs)
        })
        .map(|l| {
            (
                l,
                l.value(now),
                then.map(|t| (l.value(t), l.change(now, t))),
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_add_sums_multiply_rates_and_clamp_extremes() {
        let base = Stats::default();
        assert_eq!((base.max_hp, base.flask), (PLAYER_HP, FLASK_CHARGES));
        let a = Mods {
            hp: 10,
            atk_speed: 0.85,
            ..Mods::default()
        };
        let b = Mods {
            hp: 20,
            dmg: 10,
            atk_speed: 0.85,
            ..Mods::default()
        };
        let s = Stats::compute(&[a, b]);
        assert_eq!(s.max_hp, PLAYER_HP + 30);
        assert_eq!(s.dmg, 10);
        assert!((s.atk_speed - 0.85 * 0.85).abs() < 1e-6, "rates multiply");
        // 극단은 묶인다.
        let silly = Mods {
            hp: 500,
            flask: -9,
            atk_speed: 0.1,
            parry: 1.0,
            ..Mods::default()
        };
        let s = Stats::compute(&[silly]);
        assert_eq!((s.max_hp, s.flask), (HP_RANGE.1, 0));
        assert_eq!(s.atk_speed, ATK_SPEED_RANGE.0);
        assert_eq!(s.parry, PARRY_MAX);
    }

    #[test]
    fn tuning_bends_dodge_cost_parry_window_and_attack_times() {
        let t = Tuning::default();
        assert_eq!(Stats::default().tune(&t), t, "default stats change nothing");
        let s = Stats::compute(&[Mods {
            dodge_cost: 0.7,
            parry: 0.06,
            atk_speed: 0.85,
            ..Mods::default()
        }]);
        let o = s.tune(&t);
        assert!((o[P::StaminaDodge] - t[P::StaminaDodge] * 0.7).abs() < 1e-4);
        assert!((o[P::ParryWindow] - (t[P::ParryWindow] + 0.06)).abs() < 1e-6);
        assert!(
            o[P::AttackRecovery] > t[P::AttackRecovery],
            "slower swings last longer"
        );
        assert_eq!(o[P::AttackRange], t[P::AttackRange], "reach untouched");
    }

    #[test]
    fn status_lines_show_the_basics_and_only_lines_that_a_change_touches() {
        let base = Stats::default();
        let shown: Vec<Line> = lines(&base, None).iter().map(|l| l.0).collect();
        // 공격 속도는 무기 숫자 줄(초)이 맡고, 배율은 장신구가 바꿀 때만(2026-11-07).
        assert_eq!(shown, vec![Line::MaxHp, Line::Flask]);
        // 맞바꿈 장신구(꿰맨 천: 체력 +10 · 기력 회복 −10%, 0127): 둘 다 보이고 하나는 좋아짐, 하나는 나빠짐.
        let cloth = Stats::compute(&[crate::charms::def(crate::charms::Id::Cloth).mods]);
        let preview = lines(&base, Some(&cloth));
        let hp = preview.iter().find(|l| l.0 == Line::MaxHp).unwrap();
        assert_eq!(hp.2.unwrap().1, Change::Better);
        let regen = preview.iter().find(|l| l.0 == Line::StaminaRegen).unwrap();
        assert_eq!(regen.2.unwrap().1, Change::Worse);
        // 무거운 손(0127): 강타 피해만 — 평타·공격 속도 줄은 보이지 않는다.
        let hand = Stats::compute(&[crate::charms::def(crate::charms::Id::Hand).mods]);
        let shown: Vec<Line> = lines(&base, Some(&hand)).iter().map(|l| l.0).collect();
        assert!(shown.contains(&Line::HeavyDmg));
        assert!(!shown.contains(&Line::Dmg) && !shown.contains(&Line::AtkSpeed));
        // 작을수록 좋은 줄: 받는 피해가 늘면 나빠짐, 회피 기력이 줄면 좋아짐.
        let feet = Stats::compute(&[crate::charms::def(crate::charms::Id::Feet).mods]);
        assert_eq!(Line::Taken.change(&base, &feet), Change::Worse);
        assert_eq!(Line::DodgeCost.change(&base, &feet), Change::Better);
        assert_eq!(Line::MaxHp.change(&base, &feet), Change::Same);
    }
}
