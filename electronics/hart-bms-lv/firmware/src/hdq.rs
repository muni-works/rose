use crate::FaultFlags;

/// Sync magic byte for a `hart-bms-lv` `PACK_HDQ` telemetry frame.
/// `0xA5` was the 24-byte frame, without the last three fields.
/// `0xA6` had today's layout, but its resistance values can't be trusted, whatever `rint_updates` says.
/// `0xA7` had neither `state` nor `shorts_total`.
/// `0xA8` had neither `CAN_TAKE_OVER` nor `coldest_cell_c`.
/// `0xA9` had no `count`: those bits were always 0.
pub const HDQ_MAGIC: u8 = 0xAA;
/// Fixed wire size of one `PACK_HDQ` telemetry frame in bytes.
pub const HDQ_FRAME_BYTES: usize = 30;
const CRC_AT: usize = HDQ_FRAME_BYTES - 1;
/// Set in `stop` while the pack is still stopped. Clear: it was restarted, and the reason is for the log.
pub const STOP_ACTIVE: u8 = 0x80;
/// `state`: the pack asks for charge. Never set while it is stopped, dead or switching off.
pub const WANTS_CHARGE: u8 = 1 << 0;
/// `state`: it is charging at the low current for a low cell, which the head may not be able to see.
pub const LOW_CELL_CHARGING: u8 = 1 << 1;
/// `state`: "battery swap" accepted, the pack is about to switch off.
pub const SWAP_ACCEPTED: u8 = 1 << 2;
/// `state`: the output is on and the pack can carry the head from one moment to the next. Both FETs are closed, nothing
/// has stopped the pack, and it isn't about to switch off. Says nothing about how full it is.
pub const CAN_TAKE_OVER: u8 = 1 << 3;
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
    /// The hottest cell, in whole degC rounded down, or `NO_TEMP` if any cell sensor is missing or shorted.
    pub cell_temp_c: i8,
    /// Why the pack last switched its output off: a `StopReason` code, plus `STOP_ACTIVE`. 0 is none.
    pub stop: u8,
    /// Measurements behind `rint_tenths_mohm`, up to 255. At 0 it's only the new-cell default. Goes back to 0 when
    /// the pack restarts, and when the coldest cell gets more than 10 degC colder than when it was measured. Warmer
    /// cells keep the old value, which is then too high. After 255 comes 8 again, so it changes with every measurement.
    pub rint_updates: u8,
    /// `WANTS_CHARGE`, `LOW_CELL_CHARGING`, `SWAP_ACCEPTED`, `CAN_TAKE_OVER`.
    pub state: u8,
    /// Goes up when the pack chip has finished a new round of measurements since the last frame, 0 to 15 and round again.
    /// Sent in bits 4 to 7 of the `state` byte. The head takes ten frames with the same count for a hung pack.
    pub count: u8,
    /// Shorts in the pack's whole life, up to 255. From the third on the head says "check the wiring".
    pub shorts_total: u8,
    /// The coldest cell, like `cell_temp_c`. The levels for walking depend on it.
    pub coldest_cell_c: i8,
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
        b[26] = self.state & 0x0F | self.count << 4;
        b[27] = self.shorts_total;
        b[28] = self.coldest_cell_c as u8;
        b[CRC_AT] = crc8_smbus(&b[..CRC_AT]);
        b
    }

    pub fn decode(b: &[u8; HDQ_FRAME_BYTES]) -> Option<Self> {
        if b[0] != HDQ_MAGIC || crc8_smbus(&b[..CRC_AT]) != b[CRC_AT] {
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
            state: b[26] & 0x0F,
            count: b[26] >> 4,
            shorts_total: b[27],
            coldest_cell_c: b[28] as i8,
        })
    }
}

/// First byte of a message from the head.
pub const HEAD_MAGIC: u8 = 0x5C;
/// Magic, command, counter, CRC-8.
pub const HEAD_FRAME_BYTES: usize = 4;
/// Our own frame is on the wire this long after `publish_telemetry`: 30 bytes at 9600 baud take 31.3 ms. Both sides
/// share the line, so what arrives meanwhile is our own.
pub const OWN_FRAME_MS: u32 = 32;
/// The head sends only from 5 to 40 ms after our frame has ended. Later bytes are noise.
pub const HEAD_WINDOW_MS: u32 = OWN_FRAME_MS + 45;
/// Two messages have to agree within this time.
pub const HEAD_PAIR_MS: u32 = 1_000;

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum HeadCommand {
    CancelSwap,
    BatterySwap,
}

pub fn head_frame(cmd: HeadCommand, counter: u8) -> [u8; HEAD_FRAME_BYTES] {
    let b = [HEAD_MAGIC, cmd as u8, counter];
    [b[0], b[1], b[2], crc8_smbus(&b)]
}

fn decode_head(b: [u8; HEAD_FRAME_BYTES]) -> Option<(HeadCommand, u8)> {
    let cmd = match b[1] {
        0 => HeadCommand::CancelSwap,
        1 => HeadCommand::BatterySwap,
        _ => return None,
    };
    (b == head_frame(cmd, b[2])).then_some((cmd, b[2]))
}

/// Collects the head's bytes. A command counts only when two messages with different counters agree.
#[derive(Copy, Clone, Debug, Default)]
pub struct HeadLink {
    last: [u8; HEAD_FRAME_BYTES],
    seen: Option<(HeadCommand, u8, u32)>,
}

impl HeadLink {
    pub const fn new() -> Self {
        Self { last: [0; HEAD_FRAME_BYTES], seen: None }
    }

    /// `since_own_ms`: time since our own frame was started.
    pub fn byte(&mut self, now_ms: u32, since_own_ms: u32, byte: u8) -> Option<HeadCommand> {
        if !(OWN_FRAME_MS..HEAD_WINDOW_MS).contains(&since_own_ms) {
            self.last = [0; HEAD_FRAME_BYTES];
            return None;
        }
        self.last = [self.last[1], self.last[2], self.last[3], byte];
        let (cmd, counter) = decode_head(self.last)?;
        self.last = [0; HEAD_FRAME_BYTES];
        let before = self.seen.replace((cmd, counter, now_ms));
        before
            .is_some_and(|(c, n, t)| c == cmd && n != counter && now_ms.wrapping_sub(t) <= HEAD_PAIR_MS)
            .then_some(cmd)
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
        for old in [0xA5, 0xA6, 0xA7, 0xA8, 0xA9] {
            wire[0] = old;
            wire[CRC_AT] = crc8_smbus(&wire[..CRC_AT]);
            assert_eq!(TelemetryFrame::decode(&wire), None);
        }
        wire[0] = 0xAA;
        wire[CRC_AT] = crc8_smbus(&wire[..CRC_AT]);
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
            state: WANTS_CHARGE | LOW_CELL_CHARGING,
            count: 13,
            shorts_total: 7,
            coldest_cell_c: -12,
        };
        let mut wire = f.encode();
        assert_eq!(wire[26], 0xD3);
        assert_eq!(TelemetryFrame::decode(&wire), Some(f));
        wire[10] ^= 0x80;
        assert_eq!(TelemetryFrame::decode(&wire), None);
    }
}
