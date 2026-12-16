"""Render bubi at 3/4, side and front (plus the dance pose) to renders/*.png.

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


def draw(q, az, el, path, title):
    fwd, right, up = view(az, el)
    polys, cols, depth = [], [], []
    for m, c in model.parts(q):
        v, f = m.vertices, m.faces
        n = m.face_normals
        keep = n @ fwd > 0          # back-face cull (fwd points at the camera)
        tri = v[f[keep]]
        nk = n[keep]
        shade = 0.38 + 0.62 * np.clip(nk @ LIGHT, 0, 1) ** 0.9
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
    ax.set_xlim(-200, 200); ax.set_ylim(-60, 440); ax.set_aspect("equal"); ax.axis("off")
    ax.text(-188, 425, "render", family="monospace", fontsize=11, color="#8a7a64", va="top")
    ax.text(-188, 405, title, family="monospace", fontsize=8, color="#8a7a64", va="top")
    ax.text(188, -45, "bubi · modelled, not built", family="monospace", fontsize=7, color="#8a7a64", ha="right")
    fig.savefig(path); plt.close(fig)


if __name__ == "__main__":
    out = "renders"
    h = model.height()
    draw(None, 35, 18, f"{out}/bubi-34.png", f"3/4 · stand · {h:.0f} mm")
    draw(None, 90, 4, f"{out}/bubi-side.png", "side (left) · stand")
    draw(None, 0, 4, f"{out}/bubi-front.png", "front · stand")
    draw(model.DANCE_POSE, 35, 14, f"{out}/bubi-dance-34.png", "3/4 · dance: sky-point + high-step")
    print(f"standing height {h:.0f} mm, dance height {model.height(model.DANCE_POSE):.0f} mm")
