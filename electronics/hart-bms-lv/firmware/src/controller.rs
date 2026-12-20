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
use crate::BmsSample;
use crate::w25q32::FlightLogStore;

/// Refresh `BQ25713` 175 s watchdog every 10 s (10,000 ticks @ 1 kHz).
pub const CHARGER_WATCHDOG_PERIOD_MS: u32 = 10_000;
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

    /// Hardware bring-up: configure `BQ76952` cell count & FETs, and init `BQ25713` on `head`.
    pub fn init<B: I2cBus>(&mut self, bus: &mut B) -> Result<(), BusError> {
        self.afe.configure(bus, &self.profile)?;
        if let Some(chg) = &self.charger {
            chg.init(bus)?;
        }
        Ok(())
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
        let reading = self.afe.poll(bus)?;
        let sample = BmsSample {
            tick_ms: now_ms,
            cell_mv: reading.cell_mv,
            pack_ma: reading.pack_ma,
            temp_dc: reading.temp_dc,
            faults: reading.faults,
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

        // 2) Charger safety watchdog (head variant only)
        let charging = io.chg_ok() && sample.pack_ma > 50;
        if let Some(chg) = &self.charger {
            if now_ms.wrapping_sub(self.last_wdog_ms) >= CHARGER_WATCHDOG_PERIOD_MS {
                let allow_charge = sample.faults.is_empty() && sample.temp_dc[0] > -200 && sample.temp_dc[0] < 550;
                chg.service_watchdog(bus, allow_charge)?;
                self.last_wdog_ms = now_ms;
            }
        }

        // 3) 1-button + 4-LED fuel-gauge UX + ship mode
        let (leds, action) = self.ui.step(
            now_ms,
            io.button_pressed(),
            self.soc_pct,
            charging,
            sample.faults,
        );
        io.set_leds(leds);

        let mut ship_mode_entered = false;
        if action == UiAction::EnterShipMode {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bq25713::{BQ25713_ADDR, EXPECTED_DEV_ID, EXPECTED_MFR_ID};
    use crate::bq76952::{cmd, BQ76952_ADDR};
    use crate::hdq::crc8_smbus;
    use crate::ui::LedBar;
    use crate::w25q32::LOG_PARTITION_BASE;
    use crate::FaultFlags;

    struct MockBus {
        cells: [u16; 3],
        cc2_raw: i16,
        ts1_dk: u16,
        ts3_dk: u16,
        safety_a: u8,
        safety_b: u8,
        writes: Vec<(u8, Vec<u8>)>,
    }

    impl MockBus {
        fn new(cells: [u16; 3], pack_ma: i32) -> Self {
            Self {
                cells,
                cc2_raw: (pack_ma * 2) as i16,
                ts1_dk: 2982, // 25.0 C
                ts3_dk: 3032, // 30.0 C
                safety_a: 0,
                safety_b: 0,
                writes: Vec::new(),
            }
        }

        fn pack_crc_read(addr: u8, reg: u8, data: &[u8], out: &mut [u8]) {
            let aw = addr << 1;
            let ar = aw | 1;
            for (i, &b) in data.iter().enumerate() {
                out[i * 2] = b;
                out[i * 2 + 1] = if i == 0 {
                    crc8_smbus(&[aw, reg, ar, b])
                } else {
                    crc8_smbus(&[b])
                };
            }
        }
    }

    impl I2cBus for MockBus {
        fn write(&mut self, addr: u8, bytes: &[u8]) -> Result<(), BusError> {
            self.writes.push((addr, bytes.to_vec()));
            Ok(())
        }

        fn write_read(&mut self, addr: u8, write: &[u8], read: &mut [u8]) -> Result<(), BusError> {
            let reg = write[0];
            if addr == BQ76952_ADDR {
                match reg {
                    cmd::CELL1_VOLTAGE => Self::pack_crc_read(addr, reg, &self.cells[0].to_le_bytes(), read),
                    cmd::CELL2_VOLTAGE => Self::pack_crc_read(addr, reg, &self.cells[1].to_le_bytes(), read),
                    cmd::CELL16_VOLTAGE => Self::pack_crc_read(addr, reg, &self.cells[2].to_le_bytes(), read),
                    cmd::CC2_CURRENT => Self::pack_crc_read(addr, reg, &self.cc2_raw.to_le_bytes(), read),
                    cmd::TS1_TEMP => Self::pack_crc_read(addr, reg, &self.ts1_dk.to_le_bytes(), read),
                    cmd::TS3_TEMP => Self::pack_crc_read(addr, reg, &self.ts3_dk.to_le_bytes(), read),
                    cmd::SAFETY_STATUS_A => Self::pack_crc_read(addr, reg, &[self.safety_a], read),
                    cmd::SAFETY_STATUS_B => Self::pack_crc_read(addr, reg, &[self.safety_b], read),
                    _ => return Err(BusError::Nack),
                }
                return Ok(());
            }
            if addr == BQ25713_ADDR {
                match reg {
                    crate::bq25713::reg::MANUFACTURER_ID => {
                        read[0] = EXPECTED_MFR_ID;
                        read[1] = EXPECTED_DEV_ID;
                        return Ok(());
                    }
                    crate::bq25713::reg::CHARGER_STATUS => {
                        read[0] = 0x00;
                        read[1] = 0x84; // AC_PRESENT + FAST_CHARGING
                        return Ok(());
                    }
                    _ => return Err(BusError::Nack),
                }
            }
            Err(BusError::Nack)
        }
    }

    struct MockFlash {
        mem: Vec<u8>,
    }

    impl MockFlash {
        fn new() -> Self {
            Self { mem: vec![0xFF; 64 * 4096] }
        }
    }

    impl NorFlash for MockFlash {
        fn erase_sector(&mut self, addr: u32) -> Result<(), BusError> {
            let off = (addr - LOG_PARTITION_BASE) as usize;
            self.mem[off..off + 4096].fill(0xFF);
            Ok(())
        }
        fn write_page(&mut self, addr: u32, data: &[u8]) -> Result<(), BusError> {
            let off = (addr - LOG_PARTITION_BASE) as usize;
            self.mem[off..off + data.len()].copy_from_slice(data);
            Ok(())
        }
        fn read(&mut self, addr: u32, out: &mut [u8]) -> Result<(), BusError> {
            let off = (addr - LOG_PARTITION_BASE) as usize;
            out.copy_from_slice(&self.mem[off..off + out.len()]);
            Ok(())
        }
    }

    struct MockIo {
        btn: bool,
        chg_ok: bool,
        leds: LedBar,
        rst_shut: bool,
        last_telem: Option<[u8; 24]>,
    }

    impl MockIo {
        fn new() -> Self {
            Self { btn: false, chg_ok: false, leds: LedBar::default(), rst_shut: false, last_telem: None }
        }
    }

    impl BoardIo for MockIo {
        fn button_pressed(&self) -> bool { self.btn }
        fn afe_alert_active(&self) -> bool { false }
        fn chg_ok(&self) -> bool { self.chg_ok }
        fn set_leds(&mut self, bar: LedBar) { self.leds = bar; }
        fn set_afe_rst_shut(&mut self, asserted: bool) { self.rst_shut = asserted; }
        fn publish_telemetry(&mut self, frame: &[u8; 24]) { self.last_telem = Some(*frame); }
    }

    #[test]
    fn head_3s_init_fault_flash_and_telemetry() {
        let mut ctrl = BmsController::new(PackVariant::Head3S);
        let mut bus = MockBus::new([4000, 4010, 4005], -2500);
        let mut flash = MockFlash::new();
        let mut io = MockIo::new();

        ctrl.init(&mut bus).unwrap();
        // Verify both BQ76952 and BQ25713 were programmed on head
        assert!(bus.writes.iter().any(|(a, _)| *a == BQ76952_ADDR));
        assert!(bus.writes.iter().any(|(a, _)| *a == BQ25713_ADDR));

        // Run 80 normal ticks, then trigger SCD fault and capture 20 post-trigger samples
        for t in 1..=80 {
            let rep = ctrl.tick_1ms(t, &mut bus, &mut flash, &mut io).unwrap();
            assert_eq!(rep.fault_log_flushed_slot, None);
        }
        bus.safety_a = 1 << 7; // SCD
        let mut flushed = None;
        for t in 81..=105 {
            let rep = ctrl.tick_1ms(t, &mut bus, &mut flash, &mut io).unwrap();
            if let Some(s) = rep.fault_log_flushed_slot {
                flushed = Some(s);
            }
        }
        assert_eq!(flushed, Some(0));
        assert_eq!(ctrl.flash_log().written_total(), 1);

        // Verify persisted CRC-32 flight-recorder sector in W25Q32
        let hdr = ctrl.flash_log().read_slot_header(&mut flash, 0).unwrap().unwrap();
        assert_eq!(hdr.trigger_faults, FaultFlags::SCD);
        assert_eq!(hdr.sample_count, 100);

        // Verify HDQ telemetry frame decoded cleanly with fault bit set
        let frame = TelemetryFrame::decode(&io.last_telem.unwrap()).unwrap();
        assert_eq!(frame.cell_mv, [4000, 4010, 4005]);
        assert_eq!(frame.faults, FaultFlags::SCD);
    }

    #[test]
    fn mini_2s_skips_charger_uses_vc16_and_enters_ship_mode() {
        let mut ctrl = BmsController::new(PackVariant::Mini2S);
        // On 2S mini, cell 1 is VC1 and cell 2 is VC16 (stored in MockBus.cells[2])
        let mut bus = MockBus::new([3900, 0, 3910], -5000);
        let mut flash = MockFlash::new();
        let mut io = MockIo::new();

        ctrl.init(&mut bus).unwrap();
        // Charger U5 is DNP on mini -> zero I2C transactions to 0x6B
        assert!(!bus.writes.iter().any(|(a, _)| *a == BQ25713_ADDR));

        let rep = ctrl.tick_1ms(100, &mut bus, &mut flash, &mut io).unwrap();
        assert_eq!(rep.sample.cell_mv, [3900, 3910, 0]);
        assert!(rep.telemetry_published);

        // Long-hold SW1 for 3000 ms -> enters ship mode
        io.btn = true;
        let _ = ctrl.tick_1ms(1000, &mut bus, &mut flash, &mut io).unwrap();
        let rep = ctrl.tick_1ms(4000, &mut bus, &mut flash, &mut io).unwrap();
        assert!(rep.ship_mode_entered);
        assert!(io.rst_shut);
    }
}
