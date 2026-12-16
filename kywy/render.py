"""Render kywy at 3/4, side and front (plus the dance pose) to renders/*.png.

Flat-shaded painter's-algorithm render in matplotlib: no paid or cloud service.
Every image carries the word "render".
"""
import sys
import numpy as np
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
from matplotlib.collections import PolyCollection
from matplotlib.colors import to_rgb
import model

BG = "#f3eee4"     # warm paper stage
LIGHT = np.array([0.45, -0.35, 0.82]); LIGHT /= np.linalg.norm(LIGHT)


def view(az, el):
    a, e = np.radians(az), np.radians(el)
    fwd = np.array([np.cos(e) * np.cos(a), np.cos(e) * np.sin(a), np.sin(e)])  # camera -> origin reversed
    right = np.cross([0, 0, 1], fwd); right /= np.linalg.norm(right)
    up = np.cross(fwd, right)
    return fwd, right, up


def draw(q, az, el, path, title, lit=False, explode=0.0, internals=False, labels=False):
    fwd, right, up = view(az, el)
    polys, cols, depth = [], [], []
    for m, c in model.parts(q, lit=lit, explode=explode, internals=internals):
        glow = c.startswith("glow:"); c = c[5:] if glow else c
        v, f = m.vertices, m.faces
        n = m.face_normals
        keep = n @ fwd > 0          # back-face cull (fwd points at the camera)
        tri = v[f[keep]]
        nk = n[keep]
        shade = 0.38 + 0.62 * np.clip(nk @ LIGHT, 0, 1) ** 0.9
        if glow:
            shade = np.full(len(nk), 0.96)
        rgb = np.array(to_rgb(c))
        for t, s in zip(tri, shade):
            polys.append(np.c_[t @ right, t @ up])
            cols.append(np.clip(rgb * s + 0.04, 0, 1))
            depth.append((t @ fwd).mean())
    o = np.argsort(depth)
    fig = plt.figure(figsize=(6, 7.5), dpi=200)
    ax = fig.add_axes([0, 0, 1, 1]); ax.set_facecolor(BG); fig.patch.set_facecolor(BG)
    # contact shadow
    from matplotlib.patches import Ellipse
    ax.add_patch(Ellipse((0, -0.5 * abs(np.sin(np.radians(el))) * 0), 230, 230 * max(np.sin(np.radians(el)), 0.08) + 6,
                         color="#d6cdbd", zorder=0))
    ax.add_collection(PolyCollection([polys[i] for i in o], facecolors=[cols[i] for i in o], edgecolors=[cols[i] for i in o], linewidths=0.15))
    for k, p in enumerate(model.GLOW if lit else []):   # soft halo along the lit bill
        w = 0.4 + 0.6 * k / max(len(model.GLOW) - 1, 1)
        for rad, al in ((900, 0.035), (2200, 0.02), (4200, 0.012)):
            ax.scatter([p @ right], [p @ up], s=rad * w, color="#ff8a2e", alpha=al, linewidths=0, zorder=5)
    if labels:
        items = sorted(model.LABEL_AT.items(), key=lambda kv: -(kv[1] @ up))
        for k, (name, p) in enumerate(items):
            x, y = p @ right, p @ up
            tx, ty = 95, 330 - k * 34
            ax.plot([x, tx - 4], [y, ty], color="#8a7a64", lw=0.6, zorder=6)
            ax.scatter([x], [y], s=6, color="#8a7a64", zorder=6)
            ax.text(tx, ty, name, family="monospace", fontsize=6.5, color="#5c5043", va="center", zorder=6)
    ax.set_xlim(-230, 190); ax.set_ylim(-60, 400 if explode else 340); ax.set_aspect("equal"); ax.axis("off")
    ax.text(-220, 325, "render", family="monospace", fontsize=11, color="#8a7a64", va="top")
    ax.text(-220, 307, title, family="monospace", fontsize=8, color="#8a7a64", va="top")
    ax.text(182, -45, "kywy · modelled, not built", family="monospace", fontsize=7, color="#8a7a64", ha="right")
    fig.savefig(path); plt.close(fig)


if __name__ == "__main__":
    out = "renders"
    h = model.height()
    draw(None, 35, 18, f"{out}/kywy-34.png", f"3/4 · stand · {h:.0f} mm")
    draw(None, 90, 4, f"{out}/kywy-side.png", "side (left) · stand")
    draw(None, 0, 4, f"{out}/kywy-front.png", "front · stand")
    draw(None, 35, 18, f"{out}/kywy-bill-lit.png", "3/4 · bill light on", lit=True)
    draw(None, 90, 6, f"{out}/kywy-inside.png", "side · shell cap lifted, insides", explode=90, internals=True, labels=True)
    draw(model.DANCE_POSE, 35, 14, f"{out}/kywy-dance-34.png", "3/4 · probe: bill to the desk")
    print(f"standing height {h:.0f} mm, dance height {model.height(model.DANCE_POSE):.0f} mm")
