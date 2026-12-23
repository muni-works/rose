//! TI `BQ7695202PFBR` I2C + CRC-8 AFE driver (`hart-bms-lv` `U1`).
//!
//! The `-02` OTP variant uses 7-bit I2C address `0x08` with SMBus CRC-8 enabled on every
//! byte pair per TI SLUSE13B §9.2 and powers `REG1 = 3.3 V` out of reset.

use crate::board::PackProfile;
use crate::controller::bad_temp;
use crate::controller::CELL_REFUSE_MV;
use crate::hal::{BusError, I2cBus};
use crate::hdq::crc8_smbus;
use crate::heat_latch::StopReason;
use crate::FaultFlags;

/// 7-bit I2C address of `BQ7695202PFBR`.
pub const BQ76952_ADDR: u8 = 0x08;

/// Direct command register addresses (TI SLUSE13B Table 12-1).
pub mod cmd {
    pub const SAFETY_STATUS_A: u8 = 0x03;
    pub const SAFETY_STATUS_B: u8 = 0x05;
    pub const SAFETY_STATUS_C: u8 = 0x07;
    pub const BATTERY_STATUS: u8 = 0x12;
    pub const CELL1_VOLTAGE: u8 = 0x14;
    pub const CELL2_VOLTAGE: u8 = 0x16;
    pub const CELL16_VOLTAGE: u8 = 0x32;
    pub const STACK_VOLTAGE: u8 = 0x34;
    pub const PACK_VOLTAGE: u8 = 0x36;
    pub const CC2_CURRENT: u8 = 0x3A;
    pub const SUBCMD_LOW: u8 = 0x3E;
    pub const TRANSFER_BUF: u8 = 0x40;
    pub const TRANSFER_CKSUM: u8 = 0x60;
    pub const ALARM_STATUS: u8 = 0x62;
    pub const INT_TEMP: u8 = 0x68;
    pub const TS1_TEMP: u8 = 0x70;
    pub const TS3_TEMP: u8 = 0x74;
    pub const DCHG_TEMP: u8 = 0x78;
    pub const DDSG_TEMP: u8 = 0x7A;
    pub const FET_STATUS: u8 = 0x7F;
}

/// Subcommands written to `0x3E` / `0x3F`.
pub mod subcmd {
    /// `0x000F`, one lower, is DEEPSLEEP: the chip stays on.
    pub const SHUTDOWN: u16 = 0x0010;
    /// Toggles `FET_EN`: read `MANUFACTURING_STATUS` first.
    pub const FET_ENABLE: u16 = 0x0022;
    pub const MANUFACTURING_STATUS: u16 = 0x0057;
    pub const ALL_FETS_OFF: u16 = 0x0095;
    pub const ALL_FETS_ON: u16 = 0x0096;
    pub const SET_CFGUPDATE: u16 = 0x0090;
    pub const EXIT_CFGUPDATE: u16 = 0x0092;
    pub const OCDL_RECOVER: u16 = 0x009B;
    pub const SCDL_RECOVER: u16 = 0x009C;
}

/// One data-memory setting: address, value, size in bytes (1 or 2).
type Setting = (u16, u16, usize);

/// Every BQ76952 setting this firmware relies on (addresses: SLUUBY2B Table 13-37).
/// Discharge levels are for the 2 mOhm shunt and the head pack; the parked 2S pack's still need their own review.
/// A trip latches: SCD clears itself after 5 s and OCD after 3 s, but their latches (SCDL, OCDL) hold the FETs off.
const fn settings(p: &PackProfile) -> [Setting; 59] {
    // The chip is left calibrated for 1 mOhm, so it reads twice the real current.
    let ocd3 = if p.max_discharge_ma > 16_384 { -32_768 } else { -2 * p.max_discharge_ma };
    [
        // Factory value without SLEEP. Asleep (below about 20 mA) the chip measures only every 5 s, needs up to 1 s for
        // fresh values when the load comes back, and keeps the charge FET off.
        (0x9234, 0x2882, 2),
        (0x925F, 0x0002, 2),            // factory value: no charger clears an overcurrent or short-circuit latch
        (0x9275, (p.cell_uvp_mv as u32 * 10 / 506) as u16, 1), // CUV threshold, 50.6 mV steps
        (0x9276, 301, 2),               // CUV delay, 1 s
        (0x927B, 10, 1),                // CUV recovery, 0.5 V higher: a resting empty cell stays off
        (0x9280, 5, 1),                 // OCC, 2 mV steps: 5 A
        (0x9281, 28, 1),                // OCC delay, 0.1 s
        (0x9284, (p.max_discharge_ma / 500) as u16, 1), // OCD2, 2 mV steps: twice the rated current
        (0x9285, 28, 1),                // OCD2 delay, 0.1 s
        (0x9286, if p.max_discharge_ma > 10_000 { 8 } else { 4 }, 1), // SCD: 80 mV = 40 A (2S: 175 mV)
        (0x9287, 3, 1),                 // SCD delay, 30 us
        (0x928A, ocd3 as u16, 2),       // OCD3: the rated current
        (0x928C, 1, 1),                 // OCD3 delay, 1 s
        (0x928D, -100i16 as u16, 2),    // OCD clears at no load; at the factory +200 mA the button couldn't reset it
        (0x928F, 1, 1),                 // OCDL: latch on the first trip
        (0x9290, 4, 1),                 // OCDL counter, s: TI wants it above the 3 s recovery
        (0x9295, 1, 1),                 // SCDL: latch on the first trip
        (0x9296, 6, 1),                 // SCDL counter, s: above SCD's 5 s recovery. The button takes this long to act
        (0x9269, 0xE4, 1),              // DSG FET opens on SCD, OCD, CUV
        (0x923F, CELL_REFUSE_MV, 2),    // the chip shuts itself down when a cell stays below this...
        (0x9243, 30, 1),                // ... for this long, s: the firmware has to confirm a dead cell first
        (0x9304, p.vcell_mode_mask, 2), // VCell Mode
        (0x92FD, 0x07, 1),              // TS1: thermistor, cell temperature
        // TS2 is the wake-up pin and must never measure: awake, the button's pull-up lifts it to 2.9 V, above what the
        // chip allows there.
        (0x92FE, 0x00, 1),
        (0x9301, if p.series_cells == 3 { 0x07 } else { 0 }, 1), // DCHG and DDSG: thermistors on the two cells
        (0x9302, if p.series_cells == 3 { 0x07 } else { 0 }, 1), // beside the yaw motor. The chip acts on the hottest
        (0x92FF, 0x0F, 1),              // TS3: thermistor, FET temperature
        (0x9278, (p.cell_ovp_mv as u32 * 10 / 506) as u16, 1), // COV threshold, 50.6 mV steps
        (0x9279, 74, 2),                // COV delay, 0.25 s (the backup waits 4 s)
        (0x927C, 2, 1),                 // COV recovery, 0.1 V lower
        (0x9261, 0xDC, 1),              // enabled A: SCD, OCD2, OCC, COV, CUV
        (0x9262, 0xF3, 1),              // enabled B: OTF, OTINT, OTD, OTC, UTD, UTC
        (0x9263, 0xE2, 1),              // enabled C: OCD3, SCDL, OCDL, host watchdog
        (0x9265, 0x98, 1),              // CHG FET opens on SCD, OCC, COV
        (0x9266, 0xD5, 1),              // ... on OTC, UTC, OTF, OTINT
        (0x9267, 0x56, 1),              // ... on the host watchdog
        (0x926A, 0xE6, 1),              // DSG FET opens on OTD, UTD, OTF, OTINT
        (0x926B, 0xE2, 1),              // DSG FET opens on OCD3, both latches and the host watchdog
        // Charging: the firmware stops at 45 degC. This is the backup if it fails, 8 degC below the 60 degC on the cells'
        // public sheets (P50B, P28A). Another cell: check its sheet first, and go back to 45 until then.
        (0x929A, 52, 1),                // OTC, degC
        (0x929C, 48, 1),                // OTC recovery: above 45, so it never holds back a charge the firmware allows
        // The open charge FET would carry the head's load through its body diode. The chip closes it by itself when the
        // pack delivers more than this (it reads twice the real current).
        (0x9308, 0x0D, 1),              // factory value: FETs in series, body diode protection on
        (0x9273, 50, 2),                // factory value: 25 mA
        (0x92A6, 0, 1),                 // UTC, degC
        (0x92A8, 5, 1),                 // UTC recovery
        // Discharge: the cell's published limit is 60 degC. The long delays give the head time to shut down
        // when a sensor shorts (reads hot) or comes off (reads cold), since the chip can't tell.
        (0x929D, 57, 1),                // OTD, degC
        (0x929E, 20, 1),                // OTD delay, s
        (0x929F, 50, 1),                // OTD recovery
        (0x92A9, -30i8 as u8 as u16, 1), // UTD, degC: a missing sensor
        (0x92AA, 60, 1),                // UTD delay, s
        (0x92AB, -25i8 as u8 as u16, 1), // UTD recovery
        (0x92A0, 80, 1),                // OTF, degC
        (0x92A1, 20, 1),                // OTF delay, s
        (0x92A2, 65, 1),                // OTF recovery
        // The chip's own temperature: the backup for a FET sensor that came off, which reads cold.
        (0x92A3, 85, 1),                // OTINT, degC
        (0x92A4, 20, 1),                // OTINT delay, s
        (0x92A5, 80, 1),                // OTINT recovery
        (0x92AF, 3, 1),                 // time below a recovery level before a trip clears, s
        (0x92B2, 5, 2),                 // host watchdog, s
        (0x926D, 0xF880, 2),            // factory alarms, and FULLSCAN: see `new_scan`
    ]
}

/// Reads of a busy chip before giving up.
const READY_TRIES: usize = 1000;

/// Decoded snapshot from one `BQ76952` poll.
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq)]
pub struct AfeReading {
    /// Active cell voltages in mV (`[c1, c2, c3]`; `c3 == 0` on 2S `mini`).
    pub cell_mv: [u16; 3],
    /// The whole stack, measured separately, in mV.
    pub stack_mv: u16,
    /// The output, behind both FETs, in mV.
    pub out_mv: u16,
    /// Signed CC2 current in mA (positive = charge, negative = discharge; 2 mOhm shunt -> 0.5 mA/LSB scaling).
    pub pack_ma: i32,
    /// Hottest cell, or the reading of a missing or shorted cell sensor, then the FETs, in 0.1 degC.
    pub temp_dc: [i16; 2],
    /// Coldest cell, in 0.1 degC.
    pub coldest_dc: i16,
    /// The chip's own temperature in 0.1 degC.
    pub die_dc: i16,
    /// Decoded `Safety Status A/B/C` bitmask.
    pub faults: FaultFlags,
    /// The chip reports a short or an overcurrent, and its discharge FET really is off.
    pub tripped: bool,
    /// The discharge FET is told to be closed.
    pub dsg_on: bool,
    /// Both FETs are closed.
    pub fets_on: bool,
    /// The heat or sensor cut-off the chip is in now, if any.
    pub heat_stop: Option<StopReason>,
}

/// Stateful driver handle for `BQ7695202`.
#[derive(Copy, Clone, Debug)]
pub struct Bq76952 {
    addr: u8,
    series_cells: u8,
}

impl Bq76952 {
    pub const fn new(profile: &PackProfile) -> Self {
        Self {
            addr: BQ76952_ADDR,
            series_cells: profile.series_cells,
        }
    }

    /// Write a register with TI `BQ7695202` CRC-8 framing:
    /// Byte 0 = `reg`, then for each payload byte `d[i]`:
    /// - first byte CRC covers `[addr<<1, reg, d[0]]`
    /// - subsequent byte `i` CRC covers `[d[i]]`
    pub fn write_reg_crc<B: I2cBus>(&self, bus: &mut B, reg: u8, payload: &[u8]) -> Result<(), BusError> {
        if payload.is_empty() || payload.len() > 4 {
            return Err(BusError::OutOfRange);
        }
        let mut frame = [0u8; 9];
        frame[0] = reg;
        let addr_w = self.addr << 1;
        let mut idx = 1;
        for (i, &b) in payload.iter().enumerate() {
            frame[idx] = b;
            let crc = if i == 0 {
                crc8_smbus(&[addr_w, reg, b])
            } else {
                crc8_smbus(&[b])
            };
            frame[idx + 1] = crc;
            idx += 2;
        }
        bus.write(self.addr, &frame[..idx])
    }

    /// Read `N` logical bytes (up to 4) from `reg` with CRC-8 verification per TI SLUSE13B §9.2.
    pub fn read_reg_crc<B: I2cBus, const N: usize>(
        &self,
        bus: &mut B,
        reg: u8,
    ) -> Result<[u8; N], BusError> {
        if N == 0 || N > 4 {
            return Err(BusError::OutOfRange);
        }
        let mut raw = [0u8; 8];
        let raw_len = N * 2;
        bus.write_read(self.addr, &[reg], &mut raw[..raw_len])?;

        let addr_w = self.addr << 1;
        let addr_r = (self.addr << 1) | 1;
        let mut out = [0u8; N];
        for i in 0..N {
            let b = raw[i * 2];
            let rx_crc = raw[i * 2 + 1];
            let expected = if i == 0 {
                crc8_smbus(&[addr_w, reg, addr_r, b])
            } else {
                crc8_smbus(&[b])
            };
            if rx_crc != expected {
                return Err(BusError::CrcMismatch);
            }
            out[i] = b;
        }
        Ok(out)
    }

    /// Read a little-endian `u16` direct register.
    pub fn read_u16<B: I2cBus>(&self, bus: &mut B, reg: u8) -> Result<u16, BusError> {
        let b = self.read_reg_crc::<B, 2>(bus, reg)?;
        Ok(u16::from_le_bytes(b))
    }

    /// Issue a command-only subcommand (e.g. `FET_ENABLE`, `SHUTDOWN`).
    pub fn send_subcmd<B: I2cBus>(&self, bus: &mut B, sub: u16) -> Result<(), BusError> {
        self.write_reg_crc(bus, cmd::SUBCMD_LOW, &sub.to_le_bytes())
    }

    /// Write a 1- or 2-byte RAM Data Memory parameter inside `CFGUPDATE` mode.
    fn write_dm<B: I2cBus>(&self, bus: &mut B, (addr, val, len): Setting) -> Result<(), BusError> {
        let [a0, a1] = addr.to_le_bytes();
        let [v0, v1] = val.to_le_bytes();
        let buf = [a0, a1, v0, v1];
        let buf = &buf[..2 + len];
        self.write_reg_crc(bus, cmd::SUBCMD_LOW, buf)?;
        // Transfer checksum = ~(sum of addr + data bytes); the length counts itself and the checksum.
        let sum = buf.iter().fold(0u8, |acc, &x| acc.wrapping_add(x));
        self.write_reg_crc(bus, cmd::TRANSFER_CKSUM, &[!sum, len as u8 + 4])
    }

    /// Read a subcommand result or a data-memory value (at most 2 bytes).
    fn read_sub<B: I2cBus>(&self, bus: &mut B, sub: u16, len: usize) -> Result<u16, BusError> {
        self.send_subcmd(bus, sub)?;
        // The chip echoes the subcommand once its result is in the buffer.
        for _ in 0..READY_TRIES {
            if self.read_u16(bus, cmd::SUBCMD_LOW)? == sub {
                let v = self.read_u16(bus, cmd::TRANSFER_BUF)?;
                return Ok(if len == 1 { v & 0xFF } else { v });
            }
        }
        Err(BusError::Timeout)
    }

    fn wait_cfgupdate<B: I2cBus>(&self, bus: &mut B, on: bool) -> Result<(), BusError> {
        for _ in 0..READY_TRIES {
            if (self.read_u16(bus, cmd::BATTERY_STATUS)? & 1 != 0) == on {
                return Ok(());
            }
        }
        Err(BusError::Timeout)
    }

    /// Compare every setting in the chip with what this firmware wants.
    pub fn verify<B: I2cBus>(&self, bus: &mut B, profile: &PackProfile) -> Result<(), BusError> {
        for (addr, val, len) in settings(profile) {
            if self.read_sub(bus, addr, len)? != val {
                return Err(BusError::InvalidResponse);
            }
        }
        Ok(())
    }

    /// Write every setting, read each one back, and only then allow the FETs to turn on, if `allow_fets`.
    /// On any error the FETs stay off.
    pub fn configure<B: I2cBus>(&self, bus: &mut B, profile: &PackProfile, allow_fets: bool) -> Result<(), BusError> {
        self.send_subcmd(bus, subcmd::ALL_FETS_OFF)?;
        self.send_subcmd(bus, subcmd::SET_CFGUPDATE)?;
        self.wait_cfgupdate(bus, true)?;
        let written = settings(profile).into_iter().try_for_each(|s| self.write_dm(bus, s));
        // Leave CONFIG_UPDATE even after a failed write: the chip protects nothing while in it.
        self.send_subcmd(bus, subcmd::EXIT_CFGUPDATE)?;
        self.wait_cfgupdate(bus, false)?;
        written?;
        self.verify(bus, profile)?;

        if !self.fets_enabled(bus)? {
            self.send_subcmd(bus, subcmd::FET_ENABLE)?;
            if !self.fets_enabled(bus)? {
                return Err(BusError::InvalidResponse);
            }
        }
        self.block_fets(bus, !allow_fets)
    }

    /// Hold every FET off whatever the chip's own protections say, or hand them back to it.
    pub fn block_fets<B: I2cBus>(&self, bus: &mut B, off: bool) -> Result<(), BusError> {
        self.send_subcmd(bus, if off { subcmd::ALL_FETS_OFF } else { subcmd::ALL_FETS_ON })
    }

    pub fn fets_enabled<B: I2cBus>(&self, bus: &mut B) -> Result<bool, BusError> {
        Ok(self.read_sub(bus, subcmd::MANUFACTURING_STATUS, 2)? & (1 << 4) != 0)
    }

    /// Clear a latched overcurrent or short-circuit trip. Only for a person's deliberate action.
    pub fn clear_trip<B: I2cBus>(&self, bus: &mut B) -> Result<(), BusError> {
        self.send_subcmd(bus, subcmd::OCDL_RECOVER)?;
        self.send_subcmd(bus, subcmd::SCDL_RECOVER)
    }

    /// Request hardware `SHUTDOWN` (ship mode) — requires two consecutive `SHUTDOWN` subcommands per TI spec.
    pub fn enter_ship_mode<B: I2cBus>(&self, bus: &mut B) -> Result<(), BusError> {
        self.send_subcmd(bus, subcmd::SHUTDOWN)?;
        self.send_subcmd(bus, subcmd::SHUTDOWN)
    }

    /// Whether the chip has measured all voltages and temperatures anew since this last said yes. It answers reads
    /// from its registers, so one that has stopped measuring would otherwise look healthy.
    pub fn new_scan<B: I2cBus>(&self, bus: &mut B) -> Result<bool, BusError> {
        const FULLSCAN: u16 = 1 << 7;
        if self.read_u16(bus, cmd::ALARM_STATUS)? & FULLSCAN == 0 {
            return Ok(false);
        }
        // Writing a 1 clears that bit and leaves the others.
        self.write_reg_crc(bus, cmd::ALARM_STATUS, &FULLSCAN.to_le_bytes())?;
        Ok(true)
    }

    /// Poll active cell voltages, CC2 pack current, TS1/TS3 NTC temperatures, and Safety Status A/B/C.
    pub fn poll<B: I2cBus>(&self, bus: &mut B) -> Result<AfeReading, BusError> {
        let c1 = self.read_u16(bus, cmd::CELL1_VOLTAGE)?;
        let (c2, c3) = if self.series_cells >= 3 {
            (
                self.read_u16(bus, cmd::CELL2_VOLTAGE)?,
                self.read_u16(bus, cmd::CELL16_VOLTAGE)?,
            )
        } else {
            // 2S mini: Cell 1 = VC1, Cell 2 = VC16 (top cell)
            (self.read_u16(bus, cmd::CELL16_VOLTAGE)?, 0)
        };

        // A cell driven backwards reads negative. That's a flat cell, not one at 65 V.
        let cell_mv = [c1, c2, c3].map(|c| (c as i16).max(0) as u16);
        let stack_mv = self.read_u16(bus, cmd::STACK_VOLTAGE)?.saturating_mul(10); // factory unit: 10 mV
        // The same unit. Can read slightly below 0.
        let out_mv = (self.read_u16(bus, cmd::PACK_VOLTAGE)? as i16).max(0) as u16;
        let out_mv = out_mv.saturating_mul(10);

        // BQ76952 CC2 default userA = 1 mA with 1 mOhm; on our 2 mOhm Kelvin shunt, 1 LSB = 0.5 mA.
        let cc2_raw = self.read_u16(bus, cmd::CC2_CURRENT)? as i16;
        let pack_ma = (cc2_raw as i32) / 2;

        // Temperatures are reported in 0.1 K -> convert to 0.1 degC by subtracting 2731.5 (~2732).
        let mut temp = |r| self.read_u16(bus, r).map(|dk| (dk as i32 - 2732) as i16);
        let middle = temp(cmd::TS1_TEMP)?;
        let cells = if self.series_cells >= 3 { [middle, temp(cmd::DCHG_TEMP)?, temp(cmd::DDSG_TEMP)?] } else { [middle; 3] };
        // A sensor that reads nonsense stands for all of them: nobody knows how hot its cell is.
        let bad = cells.into_iter().find(|&t| bad_temp(t));
        let hottest = cells.into_iter().fold(i16::MIN, i16::max);
        let coldest_dc = cells.into_iter().fold(i16::MAX, i16::min);
        let temp_dc = [bad.unwrap_or(hottest), temp(cmd::TS3_TEMP)?];

        let die_dc = (self.read_u16(bus, cmd::INT_TEMP)? as i32 - 2732) as i16;

        let sa = self.read_reg_crc::<B, 1>(bus, cmd::SAFETY_STATUS_A)?[0];
        let sb = self.read_reg_crc::<B, 1>(bus, cmd::SAFETY_STATUS_B)?[0];
        let sc = self.read_reg_crc::<B, 1>(bus, cmd::SAFETY_STATUS_C)?[0];
        let faults = decode_safety_status(sa, sb, sc);
        // Read after the status: a trip has opened the FET by then.
        let fets = self.read_reg_crc::<B, 1>(bus, cmd::FET_STATUS)?[0];
        let dsg_on = fets & (1 << 2) != 0;

        Ok(AfeReading {
            cell_mv,
            stack_mv,
            out_mv,
            pack_ma,
            temp_dc,
            coldest_dc,
            die_dc,
            faults,
            tripped: faults.intersects(LATCHED_TRIPS) && !dsg_on,
            dsg_on,
            fets_on: fets & 0b101 == 0b101,
            heat_stop: decode_heat_stop(sb),
        })
    }
}

/// The chip holds these until it is told to let go.
pub const LATCHED_TRIPS: FaultFlags =
    FaultFlags::SCD.union(FaultFlags::OCD1).union(FaultFlags::OCD2).union(FaultFlags::OCD3);

/// Which cut-off in `Safety Status B` (`0x05`) opened the discharge FET.
fn decode_heat_stop(sb: u8) -> Option<StopReason> {
    [(5, StopReason::CellsHot), (7, StopReason::FetsHot), (6, StopReason::ChipHot), (1, StopReason::CellSensor)]
        .into_iter()
        .find_map(|(bit, r)| (sb & (1 << bit) != 0).then_some(r))
}

/// Map `BQ76952` `Safety Status A` (`0x03`), `B` (`0x05`) and `C` (`0x07`) bits into `FaultFlags`.
/// A latch reads as the fault behind it: the pack is still off because of it.
pub fn decode_safety_status(sa: u8, sb: u8, sc: u8) -> FaultFlags {
    let mut f = FaultFlags::NONE;
    if (sa & (1 << 3)) != 0 { f = f.union(FaultFlags::OVP); }  // COV
    if (sa & (1 << 2)) != 0 { f = f.union(FaultFlags::UVP); }  // CUV
    if (sa & (1 << 7)) != 0 { f = f.union(FaultFlags::SCD); }  // SCD
    if (sa & (1 << 6)) != 0 { f = f.union(FaultFlags::OCD2); } // OCD2
    if (sa & (1 << 5)) != 0 { f = f.union(FaultFlags::OCD1); } // OCD1
    if (sa & (1 << 4)) != 0 { f = f.union(FaultFlags::OCC); }  // OCC
    if (sc & (1 << 7)) != 0 { f = f.union(FaultFlags::OCD3); } // OCD3
    if (sc & (1 << 6)) != 0 { f = f.union(FaultFlags::SCD); }  // SCDL
    if (sc & (1 << 5)) != 0 { f = f.union(FaultFlags::OCD2); } // OCDL
    if (sb & (1 << 4)) != 0 { f = f.union(FaultFlags::OTP); }  // OTC
    if (sb & ((1 << 5) | (1 << 6) | (1 << 7))) != 0 {
        f = f.union(FaultFlags::OTD); // OTD / OTF / OTINT
    }
    if (sb & ((1 << 0) | (1 << 1))) != 0 {
        f = f.union(FaultFlags::UTP); // UTC / UTD
    }
    f
}
