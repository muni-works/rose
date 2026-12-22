//! Integrated `hart-bms-lv` main BMS controller wiring `BQ76952`, optional `BQ25713`,
//! `FaultRecorder`, `FlightLogStore`, `RintEstimator`, `PackUi`, and `PACK_HDQ`/I2C telemetry.

use crate::board::{PackProfile, PackVariant};
use crate::bq25713::Bq25713;
use crate::bq76952::Bq76952;
use crate::hal::{BoardIo, BusError, I2cBus, NorFlash};
use crate::hdq::TelemetryFrame;
use crate::recorder::FaultRecorder;
use crate::rint::RintEstimator;
use crate::ui::{PackUi, UiAction};
use crate::{BmsSample, FaultFlags};
use crate::w25q32::FlightLogStore;

/// Refresh the `BQ25713` 175 s watchdog, and re-check both chips' settings, every 10 s.
pub const CHARGER_WATCHDOG_PERIOD_MS: u32 = 10_000;
/// Wait between attempts to set up the pack chip again after it lost its settings.
pub const RECONFIGURE_PERIOD_MS: u32 = 1_000;
/// Every charging condition must hold this long before the charger starts.
pub const CHARGE_SETTLE_MS: u32 = 1_000;

// Charging limits for the cells. Our own, deliberately conservative choices.
/// A cell below this is treated as damaged: no charging until the firmware restarts.
pub const CELL_REFUSE_MV: u16 = 2_000;
/// Below this, charge at `LOW_CELL_CHARGE_MA` only.
pub const CELL_LOW_MV: u16 = 3_000;
pub const LOW_CELL_CHARGE_MA: u16 = 256;
/// The charger only sees the total, so stop on the highest cell here, and start again below the second value.
pub const CELL_STOP_MV: u16 = 4_170;
pub const CELL_RESTART_MV: u16 = 4_100;
/// Cell temperature window in 0.1 degC: stop outside the first, start inside the second.
pub const CHARGE_TEMP_DC: (i16, i16) = (0, 450);
pub const CHARGE_START_TEMP_DC: (i16, i16) = (50, 400);

/// Warn from the first until below the second, in 0.1 degC. The chip cuts off by itself at 57 (cells) and 80 (FETs).
pub const CELL_HOT_DC: (i16, i16) = (520, 490);
pub const FET_HOT_DC: (i16, i16) = (700, 650);
/// The chip's own temperature, in case the FET sensor came off and reads cold. The chip cuts off at 85.
pub const DIE_HOT_DC: (i16, i16) = (750, 700);
/// A reading outside this is a missing or shorted sensor, in 0.1 degC.
pub const SENSOR_RANGE_DC: (i16, i16) = (-300, 1_200);
/// A temperature warning needs this long, so one odd reading can't shut the head down.
pub const TEMP_WARN_MS: u32 = 1_000;

/// Below this for `CELL_EMPTY_MS` with no adapter, the pack switches itself off:
/// its own electronics would otherwise drain the cell below `CELL_REFUSE_MV`.
pub const CELL_EMPTY_MV: u16 = 2_800;
pub const CELL_EMPTY_MS: u32 = 10_000;
/// A button press between these clears a latched trip, on release. Longer is ship mode.
pub const RESET_PRESS_MS: (u32, u32) = (30, 3_000);
/// Undervoltage and discharge overcurrent don't block charging: a charge is how the pack recovers.
const CHARGE_BLOCKERS: FaultFlags = FaultFlags::OVP
    .union(FaultFlags::SCD)
    .union(FaultFlags::OTP)
    .union(FaultFlags::UTP)
    .union(FaultFlags::PF_FUSE)
    .union(FaultFlags::OCC)
    .union(FaultFlags::OTD)
    .union(FaultFlags::HOT)
    .union(FaultFlags::TEMP_SENSOR);
const LATCHED_TRIPS: FaultFlags =
    FaultFlags::SCD.union(FaultFlags::OCD1).union(FaultFlags::OCD2).union(FaultFlags::OCD3);

/// Emit telemetry frame every 100 ms (10 Hz) on `PACK_HDQ` / `J5` I2C shadow registers.
pub const TELEMETRY_PERIOD_MS: u32 = 100;

/// Status returned from one 1 ms controller tick.
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq)]
pub struct TickReport {
    pub sample: BmsSample,
    pub fault_log_flushed_slot: Option<usize>,
    pub ship_mode_entered: bool,
    pub telemetry_published: bool,
}

/// Whether `cond` has held for `TEMP_WARN_MS`.
fn held(since: &mut Option<u32>, now_ms: u32, cond: bool) -> bool {
    if !cond {
        *since = None;
        return false;
    }
    now_ms.wrapping_sub(*since.get_or_insert(now_ms)) >= TEMP_WARN_MS
}

/// Top-level `no_std` state machine for `hart-bms-lv` (`Head3S` and `Mini2S`).
pub struct BmsController {
    profile: PackProfile,
    afe: Bq76952,
    charger: Option<Bq25713>,
    recorder: FaultRecorder<100, 20>,
    flash_log: FlightLogStore,
    rint: RintEstimator,
    ui: PackUi,
    last_wdog_ms: u32,
    last_telem_ms: u32,
    soc_pct: u8,
    /// The pack chip holds every setting, as read back.
    afe_ready: bool,
    last_setup_ms: u32,
    last_verify_ms: u32,
    /// Contact with the pack chip was lost: confirm its settings before charging again.
    recheck: bool,
    /// Current last confirmed in the charger.
    charging_ma: u16,
    /// Since when every charging condition has held.
    charge_ok_since: Option<u32>,
    cell_low_since: Option<u32>,
    /// A cell was deeply discharged. Cleared only by a restart.
    cell_refused: bool,
    cell_empty_since: Option<u32>,
    /// Since when the cells or FETs, and a sensor, have read wrong.
    hot_since: Option<u32>,
    sensor_bad_since: Option<u32>,
    /// Start of a button press that began with a trip latched.
    reset_press: Option<u32>,
    btn_was_down: bool,
}

impl BmsController {
    pub const fn new(variant: PackVariant) -> Self {
        let profile = PackProfile::for_variant(variant);
        Self {
            afe: Bq76952::new(&profile),
            charger: Bq25713::from_profile(&profile),
            profile,
            recorder: FaultRecorder::new(),
            flash_log: FlightLogStore::new(),
            rint: RintEstimator::new(),
            ui: PackUi::new(),
            last_wdog_ms: 0,
            last_telem_ms: 0,
            soc_pct: 100,
            afe_ready: false,
            last_setup_ms: 0,
            last_verify_ms: 0,
            recheck: false,
            charging_ma: 0,
            charge_ok_since: None,
            cell_low_since: None,
            cell_refused: false,
            cell_empty_since: None,
            hot_since: None,
            sensor_bad_since: None,
            reset_press: None,
            btn_was_down: false,
        }
    }

    #[inline]
    pub const fn profile(&self) -> &PackProfile {
        &self.profile
    }

    #[inline]
    pub const fn flash_log(&self) -> &FlightLogStore {
        &self.flash_log
    }

    /// Hardware bring-up: set up `BQ76952`, and `BQ25713` on `head`. Never starts a charge: `tick_1ms` does,
    /// after its checks. If the pack chip can't be confirmed, its FETs stay off and `tick_1ms` tries again.
    pub fn init<B: I2cBus>(&mut self, bus: &mut B) -> Result<(), BusError> {
        // The charger first: it may still be running from before a firmware restart.
        let charger = self.charger.map_or(Ok(()), |chg| chg.init(bus));
        self.afe_ready = false;
        self.afe.configure(bus, &self.profile)?;
        self.afe_ready = true;
        charger
    }

    /// Charge current this sample allows, or 0.
    fn allowed_charge_ma(&self, s: &BmsSample) -> u16 {
        let cells = &s.cell_mv[..self.profile.series_cells as usize];
        let min = cells.iter().copied().min().unwrap_or(0);
        let max = cells.iter().copied().max().unwrap_or(u16::MAX);
        let (stop_mv, temp) = if self.charging_ma > 0 {
            (CELL_STOP_MV, CHARGE_TEMP_DC)
        } else {
            (CELL_RESTART_MV, CHARGE_START_TEMP_DC)
        };
        let ok = self.afe_ready
            && !self.recheck
            && !self.cell_refused
            && !s.faults.intersects(CHARGE_BLOCKERS)
            && min >= CELL_REFUSE_MV
            && max < stop_mv
            && (temp.0..=temp.1).contains(&s.temp_dc[0]);
        if !ok {
            return 0;
        }
        if min < CELL_LOW_MV { LOW_CELL_CHARGE_MA } else { self.profile.charger_ibat_ma.unwrap_or(0) }
    }

    /// Confirm the pack chip's settings every 10 s, and set it up again if it lost them.
    /// Only a wrong setting causes that, not a bus error: setting up switches the FETs, and so the head, off.
    fn keep_afe_ready<B: I2cBus>(&mut self, now_ms: u32, bus: &mut B) {
        if self.afe_ready && (self.recheck || now_ms.wrapping_sub(self.last_verify_ms) >= CHARGER_WATCHDOG_PERIOD_MS) {
            match self.afe.verify(bus, &self.profile) {
                Ok(()) => {
                    self.recheck = false;
                    self.last_verify_ms = now_ms;
                }
                Err(BusError::InvalidResponse) => self.afe_ready = false,
                Err(_) => self.recheck = true,
            }
        }
        if self.afe_ready || now_ms.wrapping_sub(self.last_setup_ms) < RECONFIGURE_PERIOD_MS {
            return;
        }
        self.last_setup_ms = now_ms;
        self.afe_ready = self.afe.configure(bus, &self.profile).is_ok();
        self.recheck = false;
    }

    /// Start, refresh or stop the charger. `s` is `None` when the pack chip couldn't be read.
    fn run_charger<B: I2cBus>(&mut self, now_ms: u32, bus: &mut B, s: Option<&BmsSample>) {
        let Some(chg) = self.charger else { return };

        let cells = self.profile.series_cells as usize;
        if s.is_some_and(|s| s.cell_mv[..cells].iter().any(|&c| c < CELL_REFUSE_MV)) {
            let since = *self.cell_low_since.get_or_insert(now_ms);
            self.cell_refused |= now_ms.wrapping_sub(since) >= CHARGE_SETTLE_MS;
        } else {
            self.cell_low_since = None;
        }

        let mut want = s.map_or(0, |s| self.allowed_charge_ma(s));
        if want == 0 {
            self.charge_ok_since = None;
        } else {
            let since = *self.charge_ok_since.get_or_insert(now_ms);
            if now_ms.wrapping_sub(since) < CHARGE_SETTLE_MS {
                want = 0;
            }
        }

        let due = now_ms.wrapping_sub(self.last_wdog_ms) >= CHARGER_WATCHDOG_PERIOD_MS;
        if want == 0 {
            // While a charge runs, a failed stop is tried again on the next tick.
            if (self.charging_ma > 0 || due) && chg.hold_off(bus).is_ok() {
                self.charging_ma = 0;
            }
            if due {
                self.last_wdog_ms = now_ms;
            }
            return;
        }
        if want == self.charging_ma && !due {
            return;
        }
        self.last_wdog_ms = now_ms;
        if chg.charge(bus, want).is_ok() {
            self.charging_ma = want;
            return;
        }
        // Unknown state: treat it as charging until a stop is confirmed.
        self.charge_ok_since = None;
        self.charging_ma = if chg.stop(bus).is_ok() { 0 } else { want };
    }

    /// A short press, started after the trip, clears it on release. Nothing else in the firmware does.
    fn reset_on_press<B: I2cBus>(&mut self, now_ms: u32, bus: &mut B, down: bool, faults: FaultFlags) -> Result<(), BusError> {
        let was_down = core::mem::replace(&mut self.btn_was_down, down);
        if down {
            if !was_down && faults.intersects(LATCHED_TRIPS) {
                self.reset_press = Some(now_ms);
            }
            return Ok(());
        }
        let Some(start) = self.reset_press.take() else { return Ok(()) };
        if (RESET_PRESS_MS.0..RESET_PRESS_MS.1).contains(&now_ms.wrapping_sub(start)) {
            self.afe.clear_trip(bus)?;
        }
        Ok(())
    }

    /// Temperature warnings for the head. Only warnings: the chip does the cutting off, with or without this firmware.
    fn temp_warnings(&mut self, now_ms: u32, temp_dc: [i16; 2], die_dc: i16) -> FaultFlags {
        let bad = |t: i16| !(SENSOR_RANGE_DC.0..=SENSOR_RANGE_DC.1).contains(&t);
        let was_hot = self.hot_since.is_some_and(|t| now_ms.wrapping_sub(t) >= TEMP_WARN_MS);
        let hot = |t: i16, (on, off): (i16, i16)| !bad(t) && t >= if was_hot { off } else { on };
        let is_hot = hot(temp_dc[0], CELL_HOT_DC) || hot(temp_dc[1], FET_HOT_DC) || hot(die_dc, DIE_HOT_DC);

        let mut f = FaultFlags::NONE;
        if held(&mut self.hot_since, now_ms, is_hot) {
            f = f.union(FaultFlags::HOT);
        }
        if held(&mut self.sensor_bad_since, now_ms, temp_dc.into_iter().any(bad)) {
            f = f.union(FaultFlags::TEMP_SENSOR);
        }
        f
    }

    /// Whether a cell has been empty, with no adapter to charge it, for `CELL_EMPTY_MS`.
    fn is_empty_pack(&mut self, s: &BmsSample, adapter: bool) -> bool {
        let cells = &s.cell_mv[..self.profile.series_cells as usize];
        if adapter || cells.iter().all(|&c| c >= CELL_EMPTY_MV) {
            self.cell_empty_since = None;
            return false;
        }
        let since = *self.cell_empty_since.get_or_insert(s.tick_ms);
        s.tick_ms.wrapping_sub(since) >= CELL_EMPTY_MS
    }

    /// Estimate pack SoC (0..100%) from minimum active cell voltage (3.0..4.15 V on `head`, 3.5..4.15 V on `mini`).
    fn estimate_soc(&self, cell_mv: [u16; 3]) -> u8 {
        let active = self.profile.series_cells as usize;
        let mut min_mv = u16::MAX;
        for &v in &cell_mv[..active] {
            if v < min_mv {
                min_mv = v;
            }
        }
        if min_mv <= self.profile.cell_uvp_mv {
            return 0;
        }
        if min_mv >= self.profile.cell_full_mv {
            return 100;
        }
        let span = (self.profile.cell_full_mv - self.profile.cell_uvp_mv) as u32;
        (((min_mv - self.profile.cell_uvp_mv) as u32 * 100) / span) as u8
    }

    /// Advance the BMS by one 1 ms tick.
    pub fn tick_1ms<B: I2cBus, F: NorFlash, IO: BoardIo>(
        &mut self,
        now_ms: u32,
        bus: &mut B,
        flash: &mut F,
        io: &mut IO,
    ) -> Result<TickReport, BusError> {
        self.keep_afe_ready(now_ms, bus);
        let reading = match self.afe.poll(bus) {
            Ok(r) => r,
            Err(e) => {
                self.recheck = true;
                self.run_charger(now_ms, bus, None);
                return Err(e);
            }
        };
        let sample = BmsSample {
            tick_ms: now_ms,
            cell_mv: reading.cell_mv,
            pack_ma: reading.pack_ma,
            temp_dc: reading.temp_dc,
            faults: reading.faults.union(self.temp_warnings(now_ms, reading.temp_dc, reading.die_dc)),
        };

        self.soc_pct = self.estimate_soc(sample.cell_mv);
        self.rint.update(sample.cell_mv, sample.pack_ma);

        // 1) Pre/post-trigger flight recorder -> W25Q32 sector flush on freeze
        let mut fault_log_flushed_slot = None;
        if self.recorder.push(sample) {
            let slot = self.flash_log.flush_recorder(flash, &self.recorder)?;
            self.recorder.rearm();
            fault_log_flushed_slot = Some(slot);
        }

        // 2) Charger (head variant only)
        self.run_charger(now_ms, bus, Some(&sample));
        let charging = io.chg_ok() && sample.pack_ma > 50;

        // 3) 1-button + 4-LED fuel-gauge UX + ship mode
        let down = io.button_pressed();
        self.reset_on_press(now_ms, bus, down, sample.faults)?;
        let (leds, action) = self.ui.step(
            now_ms,
            down,
            self.soc_pct,
            charging,
            sample.faults,
        );
        io.set_leds(leds);

        let mut ship_mode_entered = false;
        if self.is_empty_pack(&sample, io.chg_ok()) || action == UiAction::EnterShipMode {
            self.afe.enter_ship_mode(bus)?;
            io.set_afe_rst_shut(true);
            ship_mode_entered = true;
        }

        // 4) Periodic telemetry frame publish (10 Hz)
        let mut telemetry_published = false;
        if now_ms.wrapping_sub(self.last_telem_ms) >= TELEMETRY_PERIOD_MS {
            let burst_w = self.rint.max_burst_watts(sample.cell_mv, self.profile.max_discharge_ma as u32);
            let frame = TelemetryFrame {
                soc_pct: self.soc_pct,
                soh_pct: self.rint.soh_percent(),
                cell_mv: sample.cell_mv,
                pack_ma: sample.pack_ma,
                rint_tenths_mohm: self.rint.rint_tenths_mohm(),
                max_burst_w: burst_w,
                faults: sample.faults,
            };
            io.publish_telemetry(&frame.encode());
            self.last_telem_ms = now_ms;
            telemetry_published = true;
        }

        Ok(TickReport {
            sample,
            fault_log_flushed_slot,
            ship_mode_entered,
            telemetry_published,
        })
    }
}
