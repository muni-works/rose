# Head and neck: parts and weight

State 24 December 2026. Nothing is ordered. Nothing is weighed yet.

Weights are guesses unless the line says otherwise.

| Part | How many | Weight each |
|---|---|---|
| Neck motor, RobStride RS05 | 2 | 191 g ±3 (manual) |
| Computer, NVIDIA Jetson Orin Nano Super dev kit with its fan | 1 | about 190 g, guess |
| Cameras, Raspberry Pi Camera Module 2 with the Sony IMX219 sensor, see below | 2 | 3 g, guess |
| Speaker, [Same Sky CES-36269-24-L200](https://www.sameskydevices.com/product/resource/ces-36269-24-l200.pdf) | 1 | about 10 g, guess |
| Amplifier, [Adafruit 3006](https://www.adafruit.com/product/3006), MAX98357A | 1 | about 3 g, guess |
| Microphone, [Adafruit 3421](https://www.adafruit.com/product/3421), SPH0645 | 2 | about 2 g, guess |
| Battery cell, **open, the maker proposes it**, made up into one pack of two halves | 4 | about 25 g |
| Protection board for 4 cells, at most 46 x 20 x 8, with the temperature sensor | 1 | about 15 g, guess |
| Battery holders, printed PETG or ASA | 2 | 5 g and 18 g in PETG, from the drawings' volume |
| USB to CAN adapter, model open | 1 | about 20 g, guess |
| Neck's arms with the computer's posts, printed PETG or ASA, left and right | 1 pair | 30 g and 21 g in PETG, from the drawings' volume |
| Shell, printed PETG or ASA, two halves | 1 | about 208 g in PETG, 175 in ASA, from the drawing's volume |
| Cables, plugs, screws | | about 80 g, guess |
| Neck's tray and chuk plate, 7075 | 1 + 1 | 32 g and 33 g, from the drawings' volume |
| Neck's cover, printed PETG or ASA | 1 | 37 g in PETG, from the drawing's volume |
| Right arm's pin, four sleeves, two pegs, steel | 1 + 4 + 2 | 19 g, from the drawings' volume |
| Neck's screws, contact ring, wires | | about 40 g, guess |

**Cameras:** which sensor a camera has shows in the first test on the computer: if its IMX219 driver finds it, it is the right one.

- **Any spare: only the IMX219 version.** Raspberry Pi is changing this camera to another sensor, Sony IMX355, board revision 3. The computer's software supports the IMX219. Nothing found that says it supports the IMX355.
- **Source not read:** [change notice 62](https://www.mouser.com/PCN/Raspberry_Pi_RP_010498_PC_2_PCN_62___Raspberry_Pi_Camera_Module_2.pdf) was only seen in a search summary, the file did not open here.
- Each camera needs a cable from its 15 pins to the computer's 22.

**Head with the neck's arms: about 0.7 kg, somewhere from 0.6 to 0.85.**
**Neck with both motors: about 0.55 kg, somewhere from 0.5 to 0.6.** The chuk half that stays on the chest or the base isn't in it, 76 g.
**Together: about 1.25 kg,** less than the 1.45 written here before: the neck's metal was a guess, and the frame is replaced by the arms.

For anything about safety, falls and tipping keep counting **1.5 kg** until the real parts are weighed. The top of the range is 1.45, under that figure.

## Power and sound: prices

Seen on public pages in December 2026, without shipping. Nothing is ordered.

| Part | How many | Price each |
|---|---|---|
| Cell: **open, the maker proposes it.** Fits 5.3 x 37.5 x 60, at least 1.5 A of charge (2.2 or more is better), 2.5 A of discharge. Examples: [VARTA LPP 503759 8HH](https://www.elektronik.ropla.eu/pdf/stock/vmb/lpp503759.pdf), from 600 pieces only, and the fallback [EEMB LP503759](https://www.eemb.com/product-198), then with at most 1.2 A from both supplies | 4 | only on request |
| Protection board | 1 | no named small one found yet |
| Amplifier, Adafruit 3006 | 1 | $5.95 |
| Microphone, Adafruit 3421 | 2 | $6.95 |
| In the desk base: CentyLab PPSTrigger V2.2, set to 16.8 V and 1.5 A | 1 | see `../base/BASE.md` |
| In the robot's chest: step-down board "500 W 15 A", 12 to 95 V in, 1.5 to 90 V out, voltage and current limit adjustable (0.3 to 18 A), set to 16.8 V and 1.5 A. [Seller's page](https://shop.rfid-life.com/products/500w-dc-dc-step-down-constant-voltage-constant-current-adjustable-power-module-dc12-95v-to-1-5-90v-high-power-18a-buck-converter) | 2, one spare | about $8 |

**The step-down board's size isn't published: to be measured when it's here.** Room in the chest 112 x 105 x 38 with plugs and wires. It has no protection against current coming back from the battery and none against more than 95 V.

## Is everything there?

Checked 2026-12-24. Every file was exported fresh and compared with its drawing. **"Off"** is the deepest wrong spot in mm. **Exact STEP** is what a milling shop needs; "no" means the export only gives flat facets. No STEP has been measured.
Nothing here may be made or printed yet. **Measure** means: only a real part can settle it.

### Drawn parts

| Part | How many | File | Closed, off | Exact STEP | Still missing |
|---|---:|---|---|---|---|
| **Head** | | | | | |
| Shell, front half | 1 | `shell/shell-front.loon` | yes, 0.14 | not needed | |
| Shell, rear half with the duct's low part | 1 | `shell/shell-rear.loon` | yes, 0.16 | not needed | room for the computer's power plug at the left wall: **measure** the plug |
| Battery holder, front | 1 | `shell/battery-front.loon` | yes, 0.27 on the glued face | not needed | |
| Battery holder, rear, with the duct's hood | 1 | `shell/battery-rear.loon` | yes, 0.26 | not needed | |
| **Neck** | | | | | |
| Left arm | 1 | `neck/print-arm-left.loon` | yes, 0.001 | not needed | |
| Right arm with its catch ring | 1 | `neck/print-arm-right.loon` | yes, 0.001 | not needed | |
| Sleeve in the left arm, steel | 4 | `neck/sleeve.loon` | yes, 0.001 | yes | |
| Right arm's pin, steel | 1 | `neck/pivot.loon` | yes, 0.001 | yes | |
| Peg at the back, steel rod 4.76 | 2 | `neck/peg.loon` | yes, 0.011 | not needed | |
| Tray with the nod stops, 7075 | 1 | `neck/tray.loon` | yes, 0.013 | **no** | STEP. Threads of the nod motor: **measure** |
| Cover | 1 | `neck/neck-shell.loon` | yes, 0.028 | not needed | |
| Chuk plate, 7075 | 1 | `neck/plate.loon` | yes, 0.006 | **no** | STEP |
| Contact ring, circuit board | 1 | `neck/ring/ring.loon` | rule check: 0 errors | not needed | how the maker plates the gold |
| **Chuk half under the neck,** one on the chest and one in the desk base | 1 each | | | | |
| Arm half, 7075 | 1 | `neck/chuk/arm-chest-lathe.loon` | yes, 0.023 | **no** | STEP |
| Latch pin, 17-4PH | 1 | `neck/chuk/latch-pin.loon` | yes, 0.001 | yes | |
| Button, 17-4PH, chest only | 1 | `neck/chuk/latch-button.loon` | yes, 0.007 | **no** | STEP |
| Pin holder, printed | 4 | `neck/chuk/pin-holder.loon` | yes, 0.000 | not needed | |
| Leaf spring, 17-7PH, two heights to pick from | 3 | `../../shared/hand/chuk-spring.loon`, `chuk-spring-high.loon` | yes, 0.005 | **no, none at all** | STEP. Which height: **measure** the claws |
| **Desk base** | | | | | |
| Disc, steel | 1 | `../base/base.loon` | yes, 0.000 | **no** | STEP, coating |
| Longer button, 17-4PH | 1 | `../base/base-button.loon` | yes, 0.002 | **no** | STEP |
| Cap over the latch, printed | 1 | `../base/base-cap.loon` | yes, 0.000 | not needed | |
| Holder for the power part, printed | 1 | `../base/base-holder.loon` | yes, 0.000 | not needed | how far the USB-C socket stands out: **measure** |
| Key that holds it, printed | 1 | `../base/base-key.loon` | yes, 0.000 | not needed | |

Replaced, don't make: `frame/`, `neck/arm-left`, `neck/arm-right`, `neck/middle`.

### Bought parts that aren't in the lists above

| Part | How many | Still missing |
|---|---:|---|
| Every screw, nut and washer of the head and the nod joint: [neck/SCREWS.md](neck/SCREWS.md) | | thread depths in the motors: **measure** |
| M3 x 12 flat head, chuk plate to the turn motor | 4 | the same |
| M4 x 12, chuk half in the desk base | 6 | on the chest the length depends on its plate |
| M2.5 x 14, stop screw of the base's cap | 1 | |
| M2.5 x 4 with a long dog point, stop screw of the latch | 1 per chuk half | **measure** its point |
| Latch spring, ASRaymond D20470 | 1 per chuk half | |
| Spring pin, Mill-Max 0908-1 | 8 per chuk half | with a wire: 7 on the chest, 5 in the desk base |
| Plain bearing 12 x 14 for the right arm, cut to 6.7 long | 1 | no model picked |
| Spring for the computer's screws, Murphy and Read MCE02001 | 4 | |
| Brass insert M2.5 for a 4.0 x 3.7 hole | 4 | no model picked |
| Plug for the neck motors, XT30(2+2)-F as on the arm's motors | 2 | **measure** a real one |
| Wire AS22759/32, 22 gauge and 26 gauge | 4 and 4 through the neck | lengths outside the coil (428 each there) |
| Camera cable, 15 to 22 pins, 200 long, the shortest Raspberry Pi sells | 2 | **measure** its stiff ends, both places are tight: [shell/README.md](shell/README.md#camera-cables) |
| Angled plugs: power at most 7 out of its socket, USB at most 9 | 1 + 2 | no model picked, **measure** the sockets |
| Keyed plug between battery and head, 5 A or more | 1 pair | the battery's maker proposes it |
| Wires between the two battery halves, about 200 long so the rear half comes off | part of the pack | their slack's place is drawn: [shell/battery-wire.svg](shell/battery-wire.svg) |
| Tapes, lacing cord, neutral-cure silicone, thread lock, strap for the adapter, shims | | |
| Non-slip ring under the base, inside edge at r 88 | 1 | no model picked |

**No diode in the head's charging wire** (Cam, 2026-12-25). So a head that's off still has the battery's 16.8 V on its contact ring while the battery is plugged in inside.
**Order of putting it together:** [ASSEMBLY.md](ASSEMBLY.md).
