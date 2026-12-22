//! frog pro in phyz: floating base, 12 revolute joints, paw-ground contact, PD tracking of a scripted
//! sequence (stand up, flex ab/ad, hip, knee, trot, stand). Writes out/traj.json (30 fps) for the vcad render.
//!
//! Geometry and masses from frog/out/pro/geometry.json and frog/out/sizing.json (v2, frozen) (pro: RS03 ab/ad, RS06 hip + knee,
//! 17.5 kg). Joint conventions match v2 legu.py (deleted): hip q = thigh angle from straight down (+ = foot forward,
//! stance -38.7 deg, knee behind); knee q = 180 - interior angle (stance 77.5 deg, stops 68..144);
//! ab/ad q + = foot out, both sides.
use phyz::Simulator;
use phyz_contact::ContactMaterial;
use phyz_mjcf::MjcfLoader;
use std::f64::consts::PI;
use std::fmt::Write as _;

const HX: f64 = 0.2787; // hip x
const YAB: f64 = 0.052; // ab/ad axis y
const YC: f64 = 0.1378; // leg plane y
const L: f64 = 0.200; // thigh = shin
const PAW: f64 = 0.025; // paw radius (hip_z 337 = 312 + paw)
const H0: f64 = 0.312; // stance: hip to paw centre
// mass split [model]: total 17.5 kg; per leg yoke + RS06 hip + RS06 knee 1.61, thigh 0.30, shin 0.15, paw 0.05
const M_BODY: f64 = 9.06;
const TAU: [f64; 3] = [60.0, 36.0, 52.0]; // ab/ad RS03 peak; hip RS06 peak; knee RS06 peak x ~1.45 (linkage, mid-stroke) [model]
const KNEE_LO: f64 = 68.0 * PI / 180.0; // knee interior 112 deg (hard stop)
const KNEE_HI: f64 = 144.0 * PI / 180.0; // interior 36 deg
const LEGS: [(&str, f64, f64); 4] = [("fl", 1.0, 1.0), ("fr", 1.0, -1.0), ("rl", -1.0, 1.0), ("rr", -1.0, -1.0)];

fn mjcf() -> String {
    let mut s = String::new();
    s += r#"<mujoco model="frog-pro"><compiler angle="radian"/><option gravity="0 0 -9.81" timestep="0.001"/>
<default><joint damping="0.4" armature="0.012"/><geom friction="0.9 0.01 0.01"/></default><worldbody>
<body name="torso" pos="0 0 0"><freejoint name="root"/>"#;
    write!(s, r#"<geom name="torso_g" type="box" size="0.30 0.11 0.07" pos="0 0 0.03" mass="{M_BODY}"/>"#).unwrap();
    for (n, xs, ys) in LEGS {
        let lim = (-0.45, 0.45);
        write!(
            s,
            r#"<body name="abad_{n}" pos="{:.4} {:.4} 0"><joint name="abad_{n}_j" type="hinge" axis="{xs_} 0 0" range="{} {}"/>
<geom type="capsule" fromto="0 0 0 0 {:.4} 0" size="0.045" mass="1.61" contype="0" conaffinity="0"/>
<body name="thigh_{n}" pos="0 {:.4} 0"><joint name="hip_{n}_j" type="hinge" axis="0 -1 0" range="-2.2 1.6"/>
<geom type="capsule" fromto="0 0 0 0 0 {:.4}" size="0.02" mass="0.30" contype="0" conaffinity="0"/>
<body name="shin_{n}" pos="0 0 {:.4}"><joint name="knee_{n}_j" type="hinge" axis="0 -1 0" range="{KNEE_LO:.4} {KNEE_HI:.4}"/>
<geom type="capsule" fromto="0 0 0 0 0 {:.4}" size="0.012" mass="0.15" contype="0" conaffinity="0"/>
<geom name="paw_{n}" type="sphere" pos="0 0 {:.4}" size="{PAW}" mass="0.05"/>
</body></body></body>"#,
            xs * HX, ys * YAB, lim.0, lim.1, ys * (YC - YAB), ys * (YC - YAB), -L, -L, -L, -L,
            xs_ = ys,
        )
        .unwrap();
        let _ = xs;
    }
    s += "</body></worldbody></mujoco>";
    s
}

/// leg IK in the leg plane: foot (fx, fz) from the hip (fz < 0), knee behind. -> (hip, knee)
fn ik(fx: f64, fz: f64) -> (f64, f64) {
    let d = (fx * fx + fz * fz).sqrt().clamp(0.05, 2.0 * L - 1e-4);
    let kq_int = ((2.0 * L * L - d * d) / (2.0 * L * L)).clamp(-1.0, 1.0).acos();
    let a1 = (d / (2.0 * L)).clamp(-1.0, 1.0).acos();
    let phi = fx.atan2(-fz);
    (phi - a1, PI - kq_int)
}

fn smooth(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// the script: per leg (ab/ad, foot x, foot z) in the hip frame, plus a label
fn script(t: f64, vx_cmd: &mut f64, vx: f64) -> ([(f64, f64, f64); 4], &'static str) {
    let mut out = [(0.0, 0.0, -H0); 4];
    let crouch = 0.17;
    let (label, h) = if t < 2.0 {
        ("stand up", crouch + (H0 - crouch) * smooth((t - 0.5) / 1.4))
    } else if t < 9.5 && t >= 7.0 {
        let p = (t - 7.0) / 2.5;
        ("knee: squat", H0 - 0.09 * (PI * p).sin().powi(2))
    } else {
        ("", H0)
    };
    for o in out.iter_mut() {
        o.2 = -h;
    }
    let mut label = label;
    if (2.0..4.5).contains(&t) {
        label = "ab/ad: out / in";
        let a = 0.22 * (2.0 * PI * (t - 2.0) / 2.5).sin();
        for o in out.iter_mut() {
            o.0 = a;
        }
    } else if (4.5..7.0).contains(&t) {
        label = "hip: fore / aft";
        let x = 0.07 * (2.0 * PI * (t - 4.5) / 2.5).sin();
        for o in out.iter_mut() {
            o.1 = x;
        }
    } else if (10.0..17.5).contains(&t) {
        label = "trot";
        let tt = t - 10.0;
        *vx_cmd = 0.30 * smooth(tt / 2.0) * (1.0 - smooth((tt - 6.0) / 1.2));
        let period = 0.40;
        let stride = *vx_cmd * period / 2.0; // stance covers half the period
        for (i, o) in out.iter_mut().enumerate() {
            let ph = (tt / period + if i == 0 || i == 3 { 0.0 } else { 0.5 }).fract();
            let amp = smooth(tt / 0.8) * (1.0 - smooth((tt - 6.6) / 0.8));
            if ph < 0.5 {
                // swing: back to front, lifted
                let s = ph / 0.5;
                o.1 = stride * (s - 0.5) + 0.0 * vx;
                o.2 = -H0 + amp * 0.055 * (PI * s).sin();
            } else {
                let s = (ph - 0.5) / 0.5;
                o.1 = stride * (0.5 - s);
            }
        }
    } else if t >= 17.5 {
        label = "stand";
        *vx_cmd = 0.0;
    } else if (9.5..10.0).contains(&t) {
        label = "hold";
    }
    (out, label)
}

fn rodrigues(w: [f64; 3]) -> [[f64; 3]; 3] {
    let th = (w[0] * w[0] + w[1] * w[1] + w[2] * w[2]).sqrt();
    if th < 1e-12 {
        return [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    }
    let k = [w[0] / th, w[1] / th, w[2] / th];
    let (s, c) = th.sin_cos();
    let v = 1.0 - c;
    [
        [c + k[0] * k[0] * v, k[0] * k[1] * v - k[2] * s, k[0] * k[2] * v + k[1] * s],
        [k[1] * k[0] * v + k[2] * s, c + k[1] * k[1] * v, k[1] * k[2] * v - k[0] * s],
        [k[2] * k[0] * v - k[1] * s, k[2] * k[1] * v + k[0] * s, c + k[2] * k[2] * v],
    ]
}

pub struct Walk {
    pub xml: String,
    pub traj: String,
    pub summary: String,
}

/// run the scripted 20 s sequence; returns the MJCF, traj.json text and a one-line summary
pub fn run() -> Walk {
    let xml = mjcf();
    let model = MjcfLoader::from_xml_str(&xml).expect("mjcf").build_model();
    assert_eq!(model.nv, 18, "6 free + 12 hinge");
    let sim = Simulator::new();
    let mut st = model.default_state();
    let mut mat = ContactMaterial::default();
    mat.friction = 0.9;

    // start crouched, paws on the floor
    let (hc, kc) = ik(0.0, -0.17);
    for i in 0..4 {
        st.q[6 + 3 * i + 1] = hc;
        st.q[6 + 3 * i + 2] = kc;
    }
    st.q[5] = 0.17 + PAW + 0.002;

    let dt: f64 = model.dt;
    let n = (20.0 / dt) as usize;
    let every = (1.0 / 30.0 / dt).round() as usize;
    let (kp, kd) = ([140.0, 160.0, 160.0], [2.0, 2.5, 2.5]);
    let mut peak = [0.0f64; 3];
    let mut vx_cmd = 0.0;
    let (mut px_prev, mut vx_f) = (0.0f64, 0.0f64);
    let mut frames = String::from("[");
    let mut min_z: f64 = 1.0;
    let mut max_tilt: f64 = 0.0;
    for k in 0..=n {
        let t = k as f64 * dt;
        let vx = if k > 0 { (st.q[3] - px_prev) / dt } else { 0.0 };
        vx_f = 0.98 * vx_f + 0.02 * vx;
        px_prev = st.q[3];
        let (tg, label) = script(t, &mut vx_cmd, vx_f);
        // attitude: body roll/pitch from the base rotation; level it by trimming each leg's height
        let w = [st.q[0], st.q[1], st.q[2]];
        let r = rodrigues(w);
        let pitch = (-r[2][0]).asin();
        let roll = r[2][1].atan2(r[2][2]);
        max_tilt = max_tilt.max(pitch.abs().max(roll.abs()));
        min_z = min_z.min(st.q[5]);
        for (i, (_, xs, ys)) in LEGS.iter().enumerate() {
            let (ab, fx, mut fz) = tg[i];
            fz += 0.6 * (xs * HX * pitch.sin() - ys * YC * roll.sin()) * if t > 1.5 { 1.0 } else { 0.0 };
            let (hq, kq) = ik(fx, fz);
            let qt = [ab, hq, kq.clamp(KNEE_LO + 0.02, KNEE_HI - 0.02)];
            for j in 0..3 {
                let di = 6 + 3 * i + j;
                let tau = (kp[j] * (qt[j] - st.q[di]) - kd[j] * st.v[di]).clamp(-TAU[j], TAU[j]);
                peak[j] = peak[j].max(tau.abs());
                st.ctrl[di] = tau;
            }
        }
        for d in 0..6 {
            st.ctrl[d] = 0.0;
        }
        if k % every == 0 {
            let yaw = r[1][0].atan2(r[0][0]);
            let mut js = String::new();
            for i in 0..12 {
                write!(js, "{}{:.5}", if i > 0 { "," } else { "" }, st.q[6 + i]).unwrap();
            }
            write!(
                frames,
                "{}{{\"t\":{:.4},\"label\":\"{}\",\"pos\":[{:.5},{:.5},{:.5}],\"ypr\":[{:.5},{:.5},{:.5}],\"q\":[{}]}}",
                if k > 0 { ",\n" } else { "" },
                t, label, st.q[3], st.q[4], st.q[5], yaw, pitch, roll, js
            )
            .unwrap();
        }
        if k == n {
            break;
        }
        sim.step_with_contacts(&model, &mut st, 0.0, &mat);
        if !st.q[5].is_finite() {
            panic!("diverged at t={t:.3}");
        }
    }
    frames += "]";
    let names = ["abad", "hip", "knee"];
    let mut legs = String::new();
    for (i, (n, _, _)) in LEGS.iter().enumerate() {
        for (j, nm) in names.iter().enumerate() {
            write!(legs, "{}\"{nm}_{n}\"", if i + j > 0 { "," } else { "" }).unwrap();
        }
    }
    let stance = {
        let (h, k) = ik(0.0, -H0);
        format!("[0.0,{h:.5},{k:.5}]")
    };
    let traj = format!(
            "{{\"fps\":30,\"joints\":[{legs}],\"stance\":{stance},\"peak_tau\":[{:.1},{:.1},{:.1}],\"tau_lim\":[{},{},{}],\"frames\":{frames}}}",
            peak[0], peak[1], peak[2], TAU[0], TAU[1], TAU[2]
    );
    let summary = format!(
        "end x {:.3} m  y {:.3}  z {:.3}  min z {:.3}  max tilt {:.1} deg  peak tau ab/ad {:.1}/{}  hip {:.1}/{}  knee {:.1}/{}",
        st.q[3], st.q[4], st.q[5], min_z, max_tilt.to_degrees(), peak[0], TAU[0], peak[1], TAU[1], peak[2], TAU[2]
    );
    Walk { xml, traj, summary }
}
