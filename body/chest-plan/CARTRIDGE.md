# The battery is its own back door

**On paper only. DO NOT MAKE.** Cam wants no separate lid: the pack slides in from the back like a cartridge, and its outer face is the robot's skin. Nothing is drawn, built or measured.
**Cam picked chest shape E on 2026-12-22.** That sets the direction, not the final depth: the battery may still need up to 20 mm more.

## How it's built up, from outside in
1. **Skin plate,** about 114 x 126 mm, 3 mm. It rests on the back edges of both side rails, so a fall on the back goes into the rails. The rails need a lip for that, since only about 1 to 2 mm overlap now.
2. **5 to 6 mm of free space** to be crushed.
3. **The pack's case,** now planned as 122 x 86 x 83 mm (122 is fixed), 1.25 kg without the skin (hart, estimate). It takes 100 N and a 1 mm dent, no more.
4. **Stop at the front** that touches only the edges of the case. Firm enough that the latched pack has no play, see the plug below.

## Guided, latched, sealed
| | Plan | Open |
|---|---|---|
| Guides | two strips along the full length, left and right, 0.5 mm play, tapered at the front end | they must not cover the side that carries heat to the frame |
| Latch | two steel bolts at the top into the rails, two hooks at the bottom. Planned for **1 kN** pulling outward: about 80 times the pack's weight, and well above the 215 N that gas at 0.15 bar puts on the skin | the real jolt in a fall isn't known. Drop test with a dummy pack |
| Opening it | two movements, so it can't open by accident. **Only when the robot sits,** because pulling the pack while walking drops the robot. On a dead robot with a tool | how the lock knows that the robot sits |
| Seal | soft strip around the skin, against dust and splashes. A second one around the case keeps gas away from boards and blowers | not drawn |
| Grip | a loop that folds out of the skin, about 90 mm wide. **The slot in the sketches is only a placeholder:** behind the skin there are 5 to 6 mm, too shallow for fingers | shape goes to Cam |

### Handle, so that nobody needs the block at the head
**Required (audit, 2026-12-22).** If all of this is met, the battery comes out with the brace alone ([`../SUPPORT.md`](../SUPPORT.md)). **Until it's drawn, measured on the real part and the brace is tested, nobody pulls a battery with the head on.**
1. **At least 200 mm from the handle's upper edge to the nearest gap that can close,** head at its worst position, also fallen back onto its rear stop.
2. **A place for both hands down there:** a handle for two hands, or a marked second grip, also at least 200 mm from the gap.
3. **It comes out straight back or downward,** never up toward the head.
4. **The pull is measured** and goes into the brace's test: twice that force, at least 100 N.
5. **The pack doesn't drop:** its weight is held until both hands have it.

**What that means for the shape (with hart, on paper):**
- **The handle's strip is z 106 to 150, 44 mm high.** The chest's top is at z 350, so 150 is the upper limit. Below 106 is the lower gas opening (z 90 to 106). Neither handle nor hand may be in front of it.
- **Bolts and switch stay near the top.** A rod of 60 mm or more links them to the handle, without play and not through a gas opening. The switch still opens at least 100 ms before the contacts part.
- **The pack is 95 mm wide, so only one hand fits at first.** Idea from hart: a stop in the rail after a few centimetres that also carries the pack. One hand pulls up to there, then the other takes a marked grip on the underside, and both lift it over the stop. **Open:** whether audit accepts that as a place for both hands, and that this grip stays clear of the lower gas opening.
- **Seals only get pressed, they never slide.** Both sit on faces that meet at the very end of the travel. So they don't add rubbing, and pressed foam pushes the pack outward. It can stick after weeks under pressure, so the pull is also measured after a long time closed. The bolts have to hold against that push.
- **Pull: about 40 N, a guess by hart without seals** (contacts 20 to 25, rails about 6, slope about 7, with 2 kg). Aim: at most 50 N in all. The brace is tested with at least 100 N, or twice the measured pull if that's more.
- **It may jam,** pulled low and with the contacts at the left. **Next fact is a measurement:** a printed dummy of pack and rail with real contacts and seal. Pass: 20 pulls out without jamming, at most 50 N, switch at least 100 ms ahead.

Not drawn. The handle's look goes to Cam.

## The plug meets blind and doesn't arc
Order when pulling: 1. the latch switch opens and the pack turns its output off, 2. the short signal contact opens a few ms ahead, in case the switch failed, 3. the power contacts part.
Pushing in runs the other way round, and the pack first charges the robot's capacitors slowly.

- **Pack side: hart's signal line `S3` does the switching off.** How fast isn't measured, and there's no firmware yet.
- **"Off" isn't surely dead:** a transistor in the pack can fail closed, and the robot side keeps charge in its capacitors. So both sides are covered against fingers.
- Room for the plug: 19 mm wide, up to about 90 tall, and 34 / 44 / 39 mm deep in C / D / E, mated and with its wires. **No suitable plug has been found yet** (hart is looking).
- Plug mount floats by about 1 mm, so guides and plug don't fight.
- **Since 2026-12-22, for the deeper chest:** the plug stays **beside the pack, on its left.** Room there: 49 mm front to back, about 20 wide with its holder (17 if the chest is only 5 mm wider), z 92 to 182. For that the blowers move 4 mm forward. 6 mm only after nerv's waist plug has been measured, because it carries 48 V and would be 0.7 mm away.
- **In front of the pack doesn't work:** nerv's lower plugs are there and have no other place.
- **Candidate (hart, from published figures):** a flat rack plug, 14.6 mm thick, 43.6 long. Mated with board and wires about 50 mm, so 1 mm too long as it stands. Pushing in takes 37 N at most. Drawings and a source to buy from are missing.

**The contacts carry nothing (hart's requirement):**
- **No play once latched,** front to back too. The latch pulls the pack against a firm front stop, tapered seats center it. The force isn't calculated.
- **Switch in the latch:** the first of the two movements opens it while the bolts still hold. Closed means latched, so a broken wire switches the pack off. About 15 x 8 x 8 mm reserved near the upper bolts, an assumption; the latch isn't drawn. Open: it must not drop out while walking.
- **Hard requirements for that switch (coordinator, hart, 2026-12-22):** it opens at least 100 ms before the power contacts part, also with a fast pull. It stays open whenever the pack is out, also with the handle folded back. And it never opens for more than 30 ms while walking, or the robot drops.
  - **No solution yet for the 100 ms:** two movements in a row only fix the order, not the time.
  - Direction (coordinator, hart; not drawn, not measured): turn the handle, it comes back, and only then a catch frees the pack. The bolt and the switch stay open when the handle is back. They close only with the pack fully in and locked on purpose. An open bolt shows a red mark.
  - A printed dummy and a 240 fps video measure the time from "switch opens" to "pack is free", done as fast as possible. If it is under 100 ms, the return gets a damper.
  - **Until the 100 ms are proven, nobody pulls the pack under load.**
  - **The handle must not turn by accident (hart):** its first few degrees switch the whole robot off, and a standing robot falls. So it is recessed, under a flap, or has a button to press first. The bolt must not creep open through shaking either; the shaking test checks that.
  - The latch is opened only when the robot sits. Blocking it mechanically while the robot stands would be better; no design for that yet.
  - Pack play: the signal contacts overlap by only about 2.6 to 3.9 mm (hart, from a seller's listing, plug not chosen). If the pack moves further than that, the robot drops. So no play, and the shaking test measures the real movement.
  - Once a rail exists: film how fast a person can pull the pack out. The contacts alone are enough up to about 2 to 2.7 m/s (hart).
  - hart could shorten the board's filter so that about 35 ms would do. Only a fallback: it needs a shaking test with the real latch and the coordinator's yes.
  - Idea for the second: it closes only when a fixed tab on the frame and the closed bolt both press it.

## Hot gas and pressure
**The cells stand upright** (decided with hart, 2026-12-22), so they burst up or down, not toward the front. That keeps the chest at about the depth of the sketch. hart still has to try whether the pack's board fits.

- **Way out:** the space above and the space below the cells both lead straight back, each to its own field in the skin, about 82 mm wide. The gas then has to be turned down, away from a person standing behind.
- **Free area per end:** 11.5 cm2 with a case 118 mm high (14 mm of space), 13 with 122 mm (16 mm), 14 with 124 mm (17 mm). hart's planning figure for one cell is 14, and 27 for the worst case, which no height here reaches. The gas test decides.
- **Cells:** twelve, in four staggered rows of three, 23.6 mm apart in a row and 18.6 from row to row (hart). That takes 80 mm inside and 83 outside, **3 mm more than before.** The cells almost touch. **If the gas test asks for barriers between them, the pack gets bigger again.**
- **Both leads from the cells to the board cross the lower gas space.** Each needs a steel tube with an insulating lining, or a ceramic one, tight at the plate. The gas test has to show that they don't short.
- **Kept out of it:** nerv in front, the blowers on the left and the brake board above. The case is closed on those sides. The wall toward the pack's own board has to be metal or mineral, and no cable runs through the gas space.
- **A gas test has to prove** that one full cell, once at the top and once at the bottom, opens the field, stays under the pressure below, doesn't set off its neighbour and sends no flame toward nerv, the blowers or a person.

**Pressure: 0.15 bar, with a margin of at least 2.** By hand, flat plates resting on their four edges, at the doubled load of 0.3 bar:

| Part | 3 mm printed PA12 | 1.5 mm 6061 | 2 mm 6061 |
|---|---|---|---|
| Skin, 114 x 126 | margin 3.6 more, bends 4.9 mm | 4.8, 1.0 mm | 8.6, 0.4 mm |
| Case front or back, 86 x 118 | 4.0, 2.8 mm | 5.4, 0.5 mm | 9.6, 0.2 mm |
| Case side, 118 x 80 | 4.7, 2.1 mm | 6.2, 0.4 mm | 11, 0.2 mm |

- **The walls don't break, but printed ones bend too far:** a seal opens, and there are only 1 to 2 mm around the case. Plastic also gets soft in hot gas. **So every wall that sees gas should be metal, 1.5 to 2 mm.** A 2 mm sheet behind the skin weighs about 80 g.
- **Around the pack's board the walls are 1.5 mm** (agreed with hart), so 83 x 80 mm are free inside for the 80 x 74 board. It lies flat at the bottom, parts down, button toward the back, 1.5 mm from the front wall. The leads come off on the right, seen from the front, with a clamp within 15 mm of the solder joint.
- **Not included:** the holes for the two fields, which weaken the skin, and heat.
- **Latch:** the gas pushes the skin out with 215 N, 430 N doubled. The planned 1 kN covers that.
- **Seal:** has to stay closed while the skin moves by about 0.4 mm. The two fields must open well before 0.15 bar.

Guides, latch and seal aren't worked out further until the board fits.
