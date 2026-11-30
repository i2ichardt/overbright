# Shop menu animations: Back, the performance categories' accept, the parts list's close

The shop menus' transitions compared frame by frame against the original under Wine (60 fps, main-menu
Customize, a fresh profile's 206). Earlier rounds ported the scroll ease, the Car Shop's accept (FORWARD)
and the parts list's opening (ASSLESS): docs/formats/front-end.md, "Shop menu animations". This round
covers what was still different. Tables: [evidence/shop-animations](../../evidence/shop-animations/).

## What the original does (traced)

| Path | Original | Overbright before | Now |
|---|---|---|---|
| Back on the Car Shop (UI_ChooseCustomizeCategory) | 0x55E530: 0x911AB364 plays the Event Handler's FORWARD (0x537C70(package, 0x47FF4E7C, 0xDE6EFF34, 1), unless 0x537D50 finds it playing); 0x543D50 turns the strip's fade by place off (0x51FD20) and the input off (0x52FC00); on FORWARD's 0xE1FDE1D1 (140 package ms) with +0x13C = 0x911AB364 it leaves (0x55BE00). Wine: the strip, title, frame and icons fade over six frames, the car select comes after | left at once | fades, leaves at the end |
| Back on the vinyl layers (UI_ChooseVinylLayer) | 0x56AB10: the same (+0x13C = 0x911AB364, FORWARD, 0x55BE00 on 0xE1FDE1D1). Wine: fade, then the Graphics Shop fades in | at once | fades |
| Back on the rim brands (UI_ChooseRimBrand) | 0x55F090 (0x55F1D0: +0x13C = 0x911AB364, FORWARD; 0x55F243: 0x55BE00 on 0xE1FDE1D1). Not recorded under Wine | at once | fades |
| Back on the performance categories | 0x55C530: outside a career shop (0x83898C ≠ 0) FORWARD, +0x152 = 1, 0x55BE00 on 0xE1FDE1D1; in a career shop the exit question (unchanged). Wine: fade, then the Car Shop | at once | fades (Customize, garage parts) |
| Back on the Graphics Shop (UI_ChoosePaintCategory) | 0x562C60: in a career (0x850078 = 1) and with a setup pending (0x8389C8 not empty) a question; else FORWARD, 0x55BE00 on 0xE1FDE1D1. Wine: fade, then the Car Shop | at once | fades when nothing is pending outside a career |
| Back on the performance package screen | the package's Event Handler answers 0x911AB364 with FORWARD (0x301: unless playing). Wine: fade over the same six frames, then the categories fade in. The screen's own handler is **not traced** | at once | fades, leaves at the end (**observed**, not traced) |
| Accept on the performance categories | 0x55C530 on 0x0C407210: the Event Handler does not answer accept, the code plays FORWARD itself (0x51FD20, 0x537C70(…, FORWARD, 1), +0x150 = 1) and runs the option (0x55BD70) on 0xE1FDE1D1, for any option not locked (+0x22), except the last one in a career shop (0x527710 with 0x850078 = 1, 0x83898C = 0: input masked by 0x53B640 only). Wine: fade, the package screen on the 8th frame | at once | fades, acts at the end |
| Icons under FORWARD | OPTION_MASTER answers 0xAADD0187 with 0xBCBFCC87 but has no such script (keeps its alpha); OPTION_1 has it (alpha 120 → 0 over 100 ms) and the option clones copy their template's scripts, so the icons fade with the rest | the icons stayed at full until the screen changed | fade with the template's answer (`dim_alpha_of` follows the broadcast message to the template's response) |
| Back in a body shop list (UI_GenericParts_Browser) | 0x5664A0's 0x911AB364 case (0x5671DA, +0x1D9 set) → UI_PartsBrowser_LeaveCategory 0x55EF90(1): 0x5385D0 frees the column's clones at once, then plays "ASS" (0x79D7A4, fe_hash 0x9326) on the Event Handler (0x55F032): 0xA301B4A2 to every object, which the column's frame, bar, arrows and handle answer with their own ASS (alpha 150 → 0 over 100 ms); 0x34F8A1DE to the screen at 100 ms (+0xDF = 1). Wine: the dots gone on the first frame, the bar and frame down to nothing over five frames | column gone at once | the column's objects fade over ASS |
| Back on the Body Shop strip in Customize | the browser's FORWARD sends only 0xE1FDE1D1, at 0 ms: no fade (Wine: the Car Shop fades in at once) | at once | unchanged |

0x55EF90(0) (No on the browser's exit question, 0x5665AA) plays MENUFADE instead (already ported). The rim and
neon browsers' own close (0x55FB80 / 0x55FE52) play ASS too; their packages' column objects were not checked:
**open**.

## Frame comparison (60 fps)

* Car Shop Back: native strip luma 1.00, 0.95, 0.95, 0.65, 0.50, 0.34, 0.18 (floor); Overbright 1.00, 0.85,
  0.71, 0.53, 0.36, 0.20, 0.18 (floor). Both reach the empty frame six frames after the first, the native
  one frame later (key-to-present latency of the grab).
* Body Shop list Back: the column bar's luma falls linearly in five frames to its floor in both (native 53.9 →
  38.1, Overbright 44.7 → 22.7, the floor on frame 5 in both).
* Performance categories accept: floor on frame 6 in both; the package screen on frame 8 natively and on frame 7
  in Overbright (the harness acts at FORWARD's end, 116.7 ms; the native grab is one frame late, as above).
* All of it runs on the front end's clock in ms (FORWARD's end on the tick, ASS by the browser's close time
  stepped on the tick): the same curves at 30 / 60 / 120 / 200 fps (`body_shop_list_back_fades_the_column`).

## Open

* The performance package screen's own Back handler (fade and leave observed, the handler not traced).
* After a Back, the next screen's own fade-in (its INIT) under the shot harness starts at the key, not at
  FORWARD's end (shots do not tick); in play it starts at the end.
* In the list's close, the selected slot's backing square shows its green frame in Overbright and dark in the
  original.
