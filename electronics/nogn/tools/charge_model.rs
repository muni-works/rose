//! When may the head charge its pack? Compares three rules against full, empty and sleeping packs and missing plugs.
//! Run: rustc -O -o /tmp/charge_model tools/charge_model.rs && /tmp/charge_model
//! The pack's behaviour is taken from hart's design notes and still has to be confirmed by hart.

const DT: f64 = 0.01;
const WAKE_MAX: f64 = 180.0; // s without a reply, then stop and report until the plug or the source is cycled
#[derive(Clone, Copy, PartialEq, Debug)]
enum Rule { Vbat, ContactAndReply, WakeThenReply }
#[derive(Clone, Copy, PartialEq, Debug)]
enum Drive { Off, Wake, Full }

struct Pack { cells: f64, awake: bool, seen: f64, plug_wakes: bool, refuses: bool } // cells: 0 to 1
struct Sim { rule: Rule, pack: Pack, ten: bool, four: bool, source: bool, hdq_ok: bool, drive: Drive, noreply: f64, wake_t: f64, into_cells: f64, logic_up: bool, bad: f64, full_time: f64 }
impl Sim {
    fn new(rule: Rule, cells: f64, awake: bool) -> Self {
        Sim { rule, pack: Pack { cells, awake, seen: 0.0, plug_wakes: true, refuses: false }, ten: true, four: true, source: true, hdq_ok: true, drive: Drive::Off, noreply: 0.0, wake_t: 0.0, into_cells: 0.0, logic_up: true, bad: 0.0, full_time: 0.0 } }
    fn run(&mut self, s: f64) -> &mut Self { for _ in 0..(s / DT) as usize { self.tick() } self }
    fn tick(&mut self) {
        // pack: voltage on the charge contact wakes it after 0.5 s
        let line = self.four && self.drive != Drive::Off;
        self.pack.seen = if line { self.pack.seen + DT } else { 0.0 };
        if self.pack.seen > 0.5 && self.pack.plug_wakes { self.pack.awake = true }
        if line && self.drive == Drive::Full && self.pack.awake { self.pack.cells = (self.pack.cells + DT / 3600.0).min(1.0) }
        if line && !self.pack.refuses { self.into_cells += DT } // the pack itself refuses below hart's lowest cell voltage
        // board. An open contact, or a board whose logic has no supply, reads as "not plugged in"
        let ten = self.ten && self.logic_up;
        let vbat = self.ten && self.pack.awake && self.pack.cells > 0.03; // an empty pack switches its output off
        let reply = self.ten && self.pack.awake && self.hdq_ok;
        self.noreply = if reply { 0.0 } else { self.noreply + DT };
        self.drive = if !self.source { Drive::Off } else { match self.rule {
            Rule::Vbat => if vbat && reply { Drive::Full } else { Drive::Off },
            Rule::ContactAndReply => if self.ten && reply { Drive::Full } else { Drive::Off },
            Rule::WakeThenReply => if !ten { Drive::Off } else if self.noreply < 0.2 && reply { Drive::Full } else if self.wake_t >= WAKE_MAX { Drive::Off } else { Drive::Wake },
        } };
        self.wake_t = if !ten || !self.source || self.drive == Drive::Full { 0.0 } else { self.wake_t + DT };
        if self.drive == Drive::Full { self.full_time += DT; if !self.ten || !reply { self.bad += DT } }
    }
}

fn main() {
    let mut fails = 0;
    let mut ok = |n: &str, p: bool| { println!("{} {}", if p { "ok  " } else { "FAIL" }, n); if !p { fails += 1 } };
    use Rule::*;
    println!("rule | half full | empty, awake | empty, asleep");
    for r in [Vbat, ContactAndReply, WakeThenReply] {
        let c = |cells, awake| if Sim::new(r, cells, awake).run(30.0).drive == Drive::Full { "charges" } else { "NEVER" };
        println!("{:?} | {} | {} | {}", r, c(0.5, true), c(0.0, true), c(0.0, false)); }
    ok("battery-voltage rule blocks an empty pack (known fault, kept as a check)", Sim::new(Vbat, 0.0, true).run(30.0).drive == Drive::Off);
    ok("contact + reply blocks a sleeping pack (known fault, kept as a check)", Sim::new(ContactAndReply, 0.0, false).run(30.0).drive == Drive::Off);
    ok("wake first: an empty, sleeping pack gets charged", Sim::new(WakeThenReply, 0.0, false).run(30.0).drive == Drive::Full);
    ok("wake first: an empty pack that is awake gets charged", Sim::new(WakeThenReply, 0.0, true).run(30.0).drive == Drive::Full);
    let mut s = Sim::new(WakeThenReply, 0.0, false); s.ten = false; s.run(30.0); ok("10-way missing: no wake current, no charge", s.drive == Drive::Off && s.pack.seen == 0.0);
    let mut s = Sim::new(WakeThenReply, 0.5, true); s.run(5.0); s.ten = false; s.run(0.05); ok("10-way pulled while charging: off, and never full without it", s.drive == Drive::Off && s.bad <= DT);
    let mut s = Sim::new(WakeThenReply, 0.5, true); s.run(5.0); s.hdq_ok = false; s.run(1.0); ok("reply lost while charging: back to wake current", s.drive == Drive::Wake && s.bad <= DT);
    let mut s = Sim::new(WakeThenReply, 0.0, false); s.hdq_ok = false; s.run(600.0); ok("a pack that never replies never gets full charge", s.full_time == 0.0);
    ok("and the wake current stops after 3 min", s.drive == Drive::Off && s.wake_t >= WAKE_MAX);
    s.source = false; s.run(1.0); s.source = true; s.hdq_ok = true; s.run(5.0); ok("cycling the source tries again", s.drive == Drive::Full);
    let mut s = Sim::new(WakeThenReply, 0.0, false); s.pack.refuses = true; s.pack.plug_wakes = false; s.run(600.0); ok("a pack that refuses: nothing into the cells, wake current ends", s.into_cells == 0.0 && s.drive == Drive::Off);
    let mut s = Sim::new(WakeThenReply, 0.5, true); s.run(5.0); s.logic_up = false; s.run(0.05); ok("board logic without supply or in reset: charging off", s.drive == Drive::Off);
    let mut s = Sim::new(WakeThenReply, 0.0, false); s.pack.plug_wakes = false; s.run(30.0); let a = s.drive; s.pack.awake = true; s.run(1.0);
    ok("ship mode that ignores the plug: waits for the button, then charges", a == Drive::Wake && s.drive == Drive::Full);
    let mut s = Sim::new(WakeThenReply, 0.0, false); s.four = false; s.run(30.0); ok("4-way missing: nothing reaches the pack", !s.pack.awake && s.pack.cells == 0.0);
    println!("\n{} failed", fails); if fails > 0 { std::process::exit(1) }
}
