#![cfg_attr(not(test), no_std)]

//! Core `no_std` BMS firmware modules for `hart-bms-lv` (RP2350A + BQ76952 + BQ25713 + W25Q32):
//! - `recorder`: 100 ms pre-trigger fault ring buffer + CRC-32 `W25Q32` flash sector codec
//! - `rint`: online per-cell DC internal resistance (\(R_{\text{int}} = \Delta V / \Delta I\)) & burst power
//! - `ui`: `SW1` 1-button + 4-LED edge fuel-gauge state machine (`D8`, `D10`–`D12`)
//! - `hdq`: `PACK_HDQ` single-wire telemetry frame encoder/decoder with SMBus CRC-8

pub mod board;
pub mod bq25713;
pub mod bq76952;
pub mod controller;
pub mod hal;
pub mod hdq;
pub mod heat_latch;
pub mod low_charge;
pub mod precharge;
pub mod recorder;
pub mod rint;
pub mod ui;
pub mod w25q32;

/// Hardware fault bitmask mirrored from BQ76952 Safety Status A/B/C + BQ25713 PROCHOT.
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq)]
pub struct FaultFlags(pub u16);

impl FaultFlags {
    pub const NONE: Self = Self(0);
    pub const OVP: Self = Self(1 << 0);
    pub const UVP: Self = Self(1 << 1);
    pub const OCD1: Self = Self(1 << 2);
    pub const OCD2: Self = Self(1 << 3);
    pub const SCD: Self = Self(1 << 4);
    pub const OTP: Self = Self(1 << 5);
    pub const UTP: Self = Self(1 << 6);
    pub const PF_FUSE: Self = Self(1 << 7);
    pub const OCD3: Self = Self(1 << 8);
    /// Overcurrent while charging.
    pub const OCC: Self = Self(1 << 9);
    /// Warning: the cells or the FETs are close to the cut-off. Lower the power or shut down cleanly.
    pub const HOT: Self = Self(1 << 10);
    /// Warning: a temperature sensor is missing or shorted. If it's the cells' sensor, the pack switches off.
    pub const TEMP_SENSOR: Self = Self(1 << 11);
    /// Switched off by heat or a broken sensor, and still off until a person presses the button.
    /// `OTP` only means too hot to charge.
    pub const OTD: Self = Self(1 << 12);
    /// A cell went flat below 2.0 V: off for good, replace the pack. The button doesn't clear it.
    pub const DEAD_CELL: Self = Self(1 << 13);

    #[inline]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    #[inline]
    pub const fn contains(self, other: Self) -> bool {
        (self.0 & other.0) == other.0
    }

    #[inline]
    pub const fn intersects(self, other: Self) -> bool {
        (self.0 & other.0) != 0
    }

    #[inline]
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

/// One 1 ms telemetry snapshot from BQ76952 + onboard NTCs.
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq)]
pub struct BmsSample {
    /// Monotonic millisecond timestamp since boot.
    pub tick_ms: u32,
    /// Per-cell voltages in millivolts (Cell 1, Cell 2, Cell 3).
    pub cell_mv: [u16; 3],
    /// Signed pack current in milliamps (positive = charge, negative = discharge).
    pub pack_ma: i32,
    /// Temperatures in 0.1 degC: `[middle_cell_ntc_dc, mosfet_ntc_dc]`.
    pub temp_dc: [i16; 2],
    /// Active fault flags at this sample.
    pub faults: FaultFlags,
}
