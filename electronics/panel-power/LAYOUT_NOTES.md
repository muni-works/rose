# Layout notes, protection board

No layout before rose has fixed the place. These conditions are fixed before that.

## Hard conditions

1. **Heat path of Q1 (voltage holder): at most 3 K/W from its pad to the tray, and at most 2.5 K/W from the tray to the robot's metal** at 55 °C. Q1 then stays at 125 °C inside with 9 W for good (audit's limit). What counts is the sum of the two, 5.5 K/W.
   - Board copper alone won't do. Copper-filled or densely placed holes under the pad, a thin insulating pad, the tray's floor right behind it.
   - Q1's pad carries the 48 V bus. The insulating pad has to stand 100 V for good, and the tray must never touch it.
   - **If the finished board misses it:** measured on the first board, at 0.21 A and 40 V until the temperature stands still, in the closed tray. More than 3 K/W, or a case above 105 °C: no second board and no use in a robot. Then a transistor screwed straight to the tray, or a circuit that switches off after a time.
   - **If a transistor is screwed straight to the tray:** the insulating pad is then the only thing between the 48 V bus and metal a hand can touch. Its sheet has to state a voltage rating and a temperature, for up to 94 V lasting and 95 V in a surge. Creepage and clearance around the pad, at the screw and at the leads get their own check, by audit. A screw through the tab needs an insulating sleeve.
2. **The tray's metal is not the module's tray's metal.** Both faults at once give about 20 W.
3. **The two grounds, GND48 and GND5, meet only through R14 and C10,** and neither touches the tray.
4. **Sense lines of R2** straight from its pads to U1, short.
5. **Test points TP1 and TP2** must be reachable with the tray open, for the service check below.
6. Wires to the module at most 150 mm (my judgement), thermal fuse pair twisted, away from the brake resistors.

## Service check: is the voltage holder shorted?

Nothing notices that in use. Robot on, panel running, measure between TP1 (bus) and TP2 (behind the holder): **about 1 to 2.5 V is healthy, about 0 V means shorted.** Swap the board then.
