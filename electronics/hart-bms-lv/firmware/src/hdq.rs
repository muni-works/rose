use crate::FaultFlags;

/// Sync magic byte for a `hart-bms-lv` `PACK_HDQ` telemetry frame.
pub const HDQ_MAGIC: u8 = 0xA5;
/// Fixed wire size of one `PACK_HDQ` telemetry frame in bytes.
pub const HDQ_FRAME_BYTES: usize = 24;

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
        b[23] = crc8_smbus(&b[..23]);
        b
    }

    pub fn decode(b: &[u8; HDQ_FRAME_BYTES]) -> Option<Self> {
        if b[0] != HDQ_MAGIC || crc8_smbus(&b[..23]) != b[23] {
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
        };
        let mut wire = f.encode();
        assert_eq!(TelemetryFrame::decode(&wire), Some(f));
        wire[10] ^= 0x80;
        assert_eq!(TelemetryFrame::decode(&wire), None);
    }
}
