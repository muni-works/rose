use std::fs;
fn main() {
    let s = fs::read_to_string("electronics/nerv/place/nerv_card_fin.kicad_pcb").unwrap();
    let st = s.find("\"nerv:NERV_SILK_FRONT\"").unwrap();
    let en = s[st..].find("\t(footprint ").unwrap() + st;
    let block = &s[st..en];
    let (mut swd, mut neck) = (0, 0);
    for (idx, line) in block.lines().enumerate() {
        if !line.contains("(fp_line") { continue; }
        let nums: Vec<f64> = line.split(|c: char| !c.is_ascii_digit() && c != '.' && c != '-')
            .filter_map(|t| t.parse().ok()).collect();
        if nums.len() >= 4 {
            let (x1, y1, x2, y2) = (nums[0]+42.5, nums[1]+28.0, nums[2]+42.5, nums[3]+28.0);
            if x1 > 65.0 && x1 < 74.0 && y1 > 5.0 && y1 < 11.0 {
                swd += 1;
                if swd <= 5 { println!("SWD  line {}: ({:.2},{:.2})->({:.2},{:.2})", idx, x1, y1, x2, y2); }
            }
            if x1 > 69.0 && x1 < 78.0 && y1 > 51.0 && y1 < 56.0 {
                neck += 1;
                if neck <= 5 { println!("NECK line {}: ({:.2},{:.2})->({:.2},{:.2})", idx, x1, y1, x2, y2); }
            }
        }
    }
    println!("Total SWD strokes={} NECK strokes={}", swd, neck);
}
