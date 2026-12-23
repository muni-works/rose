//! Rules of the shutdown latch chip (U36). No hardware access and no std, so tools/latch_model.rs and the chip's program use this same file.
//! Integer milliseconds. The chip's program must not copy or change these rules.

/// Is the battery part on the board? Not on the first one (coordinator, 2026-12-23, parts in battery_block.loon). A fixed value, no pin: "pack", "low pack" and "button" are then never true, whatever an input says.
/// The old rules and tests stay for later: build with --cfg pack. Without a pack only service clears an over-voltage, a shorted Q1 or ten failed starts.
pub const PACK: bool = cfg!(pack);

pub const STEP: u32 = 50; // ms between calls of Chip::step
pub const ABSENT: u32 = 1000; // a supply must be gone this long before its return counts
/// 48 V away for less than this may be a loose contact, not a person: its return starts the head, but uses up one of the DIPS tries (audit). Longer, or the pack's button: a person.
/// Has to stay under the time the memory lasts without power, 13 s at worst. After that every count is gone and the next start is a first start.
pub const LONG: u32 = 10_000;
/// Neck contact broke for an instant with no pack: U32 has latched off, 48 V is still there (coordinator, 2026-12-22). Off for DIP_WAIT, which also resets U32,
/// then a normal start with all tests. Only if the 48 V reading itself dropped just before (Sag) and VSYS_OR really went (VSYS_MV): a fault behind Q44 is a Cut, no retry (audit).
/// DIPS tries in all, running doesn't give them back. Then off until 48 V was away for LONG or the pack comes back.
pub const DIP_WAIT: u32 = 1000;
pub const WENT: u32 = STEP; // the step of the loss and one more: after any cut U32 opens by itself, 29 ms later at the earliest (audit)
/// Running this long with 48 V but nothing behind the switch: the converter or Q44 is broken, CHUK_EN is open, or the over-voltage latch Q60/Q61 holds. NoRail: held like Over, but with its own text, "48 V is there, but no 12 V". Counted only once Q1Probe has let Q44 close.
pub const DIP_START: u32 = 4000;
pub const DIPS: u8 = 3;
/// So many returns of 48 V with RUN on and the module's supply still missing: a contact that flickers onto a fault (audit). Counts as NoRail.
pub const FLICKS: u8 = 3;
/// Pack in, gaps over LONG: each return looks like a person, so every count starts again. Ten such closings an hour, then 48 V stays off until the pack's button (coordinator, 2026-12-22).
pub const TEN: usize = 10;
pub const HOUR: u32 = 3_600_000;
pub const GOOD12: u32 = 60_000; // V12 without a gap this long: the converter counts as good again
pub const TRIAL: u32 = 1000; // after a press on a stored hold: V12 had come up and is away this long with 48 V there: held again
pub const FED: u32 = 300; // V12 falls under 9 V in 0.1 s when 48 V goes. Still there after this: Q3 is shorted and the pack feeds V12 (audit)
pub const SETTLE: u32 = 300; // ignore "hot" and "fan stopped" this soon after the input supply came back

#[derive(Clone, Copy, Default, Debug)]
pub struct In { pub v48: bool, pub pack: bool, pub vsys: bool, pub hot: bool, pub low: bool, pub sdreq_n: bool, pub good: bool, pub fan_dead: bool, pub sensor: bool, pub over: bool, pub sag: bool, /** V12 ahead of the ideal diode, over V12_MV */ pub v12: bool, /** TripTest::busy: the gap in V12 is ours */ pub testing: bool, /** 48 V is there but too low to say whether Q44 is on, see v48_level */ pub low48: bool, /** Diode::step: a FET carries the load on its body diode and the head hasn't shut down */ pub diode: bool, /** 48 V is back but Q15 or Q1 hasn't passed its test since: Q15Live::busy or not Q1Probe::done */ pub untested: bool, /** 48 V under START48_MV: too low for a start without a pack */ pub weak48: bool, /** 48 V under STEADY_MV in this step: U32 may have opened (audit) */ pub drop48: bool, /** V12 over V12_CAME_MV in any fast sample of this step, also one only 5 ms long */ pub rose: bool, /** Button::step: a person pressed the pack's button. Only this clears what waits for a person */ pub press: bool }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Why { None, Request, Heat, Fan, Empty, Cut, Memory, Switch, Sensor, Over, Dip, NoRail, Diode }
const WHY: [Why; 13] = [Why::None, Why::Request, Why::Heat, Why::Fan, Why::Empty, Why::Cut, Why::Memory, Why::Switch, Why::Sensor, Why::Over, Why::Dip, Why::NoRail, Why::Diode];

/// Why 48 V is held off for good, each with its own text. Rail: "48 V is there, but no 12 V". Trip: "over-voltage protection failed its test". Q15: "pack switch doesn't open". Q3: "12 V switch doesn't open, the pack feeds the 12 V rail". All: "Running on the battery".
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Held { Rail, Trip, Q15, Q3 }

/// `cuts` counts hardware cuts in a row: heat, fan, or the module's supply lost while RUN is on and a supply is there.
pub struct Chip { off: bool, pub why: Why, ran: bool, was_good: bool, steady: u32, cuts: u8, gone48: u32, gonep: u32, armed: bool, dips: u8, dip_t: u32, slip: bool, went: bool, flicks: u8, kept: bool, hold: bool, n12: u8, t12: u32, ok12: u32, falls: u8, p48: bool, gap12: bool, soft: bool, long: [u32; TEN], capped: bool, fed: bool, pub by: Held, came: bool, keep: bool, flash48: bool, proof: u32, q1: bool, ten: bool, pause: u32 }

const MARK: u32 = 0x4E40_0000;
impl Chip {
    pub fn new() -> Self { Chip { off: false, why: Why::None, ran: false, was_good: false, steady: 0, cuts: 0, gone48: 0, gonep: 0, armed: false, dips: 0, dip_t: 0, slip: false, went: false, flicks: 0, kept: false, hold: false, n12: 0, t12: 0, ok12: 0, falls: 0, p48: false, gap12: true, soft: false, long: [HOUR; TEN], capped: false, fed: false, by: Held::Rail, came: false, keep: false, flash48: false, proof: 0, q1: false, ten: false, pause: 0 } }

    /// Two opposite copies for the memory that has to survive.
    pub fn save(&self) -> [u32; 2] {
        let w = MARK | self.off as u32 | (self.ran as u32) << 1 | (self.armed as u32) << 2 | (self.cuts as u32) << 3 | (self.why as u32) << 5 | (self.dips as u32) << 9 | (self.hold as u32) << 11 | (self.capped as u32) << 12 | (self.long.iter().filter(|&&a| a < HOUR).count() as u32) << 13 | (self.by as u32) << 17 | (self.keep as u32) << 19 | (self.q1 as u32) << 20 | (self.ten as u32) << 21; [w, !w] }

    /// After any reset. `lost_power`: the reset cause is the chip's own supply (POR or BOR), so both supplies were gone until C890 was empty.
    /// Good memory is used. Bad memory after a power loss is a fresh start. Bad memory after anything else means latched off.
    pub fn boot(m: [u32; 2], lost_power: bool) -> Self {
        let mut c = Self::new(); let w = m[0];
        if w == !m[1] && w & 0xFFC0_0000 == MARK && w >> 3 & 3 < 3 && w >> 5 & 15 < 13 && w >> 13 & 15 <= TEN as u32 {
            c.off = w & 1 != 0; c.ran = w & 2 != 0; c.armed = w & 4 != 0; c.cuts = (w >> 3 & 3) as u8; c.why = WHY[(w >> 5 & 15) as usize]; c.dips = (w >> 9 & 3) as u8; c.hold = w >> 11 & 1 != 0; c.capped = w >> 12 & 1 != 0; c.keep = w >> 19 & 1 != 0; c.q1 = w >> 20 & 1 != 0; c.ten = w >> 21 & 1 != 0; c.by = [Held::Rail, Held::Trip, Held::Q15, Held::Q3][(w >> 17 & 3) as usize]; for k in 0..(w >> 13 & 15) as usize { c.long[k] = 0 } // the count survives, its times don't: all count as just now
            // reset while the head was running: the power went with it, so it counts as a hardware cut
            if !c.off && c.ran && !lost_power { c.stop(Why::Cut) }
        } else if !lost_power { c.off = true; c.why = Why::Memory }
        c }

    /// An over-voltage is also written to flash (coordinator, 2026-12-22), once, while 48 V is still there. Then a first start after the memory is gone refuses too.
    /// Only the pack's button gets past it, see Button. The caller erases it after 60 s with 48 V, the module running and no over-voltage.
    pub fn store(&self) -> bool { self.off && self.why == Why::Over && !self.kept }
    /// Call right after `boot` with what the flash says.
    pub fn stored(&mut self, over: bool) { if over && !self.off { self.off = true; self.why = Why::Over; self.kept = true } }

    /// 12 V came up and then stayed away with 48 V there and a pack in: Q1 may be shorted (coordinator, 2026-12-22: it has to be noticed and block charging and the next start). U42's latch can't be relied on for that: if U32's own timer is quicker, it never sets, and then VSYS_OR needn't get over OVER_MV either.
    /// So the hold after "48 V is there, but no 12 V" lasts: only the pack's button ends it, no time without 48 V. The head runs on from its pack. Charging needs V12, so it is blocked as well. A broken converter or a contact break too short for the 48 V reading looks the same and ends here too.
    /// 12 V that never came (CHUK_EN open) isn't this: that hold still ends after LONG.
    /// True: write it to flash, then call `stored48(true)`, also after `boot` when the flash says so. When `clear48` is true: erase it, then `stored48(false)`.
    /// After the button the mark stays in flash until V12 has run for GOOD12. Until then it is a trial: the first failure, or a second return of 48 V, holds again, so one press gives one closing, with a pack or without (hart, 2026-12-22).
    pub fn store48(&self) -> bool { self.keep && !self.flash48 }
    pub fn stored48(&mut self, yes: bool) { self.flash48 = yes; if yes { self.keep = true; self.hold = true; self.by = Held::Rail } }
    pub fn clear48(&self) -> bool { self.trial() && self.proof >= GOOD12 }
    fn trial(&self) -> bool { self.flash48 && !self.keep }

    /// Q1 was found shorted by Q1Probe (coordinator, 2026-12-22). Q44 stays open for good. With a pack the head runs on from it, says "Q1 is shorted, service needed" and can't charge. Without one it's off and D70 blinks, see lamp.
    /// Call with true when Q1Probe says Shorted, even if the write to flash fails, and after `boot` with Log::q1. False only after `boot`: nothing in the running program clears it, no button, no time, no plug.
    pub fn stored_q1(&mut self, yes: bool) { self.q1 = yes }
    pub fn q1(&self) -> bool { self.q1 }
    /// Q1Probe says NoRail: VWIDE or V12 doesn't come. As after DIP_START, only sooner: with a pack 48 V is held off, without one the head is off and Starts counts it.
    pub fn no_rail(&mut self, pack: bool) { let pack = PACK && pack; let trial = self.trial(); if pack || trial { if !self.hold { self.by = Held::Rail } self.hold = true; self.keep |= self.came || trial } if !pack && !self.off { self.stop(Why::NoRail) } }

    /// After each failed start and after `boot`, with pause_ms(Log::count). Only starts without a pack wait for it.
    pub fn pause(&mut self, ms: u32) { self.pause = ms }

    /// D70, the light for a head that can't speak: off, but 48 V is there. So many flashes, then a break. 0: dark.
    /// 1 waiting (pause after a failed start, or robot battery too low), 2 ten failed starts, 3 over-voltage, 4 Q1 shorted, 5 off for another reason. The caller: one flash is 0.2 s on, 0.3 s off, the break 1.5 s, on TEST_HOT1 and only while RUN is low, see Lamp.
    pub fn lamp(&self, i: &In, run: bool) -> u8 { if run || !i.v48 { 0 } else if self.q1 { 4 } else if self.ten && self.why != Why::Over { 2 } else if self.off { match self.why { Why::Over => 3, Why::Request => 0, _ => 5 } } else { 1 } }

    /// STARTS failed starts without a pack, see Starts and Log. Call with true when the last one is written. **After every `boot` call it with what the flash says, false too** (audit): otherwise a head stays locked after its service if the memory was kept. Q44 stays open until service has looked at the board (coordinator, 2026-12-22), as after a shorted Q1. With a pack the head runs on from it and can't charge.
    /// Its own text: "12 V failed again and again, service needed".
    pub fn ten_failed(&mut self, yes: bool) { self.ten = yes }

    /// Keep only the 48 V switch Q44 open, the head runs on from the pack. Reason to show: "48 V is there, but no 12 V. Running on the battery" (audit).
    /// With a pack the module's supply never goes, so the rules above don't see a contact that flickers onto a broken converter.
    /// Ends when 48 V was away for LONG or the pack's button was pressed, after a rail that had been up only by the button, see store48. If the pack goes while it's on: NoRail after DIP_START.
    pub fn hold48(&self) -> bool { self.hold || self.soft || self.capped || self.q1 || self.ten }
    /// Only the lasting one: message and memory.
    pub fn held(&self) -> bool { self.hold || self.capped || self.q1 || self.ten }
    /// Its own text: "48 V or 12 V came and went ten times in an hour. Running on the battery. Check the neck contacts, then press the pack's button".
    pub fn capped(&self) -> bool { self.capped }

    /// The trip test failed: same as above, with its own text, "over-voltage protection failed its test".
    /// `back`: TripTest::back, it failed because V12 didn't return when Q44 closed again. That may be Q1 as well, so it lasts like store48 (audit).
    pub fn trip_fault(&mut self, back: bool) { self.hold = true; if back { self.by = Held::Rail; self.keep = true } else { self.by = Held::Trip } }

    /// Q15 didn't open in the test on a return of 48 V: 48 V stays off, the head runs on its pack and says so. Tested again on the next return after LONG.
    pub fn q15_fault(&mut self) { self.hold = true; self.by = Held::Q15 }

    /// V12 didn't fall after 48 V had gone: Q3 is shorted and the pack feeds V12, so Q15 can't be tested. Same as above.
    pub fn q3_fault(&mut self) { self.hold = true; self.by = Held::Q3 }

    /// A switch that didn't open in the start test. Off until a supply returns, then it tests again.
    pub fn switch_fault(&mut self) { self.stop(Why::Switch) }

    fn stop(&mut self, w: Why) {
        if matches!(w, Why::Heat | Why::Fan | Why::Cut | Why::Switch | Why::Sensor | Why::Diode) { self.cuts = (self.cuts + 1).min(2) }
        if w == Why::Request && self.cuts < 2 { self.cuts = 0 }
        self.off = true; self.why = w; self.armed = false; self.dip_t = 0; self.slip = false; self.went = false; self.flicks = 0; }

    /// Priority of causes: heat, sensor, empty, fan, stuck FET, request.
    pub fn cause(i: &In) -> Why {
        if i.hot { Why::Heat } else if i.sensor { Why::Sensor } else if i.low { Why::Empty } else if i.fan_dead { Why::Fan } else if i.diode { Why::Diode } else if i.good && !i.sdreq_n { Why::Request } else { Why::None } }

    /// Returns (RUN, REPORT). There is no input from the main computer that clears anything.
    pub fn step(&mut self, i: In) -> (bool, bool) {
        let i = if PACK { i } else { In { pack: false, press: false, low: false, ..i } };
        let back48 = i.v48 && self.gone48 >= ABSENT; let long = i.v48 && self.gone48 >= LONG; let backp = i.pack && self.gonep >= ABSENT;
        let ret48 = i.v48 && self.gone48 > 0;
        self.gone48 = if i.v48 { 0 } else if i.low48 { self.gone48 } else { (self.gone48 + STEP).min(LONG) }; self.gonep = if i.pack { 0 } else { (self.gonep + STEP).min(ABSENT) };
        let lost = self.was_good && !i.good; self.was_good = i.good;
        // any of three readings, so one stuck low can't make the chip ignore heat and fan stops
        self.steady = if i.v48 || i.low48 || i.pack || i.vsys { (self.steady + STEP).min(SETTLE) } else { 0 };
        if i.press { self.cuts = 0; self.pause = 0 } self.pause = self.pause.saturating_sub(STEP);
        // over-voltage on V12: no returning supply clears it, only both supplies gone until the memory is lost
        if i.over { self.stop(Why::Over) }
        // NoRail too: with a pack too low for output the head is off here, and only its message can end it (hart)
        if i.press && self.off && (self.kept || self.why == Why::NoRail) { self.kept = false; self.why = Why::Memory }
        if self.off && matches!(self.why, Why::Over | Why::NoRail) { return (false, self.cuts >= 2) }
        for a in self.long.iter_mut() { *a = (*a + STEP).min(HOUR) }
        if i.press { self.capped = false; self.long = [HOUR; TEN] } else if long && i.pack { self.long.rotate_right(1); self.long[0] = 0 } // newest first. Converter failures count here too, see below
        if !i.v48 && i.pack && self.long[TEN - 1] < HOUR { self.capped = true } // set while 48 V is away, so there is no eleventh closing
        // `came` and `n12` outlast LONG: a short that takes 48 V away with it, for 10 s each time, was never remembered (audit). 0.3 s of good V12 clears n12. The closing that a press itself allows counts at once
        if i.press { self.keep = false; self.came = false; self.proof = 0; self.n12 = (i.v48 && self.p48) as u8 } else if long && !self.came { self.n12 = 0 }
        if long || i.press { self.dips = 0; self.hold = self.keep; self.t12 = 0; self.falls = 0 }
        self.proof = if i.v48 && i.v12 && self.ran && !self.off && !i.testing && !self.hold48() { (self.proof + STEP).min(GOOD12) } else { 0 };
        // each return of 48 V closes Q44 once. The count only goes back after V12 was there for SETTLE
        if i.testing { self.ok12 = 0; self.t12 = 0 } else if self.ran && !self.off && i.pack {
            if i.v48 && !self.p48 { if self.gap12 { self.n12 = (self.n12 + 1).min(FLICKS) } self.gap12 = false } // V12 never gone since the last return: Q44 stayed on, only the reading dipped
            self.came |= (i.v12 || i.rose) && !self.hold48(); // not V12 that Q3 feeds from the pack while Q44 is held open
            self.gap12 |= !i.v12;
            // V12 gone while 48 V isn't surely there: Q44 stays open until the reading says "there", so every closing is counted (audit).
            // Also with V12 still up once 48 V is surely gone: U32 has opened then, and after a gap under 0.1 s it would close again without Q15's test
            if i.v48 { self.soft &= i.untested } else if !i.v12 || !i.low48 || i.drop48 { self.soft = true }
            // a converter that starts and fails again (audit, falls.patch): V12 goes after SETTLE while 48 V stays. Shorter ones are in n12 already, and V12 may still be draining when a loose contact returns
            if self.ok12 >= SETTLE && self.p48 && i.v48 && !i.v12 { self.falls = (self.falls + 1).min(FLICKS);
                // one that runs over GOOD12 each time clears `falls`: ten in an hour, together with the gaps over LONG, and 48 V stays off at once (coordinator)
                self.long.rotate_right(1); self.long[0] = 0; if self.long[TEN - 1] < HOUR { self.capped = true } }
            self.ok12 = if i.v48 && i.v12 { (self.ok12 + STEP).min(GOOD12) } else { 0 }; self.t12 = if i.v48 && !i.v12 { self.t12 + if i.untested { 0 } else { STEP } } else if !i.v48 || self.ok12 >= SETTLE { 0 } else { self.t12 }; // a converter that keeps restarting for less than SETTLE adds up (audit, t12.patch)
            if self.ok12 >= SETTLE && !self.trial() { self.n12 = 0 } if self.ok12 >= GOOD12 { self.falls = 0 }
            let trial = self.trial(); // also if V12 never came: a rail shorted outright, for example a clamp dead with Q1, never gets over 3 V (audit)
            if self.falls >= FLICKS || self.n12 >= FLICKS || self.t12 >= DIP_START || (trial && (self.falls > 0 || self.n12 > 1 || self.t12 >= TRIAL)) { if !self.hold { self.by = Held::Rail; self.keep |= self.came || trial } self.hold = true }
        }
        if !i.v12 || !i.pack { self.fed = false } else if !i.v48 && !i.low48 && self.gone48 >= FED { self.fed = true }
        if self.fed && self.ran && !self.off { self.q3_fault() }
        if !i.pack || self.off { self.soft = false }
        self.p48 = i.v48;
        // a heat, fan or sensor cut that only looked like a lost contact gets no retry
        if self.off && self.why == Why::Dip && (i.hot || i.sensor || i.fan_dead) { self.stop(Why::Cut) }
        // the rail went within WENT of a Cut although 48 V stayed: broken converter, short or an over-voltage nobody read. No short return starts it. A heat or fan cut leaves the rail up for 0.3 s
        if self.off && self.why == Why::Cut && self.dip_t < WENT { self.dip_t += STEP; if i.v48 && !i.pack && !i.vsys { self.dips = DIPS } }
        if self.off {
            if self.why == Why::Dip { self.went |= !i.vsys && self.dip_t < WENT } // may fall a little later than the module's supply. After 0.3 s it falls in any case, RUN is low
            if self.why == Why::Dip && i.v48 && self.dips < DIPS { self.dip_t += STEP; if self.dip_t >= DIP_WAIT { if self.went { self.dips += 1; self.armed = true } else { self.stop(Why::Cut) } } }
            if back48 && !long && !backp { if self.dips < DIPS { self.dips += 1; self.armed = true } } else if long || backp || i.press { self.armed = true } // remembered until it is cool and charged enough
            if self.armed && !i.hot && !i.sensor && !i.low { self.off = false; self.armed = false; self.ran = false; self.why = Why::None }
        } else if self.ran {
            let mut c = if self.steady < SETTLE && (i.hot || i.fan_dead || i.sensor) { Why::None } else { Self::cause(&i) }; // no supply also reads as hot
            let dead = (i.v48 || i.low48) && !i.pack && !i.vsys && !i.good; // 48 V at the plug, nothing behind the switch. Also in the band: a damaged converter would draw on without end
            self.dip_t = if dead { self.dip_t + if i.untested { 0 } else { STEP } } else { 0 }; // Q44 is held open while Q1Probe asks
            // the contact broke: seen as a drop, or 48 V is still away
            self.slip = !i.good && (self.slip || (lost && !i.pack && (i.sag || !i.v48)));
            if c == Why::None && lost && (i.v48 || i.low48) && !i.pack && i.sag { c = Why::Dip }
            if c == Why::None && self.dip_t >= DIP_START { c = if self.slip { Why::Dip } else { Why::NoRail } }
            if i.good || i.pack { self.flicks = 0 } else if ret48 { self.flicks += 1; if c == Why::None && (self.flicks >= FLICKS || self.trial()) { c = Why::NoRail } }
            if c == Why::None && (self.q1 || self.ten) && !i.pack && !i.vsys && !i.good { c = Why::Cut } // Q44 stays open: nothing will come, so RUN goes off and D70 can blink
            if c == Why::None && lost && self.steady >= SETTLE { c = Why::Cut } // a separate cut or a supply fault acted
            if self.trial() && !i.pack && matches!(c, Why::Cut | Why::Dip | Why::NoRail) { c = Why::NoRail; self.keep = true; self.hold = true; self.by = Held::Rail }
            if c != Why::None { self.stop(c); self.went = !i.vsys }
            if self.off && self.why == Why::Cut && i.v48 && !i.pack && !i.vsys { self.dips = DIPS }
        }
        // no pack: starts only from START48 up. An almost empty robot waits, nothing is counted (coordinator, audit). Once running it may go lower
        let wait = !self.ran && !i.pack && (!i.v48 || i.weak48 || self.pause > 0 || self.q1 || self.ten);
        let run = !self.off && !wait && !i.hot && !i.sensor && !i.low; // before the first start hot or low only waits
        self.ran |= run; (run, self.cuts >= 2)
    }
}

/// Pack voltage at the contact: gone under PACK_GONE_MV, there from PACK_MV, in between as before. hart's output stops at 7.9 V, our load lets go at about 7.1 V.
/// While the charger may be on it holds VBAT up without a pack. Then "there" comes only from the pack's message: fresh, and its output on (audit, hart). `charger`: Charge::may_feed. `fresh`: Charge::output_on.
pub const PACK_MV: u32 = 7_000;
pub const PACK_GONE_MV: u32 = 6_000;
pub fn pack_there(was: bool, mv: u32, charger: bool, fresh: bool) -> bool { PACK && (mv >= PACK_MV || (was && mv >= PACK_GONE_MV)) && (!charger || fresh) }

/// The pack's button, by its message (agreed with hart and the audit on paper, 2026-12-22, hart's program doesn't exist yet). The pack also comes back by itself: after a restart by its watchdog, or woken by voltage. And a very low pack has no output to come back with.
/// `n` goes up with every real press and is stored in the pack before its output comes on. `button`: this start came from it, 0 again after 60 s and after any other restart. `low`: too low for output.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Msg { pub n: u8, pub button: bool, pub low: bool }
pub const PRESS_BACK: u32 = 10_000; // the output came back this long ago at most
pub const SILENT: u32 = 3_000; // no frame this long: text "No message from the pack"
pub struct Button { last: Option<u8>, two: Option<Msg>, gone: u32, back: u32, quiet: u32 }
impl Button {
    /// `stored`: the last number used, from flash. `lost_power`: this chip had no supply, so the pack was off for longer than ABSENT. Then the press that woke us counts, if a number is stored.
    pub fn new(stored: Option<u8>, lost_power: bool) -> Self { Button { last: stored, two: None, gone: if lost_power { ABSENT } else { 0 }, back: 0, quiet: 0 } }
    /// Call when anything starts to wait for a person (hold with `keep`, `capped`, over-voltage, ten failed starts), before that is written to flash: a press from before it doesn't count (audit).
    pub fn waits(&mut self) { if let Some(m) = self.two { self.last = Some(m.n) } }
    /// Nothing can be cleared by the button then. Service clears it over the programming pads. There is no way from the computer.
    pub fn silent(&self) -> bool { self.quiet >= SILENT }
    /// Write it to flash whenever it changes, before acting on the press. Otherwise the same press counts again after a reset.
    pub fn number(&self) -> Option<u8> { self.last }
    /// Every STEP. `m`: a new frame since the last call. `pack`: pack_there. True for one step.
    /// A pack with output: two equal frames with a new number, and its voltage was gone for ABSENT and came back. Too low for output: the frames alone, but only with no voltage at the contact. A first number ever seen is only noted.
    pub fn step(&mut self, m: Option<Msg>, pack: bool) -> bool {
        self.back = if pack && self.gone >= ABSENT { PRESS_BACK } else if pack { self.back.saturating_sub(STEP) } else { 0 }; self.gone = if pack { 0 } else { (self.gone + STEP).min(ABSENT) };
        self.quiet = if m.is_some() { 0 } else { (self.quiet + STEP).min(SILENT) };
        let Some(m) = m else { return false }; let same = self.two == Some(m); self.two = Some(m); if !same { return false }
        let Some(last) = self.last else { self.last = Some(m.n); return false };
        let yes = m.button && m.n != last && if m.low { !pack } else { self.back > 0 };
        if yes { self.last = Some(m.n); self.back = 0 } yes }
}

/// Makes D70's flashes from Chip::lamp. TEST_HOT1 also pulls the temperature cut to "hot", so U36 would read its own flash (audit): while `quiet`, keep the last answer of Heat::step and don't call it.
#[derive(Default)]
pub struct Lamp { t: u32, n: u8 }
impl Lamp {
    /// Every STEP. Returns TEST_HOT1.
    pub fn step(&mut self, n: u8) -> bool { if n != self.n || self.t >= n as u32 * 500 + 1_200 { *self = Lamp { t: 0, n } } else { self.t += STEP } self.on() }
    fn on(&self) -> bool { self.t < self.n as u32 * 500 && self.t % 500 < 200 }
    pub fn quiet(&self) -> bool { self.n > 0 && self.t < self.n as u32 * 500 + 300 }
}

/// Two sensors, in 0.1 C. TH1 is also the comparator's (cut at 58.7 to 61.5 C), TH2 is this chip's own. None = open, shorted or no supply.
/// The limits and the difference are starting points until the bench has compared both places.
pub const T1_MAX: i16 = 650; // at least 1.9 C over the comparator at every tolerance: it should have cut by now
pub const T2_MAX: i16 = 660;
pub const T1_AFTER_CUT: i16 = 570; // supply gone and this warm = the comparator cut
pub const T1_OK: i16 = 470; // under the comparator's lowest release
pub const T2_OK: i16 = 550;
pub const APART: i16 = 150;
pub struct Heat { hot: bool, apart: u32, late: u32 }
impl Heat {
    pub fn new() -> Self { Heat { hot: true, apart: 0, late: 0 } }
    /// `powered`: the module's supply is good. Returns (hot, sensor fault).
    pub fn step(&mut self, t1: Option<i16>, t2: Option<i16>, powered: bool) -> (bool, bool) {
        let (Some(a), Some(b)) = (t1, t2) else { *self = Self::new(); return (true, false) };
        if b >= T2_MAX || (!powered && a >= T1_AFTER_CUT) { self.hot = true } else if a < T1_OK && b < T2_OK { self.hot = false }
        self.apart = if (a - b).abs() > APART { (self.apart + STEP).min(30_000) } else { 0 };
        self.late = if powered && a >= T1_MAX { (self.late + STEP).min(1000) } else { 0 };
        // before a start any large difference counts at once, while running only after 30 s
        (self.hot, self.late >= 1000 || self.apart >= 30_000 || (!powered && self.apart > 0))
    }
}

/// VSYS_OR counts as there from 9.0 V. U23 lets the module go at about 7 V, so a lost supply always reads as gone by then or soon after.
pub const VSYS_MV: u32 = 9_000;
/// 48 V counts as there from 32.0 V: U32 switches on at 28.2 to 31.0 V and the reading is 3 % off at worst (reference 1.5 %, 0.1 % divider, offset, leakage), so from here Q44 has to be on. At worst that takes 33.0 V at the plug.
/// It counts as gone under 26.5 V: U32 switches off at 27.4 to 28.9 V. In between nobody can tell: a dip while the robot catches a stumble, or an aged pack (nerv). Then no fault is counted and it isn't a person either.
pub const V48_MV: u32 = 32_000;
pub const V48_GONE_MV: u32 = 26_500;
/// Without a pack the head starts only from here up (3.33 V per cell of the robot's pack). U32 is then surely on (31.0 V), and the 2.8 A a damaged converter can draw don't pull the neck under STEADY_MV. So every failed start can be counted.
/// Text while waiting: "robot battery too low to start the head without its own pack".
pub const START48_MV: u32 = 40_000;
/// Lowest sample of the step. Returns (v48, low48).
pub fn v48_level(mv: u32) -> (bool, bool) { (mv >= V48_MV, mv >= V48_GONE_MV && mv < V48_MV) }

/// V12 counts as there from 9.0 V: it stands at 12.3 V, and the converter lets go at once when it can't hold it.
pub const V12_MV: u32 = 9_000;

/// The 48 V reading dropped by SAG_MV against its own slow average. Once per ms, with the lowest of the fast samples taken since. Kept for SAG_HOLD.
/// C917 is 1.5 nF now (48 us, was 0.33 ms), so U32 can't open unseen; sample 48 V at least every 20 us.
/// Before each of those samples convert the chip's own VDD/3 channel (about 1.1 V, 3 us sample time). The sampler, up to 7 pF (TI), carries the last channel's voltage into C917: up to 2.3 % too high after a 2.5 V channel at 28.9 V, 1.4 % too low after 0 V. After VDD/3 it's 0.1 to 0.3 % too high. Only then the 3 % hold. With 10 nF drops shorter than about 0.25 ms at 41 W ended as Cut, off until a supply returns. Bench row 66 decides on the values.
pub const SAG_MV: u32 = 3_000;
pub const SAG_HOLD: u32 = 500;
#[derive(Default)]
pub struct Sag { avg: u32, t: u32 }
impl Sag { pub fn ms(&mut self, low_mv: u32) -> bool {
    if low_mv + SAG_MV < self.avg / 256 { self.t = SAG_HOLD } else { self.t = self.t.saturating_sub(1) }
    self.avg = self.avg - self.avg / 256 + low_mv; self.t > 0 } }

/// SYS_PU counts as "has voltage" over a quarter of VSYS_OR. Under that it's leakage: SYS_EN then stays under 0.6 V.
/// Read at the end of a step, never in the first 0.1 ms after a change.
pub fn has_voltage(sys_pu_mv: u32, vsys_mv: u32) -> bool { sys_pu_mv * 4 > vsys_mv }

/// Only with a pack: without one a missing neck supply would read as empty.
/// Empty pack: VSYS_OR under 7.3 V, or the module's supply just gone with VSYS_OR under 10.7 V and no 48 V (U23 let go).
/// The second case stops a weak pack after one try, and doesn't count as a hardware cut.
pub fn is_low(vsys_mv: u32, v48: bool, pack: bool, just_lost: bool) -> bool { PACK && pack && !v48 && (vsys_mv < 7_300 || (just_lost && vsys_mv < 10_700)) }

/// Over-voltage: VSYS_OR over 14.0 V (nothing gets there in normal use: V12 12.3 V, pack 12.6 V). U32 may switch on and off meanwhile, so V12 can dip between readings.
/// Called once per ms. Three readings within about 0.4 s count. One alone doesn't: hart's pack can overshoot for an instant when it is plugged in.
pub const OVER_MV: u32 = 14_000;
#[derive(Default)]
pub struct Over { s: u32 }
impl Over { pub fn ms(&mut self, vsys_mv: u32) -> bool { self.s = if vsys_mv > OVER_MV { (self.s + 200).min(600) } else { self.s.saturating_sub(1) }; self.s >= 400 + 1 } }

/// Start test of the pack's ideal diode Q15 and the 48 V switch Q44. TEST_HOT2 also switches U15 off (Q62) and loads VSYS_OR with 4.4k (R995, R998).
/// `held`: VSYS_OR at the end of Start::Pack, with U15 off. `free`: at the end of Start::Quiet, U15 on again. Same divider for both, so its error cancels.
/// A good Q15 leaves only its body diode, 0.35 to 0.7 V. No difference = Q15 shorted.
pub const Q15_MIN_MV: u32 = 200;
pub fn q15_opens(held: u32, free: u32) -> bool { free >= held + Q15_MIN_MV }
/// Freeing U15 changed nothing: Q15 is shorted, or it never turns on (C790 shorted, U15 dead) and its body diode carries everything. `pack_mv` after this board's calibration, see DIODE_MV.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Q15 { Good, Shorted, Dead }
pub fn q15(held: u32, free: u32, pack_mv: u32) -> Q15 { if q15_opens(held, free) { Q15::Good } else if pack_mv >= held + Q15_MIN_MV { Q15::Dead } else { Q15::Shorted } }

/// Test of Q15 on every return of 48 V while the head runs from the pack, before Q44 closes. hart's exception for his 15 V limit rests on it (rose#36): if this goes, the exception goes.
/// The charger could hold the contact up, so it has to be off: pin 10 says so (`quiet`), or V12 has been under Q15_V12_MV for Q15_DRY. It only steps down, so it can't reach a pack of 7 V or more then, and C986 is empty through R1111. Otherwise a hot D66 or a shorted Q72 would end in "Q15 doesn't open" (audit).
/// The short hold (`soft`) keeps Q44 open meanwhile. It has to be set within a few ms of V12 going: the program runs that rule every ms, U32 needs 29 ms or more to close by itself.
/// Q3 shorted: V12 stays up on the pack and the pulse would never be allowed. After Q15_WAIT that ends in Fed, 48 V stays off (audit).
/// OV_TEST high turns U15 off for Q15_PULSE. Good: VSYS_OR drops by the body diode, 0.35 to 0.75 V. Shorted: nothing. Compared with the reading before, so the dividers' error cancels. Finds a short under about 0.1 ohm at 2 A; the start test finds up to 30 ohm.
pub const Q15_V12_MV: u32 = 6_000; // above 7.9 V the pulse could set the over-voltage latch
pub const Q15_DRY: u32 = 100; // ms
pub const Q15_PULSE: u32 = 8; // ms. The reading's filter has 1.7 ms
pub const Q15_TRIES: u8 = 3;
pub const Q15_WAIT: u32 = 600; // ms. V12 falls from 12.3 V to 6 V in 0.19 s through R994 alone
/// 48 V has to be tested in again: the head runs from its pack and Q44 has surely opened, or V12 is gone.
/// `drop48`: lowest sample under STEADY_MV. U32 opens at 27.4 to 28.9 V, so a dip to 28 V can open Q44 too, and it closes by itself 29 ms later (audit).
pub fn q15_need(pack: bool, drop48: bool, v12: bool) -> bool { PACK && pack && (!v12 || drop48) }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Live { Idle, Wait, Pulse, Rest, Good, Bad, Fed }
pub struct Q15Live { pub at: Live, t: u32, n: u8, on: u32, dry: u32 }
impl Q15Live {
    pub fn new() -> Self { Q15Live { at: Live::Idle, t: 0, n: 0, on: 0, dry: 0 } }
    /// Keep Q44 open.
    pub fn busy(&self) -> bool { matches!(self.at, Live::Wait | Live::Pulse | Live::Rest | Live::Bad | Live::Fed) }
    /// Every ms. `need`: q15_need. Bad: call Chip::q15_fault, Fed: Chip::q3_fault. `v48`: 48 V is surely there. Returns OV_TEST.
    /// `quiet`: Charge::proven_off. The charger could hold VBAT up and hide a short (audit).
    pub fn ms(&mut self, need: bool, v48: bool, quiet: bool, v12_mv: u32, pack_mv: u32, vsys_mv: u32) -> bool {
        let gap = |a: u32, b: u32| a.saturating_sub(b); self.t += 1; let was = self.at; self.dry = if v12_mv < Q15_V12_MV { (self.dry + 1).min(Q15_DRY) } else { 0 }; let quiet = quiet || self.dry >= Q15_DRY;
        self.at = match was {
            _ if !v48 => { self.n = 0; if need || self.busy() { Live::Wait } else { Live::Idle } } // on its way up through the band it still has to be tested
            Live::Wait if v12_mv < Q15_V12_MV && quiet && self.t >= 10 => { self.on = gap(pack_mv, vsys_mv); Live::Pulse }
            Live::Wait if self.t >= Q15_WAIT => if v12_mv < Q15_V12_MV { Live::Bad } else { Live::Fed },
            Live::Pulse if self.t >= Q15_PULSE => if gap(pack_mv, vsys_mv) >= self.on + Q15_MIN_MV { Live::Good } else { self.n += 1; if self.n >= Q15_TRIES { Live::Bad } else { Live::Rest } },
            Live::Rest if self.t >= 20 => Live::Wait,
            x => x };
        if self.at != was || !v48 { self.t = 0 }
        self.at == Live::Pulse }
}

/// Is Q1 shorted (or U3 from its supply to the coil)? Asked before every closing of Q44, with a pack or without (coordinator, 2026-12-22).
/// Q44 is closed for PULSE and opened again. Its gate rises slowly (C905), so U32 still blocks the converter: it needs less than 2.5 V across Q44. With Q1 good V12 stays where it is.
/// If it rises by RISE_MV all the same, that came through Q1. A loose contact can't do that. Opened at once then, so V12 stays far under the over-voltage trip. Corners in tools/q1_probe_model.rs.
/// Three closings with a rise: Shorted. After one with a rise it takes three clean ones to pass.
/// **A clean one counts only if VWIDE is still up at the end of the watch** (audit, coordinator): that proves Q44 closed, and that nothing pulls VWIDE to ground, as Q1 and Q2 shorted together do. If it isn't: CHUK_EN open, RUN_OK empty, or a short to ground. Again after Q1_REST, FLATS times, then NoRail: a failed start that could be a loose contact.
/// **Then in steps up to the full voltage of the neck** (audit, coordinator, 2026-12-22), for a short that only conducts at a higher voltage: Q44 closes until VWIDE reads AIM_MV more than last time, opens, and VWIDE has to hold. At the top it stays closed EXTRA ms longer each time, up to LAST: the readings can't show the last volt. **Q76 holds the converter off meanwhile,** U32's own block ends at 2.5 V across Q44.
/// **It never waits for a voltage longer than the gate needs for it** (time of the step before, in proportion, plus LATE): a short that holds VWIDE just under the target would draw 130 W all that time. Not there in time: opened and looked at like the others.
/// Holds: DROP_MV lost at most 3 ms after opening (a short pulls it down to where it stops conducting), and 7 % at most after the watch. V12 rising opens at once and counts as above. So Q76 open looks like Q1 shorted: the converter starts during a step. Q76 shorted: 12 V never comes. Both only mean "doesn't start".
/// **A neck voltage that moves says nothing** (audit, 2026-12-22): legs make it sag by volts, and VWIDE drains back through Q44's body diode. Moved by more than MOVED_MV during a step: open, same step again. REDO of them, or 5 s: Unsteady, open for 20 s and more, own text "supply not steady", not counted. UNSTEADY rounds without an answer do count: a short could move the neck itself.
/// `stuck`: VWIDE doesn't sink although Q44 is open: Q44 shorted.
/// `blind`: VWIDE reads well over 48 V, which can't be (R1145 open, audit). No proof then: NoRail, with its own text "48 V reading behind the switch is broken".
/// Then Q76 lets go and Q44 closes for good. If V12 isn't there FULL after Q44 is surely on (`rise`, measured in the last step), it opens again: a failed start.
pub const PULSE: u32 = 8;
pub const RISE_MV: u32 = 300;
pub const Q1_EMPTY_MV: u32 = 1_000; // V12 before each closing
pub const Q1_WATCH: u32 = 40; // ms after each closing. A short of some 10 ohm shows only then
pub const Q1_WAIT: u32 = 2_500; // V12 empties through R994 alone, 1 s at most. Longer: something feeds it
pub const Q1_BAD: u8 = 3;
pub const Q1_MOST: u8 = 9; // closings in one round, then Shorted: it comes and goes
pub const WIDE_MV: u32 = 1_500; // VWIDE after the watch, at least. The slowest gate brings it to 3 V
pub const FIRST_MV: u32 = 20_000; // first of the higher questions
pub const AIM_MV: u32 = 5_000; // and from one to the next
pub const FIRST_MS: u32 = 35; // the slowest gate is at FIRST_MV after 30. Later ones: from the time of the one before
pub const LATE: u32 = 3; // ms
pub const EXTRA: u32 = 4; // ms
pub const LAST: u32 = 12; // ms. The slowest slope is 0.87 V/ms
pub const DROP_MV: u32 = 500; // a good board loses 0.2 V in 3 ms
pub const WIDE_LOW_MV: u32 = 10_000; // VWIDE before the first closing. It sinks through the dividers in up to 3.5 s
pub const STUCK: u32 = 6_000;
pub const BLIND_MV: u32 = 5_000;
pub const Q1_REST: u32 = 1_000; // the plug may still be on its way in, and everything cools down
pub const FLATS: u8 = 4;
pub const FULL_MV: u32 = 1_200; // the highest step: VWIDE reads this close to 48 V. Both dividers 0.1 %, same chip and reference: 0.5 % apart
pub const FULL: u32 = 12; // ms. The converter's own start takes 5
pub const GONE12: u32 = 10; // ms
pub const MOVED_MV: u32 = 300;
pub const REDO: u8 = 8; // steps repeated in one round. Each one heats a real short
pub const REDO_MS: u32 = 5_000;
pub const UNSTEADY: u8 = 10; // rounds, about ten in the first hour
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Q1At { Due, Empty, Pulse, Watch, High, Hold, /** the neck voltage moved: open, then the same step again */ Again, /** it keeps moving: open for longer, see UNSTEADY */ Unsteady, Rest, Good, Shorted, Fed, NoRail }
pub struct Q1Probe { pub at: Q1At, t: u32, base: u32, hit: bool, bad: u8, good: u8, flat: u8, up: bool, low: u32, aim: u32, peak: u32, extra: u32, rise: u32, first: u32, first_mv: u32, due: u32, short: bool, lo: u32, hi: u32, full: bool, redo: u8, redo_t: u32, rounds: u8, pause: u32, pub unsteady: bool, /** questions cut off at the higher steps, by the contact or the supply. To report */ pub breaks: u8, pub blind: bool, pub stuck: bool }
impl Q1Probe {
    pub fn new() -> Self { Q1Probe { at: Q1At::Due, t: 0, base: 0, hit: false, bad: 0, good: 0, flat: 0, up: false, low: 0, aim: 0, peak: 0, extra: 0, rise: 0, first: 0, first_mv: 1, due: 0, short: false, lo: 0, hi: 0, full: false, redo: 0, redo_t: 0, rounds: 0, pause: 0, unsteady: false, breaks: 0, blind: false, stuck: false } }
    /// Has to be asked again: while RUN is low, without 48 V, or while Q44 is held open for another reason (Q15Live::busy, Chip::held). Not in the same pass as an answer.
    /// Questions cut off are remembered: a real fault can hide behind a bad contact (audit). Not a failed start, but from the third on they take growing pauses, ten in the first hour at most, about ten an hour.
    pub fn due(&mut self) { let b = self.cut(); *self = Self::new(); self.breaks = b }
    fn cut(&self) -> u8 { self.breaks.saturating_add(matches!(self.at, Q1At::High | Q1At::Hold | Q1At::Again) as u8) }
    pub fn done(&self) -> bool { self.at == Q1At::Good }
    /// Pin WB_HOLD, Q76: the converter is held off. High without a program too.
    pub fn hold_wb(&self) -> bool { self.at != Q1At::Good }
    /// The start waits for it, and 48 V counts as untested.
    pub fn busy(&self) -> bool { matches!(self.at, Q1At::Empty | Q1At::Pulse | Q1At::Watch | Q1At::High | Q1At::Hold | Q1At::Again | Q1At::Unsteady | Q1At::Rest) }
    /// Every ms. `can`: 48 V is surely there, Starter::ready, not Q15Live::busy, not Chip::held. **Not hold48:** the short hold waits for this very answer. `v48_mv`, `wide_mv`: 48 V before and VWIDE behind Q44.
    /// Returns whether Q44 may be closed, see sw_hold. Once Good it stays so until `due`, except while V12 is still on its way.
    /// Shorted: write Note::Short, then Chip::stored_q1. NoRail: Chip::no_rail. Fed: with a pack Chip::q3_fault, without one Chip::switch_fault.
    pub fn ms(&mut self, can: bool, v12_mv: u32, v48_mv: u32, wide_mv: u32) -> bool {
        self.t += 1; let was = self.at; let step = matches!(was, Q1At::High | Q1At::Hold); if step { self.lo = self.lo.min(v48_mv); self.hi = self.hi.max(v48_mv) } let moved = step && self.hi - self.lo > MOVED_MV; self.redo_t = if self.redo > 0 { self.redo_t + 1 } else { 0 }; let up = v12_mv >= self.base + RISE_MV;
        if was == Q1At::Good && !self.up { self.up = v12_mv >= V12_CAME_MV } self.low = if was == Q1At::Good && self.up && v12_mv < V12_CAME_MV { self.low + 1 } else { 0 };
        self.at = match was {
            Q1At::Shorted | Q1At::Fed | Q1At::NoRail => was,
            Q1At::Good if self.up && self.low >= GONE12 => { self.up = false; Q1At::Due } // was up and is gone with 48 V there: open and ask again, with a pack too. A short of 26 ohm drew 130 W until DIP_START
            Q1At::Good if self.up => was,
            _ if !can => { self.breaks = self.cut(); Q1At::Due } // not counted, what was found before stays
            Q1At::Good if self.t >= self.rise + FULL => Q1At::NoRail,
            Q1At::Due if self.breaks >= 2 => { self.pause = pause_ms(self.breaks.saturating_add(2)); /* 40 s before the third, then doubling: ten in the first hour at most (coordinator's limit) */ self.unsteady = true; Q1At::Unsteady }
            Q1At::Due => Q1At::Empty,
            Q1At::Empty if v12_mv < Q1_EMPTY_MV && wide_mv < WIDE_LOW_MV && self.t >= 10 => { self.base = v12_mv; self.hit = false; Q1At::Pulse }
            Q1At::Empty if self.t >= Q1_WAIT && v12_mv >= Q1_EMPTY_MV => Q1At::Fed,
            Q1At::Empty if self.t >= STUCK => { self.stuck = true; Q1At::NoRail }
            Q1At::Pulse if up => { self.hit = true; Q1At::Watch }
            Q1At::Pulse if self.t >= PULSE => Q1At::Watch,
            Q1At::Watch => { self.hit |= up; if self.t < Q1_WATCH { was } else if !self.hit && wide_mv > v48_mv + BLIND_MV { self.blind = true; Q1At::NoRail } else if !self.hit && wide_mv < WIDE_MV { self.again() } else {
                if self.hit { self.bad += 1; self.good = 0 } else { self.good += 1 }
                if self.bad >= Q1_BAD || self.bad + self.good >= Q1_MOST { Q1At::Shorted } else if !self.hit && (self.bad == 0 || self.good >= Q1_BAD) { self.aim = 0; self.extra = 0; self.first = 0; self.higher(v48_mv, wide_mv) } else { Q1At::Empty } } }
            Q1At::High if up => { self.hit = true; Q1At::Watch }
            Q1At::Hold if up => { self.hit = true; Q1At::Watch }
            Q1At::High | Q1At::Hold if moved => { self.redo += 1; if self.redo > REDO || self.redo_t >= REDO_MS { self.rounds += 1; self.redo = 0; self.unsteady = true; if self.rounds >= UNSTEADY { Q1At::NoRail } else { self.pause = pause_ms(self.rounds + 2); Q1At::Unsteady } } else { Q1At::Again } }
            Q1At::Again if self.t >= Q1_WATCH => self.same(v48_mv, wide_mv),
            Q1At::Unsteady if self.t >= self.pause => Q1At::Empty,
            Q1At::High if self.extra == 0 && wide_mv >= self.aim => { self.peak = wide_mv; if !self.full { self.first = self.t; self.first_mv = self.aim } Q1At::Hold }
            Q1At::High if self.extra > 0 && self.t >= self.time() + self.extra => { self.peak = wide_mv; self.rise = self.t; Q1At::Hold }
            Q1At::High if self.extra == 0 && self.t >= self.due => { self.peak = wide_mv; self.short = true; Q1At::Hold }
            Q1At::Hold if self.t < 3 => { self.peak = self.peak.max(wide_mv); was }
            Q1At::Hold if self.t == 3 && wide_mv + DROP_MV < self.peak => Q1At::NoRail, // the neck stood still and VWIDE fell: no repeat, it would heat the short again
            Q1At::Hold if self.t >= Q1_WATCH => if wide_mv + 500 < self.peak / 100 * 93 { Q1At::NoRail } else if self.short { self.once() } else { self.higher(v48_mv, wide_mv) }, // held, but never got there: U32's timer may have opened before. A good one loses 4.3 % at most
            Q1At::Rest if self.t >= Q1_REST => Q1At::Empty,
            x => x };
        if self.at != was { self.t = 0 }
        matches!(self.at, Q1At::Pulse | Q1At::High | Q1At::Good) }
    /// The next higher question, or Good after the highest.
    fn higher(&mut self, v48_mv: u32, wide_mv: u32) -> Q1At { let top = v48_mv.saturating_sub(FULL_MV).max(FIRST_MV); self.short = false;
        if self.aim == 0 { self.aim = FIRST_MV } else if self.aim < top && self.extra == 0 { self.aim = (self.aim + AIM_MV).min(top) } else if self.aim + MOVED_MV < top { self.aim = top; self.extra = 0 } else if self.extra < LAST { self.extra += EXTRA } else { self.unsteady = false; self.breaks = 0; return Q1At::Good } self.close(v48_mv, wide_mv) }
    /// The same one again, for the neck voltage as it is now.
    fn same(&mut self, v48_mv: u32, wide_mv: u32) -> Q1At { let top = v48_mv.saturating_sub(FULL_MV).max(FIRST_MV); if self.extra > 0 && self.aim + MOVED_MV < top { self.extra = 0; self.aim = top } self.aim = self.aim.min(top); self.short = false; self.close(v48_mv, wide_mv) }
    /// `full`: VWIDE is there already, so this step says nothing about the gate's speed.
    fn close(&mut self, v48_mv: u32, wide_mv: u32) -> Q1At { self.lo = v48_mv; self.hi = v48_mv; self.full = wide_mv >= self.aim; self.due = if self.first == 0 { FIRST_MS } else { self.time() + LATE }; Q1At::High }
    fn time(&self) -> u32 { self.first * self.aim / self.first_mv }
    /// It held, but never got there: U32's timer or a contact too quick to see. One repeat.
    fn once(&mut self) -> Q1At { self.flat = self.flat.max(FLATS - 2); self.again() }
    fn again(&mut self) -> Q1At { self.flat += 1; if self.flat >= FLATS { Q1At::NoRail } else { Q1At::Rest } }
}

/// The pin SW_HOLD, every ms. The short hold waited for this answer: until Chip::step has seen it, up to STEP later, it mustn't eat up the time V12 has to come in. `close`: what Q1Probe::ms returned in this pass.
pub fn sw_hold(c: &Chip, q: &Q1Probe, close: bool) -> bool { !close || c.held() || (q.up && c.hold48()) }

/// Loose contact or fault? (coordinator, 2026-12-22) `en`: the plug's enable contact is closed, read on PA8. **Everywhere in these rules 48 V counts as "there" only with `en`,** and the lowest sample is 0 without it. So a contact that opens isn't a failed start. 48 V steady and nothing behind Q44: counts. Unclear: counts.
/// Without a pack a start waits until this is true (put its opposite into `weak48`): no drop, no jump and `en` for CALM.
pub const CALM: u32 = 3_000;
pub const JUMP_MV: u32 = 3_000;
#[derive(Default)]
pub struct Calm { t: u32, last: u32 }
impl Calm {
    /// Every STEP: lowest fast sample of 48 V in it.
    pub fn step(&mut self, low48_mv: u32, en: bool) -> bool { let ok = en && low48_mv >= STEADY_MV && low48_mv.abs_diff(self.last) < JUMP_MV; self.last = low48_mv; self.t = if ok { (self.t + STEP).min(CALM) } else { 0 }; self.t >= CALM }
}

/// Failed starts without a pack (coordinator, audit, 2026-12-22). A converter that works for a few seconds can put up to 150 W into one damaged spot, and after 13 s without 48 V the memory is gone. So the count is in flash.
/// Counted: V12 had come up and the rail went, or V12 never came for DIP_START (NoRail: a damaged converter can draw up to 150 W that long, audit), while 48 V stood over STEADY_MV without a gap from CLEAN before the stop to CLEAN after it. So pulling the plug isn't counted: 48 V falls first or within CLEAN.
/// An open CHUK_EN is seen on its own pin and doesn't count, see Calm. A healthy head on an almost empty robot isn't counted: it doesn't start under START48_MV, and after a dip under STEADY_MV nothing counts until 48 V was over V48_MV again.
/// **Written before Q44 closes** (coordinator: a reset must not give new tries): Try first, then Failed or Void. A Try still open after a reset counts as failed, see Log::ops. Without a readable Try Q44 stays open, see Log::trying.
/// Cleared under STARTS by PROOF of running on 48 V: that is the converter's proof, and it takes back a contact flicker the reading didn't see. At STARTS only by service, somebody has to look at the board. The pack's button clears nothing here.
/// **Three since 2026-12-22.** The coordinator allowed ten only if the short that conducts above about 20 V and Q44's safe area are shown harmless. The first isn't (audit). Everything takes the number from here.
pub const STARTS: u8 = 3;
pub const VOID: u32 = 1_000; // V12 has stood this long: the start worked
pub const PROOF: u32 = 360_000; // running this long on 48 V clears it: failures further apart are fewer than ten an hour anyway (audit)
pub const STEADY_MV: u32 = 29_800; // U32 switches off at 28.9 V at the latest, the reading is 3 % off: over this Q44 stays on (audit)
pub const CLEAN: u32 = 500;
/// Pause before the next start without a pack, after `n` failed ones: 5, 10, 20, 40, 80, 160, 320 s, then 10 minutes. 30 minutes in all, so a loose cable can't use up ten in a few seconds (coordinator). Starts anew when the memory was lost. A press or a pack skips it.
pub fn pause_ms(n: u8) -> u32 { if n == 0 { 0 } else { (5_000u32 << (n - 1).min(7)).min(600_000) } }
pub const V12_CAME_MV: u32 = 3_000;
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Note { None, /** a start without a pack, before Q44 closes */ Try, Failed, /** it worked, or the plug was pulled */ Void, Clear, /** Q1Probe found Q1 shorted */ Short }
pub struct Starts { was: bool, came: bool, sure: bool, steady: u32, after: Option<u32>, gone: bool, good: u32, need: bool, open: bool, stood: u32, /** starts that failed and weren't counted: contact, weak supply. To report */ pub loose: u8 }
impl Starts {
    pub fn new() -> Self { Starts { was: false, came: false, sure: false, steady: 0, after: None, gone: false, good: 0, need: false, open: false, stood: 0, loose: 0 } }
    /// Every STEP, after Chip::step. `run`: its RUN. `low48_mv`: lowest fast sample of 48 V in the step. `n`: Log::count.
    pub fn step(&mut self, run: bool, why: Why, i: &In, low48_mv: u32, v12_mv: u32, n: u8) -> Note {
        let i = &In { pack: PACK && i.pack, ..*i };
        self.steady = if low48_mv >= STEADY_MV { (self.steady + STEP).min(CLEAN) } else { 0 };
        // Q44 is on for sure: 48 V was over V48_MV and hasn't been under STEADY_MV since. In between U32 may have switched off and not on again, that's no fault
        self.sure = low48_mv >= STEADY_MV && (self.sure || low48_mv >= V48_MV);
        if run && !self.was { self.came = false; self.need = !i.pack; self.stood = 0 } self.stood = if run && i.v12 { self.stood + STEP } else { 0 }; self.came |= run && v12_mv >= V12_CAME_MV;
        if self.was && !run { self.after = if (self.came || why == Why::NoRail) && !i.pack && self.sure && self.steady >= CLEAN && matches!(why, Why::Cut | Why::NoRail | Why::Dip) { Some(0) } else { None }; self.gone = false }
        let ended = self.was && !run; self.was = run;
        if ended && why == Why::NoRail && self.after.is_some() { self.after = None; self.open = false; return Note::Failed } // sure at once: pulling the plug afterwards changes nothing
        self.good = if run && i.v48 && i.v12 && i.good { (self.good + STEP).min(PROOF) } else { 0 };
        if let Some(t) = self.after {
            if t <= WENT { self.gone |= !i.vsys } // a heat or fan cut leaves the rail up for 0.3 s
            self.after = if self.steady < CLEAN || (t > WENT && !self.gone) { None } else { Some(t + STEP) };
            if t >= CLEAN && self.after.is_some() { self.after = None; self.open = false; return Note::Failed } }
        if self.good >= PROOF { self.loose = 0 }
        if self.good >= PROOF && n > 0 && n < STARTS { return Note::Clear }
        if self.open && self.after.is_none() && (!run || i.pack || self.stood >= VOID) { self.open = false; if !run { self.loose = self.loose.saturating_add(1) } return Note::Void }
        if self.need && self.after.is_none() { self.need = false; if run && !i.pack { self.open = true; return Note::Try } }
        Note::None }
    /// For Chip::pause after each note. A real fault can hide behind a bad contact (audit): those starts aren't counted, but from the fourth on they take the same growing pauses, about ten an hour.
    pub fn pause(&self, n: u8) -> u32 { pause_ms(n).max(pause_ms(self.loose.saturating_sub(3))) }
    /// Q44 may close: with a pack, once V12 has come in this run, or with the Try readable in flash.
    pub fn may(&self, pack: bool, trying: bool) -> bool { (PACK && pack) || self.came || trying }
}

/// The count's log in two flash sectors of its own. One 64 bit word per event, each word written once. Word 0 is the sector's number, written last after its erase: a power cut leaves either the old or the new sector valid.
/// A full sector: the state (count, open Try, Q1) goes into the first word of the other one. Until its number is written the old one holds. A half-written word is worth nothing: a Failed that got lost leaves its Try open, so it counts after the next reset. C890 carries the chip through a write (2.5 mA for 0.3 ms, 2 mA for 20 ms, 200 ms when worn).
/// 100,000 erases for each sector [D]. On a chip whose flash has ECC the program must catch a read error and take the word as half-written.
pub const WORDS: usize = 64;
pub const BLANK: u64 = u64::MAX;
const FAILED: u64 = 0x5AFA_11ED_A505_EE12;
const CLEAR: u64 = 0xA505_EE12_5AFA_11ED;
const TRY: u64 = 0x7E57_57A7_81A8_A858;
const VOIDED: u64 = 0x81A8_A858_7E57_57A7;
/// State carried into a new sector: this, then count, 0x100 for Q1, 0x200 for an open Try, and their complement.
const CARRIED: u64 = 0xCA44_1ED0;
const SHORT: u64 = 0x0101_5C07_FEFE_A3F8;
/// Service has measured Q1: this, then the ohms from VWIDE to WB_SW in kiloohm and their complement.
const CHECKED: u64 = 0xC4EC_4ED1;
pub const Q1_KOHM: u16 = 10; // at least, board without any supply. A shorted one reads under 1 ohm
type Sector = [u64; WORDS];
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Op { Erase(usize), Write(usize, usize, u64) }
pub struct Log;
impl Log {
    fn id(n: u32) -> u64 { (n as u64) << 32 | !n as u64 }
    fn valid(s: &Sector) -> Option<u32> { let n = (s[0] >> 32) as u32; if s[0] == Self::id(n) { Some(n) } else { None } }
    /// Sector in use and its number. **Neither valid: `lost`, and that counts as locked** (2026-12-22). In use one of the two is always valid, so it only happens on a chip nobody has set up, or with damaged flash. Before, it read as a new chip and a locked head came free.
    fn current(f: &[Sector; 2]) -> Option<(usize, u32)> { match (Self::valid(&f[0]), Self::valid(&f[1])) { (Some(a), Some(b)) => Some(if a > b { (0, a) } else { (1, b) }), (Some(a), None) => Some((0, a)), (None, Some(b)) => Some((1, b)), _ => None } }
    pub fn lost(f: &[Sector; 2]) -> bool { Self::current(f).is_none() }
    /// Only for the programmer that writes the chip for the first time: word 0 of sector 0, everything else blank.
    pub fn first() -> u64 { Self::id(1) }
    fn end(s: &Sector) -> usize { (1..WORDS).rev().find(|&k| s[k] != BLANK).map_or(1, |k| k + 1) }
    /// (count, Q1 shorted, a Try is open)
    fn state(f: &[Sector; 2]) -> (u8, bool, bool) { let Some((k, _)) = Self::current(f) else { return (STARTS, false, false) }; f[k][1..].iter().fold((0, false, false), |(n, q, t), &w| match w {
        TRY => (n, q, true), VOIDED => (n, q, false), FAILED => ((n + 1).min(STARTS), q, false), CLEAR => (0, q, false), SHORT => (n, true, t), _ if Self::checked(w) => (0, false, false),
        _ if w >> 32 == CARRIED && (w >> 16) as u16 == !(w as u16) => ((w as u8).min(STARTS), w & 0x100 != 0, w & 0x200 != 0), _ => (n, q, t) }) }
    pub fn count(f: &[Sector; 2]) -> u8 { Self::state(f).0 }
    pub fn trying(f: &[Sector; 2]) -> bool { Self::state(f).2 }
    fn checked(w: u64) -> bool { let k = (w >> 16) as u16; w >> 32 == CHECKED && w as u16 == !k && k >= Q1_KOHM }
    /// Q1 was found shorted and service hasn't cleared it since. Blocks every closing of Q44, with a pack too, see Chip::stored_q1. No button and no time clears it.
    pub fn q1(f: &[Sector; 2]) -> bool { Self::state(f).1 }
    /// Service only, over the programming pads, by a person, no pack needed: Q1 and U3 checked with a meter, the reading typed in. The program in the chip never calls this. Clears Q1 and the ten failed starts, so it ends both kinds of block.
    /// Nothing under Q1_KOHM is taken, and nothing if neither block is there. The next closing asks Q1Probe again all the same.
    pub fn service(f: &[Sector; 2], kohm: u16) -> [Option<Op>; 3] {
        if kohm < Q1_KOHM { return [None; 3] } let Some((k, n)) = Self::current(f) else { return [Some(Op::Erase(0)), Some(Op::Write(0, 0, Self::id(1))), None] }; if !(Self::q1(f) || Self::count(f) >= STARTS) { return [None; 3] }
        let end = Self::end(&f[k]); if end < WORDS { [Some(Op::Write(k, end, CHECKED << 32 | (kohm as u64) << 16 | !kohm as u64)), None, None] } else { [Some(Op::Erase(1 - k)), Some(Op::Write(1 - k, 0, Self::id(n + 1))), None] } }
    /// What to do in flash, in this order. Read everything again afterwards. **`note` None: only after a boot, before the count is read:** it makes a failed start out of a Try that a reset left open.
    pub fn ops(f: &[Sector; 2], note: Note) -> [Option<Op>; 3] {
        let Some((k, id)) = Self::current(f) else { return [None; 3] }; // locked, only service writes here
        let (n, q, t) = Self::state(f); let up = (n + 1).min(STARTS);
        let (word, (n, q, t)) = match note {
            Note::Try if !t => (TRY, (n, q, true)), Note::Void if t => (VOIDED, (n, q, false)), Note::Failed => (FAILED, (up, q, false)), Note::None if t => (FAILED, (up, q, false)),
            Note::Clear => (CLEAR, (0, q, false)), Note::Short if !q => (SHORT, (n, true, t)), _ => return [None; 3] };
        let end = Self::end(&f[k]); if end < WORDS { return [Some(Op::Write(k, end, word)), None, None] }
        let x = n as u64 | (q as u64) << 8 | (t as u64) << 9; [Some(Op::Erase(1 - k)), Some(Op::Write(1 - k, 1, CARRIED << 32 | (!x & 0xFFFF) << 16 | x)), Some(Op::Write(1 - k, 0, Self::id(id + 1)))] }
}

/// A FET stuck on its body diode while the head runs (C790 with Q15, C24 with Q3): over 200 C steady. The better of V12 and VBAT stands this far over VSYS_OR. Good: a few mV plus up to 0.15 V in the path.
/// The dividers may be 0.3 V apart: the program needs one calibration per board, three readings at the same voltage.
pub const DIODE_MV: u32 = 350;
pub const DIODE_WARN: u32 = 1_000; // tell the computer: loads off, no step, sit down (coordinator)
pub const DIODE_CUT: u32 = 75_000; // the computer shuts down when the sit is finished, 60 s at the latest. This one acts if it doesn't
pub struct Diode { t: u32 }
impl Diode {
    pub fn new() -> Self { Diode { t: 0 } }
    /// Every STEP while the head runs, not during the start or trip test. Returns (warn, cut). A good step takes back what a bad one added, so a flicker can't hide it.
    pub fn step(&mut self, v12_mv: u32, pack_mv: u32, vsys_mv: u32) -> (bool, bool) {
        // 48 V carries the head: a full pack may stand 0.6 V higher behind a dead Q15 without carrying anything (audit)
        let src = if v12_mv >= V12_MV { v12_mv } else if PACK { pack_mv } else { 0 };
        self.t = if src >= vsys_mv + DIODE_MV { (self.t + STEP).min(DIODE_CUT) } else { self.t.saturating_sub(STEP) };
        (self.t >= DIODE_WARN, self.t >= DIODE_CUT) }
}
/// Q3 in the same step: 48 V held off for 800 ms, so V12 is empty (under 0.6 V) unless the pack feeds it through a shorted Q3. Then as with a shorted Q15: only without 48 V.
pub fn q3_opens(v12_mv: u32) -> bool { v12_mv < 3_000 }
/// 48 V is there but the switch is held off for 800 ms: V12 and VSYS_OR have to be empty or on the pack's level. Else Q44 doesn't open.
/// With a pack over V12's 12.3 V it can't be seen; the next start on a lower pack or without one finds it.
pub fn q44_opens(held: u32, pack_mv: u32) -> bool { held < 6_000 || held < pack_mv + 300 }
/// A shorted Q15 lets a 12 V rail fault into the pack. So with that fault the head runs from the pack only while no 48 V is there, and says why.
/// Dead: runs from the neck, can't fall back on the pack, so no walking. From the pack alone it would run on the diode.
pub fn may_run(q: Q15, v48: bool) -> bool { match q { Q15::Good => true, Q15::Shorted => !v48, Q15::Dead => v48 } }

/// Test of the over-voltage trip and of Q44, once after each start and after each return of 48 V that follows LONG without it. Called once per ms.
/// `go`: see trip_go. Start::On, 48 V there, and either the module isn't supplied yet or a charged pack is in. `latched`: L_VSYS reads over 14 V. The caller must not pass that on as over-voltage while `busy`.
/// The hardware latch works on its own all the time. Bad: 48 V is held off. A latch that doesn't let go again reads as over-voltage afterwards, head off.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Trip { Wait, Push, Fall, Clear, Back, Good, Bad }
pub struct TripTest { pub at: Trip, t: u32, /** Bad because V12 didn't come back */ pub back: bool }
/// The go-ahead is a 10 Hz square wave on TRIP_OK, not a level: the pin is a chip select and may idle high while the module boots (audit).
/// Called once per ms, `high`: read upside down since 2026-12-22, Q75 turns it round. True after GO_EDGES changes in a row, each 30 to 80 ms after the last. Anything faster or slower starts over.
pub const GO_EDGES: u8 = 6;
#[derive(Default)]
pub struct GoAhead { was: bool, t: u32, n: u8 }
impl GoAhead { pub fn ms(&mut self, high: bool) -> bool {
    self.t = (self.t + 1).min(1000);
    if high != self.was { self.n = if (30..=80).contains(&self.t) { (self.n + 1).min(GO_EDGES) } else { 0 }; self.was = high; self.t = 0 } else if self.t > 80 { self.n = 0 }
    self.n >= GO_EDGES } }
/// `on`: Start::On. `good`: the module has its supply. Then a pack has to carry it, and only the module knows if it can: `ok` is its go-ahead, see GoAhead.
/// It gives it only with hart's bit 3 set, the coldest cell at 10 C or more and the lowest cell over "no new step". Goes false in the middle of a test: the test stops and the latch is released.
pub fn trip_go(on: bool, v48: bool, good: bool, pack: bool, ok: bool) -> bool { on && v48 && (!good || (PACK && pack && ok)) }
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct TripOut { pub push: bool, pub clear: bool }
impl TripTest {
    pub fn new() -> Self { TripTest { at: Trip::Wait, t: 0, back: false } }
    pub fn busy(&self) -> bool { matches!(self.at, Trip::Push | Trip::Fall | Trip::Clear | Trip::Back) }
    pub fn ms(&mut self, go: bool, v12_mv: u32, latched: bool) -> TripOut {
        self.t += 1; let (was, t) = (self.at, self.t);
        self.at = match was {
            Trip::Wait if !go || v12_mv < V12_MV => { self.t = 0; was }
            Trip::Wait if t >= 200 => Trip::Push,
            Trip::Push if latched => Trip::Fall,
            Trip::Push if t >= 20 => Trip::Bad, // U42, Q63, Q60 or Q61 dead
            Trip::Fall if v12_mv < 6_000 => Trip::Clear,
            Trip::Fall if t >= 500 => Trip::Bad, // Q44 stays on. V12 falls with 0.26 s through R994 alone
            Trip::Clear if t >= 5 => Trip::Back,
            Trip::Back if !latched && v12_mv >= V12_MV => Trip::Good,
            Trip::Back if t >= 1000 => { self.back = v12_mv < V12_MV; Trip::Bad }
            _ => was };
        if self.at != was { self.t = 0 }
        // 48 V went away meanwhile: that proves nothing, start over
        if self.busy() && !go { self.at = Trip::Wait; self.t = 0; return TripOut { push: false, clear: true } }
        TripOut { push: self.at == Trip::Push, clear: self.at == Trip::Clear } }
}

/// Outputs. `wave` allows RUN_WAVE to toggle: one step per complete pass of the main loop, never a timer, DMA or interrupt.
/// `en2` drives LATCH_EN2. `hot1` and `hot2` make one switch at a time read "hot".
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Out { pub wave: bool, pub en2: bool, pub hot1: bool, pub hot2: bool }
pub const OFF: Out = Out { wave: false, en2: false, hot1: false, hot2: false };
/// Every way off at once until RUN_OK is empty (0.3 s at worst), so a stuck part in one chain can't keep SYS_PU up. Then released: the two pins take 58 uA from C890.
pub const KILL_MS: u32 = 400;
const KILL: Out = Out { hot1: true, hot2: true, ..OFF };

/// Start test of the two switches in series (Q40, Q54), each step with one thing holding SYS_PU off. Voltage on SYS_PU = that thing doesn't open.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Start { Pack, Quiet, NoWave, Probe, NoEn2, Hot1, Gap, Hot2, On, Fault }
const SEQ: [(Start, u32, Out); 8] = [
    (Start::Pack, 800, Out { hot2: PACK, ..OFF }),                // 48 V switch off. With a pack also U15 off: Q15 and Q44, see above. Without one this step tests nothing, V12 only empties
    (Start::Quiet, 500, OFF),                                    // both off, RUN_OK empties (needs 0.1 to 0.2 s)
    (Start::NoWave, 2, Out { en2: true, ..OFF }),                // Q40 or Q52 doesn't open
    (Start::Probe, 300, Out { wave: true, ..OFF }),              // RUN_OK fills, SW_HOLD still high. At its end Q1Probe runs, the step waits for it. Then Q44 closes
    (Start::NoEn2, 300, Out { wave: true, ..OFF }),              // Q54 or Q56 doesn't open. V12 comes up
    (Start::Hot1, 2, Out { wave: true, en2: true, hot1: true, hot2: false }), // Q41
    (Start::Gap, 2, Out { wave: true, en2: false, hot1: true, hot2: true }),  // both held while changing over
    (Start::Hot2, 2, Out { wave: true, en2: true, hot1: false, hot2: true }), // Q55
];

/// Called once per ms. `sys_pu`: SYS_PU has voltage, read just before the call. `watchdog`: read back as running.
/// `probing`: Q1Probe::busy. `ready`: RUN_OK is full, Q1Probe may close Q44. Until Q1Probe is Good SW_HOLD stays high, so without 48 V the start goes on and the question waits.
/// Fault stays until the caller makes a new Starter, after the latch's own rules allow a start again.
pub struct Starter { pub at: Start, n: usize, t: u32 }
impl Starter {
    pub fn new() -> Self { Starter { at: Start::Pack, n: 0, t: 0 } }
    pub fn ready(&self) -> bool { matches!(self.at, Start::NoEn2 | Start::Hot1 | Start::Gap | Start::Hot2 | Start::On) || (self.at == Start::Probe && self.t >= SEQ[self.n].1 - 1) }
    pub fn ms(&mut self, run: bool, watchdog: bool, sys_pu: bool, probing: bool) -> Out {
        if self.at == Start::Fault { self.t += 1; return if self.t < KILL_MS { KILL } else { self.t = KILL_MS; OFF } }
        if !run && self.at != Start::Pack { *self = Self::new(); return KILL }
        if !run { self.t = 0; return OFF }
        if !watchdog { *self = Self::new(); return OFF }
        if self.at == Start::On { return Out { wave: true, en2: true, ..OFF } }
        // the first step may still see the voltage of a normal run that just ended
        if sys_pu && !(self.at == Start::Pack && self.t < SEQ[0].1 - 1) { self.at = Start::Fault; self.t = 0; return KILL }
        if self.at == Start::Probe && probing && self.ready() { return SEQ[self.n].2 }
        self.t += 1;
        if self.t > SEQ[self.n].1 { self.n += 1; self.t = 1; self.at = if self.n < SEQ.len() { SEQ[self.n].0 } else { Start::On } }
        if self.at == Start::On { Out { wave: true, en2: true, ..OFF } } else { SEQ[self.n].2 }
    }
}
