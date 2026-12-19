use rune::tok::{self, motion, radius, space, type_};
use rune::{Color, ColorScheme, Cx, El, Spring, TextStyle, Tx, col, el, row, spacer, text};
use rune_kit::{
    Button, ButtonVariant, ControlSize, Kit, Progress, ProgressCircle, RollingText,
    SegmentedControl, Switch,
};

use crate::model::{Phase, PomodoroState};

const RING_SIZE: f32 = 228.0;
const RING_THICKNESS: f32 = 7.0;
const DIGITS_SPRING: Spring = Spring::new(0.28, 0.0);

fn phase_accent(phase: Phase, dark: bool) -> Color {
    match (phase, dark) {
        (Phase::Focus, false) => Color::srgb_u8(0xC8, 0x4B, 0x31),
        (Phase::Focus, true) => Color::srgb_u8(0xE0, 0x68, 0x4E),
        (Phase::ShortBreak, false) => Color::srgb_u8(0x2E, 0x7D, 0x5B),
        (Phase::ShortBreak, true) => Color::srgb_u8(0x4B, 0xAE, 0x82),
        (Phase::LongBreak, false) => Color::srgb_u8(0x35, 0x68, 0x99),
        (Phase::LongBreak, true) => Color::srgb_u8(0x5E, 0x97, 0xCE),
    }
}

pub fn view(s: &PomodoroState, cx: &mut Cx<PomodoroState>) -> El {
    let dark = match s.appearance {
        ColorScheme::System => cx.system_dark(),
        ColorScheme::Light => false,
        ColorScheme::Dark => true,
    };

    let t = tok::theme(dark);
    let accent = phase_accent(s.phase, dark);
    let mut k = Kit::neutral(dark);
    k.c.bg_accent = accent;
    k.c.border_focus = accent;

    if s.compact_mode {
        return build_compact_view(s, &k, accent, t.bg, t.control_off, t.text, t.text_secondary);
    }

    let header = build_header(s, &k, t.text, t.text_secondary);

    let body = if s.settings_open {
        build_settings_view(s, &k, accent, t.card, t.text, t.text_secondary)
    } else {
        build_timer_view(s, &k, accent, t.card, t.control_off, t.text, t.text_secondary)
    };

    col()
        .key("root")
        .role("window")
        .w_full()
        .h_full()
        .padding(24.0)
        .gap(18.0)
        .fill(t.bg)
        .child(header)
        .child(body)
}

fn build_compact_view(
    s: &PomodoroState,
    k: &Kit,
    accent: Color,
    bg: Color,
    track_bg: Color,
    text_primary: Color,
    text_secondary: Color,
) -> El {
    let phase_dot = el()
        .key("compact-phase-dot")
        .size(8.0, 8.0)
        .radius(4.0)
        .fill(accent);

    let pin_btn = Button::new(if s.config.always_on_top { "Pinned" } else { "Pin" })
        .variant(if s.config.always_on_top {
            ButtonVariant::Contrast
        } else {
            ButtonVariant::Ghost
        })
        .control_size(ControlSize::Small)
        .on_press(|s: &mut PomodoroState| s.toggle_always_on_top())
        .build(k)
        .key("compact-pin");

    let expand_btn = Button::new("Full")
        .variant(ButtonVariant::Ghost)
        .control_size(ControlSize::Small)
        .on_press(|s: &mut PomodoroState| s.toggle_compact_mode())
        .build(k)
        .key("compact-expand");

    let top_bar = row()
        .key("compact-header")
        .w_full()
        .center_y()
        .gap(8.0)
        .child(phase_dot)
        .child(
            text(s.phase.label())
                .font(TextStyle::new(13.0, 600.0))
                .color(text_secondary),
        )
        .child(spacer())
        .child(pin_btn)
        .child(expand_btn);

    let time_font = TextStyle::new(34.0, 640.0)
        .lh(38.0)
        .mono()
        .features("'tnum' 1");
    let digits = RollingText::new("compact-digits", s.formatted_time())
        .value(s.remaining_secs as f64)
        .font(time_font)
        .color(text_primary)
        .spring(DIGITS_SPRING)
        .build(k);

    let primary_btn = Button::new(if s.running { "Pause" } else { "Start" })
        .variant(ButtonVariant::Contrast)
        .control_size(ControlSize::Regular)
        .on_press(|s: &mut PomodoroState| s.toggle())
        .build(k)
        .key("compact-start-pause");

    let skip_btn = Button::new("Skip")
        .variant(ButtonVariant::Ghost)
        .control_size(ControlSize::Regular)
        .on_press(|s: &mut PomodoroState| s.skip())
        .build(k)
        .key("compact-skip");

    let main_row = row()
        .key("compact-main")
        .w_full()
        .center_y()
        .gap(8.0)
        .child(digits)
        .child(spacer())
        .child(primary_btn)
        .child(skip_btn);

    let bar = Progress::new(Some(s.progress()))
        .height(5.0)
        .color(accent)
        .track_color(track_bg)
        .label("Pomodorune progress")
        .build(k);

    col()
        .key("root")
        .role("window")
        .w_full()
        .h_full()
        .padding(16.0)
        .gap(12.0)
        .fill(bg)
        .child(top_bar)
        .child(spacer())
        .child(main_row)
        .child(spacer())
        .child(bar)
}

fn build_header(
    s: &PomodoroState,
    k: &Kit,
    text_primary: Color,
    text_secondary: Color,
) -> El {
    let title = col()
        .gap(2.0)
        .child(
            text("Pomodorune")
                .font(TextStyle::new(16.0, 620.0))
                .color(text_primary),
        )
        .child(
            text(if s.settings_open {
                "Timer preferences"
            } else {
                s.phase.label()
            })
            .font(type_::LABEL)
            .color(text_secondary),
        );

    let toggle_label = if s.settings_open { "Done" } else { "Settings" };
    let settings_btn = Button::new(toggle_label)
        .variant(if s.settings_open {
            ButtonVariant::Contrast
        } else {
            ButtonVariant::Ghost
        })
        .control_size(ControlSize::Regular)
        .on_press(|s: &mut PomodoroState| s.settings_open = !s.settings_open)
        .build(k)
        .key("settings-toggle");

    let mut header_row = row()
        .key("header")
        .w_full()
        .center_y()
        .gap(6.0)
        .child(title)
        .child(spacer());

    if !s.settings_open {
        let mini_btn = Button::new("Mini")
            .variant(ButtonVariant::Ghost)
            .control_size(ControlSize::Regular)
            .on_press(|s: &mut PomodoroState| s.toggle_compact_mode())
            .build(k)
            .key("mini-toggle");
        header_row = header_row.child(mini_btn);
    }

    header_row.child(settings_btn)
}

fn build_timer_view(
    s: &PomodoroState,
    k: &Kit,
    accent: Color,
    card_bg: Color,
    track_bg: Color,
    text_primary: Color,
    text_secondary: Color,
) -> El {
    let phase_labels = ["Focus", "Short Break", "Long Break"];
    let mode_picker = SegmentedControl::new(&phase_labels, Some(s.phase.index()))
        .width(None)
        .segment_key(0, "phase-focus")
        .segment_key(1, "phase-short")
        .segment_key(2, "phase-long")
        .on_pick(|s: &mut PomodoroState, idx: usize, _: &mut Tx| {
            s.set_phase(Phase::from_index(idx));
        })
        .build(k)
        .key("phase-picker");

    let progress = s.progress();
    let pct_text = format!("{}%", (progress * 100.0).round() as u32);
    let ring = ProgressCircle::new(progress)
        .size(RING_SIZE)
        .thickness(RING_THICKNESS)
        .color(accent)
        .track_color(track_bg)
        .label("Pomodoro progress")
        .value_text(pct_text)
        .build(k);

    let time_font = TextStyle::new(52.0, 620.0)
        .lh(58.0)
        .mono()
        .features("'tnum' 1");
    let timer_digits = RollingText::new("timer-digits", s.formatted_time())
        .value(s.remaining_secs as f64)
        .font(time_font)
        .color(text_primary)
        .spring(DIGITS_SPRING)
        .build(k);

    let phase_status = text(s.phase.subtitle(s.running, s.just_completed_phase))
        .font(TextStyle::new(12.0, 480.0))
        .color(text_secondary);

    let (done_in_cycle, interval) = s.cycle_progress();
    let mut dots = row().key("cycle-dots").gap(6.0).center_y().mt(4.0);
    for i in 0..interval {
        let filled = i < done_in_cycle
            || (s.phase == Phase::LongBreak && s.completed_focus_sessions > 0);
        dots = dots.child(
            el()
                .key(format!("dot-{i}"))
                .size(7.0, 7.0)
                .radius(3.5)
                .fill(if filled { accent } else { track_bg })
                .motion(motion::SNAPPY),
        );
    }

    let ring_box = el()
        .key("timer-ring-box")
        .size(RING_SIZE, RING_SIZE)
        .child(ring)
        .child(
            col()
                .key("timer-overlay")
                .absolute(0.0, 0.0)
                .size(RING_SIZE, RING_SIZE)
                .center()
                .gap(6.0)
                .child(timer_digits)
                .child(phase_status)
                .child(dots),
        );

    let primary_label = if s.running { "Pause" } else { "Start" };
    let start_pause = Button::new(primary_label)
        .variant(ButtonVariant::Contrast)
        .control_size(ControlSize::ExtraLarge)
        .on_press(|s: &mut PomodoroState| s.toggle())
        .build(k)
        .key("start-pause");

    let reset_btn = Button::new("Reset")
        .variant(ButtonVariant::Neutral)
        .control_size(ControlSize::Large)
        .on_press(|s: &mut PomodoroState| s.reset())
        .build(k)
        .key("reset-btn");

    let skip_btn = Button::new("Skip")
        .variant(ButtonVariant::Ghost)
        .control_size(ControlSize::Large)
        .on_press(|s: &mut PomodoroState| s.skip())
        .build(k)
        .key("skip-btn");

    let controls = row()
        .key("controls")
        .gap(10.0)
        .center_y()
        .child(reset_btn)
        .child(start_pause)
        .child(skip_btn);

    let total_mins = s.total_focus_secs / 60;
    let stats_card = row()
        .key("stats-card")
        .w_full()
        .px(16.0)
        .py(12.0)
        .radius(radius::MD)
        .fill(card_bg)
        .center_y()
        .child(stat_cell(
            "Sessions",
            format!("{}", s.completed_focus_sessions),
            text_primary,
            text_secondary,
        ))
        .child(spacer())
        .child(stat_cell(
            "Focus time",
            format!("{total_mins} min"),
            text_primary,
            text_secondary,
        ))
        .child(spacer())
        .child(stat_cell(
            "Cycle",
            format!("{done_in_cycle}/{interval}"),
            text_primary,
            text_secondary,
        ));

    let shortcut_hint = text("Space Play  ·  R Reset  ·  S Skip  ·  M Mini  ·  T Pin")
        .font(TextStyle::new(11.0, 440.0))
        .color(text_secondary.alpha(0.75));

    col()
        .key("timer-view")
        .w_full()
        .grow(1.0)
        .items_center()
        .gap(16.0)
        .child(mode_picker)
        .child(spacer())
        .child(ring_box)
        .child(controls)
        .child(spacer())
        .child(stats_card)
        .child(shortcut_hint)
}

fn stat_cell(label: &str, value: String, primary: Color, secondary: Color) -> El {
    col()
        .items_center()
        .gap(2.0)
        .child(
            text(value)
                .font(TextStyle::new(15.0, 620.0).features("'tnum' 1"))
                .color(primary),
        )
        .child(text(label).font(TextStyle::new(11.0, 480.0)).color(secondary))
}

fn build_settings_view(
    s: &PomodoroState,
    k: &Kit,
    accent: Color,
    card_bg: Color,
    text_primary: Color,
    text_secondary: Color,
) -> El {
    let durations = col()
        .key("durations-card")
        .w_full()
        .px(16.0)
        .py(14.0)
        .gap(10.0)
        .radius(radius::MD)
        .fill(card_bg)
        .child(
            text("Durations")
                .font(TextStyle::new(12.0, 600.0))
                .color(text_secondary),
        )
        .child(stepper_row(
            k,
            "focus-mins",
            "Focus",
            format!("{} min", s.config.focus_mins),
            text_primary,
            |s| s.adjust_focus_mins(-5),
            |s| s.adjust_focus_mins(5),
        ))
        .child(stepper_row(
            k,
            "short-mins",
            "Short break",
            format!("{} min", s.config.short_break_mins),
            text_primary,
            |s| s.adjust_short_break_mins(-1),
            |s| s.adjust_short_break_mins(1),
        ))
        .child(stepper_row(
            k,
            "long-mins",
            "Long break",
            format!("{} min", s.config.long_break_mins),
            text_primary,
            |s| s.adjust_long_break_mins(-5),
            |s| s.adjust_long_break_mins(5),
        ))
        .child(stepper_row(
            k,
            "interval",
            "Long break after",
            format!("{} sessions", s.config.long_break_interval),
            text_primary,
            |s| s.adjust_long_break_interval(-1),
            |s| s.adjust_long_break_interval(1),
        ));

    let automation = col()
        .key("automation-card")
        .w_full()
        .px(16.0)
        .py(14.0)
        .gap(10.0)
        .radius(radius::MD)
        .fill(card_bg)
        .child(
            text("Alerts & Flow")
                .font(TextStyle::new(12.0, 600.0))
                .color(text_secondary),
        )
        .child(
            row()
                .w_full()
                .center_y()
                .child(
                    text("Notification sound")
                        .font(type_::BODY)
                        .color(text_primary),
                )
                .child(spacer())
                .child(
                    Switch::new(s.config.sound_enabled)
                        .key("sound-enabled")
                        .label("Notification sound")
                        .hide_label()
                        .track_on_color(accent)
                        .on_toggle(|s: &mut PomodoroState| {
                            s.config.sound_enabled = !s.config.sound_enabled;
                            s.persist_settings();
                        })
                        .build(k),
                ),
        )
        .child(
            row()
                .w_full()
                .center_y()
                .child(
                    text("Always on top")
                        .font(type_::BODY)
                        .color(text_primary),
                )
                .child(spacer())
                .child(
                    Switch::new(s.config.always_on_top)
                        .key("always-on-top")
                        .label("Always on top")
                        .hide_label()
                        .track_on_color(accent)
                        .on_toggle(|s: &mut PomodoroState| {
                            s.toggle_always_on_top();
                        })
                        .build(k),
                ),
        )
        .child(
            row()
                .w_full()
                .center_y()
                .child(
                    text("Auto-start breaks")
                        .font(type_::BODY)
                        .color(text_primary),
                )
                .child(spacer())
                .child(
                    Switch::new(s.config.auto_start_breaks)
                        .key("auto-breaks")
                        .label("Auto-start breaks")
                        .hide_label()
                        .track_on_color(accent)
                        .on_toggle(|s: &mut PomodoroState| {
                            s.config.auto_start_breaks = !s.config.auto_start_breaks;
                            s.persist_settings();
                        })
                        .build(k),
                ),
        )
        .child(
            row()
                .w_full()
                .center_y()
                .child(
                    text("Auto-start focus")
                        .font(type_::BODY)
                        .color(text_primary),
                )
                .child(spacer())
                .child(
                    Switch::new(s.config.auto_start_focus)
                        .key("auto-focus")
                        .label("Auto-start focus")
                        .hide_label()
                        .track_on_color(accent)
                        .on_toggle(|s: &mut PomodoroState| {
                            s.config.auto_start_focus = !s.config.auto_start_focus;
                            s.persist_settings();
                        })
                        .build(k),
                ),
        );

    let scheme_idx = match s.appearance {
        ColorScheme::System => 0,
        ColorScheme::Light => 1,
        ColorScheme::Dark => 2,
    };
    let appearance = row()
        .key("appearance-card")
        .w_full()
        .px(16.0)
        .py(12.0)
        .radius(radius::MD)
        .fill(card_bg)
        .center_y()
        .child(text("Theme").font(type_::BODY).color(text_primary))
        .child(spacer())
        .child(
            SegmentedControl::new(&["System", "Light", "Dark"], Some(scheme_idx))
                .on_pick(|s: &mut PomodoroState, idx: usize, tx: &mut Tx| {
                    let scheme = match idx {
                        1 => ColorScheme::Light,
                        2 => ColorScheme::Dark,
                        _ => ColorScheme::System,
                    };
                    s.appearance = scheme;
                    s.persist_settings();
                    tx.set_color_scheme(scheme);
                    tx.color_motion(motion::CALM);
                })
                .build(k)
                .key("theme-picker"),
        );

    col()
        .key("settings-view")
        .w_full()
        .grow(1.0)
        .gap(space::S3)
        .child(durations)
        .child(automation)
        .child(appearance)
}

fn stepper_row(
    k: &Kit,
    key_prefix: &str,
    label: &str,
    value: String,
    text_primary: Color,
    on_dec: fn(&mut PomodoroState),
    on_inc: fn(&mut PomodoroState),
) -> El {
    let dec = Button::new("-")
        .variant(ButtonVariant::Neutral)
        .control_size(ControlSize::Small)
        .on_press(on_dec)
        .build(k)
        .key(format!("{key_prefix}-dec"));

    let inc = Button::new("+")
        .variant(ButtonVariant::Neutral)
        .control_size(ControlSize::Small)
        .on_press(on_inc)
        .build(k)
        .key(format!("{key_prefix}-inc"));

    let val = text(value)
        .font(TextStyle::new(13.0, 560.0).features("'tnum' 1"))
        .color(text_primary);

    row()
        .w_full()
        .center_y()
        .gap(8.0)
        .child(text(label).font(type_::BODY).color(text_primary))
        .child(spacer())
        .child(dec)
        .child(row().w(74.0).justify_center().child(val))
        .child(inc)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime};

    #[test]
    fn start_button_toggles_running_and_phase_picker_switches_mode() {
        let mut rt = Runtime::new(
            PomodoroState::default(),
            view,
            (420.0, 580.0),
            Env { system_dark: true, scale: 2.0 },
        );
        rt.frame(0.0);
        assert!(!rt.state.running);

        let (x, y) = rt.find("start-pause").expect("start-pause button");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        assert!(rt.state.running);

        let (sx, sy) = rt.find("phase-short").expect("short break segment");
        rt.pointer_down(sx, sy);
        rt.pointer_up(sx, sy);
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.phase, Phase::ShortBreak);
        assert_eq!(rt.state.formatted_time(), "05:00");
        assert!(!rt.state.running);
    }

    #[test]
    fn settings_toggle_opens_and_adjusts_focus_duration() {
        let mut rt = Runtime::new(
            PomodoroState::default(),
            view,
            (420.0, 580.0),
            Env { system_dark: false, scale: 1.0 },
        );
        rt.frame(0.0);

        let (x, y) = rt.find("settings-toggle").expect("settings toggle");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        assert!(rt.state.settings_open);

        let (ix, iy) = rt.find("focus-mins-inc").expect("focus increment");
        rt.pointer_down(ix, iy);
        rt.pointer_up(ix, iy);
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.config.focus_mins, 30);
        assert_eq!(rt.state.formatted_time(), "30:00");
    }
}
