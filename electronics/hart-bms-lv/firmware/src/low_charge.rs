//! Counts how long the pack has charged a cell under 3.0 V, and keeps the count in flash: one attempt gets
//! `LIMIT_MIN` minutes, however often the pack or its head restarts in between. A cell that needs longer won't recover.
//!
//! The count goes back to 0 only when the cells have proved themselves without the charger (`controller`).
//! A restart loses less than a minute. A count that can't be read or stored allows no such charge.

use crate::hal::{BusError, NorFlash};
use crate::hdq::crc8_smbus;
use crate::heat_latch::STOP_SECTOR;
use crate::recorder::FLASH_SECTOR_BYTES;

/// The 4 KiB sector just below the stop record. Nothing else may use it.
pub const LOW_CHARGE_SECTOR: u32 = STOP_SECTOR - FLASH_SECTOR_BYTES as u32;
/// Charging time under 3.0 V for one attempt (Coordinator, 2026-12-22). A new P28A needs about 21 minutes from 2.0 V.
pub const LIMIT_MIN: u8 = 60;

/// One entry: magic, minutes, minutes inverted, CRC-8. The last good one counts.
const ENTRY: usize = 4;
const ENTRIES: usize = FLASH_SECTOR_BYTES / ENTRY;
const MAGIC: u8 = 0x4C;
/// Going back to 0 erases the sector when fewer entries than this are free. Only then: losing power
/// halfway loses a count that was over anyway.
const SPARE_ENTRIES: usize = 3 * LIMIT_MIN as usize;
const MINUTE_MS: u32 = 60_000;
/// Two ticks further apart than this don't count as charging in between.
const MAX_STEP_MS: u32 = 1_000;

fn entry(min: u8) -> [u8; ENTRY] {
    let b = [MAGIC, min, !min];
    [b[0], b[1], b[2], crc8_smbus(&b)]
}

#[derive(Copy, Clone, Debug)]
pub struct LowCharge {
    minutes: u8,
    /// Time in the current minute, and when it was last added to.
    part_ms: u32,
    last_ms: Option<u32>,
    next: usize,
    loaded: bool,
    /// `minutes` is in flash.
    stored: bool,
}

impl LowCharge {
    pub const fn new() -> Self {
        Self { minutes: 0, part_ms: 0, last_ms: None, next: 0, loaded: false, stored: false }
    }

    /// The time is used up.
    pub const fn used_up(&self) -> bool {
        self.loaded && self.minutes >= LIMIT_MIN
    }

    pub const fn may_charge(&self) -> bool {
        self.loaded && self.stored && self.minutes < LIMIT_MIN
    }

    /// Something still has to be read or written.
    pub const fn pending(&self) -> bool {
        !self.loaded || !self.stored
    }

    pub const fn is_zero(&self) -> bool {
        self.loaded && self.minutes == 0 && self.part_ms == 0
    }

    /// Read the count, or write the one that isn't stored yet. The caller tries again later if it fails.
    pub fn sync<F: NorFlash>(&mut self, flash: &mut F) -> Result<(), BusError> {
        if !self.loaded {
            self.load(flash)?;
        }
        if !self.stored {
            self.append(flash)?;
        }
        Ok(())
    }

    fn load<F: NorFlash>(&mut self, flash: &mut F) -> Result<(), BusError> {
        const CHUNK: usize = 64;
        let (mut minutes, mut next) = (0u8, 0);
        for c in 0..FLASH_SECTOR_BYTES / CHUNK {
            let mut b = [0u8; CHUNK];
            flash.read(LOW_CHARGE_SECTOR + (c * CHUNK) as u32, &mut b)?;
            for (i, e) in b.chunks_exact(ENTRY).enumerate() {
                if e == [0xFF; ENTRY] {
                    continue;
                }
                next = c * CHUNK / ENTRY + i + 1;
                // A broken entry is a minute whose writing was cut short.
                minutes = if e == entry(e[1]) { e[1] } else { minutes.saturating_add(1) };
            }
        }
        (self.minutes, self.next, self.loaded, self.stored) = (minutes, next, true, true);
        Ok(())
    }

    /// Call on every tick. `charging`: current flows into the cells while one is under 3.0 V.
    pub fn tick(&mut self, now_ms: u32, charging: bool) {
        if !charging || !self.loaded {
            self.last_ms = None;
            return;
        }
        let step = self.last_ms.replace(now_ms).map_or(0, |t| now_ms.wrapping_sub(t));
        if step <= MAX_STEP_MS {
            self.part_ms += step;
        }
        if self.part_ms >= MINUTE_MS {
            self.part_ms -= MINUTE_MS;
            self.minutes = self.minutes.saturating_add(1);
            self.stored = false;
        }
    }

    /// The cells have recovered: the next attempt starts from 0.
    pub fn reset<F: NorFlash>(&mut self, flash: &mut F) -> Result<(), BusError> {
        if !self.loaded {
            return Err(BusError::InvalidResponse);
        }
        if self.minutes > 0 || !self.stored {
            if self.next + SPARE_ENTRIES > ENTRIES {
                flash.erase_sector(LOW_CHARGE_SECTOR)?;
                self.next = 0;
            }
            (self.minutes, self.stored) = (0, false);
            self.append(flash)?;
        }
        self.part_ms = 0;
        Ok(())
    }

    /// Write the count and read it back. An entry that went wrong is skipped, never written over. One that is still
    /// blank is used again, or a flash that refuses to write for a while would run out of room.
    fn append<F: NorFlash>(&mut self, flash: &mut F) -> Result<(), BusError> {
        if self.next >= ENTRIES {
            return Err(BusError::OutOfRange);
        }
        let addr = LOW_CHARGE_SECTOR + (self.next * ENTRY) as u32;
        let e = entry(self.minutes);
        let written = flash.write_page(addr, &e);
        let mut back = [0u8; ENTRY];
        flash.read(addr, &mut back)?;
        if back != [0xFF; ENTRY] {
            self.next += 1;
        }
        if back != e {
            return written.and(Err(BusError::InvalidResponse));
        }
        self.stored = true;
        Ok(())
    }
}

impl Default for LowCharge {
    fn default() -> Self {
        Self::new()
    }
}
