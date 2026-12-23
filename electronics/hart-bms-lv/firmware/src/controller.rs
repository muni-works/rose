//! Integrated `hart-bms-lv` main BMS controller wiring `BQ76952`, optional `BQ25713`,
//! `FaultRecorder`, `FlightLogStore`, `RintEstimator`, `PackUi`, and `PACK_HDQ`/I2C telemetry.

use crate::board::{PackProfile, PackVariant};
use crate::bq25713::Bq25713;
use crate::bq76952::{AfeReading, Bq76952, LATCHED_TRIPS};
use crate::hal::{BoardIo, BusError, I2cBus, NorFlash};
use crate::hdq::{
    HeadCommand, HeadLink, TelemetryFrame, CAN_TAKE_OVER, LOW_CELL_CHARGING, NO_TEMP, STOP_ACTIVE,
    SWAP_ACCEPTED, WANTS_CHARGE,
};
use crate::heat_latch::{HeatLatch, StopReason};
use crate::low_charge::LowCharge;
use crate::recorder::FaultRecorder;
use crate::rint::RintEstimator;
use crate::ui::{PackUi, UiAction};
use crate::{BmsSample, FaultFlags};
use crate::w25q32::FlightLogStore;

/// Refresh the `BQ25713` 175 s watchdog, and re-check both chips' settings, every 10 s.
pub const CHARGER_WATCHDOG_PERIOD_MS: u32 = 10_000;
/// Wait between attempts to set up the pack chip again after it lost its settings.
pub const RECONFIGURE_PERIOD_MS: u32 = 1_000;
/// Times to ask the pack chip about a cut-off in one setup before leaving that for the next one.
const SETUP_POLL_TRIES: usize = 3;
/// After the pack chip starts, its FETs stay off this long: the clamp that protects its pins needs up to 8.5 ms.
/// The board's reset chip already holds the processor for 120 ms; this is the second lock.
pub const FET_WAIT_MS: u32 = 50;
/// Every charging condition must hold this long before the charger starts.
pub const CHARGE_SETTLE_MS: u32 = 1_000;
/// From `CHG_OK` to the first charge current. The charger first measures its input without load and sets its own limits,
/// 150 ms (TI); ours have to come after that. The head gives up after 1 s without current.
pub const ADAPTER_SETTLE_MS: u32 = 300;
/// Every charge starts this gently for this long: the head offers at most 0.425 A until it has seen current.
pub const CHARGE_START_MA: u16 = 384;
pub const CHARGE_START_MS: u32 = 3_000;

/// The slow overcurrent step, on top of the chip's 10 A for 1 s: this much discharge for this long. It keeps the fuse
/// from ageing. The head may need up to 7.8 A while it shuts down (nogn), so it must stay under this.
pub const SLOW_TRIP_MA: i32 = 8_000;
pub const SLOW_TRIP_MS: u32 = 10_000;
/// Most a gap between two readings counts for.
const SLOW_GAP_MS: u32 = 1_000;

/// With both FETs off the output has to be dead. This close to the stack's voltage it is not: a shorted discharge FET leaves
/// only the charge FET's body diode in between. A head that was just switched off falls below it by itself.
pub const OUTPUT_LIVE_MV: u16 = 1_500;
/// A FET that only leaks can be pulled below that by the head. So no more current than this may leave the cells either. The
/// board itself takes about 22 mA through the shunt.
pub const OUTPUT_LEAK_MA: i32 = 100;
/// Live for this long is a fault.
pub const OUTPUT_LIVE_MS: u32 = 5_000;
/// The pack chip counts as dead after this long without a valid answer, ...
pub const AFE_SILENT_MS: u32 = 2_000;
/// ... without a new round of measurements (one takes 189 ms), ...
pub const AFE_FROZEN_MS: u32 = 3_000;
/// Before that, look whether it has only restarted and lost its settings.
const AFE_LATE_MS: u32 = 1_000;
/// ... or with its discharge FET on although it has to be off.
pub const AFE_DISOBEYS_MS: u32 = 1_000;
/// After the button the chip gets this long to show that it measures and that its FETs are off.
pub const AFE_RETRY_MS: u32 = OUTPUT_LIVE_MS + 1_000;
/// The reading counts from this many full rounds of measurements on: the first may have begun with the FETs closed.
const OUTPUT_ROUNDS: u8 = 2;

// Charging limits for the cells. Our own, deliberately conservative choices.
/// A cell below this for `CHARGE_SETTLE_MS` is treated as damaged: FETs off and no charging until the firmware restarts.
pub const CELL_REFUSE_MV: u16 = 2_000;

// When a cell below `CELL_REFUSE_MV` is written down as dead, which ends the pack's life.
/// How long every reading must agree, and how long after a start to wait first.
pub const DEAD_CELL_MS: u32 = 10_000;
pub const DEAD_CELL_WAKE_MS: u32 = 3_000;
/// With a cell that low and no adapter, the pack stays on this long instead of `CELL_EMPTY_MS`, to be sure and to say so.
pub const DEAD_CELL_OFF_MS: u32 = 20_000;
/// A loose sense wire drifts to 0 V, or lifts the cell next to it above what a cell can have.
pub const DEAD_CELL_RANGE_MV: (u16, u16) = (500, 4_300);
/// Most a cell may move meanwhile, and most the cells' sum may differ from the stack's own reading, which TI
/// only specifies to 0.5 V.
pub const DEAD_CELL_DRIFT_MV: u16 = 50;
pub const DEAD_CELL_SUM_MV: u16 = 600;
/// Most current in either direction, in mA.
pub const DEAD_CELL_REST_MA: u32 = 100;

/// Below this, charge at `LOW_CELL_CHARGE_MA` only.
pub const CELL_LOW_MV: u16 = 3_000;
pub const LOW_CELL_CHARGE_MA: u16 = 256;
/// Such a charge counts towards `low_charge::LIMIT_MIN` from this current into the cells on, in mA.
pub const LOW_CELL_COUNT_MA: i32 = 50;
/// The count starts again from 0 when every cell has stayed at this for this long without charging.
pub const LOW_CELL_RECOVERED_MV: u16 = 3_100;
pub const LOW_CELL_RECOVERED_MS: u32 = 600_000;
/// The charger only sees the total, so stop on the highest cell here, and start again below the second value.
pub const CELL_STOP_MV: u16 = 4_170;
pub const CELL_RESTART_MV: u16 = 4_100;
/// Cell temperature window in 0.1 degC: stop outside the first, start inside the second.
pub const CHARGE_TEMP_DC: (i16, i16) = (0, 450);
pub const CHARGE_START_TEMP_DC: (i16, i16) = (50, 430);
/// After a stop for temperature, charging stays off at least this long, so it can't switch on and off around the limit.
pub const CHARGE_TEMP_PAUSE_MS: u32 = 300_000;

/// Warn from the first until below the second, in 0.1 degC. The chip cuts off by itself at 57 (cells) and 80 (FETs).
pub const CELL_HOT_DC: (i16, i16) = (520, 490);
pub const FET_HOT_DC: (i16, i16) = (700, 650);
/// The chip's own temperature, in case the FET sensor came off and reads cold. The chip cuts off at 85.
pub const DIE_HOT_DC: (i16, i16) = (750, 700);
/// A reading outside this is a missing or shorted sensor, in 0.1 degC.
pub const SENSOR_RANGE_DC: (i16, i16) = (-300, 1_200);
/// A temperature warning needs this long, so one odd reading can't shut the head down.
pub const TEMP_WARN_MS: u32 = 1_000;

/// After a heat or sensor stop, the button works only below all of these, in 0.1 degC: the chip's own recovery levels.
pub const RESTART_CELL_DC: i16 = 500;
pub const RESTART_FET_DC: i16 = 650;
pub const RESTART_DIE_DC: i16 = 800;
/// How long after a restart the head is told why the pack had stopped. It has to boot first.
pub const STOP_REPORT_MS: u32 = 600_000;

/// Below this for `CELL_EMPTY_MS` with no adapter, the pack switches itself off:
/// its own electronics would otherwise drain the cell below `CELL_REFUSE_MV`.
pub const CELL_EMPTY_MV: u16 = 2_800;
pub const CELL_EMPTY_MS: u32 = 10_000;
/// After the chip cut an empty pack off, with no adapter, the pack switches itself off this soon. It has to beat the
/// chip's own recovery (3 s at 3.49 V a cell), or a cold pack that recovers would start and stop the head for ever.
pub const EMPTY_CUT_MS: u32 = 1_000;
/// A button press between these clears a latched trip or a heat stop, on release. Longer is ship mode.
pub const RESET_PRESS_MS: (u32, u32) = (30, 3_000);
/// The pack chip has this long to let go of a trip after the button. Without that, the pack stays stopped.
pub const CLEAR_TRIP_MS: u32 = 10_000;
/// The LEDs show the reason for a stop this long before a press may end it: at least two rounds of the longest blink code.
pub const REASON_SHOWN_MS: u32 = 5_000;
/// A stopped pack switches itself off after this long, once the reason is safely in flash.
pub const STOP_OFF_MS: u32 = 3_600_000;
/// A stopped pack with a low cell does so after this long: enough to press the button, too short to matter to the cell.
pub const STOP_LOW_OFF_MS: u32 = 60_000;
/// After this long with the output on, earlier shorts no longer count towards `MAX_SHORTS`.
pub const PROVEN_MS: u32 = 3_600_000;
/// After "battery swap" the pack waits until the head draws less than this for `SWAP_QUIET_MS`, so nothing it still
/// writes gets cut off. After `SWAP_MAX_MS` it switches off anyway.
pub const SWAP_IDLE_MA: u32 = 100;
pub const SWAP_QUIET_MS: u32 = 1_000;
pub const SWAP_MAX_MS: u32 = 30_000;
/// A pack that is still awake this long after switching itself off gives up, for example because something outside holds
/// the chip's wake-up pin. Then it works again as before, and tries again only for a reason that still holds.
pub const OFF_GIVE_UP_MS: u32 = 30_000;
/// Undervoltage doesn't block charging: a charge is how an empty pack recovers.
const CHARGE_BLOCKERS: FaultFlags = FaultFlags::OVP
    .union(LATCHED_TRIPS)
    .union(FaultFlags::OTP)
    .union(FaultFlags::UTP)
    .union(FaultFlags::PF_FUSE)
    .union(FaultFlags::OCC)
    .union(FaultFlags::OTD)
    .union(FaultFlags::HOT)
    .union(FaultFlags::TEMP_SENSOR)
    .union(FaultFlags::DEAD_CELL);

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

/// Outside the sensors' range: missing or shorted.
pub(crate) fn bad_temp(t: i16) -> bool {
    !(SENSOR_RANGE_DC.0..=SENSOR_RANGE_DC.1).contains(&t)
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
    /// `count` of the last frame.
    frame_count: u8,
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
    /// Since when the charger has had an input voltage.
    adapter_since: Option<u32>,
    /// When this charge started.
    charge_started: Option<u32>,
    /// When the temperature last stopped a charge.
    charge_temp_stop: Option<u32>,
    cell_low_since: Option<u32>,
    /// A cell was deeply discharged. Cleared only by a restart.
    cell_refused: bool,
    cell_empty_since: Option<u32>,
    empty_cut_since: Option<u32>,
    /// All cells have read above `CELL_EMPTY_MV` since the start.
    not_empty_seen: bool,
    coldest_dc: i16,
    /// The pack chip has just started: keep its FETs off for `FET_WAIT_MS`.
    chip_fresh: bool,
    fresh_since: Option<u32>,
    /// With the FETs off, the output has been found dead. Without that they stay off.
    output_dead: bool,
    output_rounds: u8,
    /// That check has seen a new round the next frame hasn't counted yet.
    round_seen: bool,
    output_live_since: Option<u32>,
    /// The pack chip is dead: hold the FETs off without it.
    afe_dead: bool,
    watched_at: Option<u32>,
    answered_at: Option<u32>,
    round_at: Option<u32>,
    disobeys_since: Option<u32>,
    /// When a person's button press gave a dead chip another chance.
    afe_retry: Option<u32>,
    /// How long the current has been over `SLOW_TRIP_MA`, less the time under it, and the reading before.
    slow_ms: u32,
    slow_last: Option<u32>,
    /// Since when every reading has said a cell is dead, and the cells then.
    dead_since: Option<(u32, [u16; 3])>,
    /// Since when the cells or FETs, and a sensor, have read wrong.
    hot_since: Option<u32>,
    sensor_bad_since: Option<u32>,
    heat: HeatLatch,
    low_charge: LowCharge,
    low_sync_ms: Option<u32>,
    /// Since when the cells have been well above empty without charging.
    recovered_since: Option<u32>,
    /// The pack chip was told to hold its FETs off, for a heat stop or a damaged cell.
    fets_held: bool,
    /// A cell read below `CELL_REFUSE_MV` when the chip was set up, and hasn't read above it since.
    low_at_setup: bool,
    last_save_ms: Option<u32>,
    /// The stop a person restarted from, and when.
    restarted: Option<(StopReason, u32)>,
    /// When a person's button press told the chip to let go of a trip. Until it has, the pack stays stopped.
    clearing: Option<u32>,
    /// Start of a button press that began with a trip latched or the pack stopped.
    reset_press: Option<u32>,
    btn_was_down: bool,
    /// Since when the LEDs have shown the reason for this stop, with the button up.
    shown_since: Option<u32>,
    /// Since when the stop has been in flash.
    stopped_since: Option<u32>,
    /// Since when a cell has been low during a stop.
    stopped_low_since: Option<u32>,
    /// Since when the output has been on.
    on_since: Option<u32>,
    link: HeadLink,
    /// When the head asked for a battery swap, and since when it has drawn next to nothing.
    swap_since: Option<u32>,
    swap_quiet_since: Option<u32>,
    /// Since when the pack has been trying to switch itself off.
    off_since: Option<u32>,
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
            frame_count: 0,
            soc_pct: 100,
            afe_ready: false,
            last_setup_ms: 0,
            last_verify_ms: 0,
            recheck: false,
            charging_ma: 0,
            charge_ok_since: None,
            adapter_since: None,
            charge_started: None,
            charge_temp_stop: None,
            cell_low_since: None,
            cell_refused: false,
            cell_empty_since: None,
            empty_cut_since: None,
            not_empty_seen: false,
            coldest_dc: 0,
            chip_fresh: false,
            fresh_since: None,
            output_dead: true,
            output_rounds: 0,
            round_seen: false,
            output_live_since: None,
            afe_dead: false,
            watched_at: None,
            answered_at: None,
            round_at: None,
            disobeys_since: None,
            afe_retry: None,
            slow_ms: 0,
            slow_last: None,
            dead_since: None,
            hot_since: None,
            sensor_bad_since: None,
            heat: HeatLatch::new(),
            low_charge: LowCharge::new(),
            low_sync_ms: None,
            recovered_since: None,
            fets_held: false,
            low_at_setup: false,
            last_save_ms: None,
            restarted: None,
            clearing: None,
            reset_press: None,
            // A button already down when the firmware starts is not a new press.
            btn_was_down: true,
            shown_since: None,
            stopped_since: None,
            stopped_low_since: None,
            on_since: None,
            link: HeadLink::new(),
            swap_since: None,
            swap_quiet_since: None,
            off_since: None,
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
    /// After a heat stop they stay off too, until a person presses the button.
    pub fn init<B: I2cBus, F: NorFlash>(&mut self, bus: &mut B, flash: &mut F) -> Result<(), BusError> {
        // The charger first: it may still be running from before a firmware restart.
        let charger = self.charger.map_or(Ok(()), |chg| chg.init(bus));
        self.afe_ready = false;
        self.setup_afe(bus, flash)?;
        self.afe_ready = true;
        charger
    }

    /// Set up the pack chip. Its FETs are handed back only without a heat stop, saved or going on right now,
    /// and with no cell below `CELL_REFUSE_MV`.
    fn setup_afe<B: I2cBus, F: NorFlash>(&mut self, bus: &mut B, flash: &mut F) -> Result<(), BusError> {
        self.heat.load(flash);
        // Setting up may clear what the chip knows about a cut-off, so ask first. Without an answer leave the chip
        // alone: a running head keeps running, a stopped one stays stopped, and `keep_afe_ready` tries again.
        let r = (1..SETUP_POLL_TRIES).fold(self.afe.poll(bus), |r, _| r.or_else(|_| self.afe.poll(bus)))?;
        self.note_heat_stop(&r);
        self.note_trip(&r);
        self.low_at_setup = self.has_dead_cell(&r.cell_mv);
        // A chip whose FETs were enabled before has been running since; after a firmware restart the head isn't kept waiting.
        self.chip_fresh = self.chip_fresh || !self.afe.fets_enabled(bus)?;
        self.fresh_since = None;
        if !r.dsg_on {
            self.check_output();
        }
        let hold = self.must_hold_fets();
        self.fets_held = false;
        self.afe.configure(bus, &self.profile, !hold)?;
        self.fets_held = hold;
        Ok(())
    }

    fn has_dead_cell(&self, cell_mv: &[u16; 3]) -> bool {
        cell_mv[..self.profile.series_cells as usize].iter().any(|&c| c < CELL_REFUSE_MV)
    }

    fn must_hold_fets(&self) -> bool {
        self.heat.stop().is_some() || self.must_hold_but_stop()
    }

    /// The same without a stop.
    fn must_hold_but_stop(&self) -> bool {
        self.cell_refused || self.low_at_setup || self.chip_fresh || !self.output_dead
    }

    /// Look at the output again before the FETs may close.
    fn check_output(&mut self) {
        (self.output_dead, self.output_rounds, self.output_live_since) = (false, 0, None);
    }

    /// Whether the chip has finished a round of measurements since the last call.
    fn new_round<B: I2cBus>(&mut self, now_ms: u32, bus: &mut B) -> bool {
        let new = self.afe.new_scan(bus).unwrap_or(false);
        if new {
            self.round_at = Some(now_ms);
        }
        new
    }

    /// Whether the pack chip has stopped answering, measuring or obeying. `r` is `None` when it couldn't be read.
    fn afe_fails(&mut self, now_ms: u32, r: Option<&AfeReading>) -> bool {
        let over = |since: u32, ms: u32| now_ms.wrapping_sub(since) >= ms;
        // Time in which this processor itself stood still says nothing about the chip.
        if self.watched_at.replace(now_ms).is_some_and(|t| over(t, AFE_LATE_MS)) {
            (self.answered_at, self.round_at, self.disobeys_since) = (None, None, None);
        }
        let Some(r) = r else {
            // Switching off, the chip goes quiet first, and this processor loses its supply right after.
            let limit = if self.off_since.is_some() { OFF_GIVE_UP_MS } else { AFE_SILENT_MS };
            return over(*self.answered_at.get_or_insert(now_ms), limit);
        };
        self.answered_at = Some(now_ms);
        if !self.afe_ready || self.off_since.is_some() {
            self.round_at = None; // being set up or switched off, it needn't measure
        }
        let round_at = *self.round_at.get_or_insert(now_ms);
        let frozen = over(round_at, AFE_FROZEN_MS);
        if over(round_at, AFE_LATE_MS) && over(self.last_verify_ms, AFE_LATE_MS) {
            self.recheck = true;
        }
        if !(r.dsg_on && self.must_hold_fets()) {
            self.disobeys_since = None;
            return frozen;
        }
        frozen || over(*self.disobeys_since.get_or_insert(now_ms), AFE_DISOBEYS_MS)
    }

    /// Every other way to the FETs goes through the chip. If it fails, `AFE_DEAD` opens them.
    fn watch_afe<F: NorFlash>(&mut self, now_ms: u32, flash: &mut F, r: Option<&AfeReading>) {
        if self.afe_fails(now_ms, r) {
            self.afe_dead = true;
            self.afe_retry = None;
            self.stop_for(StopReason::AfeDead);
        }
        let Some(since) = self.afe_retry else { return };
        if self.output_dead {
            self.afe_retry = None;
            self.end_stop(now_ms, flash);
        } else if now_ms.wrapping_sub(since) >= AFE_RETRY_MS {
            self.afe_dead = true;
            self.afe_retry = None;
        }
    }

    /// The level of `AFE_DEAD`. After a restart of this processor the stop in flash is enough. With a live output it can only help.
    fn holds_fets_itself(&self) -> bool {
        self.afe_dead
            || match self.heat.stop() {
                Some(StopReason::AfeDead) => self.afe_retry.is_none(),
                Some(StopReason::OutputLive) => true,
                _ => false,
            }
    }

    /// A shorted discharge FET shows nowhere while the pack runs, and switches nothing off any more.
    /// Looks at the voltage behind it and at the current through it.
    fn watch_output<B: I2cBus>(&mut self, now_ms: u32, bus: &mut B, r: &AfeReading) {
        if self.output_dead || !self.afe_ready {
            return;
        }
        if r.dsg_on || (self.heat.stop().is_some() && !self.fets_held) {
            self.check_output(); // not off yet
            return;
        }
        if self.output_rounds < OUTPUT_ROUNDS {
            if self.new_round(now_ms, bus) {
                self.output_rounds += 1;
                self.round_seen = true;
            }
            return;
        }
        if r.stack_mv <= OUTPUT_LIVE_MV {
            self.output_live_since = None; // a stack that reads nothing proves nothing, either way
        } else if r.out_mv < r.stack_mv - OUTPUT_LIVE_MV && r.pack_ma > -OUTPUT_LEAK_MA {
            self.output_dead = true;
        } else if now_ms.wrapping_sub(*self.output_live_since.get_or_insert(now_ms)) >= OUTPUT_LIVE_MS {
            self.stop_for(StopReason::OutputLive);
        }
    }

    /// Time over the limit adds up and time under it takes it off again, so peaks close together count as well.
    fn slow_trip(&mut self, now_ms: u32, pack_ma: i32) {
        let gap = self.slow_last.replace(now_ms).map_or(0, |t| now_ms.wrapping_sub(t).min(SLOW_GAP_MS));
        if pack_ma > -SLOW_TRIP_MA {
            self.slow_ms = self.slow_ms.saturating_sub(gap);
            return;
        }
        self.slow_ms += gap;
        if self.slow_ms >= SLOW_TRIP_MS {
            self.slow_ms = 0;
            self.stop_for(StopReason::Overcurrent);
        }
    }

    /// Asking the charger for 0 A isn't enough for a dead cell: whenever the charger gets its supply back it feeds a
    /// low pack 128 mA by itself. So the FETs go off too. Right after waking, the chip may read 0 V for a moment.
    fn hold_dead_cell<B: I2cBus>(&mut self, now_ms: u32, bus: &mut B, cell_mv: &[u16; 3]) {
        if self.has_dead_cell(cell_mv) {
            let since = *self.cell_low_since.get_or_insert(now_ms);
            self.cell_refused |= now_ms.wrapping_sub(since) >= CHARGE_SETTLE_MS;
        } else {
            self.cell_low_since = None;
            self.low_at_setup = false;
        }
        if self.afe_ready && self.must_hold_fets() != self.fets_held && self.afe.block_fets(bus, !self.fets_held).is_ok() {
            self.fets_held = !self.fets_held;
        }
    }

    /// Whether this reading can be trusted to end a pack's life: a cell is flat, nothing else looks wrong, and
    /// no load explains it. Comparing the sum isn't enough: a loose wire between two cells doesn't change it.
    fn reads_dead(&self, now_ms: u32, r: &AfeReading) -> bool {
        let cells = &r.cell_mv[..self.profile.series_cells as usize];
        let sum: u16 = cells.iter().fold(0, |a, &c| a.saturating_add(c));
        now_ms >= DEAD_CELL_WAKE_MS
            && self.afe_ready
            && !self.recheck
            && self.has_dead_cell(&r.cell_mv)
            && cells.iter().all(|c| (DEAD_CELL_RANGE_MV.0..=DEAD_CELL_RANGE_MV.1).contains(c))
            && sum.abs_diff(r.stack_mv) <= DEAD_CELL_SUM_MV
            && r.pack_ma.unsigned_abs() <= DEAD_CELL_REST_MA
            && !r.temp_dc.into_iter().any(bad_temp)
    }

    /// Write a dead cell down for good once every reading has agreed for `DEAD_CELL_MS`.
    /// The FETs are off long before: `hold_dead_cell` doesn't wait for this.
    fn confirm_dead_cell(&mut self, now_ms: u32, r: &AfeReading) {
        if self.heat.is_final() {
            return;
        }
        if !self.reads_dead(now_ms, r) {
            self.dead_since = None;
            return;
        }
        let (since, first) = *self.dead_since.get_or_insert((now_ms, r.cell_mv));
        if first.iter().zip(&r.cell_mv).any(|(a, b)| a.abs_diff(*b) > DEAD_CELL_DRIFT_MV) {
            self.dead_since = Some((now_ms, r.cell_mv));
            return;
        }
        if now_ms.wrapping_sub(since) >= DEAD_CELL_MS {
            self.heat.set_dead();
            self.shown_since = None;
            self.restarted = None;
            self.reset_press = None;
            self.last_save_ms = None;
        }
    }

    fn note_heat_stop(&mut self, r: &AfeReading) {
        let Some(reason) = r.heat_stop else { return };
        self.stop_for(match reason {
            StopReason::CellsHot if bad_temp(r.temp_dc[0]) => StopReason::CellSensor,
            StopReason::FetsHot if bad_temp(r.temp_dc[1]) => StopReason::FetSensor,
            other => other,
        });
    }

    fn stop_for(&mut self, reason: StopReason) {
        let before = self.heat.stop();
        self.heat.set(reason);
        if self.heat.stop() == before {
            return;
        }
        self.fets_held = false;
        self.restarted = None;
        self.reset_press = None;
        self.clearing = None;
        self.last_save_ms = None;
        self.shown_since = None;
        // Whatever stopped the pack may have damaged the FET.
        if reason != StopReason::OutputLive {
            self.check_output();
        }
    }

    /// While stopped: keep the FETs off, and get the stop into flash. Both are tried again until they work.
    fn hold_heat_stop<B: I2cBus, F: NorFlash>(&mut self, now_ms: u32, bus: &mut B, flash: &mut F) {
        if self.heat.stop().is_none() {
            return;
        }
        if !self.fets_held {
            self.fets_held = self.afe.block_fets(bus, true).is_ok();
        }
        self.save_stop(now_ms, flash);
    }

    fn save_stop<F: NorFlash>(&mut self, now_ms: u32, flash: &mut F) {
        let due = self.last_save_ms.is_none_or(|t| now_ms.wrapping_sub(t) >= RECONFIGURE_PERIOD_MS);
        if self.heat.unsaved() && due {
            self.last_save_ms = Some(now_ms);
            let _ = self.heat.save(flash);
        }
    }

    /// Cool enough to restart, with every sensor reading sensibly and the chip out of its cut-off.
    fn may_restart(&self, r: &AfeReading) -> bool {
        self.afe_ready
            && !self.recheck
            && r.heat_stop.is_none()
            && !r.temp_dc.into_iter().any(bad_temp)
            && r.temp_dc[0] < RESTART_CELL_DC
            && r.temp_dc[1] < RESTART_FET_DC
            && r.die_dc < RESTART_DIE_DC
    }

    /// A short or an overcurrent stops the pack like heat does: off until a person presses the button, whatever restarts.
    /// A trip that is reported while the FET is still on only blocks charging: a misread must not switch a head off.
    fn note_trip(&mut self, r: &AfeReading) {
        if r.tripped {
            let short = r.faults.contains(FaultFlags::SCD);
            self.stop_for(if short { StopReason::ShortCircuit } else { StopReason::Overcurrent });
        }
    }

    /// After the button: once the chip has let go of the trip, the stop ends. The FETs are held off until then.
    fn finish_clearing<F: NorFlash>(&mut self, now_ms: u32, flash: &mut F, faults: FaultFlags) {
        let Some(since) = self.clearing else { return };
        if now_ms.wrapping_sub(since) >= CLEAR_TRIP_MS {
            self.clearing = None;
        } else if !faults.intersects(LATCHED_TRIPS) {
            self.clearing = None;
            self.end_stop(now_ms, flash);
        }
    }

    /// `hold_dead_cell` hands the FETs back once nothing else holds them.
    fn end_stop<F: NorFlash>(&mut self, now_ms: u32, flash: &mut F) {
        let Some(reason) = self.heat.stop() else { return };
        // On an error the stop only comes back after a restart, which is the safe side.
        let _ = self.heat.clear(flash);
        if self.heat.stop().is_none() {
            self.restarted = Some((reason, now_ms));
        }
    }

    /// Whether a stopped pack should switch itself off now. Never before the reason is in flash, whatever the cells do:
    /// the chip forgets it. A charger makes no difference, since a stopped pack doesn't charge.
    fn stop_timeout(&mut self, s: &BmsSample) -> bool {
        if self.heat.unsaved() {
            (self.stopped_since, self.stopped_low_since) = (None, None);
            return false;
        }
        let over = |since: u32, ms: u32| s.tick_ms.wrapping_sub(since) >= ms;
        let low = s.faults.intersects(FaultFlags::UVP)
            || s.cell_mv[..self.profile.series_cells as usize].iter().any(|&c| c < CELL_EMPTY_MV);
        let low_off = if low {
            over(*self.stopped_low_since.get_or_insert(s.tick_ms), STOP_LOW_OFF_MS)
        } else {
            self.stopped_low_since = None;
            false
        };
        over(*self.stopped_since.get_or_insert(s.tick_ms), STOP_OFF_MS) || low_off
    }

    /// Take in what the head sent. Only two matching messages do anything, and only a deliberate "battery swap".
    fn listen<IO: BoardIo>(&mut self, now_ms: u32, io: &mut IO) {
        let since_own = now_ms.wrapping_sub(self.last_telem_ms);
        while let Some(b) = io.receive() {
            match self.link.byte(now_ms, since_own, b) {
                Some(HeadCommand::BatterySwap) => {
                    self.swap_since.get_or_insert(now_ms);
                }
                Some(HeadCommand::CancelSwap) => (self.swap_since, self.swap_quiet_since) = (None, None),
                None => {}
            }
        }
    }

    /// Whether the pack should switch off now for a battery swap.
    fn swap_due(&mut self, s: &BmsSample) -> bool {
        let Some(since) = self.swap_since else { return false };
        if s.pack_ma.unsigned_abs() >= SWAP_IDLE_MA {
            self.swap_quiet_since = None;
        } else {
            self.swap_quiet_since.get_or_insert(s.tick_ms);
        }
        self.swap_quiet_since.is_some_and(|t| s.tick_ms.wrapping_sub(t) >= SWAP_QUIET_MS)
            || s.tick_ms.wrapping_sub(since) >= SWAP_MAX_MS
    }

    /// The `state` byte for the head.
    fn state(&self, s: &BmsSample, adapter: bool, fets_on: bool) -> u8 {
        if self.swap_since.is_some() {
            return SWAP_ACCEPTED;
        }
        let ready = fets_on && self.heat.stop().is_none() && self.off_since.is_none();
        self.charge_state(s, adapter) | if ready { CAN_TAKE_OVER } else { 0 }
    }

    fn charge_state(&self, s: &BmsSample, adapter: bool) -> u8 {
        let allowed = self.allowed_charge_ma(s);
        // Ask only once a charge could start at once: the head gives up after 1 s without current.
        if allowed == 0 || !self.charge_ok_since.is_some_and(|t| s.tick_ms.wrapping_sub(t) >= CHARGE_SETTLE_MS) {
            return 0;
        }
        let low = adapter && self.charging_ma > 0 && allowed == LOW_CELL_CHARGE_MA;
        WANTS_CHARGE | if low { LOW_CELL_CHARGING } else { 0 }
    }

    /// Whether the pack should switch itself off now.
    fn should_switch_off(&mut self, s: &BmsSample, adapter: bool, told: bool) -> bool {
        if self.heat.stop().is_none() {
            (self.stopped_since, self.stopped_low_since) = (None, None);
            return self.is_empty_pack(s, adapter) || self.empty_cut(s, adapter) || told;
        }
        let timeout = self.stop_timeout(s);
        // Nothing can be done for a pack that's done for, so it doesn't wait for anybody.
        let done = self.heat.is_final() && self.is_empty_pack(s, false);
        !self.heat.unsaved() && (timeout || done || told)
    }

    /// Count the time a cell under `CELL_LOW_MV` is being charged, and end the pack's life when it is used up.
    fn limit_low_charge<F: NorFlash>(&mut self, now_ms: u32, flash: &mut F, r: &AfeReading) {
        let min = r.cell_mv[..self.profile.series_cells as usize].iter().copied().min().unwrap_or(0);
        let low = min < CELL_LOW_MV;
        self.low_charge.tick(now_ms, low && r.pack_ma >= LOW_CELL_COUNT_MA);

        let due = self.low_sync_ms.is_none_or(|t| now_ms.wrapping_sub(t) >= RECONFIGURE_PERIOD_MS);
        if self.low_charge.pending() && due {
            self.low_sync_ms = self.low_charge.sync(flash).is_err().then_some(now_ms);
        }
        if self.low_charge.used_up() && low {
            self.stop_for(StopReason::WontCharge);
        }

        if min < LOW_CELL_RECOVERED_MV || r.pack_ma >= LOW_CELL_COUNT_MA || self.low_charge.is_zero() {
            self.recovered_since = None;
        } else if now_ms.wrapping_sub(*self.recovered_since.get_or_insert(now_ms)) >= LOW_CELL_RECOVERED_MS {
            self.recovered_since = None; // if writing fails, try again after the next 10 minutes
            let _ = self.low_charge.reset(flash);
        }
    }

    /// Forget earlier shorts once the output has been on for `PROVEN_MS`.
    fn prove_shorts<F: NorFlash>(&mut self, now_ms: u32, flash: &mut F) {
        if !self.afe_ready || self.heat.stop().is_some() || self.must_hold_fets() {
            self.on_since = None;
            return;
        }
        if now_ms.wrapping_sub(*self.on_since.get_or_insert(now_ms)) >= PROVEN_MS {
            self.on_since = None; // if writing fails, try again after the next hour
            let _ = self.heat.prove(flash);
        }
    }

    /// What the head is told about why the pack last switched off.
    fn stop_code(&self) -> u8 {
        if let Some(reason) = self.heat.stop() {
            return reason as u8 | STOP_ACTIVE;
        }
        self.restarted.map_or(0, |(reason, _)| reason as u8)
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
            && self.swap_since.is_none()
            && self.charge_temp_stop.is_none()
            && !self.cell_refused
            && self.output_dead
            && !s.faults.intersects(CHARGE_BLOCKERS)
            && min >= CELL_REFUSE_MV
            && (min >= CELL_LOW_MV || self.low_charge.may_charge())
            && max < stop_mv
            && (temp.0..=temp.1).contains(&s.temp_dc[0])
            && self.coldest_dc >= temp.0;
        if !ok {
            return 0;
        }
        if min < CELL_LOW_MV { LOW_CELL_CHARGE_MA } else { self.profile.charger_ibat_ma.unwrap_or(0) }
    }

    /// Confirm the pack chip's settings every 10 s, and set it up again if it lost them.
    /// Only a wrong setting causes that, not a bus error: setting up switches the FETs, and so the head, off.
    fn keep_afe_ready<B: I2cBus, F: NorFlash>(&mut self, now_ms: u32, bus: &mut B, flash: &mut F) {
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
        self.afe_ready = self.setup_afe(bus, flash).is_ok();
        self.recheck = false;
    }

    /// Notes when the temperature stops a charge, and ends the pause after it.
    fn note_charge_temp(&mut self, now_ms: u32, s: &BmsSample) {
        // The chip measures for itself and may stop the charge first.
        let outside = s.temp_dc[0] > CHARGE_TEMP_DC.1
            || self.coldest_dc < CHARGE_TEMP_DC.0
            || s.faults.intersects(FaultFlags::OTP.union(FaultFlags::UTP));
        if self.charging_ma > 0 && outside {
            self.charge_temp_stop = Some(now_ms);
        } else if self.charge_temp_stop.is_some_and(|t| now_ms.wrapping_sub(t) >= CHARGE_TEMP_PAUSE_MS) {
            self.charge_temp_stop = None;
        }
    }

    /// Start, refresh or stop the charger. `s` is `None` when the pack chip couldn't be read.
    fn run_charger<B: I2cBus>(&mut self, now_ms: u32, bus: &mut B, s: Option<&BmsSample>, adapter: bool) {
        let Some(chg) = self.charger else { return };

        if let Some(s) = s {
            self.note_charge_temp(now_ms, s);
        }
        self.adapter_since = if adapter { self.adapter_since.or(Some(now_ms)) } else { None };
        let mut want = s.map_or(0, |s| self.allowed_charge_ma(s));
        if want == 0 {
            self.charge_ok_since = None;
        } else {
            let since = *self.charge_ok_since.get_or_insert(now_ms);
            if now_ms.wrapping_sub(since) < CHARGE_SETTLE_MS {
                want = 0;
            }
        }
        // Without an input nothing charges. Asking for 0 A then keeps the next one from starting at full current.
        if !self.adapter_since.is_some_and(|t| now_ms.wrapping_sub(t) >= ADAPTER_SETTLE_MS) {
            want = 0;
        }
        if want == 0 {
            self.charge_started = None;
        } else if now_ms.wrapping_sub(*self.charge_started.get_or_insert(now_ms)) < CHARGE_START_MS {
            want = want.min(CHARGE_START_MA);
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
        let pack_mv = s.map_or(0, |s| s.cell_mv[..self.profile.series_cells as usize].iter().sum());
        if chg.charge(bus, want, pack_mv).is_ok() {
            self.charging_ma = want;
            return;
        }
        // Unknown state: treat it as charging until a stop is confirmed.
        self.charge_ok_since = None;
        self.charging_ma = if chg.stop(bus).is_ok() { 0 } else { want };
    }

    /// A short press, started after the trip or heat stop, clears it on release. Nothing else in the firmware does,
    /// a charger included: the pack can't tell a new plug-in from the robot switching its 48 V off and on.
    fn reset_on_press<B: I2cBus, F: NorFlash>(
        &mut self,
        now_ms: u32,
        bus: &mut B,
        flash: &mut F,
        down: bool,
        r: &AfeReading,
    ) -> Result<(), BusError> {
        let was_down = core::mem::replace(&mut self.btn_was_down, down);
        let stopped = self.heat.stop().is_some();
        if !stopped {
            self.shown_since = None;
        } else if !down {
            self.shown_since.get_or_insert(now_ms);
        }
        if down {
            // The press that wakes the pack never gets here: `btn_was_down` starts as true, and the reason comes first.
            let shown = self.shown_since.is_some_and(|t| now_ms.wrapping_sub(t) >= REASON_SHOWN_MS);
            if !was_down && if stopped { shown } else { r.faults.intersects(LATCHED_TRIPS) } {
                self.reset_press = Some(now_ms);
            }
            return Ok(());
        }
        let Some(start) = self.reset_press.take() else { return Ok(()) };
        if !(RESET_PRESS_MS.0..RESET_PRESS_MS.1).contains(&now_ms.wrapping_sub(start)) {
            return Ok(());
        }
        self.heat.read_again(flash);
        if self.heat.is_final() {
            return Ok(()); // no button clears this
        }
        if self.heat.stop().is_some() {
            if !self.may_restart(r) {
                return Ok(()); // still hot or broken: the blink code goes on showing why
            }
            if self.heat.stop() == Some(StopReason::AfeDead) {
                // Let go, keep the chip told to hold its FETs off, and see whether it does. `watch_afe` ends the stop.
                self.afe_dead = false;
                (self.round_at, self.disobeys_since) = (None, None);
                self.afe_retry = Some(now_ms);
                self.check_output();
                return Ok(());
            }
            if r.faults.intersects(LATCHED_TRIPS) {
                self.clearing = Some(now_ms); // the stop ends once the chip has let go
            }
        }
        if r.faults.intersects(LATCHED_TRIPS) {
            return self.afe.clear_trip(bus);
        }
        if self.heat.stop().is_some() {
            // Hold them off again if this fails: the chip may have taken it all the same.
            self.fets_held = false;
            self.afe.block_fets(bus, self.must_hold_but_stop())?;
            self.end_stop(now_ms, flash);
        }
        Ok(())
    }

    /// Temperature warnings for the head. Only warnings: the chip does the cutting off, with or without this firmware.
    fn temp_warnings(&mut self, now_ms: u32, temp_dc: [i16; 2], die_dc: i16) -> FaultFlags {
        let was_hot = self.hot_since.is_some_and(|t| now_ms.wrapping_sub(t) >= TEMP_WARN_MS);
        let hot = |t: i16, (on, off): (i16, i16)| !bad_temp(t) && t >= if was_hot { off } else { on };
        let is_hot = hot(temp_dc[0], CELL_HOT_DC) || hot(temp_dc[1], FET_HOT_DC) || hot(die_dc, DIE_HOT_DC);

        let mut f = FaultFlags::NONE;
        if held(&mut self.hot_since, now_ms, is_hot) {
            f = f.union(FaultFlags::HOT);
        }
        if held(&mut self.sensor_bad_since, now_ms, temp_dc.into_iter().any(bad_temp)) {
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
        let wait = if self.has_dead_cell(&s.cell_mv) { DEAD_CELL_OFF_MS } else { CELL_EMPTY_MS };
        s.tick_ms.wrapping_sub(since) >= wait
    }

    /// Whether the chip cut an empty pack off `EMPTY_CUT_MS` ago, with no adapter. Only the button or a charger brings
    /// it back then. A cell too low to be merely empty is left to `is_empty_pack`, which has to look at it for longer.
    /// So is a pack that was empty when it woke: it can't come back by itself, and the neck needs over 2 s from its
    /// wake-up pulse to the charge.
    fn empty_cut(&mut self, s: &BmsSample, adapter: bool) -> bool {
        self.not_empty_seen |= s.cell_mv[..self.profile.series_cells as usize].iter().all(|&c| c >= CELL_EMPTY_MV);
        if adapter || !self.not_empty_seen || !s.faults.intersects(FaultFlags::UVP) || self.has_dead_cell(&s.cell_mv) {
            self.empty_cut_since = None;
            return false;
        }
        s.tick_ms.wrapping_sub(*self.empty_cut_since.get_or_insert(s.tick_ms)) >= EMPTY_CUT_MS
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
        self.keep_afe_ready(now_ms, bus, flash);
        let reading = match self.afe.poll(bus) {
            Ok(r) => r,
            Err(e) => {
                self.recheck = true;
                self.recovered_since = None;
                self.rint.interrupt();
                self.cell_low_since = None;
                self.dead_since = None;
                self.watch_afe(now_ms, flash, None);
                io.set_afe_dead(self.holds_fets_itself());
                self.save_stop(now_ms, flash);
                self.run_charger(now_ms, bus, None, io.chg_ok());
                return Err(e);
            }
        };
        self.coldest_dc = reading.coldest_dc;
        if self.chip_fresh && now_ms.wrapping_sub(*self.fresh_since.get_or_insert(now_ms)) >= FET_WAIT_MS {
            self.chip_fresh = false;
        }
        self.note_heat_stop(&reading);
        self.note_trip(&reading);
        self.slow_trip(now_ms, reading.pack_ma);
        self.watch_output(now_ms, bus, &reading);
        self.watch_afe(now_ms, flash, Some(&reading));
        io.set_afe_dead(self.holds_fets_itself());
        self.finish_clearing(now_ms, flash, reading.faults);
        self.confirm_dead_cell(now_ms, &reading);
        self.limit_low_charge(now_ms, flash, &reading);
        self.hold_heat_stop(now_ms, bus, flash);
        self.hold_dead_cell(now_ms, bus, &reading.cell_mv);
        self.prove_shorts(now_ms, flash);
        let stopped = match self.heat.stop() {
            // For the head both mean: replace the pack. `stop` tells them apart.
            Some(StopReason::DeadCell | StopReason::ShortedOften | StopReason::WontCharge | StopReason::OutputLive | StopReason::AfeDead) => FaultFlags::DEAD_CELL,
            Some(StopReason::ShortCircuit) => FaultFlags::SCD,
            Some(StopReason::Overcurrent) => FaultFlags::OCD2,
            Some(_) => FaultFlags::OTD,
            None => FaultFlags::NONE,
        };
        let sample = BmsSample {
            tick_ms: now_ms,
            cell_mv: reading.cell_mv,
            pack_ma: reading.pack_ma,
            temp_dc: reading.temp_dc,
            faults: reading.faults.union(stopped).union(self.temp_warnings(now_ms, reading.temp_dc, reading.die_dc)),
        };

        self.soc_pct = self.estimate_soc(sample.cell_mv);
        // The coldest cell has the highest resistance. A broken sensor stands for all of them.
        let cells_known = !bad_temp(sample.temp_dc[0]);
        let cell_temp = Some(reading.coldest_dc).filter(|_| cells_known);
        self.rint.update(now_ms, self.profile.series_cells as usize, sample.cell_mv, sample.pack_ma, cell_temp);
        self.restarted = self.restarted.filter(|(_, t)| now_ms.wrapping_sub(*t) < STOP_REPORT_MS);

        // 1) Pre/post-trigger flight recorder -> W25Q32 sector flush on freeze
        let mut fault_log_flushed_slot = None;
        if self.recorder.push(sample) {
            let slot = self.flash_log.flush_recorder(flash, &self.recorder)?;
            self.recorder.rearm();
            fault_log_flushed_slot = Some(slot);
        }

        // 2) Charger (head variant only)
        self.run_charger(now_ms, bus, Some(&sample), io.chg_ok());
        let charging = io.chg_ok() && sample.pack_ma > 50;

        // 3) 1-button + 4-LED fuel-gauge UX + ship mode
        let down = io.button_pressed();
        self.reset_on_press(now_ms, bus, flash, down, &reading)?;
        let (leds, action) = self.ui.step(
            now_ms,
            down,
            self.soc_pct,
            charging,
            sample.faults,
        );
        io.set_leds(leds);

        self.listen(now_ms, io);
        let told = self.swap_due(&sample) || action == UiAction::EnterShipMode;
        let mut ship_mode_entered = false;
        if self.should_switch_off(&sample, io.chg_ok(), told) || self.off_since.is_some() {
            if now_ms.wrapping_sub(*self.off_since.get_or_insert(now_ms)) < OFF_GIVE_UP_MS {
                io.set_afe_rst_shut(true);
                self.afe.enter_ship_mode(bus)?;
                ship_mode_entered = true;
            } else {
                io.set_afe_rst_shut(false);
                (self.off_since, self.swap_since, self.swap_quiet_since) = (None, None, None);
                // The chip may have opened its FETs on the way, so set it up again. That keeps a stopped pack off.
                self.afe_ready = false;
            }
        }

        // 4) Periodic telemetry frame publish (10 Hz)
        let mut telemetry_published = false;
        if now_ms.wrapping_sub(self.last_telem_ms) >= TELEMETRY_PERIOD_MS {
            let burst_w = self.rint.max_burst_watts(sample.cell_mv, self.profile.max_discharge_ma as u32);
            // After an unclear answer it stands still, which is the safe side.
            if self.new_round(now_ms, bus) | core::mem::take(&mut self.round_seen) {
                self.frame_count = (self.frame_count + 1) & 0x0F;
            }
            let whole_deg = |t: i16| if cells_known { t.div_euclid(10) as i8 } else { NO_TEMP };
            let frame = TelemetryFrame {
                soc_pct: self.soc_pct,
                soh_pct: self.rint.soh_percent(),
                cell_mv: sample.cell_mv,
                pack_ma: sample.pack_ma,
                rint_tenths_mohm: self.rint.rint_tenths_mohm(),
                max_burst_w: burst_w,
                faults: sample.faults,
                cell_temp_c: whole_deg(sample.temp_dc[0]),
                stop: self.stop_code(),
                rint_updates: self.rint.shown_count(),
                state: self.state(&sample, io.chg_ok(), reading.fets_on),
                count: self.frame_count,
                shorts_total: self.heat.shorts_total(),
                coldest_cell_c: whole_deg(reading.coldest_dc),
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
