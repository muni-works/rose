// kywy joint torque sizing against the Hiwonder LX-225.
// Quasi-static, planar, with a dynamic factor. Port of kywy/sizing.py.
// Everything here is modelled; LX-225 torque is a reseller figure, and its continuous
// rating is assumed. Cam accepted the continuous margin on 2026-12-22.

fn main() {
    const G: f64 = 9.81;
    const KGCM: f64 = 0.0980665; // N.m per kg.cm
    const LX225_PEAK: f64 = 25.0 * KGCM; // 2.45 N.m at 7.4 V
    const LX225_CONT: f64 = LX225_PEAK / 3.0; // ASSUMED continuous
    const V_SCALE: f64 = 7.2 / 7.4;

    let masses: [(&str, f64); 8] = [
        ("13x LX-225 (63 g each, reseller)", 13.0 * 63.0),
        ("hart mini pack, print-ready case (E)", 280.0),
        ("nerv LV + nogn mini (RK1) + heatsink", 170.0),
        ("egg shells, ASA 2.5 mm, egg x1.2", 275.0),
        ("head shell + bill", 55.0),
        ("brackets, links, hip frame, PETG (solid CAD)", 198.0),
        ("feet, TPU", 40.0),
        ("wiring, fasteners, speaker, LED", 80.0),
    ];
    let m_total: f64 = masses.iter().map(|(_, g)| g).sum::<f64>() / 1000.0;
    // One leg below the hip yaw: 5 servos, 3 u_brackets + thigh + shin (71 g before the link pockets were opened), foot.
    let m_leg = (5.0 * 63.0 + 71.0 + 20.0) / 1000.0;
    let m_upper = m_total - 2.0 * m_leg;

    let thigh = 48.0;
    let shin = 46.0;
    let hip_y = 34.0;
    let hip = 25.0_f64.to_radians();
    let _knee = 50.0_f64.to_radians();
    let dyn_factor = 2.0;

    println!(
        "mass {:.2} kg (upper body {:.2}, each leg {:.2})",
        m_total, m_upper, m_leg
    );
    println!(
        "LX-225 at 7.2 V: peak {:.2} N.m, continuous (assumed) {:.2} N.m\n",
        LX225_PEAK * V_SCALE,
        LX225_CONT * V_SCALE
    );
    println!(
        "{:<34} {:>5} {:>5}  {:>5} {:>5}",
        "case", "stat", "x2", "%cont", "%peak"
    );

    let w = m_total * G;
    let rows: [(&str, f64, &str); 7] = [
        (
            "knee, double support",
            w / 2.0 * shin * hip.sin() / 1000.0,
            "half weight per leg",
        ),
        (
            "knee, single support",
            (w - m_leg * G) * shin * hip.sin() / 1000.0,
            "whole body on one leg",
        ),
        (
            "ankle pitch, single support",
            (w - m_leg * G) * 0.012,
            "CoM within 12 mm of ankle (E)",
        ),
        (
            "hip roll, weight shift",
            (m_upper * G) * hip_y / 1000.0,
            "upper body 34 mm off the stance hip",
        ),
        (
            "hip pitch, swing leg held out",
            m_leg * G * (thigh + shin) / 2.0 / 1000.0,
            "leg straight out, worst case",
        ),
        (
            "knee, crouch to probe (60 mm low)",
            w / 2.0 * 0.040,
            "knee 40 mm off the load line (E)",
        ),
        (
            "neck pitch, head + bill out",
            0.12 * G * 0.075,
            "120 g head at 75 mm (E)",
        ),
    ];

    let cont = LX225_CONT * V_SCALE;
    let peak = LX225_PEAK * V_SCALE;
    let mut worst = 0.0_f64;
    for (name, tau, note) in rows {
        let t = tau * dyn_factor;
        let p = t / peak;
        if p > worst {
            worst = p;
        }
        println!(
            "{:<34} {:>5.2} {:>5.2}  {:>5.0}% {:>4.0}%   {}",
            name,
            tau,
            t,
            t / cont * 100.0,
            t / peak * 100.0,
            note
        );
    }
    println!(
        "\nbinding: {:.0}% of peak with x{} dynamics. {}",
        worst * 100.0,
        dyn_factor,
        if worst < 0.6 {
            "LX-225 is adequate everywhere."
        } else {
            "LX-225 is marginal: see README."
        }
    );
}
