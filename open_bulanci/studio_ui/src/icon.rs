pub use egui_phosphor::regular as all;
use egui_phosphor::regular as i;

pub const ADD: &str = i::PLUS;
pub const REMOVE: &str = i::TRASH;
pub const CLOSE: &str = i::X;
pub const SEARCH: &str = i::MAGNIFYING_GLASS;
pub const FILTER: &str = i::FUNNEL;
pub const MORE: &str = i::DOTS_THREE_VERTICAL;
pub const OPENED: &str = i::CARET_DOWN;
pub const FOLDED: &str = i::CARET_RIGHT;
pub const GO: &str = i::ARROW_SQUARE_OUT;
pub const RISING: &str = i::ARROW_UP;
pub const FALLING: &str = i::ARROW_DOWN;
pub const SAVE: &str = i::FLOPPY_DISK;
pub const UNDO: &str = i::ARROW_ARC_LEFT;
pub const REDO: &str = i::ARROW_ARC_RIGHT;
pub const REVERT: &str = i::ARROW_COUNTER_CLOCKWISE;
pub const RELOAD: &str = i::ARROWS_CLOCKWISE;
pub const COPY: &str = i::COPY;
pub const LINK: &str = i::LINK_SIMPLE;
pub const FAVOURITE: &str = i::STAR;
pub const SHOWN: &str = i::EYE;
pub const HIDDEN: &str = i::EYE_SLASH;
pub const LOCKED: &str = i::LOCK_SIMPLE;
pub const GRIP: &str = i::DOTS_SIX_VERTICAL;

pub const GRAPH: &str = i::CHART_LINE;
pub const TIME: &str = i::TIMER;
pub const PLAY: &str = i::PLAY;
pub const PAUSE: &str = i::PAUSE;
pub const STOP: &str = i::STOP;
pub const STEP: &str = i::SKIP_FORWARD;
pub const BACK: &str = i::SKIP_BACK;

pub const INFO: &str = i::INFO;
pub const DONE: &str = i::CHECK_CIRCLE;
pub const WARNING: &str = i::WARNING;
pub const ERROR: &str = i::WARNING_OCTAGON;

pub const MOVE: &str = i::ARROWS_OUT_CARDINAL;
pub const ROTATE: &str = i::ARROW_CLOCKWISE;
pub const SCALE: &str = i::BOUNDING_BOX;
pub const FIT: &str = i::CORNERS_OUT;
pub const GRID: &str = i::GRID_FOUR;
pub const SNAP: &str = i::MAGNET_STRAIGHT;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Room,
    Prefab,
    Enemy,
    Ability,
    Projectile,
    Status,
    Data,
    Animation,
    Effect,
    Material,
    Sprite,
    Sound,
    Script,
    Text,
    Window,
    Pack,
}

impl Kind {
    pub const ALL: [Self; 16] = [
        Self::Room,
        Self::Prefab,
        Self::Enemy,
        Self::Ability,
        Self::Projectile,
        Self::Status,
        Self::Data,
        Self::Animation,
        Self::Effect,
        Self::Material,
        Self::Sprite,
        Self::Sound,
        Self::Script,
        Self::Text,
        Self::Window,
        Self::Pack,
    ];

    pub const fn icon(self) -> &'static str {
        match self {
            Self::Room => i::MAP_TRIFOLD,
            Self::Prefab => i::CUBE,
            Self::Enemy => i::SKULL,
            Self::Ability => i::SWORD,
            Self::Projectile => i::METEOR,
            Self::Status => i::FLAME,
            Self::Data => i::TABLE,
            Self::Animation => i::FILM_STRIP,
            Self::Effect => i::SPARKLE,
            Self::Material => i::PALETTE,
            Self::Sprite => i::IMAGE_SQUARE,
            Self::Sound => i::SPEAKER_HIGH,
            Self::Script => i::CODE,
            Self::Text => i::TRANSLATE,
            Self::Window => i::APP_WINDOW,
            Self::Pack => i::PACKAGE,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Room => "Room",
            Self::Prefab => "Prefab",
            Self::Enemy => "Enemy",
            Self::Ability => "Ability",
            Self::Projectile => "Projectile",
            Self::Status => "Status effect",
            Self::Data => "Data",
            Self::Animation => "Animation",
            Self::Effect => "Effect",
            Self::Material => "Material",
            Self::Sprite => "Sprite",
            Self::Sound => "Sound",
            Self::Script => "Script",
            Self::Text => "Text",
            Self::Window => "Window",
            Self::Pack => "Pack",
        }
    }
}
