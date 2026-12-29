// Menu tree generated from the original program's menu resource (RT_MENU 1500) and the
// default shortcut table (winKeyDefs). See app/MECHANICS.md section 10 for provenance.
// Labels are de-branded to the placeholder name NotepadX.

#[derive(Clone, Copy, Debug)]
pub enum MenuNode {
    Item { cmd: u32, label: &'static str, shortcut: &'static str },
    Sep,
    Sub { label: &'static str, items: &'static [MenuNode], hint: &'static str },
}

#[rustfmt::skip]
static SUB_1: &[MenuNode] = &[
        MenuNode::Item { cmd: 41019, label: "Explorer", shortcut: "" },
        MenuNode::Item { cmd: 41020, label: "cmd", shortcut: "" },
        MenuNode::Sep,
        MenuNode::Item { cmd: 41025, label: "Folder as Workspace", shortcut: "" },
];
#[rustfmt::skip]
static SUB_2: &[MenuNode] = &[
        MenuNode::Item { cmd: 41005, label: "Close All but Active Document", shortcut: "" },
        MenuNode::Item { cmd: 41026, label: "Close All but Pinned Documents", shortcut: "" },
        MenuNode::Item { cmd: 41009, label: "Close All to the Left", shortcut: "" },
        MenuNode::Item { cmd: 41018, label: "Close All to the Right", shortcut: "" },
        MenuNode::Item { cmd: 41024, label: "Close All Unchanged", shortcut: "" },
];
#[rustfmt::skip]
static SUB_3: &[MenuNode] = &[
        MenuNode::Item { cmd: 42040, label: "Open All Recent Files", shortcut: "" },
        MenuNode::Item { cmd: 42041, label: "Empty Recent Files List", shortcut: "" },
];
#[rustfmt::skip]
static TOP_0: &[MenuNode] = &[
    MenuNode::Item { cmd: 41001, label: "New", shortcut: "Ctrl+N" },
    MenuNode::Item { cmd: 41002, label: "Open...", shortcut: "Ctrl+O" },
    MenuNode::Sub { label: "Open Containing Folder", items: SUB_1, hint: "" },
    MenuNode::Item { cmd: 41023, label: "Open in Default Viewer", shortcut: "" },
    MenuNode::Item { cmd: 41022, label: "Open Folder as Workspace...", shortcut: "" },
    MenuNode::Item { cmd: 41014, label: "Reload from Disk", shortcut: "Ctrl+R" },
    MenuNode::Item { cmd: 41006, label: "Save", shortcut: "Ctrl+S" },
    MenuNode::Item { cmd: 41008, label: "Save As...", shortcut: "Ctrl+Alt+S" },
    MenuNode::Item { cmd: 41015, label: "Save a Copy As...", shortcut: "" },
    MenuNode::Item { cmd: 41007, label: "Save All", shortcut: "Ctrl+Shift+S" },
    MenuNode::Item { cmd: 41017, label: "Rename...", shortcut: "" },
    MenuNode::Item { cmd: 41003, label: "Close", shortcut: "Ctrl+W" },
    MenuNode::Item { cmd: 41004, label: "Close All", shortcut: "Ctrl+Shift+W" },
    MenuNode::Sub { label: "Close Multiple Documents", items: SUB_2, hint: "" },
    MenuNode::Item { cmd: 41016, label: "Move to Recycle Bin", shortcut: "" },
    MenuNode::Sep,
    MenuNode::Item { cmd: 41012, label: "Load Session...", shortcut: "" },
    MenuNode::Item { cmd: 41013, label: "Save Session...", shortcut: "" },
    MenuNode::Sep,
    MenuNode::Item { cmd: 41010, label: "Print...", shortcut: "Ctrl+P" },
    MenuNode::Item { cmd: 1001, label: "Print Now", shortcut: "" },
    MenuNode::Sep,
    MenuNode::Sub { label: "Recent Files", items: SUB_3, hint: "recent" },
    MenuNode::Item { cmd: 41021, label: "Restore Recent Closed File", shortcut: "Ctrl+Shift+T" },
    MenuNode::Sep,
    MenuNode::Item { cmd: 41011, label: "Exit", shortcut: "Alt+F4" },
];
#[rustfmt::skip]
static SUB_5: &[MenuNode] = &[
        MenuNode::Item { cmd: 42084, label: "Date Time (short)", shortcut: "" },
        MenuNode::Item { cmd: 42085, label: "Date Time (long)", shortcut: "" },
        MenuNode::Item { cmd: 42086, label: "Date Time (customized)", shortcut: "" },
];
#[rustfmt::skip]
static SUB_6: &[MenuNode] = &[
        MenuNode::Item { cmd: 42029, label: "Copy Current Full File path", shortcut: "" },
        MenuNode::Item { cmd: 42030, label: "Copy Current Filename", shortcut: "" },
        MenuNode::Item { cmd: 42031, label: "Copy Current Dir. Path", shortcut: "" },
        MenuNode::Sep,
        MenuNode::Item { cmd: 42087, label: "Copy All Filenames", shortcut: "" },
        MenuNode::Item { cmd: 42088, label: "Copy All File Paths", shortcut: "" },
];
#[rustfmt::skip]
static SUB_7: &[MenuNode] = &[
        MenuNode::Item { cmd: 42008, label: "Increase Line Indent", shortcut: "" },
        MenuNode::Item { cmd: 42009, label: "Decrease Line Indent", shortcut: "" },
];
#[rustfmt::skip]
static SUB_8: &[MenuNode] = &[
        MenuNode::Item { cmd: 42016, label: "UPPERCASE", shortcut: "Ctrl+Shift+U" },
        MenuNode::Item { cmd: 42017, label: "lowercase", shortcut: "Ctrl+U" },
        MenuNode::Item { cmd: 42067, label: "Proper Case", shortcut: "Alt+U" },
        MenuNode::Item { cmd: 42068, label: "Proper Case (blend)", shortcut: "Alt+Shift+U" },
        MenuNode::Item { cmd: 42069, label: "Sentence case", shortcut: "Ctrl+Alt+U" },
        MenuNode::Item { cmd: 42070, label: "Sentence case (blend)", shortcut: "Ctrl+Alt+Shift+U" },
        MenuNode::Item { cmd: 42071, label: "iNVERT cASE", shortcut: "" },
        MenuNode::Item { cmd: 42072, label: "ranDOm CasE", shortcut: "" },
];
#[rustfmt::skip]
static SUB_9: &[MenuNode] = &[
        MenuNode::Item { cmd: 42010, label: "Duplicate Current Line", shortcut: "Ctrl+D" },
        MenuNode::Item { cmd: 42079, label: "Remove Duplicate Lines", shortcut: "" },
        MenuNode::Item { cmd: 42077, label: "Remove Consecutive Duplicate Lines", shortcut: "" },
        MenuNode::Item { cmd: 42012, label: "Split Lines", shortcut: "Ctrl+I" },
        MenuNode::Item { cmd: 42013, label: "Join Lines", shortcut: "Ctrl+J" },
        MenuNode::Item { cmd: 42014, label: "Move Up Current Line", shortcut: "Ctrl+Shift+Up" },
        MenuNode::Item { cmd: 42015, label: "Move Down Current Line", shortcut: "Ctrl+Shift+Down" },
        MenuNode::Item { cmd: 42055, label: "Remove Empty Lines", shortcut: "" },
        MenuNode::Item { cmd: 42056, label: "Remove Empty Lines (Containing Blank characters)", shortcut: "" },
        MenuNode::Item { cmd: 42057, label: "Insert Blank Line Above Current", shortcut: "Ctrl+Alt+Enter" },
        MenuNode::Item { cmd: 42058, label: "Insert Blank Line Below Current", shortcut: "Ctrl+Alt+Shift+Enter" },
        MenuNode::Item { cmd: 42083, label: "Reverse Line Order", shortcut: "" },
        MenuNode::Item { cmd: 42078, label: "Randomize Line Order", shortcut: "" },
        MenuNode::Sep,
        MenuNode::Item { cmd: 42059, label: "Sort Lines Lexicographically Ascending", shortcut: "" },
        MenuNode::Item { cmd: 42080, label: "Sort Lines Lex. Ascending Ignoring Case", shortcut: "" },
        MenuNode::Item { cmd: 42100, label: "Sort Lines In Locale Order Ascending", shortcut: "" },
        MenuNode::Item { cmd: 42061, label: "Sort Lines As Integers Ascending", shortcut: "" },
        MenuNode::Item { cmd: 42063, label: "Sort Lines As Decimals (Comma) Ascending", shortcut: "" },
        MenuNode::Item { cmd: 42065, label: "Sort Lines As Decimals (Dot) Ascending", shortcut: "" },
        MenuNode::Item { cmd: 42104, label: "Sort Lines By Length Ascending", shortcut: "" },
        MenuNode::Sep,
        MenuNode::Item { cmd: 42060, label: "Sort Lines Lexicographically Descending", shortcut: "" },
        MenuNode::Item { cmd: 42081, label: "Sort Lines Lex. Descending Ignoring Case", shortcut: "" },
        MenuNode::Item { cmd: 42101, label: "Sort Lines In Locale Order Descending", shortcut: "" },
        MenuNode::Item { cmd: 42062, label: "Sort Lines As Integers Descending", shortcut: "" },
        MenuNode::Item { cmd: 42064, label: "Sort Lines As Decimals (Comma) Descending", shortcut: "" },
        MenuNode::Item { cmd: 42066, label: "Sort Lines As Decimals (Dot) Descending", shortcut: "" },
        MenuNode::Item { cmd: 42105, label: "Sort Lines By Length Descending", shortcut: "" },
];
#[rustfmt::skip]
static SUB_10: &[MenuNode] = &[
        MenuNode::Item { cmd: 42022, label: "Toggle Single Line Comment", shortcut: "Ctrl+Q" },
        MenuNode::Item { cmd: 42035, label: "Single Line Comment", shortcut: "Ctrl+K" },
        MenuNode::Item { cmd: 42036, label: "Single Line Uncomment", shortcut: "Ctrl+Shift+K" },
        MenuNode::Item { cmd: 42023, label: "Block Comment", shortcut: "Ctrl+Shift+Q" },
        MenuNode::Item { cmd: 42047, label: "Block Uncomment", shortcut: "" },
];
#[rustfmt::skip]
static SUB_11: &[MenuNode] = &[
        MenuNode::Item { cmd: 50000, label: "Function Completion", shortcut: "" },
        MenuNode::Item { cmd: 50001, label: "Word Completion", shortcut: "" },
        MenuNode::Item { cmd: 50002, label: "Function Parameters Hint", shortcut: "" },
        MenuNode::Item { cmd: 50010, label: "Function Parameters Previous Hint", shortcut: "" },
        MenuNode::Item { cmd: 50011, label: "Function Parameters Next Hint", shortcut: "" },
        MenuNode::Item { cmd: 50006, label: "Path Completion", shortcut: "" },
];
#[rustfmt::skip]
static SUB_12: &[MenuNode] = &[
        MenuNode::Item { cmd: 45001, label: "Windows (CR LF)", shortcut: "" },
        MenuNode::Item { cmd: 45002, label: "Unix (LF)", shortcut: "" },
        MenuNode::Item { cmd: 45003, label: "Macintosh (CR)", shortcut: "" },
];
#[rustfmt::skip]
static SUB_13: &[MenuNode] = &[
        MenuNode::Item { cmd: 42024, label: "Trim Trailing Space", shortcut: "" },
        MenuNode::Item { cmd: 42042, label: "Trim Leading Space", shortcut: "" },
        MenuNode::Item { cmd: 42043, label: "Trim Leading and Trailing Space", shortcut: "" },
        MenuNode::Item { cmd: 42044, label: "EOL to Space", shortcut: "" },
        MenuNode::Item { cmd: 42045, label: "Trim both and EOL to Space", shortcut: "" },
        MenuNode::Sep,
        MenuNode::Item { cmd: 42046, label: "TAB to Space", shortcut: "" },
        MenuNode::Item { cmd: 42054, label: "Space to TAB (All)", shortcut: "" },
        MenuNode::Item { cmd: 42053, label: "Space to TAB (Leading)", shortcut: "" },
];
#[rustfmt::skip]
static SUB_14: &[MenuNode] = &[
        MenuNode::Item { cmd: 42038, label: "Paste HTML Content", shortcut: "" },
        MenuNode::Item { cmd: 42039, label: "Paste RTF Content", shortcut: "" },
        MenuNode::Sep,
        MenuNode::Item { cmd: 42048, label: "Copy Binary Content", shortcut: "" },
        MenuNode::Item { cmd: 42049, label: "Cut Binary Content", shortcut: "" },
        MenuNode::Item { cmd: 42050, label: "Paste Binary Content", shortcut: "" },
];
#[rustfmt::skip]
static SUB_15: &[MenuNode] = &[
        MenuNode::Item { cmd: 42073, label: "Open File", shortcut: "" },
        MenuNode::Item { cmd: 42074, label: "Open Containing Folder in Explorer", shortcut: "" },
        MenuNode::Sep,
        MenuNode::Item { cmd: 42075, label: "Search on Internet", shortcut: "" },
        MenuNode::Item { cmd: 42076, label: "Change Search Engine...", shortcut: "" },
];
#[rustfmt::skip]
static SUB_16: &[MenuNode] = &[
        MenuNode::Item { cmd: 42090, label: "Ignore Case & Whole Word", shortcut: "" },
        MenuNode::Item { cmd: 42091, label: "Match Case Only", shortcut: "" },
        MenuNode::Item { cmd: 42092, label: "Match Whole Word Only", shortcut: "" },
        MenuNode::Item { cmd: 42093, label: "Match Case & Whole Word", shortcut: "" },
];
#[rustfmt::skip]
static SUB_17: &[MenuNode] = &[
        MenuNode::Item { cmd: 42094, label: "Ignore Case & Whole Word", shortcut: "" },
        MenuNode::Item { cmd: 42095, label: "Match Case Only", shortcut: "" },
        MenuNode::Item { cmd: 42096, label: "Match Whole Word Only", shortcut: "" },
        MenuNode::Item { cmd: 42097, label: "Match Case & Whole Word", shortcut: "" },
];
#[rustfmt::skip]
static SUB_18: &[MenuNode] = &[
        MenuNode::Item { cmd: 42028, label: "Read-Only on Current Document", shortcut: "" },
        MenuNode::Item { cmd: 42102, label: "Read-Only for All Documents", shortcut: "" },
        MenuNode::Item { cmd: 42103, label: "Clear Read-Only for All Documents", shortcut: "" },
];
#[rustfmt::skip]
static TOP_4: &[MenuNode] = &[
    MenuNode::Item { cmd: 42003, label: "Undo", shortcut: "" },
    MenuNode::Item { cmd: 42004, label: "Redo", shortcut: "" },
    MenuNode::Sep,
    MenuNode::Item { cmd: 42001, label: "Cut", shortcut: "Ctrl+X" },
    MenuNode::Item { cmd: 42002, label: "Copy", shortcut: "Ctrl+Ins" },
    MenuNode::Item { cmd: 42005, label: "Paste", shortcut: "Ctrl+V" },
    MenuNode::Item { cmd: 42006, label: "Delete", shortcut: "" },
    MenuNode::Item { cmd: 42007, label: "Select All", shortcut: "" },
    MenuNode::Item { cmd: 42020, label: "Begin/End Select", shortcut: "Ctrl+Shift+B" },
    MenuNode::Item { cmd: 42089, label: "Begin/End Select in Column Mode", shortcut: "Alt+Shift+B" },
    MenuNode::Sep,
    MenuNode::Sub { label: "Insert", items: SUB_5, hint: "" },
    MenuNode::Sub { label: "Copy to Clipboard", items: SUB_6, hint: "" },
    MenuNode::Sub { label: "Indent", items: SUB_7, hint: "" },
    MenuNode::Sub { label: "Convert Case to", items: SUB_8, hint: "" },
    MenuNode::Sub { label: "Line Operations", items: SUB_9, hint: "" },
    MenuNode::Sub { label: "Comment/Uncomment", items: SUB_10, hint: "" },
    MenuNode::Sub { label: "Auto-Completion", items: SUB_11, hint: "" },
    MenuNode::Sub { label: "EOL Conversion", items: SUB_12, hint: "" },
    MenuNode::Sub { label: "Blank Operations", items: SUB_13, hint: "" },
    MenuNode::Sub { label: "Paste Special", items: SUB_14, hint: "" },
    MenuNode::Sub { label: "On Selection", items: SUB_15, hint: "" },
    MenuNode::Sep,
    MenuNode::Sub { label: "Multi-select All", items: SUB_16, hint: "" },
    MenuNode::Sub { label: "Multi-select Next", items: SUB_17, hint: "" },
    MenuNode::Item { cmd: 42098, label: "Undo the Latest Added Multi-Select", shortcut: "" },
    MenuNode::Item { cmd: 42099, label: "Skip Current & Go to Next Multi-select", shortcut: "" },
    MenuNode::Sep,
    MenuNode::Item { cmd: 42037, label: "Column Mode...", shortcut: "" },
    MenuNode::Item { cmd: 42034, label: "Column Editor...", shortcut: "Alt+C" },
    MenuNode::Item { cmd: 42051, label: "Character Panel", shortcut: "" },
    MenuNode::Item { cmd: 42052, label: "Clipboard History", shortcut: "" },
    MenuNode::Sep,
    MenuNode::Sub { label: "Read-Only in NotepadX", items: SUB_18, hint: "" },
    MenuNode::Item { cmd: 42033, label: "Read-Only Attribute in Windows", shortcut: "" },
];
#[rustfmt::skip]
static SUB_20: &[MenuNode] = &[
        MenuNode::Item { cmd: 43067, label: "Go to Next Change", shortcut: "" },
        MenuNode::Item { cmd: 43068, label: "Go to Previous Change", shortcut: "" },
        MenuNode::Item { cmd: 43069, label: "Clear Change History", shortcut: "" },
];
#[rustfmt::skip]
static SUB_21: &[MenuNode] = &[
        MenuNode::Item { cmd: 43022, label: "Using 1st Style", shortcut: "" },
        MenuNode::Item { cmd: 43024, label: "Using 2nd Style", shortcut: "" },
        MenuNode::Item { cmd: 43026, label: "Using 3rd Style", shortcut: "" },
        MenuNode::Item { cmd: 43028, label: "Using 4th Style", shortcut: "" },
        MenuNode::Item { cmd: 43030, label: "Using 5th Style", shortcut: "" },
];
#[rustfmt::skip]
static SUB_22: &[MenuNode] = &[
        MenuNode::Item { cmd: 43062, label: "Using 1st Style", shortcut: "" },
        MenuNode::Item { cmd: 43063, label: "Using 2nd Style", shortcut: "" },
        MenuNode::Item { cmd: 43064, label: "Using 3rd Style", shortcut: "" },
        MenuNode::Item { cmd: 43065, label: "Using 4th Style", shortcut: "" },
        MenuNode::Item { cmd: 43066, label: "Using 5th Style", shortcut: "" },
];
#[rustfmt::skip]
static SUB_23: &[MenuNode] = &[
        MenuNode::Item { cmd: 43023, label: "Clear 1st Style", shortcut: "" },
        MenuNode::Item { cmd: 43025, label: "Clear 2nd Style", shortcut: "" },
        MenuNode::Item { cmd: 43027, label: "Clear 3rd Style", shortcut: "" },
        MenuNode::Item { cmd: 43029, label: "Clear 4th Style", shortcut: "" },
        MenuNode::Item { cmd: 43031, label: "Clear 5th Style", shortcut: "" },
        MenuNode::Item { cmd: 43032, label: "Clear all Styles", shortcut: "" },
];
#[rustfmt::skip]
static SUB_24: &[MenuNode] = &[
        MenuNode::Item { cmd: 43033, label: "1st Style", shortcut: "Ctrl+Shift+1" },
        MenuNode::Item { cmd: 43034, label: "2nd Style", shortcut: "Ctrl+Shift+2" },
        MenuNode::Item { cmd: 43035, label: "3rd Style", shortcut: "Ctrl+Shift+3" },
        MenuNode::Item { cmd: 43036, label: "4th Style", shortcut: "Ctrl+Shift+4" },
        MenuNode::Item { cmd: 43037, label: "5th Style", shortcut: "Ctrl+Shift+5" },
        MenuNode::Item { cmd: 43038, label: "Find Mark Style", shortcut: "Ctrl+Shift+0" },
];
#[rustfmt::skip]
static SUB_25: &[MenuNode] = &[
        MenuNode::Item { cmd: 43039, label: "1st Style", shortcut: "Ctrl+1" },
        MenuNode::Item { cmd: 43040, label: "2nd Style", shortcut: "Ctrl+2" },
        MenuNode::Item { cmd: 43041, label: "3rd Style", shortcut: "Ctrl+3" },
        MenuNode::Item { cmd: 43042, label: "4th Style", shortcut: "Ctrl+4" },
        MenuNode::Item { cmd: 43043, label: "5th Style", shortcut: "Ctrl+5" },
        MenuNode::Item { cmd: 43044, label: "Find Mark Style", shortcut: "Ctrl+0" },
];
#[rustfmt::skip]
static SUB_26: &[MenuNode] = &[
        MenuNode::Item { cmd: 43055, label: "1st Style", shortcut: "" },
        MenuNode::Item { cmd: 43056, label: "2nd Style", shortcut: "" },
        MenuNode::Item { cmd: 43057, label: "3rd Style", shortcut: "" },
        MenuNode::Item { cmd: 43058, label: "4th Style", shortcut: "" },
        MenuNode::Item { cmd: 43059, label: "5th Style", shortcut: "" },
        MenuNode::Item { cmd: 43060, label: "All Styles", shortcut: "" },
        MenuNode::Item { cmd: 43061, label: "Find Mark Style", shortcut: "" },
];
#[rustfmt::skip]
static SUB_27: &[MenuNode] = &[
        MenuNode::Item { cmd: 43005, label: "Toggle Bookmark", shortcut: "Ctrl+F2" },
        MenuNode::Item { cmd: 43006, label: "Next Bookmark", shortcut: "F2" },
        MenuNode::Item { cmd: 43007, label: "Previous Bookmark", shortcut: "Shift+F2" },
        MenuNode::Item { cmd: 43008, label: "Clear All Bookmarks", shortcut: "" },
        MenuNode::Item { cmd: 43018, label: "Cut Bookmarked Lines", shortcut: "" },
        MenuNode::Item { cmd: 43019, label: "Copy Bookmarked Lines", shortcut: "" },
        MenuNode::Item { cmd: 43020, label: "Paste to (Replace) Bookmarked Lines", shortcut: "" },
        MenuNode::Item { cmd: 43021, label: "Remove Bookmarked Lines", shortcut: "" },
        MenuNode::Item { cmd: 43051, label: "Remove Non-Bookmarked Lines", shortcut: "" },
        MenuNode::Item { cmd: 43050, label: "Inverse Bookmarks", shortcut: "" },
];
#[rustfmt::skip]
static TOP_19: &[MenuNode] = &[
    MenuNode::Item { cmd: 43001, label: "Find...", shortcut: "Ctrl+F" },
    MenuNode::Item { cmd: 43013, label: "Find in Files...", shortcut: "Ctrl+Shift+F" },
    MenuNode::Item { cmd: 43002, label: "Find Next", shortcut: "F3" },
    MenuNode::Item { cmd: 43010, label: "Find Previous", shortcut: "Shift+F3" },
    MenuNode::Item { cmd: 43048, label: "Select and Find Next", shortcut: "Ctrl+F3" },
    MenuNode::Item { cmd: 43049, label: "Select and Find Previous", shortcut: "Ctrl+Shift+F3" },
    MenuNode::Item { cmd: 43014, label: "Find (Volatile) Next", shortcut: "Ctrl+Alt+F3" },
    MenuNode::Item { cmd: 43015, label: "Find (Volatile) Previous", shortcut: "Ctrl+Alt+Shift+F3" },
    MenuNode::Item { cmd: 43003, label: "Replace...", shortcut: "Ctrl+H" },
    MenuNode::Item { cmd: 43011, label: "Incremental Search", shortcut: "Ctrl+Alt+I" },
    MenuNode::Item { cmd: 43045, label: "Search Results Window", shortcut: "F7" },
    MenuNode::Item { cmd: 43046, label: "Next Search Result", shortcut: "F4" },
    MenuNode::Item { cmd: 43047, label: "Previous Search Result", shortcut: "Shift+F4" },
    MenuNode::Item { cmd: 43004, label: "Go to...", shortcut: "Ctrl+G" },
    MenuNode::Item { cmd: 43009, label: "Go to Matching Brace", shortcut: "Ctrl+B" },
    MenuNode::Item { cmd: 43053, label: "Select All In-between {} [] or ()", shortcut: "Ctrl+Alt+B" },
    MenuNode::Item { cmd: 43054, label: "Mark...", shortcut: "Ctrl+M" },
    MenuNode::Sep,
    MenuNode::Sub { label: "Change History", items: SUB_20, hint: "" },
    MenuNode::Sep,
    MenuNode::Sub { label: "Style All Occurrences of Token", items: SUB_21, hint: "" },
    MenuNode::Sub { label: "Style One Token", items: SUB_22, hint: "" },
    MenuNode::Sub { label: "Clear Style", items: SUB_23, hint: "" },
    MenuNode::Sub { label: "Jump Up", items: SUB_24, hint: "" },
    MenuNode::Sub { label: "Jump Down", items: SUB_25, hint: "" },
    MenuNode::Sub { label: "Copy Styled Text", items: SUB_26, hint: "" },
    MenuNode::Sep,
    MenuNode::Sub { label: "Bookmark", items: SUB_27, hint: "" },
    MenuNode::Sep,
    MenuNode::Item { cmd: 43052, label: "Find characters in range...", shortcut: "" },
];
#[rustfmt::skip]
static SUB_29: &[MenuNode] = &[
        MenuNode::Item { cmd: 44100, label: "Firefox", shortcut: "" },
        MenuNode::Item { cmd: 44101, label: "Chrome", shortcut: "" },
        MenuNode::Item { cmd: 44102, label: "Edge", shortcut: "" },
        MenuNode::Item { cmd: 44103, label: "IE", shortcut: "" },
];
#[rustfmt::skip]
static SUB_30: &[MenuNode] = &[
        MenuNode::Item { cmd: 44025, label: "Show Space and Tab", shortcut: "" },
        MenuNode::Item { cmd: 44026, label: "Show End of Line", shortcut: "" },
        MenuNode::Item { cmd: 44130, label: "Show Non-Printing Characters", shortcut: "" },
        MenuNode::Item { cmd: 44131, label: "Show Control Characters & Unicode EOL", shortcut: "" },
        MenuNode::Item { cmd: 44019, label: "Show All Characters", shortcut: "" },
        MenuNode::Sep,
        MenuNode::Item { cmd: 44020, label: "Show Indent Guide", shortcut: "" },
        MenuNode::Item { cmd: 44041, label: "Show Wrap Symbol", shortcut: "" },
];
#[rustfmt::skip]
static SUB_31: &[MenuNode] = &[
        MenuNode::Item { cmd: 44023, label: "Zoom In (Ctrl+Mouse Wheel Up)", shortcut: "Ctrl+Num +" },
        MenuNode::Item { cmd: 44024, label: "Zoom Out (Ctrl+Mouse Wheel Down)", shortcut: "Ctrl+Num -" },
        MenuNode::Item { cmd: 44033, label: "Restore Default Zoom", shortcut: "Ctrl+Num /" },
];
#[rustfmt::skip]
static SUB_32: &[MenuNode] = &[
        MenuNode::Item { cmd: 10001, label: "Move to Other View", shortcut: "" },
        MenuNode::Item { cmd: 10002, label: "Clone to Other View", shortcut: "" },
        MenuNode::Item { cmd: 10003, label: "Move to New Instance", shortcut: "" },
        MenuNode::Item { cmd: 10004, label: "Open in New Instance", shortcut: "" },
];
#[rustfmt::skip]
static SUB_33: &[MenuNode] = &[
        MenuNode::Item { cmd: 44086, label: "1st Tab", shortcut: "Ctrl+Num 1" },
        MenuNode::Item { cmd: 44087, label: "2nd Tab", shortcut: "Ctrl+Num 2" },
        MenuNode::Item { cmd: 44088, label: "3rd Tab", shortcut: "Ctrl+Num 3" },
        MenuNode::Item { cmd: 44089, label: "4th Tab", shortcut: "Ctrl+Num 4" },
        MenuNode::Item { cmd: 44090, label: "5th Tab", shortcut: "Ctrl+Num 5" },
        MenuNode::Item { cmd: 44091, label: "6th Tab", shortcut: "Ctrl+Num 6" },
        MenuNode::Item { cmd: 44092, label: "7th Tab", shortcut: "Ctrl+Num 7" },
        MenuNode::Item { cmd: 44093, label: "8th Tab", shortcut: "Ctrl+Num 8" },
        MenuNode::Item { cmd: 44094, label: "9th Tab", shortcut: "Ctrl+Num 9" },
        MenuNode::Sep,
        MenuNode::Item { cmd: 44116, label: "First Tab", shortcut: "" },
        MenuNode::Item { cmd: 44117, label: "Last Tab", shortcut: "" },
        MenuNode::Item { cmd: 44095, label: "Next Tab", shortcut: "Ctrl+PgDn" },
        MenuNode::Item { cmd: 44096, label: "Previous Tab", shortcut: "Ctrl+PgUp" },
        MenuNode::Sep,
        MenuNode::Item { cmd: 10005, label: "Move to Start", shortcut: "" },
        MenuNode::Item { cmd: 10006, label: "Move to End", shortcut: "" },
        MenuNode::Item { cmd: 44098, label: "Move Tab Forward", shortcut: "Ctrl+Shift+PgDn" },
        MenuNode::Item { cmd: 44099, label: "Move Tab Backward", shortcut: "Ctrl+Shift+PgUp" },
        MenuNode::Sep,
        MenuNode::Item { cmd: 44111, label: "Apply Color 1", shortcut: "" },
        MenuNode::Item { cmd: 44112, label: "Apply Color 2", shortcut: "" },
        MenuNode::Item { cmd: 44113, label: "Apply Color 3", shortcut: "" },
        MenuNode::Item { cmd: 44114, label: "Apply Color 4", shortcut: "" },
        MenuNode::Item { cmd: 44115, label: "Apply Color 5", shortcut: "" },
        MenuNode::Item { cmd: 44110, label: "Remove Color", shortcut: "" },
];
#[rustfmt::skip]
static SUB_34: &[MenuNode] = &[
        MenuNode::Item { cmd: 44051, label: "1", shortcut: "Alt+1" },
        MenuNode::Item { cmd: 44052, label: "2", shortcut: "Alt+2" },
        MenuNode::Item { cmd: 44053, label: "3", shortcut: "Alt+3" },
        MenuNode::Item { cmd: 44054, label: "4", shortcut: "Alt+4" },
        MenuNode::Item { cmd: 44055, label: "5", shortcut: "Alt+5" },
        MenuNode::Item { cmd: 44056, label: "6", shortcut: "Alt+6" },
        MenuNode::Item { cmd: 44057, label: "7", shortcut: "Alt+7" },
        MenuNode::Item { cmd: 44058, label: "8", shortcut: "Alt+8" },
];
#[rustfmt::skip]
static SUB_35: &[MenuNode] = &[
        MenuNode::Item { cmd: 44061, label: "1", shortcut: "Alt+Shift+1" },
        MenuNode::Item { cmd: 44062, label: "2", shortcut: "Alt+Shift+2" },
        MenuNode::Item { cmd: 44063, label: "3", shortcut: "Alt+Shift+3" },
        MenuNode::Item { cmd: 44064, label: "4", shortcut: "Alt+Shift+4" },
        MenuNode::Item { cmd: 44065, label: "5", shortcut: "Alt+Shift+5" },
        MenuNode::Item { cmd: 44066, label: "6", shortcut: "Alt+Shift+6" },
        MenuNode::Item { cmd: 44067, label: "7", shortcut: "Alt+Shift+7" },
        MenuNode::Item { cmd: 44068, label: "8", shortcut: "Alt+Shift+8" },
];
#[rustfmt::skip]
static SUB_36: &[MenuNode] = &[
        MenuNode::Item { cmd: 44081, label: "Project Panel 1", shortcut: "" },
        MenuNode::Item { cmd: 44082, label: "Project Panel 2", shortcut: "" },
        MenuNode::Item { cmd: 44083, label: "Project Panel 3", shortcut: "" },
];
#[rustfmt::skip]
static TOP_28: &[MenuNode] = &[
    MenuNode::Item { cmd: 44034, label: "Always on Top", shortcut: "" },
    MenuNode::Item { cmd: 44032, label: "Toggle Full Screen Mode", shortcut: "F11" },
    MenuNode::Item { cmd: 44009, label: "Post-It", shortcut: "F12" },
    MenuNode::Item { cmd: 44011, label: "Distraction Free Mode", shortcut: "" },
    MenuNode::Sep,
    MenuNode::Sub { label: "View Current File in", items: SUB_29, hint: "" },
    MenuNode::Sep,
    MenuNode::Sub { label: "Show Symbol", items: SUB_30, hint: "" },
    MenuNode::Sub { label: "Zoom", items: SUB_31, hint: "" },
    MenuNode::Sub { label: "Move/Clone Current Document", items: SUB_32, hint: "" },
    MenuNode::Sub { label: "Tab", items: SUB_33, hint: "" },
    MenuNode::Item { cmd: 44022, label: "Word wrap", shortcut: "" },
    MenuNode::Item { cmd: 44072, label: "Focus on Another View", shortcut: "F8" },
    MenuNode::Item { cmd: 44042, label: "Hide Lines", shortcut: "Alt+H" },
    MenuNode::Sep,
    MenuNode::Item { cmd: 44010, label: "Fold All", shortcut: "Alt+0" },
    MenuNode::Item { cmd: 44029, label: "Unfold All", shortcut: "Alt+Shift+0" },
    MenuNode::Item { cmd: 44030, label: "Fold Current Level", shortcut: "Ctrl+Alt+F" },
    MenuNode::Item { cmd: 44031, label: "Unfold Current Level", shortcut: "Ctrl+Alt+Shift+F" },
    MenuNode::Sub { label: "Fold Level", items: SUB_34, hint: "" },
    MenuNode::Sub { label: "Unfold Level", items: SUB_35, hint: "" },
    MenuNode::Sep,
    MenuNode::Item { cmd: 44049, label: "Summary...", shortcut: "" },
    MenuNode::Sep,
    MenuNode::Sub { label: "Project Panels", items: SUB_36, hint: "" },
    MenuNode::Item { cmd: 44085, label: "Folder as Workspace", shortcut: "" },
    MenuNode::Item { cmd: 44080, label: "Document Map", shortcut: "" },
    MenuNode::Item { cmd: 44070, label: "Document List", shortcut: "" },
    MenuNode::Item { cmd: 44084, label: "Function List", shortcut: "" },
    MenuNode::Sep,
    MenuNode::Item { cmd: 44035, label: "Synchronize Vertical Scrolling", shortcut: "" },
    MenuNode::Item { cmd: 44036, label: "Synchronize Horizontal Scrolling", shortcut: "" },
    MenuNode::Sep,
    MenuNode::Item { cmd: 42026, label: "Text Direction RTL", shortcut: "Ctrl+Alt+R" },
    MenuNode::Item { cmd: 42027, label: "Text Direction LTR", shortcut: "Ctrl+Alt+L" },
    MenuNode::Sep,
    MenuNode::Item { cmd: 44097, label: "Monitoring (tail -f)", shortcut: "" },
];
#[rustfmt::skip]
static SUB_39: &[MenuNode] = &[
            MenuNode::Item { cmd: 45034, label: "ISO 8859-6", shortcut: "" },
            MenuNode::Item { cmd: 45045, label: "OEM 720", shortcut: "" },
            MenuNode::Item { cmd: 45026, label: "Windows-1256", shortcut: "" },
];
#[rustfmt::skip]
static SUB_40: &[MenuNode] = &[
            MenuNode::Item { cmd: 45032, label: "ISO 8859-4", shortcut: "" },
            MenuNode::Item { cmd: 45040, label: "ISO 8859-13", shortcut: "" },
            MenuNode::Item { cmd: 45047, label: "OEM 775", shortcut: "" },
            MenuNode::Item { cmd: 45027, label: "Windows-1257", shortcut: "" },
];
#[rustfmt::skip]
static SUB_41: &[MenuNode] = &[
            MenuNode::Item { cmd: 45041, label: "ISO 8859-14", shortcut: "" },
];
#[rustfmt::skip]
static SUB_42: &[MenuNode] = &[
            MenuNode::Item { cmd: 45033, label: "ISO 8859-5", shortcut: "" },
            MenuNode::Item { cmd: 45068, label: "KOI8-R", shortcut: "" },
            MenuNode::Item { cmd: 45067, label: "KOI8-U", shortcut: "" },
            MenuNode::Item { cmd: 45066, label: "Macintosh", shortcut: "" },
            MenuNode::Item { cmd: 45050, label: "OEM 855", shortcut: "" },
            MenuNode::Item { cmd: 45058, label: "OEM 866", shortcut: "" },
            MenuNode::Item { cmd: 45021, label: "Windows-1251", shortcut: "" },
];
#[rustfmt::skip]
static SUB_43: &[MenuNode] = &[
            MenuNode::Item { cmd: 45049, label: "OEM 852", shortcut: "" },
            MenuNode::Item { cmd: 45020, label: "Windows-1250", shortcut: "" },
];
#[rustfmt::skip]
static SUB_44: &[MenuNode] = &[
            MenuNode::Item { cmd: 45060, label: "Big5 (Traditional)", shortcut: "" },
            MenuNode::Item { cmd: 45061, label: "GB2312 (Simplified)", shortcut: "" },
];
#[rustfmt::skip]
static SUB_45: &[MenuNode] = &[
            MenuNode::Item { cmd: 45030, label: "ISO 8859-2", shortcut: "" },
];
#[rustfmt::skip]
static SUB_46: &[MenuNode] = &[
            MenuNode::Item { cmd: 45035, label: "ISO 8859-7", shortcut: "" },
            MenuNode::Item { cmd: 45046, label: "OEM 737", shortcut: "" },
            MenuNode::Item { cmd: 45059, label: "OEM 869", shortcut: "" },
            MenuNode::Item { cmd: 45023, label: "Windows-1253", shortcut: "" },
];
#[rustfmt::skip]
static SUB_47: &[MenuNode] = &[
            MenuNode::Item { cmd: 45036, label: "ISO 8859-8", shortcut: "" },
            MenuNode::Item { cmd: 45055, label: "OEM 862", shortcut: "" },
            MenuNode::Item { cmd: 45025, label: "Windows-1255", shortcut: "" },
];
#[rustfmt::skip]
static SUB_48: &[MenuNode] = &[
            MenuNode::Item { cmd: 45062, label: "Shift-JIS", shortcut: "" },
];
#[rustfmt::skip]
static SUB_49: &[MenuNode] = &[
            MenuNode::Item { cmd: 45063, label: "Windows 949", shortcut: "" },
            MenuNode::Item { cmd: 45064, label: "EUC-KR", shortcut: "" },
];
#[rustfmt::skip]
static SUB_50: &[MenuNode] = &[
            MenuNode::Item { cmd: 45054, label: "OEM 861 : Icelandic", shortcut: "" },
            MenuNode::Item { cmd: 45057, label: "OEM 865 : Nordic", shortcut: "" },
];
#[rustfmt::skip]
static SUB_51: &[MenuNode] = &[
            MenuNode::Item { cmd: 45065, label: "TIS-620", shortcut: "" },
];
#[rustfmt::skip]
static SUB_52: &[MenuNode] = &[
            MenuNode::Item { cmd: 45031, label: "ISO 8859-3", shortcut: "" },
            MenuNode::Item { cmd: 45037, label: "ISO 8859-9", shortcut: "" },
            MenuNode::Item { cmd: 45051, label: "OEM 857", shortcut: "" },
            MenuNode::Item { cmd: 45024, label: "Windows-1254", shortcut: "" },
];
#[rustfmt::skip]
static SUB_53: &[MenuNode] = &[
            MenuNode::Item { cmd: 45029, label: "ISO 8859-1", shortcut: "" },
            MenuNode::Item { cmd: 45042, label: "ISO 8859-15", shortcut: "" },
            MenuNode::Item { cmd: 45048, label: "OEM 850", shortcut: "" },
            MenuNode::Item { cmd: 45052, label: "OEM 858", shortcut: "" },
            MenuNode::Item { cmd: 45053, label: "OEM 860 : Portuguese", shortcut: "" },
            MenuNode::Item { cmd: 45056, label: "OEM 863 : French", shortcut: "" },
            MenuNode::Item { cmd: 45044, label: "OEM-US", shortcut: "" },
            MenuNode::Item { cmd: 45022, label: "Windows-1252", shortcut: "" },
];
#[rustfmt::skip]
static SUB_54: &[MenuNode] = &[
            MenuNode::Item { cmd: 45028, label: "Windows-1258", shortcut: "" },
];
#[rustfmt::skip]
static SUB_38: &[MenuNode] = &[
        MenuNode::Sub { label: "Arabic", items: SUB_39, hint: "" },
        MenuNode::Sub { label: "Baltic", items: SUB_40, hint: "" },
        MenuNode::Sub { label: "Celtic", items: SUB_41, hint: "" },
        MenuNode::Sub { label: "Cyrillic", items: SUB_42, hint: "" },
        MenuNode::Sub { label: "Central European", items: SUB_43, hint: "" },
        MenuNode::Sub { label: "Chinese", items: SUB_44, hint: "" },
        MenuNode::Sub { label: "Eastern European", items: SUB_45, hint: "" },
        MenuNode::Sub { label: "Greek", items: SUB_46, hint: "" },
        MenuNode::Sub { label: "Hebrew", items: SUB_47, hint: "" },
        MenuNode::Sub { label: "Japanese", items: SUB_48, hint: "" },
        MenuNode::Sub { label: "Korean", items: SUB_49, hint: "" },
        MenuNode::Sub { label: "North European", items: SUB_50, hint: "" },
        MenuNode::Sub { label: "Thai", items: SUB_51, hint: "" },
        MenuNode::Sub { label: "Turkish", items: SUB_52, hint: "" },
        MenuNode::Sub { label: "Western European", items: SUB_53, hint: "" },
        MenuNode::Sub { label: "Vietnamese", items: SUB_54, hint: "" },
];
#[rustfmt::skip]
static TOP_37: &[MenuNode] = &[
    MenuNode::Item { cmd: 45004, label: "ANSI", shortcut: "" },
    MenuNode::Item { cmd: 45008, label: "UTF-8", shortcut: "" },
    MenuNode::Item { cmd: 45005, label: "UTF-8-BOM", shortcut: "" },
    MenuNode::Item { cmd: 45006, label: "UTF-16 BE BOM", shortcut: "" },
    MenuNode::Item { cmd: 45007, label: "UTF-16 LE BOM", shortcut: "" },
    MenuNode::Sub { label: "Character sets", items: SUB_38, hint: "" },
    MenuNode::Sep,
    MenuNode::Item { cmd: 45009, label: "Convert to ANSI", shortcut: "" },
    MenuNode::Item { cmd: 45010, label: "Convert to UTF-8", shortcut: "" },
    MenuNode::Item { cmd: 45011, label: "Convert to UTF-8-BOM", shortcut: "" },
    MenuNode::Item { cmd: 45012, label: "Convert to UTF-16 BE BOM", shortcut: "" },
    MenuNode::Item { cmd: 45013, label: "Convert to UTF-16 LE BOM", shortcut: "" },
];
#[rustfmt::skip]
static TOP_55: &[MenuNode] = &[
    MenuNode::Item { cmd: 46016, label: "None (Normal Text)", shortcut: "" },
    MenuNode::Sep,
    MenuNode::Item { cmd: 46028, label: "ActionScript", shortcut: "" },
    MenuNode::Item { cmd: 46042, label: "Ada", shortcut: "" },
    MenuNode::Item { cmd: 46064, label: "ASN.1", shortcut: "" },
    MenuNode::Item { cmd: 46009, label: "ASP", shortcut: "" },
    MenuNode::Item { cmd: 46033, label: "Assembly", shortcut: "" },
    MenuNode::Item { cmd: 46044, label: "AutoIt", shortcut: "" },
    MenuNode::Item { cmd: 46065, label: "AviSynth", shortcut: "" },
    MenuNode::Item { cmd: 46059, label: "BaanC", shortcut: "" },
    MenuNode::Item { cmd: 46022, label: "Batch", shortcut: "" },
    MenuNode::Item { cmd: 46066, label: "Blitzbasic", shortcut: "" },
    MenuNode::Item { cmd: 46002, label: "C", shortcut: "" },
    MenuNode::Item { cmd: 46023, label: "C#", shortcut: "" },
    MenuNode::Item { cmd: 46003, label: "C++", shortcut: "" },
    MenuNode::Item { cmd: 46040, label: "Caml", shortcut: "" },
    MenuNode::Item { cmd: 46048, label: "CMake", shortcut: "" },
    MenuNode::Item { cmd: 46050, label: "COBOL", shortcut: "" },
    MenuNode::Item { cmd: 46069, label: "CSound", shortcut: "" },
    MenuNode::Item { cmd: 46056, label: "CoffeeScript", shortcut: "" },
    MenuNode::Item { cmd: 46010, label: "CSS", shortcut: "" },
    MenuNode::Item { cmd: 46051, label: "D", shortcut: "" },
    MenuNode::Item { cmd: 46034, label: "Diff", shortcut: "" },
    MenuNode::Item { cmd: 46070, label: "Erlang", shortcut: "" },
    MenuNode::Item { cmd: 46093, label: "ErrorList", shortcut: "" },
    MenuNode::Item { cmd: 46071, label: "ESCRIPT", shortcut: "" },
    MenuNode::Item { cmd: 46072, label: "Forth", shortcut: "" },
    MenuNode::Item { cmd: 46026, label: "Fortran (free form)", shortcut: "" },
    MenuNode::Item { cmd: 46058, label: "Fortran (fixed form)", shortcut: "" },
    MenuNode::Item { cmd: 46068, label: "Freebasic", shortcut: "" },
    MenuNode::Item { cmd: 46087, label: "GDScript", shortcut: "" },
    MenuNode::Item { cmd: 46089, label: "Go", shortcut: "" },
    MenuNode::Item { cmd: 46052, label: "Gui4Cli", shortcut: "" },
    MenuNode::Item { cmd: 46046, label: "Haskell", shortcut: "" },
    MenuNode::Item { cmd: 46088, label: "Hollywood", shortcut: "" },
    MenuNode::Item { cmd: 46005, label: "HTML", shortcut: "" },
    MenuNode::Item { cmd: 46019, label: "INI file", shortcut: "" },
    MenuNode::Item { cmd: 46047, label: "Inno Setup", shortcut: "" },
    MenuNode::Item { cmd: 46061, label: "Intel HEX", shortcut: "" },
    MenuNode::Item { cmd: 46004, label: "Java", shortcut: "" },
    MenuNode::Item { cmd: 46007, label: "JavaScript", shortcut: "" },
    MenuNode::Item { cmd: 46057, label: "JSON", shortcut: "" },
    MenuNode::Item { cmd: 46085, label: "JSON5", shortcut: "" },
    MenuNode::Item { cmd: 46055, label: "JSP", shortcut: "" },
    MenuNode::Item { cmd: 46041, label: "KIXtart", shortcut: "" },
    MenuNode::Item { cmd: 46031, label: "LISP", shortcut: "" },
    MenuNode::Item { cmd: 46073, label: "LaTeX", shortcut: "" },
    MenuNode::Item { cmd: 46024, label: "Lua", shortcut: "" },
    MenuNode::Item { cmd: 46018, label: "Makefile", shortcut: "" },
    MenuNode::Item { cmd: 46045, label: "Matlab", shortcut: "" },
    MenuNode::Item { cmd: 46086, label: "Microsoft Transact-SQL", shortcut: "" },
    MenuNode::Item { cmd: 46074, label: "MMIXAL", shortcut: "" },
    MenuNode::Item { cmd: 46015, label: "MS-DOS Style", shortcut: "" },
    MenuNode::Item { cmd: 46075, label: "Nim", shortcut: "" },
    MenuNode::Item { cmd: 46076, label: "Nncrontab", shortcut: "" },
    MenuNode::Item { cmd: 46029, label: "NSIS", shortcut: "" },
    MenuNode::Item { cmd: 46014, label: "Objective-C", shortcut: "" },
    MenuNode::Item { cmd: 46077, label: "OScript", shortcut: "" },
    MenuNode::Item { cmd: 46011, label: "Pascal", shortcut: "" },
    MenuNode::Item { cmd: 46013, label: "Perl", shortcut: "" },
    MenuNode::Item { cmd: 46008, label: "PHP", shortcut: "" },
    MenuNode::Item { cmd: 46036, label: "PostScript", shortcut: "" },
    MenuNode::Item { cmd: 46053, label: "PowerShell", shortcut: "" },
    MenuNode::Item { cmd: 46035, label: "Properties", shortcut: "" },
    MenuNode::Item { cmd: 46067, label: "Purebasic", shortcut: "" },
    MenuNode::Item { cmd: 46012, label: "Python", shortcut: "" },
    MenuNode::Item { cmd: 46054, label: "R", shortcut: "" },
    MenuNode::Item { cmd: 46090, label: "Raku", shortcut: "" },
    MenuNode::Item { cmd: 46078, label: "REBOL", shortcut: "" },
    MenuNode::Item { cmd: 46079, label: "Registry", shortcut: "" },
    MenuNode::Item { cmd: 46017, label: "Resource file", shortcut: "" },
    MenuNode::Item { cmd: 46037, label: "Ruby", shortcut: "" },
    MenuNode::Item { cmd: 46080, label: "Rust", shortcut: "" },
    MenuNode::Item { cmd: 46092, label: "SAS", shortcut: "" },
    MenuNode::Item { cmd: 46027, label: "Shell", shortcut: "" },
    MenuNode::Item { cmd: 46032, label: "Scheme", shortcut: "" },
    MenuNode::Item { cmd: 46038, label: "Smalltalk", shortcut: "" },
    MenuNode::Item { cmd: 46081, label: "Spice", shortcut: "" },
    MenuNode::Item { cmd: 46020, label: "SQL", shortcut: "" },
    MenuNode::Item { cmd: 46063, label: "Swift", shortcut: "" },
    MenuNode::Item { cmd: 46060, label: "S-Record", shortcut: "" },
    MenuNode::Item { cmd: 46030, label: "TCL", shortcut: "" },
    MenuNode::Item { cmd: 46062, label: "Tektronix extended HEX", shortcut: "" },
    MenuNode::Item { cmd: 46025, label: "TeX", shortcut: "" },
    MenuNode::Item { cmd: 46091, label: "TOML", shortcut: "" },
    MenuNode::Item { cmd: 46082, label: "txt2tags", shortcut: "" },
    MenuNode::Item { cmd: 46084, label: "TypeScript", shortcut: "" },
    MenuNode::Item { cmd: 46043, label: "Verilog", shortcut: "" },
    MenuNode::Item { cmd: 46039, label: "VHDL", shortcut: "" },
    MenuNode::Item { cmd: 46021, label: "Visual Basic", shortcut: "" },
    MenuNode::Item { cmd: 46083, label: "Visual Prolog", shortcut: "" },
    MenuNode::Item { cmd: 46006, label: "XML", shortcut: "" },
    MenuNode::Item { cmd: 46049, label: "YAML", shortcut: "" },
    MenuNode::Sep,
    MenuNode::Item { cmd: 46250, label: "Define your language...", shortcut: "" },
    MenuNode::Item { cmd: 46300, label: "Open User Defined Language folder...", shortcut: "" },
    MenuNode::Item { cmd: 46301, label: "NotepadX User Defined Languages Collection", shortcut: "" },
    MenuNode::Item { cmd: 46180, label: "User-Defined", shortcut: "" },
];
#[rustfmt::skip]
static SUB_57: &[MenuNode] = &[
        MenuNode::Item { cmd: 48005, label: "Import plugin(s)...", shortcut: "" },
        MenuNode::Item { cmd: 48006, label: "Import style theme(s)...", shortcut: "" },
];
#[rustfmt::skip]
static TOP_56: &[MenuNode] = &[
    MenuNode::Item { cmd: 48011, label: "Preferences...", shortcut: "" },
    MenuNode::Item { cmd: 46001, label: "Style Configurator...", shortcut: "" },
    MenuNode::Item { cmd: 48009, label: "Shortcut Mapper...", shortcut: "" },
    MenuNode::Sep,
    MenuNode::Sub { label: "Import", items: SUB_57, hint: "" },
    MenuNode::Sep,
    MenuNode::Item { cmd: 48018, label: "Edit Popup ContextMenu", shortcut: "" },
];
#[rustfmt::skip]
static SUB_59: &[MenuNode] = &[
        MenuNode::Item { cmd: 48501, label: "Generate...", shortcut: "" },
        MenuNode::Item { cmd: 48502, label: "Generate from files...", shortcut: "" },
        MenuNode::Item { cmd: 48503, label: "Generate from selection into clipboard", shortcut: "" },
];
#[rustfmt::skip]
static SUB_60: &[MenuNode] = &[
        MenuNode::Item { cmd: 48507, label: "Generate...", shortcut: "" },
        MenuNode::Item { cmd: 48508, label: "Generate from files...", shortcut: "" },
        MenuNode::Item { cmd: 48509, label: "Generate from selection into clipboard", shortcut: "" },
];
#[rustfmt::skip]
static SUB_61: &[MenuNode] = &[
        MenuNode::Item { cmd: 48504, label: "Generate...", shortcut: "" },
        MenuNode::Item { cmd: 48505, label: "Generate from files...", shortcut: "" },
        MenuNode::Item { cmd: 48506, label: "Generate from selection into clipboard", shortcut: "" },
];
#[rustfmt::skip]
static SUB_62: &[MenuNode] = &[
        MenuNode::Item { cmd: 48510, label: "Generate...", shortcut: "" },
        MenuNode::Item { cmd: 48511, label: "Generate from files...", shortcut: "" },
        MenuNode::Item { cmd: 48512, label: "Generate from selection into clipboard", shortcut: "" },
];
#[rustfmt::skip]
static TOP_58: &[MenuNode] = &[
    MenuNode::Sub { label: "MD5", items: SUB_59, hint: "" },
    MenuNode::Sub { label: "SHA-1", items: SUB_60, hint: "" },
    MenuNode::Sub { label: "SHA-256", items: SUB_61, hint: "" },
    MenuNode::Sub { label: "SHA-512", items: SUB_62, hint: "" },
];
#[rustfmt::skip]
static TOP_63: &[MenuNode] = &[
    MenuNode::Item { cmd: 42018, label: "Start Recording", shortcut: "" },
    MenuNode::Item { cmd: 42019, label: "Stop Recording", shortcut: "" },
    MenuNode::Item { cmd: 42021, label: "Playback", shortcut: "Ctrl+Shift+P" },
    MenuNode::Item { cmd: 42025, label: "Save Current Recorded Macro...", shortcut: "" },
    MenuNode::Item { cmd: 42032, label: "Run a Macro Multiple Times...", shortcut: "" },
    MenuNode::Sep,
    MenuNode::Item { cmd: 90001, label: "Trim Trailing Space and Save", shortcut: "Alt+Shift+S" },
    MenuNode::Sep,
    MenuNode::Item { cmd: 48016, label: "Modify Shortcut/Delete Macro...", shortcut: "" },
];
#[rustfmt::skip]
static TOP_64: &[MenuNode] = &[
    MenuNode::Item { cmd: 49000, label: "Run...", shortcut: "F5" },
    MenuNode::Sep,
    MenuNode::Item { cmd: 90011, label: "Get PHP help", shortcut: "Alt+F1" },
    MenuNode::Item { cmd: 90012, label: "Wikipedia Search", shortcut: "Alt+F2" },
    MenuNode::Item { cmd: 90013, label: "Open selected file path in new instance", shortcut: "Alt+F3" },
    MenuNode::Sep,
    MenuNode::Item { cmd: 48017, label: "Modify Shortcut/Delete Command...", shortcut: "" },
];
#[rustfmt::skip]
static TOP_65: &[MenuNode] = &[
    MenuNode::Item { cmd: 48015, label: "Plugins Admin...", shortcut: "" },
    MenuNode::Sep,
    MenuNode::Item { cmd: 48014, label: "Open Plugins Folder...", shortcut: "" },
];
#[rustfmt::skip]
static SUB_67: &[MenuNode] = &[
        MenuNode::Item { cmd: 11002, label: "Name A to Z", shortcut: "" },
        MenuNode::Item { cmd: 11003, label: "Name Z to A", shortcut: "" },
        MenuNode::Item { cmd: 11004, label: "Path A to Z", shortcut: "" },
        MenuNode::Item { cmd: 11005, label: "Path Z to A", shortcut: "" },
        MenuNode::Item { cmd: 11006, label: "Type A to Z", shortcut: "" },
        MenuNode::Item { cmd: 11007, label: "Type Z to A", shortcut: "" },
        MenuNode::Item { cmd: 11008, label: "Content Length Ascending", shortcut: "" },
        MenuNode::Item { cmd: 11009, label: "Content Length Descending", shortcut: "" },
        MenuNode::Item { cmd: 11010, label: "Modified Time Ascending", shortcut: "" },
        MenuNode::Item { cmd: 11011, label: "Modified Time Descending", shortcut: "" },
];
#[rustfmt::skip]
static TOP_66: &[MenuNode] = &[
    MenuNode::Sub { label: "Sort By", items: SUB_67, hint: "" },
    MenuNode::Item { cmd: 11001, label: "Windows...", shortcut: "" },
    MenuNode::Sep,
];
#[rustfmt::skip]
static TOP_68: &[MenuNode] = &[
    MenuNode::Item { cmd: 47010, label: "Command Line Arguments...", shortcut: "" },
    MenuNode::Sep,
    MenuNode::Item { cmd: 47001, label: "NotepadX Home", shortcut: "" },
    MenuNode::Item { cmd: 47002, label: "NotepadX Project Page", shortcut: "" },
    MenuNode::Item { cmd: 47003, label: "NotepadX Online User Manual", shortcut: "" },
    MenuNode::Item { cmd: 47004, label: "NotepadX Community (Forum)", shortcut: "" },
    MenuNode::Sep,
    MenuNode::Item { cmd: 47006, label: "Update NotepadX", shortcut: "" },
    MenuNode::Item { cmd: 47009, label: "Set Updater Proxy...", shortcut: "" },
    MenuNode::Sep,
    MenuNode::Item { cmd: 47012, label: "Debug Info...", shortcut: "" },
    MenuNode::Item { cmd: 47000, label: "About NotepadX", shortcut: "F1" },
];

#[rustfmt::skip]
pub static TOP_MENUS: &[(&str, &[MenuNode], &str)] = &[
    ("File", TOP_0, ""),
    ("Edit", TOP_4, ""),
    ("Search", TOP_19, ""),
    ("View", TOP_28, ""),
    ("Encoding", TOP_37, ""),
    ("Language", TOP_55, ""),
    ("Settings", TOP_56, ""),
    ("Tools", TOP_58, ""),
    ("Macro", TOP_63, ""),
    ("Run", TOP_64, ""),
    ("Plugins", TOP_65, ""),
    ("Window", TOP_66, "windows"),
    ("?", TOP_68, ""),
];

