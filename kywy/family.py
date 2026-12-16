"""The family, v3: nerv is the core, brains are hats -> renders/brain-family.png (a diagram)."""
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
from matplotlib.patches import FancyBboxPatch

INK, PAPER, CARD, MUTE, LINE, ACC = "#1a140e", "#f3eee4", "#e8e1d2", "#5c5043", "#8a7a64", "#ff6a00"
fig = plt.figure(figsize=(9, 4.6), dpi=200)
ax = fig.add_axes([0, 0, 1, 1]); fig.patch.set_facecolor(PAPER); ax.set_facecolor(PAPER)
ax.set_xlim(0, 900); ax.set_ylim(0, 460); ax.axis("off")
T = dict(family="monospace")


def card(x, y, w, h, title, body, ec=INK, fc=CARD):
    ax.add_patch(FancyBboxPatch((x, y), w, h, boxstyle="round,pad=2,rounding_size=8", fc=fc, ec=ec, lw=1.2))
    ax.text(x + w / 2, y + h - 18, title, fontsize=10, color=INK, weight="bold", ha="center", **T)
    ax.text(x + w / 2, y + h - 36, body, fontsize=6.6, color=MUTE, ha="center", va="top", linespacing=1.45, **T)


ax.text(30, 425, "one board, two hats", fontsize=13, color=INK, weight="bold", **T)
ax.text(30, 403, "nerv runs every joint. the hat is optional: mini = no hat (USB to a computer), pro = CM hat, max = NX hat.", fontsize=7.5, color=MUTE, **T)

# the two hats
card(60, 280, 330, 90, "nerv pro = + CM hat", "socket: 2x 100-pin (CM4/CM5 footprint)\nRaspberry Pi CM5, CM4-footprint Rockchip modules")
card(510, 280, 330, 90, "nerv max = + NX hat", "socket: 260-pin SO-DIMM (Jetson footprint)\nOrin Nano/NX, RK3588 modules (Turing RK1, Radxa NX5)")
# nerv
card(60, 150, 780, 90, "nerv mini = nerv, commanded over USB", "7–58 V in (2S to 12S: one wide-input power path, current set by stuffing)\nH723 realtime · servo bus (TTL) · CAN-FD · USB-C · e-stop · IMU", ec=ACC)
for x in (225, 675):
    ax.annotate("", xy=(x, 242), xytext=(x, 278), arrowprops=dict(arrowstyle="-|>", color=LINE, lw=0.9))
ax.text(450, 258, "hat plugs onto nerv: power, USB/Ethernet, UART, SPI, sync", fontsize=6.4, color=LINE, ha="center", **T)

# robots
rows = [("kywy", "1 nerv pro"), ("lymb arm", "1 nerv mini + laptop"), ("frog", "1 nerv pro + 1 mini"), ("rose", "1 nerv max + 4 mini")]
for i, (bot, how) in enumerate(rows):
    x = 60 + i * 200
    ax.text(x, 105, bot, fontsize=10, color=ACC if bot == "kywy" else INK, weight="bold", **T)
    ax.text(x, 85, how, fontsize=6.8, color=MUTE, **T)
ax.text(30, 30, "diagram, proposal. module fit to be checked pin by pin before layout.", fontsize=6.5, color=LINE, **T)
fig.savefig("renders/brain-family.png")
print("ok")
