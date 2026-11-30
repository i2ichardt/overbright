# Traffic stopped for good on 4014 and in the drag, traced further (#304)

Follow-up to [circuit-traffic-206.md](circuit-traffic-206.md) and [racer-traffic-217.md](racer-traffic-217.md):
on Quick Race 4014 this game's traffic stopped for good 22.1 times against the original's 17.0, and
in the drag with traffic 8.2 against 1.6. Both games at the fixed 1/60 s step, traffic Maximum, the
traffic harness ([traffic-harness.md](../../traffic-harness.md)); this game's numbers are 32 seeds.

**Result.** The two numbers were per five minutes (`stops_for_good`), not per race, and the
original's side of both was thin. The rule that stops a car for good is the same in both games
(0x408DE0, re-read). On 4014 two of the original's five valid boots are runs whose throttle-only
player stood stuck for 25–29 s (a harness case none of this game's 32 seeds has); without them the
original stops 20.8 [15–30] against this game's 22.3 [10–35]. In the drag nearly all of this
game's surplus is one place, the drag road's split at about 30 s, where cars the placer puts back
on the road swerve onto the walk's lane in both games but in this game run into the barrier; the
first 0.4 s match, why the original's steering unwinds earlier is **open**. Nothing in the game was
changed.

## What counts as a stop

`trafh.py stats` counts `stops_for_good` as a placed traffic car whose stopped flag (controller
+0x710) goes 0 → 1, scaled to five minutes. The issue's "22.1 against 17.0 per race" and the #206
page's "22 against 17.5" are this same number (120 s runs, so 8.8 against 6.8 per race); the drag's
"8.2 against 1.6" too (38 s runs: 1.0 against 0.2 per race), the 1.6 from five boots at 4 samples a
second, two stops in all. Counted per car and placement instead (`trafh_stopmap.py`, rate-independent)
the same tables give the same picture.

The stuck test (0x408DE0, verified again in the decompile): for each live contact record of the car's
body (car +0x3C, count +0x18, 0x5A0830(i)), 0x402A40 classifies it (unused) and a record whose summed
pushes (+0x60) pass 30.0 stops the car (0x4023E0 aims it 1 m ahead, the controller's vt+0x38(0, 0, 0,
1), +0x710 = 1); after the loop, whether or not it stopped, |v| (car +0x430) under 1.0 with the
controller's wanted speed (vt+0x74) over 1.0 stops it too, both only while the body has records. The
dead-end test 0x417750 (a junction of kind 3 at the walk's last point in the car's direction, any
of them, and the walk's last s less the car's road-entry s (+0x18) under 1 s at max(|v|, 0.1)) and
the walk's end (0x428720) as `sim/traffic/think.rs` has them. So where the games differ is where the
cars meet something, not the test.

## 4014

| per 120 s run | this game (32 seeds) | original, 5 valid boots | original, without the 2 stuck-player boots |
|---|---|---|---|
| stops for good per 5 min | 22.3 [10–35] | 18.0 [12.5–30] | 20.8 [15–30] |
| share of placed samples standing | 0.094 | 0.215 | 0.165 |
| long stands (≥ 30 s) | 0.19 [0–2] | 1.8 [0–5] | 0.67 [0–1] |
| jam share | 0.048 | 0.142 | 0.081 |
| player km | 2.35 [1.84–2.74] | 1.91 [0.85–2.44] | 2.34 [2.28–2.44] |

(`docs/evidence/traffic-stops-304/circuit4014-stats.txt`; the drag's `drag-stats.txt`.) In boot r1 the throttle-only player stands
28.6 s, in the #206 boot 24.8 s (the longest in this game's 32 seeds: 16.6 s); traffic behind a
standing player queues and its cars stopped for good stay placed (the keep test 0x417BB0 measures
from the player), which is most of the original's long stands and jams. Where the stops fall, per
run (`trafh_stopmap.py 100`):

| place | this game | original (3 boots) | what |
|---|---|---|---|
| (−700…−600, 200…300) | 4.06 | 1.67 (2.4 with all 5) | the dead-end test 0x417750 before the end of record 452 travelled backward (−670, 268), in Drive Traffic Lane (this game's stop log: 128 of its 298 stops); 83 % of the cars through stop in this game, 75 % in the original, which has fewer cars through (`trafh_boxpass.py -700 -640 230 270`: 4.75 against 3.2 a run) |
| the first bend after the start (−560…−340, −130…60) | 1.16 (the earlier 32 seeds) | 2.6 | in Avoid on a racer or the player, 15–30 s in (#206): contacts over 30 |
| the rest | 3.8 | 2.9 | |

Both places stop cars by the same rules in both games; the counts lean opposite ways and rest on
three to five boots of the original. **Open**: more boots of the original (12 were queued; none ran,
the machine's load stayed over 25 for the whole session) and the bend's first 30 s car by car.

## Drag with traffic: the split at about 30 s

| per 38 s run | this game (32 seeds) | original (6 boots) |
|---|---|---|
| stops for good per 5 min | 8.19 [0–16.2] | 5.27 [0–15.8] |
| cars stopped for good | 1.03 | 0.67 |
| … at the split (200…250, 600…650) | 0.56 | 0.17 |
| cars placed per sample | 3.90 | 4.33 |

At about 30 s the placer re-places cars beyond 250 m on the first allowed point, record id 1's point
26 at (241.3, 591.0), every 0.3 s; there id 1 (lanes 2–5) splits into id 2 (lanes 4–5) and id 3 (lanes
2–3). The walk takes id 2 in both games, so a car placed on lane 2 or 3 must cross to lane 4 at once
(formats/ai.md "Placement lane and the first think"). Placements there (`trafh_afterplace.py 200 280
570 620`): this game 68, of them 43 parked again at the next pass, 25 swerving, 14 of those into the
right barrier (a wall record over 30, stopped at about (242, 601)); the original 16, 10 parked again,
6 swerving, 1 stopped. A car placed on lane 3's line at (239.0, 588.4) heading 143.9 at 20.1 m/s, the
same start in both games:

| after | original heading | this game heading |
|---|---|---|
| 0.17 s | 133.1 | 133.6 |
| 0.35 s | 108.8 | 107.3 |
| 0.53 s | 82.4 | 80.7 (0.47 s) |
| 0.62 s | 80.4 (turning back) | 53.9 |
| 0.9 s | 116 (142.6 at 1.9 s, on lane 4) | 18 (in the barrier) |

This game's driver holds full lock (−26.8°) from 0.33 s to 0.6 s on a path whose first point is lane
4 of id 2's point 1 (241.5, 597.1) and only then unwinds, about 10° each 0.067 s; its look-ahead (0.55
s × speed, at least 5 m, 0x415F80 with 0x7839B0 / 0x7839CC, verified) and its first point ahead
(0x404EF0: the first path point ahead along the velocity, cached per frame) are the original's. What
the original's car steers at in that half second (the path its first think builds on the new lane,
or the TrafficMover's steering ramp) is **open**: the harness reads no driver path in the original.
`TRAFH_PLAN=1` (this game) writes the steering, the plan's target speed and first points and the walk
into each traffic row's note, for that comparison.

## Tools

`tools/parity/trafh_stopmap.py CELL DIR...` (stops for good per place, with the action before, the
stay and the time), `tools/parity/trafh_afterplace.py X0 X1 Y0 Y1 DIR...` (what cars placed in a box do
in the next 3 s), `tools/parity/trafh_boxpass.py X0 X1 Y0 Y1 DIR...` (each car's pass through a box), `TRAFH_PLAN=1` in this game's harness.
