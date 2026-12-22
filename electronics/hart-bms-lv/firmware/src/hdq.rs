use crate::FaultFlags;

/// Sync magic byte for a `hart-bms-lv` `PACK_HDQ` telemetry frame.
/// `0xA5` was the 24-byte frame, without the last three fields.
/// `0xA6` had today's layout, but its resistance values can't be trusted, whatever `rint_updates` says.
pub const HDQ_MAGIC: u8 = 0xA7;
/// Fixed wire size of one `PACK_HDQ` telemetry frame in bytes.
pub const HDQ_FRAME_BYTES: usize = 27;
/// Set in `stop` while the pack is still stopped. Clear: it was restarted, and the reason is for the log.
pub const STOP_ACTIVE: u8 = 0x80;
/// `cell_temp_c` when the sensor is missing or shorted.
pub const NO_TEMP: i8 = i8::MIN;

/// Compact single-wire telemetry frame transmitted to `nogn` over `PACK_HDQ` (XT30PW S2).
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct TelemetryFrame {
    pub soc_pct: u8,
    pub soh_pct: u8,
    pub cell_mv: [u16; 3],
    pub pack_ma: i32,
    pub rint_tenths_mohm: [u16; 3],
    pub max_burst_w: u16,
    pub faults: FaultFlags,
    /// The middle cell, the only one with a sensor, in whole degC rounded down, or `NO_TEMP`.
    pub cell_temp_c: i8,
    /// Why the pack last switched its output off: a `StopReason` code, plus `STOP_ACTIVE`. 0 is none.
    pub stop: u8,
    /// Measurements behind `rint_tenths_mohm`, up to 255. At 0 it's only the new-cell default. Goes back to 0 when
    /// the pack restarts, and when the cells get 10 degC warmer or colder than when they were measured.
    pub rint_updates: u8,
}

impl TelemetryFrame {
    pub fn encode(&self) -> [u8; HDQ_FRAME_BYTES] {
        let mut b = [0u8; HDQ_FRAME_BYTES];
        b[0] = HDQ_MAGIC;
        b[1] = self.soc_pct;
        b[2] = self.soh_pct;
        b[3..5].copy_from_slice(&self.cell_mv[0].to_le_bytes());
        b[5..7].copy_from_slice(&self.cell_mv[1].to_le_bytes());
        b[7..9].copy_from_slice(&self.cell_mv[2].to_le_bytes());
        b[9..13].copy_from_slice(&self.pack_ma.to_le_bytes());
        b[13..15].copy_from_slice(&self.rint_tenths_mohm[0].to_le_bytes());
        b[15..17].copy_from_slice(&self.rint_tenths_mohm[1].to_le_bytes());
        b[17..19].copy_from_slice(&self.rint_tenths_mohm[2].to_le_bytes());
        b[19..21].copy_from_slice(&self.max_burst_w.to_le_bytes());
        b[21..23].copy_from_slice(&self.faults.0.to_le_bytes());
        b[23] = self.cell_temp_c as u8;
        b[24] = self.stop;
        b[25] = self.rint_updates;
        b[26] = crc8_smbus(&b[..26]);
        b
    }

    pub fn decode(b: &[u8; HDQ_FRAME_BYTES]) -> Option<Self> {
        if b[0] != HDQ_MAGIC || crc8_smbus(&b[..26]) != b[26] {
            return None;
        }
        Some(Self {
            soc_pct: b[1],
            soh_pct: b[2],
            cell_mv: [
                u16::from_le_bytes([b[3], b[4]]),
                u16::from_le_bytes([b[5], b[6]]),
                u16::from_le_bytes([b[7], b[8]]),
            ],
            pack_ma: i32::from_le_bytes([b[9], b[10], b[11], b[12]]),
            rint_tenths_mohm: [
                u16::from_le_bytes([b[13], b[14]]),
                u16::from_le_bytes([b[15], b[16]]),
                u16::from_le_bytes([b[17], b[18]]),
            ],
            max_burst_w: u16::from_le_bytes([b[19], b[20]]),
            faults: FaultFlags(u16::from_le_bytes([b[21], b[22]])),
            cell_temp_c: b[23] as i8,
            stop: b[24],
            rint_updates: b[25],
        })
    }
}

/// SMBus CRC-8 (polynomial `0x07`, init `0x00`).
pub fn crc8_smbus(data: &[u8]) -> u8 {
    let mut crc = 0u8;
    for &byte in data {
        crc ^= byte;
        for _ in 0..8 {
            if (crc & 0x80) != 0 {
                crc = (crc << 1) ^ 0x07;
            } else {
                crc <<= 1;
            }
        }
    }
    crc
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The first byte tells the head whether the resistance values count.
    #[test]
    fn frames_from_older_firmware_are_told_apart() {
        let mut wire = [0; HDQ_FRAME_BYTES];
        for old in [0xA5, 0xA6] {
            wire[0] = old;
            wire[26] = crc8_smbus(&wire[..26]);
            assert_eq!(TelemetryFrame::decode(&wire), None);
        }
        wire[0] = 0xA7;
        wire[26] = crc8_smbus(&wire[..26]);
        assert!(TelemetryFrame::decode(&wire).is_some());
    }

    #[test]
    fn hdq_frame_roundtrip_and_crc_reject() {
        let f = TelemetryFrame {
            soc_pct: 84,
            soh_pct: 96,
            cell_mv: [4012, 4015, 4009],
            pack_ma: -4250,
            rint_tenths_mohm: [152, 160, 155],
            max_burst_w: 118,
            faults: FaultFlags::NONE,
            cell_temp_c: -7,
            stop: 0x81,
            rint_updates: 3,
        };
        let mut wire = f.encode();
        assert_eq!(TelemetryFrame::decode(&wire), Some(f));
        wire[10] ^= 0x80;
        assert_eq!(TelemetryFrame::decode(&wire), None);
    }
}
