use super::super::hud::ballot;
use super::*;
use bulanci_core::arena::VoteCommand;

const RIBBON_Y: i32 = 456;
const HEIGHT: i32 = 44;

pub(super) fn select(frame: &Frame, local: u8, teammate: u8, input: &Input) -> Option<u8> {
    let owner = frame.player(local)?;
    let count = frame.players.len();
    let click = input.left_pressed && !input.pointer_cancelled;
    let (x, y) = input.pressed_at.unwrap_or(input.mouse);
    let at = click && (RIBBON_Y..RIBBON_Y + HEIGHT).contains(&(y as i32));
    let stride = if input.just_pressed(KeyQ)
        || input.just_pressed(ArrowLeft)
        || at && (236.0..290.0).contains(&x)
    {
        count - 1
    } else if input.just_pressed(KeyE)
        || input.just_pressed(ArrowRight)
        || at && (510.0..564.0).contains(&x)
    {
        1
    } else {
        return None;
    };
    (1..=count)
        .map(|offset| &frame.players[(usize::from(teammate) + stride * offset) % count])
        .find(|p| p.alive() && p.visible && owner.allied(p))
        .map(|p| p.id)
}

pub(super) fn ribbon(canvas: &mut Canvas, font: &Font, frame: &Frame, teammate: u8) {
    let Some(watched) = frame.player(teammate) else {
        return;
    };
    let mut d = Deck { canvas, font };
    d.panel(236, RIBBON_Y, 328, HEIGHT, INK);
    for (x, label) in [(236, "<  Q"), (510, "E  >")] {
        d.panel(x, RIBBON_Y, 54, HEIGHT, LINE);
        d.center(x + 27, RIBBON_Y + HEIGHT / 2, label, WHITE);
    }
    d.center(400, RIBBON_Y + 13, "Watching teammate", PALE);
    d.center(
        400,
        RIBBON_Y + 31,
        &d.fit(&watched.name, 198),
        team(watched.team),
    );
}

pub(super) fn vote(frame: &Frame, local: u8, input: &Input) -> VoteCommand {
    let Some(vote) = frame.objectives.vote else {
        return VoteCommand::None;
    };
    if !vote.eligible(local) || vote.voted(local) || frame.tick >= vote.expires_at {
        return VoteCommand::None;
    }
    let click = (input.left_pressed && !input.pointer_cancelled).then(|| {
        let (x, y) = input.pressed_at.unwrap_or(input.mouse);
        (x as i32, y as i32)
    });
    let pressed = ballot::choice(click);
    if input.just_pressed(KeyY) || pressed == Some(true) {
        VoteCommand::Yes
    } else if input.just_pressed(KeyN) || pressed == Some(false) {
        VoteCommand::No
    } else {
        VoteCommand::None
    }
}

pub(super) fn prompt(canvas: &mut Canvas, font: &Font, frame: &Frame, local: u8) {
    if let Some(vote) = frame.objectives.vote {
        ballot::prompt(&mut Deck { canvas, font }, frame, local, vote);
    }
}
