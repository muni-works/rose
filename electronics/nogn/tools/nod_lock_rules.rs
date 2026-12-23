//! U37's part that locks the nod, see U37_NOD_LOCK.md. No hardware access and no std, so tools/nod_lock_model.rs and the chip's program use this same file.
//! One call of Lock::pass per complete pass of the main loop, about every 1 ms. The two pins change only there, by hand, never from a timer, DMA or an interrupt.
//! It can only lock: a pin that moves means "not locked by U37", a steady one clears that memory. Nothing here can set a memory.

pub const NERV_AGE: u32 = 300; // ms without a new valid 0x013
pub const LOOP_AGE: u32 = 300; // ms without a new value of the control loop's counter
pub const READ_AGE: u32 = 20; // ms, older readings count as missing (audit)
pub const NOD_TIME: u32 = 30 * 60 * 1000; // ms enabled at most. Chosen by the coordinator, not calculated
pub const OFF_MIN: u32 = 1000; // ms the wave stays off, and by then both memories have to read "locked"
pub const BASE_WAIT: u32 = 2000; // ms of the base's level and no nerv
pub const SEAT_BAD: u32 = 20; // ms
pub const DIFFER: u32 = 30; // ms the two memories may disagree: a pump takes 20
pub const SEND_EVERY: u32 = 50; // ms, nerv's figure
pub const SEND_GAP: u32 = 5; // ms at least between two messages, so a flickering input can't fill the bus (audit)
pub const CLOCK_WIN: u32 = 50; // ms, the two clocks are compared over this
pub const CLOCK_OFF: u32 = 8; // ms they may differ in it: the slow one is 7 % off at most, plus rounding
pub const PASS_MAX: u32 = 1000; // passes in which at least one clock has to get that far
pub const ROBOT_MV: (u16, u16) = (850, 1400);
pub const BASE_MV: (u16, u16) = (1950, 2550);
/// Where the hardware's undervoltage threshold has to be, as this chip measures it: 30 V on a robot, 15.3 V on the desk. Tells the two apart, it can't prove the 1 %.
pub const ROBOT_THR: (u32, u32) = (28_000, 32_000);
pub const BASE_THR: (u32, u32) = (14_600, 16_050);
pub const THR_BAD: u32 = 100; // ms a wrong threshold may be read before it's a fault for good
pub const BASE_TOP: u32 = 20_000; // port 6 on the desk: the base's own cut-out ends at 18.6 V, more isn't a desk
pub const DEAD_MV: u32 = 10_000; // port 6 and behind a switch: less counts as off. A motor turned by hand makes about 6 V

/// A reading in mV and the time at which its conversion finished. A converter that stopped leaves an old time.
#[derive(Clone, Copy, Default)]
pub struct Read { pub mv: u32, pub at: u32 }

#[derive(Clone, Copy, Default)]
pub struct In {
    pub t: u32, // ms, crystal
    pub slow: u32, // ms, from the chip's second oscillator
    pub nerv: Option<[u8; 8]>, // 0x013 as received
    pub count: Option<u16>, // control loop's counter, checksum right
    pub bus_off: bool,
    pub seat1: Read, pub port6: Read, pub behind_a: Read, pub behind_b: Read,
    /// Undervoltage threshold as the start test measures it, only while both memories are locked. 0 with an old time: not measured.
    pub thr: Read,
    pub free_a: bool, pub free_b: bool, // the two memories
    /// Start test, the switches are in series, A first: 1 both told to close, 2 B alone off, 3 A alone off, 0 no test. Not final, it changes with the circuit.
    pub step: u8,
    pub neck_open: bool, // neck motors' switch open, motors still fed
    pub trip: u8, // 7 too fast, 14 undervoltage, 8 too much current, 9 current without movement, 0 none
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Place { Unknown, Robot, Base }

pub struct Out { pub pin_a: bool, pub pin_b: bool, pub frame: Option<[u8; 8]> }

pub struct Lock { pub place: Place, pub go: bool, pub why: u8, pub fault: bool, pub seen: u8, thr_ok: Place, thr_bad: Option<u32>, was_on6: bool, begun: bool, level: bool,
    nerv_at: Option<u32>, seq: Option<u8>, start: Option<u16>, bit3: bool, bit6: bool, count: Option<u16>, count_at: Option<u32>,
    seat_ok: u32, base_from: Option<u32>, off_at: u32, on_at: Option<u32>, differ: Option<u32>, t0: u32, s0: u32, passes: u32,
    prev: u32, sent: u32, sent_s: u32, sent_n: u32, last: [u8; 3], out_seq: u8, was_free: bool }

pub fn crc8(id: u16, b: &[u8]) -> u8 { let mut c = 0u8; for &x in id.to_le_bytes().iter().chain(b) { c ^= x; for _ in 0..8 { c = if c & 0x80 != 0 { c << 1 ^ 7 } else { c << 1 } } } c }
fn age(now: u32, at: u32) -> u32 { now.wrapping_sub(at) }
fn within(r: Read, t: u32, w: (u16, u16)) -> bool { age(t, r.at) <= READ_AGE && r.mv >= w.0 as u32 && r.mv <= w.1 as u32 }

impl Lock {
    pub fn new() -> Self { Lock { place: Place::Unknown, go: false, why: 1, fault: false, seen: 0, thr_ok: Place::Unknown, thr_bad: None, was_on6: false, begun: false, level: false,
        nerv_at: None, seq: None, start: None, bit3: false, bit6: false, count: None, count_at: None, seat_ok: 0, base_from: None, off_at: 0, on_at: None, differ: None, t0: 0, s0: 0, passes: 0,
        prev: 0, sent: 0, sent_s: 0, sent_n: 0, last: [0xff; 3], out_seq: 0, was_free: false } }

    pub fn pass(&mut self, i: In) -> Out {
        let t = i.t;
        if !self.begun { self.begun = true; self.off_at = t; self.seat_ok = t; self.t0 = t; self.s0 = i.slow; self.prev = t; self.sent = t; self.sent_s = i.slow }
        let mut stop = 0u8; // reason, 0 = nothing says lock

        // the loop itself stood still for longer than the pumps hold: everything heard before that is void, and a full second from here on.
        // Longer than NERV_AGE and LOOP_AGE, so one old value that looks new can't enable anything
        let held = age(t, self.prev) > READ_AGE; self.prev = t; if held { self.nerv_at = None; self.count_at = None; self.off_at = t }

        // two clocks, and the count of passes as the third: one of them stands still or runs wrong = fault for good
        self.passes += 1; let (dt, ds) = (age(t, self.t0), age(i.slow, self.s0));
        if dt.max(ds) >= CLOCK_WIN { if dt.abs_diff(ds) > CLOCK_OFF + dt.max(ds) / 12 { self.fail(11) } self.t0 = t; self.s0 = i.slow; self.passes = 0 }
        else if self.passes > PASS_MAX { self.fail(11) }

        // nerv: right checksum, right version, and the sequence has to move
        if let Some(m) = i.nerv { if crc8(0x13, &m[..7]) == m[7] && m[5] == 1 && self.seq != Some(m[6]) {
            let n = u16::from_le_bytes([m[0], m[1]]); if self.start.is_some_and(|s| s != n) { stop = 4 }
            self.start = Some(n); self.seq = Some(m[6]); self.nerv_at = Some(t); self.bit3 = m[4] & 8 != 0; self.bit6 = m[4] & 64 != 0; self.place = Place::Robot } }
        // old times are dropped, so a wrap of the clock can't make them young again
        if self.nerv_at.is_some_and(|a| age(t, a) > NERV_AGE) { self.nerv_at = None }
        if i.count.is_some() && i.count != self.count { self.count = i.count; self.count_at = Some(t) }
        if self.count_at.is_some_and(|a| age(t, a) > LOOP_AGE) { self.count_at = None }

        // robot or base: robot unless the base's level stands for 2 s and nerv has never been heard. Never back to base
        let (robot, base) = (within(i.seat1, t, ROBOT_MV), within(i.seat1, t, BASE_MV));
        if if self.place == Place::Base { base } else { robot } { self.seat_ok = t }
        let seat_bad = age(t, self.seat_ok) > SEAT_BAD; if seat_bad { self.seat_ok = t.wrapping_sub(SEAT_BAD + 1) }
        match self.place {
            Place::Unknown => if robot { self.place = Place::Robot } else if !base { self.base_from = None }
                else { let from = *self.base_from.get_or_insert(t); if age(t, from) >= BASE_WAIT { self.place = Place::Base; self.seat_ok = t } },
            Place::Base => if seat_bad { self.place = Place::Robot },
            Place::Robot => {} }

        // port 6 counts as off only with a fresh reading, and on a robot only if nerv says so too. A dead input here would skip the proof below
        let low6 = age(t, i.port6.at) <= READ_AGE && i.port6.mv < DEAD_MV;
        let off6 = low6 && match self.place { Place::Robot => self.bit6 && self.nerv_at.is_some(), Place::Base => true, Place::Unknown => false };
        // what the start test has seen is void whenever port 6 is off, can't be read, or nerv says it's off (audit)
        let void6 = low6 || age(t, i.port6.at) > READ_AGE || self.place == Place::Robot && self.bit6;
        let (va, vb) = (age(t, i.behind_a.at) <= READ_AGE, age(t, i.behind_b.at) <= READ_AGE);
        let (up_a, up_b) = (i.behind_a.mv > DEAD_MV, i.behind_b.mv > DEAD_MV);
        // both inputs show voltage once, before a 0 there counts as "off". Then each switch has to open alone
        if void6 { self.seen = 0 } else if va && vb { match i.step { 1 if up_a && up_b => self.seen |= 1, 2 if up_a && !up_b => self.seen |= 2, 3 if !up_a => self.seen |= 4, _ => {} } }

        // the two memories
        let (free, any) = (i.free_a && i.free_b, i.free_a || i.free_b);
        // the threshold has to fit the place, neck or desk (audit). Measured anew after every time port 6 was on, and for another place
        let on6 = age(t, i.port6.at) <= READ_AGE && i.port6.mv >= DEAD_MV;
        if self.was_on6 && low6 { self.thr_ok = Place::Unknown } self.was_on6 = on6 || self.was_on6 && !low6;
        if self.place != Place::Unknown && !any && (if self.place == Place::Base { base } else { robot }) && age(t, i.thr.at) <= READ_AGE && i.thr.mv > 0 {
            let w = if self.place == Place::Base { BASE_THR } else { ROBOT_THR };
            if i.thr.mv >= w.0 && i.thr.mv <= w.1 { self.thr_ok = self.place; self.thr_bad = None }
            else { self.thr_ok = Place::Unknown; let from = *self.thr_bad.get_or_insert(t); if age(t, from) > THR_BAD { self.fail(13) } } }
        else { self.thr_bad = None }

        if i.free_a != i.free_b { let from = *self.differ.get_or_insert(t); if age(t, from) > DIFFER { self.fail(12) } } else { self.differ = None }
        if any { let from = *self.on_at.get_or_insert(t); if age(t, from) >= NOD_TIME { stop = 6 } } else { self.on_at = None }

        if self.thr_ok != self.place || self.place == Place::Base && on6 && i.port6.mv > BASE_TOP { stop = if low6 && self.was_free { 2 } else { 13 } }
        if i.trip != 0 { stop = i.trip }
        if !va || !vb || seat_bad || held { stop = 11 }
        if self.count_at.is_none() { stop = 10 }
        match self.place {
            Place::Robot => { if (self.nerv_at.is_none() || i.bus_off) && stop != 11 { stop = 4 } if self.bit3 { stop = 3 } }
            Place::Base => {}
            Place::Unknown => stop = 1 }
        // somebody else locked it: a button, or port 6 went
        if self.was_free && !any && self.go && stop == 0 { self.why = if low6 { 2 } else { 5 } } self.was_free = any;

        // off at once. On again after 1 s without any reason, and only with both memories seen locked
        if self.fault { self.go = false }
        else if stop != 0 { if self.go || any { self.why = stop } if self.go { self.off_at = t; self.go = false } else if age(t, self.off_at) >= OFF_MIN { if any { self.fail(12) } self.off_at = t.wrapping_sub(OFF_MIN) } }
        else if !self.go && age(t, self.off_at) >= OFF_MIN { if any { self.fail(12) } else { self.go = true } }
        if self.go { self.level = !self.level }

        let quiet = va && vb && i.behind_a.mv < DEAD_MV && i.behind_b.mv < DEAD_MV;
        let tested = self.seen == 7;
        let b0 = (!any && quiet && (off6 || tested)) as u8 | (free as u8) << 1 | (i.neck_open as u8) << 2 | ((self.fault || i.trip != 0) as u8) << 3
            | (tested as u8) << 4 | (self.nerv_at.is_some() as u8) << 5;
        let now = [b0, self.why, self.start.unwrap_or(0) as u8];
        // a stopped clock mustn't keep the message about it back
        self.sent_n += 1; let since = age(t, self.sent).max(age(i.slow, self.sent_s)).max(if self.fault { self.sent_n / 20 } else { 0 });
        let frame = if since >= SEND_EVERY || now != self.last && since >= SEND_GAP { self.last = now; self.sent = t; self.sent_s = i.slow; self.sent_n = 0;
            let mut m = [now[0], now[1], now[2], 0, 0, 1, self.out_seq, 0]; m[7] = crc8(0x16, &m[..7]); self.out_seq = self.out_seq.wrapping_add(1); Some(m) } else { None };
        Out { pin_a: self.level, pin_b: self.level, frame }
    }
    fn fail(&mut self, why: u8) { if !self.fault { self.why = why } self.fault = true; self.go = false }
}
