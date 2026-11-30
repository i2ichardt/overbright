# Racers in drag races with traffic and in Street X, measured again (#217)

The report (#122): in drag races with traffic the rivals often crash into traffic cars and drive
on the yellow paint between lanes; in Street X the rivals take corners too sharp and crash. The
racer AI changed a lot since (#141, #304, the first drag's fixes in [first-drag.md](first-drag.md)),
so both were measured again in both games, many runs each, and compared by medians and ranges.

**Result.** Drag with traffic: no real difference (no traffic hits on our side, a few native
touches; nobody totaled; lane keeping, pace and finish the same within the spread). Street X: the
rivals hit walls as often as the original's (the reported "too sharp" corners do not show), but
**they bump into each other about five times as often** (median 16 against 3 car contacts per
race; in contact seconds about twice as long, 15 against 7 a race), take AvoidAvoidable about
twice as often and lap about 2.5 % slower. The first divergence at the start was traced and
fixed: a racer's path planned afresh started at the first walk point past the car's distance,
the original's at the point after the one its own road entry is filed at (0x41D530, entry +0x28
+ 1), so our grid rivals had a path point beside them and their first sweeps met the grid
neighbour half a second early. The start now matches the original frame for frame (two parity
boots), avoid episodes dropped from 3.15 to 2.39 per rival-minute, but the contacts did not
change: they were short, light touches repeated every few seconds while the original's rivals
lean on each other for seconds at a time. Their cause was then traced and fixed (see "Street X:
the contacts"): the driver's pinned steering (0x421030) turns by the sign of 0x591FD0's first
output, which is not the distance right of the way of travel but a heading-dependent mix of
the point's offsets, so on this track's start straight two rivals in contact steer into each
other; the clone steered them apart. With the literal port the first minute of a race has
4.5 [2–18] car contacts against the original's 2.5 [0–19] (before 11.5 [4–20]); over the
whole 200 s 10 [4–18] against 3 [2–7] (before 16), so a gap later in the race is still **open**.
The launch divergence (rivals that leave the rev limiter at the green in another phase) was
traced from the start scene's first frame and fixed (see "The launch: traced"): the harness drew
the start scene per boot in each game (the countdown's length and tick phase then differ), the
original scores a fitted upgrade preset on the race-tuned car (so its Street X COROLLA rival has
a weaker engine than ours had), and its countdown goes green on the tick an update starts from
(ours one update early when the phase fell so). With the same scene the rivals' engines, pedals,
limiter and clutch now agree frame for frame from the countdown's first update through the green. The
target speed's difference was the harness's unequal skill rows plus a real one, fixed: in Street X
the original takes the route speed without the jitter and the row's +0x540 ("The target speed").
The traffic's look-ahead (0x402CC0) reads 0x591FD0's outputs as literally as the pinned
steering; observed per call under Wine and ported ("The traffic look-ahead").
The creep after the green was traced to two more differences and fixed: the racers' route
smoothing started the list's first Hermite run on the travel direction where the original takes
the way back (the grid's line up to 0.107 m off), and the driver read the forward axis' fine angle
where the original reads the car's 16-bit heading, a coarse table arctangent (the launch's slip
test then cut the gas frames early). The rivals now launch frame for frame through 12 s. The wall
contacts are native: 12.5 a race against the original's 12.5 in ten new boots (12.0 over 30), the
earlier 13.5 against 8.5 the original's spread between samples ("The creep after the green and the
walls").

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
only placed, active traffic, first-drag.md "Open") holds. After the Street X path fix below the 16
seeds give the same table to the last digit (a drag race's rivals drive the lane path, which
the fix does not touch).

## Street X: wall hits alike, car contacts five times as many

| per race (to 200 s) | ours before (12) | ours after (12) | original (10) |
|---|---|---|---|
| rival contact episodes with a car (a racer or the player) | **15 [7–24]** | **16 [5–26]** | **3 [2–7]** |
| rival car contact seconds | 12.6 [7.2–22.8] | 15.1 [6.3–26.5] | 7.3 [2.5–17.0] |
| rival contact episodes with a wall | 11.5 [5–26] | 9.5 [6–18] | 12.5 [4–25] |
| AvoidAvoidable episodes per rival-minute | 3.15 [1.22–5.49] | 2.39 [1.12–4.67] | 1.17 [0.30–2.44] |
| lap time, median (p25–p75) | 24.5 s (23.8–25.2) | 24.4 s (23.8–25.2) | 23.8 s (23.0–24.3) |

"Before" is the clone before the path fix below, "after" with it; the original's 10 boots are new
(all with a valid frame guard; the first measurement's 8 gave 3.5 [2–8] car contacts, 1.83
avoid episodes a minute). Median [range]; `racerstats-after.txt`, the first measurement
`racerstats.txt`. The wall contacts fall on the same hairpin (road fraction 0.6–0.8) in both games at similar counts, so the rivals do not take corners worse than the
original's. The car contacts are mostly rival against rival (ours 17.6 a race, the player 1.4;
the original 2 and 2 in the first runs) and bunch in the first 12 s, when the field is packed.
Our rivals also keep an offset plan far more often: in Pass against a rival 91 % of the samples
have |plan offset| > 0.5 m (the original 16–40 %), in AvoidAvoidable 33 % of the frames in the
parity run (the original 7 %).

## Street X: where it starts

* **The launch matches for most cars.** With the same grid and cars the parity runs keep the
  rivals within 0.1 m for 2 s; speed, gear, rpm, clutch and wheel slip agree frame by frame
  (MIATA: 10.3 / 10.2 m/s at 2 s, slip 5.07 / 4.90 at 1 s; `streetx_qr-aistats.txt`; 240SX and
  FOCUS alike). The COROLLA rivals (the only upgraded model in these boots, upgrade state
  0.99 / 0.34 / 0.45 / 0.6) do not: 0.5 m/s faster at 1.7 s, 2.5–2.9 m ahead at 4 s, in both
  boots (`streetx_qr-parity-report-after.txt`). Their engine leaves the limiter one frame early
  at the green (frame 0: limiter cut 1 against 0, 776.8 against 779.2 rad/s) and their rear
  wheel loads take the clutch's bite one frame late and stay about 0.09 high (frame 11: the
  original's move to the front, ours at frame 12); their wheels then spin down later and the
  car pulls ahead from the wheel lock at 1.4 s. **Open** (a physics divergence, not traced).
  The trafh tables' launch speeds (ours 9.5 m/s at 2 s, the original's 11.5) disagree with the
  parity runs for the same cars, so they are taken as a difference of the tables' time base,
  not of the cars (**inferred**).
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
* **The first divergence and its cause (observed, traced, fixed).** Before the fix our rivals
  took AvoidAvoidable against each other at frames 15–36 (three boots: 30 / 15 / 32, 17 / 18 /
  19, 18 / 19 / 36), the original's at 32–100 (46 / 47 / 32, 49 / – / 44, 50 / 51 / 100), on the
  same objects (the neighbour on the grid row) and with no refusal on the original's side
  (controller +0x798 stayed 0), so its sweeps found nothing where ours found the neighbour. The
  driver paths, read per frame under Wine (new parity fields `ai_pt0`…`ai_pt5`, car +0x30 →
  +0x20 + 0x10·k, and `ai_pfirst` / `ai_pfirst_t`, path +0x1B4 / +0x1B8), differ from the first
  frame: a rival 0.06 m short of the walk point at (−337.5, −183.6) kept it as its path's first
  point in the clone (15 points), the original's path starts at the next one (−345.6, −184.2;
  14 points); one 0.9 m short and 2 m to the side likewise; one 5.4 m short keeps it in both.
  0x41D530 with an empty path starts at the walk point after the car's own road entry's +0x28
  (0x41D568..0x41D593), which is 0x419C10's nearest walk point (formats/ai.md "Where the path
  starts"; the traffic's port already did this), with the offset at the entry's own (0x60BFB0,
  entry +0x14); the racers' `RacerRoute::line_path` started at the first point past the car's
  distance instead. With the point beside the car, 0x404EF0 took it as the first point ahead and
  the swept box stepped sideways towards the neighbour. Fixed: the paths agree to 0.1 m and the
  AvoidAvoidable onsets frame for frame in both parity boots after the fix (50 / 51 / 100 and
  34 / 35 / 36 in both games; `streetx_qr-start-paths.txt`).
* **0x404EF0's cache as the cause is refuted.** It keeps its answer per path for the world tick
  (index +0x1B4, tick 0x865188 at +0x1B8), but every caller passes the car's own +0x60 / +0x70
  (a road object's +0x0C / +0x10 point there, 0x60BD00 from 0x5FBA4E), every change of a path
  clears the tick (0x404CD0, 0x405120, 0x40F7A0, 0x41D160, 0x420B40), copies carry it with the
  points (0x403FC0, 0x401D40), and in the world update 0x609CF0 every controller thinks
  (0x609F1E / 0x609F5E / 0x609F9D) and every driver runs (0x609FD2) before any car moves (the
  cars' frames 0x60A027, collision 0x60A06B). So a kept answer always equals a fresh one;
  observed: `ai_pfirst` is the same in both games (13 standing, the last point of a path facing
  −x, 0 once rolling). The speed argument is unused (both thresholds 0x7837C4 / 0x7837C8 are 0).
  Not ported (no effect).
* From there the fields diverge: more avoid and offset plans, the pack rubs, about 2.5 % slower
  laps.

## Street X: the contacts

The path fix did not move the contact counts (15 → 16, contact seconds 12.6 → 15.1; the original 3
and 7.3). What differed was their shape (`racerstats-after.txt`, all runs): ours short and light
— a median episode of 0.87 s with summed pushes (record +0x60) of 7.8, two thirds of them
followed by another with the same pair within 3 s — the original's long and hard, 1.95 s and
29.9, almost never repeated (2 of 10). Both start mostly while the rival runs AvoidAvoidable
against the car it touches (ours 74 %, the original's 69 %). In the first 12 s neither game
reacts to a contact through the actions: the racers (numbers 100–102, car +0x0A, read under
Wine) are in the start hold (0x5EF000) and the track's start kind is 2 (track record +0xF6,
read under Wine), so IJustGotHit is not proposed (0x403320) and AvoidAvoidable makes no plan
(0x42F330), in both games alike.

**The divergence (observed, traced, fixed).** Two parity boots of `streetx_qr` with every car's
contact records per frame (`streetx_qr-pinned-frames.txt`): the COROLLA and the 240SX meet side
by side at frame 207 in the original, 211 in the clone (the COROLLA launch, below), 1.6 m apart,
heading about −155°. 0.6 s later (frames 246 / 249) both games enter the driver's pinned branch
(0x421778..0x4218AF: the first record made over 0.6 s ago and pushed in the last 0.1 s, a car
under 60 mph): the steering ramps by the lock curve, mirrored between the two cars. The
original's COROLLA steers left into the 240SX on its left and the 240SX right into the COROLLA,
to full lock: the pair stays in contact (one record, 2.15 s) until the 240SX spins out across
the COROLLA's nose. The clone steered both the other way, the pair parted after 0.95 s and closed
again (three records in the same time): the repeated light touches. The branch turns left when
0x591FD0's first output for the record's point is above 0. 0x591DF0 builds the travel matrix
with the rows right (u.y, −u.x), u and up (orthonormalised by 0x5BB0E0); 0x591FD0 transposes it
twice (0x43C9D0 into a copy, then in place) and multiplies the point as a row vector (0x441000),
so it returns (r.x·u.y + r.y·u.x, r.y·u.y − r.x·u.x), i.e. a·sin 2θ + l·cos 2θ for a point a ahead
and l left at travel angle θ (**verified**, disassembly and decompile of all five). The clone
took the two outputs as right and ahead. Ported literally (`driver::travel_frame`, also read by
`contact_side`, 0x402A40, which calls the same function): after the fix both boots show the
original's ramp, direction and spin-out frame for frame, 3–4 frames late
(`streetx_qr-pinned-frames.txt`).

| per race | ours before (12) | ours after (16) | original |
|---|---|---|---|
| car contact episodes, first 60 s | 11.5 [4–20] | **4.5 [2–18]** | **2.5 [0–19]** (8 new boots) |
| car contact seconds, first 60 s | 12.7 [3.5–23.0] | 8.0 [3.4–18.2] | 13.1 [0.0–25.1] |
| wall contact episodes, first 60 s | 4.0 [0–9] | 6.5 [1–10] | 5.5 [2–8] |
| car contact episodes, 200 s | 16 [5–26] | **10 [4–18]** | **3 [2–7]** (the 10 boots above) |
| wall contact episodes, 200 s | 9.5 [6–18] | 14 [4–28] | 12.5 [4–25] |
| AvoidAvoidable episodes per rival-minute, 200 s | 2.39 [1.12–4.67] | 2.49 [0.61–4.37] | 1.17 [0.30–2.44] |
| episodes within 3 s of the rival's previous one, 200 s | 95 of 183 | 61 of 164 | – |

(`racerstats-pinned.txt`; lap times unchanged, 24.4 s.) The drag with traffic gives the same
rival table as before to the last digit (16 seeds); the traffic statistics move by at most 0.002
(a traffic driver's contacts take the same frame).

## The traffic look-ahead

AI_BoxAhead (0x402CC0, called by 0x402ED0 at 0x402FF7 for every object in a traffic car's side
window) puts the object through the same 0x591FD0 on the car's travel frame (0x591DF0 on car
+0x40, 0x402D85) and reads its two outputs as they come: the first (`x`) against the boxes'
width, the second (`y`) as the distance (0x402D8A..0x402DF4: `y` ≥ 0, |`x`| ≤ (1 − cos²Δ)·half x +
cos²Δ·half y of the object + the car's half width, then `y` less both half lengths). With the
frame transposed twice that is not across and ahead: a car driving along ±x sees nothing ahead
of it through this test, one along ±y sees the true distance, one on a diagonal reads the
lateral offset as the distance. The clone computed the true distances.

**Observed** under Wine: a log of every call (`lookaheadlog.py`, the two call sites hooked,
`PARITY_LOOKAHEAD_LOG=1`; free roam from the stage-1 save, the player standing, 120 s): 2133
calls, the outputs equal the literal reading in all 2133 (largest error 0.0006 m) and the old
reading (distance right, ahead) in none; the logged distance equals the literal port's in 2133,
the old reading's in 1457; the original found a box hit in 199 calls where the old reading
finds 646. cos²Δ from the two forward vectors equals the logged 0x43E6D0 / Cos16 one (largest
error 0.0002) and the closing time (relative velocity along the car's, 0x402DF6..) equals the
logged time in all 692 calls that have one (`lookahead-check.txt`). Ported:
`traffic::avoid::box_ahead` now takes `driver::travel_outputs` (the same function 0x421030 and
0x402A40 read); the car's backing-up test is the forward speed's sign (0x591DF0 at +0x3EC of
car +0x40 = car +0x42C: verified, no longer inferred). Test:
`ai::traffic::tests::look_ahead_reads_the_travel_frame_literally` (three logged calls,
one where the old reading would see a car 15 m ahead that the original does not).

A frame-for-frame comparison of the traffic itself is not possible: each game places and
picks its traffic from its own generator (traffic-harness.md), so the traffic counts below are
compared as statistics. The parity cave's per-frame record faulted the original at 0x782C53
(reading a float as a pointer) in every boot with the full field set here, as in the
traffic-in-race parity; the log run records only position, velocity and forward vector.

## The target speed

The +0.2…+0.6 m/s from the first frame had two causes (`streetx_qr` boot, the new fields
compared frame by frame, `streetx_qr-target.txt`):

* **The skill rows** (racer info +0x901, read through the controller's vtable +0x78 = 0x402580 →
  0x610520): a Quick Race draws them per boot in each game, and the parity harness forced the
  original's cars but not its rows (boot 1: the original's rows 2 / 0 / 1, the clone's 0 / 1 / 2).
  A harness difference, not the game's. New field `ai_row` (car +0x14 → +0x901); `parity.py`
  hands the original's rows to the clone (`NFSU2_BENCH_RIVAL_ROWS`). With them the jitter draws
  (controller +0x704) are equal to the last digit (−22.392 / 5.268 / −5.094), so the world
  generator and the draw order agree.
* **Street X** (verified, the disassembly of 0x41C5E0): with Race_IsStreetX (0x401930) true the
  speed is 0x411DD0's route speed at the car's own distance **without** the jitter (0x41C7BA
  jumps past 0x41C83D, the only place that adds +0x704; the jitter is still drawn at
  0x41C6E0..0x41C731), times the row's **+0x540** (0x41C7DB), not +0x538. The clone added the
  jitter and took +0x538 in every race. Here the original uses 0x419BC0's distance (the
  planner's entry count +0x04 reads 0 at the target speed, `ai_plan_has`, `ai_ent_k` −1).
  Ported (`SpeedTarget::update_street_x`). With the original's rows the rivals' target speed then
  matches from frame 1: 23.970 / 23.982, 22.719 / 22.716, 23.258 / 23.254 (original / clone), and
  within 0.04 m/s through 2 s. With the same rows the old reading (+0x538, the jitter) gives
  the COROLLA 0.78 × 33.0 = 25.7 (the route speed at the jittered distance) against 23.97.
  Test: `ai::route::tests::street_x_speed_skips_the_jitter_and_takes_its_own_factor`.

## The launch: where it starts

A new scenario `streetx_qr_cd` records from the countdown's first frame (race status 3; the
same boot's rows and cars handed over). The engines differ there already, before any target
speed, path or contact (`streetx_qr-countdown.txt`):

* At frame 0 the clone's engines are about one integration step ahead: 9.18 / 8.64 / 9.95 rad/s
  above the original's (CORSA / PEUGOT106 / FOCUS) against the clone's next steps of 9.18 / 8.59 /
  9.73; the pedal (engine +0x78) and the shift power (+0x80) read 1 in both from frame 0. So
  the original's engines start revving about a frame later in the countdown, **inferred** (its
  frames before the countdown were not recorded: not traced to an address).
* The steps themselves are larger in the clone by a constant factor per car through the
  countdown's first frames: CORSA × 1.033, PEUGOT106 × 1.026, FOCUS × 1.009, with the same pedal
  and shift power frame by frame and the same three-frame pattern of steps. A factor on the
  rivals' engine torque or inertia (the torque curve × engine +0x90, the catch-up; the upgrade
  state) is the suspect; **open**. New field `eng_cu` (engine +0x90) for the next comparison.
* From these the limiter phase at the green differs (frame 0 of `streetx_qr`: limiter cut 1
  against 0) and the first contact comes some frames late.

The original's start-scene frames (where the pedal is set) are needed to pin the first point; a
Quick Race held at the start scene (race status 2) was refused by the harness's input check
(the throttle handler is not yet the player car's input in the scene), so that capture is
left for the next round.

## The launch: traced

The harness now records the start scene (`streetx_qr_scene`, `arm = "scene"`; the original's
scene handed to the clone; docs/developing/parity-harness.md). Why the input check refused the
scene: in the start scene the throttle event 0x91 has no handler registered and the player's
input object (car +0x30) still reads car 0 at +0x2A8; another input object takes the keys from
the countdown on (observed: `throttle_self` unregistered in the scene, a new object bound at the
first status-3 record). The keys are now bound there, with the same check, while the record runs
in lockstep from the scene's first frame. Two boots (IntroNis12 and IntroNis13), frame by frame
(`streetx_qr-scene.txt`):

* **The engines in the scene.** The original's rival drivetrains read 0 (rpm, pedal, clutch,
  shift state) through the whole scene and start in the countdown's first update, from idle
  plus one step; ours idle through the scene and step in the same update. From there the
  MIATA's and the 240SX's engines agree to five digits. The countdown's "one step ahead" and the
  per-car factors of the last round (× 1.009 … 1.033) were the harness: each game had drawn its
  own start scene (0x436840), so the countdown began in another phase of the 30 / 29 / 31 tick
  pattern (a 31-tick step is 1.033 × a 30-tick one) and lasted another length. New field
  `intro_nis` (0x827E90, the scene manager's pick; 0x57FAB1 → 0x437160 writes 0x436840's hash to
  its +8); `parity.py` hands it over (`NFSU2_INTRO_NIS`).
* **The upgraded rival (traced, fixed).** The COROLLA still revved 6.4 % faster: torque curve
  0.109 against 0.103 at idle (×1.212 against ×1.140 of stock), the inertia equal. The racer
  infos (+0x350) show the original fitted the COROLLA's 175.9 preset (parts 0x10, 0x12, 0x1E,
  0x26, 0x30, 0x32), the clone the 189.2 one. 0x5B7580 → 0x5B6AE0 fits the preset nearest the
  human's rating, then once more at rating + 150 × (human score − 0x5B54A0 of the fitted car);
  0x5B4DD0 there ends with the race's tune (Street X 0x5A77D0) and 0x5B54A0 reads the tuned block,
  and the human's block is tuned the same way (read under Wine: the player's racer info +0x50
  holds the Street X grip and +0x270). The clone scored both on the untuned records. Ported
  (`ai::route::fitted_score`, the race mode passed through `match_to_human` /
  `fit_performance`): the clone now fits 175.9 and the COROLLA's engine agrees to five digits.
  Test: `ai::route::tests::the_quick_race_match_scores_the_race_tuned_cars`.
* **The green (traced, fixed).** 0x5EEA50 gives the light from the race status's start +0x08
  (new field `cd_start`: the world tick 0x865188 of the first status-3 record) and step +0x0C:
  green once (tick − start) · 0.00025 reaches three steps, read on the tick an update starts
  from (boot 2: the update starting at 2.834 s after the start goes green, the one ending there
  does not). The clone went green when the scene's frame passed its green mark, one update early
  in boot 1 (the clutch released a frame before the original's). Ported
  (`shop_scene::countdown_light`, the scene's countdown on the world tick from the update that
  passes the cut; the racers' green release in the update the light turns): status 3 → 4 on the
  same record in both boots, and pedals, brake, clutch and limiter agree through the green.
  Test: `shop_scene::tests::the_countdown_goes_green_from_the_tick_an_update_starts_at`.
* **The player.** The green applies to every racer in the original, the player included, so the
  player's launch moves with it the same way (it comes on the original's update now). The
  preset fit concerns AI racers only. In the scene record the player's pedal reaches the engine
  one frame later in the original than the clone's (the keys bound at the countdown; a harness
  input-path difference of the parity runs, as in the drag notes, not a game difference).
* The first difference left in these boots is about 1 s after the green: a rival's wheel creep
  and speed (0.06 against 0.03 m/s at frame 457 in boot 1, 5.5 against 6.5 m/s at 503), then
  gears and contacts.

Verified by the runs without the fixes (the same native records): the 189.2 preset and its
6 % faster revs, and the green one update early.

## Measured again (the look-ahead and the Street X target speed)

This game before (the master with the pinned steering) and after, the same seeds; the original's
columns are the earlier boots (its code did not change).

| per race | before | after | original |
|---|---|---|---|
| Street X, car contact episodes, 200 s (16 seeds) | 10 [4–18] | **6 [2–15]** | 3 [2–7] (10 boots) |
| Street X, car contact seconds | 13.1 [5.2–23.0] | 10.0 [3.5–16.5] | 7.3 [2.5–17.0] |
| Street X, wall contact episodes | 14 [4–28] | 14 [6–21] | 12.5 [4–25] |
| Street X, AvoidAvoidable per rival-minute | 2.49 [0.61–4.37] | **1.88 [0.41–3.86]** | 1.17 [0.30–2.44] |
| Street X, lap time median (p25–p75) | 24.4 s (23.8–25.2) | 24.2 s (23.3–24.8) | 23.8 s (23.0–24.3) |
| Quick Race circuit 4001, rival–traffic touches, 120 s (32 seeds, mean) | 5.38 [0–20] | 4.88 [0–10] | 2.90 [0–8] (9 boots, #252) |
| … same-way / oncoming | 4.06 / 1.31 | 3.88 / 1.00 | – |
| … traffic speed p50 (m/s) / standing share | 17.3 / 0.044 | 17.1 / 0.051 | 15.3 / 0.062 |
| drag with traffic, the rivals' table (16 seeds) | | the same to the last digit | |

(`racerstats-lookahead.txt`, `circuit4001-trafh-stats.txt`, `drag-trafh-stats-lookahead.txt`.)
The Street X contacts and avoid episodes move most of the way to the original's (the rivals'
target speeds now differ by their rows' +0x540 only, and no jitter spreads them), the launch
speeds at 1–3 s are unchanged (the launch is open, above). The circuit's touches with traffic
fall a little and the traffic drives a little slower and stands a little more, towards the
original's, but stay above it within a wide spread: the look-ahead was not the main cause.
In the drag the traffic statistics move by at most 0.04 (traffic speed p10, standing braking),
the rivals' not at all.

## Measured again (the launch)

This game before (master) and after, the same seeds; the original in 10 new boots (its code is
unchanged; fixed 1/60 s frames, every boot's frame guard checked; drag: 10 new boots)
(`racerstats-launch.txt`, `drag-trafh-stats-launch.txt`):

| per race | before (16) | after (16) | original (10) |
|---|---|---|---|
| Street X, car contact episodes, 200 s | 6 [2–15] | 8.5 [0–16] | **8.5 [2–12]** |
| … first 60 s | 4.5 [0–12] | 5 [0–14] | 6.5 [1–12] |
| Street X, car contact seconds | 10.0 [3.5–16.5] | 10.3 [0.0–19.9] | 11.7 [5.5–28.9] |
| Street X, wall contact episodes | 14 [6–21] | 13.5 [4–21] | 8.5 [4–17] |
| Street X, AvoidAvoidable per rival-minute | 1.88 [0.41–3.86] | 2.13 [0.81–3.05] | 1.88 [0.41–3.96] |
| Street X, lap time median | 24.2 s | 24.1 s | 24.3 s |
| drag with traffic, rival car contacts, 50 s | 0 [0–14] | 0 [0–2] | 0 [0–2] |
| … rival finish time mean | 42.2 s | 42.3 s | 41.2 s |
| … off-lane p90 (m) / lane changes per car-minute | 0.63 / 0.48 | 0.62 / 0.50 | 0.74 / 0.60 |

The Street X field now carries the original's presets (the COROLLAs at 175.9, not 189.2). The car
contacts rise with it, to the original's median in this round's boots; the original's 10 earlier
boots gave 3 [2–7] over the same 200 s, so its spread between rounds is wide and the two sets
together (20 boots) put it at about 3–9 a race. Walls stay above the original's (13.5 against
8.5). The launch speeds of these tables (ours 5.8 / 9.0 / 13.5 m/s at 1 / 2 / 3 s, the original's
6.7 / 13.5 / 16.3) still differ by the tables' time base (the parity runs above agree frame for
frame through the green), as noted earlier (**inferred**). The countdown change does not reach
these tables (they are byte for byte the same with and without the racers' green release on
the light): the harness's races take the countdown without a start scene, which is unchanged.

## The creep after the green and the walls (traced, fixed, measured)

A start-scene boot of `streetx_qr_scene` (DXVK, fixed 1/60 s lockstep, the scene handed over) and a
green-arm boot of `streetx_qr`, both games, frame by frame (`streetx_qr-scene-round4.txt`; the scene
boot started at load 23.5 and ended at 28, which a lockstep record does not depend on):

* **The line beside the grid (traced, fixed).** The rivals' driver paths at the green were 0.025–0.107 m
  off the original's on the first three points, the same per walk point for every car, 0 from the third
  on: the shape of a Hermite run with another start tangent. 0x41A180 takes the start tangent of a run
  that begins at the list's first point from the point's vt+0x20 (0x41A4DF; lanes 0x41A567), the way
  back against its travel (forward 0x40D090 → 0x401AA0: the previous control point's direction
  reversed; backward 0x40D2C0, its own), the end's from vt+0x1C (0x41A6D4), the travel direction. The
  racers' `RacerRoute::smooth` took the travel direction at both ends; the traffic walk's port already
  had it right. Fixed: the points agree to 0.002 m.
* **The heading the driver reads (traced, observed, fixed).** With equal paths, look-ahead points (to
  0.1 mm), places and forward axes, the rivals still steered 5–10 angle units off at the green (8.4045°
  against 8.3771° for the FOCUS). The steering's heading error (0x4054D0) does not take the forward
  axis' angle but the car's 16-bit heading +0x40C, which the full-physics mover's export writes every
  frame as the table arctangent 0x43C570 of the forward axis (0x5A562F..0x5A5645): 32-unit steps, a
  component ratio under 1/256 reading 0. Read under Wine: 32768 / 32544 / 32736 where the fine angle
  is 32800 / 32559 / 32720, each off by the steering's difference. The same field feeds the body slip
  angle (0x59FA20 → 0x591DA0, the velocity through 0x43C570 too) and the aim without a path (0x403AF0).
  That slip angle is the launch's traction test (0x410040: in the first 4 s the slip cap applies only
  past 5°): the clone's FOCUS passed 5° three frames early, its gas was cut from frame 468 instead of
  471 and came back 9 frames late (1.8 against 2.6 m/s at frame 486), the "wheel creep". Fixed
  (`driver::heading16`, `slip_angle`, `drift::slip16`, the aim): the three rivals' gas agrees through
  the 12 s record, their places within 0.2 m at 10 s (before 1.0 m), and the wheels stay straight in
  the countdown as the original's (the fine-angle aim along a coarse heading steered 0.06° there). The
  first difference left is one rival 12 s in, whose forward axis the harness hands over to six digits:
  its heading's 1/256 step falls one frame apart (frame 464).
* **The walls (measured, native).** Ten new boots of the original (each started below load 25, all frame
  guards valid) and this game's 16 seeds before and after (`racerstats-round4.txt`):

| per race (to 200 s) | before (16) | after (16) | original, these 10 | original, 30 boots |
|---|---|---|---|---|
| wall contact episodes | 14.5 [4–21] | **12.5 [5–24]** | **12.5 [7–24]** | 12.0 [4–25] |
| … first 60 s | 4.0 [1–9] | 4.5 [1–9] | 6.0 [3–8] | |
| car contact episodes | 7.0 [0–16] | 6.5 [3–17] | 8.0 [1–14] | 6.0 [1–14] |
| car contact seconds | 11.6 [0.0–19.9] | 9.5 [3.6–17.3] | 10.2 [1.5–19.2] | |
| AvoidAvoidable per rival-minute | 2.29 [0.81–4.88] | 1.98 [0.30–3.25] | 1.57 [0.30–2.74] | |
| lap time, median | 24.2 s | 24.0 s | 23.8 s | |

  The original's three rounds of ten boots gave 12.5, 8.5 and 12.5 wall contacts: the 13.5 against 8.5
  of the last round was the original's spread between samples. Against all 30 boots this game's wall
  contacts are not told apart (Mann-Whitney P(ours > original) = 0.56, p = 0.50; before the fixes 0.58,
  p = 0.36), nor its car contacts (0.63, p = 0.15; before 0.68, p = 0.05). The wall contacts are
  recorded **native**. The launch speeds of these tables now agree as well (ours 5.8 / 9.3 / 14.0 m/s at
  1 / 2 / 3 s, the original's 5.4 / 10.6 / 14.8 in these boots, 6.7 / 13.5 / 16.3 in the last round's:
  the gap noted there as a time base was mostly the original's spread). The drag with traffic's rival
  table moves by one contact in 16 seeds (`racerstats-round4.txt`).

## What is open

* The full-physics heading is ported; the other movers' writers of +0x40C (the MeloMvr 0x5A2D43, the
  TrafficMover 0x408B24, the NIS mover 0x5F88EC) are not compared and keep the forward axis' fine angle.
  The physics' own reader of 0x591DA0 (the wheel hop's calm test, `drive::force`) still takes the fine
  angles.
* 0x43C390's sine and cosine (the aim along +0x40C) are taken exactly, not ported; the angle read back
  agrees on the grid.
* The Quick Race circuit's rival–traffic touches belong to #304 (racers touching same-way traffic,
  [traffic-stops-304.md](traffic-stops-304.md)); the 4.9 against 2.9 in the tables above is from before its fixes.
* The drag lane path (`RacerRoute::lane_path`) still takes the points past the car's distance;
  whether 0x41D530's start rule reaches it there is not traced (the drag numbers are unchanged
  by this fix and match the original's).

## Tools added

* `trafh_native.py`: Street X and drift Quick Races (no Traffic Level row; Street X refused
  unless 0x89E7B0 = 1), the racers' car pointers once (`# ptrs`).
* `traffic_harness`: `TRAFH_TRACK_ID` (a Quick Race track by id, opened if locked), `TRAFH_SAVE`
  (a native save as the profile), `# rival` lines (model, rating, class, mass, upgrade state,
  hull half box).
* `racerstats.py` (with the car contact seconds per run); the parity scenario `streetx_qr.toml`;
  parity fields `ai_refused`, `ai_refused_t` (controller +0x798 / +0x79C), `ai_pt0`…`ai_pt5`,
  `ai_pfirst`, `ai_pfirst_t` (the driver path's points and 0x404EF0's kept index and tick).
* `trafh.py run` no longer stops when a boot is refused before its table (a lost menu key).
* `trafh_native.py` writes the racer numbers (car +0x0A) and the track's start kind (`# hold`).
* Parity fields `ai_jit`, `ai_jit_t`, `ai_ent_k`, `ai_ent0_s`, `ai_ent1_s`, `ai_plan_has` and
  `speed_plain` (the target speed's inputs, 0x41C5E0).
* `lookaheadlog.py` / `lookaheadlog.s`: the original's 0x402CC0 calls logged in the game
  (`PARITY_LOOKAHEAD_LOG=1`, OUT/native-lookahead.tsv: the car, its frame, the object, the box
  halves, 0x591FD0's outputs, distance and time).
* `racerstats-round4.txt` (this round's tables and the rank tests), `streetx_qr-scene-round4.txt`.
* Parity fields `ai_row` (the skill row; `parity.py` hands the original's to the clone in a
  Quick Race) and `eng_cu` (engine +0x90); the clone side of `ai_jit` and of `ai_ent0_s` (its
  route distance); the scenario `streetx_qr_cd`.
* The parity scenario `streetx_qr_scene` (`arm = "scene"` on both sides: the clone flow's scene
  arm, the original's keys bound at the countdown, `bind_at_countdown`); fields `intro_nis`,
  `cd_start`, `cd_step`; `parity.py` hands the original's start scene to the clone.
