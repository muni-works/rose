"""Record the 50 gate poses by hand-guiding the probe ball into each seat.

The arm floats: every joint gets the model's gravity torque as feed-forward and only a light damper,
so Cam can move it by hand. Load, if any, hangs from the tool flange below the probe.
For each pose the script shows the target joint angles; guide the arm near them, let the ball settle
in the countersink, hands off, press Enter. It averages 0.5 s of encoder readings and writes a row.

    python3 teach.py --load 0    -> runs/<stamp>_0kg.csv
    python3 teach.py --load 1.0  -> runs/<stamp>_1kg.csv     (1.0 kg on the flange hook)
"""
import argparse
import csv
import math
import os
import time

import arm
import robstride as R

KD = {'RS04': 1.0, 'RS02': 0.15, 'RS00': 0.1}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--load', type=float, default=0.0)
    ap.add_argument('--start', type=int, default=1)
    a = ap.parse_args()
    jm = arm.load_map()
    bus = R.open_bus()
    motors = {j: R.Motor(bus, v['id'], v['model']) for j, v in jm.items()}
    poses = list(csv.DictReader(open(os.path.join(arm.HERE, 'poses.csv'))))
    os.makedirs(os.path.join(arm.HERE, 'runs'), exist_ok=True)
    out = os.path.join(arm.HERE, 'runs', time.strftime('%Y%m%d-%H%M') + f'_{a.load:g}kg.csv')
    q = {}
    ms = list(motors.values())

    # One loop, in this thread: if sending fails, the script stops here and says so. A separate sending thread
    # could die while the prompt below still looked normal.
    def send():
        for j, m in motors.items():
            q[j] = arm.to_model(jm, j, m.pos)
        g = arm.gravity(q, a.load)
        for j, m in motors.items():
            m.mit(m.pos, 0.0, 0.0, KD[m.model], g[j] / jm[j]['sign'])

    def run(seconds, each=lambda: None):
        t0 = time.time()
        while time.time() - t0 < seconds:
            send()
            for m in ms:
                m.check()
            each()
            time.sleep(0.002)

    R.enable_all(ms)
    with open(out, 'w', newline='') as f:
        w = csv.writer(f)
        w.writerow(['pose', 'seat', 'load_kg', 'x', 'y', 'z'] + arm.JOINTS + ['temp_max'])
        try:
            for p in poses[a.start - 1:]:
                tgt = '  '.join(f'{j[:6]} {float(p[j]):+6.1f}' for j in arm.JOINTS)
                if hasattr(bus, 'hand'):          # dry run: the simulator stands in for Cam's hands
                    bus.hand({j: float(p[j]) for j in arm.JOINTS})
                    run(0.3)
                R.ask(f'pose {p["pose"]:>2} seat {p["seat"]:>2}  target {tgt}  -> seat the ball, Enter ', send, ms)
                acc = {j: [] for j in arm.JOINTS}
                run(0.5, lambda: [acc[j].append(q[j]) for j in arm.JOINTS])
                qm = {j: sum(v) / len(v) for j, v in acc.items()}
                temp = max(m.temp or 0 for m in motors.values())
                w.writerow([p['pose'], p['seat'], a.load, p['x'], p['y'], p['z']] +
                           [f'{math.degrees(qm[j]):.4f}' for j in arm.JOINTS] + [temp])
                f.flush()
                e = [u - float(p[k]) for u, k in zip(arm.tool_point(qm), 'xyz')]
                print(f'   error {math.sqrt(sum(v * v for v in e)) * 1000:.2f} mm')
        except KeyboardInterrupt:
            print('\ninterrupted')
        except Exception as e:
            R.loud(f'{e}. THE ARM MAY NOT BE HELD. Take its weight now.')
        R.release(ms, send)
    print('wrote', out)


if __name__ == '__main__':
    main()
