use std::fs;
use std::path::PathBuf;

use rune::ColorScheme;

use crate::model::PomodoroConfig;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SavedSettings {
    pub config: PomodoroConfig,
    pub appearance: ColorScheme,
}

impl Default for SavedSettings {
    fn default() -> Self {
        Self {
            config: PomodoroConfig::default(),
            appearance: ColorScheme::System,
        }
    }
}

fn config_path() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        if let Ok(appdata) = std::env::var("APPDATA")
            && !appdata.trim().is_empty()
        {
            return Some(
                PathBuf::from(appdata)
                    .join("pomodorune")
                    .join("settings.conf"),
            );
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Ok(home) = std::env::var("HOME")
            && !home.trim().is_empty()
        {
            return Some(
                PathBuf::from(home)
                    .join("Library")
                    .join("Application Support")
                    .join("pomodorune")
                    .join("settings.conf"),
            );
        }
    }
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME")
        && !xdg.trim().is_empty()
    {
        return Some(
            PathBuf::from(xdg)
                .join("pomodorune")
                .join("settings.conf"),
        );
    }
    if let Ok(home) = std::env::var("HOME")
        && !home.trim().is_empty()
    {
        return Some(
            PathBuf::from(home)
                .join(".config")
                .join("pomodorune")
                .join("settings.conf"),
        );
    }
    None
}

pub fn load() -> SavedSettings {
    let Some(path) = config_path() else {
        return SavedSettings::default();
    };
    let Ok(raw) = fs::read_to_string(path) else {
        return SavedSettings::default();
    };
    parse(&raw)
}

pub fn save(settings: SavedSettings) {
    let Some(path) = config_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(path, serialize(settings));
}

pub fn serialize(settings: SavedSettings) -> String {
    let c = settings.config;
    let theme = match settings.appearance {
        ColorScheme::System => "system",
        ColorScheme::Light => "light",
        ColorScheme::Dark => "dark",
    };
    format!(
        "focus_mins={}\nshort_break_mins={}\nlong_break_mins={}\nlong_break_interval={}\nauto_start_breaks={}\nauto_start_focus={}\nsound_enabled={}\nappearance={}\n",
        c.focus_mins,
        c.short_break_mins,
        c.long_break_mins,
        c.long_break_interval,
        c.auto_start_breaks,
        c.auto_start_focus,
        c.sound_enabled,
        theme,
    )
}

pub fn parse(raw: &str) -> SavedSettings {
    let mut out = SavedSettings::default();
    for line in raw.lines() {
        let Some((key, val)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let val = val.trim();
        match key {
            "focus_mins" => {
                if let Ok(v) = val.parse::<u32>() {
                    out.config.focus_mins = v.clamp(5, 90);
                }
            }
            "short_break_mins" => {
                if let Ok(v) = val.parse::<u32>() {
                    out.config.short_break_mins = v.clamp(1, 30);
                }
            }
            "long_break_mins" => {
                if let Ok(v) = val.parse::<u32>() {
                    out.config.long_break_mins = v.clamp(5, 60);
                }
            }
            "long_break_interval" => {
                if let Ok(v) = val.parse::<u32>() {
                    out.config.long_break_interval = v.clamp(2, 8);
                }
            }
            "auto_start_breaks" => {
                if let Ok(v) = val.parse::<bool>() {
                    out.config.auto_start_breaks = v;
                }
            }
            "auto_start_focus" => {
                if let Ok(v) = val.parse::<bool>() {
                    out.config.auto_start_focus = v;
                }
            }
            "sound_enabled" => {
                if let Ok(v) = val.parse::<bool>() {
                    out.config.sound_enabled = v;
                }
            }
            "appearance" => {
                out.appearance = match val {
                    "light" => ColorScheme::Light,
                    "dark" => ColorScheme::Dark,
                    _ => ColorScheme::System,
                };
            }
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_settings_serialization() {
        let original = SavedSettings {
            config: PomodoroConfig {
                focus_mins: 50,
                short_break_mins: 10,
                long_break_mins: 25,
                long_break_interval: 3,
                auto_start_breaks: true,
                auto_start_focus: true,
                sound_enabled: false,
            },
            appearance: ColorScheme::Dark,
        };
        let encoded = serialize(original);
        let decoded = parse(&encoded);
        assert_eq!(decoded, original);
    }
}
