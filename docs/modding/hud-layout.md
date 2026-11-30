# HUD layout

A mod pack can move, resize or hide single objects of the in-game HUD. Without one, the HUD is the original's, drawn
exactly as before: the layout comes from the game's own HUD packages and a pack only adds changes on top.

## Make one

1. In your pack's folder make `frontend/ui/hud-layout.toml`.
2. Name each object you change as `<PACKAGE>/0x<ID>`: the HUD package (`HUD_SingleRace` for free roam and circuit
   races, `HUD_Drag`, `HUD_Drift`, `HUD_Short_Track` for Street X) and the object's id.
3. Give what you change; everything you leave out stays as it was.

```toml
schema = "ob.hud-layout/1.0"

[object."HUD_SingleRace/0x0000AB12"]
dx = 24        # pixels to the right (the HUD canvas is 640 × 480; negative: left)
dy = -10       # pixels down (negative: up)
scale = 1.2    # 20 % bigger, with everything inside it
hidden = false # true: not drawn at all
```

The ids are the package's own: a base set keeps each package as `frontend/ui/packages/<NAME>.toml`, with every object's
`id`.

## What happens when it is wrong

The HUD never breaks on a bad layout. A file that cannot be read, or has the wrong `schema`, is left out whole; an
entry with a value out of range (offsets within ±4096, scale 0.05 to 20), an unknown field or a key that is not
`<PACKAGE>/0x<ID>` is left out alone; an id the package does not have is not used. Each is one line in the game's log
with the pack's name and the reason, and the HUD keeps its own layout for it.

With several packs on, the stronger pack's entry for an object replaces the weaker pack's entry for it.

The format is in [asset-format/ui.md](asset-format/ui.md) §3.6.
