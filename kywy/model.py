"""kywy: a kiwi-bird biped desk robot. Forked from an earlier blue-footed-booby concept (see README). Parametric geometry and kinematics.

One dict of dimensions (P), one joint table (JOINTS), a pose -> list of
(trimesh, colour) parts. Units: mm, z up, x forward, y left. Sole at z = 0.

Run: uv run --with numpy --with trimesh --with manifold3d --with matplotlib --with pillow python render.py
"""
import math
import numpy as np
import trimesh
from trimesh.transformations import rotation_matrix, translation_matrix

# --- pilot light palette (muni-shop src/styles/tokens.css) + booby blue ---
WARM_BLACK = "#1a140e"
WARM_BLACK_HI = "#2a2119"     # second black for joints so they read
WARM_PAPER = "#e8e1d2"
ORANGE = "#ff6a00"            # the one accent: the pilot light on the chest
LEGS = "#e8e1d2"              # paper feet: the shell colour, top and bottom
BILL = "#1a140e"              # the long warm-black bill: the signature; its tip glows orange
EYE = "#1a140e"

# --- dimensions (all mm) ---
P = dict(
    foot_len=70, foot_w=56, foot_t=8,      # four fat toes, splayed
    ankle_h=19,                            # sole to ankle axis
    shin=46, thigh=48,                     # short stout legs: the thigh hides in the fluff
    hip_y=34,                              # hip pitch axis lateral offset from centre
    hip_stack=34,                          # hip pitch axis to body attach (roll + yaw servos)
    body_rx=110, body_ry=82, body_rz=89,   # body ellipsoid radii (x1.2 for nogn mini, Cam 2026-12-16)
    body_tilt=-8,                          # egg body, nose slightly down, deg
    neck_len=16, head_r=38, bill_len=105, bill_r=6.5,
    wing_len=110, wing_w=44, wing_t=9,
    servo=(40.0, 20.1, 36.0),              # LX-225 proxy: 40 x 20.14 x 51.1 mm case per resellers (SPEC.md); boxes are visual stand-ins
)

# joints: name -> (parent frame, axis in parent frame); angles in deg
# legs: hip_yaw (z), hip_roll (x), hip_pitch (y), knee (y), ankle (y)
JOINTS = [f"{s}_{j}" for s in ("l", "r") for j in ("hip_yaw", "hip_roll", "hip_pitch", "knee", "ankle")] + [
    "neck_pitch", "head_pitch", "head_yaw"]   # 13 servos; no wings (kiwi wings are vestigial)

STAND = {f"{s}_{j}": v for s in ("l", "r") for j, v in (("hip_pitch", 25), ("knee", -50), ("ankle", 25))}


def _rot(deg, axis, about=(0, 0, 0)):
    return rotation_matrix(math.radians(deg), axis, about)


def _tr(v):
    return translation_matrix(v)


def ellipsoid(rx, ry, rz, sub=3):
    m = trimesh.creation.icosphere(subdivisions=sub, radius=1.0)
    m.apply_scale([rx, ry, rz])
    return m


def rbox(ext, r=4):
    """Rounded box: a box with its edges rounded by a Minkowski-ish capsule hull."""
    ex = np.array(ext, float) - 2 * r
    pts = []
    s = trimesh.creation.icosphere(subdivisions=1, radius=r).vertices
    for cx in (-1, 1):
        for cy in (-1, 1):
            for cz in (-1, 1):
                pts.append(s + np.array([cx, cy, cz]) * ex / 2)
    return trimesh.convex.convex_hull(np.vstack(pts))


def capsule(a, b, r):
    a, b = np.asarray(a, float), np.asarray(b, float)
    pts = []
    s = trimesh.creation.icosphere(subdivisions=2, radius=r).vertices
    return trimesh.convex.convex_hull(np.vstack([s + a, s + b]))


def foot_mesh():
    """Webbed foot: three splayed toes hulled into a paddle, flat sole."""
    L, W, T = P["foot_len"], P["foot_w"], P["foot_t"]
    pts = []
    ring = trimesh.creation.icosphere(subdivisions=1, radius=T / 2).vertices
    heel = np.array([-L * 0.22, 0, T / 2])
    toes = []
    for ang in (-30, 0, 30, 180):
        ln = L * (0.75 if ang != 180 else 0.3)
        tip = np.array([ln * math.cos(math.radians(ang)), ln * math.sin(math.radians(ang)), T / 2])
        toes.append(capsule([0, 0, T / 2], tip, T / 2 + 2))
    return trimesh.util.concatenate(toes)


def leg_parts(side, q):
    """Return [(mesh, colour)] for one leg in body frame (hip attach origin)."""
    sy = 1 if side == "l" else -1
    g = lambda j: q.get(f"{side}_{j}", 0.0)
    sv = P["servo"]
    parts = []
    T = _tr([0, sy * P["hip_y"], 0])
    T = T @ _rot(g("hip_yaw"), [0, 0, 1])
    parts.append((rbox([sv[1] + 4, sv[1] + 4, 22], 6), WARM_BLACK_HI, T @ _tr([0, 0, -11])))       # yaw servo
    T = T @ _tr([0, 0, -P["hip_stack"] * 0.55]) @ _rot(sy * g("hip_roll"), [1, 0, 0])
    parts.append((rbox([sv[0] * 0.75, sv[1], sv[2] * 0.7], 6), WARM_BLACK_HI, T @ _tr([0, 0, -6])))   # roll servo
    T = T @ _tr([0, 0, -P["hip_stack"] * 0.45]) @ _rot(g("hip_pitch"), [0, 1, 0])
    parts.append((rbox([sv[2], sv[1] + 6, sv[2]], 8), WARM_BLACK, T))                                 # hip pitch servo
    parts.append((capsule([0, 0, -6], [0, 0, -P["thigh"] + 6], 17), WARM_BLACK, T))                  # thigh shell
    T = T @ _tr([0, 0, -P["thigh"]]) @ _rot(g("knee"), [0, 1, 0])
    parts.append((rbox([sv[2] - 4, sv[1] + 4, sv[2] - 4], 8), WARM_BLACK_HI, T))                      # knee servo
    parts.append((capsule([0, 0, -10], [0, 0, -P["shin"] + 4], 8), WARM_BLACK_HI, T))           # bare shank: mechanics shown
    T = T @ _tr([0, 0, -P["shin"]]) @ _rot(g("ankle"), [0, 1, 0])
    parts.append((rbox([sv[2] * 0.8, sv[1], sv[2] * 0.75], 7), WARM_BLACK_HI, T @ _tr([0, 0, 2])))   # ankle servo, exposed
    parts.append((foot_mesh(), LEGS, T @ _tr([0, 0, -P["ankle_h"]]) @ _rot(sy * -6, [0, 0, 1])))
    return parts


def body_frame(q):
    """Body frame in world: hip-attach origin placed so the stance feet sit on z = 0."""
    # forward kinematics of the left leg in body frame, sole point
    T = _tr([0, P["hip_y"], 0]) @ _rot(q.get("l_hip_yaw", 0), [0, 0, 1]) @ _tr([0, 0, -P["hip_stack"] * 0.55]) \
        @ _rot(q.get("l_hip_roll", 0), [1, 0, 0]) @ _tr([0, 0, -P["hip_stack"] * 0.45]) @ _rot(q.get("l_hip_pitch", 0), [0, 1, 0]) \
        @ _tr([0, 0, -P["thigh"]]) @ _rot(q.get("l_knee", 0), [0, 1, 0]) @ _tr([0, 0, -P["shin"]]) @ _rot(q.get("l_ankle", 0), [0, 1, 0]) \
        @ _tr([0, 0, -P["ankle_h"]])
    Tr = _tr([0, -P["hip_y"], 0]) @ _rot(q.get("r_hip_yaw", 0), [0, 0, 1]) @ _tr([0, 0, -P["hip_stack"] * 0.55]) \
        @ _rot(-q.get("r_hip_roll", 0), [1, 0, 0]) @ _tr([0, 0, -P["hip_stack"] * 0.45]) @ _rot(q.get("r_hip_pitch", 0), [0, 1, 0]) \
        @ _tr([0, 0, -P["thigh"]]) @ _rot(q.get("r_knee", 0), [0, 1, 0]) @ _tr([0, 0, -P["shin"]]) @ _rot(q.get("r_ankle", 0), [0, 1, 0]) \
        @ _tr([0, 0, -P["ankle_h"]])
    # stand on the lower foot, sole flat: the whole bird leans over it (no ankle roll; the lean is the waddle)
    lo, y0 = (T, P["hip_y"]) if T[2, 3] <= Tr[2, 3] + 0.5 else (Tr, -P["hip_y"])
    if abs(T[2, 3] - Tr[2, 3]) < 0.5 and abs(q.get("l_hip_roll", 0)) < 1e-9:
        lo, y0 = T, P["hip_y"]
    return _tr([0, y0, 0]) @ np.linalg.inv(lo)


# packaging inside the egg, body frame (x fwd, z up, origin = egg centre); sizes in mm
# boxes are envelopes for the parts named in README "electronics", not their CAD
INTERNALS = {   # packing.py layout at egg x1.2: nogn mini (100 x 79) stacked on nerv LV (<= 110 x 46)
    "hart mini (84x88x37)": ((88, 84, 37), (-11, 0, 24), "#8c7d69"),
    "nerv base (LV)": ((110, 46, 8), (-28, 0, -21), "#6b5a44"),
    "nogn mini (RK1 8 GB)": ((100, 79, 22), (-28, 0, -6), "#5c5043"),
    "neck pitch servo": ((40, 20, 51), (58, 0, 19), "#2a2119"),
    "speaker": ((28, 28, 8), (-48, 0, 51), "#5c5043"),
}
LABEL_AT = {}

GLOW = []   # world-space bill points of the last lit parts() call, for the renderer's halo


def parts(q=None, lit=False, explode=0.0, internals=False):
    """All parts posed, as [(trimesh, colour)] in world frame."""
    q = {**STAND, **(q or {})}
    W = body_frame(q)
    out = []
    for side in ("l", "r"):
        for m, c, T in leg_parts(side, q):
            out.append((m.copy().apply_transform(W @ T), c))
    B = W @ _tr([4, 0, P["body_rz"] * 0.34]) @ _rot(-P["body_tilt"], [0, 1, 0])   # body centre, nose up
    # the egg: one shell split by a tilted seam, warm paper cap over a warm black belly
    egg = ellipsoid(P["body_rx"], P["body_ry"], P["body_rz"], 4).apply_transform(_tr([-8, 0, 0]))
    seam_n = np.array([math.sin(math.radians(-14)), 0, math.cos(math.radians(-14))])
    cap = egg.slice_plane([0, 0, -6], seam_n)
    belly = egg.slice_plane([0, 0, -6], -seam_n)
    out.append((cap.apply_transform(B @ _tr([0, 0, explode])), WARM_PAPER))
    if internals:   # the belly drawn as a thin rim only, so the insides show
        rim = belly.slice_plane([0, 0, -18], -seam_n)
        out.append((rim.apply_transform(B), WARM_BLACK))
        for name, (ext, at, col) in INTERNALS.items():
            out.append((rbox(ext, 2.5).apply_transform(B @ _tr(at)), col))
    else:
        out.append((belly.apply_transform(B), WARM_BLACK))
    LABEL_AT.clear()
    LABEL_AT.update({k: (B @ np.r_[v[1], 1])[:3] for k, v in INTERNALS.items()})
    LABEL_AT["shell cap (ASA)"] = (B @ np.r_[-10, 0, P["body_rz"] * 0.8 + explode, 1])[:3]
    
    # head: a short neck pitch joint buried at the front of the egg, head yaw on it; the bill is the signature
    N = B @ _tr([P["body_rx"] * 0.62, 0, P["body_rz"] * 0.38]) @ _rot(q.get("neck_pitch", 0), [0, 1, 0])
    H = N @ _tr([10, 0, P["neck_len"]]) @ _rot(-P["body_tilt"], [0, 1, 0]) @ _rot(q.get("head_yaw", 0), [0, 0, 1]) @ _rot(q.get("head_pitch", 0), [0, 1, 0])
    out.append((ellipsoid(P["head_r"] * 1.1, P["head_r"] * 0.95, P["head_r"] * 0.92, 4).apply_transform(H), WARM_PAPER))
    # bill: a gentle downward arc of capsules, tapering
    pts, n = [], 10
    for i in range(n + 1):
        t = i / n
        ang = math.radians(-18 - 22 * t)
        pts.append(np.array([P["head_r"] * 0.9 + P["bill_len"] * t * math.cos(math.radians(-25 - 10 * t)), 0, -4 + P["bill_len"] * t * math.sin(math.radians(-25 - 10 * t))]))
    for i in range(n):
        r = P["bill_r"] * (1 - 0.55 * i / n)
        if lit:   # the bill is a light pipe: dark when off, glowing along its length when on, brightest at the tip
            col = "glow:" + ("#ff6a00" if i >= n - 2 else ("#ff8a2e" if i >= n // 2 else "#ffb066"))
        else:
            col = ORANGE if i == n - 1 else BILL   # off: the tip alone is the pilot light
        out.append((capsule(pts[i], pts[i + 1], r).apply_transform(H), col))
    GLOW.clear()
    if lit:
        GLOW.extend([(H @ np.r_[p, 1])[:3] for p in pts])
    for sy in (1, -1):   # small bright eyes, set forward
        out.append((ellipsoid(7, 3.5, 7.5, 2).apply_transform(H @ _tr([20, sy * 31.5, 9])), EYE))
        out.append((ellipsoid(2.6, 1.6, 2.6, 1).apply_transform(H @ _tr([23, sy * 34.5, 12])), WARM_PAPER))
    return out


def height(q=None):
    zs = np.vstack([m.vertices for m, _ in parts(q)])[:, 2]
    return zs.max() - zs.min()


# --- the signature move: the probe. bill down to tap the desk twice, look up, waddle-wiggle ---
PROBE = [
    (0.0, {}),
    (0.5, {"neck_pitch": 50, "head_pitch": 30}),                              # bill tip to the desk
    (0.7, {"neck_pitch": 30, "head_pitch": 18}),
    (0.9, {"neck_pitch": 50, "head_pitch": 30}),                              # tap tap
    (1.5, {"neck_pitch": -10, "head_pitch": -20, "head_yaw": 25}),            # look up at you
    (2.1, {"head_yaw": 0, "l_hip_roll": 6, "r_hip_roll": 6}),                 # waddle wiggle
    (2.5, {"l_hip_roll": -6, "r_hip_roll": -6}),
    (3.0, {}),
]
PROBE_POSE = {**STAND, **PROBE[1][1]}
DANCE_POSE = PROBE_POSE
