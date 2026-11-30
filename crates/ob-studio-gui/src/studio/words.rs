//! The shell's words, in one table (docs/STYLE.md: plain words, one word per action). The words the programs share
//! (Back, Select, Undo …) come from `ob_look::words`.

pub use ob_look::words::QUIT;

/// A word as the language in force writes it (docs/modding/translations.md): every word the shell shows goes
/// through this at the place it is shown, so with English (no table) it is the word itself.
pub fn t(english: &'static str) -> &'static str {
    ob_look::words::tr_static(english)
}

/// Edit hygiene (the map editor): the snap mode shown in the hint line, and the status after Esc puts a drag back.
pub const DRAG_CANCELLED: &str = "Drag cancelled: everything is back where it was";
pub const SNAP_TO_SURFACE: &str = "To surface";
pub const SNAP_KEEP_HEIGHT: &str = "Keep height";
pub const SNAP_FREE: &str = "Free";
pub const SNAP: &str = "Snap";
/// The hint line's snap part: "Snap: To surface · K: next mode".
pub fn snap_hint(mode: &str) -> String {
    format!("Snap: {mode} · K: next mode")
}
pub const SNAP_HINT_ROAD: &str = "To the road";
pub const STREET_SELECTED: &str = "Street selected up to the junctions at both ends";
pub const NO_STREET_HERE: &str = "No street to select: select a prop on a street first";
pub const APPLY: &str = "Apply";
/// The map editor's Look section (a prop's swapped textures and tint) and Edit ▸ Revert look.
pub const LOOK: &str = "Look";
pub const REVERT_LOOK: &str = "Revert look";
pub const TEXTURE_AS_GAME: &str = "As the game has it";
pub const FIND_TEXTURE: &str = "Find a texture…";
pub const NO_SWAPPABLE: &str = "This model has no texture you can swap.";
pub const TINT: &str = "Tint";
pub const TINT_HINT: &str = "Multiplies the prop's colours: 1 leaves them, 0 takes the colour out, up to 2";
pub const LOOK_NOTE: &str = "Only this prop changes. Its mapping and edges stay; the mod holds names and numbers, no picture.";
pub const NOTHING_TO_REVERT: &str = "Its look is not changed by this map mod";
pub const MORE_TEXTURES: &str = "More: type to narrow the list";
pub const TYPED_VALUE_WAITING: &str = "Enter or Apply uses it; Esc puts it back";

pub const STUDIO: &str = "Overbright Studio";
/// Shading modes of the 3D view and pop-out windows (docs/modding/studio.md, "Windows and shading").
pub const VIEW_3D: &str = "3D view";
pub const SHADING: &str = "Shading";
pub const SHADE_GAME: &str = "Game look";
pub const SHADE_TEXTURED: &str = "Textured";
pub const SHADE_UNLIT: &str = "Unlit";
pub const SHADE_VERTEX: &str = "Vertex light";
pub const SHADE_WIRE: &str = "Wireframe";
pub const SHADE_NEXT: &str = "Next shading";
pub const SHADE_HELP: &str = "Draw the 3D view as the game does, or textured, unlit, vertex light or wireframe";
pub const SHADE_NO_LINES: &str = "This graphics card cannot draw lines: wireframe shows flat grey instead";
pub const POP_OUT: &str = "Pop out";
pub const DOCK_BACK: &str = "Dock back";
pub const POP_OUT_HELP: &str = "Pop the focused dock out into its own window; in a pop-out, dock it back (Esc, B)";
pub const IN_OWN_WINDOW: &str = "In its own window";
pub const F8: &str = "F8";
pub const CTRL_SHIFT_P: &str = "Ctrl+Shift+P";
pub const TOO_SMALL: &str = "Studio needs at least 960 × 600";
pub const FIND_HINT: &str = "Find anything…";
pub const NO_MOD_TITLE: &str = "No mod open";
pub const NO_MOD_LINE: &str = "Open one of your mods, or start a new one.";
pub const OPEN_A_MOD: &str = "Open a mod";
pub const READY_TITLE: &str = "Your new mod is ready";
pub const READY_LINE: &str =
    "Nothing changed yet. Move or add things in World, or make a race. Studio saves your work automatically.";
/// The Changes page's focus menu.
pub const RESET_TO_ORIGINAL: &str = "Reset to original";
pub const SHOW_IN_WORLD: &str = "Show in World";
pub const CHANGED_LINE: &str = "Studio saves your work automatically. Changes lists what differs from the original.";
pub const READ_ONLY_TITLE: &str = "Open to look at";
pub const GO_TO_WORLD: &str = "Go to World";
pub const MAKE_A_RACE: &str = "Make a race";
pub const OFF_IN_GAME: &str = "Off · Turn on in the launcher";
pub const SAVED: &str = "Saved automatically";
pub const SAVING_BEHIND: &str = "Saving is behind";
pub const SAVING: &str = "Saving…";
pub const SETTINGS_PAGE: &str =
    "Studio's settings: the world view, the size of the window, contrast and motion. Keys and pads come next.";
pub const WORLD_VIEW: &str = "WORLD VIEW";
pub const WORLD_VIEW_LINE: &str = "Auto draws the lighter picture on integrated and software graphics. Weak GPU draws smaller, shorter and without shadows or reflections. Only Studio's view changes, never the game.";
pub const TOOLS_COME: &str = "Open a mod to edit its world";
pub const VIEW_PLACEHOLDER: &str = "Open a mod on Home or in the Mod menu";
pub const INSPECTOR_EMPTY: &str = "Pick something in the view or the tree.";
pub const LEGEND_NOTE_KEYS: &str = "Keyboard: the legend follows the device you used last";
pub const LEGEND_NOTE_PAD: &str = "Pad: the legend follows the device you used last";

/// The Runs workspace.
pub const RUNS: &str = "Runs";
pub const NO_RUNS: &str = "No runs yet";
pub const NO_RUNS_HOW: &str = "Simulate a race with the Simulate button and its run is kept here.";

/// The Runs workspace's AI view and Performance view.
pub const AI_ACTION: &str = "AI action";
pub const AI_GOAL: &str = "AI goal";
pub const AI_TARGET_SPEED: &str = "Target speed";
pub const AI_MARKS: &str = "AI marks";
pub const AI_MARKS_HOVER: &str = "Where the chosen racer changed what it was doing, its aim and the speed it aimed for";
pub const AI_NONE: &str = "This run has no AI records. Record it with Drive to record, or the game's --run-channels ai.";
pub const AI_NOT_THIS_CAR: &str = "The AI does not drive this car in this run.";
pub const AI_JUST_DRIVE: &str = "Drive the line";
pub const AI_PASS: &str = "Pass";
pub const AI_BLOCK: &str = "Block";
pub const AI_GOT_HIT: &str = "Got hit";
pub const AI_AVOID: &str = "Avoid";
pub const AI_RECOVER: &str = "Recover";
pub const AI_PURSUIT: &str = "Pursue";
pub const AI_DRAG_LANE: &str = "Drag lane";
pub const AI_DRAG_WALL: &str = "Drag wall";
pub const AI_DRAG_HIT: &str = "Drag hit";
pub const AI_GOAL_PURSUIT: &str = "Pursuit";
pub const PERFORMANCE: &str = "Performance";
pub const PROFILE_RUNS: &str = "Profile test runs";
pub const PROFILE_RUNS_HOVER: &str = "A kept test run also writes its frame times and the game's profiler spans beside the run, for the Performance tab. Off unless you turn it on; it changes nothing in the run";
pub const NO_PERF: &str = "This run has no performance trace. Turn on Profile test runs on the Runs list, then Drive to record.";
pub const FRAME_TIMES: &str = "Frame times";
pub const WORST_FRAMES: &str = "Worst frames";
pub const PROFILER_SPANS: &str = "Profiler spans";
pub const EXPORT_FOR_PROFILER: &str = "Export for profiler";
pub const EXPORT_FOR_PROFILER_HOVER: &str = "Write the trace as a Chrome trace file next to the run, for Perfetto, chrome://tracing or Speedscope";
pub const PERF_NO_FRAMES: &str = "This trace has spans but no frame times.";

/// The Browser's menus, fonts, animations, magazines, movies and speech.
pub const SEARCH_MENUS: &str = "Search menus by name";
pub const SEARCH_FONTS: &str = "Search fonts by name";
pub const SEARCH_ANIMATIONS: &str = "Search animations by the model they move";
pub const SEARCH_MAGAZINES: &str = "Search magazine covers by name";
pub const SEARCH_MOVIES: &str = "Search movies by name";
pub const SEARCH_SPEECH: &str = "Search speech lines by bank, entry or keys";
pub const HINT_MENUS: &str = "The front end's screens: the preview is the screen as it starts";
pub const HINT_FONTS: &str = "The front end's bitmap fonts: the glyph sheet and a sample line";
pub const HINT_ANIMATIONS: &str = "The region's world animations: Enter plays one in World";
pub const HINT_MAGAZINES: &str = "The magazine covers and the pictures each picks from";
pub const HINT_MOVIES: &str = "The game's movies and the rules the original plays them by";
pub const HINT_SPEECH: &str = "Speech lines: Enter plays one";
pub const NO_MENUS: &str = "The game has no front-end screens here";
pub const NO_FONTS: &str = "The game has no fonts here";
pub const NO_ANIMATIONS: &str = "This region has no world animations";
pub const NO_MAGAZINES: &str = "The game has no magazine covers here";
pub const NO_MOVIES: &str = "The game has no movies listed here";
pub const NO_SPEECH: &str = "The game has no speech banks here";
pub const NO_VIEW_MATCH: &str = "Nothing matches";
pub const PLAY_IN_WORLD: &str = "Play in World";
pub const STOP_ANIMATION: &str = "Stop";
pub const PLAYING_ANIMATION: &str = "Playing in World: Esc or Stop puts it back";
pub const SAMPLE_TEXT: &str = "THE QUICK BROWN FOX JUMPS 0123456789";
pub const PREVIEW_FONT: &str = "Font";
pub const PREVIEW_ANIMATION: &str = "Animation";
pub const PREVIEW_COVER: &str = "Magazine cover";
pub const PREVIEW_MOVIE: &str = "Movie";
pub const PREVIEW_SPEECH: &str = "Speech line";
pub const SPEECH_LENGTH: &str = "Length";
pub const LABEL_PACKAGE: &str = "Package";
pub const LABEL_OBJECTS: &str = "Objects";
pub const LABEL_IMAGES: &str = "Images";
pub const LABEL_STRINGS: &str = "Strings";
pub const LABEL_BUTTONS: &str = "Buttons";
pub const LABEL_SCRIPTS: &str = "Scripts";
pub const LABEL_RESOURCES: &str = "Resources";
pub const LABEL_GLYPH_SHEET: &str = "Glyph sheet";
pub const LABEL_GLYPHS: &str = "Glyphs";
pub const LABEL_LINE_HEIGHT: &str = "Line height";
pub const LABEL_SHEET_SIZE: &str = "Sheet size";
pub const LABEL_KIND: &str = "Kind";
pub const LABEL_ID: &str = "Id";
pub const LABEL_PARTS: &str = "Parts";
pub const LABEL_STANDS_AT: &str = "Stands at";
pub const LABEL_IN_THIS_TRACK: &str = "In this track";
pub const LABEL_KEYS: &str = "Keys";
pub const LABEL_SETUP: &str = "Setup";
pub const LABEL_BACKGROUNDS: &str = "Backgrounds";
pub const LABEL_MASTHEADS: &str = "Mastheads";
pub const LABEL_MODELS: &str = "Models";
pub const LABEL_EXTRAS: &str = "Extras";
pub const LABEL_CAMERAS: &str = "Cameras";
pub const LABEL_ENVIRONMENT_MAPS: &str = "Environment maps";
pub const LABEL_GROUP: &str = "Group";
pub const LABEL_PICTURE_SIZE: &str = "Picture size";
pub const LABEL_FILE_SIZE: &str = "File size";
pub const LABEL_BANK: &str = "Bank";
pub const LABEL_ENTRY: &str = "Entry";
pub const LABEL_SELECTOR: &str = "Selector";
pub const LABEL_LINE: &str = "Line";
pub const LABEL_PLAYS: &str = "Plays";
pub const LABEL_OPENS: &str = "Opens";
pub const LABEL_SKIP: &str = "Skip";
pub const LABEL_SUBTITLES: &str = "Subtitles";
pub const LABEL_PICTURE: &str = "Picture";

pub const NO_PROBLEMS: &str = "No problems found";
pub const NOTHING_LOGGED: &str = "Nothing logged yet";
pub const NO_JOBS: &str = "No jobs running";
pub const PROBLEMS: &str = "Problems";
pub const SIMULATING: &str = "Simulating…";
pub const FIND_GO_TO: &str = "GO TO";
pub const FIND_COMMANDS: &str = "COMMANDS";
pub const FIND_MODS: &str = "YOUR MODS";
pub const PLACES_YOU_WERE: &str = "PLACES YOU WERE";
pub const FIND_PLACES: &str = "PLACES";
pub const NO_STEPS: &str = "No steps yet";
pub const NO_MODS_YET: &str = "No mods yet";
pub const ONLY_THIS_WINDOW: &str = "Changes · only this window writes it";
pub const IN_GAME_ON: &str = "In your game: on";
pub const IN_GAME_OFF: &str = "In your game: off · ";
pub const TURN_ON_IN_LAUNCHER: &str = "Turn on in the launcher";
pub const RESET_LAYOUT: &str = "Reset layout";
pub const COPY_ADDRESS: &str = "Copy address";
pub const TEST_HERE: &str = "Test here";
pub const NOTHING_SELECTED: &str = "Nothing selected";

/// The Mod page.
pub const MOD_PAGE_NO_MOD: &str = "Open a mod to see its details, check it and share it.";
pub const MOD_DETAILS: &str = "Mod details";
pub const IN_GAME_ON_SHORT: &str = "On";
pub const READY_TO_SHARE: &str = "READY TO SHARE";
pub const EXPORT: &str = "Export";
pub const EXPORT_ANYWAY: &str = ob_look::words::EXPORT_ANYWAY;
pub const DERIVED_TITLE: &str = ob_look::words::DERIVED_TITLE;
pub const SHOW: &str = "Show";
pub const HIDE: &str = "Hide";
pub const NOT_SET: &str = "Not set";

/// Making a mod: Home's "Start something new", File ▸ New mod… and its dialog.
pub const NEW_MOD: &str = "New mod…";
pub const ADD_LANGUAGE: &str = "Add language";
pub const ADD_STRING: &str = "Add string";
pub const ADD: &str = "Add";
pub const LANGUAGE_NAME: &str = "Language name";
pub const LANGUAGE_NAME_HINT: &str = "Klingon";
pub const ADD_LANGUAGE_LINE: &str =
    "A new language starts on the English strings; translate them in the Strings table.";
pub const ADD_STRING_LINE: &str = "A string the game does not have: its label and its text in each language you write.";
pub const STRING_LABEL: &str = "Label or hash";
pub const STRING_LABEL_HINT: &str = "MY_NEW_LABEL";
pub const STRING_LANGUAGE: &str = "Language";
pub const STRING_TEXT: &str = "Text";
pub const STRING_TYPE_FIRST: &str = "Type the label of the string";
pub const STRING_NOT_A_LABEL: &str = "Not a label: letters, digits and _, or 0x and the hash";
pub const STRING_NEEDS_TEXT: &str = "Type the text in at least one language";
pub const LANGUAGE_GOES: &str = "Goes in the mod as";
pub const STRING_GOES: &str = "Written in";
pub const ADD_LANGUAGE_FIRST: &str = "Choose the Strings table first";
pub const NEW_MOD_TITLE: &str = "New mod";
pub const NEW_MOD_LINE: &str = "Move, add and hide props and make races. The game's own files stay as they are.";
pub const NAME: &str = "Name";
pub const FOLDER: &str = "Folder";
pub const NAME_HINT: &str = "Docks remix";
pub const NEW_MOD_GOES: &str = "Goes in the folder";
pub const NEW_MOD_NAME_FIRST: &str = "Type a name; the folder is made from it";
pub const START_NEW: &str = "START SOMETHING NEW";
pub const EMPTY_MAP_MOD: &str = "Empty map mod";
pub const EMPTY_MAP_MOD_LINE: &str = "Props and races, nothing else";

/// Home's start and the tutorials (`guide`).
pub const START_HERE: &str = "START HERE";
pub const PLACES: &str = "WHAT EACH PLACE DOES";
pub const TUTORIAL: &str = "Tutorial";
pub const TUTORIAL_ROW: &str = "Your first mod";
pub const TUTORIAL_ROW_LINE: &str = "Tutorial · make a mod, place a prop, drive it, share it";
pub const END_TUTORIAL: &str = "End tutorial";
pub const GO_TO_RACES: &str = "Go to Races";
pub const RACE_TUTORIAL_ROW: &str = "Make your first race";
pub const RACE_TUTORIAL_ROW_LINE: &str = "Tutorial · base track, start, race points, test, share";
pub const OPEN_SAMPLE: &str = "Open the sample";

/// Home's templates and the sample (`ob_studio::create::Template`).
pub const SPRINT_RACE: &str = "Sprint race";
pub const SPRINT_RACE_LINE: &str = "One sprint along the docks, ready to change";
pub const CIRCUIT_RACE: &str = "Circuit race";
pub const CIRCUIT_RACE_LINE: &str = "Three laps downtown, ready to change";
pub const SAMPLE: &str = "SAMPLE";
pub const SAMPLE_RACE_PACK: &str = "Sample race pack";
pub const SAMPLE_LINE: &str = "Three races with start gates and signs";
pub const STARTS_WITH: &str = "Starts with";

/// Moved here from the pages: every plain word Studio draws is in this table (the test `every_word_comes_from_the_table`).
pub const BROWSER: &str = "Browser";
pub const NO_MOD_OPEN_OPEN_ONE_ON: &str = "No mod open: open one on Home to browse the game's models and textures of its region";
pub const SEARCH_MODELS_AND_TEXTURES_BY_NAME: &str = "Search models and textures by name, 0x hash or section:1407";
pub const CHOOSE_MODELS_OR_TEXTURES_TO_FILTER: &str = "Choose Models or Textures to filter them";
pub const NOTHING_IN_THIS_REGION: &str = "Nothing in this region";
pub const DID_YOU_MEAN: &str = "Did you mean";
pub const NO_MODEL_OR_TEXTURE_MATCHES: &str = "No model or texture matches";
pub const CHOOSE_A_RESULT_TO_SEE_IT: &str = "Choose a result to see it and where it is used";
pub const OPEN_IN_LOOKS: &str = "Open in Looks";
pub const DRAWING: &str = "Drawing…";
pub const MORE: &str = "More…";
pub const NO_PICTURE: &str = "No picture";
pub const NO_MESH_HELPER: &str = "No mesh (helper)";
pub const USED_BY_MODELS: &str = "Used by models";
pub const TEXTURES: &str = "Textures";
pub const EXPORT_GLTF: &str = "Export glTF";
pub const BRING_BACK: &str = "Bring back";
pub const THIS_MOD: &str = "This mod";
/// Looks: the before / after switches under the texture's picture.
pub const SLIDER: &str = "Slider";
pub const SIDE_BY_SIDE: &str = "Side by side";
pub const SWAP_SIDES: &str = "Swap sides";
pub const HISTORY_STEP: &str = "History step";
pub const COMPARE_VERSIONS: &str = "Compare versions";
pub const CLASHES: &str = "Clashes";
pub const POSITION: &str = "Position";
pub const HEADING: &str = "Heading";
pub const HIDDEN: &str = "Hidden";
pub const PROP: &str = "Prop";
pub const RACE_TYPE: &str = "Race type";
pub const LAPS: &str = "Laps";
pub const BASE_TRACK: &str = "Base track";
pub const BACKWARD: &str = "Backward";
pub const SWITCH_DIRECTION_TIP: &str = "Run the race the other way round on its base track, as one undo step; the simulation itself changes nothing";
pub const CHECKPOINTS: &str = "Checkpoints";
pub const START_GRID: &str = "Start grid";
pub const RACE: &str = "Race";
pub const IMAGE: &str = "Image";
pub const RACE_ADDED_BY_YOU: &str = "Race · added by you";
pub const NOTHING_TO_RESET_HERE_PICK_A: &str = "Nothing to reset here: pick a value of yours";
pub const UNDONE: &str = "Undone";
pub const REDONE: &str = "Redone";
pub const NOTHING_TO_TAKE_BACK: &str = "Nothing to take back";
pub const SHOW_IN_RACES: &str = "Show in Races";
pub const SHOW_IN_HISTORY: &str = "Show in History";
pub const WORLD: &str = "← World";
pub const ESC: &str = "Esc";
pub const CHANGES: &str = "Changes";
pub const NO_MOD_OPEN_OPEN_ONE_ON_2: &str = "No mod open: open one on Home to see what it changes";
pub const EVERYTHING_THIS_MOD_CHANGES: &str = "Everything this mod changes";
pub const ONLY_WHAT_LOSES: &str = "Only what loses";
pub const ALL_VALUES: &str = "All values";
pub const ONLY_EDITED: &str = "Only edited";
pub const RESET: &str = "Reset";
pub const REMOVE: &str = "Remove";
pub const SHOW_IN_CLASHES: &str = "Show in Clashes";
pub const KEEP_YOURS: &str = "Keep yours";
pub const NOTHING_OF_YOURS_LOSES_EVERY_VALUE: &str = "Nothing of yours loses: every value you give is used in your game";
pub const NOTHING_CHANGED_YET_THE_ORIGINAL_EVERYWHERE: &str = "Nothing changed yet: the original everywhere";
pub const NO_VALUES_DIFFER: &str = "No values differ";
pub const THE_STACK_AS_COLUMNS_IN_YOUR: &str = "· the stack as columns, in your game's order";
pub const IN_YOUR_GAME: &str = "In your game";
pub const INSPECTOR: &str = "Inspector";
pub const ORIGINAL: &str = "Original";
pub const YOURS: &str = "Yours";
pub const CHANGED_IN: &str = "Changed in";
pub const TOUCHES: &str = "Touches";
pub const RETURN_TO_ORIGINAL: &str = "Return to original";
pub const PICK_SEVERAL_ROWS_SHIFT_OR_A: &str = "Pick several rows (Shift+↓, or A on each with the pad) to reset them in one step.";
pub const RACES: &str = "Races";
pub const PROPS: &str = "Props";
pub const CARS: &str = "Cars";
pub const PRESET_CARS: &str = "Preset cars";
pub const DATA: &str = "Data";
pub const SEARCH: &str = "Search";
pub const NO_MOD_OPEN_OPEN_ONE_ON_3: &str = "No mod open: open one on Home to see its data";
pub const THIS_MOD_GIVES_NO_VALUES_OF: &str = "This mod gives no values of this kind yet";
pub const NO_ROW_MATCHES_THE_SEARCH: &str = "No row matches the search";
pub const FILL: &str = "Fill";
pub const CELLS: &str = "Cells";
pub const PASTE: &str = "Paste";
pub const NOT_CHANGED: &str = "Not changed";
pub const NOT_PASTED: &str = "Not pasted";
pub const NOT_IMPORTED: &str = "Not imported";
pub const COPIED: &str = "Copied";
pub const NOTHING_TO_CHANGE: &str = "Nothing to change";
pub const TABLE_WRITTEN_TO: &str = "Table written to";
pub const EXPORT_TABLE: &str = "Export table";
pub const IMPORT_TABLE: &str = "Import table";
pub const TAKES_IT_BACK: &str = "Ctrl+Z takes it back";
pub const NO_TABLE_FILE_YET: &str = "Export the table first: the file it brings back is not there yet";
pub const SELECT_MODE_ON: &str = "Selecting: arrows extend the selection, Back ends it";
pub const SELECT_MODE_OFF: &str = "Selecting ended";
pub const IN_CHANGES: &str = "In Changes";
pub const MAKE_A_MOD: &str = "Make a mod";
pub const GO_TO_A_STREET: &str = "Go to a street";
pub const PLACE_A_PROP: &str = "Place a prop";
pub const DRIVE_IT: &str = "Drive it";
pub const CHOOSE_A_BASE_TRACK: &str = "Choose a base track";
pub const PLACE_THE_START: &str = "Place the start";
pub const ADD_RACE_POINTS: &str = "Add race points";
pub const TEST_THE_RACE: &str = "Test the race";
pub const SHARE_IT: &str = "Share it";
pub const YOUR_FIRST_RACE_IS_DONE: &str = "Your first race is done";
pub const YOUR_FIRST_MOD_IS_DONE: &str = "Your first mod is done";
pub const TAKE_ME_THERE: &str = "Take me there";
pub const PLACE_A_CONE: &str = "Place a cone";
pub const DRIVE_HERE: &str = "Drive here";
pub const GO_TO_THE_DOCKS: &str = "Go to the docks";
pub const ADD_THEM_AHEAD: &str = "Add them ahead";
pub const TEST_RACE: &str = "Test race";
pub const GO_TO_MOD: &str = "Go to Mod";
pub const CLOSE: &str = "Close";
pub const MY_FIRST_MOD: &str = "My first mod";
pub const MY_FIRST_RACE: &str = "My first race";
pub const HERE_STREET_LEVEL_A_PLACE_TO: &str = "Here: street level, a place to start";
pub const MAKE_A_RACE_FIRST_GO_TO: &str = "Make a race first: Go to the docks, or Test › New race";
pub const START_LINE_PLACED_THE_CARS_LINE: &str = "Start line placed: the cars line up behind it, facing down the road";
pub const PLACE_THE_START_LINE_FIRST: &str = "Place the start line first";
pub const NO_GROUND_IN_VIEW_PRESS_TAKE: &str = "No ground in view: press Take me there, or fly down to a street";
pub const NO_CONE_IN_THIS_CITY_DRAG: &str = "No cone in this city: drag a prop from the Prop browser";
pub const NONE_YET_THE_ORIGINAL_EVERYWHERE: &str = "None yet · the original everywhere";
pub const AUTHOR: &str = "Author";
pub const DESCRIPTION: &str = "Description";
pub const FILES: &str = "Files";
pub const EXPORT_TO: &str = "Export to";
pub const YOURS_WINS: &str = "Yours wins";
pub const THE_ORIGINAL_STAYS: &str = "The original stays";
pub const NOT_EXPORTED: &str = "Not exported";
pub const NOT_READY_TO_SHARE_YET_SEE: &str = "Not ready to share yet: see the list";
pub const SAY_WHERE_TO_EXPORT_TO: &str = "Say where to export to";
pub const MOD: &str = "Mod";
pub const NONE_WITH_THE_MODS_IN_YOUR: &str = "None with the mods in your game";
pub const RAIL: &str = "Rail";
pub const ADDRESS: &str = "Address";
pub const TOOLBAR: &str = "Toolbar";
pub const LEFT_PANEL: &str = "Left panel";
pub const VIEW: &str = "View";
pub const RIGHT_DOCK: &str = "Right dock";
pub const BOTTOM_DOCK: &str = "Bottom dock";
pub const ENTER: &str = "Enter";
pub const SELECT: &str = "Select";
pub const TAKE_THE_FOCUSED_ITEM: &str = "Take the focused item";
pub const BACK: &str = "Back";
pub const ONE_LEVEL_OUT_MENU_FIELD_ROW: &str = "One level out: menu, field, row, area, then the page's back link";
pub const SHIFT_F10_MENU_KEY: &str = "Shift+F10 / Menu key";
pub const MENU: &str = "Menu";
pub const THE_FOCUSED_THING_S_MENU_UNDO: &str = "The focused thing's menu: undo, redo, test here, reset (on Changes), copy address";
pub const CTRL_K: &str = "Ctrl+K";
pub const FIND: &str = "Find";
pub const FIND_NAMES_COMMANDS_PLACES_AND_PASTED: &str = "Find names, commands, places and pasted addresses";
pub const CTRL_PGUP_CTRL_PGDN: &str = "Ctrl+PgUp / Ctrl+PgDn";
pub const WORKSPACE: &str = "Workspace";
pub const THE_WORKSPACE_ABOVE_OR_BELOW_ON: &str = "The workspace above or below on the rail";
pub const CTRL_1_CTRL_0_CTRL: &str = "Ctrl+1 … Ctrl+0, Ctrl+,";
pub const A_WORKSPACE_BY_ITS_NUMBER_ON: &str = "A workspace by its number on the rail; Ctrl+, opens Settings";
pub const F6_SHIFT_F6: &str = "F6 / Shift+F6";
pub const AREA: &str = "Area";
pub const THE_NEXT_OR_PREVIOUS_AREA_RAIL: &str = "The next or previous area: rail, address, toolbar, left panel, view, right dock, bottom dock";
pub const TAB_ARROWS: &str = "Tab / arrows";
pub const MOVE: &str = "Move";
pub const BETWEEN_THE_CONTROLS_OF_AN_AREA: &str = "Between the controls of an area, in reading order";
pub const TEXT: &str = "← →";
pub const CHANGE: &str = "Change";
pub const CHANGE_A_VALUE_BY_ITS_NUDGE: &str = "Change a value by its nudge step (Shift: ten steps)";
pub const TEST: &str = "Test";
pub const TEST_WHAT_THE_TEST_BUTTON_NAMES: &str = "Test again what you last chose to test (the status bar names it)";
pub const ALT: &str = "Alt+←";
pub const LAST_PLACE: &str = "Last place";
pub const BACK_TO_THE_LAST_PLACE_FORWARD: &str = "Back to the last place (forward: Alt+→)";
pub const FORWARD_AGAIN: &str = "Forward again";
pub const NEXT_PLACE: &str = "Next place";
pub const ALT_2: &str = "Alt+→";
pub const CTRL_L: &str = "Ctrl+L";
pub const SHOW_THE_ADDRESS_TO_EDIT_OR: &str = "Show the address to edit or paste; Enter goes there";
pub const CTRL_SHIFT_C: &str = "Ctrl+Shift+C";
pub const CTRL_SHIFT_L: &str = "Ctrl+Shift+L";
pub const CTRL_SHIFT_N: &str = "Ctrl+Shift+N";
pub const COPY_THE_FOCUSED_ITEM_S_ADDRESS: &str = "Copy the focused item's address";
pub const CTRL_D: &str = "Ctrl+D";
pub const WHAT_THE_OPEN_MOD_CHANGES_VALUE: &str = "What the open mod changes, value by value, and which mod wins";
pub const CTRL_G: &str = "Ctrl+G";
pub const CTRL_J: &str = "Ctrl+J";
pub const CTRL_U: &str = "Ctrl+U";
pub const YOUR_PROPS_AND_RACES_AS_A: &str = "Your props and races as a table: sort, search, edit a cell";
pub const CTRL_N: &str = "Ctrl+N";
pub const MAKE_A_NEW_MAP_MOD_HOME: &str = "Make a new map mod (Home: Empty map mod)";
pub const DO_THE_TUTORIAL_S_STEP_HOME: &str = "Do the tutorial's step (Home's card holds it for the pad); starts the tutorial";
pub const CTRL_Z: &str = "Ctrl+Z";
pub const UNDO: &str = "Undo";
pub const TAKE_BACK_THE_LAST_STEP_DECK: &str = "Take back the last step (Deck: L4)";
pub const CTRL_Y: &str = "Ctrl+Y";
pub const REDO: &str = "Redo";
pub const MAKE_IT_AGAIN_DECK_R4: &str = "Make it again (Deck: R4)";
pub const RMB_WASD: &str = "RMB + WASD";
pub const FLY: &str = "Fly";
pub const MOVE_AND_LOOK_IN_THE_3D: &str = "Move and look in the 3D view while it has focus";
pub const THAT_RUN_IS_THE_ONE_SHOWN: &str = "That run is the one shown: pick another to compare it with";
pub const DRIVE_TO_RECORD: &str = "Drive to record";
pub const START_THE_GAME_ON_THE_CHOSEN: &str = "Start the game on the chosen race (or from the camera's spot), drive it yourself, and keep the drive here as a run";
pub const ENTER_OPEN_IT_C_COMPARE_WITH: &str = "Enter: open it · C: compare with the run shown · R: replay check · T: take over here · G: race against it · M: make a race from it · F2: rename · Delete: delete";
/// The cross-rate replay check, Take over here and the problem marks (Runs; `runs replay-check`, `runs note`).
pub const REPLAY_CHECK: &str = "Replay check";
pub const REPLAY_CHECK_HOVER: &str = "Replay this run from its inputs at 30, 60, 120 and 200 frames a second and compare it tick for tick (R)";
pub const REPLAY_CHECKING: &str = "Replay check under way";
pub const REPLAY_PASSES: &str = "Passes the replay check";
pub const REPLAY_DIFFERS: &str = "Replay check: differs";
pub const REPLAY_STOPPED: &str = "Replay check: a replay stopped early";
pub const REPLAY_CANNOT: &str = "Cannot be replayed";
pub const TAKE_OVER_HERE: &str = "Take over here";
pub const TAKE_OVER_HOVER: &str = "Start the game at the timeline's point of this run, replayed to there, and drive on from it yourself (T); the drive is kept as a new run";
pub const TAKE_OVER_OPEN_FIRST: &str = "Open the run and move its timeline to the point to take over at";
pub const RACE_NEEDS_THE_CHECK: &str = "Only a run that passes the replay check is offered as a ghost: run Replay check (R) first";
pub const MARKS: &str = "Problem marks";
pub const MARK_AT: &str = "Mark at";
pub const SHOULD_BE_HERE: &str = "Should be here";
pub const SHOULD_BE_HERE_HINT: &str = "What should be here (Enter keeps it)";
pub const GO_TO_MARK: &str = "Go to";
pub const RACE_AGAINST_IT: &str = "Race against it";
pub const START_A_TEST_RACE_WITH_THIS_RUN: &str = "Start a test race in the game with this run as a see-through car (G)";
pub const CANNOT_RACE_AGAINST: &str = "Cannot race against";
/// A race made from a driven line (Runs, `runs race`).
pub const MAKE_A_RACE_FROM_THIS_RUN: &str = "Make a race from the line this run drove: its start, checkpoints at the road's junctions and its finish, in the direction it went; edit it in Races (M)";
pub const CANNOT_MAKE_A_RACE: &str = "Cannot make a race from";
pub const NO_MOD_TO_MAKE_A_RACE_IN: &str = "Open a mod to make a race in";
/// "Made race <name> from <run>: <n> checkpoints, <m> m".
pub fn made_a_race(name: &str, run: &str, checkpoints: usize, metres: f32) -> String {
    format!("Made race {name} from {run}: {checkpoints} checkpoints, {metres:.0} m (Races to edit it, Ctrl+Z takes it back)")
}
/// Live telemetry (Runs, `--telemetry`).
pub const SEND_TELEMETRY: &str = "Send telemetry";
pub const SEND_TELEMETRY_HOVER: &str = "While a test run is open the game sends each tick's speed, position, gear, rpm, pedals and state hash as one JSON line over UDP to this port on this computer (not beyond it). Off unless you turn it on; it changes nothing in the run";
pub const TELEMETRY_PORT: &str = "Port";
pub const TELEMETRY_PORT_BAD: &str = "A port is 1 to 65535";
pub const RENAME: &str = "Rename";
pub const CANCEL: &str = "Cancel";
/// The Validation tab while the placement and collision checks run, and after one was cancelled.
pub const CHECKING_PLACEMENT: &str = "Checking placement and collision";
pub const CHECK_AGAIN: &str = "Check again";
pub const DELETE: &str = "Delete";
pub const KEEP: &str = "Keep";
pub const SHOW_IT_IN_THE_VIEW_ENTER: &str = "Show it in the view (Enter)";
pub const OPEN: &str = "Open";
pub const COMPARE: &str = "Compare";
pub const STOP_COMPARING: &str = "Stop comparing";
pub const DRAW_IT_AS_GHOSTS_OVER_THE: &str = "Draw it as ghosts over the run shown (C)";
pub const HELP: &str = "Help";
pub const GO: &str = "Go";
pub const EDIT: &str = "Edit";
pub const FILE: &str = "File";
pub const DATA_SHOWS_A_MOD_OPEN_ONE: &str = "Data shows a mod: open one first";
pub const CHANGES_SHOWS_A_MOD_OPEN_ONE: &str = "Changes shows a mod: open one first";
pub const CHANGES_HAS_NO_ENTRY_FOR_THAT: &str = "Changes has no entry for that row";
pub const CHOOSE_A_MODEL_TO_EXPORT_IT: &str = "Choose a model to export it: textures have no glTF";
pub const CHOOSE_A_MODEL_TO_BRING_BACK: &str = "Choose a model to bring back: textures have no glTF";
pub const FIND_2: &str = "Find…";
pub const CONTROLS: &str = "Controls";
pub const MAP_EDITOR: &str = "Map editor";
pub const NONE_YET: &str = "None yet";
pub const TEST_F5: &str = "Test  F5";
/// Test ▸ Test again (F5): the test target that stays, and what the status bar names it with.
/// The Stack chip ("2 mods": that many enabled mods change this value) and what it opens.
pub fn stack_chip(n: usize) -> String {
    format!("{n} mods")
}
pub fn stack_tip(n: usize) -> String {
    format!("{n} of your enabled mods change this value. Click to see them on the Changes page: the original, yours, each other mod's, and which one wins.")
}
pub const SHOW_THE_STACK: &str = "Show the stack";
pub const NO_STACK_HERE: &str = "No other enabled mod changes this value";
pub const TEST_AGAIN: &str = "Test again";
pub const NOTHING_TO_TEST_YET: &str = "Nothing to test yet: choose Test race in Races or Drive here in World, then F5 tests it again";
pub const OPEN_A_MOD_TO_TEST: &str = "Open a mod to test it";
/// The status bar's target: "F5: Test race 'Docks sprint'", "F5: Drive here (120, -40)", then the car and clock.
pub fn f5_race(name: &str) -> String {
    format!("F5: {TEST_RACE} '{name}'")
}
pub fn f5_here(x: f32, y: f32) -> String {
    format!("F5: {DRIVE_HERE} ({x:.0}, {y:.0})")
}
pub fn f5_car(car: &str) -> String {
    format!(" · {car}")
}
pub fn f5_clock(seconds: f32) -> String {
    format!(" · clock {seconds:.0}")
}
pub const JOBS: &str = "Jobs";
pub const LOG: &str = "Log";
pub const HISTORY: &str = "History";
pub const SHIFT_F5: &str = "Shift+F5";
pub const COMPARE_WITH_THE_RUN_SHOWN: &str = "Compare with the run shown";
pub const HOME: &str = "Home";
pub const WORLD_2: &str = "World";
pub const SETTINGS: &str = "Settings";
pub const YOUR_MODS_AND_WHERE_TO_START: &str = "Your mods, and where to start";
pub const MOVE_ADD_AND_HIDE_PROPS_IN: &str = "Move, add and hide props in the city, and drive there";
pub const MAKE_A_RACE_START_CHECKPOINTS_FINISH: &str = "Make a race: start, checkpoints, finish; test and simulate it";
pub const FIND_THE_GAME_S_MODELS_AND: &str = "Find the game's models and textures by name, and where each is used";
pub const PLAY_A_RECORDED_RUN_BACK_READ: &str = "Play a recorded run back, read its telemetry, compare two runs";
pub const EVERYTHING_YOUR_MOD_CHANGES_AND_WHICH: &str = "Everything your mod changes, and which mod wins";
pub const ITS_DETAILS_WHETHER_IT_IS_READY: &str = "Its details, whether it is ready to share, and Export";
pub const STUDIO_S_OWN_SETTINGS: &str = "Studio's own settings";
pub const TELEMETRY: &str = "Telemetry";
pub const THE_MOD_IS_NOT_OPEN_IN: &str = "The mod is not open in the map editor";
pub const A_PROP_S_ADDRESS_IS_REGION: &str = "A prop's address is region/section/index";
pub const NO_SUCH_PROP_IN_THIS_REGION: &str = "No such prop in this region";
pub const NO_SUCH_RACE_IN_THIS_MOD: &str = "No such race in this mod";
pub const ROW_SAVED: &str = "Saved";
pub const ROW_OPEN_FOR: &str = "Open for";
pub const ROW_YOUR_MODS: &str = "Your mods";
pub const AUTOMATICALLY: &str = "Automatically";

/// The row under Open for when another program has the mod.
pub fn looking_only_row(who: &str) -> String {
    format!("Looking only · {who} has it")
}

/// Every word above, for the tests.
pub const SEARCH_SOUNDS_BY_BANK_OR_NAME: &str = "Search sounds by bank or name";
pub const SEARCH_LINES_BY_WORDS: &str = "Search a language's lines by words, 0x hash or label";
pub const ENTER_PLAYS_A_SOUND: &str = "Enter plays a sound, Ctrl+E writes it as a WAV";
pub const GAME_HAS_NO_SOUND_BANKS: &str = "The game has no sound banks here";
pub const NO_SOUND_MATCHES: &str = "No sound matches";
pub const NO_LINES_IN_THIS_LANGUAGE: &str = "No lines in this language file";
pub const NO_LINE_MATCHES: &str = "No line matches";
pub const CHOOSE_A_MODEL_OR_SOUND_TO_EXPORT: &str = "Choose a model or a sound to export it: textures and lines have no file";
pub const EXPORT_AREA: &str = "Export area";
pub const PLAY: &str = "Play";
pub const EXPORT_WAV: &str = "Export WAV";
pub const NOT_DECODABLE: &str = "Not decodable: only the banks' own codec plays";
pub const LANGUAGE_FILES_NEED_GAME: &str = "The language files are read when the game folder is set";
pub const GAME_FOLDER_NOT_SET: &str = "The game folder is not set: the launcher's setup has it";
pub const LOOKS: &str = "Looks";
pub const PAINT_THE_GAME_S_TEXTURES_IN_YOUR: &str = "Paint the game's textures in your own program, before and after";
pub const OPEN_IN_PAINT_PROGRAM: &str = "Open in paint program";
pub const REPAINT_FROM_BLANK: &str = "Repaint from blank";
pub const PICK_IN_THE_3D_VIEW: &str = "Pick in the 3D view";
pub const SEARCH_TEXTURES_BY_NAME_OR_HASH: &str = "Search the region's textures by name or hash";
pub const NO_MOD_OPEN_OPEN_ONE_FOR_LOOKS: &str = "No mod open: open one on Home to paint the textures of its region";
pub const NOTHING_PAINTED_YET: &str = "This mod paints no texture yet: search for one above and open it in your paint program";
pub const NO_TEXTURE_MATCHES: &str = "No texture matches";
pub const DERIVED: &str = "Derived";
pub const YOUR_OWN: &str = "Your own";
pub const CHOOSE_A_TEXTURE_TO_SEE_IT: &str = "Choose a texture to see it before and after";
pub const NOT_PAINTED_YET: &str = "Not painted yet";
pub const NOT_IN_THIS_REGION: &str = "The region you edit does not use it";
pub const MADE_FROM_THE_GAME_S_PIXELS: &str = "Made from the original game's pixels: Studio warns before you share this mod";
pub const YOUR_OWN_PIXELS: &str = "Your own pixels: nothing from the original game";
pub const NOT_WATCHING: &str = "Not watching: open a texture again to watch its saves";
pub const OPEN_A_TEXTURE_TO_WATCH: &str = "Open a texture in your paint program: each save becomes one step of the history";
pub const ONLY_WORLD_TEXTURES: &str = "Only the region's world textures can be painted here";
pub const CLICK_A_SURFACE_TO_OPEN_ITS_TEXTURE: &str = "Click a surface in the 3D view to open its texture in Looks · Esc cancels";
pub const NO_SURFACE_UNDER_THAT_CLICK: &str = "No surface under that click: nothing was picked";
pub const PICK_CANCELLED: &str = "Pick cancelled";

/// Looks: the title line, "3 painted · 412 textures in L4RA".
pub fn looks_sub(painted: usize, textures: usize, region: &str) -> String {
    format!("{painted} painted · {textures} textures in {region}")
}
/// The mod's UI art (HUD and Looks sub-lines): how many UI textures and fonts its folder replaces.
pub fn ui_art_sub(textures: usize, fonts: usize) -> String {
    let t = if textures == 1 { "1 UI texture".to_string() } else { format!("{textures} UI textures") };
    let f = if fonts == 1 { "1 font".to_string() } else { format!("{fonts} fonts") };
    format!("{t}, {f}")
}
pub const UI_ART: &str = "UI art from this mod";
/// Looks: how many models draw a texture.
pub fn models(n: usize) -> String {
    match n {
        0 => "unused".to_string(),
        1 => "1 model".to_string(),
        n => format!("{n} models"),
    }
}
/// Looks: a texture's kind line.
pub fn texture_line(w: u32, h: u32, id: &str) -> String {
    format!("Texture · {w}×{h} · {id}")
}
/// Looks: the sections a texture is seen in.
pub fn seen_in(sections: Vec<String>, n: usize) -> String {
    const SHOWN: usize = 6;
    let v: Vec<String> = sections.into_iter().take(SHOWN).collect();
    if n > SHOWN { format!("Seen in sections: {} … (+{})", v.join(", "), n - SHOWN) } else { format!("Seen in sections: {}", v.join(", ")) }
}
/// Looks: where the work file is.
pub fn work_file_line(rel: &str) -> String {
    format!("Work file: {rel}")
}
/// Looks: what opening a texture did.
pub fn opened_line(name: &str, path: &str) -> String {
    format!("Opened {name} in your paint program ({path}): each save is one step of the history")
}
/// Looks: the watcher runs; the last take-in when there is one.
pub fn watching_line(last: Option<&str>) -> String {
    match last {
        Some(l) => format!("Watching · last save taken in: {l}"),
        None => "Watching · waiting for the first save".to_string(),
    }
}
/// Looks: what went wrong with a save.
pub fn watch_error(e: &str) -> String {
    format!("Not taken in: {e}")
}

pub const SOUND: &str = "Sound";
/// View menu: marks the road nearest the selection (else the camera) and goes to it.
pub const SHOW_NEAREST_ROAD: &str = "Show nearest road";

/// The collision layer: what a click names.
pub const COLLISION_SURFACE: &str = "Surface";
pub const COLLISION_BARRIER_GROUP: &str = "Barrier group";
pub const COLLISION_NEXT_TO: &str = "Next to the prop";
pub const COLLISION_NO_PROP: &str = "No prop nearby";
pub const COLLISION_ADDED_PROP: &str = "An added prop";
pub const COLLISION_MOVED_PROP: &str = "A moved prop";
pub const COLLISION_DRAWN_BY_MOD: &str = "Drawn by this mod";
pub const COLLISION_ROAD_FLOOR: &str = "A road floor";
pub const COLLISION_FLOOR_OFF: &str = "A floor that is not ground";

/// Settings ▸ UI size, High contrast and Reduced motion (the window's own settings, kept for every mod).
pub const UI_SIZE: &str = "UI SIZE";
pub const UI_SIZE_LINE: &str = "Auto sizes the window's text and shapes to the screen. A fixed size keeps it, as far as the window has room. Only Studio's window changes, never the game.";
pub const UI_SIZE_AUTO: &str = "Auto";
pub const HIGH_CONTRAST: &str = "HIGH CONTRAST";
pub const HIGH_CONTRAST_LINE: &str = "A black page, white text, stronger lines, and status colours that stay apart for colour blindness. Statuses always carry a shape or words as well.";
pub const REDUCED_MOTION: &str = "REDUCED MOTION";
pub const REDUCED_MOTION_LINE: &str =
    "Nothing in the window turns or fades: busy marks stand still and panels change at once.";
pub const PERF_OVERLAY: &str = "PERFORMANCE OVERLAY";
pub const PERF_OVERLAY_LINE: &str = "Shows what building each frame costs and, while the window repaints, the frame rate and frame times, at the top right under the menu bar. Off until you turn it on; while it is off nothing of it runs. Only Studio's window, never the game.";
pub const PERF_BUILD: &str = "Frame build";
pub const PERF_RATE: &str = "Frame rate";
pub const PERF_SLOW: &str = "Slowest 1 in 100";
pub const PERF_MAX: &str = "Longest";
pub const PERF_RESTING: &str = "Resting: nothing changes";
pub const OFF: &str = "Off";
pub const FORWARD: &str = "Forward";
pub const SHOW_PANEL: &str = "Show panel";
pub const RESIZE_PANEL: &str = "Resize panel";
pub const RESULT: &str = "Result";
pub const CELL: &str = "Cell";
pub const VALUE: &str = "Value";
/// On, as the settings' switches say it.
pub const ON: &str = IN_GAME_ON_SHORT;
/// A status mark's name: said in words wherever a screen reader or a tooltip needs it, and the shape's name.
pub const MARK_OK: &str = "Passed";
pub const MARK_INFO: &str = "Note";
pub const MARK_WARN: &str = "Warning";
pub const MARK_ERROR: &str = "Problem";
pub const MARK_BUSY: &str = "Working";
/// The test window's notice when the linked game stopped with an error (docs/modding/studio.md, "When the game stops").
pub const GAME_STOPPED: &str = "The game stopped";
pub const GAME_LAST_LOG_LINES: &str = "The game's last log lines";
pub const GAME_NO_LOG_LINES: &str = "The game wrote no log lines before it stopped";
pub const OPEN_LOG: &str = "Open log";
pub const SAVE_SUPPORT_FILE: &str = "Save support file";
pub const SAVING_SUPPORT_FILE: &str = "Saving the support file…";
/// The status line after a stop: "The game stopped: <message>".
pub fn game_stopped_line(message: &str) -> String {
    format!("{GAME_STOPPED}: {message}")
}
/// The notice's line for how the game's process ended ("exit status: 101").
pub fn game_ended_with(how: &str) -> String {
    format!("The game's process ended with {how}")
}
pub fn support_file_saved(path: &str) -> String {
    format!("Support file saved: {path}")
}
pub fn support_file_failed(why: &str) -> String {
    format!("The support file was not saved: {why}")
}
pub fn log_not_opened(why: &str) -> String {
    format!("The log was not opened: {why}")
}
pub const NO_LOG_FILE: &str = "The game wrote no log file";

pub const REPAIR: &str = "Repair";
pub const REPAIR_TITLE: &str = "This mod needs a repair";
pub const CANNOT_READ_TITLE: &str = "This mod does not read";
pub const REPAIR_LINE: &str = "Repair puts the file right as one step you can undo; nothing else in the mod changes.";
pub const REPAIRED_TITLE: &str = "Repaired";
pub const REPAIR_REPORT: &str = "Repair report";
pub const NOT_REPAIRED: &str = "Not repaired";
pub const CONVERT_FROM: &str = "Convert from";
pub const CONVERT_A_PACK: &str = "Convert";
pub const CONVERT_OLD_MOD: &str = "Convert an old map mod or texture pack";
pub const CONVERT_AGAIN: &str = "Convert again to convert them anyway.";
pub const CONVERT_FROM_HINT: &str = "A folder or .zip of an old mod or pack";
pub const CONVERT_NEEDS_FROM: &str = "Say what to convert: the folder or .zip of an old map mod or texture pack";
pub const EDIT_REPORT: &str = "Edit report";
pub const EDIT_REPORT_NOT_MADE: &str = "The edit report could not be made";
pub const BROWSER_TAB_HINT: &str = "Press Enter to search the game's models and textures here";

pub const HUD: &str = "HUD";
pub const HUD_STEP_START: &str = "Start the HUD from the native layout";
pub const SEE_THE_HUD_ON_EVERY_SCREEN_SHAPE: &str = "See the HUD on every screen shape and place its parts";
pub const NO_MOD_OPEN_OPEN_ONE_FOR_HUD: &str = "No mod open: open one on Home to lay out its HUD";
pub const THE_HUD_NEEDS_THE_GAME_FOLDER: &str = "The game folder is not known: choose it once in the launcher to see the HUD.";
pub const READING_THE_GAME_S_HUD: &str = "Reading the game's HUD…";
pub const THE_GAME_S_HUD_DID_NOT_LOAD: &str = "The game's HUD did not load:";
pub const SCREEN: &str = "Screen";
pub const START_FROM_THE_NATIVE_LAYOUT: &str = "Start from the native layout";
pub const THE_LAYOUT_HAS_ITS_OWN_FILE: &str = "This mod has its own HUD layout";
pub const ELEMENTS: &str = "ELEMENTS";
pub const NO_ELEMENTS_SHOWN: &str = "Nothing to show for this race";
pub const PICK_AN_ELEMENT: &str = "Pick an element in the list or the picture.";
pub const MOVE_RIGHT: &str = "Move right";
pub const MOVE_DOWN: &str = "Move down";
pub const SIZE: &str = "Size";
pub const SHOWN: &str = "Shown";
pub const YES: &str = "Yes";
pub const NO: &str = "No";
pub const STICKS_TO: &str = "Sticks to";
pub const THE_ORIGINAL_S_RULE: &str = "The original's rule";
pub const HUD_FIELDS_HINT: &str = "Enter opens the fields; ← → change one, Shift ten at a time; Esc goes back.";
pub const LEFT: &str = "Left";
pub const RIGHT: &str = "Right";
pub const TOP: &str = "Top";
pub const BOTTOM: &str = "Bottom";
pub const CENTRE: &str = "Centre";
/// The HUD workspace: the race modes it can show, in the order ◀ ▶ walk them.
pub const FREE_ROAM_AND_CIRCUITS: &str = "Free roam and circuits";
pub const DRAG_RACE: &str = "Drag";
pub const DRIFT_RACE: &str = "Drift";
pub const STREET_X_RACE: &str = "Street X";
pub const RACE_MODES: [&str; 4] = [FREE_ROAM_AND_CIRCUITS, DRAG_RACE, DRIFT_RACE, STREET_X_RACE];
/// The HUD workspace's sub-line.
pub fn hud_sub(entries: usize) -> String {
    match entries {
        0 => "the original's layout".to_string(),
        1 => "1 object changed".to_string(),
        n => format!("{n} objects changed"),
    }
}
/// The Agents page and the Mod page's version-control row (docs/modding/studio.md, "Agents").
pub const AGENTS: &str = "Agents";
pub const CONNECT_AN_AGENT_SEE_WHAT: &str = "Connect an AI agent, see what it did, accept its suggestions";
pub const AGENTS_SHOW_A_MOD_OPEN_ONE: &str = "Agents work on a mod: open one on Home";
pub const AGENTS_MAY: &str = "Agents may";
pub const MODE_READ_ONLY: &str = "Read only";
pub const MODE_SUGGEST: &str = "Suggest edits";
pub const MODE_WRITE: &str = "Edit directly";
pub const MODE_READ_ONLY_LINE: &str = "An agent can look at the mod and change nothing.";
pub const MODE_SUGGEST_LINE: &str = "An agent's edits wait here until you accept them, one by one.";
pub const MODE_WRITE_LINE: &str = "An agent's edits are made at once, each one a step of the history. Undo takes them back.";
pub const AGENT_RIGHTS_NOTE: &str = "An agent on your computer has your rights. Studio limits what its tools do in this mod, not what the agent can do another way.";
pub const CONNECT_AN_AGENT: &str = "Connect an agent";
pub const CONNECT_LINE: &str = "Paste this command into your agent's list of MCP servers, or the JSON under it.";
pub const COPY_COMMAND: &str = "Copy command";
pub const COPY_AS_JSON: &str = "Copy as JSON";
pub const STOP_AGENTS: &str = "Stop agents";
pub const LET_AGENTS_WORK_AGAIN: &str = "Let agents work again";
pub const STOP_AGENTS_LINE: &str = "Every call of a connected agent is refused until you let it work again.";
pub const AGENTS_ARE_STOPPED: &str = "Agents are stopped: every call is refused";
pub const SUGGESTIONS: &str = "Suggestions";
pub const NO_SUGGESTIONS_WAITING: &str = "No suggestions waiting";
pub const ACCEPT: &str = "Accept";
pub const REJECT: &str = "Reject";
pub const THIS_SESSION: &str = "This session";
pub const NO_AGENT_YET: &str = "No agent has connected to this mod yet";
pub const SUGGESTION_ARROWS_LINE: &str = "← → choose Accept or Reject, Enter does it";
pub const NOT_MADE: &str = "Not made";
pub const VERSION_CONTROL: &str = "Version control";
pub const USE_VERSION_CONTROL: &str = "Use version control";
pub const VERSION_CONTROL_READY: &str = "Ready for git";
pub const VERSION_CONTROL_NOT_SET: &str = "Not set up · Use version control";
pub const VERSION_CONTROL_NEEDS: &str = "Needs its lines · Use version control";
pub const VERSION_CONTROL_NO_REPO: &str = "Files in place · run git init in the folder";
pub const VERSION_CONTROL_DONE: &str = "Ready for git: run git init in the mod's folder if you have not yet";
pub const MAKING_THE_EDIT: &str = "Making the edit…";
pub const STEP: &str = "Step";
pub const CONFLICTS: &str = "Conflicts";
pub const EXTENSIONS: &str = "Extensions";
pub const CTRL_H: &str = "Ctrl+H";
pub const CTRL_M: &str = "Ctrl+M";
pub const CONFLICTS_WHAT: &str = "What a git merge of your mod could not decide: keep ours, take theirs or type a value";
pub const EXTENSIONS_WHAT: &str = "Install, turn off and remove what others made for Studio";
pub const CONFLICTS_SHOW_A_MOD_OPEN_ONE: &str = "Conflicts belong to a mod: open one on Home";
pub const CONFLICTS_NOTE: &str = "A git merge found a field both sides changed. The file keeps ours so it still reads; decide each one. Every decision is a step of the history.";
pub const NO_CONFLICTS: &str = "No conflicts: the last merge settled every field";
pub const KEEP_OURS: &str = "Keep ours";
pub const TAKE_THEIRS: &str = "Take theirs";
pub const BASE: &str = "Base";
pub const OURS: &str = "Ours";
pub const THEIRS: &str = "Theirs";
pub const NOT_THERE: &str = "(not there)";
pub const INSTALL_AN_EXTENSION: &str = "INSTALL AN EXTENSION";
pub const EXTENSIONS_NOTE: &str = "An extension is a folder or .zip made by someone else. It holds data and command lines, never code that runs in Studio; nothing runs when it is installed, and a command starts only when you start it.";
pub const INSTALL_FROM: &str = "Install from";
pub const INSTALL_FROM_HINT: &str = "A folder or .zip: type its path";
pub const SHOW_WHAT_IT_ADDS: &str = "Show what it adds";
pub const INSTALL_THIS: &str = "Install this extension?";
pub const INSTALL: &str = "Install";
pub const INSTALLED: &str = "Installed";
pub const NO_EXTENSIONS: &str = "No extensions installed";
pub const TURN_ON: &str = "Turn on";
pub const TURN_OFF: &str = "Turn off";
pub const REMOVED: &str = "Removed";
pub const ENTER_AGAIN_TO_REMOVE: &str = "Press Enter again to remove";
pub const SAY_WHAT_TO_INSTALL: &str = "Type the extension's folder or .zip first";
pub const DECIDE_THEM_CTRL_M: &str = "Decide them in Conflicts (Ctrl+M)";
pub const VERSION_CONTROL_NO_DRIVER: &str = "Files in place, merge driver not set · Use version control";
pub const AGENTS_ROW_VALUE: &str = "Connect an agent · what it did · suggestions";
/// The Automation page (docs/modding/studio-automation.md): tools, templates, forms, check rules, script lines.
pub const AUTOMATION: &str = "Automation";
pub const AUTOMATION_WHAT: &str = "Your mod's tools, forms, templates and check rules; any step as a command line";
pub const AUTOMATION_SHOW_A_MOD_OPEN_ONE: &str = "Automation works on a mod: open one on Home";
pub const AUTOMATION_ROW_VALUE: &str = "Tools · templates · forms · rules · script lines";
pub const TOOLS: &str = "Tools";
pub const NO_TOOLS: &str = "No tools. A tool is a file in the mod's studio/tools folder or in Studio's own folder.";
pub const TOOL_READS: &str = "Reads";
pub const TOOL_MAY_CHANGE: &str = "May change";
pub const TOOL_CHANGES_NOTHING: &str = "Changes nothing";
pub const TOOL_ON_THE_SELECTION: &str = "Works on the selection";
pub const TOOL_ENTER_AGAIN: &str = "Press Enter again to run it";
pub const TOOL_RUNS_AS_YOU: &str = "A tool is a program. It runs as you, so run only the tools of mods you trust.";
pub const TOOL_NEEDS_A_SELECTION: &str = "This tool works on a selection: type one in the Selection row first";
pub const SELECTION: &str = "Selection";
pub const SELECTION_HINT: &str = "A prop's key (added:id) or a race's id, for the tools on a selection";
pub const NEW_FROM_TEMPLATE: &str = "New from template";
pub const NO_TEMPLATES: &str = "No templates";
pub const MAKE_IT: &str = "Make it";
pub const FORMS: &str = "Forms";
pub const EDIT_WITH_THE_FORM: &str = "Edit with the form";
pub const TRY_THE_FORM: &str = "Try the form";
pub const NO_RACE_TO_EDIT: &str = "This mod has no race to edit with a form";
pub const THESE_VALUES_ARE_GOOD: &str = "These values are good";
pub const CHECK_RULES: &str = "Check rules";
pub const NO_RULES: &str = "No rules. A rule is a file in the mod's studio/rules folder or in Studio's own folder.";
pub const RUN_THE_RULES: &str = "Run the rules";
pub const RUN_THE_RULES_VALUE: &str = "The findings are in the Problems list too";
pub const SCRIPT_LINES: &str = "Script lines";
pub const COPY_AS_SCRIPT_LINE: &str = "Copy as script line";
pub const RUN_AGAIN: &str = "Run again";
pub const NO_SCRIPT_LINE: &str = "No command line: made in a panel of the window";
pub const RUN_A_PASTED_LINE: &str = "A command line";
pub const PASTED_LINE_HINT: &str = "Paste a line the command line or Copy as script line gave";
pub const RUN_THE_LINE: &str = "Run the line";
pub const RUN_THE_LINE_VALUE: &str = "One step, like the edit it is";
pub const FILES_THAT_DO_NOT_READ: &str = "Files that do not read";
pub const THE_LAST_RUN: &str = "The last run";
pub const KEYS_FORM_LINE: &str = "Up and Down choose a field, Left and Right change it, Enter types in a text, Esc goes back";
/// The Changes preview strip over the 3D view (docs/modding/studio.md "Changes").
pub const PREVIEW_MOVED: &str = "Moved prop: where it stood and where it is";
pub const PREVIEW_ADDED: &str = "Added prop: no original";
pub const PREVIEW_HIDDEN: &str = "Hidden prop: where it stood";
pub const PREVIEW_ROUTE: &str = "Race route: the original's against yours";
pub const PREVIEW_ROUTE_ADDED: &str = "Race route: no original";

/// The Dyno view of the Cars table (docs/modding/studio.md, "Dyno").
pub const DYNO: &str = "Dyno";
pub const DYNO_OPEN_HELP: &str = "Show this car's torque and power curves, gears and shift points";
pub const TABLE_VIEW: &str = "Table";
pub const DYNO_TORQUE: &str = "Torque";
pub const DYNO_POWER: &str = "Power";
pub const DYNO_SHIFT: &str = "Shift up";
pub const DYNO_BEYOND: &str = "Beyond the original's limits";
pub const DYNO_BEYOND_HELP: &str =
    "Off: every value stays inside the range the game's own cars use. On: this mod may go past it (up to what the record can hold).";
pub const DYNO_BEYOND_ON: &str = "On: values may go past every original car";
pub const DYNO_TEST: &str = "Test drive";
pub const DYNO_TEST_HELP: &str = "Start the game on this mod and drive the car (F5)";
pub const DYNO_NO_CAR: &str = "No car to show: the game folder is not set or has no car records.";
pub const DYNO_AT_LIMIT: &str = "Already at the limit of the game's own cars";
pub const DYNO_PREVIOUS_CAR: &str = "Previous car";
pub const DYNO_NEXT_CAR: &str = "Next car";
pub const DYNO_NM: &str = "N m";
pub const DYNO_BEYOND_IS_ON: &str = "Beyond the original's limits: on";
pub const DYNO_BEYOND_IS_OFF: &str = "Beyond the original's limits: off";
pub const DYNO_STEP_ON: &str = "Beyond the original's limits on";
pub const DYNO_STEP_OFF: &str = "Beyond the original's limits off";
pub const DYNO_RANGE: &str = "Range";
pub const DYNO_COARSE_ON: &str = "Big steps on";
pub const DYNO_COARSE_OFF: &str = "Big steps off";
pub const DYNO_KEYS: &str = "Arrows: choose and change a value (Shift: big steps) · Enter: type a value";
pub const DYNO_PAD: &str = "D-pad: choose and change · A: type · View: big steps";
/// "Range 150 to 320 N m".
pub fn dyno_range(lo: &str, hi: &str, unit: &str) -> String {
    format!("{} {lo}-{hi} {unit}", t(DYNO_RANGE))
}
/// "was 160".
pub fn dyno_was(v: &str) -> String {
    format!("was {v}")
} pub const ALL: &[&str] = &[
    DYNO,
    DYNO_OPEN_HELP,
    TABLE_VIEW,
    DYNO_TORQUE,
    DYNO_POWER,
    DYNO_SHIFT,
    DYNO_BEYOND,
    DYNO_BEYOND_HELP,
    DYNO_BEYOND_ON,
    DYNO_TEST,
    DYNO_TEST_HELP,
    DYNO_NO_CAR,
    DYNO_AT_LIMIT,
    DYNO_PREVIOUS_CAR,
    DYNO_NEXT_CAR,
    DYNO_NM,
    DYNO_BEYOND_IS_ON,
    DYNO_BEYOND_IS_OFF,
    DYNO_STEP_ON,
    DYNO_STEP_OFF,
    DYNO_RANGE,
    DYNO_COARSE_ON,
    DYNO_COARSE_OFF,
    DYNO_KEYS,
    DYNO_PAD,

    PREVIEW_MOVED,
    PREVIEW_ADDED,
    PREVIEW_HIDDEN,
    PREVIEW_ROUTE,
    PREVIEW_ROUTE_ADDED,
    REPAIR,
    REPAIR_TITLE,
    CANNOT_READ_TITLE,
    REPAIR_LINE,
    REPAIRED_TITLE,
    REPAIR_REPORT,
    NOT_REPAIRED,
    CONVERT_FROM,
    CONVERT_A_PACK,
    CONVERT_OLD_MOD,
    CONVERT_AGAIN,
    CONVERT_FROM_HINT,
    CONVERT_NEEDS_FROM,
    EDIT_REPORT,
    EDIT_REPORT_NOT_MADE,
    BROWSER_TAB_HINT,
    QUIT,
    STUDIO,
    TOO_SMALL,
    F8,
    CTRL_SHIFT_P,
    VIEW_3D,
    SHADING,
    SHADE_GAME,
    SHADE_TEXTURED,
    SHADE_UNLIT,
    SHADE_VERTEX,
    SHADE_WIRE,
    SHADE_NEXT,
    SHADE_HELP,
    SHADE_NO_LINES,
    POP_OUT,
    DOCK_BACK,
    POP_OUT_HELP,
    IN_OWN_WINDOW,
    FIND_HINT,
    NO_MOD_TITLE,
    NO_MOD_LINE,
    OPEN_A_MOD,
    READY_TITLE,
    READY_LINE,
    RESET_TO_ORIGINAL,
    SHOW_IN_WORLD,
    CHANGED_LINE,
    READ_ONLY_TITLE,
    GO_TO_WORLD,
    MAKE_A_RACE,
    OFF_IN_GAME,
    SAVED,
    SAVING_BEHIND,
    SAVING,
    SETTINGS_PAGE,
    UI_SIZE,
    UI_SIZE_LINE,
    UI_SIZE_AUTO,
    HIGH_CONTRAST,
    HIGH_CONTRAST_LINE,
    REDUCED_MOTION,
    REDUCED_MOTION_LINE,
    OFF,
    PERF_OVERLAY,
    PERF_OVERLAY_LINE,
    PERF_BUILD,
    PERF_RATE,
    PERF_SLOW,
    PERF_MAX,
    PERF_RESTING,
    FORWARD,
    SHOW_PANEL,
    RESIZE_PANEL,
    RESULT,
    CELL,
    MARK_OK,
    MARK_INFO,
    MARK_WARN,
    MARK_ERROR,
    MARK_BUSY,
    WORLD_VIEW,
    WORLD_VIEW_LINE,
    TOOLS_COME,
    VIEW_PLACEHOLDER,
    INSPECTOR_EMPTY,
    LEGEND_NOTE_KEYS,
    LEGEND_NOTE_PAD,
    RUNS,
    NO_RUNS,
    NO_RUNS_HOW,
    SEARCH_MENUS,
    SEARCH_FONTS,
    SEARCH_ANIMATIONS,
    SEARCH_MAGAZINES,
    SEARCH_MOVIES,
    SEARCH_SPEECH,
    HINT_MENUS,
    HINT_FONTS,
    HINT_ANIMATIONS,
    HINT_MAGAZINES,
    HINT_MOVIES,
    HINT_SPEECH,
    NO_MENUS,
    NO_FONTS,
    NO_ANIMATIONS,
    NO_MAGAZINES,
    NO_MOVIES,
    NO_SPEECH,
    NO_VIEW_MATCH,
    PLAY_IN_WORLD,
    STOP_ANIMATION,
    PLAYING_ANIMATION,
    SAMPLE_TEXT,
    PREVIEW_FONT,
    PREVIEW_ANIMATION,
    PREVIEW_COVER,
    PREVIEW_MOVIE,
    PREVIEW_SPEECH,
    SPEECH_LENGTH,
    LABEL_PACKAGE,
    LABEL_OBJECTS,
    LABEL_IMAGES,
    LABEL_STRINGS,
    LABEL_BUTTONS,
    LABEL_SCRIPTS,
    LABEL_RESOURCES,
    LABEL_GLYPH_SHEET,
    LABEL_GLYPHS,
    LABEL_LINE_HEIGHT,
    LABEL_SHEET_SIZE,
    LABEL_KIND,
    LABEL_ID,
    LABEL_PARTS,
    LABEL_STANDS_AT,
    LABEL_IN_THIS_TRACK,
    LABEL_KEYS,
    LABEL_SETUP,
    LABEL_BACKGROUNDS,
    LABEL_MASTHEADS,
    LABEL_MODELS,
    LABEL_EXTRAS,
    LABEL_CAMERAS,
    LABEL_ENVIRONMENT_MAPS,
    LABEL_GROUP,
    LABEL_PICTURE_SIZE,
    LABEL_FILE_SIZE,
    LABEL_BANK,
    LABEL_ENTRY,
    LABEL_SELECTOR,
    LABEL_LINE,
    LABEL_PLAYS,
    LABEL_OPENS,
    LABEL_SKIP,
    LABEL_SUBTITLES,
    LABEL_PICTURE,
    AI_ACTION,
    AI_GOAL,
    AI_TARGET_SPEED,
    AI_MARKS,
    AI_MARKS_HOVER,
    AI_NONE,
    AI_NOT_THIS_CAR,
    AI_JUST_DRIVE,
    AI_PASS,
    AI_BLOCK,
    AI_GOT_HIT,
    AI_AVOID,
    AI_RECOVER,
    AI_PURSUIT,
    AI_DRAG_LANE,
    AI_DRAG_WALL,
    AI_DRAG_HIT,
    AI_GOAL_PURSUIT,
    PERFORMANCE,
    PROFILE_RUNS,
    PROFILE_RUNS_HOVER,
    NO_PERF,
    FRAME_TIMES,
    WORST_FRAMES,
    PROFILER_SPANS,
    EXPORT_FOR_PROFILER,
    EXPORT_FOR_PROFILER_HOVER,
    PERF_NO_FRAMES,
    NO_PROBLEMS,
    NOTHING_LOGGED,
    NO_JOBS,
    PROBLEMS,
    SIMULATING,
    FIND_GO_TO,
    FIND_COMMANDS,
    FIND_MODS,
    PLACES_YOU_WERE,
    FIND_PLACES,
    NO_STEPS,
    NO_MODS_YET,
    ONLY_THIS_WINDOW,
    IN_GAME_ON,
    IN_GAME_OFF,
    TURN_ON_IN_LAUNCHER,
    RESET_LAYOUT,
    COPY_ADDRESS,
    TEST_HERE,
    NOTHING_SELECTED,
    MOD_PAGE_NO_MOD,
    MOD_DETAILS,
    IN_GAME_ON_SHORT,
    READY_TO_SHARE,
    EXPORT,
    EXPORT_ANYWAY,
    DERIVED_TITLE,
    SHOW,
    HIDE,
    NOT_SET,
    NEW_MOD,
    ADD_LANGUAGE,
    ADD_STRING,
    ADD,
    LANGUAGE_NAME,
    LANGUAGE_NAME_HINT,
    ADD_LANGUAGE_LINE,
    ADD_STRING_LINE,
    STRING_LABEL,
    STRING_LABEL_HINT,
    STRING_LANGUAGE,
    STRING_TEXT,
    STRING_TYPE_FIRST,
    STRING_NOT_A_LABEL,
    STRING_NEEDS_TEXT,
    LANGUAGE_GOES,
    STRING_GOES,
    ADD_LANGUAGE_FIRST,
    NEW_MOD_TITLE,
    NEW_MOD_LINE,
    NAME,
    FOLDER,
    NAME_HINT,
    NEW_MOD_GOES,
    NEW_MOD_NAME_FIRST,
    START_NEW,
    EMPTY_MAP_MOD,
    EMPTY_MAP_MOD_LINE,
    START_HERE,
    PLACES,
    TUTORIAL,
    TUTORIAL_ROW,
    TUTORIAL_ROW_LINE,
    END_TUTORIAL,
    GO_TO_RACES,
    RACE_TUTORIAL_ROW,
    RACE_TUTORIAL_ROW_LINE,
    OPEN_SAMPLE,
    SPRINT_RACE,
    SPRINT_RACE_LINE,
    CIRCUIT_RACE,
    CIRCUIT_RACE_LINE,
    SAMPLE,
    SAMPLE_RACE_PACK,
    SAMPLE_LINE,
    STARTS_WITH,
    BROWSER,
    NO_MOD_OPEN_OPEN_ONE_ON,
    SEARCH_MODELS_AND_TEXTURES_BY_NAME,
    CHOOSE_MODELS_OR_TEXTURES_TO_FILTER,
    NOTHING_IN_THIS_REGION,
    DID_YOU_MEAN,
    NO_MODEL_OR_TEXTURE_MATCHES,
    CHOOSE_A_RESULT_TO_SEE_IT,
    OPEN_IN_LOOKS,
    DRAWING,
    MORE,
    NO_PICTURE,
    NO_MESH_HELPER,
    USED_BY_MODELS,
    TEXTURES,
    EXPORT_GLTF,
    BRING_BACK,
    THIS_MOD,
    SLIDER,
    SIDE_BY_SIDE,
    SWAP_SIDES,
    HISTORY_STEP,
    COMPARE_VERSIONS,
    CLASHES,
    POSITION,
    HEADING,
    HIDDEN,
    PROP,
    RACE_TYPE,
    LAPS,
    BASE_TRACK,
    BACKWARD,
    SWITCH_DIRECTION_TIP,
    CHECKPOINTS,
    START_GRID,
    RACE,
    IMAGE,
    RACE_ADDED_BY_YOU,
    NOTHING_TO_RESET_HERE_PICK_A,
    UNDONE,
    REDONE,
    NOTHING_TO_TAKE_BACK,
    SHOW_IN_RACES,
    SHOW_IN_HISTORY,
    WORLD,
    ESC,
    CHANGES,
    NO_MOD_OPEN_OPEN_ONE_ON_2,
    EVERYTHING_THIS_MOD_CHANGES,
    ONLY_WHAT_LOSES,
    ALL_VALUES,
    ONLY_EDITED,
    RESET,
    REMOVE,
    SHOW_IN_CLASHES,
    TAKE_THEIRS,
    KEEP_YOURS,
    NOTHING_OF_YOURS_LOSES_EVERY_VALUE,
    NOTHING_CHANGED_YET_THE_ORIGINAL_EVERYWHERE,
    NO_VALUES_DIFFER,
    THE_STACK_AS_COLUMNS_IN_YOUR,
    VALUE,
    IN_YOUR_GAME,
    INSPECTOR,
    ORIGINAL,
    YOURS,
    CHANGED_IN,
    TOUCHES,
    RETURN_TO_ORIGINAL,
    PICK_SEVERAL_ROWS_SHIFT_OR_A,
    RACES,
    PROPS,
    CARS,
    PRESET_CARS,
    DATA,
    SEARCH,
    NO_MOD_OPEN_OPEN_ONE_ON_3,
    THIS_MOD_GIVES_NO_VALUES_OF,
    NO_ROW_MATCHES_THE_SEARCH,
    FILL,
    CELLS,
    PASTE,
    NOT_CHANGED,
    NOT_PASTED,
    NOT_IMPORTED,
    COPIED,
    NOTHING_TO_CHANGE,
    TABLE_WRITTEN_TO,
    EXPORT_TABLE,
    IMPORT_TABLE,
    TAKES_IT_BACK,
    NO_TABLE_FILE_YET,
    SELECT_MODE_ON,
    SELECT_MODE_OFF,
    IN_CHANGES,
    MAKE_A_MOD,
    GO_TO_A_STREET,
    PLACE_A_PROP,
    DRIVE_IT,
    CHOOSE_A_BASE_TRACK,
    PLACE_THE_START,
    ADD_RACE_POINTS,
    TEST_THE_RACE,
    SHARE_IT,
    YOUR_FIRST_RACE_IS_DONE,
    YOUR_FIRST_MOD_IS_DONE,
    TAKE_ME_THERE,
    PLACE_A_CONE,
    DRIVE_HERE,
    GO_TO_THE_DOCKS,
    ADD_THEM_AHEAD,
    TEST_RACE,
    GO_TO_MOD,
    CLOSE,
    MY_FIRST_MOD,
    MY_FIRST_RACE,
    HERE_STREET_LEVEL_A_PLACE_TO,
    MAKE_A_RACE_FIRST_GO_TO,
    START_LINE_PLACED_THE_CARS_LINE,
    PLACE_THE_START_LINE_FIRST,
    NO_GROUND_IN_VIEW_PRESS_TAKE,
    DRAG_CANCELLED,
    SNAP_TO_SURFACE,
    SNAP_KEEP_HEIGHT,
    SNAP_FREE,
    SNAP,
    SNAP_HINT_ROAD,
    STREET_SELECTED,
    NO_STREET_HERE,
    APPLY,
    TYPED_VALUE_WAITING,
    NO_CONE_IN_THIS_CITY_DRAG,
    NONE_YET_THE_ORIGINAL_EVERYWHERE,
    AUTHOR,
    DESCRIPTION,
    FILES,
    EXPORT_TO,
    YOURS_WINS,
    THE_ORIGINAL_STAYS,
    NOT_EXPORTED,
    NOT_READY_TO_SHARE_YET_SEE,
    SAY_WHERE_TO_EXPORT_TO,
    MOD,
    NONE_WITH_THE_MODS_IN_YOUR,
    RAIL,
    ADDRESS,
    TOOLBAR,
    LEFT_PANEL,
    VIEW,
    RIGHT_DOCK,
    BOTTOM_DOCK,
    ENTER,
    SELECT,
    TAKE_THE_FOCUSED_ITEM,
    BACK,
    ONE_LEVEL_OUT_MENU_FIELD_ROW,
    SHIFT_F10_MENU_KEY,
    MENU,
    THE_FOCUSED_THING_S_MENU_UNDO,
    CTRL_K,
    FIND,
    FIND_NAMES_COMMANDS_PLACES_AND_PASTED,
    CTRL_PGUP_CTRL_PGDN,
    WORKSPACE,
    THE_WORKSPACE_ABOVE_OR_BELOW_ON,
    CTRL_1_CTRL_0_CTRL,
    A_WORKSPACE_BY_ITS_NUMBER_ON,
    F6_SHIFT_F6,
    AREA,
    THE_NEXT_OR_PREVIOUS_AREA_RAIL,
    TAB_ARROWS,
    MOVE,
    BETWEEN_THE_CONTROLS_OF_AN_AREA,
    TEXT,
    CHANGE,
    CHANGE_A_VALUE_BY_ITS_NUDGE,
    TEST,
    TEST_WHAT_THE_TEST_BUTTON_NAMES,
    ALT,
    LAST_PLACE,
    BACK_TO_THE_LAST_PLACE_FORWARD,
    FORWARD_AGAIN,
    NEXT_PLACE,
    ALT_2,
    CTRL_L,
    SHOW_THE_ADDRESS_TO_EDIT_OR,
    CTRL_SHIFT_C,
    CTRL_SHIFT_L,
    CTRL_SHIFT_N,
    COPY_THE_FOCUSED_ITEM_S_ADDRESS,
    CTRL_D,
    WHAT_THE_OPEN_MOD_CHANGES_VALUE,
    CTRL_G,
    CTRL_J,
    CTRL_U,
    YOUR_PROPS_AND_RACES_AS_A,
    CTRL_N,
    MAKE_A_NEW_MAP_MOD_HOME,
    DO_THE_TUTORIAL_S_STEP_HOME,
    CTRL_Z,
    UNDO,
    TAKE_BACK_THE_LAST_STEP_DECK,
    CTRL_Y,
    REDO,
    MAKE_IT_AGAIN_DECK_R4,
    RMB_WASD,
    FLY,
    MOVE_AND_LOOK_IN_THE_3D,
    THAT_RUN_IS_THE_ONE_SHOWN,
    DRIVE_TO_RECORD,
    START_THE_GAME_ON_THE_CHOSEN,
    ENTER_OPEN_IT_C_COMPARE_WITH,
    REPLAY_CHECK,
    REPLAY_CHECK_HOVER,
    REPLAY_CHECKING,
    REPLAY_PASSES,
    REPLAY_DIFFERS,
    REPLAY_STOPPED,
    REPLAY_CANNOT,
    TAKE_OVER_HERE,
    TAKE_OVER_HOVER,
    TAKE_OVER_OPEN_FIRST,
    RACE_NEEDS_THE_CHECK,
    MARKS,
    MARK_AT,
    SHOULD_BE_HERE,
    SHOULD_BE_HERE_HINT,
    GO_TO_MARK,
    RACE_AGAINST_IT,
    START_A_TEST_RACE_WITH_THIS_RUN,
    CANNOT_RACE_AGAINST,
    MAKE_A_RACE_FROM_THIS_RUN,
    CANNOT_MAKE_A_RACE,
    NO_MOD_TO_MAKE_A_RACE_IN,
    SEND_TELEMETRY,
    SEND_TELEMETRY_HOVER,
    TELEMETRY_PORT,
    TELEMETRY_PORT_BAD,
    RENAME,
    CANCEL,
    CHECKING_PLACEMENT,
    CHECK_AGAIN,
    DELETE,
    KEEP,
    SHOW_IT_IN_THE_VIEW_ENTER,
    OPEN,
    COMPARE,
    STOP_COMPARING,
    DRAW_IT_AS_GHOSTS_OVER_THE,
    HELP,
    GO,
    EDIT,
    FILE,
    DATA_SHOWS_A_MOD_OPEN_ONE,
    CHANGES_SHOWS_A_MOD_OPEN_ONE,
    CHANGES_HAS_NO_ENTRY_FOR_THAT,
    CHOOSE_A_MODEL_TO_EXPORT_IT,
    CHOOSE_A_MODEL_TO_BRING_BACK,
    FIND_2,
    CONTROLS,
    MAP_EDITOR,
    NONE_YET,
    TEST_F5,
    SHOW_THE_STACK,
    NO_STACK_HERE,
    TEST_AGAIN,
    NOTHING_TO_TEST_YET,
    OPEN_A_MOD_TO_TEST,
    JOBS,
    LOG,
    HISTORY,
    SHIFT_F5,
    COMPARE_WITH_THE_RUN_SHOWN,
    HOME,
    WORLD_2,
    SETTINGS,
    YOUR_MODS_AND_WHERE_TO_START,
    MOVE_ADD_AND_HIDE_PROPS_IN,
    MAKE_A_RACE_START_CHECKPOINTS_FINISH,
    FIND_THE_GAME_S_MODELS_AND,
    PLAY_A_RECORDED_RUN_BACK_READ,
    EVERYTHING_YOUR_MOD_CHANGES_AND_WHICH,
    ITS_DETAILS_WHETHER_IT_IS_READY,
    STUDIO_S_OWN_SETTINGS,
    TELEMETRY,
    THE_MOD_IS_NOT_OPEN_IN,
    A_PROP_S_ADDRESS_IS_REGION,
    NO_SUCH_PROP_IN_THIS_REGION,
    NO_SUCH_RACE_IN_THIS_MOD,
    ROW_SAVED,
    ROW_OPEN_FOR,
    ROW_YOUR_MODS,
    AUTOMATICALLY,
    SOUND,
    SEARCH_SOUNDS_BY_BANK_OR_NAME,
    SEARCH_LINES_BY_WORDS,
    ENTER_PLAYS_A_SOUND,
    GAME_HAS_NO_SOUND_BANKS,
    NO_SOUND_MATCHES,
    NO_LINES_IN_THIS_LANGUAGE,
    NO_LINE_MATCHES,
    CHOOSE_A_MODEL_OR_SOUND_TO_EXPORT,
    EXPORT_AREA,
    PLAY,
    EXPORT_WAV,
    NOT_DECODABLE,
    LANGUAGE_FILES_NEED_GAME,
    GAME_FOLDER_NOT_SET,
    LOOKS,
    HUD,
    HUD_STEP_START,
    SEE_THE_HUD_ON_EVERY_SCREEN_SHAPE,
    NO_MOD_OPEN_OPEN_ONE_FOR_HUD,
    THE_HUD_NEEDS_THE_GAME_FOLDER,
    READING_THE_GAME_S_HUD,
    THE_GAME_S_HUD_DID_NOT_LOAD,
    SCREEN,
    START_FROM_THE_NATIVE_LAYOUT,
    THE_LAYOUT_HAS_ITS_OWN_FILE,
    ELEMENTS,
    NO_ELEMENTS_SHOWN,
    PICK_AN_ELEMENT,
    MOVE_RIGHT,
    MOVE_DOWN,
    SIZE,
    SHOWN,
    YES,
    NO,
    STICKS_TO,
    THE_ORIGINAL_S_RULE,
    HUD_FIELDS_HINT,
    UI_ART,
    LEFT,
    RIGHT,
    TOP,
    BOTTOM,
    CENTRE,
    FREE_ROAM_AND_CIRCUITS,
    DRAG_RACE,
    DRIFT_RACE,
    STREET_X_RACE,
    PAINT_THE_GAME_S_TEXTURES_IN_YOUR,
    OPEN_IN_PAINT_PROGRAM,
    REPAINT_FROM_BLANK,
    PICK_IN_THE_3D_VIEW,
    SEARCH_TEXTURES_BY_NAME_OR_HASH,
    NO_MOD_OPEN_OPEN_ONE_FOR_LOOKS,
    NOTHING_PAINTED_YET,
    NO_TEXTURE_MATCHES,
    DERIVED,
    YOUR_OWN,
    CHOOSE_A_TEXTURE_TO_SEE_IT,
    NOT_PAINTED_YET,
    NOT_IN_THIS_REGION,
    MADE_FROM_THE_GAME_S_PIXELS,
    YOUR_OWN_PIXELS,
    NOT_WATCHING,
    OPEN_A_TEXTURE_TO_WATCH,
    ONLY_WORLD_TEXTURES,
    CLICK_A_SURFACE_TO_OPEN_ITS_TEXTURE,
    NO_SURFACE_UNDER_THAT_CLICK,
    PICK_CANCELLED,
    SHOW_NEAREST_ROAD,
    COLLISION_SURFACE,
    COLLISION_BARRIER_GROUP,
    COLLISION_NEXT_TO,
    COLLISION_NO_PROP,
    COLLISION_ADDED_PROP,
    COLLISION_MOVED_PROP,
    COLLISION_DRAWN_BY_MOD,
    COLLISION_ROAD_FLOOR,
    COLLISION_FLOOR_OFF,
    AGENTS,
    CONNECT_AN_AGENT_SEE_WHAT,
    AGENTS_SHOW_A_MOD_OPEN_ONE,
    AGENTS_MAY,
    MODE_READ_ONLY,
    MODE_SUGGEST,
    MODE_WRITE,
    MODE_READ_ONLY_LINE,
    MODE_SUGGEST_LINE,
    MODE_WRITE_LINE,
    AGENT_RIGHTS_NOTE,
    CONNECT_AN_AGENT,
    CONNECT_LINE,
    COPY_COMMAND,
    COPY_AS_JSON,
    STOP_AGENTS,
    LET_AGENTS_WORK_AGAIN,
    STOP_AGENTS_LINE,
    AGENTS_ARE_STOPPED,
    SUGGESTIONS,
    NO_SUGGESTIONS_WAITING,
    ACCEPT,
    REJECT,
    THIS_SESSION,
    NO_AGENT_YET,
    SUGGESTION_ARROWS_LINE,
    NOT_MADE,
    VERSION_CONTROL,
    USE_VERSION_CONTROL,
    VERSION_CONTROL_READY,
    VERSION_CONTROL_NOT_SET,
    VERSION_CONTROL_NEEDS,
    VERSION_CONTROL_NO_REPO,
    VERSION_CONTROL_DONE,
    CONFLICTS,
    EXTENSIONS,
    CTRL_H,
    CTRL_M,
    CONFLICTS_WHAT,
    EXTENSIONS_WHAT,
    CONFLICTS_SHOW_A_MOD_OPEN_ONE,
    CONFLICTS_NOTE,
    NO_CONFLICTS,
    KEEP_OURS,
    BASE,
    OURS,
    THEIRS,
    NOT_THERE,
    INSTALL_AN_EXTENSION,
    EXTENSIONS_NOTE,
    INSTALL_FROM,
    INSTALL_FROM_HINT,
    SHOW_WHAT_IT_ADDS,
    INSTALL_THIS,
    INSTALL,
    INSTALLED,
    NO_EXTENSIONS,
    TURN_ON,
    TURN_OFF,
    REMOVED,
    ENTER_AGAIN_TO_REMOVE,
    SAY_WHAT_TO_INSTALL,
    DECIDE_THEM_CTRL_M,
    VERSION_CONTROL_NO_DRIVER,
    AGENTS_ROW_VALUE,
    AUTOMATION,
    AUTOMATION_WHAT,
    AUTOMATION_SHOW_A_MOD_OPEN_ONE,
    AUTOMATION_ROW_VALUE,
    TOOLS,
    NO_TOOLS,
    TOOL_READS,
    TOOL_MAY_CHANGE,
    TOOL_CHANGES_NOTHING,
    TOOL_ON_THE_SELECTION,
    TOOL_ENTER_AGAIN,
    TOOL_RUNS_AS_YOU,
    TOOL_NEEDS_A_SELECTION,
    SELECTION,
    SELECTION_HINT,
    NEW_FROM_TEMPLATE,
    NO_TEMPLATES,
    MAKE_IT,
    FORMS,
    EDIT_WITH_THE_FORM,
    TRY_THE_FORM,
    NO_RACE_TO_EDIT,
    THESE_VALUES_ARE_GOOD,
    CHECK_RULES,
    NO_RULES,
    RUN_THE_RULES,
    RUN_THE_RULES_VALUE,
    SCRIPT_LINES,
    COPY_AS_SCRIPT_LINE,
    RUN_AGAIN,
    NO_SCRIPT_LINE,
    RUN_A_PASTED_LINE,
    PASTED_LINE_HINT,
    RUN_THE_LINE,
    RUN_THE_LINE_VALUE,
    FILES_THAT_DO_NOT_READ,
    THE_LAST_RUN,
    KEYS_FORM_LINE,
    MAKING_THE_EDIT,
    STEP,
    GAME_STOPPED,
    GAME_LAST_LOG_LINES,
    GAME_NO_LOG_LINES,
    OPEN_LOG,
    SAVE_SUPPORT_FILE,
    SAVING_SUPPORT_FILE,
    NO_LOG_FILE,
];

/// The characters beyond ASCII Studio's words and glyphs use (the faces must have them).
pub const USED_CHARS: &str = "…·×›←→↓";

#[cfg(test)]
mod tests {
    use super::*;

    /// Words a player should not have to know.
    const JARGON: [&str; 10] =
        ["commit", "journal", "repository", "serialize", "widget", "viewport", "payload", "uri", "url", "toml"];

    #[test]
    fn words_are_plain() {
        for w in ALL.iter().chain(super::super::nav::KEYS.iter().flat_map(|k| [&k.word, &k.help])) {
            let low = w.to_ascii_lowercase();
            for j in JARGON {
                assert!(!low.split(|c: char| !c.is_ascii_alphanumeric()).any(|p| p == j), "{w:?} says {j:?}");
            }
            assert!(w.chars().next().is_some_and(|c| c.is_uppercase() || !c.is_alphabetic()), "{w:?}");
            for c in w.chars().filter(|c| !c.is_ascii()) {
                assert!(USED_CHARS.contains(c), "{w:?}: {c:?} is not in USED_CHARS");
            }
        }
    }

    #[test]
    fn the_faces_have_every_character_used() {
        use ab_glyph::{Font, FontRef};
        for data in [
            ob_look::fonts::BODY,
            ob_look::fonts::BODY_SEMI,
            ob_look::fonts::LABEL_ITALIC,
            ob_look::fonts::TITLE_ITALIC,
        ] {
            let font = FontRef::try_from_slice(data).unwrap();
            for c in USED_CHARS.chars() {
                assert_ne!(font.glyph_id(c).0, 0, "a face lacks {c:?}");
            }
        }
    }

    /// The plain string literals of a page's code (not its tests): what Studio shows a player must be a word of
    /// this table, so a translation has one place to start from. A literal counts as a word when it starts with a
    /// capital (or ← ·), has a lowercase letter or a space, and has no `{` (a formatted line is built by a
    /// function of this file). Lines with assertions, panics, logs and attributes are not words.
    fn literals(src: &str) -> Vec<(usize, String)> {
        let body = src.split("#[cfg(test)]").next().unwrap_or(src);
        let mut out = vec![];
        'lines: for (n, line) in body.lines().enumerate() {
            let t = line.trim_start();
            if t.starts_with("//") {
                continue;
            }
            const NOT_WORDS: [&str; 12] = [
                "assert", "expect(", "panic!", "unreachable", "anyhow", "bail", "\"ob://", "#[", "println!", "eprintln!",
                "log::", "warn!(",
            ];
            if NOT_WORDS.iter().any(|p| line.contains(p)) {
                continue;
            }
            let b: Vec<char> = line.chars().collect();
            let mut i = 0;
            while i < b.len() {
                match b[i] {
                    '/' if b.get(i + 1) == Some(&'/') => break,
                    '\'' => {
                        // A char literal ('"', '\n') or a lifetime.
                        if b.get(i + 2) == Some(&'\'') {
                            i += 3;
                        } else if b.get(i + 1) == Some(&'\\') && b.get(i + 3) == Some(&'\'') {
                            i += 4;
                        } else {
                            i += 1;
                        }
                    }
                    'r' if matches!(b.get(i + 1), Some('"') | Some('#'))
                        && (i == 0 || !(b[i - 1].is_alphanumeric() || b[i - 1] == '_')) =>
                    {
                        continue 'lines;
                    }
                    '"' => {
                        let mut j = i + 1;
                        while j < b.len() && b[j] != '"' {
                            j += if b[j] == '\\' { 2 } else { 1 };
                        }
                        if j >= b.len() {
                            continue 'lines;
                        }
                        let s: String = b[i + 1..j].iter().collect();
                        let first = s.chars().next();
                        if s.chars().count() >= 2
                            && first.is_some_and(|c| c.is_ascii_uppercase() || c == '←' || c == '·')
                            && s.chars().any(|c| c.is_ascii_lowercase() || c == ' ')
                            && !s.contains(['{', '\\'])
                        {
                            out.push((n + 1, s));
                        }
                        i = j + 1;
                    }
                    _ => i += 1,
                }
            }
        }
        out
    }

    #[test]
    fn every_word_comes_from_the_table() {
        let dir = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/src/studio"));
        let mut bad = vec![];
        let mut seen = 0;
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            let name = p.file_name().unwrap().to_string_lossy().to_string();
            if !name.ends_with(".rs") || name.ends_with("_tests.rs") || ["words.rs", "matrix.rs", "tests.rs", "keymap.rs"].contains(&name.as_str()) {
                continue;
            }
            seen += 1;
            for (n, s) in literals(&std::fs::read_to_string(&p).unwrap()) {
                bad.push(format!("{name}:{n}: {s:?}"));
            }
        }
        assert!(seen >= 15, "{seen} files scanned");
        assert!(bad.is_empty(), "words outside the table (src/studio/words.rs):\n  {}", bad.join("\n  "));
    }

    #[test]
    fn the_scan_finds_a_loose_word() {
        let found = literals("fn f() { p.text(a, \"Hello there\"); let c = '\"'; x(\"id\"); }\n#[cfg(test)]\nmod t { \"Test only\"; }");
        assert_eq!(found, vec![(1, "Hello there".to_string())]);
        assert!(literals("let r = \"{n} items\"; // \"Comment\"").is_empty());
    }

    #[test]
    fn the_table_has_no_word_twice() {
        let mut v: Vec<&str> = ALL.to_vec();
        v.sort();
        let n = v.len();
        v.dedup();
        assert_eq!(v.len(), n, "a word is in the table twice");
    }
}

/// Puts the words of `language` (the game's, `qol::setup::language_in_use`) in force from the mounted mod packs'
/// `text/<language>/words.toml` (docs/modding/translations.md); every word the table lacks stays English.
pub fn install_language(language: &str) {
    ob_look::words::set_table(ob_assets::words_table::load(language, &ob_assets::mod_packs::roots()));
}
