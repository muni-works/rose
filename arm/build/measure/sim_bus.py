"""A simulated RobStride CAN bus for dry runs: the scripts' real frames in, type-2 feedback out.

`LYMB_SIM=1` makes robstride.open_bus() return SimBus instead of hardware. Each simulated motor
integrates its own joint: MIT torque kp*(p*-p) + kd*(v*-v) + tau_ff against the model's gravity torque
(from arm.gravity at the current pose and the SIM_LOAD_KG payload), with a lumped inertia, viscous
friction, and a first-order case temperature driven by tau^2. Encoder noise is SIM_NOISE_DEG (1-sigma).
`hand(q_model_deg)` stands in for Cam's hands during teach: it moves the joints to a pose, plus
SIM_ERR_DEG of zero error per joint (fixed per run), so report.py has something to find.

CAN timeout: off at start, like the real motor. Set through parameter 0x7028, it stops a motor that hasn't had
a frame for that long, and only a new enable starts it again. Two guesses the manuals don't settle: only
frames to that motor reset its timer, and commands alone don't restart it.

Tests of the timeout and of robstride.py's safety calls: LYMB_SIM=1 python3 sim_bus.py
"""
import math
import os
import random
import struct
import threading
import time

import can

import robstride as R

J_EFF = {'RS04': 0.08, 'RS02': 0.02, 'RS00': 0.01}     # kg m^2 at the output, lumped with the link
B_VISC = {'RS04': 2.0, 'RS02': 0.4, 'RS00': 0.2}
KT_HEAT = {'RS04': 0.022, 'RS02': 0.6, 'RS00': 0.8}    # steady-state °C per (N.m)^2: 25 N.m -> ~+14 °C on an RS04
TAU_TH = 120.0                                          # s, case time constant (sped up for a dry run)
AMBIENT = 25.0


class SimMotor:
    def __init__(self, cid, model, joint, err):
        self.id, self.model, self.joint, self.err = cid, model, joint, err
        self.p = self.v = self.tau = 0.0
        self.temp = AMBIENT
        self.enabled = False
        self.params = {R.CAN_TIMEOUT: 0}
        self.last = 0.0            # when it last got a frame
        self.cmd = (0.0, 0.0, 0.0, 0.0, 0.0)


class SimBus:
    def __init__(self, jm, load_kg=None):
        import arm
        self.arm, self.jm = arm, jm
        self.load = float(os.environ.get('SIM_LOAD_KG', 0.0)) if load_kg is None else load_kg
        rng = random.Random(int(os.environ.get('SIM_SEED', 1)))
        e = float(os.environ.get('SIM_ERR_DEG', 0.05))
        self.noise = math.radians(float(os.environ.get('SIM_NOISE_DEG', 0.01)))
        self.m = {v['id']: SimMotor(v['id'], v['model'], j, math.radians(rng.gauss(0, e)))
                  for j, v in jm.items()}
        self.out = []
        self.lock = threading.Lock()
        self.t = time.time()
        self.held = None      # the ball in its seat pins the arm, as the cone does on the real plate

    # --- physics
    def _step(self):
        now = time.time()
        self.t = max(self.t, now - 3.0)
        while self.t < now:                       # a stalled sender doesn't stop gravity: catch up in short steps
            dt = min(now - self.t, 0.02)
            self.t += dt
            self._advance(dt)
        self.t = now

    def _advance(self, dt):
        for m in self.m.values():
            limit = m.params[R.CAN_TIMEOUT] / 20000
            if m.enabled and limit and self.t - m.last > limit:
                m.enabled = False
        q = {m.joint: self.arm.to_model(self.jm, m.joint, m.p) for m in self.m.values()}
        g = self.arm.gravity(q, self.load)
        for m in self.m.values():
            T, V, KP, KD = R.RANGE[m.model]
            if self.held is not None:
                m.v = 0.0
                m.p = self.held[m.id]
            if m.enabled:
                p_, v_, kp, kd, tff = m.cmd
                tau = kp * (p_ - m.p) + kd * (v_ - m.v) + tff
                tau = max(-T, min(T, tau))
            else:
                tau = 0.0
            m.tau = tau
            grav = -g[m.joint] / self.jm[m.joint]['sign']        # what gravity does to the motor shaft
            acc = (tau + grav - B_VISC[m.model] * m.v) / J_EFF[m.model]
            if self.held is None:
                m.v += acc * dt
                m.p += m.v * dt
            ss = AMBIENT + KT_HEAT[m.model] * tau * tau
            m.temp += (ss - m.temp) * dt / TAU_TH * 10

    def hand(self, q_model_deg):
        """Cam puts the probe in the seat: joints jump to the pose (true angles), motors at rest."""
        with self.lock:
            for m in self.m.values():
                qm = math.radians(q_model_deg[m.joint])
                m.p = self.arm.to_motor(self.jm, m.joint, qm) - m.err
                m.v = 0.0
            self.held = {m.id: m.p for m in self.m.values()}

    def release(self):
        with self.lock:
            self.held = None

    # --- python-can surface
    def send(self, msg):
        with self.lock:
            self._step()
            aid = msg.arbitration_id
            typ, mid16, cid = aid >> 24, (aid >> 8) & 0xFFFF, aid & 0xFF
            m = self.m.get(cid)
            if m is None:
                return
            T, V, KP, KD = R.RANGE[m.model]
            m.last = time.time()
            if typ == 0x11:
                index = struct.unpack('<H', bytes(msg.data)[:2])[0]
                known = index in m.params
                self.out.append(can.Message(arbitration_id=(0x11 << 24) | ((0 if known else 1) << 16) | (cid << 8) | R.HOST,
                                            data=struct.pack('<HHI', index, 0, m.params.get(index, 0)), is_extended_id=True))
                return
            if typ == 1:
                p, v, kp, kd = struct.unpack('>HHHH', bytes(msg.data))
                m.cmd = (R.f16(p, -R.P_MAX, R.P_MAX), R.f16(v, -V, V), R.f16(kp, 0, KP), R.f16(kd, 0, KD), R.f16(mid16, -T, T))
            elif typ == 3:
                m.enabled = True
            elif typ == 4:
                m.enabled = False
            elif typ == 6:
                m.err += m.p          # the zero moves with the reading
                m.p = 0.0
            elif typ == 0x12:
                index, _, value = struct.unpack('<HHI', bytes(msg.data))
                if index in m.params:
                    m.params[index] = value
            pos = m.p + random.gauss(0, self.noise)
            data = struct.pack('>HHHH', R.u16(pos, -R.P_MAX, R.P_MAX), R.u16(m.v, -V, V),
                               R.u16(m.tau, -T, T), int(m.temp * 10))
            fid = (2 << 24) | ((R.MODE_RUN if m.enabled else 0) << 22) | (cid << 8) | R.HOST
            self.out.append(can.Message(arbitration_id=fid, data=data, is_extended_id=True))

    def recv(self, timeout=None):
        with self.lock:
            return self.out.pop(0) if self.out else None

    def shutdown(self):
        pass


def _tests():
    import arm
    jm = arm.load_map()
    kp, kd = {'RS04': 300.0, 'RS02': 60.0, 'RS00': 40.0}, {'RS04': 4.0, 'RS02': 1.0, 'RS00': 0.5}
    g = arm.gravity({j: 0.0 for j in arm.JOINTS})

    def rig():
        bus = SimBus(jm, 0.0)
        return bus, {j: R.Motor(bus, v['id'], v['model']) for j, v in jm.items()}

    def sender(ms):
        def send():
            for j, m in ms.items():
                m.mit(0.0, 0.0, kp[m.model], kd[m.model], g[j] / jm[j]['sign'])
        return send

    def refuses(f, bus):
        try:
            f()
        except R.MotorError as e:
            assert not any(s.enabled for s in bus.m.values()), 'refused, but a motor is enabled'
            return str(e)
        raise AssertionError('did not refuse')

    def spin(send, seconds):
        t = time.time()
        while time.time() - t < seconds:
            send()

    def slow_enter(seconds, then='\n'):              # stands in for a person taking their time
        class In:
            def readline(self):
                time.sleep(seconds)
                return then
        return In()

    def t_unset():
        bus, ms = rig()
        for m in ms.values():
            refuses(m.enable, bus)

    def t_one_bad():
        for bad in (0, 1999, 20000, None):            # off, nearly right, 1 s, no such parameter
            bus, ms = rig()
            sim = bus.m[6]

            class Stuck(dict):
                def __setitem__(self, k, v):
                    pass
            sim.params = Stuck({} if bad is None else {R.CAN_TIMEOUT: bad})
            if bad is None:
                sim.params = type('P', (Stuck,), {'__missing__': lambda s, k: 0})()
            assert 'motor 6' in refuses(lambda: R.enable_all(ms.values()), bus)

    def t_silent():
        bus, ms = rig()
        del bus.m[4]
        refuses(lambda: R.enable_all(ms.values()), bus)

    def t_enable():
        bus, ms = rig()
        R.enable_all(ms.values())
        assert all(s.enabled and s.params[R.CAN_TIMEOUT] == 2000 for s in bus.m.values())

    def t_stall():
        bus, ms = rig()
        send = sender(ms)
        R.enable_all(ms.values())
        spin(send, 0.3)
        j2 = bus.m[2]
        p = j2.p
        assert abs(p) < 0.02, p
        time.sleep(0.5)
        send()
        assert not any(s.enabled for s in bus.m.values()), 'still driving after a 500 ms stall'
        assert abs(j2.p - p) > 0.3, f'the arm did not fall: {j2.p - p}'
        send()
        assert not j2.enabled, 'commands alone restarted it'
        try:
            ms['J2_sho_pitch'].check()
        except R.MotorError:
            return
        raise AssertionError('check() missed a stopped motor')

    def t_prompt(keep=False):
        bus, ms = rig()
        send = sender(ms)
        R.enable_all(ms.values())
        spin(send, 0.3)
        old, sys.stdin = sys.stdin, slow_enter(0.6)
        try:
            assert R.ask('  (waiting 0.6 s) ', send, list(ms.values()), keep) == ''
        finally:
            sys.stdin = old
        print()
        assert all(s.enabled for s in bus.m.values()), 'went limp at the prompt'
        assert abs(bus.m[2].p) < 0.02, bus.m[2].p

    def t_prompt_stopped():                           # a motor that stops while the operator is reading
        bus, ms = rig()
        send = sender(ms)
        R.enable_all(ms.values())
        n = [0]

        def breaks():
            n[0] += 1
            if n[0] == 5:
                bus.m[4].enabled = False
            send()
        old, sys.stdin = sys.stdin, slow_enter(0.6)
        try:
            R.ask('  (motor 4 stops) ', breaks, list(ms.values()))
        except R.MotorError as e:
            assert 'motor 4' in str(e)
            print()
        else:
            raise AssertionError('the prompt hid a stopped motor')
        finally:
            sys.stdin = old
            time.sleep(0.7)                           # let the abandoned read finish

    def t_release():
        bus, ms = rig()
        send = sender(ms)
        R.enable_all(ms.values())
        real = signal.getsignal(signal.SIGINT)
        threading.Timer(0.2, lambda: os.kill(os.getpid(), signal.SIGINT)).start()
        seen = []

        def watch():
            send()
            seen.append(all(s.enabled for s in bus.m.values()))
        old, sys.stdin = sys.stdin, slow_enter(0.6)
        t = time.time()
        try:
            R.release(list(ms.values()), watch)
        finally:
            sys.stdin = old
            signal.signal(signal.SIGINT, real)
        assert time.time() - t > 0.5 and all(seen), 'Ctrl-C at the release prompt let go'
        assert not any(s.enabled for s in bus.m.values()), 'not released after Enter'

    for name, f in (('timeout unset: enable() refuses', t_unset),
                    ('one wrong or missing timeout: nothing is enabled', t_one_bad),
                    ('one silent motor: nothing is enabled', t_silent),
                    ('timeout set and read back: enables', t_enable),
                    ('stalled sender: motors go limp and stay limp', t_stall),
                    ('prompt longer than the timeout: still holding', t_prompt),
                    ('a motor stops during a prompt: the prompt fails', t_prompt_stopped),
                    ('Ctrl-C at the release prompt: holds until Enter', t_release)):
        f()
        print('ok  ', name)


if __name__ == '__main__':
    import signal
    import sys
    _tests()
