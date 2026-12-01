use ratatui::style::Color;

pub const BG_MAIN: Color = Color::Rgb(26, 27, 38); // #1a1b26 main canvas & panes
pub const BG_DARK: Color = Color::Rgb(22, 22, 30); // #16161e header, footer & modals
pub const BG_HIGHLIGHT: Color = Color::Rgb(41, 46, 66); // #292e42 active row / selection surface

pub const FG_PRIMARY: Color = Color::Rgb(192, 202, 245); // #c0caf5 main foreground text
pub const FG_SECONDARY: Color = Color::Rgb(169, 177, 214); // #a9b1d6 secondary labels
pub const FG_MUTED: Color = Color::Rgb(86, 95, 137); // #565f89 inactive borders, hints, dividers

pub const ACCENT_BLUE: Color = Color::Rgb(122, 162, 247); // #7aa2f7 primary accent & active border
pub const ACCENT_CYAN: Color = Color::Rgb(125, 207, 255); // #7dcfff headings, badges, Insert cursor
pub const ACCENT_MAGENTA: Color = Color::Rgb(187, 154, 247); // #bb9af7 project tags, Normal mode
pub const ACCENT_YELLOW: Color = Color::Rgb(224, 175, 104); // #e0af68 pins, Normal cursor, highlights
pub const ACCENT_GREEN: Color = Color::Rgb(158, 206, 106); // #9ece6a completed items, Insert badge
pub const ACCENT_RED: Color = Color::Rgb(247, 118, 142); // #f7768e delete/errors, pending op cursor
