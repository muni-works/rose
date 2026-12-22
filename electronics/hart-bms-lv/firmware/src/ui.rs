use crate::FaultFlags;

/// Hold duration on `SW1` required to enter BQ76952 ship mode (`SHUTDOWN`).
pub const SHIP_HOLD_MS: u32 = 3000;
/// Duration the 4-LED SoC bar remains lit after a short `SW1` tap.
pub const DISPLAY_HOLD_MS: u32 = 3000;

/// Side-effect requested by the UI state machine.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum UiAction {
    None,
    EnterShipMode,
}

/// Output state of the 4 edge-mounted fuel-gauge LEDs (`D8`, `D10`, `D11`, `D12` on GPIO11..GPIO14).
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq)]
pub struct LedBar {
    pub leds: [bool; 4],
}

/// 1-button (`SW1` / `BTN_SENSE`) + 4-LED fuel-gauge UX state machine.
#[derive(Copy, Clone, Debug)]
pub struct PackUi {
    btn_pressed: bool,
    press_start_ms: u32,
    ship_triggered: bool,
    display_until_ms: u32,
    started: bool,
}

impl PackUi {
    pub const fn new() -> Self {
        Self {
            btn_pressed: false,
            press_start_ms: 0,
            ship_triggered: false,
            display_until_ms: 0,
            started: false,
        }
    }

    /// Step the UI at `now_ms`.
    /// - Short tap (`< 3000 ms`): shows 4-LED SoC bar for 3 s.
    /// - Long hold (`>= 3000 ms`): requests `UiAction::EnterShipMode`.
    /// - Active fault: blinks `D8` with a fault-specific count (`OVP=1`, `UVP=2`, `OCD/SCD=3`, `OTP=4`,
    ///   dead cell, replace the pack `=5`).
    pub fn step(
        &mut self,
        now_ms: u32,
        btn_down: bool,
        soc_pct: u8,
        charging: bool,
        faults: FaultFlags,
    ) -> (LedBar, UiAction) {
        let mut action = UiAction::None;
        let first_step = !core::mem::replace(&mut self.started, true);

        if btn_down && !self.btn_pressed {
            self.btn_pressed = true;
            self.press_start_ms = now_ms;
            // A button already down at the start is the press that woke the pack: holding it doesn't switch it off again.
            self.ship_triggered = first_step;
            self.display_until_ms = now_ms.saturating_add(DISPLAY_HOLD_MS);
        } else if btn_down && self.btn_pressed {
            let held_ms = now_ms.saturating_sub(self.press_start_ms);
            if held_ms >= SHIP_HOLD_MS && !self.ship_triggered {
                self.ship_triggered = true;
                action = UiAction::EnterShipMode;
            }
        } else if !btn_down && self.btn_pressed {
            self.btn_pressed = false;
            if !self.ship_triggered {
                self.display_until_ms = now_ms.saturating_add(DISPLAY_HOLD_MS);
            }
        }

        // Fault blink code takes priority while display is active or fault is latched
        if !faults.is_empty() {
            let blinks = if faults.contains(FaultFlags::DEAD_CELL) {
                5u32
            } else if faults.contains(FaultFlags::OVP) || faults.contains(FaultFlags::PF_FUSE) {
                1
            } else if faults.contains(FaultFlags::UVP) {
                2
            } else if faults.contains(FaultFlags::SCD)
                || faults.contains(FaultFlags::OCD1)
                || faults.contains(FaultFlags::OCD2)
                || faults.contains(FaultFlags::OCD3)
                || faults.contains(FaultFlags::OCC)
            {
                3
            } else {
                4
            };
            // 200 ms ON / 200 ms OFF per blink, then 800 ms pause
            let period_ms = blinks * 400 + 800;
            let phase = now_ms % period_ms;
            let on = phase < blinks * 400 && (phase % 400) < 200;
            return (LedBar { leds: [on, false, false, false] }, action);
        }

        let show_bar = charging || self.btn_pressed || now_ms < self.display_until_ms;
        if !show_bar {
            return (LedBar::default(), action);
        }

        let mut bar = [
            soc_pct >= 10,
            soc_pct >= 35,
            soc_pct >= 60,
            soc_pct >= 85,
        ];
        // While charging, blink the highest active/next LED at 1 Hz
        if charging && (now_ms / 500) % 2 == 0 {
            let idx = if soc_pct < 35 {
                0
            } else if soc_pct < 60 {
                1
            } else if soc_pct < 85 {
                2
            } else {
                3
            };
            bar[idx] = !bar[idx];
        }
        (LedBar { leds: bar }, action)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_tap_shows_4led_soc_and_long_hold_enters_ship_mode() {
        let mut ui = PackUi::new();
        // Idle -> all LEDs off
        let (bar, act) = ui.step(100, false, 72, false, FaultFlags::NONE);
        assert_eq!(bar.leds, [false, false, false, false]);
        assert_eq!(act, UiAction::None);

        // Short tap at t = 200..350 ms -> 72% lights 3 LEDs
        let (bar, act) = ui.step(200, true, 72, false, FaultFlags::NONE);
        assert_eq!(bar.leds, [true, true, true, false]);
        assert_eq!(act, UiAction::None);
        let (bar, _) = ui.step(350, false, 72, false, FaultFlags::NONE);
        assert_eq!(bar.leds, [true, true, true, false]);

        // After 3 s display timeout -> off
        let (bar, _) = ui.step(3500, false, 72, false, FaultFlags::NONE);
        assert_eq!(bar.leds, [false, false, false, false]);

        // Long hold >= 3000 ms -> triggers ship mode once
        ui.step(5000, true, 72, false, FaultFlags::NONE);
        let (_, act) = ui.step(8000, true, 72, false, FaultFlags::NONE);
        assert_eq!(act, UiAction::EnterShipMode);
        let (_, act2) = ui.step(8500, true, 72, false, FaultFlags::NONE);
        assert_eq!(act2, UiAction::None);
    }
}
