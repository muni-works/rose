use anyhow::{anyhow, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;

#[derive(Debug, Clone)]
struct BomRow {
    refs: Vec<String>,
    value: String,
    footprint: String,
    manufacturer: String,
    mpn: String,
    alternates: String,
    mount: String,
    sourcing: String,
    notes: String,
}

fn parse_csv_line(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut cur = String::new();
    let mut in_q = false;
    let chars: Vec<char> = line.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if in_q {
            if c == '"' {
                if i + 1 < chars.len() && chars[i + 1] == '"' {
                    cur.push('"');
                    i += 2;
                    continue;
                } else {
                    in_q = false;
                }
            } else {
                cur.push(c);
            }
        } else if c == '"' {
            in_q = true;
        } else if c == ',' {
            fields.push(std::mem::take(&mut cur));
        } else {
            cur.push(c);
        }
        i += 1;
    }
    fields.push(cur);
    fields
}

fn csv_escape(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn sort_refdes(refs: &mut Vec<String>) {
    refs.sort_by(|a, b| {
        let split = |s: &str| -> (String, u32, String) {
            let pfx: String = s.chars().take_while(|c| c.is_ascii_alphabetic()).collect();
            let rest = &s[pfx.len()..];
            let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
            let sfx = rest[digits.len()..].to_string();
            let num = digits.parse::<u32>().unwrap_or(0);
            (pfx, num, sfx)
        };
        split(a).cmp(&split(b))
    });
}

fn main() -> Result<()> {
    // 1. Parse fresh KiCad POS CSV
    let pos_raw = fs::read_to_string("electronics/nerv/fab/nerv_pos.csv")?;
    #[derive(Debug, Clone)]
    struct PosRec {
        refdes: String,
        val: String,
        pkg: String,
        x: f64,
        y: f64,
        rot: f64,
        side: String,
    }
    let mut pos_map: BTreeMap<String, PosRec> = BTreeMap::new();
    let mut cleaned_pos_lines = Vec::new();
    for (idx, line) in pos_raw.lines().enumerate() {
        if idx == 0 {
            cleaned_pos_lines.push(line.to_string());
            continue;
        }
        if line.trim().is_empty() {
            continue;
        }
        let cols = parse_csv_line(line);
        if cols.len() < 7 {
            continue;
        }
        let r = cols[0].trim().to_string();
        if r == "NERV_SILK_FRONT" || r == "NERV_SILK_BACK" {
            continue;
        }
        cleaned_pos_lines.push(line.to_string());
        pos_map.insert(
            r.clone(),
            PosRec {
                refdes: r,
                val: cols[1].trim().to_string(),
                pkg: cols[2].trim().to_string(),
                x: cols[3].trim().parse().unwrap_or(0.0),
                y: cols[4].trim().parse().unwrap_or(0.0),
                rot: cols[5].trim().parse().unwrap_or(0.0),
                side: cols[6].trim().to_string(),
            },
        );
    }
    // Rewrite cleaned nerv_pos.csv (excluding graphic silk footprints if KiCad emitted them)
    fs::write(
        "electronics/nerv/fab/nerv_pos.csv",
        cleaned_pos_lines.join("\n") + "\n",
    )?;
    println!("Parsed {} physical components from nerv_pos.csv", pos_map.len());

    // 2. Write JLCPCB CPL CSV (excluding No-Pop H1..H4, J6)
    let nopop: BTreeSet<&str> = ["H1", "H2", "H3", "H4", "J6"].into_iter().collect();
    let mut cpl = String::from("Designator,Mid X,Mid Y,Layer,Rotation\n");
    let mut cpl_count = 0usize;
    let mut pos_keys: Vec<String> = pos_map.keys().cloned().collect();
    sort_refdes(&mut pos_keys);
    for r in &pos_keys {
        if nopop.contains(r.as_str()) {
            continue;
        }
        let rec = &pos_map[r];
        let layer = if rec.side.eq_ignore_ascii_case("top") {
            "Top"
        } else {
            "Bottom"
        };
        cpl.push_str(&format!(
            "{},{:.6}mm,{:.6}mm,{},{:.6}\n",
            rec.refdes, rec.x, rec.y, layer, rec.rot
        ));
        cpl_count += 1;
    }
    fs::write("electronics/nerv/fab/nerv_cpl_jlcpcb.csv", &cpl)?;
    println!("Wrote electronics/nerv/fab/nerv_cpl_jlcpcb.csv ({} populated parts)", cpl_count);

    // 3. Load Rev A1 Master BOM and apply exact Rev A2 ECO updates
    let bom_raw = fs::read_to_string("electronics/nerv/fab/nerv_bom.csv")?;
    let mut rows: Vec<BomRow> = Vec::new();
    for (idx, line) in bom_raw.lines().enumerate() {
        if idx == 0 || line.trim().is_empty() {
            continue;
        }
        let c = parse_csv_line(line);
        if c.len() < 11 {
            continue;
        }
        let refs: Vec<String> = c[0]
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        rows.push(BomRow {
            refs,
            value: c[2].clone(),
            footprint: c[3].clone(),
            manufacturer: c[4].clone(),
            mpn: c[5].clone(),
            alternates: c[6].clone(),
            mount: c[7].clone(),
            sourcing: c[8].clone(),
            notes: c[10].clone(),
        });
    }

    // Apply Rev A2 changes cleanly:
    // - Drop D4, D5 row
    rows.retain(|r| !(r.refs.len() == 2 && r.refs.contains(&"D4".to_string()) && r.refs.contains(&"D5".to_string())));

    // - Mutate existing rows
    for row in &mut rows {
        // Split C5 out of 1uF row
        if row.mpn == "GCM188R71E105KA64D" {
            row.refs.retain(|x| x != "C5");
            row.notes = "Port TPS48111 BST charge-pump caps (1uF 25V X7R)".to_string();
        }
        // Update D2 to Vishay BZT52C75-E3-08 SOD-123 (Fix 4)
        if row.refs == vec!["D2".to_string()] {
            row.value = "75V 500mW Zener SOD-123".to_string();
            row.footprint = "D_SOD-123".to_string();
            row.manufacturer = "Vishay".to_string();
            row.mpn = "BZT52C75-E3-08".to_string();
            row.alternates = "Vishay BZT52C75-HE3_A-08".to_string();
            row.notes = "INA228 VBUS overvoltage clamp (Fix 4: 500mW SOD-123 survives +105V surge)".to_string();
        }
        // Update J7 footprint name to Samtec_ESW_2x04_klik
        if row.refs == vec!["J7".to_string()] {
            row.footprint = "Samtec_ESW_2x04_klik".to_string();
        }
        // Move R304..R704 out of 10R row into 10k row (Fix 2)
        if row.mpn == "RC0402FR-0710RL" {
            let moved = ["R304", "R404", "R504", "R604", "R704"];
            row.refs.retain(|x| !moved.contains(&x.as_str()));
        }
        if row.mpn == "RC0402FR-0710KL" {
            for r in ["R86", "R304", "R404", "R504", "R604", "R704"] {
                if !row.refs.contains(&r.to_string()) {
                    row.refs.push(r.to_string());
                }
            }
            sort_refdes(&mut row.refs);
        }
        // Add R76, R77 to 100k 0402 row (Fix 3)
        if row.mpn == "RC0402FR-07100KL" {
            for r in ["R76", "R77"] {
                if !row.refs.contains(&r.to_string()) {
                    row.refs.push(r.to_string());
                }
            }
            sort_refdes(&mut row.refs);
        }
    }

    // - Add new Rev A2 BOM rows (only if not already present)
    let new_rows = vec![
        BomRow {
            refs: vec!["C5".into()],
            value: "0.47uF 25V X7R 0603".into(),
            footprint: "C_0603_1608Metric".into(),
            manufacturer: "Murata".into(),
            mpn: "GRM188R71E474KA12D".into(),
            alternates: String::new(),
            mount: "SMT".into(),
            sourcing: "Turnkey".into(),
            notes: "Main TPS48111 BST charge-pump cap (Fix 3: 0.47uF, C_BST/C_ISS >= 10)".into(),
        },
        BomRow {
            refs: vec!["C89".into()],
            value: "3.3nF 50V X7R 0402".into(),
            footprint: "C_0402_1005Metric".into(),
            manufacturer: "Murata".into(),
            mpn: "GRM155R71H332KA01D".into(),
            alternates: String::new(),
            mount: "SMT".into(),
            sourcing: "Turnkey".into(),
            notes: "LM5164 Type-3 COT ripple injection Ca (Fix 5)".into(),
        },
        BomRow {
            refs: vec!["C90".into()],
            value: "470pF 50V C0G 0402".into(),
            footprint: "C_0402_1005Metric".into(),
            manufacturer: "Murata".into(),
            mpn: "GRM1555C1H471JA01D".into(),
            alternates: String::new(),
            mount: "SMT".into(),
            sourcing: "Turnkey".into(),
            notes: "LM5164 Type-3 COT ripple AC-coupling Cb (Fix 5)".into(),
        },
        BomRow {
            refs: vec!["C304".into(), "C404".into(), "C504".into(), "C604".into(), "C704".into()],
            value: "22nF 100V X7R 0603".into(),
            footprint: "C_0603_1608Metric".into(),
            manufacturer: "Murata".into(),
            mpn: "GRM188R72A223KAC4D".into(),
            alternates: String::new(),
            mount: "SMT".into(),
            sourcing: "Turnkey".into(),
            notes: "Port eFuse gate slew-rate cap (Fix 2: limits 100uF turn-on inrush to 2.6A)".into(),
        },
        BomRow {
            refs: vec!["R84".into()],
            value: "220k 1% 0603".into(),
            footprint: "R_0603_1608Metric".into(),
            manufacturer: "Yageo".into(),
            mpn: "RC0603FR-07220KL".into(),
            alternates: String::new(),
            mount: "SMT".into(),
            sourcing: "Turnkey".into(),
            notes: "LM5164 Type-3 COT ripple injection Ra (Fix 5, 0603 48V clearance)".into(),
        },
        BomRow {
            refs: vec!["R85".into()],
            value: "33k 1% 0402".into(),
            footprint: "R_0402_1005Metric".into(),
            manufacturer: "Yageo".into(),
            mpn: "RC0402FR-0733KL".into(),
            alternates: String::new(),
            mount: "SMT".into(),
            sourcing: "Turnkey".into(),
            notes: "TPS2116 PR1 priority divider top (Fix 6: 4.30V buck priority threshold)".into(),
        },
        BomRow {
            refs: vec!["U28".into()],
            value: "TPS2116DRLR 5V Priority Mux".into(),
            footprint: "SOT-583-8".into(),
            manufacturer: "Texas Instruments".into(),
            mpn: "TPS2116DRLR".into(),
            alternates: String::new(),
            mount: "SMT".into(),
            sourcing: "Turnkey".into(),
            notes: "2.5A 37mR 5V priority power mux replacing D4/D5 (Fix 6: 4.73V min on 4.75V USB-C)".into(),
        },
    ];
    for nr in new_rows {
        if !rows.iter().any(|r| r.mpn == nr.mpn && r.refs == nr.refs) {
            rows.push(nr);
        }
    }

    // Sort BOM rows cleanly by first RefDes (keeping NP H1..H4, J6 at the bottom)
    rows.sort_by(|a, b| {
        let is_np = |r: &BomRow| r.mount == "NP";
        is_np(a).cmp(&is_np(b)).then_with(|| {
            let mut ra = a.refs.clone();
            let mut rb = b.refs.clone();
            sort_refdes(&mut ra);
            sort_refdes(&mut rb);
            let split = |s: &str| -> (String, u32) {
                let pfx: String = s.chars().take_while(|c| c.is_ascii_alphabetic()).collect();
                let num: u32 = s[pfx.len()..].chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse().unwrap_or(0);
                (pfx, num)
            };
            split(&ra[0]).cmp(&split(&rb[0]))
        })
    });

    // Compute exact Side per BOM row from nerv_pos.csv & verify 100% BOM <-> POS parity
    let mut bom_refs: BTreeSet<String> = BTreeSet::new();
    let mut master = String::from("RefDes,Qty,Value,Footprint,Manufacturer,MPN,Alternates,Mount,Sourcing,Side,Notes\n");
    let mut chub = String::from("Designators,Quantity,Manufacturer,MPN,Description,Mount,Sourcing,Alternates,Notes\n");
    let mut jlc = String::from("Comment,Designator,Footprint,Manufacturer,MPN,LCSC Part #\n");

    let mut total_qty = 0usize;
    let mut pop_qty = 0usize;
    for row in &mut rows {
        sort_refdes(&mut row.refs);
        let mut sides: BTreeSet<String> = BTreeSet::new();
        for r in &row.refs {
            if !bom_refs.insert(r.clone()) {
                return Err(anyhow!("Duplicate RefDes in BOM: {}", r));
            }
            if row.mount == "NP" {
                sides.insert("top".to_string());
            } else if let Some(p) = pos_map.get(r) {
                sides.insert(p.side.to_lowercase());
            } else {
                return Err(anyhow!("BOM RefDes {} missing from nerv_pos.csv!", r));
            }
        }
        let side_str = sides.into_iter().collect::<Vec<_>>().join("/");
        let qty = row.refs.len();
        total_qty += qty;
        if row.mount != "NP" {
            pop_qty += qty;
        }
        let refs_joined = row.refs.join(",");

        master.push_str(&format!(
            "{},{},{},{},{},{},{},{},{},{},{}\n",
            csv_escape(&refs_joined),
            qty,
            csv_escape(&row.value),
            csv_escape(&row.footprint),
            csv_escape(&row.manufacturer),
            csv_escape(&row.mpn),
            csv_escape(&row.alternates),
            csv_escape(&row.mount),
            csv_escape(&row.sourcing),
            csv_escape(&side_str),
            csv_escape(&row.notes),
        ));
        if row.mount != "NP" {
            chub.push_str(&format!(
                "{},{},{},{},{},{},{},{},{}\n",
                csv_escape(&refs_joined),
                qty,
                csv_escape(&row.manufacturer),
                csv_escape(&row.mpn),
                csv_escape(&row.value),
                csv_escape(&row.mount),
                csv_escape(&row.sourcing),
                csv_escape(&row.alternates),
                csv_escape(&row.notes),
            ));
            jlc.push_str(&format!(
                "{},{},{},{},{},\n",
                csv_escape(&row.value),
                csv_escape(&refs_joined),
                csv_escape(&row.footprint),
                csv_escape(&row.manufacturer),
                csv_escape(&row.mpn),
            ));
        }
    }

    // Check no POS ref is missing from BOM
    for r in pos_map.keys() {
        if !bom_refs.contains(r) {
            return Err(anyhow!("POS RefDes {} missing from BOM!", r));
        }
    }

    fs::write("electronics/nerv/fab/nerv_bom.csv", &master)?;
    fs::write("electronics/nerv/fab/nerv_bom_circuithub.csv", &chub)?;
    fs::write("electronics/nerv/fab/nerv_bom_jlcpcb.csv", &jlc)?;
    println!(
        "BOM <-> POS 100% PARITY VERIFIED: {} unique BOM lines, {} total parts ({} populated, {} no-pop)",
        rows.len(),
        total_qty,
        pop_qty,
        total_qty - pop_qty
    );

    // 4. Verify 100% Schematic (nerv_a2.vcad) <-> Final Routed PCB (nerv_card_fin.kicad_pcb) pad-net parity
    let vcad_raw = fs::read_to_string("/tmp/nerv_a2.vcad")?;
    let doc: vcad_ir::Document = serde_json::from_str(&vcad_raw)?;
    let sch_pcb = doc
        .pcb
        .as_ref()
        .ok_or_else(|| anyhow!("no pcb in /tmp/nerv_a2.vcad"))?;
    let final_pcb_raw = fs::read_to_string("electronics/nerv/place/nerv_card_fin.kicad_pcb")?;
    // Parse footprints & pads from final kicad_pcb using vcad-ecad-symbols!
    let final_pcb = vcad_ecad_symbols::kicad_pcb::parse_kicad_pcb(&final_pcb_raw)
        .map_err(|e| anyhow!("parse final kicad_pcb: {:?}", e))?;

    let mut sch_map: HashMap<String, HashMap<String, String>> = HashMap::new();
    for fp in &sch_pcb.footprints {
        if fp.reference == "NERV_SILK_FRONT" || fp.reference == "NERV_SILK_BACK" {
            continue;
        }
        let mut pm = HashMap::new();
        for p in &fp.pads {
            if let Some(ref n) = p.net {
                if !n.is_empty() {
                    pm.insert(p.number.clone(), n.clone());
                }
            }
        }
        sch_map.insert(fp.reference.clone(), pm);
    }

    let mut pcb_map: HashMap<String, HashMap<String, String>> = HashMap::new();
    for fp in &final_pcb.footprints {
        if fp.reference == "NERV_SILK_FRONT" || fp.reference == "NERV_SILK_BACK" {
            continue;
        }
        let mut pm = HashMap::new();
        for p in &fp.pads {
            if let Some(ref n) = p.net {
                if !n.is_empty() {
                    pm.insert(p.number.clone(), n.clone());
                }
            }
        }
        pcb_map.insert(fp.reference.clone(), pm);
    }

    let mut mismatches = 0usize;
    for (r, spads) in &sch_map {
        match pcb_map.get(r) {
            None => {
                println!("  [MISMATCH] Ref {} in schematic but missing from PCB!", r);
                mismatches += 1;
            }
            Some(ppads) => {
                for (pnum, snet) in spads {
                    match ppads.get(pnum) {
                        Some(pnet) if pnet == snet => {}
                        other => {
                            println!("  [MISMATCH] {}.{} sch={} pcb={:?}", r, pnum, snet, other);
                            mismatches += 1;
                        }
                    }
                }
            }
        }
    }
    for r in pcb_map.keys() {
        if !sch_map.contains_key(r) {
            println!("  [MISMATCH] Ref {} in PCB but missing from schematic!", r);
            mismatches += 1;
        }
    }
    if mismatches > 0 {
        return Err(anyhow!("{} schematic-to-PCB mismatches found!", mismatches));
    }
    println!(
        "SCHEMATIC <-> PCB 100% PARITY VERIFIED: {} parts, 0 missing/extra refs, 0 pad-net mismatches!",
        sch_map.len()
    );
    Ok(())
}
