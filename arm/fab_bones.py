"""Bones fab package: one STEP per made part + a DFM report against SendCutSend's published rules.

    ROSE_ARM=lymb-mini python3 arm/fab_bones.py OUTDIR       (or ROSE_ARM=v10 [ROSE_ARM_TWIN_SH=1])
    The frame is rose_fork's default (kit since 2026-12-16); ROSE_ARM_FRAME=bones for the billet package.
    kit: plates are laser parts in their zero-pose frame; tubes get 2 tab slots per end (the tongue's clocking)
    and the 2 x M4 cross-holes at rose_fork.KIT_BOLT, along z.
    with $VCAD set, each part also gets a B-rep STEP (vcad export --strict-brep); parts whose booleans crack get none

Parts come from rose_fork.BONE_PARTS (ROSE_ARM_FRAME=bones). Tubes are written along +Y from the origin, as SCS
asks for tube files; billet parts stay in the arm's zero-pose frame. Cross-holes (2 x M4 through-bolt + nyloc per
tube end, at 7 and 15 mm from the socket floor, along z) are cut in both the tube and its socket.

SCS rules checked (sendcutsend.com, read 2026-12-16; recheck before ordering):
  CNC: 6061-T6 billet only; part 1 x 1 x 1 in .. 7 x 7 x 12 in; min internal cutout 0.125 in; inside corners
       R >= 0.0625 in; +/-0.005 in; no turning; Class II anodize available.
  Tube: round 6061 OD x wall 25.4 x 1.6, 38.1 x 1.65, 50.8 x 3.18 (and 19.05); length <= 60 in; full-depth cuts
       normal to the wall; no taps, no post-processing.
  Laser: 6061 / 5052 sheet .040 - .750 in.
"""
import json
import math
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import rose_fork as F
import rose_arm_geom as Gm
from rose_arm_geom import add, sub, mul, unit

IN = 0.0254
X_HOLE = (0.007, 0.015)     # cross-hole stations from the socket floor
R_HOLE = 0.00225            # M4 clearance, 4.5 mm


def prim_solid(p):
    link, mat, o, u, v, ol, vec = p[:7]
    body = F.prim_loon((link, mat, o, u, v, ol, vec))
    n = unit(vec)
    for h in (p[7] if len(p) > 7 else []):
        cut = F.prim_loon((link, mat, sub(o, mul(n, 0.001)), u, v, h, add(vec, mul(n, 0.002))))
        body = '[difference %s %s]' % (cut, body)      # loon: [difference cutter body]
    return body


def dxf(fn, prim):
    """A flat part's sketch (outline + holes, in metres) as an R12 DXF in mm: what a laser house cuts from."""
    ents = []
    def seg(it):
        if it[0] == 'line':
            (x0, y0), (x1, y1) = it[1], it[2]
            ents.append('0\nLINE\n8\n0\n10\n%.4f\n20\n%.4f\n11\n%.4f\n21\n%.4f' % (x0 * 1e3, y0 * 1e3, x1 * 1e3, y1 * 1e3))
        else:
            a, b, c, ccw = it[1], it[2], it[3], it[4]
            r = math.hypot(a[0] - c[0], a[1] - c[1])
            t0 = math.degrees(math.atan2(a[1] - c[1], a[0] - c[0]))
            t1 = math.degrees(math.atan2(b[1] - c[1], b[0] - c[0]))
            if not ccw:
                t0, t1 = t1, t0
            ents.append('0\nARC\n8\n0\n10\n%.4f\n20\n%.4f\n40\n%.4f\n50\n%.4f\n51\n%.4f' % (c[0] * 1e3, c[1] * 1e3, r * 1e3, t0 % 360, t1 % 360))
    for it in prim[5]:
        seg(it)
    for h in (prim[7] if len(prim) > 7 else []):
        for it in h:
            seg(it)
    open(fn, 'w').write('0\nSECTION\n2\nENTITIES\n' + '\n'.join(ents) + '\n0\nENDSEC\n0\nEOF\n')


def union(xs):
    out = xs[0]
    for x in xs[1:]:
        out = '[union %s %s]' % (out, x)
    return out


def cross_holes(stations, r_out):
    """Cylinders along z through the arm axis at each x."""
    return [F.prim_loon(Gm.cylinder('x', 'x', (x, 0.0, F.Z_SH - r_out - 0.002), (x, 0.0, F.Z_SH + r_out + 0.002), R_HOLE)) for x in stations]


def bbox(prims):
    pts = [q for p in prims for q in Gm.prim_points(p[:7], step=0.002)]
    lo = [min(q[i] for q in pts) for i in range(3)]
    hi = [max(q[i] for q in pts) for i in range(3)]
    return [hi[i] - lo[i] for i in range(3)]


def min_hole(prims):
    """Smallest round hole (diameter, m) cut in the part's sketches."""
    ds = []
    for p in prims:
        for h in (p[7] if len(p) > 7 else []):
            if len(h) == 2 and all(it[0] == 'arc' for it in h):
                c, a = h[0][3], h[0][1]
                ds.append(2 * math.hypot(a[0] - c[0], a[1] - c[1]))
    return min(ds) if ds else None


def main(out):
    os.makedirs(out, exist_ok=True)
    F.build()
    tubes = {n: ps[0] for n, pr, ps in F.BONE_PARTS if pr == 'tube'}
    # socket floors: each tube's two ends
    ends = []
    for n, p in tubes.items():
        x0 = p[2][0]
        ends += [(x0, +1), (x0 + p[6][0], -1)]
    rows = []
    for name, proc, prims in F.BONE_PARTS:
        mass = sum(F.prim_mass(p) or 0.0 for p in prims)
        dims = sorted(bbox(prims))
        flags = []
        if proc == 'tube':
            p = prims[0]
            L = math.hypot(*p[6])
            D = 2 * abs(p[5][0][1][0])
            key = [k for k, (d, t) in F.SCS_TUBE.items() if abs(d - D) < 1e-4][0]
            Dm, t = F.SCS_TUBE[key]
            def tube_solid(through):
                body = F.prim_loon(Gm.cylinder(name, 'tube', (0, 0, 0), (0, L, 0), Dm / 2))
                cut = F.prim_loon(Gm.cylinder(name, 'tube', (0, -0.001, 0), (0, L + 0.001, 0), Dm / 2 - t))
                sol = '[difference %s %s]' % (cut, body)
                XH = F.KIT_BOLT if F.KIT else X_HOLE
                if F.KIT:   # tab slots at both ends, at +/-x (the tongue lies in the tube file's x-y plane)
                    a = F.KT / 2 + 0.0001
                    spans = [(-Dm, 2 * Dm)] if through else [(Dm / 2 - t - 0.0005, t + 0.001), (-Dm / 2 - 0.0005, t + 0.001)]
                    for y0 in (-0.001, L - F.KIT_TAB - 0.0001):
                        for x0, w in spans:      # vcad's B-rep booleans crack on one or the other, tube by tube
                            box = F.prim_loon(('x', 'x', (x0, y0, -a), (1, 0, 0), (0, 1, 0),
                                               [('line', (0, 0), (w, 0)), ('line', (w, 0), (w, F.KIT_TAB + 0.0011)),
                                                ('line', (w, F.KIT_TAB + 0.0011), (0, F.KIT_TAB + 0.0011)), ('line', (0, F.KIT_TAB + 0.0011), (0, 0))], (0, 0, 2 * a)))
                            sol = '[difference %s %s]' % (box, sol)
                for y in [s_ for s_ in XH] + [L - s_ for s_ in XH]:
                    sol = '[difference %s %s]' % (F.prim_loon(Gm.cylinder('x', 'x', (0, y, -Dm), (0, y, Dm), R_HOLE)), sol)
                return sol
            solid = tube_solid(True)
            alt = tube_solid(False)
            if L > 60 * IN:
                flags.append('longer than 60 in')
            if L < Dm + 0.1 * IN:
                flags.append('shorter than OD + 0.1 in')
            spec = 'SCS laser tube 6061 round %.2f x %.2f mm, L %.1f mm, 4 x %.1f cross-holes%s' % (Dm * 1e3, t * 1e3, L * 1e3, 2 * R_HOLE * 1e3,
                                                                                                    ', 4 tab slots %.1f x %.0f mm' % ((F.KT + 0.0002) * 1e3, F.KIT_TAB * 1e3) if F.KIT else '')
        else:
            solid = union([prim_solid(p) for p in prims])
            if proc == 'cnc':
                # cross-holes through any socket of this part
                xs = []
                rings = [p for p in prims if abs(p[6][0]) > 0.010 and abs(p[6][1]) < 1e-9 and abs(p[6][2]) < 1e-9]   # along the arm axis
                for x0, sg in ends:
                    if any(min(abs(p[2][0] - x0), abs(p[2][0] + p[6][0] - x0)) < 1e-4 for p in rings):
                        xs += [x0 + sg * s for s in X_HOLE]
                if xs:
                    rs = max(F.SCS_TUBE[k][0] for k in F.bones_tubes()) / 2 + F.SOCK_W
                    for c in cross_holes(xs, rs):
                        solid = '[difference %s %s]' % (c, solid)
                if dims[0] < 1 * IN - 1e-4:
                    flags.append('under 1 in (%.1f mm)' % (dims[0] * 1e3))
                if dims[2] > 12 * IN or dims[1] > 7 * IN:
                    flags.append('over 7 x 7 x 12 in')
                mh = min_hole(prims)
                if mh is not None and mh < 0.125 * IN - 1e-5:
                    flags.append('hole %.2f mm under 0.125 in' % (mh * 1e3))
                flags.append('model inside corners R >= 1.6 mm before quoting (prims are sharp)')
                spec = 'SCS CNC 6061-T6 billet, black Class II anodize; %d cross-holes' % len(xs)
            else:
                spec = 'SCS ' + proc
                if 'laser' in proc:
                    mh = min_hole(prims)
                    th = min(dims)
                    if mh is not None and mh < 0.5 * th:
                        flags.append('hole %.2f mm under half the plate (%.2f mm) - check SCS laser minimum' % (mh * 1e3, th * 1e3))
                    if name.endswith('-neck'):
                        flags.append('neck: M4 T-nut at each pitch-wall end (M4x16 button head + DIN 562 square nut); a roll-flange end is trapped by the motor face')
        if 'laser' in proc and len(prims) == 1 and prims[0][1] != 'nub':
            dxf(os.path.join(out, name + '.dxf'), prims[0])
            rows_dxf = True
        fn = os.path.join(out, name + '.loon')
        open(fn, 'w').write('; %s - GENERATED by arm/fab_bones.py (%s)\n[let part %s]\n[root part "aluminum"]\n' % (name, os.environ.get('ROSE_ARM'), solid))
        rows.append(dict(part=name, process=spec, g=round(mass * 1e3), envelope_mm=[round(d * 1e3, 1) for d in dims], flags=flags))
        vc = os.environ.get('VCAD')
        if vc:
            r = subprocess.run([vc, 'export', '--strict-brep', fn, fn[:-5] + '.step'], capture_output=True, text=True)
            if r.returncode and proc == 'tube' and F.KIT:     # the other slot construction
                open(fn, 'w').write('; %s - GENERATED by arm/fab_bones.py (%s)\n[let part %s]\n[root part "aluminum"]\n' % (name, os.environ.get('ROSE_ARM'), alt))
                r = subprocess.run([vc, 'export', '--strict-brep', fn, fn[:-5] + '.step'], capture_output=True, text=True)
            if r.returncode:    # a mesh STEP is no use to a CNC quote (and runs to 100s of MB): write none
                rows[-1]['flags'].append('no B-rep STEP (vcad: cracked boolean) - ' + ('cut from the DXF' if os.path.exists(fn[:-5] + '.dxf') else 'draw it as clean CAD'))
                if os.path.exists(fn[:-5] + '.step'):
                    os.remove(fn[:-5] + '.step')
    if F.KIT:   # 2026-12-18: the base, turret and pedestal plates too (rose_fork.build(), shared with the fork), one DXF + STEP each
        import dfm as D
        groups = {}
        for p in F.build():
            if p[0] not in ('base', 'turret') or not D.classify(p)[0].startswith('router'):
                continue
            t = Gm.norm(p[6])
            if p[0] == 'base':
                name = 'foot' if t > 0.005 else ('pedestal-base' if p[1] == 'base' else 'pedestal-side')
            elif p[1] == 'base':
                name = 'turret-disc'
            else:
                big = max(abs(q[1][1]) for q in p[5] if q[0] == 'line') > 0.030 if any(q[0] == 'line' for q in p[5]) else False
                name = ('tower-' if big else 'j2-spacer-') + ('a' if p[2][1] > 0 else 'b')
            groups.setdefault(D.key(p), (name, []))[1].append(p)
        names = {}
        for k, (name, ps) in groups.items():
            names[name] = names.get(name, 0) + 1
            if names[name] > 1:
                name = '%s-%d' % (name, names[name])
            p = ps[0]
            t = Gm.norm(p[6])
            fn = os.path.join(out, name + '.loon')
            dxf(os.path.join(out, name + '.dxf'), p)
            open(fn, 'w').write('; %s - GENERATED by arm/fab_bones.py (%s)\n[let part %s]\n[root part "aluminum"]\n' % (name, os.environ.get('ROSE_ARM'), prim_solid(p)))
            flags = []
            mh = min_hole([p])
            if mh is not None and mh < 0.5 * t:
                flags.append('hole %.2f mm under half the plate' % (mh * 1e3))
            vc = os.environ.get('VCAD')
            if vc and subprocess.run([vc, 'export', '--strict-brep', fn, fn[:-5] + '.step'], capture_output=True).returncode:
                flags.append('no B-rep STEP (vcad: cracked boolean) - cut from the DXF')
            rows.append(dict(part=name, process='SCS laser 6061 %.2f mm (%s in), qty %d' % (t * 1e3, {6.3: '1/4', 6.4: '1/4', 3.2: '1/8', 4.8: '3/16'}.get(round(t * 1e3, 1), '?'), len(ps)),
                             g=round(sum(F.prim_mass(q) or 0.0 for q in ps) * 1e3), envelope_mm=[round(d * 1e3, 1) for d in sorted(bbox([p]))], flags=flags,
                             base=True))
    json.dump(rows, open(os.path.join(out, 'parts.json'), 'w'), indent=1)
    for r in rows:
        print('%-16s %4d g  %-28s %s' % (r['part'], r['g'], 'x'.join('%.0f' % d for d in r['envelope_mm']), r['process']))
        for f in r['flags']:
            print('%18s- %s' % ('', f))
    print('frame past J2: %d g in %d parts' % (sum(r['g'] for r in rows if not r.get('base')), len([r for r in rows if not r.get('base')])))
    print('base, turret, pedestal: %d g in %d parts' % (sum(r['g'] for r in rows if r.get('base')), len([r for r in rows if r.get('base')])))


if __name__ == '__main__':
    main(os.path.abspath(sys.argv[1] if len(sys.argv) > 1 else ('fab-kit' if F.KIT else 'fab-bones')))
