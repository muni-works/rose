//! Rules of the charging stop in the latch chip (U36: CHG2_ON to U48, and pin 10, CHG_OFF). No hardware access and no std, so tools/charge2_model.rs and the chip's program use this same file.
//! Everything that isn't surely right means "not charging". One call of Charge::ms per pass of the main loop, every 1 ms, after the latch rules. No loops over data, no waiting: every call takes about the same time.
//! Both pins follow the returned value in every pass. A blank chip, a reset or a watchdog reset lets go of them, and R1063 holds U48 off. The circuit is in HEAD_LFP.md, "The charger on our board".
//! The pack stops by itself at the same or tighter limits, U54 above 11.05 V without any program. This is the third way.

// Frame as agreed with hart on paper (2026-12-22, hart's program doesn't exist yet): the 0xAA frame, two bytes longer. An old 30 byte frame fails here on its checksum, and this one fails on an old head.
pub const MAGIC: u8 = 0xAA;
pub const LEN: usize = 40;
pub const GAP: u8 = 4; // ms of silence before a frame's first byte. The bytes of a frame have no gaps, the head's own answers come 5 ms after it
pub const OLD: u16 = 1000; // ms, pack data older than this doesn't count
pub const SAME: u8 = 10; // this many valid frames in a row with the same count: the pack's program hangs. Other bytes may well stay the same at a steady charge (hart)
// Limits for three APR18650M1B. In brackets hart's own, which act first.
pub const CELL_MIN: u16 = 2000; // mV (2000)
pub const CELL_LOW: u16 = 2500; // mV (2500), gentle charge below
pub const CELL_MAX: u16 = 3650; // mV (stops at 3600, its chip at 3694). The cell's sheet: 3.6 V
pub const TEMP: (i8, i8) = (0, 45); // whole degC, rounded down. -128 is a broken sensor
pub const MA_MAX: i32 = 1500; // (1.2 A for 5 s). U48's limit allows 1.49 A at 7.5 V, more only with R1098 shorted
pub const MA_MAX_LOW: i32 = 600; // with a cell under CELL_LOW (0.5 A for 5 s)
pub const UVP: u16 = 1 << 1; // the only fault bit that may be set: a charge is how an empty pack recovers
pub const WANTS: u8 = 1; pub const SWAP: u8 = 4; pub const OUTPUT: u8 = 8; pub const STOPPED: u8 = 0x80;
pub const BUTTON: u8 = 1; pub const TOO_LOW: u8 = 2; /** byte 30: the pack's "may charge" line is on, measured at its pin (hart, on paper) */ pub const LINE: u8 = 4;

// Times in ms
pub const SETTLE: u32 = 1000; // everything right this long before the test
pub const OFF_SEEN: u32 = 200; // U48 told to be off: pin 10 has to be high by then. R1111 empties CHG_IN in about 30 ms
pub const BLOCK: u32 = 200; // step 1: U48 would come up within about 30 ms
pub const CLEAR: u32 = 50; // both let go, U54 releases
pub const RISE: u32 = 200; // step 2: CHG_IN comes up while pin 10 is held low
pub const PROVE: u32 = 100; // pin 10 let go, has to stay low by itself
pub const EDGE: u32 = 3; // a level counts once it has stood this long
/// The contact has to show the pack's voltage before the test, within this, above and below. Above: after a wake pulse an open contact stays near 10.8 V for seconds (audit). The sum comes from the message, PACK_MV of the latch rules plays no part: a pack of 6.0 V can start (hart).
/// It doesn't prove that both of the pack's switches are closed: the diode of an open one drops only some 0.5 V here. The pack checks that itself (hart).
/// With the pack's switches open R914 would lift the contact over U54's limit within some 30 ms and use up a release. A low pack talks for 5 s before it closes them (hart).
pub const LESS_MV: u32 = 1_000;
/// And it has to stand still by this much for SETTLE: after a wake pulse an open contact sinks through the band above, about 1 V per second (audit's c31).
pub const STILL_MV: u32 = 150;
pub const RETRY: u32 = 60_000;
pub const TRIES: u8 = 5; // failed tries in a row, then LONG_WAIT
pub const LONG_WAIT: u32 = 3_600_000;
/// U54 has opened U48 while charging, or an overload has: they look the same. So many releases, then a person (audit).
pub const RELEASES: u8 = 3;
/// A charge that the pack ended after this long, with no fault but undervoltage, gives the releases back (audit). Without it three pack drop-outs in a year would end charging.
pub const PROVEN: u32 = 600_000;
/// U54 lets go at 10.58 to 10.93 V. With the cells together over this a test that ends in "off" proves nothing: wait, don't count it (audit).
pub const FULL_MV: u32 = 10_450;
/// No message at all: the pack may be asleep or empty. U48 on for this long at most, once, so R914 and D32 can wake it. Then only its message counts. **On an open contact it's a pulse of some 10 ms to WAKE:** R914 may lift it over U54's limit (audit), with R1147 just not. hart expects that to wake the pack, 2.25 V needed, not proven: bench. The end isn't a failure.
/// Only from under WAKE_MV, or the pack doesn't see an edge (hart).
pub const WAKE: u32 = 3_000;
pub const WAKE_MV: u32 = 800;
pub const DUMB: u32 = 10_000; // no message for this long before that
/// All charging with a cell under CELL_LOW together. hart: two rounds of 30 minutes, then never again. This one is the backup, for the case that its count is lost.
/// Kept in flash. Only a cell over RECOVERED at rest clears it: while charging, a worn cell reads too high. No button gives more: the pack's leads are soldered, so there is no "other empty pack" (was 65 minutes twice more).
pub const LOW_MAX: u32 = 65 * 60_000;
pub const LOW_STEP: u32 = 60_000; // the time is kept in flash in these steps, see low_steps. A restart costs one at most: the pack's own limit has to come first (hart)
pub const RECOVERED: u16 = 3000; // mV, lowest cell (3000 at rest)
pub const REST: u32 = 10 * 60_000; // ms with U48 off, fresh data, no current into the pack and the lowest cell over RECOVERED all along
pub const REST_MA: i32 = 50; // more than this into the pack isn't rest. Current out of it only makes the cell read lower

pub fn crc8(mut c: u8, x: u8) -> u8 { c ^= x; let mut n = 0; while n < 8 { c = if c & 0x80 != 0 { c << 1 ^ 7 } else { c << 1 }; n += 1 } c }

/// What the rules need from a frame that arrived whole and with a right checksum.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pack { pub min: u16, pub max: u16, pub sum: u32, pub ma: i32, pub faults: u16, pub hot: i8, pub cold: i8, pub stop: u8, pub state: u8, pub press: u8, pub flags: u8 }
impl Pack {
    fn read(b: &[u8; LEN]) -> Self {
        let w = |i: usize| u16::from_le_bytes([b[i], b[i + 1]]); let (a, c, d) = (w(3), w(5), w(7));
        Pack { min: a.min(c).min(d), max: a.max(c).max(d), sum: a as u32 + c as u32 + d as u32, ma: i32::from_le_bytes([b[9], b[10], b[11], b[12]]), faults: w(21), hot: b[23] as i8, cold: b[28] as i8, stop: b[24], state: b[26] & 15, press: b[29], flags: b[30] } }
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

/// `off_pin`: pin 10 reads high, over half of LATCH_3V. Only looked at while it isn't held low. High = the charger has no supply.
/// `v12`: V12 over V12_MV and 48 V there. `run`: the latch rules keep the head on, start tests done, 48 V not held off. `quiet`: a test of Q15, Q3 or the over-voltage trip runs or is due: the charger stays off.
#[derive(Clone, Copy, Default, Debug)]
pub struct In { pub byte: Option<u8>, pub err: bool, pub off_pin: bool, pub v12: bool, pub run: bool, pub quiet: bool, /** Button::step */ pub press: bool, /** voltage at the contact */ pub vbat_mv: u32 }
/// `on`: CHG2_ON high. `low`: pin 10 driven low, otherwise an input. Never driven high.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Out { pub on: bool, pub low: bool }

/// Reported to the computer. NotOff: "charger doesn't switch off, or its sensor says so" (U48 or Q72 shorted, or D66 and D32 leak when hot), ends by itself when the pin goes high.
/// Broken: "charger's cut-off failed its test" (U54, D68 or U48), until the button. Gave: "charger switched itself off three times", until the button.
/// Both are forgotten when this chip restarts. Accepted (audit): every start tests again, and the pack stops first.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum At { Off, Pause, Block, Clear, Rise, Prove, On, NotOff, Broken, Gave }

pub struct Charge { pub at: At, rx: Rx, pack: Option<Pack>, /** the frame that arrived in this pass, for Button and pack_there */ pub got: Option<Pack>, age: u16, t: u32, hi: u32, lo: u32, tries: u8, wait: u32, low: u32, rest: u32, pub trips: u8, dumb: u32, woke: bool, wake: bool, out: Out, lost: bool, off: bool, v12: bool, still: u32 }
impl Charge {
    pub const fn new() -> Self { Charge { at: At::Off, rx: Rx::new(), pack: None, got: None, age: OLD, t: 0, hi: 0, lo: 0, tries: 0, wait: 0, low: 0, rest: 0, trips: 0, dumb: 0, woke: false, wake: false, out: Out { on: false, low: false }, lost: false, off: false, v12: false, still: 0 } }
    /// Time on a low cell in steps of LOW_STEP, a started one counts whole. The caller writes it to flash when it changes, **before** it sets the pin in that pass.
    pub fn low_steps(&self) -> u8 { ((self.low + LOW_STEP - 1) / LOW_STEP) as u8 }
    /// After a reset, with the value from flash. An unreadable one counts as full.
    pub fn stored_low(&mut self, steps: Option<u8>) { self.low = (steps.unwrap_or(u8::MAX) as u32 * LOW_STEP).min(LOW_MAX) }
    /// Pin 10 shows it: the charger has no supply. The tests of Q15 and Q3 count only while this is true (audit).
    pub fn proven_off(&self) -> bool { self.off }
    /// It may hold VBAT up by itself. Not without V12: then pin 10 says nothing, and the head on its pack must not depend on the message. Then "pack there" comes only from the message.
    pub fn may_feed(&self) -> bool { self.v12 && !self.off }
    pub fn fresh(&self) -> bool { self.pack.is_some() && self.rx.same < SAME }
    pub fn output_on(&self) -> bool { self.fresh() && self.pack.map_or(false, |p| p.state & OUTPUT != 0 && p.stop & STOPPED == 0) }
    /// U48 may be closed onto a pack that charges.
    pub fn charging(&self) -> bool { self.at == At::On && !self.wake }

    pub fn ms(&mut self, i: In) -> Out {
        self.age = self.age.saturating_add(1); self.got = self.rx.ms(i.byte, i.err);
        if let Some(p) = self.got { self.pack = Some(p); self.age = 0 }
        if self.age >= OLD { self.pack = None; self.rx.count = NONE; self.rx.same = SAME }
        // the level was read before this call, so it belongs to the pins as they were
        if self.out.low { self.hi = 0; self.lo = 0 } else if i.off_pin { self.hi = self.hi.saturating_add(1); self.lo = 0 } else { self.lo = self.lo.saturating_add(1); self.hi = 0 }
        self.v12 = i.v12; if self.out.on || self.out.low || self.lo >= EDGE { self.off = false } else if self.hi >= EDGE { self.off = true }
        self.dumb = if self.pack.is_some() || !i.v12 || !i.run { 0 } else { self.dumb.saturating_add(1) };
        self.rest = if !self.out.on && self.fresh() && self.pack.map_or(false, |p| p.min >= RECOVERED && p.ma <= REST_MA) { self.rest.saturating_add(1) } else { 0 };
        if self.rest >= REST { self.low = 0 }
        if i.press { self.tries = 0; self.wait = 0; self.trips = 0; self.woke = false; if matches!(self.at, At::Broken | At::Gave | At::Pause) { self.go(At::Off) } }

        let p = self.pack; let low = p.map_or(false, |p| p.min < CELL_LOW); let line = p.map_or(false, |p| p.flags & LINE != 0); let full = p.map_or(false, |p| p.sum >= FULL_MV);
        let may = i.run && i.v12 && !i.quiet;
        let ok = may && self.fresh() && p.map_or(false, |p| p.ok()) && !(low && self.low >= LOW_MAX);
        let wake = may && p.is_none() && !self.woke && self.dumb >= DUMB && (i.vbat_mv < WAKE_MV || !matches!(self.at, At::Off));
        self.t = self.t.saturating_add(1);
        if self.charging() && low && (line || p.map_or(false, |p| p.ma > REST_MA)) && self.low < LOW_MAX { self.low += 1 }

        match self.at {
            At::Broken | At::Gave => {}
            At::NotOff => if self.hi >= SETTLE { self.go(At::Off) },
            At::Pause => { if self.wait > 0 { self.wait -= 1 } if self.wait == 0 { self.go(At::Off) } }
            // the test needs the pack's line off (audit). A pack that says nothing counts as off: dead, its line can't be on
            At::Off => if i.v12 && self.t >= OFF_SEEN && self.lo >= OFF_SEEN { self.go(At::NotOff) } else if !i.v12 || !(ok && !line || wake) { self.t = self.t.min(OFF_SEEN); self.lost = true } else if !wake && (i.vbat_mv.abs_diff(self.still) > STILL_MV || p.map_or(true, |p| i.vbat_mv.abs_diff(p.sum) > LESS_MV)) { self.still = i.vbat_mv; self.t = OFF_SEEN } else {
                if self.lost { self.lost = false; self.t = OFF_SEEN } if self.t >= OFF_SEEN + SETTLE && self.hi >= EDGE { self.wake = wake; if wake { self.woke = true } self.go(At::Block) } },
            // from here on anything wrong opens it in this same call
            _ if !i.run || !i.v12 || i.quiet => self.go(At::Off), // the rail went, not the charger: nothing is counted
            _ if self.wake && p.is_some() => self.go(At::Off), // it's awake
            _ if !self.wake && !self.fresh() => self.fail(), // or a bad data contact closes U48 all day long (audit)
            _ if !self.wake && !ok => { if self.at == At::On && self.t >= PROVEN && p.map_or(false, |p| p.state & WANTS == 0 && p.stop & STOPPED == 0 && p.faults & !UVP == 0) { self.trips = 0 } self.go(At::Off) }
            _ if self.at != At::On && line => self.go(At::Off), // the line came on in the middle of the test
            // step 1: pin 10 high trips U54, so U48 has to stay off
            At::Block => if self.lo >= EDGE { self.go(At::Broken) } else if self.t >= BLOCK { self.go(At::Clear) },
            At::Clear => if self.t >= CLEAR { self.go(At::Rise) },
            At::Rise => if self.t >= RISE { self.go(At::Prove) },
            // the first ms of `hi` may still be the pin's own rise
            At::Prove => if self.hi >= EDGE { if self.wake { self.go(At::Off) } else if full { self.wait = RETRY; self.go(At::Pause) } else { self.fail() } } else if self.t >= PROVE { self.go(At::On); self.tries = 0 },
            At::On => if self.hi >= EDGE { if self.wake { self.go(At::Off) } else { self.trips += 1; if self.trips > RELEASES { self.go(At::Gave) } else { self.wait = RETRY; self.go(At::Pause) } } } else if self.wake && self.t >= WAKE { self.go(At::Off) },
        }
        self.out = Out { on: matches!(self.at, At::Block | At::Rise | At::Prove | At::On), low: matches!(self.at, At::Clear | At::Rise) };
        self.out }
    fn go(&mut self, a: At) { self.at = a; self.t = 0; self.hi = 0; self.lo = 0; if a == At::Off { self.lost = true } }
    fn fail(&mut self) { self.tries += 1; if self.tries >= TRIES { self.tries = 0; self.wait = LONG_WAIT } else { self.wait = RETRY } self.go(At::Pause) }
}
