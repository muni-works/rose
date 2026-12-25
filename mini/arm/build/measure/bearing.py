"""J1 output-bearing bench test: can the RS04's own output bearing carry the Max's overturning moment?

The lymb max puts ~45 N.m of overturning on J1 at its 4.36 kg payload straight out (V10.9). RobStride
publishes no output-bearing moment rating; the RS04 STEP names a 61810 (50x65x7 thin-section ball
bearing). This test loads one RS04 the way the base does and looks for friction growth, ripple,
tilt and permanent set.

Rig (one RS04, nothing else on the bus):
  - Bolt the RS04 to a bench plate on its back flange, output up, axis vertical - as in the base.
  - Bolt a horizontal bar to the output (e.g. 25x25 6061 square, ~600 mm), hang the weight at LEVER.
  - Dial indicator on a fixed stand, plunger on the bar's top face 100 mm from the axis: tilt.
  - Weight for a moment M: m = (M - bar_mass * g * bar_cg) / (g * lever). bearing.py prints it.

Run (CAN id from bringup.py):
    python3 bearing.py --id 1 --moment 0  --cycles 10               # baseline friction
    python3 bearing.py --id 1 --moment 45 --cycles 10               # 1.0x the max
    python3 bearing.py --id 1 --moment 68 --cycles 10               # 1.5x proof
    python3 bearing.py --id 1 --moment 45 --minutes 30              # soak: slow sweeps for 30 min
    python3 bearing.py --id 1 --moment 0  --cycles 10               # after: friction back to baseline?

Each run sweeps the output +-90 deg at 0.3 rad/s under position control, so the moment walks
around the race. Friction = half the difference of mean torque going + and going -; ripple =
torque std at constant speed. Read the dial at 0 / 45 / 68 N.m (motor holding at 0 deg) and
again at 0 after unloading.

Pass (provisional - set from the first good unit, then hold every later one to it):
  - friction at 45 N.m <= baseline + 0.5 N.m, and at 0 N.m afterwards within 0.2 N.m of the first baseline
  - ripple at 45 N.m <= 2x baseline ripple; no grinding or clicking by ear
  - permanent set: dial back within 0.02 mm of zero after unloading
  - case under 80 C for the soak, no faults
  - tilt at 45 N.m recorded (no limit yet; it adds to the arm's sag budget)
Fail any -> the base gets its own crossed-roller bearing so J1 carries torque only.
Writes runs/bearing_<stamp>_<M>Nm.csv: t, pos, vel, tau, temp.
"""
import argparse
import csv
import math
import os
import time

import robstride as R

HERE = os.path.dirname(os.path.abspath(__file__))
G = 9.81
KP, KD = 300.0, 4.0
SPEED, AMP = 0.3, math.pi / 2
T_LIMIT = 80.0


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--id', type=int, required=True)
    ap.add_argument('--moment', type=float, default=0.0, help='overturning moment, N.m')
    ap.add_argument('--lever', type=float, default=0.50, help='axis to weight hook, m')
    ap.add_argument('--bar-mass', type=float, default=1.0, help='bar mass, kg')
    ap.add_argument('--bar-cg', type=float, default=0.30, help='axis to bar centre of mass, m')
    ap.add_argument('--cycles', type=int, default=10)
    ap.add_argument('--minutes', type=float, default=0.0, help='soak: sweep for this long instead of --cycles')
    a = ap.parse_args()
    bar = a.bar_mass * G * a.bar_cg
    m = max(0.0, (a.moment - bar) / (G * a.lever))
    print(f'bar alone {bar:.1f} N.m; hang {m:.2f} kg at {a.lever * 1000:.0f} mm for {a.moment:.0f} N.m')
    input('weight on, bar clear of everything, output at 0 deg? Enter to start ')
    mot = R.Motor(R.open_bus(), a.id, 'RS04')
    R.enable_all([mot])
    os.makedirs(os.path.join(HERE, 'runs'), exist_ok=True)
    out = os.path.join(HERE, 'runs', time.strftime('bearing_%Y%m%d-%H%M') + f'_{a.moment:g}Nm.csv')
    period = 4 * AMP / SPEED                           # triangle sweep 0 -> +90 -> -90 -> 0
    t_end = a.minutes * 60 if a.minutes else a.cycles * period
    plus, minus, verdict, t0 = [], [], 'done', time.time()
    with open(out, 'w', newline='') as f:
        w = csv.writer(f)
        w.writerow(['t', 'pos', 'vel', 'tau', 'temp'])
        try:
            mot.move(0.0, KP, KD, speed=SPEED)
            t0 = time.time()
            while (t := time.time() - t0) < t_end:
                ph = (t % period) / period
                tri = 4 * ph if ph < 0.25 else (2 - 4 * ph if ph < 0.75 else 4 * ph - 4)
                vel = SPEED if (ph < 0.25 or ph >= 0.75) else -SPEED
                mot.mit(tri * AMP, vel, KP, KD)
                mot.check()
                if (mot.temp or 0) > T_LIMIT:
                    verdict = f'FAIL temp {mot.temp}'
                    break
                if abs(tri) < 0.8:                     # constant-speed middle of each stroke
                    (plus if vel > 0 else minus).append(mot.tau)
                w.writerow([round(t, 3), round(mot.pos, 4), round(mot.vel, 3), round(mot.tau, 3), mot.temp])
                time.sleep(0.002)
        except KeyboardInterrupt:
            verdict = 'interrupted'
        except R.MotorError as e:
            verdict = f'FAIL {e}'
        finally:
            try:
                mot.move(0.0, KP, KD, speed=SPEED)       # keeps sending all the way back, then stops
            except R.MotorError as e:
                R.loud(f'{e}. The bar is not being driven back to 0.')
            finally:
                R.stop_all([mot])

    def stats(v):
        mu = sum(v) / len(v)
        return mu, math.sqrt(sum((x - mu) ** 2 for x in v) / len(v))
    if plus and minus:
        (mp, sp), (mn, sn) = stats(plus), stats(minus)
        print(f'{verdict}  M {a.moment:.0f} N.m  friction {(mp - mn) / 2:.3f} N.m  ripple {(sp + sn) / 2:.3f} N.m  '
              f'temp {mot.temp} C  wrote {out}')
    else:
        print(f'{verdict}  no constant-speed samples  wrote {out}')


if __name__ == '__main__':
    main()
