"""v11 option C, modelled from the v10 mass rows (fork_checks.masses): what moving the elbow drive does to the holds.

C1 - the J4 RS04 slid up the distal upper arm as far as it fits (axis still across the arm), a short rod to the elbow.
C2 - the industrial layout: J4's RS04 coaxial with J2 at the shoulder, driving the elbow by two coupler rods on
     cranks 90 deg apart (passes the dead points, full range); the upper-arm roll J3 (RS04) leaves the upper arm and
     becomes a forearm roll J5 (RS02) just past the elbow. Joint order yaw-pitch-pitch-roll-pitch-roll.
Run from arm/: ROSE_ARM=v10 ROSE_ARM_TOOL=nub LYMB_SKIN=plastic ROSE_ARM_BARE=0 python study/v11-architecture/elbow_c.py
Everything kept from v10 that C would slim (the J3 cartridge plates, the upper arm's sheet) is left in: conservative."""
import os, sys
sys.path.insert(0, os.getcwd())
import rose_fork as F, fork_checks as C

G = 9.81
V10 = list(C.masses())
U, Wx, FL = F.UPPER, F.W, F.flange_x()
RS04, RS02 = F.RS04['kg'] if isinstance(F.RS04, dict) else 1.42, 0.38
R04 = F.RATING[id(F.RS04)][1]
R02 = F.RATING[id(F.RS02)][1]
D = {j: C.derate(j) for j in ('J2', 'J3', 'J4', 'J6')}
MOV = C.MOVING


def take(rows, link, kg, x, tol=0.004):
    for i, (l, m, xx) in enumerate(rows):
        if l == link and abs(m - kg) < 1e-3 and abs(xx - x) < tol:
            return rows[:i] + rows[i + 1:]
    raise SystemExit('row not found %s %.3f %.3f' % (link, kg, x))


def mom(rows, x0, links=MOV):
    return G * sum(m * (x - x0) for l, m, x in rows if l in links and x > x0)


def holds(rows, roll_x, roll_R, roll_der, roll_lo):
    h = {'J2': (R04 * D['J2'] - mom(rows, 0.0)) / (G * FL),
         'J4': (R04 * D['J4'] - mom(rows, U)) / (G * (FL - U)),
         'J6': (F.RATING[id(F.J6M)][1] * D['J6'] - mom(rows, Wx)) / (G * (FL - Wx))}
    # the roll: worst pose = its far side swung level to the side; lever from roll_lo (the pitch joint it rolls)
    h['roll'] = (roll_R * roll_der - mom(rows, roll_lo)) / (G * (FL - roll_lo))
    return h


def report(tag, rows, **kw):
    m = sum(r[1] for r in rows if r[0] != 'desk')
    h = holds(rows, **kw)
    print('%-4s mass %.2f kg | J2 %.2f  J4 %.2f  J6 %.2f  roll %.2f kg | J2 self-moment %.1f N m' % (
        tag, m, h['J2'], h['J4'], h['J6'], h['roll'], mom(rows, 0.0)))
    return h


report('v10', V10, roll_x=0.128, roll_R=R04, roll_der=D['J3'], roll_lo=U)

# C1: the J4 RS04 as far up the distal upper arm as its can fits (X3 output plate + plate + radius + 4 mm)
x1 = F.X3_OUT + F.T_PL + F.J4M['d'] / 2 + 0.004
r = take(V10, 'upperd', 1.42, U)
r += [('upperd', 1.42, x1), ('upperd', 0.06, (x1 + U) / 2), ('upperd', 0.10, U)]   # rod + rod ends; elbow rocker + bearing
report('C1', r, roll_x=0.128, roll_R=R04, roll_der=D['J3'], roll_lo=U)
print('     J4 motor at x %.0f mm (was %.0f)' % (x1 * 1e3, U * 1e3))

# C2: J4 RS04 on the J2 axis; J3 RS04 out of the upper arm; J5 RS02 in the forearm (cartridge centre 70 mm past the elbow)
x5 = U + 0.070
r = take(V10, 'upperd', 1.42, U)
r = take(r, 'upper', 1.42, 0.128)
r += [('upper', 1.42, 0.0),                       # J4 motor, coaxial with J2: no moment about J2
      ('upper', 0.08, 0.0),                       # its two cranks
      ('upper', 0.12, U / 2),                     # two 12x10 carbon coupler rods + 4 preloaded rod ends
      ('upperd', 0.15, U),                        # elbow rocker cranks, crossed-roller bearing
      ('fore', RS02, x5), ('fore', 0.08, x5)]     # J5 RS02 + its cartridge plates
h = report('C2', r, roll_x=x5, roll_R=R02, roll_der=D['J3'], roll_lo=Wx)
print('     roll = J5 (forearm roll, wrist pitched 90); J4 motor at the shoulder; RS02 rating %.1f N m' % R02)

# rods: load, buckling, stiffness (one rod at its dead point, the other carries all)
rc, L = 0.035, U
Fr = F.RATING[id(F.RS04)][0] / rc
E, do, di = 100e9, 0.012, 0.010
import math
I = math.pi * (do ** 4 - di ** 4) / 64
A = math.pi * (do ** 2 - di ** 2) / 4
Pcr = math.pi ** 2 * E * I / L ** 2
kt = E * A / L * rc ** 2
print('rods: crank %.0f mm, peak load %.2f kN, Euler %.2f kN (x%.1f), torsional k %.1f kN m/rad -> %.2f deg at the rated %.0f N m' % (
    rc * 1e3, Fr / 1e3, Pcr / 1e3, Pcr / Fr, kt / 1e3, math.degrees(R04 / kt), R04))
