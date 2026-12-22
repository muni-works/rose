//! Pure-Rust RS-274X Gerber, Excellon 2 Drill, and Variant-Aware JLCPCB BOM/CPL Exporter
//! for `hart-bms-lv` (head 3S FIT + mini 2S DNP).
//!
//! Usage:
//!   fab_export <input.kicad_pcb> <output_dir>

use std::collections::{BTreeMap, HashSet};
use std::env;
use std::fmt::Write as FmtWrite;
use std::fs;
use std::path::Path;

const BOARD_H: f64 = 20.0;
const MASK_EXPANSION: f64 = 0.05; // 50 um solder mask expansion per side

#[derive(Clone, Debug)]
enum SExpr {
    Atom(String),
    List(Vec<SExpr>),
}

impl SExpr {
    fn as_atom(&self) -> Option<&str> {
        match self {
            SExpr::Atom(s) => Some(s.as_str()),
            _ => None,
        }
    }
    fn as_list(&self) -> Option<&[SExpr]> {
        match self {
            SExpr::List(v) => Some(v.as_slice()),
            _ => None,
        }
    }
    fn tag(&self) -> Option<&str> {
        self.as_list()?.first()?.as_atom()
    }
    fn find(&self, key: &str) -> Option<&SExpr> {
        self.as_list()?.iter().find(|n| n.tag() == Some(key))
    }
    fn as_f64(&self) -> Option<f64> {
        self.as_atom()?.parse::<f64>().ok()
    }
}

fn parse_sexpr(src: &str) -> Vec<SExpr> {
    let bytes = src.as_bytes();
    let n = bytes.len();
    let mut i = 0;
    let mut stack: Vec<Vec<SExpr>> = vec![Vec::new()];
    while i < n {
        let b = bytes[i];
        if b.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if b == b'(' {
            stack.push(Vec::new());
            i += 1;
        } else if b == b')' {
            if let Some(done) = stack.pop() {
                if let Some(top) = stack.last_mut() {
                    top.push(SExpr::List(done));
                }
            }
            i += 1;
        } else if b == b'"' {
            i += 1;
            let mut s = String::new();
            while i < n && bytes[i] != b'"' {
                if bytes[i] == b'\\' && i + 1 < n {
                    i += 1;
                    s.push(bytes[i] as char);
                } else {
                    s.push(bytes[i] as char);
                }
                i += 1;
            }
            i += 1;
            if let Some(top) = stack.last_mut() {
                top.push(SExpr::Atom(s));
            }
        } else {
            let start = i;
            while i < n && !bytes[i].is_ascii_whitespace() && bytes[i] != b'(' && bytes[i] != b')' {
                i += 1;
            }
            if let Some(top) = stack.last_mut() {
                top.push(SExpr::Atom(src[start..i].to_string()));
            }
        }
    }
    stack.pop().unwrap_or_default()
}

fn parse_at(node: &SExpr) -> (f64, f64, f64) {
    if let Some(at) = node.find("at").and_then(|n| n.as_list()) {
        let x = at.get(1).and_then(|v| v.as_f64()).unwrap_or(0.0);
        let y = at.get(2).and_then(|v| v.as_f64()).unwrap_or(0.0);
        let r = at.get(3).and_then(|v| v.as_f64()).unwrap_or(0.0);
        return (x, y, r);
    }
    (0.0, 0.0, 0.0)
}

fn parse_xy(node: &SExpr, key: &str) -> Option<(f64, f64)> {
    let l = node.find(key)?.as_list()?;
    Some((l.get(1)?.as_f64()?, l.get(2)?.as_f64()?))
}

/// Convert KiCad (x, y_down) in mm to Gerber 4.6 integer coords (x, y_up).
fn gcoord(x: f64, y: f64) -> (i64, i64) {
    let gx = (x * 1_000_000.0).round() as i64;
    let gy = ((BOARD_H - y) * 1_000_000.0).round() as i64;
    (gx, gy)
}

struct GerberLayer {
    name: String,
    apertures: BTreeMap<i64, usize>, // diameter_um -> D-code (10+)
    body: String,
    current_d: Option<usize>,
}

impl GerberLayer {
    fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            apertures: BTreeMap::new(),
            body: String::new(),
            current_d: None,
        }
    }

    fn aperture_circle(&mut self, diam_mm: f64) -> usize {
        let key = (diam_mm * 1000.0).round().max(10.0) as i64;
        if let Some(&d) = self.apertures.get(&key) {
            return d;
        }
        let d = 10 + self.apertures.len();
        self.apertures.insert(key, d);
        d
    }

    fn select_d(&mut self, d: usize) {
        if self.current_d != Some(d) {
            let _ = writeln!(self.body, "D{}*", d);
            self.current_d = Some(d);
        }
    }

    fn add_line(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, width: f64) {
        let d = self.aperture_circle(width);
        self.select_d(d);
        let (gx1, gy1) = gcoord(x1, y1);
        let (gx2, gy2) = gcoord(x2, y2);
        let _ = writeln!(self.body, "X{}Y{}D02*", gx1, gy1);
        let _ = writeln!(self.body, "X{}Y{}D01*", gx2, gy2);
    }

    fn add_flash_circle(&mut self, x: f64, y: f64, diam: f64) {
        let d = self.aperture_circle(diam);
        self.select_d(d);
        let (gx, gy) = gcoord(x, y);
        let _ = writeln!(self.body, "X{}Y{}D03*", gx, gy);
    }

    fn add_poly(&mut self, pts: &[(f64, f64)]) {
        if pts.len() < 3 {
            return;
        }
        let _ = writeln!(self.body, "G36*");
        let (x0, y0) = gcoord(pts[0].0, pts[0].1);
        let _ = writeln!(self.body, "X{}Y{}D02*", x0, y0);
        for &(x, y) in &pts[1..] {
            let (gx, gy) = gcoord(x, y);
            let _ = writeln!(self.body, "X{}Y{}D01*", gx, gy);
        }
        let _ = writeln!(self.body, "X{}Y{}D01*", x0, y0);
        let _ = writeln!(self.body, "G37*");
    }

    fn add_pad_shape(&mut self, cx: f64, cy: f64, sx: f64, sy: f64, rot_deg: f64, shape: &str) {
        if shape == "circle" && (sx - sy).abs() < 0.005 {
            self.add_flash_circle(cx, cy, sx);
            return;
        }
        let rad = -rot_deg.to_radians();
        let (cs, sn) = (rad.cos(), rad.sin());
        let xform = |lx: f64, ly: f64| -> (f64, f64) {
            (cx + lx * cs - ly * sn, cy + lx * sn + ly * cs)
        };
        if shape == "oval" {
            let hx = sx * 0.5;
            let hy = sy * 0.5;
            let r = hx.min(hy);
            let mut pts = Vec::with_capacity(20);
            if sx >= sy {
                let off = hx - r;
                for k in 0..=8 {
                    let a = -std::f64::consts::FRAC_PI_2 + std::f64::consts::PI * (k as f64 / 8.0);
                    pts.push(xform(off + r * a.cos(), r * a.sin()));
                }
                for k in 0..=8 {
                    let a = std::f64::consts::FRAC_PI_2 + std::f64::consts::PI * (k as f64 / 8.0);
                    pts.push(xform(-off + r * a.cos(), r * a.sin()));
                }
            } else {
                let off = hy - r;
                for k in 0..=8 {
                    let a = std::f64::consts::PI * (k as f64 / 8.0);
                    pts.push(xform(r * a.cos(), off + r * a.sin()));
                }
                for k in 0..=8 {
                    let a = std::f64::consts::PI + std::f64::consts::PI * (k as f64 / 8.0);
                    pts.push(xform(r * a.cos(), -off + r * a.sin()));
                }
            }
            self.add_poly(&pts);
        } else {
            // rect / roundrect approximated cleanly (exact chamfered rect for roundrect)
            let hx = sx * 0.5;
            let hy = sy * 0.5;
            let cr = if shape == "roundrect" { (sx.min(sy) * 0.15).min(0.20) } else { 0.0 };
            let pts = if cr > 0.01 {
                vec![
                    xform(-hx + cr, -hy),
                    xform(hx - cr, -hy),
                    xform(hx, -hy + cr),
                    xform(hx, hy - cr),
                    xform(hx - cr, hy),
                    xform(-hx + cr, hy),
                    xform(-hx, hy - cr),
                    xform(-hx, -hy + cr),
                ]
            } else {
                vec![
                    xform(-hx, -hy),
                    xform(hx, -hy),
                    xform(hx, hy),
                    xform(-hx, hy),
                ]
            };
            self.add_poly(&pts);
        }
    }

    fn emit(&self) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "G04 hart-bms-lv rev C — {} (generated by fab_export.rs)*", self.name);
        let _ = writeln!(out, "%TF.GenerationSoftware,Muni,hart-route-fab-export,0.2.0*%");
        let _ = writeln!(out, "%FSLAX46Y46*%");
        let _ = writeln!(out, "%MOMM*%");
        let _ = writeln!(out, "%LPD*%");
        let _ = writeln!(out, "G01*");
        let _ = writeln!(out, "G75*");
        // Sort by D-code
        let mut defs: Vec<(usize, i64)> = self.apertures.iter().map(|(&um, &d)| (d, um)).collect();
        defs.sort_by_key(|&(d, _)| d);
        for (d, um) in defs {
            let _ = writeln!(out, "%ADD{}C,{:.4}*%", d, (um as f64) / 1000.0);
        }
        out.push_str(&self.body);
        let _ = writeln!(out, "M02*");
        out
    }
}

struct ExcellonFile {
    tools: BTreeMap<i64, Vec<(f64, f64)>>, // diam_um -> list of (x, y)
}

impl ExcellonFile {
    fn new() -> Self {
        Self { tools: BTreeMap::new() }
    }
    fn add_hole(&mut self, x: f64, y: f64, diam_mm: f64) {
        let key = (diam_mm * 1000.0).round().max(100.0) as i64;
        self.tools.entry(key).or_default().push((x, y));
    }
    fn emit(&self, title: &str) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "M48");
        let _ = writeln!(out, "; hart-bms-lv rev C — {}", title);
        let _ = writeln!(out, "FMAT,2");
        let _ = writeln!(out, "METRIC,TZ");
        for (idx, (&um, _)) in self.tools.iter().enumerate() {
            let _ = writeln!(out, "T{}C{:.4}", idx + 1, (um as f64) / 1000.0);
        }
        let _ = writeln!(out, "%");
        let _ = writeln!(out, "G90");
        let _ = writeln!(out, "G05");
        for (idx, (_, pts)) in self.tools.iter().enumerate() {
            let _ = writeln!(out, "T{}", idx + 1);
            for &(x, y) in pts {
                let _ = writeln!(out, "X{:.4}Y{:.4}", x, BOARD_H - y);
            }
        }
        let _ = writeln!(out, "T0");
        let _ = writeln!(out, "M30");
        out
    }
}

#[derive(Clone, Debug)]
struct ComponentRow {
    refdes: String,
    value: String,
    footprint: String,
    x: f64,
    y: f64,
    rot: f64,
    layer: String,
}

fn charger_block_refs() -> HashSet<&'static str> {
    // BQ25713 charger block: FIT on head (3S1P), DNP on mini (2S1P)
    let mut s = HashSet::new();
    for r in [
        "U5", "Q3", "Q4", "Q5", "Q6", "Q7", "L1", "D2", "D3",
        "R36", "R37", "R38", "R39", "R40", "R41", "R42", "R43", "R44", "R45",
        "R46", "R47", "R48", "R49", "R50", "R51", "R52",
        "C35", "C36", "C37", "C38", "C39", "C40", "C41", "C42", "C43", "C44",
        "C45", "C46", "C47", "C48", "C49", "C50", "C51", "C52", "C53", "C54",
        "C55", "C56",
    ] {
        s.insert(r);
    }
    s
}

fn lcsc_lookup(refdes: &str, value: &str, fp: &str, variant: &str) -> (&'static str, &'static str, &'static str) {
    // Returns (override_value, lcsc_part, note)
    if refdes == "U1" {
        return ("BQ7695202PFBR", "C3038665", "TI 3-16S AFE, I2C+CRC, REG1=3.3V default (alt C2862742 needs REG1 OTP)");
    }
    if refdes == "U2" {
        return ("BQ771806DPJR", "TI-DIRECT/DK", "TI 2-5S secondary OVP 4.35V/3s CMOS active-high (DigiKey 296-BQ771806DPJRCT-ND)");
    }
    if refdes == "U3" {
        return ("RP2350A", "C42411118", "Raspberry Pi QFN-60 dual Cortex-M33 MCU");
    }
    if refdes == "U4" {
        return ("W25Q32JVSSIQ", "C179173", "Winbond 32Mbit SOIC-8-208mil QSPI NOR flash");
    }
    if refdes == "U5" {
        return ("BQ25713RSNR", "C2878935", "TI 1-4S NVDC buck-boost charger (head only)");
    }
    if fp.contains("AMASS_XT30PW_2+2_M") {
        return ("XT30PW(2+2)-M.G.B", "C19268030", "Amass right-angle 5.0mm power+2 signal male plug (THT)");
    }
    if fp.contains("JST_GH_SM06B") {
        return ("SM06B-GHS-TB(LF)(SN)", "C133065", "JST-GH 6-pin R/A 1.25mm SMD balance/thermistor header");
    }
    if fp.contains("SW_SPST_B3U-1000P") {
        return ("B3U-1000P", "C231329", "Omron 3x2.5x1.6mm top-actuated SMD tactile switch");
    }
    if fp.contains("L_Coilcraft_XAL5020") {
        return ("XGL5020-222MEC", "COILCRAFT/DK", "2.2uH 5.3x5.5x2.0mm molded 7.6A Isat (alt TDK SPM5020T-2R2M-LR on DigiKey)");
    }
    if refdes == "F5" || fp.contains("SFH_1212A") {
        return ("SFH-1212A", "DEXERIALS/DK", "Dexerials 12A 3-term chemical fuse 7.4-13.8V heater (covers 2S mini & 3S head)");
    }
    if refdes == "F1" {
        if variant == "mini" {
            return ("0456020.ER", "DK-F3344CT", "Littelfuse 20A 125V NANO2 456-series SMD primary fuse (1000A@32VDC, mini 2S)");
        }
        return ("0453010.MR", "MOUSER-576-0453010.MR", "Littelfuse 10A 125V NANO2 453-series SMD primary fuse (head 3S)");
    }
    if value.contains("CSD17578") || fp.contains("TDSON-8") {
        return ("CSD17578Q5A", "DK-296-48512", "TI 30V 3.6mOhm VSONP-8 NexFET (alt LCSC C2895510 AON6512 / SIR880DP)");
    }
    if refdes == "R2" {
        return ("2mOhm 2W 1% 2512", "C2897151", "2512 2mOhm 50ppm Kelvin current shunt");
    }
    if refdes == "Y1" {
        return ("12MHz 10pF 3225", "C9002", "Yangxing X322512MSB4SI 12MHz crystal");
    }
    if refdes == "L2" {
        return ("3.3uH 2016 SMD", "C2838502", "RP2350A 1.1V core buck inductor 3.3uH");
    }
    if value.contains("AO3401") {
        return ("AO3401A", "C15127", "30V 4A P-CH SOT-23 BATFET");
    }
    if value.contains("2N7002") {
        return ("2N7002", "C8545", "60V N-CH SOT-23");
    }
    if value.contains("MMBT5551") {
        return ("MMBT5551", "C2145", "160V NPN SOT-23 BREG preregulator");
    }
    if value.contains("BAT54") {
        return ("BAT54S", "C37704", "Schottky barrier diode SOT-23");
    }
    if fp.contains("PowerPad_1x02") || fp.contains("SWD_Pogo") || fp.contains("WeldTab_21700") {
        return ("PCB_PAD_ONLY", "DNP", "Bare ENIG copper pad feature (no component placed)");
    }
    if refdes == "J5" {
        if variant == "mini" {
            return ("PinHeader_1x02_P1.27mm_SMD", "C2906423", "Mini 2S external I2C header (SDA/SCL to kywy)");
        }
        return ("PinHeader_1x02_P1.27mm_SMD", "DNP", "DNP on head (head uses J3 S2 PACK_HDQ)");
    }
    ("", "JLC-BASIC", "")
}

fn is_non_placed_pad_only(fp: &str) -> bool {
    fp.contains("PowerPad_1x02") || fp.contains("SWD_Pogo") || fp.contains("WeldTab_21700")
}

fn main() {
    // Drops the polygons of custom pads (mask openings of Q1-Q6, Q8 missing) and flips back-side pads twice (J5 swapped).
    // Found by the vcad router worker, 2026-12-22. Make the files with KiCad 10.0.9 instead.
    if env::var_os("FAB_EXPORT_KNOWN_FAULTY").is_none() {
        eprintln!("fab_export is out of use: it draws custom pads and back-side pads wrong. Export from KiCad 10.0.9.");
        std::process::exit(2);
    }
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        eprintln!("Usage: fab_export <input.kicad_pcb> <output_dir>");
        std::process::exit(1);
    }
    let pcb_path = &args[1];
    let out_dir = Path::new(&args[2]);
    let gerber_dir = out_dir.join("gerbers");
    let head_dir = out_dir.join("head");
    let mini_dir = out_dir.join("mini");
    fs::create_dir_all(&gerber_dir).unwrap();
    fs::create_dir_all(&head_dir).unwrap();
    fs::create_dir_all(&mini_dir).unwrap();

    let src = fs::read_to_string(pcb_path).expect("read kicad_pcb");
    let exprs = parse_sexpr(&src);
    let root = exprs.first().and_then(|e| e.as_list()).expect("root kicad_pcb");

    let mut f_cu = GerberLayer::new("F.Cu");
    let mut in1_cu = GerberLayer::new("In1.Cu");
    let mut in2_cu = GerberLayer::new("In2.Cu");
    let mut b_cu = GerberLayer::new("B.Cu");
    let mut f_mask = GerberLayer::new("F.Mask");
    let mut b_mask = GerberLayer::new("B.Mask");
    let mut f_paste = GerberLayer::new("F.Paste");
    let mut b_paste = GerberLayer::new("B.Paste");
    let mut f_silks = GerberLayer::new("F.SilkS");
    let mut b_silks = GerberLayer::new("B.SilkS");
    let mut edge_cuts = GerberLayer::new("Edge.Cuts");

    let mut pth_drl = ExcellonFile::new();
    let mut npth_drl = ExcellonFile::new();
    let mut components: Vec<ComponentRow> = Vec::new();

    let mut seg_count = 0usize;
    let mut via_count = 0usize;
    let mut zone_poly_count = 0usize;
    let mut pad_count = 0usize;

    for node in root {
        match node.tag() {
            Some("segment") => {
                let (x1, y1) = parse_xy(node, "start").unwrap_or((0.0, 0.0));
                let (x2, y2) = parse_xy(node, "end").unwrap_or((0.0, 0.0));
                let w = node.find("width").and_then(|n| n.as_list()?.get(1)?.as_f64()).unwrap_or(0.15);
                let lay = node.find("layer").and_then(|n| n.as_list()?.get(1)?.as_atom()).unwrap_or("");
                match lay {
                    "F.Cu" => f_cu.add_line(x1, y1, x2, y2, w),
                    "In1.Cu" => in1_cu.add_line(x1, y1, x2, y2, w),
                    "In2.Cu" => in2_cu.add_line(x1, y1, x2, y2, w),
                    "B.Cu" => b_cu.add_line(x1, y1, x2, y2, w),
                    _ => {}
                }
                seg_count += 1;
            }
            Some("via") => {
                let (x, y, _) = parse_at(node);
                let size = node.find("size").and_then(|n| n.as_list()?.get(1)?.as_f64()).unwrap_or(0.45);
                let drill = node.find("drill").and_then(|n| n.as_list()?.get(1)?.as_f64()).unwrap_or(0.25);
                f_cu.add_flash_circle(x, y, size);
                in1_cu.add_flash_circle(x, y, size);
                in2_cu.add_flash_circle(x, y, size);
                b_cu.add_flash_circle(x, y, size);
                // Tented vias by default (no mask opening on small vias)
                pth_drl.add_hole(x, y, drill);
                via_count += 1;
            }
            Some("gr_line") => {
                let (x1, y1) = parse_xy(node, "start").unwrap_or((0.0, 0.0));
                let (x2, y2) = parse_xy(node, "end").unwrap_or((0.0, 0.0));
                let w = node
                    .find("stroke")
                    .and_then(|s| s.find("width")?.as_list()?.get(1)?.as_f64())
                    .or_else(|| node.find("width").and_then(|n| n.as_list()?.get(1)?.as_f64()))
                    .unwrap_or(0.12);
                let lay = node.find("layer").and_then(|n| n.as_list()?.get(1)?.as_atom()).unwrap_or("");
                match lay {
                    "Edge.Cuts" => edge_cuts.add_line(x1, y1, x2, y2, w.max(0.10)),
                    "F.SilkS" => f_silks.add_line(x1, y1, x2, y2, w.max(0.12)),
                    "B.SilkS" => b_silks.add_line(x1, y1, x2, y2, w.max(0.12)),
                    _ => {}
                }
            }
            Some("gr_poly") => {
                let lay = node.find("layer").and_then(|n| n.as_list()?.get(1)?.as_atom()).unwrap_or("");
                let mut pts = Vec::new();
                if let Some(pnode) = node.find("pts").and_then(|n| n.as_list()) {
                    for p in pnode {
                        if p.tag() == Some("xy") {
                            if let Some(l) = p.as_list() {
                                if let (Some(x), Some(y)) = (l.get(1).and_then(|v| v.as_f64()), l.get(2).and_then(|v| v.as_f64())) {
                                    pts.push((x, y));
                                }
                            }
                        }
                    }
                }
                match lay {
                    "F.Mask" => f_mask.add_poly(&pts),
                    "B.Mask" => b_mask.add_poly(&pts),
                    "F.Cu" => f_cu.add_poly(&pts),
                    "B.Cu" => b_cu.add_poly(&pts),
                    _ => {}
                }
            }
            Some("zone") => {
                if let Some(zlist) = node.as_list() {
                    for child in zlist {
                        if child.tag() == Some("filled_polygon") {
                            let lay = child.find("layer").and_then(|n| n.as_list()?.get(1)?.as_atom()).unwrap_or("");
                            let mut pts = Vec::new();
                            if let Some(pnode) = child.find("pts").and_then(|n| n.as_list()) {
                                for p in pnode {
                                    if p.tag() == Some("xy") {
                                        if let Some(l) = p.as_list() {
                                            if let (Some(x), Some(y)) = (l.get(1).and_then(|v| v.as_f64()), l.get(2).and_then(|v| v.as_f64())) {
                                                pts.push((x, y));
                                            }
                                        }
                                    }
                                }
                            }
                            match lay {
                                "F.Cu" => f_cu.add_poly(&pts),
                                "In1.Cu" => in1_cu.add_poly(&pts),
                                "In2.Cu" => in2_cu.add_poly(&pts),
                                "B.Cu" => b_cu.add_poly(&pts),
                                _ => {}
                            }
                            zone_poly_count += 1;
                        }
                    }
                }
            }
            Some("footprint") => {
                let flist = match node.as_list() {
                    Some(l) => l,
                    None => continue,
                };
                let fp_name = flist.get(1).and_then(|v| v.as_atom()).unwrap_or("").to_string();
                let fp_layer = node.find("layer").and_then(|n| n.as_list()?.get(1)?.as_atom()).unwrap_or("F.Cu").to_string();
                let is_back = fp_layer == "B.Cu";
                let (fx, fy, frot) = parse_at(node);
                let rad = -frot.to_radians();
                let (cs, sn) = (rad.cos(), rad.sin());
                let xform = |lx: f64, ly: f64| -> (f64, f64) {
                    let ly_m = if is_back { -ly } else { ly };
                    (fx + lx * cs - ly_m * sn, fy + lx * sn + ly_m * cs)
                };

                let mut refdes = String::new();
                let mut value = String::new();
                for child in flist {
                    if child.tag() == Some("property") {
                        if let Some(pl) = child.as_list() {
                            let k = pl.get(1).and_then(|v| v.as_atom()).unwrap_or("");
                            let v = pl.get(2).and_then(|v| v.as_atom()).unwrap_or("");
                            if k == "Reference" { refdes = v.to_string(); }
                            if k == "Value" { value = v.to_string(); }
                        }
                    } else if child.tag() == Some("fp_text") {
                        if let Some(pl) = child.as_list() {
                            let k = pl.get(1).and_then(|v| v.as_atom()).unwrap_or("");
                            let v = pl.get(2).and_then(|v| v.as_atom()).unwrap_or("");
                            if k == "reference" && refdes.is_empty() { refdes = v.to_string(); }
                            if k == "value" && value.is_empty() { value = v.to_string(); }
                        }
                    } else if child.tag() == Some("fp_line") {
                        let lay = child.find("layer").and_then(|n| n.as_list()?.get(1)?.as_atom()).unwrap_or("");
                        if lay == "F.SilkS" || lay == "B.SilkS" {
                            if let (Some((x1, y1)), Some((x2, y2))) = (parse_xy(child, "start"), parse_xy(child, "end")) {
                                let (wx1, wy1) = xform(x1, y1);
                                let (wx2, wy2) = xform(x2, y2);
                                let w = child.find("stroke").and_then(|s| s.find("width")?.as_list()?.get(1)?.as_f64()).unwrap_or(0.12);
                                if lay == "F.SilkS" {
                                    f_silks.add_line(wx1, wy1, wx2, wy2, w.max(0.12));
                                } else {
                                    b_silks.add_line(wx1, wy1, wx2, wy2, w.max(0.12));
                                }
                            }
                        }
                    } else if child.tag() == Some("pad") {
                        let pl = match child.as_list() {
                            Some(l) => l,
                            None => continue,
                        };
                        let ptype = pl.get(2).and_then(|v| v.as_atom()).unwrap_or("");
                        let pshape = pl.get(3).and_then(|v| v.as_atom()).unwrap_or("rect");
                        let (px, py, prot) = parse_at(child);
                        let (sx, sy) = parse_xy(child, "size").unwrap_or((0.5, 0.5));
                        let (wx, wy) = xform(px, py);
                        // KiCad pad angle is absolute in board coordinates if present, else footprint rotation
                        let abs_rot = if prot.abs() > 1e-6 { prot } else { frot };

                        let mut layers: Vec<&str> = Vec::new();
                        if let Some(ll) = child.find("layers").and_then(|n| n.as_list()) {
                            for item in &ll[1..] {
                                if let Some(s) = item.as_atom() {
                                    layers.push(s);
                                }
                            }
                        }
                        let has = |target: &str| {
                            layers.iter().any(|&l| {
                                l == target
                                    || (l == "*.Cu" && target.ends_with(".Cu"))
                                    || (l == "*.Mask" && target.ends_with(".Mask"))
                            })
                        };

                        if ptype != "np_thru_hole" {
                            if has("F.Cu") { f_cu.add_pad_shape(wx, wy, sx, sy, abs_rot, pshape); }
                            if has("In1.Cu") { in1_cu.add_pad_shape(wx, wy, sx, sy, abs_rot, pshape); }
                            if has("In2.Cu") { in2_cu.add_pad_shape(wx, wy, sx, sy, abs_rot, pshape); }
                            if has("B.Cu") { b_cu.add_pad_shape(wx, wy, sx, sy, abs_rot, pshape); }
                            if has("F.Mask") {
                                f_mask.add_pad_shape(wx, wy, sx + 2.0 * MASK_EXPANSION, sy + 2.0 * MASK_EXPANSION, abs_rot, pshape);
                            }
                            if has("B.Mask") {
                                b_mask.add_pad_shape(wx, wy, sx + 2.0 * MASK_EXPANSION, sy + 2.0 * MASK_EXPANSION, abs_rot, pshape);
                            }
                            if has("F.Paste") { f_paste.add_pad_shape(wx, wy, sx, sy, abs_rot, pshape); }
                            if has("B.Paste") { b_paste.add_pad_shape(wx, wy, sx, sy, abs_rot, pshape); }
                        }

                        if let Some(dnode) = child.find("drill").and_then(|n| n.as_list()) {
                            // (drill 1.0) or (drill oval 1.0 2.0)
                            let dval = dnode.get(1).and_then(|v| v.as_f64()).or_else(|| dnode.get(2).and_then(|v| v.as_f64()));
                            if let Some(d) = dval {
                                if ptype == "np_thru_hole" {
                                    npth_drl.add_hole(wx, wy, d);
                                } else {
                                    pth_drl.add_hole(wx, wy, d);
                                }
                            }
                        }
                        pad_count += 1;
                    }
                }

                if !refdes.is_empty() {
                    components.push(ComponentRow {
                        refdes,
                        value,
                        footprint: fp_name,
                        x: fx,
                        y: fy,
                        rot: ((frot % 360.0) + 360.0) % 360.0,
                        layer: if is_back { "Bottom".to_string() } else { "Top".to_string() },
                    });
                }
            }
            _ => {}
        }
    }

    // Write Gerbers + Excellon drill
    let files: &[(&str, String)] = &[
        ("hart_bms_lv-F_Cu.gtl", f_cu.emit()),
        ("hart_bms_lv-In1_Cu.g2l", in1_cu.emit()),
        ("hart_bms_lv-In2_Cu.g3l", in2_cu.emit()),
        ("hart_bms_lv-B_Cu.gbl", b_cu.emit()),
        ("hart_bms_lv-F_Mask.gts", f_mask.emit()),
        ("hart_bms_lv-B_Mask.gbs", b_mask.emit()),
        ("hart_bms_lv-F_Paste.gtp", f_paste.emit()),
        ("hart_bms_lv-B_Paste.gbp", b_paste.emit()),
        ("hart_bms_lv-F_SilkS.gto", f_silks.emit()),
        ("hart_bms_lv-B_SilkS.gbo", b_silks.emit()),
        ("hart_bms_lv-Edge_Cuts.gm1", edge_cuts.emit()),
        ("hart_bms_lv-PTH.drl", pth_drl.emit("PTH drill")),
        ("hart_bms_lv-NPTH.drl", npth_drl.emit("NPTH drill")),
    ];
    for (fname, content) in files {
        fs::write(gerber_dir.join(fname), content).unwrap();
    }

    // Sort components naturally by refdes
    components.sort_by(|a, b| a.refdes.cmp(&b.refdes));
    let chg_refs = charger_block_refs();

    for variant in ["head", "mini"] {
        let vdir = if variant == "head" { &head_dir } else { &mini_dir };
        // Group BOM by (Comment, Footprint, LCSC)
        let mut bom_groups: BTreeMap<(String, String, String, String), Vec<String>> = BTreeMap::new();
        let mut cpl = String::from("Designator,Mid X,Mid Y,Layer,Rotation\n");
        let mut placed_count = 0usize;
        let mut dnp_count = 0usize;

        for c in &components {
            let is_dnp = is_non_placed_pad_only(&c.footprint)
                || (variant == "head" && c.refdes == "J5")
                || (variant == "mini" && chg_refs.contains(c.refdes.as_str()));

            let (ov_val, lcsc, note) = lcsc_lookup(&c.refdes, &c.value, &c.footprint, variant);
            let comment = if !ov_val.is_empty() { ov_val.to_string() } else { c.value.clone() };
            let status = if is_dnp { "DNP" } else { "FIT" };

            bom_groups
                .entry((comment, c.footprint.clone(), if is_dnp { "DNP".to_string() } else { lcsc.to_string() }, format!("{} | {}", status, note)))
                .or_default()
                .push(c.refdes.clone());

            if !is_dnp {
                let _ = writeln!(
                    cpl,
                    "{},{:.4}mm,{:.4}mm,{},{:.1}",
                    c.refdes,
                    c.x,
                    BOARD_H - c.y,
                    c.layer,
                    c.rot
                );
                placed_count += 1;
            } else {
                dnp_count += 1;
            }
        }

        let mut bom = String::from("Comment,Designator,Footprint,Qty,LCSC Part #,Status & Notes\n");
        for ((comment, fp, lcsc, notes), refs) in &bom_groups {
            let joined = refs.join(" ");
            let _ = writeln!(
                bom,
                "\"{}\",\"{}\",\"{}\",{},\"{}\",\"{}\"",
                comment,
                joined,
                fp,
                refs.len(),
                lcsc,
                notes.trim_end_matches(" | ")
            );
        }

        fs::write(vdir.join(format!("BOM_{}.csv", variant)), bom).unwrap();
        fs::write(vdir.join(format!("CPL_{}.csv", variant)), cpl).unwrap();
        println!(
            "Variant {:4}: {} placed components, {} DNP/pad-only -> {}/",
            variant,
            placed_count,
            dnp_count,
            vdir.display()
        );
    }

    println!(
        "Exported 11 RS-274X Gerbers + 2 Excellon drills ({} segs, {} vias, {} zone polys, {} pads) -> {}",
        seg_count,
        via_count,
        zone_poly_count,
        pad_count,
        gerber_dir.display()
    );
}
