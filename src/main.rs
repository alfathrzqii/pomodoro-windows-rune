#![forbid(unsafe_code)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod model;
mod ui;

use std::time::Duration;

use rune::{App, AppSpec, ColorScheme};

use model::{Phase, PomodoroState};
use ui::view;

fn main() {
    rune::set_app_id("dev.alfathrzqii.pomodoro");

    let spec = AppSpec::<PomodoroState> {
        scenes: &[
            ("default", |_| {}),
            ("running", |s| {
                s.running = true;
                s.remaining_secs = 18 * 60 + 42;
                s.completed_focus_sessions = 2;
                s.total_focus_secs = 50 * 60;
            }),
            ("short-break", |s| {
                s.set_phase(Phase::ShortBreak);
                s.completed_focus_sessions = 1;
                s.total_focus_secs = 25 * 60;
            }),
            ("settings", |s| {
                s.settings_open = true;
            }),
            ("light", |s| {
                s.appearance = ColorScheme::Light;
                s.completed_focus_sessions = 1;
            }),
        ],
        ..AppSpec::new("Pomodoro", (420.0, 560.0), PomodoroState::default, view)
    };

    let app = App::new(spec).color_scheme(ColorScheme::System);
    let handle = app.handle();

    app.on_ready(move |_| {
        let ticker_handle = handle.clone();
        rune::task::spawn("pomodoro-ticker", move || {
            loop {
                std::thread::sleep(Duration::from_millis(200));
                ticker_handle.update_if(|s, _| s.tick_now());
            }
        })
        .ok();
    })
    .run();
}
