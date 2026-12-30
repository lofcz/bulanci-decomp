use crate::menus::{Mode, ScoreRow, Settings};
use anyhow::{ensure, Context, Result};
use bulanci_core::{eap::Reader, levels::LevelDescriptor, WeaponMode};
use winit::keyboard::KeyCode;

const CONFIG_VERSION: u8 = 180;
const LEVEL_SCORE: u32 = 2067;
const SCORE_ITEM: u32 = 2066;

fn key(code: u8) -> Option<KeyCode> {
    use KeyCode::*;
    let keys = [
        Escape,
        Digit1,
        Digit2,
        Digit3,
        Digit4,
        Digit5,
        Digit6,
        Digit7,
        Digit8,
        Digit9,
        Digit0,
        Minus,
        Equal,
        Backspace,
        Tab,
        KeyQ,
        KeyW,
        KeyE,
        KeyR,
        KeyT,
        KeyY,
        KeyU,
        KeyI,
        KeyO,
        KeyP,
        BracketLeft,
        BracketRight,
        Enter,
        ControlLeft,
        KeyA,
        KeyS,
        KeyD,
        KeyF,
        KeyG,
        KeyH,
        KeyJ,
        KeyK,
        KeyL,
        Semicolon,
        Quote,
        Backquote,
        ShiftLeft,
        Backslash,
        KeyZ,
        KeyX,
        KeyC,
        KeyV,
        KeyB,
        KeyN,
        KeyM,
        Comma,
        Period,
        Slash,
        ShiftRight,
        NumpadMultiply,
        AltLeft,
        Space,
        CapsLock,
        F1,
        F2,
        F3,
        F4,
        F5,
        F6,
        F7,
        F8,
        F9,
        F10,
        NumLock,
        ScrollLock,
        Numpad7,
        Numpad8,
        Numpad9,
        NumpadSubtract,
        Numpad4,
        Numpad5,
        Numpad6,
        NumpadAdd,
        Numpad1,
        Numpad2,
        Numpad3,
        Numpad0,
        NumpadDecimal,
    ];
    Some(match code {
        0x01..=0x53 => keys[code as usize - 1],
        0x56 => IntlBackslash,
        0x57 => F11,
        0x58 => F12,
        0x64 => F13,
        0x65 => F14,
        0x66 => F15,
        0x70 => KanaMode,
        0x79 => Convert,
        0x7b => NonConvert,
        0x7d => IntlYen,
        0x8d => NumpadEqual,
        0x90 => MediaTrackPrevious,
        0x99 => MediaTrackNext,
        0x9c => NumpadEnter,
        0x9d => ControlRight,
        0xa0 => AudioVolumeMute,
        0xa2 => MediaPlayPause,
        0xa4 => MediaStop,
        0xae => AudioVolumeDown,
        0xb0 => AudioVolumeUp,
        0xb2 => BrowserHome,
        0xb3 => NumpadComma,
        0xb5 => NumpadDivide,
        0xb7 => PrintScreen,
        0xb8 => AltRight,
        0xc5 => Pause,
        0xc7 => Home,
        0xc8 => ArrowUp,
        0xc9 => PageUp,
        0xcb => ArrowLeft,
        0xcd => ArrowRight,
        0xcf => End,
        0xd0 => ArrowDown,
        0xd1 => PageDown,
        0xd2 => Insert,
        0xd3 => Delete,
        0xdb => SuperLeft,
        0xdc => SuperRight,
        0xdd => ContextMenu,
        0xde => Power,
        0xdf => Sleep,
        0xe3 => WakeUp,
        0xe5 => BrowserSearch,
        0xe6 => BrowserFavorites,
        0xe7 => BrowserRefresh,
        0xe8 => BrowserStop,
        0xe9 => BrowserForward,
        0xea => BrowserBack,
        0xec => LaunchMail,
        0xed => MediaSelect,
        _ => return None,
    })
}

fn text(reader: &mut Reader<'_>, wide: bool) -> Result<String> {
    let count = reader.dword()? as usize;
    let value = if wide {
        let data = reader.take(count.checked_mul(2).context("invalid UTF-16 length")?)?;
        let units = data
            .chunks_exact(2)
            .map(|p| u16::from_le_bytes([p[0], p[1]]));
        char::decode_utf16(units).collect::<Result<String, _>>()?
    } else {
        const CP1250: &str = concat!(
            "€�‚�„…†‡�‰Š‹ŚŤŽŹ�‘’“”•–—�™š›śťžź",
            "\u{a0}ˇ˘Ł¤Ą¦§¨©Ş«¬\u{ad}®Ż°±˛ł´µ¶·¸ąş»Ľ˝ľż",
            "ŔÁÂĂÄĹĆÇČÉĘËĚÍÎĎĐŃŇÓÔŐÖ×ŘŮÚŰÜÝŢß",
            "ŕáâăäĺćçčéęëěíîďđńňóôőö÷řůúűüýţ˙"
        );
        reader
            .take(count)?
            .iter()
            .map(|&b| {
                if b < 128 {
                    char::from(b)
                } else {
                    CP1250.chars().nth((b - 128) as usize).unwrap()
                }
            })
            .collect()
    };
    ensure!(
        !value.chars().any(char::is_control),
        "control character in string"
    );
    Ok(value)
}

pub(super) fn read(bytes: &[u8], levels: &[LevelDescriptor]) -> Result<Settings> {
    let mut reader = Reader(bytes);
    ensure!(
        reader.byte()? == CONFIG_VERSION,
        "unsupported Config version"
    );
    let count = reader.byte()? as usize;
    let profiles = reader.take(count * 6)?;
    read_bindings(reader, profiles, true, levels)
        .or_else(|_| read_bindings(reader, profiles, false, levels))
}

fn read_bindings(
    mut reader: Reader<'_>,
    profiles: &[u8],
    wide: bool,
    levels: &[LevelDescriptor],
) -> Result<Settings> {
    let mut settings = Settings::default();
    let mut controls = [[None; 6]; 6];
    for (player, bindings) in settings.profiles.iter_mut().zip(&mut controls) {
        let color = reader.byte()?;
        ensure!(color < 8, "invalid color");
        player.color = color;
        let index = reader.byte()? as usize;
        let keys = profiles
            .chunks_exact(6)
            .nth(index)
            .context("missing control profile")?;
        *bindings = std::array::from_fn(|action| key(keys[action]));
        let name = text(&mut reader, wide)?;
        if !name.is_empty() {
            player.name = name;
        }
    }
    settings.restore_controls(controls);
    settings.lobby.join = reader.byte()? == 1;
    settings.lobby.total = reader.byte()?.saturating_add(1);
    settings.lobby.local = usize::from(reader.byte()?) + 1;
    let _protocol = reader.byte()?;
    settings.normalize_lobby();
    settings.mode = match reader.byte()? {
        0 => Mode::Kills,
        1 => Mode::Time,
        2 => Mode::Lives,
        _ => anyhow::bail!("invalid game type"),
    };
    settings.weapon_mode = match reader.byte()? {
        0 => WeaponMode::BasicWeapons,
        1 => WeaponMode::AllWeapons,
        _ => anyhow::bail!("invalid weapon mode"),
    };
    for limit in &mut settings.limits {
        *limit = reader.dword()?;
    }
    let balance = (reader.dword()? as i32).clamp(-50, 50);
    settings.music = (50 - balance) as u8;
    settings.effects = (50 + balance) as u8;
    let _pass_through = reader.dword()?;
    settings.history_page = (reader.dword()? as i32).max(0) as usize;
    let selected = text(&mut reader, false)?;
    if let Some(level) = levels
        .iter()
        .filter(|level| level.guid == selected)
        .max_by_key(|level| level.version)
    {
        settings.select_level(level);
    }
    for _ in 0..reader.dword()? {
        ensure!(reader.dword()? == LEVEL_SCORE, "invalid level score");
        let guid = text(&mut reader, true)?;
        let mut board = Vec::new();
        let count = reader.dword()?;
        ensure!(count <= 6, "invalid score count");
        for _ in 0..count {
            ensure!(reader.dword()? == SCORE_ITEM, "invalid score item");
            let name = text(&mut reader, true)?;
            let kills = reader.dword()? as i32;
            let deaths = reader.dword()? as i32;
            board.push(ScoreRow::record(name, kills, deaths));
        }
        settings.records.insert(guid, board);
    }
    ensure!(reader.0.is_empty(), "unexpected bytes after Config");
    Ok(settings)
}
