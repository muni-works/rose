//! Minimal `no_std` hardware abstraction traits for `hart-bms-lv`.
//! Implemented by Embassy RP2350 peripherals on target and in-memory mocks in `cargo test`.

use crate::hdq::HDQ_FRAME_BYTES;
use crate::ui::LedBar;

/// Bus error returned by I2C or flash transactions.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum BusError {
    Nack,
    CrcMismatch,
    Timeout,
    OutOfRange,
    InvalidResponse,
}

/// Blocking 7-bit I2C controller bus (`I2C0` on RP2350A GPIO0/GPIO1).
pub trait I2cBus {
    fn write(&mut self, addr: u8, bytes: &[u8]) -> Result<(), BusError>;
    fn write_read(&mut self, addr: u8, write: &[u8], read: &mut [u8]) -> Result<(), BusError>;
}

/// Sector-addressable NOR flash (`W25Q32JVSSIQ` over RP2350A QSPI).
pub trait NorFlash {
    fn erase_sector(&mut self, addr: u32) -> Result<(), BusError>;
    fn write_page(&mut self, addr: u32, data: &[u8]) -> Result<(), BusError>;
    fn read(&mut self, addr: u32, out: &mut [u8]) -> Result<(), BusError>;
}

/// Board-level discrete GPIO & external telemetry output sink.
pub trait BoardIo {
    /// Returns `true` while `SW1` (`BTN_SENSE`) is pressed.
    fn button_pressed(&self) -> bool;
    /// Returns `true` when `BQ76952` asserts `AFE_ALERT` (active-low on hardware).
    fn afe_alert_active(&self) -> bool;
    /// Returns `true` when `BQ25713` asserts `CHG_OK` (always `false` on `mini`).
    fn chg_ok(&self) -> bool;
    /// Drive the 4 edge fuel-gauge LEDs (`D8`, `D10`–`D12`).
    fn set_leds(&mut self, bar: LedBar);
    /// Drive `AFE_RST_SHUT` (`true` = assert high to trigger `BQ76952` shutdown/reset).
    fn set_afe_rst_shut(&mut self, asserted: bool);
    /// Drive `AFE_DEAD` (GPIO9): `true` opens both FETs without the pack chip, for as long as it lasts. Low at reset.
    fn set_afe_dead(&mut self, dead: bool);
    /// Emit one encoded telemetry frame onto `PACK_HDQ` (`head`) or update `J5` I2C shadow register (`mini`).
    fn publish_telemetry(&mut self, frame: &[u8; HDQ_FRAME_BYTES]);
    /// Next byte that arrived on `PACK_HDQ`, our own included, or `None`.
    fn receive(&mut self) -> Option<u8>;
}
