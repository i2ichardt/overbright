# Racers in drag races with traffic and in Street X, measured again (#217)

The report (#122): in drag races with traffic the rivals often crash into traffic cars and drive
on the yellow paint between lanes; in Street X the rivals take corners too sharp and crash. The
racer AI changed a lot since (#141, #304, the first drag's fixes in [first-drag.md](first-drag.md)),
so both were measured again in both games, many runs each, and compared by medians and ranges.

**Result.** Drag with traffic: no real difference (no traffic hits on our side, a few native
touches; nobody totaled; lane keeping, pace and finish the same within the spread). Street X: the
rivals hit walls as often as the original's (the reported "too sharp" corners do not show), but
**they bump into each other about four times as often** (median 15 against 3.5 car contacts per
race, ranges 7–24 against 2–8, not overlapping), take AvoidAvoidable about twice as often and lap
about 2 % slower. The launch is not the cause (it matches frame by frame); the first observed
divergence is that our rivals take AvoidAvoidable against each other at the start about half a
second before the original's do. Its cause is **open** (see "Street X: where it starts"); no
simulation change was made.

## Method

Both games through the traffic harness ([traffic-harness.md](../../traffic-harness.md)): Quick
Race from the stage-1 harness save's main menu, 3 opponents, the player's stock Peugeot 206.

| | Drag | Street X |
|---|---|---|
| Event | Bayview Bridge drag (4201), traffic Maximum (3) | Industrial Park Track 2 (4602), 10 laps, Easy, no traffic in either game |
| Player | the drag bot (shifts, lane taps round traffic) | throttle only |
| Length | 50 s from the green | 200 s from the green (the original's results screen changes its frame limiter, so a finished race fails the frame guard) |
| This game | 16 seeds (`--scen qr:drag`) | 12 seeds (`--scen qr:streetx`, `TRAFH_TRACK_ID=4602`) |
| Original | 6 valid boots | 8 valid boots (the measurement was paused for a release run before 10) |

The original ran under Wine on DXVK with every frame 1/60 s of game time (the parity cave), its
frame guard checked per boot; boots that failed it or whose menu keys missed (checked by the
race type 0x89E7B0 = 1 for Street X and the track's place) were dropped. This game ran headless
at the same 1/60 s world tick. The rival statistics come from `tools/parity/racerstats.py` (rows
thinned to one per 0.2 s per rival, so the original's poll of 5–12 samples a second and ours of
30 count alike) and `trafh.py stats` (rate-independent touches with traffic, off-lane share).

A per-frame comparison of the Street X start used the parity harness with a new scenario,
`tools/parity/scenarios/streetx_qr.toml` (same save, menus and grid; the rivals forced to the
original's models). Its menu taps need the DXVK frame cap (`DXVK_CONFIG="d3d9.maxFrameRate =
60"` in the environment); without it a tap moves the mode list several places (it landed on
Free Run).

## Drag with traffic: the same

| per race | ours (16) | original (6) |
|---|---|---|
| rival touches with traffic (rate-independent) | 0 [0–0] | 0.5 [0–2] |
| rivals totaled | 0 | 0 |
| moving samples > 1 m off a lane centre ("the yellow paint") | 0.042 [0.020–0.056] | 0.035 [0.020–0.062] |
| road fraction at 30 s | 0.606 [0.563–0.637] | 0.630 [0.606–0.667] |
| rival finish (race clock, s) | 42.1 [40.4–44.7] | 41.0 [39.8–42.1] |
| same-way passes of traffic | 2.6 [1–8] | 3.7 [1–7] |

(mean [range]; `docs/evidence/racer-traffic-217/drag-trafh-stats.txt`.) Every range overlaps; the
rivals' launch speeds at 1–3 s match model for model (e.g. Peugeot 206 rival 10.7 / 15.1 m/s at
2 / 3 s in both). "Rivals finished" is lower on our side only because our drag bot sometimes ends
the race before the rivals cross (the table stops with the race). The earlier fix (racers sweep
only placed, active traffic, first-drag.md "Open") holds.

## Street X: wall hits alike, car contacts four times as many

| per race (to 200 s) | ours (12) | original (8) |
|---|---|---|
| rival contact episodes with a car (a racer or the player) | **15 [7–24]** | **3.5 [2–8]** |
| rival contact episodes with a wall | 11.5 [5–26] | 10 [6–21] |
| AvoidAvoidable episodes per rival-minute | 3.15 [1.22–5.49] | 1.83 [1.02–2.95] |
| lap time, median (p25–p75) | 24.5 s (23.8–25.2) | 24.0 s (23.2–24.7) |

(median [range]; `racerstats.txt`.) The wall contacts fall on the same hairpin (road fraction
0.6–0.8) in both games at similar counts, so the rivals do not take corners worse than the
original's. The car contacts are mostly rival against rival (ours 17.6 a race, the player 1.4;
the original 2 and 2 in the first runs) and bunch in the first 12 s, when the field is packed.
Our rivals also keep an offset plan far more often: in Pass against a rival 91 % of the samples
have |plan offset| > 0.5 m (the original 16–40 %), in AvoidAvoidable 33 % of the frames in the
parity run (the original 7 %).

## Street X: where it starts

* **The launch matches.** With the same grid and cars the parity run keeps every rival within
  0.1 m for 2 s; speed, gear, rpm, clutch and wheel slip agree frame by frame (MIATA: 10.3 / 10.2
  m/s at 2 s, slip 5.07 / 4.90 at 1 s; `streetx_qr-aistats.txt`). The trafh tables' lower launch
  speeds on our side come from different neighbours and the avoid steering, not from the car.
* **The car set-up matches.** Rival ratings (MIATA 179.8, COROLLA 189.2 …) as the parity flow
  logs them; their body half extents read under Wine (car +0x3C → body +0xE0 / +0xF0: COROLLA
  2.152 × 0.837, 240SX 2.210 × 0.877) equal the hull boxes the racers' entries take since #304;
  Stability Control off on every racer in both (car +0x464 = 1).
* **The code read matches.** AvoidAvoidable's proposal 0x42BA20 (sweep 0x428CE0 → 0x4275E0 over
  3 s, priority 300, no start hold in the road chooser 0x42D0F0 at 0x42D22F), its done test
  0x42BA80 (a new hit retargets; otherwise done once +0x22C has run since +0x228), the
  willingness 0x408280 (accept when the draw is under the row's +0x530, a refusal remembered 1 s
  in +0x798 / +0x79C), the pass plan 0x429890 (keep the offset unless |target − offset| < both
  +0x08 + 3 m, 0x783818) and the swept test 0x4275E0 (own speed car +0x430 grown by 0x5EC3B0, the
  other's |v| by 0x60BE40, boxes 0x4040A0 from 0x5EC260 / 0x614850, 1.3 for moving traffic, the
  step to whichever car reaches its point first) agree with the clone's port step by step
  (verified against the disassembly and the decompile).
* **The first divergence (observed, two parity runs).** Our rivals take AvoidAvoidable against
  each other at frames 15–32 (run 1: 30 / 15 / 32; run 2: 17 / 18 / 19), the original's at
  32–49 (run 1: 46 / 47 / 32; run 2: 49 / – / 44), on the same objects (the neighbour on the grid
  row) and on the same think residues (frames mod 8). The original recorded **no refusal**
  (controller +0x798 stayed 0 through frame 60, new parity fields `ai_refused` / `ai_refused_t`),
  so at those earlier thinks its sweep found nothing to avoid where ours found the neighbour.
  The driver paths both sweep exist on both sides (14–15 points from frame 4). What makes our
  sweep hit earlier is **open**: the remaining inputs not compared are the path points
  themselves (car +0x30 → +0x10, the driver's path the sweep takes for both racers) and the
  first-point choice 0x404EF0. Its first argument (the speed) is unused (**verified**, the
  decompile), but it keeps its answer per path for the world tick: the index at path +0x1B4,
  the tick 0x865188 at +0x1B8, recomputed only on a new tick. An index taken earlier in the tick
  stays when the path is rebuilt later in the same tick; the clone recomputes it on every call.
  Whether that changes the start's sweeps is **open** (not measured).
* From there the fields diverge: more avoid and offset plans, the pack rubs, about 2 % slower laps.

## What is open

* Why our rivals' sweep finds a grid neighbour about half a second earlier than the original's
  (above). Next step: read the driver paths of two neighbouring rivals per frame under Wine at
  the start (car +0x30 → +0x10 count, points at +0x10 + 0x10·k, and the cached first index
  +0x1B4 / tick +0x1B8) against the clone's.
* The Street X measurement has 8 native boots, not 10 (a release run's quiet-machine pause);
  the car-contact ranges do not overlap, so the difference stands.

## Tools added

* `trafh_native.py`: Street X and drift Quick Races (no Traffic Level row; Street X refused
  unless 0x89E7B0 = 1), the racers' car pointers once (`# ptrs`).
* `traffic_harness`: `TRAFH_TRACK_ID` (a Quick Race track by id, opened if locked), `TRAFH_SAVE`
  (a native save as the profile), `# rival` lines (model, rating, class, mass, upgrade state,
  hull half box).
* `racerstats.py`; the parity scenario `streetx_qr.toml`; parity fields `ai_refused`,
  `ai_refused_t` (controller +0x798 / +0x79C).
