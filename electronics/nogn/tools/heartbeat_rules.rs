//! Rules of the heartbeat chip (U37). No hardware access and no std, so tools/heartbeat_model.rs and the chip's program use this same file.
//! One call of Hb::ms per complete pass of the main loop, every 1 ms. The hardware watchdog is fed only after a complete pass.

pub const QUIET_STOP: u16 = 40; // ms without a new counter value = stop, so nerv knows within 50 ms. Not to be raised without the coordinator
pub const STEADY: u16 = 1000; // ms of fresh counter values before "run" (again)
pub const NO_TOGGLE: u16 = 150; // ms without a module toggle: U25's pulse (90 ms at most) is surely over
pub const SEND_EVERY: u8 = 10; // ms
pub const HELD_HIGH: u16 = 5; // ms of "stop" on the line although both switches say "run": 48 V on the wire, R837 burns (audit)
pub const EDGE_FRESH: u16 = 15; // ms. The module toggled this recently, so U25's pulse (37 ms at least) surely still runs
pub const BUS_OFF_WAIT: u16 = 1000; // ms, before one counted try to come back

#[derive(Clone, Copy, Default)]
pub struct In {
    /// A new value of the control loop's counter arrived, checksum right.
    pub counter: Option<u16>,
    /// An edge on the module's own ESTOP toggle.
    pub toggle: bool,
    /// ESTOP line reads high = stop.
    pub line_high: bool,
    pub bus_off: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum At { WaitQuiet, OwnOn, WaitToggle, Ready, Fault }

pub struct Out { pub own: bool, pub frame: Option<[u8; 8]>, pub rejoin: bool }

pub struct Hb { pub at: At, t: u16, still: u16, last: Option<u16>, pub quiet: u16, steady: u16, wrong: u16, held: u16, pub run: bool, seq: u8, tick: u8, off_t: u16, pub bus_offs: u8 }

pub fn crc8(b: &[u8]) -> u8 { let mut c = 0u8; for &x in b { c ^= x; for _ in 0..8 { c = if c & 0x80 != 0 { c << 1 ^ 7 } else { c << 1 } } } c }

impl Hb {
    pub fn new() -> Self { Hb { at: At::WaitQuiet, t: 0, still: 0, last: None, quiet: u16::MAX, steady: 0, wrong: 0, held: 0, run: false, seq: 0, tick: 0, off_t: 0, bus_offs: 0 } }

    pub fn ms(&mut self, i: In) -> Out {
        // the counter has to change; the same value again is not a sign of life
        let fresh = i.counter.is_some() && i.counter != self.last; if fresh { self.last = i.counter; self.quiet = 0 } else { self.quiet = self.quiet.saturating_add(1) }
        self.still = if i.toggle { 0 } else { self.still.saturating_add(1) };
        self.t = self.t.saturating_add(1);
        let mut own = false;
        match self.at {
            // module's switch surely off, own off: the torso has to pull the line up. Without a torso it waits here
            At::WaitQuiet => if self.still < NO_TOGGLE || !i.line_high { self.t = 0 } else if self.t >= 10 { self.go(At::OwnOn); own = true },
            // own switch on alone for 2 ms: a low line means Q800 or U25 is stuck at "run"
            At::OwnOn => if !i.line_high { self.go(At::Fault) } else if self.t >= 2 { self.go(At::WaitToggle) } else { own = true },
            // module's switch on alone: a low line means Q59 is stuck
            At::WaitToggle => if !i.line_high { self.go(At::Fault) } else if self.still >= NO_TOGGLE { self.t = 0 } else if self.t >= NO_TOGGLE { self.go(At::Ready) },
            At::Ready | At::Fault => {}
        }
        self.steady = if self.quiet < QUIET_STOP && self.at == At::Ready && !i.bus_off && self.off_t == 0 { self.steady.saturating_add(1) } else { 0 };
        let ran = self.run; self.run = self.steady >= STEADY;
        if self.at == At::Ready { own = self.run;
            // off, but the line stays low for 10 ms: both switches don't open
            self.wrong = if !self.run && !i.line_high { self.wrong + 1 } else { 0 }; if self.wrong >= 10 { self.go(At::Fault); own = false }
            // both on, but the line stays high: a foreign voltage. Opened once and for good, "run" ends with it
            self.held = if ran && self.run && i.line_high && self.still < EDGE_FRESH { self.held + 1 } else { 0 };
            if self.held >= HELD_HIGH { self.go(At::Fault); self.run = false; self.steady = 0; own = false } }

        // bus off: nothing is sent, so nerv sees silence. One counted try to come back after a second
        let mut rejoin = false;
        if i.bus_off { if self.off_t == 0 { self.bus_offs = self.bus_offs.saturating_add(1) } self.off_t += 1; if self.off_t > BUS_OFF_WAIT { rejoin = true; self.off_t = 1 } } else { self.off_t = 0 }
        self.tick += 1; let mut frame = None;
        if self.tick >= SEND_EVERY || (ran && !self.run) { // the end of "run" doesn't wait for the next turn
            self.tick = 0; if !i.bus_off { self.seq = self.seq.wrapping_add(1); frame = Some(self.frame()) } }
        Out { own, frame, rejoin }
    }
    fn go(&mut self, a: At) { self.at = a; self.t = 0 }

    /// Counter, quiet time in ms (stops at 65535), state, bus-off count, own sequence, checksum.
    /// State: bit 0 run, bit 1 start test passed, bit 2 fault, bit 7 waiting for the module's ESTOP toggle. The program adds 48 V good (3), module supply good (4), latch report (5), watchdog reset (6).
    fn frame(&self) -> [u8; 8] {
        let c = self.last.unwrap_or(0).to_le_bytes(); let q = self.quiet.to_le_bytes();
        let st = self.run as u8 | ((self.at == At::Ready) as u8) << 1 | ((self.at == At::Fault) as u8) << 2 | ((self.at == At::WaitToggle) as u8) << 7;
        let mut f = [c[0], c[1], q[0], q[1], st, self.bus_offs, self.seq, 0]; f[7] = crc8(&f[..7]); f }
}
