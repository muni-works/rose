# Layout notes, protection board

**RETIRED, 2026-12-23, see [`PLAN.md`](PLAN.md).**

No layout before rose has fixed the place. These conditions are fixed before that.

## Hard conditions

1. **No heat path to metal is needed in normal use** (version C, under 0.5 W). The earlier 3 K/W and 2.5 K/W belonged to the voltage holder, which is gone. A faulty part's heat ends through Q4 and the thermal fuses, see "Switch-off by heat" in `PLAN.md`. **TF1 and TF2 sit right beside U1, D3, C1 and Q2,** the parts that can fail half shorted, with good contact to the tray. Q2 half shorted with the module shorted is the hottest case on the board (audit).
2. **The tray's metal is not the module's tray's metal.** Kept as a rule until the places are fixed.
3. **On this board the two grounds, GND48 and GND5, meet only through R14 and C10,** and neither touches the tray. In the robot they're joined once, on nerv through the panel cable: see "Where the grounds meet" in [`../panel/PLAN.md`](../panel/PLAN.md).
4. **Sense lines of R2** straight from its pads to U1, short.
5. Wires to the module at most 150 mm (my judgement), the pair to TF3 and TF4 twisted, away from the brake resistors.
   Both wires of that pair are insulated twice and fixed at both ends (audit).
6. **The plug of that pair sits at the far end, in the module's tray,** and must be reachable with the trays in the robot. At this board the wires are soldered.

## Service check "heat switch"

Moved to [`../SERVICE_CHECKS.md`](../SERVICE_CHECKS.md), together with "gas latch".
