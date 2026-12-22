//! TI `BQ7695202PFBR` I2C + CRC-8 AFE driver (`hart-bms-lv` `U1`).
//!
//! The `-02` OTP variant uses 7-bit I2C address `0x08` with SMBus CRC-8 enabled on every
//! byte pair per TI SLUSE13B §9.2 and powers `REG1 = 3.3 V` out of reset.

use crate::board::PackProfile;
use crate::hal::{BusError, I2cBus};
use crate::hdq::crc8_smbus;
use crate::FaultFlags;

/// 7-bit I2C address of `BQ7695202PFBR`.
pub const BQ76952_ADDR: u8 = 0x08;

/// Direct command register addresses (TI SLUSE13B Table 12-1).
pub mod cmd {
    pub const SAFETY_STATUS_A: u8 = 0x03;
    pub const SAFETY_STATUS_B: u8 = 0x05;
    pub const BATTERY_STATUS: u8 = 0x12;
    pub const CELL1_VOLTAGE: u8 = 0x14;
    pub const CELL2_VOLTAGE: u8 = 0x16;
    pub const CELL16_VOLTAGE: u8 = 0x32;
    pub const STACK_VOLTAGE: u8 = 0x34;
    pub const CC2_CURRENT: u8 = 0x3A;
    pub const SUBCMD_LOW: u8 = 0x3E;
    pub const TRANSFER_BUF: u8 = 0x40;
    pub const TRANSFER_CKSUM: u8 = 0x60;
    pub const INT_TEMP: u8 = 0x68;
    pub const TS1_TEMP: u8 = 0x70;
    pub const TS3_TEMP: u8 = 0x74;
    pub const FET_STATUS: u8 = 0x7F;
}

/// Subcommands written to `0x3E` / `0x3F`.
pub mod subcmd {
    pub const SHUTDOWN: u16 = 0x000F;
    /// Toggles `FET_EN`: read `MANUFACTURING_STATUS` first.
    pub const FET_ENABLE: u16 = 0x0022;
    pub const MANUFACTURING_STATUS: u16 = 0x0057;
    pub const ALL_FETS_OFF: u16 = 0x0095;
    pub const ALL_FETS_ON: u16 = 0x0096;
    pub const SET_CFGUPDATE: u16 = 0x0090;
    pub const EXIT_CFGUPDATE: u16 = 0x0092;
}

/// One data-memory setting: address, value, size in bytes (1 or 2).
type Setting = (u16, u16, usize);

/// Every BQ76952 setting this firmware relies on (addresses: SLUUBY2B Table 13-52).
/// Overcurrent, undervoltage and short-circuit levels are not here yet: they stay at the factory settings.
const fn settings(p: &PackProfile) -> [Setting; 18] {
    [
        (0x9304, p.vcell_mode_mask, 2), // VCell Mode
        (0x92FD, 0x07, 1),              // TS1: thermistor, cell temperature
        (0x92FF, 0x0B, 1),              // TS3: thermistor, reported only
        (0x9278, (p.cell_ovp_mv as u32 * 10 / 506) as u16, 1), // COV threshold, 50.6 mV steps
        (0x9279, 74, 2),                // COV delay, 0.25 s (the backup waits 4 s)
        (0x927C, 2, 1),                 // COV recovery, 0.1 V lower
        (0x9261, 0x88, 1),              // enabled A: SCD, COV
        (0x9262, 0x11, 1),              // enabled B: OTC, UTC
        (0x9263, 0x02, 1),              // enabled C: host watchdog
        (0x9265, 0x98, 1),              // CHG FET opens on SCD, OCC, COV
        (0x9266, 0xD5, 1),              // ... on OTC, UTC and chip or FET temperature
        (0x9267, 0x56, 1),              // ... on the host watchdog
        (0x926B, 0xE2, 1),              // DSG FET opens on the host watchdog
        (0x929A, 45, 1),                // OTC, degC
        (0x929C, 40, 1),                // OTC recovery
        (0x92A6, 0, 1),                 // UTC, degC
        (0x92A8, 5, 1),                 // UTC recovery
        (0x92B2, 5, 2),                 // host watchdog, s
    ]
}

/// Reads of a busy chip before giving up.
const READY_TRIES: usize = 1000;

/// Decoded snapshot from one `BQ76952` poll.
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq)]
pub struct AfeReading {
    /// Active cell voltages in mV (`[c1, c2, c3]`; `c3 == 0` on 2S `mini`).
    pub cell_mv: [u16; 3],
    /// Signed CC2 current in mA (positive = charge, negative = discharge; 2 mOhm shunt -> 0.5 mA/LSB scaling).
    pub pack_ma: i32,
    /// `[middle_cell_ntc_dc, mosfet_ntc_dc]` in 0.1 degC.
    pub temp_dc: [i16; 2],
    /// Decoded `Safety Status A/B` bitmask.
    pub faults: FaultFlags,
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

    /// Write every setting, read each one back, and only then allow the FETs to turn on.
    /// On any error the FETs stay off.
    pub fn configure<B: I2cBus>(&self, bus: &mut B, profile: &PackProfile) -> Result<(), BusError> {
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
        self.send_subcmd(bus, subcmd::ALL_FETS_ON)
    }

    fn fets_enabled<B: I2cBus>(&self, bus: &mut B) -> Result<bool, BusError> {
        Ok(self.read_sub(bus, subcmd::MANUFACTURING_STATUS, 2)? & (1 << 4) != 0)
    }

    /// Request hardware `SHUTDOWN` (ship mode) — requires two consecutive `SHUTDOWN` subcommands per TI spec.
    pub fn enter_ship_mode<B: I2cBus>(&self, bus: &mut B) -> Result<(), BusError> {
        self.send_subcmd(bus, subcmd::SHUTDOWN)?;
        self.send_subcmd(bus, subcmd::SHUTDOWN)
    }

    /// Poll active cell voltages, CC2 pack current, TS1/TS3 NTC temperatures, and Safety Status A/B.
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

        // BQ76952 CC2 default userA = 1 mA with 1 mOhm; on our 2 mOhm Kelvin shunt, 1 LSB = 0.5 mA.
        let cc2_raw = self.read_u16(bus, cmd::CC2_CURRENT)? as i16;
        let pack_ma = (cc2_raw as i32) / 2;

        // Temperatures are reported in 0.1 K -> convert to 0.1 degC by subtracting 2731.5 (~2732).
        let ts1_dk = self.read_u16(bus, cmd::TS1_TEMP)? as i32;
        let ts3_dk = self.read_u16(bus, cmd::TS3_TEMP)? as i32;
        let temp_dc = [(ts1_dk - 2732) as i16, (ts3_dk - 2732) as i16];

        let sa = self.read_reg_crc::<B, 1>(bus, cmd::SAFETY_STATUS_A)?[0];
        let sb = self.read_reg_crc::<B, 1>(bus, cmd::SAFETY_STATUS_B)?[0];
        let faults = decode_safety_status(sa, sb);

        Ok(AfeReading {
            cell_mv: [c1, c2, c3],
            pack_ma,
            temp_dc,
            faults,
        })
    }
}

/// Map `BQ76952` `Safety Status A` (`0x03`) and `Safety Status B` (`0x05`) bits into `FaultFlags`.
pub fn decode_safety_status(sa: u8, sb: u8) -> FaultFlags {
    let mut f = FaultFlags::NONE;
    if (sa & (1 << 3)) != 0 { f = f.union(FaultFlags::OVP); }  // COV
    if (sa & (1 << 2)) != 0 { f = f.union(FaultFlags::UVP); }  // CUV
    if (sa & (1 << 7)) != 0 { f = f.union(FaultFlags::SCD); }  // SCD
    if (sa & (1 << 6)) != 0 { f = f.union(FaultFlags::OCD2); } // OCD2
    if (sa & (1 << 5)) != 0 { f = f.union(FaultFlags::OCD1); } // OCD1
    if (sb & ((1 << 4) | (1 << 5) | (1 << 6))) != 0 {
        f = f.union(FaultFlags::OTP); // OTC / OTD / OTF
    }
    if (sb & ((1 << 0) | (1 << 1))) != 0 {
        f = f.union(FaultFlags::UTP); // UTC / UTD
    }
    f
}
