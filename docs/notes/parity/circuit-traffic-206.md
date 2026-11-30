# Circuit traffic against the original, measured again (#206)

Quick Race circuits with traffic at Maximum, both games at the fixed 1/60 s step, after the traffic
look-ahead (0x402CC0 with 0x591FD0) and the racer fixes of #217 and #304. The question: does any traffic
decision on a circuit still differ from the original's (avoidance, jams, stands, touches, density near
the player), and why did a traffic car once circle after a contact instead of recovering.

**Result.** On 4001 every measure lies inside the original's range. On 4014 too, but the original's
traffic leans towards standing more, almost all of it at the first bend after the start (cars stopped
for good after the field passes, and queues behind them); with six boots of the original the ranges
still overlap, so nothing is changed and the bend is left open below. The circling
car (traffic stream 5, 12.6 m/s) is traced: it was the driver's pinned branch (0x421030) steering by the
wrong reading of 0x591FD0, which #217 ported literally; with only that line changed the car recovers
(verified by rebuilding the tree where it was seen with and without the line).

## Method

The traffic harness ([traffic-harness.md](../../traffic-harness.md)): `trafh.py run --scen qr:circuit
--track 1` (4001) and `--track 0` (4014), 120 s from the green, the player on the throttle-only driver,
3 opponents. This game headless, seeds 0–31 per track. The original under Wine on DXVK with every frame
1/60 s of game time, its frame guard checked per boot, the traffic level checked (Maximum); only valid
boots count. Statistics: `trafh.py stats --by-dir` (mean [min–max] over runs; touches rate-independent),
plus three small readers of the same tables for where cars stand and what they wait behind.

## 4001: inside the original's range

| per run (120 s) | this game (32 seeds) | original (8 boots) |
|---|---|---|
| share of traffic samples in Avoid | 0.341 [0.244–0.426] | 0.364 [0.299–0.424] |
| jam share (≥ 3 standing cars within 30 m) | 0.0065 [0–0.118] | 0.0019 [0–0.015] |
| jam episodes / head-on stands | 0.06 / 0 | 0 / 0 |
| share of placed samples standing | 0.051 [0.011–0.425] | 0.020 [0.006–0.037] |
| traffic speed p50 (m/s) | 17.1 [11.8–18.6] | 16.6 [16.1–17.2] |
| cars placed / share within 100 m of the player | 10.8 / 0.246 | 11.3 / 0.251 |
| Avoid episodes on the player per minute | 3.16 [0–5.5] | 2.76 [0.5–5.0] |
| racer–traffic touches (same-way / oncoming) | 4.88 [0–10] (3.88 / 1.00) | 7.12 [2–15] (4.38 / 2.75) |
| traffic stopped for good | 9.77 [2.5–17.5] | 8.77 [2.5–15] |

(`docs/evidence/traffic-206/circuit4001-stats.txt`, with this game before the #217 ports as a third
column.) Every range overlaps. The one high "standing" run of ours (0.425, seed 11) is a run whose
throttle-only player got stuck (0.77 km in 120 s against the usual 3.5), a harness case none of the
original's runs has; without it ours is 0.039 [0.011–0.104].

## 4014: the original's traffic stands longer at the first bend (open)

| per run (120 s) | this game (32 seeds) | original (6 boots) |
|---|---|---|
| share of traffic samples in Avoid | 0.513 [0.365–0.645] | 0.565 [0.455–0.664] |
| jam share / jam episodes | 0.041 [0–0.329] / 0.34 | 0.164 [0–0.464] / 0.67 |
| head-on stands | 0.09 [0–1] | 0 [0–0] |
| share of placed samples standing | 0.087 [0.026–0.184] | 0.208 [0.124–0.404] |
| traffic speed p50 (m/s) | 11.0 [7.8–13.5] | 8.1 [6.0–9.1] |
| braking while moving | 0.048 [0.037–0.068] | 0.085 [0.058–0.110] |
| cars placed / share within 100 m of the player | 9.25 / 0.227 | 7.96 / 0.291 |
| Avoid episodes on the player per minute | 2.95 [0.5–5.5] | 2.33 [1–3.5] |
| racer–traffic touches (same-way / oncoming) | 5.06 [1–8] (2.19 / 2.88) | 5.0 [2–9] (2.67 / 2.33) |
| traffic stopped for good | 22 [7.5–37.5] | 17.5 [12.5–30] |

(`circuit4014-stats.txt`.) Every range overlaps, but the standing share, the speed and the braking
lean one way: all six boots of the original stand at least 0.124 of the time, 7 of our 32 seeds do.
Where (`circuit4014-stands.txt`, `tools/parity/trafh_standmap.py`, `trafh_bendstands.py`,
`trafh_benddead.py`): nearly all of the difference is the first bend after the start straight
(x −560…−340, y −130…60), where the field arrives at 15–25 s.

| in the bend, per run | this game | original |
|---|---|---|
| car-seconds standing | 32 (median 21; 4 of 32 seeds ≥ 76) | 154 [76–263] |
| … of them cars stopped for good / cars waiting in Avoid behind a traffic car | 20.6 / 10.3 | 92.2 / 55.3 |
| cars stopped for good there | 0.91 | 2.5 |
| how long such a car stays placed (mean) | 26 s | 46 s |

In both games the cars are stopped for good there (+0x710) in the same situations (in Avoid on a
racer, the player or another traffic car just before, mostly 15–30 s into the race) and the cars behind wait for them in
Avoid; the original's die there more often and stay placed longer, so the queues behind them last
longer. Why is **open**: whether the racers and the player meet the bend's traffic differently at the
start (the touches per race match overall, not checked at the bend), and the rule that takes a car
stopped for good off the road in a race (the placement's race-coordinate measure 0x42E9F0 /
0x5D5CE0 and the keep test; not traced for stopped cars). With six boots of the original against
the 32 seeds this is a lean, not a difference by the non-overlap rule, so nothing was changed; the
next step is more boots of the original (they failed to boot or were held back by machine load
this time: one valid of four tries) and a per-car comparison of the bend's first 30 s.

## The car that circled after a contact

Seen on traffic stream 5 (`NFSU2_TRAFFIC_SEED=5`, `traffic_does_not_circle`, spot 1: the player driving
the lanes): a PARCELVAN on the MeloMvr turned 301° in 10 s at a mean 12.6 m/s. Traced with the circle
test's `SOAK_TRACE` on the tree where it was seen (`docs/evidence/traffic-206/stream5-circling.txt`):

* From 57.25 s the van is in contact with the player's car beside it (contact records live, the player
  the object it then avoids). At 58.25 s, the record 0.6 s old and pushed within 0.1 s, the car under
  60 mph, the driver enters its pinned branch (0x421778..0x4218AF) and ramps the steering by the lock
  curve, turning by the sign of 0x591FD0's first output for the record's point.
* That tree read 0x591FD0's outputs as the distance right of and along the way of travel. The van
  steered left (+7.6°, rising to +25°) into an overshoot; once the contact ended the normal steering
  snapped back to full lock right at 15 m/s, the van spun (heading 71° → −158° in 1.5 s), and the
  driver then kept full lock round the same way at low speed until it faced its lane again: one full
  loop, logged as circling.
* With only that function's return made literal ((r.x·u.y + r.y·u.x, r.y·u.y − r.x·u.x), as #217
  verified in the disassembly and observed under Wine for the racers), the same tree, stream and
  frames give the opposite pinned steer (−17.4° at 58.25 s), the van slows, waits for the player in
  Avoid and is back on its lane at 34° by 65 s: no loop, `traffic_does_not_circle` passes spot 1.
* So the circling was the pinned branch's wrong reading, not a mover or walk rule. Master has the
  literal reading since #217. On master `traffic_does_not_circle` passes on streams 0–19, and the long
  `traffic_circling_soak` (12 spots × 240 s and four Quick Races) finds no circling car on streams 0
  and 5. A spin on stream 5's race (a HATCHBACK02 rolled over by a hit, stopped for good, upright
  again 5 s later) is counted apart as a hit's spin, as before.

## Tools

`tools/parity/trafh.py stats` and the harness as in [racer-traffic-217.md](racer-traffic-217.md); the
circle test's `SOAK_TRACE=place-prefix,car,t0,t1` prints a traffic car's state per update.
