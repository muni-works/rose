"""nogn placement: anchors by hand (skul v2 edges, ../SPEC.md), the rest packed greedily on both sides of 85 x 56.

    python3 place/place.py [--write]

Pattern from ../../limb-controller/v03/place/place.py. Board frame: devkit P3768 (x, y) -> (x + 4, 62 - y),
I/O edge at y 79. The module (Orin, ~69.6 x 45) lies over the socket at 4 mm: under it only parts <= 1.2 mm.
Every footprint (fitted and DNP in either variant) gets its land. --write replaces the placement block of
nogn.loon.
"""
import json, math, os, re, subprocess, sys, tempfile, xml.etree.ElementTree as ET

HERE = os.path.dirname(os.path.abspath(__file__)); HAT = os.path.dirname(HERE)
KI = '/Applications/KiCad/KiCad.app/Contents/SharedSupport/footprints'
LIBS = {'nxhat': os.path.join(HAT, 'lib', 'nxhat.pretty')}
W, H = 85.0, 56.0
MARGIN, GAP = 0.5, 0.4   # courtyards already carry 0.25; 0.3 between them leaves 1 via channel per 0402 gap
HALO = {'U850': 1.5, 'U851': 1.5,   # LAN7801 / DP83TC812: RGMII + supply fan-out (route bottleneck)
        'U21': 1.2, 'U22': 1.2, 'U17': 0.8, 'U705': 0.8, 'U812': 0.8,   # pads walled in on all 8 layers in route f241720
        'U12': 1.0, 'U6': 1.0, 'U701': 0.8, 'Q1': 0.8, 'U704': 0.8, 'Q30': 0.5}   # ... and in ec44658 (PD ctrl, 3V3 buck, IMU)
BEGIN, END = ';; ---- placement (place/place.py)', ';; ---- end placement'
MODULE = (7.5, 5.5, 78.0, 52.5)          # module shadow on the top (x0, y0, x1, y1)
RAILS = {'GND', '+3V3', '+5V', '+1V8', '+5V_MOD', 'VSYS_OR', 'BAT_N'}
BACK_NO = {'U1'}
FRONT_NO = {'J31', 'J701', 'J800', 'J810', 'J811', 'J34', 'J11', 'J12', 'SW1'}   # JST-GH/PH + coin cell may go under the tall-socket module


def fp_path(fp):
    lib, name = fp.split(':', 1)
    return os.path.join(LIBS.get(lib, os.path.join(KI, lib + '.pretty')), name + '.kicad_mod')


def courtyard_pads(fp):
    t = open(fp_path(fp)).read()
    xs, ys = [], []
    for m in re.finditer(r'\((fp_line|fp_rect|fp_poly|fp_circle)(.*?)\(layer "F\.CrtYd"\)', t, re.S):
        pts = [(float(x), float(y)) for x, y in re.findall(r'\((?:start|end|xy|center) ([-\d.]+) ([-\d.]+)\)', m.group(2))]
        if m.group(1) == 'fp_circle' and len(pts) == 2:
            (cx, cy), (ex, ey) = pts; r = math.hypot(ex - cx, ey - cy); pts = [(cx - r, cy - r), (cx + r, cy + r)]
        for x, y in pts:
            xs.append(x); ys.append(y)
    pads = {}
    for num, x, y in re.findall(r'\(pad "([^"]*)" \w+ \w+\s*\(at ([-\d.]+) ([-\d.]+)', t):
        pads.setdefault(num, (float(x), float(y)))
    drills = []
    for m in re.finditer(r'\(pad "[^"]*" (?:thru_hole|np_thru_hole) \w+\s*\(at ([-\d.]+) ([-\d.]+).*?\(size ([\d.]+) ([\d.]+)\)', t, re.S):
        x, y, w, h = map(float, m.groups()); drills.append((x, y, max(w, h)))
    DRILLS[fp] = drills
    if 'MountingHole' in fp:                  # courtyard circle parses flat: use the pad ring + 0.25
        r = max([float(w) for w in re.findall(r'\(size ([\d.]+) [\d.]+\)', t)] or [6.0]) / 2 + 0.25
        xs, ys = [-r, r], [-r, r]
    if not xs:
        px = [p[0] for p in pads.values()] or [0]; py = [p[1] for p in pads.values()] or [0]
        xs, ys = [min(px) - 1, max(px) + 1], [min(py) - 1, max(py) + 1]
    return (min(xs), min(ys), max(xs), max(ys)), pads


DRILLS = {}
NETLIST = {}
LOWZONE = {'F': [], 'B': []}
FIRST = {'SW1', 'C16', 'C17', 'C18', 'C19', 'C793', 'L1', 'L2', 'L3', 'L4', 'L5', 'C20', 'C21', 'C22', 'C23', 'C27', 'C792', 'L811', 'L813'}   # power-path parts the greedy pass starved


def rot(p, a):  # KiCad: positive angle is CCW on screen with y down
    r = math.radians(a); c, s = math.cos(r), math.sin(r)
    return (p[0] * c + p[1] * s, -p[0] * s + p[1] * c)


def box(cy, x, y, a):
    pts = [rot(p, a) for p in ((cy[0], cy[1]), (cy[2], cy[1]), (cy[2], cy[3]), (cy[0], cy[3]))]
    return (x + min(p[0] for p in pts), y + min(p[1] for p in pts), x + max(p[0] for p in pts), y + max(p[1] for p in pts))


def sbox(cy, x, y, a, side):  # KiCad flips back parts top-bottom (mirror y) before rotating
    return box((cy[0], -cy[3], cy[2], -cy[1]) if side == 'B' else cy, x, y, a)


def overlap(a, b, g=GAP):
    return not (a[2] + g <= b[0] or b[2] + g <= a[0] or a[3] + g <= b[1] or b[3] + g <= a[1])


def inside(b):
    e = 1e-6
    return b[0] >= MARGIN - e and b[1] >= MARGIN - e and b[2] <= W - MARGIN + e and b[3] <= H - MARGIN + e


def _unused(b):
    e = 1e-6
    return b[0] >= MARGIN - e and b[1] >= MARGIN - e and b[2] <= W - MARGIN + e and b[3] <= H - MARGIN + e


def low(fp):
    """parts that fit under the module (<= ~1.2 mm): 0402-0805 passives, small leaded / QFN ICs"""
    n = fp.split(':')[1]
    if re.match(r'(R|C)_(0402|0603|0805)', n) or n.startswith(('Fuse_0805', 'D_SOD-123')):
        return True
    return fp.split(':')[0] in ('Package_TO_SOT_SMD', 'Package_SO', 'Package_DFN_QFN', 'Package_SON') and 'TDSON' not in n


def drill_boxes(ref, x, y, a, side):
    out = []
    for px, py, d in DRILLS.get(NETLIST[ref][0], []):
        q = rot((px, -py if side == 'B' else py), a); r = d / 2 + 0.2
        out.append((x + q[0] - r, y + q[1] - r, x + q[0] + r, y + q[1] + r))
    return out


def mid(fp):
    """parts that fit under an M.2 card on a 4.2H socket (<= ~2.6 mm)"""
    n = fp.split(':')[1]
    return low(fp) or bool(re.match(r'(R|C|L)_(1206|1210)', n)) or n.startswith(('TDSON', 'D_SMB', 'D_PowerDI', 'Fuse_1812', 'R_Shunt'))


def under_module(fp):
    """tall SO-DIMM socket (+4 mm, Cam 2026-12-17): parts <= ~5 mm fit under the module"""
    n = fp.split(':')[1]
    return mid(fp) or n.startswith(('L_Coilcraft_XAL6030', 'L_Coilcraft_XAL7070', 'JST_GH', 'JST_PH', 'BatteryHolder_Keystone_3000'))


def edge_place(cy, pads, edge, along):
    pc = (sum(p[0] for p in pads.values()) / len(pads), sum(p[1] for p in pads.values()) / len(pads))
    cc = ((cy[0] + cy[2]) / 2, (cy[1] + cy[3]) / 2)
    out = {'L': (-1, 0), 'R': (1, 0), 'T': (0, -1), 'B': (0, 1)}[edge]
    # the connector's mouth is on the side away from its pads' centroid... except where the courtyard says otherwise
    a = max((0, 90, 180, 270), key=lambda a: sum(d * o for d, o in zip(rot((pc[0] - cc[0], pc[1] - cc[1]), a), out)) * -1)
    b = box(cy, 0, 0, a)
    if edge == 'L': x, y = MARGIN - b[0], along - (b[1] + b[3]) / 2
    elif edge == 'R': x, y = W - MARGIN - b[2], along - (b[1] + b[3]) / 2
    elif edge == 'T': x, y = along - (b[0] + b[2]) / 2, MARGIN - b[1]
    else: x, y = along - (b[0] + b[2]) / 2, H - MARGIN - b[3]
    return round(x, 2), round(y, 2), a


def anchors():
    """skul v2 floorplan (2026-12-17). Front: module only (+ low parts under it, fan on top edge).
    Back: everything else. Bottom edge (neck): RJ45 u 36, HFM pair u 70-82. Right edge (face): HDMI v 5-20.
    Left edge (back of head): USB-C v 40-54. Top edge: fan, ALS at u >= 78."""
    return {
        'U1': (42.5, 18.425, 270, 'F'),          # socket at the top edge, module hangs down: bottom edge free for THT
        'H1': (3.5, 3.5, 0, 'F'), 'H2': (81.5, 3.5, 0, 'F'), 'H3': (3.5, 52.5, 0, 'F'), 'H4': (81.5, 52.5, 0, 'F'),
        'H5': (10.7, 52.0, 0, 'F'), 'H6': (74.3, 51.7, 0, 'F'),   # module M2.5 holes, DS-11105 fig 5-1 (1.00,37.66)/(64.60,38.05)
        # rotated 180 about the module centre x 32.8 -> board 42.5; finger edge assumed at board y 8.0 [verify vs the socket drawing]
        'J800': (40.6, 52.5, 180, 'B'),
        'U851': (56.0, 47.0, 0, 'B'),             # T1 PHY by the neck GH-10, 1.5 mm fan-out halo
        'U850': (66.0, 46.0, 0, 'B'),             # LAN7801 beside the T1 PHY: short RGMII
        # cable JSTs at the edge slots the SO-DIMM latch arms leave free (y > 41), mouths out
        'J21': (5.23, 42.0, 270, 'F'),            # speakers L+R, GH-4, mouth out the left edge
        'J20': (79.77, 41.0, 270, 'B'),             # mic array, GH-4, back right below the HDMI            # HDMI, right edge, between the Wi-Fi socket and module standoff H6
        'J11': (4.68, 36.0, 90, 'B'),             # USB-C dev, left edge; shell pins clear the front speaker GH at y 45
        'J12': (19.0, 44.8, 90, 'B'),            # smart pack XT30PW(2+2), mating face (-x local) out the bottom edge
        'J31': (20.5, 9.5, 180, 'B'),             # NVMe: socket at the top edge, card down (standoff clear of the SO-DIMM pin rows)
        'J701': (60.7, 9.5, 180, 'B'),            # Wi-Fi: socket at the top edge, card down toward the HFMs
    }


def netlist():
    with tempfile.NamedTemporaryFile(suffix='.xml') as f:
        subprocess.run(['/Applications/KiCad/KiCad.app/Contents/MacOS/kicad-cli', 'sch', 'export', 'netlist', '--format', 'kicadxml',
                        '-o', f.name, os.path.join(HAT, 'nogn.kicad_sch')], check=True, capture_output=True)
        root = ET.parse(f.name).getroot()
    parts = {}
    for c in root.iter('comp'):
        ref, fp = c.get('ref'), c.findtext('footprint') or ''
        if fp and not ref.startswith('PF'):
            parts[ref] = [fp, c.findtext('value') or '', {}]
    for net in root.iter('net'):
        for n in net.iter('node'):
            if n.get('ref') in parts:
                parts[n.get('ref')][2][n.get('pin')] = net.get('name').lstrip('/')
    return parts


def main():
    parts = netlist(); NETLIST.update(parts)
    missing = [r for r, p in parts.items() if not os.path.exists(fp_path(p[0]))]
    for r in missing:
        print('no footprint file, skipped:', r, parts[r][0]); del parts[r]
    fps = {r: courtyard_pads(p[0]) for r, p in parts.items()}
    for r, h in HALO.items():   # fan-out room: grow the keep-out around dense QFNs so the router gets channels
        if r in fps:
            cy, rest = fps[r][0], fps[r][1:]
            fps[r] = ((cy[0] - h, cy[1] - h, cy[2] + h, cy[3] + h),) + tuple(rest)
    THT = {r for r, p in parts.items() if 'thru_hole' in open(fp_path(p[0])).read()}
    placed, boxes = {}, {'F': {'MODULE': None}, 'B': {}}
    del boxes['F']['MODULE']

    def put(ref, x, y, a, side):
        placed[ref] = (x, y, a, side)
        b = sbox(fps[ref][0], x, y, a, side)
        boxes[side][ref] = b
        if ref == 'U1':                      # own side: socket strip + latches; the module is handled by MODULE
            del boxes['F']['U1']
            for k, (lx0, ly0, lx1, ly1) in enumerate([(-13.93, -39.5, 0.5, 39.5), (0.5, -39.5, 22.575, -34.4), (0.5, 34.4, 22.575, 39.5)]):
                boxes['F']['U1#%d' % k] = box((lx0, ly0, lx1, ly1), x, y, a)
            for k, (mx, my) in enumerate([(4.065, -33.8), (4.065, 33.8)]):   # module mounting pads (MP, 3.5 x 4.6) at x 14.2 / 81.8
                boxes['F']['U1#mp%d' % k] = box((mx - 2.3, my - 1.75, mx + 2.3, my + 1.75), x, y, a)
        if ref in ('J31', 'J701'):             # 4.2H socket: under the card only low parts
            del boxes[side][ref]
            boxes[side][ref + '#sock'] = sbox((-13.0, -9.0, 13.0, 6.45), x, y, a, side)
            boxes[side][ref + '#so'] = sbox((-3.0, 27.0, 3.0, 33.0), x, y, a, side)
            LOWZONE[side].append(sbox((-11.0, 6.45, 11.0, 32.0), x, y, a, side))
        if ref in THT or DRILLS.get(parts[ref][0]):   # the other side: only the drilled pads (THT and thermal vias)
            o = 'B' if side == 'F' else 'F'
            for k, (px, py, d) in enumerate(DRILLS[parts[ref][0]]):
                q = rot((px, -py if side == 'B' else py), a); r = d / 2 + 0.2
                boxes[o]['%s#d%d' % (ref, k)] = (x + q[0] - r, y + q[1] - r, x + q[0] + r, y + q[1] + r)
        return b

    A = anchors()
    if os.environ.get('REDO'):              # keep the loon's placement, re-pack only these refs
        redo = set(os.environ['REDO'].split())
        for m in re.finditer(r'\[(EcadPlace|EcadPlaceBack) "([^"]+)" ([-\d.]+) ([-\d.]+) ([-\d.]+)\]', open(os.path.join(HAT, 'nogn.loon')).read()):
            r = m.group(2)
            if r not in redo:
                A[r] = (float(m.group(3)), float(m.group(4)), (-float(m.group(5))) % 360, 'B' if m.group(1) == 'EcadPlaceBack' else 'F')
        for r in redo:
            A.pop(r, None)
    for ref, sp in A.items():
        if ref not in parts:
            continue
        if isinstance(sp[0], str):
            x, y, a = edge_place(*fps[ref], sp[0], sp[1]); side = sp[2]
        else:
            x, y, a, side = sp
        b = put(ref, x, y, a, side)
        if not inside(b):
            print('anchor outside:', ref, [round(v, 1) for v in b])
    for s in 'FB':
        ks = list(boxes[s])
        for i, a in enumerate(ks):
            for b in ks[i + 1:]:
                if a.split('#')[0] != b.split('#')[0] and overlap(boxes[s][a], boxes[s][b], 0):
                    print('anchor overlap %s: %s %s' % (s, a, b))

    def pin_world(ref, pin):
        x, y, a, side = placed[ref]
        p = fps[ref][1].get(pin, (0, 0))
        if side == 'B':
            p = (p[0], -p[1])
        q = rot(p, a)
        return (x + q[0], y + q[1])

    def cost(ref, x, y, a, side):
        c = 0.0
        sig = set(n for n in parts[ref][2].values() if n not in RAILS and not n.startswith('unconnected'))
        for pin, net in parts[ref][2].items():
            if net in RAILS or net.startswith('unconnected'):
                continue
            p = fps[ref][1].get(pin, (0, 0))
            if side == 'B':
                p = (p[0], -p[1])
            q = rot(p, a); here = (x + q[0], y + q[1])
            others = [pin_world(o, p2) for o in placed for p2, n2 in parts[o][2].items() if n2 == net]
            if others:
                c += min(math.dist(here, o) for o in others)
        # stay on the side of the parts you share signal nets with (a via per connection otherwise)
        sides = [placed[o][3] for o in placed for n in parts[o][2].values() if n in sig]
        if sides:
            c += 6.0 * sum(1 for t in sides if t != side) / len(sides)
        return c + (1.0 if side == 'B' else 0.0)

    # owner IC per passive (root fix, as nerv v0.3 14f2897): every passive belongs to one active part and is
    # placed at that part's pins. Owner = the IC/FET sharing the most non-rail nets (ICs win ties); rail-only
    # parts (decoupling) go to the nearest IC declared before them in nogn.loon, at its pins on that rail.
    order = re.findall(r'\[(?:part|c|cfp|r|rfp) "([^"]+)"', open(os.path.join(HAT, 'nogn.loon')).read())
    PASSIVE = re.compile(r'^(C|R|L|FB|TH)\d')
    act = lambda r: r in parts and re.match(r'^(U|Q)\d', r)
    owner, tie = {}, {}
    for i, r in enumerate(order):
        if r not in parts or not PASSIVE.match(r):
            continue
        sig = set(n for n in parts[r][2].values() if n not in RAILS and not n.startswith('unconnected'))
        best = max(((len(sig & set(parts[o][2].values())) + (0.5 if o[0] == 'U' else 0), o) for o in parts if act(o)), default=(0, None))
        if best[0] >= 1:
            owner[r] = best[1]; tie[r] = sig & set(parts[best[1]][2].values())
            continue
        rails = set(parts[r][2].values()) - {'GND'}
        for o in reversed(order[:i]):
            if act(o) and o[0] == 'U' and rails & set(parts[o][2].values()):
                owner[r] = o; tie[r] = rails & set(parts[o][2].values()); break

    def owner_dist(r):  # pad-to-pad: nearest pin of r to the owner's pins on the tying nets
        o = owner.get(r)
        if o not in placed or r not in placed:
            return None
        mine = [pin_world(r, p) for p, n in parts[r][2].items() if n in tie[r]]
        # power-stage parts (input/output bulk, sense shunts) belong at the FETs on the same net, so any placed FET counts
        theirs = [pin_world(q, p) for q in [o] + [q for q in placed if q[0] == 'Q' and q != o] for p, n in parts[q][2].items() if n in tie[r]]
        return min((math.dist(a, b) for a in mine for b in theirs), default=None)

    if '--far' in sys.argv:              # report only: owner distances of the current placement
        rows = sorted(((owner_dist(r) or 0, r, o) for r, o in owner.items() if o != 'U1'), reverse=True)
        print('owned %d, over 3 mm %d, over 6 mm %d' % (len(rows), sum(d > 3 for d, *_ in rows), sum(d > 6 for d, *_ in rows)))
        for d, r, o in rows:
            if d > 3:
                print('%5.1f %s>%s %s %s' % (d, r, o, parts[r][1], ','.join(sorted(tie[r]))))
        return

    def deg(r):
        return sum(1 for n in parts[r][2].values() if n not in RAILS)

    def area(r):
        cy = fps[r][0]; return (cy[2] - cy[0]) * (cy[3] - cy[1])
    # actives first (big first), then each owner's passives, smallest first (FB/COMP/BST/decoupling 0402s at the pins, bulk after)
    todo = sorted((r for r in parts if r not in placed),
                  key=lambda r: (r not in FIRST, r in owner, order.index(owner[r]) if r in owner and owner[r] in order else 0,
                                 not re.match(r'^\d+m\b', parts[r][1]),   # sense shunts first: they sit in the power path
                                 area(r) if r in owner else -area(r), -deg(r)))   # small loop parts take the pin-side spots first
    failed = []
    for ref in todo:
        nets = set(n for n in parts[ref][2].values() if n not in RAILS)
        own = owner.get(ref) if owner.get(ref) in placed else None
        tgt = [pin_world(own, p) for p, n in parts[own][2].items() if n in tie[ref]] if own else []
        mates = [o for o in placed if set(parts[o][2].values()) & nets] or \
                [o for o in placed if set(parts[o][2].values()) & set(parts[ref][2].values()) and o != 'U1'] or ['U1']
        cx = sum(pin_world(o, p)[0] for o in mates for p, n in parts[o][2].items() if n in nets or not nets) / max(1, sum(1 for o in mates for p, n in parts[o][2].items() if n in nets or not nets))
        cy0 = sum(pin_world(o, p)[1] for o in mates for p, n in parts[o][2].items() if n in nets or not nets) / max(1, sum(1 for o in mates for p, n in parts[o][2].items() if n in nets or not nets))
        if tgt:
            cx, cy0 = sum(t[0] for t in tgt) / len(tgt), sum(t[1] for t in tgt) / len(tgt)
        sides = ('F',) if (ref in BACK_NO or ref in THT) else ('B',) if ref in FRONT_NO else ('F', 'B')
        is_low = low(parts[ref][0])
        best = None
        step = 0.5
        for ring in range(0, 240):
            r = ring * step
            n = max(1, int(2 * math.pi * r / step))
            for k in range(n):
                t = 2 * math.pi * k / n
                x, y = round(cx + r * math.cos(t), 2), round(cy0 + r * math.sin(t), 2)
                for a in (0, 90):
                    for side in sides:
                        b = sbox(fps[ref][0], x, y, a, side)
                        if not inside(b):
                            continue
                        if side == 'F' and not under_module(parts[ref][0]) and overlap(b, MODULE, 0):
                            continue
                        if not mid(parts[ref][0]) and any(overlap(b, z, 0) for z in LOWZONE[side]):
                            continue
                        if any(overlap(b, bb) for bb in boxes[side].values()):
                            continue
                        o = 'B' if side == 'F' else 'F'
                        if any(overlap(db, bb, 0) for db in drill_boxes(ref, x, y, a, side) for bb in boxes[o].values()):
                            continue
                        c = cost(ref, x, y, a, side) + 0.3 * r
                        if tgt:   # owner pull: nearest own pin on a tying net to the owner's pins, hard
                            placed[ref] = (x, y, a, side)
                            c += 4.0 * owner_dist(ref) + (2.0 if side != placed[own][3] else 0)
                            del placed[ref]
                        if best is None or c < best[0]:
                            best = (c, x, y, a, side)
            if best is not None and r > 4 + min(best[0], 40) * 0.3:
                break
        if best is None:
            failed.append(ref)
            continue
        put(ref, *best[1:])
    far = sorted(((owner_dist(r) or 0, r, o) for r, o in owner.items() if o != 'U1'), reverse=True)
    print('farthest from owner (pad-pad, >3 mm):', ' '.join('%s>%s %.1f' % (r, o, d) for d, r, o in far if d > 3))
    nb = sum(1 for v in placed.values() if v[3] == 'B')
    fill = {s: sum((b[2] - b[0]) * (b[3] - b[1]) for b in boxes[s].values()) / (W * H) for s in 'FB'}
    print('%gx%g: placed %d/%d (%d on back), fill top %.0f%% back %.0f%%; unplaced: %s'
          % (W, H, len(placed), len(parts), nb, 100 * fill['F'], 100 * fill['B'], ' '.join(failed) or 'none'))
    json.dump({'placed': placed, 'failed': failed}, open(os.path.join(HERE, 'place.json'), 'w'), indent=0)
    if '--write' in sys.argv:
        lines = [BEGIN, ';; board 85 x 56 mm (../STANDARD.md), 8 layers [stackup TBD]',
                 '[EcadBoard 0.0 0.0 85.0 56.0 0.6 1.6 8.0]',
                 '[EcadRules 0.1 0.1 0.45 0.2 0.3 0.25]',
                 '[EcadPour "GND" "In1.Cu"]', '[EcadPour "GND" "In4.Cu"]']
        for ref in sorted(placed, key=lambda r: (re.sub(r'\d', '', r), int(re.sub(r'\D', '', r) or 0))):
            x, y, a, side = placed[ref]
            lines.append('[%s "%s" %.2f %.2f %.1f]' % ('EcadPlaceBack' if side == 'B' else 'EcadPlace', ref, x, y, float((-a) % 360)))  # vcad's angle is KiCad's negated
        lines.append(END)
        p = os.path.join(HAT, 'nogn.loon'); src = open(p).read()
        block = '\n'.join(lines) + '\n'
        src = src[:src.index(BEGIN)] + block + src[src.index(END) + len(END) + 1:] if BEGIN in src else src.rstrip('\n') + '\n\n' + block
        open(p, 'w').write(src)


if __name__ == '__main__':
    main()
