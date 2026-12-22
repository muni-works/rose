//! frog v2 leg kinematics: the knee four-bar (hip-axis knee motor -> crank -> pushrod -> shin lobe) and the
//! y stack that sets the ab/ad lever. Ported from the deleted `frog/legu.py` (kinematics only; the plate CAD is
//! not ported, r8 is Loon). Leg frame: x fore, z up, mm; angles in degrees.
//! th = thigh angle from straight down (+ = foot side forward; knees back -> th < 0); kq = knee interior angle.
use serde::Deserialize;

/// the one plate stock, mm (rose body/leg.py)
pub const T: f64 = 3.2;

/// RobStride envelope [manual]: can diameter, length (mm), mass (kg)
#[derive(Clone, Copy, Debug)]
pub struct Mot {
    pub d: f64,
    pub l: f64,
    pub kg: f64,
}

pub fn mot(name: &str) -> Mot {
    match name {
        "rs02" => Mot { d: 78.5, l: 41.5, kg: 0.380 },
        "rs06" => Mot { d: 82.6, l: 49.0, kg: 0.621 },
        "rs03" => Mot { d: 98.0, l: 54.1, kg: 0.900 },
        "rs04" => Mot { d: 120.0, l: 52.2, kg: 1.420 },
        _ => panic!("unknown motor {name}"),
    }
}

/// knee pushrod per knee motor [est, catalogue class]: tube OD, wall (None = solid), material; rod-end pin
/// diameter, eye OD, ball width; crank + shin layers of 3.2 mm; knee axle diameter
#[derive(Clone, Copy, Debug)]
pub struct Rod {
    pub tube: (f64, Option<f64>, &'static str),
    pub pin: f64,
    pub rod_end: &'static str,
    pub eye: f64,
    pub ball: f64,
    pub lay: u32,
    pub axle: f64,
}

pub fn rod(knee_motor: &str) -> Rod {
    match knee_motor {
        "rs02" => Rod {
            tube: (10.0, None, "6061-T6 solid rod, ends drilled + tapped M6 (RH / LH)"),
            pin: 6.0,
            rod_end: "M6 male rod end, PTFE-lined (POSA6 class), RH + LH",
            eye: 18.0,
            ball: 8.0,
            lay: 2,
            axle: 8.0,
        },
        "rs06" => Rod {
            tube: (12.0, None, "6061-T6 solid rod, ends drilled + tapped M8 (RH / LH)"),
            pin: 8.0,
            rod_end: "M8 male rod end, PTFE-lined (POSA8 class), RH + LH",
            eye: 24.0,
            ball: 10.0,
            lay: 2,
            axle: 8.0,
        },
        "rs03" => Rod {
            tube: (14.0, None, "6061-T6 solid rod, ends drilled + tapped M8 (RH / LH)"),
            pin: 8.0,
            rod_end: "M8 male rod end, PTFE-lined (POSA8 class), RH + LH",
            eye: 24.0,
            ball: 10.0,
            lay: 2,
            axle: 10.0,
        },
        "rs04" => Rod {
            tube: (16.0, None, "6061-T6 solid rod, ends drilled + tapped M10 (RH / LH)"),
            pin: 10.0,
            rod_end: "M10 male rod end, PTFE-lined (POSA10 class), RH + LH",
            eye: 28.0,
            ball: 14.0,
            lay: 2,
            axle: 12.0,
        },
        _ => panic!("unknown motor {knee_motor}"),
    }
}

/// frozen v2 `frog/out/<v>/geometry.json` (the fields the analysis reads)
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Geometry {
    pub mot: String,
    pub ab: String,
    #[serde(rename = "LT")]
    pub lt: f64,
    #[serde(rename = "LS")]
    pub ls: f64,
    #[serde(rename = "CR")]
    pub cr: f64,
    #[serde(rename = "CR2")]
    pub cr2: f64,
    pub lobe: f64,
    pub pick: f64,
    pub hip_x: f64,
    pub y_ab: f64,
    pub leg_plane: f64,
    pub abad_lever: f64,
    pub knee_ratio_stance: f64,
    pub hip_z: f64,
}

pub type P2 = (f64, f64);

/// point at distance r, angle a (deg) from straight down (+ toward +x)
pub fn pol(r: f64, a_deg: f64) -> P2 {
    let a = a_deg.to_radians();
    (r * a.sin(), -r * a.cos())
}

/// intersection of two circles; pick (+1 / -1) chooses the side
pub fn circ_int(p0: P2, r0: f64, p1: P2, r1: f64, pick: f64) -> P2 {
    let ((x0, z0), (x1, z1)) = (p0, p1);
    let d = (x1 - x0).hypot(z1 - z0);
    let a = (r0 * r0 - r1 * r1 + d * d) / (2.0 * d);
    let h = (r0 * r0 - a * a).max(0.0).sqrt();
    let (xm, zm) = (x0 + a * (x1 - x0) / d, z0 + a * (z1 - z0) / d);
    (xm + pick * h * (z1 - z0) / d, zm - pick * h * (x1 - x0) / d)
}

#[derive(Clone, Debug)]
pub struct Leg {
    pub mot: String,
    pub lt: f64,
    pub ls: f64,
    pub cr: f64,
    pub cr2: f64,
    pub lobe: f64,
    pub pick: f64,
    pub rod: Rod,
    pub y_ab: f64,
    /// leg plane (shin centre) y, from the plate stack
    pub c: f64,
    /// ab/ad lever: leg plane to the ab/ad axis, mm
    pub lever: f64,
    /// pushrod pin-to-pin, fixed at the reference stance
    pub rod_len: f64,
}

impl Leg {
    pub fn new(mot_name: &str, ab_name: &str, lt: f64, ls: f64, cr: f64, cr2: f64, lobe: f64, pick: f64) -> Leg {
        let (m, a) = (mot(mot_name), mot(ab_name));
        let rd = rod(mot_name);
        // y stack (outward +), from the ab/ad axis plane; legu.py's stack, only the y extents
        let y_ab = a.d / 2.0 + 3.0;
        let y0 = (8.0f64).max(y_ab + a.d / 2.0 + 8.0 - (m.l + T + 1.0));
        let km1 = y0 + m.l;
        let f1 = km1 + T;
        let g = 1.0;
        let ti = f1 + g + T;
        let nl = rd.lay as f64;
        let crk = ti + g + nl * T;
        let rod_top = crk + g + rd.tube.0.max(rd.ball) + 1.0;
        let sh = (rod_top + g, rod_top + g + nl * T);
        let c = (sh.0 + sh.1) / 2.0;
        let mut lg = Leg {
            mot: mot_name.to_string(),
            lt,
            ls,
            cr,
            cr2,
            lobe,
            pick,
            rod: rd,
            y_ab,
            c,
            lever: c - y_ab,
            rod_len: 0.0,
        };
        let (th0, kq0) = lg.stance(None);
        let (_, _, p2, _) = lg.pose(th0, kq0);
        let p1 = lg.crank_ref(th0, kq0);
        lg.rod_len = (p2.0 - p1.0).hypot(p2.1 - p1.1);
        lg
    }

    pub fn from_geometry(g: &Geometry) -> Leg {
        Leg::new(&g.mot, &g.ab, g.lt, g.ls, g.cr, g.cr2, g.lobe, g.pick)
    }

    /// knee K, foot F, shin-lobe pin P2, shin angle from down
    pub fn pose(&self, th: f64, kq: f64) -> (P2, P2, P2, f64) {
        let k = pol(self.lt, th);
        let sh = th + (180.0 - kq);
        let f = (k.0 + self.ls * sh.to_radians().sin(), k.1 - self.ls * sh.to_radians().cos());
        let lob = pol(self.cr2, sh + 180.0 + self.lobe);
        (k, f, (k.0 + lob.0, k.1 + lob.1), sh)
    }

    pub fn crank_ref(&self, th: f64, kq: f64) -> P2 {
        let (_, _, _, sh) = self.pose(th, kq);
        pol(self.cr, sh + 180.0 + self.lobe)
    }

    /// knee-motor crank pin at a pose (the rod length is fixed)
    pub fn crank(&self, th: f64, kq: f64) -> P2 {
        let (_, _, p2, _) = self.pose(th, kq);
        circ_int((0.0, 0.0), self.cr, p2, self.rod_len, self.pick)
    }

    /// foot under the hip at hip height hh (default 0.78 x leg length): (th, kq)
    pub fn stance(&self, hh: Option<f64>) -> (f64, f64) {
        let hh = hh.unwrap_or(0.78 * (self.lt + self.ls));
        let c = (self.lt.powi(2) + self.ls.powi(2) - hh * hh) / (2.0 * self.lt * self.ls);
        let kq = c.acos().to_degrees();
        let a1 = ((self.lt.powi(2) + hh * hh - self.ls.powi(2)) / (2.0 * self.lt * hh)).acos().to_degrees();
        (-a1, kq)
    }

    /// knee motor turn per knee turn (the reduction) at a pose
    pub fn ratio(&self, th: f64, kq: f64) -> f64 {
        let dq = 0.2;
        let ang = |q: f64| {
            let p = self.crank(th, q);
            p.0.atan2(-p.1).to_degrees()
        };
        (ang(kq + dq) - ang(kq - dq)).abs() / (2.0 * dq)
    }
}
