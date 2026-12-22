//! Keeps the pack off after a heat or sensor cut-off, a short or an overcurrent until a person presses the button.
//!
//! The chip switches back on by itself once it has cooled, and forgets a short when it restarts. So the stop is written to
//! flash, where it survives a restart of this firmware or of the chip. Anything unreadable counts as a stop.
//!
//! A dead cell is kept in the same record, but for good: nothing in this firmware clears it. That takes a tool on
//! the board's debug pads that erases `STOP_SECTOR`, after the cell has been measured or replaced.
//! A record that can't be read is not a dead cell: it is an `Unknown` stop, which the button clears.
//! The same goes for a pack that keeps shorting (`MAX_SHORTS`), and for a cell that doesn't come back above 3.0 V
//! (`low_charge`): off for good.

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
/// The pack ran normally for a while: earlier shorts no longer count.
const PROVEN: u8 = 0x99;
const TRIES: usize = 3;
/// Holds a number instead of a reason: the shorts counted before the record was last erased.
const TOTAL: u8 = 0x66;
/// This many shorts without normal running in between, and the pack is off for good.
pub const MAX_SHORTS: usize = 3;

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
    /// A cell went flat below 2.0 V. Permanent: replace the pack.
    DeadCell = 7,
    /// A short on the output.
    ShortCircuit = 8,
    Overcurrent = 9,
    /// `MAX_SHORTS` shorts in a row. Permanent, like a dead cell.
    ShortedOften = 10,
    /// A cell stayed under 3.0 V through a whole hour of charging. Permanent: don't charge, replace the pack.
    WontCharge = 11,
    /// The output was live with both FETs off: the discharge FET is shorted, and nothing can switch this pack off.
    OutputLive = 12,
    /// The pack chip stopped answering, measuring or obeying. The processor holds the FETs off itself.
    AfeDead = 13,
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
            7 => Self::DeadCell,
            8 => Self::ShortCircuit,
            9 => Self::Overcurrent,
            10 => Self::ShortedOften,
            11 => Self::WontCharge,
            12 => Self::OutputLive,
            13 => Self::AfeDead,
            _ => return None,
        })
    }
}

impl StopReason {
    /// Heat and broken sensors come before a short or an overcurrent: they also decide when the button works.
    /// A dead chip comes before those: after a restart its FETs have to be held off at once.
    const fn rank(self) -> u8 {
        match self {
            Self::Overcurrent => 0,
            Self::ShortCircuit => 1,
            Self::DeadCell | Self::ShortedOften | Self::WontCharge => 4,
            Self::AfeDead => 3,
            _ => 2,
        }
    }

    /// No button clears it: don't use this pack.
    pub const fn is_final(self) -> bool {
        matches!(self, Self::DeadCell | Self::ShortedOften | Self::WontCharge)
    }
}

fn entry(state: u8, reason: StopReason) -> [u8; ENTRY] {
    let b = [MAGIC, state, reason as u8];
    [b[0], b[1], b[2], crc8_smbus(&b)]
}

fn total_entry(n: u8) -> [u8; ENTRY] {
    let b = [MAGIC, TOTAL, n];
    [b[0], b[1], b[2], crc8_smbus(&b)]
}

/// The stop an entry stands for, if any.
fn decode(e: [u8; ENTRY]) -> Option<StopReason> {
    if e == total_entry(e[2]) {
        return None;
    }
    let reason = StopReason::from_code(e[2]).unwrap_or(StopReason::Unknown);
    if e == entry(RESTARTED, reason) || e == entry(PROVEN, reason) {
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
    /// Reading the record failed, so it may hold a dead cell.
    unread: bool,
    /// Shorts since the pack last proved itself, at most one for each stop: with the FETs off there can't be another,
    /// however often the chip reports it and whatever else stops the pack meanwhile.
    shorts: usize,
    /// Shorts in the pack's life, counted the same way.
    total: u8,
    /// This stop's short is counted.
    short_seen: bool,
    /// ... but not in flash yet.
    short_unsaved: bool,
}

/// What `read_record` finds.
struct Record {
    last: Option<(usize, [u8; ENTRY])>,
    /// Only an exact entry counts as final.
    end: Option<StopReason>,
    shorts: usize,
    total: u8,
    /// The last stop, not ended yet, had a short.
    short_open: bool,
}

impl Record {
    fn count_short(&mut self) {
        self.shorts += !self.short_open as usize;
        self.total = self.total.saturating_add(!self.short_open as u8);
        self.short_open = true;
    }
}

impl HeatLatch {
    pub const fn new() -> Self {
        Self {
            stop: None,
            loaded: false,
            saved: false,
            next: 0,
            unread: false,
            shorts: 0,
            total: 0,
            short_seen: false,
            short_unsaved: false,
        }
    }

    /// The reason the pack must stay off, if it must.
    pub const fn stop(&self) -> Option<StopReason> {
        self.stop
    }

    pub const fn is_final(&self) -> bool {
        matches!(self.stop, Some(r) if r.is_final())
    }

    pub const fn shorts_total(&self) -> u8 {
        self.total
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
        let last = self.scan(flash);
        self.saved = !self.unread;
        if self.stop.is_none() || last.is_some_and(StopReason::is_final) {
            self.stop = last;
        }
    }

    /// If the record couldn't be read before, try again: it must not hide a dead cell from the person at the button.
    pub fn read_again<F: NorFlash>(&mut self, flash: &mut F) {
        if !self.unread {
            return;
        }
        if let Some(end) = self.scan(flash).filter(|r| r.is_final()) {
            self.stop = Some(end);
            self.saved = true;
        }
    }

    /// The stop the record holds. Finds the free space too.
    fn scan<F: NorFlash>(&mut self, flash: &mut F) -> Option<StopReason> {
        let Some(rec) = (0..TRIES).find_map(|_| Self::read_record(flash).ok()) else {
            self.unread = true;
            self.next = ENTRIES; // where the free space starts is unknown
            return Some(StopReason::Unknown);
        };
        self.unread = false;
        self.next = rec.last.map_or(0, |(i, _)| i + 1);
        self.short_seen |= rec.short_open;
        self.short_unsaved &= !rec.short_open;
        self.shorts = rec.shorts + self.short_unsaved as usize;
        self.total = rec.total.saturating_add(self.short_unsaved as u8);
        rec.end.or_else(|| rec.last.and_then(|(_, e)| decode(e)))
    }

    fn read_record<F: NorFlash>(flash: &mut F) -> Result<Record, BusError> {
        const CHUNK: usize = 64;
        let mut rec = Record { last: None, end: None, shorts: 0, total: 0, short_open: false };
        for c in 0..FLASH_SECTOR_BYTES / CHUNK {
            let mut b = [0u8; CHUNK];
            flash.read(STOP_SECTOR + (c * CHUNK) as u32, &mut b)?;
            for (i, e) in b.chunks_exact(ENTRY).enumerate() {
                if e == [0xFF; ENTRY] {
                    continue;
                }
                rec.last = Some((c * CHUNK / ENTRY + i, [e[0], e[1], e[2], e[3]]));
                if e == entry(STOPPED, StopReason::DeadCell) {
                    rec.end = Some(StopReason::DeadCell);
                } else if e == entry(STOPPED, StopReason::WontCharge) {
                    rec.end = rec.end.or(Some(StopReason::WontCharge));
                } else if e == entry(STOPPED, StopReason::ShortedOften) {
                    rec.end = rec.end.or(Some(StopReason::ShortedOften));
                    rec.count_short();
                } else if e == entry(STOPPED, StopReason::ShortCircuit) {
                    rec.count_short();
                } else if e == total_entry(e[2]) {
                    rec.total = rec.total.saturating_add(e[2]);
                } else if e == entry(PROVEN, StopReason::ShortCircuit) {
                    rec.shorts = 0;
                } else if e[1] == RESTARTED && decode([e[0], e[1], e[2], e[3]]).is_none() {
                    rec.short_open = false;
                }
            }
        }
        Ok(rec)
    }

    /// Stop the pack. The first reason stays, unless the new one matters more. `save` puts it in flash.
    pub fn set(&mut self, reason: StopReason) {
        if reason == StopReason::ShortCircuit && !self.short_seen {
            (self.short_seen, self.short_unsaved, self.saved) = (true, true, false);
            self.shorts += 1;
            self.total = self.total.saturating_add(1);
        }
        let again = reason == StopReason::ShortCircuit && self.shorts >= MAX_SHORTS;
        let reason = if again { StopReason::ShortedOften } else { reason };
        if self.stop.is_none_or(|old| reason.rank() > old.rank()) {
            self.stop = Some(reason);
            self.saved = false;
        }
    }

    /// Off for good. Takes the place of any other stop.
    pub fn set_dead(&mut self) {
        if !self.is_final() {
            self.stop = Some(StopReason::DeadCell);
            self.saved = false;
        }
    }

    /// Put the stop in flash and read it back. Never erases: losing power between erasing and writing would lose the stop.
    /// `clear` leaves room, so only a failing flash runs out of it.
    pub fn save<F: NorFlash>(&mut self, flash: &mut F) -> Result<(), BusError> {
        if self.unread {
            // It couldn't be read before. If it can now, a stop in it says more than `Unknown`.
            let found = self.scan(flash);
            if self.unread {
                return Err(BusError::InvalidResponse);
            }
            let known = self.stop.is_some_and(|s| s.is_final() || s != StopReason::Unknown);
            if found.is_some_and(StopReason::is_final) || (found.is_some() && !known) {
                self.stop = found;
                self.saved = !self.short_unsaved;
            }
            if self.short_unsaved && self.shorts >= MAX_SHORTS && !self.is_final() {
                self.stop = Some(StopReason::ShortedOften);
            }
            if self.saved {
                return Ok(());
            }
        }
        let Some(reason) = self.stop else { return Ok(()) };
        if self.short_unsaved && !matches!(reason, StopReason::ShortCircuit | StopReason::ShortedOften) {
            // Something else is on top. The short goes first: the last entry is the stop.
            self.append(flash, entry(STOPPED, StopReason::ShortCircuit))?;
            self.short_unsaved = false;
        }
        self.append(flash, entry(STOPPED, reason))?;
        self.short_unsaved = false;
        if self.is_final() {
            let _ = self.append(flash, entry(STOPPED, reason)); // a spare, in case one goes bad
        }
        self.saved = true;
        Ok(())
    }

    /// Only for a person's deliberate action, and never for a dead cell. If the write fails, the stop is back after the next restart.
    pub fn clear<F: NorFlash>(&mut self, flash: &mut F) -> Result<(), BusError> {
        if self.is_final() {
            return Ok(());
        }
        let Some(reason) = self.stop.take() else { return Ok(()) };
        if self.unread {
            return Err(BusError::InvalidResponse); // don't erase what nobody could read
        }
        self.short_seen = false;
        if core::mem::take(&mut self.short_unsaved) {
            let _ = self.append(flash, entry(STOPPED, StopReason::ShortCircuit));
        }
        if self.next + SPARE_ENTRIES > ENTRIES {
            flash.erase_sector(STOP_SECTOR)?;
            self.next = 0;
            self.append(flash, total_entry(self.total - self.shorts.min(self.total as usize) as u8))?;
            for _ in 0..self.shorts {
                self.append(flash, entry(STOPPED, StopReason::ShortCircuit))?;
                self.append(flash, entry(RESTARTED, StopReason::ShortCircuit))?;
            }
        }
        self.append(flash, entry(RESTARTED, reason))
    }

    /// The pack has run normally for a while: forget earlier shorts.
    pub fn prove<F: NorFlash>(&mut self, flash: &mut F) -> Result<(), BusError> {
        if self.stop.is_some() || self.unread || self.shorts == 0 {
            return Ok(());
        }
        self.append(flash, entry(PROVEN, StopReason::ShortCircuit))?;
        self.shorts = 0;
        Ok(())
    }

    /// Write one entry and read it back. A failed one is skipped, never written over.
    fn append<F: NorFlash>(&mut self, flash: &mut F, e: [u8; ENTRY]) -> Result<(), BusError> {
        if self.next >= ENTRIES {
            return Err(BusError::OutOfRange);
        }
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
