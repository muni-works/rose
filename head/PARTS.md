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
| Right arm's pin, four sleeves, steel | 1 + 4 | 10 g, from the drawings' volume |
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
| In the desk base: CentyLab PPSTrigger V2.2, set to 16.8 V and 1.5 A | 1 | see `base/BASE.md` |
| In the robot's chest: step-down board "500 W 15 A", 12 to 95 V in, 1.5 to 90 V out, voltage and current limit adjustable (0.3 to 18 A), set to 16.8 V and 1.5 A. [Seller's page](https://shop.rfid-life.com/products/500w-dc-dc-step-down-constant-voltage-constant-current-adjustable-power-module-dc12-95v-to-1-5-90v-high-power-18a-buck-converter) | 2, one spare | about $8 |

**The step-down board's size isn't published: to be measured when it's here.** Room in the chest 112 x 105 x 38 with plugs and wires. It has no protection against current coming back from the battery and none against more than 95 V.
