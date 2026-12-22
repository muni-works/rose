//! Keeps the pack off after a heat or sensor cut-off until a person presses the button.
//!
//! The chip has no such latch: it switches back on by itself once it has cooled. So the stop is written to
//! flash, where it survives a restart of this firmware or of the chip. Anything unreadable counts as a stop.

use crate::hal::{BusError, NorFlash};
use crate::hdq::crc8_smbus;
use crate::recorder::FLASH_SECTOR_BYTES;
use crate::w25q32::LOG_PARTITION_BASE;

/// The 4 KiB sector just below the flight recorder. Nothing else may use it.
pub const STOP_SECTOR: u32 = LOG_PARTITION_BASE - FLASH_SECTOR_BYTES as u32;

/// One entry: magic, state, reason, CRC-8. Entries are added in order and the last one counts.
const ENTRY: usize = 4;
const ENTRIES: usize = FLASH_SECTOR_BYTES / ENTRY;
/// A restart with fewer free entries than this erases the sector instead of adding to it.
const SPARE_ENTRIES: usize = 64;
const MAGIC: u8 = 0x5A;
const STOPPED: u8 = 0xC3;
const RESTARTED: u8 = 0x3C;
const TRIES: usize = 3;

/// Why the pack stopped.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum StopReason {
    CellsHot = 1,
    FetsHot = 2,
    /// The pack chip itself was too hot: the backup for a FET sensor that came off.
    ChipHot = 3,
    /// The cells' sensor is missing or shorted.
    CellSensor = 4,
    FetSensor = 5,
    /// The record couldn't be read.
    Unknown = 6,
}

impl StopReason {
    pub const fn from_code(c: u8) -> Option<Self> {
        Some(match c {
            1 => Self::CellsHot,
            2 => Self::FetsHot,
            3 => Self::ChipHot,
            4 => Self::CellSensor,
            5 => Self::FetSensor,
            6 => Self::Unknown,
            _ => return None,
        })
    }
}

fn entry(state: u8, reason: StopReason) -> [u8; ENTRY] {
    let b = [MAGIC, state, reason as u8];
    [b[0], b[1], b[2], crc8_smbus(&b)]
}

/// The stop an entry stands for, if any.
fn decode(e: [u8; ENTRY]) -> Option<StopReason> {
    let reason = StopReason::from_code(e[2]).unwrap_or(StopReason::Unknown);
    if e == entry(RESTARTED, reason) {
        return None;
    }
    Some(if e == entry(STOPPED, reason) { reason } else { StopReason::Unknown })
}

#[derive(Copy, Clone, Debug)]
pub struct HeatLatch {
    stop: Option<StopReason>,
    loaded: bool,
    /// The stop is in flash, not only in memory.
    saved: bool,
    next: usize,
}

impl HeatLatch {
    pub const fn new() -> Self {
        Self { stop: None, loaded: false, saved: false, next: 0 }
    }

    /// The reason the pack must stay off, if it must.
    pub const fn stop(&self) -> Option<StopReason> {
        self.stop
    }

    /// The stop still has to be written to flash.
    pub const fn unsaved(&self) -> bool {
        self.stop.is_some() && !self.saved
    }

    /// Read the record, once. Must come before the FETs are first allowed on.
    pub fn load<F: NorFlash>(&mut self, flash: &mut F) {
        if self.loaded {
            return;
        }
        self.loaded = true;
        self.saved = true;
        let found = (0..TRIES).find_map(|_| Self::last_entry(flash).ok());
        let last = match found {
            Some(Some((i, e))) => {
                self.next = i + 1;
                decode(e)
            }
            Some(None) => None,
            None => {
                self.next = ENTRIES; // where the free space starts is unknown
                Some(StopReason::Unknown)
            }
        };
        self.stop = self.stop.or(last);
    }

    fn last_entry<F: NorFlash>(flash: &mut F) -> Result<Option<(usize, [u8; ENTRY])>, BusError> {
        const CHUNK: usize = 64;
        let mut last = None;
        for c in 0..FLASH_SECTOR_BYTES / CHUNK {
            let mut b = [0u8; CHUNK];
            flash.read(STOP_SECTOR + (c * CHUNK) as u32, &mut b)?;
            for (i, e) in b.chunks_exact(ENTRY).enumerate() {
                if e != [0xFF; ENTRY] {
                    last = Some((c * CHUNK / ENTRY + i, [e[0], e[1], e[2], e[3]]));
                }
            }
        }
        Ok(last)
    }

    /// Stop the pack. The first reason stays. `save` puts it in flash.
    pub fn set(&mut self, reason: StopReason) {
        if self.stop.is_none() {
            self.stop = Some(reason);
            self.saved = false;
        }
    }

    pub fn save<F: NorFlash>(&mut self, flash: &mut F) -> Result<(), BusError> {
        let Some(reason) = self.stop else { return Ok(()) };
        if self.next >= ENTRIES {
            flash.erase_sector(STOP_SECTOR)?;
            self.next = 0;
        }
        self.append(flash, entry(STOPPED, reason))?;
        self.saved = true;
        Ok(())
    }

    /// Only for a person's deliberate action. If the write fails, the stop is back after the next restart.
    pub fn clear<F: NorFlash>(&mut self, flash: &mut F) -> Result<(), BusError> {
        let Some(reason) = self.stop.take() else { return Ok(()) };
        if self.next + SPARE_ENTRIES > ENTRIES {
            flash.erase_sector(STOP_SECTOR)?;
            self.next = 0;
            return Ok(());
        }
        self.append(flash, entry(RESTARTED, reason))
    }

    /// Write one entry and read it back. A failed one is skipped, never written over.
    fn append<F: NorFlash>(&mut self, flash: &mut F, e: [u8; ENTRY]) -> Result<(), BusError> {
        let addr = STOP_SECTOR + (self.next * ENTRY) as u32;
        self.next += 1;
        flash.write_page(addr, &e)?;
        let mut back = [0u8; ENTRY];
        flash.read(addr, &mut back)?;
        if back != e {
            return Err(BusError::InvalidResponse);
        }
        Ok(())
    }
}

impl Default for HeatLatch {
    fn default() -> Self {
        Self::new()
    }
}
