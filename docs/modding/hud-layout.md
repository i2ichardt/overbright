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
`id`. Studio's command line writes all of them for you:

```
overbright-studio-cli hud export --to my-pack/frontend/ui/hud-layout.toml
```

The file has every object of the four HUD packages with values that change nothing, and a comment line per object (its
kind, picture, place and size, and whether it is top-level). Keep the objects you change and delete the rest; the file
as written draws the original HUD exactly.

## In Studio

Studio's HUD view (Ctrl+7, [Studio HUD](studio-hud.md)) draws the HUD of each race mode on screens of every shape and
edits a mod's layout: offsets, sizes, visibility and anchors, each change one step of the mod's history, in the file
`frontend/ui/hud-layout.toml` of the mod's folder. A mod exported as a mod pack carries the file.

## Anchors on wide screens

On a screen wider than 4:3 the original's HUD is drawn in its 640 × 480 canvas and Overbright moves each top-level
element toward the edge it sits near; what is in the middle stays in the middle. A layout can say where an element sticks instead, so it keeps its place at 16:9, 21:9 and 32:9 alike:

```toml
[object."HUD_SingleRace/0x0000AB12"]
anchor = "bottom-right"   # left, right, top, bottom, centre, or a pair: top-left, bottom-centre, …
dx = -20                  # offsets count from the anchor, in canvas pixels
```

`anchor` counts on a top-level object and moves the whole element with everything inside it; on a deeper object it is
ignored. A word names one side and leaves the other axis in the middle (`left` is left, middle). At 4:3 nothing moves,
whatever the anchor says. The HUD Layout setting (Centered or Full Width) still decides how far toward the screen's edge
an anchored element goes.

## What happens when it is wrong

The HUD never breaks on a bad layout. A file that cannot be read, or has the wrong `schema`, is left out whole; an
entry with a value out of range (offsets within ±4096, scale 0.05 to 20), an unknown field or a key that is not
`<PACKAGE>/0x<ID>` is left out alone; an id the package does not have is not used. Each is one line in the game's log
with the pack's name and the reason, and the HUD keeps its own layout for it.

With several packs on, the stronger pack's entry for an object replaces the weaker pack's entry for it.

The format is in [asset-format/ui.md](asset-format/ui.md) §3.6.
