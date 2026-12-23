# Neck and chuk for the head

23 December 2026. Calculated by hand, nothing measured, nothing to be made. Cam: "no clutches, just motors. No extra boards. No oil."

- **Neck:** one RS05 turns, one nods, straight on the joints. The computer drives them through a USB-to-CAN adapter in the head. Position mode only. Torque 0.5 / 0.35 Nm, speed 20 / 40 degrees a second and the timeout are written and read back before every enable. The stored torque limit stays as the maker set it.
- **Force on a finger:** `neck_direct.mjs`. Gentle while the motor keeps its limits, 184 N and more close to the neck if it does not. **Nobody within reach of a powered head until the limits have been measured on a real motor** (coordinator).
- **Two supplies through the chuk:** about 19 V for the computer, a separate one for the motors, on the robot 48 V from an arm's port that goes off at every stop. On the desk both get the base's 19 to 20 V.
- **Contacts (chuk v3's map):** ground 90 / r 18.5 and 330 / r 18.5; seated 90 / r 21.5, last to close; motor plus 150 / r 18.5; USB 210, both; computer plus 270, both. Empty: 150 / r 21.5 and 330 / r 21.5. The 19 V never sits where an arm has 48 V.
- **Chuk:** `claw.mjs`. Proposed claws 2.4 thick and 62 across, 2.8 times reserve with 100 N at the crown in aluminium. As a print only for fitting. The split version does not carry the head. With lymb.
- **`chuk3_base` export:** `chuk3_base_check.rs` compares an STL with the drawing point by point. The export of 23 December misses about 15 mm3 beside the button. Not to be made.
