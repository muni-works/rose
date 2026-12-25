# Chuk, latch pin and button

**Do not make.** Drawn and measured as files, no real part tried. Both 17-4PH stainless, the same for both arm halves.

| Part | Size | File |
|---|---|---|
| Latch pin | 5 across, 7 long, 0.87 g | `latch-pin.loon`, `.stl` |
| Button | 4 across, 7.7 long, 0.55 g | `latch-button.loon`, `.stl` |
| Spring, bought | ASRaymond D20470: 0.25 wire, 2.25 across, 8.0 long | |
| Stop screw, bought | M2.5 x 4, stainless, **with a long dog point** (1.25 to 1.5 long, at most 1.5 across) | |

**How it works:** the spring pushes the pin 2.0 out of the face into the tool's plate. Pressing the button 1.44 in slides its 60 degree slope under the slot of the pin and pulls the pin 0.5 under the face. The screw from the motor side stops the button at both ends and keeps it from falling out.

**New against the first plan:**
- The button is 0.2 longer, because the small flat outside is gone. It ends 0.3 under the outside.
- Its round part starts 2.6 behind the tip. Any earlier and it would hit the pin when pressed.

**Checked on the exported files** (`latch-move.mjs`, with both arm halves, five places along the stroke)
- Closed, pin at most 0.001 off the drawing, button 0.007.
- Pin, button, screw and arm half never overlap. Pin 2.00 over the face locked, 0.49 under it pressed.
- 0.1 further out or 0.06 further in, the screw stops the button.

**Putting it together:** spring into the pin, both into the hole, slot toward the button. Press the pin down, button in, blade first and slope down. Screw in from the motor side until it touches the button, then half a turn back. The button has to move freely over its whole way, and the screw must not stand out toward the motor. Then thread lock, a little, none on the button.

**Measure before use**
- **The screw's dog point.** The standard has a short one (0.63 to 0.88) and a long one (1.25 to 1.5), see [this table](https://fasten.it/en/norms/norm/din_en_iso_4028). We found no source that says which one an M2.5 x 4 has. With a short one the thread can jam the button. **If there is none with a long one:** a plain M2.5 screw with its tip turned down to 1.5 across, 1.25 to 1.5 long, does the same.
- **The spring's force.** All figures here are by hand. No metal counts on them before the real spring has been measured.
- The pin's way: 1.64 to 2.36 out when locked, under the face when pressed.
- Force to press the button, 3 to 18 N by hand. The pin has to come back by itself in any position, also after 5,000 presses.

**For the shop:** pin 5.00 + 0 / - 0.03, button 4.00 + 0 / - 0.05. Slopes smooth, no burr. The slot's deepest corner may have a radius of 0.1. The pin's hollow leaves only about 0.4 of wall to the slot.

**Finish of the button's end:** one colour all over, so dark on the black robot and light on the white one.
- It has to survive a pen pressing on it, and it may add almost nothing: the button has 0 to 0.05 of play across.
- Black: a hard black coat of 2 to 4 thousandths of a mm (PVD or DLC). Coat first, then measure: 4.00 + 0 / - 0.05 counts with the coat on.
- White: we know no white coat that is thin and hard enough. Paint and powder are 20 thousandths and more, and a pen wears them off. So the steel stays plain, blasted matt on the end only.

How much the pin holds: `latch-sums.mjs`, by hand, nothing measured.

    sha256 latch-pin.stl 2e32a4b5707aba61a9d57997797a74ff680fb32773f327d073f226e2c6083c44
    sha256 latch-button.stl a0eadaff7f18de9a22568e4b7057ba63d7613ba3a6c16da70fbda66c5ed85fe1
