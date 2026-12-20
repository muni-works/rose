// Searches valid non-overlapping 3D internal layouts of (smart pack + nogn/cooler)
// inside the actual skul v3 inner lining around a centered yaw actuator (EduLite 05 or RS00)
// and eyes, reporting exact shell margins and component clearances.

const Z0: f64 = 8.0;
const TAN22: f64 = 0.4040262258351568;

#[derive(Clone, Copy, Debug)]
struct B {
    lo: [f64; 3],
    hi: [f64; 3],
}

impl B {
    fn new(lo: [f64; 3], hi: [f64; 3]) -> Self {
        Self { lo, hi }
    }
    fn overlaps(&self, o: &B, pad: f64) -> bool {
        (0..3).all(|k| self.lo[k] - pad < o.hi[k] && self.hi[k] + pad > o.lo[k])
    }
    fn hits_cyl_z(&self, cx: f64, cy: f64, r: f64, z0: f64, z1: f64, pad: f64) -> bool {
        if self.hi[2] + pad <= z0 || self.lo[2] - pad >= z1 {
            return false;
        }
        let x = cx.clamp(self.lo[0], self.hi[0]);
        let y = cy.clamp(self.lo[1], self.hi[1]);
        (x - cx).hypot(y - cy) < r + pad
    }
}

fn load_inner_rings() -> Vec<(f64, Vec<[f64; 2]>)> {
    let text = include_str!("skul3_loft.loon");
    let mut out = vec![];
    let mut rest = text;
    while let Some(i) = rest.find("sketch 0 0 ") {
        rest = &rest[i + 11..];
        let z: f64 = rest[..rest.find(' ').unwrap()].parse().unwrap();
        let j = rest.find("polygon #[").unwrap() + 10;
        let k = rest[j..].find(']').unwrap();
        let nums: Vec<f64> = rest[j..j + k]
            .split_whitespace()
            .map(|s| s.parse().unwrap())
            .collect();
        let t = ((z - Z0) / 148.6).clamp(0., 1.);
        let iz = z - 2.4 * t * t;
        let ring: Vec<[f64; 2]> = nums
            .chunks_exact(2)
            .map(|c| [-14. + (c[0] + 14.) * 0.96, c[1] * 0.955])
            .collect();
        out.push((iz, ring));
        rest = &rest[j + k..];
    }
    out
}

fn point_margin(rings: &[(f64, Vec<[f64; 2]>)], p: [f64; 3]) -> f64 {
    // Check jaw plane (p[2] + TAN22 * p[0] - 15.353 > 0)
    let jaw_d = (p[2] + TAN22 * p[0] - 15.353) / (1.0 + TAN22 * TAN22).sqrt();
    if jaw_d < 0. {
        return jaw_d;
    }
    let z_max = rings.last().unwrap().0;
    if p[2] > z_max || p[2] < rings[0].0 {
        return (z_max - p[2]).min(p[2] - rings[0].0);
    }
    // Interpolate between bracketing rings
    let idx = rings.partition_point(|r| r.0 < p[2]).clamp(1, rings.len() - 1);
    let (z0, r0) = &rings[idx - 1];
    let (z1, r1) = &rings[idx];
    let s = ((p[2] - z0) / (z1 - z0)).clamp(0., 1.);
    let mut d_edge = f64::INFINITY;
    let n = r0.len();
    for i in 0..n {
        let j = (i + 1) % n;
        let p0 = [
            r0[i][0] + s * (r1[i][0] - r0[i][0]),
            r0[i][1] + s * (r1[i][1] - r0[i][1]),
        ];
        let p1 = [
            r0[j][0] + s * (r1[j][0] - r0[j][0]),
            r0[j][1] + s * (r1[j][1] - r0[j][1]),
        ];
        let ux = p1[0] - p0[0];
        let uy = p1[1] - p0[1];
        let len = ux.hypot(uy);
        if len > 1e-6 {
            let d = (ux * (p[1] - p0[1]) - uy * (p[0] - p0[0])) / len;
            if d < d_edge {
                d_edge = d;
            }
        }
    }
    d_edge.min(jaw_d).min(z_max - p[2])
}

fn box_margin(rings: &[(f64, Vec<[f64; 2]>)], b: &B) -> f64 {
    let mut m = f64::INFINITY;
    for &x in &[b.lo[0], b.hi[0]] {
        for &y in &[b.lo[1], b.hi[1]] {
            for &z in &[b.lo[2], b.hi[2]] {
                m = m.min(point_margin(rings, [x, y, z]));
            }
        }
    }
    m
}

// Rotated box around Y axis (pitch angle theta in radians) centered at c
fn rot_box_margin(rings: &[(f64, Vec<[f64; 2]>)], c: [f64; 3], half: [f64; 3], deg: f64) -> f64 {
    let th = deg.to_radians();
    let (sn, cs) = th.sin_cos();
    let mut m = f64::INFINITY;
    for &sx in &[-1., 1.] {
        for &sy in &[-1., 1.] {
            for &sz in &[-1., 1.] {
                let lx = sx * half[0];
                let ly = sy * half[1];
                let lz = sz * half[2];
                let p = [
                    c[0] + lx * cs + lz * sn,
                    c[1] + ly,
                    c[2] - lx * sn + lz * cs,
                ];
                m = m.min(point_margin(rings, p));
            }
        }
    }
    m
}

fn test_yaw(rings: &[(f64, Vec<[f64; 2]>)], name: &str, r_yaw: f64, z0_yaw: f64, z1_yaw: f64) {
    println!("\n=== {name} (r={r_yaw}, z={z0_yaw}..{z1_yaw}) ===");
    let eyes = [
        B::new([29.5, -30., 80.], [39.5, -14., 96.]),
        B::new([29.5, 14., 80.], [39.5, 30., 96.]),
    ];

    // All 6 axis-aligned orientations of pack (72, 66, 26)
    let pack_orients = [
        ("72x66x26 (flat Z=26)", [72., 66., 26.]),
        ("66x72x26 (flat Z=26)", [66., 72., 26.]),
        ("26x66x72 (vert X=26)", [26., 66., 72.]),
        ("26x72x66 (vert X=26)", [26., 72., 66.]),
        ("72x26x66 (side Y=26)", [72., 26., 66.]),
        ("66x26x72 (side Y=26)", [66., 26., 72.]),
    ];

    // Key orientations of nogn (85x56 PCB + 70x45 cooler; 15.2 + 14.8 = 30 thick)
    // Represent as (pcb_dims, cooler_dims, cooler_offset_from_pcb_lo, label)
    let nogn_orients: Vec<(&str, [f64; 3], [f64; 3], [f64; 3])> = vec![
        ("flat85X_56Y_coolUp", [85., 56., 15.2], [70., 45., 14.8], [7.5, 5.5, 15.2]),
        ("flat85X_56Y_coolDn", [85., 56., 15.2], [70., 45., 14.8], [7.5, 5.5, -14.8]),
        ("flat56X_85Y_coolUp", [56., 85., 15.2], [45., 70., 14.8], [5.5, 7.5, 15.2]),
        ("flat56X_85Y_coolDn", [56., 85., 15.2], [45., 70., 14.8], [5.5, 7.5, -14.8]),
        ("vertX30_56Y_85Z_coolBack", [15.2, 56., 85.], [14.8, 45., 70.], [-14.8, 5.5, 7.5]),
        ("vertX30_56Y_85Z_coolFwd", [15.2, 56., 85.], [14.8, 45., 70.], [15.2, 5.5, 7.5]),
        ("vertX30_85Y_56Z_coolBack", [15.2, 85., 56.], [14.8, 70., 45.], [-14.8, 7.5, 5.5]),
        ("side85X_Y30_56Z_coolPosY", [85., 15.2, 56.], [70., 14.8, 45.], [7.5, 15.2, 5.5]),
        ("side56X_Y30_85Z_coolPosY", [56., 15.2, 85.], [45., 14.8, 70.], [5.5, 15.2, 7.5]),
    ];

    // Collect valid pack candidates (margin >= 1.0, clear of yaw & eyes by 1.5 mm)
    let mut valid_packs = vec![];
    for &(pname, pd) in &pack_orients {
        let mut best: Option<(f64, B)> = None;
        for ix in -35..=15 {
            let cx = ix as f64 * 2.;
            for iy in -18_i32..=18 {
                let cy = iy as f64 * 2.;
                for iz in 25..=68 {
                    let cz = iz as f64 * 2.;
                    let b = B::new(
                        [cx - pd[0] / 2., cy - pd[1] / 2., cz - pd[2] / 2.],
                        [cx + pd[0] / 2., cy + pd[1] / 2., cz + pd[2] / 2.],
                    );
                    if b.hits_cyl_z(4., 0., r_yaw, z0_yaw, z1_yaw, 0.5) {
                        continue;
                    }
                    if eyes.iter().any(|e| b.overlaps(e, 0.5)) {
                        continue;
                    }
                    let m = box_margin(rings, &b);
                    if m >= -2.0 {
                        if best.map_or(true, |(bm, _)| m > bm) {
                            best = Some((m, b));
                        }
                        if m >= -1.5 && ix % 2 == 0 && iz % 2 == 0 && iy % 2 == 0 {
                            valid_packs.push((pname, m, b));
                        }
                    }
                }
            }
        }
        if let Some((m, b)) = best {
            println!("  pack {pname:22}: best margin={m:5.2} mm at x={:.0}..{:.0} y={:.0}..{:.0} z={:.0}..{:.0}",
                b.lo[0], b.hi[0], b.lo[1], b.hi[1], b.lo[2], b.hi[2]);
        }
    }

    // Collect valid nogn candidates
    let mut valid_nogns = vec![];
    for &(nname, pdim, cdim, coff) in &nogn_orients {
        let mut best: Option<(f64, B, B)> = None;
        for ix in -35..=15 {
            let cx = ix as f64 * 2.;
            for iy in -18_i32..=18 {
                let cy = iy as f64 * 2.;
                for iz in 25..=68 {
                    let cz = iz as f64 * 2.;
                    let pb = B::new(
                        [cx - pdim[0] / 2., cy - pdim[1] / 2., cz - pdim[2] / 2.],
                        [cx + pdim[0] / 2., cy + pdim[1] / 2., cz + pdim[2] / 2.],
                    );
                    let cb = B::new(
                        [pb.lo[0] + coff[0], pb.lo[1] + coff[1], pb.lo[2] + coff[2]],
                        [
                            pb.lo[0] + coff[0] + cdim[0],
                            pb.lo[1] + coff[1] + cdim[1],
                            pb.lo[2] + coff[2] + cdim[2],
                        ],
                    );
                    if pb.hits_cyl_z(4., 0., r_yaw, z0_yaw, z1_yaw, 0.5)
                        || cb.hits_cyl_z(4., 0., r_yaw, z0_yaw, z1_yaw, 0.5)
                    {
                        continue;
                    }
                    if eyes.iter().any(|e| pb.overlaps(e, 0.5) || cb.overlaps(e, 0.5)) {
                        continue;
                    }
                    let m = box_margin(rings, &pb).min(box_margin(rings, &cb));
                    if m >= -2.0 {
                        if best.map_or(true, |(bm, _, _)| m > bm) {
                            best = Some((m, pb, cb));
                        }
                        if m >= -1.5 && ix % 2 == 0 && iz % 2 == 0 && iy % 2 == 0 {
                            valid_nogns.push((nname, m, pb, cb));
                        }
                    }
                }
            }
        }
        if let Some((m, pb, cb)) = best {
            println!("  nogn {nname:24}: best margin={m:5.2} mm pcb=[{:.0}..{:.0}, {:.0}..{:.0}, {:.0}..{:.0}] cool=[{:.0}..{:.0}, {:.0}..{:.0}, {:.0}..{:.0}]",
                pb.lo[0], pb.hi[0], pb.lo[1], pb.hi[1], pb.lo[2], pb.hi[2],
                cb.lo[0], cb.hi[0], cb.lo[1], cb.hi[1], cb.lo[2], cb.hi[2]);
        }
    }

    // Find best non-overlapping pairs!
    println!("  --- Joint non-overlapping pairs (pack + nogn + yaw + eyes, pad>=0.5mm) ---");
    let mut best_by_combo: std::collections::BTreeMap<(&str, &str), (f64, B, B, B)> =
        std::collections::BTreeMap::new();
    for &(pname, pm, pb) in &valid_packs {
        for &(nname, nm, nb, cb) in &valid_nogns {
            if pb.overlaps(&nb, 0.5) || pb.overlaps(&cb, 0.5) {
                continue;
            }
            let m = pm.min(nm);
            let e = best_by_combo.entry((pname, nname)).or_insert((-99., pb, nb, cb));
            if m > e.0 {
                *e = (m, pb, nb, cb);
            }
        }
    }
    let mut ranked: Vec<_> = best_by_combo.into_iter().collect();
    ranked.sort_by(|a, b| b.1 .0.partial_cmp(&a.1 .0).unwrap());
    for ((pname, nname), (m, pb, nb, cb)) in ranked.iter().take(12) {
        println!(
            "  PAIR min_wall={m:4.2}mm | pack({pname})=[{:.0}..{:.0},{:.0}..{:.0},{:.0}..{:.0}] + nogn({nname})=[{:.0}..{:.0},{:.0}..{:.0},{:.0}..{:.0}] cool=[{:.0}..{:.0},{:.0}..{:.0},{:.0}..{:.0}]",
            pb.lo[0], pb.hi[0], pb.lo[1], pb.hi[1], pb.lo[2], pb.hi[2],
            nb.lo[0], nb.hi[0], nb.lo[1], nb.hi[1], nb.lo[2], nb.hi[2],
            cb.lo[0], cb.hi[0], cb.lo[1], cb.hi[1], cb.lo[2], cb.hi[2]
        );
    }
}

fn main() {
    let rings = load_inner_rings();
    test_yaw(&rings, "EduLite 05 yaw on z=35..79", 24.0, 35.0, 79.0);
    test_yaw(&rings, "EduLite 05 yaw on z=39..83", 24.0, 39.0, 83.0);
    test_yaw(&rings, "RS00 yaw on z=35..86", 28.5, 35.0, 86.0);
    test_yaw(&rings, "RS00 yaw on z=39..90", 28.5, 39.0, 90.0);
    let _ = rot_box_margin;
}
