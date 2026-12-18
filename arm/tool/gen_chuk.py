"""chuk: the lymb tool changer (working name). One tool-side interface for every arm, two arm-side adapters.

  arm half  (stays on the arm)  : adapter bolted to J7's output + bayonet ring + wave spring + pogo/eFuse block
  tool half (on every tool)     : tool plate with 3 bayonet lugs, 2 datum bores, contact-pad strip

usage: python3 gen_chuk.py [--arm rs00|el05] [--tool] [--locked] > chuk.loon
  --arm rs00 : lymb and lymb pro (J7 RobStride RS00: output 6x M3 on Ø27)                    [rose_fork.py RS00]
  --arm el05 : lymb mini (J7 EduLite 05: output 6x M4 deep 3 on Ø24, Ø17.7 pilot, 3x Ø4 pins) [EL sheet p2]
  --tool     : add the tool half (a blank tool plate)
  --gryp     : tool plate with gryp D features: 4x M3 csk r17.5 @ ±20/±140, button pockets r19.25 @ 0/90/270, cable hole @180
  --knub D   : the tool is the knub ball (Ø D): one PA12 print, plate + lugs + hollow ball, no pad strip
  --locked   : ring turned 45° to locked, tool seated; else ring open and tool 3 mm below

Z-up, mm. The J7 output face is z = 0; tools hang -Z. Interface plane z = -T_AD. The published flange is
the tool plate's bottom face: the arm half counts in the arm, the tool half in the tool (and so in payload).

Radial layout (every feature has its own annulus):
  r 0-9      EL05 pilot recess (mini only)
  r 10.5-17  output bolts + counterbores (RS00 r 13.5, EL05 r 12) and the EL05 Ø4 pins (r 12, TBC)
  r 18-24    contact block, tangential row centred on 180°, and the 2 datum pins (r 21, at 60° / 300°)
  r 24-26    adapter wall; harness enters radially at 180° through a notch
  r 26-32    bayonet: ring rides on the adapter OD, tool lugs r 26-28.8, ring lugs r 26.4-29.3 below them; M3 ball plunger in the skirt at each lug centre
Same loon dialect as muni-master-plan/hardware/gripper/gen_gripper.py (loon2vcad + vcad-render)."""
import argparse, math
ap = argparse.ArgumentParser()
ap.add_argument('--arm', default='rs00', choices=['rs00', 'el05'])
ap.add_argument('--tool', action='store_true'); ap.add_argument('--gryp', action='store_true', help='gryp D tool-plate features (fab4/gryp/BOM.md)'); ap.add_argument('--knub', type=float, default=0, help='ball tool of this Ø instead of a blank plate'); ap.add_argument('--locked', action='store_true')
ap.add_argument('--only', default='', help='comma list of part names to emit (renders)')
A = ap.parse_args()

R_IF   = 26.0     # adapter and tool-plate body radius (Ø52)
T_AD   = 7.5      # adapter body (z -7.5..0); 7.5 since bayonet v2 (room for spring + shim + ring bearing)
R_SH, T_SH = 31.0, 1.5   # adapter shoulder at the top (z -1.5..0): the ring's spring reacts here
T_TP   = 5.0      # tool plate (z -11..-6 when seated)
R_DP, D_DP = 21.0, 4.0   # datum pins: round at 60°, diamond at 300°; stand 4 mm proud of the interface
A_DP   = (60.0, 300.0)
LUG_W, TURN = 30.0, 45.0
TOOL_LUG_A = (45.0, 165.0, 285.0)    # tool lugs span a..a+30
RING_LUG_A = (0.0, 120.0, 240.0)     # ring lugs span a..a+30 open, +45 locked (then under the tool lugs)
R_RI, R_RS, R_RO = 26.2, 29.2, 32.0  # ring bore on the adapter / skirt bore / OD (Ø64 grip)
# contacts: 9 positions at 2.54, tangential at r 21 around 180°. Long pins 1.0 proud, EN 0.5 (mates last).
PINS = ['48V', '48V', 'GND', 'GND', 'CANH', 'CANL', 'MOT_A', 'MOT_B', 'EN']   # MOT_A/B: nerv J16 brushed, optional
PITCH, P_D = 2.54, 1.5
HARNESS_W = 9.0

ARM = {'rs00': dict(n=6, pcd=27.0, hole=3.4, cb=6.0, cbd=3.2, pilot=0.0, pin_r=0.0),
       'el05': dict(n=6, pcd=24.0, hole=4.5, cb=7.5, cbd=3.7, pilot=17.7, pin_r=12.0)}[A.arm]

f = lambda v: ('%.3f' % v).rstrip('0').rstrip('.')
def U(items):
    s = items[-1]
    for it in reversed(items[:-1]): s = '[union %s %s]' % (it, s)
    return s
def DIFF(body, cutters):   # NB loon [difference A B] evaluates as B - A (gen_gripper.py convention)
    return '[difference %s %s]' % (U(cutters), body)
def cyl(x, y, z, r, h): return '[translate %s %s %s [cylinder %s %s]]' % (f(x), f(y), f(z), f(r), f(h))
def box(x0, y0, z0, x1, y1, z1):
    return '[translate %s %s %s [cube %s %s %s]]' % (f(min(x0, x1)), f(min(y0, y1)), f(min(z0, z1)), f(abs(x1 - x0)), f(abs(y1 - y0)), f(abs(z1 - z0)))
def polar(r, deg): a = math.radians(deg); return r * math.cos(a), r * math.sin(a)
def ring_(r0, r1, z0, h): return DIFF(cyl(0, 0, z0, r1, h), [cyl(0, 0, z0 - 1, r0, h + 2)])
def sector(r0, r1, z0, h, a0, a1, n=6):   # annular sector from short tangential boxes
    g, step = [], (a1 - a0) / n
    for k in range(n):
        am = a0 + (k + 0.5) * step
        w = 2 * r1 * math.sin(math.radians(step / 2)) + 0.3
        x, y = polar((r0 + r1) / 2, am)
        g.append('[translate %s %s %s [rotate 0 0 %s %s]]' % (f(x), f(y), f(z0), f(am), box(-(r1 - r0) / 2, -w / 2, 0, (r1 - r0) / 2, w / 2, h)))
    return U(g)
def tang_box(r0, r1, half_len, z0, z1, ang):   # box spanning r0..r1 radially, +-half_len tangentially, at angle
    x, y = polar((r0 + r1) / 2, ang)
    return '[translate %s %s 0 [rotate 0 0 %s %s]]' % (f(x), f(y), f(ang), box(-(r1 - r0) / 2, -half_len, z0, (r1 - r0) / 2, half_len, z1))

parts, inst, joints = [], [], []
def part(name, solid, mat):
    parts.append('[part "%s" %s "%s"]' % (name, solid, mat)); inst.append('[instance "%s" "%s" 0 0 0]' % (name, name))
def fixed(name, parent): joints.append('[fixed-joint "%s_mount" "%s" 0 0 0 "%s" 0 0 0]' % (name, parent, name))

ZI = -T_AD                                 # interface plane
BLK_HALF = len(PINS) * PITCH / 2 + 1.0     # contact block half length (12.4)

# ---------------------------------------------------------------- arm half
cut = []
for k in range(ARM['n']):                  # bolts from the tool face up into J7, heads counterbored
    x, y = polar(ARM['pcd'] / 2, 360.0 * k / ARM['n'])
    cut += [cyl(x, y, ZI - 1, ARM['hole'] / 2, T_AD + 2), cyl(x, y, ZI - 1, ARM['cb'] / 2, ARM['cbd'] + 1)]
if ARM['pilot']:
    cut.append(cyl(0, 0, -3.0, ARM['pilot'] / 2 + 0.02, 3.1))
if ARM['pin_r']:                           # Ø4 torque pins, between the bolts; PCD NOT on the drawing: measure
    for k in range(3):
        x, y = polar(ARM['pin_r'], 30.0 + 120.0 * k); cut.append(cyl(x, y, -3.0, 2.01, 3.1))
cut.append(tang_box(18.0, 24.0, BLK_HALF, ZI - 1, -0.8, 180.0))          # contact block pocket (0.8 mm top skin)
cut.append(tang_box(23.0, R_SH + 1, HARNESS_W / 2, -5.0, 1.0, 180.0))     # harness notch through wall + shoulder
for a in A_DP:
    x, y = polar(R_DP, a); cut.append(cyl(x, y, ZI - 1, D_DP / 2 - 0.01, 5.0))   # press fit
adapter = U([cyl(0, 0, ZI, R_IF, T_AD), cyl(0, 0, -T_SH, R_SH, T_SH)])
cut.append(ring_(R_IF - 0.6, R_IF + 1, ZI + 1.0, 0.8))   # retaining-ring groove z -6.5..-5.7
part('chuk_adapter', DIFF(adapter, cut), 'alu')

for a, nm in zip(A_DP, ('pin_round', 'pin_diamond')):
    x, y = polar(R_DP, a); part(nm, cyl(x, y, ZI - 4.0, D_DP / 2, 8.0), 'steel'); fixed(nm, 'chuk_adapter')

# ---- bayonet (v2, 2026-12-18). The ring is held DOWN-side by a spiral retaining ring in an adapter OD groove and
# pushed UP by the wave spring sitting on it, so the ring lugs pull the tool lugs up against the adapter face.
# (v1 had the spring between the shoulder and the ring top: that pushes the ring away from the arm and cannot clamp.)
# Lock = turn the ring +45 deg: a 10 deg lead-in ramp on each ring lug (1.5 mm rise) slides under the tool lug, the
# lug top dwells flat (no wedge, so vibration cannot back it out), a 0.4 mm ridge on the tool lug drops into a groove
# on the ring lug (the detent), and a stop tab on each ring lug's trailing end hits the tool lug's start at 45 deg.
PRELOAD = 0.3                              # spring compression added by a seated tool (mm)
# wave spring (sized 2026-12-18, handbook formula, est): 17-7 PH flat wire 0.5 x 2.8, 2 turns crest-to-crest, 8 waves/turn,
# ID 52.4 / OD 58.0, free height ~2.9, seated 1.6 -> ~300 N (rate ~235 N/mm), stress ~870 MPa at 300 N. Shim washer under it
# (0.3) gives it a full-width seat on the narrow retaining ring.
Z_GR0, Z_GR1 = ZI + 1.0, ZI + 1.8           # retaining-ring groove in the adapter OD (z -6.5..-5.7): 1.0 mm land under it
R_GR = R_IF - 0.6                           # groove root r 25.4; ring r 25.4..27.6
Z_SHM = (Z_GR1, Z_GR1 + 0.3)                # shim washer on the retaining ring
Z_SPR = (Z_SHM[1], Z_SHM[1] + 1.6)          # wave spring, seated height 1.6
rot = TURN if A.locked else 0.0
dz = 0.0 if A.locked else PRELOAD          # unseated: spring extends 0.3
z_r1 = -T_SH - 0.3 + dz                    # ring top: free = touching the shoulder (-1.5), seated 0.3 below
z_rb = Z_SPR[1] + dz                       # underside of the ring's upper section (on the spring)
z_r0 = ZI - T_TP - 1.5 + dz                # ring bottom (-12.5 seated)
z_lt = ZI - 3.0 + dz                       # ring lug top = tool lug underside when seated (-9.0)
part('retaining_ring', ring_(R_GR + 0.05, R_IF + 1.6, Z_GR0 + 0.05, Z_GR1 - Z_GR0 - 0.1), 'steel'); fixed('retaining_ring', 'chuk_adapter')
part('shim_washer', ring_(R_IF + 0.1, 29.0, Z_SHM[0], Z_SHM[1] - Z_SHM[0]), 'steel'); fixed('shim_washer', 'chuk_adapter')
part('wave_spring', ring_(R_IF + 0.2, 29.0, Z_SPR[0], Z_SPR[1] - Z_SPR[0]), 'steel'); fixed('wave_spring', 'chuk_adapter')
rl = []
for a in RING_LUG_A:
    b = a + rot
    rl.append(sector(R_RI + 0.2, R_RS + 0.1, z_r0, z_lt - z_r0, b, b + 20.0, n=5))            # flat dwell
    for k, (d0, rise) in enumerate(((0, 0.1), (2, 0.2), (4, 0.3), (6, 0.9), (8, 1.5))):        # lead-in: gentle 6 deg
        rl.append(sector(R_RI + 0.2, R_RS + 0.1, z_r0, z_lt - rise - z_r0, b + 20.0 + d0, b + 22.0 + d0, n=1))   # then fast 4 deg
    rl.append(sector(R_RI + 0.2, R_RS + 0.1, z_r0, ZI - 0.5 - z_r0, b - 3.0, b, n=1))      # stop tab, up to z -6.5
ring_body = U([ring_(R_RI, R_RO, z_rb, z_r1 - z_rb),                 # upper: bore rides on the adapter OD
               ring_(R_RS, R_RO, z_r0, z_rb - z_r0)] + rl)           # skirt: clears the tool lugs
def rad_cyl(r0, length, z, rad, ang):     # cylinder along the radius from r0 outward, at angle
    return '[rotate 0 0 %s [translate %s 0 %s [rotate 0 90 0 [cylinder %s %s]]]]' % (f(ang), f(r0), f(z), f(rad), f(length))
Z_PL = ZI - 1.5                            # plunger axis = tool lug mid-height when seated
det = [rad_cyl(R_RS - 0.5, R_RO - R_RS + 1.5, Z_PL + dz, 1.25, a + rot + 15.0) for a in RING_LUG_A]   # M3 tapped holes (drawn Ø2.5)
win = sector(R_RI - 1, R_RO + 1, z_rb + 0.5, z_r1 - z_rb, 125.0 + rot, 195.0 + rot, n=10)   # harness window
part('chuk_ring', DIFF(ring_body, [win] + det), 'alu'); fixed('chuk_ring', 'chuk_adapter')
for i, a in enumerate(RING_LUG_A):         # M3 ball plungers (light, ~5-10 N), ball 0.3 proud of the skirt bore
    part('plunger_%d' % i, rad_cyl(R_RS - 0.3, R_RO - R_RS - 0.5, Z_PL + dz, 1.0, a + rot + 15.0), 'steel'); fixed('plunger_%d' % i, 'chuk_ring')

blk = [tang_box(18.3, 23.7, BLK_HALF - 0.3, ZI + 0.2, -1.0, 180.0)]    # pogo body + eFuse strip PCB behind it
for i, nm in enumerate(PINS):
    t = (i - (len(PINS) - 1) / 2) * PITCH
    cx, cy = polar(R_DP, 180.0); tx, ty = polar(t, 90.0 + 180.0)
    proud = 0.5 if nm == 'EN' else 1.0
    blk.append(cyl(cx + tx, cy + ty, ZI - proud, P_D / 2, proud + 0.4))
part('contact_block', U(blk), 'pcb'); fixed('contact_block', 'chuk_adapter')
ground = 'chuk_adapter'

# ---------------------------------------------------------------- tool half
if A.tool:
    zt = ZI if A.locked else ZI - 3.0       # tool plate top face
    tcut = [cyl(*polar(R_DP, A_DP[0]), zt - T_TP - 1, D_DP / 2 + 0.01, T_TP + 2),          # round bore
            tang_box(R_DP - 2.0, R_DP + 2.0, D_DP / 2 + 0.01, zt - T_TP - 1, zt + 1, A_DP[1]),  # diamond: radial slot
            tang_box(18.0, 24.0, BLK_HALF, zt - 1.6, zt + 0.1, 180.0)]                   # pad strip pocket
    if A.gryp:   # gryp D (rose claude/gryp-beauty-618404 fab4/gryp/BOM.md). 180 deg button pocket dropped: 0.4 mm web under the pad pocket
        zb = zt - T_TP
        for a in (20.0, -20.0, 140.0, -140.0):
            x, y = polar(17.5, a)
            tcut += [cyl(x, y, zb - 1, 1.7, T_TP + 2), f'[translate {f(x)} {f(y)} {f(zt - 1.65)} [cone 1.7 3.35 1.66]]']
        for a in (0.0, 90.0, 270.0):
            x, y = polar(19.25, a); tcut.append(cyl(x, y, zb - 1, 3.25, 4.0))
        tcut.append(box(-23.0, 4.0, zb - 1, -20.0, 12.0, zt + 1))
    lugs = [sector(R_IF - 0.5, R_RS - 0.4, zt - 3.0, 3.0, a, a + LUG_W) for a in TOOL_LUG_A]  # (dimples cut below)
    dimples = [rad_cyl(R_RS - 0.9, 1.0, zt - 1.5, 1.0, a + 15.0) for a in TOOL_LUG_A]   # plunger dimples in the lug OD
    lugs = [DIFF(U(lugs), dimples)]
    if A.knub:   # passive ball: no pad strip, so the chuk's EN never closes and 48 V / CAN stay dead
        rb, w = A.knub / 2, 2.0; zc = zt - T_TP - rb + 6.0      # ball top merges into the plate
        shell = DIFF(f'[translate 0 0 {f(zc)} [sphere {f(rb)}]]', [f'[translate 0 0 {f(zc)} [sphere {f(rb - w)}]]',
                     cyl(0, 0, zt - T_TP, rb + 1, rb)])
        part('knub_ball', U([DIFF(cyl(0, 0, zt - T_TP, R_IF, T_TP), tcut[:2]), shell] + lugs), 'pa12')
    else:
        part('chuk_tool_plate', U([DIFF(cyl(0, 0, zt - T_TP, R_IF, T_TP), tcut)] + lugs), 'alu')
    if not A.knub: part('pad_strip', tang_box(18.2, 23.8, BLK_HALF - 0.2, zt - 1.6, zt, 180.0), 'pcb'); fixed('pad_strip', 'chuk_tool_plate')

MATS = ['[material "alu" 0.80 0.81 0.83 0.9 0.35]', '[material "steel" 0.30 0.30 0.34 0.9 0.35]',
        '[material "pcb" 0.10 0.35 0.20 0.1 0.6]', '[material "pa12" 0.18 0.18 0.20 0.0 0.7]']
print(';; chuk.loon - GENERATED by gen_chuk.py --arm %s%s%s' % (A.arm, ' --tool' if A.tool else '', ' --locked' if A.locked else '') + (' --knub %g' % A.knub if A.knub else ''))
print('\n'.join(MATS))
if A.only:
    keep = A.only.split(',')
    sel = [i for i, pz in enumerate(parts) if pz.split('"')[1] in keep]
    parts, inst = [parts[i] for i in sel], [inst[i] for i in sel]
    joints = [j for j in joints if j.split('"')[5] in keep and j.split('"')[3] in keep]
    ground = keep[0]
print('[assembly #[%s] #[%s] #[%s] "%s"]' % ('\n '.join(parts), '\n '.join(inst), '\n '.join(joints), ground))
