//! TI `BQ25713RSNR` 1–4S NVDC buck-boost charger driver (`hart-bms-lv` `U5`, `head` variant only).
//!
//! 7-bit I2C address `0x6B`, 16-bit little-endian SMBus registers (no PEC).
//! Enforces Muni's 4.15 V/cell robot-full target (`12,450 mV` on 3S `head`) and caps input
//! current at `1,800 mA`, under the lowest trip (2.31 A) of `nogn`'s `PACK_CHG` eFuse.

use crate::board::PackProfile;
use crate::hal::{BusError, I2cBus};

/// 7-bit I2C address of `BQ25713`.
pub const BQ25713_ADDR: u8 = 0x6B;

pub mod reg {
    pub const CHARGE_OPTION_0: u8 = 0x00;
    pub const CHARGE_CURRENT: u8 = 0x02;
    pub const MAX_CHARGE_VOLTAGE: u8 = 0x04;
    pub const INPUT_VOLTAGE: u8 = 0x0A;
    /// Low byte first, like the others: 0x0C is unused and 0x0D holds the voltage.
    pub const MIN_SYSTEM_VOLTAGE: u8 = 0x0C;
    pub const IIN_HOST: u8 = 0x0E;
    pub const CHARGER_STATUS: u8 = 0x20;
    pub const CHARGE_OPTION_1: u8 = 0x30;
    pub const PROCHOT_STATUS: u8 = 0x22;
    pub const MANUFACTURER_ID: u8 = 0x2E;
    pub const DEVICE_ID: u8 = 0x2F;
}

/// Expected TI `BQ25713` manufacturer ID (`0x40`) and device ID (`0x88`).
pub const EXPECTED_MFR_ID: u8 = 0x40;
pub const EXPECTED_DEV_ID: u8 = 0x88;

/// ChargeOption0: watchdog 175 s, 800 kHz, `EN_LDO` on (the 384 mA clamp on a low pack), charging not inhibited.
pub const CHARGE_OPTION_0: u16 = 0x620E;
/// The charger draws less once its input falls to this. The neck gives 11.2 to 12.0 V. The chip's own choice, 1.28 V below
/// the voltage without load, would hold a weak contact at any level.
pub const INPUT_VOLTAGE_MV: u16 = 10_496;
/// The chip's own minimum system voltage for three cells. Never set higher: below it `Q7` drops the difference as heat.
pub const MAX_MIN_SYSTEM_MV: u16 = 9_216;
/// How far to keep it above a low pack at least, so the clamp stays on.
pub const MIN_SYSTEM_MARGIN_MV: u16 = 200;

/// Decoded `BQ25713` charger status snapshot.
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq)]
pub struct ChargerState {
    pub ac_present: bool,
    pub fast_charging: bool,
    pub pre_charging: bool,
    pub fault_acov: bool,
    pub fault_batoc: bool,
}

/// `BQ25713` driver instance (`head` variant).
#[derive(Copy, Clone, Debug)]
pub struct Bq25713 {
    addr: u8,
    max_charge_mv: u16,
    charge_current_ma: u16,
    input_limit_ma: u16,
}

impl Bq25713 {
    /// Returns `Some(driver)` for variants that populate `U5` (`head`), or `None` when DNP (`mini`).
    pub const fn from_profile(profile: &PackProfile) -> Option<Self> {
        let (Some(ibat), Some(iin)) = (profile.charger_ibat_ma, profile.charger_iin_ma) else {
            return None;
        };
        Some(Self {
            addr: BQ25713_ADDR,
            max_charge_mv: profile.pack_full_mv(),
            charge_current_ma: ibat,
            input_limit_ma: iin,
        })
    }

    fn write_u16<B: I2cBus>(&self, bus: &mut B, r: u8, val: u16) -> Result<(), BusError> {
        let b = val.to_le_bytes();
        bus.write(self.addr, &[r, b[0], b[1]])
    }

    fn read_u16<B: I2cBus>(&self, bus: &mut B, r: u8) -> Result<u16, BusError> {
        let mut out = [0u8; 2];
        bus.write_read(self.addr, &[r], &mut out)?;
        Ok(u16::from_le_bytes(out))
    }

    /// Encode charge current in `BQ25713` `0x02` format (64 mA/LSB in bits `[12:6]`, 10 mOhm `RAC`/`RSR`).
    #[inline]
    pub const fn encode_charge_current(ma: u16) -> u16 {
        let clamped = if ma > 8128 { 8128 } else { ma };
        (clamped / 64) << 6
    }

    /// Encode max charge voltage in `BQ25713` `0x04` format (8 mV/LSB in bits `[14:3]`).
    #[inline]
    pub const fn encode_charge_voltage(mv: u16) -> u16 {
        let clamped = if mv > 19_200 { 19_200 } else { mv };
        (clamped / 8) << 3
    }

    /// Encode host input current limit in `BQ25713` `0x0E` format (50 mA/LSB in bits `[14:8]`).
    #[inline]
    pub const fn encode_iin_host(ma: u16) -> u16 {
        let clamped = if ma > 6400 { 6400 } else { ma };
        (clamped / 50) << 8
    }

    /// Encode the input voltage limit in `BQ25713` `0x0A` format (64 mV/LSB in bits `[13:6]`, 3.2 V offset).
    #[inline]
    pub const fn encode_input_voltage(mv: u16) -> u16 {
        (mv.saturating_sub(3_200) / 64) << 6
    }

    /// Minimum system voltage for a pack at `pack_mv`, in the chip's 256 mV steps: just above a low pack.
    /// `Q7` then drops 0.2 to 0.46 V instead of up to 3.2 V, 0.3 W at most with every tolerance and the clamp's 384 mA.
    #[inline]
    pub const fn min_system_mv(pack_mv: u16) -> u16 {
        let mv = pack_mv.saturating_add(MIN_SYSTEM_MARGIN_MV).div_ceil(256).saturating_mul(256);
        if mv > MAX_MIN_SYSTEM_MV { MAX_MIN_SYSTEM_MV } else { mv }
    }

    /// Verify TI ID registers, clear low-power mode, set the limits, and leave the charger at 0 A.
    pub fn init<B: I2cBus>(&self, bus: &mut B) -> Result<(), BusError> {
        let mut ids = [0u8; 2];
        bus.write_read(self.addr, &[reg::MANUFACTURER_ID], &mut ids)?;
        if ids[0] != EXPECTED_MFR_ID || ids[1] != EXPECTED_DEV_ID {
            return Err(BusError::InvalidResponse);
        }
        self.hold_off(bus)?;
        self.set_limits(bus, MAX_MIN_SYSTEM_MV)
    }

    /// Write a register and read it back.
    fn set_u16<B: I2cBus>(&self, bus: &mut B, r: u8, val: u16) -> Result<(), BusError> {
        self.write_u16(bus, r, val)?;
        if self.read_u16(bus, r)? != val {
            return Err(BusError::InvalidResponse);
        }
        Ok(())
    }

    /// Ask for 0 A.
    pub fn stop<B: I2cBus>(&self, bus: &mut B) -> Result<(), BusError> {
        self.set_u16(bus, reg::CHARGE_CURRENT, 0)
    }

    /// Ask for 0 A and switch off `AUTO_WAKEUP_EN`, with which the charger feeds a low pack 128 mA by itself.
    /// The bit comes back whenever the charger loses power, so repeat this while idle.
    pub fn hold_off<B: I2cBus>(&self, bus: &mut B) -> Result<(), BusError> {
        self.stop(bus)?;
        self.no_wake_up(bus)
    }

    fn no_wake_up<B: I2cBus>(&self, bus: &mut B) -> Result<(), BusError> {
        let opt = self.read_u16(bus, reg::CHARGE_OPTION_1)?;
        self.set_u16(bus, reg::CHARGE_OPTION_1, opt & !1)
    }

    /// Everything that decides how hard and how hot the charger may work, each read back.
    fn set_limits<B: I2cBus>(&self, bus: &mut B, min_system_mv: u16) -> Result<(), BusError> {
        self.set_u16(bus, reg::CHARGE_OPTION_0, CHARGE_OPTION_0)?;
        self.set_u16(bus, reg::MIN_SYSTEM_VOLTAGE, min_system_mv)?;
        self.set_u16(bus, reg::INPUT_VOLTAGE, Self::encode_input_voltage(INPUT_VOLTAGE_MV))?;
        self.set_u16(bus, reg::IIN_HOST, Self::encode_iin_host(self.input_limit_ma))?;
        self.set_u16(bus, reg::MAX_CHARGE_VOLTAGE, Self::encode_charge_voltage(self.max_charge_mv))
    }

    /// Charge a pack at `pack_mv` with `ma`. The limits are set and read back first; if one doesn't hold, nothing charges.
    /// Repeat within 175 s, or the charger's own watchdog drops the current to 0 A.
    pub fn charge<B: I2cBus>(&self, bus: &mut B, ma: u16, pack_mv: u16) -> Result<(), BusError> {
        let ma = if ma > self.charge_current_ma { self.charge_current_ma } else { ma };
        self.no_wake_up(bus)?;
        self.set_limits(bus, Self::min_system_mv(pack_mv))?;
        self.set_u16(bus, reg::CHARGE_CURRENT, Self::encode_charge_current(ma))
    }

    /// Read and decode `ChargerStatus` (`0x20`).
    pub fn read_status<B: I2cBus>(&self, bus: &mut B) -> Result<ChargerState, BusError> {
        let raw = self.read_u16(bus, reg::CHARGER_STATUS)?;
        Ok(ChargerState {
            ac_present: (raw & (1 << 15)) != 0,
            fast_charging: (raw & (1 << 10)) != 0,
            pre_charging: (raw & (1 << 9)) != 0,
            fault_acov: (raw & (1 << 7)) != 0,
            fault_batoc: (raw & (1 << 6)) != 0,
        })
    }
}
