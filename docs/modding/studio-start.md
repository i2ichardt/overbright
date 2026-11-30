# Getting started with Studio

Overbright Studio is the program for making mods: the map editor's new home, where its tools and the later
workspaces move in. It ships in the Linux and Windows downloads beside the launcher, and the parts that are not
in this version are listed below. Studio never changes the game's files or your career save.

## Starting it

- From the launcher: open the **Dev** page and press **Open Studio (preview)** under **Studio**. Studio opens on
  Home. While it is open the button is greyed out; when Studio closes, the launcher reads your map mods again.
  Under the button the launcher shows Studio's state: its version, whether it is open and on which mod (also when
  you started Studio some other way, once it has a mod open), and the last mod you opened. On the **Mods** page a
  map mod Studio has open says "being edited in Studio". The launcher only looks: it never starts Studio by itself.
- From a terminal: `overbright-studio` on Linux, `overbright-studio.exe` on Windows, from the folder you unpacked
  Overbright into. `--mod <name>` opens that map mod: its folder name in your map mods folder, or the path of the
  mod's folder (the one holding `map.obmap`). A mod outside the map mods folder opens with the mods beside it on
  Home. A name or path that is neither, or a mod that does not read, stops Studio with a message saying so.

If the launcher says Studio's program is not beside it, unpack the whole download again into one folder:
`overbright-studio` must sit next to `overbright`.

## What Studio has

- **Home**: the open mod, how it stands and the next steps, your other mods and something new to start:
  **Empty map mod** (or File ▸ New mod…, Ctrl+N) asks for a name and makes a new mod, ready to edit;
  **Sprint race** and **Circuit race** start it with a race, and **Sample race pack** opens your own copy of three
  finished races.
  **What each place does** lists every place with its key (World, Races, Browser, Runs, Data, Changes, Mod,
  Settings); the **Go** menu lists them all too. A mod whose `map.obmap` no longer reads (a known writer bug)
  shows **Repair** on Home and on the Mod page: it makes the safe repair as one step you can undo and says what it did.
  New to modding? **Start here** on Home has two tutorials. *Your first mod* (also F1) takes five steps: make a
  mod, go to a street, place a prop, drive it in the game and share it. *Make your first race* takes six: make a
  mod, choose a base track, place the start, add race points, test the race and share it.
- **World and Races**: the map editor inside Studio, on the open mod. World brings the prop tools forward, Races
  the race tools. It is the same editor `overbright-editor` opens. The right dock's **Browser** tab (also in Runs
  and on the Mod page) is the Browser's search beside your work, so you need not leave the place you are in.
- **Changes** (Ctrl+D): every value your mod changes, beside the original, and which mod wins where two give the
  same value, textures you painted included. *Reset* gives a value back.
- **Looks** (Ctrl+6): paint the game's textures in your own program: open one, and each save is one step of the history; see it before and after, or pick it by clicking it in World.
- **Browser** (Ctrl+4): search the game's models, textures, sounds, strings, menus, fonts, animations, magazine
  covers, movies and speech lines, see where each is used, look at a model's picture and mesh, a menu's preview or a
  font's glyphs, play a sound, a speech line or a world animation, and export a model, a sound or an area for an
  outside program. Studio never writes into the game's folder.
- **Runs** (Ctrl+5): the mod's recorded runs, played back with their telemetry, what each AI racer was doing, how a
  test run performed, and two runs compared.
- **Data** (Ctrl+G): the mod's props and races as a table, a cell changed with one undo step.
- **Mod** (Ctrl+0): the mod's name, author and description, whether it is on in your game, what a shared copy
  holds, whether it is ready to share, and **Export** to one `.zip`. **Convert** makes a mod pack from an older
  map mod or texture pack (a folder or `.zip`; never from or into the game's folder), and **Edit report** shows in
  words what the open mod changes compared with the game.
- **Settings** (Ctrl+,): Studio's own settings: the world view (Auto, Full or Weak GPU), UI size, high contrast, reduced motion and an opt-in performance overlay.
- **Automatic saving** with a history to undo and redo: the status bar says when your work is saved.
- **The workspaces on the rail** at the left. A workspace keeps its place and its Ctrl+number.
- **Keyboard and pad**: everything works with a mouse, a keyboard or a game pad (Xbox, PlayStation, Steam Deck).

The window, its keys and its pad buttons are on the [Studio page](studio.md). A step-by-step path from install to a
shared mod is [From install to a shared mod](getting-started.md); sharing is [Share your mod as a pack](share-a-pack.md).

## The command-line tool

`overbright-studio-cli` makes the same edits from a shell or a script, with plain or JSON output. Run
`overbright-studio-cli help` for every command. The launcher's Dev page has a **Command-line tool** row whose
**Open folder** shows where it is. See [Studio command-line tool](studio-cli.md).

**Looks** (painting a game texture in your own paint program) is in the window; the command line has `looks open`,
`looks import` and `looks watch` too. See [Studio Looks](studio-looks.md).

## Not in this version

These come in a later update (#414):

- **Keys and pads** in Settings: #414 (open).

The map editor (`overbright-editor`, [Map editor](map-editor.md)) is still in the download and edits the same map
mods.

## How it is checked

`cargo test -p ob-studio-gui studio` draws the window at every size of the resolution matrix, runs both tutorials by
keyboard and by pad, walks Home, Changes and the Mod page, repairs a damaged mod and converts an old one through the
window, and draws the Browser dock at every size; the details are on the [Studio page](studio.md#checks).

## Problems

Started from a terminal, Studio prints what went wrong there. Please report anything that looks wrong
([Troubleshooting](../troubleshooting.md) says what a report needs); the open work is tracked in #98, #414 and #419, and reports shape what comes next.
