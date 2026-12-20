"""H2 direction (Cam 2026-12-19): 7 DoF, every motor at its joint, upper arm slimmed by downsizing J3 / J4 (RobStride
only). Patches v10's mass rows like elbow_c.py: adds the lymb max J5 RS02 forearm roll, swaps J3 (x 128) and J4 (x U)."""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import elbow_c as E
F = E.F
M = {'RS04': (1.42, F.RATING[id(F.RS04)][1], 120), 'RS03': (0.88, F.RATING[id(F.RS03)][1], 107), 'RS06': (0.621, 8.0, 88)}
x5 = E.U + 0.070
base = E.V10 + [('fore', E.RS02, x5), ('fore', 0.08, x5)]
print('\nH2 direction, 7 DoF (v10 + J5 RS02). modelled; RS06 stall 8 N m from the manual table, derates = v10 joints')
for j3 in ('RS04', 'RS03', 'RS06'):
    for j4 in ('RS04', 'RS03', 'RS06'):
        r = E.take(E.take(base, 'upperd', 1.42, E.U), 'upper', 1.42, 0.128)
        r += [('upper', M[j3][0], 0.128), ('upperd', M[j4][0], E.U)]
        R4 = M[j4][1] * E.D['J4']
        h2 = (E.R04 * E.D['J2'] - E.mom(r, 0.0)) / (E.G * E.FL)
        h4 = (R4 - E.mom(r, E.U)) / (E.G * (E.FL - E.U))
        h3 = (M[j3][1] * E.D['J3'] - E.mom(r, E.U)) / (E.G * (E.FL - E.U))
        h6 = (F.RATING[id(F.J6M)][1] * E.D['J6'] - E.mom(r, E.Wx)) / (E.G * (E.FL - E.Wx))
        h5 = (E.R02 * E.D['J3'] - E.mom(r, E.Wx)) / (E.G * (E.FL - E.Wx))
        m = sum(x[1] for x in r if x[0] != 'desk')
        print('J3 %s J4 %s | upper arm ~%d mm deep | mass %.2f | payload %.2f (J2 %.2f J3 %.2f J4 %.2f J5 %.2f J6 %.2f)' % (
            j3, j4, max(M[j3][2], M[j4][2]) + 14, m, min(h2, h3, h4, h5, h6), h2, h3, h4, h5, h6))
