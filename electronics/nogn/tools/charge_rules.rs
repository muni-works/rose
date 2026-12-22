//! OUT OF DATE since 2026-12-22: written for the old two switches U19 and U48 with a current sensor. The new charger and its start test are in HEAD_LFP.md. Has to be rewritten before R1062 is fitted.
//! Rules of the second charging stop in the latch chip (U36, CHG2_ON to U48). No hardware access and no std, so tools/charge2_model.rs and the chip's program use this same file.
//! Everything that isn't surely right means "not charging". One call of Charge2::ms per pass of the main loop, every 1 ms, after the latch rules. No loops over data, no waiting: every call takes about the same time.
//! The pin follows the returned value in every pass. A blank chip, a reset or a watchdog reset lets go of the pin, and R1063 holds U48 off.

// Format and limits from hart's firmware (hdq.rs, controller.rs). 0xAA is 0xA9 with a count in bits 4 to 7 of `state` that moves on only with fresh measurements (rose#179, on main since 2026-12-22). The own limits sit at or just outside the pack's, so they only act if the pack doesn't stop by itself.
pub const MAGIC: u8 = 0xAA;
pub const LEN: usize = 30;
pub const GAP: u8 = 4; // ms of silence before a frame's first byte. 30 bytes at 9600 baud have no gaps, the head's own answers come 5 ms after them
pub const OLD: u16 = 1000; // ms, pack data older than this doesn't count
pub const SAME: u8 = 10; // this many valid frames in a row with the same count: the pack's program hangs. Other bytes may well stay the same at a steady charge (hart)
pub const CELL_MIN: u16 = 2000; // mV, hart's CELL_REFUSE_MV
pub const CELL_LOW: u16 = 3000; // mV, hart's CELL_LOW_MV
pub const CELL_MAX: u16 = 4200; // mV, the pack stops at 4170
pub const TEMP: (i8, i8) = (0, 45); // whole degC, rounded down. -128 is a broken sensor
pub const MA_MAX: i32 = 2500; // the pack's charger is set to 2000 mA. hart: more than 2500 is a fault
pub const MA_MAX_LOW: i32 = 600; // below CELL_LOW the pack asks for 256 to 384 mA. hart: more than 2500 is a fault
pub const UVP: u16 = 1 << 1; // the only fault bit that may be set: a charge is how an empty pack recovers
pub const WANTS: u8 = 1; pub const SWAP: u8 = 4; pub const STOPPED: u8 = 0x80;

pub const SETTLE: u32 = 1000; // everything right this long before U48 closes
pub const SEE: u32 = 1000; // current has to show up this soon. The pack waits 0.3 s after its supply came (hart). U19 must be on already
pub const SEEN: u32 = 100; // current without a gap this long before the first test
pub const LOST: u32 = 10; // ms without current: open (hart, a contact that isn't plugged may be live)
pub const OPEN: u32 = 50; // U48 off this long in its test
/// U19's test: the computer opens U19 500 ms after the chip reported "waiting for U19". The current has to stop inside this window, for U19_OFF at least, and to come back within SEE.
/// A pack that pauses by itself hits the window only by chance, and the test comes back at every start.
pub const U19_WIN: (u32, u32) = (300, 900);
pub const U19_OFF: u32 = 20;
pub const RETRY: u32 = 60_000; // after a start without current, or a charge that lost it
pub const U19_TRIES: u8 = 3; // no gap in U19's test this often in a row: Fault19. A busy computer may be late once (audit)
pub const TRIES: u8 = 5; // then LONG_WAIT
pub const LONG_WAIT: u32 = 3_600_000;
/// All charging with a cell under CELL_LOW together. Only a cell over RECOVERED at rest clears it: while charging, a worn cell reads too high (hart). A person gets another 65 minutes twice, for another empty pack.
/// No more, because the pack also comes back by itself when the head wakes it, and that looks like its button.
pub const LOW_MAX: u32 = 65 * 60_000;
pub const LOW_MORE: u8 = 2;
pub const LOW_STEP: u32 = 60_000; // the time is kept in flash in these steps, see low_steps. A restart costs one at most: the pack's own limit, 60 minutes, has to come first (hart)
pub const RECOVERED: u16 = 3100; // mV, lowest cell: LOW_MAX starts again
pub const REST: u32 = 10 * 60_000; // as hart's pack (rose#184): ms with U48 off, fresh data, no current into the pack and the lowest cell over RECOVERED all along
pub const REST_MA: i32 = 50; // more than this into the pack isn't rest. Current out of it only makes the cell read lower

pub fn crc8(mut c: u8, x: u8) -> u8 { c ^= x; let mut n = 0; while n < 8 { c = if c & 0x80 != 0 { c << 1 ^ 7 } else { c << 1 }; n += 1 } c }

/// What the rules need from a frame that arrived whole and with a right checksum.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pack { pub min: u16, pub max: u16, pub ma: i32, pub faults: u16, pub hot: i8, pub cold: i8, pub stop: u8, pub state: u8 }
impl Pack {
    fn read(b: &[u8; LEN]) -> Self {
        let w = |i: usize| u16::from_le_bytes([b[i], b[i + 1]]); let (a, c, d) = (w(3), w(5), w(7));
        Pack { min: a.min(c).min(d), max: a.max(c).max(d), ma: i32::from_le_bytes([b[9], b[10], b[11], b[12]]), faults: w(21), hot: b[23] as i8, cold: b[28] as i8, stop: b[24], state: b[26] & 15 } }
    /// May this pack be charged? Unknown fault bits count as faults.
    pub fn ok(&self) -> bool {
        self.state & WANTS != 0 && self.state & SWAP == 0 && self.stop & STOPPED == 0 && self.faults & !UVP == 0
            && self.min >= CELL_MIN && self.max <= CELL_MAX && self.cold >= TEMP.0 && self.hot <= TEMP.1 && self.cold <= self.hot
            && self.ma <= if self.min < CELL_LOW { MA_MAX_LOW } else { MA_MAX } }
}

const NONE: u8 = 0xFF; // no count seen yet: the first frame alone proves nothing, the second has to move on

/// Receiver: one byte at most per call, the checksum runs along.
pub struct Rx { buf: [u8; LEN], n: usize, crc: u8, still: u8, count: u8, pub same: u8 }
impl Rx {
    pub const fn new() -> Self { Rx { buf: [0; LEN], n: LEN, crc: 0, still: GAP, count: NONE, same: SAME } }
    /// `err`: the receiver reports a framing or overrun error. Then the rest of this frame doesn't count.
    pub fn ms(&mut self, byte: Option<u8>, err: bool) -> Option<Pack> {
        let quiet = self.still >= GAP; self.still = if byte.is_some() || err { 0 } else { (self.still + 1).min(GAP) };
        if err { self.n = LEN; return None }
        let b = byte?;
        if quiet { self.n = if b == MAGIC { 0 } else { LEN }; self.crc = 0 }
        if self.n >= LEN { return None }
        self.buf[self.n] = b; self.n += 1;
        if self.n < LEN { self.crc = crc8(self.crc, b); return None }
        if self.crc != b { return None }
        let count = self.buf[26] >> 4; self.same = if self.count == NONE { SAME } else if count != self.count { 0 } else { (self.same + 1).min(SAME) }; self.count = count;
        Some(Pack::read(&self.buf)) }
}

#[derive(Clone, Copy, Default, Debug)]
pub struct In { pub byte: Option<u8>, pub err: bool, /** CHG_FLOW_N low: current flows */ pub flow: bool, /** the latch rules keep the head on, nothing stops it */ pub run: bool, /** the pack came back after a second without it: its button, or plugged in */ pub person: bool }

/// Reported to the computer. Fault48: "U48 doesn't open, or the current sensor is stuck". Fault19: "U19 doesn't open".
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum At { Off, Pause, See, Test48, See2, Test19, Gap19, On, Fault48, Fault19 }

pub struct Charge2 { pub at: At, rx: Rx, pack: Option<Pack>, age: u16, t: u32, gone: u32, seen: u32, tries: u8, wait: u32, low: u32, more: u8, late: u8, rest: u32 }
impl Charge2 {
    pub const fn new() -> Self { Charge2 { at: At::Off, rx: Rx::new(), pack: None, age: OLD, t: 0, gone: 0, seen: 0, tries: 0, wait: 0, low: 0, more: 0, late: 0, rest: 0 } }
    /// Time on a low cell in steps of LOW_STEP, a started one counts whole. The caller writes it to flash when it changes, **before** it sets the pin in that pass.
    pub fn low_steps(&self) -> u8 { ((self.low + LOW_STEP - 1) / LOW_STEP) as u8 }
    /// After a reset, with the value from flash. An unreadable one counts as full.
    pub fn stored_low(&mut self, steps: Option<u8>) { self.low = (steps.unwrap_or(u8::MAX) as u32 * LOW_STEP).min(LOW_MAX * (1 + LOW_MORE as u32)); self.more = (self.low.saturating_sub(1) / LOW_MAX) as u8 }
    fn low_full(&self) -> bool { self.low >= LOW_MAX * (1 + self.more as u32) }
    /// Returns the level of CHG2_ON.
    pub fn ms(&mut self, i: In) -> bool {
        self.age = self.age.saturating_add(1);
        if let Some(p) = self.rx.ms(i.byte, i.err) { self.pack = Some(p); self.age = 0 }
        if self.age >= OLD { self.pack = None; self.rx.count = NONE; self.rx.same = SAME }
        self.rest = if !self.on() && self.rx.same < SAME && self.pack.map_or(false, |p| p.min >= RECOVERED && p.ma <= REST_MA) { self.rest.saturating_add(1) } else { 0 };
        if self.rest >= REST { self.low = 0; self.more = 0 }
        if i.person { self.tries = 0; self.wait = 0; self.late = 0; if self.low_full() && self.more < LOW_MORE { self.more += 1 } if matches!(self.at, At::Fault48 | At::Fault19 | At::Pause) { self.go(At::Off) } }

        let low = self.pack.map_or(false, |p| p.min < CELL_LOW);
        let ok = i.run && self.rx.same < SAME && self.pack.map_or(false, |p| p.ok()) && !(low && self.low_full());
        self.t = self.t.saturating_add(1);
        self.gone = if i.flow { 0 } else { self.gone.saturating_add(1) }; self.seen = if i.flow { self.seen.saturating_add(1) } else { 0 };
        if self.on() && low && !self.low_full() { self.low += 1 } // never past the limit, or a restart would read it as the next 65 minutes

        match self.at {
            At::Fault48 | At::Fault19 => {}
            // current although U48 is off: it is shorted, whatever the pack says
            At::Off | At::Pause if self.seen >= SEEN => self.go(At::Fault48),
            At::Pause => { if self.wait > 0 { self.wait -= 1 } if self.wait == 0 { self.go(At::Off) } }
            At::Off => if !ok || i.flow { self.t = 0 } else if self.t >= SETTLE { self.go(At::See) },
            // from here on U48 is or was closed: anything wrong opens it in this same call
            // data lost or standing still counts as a failed try, or a bad data contact closes U48 900 times an hour (audit)
            _ if self.pack.is_none() || self.rx.same >= SAME => self.fail(),
            _ if !ok => self.go(At::Off),
            At::See | At::See2 => if self.seen >= SEEN { self.go(if self.at == At::See { At::Test48 } else { At::Test19 }) } else if self.t >= SEE + SEEN || (self.t >= SEE && !i.flow) { self.fail() },
            // U48 is off: the current has to stop within LOST and stay away
            At::Test48 => if self.t > LOST && i.flow { self.go(At::Fault48) } else if self.t >= OPEN { self.go(At::See2) },
            At::Test19 => if self.gone >= LOST { if self.t < U19_WIN.0 { self.fail() } else { self.go(At::Gap19) } } else if self.t >= U19_WIN.1 { self.late += 1; if self.late >= U19_TRIES { self.go(At::Fault19) } else { self.wait = RETRY; self.go(At::Pause) } },
            At::Gap19 => if i.flow && self.t < U19_OFF { self.fail() } else if self.seen >= SEEN { self.go(At::On); self.tries = 0; self.late = 0 } else if self.t >= SEE + SEEN { self.fail() },
            At::On => if self.gone >= LOST { self.fail() },
        }
        self.on() }
    pub fn on(&self) -> bool { matches!(self.at, At::See | At::See2 | At::Test19 | At::Gap19 | At::On) }
    fn go(&mut self, a: At) { self.at = a; self.t = 0; self.seen = 0 } // current counts afresh: U48 may need a moment to open (audit)
    fn fail(&mut self) { self.tries += 1; if self.tries >= TRIES { self.tries = 0; self.wait = LONG_WAIT } else { self.wait = RETRY } self.go(At::Pause) }
}
