# Makers' limits for parts the voltage check doesn't know yet

2026-12-22, read by nogn from the makers' own sheets, for the audit to check and enter in `shared/voltage-check/ratings.ts`. Page = page of the PDF. "Use" is the highest recommended voltage, "max" the absolute maximum rating. Nothing here is signed.

## Read

| Part | Pin | Use | Max | Sheet | Page |
|---|---|---|---|---|---|
| TPS7A91 (`U9`, `U50`, `U811`) | IN, EN | 6.5 V | 7.0 V | TI SBVS282A, September 2026 | 4 |
| | FB, NR/SS | | 3.6 V | the same | 4 |
| | OUT, SS_CTRL | OUT 5.2 V | IN + 0.3 V | the same | 4 |
| | PG, tied to ground here | | 7.0 V | the same | 4 |
| TLV6710 (`U42`) | VDD | 36 V | 40 V | TI SNVSAV4B | 4 |
| | OUTA, OUTB | 25 V | 28 V | the same | 4 |
| TPS25947 (`U19`, `U43` to `U48`, `U814`) | dVdt, ILM, ITIMER | | "internally limited", no number | TI SLVSFC9C, May 2026 | 7 |
| TPS25983 (`U24`) | dVdT/BGATE, ITIMER | | "internally limited", no number | TI SLVSHH5C, May 2026 | 7 |
| TPS629210 (`U8`) | SW | | VIN + 0.3 V; 23 V for under 10 ns | TI SLVSGE0B, January 2022 | 4 |
| TLV7042 (`U28`, `U49`), TLV7031 (`U31`) | VCC to VEE | 6.5 V | 7 V | TI SLVSE13J, November 2024 | 6 |
| | IN+, IN- | VCC + 0.1 V | 7 V | the same | 6 |
| | OUT, TLV7031 only | | VCC + 0.3 V or 7 V, the lower | the same | 6 |
| | OUT, TLV7042 | | 7 V | the same | 6 |
| TLV803Z (`U33`) | VDD, RESET | | 6.5 V | TI SBVS157E, December 2020 | 5 |
| CD74HC4060 (`U29`) | VCC | 6 V | 7 V | TI SCHS207G | 3 |
| | every other pin | VCC | VCC + 0.5 V, more only up to 20 mA | the same | 3 |
| DP83TC812 (`U851`) | TRD_P, TRD_M | | **4 V** | TI SNLS654D, July 2026 | 17 |
| TPS25751D (`U12`) | LDO_3V3, ADCIN1, ADCIN2 | | 4 V. LDO_3V3: "do not apply voltage" | TI SLVSH93A, March 2024 | 7 |
| | LDO_1V5 | | 2 V | the same | 7 |
| | PP5V | | 6 V | the same | 7 |
| | I2Cc and I2Ct pins | | 4 V | the same | 7 |
| MSPM0L1306 (`U36`) | VCORE | | "do not supply any voltage" | TI SLASEX0D, January 2024 | 17 |
| ESDS312 (`D52`, `D59`) | IO1, IO2 | 3.6 V standoff | clamp | TI SLVSEG9C, February 2024 | 5 |
| STM32G0B1 (`U37`) | VDD, VDDIO2, VBAT | | 4.0 V | ST DS13560 Rev 6, February 2026 | 66 |
| ISM330DHCX (`U701`) | Vdd, Vdd_IO | 3.6 V | 4.8 V | ST DS13012 Rev 7, November 2020 | 16; "use" 13 |
| USB2514B (`U30`) | VDD33, VDDA33 | 3.6 V | 4.6 V | Microchip DS00001692E | 39 |
| | any I/O pin, so VBUS_DET too | | 5.5 V | the same | 39 |
| 24LC512 (`U13`) | VCC | | 6.5 V | Microchip DS21754M | 2 |
| 24AA02 (`U703`) | VCC | | 6.5 V | Microchip DS21709J | 2 |
| ECS-2016MV (`Y37`) | VDD | 3.6 V | **not given** | ECS, "Rev. 2025" | 1 |
| SMC30J13A (`D39`, `D47`, `D64`) | K to A | 13 V standoff | clamp: 21.5 V at 140 A | ST DS8598 Rev 8, January 2024 | 3 |
| BZT52C4V7 (`D45`, `D50`, `D56`) | K to A | leakage at 2 V | 4.4 to 5.0 V at 5 mA | Diodes DS18004 Rev. 38 | 2 |
| BZT52C5V1 (`D31`, `D37`, `D38`, `D62`, `D63`, `D65`) | K to A | leakage at 2 V | 4.8 to 5.4 V at 5 mA | the same | 2 |
| B5819W (`D18`, `D32`) | K to A | | 40 V | Diodes DS30217 Rev. 23 | 2 |
| STPS3L60U (`D44`, `D54`) | K to A | | 60 V | ST DS2134 Rev 7, January 2020 | 2 |
| 1N4148W (`D41`, `D53`) | K to A | | 100 V | Diodes DS30086 Rev. 32 | 2 |
| BAV70 (`D22`, `D23`, `D46`, `D55`) | K to each A | | 100 V | onsemi BAV70LT1/D Rev. 15, September 2026 | 1 |
| BAV99 (`D26`) | each diode | | 100 V (Diodes' own BAV99: 75 V, DS12007 Rev. 30) | onsemi BAV99LT1/D Rev. 14, September 2026 | 1 |
| BAV199 (`D35`, `D51`) | each diode | | 70 V | onsemi BAV199LT1/D Rev. 13, September 2026 | 1 |
| BAT54S (`D34`, `D43`) | each diode | | 30 V | onsemi BAT54SLT1/D Rev. 18, May 2021 | 1 |
| BSS84 (`Q40`, `Q51`, `Q54`, `Q70`) | D to S / G to S | | 50 V / 20 V | onsemi BSS84LT1/D Rev. 14, April 2024; Diodes DS30149 Rev. 27, the same | 1; 2 |
| DMG2305UX (`Q69`) | D to S / G to S | | 20 V / 8 V | Diodes DS36196 Rev. 8 | 2 |
| DMN3730U (`Q68`) | D to S / G to S | | 30 V / 8 V | Diodes DS35308 Rev. 3 | 2 |
| MMBTA92 (`Q48`, `Q61`, `Q63`) | C to E / E to B | | 300 V / 5 V | onsemi MMBTA92LT1/D Rev. 13, November 2026. **Not Diodes' part of the same name: 160 V** (DS30061 Rev. 15) | 1 |
| USB4105 (`J11`) | contacts | | 48 V DC | GCT USB4105 product specification, Rev A3, 27 February 2023 | 2 |

**What it changes, not decided:**
- **`U851`'s line pins take 4 V.** I wrote 6.5 V for a jolt of 48 V on the neck's Ethernet pair, behind 100 nF and `D52`. `D52` clamps higher than 4 V, so this chip may die. The Ethernet is on no stop path. The clamp voltage at the real current is open.
- **`Q48`, `Q61`, `Q63` need onsemi's part.** The part list has to name MMBTA92LT1G.

## The sheet gives no number

- LM5069 (`U32`) TIMER and PWR (TI SNVS452G, page 4). LM5145 (`U3`) HO and LO, only the supplies they come from (TI SNVSAI4B, page 6).
- TPS25947 and TPS25983 dVdt, see above.

## Not read

| Part | Why |
|---|---|
| MAX9296A (`U810`), MAX98357A (`U21`, `U22`) | analog.com refuses automatic downloads |
| LTR-303ALS (`U702`) | Lite-On's site refuses |
| 5.0SMDJ54A (`D27`, `D28`) | Littelfuse refuses |
| BAV21W (`D24`, `D29`, `D42`), SS1H10 (`D30`) | the makers' links gave a web page and no sheet |
| LAN7801 (`U850`): VBUS_DET, VDD25_REG_OUT, VDD12_SW_OUT, VDD12_SW_FB | sheet is here again (DS00002123H, copy at RS), these four not read out yet |
| TPS22810 (`U20`): QOD | not in the table of maximum ratings |
| Molex 43045-1200 (`J800`), JST `J30`, TE M.2 and module sockets, U.FL (`J810`, `J811`) | Molex refuses; the others not tried or waiting for TE's drawings |
| `J1`, `J14`, `J35`, `J60`, light-emitting diodes (`D36`, `D49`, `D58`, `D61`, `D810`), `D20` | no part number chosen |
