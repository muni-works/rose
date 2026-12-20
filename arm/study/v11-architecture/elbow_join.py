"""C2 elbow: how the two links meet the elbow (Cam: "the links to this joint need to be more elegant").
In C2 the elbow carries no motor - a bearing and the rod rockers - so the joint can take any size and shape.

  drum   - (as the first massing) a separate knuckle drum, both links flat-cut short of it: wedge gaps, three objects
  saddle - a knuckle drum the links' own depth and width; both link ends cut as coaxial saddles (constant 1.5 mm gap)
  round  - no separate drum: the upper arm's end IS the joint, rounded about the elbow axis at its own half-depth
           (tangent, a stadium side-on); the forearm's root is a coaxial cup hugging it; a small axle cap marks the pivot
  crease - round, plus a human elbow's crease: each link's flexor (fold) side bevelled back from the axis at
           LYMB_C2_CREASE deg below its own axis line, so the arm folds one way and the outside stays tangent
  fork   - round, plus the forearm's root as two cheeks outside the upper's rounded end (a clevis), flush with its sides

Local frame: elbow axis = y through the origin, upper arm along -x, forearm along +x before folding.
`python elbow_join.py` sweeps each join's fold range (forearm about y, + = fold down / inward)."""
import math, os, sys
import numpy as np, trimesh
from manifold3d import Manifold, Mesh

A, B, GAP = 35.0, 44.0, 1.5      # link half-width (along the axis) and half-depth at the elbow; seam gap


def rings(st, n=96):
    t = np.linspace(0, 2 * np.pi, n, endpoint=False)
    return np.concatenate([np.stack([np.full(n, x), a * np.cos(t), b * np.sin(t)], 1) for x, a, b in st])


def ycyl(r, hw, n=128, x=0.0, ch=0.0):
    t = np.linspace(0, 2 * np.pi, n, endpoint=False)
    ring = lambda rr, y: np.stack([x + rr * np.cos(t), np.full(n, y), rr * np.sin(t)], 1)
    pts = [ring(r, -hw + ch), ring(r, hw - ch)] + ([ring(r - ch, -hw), ring(r - ch, hw)] if ch else [])
    return trimesh.convex.convex_hull(np.concatenate(pts))


M = lambda t: Manifold(Mesh(vert_properties=np.asarray(t.vertices, np.float32), tri_verts=np.asarray(t.faces, np.uint32)))


def T(m):
    o = m.to_mesh()
    return trimesh.Trimesh(np.asarray(o.vert_properties)[:, :3], np.asarray(o.tri_verts), process=False)


def build(kind, U=300.0, FO=200.0):
    """-> dict name: (trimesh, material, 'upper'|'fore') in the local frame (elbow at the origin)."""
    up_st = [(-U + 30, 44, 56), (-U + 120, 40, 52), (-70, 36, 46), (-30, A, B)]
    fo_st = [(30, A + 2, B + 1), (80, 44, 45), (130, 41, 42), (FO - 50, 38, 40)]
    out = {}
    cut = M(ycyl(B + GAP + (2.0 if kind == 'saddle' else 0.0), 200))
    if kind == 'drum':
        out['upper'] = (trimesh.convex.convex_hull(rings([(x, a, b) for x, a, b in up_st if x < -46])), 'skin', 'upper')
        out['knuckle'] = (ycyl(46.0, 38.0, ch=4.0), 'drum', 'upper')
        out['fore'] = (trimesh.convex.convex_hull(rings([(48, 36, 44)] + fo_st[1:])), 'skin', 'fore')
    elif kind == 'saddle':
        R = B + 2.0
        out['upper'] = (T(M(trimesh.convex.convex_hull(rings(up_st + [(0, A, B)]))) - cut), 'skin', 'upper')
        out['knuckle'] = (ycyl(R, A, ch=3.0), 'drum', 'upper')
        out['fore'] = (T(M(trimesh.convex.convex_hull(rings([(0, A, B)] + fo_st))) - cut), 'skin', 'fore')
    else:   # round / fork: the upper's end rounded about the axis at its half-depth
        end = ycyl(B, A, ch=3.0)
        up = trimesh.convex.convex_hull(np.concatenate([rings(up_st), end.vertices]))
        out['upper'] = (up, 'skin', 'upper')
        for sg in (-1, 1):   # the axle cap: a small dark disc flush in each side face
            out['cap%+d' % sg] = (trimesh.creation.cylinder(radius=13.0, height=1.0, sections=64).apply_transform(
                trimesh.transformations.rotation_matrix(np.pi / 2, [1, 0, 0])).apply_translation([0, sg * (A + 0.1), 0]), 'drum', 'upper')
        fo = trimesh.convex.convex_hull(rings([(0, A, B)] + fo_st))
        if kind in ('round', 'crease'):
            out['fore'] = (T(M(fo) - cut), 'skin', 'fore')
        if kind == 'crease':
            c_ = math.tan(math.radians(float(os.environ.get('LYMB_C2_CREASE', 12.0))))
            wedge = lambda sx: trimesh.convex.convex_hull(np.array([[x_, y_, z_] for y_ in (-300, 300)
                                                                     for x_, z_ in ((0, 0), (sx * 1000, -1000 * c_), (sx * 1000, -1000), (0, -1000))], float))
            out['upper'] = (T(M(out['upper'][0]) - M(wedge(-1))), 'skin', 'upper')
            out['fore'] = (T(M(out['fore'][0]) - M(wedge(1))), 'skin', 'fore')
        else:   # fork: cheeks outside the upper's end, the tongue slot between them
            t_ = 6.0   # cheek thickness
            fo = trimesh.convex.convex_hull(np.concatenate([rings([(0, A + t_ + GAP, B)] + [(30, A + t_ + GAP, B + 1)] + fo_st[1:]).reshape(-1, 3),
                                                             ycyl(B, A + t_ + GAP, ch=3.0).vertices]))
            slot = M(ycyl(B + GAP, A + GAP)) + M(trimesh.creation.box(extents=[2 * B, 2 * (A + GAP), 4 * B]).apply_translation([-B, 0, 0]))
            out['fore'] = (T(M(fo) - slot), 'skin', 'fore')
            out.pop('cap-1'); out.pop('cap+1')
            for sg in (-1, 1):
                out['cap%+d' % sg] = (trimesh.creation.cylinder(radius=13.0, height=1.0, sections=64).apply_transform(
                    trimesh.transformations.rotation_matrix(np.pi / 2, [1, 0, 0])).apply_translation([0, sg * (A + t_ + GAP + 0.1), 0]), 'drum', 'fore')
    return out


def fold_range(kind, step=5):
    P = build(kind)
    up = None
    for n, (m, mat, own) in P.items():
        if own == 'upper':
            up = M(m) if up is None else up + M(m)
    fo = None
    for n, (m, mat, own) in P.items():
        if own == 'fore':
            fo = M(m) if fo is None else fo + M(m)
    lim = {}
    for sg in (1, -1):
        a = 0
        while a + step <= 175:
            R = trimesh.transformations.rotation_matrix(math.radians(sg * (a + step)), [0, 1, 0])
            if (up ^ fo.transform(R[:3, :4])).volume() > 1.0:
                break
            a += step
        lim[sg] = a
    return lim


if __name__ == '__main__':
    for k in (sys.argv[1:] or ('drum', 'saddle', 'round', 'crease')):
        l = fold_range(k)
        print('%-6s fold +%d / -%d deg (modelled, massing)' % (k, l[1], l[-1]))
