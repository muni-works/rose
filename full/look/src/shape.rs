// rook full, outer shape. LOOK ONLY, nothing here is a part.
// mm, x forward, y left, z up from the floor. Joints as in ../SIZE.md. Only the left side is described, y = |y|.
// Each limb is one smooth body, cut by a thin arc or plane around each joint's axis. No separate balls.
pub type V = [f64; 3];
pub const SH: V = [0.0, 247.9, 1378.8]; // shoulder, middle
pub const HIP: V = [0.0, 130.0, 732.2]; // hip, sideways axis
pub const PITCH_Z: f64 = 880.3;
pub const KNEE_Z: f64 = 422.7;
pub const TILT: f64 = 10.0; // first shoulder axis leans up toward the neck
pub const OUT: f64 = 5.0; // arms hang this far outward
pub const GAP: f64 = 3.0;
pub static HIGH_TURN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false); // the study
pub fn high() -> bool { HIGH_TURN.load(std::sync::atomic::Ordering::Relaxed) }
pub const BEND: f64 = 14.0; // elbow a little bent, as in the pictures

/// one cross-section: position along the body, then edge at -a, +a, -b, +b, and how square it is (2 = ellipse)
type S = [f64; 6];
fn smax(a: f64, b: f64, k: f64) -> f64 { let h = (k - (a - b).abs()).max(0.0) / k; a.max(b) + h * h * k * 0.25 }
fn smin(a: f64, b: f64, k: f64) -> f64 { -smax(-a, -b, k) }
/// smooth curve through the sections that never overshoots
fn at(s: &[S], t: f64) -> S {
    let n = s.len();
    if t <= s[0][0] { return s[0]; }
    if t >= s[n - 1][0] { return s[n - 1]; }
    let i = (1..n).find(|&i| t < s[i][0]).unwrap() - 1;
    let mut o = [t; 6];
    let d = |j: usize, k: usize| (s[j + 1][k] - s[j][k]) / (s[j + 1][0] - s[j][0]);
    let m = |j: usize, k: usize| if j == 0 { d(0, k) } else if j == n - 1 { d(n - 2, k) } else {
        let (a, b) = (d(j - 1, k), d(j, k)); if a * b <= 0.0 { 0.0 } else { 2.0 * a * b / (a + b) } };
    let h = s[i + 1][0] - s[i][0]; let u = (t - s[i][0]) / h; let (u2, u3) = (u * u, u * u * u);
    for k in 1..6 { o[k] = (2.0 * u3 - 3.0 * u2 + 1.0) * s[i][k] + (u3 - 2.0 * u2 + u) * h * m(i, k) + (3.0 * u2 - 2.0 * u3) * s[i + 1][k] + (u3 - u2) * h * m(i + 1, k); }
    o
}
fn loft(s: &[S], t: f64, a: f64, b: f64, round: f64) -> f64 {
    // averaged over a few mm: no bands where two sections meet
    let v = [at(s, t - 11.0), at(s, t), at(s, t + 11.0)]; let mut q = v[1]; for k in 1..6 { q[k] = 0.27 * (v[0][k] + v[2][k]) + 0.46 * v[1][k]; }
    let (ca, cb) = ((q[1] + q[2]) / 2.0, (q[3] + q[4]) / 2.0); let (ha, hb) = ((q[2] - q[1]) / 2.0, (q[4] - q[3]) / 2.0);
    let r = (((a - ca) / ha).abs().powf(q[5]) + ((b - cb) / hb).abs().powf(q[5])).powf(1.0 / q[5]);
    let f = (r - 1.0) * ha.min(hb);
    let e = (s[0][0] - t).max(t - s[s.len() - 1][0]);
    smax(f, e, round)
}
/// round end of a limb: a half cylinder around the joint's axis, straight on the other side
fn end(side: f64, along: f64, r: f64) -> f64 { if along > 0.0 { hyp(side, along) - r } else { side.abs() - r } }
fn hyp(a: f64, b: f64) -> f64 { (a * a + b * b).sqrt() }

const TORSO: &[S] = &[
    [1040., -58., 51., -58., 58., 2.2], [1064., -65., 55., -63., 63., 2.3], [1086., -79., 62., -72., 72., 2.6], [1112., -95., 71., -86., 86., 3.], [1140., -101., 77., -96., 96., 3.1],
    [1210., -101., 85., -114., 114., 2.8], [1290., -100., 90., -134., 134., 2.5], [1365., -99., 89., -147., 147., 2.4], [1430., -93., 79., -136., 136., 2.3],
    [1475., -79., 68., -100., 100., 2.2], [1505., -67., 63., -73., 73., 2.], [1522., -62., 62., -62., 62., 2.], [1540., -58., 58., -58., 58., 2.]];
// along the first shoulder axis, 0 = shoulder's middle: chest side, then the cap
const YOKE: &[S] = &[[-238., -20., 20., -20., 20., 2.], [-205., -48., 44., -46., 42., 2.], [-165., -66., 61., -60., 59., 2.1], [-119., -62., 62., -60., 60.5, 2.], [-72., -56., 56., -58., 59., 2.], [-40., -52., 52., -57., 59., 2.1], [0., -47., 47., -56., 59., 2.3]];
const UPPER: &[S] = &[[-40., -49.3, 49.3, -59.5, 59.5, 3.8], [12., -49.3, 49.3, -59.5, 59.5, 3.8], [36., -49.3, 49.3, -55., 56.5, 2.9], [60., -49.3, 49.3, -51., 52.5, 2.25], [88., -49., 49., -49., 49.6, 2.1], [112., -48.6, 48.6, -48., 48.4, 2.1], [150., -47., 47., -43.5, 43.8, 2.15], [200., -46., 46., -38., 38.2, 2.4], [250., -47.8, 47.8, -34.8, 35., 3.6], [310., -49., 49., -34.2, 34.2, 6.2]];
const FORE: &[S] = &[[230., -49., 49., -34.2, 34.2, 6.2], [291., -49., 49., -34.2, 34.2, 6.2], [318., -45.5, 46., -36., 36., 4.2], [350., -40.5, 41., -38., 38., 2.8], [385., -37.8, 38.2, -37.8, 37.8, 2.4], [426., -36.2, 36.2, -36.2, 36.2, 3.5], [485., -35., 35., -35., 35., 4.4], [512., -34., 34., -34., 34., 3.], [531., -32.5, 32.5, -32., 32., 2.2]];
const PELVIS: &[S] = &[[784., -26., 22., -34., 34., 2.], [801., -46., 41., -62., 62., 2.3], [830., -62., 58., -96., 96., 3.], [880., -70., 69., -118., 118., 5.], [925., -66., 64., -103., 103., 2.8], [945., -63.5, 62., -84., 84., 2.3], [957., -62.5, 61., -75., 75., 2.1], [980., -61., 60., -65.5, 65.5, 2.]];
const WAIST: &[S] = &[[930., -66., 64., -100., 100., 2.3], [957., -62.5, 61., -75., 75., 2.1], [980., -61., 60., -65.5, 65.5, 2.], [1003., -60., 59., -60.5, 60.5, 2.], [1030., -57., 52., -56.5, 56.5, 2.1], [1046., -58.5, 52., -58., 58., 2.2], [1064., -65., 55., -63., 63., 2.3], [1086., -79., 62., -72., 72., 2.6]];
// along y: hip axis
const HIPBAR: &[S] = &[[60., -66., 66., -66., 66., 2.], [90., -66., 66., -66., 66., 2.], [118., -61., 61., -64., 57., 2.], [140., -54., 54., -60., 46., 2.]];
const LINK: &[S] = &[[728., -61., 61., 60., 196., 2.8], [776., -61., 61., 76., 183.5, 2.7], [820., -61., 61., 88., 168., 2.5], [862., -61., 61., 86., 152., 2.4], [905., -56., 56., 84., 135., 2.2], [938., -40., 40., 86., 117., 2.]];
const THIGH: &[S] = &[[380., -46., 66.8, -62.5, 62.5, 5.], [440., -46., 66.5, -62.3, 62.3, 4.], [482., -46.5, 64., -61., 61., 3.1], [525., -50.5, 63., -60., 60., 2.5], [565., -58.5, 65., -62.4, 62.6, 2.3], [596., -65.8, 67.8, -66.2, 66.4, 2.3], [640., -67., 69., -66.5, 67., 2.3], [690., -65., 66.5, -66., 66., 3.], [735., -61.5, 62., -66.3, 66.3, 5.6], [820., -57.5, 57.5, -66.3, 66.3, 5.6]];
// study: hip turn above the sideways joint. Pitch motors 25 further in, turn motor over the leg
const THIGH3: &[S] = &[[380., -46., 66.8, -62.5, 62.5, 5.], [440., -46., 66.5, -62.3, 62.3, 4.], [482., -46., 63., -60., 60., 3.], [530., -47.5, 58.5, -56., 56., 2.4], [590., -50.5, 57.5, -55., 55., 2.3], [640., -55., 59., -58., 58., 2.4], [690., -59.5, 61., -63.5, 63.5, 3.], [735., -62.5, 62.5, -66.6, 66.6, 5.4], [820., -62.5, 62.5, -66.6, 66.6, 5.4]];
const LINK3: &[S] = &[[760., -65., 65., 64., 196., 2.2], [812., -66.4, 66.4, 63.6, 196.5, 2.12], [866., -66.4, 66.4, 63.6, 196.5, 2.12], [882., -63., 63., 63., 188., 2.1], [904., -57., 57., 62., 164., 2.1], [928., -46., 46., 61., 131., 2.], [949., -27., 27., 61., 98., 2.]];
const HIPBAR3: &[S] = &[[40., -66., 66., -66., 66., 2.], [64., -66., 66., -66., 66., 2.], [90., -61., 61., -64., 57., 2.], [114., -52., 52., -58., 44., 2.]];
const SHIN: &[S] = &[[88., -55., 39., -40.5, 40.5, 2.7], [113., -55.8, 40., -41., 41., 2.7], [150., -56.5, 44., -43.6, 43.6, 2.6], [185., -57.5, 49.5, -46., 46., 2.5], [222., -58.5, 52.5, -48.6, 48.6, 2.4], [265., -59.5, 53., -50., 50., 2.35], [312., -60., 55., -52.5, 52.5, 2.35], [348., -60.5, 59.5, -56.5, 56.5, 2.7], [384., -63.5, 64.5, -61.2, 61.2, 4.4], [423., -66.8, 66.8, -63.6, 63.6, 11.], [466., -66.8, 66.8, -62.5, 62.5, 4.2], [500., -66.8, 66.8, -62., 62., 4.]];
const SOCK: &[S] = &[[38., -60., 64., -54., 54., 2.4], [60., -56., 64., -50., 50., 2.3], [90., -47., 46., -38., 38., 2.2], [140., -46., 37., -36., 36., 2.3]];

// placeholder hand, palm toward the thigh
const HAND: &[S] = &[[534., -30., 30., -29., 29., 2.], [552., -31., 32., -22., 22., 2.2], [585., -39., 39., -16., 16., 2.5], [640., -40., 40., -14.5, 14.5, 2.6], [692., -35., 35., -12., 12., 2.6], [718., -23., 23., -9., 9., 2.2]];

pub struct Q { pub x: f64, pub y: f64, pub z: f64, s: f64, sa: f64, d: f64, u: f64, fx: f64, fd: f64 }
pub fn q(p: V) -> Q {
    let y = p[1].abs(); let (dy, dz) = (y - SH[1], p[2] - SH[2]);
    let (c, s) = (TILT.to_radians().cos(), TILT.to_radians().sin()); let (co, so) = (OUT.to_radians().cos(), OUT.to_radians().sin());
    let (d, u, x) = (-dz * co + dy * so, dy * co + dz * so, p[0]); let (cb, sb) = (BEND.to_radians().cos(), BEND.to_radians().sin());
    Q { x, y, z: p[2], s: dy * c - dz * s, sa: dy * s + dz * c, d, u, fx: x * cb - (d - 291.0) * sb, fd: 291.0 + (d - 291.0) * cb + x * sb }
}
fn yoke(q: &Q) -> f64 { loft(YOKE, q.s, q.x, q.sa, 6.0) }
fn torso0(q: &Q) -> f64 { smin(loft(TORSO, q.z, q.x, q.y, 14.0), yoke(q), 70.0) }
/// shoulder: round about the axis it lifts around, so the gap stays the same in every pose
fn ball(q: &Q) -> f64 { let r = hyp(q.u, q.d); (((q.x / 49.3).abs().powf(3.8) + (r / 59.5).powf(3.8)).powf(1.0 / 3.8) - 1.0) * 49.3 }
fn upper0(q: &Q) -> f64 { if q.d < 0.0 { ball(q) } else { loft(UPPER, q.d, q.x, q.u, 3.0) } }
fn fore0(q: &Q) -> f64 { smax(loft(FORE, q.fd, q.fx, q.u, 5.0), end(q.fx, 291.0 - q.fd, 49.8), 2.5) }
fn hand(q: &Q) -> f64 { let (a, b, c) = (q.fx - 36.0, q.u + 6.0, q.fd - 575.0); let t = ((a * 16.0 + c * 62.0) / 4100.0).clamp(0.0, 1.0); smin(loft(HAND, q.fd, q.fx, q.u, 10.0), (hyp(a - 16.0 * t, c - 62.0 * t).powi(2) + b * b).sqrt() - 11.0, 14.0) }
fn pelvis0(q: &Q) -> f64 { loft(PELVIS, q.z, q.x, q.y, 10.0) }
fn link0(q: &Q) -> f64 { if high() { smax(smin(loft(LINK3, q.z, q.x, q.y, 14.0), loft(HIPBAR3, q.y, q.x, q.z - PITCH_Z, 24.0), 20.0), if q.z > PITCH_Z { hyp(q.x, q.z - PITCH_Z) - 68.0 } else { q.x.abs() - 68.0 }, 3.0) } else { smin(loft(LINK, q.z, q.x, q.y, 22.0), loft(HIPBAR, q.y, q.x, q.z - PITCH_Z, 24.0), 14.0) } }
fn thigh0(q: &Q) -> f64 {
    let y = q.y - HIP[1];
    // study: a ball around the point where the turn and sideways axes cross, so one gap serves both
    if high() { let e = if q.z > HIP[2] { hyp(q.x, hyp(y, q.z - HIP[2])) - 73.0 } else { hyp(q.x, y) - 73.0 - 0.22 * (HIP[2] - q.z) }; smax(loft(THIGH3, q.z, q.x, y, 3.0), e, 6.0) }
    else { smax(loft(THIGH, q.z, q.x, y, 3.0), end(y, q.z - HIP[2], 66.4), 4.0) }
}
fn shin0(q: &Q) -> f64 { smax(loft(SHIN, q.z, q.x, q.y - HIP[1], 4.0), if q.z > KNEE_Z { end(q.x, q.z - KNEE_Z, 68.0) } else { q.x.abs() - 68.0 - 0.3 * (KNEE_Z - q.z) }, 2.0) }
/// all the bodies without their cuts: what the motors have to fit into
pub fn skin(p: V) -> f64 { let q = &q(p); [torso0(q), upper0(q), fore0(q), pelvis0(q), link0(q), loft(WAIST, q.z, q.x, q.y, 2.0), thigh0(q), shin0(q)].into_iter().fold(1e9, f64::min) }

pub const PARTS: [&str; 11] = ["chest", "shoulder", "upper arm", "forearm", "waist", "pelvis", "hip", "thigh", "shin", "sock", "hand"];
/// closes a seam from inside, so no light falls through
fn core(r: f64, along: f64) -> f64 { r.max(along.abs() - 5.0) }
/// the visible pieces
pub fn part(i: usize, p: V) -> f64 {
    let q = &q(p); const E: f64 = 3.0;
    match i {
        0 => smax(smax(torso0(q), q.s + 58.0 + GAP, E), smax(1064.0 + GAP - q.z, q.z - 1525.0, 1.0), E),
        1 => (smax(smax(torso0(q), -(q.s + 58.0), E), smax(GAP - ball(q), q.s + 14.0, E), E)).min(core(hyp(q.x, q.sa) - 42.0, q.s + 59.5)),
        2 => smax(smax(upper0(q), 49.0 + GAP - hyp(q.x, q.d - 291.0), E), q.d - 291.0 + 16.0 - 0.18 * q.x, E),
        3 => fore0(q),
        // one waist from chest to hips, soft where it leans
        4 => (smax(smax(loft(WAIST, q.z, q.x, q.y, 2.0), 957.0 + GAP - q.z, E), q.z - 1064.0, E)).min((loft(WAIST, q.z, q.x, q.y, 2.0) + 8.0).max((q.z - 1011.0).abs() - 58.0)),
        5 if high() => smax(smax(pelvis0(q), q.y - 58.0 - 4.0 * if q.z > PITCH_Z + 40.0 { (hyp(q.x, q.z - PITCH_Z) - 71.0).max(0.0) } else { 0.0 }, E), q.z - 957.0, E),
        5 => smax(smax(pelvis0(q), q.y - 89.0, E), q.z - 957.0, E),
        6 if high() => smax(smax(link0(q), 58.0 + GAP - q.y, E), 73.0 + GAP - hyp(q.x, hyp(q.y - HIP[1], q.z - HIP[2])), E).max(HIP[2] + 36.0 - q.z).min(core(hyp(q.x, q.z - PITCH_Z) - 56.0, q.y - 59.5)),
        6 => (smax(smax(link0(q), 89.0 + GAP - q.y, E), 66.4 + GAP - hyp(q.y - HIP[1], q.z - HIP[2]), E).max(HIP[2] + 30.0 - q.z)).min(core(hyp(q.x, q.z - PITCH_Z) - 56.0, q.y - 90.5)),
        // the knee may bend 110 degrees: the thigh's rear edge ends higher than its front edge
        7 => { let t = smax(smax(thigh0(q), 67.2 + GAP - hyp(q.x, q.z - KNEE_Z), E), KNEE_Z + 62.0 - 0.53 * q.x + 0.006 * (q.y - HIP[1]).powi(2) - q.z, 14.0); if high() { t } else { smax(t, (GAP / 2.0 - (q.z - 597.0).abs()).min(hyp(q.x, q.y - HIP[1]) - 54.0), 1.0) } } // here the leg turns
        8 => smax(shin0(q), 108.0 + 0.30 * q.x - q.z, E),
        9 => loft(SOCK, q.z, q.x, q.y - HIP[1], 3.0),
        _ => hand(q),
    }
}
/// box to look for each piece in, left side
pub fn bounds(i: usize) -> (V, V) {
    match i {
        0 => ([-125., -2., 1055.], [110., 215., 1530.]), 1 => ([-75., 150., 1300.], [75., 270., 1470.]),
        2 => ([-65., 180., 1070.], [65., 330., 1450.]), 3 => ([-65., 200., 805.], [120., 350., 1160.]),
        4 => ([-75., -2., 950.], [75., 85., 1075.]), 5 => ([-80., -2., 775.], [80., 100., 965.]),
        6 => ([-75., 50., 735.], [75., 210., 960.]), 7 => ([-80., 50., 380.], [85., 210., 810.]),
        8 => ([-80., 55., 95.], [80., 205., 500.]), 9 => ([-65., 70., 35.], [70., 190., 145.]), _ => ([20., 230., 630.], [190., 370., 880.]),
    }
}
/// width (y) and depth (x) of the left leg's outside at a height
pub fn leg(z: f64) -> (f64, f64) {
    let f = |x: f64, y: f64| { let q = &q([x, y, z]); thigh0(q).min(shin0(q)) }; let n = 400;
    let w = |g: &dyn Fn(f64, f64) -> f64, lo: f64, hi: f64| { let v: Vec<f64> = (0..=n).map(|i| lo + (hi - lo) * i as f64 / n as f64).filter(|&a| (-20..=20).any(|b| g(a, b as f64) < 0.0)).collect(); v.last().unwrap_or(&0.0) - v.first().unwrap_or(&0.0) };
    (w(&|a, b| f(b, a), 50., 210.), w(&|a, b| f(a, HIP[1] + b), -90., 90.))
}
