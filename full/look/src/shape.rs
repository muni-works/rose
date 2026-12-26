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
    let q = at(s, t); let (ca, cb) = ((q[1] + q[2]) / 2.0, (q[3] + q[4]) / 2.0); let (ha, hb) = ((q[2] - q[1]) / 2.0, (q[4] - q[3]) / 2.0);
    let r = (((a - ca) / ha).abs().powf(q[5]) + ((b - cb) / hb).abs().powf(q[5])).powf(1.0 / q[5]);
    let f = (r - 1.0) * ha.min(hb);
    let e = (s[0][0] - t).max(t - s[s.len() - 1][0]);
    smax(f, e, round)
}
/// round end of a limb: a half cylinder around the joint's axis, straight on the other side
fn end(side: f64, along: f64, r: f64) -> f64 { if along > 0.0 { hyp(side, along) - r } else { side.abs() - r } }
fn hyp(a: f64, b: f64) -> f64 { (a * a + b * b).sqrt() }

const TORSO: &[S] = &[
    [1066., -58., 50., -66., 66., 2.3], [1086., -84., 62., -82., 82., 2.7], [1112., -96., 71., -92., 92., 3.], [1150., -100., 78., -101., 101., 3.1],
    [1210., -101., 85., -114., 114., 2.8], [1290., -100., 90., -133., 133., 2.5], [1365., -99., 89., -145., 145., 2.4], [1430., -93., 79., -134., 134., 2.3],
    [1475., -79., 68., -100., 100., 2.2], [1505., -67., 63., -73., 73., 2.], [1522., -62., 62., -62., 62., 2.], [1540., -58., 58., -58., 58., 2.]];
// along the first shoulder axis, 0 = shoulder's middle: chest side, then the cap
const YOKE: &[S] = &[[-238., -20., 20., -20., 20., 2.], [-205., -48., 44., -46., 42., 2.], [-165., -66., 61., -60., 59., 2.1], [-119., -62., 62., -60., 60.5, 2.], [-72., -55., 55., -57., 58., 2.], [-40., -50., 50., -56., 58., 2.1], [0., -47., 47., -56., 59., 2.4]];
const UPPER: &[S] = &[[-70., -48., 48., -59., 59., 4.5], [0., -48., 48., -59., 59., 4.5], [40., -48.8, 48.8, -53., 55., 2.7], [70., -49.5, 49.5, -50., 51., 2.1], [109., -49.5, 49.5, -49., 49.5, 2.1], [150., -48.5, 48.5, -44., 44.5, 2.1], [200., -47.5, 47.5, -37., 37.5, 2.3], [245., -48.5, 48.5, -34.5, 35., 3.], [310., -49., 49., -34.5, 34.5, 6.]];
const FORE: &[S] = &[[230., -49., 49., -34.5, 34.5, 6.], [291., -49., 49., -34.5, 34.5, 6.], [315., -45.5, 46., -35.2, 35.2, 4.2], [350., -40.5, 41., -38., 38., 2.4], [392., -37.8, 38.2, -37.8, 37.8, 2.2], [427., -36., 36., -36., 36., 3.6], [488., -35.5, 35.5, -35.5, 35.5, 4.], [524., -34., 34., -34., 34., 2.4]];
const PELVIS: &[S] = &[[784., -26., 22., -34., 34., 2.], [801., -46., 41., -62., 62., 2.3], [830., -62., 58., -96., 96., 3.], [880., -71., 69.5, -118., 118., 5.], [925., -66., 64., -98., 98., 3.2], [957., -62., 61., -64., 64., 2.]];
const WAIST: &[S] = &[[940., -62., 61., -63., 63., 2.], [1000., -60.5, 59.5, -60.5, 60.5, 2.], [1040., -57.5, 54., -56.5, 56.5, 2.2], [1075., -56., 52., -57., 57., 2.2], [1110., -55., 51., -56., 56., 2.2]];
// along y: hip axis
const HIPBAR: &[S] = &[[60., -66.5, 66.5, -66.5, 66.5, 2.], [90., -66.5, 66.5, -66.5, 66.5, 2.], [118., -62., 62., -64., 58., 2.], [140., -54., 54., -60., 46., 2.]];
const LINK: &[S] = &[[728., -62., 62., 60., 200., 2.6], [776., -62., 62., 74., 187., 2.6], [820., -62., 62., 88., 172., 2.5], [862., -62., 62., 86., 156., 2.4], [905., -57., 57., 84., 138., 2.2], [938., -40., 40., 86., 118., 2.]];
const THIGH: &[S] = &[[380., -66., 70., -63., 63., 4.], [430., -66., 71., -63.5, 63.5, 4.], [500., -67., 73., -65., 65.5, 2.9], [560., -68., 75., -67., 69., 2.4], [625., -70., 74., -68., 71., 2.4], [690., -68., 69., -68., 70., 2.7], [735., -65., 65., -68., 68., 3.6], [820., -60., 60., -68., 68., 3.6]];
const SHIN: &[S] = &[[92., -56., 50., -44., 44., 2.2], [150., -57., 53., -47., 47., 2.4], [199., -60., 57., -51.5, 51.5, 2.7], [255., -63., 60., -55., 55., 2.6], [300., -62., 63., -58., 58., 2.7], [350., -56., 66.5, -61.5, 61.5, 3.6], [385., -64., 68., -63.5, 63.5, 6.], [423., -68.5, 68.5, -64., 64., 7.], [500., -68.5, 68.5, -64., 64., 7.]];
const SOCK: &[S] = &[[38., -61., 64., -55., 55., 2.4], [60., -58., 65., -52., 52., 2.3], [92., -51., 51., -43., 43., 2.1], [140., -50., 44., -39., 39., 2.2]];

pub struct Q { pub x: f64, pub y: f64, pub z: f64, s: f64, sa: f64, d: f64, u: f64 }
pub fn q(p: V) -> Q {
    let y = p[1].abs(); let (dy, dz) = (y - SH[1], p[2] - SH[2]);
    let (c, s) = (TILT.to_radians().cos(), TILT.to_radians().sin()); let (co, so) = (OUT.to_radians().cos(), OUT.to_radians().sin());
    Q { x: p[0], y, z: p[2], s: dy * c - dz * s, sa: dy * s + dz * c, d: -dz * co + dy * so, u: dy * co + dz * so }
}
fn yoke(q: &Q) -> f64 { loft(YOKE, q.s, q.x, q.sa, 6.0) }
fn torso0(q: &Q) -> f64 { smin(loft(TORSO, q.z, q.x, q.y, 14.0), yoke(q), 70.0) }
fn upper0(q: &Q) -> f64 { smax(loft(UPPER, q.d, q.x, q.u, 3.0), end(q.u, -q.d, 59.0), 6.0) }
fn fore0(q: &Q) -> f64 { smin(smax(loft(FORE, q.d, q.x, q.u, 6.0), end(q.x, 291.0 - q.d, 50.0), 2.5), (hyp(q.x, q.u) - 29.0).max((q.d - 520.0).abs() - 20.0), 1.0) }
fn pelvis0(q: &Q) -> f64 { loft(PELVIS, q.z, q.x, q.y, 10.0) }
fn link0(q: &Q) -> f64 { smin(loft(LINK, q.z, q.x, q.y, 22.0), loft(HIPBAR, q.y, q.x, q.z - PITCH_Z, 24.0), 26.0) }
fn thigh0(q: &Q) -> f64 { smax(loft(THIGH, q.z, q.x, q.y - HIP[1], 3.0), end(q.y - HIP[1], q.z - HIP[2], 68.0), 6.0) }
fn shin0(q: &Q) -> f64 { smax(loft(SHIN, q.z, q.x, q.y - HIP[1], 4.0), if q.z > KNEE_Z { end(q.x, q.z - KNEE_Z, 70.0) } else { q.x.abs() - 70.0 - 0.3 * (KNEE_Z - q.z) }, 2.0) }
/// all the bodies without their cuts: what the motors have to fit into
pub fn skin(p: V) -> f64 { let q = &q(p); [torso0(q), upper0(q), fore0(q), pelvis0(q), link0(q), loft(WAIST, q.z, q.x, q.y, 2.0), thigh0(q), shin0(q)].into_iter().fold(1e9, f64::min) }

pub const PARTS: [&str; 10] = ["chest", "shoulder", "upper arm", "forearm", "waist", "pelvis", "hip", "thigh", "shin", "sock"];
/// the visible pieces
pub fn part(i: usize, p: V) -> f64 {
    let q = &q(p); const E: f64 = 3.0;
    match i {
        0 => smax(smax(torso0(q), q.s + 72.0 + GAP, E), smax(-(loft(WAIST, q.z, q.x, q.y, 2.0) - 5.0), q.z - 1525.0, 1.0), E),
        1 => smax(smax(yoke(q), -(q.s + 72.0), E), smax(59.0 + GAP - hyp(q.u, q.d), q.s + 20.0, E), E),
        2 => smax(smax(upper0(q), 49.0 + GAP - hyp(q.x, q.d - 291.0), E), q.d - 291.0 + 16.0 - 0.18 * q.x, E),
        3 => fore0(q),
        4 => smax(loft(WAIST, q.z, q.x, q.y, 2.0), 957.0 + GAP - q.z, E),
        5 => smax(smax(pelvis0(q), q.y - 89.0, E), q.z - 957.0, E),
        6 => smax(smax(link0(q), 89.0 + GAP - q.y, E), 68.0 + GAP - hyp(q.y - HIP[1], q.z - HIP[2]), E).max(HIP[2] + 30.0 - q.z),
        // the knee may bend 110 degrees: the thigh's rear edge ends higher than its front edge
        7 => smax(smax(thigh0(q), 69.0 + GAP - hyp(q.x, q.z - KNEE_Z), E), KNEE_Z + 57.0 - 0.52 * q.x + 0.006 * (q.y - HIP[1]).powi(2) - q.z, 8.0),
        8 => smax(shin0(q), 108.0 + 0.30 * q.x - q.z, E),
        _ => loft(SOCK, q.z, q.x, q.y - HIP[1], 3.0),
    }
}
/// box to look for each piece in, left side
pub fn bounds(i: usize) -> (V, V) {
    match i {
        0 => ([-125., -2., 1055.], [110., 190., 1530.]), 1 => ([-75., 150., 1300.], [75., 270., 1470.]),
        2 => ([-65., 180., 1070.], [65., 330., 1450.]), 3 => ([-65., 200., 805.], [65., 350., 1160.]),
        4 => ([-75., -2., 950.], [75., 75., 1110.]), 5 => ([-80., -2., 775.], [80., 100., 965.]),
        6 => ([-75., 80., 735.], [75., 210., 955.]), 7 => ([-80., 50., 380.], [85., 210., 810.]),
        8 => ([-80., 55., 95.], [80., 205., 500.]), _ => ([-65., 70., 35.], [65., 190., 135.]),
    }
}
