use crate::{BmsSample, FaultFlags};

/// Size of one W25Q32JVSSIQ erase sector (4 KiB).
pub const FLASH_SECTOR_BYTES: usize = 4096;
/// Magic header for a serialized hart-bms-lv flight-recorder sector ("HART").
pub const RECORD_MAGIC: [u8; 4] = *b"HART";
/// Binary format version.
pub const RECORD_VERSION: u8 = 1;
/// Serialized byte size of one `BmsSample` (4 + 6 + 4 + 4 + 2 = 20 bytes).
pub const SAMPLE_BYTES: usize = 20;
/// Header size in bytes: magic(4) + version(1) + reserved(1) + trigger_faults(2) + trigger_tick(4) + count(2) + crc32(4) = 18.
pub const HEADER_BYTES: usize = 18;

/// Pre-trigger flight-recorder ring buffer.
///
/// Captures `N` samples (e.g. `N = 100` at 1 kHz = 100 ms). When any non-empty
/// fault flag triggers, the recorder captures `POST_TRIGGER` additional samples
/// so both the 80 ms leading up to the event and the 20 ms after FET turn-off
/// are preserved, then freezes until explicitly flushed and re-armed.
pub struct FaultRecorder<const N: usize, const POST_TRIGGER: usize> {
    buf: [BmsSample; N],
    head: usize,
    len: usize,
    triggered_faults: FaultFlags,
    trigger_tick_ms: u32,
    post_remaining: Option<usize>,
    frozen: bool,
    /// Faults in the last sample, kept across `rearm`: a lasting fault is one event, not one flash write every 21 ms.
    last_faults: FaultFlags,
}

impl<const N: usize, const POST_TRIGGER: usize> FaultRecorder<N, POST_TRIGGER> {
    pub const fn new() -> Self {
        Self {
            buf: [BmsSample {
                tick_ms: 0,
                cell_mv: [0; 3],
                pack_ma: 0,
                temp_dc: [0; 2],
                faults: FaultFlags::NONE,
            }; N],
            head: 0,
            len: 0,
            triggered_faults: FaultFlags::NONE,
            trigger_tick_ms: 0,
            post_remaining: None,
            frozen: false,
            last_faults: FaultFlags::NONE,
        }
    }

    /// Push a new 1 ms sample. Returns `true` on the exact sample when the
    /// record finishes freezing and is ready to flush to `W25Q32` flash.
    pub fn push(&mut self, sample: BmsSample) -> bool {
        if self.frozen {
            return false;
        }
        let new_fault = !self.last_faults.contains(sample.faults);
        self.last_faults = sample.faults;
        self.buf[self.head] = sample;
        self.head = (self.head + 1) % N;
        if self.len < N {
            self.len += 1;
        }

        if let Some(rem) = self.post_remaining {
            if rem <= 1 {
                self.post_remaining = None;
                self.frozen = true;
                return true;
            }
            self.post_remaining = Some(rem - 1);
            return false;
        }

        if new_fault {
            self.triggered_faults = sample.faults;
            self.trigger_tick_ms = sample.tick_ms;
            if POST_TRIGGER == 0 {
                self.frozen = true;
                return true;
            }
            self.post_remaining = Some(POST_TRIGGER);
        }
        false
    }

    #[inline]
    pub const fn is_frozen(&self) -> bool {
        self.frozen
    }

    #[inline]
    pub const fn len(&self) -> usize {
        self.len
    }

    #[inline]
    pub const fn trigger_faults(&self) -> FaultFlags {
        self.triggered_faults
    }

    #[inline]
    pub const fn trigger_tick_ms(&self) -> u32 {
        self.trigger_tick_ms
    }

    /// Re-arm the recorder after flushing the frozen window to `W25Q32`.
    pub fn rearm(&mut self) {
        self.head = 0;
        self.len = 0;
        self.triggered_faults = FaultFlags::NONE;
        self.trigger_tick_ms = 0;
        self.post_remaining = None;
        self.frozen = false;
    }

    /// Read the `i`-th chronological sample (`0` = oldest, `len - 1` = newest).
    pub fn get_chronological(&self, i: usize) -> Option<BmsSample> {
        if i >= self.len {
            return None;
        }
        let oldest = if self.len < N { 0 } else { self.head };
        Some(self.buf[(oldest + i) % N])
    }

    /// Serialize the frozen fault record into a 4 KiB `W25Q32` flash sector buffer
    /// with an IEEE 802.3 CRC-32 checksum covering header metadata + payload.
    /// Returns the number of payload+header bytes written (remainder is 0xFF erased).
    pub fn encode_flash_sector(&self, out: &mut [u8; FLASH_SECTOR_BYTES]) -> usize {
        out.fill(0xFF);
        let max_samples = (FLASH_SECTOR_BYTES - HEADER_BYTES) / SAMPLE_BYTES;
        let count = self.len.min(max_samples);

        out[0..4].copy_from_slice(&RECORD_MAGIC);
        out[4] = RECORD_VERSION;
        out[5] = 0;
        out[6..8].copy_from_slice(&self.triggered_faults.0.to_le_bytes());
        out[8..12].copy_from_slice(&self.trigger_tick_ms.to_le_bytes());
        out[12..14].copy_from_slice(&(count as u16).to_le_bytes());

        let mut offset = HEADER_BYTES;
        for i in 0..count {
            if let Some(s) = self.get_chronological(i) {
                out[offset..offset + 4].copy_from_slice(&s.tick_ms.to_le_bytes());
                out[offset + 4..offset + 6].copy_from_slice(&s.cell_mv[0].to_le_bytes());
                out[offset + 6..offset + 8].copy_from_slice(&s.cell_mv[1].to_le_bytes());
                out[offset + 8..offset + 10].copy_from_slice(&s.cell_mv[2].to_le_bytes());
                out[offset + 10..offset + 14].copy_from_slice(&s.pack_ma.to_le_bytes());
                out[offset + 14..offset + 16].copy_from_slice(&s.temp_dc[0].to_le_bytes());
                out[offset + 16..offset + 18].copy_from_slice(&s.temp_dc[1].to_le_bytes());
                out[offset + 18..offset + 20].copy_from_slice(&s.faults.0.to_le_bytes());
                offset += SAMPLE_BYTES;
            }
        }

        // Compute CRC-32 over header[0..14] + payload[HEADER_BYTES..offset]
        let crc = crc32_update(crc32_update(0xFFFF_FFFF, &out[0..14]), &out[HEADER_BYTES..offset]) ^ 0xFFFF_FFFF;
        out[14..18].copy_from_slice(&crc.to_le_bytes());
        offset
    }
}

/// Verified header metadata parsed from a `W25Q32` flash sector.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct DecodedHeader {
    pub trigger_faults: FaultFlags,
    pub trigger_tick_ms: u32,
    pub sample_count: usize,
}

/// Verify magic, version, bounds, and CRC-32 of a `W25Q32` flight-recorder sector.
pub fn verify_flash_sector(sector: &[u8; FLASH_SECTOR_BYTES]) -> Option<DecodedHeader> {
    if sector[0..4] != RECORD_MAGIC || sector[4] != RECORD_VERSION {
        return None;
    }
    let trigger_faults = FaultFlags(u16::from_le_bytes([sector[6], sector[7]]));
    let trigger_tick_ms = u32::from_le_bytes([sector[8], sector[9], sector[10], sector[11]]);
    let sample_count = u16::from_le_bytes([sector[12], sector[13]]) as usize;
    let stored_crc = u32::from_le_bytes([sector[14], sector[15], sector[16], sector[17]]);

    let payload_end = HEADER_BYTES.checked_add(sample_count.checked_mul(SAMPLE_BYTES)?)?;
    if payload_end > FLASH_SECTOR_BYTES {
        return None;
    }
    let calc_crc =
        crc32_update(crc32_update(0xFFFF_FFFF, &sector[0..14]), &sector[HEADER_BYTES..payload_end]) ^ 0xFFFF_FFFF;
    if calc_crc != stored_crc {
        return None;
    }
    Some(DecodedHeader {
        trigger_faults,
        trigger_tick_ms,
        sample_count,
    })
}

/// Read sample `index` from a verified flash sector.
pub fn read_sector_sample(sector: &[u8; FLASH_SECTOR_BYTES], index: usize) -> Option<BmsSample> {
    let off = HEADER_BYTES.checked_add(index.checked_mul(SAMPLE_BYTES)?)?;
    if off + SAMPLE_BYTES > FLASH_SECTOR_BYTES {
        return None;
    }
    Some(BmsSample {
        tick_ms: u32::from_le_bytes([sector[off], sector[off + 1], sector[off + 2], sector[off + 3]]),
        cell_mv: [
            u16::from_le_bytes([sector[off + 4], sector[off + 5]]),
            u16::from_le_bytes([sector[off + 6], sector[off + 7]]),
            u16::from_le_bytes([sector[off + 8], sector[off + 9]]),
        ],
        pack_ma: i32::from_le_bytes([sector[off + 10], sector[off + 11], sector[off + 12], sector[off + 13]]),
        temp_dc: [
            i16::from_le_bytes([sector[off + 14], sector[off + 15]]),
            i16::from_le_bytes([sector[off + 16], sector[off + 17]]),
        ],
        faults: FaultFlags(u16::from_le_bytes([sector[off + 18], sector[off + 19]])),
    })
}

fn crc32_update(mut crc: u32, data: &[u8]) -> u32 {
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    crc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn freezes_pre_and_post_trigger_and_survives_crc_roundtrip() {
        let mut rec: FaultRecorder<100, 20> = FaultRecorder::new();
        // Feed 150 clean samples (wraps ring buffer cleanly)
        for t in 0..150u32 {
            let ready = rec.push(BmsSample {
                tick_ms: t,
                cell_mv: [3800, 3805, 3795],
                pack_ma: -2500,
                temp_dc: [260, 280],
                faults: FaultFlags::NONE,
            });
            assert!(!ready);
        }
        // Trigger OCD2 at t = 150
        assert!(!rec.push(BmsSample {
            tick_ms: 150,
            cell_mv: [3500, 3510, 3490],
            pack_ma: -21_000,
            temp_dc: [265, 310],
            faults: FaultFlags::OCD2,
        }));
        // Feed 19 post-trigger samples (not frozen yet), 20th freezes
        for k in 1..=20u32 {
            let ready = rec.push(BmsSample {
                tick_ms: 150 + k,
                cell_mv: [3780, 3785, 3775],
                pack_ma: 0,
                temp_dc: [265, 315],
                faults: FaultFlags::OCD2,
            });
            assert_eq!(ready, k == 20);
        }
        assert!(rec.is_frozen());
        assert_eq!(rec.len(), 100);
        assert_eq!(rec.get_chronological(0).unwrap().tick_ms, 71);
        assert_eq!(rec.get_chronological(79).unwrap().tick_ms, 150);
        assert_eq!(rec.get_chronological(99).unwrap().tick_ms, 170);

        let mut sector = [0u8; FLASH_SECTOR_BYTES];
        let written = rec.encode_flash_sector(&mut sector);
        assert_eq!(written, HEADER_BYTES + 100 * SAMPLE_BYTES);

        let hdr = verify_flash_sector(&sector).expect("valid CRC sector");
        assert_eq!(hdr.trigger_faults, FaultFlags::OCD2);
        assert_eq!(hdr.trigger_tick_ms, 150);
        assert_eq!(hdr.sample_count, 100);
        assert_eq!(read_sector_sample(&sector, 79).unwrap().pack_ma, -21_000);

        // Corrupt 1 bit and verify CRC rejects it
        sector[100] ^= 0x01;
        assert!(verify_flash_sector(&sector).is_none());
    }
}
