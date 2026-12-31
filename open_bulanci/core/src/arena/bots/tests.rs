use super::super::combat::{SMOKE_TICKS, SNIPER_RANGE};
use super::super::{map::MAP_COUNT, Arena, Event, Settings, Smoke};
use super::*;

impl Style {
    fn at(frame: &Frame, actor: &Actor) -> Self {
        Rc::new(Program::load().unwrap())
            .spawn(frame, actor, &Character::default())
            .unwrap()
            .style
    }
}

impl Mind {
    fn decide(&mut self, frame: &Frame, actor: &Actor) -> Command {
        if self.agent.is_none() {
            self.agent = Some(
                Rc::new(Program::load().unwrap())
                    .spawn(frame, actor, &Character::default())
                    .unwrap(),
            );
        }
        self.command(frame, actor).unwrap()
    }
}

pub(super) fn patrolled_lane() -> Frame {
    use crate::arena::interactions::patrol::{Action, Patrol};
    let mut frame = encounter();
    frame.players.truncate(1);
    frame.map = crate::arena::map_id("retail_exitus").unwrap();
    frame.mode = Mode::Lives;
    frame.tick = HZ;
    let mut patrol = Patrol::preview(Point::new(768, 672, 0), crate::RIGHT);
    patrol.action = Action::Aim;
    patrol.start = frame.tick;
    frame.players[0].spawn(patrol.pos + Point::new(180, 0, 0), 0);
    frame.players[0].aim = patrol.center();
    frame.interactions.patrols.push(patrol);
    frame
}

pub(super) fn encounter() -> Frame {
    let mut frame = Frame {
        phase: Phase::Live,
        ..Frame::default()
    };
    for (id, x) in [80, 370].into_iter().enumerate() {
        let mut player = Actor {
            id: id as u8,
            team: id as u8,
            bot: id == 0,
            connected: true,
            ..Actor::default()
        };
        player.spawn(Point::new(x, 48, 0), 0);
        frame.players.push(player);
    }
    frame
}

#[test]
fn bots_take_time_to_react_and_forget_occluded_targets() {
    let mut frame = encounter();
    let mut mind = Mind::default();
    let actor = &frame.players[0];
    for tick in 0..15 {
        frame.tick = tick;
        assert!(!mind.decide(&frame, actor).fire);
    }
    let mut fired = false;
    for tick in 15..HZ * 3 {
        frame.tick = tick;
        fired |= mind.decide(&frame, actor).fire;
    }
    assert!(fired);
    frame.smokes.push(Smoke {
        pos: Point::new(200, 48, 1),
        expires: frame.tick + SMOKE_TICKS,
    });
    frame.tick += 1;
    assert!(!mind.decide(&frame, actor).fire);
    assert!(mind.target.is_none());
    frame.smokes.clear();
    frame.players[0].flash_until = frame.tick + 2 * HZ;
    for _ in 0..HZ {
        frame.tick += 1;
        assert!(!mind.decide(&frame, &frame.players[0]).fire);
        assert!(mind.target.is_none());
    }
}

#[test]
fn allied_shots_and_hidden_opponents_do_not_cue_a_target() {
    let mut baseline = encounter();
    baseline.players[1].team = 0;
    let mut changed = baseline.clone();
    let mut hidden = baseline.players[1].clone();
    hidden.id = 2;
    hidden.pos.x = 179;
    hidden.team = 1;
    hidden.visible = false;
    changed.players.push(hidden);
    changed.events.push(Event::Shot {
        player: 1,
        weapon: Weapon::Sniper,
        from: aim_at(&baseline.players[1]),
        to: aim_at(&changed.players[2]),
    });
    let (mut a, mut b) = (Mind::default(), Mind::default());
    for tick in 0..3 * HZ {
        baseline.tick = tick;
        changed.tick = tick;
        changed.players[2].pos.y += 1;
        let control = a.decide(&baseline, &baseline.players[0]);
        let observed = b.decide(&changed, &changed.players[0]);
        assert_eq!(control, observed);
        assert!(!observed.fire);
        assert!(b.target.is_none());
    }
}

#[test]
fn precision_requires_a_settled_rifle_and_deliberate_aim() {
    let mut frame = encounter();
    frame.players[0].weapon = Weapon::Sniper;
    frame.players[1].pos = Point::new(1970, 48, 0);
    let enemy = aim_at(&frame.players[1]);
    let map = frame.map();
    assert!(map.clear(aim_at(&frame.players[0]), enemy));
    assert!(
        frame.players[0].pos.distance_squared(frame.players[1].pos)
            < i64::from(SNIPER_RANGE).pow(2)
    );
    let mut mind = Mind::default();
    for tick in 0..5 * HZ {
        frame.tick = tick;
        frame.players[0].velocity.x = SUBPIXEL;
        assert!(!mind.decide(&frame, &frame.players[0]).fire);
    }
    frame.players[0].velocity = Point::default();
    let mut shots = 0;
    let mut varied = false;
    for _ in 0..10 * HZ {
        frame.tick += 1;
        let cmd = mind.decide(&frame, &frame.players[0]);
        if cmd.fire {
            assert!(frame.tick > 5 * HZ + HZ / 2);
            assert_eq!(frame.players[0].weapon, Weapon::Sniper);
            varied |= cmd.aim != enemy;
            shots += 1;
        }
    }
    assert!(shots >= 2 && varied);
}

#[test]
fn marksman_moves_off_a_teammates_shoulder_and_fires_from_a_clear_angle() {
    use crate::arena::combat::Combat;
    let mut frame = encounter();
    let mut ally = frame.players[0].clone();
    ally.id = 2;
    ally.bot = false;
    ally.pos.x += 70;
    frame.players.push(ally);
    let player = &mut frame.players[0];
    player.weapon = Weapon::Sniper;
    player.ammo.fill(0);
    player.ammo[Weapon::Sniper as usize] = 5;
    let start = player.pos;
    let mut squad = Squad::new(Program::load().unwrap(), 500);
    squad.configure(&frame, 0, "sharpshooter", 500).unwrap();
    let mut commands = [Command::default(); 3];
    let mut combat = Combat::default();
    let mut stepped = false;
    for _ in 0..5 * HZ {
        squad.command(&frame, &mut commands);
        let acquired = squad.minds[0].target.is_some_and(|t| t.ready <= frame.tick);
        if commands[0].fire {
            assert!(stepped);
            let player = &frame.players[0];
            assert!((player.pos.y - start.y).abs() >= RADIUS);
            assert!(!shooting::ally_at_risk(
                &frame,
                player,
                commands[0].aim,
                Weapon::Sniper
            ));
            assert!(commands[0].scoped);
            assert_eq!(player.velocity, Point::default());
            return;
        }
        frame.tick += 1;
        if acquired || stepped {
            stepped |= commands[0].walk && commands[0].my != 0;
            combat.step(&mut frame, &commands);
        }
    }
    panic!("marksman never cleared the firing lane");
}

#[test]
fn bot_and_human_handoffs_reset_target_and_preserve_local_command() {
    let mut frame = encounter();
    let mut team = Squad::default();
    let mut commands = [Command::default(); 2];
    let manual = Command {
        mx: -1,
        fire: true,
        ..Command::default()
    };
    commands[1] = manual;
    for _ in 0..HZ {
        team.command(&frame, &mut commands);
        assert_eq!(commands[1], manual);
        frame.tick += 1;
    }
    assert!(team.minds[0].target.is_some());
    frame.players[0].bot = false;
    commands[0] = manual;
    team.command(&frame, &mut commands);
    assert_eq!(commands[0], manual);
    assert!(team.minds[0].target.is_none());
    frame.players[0].bot = true;
    frame.players[1].team = 0;
    team.command(&frame, &mut commands);
    assert!(!commands[0].fire);
    assert!(team.minds[0].last_known.is_none());
}

fn advance(arena: &mut Arena, bots: &mut Squad, commands: &mut [Command]) {
    bots.command(&arena.frame, commands);
    assert!(commands.iter().all(|c| c.valid()));
    arena.step(commands);
}

#[test]
fn royale_bots_open_by_scavenging_and_repositioning() {
    for seed in [1, 11, 101] {
        let mut game = Arena::new(Settings {
            seed,
            ..Settings::new(Mode::BattleRoyale)
        })
        .unwrap();
        let mut commands = vec![Command::default(); game.frame.players.len()];
        let mut squad = Squad::default();
        for _ in 0..HZ * 8 {
            advance(&mut game, &mut squad, &mut commands);
        }
        let live = game.frame.players.iter().filter(|p| p.alive()).count();
        let equipped = game
            .frame
            .players
            .iter()
            .filter(|p| p.ammo[1..].iter().any(|&a| a > 0))
            .count();
        assert!(
            live > game.frame.players.len() * 2 / 3,
            "seed {seed}: {live} survivors"
        );
        assert!(
            equipped > game.frame.players.len() / 4,
            "seed {seed}: {equipped} equipped"
        );
    }
}

#[test]
fn a_rifle_round_has_a_finite_and_predictable_reach() {
    use super::super::combat::Combat;
    let mut frame = encounter();
    frame.map = Mode::BattleRoyale.default_map();
    let from = frame.players[0].pos;
    let target = from + Point::new(SNIPER_RANGE + RADIUS + 1, 0, 0);
    frame.players[1].pos = target;
    let aim = aim_at(&frame.players[1]);
    assert!(frame.map().clear(aim_at(&frame.players[0]), aim));
    let fire = Command {
        weapon: Some(Weapon::Sniper),
        scoped: true,
        aim,
        fire: true,
        ..Command::default()
    };
    let mut beyond = frame.clone();
    Combat::default().step(&mut beyond, &[fire]);
    assert!(beyond.players[1].alive());
    frame.players[1].pos.x -= 1;
    Combat::default().step(&mut frame, &[fire]);
    assert!(!frame.players[1].alive());
}

#[test]
#[ignore = "plays and replays 32-player and full-lobby flag attacks"]
fn crowded_grove_attacks_convert_before_the_match_times_out() -> anyhow::Result<()> {
    use crate::arena::{map_id, rules::EndReason, tape::Tape, Match, MAX_PLAYERS};
    for seats in [32, MAX_PLAYERS as u8] {
        let settings = Settings {
            map: map_id("grove")?,
            seed: 5,
            seats,
            limit: 1,
            ..Settings::new(Mode::Ctf)
        };
        let mut game = Match::new(settings, true)?;
        for _ in 0..game.frame().phase_end {
            if game.step()?.phase == Phase::Finished {
                break;
            }
        }
        let frame = game.frame();
        assert_eq!(
            frame.objectives.reason,
            Some(EndReason::Captures),
            "{seats} seats, score {:?} after {} ticks",
            frame.scores,
            frame.tick
        );
        let tape = game.finish()?.unwrap().encode()?;
        assert_eq!(Tape::decode(&tape)?.verify()?, *game.frame());
    }
    Ok(())
}

#[test]
#[ignore = "runs complete matches over multiple seeds and maps"]
fn complete_matches_contest_objectives_and_finish() {
    use super::super::rules::ObjectiveEvent;
    for (mode, limit, seconds) in [
        (Mode::Ctf, 1, 600),
        (Mode::Tdm, 12, 360),
        (Mode::Competitive, 3, 750),
        (Mode::Lives, 2, 460),
        (Mode::BattleRoyale, 600, 601),
    ] {
        for (seed, map) in [(1, 0), (2, 2), (5, 0), (4, 1)]
            .into_iter()
            .chain((3..MAP_COUNT).map(|id| (u64::from(id), id)))
        {
            let map = if mode == Mode::BattleRoyale {
                mode.default_map()
            } else {
                map
            };
            let mut game = Arena::new(Settings {
                seed,
                map,
                limit,
                ..Settings::new(mode)
            })
            .unwrap();
            let mut players = vec![Command::default(); game.frame.players.len()];
            let mut squad = Squad::default();
            let mut fought = false;
            let mut objective = false;
            for _ in 0..HZ * seconds {
                advance(&mut game, &mut squad, &mut players);
                for e in &game.frame.events {
                    fought |= matches!(e, Event::Hit { .. });
                    objective |= matches!(
                        e,
                        Event::Objective(
                            ObjectiveEvent::Captured { .. }
                                | ObjectiveEvent::SupplyTaken { .. }
                                | ObjectiveEvent::Planted { .. }
                        )
                    );
                }
                if game.frame.phase == Phase::Finished {
                    break;
                }
            }
            assert!(fought, "no contact in {mode:?} on map {map} seed {seed}");
            assert_eq!(
                game.frame.phase,
                Phase::Finished,
                "{mode:?} on map {map} seed {seed}"
            );
            if mode == Mode::BattleRoyale {
                assert!(
                    game.frame.tick > HZ * 120,
                    "squad eliminated in {} ticks",
                    game.frame.tick
                );
            }
            if matches!(mode, Mode::BattleRoyale | Mode::Ctf) {
                assert!(objective);
            }
        }
    }
}

#[test]
fn flag_carrier_commits_to_the_return_route_while_crossing_back_around_a_ramp() {
    use crate::arena::{combat, map_id};
    let mut frame = encounter();
    frame.players.truncate(1);
    frame.seed = 4;
    frame.tick = 780;
    frame.bot_skill = 300;
    frame.map = map_id("retail_eight_bit").unwrap();
    frame.mode = Mode::Ctf;
    let home = frame.map().flags[0];
    frame.players[0].pos = Point::new(599, 1156, 0);
    frame.players[0].dash_ready = frame.tick + HZ;
    frame.objectives.flags[0].pos = home;
    frame.objectives.flags[1].carrier = Some(0);
    let mut commands = [Command::default(); 1];
    let mut combat = combat::Combat::default();
    let mut squad = Squad::default();
    for _ in 0..12 * HZ {
        let pos = frame.players[0].pos;
        frame.objectives.flags[1].pos = pos;
        squad.command(&frame, &mut commands);

        if pos.distance_squared(home) <= 20 * 20 {
            return;
        }
        frame.tick += 1;
        combat.step(&mut frame, &commands);
    }
    panic!("carrier stalled at {:?}", frame.players[0].pos);
}

#[test]
fn tight_turns_use_the_clearance_remaining_on_the_short_axis() {
    let mut frame = encounter();
    frame.players.truncate(1);
    frame.map = Mode::BattleRoyale.default_map();
    let mut actor = frame.players[0].clone();
    let corner = Point::new(6327, 3955, 0);
    actor.pos = corner;
    actor.weapon = Weapon::Sniper;
    let exit = Point::new(6320, 4080, 0);
    assert!(frame.map().fits(actor.pos));
    assert!(frame.map().fits(exit));
    let mut navigator = Mind::default();
    for _ in 0..2 * HZ {
        let mut cmd = Command::default();
        navigator.navigate(&frame, &actor, exit, &mut cmd);
        frame.tick += 1;
        super::super::combat::Combat::predict(&frame, &mut actor, cmd);
        if frame.tick == ROUTE_INTERVAL {
            assert!(
                actor.pos.y >= corner.y + 2 * RADIUS,
                "stalled at {:?}",
                actor.pos
            );
        }
        if at(actor.pos, exit, WAYPOINT) {
            return;
        }
    }
    panic!("caught at {:?} before {:?}", actor.pos, exit);
}

#[test]
fn teams_keep_searching_when_a_human_holds_the_charge_at_spawn() {
    for map in (0..MAP_COUNT).filter(|&map| map != Mode::BattleRoyale.default_map()) {
        let mut game = Arena::new(Settings {
            map,
            seed: 1,
            ..Settings::new(Mode::Competitive)
        })
        .unwrap();
        let mut squad = Squad::default();
        let mut commands = vec![Command::default(); game.frame.players.len()];
        assert_eq!(game.frame.objectives.bomb.carrier, Some(0));
        game.frame.players[0].bot = false;
        let home = game.frame.players[0].pos;
        let mut knocked_back = false;
        let mut checked = game.frame.players.clone();
        let mut recent = 0;
        for _ in 0..HZ * 90 {
            advance(&mut game, &mut squad, &mut commands);
            let f = &game.frame;
            if f.phase == Phase::Warmup {
                continue;
            }
            if f.phase != Phase::Live || !f.players[0].alive() {
                break;
            }
            assert_eq!(commands[0], Command::default());
            knocked_back |= f.players[0].velocity != Point::default()
                && f.events
                    .iter()
                    .any(|e| matches!(e, Event::Hit { victim: 0, .. }));
            if !knocked_back {
                assert_eq!(f.players[0].pos, home);
            }
            assert_eq!(f.objectives.bomb.carrier, Some(0));
            if f.players
                .iter()
                .zip(&checked)
                .any(|(a, b)| a.bot && a.alive() && !within(a.pos, b.pos, 100))
            {
                checked.clone_from(&f.players);
                recent = f.tick;
            }
            assert!(
                f.tick - recent < HZ * 12,
                "teams stalled on map {map} after {recent}"
            );
        }
    }
}

#[test]
fn defenders_search_public_positions_without_tracking_a_hidden_charge() {
    let arena = Arena::new(Settings::new(Mode::Competitive)).unwrap();
    let mut frame = arena.frame;
    frame.phase = Phase::Live;
    frame.players[0].visible = false;
    let mut other = frame.clone();
    other.players[0].pos = other.map().sites[0];
    other.objectives.bomb.pos = other.players[0].pos;
    other.objectives.bomb.user = Some(0);
    other.objectives.bomb.progress = 21;
    let mut a = Mind::default();
    let mut b = Mind::default();
    for tick in 1..HZ * 30 {
        frame.tick = tick;
        other.tick = tick;
        assert_eq!(
            a.decide(&frame, &frame.players[1]),
            b.decide(&other, &other.players[1])
        );
    }
}

#[test]
fn a_second_defender_covers_the_defuser_and_takes_over_when_interrupted() {
    let arena = Arena::new(Settings::new(Mode::Competitive)).unwrap();
    let mut frame = arena.frame;
    frame.phase = Phase::Live;
    frame.tick = 500;
    let site = frame.map().sites[0];
    frame.players[1].pos = site;
    frame.players[3].pos = site + Point::new(RADIUS * 2, 0, 0);
    frame.objectives.bomb.site = Some(0);
    frame.objectives.bomb.pos = site;
    frame.objectives.bomb.carrier = None;
    frame.objectives.bomb.user = Some(1);
    let mut backup = Mind::default();
    assert!(should_use(&frame, &frame.players[1]));
    let guard = backup.decide(&frame, &frame.players[3]);
    assert!(!guard.interact && (guard.mx != 0 || guard.my != 0));
    frame.objectives.bomb.user = None;
    assert!(backup.decide(&frame, &frame.players[3]).interact);
}

#[test]
fn teammates_yield_the_narrow_market_passage_to_each_other() {
    use super::super::combat::Combat;
    let mut frame = encounter();
    frame.map = 2;
    frame.mode = Mode::Competitive;
    frame.players[0].pos = Point::new(1421, 1025, 0);
    frame.players[1].pos = Point::new(1426, 1051, 0);
    frame.players[1].team = 0;
    frame.players[1].bot = true;
    let goals = [Point::new(1424, 1140, 0), Point::new(1424, 900, 0)];
    let mut movers = [Mind::default(), Mind::default()];
    let mut combat = Combat::default();
    for _ in 0..4 * HZ {
        let mut commands = [Command::default(); 2];
        for i in 0..2 {
            let actor = &frame.players[i];
            if !at(actor.pos, goals[i], WAYPOINT) {
                movers[i].navigate(&frame, actor, goals[i], &mut commands[i]);
            }
        }
        frame.tick += 1;
        combat.step(&mut frame, &commands);
    }
    for (actor, goal) in frame.players.iter().zip(goals) {
        assert!(
            at(actor.pos, goal, RADIUS),
            "{} stuck near {:?}",
            actor.id,
            actor.pos
        );
    }
}

#[test]
fn bots_wait_for_a_clear_throw_and_reject_blocked_trajectories() {
    fn toss(mut frame: Frame) -> Option<Command> {
        frame.mode = Mode::Competitive;
        frame.objectives.bomb.attackers = 1;
        frame.objectives.bomb.carrier = Some(1);
        let style = Style {
            seed: 1,
            aggression: 85,
            skill: 90,
            hearing: 100,
            utility: 100,
            ..Style::default()
        };
        let mut mind = Mind {
            last_known: Some((frame.players[1].pos, 0)),
            ..Mind::default()
        };
        for t in 0..HZ / 2 {
            frame.tick = t;
            if let Some(cmd) = mind.throw_grenade(&frame, &frame.players[0], None, style) {
                if cmd.fire {
                    assert!(t >= HZ / 6);
                    return Some(cmd);
                }
            }
        }
        None
    }
    let frame = encounter();
    let cmd = toss(frame.clone()).expect("unobstructed throw");
    assert_eq!(cmd.weapon, Some(Weapon::Flash));
    let eye = aim_at(&frame.players[0]);
    let lands = super::super::combat::predict_throw(frame.map(), Weapon::Flash, eye, cmd.aim);
    assert!(within(lands, frame.players[1].pos, 80));
    let mut unsafe_throw = frame.clone();
    let mut ally = frame.players[0].clone();
    ally.id = 2;
    ally.pos.x = 230;
    unsafe_throw.players.push(ally);
    assert!(toss(unsafe_throw).is_none());
    let mut blocked = frame;
    blocked.players[0].pos = Point::new(140, 268, 0);
    blocked.players[1].pos = Point::new(520, 268, 0);
    assert!(toss(blocked).is_none());
}

#[test]
fn teammates_turn_from_visible_flashbangs_and_dodge_imminent_explosives() {
    let mut frame = encounter();
    let style = Style {
        seed: 0,
        aggression: 42,
        skill: 83,
        hearing: 100,
        utility: 100,
        ..Style::default()
    };
    frame.ordnance.push(super::super::Projectile {
        weapon: Weapon::Flash,
        pos: Point::new(160, 48, 1),
        expires: HZ / 10,
        ..Default::default()
    });
    let shot = Command {
        aim: frame.ordnance[0].pos,
        fire: true,
        ..Default::default()
    };
    let react = |frame: &Frame| {
        let mut cmd = shot;
        utility::avoid(frame, &frame.players[0], style, &mut cmd);
        cmd
    };
    let turn = react(&frame);
    assert!(!turn.fire && turn.aim.x < frame.players[0].pos.x);
    frame.ordnance[0].weapon = Weapon::Explosive;
    let run = react(&frame);
    assert!(run.dash && run.mx < 0);
    frame.ordnance[0].weapon = Weapon::Flash;
    frame.ordnance[0].expires = HZ;
    assert_eq!(react(&frame), shot);
    frame.ordnance[0].expires = HZ / 10;
    frame.players[0].pos = Point::new(140, 268, 0);
    frame.ordnance[0].pos = Point::new(300, 268, 1);
    assert_eq!(react(&frame), shot);
}

#[test]
fn the_last_two_players_search_common_ground_on_a_large_map() {
    let frame = Arena::new(Settings {
        map: Mode::BattleRoyale.default_map(),
        seats: super::super::MAX_PLAYERS as u8,
        ..Settings::new(Mode::Lives)
    })
    .unwrap()
    .frame;
    let mut duel = frame.clone();
    for player in &mut duel.players[2..] {
        player.lives = 0;
        player.hp = 0;
    }
    let spread = |mut world: Frame| {
        let map = &*world.level();
        let center = Point::new(map.width / 2, map.height / 2, 0);
        let mut mind = Mind::default();
        let mut sum = 0;
        let mut sites = Vec::new();
        for _ in 0..24 {
            let actor = &world.players[0];
            let point = mind.roam(&world, actor, Style::at(&world, actor));
            if !sites.contains(&point) {
                sites.push(point);
            }
            assert!(map.fits(point));
            sum += flat_sq(point, center);
            world.tick += 10 * HZ;
        }
        assert!(sites.len() > 1);
        sum
    };
    assert!(spread(duel) < spread(frame));
}

#[test]
fn smoke_coverage_draws_fire_at_the_charge_without_tracking_the_defuser() {
    use super::super::rules::BOMB_TIMER;
    let mut frame = encounter();
    frame.mode = Mode::Competitive;
    let pos = frame.players[1].pos;
    let bomb = &mut frame.objectives.bomb;
    bomb.attackers = 0;
    bomb.site = Some(0);
    bomb.explodes_at = BOMB_TIMER;
    bomb.pos = pos;
    bomb.user = Some(1);
    frame.smokes.push(Smoke {
        pos,
        expires: SMOKE_TICKS,
    });
    let mut hidden = frame.clone();
    hidden.players[1].pos.x += 32;
    hidden.players[1].visible = false;
    hidden.objectives.bomb.user = None;
    let mut guard = Mind::default();
    let mut redacted = Mind::default();
    let mut shots = Vec::new();
    for tick in 1..SMOKE_TICKS {
        frame.tick = tick;
        hidden.tick = tick;
        let actor = &frame.players[0];
        let command = guard.decide(&frame, actor);
        assert_eq!(command, redacted.decide(&hidden, &hidden.players[0]));
        if command.fire {
            assert!(tick >= HZ);
            assert!(within(command.aim, pos, SITE_RADIUS / 2));
            shots.push(command.aim);
        }
    }
    assert!(shots.windows(2).any(|s| s[0] != s[1]));

    let mut ally = frame.players[0].clone();
    ally.id = 2;
    ally.pos.x += 40;
    frame.players.push(ally);
    let mut guard = Mind::default();
    for tick in 1..SMOKE_TICKS {
        frame.tick = tick;
        let actor = &frame.players[0];
        let mut command = Command::default();
        guard.guard_charge(&frame, actor, Style::at(&frame, actor), &mut command);
        assert!(!command.fire);
    }
}

#[test]
fn listening_reacts_to_direction_after_a_delay_and_never_aims_at_hidden_coordinates() {
    use super::super::steps::{Step, Surface};
    let mut frame = encounter();
    frame.mode = Mode::Competitive;
    frame.phase_end = HZ * 40;
    frame.players[0].pos.x = 370;
    frame.players[1].visible = false;
    frame.events.push(Event::Step {
        player: 1,
        step: Step {
            surface: Surface::Stone,
            right: false,
            light: false,
        },
    });
    let listen = |mut world: Frame| {
        let style = Style {
            seed: 1,
            skill: 100,
            aggression: 10,
            hearing: 100,
            utility: 100,
            ..Style::default()
        };
        let mut mind = Mind::default();
        let mut commands = Vec::new();
        for tick in 0..=HZ {
            world.tick = tick;
            let mut cmd = Command::default();
            mind.listen(&world, &world.players[0], style, &mut cmd);
            assert!(!cmd.fire && mind.target.is_none() && mind.last_known.is_none());
            commands.push(cmd);
            world.events.clear();
        }
        commands
    };
    frame.players[1].pos.x = 240;
    let first = listen(frame.clone());
    frame.players[1].pos = Point::new(225, 59, 0);
    assert_eq!(first, listen(frame.clone()));
    assert_eq!(first[0], Command::default());
    let turn = first[HZ as usize / 2];
    assert!(turn.walk && turn.aim.x < frame.players[0].pos.x);
    assert_eq!(turn.aim.y, frame.players[0].pos.y);
    assert_eq!(first[HZ as usize], Command::default());
    frame.players[1].pos.x = 900;
    assert!(listen(frame.clone())
        .iter()
        .all(|c| *c == Command::default()));
    frame.players[1].pos.x = 240;
    frame.players[1].team = frame.players[0].team;
    assert!(listen(frame).iter().all(|c| *c == Command::default()));
}

#[test]
fn defenders_split_to_both_sites_without_crossing_the_spawn_exit() {
    for map in (0..MAP_COUNT).filter(|&map| map != Mode::BattleRoyale.default_map()) {
        for seed in 1..=4 {
            let mut game = Arena::new(Settings {
                map,
                seed,
                ..Settings::new(Mode::Competitive)
            })
            .unwrap();
            let attacking = game.frame.objectives.bomb.attackers;
            for player in &mut game.frame.players {
                player.bot = player.team != attacking;
            }
            let mut squad = Squad::default();
            let mut commands = vec![Command::default(); game.frame.players.len()];
            let mut arrived = [0u128; 2];
            for _ in 0..10 * HZ {
                advance(&mut game, &mut squad, &mut commands);
                for defender in game.frame.players.iter().filter(|p| p.bot) {
                    for (i, &site) in game.frame.map().sites.iter().enumerate() {
                        if at(defender.pos, site, CLOSE_QUARTERS) {
                            arrived[i] |= 1u128 << defender.id;
                        }
                    }
                }
            }
            assert!(
                arrived.iter().all(|players| players.count_ones() >= 2),
                "map {map} seed {seed} arrivals {arrived:?}"
            );
        }
    }
}

#[test]
fn team_marks_send_one_available_bot_and_alerts_never_pick_a_target() {
    use super::super::{rules::RADIO_LIFETIME, Radio};
    let mut game = Arena::new(Settings {
        map: 0,
        seats: 6,
        ..Settings::new(Mode::Tdm)
    })
    .unwrap();
    game.frame.players[0].spawn(Point::new(80, 260, 0), 0);
    game.frame.players[2].spawn(Point::new(144, 310, 0), 0);
    game.frame.players[4].spawn(Point::new(144, 100, 0), 0);
    for p in &mut game.frame.players {
        p.bot = p.team == 0 && p.id != 0;
    }
    let mark = Point::new(80, 450, HEIGHT / 2);
    let mut commands = vec![Command::default(); 6];
    commands[0] = Command {
        radio: Some(Radio::Mark),
        aim: mark,
        ..Command::default()
    };
    game.step(&commands);
    let responds = |frame: &Frame, id: usize| {
        let actor = &frame.players[id];
        Mind::default().respond(frame, actor, Style::at(frame, actor))
    };
    assert!(responds(&game.frame, 2).is_none());
    commands[0] = Command::default();
    for _ in 0..HZ {
        game.step(&commands);
    }
    assert!(matches!(
        responds(&game.frame, 2),
        Some(radio::Response::Rally(_))
    ));
    assert!(responds(&game.frame, 4).is_none());
    assert!(responds(&game.frame, 1).is_none());

    let mut alert = game.frame.clone();
    alert.objectives.radio[0].kind = Radio::Danger;
    let mut mind = Mind::default();
    let turn = mind.decide(&alert, &alert.players[2]);
    assert_eq!(turn.aim, mark);
    assert!(turn.walk && !turn.fire && mind.target.is_none());
    alert.mode = Mode::Competitive;
    alert.objectives.bomb.carrier = Some(2);
    assert!(responds(&alert, 2).is_none());

    let mut squad = Squad::default();
    for _ in 0..HZ * 2 {
        advance(&mut game, &mut squad, &mut commands);
    }
    assert!(within(game.frame.players[2].pos, mark, 4 * RADIUS));
    for _ in 0..RADIO_LIFETIME {
        advance(&mut game, &mut squad, &mut commands);
    }
    assert!(responds(&game.frame, 2).is_none());
}
