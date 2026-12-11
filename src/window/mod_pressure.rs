use super::{AppWindow, RESTART_MODS_AT};
use gpui::{Context, Window};
use std::time::{Duration, Instant};

impl AppWindow {
    pub(super) fn poll_mod_pressure(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Computing QuickJS memory usage walks the heap. Sample every four seconds.
        if !self.polls.is_multiple_of(10) {
            return;
        }
        let Some(runtime) = &self.runtime else { return };
        if runtime.memory_share() < RESTART_MODS_AT {
            self.pressure_recovery_armed = true;
        } else if self.pressure_recovery_armed
            && self.load_recovery.is_none_or(|last| last.elapsed() >= Duration::from_secs(60))
            && !runtime.has_focused_input(window, cx)
        {
            // Throttle attempts even if allocating a replacement fails.
            self.load_recovery = Some(Instant::now());
            self.restart_mods(window, cx);
        }
    }
}
