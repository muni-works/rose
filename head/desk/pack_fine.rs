// 1 mm resolution check of top internal layouts around centered EduLite 05 and RS00 yaw motors.

const Z0: f64 = 8.0;
const TAN22: f64 = 0.4040262258351568;

#[derive(Clone, Copy, Debug)]
struct B {
    lo: [f64; 3],
    hi: [f64; 3],
}
impl B {
    fn new(lo: [f64; 3], hi: [f64; 3]) -> Self { Self { lo, hi } }
    fn overlaps(&self, o: &B, pad: f64) -> bool {
        (0..3).all(|k| self.lo[k] - pad < o.hi[k] && self.hi[k] + pad > o.lo[k])
    }
    fn hits_cyl_z(&self, cx: f64, cy: f64, r: f64, z0: f64, z1: f64, pad: f64) -> bool {
        if self.hi[2] + pad <= z0 || self.lo[2] - pad >= z1 { return false; }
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
        let nums: Vec<f64> = rest[j..j + k].split_whitespace().map(|s| s.parse().unwrap()).collect();
        let t = ((z - Z0) / 148.6).clamp(0., 1.);
        let iz = z - 2.4 * t * t;
        let ring: Vec<[f64; 2]> = nums.chunks_exact(2).map(|c| [-14. + (c[0] + 14.) * 0.96, c[1] * 0.955]).collect();
        out.push((iz, ring));
        rest = &rest[j + k..];
    }
    out
}

fn point_margin(rings: &[(f64, Vec<[f64; 2]>)], p: [f64; 3]) -> f64 {
    let jaw_d = (p[2] + TAN22 * p[0] - 15.353) / (1.0 + TAN22 * TAN22).sqrt();
    if jaw_d < 0. { return jaw_d; }
    let z_max = rings.last().unwrap().0;
    if p[2] > z_max || p[2] < rings[0].0 { return (z_max - p[2]).min(p[2] - rings[0].0); }
    let idx = rings.partition_point(|r| r.0 < p[2]).clamp(1, rings.len() - 1);
    let (z0, r0) = &rings[idx - 1];
    let (z1, r1) = &rings[idx];
    let s = ((p[2] - z0) / (z1 - z0)).clamp(0., 1.);
    let mut d_edge = f64::INFINITY;
    let n = r0.len();
    for i in 0..n {
        let j = (i + 1) % n;
        let p0 = [r0[i][0] + s * (r1[i][0] - r0[i][0]), r0[i][1] + s * (r1[i][1] - r0[i][1])];
        let p1 = [r0[j][0] + s * (r1[j][0] - r0[j][0]), r0[j][1] + s * (r1[j][1] - r0[j][1])];
        let ux = p1[0] - p0[0];
        let uy = p1[1] - p0[1];
        let len = ux.hypot(uy);
        if len > 1e-6 {
            let d = (ux * (p[1] - p0[1]) - uy * (p[0] - p0[0])) / len;
            if d < d_edge { d_edge = d; }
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

fn solve_for(rings: &[(f64, Vec<[f64; 2]>)], label: &str, r_yaw: f64, z0_yaw: f64, z1_yaw: f64) {
    println!("\n=== {label} (r={r_yaw}, z={z0_yaw}..{z1_yaw}) ===");
    let eyes = [
        B::new([29.5, -30., 80.], [39.5, -14., 96.]),
        B::new([29.5, 14., 80.], [39.5, 30., 96.]),
    ];

    // 1) L-stack: pack vertical in occiput (centered y=0), nogn horizontal above both
    for &(pname, px, py, pz) in &[("26x72x66", 26., 72., 66.), ("26x66x72", 26., 66., 72.)] {
        let mut best_p: Option<(f64, B)> = None;
        for x0 in -64..=-40 {
            for z0 in 34..=56 {
                let b = B::new([x0 as f64, -py / 2., z0 as f64], [x0 as f64 + px, py / 2., z0 as f64 + pz]);
                if b.hits_cyl_z(4., 0., r_yaw, z0_yaw, z1_yaw, 1.0) { continue; }
                let m = box_margin(rings, &b);
                if best_p.map_or(true, |(bm, _)| m > bm) { best_p = Some((m, b)); }
            }
        }
        // Joint optimize with nogn flat above pack & yaw
        let mut best_joint: Option<(f64, B, B, B)> = None;
        for x0 in -62..=-42 {
            for z0 in 34..=50 {
                let pb = B::new([x0 as f64, -py / 2., z0 as f64], [x0 as f64 + px, py / 2., z0 as f64 + pz]);
                if pb.hits_cyl_z(4., 0., r_yaw, z0_yaw, z1_yaw, 1.0) { continue; }
                let pm = box_margin(rings, &pb);
                if pm < -1.0 { continue; }
                let z_min_nogn = (pb.hi[2] + 1.5).max(z1_yaw + 1.5).ceil() as i32;
                for nx0 in -64..=-44 {
                    for nz0 in z_min_nogn..=(z_min_nogn + 8) {
                        let nb = B::new([nx0 as f64, -28., nz0 as f64], [nx0 as f64 + 85., 28., nz0 as f64 + 15.2]);
                        let cb = B::new([nx0 as f64 + 7.5, -22.5, nz0 as f64 + 15.2], [nx0 as f64 + 77.5, 22.5, nz0 as f64 + 30.0]);
                        if eyes.iter().any(|e| nb.overlaps(e, 1.0) || cb.overlaps(e, 1.0)) { continue; }
                        let nm = box_margin(rings, &nb).min(box_margin(rings, &cb));
                        let jm = pm.min(nm);
                        if best_joint.map_or(true, |(bm, _, _, _)| jm > bm) {
                            best_joint = Some((jm, pb, nb, cb));
                        }
                    }
                }
            }
        }
        if let Some((m, pb, nb, cb)) = best_joint {
            println!("  L-stack ({pname} + nogn flat85X coolUp): min_wall={m:5.2} mm");
            println!("    pack=[{:.0}..{:.0}, {:.0}..{:.0}, {:.0}..{:.0}] (m={:.2})", pb.lo[0], pb.hi[0], pb.lo[1], pb.hi[1], pb.lo[2], pb.hi[2], box_margin(rings, &pb));
            println!("    nogn=[{:.0}..{:.0}, {:.0}..{:.0}, {:.0}..{:.0}] (m={:.2})  cool=[{:.0}..{:.0}, {:.0}..{:.0}, {:.0}..{:.0}] (m={:.2})",
                nb.lo[0], nb.hi[0], nb.lo[1], nb.hi[1], nb.lo[2], nb.hi[2], box_margin(rings, &nb),
                cb.lo[0], cb.hi[0], cb.lo[1], cb.hi[1], cb.lo[2], cb.hi[2], box_margin(rings, &cb));
        } else if let Some((pm, pb)) = best_p {
            println!("  L-stack ({pname}): no joint fit (best pack alone m={pm:.2} at x={:.0}..{:.0} z={:.0}..{:.0})", pb.lo[0], pb.hi[0], pb.lo[2], pb.hi[2]);
        }
    }

    // 2) Horizontal pancake stack: pack flat above yaw, nogn flat above pack (cooler up)
    let mut best_pan: Option<(f64, B, B, B)> = None;
    for px0 in -56..=-40 {
        for pz0 in ((z1_yaw + 1.5).ceil() as i32)..=((z1_yaw + 8.0) as i32) {
            let pb = B::new([px0 as f64, -33., pz0 as f64], [px0 as f64 + 72., 33., pz0 as f64 + 26.]);
            if eyes.iter().any(|e| pb.overlaps(e, 1.0)) { continue; }
            let pm = box_margin(rings, &pb);
            let nz0 = pz0 + 27;
            for nx0 in -60..=-44 {
                let nb = B::new([nx0 as f64, -28., nz0 as f64], [nx0 as f64 + 85., 28., nz0 as f64 + 15.2]);
                let cb = B::new([nx0 as f64 + 7.5, -22.5, nz0 as f64 + 15.2], [nx0 as f64 + 77.5, 22.5, nz0 as f64 + 30.0]);
                if eyes.iter().any(|e| nb.overlaps(e, 1.0) || cb.overlaps(e, 1.0)) { continue; }
                let nm = box_margin(rings, &nb).min(box_margin(rings, &cb));
                let jm = pm.min(nm);
                if best_pan.map_or(true, |(bm, _, _, _)| jm > bm) {
                    best_pan = Some((jm, pb, nb, cb));
                }
            }
        }
    }
    if let Some((m, pb, nb, cb)) = best_pan {
        println!("  Pancake (pack flat + nogn flat coolUp): min_wall={m:5.2} mm");
        println!("    pack=[{:.0}..{:.0}, {:.0}..{:.0}, {:.0}..{:.0}] (m={:.2})", pb.lo[0], pb.hi[0], pb.lo[1], pb.hi[1], pb.lo[2], pb.hi[2], box_margin(rings, &pb));
        println!("    nogn=[{:.0}..{:.0}, {:.0}..{:.0}, {:.0}..{:.0}] (m={:.2})  cool=[{:.0}..{:.0}, {:.0}..{:.0}, {:.0}..{:.0}] (m={:.2})",
            nb.lo[0], nb.hi[0], nb.lo[1], nb.hi[1], nb.lo[2], nb.hi[2], box_margin(rings, &nb),
            cb.lo[0], cb.hi[0], cb.lo[1], cb.hi[1], cb.lo[2], cb.hi[2], box_margin(rings, &cb));
    }

    // 3) Reverse pancake: nogn flat above yaw (cooler DOWN into space? or UP), pack flat above nogn
    let mut best_rev: Option<(f64, B, B, B)> = None;
    for nx0 in -60..=-44 {
        for nz0 in ((z1_yaw + 1.5).ceil() as i32)..=((z1_yaw + 6.0) as i32) {
            let nb = B::new([nx0 as f64, -28., nz0 as f64], [nx0 as f64 + 85., 28., nz0 as f64 + 15.2]);
            let cb = B::new([nx0 as f64 + 7.5, -22.5, nz0 as f64 + 15.2], [nx0 as f64 + 77.5, 22.5, nz0 as f64 + 30.0]);
            if eyes.iter().any(|e| nb.overlaps(e, 1.0) || cb.overlaps(e, 1.0)) { continue; }
            let nm = box_margin(rings, &nb).min(box_margin(rings, &cb));
            let pz0 = nz0 + 31;
            for px0 in -56..=-40 {
                let pb = B::new([px0 as f64, -33., pz0 as f64], [px0 as f64 + 72., 33., pz0 as f64 + 26.]);
                let pm = box_margin(rings, &pb);
                let jm = pm.min(nm);
                if best_rev.map_or(true, |(bm, _, _, _)| jm > bm) {
                    best_rev = Some((jm, pb, nb, cb));
                }
            }
        }
    }
    if let Some((m, pb, nb, cb)) = best_rev {
        println!("  RevPancake (nogn flat + pack flat on top): min_wall={m:5.2} mm");
        println!("    nogn=[{:.0}..{:.0}, {:.0}..{:.0}, {:.0}..{:.0}] (m={:.2})  cool=[{:.0}..{:.0}, {:.0}..{:.0}, {:.0}..{:.0}] (m={:.2})",
            nb.lo[0], nb.hi[0], nb.lo[1], nb.hi[1], nb.lo[2], nb.hi[2], box_margin(rings, &nb),
            cb.lo[0], cb.hi[0], cb.lo[1], cb.hi[1], cb.lo[2], cb.hi[2], box_margin(rings, &cb));
        println!("    pack=[{:.0}..{:.0}, {:.0}..{:.0}, {:.0}..{:.0}] (m={:.2})", pb.lo[0], pb.hi[0], pb.lo[1], pb.hi[1], pb.lo[2], pb.hi[2], box_margin(rings, &pb));
    }
}

fn main() {
    let rings = load_inner_rings();
    solve_for(&rings, "EduLite 05 yaw z=35..79", 24.0, 35.0, 79.0);
    solve_for(&rings, "EduLite 05 yaw z=39..83", 24.0, 39.0, 83.0);
    solve_for(&rings, "RS00 yaw z=35..86", 28.5, 35.0, 86.0);
    solve_for(&rings, "RS00 yaw z=39..90", 28.5, 39.0, 90.0);
}
