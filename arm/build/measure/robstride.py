"""Minimal RobStride private-protocol driver (CAN 2.0, 29-bit IDs, 1 Mbit/s) over python-can.

Constants are from the RS00/RS02/RS04 user manuals in ~/Developer/robstride_assets
(communication types 1-4, 6, 17, 18). MIT-style operation control only: one frame carries
position, velocity, kp, kd and feed-forward torque; every command returns a type-2 feedback frame.

Every motor's CAN timeout must be set and read back before it is enabled (../../../mini/arm/build/MOTOR-TIMEOUT.md). Use
enable_all(); enable() refuses on its own if the timeout isn't right. Once enabled, a motor needs a frame
at least every TIMEOUT_MS or it goes limp, so never call input() or a long sleep: use ask() and move().

Any python-can interface works. On macOS the simplest is a candleLight / gs_usb adapter
(interface='gs_usb'); an slcan adapter is interface='slcan', channel='/dev/tty.usbmodem...'.
"""
import math
import os
import queue
import struct
import sys
import threading
import time

import can

# model: (torque range N.m, velocity range rad/s, kp max, kd max)
RANGE = {'RS04': (120.0, 15.0, 5000.0, 100.0), 'RS02': (17.0, 44.0, 500.0, 5.0),
         'RS00': (14.0, 33.0, 500.0, 5.0), 'EL05': (6.0, 50.0, 500.0, 5.0)}
P_MAX = 4 * math.pi
HOST = 0xFD
CAN_TIMEOUT = 0x7028       # uint32, 20000 = 1 s, 0 = off (the default). Lost at power-off
TIMEOUT_MS = 100
MODE_RUN = 2               # feedback bits 22-23: 0 reset (not driving), 1 calibration, 2 running


class MotorError(RuntimeError):
    pass


def u16(x, lo, hi):
    x = min(max(x, lo), hi)
    return int((x - lo) / (hi - lo) * 65535)


def f16(v, lo, hi):
    return lo + v / 65535 * (hi - lo)


class Motor:
    def __init__(self, bus, can_id, model):
        self.bus, self.id, self.model = bus, can_id, model
        self.T, self.V, self.KP, self.KD = RANGE[model]
        self.pos = self.vel = self.tau = self.temp = None
        self.fault = 0
        self.mode = None
        self.missed = 0            # commands in a row without a reply

    def _send(self, typ, mid16, data=bytes(8)):
        self.bus.send(can.Message(arbitration_id=(typ << 24) | (mid16 << 8) | self.id,
                                  data=data, is_extended_id=True))
        ok = self._recv()
        self.missed = 0 if ok else self.missed + 1
        return ok

    def _recv(self, timeout=0.02):
        end = time.time() + timeout
        while time.time() < end:
            m = self.bus.recv(timeout=max(end - time.time(), 0))
            if m is None:
                break
            typ = m.arbitration_id >> 24
            if typ == 2 and (m.arbitration_id >> 8) & 0xFF == self.id:
                p, v, t, tc = struct.unpack('>HHHH', bytes(m.data))
                self.pos = f16(p, -P_MAX, P_MAX)
                self.vel = f16(v, -self.V, self.V)
                self.tau = f16(t, -self.T, self.T)
                self.temp = tc / 10.0
                self.fault = (m.arbitration_id >> 16) & 0x3F
                self.mode = (m.arbitration_id >> 22) & 0x3
                return True
        return False

    def read_param(self, index):
        """A uint32 parameter (type 17), or None if the motor doesn't answer or reports a failed read."""
        self.bus.send(can.Message(arbitration_id=(0x11 << 24) | (HOST << 8) | self.id,
                                  data=struct.pack('<HHI', index, 0, 0), is_extended_id=True))
        end = time.time() + 0.05
        while time.time() < end:
            m = self.bus.recv(timeout=max(end - time.time(), 0))
            if m is None:
                break
            a, d = m.arbitration_id, bytes(m.data)
            if a >> 24 == 0x11 and (a >> 8) & 0xFF == self.id and len(d) == 8 and struct.unpack('<H', d[:2])[0] == index:
                return struct.unpack('<I', d[4:])[0] if (a >> 16) & 0xFF == 0 else None
        return None

    def write_param(self, index, value):
        """Write a uint32 parameter (type 18). The reply doesn't show the value: read it back."""
        return self._send(0x12, HOST, struct.pack('<HHI', index, 0, value))

    def set_timeout(self, ms=TIMEOUT_MS):
        self.write_param(CAN_TIMEOUT, ms * 20)

    def check_timeout(self, ms=TIMEOUT_MS):
        got = self.read_param(CAN_TIMEOUT)
        if ms <= 0 or got != ms * 20:
            raise MotorError(f'motor {self.id}: CAN timeout reads back {got}, not {ms * 20} ({ms} ms). Not enabling.')

    def enable(self, ms=TIMEOUT_MS):
        """Refuses unless the CAN timeout reads back as exactly ms. For several motors use enable_all()."""
        self.check_timeout(ms)
        return self._send(3, HOST)

    def check(self):
        """Raise if this enabled motor isn't driving. Call it after a command."""
        if self.fault:
            raise MotorError(f'motor {self.id}: fault 0x{self.fault:02x}')
        if self.missed >= 3:
            raise MotorError(f'motor {self.id}: not answering')
        if self.mode != MODE_RUN:
            raise MotorError(f'motor {self.id}: stopped driving (mode {self.mode}). Its CAN timeout may have fired')

    def move(self, pos, kp, kd, tau=0.0, speed=0.3):
        """Walk the position command from where the motor is to pos (rad) at speed (rad/s)."""
        p0, t0 = self.pos, time.time()
        while (d := speed * (time.time() - t0)) < abs(pos - p0):
            self.mit(p0 + math.copysign(d, pos - p0), 0.0, kp, kd, tau)
            self.check()
            time.sleep(0.002)
        self.mit(pos, 0.0, kp, kd, tau)

    def stop(self, clear_fault=False):
        return self._send(4, HOST, bytes([1 if clear_fault else 0]) + bytes(7))

    def set_zero(self):
        """Current position becomes mechanical zero (type 6). Motor must be stopped."""
        return self._send(6, HOST, bytes([1]) + bytes(7))

    def mit(self, pos, vel=0.0, kp=0.0, kd=0.0, tau=0.0):
        data = struct.pack('>HHHH', u16(pos, -P_MAX, P_MAX), u16(vel, -self.V, self.V),
                           u16(kp, 0, self.KP), u16(kd, 0, self.KD))
        return self._send(1, u16(tau, -self.T, self.T), data)

    def read(self):
        """Poll feedback without changing anything: a zero-gain, zero-torque command."""
        return self.mit(self.pos or 0.0)


def enable_all(motors, ms=TIMEOUT_MS):
    """Stop every motor, set and read back every timeout, read every position, and only then enable.

    Raises MotorError with nothing enabled if any motor fails. The arm must be on its rest."""
    motors = list(motors)
    for m in motors:
        m.stop()
        m.set_timeout(ms)
    for m in motors:
        m.check_timeout(ms)
        if not m.read():
            raise MotorError(f'motor {m.id}: no position. Not enabling.')
    try:
        for m in motors:
            if not m.enable(ms):
                raise MotorError(f'motor {m.id}: no answer to enable')
    except BaseException:
        stop_all(motors)
        raise


def stop_all(motors):
    for m in motors:
        try:
            m.stop()
        except Exception as e:     # one dead motor must not keep the rest from being stopped
            print(f'motor {m.id}: stop not sent ({e})')


def loud(msg):
    print('\a\n' + '!' * 78 + f'\n!!! {msg}\n' + '!' * 78, flush=True)


_reader = None


def _read_line(out):
    line = sys.stdin.readline()
    out.put(line.rstrip('\n') if line else None)


def ask(prompt, send, motors, keep=False):
    """input(), but send() keeps running until Enter. Returns the line typed.

    send() sends one command to every motor. A motor that stops driving raises MotorError.
    keep=True is for the release prompt: Ctrl-C, a closed stdin or a stopped motor is reported, and the
    motors that still drive are held until Enter."""
    global _reader
    if _reader is not None and not _reader.empty():
        _reader = None                       # typed before this prompt was shown: not an answer to it
    print(prompt, end='', flush=True)
    if _reader is None:                      # else a read from an abandoned prompt is still open: take over its line
        _reader = queue.Queue()
        threading.Thread(target=_read_line, args=(_reader,), daemon=True).start()
    told = set()
    while True:
        try:
            send()
            for m in motors:
                try:
                    m.check()
                except MotorError as e:
                    if not keep:
                        raise
                    if m.id not in told:
                        told.add(m.id)
                        loud(f'{e}. THIS JOINT IS NOT HELD. Support it.')
            try:
                line = _reader.get(timeout=0.002)
            except queue.Empty:
                continue
            if line is not None:
                _reader = None
                return line
            if not keep:
                raise EOFError('stdin closed')
            loud('stdin is closed, so Enter cannot be read. Still holding. Support the arm, then use the e-stop.')
        except KeyboardInterrupt:
            if not keep:
                raise
            print('\nstill holding: support the arm and press Enter', flush=True)


def release(motors, send, what='arm'):
    """Hold until someone confirms the load is supported, then stop every motor."""
    try:
        ask(f'{what} supported? Enter to release the motors ', send, motors, keep=True)
    except Exception as e:
        loud(f'cannot send to the motors ({e}). THE {what.upper()} IS NOT HELD.')
    finally:
        stop_all(motors)


def open_bus(interface='gs_usb', channel=0, bitrate=1_000_000):
    if os.environ.get('LYMB_SIM'):
        import sim_bus
        import arm
        return sim_bus.SimBus(arm.load_map())
    return can.Bus(interface=interface, channel=channel, bitrate=bitrate)
