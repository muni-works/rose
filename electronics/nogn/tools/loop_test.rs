// Bench test for row 96: does a 5 ms loop with a walking network run for an hour on one
// reserved core of the Orin NX without a long pause? Bench only, bought carrier, never in
// a robot. The network is a stand-in of the right size (rose): 80 inputs, layers of 512,
// 256 and 128, 29 outputs, made-up weights. No trained one exists.
//
//   rustc -O -C target-cpu=native -o /tmp/loop_test tools/loop_test.rs
//   sudo taskset -c 5 chrt -f 50 /tmp/loop_test --minutes 60
//
// Core 5 has to be reserved first (`isolcpus=5` in /boot/extlinux/extlinux.conf, restart).
// The load on the other cores comes from other programs, see BENCH_ORIN.md.
//
// Passes only if the network never takes over 1 ms, the loop never starts 20 ms or more
// after the start before it, it ran on one core at real-time priority the whole time, and
// that core never went under 1.0 GHz.

use std::hint::black_box;
use std::time::{Duration, Instant};
use std::{env, fs, process, thread};

const SIZES: [usize; 5] = [80, 512, 256, 128, 29];
const PERIOD: Duration = Duration::from_millis(5);
const NET_MAX_US: u64 = 1_000;
const GAP_MAX_US: u64 = 20_000;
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

// Field `n` of /proc/thread-self/stat, counted as in `man proc`
fn stat(n: usize) -> i64 {
    let s = fs::read_to_string("/proc/thread-self/stat").unwrap_or_default();
    s.rsplit(')').next().and_then(|r| r.split_whitespace().nth(n - 3)).and_then(|v| v.parse().ok()).unwrap_or(-1)
}

fn clock_khz(core: i64) -> Option<u64> {
    fs::read_to_string(format!("/sys/devices/system/cpu/cpu{core}/cpufreq/scaling_cur_freq")).ok()?.trim().parse().ok()
}

struct Hist { n: Vec<u64>, max: u64 } // 10 us steps, up to 100 ms
impl Hist {
    fn new() -> Self { Hist { n: vec![0; 10_000], max: 0 } }
    fn add(&mut self, us: u64) { self.n[(us as usize / 10).min(9_999)] += 1; self.max = self.max.max(us) }
    fn at(&self, part: f64) -> u64 {
        let want = (self.n.iter().sum::<u64>() as f64 * part).ceil() as u64;
        let mut c = 0;
        self.n.iter().position(|v| { c += v; c >= want }).unwrap_or(0) as u64 * 10 + 10
    }
    fn show(&self, name: &str) { println!("{name}: half under {} us, 99.9 % under {} us, longest {} us", self.at(0.5), self.at(0.999), self.max) }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let minutes: f64 = match args.iter().position(|a| a == "--minutes") {
        Some(i) => args.get(i + 1).and_then(|v| v.parse().ok()).unwrap_or_else(|| { eprintln!("--minutes needs a number"); process::exit(2) }),
        None => 60.0,
    };
    let (core, policy) = (stat(39), stat(41));
    let mut net = Net::new();
    for i in 0..200 { black_box(net.run(i as f32)); } // caches and clock up

    let start = Instant::now();
    let end = start + Duration::from_secs_f64(minutes * 60.0);
    let (mut next, mut before) = (start + PERIOD, None::<Instant>);
    let (mut took, mut gap) = (Hist::new(), Hist::new());
    let (mut moved, mut slowest, mut unknown, mut rounds, mut late) = (0u64, u64::MAX, 0u64, 0u64, 0u64);
    while Instant::now() < end {
        if let Some(d) = next.checked_duration_since(Instant::now()) { thread::sleep(d) }
        let now = Instant::now();
        if let Some(b) = before {
            let us = (now - b).as_micros() as u64;
            gap.add(us);
            if us >= GAP_MAX_US { late += 1; println!("pause of {us} us after {:.1} s", (now - start).as_secs_f64()) }
        }
        before = Some(now);
        black_box(net.run((now - start).as_secs_f32()));
        took.add(now.elapsed().as_micros() as u64);
        rounds += 1;
        if rounds % 200 == 0 {
            if stat(39) != core { moved += 1 }
            match clock_khz(core) { Some(k) => slowest = slowest.min(k), None => unknown += 1 }
        }
        next += PERIOD;
        if next < Instant::now() { next = Instant::now() + PERIOD } // after a pause: carry on, don't catch up
    }

    println!("{rounds} rounds in {:.1} min on core {core}", start.elapsed().as_secs_f64() / 60.0);
    took.show("network");
    gap.show("start to start");
    let checks = [
        (took.max <= NET_MAX_US, format!("network at most {NET_MAX_US} us")),
        (late == 0, format!("{late} pauses of {GAP_MAX_US} us or more")),
        (policy == 1 || policy == 2, "real-time priority (chrt -f)".into()),
        (moved == 0, format!("stayed on one core, moved {moved} times")),
        (unknown == 0 && slowest != u64::MAX && slowest >= CLOCK_MIN_KHZ,
         if slowest == u64::MAX { "clock of the core: can't be read".into() } else { format!("clock of the core at least 1.0 GHz, lowest seen {:.2}", slowest as f64 / 1e6) }),
        (minutes >= 60.0, "ran for an hour".into()),
    ];
    for (ok, what) in &checks { println!("{} {what}", if *ok { "ok  " } else { "FAIL" }) }
    let good = checks.iter().all(|c| c.0);
    println!("{}", if good { "PASSED" } else { "NOT PASSED" });
    process::exit(!good as i32);
}
