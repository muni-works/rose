"""kywy prototype parts: printable STLs for a first build, from the same dimensions as model.py.

Run (from kywy/):
  uv run --with numpy --with trimesh --with manifold3d --with scipy --with matplotlib python fab.py
Writes fab/stl/*.stl, fab/parts.csv and renders/kywy-fab-plate.png.

Prototype intent: print it, put servos in it, find what's wrong. Every interface to the LX-225 uses
PLACEHOLDER dimensions (case 40 x 20.14 x 51.1 mm from resellers; horn and mounting-ear hole
patterns unknown) until Hiwonder's drawing is in hand. Check those before printing anything that
touches a servo (fab/README.md, blocker 1).
"""
import math
import os
import csv
import numpy as np
import trimesh
from manifold3d import Manifold, Mesh

import model

P = model.P
OUT = "fab/stl"
os.makedirs(OUT, exist_ok=True)

WALL = 2.5                 # shell wall, mm (ASA)
SEAM_TILT, SEAM_Z = -14, -6   # same seam as model.py
EGG_OX = -8                # egg centre offset in x (model.py)
MAG = (6.2, 3.2)           # 6 x 3 mm N52 disc magnet pocket (d, depth) with clearance
SERVO = (40.0, 20.14, 51.1)   # LX-225 case, resellers (PLACEHOLDER until Hiwonder drawing)
FIT = 0.4                  # print clearance per side
HORN_PCD, HORN_HOLE, HORN_BOSS = 14.0, 2.2, 8.0   # PLACEHOLDER horn pattern: 4x M2 on 14 mm PCD
SEG = 96


def ell(rx, ry, rz, at=(0, 0, 0)):
    return Manifold.sphere(1.0, SEG).scale([rx, ry, rz]).translate(list(at))


def box(ext, at=(0, 0, 0)):
    return Manifold.cube(list(ext), True).translate(list(at))


def cyl(h, r, at=(0, 0, 0), rot=(0, 0, 0), r2=None):
    return Manifold.cylinder(h, r, r if r2 is None else r2, 64, True).rotate(list(rot)).translate(list(at))


def halfspace(up=True):
    """Everything above (or below) the tilted seam plane, as a big rotated box."""
    b = box((600, 600, 600), (0, 0, 300 if up else -300))
    return b.rotate([0, SEAM_TILT, 0]).translate([0, 0, SEAM_Z])


def seam_point(x, y):
    """z of the seam plane at (x, y)."""
    return SEAM_Z - x * math.tan(math.radians(SEAM_TILT))


def egg_shell():
    rx, ry, rz = P["body_rx"], P["body_ry"], P["body_rz"]
    return ell(rx, ry, rz, (EGG_OX, 0, 0)) - ell(rx - WALL, ry - WALL, rz - WALL, (EGG_OX, 0, 0))


# magnet pads: four round pads on the inside of the wall, straddling the seam
PADS = [(EGG_OX + 60, 34), (EGG_OX + 60, -34), (EGG_OX - 60, 34), (EGG_OX - 60, -34)]


def pad_post(x, y, h):
    return cyl(h, 6.0, (x, y, seam_point(x, y)))


def egg_cap():
    rx, ry, rz = P["body_rx"], P["body_ry"], P["body_rz"]
    inner = ell(rx - WALL, ry - WALL, rz - WALL, (EGG_OX, 0, 0))
    m = egg_shell() ^ halfspace(True)
    for x, y in PADS:
        post = (pad_post(x, y, 16) ^ inner) ^ halfspace(True)
        m = m + post - cyl(MAG[1] * 2, MAG[0] / 2, (x, y, seam_point(x, y)))
    return m


def egg_belly():
    rx, ry, rz = P["body_rx"], P["body_ry"], P["body_rz"]
    inner = ell(rx - WALL, ry - WALL, rz - WALL, (EGG_OX, 0, 0))
    m = egg_shell() ^ halfspace(False)
    # alignment lip: a 1.6 mm band inside the wall, standing 4 mm proud of the seam
    lip = (ell(rx - WALL + 0.01, ry - WALL + 0.01, rz - WALL + 0.01, (EGG_OX, 0, 0))
           - ell(rx - WALL - 1.6, ry - WALL - 1.6, rz - WALL - 1.6, (EGG_OX, 0, 0)))
    band = halfspace(True) - halfspace(True).translate([0, 0, 4])
    m = m + (lip ^ band)
    for x, y in PADS:
        post = (pad_post(x, y, 16) ^ inner) ^ halfspace(False)
        m = m + post - cyl(MAG[1] * 2, MAG[0] / 2, (x, y, seam_point(x, y)))
    # leg openings under the hip yaw servos, USB-C slot at the back, vents along the back seam
    for sy in (1, -1):
        m = m - cyl(60, 19, (-4, sy * P["hip_y"], -rz))
    m = m - box((30, 13, 7), (EGG_OX - rx + 4, 0, -14))
    for k in range(-3, 4):
        m = m - box((20, 3.0, 10), (EGG_OX - rx + 6, k * 7.0, seam_point(EGG_OX - rx, 0) - 10))
    return m


def hip_frame():
    """The chassis: a 4 mm plate the hip yaw servos hang from, the pack sits on and the belly bolts to."""
    plate = box((110, 96, 4), (-4, 0, -22))
    for sy in (1, -1):   # hip yaw servo pockets, servo axis vertical
        plate = plate - box((SERVO[0] + 2 * FIT, SERVO[1] + 2 * FIT, 10), (-4, sy * P["hip_y"], -22))
        # PLACEHOLDER ear holes either side of each pocket (LX-225 ear pattern unknown)
        for sx in (-1, 1):
            plate = plate - cyl(10, 1.6, (-4 + sx * (SERVO[0] / 2 + 4), sy * P["hip_y"], -22))
    for x, y in ((45, 40), (45, -40), (-53, 40), (-53, -40)):   # M3 bosses up to the belly ribs
        plate = plate + cyl(10, 4.0, (x, y, -17)) - cyl(12, 1.3, (x, y, -17))
    return plate


def u_bracket():
    """A U that wraps a servo and bolts to the next servo's horn. Placeholder horn pattern."""
    W = SERVO[1] + 2 * FIT + 2 * 3.0       # inner width + two 3 mm cheeks
    base = box((28, W, 3.0), (0, 0, 0))
    cheeks = [box((28, 3.0, 36), (0, s * (W / 2 - 1.5), 18)) for s in (1, -1)]
    m = base + cheeks[0] + cheeks[1]
    for s in (1, -1):   # horn side and idler side bores on the cheeks
        m = m - cyl(10, HORN_BOSS / 2 + 0.5, (0, s * (W / 2 - 1.5), 26), (90, 0, 0))
        for a in range(4):
            ang = math.radians(45 + 90 * a)
            m = m - cyl(10, HORN_HOLE / 2, (HORN_PCD / 2 * math.cos(ang), s * (W / 2 - 1.5), 26 + HORN_PCD / 2 * math.sin(ang)), (90, 0, 0))
    for a in range(4):   # base: horn pattern for the next servo
        ang = math.radians(45 + 90 * a)
        m = m - cyl(6, HORN_HOLE / 2, (HORN_PCD / 2 * math.cos(ang), HORN_PCD / 2 * math.sin(ang), 0))
    return m - cyl(6, HORN_BOSS / 2 + 0.5, (0, 0, 0))


def link(length):
    """Thigh or shin: a servo cradle at one end, a horn plate at the other, joined by a ribbed spar."""
    cradle = box((SERVO[2] * 0.55, SERVO[1] + 2 * FIT + 6, SERVO[0] * 0.6), (0, 0, 0)) \
        - box((SERVO[2] * 0.55 + 1, SERVO[1] + 2 * FIT, SERVO[0] * 0.6 - 6), (0, 0, 3))
    spar = box((10, SERVO[1] + 2 * FIT + 6, length), (0, 0, -length / 2))
    horn = box((28, 3.0, 28), (0, (SERVO[1] + 2 * FIT) / 2 + 1.5, -length))
    m = cradle + spar + horn
    for a in range(4):
        ang = math.radians(45 + 90 * a)
        m = m - cyl(10, HORN_HOLE / 2, (HORN_PCD / 2 * math.cos(ang), 0, -length + HORN_PCD / 2 * math.sin(ang)), (90, 0, 0))
    return m - box((6, SERVO[1] + 2 * FIT - 4, length - 16), (0, 0, -length / 2))   # lighten


def foot():
    """Four toes in TPU, a horn plate rising from the heel."""
    L, T = P["foot_len"], P["foot_t"]
    m = cyl(T, 9, (0, 0, T / 2))
    for ang in (-30, 0, 30, 180):
        ln = L * (0.75 if ang != 180 else 0.3)
        a = math.radians(ang)
        tip = (ln * math.cos(a), ln * math.sin(a), T / 2)
        seg = Manifold.cylinder(ln, T / 2 + 2, T / 2 + 1, 32, False).rotate([0, 90, 0]).rotate([0, 0, ang]).translate([0, 0, T / 2])
        m = m + seg + Manifold.sphere(T / 2 + 1, 32).translate(list(tip))
    m = m - box((400, 400, 50), (0, 0, -25))   # flat sole
    post = box((24, 4, 26), (0, 0, T + 13))
    m = m + post
    for a in range(4):
        ang = math.radians(45 + 90 * a)
        m = m - cyl(10, HORN_HOLE / 2, (HORN_PCD / 2 * math.cos(ang), 0, T + 16 + HORN_PCD / 2 * math.sin(ang)), (90, 0, 0))
    return m


def head(front=True):
    r = P["head_r"]
    rx, ry, rz = r * 1.1, r * 0.95, r * 0.92
    shell = ell(rx, ry, rz) - ell(rx - 2.0, ry - 2.0, rz - 2.0)
    half = box((200, 200, 200), (100 if front else -100, 0, 0))
    m = shell ^ half
    if front:
        for sy in (1, -1):   # eye sockets for the black eye inserts
            m = m - cyl(8, 7.2, (20, sy * 30, 9), (90, 0, 0))
        m = m - cyl(20, P["bill_r"] + 0.3, (r * 0.9, 0, -4), (0, 90 - 25, 0))   # bill socket
    else:
        m = m - cyl(10, 9, (0, 0, -rz), (0, 0, 0))   # neck/yaw horn opening underneath
    return m


def bill():
    """The light pipe: a solid tapered arc, translucent. LED pocket at the root."""
    pts, n, m = [], 10, None
    for i in range(n + 1):
        t = i / n
        a = math.radians(-25 - 10 * t)
        pts.append(np.array([P["bill_len"] * t * math.cos(a), 0, P["bill_len"] * t * math.sin(a)]))
    for i in range(n):
        r0 = P["bill_r"] * (1 - 0.55 * i / n)
        r1 = P["bill_r"] * (1 - 0.55 * (i + 1) / n)
        d = pts[i + 1] - pts[i]
        L = float(np.linalg.norm(d))
        pitch = math.degrees(math.atan2(math.hypot(d[0], d[1]), d[2]))
        seg = Manifold.cylinder(L, r0, r1, 48, False).rotate([0, pitch, 0]).translate(list(pts[i]))
        seg = seg + Manifold.sphere(r1, 32).translate(list(pts[i + 1]))
        m = seg if m is None else m + seg
    m = m + Manifold.cylinder(10, P["bill_r"], P["bill_r"], 48, False).rotate([0, -90 - 25, 0])   # spigot into the head socket
    return m - cyl(12, 2.8, (-4, 0, 2), (0, 90 - 25, 0))   # 5 mm LED pocket


def eye():
    return cyl(4, 7.0, (0, 0, 2)) + Manifold.sphere(7.0, 48).scale([1, 1, 0.4]).translate([0, 0, 4])


PARTS = [  # name, builder, qty, material, colour note
    ("egg_cap", egg_cap, 1, "ASA", "warm paper, matte"),
    ("egg_belly", egg_belly, 1, "ASA", "warm black, matte"),
    ("hip_frame", hip_frame, 1, "PETG", "any, hidden"),
    ("u_bracket", u_bracket, 7, "PETG", "black"),
    ("link_thigh", lambda: link(P["thigh"]), 2, "PETG", "black"),
    ("link_shin", lambda: link(P["shin"]), 2, "PETG", "black"),
    ("foot", foot, 2, "TPU 95A", "warm paper"),
    ("head_front", lambda: head(True), 1, "ASA", "warm paper"),
    ("head_back", lambda: head(False), 1, "ASA", "warm paper"),
    ("bill", bill, 1, "PETG translucent (or clear SLA)", "clear, smoke-tinted skin later"),
    ("eye", eye, 2, "PLA/ASA", "warm black"),
]
DENS = {"ASA": 1.07, "PETG": 1.27, "TPU 95A": 1.21, "PLA/ASA": 1.07}
BED = 250


def to_trimesh(m):
    g = m.to_mesh()
    return trimesh.Trimesh(np.asarray(g.vert_properties)[:, :3], np.asarray(g.tri_verts), process=True)


if __name__ == "__main__":
    rows, meshes, ok_all = [], [], True
    for name, fn, qty, mat, note in PARTS:
        tm = to_trimesh(fn())
        ext = tm.bounding_box.extents
        fits = bool(np.all(np.sort(ext) <= BED))
        wt = tm.is_watertight
        ok_all &= fits and wt and tm.volume > 0
        dens = DENS.get(mat.split()[0], 1.2)
        grams = tm.volume / 1000 * dens   # solid; slicer infill will cut the thick parts
        tm.export(f"{OUT}/{name}.stl")
        rows.append([name, qty, mat, note, *[round(e, 1) for e in ext], round(grams, 1), wt, fits])
        meshes.append((name, tm, qty))
        print(f"{name:<12} x{qty}  {ext[0]:6.1f} {ext[1]:6.1f} {ext[2]:6.1f} mm  {grams:6.1f} g  watertight={wt} bed={fits}")
    with open("fab/parts.csv", "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["part", "qty", "material", "colour", "x_mm", "y_mm", "z_mm", "solid_g_each", "watertight", "fits_250_bed"])
        w.writerows(rows)
    print("all parts watertight and bed-fit:", ok_all)

    # plate render: every part once, laid out in a grid
    import matplotlib
    matplotlib.use("Agg")
    import matplotlib.pyplot as plt
    from matplotlib.collections import PolyCollection
    from matplotlib.colors import to_rgb
    COL = {"ASA": model.WARM_PAPER, "PETG": "#3a3029", "TPU 95A": "#d6cdbd", "PETG translucent (or clear SLA)": "#ffb066", "PLA/ASA": model.WARM_BLACK}
    COL["egg_belly"] = model.WARM_BLACK
    fwd = np.array([0.55, -0.65, 0.52]); fwd /= np.linalg.norm(fwd)
    right = np.cross([0, 0, 1], fwd); right /= np.linalg.norm(right); up = np.cross(fwd, right)
    L = np.array([0.4, -0.3, 0.86]); L /= np.linalg.norm(L)
    fig = plt.figure(figsize=(10, 7), dpi=180); ax = fig.add_axes([0, 0, 1, 1])
    fig.patch.set_facecolor("#f3eee4"); ax.set_facecolor("#f3eee4")
    cell = 230
    for i, (name, tm, qty) in enumerate(meshes):
        cx, cy = (i % 4) * cell, -(i // 4) * cell
        v = tm.vertices - tm.bounding_box.centroid
        s = min(1.0, 170 / max(tm.bounding_box.extents))
        v = v * s
        n = tm.face_normals; keep = n @ fwd > 0
        tri = v[tm.faces[keep]]; sh = 0.4 + 0.6 * np.clip(n[keep] @ L, 0, 1)
        mat = next(p[3] for p in PARTS if p[0] == name)
        base = np.array(to_rgb(COL.get(name, COL.get(mat, "#888888"))))
        d = (tri @ fwd).mean(axis=1); o = np.argsort(d)
        polys = [np.c_[t @ right + cx, t @ up + cy] for t in tri[o]]
        cols = [np.clip(base * k + 0.04, 0, 1) for k in sh[o]]
        ax.add_collection(PolyCollection(polys, facecolors=cols, edgecolors=cols, linewidths=0.1))
        ax.text(cx, cy - 105, f"{name} ×{qty}" + ("" if s == 1 else f"  (shown at {s:.2f}×)"), family="monospace", fontsize=7, color="#5c5043", ha="center")
    ax.set_xlim(-130, 4 * cell - 100); ax.set_ylim(-3 * cell + 90, 150); ax.set_aspect("equal"); ax.axis("off")
    ax.text(-120, 140, "render", family="monospace", fontsize=11, color="#8a7a64", va="top")
    ax.text(-120, 118, "kywy prototype print set · servo interfaces are placeholders", family="monospace", fontsize=8, color="#8a7a64", va="top")
    fig.savefig("renders/kywy-fab-plate.png")
    print("plate render written")
