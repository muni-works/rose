# Neck and chuk for the head

23 December 2026. Calculated by hand, nothing measured, nothing to be made. Cam: "no clutches, just motors. No extra boards. No oil."

- **Neck:** one RS05 turns, one nods, straight on the joints. The computer drives them through a USB-to-CAN adapter in the head. Position mode only. Torque 0.5 / 0.35 Nm, speed, current and timeout are saved in the motor and, with the mode, read back before every enable; one mismatch, no enable. On the desk 20 degrees a second for both axes until the line has been measured, see the desk rules in `../desk/cooling/LAYOUT.md`.
- **Force on a finger:** `neck_direct.mjs`. Gentle while the motor keeps its limits, 184 N and more close to the neck if it does not. **Nobody within reach of a powered head until the limits have been measured on a real motor** (coordinator).
- **Two supplies through the chuk:** about 19 V for the computer, a separate one for the motors, on the robot 48 V from an arm's port that goes off at every stop. On the desk both get the base's 19 to 20 V.
- **Contacts (chuk v3's map):** ground 90 / r 18.5 and 330 / r 18.5; seated 90 / r 21.5, last to close; motor plus 150 / r 18.5; USB 210, both; computer plus 270, both. Empty: 150 / r 21.5 and 330 / r 21.5. The 19 V never sits where an arm has 48 V.
- **Chuk:** `claw.mjs`. Proposed claws 2.4 thick and 62 across, 2.8 times reserve with 100 N at the crown in aluminium. As a print only for fitting. The split version does not carry the head. With lymb.
- **`chuk3_base` export:** `chuk3_base_check.rs` compares an STL with the drawing point by point. The export of 23 December misses about 15 mm3 beside the button. Not to be made.
- **lymb, 23 December (from drawings):** 62 across and 2 taller are fine. Arm halves for both motors: EL05 (mini: six M4 on 24, 3 deep, three 4 mm pins on the same circle) bolted straight on, RS00 (six M3 on 27, 5 deep). Arm tools leave 270 and 330 / r 18.5 empty and use 150 / r 21.5 and 330 / r 21.5 for a brushed motor.
- **Wrong way in (`contacts.mjs`):** put in right, no arm pad ever meets the 19 V. With three equal lugs a tool also goes in a third of a turn off. Then the base's 19 V meets an arm tool's 48 V pads, and an arm's 48 V meets the head's 19 V pads. **So the chuk must go in only one way:** one lug and its gap wider than the others. To be drawn.
