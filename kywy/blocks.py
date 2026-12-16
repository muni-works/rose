"""kywy electronics block diagram -> renders/kywy-blocks.png (a diagram, not a render)."""
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
from matplotlib.patches import FancyBboxPatch

INK, PAPER, LINE, ACC = "#1a140e", "#f3eee4", "#8a7a64", "#ff6a00"
B = {  # name: (x, y, w, h, subtitle)
    "CM5": (40, 300, 230, 90, "Raspberry Pi Compute Module 5\nipse: organs, policy walker, timer\nmezzanine on the carrier"),
    "carrier": (40, 150, 230, 100, "kywy carrier (new)\nCM5 connectors, half-duplex LX buffer\nIMU, LED driver, 2S charge, 5 V buck\npower switch, USB-C"),
    "servos": (360, 300, 230, 90, "13x LX-225 on one TTL bus\n10 legs, neck pitch, head pitch, head yaw"),
    "battery": (360, 150, 230, 100, "2S Li-ion, 2x 18650\n7.4 V nominal to the servos"),
    "usbc": (40, 20, 230, 80, "USB-C in\ncharge + dev/flash"),
    "bill": (360, 20, 230, 80, "bill light pipe\nRGB LED at bill root"),
}
fig = plt.figure(figsize=(6.4, 4.6), dpi=200); ax = fig.add_axes([0, 0, 1, 1]); fig.patch.set_facecolor(PAPER); ax.set_facecolor(PAPER)
for k, (x, y, w, h, sub) in B.items():
    ax.add_patch(FancyBboxPatch((x, y), w, h, boxstyle="round,pad=2,rounding_size=8", fc="#e8e1d2", ec=ACC if k == "bill" else INK, lw=1.0))
    ax.text(x + 10, y + h - 14, k, family="monospace", fontsize=8, color=INK, weight="bold")
    ax.text(x + 10, y + h - 30, sub, family="monospace", fontsize=5.6, color="#5c5043", va="top")
def arrow(a, b, t, dy=0):
    ax.annotate("", xy=b, xytext=a, arrowprops=dict(arrowstyle="-|>", color=LINE, lw=0.9))
    ax.text((a[0] + b[0]) / 2 + 4, (a[1] + b[1]) / 2 + 4 + dy, t, family="monospace", fontsize=5.2, color=LINE)
arrow((155, 300), (155, 250), "board-to-board: UART, I2C, GPIO, 5 V")
arrow((270, 215), (360, 345), "LX bus (TTL, half-duplex)")
arrow((360, 200), (270, 200), "VBAT", -14)
arrow((155, 100), (155, 150), "5 V in")
arrow((270, 170), (360, 60), "LED")
ax.text(10, 440, "kywy electronics · diagram, modelled", family="monospace", fontsize=7, color=LINE)
ax.set_xlim(0, 620); ax.set_ylim(0, 460); ax.axis("off")
fig.savefig("renders/kywy-blocks.png"); print("ok")
