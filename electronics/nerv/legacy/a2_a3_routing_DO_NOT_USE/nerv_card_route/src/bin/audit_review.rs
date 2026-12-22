use std::collections::HashMap;
use std::fs;

fn main() {
    let text = fs::read_to_string("<rose>/electronics/nerv/place/nerv_card_fin.kicad_pcb").unwrap();
    let mut nets: HashMap<usize, String> = HashMap::new();
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with("(net ") && t.ends_with(')') {
            let parts: Vec<&str> = t[5..t.len()-1].splitn(2, ' ').collect();
            if parts.len() == 2 {
                if let Ok(id) = parts[0].parse::<usize>() {
                    nets.insert(id, parts[1].trim_matches('"').to_string());
                }
            }
        }
    }

    // Parse blocks of (via ...), (segment ...), and (footprint ...)
    let bytes = text.as_bytes();
    let mut i = 0;
    struct Via { x: f64, y: f64, size: f64, drill: f64, net: usize }
    let mut vias: Vec<Via> = Vec::new();
    let mut seg_stats: HashMap<String, (usize, f64, f64)> = HashMap::new();

    fn find_block_end(b: &[u8], start: usize) -> usize {
        let mut depth = 0i32;
        let mut in_str = false;
        let mut j = start;
        while j < b.len() {
            match b[j] {
                b'"' => in_str = !in_str,
                b'(' if !in_str => depth += 1,
                b')' if !in_str => {
                    depth -= 1;
                    if depth == 0 { return j + 1; }
                }
                _ => {}
            }
            j += 1;
        }
        b.len()
    }
    fn get_val<'a>(blk: &'a str, key: &str) -> Option<&'a str> {
        let idx = blk.find(key)?;
        let rest = &blk[idx + key.len()..];
        let end = rest.find(')')?;
        Some(&rest[..end])
    }

    while i < bytes.len() {
        if bytes[i] == b'(' {
            let rest = &text[i..];
            if rest.starts_with("(via\n") || rest.starts_with("(via ") {
                let end = find_block_end(bytes, i);
                let blk = &text[i..end];
                if let (Some(at), Some(sz), Some(dr), Some(nt)) = (get_val(blk, "(at "), get_val(blk, "(size "), get_val(blk, "(drill "), get_val(blk, "(net ")) {
                    let xy: Vec<f64> = at.split_whitespace().filter_map(|s| s.parse().ok()).collect();
                    if xy.len() >= 2 {
                        vias.push(Via {
                            x: xy[0], y: xy[1],
                            size: sz.trim().parse().unwrap_or(0.35),
                            drill: dr.trim().parse().unwrap_or(0.15),
                            net: nt.trim().parse().unwrap_or(0),
                        });
                    }
                }
                i = end;
                continue;
            } else if rest.starts_with("(segment\n") || rest.starts_with("(segment ") {
                let end = find_block_end(bytes, i);
                let blk = &text[i..end];
                if let (Some(w), Some(nt)) = (get_val(blk, "(width "), get_val(blk, "(net ")) {
                    if let (Ok(wv), Ok(nid)) = (w.trim().parse::<f64>(), nt.trim().parse::<usize>()) {
                        let nname = nets.get(&nid).cloned().unwrap_or_default();
                        let e = seg_stats.entry(nname).or_insert((0, f64::INFINITY, 0.0));
                        e.0 += 1;
                        if wv < e.1 { e.1 = wv; }
                        if wv > e.2 { e.2 = wv; }
                    }
                }
                i = end;
                continue;
            } else if rest.starts_with("(footprint ") {
                let end = find_block_end(bytes, i);
                let blk = &text[i..end];
                let mut ref_name = String::new();
                for line in blk.lines() {
                    let lt = line.trim();
                    if lt.starts_with("(property \"Reference\" \"") {
                        let s = &lt[23..];
                        if let Some(q) = s.find('"') { ref_name = s[..q].to_string(); }
                    }
                }
                if ["F1","J1","J4","J5","J6","Q11","Q21","Q12","Q22","Q13","Q23","Q14","Q24","Q15","Q25","RS11","RS12","RS13","RS14","RS15"].contains(&ref_name.as_str()) {
                    let layer = get_val(blk, "(layer ").unwrap_or("?");
                    let at = get_val(blk, "(at ").unwrap_or("?");
                    println!("FP {:5} layer={:8} at=({})", ref_name, layer, at);
                }
                i = end;
                continue;
            }
        }
        i += 1;
    }

    println!("\n=== HV SRC & SH NETS ===");
    for p in 1..=5 {
        for suffix in ["SRC", "SH", "OUT"] {
            let name = format!("P{}_{}", p, suffix);
            let ss = seg_stats.get(&name).copied().unwrap_or((0, 0.0, 0.0));
            let vc: Vec<&Via> = vias.iter().filter(|v| nets.get(&v.net).map(|s| s == &name).unwrap_or(false)).collect();
            let vd: Vec<String> = vc.iter().map(|v| format!("{:.2}/{:.2}@({:.1},{:.1})", v.size, v.drill, v.x, v.y)).collect();
            println!("{:7}: segs={:3} w=[{:.2}..{:.2}] vias({})={:?}", name, ss.0, ss.1, ss.2, vc.len(), vd);
        }
    }

    let mut same_lt_25 = 0;
    let mut diff_lt_50 = 0;
    let mut diff_lt_25 = 0;
    for a in 0..vias.len() {
        for b in (a+1)..vias.len() {
            let dx = vias[a].x - vias[b].x;
            let dy = vias[a].y - vias[b].y;
            let d = (dx*dx + dy*dy).sqrt() - 0.5*(vias[a].drill + vias[b].drill);
            if vias[a].net == vias[b].net {
                if d < 0.25 { same_lt_25 += 1; }
            } else {
                if d < 0.50 { diff_lt_50 += 1; }
                if d < 0.25 { diff_lt_25 += 1; }
            }
        }
    }
    println!("\n=== VIAS total={} | same<0.25: {} | diff<0.50: {} | diff<0.25: {} ===", vias.len(), same_lt_25, diff_lt_50, diff_lt_25);
}
