# Can this board run from a 20 V USB-C charger?

**Yes, without a second converter.** By hand from the drawing and the makers' sheets, 2026-12-23. Nothing drawn or measured. Only about this board. The neck motors' supply isn't part of it.

| | Today | For 20 V |
|---|---|---|
| 12 V converter `U3` (LM5145) | works from 6 to 75 V | nothing changes |
| 48 V switch `U32` (LM5069-1) | works from 9 to 80 V, set to open under about 28 V | threshold down to about 17 V |
| its current limit, `R908` 22 mΩ | 2.2 to 2.8 A | about 18 mΩ: 2.7 to 3.4 A. At 18.2 V and 47 W it carries 2.6 A |
| latch chip `U36`'s program | starts from 40 V up | needs a second range, about 18 to 22 V |
| hardware that cuts a burning input switch | its 10 V rail is only about 5 V at 20 V | **has to be changed, the audit has to read it** |

- **Charger: 20 V and 5 A (100 W) with a 5 A cable.** The 20 W mode takes up to 47 W, cable and contacts bring 20 V down to about 18.2 V at worst **[E]**. With 3 A only the 15 W mode has reserve.
- **New: a chip that talks to the charger,** for example TPS25730 or STUSB4500. Both take 28 V at most on their supply pins, so on the robot's 48 V they need a 100 V transistor in front. About 80 to 100 mm² in all **[E]**.
- **Two more neck contacts, `CC1` and `CC2`.** Joining them doesn't work with every cable.
- **No head on: the contacts are dead,** because the chip that asks for the voltage sits in the head. Dirt that looks like it can bring 5 V, never 20. After lifting the head, 20 V may stay for up to 0.65 s (USB Power Delivery 2.0, `tSafe0V`, an old edition).
- **What that rests on:** USB Power Delivery 2.0 (2014): a source starts with 0 or 5 V, and anything else only after a request the sink sends as a message with a checksum. Water can't send one. It's a rule for the charger, not a proof: a charger that breaks it isn't covered, nor is a head that's still seated, or the first 0.65 s after it's lifted.
- **How fast it goes off:** same edition, section 7 and `tSafe5V`, `tSafe0V`: under 5.5 V within 0.275 s, near 0 V within 0.65 s after the plug is pulled. Over an open `CC` line alone the charger first has to notice. Not looked up in the current edition.
- **Switch A isn't this board's (audit, skul, 2026-12-23):** it only cuts the motors, the computer stays on. No transistors in the `CC` lines.
- **Taking the head off, only on paper:** after about 11° of turning both `CC` lines open through short pads. This board has to stop drawing current before the power pads part at 26° or more. gryp's quick turn takes about 30 ms for 26°, so **about 17 ms are left for the 15° between, at an even speed [C].**
  - **Not through the charger chip:** a sink usually notices the end by the missing supply voltage, too late here **[E]**, not looked up. So a comparator of its own on both `CC` lines: neither one pulled up for about 1 to 2 ms, then the input switch opens. In hardware, no program.
  - Only when the start decided "desk". On the robot `CC` is open all the time.
- **Lines through the lock on the desk:** plus and ground thick, `CC1` and `CC2` thin. Two thin ones stay free.
- **Letting go of `CC` in hardware makes the charger switch off.** That's a second way to cut the supply, without a board in the base.
- **Desk or robot:** 18 to 22 V or 36 V and more. The voltage itself says it.
- **A 48 V charger (240 W, TPS26750) changes less on this board,** but needs a rare charger and cable, puts 48 V on open contacts and can feed a short with 240 W. **I'd take 20 V.**

## Conditions from the audit (2026-12-23)

**20 V is the way for the desk.** Before anything is drawn:
- **Plus on `CC` has to be solved for the robot's 48 V, 60 V at least.** The same contacts sit on the robot. `CC` never lies next to a plus contact. A part in the head can't protect the charger, so distance and a wall between the contacts have to.
- **Desk or robot is decided once at start and kept until the power is off.** A robot bus that sags must never turn into "desk".
- **Bad contact:** compare the voltage at low and at high load, that gives the resistance without the charger's tolerance. 0.1 Ω more than when new: less load. Over 0.2 Ω: off. By program is fine.
  - **Open:** the result includes the cable. A cable at the usual limit of 0.75 V has 0.15 Ω at 5 A and 0.25 Ω at 3 A **[C]**, so another cable alone can look like a bad contact. Asked.
- **The changed cut-off for a burning input switch goes to the audit before it's drawn.**
