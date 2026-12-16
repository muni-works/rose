"""The brain family, simplified: every board = core + one thing -> renders/brain-family.png (diagram)."""
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
from matplotlib.patches import FancyBboxPatch

INK, PAPER, CARD, MUTE, LINE, ACC = "#1a140e", "#f3eee4", "#e8e1d2", "#5c5043", "#8a7a64", "#ff6a00"
fig = plt.figure(figsize=(9, 4.2), dpi=200)
ax = fig.add_axes([0, 0, 1, 1]); fig.patch.set_facecolor(PAPER); ax.set_facecolor(PAPER)
ax.set_xlim(0, 900); ax.set_ylim(0, 420); ax.axis("off")

ax.text(30, 385, "every muni board = the core + one thing", family="monospace", fontsize=12, color=INK, weight="bold")
ax.text(30, 362, "core = nerv's realtime chip (STM32H723) and its firmware, the same on every board",
        family="monospace", fontsize=7, color=MUTE)

cols = [  # board, adds, robot, colour
    ("brain mini", "+ CM5\n+ servo bus", "kywy", ACC),
    ("nerv", "+ 48 V motor\npower", "lymb arms", INK),
    ("brain pro", "+ CM5\n+ CAN to nervs", "frog", INK),
    ("brain max", "+ Orin / RK3588\n+ CAN to nervs", "rose", INK),
]
for i, (board, adds, bot, ec) in enumerate(cols):
    x = 30 + i * 215
    ax.add_patch(FancyBboxPatch((x, 150), 190, 175, boxstyle="round,pad=2,rounding_size=10", fc=CARD, ec=ec, lw=1.3))
    ax.text(x + 95, 300, board, family="monospace", fontsize=11, color=INK, weight="bold", ha="center")
    ax.text(x + 95, 268, "core", family="monospace", fontsize=8, color=LINE, ha="center")
    ax.text(x + 95, 245, adds, family="monospace", fontsize=8, color=INK, ha="center", va="top", linespacing=1.5)
    ax.plot([x + 30, x + 160], [182, 182], color=LINE, lw=0.6)
    ax.text(x + 95, 163, bot, family="monospace", fontsize=9, color=INK, ha="center", weight="bold")

# mini + pro share a PCB
ax.annotate("", xy=(30 + 2 * 215 + 95, 140), xytext=(30 + 95, 140),
            arrowprops=dict(arrowstyle="<->", color=LINE, lw=0.8, connectionstyle="arc3,rad=0.15"))
ax.text(30 + 215 + 95, 78, "mini and pro: the same circuit board, different parts fitted",
        family="monospace", fontsize=7, color=MUTE, ha="center")

ax.text(30, 40, "small to big, left to right. kywy is the way in.",
        family="monospace", fontsize=7, color=MUTE)
ax.text(30, 22, "all of them run ipse, so a policy you write for kywy carries up.  · diagram, proposal",
        family="monospace", fontsize=7, color=LINE)
fig.savefig("renders/brain-family.png")
print("ok")
