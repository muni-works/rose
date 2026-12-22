"""Focused grid router for the nerv rev A3 CAN ECO.
Reads rt.json (KiCad copper geometry), finds own-net disconnected components for the
given nets, routes them with A* on a 0.05 mm grid (5 signal layers, through vias),
and writes rt_out.json (tracks + vias) for rt_import.py.
"""
import json, sys, math, heapq, time
import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage

RES = 0.025
LN = ['F.Cu', 'In1.Cu', 'In2.Cu', 'In3.Cu', 'In4.Cu', 'In5.Cu', 'In6.Cu', 'B.Cu']
ROUTE = [0, 2, 5, 6, 7]          # layers tracks may use
PLANE_ZONE = {(1, 'GND'), (7, 'GND'), (3, 'VBUS48'), (4, '+3V3')}  # refillable planes: not obstacles
TW = 0.10; VD = 0.40; VDR = 0.20
CLR = 0.10; HVCLR = 0.20; MARG = 0.035
HV = set('P1_OUT P1_SH P1_SRC P2_OUT P2_SH P2_SRC P3_OUT P3_SH P3_SRC P4_OUT P4_SH P4_SRC P5_OUT P5_SH P5_SRC VBUS48 VIN VIN_F VIN_RAW VIN_S'.split())

D = json.load(open(sys.argv[1]))
NETS = sys.argv[2].split(',')
NEWREFS = set(sys.argv[3].split(',')) if len(sys.argv) > 3 else set()
x0, y0, x1, y1 = D['bbox']
W = int(math.ceil((x1 - x0) / RES)) + 1
H = int(math.ceil((y1 - y0) / RES)) + 1
print('grid', W, H)

netid = {'': 0}
def nid(n):
    if n not in netid:
        netid[n] = len(netid)
    return netid[n]
KEEP = -1

def to_px(p):
    return ((p[0] - x0) / RES, (p[1] - y0) / RES)

def raster(polys):
    im = Image.new('1', (W, H), 0)
    dr = ImageDraw.Draw(im)
    for outline, holes in polys:
        if len(outline) >= 3:
            dr.polygon([to_px(p) for p in outline], fill=1, outline=1)
    for outline, holes in polys:
        for h in holes:
            if len(h) >= 3:
                dr.polygon([to_px(p) for p in h], fill=0, outline=0)
    return np.array(im, dtype=bool)

# label grids: non-zone copper and zone copper (separately)
lab = np.zeros((8, H, W), np.int16)
zlab = np.zeros((8, H, W), np.int16)
smd = np.zeros((H, W), bool)   # any SMD pad on outer layers (no via-in-pad)
t0 = time.time()
# rasterize per (layer, net) batches for speed
from collections import defaultdict
batches = defaultdict(list)
zb = defaultdict(list)
RIP = json.load(open(sys.argv[4])).get('rip', {}) if len(sys.argv) > 4 else {}
ripped = []
def in_box(p, b):
    return b[0] <= p[0] <= b[2] and b[1] <= p[1] <= b[3]
if RIP:
    keep_items = []
    for it in D['items']:
        if it['k'] == 'trk' and it['net'] in RIP['nets'] and (in_box(it['s'], RIP['box']) or in_box(it['e'], RIP['box'])):
            ripped.append(dict(layer=it['layer'], s=it['s'], e=it['e'], net=it['net']))
            continue
        keep_items.append(it)
    D['items'] = keep_items
    print('ripped', len(ripped))
for it in D['items']:
    L = LN.index(it['layer'])
    if it['k'] == 'zone':
        zb[(L, it['net'])].extend(it['polys'])
    elif it['k'] == 'keepout':
        batches[(L, '__KEEP__')].extend(it['polys'])
    else:
        batches[(L, it['net'])].extend(it['polys'])
for (L, n), ps in batches.items():
    m = raster(ps)
    lab[L][m] = KEEP if n == '__KEEP__' else (nid(n) if n else KEEP)
for (L, n), ps in zb.items():
    m = raster(ps)
    zlab[L][m] = nid(n)
for p in D['pads']:
    pass
for it in D['items']:
    if it['k'] == 'pad':
        pd = [q for q in D['pads'] if False]
# smd pads mask
smdpolys = [it['polys'] for it in D['items'] if it['k'] == 'pad' and it['layer'] in ('F.Cu', 'B.Cu')]
padinfo = {(p['ref'], p['num']): p for p in D['pads']}
sp = []
for it in D['items']:
    if it['k'] == 'pad' and it['layer'] in ('F.Cu', 'B.Cu') and padinfo[(it['ref'], it['num'])]['smd']:
        sp.extend(it['polys'])
smd = raster(sp)
board = raster(D['edge'])
print('raster %.1fs' % (time.time() - t0), 'nets', len(netid))
hvids = {netid[n] for n in HV if n in netid}
inv = {v: k for k, v in netid.items()}

holes = D['holes']

def disk(r):
    k = int(math.ceil(r / RES))
    yy, xx = np.mgrid[-k:k + 1, -k:k + 1]
    return (xx * xx + yy * yy) * RES * RES <= r * r

new_tracks = []
new_vias = []

def commit_track(L, a, b, n):
    im = Image.new('1', (W, H), 0)
    dr = ImageDraw.Draw(im)
    pa, pb = to_px(a), to_px(b)
    wpx = TW / RES
    dr.line([pa, pb], fill=1, width=max(1, int(round(wpx))))
    r = wpx / 2
    dr.ellipse([pa[0] - r, pa[1] - r, pa[0] + r, pa[1] + r], fill=1)
    dr.ellipse([pb[0] - r, pb[1] - r, pb[0] + r, pb[1] + r], fill=1)
    m = np.array(im, dtype=bool)
    lab[L][m] = nid(n)

def commit_via(p, n):
    cx, cy = to_px(p)
    r = VD / 2 / RES
    for L in range(8):
        im = Image.new('1', (W, H), 0)
        ImageDraw.Draw(im).ellipse([cx - r, cy - r, cx + r, cy + r], fill=1)
        lab[L][np.array(im, dtype=bool)] = nid(n)
    holes.append((p[0], p[1], VDR / 2, n))

def components(n, win, use_zone_layers):
    """3D connected components of own-net copper inside window. returns label array (8,h,w)"""
    ys, xs = win
    i = nid(n)
    own = (lab[:, ys, xs] == i)
    for L in range(8):
        if L in use_zone_layers:
            own[L] |= (zlab[L, ys, xs] == i)
    st = np.zeros((3, 3, 3), bool); st[1] = ndimage.generate_binary_structure(2, 2)
    comp, k = ndimage.label(own, structure=st)
    # merge across layers through holes of this net (vias / THT)
    parent = list(range(k + 1))
    def f(a):
        while parent[a] != a:
            parent[a] = parent[parent[a]]; a = parent[a]
        return a
    for hx, hy, hr, hn in holes:
        if hn != n:
            continue
        cx = int(round((hx - x0) / RES)) - xs.start
        cy = int(round((hy - y0) / RES)) - ys.start
        if not (0 <= cx < comp.shape[2] and 0 <= cy < comp.shape[1]):
            continue
        ids = {int(comp[L, cy, cx]) for L in range(8) if comp[L, cy, cx] > 0}
        ids = list(ids)
        for a in ids[1:]:
            parent[f(a)] = f(ids[0])
    mp = np.array([f(a) for a in range(k + 1)])
    return mp[comp]

def route_net(n, win_mm, src_mask=None, tgt_mask=None, max_exp=3_000_000):
    """route between components. returns list of (cells) or None"""
    (wx0, wy0, wx1, wy1) = win_mm
    cx0 = max(0, int((wx0 - x0) / RES)); cx1 = min(W, int((wx1 - x0) / RES) + 1)
    cy0 = max(0, int((wy0 - y0) / RES)); cy1 = min(H, int((wy1 - y0) / RES) + 1)
    ys, xs = slice(cy0, cy1), slice(cx0, cx1)
    h, w = cy1 - cy0, cx1 - cx0
    i = nid(n)
    clr = HVCLR if n in HV else CLR
    # obstacles per route layer
    rtrack = TW / 2 + MARG
    obst = {}
    viablk = np.zeros((h, w), bool)
    for L in range(8):
        l = lab[L, ys, xs]; z = zlab[L, ys, xs]
        foreign = (l != 0) & (l != i)
        zfor = (z != 0) & (z != i)
        zf = np.zeros_like(zfor)
        for zn in np.unique(z[zfor]):
            name = inv[int(zn)]
            if (L, name) not in PLANE_ZONE:
                zf |= (z == zn)
        foreign_all = foreign | zf
        hvl = list(hvids) if hvids else [-99]
        hvm = (foreign & np.isin(l, hvl)) | (zf & np.isin(z, hvl))
        nm = foreign_all & ~hvm
        dn = ndimage.binary_dilation(nm, disk(rtrack + clr)) if nm.any() else nm
        dh = ndimage.binary_dilation(hvm, disk(rtrack + HVCLR)) if hvm.any() else hvm
        ob = dn | dh
        if L in ROUTE:
            obst[L] = ob
        vnm = foreign & ~np.isin(l, hvl); vhm = foreign & np.isin(l, hvl)
        vn = ndimage.binary_dilation(vnm, disk(VD / 2 + clr + MARG)) if vnm.any() else vnm
        vh = ndimage.binary_dilation(vhm, disk(VD / 2 + HVCLR + MARG)) if vhm.any() else vhm
        viablk |= vn | vh
    # board edge
    out = ~board[ys, xs]
    eo = ndimage.binary_dilation(out, disk(0.3 + TW / 2 + MARG))
    for L in obst:
        obst[L] |= eo
    viablk |= ndimage.binary_dilation(out, disk(0.3 + VD / 2 + MARG))
    # no via in any smd pad (any net) incl own
    viablk |= ndimage.binary_dilation(smd[ys, xs], disk(VD / 2 + 0.08))
    # track keepout around every drilled hole (min_hole_clearance 0.19)
    yy0, xx0 = np.mgrid[0:h, 0:w]
    hk = np.zeros((h, w), bool)
    for hx, hy, hr, hn in holes:
        if hn == n:
            continue
        rr = hr + 0.19 + TW / 2 + MARG
        px = (hx - x0) / RES - cx0; py = (hy - y0) / RES - cy0; k = rr / RES
        if px < -k or py < -k or px > w + k or py > h + k:
            continue
        a0, a1 = max(0, int(py - k)), min(h, int(py + k) + 2)
        b0, b1 = max(0, int(px - k)), min(w, int(px + k) + 2)
        hk[a0:a1, b0:b1] |= ((xx0[a0:a1, b0:b1] - px) ** 2 + (yy0[a0:a1, b0:b1] - py) ** 2) <= k * k
    for L in obst:
        obst[L] |= hk
    # hole-to-hole and hole clearance
    hb = np.zeros((h, w), bool)
    yy, xx = np.mgrid[0:h, 0:w]
    for hx, hy, hr, hn in holes:
        rr = VDR / 2 + 0.254 + hr + MARG
        if hn != n:
            rr = max(rr, VD / 2 + clr + hr + MARG)  # hole edge vs via copper approx
        px = (hx - x0) / RES - cx0; py = (hy - y0) / RES - cy0
        k = rr / RES
        if px < -k or py < -k or px > w + k or py > h + k:
            continue
        a0, a1 = max(0, int(py - k)), min(h, int(py + k) + 2)
        b0, b1 = max(0, int(px - k)), min(w, int(px + k) + 2)
        sub = ((xx[a0:a1, b0:b1] - px) ** 2 + (yy[a0:a1, b0:b1] - py) ** 2) <= k * k
        hb[a0:a1, b0:b1] |= sub
    viablk |= hb
    return (ys, xs, obst, viablk)

def astar(obst, viablk, src, tgt, h, w, viacost=24):
    # src/tgt: dict L -> bool mask (h,w)
    RL = ROUTE
    li = {L: k for k, L in enumerate(RL)}
    free = np.stack([~obst[L] for L in RL])
    tg = np.stack([tgt.get(L, np.zeros((h, w), bool)) for L in RL])
    ty, tx = np.nonzero(tg.any(0))
    if len(ty) == 0:
        return None
    tbx0, tbx1, tby0, tby1 = tx.min(), tx.max(), ty.min(), ty.max()
    def hfn(y, x):
        dx = 0 if tbx0 <= x <= tbx1 else min(abs(x - tbx0), abs(x - tbx1))
        dy = 0 if tby0 <= y <= tby1 else min(abs(y - tby0), abs(y - tby1))
        return max(dx, dy) + 0.414 * min(dx, dy)
    g = np.full((len(RL), h, w), np.inf, np.float32)
    par = {}
    pq = []
    for L, m in src.items():
        if L not in li:
            continue
        ys_, xs_ = np.nonzero(m)
        for y, x in zip(ys_, xs_):
            k = li[L]
            g[k, y, x] = 0
            heapq.heappush(pq, (hfn(y, x), 0.0, k, y, x))
            par[(k, y, x)] = None
    nb = [(-1, 0, 1), (1, 0, 1), (0, -1, 1), (0, 1, 1), (-1, -1, 1.414), (-1, 1, 1.414), (1, -1, 1.414), (1, 1, 1.414)]
    exp = 0
    while pq:
        f, gc, k, y, x = heapq.heappop(pq)
        if gc > g[k, y, x]:
            continue
        exp += 1
        if exp > 6_000_000:
            return None
        if tg[k, y, x]:
            path = []
            s = (k, y, x)
            while s is not None:
                path.append(s); s = par[s]
            return [(RL[a], b, c) for a, b, c in path[::-1]]
        for dy, dx, c in nb:
            ny, nx = y + dy, x + dx
            if 0 <= ny < h and 0 <= nx < w and (free[k, ny, nx] or tg[k, ny, nx]):
                if dy and dx and not (free[k, y, nx] or tg[k, y, nx]) and not (free[k, ny, x] or tg[k, ny, x]):
                    continue
                ng = gc + c
                if ng < g[k, ny, nx]:
                    g[k, ny, nx] = ng
                    par[(k, ny, nx)] = (k, y, x)
                    heapq.heappush(pq, (ng + hfn(ny, nx), ng, k, ny, nx))
        if not viablk[y, x]:
            for k2 in range(len(RL)):
                if k2 == k or not (free[k2, y, x] or tg[k2, y, x]):
                    continue
                ng = gc + viacost
                if ng < g[k2, y, x]:
                    g[k2, y, x] = ng
                    par[(k2, y, x)] = (k, y, x)
                    heapq.heappush(pq, (ng + hfn(y, x), ng, k2, y, x))
    return None

def path_to_copper(path, n, ys, xs, obst=None):
    """convert cell path to tracks/vias, commit"""
    pts = []
    def mm(y, x):
        return (round(x0 + (x + xs.start) * RES, 4), round(y0 + (y + ys.start) * RES, 4))
    segs = []
    vias = []
    cur = [path[0]]
    for a, b in zip(path, path[1:]):
        if a[0] != b[0]:
            vias.append(mm(a[1], a[2]))
            segs.append(cur); cur = [b]
        else:
            cur.append(b)
    segs.append(cur)
    out = []
    for s in segs:
        L = s[0][0]
        if len(s) < 2:
            continue
        ob = obst[L] if obst is not None else None
        def vis(p, q):
            if ob is None:
                return False
            (y0_, x0_), (y1_, x1_) = (p[1], p[2]), (q[1], q[2])
            nst = int(max(abs(y1_ - y0_), abs(x1_ - x0_)) * 2) + 1
            for t in np.linspace(0, 1, nst + 1):
                yy_ = int(round(y0_ + (y1_ - y0_) * t)); xx_ = int(round(x0_ + (x1_ - x0_) * t))
                if ob[yy_, xx_]:
                    return False
            return True
        keep = [s[0]]
        j = 0
        while j < len(s) - 1:
            k = len(s) - 1
            while k > j + 1 and not vis(s[j], s[k]):
                k -= 1
            keep.append(s[k]); j = k
        keep = keep[:-1]
        keep.append(s[-1])
        for a, b in zip(keep, keep[1:]):
            A, B = mm(a[1], a[2]), mm(b[1], b[2])
            out.append((LN[L], A, B))
            commit_track(L, A, B, n)
            new_tracks.append(dict(layer=LN[L], s=A, e=B, w=TW, net=n))
    for v in vias:
        commit_via(v, n)
        new_vias.append(dict(p=v, net=n))
    return len(out), len(vias)

# ---------------- driver -----------------
padpos = {(p['ref'], p['num']): p for p in D['pads']}
results = []
SPEC = json.load(open(sys.argv[4])) if len(sys.argv) > 4 else {}
for n in NETS:
    if n not in netid:
        print('skip unknown net', n); continue
    plane_target = SPEC.get('plane', {}).get(n)   # e.g. 'In1.Cu' for GND
    for attempt in range(40):
        if plane_target:
            # each own pad on new refs: needs path to plane fill on plane layer (through via)
            want = {tuple(x) for x in SPEC.get('plane_pads', {}).get(n, [])}
            todo = [p for p in D['pads'] if p['net'] == n and ((p['ref'], p['num']) in want or (p['ref'] in NEWREFS and p['smd'] and n in SPEC.get('plane_new', [])))]
            todo = [p for p in todo if (p['ref'], p['num']) not in SPEC.setdefault('_done', {}).setdefault(n, [])]
            if not todo:
                break
            p = todo[0]
            SPEC['_done'][n].append((p['ref'], p['num']))
            win = (p['x'] - 9, p['y'] - 9, p['x'] + 9, p['y'] + 9)
            ys, xs, obst, viablk = route_net(n, win)
            h, w = obst[ROUTE[0]].shape
            L = LN.index(p['layers'][0])
            own = lab[L, ys, xs] == nid(n)
            pc = (int(round((p['x'] - x0) / RES)) - xs.start, int(round((p['y'] - y0) / RES)) - ys.start)
            cl, _ = ndimage.label(own)
            src = {L: ndimage.binary_erosion(cl == cl[pc[1], pc[0]])}
            if not src[L].any():
                src = {L: cl == cl[pc[1], pc[0]]}
            pl = LN.index(plane_target)
            plane = zlab[pl, ys, xs] == nid(n)
            plane = ndimage.binary_erosion(plane, disk(VD / 2 + 0.1))
            # target: a via-able cell on pad layer that is over the plane fill; reached cell then gets a via
            tg = {L: plane & ~viablk & ~obst[L]}
            path = astar(obst, viablk, src, tg, h, w)
            if path is None:
                np.savez_compressed('dbg/pl_%s_%s%s.npz' % (n.replace('+', 'P'), p['ref'], p['num']), src=np.stack([src.get(L, np.zeros((h, w), bool)) for L in ROUTE]), tgt=np.stack([tg.get(L, np.zeros((h, w), bool)) for L in ROUTE]), obst=np.stack([obst[L] for L in ROUTE]), via=viablk, z=np.stack([zlab[L, ys, xs] for L in ROUTE]), lab=np.stack([lab[L, ys, xs] for L in ROUTE]), org=np.array([xs.start, ys.start]))
                print('FAIL plane', n, p['ref'], p['num']); results.append(('FAIL', n, p['ref'] + '.' + p['num'])); continue
            nt, nv = path_to_copper(path, n, ys, xs, obst)
            end = path[-1]
            vp = (round(x0 + (end[2] + xs.start) * RES, 4), round(y0 + (end[1] + ys.start) * RES, 4))
            commit_via(vp, n); new_vias.append(dict(p=vp, net=n))
            print('ok plane', n, p['ref'], p['num'], 'tracks', nt, 'vias', nv + 1)
            results.append(('OK', n, p['ref'] + '.' + p['num']))
            continue
        # generic: own-net components inside board-wide window limited to region around this net
        allp = [(p['x'], p['y']) for p in D['pads'] if p['net'] == n]
        xs_ = [a for a, b in allp]; ys_ = [b for a, b in allp]
        win = (min(xs_) - 4, min(ys_) - 4, max(xs_) + 4, max(ys_) + 4)
        cx0 = max(0, int((win[0] - x0) / RES)); cx1 = min(W, int((win[2] - x0) / RES) + 1)
        cy0 = max(0, int((win[1] - y0) / RES)); cy1 = min(H, int((win[3] - y0) / RES) + 1)
        zl = set(SPEC.get('zone_layers', {}).get(n, list(range(8))))
        comp = components(n, (slice(cy0, cy1), slice(cx0, cx1)), zl)
        # components that contain a pad of this net
        ids = {}
        for p in D['pads']:
            if p['net'] != n:
                continue
            px = int(round((p['x'] - x0) / RES)) - cx0; py = int(round((p['y'] - y0) / RES)) - cy0
            for Ln in p['layers']:
                c = comp[LN.index(Ln), py, px]
                if c:
                    ids.setdefault(int(c), []).append(p['ref'] + '.' + p['num']); break
        if len(ids) <= 1:
            print('done', n, 'components', len(ids)); break
        # pick the smallest component (by pad count) as source; others targets
        srcid = min(ids, key=lambda c: (len(ids[c]), c))
        ys, xs, obst, viablk = route_net(n, win)
        h, w = obst[ROUTE[0]].shape
        src = {}; tgt = {}
        for L in ROUTE:
            s0 = comp[L] == srcid
            t0_ = (comp[L] > 0) & (comp[L] != srcid) & np.isin(comp[L], list(ids))
            s = ndimage.binary_erosion(s0); t = ndimage.binary_erosion(t0_)
            s = s if s.any() else s0; t = t if t.any() else t0_
            if L in (1, 3, 4):
                continue
            src[L] = s; tgt[L] = t
        # plane-layer copper of own net reachable via via: allow target on route layer over own plane?  (not needed)
        path = astar(obst, viablk, src, tgt, h, w)
        if path is None:
            np.savez_compressed('dbg/%s.npz' % n.replace('+', 'P'), src=np.stack([src[L] for L in ROUTE]), tgt=np.stack([tgt[L] for L in ROUTE]), obst=np.stack([obst[L] for L in ROUTE]), via=viablk, z=np.stack([zlab[L, ys, xs] for L in ROUTE]), lab=np.stack([lab[L, ys, xs] for L in ROUTE]), org=np.array([xs.start, ys.start]))
            print('FAIL', n, ids[srcid]); results.append(('FAIL', n, ids[srcid])); break
        nt, nv = path_to_copper(path, n, ys, xs, obst)
        print('ok', n, ids[srcid], '->', 'tracks', nt, 'vias', nv)
        results.append(('OK', n, ids[srcid]))
json.dump(dict(tracks=new_tracks, vias=new_vias, results=results, ripped=ripped), open(sys.argv[5] if len(sys.argv) > 5 else 'rt_out.json', 'w'))
print('total tracks', len(new_tracks), 'vias', len(new_vias))
