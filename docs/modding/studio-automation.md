# Studio automation: tools, forms, templates, rules and script lines

A mod, or Studio's own folder, can declare four kinds of things in plain files, and any step of a mod's history can be
copied as the command line that makes the same edit. Studio lists them in its window (the **Automation** page,
Ctrl+U, `ob://<mod id>/@automation`) and on the command line ([`studio-cli.md`](studio-cli.md)); both run the same
code, so what one does the other does.

| What | Files | Window | Command line |
|---|---|---|---|
| External tools | `studio/tools/<id>.toml` | Tools | `tools list`, `tools run` |
| Forms | `studio/forms/<id>.toml` | Forms (the form editor) | `forms list`, `forms show`, `forms check`, `forms apply` |
| Templates | `studio/templates/<id>.toml` | New from template | `templates list`, `templates show`, `templates apply` |
| Check rules | `studio/rules/<id>.toml` | Check rules, the Problems list | `rules list`, `checks run` |
| Script lines | `.editor/script-lines.jsonl` (kept by Studio) | Script lines | `history show --script`, `script run` |

## Where the files go

In the mod's folder, a `studio/` folder with one folder per kind (`studio/tools/`, `studio/forms/`,
`studio/templates/`, `studio/rules/`). In Studio's own folder (the `studio/` folder of Overbright's settings folder),
the same four folders hold what every mod may use. The file's name without `.toml` is its id. When the same id is
declared in more than one place the nearest wins: the mod's, then Studio's own, then Studio's built-in one (the
built-in ones are the `race` form and the `sprint` and `circuit` templates).

A file that does not read is never silently skipped and never stops the others: the window and `… list` show it with
the reason (`studio/templates/oops.toml: `{nothing}` is not a field`), and a rules file that does not read is a
warning in the checks. A declaration file is at most 256 KiB.

The mod's `studio/` folder is part of the mod's files and is shared with it. A tool in a mod you download is a
program somebody else wrote: see [what a tool may do](#external-tools).

## External tools

A tool is a command line Studio runs on one of the mod's files, with its output shown or taken back as a history step.

```toml
[tool]
name = "Round positions"
summary = "Rounds every position in the map to a decimetre."
command = ["python3", "round.py", "{file}"]   # the program and its words, never run through a shell
on = "file"                                   # file (the default), or selection
file = "map.obmap"                            # the document {file} is (default map.obmap)
reads = ["map.obmap"]                         # the documents it may read (default: file)
writes = ["map.obmap"]                        # the documents it may change
output = "step"                               # step, or show (the default)
timeout = 30                                  # seconds, 1 to 600 (default 30)
```

- `command` is a list: the program, then its words. `{file}` is the path of a copy of the document `file`; `{selection}`
  is the selection given (`--selection` on the command line, the Selection row in the window), and a tool with
  `on = "selection"` has it in its command. A relative program name that is a file beside the tool's `.toml` is used
  from there; any other name is looked up on `PATH`.
- The documents are the mod's own: `map.obmap`, `looks.toml`, the HUD layout and the record files
  (`records/car.toml`, `part.toml`, `preset.toml`). `writes` are among `reads`.
- `output = "show"`: what the tool prints is shown, nothing changes. `output = "step"`: the documents it changed
  (of those in `writes`) are taken back as **one** history step named after the tool, authored by the program that ran
  it (undo takes it back). The history refuses a result that no longer reads, so a tool cannot leave a broken mod.
- A tool runs **only when you start it**: in the window the first Enter on a tool shows its command line and what it
  may read and change, and a second Enter runs it (moving to another row takes the question back); on the command
  line `tools run --tool <id>`. A tool is never an agent's tool: `tools run` is not one of the MCP server's tools, so
  an agent cannot start one.

**What Studio does, and what it does not.** The tool gets copies of the documents it reads in a scratch folder (removed
after the run), an empty environment apart from `PATH` and the language variables, no standard input, a time limit and a
cap on what it prints (1 MiB). Only the documents it declares in `writes` are taken back; a change to any other is left
out and said. Nothing else is promised: **a tool is a program that runs as you, not in a sandbox**, so it can read and
write any file you can. The list of what it may read and write is what the author declares and what Studio takes back,
not a wall around the program. Run only the tools of mods you trust.

## Forms

A form is the fields of a record, with their defaults and checks.

```toml
[form]
title = "A race"
record = "race"                # the record it is for (a word to list it under)

[[field]]
key = "laps"
label = "Laps"
type = "int"                   # text, int, float, bool or choice
default = 2
min = 1
max = 99
help = "How many times the route is driven."
```

A field has a `key` (a-z, 0-9, `-`, `_`), a `type`, an optional `label`, `default`, `required`, `help`, and the limits that
fit its type: `min` and `max` (the least and most characters of a text, or the least and most of a number), `id = true`
(a text that is an id: a-z, 0-9, `-`, `_`, at most 40), `options` (a choice's words). At most 40 fields. A form's
defaults are checked when the file is read.

The **form editor** (Enter on a form's row) shows the fields as rows: ↑ ↓ choose, ← → change a yes/no, a choice or a
number, Enter types in a text or a number and Enter again keeps it, Esc goes back. Each field shows why its value is
not good as soon as it is not. A form whose record is `race` edits the mod's races: the page lists the form once for
each race, starts from the race's own values and **Apply** makes the change as one step (`forms apply`; only the
values that differ are changed, and the editor's own rules still hold: a sprint runs one lap). The field keys of such a
form are the values of a race: `name`, `id`, `track`, `kind`, `laps`, `backward`. A form for another record is the
set of values a template asks for, and the editor can try its checks on it.

## Templates

A template makes a new race, prop or record from values you give, as one history step.

```toml
[template]
title = "Two-lap circuit"
kind = "race"                  # what it makes (a word to list it under)
label = "New circuit {name}"   # the step's name
form = "race"                  # a form whose fields it asks for; the fields below come after them

[[field]]                      # its own fields, as in a form
key = "note"
type = "text"

[[op]]                         # the edits, each one the JSON of an edit (`ops apply` reads the same)
op = "new_race"
track = "{track}"
kind = "circuit"
id = "{id}"

[[op]]
op = "rename_race"
race = "{id}"
name = "{name}"
```

`{field}` in an edit is replaced by the value: a text that is only `{field}` keeps the value's type (a number stays a
number), inside a longer text the value is written out. A `{name}` that is no field of the template is a reading error.
With the defaults put in, every edit must be one Studio knows when the file is read (at most 200 edits). Applying
checks every value against the form first (every problem is listed), then makes **all** the edits as one step, or none
if one is refused. The window's **New from template** lists them; Enter opens the form editor on the template's fields
and **Make it** makes the step. The command line is `templates apply --template <id> --values '{"name": "…"}'`.

## Check rules

A rule is a limit on what the mod holds, run with the built-in checks.

```toml
[[rule]]
id = "low-walls"
title = "Drawn walls are at most 8 m tall"
measure = "wall.height"
max = 8
level = "warning"              # error, warning (the default) or info
text = "Wall {id} is {value} m tall; the limit is {max} m"   # optional; {id} {value} {min} {max} {rule} {title}
```

`measure` is one of: `props.added`, `props.moved`, `props.hidden` (placement, a count for the mod), `wall.height`,
`wall.length` (collision, each drawn wall), `ground.points` (each drawn ground), `collision.removed`, `race.laps`,
`race.checkpoints`, `race.grid` (each race), `record.value` (each value the mod sets in the record kind `kind`, narrowed
by `field`, where a trailing `*` matches a start) and `record.count` (how many values it sets in `kind`). `rules list`
prints them with what each measures. Give `min`, `max` or both; a value outside the range is a finding at the rule's
level. A rule reads the mod's own documents and never the game's files, so it gives the same answer everywhere.

The findings join the other checks: `checks run` lists them (exit code 3 when a rule at `error` level is broken), the
Problems list shows them with **Show** taking the camera to a wall or ground, and the window's **Run the rules** row
lists them on the page. A rule that finds nothing is listed as passed. A rules file may hold up to 200 rules.

## Script lines

Every step made by a command, an agent, a template, a tool or the window's editing is recorded with the command line
that makes the same edit. `history show --script` lists them; the Automation page's **Script lines** lists the last steps with
**Copy as script line** (Enter) and **Run again** (→ then Enter), and a **command line** row takes a line you paste and
**Run the line** runs it. A copied line looks like:

```
overbright-studio-cli race set --race dash --name 'Quay dash' --mod /home/you/.../maps/harbour
```

- A step the window made through an edit is written as the command of that edit when the command reads back to the same
  edit (`props move`, `race set`, …), and as `edit group` carrying the edit as JSON otherwise (a race point's move, for
  one), so every edit of the editor has a line.
- A step the window made by changing a panel's value directly, without one edit (and a step made before Studio kept
  lines) has no line; the page says so.
- `script run --line '<line>'` runs a pasted line on the open mod as **one** history step: only an edit runs
  (`pack export`, `script run` itself and every other command are refused), the line's own `--mod` and `--json` are
  ignored (it runs on this mod), and a path in it must be inside the mod. `--dry-run` shows the edit and writes nothing.
  An agent has no `script run`: it has each edit as a tool already.

## Extensions

An extension (a folder or `.zip` with an `extension.toml`) brings tools, forms, templates, rules and MCP tools of the
kinds above as data and programs you start, with the access each declares. Studio's **Extensions** page (Ctrl+H)
shows, before anything is copied, what it adds and exactly what it may read and write, with **Install** and
**Cancel**; the same list is `ext show`. The page also turns an installed extension on or off and removes it. What an
extension declares is listed with the others of its kind while it is on, and runs only when you start it
([Studio command-line tool](studio-cli.md#extensions), [Studio](studio.md#extensions)).

## For agents (MCP)

The MCP server's tools follow the registry's kinds: `tools list`, `forms list`, `forms show`, `forms check`, `templates
list`, `templates show` and `rules list` are read tools; `templates apply` and `forms apply` are edit tools (one undo
step each, available when the server is started with `--suggest` or `--write`, kept as suggestions in `--suggest`).
`tools run` and `script run` are never tools: running a program, and running a line a person pasted, are the user's.

## How it is checked

`crates/ob-studio/tests/automation.rs` runs each kind on a mod written there: a tool's one step, an undeclared change
left out, a failing, endless and garbage-writing tool changing nothing, an empty environment; a form's problems and
defaults; a template made as one step from checked values; the rules' findings, passed entries and error exit; a step's
line run on another mod as one step, and the lines refused. `studio::automation_tests` walks the page by keyboard
and pad, draws it at the matrix sizes, and runs a tool only on the second Enter.
