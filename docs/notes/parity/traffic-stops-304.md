# Traffic stopped for good on 4014 and in the drag, traced further (#304)

Follow-up to [circuit-traffic-206.md](circuit-traffic-206.md) and [racer-traffic-217.md](racer-traffic-217.md):
on Quick Race 4014 this game's traffic stopped for good 22.1 times against the original's 17.0, and
in the drag with traffic 8.2 against 1.6. Both games at the fixed 1/60 s step, traffic Maximum, the
traffic harness ([traffic-harness.md](../../traffic-harness.md)); this game's numbers are 32 seeds.

**Result.** The two numbers were per five minutes (`stops_for_good`), not per race, and the
original's side of both was thin. The rule that stops a car for good is the same in both games
(0x408DE0, re-read). **4014: native.** Ten new boots of the original (2026-11-28, each started
below load 25) and the five earlier ones: five are runs whose throttle-only player stood stuck for 20 s
or more (25–103 s); the other ten stop 22.8 [15–32.7] per five minutes against this game's 21.9
[10–35] (29 seeds, the same rule leaves out 3). **Drag: fixed.** At the drag road's split the
original's re-placed cars plan their first path 1 m plus their half width inside lane 4's room; this
game's planned 2.6 m further right and steered into the barrier. Three traced differences in the
path build (below) are fixed; the split now stops 0.28 cars a race against the original's 0.25 (16
boots), was 0.56, and the drag's stops for good are 5.46 [0–15.8] against 8.44 [0–40].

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

| per 120 s run, stuck-player runs left out | this game before (30 seeds) | this game now (29 seeds) | original (10 boots) |
|---|---|---|---|
| stops for good per 5 min | 22.2 [10–35] | 21.9 [10–35] | 22.8 [15–32.7] |
| share of placed samples standing | 0.093 | 0.116 | 0.138 |
| long stands (≥ 30 s) | 0.13 [0–2] | 0.31 [0–2] | 0.4 [0–1] |
| jam share | 0.043 | 0.057 | 0.093 |
| placed per sample | 9.12 | 8.70 | 8.97 |

(`docs/evidence/traffic-stops-304/circuit4014-boots.txt`: the statistics, every boot with its stand,
km and machine load, the places.) A stuck-player run is one whose throttle-only player stands still
(under 1 m/s) for 20 s or more (`tools/parity/trafh_runsum.py`): in the original 5 of 15 boots (r0 35 s,
r3 56 s, r9 103 s of the new ones, 28.6 s and 24.8 s earlier), in this game 2 of 32 seeds before the
change, 3 after. Traffic behind a standing player queues and its cars stopped for good stay placed
(the keep test 0x417BB0 measures from the player), so those runs measure the stuck player, not the
traffic. All ten new boots passed the fixed-step guard (the cave held, ≥ 59 world updates a game
second); the load rose above 25 during six of them (other work on the machine), which does not change
the original's game time at the fixed step. Where the stops fall, per run (`trafh_stopmap.py 100`):

| place | this game before | now | original (10) | what |
|---|---|---|---|---|
| (−700…−600, 200…300) | 4.17 | 3.41 | 2.50 | the dead-end test 0x417750 before the end of record 452 travelled backward (−670, 268), in Drive Traffic Lane; cars through (`trafh_boxpass.py -700 -640 230 270`) 4.7 a run, 88 % stopping, now 4.0 and 85 %, the original 3.1 and 61 % |
| the first bend after the start (−600…−400, 0…100) | 0.73 | 1.04 | 1.70 | in Avoid on a racer or the player, 15–30 s in (#206): contacts over 30 |
| all | 8.9 | 8.76 | 8.8 | |

The totals agree; the two places lean opposite ways by about one stop a run each and rest on ten boots
of the original. Why more cars reach the dead end in this game and fewer stop at the bend is **open**
(car by car, `TRAFH_NAT_PLAN=1` now reads the original's driver there too).

## Drag with traffic: the split at about 30 s

| per 38 s run | this game before (32 seeds) | now | original (16 boots) |
|---|---|---|---|
| stops for good per 5 min | 8.19 [0–16.2] | 5.46 [0–15.8] | 8.44 [0–40] |
| cars stopped for good | 1.03 | 0.69 | 1.0 |
| … at the split (200…250, 600…650) | 0.56 | 0.28 | 0.25 |
| placements at the split that swerve / stop for good | 25 / 14 of 68 | 18 / 7 of 67 | 9 / 4 of 31 |

(`docs/evidence/traffic-stops-304/drag-split-stats.txt`, `drag-split-paths.txt`; the original's six
earlier boots and ten new ones, all at the fixed step, started below load 25; one new boot has three
cars stopping far from the race in its first 5 s and a fourth with the player, 40 per five minutes.)
At about 30 s the placer re-places cars beyond 250 m on the first allowed point, record id 1's point
26 at (241.3, 591.0), every 0.3 s; there id 1 (lanes 2–5) splits into id 2 (lanes 4–5) and id 3
(lanes 2–3). The walk takes id 2 in both games, so a car placed on lane 2 or 3 must cross to lane 4.

**The original's driver there** (`TRAFH_NAT_PLAN=1`, new: the driver at car +0x30, its path at +0x10
(count byte, points from +0x10, 0x10 bytes each), the look-ahead point 0x415F80 writes at +0x224 /
+0x228, the front-wheel angle at +0x1E0 (i16, 65536 a turn, 0x42201C)). All five of its swerving cars
read lane 4 and a path whose first point is (240.0–240.1, 595.0–595.2) from their first sample; the
look-ahead point lies on the way to it. That point is id 2's point 1 on lane 4, 1.0–1.2 m inside the
lane's left room bound (−3.09 m off lane 4), i.e. at 1 m plus the car's half width. This game's
first point was (241.5, 597.1), 2.6 m to the right (1.35 m right of lane 4's centre), so its cars
aimed further right and held full lock longer. Three differences, each traced:

* **The room margin** (0x41D530, asm 0x41D5EB–0x41D60F): 1 m (0x420D40) plus the planner's +0x10 +
  0x30 · own index, the car's own road entry +0x08, its half extent across (the half width). This
  game took 1 m.
* **The offset where the lane changes** (0x415B70, asm 0x415CC7–0x415D3E): where the walk point's
  record lacks the lane, the lane moves on; with points already in the path the offset becomes the
  last point's lateral off the new lane at this walk point (0x4123C0) plus the old one; on the path's
  first point (count 0) it stays. This game carried the offset by the two lanes' offsets at the new
  point, which lacks the old lane, and so put it on the wrong side.
* **The first think plans afresh** on the lane its lane check (0x428720) left, from the car's offset
  off that lane (0x60BFB0 with the planner's lane): the first path every re-placed car of the
  original shows starts so, and 0x42C950 calls no path builder (its callees 0x5E2DB0, vt+0x18,
  vt+0x20, 0x42AA20, 0x5FBEE0, 0x5ECF30, 0x5F46B0); 0x41BFE0 plans afresh on an empty path. This game
  kept the path it built at the placement on the placement's lane.

Now the first point is (240.0, 595.1) and the look-ahead point after the first think matches the
original's at the same place (a car starting at (236.6, 585.6), heading 143.5: the original 137.0 /
122.7° at 0.12 / 0.23 s, this game 133.8 / 120.3° at 0.17 / 0.27 s; `drag-split-paths.txt`). Still
different: the original's cars read lane 4 from their first sample (≤ 0.12 s after the placement),
this game's keep the placement's lane until their first think (up to 0.57 s) and steer by the path the
placement built; what the original's driver steers by before its first think is **inferred** (not
read: the first sample comes after it). Free roam (`stand`, 16 seeds, 120 s) is unchanged: stops for
good 1.56 [0–7.5] against 0.94 [0–5] before, lane offsets p90 0.848 against 0.849, wrong side 0.0035
against 0.0040.

## Tools

`tools/parity/trafh_stopmap.py CELL DIR...` (stops for good per place, with the action before, the
stay and the time), `tools/parity/trafh_afterplace.py X0 X1 Y0 Y1 DIR...` (what cars placed in a box do
in the next 3 s), `tools/parity/trafh_boxpass.py X0 X1 Y0 Y1 DIR...` (each car's pass through a box),
`tools/parity/trafh_splitpath.py SECS DIR...` (the swerving cars placed at the drag split, with their
steering, look-ahead point and path), `tools/parity/trafh_runsum.py FILES...` (per run: stops for good,
the player's longest stand, km), `TRAFH_PLAN=1` in this game's harness and `TRAFH_NAT_PLAN=1` in the
original's (the driver's steering, look-ahead point and path in each traffic row's note).
