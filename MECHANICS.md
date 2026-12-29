# NotepadX — mechanics sheet

NotepadX is a Rust + eframe/egui desktop text editor modelled on Notepad++ v8.9
(`notepad++.exe`, PE x86_64, stripped; sha256 `1374a7c88aa3…`). The machine-readable
version of this sheet is `app/mechanics.json` (`version: 1`).

Every value below is either **sourced** (from the original binary's decompiled code or
strings, or from the files shipped next to it) or marked **estimated**. "Estimated" means
the code was searched and the value was not found there (or the value is a deliberate
choice of this rebuild, such as the default window size).

## 1. What was decompiled

The binary is stripped, so the names below are the engine's generated names. The addresses
are the entry points of the functions that implement the mechanics used by NotepadX.

| Address | Function | What it does |
|---|---|---|
| `0x14005b160` | `FUN_14005b160` | Builds the editor font: `lfHeight = -MulDiv(pointSize, dpi, 72)`, `lfWeight = 700` when bold, face `Courier New`, then `CreateFontIndirectW`. |
| `0x1400dc250` | `FUN_1400dc250` | Fills the status bar: `length: $STR_REPLACE1$    lines: $STR_REPLACE2$`, `Ln: $STR_REPLACE1$    Col: $STR_REPLACE2$`, `Sel: `, `Pos: `, ` -> ` / ` = ` and ` | `; sends `SB_SETTEXTW` (`0x40b`) to status-bar parts 2 and 5. |
| `0x1401b24d0` | `FUN_1401b24d0` | Computes the selection summary used by the status bar: total selected **characters** (Scintilla `SCI_GETSELECTIONS` `0xA0A`, `SCI_GETSELECTIONNSTART` `0xA19`, `SCI_GETSELECTIONNCARET` `0xA1B`, `SCI_COUNTCHARACTERS` `0xA49`) and, for one selection, the number of **lines** spanned. |
| `0x1401af970` | `FUN_1401af970` | Selection start/end line numbers (`SCI_LINEFROMPOSITION` `0x876`); a selection ending exactly at the start of a line does not include that line. |
| `0x1400d9140` | `FUN_1400d9140` | EOL label: `Windows (CR LF)`, `Unix (LF)`, `Macintosh (CR)`. |
| `0x1400d9210` | `FUN_1400d9210` | Encoding label: `UTF-8-BOM`, `UTF-16 BE BOM`, `UTF-16 LE BOM`, `UTF-8`, `ANSI`, `UTF-16 Big Endian`, `UTF-16 Little Endian`. |
| `0x14015d4e0` | `FUN_14015d4e0` | Reads `GUIConfigs` / `GUIConfig` configuration: `TabSetting`, `largeFileRestriction`, window bars, sessions, detection, folding and other settings. |
| `0x140166350` | `FUN_140166350` | Writes the same configuration back: `TabSetting` (`replaceBySpace`, `size`), `largeFileRestriction` (`fileSizeMB`, `isEnabled`, `allowAutoCompletion`, `allowBraceMatch`, `allowSmartHilite`, `allowClickableLink`, `deactivateWordWrap`, `suppress2GBWarning`), and the other `GUIConfig` blocks. |
| `0x140162510` | `FUN_140162510` | Reads view settings (`lineNumberMargin`, `lineNumberDynamicWidth`, `bookMarkMargin`, `indentGuideLine`, `lineWrapMethod`, `Wrap`, `whiteSpaceShow`, `eolShow`, `zoom`, `zoom2`, `smoothFont`). |
| `0x1401653e0` | `FUN_1401653e0` | Writes the view settings, including the per-view Scintilla zoom integers `zoom` and `zoom2` (`wsprintfW("%d")`). |
| `0x140191b40` | `FUN_140191b40` | Large File Restriction preferences dialog: shows `bytes >> 20` MB, stores `MB << 20`, caps typed values above `0x7FE` (2046) MB, resets an empty/zero field to **200** MB, and maps the seven checkboxes to the large-file flags. |
| `0x14016a210` | `FUN_14016a210` | Writes `FinderConfig` / `FindHistory`: `matchWord`, `matchCase`, `wrap`, `directionDown`, `fifRecuisive`, `fifInHiddenFolder`, `searchMode`, `regexBackward4PowerUser`, etc. |
| `0x14014c150` | `FUN_14014c150` | Reads the same `FinderConfig` / `FindHistory` values (`matchWord`, `matchCase`, `wrap`, `directionDown`, search mode and search history). |
| `0x1401599a0` | `FUN_1401599a0` | Parses style XML (`fontName`, `fontStyle`, `fontSize`, `colorStyle`) used by the shipped `stylers.model.xml` / theme files. |

### Deep-mode verification pass (Ghidra 12.1.4)

Every item below was re-read in this pass: `core_target_open` opened
`notepad++.exe`; `native_strings_find` located the literals and their
references; the referenced functions were read with
`native_function_pseudocode` (Deep/Ghidra engine, not the built-in lifter).

| Function | Evidence | Pseudocode facts used by the build |
|---|---|---|
| `FUN_14005b160` (`0x14005b160`) | `ev_40e19c7a9ef7…` | Builds a `LOGFONTW` and calls `CreateFontIndirectW`. `lfHeight = -MulDiv(pointSize, dpi, 72)`, `lfWeight = 700` when bold (otherwise 0), face `Courier New`. Windows `MulDiv` rounds to the nearest integer, so 10 pt at 96 dpi is **13 px** (`960/72 = 13.33 → 13`). |
| `FUN_1400dc250` (`0x1400dc250`) | `ev_ef28f428f370…` | Fills status-bar parts. Part 2: `SCI_GETLENGTH` (`0x7d6`) and `SCI_GETLINECOUNT` (`0x86a`) into `length: $STR_REPLACE1$    lines: $STR_REPLACE2$` (four spaces), followed by `Ln: …    Col: …` from `SCI_LINEFROMPOSITION` (`0x876`, caret) and `SCI_GETCOLUMN` (`0x851`, caret), both `+1`; four spaces are appended before `SB_SETTEXTW` (`0x40b`). Selection logic: if `SCI_GETSELECTIONS` (`0xa0a`) is 1 and `SCI_GETSELECTIONEMPTY` (`0xa5a`) is non-zero → `Pos: ` + `SCI_GETCURRENTPOS` (`0x7d8`) + 1; if non-empty → `Sel: <chars> | <lines>` from `FUN_1401b24d0`. Multiple selections call `FUN_1401b24d0` with a 99-selection cap and use `SCI_GETRECTANGULARSELECTIONMODE` (`0x944`) to report the selection count as lines for rectangular selections. Part 3 = EOL label, part 4 = encoding label, part 5 = `OVR` if `SCI_GETOVERTYPE` (`0x88b`) is non-zero else `INS`. No zoom-percentage segment exists. |
| `FUN_1401b24d0` (`0x1401b24d0`) | `ev_dc724f8e13c2…` | Sums `SCI_COUNTCHARACTERS` (`0xa49`) for every selection (each `SCI_GETSELECTIONNSTART`, `0xa19`). With exactly one selection, lines = `last − first + 1` from `FUN_1401af970`. For ordinary multi-selection it collects/sorts line ranges and sums spans plus one for each disjoint group; for rectangular selection (`0x944 != 0`) lines = number of selections. |
| `FUN_1401af970` (`0x1401af970`) | `ev_d87a1e840efc…` | Uses `SCI_GETSELECTIONSTART` (`0x85f`) / `SCI_GETSELECTIONEND` (`0x861`) for selection 0, otherwise `SCI_GETSELECTIONNSTART` (`0xa19`) / `SCI_GETSELECTIONNEND` (`0xa1b`). Lines come from `SCI_LINEFROMPOSITION` (`0x876`). If first line ≠ last line and `SCI_POSITIONFROMLINE` (`0x877`) of the last line equals the selection end, the last line is decremented: a selection ending exactly at a line start does not include that line. |
| `FUN_1400d9140` (`0x1400d9140`) | `ev_3ae47905f1f5…` | EOL labels: `0` → `Windows (CR LF)`, `1` → `Macintosh (CR)`, `2` → `Unix (LF)`, `3` → `Unknown`, other → `??`; written as status-bar part 3 (`SB_SETTEXTW` `0x40b`). |
| `FUN_1400d9210` (`0x1400d9210`) | `ev_5b23b3101065…` | Encoding labels when the language encoding id is `-1`: `1` → `UTF-8-BOM`, `2` → `UTF-16 BE BOM`, `3` → `UTF-16 LE BOM`, `4` → `UTF-8`, `6` → `UTF-16 Big Endian`, `7` → `UTF-16 Little Endian`, default → `ANSI`; written as status-bar part 4. Other ids look up the encoding menu label and strip its accelerator suffix. |
| `FUN_14015d4e0` (`0x14015d4e0`) | `ev_f0a1686f1162…` | `GUIConfig` / `GUIConfigs` loader (147 KB pseudocode). `TabSetting`: `size` parsed as an integer; missing, `-1` or `0` becomes **4**; `replaceBySpace` is true only for literal `"yes"`. `largeFileRestriction`: `fileSizeMB` accepted when `(uint)(v − 1) < 0x1000` (1..=4096) and stored as `v << 20` at `+0xbe8`; `isEnabled` (`+0xbf0`) true unless `"no"`; `allowAutoCompletion` (`+0xbf3`), `allowBraceMatch` (`+0xbf2`), `allowSmartHilite` (`+0xbf4`), `allowClickableLink` (`+0xbf5`) and `suppress2GBWarning` (`+0xbf6`) require `"yes"`; `deactivateWordWrap` (`+0xbf1`) is true unless `"no"`. Also parses `Auto-detection`, `TrayIcon`, `MaintainIndent` (plus typo `MaitainIndent`), `RememberLastSession`, `DetectEncoding`, `SaveAllConfirm`, etc. |
| `FUN_140166350` (`0x140166350`) | `ev_87b215aef212…` | Writer for the same `NotepadPlus` / `GUIConfigs` / `GUIConfig` tree (`ToolBar`, `StatusBar`, `TabBar`, `TabSetting`, `largeFileRestriction`, `Caret`, `FinderConfig`, …); `TabSetting` children are `replaceBySpace`, `size`; `largeFileRestriction` children are the eight keys listed above. |
| `FUN_140191b40` (`0x140191b40`) | `ev_51581348ade6…` | Large File Restriction dialog proc. On init displays `bytes >> 20` in control `0x1be9` and checks controls from `+0xbf0/+0xbf1/+0xbf2/+0xbf3/+0xbf4/+0xbf5/+0xbf6`. `EN_CHANGE` (`0x300`): empty text is ignored; values above `0x7FE` (2046) are clamped to 2046 and written back; otherwise stores `value << 20` (`EN_KILLFOCUS` `0x200`: empty text or `GetDlgItemInt == 0` resets the field to **200** MB, whose follow-up change stores `200 << 20`). Checkbox-to-offset map: `0x1be7`→`isEnabled` `+0xbf0`, `0x1beb`→`allowBraceMatch` `+0xbf2`, `0x1bec`→`allowAutoCompletion` `+0xbf3`, `0x1bed`→`allowSmartHilite` `+0xbf4`, `0x1bef`→`allowClickableLink` `+0xbf5`, `0x1bee`→`deactivateWordWrap` `+0xbf1`, `0x1bf0`→`suppress2GBWarning` `+0xbf6`. |
| `FUN_140162510` (`0x140162510`) | `ev_ef3aedfffbe4…` | Reads view settings: `lineNumberMargin`/`bookMarkMargin`/`indentGuideLine` (`show`/`hide`), `lineNumberDynamicWidth` (`yes`/`no`), `folderMarkStyle` (`box=4`, `circle=3`, `arrow=2`, `simple=1`, `none=5`), `lineWrapMethod` (`default=0`, `aligned=1`, `indent=2`), `Wrap`, `whiteSpaceShow`, `eolShow` (`yes`/`no` or `show`/`hide`), `zoom`, `zoom2`, `isChangeHistoryEnabled`, `smoothFont`, and other view flags. |
| `FUN_1401653e0` (`0x1401653e0`) | `ev_32f58c851cc3…` | Writes the same view tree; `zoom` and `zoom2` are formatted with `wsprintfW("%d")` as decimal Scintilla zoom integers; `folderMarkStyle` and `lineWrapMethod` are written back as their string names. |
| `FUN_14014c150` (`0x14014c150`) | `ev_731374c42e36…` | `FindHistory` loader. Boolean elements `matchWord`, `matchCase`, `wrap`, `directionDown`, `fifRecuisive`, `fifInHiddenFolder`, `fifProjectPanel1..3`, `fifFilterFollowsDoc`, `dotMatchesNewline`, `isSearch2ButtonsMode`, `regexBackward4PowerUser`, `bookmarkLine`, `purge` are true only for literal `"yes"` (otherwise default false). `searchMode`, `transparencyMode`, `transparency` are parsed integers; `transparency` outside 1..200 resets to `0x96` (150); replace-history limit is capped at `0x1e` (30). |
| `FUN_14016a210` (`0x14016a210`) | `ev_bc8946b39fda…` | Writes `FindHistory` with the same keys (`matchWord`, `matchCase`, `wrap`, `directionDown`, `fifRecuisive`, `searchMode`, `dotMatchesNewline`, `bookmarkLine`, `purge`, …), integer fields via `%d` and history lists under `Path`, `Filter`, `Find`, `Replace`. |

String-search anchors followed in this pass: `TabSetting` (`0x14048f428` → `FUN_14015d4e0`, `FUN_140166350`), `largeFileRestriction` (`0x14048ffb0` → same two functions; `-tip` `0x140497948` → `FUN_140191b40`), `length: $STR_REPLACE1$` (`0x14047da10`) and `Ln: $STR_REPLACE1$` (`0x14047db80`) → `FUN_1400dc250`, `Courier New` (`0x14045dea8`) → `FUN_14005b160`, `lineNumberMargin` (`0x140490b90`) → `FUN_140162510` / `FUN_1401653e0`, `matchCase` (`0x14048d180`) → `FUN_14014c150` / `FUN_14016a210` (and the two config files), `Windows (CR LF)` (`0x14047d778`) → `FUN_1400d9140`.

Files shipped with the original and used as the source for look-and-feel values:
`stylers.model.xml` (light theme), `themes/DarkModeDefault.xml` (dark theme),
`localization/english.xml` (UI strings), `langs.model.xml` (language definitions),
`shortcuts.xml` (default shortcuts).

## 2. Window and layout

| Mechanic | Value | Source |
|---|---|---|
| Window title | `{file name} - NotepadX` | Original format `{file} - Notepad++`; product name changed to NotepadX on request |
| Default window size | 1120 × 720 px | **estimated** (not found in binary) |
| Minimum window size | 520 × 320 px | **estimated** |
| Menu bar height | 25 px | Measured from captured original UI |
| Toolbar height | 33 px | Measured from captured original UI |
| Tab bar height | 27 px | Measured from captured original UI |
| Status bar height | 23 px | Measured from captured original UI |
| Toolbar buttons | 23 (New, Open, Save, Save All, Close, Close All, Print · Cut, Copy, Paste · Undo, Redo · Find, Replace · Zoom In, Zoom Out · Sync V, Sync H · Word Wrap, Show All Characters · Record, Stop, Play) | Captured original UI; icons are original vector drawings, not copied artwork |
| Line number margin | `max(digits × cell_width + 16, 44)` px | `app/src/editor.rs`; original width measured from capture |
| Bookmark margin | 12 px | `app/src/editor.rs`; measured from capture |
| Fold margin | 16 px | `app/src/editor.rs`; measured from capture |
| Scrollbars | 14 px thick | `app/src/editor.rs`; measured from capture |

## 3. Colours and fonts

### Light theme — `stylers.model.xml`, "Default Style" and friends

| Mechanic | Value |
|---|---|
| Editor font | `Courier New`, 10 pt (also hard-coded in `FUN_14005b160`) |
| Editor background / text | `#FFFFFF` / `#000000` |
| Current line background | `#E8E8FF` |
| Selection background | `#C0C0C0` |
| Caret colour | `#8000FF` |
| Line number foreground / background | `#808080` / `#E4E4E4` |
| Indent guideline | `#C0C0C0` |
| Keyword / type / number / string / comment / operator / preprocessor | `#0000FF` / `#8000FF` / `#FF8000` / `#808080` / `#008000` / `#000080` / `#804000` (from the per-language `WordsStyle` entries in `stylers.model.xml`) |
| Tab strip background | `#C0C0C0` (sampled from captured original UI) |
| Active tab background | `#FFFFFF`; orange top line `#FAAA3C` (sampled from capture) |
| Status bar background | `#F0F0F0` (sampled from capture) |

### Dark theme — `themes/DarkModeDefault.xml`

| Mechanic | Value |
|---|---|
| Editor font | `Consolas`, 10 pt |
| Editor background / text | `#3F3F3F` / `#DCDCCC` |
| Current line background | `#101010` |
| Selection background | `#585858` |
| Caret colour | `#8FAF9F` |
| Line number foreground / background | `#8A8A8A` / `#0C0C0C` |
| Indent guideline | `#4F5F5F` |
| Chrome background | `#3F3F3F`; active tab indicator `#80D4B2` (sampled from capture) |

### Typography and zoom

| Mechanic | Value | Source |
|---|---|---|
| Font pixel height at 100 % zoom | **13 px** at 96 dpi (`MulDiv(10, 96, 72) = 13`, rounded to nearest integer; the unrounded ratio is 13.3333) | `FUN_14005b160`: `lfHeight = -MulDiv(pointSize, dpi, 72)`; `muldiv` / `gdi_font_height_px` / `BASE_PX = 13.0` in `app/src/app.rs` |
| Bold weight | 700 | `FUN_14005b160` (`lfWeight = 700` when bold) |
| Zoom step | 10 % | Captured original UI (100 % → 110 % → 120 %) |
| Zoom range | 20 % – 500 % | Implementation clamp; original limits estimated from Scintilla's zoom range |
| Default zoom | 100 % | Captured original UI |
| Persisted per-view zoom | Scintilla zoom integers `zoom` / `zoom2` | `FUN_140162510` reads and `FUN_1401653e0` writes them with `wsprintfW("%d")` |

## 4. Status bar

From `FUN_1400dc250`, `FUN_1401b24d0` and `FUN_1401af970` (format strings observed verbatim
in the decompiled code):

| Segment | Format | How the numbers are computed |
|---|---|---|
| Language description | e.g. `Normal text file`, `Rust source file` | From `langs.model.xml` / `localization/english.xml` |
| Document size | `length: {bytes}    lines: {count}` | `SCI_GETLENGTH` (`0x7D6`) and `SCI_GETLINECOUNT` (`0x86A`); four spaces. The length is the byte length of Scintilla's UTF-8 buffer, including actual EOL bytes; `Document::scintilla_length()` adds one byte per line break for CRLF documents. |
| Caret position | `Ln: {line}    Col: {column}` (four spaces, 1-based) | `SCI_LINEFROMPOSITION` (`0x876`) and `SCI_GETCOLUMN` (`0x851`) at `SCI_GETCURRENTPOS` (`0x7D8`); both add 1. `SCI_GETCOLUMN` expands tabs to the configured tab stops; `Document::col_of(pos, tab_size)` now does the same. |
| Selection / position | `Sel: {selected characters} | {selected lines}` when there is a selection, otherwise `Pos: {position}` (1-based) | Empty single selection (`SCI_GETSELECTIONEMPTY` `0xA5A` ≠ 0): `Pos: caret + 1`. Non-empty single selection: `FUN_1401b24d0` counts characters with `SCI_COUNTCHARACTERS` (`0xA49`); `FUN_1401af970` returns the first/last line (a selection ending at a line start excludes that line), lines = `last − first + 1`. Multiple/rectangular selections are handled by `FUN_1401b24d0` as noted above; NotepadX has one selection. |
| End of line | `Windows (CR LF)`, `Unix (LF)`, `Macintosh (CR)`, `Unknown`, `??` | `FUN_1400d9140` (`0/1/2/3/other`) |
| Encoding | `UTF-8-BOM`, `UTF-16 BE BOM`, `UTF-16 LE BOM`, `UTF-8`, `ANSI`, `UTF-16 Big Endian`, `UTF-16 Little Endian` | `FUN_1400d9210`; NotepadX has the five BOM/UTF-8/ANSI states it actually decodes |
| Insert mode | `INS` / `OVR` (toggled with the Insert key) | `FUN_1400dc250` tests `SCI_GETOVERTYPE` (`0x88B`): non-zero → `OVR`, zero → `INS`; string data at `0x14047de58` (`INS`) and `0x14047db78` (`OVR`) |

Localisation keys observed in `localization/english.xml`: `statusbar-length-lines`,
`statusbar-Ln-Col`, `statusbar-Pos`, `statusbar-Sel`, `statusbar-Sel-number`.

The original status bar has no zoom-percentage segment; the zoom value is a Scintilla
per-view integer persisted as `zoom` / `zoom2` (`0x140162510`, `0x1401653e0`).

## 5. Editing mechanics

| Mechanic | Value | Source |
|---|---|---|
| Tab size | 4 columns (nominal default/fallback) | `FUN_14015d4e0` (`0x14015d4e0`): reads `<TabSetting size=…>` and parses it as an integer (`wtoi`-style helper); when missing, `-1` or `0` it forces **4** (`*(int*)(param_1 + 0xf0) = 4`). Other values are used as parsed. NotepadX default is `EditorCfg::default().tab_size = 4`. |
| Replace by space | off unless `<TabSetting replaceBySpace="yes">` | `FUN_14015d4e0`: only the literal `yes` sets the flag (any other value leaves it false). NotepadX default `use_spaces = false`. |
| Tab width in the horizontal-scroll measurement | matches the configured tab size (not a fixed 4) | `app/src/editor.rs::max_cols` now takes `cfg.tab_size`; the previous hard-coded `4` was unsourced. |
| Undo / redo | Per-document stack, coalesces typing bursts; `Ctrl+Z` / `Ctrl+Y` | Captured original UI |
| Encodings | UTF-8, UTF-8 with BOM, UTF-16 LE/BE, ANSI (Windows-1252); auto-detected on open | Binary strings `UTF-8`, `UTF-16`; encoding labels from `FUN_1400d9210`; capture |
| EOL conversion | CRLF / LF / CR, selectable from Edit > EOL Conversion | `FUN_1400d9140`; binary string `CRLF`; capture |
| Search modes | Normal, Extended (`\n \r \t \0 \xHH \\`), Regular expression (`. ^ $ [ ] [^ ] \d \w \s`, groups, alternation, `* + ? {n,m}`, lazy variants); case, whole word, wrap, in selection, direction | Find dialog in captured UI |
| Regex replacement | `$1`–`$9`, `${n}`, `$0`, `\1`–`\9`, `$$`; verified by unit tests in `app/src/search.rs` | Original Notepad++ behaviour |
| Find defaults persisted in `FindHistory` | `matchWord`, `matchCase`, `wrap`, `directionDown`, `fifRecuisive` (the original's spelling), `fifInHiddenFolder`, `dotMatchesNewline`, `regexBackward4PowerUser`, `bookmarkLine`, `purge`: true only for literal `yes`; `searchMode`: integer; `transparency` outside 1..=200 resets to 150; replace-history limit capped at 30 | `FUN_14014c150` (read) / `FUN_14016a210` (write) |
| Line operations | Duplicate, delete, move up/down, sort (lexicographic / case-sensitive / integer / length / reverse), remove duplicate lines, trim trailing/leading space, convert case, join/split lines, comment/uncomment, block comment, blank line above/below | Edit / TextFX-style menus in captured UI |
| Macros | Record, stop, playback, save recorded macro; trimmed macro | Macro menu in captured UI |
| Find in Files | Directory scan with filters, recursive option, results shown in a new document | `Find in Files` string in binary; dialog in captured UI |

## 6. Large-file handling

| Mechanic | Value | Source |
|---|---|---|
| Threshold | Files larger than **200 MB** open in large-file mode | `FUN_140191b40` (`0x140191b40`): the Large File Restriction dialog resets an empty or zero size field to **200** MB on `EN_KILLFOCUS` (`0x200`) (`SetDlgItemInt(..., 0x1be9, 200, 0)`), which then enters `EN_CHANGE` and stores `200 << 20`; on init it displays `bytes >> 20`. The loader `FUN_14015d4e0` reads `largeFileRestriction` → `fileSizeMB`. NotepadX defaults to `DEFAULT_LARGE_MB = 200`. |
| Accepted range | 1–4096 MB in configuration; the dialog caps typed values at 2046 MB | `FUN_14015d4e0`: `(uint)(v - 1) < 0x1000` accepts 1..=4096. `FUN_140191b40`: `EN_CHANGE` tests non-empty text, clamps `0x7fe < v` to `0x7fe` (2046), writes the clamped value back to edit `0x1be9`, then stores `v << 20`. NotepadX uses `LARGE_FILE_MIN_MB = 1`, `LARGE_FILE_MAX_MB = 4096`, `LARGE_FILE_DIALOG_MAX_MB = 2046`. |
| Stored value / detection | `bytes = fileSizeMB << 20` (MB × 1024 × 1024); the comparison is against file size in bytes, not line count | `FUN_14015d4e0`: `*(longlong *)(param_1 + 0xbe8) = v << 20`; `FUN_140191b40`: `value << 20` in `EN_CHANGE`, `bytes >> 20` on init. NotepadX stores `large_threshold_mb << 20` and compares `file_bytes > large_threshold` in `Document::open`. |
| Enabling | on by default; `isEnabled` is false only when the config says `no` | `FUN_14015d4e0`: missing `isEnabled` or any value other than `no` sets `+0xbf0` to true. In the dialog, checkbox `0x1be7` toggles `isEnabled` and enables/disables the size and feature controls. NotepadX `large_restrict = true` by default. |
| Features disabled in large files | auto-completion, brace match, smart highlight and clickable links are off by default; word wrap is deactivated by default (`deactivateWordWrap` true unless `no`); 2 GB warning is off unless `suppress2GBWarning="yes"` | `FUN_14015d4e0`: `allowAutoCompletion` (`+0xbf3`), `allowBraceMatch` (`+0xbf2`), `allowSmartHilite` (`+0xbf4`), `allowClickableLink` (`+0xbf5`), `suppress2GBWarning` (`+0xbf6`) require the literal `yes`; `deactivateWordWrap` (`+0xbf1`) defaults to true unless `no`; `isEnabled` (`+0xbf0`) defaults true unless `no`. Dialog IDs: `0x1beb` brace match, `0x1bec` auto-completion, `0x1bed` smart highlight, `0x1bef` clickable link, `0x1bee` deactivate word wrap, `0x1bf0` suppress 2 GB warning. |
| Preferences dialog size field | Caps typed values at 2046 MB and resets empty/zero to 200 MB; config still accepts 1–4096 MB | `FUN_140191b40`: `if (0x7fe < v) { v = 0x7fe; SetDlgItemInt(..., 0x7fe, 0); }` in `EN_CHANGE`; `EN_KILLFOCUS` writes `SetDlgItemInt(..., 200, 0)` when the field is empty or `GetDlgItemInt` returns 0; `FUN_14015d4e0` accepts `(uint)(v - 1) < 0x1000`. NotepadX preferences uses `LARGE_FILE_DIALOG_MAX_MB = 2046` and `DEFAULT_LARGE_MB = 200` in `app/src/app.rs`. |
| Behaviour in NotepadX | When restriction is enabled and the file exceeds the threshold, syntax highlighting and folding are skipped; word wrap is skipped only when `large_deactivate_word_wrap` is also true (default). The separate auto-completion, brace-match, smart-highlight, clickable-link and 2 GB-warning settings are recorded here from the original but their features are not implemented in NotepadX. | `FUN_14015d4e0` rules mapped to `EditorCfg::large_restrict` and `EditorCfg::large_deactivate_word_wrap`; `editor.rs` highlight/fold/wrap guards. |
| Preferences text | `Enable Large File Restriction (no syntax highlighting)`, `Define Large File Size:` | Original dialog resource strings; `FUN_140191b40` help text describes auto-disabling features on large files. |
| Open path | Whole file is read once into memory, decoded in one pass, and line starts are found with a single `memchr` scan for `\n` (`build_lines` in `app/src/doc.rs`) | Implementation choice for speed |
| Measured open time | 64,011,887 bytes / 1,001,001 lines in **397.6 ms** in a debug build (`cargo test doc::tests::large_file_opens_quickly -- --nocapture`) | Measured in this project; release builds are faster |
| Rendering | Only visible rows are laid out and painted (virtualised editor in `app/src/editor.rs`) | Implementation choice |

## 7. Configuration keys and rules

`FUN_14015d4e0` (`0x14015d4e0`) reads `GUIConfigs` / `GUIConfig`, and `FUN_140166350`
(`0x140166350`) writes it back. Noteworthy rules:

- Bars: `ToolBar`, `StatusBar`, `MenuBar`, `TabBar` have `hide` / `show`; the tab bar also
  has `position` (`docked` / `undocked`), `vertical` / `horizontal`, `multiLine`, `hide`.
- `RememberLastSession`, `KeepSessionAbsentFileEntries`, `DetectEncoding`,
  `SaveAllConfirm` are true only for the literal `yes`.
- `Auto-detection`: `yesOld` → 1, `autoOld` → 5, `Update2EndOld` → 9,
  `autoUpdate2EndOld` → 13, `yes` → 2, `auto` → 6, `Update2End` → 10,
  `autoUpdate2End` → 14.
- `TrayIcon`: `no` / `0` → 0, `yes` / `1` → 1, `2` → 2, `3` → 3.
- `MaintainIndent`: `yes` / `1` → 1, `2` → 2, `no` / `0` → 0 (the misspelled
  `MaitainIndent` is accepted too).
- `Caret` has `width` and `blinkRate`; `TabSetting` has `size`, `replaceBySpace` and
  `backspaceUnindent` (`replaceBySpace` is written/read as `yes`/`no`; `size` missing,
  `-1` or `0` falls back to 4).
- View settings (`FUN_140162510`, written by `FUN_1401653e0`): `lineNumberMargin`,
  `lineNumberDynamicWidth`, `bookMarkMargin`, `isChangeHistoryEnabled`,
  `indentGuideLine`, `folderMarkStyle` (`box=4`, `circle=3`, `arrow=2`, `simple=1`,
  `none=5`), `lineWrapMethod` (`default=0`, `aligned=1`, `indent=2`), `Wrap`
  (`yes`/`no`), `whiteSpaceShow` / `eolShow` (`show`/`hide`), `zoom`, `zoom2`,
  `smoothFont`. Zoom values are serialized as decimal integers with `"%d"`.
- Finder history (`FUN_14014c150` / `FUN_14016a210`): every boolean (`matchWord`,
  `matchCase`, `wrap`, `directionDown`, `fifRecuisive`, `fifInHiddenFolder`,
  `dotMatchesNewline`, `regexBackward4PowerUser`, `bookmarkLine`, `purge`, …) is true
  only for literal `yes`; `searchMode` is an integer; `transparency` must be 1..=200
  or resets to 150; the replace-history cap is clamped to 30.
- Large-file settings are under `largeFileRestriction`:
  `fileSizeMB`, `isEnabled`, `allowAutoCompletion`, `allowBraceMatch`,
  `allowSmartHilite`, `allowClickableLink`, `deactivateWordWrap`,
  `suppress2GBWarning`.
- NotepadX currently applies these defaults and exposes theme, font point size, tab
  size, large-file restriction, threshold and deactivate-word-wrap in Preferences; it
  does not yet import an existing `config.xml` file.

## 8. Screenshot mode

`notepadx --screenshot <out.png> [files…]` (also `--screenshot=<out.png>`):

1. Starts the window without taking focus (`with_active(false)`) and with
   `WindowLevel::AlwaysOnBottom`, 1120 × 720 client area.
2. Requests `ViewportCommand::Screenshot` once at frame 24 or later.
3. On the screenshot event, writes the RGBA pixels as a PNG to `<out.png>`.
4. Closes the window once frame 130 has been drawn (or immediately after the PNG is saved
   past that frame), then exits with code 0.

Capture-aid environment variables used for visual QA only: `NOTEPADX_SHOT_DARK=1` (start in
dark theme), `NOTEPADX_SHOT_DIALOG=find|replace|goto|prefs|about|run|infiles` (open a
dialog at start-up), `NOTEPADX_SHOT_DIALOG=open|save|overwrite|folder|program` (open one of the
egui file dialogs at the bundled `samples` folder) and `NOTEPADX_SHOT_MENU=<top-level label>`
(draw that menu open; `NOTEPADX_SHOT_MENU=Edit>Insert` or `Encoding>Character sets>Western European`
also opens the named sub-menu fly-outs).

The menu bar and every dropdown / fly-out submenu are custom-painted egui rows (`src/chrome.rs`):
labels share one indent column (25 px) after the check column, shortcut hints end at the right edge
(10 px inset), submenu parents use the same row style plus a single triangle arrow, hover/open
fill the whole row, and submenus open on hover and stay open while the pointer travels through them.
`apply_style` writes the theme style to both egui theme slots so eframe's system-theme switch no
longer discards the menu margins, sizes and widget colours configured at start-up.

Additional capture aids (phases 1+2): `NOTEPADX_SHOT_PANEL=doclist|func|docmap|char|clip|workspace|search|incremental`
opens one of the side panels (Document List, Function List, Document Map, Character Panel,
Clipboard History, Folder as Workspace, Search Results) or the incremental-search bar at start-up;
combine it with a file argument (e.g. `samples\sample.rs` for the Function List).

Phase 1+2 additions (implemented in `src/app.rs`, `src/doc.rs`, `src/panels.rs`, `src/hashes.rs`,
`src/charsets.rs`, `src/lang.rs`, `src/keywords.rs`):

- Settings persistence: theme, font size, tab size, large-file limits, wrap/whitespace/indent-guide
  flags, zoom, date/time format, recent files and the recently-closed stack are stored in
  `%APPDATA%\NotepadX\config.ini` (not loaded in `--screenshot` mode so captures stay deterministic).
- Edit: indent/unindent, single-line comment/uncomment (Ctrl+K / Ctrl+Shift+K), block uncomment,
  trim both + EOL to Space, random case, decimal/locale/ignoring-case/random sort modes, insert
  date/time (short, long, custom `%Y %m %d %H %M %S` format), copy path commands, read-only scope
  commands (plus the Windows read-only file attribute), word/function/path completion popup,
  function parameter hint.
- Search: search-result hit list (F7 panel, F4 / Shift+F4, click to jump), incremental search
  (Ctrl+Alt+I), volatile find (Ctrl+Alt+F3 / Ctrl+Alt+Shift+F3), Mark dialog (Ctrl+M) with five
  styles + find mark, style-token commands, style jumping, copy styled text, change history
  (next/previous/clear), select between brackets (Ctrl+Alt+B), bookmark line operations.
- File/View/Window: Close Multiple Documents, Rename, Move to Recycle Bin (SHFileOperationW with
  undo), Restore Recent Closed File (Ctrl+Shift+T), Load/Save Session, print via the Windows
  print verb, Open in Default Viewer / cmd / Folder as Workspace, View Current File in browser,
  tab switching/moving (Ctrl+Num1-9, Ctrl+PgUp/PgDn, Ctrl+Shift+PgUp/PgDn), tab colours,
  Window > Sort By (10 orders) and Windows list, Summary, Debug Info, Command Line Arguments.
- Tools/Macro: MD5 / SHA-1 / SHA-256 / SHA-512 for the document, a file or the selection
  (pure-Rust implementations in `hashes.rs`), Save Recorded Macro, Run Macro Multiple Times,
  Modify/Delete Macro.
- Panels: Folder as Workspace tree, Document List, Document Map, Character Panel, Clipboard
  History, Function List (heuristic outlines for C-like/Rust/Python/Go/JS/Java/C#/Ruby/PHP/...),
  Search Results.
- Encoding: the 46 Character sets entries (Windows-125x, ISO-8859-x, OEM, KOI8, Macintosh,
  Big5, GB2312, Shift-JIS, Windows 949, EUC-KR, TIS-620) reinterpret the document bytes through the
  Windows code-page API (`charsets.rs`); saving encodes through the same code page.
- Languages: 20 additional highlighters (PowerShell, R, Haskell, D, Fortran, COBOL, LaTeX, Diff,
  CMake, CoffeeScript, GDScript, TOML, Properties, Visual Basic, Tcl, Scheme, VHDL, Verilog,
  Registry, LISP) with keyword tables in `keywords.rs`.

Phase 3 additions (implemented in `src/app.rs`, `src/doc.rs`, `src/editor.rs`, `src/chrome.rs`):

- Code folding: `Document::fold_ranges` computes brace-based fold blocks (indentation-based for
  Python); `collapsed` header lines hide their blocks. Fold boxes in the gutter are clickable
  (minus = expanded, plus = collapsed), and the View menu commands Fold All (Alt+0), Unfold All
  (Alt+Shift+0), Fold Current Level (Ctrl+Alt+F), Unfold Current Level (Ctrl+Alt+Shift+F),
  Fold Level 1-8 / Unfold Level 1-8 and Hide Lines (Alt+H, hides the selected lines) are wired.
  Hidden lines are skipped in painting, hit-testing and caret scrolling; while lines are hidden
  the view uses non-wrapped rows.
- Multi-select: Multi-select All / Multi-select Next (ignore case / match case / whole word
  options) mark occurrences as extra selections; Skip Current & Go to Next Multi-select and
  Undo the Latest Added Multi-Select; extra ranges are drawn in the selection colour and typing,
  Enter, Tab, Backspace, Delete and Paste are applied at every caret at once. Esc or clicking in
  the editor returns to a single caret.
- Column editing: Column Mode... really switches the editor into rectangular-selection mode
  (the mouse cursor becomes a crosshair and text drags select a rectangle); Alt+drag always
  selects a rectangle without toggling the mode. Begin/End Select in Column Mode (Alt+Shift+B)
  sets the same rectangle from the keyboard (anchor, move the caret, invoke again). The
  rectangle is stored as the primary line segment plus extra per-line ranges and shown as
  `Sel: <cells> | <lines>` in the status bar. Typing / Enter / Tab over a rectangle replaces the
  selected columns on every line and pads shorter lines with spaces so the inserted text stays
  aligned at the same column; Column Editor (Alt+C) inserts text and/or a generated number
  (Dec/Hex/Oct/Bin, start, increment, leading zeros) at the column on every line with the same
  space padding. Clicking normally or pressing Esc collapses the rectangle back to one caret.
- Split view: Move to Other View puts the active document into a second editor pane and picks
  another document for the first pane; Clone to Other View opens a copied buffer in the second
  pane; Focus on Another View (F8) switches keyboard focus; Synchronize Vertical/Horizontal
  Scrolling mirror scrolling between the panes; Move/Clone/Open in New Instance spawn another
  NotepadX process (unsaved text is handed over through a temp file). Each pane has its own
  EditorView and widget id (np_editor / np_editor2).
- View extras: Post-It (F12, always-on-top), Distraction Free Mode (hides toolbar, tab strip and
  status bar), Monitoring (tail -f: reloads the active file when its timestamp/size changes on
  disk).

Capture aid for these views: `NOTEPADX_SHOT_VIEW=fold|multi|split|columns` applies the feature to
the opened file before the screenshot is taken (see `shots/p3_*.png`).

Still intentionally disabled (not implemented): text direction RTL/LTR, Paste/Copy Special
(HTML/RTF/Binary), plugins system (incompatible DLL model), UDL editor, Shortcut Mapper, Edit
Popup ContextMenu, "Find characters in range", Find on Internet, and the remaining ~50 language
definitions. Function List / dialogs operate on the main pane's document; the cloned view is a
separate buffer copy rather than a shared live mirror.

All file pickers (Open, Save, Save As, Save a Copy As, Find in Files directory, Run program),
the overwrite confirmation and clipboard paste are implemented in `src/filedlg.rs` and drawn by
egui like the other dialogs; the Win32 common dialogs and clipboard calls were removed. The only
remaining Win32 calls are read-only `GetLogicalDrives` / `GetDriveTypeW` queries used to list
drive letters without stalling on disconnected network shares.

## 9. Estimated values (not found in the binary)

- Default and minimum window sizes (1120 × 720, 520 × 320).
- Exact toolbar icon artwork — all toolbar icons in NotepadX are drawn from scratch with
  egui vector shapes; only their positions, count and general meaning follow the original.
- Original zoom limits; the 20 % – 500 % range is a clamp chosen in `app/src/app.rs`.
  (The stored per-view zoom values themselves are sourced: `zoom` / `zoom2` in
  `FUN_140162510` and `FUN_1401653e0`.)
- Tab-strip / chrome colours marked "sampled from capture" are measured from screenshots of
  the original UI rather than read from a configuration file.
- The 200 MB large-file value is the dialog's fallback/default (`0x140191b40`); a separate
  constructor literal for the startup value was not located. The accepted range (1–4096 MB),
  the 2046 MB dialog cap and the `<< 20` byte conversion are sourced.

## 10. Menus, shortcuts and dialogs (third pass)

The full main menu was recovered from the original program's own menu resource,
`RT_MENU` **1500** (RVA `0x7e4fe0`, 20,970 bytes) inside `notepad++.exe`, parsed in the
project's evidence tooling (see `app/src/menus.rs`, generated from that tree).

| Item | Value | Source |
|---|---|---|
| Top-level menus (13, in order) | File, Edit, Search, View, Encoding, Language, Settings, Tools, Macro, Run, Plugins, Window, ? | `RT_MENU` 1500, first 13 popups |
| Labels and command ids | verbatim from the resource, accelerator `&` removed, brand neutralised (`Notepad++` → `NotepadX`) | `RT_MENU` 1500; `localization/english.xml` commands |
| Tree size | 483 items, 46 separators, 56 submenus (including runtime-added entries) | counted from `app/src/menus.rs` |
| Language menu | flat alphabetical list: `None (Normal Text)`, separator, 92 languages, separator, four user-defined entries | `RT_MENU` 1500 flat `&Language` popup (the compact letter-submenu duplicate is skipped) |
| Default shortcut hints | default accelerator table `winKeyDefs` (first matching shortcut per command; Ctrl-based combo preferred when a command has several) plus Scintilla defaults: Duplicate Current Line `Ctrl+D`, Toggle Single Line Comment `Ctrl+Q`, Block Comment `Ctrl+Shift+K`, Zoom `Ctrl+Num +`, `Ctrl+Num -`, `Ctrl+Num /` | original v8.9 `Parameters.cpp` shortcut table and `ScintillaKeyMap` defaults; the exe's resource table carries no accelerator text |
| Runtime entries added at start-up | File → Recent Files (inserted before Exit, submenu position 22 in the original resource comments) and Restore Recent Closed File `Ctrl+Shift+T`; Macro → separator, `Trim Trailing Space and Save` `Alt+Shift+S`, separator, `Modify Shortcut/Delete Macro...`; Run → separator, `Get PHP help` `Alt+F1`, `Wikipedia Search` `Alt+F2`, `Open selected file path in new instance` `Alt+F3`, separator, `Modify Shortcut/Delete Command...`; Plugins → `Plugins Admin...`, separator, `Open Plugins Folder...`; Window → open documents at the top followed by a separator | `Notepad_plus.cpp` start-up menu code; shipped `shortcuts.xml` (one macro, three user commands); `lastRecentFileList` insertion at `IDM_FILEMENU_EXISTCMDPOSITION` = 22 |
| Enabled / checked state | see `cmd_state` in `app/src/chrome.rs`; unimplemented commands are shown greyed out, never hidden | original menu update rules; person's request |
| Popup width | computed from the widest label + shortcut hint (220–420 px), like the original's auto-sized menus | implementation choice to keep hints from overlapping labels |
| Long menus | `View`, `Language`, `Edit` etc. scroll inside a 646 px-high area so every entry stays reachable | implementation choice |

### Dialog templates

Win32 dialog templates are stored as `RT_DIALOG` resources and were decoded with the
project's own parser. Sizes below are dialog units (DLU) from the resource and pixels at
96 dpi with the template font (8 pt MS Shell Dlg: 1 DLU x = 1.5 px, 1 DLU y = 1.625 px);
the client area excludes the title bar.

| Dialog | Resource | Client size (DLU → px) | Title(s) | Notable controls (ids) |
|---|---|---|---|---|
| Find / Replace / Find in Files | `1600` | 411×197 → 617×320 | Find, Replace, Find in Files, Find in Projects, Mark (tabs, from `FindReplaceDlg.cpp` and `english.xml` `titleFind*`/`titleMark`) | Find what: (1620/1601), Replace with: (1611/1602), Filters: (1654/1652), Directory: (1655/1653 + `...` 1651), Search mode group (1624) with Normal/Extended/Regular expression (1625/1626/1605), `. matches newline` (1703), Backward direction (1722), Match whole word only (1603), Match case (1604), Wrap around (1606), In selection (1632), Bookmark line (1616), Purge for each search (1618), buttons Find Next (1), Count (1614), Find All in Current Document (1641), Find All in All Opened Documents (1636), Replace (1608), Replace All (1609), Replace All in All Opened Documents (1635), Find All (1656), Replace in Files (1660), Close (2); tabs order Find, Replace, Find in Files, Find in Projects, Mark |
| Go To... | `2000` | 258×75 → 387×122 | Go To... | Line (2007) / Offset (2008) radios; You are here: (2004) + box (2002); You want to go to: (2005) + edit (2001); You can't go further than: (2006) + max (2003); Go (1); I'm going nowhere (2) — both buttons at the right (181,37) and (181,55) DLU |
| Run... | `1900` | 402×80 → 603×130 | Run... | group box The Program to Run (1903), edit (1902), `...` (1901), `+` (1905); buttons Run (1), Save... (1904), Cancel (2) |
| Save prompt | `1760` | 312×80 → 468×130 | Save | Save / Don't Save / Cancel (app layout) |
| Preferences | `6000` | 580×235 → 870×382 | Preferences | tab control + Close (6001) in the original; NotepadX shows the General and Editor options in the same chrome |
| About | (custom-painted in original) | — | About NotepadX | brand-neutral mark drawn from simple shapes, version, current document statistics, OK |

What NotepadX implements from these templates:

- All dialogs share one Windows-style chrome (`app/src/dlg.rs`): 31 px white title bar with a
  left-aligned 13 px title, a 46 px close button (red hover), `#F0F0F0` light body
  (`#2D2D2D` dark), 1 px border, fixed non-resizable windows placed near the centre.
- Push buttons are 23–27 px high with `#E1E1E1` fill, `#ADADAD` border, `#E5F1FB` hover and
  `#0078D7` accent border (default button gets an inner focus outline); text auto-shrinks to
  fit (9.5–12 px) so long captions such as "Find All in Current Document" stay inside the button.
- Check boxes (13 px) and radio buttons are custom-drawn; text fields are white with a
  `#7A7A7A` border and 13 px text.
- The Find family is one tabbed dialog: Find, Replace and Find in Files are functional tabs
  (Find in Files moved into the same tab set, sharing title, tabs and button column); Find in
  Projects and Mark are shown as disabled tabs because grouping/marking is not implemented.
- Go To supports both Line and Offset modes (Offset is 1-based and clamped to the document end).
- Run supports the `...` browse button (fills the command with the chosen program and
  `"$(FULL_CURRENT_PATH)"`), the variable expansion and Enter to run; Save... and + are disabled.
- Recent Files in the File menu lists files opened during the session (15 most recent);
  Open All Recent Files and Empty Recent Files List work; clicking an entry opens it.
- Popup menus compute their width from content and scroll when taller than 646 px.

Estimated values in this section: exact pixel offsets of the Go To / Run controls inside the
window (derived from DLU × 1.5 / × 1.625 rounding), the dark-theme dialog palette, and the
Preferences simplification (the original's full tabbed Preferences pages are not replicated).

