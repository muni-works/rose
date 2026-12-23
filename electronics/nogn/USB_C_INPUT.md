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
- **Letting go of `CC` in hardware makes the charger switch off.** That's a second way to cut the supply, without a board in the base.
- **Desk or robot:** 18 to 22 V or 36 V and more. The voltage itself says it.
- **A 48 V charger (240 W, TPS26750) changes less on this board,** but needs a rare charger and cable, puts 48 V on open contacts and can feed a short with 240 W. **I'd take 20 V.**
