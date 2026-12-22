# hart Battery Line — Unified 1-Click Bench Buy List

Covers one complete prototype bring-up batch across all four Muni pack tiers:
- **`head`** (`skul` / `nogn`): 3S1P P50B (54 Wh, 10.8 V nom / 12.45 V full), `hart-bms-lv` (head variant)
- **`mini`** (`kywy`): 2S1P P50B (36 Wh, 7.2 V nom / 8.3 V full), `hart-bms-lv` (mini variant — **supersedes standalone `BQ34Z100-G1` gauge board**, fits `pack-mini-open.loon`'s `69 x 20 mm` BMS pocket with `13.5 mm` wall-to-cell depth)
- **`pro`** (`frog mini` / `frog pro`): 12S1P P50B (216 Wh, 43.2 V nom / 49.8 V robot-full / 50.4 V max), `hart-bms-hv` (pro variant: 2+2 FETs, trips at 28 A for 5 s / 68 A for 0.4 s / 80 A for 100 ms; Daly K-series 12S 60 A optional bench bridge)
- **`max`** (`frog max` / `rose mini` / 2x in `rose full`): 12S2P P50B (432 Wh, 12S stack), `hart-bms-hv` (max variant: 4+4 FETs, trips at 100 A for 1 s / 120 A for 100 ms; Daly K-series 12S 100 A optional bench bridge)

All prices and stock verified 2026-12-20.

## Architecture decisions resolved here
- **`mini` is parked (2026-12-22).** `hart-bms-lv` can't serve a 2S pack (see `BMS.md` §2). Don't buy `mini` board parts; the `mini` entries below are kept for reference.
- **Mini gauge (`mini`):** Resolved by using `hart-bms-lv` (mini variant) instead of a separate `BQ34Z100-G1` + dumb protection board. One `66 x 20 mm` board gives `BQ76952` 16-bit coulomb counting + cell voltage/temperature + hardware protection + `RP2350A` 2-pin I2C telemetry on `J5` (`EXT_SDA_HDQ`, `EXT_SCL`) with charger `U5` DNP. Fits inside `battery/cad/pack-mini-open.loon`'s modeled `69.0 x 20.0 mm` BMS pocket (`13.5 mm` cavity depth between inner shell `x = 2.5` and cells `x = 17.0` easily clears the `4.4 mm` populated mini-variant height).
- **Primary fuses across all 4 tiers:**
  - `head` (3S1P, 10 A): **Littelfuse `0453010.MR`** (10 A, 125 V, NANO2 10.1 x 3.12 mm) — note the 456 series starts at 20 A, so `head` uses the pin-compatible 453 series.
  - `mini` (2S1P, 20 A): **Littelfuse `0456020.ER`** (20 A, 125 V, NANO2 456 series, 1,000 A @ 32 VDC interrupting rating).
  - `pro` (12S1P, BMS trips at 28 A / 5 s, 68 A / 0.4 s, 80 A / 100 ms): **Littelfuse BF1 58 V `142.5631.6102`** (100 A, M5 stud, 1 kA @ 58 VDC).
  - `max` (12S2P, BMS trips at 100 A / 1 s, 120 A / 100 ms): **Littelfuse BF1 58 V `142.5631.6122`** (125 A, M5 stud, 1 kA @ 58 VDC — 150 A BF1 is short-circuit-only).
- **`L1` buck-boost inductor (`head` charger):** Coilcraft `XAL5020` maxes out at 1.2 uH; order **Coilcraft `XGL5020-222MEC`** (2.2 uH, 5.3 x 5.5 x 2.0 mm, 7.6 A Isat, 10.7 A Irms) or **TDK `SPM5020T-2R2M-LR`** (2.2 uH, 5.4 x 5.1 x 2.0 mm, 7.0 A Isat).

---

## Cart 1 — Cells (18650BatteryStore / Aloft Hobbies)
> **Mini head pack (18650), not ordered:** the cell isn't chosen. 3 each of the Samsung 35E and Molicel P28A are needed for the resistance test in [MINI_HEAD_CELL.md](MINI_HEAD_CELL.md).

Build target for initial bench run: **2x `head` (6 cells) + 2x `mini` (4 cells) + 1x `pro` (12 cells) + 1x `max` (24 cells) + 4 spares = 50 cells**.

| Item | MPN | Qty | Unit USD | Subtotal | Link |
|---|---|---:|---:|---:|---|
| Molicel 21700 P50B (5.0 Ah, 60 A, -20..60 C charge) | `INR-21700-P50B` | 50 | $7.50 (50+ tier) | $375.00 | [18650BatteryStore](https://www.18650batterystore.com/products/molicel-21700-p50b-5000mah-50a-battery) (alt [Aloft Hobbies $9.55](https://alofthobbies.com/products/molicel-inr-21700-p50b)) |

---

## Cart 2 — JLCPCB + LCSC (`hart-bms-lv` rev C Turnkey PCBA + Connectors)
> **DO NOT ORDER the `hart-bms-lv` boards (head or mini).** On fab hold since 2026-12-22: the board shorts the protection FET drive pins. See `electronics/hart-bms-lv/fab/FAB_README.md`. Hold the parts in this cart that are only for that board too.

Once the hold is lifted, upload the **newly made** Gerber zip from KiCad 10.0.9, never an old copy of `hart_bms_lv_revc_gerbers.zip`, which was wrong and is deleted (4L, 1.6 mm, 2 oz outer / 1 oz inner, ENIG, Matte Black) with the new head BOM and CPL (qty 5). No `mini` boards: that variant is parked.

| Ref | Part | LCSC / MPN | Qty (10 boards) | Est. Unit | Link |
|---|---|---|---:|---:|---|
| `U1` | TI 3–16S AFE (I2C+CRC, REG1=3.3 V default) | `C3038665` (`BQ7695202PFBR`) | 10 | $3.80 | [JLCPCB C3038665](https://jlcpcb.com/partdetail/TexasInstruments-BQ7695202PFBR/C3038665) |
| `U5` | TI 1–4S NVDC Buck-Boost Charger (`head` only) | `C2878935` (`BQ25713RSNR`) | 5 | $5.45 | [LCSC C2878935](https://www.lcsc.com/category/1005.html) |
| `U3` | Raspberry Pi Dual Cortex-M33 MCU | `C42411118` (`RP2350A`) | 10 | $1.65 | [LCSC C42411118](https://www.lcsc.com/product-detail/Microcontrollers-MCU-MPU-SOC_Raspberry-Pi-RP2350A_C42411118.html) |
| `U4` | Winbond 32 Mbit QSPI Flash | `C179173` (`W25Q32JVSSIQ`) | 10 | $0.25 | [LCSC C179173](https://www.lcsc.com/product-detail/C179173.html) |
| `J3` | Amass XT30PW(2+2)-M PCB Right-Angle Plug | `C19268030` (`XT30PW(2+2)-M.G.B`) | 12 | $0.62 | [LCSC C19268030](https://www.lcsc.com/product-detail/C19268030.html) |
| Mating | Amass XT30(2+2)-F Wire Plug (for `skul`/`kywy` harnesses) | `C19268028` (`XT30(2+2)-F.G.B`) | 12 | $0.38 | [LCSC C19268028](https://www.lcsc.com/category/1842.html) |
| `J2` | JST-GH 6-pin R/A 1.25 mm Balance Header | `C133065` (`SM06B-GHS-TB(LF)(SN)`) | 12 | $0.45 | [LCSC C133065](https://www.lcsc.com/product-detail/C133065.html) |
| `SW1,2` | Omron 3x2.5x1.6 mm Top Tactile Switch | `C231329` (`B3U-1000P`) | 24 | $0.16 | [LCSC C231329](https://www.lcsc.com/product-detail/C231329.html) |
| HV CAN | TI 5 kVrms Isolated CAN FD Transceiver (for `hart-bms-hv`) | `C484409` (`ISO1042DWVR`) | 6 | $2.80 | [LCSC C484409](https://datasheet.lcsc.com/datasheet/pdf/e599439d75f91d05dad499836f24edc6.pdf?productCode=C484409) |

---

## Cart 3 — DigiKey / Mouser (Fuses, Secondary Protectors, Power FETs, Inductors)

| Pack | Item | MPN | Dist SKU | Qty | Est. Unit | Link |
|---|---|---|---|---:|---:|---|
| `head` | 10 A 125 V NANO2 Primary Fuse (`F1`) | `0453010.MR` | Mouser `576-0453010.MR` | 10 | $1.60 | [Mouser 453 Catalog](https://www.mouser.com/catalog/catalogusd/645/729.pdf) |
| `mini` | 20 A 125 V NANO2 Primary Fuse (`F1`, 1 kA @ 32 VDC) | `0456020.ER` | DigiKey `F3344CT-ND` | 10 | $4.06 | [DigiKey 0456020.ER](https://www.digikey.com/en/products/detail/littelfuse-inc/0456020-ER/1754634) |
| `pro` | 100 A 58 V BF1 Bolt-Down Fuse (M5) | `142.5631.6102` | DigiKey `F6794-ND` | 4 | $4.70 | [DigiKey 142.5631.6102](https://www.digikey.com/en/products/detail/littelfuse-inc/142-5631-6102/2515912) |
| `max` | 125 A 58 V BF1 Bolt-Down Fuse (M5) | `142.5631.6122` | Mouser `576-142.5631.6122` | 4 | $5.70 | [Mouser BF1 58V](https://www.mouser.com/en/c/circuit-protection/fuses/automotive-fuses/?m=Littelfuse) |
| `head`/`mini` | TI 2–5S Secondary OVP (4.30 V / 4 s, `U2`) | `BQ771800DPJR` | TI / DigiKey | 10 | not checked | [TI BQ7718](https://www.ti.com/product/BQ7718) |
| `head`/`mini` | TI 30 V 3.6 mOhm NexFET (`Q1`–`Q6`) | `CSD17578Q5A` | DigiKey `296-48512-1-ND` | 40 | $0.85 | [DigiKey CSD17578Q5A](https://www.digikey.com/en/products/detail/texas-instruments/CSD17578Q5A/5189562) |
| `head` | 2.2 uH 2.0 mm Molded Inductor (`L1`) | `XGL5020-222MEC` (alt `SPM5020T-2R2M-LR`) | Coilcraft Direct / DigiKey | 10 | $2.55 | [Coilcraft XGL5020](https://www.coilcraft.com/en-us/products/power/shielded-inductors/molded-inductor/xgl/xgl5020/) (alt [TDK SPM5020T](https://product.tdk.com/en/search/inductor/inductor/smd/info?part_no=SPM5020T-2R2M-LR)) |
| `head`/`mini` | 12 A 3-Term Chemical Fuse (`F5`, 7.4–13.8 V heater) | `SFH-1212A` | Dexerials / broker | 10 | $1.20 | [Dexerials SFH-1212A](https://www.zagroselec.ir/stfiles/getappdocument/1/true/f9f80df5-f005-45e2-84b5-10b9a8a719e2.pdf) |
| `pro`/`max` | TI 3–16S Single-IC Secondary OVP (`hart-bms-hv`, 4.30 V / 2 s) | `BQ7721603PWR` | TI / DigiKey | 6 | not checked | [TI BQ77216](https://www.ti.com/product/BQ77216) |
| `pro`/`max` | TI isolated 5 V supply for the CAN chip (`hart-bms-hv` `U6`) | `UCC12050DVER` | TI | 6 | not checked | [TI UCC12050](https://www.ti.com/product/UCC12050) |

---

## Cart 4 — High-Current Connectors, Interconnect Strip, Bench Bridge & Tooling

| Pack | Item | Spec / SKU | Qty | Est. Unit | Link / Notes |
|---|---|---|---:|---:|---|
| `pro`/`max` | Amass AS150U (2+4) Anti-Spark Pair | 70 A cont (cable half), 140 A for 1 min, 2 power + 4 signal | 4 pairs | $12.00 | [Upgrade Energy AS150U-M](https://www.upgradeenergytech.com/products/amass-as150u-male) / [Rotorama Pair](https://www.rotorama.com/product/amass-as150u-1-par) |
| `head`/`mini` | Pure Nickel Strip | `0.15 x 8.0 mm`, 99.96% Ni, 10 m roll | 1 | $15.00 | Standard battery-pack supplier |
| `pro`/`max` | Copper-Nickel Sandwich Strip | `0.3 mm Cu + 0.1 mm Ni` (`10 mm` pro / `14 mm` max) | 1 roll ea | $35.00 | Sized for the 60 A (`pro`) and 100 A (`max`) 1 s trip levels |
| `all` | Insulation & Wrap | 0.2 mm fishpaper rings + 25 mm Kapton + 110 mm / 150 mm PVC shrink | 1 kit | $25.00 | no jig to print: the old head pack's was deleted with that pack, the P28A pack's isn't drawn yet |
| `pro`/`max` (optional bridge) | Daly K-Series 12S Smart BMS (CAN) | 12S 60 A (`pro`) + 12S 100 A (`max`) | 1 ea | $64 / $90 | Only needed if bringing up `pro`/`max` packs before `hart-bms-hv` PCB arrives |
| `all` (bench) | Programmable Multi-Voltage Charger | Grin Cycle Satiator Standard 8 A | 1 | $335.00 | Set profiles: 12.45 V (`head` bench), 8.30 V (`mini`), 49.80 V (`pro`/`max` robot-full) |

## Rough bench bring-up total
- **Core `head` + `mini` + `pro` + `max` cell & component cart (excluding optional Daly bridge & Satiator):** ~$920 (50x P50B cells $375 + JLCPCB 4L 2oz ENIG PCBA x10 ~$320 + DigiKey/Mouser fuses/ICs/FETs ~$145 + strip/connectors/wrap ~$80).
- **With Grin Satiator (if not already on bench):** ~$1,255.
