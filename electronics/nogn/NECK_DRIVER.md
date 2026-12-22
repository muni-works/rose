# Neck motor drivers: do they fit above the turn motor?

**Dropped by Cam, 2026-12-22, kept as a note.** The neck gets RobStride motors, which bring their own drivers and run on 48 V. No driver board, no 24 V converter.

Box check, 2026-12-22, for gryp and the coordinator. **By hand, no design, nothing chosen, bought or measured.**

**Answer: only with the maker's finished driver, and only if the parts for a safe STOP fit too.** The cables are out of the way (gryp, 2026-12-22). An own driver for two motors in the same place isn't checked.

Space (gryp, `07903217` on #192): 22 x 22 mm above the turn motor, +35 to +60. The clutch, radius 9.5 round +71, leaves room for upright boards in front and behind.

| From front to back | Depth | Height | What |
|---|---|---|---|
| Front | 6 mm | +35.5 to +62.5 | driver 1, 16 x 27 mm and under 2.6 thick **[D]**, upright on a 1 mm carrier board, about 1 mm for the plug between them **[E]** |
| Middle | 10 mm | +35.5 to +60 | converter 48 to 24 V, board 22 x 24 mm, parts on both sides, choke up to 6 mm high **[E]** |
| Back | 6 mm | +35.5 to +62.5 | driver 2, as in front |
| Under the nod motor | 22 mm across, 6 high | | clamp resistor and capacitors |

At +62.5 the clutch reaches 4.2 mm to the front and back. With 0.8 mm of air that leaves the 6 mm. **All 22 mm of depth are used, nothing is spare.**

**Conditions**
1. **No cables through these 22 x 22 mm: met** (gryp). Only the head's own wires go on, up beside the nod motor to +50, then across as flat strips at +63 to +67. **So nothing of ours above +62.5.** The head's plug `J800` has 12 contacts, 4 of them power, as gryp guessed. The network pair stays together and away from the motor wires.
2. **The heat has to go into the metal post.** About 3 W: the drivers alone take 1 W each at rest (0.04 A at 24 V **[D]**), the converter about 1 W **[E]**. In still air these boards would get far too hot, tens of degrees over the 70 °C gryp plans with, and the driver ends at 85 °C **[D]**. With pads to the post about 10 K should do **[E]**. gryp agrees, skul still has to confirm that the post is metal.
3. **Room for a safe STOP.** The sheet names no safe switch-off input, but separate supplies for motor and electronics **[D]**. **So the hardware can cut the motor supply alone,** and the driver stays awake and reports (gryp). Whether it stands that and shorted windings has to be in its manual. Cutting the power and shorting the windings takes about 8 small FETs, on the carrier boards. Not placed.

**Open:** which absolute encoders the driver can read (their small boards sit at the axes, only wires come here), the plug's real height, CANopen for nerv.

**If the STOP parts don't fit:** gryp first, before the converter moves to the torso. Then 24 V would go through the neck plug, nerv couldn't test those pads, and the energy from braking still has to stay in the neck.

Source: [MC 3001 B, Faulhaber, edition 2026-07-28](https://www.faulhaber.com/fileadmin/Import/Media/EN_MC3001B_DFF.pdf)
