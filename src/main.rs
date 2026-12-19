#![forbid(unsafe_code)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod model;
mod storage;
mod ui;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use rune::{App, AppSpec, ColorScheme, Key, KeyEvent, Taskbar, TaskbarProgress, Tx, WindowHandle};

use model::{Phase, PomodoroState};
use ui::view;

const APP_ID: &str = "dev.alfathrzqii.pomodorune";
const FULL_SIZE: (f32, f32) = (420.0, 580.0);
const COMPACT_SIZE: (f32, f32) = (300.0, 168.0);

fn handle_key_state(s: &mut PomodoroState, ev: &KeyEvent) -> bool {
    if ev.mods.cmd || ev.mods.ctrl || ev.mods.alt || ev.mods.logo {
        return false;
    }
    match &ev.key {
        Key::Escape if s.settings_open => {
            s.settings_open = false;
            true
        }
        Key::Escape if s.compact_mode => {
            s.compact_mode = false;
            true
        }
        Key::Text(ch) => match ch.as_str() {
            " " if !s.settings_open => {
                s.toggle();
                true
            }
            "r" | "R" if !s.settings_open => {
                s.reset();
                true
            }
            "s" | "S" if !s.settings_open => {
                s.skip();
                true
            }
            "1" if !s.settings_open => {
                s.set_phase(Phase::Focus);
                true
            }
            "2" if !s.settings_open => {
                s.set_phase(Phase::ShortBreak);
                true
            }
            "3" if !s.settings_open => {
                s.set_phase(Phase::LongBreak);
                true
            }
            "t" | "T" if !s.settings_open => {
                s.toggle_always_on_top();
                true
            }
            "m" | "M" if !s.settings_open => {
                s.toggle_compact_mode();
                true
            }
            "," => {
                s.settings_open = !s.settings_open;
                if s.settings_open {
                    s.compact_mode = false;
                }
                true
            }
            _ => false,
        },
        _ => false,
    }
}

fn handle_key(s: &mut PomodoroState, ev: &KeyEvent, _tx: &mut Tx) -> bool {
    handle_key_state(s, ev)
}

fn sync_taskbar(win: &WindowHandle, state: &PomodoroState) {
    let progress = if state.running {
        TaskbarProgress::Busy
    } else if state.is_mid_session_paused() {
        TaskbarProgress::Paused
    } else {
        TaskbarProgress::None
    };
    let mut tb = Taskbar::new().progress(progress);
    if state.completed_focus_sessions > 0 {
        tb = tb.badge(
            state.completed_focus_sessions,
            format!("{} focus sessions completed", state.completed_focus_sessions),
        );
    }
    win.set_taskbar(tb);
}

fn notify_phase_completed(next_phase: Phase, sound_enabled: bool) {
    let (title, body) = next_phase.completion_notification();
    rune_notify::post(
        &rune_notify::Notification::new("pomodoro-phase", title)
            .body(body)
            .sound(sound_enabled),
    );
}

fn main() {
    rune::set_app_id(APP_ID);
    #[cfg(target_os = "windows")]
    rune::set_app_icon_resource(1);
    let _ = rune_notify::register(&rune_notify::Identity::new(APP_ID, "Pomodorune"));

    let initial = PomodoroState::load();
    let initial_scheme = initial.appearance;

    let spec = AppSpec::<PomodoroState> {
        on_key: Some(handle_key),
        scenes: &[
            ("default", |_| {}),
            ("running", |s| {
                s.appearance = ColorScheme::Dark;
                s.running = true;
                s.remaining_secs = 18 * 60 + 42;
                s.completed_focus_sessions = 2;
                s.total_focus_secs = 50 * 60;
            }),
            ("short-break", |s| {
                s.appearance = ColorScheme::Dark;
                s.set_phase(Phase::ShortBreak);
                s.completed_focus_sessions = 1;
                s.total_focus_secs = 25 * 60;
            }),
            ("settings", |s| {
                s.settings_open = true;
            }),
            ("light", |s| {
                s.appearance = ColorScheme::Light;
                s.running = true;
                s.remaining_secs = 18 * 60 + 42;
                s.completed_focus_sessions = 2;
                s.total_focus_secs = 50 * 60;
            }),
            ("mini", |s| {
                s.appearance = ColorScheme::Dark;
                s.compact_mode = true;
                s.config.always_on_top = true;
                s.running = true;
                s.remaining_secs = 18 * 60 + 42;
                s.completed_focus_sessions = 2;
                s.total_focus_secs = 50 * 60;
            }),
        ],
        ..AppSpec::new("Pomodorune", FULL_SIZE, PomodoroState::default, view)
    };

    let app = App::new(spec)
        .color_scheme(initial_scheme)
        .init(move || initial);
    let handle = app.handle();

    app.on_ready(move |win| {
        win.set_size_limits(Some((280.0, 156.0)), None);
        let ticker_handle = handle.clone();
        let ticker_win = win.clone();
        let last_tb: Arc<Mutex<Option<(bool, bool, u32)>>> = Arc::new(Mutex::new(None));
        let last_pin: Arc<Mutex<Option<bool>>> = Arc::new(Mutex::new(None));
        let last_compact: Arc<Mutex<Option<bool>>> = Arc::new(Mutex::new(None));
        rune::task::spawn("pomodoro-ticker", move || {
            loop {
                std::thread::sleep(Duration::from_millis(200));
                let win_ref = ticker_win.clone();
                let tb_cache = Arc::clone(&last_tb);
                let pin_cache = Arc::clone(&last_pin);
                let compact_cache = Arc::clone(&last_compact);
                ticker_handle.update_if(move |s, _| {
                    let tb_key = (
                        s.running,
                        s.is_mid_session_paused(),
                        s.completed_focus_sessions,
                    );
                    let mut guard = tb_cache.lock().unwrap_or_else(|e| e.into_inner());
                    if *guard != Some(tb_key) {
                        *guard = Some(tb_key);
                        sync_taskbar(&win_ref, s);
                    }

                    let mut pin_guard = pin_cache.lock().unwrap_or_else(|e| e.into_inner());
                    if *pin_guard != Some(s.config.always_on_top) {
                        *pin_guard = Some(s.config.always_on_top);
                        win_ref.set_always_on_top(s.config.always_on_top);
                    }

                    let mut compact_guard = compact_cache.lock().unwrap_or_else(|e| e.into_inner());
                    if *compact_guard != Some(s.compact_mode) {
                        let first = compact_guard.is_none();
                        *compact_guard = Some(s.compact_mode);
                        if !first || s.compact_mode {
                            win_ref.resize(if s.compact_mode { COMPACT_SIZE } else { FULL_SIZE });
                        }
                    }

                    let tick = s.tick_now();
                    if let Some(next_phase) = tick.completed_next_phase {
                        let sound = s.config.sound_enabled;
                        s.persist_stats();
                        *guard = Some((
                            s.running,
                            s.is_mid_session_paused(),
                            s.completed_focus_sessions,
                        ));
                        sync_taskbar(&win_ref, s);
                        win_ref.flash(true);
                        notify_phase_completed(next_phase, sound);
                    }
                    tick.changed
                });
            }
        })
        .ok();
    })
    .run();
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::Mods;

    #[test]
    fn keyboard_shortcuts_drive_timer_and_settings() {
        let mut s = PomodoroState::default();

        assert!(handle_key_state(
            &mut s,
            &KeyEvent { key: Key::Text(" ".into()), mods: Mods::NONE },
        ));
        assert!(s.running);

        assert!(handle_key_state(
            &mut s,
            &KeyEvent { key: Key::Text("2".into()), mods: Mods::NONE },
        ));
        assert_eq!(s.phase, Phase::ShortBreak);
        assert!(!s.running);

        assert!(handle_key_state(
            &mut s,
            &KeyEvent { key: Key::Text("m".into()), mods: Mods::NONE },
        ));
        assert!(s.compact_mode);

        assert!(handle_key_state(
            &mut s,
            &KeyEvent { key: Key::Escape, mods: Mods::NONE },
        ));
        assert!(!s.compact_mode);

        assert!(handle_key_state(
            &mut s,
            &KeyEvent { key: Key::Text(",".into()), mods: Mods::NONE },
        ));
        assert!(s.settings_open);

        assert!(handle_key_state(
            &mut s,
            &KeyEvent { key: Key::Escape, mods: Mods::NONE },
        ));
        assert!(!s.settings_open);
    }
}
