# Desk base

**Do not make or print.** Drawn and checked as files, no real part tried. Outside as agreed: 190 across, 24 high, straight side with rounded edges, one USB-C at the back, latch in line with it.

| Part | Material | File |
|---|---|---|
| Disc | steel, 4.8 kg | `base.loon`, `.stl` |
| Chuk half | 7075, **the same part as on the robot's chest** | `../neck/chuk/arm-chest-lathe` |
| Cap over the latch | printed PA12 | `base-cap.loon`, `.stl` |
| Button | 17-4PH, the chuk's button, only longer | `base-button.loon`, `.stl` |
| Latch pin, its spring, stop screw | same as in the chuk | `../neck/chuk/LATCH.md` |
| Six M4 x 12, one M2.5 x 14 | bought | |

`base.mjs` writes all three drawings. x points to the back, z 0 is the disc's top.

## How it goes together

- **The chuk half stands in a pocket 14.5 deep** and reaches 1.0 over the disc, hidden inside the neck's foot. So the foot turns with 1.0 of air over the steel, the same as on the chest. Six M4 go down into the steel, 9.2 of thread.
- **Latch:** press the cap at the back, just beside the neck's foot, 2.5 down. Its slope pushes the button 1.44 in, the pin goes down, the head turns out. Seen from above about 8 x 15.6 of the cap shows, it runs on under the neck's foot.
- The cap's M2.5 comes from below and stops it level with the disc. The pin's spring brings button and cap back up.
- **Order:** pin, spring, button and stop screw into the chuk half first. The chuk half goes straight down, six M4. **Only then the cap,** from above, because it reaches over the button. Last its screw, from below.
- **Wires** lie in a ring under the chuk half, r 17 to 24 and 3 deep. A hole 5 across leads back into the pocket of the power part. It ends level with that pocket's floor, so nothing shows from outside. All from above, from the back or from below, nothing has to be opened later.
- **Water:** two holes from the wire ring down, and two ways to the outside, 6 wide and 2 deep. They end outside the non-slip ring.

## Power

- One bought part, the CentyLab PPSTrigger V2.2, set to 18.5 V, feeds motors and computer. Its pocket is 19 wide, 38 deep, 10 high. **The holder that closes the pocket is not drawn yet.**
- Contacts as on the chest: ground 90 both and 150 outside, motors' plus 150 inside, computer's plus 270 both. USB at 330 gets no wire here.
- **The contacts are live as soon as a charger is in, with no head on too.** So pull the USB-C before the head comes off or goes on, the same rule as on the robot. **An empty base gets a cover,** not drawn yet.
- **No way without a new part to keep it off until a head is on.** The maker's pages show no enable line, pad or switch on the power part for that ([shop page](https://www.tindie.com/products/centylab/ppstrigger-v22-current-limit-usb-pdpps-trigger/)).
- **An ordinary USB-C charger, never 48 V.** By its maker, with a current limit set, the part gives nothing if the charger has no PPS.
- **Wrong part on the base** (`../neck/contacts.mjs`, on paper): the robot's head is the same head and simply runs. An arm tool gets 18.5 V where it expects 48, its CAN pair meets nothing, so its motor gets no commands and stays off.
- **Flame-rated plastic round the contacts,** contacts at least 4 above the pocket's floor. The pins' sleeves are not drawn yet.

## Checked

| | Result |
|---|---|
| Files | all three closed, at most 0.01 off their drawings |
| Fit (`base-fit.mjs`), exported parts, cap pressed in five steps | nothing overlaps. Foot over disc 1.0, button to disc 2.2 |
| Tipping (`base-tip.mjs`), pushed at the head's highest point, worst pose | 24 N with the lightest head, 25 with the heaviest. Goal 22 on paper, 20 measured |
| Force on the cap, by hand | 3 to 23 N, for friction from 0.1 to 0.2 |

The tipping sum takes the non-slip ring's inner edge at r 88.

## Open

- Holder for the power part, after a real one has been measured.
- **The cap's force and whether it comes back up by itself,** also slowly pressed and dirty. 23 N would be more than the 15 N we want. Smooth slopes, dry.
- Weigh the real head and push the real base with a scale, in eight directions.
- **Before anyone uses it:** 250 ml of a drink over the neck's foot and over the latch, with a charger in, with a head on and with the cover on.
- How the steel is coated, white or black. The six M4, the chuk half's seat and the pocket's wall stay free of coating.
    sha256 base.stl f257010e3c37127f0078b376b3d74635087350cdda3e621e9ba33d74167cc4b4
    sha256 base-cap.stl 235a9924fbce8d255cbf54d9b6f54d7cdde98b11e0d8b6b22f3452d4c3555517
    sha256 base-button.stl 18f4c5d09ca9c5954e1d46af15823e824de9a8944c8b584caac006e9c9536248
