use std::fs;
use std::io::Write;

const SCALE: f64 = 1.45;
const NECK_X: f64 = 4.0;

fn parse_skul3_loft(src: &str) -> Vec<(f64, Vec<(f64, f64)>)> {
    let mut rings = Vec::new();
    let mut pos = 0;
    while let Some(idx) = src[pos..].find("[sketch 0 0 ") {
        let s = pos + idx + "[sketch 0 0 ".len();
        let z_end = src[s..].find(' ').expect("z end");
        let z: f64 = src[s..s + z_end].parse().expect("parse z");
        let p_off = src[s..].find("[polygon #[").expect("polygon start");
        let p_start = s + p_off + "[polygon #[".len();
        let p_end = p_start + src[p_start..].find("]]").expect("polygon end");
        let nums: Vec<f64> = src[p_start..p_end]
            .split_whitespace()
            .map(|t| t.parse::<f64>().expect("parse coord"))
            .collect();
        assert!(nums.len() % 2 == 0 && !nums.is_empty());
        let pts: Vec<(f64, f64)> = nums.chunks_exact(2).map(|c| (c[0], c[1])).collect();
        rings.push((z, pts));
        pos = p_end;
    }
    rings
}

fn write_loon(path: &str, rings: &[(f64, Vec<(f64, f64)>)]) {
    let mut out = String::with_capacity(70_000);
    out.push_str("[loft #[");
    for (i, (z, pts)) in rings.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        out.push_str(&format!("[sketch 0 0 {:.3} 1 0 0 0 1 0 #[[polygon #[", z));
        for (j, (x, y)) in pts.iter().enumerate() {
            if j > 0 {
                out.push(' ');
            }
            out.push_str(&format!("{:.3} {:.3}", x, y));
        }
        out.push_str("]]]]");
    }
    out.push_str("]]\n");
    fs::write(path, out).expect("write loon");
}

fn write_stl(path: &str, rings: &[(f64, Vec<(f64, f64)>)]) {
    let mut tris: Vec<([f32; 3], [f32; 3], [f32; 3])> = Vec::new();
    let n = rings[0].1.len();
    for r in 0..rings.len() - 1 {
        let (z0, ref p0) = rings[r];
        let (z1, ref p1) = rings[r + 1];
        for i in 0..n {
            let j = (i + 1) % n;
            let v00 = [p0[i].0 as f32, p0[i].1 as f32, z0 as f32];
            let v01 = [p0[j].0 as f32, p0[j].1 as f32, z0 as f32];
            let v10 = [p1[i].0 as f32, p1[i].1 as f32, z1 as f32];
            let v11 = [p1[j].0 as f32, p1[j].1 as f32, z1 as f32];
            tris.push((v00, v01, v11));
            tris.push((v00, v11, v10));
        }
    }
    // Cap bottom and top rings
    for &(ring_idx, flip) in &[(0usize, true), (rings.len() - 1, false)] {
        let (z, ref pts) = rings[ring_idx];
        let cx = (pts.iter().map(|p| p.0).sum::<f64>() / pts.len() as f64) as f32;
        let cy = (pts.iter().map(|p| p.1).sum::<f64>() / pts.len() as f64) as f32;
        let c = [cx, cy, z as f32];
        for i in 0..n {
            let j = (i + 1) % n;
            let a = [pts[i].0 as f32, pts[i].1 as f32, z as f32];
            let b = [pts[j].0 as f32, pts[j].1 as f32, z as f32];
            if flip {
                tris.push((c, b, a));
            } else {
                tris.push((c, a, b));
            }
        }
    }

    let mut f = fs::File::create(path).expect("create stl");
    let mut header = [0u8; 80];
    let tag = b"skul3_full_loft 1.45x humanoid scale (mm)";
    header[..tag.len()].copy_from_slice(tag);
    f.write_all(&header).unwrap();
    f.write_all(&(tris.len() as u32).to_le_bytes()).unwrap();
    for (a, b, c) in tris {
        let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let mut nx = u[1] * v[2] - u[2] * v[1];
        let mut ny = u[2] * v[0] - u[0] * v[2];
        let mut nz = u[0] * v[1] - u[1] * v[0];
        let len = (nx * nx + ny * ny + nz * nz).sqrt();
        if len > 1e-9 {
            nx /= len;
            ny /= len;
            nz /= len;
        }
        for val in [nx, ny, nz, a[0], a[1], a[2], b[0], b[1], b[2], c[0], c[1], c[2]] {
            f.write_all(&val.to_le_bytes()).unwrap();
        }
        f.write_all(&0u16.to_le_bytes()).unwrap();
    }
}

fn main() {
    let src = fs::read_to_string("head/desk/skul3_loft.loon").expect("read skul3_loft.loon");
    let desk_rings = parse_skul3_loft(&src);
    let full_rings: Vec<(f64, Vec<(f64, f64)>)> = desk_rings
        .iter()
        .map(|(z, pts)| {
            let nz = z * SCALE;
            let npts = pts
                .iter()
                .map(|&(x, y)| (NECK_X + (x - NECK_X) * SCALE, y * SCALE))
                .collect();
            (nz, npts)
        })
        .collect();

    let (mut min_x, mut max_x) = (f64::INFINITY, f64::NEG_INFINITY);
    let (mut min_y, mut max_y) = (f64::INFINITY, f64::NEG_INFINITY);
    let (mut min_z, mut max_z) = (f64::INFINITY, f64::NEG_INFINITY);
    for (z, pts) in &full_rings {
        min_z = min_z.min(*z);
        max_z = max_z.max(*z);
        for &(x, y) in pts {
            min_x = min_x.min(x);
            max_x = max_x.max(x);
            min_y = min_y.min(y);
            max_y = max_y.max(y);
        }
    }

    write_loon("head/desk/skul3_full_loft.loon", &full_rings);
    fs::create_dir_all("/tmp/skul-full").unwrap();
    write_stl("/tmp/skul-full/skul3_full_loft.stl", &full_rings);

    println!(
        "rings={} pts/ring={}",
        full_rings.len(),
        full_rings[0].1.len()
    );
    println!(
        "X: [{:.2} .. {:.2}] (D = {:.2} mm)",
        min_x,
        max_x,
        max_x - min_x
    );
    println!(
        "Y: [{:.2} .. {:.2}] (W = {:.2} mm)",
        min_y,
        max_y,
        max_y - min_y
    );
    println!(
        "Z: [{:.2} .. {:.2}] (H = {:.2} mm)",
        min_z,
        max_z,
        max_z - min_z
    );
}
