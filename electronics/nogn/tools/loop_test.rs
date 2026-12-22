// Bench test for row 96: does a 5 ms loop with a walking network run for an hour on one
// reserved core of the Orin NX without a long pause? Bench only, bought carrier, never in
// a robot. The network is a stand-in: 80 inputs, layers of 512, 256 and 128 with ELU, 29
// outputs, made-up weights. All assumed: no trained one exists. rose expects 13 outputs,
// 29 is on the safe side.
//
//   rustc -O -C target-cpu=native -o /tmp/loop_test tools/loop_test.rs
//   sudo /tmp/loop_test --core 5 --minutes 60
// Second hour, with packets. On the setup computer first: loop_test --serve 5005
//   sudo /tmp/loop_test --core 5 --minutes 60 --echo 192.168.55.100:5005
//
// Core 5 has to be reserved first (`isolcpus=5` in /boot/extlinux/extlinux.conf, restart).
// The load on the other cores comes from other programs, see BENCH_ORIN.md.
//
// The loop thread takes its core and real-time priority itself, locks the memory and reads
// no files. The main thread watches its core and clock from outside.
//
// Passes only if the network never takes over 1 ms, the loop never starts 20 ms or more
// after the start before it, it stayed on its core at real-time priority, and that core
// was never seen under 1.0 GHz. Starts 15 ms or more after the last one are counted, and
// so is the age of the newest answer, both without pass or fail.

use std::convert::TryInto;
use std::hint::black_box;
use std::net::UdpSocket;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering::Relaxed};
use std::sync::Arc;
use std::time::{Duration, Instant};
use std::{env, fs, process, thread};

const SIZES: [usize; 5] = [80, 512, 256, 128, 29];
const PERIOD: Duration = Duration::from_millis(5);
const NET_MAX_US: u64 = 1_000;
const GAP_MAX_US: u64 = 20_000;
const LATE_US: u64 = 15_000; // counted only: 10 ms late is nerv's planned limit
const PACKET: usize = 128;
const CLOCK_MIN_KHZ: u64 = 1_000_000;

struct Net { w: Vec<Vec<f32>>, b: Vec<Vec<f32>>, x: Vec<Vec<f32>> }

impl Net {
    fn new() -> Self {
        let mut s = 1u32;
        let mut rnd = || { s ^= s << 13; s ^= s >> 17; s ^= s << 5; s as f32 / u32::MAX as f32 - 0.5 };
        let (mut w, mut b) = (vec![], vec![]);
        for p in SIZES.windows(2) {
            let k = 2.0 / (p[0] as f32).sqrt();
            w.push((0..p[0] * p[1]).map(|_| rnd() * k).collect());
            b.push((0..p[1]).map(|_| rnd() * 0.1).collect());
        }
        Net { w, b, x: SIZES.iter().map(|&n| vec![0.0; n]).collect() }
    }

    fn run(&mut self, t: f32) -> f32 {
        for (i, v) in self.x[0].iter_mut().enumerate() { *v = (t + i as f32 * 0.7).sin() }
        for l in 0..self.w.len() {
            let (a, z) = self.x.split_at_mut(l + 1);
            let (from, to) = (&a[l], &mut z[0]);
            let last = l + 1 == self.w.len();
            for (j, out) in to.iter_mut().enumerate() {
                let sum = dot(&self.w[l][j * from.len()..(j + 1) * from.len()], from) + self.b[l][j];
                *out = if last || sum > 0.0 { sum } else { sum.exp() - 1.0 }; // ELU, as rose's kind of network often uses
            }
        }
        self.x[4].iter().sum()
    }
}

// Eight sums side by side, so the compiler can use the vector unit
fn dot(a: &[f32], b: &[f32]) -> f32 {
    let mut s = [0f32; 8];
    let (ca, cb) = (a.chunks_exact(8), b.chunks_exact(8));
    let rest: f32 = ca.remainder().iter().zip(cb.remainder()).map(|(x, y)| x * y).sum();
    for (x, y) in ca.zip(cb) { for i in 0..8 { s[i] += x[i] * y[i] } }
    s.iter().sum::<f32>() + rest
}

// From the C library, Linux only
extern "C" {
    fn mlockall(flags: i32) -> i32;
    fn gettid() -> i32;
    fn sched_setaffinity(pid: i32, size: usize, mask: *const u64) -> i32;
    fn sched_setscheduler(pid: i32, policy: i32, param: *const i32) -> i32;
}

fn lock_memory() -> bool { unsafe { mlockall(1 | 2) == 0 } } // now and later

fn take_core(core: usize) -> bool {
    let mut mask = [0u64; 16];
    mask[core / 64] = 1 << (core % 64);
    unsafe { sched_setaffinity(0, 128, mask.as_ptr()) == 0 }
}

fn real_time() -> bool { unsafe { sched_setscheduler(0, 1, &50) == 0 } } // SCHED_FIFO, 50

// The core a thread last ran on: field 39 of its stat file, counted as in `man proc`
fn core_of(tid: i32) -> i64 {
    let s = fs::read_to_string(format!("/proc/self/task/{tid}/stat")).unwrap_or_default();
    s.rsplit(')').next().and_then(|r| r.split_whitespace().nth(36)).and_then(|v| v.parse().ok()).unwrap_or(-1)
}

fn clock_khz(core: i64) -> Option<u64> {
    fs::read_to_string(format!("/sys/devices/system/cpu/cpu{core}/cpufreq/scaling_cur_freq")).ok()?.trim().parse().ok()
}

struct Hist { n: Vec<u64>, max: u64 } // 10 us steps, up to 100 ms
impl Hist {
    fn new() -> Self { Hist { n: vec![0; 10_000], max: 0 } }
    fn add(&mut self, us: u64) { self.n[(us as usize / 10).min(9_999)] += 1; self.max = self.max.max(us) }
    fn count(&self) -> u64 { self.n.iter().sum() }
    fn at(&self, part: f64) -> u64 {
        let want = (self.n.iter().sum::<u64>() as f64 * part).ceil() as u64;
        let mut c = 0;
        self.n.iter().position(|v| { c += v; c >= want }).unwrap_or(0) as u64 * 10 + 10
    }
    fn show(&self, name: &str) { println!("{name}: half under {} us, 99.9 % under {} us, longest {} us", self.at(0.5), self.at(0.999), self.max) }
}

struct Loop { took: Hist, gap: Hist, age: Hist, rounds: u64, late: u64, stop: u64, send_failed: u64, locked: bool, pinned: bool, fifo: bool, pauses: Vec<(f64, u64)> }

fn run_loop(core: usize, minutes: f64, echo: Option<UdpSocket>, tid: &AtomicI32) -> Loop {
    let mut r = Loop {
        took: Hist::new(), gap: Hist::new(), age: Hist::new(), rounds: 0, late: 0, stop: 0, send_failed: 0,
        locked: lock_memory(), pinned: take_core(core), fifo: real_time(), pauses: Vec::with_capacity(1_000),
    };
    let mut net = Net::new();
    for i in 0..200 { black_box(net.run(i as f32)); } // caches and clock up
    tid.store(unsafe { gettid() }, Relaxed);

    let start = Instant::now();
    let end = start + Duration::from_secs_f64(minutes * 60.0);
    let (mut next, mut before) = (start + PERIOD, start);
    let mut packet = [0u8; PACKET];
    let mut newest = None::<u64>; // when the newest answer was sent, us after the start
    loop {
        if let Some(d) = next.checked_duration_since(Instant::now()) { thread::sleep(d) }
        let now = Instant::now();
        let us = (now - before).as_micros() as u64;
        r.gap.add(us);
        if us >= LATE_US { r.late += 1 }
        if us >= GAP_MAX_US {
            r.stop += 1;
            if r.pauses.len() < r.pauses.capacity() { r.pauses.push(((now - start).as_secs_f64(), us)) }
        }
        if now >= end { return r } // after the count, so a pause across the end isn't lost
        before = now;
        black_box(net.run((now - start).as_secs_f32()));
        r.took.add(now.elapsed().as_micros() as u64);
        r.rounds += 1;
        if let Some(s) = &echo {
            let at = (now - start).as_micros() as u64;
            let mut answer = [0u8; PACKET];
            while let Ok(n) = s.recv(&mut answer) {
                if n == PACKET { newest = newest.max(Some(u64::from_le_bytes(answer[..8].try_into().unwrap()))) }
            }
            if let Some(n) = newest { r.age.add(at.saturating_sub(n)) }
            packet[..8].copy_from_slice(&at.to_le_bytes());
            if s.send(&packet).is_err() { r.send_failed += 1 }
        }
        next += PERIOD;
        if next < Instant::now() { next = Instant::now() + PERIOD } // after a pause: carry on, don't catch up
    }
}

// Runs on the setup computer: sends every packet straight back
fn serve(port: &str) -> ! {
    let s = UdpSocket::bind(format!("0.0.0.0:{port}")).unwrap_or_else(|e| die(&format!("port {port}: {e}")));
    println!("sending everything back on port {port}, stop with Ctrl-C");
    let mut b = [0u8; 1500];
    loop { if let Ok((n, from)) = s.recv_from(&mut b) { let _ = s.send_to(&b[..n], from); } }
}

fn die(why: &str) -> ! { eprintln!("{why}"); process::exit(2) }

fn main() {
    let args: Vec<String> = env::args().collect();
    let arg = |name: &str| args.iter().position(|a| a == name).map(|i| args.get(i + 1).cloned().unwrap_or_else(|| die(&format!("{name} needs a value"))));
    if let Some(p) = arg("--serve") { serve(&p) }
    let minutes: f64 = arg("--minutes").map_or(60.0, |v| v.parse().unwrap_or_else(|_| die("--minutes needs a number")));
    let core: usize = arg("--core").map_or(5, |v| v.parse().ok().filter(|c| *c < 1024).unwrap_or_else(|| die("--core needs a number")));
    let echo = arg("--echo").map(|to| {
        let s = UdpSocket::bind("0.0.0.0:0").and_then(|s| { s.connect(&to)?; s.set_nonblocking(true)?; Ok(s) });
        s.unwrap_or_else(|e| die(&format!("{to}: {e}")))
    });
    let with_echo = echo.is_some();

    let (tid, done) = (Arc::new(AtomicI32::new(0)), Arc::new(AtomicBool::new(false)));
    let (t, d) = (tid.clone(), done.clone());
    let work = thread::spawn(move || { let r = run_loop(core, minutes, echo, &t); d.store(true, Relaxed); r });
    let (mut moved, mut slowest, mut unknown) = (0u64, u64::MAX, 0u64);
    while !done.load(Relaxed) {
        thread::sleep(Duration::from_millis(500));
        let id = tid.load(Relaxed);
        if id == 0 || done.load(Relaxed) { continue }
        let on = core_of(id);
        if on >= 0 && on != core as i64 { moved += 1 }
        match clock_khz(core as i64) { Some(k) => slowest = slowest.min(k), None => unknown += 1 }
    }
    let r = work.join().unwrap_or_else(|_| die("the loop crashed: NOT PASSED"));

    for (at, us) in &r.pauses { println!("pause of {us} us after {at:.1} s") }
    println!("{} rounds in {minutes} min on core {core}", r.rounds);
    r.took.show("network");
    r.gap.show("start to start");
    println!("starts {LATE_US} us or more after the last one: {} (only counted)", r.late);
    if with_echo {
        if r.age.count() == 0 { println!("no answer ever came back: the packets don't count") }
        else { r.age.show("age of the newest answer (only written down)") }
        println!("packets that couldn't be sent: {}", r.send_failed);
    }
    let checks = [
        (r.took.max <= NET_MAX_US, format!("network at most {NET_MAX_US} us")),
        (r.stop == 0, format!("{} pauses of {GAP_MAX_US} us or more", r.stop)),
        (r.fifo, "real-time priority (needs sudo)".into()),
        (r.locked, "memory locked (needs sudo)".into()),
        (r.pinned && moved == 0, format!("on its own core, seen elsewhere {moved} times")),
        (unknown == 0 && slowest != u64::MAX && slowest >= CLOCK_MIN_KHZ,
         if slowest == u64::MAX { "clock of the core: can't be read".into() } else { format!("clock of the core at least 1.0 GHz, lowest seen {:.2}", slowest as f64 / 1e6) }),
        (!with_echo || r.age.count() > 0, "answers came back, or no packets asked for".into()),
        (minutes >= 60.0, "ran for an hour".into()),
    ];
    for (ok, what) in &checks { println!("{} {what}", if *ok { "ok  " } else { "FAIL" }) }
    let good = checks.iter().all(|c| c.0);
    println!("{}", if good { "PASSED" } else { "NOT PASSED" });
    process::exit(!good as i32);
}
