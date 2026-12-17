"""Split power planes on In3 / In4: each net is a connected region, grown by a coarse maze router.

    planes.py board.kicad_pcb [--dry] [--png out.ppm]

LAYERS below says which nets go on which plane, in routing order (big/long first). For each net:
pads are clustered (1.5 mm), then Prim-style: from the clusters already joined, Dijkstra on a G mm grid
to the nearest unjoined cluster through cells no other net owns; the path is claimed with half-width
R(net) (cells within R of the path). Cells next to another net's cells are never claimed, so regions keep
a gap. When every net is placed, free cells are handed out by a multi-source BFS from the regions (this
only ever adds cells touching a region, so each region stays connected) and become plane too.
Old zones on In3/In4 are removed first. Prints, per net, clusters joined / failed; nothing fails silently.
"""
import heapq, math, os, sys
import pcbnew

FM, TM = pcbnew.FromMM, pcbnew.ToMM
G = 0.4
LAYERS = {
    'In3': ['VSYS_OR', 'VWIDE', 'HAT_VBAT', 'V12'],
    'In4': ['+5V_MOD', 'BAT_P', '+5V', 'DOCK_VBUS', 'VBUS_PD', 'CHG_VIN', '+3V3_M2'],
}
AMPS = {}


def table():
    src = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'current.py')).read()
    ns = {}
    exec('TABLE = ' + src.split('TABLE = ')[1].split('\nHV = ')[0], ns)
    return ns['TABLE']


def R(net):
    a = AMPS.get(net, 1)
    return 1.6 if a >= 7 else 1.2 if a >= 5 else 0.8


def main():
    B = sys.argv[1]
    dry = '--dry' in sys.argv
    b = pcbnew.LoadBoard(B)
    for n, a, s, c in table():
        AMPS[n] = a
    bb = b.GetBoardEdgesBoundingBox()
    x0, y0, x1, y1 = TM(bb.GetX()), TM(bb.GetY()), TM(bb.GetRight()), TM(bb.GetBottom())
    nx, ny = int((x1 - x0) / G), int((y1 - y0) / G)
    cell = lambda x, y: (min(ny - 1, max(0, int((y - y0) / G))), min(nx - 1, max(0, int((x - x0) / G))))
    # blocked: board edge margin, NPTH holes / mounting pads of other nets handled by fill; edge 0.6 mm
    em = int(math.ceil(0.6 / G))
    for lname, nets in LAYERS.items():
        L = {'In3': pcbnew.In3_Cu, 'In4': pcbnew.In4_Cu}[lname]
        own = [[None] * nx for _ in range(ny)]
        for j in range(ny):
            for i in range(nx):
                if i < em or j < em or i >= nx - em or j >= ny - em:
                    own[j][i] = '#'
        # NPTH / big holes block
        for f in b.Footprints():
            for p in f.Pads():
                if p.GetAttribute() == pcbnew.PAD_ATTRIB_NPTH:
                    r = TM(max(p.GetSize().x, p.GetSize().y)) / 2 + 0.3
                    cx, cy = TM(p.GetPosition().x), TM(p.GetPosition().y)
                    for j in range(cell(0, cy - r)[0], cell(0, cy + r)[0] + 1):
                        for i in range(cell(cx - r, 0)[1], cell(cx + r, 0)[1] + 1):
                            if math.hypot(x0 + (i + .5) * G - cx, y0 + (j + .5) * G - cy) <= r:
                                own[j][i] = '#'
        pads = {n: [] for n in nets}
        for f in b.Footprints():
            for p in f.Pads():
                if p.GetNetname() in pads:
                    pads[p.GetNetname()].append((TM(p.GetPosition().x), TM(p.GetPosition().y)))

        def free_for(n, j, i):
            if own[j][i] not in (None, n):
                return False
            for dj in (-1, 0, 1):
                for di in (-1, 0, 1):
                    e, g = j + dj, i + di
                    if 0 <= e < ny and 0 <= g < nx and own[e][g] not in (None, n, '#'):
                        return False
            return True

        def claim(n, j, i, rr):
            k = int(math.ceil(rr / G))
            for dj in range(-k, k + 1):
                for di in range(-k, k + 1):
                    e, g = j + dj, i + di
                    if 0 <= e < ny and 0 <= g < nx and dj * dj + di * di <= (rr / G) ** 2 and free_for(n, e, g):
                        own[e][g] = n

        report = {}
        # reserve every net's pad clusters first so later nets route around them
        clus = {}
        for n in nets:
            cl = []
            for p in pads[n]:
                if all(math.dist(p, q) > 1.5 for q in cl):
                    cl.append(p)
            clus[n] = cl
            for x, y in pads[n]:
                j, i = cell(x, y)
                claim(n, j, i, 0.8)
        for n in nets:
            cl = clus[n]
            for c in cl:
                j, i = cell(*c)
                claim(n, j, i, R(n))

            def region():
                s0 = cell(*cl[0])
                if own[s0[0]][s0[1]] != n:
                    return {s0}
                seen, st = {s0}, [s0]
                while st:
                    j, i = st.pop()
                    for dj, di in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                        e, g = j + dj, i + di
                        if 0 <= e < ny and 0 <= g < nx and (e, g) not in seen and own[e][g] == n:
                            seen.add((e, g))
                            st.append((e, g))
                return seen

            fails = []
            todo = list(range(1, len(cl)))
            last = None
            while True:
                src = region()
                if last is not None and len(src) <= last:
                    fails = todo
                    break
                last = len(src)
                todo = [t for t in todo if cell(*cl[t]) not in src]
                if not todo:
                    break
                dist = {s_: 0 for s_ in src}
                prev = {}
                h = [(0, s_) for s_ in src]
                heapq.heapify(h)
                hit = None
                while h:
                    d, (j, i) = heapq.heappop(h)
                    if d > dist.get((j, i), 1e18):
                        continue
                    if own[j][i] == n and (j, i) not in src:
                        hit = (j, i)
                        break
                    for dj, di, w in ((1, 0, 1), (-1, 0, 1), (0, 1, 1), (0, -1, 1)):
                        e, g = j + dj, i + di
                        if not (0 <= e < ny and 0 <= g < nx) or not free_for(n, e, g):
                            continue
                        nd = d + w
                        if nd < dist.get((e, g), 1e18):
                            dist[(e, g)] = nd
                            prev[(e, g)] = (j, i)
                            heapq.heappush(h, (nd, (e, g)))
                if hit is None:
                    fails = todo
                    break
                p = hit
                while p in prev:
                    claim(n, p[0], p[1], R(n))
                    p = prev[p]
            joined = [0] + [t for t in range(1, len(cl)) if t not in fails]
            print('  routed', lname, n, len(cl), 'clusters, fails', len(fails), flush=True)
            report[n] = (len(joined), fails and [cl[t] for t in fails])
        # grow free cells into regions
        q = [(j, i) for j in range(ny) for i in range(nx) if own[j][i] not in (None, '#')]
        k = 0
        while k < len(q):
            j, i = q[k]
            k += 1
            n = own[j][i]
            for dj, di in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                e, g = j + dj, i + di
                if 0 <= e < ny and 0 <= g < nx and own[e][g] is None:
                    own[e][g] = n
                    q.append((e, g))
        for n in nets:
            cnt = sum(r.count(n) for r in own)
            print('%s %-9s clusters %d joined, area %.0f mm2, FAILED %s' % (lname, n, report[n][0], cnt * G * G, report[n][1] or '-'))
        if '--png' in sys.argv:
            out = sys.argv[sys.argv.index('--png') + 1].replace('.ppm', '_%s.ppm' % lname)
            pal = {}
            cols = [(230, 80, 60), (60, 160, 230), (90, 200, 90), (230, 190, 40), (170, 90, 220), (240, 130, 200), (80, 220, 210), (150, 150, 60)]
            with open(out, 'wb') as f:
                f.write(b'P6 %d %d 255\n' % (nx, ny))
                for j in range(ny):
                    for i in range(nx):
                        n = own[j][i]
                        c = (20, 20, 20) if n is None else (90, 90, 90) if n == '#' else pal.setdefault(n, cols[len(pal) % len(cols)])
                        f.write(bytes(c))
            print('png', out, pal)
        if dry:
            continue
        for z in list(b.Zones()):
            if z.GetLayer() == L:
                b.Remove(z)
        for n in nets:
            ps = pcbnew.SHAPE_POLY_SET()
            for j in range(ny):
                i = 0
                while i < nx:
                    if own[j][i] != n:
                        i += 1
                        continue
                    k2 = i
                    while k2 < nx and own[j][k2] == n:
                        k2 += 1
                    r = pcbnew.SHAPE_LINE_CHAIN()
                    for px, py in ((i, j), (k2, j), (k2, j + 1), (i, j + 1)):
                        r.Append(FM(x0 + px * G), FM(y0 + py * G))
                    r.SetClosed(True)
                    qq = pcbnew.SHAPE_POLY_SET()
                    qq.AddOutline(r)
                    ps.BooleanAdd(qq)
                    i = k2
            ps.Simplify()
            z = pcbnew.ZONE(b)
            z.SetLayer(L)
            z.SetNet(b.FindNet(n))
            z.SetLocalClearance(FM(0.2))
            z.SetMinThickness(FM(0.25))
            z.SetPadConnection(pcbnew.ZONE_CONNECTION_FULL)
            z.SetIslandRemovalMode(pcbnew.ISLAND_REMOVAL_MODE_ALWAYS)
            z.SetAssignedPriority(1)
            for k3 in range(ps.OutlineCount()):
                z.Outline().AddOutline(ps.Outline(k3))
            z.SetZoneName('plane_%s_%s' % (lname, n))
            b.Add(z)
    if not dry:
        b.Save(B)


main()
