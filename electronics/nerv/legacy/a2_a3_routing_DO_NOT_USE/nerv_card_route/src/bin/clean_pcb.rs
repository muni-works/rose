use std::collections::{HashMap, HashSet};
use std::env;
use std::fs;

fn parse_two_f64(s: &str, key: &str) -> Option<(f64, f64)> {
    let idx = s.find(key)?;
    let rest = &s[idx + key.len()..];
    let mut it = rest.split(|c: char| c == ' ' || c == ')' || c == '\t');
    let a = it.find(|x| !x.is_empty())?.parse::<f64>().ok()?;
    let b = it.find(|x| !x.is_empty())?.parse::<f64>().ok()?;
    Some((a, b))
}

fn parse_one_usize(s: &str, key: &str) -> Option<usize> {
    let idx = s.find(key)?;
    let rest = &s[idx + key.len()..];
    let tok = rest.split(|c: char| c == ' ' || c == ')' || c == '\t').find(|x| !x.is_empty())?;
    tok.parse::<usize>().ok()
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let inp = &args[1];
    let outp = &args[2];
    let drc_path = args.get(3);

    let mut drop_uuids: HashSet<String> = HashSet::new();
    if let Some(dp) = drc_path {
        let val: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(dp).expect("read drc")).expect("parse drc");
        if let Some(viols) = val["violations"].as_array() {
            for v in viols {
                let ty = v["type"].as_str().unwrap_or("");
                if ty == "track_dangling" || ty == "via_dangling" {
                    if let Some(items) = v["items"].as_array() {
                        for it in items {
                            if let Some(u) = it["uuid"].as_str() {
                                drop_uuids.insert(u.to_string());
                            }
                        }
                    }
                }
            }
        }
    }

    let src = fs::read_to_string(inp).expect("read input");
    let lines: Vec<&str> = src.lines().collect();
    let mut seen: HashSet<String> = HashSet::new();
    let mut seen_vias: HashMap<usize, Vec<(f64, f64)>> = HashMap::new();
    let mut out = String::with_capacity(src.len() + 4096);
    let mut uid = 1u64;
    let mut fixed_uuids = 0usize;
    let mut dropped = 0usize;
    let mut dedup_vias = 0usize;

    let mut i = 0;
    while i < lines.len() {
        let t = lines[i].trim();
        let is_seg = t == "(segment" && (lines[i].starts_with("\t(segment") || lines[i].starts_with("  (segment"));
        let is_via = t == "(via" && (lines[i].starts_with("\t(via") || lines[i].starts_with("  (via"));
        if is_seg || is_via {
            let mut j = i + 1;
            let mut block_uuid = String::new();
            let mut via_xy: Option<(f64, f64)> = None;
            let mut via_net: Option<usize> = None;
            while j < lines.len() {
                let lt = lines[j].trim();
                if lt.starts_with("(uuid ") {
                    block_uuid = lt[6..lt.len() - 1].trim().trim_matches('"').to_string();
                }
                if is_via && lt.starts_with("(at ") {
                    via_xy = parse_two_f64(lt, "(at ");
                }
                if is_via && lt.starts_with("(net ") {
                    via_net = parse_one_usize(lt, "(net ");
                }
                if lt == ")" {
                    break;
                }
                j += 1;
            }
            if drop_uuids.contains(&block_uuid) {
                dropped += 1;
                i = j + 1;
                continue;
            }
            if is_via {
                if let (Some((vx, vy)), Some(vn)) = (via_xy, via_net) {
                    let entry = seen_vias.entry(vn).or_default();
                    if entry.iter().any(|&(ox, oy)| (ox - vx).hypot(oy - vy) < 0.155) {
                        dedup_vias += 1;
                        i = j + 1;
                        continue;
                    }
                    entry.push((vx, vy));
                }
            }
            for k in i..=j {
                let line = lines[k];
                let lt = line.trim();
                if lt.starts_with("(uuid \"") && lt.ends_with("\")") {
                    let u = &lt[7..lt.len() - 2];
                    if !seen.insert(u.to_string()) {
                        let indent = &line[..line.len() - line.trim_start().len()];
                        let new_u = format!("aaaa0002-0000-4000-8000-{:012x}", uid);
                        uid += 1;
                        fixed_uuids += 1;
                        seen.insert(new_u.clone());
                        out.push_str(&format!("{}(uuid \"{}\")\n", indent, new_u));
                        continue;
                    }
                }
                out.push_str(line);
                out.push('\n');
            }
            i = j + 1;
            continue;
        }
        out.push_str(lines[i]);
        out.push('\n');
        i += 1;
    }

    fs::write(outp, out).expect("write output");
    println!(
        "Dropped {} dangling segs/vias, deduped {} co-located vias, fixed {} dup UUIDs -> {}",
        dropped, dedup_vias, fixed_uuids, outp
    );
}
