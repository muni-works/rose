use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use vcad_ir::ecad::{CopperSource, PadShape, PadType, Pcb, PcbLayer, Trace};

fn dist_pt_seg(px: f64, py: f64, ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
    let dx = bx - ax;
    let dy = by - ay;
    let len2 = dx * dx + dy * dy;
    let t = if len2 < 1e-12 {
        0.0
    } else {
        (((px - ax) * dx + (py - ay) * dy) / len2).clamp(0.0, 1.0)
    };
    (px - (ax + t * dx)).hypot(py - (ay + t * dy))
}

fn seg_hits_pad_box(
    cx: f64,
    cy: f64,
    hx: f64,
    hy: f64,
    ax: f64,
    ay: f64,
    bx: f64,
    by: f64,
    margin: f64,
) -> bool {
    let ex = hx + margin;
    let ey = hy + margin;
    if ax.max(bx) < cx - ex || ax.min(bx) > cx + ex || ay.max(by) < cy - ey || ay.min(by) > cy + ey
    {
        return false;
    }
    let len = (bx - ax).hypot(by - ay);
    let steps = (len / 0.10).ceil().max(1.0) as usize;
    for i in 0..=steps {
        let t = i as f64 / steps as f64;
        let x = ax + (bx - ax) * t;
        let y = ay + (by - ay) * t;
        let dx = ((x - cx).abs() - hx).max(0.0);
        let dy = ((y - cy).abs() - hy).max(0.0);
        if dx.hypot(dy) < margin {
            return true;
        }
    }
    false
}

fn pad_half_extents(f: &vcad_ir::ecad::Footprint, p: &vcad_ir::ecad::Pad) -> (f64, f64) {
    let (w, h) = match p.shape {
        PadShape::Circle { diameter } => (diameter, diameter),
        PadShape::Rect { width, height }
        | PadShape::Oval { width, height }
        | PadShape::RoundRect { width, height, .. } => (width, height),
        PadShape::Custom { .. } => (2.0, 2.0),
    };
    let ang = (f.rotation + p.rotation).to_radians();
    let c = ang.cos().abs();
    let s = ang.sin().abs();
    ((w * c + h * s) * 0.5, (w * s + h * c) * 0.5)
}

fn main() -> anyhow::Result<()> {
    let a1_text = fs::read_to_string("electronics/nerv/place/nerv_card_fin.kicad_pcb")?;
    let a1 = vcad_ecad_symbols::parse_kicad_pcb(&a1_text)
        .map_err(|e| anyhow::anyhow!("parse A1: {e:?}"))?;

    let vcad_text = fs::read_to_string("/tmp/nerv_a2.vcad")?;
    let vcad_val: serde_json::Value = serde_json::from_str(&vcad_text)?;
    let a2: Pcb = serde_json::from_value(vcad_val["pcb"].clone())?;

    let mut pcb = a2.clone();
    pcb.zones = a1.zones.clone();

    let a1_fps: BTreeMap<String, &vcad_ir::ecad::Footprint> =
        a1.footprints.iter().map(|f| (f.reference.clone(), f)).collect();
    let a2_fps: BTreeMap<String, &vcad_ir::ecad::Footprint> =
        a2.footprints.iter().map(|f| (f.reference.clone(), f)).collect();

    let mut new_pads: Vec<(f64, f64, f64, f64, Vec<PcbLayer>, Option<String>)> = Vec::new();
    let mut old_removed_pads: Vec<(f64, f64, Vec<PcbLayer>, String)> = Vec::new();
    let rip_entire_nets: BTreeSet<String> = ["STOP_Q", "STOP_QN"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let swap_net = |name: &str| -> String {
        match name {
            "STOP_PRE" => "STOP_CLR".to_string(),
            "STOP_CLR" => "STOP_PRE".to_string(),
            other => other.to_string(),
        }
    };

    for (refdes, f1) in &a1_fps {
        if !a2_fps.contains_key(refdes) {
            for p in &f1.pads {
                if let Some(n) = &p.net {
                    let pos = vcad_ecad_pcb::geometry::pad_world_position(f1, p);
                    old_removed_pads.push((pos.x, pos.y, p.layers.clone(), n.clone()));
                }
            }
        }
    }

    for (refdes, f2) in &a2_fps {
        if refdes == "J7" {
            continue;
        }
        match a1_fps.get(refdes) {
            None => {
                for p in &f2.pads {
                    let pos = vcad_ecad_pcb::geometry::pad_world_position(f2, p);
                    let (hx, hy) = pad_half_extents(f2, p);
                    new_pads.push((pos.x, pos.y, hx, hy, p.layers.clone(), p.net.clone()));
                }
            }
            Some(f1) => {
                if f1.footprint_name != f2.footprint_name {
                    for p in &f2.pads {
                        let pos = vcad_ecad_pcb::geometry::pad_world_position(f2, p);
                        let (hx, hy) = pad_half_extents(f2, p);
                        new_pads.push((pos.x, pos.y, hx, hy, p.layers.clone(), p.net.clone()));
                    }
                    for p in &f1.pads {
                        if let Some(n) = &p.net {
                            let pos = vcad_ecad_pcb::geometry::pad_world_position(f1, p);
                            old_removed_pads.push((pos.x, pos.y, p.layers.clone(), n.clone()));
                        }
                    }
                } else {
                    let m1: BTreeMap<&str, Option<&str>> = f1
                        .pads
                        .iter()
                        .map(|p| (p.number.as_str(), p.net.as_deref()))
                        .collect();
                    for p2 in &f2.pads {
                        let old_net = m1.get(p2.number.as_str()).copied().flatten();
                        if old_net != p2.net.as_deref() {
                            let pos = vcad_ecad_pcb::geometry::pad_world_position(f2, p2);
                            let (hx, hy) = pad_half_extents(f2, p2);
                            new_pads.push((pos.x, pos.y, hx, hy, p2.layers.clone(), p2.net.clone()));
                            if let Some(on) = old_net {
                                old_removed_pads.push((pos.x, pos.y, p2.layers.clone(), on.to_string()));
                            }
                        }
                    }
                }
            }
        }
    }

    let clr = 0.105;
    let mut kept_traces = Vec::new();
    let mut stripped_nets = BTreeSet::new();
    for t in &a1.traces {
        let t_net = swap_net(&t.net);
        if rip_entire_nets.contains(&t_net) {
            stripped_nets.insert(t_net);
            continue;
        }
        if matches!(t_net.as_str(), "STOP_PRE" | "STOP_CLR")
            && dist_pt_seg(35.50, 4.50, t.start.x, t.start.y, t.end.x, t.end.y) < 2.2
        {
            stripped_nets.insert(t_net);
            continue;
        }
        if t_net == "+3V3"
            && (dist_pt_seg(53.30, 9.50, t.start.x, t.start.y, t.end.x, t.end.y) < 1.5
                || dist_pt_seg(52.285355, 10.985355, t.start.x, t.start.y, t.end.x, t.end.y) < 0.25)
        {
            stripped_nets.insert(t_net);
            continue;
        }
        let mut hit = false;
        for (px, py, layers, onet) in &old_removed_pads {
            if onet == &t_net && layers.contains(&t.layer) {
                if dist_pt_seg(*px, *py, t.start.x, t.start.y, t.end.x, t.end.y) < 0.45 {
                    hit = true;
                    break;
                }
            }
        }
        if !hit {
            for (px, py, hx, hy, layers, pnet) in &new_pads {
                if layers.contains(&t.layer) && pnet.as_deref() != Some(t_net.as_str()) {
                    if seg_hits_pad_box(*px, *py, *hx, *hy, t.start.x, t.start.y, t.end.x, t.end.y, t.width * 0.5 + clr) {
                        hit = true;
                        break;
                    }
                }
            }
        }
        if hit {
            stripped_nets.insert(t_net);
        } else {
            let mut tc = t.clone();
            tc.net = t_net;
            tc.source = Some(CopperSource::Manual);
            kept_traces.push(tc);
        }
    }

    let mut kept_vias = Vec::new();
    for v in &a1.vias {
        let v_net = swap_net(&v.net);
        if rip_entire_nets.contains(&v_net) {
            stripped_nets.insert(v_net);
            continue;
        }
        if matches!(v_net.as_str(), "STOP_PRE" | "STOP_CLR")
            && (v.position.x - 35.50).hypot(v.position.y - 4.50) < 2.2
        {
            stripped_nets.insert(v_net);
            continue;
        }
        if v_net == "+3V3" && (v.position.x - 52.285355).hypot(v.position.y - 10.985355) < 0.15 {
            stripped_nets.insert(v_net);
            continue;
        }
        let mut hit = false;
        for (px, py, hx, hy, _layers, pnet) in &new_pads {
            if pnet.as_deref() != Some(v_net.as_str()) {
                let dx = ((v.position.x - px).abs() - hx).max(0.0);
                let dy = ((v.position.y - py).abs() - hy).max(0.0);
                if dx.hypot(dy) < v.diameter * 0.5 + clr {
                    hit = true;
                    break;
                }
            }
        }
        if hit {
            stripped_nets.insert(v_net);
        } else {
            let mut vc = v.clone();
            vc.net = v_net;
            vc.source = Some(CopperSource::Manual);
            kept_vias.push(vc);
        }
    }

    pcb.traces = kept_traces;
    pcb.vias = kept_vias;
    let (pt, pv) = vcad_ecad_pcb::drc::prune_dangling_copper(&mut pcb);
    println!(
        "Kept {}/{} traces, {}/{} vias (pruned {}t/{}v); collided nets ({}): {:?}",
        pcb.traces.len(),
        a1.traces.len(),
        pcb.vias.len(),
        a1.vias.len(),
        pt,
        pv,
        stripped_nets.len(),
        stripped_nets
    );

    let all_nets: Vec<String> = pcb.nets.iter().map(|n| n.name.clone()).collect();
    let islands = vcad_ecad_pcb::drc::net_islands(&pcb, &all_nets);
    let mut split: Vec<String> = all_nets
        .iter()
        .filter(|n| islands.get(*n).copied().unwrap_or(0) > 1)
        .cloned()
        .collect();
    split.sort();
    println!("Split nets BEFORE ECO routing ({}): {:?}", split.len(), split);

    let mut route_pcb = pcb.clone();
    for f in &mut route_pcb.footprints {
        for (k, p) in f.pads.iter_mut().enumerate() {
            if p.pad_type == PadType::NPTH {
                if let PadShape::Circle { diameter } = &mut p.shape {
                    *diameter += 0.24;
                }
                p.layers = vec![
                    PcbLayer::FCu, PcbLayer::In1Cu, PcbLayer::In2Cu, PcbLayer::In3Cu,
                    PcbLayer::In4Cu, PcbLayer::In5Cu, PcbLayer::In6Cu, PcbLayer::BCu,
                ];
                p.net = Some(format!("~npth~{}~{}", f.reference, k));
            } else if p.net.is_none() && p.layers.iter().any(|l| l.is_copper()) {
                p.net = Some(format!("~nc~{}~{}", f.reference, k));
            }
        }
    }
    route_pcb
        .zones
        .retain(|z| !matches!(z.layer, PcbLayer::FCu | PcbLayer::BCu));

    let mut opts = vcad_ecad_pcb::router::auto::RouteOptions {
        through_vias_only: true,
        effort: 2.0,
        no_route_layers: vec![PcbLayer::In1Cu, PcbLayer::In3Cu],
        ..Default::default()
    };
    opts.pour_policy.pour_power_rails = false;

    // Exact KiCad-DRC-verified zero-collision escape stubs & vias:
    // - INA_VBUS: rev A1 copper kept 100% intact (routes cleanly to D2!)
    // - HS_INP:   U2.3 (53.30, 9.25) -> x=52.16 (0.135mm clear of INA_VBUS & HS_IMON!) -> via (52.30, 4.80)
    //             U7.7 (PC13, 34.83, 20.50) -> inward via (36.12, 20.50) (all-layer clean!)
    // - HS_INP_G: U2.2 (53.30, 9.75) -> (52.40, 9.75) -> pre-existing A1 via slot (52.29, 10.99)
    //             U7.87 (PD6, 43.00, 25.18) -> outward via (43.00, 26.68) (all-layer clean!)
    let manual_stubs = [
        ("INA_VBUS", 53.35, 2.15, 53.20, 1.10),
        ("HS_INP",   53.30, 9.25, 52.35, 9.25),
        ("HS_INP",   52.35, 9.25, 52.16, 9.06),
        ("HS_INP",   52.16, 9.06, 52.16, 4.94),
        ("HS_INP",   52.16, 4.94, 52.30, 4.80),
        ("HS_INP",   34.83, 20.50, 36.12, 20.50),
        ("HS_INP_G", 53.30, 9.75, 52.40, 9.75),
        ("HS_INP_G", 52.40, 9.75, 52.32, 10.99),
        ("HS_INP_G", 43.00, 25.18, 43.00, 26.68),
    ];
    for (net, x0, y0, x1, y1) in manual_stubs {
        let tr = Trace {
            start: vcad_ir::Vec2::new(x0, y0),
            end: vcad_ir::Vec2::new(x1, y1),
            width: if net == "INA_VBUS" { 0.15 } else { 0.10 },
            layer: PcbLayer::BCu,
            net: net.to_string(),
            source: Some(CopperSource::Manual),
        };
        pcb.traces.push(tr.clone());
        route_pcb.traces.push(tr);
    }
    // INA_VBUS In6.Cu hop from clean via (53.20, 1.10) to rev A1 INA_VBUS via (53.591789, 3.479289)
    {
        let tr = Trace {
            start: vcad_ir::Vec2::new(53.20, 1.10),
            end: vcad_ir::Vec2::new(53.591789, 3.479289),
            width: 0.15,
            layer: PcbLayer::In6Cu,
            net: "INA_VBUS".to_string(),
            source: Some(CopperSource::Manual),
        };
        pcb.traces.push(tr.clone());
        route_pcb.traces.push(tr);
    }

    let manual_vias = [
        ("INA_VBUS", 53.20, 1.10),
        ("HS_INP",   52.30, 4.80),
        ("HS_INP",   36.12, 20.50),
        ("HS_INP_G", 52.32, 10.99),
        ("HS_INP_G", 43.00, 26.68),
    ];
    for (net, vx, vy) in manual_vias {
        let v = vcad_ir::ecad::Via {
            position: vcad_ir::Vec2::new(vx, vy),
            diameter: 0.35,
            drill: 0.15,
            start_layer: PcbLayer::FCu,
            end_layer: PcbLayer::BCu,
            net: net.to_string(),
            via_type: Default::default(),
            source: Some(CopperSource::Manual),
        };
        pcb.vias.push(v.clone());
        route_pcb.vias.push(v);
    }

    let push_via_term = |rp: &mut Pcb, name: &str, net: &str, x: f64, y: f64| {
        rp.footprints.push(vcad_ir::ecad::Footprint {
            reference: name.to_string(),
            value: String::new(),
            footprint_name: "via".to_string(),
            position: vcad_ir::Vec2::new(x, y),
            rotation: 0.0,
            front: true,
            pads: vec![vcad_ir::ecad::Pad {
                number: "1".to_string(),
                pad_type: PadType::THT,
                shape: PadShape::Circle { diameter: 0.35 },
                position: vcad_ir::Vec2::new(0.0, 0.0),
                rotation: 0.0,
                drill: Some(vcad_ir::ecad::DrillSpec { diameter: 0.15, oval: false, oval_height: None }),
                net: Some(net.to_string()),
                layers: vec![PcbLayer::FCu, PcbLayer::In2Cu, PcbLayer::In4Cu, PcbLayer::In5Cu, PcbLayer::In6Cu, PcbLayer::BCu],
            }],
            graphics: vec![],
            model_3d: None,
            properties: Default::default(),
        });
    };

    let mask_pad = |rp: &mut Pcb, refdes: &str, pad_num: &str, new_net: &str| {
        if let Some(f) = rp.footprints.iter_mut().find(|f| f.reference == refdes) {
            if let Some(p) = f.pads.iter_mut().find(|p| p.number == pad_num) {
                p.net = Some(new_net.to_string());
            }
        }
    };

    for priority_net in ["STOP_Q", "HS_INP", "HS_INP_G"] {
        if split.iter().any(|n| n == priority_net) {
            if priority_net == "HS_INP" {
                mask_pad(&mut route_pcb, "U2", "3", "~esc_inp1");
                mask_pad(&mut route_pcb, "U7", "7", "~esc_inp2");
                push_via_term(&mut route_pcb, "~via_inp1", "HS_INP", 52.30, 4.80);
                push_via_term(&mut route_pcb, "~via_inp2", "HS_INP", 36.12, 20.50);
            } else if priority_net == "HS_INP_G" {
                mask_pad(&mut route_pcb, "U2", "2", "~esc_inpg1");
                mask_pad(&mut route_pcb, "U7", "87", "~esc_inpg2");
                push_via_term(&mut route_pcb, "~via_inpg1", "HS_INP_G", 52.32, 10.99);
                push_via_term(&mut route_pcb, "~via_inpg2", "HS_INP_G", 43.00, 26.68);
            }
            let mut opts1 = opts.clone();
            opts1.effort = 3.0;
            let p1_nets = vec![priority_net.to_string()];
            let res1 = vcad_ecad_pcb::router::auto::route_all_with_opts(&route_pcb, 0.10, &p1_nets, &opts1);
            route_pcb.footprints.retain(|f| !f.reference.starts_with("~via_"));
            if priority_net == "HS_INP" {
                mask_pad(&mut route_pcb, "U2", "3", "HS_INP");
                mask_pad(&mut route_pcb, "U7", "7", "HS_INP");
            } else if priority_net == "HS_INP_G" {
                mask_pad(&mut route_pcb, "U2", "2", "HS_INP_G");
                mask_pad(&mut route_pcb, "U7", "87", "HS_INP_G");
            }
            println!(
                "Pass 1 ({priority_net} @ 0.10mm): {:.1}%, +{}t/+{}v, unrouted={:?}",
                res1.routability * 100.0,
                res1.traces.len(),
                res1.vias.len(),
                res1.unrouted_nets
            );
            for d in &res1.diagnostics {
                println!(
                    "  p1 diag {} ({:.2},{:.2})->({:.2},{:.2}) blocked by {:?}",
                    d.net, d.from.x, d.from.y, d.to.x, d.to.y, d.blocking_nets
                );
            }
            let sized1 = pcb.clone();
            for t in &res1.traces {
                let tr = Trace {
                    start: t.start,
                    end: t.end,
                    width: t.width,
                    layer: t.layer,
                    net: t.net.clone(),
                    source: Some(CopperSource::Manual),
                };
                pcb.traces.push(tr.clone());
                route_pcb.traces.push(tr);
            }
            for v in &res1.vias {
                let bv = v.to_board_via(&sized1, Some(CopperSource::Manual));
                pcb.vias.push(bv.clone());
                route_pcb.vias.push(bv);
            }
            split.retain(|n| n != priority_net);
        }
    }

    let res = vcad_ecad_pcb::router::auto::route_all_with_opts(&route_pcb, 0.10, &split, &opts);
    println!(
        "vcad ECO route: {:.1}% routability, +{} traces, +{} vias, unrouted ({}): {:?}",
        res.routability * 100.0,
        res.traces.len(),
        res.vias.len(),
        res.unrouted_nets.len(),
        res.unrouted_nets
    );
    for d in &res.diagnostics {
        println!(
            "  diag {} ({:.2},{:.2})->({:.2},{:.2}) blocked by {:?}",
            d.net, d.from.x, d.from.y, d.to.x, d.to.y, d.blocking_nets
        );
    }

    pcb.traces.extend(res.traces.iter().map(|t| Trace {
        start: t.start,
        end: t.end,
        width: t.width,
        layer: t.layer,
        net: t.net.clone(),
        source: Some(CopperSource::Autoroute),
    }));
    let sized = pcb.clone();
    pcb.vias.extend(
        res.vias
            .iter()
            .map(|v| v.to_board_via(&sized, Some(CopperSource::Autoroute))),
    );
    route_pcb.traces.extend(res.traces.iter().map(|t| Trace {
        start: t.start,
        end: t.end,
        width: t.width,
        layer: t.layer,
        net: t.net.clone(),
        source: Some(CopperSource::Autoroute),
    }));
    route_pcb.vias.extend(
        res.vias
            .iter()
            .map(|v| v.to_board_via(&sized, Some(CopperSource::Autoroute))),
    );

    // Pass 2: route local +5V_BK and +5V around U28 (12.50, 49.50), R85, C89!
    for rail in ["+5V_BK", "+5V"] {
        let mut saved: Vec<(usize, usize, Option<String>)> = Vec::new();
        for (fi, f) in route_pcb.footprints.iter_mut().enumerate() {
            if f.position.x > 22.0 || f.position.y < 38.0 {
                for (pi, p) in f.pads.iter_mut().enumerate() {
                    if p.net.as_deref() == Some(rail) {
                        saved.push((fi, pi, p.net.clone()));
                        p.net = Some(format!("~far_{rail}_{fi}_{pi}"));
                    }
                }
            }
        }
        if rail == "+5V" {
            // Expose the local +5V B.Cu trace near (15.72, 46.475) via a local +5V pad inside x<22,y>38 (C20/C21/etc. already in x<22,y>38!)
            // Also check if any +5V pad is in x<22,y>38 besides U28.1/U28.2:
            push_via_term(&mut route_pcb, "~via_5v_loc", "+5V", 15.72, 46.475);
        }
        let mut opts2 = opts.clone();
        opts2.effort = 3.0;
        let r2 = vcad_ecad_pcb::router::auto::route_all_with_opts(
            &route_pcb,
            0.20,
            &[rail.to_string()],
            &opts2,
        );
        route_pcb.footprints.retain(|f| !f.reference.starts_with("~via_"));
        for (fi, pi, orig) in saved {
            route_pcb.footprints[fi].pads[pi].net = orig;
        }
        println!(
            "Pass 2 ({rail} @ 0.20mm): {:.1}%, +{}t/+{}v, unrouted={:?}",
            r2.routability * 100.0,
            r2.traces.len(),
            r2.vias.len(),
            r2.unrouted_nets
        );
        for d in &r2.diagnostics {
            println!("  p2 diag {} ({:.2},{:.2})->({:.2},{:.2}) blocked by {:?}", d.net, d.from.x, d.from.y, d.to.x, d.to.y, d.blocking_nets);
        }
        let sized2 = pcb.clone();
        for t in &r2.traces {
            let tr = Trace {
                start: t.start,
                end: t.end,
                width: t.width,
                layer: t.layer,
                net: t.net.clone(),
                source: Some(CopperSource::Autoroute),
            };
            pcb.traces.push(tr.clone());
            route_pcb.traces.push(tr);
        }
        for v in &r2.vias {
            let bv = v.to_board_via(&sized2, Some(CopperSource::Autoroute));
            pcb.vias.push(bv.clone());
            route_pcb.vias.push(bv);
        }
    }

    // Exact-pad-center snapper for autorouted SMD pads
    let mut snap_traces = Vec::new();
    for f in &pcb.footprints {
        for p in &f.pads {
            if p.pad_type != PadType::SMD {
                continue;
            }
            let Some(net) = &p.net else { continue };
            if matches!(net.as_str(), "GND" | "+3V3" | "VBUS48" | "VIN") {
                continue;
            }
            let pos = vcad_ecad_pcb::geometry::pad_world_position(f, p);
            let mut best: Option<(f64, PcbLayer, vcad_ir::Vec2)> = None;
            for t in &pcb.traces {
                if &t.net != net || !p.layers.contains(&t.layer) {
                    continue;
                }
                for pt in [t.start, t.end] {
                    let d = (pt.x - pos.x).hypot(pt.y - pos.y);
                    if best.map_or(true, |b| d < b.0) {
                        best = Some((d, t.layer, pt));
                    }
                }
            }
            if let Some((d, layer, pt)) = best {
                if d > 0.02 && d < 0.35 {
                    snap_traces.push(Trace {
                        start: pt,
                        end: pos,
                        width: 0.10,
                        layer,
                        net: net.clone(),
                        source: Some(CopperSource::Autoroute),
                    });
                }
            }
        }
    }
    println!("Added {} exact-pad-center landing stubs", snap_traces.len());
    pcb.traces.extend(snap_traces);

    let (pt2, pv2) = vcad_ecad_pcb::drc::prune_dangling_copper(&mut pcb);
    println!("Final prune: {}t/{}v", pt2, pv2);

    let islands_after = vcad_ecad_pcb::drc::net_islands(&pcb, &all_nets);
    let mut split_after: Vec<String> = all_nets
        .iter()
        .filter(|n| islands_after.get(*n).copied().unwrap_or(0) > 1)
        .cloned()
        .collect();
    split_after.sort();
    println!(
        "Split nets AFTER ECO routing ({}): {:?}",
        split_after.len(),
        split_after
    );

    fs::write("/tmp/nerv_eco_routed.pcb.json", serde_json::to_string(&pcb)?)?;
    fs::write(
        "/tmp/nerv_eco_routed.kicad_pcb",
        vcad_ecad_symbols::write_kicad_pcb_for_project(&pcb),
    )?;
    Ok(())
}
