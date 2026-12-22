# Mini chest, option A (33 mm deeper): space plan

**Out of date in its outer shape: Cam rejected option A (and B) on 2026-12-22.** **Cam picked shape E.** In it the pack is its own hatch, see [`CARTRIDGE.md`](CARTRIDGE.md). **Not everything fits in E: [`FIT.md`](FIT.md).**
Part sizes, strength, air and heat below still hold. Positions along x, the rear hatch and the chest wall don't.

Boxes on paper. **Do not make anything from this.** Positions are good to about 2 mm, and several part heights are still guesses.
`node plan.ts` prints the list in `gaps.txt`; `node plan.ts pictures` also redraws `top.svg` and `side.svg`.
`wall.json` is the inner face of today's chest wall, every 4 mm.

![from above](top.svg)
![from the side](side.svg)

## Has a place

| Part | Place |
|---|---|
| nerv 88.5 x 80 | in front of the pack, front right corner filled by about 6 mm |
| panel and blower board, 38 x 38 x 12 | upright, left of nerv, above its battery plug; plugs on the top edge. Separate from the brake board |
| charge switch board, 55 x 16 x 8 | upright, left of the charge socket, below nerv's battery plug |
| battery lead from the rear plug to nerv | forward over the blowers, then down in front of the left rail |
| USB-C | small socket on a cable, inside the rear hatch, above the pack |

## Does not fit yet

1. **The pack touches the chest's lower back corners**: 1 mm too deep there, about 4 mm short of a 3 mm gap, below about z 150.
   The back corners have to get about 4 mm fuller. The middle of the back has room.
2. **The pack only comes out at the back if the side rails have no rear lips.** See "Rail" below.

**Solved on paper:** nerv's back plugs no longer overlap the blowers. By distributor listings they are 7 mm high (`J20`) and 4.3 mm
(`J4`, `J18`), so only 1 mm is left between `J20` and the lower blower. That needs a real, mated plug to be measured. The battery lead
over the blowers is clear of them too: `J4` and `J18` end at z 172.5, the lead starts at z 198.

## Short gaps

Positions are good to 2 mm, so **every gap under 2 mm may be zero**. `gaps.txt` sorts them into three groups. The ones that need something:

| Gap | mm | Needs |
|---|---:|---|
| **Has to slide:** pack plugs to blowers, rail and pack | 1.0 to 1.5 | the slot is only 2.8 mm wider than the plugs, so 2 mm on each side isn't possible. A smooth guide sheet in front of the blowers and the rail |
| Has to slide: pack lead to brake board | 0.5 | lead exit as far left as hart can put it |
| Has to slide: pack to charge socket | 2.0 | was 0.5; the socket moved 1.5 mm forward. It now has 0.8 mm to the wall it goes through |
| Must not touch: brake board to right rail | 2.3 | was 0.3; nerv now plans 80 x 68 instead of 70. Plus an insulating sheet |
| Must not touch: nerv to right rail, charge socket and brake board plugs | 1.0 to 2.0 | insulating sheet, and a check on the real parts |
| Must not touch: `J20` to the lower blower | 1.0 | plug to be measured; otherwise another plug |

hart takes 118 x 86 x 80 as the pack's largest size over its whole life, swelling included. That doesn't cover a cell that vents.

## Rail

`rail.ts`, by hand. Nothing is drawn or measured. The coordinator has accepted the proposal for the first mini, which walks under the overhead support.

**No fall load has been agreed.** Before the mini walks without the support there has to be a number, from a drop test or a measured impact.

**Count on 0.9 kN sideways, not more, until the joints are drawn.** That's both proposed rails together with nothing holding their tops and
joints at the waist deck that give. The table only compares the rails with each other: it assumes that something holds their tops.

| Both rails | Sideways, top held | Fore-aft, 60 mm outside the rail | Weight |
|---|---:|---:|---:|
| today, bent sheet, lips front and back | 1.7 kN | 0.6 kN | 335 g |
| the same without the rear lip | 0.8 kN | 0.5 kN | 303 g |
| **proposal: milled from 6061-T6, no rear lip, front lip 4 mm thick and turned outward** | **1.4 kN** | **0.7 kN** | **306 g** |

- The proposal is about 15 % weaker sideways than today, about 10 % stronger in twist, and slightly lighter. The weight leaves out nerv's tabs.
- It stays inside the chest if its rear edge steps forward to x -32 below z 165, where the load is smaller.
- **No rail here survives a free fall.** That's about 4.4 kN if the robot stops within 10 mm. It's an average, so the peak is higher.
- **Rule: after a fall the robot stays off until a person has checked it.** nerv is to notice the fall and hold it off; asked, not agreed yet.
- A rear lip turned outward would bring today's strength back, but its corner stands up to 11 mm outside the back of the chest.
- A frame around the rear opening needs the same place as that lip: the opening is as wide as the space between the rails.
- A hatch that carries load works on paper, but then nobody may move the robot with the hatch open. Not needed for the proposal.
- **Open:** the shoulder motor's connector points to the front and low, where the front lip is. Only 0.7 mm between motor and lip.

### From the shoulder to the waist: a front plate as the tie

The neck plate alone only makes both rails lean over together. **Proposal: one flat plate, 2 mm aluminium, in front of the pack** (box 41), screwed to
the right rail, the waist deck and the neck plate's front edge. A flat plate can't lean over in its own plane, so it holds the top.

1. Shoulder motor into its rail.
2. Rail to the neck plate above and the waist deck below. The neck plate passes the left side's share across to the right.
3. Neck plate through the front plate down to the waist deck.
4. Waist deck to the waist motor and its bearing.

By hand, at 1.8 kN sideways: about 10 MPa in the plate, 19 beside its opening at the top, and it buckles only at about 240. It weighs about 75 g, plus about 12 g for the flange below.
With the top held at the neck plate, the rail itself would take about 2.5 kN. **That isn't the figure for the chest,** because of what isn't calculated:

- the plate sits at the front, so the chest also twists: about 0.7 kN forward in one rail and backward in the other
- the joints and the waist: next section. **The waist is the weak place, not the rails**

#### Joints and waist

`waist.ts`, by hand, steady loads; the bracket in a block model. **1.8 kN sideways isn't a fall load. It's the figure all these places are compared at.** At the shoulder it makes 220 N·m at
the waist deck and about 260 at the waist motor.

| Place | At 1.8 kN sideways | Verdict |
|---|---|---|
| Rail to deck and to neck plate, 4x M4 each | 450 N per screw | fine |
| Front plate's lower corners, 4x M4 each | 640 N per screw, about 3,100 until the hole gives way | fine |
| **Waist deck, 3.2 mm sheet as drawn** | about 850 MPa even with a bearing below it, 1,500 without | **fails, already at 0.9 kN.** Needs about 7 mm, milled |
| Waist motor's six M4 | 3.9 kN on the worst screw, a 12.9 screw holds 8.5 | the screws hold |
| **Waist motor's own bearing** | gets all 260 N·m, and 130 at 0.9 kN | **unknown: the maker gives no rating** |
| Waist bracket, sideways | margin 1.1 | just holds |
| **Waist bracket, push from front or back** | margin 0.4, so it bends from about 0.7 kN | **weakest place found.** With gussets and thicker walls (+56 g) about 0.8 kN |

**Proposal: the waist gets its own bearing** on top of the bracket, and the motor only turns. A crossed roller bearing, because one of them takes tilt, push and weight together.

| Bearing | Safety at 0.9 / 1.8 kN | Weight | Room |
|---|---:|---:|---|
| **60 x 76 x 8** (THK RA6008C) | 1.9 / 0.9 | 90 g | just fits inside today's waist cover: 38 mm radius plus a 3 mm seat, the cover is 43 outside at the front |
| 70 x 86 x 8 (THK RA7008C) | 2.3 / 1.2 | 100 g | the cover would have to grow by about 5 mm at the front and back. That's a visible change, so it would go to Cam |

- **My pick is the smaller one.** Safety below 1 means dents in the bearing, not that it breaks, and after a fall a person checks the robot anyway.
- **Ratings are the maker's** ([THK catalog 510E](https://cdn.shopify.com/s/files/1/1148/4670/files/Cross_Roller_Ring_-_Catalog.pdf)): 8.68 and 9.80 kN static, pitch diameter 67 and 77 mm. By the usual sum, rating x half the pitch
  diameter, that is 291 and 377 N·m, against 220 at the deck and about 247 at the bearing. **THK asks for a safety of at least 1 to 2 in normal use and 2 to 3 with impacts.** Neither bearing reaches that at 1.8 kN; at 0.9 kN the larger one does.
- The bearing's seat is milled into the bracket. The motor's nine flat screws go in first, then the bearing over them.
- **Motor and bearing mustn't fight each other:** between them goes a part that turns stiffly but gives in tilt and height, such as a thin disc. Not drawn.
- The 19 mm between bracket and deck are enough for bearing, clamp ring and disc on paper. Clamp ring and its screws have no place yet.
- It also closes part of the 18 mm gap at the waist where fingers could get in.
- **Lighter decks, above the bearing, at 1.8 kN** (`waist.ts`; weights as if the deck were like that all over, 84 g today):

  | Deck | Margin | Weight |
  |---|---:|---:|
  | 7 mm solid, 6061-T6 | 1.6 | 183 g |
  | **3 mm with ribs 5 x 9 mm below, 6061-T6** | 1.8 | 149 g |
  | 5 mm solid, 7075-T6 | 1.5 | 131 g |

  The ribs need 12 mm of height; whether they clear the bearing and its clamp isn't drawn. The 5 mm plate is the simplest and lightest.
- **Bracket, push from front or back at 1.8 kN** (block model, 194 g today). A thicker foot alone hardly helps. What helps is a boxed foot: thicker walls and a gusset at top and bottom.

  | Bracket | Margin, screws hold firmly / cautious | Weight |
  |---|---:|---:|
  | as drawn | 0.6 / 0.3 | 194 g |
  | foot 14 mm thick | 0.65 | 217 g |
  | boxed foot, lighter | 0.9 | 265 g |
  | **boxed foot, walls 7, top 8, foot 12, gussets 35 long** | **1.0 / 0.5** | 299 g |

  So the boxed foot takes about 1.0 to 1.8 kN from front or back, depending on how firmly the screws hold. Its ears on the pelvis plate have a margin of about 1.3 at 1.8 kN, by hand.
- **Weight of the whole waist: about 0.3 kg more** (bearing 90 g, seat and clamps about 60, deck 47 to 100, bracket 70 to 105). That uses up more than half of what is left before 25 kg.
- **How big the load really is, isn't known.** All of this assumes that the legs hold still. A robot that is hit while falling freely gives way, so the waist sees less, very roughly 100 N·m by hand.
- **Front and back stay open.** In a fall forward the chest's lower edge or the head may hit first, not the shoulders. This needs the drop test before more metal goes in.
- The bracket model gives a margin of 1.54 for the old load, where `PELVIS.md` has 1.6. With wider supports at the screws it gives 2.3, so its figures depend on how firmly the screws hold.

**So the figure to count on stays 0.9 kN sideways, and only once deck and bearing are done as above. From front or back it's about 0.7 kN.**

**It also solves other things:** it shields the pack from nerv's screws and the charge socket. nerv's four holes sit on one plate, so they can't move against each
other, and no tabs or cross strips are needed. It ends at y 34, because the blowers reach further forward than the plate, and it has an opening at the top for
the brake board's plugs and the air.

nerv sees no clash. Behind the waist plug `J20` only 2.5 mm are left instead of 3, so the plate gets a hole there. The plate also hinders the air behind nerv, where some warm
parts sit. That isn't in the sums below.

## What reaches the pack in a fall

The pack has to stay whole, not the rail. By hand, from the boxes; no test.

| Hit from | Gives way first | What can reach the pack | Needed there |
|---|---|---|---|
| **side, on a shoulder** | the rail at its 44 mm shoulder hole (z 184 to 228), or a joint at the deck, then the chest leans over | right: rail and motor come straight at the pack's upper edge, 2.8 mm away. Left: first the pack's plugs and the blowers | motor screws flush or with their heads outside. Hole edge rounded, and covered on the pack's side by a thin steel plate that reaches past the hole on all sides |
| **front** | shell, then nerv | screw ends behind nerv; the charge socket, 2 mm from the pack | the front plate above, 2 mm in front of the pack, with an insulating sheet and no screw coming through. The socket needs a hole in it, so it rests on the waist deck |
| **back** | the hatch | hatch, its screws and lock, 3 mm away | no screw or lock pointing inward across the pack |
| **head** | the neck ring, then the lock's bolt | the 10 mm neck plate stays by hand. Below it the brake board with its solder pins, 3.5 mm above the pack | sheet between board and pack, no long pins |
| **from below** | the waist | screws of the waist deck, 3 mm below | flat heads |

**What the pack's case can take: 100 N and 1 mm of dent at most** (hart, planning figure; the case isn't drawn). A printed wall breaks at very roughly 250 N at that edge.
So the frame has to keep everything off it.

**Proposal for the side: the front plate gets a flange, 20 x 2 mm, folded back over the front of the pack from rail to rail** (box 43, x 24 to 44, z 208.5 to 210.5). It sits almost at the
height of the shoulder motor's axis (206) and passes the push on to the other rail. Because plate and flange form an angle, it hardly bends: `flange.ts`, by hand, at the 4.4 kN average
of a free fall about 230 MPa in 6061-T6, which yields at 276, and less than 0.1 mm of movement. The plate has to be 2 mm thick then instead of 1.5.

**That isn't a pass. The flange is not proven until the drop test:** 4.4 kN is an average, and the peak is unknown. More thickness and a stronger alloy cost almost nothing here:

| Flange | Gives way at | |
|---|---:|---|
| 2 mm, 6061-T6 | 5.1 kN | buckles |
| 2 mm, 7075-T6 | 5.1 kN | buckles as well, so the alloy alone doesn't help |
| 2.5 mm, 6061-T6 | 6.3 kN | yields |
| **2.5 mm, 7075-T6** | **9.7 kN** | buckles. **Proposed:** about 3 g more, 1 mm left above the pack |

The extra 0.5 mm goes downward, and only over x 24 to 42; from 42 to 44 it stays 2 mm. **Of the 1 mm left there, the insulation may take 0.3 at most (hart). So in the drop test the flange may bend down by 0.7 mm at most,
measured over the strip,** or it presses on the pack's lid. By hand it moves less than 0.1 mm at 4.4 kN.

A rib along the free edge would help more, but there is no height for it above the pack or below the brake board. 7075-T6 can't be folded this tightly either, and it needs a coating against rust.

- A flat steel strut in the same layer was tried first and dropped: 20 x 2.5 mm with 1 mm of bow yields at 2 to 3 kN and would move up into the brake board.
- 1.5 mm above the pack from x 24 to 42, because hart has lowered the lid by 1 mm there (rule for the pack's drawing, from rail to rail, no screws or labels). From x 42 to 44 only 0.5 mm. **The insulation goes all the way
  to the edge at x 44** and round the ends. 1 mm below the brake board. Insulated on both sides. The board needs an underside without parts, pins or 58 V copper there.
- Near the left rail only the flat flange is left, because the battery lead and the air pass there. By hand that's enough.
- Folding 6061-T6 this tightly can crack it. So it's milled, or two parts screwed together. Not decided.
- hart wants 5 mm left between frame and pack after bending. **That doesn't fit: there are only 2.8 mm to begin with.**
- The front plate must not bend onto the pack either. Not calculated.
- The insulation on every sheet is glued-on plastic that survives scraping, not only paint. The left sheet has a notch of 25 x 25 mm for the lead.

**On the left there's hardly room for a plate:** the plugs and the slot leave 2.8 mm together, and the guide sheet needs that too. **One sheet does both** (coordinator): rounded edges, insulated toward the pack.
Whether a thin plate is enough, only a test with a dummy pack can show. hart has to say what the pack's housing takes.

## Air

`air.ts`, rough: guessed loss factors, both quiet blowers at full speed.

| | Flow |
|---|---:|
| assumed so far | 2.8 to 3.2 CFM |
| through the layer above the pack, as planned here | 2.3 to 2.9 CFM |
| only from above, front of the blowers blocked | 1.8 to 2.3 CFM |
| with an extra inlet in the rear hatch | 2.4 to 2.9 CFM |

The narrow layer costs about 15 %. An inlet in the rear hatch hardly adds flow, but it could bring the pack room air first, see below.

## Heat: how long it walks

`heat.ts`, rough. From room temperature until the hottest cell reaches 55 C, where hart ends the walk.
Aged means twice the cells' resistance. The hottest cell is taken 3 K above the average, a guess.

| | New pack, 20 / 30 C room | Aged pack, 20 / 30 C room |
|---|---:|---:|
| as planned, the pack loses 0.25 W/K | 35 / 23 min | **15 / 10 min** |
| duct from the chest past the pack, 0.8 W/K | 42 / 23 min | 14 / 9 min |
| room air to the pack first, 0.25 W/K | 43 / 27 min | 17 / 12 min |
| room air to the pack first, 0.8 W/K (more than hart expects now) | no limit / 87 min | 26 / 14 min |
| blowers dead | 28 / 18 min | 13 / 9 min |

- **By charge, an aged pack walks only about 9 minutes (6 to 15), a new one about 20** (hart, by hand). So heat hardly shortens any walk, and the airflow stays as planned: no duct, no
  air inlet in the hatch. Accepted by the coordinator.
- **The cells set the limit, not nerv.** During such a walk the chest air reaches about 42 to 51 C, below nerv's 60 but at the 50 C allowed at the shoulder motors.
  About 70 C is only where it would settle if an aged pack could walk on and on.
- **A duct with chest air doesn't help:** the pack stores most of its heat, and the chest air is warm. Room air first does, if the cells can pass on heat better than now.
- **Even a new pack can't stand air of 50 C for long:** at 0.25 W/K it would settle far above 60 C.

**Limits, worked backwards:**

| Part | Limit | Ends the walk |
|---|---:|---|
| hottest cell | 55 C, cut back from 60 (hart) | **first** |
| air at the shoulder motors | 50 C | about the same time with an aged pack in a 30 C room |
| rail at an RS02 shoulder | 60 C | only with the arms out |
| air at nerv | 60 C (calculated up to there) | later. nerv adds a sensor at the board's edge: warning and no new walk from 52, controlled sit from 55 (proposed) |
| small plugs on the boards (JST GH) | 85 C with their own heating (nerv, from distributors) | later |
| battery plug XT90 | 120 C listed, but at its rated 45 A it may warm itself by up to 85 K (nerv, from distributors) | watch it at full current |
| other plugs, and those on the motors | **open** | |
| outside of the chest, which a child can touch | 43 C: the coordinator's own cautious figure for long contact, not from a standard | by a rough sum 37 to 41 C with an aged pack in a 30 C room, hotter near the shoulders and the outlet |

**Order when it gets warm:** 1. walk slower, 2. warning, 3. sit down, 4. off. The sit has to be finished before the limit, so the warning goes by how fast the
temperature really rises, not by a fixed value. **A sensor that gives no reading counts as too hot.** None of this is programmed.

**If a cell vents:** out of the back of the pack toward the hatch (hart).

- The hatch has its own vent that opens under slight pressure, without any signal. It points down rather than straight back, away from people. The lid itself must stay on.
- The 3 mm behind the pack stay free of cables and anything flammable. The gas mustn't reach the blowers or the boards, so the pack's space needs a seal toward them. Not drawn.
- The blowers stop when the pack reports a fault or falls silent, by nerv or in hardware, not only by the head. nerv can do it in its firmware: fault reported, or no message for 1 s. If nerv itself is dead, they run at full speed.
  **Accepted for the first mini, only under the support and with a person next to it** (coordinator). No separate 48 V switch for now. See below. A cell that vents quietly is missed that way: the pack has no gas or
  pressure sensor.
- The size is open, because the maker's public sheet has no figures for the gas (hart).

Not in the plan: the shoulder plates, screws, brackets for the two small boards, how the hatch is held, and the wires from nerv to the shoulders.

**When nerv is dead and the blowers run on:** both together draw about 2 W from the pack. That would empty a full one (216 Wh) in about 108 hours, an aged one sooner, and so does whatever else is still on. The pack stays on when
CAN is silent (hart, decided).

- **The person next to the robot is the only thing that counts for now.** The pack's own cut-off when empty isn't proven: its board isn't built and has no firmware (hart).
- **Until the pack is off, the blowers keep moving air past a pack that may be venting.**
- **Switch it off with the pack's button first, then unplug it.** Not the other way round.
- **Do it the same day and charge the pack.** Don't let it run down: once the cut-off has acted, an aged pack lasts only about 2.5 weeks by calculation before it may never be charged again (hart).
- **Open before the robot runs without the support.**
