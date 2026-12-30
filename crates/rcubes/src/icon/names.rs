//! What an icon can mean, the same in every program. Written by `scripts/icons.py`, do not edit.

/// Names a meaning, never a picture.
#[expect(missing_docs, reason = "the names say it")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Add,
    Assistant,
    Attach,
    Back,
    Calendar,
    Close,
    Collapse,
    Confirm,
    Copy,
    Cut,
    Delete,
    Download,
    Edit,
    Error,
    Expand,
    Export,
    File,
    Filter,
    Fit,
    Folder,
    FolderAdd,
    Forward,
    Help,
    Hide,
    History,
    Import,
    Info,
    Key,
    Keyboard,
    Language,
    Less,
    Link,
    Lock,
    Menu,
    More,
    MoveDown,
    MoveUp,
    Notification,
    Open,
    OpenExternal,
    Paste,
    Pause,
    Picture,
    Play,
    Plugin,
    Print,
    Quit,
    Redo,
    Refresh,
    Rename,
    Reset,
    Save,
    Search,
    Send,
    Settings,
    Share,
    Show,
    Sort,
    Stop,
    Success,
    Sync,
    Theme,
    Turn,
    Undo,
    Unfold,
    Unlock,
    Upload,
    User,
    Warning,
}

/// How many there are.
pub const COUNT: u32 = 69;

impl Icon {
    /// Its place in the font `icons.ttf`.
    pub fn glyph(self) -> char {
        char::from_u32(0xE000 + self as u32).unwrap_or_default()
    }
}
