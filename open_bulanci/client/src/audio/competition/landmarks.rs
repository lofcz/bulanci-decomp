use super::{
    sample, ArenaAudio, Clip, Cue, Event, Listener, Point, Sample, SoundKind, Weapon,
    SNAPSHOT_INTERVAL,
};
use bulanci_core::arena::{
    interactions::{self, Cues},
    MAX_PLAYERS,
};

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;

impl Listener<'_> {
    fn authored(&self, cues: &Cues, sample: u16, at: Point, range: i32) -> Option<Cue> {
        let sound = Cue::new(Clip {
            bank: cues.bank,
            index: usize::from(sample),
        })
        .tune(100, 20_000);
        if cues.centered {
            Some(sound)
        } else {
            self.spatial(sound, at, range)
        }
    }

    pub(super) fn landmark_event(&self, event: Event) -> Option<Cue> {
        let layout = &self.frame.map().interactions;
        match event {
            Event::Shot {
                player,
                weapon,
                from,
                ..
            } => {
                let range = SoundKind::Shot(weapon).range();
                if weapon == Weapon::Pistol {
                    for pipe in &layout.pipes {
                        if let Some(cues) = &pipe.cues {
                            if pipe.exit == from {
                                return self.authored(cues, cues.shot?, from, range);
                            }
                        }
                    }
                }
                if usize::from(player) != MAX_PLAYERS {
                    return None;
                }
                for clip in &layout.animations {
                    let (Some(cues), Some([index, lane])) = (&clip.cues, clip.trigger) else {
                        continue;
                    };
                    let Some(shot) = cues.shot else { continue };
                    let sentry = layout.sentries.get(usize::from(index))?;
                    let muzzle = sentry.lanes.get(usize::from(lane))?.muzzle;
                    if from == muzzle && weapon == sentry.weapon {
                        return self.authored(cues, shot, from, range);
                    }
                }
            }
            Event::Impact(hit) => {
                let part = hit.part?;
                if !hit.broken && (hit.energy == 0 || !interactions::can_damage(self.frame, part)) {
                    return None;
                }
                for clip in &layout.animations {
                    if clip.part != Some(part) {
                        continue;
                    }
                    let Some(cues) = &clip.cues else { continue };
                    let sample = if hit.broken { cues.broken } else { cues.hit };
                    if let Some(id) = sample {
                        let range = SoundKind::Break(hit.material).range();
                        return self.authored(cues, id, hit.pos + hit.normal, range);
                    }
                }
            }
            _ => {}
        }
        None
    }

    fn mine_latch(&self, from: u32) -> Option<Cue> {
        const REACH: i32 = bulanci_core::arena::combat::MINE_PROXIMITY * 5;
        let frame = self.frame;
        let priming = frame
            .interactions
            .minefield_arm_tick()
            .filter(|t| (from..=frame.tick).contains(t))
            .into_iter()
            .flat_map(|_| frame.mines_near(self.ear, REACH));
        let device = frame.ordnance.iter().copied().filter(|p| {
            p.weapon == Weapon::Mine
                && p.mine_arm_ticks_left(from.saturating_sub(1)) > 0
                && p.mine_arm_ticks_left(frame.tick) == 0
                && self.ear.distance_squared(p.pos) < i64::from(REACH).pow(2)
        });
        let mine = device
            .chain(priming)
            .min_by_key(|p| self.ear.distance_squared(p.pos))?;
        let mut latch = sample(Sample::PistolEmpty).tune(182, 91).bright();
        latch.gain *= 0.59;
        self.spatial(latch, mine.pos, REACH)
    }

    pub(super) fn landmarks(&self, audio: &mut ArenaAudio, last: Option<u32>) {
        let frame = self.frame;
        let layout = &frame.map().interactions;
        let from = last
            .map_or(0, |t| t.saturating_add(1))
            .max(frame.tick.saturating_sub(SNAPSHOT_INTERVAL * 2));
        if frame.phase == super::Phase::Live {
            if let Some(latch) = self.mine_latch(from) {
                audio.queue(latch);
            }
            for watch in &frame.interactions.watches {
                let Some((lane, range)) = watch.warning(frame.map(), &frame.destruction) else {
                    continue;
                };
                if (from..=frame.tick).contains(&range.start) && range.contains(&frame.tick) {
                    let mut slide = sample(Sample::Reload).tune(143, 148).bright();
                    slide.gain *= 0.72;
                    if let Some(cue) = self.spatial(slide, lane.muzzle, super::CLOSE_RANGE * 2) {
                        audio.queue(cue);
                    }
                }
            }
        }
        for shot in &frame.interactions.shots {
            let Some(pipe) = layout.pipes.get(usize::from(shot.inlet)) else {
                continue;
            };
            let Some(cues) = &pipe.cues else { continue };
            let Some(hit) = cues.hit else { continue };
            if let Some(start) = shot.due.checked_sub(pipe.delay) {
                if (from..=frame.tick).contains(&start) {
                    let range = SoundKind::Shot(Weapon::Pistol).range();
                    if let Some(sound) = self.authored(cues, hit, pipe.exit, range) {
                        audio.queue(sound);
                    }
                }
            }
        }
        for clip in &layout.animations {
            let Some(cues) = &clip.cues else { continue };
            if cues.markers.is_empty() {
                continue;
            }
            let sample =
                |tick| clip.sample(tick, frame.seed, &frame.interactions, &frame.destruction);
            let mut last = from.checked_sub(1).and_then(sample);
            for tick in from..=frame.tick {
                let current = sample(tick);
                if current != last {
                    if let Some(cel) = current {
                        for &[index, sound] in &cues.markers {
                            if clip.frames.get(usize::from(index)) == Some(cel) {
                                if let Some(cue) = self.authored(
                                    cues,
                                    sound,
                                    clip.anchor + cel.offset,
                                    super::CLOSE_RANGE * 2,
                                ) {
                                    audio.queue(cue);
                                }
                            }
                        }
                    }
                    last = current;
                }
            }
        }
    }
}
