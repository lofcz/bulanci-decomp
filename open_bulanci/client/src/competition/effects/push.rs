use super::*;
use bulanci_core::arena::Projectile;

fn shoulder() -> Command {
    Command {
        mx: 1,
        dash: true,
        ..Default::default()
    }
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn shoulder_contact_and_a_blast_move_the_victim_in_the_rendered_world() -> Result<()> {
    let a = Point::new(524, 558, 0);
    let b = a + Point::new(38, 0, 0);
    let mut frame = match_at(&[a, b]);
    frame.players[0].team = 0;
    frame.players[1].team = 1;
    let mut preview = Preview::new(b + Point::new(18, 0, 0), 3.4)?;
    preview.camera.pitch = 47_f32.to_radians();
    let mut combat = combat::Combat::default();
    let loaded = preview.draw(&frame, None, "rush_before")?;
    ticks(&mut combat, &mut preview.fx, &mut frame, shoulder());
    assert_eq!(frame.players[1].pos, b);
    assert!(frame.players[1].velocity.x > 0);
    let contact = preview.draw(&frame, None, "rush_hit")?;
    assert!(difference(&loaded, &contact) > 500);
    for _ in 0..HZ / 4 {
        ticks(&mut combat, &mut preview.fx, &mut frame, Command::default());
    }
    let rest = frame.players[1].pos;
    assert!(rest.x > b.x);
    let stopped = frame.clone();
    let pushed = preview.draw(&stopped, None, "rush_stop")?;
    let mut fixed = stopped.clone();
    fixed.players[1].pos = b;
    assert!(difference(&pushed, &preview.draw(&fixed, None, "")?) > 500);

    frame.ordnance.push(Projectile {
        id: 1,
        owner: 0,
        weapon: Weapon::Explosive,
        pos: rest - Point::new(105, 0, -2),
        expires: frame.tick + 1,
        ..Default::default()
    });
    for _ in 0..5 {
        ticks(&mut combat, &mut preview.fx, &mut frame, Command::default());
    }
    let victim = &frame.players[1];
    assert!(victim.alive());
    assert!(victim.pos.x > rest.x && victim.pos.z > rest.z);
    let flight = frame.clone();
    let lifted = preview.draw(&flight, None, "rush_lift")?;
    let mut fixed = flight.clone();
    fixed.players[1].pos = rest;
    assert!(difference(&lifted, &preview.draw(&fixed, None, "")?) > 500);
    for _ in 0..HZ / 2 {
        ticks(&mut combat, &mut preview.fx, &mut frame, Command::default());
    }
    assert_eq!(frame.players[1].pos.z, 0);
    let landed = preview.draw(&frame, None, "rush_landed")?;
    assert!(difference(&lifted, &landed) > 500);
    assert_eq!(lifted, preview.draw(&flight, None, "")?);
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn a_short_throw_can_be_kicked_back_into_the_air_and_replays_its_detonation() -> Result<()> {
    let origin = Point::new(442, 558, 0);
    let mut frame = match_at(&[origin]);
    let mut preview = Preview::new(origin + Point::new(70, 0, 0), 3.7)?;
    preview.camera.pitch = 48_f32.to_radians();
    let mut combat = combat::Combat::default();
    let release = Command {
        aim: origin + Point::new(24, 0, 2),
        weapon: Some(Weapon::Explosive),
        fire: true,
        ..Default::default()
    };
    ticks(&mut combat, &mut preview.fx, &mut frame, release);
    while frame.ordnance[0].velocity != Point::default() {
        ticks(&mut combat, &mut preview.fx, &mut frame, Command::default());
    }
    let resting = frame.ordnance[0];
    assert!(resting.pos.x > origin.x && resting.pos.z == 2);
    let ground = preview.draw(&frame, None, "kick_rest")?;
    let mut masked = frame.clone();
    masked.players[0].motion = Default::default();
    masked.players[0].fire_ready = 0;
    assert_eq!(ground, preview.draw(&masked, None, "")?);
    let mut blank = frame.clone();
    blank.ordnance.clear();
    let released = preview.draw(&blank, None, "")?;
    assert!(difference(&ground, &released) > 25);
    masked.ordnance.clear();
    assert!(difference(&released, &preview.draw(&masked, None, "")?) > 25);
    ticks(&mut combat, &mut preview.fx, &mut frame, shoulder());
    for _ in 0..8 {
        ticks(&mut combat, &mut preview.fx, &mut frame, Command::default());
    }
    let moving = frame.ordnance[0];
    assert!(moving.pos.x > resting.pos.x + 60 && moving.pos.z > resting.pos.z);
    assert_eq!(moving.expires, resting.expires);
    let airborne = frame.clone();
    let flight = preview.draw(&airborne, None, "kick_air")?;
    let mut flat = airborne.clone();
    flat.ordnance[0].pos.z = resting.pos.z;
    assert!(difference(&flight, &preview.draw(&flat, None, "")?) > 25);

    while frame.tick < resting.expires {
        ticks(&mut combat, &mut preview.fx, &mut frame, Command::default());
    }
    let pos = frame
        .events
        .iter()
        .find_map(|e| match e {
            Event::Blast {
                pos,
                weapon: Weapon::Explosive,
            } => Some(*pos),
            _ => None,
        })
        .unwrap();
    assert!(pos.x > moving.pos.x);
    assert!(frame.players[0].alive());
    assert_eq!(flight, preview.draw(&airborne, None, "")?);
    preview.camera.center = center(pos);
    preview.camera.zoom = 2.8;
    for _ in 0..3 {
        ticks(&mut combat, &mut preview.fx, &mut frame, Command::default());
    }
    let burst = preview.draw(&frame, None, "kick_blast")?;
    preview.fx.reset();
    assert!(difference(&burst, &preview.draw(&frame, None, "")?) > 500);
    Ok(())
}
