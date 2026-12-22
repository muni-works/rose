# Does the head keep its own battery?

2026-12-22, by hart, nogn and skul. For the Coordinator and Cam. Everything is calculated or estimated, nothing measured. Gas figures: [`HOT_GAS.md`](HOT_GAS.md). nogn's part: `electronics/nogn/HEAD_WITHOUT_PACK.md` (#54).

**Recommendation of all three: C, no cells in the head, with a capacitor buffer: about 1 s while the robot hangs in its overhead support, about 5 s before it walks without it (nogn).** Neither head has room for the gas of today's cells, and nobody was found who needs the head to run off the robot. Two conditions, both before anything is built:
1. The neck's contact passes a test at 3 A: moving, worn, and without a break of 1 ms.
2. nerv, nogn and rose replace the rule "no pack, no walking".

**If the neck fails: B, three LFP cells.** Then their gas has to be measured first, because no published test gives its flow.

| | A: cells as today | B: three LFP cells | **C: no cells, buffer** | D: cells on the chest side |
|---|---|---|---|---|
| **Run time off the robot, mini** | 35 min at 47 W, 55 at 30 W | about 12 min at 47 W, 20 at 30 W | none, 1 s to save | none: they'd be on the other side of the neck |
| **pro** | about 60 min at 47 W, 95 at 30 W | the same as the mini with 18650; bigger cells not worked out | none, 1 s to save | none |
| **Weight in the head, mini** | 240 g, 138 g of it cells | about 220 g | about 30 to 40 g for 1 s, 70 g plus case and charging for 5 s | none |
| **pro** | about 310 g | about 220 g | the same | none |
| **Room, mini** | about 110 cm³ | about 110 cm³ | 15 to 25 cm³ for 1 s, about 55 for 5 s, plus case and charging | none; a second pack in the chest |
| **pro** | about 180 cm³ | about 110 cm³ | the same | the same |
| **Gas area needed per end, mini** | about 8 cm². **There are 3 to 9, narrowest about 3** | about 2 cm² by hand, flow never measured | not known, far less gas expected | none in the head, more in the chest |
| **pro** | 14 cm². **There are 5 to 11** | the same | the same | the same |
| **hart's board** | LV as laid out now. **Open:** its fast cut-off takes about 10 ms, 20 A allows 4 ms; `Q1`'s driver alone isn't caught in time | LV with other voltage limits, charge voltage and fuses; the same open points | **not needed in the head** | LV in the chest, the same open points |
| **nogn's board** | as today | small changes; 3 in series fit down to about 3 V a cell, 4 don't fit | about 124 of 763 parts and 10 cm² could go, minus the buffer; the clock needs another supply | as C |
| **Still to test** | gas and spread in the real case, by a lab; the LV cut-off | the same with LFP; whether it bridges a cold neck break | the neck's contact at 3 A; how long the head takes to save (about 1 s, estimate); the capacitors | the neck's contact and the lab test |

**What each one loses or keeps**
- **A and B bridge a break in the neck while walking.** C and D don't. That's the only big loss (nogn). A break of 1 ms is enough to restart the computer. With C the buffer covers that too, up to the time it's made for. **The 1 s buffer only saves files and reports; it doesn't let the robot walk on.**
- **nerv sits down by itself** 50 ms after the head goes silent, on paper. In the middle of a step it can only damp, and the robot falls.
- **C also means:** the head restarts at every battery swap; it goes dark together with the body's pack.
- **D doesn't solve anything C leaves open,** because the cells would sit on the wrong side of the contact. It only bridges the battery swap, and adds gas to the chest. skul sees no room in the neck itself.
- **Without cells the head's frame gets simpler.** With the 5 s buffer the mini still saves roughly 120 to 150 g. Its room limit rises by up to 4 °C, only with a metal back; provisional, the shell is being redrawn (skul).
- **The 5 s buffer fits both heads by volume** (skul), in the incoming air, not behind the heatsink. Not calculated; it needs the capacitors' size and heat first.

**How long the buffer lasts (nogn, `724633cc`):** at 47 W, five capacitors in series, 12 down to 9 V, 30 % lost to age. Room and weight are estimates, without case, voltage watch and charging parts.

| bridges | energy | each capacitor | room | weight | enough for |
|---|---|---|---|---|---|
| 1 s | 47 J | 11 F | 15 to 20 cm³ | 20 g | save and report |
| 3 s | 141 J | 34 F | 35 cm³ | 45 g | a bouncing contact |
| **5 s** | 235 J | 57 F | 55 cm³ | 70 g | finish the step, stand, save. How long a step takes to finish isn't timed (rose) |
| 10 s | 470 J | 115 F | 110 cm³ | 130 g | today's limit for "48 V back, may go on" |
| 15 s | 705 J | 172 F | 160 cm³ | 200 g | a whole sit |

- **From 10 s on it's as big as the mini's pack,** so capacitors lose their point.
- After a break the 5 s buffer needs about 25 s at 10 W to fill. No walking until then.
- **Better first:** two contacts per pole and a shake test that counts breaks. It shows whether 1 s is enough.
- Many of these capacitors are only made for 65 °C, so their place matters.

**Is it safer than cells? Probably, not proven.** Published abuse tests say such capacitors have no chain reaction like lithium cells. But overcharged or overheated ones can burst, burn, and give off acetonitrile with traces of hydrogen cyanide. So each one needs its voltage watched, and a vent. We only read summaries of these papers.

**Where B's figures come from:** 18650 LFP of about 1.1 Ah, 3.3 V: 11 Wh for three. In one study LFP cells got to 448 °C and gave up to 61 mmol of gas, about 1.5 L at 25 °C; NCA cells 1,075 °C and 317 mmol [1]. 26650 LFP: about 1.1 L/Ah, against 2.4 L/Ah for an 18650 NMC 811 [2]. The 2 cm² assume that it blows as fast as the cells in `HOT_GAS.md`, with the same factor of two. **LFP gas burns and is poisonous too.**

**The lab test is only needed for A, B or D.** The chest pack has the same gas question whatever the head gets; that goes on with rose.

## Sources
1. Golubkov and others, 2015, [LFP and NCA 18650](https://doi.org/10.1039/C5RA05897J). Read as a search summary only, the page refuses us.
2. Dubaniewicz and others, 2022, [NMC and LFP in closed housings](https://pmc.ncbi.nlm.nih.gov/articles/PMC11927001/), table 3 for NMC. The LFP figure is quoted from their 2021 paper, second-hand.
3. Capacitors: [Oxford, supercapacitor safety](https://ora.ox.ac.uk/objects/uuid:cc45ddb4-9c28-4ce6-953e-5d6790bebac7/files/sr781wj56s), [ESRF](https://www.esrf.fr/home/news/spotlight/content-news/spotlight/uncovering-the-hidden-processes-behind-supercapacitor-failure.html). Search summaries only.
