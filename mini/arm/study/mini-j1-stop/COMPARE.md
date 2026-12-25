# Mini J1 end stop: which kind? (2026-12-22)

**Older comparison. The current proposal is [HIDDEN.md](HIDDEN.md).** J1 is an RS02 (Cam, 2026-12-22). Everything here about an RS03 and the slipping clutch is not chosen.

**Recommendation: a soft steel spring on each side and no slipping ring (option C).** It is the only one that needs no reset and stays under the limit without depending on friction or oil.
The price is bounce: the arm swings back up almost as high as it fell from. Nothing here is final until Cam has chosen the chest and the J1 motor.

**Agreed by the coordinator on 2026-12-22:** C, with A as the fallback. The drawing waits for Cam's choices.

**Same test for all:** a limp fall from +170°, 9 J left at the soft stop, and the arm may feel 28 N·m at most. It bends at 42.
Everything is simulated, with the worst of three loads and no gearbox friction. Nothing has been tested. Prices were read on 2026-12-22, before tax and shipping.

| | Now: rubber + ring | A: steel spring + ring | B: bought shock + bumper | **C: soft steel spring alone** |
|---|---|---|---|---|
| Peak at the arm | 21 N·m | 20 N·m | about 25 N·m if matched | **24 N·m** |
| Peak with its spread | 21 to 27; oily up to 32 | 20 to 27; oily up to 28 | 25 to 41, or worse | **23 to 26** |
| Travel past the soft stop | 24 to 35° | 24 to 36° | 26° | **29 to 31°** |
| Size, each side | rubber 7 to 18 cm³ with a guide, plus the Ø165 ring | spring Ø25 × 76 mm, plus the Ø165 ring | M25 × about 142 mm, 0.27 kg | spring Ø19 × 89 mm or Ø25 × 127 mm, no ring |
| Reset by hand after a fall | yes | yes | no | **no** |
| Energy thrown back | about 4 J | 4 to 6 J | least | **9 J** |
| Worst failure | ring seizes: 39 to 43 N·m, may bend the arm | ring seizes: 36 to 41 N·m, just short of bending | oil lost: runs into its solid end, over 100 N·m, **bends the arm** | spring breaks: runs into the hard end, **bends the arm** |
| Price of the main part, for two | not priced | $22 (2 × $10.95), ring not priced | $233 (2 × $116.61) | $30 (2 × $14.95), for the Ø25 spring |

## Notes on each
**A. Steel spring + ring.** 1.9 N·m per degree at 61 mm. Better than rubber: it fits a known size and doesn't stiffen in the cold. It keeps the ring's weak points: friction, seizing, and the hand reset.

**B. Bought damper.**
- **Rotary: ruled out.** The strongest one I found, ACE FYN-LA3 ($299.23 each, 1.75 kg), gives at least 10 N·m per rad/s. The arm arrives at 9 to 11 rad/s, so it would feel about 69 N·m. That speed is 85 to 106 rpm, and the damper is limited to 50. ACE publishes no energy figure for it.
- **Linear: ACE MC600M, one each side, 55 mm from the axis.** Published: 25 mm stroke, 136 N·m per hit (we need 9), for 9 to 136 kg. The arm looks like 20 to 84 kg to it, so on paper it fits.
- **The catch:** ACE's pages don't give a force curve. I assumed a simple one. If the shock is matched to a mass 30% too low, the peak goes from 25 to 41 N·m. ACE would have to run the numbers, or we would have to test one.

**C. Soft spring alone.** 0.9 N·m per degree, half as stiff as A. **This one is my addition.** Once the spring is this soft, it takes the whole fall by itself in about the same travel, so the ring has nothing left to protect.
- The spread shown is ±10% on the spring's rate, which is a **guess**.
- **Bounce:** the arm can't swing back higher than it started, so it shouldn't reach the front stop. It will swing several times before it hangs still. Anyone within reach can be hit more than once.
- If that is too much, a small damper beside the spring helps a little: 0.8 N·m per rad/s takes the 9 J down to about 7.
- **A broken spring** is the failure to design against. Two springs side by side don't solve it: with one left, the arm still reaches the hard end at 35° and feels about 69 N·m. A guide rod, low stress and a visual check do most of the work.
- The Ø19 × 89 mm spring (Danly 9-1214-11) fits best. I found no price for it. The Ø25 × 127 mm one has a price but is long for the space.
- The spring has to pivot or be guided, because the lug moves in an arc. Not drawn.

**True for all of them:** a motor still pushing at full torque when it reaches the stop isn't covered. The software has to keep J1 off the stops.

## J1 pushing into its stop
Hand sums for spring C (0.9 N·m per degree, hard end at 35°). The arm starts at rest against the spring; no gravity, no friction. **An arm that arrives moving is worse.**

| J1 pushes with | what happens |
|---|---|
| 14 N·m (the RS03's limit) | the spring stops it at about 31°. The spring pushes with 28 N·m, but the arm feels only about 14, because the motor takes the rest. Arriving at 3 rad/s or more, it hits the hard end |
| 17 N·m (RS02 at its peak) | would need about 38°, so it touches the hard end with about 1 J left: about what the arm can take |
| 20 N·m | hits the hard end with about 3 J left. The arm can take about 1 J, so it probably bends |
| **60 N·m (RS03, limit lost)** | **goes straight through the spring and hits the hard end with about 27 J. The arm bends,** and the lug and stop see about 1 kN |

- **An arm that is driven into the stop at speed:** see [DRIVEN.md](DRIVEN.md).
- **No spring of this size can stop 60 N·m.** The torque limit and the software range have to.
- If the arm is jammed against something solid instead, it bends as soon as J1 passes about 42 N·m.
- **A weak point that could work: a slipping clutch between J1 and part 2,** set to about 28 N·m. With a ±30% spread it slips between 20 and 36, above the 14 N·m limit and below the 42 that bends the arm.
  It would make the shoulder wider, and after a slip J1's angle no longer matches the arm. It protects against a slow push; a hard hit isn't worked out.
- A shear pin is worse: once it breaks, the arm falls.
- **The clutch doesn't save the arm at the end stop:** pushing with 28 N·m, J1 still reaches the hard end with about 7 J left.
- Not drawn, and **dropped with the RS03.** An RS02 doesn't need it: it peaks at 17 N·m.

## Rules for drawing C
- **Aim for 0.97 N·m per degree at J1. Fit only a spring that measures 0.86 to 1.10** (coordinator, 2026-12-22; [why](DRIVEN.md#all-tolerances-together)). The table and notes above were worked out at 0.9.
- **Two Danly springs reach 0.97 at the right distance from J1's axis.** Rates and limits are from Danly's catalog. The hard end is at 35°.

  | spring | distance from the axis | squashed at 35° | in a limp fall | space from the axis |
  |---|---:|---:|---:|---:|
  | 9-1214-11, Ø19 × 89 mm (the first choice so far) | 64.3 mm, was 61 | 39 of 45 mm, **87 %** | 66 % | 55 to 74 mm |
  | **9-1614-06, Ø25 × 89 mm** | 60.5 mm | 37 of 51 mm, **72 %** | 55 % | 48 to 73 mm |

- **Take the Ø25 spring if there's room.** Both stay below Danly's largest travel, but the Ø19 one is close to it at the hard end, and the rule here is low stress. Prices for both are still open.
- **Neither spring fits between the motor's face and the arm:** part 2 turns only 5.6 to 9 mm in front of it. **So most of the spring's thickness has to sit back beside the motor, in the chest.**
- **These springs don't fit in the chest (rose, 2026-12-22).** Each needs a pocket about 90 mm long beside the motor, plus its guide rod, one on each side. The longest that fits is 51 mm for the Ø19 spring and about 21 mm for the Ø25 one, in the roomier of the two chest options. Plan A's Ø25 × 76 mm spring doesn't fit either. **So the stop needs a new shape: one coiled spring around J1's axis, see [COIL.md](COIL.md). Don't draw this one.** The stiffness and the limits above still hold.
- **The spring is captive on a guide rod.** If it breaks it can't fly out, and the pieces still push over most of the travel. That should soften the failure in the table, which assumes the push is gone; work it out when it's drawn.
- **Size it for low stress,** well inside the spring's rated travel.
- **Look at it before the arm moves:** the start-up check, or a person's check, covers the spring on both sides.
- **No damper for now.** The bounce is acceptable for bench work and supervised first tests, with a keep-clear circle (step 0 of [MINI-BUILD.md](../../build/MINI-BUILD.md)). Look at it again after the motor braking test.

## Does an unpowered motor brake itself?
**Unknown, so it isn't counted.** The manuals say an unpowered motor gives a damping torque when turned fast, and nothing more. The multisim worker has no measurement either.

**Bench test, for rose's bench list:** bolt the motor down, put a lever and a known weight on the output, let it fall, and log speed and bus voltage. Up to 10 rad/s, RS02, with the supply terminals open and connected to the bus:
1. Motor unplugged from its driver, for friction alone.
2. Unpowered, with `damper` = 0, the default.
3. Powered, after a CAN timeout.

If it does brake, all the options get easier and C bounces less.

## What to do next
1. Cam chooses the chest and the J1 motor.
2. rose says whether 35° fits. C needs about 31° plus a margin before its hard end, so 35° suits it too.
3. Then draw C, by the rules above.

## Sources
- Springs: [Danly DieMax XL catalogue](https://file.daytonlamina.com/pdf/DS117_DieMax_XL_Springs.pdf) for rates and sizes; Penn Tool for prices of the [Ø25 light springs](https://www.penntoolco.com/danly-diemax-xl-green-light-load-die-springs/), 3 in for A and 5 in for C.
- Shock: [ACE MC600M](https://www.acecontrols.com/us/products/automation-control/miniature-shock-absorbers/mc150-to-mc600/mc600m/mc600m.html). ACE Europe lists the [MC600EUM](https://www.ace-ace.com/com/products/automation-control/miniature-shock-absorbers/mc150-to-mc600/mc600eum/mc600eum.html) at €127.64. The length is from an RS listing's title.
- Rotary: [ACE catalogue, p. 22](https://www.ace-ace.com/media/acedownloads/ACE_Catalog_Rotary_Damper_US_2017.pdf) for the damping rate, [ACE mounting sheet](https://www.ace-ace.de/media/ace_pim/documents/ACE_FYT_FYN_-LA3_OPERATING-MOUNTING_EN_21_22_0019.PDF) for the 50 rpm limit, [Bansbach](https://store.easylift.com/fyn-la3-r/) for the price.
