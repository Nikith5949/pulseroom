//! Project links (shown in Help ▸, the About dialog and the start screen). Pulseroom is Jarvis's
//! motion graphics app, a fork of ArtCraft's EffectCraft: its links go to its own repository and to
//! Jarvis, with one credit link to ArtCraft, the project it comes from.

pub const APP_NAME: &str = "Pulseroom";
/// Jarvis, the desktop assistant Pulseroom belongs to (the old `help.discord` command opens it).
pub const DISCORD: &str = "https://github.com/Nikith5949/jarvis-desktop-app";
/// ArtCraft, the project Pulseroom is forked from (credit).
pub const WEBSITE: &str = "https://getartcraft.com";
pub const APP_PAGE: &str = "https://github.com/Nikith5949/pulseroom/releases";
pub const GITHUB: &str = "https://github.com/Nikith5949/pulseroom";
pub const ISSUES: &str = "https://github.com/Nikith5949/pulseroom/issues";

/// Jarvis's other apps: (name, GitHub repo).
pub const SIBLINGS: &[(&str, &str)] = &[("Stillroom", "stillroom"), ("Frameroom", "frameroom")];

pub fn github_of(slug: &str) -> String {
    format!("https://github.com/Nikith5949/{slug}")
}
pub fn page_of(slug: &str) -> String {
    format!("https://github.com/Nikith5949/{slug}/releases")
}
