//! 적 틱(0159 R2): 한 함수였던 `tick_enemies`(507줄)를 단계마다 메서드로 나눴다 — 순서와 몸은 그대로다.
//!
//! 순서: 길 지도 → 알아차림 → 길(돌아가기·쫓기·턱 뛰기) → 떼 퍼지기 → 꼬투리의 물러남 → **적마다 한 틱**(`enemies_act`: 닿은 타를
//! 패링·막음·맞음으로 가른다) → 2단계 전환의 밀어냄 → 종 조각 → 남는 고리 → 돌진 미리 받기 → 패링의 결과 → 되울림 →
//! **방랑자가 맞는다**(`wanderer_takes_hit` — 체력을 깎는 한 자리, 0143). 새 피해 경로는 `hurt_player`에 친 자리를 넣는다.
use super::*;
use crate::det::Det;

/// 적마다 한 틱이 낸 것 — 뒤 단계(조각·고리·패링·맞음)가 이어 쓴다.
struct EnemyActs {
    /// 플레이어를 친 적의 자리(첫 하나) — 밀려나는 쪽.
    hurt_player: Option<Vec3>,
    /// 맞힌 적 가운데 가장 센 한 대(0289 1 — `Enemy::blow`, 0 = 없음).
    hurt_blow: i32,
    /// 튕긴 적(번호).
    parried: Vec<usize>,
    /// 이번 틱에 던진 종 조각(0125).
    thrown: Vec<Shard>,
    /// 2단계 전환이 터지며 밀어낼 쪽(0133).
    burst_push: Option<Vec3>,
    /// 맞서는 자(0107)가 못 받는 공격을 막았나.
    blocked: bool,
    /// 방패(0223)가 받은 타들 — (친 자리, 그 적의 구역 등급, 그 적의 한 대).
    guarded: Vec<(Vec3, u8, i32)>,
    /// 갈고리(0208)가 방랑자를 걸었으면 그 적의 자리 — 맞은 뒤 그쪽으로 끌려간다.
    pull_to: Option<Vec3>,
    /// 이번 틱에 터진 포자 버섯(0346) — (자리, 안개 반지름).
    spores: Vec<(Vec3, f32)>,
    /// 붙잡는 것(줄 매달이 0384 · 뿌리 손 0386 — `Enemy::grip`)이 방랑자를 잡았으면 못 움직이는 초(여럿이면 긴 것).
    grabbed: Option<f32>,
    /// 줄을 쥔 몸(0384 7절)이 줄을 당겼다 — (줄의 자리, 당길 판 수).
    pulls: Vec<(Vec3, usize)>,
    /// 놓지 못한 실(0392 5절)의 가닥이 방랑자에 닿았다(받아내지도 막지도 못했다) — 맞았으면 뿌리 쪽으로 끌린다.
    caught: bool,
}

impl World {
    pub(super) fn tick_enemies(&mut self, t: &Tuning, dt: f32, ev: &mut Vec<Event>) {
        let p = self.player.pos;
        let body = p.y + self.player.air;
        let parrying = self.parry_open(t);
        self.refresh_nav();
        self.tick_bonds(ev);
        self.tick_seeds();
        self.enemies_notice(p, body);
        self.enemy_calls(p, dt, ev);
        self.enemy_ways(p, body);
        self.bound_ways(p);
        self.tick_gatherers(p, dt, ev);
        self.tick_grubs(p, dt);
        self.tick_eels(p);
        self.tick_borers(p, ev);
        self.tick_moths();
        self.tick_wellkeeper(dt, ev);
        self.tick_beetle(dt, ev);
        self.enemy_spread();
        self.planter_hops(p);
        let facing = self.player.facing_dir();
        // 앞쪽에서 오는가(패링은 바라보는 쪽 반원 안만 — 위치 선정도 기술, KB timing-parry). 이어 패링이 쌓이면 넓어진다(0086).
        let front_cos = parry_front_cos(
            self.player.parry.chain_left > 0.0,
            self.player.parry.chain_n,
        );
        let in_front = |at: Vec3| {
            let d = vec3(at.x - p.x, 0.0, at.z - p.z).normalize_or_zero();
            d.dot(facing) > front_cos
        };
        let EnemyActs {
            mut hurt_player,
            mut hurt_blow,
            mut parried,
            mut thrown,
            burst_push,
            blocked,
            mut guarded,
            pull_to,
            spores,
            grabbed,
            pulls,
            caught,
        } = self.enemies_act(t, dt, ev, p, body, parrying, in_front);
        for (from, n) in pulls {
            self.pull_plates(from, n);
        }
        // 종 조각(0125): 날아가 플레이어에 닿으면 — 앞에서 패링 중이면 되돌아가고, 아니면 맞는다. 되돌아간 조각은 종지기를 깎는다.
        // 던진 종지기가 쓰러지면 날던 조각은 사라진다(KB ranged-boss — 쓰러진 뒤에 맞지 않게).
        self.shards.append(&mut thrown);
        self.rise_push(burst_push);
        let parries_before = self.tick_shards(
            dt,
            ev,
            p,
            body,
            parrying,
            in_front,
            &mut hurt_player,
            &mut hurt_blow,
            &mut guarded,
        );
        self.tick_lingers(t, dt, ev, p, body, &mut hurt_player, &mut hurt_blow);
        self.tick_pools(dt, ev, p, body, &mut hurt_player, &mut hurt_blow);
        self.tick_clouds(dt, &spores, ev);
        self.tick_dust(dt, ev);
        self.parry_charges(t, p, parrying, in_front, &mut parried);
        self.parry_carts(t, p, parrying, in_front, &mut parried);
        if blocked {
            ev.push(Event::Parry {
                at: p + Vec3::Y * 1.0,
            });
        }
        self.parries_land(t, ev, p, parried);
        // 되울림(0158 G2): 이번 틱에 성공한 패링마다 둘레가 울린다(패링 창은 건드리지 않는다 — 0095 원칙 2).
        let parries = ev
            .iter()
            .filter(|e| matches!(e, Event::Parry { .. }))
            .count()
            - parries_before;
        self.echo_ring(t, parries, ev);
        // 열린 손(0286 — 몽크의 빈 손의 결): 받아치면 흐름이 단번에 가득 찬다.
        if parries > 0 && self.bare() == Some(crate::weapons::Bare::OpenHand) {
            self.flow_gain(1.0);
        }
        let (hurt_player, hurt_blow, broke) =
            self.guards_land(t, ev, guarded, hurt_player, hurt_blow);
        self.wanderer_takes_hit(t, ev, hurt_player, hurt_blow);
        // 막기 깨짐도 맞은 뒤처럼 짧은 무적(0297) — 같은 틱의 다른 타는 위에서 이미 맞았다.
        if broke {
            let pl = &mut self.player;
            pl.hurt.left = pl.hurt.left.max(t[P::HitIframes]);
        }
        // 갈고리(0208): 이번 틱에 맞았으면(받아내지 않았으면) 권양지기 쪽으로 끌려간다 — 밀림 대신.
        if let (Some(to), true) = (pull_to, self.player.hurt.since == 0.0 && !self.bracing()) {
            let pl = &mut self.player;
            let d = vec3(to.x - pl.pos.x, 0.0, to.z - pl.pos.z);
            pl.vel = d.normalize_or_zero() * crate::tuning::HOOK_PULL;
        }
        // 놓지 못한 실(0392 5절): 이번 틱에 가닥에 맞았으면(받아내지 않았으면) 붙잡혀 뿌리 쪽으로 끌린다 — 칸은 되조이지 않는다.
        if caught && self.player.hurt.since == 0.0 && !self.bracing() {
            self.hold_caught();
        }
        // 줄 매달이(0384) · 뿌리 손(0386): 이번 틱에 잡혔으면(받아내지 않았으면) 붙들려 `Enemy::grip`초 못 움직인다 — 밀림 대신.
        // 잡힌 동안은 경직과 같다(누른 구르기는 풀리는 첫 틱까지 산다).
        if let (Some(dur), true) = (grabbed, self.player.hurt.since == 0.0 && !self.bracing()) {
            let pl = &mut self.player;
            pl.vel = Vec3::ZERO;
            pl.state = PState::Hurt { t: 0.0, dur };
        }
        self.tick_tethers(dt);
    }

    fn refresh_nav(&mut self) {
        // 길찾기(0043 → 0076): 몸 폭으로 곧게 못 가거나(벽·기둥·소품·턱) 높이가 다른 층이면 거리 지도를 따라
        // 앞으로 곧게 갈 수 있는 가장 먼 칸을 겨눈다(못 가면 그 자리에서 기다린다). 쫓는 적만 — 다른 상태는 길을 안 쓴다.
        if self.nav.as_ref().is_none_or(|n| n.stale(&self.obstacles)) {
            self.nav = Some(crate::nav::Nav::build(
                self.ground.as_ref(),
                &self.obstacles,
                self.arena,
            ));
            self.flow = None;
            self.home_flows.clear();
        }
    }

    fn enemies_notice(&mut self, p: Vec3, body: f32) {
        let nav = self.nav.as_ref().expect("built above");
        let clouds = &self.clouds;
        // 알아차림(0113): 제자리의 적은 시야(벽·턱 너머는 못 봄)·발소리·맞음으로 깨어 쫓고, 깨면 곁의 동료도 깬다.
        // 제자리에서 끈보다 멀어지고 플레이어도 그만큼 멀면 돌아간다. 플레이어가 제자리 끈 밖이면 알아차리지 않는다(되쫓기 왕복 없음).
        // 돌아가는 적(0338)은 제자리에 닿을 때까지 보지도 듣지도 맞지도 않는다 — 닿아 `Idle`이 된 다음 틱부터 다시 알아차린다.
        let mut woke: Vec<Vec3> = Vec::new();
        for en in self.enemies.iter_mut() {
            let Some((home, _)) = en.home else { continue };
            let from_home = vec3(p.x - home.x, 0.0, p.z - home.z).length();
            let d = vec3(p.x - en.pos.x, 0.0, p.z - en.pos.z).length();
            match en.state {
                EState::Idle => {
                    let near = from_home <= en.leash && (body - en.pos.y).abs() <= SIGHT_DY;
                    // 청소자(0120)는 보고 들어도 먹던 일을 한다 — 맞거나 곁의 동료가 깨면 싸운다.
                    // 안개(0382): 안과 밖은 서로 보지도 듣지도 못한다 — 안개 속에 서 있는 적은 밖의 방랑자를, 안개 속의 방랑자는 밖의
                    // 적을 깨우지 않는다(맞으면 깬다).
                    let sees = !en.docile
                        && near
                        && !super::veiled(clouds, en.pos, p)
                        && (d <= HEAR_RANGE || (d <= SIGHT_RANGE && nav.clear(en.pos, p, 0.1)));
                    if (sees || en.hurt > 0.0) && en.notice() {
                        woke.push(en.pos);
                    }
                }
                EState::Chase => {
                    let gone = vec3(en.pos.x - home.x, 0.0, en.pos.z - home.z).length();
                    // 필드 보스(0270 D)는 제 터를 지킨다: 방랑자가 터에서 끈보다 멀어지면 어디에 있든 돌아가 엎드린다.
                    let lost = if en.field {
                        from_home > en.leash
                    } else {
                        gone > en.leash && from_home > en.leash
                    };
                    if lost {
                        en.give_up();
                    }
                }
                // 엎드린 필드 보스(0270 D): 보이는 자리에서 `FIELD_WAKE_R` 안으로 다가오면 일어난다(벽 너머·다른 층은 아니다).
                // 집 진 집게(0383)는 다가가도 일어나지 않는다 — 종 조각의 고리가 집을 흔들어야 일어난다(`world::vent`).
                // 기억의 자리의 문지기(0392 9절 8)도 다가가서는 일어나지 않는다 — 제 방에 들어서야 스테이지가 깨운다.
                EState::Dormant if en.lying() && !en.bell_woken() && en.memory.is_none() => {
                    let near = from_home <= en.leash && (body - en.pos.y).abs() <= SIGHT_DY;
                    if near && d <= crate::tuning::FIELD_WAKE_R && nav.clear(en.pos, p, 0.1) {
                        en.stir();
                    }
                }
                _ => {}
            }
        }
        self.stir_fields(p);
        for at in woke {
            for en in self.enemies.iter_mut() {
                if en.state == EState::Idle && en.pos.distance(at) <= ALERT_RADIUS {
                    en.notice();
                }
            }
        }
    }

    /// 부르는 엘리트(0341): 맞은 뒤 `CALL_WINDUP`이 차면 둘레 `CALL_RADIUS`의 서 있는 적이 깬다 — 곁의 동료가 깨는 것(`ALERT_RADIUS`)과
    /// 같은 길(`notice`: 청소자도 깨고, 싸우지 않는 생물은 그대로)이되 훨씬 넓다. 방랑자가 제 끈 밖인 적은 부르지 않는다(깼다 곧
    /// 돌아가기만 한다 — 알아차림과 같은 조건).
    fn enemy_calls(&mut self, p: Vec3, dt: f32, ev: &mut Vec<Event>) {
        use crate::tuning::CALL_RADIUS;
        let mut calls: Vec<Vec3> = Vec::new();
        for en in self.enemies.iter_mut() {
            if en.has(Affix::Calling) && en.tick_call(dt) {
                calls.push(en.pos);
            }
        }
        for at in calls {
            ev.push(Event::Call {
                at,
                radius: CALL_RADIUS,
            });
            for en in self.enemies.iter_mut() {
                let Some((home, _)) = en.home else { continue };
                let reach = vec3(p.x - home.x, 0.0, p.z - home.z).length() <= en.leash;
                if reach && en.state == EState::Idle && en.pos.distance(at) <= CALL_RADIUS {
                    en.notice();
                }
            }
        }
    }

    /// 엎드린 필드 보스를 쳤다(0270 D "다가가거나 치면 일어난다"): 잠든 몸은 맞지 않는다(`active`가 거짓) — 방랑자의 탄·수류탄·
    /// 던진 무기가 몸 곁(`FIELD_STIR_R`)에 오면 맞힌 것으로 쳐 깨운다(피해는 없다). 근접은 닿기 전에 `FIELD_WAKE_R`이 먼저 깨운다.
    /// 방랑자가 터의 끈 밖이면 깨우지 않는다(일어났다 곧 돌아가 눕기만 한다).
    fn stir_fields(&mut self, p: Vec3) {
        let reach = crate::tuning::FIELD_STIR_R;
        let mut shots = self.bolts.iter().map(|b| b.pos).collect::<Vec<_>>();
        shots.extend(self.bombs.iter().map(|g| g.pos));
        shots.extend(self.skill_blades.iter().map(|b| b.pos));
        if shots.is_empty() {
            return;
        }
        for en in self
            .enemies
            .iter_mut()
            .filter(|e| e.lying() && !e.bell_woken() && e.memory.is_none())
        {
            let Some((home, _)) = en.home else { continue };
            if vec3(p.x - home.x, 0.0, p.z - home.z).length() > en.leash {
                continue;
            }
            let touched = shots.iter().any(|s| {
                vec3(s.x - en.pos.x, 0.0, s.z - en.pos.z).length() <= en.radius + reach
                    && s.y - en.pos.y <= en.height + reach
            });
            if touched {
                en.stir();
            }
        }
    }

    fn enemy_ways(&mut self, p: Vec3, body: f32) {
        // 안개 너머로 아나(0382 — `Enemy::fog_wise`): 안개가 가르는 동안 맞았으면 안다, 가르지 않게 되면 지운다.
        for en in self.enemies.iter_mut() {
            if !super::veiled(&self.clouds, en.pos, p) {
                en.fog_wise = false;
            } else if en.hurt > 0.0 {
                en.fog_wise = true;
            }
        }
        let nav = self.nav.as_ref().expect("built above");
        // 벽 너머(0384 12차 QA): 싸움터 끝까지 가는 고리는 벽에 막힌다 — 문 남쪽 쉼터까지 치던 것. 기둥은 가리지 않는다(10차).
        for en in self.enemies.iter_mut() {
            en.walled = en.far_rings() && !nav.g.sight(en.pos, p);
        }
        // 돌아가는 적의 길: 곧게 가면 바로, 아니면 제자리로 가는 거리 지도를 따라.
        for en in self
            .enemies
            .iter_mut()
            .filter(|e| e.state == EState::Return)
        {
            let Some((home, _)) = en.home else { continue };
            en.way = if nav.clear(en.pos, home, en.radius) {
                None
            } else {
                let cell = nav.g.cell_of(home).unwrap_or((0, 0));
                let flow = self
                    .home_flows
                    .entry(cell)
                    .or_insert_with(|| nav.flow(home));
                Some(nav.waypoint(flow, en.pos, en.radius).unwrap_or(home))
            };
        }
        let chasing = |en: &Enemy| en.state == EState::Chase;
        if self.enemies.iter().any(chasing) {
            let cell = nav.g.cell_of(p).unwrap_or((usize::MAX, usize::MAX));
            if self.flow.as_ref().is_none_or(|(c, _)| *c != cell) {
                self.flow = Some((cell, nav.flow(p)));
            }
            let dist = &self.flow.as_ref().expect("filled above").1;
            let clouds = &self.clouds;
            for en in self.enemies.iter_mut().filter(|e| chasing(e)) {
                // 안개가 가르면 놓친다(0382): 쫓던 적도 안개의 안과 밖으로 갈리면 방랑자를 못 본다 — 그 자리에 서서 걷지도 새로
                // 치지도 않는다(`way` = 제자리, 이미 든 공격은 끝까지 간다). 그 사이에 맞았으면 친 쪽을 알아 쫓기를 잇는다(`fog_wise`).
                // 안개가 걷히거나 같은 쪽에 서면 다시 본다.
                if super::veiled(clouds, en.pos, p) && !en.fog_wise && !en.swims() {
                    en.way = Some(en.pos);
                    continue;
                }
                // 턱을 뛰어오르기·뛰어내리기(0100): 길의 다음 칸이 뛰어야 하는 칸이고 변 앞에 왔으면 뛴다. 문지기(보스)는 걷기만.
                // 바닥에 박힌 뿌리 손(0386)도 뛰지 않는다.
                if en.hop.is_none() && !en.boss && !en.embedded() {
                    if let Some((land, _)) = nav.hop(dist, en.pos, en.radius) {
                        en.hop = Some(crate::enemy::Hop::new(en.pos, land));
                        en.way = None;
                        continue;
                    }
                }
                let same =
                    nav.g.cell_of(en.pos).is_some() && nav.g.cell_of(en.pos) == nav.g.cell_of(p);
                en.way = if (body - en.pos.y).abs() <= HIT_DY
                    && (same || nav.clear(en.pos, p, en.radius))
                {
                    None
                } else {
                    Some(nav.waypoint(dist, en.pos, en.radius).unwrap_or(en.pos))
                };
            }
        }
    }

    fn enemy_spread(&mut self) {
        // 떼 퍼지기(0076): 곁(몸 사이 `SPREAD_GAP` 안)의 적에게서 비키는 쪽 — 가까울수록 세게.
        let spots: Vec<(Vec3, f32, bool)> = self
            .enemies
            .iter()
            .map(|e| (e.pos, e.radius, e.active()))
            .collect();
        for (i, en) in self.enemies.iter_mut().enumerate() {
            let mut push = Vec3::ZERO;
            for (j, &(q, r, live)) in spots.iter().enumerate() {
                if i == j || !live {
                    continue;
                }
                let d = vec3(en.pos.x - q.x, 0.0, en.pos.z - q.z);
                let range = en.radius + r + SPREAD_GAP;
                let l = d.length();
                if l < range && l > 1e-4 {
                    push += d / l * (1.0 - l / range);
                }
            }
            en.spread = push;
        }
    }

    fn planter_hops(&mut self, p: Vec3) {
        let nav = self.nav.as_ref().expect("built above");
        // 꼬투리(0120): 너무 가까이 오면 한 번 깡충 물러난다 — 반대쪽부터 옆으로 조금씩 돌려 보며 곧게 갈 수 있는 바닥으로.
        for en in self.enemies.iter_mut() {
            let d = en.def();
            if d.behavior != crate::species::Behavior::Planter
                || en.hop.is_some()
                || en.hop_cd > 0.0
                || !matches!(en.state, EState::Chase | EState::Recover { .. })
            {
                continue;
            }
            let to = vec3(en.pos.x - p.x, 0.0, en.pos.z - p.z);
            if to.length() > d.retreat {
                continue;
            }
            let away = to.normalize_or(Vec3::Z);
            for deg in [0.0f32, 35.0, -35.0, 70.0, -70.0] {
                let dir = crate::det::turn_y(away, deg.to_radians());
                let mut land = en.pos + dir * crate::tuning::POD_HOP;
                if nav.g.cell_of(land).is_none() || !nav.clear(en.pos, land, en.radius) {
                    continue;
                }
                land.y = nav.g.height(land);
                en.hop = Some(crate::enemy::Hop::new(en.pos, land));
                en.hop_cd = crate::tuning::POD_HOP_CD;
                en.state = EState::Chase;
                en.plant_at = None;
                break;
            }
        }
    }

    /// 적마다 한 틱(뛰는 중이면 포물선만): 생각·움직임(`Enemy::tick`), 돌진 길이, 종 조각 던지기, 닿은 타를 패링·막음·맞음으로 가른다. 돌려주는 것은 그 결과(`EnemyActs`).
    #[allow(clippy::too_many_arguments)]
    fn enemies_act(
        &mut self,
        t: &Tuning,
        dt: f32,
        ev: &mut Vec<Event>,
        p: Vec3,
        body: f32,
        parrying: bool,
        in_front: impl Fn(Vec3) -> bool,
    ) -> EnemyActs {
        let nav = self.nav.as_ref().expect("built above");
        // 플레이어를 친 적의 자리(첫 하나) — 밀려나는 쪽.
        let mut hurt_player: Option<Vec3> = None;
        // 맞힌 적 가운데 가장 센 한 대(0289 1 — `Enemy::blow`: 잡몹 `MOB_BLOW` · 정예 · 보스 한 눈금, 등급 3부터 두 배).
        let mut hurt_blow: i32 = 0;
        let mut parried: Vec<usize> = Vec::new();
        let guarding = self.guarding();
        let mut guarded: Vec<(Vec3, u8, i32)> = Vec::new();
        // 이번 틱에 던진 종 조각(0125 — 적을 도는 동안은 목록을 빌릴 수 없어 모았다가 넣는다).
        let mut thrown: Vec<Shard> = Vec::new();
        // 2단계 전환이 터지며 밀어낼 쪽(0133).
        let mut burst_push: Option<Vec3> = None;
        let mut blocked = false;
        let mut pull_to: Option<Vec3> = None;
        let mut grabbed: Option<f32> = None;
        let mut pulls: Vec<(Vec3, usize)> = Vec::new();
        let mut caught = false;
        let mut spores: Vec<(Vec3, f32)> = Vec::new();
        let stand = self.tree.has(Cell::OneWhoStands)
            && self.player.parry.chain_left > 0.0
            && self.player.parry.chain_n >= cell::STAND_CHAIN;
        for (i, en) in self.enemies.iter_mut().enumerate() {
            // 뛰는 중(0100): 몸은 포물선을 따라가고 생각하지도 치지도 않는다. 쓰러지면 그 자리에서 내려앉는다.
            if en.hop.is_some() && !en.alive() {
                en.hop = None;
            }
            if let Some(mut h) = en.hop {
                h.t += dt;
                let d = vec3(h.to.x - h.from.x, 0.0, h.to.z - h.from.z);
                if d.length_squared() > 1e-6 {
                    en.facing = d.x.atan2_d(d.z);
                }
                en.pos = h.at(h.t / h.dur);
                en.hop = if h.t >= h.dur {
                    en.pos = h.to;
                    None
                } else {
                    Some(h)
                };
                continue;
            }
            let out = en.tick(p, dt);
            // 포자 버섯(0346): 예고가 끝난 틱 — 치지 않고 터진다(맞음도 패링도 없다). 몸은 사라지고 그 자리에 안개가 남는다.
            if en.bursts() && out.blow.is_some() {
                spores.push((en.pos, en.cloud_radius()));
                en.pop();
                continue;
            }
            // 이끼 덮인 문지기의 포자 뿜기(0382): 예고가 끝난 틱 — 치지 않고 제 둘레에 안개가 선다(몸은 남는다).
            let puff = en.puffs() && out.blow.is_some();
            if puff {
                spores.push((en.pos, en.cloud_radius()));
            }
            // 공격이 풀린 순간(0269): 맞았나와 상관없이 그 자리의 이펙트 — 예고 설정이 끄지 않는다.
            if let (Some((at, blow)), false) = (out.blow, puff) {
                ev.push(Event::EnemyStrike {
                    at,
                    dir: en.facing_dir(),
                    blow,
                    boss: en.boss,
                });
                // 뿌리 줄이 여럿이면(0270 D 내려 딛기 2단계) 양옆 줄도 제 쪽으로 — 줄마다 금이 뻗는다.
                if matches!(blow, crate::enemy::Blow::Line { .. }) {
                    for (yaw, len) in en.root_lines().into_iter().skip(1) {
                        ev.push(Event::EnemyStrike {
                            at,
                            dir: en.dir_at(yaw),
                            blow: crate::enemy::Blow::Line { len },
                            boss: en.boss,
                        });
                    }
                }
            }
            // 줄을 당긴 순간(0384 7절): 고리와 함께 싸움터의 줄 판이 뜬다(고리 하나에 판 하나).
            if out.blow.is_some()
                && en.atk == Atk::Toll
                && en.def().behavior == crate::species::Behavior::Ropeholder
            {
                pulls.push((en.anchor, en.ring_count() as usize));
            }
            // 돌진 길이(0076): 벽·기둥·턱·아레나 끝까지 — 예고 띠와 몸이 같은 길이.
            // 뿌리 기둥 줄(0133)도 같은 길이 칸 — 벽·기둥을 뚫고 솟지 않는다.
            if matches!(en.atk, Atk::Charge | Atk::Roots | Atk::Stomp)
                && matches!(en.state, EState::Tele { .. })
            {
                let max = if en.atk == Atk::Charge {
                    en.charge_reach()
                } else {
                    crate::tuning::ROOTS_LEN
                };
                let (at, r) = (en.pos, en.radius);
                let room_at =
                    |dir: Vec3| nav.charge_room(&self.obstacles, self.arena, at, dir, r, max);
                let room = room_at(en.facing_dir());
                en.set_charge_room(room, p);
                // 수액 찾는 사슴벌레(0390 7절): 길이 어느 기둥에서 끝나나.
                let ahead =
                    super::sap::pillar_ahead(&self.sap_pillars, at, en.facing_dir(), r, room);
                if let Some(j) = en.jaws.as_mut() {
                    j.ahead = ahead;
                }
                // 내려 딛기(0270 D)의 양옆 줄도 벽·기둥 앞까지.
                if en.atk == Atk::Stomp {
                    let a = crate::tuning::STOMP_FAN_DEG.to_radians();
                    let (left, right) = (room_at(en.dir_at(-a)), room_at(en.dir_at(a)));
                    en.set_fan_room(left, right);
                    // 마른 우물지기(0390 7절): 우물 둘레의 줄마다 — 물이 흐르는 쪽은 뺀다.
                    if en.draws_water() {
                        let rays = en
                            .ray_yaws()
                            .into_iter()
                            .map(|yaw| (yaw, room_at(en.dir_at(yaw))))
                            .collect();
                        en.set_rays(rays);
                    }
                }
            }
            // 바닥을 훑는 파동은 높이 떠 있으면 넘는다(0027) — 높은 단 위도 마찬가지(0043).
            let above = body - en.pos.y;
            // 울림 고리(0125)도 바닥을 훑는다 — 뛰면 넘는다.
            // 종이 떨어진 자리의 고리(0133)도 — 떨어지는 순간(원판)은 아니다.
            let floor_ring = matches!(en.atk, Atk::Wave | Atk::Toll)
                || (en.atk == Atk::Hurl && matches!(en.state, EState::Wave { .. }));
            let jumped = floor_ring && above > t[P::JumpClear];
            // 2단계 전환이 터진다(0133): 몸 둘레의 방랑자를 밀어낸다(피해 없음 — 튕김처럼 잠깐 못 움직인다).
            if out.burst {
                let away = vec3(p.x - en.pos.x, 0.0, p.z - en.pos.z);
                if away.length() - en.radius <= crate::tuning::RISE_PUSH_R {
                    burst_push = Some(away.normalize_or(-en.facing_dir()));
                }
            }
            // 종 조각(0125): 플레이어 쪽 가운데로 부채꼴(가슴 높이).
            if out.shards > 0 {
                let aim = vec3(p.x - en.pos.x, 0.0, p.z - en.pos.z).normalize_or(en.facing_dir());
                let n = out.shards as usize;
                let spread = en.shard_arc().to_radians();
                for k in 0..n {
                    let f = if n == 1 {
                        0.0
                    } else {
                        k as f32 / (n - 1) as f32 - 0.5
                    };
                    let dir = crate::det::turn_y(aim, f * spread);
                    thrown.push(Shard {
                        pos: en.pos + dir * (en.radius + 0.2) + Vec3::Y * 1.1,
                        dir,
                        went: 0.0,
                        reflected: false,
                        from: i,
                    });
                }
            }
            let reach = above.abs() <= HIT_DY;
            if out.hit && !puff && !jumped && reach {
                if parrying && en.parryable() && in_front(en.pos) {
                    parried.push(i);
                } else if parrying && !en.parryable() && in_front(en.pos) && stand {
                    // 맞서는 자(0107): 이어 패링이 쌓인 동안은 못 받는 공격도 막는다(튕기지는 못한다 — 드러남·휘청 없음).
                    blocked = true;
                } else if guarding && en.parryable() && in_front(en.pos) {
                    // 방패(0223): 받을 수 있는 공격을 앞에서 — 체력 대신 기력으로(`guards_land`). 못 받는 공격은 방패도 못 막는다.
                    guarded.push((en.pos, en.tier, en.blow()));
                } else {
                    hurt_player.get_or_insert(en.pos);
                    hurt_blow = hurt_blow.max(en.blow());
                    // 놓지 못한 실(0392 5절)의 가닥은 홱 당기지 않는다 — 뿌리 쪽으로 끈다(`hold_caught`, Stage 6의 끌림).
                    if out.pull && en.grip_knot() {
                        caught = true;
                    } else if out.pull {
                        pull_to = Some(en.pos);
                    }
                    if let Some(h) = en.grip() {
                        grabbed = Some(grabbed.map_or(h, |g| g.max(h)));
                    }
                }
            }
            if out.release {
                ev.push(Event::Release {
                    at: en.pos + Vec3::Y * en.height * 0.8,
                });
            }
            if out.roused {
                ev.push(Event::Rouse {
                    at: en.pos + Vec3::Y * en.height * 0.6,
                });
            }
            if out.unchained {
                ev.push(Event::Unchain {
                    at: en.pos + Vec3::Y * en.height * 0.6,
                });
            }
        }
        EnemyActs {
            hurt_player,
            hurt_blow,
            parried,
            thrown,
            burst_push,
            blocked,
            guarded,
            pull_to,
            spores,
            grabbed,
            pulls,
            caught,
        }
    }

    fn rise_push(&mut self, burst_push: Option<Vec3>) {
        // 버티는 동안(0158 G2 버팀)은 2단계 전환의 밀어냄에도 밀리지 않는다.
        if let (Some(away), false) = (burst_push, self.bracing()) {
            let pl = &mut self.player;
            pl.vel = away * crate::tuning::RISE_PUSH;
            pl.state = PState::Recoil { t: 0.0 };
            pl.pending = None;
        }
    }

    /// 종 조각(0125)이 난다: 방랑자에 닿으면 패링(되돌아감)·받아 둠(버팀 ㄴ)·맞음, 되돌아간 조각은 던진 적을 깎는다. 돌려주는 것은 이 단계에 들어설 때 `ev`에 있던 패링 수(되울림이 이번 틱의 패링을 세는 기준).
    #[allow(clippy::too_many_arguments)]
    fn tick_shards(
        &mut self,
        dt: f32,
        ev: &mut Vec<Event>,
        p: Vec3,
        body: f32,
        parrying: bool,
        in_front: impl Fn(Vec3) -> bool,
        hurt_player: &mut Option<Vec3>,
        hurt_blow: &mut i32,
        guarded: &mut Vec<(Vec3, u8, i32)>,
    ) -> usize {
        let guarding = self.guarding();
        let mut shard_hits: Vec<(usize, Vec3)> = Vec::new();
        // 되쏘기(0158 G2, 버팀 ㄴ): 버티는 동안 몸에 닿은 조각은 받아 두었다가 터뜨릴 때 던진 쪽으로 되쏜다.
        let catching = self.bracing() && self.player.skill.reflect && !self.player.invulnerable();
        let mut caught: Vec<usize> = Vec::new();
        // 이번 틱의 패링 수(0158 G2 되울림) — 이 단계가 낸 `Event::Parry`를 센다.
        let parries_before = ev
            .iter()
            .filter(|e| matches!(e, Event::Parry { .. }))
            .count();
        self.shards.retain_mut(|s| {
            let alive = self.enemies.get(s.from).is_some_and(|e| e.alive());
            if !alive {
                return false;
            }
            let speed = SHARD_SPEED
                * if s.reflected {
                    SHARD_REFLECT_SPEED
                } else {
                    1.0
                };
            s.pos += s.dir * speed * dt;
            s.went += speed * dt;
            if s.went > SHARD_RANGE {
                return false;
            }
            if s.reflected {
                let b = &self.enemies[s.from];
                let d = vec2(b.pos.x - s.pos.x, b.pos.z - s.pos.z).length();
                if d <= b.radius + SHARD_R {
                    shard_hits.push((s.from, s.pos));
                    return false;
                }
                return true;
            }
            let d = vec2(p.x - s.pos.x, p.z - s.pos.z).length();
            if d <= SHARD_R + PLAYER_RADIUS && (s.pos.y - body - 1.0).abs() <= HIT_DY + 0.6 {
                if parrying && in_front(s.pos - s.dir) {
                    let b = self.enemies[s.from].pos;
                    s.dir = vec3(b.x - s.pos.x, 0.0, b.z - s.pos.z).normalize_or(-s.dir);
                    s.reflected = true;
                    s.went = 0.0;
                    ev.push(Event::Parry { at: s.pos });
                    return true;
                }
                // 방패(0223): 앞에서 온 조각은 방패가 받는다(되돌리지는 못한다).
                if guarding && in_front(s.pos - s.dir) {
                    guarded.push((s.pos - s.dir, 1, HP_UNIT));
                    return false;
                }
                if catching {
                    caught.push(s.from);
                }
                hurt_player.get_or_insert(s.pos);
                // 종 조각은 문지기의 것 — 한 눈금(0289 1).
                *hurt_blow = (*hurt_blow).max(HP_UNIT);
                return false;
            }
            true
        });
        self.brace_caught.append(&mut caught);
        for (i, at) in shard_hits {
            let en = &mut self.enemies[i];
            // 전환 중인 보스 · 집 속에 숨은 집게(0349)에는 되돌아온 조각도 튕긴다.
            if en.rising() || en.hidden() {
                ev.push(Event::Deflect { at });
                continue;
            }
            en.hp -= SHARD_REFLECT_DAMAGE;
            en.struck();
            ev.push(Event::Hit { at });
            if en.hp <= 0 {
                en.state = EState::Dead;
                self.kills += 1;
                ev.push(Event::EnemyDown { at: en.pos });
            }
        }
        parries_before
    }

    #[allow(clippy::too_many_arguments)]
    fn tick_lingers(
        &mut self,
        t: &Tuning,
        dt: f32,
        ev: &mut Vec<Event>,
        p: Vec3,
        body: f32,
        hurt_player: &mut Option<Vec3>,
        hurt_blow: &mut i32,
    ) {
        // 남는 엘리트의 고리(0112): 다 차면 둘레를 친다 — 바닥을 훑는 것이라 높이 뛰면 넘는다(뿌리 파동과 같다), 패링은 못 한다.
        for l in &mut self.lingers {
            l.t += dt;
            if l.t >= ELITE_LINGER_DELAY {
                let flat = vec3(p.x - l.pos.x, 0.0, p.z - l.pos.z).length();
                let above = body - l.pos.y;
                if flat <= ELITE_LINGER_RADIUS + PLAYER_RADIUS
                    && above <= t[P::JumpClear]
                    && above >= -HIT_DY
                {
                    hurt_player.get_or_insert(l.pos);
                    // 남는 고리는 정예의 것 — 한 눈금(0289 1).
                    *hurt_blow = (*hurt_blow).max(HP_UNIT);
                }
                self.blasts.push(Blast {
                    pos: l.pos,
                    radius: ELITE_LINGER_RADIUS,
                    age: 0.0,
                    root: false,
                });
                ev.push(Event::Boom { at: l.pos });
            }
        }
        self.lingers.retain(|l| l.t < ELITE_LINGER_DELAY);
    }

    /// 잔불 웅덩이(0344 — 등잔 진 잔재가 쓰러진 자리): 다 번진 뒤 그 안에 선 것을 태운다 — 방랑자는 작은 한 대(체력을 깎는 한 자리
    /// `wanderer_takes_hit`로 — 구르기 · 맞은 뒤의 무적이 통한다, 뛰어 지나는 몸은 안 탄다), 적은 잔불 게이지(`afflict` — 화상은
    /// 그 타입의 일). 패링할 것이 아니다.
    fn tick_pools(
        &mut self,
        dt: f32,
        ev: &mut Vec<Event>,
        p: Vec3,
        body: f32,
        hurt_player: &mut Option<Vec3>,
        hurt_blow: &mut i32,
    ) {
        for pool in &mut self.pools {
            let was = pool.burning();
            pool.t += dt;
            if !was && pool.burning() {
                ev.push(Event::LampIgnite {
                    at: pool.pos,
                    radius: LAMP_POOL_RADIUS,
                });
            }
        }
        self.pools.retain(|pool| !pool.spent());
        for k in 0..self.pools.len() {
            let pool = self.pools[k];
            if !pool.burning() {
                continue;
            }
            let flat = vec3(p.x - pool.pos.x, 0.0, p.z - pool.pos.z).length();
            let above = body - pool.pos.y;
            if flat <= LAMP_POOL_RADIUS + PLAYER_RADIUS && (-HIT_DY..=POOL_LICK).contains(&above) {
                hurt_player.get_or_insert(pool.pos);
                *hurt_blow = (*hurt_blow).max(LAMP_POOL_BLOW);
            }
            for en in &mut self.enemies {
                if !en.active() || en.harmless() {
                    continue;
                }
                let d = vec3(en.pos.x - pool.pos.x, 0.0, en.pos.z - pool.pos.z).length();
                if d <= LAMP_POOL_RADIUS + en.radius && (en.pos.y - pool.pos.y).abs() <= HIT_DY {
                    super::afflict(en, (crate::status::Kind::Ember, LAMP_POOL_DOSE * dt), ev);
                }
            }
        }
    }

    /// 포자 안개(0346): 묵은 안개가 걷히고, 이번 틱에 터진 자리에 새 안개가 선다. 피해는 없다 — 락온만 가린다(`World::lock_sees`).
    fn tick_clouds(&mut self, dt: f32, spores: &[(Vec3, f32)], ev: &mut Vec<Event>) {
        for c in &mut self.clouds {
            c.t += dt;
        }
        self.clouds.retain(|c| !c.spent());
        for &(at, r) in spores {
            self.clouds.push(Cloud {
                pos: at,
                r,
                t: 0.0,
                haze: Haze::Spore,
            });
            ev.push(Event::SporeBurst { at, radius: r });
        }
    }

    /// 씨앗 굴리기(0351)의 공이 깨진 자리: 싹이 트고(`Enemy::sprout` — 렌더가 그린다, 남는다), 둘레(`SEED_GATHER_R`)의 이끼먹이가
    /// 그리로 모여든다 — 제자리(`home`)를 싹 둘레(`SEED_GATHER_RING`)로 옮긴다: 곧게 걸어 닿는 것만(벽 너머의 것은 그대로 둔다).
    /// 이끼먹이는 치지 않는다(0185) — 싸움터에 순한 것이 섞인다(넓은 타에 휩쓸린다).
    fn tick_seeds(&mut self) {
        use crate::tuning::{SEED_GATHER_R, SEED_GATHER_RING};
        let seeds: Vec<(usize, Vec3)> = self
            .enemies
            .iter_mut()
            .enumerate()
            .filter_map(|(i, en)| en.seeded.take().map(|at| (i, at)))
            .collect();
        if seeds.is_empty() {
            return;
        }
        let nav = self.nav.as_ref().expect("built above");
        for (i, at) in seeds {
            self.enemies[i].sprout = Some((at, self.time));
            let near: Vec<usize> = (0..self.enemies.len())
                .filter(|&k| {
                    let g = &self.enemies[k];
                    let to = vec3(at.x - g.pos.x, 0.0, at.z - g.pos.z);
                    let l = to.length();
                    g.harmless()
                        && g.alive()
                        && l <= SEED_GATHER_R
                        && (g.pos.y - at.y).abs() <= HIT_DY
                        && (l < 1e-3
                            || nav.charge_room(
                                &self.obstacles,
                                self.arena,
                                g.pos,
                                to / l,
                                g.radius,
                                l,
                            ) >= l - 0.5)
                })
                .collect();
            let n = near.len().max(1) as f32;
            for (slot, k) in near.into_iter().enumerate() {
                // 온 쪽에 가까운 자리부터가 아니라 차례대로 둘러선다(싹을 보고 선다).
                let a = std::f32::consts::TAU * slot as f32 / n;
                let (sn, cs) = a.sin_cos_d();
                let spot = at + vec3(sn, 0.0, cs) * SEED_GATHER_RING;
                let face = (-sn).atan2_d(-cs);
                self.enemies[k].home = Some((spot, face));
            }
        }
    }

    fn parry_charges(
        &self,
        t: &Tuning,
        p: Vec3,
        parrying: bool,
        in_front: impl Fn(Vec3) -> bool,
        parried: &mut Vec<usize>,
    ) {
        // 곧게 오는 돌진은 닿기 조금 앞(`parry.reach m`)에서부터 받는다(nail PARRY_REACH 0258).
        if parrying {
            for (i, en) in self.enemies.iter().enumerate() {
                if let EState::Charge { dir, .. } = en.state {
                    let to = vec3(p.x - en.pos.x, 0.0, p.z - en.pos.z);
                    let near = to.length() <= en.radius + PLAYER_RADIUS + t[P::ParryReach];
                    let coming = dir.dot(to.normalize_or_zero()) > 0.5;
                    // 공을 앞세운 돌진(0351 — 씨앗 굴리기)은 받지 못한다(`parryable`): 비킨다.
                    if !en.landed
                        && near
                        && coming
                        && en.parryable()
                        && in_front(en.pos)
                        && !parried.contains(&i)
                    {
                        parried.push(i);
                    }
                }
            }
        }
    }

    /// 광차 탄 것(0347): 달려오는 수레도 받아친다 — 돌진처럼 닿기 조금 앞(`parry.reach m`)에서부터, 앞에서 올 때만. 받아친 수레는
    /// 이번 길에 방랑자를 치지 않고, 탄 것이 튕긴 적으로 넘어간다(휘청 · 드러남 → `tick_carts`가 수레를 뒤집는다). 빈 수레는
    /// 받아칠 것이 없다(0208 그대로 — 비킨다).
    fn parry_carts(
        &mut self,
        t: &Tuning,
        p: Vec3,
        parrying: bool,
        in_front: impl Fn(Vec3) -> bool,
        parried: &mut Vec<usize>,
    ) {
        if !parrying {
            return;
        }
        for c in &mut self.carts {
            let Some(i) = c.rider else { continue };
            if !c.moving() || c.hit_player || parried.contains(&i) {
                continue;
            }
            let at = c.pos();
            let to = vec3(p.x - at.x, 0.0, p.z - at.z);
            let coming = c.heading().dot(to.normalize_or_zero()) > 0.5;
            if coming && c.touches(p, PLAYER_RADIUS + t[P::ParryReach]) && in_front(at) {
                c.hit_player = true;
                parried.push(i);
            }
        }
    }

    /// 튕긴 적마다 휘청·드러남·밀림(받아내기 0107), 방랑자는 곧바로 움직이고 이어 패링 창이 열린다(0081 → 0086), 세상은 한 박자 멈춘다.
    fn parries_land(&mut self, t: &Tuning, ev: &mut Vec<Event>, p: Vec3, parried: Vec<usize>) {
        if !parried.is_empty() {
            let catch = self.tree.picked_a(Cell::Catch);
            // 벼린 손(0214 맺음): 패링이 주는 자세 피해 ×2 — 받아내기의 몫에도.
            let edge = if self.tree.keyed(crate::progression::Key::Edge) {
                crate::progression::key::EDGE_POISE
            } else {
                1.0
            };
            for &i in &parried {
                let en = &mut self.enemies[i];
                // 받아친 뱀장어(0352)의 머리는 물가에 얹혀 길게 휘청인다 — 이 보스의 치는 때.
                // 받아친 줄 매달이(0384)는 줄이 끊겨 떨어진다 — 길게 휘청이고, 그 뒤로는 땅의 적.
                // 받아친 뿌리 손(0386)은 땅속으로 들어간다 — 그동안(`HAND_SUNK`) 맞지 않고, 휘청도 같은 길이(나오면 다시 처음부터).
                let dur = if en.cut_rope() {
                    ev.push(Event::RopeCut { at: en.pos });
                    crate::tuning::HANG_FALL
                } else if en.sink_in() {
                    ev.push(Event::HandSink { at: en.pos });
                    crate::tuning::HAND_SUNK
                } else if en.jaws.is_some() {
                    // 받아친 수액 찾는 사슴벌레(0390 7절)는 뒤집힌다 — 길게 휘청인다.
                    crate::tuning::BEETLE_FLIP
                } else if en.swims() {
                    crate::tuning::EEL_BEACHED
                } else if let Some(hold) = en.hold_knot() {
                    // 받아친 실 감긴 잔재(0388 6절)는 이때만 휘청인다 — 그동안 매듭은 제자리에 멈춘다(몸을 돌아 닿을 틈).
                    hold
                } else if en.grip_knot() {
                    // 받아친 놓지 못한 실(0392 5절)의 가닥은 늘어진다 — 그 마디가 한 칸 풀린다(아래 `hold_parried`).
                    crate::tuning::HOLD_SLACK
                } else if let Some(reel) = en.reel() {
                    // 받아친 다시 맺힌 매듭(0388 7절)은 보통 문지기보다 길게 휘청인다 — 그동안 더 깎인다.
                    reel
                } else if en.boss {
                    t[P::ParryBossStagger]
                } else {
                    t[P::ParryStagger]
                };
                let away = vec3(en.pos.x - p.x, 0.0, en.pos.z - p.z).normalize_or_zero();
                en.landed = true;
                en.state = EState::Stagger { t: 0.0, dur };
                en.exposed = dur;
                en.knock = away * PARRY_PUSH * KNOCK_DECAY * if en.boss { 0.3 } else { 1.0 };
                en.sway = away * 0.8;
                en.sway_t = 0.0;
                // 받아내기(0107): 패링이 적의 자세 막대를 채운다(문지기는 반).
                if catch {
                    let k = if en.boss { 0.5 } else { 1.0 };
                    let amount = poise_max(en, t) * cell::CATCH_POISE * k * edge;
                    add_poise(en, amount, None, t, ev);
                } else if edge > 1.0 {
                    let k = if en.boss { 0.5 } else { 1.0 };
                    let amount = poise_max(en, t) * cell::CATCH_POISE * k * (edge - 1.0);
                    add_poise(en, amount, None, t, ev);
                }
                ev.push(Event::Parry {
                    at: en.pos + Vec3::Y * en.height * 0.6,
                });
                self.hold_parried(i, ev);
            }
            // 숨 고르기(0214): 튕긴 적마다 기력. 되찾는 생기(0214): 패링 셋마다 체력 한 눈금.
            let n = parried.len() as u32;
            // 받아 넘기기(0215 — 받아내기 II): 한동안 덜 다친다. 디딘 받기(0215 다리): 다음 회피는 기력 없이.
            if self.tree.picked_b(Cell::Catch) {
                self.player.parry.deflect = cell::DEFLECT_SECS;
            }
            if self.tree.linked(Link::ParryStep) {
                self.player.beat.free_dodge = true;
            }
            if self.tree.has(Cell::SecondWind) {
                let pl = &mut self.player;
                pl.stamina = (pl.stamina + cell::SECOND_WIND * n as f32).min(t[P::StaminaMax]);
            }
            if self.tree.has(Cell::Mend) {
                let pl = &mut self.player;
                pl.parry.mends += n;
                let heal = (pl.parry.mends / cell::MEND_EVERY) as i32 * HP_UNIT;
                pl.parry.mends %= cell::MEND_EVERY;
                if heal > 0 && pl.hp < pl.max_hp {
                    pl.hp = (pl.hp + heal).min(pl.max_hp);
                    ev.push(Event::Mend {
                        at: pl.pos + Vec3::Y * 1.0,
                    });
                }
            }
            // 모은 맞받기(0107): 모으기 패링(떼는 순간의 창)으로 튕겼으면 그 강타 스윙을 기억한다 — 맞으면 자세가 깨진다.
            if let (PState::Heavy { swing, .. }, true) =
                (self.player.state, self.player.parry.release_guard > 0.0)
            {
                self.player.parry.gathered_swing = swing;
            }
            // 튕기면 곧바로 움직일 수 있다(반격하라고) — 세상은 한 박자 멈춘다(명중보다 크게, KB).
            // 이어 패링(0081)으로 튕겼으면 그 사이 시작한 동작(회피 등)은 그대로 둔다.
            if matches!(self.player.state, PState::Parry { .. }) {
                self.player.state = PState::Idle;
            }
            // 이어 패링(0081 → 0086): 처음 튕기면 창 `PARRY_CHAIN`, 이어지는 동안 더 튕길 때마다 남은 창에 반씩 줄어드는 몫을 더하고
            // 받는 반원이 넓어진다. 한 틱에 여럿을 튕기면 하나씩 센다(둘러싸였을 때 가장 빨리 넓어진다).
            let pl = &mut self.player;
            for _ in 0..parried.len() {
                (pl.parry.chain_left, pl.parry.chain_n) =
                    parry_chain_add(pl.parry.chain_left, pl.parry.chain_n);
            }
            pl.parry.since = 0.0;
            // 튕기면 기력이 찬다(0088): 0까지 쓰고 튕겨도 반격을 바로 낼 수 있게. 한 틱에 여럿을 튕겨도 한 번.
            pl.stamina = (pl.stamina + t[P::ParryStaminaGain]).min(t[P::StaminaMax]);
            self.hitstop = self.hitstop.max(t[P::Hitstop] * PARRY_HITSTOP);
            // 같은 틱이라도 뒤·옆에서 맞은 것·받을 수 없는 파동은 그대로 맞는다(패링은 앞쪽 반원만).
        }
    }

    /// 방패가 받은 타들(0223): 타마다 기력 `BLOCK_STAMINA`(높은 등급은 두 배 · 방패의 몫)로 받고 조금 밀린다. 기력이 바닥나는 타에
    /// 막기가 깨진다 — 그 타의 피해는 없지만 `BLOCK_BREAK_STUN` 동안 휘청이고, 같은 틱의 남은 타는 그대로 맞는다.
    /// 깨짐은 맞음과 같은 뒤처리를 한다(0297): 경직 이음 창이 서서(깨진 동안 · 그 뒤 `STUN_CHAIN_GRACE`의 다음 타는 반 경직 — 새 온
    /// 경직이 아니다) 부른 쪽이 짧은 무적을 준다. 경직의 길이(`BLOCK_BREAK_STUN`)는 그대로.
    /// 돌려주는 것 = 방패를 지난 뒤의 (맞은 자리, 한 대, 깨졌나).
    fn guards_land(
        &mut self,
        t: &Tuning,
        ev: &mut Vec<Event>,
        guarded: Vec<(Vec3, u8, i32)>,
        mut hurt_player: Option<Vec3>,
        mut hurt_blow: i32,
    ) -> (Option<Vec3>, i32, bool) {
        let mut broke = false;
        use crate::tuning::{
            BLOCK_BREAK_STUN, BLOCK_HITSTOP, BLOCK_PUSH, BLOCK_STAMINA, TIER_HEAVY_HITS,
        };
        for (from, tier, blow) in guarded {
            if !self.guarding() {
                hurt_player.get_or_insert(from);
                hurt_blow = hurt_blow.max(blow);
                continue;
            }
            let weight = self.player.shield.map_or(1.0, |s| s.def().cost);
            let cost = BLOCK_STAMINA * weight * if tier >= TIER_HEAVY_HITS { 2.0 } else { 1.0 };
            let pl = &mut self.player;
            let away = vec3(pl.pos.x - from.x, 0.0, pl.pos.z - from.z).normalize_or_zero();
            let at = pl.pos + Vec3::Y * 1.0 - away * 0.5;
            pl.stamina = (pl.stamina - cost).max(0.0);
            pl.stamina_idle = 0.0;
            if pl.stamina > 0.0 {
                pl.vel = away * t[P::HitKnock] * BLOCK_PUSH * KNOCK_DECAY;
                self.hitstop = self.hitstop.max(t[P::Hitstop] * BLOCK_HITSTOP);
                pl.parry.guarded = 0.0;
                ev.push(Event::Guard { at });
            } else {
                pl.state = PState::Hurt {
                    t: 0.0,
                    dur: BLOCK_BREAK_STUN,
                };
                pl.hurt.stun_chain =
                    stun_chain_next(pl.hurt.stun_window, pl.hurt.stun_chain, t[P::HitStun]).0;
                pl.hurt.stun_window = BLOCK_BREAK_STUN + STUN_CHAIN_GRACE;
                broke = true;
                pl.pending = None;
                pl.vel = away * t[P::HitKnock] * KNOCK_DECAY;
                self.hitstop = self.hitstop.max(t[P::Hitstop] * PARRY_HITSTOP);
                ev.push(Event::GuardBreak { at });
            }
        }
        (hurt_player, hurt_blow, broke)
    }

    /// 비운 자리(0405 — 깊은 패시브): 회피 중에 든 타는 흘러가고, 그때 서 있던 자리가 조금 뒤 터진다. 회피 하나에 한 번(여럿이 한꺼번에
    /// 쳐도). 회피의 무적은 그대로다 — 판정을 넓히지 않는다.
    fn vacate(&mut self) {
        if !matches!(self.player.state, PState::Dodge { .. })
            || self.player.hurt.vacated
            || !self.tree.has(Cell::VacantStep)
        {
            return;
        }
        self.player.hurt.vacated = true;
        self.skill_bursts.push(skill_tick::Burst {
            at: self.player.pos,
            left: cell::VACANT_DELAY,
            radius: cell::VACANT_RADIUS,
            damage: self.stats.light_dmg + cell::VACANT_DAMAGE,
            dose: crate::status::NO_DOSE,
            kind: skill_tick::BurstKind::Vacant,
        });
    }

    /// 방랑자가 맞는다 — **체력을 깎는 한 자리**(0143). 적이 주는 피해는 모두 `hurt_player`(친 자리)로 모여 여기로 온다: 맞음 피드백 다섯 겹(멈춤·붉은 테·체력 칸·흰 몸·밀림)이 여기서 난다. 새 피해 경로도 이 길을 탄다.
    pub(super) fn wanderer_takes_hit(
        &mut self,
        t: &Tuning,
        ev: &mut Vec<Event>,
        hurt_player: Option<Vec3>,
        blow: i32,
    ) {
        if hurt_player.is_some() {
            self.vacate();
        }
        if let (Some(from), false) = (hurt_player, self.player.invulnerable() || self.unhurt) {
            // 한 대(0289 1 — 친 적의 `Enemy::blow`: 잡몹 `MOB_BLOW` · 정예 · 보스 한 눈금, 높은 등급은 두 배). 친 적을 모르는
            // 길(0 — 수레)은 한 눈금.
            let blow = if blow > 0 { blow } else { HP_UNIT };
            // 버팀(0158 G2): 버티는 동안은 타마다 덜 다치고(0 아래로는 안 내려간다) 밀리지도 끊기지도 않는다 — 받아낸 타를 센다.
            let braced = self.bracing();
            // 디딘 발(0214): 스킬의 시동 동안 맞아도 끊기지 않는다 — 피해는 받는다.
            // 칼바람(0274 ④): 휘도는 동안과 그 뒤 잠깐(`SkillState::steady`)도 — 피해는 받는다.
            let planted = (self.tree.has(Cell::Planted)
                && match self.player.state {
                    PState::Skill { id, t: e, .. } => e < self.skill_eff(id).skill.startup,
                    _ => false,
                })
                || self.player.skill.steady > 0.0;
            // 대검을 휘두르는 동안(0274 ④ — 종류 표의 `Quirks::steady_swing`): 맞아도 덜 휘청이고 덜 밀린다(덧옷 `flinch`와 같은 손잡이 — 받는 피해는 그대로).
            let (flinch, knocked) = match self.steady_swing() {
                #[cfg(test)]
                Some(_) if self.flinch_probe.is_some() => {
                    let k = self.flinch_probe.unwrap_or(1.0);
                    (k, k)
                }
                Some(fk) => fk,
                None => (1.0, 1.0),
            };
            // 뿌리내린 몸(0214 맺음): 서 있으면 덜 다치고 밀리지 않는다.
            let rooted = self.tree.keyed(crate::progression::Key::Rooted)
                && self.player.hurt.still >= crate::progression::key::ROOTED_STILL;
            let taken = if braced {
                (blow + self.stats.taken - self.player.skill.brace).max(0)
            } else {
                blow + self.stats.taken
            };
            let taken = if rooted {
                (taken as f32 * crate::progression::key::ROOTED_TAKEN).round() as i32
            } else {
                taken
            };
            let taken = if self.player.parry.deflect > 0.0 {
                (taken as f32 * cell::DEFLECT_TAKEN).round() as i32
            } else {
                taken
            };
            // 흐름(0286 몽크)은 피해를 받은 타에 끊긴다(다 받아낸 버팀의 타는 아니다).
            if taken > 0 {
                self.flow_break();
            }
            let pl = &mut self.player;
            pl.hp -= taken;
            // 나가기 전에 맞았으면 받아 둔 패링은 버린다(0110) — 맞은 뒤 뒤늦게 나가 헛침 굳음이 생기지 않게.
            if pl.pending == Some(Next::Parry) {
                pl.pending = None;
            }
            // 맞은 뒤 무적은 짧게(예전 0.6초 — 그 동안 다시 맞을 수 없어 경직 줄이기가 쓸 데가 없었다).
            pl.hurt.left = t[P::HitIframes];
            if braced {
                pl.skill.brace_soaked = (pl.skill.brace_soaked + 1).min(pl.skill.brace_most);
                ev.push(Event::Soak {
                    at: pl.pos + Vec3::Y * (pl.air + 1.0),
                    n: pl.skill.brace_soaked,
                });
            }
            // 다 받아낸 타(피해 0)는 맞음 피드백(붉은 테·흰 몸·멈춤)을 내지 않는다 — 받아냈다는 불똥만.
            let felt = taken > 0 || !braced;
            if felt {
                pl.hurt.since = 0.0;
                pl.hurt.blow = taken;
            }
            if !braced {
                // 경직 이음(0018 → 0099, 사장 "다구리 맞더라도 틈이 생겨서 도망갈 수 있게" — 이어 패링의 반대): 경직과 그 뒤
                // `STUN_CHAIN_GRACE` 동안 또 맞으면 경직이 그전의 반 — 맞을수록 짧아져 떼 속에서도 빠져나갈 틈이 생긴다.
                (pl.hurt.stun_chain, pl.hurt.stun_window) =
                    stun_chain_next(pl.hurt.stun_window, pl.hurt.stun_chain, t[P::HitStun]);
                let dur = t[P::HitStun] * 0.5f32.powi(pl.hurt.stun_chain) * flinch;
                if planted {
                    // 스킬은 그대로 나간다.
                } else if dur > 0.0 {
                    pl.state = PState::Hurt { t: 0.0, dur };
                } else if matches!(pl.state, PState::Drink { .. }) {
                    // 맞으면 마시기는 끊긴다(삼키기 전이면 등잔 그대로, 0031).
                    pl.state = PState::Idle;
                }
                if !planted && !rooted {
                    let away = vec3(pl.pos.x - from.x, 0.0, pl.pos.z - from.z).normalize_or_zero();
                    pl.vel = away * t[P::HitKnock] * KNOCK_DECAY * knocked;
                }
            }
            if felt {
                // 맞은 순간 세계가 멈춘다(0143): 때릴 때보다 길게, 센 타격은 더 길게. 이어 맞으면 경직처럼 반씩(떼 속에서 화면이 얼어붙지 않게).
                let heavy = if taken >= crate::tuning::HURT_HEAVY_BLOW {
                    crate::tuning::HURT_HEAVY
                } else {
                    1.0
                };
                let stop = t[P::Hitstop]
                    * crate::tuning::HURT_HITSTOP
                    * heavy
                    * 0.5f32.powi(pl.hurt.stun_chain);
                self.hitstop = self.hitstop.max(stop);
                ev.push(Event::PlayerHurt);
            }
        }
    }
}
