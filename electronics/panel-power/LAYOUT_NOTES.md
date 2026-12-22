# Layout notes, protection board

No layout before rose has fixed the place. These conditions are fixed before that.

## Hard conditions

1. **No heat path to metal is needed in normal use** (version C, under 0.5 W). The earlier 3 K/W and 2.5 K/W belonged to the voltage holder, which is gone. How a faulty part's heat ends is still open, see "Switch-off by heat" in `PLAN.md`.
2. **The tray's metal is not the module's tray's metal.** Kept as a rule until the places are fixed.
3. **The two grounds, GND48 and GND5, meet only through R14 and C10,** and neither touches the tray.
4. **Sense lines of R2** straight from its pads to U1, short.
5. Wires to the module at most 150 mm (my judgement), thermal fuse pair twisted, away from the brake resistors.
