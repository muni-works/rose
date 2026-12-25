// Bench test: can the Orin NX change its power mode while running, without a restart,
// and how fast does the power drop? Bench only: module on a dev kit or lab supply,
// never in a robot. Nothing on the real module has been run yet.
//
//   rustc -O -o /tmp/power_mode_test tools/power_mode_test.rs
//   sudo /tmp/power_mode_test --high 3 --low <our own 20 W mode> --limit-w 20 --rounds 50 --load 4
//
// Mode numbers and names: `grep POWER_MODEL /etc/nvpmodel.conf`. Ours is the NX 16GB: NVIDIA
// lists 25 W (3) there and no 20 W mode, that one is our own and has to be added first.
// Don't run `jetson_clocks` since the last start, the mode can't be changed after it.
// Start a GPU load by hand in another terminal, this program only loads the CPU.
//
// Passes only if every change: exits without an error, asks for no restart, reads back
// right, is under the limit within 3 s and stays there, and the 5 ms loop never
// pauses for 20 ms. The first mode is set again at the end.
// The program never answers "yes" to a restart.

use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::Arc;
use std::thread::{sleep, spawn};
use std::time::{Duration, Instant};
use std::{env, fs, process};

const DROP_MS: u128 = 3000; // longest time allowed until the power is under the limit
const WATCH_MS: u128 = 6000; // how long to watch after each change
const GAP_US: u64 = 20_000; // longest pause rose's loop survives
const AVERAGE_MS: u128 = 100; // power is judged as an average over this time

struct Args {
    high: u32,
    low: u32,
    limit_w: f64,
    rounds: u32,
    load: usize,
    tool: String,
    conf: String,
    power: Option<String>,
}

fn fail(msg: &str) -> ! {
    eprintln!("{msg}");
    process::exit(2)
}

fn args() -> Args {
    let all: Vec<String> = env::args().skip(1).collect();
    let known = ["--high", "--low", "--limit-w", "--rounds", "--load", "--nvpmodel", "--conf", "--power-dir"];
    if all.len() % 2 != 0 || all.iter().step_by(2).any(|a| !known.contains(&a.as_str())) {
        fail(&format!("options, each with a value: {}", known.join(" ")));
    }
    let get = |k: &str| all.chunks(2).find(|c| c[0] == k).map(|c| c[1].clone());
    fn num<T: std::str::FromStr>(k: &str, v: Option<String>) -> T {
        let v = v.unwrap_or_else(|| fail(&format!("{k} is missing")));
        v.parse().unwrap_or_else(|_| fail(&format!("{k}: not a number: {v}")))
    }
    let a = Args {
        high: num("--high", get("--high")),
        low: num("--low", get("--low")),
        limit_w: num("--limit-w", get("--limit-w")),
        rounds: num("--rounds", get("--rounds").or(Some("50".into()))),
        load: num("--load", get("--load").or(Some("0".into()))),
        tool: get("--nvpmodel").unwrap_or("/usr/sbin/nvpmodel".into()),
        conf: get("--conf").unwrap_or("/etc/nvpmodel.conf".into()),
        power: get("--power-dir"),
    };
    if a.rounds == 0 || a.high == a.low || !(a.limit_w > 0.0) {
        fail("needs at least one round, two different modes and a limit over 0 W");
    }
    a
}

/// Runs nvpmodel. Always answers "no", so it can never restart the module.
fn tool(a: &Args, opts: &[&str]) -> (bool, String) {
    let child = Command::new(&a.tool)
        .args(opts)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();
    let mut child = child.unwrap_or_else(|e| fail(&format!("{}: {e}", a.tool)));
    // It may exit without reading, so a failed write is fine.
    let _ = child.stdin.take().unwrap().write_all(b"no\n");
    let mut err = child.stderr.take().unwrap();
    let side = spawn(move || {
        let mut s = String::new();
        let _ = err.read_to_string(&mut s);
        s
    });
    let mut text = String::new();
    let _ = child.stdout.take().unwrap().read_to_string(&mut text);
    let ok = child.wait().map(|s| s.success()).unwrap_or(false);
    text += &side.join().unwrap();
    (ok, text)
}

/// The query prints the mode's name and, on a line of its own, its number.
fn mode_now(a: &Args) -> Option<u32> {
    let (ok, text) = tool(a, &["-q"]);
    if !ok {
        return None;
    }
    text.lines().rev().find_map(|l| l.trim().parse().ok())
}

/// The block of one mode in nvpmodel.conf, comments dropped.
fn block(conf: &str, id: u32) -> Option<Vec<String>> {
    let want = format!("ID={id}");
    let mut lines = conf.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#'));
    lines.find(|l| {
        l.contains("POWER_MODEL") && l.split(|c: char| c.is_whitespace() || c == '<' || c == '>').any(|w| w == want)
    })?;
    Some(lines.take_while(|l| !l.starts_with('<')).map(String::from).collect())
}

fn read(path: &str) -> Option<String> {
    fs::read_to_string(path).ok().map(|s| s.trim().to_string())
}

/// Folder with in1_input and curr1_input of VDD_IN, the whole module.
fn power_dir(a: &Args) -> String {
    if let Some(d) = &a.power {
        return d.clone();
    }
    let base = "/sys/bus/i2c/drivers/ina3221/1-0040/hwmon";
    let found = fs::read_dir(base).ok().and_then(|d| {
        d.flatten()
            .map(|e| e.path().display().to_string())
            .find(|p| read(&format!("{p}/in1_label")).as_deref() == Some("VDD_IN"))
    });
    found.unwrap_or_else(|| fail(&format!("no VDD_IN under {base}, give --power-dir")))
}

fn watts(dir: &str) -> Option<f64> {
    let get = |f: &str| read(&format!("{dir}/{f}"))?.parse::<f64>().ok();
    Some(get("in1_input")? * get("curr1_input")? / 1e6)
}

fn cpu_max() -> String {
    read("/sys/devices/system/cpu/cpu0/cpufreq/scaling_max_freq").unwrap_or("?".into())
}

/// How often the module slowed itself down for too much current.
fn throttles() -> u64 {
    let Ok(dirs) = fs::read_dir("/sys/class/hwmon") else { return 0 };
    dirs.flatten()
        .flat_map(|d| (1..=3).map(move |n| d.path().join(format!("oc{n}_event_cnt"))))
        .filter_map(|p| read(&p.display().to_string())?.parse::<u64>().ok())
        .sum()
}

struct Change {
    ok: bool,
    asked: bool,
    back: Option<u32>,
    took_ms: u128,
    under_ms: Option<u128>, // from then on the average stays under the limit
    last_w: f64,            // average over the last second
    unread: u32,
    cpu: String,
}

fn change(a: &Args, dir: &str, to: u32) -> Change {
    let t0 = Instant::now();
    // The power is recorded from the moment of the command, not after it.
    let stop = Arc::new(AtomicBool::new(false));
    let (s2, d2) = (stop.clone(), dir.to_string());
    let meter = spawn(move || {
        let (mut seen, mut unread) = (Vec::new(), 0);
        while !s2.load(Relaxed) {
            match watts(&d2) {
                Some(w) => seen.push((t0.elapsed().as_millis(), w)),
                None => unread += 1,
            }
            sleep(Duration::from_millis(5));
        }
        (seen, unread)
    });
    let (ok, text) = tool(a, &["-m", &to.to_string()]);
    let took_ms = t0.elapsed().as_millis();
    let back = mode_now(a);
    let cpu = cpu_max();
    while t0.elapsed().as_millis() < WATCH_MS.max(took_ms + 1000) {
        sleep(Duration::from_millis(20));
    }
    stop.store(true, Relaxed);
    let (seen, unread) = meter.join().unwrap();
    let mean = |from: u128, to: u128| {
        let v: Vec<f64> = seen.iter().filter(|(t, _)| *t >= from && *t < to).map(|s| s.1).collect();
        (!v.is_empty()).then(|| v.iter().sum::<f64>() / v.len() as f64)
    };
    let end = seen.last().map_or(0, |s| s.0);
    // Walk back from the end: the last window that is over the limit or empty.
    let windows = end / AVERAGE_MS;
    let last_bad = (0..windows)
        .rev()
        .find(|n| mean(n * AVERAGE_MS, (n + 1) * AVERAGE_MS).map_or(true, |w| w > a.limit_w));
    let under_ms = match last_bad {
        _ if windows == 0 => None,
        Some(n) if n + 1 == windows => None,
        Some(n) => Some((n + 1) * AVERAGE_MS),
        None => Some(0),
    };
    let last_w = mean(end.saturating_sub(1000), end + 1).unwrap_or(f64::NAN);
    Change { ok, asked: text.to_uppercase().contains("REBOOT"), back, took_ms, under_ms, last_w, unread, cpu }
}

fn main() {
    let a = args();
    let conf = read(&a.conf).unwrap_or_else(|| fail(&format!("can't read {}", a.conf)));
    let of = |id: u32| block(&conf, id).unwrap_or_else(|| fail(&format!("mode {id} isn't in {}", a.conf)));
    let (hi, lo) = (of(a.high), of(a.low));
    println!("what mode {} changes against mode {}:", a.low, a.high);
    lo.iter().filter(|l| !hi.contains(l)).for_each(|l| println!("  {l}"));
    let mask = |b: &[String]| b.iter().find(|l| l.contains("TPC_PG_MASK")).cloned();
    match (mask(&hi), mask(&lo)) {
        (Some(x), Some(y)) if x == y => println!("GPU units: the same in both"),
        (x, y) => println!("GPU units DIFFER or aren't given, expect a restart: {x:?} {y:?}"),
    }

    let dir = power_dir(&a);
    if watts(&dir).is_none() {
        fail(&format!("can't read the power in {dir}"));
    }
    let first = mode_now(&a).unwrap_or_else(|| fail("can't read the mode, run it with sudo"));
    println!("first mode {first}, {:.1} W, slowed down {} times so far", watts(&dir).unwrap(), throttles());

    let stop = Arc::new(AtomicBool::new(false));
    for _ in 0..a.load {
        let s = stop.clone();
        spawn(move || {
            let mut x = 1.000001f64;
            while !s.load(Relaxed) {
                for _ in 0..10_000 {
                    x = std::hint::black_box(x * 1.000001 + 1e-9);
                }
                if x > 1e100 {
                    x = 1.0;
                }
            }
        });
    }
    // Stands in for the walking loop: wakes every 5 ms, records the longest gap.
    let gap = Arc::new(AtomicU64::new(0));
    let (g, s) = (gap.clone(), stop.clone());
    let (tell, told) = std::sync::mpsc::channel();
    spawn(move || {
        // Like the real loop it needs real-time priority, else the CPU load alone delays it.
        let id = fs::read_link("/proc/thread-self").ok();
        let id = id.and_then(|p| Some(p.file_name()?.to_str()?.to_string())).unwrap_or_default();
        let set = Command::new("chrt").args(["-f", "-p", "50", &id]).stderr(Stdio::null()).status();
        let _ = tell.send(set.is_ok_and(|s| s.success()));
        let mut last = Instant::now();
        while !s.load(Relaxed) {
            sleep(Duration::from_millis(5));
            g.fetch_max(last.elapsed().as_micros() as u64, Relaxed);
            last = Instant::now();
        }
    });

    let real_time = told.recv().unwrap_or(false);
    sleep(Duration::from_millis(100));
    gap.store(0, Relaxed);
    sleep(Duration::from_secs(10));
    let before = gap.load(Relaxed);
    println!("5 ms loop, 10 s without a change: longest gap {:.1} ms", before as f64 / 1000.0);
    if !real_time {
        println!("no real-time priority for the loop (needs sudo and chrt), so its gaps don't count");
    }

    let mut bad = 0;
    let mut idle = 0;
    println!("round  to  command_ms  under_ms  gap_ms  end_W  cpu_max_kHz  result");
    'rounds: for n in 1..=a.rounds {
        for to in [a.high, a.low] {
            gap.store(0, Relaxed);
            let c = change(&a, &dir, to);
            let gap_us = gap.load(Relaxed);
            let mut why = Vec::new();
            if !c.ok { why.push("command failed") }
            if c.asked { why.push("asks for a restart") }
            if c.back != Some(to) { why.push("wrong mode read back") }
            if gap_us >= GAP_US { why.push("loop paused too long") }
            if c.unread > 0 { why.push("power not readable") }
            if to == a.low && !c.under_ms.is_some_and(|t| t <= DROP_MS) { why.push("power too high") }
            // Without a real load above the limit the time proves nothing.
            if to == a.high && !(c.last_w > a.limit_w) { idle += 1 }
            let under = if to == a.low { c.under_ms.map_or("never".into(), |t| t.to_string()) } else { "-".into() };
            println!(
                "{n:5} {to:3} {:11} {under:>9} {:7.1} {:6.1}  {:>11}  {}",
                c.took_ms, gap_us as f64 / 1000.0, c.last_w, c.cpu,
                if why.is_empty() { "ok".into() } else { why.join(", ") }
            );
            bad += u32::from(!why.is_empty());
            if c.asked {
                println!("stopped: this pair of modes needs a restart");
                break 'rounds;
            }
        }
    }
    stop.store(true, Relaxed);

    let (ok, text) = tool(&a, &["-m", &first.to_string()]);
    let restored = ok && mode_now(&a) == Some(first);
    println!("first mode {first} {}", if restored { "set again" } else { "NOT set again, check by hand" });
    if !restored {
        println!("{}", text.trim());
    }
    println!("slowed down {} times so far", throttles());
    if idle > 0 {
        println!("{idle} rounds had no load over {} W in the high mode, so their times prove nothing", a.limit_w);
    }
    let pass = bad == 0 && idle == 0 && restored && real_time && before < GAP_US;
    println!("{}", if pass { "PASSED" } else { "NOT PASSED" });
    process::exit(i32::from(!pass));
}
