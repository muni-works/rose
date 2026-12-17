"""kywy joint torque sizing against the Hiwonder LX-225. Quasi-static, planar, with a dynamic factor.

Everything here is modelled. LX-225 torque is a reseller figure (25 kg.cm at 7.4 V, not stated whether
stall); continuous is ASSUMED at 1/3 of that, a common bus-servo rule of thumb, until Hiwonder's own
page or a bench test says otherwise. Run: python3 sizing.py
"""
import math

G = 9.81
KGCM = 0.0980665                      # N.m per kg.cm

# --- servo (README: reseller figures, unconfirmed on hiwonder.com) ---
LX225_PEAK = 25 * KGCM                # 2.45 N.m at 7.4 V
LX225_CONT = LX225_PEAK / 3           # ASSUMED continuous
# kywy runs at 7.2 V nominal (hart mini 2S); torque scales ~ with voltage
V_SCALE = 7.2 / 7.4

# --- mass budget, g (E unless noted) ---
MASS = {
    "13x LX-225 (63 g each, reseller)": 13 * 63,
    "hart mini pack, print-ready case (E)": 280,
    "nerv LV + nogn mini (RK1) + heatsink": 170,
    "egg shells, ASA 2.5 mm, egg x1.2": 275,
    "head shell + bill": 55,
    "leg brackets, links, PETG": 120,
    "feet, TPU": 40,
    "wiring, fasteners, speaker, LED": 80,
}
M = sum(MASS.values()) / 1000
M_LEG = (5 * 63 + 60 + 20) / 1000      # one leg below the hip yaw: servos + brackets + foot
M_UPPER = M - 2 * M_LEG

# --- geometry, mm (model.py P and STAND) ---
THIGH, SHIN, HIP_Y = 48, 46, 34
HIP, KNEE = math.radians(25), math.radians(50)   # stand: hip pitch 25, knee -50, ankle 25

DYN = 2.0                              # dynamic factor for walking / the probe / small pushes


def row(name, tau, note):
    t = tau * DYN
    cont, peak = LX225_CONT * V_SCALE, LX225_PEAK * V_SCALE
    print(f"{name:<34} {tau:5.2f} {t:5.2f}  {t / cont * 100:5.0f}%  {t / peak * 100:4.0f}%   {note}")
    return t / peak


print(f"mass {M:.2f} kg (upper body {M_UPPER:.2f}, each leg {M_LEG:.2f})")
print(f"LX-225 at 7.2 V: peak {LX225_PEAK * V_SCALE:.2f} N.m, continuous (assumed) {LX225_CONT * V_SCALE:.2f} N.m\n")
print(f"{'case':<34} {'stat':>5} {'x' + str(DYN):>5}  {'%cont':>5} {'%peak':>5}")
W = M * G
r = []
# double support: each leg carries half; knee lever = horizontal offset of the knee from the ankle-CoM line
r.append(row("knee, double support", W / 2 * SHIN * math.sin(HIP) / 1000, "half weight per leg"))
r.append(row("knee, single support", (W - M_LEG * G) * SHIN * math.sin(HIP) / 1000, "whole body on one leg"))
r.append(row("ankle pitch, single support", (W - M_LEG * G) * 0.012, "CoM within 12 mm of ankle (E)"))
r.append(row("hip roll, weight shift", (M_UPPER * G) * HIP_Y / 1000, "upper body 34 mm off the stance hip"))
r.append(row("hip pitch, swing leg held out", M_LEG * G * (THIGH + SHIN) / 2 / 1000, "leg straight out, worst case"))
r.append(row("knee, crouch to probe (60 mm low)", W / 2 * 0.040, "knee 40 mm off the load line (E)"))
r.append(row("neck pitch, head + bill out", 0.12 * G * 0.075, "120 g head at 75 mm (E)"))
worst = max(r)
print(f"\nbinding: {worst * 100:.0f}% of peak with x{DYN} dynamics. "
      + ("LX-225 is adequate everywhere." if worst < 0.6 else "LX-225 is marginal: see README."))
