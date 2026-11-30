# Held direction repeat in the original's front end

The original under Wine (120 fps, X auto-repeat off) on the main menu, with a key held through xdotool and the
FE pad states read from memory about every 6 ms. Decoded rows, printed when anything changed:

`time_s real_clock dt=<frame ms> [(prev & 0xF, cur & 0xF, (counter Up, Down, Left, Right)) per pad] +0x2C/+0x30/+0x34`

The FE object is `[[0x8384C4] + 8]`; its pad states `[FE + 8]` (`[FE + 0xD4]` of them, 0x88 bytes each).

- `right1.txt`: Right held 2.0 s.
- `left05.txt`: Left held 0.5 s (four steps on the strip).
- `up08.txt`: Up held 0.8 s.

See docs/formats/front-end.md, "Held directions repeat".
