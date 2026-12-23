# Next layout: everything for both boards in one list

So that each board changes only once (Coordinator, 2026-12-22). **Nothing here is in the Loon yet:** multisim is about to run HV as of `c908f2a8` and LV as of `d48c49e9`, and those stay as they are until then. What multisim finds gets added here. By reading and sums only. **Audit has read the pads and agrees** (2026-12-22), `LAT` with 47 kΩ too; multisim is open there.

| # | board | what | from |
|---|---|---|---|
| 1 | both | service test pads, below | Coordinator, audit |
| 2 | HV | trigger and reset for the backup latch: pads `VC1` and `LAT` | Coordinator, audit |
| 3 | HV | **second `D40` in parallel,** each with its own joints and its own way to `+5V_RAW` and minus | audit |
| 4 | HV | `TP1`, `TP2`, `TP3` go: bare pack voltage. `TP4` and `TP5` go too, `LAT` and minus replace them | rule: no pad with bare pack voltage |
| 5 | HV | **`S3` comes off the AFE** (chosen by audit, 2026-12-22): `R216` out, `AFE_DFETOFF` gets a resistor of its own to `B_NEG`, `DFETOFF` "off" in the settings. `S3` only goes to the processor. Details in `PROTECTION_REVIEW.md`, "Off stays off". Two conditions (Coordinator): a momentary open doesn't switch the pack off, and after switching off under load it never comes back by itself. Until that is built and tested: only in the support, nobody near | nerv's question, audit |
| 6 | both | what multisim finds. To run for this list: `S3B` open for 0.2 to 0.6 ms in small steps, all tolerances: only "nothing happens" or "off and latched" allowed, never off and on again. `LAT` with 47 kΩ, cleared by 9 V reversed, and setting with the pad shorted to minus. `U2`'s `COUT` while clearing, once holding low and once open | open |
| 7 | HV | layout notes already collected in `PROTECTION_REVIEW.md` and as `LAYOUT` in the Loon | – |
| 7a | HV | **60 mΩ rule: the whole short-circuit loop, cells included, must be 60 mΩ or more.** At 50 mΩ and 0.2 µH `Q5` is at 0.69 of 0.70 (`f35ba09`, open again), no room, and cold the voltage goes over 90 V. **All short-circuit passes are withdrawn, voltage and load; neither 60 warm nor 70 cold is proven for 90 V (multisim, 2026-12-22).** **With the whole loop at 20 nH it fails: 93.2 V at 70 mΩ and −10 °C, 94.6 V at 60 mΩ and 25 °C. About 10 nH would be needed, 12 to 20 are likely. audit, 2026-12-23: the 20 nH are withdrawn, target 10; no layout of this board and no battery on nerv with power before a new version has passed and been measured. **New version: two diodes in series per branch at `Q5`/`Q6` to `B_NEG`, `R34`/`R35` 15 Ω, `R108`–`R111` 14 Ω, middle of each pair checked at every start; **not settled: fails at 25 nH with the highest trip, multisim's sweep decides.** Bare board's loop measured first, 25 nH at most. Waits for audit and multisim.** The circuit has to change first; result and recommendation in `PROTECTION_REVIEW.md`, "Loop through `D25`".** **Cold 70 mΩ, provisional. `D25` by the lugs: its own path at most 10 nH, the whole way round at most 20 (audit, 2026-12-22).** `B_NEG` on `In1.Cu` unbroken under all of `BB2` and `D25`'s pours and a few mm beside them: no slot, no row of vias across, no other net in between. Distance `F.Cu` to `In1.Cu` 0.30 mm, 0.20 to 0.40, in the Loon (`FAB1`) and the order notes. Beside `BB2`, 3 mm on each side stay clear: `J4`'s pins and the vias at (53.8, 57.5), (54.3, 58.4), (39.6, 58.8), (66.0, 59.2) and (87.4, 47.6) move. `D25`'s cathode joins P+ between the FETs and the lug, not behind the lug's hole. `D21`–`D28` are placed together with `D25`, right at `Q1`/`Q2`. `PROTECTION_REVIEW.md`, "Loop through `D25`". No routing there until multisim's runs have passed (Coordinator). Work both out again after the re-route, with the real copper | multisim, Coordinator |
| 8 | LV | *proposed:* beeper and light for "gas" that run without the head's computer, on our side of the wall. In the hand and on the desk there's no robot to give the alarm (`battery/HEAD_LFP.md`, 6b, in #221) | Cam's one head for robot and desk |
| 9 | LV | *proposed:* a line from nogn's board that has to be held up, or both switches open in hardware within 1 s, also with the head off the neck. And the lock after "gas" stored in the pack | audit, 2026-12-22 |
| 10 | HV | **a sounder on the pack** (Coordinator, 2026-12-22), heard through the closed chest with nerv dead and the panel dark. Fed from the pack's own 5 V, nothing from nerv. Triggers, *proposed:* the pack's processor from 48 °C and a minute before it switches off; **and by hardware from the heartbeat counter, about 10 s before it cuts, for a hung processor.** Tested at every start, a person hears it (`PROTECTION_REVIEW.md`, "Dead chest blowers") | Coordinator |
| 11 | HV | *proposed:* `R78` for 0.5 W or more, or less current through it: at a lasting 94 V on the output it gets about 0.4 W and burns (`PROTECTION_REVIEW.md`, "When the charge switches open by themselves"). By hand | brake's question, 2026-12-22 |
| – | LV | **on hold:** Cam may choose a smaller head pack (`HEAD_LFP.md`, 6d). Then most of this board starts again | Coordinator |

## Service test pads

**Rules (Coordinator):** a series resistor at each pad's source, so that a slipped probe or two bridged pads do no harm. Pads apart, recessed or covered. None with bare pack voltage.

- **The resistor sits right at the net, not at the pad.** The track to the pad is then behind it already.
- 1.5 mm pads, 2.5 mm or more of gap, under a cover with one 2 mm hole per pad. Coating up to the edge of the pads.
- **Why not 10 kΩ to pull and 100 kΩ to read everywhere (audit's start):** `VC1` and HV's minus need less to work at all, and several nets are so high-ohmic that 100 kΩ to a dirty pad would move them.

**HV, 9 pads**

| pad | net | resistor | in use | pad shorted to minus for good |
|---|---|---|---|---|
| minus | `B_NEG` | 1 kΩ | return for 9 V, 0.8 mA | – |
| `VC1` | `SEC_V1` | 4.7 kΩ | 9.0 V puts 0.7 to 0.8 mA through `R62` (1 kΩ): `U2` sees 4.40 to 4.58 V on cell 1 at 3.6 to 3.8 V. Cell 2 reads 2.8 to 3.0 V | **cell 2 looks 0.5 to 0.6 V too high: the latch trips, the robot loses power.** 1 MΩ of dirt: 4 mV |
| `LAT` | `LAT_B` | **47 kΩ** (audit) | 9 V reversed, minus on `LAT`: `LAT_B` goes to about -2 V, then -3.8 V once the latch has let go, so `Q15` is off. Its base allows -6 V. **multisim to confirm** | **the latch still sets:** 14 µA of at least 64 go into the short. **multisim to confirm** |
| `RAW_HI` | `RAW_HI` | 10 kΩ | 9.0 V: about 0.7 mA, both transistors on | harmless: `Q37` and `Q38` still turn on |
| `OVB` | `SUP_OVB` | 1 MΩ | reading | harmless |
| `HB_M` | `HB_M` | 1 MΩ | the meter empties the middle within a second; what's left is a shorted neighbour's average | harmless, 10 ms against a 1 ms beat |
| `TD+` | `CUT_TD` | 100 kΩ | 9.0 V, asleep: about 2 V at `CUT_TD`, 0.4 V with `D44` shorted. `CUT_OV` gets 0.5 V | blocked by `D46` |
| `TD` | `CUT_TD` | 1 MΩ | reading | blocked by `D46` |
| `TK` | `CUT_TK` | 1 MΩ | reading | `U11` opens 0.8 % higher, about 0.05 V |

**LV, 11 pads**

| pad | net | resistor | in use | pad shorted to minus for good |
|---|---|---|---|---|
| minus | `GND` | 10 kΩ | reading only | – |
| `CHG_G`, `DSG_GB` | same | 1 MΩ | 2 µA from the AFE's gate supply | up to 25 µA each. That supply gives about 0.1 mA: **to measure** |
| `GOK_S`, `COK_S` | same | 1 MΩ | across `D39`, `D41` | about 20 µA each, as above |
| `FEED_D`, `FEED_K`, `SUP_G` | same | **10 MΩ** | the meter shows a third of the voltage | 20 mV less at `Q15`'s gate. With 1 MΩ it would be 0.2 V, out of 2.0 V at worst |
| `HB_M`, `CUT_TC` | same | 1 MΩ | as on HV | harmless, behind capacitors |
| `HTR` | `SFH_HTR` | 1 MΩ | about the cells' total | 13 µA through the heater: harmless, but drains in storage |

**Two pads bridged:** at most 0.7 mA (`VC1` to minus), on LV at most 12 µA. No heat, no spark.

**What bridging or dirt can still do:**
1. **`GOK_S` to `CHG_G`, or `COK_S` to `DSG_GB`: the gate check could look fine with a low gate.** By hand 1 V instead of the 0.4 V it takes. So the two pairs sit at opposite ends, with minus between them.
2. **`VC1` and `LAT` are the two that matter on HV:** a leak at `VC1` can switch the robot off, and about 7 µA into `LAT` can set the latch (7 MΩ from 50 V). Both are the safe side for the cells, but the robot falls. By audit's sums `VC1` takes less than about 30 kΩ to minus, or 350 kΩ from 50 V, with cells at 4.15 V. Both get minus tracks around them, and sit away from everything above 5 V.
3. `RAW_HI` needs about 0.1 mA to switch the pack off, so a leak under about 0.5 MΩ from 50 V. Only with the cover off and wet.

**`CUT_TEST` can't be held for a multimeter** (audit): it opens `U11`, and the processor's 3.3 V comes from behind it. So `D44` and `D46` get tested asleep, with 9 V from outside.

**The backup's test covers `U2`'s comparator for cell 1, its delay, its output, the latch and both gate stages.** 9.0 V, not more: from about 12 V on the chip's input is over the 5 V per cell TI recommends. The 10 mA limit doesn't protect it.

**Clearing pulls about 70 µA out of `U2`'s `COUT` pin.** Harmless while `U2` is powered and holds it low: a few tens of mV by audit's estimate, TI gives no figure for this direction. If it doesn't hold, `COUT` could go to about -1 V, and -0.3 V is the limit.
- **First board: measure `COUT` against minus while clearing.** It has to stay above -0.3 V, better above -0.1 V.
- Only if multisim or that measurement fails: a small Schottky from minus to `COUT`. Not planned now.
- `SEC_TRIP_N` high only says that `COUT` is under `Q25`'s threshold, 1 to 2.5 V. It shows that `U2` has let go, not how low the pin really is.

**Space:** 20 pads with their resistors. Not checked against the free area, LV's is small.
