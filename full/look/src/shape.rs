// rook full, outer shape. LOOK ONLY, nothing here is a part.
// mm, x forward, y left, z up from the floor. Joints as in ../SIZE.md. Only the left side is described, y = |y|.
// Each limb is one smooth body, cut by a thin arc or plane around each joint's axis. No separate balls.
pub type V = [f64; 3];
pub const SH: V = [0.0, 207.9, 1426.8]; // shoulder, middle
pub const HIP: V = [0.0, 130.0, 780.2]; // hip, sideways axis
pub const PITCH_Z: f64 = 928.3;
pub const KNEE_Z: f64 = 446.7;
pub const TILT: f64 = 10.0; // first shoulder axis leans up toward the neck
pub const OUT: f64 = 7.0; // arms hang this far outward
pub const GAP: f64 = 3.0;
pub const FINE: f64 = 2.2; // the two hip seams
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
    [1088., -58., 51., -58., 58., 2.2], [1112., -65., 55., -62.71, 62.71, 2.3], [1134., -79., 62., -69.06, 69.06, 2.6], [1160., -95.5, 71., -81.5, 81.5, 3.1], [1188., -102.0, 77.0, -88.5, 88.5, 3.20],
    [1258., -101., 85., -98.71, 98.71, 2.8], [1338., -100., 90., -112.82, 112.82, 2.5], [1413., -99.0, 89.0, -122.0, 122.0, 2.65], [1476., -95.0, 79.0, -115.2, 115.2, 2.75],
    [1515., -79., 68., -88.82, 88.82, 2.2], [1545., -67., 63., -69.76, 69.76, 2.], [1562., -62., 62., -62., 62., 2.], [1580., -58., 58., -58., 58., 2.]];
// along the first shoulder axis, 0 = shoulder's middle: chest side, then the cap
const YOKE: &[S] = &[[-198., -20., 20., -20., 20., 2.], [-165., -48., 44., -46., 42., 2.], [-125., -66., 61., -60., 59., 2.1], [-84., -62., 62., -60., 60.5, 2.], [-60., -56., 56., -58., 59., 2.], [-40., -52., 52., -57., 59., 2.1], [0., -47., 47., -56., 59., 2.3]];
// the front steps back above the elbow, so the forearm folds in to 120 degrees
const UPPER: &[S] = &[[-40., -49.3, 49.3, -59.5, 59.5, 3.8], [12., -49.3, 49.3, -59.5, 59.5, 3.8], [36., -49.3, 49.3, -55., 56.5, 2.9], [60., -49.3, 49.3, -51., 52.5, 2.25], [88., -49., 48.8, -49., 49.6, 2.1], [112., -48.6, 48.6, -48., 48.4, 2.1], [145., -47., 46., -43.8, 44.1, 2.15], [175., -46.2, 41., -40.4, 40.7, 2.3], [200., -46., 35.8, -38.2, 38.4, 2.7], [216., -46.4, 28., -37., 37.2, 3.1], [230., -47.2, 13.5, -36., 36.2, 3.5], [242., -47.6, -1.5, -35.2, 35.4, 3.8], [250., -47.8, -13., -34.8, 35., 3.8]];
const FORE: &[S] = &[[230., -49., 49., -34.2, 34.2, 6.2], [291., -49., 49., -34.4, 34.4, 7.0], [318., -46.0, 43.2, -36.4, 36.4, 6.0], [350., -40.5, 39., -38., 38., 2.8], [385., -37.8, 37.6, -37.8, 37.8, 2.4], [426., -36.2, 36.2, -36.2, 36.2, 5.0], [485., -35., 35., -35., 35., 6.2], [512., -34., 34., -34., 34., 4.2], [531., -32.5, 32.5, -32., 32., 2.2]];
const PELVIS: &[S] = &[[835., -24., 20., -36., 36., 2.], [850., -44., 40., -68., 68., 2.1], [878., -62., 58., -96., 96., 2.7], [928., -70., 69., -118., 118., 5.], [973., -66., 64., -100., 100., 2.6], [993., -63.5, 62., -76., 76., 2.2], [1005., -62.5, 61., -66., 66., 2.05], [1028., -61., 60., -62.3, 62.3, 2.]];
const WAIST: &[S] = &[[978., -65., 63., -72., 72., 2.2], [1005., -62.5, 61., -65.5, 65.5, 2.05], [1028., -61., 60., -62.3, 62.3, 2.], [1051., -60., 59., -60.5, 60.5, 2.], [1078., -57., 52., -56.5, 56.5, 2.1], [1094., -58.5, 52., -58., 58., 2.2], [1112., -65., 55., -63., 63., 2.3], [1134., -79., 62., -72., 72., 2.6]];
// one skin from the hip to the knee, middle at y 130. The hip turns above the sideways joint, so both seams are cut out of this
const LEG: &[S] = &[[404., -46., 66.8, -62.5, 62.5, 5.], [464., -46., 66.5, -62.3, 62.3, 4.], [506., -46., 63., -60., 60., 3.], [561.29, -47.5, 58.5, -56., 56., 2.4], [630.41, -50.5, 57.5, -55.5, 55.5, 2.3], [688., -55., 59.5, -59., 59., 2.4], [738., -60.5, 62.5, -64.3, 61.8, 2.4], [766., -63., 64., -69., 66.8, 2.55], [780., -64.2, 65.5, -70.4, 70., 2.55], [796., -65., 65.8, -70.4, 73.2, 2.4], [822., -65.8, 65.8, -67.8, 73.7, 2.3], [860., -66.4, 66.4, -67., 72., 2.12], [910., -66.4, 66.4, -67., 68.2, 2.12], [930., -65.2, 65., -67., 59., 2.1], [948., -62.5, 62., -68., 42., 2.1], [966., -59.5, 58.5, -70., 14., 2.05], [983., -56., 55., -72., -22., 2.], [995., -52., 51., -76., -52., 2.]];
// along y: hip axis
const HIPBAR: &[S] = &[[40., -66., 66., -66., 66., 2.], [64., -66., 66., -66., 66., 2.], [90., -61., 61., -64., 57., 2.], [114., -52., 52., -58., 44., 2.]];
const SHIN: &[S] = &[[88., -55., 39., -40.5, 40.5, 2.7], [113., -55.8, 40., -41., 41., 2.7], [162.33, -56.5, 44., -43.6, 43.6, 2.6], [209., -57.5, 49.5, -46., 46., 2.5], [246., -58.5, 52.5, -48.6, 48.6, 2.4], [289., -59.5, 53., -50., 50., 2.35], [336., -60., 55., -52.5, 52.5, 2.35], [372., -60.5, 59.5, -56.5, 56.5, 2.7], [408., -63.5, 64.5, -61.2, 61.2, 4.4], [447., -66.8, 66.8, -63.6, 63.6, 11.], [490., -66.8, 66.8, -62.5, 62.5, 4.2], [524., -66.8, 66.8, -62., 62., 4.]];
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
fn upper0(q: &Q) -> f64 { if q.d < 0.0 { ball(q) } else { loft(UPPER, q.d, q.x, q.u, 5.0) } }
fn fore0(q: &Q) -> f64 { smax(loft(FORE, q.fd, q.fx, q.u, 5.0), end(q.fx, 291.0 - q.fd, 49.8), 5.0) }
fn hand(q: &Q) -> f64 { let (a, b, c) = (q.fx - 36.0, q.u + 6.0, q.fd - 575.0); let t = ((a * 16.0 + c * 62.0) / 4100.0).clamp(0.0, 1.0); smin(loft(HAND, q.fd, q.fx, q.u, 10.0), (hyp(a - 16.0 * t, c - 62.0 * t).powi(2) + b * b).sqrt() - 11.0, 14.0) }
fn pelvis0(q: &Q) -> f64 { loft(PELVIS, q.z, q.x, q.y, 10.0) }
fn waist0(q: &Q) -> f64 { loft(WAIST, q.z, q.x, q.y, 2.0) }
fn leg0(q: &Q) -> f64 { loft(LEG, q.z, q.x, q.y - HIP[1], 3.0) }
/// waist, pelvis and hips as one body, before the seams
fn hips0(q: &Q) -> f64 { smin(smin(pelvis0(q), loft(HIPBAR, q.y, q.x, q.z - PITCH_Z, 24.0), 24.0), leg0(q), 28.0) }
/// seam between pelvis and hip: the leg swings around the hip axis, so its distance from the middle may only depend on the radius. It follows the groin
fn groin(q: &Q) -> f64 { let r = hyp(q.x, q.z - PITCH_Z); let t = ((r - 66.0) / 16.0).clamp(0.0, 1.0); 62.0 + 4.5 * t * t * (3.0 - 2.0 * t) - 1.5 * smax(r - 93.0, 0.0, 16.0) }
/// seam between hip and thigh: a ball where the turn and sideways axes cross, so one gap serves both
pub const BALL: f64 = 71.5;
fn ball_hip(q: &Q) -> f64 { hyp(q.x, hyp(q.y - HIP[1], q.z - HIP[2])) - BALL }
fn thigh0(q: &Q) -> f64 { let y = q.y - HIP[1]; smax(leg0(q), if q.z > HIP[2] { ball_hip(q) } else { hyp(q.x, y) - BALL - 0.22 * (HIP[2] - q.z) }, 3.0) }
fn shin0(q: &Q) -> f64 { smax(loft(SHIN, q.z, q.x, q.y - HIP[1], 4.0), if q.z > KNEE_Z { end(q.x, q.z - KNEE_Z, 68.0) } else { q.x.abs() - 68.0 - 0.3 * (KNEE_Z - q.z) }, 2.0) }
/// all the bodies without their cuts: what the motors have to fit into
pub fn skin(p: V) -> f64 { let q = &q(p); [torso0(q), upper0(q), fore0(q), hips0(q), waist0(q), thigh0(q), shin0(q)].into_iter().fold(1e9, f64::min) }

pub const PARTS: [&str; 11] = ["chest", "shoulder", "upper arm", "forearm", "waist", "pelvis", "hip", "thigh", "shin", "sock", "hand"];
/// closes a seam from inside, so no light falls through
fn core(r: f64, along: f64) -> f64 { r.max(along.abs() - 5.0) }
/// the visible pieces
pub fn part(i: usize, p: V) -> f64 {
    let q = &q(p); const E: f64 = 3.0;
    match i {
        0 => smax(smax(torso0(q), q.s + 58.0 + GAP, E), smax(1112.0 + GAP - q.z, q.z - 1565.0, 1.0), E),
        1 => (smax(smax(torso0(q), -(q.s + 58.0), E), smax(GAP - ball(q), q.s + 14.0, E), E)).min(core(hyp(q.x, q.sa) - 42.0, q.s + 59.5)),
        2 => smax(smax(upper0(q), 49.0 + GAP - hyp(q.x, q.d - 291.0), 7.0), q.d - 291.0 + 20.0 - 0.18 * q.x, 7.0),
        3 => fore0(q),
        // one waist from chest to hips, soft where it leans
        4 => (smax(smax(waist0(q), 1005.0 + GAP - q.z, E), q.z - 1112.0, E)).min((waist0(q) + 8.0).max((q.z - 1059.0).abs() - 58.0)),
        5 => smax(smax(hips0(q), q.y - groin(q), 1.5), q.z - 1005.0, E),
        6 => smax(smax(smax(hips0(q), groin(q) + FINE - q.y, 1.5), smax(1.7 - ball_hip(q), HIP[2] + 8.5 - q.z, 8.0), 1.5), q.z - 1005.0, E).min(core(hyp(q.x, q.z - PITCH_Z) - 56.0, q.y - 62.0)),
        // the knee may bend 110 degrees: the thigh's rear edge ends higher than its front edge
        7 => smax(smax(thigh0(q), 67.2 + GAP - hyp(q.x, q.z - KNEE_Z), E), KNEE_Z + 62.0 - 0.53 * q.x + 0.006 * (q.y - HIP[1]).powi(2) - q.z, 14.0),
        8 => smax(shin0(q), 108.0 + 0.30 * q.x - q.z, E),
        9 => loft(SOCK, q.z, q.x, q.y - HIP[1], 3.0),
        _ => hand(q),
    }
}
/// box to look for each piece in, left side
pub fn bounds(i: usize) -> (V, V) {
    match i {
        0 => ([-125., -2., 1100.], [110., 180., 1572.]), 1 => ([-75., 110., 1345.], [75., 235., 1520.]),
        2 => ([-65., 140., 1115.], [65., 290., 1500.]), 3 => ([-65., 160., 850.], [120., 310., 1210.]),
        4 => ([-75., -2., 998.], [75., 85., 1125.]), 5 => ([-80., -2., 812.], [80., 90., 1013.]),
        6 => ([-75., 15., 783.], [75., 210., 1013.]), 7 => ([-80., 50., 400.], [85., 210., 860.]),
        8 => ([-80., 55., 95.], [80., 205., 525.]), 9 => ([-65., 70., 35.], [70., 190., 145.]), _ => ([20., 190., 675.], [190., 330., 930.]),
    }
}
/// width (y) and depth (x) of the left leg's outside at a height
pub fn leg(z: f64) -> (f64, f64) {
    let f = |x: f64, y: f64| { let q = &q([x, y, z]); thigh0(q).min(shin0(q)) }; let n = 400;
    let w = |g: &dyn Fn(f64, f64) -> f64, lo: f64, hi: f64| { let v: Vec<f64> = (0..=n).map(|i| lo + (hi - lo) * i as f64 / n as f64).filter(|&a| (-20..=20).any(|b| g(a, b as f64) < 0.0)).collect(); v.last().unwrap_or(&0.0) - v.first().unwrap_or(&0.0) };
    (w(&|a, b| f(b, a), 50., 210.), w(&|a, b| f(a, HIP[1] + b), -90., 90.))
}
