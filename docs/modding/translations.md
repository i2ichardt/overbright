# Translating the tools' words

The buttons and lines of Overbright's own tools (launcher, map editor, Studio) are written in English. A mod pack can
bring a translation for a language; nothing is translated by machine and no translation is shipped with Overbright.

## Make one

1. In your pack's folder make `text/<language>/words.toml`, where `<language>` is the game's language in lower
   case (`german`, `french`, `spanish`, …). The tools use the language the game is set to.
2. List the words. The key is the English text exactly as the tool shows it.

```toml
schema = "ob.words/1.0"

[words]
"Back" = "Zurück"
"Create" = "Erstellen"
```

A word you leave out shows in English, so you can translate a little at a time. With several packs on, the stronger
pack's word wins. A file that cannot be read is left out whole and the log names the pack and the reason.

The format is in [asset-format/text.md](asset-format/text.md) §3.10. The game's own texts (menus, subtitles) are
the string tables of the same page and are not changed by this file.

## Fonts

Studio's own words use Studio's fonts. The game's text (menus, subtitles) is drawn with the game's bitmap fonts, which a
mod pack can replace or add to, for every language or for one (`text/<language>/fonts/`), for scripts the original's
fonts do not cover: see "UI art" in [HUD layout](hud-layout.md).

## State of the tools

The lookup and the file are in place (`ob_look::words::tr`, `ob_assets::words_table`). Studio reads the table at its
start and shows its own words (menus, rail, pages, legends, dialogs) through it; the launcher and the map editor's
standalone program move over one screen at a time, so a word shows translated once its screen has been moved. A few
words stay English by design: lines with a number or name in them, the key names, and the names of the two tutorial
mods, which the tutorials type for you.
