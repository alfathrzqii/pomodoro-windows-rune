use std::time::Instant;

use rune::ColorScheme;

use crate::storage::{self, DailyStats, SavedSettings};

/// Active timer phase in the Pomodoro cycle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Focus,
    ShortBreak,
    LongBreak,
}

impl Phase {
    pub fn index(self) -> usize {
        match self {
            Phase::Focus => 0,
            Phase::ShortBreak => 1,
            Phase::LongBreak => 2,
        }
    }

    pub fn from_index(idx: usize) -> Self {
        match idx {
            1 => Phase::ShortBreak,
            2 => Phase::LongBreak,
            _ => Phase::Focus,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Phase::Focus => "Focus",
            Phase::ShortBreak => "Short Break",
            Phase::LongBreak => "Long Break",
        }
    }

    pub fn subtitle(self, running: bool, completed_phase: bool) -> &'static str {
        if completed_phase {
            return match self {
                Phase::Focus => "Back to focus",
                Phase::ShortBreak => "Time for a break",
                Phase::LongBreak => "Cycle complete",
            };
        }
        if running {
            match self {
                Phase::Focus => "Stay in flow",
                Phase::ShortBreak => "Take a breather",
                Phase::LongBreak => "Recharge deeply",
            }
        } else {
            match self {
                Phase::Focus => "Ready to focus",
                Phase::ShortBreak => "Short break",
                Phase::LongBreak => "Long break",
            }
        }
    }

    pub fn completion_notification(self) -> (&'static str, &'static str) {
        match self {
            Phase::ShortBreak => (
                "Focus session complete",
                "Nice work. Take a short break to reset.",
            ),
            Phase::LongBreak => (
                "Pomodoro cycle complete",
                "You finished a full cycle. Enjoy a long break.",
            ),
            Phase::Focus => (
                "Break is over",
                "Ready to jump into your next focus session.",
            ),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PomodoroConfig {
    pub focus_mins: u32,
    pub short_break_mins: u32,
    pub long_break_mins: u32,
    pub long_break_interval: u32,
    pub auto_start_breaks: bool,
    pub auto_start_focus: bool,
    pub sound_enabled: bool,
    pub always_on_top: bool,
}

impl Default for PomodoroConfig {
    fn default() -> Self {
        Self {
            focus_mins: 25,
            short_break_mins: 5,
            long_break_mins: 15,
            long_break_interval: 4,
            auto_start_breaks: false,
            auto_start_focus: false,
            sound_enabled: true,
            always_on_top: false,
        }
    }
}

impl PomodoroConfig {
    pub fn duration_secs(self, phase: Phase) -> u32 {
        let mins = match phase {
            Phase::Focus => self.focus_mins,
            Phase::ShortBreak => self.short_break_mins,
            Phase::LongBreak => self.long_break_mins,
        };
        mins.max(1) * 60
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TickResult {
    pub changed: bool,
    pub completed_next_phase: Option<Phase>,
}

pub struct PomodoroState {
    pub phase: Phase,
    pub config: PomodoroConfig,
    pub remaining_secs: u32,
    pub running: bool,
    pub completed_focus_sessions: u32,
    pub total_focus_secs: u32,
    pub just_completed_phase: bool,
    pub settings_open: bool,
    pub compact_mode: bool,
    pub appearance: ColorScheme,
    last_tick: Option<Instant>,
    accum_ms: u128,
}

impl Default for PomodoroState {
    fn default() -> Self {
        Self::from_saved(SavedSettings::default())
    }
}

impl PomodoroState {
    pub fn from_saved(saved: SavedSettings) -> Self {
        Self::from_saved_with_stats(saved, DailyStats::default())
    }

    pub fn from_saved_with_stats(saved: SavedSettings, stats: DailyStats) -> Self {
        let phase = Phase::Focus;
        Self {
            phase,
            remaining_secs: saved.config.duration_secs(phase),
            config: saved.config,
            running: false,
            completed_focus_sessions: stats.completed_focus_sessions,
            total_focus_secs: stats.total_focus_secs,
            just_completed_phase: false,
            settings_open: false,
            compact_mode: false,
            appearance: saved.appearance,
            last_tick: None,
            accum_ms: 0,
        }
    }

    pub fn load() -> Self {
        Self::from_saved_with_stats(storage::load(), storage::load_today_stats())
    }

    pub fn persist_settings(&self) {
        storage::save(SavedSettings {
            config: self.config,
            appearance: self.appearance,
        });
    }

    pub fn persist_stats(&self) {
        storage::save_today_stats(self.completed_focus_sessions, self.total_focus_secs);
    }

    pub fn toggle_always_on_top(&mut self) {
        self.config.always_on_top = !self.config.always_on_top;
        self.persist_settings();
    }

    pub fn toggle_compact_mode(&mut self) {
        self.compact_mode = !self.compact_mode;
        if self.compact_mode {
            self.settings_open = false;
        }
    }

    pub fn total_secs_for_current_phase(&self) -> u32 {
        self.config.duration_secs(self.phase)
    }

    /// Returns elapsed fraction in `0.0..=1.0` for the progress ring.
    pub fn progress(&self) -> f32 {
        let total = self.total_secs_for_current_phase().max(1);
        let elapsed = total.saturating_sub(self.remaining_secs);
        (elapsed as f32 / total as f32).clamp(0.0, 1.0)
    }

    pub fn is_mid_session_paused(&self) -> bool {
        !self.running && self.remaining_secs < self.total_secs_for_current_phase()
    }

    pub fn formatted_time(&self) -> String {
        let mins = self.remaining_secs / 60;
        let secs = self.remaining_secs % 60;
        format!("{mins:02}:{secs:02}")
    }

    pub fn cycle_progress(&self) -> (u32, u32) {
        let interval = self.config.long_break_interval.max(1);
        let in_cycle = self.completed_focus_sessions % interval;
        (in_cycle, interval)
    }

    pub fn toggle(&mut self) {
        self.just_completed_phase = false;
        self.running = !self.running;
        if self.running {
            self.last_tick = Some(Instant::now());
        } else {
            self.last_tick = None;
            self.accum_ms = 0;
        }
    }

    pub fn reset(&mut self) {
        self.running = false;
        self.just_completed_phase = false;
        self.last_tick = None;
        self.accum_ms = 0;
        self.remaining_secs = self.config.duration_secs(self.phase);
    }

    pub fn set_phase(&mut self, phase: Phase) {
        self.phase = phase;
        self.reset();
    }

    pub fn skip(&mut self) {
        self.advance_phase(false);
    }

    /// Wall-clock tick called from the background worker.
    pub fn tick_now(&mut self) -> TickResult {
        if !self.running {
            return TickResult::default();
        }
        let now = Instant::now();
        let prev = match self.last_tick {
            Some(t) => t,
            None => {
                self.last_tick = Some(now);
                return TickResult::default();
            }
        };
        self.last_tick = Some(now);
        self.accum_ms += now.duration_since(prev).as_millis();
        if self.accum_ms < 1000 {
            return TickResult::default();
        }
        let elapsed_secs = (self.accum_ms / 1000) as u32;
        self.accum_ms %= 1000;
        self.advance_by_secs(elapsed_secs)
    }

    /// Deterministic countdown step for both wall-clock ticking and unit tests.
    pub fn advance_by_secs(&mut self, secs: u32) -> TickResult {
        if !self.running || secs == 0 {
            return TickResult::default();
        }
        if self.phase == Phase::Focus {
            let counted = secs.min(self.remaining_secs);
            self.total_focus_secs = self.total_focus_secs.saturating_add(counted);
        }
        if secs >= self.remaining_secs {
            self.remaining_secs = 0;
            self.advance_phase(true);
            return TickResult {
                changed: true,
                completed_next_phase: Some(self.phase),
            };
        }
        self.remaining_secs -= secs;
        TickResult {
            changed: true,
            completed_next_phase: None,
        }
    }

    fn advance_phase(&mut self, completed_naturally: bool) {
        let next_phase = match self.phase {
            Phase::Focus => {
                if completed_naturally {
                    self.completed_focus_sessions = self.completed_focus_sessions.saturating_add(1);
                }
                let interval = self.config.long_break_interval.max(1);
                if completed_naturally && self.completed_focus_sessions % interval == 0 {
                    Phase::LongBreak
                } else {
                    Phase::ShortBreak
                }
            }
            Phase::ShortBreak | Phase::LongBreak => Phase::Focus,
        };

        self.phase = next_phase;
        self.remaining_secs = self.config.duration_secs(next_phase);
        self.accum_ms = 0;
        self.just_completed_phase = completed_naturally;

        let should_auto_start = completed_naturally
            && match next_phase {
                Phase::Focus => self.config.auto_start_focus,
                Phase::ShortBreak | Phase::LongBreak => self.config.auto_start_breaks,
            };

        self.running = should_auto_start;
        self.last_tick = if should_auto_start { Some(Instant::now()) } else { None };
    }

    pub fn adjust_focus_mins(&mut self, delta: i32) {
        let next = (self.config.focus_mins as i32 + delta).clamp(5, 90) as u32;
        self.config.focus_mins = next;
        if self.phase == Phase::Focus && !self.running {
            self.remaining_secs = self.config.duration_secs(Phase::Focus);
        }
        self.persist_settings();
    }

    pub fn adjust_short_break_mins(&mut self, delta: i32) {
        let next = (self.config.short_break_mins as i32 + delta).clamp(1, 30) as u32;
        self.config.short_break_mins = next;
        if self.phase == Phase::ShortBreak && !self.running {
            self.remaining_secs = self.config.duration_secs(Phase::ShortBreak);
        }
        self.persist_settings();
    }

    pub fn adjust_long_break_mins(&mut self, delta: i32) {
        let next = (self.config.long_break_mins as i32 + delta).clamp(5, 60) as u32;
        self.config.long_break_mins = next;
        if self.phase == Phase::LongBreak && !self.running {
            self.remaining_secs = self.config.duration_secs(Phase::LongBreak);
        }
        self.persist_settings();
    }

    pub fn adjust_long_break_interval(&mut self, delta: i32) {
        let next = (self.config.long_break_interval as i32 + delta).clamp(2, 8) as u32;
        self.config.long_break_interval = next;
        self.persist_settings();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_starts_at_25_minute_focus() {
        let s = PomodoroState::default();
        assert_eq!(s.phase, Phase::Focus);
        assert_eq!(s.formatted_time(), "25:00");
        assert!(!s.running);
        assert_eq!(s.progress(), 0.0);
        assert!(s.config.sound_enabled);
    }

    #[test]
    fn focus_completion_transitions_to_short_and_long_break() {
        let mut s = PomodoroState::default();
        s.config.focus_mins = 1;
        s.config.long_break_interval = 2;
        s.reset();

        // Session 1 -> Short Break
        s.toggle();
        let tick = s.advance_by_secs(60);
        assert!(tick.changed);
        assert_eq!(tick.completed_next_phase, Some(Phase::ShortBreak));
        assert_eq!(s.completed_focus_sessions, 1);
        assert_eq!(s.phase, Phase::ShortBreak);
        assert!(s.just_completed_phase);
        assert!(!s.running);

        // Switch back to Focus -> Session 2 -> Long Break
        s.set_phase(Phase::Focus);
        s.toggle();
        let tick2 = s.advance_by_secs(60);
        assert_eq!(tick2.completed_next_phase, Some(Phase::LongBreak));
        assert_eq!(s.completed_focus_sessions, 2);
        assert_eq!(s.phase, Phase::LongBreak);
        assert_eq!(s.total_focus_secs, 120);
    }

    #[test]
    fn auto_start_breaks_keeps_timer_running() {
        let mut s = PomodoroState::default();
        s.config.focus_mins = 1;
        s.config.auto_start_breaks = true;
        s.reset();
        s.toggle();
        let tick = s.advance_by_secs(60);
        assert_eq!(tick.completed_next_phase, Some(Phase::ShortBreak));
        assert_eq!(s.phase, Phase::ShortBreak);
        assert!(s.running);
    }
}
