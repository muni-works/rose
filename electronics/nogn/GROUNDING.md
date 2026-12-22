# GND and touchable metal

Rule (coordinator, 2026-12-22): the robot's metal frame meets pack minus at one place only, on nerv, through a high resistance. nerv keeps the list for the whole robot.

| Part | GND today | Insulated from the frame |
|---|---|---|
| Board screws `H1` to `H4` | no, their rings connect to nothing | yes, on the board. The screw head must stay inside the ring, no washers |
| Module standoffs `H5`, `H6` | yes | they must not touch the frame. skul to confirm |
| NVIDIA's module | yes, through its connector | not possible on this board |
| Heatsink | treat as GND: it sits on the module. Not confirmed, NVIDIA's sheet is missing | has to be insulated from the frame and not touchable from outside. skul |
| USB-C shell `J11` | yes | the shell can't be insulated from GND in a useful way: the cable's own shield is on the charger's ground anyway. Keep it off the frame, plastic around the opening. **While plugged in, the charger ties GND to its own ground** |
| SSD and Wi-Fi card, their screws | yes | only inside the head, must not touch the frame |
| Wi-Fi antennas | yes, through the cable's shield | antenna and cable must sit on plastic |
| Cameras | yes, through the shield of the coax to `J810`, `J811` | camera housing and holder must be insulated from the frame |
| Speakers | no, both wires are driven | keep the metal basket off the wires. Shorted to GND, the amplifier has to switch off |
| Microphone board | yes, `J20` | its screws need plastic or an insulated hole |
| Fan and its sensors | fan minus and the sensors' ground | the housing's material isn't checked. Sensors get an insulating cover |
| Neck plug `J800`, pack plug | GND contacts, plastic housings | yes |
| Mic switch `SW1` | not checked | lever and case: check the maker's drawing |

**skul's answers, 2026-12-22, from the drawings:**

- **Insulated:** heatsink, module standoffs and fan on the mini. On the pro the heatsink too, but its neck gets metal strips and through-bolts, and that distance is still to be checked.
- **Open, not drawn yet:** camera holders, antennas, the microphone board's screws, the pro's fan holder, the back of the speaker cup.
- **USB-C:** neither shell has an opening. Cam decides whether it gets one.
- **skul's rules:** closed plastic wherever a finger can get close, 3 mm of air only inside. 3 mm covers our 60 V, but a spark from a finger can jump further. No aluminium inner frame.
- **Nothing metal may join the heatsink or the USB shell to the ball or the neck** (coordinator). If something does, tell nerv.
