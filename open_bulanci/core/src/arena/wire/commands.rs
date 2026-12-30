use super::{Client, Command};
use crate::arena::{
    net::{Feed, INPUT_BACKUPS},
    VoteCommand, HZ,
};
use std::time::Duration;

#[derive(Default)]
pub struct CommandClock {
    pub last_frame: Duration,
    last_sent: u32,
    previous: Command,
    next_input: Duration,
    last_ack: u32,
    vote_backups: usize,
}

impl CommandClock {
    pub fn reset(&mut self, now: Duration) {
        *self = Self {
            last_frame: self.last_frame,
            next_input: now,
            ..Self::default()
        };
    }

    pub fn render_tick(&self, client: &Client, now: Duration) -> f64 {
        let age = now.saturating_sub(self.last_frame).as_secs_f64() * f64::from(HZ);
        f64::from(client.server_tick()) + age
    }

    pub fn commands(
        &mut self,
        client: &Client,
        now: Duration,
        input: Command,
    ) -> impl Iterator<Item = (u32, Command)> {
        let target = (self.render_tick(client, now) as u32)
            .saturating_add(client.input_lead())
            .min(client.server_tick().saturating_add(HZ));
        let delayed = client.feed() == Feed::Delayed;
        let vote = input.vote != VoteCommand::None;
        let pending = vote || self.vote_backups > 0 || client.needs_ack(self.last_ack);
        let ready = client.latest().is_some()
            && now >= self.next_input
            && target > self.last_sent
            && (!delayed || pending);
        let start = if delayed {
            target
        } else {
            (self.last_sent + 1).max(target.saturating_sub(4))
        };
        let previous = self.previous;
        if ready {
            self.last_sent = target;
            self.last_ack = client.server_tick();
            self.vote_backups = if vote {
                INPUT_BACKUPS
            } else {
                self.vote_backups.saturating_sub(1)
            };
            self.previous = input;
            let step = Duration::from_secs_f64(1. / f64::from(HZ));
            self.next_input = (self.next_input + step).max(now);
        }
        let end = if ready { target } else { 0 };
        (start..=end).map(move |tick| {
            (
                tick,
                if tick == target {
                    input
                } else {
                    bridge(previous, input)
                },
            )
        })
    }
}

fn bridge(previous: Command, next: Command) -> Command {
    Command {
        mx: if previous.mx == next.mx {
            previous.mx
        } else {
            0
        },
        my: if previous.my == next.my {
            previous.my
        } else {
            0
        },
        fire: previous.fire && next.fire,
        walk: previous.walk || next.walk,
        scoped: previous.scoped && next.scoped,
        interact: previous.interact && next.interact,
        aim: previous.aim,
        ..Command::default()
    }
}
