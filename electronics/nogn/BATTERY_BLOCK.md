# Battery part: leaves the first board, kept for later

**Decided by the coordinator, 2026-12-23: not on the first board, not dropped.** **Taken out of `nogn.loon` in `b85cb4c4`,** parts and joints are kept in `battery_block.loon`. No head gets a cell before bench row 137 passes.

**90 parts, about 720 mm²,** found from the netlist. The 46 in `PLACEMENT_CHECK.md` were incomplete: the charger's resistors were missing.

`C790` `C888` `C889` `C918` `C971` `C972` `C974` `C986` `C987` `C988` `C989` `C990` `C991` `C992` `C993` `C994` `C995` `C996` `C997` `D17` `D32` `D33` `D38` `D48` `D55` `D66` `D67` `D68` `D69` `J14` `L7` `Q15` `Q62` `Q71` `Q72` `Q790` `R1053` `R1062` `R1063` `R1064` `R1065` `R1066` `R1067` `R1073` `R1086` `R1097` `R1098` `R1099` `R1100` `R1101` `R1102` `R1103` `R1104` `R1105` `R1106` `R1107` `R1108` `R1109` `R1110` `R1111` `R1112` `R1113` `R1114` `R1115` `R1116` `R1117` `R1118` `R1119` `R1120` `R1121` `R1122` `R1126` `R1127` `R1147` `R796` `R797` `R885` `R886` `R914` `R929` `R945` `R946` `R975` `R995` `R998` `U15` `U27` `U48` `U53` `U54`

**Where it hangs on the rest:** `V12`, `VSYS_OR`, `+3V3`, `+1V8`, `L48_OUT`, `LBAT_OUT`, `CHG_OFF`, `CHG2_ON`, `OV_TEST`, `TEST_HOT2`, `L_VBAT`, `L_HDQ`, `HDQ_1V8`, `PACK_TX` and ground.

**Stays, although it also has to do with the pack:** `Q3`, `U4`, `Q78` (they also protect the neck's contacts), `R994` (the test of `Q1` needs it), `D22`, `D23`, `Q58`, `R959`, `R1039`, the 12 V rail's clamps and cut-off, `U706` for the module's clock.

**The latch program (2026-12-23):** "no pack" is a fixed value in `tools/latch_rules.rs` (`PACK`), no pin decides it. A stray pack, low pack or button signal changes nothing, tested over 1.2 million random steps. `--cfg pack` brings the old rules back.
- **Start test:** the first step, 800 ms, no longer drives `TEST_HOT2` and tests nothing. `V12` empties meanwhile. `TEST_HOT2` keeps its other job, `Q55`. `OV_TEST` keeps the over-voltage trip.
- **90 tests came out,** they all needed a pack or its button. 170 run: 0 failed. With `--cfg pack` 259 run: 0 failed.
- **`Q44` stuck on:** `q44_opens()` needed the load `R995` and `R998`, both are gone. What finds it now is the hardware cut on `SW_MID` (`SAFETY_LATCH.md`), from 28 V up. **Not on the desk's 20 V,** that cut has to change for USB-C anyway.
- **The latch's memory:** `C890` holds 13 s at worst (85 °C), about 18 s typical **[C]**. Pulling the plug briefly doesn't reset the three retries: only 10 s or more without 48 V does, that counts as a person, as before. So no rule changes. Failed starts, a shorted `Q1` and an over-voltage are in flash.
- **Without the button only service clears** an over-voltage, a shorted `Q1` or the failed starts, over the programming pads.
- **Open, for the audit:** `TRIP_OK` (pin 97, `R1041`, `Q75`, `R1146`, `R1042`, `C957`) only allowed a test while a pack carries the head. It looks useless now, still fitted.

**What changes without it:**
- `U36` pins 2, 7, 9 and 30 are free, each held low by 47 kΩ (`R1180` to `R1183`). Its program has to take "no pack" as a constant.
- The latch chip and the temperature cut hang on 48 V alone. Without it both are off, and so is the head.
- Any break in the supply turns the module off. Its clock loses the time.
- "No pack, no walking" has no pack to ask any more.

**Later on its own small board beside the cell:** possible by area, about 40 × 20 mm with both sides used **[C]**, not placed.
**No pads for it on the first board, proposed:** it needs 14 wires and ground, 12 V would stand on open pads, and the hardware cut at low voltage has to change before a cell comes in anyway.
