# Desk base

**Do not make or print.** Drawn and checked as files, no real part tried. Outside as agreed: 190 across, 24 high, straight side with rounded edges, one USB-C at the back, latch in line with it.

| Part | Material | File |
|---|---|---|
| Disc | steel, 4.8 kg | `base.loon`, `.stl` |
| Chuk half | 7075, **the same part as on the robot's chest** | `../neck/chuk/arm-chest-lathe` |
| Cap over the latch | printed PETG or ASA | `base-cap.loon`, `.stl` |
| Button | 17-4PH, the chuk's button, only longer | `base-button.loon`, `.stl` |
| Latch pin, its spring, stop screw | same as in the chuk | `../head/neck/chuk/LATCH.md` |
| Holder for the power part | printed, ordinary filament | `base-holder.loon`, `.stl` |
| Key that holds it | printed, same plastic | `base-key.loon`, `.stl` |
| Six M4 x 12, one M2.5 x 14 | bought | |

`base.mjs` writes all five drawings. x points to the back, z 0 is the disc's top.

## How it goes together

- **The chuk half stands in a pocket 14.5 deep** and reaches 1.0 over the disc, hidden inside the neck's foot. So the foot turns with 1.0 of air over the steel, the same as on the chest. Six M4 go down into the steel, 9.2 of thread.
- **Latch:** press the cap at the back, just beside the neck's foot, 2.5 down. Its slope pushes the button 1.44 in, the pin goes down, the head turns out. Seen from above about 8 x 15.6 of the cap shows, it runs on under the neck's foot.
- The cap's M2.5 comes from below and stops it level with the disc. The pin's spring brings button and cap back up.
- **Order:** pin, spring, button and stop screw into the chuk half first. The chuk half goes straight down, six M4. **Only then the cap,** from above, because it reaches over the button. Last its screw, from below.
- **Wires** lie in a ring under the chuk half, r 17 to 24 and 3 deep. A hole 5 across leads back into the pocket of the power part. It ends level with that pocket's floor, so nothing shows from outside. All from above, from the back or from below, nothing has to be opened later.
- **Water:** two holes from the wire ring down, and two ways to the outside, 6 wide and 2 deep. They end outside the non-slip ring.

## Holder for the power part

No screws, two printed parts. Sizes of the power part come from the maker's 3D file, no real one measured.

- **How it goes in:** solder the wires to the board and trim the ends underneath to 0.4. Slide the board into the holder from behind, parts side up, until its front edge stops at the front plate. Slide the holder into the disc from outside while the wires are drawn into the ring. Then press the key in from below. Three ribs hold it, a notch at its edge is for prying it out.
- **Plugging in** pushes the board against the key, and the key against the steel. **Pulling out** takes the holder along, and the key holds that too. By hand, for 40 N: 15 MPa in the holder beside the key, 10 in the key.
- **It insulates the board from the steel:** 1.0 of plastic below, 1.2 above, 2 at the sides. The key stands behind the board's edge.
- **From outside:** the front plate lies 0.1 behind the disc's side and follows its curve. The opening is 9.3 x 3.6, its middle 0.3 above the plate's middle.
- **Pocket in the steel:** same size as before, 19 x 10, but its four long corners are now 2.5 round. A sharp corner 38 deep can't be milled.
- **Measure first:** how far the socket stands over the board's front edge. The maker's 3D file says 1.11, their size drawing about 0.4. That is `OUT` in `base.mjs`. **With 0.4 this holder doesn't fit as drawn,** the front plate would get far too thin. Then the socket has to sit about 0.7 deeper, and whether a plug still goes in fully has to be tried.

## Power

- One bought part, the CentyLab PPSTrigger V2.2, set to 16.8 V with its current limit at 1.5 A (its limit goes in steps, the next lower one is 1 A), charges the head's battery. The battery feeds computer and motors. Its pocket is 19 wide, 38 deep, 10 high, closed by the holder above.
- Contacts as on the chest: ground 90 both and 150 outside, battery's charging plus 270 both. The motors' plus at 150 inside is no longer needed, the motors run from the battery. USB at 330 gets no wire here.
- **The contacts are live as soon as a charger is in, with no head on too.** So pull the USB-C before the head comes off or goes on, the same rule as on the robot. **An empty base stays unplugged.** There is no cover for it.
- **No way without a new part to keep it off until a head is on.** The maker's pages show no enable line, pad or switch on the power part for that ([shop page](https://www.tindie.com/products/centylab/ppstrigger-v22-current-limit-usb-pdpps-trigger/)).
- **An ordinary USB-C charger, never 48 V.** By its maker, with a current limit set, the part gives nothing if the charger has no PPS.
- **Wrong part on the base** (`../head/neck/contacts.mjs`, on paper): the robot's head is the same head and simply runs. An arm tool gets nothing at 150, or 16.8 V where it expects 48 if that contact is still wired, its CAN pair meets nothing, so its motor gets no commands and stays off.
- **Contacts:** their lowest bare metal is 2.4 above the pocket's floor and 5.4 above the wire ring under them.
- **The pins stand in insulating holders** in the chuk half, see `../head/neck/chuk/PINS.md`. Water runs from there into the wire ring and out through the two drains.

## Checked

| | Result |
|---|---|
| Files | all five closed, at most 0.01 off their drawings |
| Holder, key and disc, exported parts, power part as boxes | nothing overlaps but the key's ribs, which are meant to press. Holder in the disc 0.2 of air all round. The board slides in from behind without touching, its rear edge is 0.3 from the key |
| Fit (`base-fit.mjs`), exported parts, cap pressed in five steps | nothing overlaps. Foot over disc 1.0, button to disc 2.2 |
| Tipping (`base-tip.mjs`), pushed at the head's highest point, worst pose | 24 N with the lightest head, 25 with the heaviest. Goal 22 on paper, 20 measured |
| Force on the cap, by hand | 3 to 23 N, for friction from 0.1 to 0.2 |

The tipping sum takes the non-slip ring's inner edge at r 88.

## Open

- **Power part:** measure a real one, above all its socket. Where: bench tests in `../head/neck/README.md`. How warm it gets closed in, one hour at full load.
- **Plastic of holder and key:** ordinary print plastic from a normal printer, PETG or ASA rather than PLA, in the colour of the part around it, no paint. **It can burn, so for now somebody stays with it while it runs.** Not tried.
- The key: how hard it goes in, and whether it stays. Plug in and pull out 50 times.
- **The cap's force and whether it comes back up by itself,** also slowly pressed and dirty. 23 N would be more than the 15 N we want. Smooth slopes, dry.
- Weigh the real head and push the real base with a scale, in eight directions.
- **Before anyone uses it:** 250 ml of a drink over the neck's foot and over the latch, with a charger in, with a head on.
- How the steel is coated, white or black. The six M4, the chuk half's seat and the pocket's wall stay free of coating.

    sha256 base.stl 6b20216342373e4250df31da4546fabc5f2b76518a9f173cccadae9dd2b56ade
    sha256 base-cap.stl 235a9924fbce8d255cbf54d9b6f54d7cdde98b11e0d8b6b22f3452d4c3555517
    sha256 base-button.stl 18f4c5d09ca9c5954e1d46af15823e824de9a8944c8b584caac006e9c9536248
    sha256 base-holder.stl be0b9489a80166088ab71bcf345241eb0f15d570c3796bf60009c32895663a8b
    sha256 base-key.stl e455381ac3360f363fd865927fb0e575cb8f7401851a0b8e9138f33a151421fb
