"""chuk v3: the lens mount. Proposed 2026-12-18 (gryp-nub session); v2 (gen_chuk.py) stays until Cam picks.

The tool turns, not a ring. The arm half is one black disc with three fixed claws, three leaf springs, one latch pin
and its release button, and the pogo pins. J7 can do the twist itself: hold the tool in a dock, turn J7 +45 deg, done.

  arm half  : adapter Ø60 x 10 (disc z -6..0 + skirt z -10..-6 with 3 inward claws), 3 leaf springs on the claws,
              latch pin (angle datum, spring-loaded, drops into the tool at the end of the turn), radial release button,
              7 pogo pins in the face
  tool half : plate Ø48 x 5 with a Ø16 spigot (radial datum), 3 outward lugs that sit on the springs when turned,
              latch hole, arc-shaped contact pads (contacts sequence themselves as the tool turns)

usage: python3 gen_chuk3.py [--arm rs00|el05] [--tool] [--knub D] [--locked] [--only a,b] > chuk3.loon
  unlocked = tool 2 mm below seated and turned -45 deg (lugs in the gaps between the claws)

Z-up, mm. J7 output face z = 0; tools hang -Z. Reference face (where the tool plate's top seats) z = -6.
Location: spigot in bore = radial; plate top on the face = axial + tilt; latch pin in its hole = angle. 3 constraints,
nothing redundant (v2's two datum pins are gone). Clamp: leaf springs on the claws push the tool lugs up, so the
plate is pulled onto the face. Same loon dialect as gen_chuk.py (loon2vcad + vcad-render)."""
import argparse, math, sys
ap = argparse.ArgumentParser()
ap.add_argument('--arm', default='rs00', choices=['rs00', 'el05'])
ap.add_argument('--tool', action='store_true'); ap.add_argument('--locked', action='store_true')
ap.add_argument('--gryp', action='store_true', help='tool plate for gryp D: pad PCB ring over 4x M3 csk + 3 button-head pockets')
ap.add_argument('--knub', type=float, default=0, help='ball tool of this Ø instead of a blank plate')
ap.add_argument('--angle', type=float, default=None, help='animation: tool turn from locked (deg, 0 = locked, -45 = entry)')
ap.add_argument('--dz', type=float, default=None, help='animation: tool height below seated (mm, >= 0)')
ap.add_argument('--latch', type=float, default=None, help='animation: latch pin lift (mm, 0 = in its hole)')
ap.add_argument('--flip', action='store_true', help='render: turn the scene over (arm half on the floor, tool above)')
ap.add_argument('--marker', type=float, default=0, help='render: tiny fixed point this far below the face, to pin the auto-framing')
ap.add_argument('--fdm', type=float, default=0.0, help='prototype: extra clearance (mm) taken off the tool half (spigot, lug OD, lug top) and added to the latch hole, for FDM prints')
ap.add_argument('--only', default='', help='comma list of part names to emit (renders)')
A = ap.parse_args()

R_AD, ZF = 30.0, -6.0          # adapter OD (Ø60); reference face
Z_SK = -10.0                   # skirt bottom
R_BORE = 28.4                  # skirt bore (lug cavity)
R_TP, T_TP = 24.0, 7.0 if A.gryp else 5.0   # tool plate Ø48 x 5 (z -11..-6 seated); gryp's is 7, the final arm half's claws reach 6 behind the face
R_SP, H_SP = 8.0, 1.5          # spigot Ø16 x 1.5 on the plate top, into a bore in the face
CLAW_A, CLAW_W = (0.0, 120.0, 240.0), 40.0     # claws span a..a+40 (adapter frame)
R_CL0 = R_TP + 0.6             # claw inner radius (24.6): tool plate passes inside
Z_CL = (Z_SK, -8.6)            # claw z
LEAF_T = 0.75                  # leaf spring: 17-7PH 0.75 x 4 x 16 long, supported at the claw ends
LUG_KEY = 20.0                 # the first tool lug is this much wider, at its lower angle
LUG_W, TURN = 40.0, 45.0       # tool lugs span a..a+40 (tool frame), same angles as the claws when locked
Z_LUG = (-8.6 + LEAF_T, -6.2)   # seated: lug bottom on the leaf top (-7.85), lug top 0.2 under the cavity roof
if A.gryp: Z_LUG = (-8.55, -6.2)   # 2.35 thick, for the final arm half (mini/head/neck/chuk): 3.6 from face to claw, 0.75 spring, 0.3 of room. The arm half drawn here is the old one, this lug runs into its claws
R_LUG1 = R_BORE - 0.3          # lug outer radius 28.1
R_LATCH, A_LATCH, D_LATCH = 21.5, 20.0, 3.0    # latch pin: r 21.5 at 20 deg (between the r 21.5 pogo tracks). The arm half drawn here is the old one
D_LTOOL, H_LTOOL = 5.1, 2.5    # tool half: hole for the new 5 mm pin, which stands 2 out of the arm half (mini/head/neck/README.md)
# pogo pins (adapter frame angle, radius, net, pad arc as degrees of turn before the lock)
# line-wide 10-position map (README §1c; agreed with nogn 2026-12-18): a pair sits on one angle, one wire per radius
POGO = [(90, 18.5, 'GND', 47), (150, 18.5, '48V', 30), (210, 18.5, 'CANH', 30), (270, 18.5, 'T1_N', 30), (330, 18.5, 'ESTOP', 30),
        (90, 21.5, 'EN', 4), (150, 21.5, 'MOT_A', 30), (210, 21.5, 'CANL', 30), (270, 21.5, 'T1_P', 30), (330, 21.5, 'MOT_B', 30)]
HARNESS_W = 9.0
ARM = {'rs00': dict(n=6, pcd=27.0, hole=3.4, cb=6.0, cbd=3.2, pilot=0.0, pin_r=0.0),
       'el05': dict(n=6, pcd=24.0, hole=4.5, cb=7.5, cbd=3.7, pilot=0.0, pin_r=17.7 / 2)}[A.arm]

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
def sector(r0, r1, z0, h, a0, a1, n=8):   # annular sector from short tangential boxes
    g, step = [], (a1 - a0) / n
    for k in range(n):
        am = a0 + (k + 0.5) * step
        w = 2 * r1 * math.sin(math.radians(step / 2)) + 0.3
        x, y = polar((r0 + r1) / 2, am)
        g.append('[translate %s %s %s [rotate 0 0 %s %s]]' % (f(x), f(y), f(z0), f(am), box(-(r1 - r0) / 2, -w / 2, 0, (r1 - r0) / 2, w / 2, h)))
    return U(g)
def tang_box(r0, r1, half_len, z0, z1, ang):
    x, y = polar((r0 + r1) / 2, ang)
    return '[translate %s %s 0 [rotate 0 0 %s %s]]' % (f(x), f(y), f(ang), box(-(r1 - r0) / 2, -half_len, z0, (r1 - r0) / 2, half_len, z1))
def wedge(r0, r1, z0, h, a0, a1):   # annular sector as one outline (a1 - a0 < 180)
    p = [polar(r, a) for r, a in ((r1, a0), (r1, a1), (r0, a1), (r0, a0))]; c = ['%.4f %.4f' % q for q in p]
    return ('[extrude 0 0 %s [sketch 0 0 %s 1 0 0 0 1 0 #[[arc %s %s 0 0 true] [line %s %s] [arc %s %s 0 0 false] [line %s %s]]]]'
            % (f(h), f(z0), c[0], c[1], c[1], c[2], c[2], c[3], c[3], c[0]))
def notched(r1, rn, z0, h, a0, a1):   # disc of radius r1, only rn between a0 and a1, as one outline
    n = 8; b = [a1 + (a0 + 360.0 - a1) * i / n for i in range(n + 1)]; c = lambda r, a: '%.4f %.4f' % polar(r, a)
    e = ['[arc %s %s 0 0 true]' % (c(r1, b[i]), c(r1, b[i + 1])) for i in range(n)]
    e += ['[line %s %s]' % (c(r1, a0), c(rn, a0)), '[arc %s %s 0 0 true]' % (c(rn, a0), c(rn, a1)), '[line %s %s]' % (c(rn, a1), c(r1, a1))]
    return '[extrude 0 0 %s [sketch 0 0 %s 1 0 0 0 1 0 #[%s]]]' % (f(h), f(z0), ' '.join(e))
def rad_cyl(r0, length, z, rad, ang):
    return '[rotate 0 0 %s [translate %s 0 %s [rotate 0 90 0 [cylinder %s %s]]]]' % (f(ang), f(r0), f(z), f(rad), f(length))

parts, inst, joints = [], [], []
def part(name, solid, mat):
    if A.flip: solid = '[rotate 180 0 0 %s]' % solid
    parts.append('[part "%s" %s "%s"]' % (name, solid, mat)); inst.append('[instance "%s" "%s" 0 0 0]' % (name, name))
def fixed(name, parent): joints.append('[fixed-joint "%s_mount" "%s" 0 0 0 "%s" 0 0 0]' % (name, parent, name))

# ---------------------------------------------------------------- arm half
cut = [cyl(0, 0, Z_SK - 1, R_BORE, ZF - Z_SK + 1),                     # lug cavity under the face
       cyl(0, 0, ZF - 1, R_SP + 0.02, H_SP + 1)]                       # spigot bore (H7)
for k in range(ARM['n']):
    x, y = polar(ARM['pcd'] / 2, 360.0 * k / ARM['n'])
    cut += [cyl(x, y, ZF - 1, ARM['hole'] / 2, -ZF + 2), cyl(x, y, ZF - 1, ARM['cb'] / 2, ARM['cbd'] + 1)]
if ARM['pilot']: cut.append(cyl(0, 0, -3.0, ARM['pilot'] / 2 + 0.02, 3.1))
if A.arm == 'el05': print('note: this EL05 arm half has no raised pad, so its back would rub on the motor. The one to make is head/neck/chuk/arm-el05', file=sys.stderr)
if ARM['pin_r']:
    for k in range(3):
        x, y = polar(ARM['pin_r'], 30.0 + 120.0 * k); cut.append(cyl(x, y, -3.0, 2.01, 3.1))
for a, r, _, _ in POGO:                                                # pogo barrels Ø2, from the face up to z -1.5
    x, y = polar(r, a); cut.append(cyl(x, y, ZF - 1, 1.0, -1.5 - ZF + 1))
x, y = polar(R_LATCH, A_LATCH); cut.append(cyl(x, y, ZF - 1, D_LATCH / 2 + 0.05, -1.0 - ZF + 1))   # latch bore
cut.append(rad_cyl(R_LATCH - 1.0, R_AD - R_LATCH + 2, -3.0, 2.05, A_LATCH))                       # release button bore
cut.append(tang_box(15.0, R_AD + 1, HARNESS_W / 2, -4.0, -1.0, 180.0))                           # harness channel
claws = [sector(R_CL0, R_BORE + 0.2, Z_CL[0], Z_CL[1] - Z_CL[0], a, a + CLAW_W) for a in CLAW_A]
# claw tops relieved 0.6 mm between 4 and 36 deg so the leaf springs span from end to end
relief = [sector(R_CL0 - 0.5, R_BORE + 0.5, Z_CL[1] - 0.6, 1.0, a + 4.0, a + CLAW_W - 4.0) for a in CLAW_A]
adapter = U([DIFF(cyl(0, 0, Z_SK, R_AD, -Z_SK), cut)] + claws)
part('chuk_adapter', DIFF(adapter, relief), 'black')
ground = 'chuk_adapter'

# leaf springs, drawn seated (flat on the end lands, lug pressing them 0.3 into the relief)
for i, a in enumerate(CLAW_A):
    part('leaf_%d' % i, sector(R_CL0 + 0.3, R_BORE - 0.3, Z_CL[1], LEAF_T, a + 1.0, a + CLAW_W - 1.0), 'steel'); fixed('leaf_%d' % i, ground)

lock = 0.0 if A.locked else -TURN
dz = 0.0 if A.locked else -2.0
if A.angle is not None: lock = A.angle
if A.dz is not None: dz = -A.dz
# latch pin: seated = 1.0 into the tool's hole; unlocked = riding on the plate top
x, y = polar(R_LATCH, A_LATCH)
lat = (1.0 if A.locked or not A.tool else 0.0) if A.latch is None else 1.0 - A.latch
part('latch_pin', cyl(x, y, ZF - lat, D_LATCH / 2, 4.5), 'steel'); fixed('latch_pin', ground)
part('release_button', rad_cyl(R_LATCH + 2.0, R_AD - R_LATCH - 2.0, -3.0, 2.0, A_LATCH), 'black'); fixed('release_button', ground)
for a, r, nm, _ in POGO:
    x, y = polar(r, a); part('pogo_%s' % nm, cyl(x, y, ZF + (0.0 if A.locked else -0.8), 0.75, 4.0), 'gold'); fixed('pogo_%s' % nm, ground)

# ---------------------------------------------------------------- tool half
if A.tool:
    zt = ZF + dz                                   # plate top
    C = A.fdm
    tcut = [cyl(*polar(R_LATCH, A_LATCH + lock), zt - H_LTOOL, D_LTOOL / 2 + C, H_LTOOL + 0.1)]    # latch hole (angle datum)
    # ramp on the hole's edge at the lower angle (no load there: the pin holds the tool at the other edge). The pogo pin at 330 deg / r 21.5
    # stands over the hole when the tool goes in, 0.8 out, and climbs out here: 2.2 wide, 1.2 deep inside the hole, nothing 4.3 further on
    tcut.append('[rotate 0 0 %s [translate %s 0 %s [rotate %s 0 0 [translate 0 -8 0 [cube 2.2 8 3]]]]]' % (
        f(A_LATCH - 4.0 + lock), f(R_LATCH - 1.1), f(zt - 1.2), f(-math.degrees(math.atan2(1.2, 4.3)))))
    pads = []
    for a, r, nm, arc in POGO:                     # pad arcs, tool frame: from (a - 2) to (a + arc), recessed 0.1. The tool turns by +45 into
        a0, a1 = a - 2.0 + lock, a + arc + lock    # the lock, so a pin comes in from the tool's higher angles
        pads.append(sector(r - 0.9, r + 0.9, zt - 0.1, 0.1, a0, a1, n=max(2, int(arc / 6))))
    # the first lug starts 20 deg earlier (60 wide): only one gap of the new arm half takes it, so the tool goes in only one way
    lugs = [wedge(R_TP - 0.5, R_LUG1 - C, Z_LUG[0] + dz, Z_LUG[1] - Z_LUG[0] - C, a + lock - (LUG_KEY if a == CLAW_A[0] else 0.0), a + lock + LUG_W) for a in CLAW_A]
    plate = U([DIFF(cyl(0, 0, zt - T_TP, R_TP, T_TP), tcut + pads), cyl(0, 0, zt, R_SP - C, H_SP - 0.1)] + lugs)
    if A.gryp:
        # gryp D (rose claude/gryp-beauty-618404, gryp4.py). The pogo pins sweep r 17.6-22.4 over most of the circle, so no
        # hole may open on that band: the pads live on a 0.8 mm PCB ring in a pocket, and the ring covers the screw heads.
        #   4x M3 flat heads (ISO 10642) down into the tapped top disc at r 17.5, 40 / -30 / +-140 (heads 0.1 under the pocket floor; 40 because of the latch hole)
        #   3x Ø6.5 x 2.5 underside pockets at r 19.25, 0/90/270: clear the disc's button heads into the EduLite back face
        #   cable slot at 180 deg, r 19-22, y +4..+12, under the ring: the ring's tail drops to the gryp harness
        RING = (17.0, 23.0, 0.8)
        # the pocket stays closed round the latch hole, so the pin bears on 2 mm of metal: 4 to 32 deg, outside r 19.3
        SOLID = (19.3, 4.0, 32.0)
        g = [DIFF(notched(RING[1], SOLID[0], zt - RING[2], RING[2] + 1, SOLID[1] + lock, SOLID[2] + lock), [cyl(0, 0, zt - RING[2] - 1, RING[0], RING[2] + 3)])]
        for a in (40.0, -30.0, 140.0, -140.0):
            x, y = polar(17.5, a + lock); zc = zt - RING[2] - 0.1
            g += [cyl(x, y, zt - T_TP - 1, 1.7, T_TP + 1), f'[translate {f(x)} {f(y)} {f(zc - 1.65)} [cone 1.7 3.35 1.66]]',
                  cyl(x, y, zc, 3.1, 1.0)]
        for a in (0.0, 90.0, 270.0):
            x, y = polar(19.25, a + lock); g.append(cyl(x, y, zt - T_TP - 1, 3.25, 3.5))
        g.append(f'[rotate 0 0 {f(lock)} {box(-22.0, 4.0, zt - T_TP - 1, -19.0, 12.0, zt + 1)}]')
        plate = U([DIFF(cyl(0, 0, zt - T_TP, R_TP, T_TP), tcut + g), cyl(0, 0, zt, R_SP - C, H_SP - 0.1)] + lugs)
        ringpcb = DIFF(notched(RING[1] - 0.1, SOLID[0] - 0.15, zt - RING[2], RING[2], SOLID[1] - 0.4 + lock, SOLID[2] + 0.4 + lock),
                       [cyl(0, 0, zt - RING[2] - 1, RING[0] + 0.1, RING[2] + 2), cyl(*polar(R_LATCH, A_LATCH + lock), zt - 2, D_LTOOL / 2 + 0.05, 3)] + pads)
    if A.knub:   # passive ball: pads are left off, so EN never closes and 48 V / CAN stay dead
        rb, w = A.knub / 2, 2.0; zc = zt - T_TP - rb + 6.0
        shell = DIFF(f'[translate 0 0 {f(zc)} [sphere {f(rb)}]]', [f'[translate 0 0 {f(zc)} [sphere {f(rb - w)}]]',
                     cyl(0, 0, zt - T_TP, rb + 1, rb)])
        plate = U([DIFF(cyl(0, 0, zt - T_TP, R_TP, T_TP), tcut), cyl(0, 0, zt, R_SP - C, H_SP - 0.1), shell] + lugs)
        part('knub_ball', plate, 'pa12')
    else:
        part('chuk_tool_plate', plate, 'alu')
        if A.gryp: part('pad_ring_pcb', ringpcb, 'pcb'); fixed('pad_ring_pcb', 'chuk_tool_plate')
        part('pad_arcs', U(pads), 'gold'); fixed('pad_arcs', 'chuk_tool_plate')

if A.marker:
    part('frame_marker', '[translate 0 0 %s [sphere 0.05]]' % f(ZF - A.marker), 'black'); fixed('frame_marker', ground)

MATS = ['[material "alu" 0.80 0.81 0.83 0.9 0.35]', '[material "black" 0.08 0.08 0.09 0.6 0.4]',
        '[material "steel" 0.30 0.30 0.34 0.9 0.35]', '[material "gold" 0.85 0.65 0.20 1.0 0.3]',
        '[material "pa12" 0.18 0.18 0.20 0.0 0.7]', '[material "pcb" 0.10 0.35 0.20 0.1 0.6]']
if A.only:
    keep = A.only.split(',')
    sel = [i for i, pz in enumerate(parts) if pz.split('"')[1] in keep]
    parts, inst = [parts[i] for i in sel], [inst[i] for i in sel]
    joints = [j for j in joints if j.split('"')[5] in keep and j.split('"')[3] in keep]
    ground = keep[0]
print(';; chuk3.loon - GENERATED by gen_chuk3.py --arm %s%s%s%s' % (A.arm, ' --tool' if A.tool else '', ' --locked' if A.locked else '',
      ' --knub %g' % A.knub if A.knub else ''))
print('\n'.join(MATS))
print('[assembly #[%s] #[%s] #[%s] "%s"]' % ('\n '.join(parts), '\n '.join(inst), '\n '.join(joints), ground))
