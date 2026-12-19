use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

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

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DailyStats {
    pub date: String,
    pub completed_focus_sessions: u32,
    pub total_focus_secs: u32,
}

fn config_dir() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        if let Ok(appdata) = std::env::var("APPDATA")
            && !appdata.trim().is_empty()
        {
            return Some(PathBuf::from(appdata).join("pomodorune"));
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
                    .join("pomodorune"),
            );
        }
    }
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME")
        && !xdg.trim().is_empty()
    {
        return Some(PathBuf::from(xdg).join("pomodorune"));
    }
    if let Ok(home) = std::env::var("HOME")
        && !home.trim().is_empty()
    {
        return Some(PathBuf::from(home).join(".config").join("pomodorune"));
    }
    None
}

fn config_path() -> Option<PathBuf> {
    config_dir().map(|d| d.join("settings.conf"))
}

fn stats_path() -> Option<PathBuf> {
    config_dir().map(|d| d.join("stats.conf"))
}

/// Zero-dependency UTC date key (`YYYY-MM-DD`) derived from `SystemTime::now()`.
pub fn today_date_key() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let days = (secs / 86_400) as i64;
    civil_from_days(days)
}

/// Howard Hinnant's civil-from-days algorithm (days since 1970-01-01 -> `YYYY-MM-DD`).
fn civil_from_days(z: i64) -> String {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + i64::from(m <= 2);
    format!("{year:04}-{m:02}-{d:02}")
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

pub fn load_today_stats() -> DailyStats {
    let today = today_date_key();
    let Some(path) = stats_path() else {
        return DailyStats { date: today, ..DailyStats::default() };
    };
    let Ok(raw) = fs::read_to_string(path) else {
        return DailyStats { date: today, ..DailyStats::default() };
    };
    parse_stats_for_date(&raw, &today)
}

pub fn save_today_stats(completed_focus_sessions: u32, total_focus_secs: u32) {
    let Some(path) = stats_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let stats = DailyStats {
        date: today_date_key(),
        completed_focus_sessions,
        total_focus_secs,
    };
    let _ = fs::write(path, serialize_stats(&stats));
}

pub fn serialize(settings: SavedSettings) -> String {
    let c = settings.config;
    let theme = match settings.appearance {
        ColorScheme::System => "system",
        ColorScheme::Light => "light",
        ColorScheme::Dark => "dark",
    };
    format!(
        "focus_mins={}\nshort_break_mins={}\nlong_break_mins={}\nlong_break_interval={}\nauto_start_breaks={}\nauto_start_focus={}\nsound_enabled={}\nalways_on_top={}\nappearance={}\n",
        c.focus_mins,
        c.short_break_mins,
        c.long_break_mins,
        c.long_break_interval,
        c.auto_start_breaks,
        c.auto_start_focus,
        c.sound_enabled,
        c.always_on_top,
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
            "always_on_top" => {
                if let Ok(v) = val.parse::<bool>() {
                    out.config.always_on_top = v;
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

pub fn serialize_stats(stats: &DailyStats) -> String {
    format!(
        "date={}\nsessions={}\nfocus_secs={}\n",
        stats.date, stats.completed_focus_sessions, stats.total_focus_secs,
    )
}

pub fn parse_stats_for_date(raw: &str, today: &str) -> DailyStats {
    let mut date = String::new();
    let mut sessions = 0u32;
    let mut focus_secs = 0u32;
    for line in raw.lines() {
        let Some((key, val)) = line.split_once('=') else {
            continue;
        };
        match key.trim() {
            "date" => date = val.trim().to_string(),
            "sessions" => {
                if let Ok(v) = val.trim().parse::<u32>() {
                    sessions = v;
                }
            }
            "focus_secs" => {
                if let Ok(v) = val.trim().parse::<u32>() {
                    focus_secs = v;
                }
            }
            _ => {}
        }
    }
    if date == today {
        DailyStats {
            date: today.to_string(),
            completed_focus_sessions: sessions,
            total_focus_secs: focus_secs,
        }
    } else {
        DailyStats {
            date: today.to_string(),
            completed_focus_sessions: 0,
            total_focus_secs: 0,
        }
    }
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
                always_on_top: true,
            },
            appearance: ColorScheme::Dark,
        };
        let encoded = serialize(original);
        let decoded = parse(&encoded);
        assert_eq!(decoded, original);
    }

    #[test]
    fn daily_stats_round_trip_and_day_rollover() {
        let stats = DailyStats {
            date: "2026-12-19".to_string(),
            completed_focus_sessions: 4,
            total_focus_secs: 6000,
        };
        let encoded = serialize_stats(&stats);
        let same_day = parse_stats_for_date(&encoded, "2026-12-19");
        assert_eq!(same_day, stats);

        let next_day = parse_stats_for_date(&encoded, "2026-12-20");
        assert_eq!(next_day.completed_focus_sessions, 0);
        assert_eq!(next_day.total_focus_secs, 0);
        assert_eq!(next_day.date, "2026-12-20");
    }

    #[test]
    fn civil_date_matches_known_epoch_days() {
        assert_eq!(civil_from_days(0), "1970-01-01");
        assert_eq!(civil_from_days(20_454), "2026-01-01");
    }
}
