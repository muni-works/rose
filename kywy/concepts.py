"""Design-refinement concepts (2026-12-17): renders only, model.py unchanged. Output renders/concept-*.png + sheet."""
import trimesh, numpy as np
from PIL import Image, ImageDraw, ImageFont
import model, render
from model import WARM_PAPER, WARM_BLACK, WARM_BLACK_HI

_leg, _parts, P0 = model.leg_parts, model.parts, dict(model.P)

def sleeved_leg(side, q):
    """1. drumstick sleeves: paper covers over hip-pitch, thigh, knee and shank; only the ankle stays dark."""
    out = []
    for i, (m, c, T) in enumerate(_leg(side, q)):
        if i in (2, 3, 4): c = WARM_PAPER
        if i == 5: m, c = model.capsule([0, 0, -10], [0, 0, -model.P["shin"] + 4], 14), WARM_PAPER
        out.append((m, c, T))
    return out

def with_dish(q=None, **kw):
    out = _parts(q, **kw)
    zmin = min(m.vertices[:, 2].min() for m, _ in out)
    dish = trimesh.creation.cylinder(radius=125, height=8, sections=96); dish.apply_translation([0, 0, zmin - 4])
    lip = trimesh.creation.annulus(r_min=118, r_max=128, height=12, sections=96); lip.apply_translation([0, 0, zmin - 2])
    return out + [(dish, "#d9d0c0"), (lip, "#cfc5b3")]

def run(name, title, q, lit=False, sleeves=False, dish=False, smoke=False, egg=None):
    model.leg_parts = sleeved_leg if sleeves else _leg
    model.P.clear(); model.P.update(P0)
    if egg: model.P.update(egg)
    model.BILL = "#0e0b09" if smoke else model.BILL
    model.parts = with_dish if dish else _parts
    render.draw(q, 35, 14, f"renders/concept-{name}.png", title, lit=lit)
    model.leg_parts, model.parts = _leg, _parts
    return f"renders/concept-{name}.png"

S = model.STAND
SLEEP = {**S, "l_hip_pitch": 50, "r_hip_pitch": 50, "l_knee": -100, "r_knee": -100, "l_ankle": 50, "r_ankle": 50, "neck_pitch": 25, "head_pitch": 20}
shots = [
    (run("0-today", "today", S), "today: exposed servo legs"),
    (run("1-sleeves", "concept 1 · drumstick sleeves", S, sleeves=True), "1 · drumstick sleeves"),
    (run("2-smoked-bill", "concept 2 · smoked light-pipe bill, lit", S, lit=True, sleeves=True, smoke=True), "2 · smoked bill, lit"),
    (run("3-dish", "concept 3 · charging dish, asleep", SLEEP, sleeves=True, dish=True), "3 · charging dish, asleep"),
    (run("4-lower-egg", "concept 4 · lower, longer egg", S, sleeves=True, egg={"body_rx": 120, "body_rz": 78}), "4 · lower, longer egg"),
    (run("5-all", "concept 5 · all together", S, lit=True, sleeves=True, smoke=True, dish=True, egg={"body_rx": 120, "body_rz": 78}), "5 · all together"),
]
ims = [Image.open(p).convert("RGB") for p, _ in shots]
w, h = ims[0].size; s = 0.5; W, H = int(w * s), int(h * s)
sheet = Image.new("RGB", (3 * W, 2 * H + 70), "#f3eee4"); d = ImageDraw.Draw(sheet)
try: f = ImageFont.truetype("/System/Library/Fonts/Menlo.ttc", 30); fs = ImageFont.truetype("/System/Library/Fonts/Menlo.ttc", 22)
except Exception: f = fs = ImageFont.load_default()
d.text((20, 18), "render · kywy refinement concepts (not built)", fill="#8a7a64", font=f)
for i, (im, (_, lab)) in enumerate(zip(ims, shots)):
    x, y = (i % 3) * W, 70 + (i // 3) * H
    sheet.paste(im.resize((W, H)), (x, y)); d.text((x + 20, y + H - 40), lab, fill="#5c5043", font=fs)
sheet.save("renders/kywy-concepts.png"); print("ok")
