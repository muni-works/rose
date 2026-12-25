# Contact ring for the head

**Do not order.** Drawn and checked as files, nothing made. It sits in the pocket of the neck's chuk plate, and the eight pins in the lower half of the chuk slide onto it. Pictures: `gold-side.svg`, `wire-side.svg`.

- **Source:** `ring.mjs` writes `ring.loon` and the footprint `ring.pretty/RING.kicad_mod`. Change it there.
- **Check:** `check.sh` makes the KiCad board and runs its rule check: 0 errors, everything connected. The tightest gap allowed is 0.30, inside the board and to its edge.
- **`KICAD_LIB` for the check:** the folder with KiCad's `symbols/`, out of the same image: `c=$(docker create kicad/kicad:10.0.9); docker cp $c:/usr/share/kicad/symbols LIB/; docker rm $c`
- **Board:** two layers, 1 oz copper, **0.6 thick**, 45.6 across.

## Contacts and wires

Angles are those of the contact map (`shared/hand/README.md` 1c), looking at the gold.

| Net | Gold faces | Wire land underneath | Wire |
|---|---|---|---|
| Ground | 90 both rows, 150 outside | 166 inside row and 158.5 outside row | two of 22 gauge |
| Motors' plus, 48 V, no longer needed | 150 inside | 158.5 inside row | 22 |
| Battery's charging plus, 16.8 V | 270 both rows | 173.5 inside row | 22 |
| USB D- | 330 inside | 173.5 outside row | 26 |
| USB D+ | 330 outside | 166 outside row | 26 |

- **1.6 of bare board between the motors' plus and the ground beside it** (150 inside and outside), so water or metal dust doesn't bridge it easily. Why: `../PLUS-WIRE.md`.
- 210 stays empty on purpose, an arm has its CAN pair there.
- **The lower half and the desk base have to use the same USB sides:** D- inside, D+ outside.
- No hole of the board lies where a pin rests on gold. They sit between the two rows or beside the faces.

## Checked with the exported parts

`ring-pads.mjs` takes the gold faces from `ring.mjs`, `ring-mate.mjs` turns plate and ring into the arm half's file.

- Both arm halves, straight and with 0.4 of side play and 1.5 degrees of twist: one way in, ground first, then the power contacts, then USB. No wrong pairs at any point of the turn.
- The head on an arm by mistake: ground meets ground, the arm's 48 V meets the motors' plus. The CAN pair meets nothing.

## Putting it in

- **The gold has to end 0 to 0.2 under the plate's rest face, never above it.** If it stands higher, the head sits on the board instead of on metal. The pocket is 0.8 deep, so board and tape together 0.60 to 0.80. Measure the board first, then choose the tape, 0.05 to 0.15.
- **The tape insulates (polyimide), the green lacquer alone doesn't count.** 48 V and 16.8 V run underneath, over aluminium and four screw heads. Cut the tape out over the slot.
- Solder all six wires before the ring goes in. Keep the solder inside the land and cover every joint with insulating varnish.
- **48 V and 16.8 V against the slot's metal, two barriers.** Their lands are smaller (1.5) and sit 0.85 from the metal, the ground lands 0.4. The slot is also lined all round with the same polyimide tape, lapped 1 onto the pocket's floor, under the ring. So a loose wire meets tape, not the frame. The copper beside the slot is covered by lacquer and that lap.
- **Before any power:** measure every net against the plate and against every other net, all open. Then every net from its gold face to its wire's end.

## Where a pull ends

Not tried yet, to be tried on the first real plate.

1. **At the turn motor.** The flat coil's fixed end is tied to the motor beside its plug (`../README.md`). Motor and plate are screwed together, so nothing that moves with the head pulls on the wires behind that tie.
2. **At the plate, for a hand that pulls while putting it together.** Bind the six wires into one flat bundle inside the slot with lacing cord over a few turns of the tape, 3 to 3.5 thick. The groove is only 2.4 high, so the bundle can't follow the wires out. Leave each wire a small bow between bundle and land, 2 or more.

Then try it before the ring goes in: 10 N on the whole bundle from outside, the bows must not get shorter. The 10 N is our own choice.

## Open

- **Gold for a sliding contact.** The usual thin gold wears through. Wanted: hard gold over nickel. The faces are separate islands, and plating them needs a connection to each one. **Ask the board maker how they would do that** before anything is ordered.
- **Lacquer near 144 degrees:** put in at the far end of the way in, the ground pin can rest on lacquer with the motors' plus under it. The motors' plus pin touches nothing at that point, and the pack is unplugged anyway. Look for scratches there after the trial.
- USB runs about 60 mm round the ring beside the 16.8 V, without a ground layer under it. To be tried with the real cable.
- 2 A for one contact stays the limit until a pin has been measured in the real chuk.
