"""nub: the lymb tool changer (working name). One tool-side interface for every arm, two arm-side adapters.

  arm half  (stays on the arm)  : adapter disc bolted to J7's output + bayonet ring + pogo block + load-switch PCB
  tool half (on every tool)     : interface plate with 3 bayonet lugs, 2 datum bushings, contact-pad PCB

usage: python3 gen_nub.py [--arm rs00|el05] [--tool] [--locked] > nub.loon
  --arm rs00 : lymb and lymb pro (J7 RobStride RS00: output 6x M3 on Ø27)            [rose_fork.py RS00]
  --arm el05 : lymb mini (J7 EduLite 05: output 6x M4 deep 3 on Ø24, Ø17.7 pilot, 3x Ø4 pins) [EL series sheet p2]
  --tool     : add the tool half (a blank tool plate) mated below the arm half
  --locked   : show the ring turned to the locked position (else open)

Z-up, mm. The J7 output face is z = 0; the tool hangs -Z. The published flange is the tool half's
outer face (z = -NUB_H): the arm half is counted in the arm, the tool half in the tool (and so in payload).
Same loon dialect as muni-master-plan/hardware/gripper/gen_gripper.py (loon2vcad + vcad-render).
NOT EVALUATED: loon2vcad was not available where this was written; run it before trusting the geometry."""
import argparse, math
ap = argparse.ArgumentParser()
ap.add_argument('--arm', default='rs00', choices=['rs00', 'el05'])
ap.add_argument('--tool', action='store_true'); ap.add_argument('--locked', action='store_true')
A = ap.parse_args()

# ---------------------------------------------------------------- interface constants (shared by every tool)
D_IF   = 52.0     # interface OD (tool plate and arm adapter)
T_AD   = 6.0      # arm adapter disc thickness (6061, turned)
T_TP   = 5.0      # tool plate thickness (6061)
PCD_DP = 38.0     # datum pins: Ø4 h6 round at 90°, Ø4 diamond at 270° (one locates, one clocks)
D_DP, L_DP = 4.0, 6.0      # pins stand 4 mm proud of the adapter's tool face
LUGS   = 3        # bayonet lugs at 0/120/240, 30° wide; ring turns 45° to lock (open -> locked)
LUG_W  = 30.0     # degrees
TURN   = 45.0     # degrees
RAMP   = 1.5      # axial pull-in over the turn (mm): the last 0.5 mm closes the enable contact
R_RING_I, R_RING_O, H_RING = 26.5, 31.0, 9.0   # ring rides on the adapter OD; Ø62 knurled grip
# pogo block: 7 positions on a 2.54 row at the centre, axis Z. 48V x2, GND x2, CANH, CANL, EN.
POGO = [('48V', 0), ('48V', 1), ('GND', 2), ('GND', 3), ('CANH', 4), ('CANL', 5), ('EN', 6)]
P_PITCH, P_D, P_LONG, P_SHORT = 2.54, 1.5, 1.0, 0.0   # EN pin stands 1.0 mm lower: mates last, breaks first
HARNESS_W = 10.0  # radial notch in the adapter for the J7 coil's exit (cable runs OUTSIDE J7: no through-bore)

ARM = {   # J7 output patterns: (n bolts, pcd, hole, counterbore d, counterbore depth, pilot d, pins)
    'rs00': dict(n=6, pcd=27.0, hole=3.4, cb=6.0, cbd=3.2, pilot=0.0, pins=[]),
    'el05': dict(n=6, pcd=24.0, hole=4.5, cb=7.5, cbd=3.7, pilot=17.7, pins=[(3, 4.0)]),
}[A.arm]

f = lambda v: ('%.3f' % v).rstrip('0').rstrip('.')
def U(items):
    s = items[-1]
    for it in reversed(items[:-1]): s = '[union %s %s]' % (it, s)
    return s
def DIFF(body, cutters):   # NB loon [difference A B] evaluates as B - A (gen_gripper.py convention)
    return '[difference %s %s]' % (U(cutters), body)
def cyl(x, y, z, r, h):    # base centre, extends +h along Z
    return '[translate %s %s %s [cylinder %s %s]]' % (f(x), f(y), f(z), f(r), f(h))
def box(x0, y0, z0, x1, y1, z1):
    return '[translate %s %s %s [cube %s %s %s]]' % (f(min(x0, x1)), f(min(y0, y1)), f(min(z0, z1)), f(abs(x1 - x0)), f(abs(y1 - y0)), f(abs(z1 - z0)))
def polar(r, deg): a = math.radians(deg); return r * math.cos(a), r * math.sin(a)
def sector(r0, r1, z0, h, a0, a1, n=6):   # an annular sector built from short boxes (loon has no revolve here)
    g, step = [], (a1 - a0) / n
    for k in range(n):
        am = a0 + (k + 0.5) * step
        w = 2 * r1 * math.sin(math.radians(step / 2)) + 0.4
        x, y = polar((r0 + r1) / 2, am)
        g.append('[translate %s %s %s [rotate 0 0 %s %s]]' % (f(x), f(y), f(z0), f(am), box(-(r1 - r0) / 2, -w / 2, 0, (r1 - r0) / 2, w / 2, h)))
    return U(g)

parts, inst, joints = [], [], []
def part(name, solid, mat):
    parts.append('[part "%s" %s "%s"]' % (name, solid, mat)); inst.append('[instance "%s" "%s" 0 0 0]' % (name, name))
def fixed(name, parent):
    joints.append('[fixed-joint "%s_mount" "%s" 0 0 0 "%s" 0 0 0]' % (name, parent, name))

# ---------------------------------------------------------------- arm half
z_ad = -T_AD                                  # adapter spans z -6..0 (its top face on the J7 output)
cut = []
for k in range(ARM['n']):                     # bolts from the tool face up into J7, heads counterbored
    x, y = polar(ARM['pcd'] / 2, 360.0 * k / ARM['n'])
    cut += [cyl(x, y, z_ad - 1, ARM['hole'] / 2, T_AD + 2), cyl(x, y, z_ad - 1, ARM['cb'] / 2, ARM['cbd'] + 1)]
if ARM['pilot']:                              # EL05: Ø17.7 spigot locates in a 3 mm recess
    cut.append(cyl(0, 0, -3.0, ARM['pilot'] / 2 + 0.02, 3.1))
for n_, d_ in ARM['pins']:                    # EL05: 3x Ø4 pins carry torque (pin PCD read off the drawing: TBC)
    for k in range(n_):
        x, y = polar(8.5, 60.0 + 120.0 * k)
        cut.append(cyl(x, y, -3.0, d_ / 2 + 0.01, 3.1))
cut.append(box(-4.5, -9.0, z_ad - 1, 4.5, 9.0, 0.5))          # pogo pocket (9 x 18 through)
x0 = D_IF / 2 - 8.0                                            # harness notch: radial, at 180°
cut.append(box(-D_IF / 2 - 1, -HARNESS_W / 2, z_ad + 1.5, -x0, HARNESS_W / 2, 1))
for ang in (90.0, 270.0):                                      # datum-pin press holes
    x, y = polar(PCD_DP / 2, ang); cut.append(cyl(x, y, z_ad - 1, D_DP / 2 - 0.01, 5))
part('nub_adapter', DIFF(cyl(0, 0, z_ad, D_IF / 2, T_AD), cut), 'alu')

for ang, nm in ((90.0, 'pin_round'), (270.0, 'pin_diamond')):
    x, y = polar(PCD_DP / 2, ang)
    part(nm, cyl(x, y, z_ad - 4, D_DP / 2, L_DP), 'steel'); fixed(nm, 'nub_adapter')

rot = TURN if A.locked else 0.0
ring_lugs = [sector(R_RING_I - 4.0, R_RING_I, z_ad - 3.0, 2.5, a + rot, a + rot + LUG_W) for a in (0, 120, 240)]
ring = DIFF(U([cyl(0, 0, z_ad - 3.0, R_RING_O, H_RING)] + ring_lugs),
            [cyl(0, 0, z_ad - 4, R_RING_I, H_RING + 2)] +                       # bore: rides on the adapter
            [box(-R_RING_O - 1, -HARNESS_W / 2 - 1, z_ad + 1.5, -R_RING_I + 1, HARNESS_W / 2 + 1, z_ad + 7)])  # harness window
part('nub_ring', ring, 'alu'); fixed('nub_ring', 'nub_adapter')
# wave spring between ring and adapter shoulder preloads the ramps (Smalley-class, Ø52)
part('wave_spring', DIFF(cyl(0, 0, -1.2, R_RING_O - 0.5, 1.0), [cyl(0, 0, -2, R_RING_I + 0.3, 3)]), 'steel')
fixed('wave_spring', 'nub_adapter')

pogo = [box(-3.5, -8.5, z_ad + 0.5, 3.5, 8.5, z_ad + 5.0)]                     # insulator body in the pocket
for nm, k in POGO:
    y = (k - 3) * P_PITCH
    tip = z_ad - (P_SHORT if nm == 'EN' else P_LONG)                          # plunger tips below the face
    pogo.append(cyl(0, y, tip, P_D / 2, z_ad + 0.5 - tip))
part('pogo_block', U(pogo), 'pcb'); fixed('pogo_block', 'nub_adapter')
part('switch_pcb', box(-12, -10, -1.8, 12, 10, -0.2), 'pcb')   # sits in a 1.8 mm recess TBD; see NUB.md
fixed('switch_pcb', 'nub_adapter')

ground = 'nub_adapter'

# ---------------------------------------------------------------- tool half
if A.tool:
    zt = z_ad if A.locked else z_ad - RAMP                            # locked: seated face to face
    tp_cut = [cyl(*polar(PCD_DP / 2, 90.0), zt - T_TP - 1, D_DP / 2 + 0.01, T_TP + 2),    # round bushing bore
              box(-2.0, -PCD_DP / 2 - 3.0, zt - T_TP - 1, 2.0, -PCD_DP / 2 + 3.0, zt + 1),  # diamond: slot along r
              box(-4.0, -9.5, zt - 1.6, 4.0, 9.5, zt + 0.1)]                              # pad PCB pocket
    lugs = [sector(R_RING_I - 3.5, R_RING_I - 0.3, zt - 2.5, 2.0, a + LUG_W, a + 2 * LUG_W) for a in (0, 120, 240)]
    part('nub_tool_plate', U([DIFF(cyl(0, 0, zt - T_TP, D_IF / 2 - 4.5, T_TP), tp_cut)] + lugs), 'alu')
    joints.append('[prismatic-joint "nub_mate" 0 0 1 0 %s "nub_adapter" 0 0 0 "nub_tool_plate" 0 0 0]' % f(RAMP))
    part('pad_pcb', box(-3.8, -9.3, zt - 1.6, 3.8, 9.3, zt), 'pcb'); fixed('pad_pcb', 'nub_tool_plate')

MATS = ['[material "alu" 0.80 0.81 0.83 0.9 0.35]', '[material "steel" 0.30 0.30 0.34 0.9 0.35]',
        '[material "pcb" 0.10 0.35 0.20 0.1 0.6]']
print(';; nub.loon - GENERATED by gen_nub.py --arm %s%s%s. interface Ø%g, adapter %g, tool plate %g'
      % (A.arm, ' --tool' if A.tool else '', ' --locked' if A.locked else '', D_IF, T_AD, T_TP))
print('\n'.join(MATS))
print('[assembly #[%s] #[%s] #[%s] "%s"]' % ('\n '.join(parts), '\n '.join(inst), '\n '.join(joints), ground))
