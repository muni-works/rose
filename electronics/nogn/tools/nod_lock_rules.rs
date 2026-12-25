//! U37's part that locks the nod, see U37_NOD_LOCK.md. No hardware access and no std, so tools/nod_lock_model.rs and the chip's program use this same file.
//! One call of Lock::pass per complete pass of the main loop, about every 1 ms. The two pins change only there, by hand, never from a timer, DMA or an interrupt.
//! It can only lock: a pin that moves means "not locked by U37", a steady one clears that memory. Nothing here can set a memory.

pub const NERV_AGE: u32 = 300; // ms without a new valid 0x013
pub const LOOP_AGE: u32 = 300; // ms without a new value of the control loop's counter
pub const READ_AGE: u32 = 20; // ms, older readings count as missing (audit)
pub const NOD_TIME: u32 = 30 * 60 * 1000; // ms enabled at most. Chosen by the coordinator, not calculated. Not on the desk: the head stays on there (Cam)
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
/// The motors' supply has to fit the place too (audit): about 16 V on the desk, over 28 V on a robot. The base's cut-out ends at 18.6 V, plus 1.5 % of this chip's own error.
pub const ROBOT_SUP: (u32, u32) = (28_000, 62_000);
pub const BASE_SUP: (u32, u32) = (14_600, 18_900);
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
    pub slip: SlipOut, // nod's clutch: without a passed test or a running one no wave, reason 15
    pub turn: SlipOut, // turning's, only reported: nerv holds that axis
    pub trip: u8, // 7 too fast, 14 undervoltage, 8 too much current, 9 current without movement, 0 none
}

/// An angle in 0.01 degree, or a rate in 0.01 degree per second, with the time it was measured. For the head's sensor `at` only moves on when the chip's own counter did and the checksum was right.
#[derive(Clone, Copy, Default)]
pub struct Ang { pub v: i32, pub at: u32 }
/// One axis: angles from which the head surely sits in the rubber, the range the sensor can show at all, and the longest a test may take
pub struct Axis { pub end: (i32, i32), pub range: (i32, i32), pub time: u32 }
/// Rubber starts at 16.7 degrees back and 17.7 down (gryp), 1.2 degrees off for the sensor
pub const NOD: Axis = Axis { end: (-1550, 1650), range: (-2200, 2300), time: 30_000 };
pub const WARN: u32 = 10_000; // ms of light or sound between the person's yes and the first movement (audit)
pub const STILL: i32 = 30; // the head may show this much during the slip. 0.5 degrees are allowed (audit), 0.2 are left for the sensor
pub const TURNS: i32 = 500; // and the motor has to turn this much meanwhile (audit)
pub const APART: i32 = 400; // motor and head may drift apart by this much outside the stops: play in the gears, a guess
pub const MOTOR_AGE: u32 = 100; // ms, the motor's angle comes over CAN
pub const GOOD_FOR: u32 = 2 * 60 * 60 * 1000; // ms a passed test counts on a robot (audit). Then locked
pub const DAILY: u32 = 24 * 60 * 60 * 1000; // ms, the desk tests itself this long after the last pass. Overdue doesn't lock (Cam)
pub const RETRY: u32 = 10 * 60 * 1000; // ms between two tries, a guess
pub const AT_STOP: u32 = 5_000; // ms the head may sit at a stop without the clutch slipping. Longer: failed
pub const RATE_MIN: i32 = 300; // the motor's rate from which the rate sensor has to see something
pub const RATE_TIME: u32 = 500; // ms (audit)

#[derive(Clone, Copy, Default)]
pub struct SlipIn { pub t: u32, /** a person's yes, held. Falls: cancelled */ pub asked: bool, /** desk: daily test instead of the two hours */ pub desk: bool, /** daily test switched on, and nobody busy with the head. Falls: called off */ pub quiet: bool, pub motor: Ang, pub motor_rate: i32, pub head: Ang, pub rate: Ang }
/// `state`: 0 not known, 1 known, 2 slipped, as in 0x016 byte 3. `allow`: the nod may be enabled. `warn`: light or sound on, nothing may move. `due`: daily test overdue, only a remark
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct SlipOut { pub state: u8, pub running: bool, pub allow: bool, pub warn: bool, pub due: bool }
#[derive(Clone, Copy, PartialEq)] enum Stage { Idle, Warn, Run }
/// Watches the slip test and everything after it. It moves nothing: whoever drives the motor, it passes only if the clutch slipped at both stops.
pub struct Slip { ax: Axis, stage: Stage, state: u8, asked: bool, from: u32, m0: Option<i32>, done: u8, side: Option<u8>, r: (i32, i32), off: Option<i32>, since: u32, slow: Option<u32>, auto: bool, due: bool, tried: u32, at_stop: Option<u32> }

impl Slip {
    pub fn new(ax: Axis) -> Self { Slip { ax, stage: Stage::Idle, state: 0, asked: false, from: 0, m0: None, done: 0, side: None, r: (0, 0), off: None, since: 0, slow: None, auto: false, due: false, tried: 0, at_stop: None } }
    fn end(&mut self, state: u8) { self.stage = Stage::Idle; self.state = state; self.slow = None; self.auto = false; self.at_stop = None }
    /// Ends without a verdict. A daily test leaves everything as it was and tries again later, one after a person's yes has to be asked for again
    fn call_off(&mut self, t: u32) { let s = if self.auto { 1 } else { 0 }; self.tried = t; self.end(s); self.off = None }
    pub fn pass(&mut self, i: SlipIn) -> SlipOut {
        let t = i.t; let (m, h) = (i.motor.v, i.head.v);
        let fresh_m = age(t, i.motor.at) <= MOTOR_AGE;
        let fresh = fresh_m && age(t, i.head.at) <= READ_AGE && h >= self.ax.range.0 && h <= self.ax.range.1;
        if i.asked && !self.asked { self.stage = Stage::Warn; self.state = 0; self.from = t; self.m0 = None; self.auto = false; self.at_stop = None }
        if !i.asked && self.stage != Stage::Idle { self.end(0) }
        // the desk's daily test. The motors' supply stays on and no memory changes, so the hardware never has to tell it from a stop
        if self.auto && !i.quiet { self.call_off(t) }
        if i.desk && i.quiet && self.stage == Stage::Idle && self.state == 1 && self.due && age(t, self.tried) >= RETRY { self.auto = true; self.stage = Stage::Warn; self.from = t; self.m0 = None }
        self.asked = i.asked;
        if self.stage == Stage::Warn {
            if fresh_m && (m - *self.m0.get_or_insert(m)).abs() > 100 { self.call_off(t) } // moved before the warning was over
            else if age(t, self.from) >= WARN { self.stage = Stage::Run; self.from = t; self.done = 0; self.side = None; self.off = None } }
        else if self.stage == Stage::Run {
            let side = if h >= self.ax.end.1 { Some(0) } else if h <= self.ax.end.0 { Some(1) } else { None };
            if side.is_none() || self.side != side { self.at_stop = None } else { self.at_stop.get_or_insert(t); }
            let stuck = side.is_some_and(|k| self.done >> k & 1 == 0) && self.at_stop.is_some_and(|a| age(t, a) > AT_STOP);
            if !fresh || stuck { self.end(0) } else if age(t, self.from) >= self.ax.time { self.call_off(t) }
            else if let Some(k) = side {
                let out = if k == 0 { m - self.r.0 } else { self.r.0 - m };
                // still going into the rubber, or motor going back: start counting again from here
                if self.side != side || (h - self.r.1).abs() > STILL || out < 0 { self.r = (m, h) } else if out >= TURNS { self.done |= 1 << k }
                self.side = side; self.off = None }
            else { self.side = None; let off = *self.off.get_or_insert(m - h);
                if (m - h - off).abs() > APART { self.end(0) } // slipped on the way: something was in it
                // known only once the head has come away from the second stop again, so a sensor that died there doesn't pass
                else if self.done == 3 && h > self.ax.end.0 + 200 && h < self.ax.end.1 - 200 { self.end(1); self.since = t; self.due = false; self.tried = t.wrapping_sub(RETRY) } } }
        else if self.state == 1 {
            let off = *self.off.get_or_insert(m - h);
            if i.motor_rate.abs() >= RATE_MIN && i.rate.v.abs() < i.motor_rate.abs() / 2 { self.slow.get_or_insert(t); } else { self.slow = None }
            // motor without power: its angle stops coming, and the clutch may be turned by hand unseen
            if !fresh || age(t, i.rate.at) > READ_AGE || !i.desk && age(t, self.since) >= GOOD_FOR { self.end(0) }
            else if (m - h - off).abs() > APART || self.slow.is_some_and(|a| age(t, a) > RATE_TIME) { self.end(2) } }
        if self.state == 1 && age(t, self.since) >= DAILY { self.due = true; self.tried = if age(t, self.tried) > RETRY { t.wrapping_sub(RETRY) } else { self.tried } }
        SlipOut { due: self.due, state: self.state, running: self.stage == Stage::Run, allow: self.stage != Stage::Idle || self.state == 1, warn: self.stage == Stage::Warn }
    }
}

pub const HOLD: u32 = 3_000; // ms the latch's cap has to be held for a yes (audit)
pub const HOLD_MAX: u32 = 10_000; // longer: stuck, no yes
pub const C_DIFFER: u32 = 500; // ms C1 and C2 may disagree (audit)
/// The person's yes on the desk: switches C1 and C2 under the latch's cap, closed at rest, open when pressed. Each cuts the motors by itself, this only counts the time.
/// `arm`: pressed long enough, the waves may run, so the memories can be set by the switches closing, C1 for A and C2 for B. Not by this program: it has no way to set them.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct YesOut { pub asked: bool, pub arm: bool, pub stuck: bool }
pub struct Yes { at: Option<u32>, both: Option<u32>, apart: Option<u32>, bad: bool, void: bool, asked: bool, begun: bool, ran: bool }
impl Yes {
    pub fn new() -> Self { Yes { at: None, both: None, apart: None, bad: false, void: false, asked: false, begun: false, ran: false } }
    /// `c`: C1 and C2, true = open, a missing reading counts as open. `still`: base standing, head seated and not turned since the press. `slip`: what Slip said last
    pub fn pass(&mut self, t: u32, c: (bool, bool), still: bool, slip: SlipOut) -> YesOut {
        let (open, both) = (c.0 || c.1, c.0 && c.1);
        if c.0 != c.1 { let a = *self.apart.get_or_insert(t); if age(t, a) > C_DIFFER { self.bad = true } } else { self.apart = None }
        // a press that stops something, and one that was there from the start, is no yes, however long it lasts
        if open && self.at.is_none() { self.at = Some(t); self.void = !self.begun || self.asked; self.bad = c.0 != c.1 && self.bad; self.both = None }
        if both { self.both.get_or_insert(t); } if self.bad { self.void = true }
        self.begun = true;
        if open || !still { self.asked = false } if !still { self.void = true }
        // test failed, slipped or two hours over: used up
        if self.asked && slip.allow { self.ran = true } if self.ran && !slip.allow { self.asked = false } if !self.asked { self.ran = false }
        let long = self.at.map_or(0, |a| age(t, a)); let held = self.both.map_or(0, |a| age(t, a)); if long > HOLD_MAX { self.void = true }
        let arm = open && !self.void && held >= HOLD; // stays while one of the two is closing after the other
        if !open { if self.at.is_some() && !self.void && held >= HOLD { self.asked = true } self.at = None; self.both = None; self.void = false }
        YesOut { asked: self.asked, arm, stuck: self.bad || open && long > HOLD_MAX }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Place { Unknown, Robot, Base }

pub struct Out { pub pin_a: bool, pub pin_b: bool, pub frame: Option<[u8; 8]> }

pub struct Lock { pub place: Place, pub go: bool, pub why: u8, pub fault: bool, pub seen: u8, thr_ok: Place, thr_bad: Option<u32>, was_on6: bool, begun: bool, level: bool,
    nerv_at: Option<u32>, seq: Option<u8>, start: Option<u16>, bit3: bool, bit6: bool, count: Option<u16>, count_at: Option<u32>,
    seat_ok: u32, base_from: Option<u32>, off_at: u32, on_at: Option<u32>, differ: Option<u32>, t0: u32, s0: u32, passes: u32,
    prev: u32, sent: u32, sent_s: u32, sent_n: u32, last: [u8; 4], out_seq: u8, was_free: bool }

pub fn crc8(id: u16, b: &[u8]) -> u8 { let mut c = 0u8; for &x in id.to_le_bytes().iter().chain(b) { c ^= x; for _ in 0..8 { c = if c & 0x80 != 0 { c << 1 ^ 7 } else { c << 1 } } } c }
fn age(now: u32, at: u32) -> u32 { now.wrapping_sub(at) }
fn within(r: Read, t: u32, w: (u16, u16)) -> bool { age(t, r.at) <= READ_AGE && r.mv >= w.0 as u32 && r.mv <= w.1 as u32 }

impl Lock {
    pub fn new() -> Self { Lock { place: Place::Unknown, go: false, why: 1, fault: false, seen: 0, thr_ok: Place::Unknown, thr_bad: None, was_on6: false, begun: false, level: false,
        nerv_at: None, seq: None, start: None, bit3: false, bit6: false, count: None, count_at: None, seat_ok: 0, base_from: None, off_at: 0, on_at: None, differ: None, t0: 0, s0: 0, passes: 0,
        prev: 0, sent: 0, sent_s: 0, sent_n: 0, last: [0xff; 4], out_seq: 0, was_free: false } }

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
        if any { let from = *self.on_at.get_or_insert(t); if self.place != Place::Base && age(t, from) >= NOD_TIME { stop = 6 } } else { self.on_at = None }

        let sup = if self.place == Place::Base { BASE_SUP } else { ROBOT_SUP };
        if !i.slip.allow { stop = 15 }
        if self.thr_ok != self.place || on6 && (i.port6.mv < sup.0 || i.port6.mv > sup.1) { stop = if low6 && self.was_free { 2 } else { 13 } }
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
        let b3 = i.slip.state | i.turn.state << 2 | (i.slip.running as u8) << 4 | (i.turn.running as u8) << 5;
        let now = [b0, self.why, self.start.unwrap_or(0) as u8, b3];
        // a stopped clock mustn't keep the message about it back
        self.sent_n += 1; let since = age(t, self.sent).max(age(i.slow, self.sent_s)).max(if self.fault { self.sent_n / 20 } else { 0 });
        let frame = if since >= SEND_EVERY || now != self.last && since >= SEND_GAP { self.last = now; self.sent = t; self.sent_s = i.slow; self.sent_n = 0;
            let mut m = [now[0], now[1], now[2], now[3], 0, 1, self.out_seq, 0]; m[7] = crc8(0x16, &m[..7]); self.out_seq = self.out_seq.wrapping_add(1); Some(m) } else { None };
        Out { pin_a: self.level, pin_b: self.level, frame }
    }
    fn fail(&mut self, why: u8) { if !self.fault { self.why = why } self.fault = true; self.go = false }
}
