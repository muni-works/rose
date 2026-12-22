// kywy envelope packing check: battery + nerv + brain + neck servo + speaker
// inside the egg ellipsoid with a 3 mm wall. Port of kywy/packing.py.

#[derive(Clone, Copy, Debug)]
struct Box3 {
    ext: [f64; 3],
    at: [f64; 3],
}

const NERV: [f64; 3] = [110.0, 46.0, 8.0];
const BRAIN: [f64; 3] = [100.0, 79.0, 22.0];
const BATT: [f64; 3] = [84.0, 88.0, 37.0];

fn inside(b: &Box3, rx: f64, ry: f64, rz: f64, ox: f64) -> bool {
    const WALL: f64 = 3.0;
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            for sz in [-1.0, 1.0] {
                let c = [
                    b.at[0] + sx * b.ext[0] / 2.0,
                    b.at[1] + sy * b.ext[1] / 2.0,
                    b.at[2] + sz * b.ext[2] / 2.0,
                ];
                let x = (c[0] - ox) / (rx - WALL);
                let y = c[1] / (ry - WALL);
                let z = c[2] / (rz - WALL);
                if x * x + y * y + z * z > 1.0 {
                    return false;
                }
            }
        }
    }
    true
}

fn overlap(a: &Box3, b: &Box3) -> bool {
    (0..3).all(|i| (a.at[i] - b.at[i]).abs() < (a.ext[i] + b.ext[i]) / 2.0)
}

fn check_v(layout: &[(&str, Box3)], rx: f64, ry: f64, rz: f64, ox: f64, verbose: bool) -> bool {
    let mut ok = true;
    for (n, b) in layout {
        if n.starts_with("hip") {
            continue;
        }
        if !inside(b, rx, ry, rz, ox) {
            if verbose { println!("  pokes out: {n}"); }
            ok = false;
        }
    }
    for i in 0..layout.len() {
        for j in i + 1..layout.len() {
            if overlap(&layout[i].1, &layout[j].1) {
                if verbose { println!("  clash: {} x {}", layout[i].0, layout[j].0); }
                ok = false;
            }
        }
    }
    ok
}

fn perms(e: [f64; 3]) -> Vec<[f64; 3]> {
    vec![
        [e[0], e[1], e[2]],
        [e[0], e[2], e[1]],
        [e[1], e[0], e[2]],
        [e[1], e[2], e[0]],
        [e[2], e[0], e[1]],
        [e[2], e[1], e[0]],
    ]
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 11) as f64) / ((1u64 << 53) as f64)
    }
    fn uniform(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.next()
    }
    fn choice<T: Copy>(&mut self, xs: &[T]) -> T {
        xs[(self.next() * xs.len() as f64) as usize % xs.len()]
    }
}

fn check(layout: &[(&str, Box3)], rx: f64, ry: f64, rz: f64, ox: f64) -> bool {
    check_v(layout, rx, ry, rz, ox, true)
}

fn main() {
    let hips = [
        ("hip yaw L", Box3 { ext: [32.0, 32.0, 22.0], at: [-4.0, 34.0, -36.0] }),
        ("hip yaw R", Box3 { ext: [32.0, 32.0, 22.0], at: [-4.0, -34.0, -36.0] }),
    ];
    let rx0 = 110.0;
    let ry0 = 82.0;
    let rz0 = 89.0;
    let ox = -8.0;

    let layout_a = [
        hips[0],
        hips[1],
        ("battery", Box3 { ext: [72.0, 29.0, 78.0], at: [-48.0, 0.0, 2.0] }),
        ("neck servo", Box3 { ext: [40.0, 20.0, 51.0], at: [50.0, 0.0, 16.0] }),
        ("carrier", Box3 { ext: [52.0, 70.0, 5.0], at: [4.0, 0.0, -12.0] }),
        ("cm5", Box3 { ext: [40.0, 55.0, 12.0], at: [4.0, 0.0, -3.5] }),
        ("speaker", Box3 { ext: [28.0, 28.0, 8.0], at: [-48.0, 0.0, 50.0] }),
    ];
    let layout_b = [
        hips[0],
        hips[1],
        ("battery", Box3 { ext: [78.0, 72.0, 29.0], at: [-20.0, 0.0, -8.0] }),
        ("neck servo", Box3 { ext: [40.0, 20.0, 51.0], at: [50.0, 0.0, 16.0] }),
        ("carrier", Box3 { ext: [5.0, 70.0, 52.0], at: [20.0, 0.0, 26.0] }),
        ("cm5", Box3 { ext: [12.0, 55.0, 40.0], at: [9.0, 0.0, 26.0] }),
        ("speaker", Box3 { ext: [28.0, 28.0, 8.0], at: [-50.0, 0.0, 30.0] }),
    ];

    for (name, layout) in [
        ("A battery vertical back, boards across front-low", &layout_a),
        ("B battery flat on top of hips, boards vertical behind neck", &layout_b),
    ] {
        println!("{name}");
        if check(layout, rx0, ry0, rz0, ox) {
            println!("  OK");
        }
    }

    let mut rng = Rng(1);
    let mut found = false;
    for _ in 0..60000 {
        let ps = perms(NERV);
        let pb = perms(BRAIN);
        let pg = perms(BATT);
        let ce = rng.choice(&ps);
        let cm = rng.choice(&pb);
        let cp = [
            rng.uniform(-60.0, 40.0),
            0.0,
            rng.uniform(-25.0, 50.0),
        ];
        let mut layout = vec![
            hips[0],
            hips[1],
            (
                "neck servo",
                Box3 {
                    ext: [40.0, 20.0, 51.0],
                    at: [rng.uniform(30.0, 60.0), 0.0, rng.uniform(0.0, 25.0)],
                },
            ),
            (
                "battery",
                Box3 {
                    ext: rng.choice(&pg),
                    at: [
                        rng.uniform(-60.0, 20.0),
                        0.0,
                        rng.uniform(-30.0, 40.0),
                    ],
                },
            ),
            ("carrier", Box3 { ext: ce, at: cp }),
        ];
        let axis = if ce[0] <= ce[1] && ce[0] <= ce[2] {
            0
        } else if ce[1] <= ce[2] {
            1
        } else {
            2
        };
        let mut off = [0.0; 3];
        off[axis] = (ce[axis] + cm[axis]) / 2.0;
        layout.push((
            "cm5",
            Box3 {
                ext: cm,
                at: [cp[0] + off[0], cp[1] + off[1], cp[2] + off[2]],
            },
        ));
        layout.push((
            "speaker",
            Box3 {
                ext: [28.0, 28.0, 8.0],
                at: [
                    rng.uniform(-70.0, 40.0),
                    0.0,
                    rng.uniform(-20.0, 55.0),
                ],
            },
        ));
        // Silence per-iteration diagnostics.
        if check_v(&layout, 110.0, 82.0, 89.0, ox, false) {
            found = true;
            println!("scale 1.0 fits");
            for (k, v) in &layout {
                println!(
                    "   {k} {:?} ({}, {}, {})",
                    v.ext,
                    v.at[0].round(),
                    v.at[1].round(),
                    v.at[2].round()
                );
            }
            break;
        }
    }
    if !found {
        println!("scale 1.0 no fit found");
    }

    let chosen = [
        hips[0],
        hips[1],
        ("neck servo", Box3 { ext: [40.0, 20.0, 51.0], at: [58.0, 0.0, 19.0] }),
        ("battery", Box3 { ext: [88.0, 84.0, 37.0], at: [-11.0, 0.0, 24.0] }),
        ("carrier", Box3 { ext: [110.0, 46.0, 8.0], at: [-28.0, 0.0, -21.0] }),
        ("cm5", Box3 { ext: [100.0, 79.0, 22.0], at: [-28.0, 0.0, -6.0] }),
        ("speaker", Box3 { ext: [28.0, 28.0, 8.0], at: [-48.0, 0.0, 51.0] }),
        // PROVISIONAL: USB-C receptacle on its own small board, behind the belly slot (loon/fab.loon USB_Z).
        ("usb-c", Box3 { ext: [20.0, 18.0, 10.0], at: [-82.0, 0.0, -45.0] }),
    ];
    println!(
        "chosen layout: {}",
        if check(&chosen, 110.0, 82.0, 89.0, ox) {
            "OK"
        } else {
            "FAILS"
        }
    );
}
