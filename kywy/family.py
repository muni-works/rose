"""The brain family, v2: one core everywhere -> renders/brain-family.png (a diagram, not a render)."""
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
from matplotlib.patches import FancyBboxPatch

INK, PAPER, CARD, MUTE, LINE, ACC = "#1a140e", "#f3eee4", "#e8e1d2", "#5c5043", "#8a7a64", "#ff6a00"
fig = plt.figure(figsize=(9, 6.2), dpi=200)
ax = fig.add_axes([0, 0, 1, 1]); fig.patch.set_facecolor(PAPER); ax.set_facecolor(PAPER)
ax.set_xlim(0, 900); ax.set_ylim(0, 620); ax.axis("off")


def box(x, y, w, h, title, body, ec=INK, fc=CARD, tsize=9):
    ax.add_patch(FancyBboxPatch((x, y), w, h, boxstyle="round,pad=2,rounding_size=8", fc=fc, ec=ec, lw=1.1))
    ax.text(x + 10, y + h - 15, title, family="monospace", fontsize=tsize, color=INK, weight="bold")
    ax.text(x + 10, y + h - 32, body, family="monospace", fontsize=5.8, color=MUTE, va="top", linespacing=1.45)


def line(a, b, **k):
    ax.annotate("", xy=b, xytext=a, arrowprops=dict(arrowstyle="-|>", color=LINE, lw=0.9, **k))


ax.text(20, 598, "muni brain family · v2 · one core everywhere", family="monospace", fontsize=10, color=INK, weight="bold")
ax.text(20, 580, "diagram, proposal: nothing locked except kywy = CM5 on a carrier", family="monospace", fontsize=6.5, color=LINE)

# the core
box(330, 470, 240, 88, "core", "STM32H723 (nerv's MCU)\nS0 tick · body clock · black box\ne-stop logic · CAN-FD · USB-C · IMU opt\none firmware tree, role by board ID", ec=ACC)

# four boards
B = [
    (20, "nerv", "core\n+ 48 V hot-swap, brake chopper\n+ 2–4 motor CAN-FD buses\nRobStride / Damiao / torc"),
    (245, "brain mini", "core + CM5\n+ one-wire TTL servo bus\n+ 2S charge, 5 V buck\nsame PCB as pro"),
    (470, "brain pro", "core + CM5 (or RK3588 SoM)\n+ CAN-FD out to nervs\n+ 48→5 V buck, cameras\nsame PCB as mini"),
    (695, "brain max", "core + Orin NX or RK3588S2\n+ 6 CAN-FD, NVMe\n+ stereo cameras\nD6 decides the SoM"),
]
for x, t, body in B:
    box(x, 300, 185, 110, t, body)
    line((450, 470), (x + 92, 412))
# mini/pro share a PCB
ax.add_patch(FancyBboxPatch((238, 292), 424, 126, boxstyle="round,pad=2,rounding_size=12", fc="none", ec=LINE, lw=0.8, ls=(0, (4, 3))))
ax.text(450, 278, "one PCB, two stuffings", family="monospace", fontsize=6.5, color=LINE, ha="center")

# bots and buyers
R = [
    (20, "arm builders, labs", "lymb arms, duets, cells\nanyone's RobStride arm"),
    (245, "kywy · makers · LeRobot", "kywy (13x LX-225)\nbare board: SO-101 arms\n(Feetech STS), Open Duck,\n, Dynamixel TTL bots"),
    (470, "frog", "quadruped, nerv per leg pair"),
    (695, "rose", "humanoid, nerv per limb"),
]
for x, t, body in R:
    box(x, 150, 185, 90, t, body, fc=PAPER)
    line((x + 92, 300), (x + 92, 242))

# ladder
ax.text(20, 112, "the ladder", family="monospace", fontsize=9, color=INK, weight="bold")
steps = ["kywy\ngateway price", "brain mini\nsold bare", "nerv\narm builders", "rose"]
for i, s in enumerate(steps):
    x = 40 + i * 215
    ax.add_patch(FancyBboxPatch((x, 30), 150, 52, boxstyle="round,pad=2,rounding_size=8", fc=CARD, ec=ACC if i == 0 else INK, lw=1.0))
    ax.text(x + 75, 56, s, family="monospace", fontsize=7, color=INK, ha="center", va="center")
    if i < 3:
        line((x + 152, 56), (x + 213, 56))
ax.text(880, 10, "every step runs ipse: a custom policy carries upward", family="monospace", fontsize=6.5, color=LINE, ha="right")
fig.savefig("renders/brain-family.png")
print("ok")
