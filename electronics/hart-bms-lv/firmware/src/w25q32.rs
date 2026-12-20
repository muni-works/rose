//! Wear-leveled flight-recorder log store on `W25Q32JVSSIQ` (`U4`, 4 MiB QSPI NOR flash).
//!
//! Reserves the upper 256 KiB (`0x3C0000..0x3FFFFF`, 64 x 4 KiB sectors) for CRC-32-protected
//! black-box fault dumps serialized by `recorder::FaultRecorder`.

use crate::hal::{BusError, NorFlash};
use crate::recorder::{
    verify_flash_sector, DecodedHeader, FaultRecorder, FLASH_SECTOR_BYTES,
};

/// Base flash offset of the flight-recorder partition (3.75 MiB into 4 MiB `W25Q32`).
pub const LOG_PARTITION_BASE: u32 = 0x003C_0000;
/// Number of 4 KiB sectors in the flight-recorder ring.
pub const LOG_SECTOR_COUNT: usize = 64;
/// Standard `W25Q32` page program granularity (256 bytes).
pub const FLASH_PAGE_BYTES: usize = 256;

/// Wear-leveled circular fault-log store over `LOG_SECTOR_COUNT` flash sectors.
#[derive(Copy, Clone, Debug)]
pub struct FlightLogStore {
    next_slot: usize,
    written_total: u32,
}

impl FlightLogStore {
    pub const fn new() -> Self {
        Self {
            next_slot: 0,
            written_total: 0,
        }
    }

    #[inline]
    pub const fn sector_addr(slot: usize) -> u32 {
        LOG_PARTITION_BASE + (slot as u32) * (FLASH_SECTOR_BYTES as u32)
    }

    #[inline]
    pub const fn written_total(&self) -> u32 {
        self.written_total
    }

    /// Persist a frozen `FaultRecorder` snapshot into the next 4 KiB sector (erase + 16 x 256 B page writes).
    /// Returns the written slot index (`0..64`).
    pub fn flush_recorder<F: NorFlash, const N: usize, const P: usize>(
        &mut self,
        flash: &mut F,
        rec: &FaultRecorder<N, P>,
    ) -> Result<usize, BusError> {
        let mut sector = [0xFFu8; FLASH_SECTOR_BYTES];
        let used = rec.encode_flash_sector(&mut sector);
        if used == 0 {
            return Err(BusError::InvalidResponse);
        }

        let slot = self.next_slot;
        let base = Self::sector_addr(slot);
        flash.erase_sector(base)?;

        // Only program 256 B pages covering the serialized payload (remaining bytes stay 0xFF).
        let mut off = 0;
        while off < used {
            let end = (off + FLASH_PAGE_BYTES).min(FLASH_SECTOR_BYTES);
            flash.write_page(base + off as u32, &sector[off..end])?;
            off += FLASH_PAGE_BYTES;
        }

        self.next_slot = (self.next_slot + 1) % LOG_SECTOR_COUNT;
        self.written_total = self.written_total.saturating_add(1);
        Ok(slot)
    }

    /// Read back and CRC-32-verify a stored flight-recorder sector header.
    pub fn read_slot_header<F: NorFlash>(
        &self,
        flash: &mut F,
        slot: usize,
    ) -> Result<Option<DecodedHeader>, BusError> {
        if slot >= LOG_SECTOR_COUNT {
            return Err(BusError::OutOfRange);
        }
        let mut sector = [0u8; FLASH_SECTOR_BYTES];
        flash.read(Self::sector_addr(slot), &mut sector)?;
        Ok(verify_flash_sector(&sector))
    }
}

impl Default for FlightLogStore {
    fn default() -> Self {
        Self::new()
    }
}
