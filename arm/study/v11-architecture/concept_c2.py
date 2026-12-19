"""Massing model of option C2 (elbow motor on the shoulder axis, rods to the elbow, forearm roll) beside v10.
Convex lofts of oval rings (no waists), sized to what each segment holds - not a designed skin.
Usage: python concept_c2.py <scene-dir-with-v10-arm-'a'> -> writes c2-*.stl + appends to bio2.loon there."""
import os, sys, glob, math
import numpy as np, trimesh

D = os.path.abspath(sys.argv[1])
XOFF = float(sys.argv[2]) if len(sys.argv) > 2 else 800.0
# the v10 arm's shoulder axis (from its J2 drum) so both stand on the same desk at the same height
pj = trimesh.load(glob.glob(os.path.join(D, 'bio2-a-puck-J2-*.stl'))[0])
c = pj.bounds.mean(0) * 1e3 if pj.bounds.max() < 5 else pj.bounds.mean(0)
SH = np.array([c[0] + XOFF, 0.0, c[2]])
tu = trimesh.load(glob.glob(os.path.join(D, 'bio2-a-desk-puck-*.stl'))[0])
tb = tu.bounds * (1e3 if tu.bounds.max() < 5 else 1)
ZB = tb[0][2]

U, FO, TL = 300.0, 200.0, 95.0
TH = [math.radians(a) for a in (35.0, -40.0, 0.0)]   # absolute pitch of upper, forearm, wrist (v10 scene: J2 -35, J4 75, J6 -40)


def rings(st, n=72):
    """st: [(x, a lateral, b fold-plane)] -> points of oval rings in a link frame (x along, y lateral, z up)."""
    t = np.linspace(0, 2 * np.pi, n, endpoint=False)
    return np.concatenate([np.stack([np.full(n, x), a * np.cos(t), b * np.sin(t)], 1) for x, a, b in st])


def hull(pts):
    return trimesh.convex.convex_hull(pts)


def drum(r, hw, ch=4.0, n=96):
    t = np.linspace(0, 2 * np.pi, n, endpoint=False)
    ring = lambda rr, y: np.stack([rr * np.cos(t), np.full(n, y), rr * np.sin(t)], 1)
    return hull(np.concatenate([ring(r, -hw + ch), ring(r, hw - ch), ring(r - ch, -hw), ring(r - ch, hw)]))


def band(r0, r1, x, w, n=96):   # a thin ring round a link (roll seam / accent), axis x
    t = np.linspace(0, 2 * np.pi, n, endpoint=False)
    out = trimesh.creation.annulus(r_min=r0, r_max=r1, height=w, sections=n)
    out.apply_transform(trimesh.transformations.rotation_matrix(np.pi / 2, [0, 1, 0]))
    out.apply_translation([x, 0, 0])
    return out


def pose(m, th, at):
    m = m.copy()
    m.apply_transform(trimesh.transformations.rotation_matrix(-th, [0, 1, 0]))   # +th lifts +x toward +z
    m.apply_translation(at)
    return m


P = {}
# base + turret: the v10 desk puck footprint, a collar up into a cradle under the shoulder cluster
t = np.linspace(0, 2 * np.pi, 96, endpoint=False)
disc = lambda r, z: np.stack([SH[0] + r * np.cos(t), r * np.sin(t), np.full(96, z)], 1)
P['base'] = (hull(np.concatenate([disc(78, ZB), disc(78, ZB + 40), disc(72, ZB + 52)])), 'skin')
P['collar'] = (hull(np.concatenate([disc(66, ZB + 54), disc(58, SH[2] - 40)])), 'skin')
# shoulder cluster: J2 RS04 + J4 RS04 side by side on one axis (2 x 52 mm + cranks + walls)
P['shoulder'] = (pose(drum(68.0, 78.0), 0.0, SH), 'drum')
P['shoulder_band'] = (pose(drum(68.6, 6.0, ch=0.5), 0.0, SH), 'skin')   # the parting line J2 | J4 on the cluster
# upper arm: two coupler rods (r 35 crank sweep) in a slim convex shell, full at the shoulder, tapering to the elbow
up = hull(rings([(30, 44, 56), (120, 40, 52), (230, 36, 46), (U - 46, 35, 44)]))
P['upper'] = (pose(up, TH[0], SH), 'skin')
EL = SH + U * np.array([math.cos(TH[0]), 0, math.sin(TH[0])])
P['elbow'] = (pose(drum(46.0, 38.0), 0.0, EL), 'drum')        # rocker cranks + crossed-roller bearing: a small knuckle
# forearm: J5 RS02 roll cartridge just past the elbow (OD 78.5), roll seam, then on to the wrist pitch
fo = hull(rings([(48, 36, 44), (80, 44, 45), (130, 41, 42), (FO - 50, 38, 40)]))
P['fore'] = (pose(fo, TH[1], EL), 'skin')
P['J5'] = (pose(band(0.0, 45.2, 118.0, 2.0), TH[1], EL), 'drum')   # the J5 roll parting line
WR = EL + FO * np.array([math.cos(TH[1]), 0, math.sin(TH[1])])
P['wristdrum'] = (pose(drum(48.0, 40.0), 0.0, WR), 'drum')        # J6 RS02 as v10
wr = hull(rings([(24, 38, 44), (70, 34, 38), (TL, 32, 33)]))
P['wrist'] = (pose(wr, TH[2], WR), 'skin')
P['ring'] = (pose(band(0.0, 33.6, TL + 2.0, 2.0), TH[2], WR), 'accent')
P['face'] = (pose(trimesh.creation.cylinder(radius=29.0, height=3.0, sections=96).apply_transform(
    trimesh.transformations.rotation_matrix(np.pi / 2, [0, 1, 0])).apply_translation([TL + 4.5, 0, 0]), TH[2], WR), 'trim')

KIND = os.environ.get('C2_ELBOW')   # elbow_join.py: drum / saddle / round / crease (unset = the first massing)
if KIND:
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    import elbow_join as EJ
    for k in ('upper', 'elbow', 'fore'):
        P.pop(k, None)
    for k, (m, mat, own) in EJ.build(KIND, U=U, FO=FO).items():
        P['ej_' + k] = (pose(m, TH[0] if own == 'upper' else TH[1], EL), mat)
TAG = os.environ.get('C2_TAG', 'c2')
lines = []
for k, (m, mat) in P.items():
    fn = '%s-%s.stl' % (TAG, k)
    m.export(os.path.join(D, fn))
    lines.append('[let %s_%s [import-mesh-scaled 0.001 0.001 0.001 "%s"]]\n[root %s_%s "%s"]' % (TAG, k, fn, TAG, k, mat))
with open(os.path.join(D, 'bio2.loon'), 'a') as f:
    f.write('\n' + '\n'.join(lines) + '\n')
print('shoulder axis', SH, 'base z', ZB)
