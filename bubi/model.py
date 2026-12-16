"""bubi: parametric geometry and kinematics.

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
BOOBY_BLUE = "#3aa6d0"        # feet and shanks: the signature
BILL = "#6f8597"              # slate bill, a quiet grey-blue
EYE = "#1a140e"

# --- dimensions (all mm) ---
P = dict(
    foot_len=78, foot_w=52, foot_t=7,      # big flat webbed foot, the joke and the support polygon
    ankle_h=19,                            # sole to ankle axis
    shin=60, thigh=62,                     # knee-to-ankle, hip-to-knee
    hip_y=34,                              # hip pitch axis lateral offset from centre
    hip_stack=34,                          # hip pitch axis to body attach (roll + yaw servos)
    body_rx=70, body_ry=54, body_rz=62,    # body ellipsoid radii
    body_tilt=18,                          # body nose-up tilt, deg
    neck_len=40, head_r=30, bill_len=64, bill_r=14,
    wing_len=110, wing_w=44, wing_t=9,
    servo=(40.0, 20.1, 36.0),              # LX-225 proxy: 40 x 20.14 x 51.1 mm case per resellers (SPEC.md); boxes are visual stand-ins
)

# joints: name -> (parent frame, axis in parent frame); angles in deg
# legs: hip_yaw (z), hip_roll (x), hip_pitch (y), knee (y), ankle (y)
JOINTS = [f"{s}_{j}" for s in ("l", "r") for j in ("hip_yaw", "hip_roll", "hip_pitch", "knee", "ankle")] + [
    "neck_pitch", "head_pitch", "head_yaw", "l_wing", "r_wing"]

STAND = {f"{s}_{j}": v for s in ("l", "r") for j, v in (("hip_pitch", 22), ("knee", -44), ("ankle", 22))}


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
    for ang in (-28, 0, 28):
        tip = heel + np.array([L * math.cos(math.radians(ang)) * 0.95, W * 0.42 * ang / 28, 0])
        pts += [ring + heel, ring + tip]
    m = trimesh.convex.convex_hull(np.vstack(pts))
    return m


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
    parts.append((capsule([0, 0, -6], [0, 0, -P["thigh"] + 6], 15), WARM_BLACK, T))                  # thigh shell
    T = T @ _tr([0, 0, -P["thigh"]]) @ _rot(g("knee"), [0, 1, 0])
    parts.append((rbox([sv[2] - 4, sv[1] + 4, sv[2] - 4], 8), WARM_BLACK_HI, T))                      # knee servo
    parts.append((capsule([0, 0, -10], [0, 0, -P["shin"] + 4], 9), BOOBY_BLUE, T))                    # blue shank
    T = T @ _tr([0, 0, -P["shin"]]) @ _rot(g("ankle"), [0, 1, 0])
    parts.append((rbox([sv[2] * 0.8, sv[1], sv[2] * 0.75], 7), BOOBY_BLUE, T @ _tr([0, 0, 2])))        # ankle servo in blue boot
    parts.append((foot_mesh(), BOOBY_BLUE, T @ _tr([0, 0, -P["ankle_h"]]) @ _rot(sy * -6, [0, 0, 1])))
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


def parts(q=None):
    """All parts posed, as [(trimesh, colour)] in world frame."""
    q = {**STAND, **(q or {})}
    W = body_frame(q)
    out = []
    for side in ("l", "r"):
        for m, c, T in leg_parts(side, q):
            out.append((m.copy().apply_transform(W @ T), c))
    B = W @ _tr([4, 0, P["body_rz"] * 0.62]) @ _rot(-P["body_tilt"], [0, 1, 0])   # body centre, nose up
    out.append((ellipsoid(P["body_rx"], P["body_ry"], P["body_rz"]).apply_transform(B), WARM_PAPER))
    # warm-black back mantle: a flattened shell over the back half
    # tail wedge
    tail = trimesh.convex.convex_hull(np.array([[-60, -26, 8], [-60, 26, 8], [-60, 0, 22], [-112, -16, -6], [-112, 16, -6], [-108, 0, 2]], float))
    out.append((tail.apply_transform(B), WARM_BLACK))
    # pilot light: the one orange accent, on the chest
    out.append((ellipsoid(6, 6, 6, 2).apply_transform(B @ _tr([P["body_rx"] * 0.86, 0, 26])), ORANGE))
    # wings: pivot at the shoulder, axis along x; spread lifts them up and out
    for s, sy in (("l", 1), ("r", -1)):
        a = q.get(f"{s}_wing", 0.0)
        Tw = B @ _tr([6, sy * (P["body_ry"] - 4), 30]) @ _rot(sy * a, [1, 0, 0]) @ _rot(-12, [0, 1, 0])
        wing = ellipsoid(P["wing_len"] / 2, P["wing_t"] / 2, P["wing_w"] / 2).apply_transform(_tr([-P["wing_len"] / 2 + 10, sy * 5, -P["wing_w"] / 2 + 6]))
        out.append((wing.apply_transform(Tw), WARM_BLACK))
    # neck and head: neck pitch at the front-top of the body, head pitch at the neck tip, head yaw above it
    N = B @ _tr([P["body_rx"] * 0.55, 0, P["body_rz"] * 0.62]) @ _rot(q.get("neck_pitch", 0), [0, 1, 0])
    out.append((rbox([30, 26, 26], 9).apply_transform(N), WARM_BLACK_HI))
    out.append((capsule([0, 0, -10], [8, 0, P["neck_len"]], 19).apply_transform(N), WARM_PAPER))
    H = N @ _tr([8, 0, P["neck_len"]]) @ _rot(P["body_tilt"], [0, 1, 0]) @ _rot(q.get("head_yaw", 0), [0, 0, 1]) @ _rot(q.get("head_pitch", 0), [0, 1, 0])
    out.append((ellipsoid(P["head_r"] * 1.15, P["head_r"] * 0.95, P["head_r"]).apply_transform(H @ _tr([4, 0, 18])), WARM_PAPER))
    bill = trimesh.creation.cone(radius=P["bill_r"], height=P["bill_len"], sections=40)
    bill.apply_transform(_rot(90, [0, 1, 0])).apply_scale([1, 1, 0.8])
    out.append((bill.apply_transform(H @ _tr([26, 0, 12]) @ _rot(8, [0, 1, 0])), BILL))
    for sy in (1, -1):   # eyes: dark discs with a paper glint
        out.append((ellipsoid(7, 3, 7, 2).apply_transform(H @ _tr([22, sy * 24, 26])), EYE))
        out.append((ellipsoid(2.2, 1.5, 2.2, 1).apply_transform(H @ _tr([25, sy * 26.5, 29])), WARM_PAPER))
    return out


def height(q=None):
    zs = np.vstack([m.vertices for m, _ in parts(q)])[:, 2]
    return zs.max() - zs.min()


# --- the dance: booby courtship, joint space keyframes (t in s, angles in deg) ---
DANCE = [
    # t,   pose (deltas on STAND)
    (0.0, {}),
    (0.6, {"neck_pitch": -40, "head_pitch": -55, "l_wing": 55, "r_wing": 55}),                 # sky-point: bill up, wings up
    (1.2, {"neck_pitch": -40, "head_pitch": -55, "l_wing": 55, "r_wing": 55,
           "l_hip_roll": 8, "r_hip_roll": -8}),                                               # shift weight onto the right foot
    (1.8, {"neck_pitch": -40, "head_pitch": -55, "l_wing": 55, "r_wing": 55, "l_hip_roll": 8, "r_hip_roll": -8,
           "l_hip_pitch": 62, "l_knee": -98, "l_ankle": 30}),                                 # high-step: left foot up and shown
    (2.4, {"neck_pitch": -40, "head_pitch": -55, "l_wing": 55, "r_wing": 55}),                 # down, centre
    (3.0, {"neck_pitch": -40, "head_pitch": -55, "l_wing": 55, "r_wing": 55, "l_hip_roll": -8, "r_hip_roll": 8}),
    (3.6, {"neck_pitch": -40, "head_pitch": -55, "l_wing": 55, "r_wing": 55, "l_hip_roll": -8, "r_hip_roll": 8,
           "r_hip_pitch": 62, "r_knee": -98, "r_ankle": 30}),                                 # right foot up
    (4.2, {"neck_pitch": -40, "head_pitch": -55, "l_wing": 55, "r_wing": 55}),
    (5.0, {}),
]

DANCE_POSE = {**STAND, **DANCE[3][1]}
for k in ("l_hip_pitch", "l_knee", "l_ankle"):
    DANCE_POSE[k] = DANCE[3][1][k]
