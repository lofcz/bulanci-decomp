pub const SLOT_DAY_NIGHT: u32 = 0x30;

pub const SLOT_AUDIO_FADE: u32 = 0x31;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppPhase {
    Intro,
    Menu,
    Connecting,
    Starting { play_at: u64 },
    Playing,
}
