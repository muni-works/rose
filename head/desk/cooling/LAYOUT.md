# Head layout rules agreed so far

Calculated, not measured. Positions are in the head frame: +x face, +z crown, neck axis at x 4.

## Plugs the user opens

- **Mini, neck plug:** on the -y side of the yaw motor. The board's half stays fixed on the spine, the other half is pushed on from below with the base off.
- **Mini, battery plug (6-way Ultra-Fit, accepted by the coordinator):** lies on top of the pack box under the dome, housings x -31.5 to 10, y -15 to -0.5, z 128 to 141, latch up. 1.7 mm to the exported shell, only if the front wires may bend after 6 mm (hart checks). It opens only with the inside lifted out. Pack, plug and head board come out as one piece on the spine, so lifting puts no pull on it. Calculated, `plugtop.rs`.
  - Leads about 60 mm to the pack and 80 mm to the head board, plus about 15 mm each to pull the halves apart. Cradle on the spine, a rounded clip within 20 mm on each side. **Open:** where the extra loop lies, and that nothing is pinched on the way in.
  - The pack's button (sunk) and four LEDs: top of the box, x -15 to 0, y 8 to 33. They must be visible before unplugging.
  - **Open: how the pack is fastened.** It must stay put in a fall and come out without a tool near the live plug. Every cell's metal can is live, and its sleeve doesn't count as insulation (hart), so hold the pack only by its plastic housing, and keep closed plastic between cells and yaw motor. Air between housing and motor today: 1.5 mm at the legs, 0.8 mm under the middle cell. Plan, not drawn: housing stands on a stop on the spine, a plastic bar on top holds pack and plug and closes by hand.
  - The space beside the motor in the table below is too small for it (58 x 18.8 x 12.2 mm).
- **Mini, neck plug (Micro-Fit 43020-1201 stays, positions open until nogn and gryp confirm):** upright. Space x -8 to 11.9, y -41 to -30, z 37 to 92, so 1.0 mm spare in width and 1.3 mm in thickness over 18.85 x 9.65. The latch isn't known yet. The mated pair takes z 57 to 92, and below it is room for the neck wires' bend. The battery plug has the same space on the +y side.
- **Mini, neck wires to the board:** up from the plug at y -41 to -37.5, then over the battery leg and the board's y 56 edge at board x 69 to 78. hart ends the pack box at y -31 on this side, which gives 67 mm2. With thin-wall wire (nogn: up to 1.32 mm outside for 7 power wires in 20 AWG, 0.99 mm for 10 signal wires in 24 AWG, SAE AS22759/32, from the maker's sheet) the wires need about 39 mm2 including room to put them in. Ordinary wire (I took 2.3 and 1.3 mm) needs about 95 and does not fit. The pack box keeps its +y end and long sides open for hart's wires. Keep at least 45 mm2 free, in case the power wires become 1.5 mm. Thin-wall wire only above the plug; through the neck gryp uses flexible fine-stranded wire.
- **Pro, neck wires:** over the same edge at board x 62 to 85 (z 130 to 153), then down between bulkhead and battery plug, x -44 to -36.5, y -40 to -29, to the plug under the board.
- **Fan:** its lead has a plug at the fan, on both sizes. Assembly: fan and collar into the shell, spine up to just below its seat, join the fan plug, push home, four spine screws, neck and battery plugs, base. Taking the fan out is the reverse. Open the fan plug before pulling the parts apart, never pull on the wires.
- **Pro:** battery plug beside the head board on the -y side, x -60 to -45, y -40.5 to -29, z 73 to 128. Neck plug under the board, x -60 to -37, y -5 to 35, z 49 to 67.
- **Requirement, pro:** the final base keeps a removable rear cap, so the battery plug can be reached without taking the head off its neck.
- **Conflict:** the one-piece base proposal joins the cap to the base. That works on the mini. On the pro it would remove the cap, so the pro needs a two-piece base or another way to the plug.

Space per side on the mini for a loose plug pushed up last, from z 37 to 90, wires' bend included. 1.5 mm to the shell, 1 mm to everything else. The narrowest point is the shell's bottom rim, so the length doesn't matter. `plugpath.rs`.

| Width (x), starting at x -8 | Thickest plug (y), starting at y 30.5 |
| --- | --- |
| 15 mm | 11.5 mm |
| 18.85 mm (Micro-Fit 43020-1201, 9.65 thick) | 11.1 mm |
| 21 mm | 10.8 mm |

## Heat

- **Claim: works up to 30 C. Full power to about 24 C, calculated; some heads step down from about 22 C.** Sizing case: a 35 C room at 25 W, safe but not claimed. The head has no room thermometer. It tells the user whenever it reduces power, not that the room is warm.
- **Warm air from the chest, proposal agreed with rose, not final:** the chest's blower sucks room air in round the neck and blows it out low at the side. Blowing up past the neck would have put 5 C warmer air into the head's intake, about 4 C of room temperature lost. rose's slots go to the front and sides of the neck, closed at the back, where the head blows out. That speaks for grille B; with the low band (A) the chest would more likely suck the head's warm air in. Test: both inlets within 1 C of the room with the head straight, looking up and turned.
- **Steps by the hottest cell** (three sensors: the cell beside the motor in each leg, and the middle one). With nogn and hart, calculated, not measured:

| Hottest cell | Head does | Whole head | Back up at |
| --- | --- | --- | --- |
| 42 to 46 C | fan ramps up to full | 41 W | |
| 45 | charging off. hart's own margin | | 43, after at least 5 minutes, hart |
| 47 | module to a 10 W mode, head says "reduced". *Unproven: NVIDIA's own 10 W mode needs a restart, nogn plans another one* | 36 W | 44 |
| 48 | head moves half of the time, not at half speed | 30 W | 45 |
| 49 | no head movements | 25 W | 46 |
| 50 | lowest power that keeps the cameras on; asks the body to sit | 18 W | 47 |
| 52, hart's warning | cameras off, only once nerv confirms the body sits or stands still | | 49 |
| 54 | clean shutdown, 20 s | | |
| 57 | hart's pack cuts off after 20 s, whatever else happens | | |

- **No flicker:** up again one step at a time, only at the return temperature and after at least 10 minutes in the lower step. Down at once. The 10 minutes are a proposal.
- With a pack plugged in, missing readings count as 50. No pack goes into a head without all three sensors. hart rounds the temperature down, so 54 can be 54.9.

Where the hottest cell settles, aged battery, 25% less air, 900 mm2 of foam working (`settle.rs`):

| Room | 41 W | 36 W | 30 W | 25 W | 35.5 W: half the movements, 10 W mode saves nothing | 30 W: no movements, 10 W mode saves nothing |
| --- | --- | --- | --- | --- | --- | --- |
| 24 C | 46.6 | 43.1 | 38.4 | 34.6 | 41.8 | 37.4 |
| 30 C | 52.6 | 49.1 | 44.4 | 40.6 | 47.8 | 43.4 |
| 35 C | 57.6 | 54.1 | 49.4 | 45.6 | 52.8 | 48.4 |

**Sensor error moves the full-power limit by the same amount.** Warmest room without the 47 step, aged battery. hart says to use 2 C:

| Sensor reads | 2 C too high | 1 C too high | right | 1 C too low | 2 C too low |
| --- | --- | --- | --- | --- | --- |
| Full power up to | 22.4 C | 23.4 C | 24.4 C | 25.4 C | 26.4 C |

- At 30 C the 30 W step still holds with 2 C of error either way. At 35 C and 25 W too.
- **Open: the module's outside.** At 41 W it is calculated at 74 to 76 C in a 24 C room and 80 to 82 C at 30 C. The target of 75 has no source, NVIDIA's module sheet is still missing.
- **Air steps, proposed to nogn.** Their hardware cut switches everything off at 57.9 to 61.5 C at the sensor by the fan, and air warms up long before the cells do. Calculated air into the fan: 57.5 C at 41 W in a 30 C room, 62.5 at 35 C, 51.5 at 24 C; at 25 to 30 W and 35 C 48 to 52 C. So: 53 C as the 47 step, 54 half the movements, 55 none (first 54 to 56; 1 C lower is proposed, see the next line).
- **Slows down before it switches off** (`airrun.rs`, 30, 32 and 35 C rooms, step sensor 0.9 C low, cut at its earliest 57.9 C, air up to 3 C hotter than calculated, 10 W mode working or not): with steps at 53, 54 and 55 and the software reacting within 5 s the cut never fires. With 54 to 56 it fires in 2 of 24 cases, both at 35 C. If the software takes 30 s, it can fire at 30 C too. With 10 s of delay in the sensor itself it never fires at 30 and 32 C, in 2 of 8 cases at 35 C; with 20 s it still holds at 30 C, but only just. So: sensor 10 s at most. **Open until tested: may switch off at 30 C.** nogn agrees with the steps, but `TH1` is only good to 3.7 C, so they need a second, digital sensor (about 0.5 C, not drawn).
- **Where the air sensors go:** not on the board. It sits before the fins, where the air is about 44 C when the fan gets 57.5. Proposal for the mini: both just behind the fan at x -67, y 0, z 108, on an arm of the fan holder, wires through the fan's plug. Not drawn, not agreed. No spot for the pro yet.
- **Chip steps from nogn,** starting points to stay ahead of NVIDIA's 99 C: 85 fan at full, 90 as the 47 step, 94 as the 50 step, 97 clean shutdown. The highest step of cells, air and chip wins.
- **On USB-C the 10 W mode starts at 44 C** and the head says "reduced so it can charge". Back at 41 C after at least 10 minutes (proposal).
- **Fan failed, or 25 W isn't enough:** the steps go on to 50, 52 and 54, and 54 is a clean shutdown of 20 s. From 54 to 57 C the cells need about 100 s at 47 W (hart) and at least 8 minutes at 25 W, so the shutdown ends before the pack cuts off. If a sensor reads 2 C low, the pack reads the same sensor, so the order stays.

### Charging

hart's numbers: 45 C is hart's own margin, the maker's sheet allows 0 to 60 C ambient for charging. After a stop at 45, charging starts again at 43, after at least 5 minutes. Today's firmware still says 40. At most 2 A, 0.4 to 0.5 W in the cells and up to 2.5 W in the charger. Sensor error: use 2 C. `charge.rs`, calculated.

Hottest cell, aged battery, 25% less air, 900 mm2 of foam. "Paused" on the neck needs nogn's 12.0 V rail to carry the head, open for a nearly full pack.

| Room | Load | Battery only | USB-C, 2 A | Neck, charging | Neck, charging paused |
| --- | --- | --- | --- | --- | --- |
| 24 C | 41 W | 46.6 | 39.2 | 39.8 | 36.3 |
| 30 C | 41 W | 52.6 | 45.2 | 45.8 | 42.3 |
| 30 C | 36 W | 49.1 | 43.0 | 44.6 | 41.2 |
| 30 C | 25 W | 40.6 | 37.4 | 40.2 | 36.8 |
| 35 C | 41 W | 57.6 | 50.2 | 50.8 | 47.3 |
| 35 C | 25 W | 45.6 | 42.4 | 45.2 | 41.8 |

- **USB-C gives at most 2 A at the battery's voltage, head included: 18 to 25 W** (hart). So it only charges while the whole head uses less than that. At 41 W the cells still give 1.8 A, at 36 W 1.3 A, at 25 W about 0.3 A. A figure of 32 W went round for a while; it's wrong.
- **Neck:** includes up to 0.8 W from nogn's new diode. The 12 V rail stays at 12.0 V. While the pack is above that, the cells carry the head: then "Battery only" holds, for a short time. Below that they carry almost nothing.
- **Fan stopped, 41 W, 30 C room, rough guess** (`fanstop.rs`): after 60 s the air at the board is at 56 to 65 C, the module's outside at 85 to 94, the cells 1.4 to 1.9 C warmer. nogn's cut from missing fan pulses comes after 40 to 50 s.
- **Trap at 30 C on USB-C, fixed with the restart at 43:** with 40, a paused head on the cells alone would only cool to 40.6, never start charging again and run the battery down with the cable in. USB-C also has its own step at 44.

Working cell for the mini: Molicel P28A, 30 mOhm new and 45 mOhm aged. The aged figure is a guess, and no cell has been measured. `p28.rs`.

**The one room table for the mini. PROVISIONAL until the base's air intake is drawn and checked.** hart's documents link here. No charging, 25% less air, slow motion without a break, no plate, middle guesses for the motor's heat, new / aged battery, fan at full rated speed. Rounded down. `airtable.rs`, all calculated.

**Update, base in halves: 948 mm2 of slots.** 24 C room, 41 W, aged battery, 900 mm2 of foam: cell 46.7 C (step at 47), air at the fan 51.8 (step at 53), module outside 76.5 (target 75, no source). With 75 as a hard limit the room limit at 41 W is 22 C for grille B and 15 for A with 900 mm2 of foam, 24 and 17 with 1,200. So: "about 22 to 24 C for B, 15 to 17 for A, calculated". The lost area is worth 0.3 C, foam that works everywhere about 2 C.

**Foam on ridges, planned.** Foam lifted 1.5 mm off the bars, on ridges along the two ties and the rim, so air spreads under it (`ridge.rs`: 1.1 Pa sideways at the wide seam bar, 1.3 through the foam). Foam then has to be 5 mm thick instead of 6.35. About 1,600 mm2 work. With 948 mm2 of slots, B, 41 W, module target 75: 25 C clean, 24 with dust doubling the foam's resistance, 21 with four times, 16 with eight times. Calculated.

- **How the head notices dust, proposal:** same power and same fan speed, but the air at the fan gets warmer compared with the board. It then asks for cleaning instead of only slowing down.
- **Cleaning:** vacuum from below through the slots, base stays on. Taking the foam out and washing it needs the base off.

| Case | Battery load | **Slots, 1,224 mm2, dust foam 1,200 mm2 effective: use this** | Old assumption, 1,008 mm2 and 2,700 of foam | Round holes left between the old ribs, 693 mm2 |
| --- | --- | --- | --- | --- |
| 15 W mode, everything on, 33 W heat in the head | 41 W | **24 / 24 C** | 26 / 26 C | 24 / 24 C |
| 10 W mode, realistic, 28 W | 36 W | **31 / 29 C** | 32 / 29 C | 31 / 29 C |
| 10 W mode, worst case, 39 W | 47 W | **24 / 21 C** | 25 / 21 C | 24 / 21 C |

- The first column is careful on purpose: 1,768 mm2 of foam fits, but the bars cover about a third of it. With all of it working the limits are 1 to 2 C higher.
- **The table holds only for the round grille at the back (version B).** With the low band (version A) the same head stops at 19 C at 41 W, 29 / 28 at 36 W and 17 at 47 W, because the air has to squeeze through a 540 mm2 gap and more of it is drawn back in.
- **How much intake is enough:** 1,008 was a rule of thumb. From 693 to 1,008 mm2 the limit rises by 1 to 2 C, from 1,008 to 2,000 by another 1 at most. Above about 1,000 the grille, the fins and the foam decide.
- Fan flow, clean: 1.43 l/s at 693 mm2, 1.52 at 1,008, 1.55 at 1,224, 1.61 at 3,000 (foam 2,700). With 1,224 mm2 and 1,200 of foam 1.44.
- An aluminium spine is only the fallback, if the bench shows the motor hotter than calculated. It would give up to 1 C (`spineplate.rs`). The spine stays printed.

Run time at 47 W, from hart, down to nogn's clean shutdown: about 31 min new and 25 aged with the pack's measured resistance, 21 and 17 with nogn's interim limit of 3.60 V per cell.

## Yaw motor beside the battery legs, mini

`yawheat.rs`. From RobStride's manual: standby at most 0.9 W, 1.48 N m per A. Guessed: heat loss at the housing, air 5 C above the room beside the motor, friction when turning slowly. Heat flowing into the neck is left out, which makes the result too warm.

| Middle guesses | Motor heat | Housing, 25 C room | Housing, 35 C room | Cell beside it |
| --- | --- | --- | --- | --- |
| Standing still | 0.9 W | 38 C | 48 C | +3 C |
| Holding the heaviest mini head lying flat, 0.19 N m | 0.9 W | 39 C | 49 C | +3 C |
| Slow motion without a break | 1.5 W | 44 C | 54 C | +5 C |
| Slow motion, with an aluminium mounting plate of 60 cm2 a side | 1.5 W | 38 C | 48 C | +3 C |

- The guesses matter a lot: kind ones give 35 C for slow motion in a 25 C room, harsh ones 64 C.
- An earlier version used 0.48 N m, by mistake from the pro's 2.6 kg head. The mini's head is about 1.1 kg, at most 1.4 (`minimass.rs`).
- **45 C can't be promised.** In a 35 C room the air beside the motor is already near 40 C.
- An insulating sheet in the 1.5 mm gap takes only about a quarter off, because still air already insulates well. Taking the heat away through a metal mounting plate helps more.
- **Place for the plate:** a flat one of 60 cm2 a side has none. Best candidate is the spine wall itself in 2 mm aluminium, with the motor bolted to it: 34 cm2 a side between the battery legs, in the air channel. That brings the housing from about 44 to 41 C in a 25 C room, counting the motor side only. The leg holders must stay plastic, so the wall doesn't heat the cells. Not drawn yet.
- The temperature sensor on the cell next to the motor decides, not the one on the middle cell.
- Measure one RS00 on the bench before the pack is fixed.

## Can it be put in and taken out?

Check every layout, mini and pro, with fan, plugs and cables in place:

- `putin.rs` against the exported mesh.
- `putin2.rs` straight from the numbers in the Loon source, without a mesh. Needed because a closed mesh can still have the wrong shape.
- Taking out is the same path backwards. Tilting the parts isn't tried. The battery leads are a guessed loop at the top end of the board, in `putin.rs` only.

| Shell | Result |
| --- | --- |
| Mini in #62 | Doesn't go in: fan against rear base posts and chin stop |
| Mini on this branch | Goes in with 1.5 mm to spare by the fresh mesh, with pack box, wires and the board's halves of both plugs in place, and 1 to 1.5 mm rounding on the top corners of pack box and board. The numbers check now says 1.0 mm at the wire bundle and 1.25 at the board's top corner. It grows every part as a square block, which is too strict at slanted walls, so the mesh figure is the true distance there |
| Pro in #62 | Doesn't go in: a 60 x 60 x 25 fan behind the cooler hits the rear base posts by about 7 mm |
| Pro on this branch | Goes in with 1.5 mm to spare, plugs attached, by the numbers and by the fresh mesh |

**The shells on this branch are trials and must not be printed.** They stay out of #62 until Cam answers on the base.

**The opening, and so the outside, is the same as in #62 on both sizes.** What makes the room:

- **The fan is fixed in the shell** and goes in first, alone. The rest slides up in front of it. Mini: x -63 to -53, z 67 to 117. Pro: x -92.5 to -67.5, z 82 to 142. That leaves 2 mm (mini) and 1.5 mm (pro) between fan and cooler, to be closed with a soft lip. How the fan is held isn't drawn yet, and its lead needs a plug.
- **Mini:** No rear base posts, no chin stop, front spine posts at x 19.5 instead of 16. The one-piece base is a condition, and it's then held at the back by the rear spine screws; the base file still shows its old rear posts. Battery legs at y 33.1 instead of 33.5.
- **Pro:** rear spine posts at y 48.5 instead of 46. Chin stop, rear base posts and two-piece base stay. The brake space ends at y -39.5 instead of -45, because it has to pass the front spine post.

**Fan holder, mini, idea only:** a frame around fan and soft ring, two screws from below into shell posts under the fan (x -57, y +-17, up to z 66), two pins on top into ledges at z 119 to 124. The whole space x -63 to -53, |y| 25, z 55 to 125 was kept for it in both put-in checks: still 1.5 mm by the mesh.

## Space for nogn's input coil

Module side of the board, checked with everything else in place by the numbers:

- **Lower end of the board, on both heads:** up to 10 mm high over the whole width |y| 25, 14 mm for |y| 20 on the mini, 13 mm for |y| 20 on the pro. nogn places it at board x 0 to 11, y 8 to 48, 11 mm high, with the module and heatsink 3.5 mm further up. Both put-in checks pass with that on both sizes. Nothing over the board's lower edge: the pro's neck plug space ends 1 mm below it. The heatsink is then 3.5 mm off the fan's centre; the effect isn't calculated. Best place: cool air comes in there, and it's below the fins.
- **Top end:** also 10 mm high, but neck wires and battery leads leave there on the mini.
- **Long edges, mini:** no. The spine's rear posts pass there, and tall parts block the air into the fins.
- **Back:** no spot with 6.5 mm of height on the mini. 3.4 mm at most.

## A second board for nogn

nogn's parts don't fit on 85 x 56 mm. Checked with plain boxes against the numbers in the shell source (`board.rs`, `putin2.rs`), nothing drawn. Not in the check: holder, plug, microphone board. The cameras are a guess, 20 mm deep.

| | Mini | Pro |
| --- | --- | --- |
| One board, 95 x 56 | **No.** Upwards 134 instead of 132.5 leaves 0.5 mm, 136 doesn't fit. Downwards its edge would sit in the foam and 2.5 mm deep in the base's bars | Yes, grown upwards to z 163, 1.5 mm to spare |
| Second board, 45 x 30 | One spot: upright above the yaw motor, x 12 to 21, y -22.5 to 22.5, z 97 to 127, **at most 9 mm thick in total**. 1.0 mm to spare on the way in, as today | Yes, 12 mm thick, lying above the crosswise cells, x -13 to 32, y -15 to 15, z 150 to 162 |

- **Still air in both spots:** about 40 C above the air around it per watt (hand estimate). So at most 0.7 W, and only cool parts move. Converters and the 48 V switch stay in the airflow.
- **No metal path** for 2 to 3 W: spine and shell are plastic, the yaw motor belongs to the robot's frame and sits beside the hottest cells, and a strip over the pack would block it.
- **No extra heat:** the 33 W in the sum are 15 for the module and 18 for everything else. nogn's 15 W, converters included, fit in there. Every watt on top warms the air at the fan by about 1 C.
- **Cable to the main board, chosen:** one flat flex cable, 21 x 0.3 mm, around the outside of the -y battery leg with 0.5 mm of air to the pack, top edge at z 118.5 at most. It stays plugged in when the pack is changed, and needs clips. 1.0 mm to spare on the way in, before print tolerance; 1.0 after it is the aim. The second board carries monitoring, CAN and Ethernet, 0.4 W, 0.6 at worst.
- **The 48 V neck wires still cross above the battery leg,** so they must be unhooked and folded aside before the pack lifts off. They can be live. To be drawn: a hook, a tough sleeve, and a pack holder that doesn't close while a wire lies underneath.

## Insulated from the robot's frame

Rule from the coordinator: the robot's metal frame may touch GND only on nerv. In the head the yaw motor belongs to the frame. Shell and spine are plastic, which speaks against the aluminium spine.

| Part | State |
| --- | --- |
| Heatsink, module standoffs | mini insulated; pro to be checked against the metal strips and through-bolts at the neck, once drawn. gryp's neck isn't safely tied to the frame yet, don't rely on it |
| Cameras | open, holder not drawn. Plastic holder, and a cover in front of any metal |
| Wi-Fi antennas, microphone board | open, not drawn |
| Speaker | not confirmed: the cup is open at the back, towards the yaw motor. Needs a plastic back |
| USB-C | **neither shell has an opening** |
| Fan | insulated on the mini by its plastic holder; pro not drawn |
| Battery cells | live. Closed plastic all round, 1.2 mm wall planned by hart, 21.6 mm outside |

Pack in a fall: 220 g at 150 times gravity, about 325 N, doubled for the plastic (hart, from the UN 38.3 shock test). No proof for a real fall, a drop test has to follow.

Fan, from Sunon's catalogue 255-E: G99 is automatic restart plus a speed signal, two pulses per turn, at most 13.8 V on the signal wire. No PWM version in this size. 12 V, 70 mA, wires 295 mm. The lowest running voltage and the frame's material aren't given.

## Drip lip

- **Mini:** `../loon/skul-mini-fan-collar.loon`, a soft ring between the fan and the round grille, about 1.9 cm3. It widens from 24 mm radius at the fan to 26-29 mm at the wall, so nearly all the holes stay open.
- Its floor slopes down to the grille at 30 degrees and meets the wall at z 64.0. The lowest holes reach down to z 62.4, so water runs out there.
- It's drawn for grille version B. It goes in with the fan, so it isn't in the way of the rest.
- **Pro:** all openings face down, so it needs no drip lip there, only a seal between intake and outlet.
- The ring must not swell or droop when hot, and must not reach the fan blades. It sits on the outside of the fan's frame and widens away from the blades. The material needs a heat rating well above 60 C and its own flame rating; a stiff backing ring at the fan side is the way out if it's too soft. To be shown on the bench: an hour at 60 C, then check the gap to the blades.

## Shutdown

- The computer that plans the body's motion sits in the head. The head does the sit before it shuts down.
- Shut down only after "done" from a sit: nerv's "joints still" and the head's "sitting". Wait for nerv's confirmation 3 s in total, not per try.
- Fan stopped: start the sit at once, cancel it if the fan comes back. Head off by 30 s, nogn's hardware cut after 40 to 53 s.
- The fault message for a stopped fan says "let the head cool". A spot on the shell may briefly reach 50 to 52 C.
- `fanstop.rs`, 35 C room, highest load kept up to the cut at 53 s: the shell's average rises to about 46 C on the mini and 43 C on the pro. A hot spot may be about 6 C higher on the mini, so briefly around 52 C. With the load dropped to 20 W it's about 44 and 50. The later cut adds about 1 C.
- Cell at 54 C: up to 50 s for the sit and 20 s for the shutdown.
- All these times are unproven. Nobody has measured a sit or a shutdown.
- Until a safe end without the head is proven, the robot walks only with an overhead support.

## Base, mini one-piece: air slots and stiffness

`basefem.rs`: elastic calculation with small blocks. Printed PC at 60 C (1,870 MPa, guess), layers ignored, held at the four screw posts, 50 N from below on 10 x 10 mm. Control: a plain beam comes out 9% stiffer than the book says, so add about a tenth. It replaces the hand estimates in `basestiff.rs`, which were too kind at the rear edge and too harsh at the wires.

| 50 N on | Three ribs, round holes, 693 mm2 | Slots and deep bars, 1,224 mm2 |
| --- | --- | --- |
| Strip on the wire side | 2.2 mm | **0.6 mm** |
| Rear edge | 2.5 mm | **0.7 mm** |
| Front corner beside the chin | 1.6 mm | **1.3 mm** |

- **Slots 3.5 mm wide, bars 1.5 mm wide and 7 mm deep** (z 33 to 40), fore-aft, behind x -13. The bars are the ribs. A tie across the back joins the rear posts.
- **Rib along the plate's edge on both sides,** 2 mm wide, outside the plugs: z 40, and z 44 between x -7.5 and 13 where no battery leg is above. It replaces the rib at y +-35, which ran into the battery plug's space (z 37 up) on the +y side. That was a mistake in the earlier drawing.
- **The neck wires** cross between two ties at x -10 and 13. Everything stays outside r 33, so gryp's coil has r 31.5 up to z 40. From z 40 to 42.4 it's r 29.5, once the spine's lower ring is lifted out of there.
- Neck hole stays r 31.5, top edge bevelled 1.5 mm. r 36 would open the ring at the front and cut into both front screw pockets (`r36.rs`, `sect.rs`).
- **Print direction: flat on z 33, bars up.** It's noted in the Loon file.
- **Dust foam** lies on the bars, z 40 to 46, with the battery legs cut out: 1,768 mm2 (`foam2.rs`).
- **Neck gap:** air also gets in between neck and head. It isn't counted, and it bypasses the foam.
- No opening in the shell is needed for the intake. From below the base shows slots instead of round holes.
- The rear screws are shared with the spine: base post, spine ear, shell post.
- The pro isn't covered: there the load goes through metal feet, see `LIFT.md`.

### Two halves

The one-piece base can't come off over gryp's ball (r 35, hole r 31.5), so it gets split front to back at y 0. Agreed with the coordinator if it stays stiff enough. Cam sees a picture of the seam first. Not drawn yet, calculated.

- **Coming off** (`halfout.rs`, exported shell and base, straight moves, 0.5 mm of air): a half is free after a drop of 13.6 mm, at 13.0 the front screw posts still catch. With front posts 2 mm shorter it's free at 12.0. gryp's drop is 15.2 mm, 13.6 at worst. So: posts 2 mm shorter, the shell's bosses 2 mm longer, hole stays r 31.5. The bosses aren't changed yet.
- **Give under 50 N** (`basefem.rs`, shape from an export with open edges, so provisional):

| Where | One piece | Halves, loose seam | Halves, tongue and groove at the rear |
| --- | --- | --- | --- |
| Under the neck wires | 0.32 mm, 12 MPa | 0.33 mm, 13 MPa | 0.33 mm, 13 MPa |
| Middle of the rear edge | 0.44 mm, 14 MPa | **1.57 mm, 32 MPa, 20 across the layers** | **0.73 mm, 19 MPa, 10 across the layers** |
| Front, beside the chin | 0.35 mm, 15 MPa | 0.70 mm, 19 MPa | 0.69 mm, 19 MPa |

- The rear needs the tongue and groove: 1 mm thick at mid height, x -57 to -27. The halves are pushed together below the shell and go up as one. Each half on one screw is still being calculated.
- **One screw loose** (push on the seam at the rear, 50 N): with tongue and groove a half without its rear screw gives 3.4 mm at 35 MPa, 23 across the layers. Without its front screw 0.75 mm at 20 MPa. With a plain seam the rear screw was vital (74 mm on paper). Pushing on the loose half's front and side is still being calculated.
- **Drawn as `skul-mini-base-halves` (export running):** middle bar 5.2 wide for the joint, tongue 2.0 high and 1.9 deep, slots moved outwards. Air intake 948 mm2 instead of 1,067, calculated. All stress values above are from the shape before that and get repeated on the final files.
- The neck wires cross the hole's edge about 30 mm away from the seam.
- **Joining:** below the shell, between 12.0 mm down (front posts) and 13.6 mm down (gryp's worst case), with a straight sideways push. Then up as one. Needs a stop or mark at 13 mm.
- **Coil clamp** on the spine, not on the base: an arm down from the spine's lower ring, at most to r 31. gryp's bundle: four strips on edge, 1.2 thick, 4.6 high, r 27.9 to 29.1, z 33.1 to 37.7. I asked for the end on the -y side at the wire guide instead of the back. Open: the strips have to turn upwards across their wide side.
- **Coil end, gryp's new leg** (sketch): at x 4 to 8.6 straight up to about z 38.5, outwards under the yaw motor, then up at y -30.7 to -31.9. Clamp on the leg at z 33 to 37, from above. The spine's lower ring needs a notch at x 3 to 9.6. The neck plug may move onto gryp's board, -y first, the old battery plug space on +y as fallback; nogn is asked. Keep both spaces free.

**Final trial files, `skul-mini-base-halves.loon` and `skul-mini-shell-fan.loon`** (replaces the values above for the halves):

- Each half has three screws: front, outer rear (shared with the spine) and **a second one at the rear, x -55.7, y +-9.0**, into a post of its own in the shell. So a single lost screw doesn't matter.
- Counted in the exported files (`holes.rs`): 28 slots with 923 mm2, 6 screw holes of 3.4 mm, one neck hole of 63 mm. Both halves closed, one body each.
- Free after a drop of 12.0 mm. Neck wires 2.0 mm away from the base (`wiremesh.rs`). Fan and holder go in alone first, with only 0.3 mm in the last step.
- Ridges 1.5 mm high for the dust foam, on the two ties and at the rear.
- **Outside against the approved files (`outside.rs`):** closed skin within 0.1 mm. More only at faults in the old files: a step of up to 0.5 mm at the chin's lower edge, and the old back plate sticking 1 to 3 mm out through the cap at the rear corners. Beside the outer rear screws the base is cut differently, 6 mm deep, 5 mm2 each. The small round holes have the shape from #62.
- Head around the neck's axis: 0.0021 kg m2 at 1.39 kg, the balance point 14 mm behind it (`spin.rs`). Lowest point inside r 44 round the neck at 38 degrees down: 4.3 mm above the tilt axis (`neckring.rs`). rose relies on the underside at z 33: tell rose before it ever comes lower.
- **One screw missing (`basehalves.rs`, final files, all runs settled).** Pull across the printed layers in MPa, goal at most 10, screws without play / with 0.4 mm of play. Pushes are 50 N upwards on 10 x 10 mm. PC at 60 C, elastic, calculated:

| Missing | Rear end | Rear edge, side | Middle of the rear part | Beside the chin | Fall, 150 g |
| --- | --- | --- | --- | --- | --- |
| none | 1.4 | 1.1 | 5.5 | 8.2 | 1.1 |
| outer rear | 1.5 / 1.5 | 1.3 / 4.7 | 7.7 / 7.9 | - / 8.8 | 4.7 |
| second rear | 1.7 / 8.1 | 1.3 / 2.9 | 5.4 / 5.8 | - / 8.2 | 1.2 |
| front | 1.4 / 1.4 | 1.3 / 1.3 | 5.5 / 5.7 | **9.1 / 7.8** | 7.2 |

- "-" is not run. Highest is 9.1, close to the goal. With a front screw missing the half gives 2.8 to 3.4 mm beside the chin, so it shows. Where the loose half presses on its post, a small spot reaches 46 MPa in all directions together. The 10 MPa itself needs a printed test piece.
- **Turn motor with the fan stopped (`fanmotor.rs`, EL05, rough):** air 57 C at the cut in a 30 C room, 62 at 35 C, above 50 for about 7 and 14 min. The bare case gains 2 to 5 C, at most 72. In normal use the motor sits by the intake, about 4 to 8 C above the room. Not measured, cage not included.

## Inner frame, mini, with the EL05 as turn motor

Planning basis from the coordinator: EL05, nothing bought. Positions from the maker's 3D model, no real motor measured. Of the frame only the part round the motor is drawn, roughly.

- **Motor:** body r 23, z 41.4 to 85.4. Four M3 in the back on r 19.25 hold it, at 30.5, 120.5, 210.5 and 300.5 degrees from +x towards +y. 9.9 mm of room above it under the middle cell. Fixing for 10 N m, about 130 N per screw. gryp's turn stop sits in front (block at +y, about +-53 degrees).
- **Motor plug at 67.5 degrees,** z 75 to 80: about 17 mm free outwards over 14 mm of width, up to the camera's guessed space. The two places at the back have 14, the other five 6 or less.
- **The board goes 1 mm lower,** z 46.5 to 131.5, asked nogn. Its upper corners were the tightest spot, not the motor. To spare on the way in, before print tolerance (`putin2.rs`): 1.5 mm instead of 1.3. With the pack also 1 mm lower and board and pack 1 mm further forward it would be at least 1.7; not needed so far, and it's hart's part too.
- **Nogn agreed to the lower board.** The second board moves too, see below. The pack goes 0.5 mm lower, so the battery legs end at z 115.0 and the 48 V pads start at 115.5. Still 1.5 mm to spare with all that and the motor cage in place, before print tolerance.
- **Second board lower still, z 94.5 to 124.5,** nogn's wish: both flat-cable connectors with their middle at z 104.5 (x_n 58.0), so 2 mm stay free up to the 48 V pads. nogn's trial layout still has to confirm it. Rails: z 91.5 to 94.5 below, 124.5 to 126.5 above. A 3 mm upper rail out to x 21 costs 0.1 to 0.3 mm on the way in. Motor screws under the lower rail need low heads (top at about z 90.4).
- **Part round the motor, rough** (`skul-mini-motor-cage.loon`, one closed body): cage r 24.0 to 25.4 with 19 windows 4.5 mm wide, a plate on the motor's back, a ring r 24.0 to 26.9 at z 38.7 to 42.4, two front ears. Nothing inside r 23.8 below the motor, for gryp's turn stop. Gaps in the exported file (`meshgap.rs`, `wiremesh.rs`): neck wires 1.0 mm, base 1.8, shell 0.6 beside the ear posts. Missing: battery holder, clips, board rails, rear uprights, a cover for the wide opening at the plug.
- **Lower half, rough** (`skul-mini-frame-low.loon`, one closed body): the motor cage plus two uprights at x -28 to -20, y +-12 to 21, and feet to the rear ears. **The battery stands on two seats at z 70,** with a shoulder on the inner side of each leg's housing. Asked hart, not agreed. In a fall 650 N on two seats of 8 x 6.4 mm: about 6 MPa, pressing the layers together.
- **Trapped wire, plan:** the seats are the only places where the battery rests on the frame. Everywhere else a wire of 2.5 mm has room above or below. So a wire can only be crushed on a seat, and there it lifts the shoulder and the bar on top doesn't close. The bar isn't drawn, so the smallest wire it catches isn't known. A single AWG 20 wire is only about 1.3 mm thick.
- Gaps in the exported file (`framegap.rs`, `meshgap.rs`): battery legs 0.9 mm, board above the feet 0.75, foam ridges 1.25, neck wires 1.0, shell 0.6 beside the ear posts. Four windows of the motor cage are gone behind the uprights. The feet cross the 5 mm dust foam, so it needs two more cut-outs, roughly 200 of 1,768 mm2.
- **The cage makes the motor warmer** (`fanmotor.rs`, guess): with 40 % of its side open 85 % of the bare heat loss is left, closed 75 %. At 1.5 W in a 30 C room the case then has 60 or 63 C instead of 56. With the fan stopped in a 35 C room it reaches at most 76 or 80 C with the harsh guesses, instead of 72.

## Opening the mini, with the rear screws shared

By hand, not tried. The two rear screws hold base, spine and shell together. With the base off, only the two front screws hold the spine, the battery and the yaw motor.

- **Head upside down: holds.** The spine's four ears lie on their posts and the weight, at most 1.4 kg, presses them on. The front screws only stop it from sliding.
- **Head upright without the base: not allowed.** The rear end hangs on the two front ears: about 0.4 N m, 8 MPa in the ears and 1 mm of droop, before any bump. Fine for a moment, not for working on it.

Steps:

1. Robot sitting or supported. The head may stay on until step 5.
2. Take the head off the neck: it separates at the chuk in the chest, with ball and both neck motors staying on the head (gryp, not proven yet).
3. Lay the head upside down in a soft ring or a folded towel, so that it can't roll.
4. Remove the four base screws and take the base off. **Not possible with a one-piece base:** gryp's ball has r 35, the hole r 31.5, so it only drops 15 mm. It has to become two halves, split at y 0. Being calculated. Then unplug the neck.
5. Choose "battery swap" on the head. It shuts down and switches the pack off (planned, nothing built). hart's list in `battery/README.md` is the one for users.
6. Remove the two front spine screws and lift the inside out, opening the fan plug on the way. Lay it on a soft cloth on its side. Tap the pack's button: four LEDs blinking slowly together mean off. Handle the battery plug as live all the same.
7. Going back: battery plug into its cradle, inside with the fan plug, two front spine screws, neck plug, base, four base screws. Only then turn the head upright.

## Inner frame, mini, second version: battery on four posts above the motor

ROUGH, do not print. `loon/skul-mini-frame-low.loon`. Calculated, nothing measured. Replaces the seats at z 70 and the slotted cage further up.

- **Battery:** four posts, 9 mm across, top z 92.5, at (-22, +-14) and (4, +-21), 4 mm deep in pockets in hart's housing with 0.4 mm of gap. A wire across a post keeps the pack 4 mm too high, so the bar can't close. Loads from hart: 240 g, 710 N with the doubling, balance point x -13.
- **Cage:** 40 diamond windows, 8.75 mm square, instead of 19 slots. 44 % open (40.5 % with nothing within 5 mm behind it), gryp needs 40. 12 mm finger: doesn't pass an 8.75 mm square, probe check still to come.
- **Why not slots:** at 10 N m on the motor they gave 7 mm and 79 MPa across the layers. Now 1.1 mm and 34 at the worst spot.
- **Windows must not have a corner exactly on one of the cylinder's facet lines,** hence the odd 68.4 degrees.

| Load, 710 N or 10 N m | Give at the posts | Stress, all but the worst 1 in 1000 | Across layers, same |
|---|---|---|---|
| motor twist | 1.1 mm | 28 MPa | 11 |
| side, bumper at z 124 after 1 mm | 1.7 | 35 | 14 |
| front, same bumper | 0.7 | 11 | 7 |
| **straight down** | 2.1 | **60, too much** | 19 |
| side / front without a bumper | 8.5 / 10.9 | 122 / 186, breaks | 66 / 110 |

- **Bumpers are needed:** about 670 N to the front, 400 to the side, onto the shell. Upper half taken as rigid, shell not calculated yet.
- **Straight down is open:** the plate under the board can only be 4.1 mm thick and sinks 1.9 mm at its edge. Plan: a stop on the base's bars, 1.0 mm below it.
- **Gaps (file):** motor stop r 24.0, battery legs 1.83, under the board 1.50, base 0.67, holder over 6, shell 0.50 beside the front screw posts, where it's screwed down.

**Exported file checked to 0.06 mm** (`shapefine.rs`, sha256 158cf11510e0bf50): 4 million points on its surface, none further from the drawn shape.

**Proposed, waiting for the coordinator: two steel strips under the board** (`framestrip.rs`), hard spring stainless steel, 2 x 17 x 26 mm, z 42 to 44, x -46 to -20, |y| 12 to 31. Replaces the stop on the base: at the real load of 355 N the plate sinks 0.9 mm, the stop would sit 0.3 to 1.7 mm away. With strips, a gap in both fins at z 53.5 to 80.5 for the SSD, and a 2.0 mm cage wall: straight down 37 MPa and 10 across the layers, front 11 / 7, side 26 / 11, twist 20 / 8 with one corner at 23. Without strips the gap gives 81 / 35. Steel up to 660 MPa beside the ear.

**Bumpers into the shell** (`shellpush.rs`), pads at z 113 to 121, below the 45 degree slope; shell held at its four posts. Across the layers: 670 N front 13 MPa, back 11, 400 N side 14 with a 32 mm pad (24 with 14 mm). About 1.5 mm of give.

**Battery above the motor:** at 35 C room and 25 W the hottest cell is near 46 C without the motor's new place. By hand, a motor case at 70, 75, 80 C brings it to about 52, 54, 55 C. Aim 70, limit 75.

**Decided by the coordinator (22 Dec):** gap in both fins, 2.0 mm cage wall, no stop on the base. Strips in 2 mm titanium (Ti-6Al-4V, at least 825 MPa proof strength on RS PRO's sheet for 2 mm) if the calculation with loose screws holds (`framescrews.rs`); spring steel 1.4310 is listed only up to 0.8 mm by Matthey and Alleima, and is magnetic when rolled hard.

**Weight (`minimass2.rs`):** 1.09 kg expected, 0.92 to 1.30, balance point x -10, y -1, z 84. gryp and rose design with 1.30 until parts are weighed.

**USB-C and recovery pinhole:** back, z 49, USB-C at y 0, pinhole y -13, service only, under a cover (Cam, 22 Dec). **No microphone switch** (Cam): the head has no hardware way to mute the microphones, so no text may promise one.

**Pack, offered to hart (22 Dec, `putin2.rs` logic with the exported mesh, plain boxes):** middle cell at x 0.5 instead of 0.1; leg ends at z 41.5, so 1.7 mm to the base, about 0.4 in the worst case. The box may grow forwards to x 10 at y -27 to 30, z 117 to 126.5: still 1.5 mm on the way in. Longer at +y by 1 mm leaves 1.2, by 2 mm less than 1.0. Upwards no, plug from z 128.

**Pack boards, 22 Dec, plain boxes on the way in, calculated:**
- Mini: hart's box z 116 to 126.5 up to y 34.7; from y 34.7 to 36.2 only up to z 125 (at 126.5 just 1.0 mm is left). The front extension to x 10, y -27 to 30 may start at z 116 too: 1.5 mm.
- Pro: hart's board 66.5 x 35.5 x 10.5 at x -13 to 22.5, y -33.25 to 33.25, z 137 to 147.5, together with the second board at z 150 to 162: 1.5 mm. Checked against six cells. Three or six cells in the pro is open, the coordinator decides.

**Loose titanium strips, 2 mm (`framescrews.rs`), calculated:**
- Straight down, 710 N: doesn't hold. Across the layers 25 MPa (1 in 1000), 42 at the fin gap's lower corner, limit 22. Plate sinks 2.4 mm, fins move 2.3 mm towards the board, rear ear screws pull about 1,000 N. Titanium 704 of 825 MPa (RS PRO 0851489, minimum on the data sheet).
- Twist, 10 N m: 9 MPa (1 in 1000), 26 at the front gussets' top edge (11, 24, 58), limit 11. Bottom end of the cage comes 0.46 mm closer to the motor axis, 0.06 lower.
- Next: 3 mm titanium (`tz=41.2`).

**Room for gryp's slip ring:** cage r 24.4 at z 38.7 to 41.4 agreed, 24.6 proposed. Nothing below z 38.7 there: chip disc r 27.0, z 37.5 to 37.8.

**Head board, upper edge, module side:** KiCad x 79 to 84, y 6 to 42 stays free for nogn's test points, the text "ORIN NX ONLY" and its red light. Upper board holder only at y below 5 and above 51. The light is checked before closing, with a 300 mm service extension for fan and sensors.

**Pro, three cells (3S1P, coordinator, 22 Dec), plain boxes, 1.5 mm on the way in:** cells along y, axes at z 122, x -19, 4 and 27 (23 mm apart, hart). Case x -31.5 to 39.5, y -38 to 38 (39 also works, 40 doesn't), z 109 to 135.5. hart's board above it, x -13 to 22.5, y -33.25 to 33.25, z 136 to 149.5. nogn's second board stays at z 150 to 162. The space of the old upright cells stays free. Open: where hot gas goes if a cell vents, on both heads; the ends point to the sides at y about 39 on the pro, keep that free.

**Fan and sensor cable (nogn):** each air sensor gets its own return wire, not shared with the fan's ground, so four wires plus the fan's; same for the 300 mm service extension. Head stays off during the light check: check both plugs of the extension first. Plug type and pin order come from nogn, don't order plugs yet.

**No live cells in any head, mini or pro (coordinator, 22 Dec), until the way out for hot gas is settled.** Prints and dummy cells for fitting are fine. hart gets flow and area from published tests, with a range and the worst case; nobody of us burns cells. To draw on paper: two ways out, back and down, each for 2 cm2 per side and for three times that. None towards the face, the neck cables or the head board; check where the jet goes when somebody stands behind; the head's fan must not pull the gas through the electronics; a barrier between the cells belongs to it. Case limits of the pack, also in a fall: 100 N and 1 mm of dent.

**Rubber pads on the base under the titanium strips, idea, being calculated:** they carry the frame, not the pack. Candidate: BISCO HT-6240 solid silicone, 40 +-5 Shore A, up to 3.2 mm thick, -55 to +200 C, compression set 7 % after 70 h at 150 C and 25 % squeeze (Rogers data sheet). No second screw at the rear corners: no room outwards or inwards.

**Air, 22 Dec: Cam wants neither grille.** Three ideas, `ideas.rs` and `ideaspic.rs`, calculated roughly, turns and drawn-back air are guesses: all underneath (41 W up to 12 C at best, 36 W 13 to 23), shadow gap round a floating disc (18 to 22, 28 to 29), aluminium back with a seam round it (25 to 27, 29 to 30; it gives off only 3 to 4 W itself). No details before Cam has picked. All three work without cells too.

**Hot gas (hart): 14 cm2 per cell end on the pro, about 8 on the mini.** Free today, seen from behind beside the fan, per side: mini 3 to 9 with a panel that lifts, 2 to 3 with a disc; pro 5 to 11, and all of it leads past the head board. Under the mini's battery legs at most 3. Nothing fits, so no gas channels are drawn until it's decided whether the head carries cells at all.

**Frame with 2 mm titanium, thicker fin, state when paused:** twist 12 MPa at one spot (limit 11), fall with 1.0 mm at the bumper 27 at the inner corner of the block under the fin (limit 22), 17 at the 1 in 1000 level. Legs' feet go down 1.5 to 1.6 mm at the doubled load. Bottom end 0.41 closer in the twist, 0.36 in the fall. Not passed yet.

**New head forms, 22 Dec (`concepts/`):** Cam isn't sold on the shell, so there are three whole concepts: whale, owl, hare. Rough forms, nothing drawn as a part, Cam hasn't picked. Everything calculated or estimated.
- **Cells (Cam): three LFP cells stay in the head.** In all three they lie across the head in a closed tunnel, ear to ear: two at the bottom (x -20.5 and -0.5, z 107), one on top (x -10.5, z 125), box x -31 to 10, y -37 to 37, z 97 to 136. Gas leaves at both ends under a flap hinged at its front edge, so it goes sideways and backwards. Opening per side: whale 17, owl 19, hare 19 cm2, plan 14 until hart has better figures. Not checked: whether the flap opens far and fast enough, how the cells go in and out, hart's board, a case that stands the heat.
- **Air:** never a grille, always under the edge of one skin that overlaps the next. With today's 4 mm fins 41 W only works up to 20 to 22 C. With 8 mm fins 26 C, or 17 to 19 with the worse guesses for the air path. Noise in a 25 C room at 41 W 27 to 28 dB(A), worse case 35 to 36. The tunnel's own drag isn't in the sum.
- **Size:** 117 to 120 wide, 131 to 137 deep, 120 to 123 high. Neck mount, camera height and spacing and crown microphones as today. Camera glass at x 53.6, 39.8, 44.0 instead of 46.8.
- **Neck and chest take no heat** (gryp, rose).
- **Antennas, places:** no spot with 30 mm to metal in any of the three. Best: whale's forehead (44, 0, 118) 23 mm, owl 23, hare 22, inner frame not counted.
- **The frame has to be redrawn,** its bridge and battery legs were made for the old cells.
- **hart's values for the three cells (planning, not measured):** cell 19 x 70 mm with sleeve and tabs, about 215 g with board. Limit 48 C in use, 45 charging. Full discharge warms them about 11 K, so they have to start at 37 or less. Tunnel: hold 0.2 bar, gas 450 C (700 bad case), so no bare plastic: thin steel or a mineral liner. Flap at least 45 degrees open, by itself, under 0.05 bar.
- **Cameras: no GMSL2 AR0234 module we found data for fits behind the eyes, in today's head neither.** From the glass back to the motor (EL05 with cage) there are for a 24.5 mm square body: today 18 mm, whale 25, owl 11, hare 15. TechNexion's is 30 mm high at most (DigiKey), Leopard's 30 x 30 and 47 long, e-con's 30 x 30 with no depth given. Not chosen by nogn yet. `camfit` in `concepts/forms.rs`.
- **View:** e-con says 111.1 x 68.3 degrees with its lens. With the lens's front 3 mm behind the glass whale lets 90 % of that picture through, owl 85, hare 81. What's missing is the side towards the nose and the corners. At 6 mm 76, 77, 72. A 60 degree lens sees everything in all three up to 6 mm. Bigger glass or a lens closer to it solves that.
- **Antennas:** no antenna chosen. One data sheet with figures, Antenova Amoris SRF2W021, asks 15 mm flat above a board and 3 mm beside or upright, with three of six directions free. The 22 to 24 mm would do for that one. Still a test in the real head.
- Air path test: `AIR-PATH-TEST.md`.
- **hart's boards, final split (22 Dec):** charger to nogn's board, the rest on two strips. Thick one 16 x 68 x 8.2 behind the upper cell plus 8 mm for bending the wires, thin one at most 16 x 60 x 5 in front of it. A closed wall, thin steel and mineral layer, between tunnel and boards. **Fits in all three heads without a taller crown.** Distance to the outside, needs 3 mm for the wall: thick board with 8 mm of wire space whale 3.0 (nothing to spare), owl 6.0, hare 5.2; thin board 8.7, 7.1, 5.9. 2 mm to the cells for wall and air. Plain boxes, `strips` in `concepts/forms.rs`.
- **Later, only for the mini, nothing changed yet:** the microphone switch is still in `electronics/nogn/DESIGN-nxhat.md` line 78, `electronics/nogn/nogn.loon` lines 294 to 299 and `electronics/kore/v0` (`MUTE_STATUS`). Waits for Cam's answer.
- **Neck and gas:** at least 45 mm from any arc at the neck joint to the nearest gas opening or cell (agreed with gryp). From the hole in the base: openings whale 65, owl 64, hare 76 mm, nearest cell 64. Holds only with a tight tunnel. The head's own 48 V wires run closer and need a firm hold at the base.

**Room limits for the head with LFP cells, 8 mm fins, whale, owl within 1 C, hare up to 2 lower.** Calculated. Air a quarter lower for dust. First figure: my guesses for the air path hold. Second: the worse guesses. Cell heat by hart, aged cells with double resistance, without counting any cooling during the discharge, so on the careful side. Down to 20 % charge.

| Whole head | Fed by the body, as long as you like | On battery, new cells | On battery, aged cells |
| --- | --- | --- | --- |
| 41 W | 29 / 19 C | 29 / 19 C | 24 / 19 C |
| 36 W | 33 / 24 | 31 / 24 | 27 / 24 |
| 30 W | 37 / 30 | 33 / 30 | 30 / 29 |
| 25 W | 40 / 34 | 36 / 34 | 33 / 32 |
| 18 W | 42 / 41 | 38 / 37 | 36 / 35 |
| **41 W by the body before, then 30 W from the first second on battery** | | 31 / 29 | **28 / 26** |

- The cells' own warming at 41 and 36 W is drawn between hart's figures for 47 and 30.
- The 26 C on the concept sheet was for the old cells. With LFP at rest the air decides: 29 / 19.
- **Slowing down helps enough, if it happens at once.** At 47 W aged cells warm by 17 K, at 30 W by 10. Waiting until the cells are at 48 C is too late, they keep warming.
- **Condition:** the module has to change its mode without a restart. NVIDIA's own 10 W mode needs one, nogn plans another way, not proven.

**Cameras, short list (22 Dec), nothing chosen.** Published pages only.

| | Sensor, shutter | Size | View | Cable | Orin NX driver |
| --- | --- | --- | --- | --- | --- |
| FRAMOS FSM:FSA IMX296, product 29602 | 1.6 MP, global | 26.5 x 26.5. Board to lens front 16.4 on the drawing of the sister module with the same focal length, about 22 with board, parts and cable (estimate) | 80 x 64 | not stated, adapter to 22 pins could sit at the head board. One lane | yes, by the maker, JetPack not stated |
| Arducam IMX219 with sensor cable (B0185, B0186) | 8 MP, rolling | head very small, size not stated (our own notes assume 8.6 mm square) | 62 x 49 | 300 mm, 9 wide | IMX219 yes; Arducam names the cable for the Orin NX |
| e-con e-CAM25_CUONX | AR0234, 2.3 MP, global | 30 x 30, depth not stated | 105 x 62 | 150 mm | yes, JetPack 6.2 |

- Room from skin to motor for 26.5 square: today 17, whale 24, owl 10, hare 14 mm. FRAMOS needs about 22 plus the glass: **only the whale, with nothing to spare,** 1 to 3 mm more if the head sits further forward on the neck (gryp). For a tiny sensor head there are 22, 30, 16, 20.
- View through the eye with the lens 5 mm behind the glass: for 76 x 61 whale 100 %, owl 99, hare 96. For 62 x 49 all of it.
- **Moving the turn motor instead: out** (gryp). It would have to come down 13 mm into the neck ball, or go back with the neck mount or a belt. Up to 2 mm lower costs new coil, stop and cage. A flatter motor of at most 31 mm wasn't found in two searches.

**Cameras, second list (22 Dec), replaces the first. Waiting for nogn.** rose: no camera is used for balance, rolling shutter is fine. Written need for the arms: [`FULL-HEAD.md`](../../FULL-HEAD.md), hands at the table 57 to 73 degrees below horizontal, lens about 120 x 90.

| | Size at the eye | Fits | View | Driver | Cable |
| --- | --- | --- | --- | --- | --- |
| **1. IMX219 head on Arducam B0186** | about 8.6 square, estimated | all three | 62 x 49 | on NVIDIA's list for the Orin NX (release 39.2) | 300 mm |
| **2. Raspberry Pi Camera 3 wide, sensor head, on B0439** | 10.8 square, 8.3 deep, known | all three | 102 x 67 | third party, for the Orin Nano, NX not shown | 200 mm |
| 3. Waveshare IMX219-120 | 25 x 24, about 6 deep, known | whale, owl with nothing to spare, hare no | 120 diagonal | as 1 | 15-pin flat cable |
| 4. FRAMOS IMX296, global shutter | 26.5 square known, about 22 deep estimated | whale, just | 80 x 64 | by the maker | adapter |

- **Proposal: keep 11 x 11 x 9 mm free behind each eye,** takes 1 and 2 in every head. Start with 1, change to 2 once its driver runs.
- Free part of the picture through the eye (calculated, `camw` in `concepts/forms.rs`), head 10.8 square, whale, owl, hare: 62 x 49 all of it; 102 x 67 88, 90, 77 %; 120 x 90 75, 76, 67 %. Free downwards 56, 53, 43 degrees.
- 3 sees only 45 to 66 % of 102 x 67 in the whale: the flat board stays 9 to 11 mm behind the glass.
- With 1 and 2 the camera's small board, 25 x 24, needs a place at the other end of the cable.
- Neck at 35 down, camera 2: from level to 68 degrees down. Neck at 49, camera 1: 24 to 73, hands just in, no faces.

**Gas and an arc at the neck coil (gryp, 22 Dec).** The 45 mm don't cover the coil and the inside of the neck ball: seat wire and 48 V lie less than 0.5 mm apart there, and switching off now takes up to 3.3 ms. Open at gryp and audit.
- **Can gas get to the hole in the base with a tight tunnel and open flaps? Not ruled out.** The flaps open 64 to 76 mm away and hot gas rises, but the fan draws its air in through the base, right past the hole and the motor. Gas that sinks along the skin or is blown down can be drawn in. With the fan stopped it's less likely, not impossible.
- To do: fan off as soon as a cell vents (needs a signal, open with hart and nogn), run H of the air path test.
- **The head's own 48 V wires:** firm hold at the base. If a seat wire runs beside them, it has to part at least 12 mm of travel earlier (3 m/s, tolerances included). To draw after Cam's pick.

**22 Dec, Cam: whale, owl and hare are closed. New direction: a human skull, futuristic, not scary.** Values for the new shape:
- Height about 150 mm chin to crown, 140 to 170 is fine (rose). Raised arm needs its 60 mm beside the head. Total height, weight and balance go to rose with each concept, changes at the base hole, wire side or balance to gryp early.
- **Air inlet so that it can't reach the air of the gas flaps, and further from the neck coil** (hart, gryp). A cell that leaks cold vapour gives no alarm, so this has to work by position alone. The fan stop comes on top.
- hart: a small gas sensor with two thin wires at each end of the cells, a contact on each flap. Gas 0.5 to 1.5 l per cell, burns from about 4.5 %.
- **Cameras, agreed with nogn:** IMX219 head on the 200 mm cable (Arducam B0439), test on the dev kit first. Better a wide-angle head that replaces the Pi V2 one, size still to find. Small camera boards (2 of 25 x 24) lie beside the head board on a plastic holder. No common trigger for now. FRAMOS with lens is 33.6 deep (nogn), not about 22 as estimated above.
- **48 V from the neck twice, wires apart up to one plug** (nogn, J800 has two contacts each). A broken half is measured and stops the next start: planned.
- **Off slot:** three wires, a light at the button, no light guide. Text: "Hold until the light goes out."

**22 Dec, evening: the skull direction is stopped (Cam).** The shape is open again. The values above for a skull-shaped head aren't settled, no size or weight is.

**Heat with the 16 GB module at 20 or 25 W (`heat20.rs`), for any head shape. Calculated, nothing measured. Replaces the room limits above.**
- **The old tables were too kind.** They took 41 W for the whole head, but 8 W of that were neck motors, so only 33 W were heat in the head. nogn's figures at the plug are electronics only: all of it is heat in the head. The turn motor and the cells come on top.
- Warmest room, 8 mm fins, today's fan at full rated speed, fed by the body. First figure clean, second with a quarter less air for dust:

| At the plug | Good air path | Worse air path |
| --- | --- | --- |
| 20 W module, realistic, 36 W | 29 / 20 C | 18 / 7 C |
| 20 W module, worst case, 47 W | 24 / 14 C | 11 C / not at all |
| 25 W module, realistic, 42 W | 18 / 8 C | 6 C / not at all |
| 25 W module, worst case, 53 W | 15 / 3 C | 0 C / not at all |

- What limits it: mostly the module's outside at 75 C (a target without a source), in the 47 W case the air at the fan, 55 C. The cells aren't the limit while the body feeds the head. On battery it isn't calculated.
- 30 W for a moment: each extra watt makes the module's outside about 1.9 C warmer if it lasts.
- **Air needed,** a quarter lost to dust already included, 12 mm fins. Today's fan gives about 1.5 l/s clean on the good path:

| Room | 20 W, realistic | 20 W, worst | 25 W, realistic | 25 W, worst |
| --- | --- | --- | --- | --- |
| 25 C | 1.5 l/s | 1.9 | 1.9 | 2.2 |
| 30 C | 1.8 | 2.3 | 2.3 | 2.6 |
| 35 C | 2.2 | 2.9 | 2.9 | 3.3 |

- So the next head needs 12 mm fins and a bigger fan or bigger openings from the start. No such fan is chosen or calculated yet.

**Camera depth, for any head shape (`heat20.rs`).** How far forward the face has to be at the eye, so that the camera clears turn motor and second board. 3 mm for wall and cover, 1 mm of air, eyes 44 mm apart. Today's face is at x 46.8 there.

| Camera | Eyes up to z 98 (today 88) | Eyes at z 102 or higher |
| --- | --- | --- |
| 11 wide, 10 deep | x 39 | x 35 |
| 26 wide, 20 deep | x 53 | x 45 |
| 26 wide, 25 deep | x 58 | x 50 |

Simple boxes. Not in it: the bend of the cable behind the camera, the inner frame, the view past the face.

**Fan, openings, filter, battery for the next head (22 Dec, `fans.rs`). Goal: 47 W, 30 C room, dusty. 20 W module, 12 mm fins. Replaces "Air needed" above. Calculated, nothing measured, nothing ordered.**

Opening in mm2, the same again for the way out. First figure: foam with four times its clean resistance. Second: on top of that a quarter less air and the worse path, for what the sum leaves out.

| Fan | From the maker or a dealer: flow, pressure, noise, power | 47 W | 36 W |
| --- | --- | --- | --- |
| Today: Sunon 50 x 10 | 6.5 l/s, 37 Pa, 31 dB(A), 0.8 W | 1,120 to 2,320 | 760 to 1,320 |
| A Noctua NF-A6x25, 60 x 25 | 8.1 l/s, 21 Pa, 19 dB(A), 1.0 W | 1,510 to 3,630 | 1,010 to 1,810 |
| B Sunon MF60151V1, 60 x 15 | 12.5 l/s, 45 Pa, 34 dB(A), 1.3 to 1.8 W | 880 to 1,510 | 640 to 1,030 |
| **C Same Sky CFM-6025BG-150, 60 x 25** | 10.1 l/s, 75 Pa, 35 dB(A), about 1.3 W | **680 to 1,130** | 500 to 790 |

- **Proposal: C with 1,300 mm2 in and 1,300 out.** Holds 47 W up to 32 C in the harsh sum. It gives 2.7 to 3.2 l/s at 44 to 45 Pa. For 36 W in a 25 C room 53 to 58 % of its speed is enough there, by the usual rule about 23 dB(A), without the air's own noise. At full speed 35.
- **B is the thinner choice:** 10 mm less depth than C, needs 1,500 mm2, about 26 dB(A) at 1,300 mm2 in the same case.
- C is 15 mm deeper than today's fan and 10 mm wider and taller. Its data come from a search summary of the maker's page; the curve itself wasn't read. Speed signal and speed control have to be checked with nogn: the exact version isn't picked.
- **Small openings cost most.** Today's two sums differ (`heat20.rs` had 850 in, 700 out and 900 of foam), that's why today's fan looks better here.
- **Filter:** foam with 2,000 mm2 or more, in a frame that comes out from outside without tools. C at 47 W with 1,500 mm2 of openings on the good path: with foam at 4, 8 and 16 times its clean resistance the limit is 40, 38, 35 C at 2,000 mm2, but 35, 29, 21 C at 1,000. How fast it clogs in a home isn't known, bench test. No filter means the fins clog, and those need the head open.
- The head notices a full filter by warmer air at the fan at the same power and speed, says so, and slows down.
- **Peaks:** the difference between 47 and 36 W is mostly speakers, SSD and Wi-Fi. In the harsh sum with B at 1,300 mm2 the head takes 47 W for about 1 to 2.5 min after steady 36 W in a 30 C room (inner parts 120 to 300 J/K, a guess). So a peak can't be stored for long. C at 1,300 holds it for good.
- **Slow down instead of bigger openings:** speakers first (about 5 W), then the module. By air temperature at the fan, not after minutes on the cells. Steps have to be redone.

**On the head's own battery.** hart's cells, full to 20 % charge, no cooling counted. Limit 48 C on the cell. The cells start 7 to 8 K over the room, at 2.2 l/s.

| Load at the pack | New cells: warmest room | Aged cells: warmest room | Aged, 30 C room: time to 48 C |
| --- | --- | --- | --- |
| 47 W | 29 C | 23 C | 5 min of 7 |
| 36 W | 31 | 27 | 8 of 10 |
| 30 W | 33 | 30 | all 12 |

- **This is the harder limit, and a bigger fan hardly helps:** the heat is made inside the cells. So on battery: 30 W, from the first second if the room is warm. nogn's speakers go off without the 48 V anyway, which gives 36 W.
- The pack adds up to 5 W of its own heat (aged, 47 W) to the head's air. That isn't in the table.
- "Aged" is twice the resistance, assumed (hart).

## Head look, 22 December, evening: a direction from Cam

**Cam picked the mini's face:** plain printed shell, no visor, no lights. The two real camera lenses are the eyes, set wide (50 mm apart). Oval speaker grille whose holes get smaller outwards. Hidden round cover at each side. White and black. Cam's words: "eyes wide", "oval is best", "great work. i agree with your notices" (mini's face stays, then the fit check; full size gets a smaller grille and a dark ring round each lens). It is a sketch, not a released shape. Everything stays do-not-print, nothing is ordered.

**First fit check of the mini (`oval_fit.rs`), simple boxes, wall 2.5, distances to the outer surface:**

| Part | Distance | Reading |
|---|---|---|
| Lower cells, upper cell | 13, 7.6 | fits |
| Computer board, module | 13, 20 | fits |
| Heatsink with 12 mm fins (to x -59) | 9.3 | fits, but leaves no room for a fan behind it |
| Cameras (28 deep and 8 for cables, centre y 25, z 107) | lens flush | fits on paper, 0.5 above the neck motor. Second board has to leave x 12 to 21 |
| Speaker 28 across, z 69 | 3.7 | fits |
| Neck plugs | -0.6, 4 mm higher 1.1 | **does not fit**, the shell has to get about 3 mm wider low at the sides |
| Fan 60 x 25, 50 x 10, blower 50 x 15 | no usable spot | **does not fit.** Straight behind the heatsink the back would have to grow about 19 mm for 60 x 25, about 10 for 60 x 15, about 5 for 50 x 10 |
| Second board 40 x 30 x 9 | many spots | nogn picks |

Not checked: air paths, inlet, wires, frame, screws, nod and turn, full size.

**Agreed or answered by the others (by hand, nothing measured):**
- **rose:** at least 25 mm between chin and chest at full nod and every turn. The chin's underside is about 4 mm higher in the sketch for that. Needs a new check.
- **Head 8 mm forward on the neck: out.** nogn's SSD and parts sit on the board's side facing the motor, and 75 C that close is too warm. About 3 mm may be possible (estimate). Until then the axis stays at x 4.
- **gryp:** nod axis x 4, z 2.5. Range to check 32.5 degrees down, 22.5 back, turn 66.4 each way, turn before nod. Wire opening at -y free from r 25.7 at z 38.9 to 39.6. Disc r 27, z 37.55 to 37.85, on a foam ledge r 25 to 27 with one pin; its lip does not count as a gas barrier (coordinator). Plugs may go up by 4 mm.
- **hart:** gas opening 14 cm2 free per side (never under 7, under 14 only with the coordinator), about x -10, z 113, clear hole 42.2 mm, bars in the tunnel's end with gaps under 12, cover about 45 mm, hinge in front, opens at 10 g per cm2, at most 10 g, on a tether. 8 mm free in front of the cells, 6 at the top edge. Steel or mica at the edge. No air inlet on that side face. The 45 mm to the neck coil stay.
- **nogn:** cameras at z 107 are fine. Second board at least 40 x 30, 9 deep with plugs, not split, not in the warm exhaust, flat cable 15.5 mm wide and 65 to 75 long. Fan may blow through a sealed duct, all air through the fins, about 4 l/s at 47 W. `D70` (yellow, service) beside `D58` under the same cover, with a thin wall between them.

**Cam, 22 December, late: head about 9 mm further forward on the neck ("9 looks enough", to be judged on the whole robot), no big fan slots in the back, hidden openings only, and it has to stand rain.** This replaces the layout with slots behind the fan. Not settled, nothing ordered.

Fans compared first (`layouts.rs`; dirty filter, a quarter less air, worse path; openings that fit this shell). Warmest room for 36 / 47 W:

| Fan, 12 mm fins | Back grows | 36 W | 47 W |
|---|---|---|---|
| 60 x 25 Same Sky | 20 mm | 38 C | 33 C |
| 60 x 15 Sunon | 9.5 mm | 34 C | 27 C |
| 50 x 10 Sunon | 4 mm | 28 C | 19 C |

- All three blow straight out through the back, so all three are out as drawn. Turning the air down behind an axial fan needs more depth than there is.
- **Next idea: a flat blower, 60 x 60 x 15** (`blower.rs`). It draws air through the fins and blows out at its lower edge into the gap under the back edge, which faces the ground. By the same sum about as cool as the 60 x 15 fan (35 / 29 C), but about 11 dB louder for the same job. Figures from a dealer's listing (Orion ODB6015-12HHB), straight-line curve. Openings of 1,300 in and 1,000 out are assumed, not drawn. Inlet place open: under the chin, facing down.
- **Forward by 9 mm does not fit yet:** the neck motor would run into the parts on the computer board. Needs a new inside.
- Cameras 1 mm higher give 1.5 mm over the motor, if 6 mm are enough for the cable behind them (nogn to confirm). Plugs 3 mm higher and the shell 3 mm wider low at the sides leave 2.6 mm. Both for the old neck position.

**For the next round (coordinator, 22 December), once Cam has answered on the 9 mm:**

- Rain from above and from the side, standing, looking down and looking up. No hose, no puddles. How much rain is meant is being asked. Every opening gets a drip edge, a way that runs uphill inside and a drain at the lowest point, also with the head tilted: air in and out, mouth grille with speaker, side covers, camera lenses, neck gap, neck plugs. No water on the cells or the head board.
- The cells' gas keeps its own free way out. No rain seal may close it.
- Before choosing the blower: a slower, bigger fan behind hidden openings in the style of the mouth grille or the side rings, and spreading heat into the shell or the neck's metal (45 C touch limit; the neck motor's case itself may reach 75 C). hart allows no air inlet on the side face with the gas opening.
- What the computer really needs, and the steps above the room limit: slow down before anything gets too hot; if that isn't enough, the robot sits first. The limits in the table are for a dirty filter and a quarter less air.

**Keep-out behind the head board, 22 December (nogn, hart; by hand, nothing measured).** `Q1`, `Q2` (board x 23.5, y 30 and 34.6; head about x -33.6, y -2 and -6.6, z 70) and `Q44` (no place yet) can burn through. They are on the side facing the neck motor.

- Nothing of plastic, no cable and no cell within 20 mm if nothing is in between; also sideways and in front.
- With a shield towards the motor (nogn): 0.5 mm steel 9 mm behind the board, mineral sheet on the board's side, 15 mm past the parts all round, then 3 mm of air or mineral. That is about 12.5 mm plus the sheet. Insulated from heatsink, USB shell and neck.
- With a wall towards the cells (hart): 9 mm, 2 mm mineral board, 0.5 mm stainless steel, 3 mm of air to the cell. 14.5 mm in all, no seam or cable hole in front of the parts. The 9 mm may still grow.
- **In the layout with the neck at x 4:** motor case about 14.6 mm behind the parts, 10.6 if 4 mm round the motor are kept free. So 20 mm free do not fit, the shield just about, not with 4 mm of air at the motor. Lower rear cell about 27 mm away as a box, the nearest one: 20 mm are kept there without a wall.
- **With the head 9 mm further forward** the motor case would be only about 5.6 mm away. The board has to move back or the motor has to change. Open.

**Neck idea from Cam, 22 December, night: nod motor in the head, turn motor in the neck.** A slim post without a ball, ending in the chuk, on a low clean base for the desk. "Beautiful, but the neck is too long. The pedestal can be slightly taller too, apple-style." Base height and use on rose are still open. Sketch only.

- Nod axis x -5, z 60 (head 9 mm forward), EL05 across. Holding torque about 0.15 Nm at most instead of 0.42, for 1.09 kg and the old inside. Calculated.
- Opening in the head's floor 33 behind to 40 in front of the neck axis, 38 wide, for 32.5 down and 22.5 up with 2 mm of gap. It needs a cover.
- Neck shorter: the turn motor sinks into the base through the chuk. gryp has to say if that works.
- **First box check (`nodfit.rs`):** nod motor with 4 mm of air and its bracket (guessed), three cells, computer with 12 mm fins, nogn's shield (12.5 mm behind the board, plus sheet), second board and speaker go together with at least 1 mm, if the back grows 5 mm. With 16 mm fins 9 mm. The old neck plugs are left out: the chuk would have to do their job.
- **No fan fits yet.** No room for 40 x 40 x 20, 60 x 60 x 15 or 60 x 60 x 25; 40 x 40 x 10 only in a few places away from the heatsink.
- Not checked: gas path (its opening comes nearer to the motor's coil, by hand about 41 mm at the edge, hart asks for 45), wires, frame, screws, rest position without power, pinching, motor heat.
- Two Noctua NF-A4x20 blowing straight along the fins (`noctua.rs`) are weak: with 20 mm fins 33 C room at 36 W with a dirty filter, 21 C in the pessimistic sum.

**Cam picked the low base (A), 22 December, night:** "A is great! let's slim the pedestal just a bit on it, and have a usb-c in the back. consider also that skul will own the neck, and we'll need a similar chuk on top of the torsos". Drawn as neck 47, base 23 high and 124 across, USB-C at the back at half height. Sketch only.

- The neck belongs to skul: the chuk sits under the neck, the same one on the desk base and on the torsos. The turn motor (EL05) reaches about 17 mm below the chuk's face into the base or torso. gryp and rose have to check that.
- **Smaller nod motor.** It only holds about 0.15 Nm, the EL05 1.1. With motor and bracket inside r 18 to 20 round the nod axis and 48 long, a **60 x 60 x 15 fan lies flat between motor and cells** (`flatfan.rs`): x -33 to 27, z 79 to 94, 1 mm all round at r 18, 0.5 at r 20, none at r 22. The back does not grow with 12 mm fins. No such motor is picked. No brushes, because of the cells' gas.
- **Air (`flatair.rs`), Noctua NF-A6x15, 20 dB(A) at full speed:** in through the opening round the neck, which faces down, out under the back edge. Room limits at 36 W: 36 C clean, 34 C dirty filter, 24 C pessimistic. At 47 W 30 / 27 / 15. In a 30 C room 43 W dirty, 29 W pessimistic. The way from the fan round the board to the fins is not drawn, its loss is a guess.
- Computer in the desk base: dropped for now. The cameras' cables would be too long for a plain link (15 to 30 cm by web sources) and would have to pass two joints and the chuk; the converters needed add parts. It would also be a second product inside.
- Heat down the post on the robot: by hand 2 to 4 W, because it has to cross two joints. Dropped.

**Room for the turn motor in rose's chest (rose, on paper):** below the top of today's neck plate only 23 mm to the battery, mostly taken by brake board and wires: no room for the motor. In the 55 mm taller chest (Cam hasn't decided) 30 mm deep and at most 50 across, plugs included. It rules out moving the shoulder motors further in by a second step. Every mm the motor sits higher helps, but makes the neck longer. The picture on rose must start at the chuk's face, without the ball collar.

**The whole neck layout checked again, 22 December (`neckcheck.rs`, `shield2.rs`; simple boxes, nothing measured). It does not hold yet: the 45 mm are not met.**

- **Best fit:** board face at x -37 (3 mm further back), back of the head 3 mm deeper, nod motor with bracket and air inside r 16, cells 3 mm up, cameras 1 mm up, second board 4 mm down (x 28 to 37, y -20 to 20, z 45 to 75). 1.2 mm from heatsink to shell.
- **Wall behind the power parts, new figures from nogn and hart:** 9 free, 2 mineral board, 0.5 stainless, 3 air = 14.5 mm, 15 mm past the parts. Then 1.5 mm to the motor's space at r 16, 3.5 at r 14. The parts' half size of 3 mm is a guess.
- **Fan 60 x 60 x 15:** 1.5 mm all round, before any soft mount. Too little.
- **SSD:** it lies over `Q1` and `Q2` today. With the parts where they are, only 1 mm is left for it elsewhere on that side. With the parts at the board's edge (head y -20, z 68) the SSD fits beside the wall at y 5 to 27, z 46 to 76, 4.7 mm clear. nogn places.
- **Distance to the cells:** power parts about 30 mm. 48 V wires at most at z 50: 47 to the lower cells, 53 to 60 to the gas tunnel. Turn motor in the neck: 85 and more. **Nod motor's winding: 23 to the lower cells, 32 to the tunnel, against 45.** hart has to rule on that, and on a fan right under the cells ("no fan where the gas can reach"). No gap gets smaller for this.
- **Loads on the nod motor:** 0.95 kg, 0.0031 kg m2. Holding 0.16 Nm at most. Speeding up 30 degrees in 0.35 s: 0.08 Nm, 27 rpm; in 0.25 s: 0.15 Nm, 38 rpm; 50 in 0.4 s: 0.10 Nm, 39 rpm. 0.25 Nm per g of shaking. By hand: about 5 Nm at 20 g, about 10 Nm for 100 N pulled at the chin. A mechanical stop has to take those.
- **Desk base:** at 124 mm across and 1.9 kg in all it tips at 5.6 N pushed at the crown, 8.1 N at mid head. With 3.5 kg at 10.4 and 14.9 N. A child can pull it over.

**Cam, 22 December, evening: one head for robot and desk, always with its battery.** "The head should have a battery. There is no separate desk head. The head is swappable on robots, and should stay powered. You can also put it on the desk pedestal for agentic work or just to chat." So a desk version without cells is out.

**hart and audit on paper: nod motor and fan under the cells are allowed** with a gas-tight floor (5.5 mm: 3 air, 0.5 stainless, 2 mineral board), a hardware current limit that stays off after a trip, and a temperature switch at the winding (`battery/HEAD_LFP.md` on #221). Floor, hot test and gas test come before any cells. Checked with that floor (`floorfit.rs`, `beside2.rs`, `neckmot.rs`, `fanair.rs`; boxes, nothing measured):

- **Nod motor on its axis in the head:** only up to r 16 x 48 with bracket. gryp knows of no such motor; the smallest found is r 21.5. At r 23 no usable fan is left (0.5 to 1.0 mm) and nogn's wall touches the motor's space.
- **Beside the axis with belt or link:** no place at all for r 21.5 x 32 or r 23 x 37.9, not even with the second board gone.
- **Idea: a slim motor upright inside the post,** about 22 across, bevel gear or link at the top. Up to z 45 its winding stays 43 mm from the cells at every nod, up to z 35 52, up to z 20 64. Only the bearings stay in the head. Length left between the turn motor's cable coil and the nod axis: roughly 35 to 45 mm, less with the neck's own bearing. No motor picked, strength open, hart has not ruled on it.
- **Fan:** 60 x 15 has 1.5 mm in every version, out. **50 x 50 x 10 has 4.0 mm** (4.5 with the motor in the post), enough for soft mounts of about 1.5 mm and still 2.5 free. Sunon by the same sum: 36 W up to 39 C clean, 37 dirty, 30 pessimistic; 47 W 34 / 32 / 22. About 31 dB(A) at full speed by the maker, against 20 for the Noctua 60 x 15. Noctua sells none that size as far as we know.
- **Floor:** flat 0.5 mm steel over 44 mm with firm edges: about 80 MPa and 0.1 mm at 0.2 bar, cold, by hand. It can be one folded tray with the tunnel that comes out as a whole, so the seam for service is never in the floor. **Open: where the pack's leads leave the tray.**
- **Desk base:** 20 N at the crown chosen as the goal, a firm accidental tug on the head. No standard behind it. Steel, 170 across and 28 high: base 3.7 kg, all about 5.3 kg, tips at 21 N. 150 across: 15 N. 124 across: 9 N. A child hanging on it is not covered. It has to turn USB-C into the neck's 48 V and charge the pack through the neck.

**Noise and turning on the desk (`fannoise.rs`, calculated).** Fan 50 x 10, 25 C room, 30 W: 44 to 49 % speed, 13 to 15 dB(A), pessimistic 71 % and 23. At 47 W 23 to 25, pessimistic not enough air. By the maker's figure at 1 m in free air, scaled with the speed; pressure, mount and shell make it louder, and at half a metre it is about 6 dB more. Only a real fan in a shell tells. The flat Noctua would be 7 to 8 dB quieter but has no room. A fast nod puts about 0.3 Nm on the base, it tips at about 4. A 90 degree turn in 0.5 s needs about 0.1 Nm, the foot holds about 1.5 at friction 0.4: the turn motor's 3 Nm peak would twist the base on the desk, so its torque has to be limited there. Edges and underside of the base soft.

**hart on the tray, the post motor and one head for robot, hand and desk (on paper, `battery/HEAD_LFP.md` section 6b, `c936a9b2` on #221; audit has not read it):**

- **Leads:** through the upper back wall, starting in the boards' compartment and not in the gas tunnel, not opposite a cell's end or beside an opening. Plus, minus and thin wires each in their own metal gland with mineral packing and a ceramic or mica lining, held on both sides. The same for the cells' wires through the inner wall. Glands are part of the hot, gas and drop tests.
- **Motor in the post:** current limit, temperature switch and gas test there still apply, and the floor stays for the fan. The post is touched: 45 C.
- **No cells in a head near people until the full gas test has passed with this head.**
- Places to hold it away from both gas openings. Laid on its side or back, 30 mm stay free in front of an opening. Drop from 1.5 m onto concrete, six times at least, dummy cells first. A beeper and a light for "gas" where no gas gets.
- **Conflict with the picked look, open:** both openings sit behind the round side covers. On its side the head lies almost flat on one: over the 42 mm hole the shell curves away by only about 0.7 mm (side radius 300). And the sides are where hands naturally go.
- **Poisonous gas (HF) near a face is not solved by any opening.** The gas test also measures at a seated person's face. If that fails, these cells are out next to people.

**Coordinator, 22 December, late:** the first heads run without cells, from torso or pedestal, until the gas test has passed. So the tray has to be easy to leave out, and air path, frame and wall have to work without it. Room for a beeper and a light of the head's own. Drop test 1.5 m onto concrete. hart checks how small the pack can get if it only covers a swap: do not freeze the tray's size.

**Slim motors in the post (gryp from Faulhaber's sheets, skul `ovalpost.rs`; on paper):**

- 2214 BXT H with 22GPT 108:1, 22 across: 0.76 Nm steady, about 1.7 peak. With a bevel gear about 62 mm down from the nod axis, 46 are free above the big turn motor: the neck would get 16 to 20 mm longer.
- **gryp's idea: turn motor of the same kind, both side by side, neck stays at 47.** A round post of 30 in the head's opening is too narrow for that. The post turns with the head, so it can be wide across without costing nod room: **26 front to back, 52 across.** Second board and SSD stay 6 mm away, a 50 x 10 fan 3.9 mm. The opening in the head's floor gets about 56 wide.
- **Correction:** the earlier checks took the wall behind the power parts against the motor's space only, not against the post. With the head nodding back the 30 mm post touches the wall's lower front edge. It fits with the post at 26 and `Q1`, `Q2` 4 mm higher (board x 27.5, head z 72): 0.7 mm more than the wall's own 3 mm of air, 1.6 with the post at 24. Cells then 26 mm from the parts.
- Not checked: cables, bearing, gear ring, driver boards, gear noise, wobble (0.8 degrees plus bevel gear, about 1.4 mm at 100 mm from the axis).
- With RS05 or EL05 as turn motor the desk base would need 33 mm of height, not 28. The Damiao is out (bus voltage).

**Gas openings when the head is carried or lies down (hart, 6b and 6c, `9bdf0b8d` on #221; on paper):**

- One opening staying free is enough if every cell's end reaches it with the full area, the pressure stays under 0.2 bar with the other shut, and the gas test passes that way. No single surface and no grip may close all of them, so two side openings alone are out.
- **Direction: one at the back under the edge, facing backwards, and one behind one of the two round side covers.** On its back the side one is free, on that side the back one, held with two hands the back one. The other cover stays a dummy for the gas. The look would stay, no ribs. Not drawn.
- **Open:** the fan's air leaves under the same back edge. Gas and air need separate ways with a tight wall, and there may not be room for both. 5 to 7 cm2 per opening for small cells (1.2 to 1.9 Wh), 14 for today's.
- **Steel tray:** no screw, standoff, motor or fan housing or cable shield may tie it to minus or the frame. Fixed insulation between cells and steel, or 3 mm left after the drop test. It needs insulated, heat-proof mounts, not drawn.
- Pack size is with the coordinator and Cam.

**Two necks for Cam (gryp's check in rose's NARROW.md; `neckpair.rs`; on paper, boxes):**

| | Short, two slim motors | Taller, slim nod motor and RS05 |
|---|---|---|
| Neck | 47 mm | 63 to 67 mm, drawn 65 |
| Post in the head | 26 deep, 52 wide | 26 deep, 31 wide. A round 31 would leave only 1 mm to the wall's steel, 3 are wanted |
| Opening in the floor | 56 long, 56 wide | 56 long, 35 wide |
| Post to the wall's steel, power parts at z 72 | 3.5 mm | 3.5 mm |
| Windings to the cells | nod 74, turn 52 mm | nod 74 mm |

- Desk base about 33 mm high in both, it can still grow because of the catch. Driver boards of our own: two for the short one, one for the taller one. Nodding noise unknown. Nod speed: 30 degrees in 0.25 s standing, 0.4 s walking (gryp).
- **Gas openings:** none behind the side covers (coordinator). Proposal to hart: one high on the slope between back and crown, one low under the back edge (`gastop.rs`, `gasback.rs`). Only a floor against the flat back leaves both under 30 mm, 19 and 18. Low there are 7.6 cm2 in the middle, not enough for gas and fan air together. By hart's own hand sum one of today's cells needs 6.8 cm2 with both margins. Open until hart answers.
- **One cell or three small ones:** at 3.6 Wh each way the worst case is 1.5 l of gas in both, but one cell has no neighbour to set off. skul's pick: one of today's cells.

**Capacitors in place of the cells (hart 6e and 6f on #221, Cam has not answered). Tray, tunnel and gas openings are parked. Box check (`cans.rs`, `groups.rs`): eight do not fit.**

The space is where cells, tunnel and hot floor were, with the 50 x 10 fan under it, neck motors in the post, wall behind the power parts. A random search finds packings, it does not prove that nothing better exists.

| 22 x 46 cans | Shell as picked |
|---|---|
| bare, 0.5 mm apart, no holder or box | 7 |
| 23 x 47 (hart's largest size), 0.5 mm apart | 4 |
| with 1.5 mm of holder all round and room for the leads | 3 |
| closed box for a pair | 1 box |
| closed box for four, 50 x 50 x 55 | none: 45.5 mm free between computer board and cameras, 50 needed |
| closed block of eight | none |

- Shell 6 mm bigger all round: eight bare 23 x 47 cans, but still no box for four. 12 mm: two boxed pairs.
- Leaving the fan out does not help the boxes, it is the space between board and cameras that is short.
- **Frees up:** the 5.5 mm floor. The fan does not get bigger from it: 60 x 15 still lacks width between wall and speaker.
- Temperature there: by hand about 40 C in a 30 C room at 36 W, up to 50 at 47 W or with a dirty filter. A guess.
- **`Q44`** 12 to 15 mm above `Q1` and `Q2` (board x about 41) under a wall up to head z 104: not sideways, the SSD is there.
- **Shock indicator** (gryp, coordinator): 50 g, mechanical, on the head's side of the chuk, seen from outside through a small sealed window at the back.

**Free space as shapes, no cells, 50 x 10 fan in place, `Q44` wall up to z 104 (`space.rs`, `sleeve.rs`, `cans.rs`; boxes).** x front-back, y across, z height; 1 mm to the shell, 1.5 mm to parts:

| Zone | Largest free box |
|---|---|
| above the fan, flat | 46 x 86 x 24 (z 106 to 130), 46 x 90 x 18, 62 x 70 x 14, 69 x 74 x 10 |
| above the fan, upright | 30 x 78 x 47 (z 90 to 137), 32 x 86 x 40 |
| beside the fan, per side | 53 x 10 x 26 or 18 x 18 x 21 |
| beside the computer, per side | 15 x 14 x 64 or 23 x 10 x 70 |
| low at the back, under the edge | nothing 10 mm thick |
| low in front | 23 x 18 x 18 |

- **Four cans:** bare 22.5 x 50 or 23 x 48 yes, spread out singly. One square sleeve for four (45.5 x 45.5 x 52) misses by 3.1 mm, three upright in a row (24 x 69 x 52) by 0.7. A sleeve for two (24 x 47.5 x 53) fits once.
- By a stepped row that follows the crown four 22 x 46 cans lie side by side front to back, with nothing left at their ends.
- **Ten bare 18 x 47 cans** fit, seven of 22.5 x 42.
- Shock indicator has to sit in the head, 90 to 100 mm above the chuk or more (gryp): flat space z 124 to 138, 62 x 70 x 14 without battery.
- nogn's two capacitors of 16 x 25 for 10 ms fit above the fan as long as no battery is in, not next to the wall.
- Base board (nogn): 60 x 40 x 12 or 80 x 30, under 2 W, a button and a light outside.

**First heads: short supply lead, no store (hart and coordinator, now with Cam). Box checks (`sleeve.rs`, `together.rs`, `space.rs`):**

- **hart's box for eight small cans, 40.5 x 78.5 x 50: does not fit,** 4.5 mm missing. It would fit with the cameras 5 mm further forward and `Q44` not above `Q1`. Not pursued.
- **Kept free at no cost: 32 x 86 x 40** (x -21 to 11, y -43 to 43, z 90 to 130). Together with it fit the shock indicator behind it, standing (12 x 30 x 30, x -34 to -22, z 106 to 136), and nogn's two 16 x 25 cans one above the other between the cameras (x 13 to 38), 50 mm and more from the board's face.
- **Socket for the lead:** under the edge at the back there are only about 5 mm of depth, the board and heatsink are behind it, and the fan's air leaves there. **Facing down in the head's underside, left beside the neck opening:** 12 x 12 with 22 depth at about x -31 to -19, y 28 to 40. 20 x 12 does not fit. The other side has only 12 to 15 mm of depth because of the wall.
- Between head and torso there are about 44 mm, less when the head nods back: low or angled plug. A lead hanging down pulls the plug straight out when the head is lifted. So a hook or clip for the cable beside the socket, on the head's frame, and enough length.

**Cam picked the short neck, 22 December: "shorter for sure!"** 47 mm, post 26 deep and 52 wide in the head, two slim motors side by side, two driver boards of our own in the neck. The desk base (170 across, about 33 high) was in the same picture, Cam has not said anything about it. Still on paper: nodding noise, price, catch for hard falls.

**Battery stays in the head (Cam with hart, 22 December, night). Supply lead and its socket are dropped, capacitors too.** Until the gas test has passed, a head shuts down before it is moved and starts again on the next neck. Boxes only (`cellset.rs`, `ways.rs`, `packs.rs`):

- **One 18650 cell fits** in a closed chamber of 32 x 86 x 40 outside (x -21 to 11, y -43 to 43, z 90 to 130), hot floor included. Inside about 27 x 81 x 34: 8 mm free at each end of a 65 mm cell, about 6.4 cm2 past the cell where 7 are wanted.
- **Three small ones** need about 41 x 71 x 36 for 14.5 x 50 cells (size assumed, no cell known): no place. In the chamber above they would have no air to the steel.
- Together with the chamber fit the shock indicator (x 13 to 43, z 101 to 131, between the cameras) and nogn's two 16 x 25 cans (x 19 to 35, y -44 to -28 and 28 to 44, z 70 to 95). A third one is not checked.
- **High opening, on the slope between back and crown: works by the boxes.** The way over the computer has 6.4 cm2 at its tightest within 60 mm of width, about 66 mm of width give 7.
- **Low opening under the edge: does not work yet.** Two ways beside the computer have about 5.2 and 2.9 cm2 inside their walls, enough together, but at the nape only 1.8 and 1.9 are left. It needs the middle of the nape, where the fan's air leaves.
- Only if the fan's air goes elsewhere is there room. Down through the floor behind the neck opening there are about 8.5 cm2, close to the inlet, so warm air could be drawn in again. Not checked.

**Short neck with gryp's sizes (`NARROW.md`, `02220b02` on #192), checked by boxes (`neckfinal.rs`). It fits.**

- Post 26 x 52, rounded top 13 over the nod axis, over the whole nod: 3.6 mm to the wall's steel, 6.4 to the SSD, 6.5 to second board and fan, 10.4 to the computer board.
- Windings to the cell: nod 77 mm, turn 68.
- **Soft stops 20 x 5 x 5 have to sit higher than gryp's +46 to +51:** in front at +51 to +56, or the shell in front of the rubber gets too thin (4.4 mm left at +51, nothing at +47). Behind +51 to +56 as well.
- **Desk base 170 x 33,** steel, with gryp's hole and a pocket for nogn's board: about 4.4 kg, 6.0 with the head, tips at 24 N at the crown. nogn's board as 80 x 30 fits beside the hole (32 mm deep), as 60 x 40 it does not (37 of 40). The chuk's ring is flush in the base, not raised as in Cam's picture.
- Shock indicator: tube 2.4 x 19, swapped at the service, so its window has to open.

**hart 6h (`9c511e52`): high opening alone is the preferred direction, audit has to agree first.** Raised rim with 15 mm free all round. Two more checks:

- **Two small cells of 14.5 x 50 with 5 mm between them:** straight above each other 34 mm, exactly the chamber's inside height, nothing left at the top. Staggered front to back with fixed insulation about 30 mm: fits with about 3.8 left. With 3 mm of air at front and back 32.9. By hand.
- **Filter, 50 cm2 across and 25 deep (`filt.rs`): no room.** At most 15 cm2 beside the chamber. The crown would have to be about 20 mm higher (18 mm: 44 cm2, 22 mm: 60). The bypass with its flap is not in that.

**Small filter, 15 cm2 across and 25 deep (hart, `50791433`; `filt2.rs`): not there either. Correction:** the 15 cm2 above were added up from separate spots. In one piece it is 13.5 cm2 at most, in the middle above and behind the chamber (y -13 to 12, z 108 to 146, along x), with 3 mm for its walls. That is the gas's own way to the high opening. Over the computer this way has only 6.4 to 7 cm2 in all, so the filter and a way round it do not both fit. Chamber is planned for one of today's cells, two small ones staggered are the option in the same outside size.

**Plan now (coordinator, 22 December, night):** one of today's cells, high opening, no filter, head stays its size. Cam has the choice of tests in front of them. No cells in any head before Cam's answer, audit's reading and the tests. The opening's rim is drawn once audit has agreed.

**High opening, first sketch (`rest.rs`, `lid.rs`), audit agreed to it alone as a direction (hart 6h part 5, `05ecd4cf`):**

- **By itself the head with its neck does not come to rest on the slope.** Resting poses for two guessed balance points: back edge and neck ring (opening 40 to 63 mm from the floor), either side (29 to 96), face (104 and more), and for the higher balance point also the crown (8 to 22, a narrow balance). Propped up or pushed against something, about one direction in seven leaves less than 15 mm on average, 1 mm at worst.
- **Lid 76 x 22 standing 5 mm off the shell:** slot of 8.9 cm2 all round. It looks like a spoiler, not good. A rim of 15 mm would be worse.
- Better for the look: a flush cover with a fine seam like the side covers. A flat hand can close that one. hart has to say.
- **gryp's change (`07903217`):** ring 4 mm proud, chest skin and base top end at -4, base 29 high plus ring, ring r 35, hole in the chest 77 across. No round board below: driver boards stand upright in front of and behind the clutch, up to +67. They stay inside the 26 x 52 post, so nothing changes outside.
- **Bridge capacitors (nogn):** the reserve places at the front (x 19..35, y +-28..44, z 70..95) are free again. nogn suggests dropping the capacitors, the coordinator decides. If they stay, all three go in the empty battery chamber, 80 to 100 mm of wire is all right.
- **10 to 15 mF on the 12 V side (nogn, for the time with a battery):** 10 or more flat capacitors of about 7 x 4 x 3 mm. nogn tries to fit them on the head's own boards. No space set aside, nothing chosen.

**Cam, 22 December: only RobStride motors in the whole robot, neck included, still short.** The two slim motors and the 26 x 52 post are out, everything above about them is history. Room for a nod motor of 46 x 44 mm (EL05, RS05) in the head with one cell, no filter, no lead, no capacitors (`robo2.rs`, `low.rs`; boxes, nothing measured):

- **On the nod axis, lying across, body fixed to the head: fits if the axis comes down from z 60 to 48 to 50** (x -5 stays) **and the wall behind the power parts starts at z 68 to 70 instead of 54,** so `Q1`, `Q2` and `Q44` move up by about 15 mm (nogn has to say). With the wall as it is, the axis would have to go forward to x +2 to +3 and the head would sit 2 to 3 mm forward instead of Cam's 9.
- Around it at z 50: 3.6 mm to the wall's steel and air, 4 to the fan, fan 3 mm under the chamber. The motor looks 6 mm out of the head's underside. With a chamber 34 high instead of 40 there are 6 mm above and below the fan, but then the gas way past the cell is too small.
- **Beside the axis with belt or link: not for 46 mm.** Largest there is about 34 across and 44 long, front to back at x -8, y 28, z 64.
- **Motor's case to the cell: about 28 mm.** gryp wants 45 to the winding.
- **How short:** with the axis at z 50 the head's lowest point over the full nod is 32 mm under the axis, over a flat chest. With 8 mm of air the axis sits about 40 mm above the chest instead of 71, the underside about 23 mm above it. Shoulders, raised arm, fingers and wires not checked.
- **Open, also before this: the fan's air.** It has only 3 mm to the chamber above it, which covers most of it, and now 4 to 10 mm to the motor below.
- **Two switches that feel the neck** (hart `fe226ea4`): at the lock, gryp's place. Inside the head their wires need a way to the battery board.

**High opening, hart's answer:** the resting poses meet the 15 mm. New rule proposed, audit has to agree: with half the edge covered 6.4 cm2 stay free. A flush cover is out. Foil that tears at about 0.05 bar with a second weak line, edge of metal (gas about 450 C), gas leaves backwards and up. **Idea: a long shadow gap under the crown's edge** (`band.rs`): at z 130 a band round the back is 185 mm long behind x -10, so 7 mm x 185 is just possible. The gas comes up in the middle 66 mm and has to spread sideways behind the shell: 6 to 13 cm2 there up to y 42, before walls. Not drawn, not for Cam before audit's answer.

**RobStride neck, version A (gryp, `arm/tool/short-neck/ROBSTRIDE.md` on #234): turn motor upright in the neck, its top 26 mm over the chest's skin, nod motor held by the neck, axis at head z 50.** All by boxes and formulas (`shoulder.rs`, `hold.rs`, `fangap.rs`, `side.rs`). Visible neck is skin to underside:

| Visible | Desk base (gryp) | Head to chest, smallest, nod -22.5 to 32.5, turn up to 90 | Neck's shoulder to the head's underside: at rest, nodding back, nodding down |
|---:|---:|---:|---|
| 40 | 30 | 22 (26 straight ahead) | 14, 5, 1 |
| 43 | 27 | about 25 | 17, 8, 4 |
| 47 | 23 | 29 | 21, 12, 8 |

- **The chest gap is safe for fingers from about 43 mm on, the gap under the chin at none of these heights.** A skirt needs room for its folds: 1 mm at 40, 8 at 47. **skul's pick: 47 visible, base 23, soft skirt.** Or 40 with the turn motor 7 mm lower, then the base is about 37.
- Base 23 high weighs roughly 3.1 kg, all 4.7, tips at about 19 N at the crown (goal 20).
- **Slot in the floor:** a half barrel round the nod axis, r 26, fixed to the neck, keeps it closed with an even gap. The SSD is 1 mm from it and has to move a little.
- **A skirt or barrel closes the fan's inlet round the neck** (2,000 mm2 were counted there). New inlet needed. Candidates: lower rim of the round side covers, underside beside and behind the neck. Not checked.
- **Fan between motor and chamber, by formula, warmest room at 36 W, clean / dirty / pessimistic:** free 37 / 36 / 26. With 4 mm below and 3 above 32 / 31 / 20. With 5 and 6 mm 35 / 33 / 23. So 5 to 6 mm each are wanted: axis at z 46 with the second board 5 mm lower, or a chamber 34 high. A mock-up has to confirm.
- **Shadow gap for the gas, 7 x 185 at z 130:** all 12.9 cm2, 6.5 with the middle half covered. Sideways way inside its own steel wall at least 7 cm2 per side up to y 38, then it closes quickly. 8 mm gives 7.4. A first render looks like a headband and cuts the round side covers, so it has to follow the crown's edge.
- **Until Cam decides about the cell** (hart `b89acb29`): a closed aluminium box of 25 x 79 x 32, 1.5 mm thick, fills the bay and weighs 40 g like the cell. Screwed from inside, marked.
- **hart's board** (about 50 x 22 x 9, outside the chamber): upright beside the computer, where 23 x 10 x 70 is free. Hardly any air left. The two neck switches end there on two separate plugs.

**Decided by the coordinator, 22 December: 47 mm visible, base 23. The reason is fingers, not looks.** At 40 mm the gap under the chin closes to 1 mm when the head nods, and only 22 mm are left to the chest where 25 are usual. Cam sees 33, 40 and 47 side by side and can still choose shorter. audit agreed on paper to the RobStride 28 mm under the cell (hart, `HEAD_LFP.md` 6b); if motor or place change, that yes is gone.

**Smallest gap from head to chest at 47 mm, mm (`map.mjs`, older chest shape, arms hanging, outside r 38 round the neck):**

| Nod \ turn | 0 | 15 | 30 | 45 | 60 | 75 | 90 |
|---:|---:|---:|---:|---:|---:|---:|---:|
| -25.5 (3 past the stop) | 30 | 29 | 29 | 28 | 28 | 27 | 27 |
| -22.5 | 32 | 32 | 31 | 31 | 30 | 29 | 29 |
| -15 | 39 | 38 | 37 | 37 | 36 | 36 | 36 |
| -7.5 | 45 | 44 | 44 | 43 | 42 | 42 | 42 |
| 0 | 48 | 47 | 47 | 47 | 48 | 48 | 47 |
| 7.5 | 46 | 45 | 44 | 44 | 45 | 45 | 46 |
| 15 | 42 | 42 | 41 | 41 | 41 | 42 | 43 |
| 20 | 40 | 40 | 39 | 40 | 40 | 40 | 41 |
| 25 | 39 | 38 | 38 | 37 | 37 | 38 | 38 |
| 32.5 | 35 | 35 | 34 | 33 | 33 | 33 | 33 |
| 35.5 (3 past the stop) | 33 | 33 | 32 | 31 | 31 | 31 | 31 |

- **With or without the cell, same gaps:** the stops set them, not the weight, as long as the stops still hold with the rubber squeezed flat. The nod motor's body is held by the neck, so it does not hang on the head. The dummy block weighs 40 g like the cell. **That weight is on purpose, do not make it lighter:** balance and fall figures then hold for both versions.
- **Skirt (`inlet.rs`):** from the neck's shoulder to a ring of about r 33 on the underside. Straight length in front 25 at rest, 9 fully nodded down; at the back 25 at rest, 45 fully nodded down. Five folds of 6 mm depth in 0.6 mm silicone need about 8 mm folded and reach about 60. So it fits at the worst position, by hand and tightly.
- **New air inlet (`under.rs`, `inflow.rs`): slots in the head's underside, facing down.** Free area with room behind it: under the chin 8 cm2, beside the neck 7, behind the neck 11. The part behind is out, too close to nape outlet and gas side. 15 cm2 with 60 % open are 9 cm2: warmest room at 36 W about 33 / 31 / 20 C (clean / dirty / pessimistic), with 13 cm2 34 / 33 / 22. The lower rims of the side covers could add about 4 cm2. No rain falls in from above or the side, splashes from the chest are not checked. It is no further from the chest than before, 47 mm.
- **Correction, gas way sideways (`along.rs`):** the "7 cm2 per side" was cut the wrong way. Across the flow it is less. Inside its own steel wall, 34 mm deep in from the outside, per side:

| Along the band from the middle, mm | 33 | 40 | 46 | 50 | 56 | 60 | 66 | 70 | 75 | 80 | 85 | 90 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| cm2 | 3.8 | 3.6 | 3.7 | 3.6 | 3.6 | 3.9 | 7.6 | 8.9 | 8.9 | 2.6 | 2.5 | 2.5 |

  With the middle half covered (free from 46 mm on) both sides together have 7.2 at the tightest before the slot opens, 6.4 are needed. Past the cell it stays 6.4 and over the computer 6.4 to 7, so those are the tightest spots. The whole way as one table comes with the redrawn shape.
- **nogn: `Q1`, `Q2`, `Q44` can move up the full 15 mm by boxes** (board x 43 and 56). Keep board x 41 to 62, y 43 to 55 on the back free. The neck plug loses its place there.

**Correction from gryp, 22 December: 47 mm visible goes with a base of 30, not 23.** Visible plus base is about 77 mm, because the turn motor has to stay where it is over the skin, or it touches the head again. 40 goes with 37, 33 with 44. New neck top: r 25 up to 28 over the skin, r 18.5 up to 32, holder 30 x 30 above, nod axis 64 over the skin. Skin hole 79 mm.

- **Neck top to the head's outside over the real nod (`stack.rs`, sharp edges):** fully down (32.5) shoulder 5.2, cap 2.0 mm; fully back (-22.5) 9.8 and 6.5. 3 degrees past the stop 3.8 and 0.8 in front.
- **If a stop fails or is set wrong (`fail.mjs`):** nodding down, the cap meets the chin at about 37 degrees, the head is still 29 mm from the chest there. **Nodding back nothing else stops it in time:** 25 mm at -27.5, 24 at -30, 22 at -33 (turned 90). So the rear stop is a fixed mechanical one, not adjustable, and squeezed flat it holds at -27 or before. Turning to 120 is no worse than 90.
- **Skirt, more room (`foot.rs`):** held 20 mm over the skin instead of 27 it has about 15 mm folded instead of 8, and has to reach about 50. Folds need about 8. A sample of the real material decides.
- **Gas way, new from hart:** tight places one after the other add up (6.4, 6.4, 7.2, 7.4 act like about 3.4). Draw it smooth, no steps, round corners, mark every sudden change in the table. With one side covered 6.2, a little more sideways wanted. Floor for 0.4 bar instead of 0.2: about 0.7 mm steel instead of 0.5 for the same stress, by hand and cold.

- **Which way 32.5 degrees is:** nodding down, chin towards the chest. The underside is flat only up to 29 mm in front of the neck axis, then the chin slopes up by about 27 degrees. That is why the shoulder keeps 5 mm there. Backwards the underside is flat, and there it is 22.5.
- **33 mm visible:** 16 mm to the chest at the smallest, nod and turn included.
- **Nod motor's closed end on the robot's right,** because the 48 V wires reach the board there. The plug reaches 33 mm from the axis: up it hits the fan, forward the second board, back the main board. Only down into the holder is left. Not drawn.
- **Tray for 0.6 bar instead of 0.2 (hart, coordinator: twice the highest pressure):** about 0.9 mm steel for the same stress, cold, planned as 1.0 with beads. Half a millimetre of height, roughly 60 g for the tray and 40 for the gas way. A smooth way does not reach 0.1 bar with a hand over the slot: by usual loss figures the places act like about 4 cm2 instead of 3.4, so about 0.2 bar instead of 0.3. **So: floor for 0.6 and a smooth way.** Seams and glands are the harder part. Hot strength not counted.
- **Chest's air (rose through hart):** the chest sucks in through slots round the neck, front and sides, closed at the back, and blows out low at one side. So no warm air under the chin while its blowers run. With them dead warm air can rise there, to be tested.
- **Weight with and without a cell, by hand, steel 1.0 mm:** tray about 120 g, gas way about 80, cell 40. Of the 200 g of steel about 100 come from going from 0.5 to 1.0 mm. A head without a cell only needs none of it for safety. Open with the coordinator: carry it in both, so fall and balance figures hold for both, or leave it out and test that head on its own.
- **Head swap and the nod motor's plug:** both neck motors come off with the head, the swap only opens the contacts at the lock. The nod motor's plug is opened for service only.
- **Nod motor's electrical power is open.** The 1.1 A at 48 V (53 W) is withdrawn by gryp, too low for a stuck motor. Do not use it.

**Weight of the new head (`mass3.rs`), with the nod motor, without turn motor, neck tube, holder and lock (gryp). Partly guessed, nothing weighed:**

| | Expected | Range | Balance point over the chest's skin | Part that nods | Holding the nod, at most |
|---|---:|---|---:|---:|---:|
| **First heads:** tray, gas way, block or cell | **1,160 g** | 880 to 1,490 | 99 mm | 920 g | 0.21 Nm |
| **If the cell is dropped for good** | **920 g** | 690 to 1,170 | 90 mm | 680 g | 0.12 Nm |

- **Coordinator, 22 December:** tray, gas way and block stay in all first heads, cell or not, so there is one head to test. If Cam rules the cell out for good, all 240 g come out in one change.
- **The nod motor's 1.1 A does not count.** Whoever used it has to use gryp's new figure.
- **Gas way, audit's rule now as a pressure:** middle half or any half covered, never over 0.2 bar in the bad case, everything round it holds twice what it can get to. Needs an acting area of 4.2 cm2, about 4 are there by estimate. Walls: 300 C at full pressure under 1 s, 600 C in front of the cell's ends for 30 s with hardly any. About 1.1 mm plain or 1.0 with beads (hart, strength at 300 C to be looked up). Cold test of tray, seams and glands at about 1 bar. Air test without a cell: blow in at the cell's place, pressure against flow.

**Weights for safety (coordinator, 22 December): 1.5 kg stays for lock, falls and tipping until parts are weighed. No better estimate replaces it, only real weights.** Gas way and tray exist only because of the cell: draw them to the pressure rule, get the weight, move on.

**Tray, seams first (`seam.rs`, boxes; decided: smooth way and 0.6 bar, tested as the finished tray with seams, glands, cable and foil, for leaks too):**

- **A screwed lid does not fit.** The tray is 3.8 mm from the outside, 3 of it shell. A 4 mm flange all round the top or at an end would leave 0.2 to 1.4. Only front and back edges have room, the ends have none.
- **Proposal: no lid.** Tray and gas way are one welded part, closed for good after the cell is in, swapped as a whole. Left are the weld, three glands and the foil at the slot. Welding near the cell needs hart's yes.
- **Glands** (plus, minus, thin wires): upper back wall above z 120, where the wall behind the power parts ends, side by side and not opposite a cell's end.
- **Acting area with the middle half covered, estimate:** 4.0 cm2 smooth, 4.2 with the way in past the cell rounded, 4.2 with a guide sheet in the sideways bend, **4.5 with both, about 0.17 bar.** No extra room needed. The air test has to show it.

**Tray without welding near the cell (coordinator: assume no weld with the cell inside). By boxes and hand, replaces "one welded part":**

- **The gas way is the lid.** It sits on the tray's open top and is screwed along front and back only, where a 4 mm edge fits (z 126 to 129, 0.9 mm to the shell's inside, 4 to the cameras). At the two ends the seal lies on a 3 mm lip that points inwards. All welding is done before the cell is there.
- **Cost:** no bigger tray and no bigger head. The opening on top gets 75 mm long instead of 81, both ends of the cell stay under the lip by 3 mm. The way past the cell (6.4 cm2) stays. About 12 screws M2.5 and edges 3 mm thick, roughly 35 g more. Head then about 1.2 kg expected, safety number stays 1.5.
- **Seal:** flat, heat-proof, no rubber. Pressure on the lid 131 N at 0.6 bar, 219 at the cold test, squeezing the seal takes far more, some thousand N by guess. Seal not chosen. This long seam (about 210 mm) is now the weakest spot.
- **Other way, a small lid at one end:** 4 screws, but 3 mm of length lost, and the leads can hardly be led to the glands. Not taken.
- **End of life, proposal, hart to confirm:** tray, cell and hart's board are one unit and swapped as one with an ordinary screwdriver, unplugged first. The lid's screws are sealed and marked "do not open, send back". Only our workshop opens it, cell discharged, fresh seal and foil after. **Nobody opens it at home.** After a hard fall, a torn foil, heat or smell it is never opened: head off, outside, away from anything that burns, then collected as a damaged lithium battery by the rules for those.
- **0.17 bar is an estimate, 15 % under the limit. Nothing is built before the air test, and the margin is not to be spent on paper.**

**Checked against rose's newest chest (107 mm ring) and the arm straight up (`pose.rs`, `pose2.rs`, points about 2 mm apart, good to about 1 mm). Replaces the older gap table:**

| Visible | Smallest gap to the chest inside the stops | 3 degrees past the rear stop |
|---:|---:|---:|
| 33 | 14 | 12 |
| 40 | 21 | 19 |
| **47** | **28** | **26** |

- **The rear hard end has to hold at 25.5 degrees now, not 27.** Turned any way it is about the same. Nodding down 32 and 30.
- **Raised arm, straight up:** more than 40 mm from the head in every nod and turn, at 33 and 47 visible. One pose only, not the closest one the arm can reach, no hand.
- **Rim round the neck against water (rose, 3 mm):** fine up to about 45 mm from the neck's axis, further out it eats into the finger gap.
- **Air:** both intakes are at the neck and suck. The head blows out under its back edge, about 70 mm over the skin, where rose's slots are closed. With the chest's blowers dead the head breathes up to about 65 C for up to 15 minutes: **above what the head can cool at any power, so it has to throttle or shut down too.**
- **Marking on the tray itself:** what to do alone with a damaged head, hart's rules in 6h.

**gryp's new neck top, end bars and clutch (`bars.rs`, boxes; nod axis head x -5, z 50):**

- Stepped cap: 2.6 mm to the chin fully down, 1.4 at the hard end of 35 degrees. Shoulder 5.2 and 4.0. Back 7.4 and 6.2.
- Hard-end bars on the head: they fit. Front 7 mm to the second board, rear 5 to the SSD. About 1,200 N each in a hard fall: goes into the frame's redraw. The half barrel at r 26 is dropped, it would run into them. The skirt closes the slot.
- Slipping clutch on the shaft side (left): 40 across fits, up to about y 36, so 14 mm from the motor's face instead of 8. 7 mm to the SSD. It sticks 3 mm out of the underside, inside the skirt.
- **The rear hard end at 25.5 degrees is what 47 mm rests on.** Mechanical, fixed.
- **Arm against head:** an arm that comes up from the side or across the body can reach the head, no neck height prevents that. Needs the arm's real poses (rose) and a keep-out space round the head. The head sweeps the space in `env.rs`.
- **Hot chest air is a requirement now (coordinator):** the head throttles or switches off by itself, on a report from the chest or by its own sensor in the inlet.

**48 V in head and neck: two nets, see [`electronics/BUS_VOLTAGE.md`](https://github.com/muni-works/rose/blob/main/electronics/BUS_VOLTAGE.md).**

- **Head boards hang on `VIN_F`** (nerv's port 5, pack side): 50.4 V full, 58.1 V lasting in a pack fault, 95 V for 20 us.
- **Both neck motors, and everything in front of them in the head (nogn's motor switch, hart's current limit), hang on `VBUS48`** (port 6, motor side): up to 57.6 V in strong braking, 64 to 94 V with a dead brake board, no guaranteed end, 94 only as long as nerv's clamps live. So the wires in the neck carry both nets, kept apart.
- Which row each part is rated for: nogn, hart and gryp say so for theirs, nothing stated yet.

**When the nod clutch slips (`slip.rs`, by hand, inertia about 0.0055 kg m2, 0.5 Nm per g):** it keeps pulling with its slip torque, so a good one gives a nudge, not a drop.

| Slips at | 3 g, 20 ms | 4 g, 20 ms | 6 g, 20 ms | 4 g, 50 ms |
|---:|---|---|---|---|
| 1.8 Nm | nothing | 1 deg | 6 deg | 9 deg, crown 0.5 m/s |
| 1.0 Nm | 4 deg | 8 deg | 21 deg | 49 deg, crown 1.2 m/s |

- A clutch that holds nothing any more: the head falls onto its front stop, crown about 0.6 m/s.
- The motor's own sensor does not see a slip. Only an angle sensor on the head's side does, compared with the motor's. **So that sensor is a must.**

**Tray's closure, back to the gas way as screwed lid (hart's figures for the seal, `e64fef85`):**

- **The cap in the small end does not fit.** The seal needs about 2.4 kN there (5 N/mm2 on 120 x 4 mm). An inner frame 4 mm wide leaves an opening of 19 x 26, the cell with its insulation is about 20 thick. With 3 mm it just passes, but frame, seal, cap and lip against the jet take about 7 of the 8 mm in front of the cell, and 6 have to stay free.
- **Lid:** 210 x 4 mm need about 4.2 kN, 12 screws at 350 N. Nuts welded on outside the gas space. A rib at each end, where no screw is. Lip against the jet. New seal at every opening. Tested hot with the real seal and screws.
- **Marking on the tray: draft text from hart, not to be printed before a trained person has confirmed it. Taking damaged cells back is promised to nobody.**

**Air outlet with a cell: not straight below the gas slot (hart), the rule counts for outlets too.** The slot goes round the whole back to x -10, so every place at the back or the rear sides is below it.

- Forward along the sides to in front of x 10: only about 2.6 cm2 per side, half of today's outlet. Costs about 5 C of room temperature and blows near the inlet.
- **Proposal: outlet stays at the back and gets a flap that is held open by power and closed by a spring,** with a switch that reports it, and a lip under the gas slot. A flap moved by the air alone will not do: the fan pushes with a few hundredths of a newton, less than the flap weighs. Room not checked. Only for the head with a cell.
- 65 C air: with a cell the head goes off as soon as the robot sits, not after 15 minutes (cell 56 to 58 C, its sheet allows 55 in use).

**Fingers at the neck (`round.rs`, `loop.rs`, boxes and the rendered head, nothing measured, no tolerances taken off). Requirement from audit, hart and the coordinator: 25 mm free everywhere, or a cover that never pushes back with more than 20 N and is not pressed flat at the end of travel. Calculate with 2.5 Nm.**

Smallest gap between head and the turn motor's shoulder (r 25, 28 over the skin), 47 visible, nod -25.5 to 35:

| Round from the front | 0 | 30 | 60 | 90 | 120 | 150 | 180 |
|---|---:|---:|---:|---:|---:|---:|---:|
| Gap, mm | 4 | 4 | 9 | 18 | 11 | 9 | 8 |
| Distance from the nod axis, mm | 41 | 40 | 31 | 18 | 29 | 37 | 38 |
| Head level | 19 | 19 | 19 | 19 | 19 | 20 | 20 |

- **47 visible with a base of 30 does not meet it, not even with the head level.** A soft skirt does not save it: with 4 mm between hard parts it is pressed flat, and at full nod its line runs behind the shoulder's edge.
- Smallest gap if the turn motor sits lower under the nod axis (either a deeper base at 47 visible, or a longer neck):

| Nod | 0 | 5 | 10 | 15 | 20 | 25 mm |
|---|---:|---:|---:|---:|---:|---:|
| -25.5 to 35 | 4 | 9 | 14 | 19 | 24 | 29 |
| -15 to 25 | 9 | 14 | 19 | 24 | 29 | 34 |
| -10 to 15 | 13 | 18 | 23 | 28 | 33 | 38 |

- So about 24 mm lower for the full nod with 2.8 mm of tolerance: base about 54 at 47 visible. **Still open then:** the wedge between the underside and the slim stem above the motor. It gets narrow at any height and needs a soft skirt with room to stay thick, not checked.
- Rear hard end at 22.5 instead of 25.5: 28 mm to the chest less 2.8 is 25.2, points good to about 1 mm, so hardly any reserve.

**Wire loop at the nod motor's closed end (`loop.rs`):** a disc r 20 round the nod axis is free from y -22 to -34: 3.4 mm to the 48 V wires on the board, 6.6 to the side's outside, 13.8 to the neck top. At -37 4.7 to the outside, at -40 2.0. The motor's own plug is not in this check.

**Flap at the back outlet (`flap.rs`):** one single flap does not fit. Below the computer there is room for a band 60 wide and at most 6 mm deep and high, 3.6 cm2. About 5 are needed. Narrow slats side by side are an idea, not checked.

**Every spot where the head closes on something (47 visible, base 30). Calculate with 2.8 Nm (clutch 2.5 and the head's weight 0.3), stuck clutch 5.8. Tolerance 2.8 mm is gryp's estimate.**

| Spot | Gap | Less tolerance | From the nod axis | Force at 2.8 / 5.8 Nm |
|---|---:|---:|---:|---:|
| Chin to motor's shoulder, front | 4 | 1 | 41 | 68 / 141 N |
| Underside to shoulder, side | 18 | 15 | 18 | 156 / 322 N |
| Underside to shoulder, back | 8 (at 25.5 back) | 5 | 38 | 74 / 153 N |
| Hard-end bars to gryp's holder, front and back | 0 at the stop | 0 | 23 to 26 | 122 / 252 N |
| Underside to the slim stem, all round | narrow wedge | 0 | not listed yet | |
| Chin to chest | 31 | 28 | 49 | 57 / 118 N |
| Back of the head to chest | 28 (at 22.5 back) | 25 | 56 | 50 / 104 N |

The chest is rose's skin for the 28, a flat skin for the 31. A raised arm stays over 40 mm away in the one pose checked. The last two are fine for fingers, not for a child's hand.

**Rear hard end: 22.5 degrees (skul's choice, gryp and audit fine with either).** 28.4 mm to rose's newest chest at the stop, any turn (`pose3.rs`), 27.8 required, so 25.6 are left after 2.8 of tolerance. Neck stays 47.

**Turn motor 24 mm deeper (proposal A, coordinator's pick too, waiting for gryp and rose): the wedge at the slim stem (`wedge.rs`, calculated, not drawn).**

Gap between the stem's wall (r 17) and the head at the hard ends:

| Height over the skin | 8 | 12 | 16 | 20 | 24 | 28 | 32 |
|---|---:|---:|---:|---:|---:|---:|---:|
| Front, 35 down | 25 | 21 | 17 | 13 | 9 | 5 | 1 |
| Back, 22.5 back | 30 | 26 | 23 | 19 | 15 | 11 | 7 |

- **25 mm free everywhere is impossible at the stem.** A slimmer stem (r 10) changes it by 1 to 2 mm only. It needs a soft cover.
- **Cover held on the motor's edge (r 25, 4 over the skin), foot r 33 under the head:** shortest straight length 30 in front at 35 down, 34 at the back at 22.5. Longest 68. Less 2.8 of tolerance 27 are left. Folds pressed together about 8 (guess), an adult's finger 16: 24. So it is not pressed solid, 3 mm to spare. For a child's finger of 6 mm 13.
- **Pushing in sideways is the open part.** A finger has to be kept out of the narrow part above about 24 mm. Idea: stiff hoops in the folds, soft in between, so it folds easily but does not give inwards. Force, material and ageing only by test.
- It has to stretch from about 8 to 68 mm. Not proven with any material.

**After gryp's and hart's answers:**

- **Stem 24 mm longer holds by hand:** 17-4PH tube r 10, 2 mm wall, 140 MPa in the hard fall. The holder at its top stays 30 wide. **The lock is the hard part:** ring, lip and the plate's hole about 5 mm bigger across, or about 66 mm deep below the plate instead of 42. Not drawn or checked by gryp.
- **Body pack (hart):** at least 15.5 mm between the neck and the pack, 20.5 wanted, shield between, plus the motor's heat. To settle with rose.
- **Skirt over the bars and the wedge:** with the deeper motor it goes round both. The bars reach 29 mm from the neck's axis with the head level, the foot sits at 33, so 4 mm less the skirt's thickness. By geometry it fits, under 20 N is unproven.
- **Slats at the back outlet (`slats.rs`, hart accepts them: a spring for each, each position seen, 2 mm between moving edges, metal):** room for a band 60 x 12, 6 high, 2.0 mm to the parts. Two slats of 5 leave about 5 cm2 before springs, bearings and sensors, about 5 are needed. **Too tight to count on.** Otherwise the outlet moves, about 5 C of room temperature.
- **Children (hart's recommendation):** no nodding near them, locked mechanically or without power, until the neck is safe for a child's hand.

**rose: 24 mm deeper fits on paper** (54 below the skin, neck plate at +110). 60 mm across are free between the shoulder motors with the lock leaning its full 15.3 degrees, so a base up to 50 wide. About 50 mm below it down to the brake board. **But the lock itself must not get deeper, and has only 6 mm of air to the side.** So of gryp's two ways only the wider one is left: 5 mm across is 2.5 a side, 3.5 mm of air would remain. Open: gryp's confirmation, rose's yes to 3.5, the turn motor's heat between the shoulder motors.

**Air outlet with a cell, decided with hart: it moves forward along the sides, no flap, no slats.** About 5 C of room temperature is accepted. Conditions: no part of it under any part of the gas slot, also with the head on its back or side; no warm air back into the inlet; test gas with the fan stopped, upright, on its back and on each side, under 1.1 % everywhere, once with hot gas. By position: slot x -10 and further back, outlet x 10 and further forward, so 20 mm apart along x, and neither lies over the other upright or on a side. **On its back the outlet is above the slot,** hot gas can rise towards it: asked hart. Air speed there with 5.2 cm2 and 3 to 4 l/s is about 6 to 8 m/s, noise near the microphones not checked.

**Nod locked near children, proposal:** the motor lowers the head slowly onto its front hard end and switches off. It cannot sag any further from there. The head's own weight is at most 0.3 Nm: 7 N at 41 mm, 13 at 23, 17 at 18, so under 20 N even while sinking slowly. The head then looks down. Not checked with gryp: how slowly it sinks without power.

**Nod locked by default (coordinator, through hart), replaces the parked nod above:** a person enables nodding for one session, locked again after power-up, stop and head swap. Locking never moves the head, no power means locked, a caught finger comes free by hand.

- **Room (`lock.rs`, boxes):** left beside the clutch (y 22 to 36) 5.9 mm to the outside, 3 of it shell, so about 2 mm. Right beside bearing and loop about the same. **A separate brake disc at either end does not fit.** Outwards there is room: r 22 instead of 20 round the clutch leaves 5 mm to the SSD.
- **Proposal to gryp:** a spring-closed band or shoe round the clutch's motor side, held on the motor's body, opened by a small magnet in the neck. The clutch stays between lock and head: pushing the crown with about 17 to 24 N (1.8 to 2.5 Nm) frees a finger, up to 3 N more for the head's weight. The lock should slip by itself too, at about the same torque, in case the clutch is stuck. Place for the magnet not found yet.
- The locked head stays where it is, so it can look straight ahead. No parked look needed.

**Gas slot with its ends turned backwards (hart: 20 mm to the outlet is not enough with the head on its back).** By hand: middle half covered leaves 7.4 cm2 of slot (2 x 46 x 8 mm). Turning the last 30 mm a side by 45 degrees leaves 6.0, less than the 6.4 needed. With those 30 mm 10 wide instead of 8 it is 6.8. The turn itself costs pressure too, not counted. So: 45 degrees and 10 mm at the ends, closed wall between gas way and outlet, hot test on its back decides. Slightly visible, ask the coordinator before Cam sees it.

**Nod not enabled: two ways, Cam's call through the coordinator.** Resting on the front stop without power (simple, looks down), or a brake that holds the head level (looks ahead, an extra part, not confirmed by gryp).

**New neck, settled on paper with gryp and rose (22 December): turn motor 24 mm deeper.** Motor's edge r 25 up to 4 over the skin, cap r 17 up to 8, stem r 10 from there to the 30 mm holder, nod axis 64, 47 visible, desk base 54, skin hole 82. Lock about 43 deep, 7.0 mm of air to the shoulder motors by gryp, 7.5 by rose, 5 needed. Nothing drawn in 3D or measured. Section at both hard ends: `neck-section.svg`.

Smallest gap over the nod 22.5 back to 35 down, with the distance from the nod axis (`newneck.rs`, tolerances not taken off):

| Round from the front | 0 | 30 | 60 | 90 | 120 | 150 | 180 |
|---|---:|---:|---:|---:|---:|---:|---:|
| To the motor's edge, gap / axis | 28 / 44 | 28 / 42 | 31 / 32 | 42 / 19 | 36 / 30 | 34 / 36 | 34 / 38 |
| To the cap | 25 / 38 | 25 / 37 | 30 / 31 | 39 / 18 | 34 / 28 | 31 / 33 | 30 / 33 |
| To the stem, up to 30 over the skin | 5 / 32 | 7 / 31 | 13 / 23 | 17 / 17 | 14 / 21 | 12 / 28 | 11 / 28 |

- The stem's wedge closes further above 30, down to about 0. Only the soft cover keeps fingers out there and at the bars.
- **Back of the head to the chest:** 28.4 less 3.3 (rose counts 1.5 for the skin) is 25.1. Hardly any reserve.
- **Whole hand at the two chest gaps:** 25 to 28 mm is not enough, the cover does not reach there. Open.
- **Friction ring (gryp), always on, set to 0.6 Nm, 0.4 at least, 0.8 at most:** holds the head level without power, no parked pose needed. **It fits on the right (`ring.rs`)** as 3 mm more beside bearing 7 and loop 5: out to y -37, 4.7 mm to the outside, 3 of it shell, 1.7 of air.
- **Key switch and button (hart, not decided):** nothing fits in the middle of the back, 4 to 7 mm to the computer. At the rear sides, x -50 to -42, z 60 to 90: right 19 to 23 mm from the outside to the parts, left 8 to 12, both with 3 mm of shell. About 95 mm apart.
- **Condition for the deeper motor (gryp):** the turn motor's plug reaches out to about r 33 and does not pass the lock's r 24.5. The motor with its socket (r 23, from the maker's 3D file) does. Idea: a flat printed strip soldered to the socket's pins, motor and strip swapped together. **Not tried, needs a real motor.** Until then the deeper motor is settled for the room only. The nod motor keeps its plug.

**Skirt's lower hold (`collar2.rs`): on a collar of its own round the cap (gryp's A), because the r 25 edge has only 1 mm of wall.** Foot r 33, tolerance 2.8, folds and an adult's finger need about 24 (8 of it a guess):

| Hold | Shortest straight length, less tolerance | Hard part to head |
|---|---:|---:|
| r 25 edge at 4 (before) | 29.6, 26.8 | 27.7 |
| A, collar up to 8, groove at 6 | 26.9, 24.1 | 24.4 |
| **A low, collar up to 6.5, rim at 5** | **27.9, 25.1** | 25.9 |
| B, edge raised to 10 | 25.7, 22.9 | 21.8 |

B is out. A works only with a low collar, about 1 mm to spare instead of 3. The cap (r 17 up to 8) is then the highest hard part, 25 to the head. The foot stays at r 33 because the bars reach 29.

**Whole hand between head and chest, hard edge set back with foam in front (audit's idea, `hand.rs`, boxes): does not fit.**

- **Hand:** NASA Anthropometric Source Book 1978, as reprinted in a US guideline: thickness at the middle knuckle, men 1.3 +- 0.1, read as inches. That makes about 37 mm for a large man (95th percentile, own calculation from those two numbers). With the thumb about 50, from a course handout without a source, not reliable.
- **Hard gap needed:** 37, about 4 for foam pressed flat (guess), 3 of tolerance: about 44.

| At the hard end | Gap today | Hard gap possible with today's parts | Missing to 44 | In the way |
|---|---:|---:|---:|---|
| Chin, 35 down | 30 | 32 | 12 | second board, then the speaker |
| Back, 22.5 back | 28 | 30 to 32 | 12 to 14 | hart's board, then the heatsink |

  3 mm of wall and 1 of air counted. On the chest there are only about 4 mm between skin and neck plate.
- **Ways that remain, rough:** neck about 16 longer (63 visible), or about 8 longer (55) with 25 down and 15 back, or no powered nod near people.

**Balance (hart: at most 0.3 Nm in any position):** the nodding part, about 1.26 kg, has its balance point about 43 mm over the nod axis, 0.53 Nm lying down. 0.3 needs 24 mm. A counterweight about 12 mm below the axis would weigh about 660 g. The heavy parts (tray, cell, gas way, about 240 g, 40 to 80 over the axis) have no place lower down. Without cell parts it would be about 0.22 Nm (680 g, 33 mm). A spring helps upright only, not lying down.

**Two sunk buttons at the rear sides:** right fits. Left 5 to 9 mm behind the shell, enough only for a flat switch sunk 2 to 3 mm, best at x -42. Not settled: the outlet's way forward needs the same space on both sides.

**Rear stop counts as NOT met (audit, coordinator, 22 December).** 25.1 mm after tolerance against 25 is no margin. Any "met on paper" above for it no longer holds, until a cover is measured.

Both chest gaps for a whole hand, tolerance 3.3 (with rose's skin). Needed after tolerance: 37 for the hand and about 4 for flat foam, 41.

| | Today, after tolerance | Edge set back, after tolerance | From the nod axis | Force at 2.8 / 5.8 Nm |
|---|---:|---:|---:|---:|
| Chin, 35 down | 30, 27 | 32, 29 | 50 | 56 / 116 N |
| Back, 22.5 back | 28.4, 25.1 | 30 to 32, 27 to 29 | 57 | 49 / 102 N |

**The friction ring counts as unproven (coordinator, 22 December).** Nothing that depends on it is settled, also not the locked nod.

**Lowering the balance point, ways gone through by hand:** counterweight about 660 g, no. Moving the computer down 8 mm gains about 2 of the 24 kg mm needed, no. The cell below the nod axis, under the turn motor: the block is 79 long, so it would end about 133 below the skin, where the body pack begins (133.5), no; lying it is wider than the 50 to 60 mm free there. The cell out of the head: about 0.22 Nm, yes. **Other way round:** if no spot is left where a falling head can squeeze anything (longer neck and a proven cover), the fall itself is no longer the danger for fingers and hands. Hart and audit have to judge that.

**Arm against head (rose, by capsules):** upper arm and elbow stay 68 mm away. The forearm gets within 25 mm only when raised above about 90 degrees with the elbow well bent. Hand not included. A soft edge inside the head's shape has no room (3 mm of shell, parts behind it); 10 mm outside would change the look. Proposal: the soft layer goes on the forearm.

**Whole hand without foam: 37 for the hand and 3.3 of tolerance, so 40.3 mm (`hand2.rs`, whole head against rose's newest chest, turned 0 to 90; nothing measured):**

| | Audit's hard ends | Smallest gap down / back | Hard ends with about 1 mm to spare |
|---|---|---|---|
| A, 59 visible | 35 / 22.5 | 42.3 / 40.4 | 35 / 21 (42.3 / 41.5) |
| **B, 55 visible** | 32 / 18 | 40.4 / **39.8, too little** | **30 / 16 (41.7 / 41.4)** |
| C, 47 visible | 23 / 10 | **37.5 / 38.3, too little** | about 15 / 7, hardly a nod |

- **The base can shrink with a longer neck,** visible and base stay about 103 together if the motor keeps its distance to the nod axis: 47 and 56, 55 and 48, 59 and 44. gryp has to confirm.
- B at 30 / 16 less 3 of rubber leaves 27 down and 13 up, instead of 32 and 19.
- **gryp's newest heights at 47 visible:** edge 4, skirt rim 5, collar 6.5, cap 7, base 56 (lid over the motor 3 to 3.5 mm). Rear hard end 20 instead of 22.5 until the neck is chosen, about 27 after tolerance, enough for fingers only.
- **Overspeed sensor (audit, nerv):** room inside the wire loop, r 8 and 5 deep, 8 if the friction ring has a hole of 17 or more.
- **Overspeed sensor, told nerv:** magnet, gap, chip and board need about 5.5 mm by hand, 5 are there for certain, 8 with a hole of 17 in the friction ring. Flat cable only. Nearest magnets: nod motor about 10 mm (its stray field to be measured on a real one), fan motor 30 to 35, speaker 50. Steel right beside it: bearing and ring spring.

**Correction, torque at the nod axis in any position (`lying.rs`, nothing weighed). The "0.53 with, 0.22 without the cell" above compared a heavy head with an expected one and is wrong:**

| Nodding part | Light | Expected | Heavy |
|---|---:|---:|---:|
| With tray, gas way and cell | 685 g, 0.31 Nm | 916 g, **0.40** | 1,250 g, 0.54 |
| Without them | 493 g, 0.18 | 676 g, **0.24** | 930 g, **0.32** |

So the cell's parts make 0.16 to 0.22 Nm. **Without the cell 0.3 is likely met, not certain.** The counterweight of 660 g was wrong too: for the heavy head about 2 kg (hart is right), for the expected one about 850 g.

**Cover and a falling head (hart):** 0.13 to 0.25 J need 7 to 13 mm of travel at 20 N, about 3 are there. A 55 mm neck with the base kept at 56 instead of 48 would give the cover about 8 mm more. Not checked.

**How far the head can fall, no ring and no friction (by hand, balance 8 mm behind and 44 above the axis, so its highest point is about 10 degrees nodded down):**

| | 47 visible, 35 / 22.5 | 55 visible, 30 / 16 |
|---|---:|---:|
| Robot upright: to the front / rear stop | 25 / 32 degrees | 20 / 26 degrees |
| Energy upright at most, expected / heavy | 0.06 / 0.08 J | 0.04 / 0.05 J |
| Robot lying or leaning far: stop to stop | 57.5 degrees | 46 degrees |
| Energy then at most, expected / heavy | 0.38 / 0.52 J | 0.31 / 0.42 J |
| Give at 20 N, lying | 19 / 26 mm | 16 / 21 mm |

Upright 2 to 4 mm of give are enough, lying down no cover does it.

**47 or 55: picture with the coordinator for Cam (22 December).** Desk base 56 for both (gryp): at 55 the motor stays as deep as at 47, stem 8 longer, about 155 MPa. Cam keeps the cell in the head. No figure for the build is drawn before Cam answers. audit: the hand's unit is inches, 37 could be up to about 40.

**Soft cover at 55 (`collar55.rs`), nod axis 72 over the skin, 30 down and 16 back, low collar:** shortest straight length 37.6 in front, 44.4 at the back. Less 2.8 of tolerance, 8 for folds (guess) and 16 for a finger, 10.8 of give are left in front, 7 needed (hart, 15 degrees of lean). At 47 it was about 1. Highest hard part, the cap: 35.9 to the head, 33 after tolerance.

**Closer than 27 mm to the nod axis (bars, stem): idea, not drawn.** A smooth round shield about r 30 round the nod axis, fixed to the stem. The head's floor glides past it with a gap of about 1 mm that never closes, so a finger outside is pushed along but not squeezed. Room by boxes: about 3 mm to the second board, 1 to the SSD. Outside r 30 the soft cover does the rest. The wedge at the stem below the shield stays for the cover.

**Weights, where they come from:** shell 183 and base 23 g from the files' volume (solid). Nod motor 243 from sellers' sheets, does not nod. Tray 120 and gas way 80 from area by hand. Cell about 40 from hart. Everything else guessed: frame 76, head board 66, cameras 40, wires 35, module 35, screws and foam 33, speaker 30, fan and holder 30, heatsink 25, wall 20. Nothing weighed.

**No finger closer than 27 mm to the nod axis, anywhere (coordinator, 22 December). Proposal, by hand, nothing drawn, 55 mm neck, 30 down and 16 back:**

- **The nod axis is a line across the head,** and the underside is only 17 mm below it. So a strip about 42 wide front to back (21 each way) is too close across the head's whole width, outside the cover too.
- **1. Barrel, part of the head:** the floor bulges down to a round r 27 to 28.5 about the nod axis there, about 11 mm below today's underside, over the whole width. It turns about its own middle, so it comes no nearer to anything. Nobody gets closer than 27. About 43 mm to the chest's skin.
- **2. Shield, part of the stem:** r 29 to 30.5, about 30 wide, over the slot the stem needs in the barrel. To keep the slot shut and its own ends always inside the head it reaches about 72 degrees to the front and 86 to the back from the stem.
- **Room:** 2.5 mm to the second board, 1.5 to the head board. **The SSD is in the way by about 3.5 mm** (it starts 27 from the axis, z 46), it has to go up about 12 mm or aside. **The "1 mm to the SSD" noted earlier was wrong.**
- **3. Soft cover** round both, for everything outside 27.
- Open: strength of the shield against a push, gaps under about 1 mm so nothing thin gets in, dirt, noise, look of the bulge at the sides, the ring and the bars behind it.
- **From hart, for the barrel and shield:** a gap that stays the same can still pull in a child's finger, cloth or hair. Round the edges, try it with a child-sized tip. The rear gap to the chest has to fit a whole hand at the hard stop, a motor limit does not replace it (a cold motor still presses with about 62 N there for over a second).
- **Gaps at barrel and shield (audit):** under 1 mm at every nod, also when pushed, with play and wear, at the slot's edges, the shield's sides and where the floor passes over it. **1 mm is our own target, not a proven figure.** Second-hand toy rule only: under 5 mm counts as closed to children's fingers, nothing on nails, skin or hair. The 27 mm hold at the barrel's two ends too. About 2 mm for a softer surface on crown and edges wanted.
- **Cover, 8 mm of give now (hart, sitting leans up to 23 forward and 20 back):** left in front 10.8, at the back 44.4 - 2.8 - 8 - 16 = 17.6. With the shield (r 30.5) above the cap 36.7 - 2.8 - 24 = 9.9, so that is the tightest, 1.9 to spare. The 8 for folds are a guess.
- Nod speed for now 60 degrees a second, cut-off at 70.

**Parked until something is measured (coordinator, 22 December): no more millimetres on cover and forces.** Nobody within reach of the head in any pose until the cover has passed. First test, hart's `HEAD_LFP.md` 6b: folded sample, two round tips, kitchen scale. Material to try first: silicone sheet about 0.5 mm, about Shore A 30, six folds 6 deep, as a ring (skul's judgement, not compared). Second: thin coated stretch fabric. Nothing ordered.

**Cam, 22 December: "i don't want the flexi-neck".** The ribbed soft cover is out, and with it every figure that rests on it (give, catching a falling head, folds, collar, the sample). 47 or 55 is still open. Three smooth necks shown to Cam, looks only: A slim post, B flared neck, C smooth stretch sleeve.

- **What the hard ones (A, B) cost:** the wedge between floor and stem closes to about 1 mm at 30 down, so no powered nod with people in reach. C could protect it, only after a test.
- **Ball joint over the whole neck (hart):** the axes cross, but a ball that leaves no wedge needs about r 45, and the boards start 32 from the axis. No.
- **Barrel and shield (gryp, by hand):** a 1.5 mm stainless shield bends about 1.3 mm at 100 N, more than the gap, so 2 mm or bent edges. The nod motor's plug reaches r 33 on the right, 11 to 17 from the middle: slot wider there, or a flatter plug (bench list). With B the barrel sits on the neck, so no slot and no shield are needed. Not checked how the head is then held.
- **nogn:** SSD 4.5 mm up at most, with trouble, 12 no. The nod motor's circuit needs its own board, about 45 x 25, parts on both sides, near the motor. 48 V wires at y 43 to 56 instead of 36 to 50, not run.
- **Fleet rules of 22 December apply:** first robot adults only, nothing designed for children, no refining on paper where a measurement is next.
- **audit, first robot:** a whole hand need not fit at the stops, because nobody is within reach of the head on the robot in any pose. 47 may nod as far as 55, leave room for shorter stops. With a hard neck the head does not nod on the desk either while someone is next to it.
- **Holding block for head swap and battery pull (audit, hart):** goes in from outside without reaching into a gap, holds 0.54 Nm with margin, stays in until the head is off, bright ribbon, maybe also with the body leaning 12 to 20 forward. Plan a place in the new neck, not drawn before Cam's choice.

**Cam on the smooth necks, 22 December: "B is closest to what i'm looking for, but the desk plate is too thick (think - what would apple ship?) lets keep iterating", then "why can't we put pan inside the neck?"** B is the direction, not final, the 56 mm base is out. Three thin bases shown to Cam, looks only, all by hand, nothing measured:

| | 1 Rising plate | 2 Flat disc | 3 Slim neck |
|---|---|---|---|
| Turn motor | in the neck | in the neck | in the robot's chest, none on the desk |
| Desk to head underside | 77 | 77 | 72 |
| Base | 190 across, edge 8, about 23 at the seam | 184 across, 20 | 180 across, edge 8, about 25 at the seam |
| Neck front to back | 53 | 53 | 28 |
| Steel base / all | 2.7 / 4.2 kg | 3.3 / 4.8 kg | 2.3 / 3.8 kg |
| Tips, pushed at the crown (goal 20 N) | 18 N | 19 N | 15 N |
| gryp | fits if 72 across up to 34 high | today's lock does not fit the disc, new one unclear | works, four open points in the chest |
| nogn's desk board | needs 16.5 of base at tall parts, 9.5 elsewhere: tight, not confirmed for this curve | fits | tight, not confirmed for this curve |

- **Heights 40, 60, 63, 80 mm from the middle:** shape 1 32.3, 17.1, 15.8, 9.9. Shape 3 25.7, 15.2, 14.2, 9.2.
- **Nod against the drawn neck:** sideways gap at 27 down 0.6 mm (1, 2) and 1.6 (3), touches at 30. At 13 back 12.5. So no powered nod with people in reach, in all three.
- **Turn motor in the head: no.** There is room for one motor of 46 x 44 there and the nod motor has it.
- Heat of nogn's brake resistor (up to 10 W for long) in a thin steel base: not checked.
- **audit wants, once a shape is picked:** where gaps close and how small, each spot's distance from the nod axis (27 at least, about 80 for a powered nod near people), where a holding block goes in from outside.

**Cam, 22 December: "2, with a more elegant neck".** So the flat disc (20 thick, 184 across, edge tucked in) with the turn motor in the neck. Three necks on it shown to Cam, looks only, by hand:

| | 2a Soft foot | 2b Clean column | 2c Waist |
|---|---|---|---|
| Desk to head underside | 77 | 77 | 89 |
| Neck front to back | 53, foot 77, still 70 at 6 over the disc | 53 | 53, about 28 under the head |
| Motor's plug (gryp) | normal one | flat one only, to be measured | flat one only, to be measured |
| Tips, pushed at the crown (goal 20 N) | 19 N | 19 N | 18 N |

- **Lock (gryp):** must get flatter for all three, looks possible, not drawn. Lugs and claws under the motor, about 3 to 13 over the desk, neck's bearing round the motor's lower end at 14 to 20. In 2b and 2c that shows as a flush round inset about 70 across in the disc. The latch's tab needs a spot in the disc's top or edge. The same lock has to fit rose's chest.
- **Round joint under the head:** half width 37.5 instead of 41.5, so it ends inside the head's side wall. The 27 mm rule at its ends has to be checked again.
- Sideways gap at 27 down 0.6 mm, so still no powered nod with people in reach.

**Three necks on the robot, front and side, shown to Cam (22 December), who is concerned about the robot look.** skul's view: from the side the pinch under the head is the weak spot. Proposed, waiting for Cam: 2a with the neck 10 to 15 lower in the chest (rose has to check the room) and about 20 down instead of 27.

**Does the flat disc tip? (audit, `tip.mjs`, by hand, nothing weighed.)** Solid steel, 20 thick, less the lock's opening and the board's pocket. Standing edge 10 inside the rim, as a closed ring. Balance point of the nodding part 17.7 behind the neck's middle at 13 back, 12.8 in front at 27 down, turned to the worst side. Crown 205 over the desk.

| Disc | Disc weighs | Worst push at the crown, light / expected / heavy head | Cable pulled straight up at the rim |
|---|---:|---:|---:|
| 184 across | 3.1 kg | 15.1 / 15.8 / 16.9 N | 18 N |
| 200 across | 3.8 kg | 19.8 / 20.6 / 21.8 N | 21 N |
| 204 across | 4.0 kg | 21.1 / 22.0 / 23.1 N | 22 N |

- **The 19 N in Cam's picture was too kind:** level head, 1.5 kg for head and neck, no pocket for the board. The goal of 20 N is skul's own, no standard behind it.
- The light head is the worst case. The disc is solid steel already, so a plate inside gains nothing: only a wider or thicker disc helps.
- Four single feet instead of a ring would make it tip earlier. Cable pulled sideways at the disc: it slides at about 20 N (friction 0.5 guessed) and does not tip. Moving head, nudges and a 2c neck are not in it.
- **audit's requirement (22 December, own judgement, no standard):** at least 20 N measured on the real one, so at least 22 N on paper, worst pose and direction, at the final neck height. **184 is out.** About 207 across at crown 205. With the 12 taller neck 210 gives 21.9 N, so 212 there. **Drawn with 210 from now on.** Smaller only if thicker or the head lower.
- The closed ring 10 inside the rim is required, of rubber or similar so it does not slide off the desk. Test: scale at the crown in eight directions, slowly, under 20 N no part of the ring lifts, then a short shove by hand, it settles back. Calculate again once neck, lock and pocket are drawn.

**Cam, 22 December: "2a is best so far but the top of the neck looks funny. heres another idea - the neck design should match the lymb base design".** Drawn with the curve of lymb mini's base (body scaled to 53 across, a bit taller, foot 75 instead of 71 for the motor's plug), on the 210 disc, shown to Cam with the robot's front and side. Looks only, by hand.

- **Outline, height over the desk : radius:** 20 : 37.5, 23 : 36.9, 26 : 34.6, 28.5 : 31.6, 36.5 : 27.5, 47 to 60 : 26.5, 65 : 25, 68 : 20.4, 70 : 15. Round, the same from every side.
- **Round joint:** r 28.5 about the nod axis (height 94), only 48 wide instead of 75, sits in the shoulder behind a thin gap. Beside it the head's floor is bare, 17 from the nod axis: **27 mm rule not met there by the letter, audit is asked.**
- **Nod:** 20 down (sideways gap 1.3), touches at 22. At 13 back 8.5.
- gryp is asked whether motor, plug and bearing fit and whether 48 wide can still hold the head.

**Answers on the lymb-shaped neck, 22 December, all by hand. Cam has not picked it yet.**

- **gryp:** buildable on paper with a **22 mm disc** (3 floor, 9.5 lock, 6 bearing, 1.5 cover, rest tolerance). Height and nod axis then 79 and 96 on the desk. Foot at least 69 across up to about 27 over the desk. At most 70 across below the surface. Not settled: latch, bolt's coil, wires past the bearing, strength.
- **On the robot 0 mm sunk** (gryp, rose): lock and catch ring use 39.5 of 40 mm. About 57 of neck show. A whole hand just fits (40.3) with the rear stop at 20.
- **Chest skin's hole 84,** or the foot touches it in a hard fall. The foot is 75, so 4.5 of gap would show all round. skul's proposal: a soft flat ring held in the chest's skin, open to about 76, that the foot pushes aside. Not checked.
- **Tipping with 22 thick (`tip22.mjs`), light head, crown 207:** 202 across 22.1 N, 204 22.9, 210 25.1. So **204 is enough** for audit's 22.
- **Joint 48 wide holds the head on paper** (gryp), closed all round. Right side needs about 15 mm for bearing, wire loop and friction ring: 2 mm more in the head to be checked.
- **audit:** no bulge to the sides needed. A spot is free if nothing that stands still is within 25 mm of the moving surface in any direction, or if the gap is always 4 mm or less and does not change. **The shoulder closing to about 1 mm at 20 down is a squeeze spot.** Suggestion: shoulder round about the nod axis, floor hollowed to match, joint as wide as the neck. To be drawn once Cam has picked, with the smallest gaps from stop to stop for audit.

**Cam on the lymb-shaped neck, 22 December: "close. how could we make it more elegant?"** Shown next to it, looks only, by hand, disc 22 thick and 204 across:

- **1, one long curve:** no straight part, disc edge rounded all round. Height over the desk : radius: 22 : 38.6, 27.5 : 35, 33 : 31.9, 40 : 29.4, 48 : 27.7, 56 : 26.7, 61 : 26.1, 66.3 : 23.8, 69.8 : 19.2, 72.4 : 12.8. gryp has not seen this outline yet.
- **2, the same with a black joint** under the head. skul's pick.
- Nod 20 down: sideways gap 2.4 (lymb curve 1.3), touches at 22. Tips at 23.1 N, light head, worst lean.
- **gryp on the long curve: fine, but the foot back to 75 across.** At 77 only 0.15 mm to the skin's 84 hole in a hard fall, at 75 1.2. New lower end: 22 : 37.5, 24.5 : 36.6, 27.5 : 35.1 (not slimmer there, plug), rest as above. At least 26.5 from 50 to 57 for the slide ring. Cam's picture still has 77, too little to see.
- **Soft ring in the chest's skin: works for gryp,** may not press on the foot, with an opening for the latch's tab (12 wide, r 38.5 to 41.5, back right). On the desk the tab comes up in the disc right beside the foot.

**Cam, 22 December: "1 is best, but i don't love any of them - doesn't look like a proportional neck".** So no black joint. Head by its model: 106 wide, 126 deep, 121 tall. Two fuller necks shown to Cam next to 1, same height (57 showing), looks only:

| | 1 | 3 Fuller | 4 Full |
|---|---:|---:|---:|
| Neck sideways / front to back | 53 / 53 | 66 / 58 | 72 / 62 |
| Part of the head's width | 50 % | 62 % | 68 % |
| Joint under the head, wide | 48 | 61 | 67 |
| Sideways gap at 20 down | 2.4 | 1.2 | 1.2 |

- Foot 75 for all. Not checked for 3 and 4: clutch, bearing and wire loop beside the wider joint (gryp).
- skul's view: 3 for the front, but the bare joint and the flat underside still make the neck look long. Next idea for Cam: the head's lower edge comes down over the joint. Changes the head and needs audit's look at the gap inside.

**Cam, 22 December: "1 is still best. maybe just needs more chin to make the face proportionate?"** Neck stays 1. Face reshaped in the picture only (bent mesh, no source changed), eyes, mouth and crown stay:

| Chin, longer below the mouth | Chin edge, lowest point against the old underside | To the neck at 20 down | Lowest point over the chest at 20 down |
|---|---:|---:|---:|
| 0 | bevel starts 14 above | 2.4 | 48.4 |
| about 12 | 2 below | 2.4 | 41.4 |
| about 18 | 8 below | 2.4 | 36.4 |

- skul's pick: 12. The jaw line rises straight from the chin to under the ear.
- By points of the bent mesh, no tolerance. A whole hand needs about 40 to the chest: 18 does not leave that. rose's own check (stops at 35 / 20) was for the old chin.
- Room inside, cameras, camera view downward and audit's look at the gap between chin and neck: not checked.

**Cam on the chin, 22 December:** "18mm, but can we make the lines clean from the side and move the mouth down a bit (and make it a lil smaller?)", "chin too pointy", "straight line?", "how about 18 with a straight line? or does that impede tilt?" Built into the head's formula now (`headchin12.rs`, `headchin18.rs`, picture meshes only), mouth 6 lower and 15 % smaller. Shown to Cam: 12 and 18, both with a straight underside. By points of the mesh, no tolerance:

| Straight underside | Touches the neck at | To the neck at 20 down | Lowest point over the chest at 20 down |
|---|---:|---:|---:|
| 12 longer, level | over 20 | 2.4 | 41.8 |
| 18, whole underside lower towards the front (3 degrees) | **about 11** | -8.3 | 37.0 |
| 18, only the outer edge lower, hollow round the neck inside | over 20 | 2.9 | 37.0 |

- **Hard stops (audit, rose):** first robot 20 down and 19 back with the 12 chin. Later, before people get close, 17 and 16, unless a 40 mm block slides through freely on the real parts. So the stops are separate parts that can be swapped. audit advises against 18: too little nod left later (about 14 by rose). A flat hand fitting does not make the spot safe.
- Open: gap between chin and neck over the whole travel, at least 25 or always at most 4 (audit). Inside the hollow it closes from 23.6 to 2.9, so it is a squeeze spot. Speaker and room behind the new mouth not checked.

**Cam, 22 December: "12, then let's make the next shell a bit more elegant - any ideas?"** Chin: 12 longer, underside straight and level, mouth 6 lower and 15 % smaller (`headchin12.rs`). Decided for the look. Inside room, speaker and the gap between chin and neck still have to be checked. Next: calmer shell.

**Calmer shell, five ideas stacked, shown to Cam 22 December (`headshell.rs`, third argument 0 to 5, looks only):** 1 smooth cheeks, 2 one upright seam and no round cover, 3 back in one curve without the step, 4 softer edges, 5 flatter dishes round the lenses. skul's pick: all five.

- **Against the chin-12 head:** all five together at most about 4.3 smaller, at the jaw's front corners (x 40, y 38, z 37), 95 % of the surface under 2.9. Up to 2.7 bigger at the lower back.
- **To solve:** the ring round the cover is the air inlet and the step at the back hides the warm air's way out. Both need new hidden places, rain included. Boards and speaker against the new inside not checked. Gas slot not in the picture.
- **Cam, same day:** "people will be close to it no matter what - let's stop hedging - it needs to look around esp while on desk." The coordinator made it a requirement: turns and nods by motor on the desk next to people. Not a yes to powering anything. hart's figures: closer than 40 to the nod axis no closing gap (always 25 or more, or always 4 or less), further out at most 40 N peak and 20 steady, about 40 degrees a second (rose#221, `HEAD_LFP.md` 6b).
- **Idea for that, by hand, not drawn:** neck's top widens into a round shoulder of about r 40 about the nod axis, the floor's opening slides along it with about 2 of gap. Then only the gap from about 42 out closes. Needs r 42 free inside below the axis, today the SSD starts at 27 and boards at 32.

**What the desk head has to meet to move next to adults (audit, 22 December, `DECISIONS.md` #261), no power allowed by it:** every gap always 25 or more, or always 4 or less, up to both hard stops with play, wear and tolerance. No closing gap closer than 40 to the nod axis. Neck and foot round about the turning axis. Slit at the turning joint 1 at most or covered. Cables leave from the base. Pressing edges at least r 5. At most 40 N peak, limited in hardware and measured, 40 degrees a second. Cameras only as an extra.

- **Outermost point (`reach.mjs`, chin 12):** 107 from the nod axis, 74 from the turning axis with the head level, 89 at 19 back.
- **Round neck top, r 40 about the nod axis, floor opening at r 42 (same file, one section front to back):** the gap is the same at every nod: 2.0 at 42 out, 5.7 at 46, 9.4 at 49 (chin), 17.0 at 57, 24.7 at 65. **Nothing closes.** Between about 44 and 65 it is neither under 4 nor over 25, but constant: audit is asked. Sides, tolerance and room inside (r 42 below the axis) open.

## Shell step 2 with grille ears (2026-12-22, Cam picked the upright oval, sketch, nothing measured)

Cam chose smooth cheeks plus one upright seam, no round side cover, and asked for grille holes as ears. Source: `headears.rs` (`./ear out.bin 0.9 2 <1 round | 2 upright oval | 3 lying oval>`). The front jaw corners are rounded as well.

- Open area by formula, per side: round 37 holes, 176 mm2; either oval 35 holes, 147 mm2. The old side ring was planned at about 700 mm2 per side. So the ears alone are not shown to be enough air. Not calculated yet: fan flow and noise through them, rain, microphones.
- The warm air outlet stays hidden in the back step.

### Neck top: the wedge is still open

The earlier table (constant gap at every nod) follows a point on the head. A finger rests on the neck, so a nearer part of a flat floor moves over it. audit, by hand: 17 mm shrinks to about 9 after 5 to 10 degrees, and to 2 at the edge of the opening. The round shoulder (r 40) stays, but the flat floor beside it does not pass.

Next: make the floor near the shoulder round about the nod axis too, gap at most 4 mm until there is more than 25 mm of space, sides included. Fallback only if that spoils the look: circles of 8, 12, 16 and 20 mm must see at least 65 degrees of opening everywhere, plus audit's other conditions.

### Ears: decided shape, not an air inlet (2026-12-22)

Cam: "upright oval". Centre x -14, z 100, about 19 wide and 37 tall.

**The ears cannot be planned as air inlet while a cell is in the head.** hart's rule: no inlet on a side face with the gas opening. The slot runs round the back to x -10 and the ear covers about x -23 to -5, so they overlap along x. This replaces the idea above that ear holes could take over from the old ring.

- Proposal, open with hart and nogn: the ear holes are closed behind, with at most sealed microphones there.
- Inlet: back to the slots in the underside, facing down. The earlier 15 cm2 (8 under the chin, 7 beside the neck) has to be counted again: the longer chin may add room, the round floor near the neck takes some away.
- Warm air outlet with a cell: decided earlier as x 10 and further forward along the sides, not the back step. So the back step does not solve it either. No hidden place in the new shell yet. Idea, not checked: the upright seam near x 17 as a narrow slot.

### Neck top drawn: shoulder round about the nod axis (2026-12-22, sketch, not shown to Cam yet)

Sources: `necktop.rs` (head with the opening, fifth argument switches it on), `pinch.rs` (finger test). Calculated from the shape's formula, nothing measured.

- Shoulder: 41 round about the nod axis, 31 to each side, exponent 2.5. Opening the same shape, 2 bigger. On the underside the opening is 79 long and 64 wide.
- Stem: 26.5 radius from 54 over the desk upward, flare starts a little lower than before.
- `./pinch 41 31 2.5 2 3 -21 22 1`: gap at the opening 2.00 to 2.14 from 21 back to 22 down. Tolerance not included.
- Fingers of 8, 12, 16 and 20 mm, every 15 degrees round, same angles: smallest opening angle 68, 69, 69, 68 degrees. audit asks for 65. With the old flare, 20 mm fingers failed at 2 of 195 places (64), counted only over 19 back to 20 down.
- **Not solved: nogn's board.** In the head's frame, 42 mm behind the axis must be free from z 33 to about z 61. The board stands about 10 mm too far forward there. To check: board higher, board further back with cooler, fan and wall, smaller shoulder at the back.
- gryp's turning clutch fits under the nod motor by hand, about 1.6 mm left without tolerance. The nod axis must not go lower than 74 over the disc.
- hart: solid wall behind the ear holes that holds in the hot test, gas slot must not blow across the ears. Ending the slot at x -23 needs about 10 mm height instead of 8. nogn needs no microphones there, so none are planned.
- hart: a seam outlet near x 17 is not ruled out for gas. Whether enough air gets through is not calculated.
- audit: nothing that catches a finger within 45 mm of the turning axis. Relies on the whole neck turning with the head, asked gryp. Latch tab beside the foot (38.5 to 41.5) not checked.

### Paused here (2026-12-22, evening). Cam is away

Picture ready, not shown: `for-cam/skul-neck-top.png` (not in the repo). It changes the neck Cam picked, so it stays open until Cam has seen it. Recommendation: take it, the neck runs into the head in one line and the visible ball is gone. `necktop.mjs` is the drawing script, it needs the local mesh files and does not run from here.

Answers in:
- gryp: the whole outer neck turns with the head, only slit at the foot (75 across, round). Latch tab is fixed but level with the surface. Wires planned at the front inside the shoulder. Clutch leaves about 1.6 mm under the nod motor, no tolerance.
- nogn: board 15 mm higher or 10 mm further back are both possible electrically. Higher: board from about z 61.5 to 146.5, plugs and pack leads need room at the top, USB-C cable 100 mm at most, antennas 30 mm from the steel, camera cables no longer than today, balance goes to gryp.
- hart: gap 1 to 3 mm with tolerance is under audit's 4. Repeat the finger test with the opening 1 mm off centre and with the soft cover. Angle sensor needs about 3.5 mm beside the bearing at the nod axle's end. Gas slot at least 6.4 cm2 free. Tell hart first if the board only fits by changing the shoulder or the gap.
- audit asked whether nothing could close nearer than 50 mm instead of 40. By hand: not in this head. An opening of about 51 round the axis is about 96 long on the underside, which is about 107 long, so little of the chin's underside is left, and the board would be about 19 in the way instead of 10.

Next, after Cam is back: show the picture, then board place, finger test off centre, slot size, air in and out, balance point.

### Board, air and gas slot in the new shell (2026-12-23, calculated from the shape, boxes, nothing measured)

Cam on the new neck top: "beautiful, great work!". Coordinator: the board gives way, not the neck.

**Board (`boardfit.rs`).** Free to the shell's inside, 3 mm wall; the shoulder sweeps up to z 62.5 at the back.

| Try | Result |
|---|---|
| Today's place | 11 mm into the neck's space, cooler 6 mm through the shell at the bottom |
| 15 up | clear of the neck, board 4 and cooler 12 mm through the shell at the top |
| 10 back | cooler 16 mm through the back |
| **Shorter and wider, computer lying** | **fits** |

- Proposal: board 76 wide, z 63 to 124.5, front face stays at x -37 (4,670 mm2, today's 56 x 85 is 4,760). Computer module lying, 70 wide, z 64 to 114. SSD z 63 to 93 beside the wall. Smallest gap to the shell 4.8 at the board, 6.1 at the module.
- Cooler 70 x 50, fins that follow the shell: 14 deep in the middle, 10 at y 25, 4 at the edge, about 46 cm3 against 42 drawn before. Its airflow is not calculated.
- Beside the board 4.3 to 5.0 cm2 per side stay free for warm air. hart's board stood there and needs another place.

**Gas slot (`openings.rs`), ended at x -23 so it does not blow across the ears, middle half covered:** at z 127 158 long, 8 high gives 6.3 cm2, **9 high 7.1**, 10 high 7.9. Needed 6.4. Ends turned backwards not counted.

**Air in.** The flat underside has room for only 2.0 cm2 of slots under the chin, 0.8 beside the neck and 3.3 further back (before slot bars). The earlier 15 cm2 are gone, the new opening takes them. New idea: the 2 mm gap round the neck's shoulder is about 230 long, so about 4.6 cm2, faces down and is hidden. All together roughly 6 to 8 cm2. Dust, and whether the gap may stay open, not settled.

**Air out.** The upright seam near x 17 is 66 long per side on the flanks (z 60 to 125). 2.6 cm2 per side need 3.9 mm of width, 2 mm give 1.3.

**Warmest room at 36 W (`newair.rs`, clean / dirty filter / harsh), same fan and old cooler:**

| In, cm2 | Out, cm2 | C |
|---:|---:|---|
| 7 | 2.6 | 12 / 12 / below 0 |
| 7 | 5.2 | 26 / 25 / 10 |
| 7 | 8 | 30 / 29 / 16 |
| 9 | 10.5 | 33 / 31 / 20 |

So a thin seam alone is not enough, and even a 4 mm seam misses the goal of 30 C. Open with hart: more outlet, for example through the ears if they move forward.

gryp: skin hole on the robot 82.4 instead of 84, slit 3.7. Fine for the shape. Latch under a soft cap level with the surface, 15 x 7: liked, slightly dished, same colour, no mark. Cam has not seen it.

### Neck top, audit's extra checks (2026-12-23, `pinch.rs`, calculated, nothing measured)

audit: yes to the shape as the basis for drawing, on paper only. Checked from 19 back to 20 down, fingers 8, 12, 16 and 20 mm, opening 1 mm off forward, backward, sideways, up and down (the last three arguments), one direction at a time.

| Edge of the opening, radius about | Smallest opening angle, centred | Smallest, 1 mm off |
|---:|---:|---:|
| **1.2** | 70 | **70** |
| 2 | 70 | 62 |
| 3 | 68 | 51 |
| 4.3 | 60 | not run |
| 5.5 | 51 | not run |

- So a rounder edge makes it worse, not better: finger and neck then form a funnel. audit asked for at least 5 mm there. Open with audit. The drawn head has a small edge already.
- Gap with 1 mm off: 1.02 to 3.03. At the sides it is 2.14 without any error, so all errors together may be at most about 0.85, or the side has to be drawn 0.15 tighter.
- Lowest point of the head over the disc's top: 42.2 at 20 down (audit read 43 off the picture).
- The dark seam at the back belongs to the head alone, both sides move together, so it does not change with the nod. No warm air leaves there any more, so it can be closed behind.
- Soft cover not checked, none is drawn. Combined errors in two directions not run.

**Shoulder for gryp:** origin on the nod axis, x forward, y left, z up. ((sqrt(x^2 + z^2) / 41)^2.5 + (|y| / 31)^2.5) = 1, outer face. Opening the same with 43 and 33. Stem r 26.5 from 42 below the axis upward, joined to the shoulder with a small blend about 30 below. At the back it is needed up to 12.5 over the axis.

### Second round with audit and hart (2026-12-23, calculated, nothing measured)

**Edge of the opening: audit agrees to about 1.2 mm, smooth, no burr.** Smallest opening angle (`pinch.rs`, sides drawn 0.2 tighter there):

| Opening off by | Edge 1.2 | Edge 1.5 |
|---|---:|---:|
| 1 mm in one direction | 70 (first run) | 68 |
| 0.7 back and 0.7 up | 68 | **63, fails** |
| 1 back and 1 up | **64, fails** | not run |

- So: edge at most about 1.2, not 1.5, and all errors together at most 1 mm in any direction. 1 and 1 also opens the gap to 3.32.
- Sides 0.2 tighter gives 1.85 to 2.06 centred, but only 0.87 when 1 mm off sideways. About 0.1 tighter is the better middle: roughly 0.9 allowed to either side.

**Where the head presses on a finger (`press.rs`), 1 mm off in one direction included (not every direction for the angles). Distance of the touching point from the nod axis / lever of the pressing force / smallest opening angle:**

| Direction | 8 mm | 12 | 16 | 20 |
|---|---|---|---|---|
| front, back | 43 / 40 / 70 | 44 / 40 / 70 | 45 / 41 / 71 | 46 / 42 / 70 |
| 15 degrees aside | 42 / 38 / 72 | 43 / 39 / 71 | 44 / 40 / 71 | 44 / 41 / 72 |
| 30 aside | 36 / 32 / 103 | 37 / 32 / 73 | 37 / 33 / 73 | 38 / 33 / 73 |
| **45 aside** | **27 / 21 / 106** | **27 / 21 / 76** | **27 / 21 / 76** | **27 / 21 / 76** |
| 60 aside | 19 / 10 / 102 | 19 / 10 / 93 | 19 / 9 / 80 | 19 / 9 / 80 |
| side | 16 / 0 | 16 / 0 | 16 / 0 | 16 / 0 |

Diagonally the lever is only about half of the 40 mm used so far, so the same motor torque presses about twice as hard if the finger cannot slide away. It can on paper (76 degrees and more). With audit.

**Tipping with the new neck top (`tipdesk.mjs`, TOP holds the head's highest point per nod, from the drawn head).** Disc 22 thick, standing ring 10 inside the rim, pocket guessed at 80 x 30 x 13, balance point from before the new shell, nod 19 back to 20 down. Crown at most 202 over the desk.

| Disc | Weight | Light head | Expected | Heavy |
|---:|---:|---:|---:|---:|
| 200 | 4.3 kg | 22.6 N | 23.4 | 24.6 |
| **204** | 4.5 kg | **24.1** | 25.0 | 26.1 |
| 212 | 5.0 kg | 27.2 | 28.2 | 29.4 |

204 stays. It leaves about 2 N, roughly 0.45 kg or 60 cm3 of steel, for a bigger pocket. It slides at 27 N only if friction is 0.5; below about 0.45 it slides before it tips.

**Air: first heads carry a block, not a cell, so the gas rules do not bind them (hart).** Openings are drawn so some can be closed later. Rooms at 36 W, clean / dirty / harsh (`newair2.rs`, `newair.rs`), old cooler and fan:

- **First head:** in 7.8 cm2 (gap 4.6, slots at 60 % open under the chin and behind the neck 3.2), warm air out under the back step again. The step is about 124 long and 6 deep, so 7.4 cm2 rather than the 10.5 counted earlier: **about 30 / 29 / 16 C.** With 10.5 it would be 32 / 31 / 19. No thick seam and no moved ears needed.
- **Head with a cell:** in about 4.2 (front and sides only), out through a 4 mm seam 5.2: **21 / 20 / 2 C.** With a 2 mm seam 9 / 8 / none.
- So the seam at the back stays open in the first head. Slot 9 high with room for 10. hart's board has no place yet.

**Room beside the nod joint (`width.rs`, inside of the 3 mm wall at x -5, no air taken off):** half width 36.5 at z 38, 38.4 at 40, 41.2 at 46, 42.6 at 50 (axis), 43.8 at 54, 45.9 at 62. In front it is less: at x 6 about 0.9, at x 12 about 1.5. So gryp's 42 holds at the axis and above it, not below: the lower edge of the shell is rounded. A hole of r 14 in the shoulder's ends stays 3 mm above the underside at every nod, so it cannot be seen or reached.

**audit on the diagonal (2026-12-23): enough to go on drawing, not enough for people near the head.** About 60 N at the 21 mm lever, so only the finger sliding out protects there. Test without a motor: [`FINGER-SLIDE-TEST.md`](FINGER-SLIDE-TEST.md). Confirmed: edge 1.0 to 1.2, all errors 1 mm, 0.9 to the sides. Tipping 204 across fine on paper, again with the real pocket and balance point. Ring's rubber: friction at least 0.5 on a smooth desk. No cover in the 2 mm gap, but a fine mesh further inside, before the fan and before the axle, against hair.

**Disc: 22 thick.** Cam picked the flat disc from a picture with 20 on 22 December, was told the same evening that it became 22 for the lock, and every picture since shows 22, the neck Cam chose included.

**What else sits in the shoulder's swept space (`swept.mjs`, old boxes, partly guesses, nothing measured):**

- **Second board** (x 28 to 37, z 45 to 75): about half of it is in the way, up to z 63. Free would be z 63 to 93, 2 mm under the cameras. Open with nogn.
- **Wall behind the power parts** (z 54 to 104): its lower edge is in the way up to z 65. It has to start at about z 65, so the parts it covers may have to move up. Open with nogn and hart.
- Fan, speaker, tray with block, cameras and the new board shape are clear.
- **gryp's bracket for the balance springs** (25 wide, 30 front to back, up to 40 over the axis) runs into the fan at z 78 to 88. Free over the motor is only z 74 to 78, and the fan draws its air there. Asked for: a flat strip from the side arms instead.

**nogn on the wide board (outline check, no tracks, nothing measured): possible, about as tight as today's.** Connector 73.2 wide, module z 69 to 117.5, SSD (42 with socket) and Wi-Fi card z 76 to 117.5, 26 wide each. `L11` needs a spot 11 deep. No microphone switch. Wall and power parts for a cell do not fit with it, so **this board is not ready for a cell**; the first heads have none. Fit in the shell (`fit5.rs`):

- Module 5 higher: 5.8 to the shell. Cooler 44 cm3, straight fins 13.5 in the middle, 9.8 at y 25, 3.8 at the edge.
- `L11`: front of the board, z 63 to 76, reaching to x -26. Free there: 2 under the fan, about 3 to the motor.
- **Correction:** the second board at z 63 to 93 would have sat in the fan. Works if the fan moves back 6 (x -25.5 to 27.5) and the board 2 forward (x 30 to 39): y -24 to 24, 2.4 to the shell, 2.5 to the fan, 2 to the speaker and the cameras.
- **Correction, air (`newair2.rs`):** the wide board leaves only about 8.6 cm2 for the air to get past it to the cooler, which the earlier figure left out. First head, 36 W, clean / dirty / harsh: about 28 / 27 / 12 instead of 30 / 29 / 16. The way of the air round the board into the fins is not drawn.

**gryp's balance springs, new way (by hand, not drawn):** four small pull springs inside the shoulder, thin steel cables over the motor to a strip 2 thick and 12 wide, 25.2 to 27.2 over the nod axis, held by two arms at 34 to 37 to each side. For that the fan goes 1 higher: z 79 to 89, x -25.5 to 27.5 with its soft mount. The gap above it to the tray shrinks from 6 to 5, not in the air figures.

### Softer chin: more room for fingers diagonally (2026-12-23, Cam: "beautiful, i love it")

audit held the rod test back: a 76 degree wedge holds a rod once friction is over about 0.78, so today's shape would probably fail. Goal 90 at the diagonals, at least 85. Head: `corner.rs` (seventh argument 2), finger sum: `press.rs` (last argument 2, 0 is the shape before). Picture `skul-chin-low-angles.png`, not in the repo.

The underside stays level in the middle, front to back. Away from the middle it rises from the neck's opening outwards, then runs into one even arc across the chin, radius 85.

| Direction | Before | Softer chin, centred | 1 mm off, up, forward or back |
|---|---:|---:|---:|
| front, back | 70 | 70 | 70 |
| 15 aside | 71 | 74 | 73 |
| 30 | 73 | 90 | 79 |
| 45 | 76 | 92 | 93 |
| 60 | 80 | 96 | 96 |

Front and back stay at 70, the lever there is 40, so the force limit protects. 15 aside the lever is about 33 to 36 now, audit has to judge it. 1 mm off to the side not run. Tried and dropped: a chin that stays straight from the front with the hollow behind it (66 at 30).

**gryp's joint fits in 3D on a 0.2 mm grid:** two bars and springs, nothing over the motor. Shoulder's edge on the neck itself: 2 under the nod axis, front and back (the earlier "12.5 over" was as seen from the nodding head). Coil 14 to 27 over the axis. Second board z 64 to 94.

**Desk base, nogn's handover:** `electronics/nogn/PEDESTAL.md` (48 V, older), `DESK_NECK_LIMIT.md` (current), `NOD_SUPPLY.md`, commit `0e509aec`. No schematic, no parts list. Board 80 x 30 x 12, not proven. Nod 16 V. Not read yet.

**Between 15 and 30 degrees, and errors in two directions (`press.rs`, last argument 2). Ten cases: centred, 1 mm up, forward, back, 0.9 to either side, 0.7 with 0.7 forward or back with up or down.** Smallest over all of them:

| Aside from front or back | Opening angle | Shortest lever where it is under 85 |
|---|---:|---:|
| 0 | 68 | 39.8 |
| 10 (front only) | 70 | 38.7 |
| 15 | 73 | 36.8 |
| 20 | 77 | 34.8 |
| 25 | 79 | 35.0 |
| 30 | 79 | 35.6 |
| 37 (front only) | 82 | 33.2 |
| **45 (front only)** | **84** | **31.0** |

The last line is one finger (12 mm) in one case (0.7 back and 0.7 up), under audit's 33. Centred, everything from 30 on is 90 or more.

**Desk nod: about 10 degrees a second, cut-off at 15 (audit).** 20 down take 2 s. The shoulder stays at 41.

**Desk turning: about 20 degrees a second, cut-off at 25 (audit, 23 December).** A quarter turn takes about 4.5 s. The nod stays at 10 and 15.

**Softer chin against the 12 mm chin before (`chincmp.mjs`, for rose):** seen from below, front, back and side on a 0.5 mm grid, no point of the new shape is further out. Skin 608 instead of 613 cm2, its middle 0.1 mm further back and 0.6 higher, so about 0.1 mm for the whole head.

**What the first head weighs, the part that nods (`balance.mjs`, tray, gas way and block included, nothing weighed):** about 907 g, 8.7 mm behind the nod axis and 45.6 above. All parts light or all heavy: 666 to 1,236 g. If only the back or only the front is heavy: 15.4 or 2.7 behind. By chance alone, one sigma: 47 g, 1.2 and 1.0 mm. The safety weight stays 1.5 kg.

**Joint (gryp, by hand):** the bracket holds the head to the shoulder within 0.32 mm in each direction. About 0.5 of the 1 mm is left for both shells, the head's seat and give. gryp's arms get 0.5 mm of room at the screws, the head is set with a gauge and then fixed so it can't slip.

**Main board, cable from `J11` to the USB-C at the back:** it can't go under the board near the middle, the neck's shoulder reaches up to z 62.5 there when the head leans back. Asked nogn for a cut corner: y 30 to 38, z 63 to 68. Then about 70 mm of cable plus slack, by hand.

**Correction, which way the head was off (23 December).** `pinch.rs` and `press.rs` move the neck inside the head, not the head. So "0.7 back and 0.7 up" in the tables above means: **head 0.7 forward and 0.7 low.** "1 mm up" means 1 low, forward and back are swapped too. All directions were run both ways, so the smallest figures stay right.

**Worst offset at the back:** head 0.7 back and 0.7 low, 12 mm finger: 145 degrees 80 with a lever of 34.3, 150 degrees 79 with 35.6. From 52 to 135 degrees every one of the ten cases gives 93 or more.

**audit, 23 December:** the 45 degree case with 31.0 is fine for now, the rod test decides. nogn: 33 mm holds on paper with 39.3 N at 15 degrees a second. Slit of 3.7 at the robot's neck foot is fine for the first robot (at most 5); before people get near it has to be 4 or less with every tolerance, or closed. rose has about 4.15 at worst.

**gryp, 23 December:** springs get picked from a kit after weighing. gryp's nodding parts are about 80 g, 2.5 in front of the axis and 6 above, instead of the 45 g first guessed. With them (`balance.mjs`): **942 g, 8.1 behind, 43.9 above,** 703 to 1,268 g. A head of 1,236 g with one spring broken would leave about 0.15 Nm, more than the motor's drag of about 0.13: keep the head light. Two dowel pins through head and arm after setting. The frame gets a solid block for them between arm and shell, above z 65: about 9 to 11 mm of room there, against 1.3 at the axis.

### Desk base, inside: first layout (`base.mjs`, 23 December, by hand, nothing measured)

The outside stays: flat disc, 22 thick, 204 across, edge rounded.

- **Opens from below.** A steel plate 2 thick closes it flush. Middle for gryp's lock, latch at the back right, bolt and coil beside it as gryp drew them.
- **Board 80 x 30 x 12:** at the back, turned 22 degrees to the left so it clears the latch. Pocket 84 x 32 x 14, 6 of steel above it, 4.9 to the lock.
- **Contact board with a tongue:** gryp's round board has no room for wires under it (0.1). On the desk it gets a tongue 20 wide that runs under the lock's ring to the board. gryp and nogn have to agree.
- **USB-C straight back in the rim,** button beside it, 20 degrees to the right.
- **Standing on a closed rubber ring,** 88 to 92 from the middle. **Three spring pins inside it at 80 from the middle feel the desk, each with a switch.** So the ring carries and the pins only sense. If the base lifts anywhere, one pin is 1 mm off the desk after 0.43 degrees of lean at the latest.
- **Steel 4.43 kg.** Tips at 22.6 N with the light head, 23.6 expected, 24.9 heavy, 25.9 at the 1.5 kg safety weight (audit: 22 on paper). It slides at 26 to 30 N if friction is 0.5. Parts inside not counted.
- **Not done:** heat, clamp resistor's place, screws, the real board, tolerances, cable pull, the head being turned off by hand (tipping sideways while turning the lock).

**nogn's main board does not fit yet (nogn, 23 December).** The check used an old parts list. With today's parts 76 x 61.5 is about 81 % full, 50 to 60 is what works. Module, connector and both cards stay, the rest is open, the battery part leaves first. So nothing gets fixed to that size. Room for more board (`boardfit.rs`' shell, boxes): **second board in front 72 x 29 instead of 48 x 30,** x 30 to 39, y -36 to 36, z 64 to 93. A third one standing at a side would sit in the air's way to the cooler, and with a cell in the warm air's way out, so only as a last resort: x -30 to 8, z 80 to 116, about 7 deep. Not in the tray: that place belongs to the cell later.

**Back of the base, for Cam (`baseback.mjs`, picture `skul-desk-base-back.png`, not in the repo):** USB-C in the middle of the rim, a flush round button 8 across to its right, the latch as a soft cap 15 x 7 in the disc's top, back right beside the neck's foot. All in the disc's colour, no marks. Not decided until Cam says so.

**Tipping again, audit's way (23 December): over the ring's inner edge, because rubber gives way, and less the pins' springs. This replaces the 22.6 N above.**

| Ring, inner edge from the middle | Pins | Light head | Expected |
|---|---|---:|---:|
| 88 | 3 x 1 N | **20.2 N** | 21.1 |
| 91 (91 to 95, still hidden, underside is 0.5 higher there) | 3 x 1 N | 20.9 | 21.9 |
| 91 | 3 x 0.5 N | 21.6 | 22.6 |
| 91, with 0.1 kg more in the middle | 3 x 0.5 N | **22.0** | 23.0 |
| disc 208 across instead of 204, ring 93 | 3 x 1 N | 22.3 | 23.4 |

So **not passed yet** with the light head (audit: 22). Taken: ring 91 to 95, pins 0.5 N. The sum counts 0.25 kg for the whole neck, which is about the turn motor alone, and nothing for the lock and boards in the pockets. gryp's weights decide. If they don't bring 0.1 kg, the disc has to grow to about 208, and Cam sees that first. Slides at 25 N or more at friction 0.5.

**Pins and button (audit):** three in series cut the motors in hardware, a chip reads each one, on lifting all have to open, otherwise off until a person has looked. Only a new press while the base stands counts, a stuck button is not a yes.

### Desk base: Cam's changes (23 December)

Cam: "the latch should be aligned with the usb port, and i don't think we need a power button / also, can we make the base smaller? and the sides should be flat (but with rounded edges)". This replaces the round rim, the button and the latch at 45 degrees above.

- **Sides flat,** edges round: 5 at the top, 3 below. **Latch straight back, in line with the USB-C.** gryp has to turn the lock's notch.
- **No button.** audit wants a person's action before the motors start again. Proposed: pressing the latch, which already has a switch. Open.
- **gryp's weights, by volume:** neck 0.72 kg with both motors, lock parts in the disc 0.085. Before, 0.25 was counted. The motors are 188 g each, the 243 g used in older sums is not to be used.
- **Board moved to the front, contact tongue too.** Less steel in front helps against tipping forward. Tongue's pocket starts at -17 (gryp), 0.6 of insulation under the board, the bottom plate covers the lock, gryp screws it from below. The USB-C's wires round the lock to the board are not drawn.
- **Sizes that pass (audit: 22 N, light head, over the ring's inner edge, pins 3 x 1 N), by hand:**

| Across x high | Steel | Light head | Expected |
|---|---:|---:|---:|
| **190 x 24** | 4.3 kg | 22.5 N | 23.2 |
| 180 x 29 | 4.8 kg | 22.4 N | 23.1 |

Smaller across always means higher. Below about 180 the board no longer fits beside the lock. Picture for Cam: `skul-desk-base-sizes.png` (`basesize.mjs`), not in the repo. Not decided.

**Head, nogn and gryp (23 December):** the 48 V part moves to the front board, 72 x 29, x 30 to 39: 69 % full there, 44 % on the main board. Not to be built on before heat (3 to 5 W there) and the cables are settled. **Way for the cables:** upright between fan (y 26.5) and gryp's arms (inner face y 34), one on each side, about 7 mm of room. **gryp's arms are 57 wide now,** x -33.5 to 23.5, z 65 to 93: parts 5 high on the main board's front would touch them at y 33 to 38.

**Starting again without a button (audit, 23 December):** hold the latch's cap 3 seconds and let go, base standing, head seated. Signal at 3 seconds, then 10 seconds with light or sound, then the slip test. A short press never starts anything. Over 10 seconds, or pressed when power comes on: stuck, no yes. Pressed while running: motors off in hardware. Pressing again, lifting or turning cancels. The release needs a real open and close of the switch since the last stop, so a hung program can't make up a yes. Lifting and setting down is no yes.

**Problem found:** gryp's bolt blocks the latch while the contacts have voltage, and switch A cuts the head's 48 V too. Proposed: a separate switch C under the soft cap, felt after 0.5 to 0.8 mm, only for the motors. audit and gryp are checking, not decided.

**Tipping:** both sizes pass on paper (audit). Calculate again with real weights before anything is ordered or cut. Scale test in eight directions round the disc, worst pose, 20 N at least. Below that the base gets heavier or wider, not a lower limit.

**Switch C (audit, 23 December: yes in principle).** Separate, under the latch's cap, for the yes and the stop. A and B stay with the lock. Closed at rest, opens when pressed, cuts the motors directly in hardware, the computer stays on. Opens before the latch moves, anywhere on the cap, with all tolerances. A new yes after 2 hours at the latest, as with the slip test. The cap must not jam pressed, and if it does the motors stay off. Pressing hard with the bolt in must not damage anything. gryp is checking whether it fits. If not, audit hears it before any point is given up.

**Decided by Cam, 23 December: the desk base is 190 across and 24 high** ("i like 1"), straight sides with rounded edges, latch straight back in line with the USB-C, no button.

**The 2-hour hold is out.** Cam: "no, that catch is unacceptable. the head should stay on." No timer may stop the desk head and wait for a person. audit is looking for a replacement for checking the switch and for the slip test, gryp checks room for two switches under the cap. The yes after a cut-off or a power cut stays for now.

**Replaces the 2-hour hold and the single switch C (audit, 23 December):** two independent switches under the cap, C1 and C2, both moved before the latch moves. Closed at rest, open when pressed, own wires, each alone cuts the motors in hardware. Disagreeing for over half a second: motors off until a new yes. If only one fits, a changeover type with both contacts read, audit hears it first. A yes is only needed after a stop, a fault, a power cut, lifting the base or taking the head off. Once every 24 hours the head tests its clutches by itself at a quiet moment, after a 10-second signal; touching the cap cancels and it tries again later. Failed, or 24 hours without a passed test: movement stops until a person presses. The self-test without a person only counts once the force test on the real head shows at most 40 N with a blocked clutch.

**Self-test, loosened (audit, 23 December), replaces the 24-hour stop above:** 24 hours without a test don't stop the head, it keeps trying at the next quiet moment. Only a failed test stops it. It may run with people around: 10 seconds of signal, slowly to the stop at about 10 degrees a second with little torque, full torque for the slip only once the head's own sensor shows the stop. Standing still before that means something is in the way: let go at once, try later. Hardware limits stay active. Condition: at most 40 N with a blocked clutch in the force test on the real head.

**Two switches under the cap fit (gryp, by hand, no real switch looked up; `base.mjs` has the pocket):** just outside the tab, on the side away from the coil, 1 to 12 from the latch's middle, r 42 to 55, 3.5 to 12 deep. Free in the disc, 6 from the USB-C's wires. Each switch at most about 4 wide. The cap needs a stiff plate under its soft skin, guided straight down, or pressing at the edge misses the switches. 1.2 mm of free travel before the latch instead of 0.5 to 0.8, 3.3 in all, notch 5.5 deep. Tipping 22.4 N with the light head.

**Open, sent to audit:** the plate sticking at rest, then nobody can press stop. Proposed: the soft skin sealed all round so nothing gets to the guide, and lifting the base as a second stop that shares no part with the cap. Pulling the USB-C also stops it. And switch A must not react to the 0.15 mm the latch moves before it meets the bolt.

**Cap on leaf springs instead of a guide (gryp, 23 December, not drawn, waits for audit).** A sealed skin does not work at 15 x 7 with 3.3 of travel. Instead the cap's plate sits on two thin leaf springs, one above the other, about 20 long, so nothing slides and nothing can stick there. Pocket out to 62.5 from the middle, free in the disc now that the USB-C's wires go to the other side. Switch looked at: ZF Ultraminiature DH, 8.4 x 2.7 x 6.55, sheet not read, only IP40. Open: plate level when pressed at its edge, dirt in the gap round the cap, travel after switching.

**Spilled drinks, new open point:** the notch for the latch and the gap round the neck's foot both lead down to the lock with its 48 V contacts, and the disc is closed below by a plate. A drink would stay in there. Needed: drain holes in the bottom plate at the lowest spot, contacts and board above it or covered. With gryp, nogn, audit.

**Cap and switches, audit's conditions (23 December):** nothing slides, at least 0.5 of air round the plate, it may tilt. A press anywhere on the cap opens at least one switch before the latch moves; both are only needed for the yes. Order: C1 or C2, then the latch, then A once the bolt is clear and before the contacts part, measured on real switches. Lifting the base and pulling the USB-C are the second and third stop. **Instructions have to say: "press the cap, or lift it, or pull the plug".** Bolt once with 200 N on the real part.

**Test on the real cap:** dust, a sticky drink dried on, 10,000 presses, then again at about 45 and about 5 degrees C. Pass: at the middle and eight spots round the edge every press opens a switch with 15 N at most, and both close again on their own.

Open with audit: a skin sealed all round does not fit, the gap stays open; and a drink on the 48 V contacts. Tipping at 22.4 N is enough on paper, the scale test decides.

**A drink on the base, first proposal (23 December, by hand, not shown to work).** audit wants: keep it out, let it out outside the rubber ring, contacts, board and switches at least 5 above the highest level inside, two bare pads at the lowest spot that cut the 48 V ahead of the contacts, off until dry and a yes. Test with 250 ml of cola over the neck's foot and 250 over the latch, first without power.
- **A raised rim round the foot and the latch was drawn and dropped:** it looks fussy, with a bump at the latch, and does not hold back a cup poured over the neck. Not shown to Cam.
- **Instead a hidden gutter:** the ledge the lock sits on, r 30.7 to 36.2, 11.5 below the surface. Water from the foot's gap drips there from the neck's lower edge. A small lip on the lock's lower half sends it outward, a seal between that half and the disc keeps it out of the middle, two drains lead out to the sides. gryp has to say whether lip and seal fit.
- **The latch's notch gets its own floor at -22 and its own drain,** with a wall to the lock up to -17.7 (gryp).
- **Drains** 4 wide, 2 high, on top of the bottom plate, ending outside the rubber ring in the round lower edge.
- **5 mm does not fit:** with the lock's floor lowered to -22 the bare contacts are 4.2 above it, the board 2.6.
- Tipping with all that: 22.2 N light head, 23.0 expected. Little left.

**Also from gryp:** latch straight back is done for desk and robot, 41 cases pass. The cap's plate stays level on two leaves, 2 to 4 N to press. One switch at each end of the cap's length (audit), sealed or read so that over about 100 ohms counts as open. The arms end at x -30.5 now, so nogn may have 5 high parts at the sides again. Head's screws from outside, rear M4 21.5 behind and 20 above the axis, rear pin 21.5 behind and 38 above. **Cables between nogn's boards: above z 78,** the arms are flat there.

### Desk base without electronics (Cam, 23 December)

Cam: "i don't think we need a board at all - why doesn't the usb just connect through chuk to the head? keep this simple - it's just a base for the head to attach to on a desk". **Decided.** Everything above about a board, foot pins, switches C1 and C2, drains with pads and a yes at the latch is out for the base. The version with it stays in `base-with-board.mjs`.

- **Base:** steel disc 190 x 24, USB-C at the back, wires straight to the contacts, gryp's lock with its latch, rubber ring. Nothing that switches, measures or converts.
- **Moves to the head (nogn, hart, audit to work out):** talking to the charger, the low motor voltage with its clamp and cut-out, stop and start rules. The supply is a finished certified USB-C charger.
- **Stop:** pull the plug or take the head off.
- **Open:** whether the head can run from the charger's voltage directly, room for it on nogn's boards, which contacts carry the USB-C lines and how the head tells desk from robot, whether the lock on the desk still needs bolt and switches, a drink on the contacts with only the charger's own protection.
- **Tipping gets better:** light head 25.2 N, expected 26.1, no pins that push up. By hand.

**hart on the simple base (23 December, by hand):** best with a charger that can only give 20 V. In the head: converter to 16.2 V +-1 % for the neck motors, about 6 W, and the latching cut-out at 18.2 V. The clamp may go if audit agrees. Forces in nogn's model, nod clutch stuck and program hung: 37.8 N at 18.6 V without the clamp, about 41 N at 21 V with converter and cut-out both failed (hart's extrapolation). Undervoltage cut-off, speed cut-offs, clutches and slip test stay. 0.5 to 1 W more heat in the head, not in the air sum yet. **Depends on nogn: can the head's computer run from 20 V?** Suggested: the converter feeds the motors only on the desk and only has to withstand the robot's voltage. Foot switches are out, audit is asked whether the head's motion sensor is enough.

**audit on the simple base (23 December, provisional until nogn has compared the ways of powering it).** Shape, steel and lock can go on, nothing electrical gets drawn before.
- **In the head before people may be near:** clutches, voltage and power limits per motor, speed cut-off, undervoltage cut-off, balance springs, self-test, proven by the 40 N test (base held tight, a clutch blocked) and the finger test.
- **After a power cut the head starts by itself:** 10-second signal, gentle self-test. If that fails it stays off.
- **Lifted or leaning:** the head's motion sensor stops the motors, it does not count as a protection.
- **A drink:** no power at the contacts without a head, water runs out outside the ring, flame-rated plastic round the contacts, contacts apart from the steel, the head switches off when too much voltage is missing on the way. Test with 250 ml of cola at both places stays.
- **Stop:** pull the plug or take the head off, so the plug is easy to reach and the head comes off with one hand on the latch, also while moving.

**hart:** desk is the default, only real 48 V at the robot's contacts switches to robot, in hardware. Or 16.2 V for the neck motors on the robot too, then one set of limits holds everywhere. nogn compares. The desk's force figures never cover the robot at 48 V.

**Simple base, gryp's lock drawn and clear (23 December, by hand):** no bolt, no coil, switches A and B stay in the head. Wires from the contacts under the latch to the back, 12 wide, 4.4 high left when pressed. Four M3 from below through the plate, 25.4 from the middle at 45, 135, 225 and 315 degrees, spacers 4 across.
- **Taking the head off is no fast stop and needs two hands:** the head first turns against the neck up to 95 degrees, 190 at worst, then the lock turns 45. The springs hold about 7 Nm, the base's rubber only 2 to 5.
- **Pressing the latch is the fast stop:** switch A in the head opens at once. The line that wakes the charger runs through A, with short pads as a backup that part after about 11 degrees, power pads after 26 or more. Open: whether A cuts only the motors or everything, and whether the head may start by itself after that. With audit and nogn.
- **Water:** floor at -22 everywhere, pads 4.2 above it, board 2.6. Two drains, 6 wide and 2 high, from the front of the lock and from the wire channel, on top of the plate, down and out beyond the rubber ring.

**Stop on the desk, final (audit, 23 December): press the latch or pull the plug.** Taking the head off is no stop. Switch A in the head cuts the motors in hardware by itself, no torque within 0.1 s, one hand, at most 15 N, also at the cap's edge. Over about 100 ohms counts as open. After letting go the head starts by itself like after a power cut, at least 20 s before it moves. If it should stay off: pull the plug.

**Instructions have to say:** "press the latch or pull the plug"; to keep it off, pull the plug; once a month press the latch, the head has to go dark, if not, stop using it.

**To measure on real parts:** how long the charger takes until the contacts are dead, against a quick turn by hand. Open with nogn: water on the wake-up line may only ever bring 5 V to the contacts.

**Power on the desk (nogn, 23 December, by hand, `USB_C_INPUT.md` at `3bfd44a3`): a 100 W USB-C charger at 20 V with a 5 A cable.** The head's computer runs from it without a step-up. Lines through the lock: plus, ground, `CC1`, `CC2`; gryp checks the two new contacts. No head, no voltage; up to 0.65 s until it is gone after lifting. The head tells desk from robot by the voltage, 18 to 22 or 36 and more.

**No owner:** Cam has limited nogn to the carrier board. 16.2 V for the motors, cut-out, power limits, speed and undervoltage cut-off, switch A on the motors, nod lock and self-test need a new owner (coordinator) and a board of their own, which has no place yet. Without them the head does not move near people. 76 x 61.5 and 72 x 29 stay reserved, not settled; a 5 V converter with its coil may come back.

**Clamp for the motors' voltage (hart and nogn, 23 December):** without the 17.0 V clamp the nod presses 37.8 N at 40 mm but 41.1 at 33 mm, over 40. By `press.rs` the shortest levers where a finger might get stuck are 34.8 centred, 34.3 at 145 degrees, 33.2 at 37, 31.0 at 45. **So the clamp stays, or the cut-out goes down to about 17.0 V +-2 %.** hart, the new owner and audit decide. Where a finger should slide out the lever goes down to about 21, only the rod test covers that.

**Lines and switch A (nogn, on paper):** plus, ground, `CC1`, `CC2`. A drives two small transistors in the head, one contact is enough there, nerv open. Voltage under 5.5 V after 0.275 s at most and near 0 after 0.65 s, by USB PD 2.0 of 2014, plus the time until the charger notices. Water without a head: only 5 V by the standard, with a certified charger, not certain. The 20 seconds before the first movement need a timer of their own.

**Taking the head off the desk base (gryp, 23 December, from the drawing and by hand):** one hand holds the base at the back with its thumb on the latch, the other turns the head, about 140 degrees in all, so one regrip. The latch is only pressed at the start. Putting the head on needs no press. The springs take about 7 Nm, like a tight jar lid. **Proposed: about 2 Nm in the desk base only,** the head stays the same, skul agrees, audit is asked. Latch guide 10 high with at most 0.15 of play so it does not jam when pressed at its edge, stop under its inner end. 13 pads instead of 11, not checked yet.

**Motor voltage, hart's recommendation (23 December, by hand, audit and the new owner confirm): no clamp, cut-out at 17.0 V +-1 %,** converter 16.2 V +-1 %. At 17.17 V about 39 N at 33 mm and about 39.9 at 31, so nothing is left there and audit's rule for a tighter head position stays. nogn's model still has to be run at 17.17 V. The cut-out is then the only protection against a failed converter, so every start raises its input to 17.2 V and checks that the switch opens. Bench later: push the head by hand in both axes, slowly and quickly, 20 times each; the cut-out must not trip unless the speed cut-off does too.

**Simpler (audit, 23 December), replaces "the head goes dark" above: pressing the latch only cuts the motors,** in hardware through switch A. The computer stays on, nothing has to boot. Still at least 20 seconds between letting go and the first movement, the 10-second signal included. When the head is turned, the short pads at about 11 degrees open `CC1` and `CC2`, the head stops drawing current at once, and the power pads may then part at 20 V, however quick the turn. Water on the lines can bring 5 V, not 20 (nogn, by the standard). **Monthly check in the instructions then reads:** press the latch while the head is moving, it has to stop at once; if not, pull the plug and stop using it (confirmed by audit).

**Order of the pads (nogn, 23 December, on paper, `USB_C_INPUT.md`):** the head's board watches both wake-up lines in hardware and switches its input off 1 to 2 ms after they open. At least 10 ms have to stay between the short pads opening and the first power pad parting, worn and with tolerances. From 11 to 26 degrees a quick turn takes about 17 ms, so about 6 degrees may be lost. gryp checks it with the weaker springs. If one line sticks, the board does not notice.

**Place for the neck motors' board (hart owns it since 23 December; boxes against the shell's inside, by hand):** standing between the cameras, x 13 to 38, z 95 to 135, 40 high, 25 deep, up to about 10 thick, 0.3 to the shell at the front upper corner. 45 high only with that corner cut by about 5. The shock indicator, 12 thick, stands beside it, together about 22 of roughly 24 between the cameras. Stays free with a cell. Not free: beside the tray (its ends reach y 43), beside the arms (frame blocks), the neck. Open: size and heat from hart, interference with the cameras, cables to both motors.

**Lock on the desk, settled on paper (gryp and audit, 23 December):**
- **Springs about 2 Nm in the desk base:** at least 1.5 with all three, 1.0 with one removed, at most 3 by hand. Calculated 2.2 and 1.5.
- **13 pads fit.** `CC1` and `CC2` on their own ring, 19.7 from the middle, 1.2 from the power pads, no pads there on the robot.
- **Short pads open at 6.5 degrees, power pads at 26.** 16 to 19 ms between them at a quick turn, 10 if someone pushes on with 7 Nm. To measure on the real lock. A stuck short pad: nogn is asked whether switch B can stop the current too.
- **5 A not shown yet,** no pin chosen, test with one contact of a pair missing.
- **Lifted by the head (audit): 100 N up and 3 Nm of turning at once.** The disc holds it at gryp's four M3, by hand: 25 N each straight up, about 55 more if the base hangs 90 off to one side, about 10 MPa in the 2 mm plate, which is pressed against the disc by the pull. The plate has to bear all round the opening. What holds the neck on its bearing is not drawn yet (gryp).
- **Wish for later:** before someone takes the head off, the software turns it to the stop on the side where only 45 degrees are left, counterclockwise from above.

**Switch B also stops the current (nogn, 23 December, on paper):** its board stops drawing in hardware within 1 to 2 ms when both wake-up lines open or when B opens, each on its own. So one stuck short pad doesn't keep the current on. B is read through a large resistor, so nerv can still use it on the robot. Open: where B gets its voltage, nerv on the robot, the head on the desk, and the two must not feed each other. nogn settles that with nerv before drawing.

**Neck motors' board, hart's plan (#272, 23 December, waits for audit; places reserved, not fixed; `neckboard.rs`, boxes against the shell):**
- **Correction to the place above: the front upper corner has to be cut by 10, not 5.** 45 x 25 at x 13 to 38, z 95 to 140: with 5 cut it is 1.2 inside the shell, with 9 there is 0.8 of air, with 10 about 1.3. 40 high without a cut leaves 0.4.
- **Missed before: the lid edge of the tray** reaches x 15 at z 126 to 129. The board's rear edge gets a notch 2.5 deep, z 124 to 133. Both cuts take about 6 % of the area.
- **Second small board for the turning sensor, 14 x 10, lying flat, 6 high in all:** above the camera beside the main board, x 17 to 31, y 14 to 24 from the middle, z 126 to 132. About 6 to the shell, 4 to the camera's box, 2 to the tray's lid edge. Rigid holder on the frame. The camera's cable is not in the boxes. Zero and noise to be tested with the fan running.
- **Converter at the lower edge towards the back,** over the fan. The cameras stand on both sides there (z 96 to 122), so the picture test decides.
- **Heat 0.6 W, 1 at most,** not in the air sum yet, goes in with nogn's front board.
- **Up to 20 wires cross the nod joint,** plus the motors' data lines. Asked gryp.

**Switch B's voltage on the desk (23 December, open):** nogn suggested one resistor of about 110 kohm in the base, from plus to the `SEAT2` contact. **Declined: nothing but steel, socket, wires and lock in the base (Cam).** Proposed instead: the head feeds B itself through a large resistor, only at 18 to 22 V on its input, off on the robot where nerv supplies it, nothing flowing between the two, a failed feed counts as "B open". The base leaves `SEAT2` empty. nogn checks it with nerv. If it does not work: `CC` alone, and audit decides, because a stuck short pad would then go unnoticed.

**Switch B on the desk, settled between skul and nogn (23 December, on paper, nerv and audit still read it):** no resistor in the base, `SEAT2` empty there. nogn's USB-C chip feeds B from its own 3.3 V through 10 kohm and a diode, about 1.4 V closed, 0 open. The chip gets no supply above 22 V, so the feed is off on the robot. Chip dead or feed broken reads as open, current off. Diode shorted: nerv reads 1.1 V, under its limit of 1.50, a fault. Open: whether the chip may give that current.

**Wires through the neck (gryp, 23 December, by hand, nothing drawn):** on the desk 12 lines pass the turn motor and 20 the nod; on the robot three network wires come on top and `CC1`, `CC2` go.
- **Nod: probably works.** Two channels in front of the motor, about 6 x 5 each. The wires have to give about 18 over the whole nod, the slack lies under the fan. **The 4.8 mm there are gryp's, nothing else goes in.**
- **Turning: the tight spot.** A ring 8 wide and 3 high with a flat strip rolling in a loop, about seven strips for 12 lines, four of them for 5 A. Bend about 3 mm inside. It fits, its life is not known. A test on a printed ring decides, gryp writes it.
- **Current on the desk, by hand:** computer 47 W at 18.2 V, 2.6 A, motors about 0.3, together about 2.9. At 3 A two strips would go. No reserve; nogn and hart asked for real maximum figures.
- 16.2 V for both motors on the robot is fine with gryp. audit still decides.

**Current through the neck on the desk (nogn, 23 December, calculated at 18.2 V, motors 0.3 A not confirmed by hart):** normal 2.3 A, worst case 2.9; 3.2 if the 20 W mode has failed; up to 3.7 without a time limit with a program fault. Only the program holds it at 3. **For gryp: 3 A continuous, 3.7 without danger.** 20 W mode not confirmed: 15 W or off.

**A short in the neck, open, audit decides:** nogn's board sits behind it, the charger can give 5 A and its limit is not known.
- Thicker wires do not help against a half-short, its heat sits in one spot. So plus and ground are kept apart in the loop, insulation that does not keep burning, and the wear test watches the insulation too. Asked gryp whether it fits in 3 mm.
- Proposed to nogn, not checked: if clearly more voltage is missing than its own current explains, the head opens `CC` and the charger switches off. An extra only, small shorts are not noticed.
- A fuse or limiter in front of the neck would sit in the base, so only after asking Cam.

**Plus and ground apart in the loop: fits (gryp, 23 December, by hand).** The strips stand on edge side by side, so more layers cost width (of 8), not height (3). From the inside of the bend out: plus, empty strip, thin lines and turn motor, empty strip, ground. Only ground faces the steel. Price: plus has the tightest bend, about 3. Five strips for 3 A, seven for 5 A kept beside it until audit decides. The wear test also stops when the insulation from plus to any line or the steel drops. rose is asked how often the head looks around. **For audit: only a limit in the charger or the base protects the loop, a fuse in the head sits behind it.**

**Motors' current (hart, 23 December, by hand, 1.5 W per motor for its electronics is a guess until the RS05 is on the bench):** desk 0.3 A normal, 0.42 at most with both stuck; robot 0.12 to 0.16, at most 0.21. Starting draws no more. **Replaces the 0.3 and 3.7 above:** worst normal case 3.0 to 3.1 A, 20 W mode failed 3.3, program fault 3.8. The wires stay at 3 A continuous and have to take 3.8 without danger. The computer is not cut for it. Both board places and the changed outline are fine with hart, only a layout proves that the parts fit.

### Front board gone (Cam, 23 December: "Delete the front board and back panel")

The back panel was the robot's, not the head's. The front board (72 x 29, x 30 to 39) is out of the head, its 48 V input goes back to nogn's main board. **Everything above about a second or front board is history.** hart's neck motor board between the cameras stays, nothing is added to it without hart and the coordinator.

**Largest main board with the same outside (`boardmax.rs`, 2 of air to the shell's inside, calculated, nothing measured):**

| Outline | Costs |
|---|---|
| 76 x 61.5, z 63 to 124.5 (today) | nothing |
| **the same with a tab on top, y -28 to 28, up to z 129.5: 66.5 high in the middle** | nothing in the air sum. An older narrow board reached as high, gas way 6.4 to 7 cm2 there, hart has to look again |
| 78 wide | about 1 C |
| 80 wide, only up to z 124.5 | about 2 C |
| full width up to z 131 | fits the shell, but takes the gas slot's way at the sides. Only if tray and gas way come out, coordinator |
| lower than z 63 | no, neck when the head leans back |

- **By nogn's figure (5,800 mm2 of parts, 86 %) the tab gives about 80 %, 80 wide as well about 75.** 50 to 60 are needed, so with the tab about 1,400 mm2 of parts have to go or get smaller for 60 %, 1,800 for 55. A bigger outline alone does not do it.
- **Corner cut** (y 30 to 38, z 63 to 68) only stays if `J11` sits on the side towards the neck. On the module's side at the lower edge the cable goes straight back: 23 to 28 deep there up to y 28.
- **Parts' height, neck side:** 11 at z 63 to 76 as before; 5 elsewhere, single parts up to 10 at z 95 to 124 for |y| under 30, not in a row, the air passes there. 5 at |y| over 33 up to z 95 (gryp's arms). 5 on the tab. **Module side, outside the module:** 5, up to 8 for single parts.
- **The space in front (x 30 to 39) gives the main board nothing.** It stays free for air and cables.

**Air, first head, 36 W at the plug plus hart's 0.6 W (`newair2.rs`' sum):** clean / dirty / harsh **27 / 26 / 12 C,** 26 / 25 / 11 with 78 wide, 25 / 24 / 9 with 80. Goal 30. The 48 V input's 3 to 5 W are taken as part of the 36 W, nogn has to confirm. They now sit on the main board, in the air on its way to the cooler. No gain counted for the free space in front.

**Weight that nods (`balance.mjs`, front board out, its parts on the main board, hart's boards in as a guess of 18 g):** 958 g, 8.4 behind, 44.6 above, 713 to 1,292 g. Before 942 g. Safety weight stays 1.5 kg.

### Neck motor board gone (Cam, 23 December: "What is the neck board? Please delete that too")

hart's board between the cameras and its small sensor board are out of the head. **Everything above about them, their places, their heat and their current is history,** and so is everything that board was to do: 16.2 V, cut-outs for voltage and speed, power limits, switch A on the motors, start test. gryp looks for a mechanical way to keep the neck gentle.

- **Nobody within reach of a neck that moves by motor,** desk or robot, until a new way exists, audit has agreed and it has been measured. What the latch does when pressed is open again. The only stop left on paper is pulling the plug. No instruction text may promise the latch until that is settled.
- **The outside stays as Cam picked it.** Gaps or edges at the neck only change after Cam has seen it.
- **Free again:** x 13 to 38 between the cameras (24 wide), z 95 to 140. The shock indicator still fits there.
- **For nogn's main board this space gives nothing:** it is 50 in front of the board with the tray in between.
- **What would give room, idea only (`boardflat.rs`, 2 of air to the shell, no parts checked): tray and gas way out, the board lying flat over the fan.** At z 124, over the cameras, 89 x 68 = 6,050 mm2 against 4,670 today, so about 30 % more; at z 116, behind the cameras, only 64 x 76, 4 % more. By nogn's figure 86 % full becomes about 66. It rules out a cell in this head, and module, cooler, air, camera cables and balance would have to be worked out again. Coordinator and Cam decide, nothing is changed for it.
- **Air:** back to 36 W without hart's 0.6: 28 / 27 / 12 C.
- **Weight that nods:** 940 g expected.

**nogn with the new outline (23 December, by area, not decided):** 76 x 61.5 plus the tab, corner cut kept: 59 % full with every cut, 65 without those audit has to allow. The 48 V input is in the 36 W; the 5 V converter for every module adds 1 to 1.5 W: **about 37 W realistic, 48 at worst.** Warmest room at 37.5 W, same sum: clean 26.6 dirty 25.6 harsh 10.9 C. Goal 30. **Space between the cameras is not for nogn:** it cannot be one board with the main board, a piece of its own there would be the front board again, which Cam deleted.

**The main board's tab: yes from hart (23 December).** Nothing above z 129.5, parts and cables included, 6.4 cm2 of gas way stay free over it, measured on the real part.

**Gentle neck without a board (hart, top of #272's `PLAN.md`; gryp decides; by hand, nothing measured).** The clutch alone limits the force, not the swing: without a speed limit up to about 190 N for a moment, with a stuck clutch and full motor about 180 standing and 350 for a moment. hart suggests a clutch set to 0.30 to 0.36 Nm, the motor's own limits, and a damper between head and neck. **So the rule stays: nobody within reach of a moving neck.**
- **Damper:** about 0.4 Nm at 25 degrees a second, 0.16 at 10. hart's page says 0.9 at 25, probably per rad/s, asked.
- **Room at the axle:** 4 to 5 outside gryp's arms at the axis, none below it. Idea given to gryp: a thin disc in thick silicone on each side, 32 across, about 4 thick, 0.2 gaps, about 500 Pa s. Room, sealing and temperature are open.
- Turning is not calculated.

**gryp's proposal: oil dampers beside the clutches (`NECK_MECHANICAL.md`, #234, 23 December, calculated, not decided).** Replaces my disc idea above. Recommended: two clutches and two oil chambers per axis, 32 N at worst with one part failed and the program hung, but slow: about 5 degrees a second nodding, 7 turning. Speed is Cam's decision through the coordinator, 13 N of standing push is audit's. Gap, edge and travel of the head stay.
- **Room for the nod's chamber on the left (`damperroom.rs`, 1 of air to the shell taken off):** 5 is there from 12 to 20 above the axis, within 45 degrees either side, if gryp's arm steps out 2 to 3 there. Free up to 43.2 to 46.5 from the middle; only 41.5 at the axis, where the nod sensor needs its place. The head does not get wider. Costs up to 0.5 of 7.8 cm2 of air by hand.
- **Desk base:** two more wires for the motors' own contacts at 20 V, still no part. Four thick and two thin ones fit side by side in the 12 wide channel.
- **Open:** the motors' contacts part under load, because the latch is only pressed at the start; computer 2.6 A and motors with a 3 A fuse are more than the charger's 5. The latch as a stop needs a stronger switch, not found yet.
- **Wires:** 10 past the turning, 16 through the nod. The loop's layout stays until the option is decided.

**Oil is out for the nod, extra gear instead (gryp's second version, #234, 23 December, calculated, not decided).** A quarter circle of oil brakes only a quarter as much, so the chamber on the left and `damperroom.rs` are history. New: a gear behind each RS05, two clutches in series, 15 degrees a second nodding and 24 turning at most on the desk, 18 and 16 N with a hung program. Needs 10 to 12 per axis, no gear found yet.
- **Turning, neck 10 to 12 taller:** possible. Desk base 190 x 24 still passes (`base.mjs` with the head 12 higher): 23.9 N light, 24.8 expected, audit wants 22. The head sits higher over the disc, gaps, levers and air stay. It shows, Cam decides.
- **Nod, 6 on each side: does not fit today's head** (`jointwidth.rs`). gryp's arms would end at 43.0, the shell's inside is 42.5 at the axis; beside the opening only 1.6 of shell would be left at z 38. The head would have to be 4 to 5 wider per side at the bottom, the neck's top 74 instead of 62. Free without a change outside: about 2 to 3 in all.
- **Further up in the head:** no, fan and tray are there.
- Asked gryp: springs still needed, last step as a toothed piece at about 35 from the axis, length of each part in the stack.

## Simplified by Cam, 23 December: this replaces everything above where they disagree

"No clutches, just motors. No extra boards. No oil." No springs, no extra gears, no battery in the head, nogn dropped. Computer: Cam's Orin Nano Super developer kit, its bare board, SSD, cooler, two Pi v2 cameras. skul owns neck and chuk, chuk v3 for head and arm.

**Cam's own board, the bare Orin Nano Super kit board (100 x 79) with module, cooler and fan, fits in today's head, outside unchanged** (23 December, `kitboard.rs`, calculated from NVIDIA's own 3D file, nothing measured). This replaces the earlier "no" and "10 bigger on every side" from `kitfit.rs`: that counted the tray, took all sockets as one block and kept too much room at the neck. No bought carrier.
- **Place, approved with all plugs in** (`kitclose.rs`): x y z -19.39 -2.69 96.86, yaw pitch roll 3.081 0.545 -0.107 in radians. Leans over the nod motor, sockets to the robot's left, fan up and back. **1.25 left at wall 2** (second program 1.16, at the rear socket). Wall 2.5 elsewhere. Both shell halves slide straight on along x to the seam at x 17.
- **Seam:** wall 2.5, so 1.6 under the 0.9 groove at least. On about 310 of 360 degrees round the seam the wall can be 3.4, so 2.5 under the groove. The rest is where the board passes.
- **Neck and closing:** the rear half's opening has to run straight forward to the seam, 32 half wide, instead of closing round the neck. Underneath, about 4 wider each side at the seam. **The head's arms may only reach 37 from the middle, not 44,** the shell gets bosses that reach in to them.
- **Posts (`kitposts.rs`):** the board's four 86 x 58 holes, 7 to 12 straight down, then a bar 8 thick to the arms' tops at (-14 or -9, +-34 to 37, 58). Room left over: front 1.6 and 2.3, rear 3.3 and 3.3.
- **Landings: none** (23 December, `../../frame/README.md`). The shell has 2 mm wall at three spots instead, and 0.4 is left to the board at 100 N, calculated.
- **Plug holder:** one printed block, 6 deep, in front of the sockets, grips the round plug and both USB plugs (both low sockets) at their sides and is screwed to the frame. Fits. How firmly it holds is not shown.
- **Room for guesses:** CAN adapter 60 x 25 x 12 over the fan's back side (-31,15,121), 6 above the fan kept free. Sound part 40 x 18 x 9 under the board (17,16,81). Microphones 15 x 12 x 4 behind the ears, left at (-7,37,84), right at (-10,-46,90). At least 1.4 over.
- **Without plugs:** 1.5 with a 3 wall, two separate calculations (1.56 and 1.53), at -18.24 -1.13 99.34, 3.120 0.640 -0.036. A 2280 SSD under the board fits too (1.55). Speaker box 9 x 40 x 20 behind the mouth is a guess.
- **USB, approved:** bare plug Lumberg 2410 07 with our own wires, sticks out 7 to 8. Needs something that holds it in.
- **Power, nothing soldered to the board (Cam):** through its round jack with Tensility 50-00190, 16.0 +/- 0.5 long, 6 across, about 6.5 out, 8 with our wires leaving sideways. Its sheet gives 20 V and no current, so warm-up at 3.5 A has to be measured. Sleeve and holder needed.
- **Desk power, settled by Cam, 23 December: "Simple".** One part in the base, CentyLab PPSTrigger V2.2, feeds motors and computer directly. Set to 18.5 V, 3 A jumper, so 17.6 to 19.4 V. Nothing else goes in: no converter, no diode, no other protection part. By its maker no output if the charger has no PPS. Voltage set, measured, knob sealed. Bare board 14.4 x 28.5 x 1.6 by its maker's 3D file. In the drawing (`base.mjs`): pocket 19 wide, 38 deep, 10 high behind the back edge; steel 4.61 kg, tips at 25.2 N at the lightest (22 needed). A plain 20 V part can reach 21 V, over the computer's 20.
- **Rules for motors and computer on one desk line** (protection is software and test order only):
  1. **Speed limit on the desk 20 degrees a second (0.349 rad/s), both axes.** By hand (`desk_speed.mjs`), both axes stopping at once from 19.4 V: computer on, the line does not rise at all at 20 or 40, and stays under 20 V to 265 at worst. Computer off, 20 stays under 20 V with the winding at 0.5 ohm or more, 40 can reach 20.2 (at 0.3 mF), or 28 while lowering a heavy head without friction. So 20 is the number for both. Faster only after the line has been measured. Line capacitance, winding, friction and head inertia are guesses.
  2. **Limits with it:** torque 0.5 nod and 0.35 turn, current 0.75 and 0.53 A peak (from 0.94 Nm per Arms), motor timeout 0.2 s (value 4000).
  3. **What the motor keeps after power-off** (RobStride RS05 manual, 4.1.8 and the parameter table): a normal write (type 18) is lost. Only the table's 0x20 values can be saved, with type 22: torque 0x2007, speed 0x2018, current 0x2019, timeout 0x200C. These four get saved in the motor. The manual does not show that a write to 0x700B, 0x7017, 0x7018 and 0x7028 followed by a save lands there, so: write, save, power off and on, read back. This is the first test. **Before the first save, note the maker's original values of all four, so they can be restored.**
  4. **The mode is not kept.** After power-on the motor is in operation control mode, and the manual lists the speed limit only for position mode (CSP). So before every enable the mode (0x7005 = 5) and all four limits are read back. One mismatch, no enable.
  5. Targets go out in small steps, at most 2 degrees ahead of where the motor is. Never a far jump.
  6. Motors let go when pushed faster than 90 degrees a second. Motors off before the computer shuts down. Never the motor's own emergency stop.
  7. **First runs:** motors alone on a bench supply, computer powered separately, line recorded with a fast meter during normal stops, pushing by hand and a wrong far target. Only if it stays below 20 V in all of them do motors and computer share the desk line. Also measure that the computer never takes less than 5 W when idle, the sums count on it.
  - **Remaining risk: if the limits fail, the computer, the USB-C board and perhaps the charger can be damaged.**
- **Robot, 12 V (nerv, 23 December):** converter in the chest. About 36 W at the jack, estimated (module 25, the rest guesses): 3.0 A at 12 V, 3.3 with tolerances and wire drop. The kit takes 9 to 20 V and its jack 3.5 A at most (nerv, from NVIDIA SP-11324-001 v1.3). So the 25 W cap stays and nothing more goes on the kit's USB. The converter is bought after the power is measured (test 2 below): 31 W or less lasting, XP Power at 12 V; more, Mean Well DDR-60L-12 at 13.2 V. Contacts and ground: see `../../neck/README.md`.
- **Open:** posts, holders for the plugs, cables, CAN adapter (which one?), microphones. Shell strength: see `../../frame/README.md`. Only 1.1 left under the seam's groove where the wall is 2. Assumed tolerance 0.5 for the shell and 0.3 for the mounts, a guess.
- **Heat, by hand, air through the head guessed at 1.2 l/s, room 35 C:** 25 W module, 30 W in all: air 21 warmer, chip near 80 C (limit 99). NX at 40 W: over the limit. So 25 W is the cap until measured.
- **Correction, 23 December (`kitair.mjs`, by hand): the 1.2 l/s was a guess and was never held against the final shell's openings.** Those are only the ears (2.9 cm2), the gap round the neck (4.6) and the eye holes (2.1 beside the lenses). The opening under the back step was in the older sums but is not in the shell files. 1.2 l/s would need 18 Pa, 34 with the eyes closed, and nothing leads the kit's fan to an opening. Without a push the air in the head gets about 59 warmer than the room at 30 W (49 to 73), 63 with the eyes closed (51 to 79). At 15 W 32 and 33. So 25 W for good does not work in this shell as drawn.
- **Slot under the head, a proposal, not in the shell files (`kitslot.mjs`, by hand, nothing measured).** The shell has no back step, its back is one smooth curve. The place is the flat underside behind the neck: 11 openings 3 wide, 4.6 cm2, facing down. Cool air in there, through a printed duct to the suction side of the kit's own fan, warm air out at the ears and the neck gap. No second fan. No pressure or flow figure was found for the kit's fan, so a low guess (1.0 l/s, 12 Pa) and a high one (2.62 l/s, 35 Pa, another maker's fan for the same kit) give 0.40 and 0.85 l/s. Room 25, middle case (good to bad): 15 W in all, air 46 (41 to 55) and 38 (36 to 45), chip 45 (37 to 60) and 43 (36 to 55). For good with air under 45 and chip under 85: 14 W (18 to 10) and 22 W (27.5 to 15). So plan with 15 W in the whole head until a real one is measured. The computer's own 15 W setting is not that: it covers the module only, with about 5 W beside it (estimate) 20 W are in the head, air then 53 (47 to 65) or 43 (40 to 51). Weakest guess: how much warm air from the neck gap is drawn back in, 10 to 50 percent, the gap is 3 beside the slot. Still to draw: duct, inner lip against rain.
- **Openings and duct are decided (Cam, 23 December): in the underside, none in the back, and as round holes like mouth and ears instead of slots (`airholes.mjs`). Eyes: simple, no disc, the holes stay open. So the head is not rainproof at the eyes.** `ductair.mjs` replaces the numbers above: eye holes open, holes 2.5 cm2 and duct 3.7 as drawn, and with the warm air that gets sucked in at the gap between hood and fan, which was missing before. By hand, nothing measured. Room 25, 20 W in the whole head, which is about the computer's 15 W setting: air at the nod motor 66 (59 to 76) before, 59 (51 to 75) after with the low fan guess, 49 (43 to 61) with the high one. The motor may run up to 50.
- **Desk plug:** the SparkFun DEV-15801 is out, replaced by the PPSTrigger above.
- **Tests before motors or computer are connected:**
  1. Desk part with three chargers: no PPS, PPS that stops at 11 or 16 V, PPS to 21 V. Output has to be off or below 20 V each time, also when plugged in again.
  2. Round plug at 3.5 A for an hour in a closed box, with its sleeve on. Temperature at the plug and the socket. Also the head's real power, for nerv, before a converter is bought: kit on its own 19 V adapter, cameras, sound and USB-CAN connected, full load, module at 25 W. Volts and amps at the jack, the watts over an hour and the highest short value. **Goal: 31 W or less lasting,** because only the 12 V converter fits the chest as drawn. If it is more, measure module, cameras, sound and USB-CAN each on its own, then first look at what can draw less, for example a lower cap on the module.
  3. The first runs in rule 7 above.
  4. The four saved limits after power off and on, and a run that shows the motor really keeps speed and torque.
- **First print, check:** the groove at the seam, 1.6 of wall under it at its thinnest.
- **Spare contacts:** 150 degrees at 21.5 can be extra ground on the neck. 330 at 21.5 stays empty, it would catch on the latch pin's hole. On an arm the same places are the tool motor's two wires, so nerv keeps them off until it knows which tool is on.
- **End stops for turn and nod: no rubber, no urethane.** Hard stops in the parts themselves, still to be drawn. 48 V from the robot is too much for a dev kit.
