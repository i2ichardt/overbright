# Far traffic: the C body at LOD D

What the original draws for a traffic car past ~110 m (LOD D in the front-end table the traffic uses), and
why the clone's Original graphics showed only the car's lights there.

## Traced (SPEED2.EXE)
- The model builder 0x634810 makes one model per LOD name the part database lists (`<name>_A`…`_D`):
  0x634A65 creates it, 0x634A95 looks the solid up, and when the model's solid (+0xC) is null
  (0x634A9A…0x634A9F) the model is freed and the slot gets the model of the LOD before it
  (0x634AC2: render info +0x17A4 + 4·index, i.e. LOD − 1); at LOD A it stays null (0x634ACD).
  A name of 0xFFFFFFFF ends the list and leaves the slot null.
- Every traffic model (TAXI, PICKUP, BUS, …) lists `_BODY_D` and ships only `_BODY_A`…`_C`, so its LOD D
  slot holds the C body. The front-end draw 0x6162F0 (traffic, 0x6317F5) draws a slot's model at the
  LOD when the slot's LOD A model and the LOD's model are set; the wheels are skipped past C.
- The in-game draw 0x620AF0 (player, racers) skips the block 0x625A91…0x62701E at LOD 3 (0x625A86); that
  block draws the spoiler (render info +0x1928, slot 0xC, 0x625ACB) and the mirrors (+0x1BA8, slot 0x20,
  0x6264A1 / 0x626F9B). So a far racer is its `_BODY_D` alone.

## Observed (the original under Wine, DXVK on the GPU, 1280x960, Quick Race on the first circuit)
- Normal LOD selection: an oncoming traffic car down the road is drawn as a car with its headlights at
  the captured frames.
- The debug LOD 0x802728 written to 3 (every car at LOD D): the traffic cars are drawn with a body (no
  wheels); the player's car shows its low D body without wing, mirrors or plate.

## Clone
- `car::lod_solids` gives a part's missing LOD the model before it; `car::lod_gate` gates slots 0xC and
  0x20 below LOD D. Tests: `a_missing_lod_model_takes_the_one_before`,
  `far_traffic_draws_its_c_body_at_lod_d`, `far_racer_is_its_d_body_alone` (ob-assets) and
  `far_traffic_draws_its_body_in_original_graphics` (game).
- Pictures: `--shot traffic_close` with `TRAFFIC_VIEW=far TRAFFIC_DIST=130 TRAFFIC_HEIGHT=20` at
  1920x1080 and 1280x960: before the fix the Original preset drew no body at the pickup's place, after it
  the pickup's C body; the Ultra preset (which keeps the cars' top LOD while drawn) is byte-identical
  before and after.
