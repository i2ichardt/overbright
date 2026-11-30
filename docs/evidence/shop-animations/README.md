# Shop menu animations: native and Overbright frame sequences

Cited by [docs/notes/front-end/shop-animations.md](../../notes/front-end/shop-animations.md).

* `native-sequences.txt`: the original under Wine (DXVK on a private display, no audio, frame period set to
  1/60, options at maximum), main-menu Customize on a fresh profile with the stock 206, recorded at 60 fps with a
  lossless screen grab while one key was sent. Per path, the frames whose mean luma of the top strip region
  (0,0–1280,330) changed by more than 1 from the frame before (frame number, mean luma, mean difference).
  Paths: Car Shop Back, Body Shop list Back, Performance entry, Performance categories accept, Performance
  package Back, Performance categories Back, vinyl layers Back, Graphics Shop Back.
* `frames.txt`: native against Overbright (`game --shot` with `NFSU2_SHOT_KEYS` and
  `NFSU2_SHOT_AFTER_KEYS_MS` = k × 1000/60) for three paths, mean luma of a region per frame and its ratio to
  the first frame. The native column starts on the frame before its first fade frame (the key's frame is not
  known to the grab: one frame of key-to-present latency).

Raw recordings are kept with the maintainer's private evidence.
