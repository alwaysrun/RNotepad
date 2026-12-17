//! Main window, command dispatch and view management.
//!
//! The window is a native Win32 top-level window.  Text is hosted either by
//! Scintilla (editable documents) or by the self-drawn large view; hex and
//! results are always self-drawn / owner-data.  All state lives in [`App`],
//! owned by the window through `GWLP_USERDATA` and released in `WM_NCDESTROY`.

use std::cell::{Cell, RefCell};
use std::ffi::OsString;
use std::mem::size_of;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;
use std::time::SystemTime;

use windows::core::{w, BOOL, PCWSTR, PWSTR};
use windows::Win32::Foundation::{
    COLORREF, HANDLE, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM, GlobalFree,
};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, CreateFontW, CreateSolidBrush, DeleteObject, DrawTextW, EndPaint, FillRect,
    FrameRect, GetDC,
    GetMonitorInfoW, GetStockObject, GetSysColor, GetTextExtentPoint32W, IntersectClipRect,
    MonitorFromPoint, MonitorFromRect, RestoreDC, SaveDC, ScreenToClient, SelectClipRgn,
    SelectObject, SetBkMode, SetTextColor, CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY, COLOR_BTNFACE,
    COLOR_BTNTEXT, DEFAULT_CHARSET, DRAW_TEXT_FORMAT, DEFAULT_GUI_FONT, DT_END_ELLIPSIS, DT_LEFT,
    DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER, FF_MODERN, FF_SWISS, FIXED_PITCH, FW_BOLD,
    FW_NORMAL, HBRUSH, HDC, HFONT, HGDIOBJ,
    InvalidateRect, MONITORINFO, MONITOR_DEFAULTTONULL, MONITOR_DEFAULTTOPRIMARY,
    OUT_DEFAULT_PRECIS, PAINTSTRUCT, RDW_ALLCHILDREN, RDW_ERASE, RDW_FRAME, RDW_INVALIDATE,
    RDW_UPDATENOW, RedrawWindow, ReleaseDC, TRANSPARENT, VARIABLE_PITCH, WHITE_BRUSH,
};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData, COPYDATASTRUCT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows::Win32::System::Ole::CF_UNICODETEXT;
use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
use windows::Win32::UI::Controls::Dialogs::{
    GetOpenFileNameW, GetSaveFileNameW, OPENFILENAMEW, OFN_EXPLORER, OFN_FILEMUSTEXIST,
    OFN_NOCHANGEDIR, OFN_OVERWRITEPROMPT, OFN_PATHMUSTEXIST,
};
use windows::Win32::UI::Controls::{
    GetComboBoxInfo, InitCommonControlsEx, BST_CHECKED, CDDS_ITEMPREPAINT, CDDS_PREPAINT,
    CDRF_DODEFAULT, CDRF_NEWFONT, CDRF_NOTIFYITEMDRAW, CDRF_SKIPDEFAULT, COMBOBOXINFO, EM_GETSEL,
    EM_SETSEL,
    ICC_BAR_CLASSES, ICC_LISTVIEW_CLASSES, ICC_WIN95_CLASSES, INITCOMMONCONTROLSEX,
    LIST_VIEW_ITEM_STATE_FLAGS, LVCF_TEXT, LVCF_WIDTH, LVCOLUMNW, LVIS_FOCUSED, LVIS_SELECTED,
    LVITEMW, LVM_ENSUREVISIBLE, LVM_GETITEMRECT, LVM_INSERTCOLUMNW, LVM_SETCOLUMNW,
    LVM_SETEXTENDEDLISTVIEWSTYLE, LVM_SETITEMCOUNT, LVM_SETITEMSTATE, LVN_GETDISPINFOW,
    LVN_ITEMACTIVATE, LVSICF_NOSCROLL, LVS_EX_DOUBLEBUFFER, LVS_EX_FULLROWSELECT, LVS_OWNERDATA,
    LVS_REPORT, LVS_SINGLESEL, NMHDR, NM_CLICK, NM_CUSTOMDRAW, NM_RCLICK, NMLISTVIEW,
    NMLVCUSTOMDRAW, NMLVDISPINFOW, SB_SETPARTS, SB_SETTEXTW, STATUSCLASSNAMEW, WC_LISTVIEWW,
};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetFocus, GetKeyState, ReleaseCapture, SetCapture, SetFocus, VK_ESCAPE, VK_F3, VK_RETURN,
    VK_SHIFT,
};
use windows::Win32::UI::Shell::{
    DefSubclassProc, DragAcceptFiles, DragFinish, DragQueryFileW, SetWindowSubclass, HDROP,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, AppendMenuW, ASFW_ANY, BM_GETCHECK, BM_SETCHECK, BringWindowToTop,
    BS_AUTOCHECKBOX,
    BS_PUSHBUTTON, CallNextHookEx, CB_ADDSTRING, CB_RESETCONTENT,
    ES_AUTOVSCROLL, ES_MULTILINE, ES_READONLY,
    CB_SETDROPPEDWIDTH, CBS_AUTOHSCROLL, CBS_DROPDOWN, CheckMenuItem,
    CreateAcceleratorTableW, CreateMenu, CreatePopupMenu, CreateWindowExW, CREATESTRUCTW,
    CS_HREDRAW, CS_VREDRAW, CW_USEDEFAULT, DefWindowProcW, DestroyMenu, DestroyWindow,
    DispatchMessageW, DrawMenuBar, EnableMenuItem, EnumWindows, FCONTROL, FSHIFT, FVIRTKEY,
    GA_ROOT,
    GetAncestor, GetClassNameW, GetClientRect, GetDlgItem,
    GetCursorPos, GetForegroundWindow, GetMenu, GetMessageW, GetParent, GetSystemMetrics, GetWindow,
    GetWindowPlacement, GetWindowThreadProcessId, GW_OWNER, HWND_TOPMOST, SWP_NOMOVE, SWP_NOSIZE,
    SWP_NOACTIVATE, SWP_NOZORDER, SWP_SHOWWINDOW,
    GetWindowRect,
    GetWindowTextLengthW,
    GetWindowTextW, GetWindowLongPtrW, GWLP_USERDATA, HMENU, HTCLIENT, IDC_ARROW, IDC_SIZENS,
    IDC_SIZEWE, IDNO,
    IDYES, IsWindow, KillTimer, LoadCursorW, MB_DEFBUTTON3, MB_ICONERROR, MB_ICONINFORMATION,
    MB_ICONWARNING, MB_OK,
    MB_YESNOCANCEL, MB_YESNO, MENU_ITEM_FLAGS,
    IsIconic, MessageBoxW, MESSAGEBOX_RESULT, MF_BYCOMMAND, MF_CHECKED, MF_ENABLED,
    MF_GRAYED, MF_POPUP,
    MF_SEPARATOR, MF_STRING, MF_UNCHECKED, MSG, MESSAGEBOX_STYLE, MoveWindow, PostMessageW,
    PostQuitMessage, RegisterClassExW, RegisterClassW, SM_CXVSCROLL, SM_CXSCREEN, SM_CYSCREEN,
    SMTO_ABORTIFHUNG, SW_HIDE, SW_RESTORE, SW_SHOW,
    SW_SHOWMAXIMIZED, SW_SHOWNORMAL, SendMessageTimeoutW, SendMessageW, SetCursor,
    SetForegroundWindow,
    SetMenu, SetParent, SetTimer, SetWindowLongPtrW, SetWindowPos, SetWindowTextW,
    SetWindowsHookExW, ShowWindow, TrackPopupMenuEx,
    TranslateAcceleratorW, TranslateMessage, TPM_LEFTALIGN, TPM_RETURNCMD, UnhookWindowsHookEx,
    WINDOW_STYLE, WH_CBT, WINDOWPLACEMENT,
    WA_INACTIVE, WM_ACTIVATE, WM_CAPTURECHANGED, WM_CHAR, WM_CLOSE, WM_COMMAND, WM_CONTEXTMENU,
    WM_COPY, WM_COPYDATA, WM_CREATE, WM_CUT, WM_DESTROY,
    WM_DROPFILES, WM_GETFONT, WM_KEYDOWN, WM_KILLFOCUS,
    WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_NCCREATE,
    WM_NCDESTROY, WM_NOTIFY, WM_NULL, WM_PAINT, WM_PASTE, WM_SETCURSOR, WM_SETFOCUS, WM_SETTEXT,
    WM_SIZE,
    WM_TIMER,
    WNDCLASSEXW, WNDCLASSW, WS_BORDER, WS_CAPTION, WS_CHILD, WS_CLIPCHILDREN,
    WS_EX_APPWINDOW, WS_EX_CLIENTEDGE, WS_EX_TOOLWINDOW, WS_OVERLAPPEDWINDOW,
    WS_POPUP, WS_SYSMENU, WS_TABSTOP, WS_THICKFRAME, WS_VISIBLE, WS_VSCROLL, WM_SETFONT, ACCEL,
    ACCEL_VIRT_FLAGS,
};

use rnotepad_core::bytes::ByteSource;
use rnotepad_core::codec::{Codec, CodecAction, CodecError};
use rnotepad_core::coord::{CoordMap, RawByteOffset, Utf8Pos};
use rnotepad_core::document::{Document, DocumentKind, ViewMode};
use rnotepad_core::eol::{EolKind, EolWritePolicy};
use rnotepad_core::encoding::{decode, encode, precheck_unmappable, BomPolicy, Charset};
use rnotepad_core::format::{
    Diagnostic, FormatKind, FormatOptions, FormatProvider, JsonFormatProvider, XmlConfigProvider,
};
use rnotepad_core::search::{CompiledQuery, MatchHit, SearchMode, SearchQuery};
use rnotepad_core::text_ops::TextTransform;

use rnotepad_win::dw::{
    MonoFont, DEFAULT_FONT_POINTS, MAX_FONT_POINTS, MIN_FONT_POINTS, rgb,
};
use rnotepad_win::icon::WindowIcons;
use rnotepad_win::notify::ChangeWatcher;
use rnotepad_win::results::{ResultGroup, ResultRow};
use rnotepad_win::save::{save_document, SaveRequest, SaveError};
use rnotepad_win::sci::{
    is_newline_char_added, Scintilla, SCN_CHARADDED_CODE, SCN_UPDATEUI_CODE, SCN_ZOOM_CODE,
};
use rnotepad_win::statusbar::{self, StatusInfo};
use rnotepad_win::view::{
    SharedDoc, SharedViewData, ViewData, ViewKind, ViewWindow, VIEW_TAG_HEX, VIEW_TAG_TEXT,
    WM_APP_VIEW_COPY, WM_APP_VIEW_SYNC,
};

use crate::commands::*;
use crate::jumplist;
use crate::recent::{RecentFiles, RECENT_LIMIT};
use crate::search_history::{SearchHistory, SEARCH_HISTORY_LIMIT};
use crate::session::{Session, ViewLayout};
use crate::settings::{Settings, WindowPlacement};
use crate::tasks::SearchJob;

/// Blank lines keep the layout readable and the geometry explicit.
const WINDOW_WIDTH: i32 = 1100;
const WINDOW_HEIGHT: i32 = 760;
const BODY_BACKGROUND: COLORREF = rgb(255, 255, 255);
const FIND_BAR_BACKGROUND: COLORREF = rgb(246, 246, 246);
/// Colour of the draggable divider between the text and hex panes.
const SPLITTER_COLOR: COLORREF = rgb(206, 206, 206);
/// Colour of the frame that groups the find-bar option check boxes.
const FIND_OPTIONS_BORDER: COLORREF = rgb(206, 206, 206);
/// Ratios the divider drag may not cross, so both panes stay usable.
const MIN_SPLIT_RATIO: f32 = 0.10;
const MAX_SPLIT_RATIO: f32 = 0.90;
/// Extra pixels on each side of the divider that also start a drag.
const SPLITTER_HIT_SLOP: i32 = 3;
const MARGIN_CELLS: i32 = 5;
const CHAR_WIDTH_96DPI: i32 = 8;
const MONO_POINTS: i32 = DEFAULT_FONT_POINTS;
/// Point size change applied by one Increase/Decrease Font Size command.
const FONT_STEP_POINTS: i32 = 1;
/// A restored window must overlap a work area by at least this many pixels
/// horizontally and vertically before it counts as reachable.
const MIN_VISIBLE_EDGE: i32 = 96;
const FONT_FACE: &str = "Consolas";
const CONFIG_INDENT: usize = 2;
const NO_HIT: usize = 0;
const MAX_SCI_HIGHLIGHTS: usize = 2000;
const MAX_REPLACEMENTS: usize = 1_000_000;
const FILE_BUFFER_LEN: usize = 4096;
const FILE_FILTER: &str = "All files\0*.*\0Text files\0*.txt;*.log;*.json;*.csv;*.md\0\0";
const OPEN_TITLE: &str = "Open file";
const SAVE_TITLE: &str = "Save as";
/// File name shown for a document that has never been saved.
const UNTITLED_NAME: &str = "Untitled";
/// Title suffix shown while the editor holds unsaved changes.
const TITLE_LOCAL_CHANGES: &str = " [local changes]";
/// Title suffix shown while the disk copy is newer than the loaded document.
const TITLE_EXTERNAL_CHANGE: &str = " [changed on disk]";
/// Title suffix shown when both sides hold different content.
const TITLE_BOTH_CHANGES: &str = " [local changes, changed on disk]";
/// Caption of prompts that resolve an external change.
const EXTERNAL_CHANGE_CAPTION: &str = "File changed on disk";
/// Caption of the prompt shown when the window closes.
const EXIT_CAPTION: &str = "Exit RNotepad";
/// Status hint after an external change; the user decides whether to reload.
const EXTERNAL_CHANGE_HINT: &str =
    "File changed on disk; use File > Reload to load the disk copy";
/// Extension appended when a Save As name has none of its own.
const SAVE_DEFAULT_EXTENSION: &str = "txt";
/// Product version reported by Cargo and shown by Help > About.
const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
/// Scintilla release bundled with this build, shown by Help > About.
const SCINTILLA_VERSION: &str = "5.6.9";
/// Caption of the quick usage window opened from the Help menu.
const USAGE_CAPTION: &str = "RNotepad Quick Usage";
/// Window class of the read-only usage window.
const USAGE_CLASS_NAME: &str = "RNotepadUsageWindow";
/// Default size requested for a new usage window.
const USAGE_WINDOW_WIDTH: i32 = 860;
const USAGE_WINDOW_HEIGHT: i32 = 700;
/// Padding between the usage window frame and its text, in physical pixels.
const USAGE_TEXT_MARGIN: i32 = 8;
/// Control identifier of the read-only text inside the usage window.
const USAGE_EDIT_ID: u32 = 1;
const USAGE_FONT_FACE: &str = "Consolas";
const USAGE_FONT_POINTS: i32 = 10;
/// Reference shown in a read-only window by Help > Quick Usage.
///
/// The text is plain ASCII so it renders identically in the monospaced edit
/// control; [`usage_text`] converts the line feeds to the CRLF pairs that a
/// multiline edit control requires.
const USAGE_TEXT: &str = concat!(
    "RNotepad - Quick Usage\n",
    "\n",
    "Files\n",
    "  Ctrl+N / Ctrl+O  New / open a file.  Files dropped on the window open\n",
    "                   the same way, and a second launch hands its file to the\n",
    "                   running window.\n",
    "  Ctrl+S / Ctrl+R  Save / reload the file from disk.\n",
    "  Recent Files     File > Recent Files.  Pin an entry to the taskbar jump\n",
    "                   list with Pin Current File.\n",
    "  Large files      Files above 16 MiB open read-only; files that cannot be\n",
    "                   decoded as text open read-only in the Hex view.\n",
    "  Open Folder      File > Open Containing Folder shows the current file.\n",
    "\n",
    "Editing\n",
    "  Enable Editing   Edit > Enable Editing toggles the Scintilla text view\n",
    "                   between editable and read-only.\n",
    "  Undo / Redo      Ctrl+Z / Ctrl+Y.\n",
    "  Clipboard        Ctrl+X / Ctrl+C / Ctrl+V.  Ctrl+A selects everything.\n",
    "\n",
    "Finding text (Ctrl+F)\n",
    "  Next / Prev      F3 walks forward, Shift+F3 walks back.\n",
    "  Find All         Scans the whole document into the Results panel;\n",
    "                   double-click a row there to jump to that match.\n",
    "  Case / Word      Case-sensitive matching / whole words only.\n",
    "  Wrap             Continue from the other end of the document.\n",
    "  Histories        The pattern and replacement fields keep separate\n",
    "                   dropdown histories.\n",
    "\n",
    "Expression search (tick Expr, then Find All)\n",
    "  Logic            Combine terms with AND, OR, NOT and parentheses.\n",
    "                   Adjacent terms mean AND:  error timeout\n",
    "                   is the same as  error AND timeout.\n",
    "                   Operators are standalone words in any case; quote a\n",
    "                   literal operator, e.g. \"and\".\n",
    "  Terms            re: is a regex term, hex: is a raw byte term:\n",
    "                       ERROR AND re:\\d{3,}\n",
    "                       hex:\"DE AD\"\n",
    "  Scope            All terms must match the same logical line; ^ and $\n",
    "                   anchor on that line.  Next / F3 walks existing hits.\n",
    "\n",
    "Replacing text (Ctrl+H)\n",
    "  Replace          Turn on Edit > Enable Editing first.  Replace swaps\n",
    "                   the current match, or moves to the next one.\n",
    "  Replace All      Rewrites every match in the buffer.  Replacement is\n",
    "                   disabled while Expr is on.\n",
    "\n",
    "Views\n",
    "  Text / Hex       View > Text, Hex or Text + Hex switches panes without\n",
    "                   reopening the document.\n",
    "  Results          View > Text + Results docks the list under the text;\n",
    "                   Float Results Panel detaches it.\n",
    "  Follow Tail      Keeps the large text view at the end of a growing log.\n",
    "  Text display     Word Wrap and Increase / Decrease / Reset Font Size.\n",
    "\n",
    "Formatting and cleanup\n",
    "  JSON / XML       Format, Minify and Validate from the Format menu.\n",
    "                   Problems are located by line and column; a failed\n",
    "                   operation never replaces the buffer.\n",
    "  Tools            Removes blank lines, trims leading or trailing\n",
    "                   whitespace and converts TABS and spaces.\n",
    "\n",
    "Encoding and line endings\n",
    "  Encoding         Reinterprets the current bytes.\n",
    "  Convert          Chooses the encoding written on save.\n",
    "  BOM / EOL        Both have their own menus.\n",
    "\n",
    "Troubleshooting\n",
    "  Changed on disk  RNotepad reports external changes in the title bar and\n",
    "                   status bar; use File > Reload to load the disk copy.\n",
    "  Logging          Help > Enable Logging writes a daily log file next to\n",
    "                   the executable.\n",
);

/// Text for the read-only usage window.
///
/// The constant uses line feeds for readability; a multiline edit control
/// only breaks lines at CRLF pairs, so the display path expands them.
fn usage_text() -> String {
    USAGE_TEXT.replace('\n', "\r\n")
}

const STATUS_FONT_FACE: &str = "Segoe UI";
const STATUS_FONT_POINTS: i32 = 9;
const POINTS_PER_INCH: i32 = 72;
const MSG_WRITE_BLOCKED: &str = "This action needs an editable Text view";
const STATUS_WIDTHS: [i32; STATUS_FIELD_COUNT] = [64, 190, 110, 84, 120, 120, 104, 0];
/// Characters contributed per byte by the hex copy format (`AA `).
const HEX_COPY_BYTES_PER_ITEM: usize = 3;
/// Posted by the floating results frame when its client area changed.
const WM_APP_FLOAT_RESIZE: u32 = 0x8000 + 3;
/// Posted when a results display request was dropped during a re-entrant paint.
const WM_APP_RESULTS_REPAINT: u32 = 0x8000 + 4;
/// Subclass identifiers of the two find-bar edit controls.
const SUBCLASS_FIND_EDIT: usize = 1;
const SUBCLASS_REPLACE_EDIT: usize = 2;
/// Subclass identifier of the Scintilla editor, which intercepts right-clicks.
const SUBCLASS_EDITOR: usize = 3;
/// Control character produced by Ctrl+A inside an edit control.
const CHAR_CTRL_A: usize = 0x01;

/// Column headers and widths of the search-hit table.
const RESULT_COLUMNS: [(&str, i32); 3] = [("Line", 60), ("Column", 70), ("Text", 400)];
/// Character budget assumed until the list-view font has been measured.
const RESULT_PREVIEW_FALLBACK_CHARS: usize = 100;
/// Narrowest preview budget, used when the panel is barely wide enough.
const RESULT_PREVIEW_MIN_CHARS: usize = 16;
/// Widest preview budget, so a very wide panel does not build huge strings.
const RESULT_PREVIEW_MAX_CHARS: usize = 512;
/// Preview build-and-measure passes used to fit a cell exactly.
///
/// The first pass uses the average glyph width; the second rescales by the
/// measured width so wide scripts such as CJK still fit without clipping.
const RESULT_PREVIEW_FIT_PASSES: usize = 3;
/// Share of the preview budget kept before the match.
const RESULT_PREVIEW_LEAD_DIVISOR: usize = 3;
const RESULT_PREVIEW_LEAD_MIN_CHARS: usize = 20;
const RESULT_PREVIEW_LEAD_MAX_CHARS: usize = 120;
/// Characters kept after the leading context so the match stays visible.
const RESULT_PREVIEW_MATCH_RESERVE_CHARS: usize = 8;
/// Horizontal padding of one list-view cell, in physical pixels.
const RESULT_CELL_PADDING: i32 = 8;
/// Raw bytes read before a match when the line is longer than the preview.
const RESULT_PREVIEW_PREFIX_BYTES: u64 = 1024;
/// Raw bytes read from a match onwards when the line is longer than the preview.
const RESULT_PREVIEW_SUFFIX_BYTES: u64 = 2048;
/// Marker placed where a hit preview omits text.
const RESULT_PREVIEW_ELLIPSIS: char = '…';
/// Sample text averaged to estimate the advance width of the list-view font.
const RESULT_MEASURE_SAMPLE: &str = "abcdefghijklmnopqrstuvwxyz0123456789";
/// Group header typography and layout.
const RESULT_HEADER_FONT_FACE: &str = "Segoe UI";
const RESULT_HEADER_FONT_POINTS: i32 = 9;
const RESULT_HEADER_INDENT: i32 = 8;
const RESULT_HEADER_EXPANDED_GLYPH: char = '\u{25BC}';
const RESULT_HEADER_COLLAPSED_GLYPH: char = '\u{25B6}';
/// Background of the result row the user is currently viewing.
const ACTIVE_RESULT_BACKGROUND: COLORREF = rgb(204, 228, 247);
/// Item state marking the result row the user is currently viewing.
const RESULT_ITEM_SELECTED: LIST_VIEW_ITEM_STATE_FLAGS =
    LIST_VIEW_ITEM_STATE_FLAGS(LVIS_SELECTED.0 | LVIS_FOCUSED.0);
/// Column headers and widths of the JSON problem table.
const PROBLEM_COLUMNS: [(&str, i32); 3] = [("Line", 60), ("Column", 70), ("Message", 300)];
/// Extended styles of the results list.
///
/// Full-row selection makes a click select the whole hit, and double buffering
/// keeps owner-data repaints from flashing while the hover tip appears.
const LIST_VIEW_EX_STYLE: u32 = LVS_EX_FULLROWSELECT | LVS_EX_DOUBLEBUFFER;
/// Smallest width the preview column may shrink to, in 96-DPI pixels.
const RESULTS_PREVIEW_MIN_WIDTH: i32 = 120;
/// Space reserved right of the preview column so the vertical scrollbar never
/// covers its text, in 96-DPI pixels.
const RESULTS_PREVIEW_GUTTER: i32 = 4;
/// Window class of the floating results frame.
const FLOAT_CLASS_NAME: &str = "RNotepadFloatFrame";
/// Caption of the floating results frame.
const FLOAT_TITLE: &str = "Results";
/// Window class of the main frame.
///
/// The launch hand-off looks for windows of this class, so the name must stay
/// identical to the one used when registering and creating the window.
const MAIN_CLASS_NAME: &str = "RNotepadMainWindow";
/// `dwData` tag identifying a file-open hand-off carried by `WM_COPYDATA`.
const HANDOFF_MAGIC: usize = 0x524E_4F50;
/// `dwData` tag identifying an open request a blank window may accept.
const HANDOFF_MAGIC_BLANK: usize = 0x524E_4F51;
/// Milliseconds another instance may take to acknowledge a hand-off.
const HANDOFF_TIMEOUT_MS: u32 = 2_000;
/// Maximum class name length read back from an enumerated window.
const CLASS_NAME_CAPACITY: usize = 64;
/// Posted by the hand-off handler so reloading never blocks the sender.
const WM_APP_HANDOFF_RELOAD: u32 = 0x8000 + 5;
/// Posted when a blank window accepted the file handed over by a second launch.
const WM_APP_OPEN_PENDING: u32 = 0x8000 + 6;
/// Posted when the usage window is destroyed so the owner forgets its handle.
const WM_APP_USAGE_CLOSED: u32 = 0x8000 + 7;
// Menu items of the results context menu, kept above zero as Win32 requires.
/// Jumps back to the match behind a hit row.
const ID_RESULTS_SHOW_TEXT: u32 = 3001;
/// Expands or collapses the group behind a header row.
const ID_RESULTS_TOGGLE_GROUP: u32 = 3002;
const ID_RESULTS_EXPAND_ALL: u32 = 3003;
const ID_RESULTS_COLLAPSE_ALL: u32 = 3004;
/// Drops the group behind a header row.
const ID_RESULTS_REMOVE_GROUP: u32 = 3005;
/// Drops every group.
const ID_RESULTS_REMOVE_ALL: u32 = 3006;
/// Closes the results panel while keeping the collected groups.
const ID_RESULTS_CLOSE: u32 = 3007;
/// Charset commands and their menu labels, shared by both menus.
const CHARSET_MENU_ITEMS: [(u32, &str); 9] = [
    (ID_ENC_UTF8, "UTF-8"),
    (ID_ENC_UTF16LE, "UTF-16 LE"),
    (ID_ENC_UTF16BE, "UTF-16 BE"),
    (ID_ENC_GBK, "GBK"),
    (ID_ENC_GB18030, "GB18030"),
    (ID_ENC_BIG5, "Big5"),
    (ID_ENC_SHIFT_JIS, "Shift-JIS"),
    (ID_ENC_WINDOWS_1252, "Windows-1252"),
    (ID_ENC_LATIN1, "Latin-1"),
];
/// Byte-conversion commands and their menu labels.
const CONVERT_MENU_ITEMS: [(u32, &str); 9] = [
    (ID_CONVERT_UTF8, "UTF-8"),
    (ID_CONVERT_UTF16LE, "UTF-16 LE"),
    (ID_CONVERT_UTF16BE, "UTF-16 BE"),
    (ID_CONVERT_GBK, "GBK"),
    (ID_CONVERT_GB18030, "GB18030"),
    (ID_CONVERT_BIG5, "Big5"),
    (ID_CONVERT_SHIFT_JIS, "Shift-JIS"),
    (ID_CONVERT_WINDOWS_1252, "Windows-1252"),
    (ID_CONVERT_LATIN1, "Latin-1"),
];
/// EOL commands and their menu labels; the current kind is checked.
const EOL_MENU_ITEMS: [(u32, EolKind, &str); 3] = [
    (ID_EOL_CRLF, EolKind::CrLf, "CRLF"),
    (ID_EOL_LF, EolKind::Lf, "LF"),
    (ID_EOL_CR, EolKind::Cr, "CR"),
];
/// Command ids of the Text Tools menu, one per [`TextTransform`].
fn text_tool_command(transform: TextTransform) -> u32 {
    match transform {
        TextTransform::RemoveBlankLines => ID_TEXT_TOOLS_REMOVE_BLANK_LINES,
        TextTransform::TrimLeadingWhitespace => ID_TEXT_TOOLS_TRIM_LEADING,
        TextTransform::TrimTrailingWhitespace => ID_TEXT_TOOLS_TRIM_TRAILING,
        TextTransform::TabsToSpaces => ID_TEXT_TOOLS_TABS_TO_SPACES,
        TextTransform::SpacesToTabs => ID_TEXT_TOOLS_SPACES_TO_TABS,
    }
}

/// Command ids of the Codec menu, one per codec and action pair.
fn codec_command(codec: Codec, action: CodecAction) -> u32 {
    match (codec, action) {
        (Codec::Base64, CodecAction::Encode) => ID_CODEC_BASE64_ENCODE,
        (Codec::Base64, CodecAction::Decode) => ID_CODEC_BASE64_DECODE,
        (Codec::Base64, CodecAction::Validate) => ID_CODEC_BASE64_VALIDATE,
        (Codec::Base64Url, CodecAction::Encode) => ID_CODEC_BASE64_URL_ENCODE,
        (Codec::Base64Url, CodecAction::Decode) => ID_CODEC_BASE64_URL_DECODE,
        (Codec::Base64Url, CodecAction::Validate) => ID_CODEC_BASE64_URL_VALIDATE,
        (Codec::Url, CodecAction::Encode) => ID_CODEC_URL_ENCODE,
        (Codec::Url, CodecAction::Decode) => ID_CODEC_URL_DECODE,
        (Codec::Url, CodecAction::Validate) => ID_CODEC_URL_VALIDATE,
    }
}

/// Codec entry for a command id, if the id belongs to the Codec menu.
fn codec_action_for(command: u32) -> Option<(Codec, CodecAction)> {
    Codec::ALL.into_iter().find_map(|codec| {
        CodecAction::ALL
            .into_iter()
            .find(|action| codec_command(codec, *action) == command)
            .map(|action| (codec, action))
    })
}
const ACCELERATORS: [ACCEL; 9] = [
    control_accel(b'O', ID_FILE_OPEN),
    control_accel(b'S', ID_FILE_SAVE),
    control_accel(b'R', ID_FILE_RELOAD),
    control_accel(b'F', ID_EDIT_FIND),
    control_accel(b'H', ID_EDIT_REPLACE),
    control_accel(b'N', ID_FILE_NEW),
    // Copy is a window-level accelerator so it works no matter which child
    // currently owns focus; the handler then dispatches by focus.
    control_accel(b'C', ID_EDIT_COPY),
    ACCEL {
        fVirt: ACCEL_VIRT_FLAGS(FVIRTKEY.0),
        key: VK_F3.0,
        cmd: ID_EDIT_FIND_NEXT as u16,
    },
    ACCEL {
        fVirt: ACCEL_VIRT_FLAGS(FVIRTKEY.0 | FSHIFT.0),
        key: VK_F3.0,
        cmd: ID_EDIT_FIND_PREV as u16,
    },
];

const fn control_accel(key: u8, command: u32) -> ACCEL {
    ACCEL {
        fVirt: ACCEL_VIRT_FLAGS(FVIRTKEY.0 | FCONTROL.0),
        key: key as u16,
        cmd: command as u16,
    }
}

/// Text view backing store.
enum TextHandle {
    Scintilla(Scintilla),
    Large(ViewWindow),
}

/// Result of an explicit save attempt, used to decide whether a document
/// transition may continue.
#[derive(Clone, Copy, PartialEq, Eq)]
enum SaveOutcome {
    Saved,
    Cancelled,
    Failed,
}

/// Disk snapshot used to tell a new external revision apart from repeated
/// notifications for the revision already reported to the user.
#[derive(Clone, Copy, PartialEq, Eq)]
enum DiskState {
    /// The file exists and its size and modification time were read.
    Readable { size: u64, mtime: Option<SystemTime> },
    /// The file is missing or unreadable; any notification is significant.
    Unreadable,
}

/// How the editor buffer and the file on disk differ from each other.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ChangeState {
    /// Both sides match the revision that was loaded.
    Clean,
    /// Only the editor buffer holds unsaved changes.
    Local,
    /// Only the disk file is newer than the loaded revision.
    External,
    /// Both sides hold changes relative to the loaded revision.
    Both,
}

impl ChangeState {
    /// Title suffix that names the state, so all three cases stay distinct.
    fn title_marker(self) -> &'static str {
        match self {
            Self::Clean => "",
            Self::Local => TITLE_LOCAL_CHANGES,
            Self::External => TITLE_EXTERNAL_CHANGE,
            Self::Both => TITLE_BOTH_CHANGES,
        }
    }
}

struct FindBar {
    /// Editable combo box holding the pattern; its drop list shows the
    /// recent-search history.
    edit: HWND,
    /// Edit child of `edit`, which receives keystrokes and focus.
    input: HWND,
    /// Editable combo box holding the replacement; its drop list shows the
    /// recent-replacement history.
    replace: HWND,
    /// Edit child of `replace`, which receives keystrokes and focus.
    replace_input: HWND,
    next: HWND,
    /// Moves to the match before the caret.
    prev: HWND,
    all: HWND,
    replace_one: HWND,
    replace_all: HWND,
    case: HWND,
    wrap: HWND,
    /// Restricts matches to whole words.
    whole_word: HWND,
    /// Switches Find All to the expression syntax.
    expression: HWND,
    close: HWND,
    cancel: HWND,
    visible: bool,
}

/// Which table the shared owner-data list currently shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ResultsMode {
    Hits,
    Problems,
}

/// Axis along which a draggable divider separates two panes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SplitAxis {
    /// Panes sit side by side; the divider moves horizontally.
    Columns,
    /// Panes sit one above the other; the divider moves vertically.
    Rows,
}

struct App {
    hwnd: HWND,
    session: Session,
    font: Option<MonoFont>,
    text: Option<TextHandle>,
    text_data: Option<SharedViewData>,
    hex: Option<ViewWindow>,
    results_list: Option<HWND>,
    /// Set while the results list is reparented into a floating frame.
    float_frame: Option<HWND>,
    /// Read-only usage window opened from the Help menu, if any.
    usage_window: Option<HWND>,
    results_mode: ResultsMode,
    /// Diagnostics from the last failed JSON format or validation.
    problems: Vec<Diagnostic>,
    status: Option<HWND>,
    status_font: Option<HFONT>,
    icons: Option<WindowIcons>,
    find: Option<FindBar>,
    job: Option<SearchJob>,
    watcher: Option<ChangeWatcher>,
    /// `true` while the file on disk holds a revision newer than the loaded
    /// document that has not been reconciled yet.
    external_change: bool,
    /// Disk revision already reported for the pending external change, so a
    /// burst of notifications does not reopen the prompt.
    reported_disk_state: Option<DiskState>,
    /// Change state last reflected in the title bar.
    change_state: ChangeState,
    /// Recently opened files shown in the File menu.
    recent: RecentFiles,
    /// Persisted preferences restored at startup and rewritten on change.
    settings: Settings,
    /// Effective editor point size shared by the text, hex and large views.
    font_points: i32,
    /// `true` while the Scintilla editor soft-wraps long lines.
    word_wrap: bool,
    /// Recently used search patterns and replacement text shown in the
    /// find-bar dropdowns; both live in one persisted document.
    history: SearchHistory,
    /// Selection range last copied into the find field.  A repeated Ctrl+F
    /// with the same selection must not overwrite a freshly typed pattern.
    last_find_seed: Option<(usize, usize)>,
    /// Guards against text/hex link feedback loops.
    syncing: bool,
    /// Last text selection applied to the hex view, so Scintilla's deferred
    /// `SCN_UPDATEUI` notifications for pure scrolling do not clobber it.
    last_text_selection: Option<(usize, usize)>,
    /// Keeps a large document scrolled to its last line.
    follow_tail: bool,
    /// Ratio of the text pane in the text + hex split; dragged by the divider.
    split_ratio: f32,
    /// Ratio of the text pane above the docked results panel.
    results_split_ratio: f32,
    /// Width last applied to the preview column, so layout passes triggered by
    /// unrelated geometry do not rewrite it and repaint the header.
    results_preview_width: i32,
    /// Average advance width of the list-view font, measured once and cached.
    preview_char_width: i32,
    /// Bold font used to draw collapsible group headers.
    results_header_font: Option<HFONT>,
    /// Axis of the divider being dragged, if any.
    split_axis: Option<SplitAxis>,
    status_message: String,
    editing: bool,
    fields_snapshot: [String; STATUS_FIELD_COUNT],
    disp_text: Vec<u16>,
    hit_cursor: usize,
    /// Hit the user is currently viewing, as `(group, hit)`.
    active_hit: Option<(usize, usize)>,
    /// Row that currently carries the selection state in the results list.
    applied_row: Option<usize>,
    /// File handed over by a second launch while this window was blank.
    pending_open: Option<PathBuf>,
}

impl Default for App {
    fn default() -> Self {
        Self {
            hwnd: HWND::default(),
            session: Session::default(),
            font: None,
            text: None,
            text_data: None,
            hex: None,
            results_list: None,
            float_frame: None,
            usage_window: None,
            results_mode: ResultsMode::Hits,
            problems: Vec::new(),
            status: None,
            status_font: None,
            icons: None,
            find: None,
            job: None,
            watcher: None,
            external_change: false,
            reported_disk_state: None,
            change_state: ChangeState::Clean,
            recent: RecentFiles::default(),
            settings: Settings::default(),
            font_points: DEFAULT_FONT_POINTS,
            word_wrap: false,
            history: SearchHistory::default(),
            last_find_seed: None,
            syncing: false,
            last_text_selection: None,
            follow_tail: false,
            split_ratio: TEXT_SPLIT_RATIO,
            results_split_ratio: TEXT_SPLIT_RATIO,
            results_preview_width: 0,
            preview_char_width: 0,
            results_header_font: None,
            split_axis: None,
            status_message: String::new(),
            editing: false,
            fields_snapshot: std::array::from_fn(|_| String::new()),
            disp_text: Vec::new(),
            hit_cursor: NO_HIT,
            active_hit: None,
            applied_row: None,
            pending_open: None,
        }
    }
}

thread_local! {
    static IN_APP: Cell<bool> = const { Cell::new(false) };
    static REPAINT_POSTED: Cell<bool> = const { Cell::new(false) };
}

/// `HCBT_ACTIVATE` notification code delivered to a `WH_CBT` hook.
const HCBT_ACTIVATE: i32 = 5;
/// Window class of the dialog created by [`MessageBoxW`].
const MESSAGE_BOX_CLASS: &str = "#32770";

/// Keeps a message box visible when Windows refuses to activate it.
///
/// A prompt belonging to a process that does not own the foreground input (a
/// window closed from the taskbar, or one just restored from minimized) is
/// created without `WS_VISIBLE`, so the question never appears while the owner
/// stays disabled.  Re-showing the dialog and raising it above other windows
/// makes the prompt reachable even though it cannot take the foreground.
unsafe extern "system" fn prompt_visibility_hook(
    code: i32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if code == HCBT_ACTIVATE {
        let dialog = HWND(wparam.0 as _);
        let mut class = [0u16; 16];
        let len = unsafe { GetClassNameW(dialog, &mut class) } as usize;
        let is_message_box =
            len > 0 && MESSAGE_BOX_CLASS.encode_utf16().eq(class[..len].iter().copied());
        if is_message_box {
            let _ = unsafe { ShowWindow(dialog, SW_SHOWNORMAL) };
            let _ = unsafe {
                SetWindowPos(
                    dialog,
                    Some(HWND_TOPMOST),
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW,
                )
            };
            unsafe { centre_dialog_on_owner(dialog) };
        }
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

/// Centres a dialog on its owner window, clamped to the owner's work area.
///
/// # Safety
/// `dialog` must be a valid top-level window handle.
unsafe fn centre_dialog_on_owner(dialog: HWND) {
    let Ok(owner) = (unsafe { GetWindow(dialog, GW_OWNER) }) else {
        return;
    };
    if owner.0.is_null() {
        return;
    }
    let mut owner_rect = RECT::default();
    let mut dialog_rect = RECT::default();
    // SAFETY: both handles are valid and the rectangles are valid out params.
    if unsafe { GetWindowRect(owner, &mut owner_rect) }.is_err()
        || unsafe { GetWindowRect(dialog, &mut dialog_rect) }.is_err()
    {
        return;
    }
    let width = dialog_rect.right - dialog_rect.left;
    let height = dialog_rect.bottom - dialog_rect.top;
    let mut x = owner_rect.left + ((owner_rect.right - owner_rect.left) - width) / 2;
    let mut y = owner_rect.top + ((owner_rect.bottom - owner_rect.top) - height) / 2;
    let monitor = unsafe { MonitorFromRect(&owner_rect, MONITOR_DEFAULTTONULL) };
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // A window saved on a monitor that went away still needs a reachable prompt.
    if !monitor.0.is_null() && unsafe { GetMonitorInfoW(monitor, &mut info) }.as_bool() {
        let work = info.rcWork;
        x = x.clamp(work.left, (work.right - width).max(work.left));
        y = y.clamp(work.top, (work.bottom - height).max(work.top));
    }
    let _ = unsafe {
        SetWindowPos(dialog, None, x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE)
    };
}

/// Runs one message with exclusive access to [`App`].
///
/// Message boxes and modal dialogs pump messages; the guard drops re-entrant
/// `WM_TIMER` / `WM_COMMAND` messages so a single `&mut App` is alive at a
/// time and no aliasing can occur.
fn with_app(hwnd: HWND, visit: impl FnOnce(&mut App)) {
    if IN_APP.with(Cell::get) {
        return;
    }
    // SAFETY: the pointer is owned by the window and cleared on destruction.
    let pointer = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *mut App;
    if pointer.is_null() {
        return;
    }
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            IN_APP.with(|flag| flag.set(false));
        }
    }
    IN_APP.with(|flag| flag.set(true));
    let _reset = Reset;
    // SAFETY: the window owns the allocation and the re-entrancy guard
    // guarantees this is the only live reference.
    visit(unsafe { &mut *pointer });
}

impl App {
    fn initialise(&mut self) {
        let dpi = unsafe { GetDpiForWindow(self.hwnd) };
        match MonoFont::new(dpi, self.font_points) {
            Ok(mut font) => {
                let hdc = unsafe { GetDC(Some(self.hwnd)) };
                if hdc.is_invalid() {
                    self.status_message = "GetDC failed while measuring the font".to_owned();
                } else {
                    let measured = font.measure(hdc);
                    unsafe {
                        let _ = ReleaseDC(Some(self.hwnd), hdc);
                    }
                    if let Err(err) = measured {
                        self.status_message = format!("Font measurement failed: {err}");
                    }
                }
                self.font = Some(font);
            }
            Err(err) => {
                self.status_message = format!("Font creation failed: {err}");
            }
        }
        self.ensure_find_bar();
        self.ensure_status_bar();
        // The class already carries the icons; WM_SETICON also refreshes the
        // taskbar entry after the window becomes visible.
        if let Some(icons) = self.icons.as_ref() {
            icons.apply(self.hwnd);
        }
        unsafe {
            let _ = SetTimer(
                Some(self.hwnd),
                TIMER_REFRESH,
                TIMER_INTERVAL_MS,
                None,
            );
        }
        // Every launch starts with an untitled editable buffer so typing works
        // without first creating a document.
        self.new_document();
    }

    fn ensure_find_bar(&mut self) {
        if self.find.is_some() {
            return;
        }
        let edit = match create_child(self.hwnd, w!("COMBOBOX"), FIND_PATTERN_STYLE, ID_FIND_EDIT) {
            Ok(hwnd) => hwnd,
            Err(err) => {
                self.status_message = err;
                return;
            }
        };
        let Some(input) = combo_edit_handle(edit) else {
            self.status_message = "Creating the pattern field failed".to_owned();
            return;
        };
        let replace = match create_child(self.hwnd, w!("COMBOBOX"), FIND_PATTERN_STYLE, ID_FIND_REPLACE_EDIT) {
            Ok(hwnd) => hwnd,
            Err(err) => {
                self.status_message = err;
                return;
            }
        };
        let Some(replace_input) = combo_edit_handle(replace) else {
            self.status_message = "Creating the replacement field failed".to_owned();
            return;
        };
        let prev = create_child(self.hwnd, w!("BUTTON"), PUSH_BUTTON_STYLE, ID_FIND_PREV_BUTTON);
        let next = create_child(self.hwnd, w!("BUTTON"), PUSH_BUTTON_STYLE, ID_FIND_NEXT_BUTTON);
        let all = create_child(self.hwnd, w!("BUTTON"), PUSH_BUTTON_STYLE, ID_FIND_ALL_BUTTON);
        let replace_one =
            create_child(self.hwnd, w!("BUTTON"), PUSH_BUTTON_STYLE, ID_FIND_REPLACE_ONE);
        let replace_all =
            create_child(self.hwnd, w!("BUTTON"), PUSH_BUTTON_STYLE, ID_FIND_REPLACE_BUTTON);
        let case = create_child(self.hwnd, w!("BUTTON"), CHECKBOX_STYLE, ID_FIND_CASE);
        let wrap = create_child(self.hwnd, w!("BUTTON"), CHECKBOX_STYLE, ID_FIND_WRAP);
        let whole_word =
            create_child(self.hwnd, w!("BUTTON"), CHECKBOX_STYLE, ID_FIND_WHOLE_WORD);
        let expression =
            create_child(self.hwnd, w!("BUTTON"), CHECKBOX_STYLE, ID_FIND_EXPRESSION);
        let close = create_child(self.hwnd, w!("BUTTON"), PUSH_BUTTON_STYLE, ID_FIND_CLOSE);
        let cancel = create_child(self.hwnd, w!("BUTTON"), PUSH_BUTTON_STYLE, ID_FIND_CANCEL);
        let (
            Ok(prev),
            Ok(next),
            Ok(all),
            Ok(replace_one),
            Ok(replace_all),
            Ok(case),
            Ok(wrap),
            Ok(whole_word),
            Ok(expression),
            Ok(close),
            Ok(cancel),
        ) = (
            prev,
            next,
            all,
            replace_one,
            replace_all,
            case,
            wrap,
            whole_word,
            expression,
            close,
            cancel,
        )
        else {
            self.status_message = "Creating find-bar controls failed".to_owned();
            return;
        };
        set_text(edit, "");
        set_text(replace, "");
        set_text(prev, "Prev");
        set_text(next, "Next");
        set_text(all, "Find All");
        set_text(replace_one, "Replace");
        set_text(replace_all, "Replace All");
        set_text(case, "Case");
        set_text(wrap, "Wrap");
        set_text(whole_word, "Word");
        set_text(expression, "Expr");
        set_text(close, "X");
        set_text(cancel, "Stop");
        unsafe {
            // Wrapping is the historical behaviour, so keep it enabled until
            // the user unchecks the box.
            let _ = SendMessageW(
                wrap,
                BM_SETCHECK,
                Some(WPARAM(BST_CHECKED.0 as usize)),
                None,
            );
            // Return searches from the pattern field and replaces from the
            // replacement field; Escape closes the bar from either field.
            let _ = SetWindowSubclass(
                input,
                Some(find_edit_proc),
                SUBCLASS_FIND_EDIT,
                ID_FIND_NEXT_BUTTON as usize,
            );
            let _ = SetWindowSubclass(
                replace_input,
                Some(find_edit_proc),
                SUBCLASS_REPLACE_EDIT,
                ID_FIND_REPLACE_ONE as usize,
            );
        }
        let bar = FindBar {
            edit,
            input,
            replace,
            replace_input,
            next,
            prev,
            all,
            replace_one,
            replace_all,
            case,
            wrap,
            whole_word,
            expression,
            close,
            cancel,
            visible: false,
        };
        show_bar(&bar, false);
        self.find = Some(bar);
        self.refresh_find_history();
        self.refresh_replace_history();
    }

    fn ensure_results_list(&mut self) -> Option<HWND> {
        if let Some(list) = self.results_list {
            return Some(list);
        }
        let instance = match unsafe { GetModuleHandleW(None) } {
            Ok(module) => module,
            Err(err) => {
                self.status_message = format!("GetModuleHandleW failed: {err}");
                return None;
            }
        };
        // SAFETY: the common controls were initialised and the parent window
        // is live; the result is stored for the lifetime of the window.
        let list = unsafe {
            CreateWindowExW(
                Default::default(),
                WC_LISTVIEWW,
                w!(""),
                LIST_VIEW_STYLE,
                0,
                0,
                1,
                1,
                Some(self.hwnd),
                None,
                Some(HINSTANCE(instance.0)),
                None,
            )
        };
        let list = match list {
            Ok(hwnd) => hwnd,
            Err(err) => {
                self.status_message = format!("Creating the results list failed: {err}");
                return None;
            }
        };
        for (index, (title, width)) in RESULT_COLUMNS.iter().enumerate() {
            let mut wide = to_wide(title);
            let mut column = LVCOLUMNW {
                mask: LVCF_TEXT | LVCF_WIDTH,
                cx: *width,
                pszText: PWSTR(wide.as_mut_ptr()),
                ..Default::default()
            };
            unsafe {
                SendMessageW(
                    list,
                    LVM_INSERTCOLUMNW,
                    Some(WPARAM(index)),
                    Some(LPARAM(&mut column as *mut LVCOLUMNW as isize)),
                );
            }
        }
        // Full-row selection and double buffering are extended styles, so they
        // are applied after creation rather than through the window style.
        unsafe {
            SendMessageW(
                list,
                LVM_SETEXTENDEDLISTVIEWSTYLE,
                Some(WPARAM(LIST_VIEW_EX_STYLE as usize)),
                Some(LPARAM(LIST_VIEW_EX_STYLE as isize)),
            );
        }
        show_window(list, false);
        self.results_list = Some(list);
        self.applied_row = None;
        self.results_mode = ResultsMode::Hits;
        self.fit_results_last_column(ResultsMode::Hits);
        Some(list)
    }

    /// Stretches the preview column so the table fills the list client width.
    ///
    /// Line and Column keep their fixed widths so digits stay aligned, while
    /// the Text/Message column absorbs whatever space the panel has, including
    /// after the user drags the divider or resizes the floating frame.
    fn fit_results_last_column(&mut self, mode: ResultsMode) {
        let Some(list) = self.results_list else {
            return;
        };
        let columns = match mode {
            ResultsMode::Hits => &RESULT_COLUMNS,
            ResultsMode::Problems => &PROBLEM_COLUMNS,
        };
        let last = columns.len().saturating_sub(1);
        if last == 0 {
            return;
        }
        let mut client = RECT::default();
        if unsafe { GetClientRect(list, &mut client) }.is_err() {
            return;
        }
        let fixed: i32 = columns[..last].iter().map(|(_, width)| *width).sum();
        // The vertical scrollbar and a small gutter would otherwise cover the
        // tail of long previews.
        let reserved = unsafe { GetSystemMetrics(SM_CXVSCROLL) } + RESULTS_PREVIEW_GUTTER;
        let width = client
            .right
            .saturating_sub(fixed)
            .saturating_sub(reserved)
            .max(RESULTS_PREVIEW_MIN_WIDTH);
        if width == self.results_preview_width {
            return;
        }
        self.results_preview_width = width;
        let mut column = LVCOLUMNW {
            mask: LVCF_WIDTH,
            cx: width,
            ..Default::default()
        };
        unsafe {
            SendMessageW(
                list,
                LVM_SETCOLUMNW,
                Some(WPARAM(last)),
                Some(LPARAM(&mut column as *mut LVCOLUMNW as isize)),
            );
        }
    }

    /// Rewrites the list headers for the active table.
    fn configure_results_columns(&mut self, list: HWND, mode: ResultsMode) {
        let columns = match mode {
            ResultsMode::Hits => &RESULT_COLUMNS,
            ResultsMode::Problems => &PROBLEM_COLUMNS,
        };
        for (index, (title, width)) in columns.iter().enumerate() {
            let mut wide = to_wide(title);
            let mut column = LVCOLUMNW {
                mask: LVCF_TEXT | LVCF_WIDTH,
                cx: *width,
                pszText: PWSTR(wide.as_mut_ptr()),
                ..Default::default()
            };
            unsafe {
                SendMessageW(
                    list,
                    LVM_SETCOLUMNW,
                    Some(WPARAM(index)),
                    Some(LPARAM(&mut column as *mut LVCOLUMNW as isize)),
                );
            }
        }
        // The loop just restored the declaration width, so the cached width is
        // stale and the fit below must run again.
        self.results_preview_width = 0;
        self.fit_results_last_column(mode);
    }

    /// Switches the shared list between search hits and JSON problems.
    fn set_results_mode(&mut self, mode: ResultsMode) {
        if self.results_mode == mode {
            return;
        }
        self.results_mode = mode;
        if let Some(list) = self.results_list {
            self.configure_results_columns(list, mode);
        }
        self.refresh_results_count();
    }

    /// Drops diagnostics and returns the list to the search-hit layout.
    fn reset_results_table(&mut self) {
        self.problems.clear();
        self.results_mode = ResultsMode::Hits;
        if let Some(list) = self.results_list {
            self.configure_results_columns(list, ResultsMode::Hits);
        }
    }

    /// Clears the JSON problem rows after a successful format or validation.
    ///
    /// The panel itself stays visible; only stale diagnostics are removed so
    /// the UI does not keep reporting errors that no longer exist.
    fn clear_problems(&mut self) {
        self.problems.clear();
        if self.results_mode == ResultsMode::Problems {
            self.results_mode = ResultsMode::Hits;
            if let Some(list) = self.results_list {
                self.configure_results_columns(list, ResultsMode::Hits);
            }
        }
        self.refresh_results_count();
    }

    /// Line preview shown in the Text column for one hit row.
    ///
    /// The preview is measured against the column width and rebuilt narrower
    /// until it fits, because the list view clips an overlong cell instead of
    /// shortening it.  Keeping the whole preview visible also keeps the match
    /// and the context before it readable without horizontal scrolling.
    fn hit_preview_text(&mut self, index: usize) -> String {
        let Some(ResultRow::Hit { group, hit }) = self.session.results.row(index) else {
            return String::new();
        };
        let Some(hit) = self.session.results.hit(group, hit).copied() else {
            return String::new();
        };
        let available = (self.results_preview_width - RESULT_CELL_PADDING).max(0);
        let mut budget = self.preview_char_budget();
        let mut preview = String::new();
        for _ in 0..RESULT_PREVIEW_FIT_PASSES {
            preview = self
                .session
                .read(|document| line_preview(document, &hit, budget))
                .unwrap_or_default();
            if available <= 0 {
                break;
            }
            let width = self.measure_text_width(&preview);
            if width <= available || budget <= RESULT_PREVIEW_MIN_CHARS {
                break;
            }
            let scaled = (budget as f64 * available as f64 / width as f64) as usize;
            let next = scaled.clamp(RESULT_PREVIEW_MIN_CHARS, budget.saturating_sub(1));
            if next >= budget {
                break;
            }
            budget = next;
        }
        preview
    }

    /// Number of characters whose glyphs fit in the preview column.
    ///
    /// The list view clips a cell without an ellipsis, so the budget has to be
    /// derived from the measured column width to keep the whole preview visible
    /// without a horizontal scrollbar.
    fn preview_char_budget(&mut self) -> usize {
        let char_width = self.average_char_width();
        let usable = self
            .results_preview_width
            .saturating_sub(RESULT_CELL_PADDING)
            .max(0);
        if char_width <= 0 {
            return RESULT_PREVIEW_FALLBACK_CHARS;
        }
        (usable as usize / char_width as usize)
            .clamp(RESULT_PREVIEW_MIN_CHARS, RESULT_PREVIEW_MAX_CHARS)
    }

    /// Average advance width of the list-view font, measured on first use.
    fn average_char_width(&mut self) -> i32 {
        if self.preview_char_width > 0 {
            return self.preview_char_width;
        }
        let Some(list) = self.results_list else {
            return 0;
        };
        let measured = measure_list_char_width(list);
        if measured > 0 {
            self.preview_char_width = measured;
        }
        measured
    }

    /// Client rectangle of the results list, or an empty rectangle when the
    /// list has not been created yet.
    fn results_client_rect(&self) -> RECT {
        let mut rect = RECT::default();
        if let Some(list) = self.results_list {
            // SAFETY: the handle comes from this app's own child window.
            unsafe {
                let _ = GetClientRect(list, &mut rect);
            }
        }
        rect
    }

    /// Full bounds of one results row, in list client coordinates.
    fn results_row_rect(&self, row: usize) -> Option<RECT> {
        let list = self.results_list?;
        // `left` carries the LVIR_BOUNDS selector, whose value is zero.
        let mut rect = RECT::default();
        // SAFETY: LVM_GETITEMRECT only reads geometry and never re-enters paint.
        let handled = unsafe {
            SendMessageW(
                list,
                LVM_GETITEMRECT,
                Some(WPARAM(row)),
                Some(LPARAM(&mut rect as *mut RECT as isize)),
            )
        };
        (handled.0 != 0).then_some(rect)
    }

    /// Pixel width of `text` in the list-view font, or `0` when unknown.
    fn measure_text_width(&self, text: &str) -> i32 {
        match self.results_list {
            Some(list) => measure_list_text_width(list, text),
            None => 0,
        }
    }

    /// Creates (once) the bold font used for group header rows.
    fn results_header_font(&mut self) -> Option<HFONT> {
        if let Some(font) = self.results_header_font {
            return Some(font);
        }
        let dpi = unsafe { GetDpiForWindow(self.hwnd) };
        let height = -(RESULT_HEADER_FONT_POINTS * dpi as i32 / POINTS_PER_INCH);
        let face = to_wide(RESULT_HEADER_FONT_FACE);
        // SAFETY: CreateFontW only reads the face string, which outlives the call.
        let font = unsafe {
            CreateFontW(
                height,
                0,
                0,
                0,
                FW_BOLD.0 as i32,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                OUT_DEFAULT_PRECIS,
                CLIP_DEFAULT_PRECIS,
                CLEARTYPE_QUALITY,
                (VARIABLE_PITCH.0 as u32) | (FF_SWISS.0 as u32),
                PCWSTR(face.as_ptr()),
            )
        };
        self.results_header_font = Some(font);
        Some(font)
    }

    /// Refreshes the row count and repaints after a structural change.
    fn after_results_change(&mut self) {
        self.refresh_results_count();
        self.repaint_results();
        self.update_status();
    }

    /// Repaints the results list after a dropped display request.
    fn repaint_results(&mut self) {
        let Some(list) = self.results_list else {
            return;
        };
        let _ = unsafe { InvalidateRect(Some(list), None, true) };
    }

    /// Number of rows in the active table.
    fn visible_row_count(&self) -> usize {
        match self.results_mode {
            ResultsMode::Hits => self.session.results.row_count(),
            ResultsMode::Problems => self.problems.len(),
        }
    }

    fn ensure_status_bar(&mut self) -> Option<HWND> {
        if let Some(status) = self.status {
            return Some(status);
        }
        let instance = match unsafe { GetModuleHandleW(None) } {
            Ok(module) => module,
            Err(err) => {
                self.status_message = format!("GetModuleHandleW failed: {err}");
                return None;
            }
        };
        // SAFETY: the common controls were initialised and the parent window
        // is live; the status bar owns itself until the parent is destroyed.
        let style = WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0);
        let created = unsafe {
            CreateWindowExW(
                Default::default(),
                STATUSCLASSNAMEW,
                w!(""),
                style,
                0,
                0,
                1,
                1,
                Some(self.hwnd),
                None,
                Some(HINSTANCE(instance.0)),
                None,
            )
        };
        match created {
            Ok(hwnd) => {
                // The default shell font lacks U+25BE, so the actionable-field
                // marker would render as a box; use the Windows UI font.
                let dpi = unsafe { GetDpiForWindow(self.hwnd) };
                let height = -(STATUS_FONT_POINTS * dpi as i32 / POINTS_PER_INCH);
                let face = to_wide(STATUS_FONT_FACE);
                let font = unsafe {
                    CreateFontW(
                        height,
                        0,
                        0,
                        0,
                        FW_NORMAL.0 as i32,
                        0,
                        0,
                        0,
                        DEFAULT_CHARSET,
                        OUT_DEFAULT_PRECIS,
                        CLIP_DEFAULT_PRECIS,
                        CLEARTYPE_QUALITY,
                        (VARIABLE_PITCH.0 as u32) | (FF_SWISS.0 as u32),
                        PCWSTR(face.as_ptr()),
                    )
                };
                self.status_font = Some(font);
                unsafe {
                    let _ = SendMessageW(
                        hwnd,
                        WM_SETFONT,
                        Some(WPARAM(font.0 as usize)),
                        Some(LPARAM(1)),
                    );
                }
                self.status = Some(hwnd);
                Some(hwnd)
            }
            Err(err) => {
                self.status_message = format!("Creating the status bar failed: {err}");
                None
            }
        }
    }

    /// Height of the status bar in physical pixels.
    fn status_height(&self) -> i32 {
        let Some(status) = self.status else {
            return STATUS_HEIGHT;
        };
        let mut rect = RECT::default();
        if unsafe { GetWindowRect(status, &mut rect) }.is_ok() {
            (rect.bottom - rect.top).max(0)
        } else {
            STATUS_HEIGHT
        }
    }

    /// Space the find bar reserves at the bottom of the view area.
    fn find_bar_height(&self) -> i32 {
        match &self.find {
            Some(bar) if bar.visible => FIND_BAR_HEIGHT,
            _ => 0,
        }
    }

    /// Recomputes the status bar partitions for the given client width.
    ///
    /// The last partition uses `-1`, which the control extends to its right
    /// edge; fixed widths are clamped so the parts stay ordered.
    fn apply_status_parts(&self, width: i32) {
        let Some(status) = self.status else {
            return;
        };
        let mut edges = [0i32; STATUS_FIELD_COUNT];
        let mut left = 0;
        let limit = width.max(1);
        for (index, configured) in STATUS_WIDTHS
            .iter()
            .take(STATUS_FIELD_COUNT.saturating_sub(1))
            .copied()
            .enumerate()
        {
            left = (left + configured.max(0)).min(limit);
            edges[index] = left;
        }
        edges[STATUS_FIELD_COUNT - 1] = -1;
        unsafe {
            let _ = SendMessageW(
                status,
                SB_SETPARTS,
                Some(WPARAM(STATUS_FIELD_COUNT)),
                Some(LPARAM(edges.as_ptr() as isize)),
            );
        }
    }

    fn set_status_part(&self, index: usize, text: &str) {
        let Some(status) = self.status else {
            return;
        };
        let mut wide = to_wide(text);
        unsafe {
            let _ = SendMessageW(
                status,
                SB_SETTEXTW,
                Some(WPARAM(index)),
                Some(LPARAM(wide.as_mut_ptr() as isize)),
            );
        }
    }

    fn layout(&mut self) {
        let mut client = RECT::default();
        if unsafe { GetClientRect(self.hwnd, &mut client) }.is_err() {
            return;
        }
        let width = client.right.max(0);
        let height = client.bottom.max(0);
        if self.ensure_status_bar().is_some() {
            if let Some(status) = self.status {
                // The status bar sizes itself to the bottom of its parent.
                unsafe {
                    let _ = SendMessageW(status, WM_SIZE, Some(WPARAM(0)), Some(LPARAM(0)));
                }
            }
            self.apply_status_parts(width);
        }
        let body_height = (height - self.status_height() - self.find_bar_height()).max(0);
        if !self.session.has_document() {
            self.hide_text();
            self.hide_hex();
            self.hide_results();
            self.layout_find_bar(body_height, width);
            self.paint_frame();
            return;
        }
        let split = self.split_x(width);
        match self.session.layout {
            ViewLayout::Text => {
                self.position_text(0, 0, width, body_height);
                self.hide_hex();
                self.hide_results();
            }
            ViewLayout::Hex => {
                if self.ensure_hex().is_some() {
                    self.position_hex(0, 0, width, body_height);
                }
                self.hide_text();
                self.hide_results();
            }
            ViewLayout::TextAndHex => {
                let left = (split - SPLIT_GAP / 2).max(0);
                let right = (width - split - SPLIT_GAP / 2).max(0);
                self.position_text(0, 0, left, body_height);
                if self.ensure_hex().is_some() {
                    self.position_hex(split + SPLIT_GAP / 2, 0, right, body_height);
                }
                self.hide_results();
            }
            ViewLayout::TextAndResults => {
                if self.float_frame.is_some() {
                    self.position_text(0, 0, width, body_height);
                    self.hide_hex();
                } else {
                    let split = self.results_split_y(body_height);
                    let top = (split - SPLIT_GAP / 2).max(0);
                    let bottom = (body_height - split - SPLIT_GAP / 2).max(0);
                    self.position_text(0, 0, width, top);
                    self.hide_hex();
                    self.position_results(0, split + SPLIT_GAP / 2, width, bottom);
                }
            }
        }
        self.layout_find_bar(body_height, width);
        self.paint_frame();
    }

    /// Horizontal client position of the text/hex divider.
    fn split_x(&self, width: i32) -> i32 {
        ((width as f32) * self.split_ratio.clamp(MIN_SPLIT_RATIO, MAX_SPLIT_RATIO)) as i32
    }

    /// Vertical client position of the text/results divider.
    fn results_split_y(&self, body_height: i32) -> i32 {
        ((body_height as f32) * self.results_split_ratio.clamp(MIN_SPLIT_RATIO, MAX_SPLIT_RATIO))
            as i32
    }

    /// Axis of the draggable divider under `(x, y)`, if any.
    fn splitter_at(&self, x: i32, y: i32, width: i32, height: i32) -> Option<SplitAxis> {
        let body_height = (height - self.status_height() - self.find_bar_height()).max(0);
        let half = SPLIT_GAP / 2;
        let slop = SPLITTER_HIT_SLOP;
        match self.session.layout {
            ViewLayout::TextAndHex => {
                if y < 0 || y >= body_height {
                    return None;
                }
                let split = self.split_x(width);
                (split - half - slop..=split + half + slop)
                    .contains(&x)
                    .then_some(SplitAxis::Columns)
            }
            ViewLayout::TextAndResults if self.float_frame.is_none() => {
                let split = self.results_split_y(body_height);
                (split - half - slop..=split + half + slop)
                    .contains(&y)
                    .then_some(SplitAxis::Rows)
            }
            _ => None,
        }
    }

    fn client_size(&self) -> (i32, i32) {
        let mut rect = RECT::default();
        match unsafe { GetClientRect(self.hwnd, &mut rect) } {
            Ok(()) => (rect.right.max(0), rect.bottom.max(0)),
            Err(_) => (0, 0),
        }
    }

    /// Starts a divider drag when the left button goes down on it.
    fn begin_split_drag(&mut self, x: i32, y: i32) -> bool {
        let (width, height) = self.client_size();
        let Some(axis) = self.splitter_at(x, y, width, height) else {
            return false;
        };
        self.split_axis = Some(axis);
        unsafe {
            SetCapture(self.hwnd);
        }
        true
    }

    /// Moves the divider while the button is held down.
    fn drag_split(&mut self, x: i32, y: i32) -> bool {
        let Some(axis) = self.split_axis else {
            return false;
        };
        let (width, height) = self.client_size();
        match axis {
            SplitAxis::Columns => {
                let width = width.max(1);
                let ratio = (x as f32 / width as f32).clamp(MIN_SPLIT_RATIO, MAX_SPLIT_RATIO);
                if (ratio - self.split_ratio).abs() > f32::EPSILON {
                    self.split_ratio = ratio;
                    self.layout();
                }
            }
            SplitAxis::Rows => {
                let body_height =
                    (height - self.status_height() - self.find_bar_height()).max(1);
                let ratio =
                    (y as f32 / body_height as f32).clamp(MIN_SPLIT_RATIO, MAX_SPLIT_RATIO);
                if (ratio - self.results_split_ratio).abs() > f32::EPSILON {
                    self.results_split_ratio = ratio;
                    self.layout();
                }
            }
        }
        true
    }

    /// Ends a divider drag and releases the mouse capture.
    fn end_split_drag(&mut self) -> bool {
        if self.split_axis.is_none() {
            return false;
        }
        self.split_axis = None;
        unsafe {
            let _ = ReleaseCapture();
        }
        true
    }

    /// Shows the resize cursor while the pointer is over the divider.
    fn splitter_cursor(&self) -> bool {
        let axis = match self.split_axis {
            Some(axis) => axis,
            None => {
                let mut point = POINT::default();
                if unsafe { GetCursorPos(&mut point) }.is_err() {
                    return false;
                }
                let converted = unsafe { ScreenToClient(self.hwnd, &mut point) };
                if !converted.as_bool() {
                    return false;
                }
                let (width, height) = self.client_size();
                let Some(axis) = self.splitter_at(point.x, point.y, width, height) else {
                    return false;
                };
                axis
            }
        };
        let resource = match axis {
            SplitAxis::Columns => IDC_SIZEWE,
            SplitAxis::Rows => IDC_SIZENS,
        };
        match unsafe { LoadCursorW(None, resource) } {
            Ok(cursor) => {
                unsafe {
                    SetCursor(Some(cursor));
                }
                true
            }
            Err(_) => false,
        }
    }

    fn layout_find_bar(&mut self, body_height: i32, width: i32) {
        let Some(bar) = self.find.as_ref() else {
            return;
        };
        if !bar.visible {
            return;
        }
        let row_one = body_height + FIND_ROW_GAP;
        let row_two = row_one + FIND_ROW_HEIGHT + FIND_ROW_GAP;
        // Both input fields share one width so the two rows line up, and the
        // option frame occupies the same columns in both rows.  The reserved
        // action width is the wider row (Prev, Next, Find All, X).
        let edit_width = (width
            - FIND_BUTTON_WIDTH * 3
            - FIND_CLOSE_WIDTH
            - FIND_OPTIONS_WIDTH
            - FIND_ROW_GAP * 6)
            .max(0);
        // The combo height covers its closed field plus the drop list; the
        // list height is what caps the history panel.
        move_control(bar.edit, FIND_ROW_GAP, row_one, edit_width, FIND_DROPDOWN_HEIGHT);
        unsafe {
            let _ = SendMessageW(
                bar.edit,
                CB_SETDROPPEDWIDTH,
                Some(WPARAM(edit_width.max(0) as usize)),
                None,
            );
        }
        let x = FIND_ROW_GAP + edit_width + FIND_ROW_GAP;
        move_control(bar.prev, x, row_one, FIND_BUTTON_WIDTH, FIND_ROW_HEIGHT);
        let x = x + FIND_BUTTON_WIDTH + FIND_ROW_GAP;
        move_control(bar.next, x, row_one, FIND_BUTTON_WIDTH, FIND_ROW_HEIGHT);
        let x = x + FIND_BUTTON_WIDTH + FIND_ROW_GAP;
        move_control(bar.all, x, row_one, FIND_BUTTON_WIDTH, FIND_ROW_HEIGHT);
        let x = x + FIND_BUTTON_WIDTH + FIND_ROW_GAP;
        move_control(bar.close, x, row_one, FIND_CLOSE_WIDTH, FIND_ROW_HEIGHT);
        // Case and Word share the first option row, Expr and Wrap the second;
        // the frame drawn by `paint` marks them as one setting group.
        let options = find_options_rect(width, body_height);
        let column_one = options.left + FIND_OPTIONS_PADDING;
        let column_two = column_one + FIND_CASE_WIDTH + FIND_OPTIONS_GAP;
        move_control(bar.case, column_one, row_one, FIND_CASE_WIDTH, FIND_ROW_HEIGHT);
        move_control(bar.whole_word, column_two, row_one, FIND_WHOLE_WORD_WIDTH, FIND_ROW_HEIGHT);
        move_control(bar.expression, column_one, row_two, FIND_EXPRESSION_WIDTH, FIND_ROW_HEIGHT);
        move_control(bar.wrap, column_two, row_two, FIND_WRAP_WIDTH, FIND_ROW_HEIGHT);
        move_control(bar.replace, FIND_ROW_GAP, row_two, edit_width, FIND_DROPDOWN_HEIGHT);
        unsafe {
            let _ = SendMessageW(
                bar.replace,
                CB_SETDROPPEDWIDTH,
                Some(WPARAM(edit_width.max(0) as usize)),
                None,
            );
        }
        let x = FIND_ROW_GAP + edit_width + FIND_ROW_GAP;
        move_control(bar.replace_one, x, row_two, FIND_BUTTON_WIDTH, FIND_ROW_HEIGHT);
        let x = x + FIND_BUTTON_WIDTH + FIND_ROW_GAP;
        move_control(bar.replace_all, x, row_two, FIND_BUTTON_WIDTH, FIND_ROW_HEIGHT);
        let x = x + FIND_BUTTON_WIDTH + FIND_ROW_GAP;
        move_control(bar.cancel, x, row_two, FIND_CANCEL_WIDTH, FIND_ROW_HEIGHT);
    }

    fn position_text(&self, x: i32, y: i32, width: i32, height: i32) {
        match &self.text {
            Some(TextHandle::Scintilla(control)) => {
                control.set_bounds(x, y, width, height);
                show_window(control.hwnd(), true);
            }
            Some(TextHandle::Large(view)) => {
                view.set_rect(x, y, width, height);
                show_window(view.hwnd(), true);
            }
            None => {}
        }
    }

    fn position_hex(&mut self, x: i32, y: i32, width: i32, height: i32) {
        if let Some(view) = &self.hex {
            view.set_rect(x, y, width, height);
            show_window(view.hwnd(), true);
        }
    }

    fn position_results(&mut self, x: i32, y: i32, width: i32, height: i32) {
        if self.float_frame.is_some() {
            return;
        }
        if let Some(list) = self.ensure_results_list() {
            unsafe {
                let _ = MoveWindow(list, x, y, width.max(0), height.max(0), true);
            }
            show_window(list, true);
            // The panel width drives the preview column, so the columns must
            // follow every resize instead of keeping the creation-time widths.
            self.fit_results_last_column(self.results_mode);
        }
    }

    fn hide_text(&mut self) {
        match &self.text {
            Some(TextHandle::Scintilla(control)) => show_window(control.hwnd(), false),
            Some(TextHandle::Large(view)) => show_window(view.hwnd(), false),
            None => {}
        }
    }

    fn hide_hex(&mut self) {
        if let Some(view) = &self.hex {
            show_window(view.hwnd(), false);
        }
    }

    fn hide_results(&mut self) {
        if self.float_frame.is_some() {
            return;
        }
        if let Some(list) = self.results_list {
            show_window(list, false);
        }
    }

    /// Moves keyboard focus into the view the current layout shows.
    ///
    /// Without this the window keeps focus on itself after launch, document
    /// changes and dialogs, so typing would not reach the editor until the
    /// user clicked inside it.
    fn focus_active_view(&self) {
        if self.session.layout != ViewLayout::Hex {
            match &self.text {
                Some(TextHandle::Scintilla(control)) => {
                    control.focus();
                    return;
                }
                Some(TextHandle::Large(view)) => {
                    let _ = unsafe { SetFocus(Some(view.hwnd())) };
                    return;
                }
                None => {}
            }
        }
        if let Some(view) = &self.hex {
            let _ = unsafe { SetFocus(Some(view.hwnd())) };
        }
    }

    fn ensure_hex(&mut self) -> Option<HWND> {
        if let Some(view) = &self.hex {
            return Some(view.hwnd());
        }
        let data = Rc::new(RefCell::new(ViewData::default()));
        if let Some(shared) = &self.session.doc {
            data.borrow_mut().doc = Some(shared.clone());
        }
        let points = self.text_font_points();
        match ViewWindow::create(self.hwnd, ViewKind::Hex, data, points) {
            Ok(view) => {
                let hwnd = view.hwnd();
                self.hex = Some(view);
                Some(hwnd)
            }
            Err(err) => {
                self.status_message = format!("Creating the hex view failed: {err}");
                None
            }
        }
    }

    /// Font size in points the hex and large views must use so their glyphs
    /// match the text view, including any zoom the user applied.
    fn text_font_points(&self) -> i32 {
        self.font_points
    }

    /// Keeps the self-drawn views in step with the editor font size.
    fn apply_text_zoom(&mut self) {
        let zoom = match &self.text {
            Some(TextHandle::Scintilla(control)) => Some(control.zoom()),
            _ => None,
        };
        if let Some(zoom) = zoom {
            self.font_points = MONO_POINTS
                .saturating_add(zoom)
                .clamp(MIN_FONT_POINTS, MAX_FONT_POINTS);
        }
        let points = self.font_points;
        if let Some(hex) = &self.hex {
            hex.set_font_points(points);
        }
        if let Some(TextHandle::Large(view)) = &self.text {
            view.set_font_points(points);
        }
    }

    /// Applies a new point size to every view and persists the preference.
    fn set_font_points(&mut self, points: i32) {
        let points = points.clamp(MIN_FONT_POINTS, MAX_FONT_POINTS);
        self.font_points = points;
        if let Some(TextHandle::Scintilla(control)) = &self.text {
            let zoom = points.saturating_sub(MONO_POINTS);
            control.send(
                rnotepad_win::sci_consts::SCI_SETZOOM,
                zoom as isize as usize,
                0,
            );
        }
        if let Some(hex) = &self.hex {
            hex.set_font_points(points);
        }
        if let Some(TextHandle::Large(view)) = &self.text {
            view.set_font_points(points);
        }
        self.persist_settings();
        self.status_message = format!("Font size {points} pt");
        self.update_status();
    }

    /// Enables or disables soft wrapping in the Scintilla editor.
    fn toggle_word_wrap(&mut self) {
        if !matches!(self.text, Some(TextHandle::Scintilla(_))) {
            self.status_message =
                "Word wrap needs the editable text view".to_owned();
            self.update_status();
            return;
        }
        self.word_wrap = !self.word_wrap;
        if let Some(TextHandle::Scintilla(control)) = &self.text {
            control.set_word_wrap(self.word_wrap);
        }
        self.persist_settings();
        self.status_message = if self.word_wrap {
            "Word wrap enabled".to_owned()
        } else {
            "Word wrap disabled".to_owned()
        };
        self.update_status();
    }

    /// Writes the current preferences and window placement to disk.
    fn persist_settings(&self) {
        let mut placement = self.settings.placement;
        let mut info = WINDOWPLACEMENT {
            length: size_of::<WINDOWPLACEMENT>() as u32,
            ..Default::default()
        };
        // SAFETY: `info` is a valid out parameter for a live window.
        if unsafe { GetWindowPlacement(self.hwnd, &mut info) }.is_ok() {
            let rect = info.rcNormalPosition;
            placement = Some(WindowPlacement {
                x: rect.left,
                y: rect.top,
                width: rect.right.saturating_sub(rect.left),
                height: rect.bottom.saturating_sub(rect.top),
                maximized: info.showCmd == SW_SHOWMAXIMIZED.0 as u32,
            });
        }
        Settings {
            placement,
            font_points: self.font_points,
            word_wrap: self.word_wrap,
        }
        .save();
    }

    fn rebuild_text_view(&mut self, shared: &SharedDoc) {
        self.text = None;
        self.text_data = None;
        self.last_text_selection = None;
        // Reset until the new document proves it can accept edits.
        self.editing = false;
        let (kind, text_available, text, eol) = {
            let guard = shared
                .read()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            (
                guard.kind,
                guard.text_available,
                guard.decoded_text(),
                guard.eol.dominant,
            )
        };
        if !text_available {
            return;
        }
        if kind.is_editable() {
            match Scintilla::create(self.hwnd, RECT::default()) {
                Ok(control) => {
                    let margin = MARGIN_CELLS * CHAR_WIDTH_96DPI;
                    control.apply_style(FONT_FACE, MONO_POINTS, margin);
                    // Restore the persisted size and wrap state before the
                    // buffer is shown, so the first paint already uses them.
                    let zoom = self.font_points.saturating_sub(MONO_POINTS);
                    control.send(
                        rnotepad_win::sci_consts::SCI_SETZOOM,
                        zoom as isize as usize,
                        0,
                    );
                    control.set_word_wrap(self.word_wrap);
                    let document_text = text.unwrap_or_default();
                    control.set_text(&document_text);
                    // Opened files start editable; the toggle can revoke it.
                    self.editing = true;
                    control.set_read_only(false);
                    control.set_eol(eol);
                    // Scintilla draws its own context menu, which cannot carry
                    // application commands; the subclass routes right-clicks
                    // to the app-owned menu instead.
                    let _ = unsafe {
                        SetWindowSubclass(
                            control.hwnd(),
                            Some(editor_context_proc),
                            SUBCLASS_EDITOR,
                            0,
                        )
                    };
                    tracing::info!(
                        text_bytes = document_text.len(),
                        buffer_bytes = control.length(),
                        "Scintilla text view ready"
                    );
                    self.text = Some(TextHandle::Scintilla(control));
                    return;
                }
                Err(err) => {
                    tracing::warn!(error = %err, "Scintilla unavailable, using the large view");
                    self.status_message = format!("Scintilla unavailable, read-only fallback: {err}");
                }
            }
        }
        let data = Rc::new(RefCell::new(ViewData {
            doc: Some(shared.clone()),
            ..Default::default()
        }));
        match ViewWindow::create(self.hwnd, ViewKind::Text, data.clone(), self.font_points) {
            Ok(view) => {
                self.text = Some(TextHandle::Large(view));
                self.text_data = Some(data);
            }
            Err(err) => {
                self.status_message = format!("Creating the text view failed: {err}");
            }
        }
    }

    fn attach_document(&mut self, shared: &SharedDoc) {
        if let Some(data) = &self.text_data {
            let mut view = data.borrow_mut();
            view.doc = Some(shared.clone());
            view.first_line = 0;
            view.first_row = 0;
            view.h_offset = 0;
            view.highlights.clear();
            view.sel = None;
        }
        if let Some(view) = &self.hex {
            let data = view.data();
            let mut state = data.borrow_mut();
            state.doc = Some(shared.clone());
            state.first_line = 0;
            state.first_row = 0;
            state.h_offset = 0;
            state.highlights.clear();
            state.sel = None;
        }
    }

    fn refresh_title(&self) {
        let name = self.document_name();
        let marker = self.change_state().title_marker();
        let title = format!("{name}{marker} - RNotepad");
        unsafe {
            let _ = SetWindowTextW(self.hwnd, PCWSTR(to_wide(&title).as_ptr()));
        }
    }

    /// Compares the editor buffer with the disk file.
    fn change_state(&self) -> ChangeState {
        match (self.is_dirty(), self.external_change) {
            (false, false) => ChangeState::Clean,
            (true, false) => ChangeState::Local,
            (false, true) => ChangeState::External,
            (true, true) => ChangeState::Both,
        }
    }

    /// File name shown in the title bar and prompts.
    fn document_name(&self) -> String {
        self.session
            .read(|doc| {
                doc.path
                    .as_ref()
                    .and_then(|path| path.file_name())
                    .map(|name| name.to_string_lossy().into_owned())
            })
            .flatten()
            .unwrap_or_else(|| UNTITLED_NAME.to_owned())
    }

    fn new_document(&mut self) {
        if !self.confirm_transition() {
            return;
        }
        self.cancel_search();
        self.watcher = None;
        self.reset_external_change();
        self.hex = None;
        self.follow_tail = false;
        self.reset_results_table();
        let shared = self.session.new_blank();
        self.rebuild_text_view(&shared);
        self.attach_document(&shared);
        self.session.layout = ViewLayout::Text;
        self.status_message = "New document".to_owned();
        self.refresh_title();
        self.hit_cursor = NO_HIT;
        self.clear_result_selection();
        if let Some(list) = self.results_list {
            unsafe {
                SendMessageW(list, LVM_SETITEMCOUNT, Some(WPARAM(0)), Some(LPARAM(0)));
            }
        }
        self.layout();
        self.update_status();
        self.focus_active_view();
    }

    fn open_document(&mut self, path: PathBuf) {
        if !self.confirm_transition() {
            return;
        }
        self.cancel_search();
        match self.session.open(&path) {
            Ok(shared) => {
                self.hex = None;
                self.follow_tail = false;
                self.reset_external_change();
                self.reset_results_table();
                self.watcher = match ChangeWatcher::new(&path) {
                    Ok(watcher) => Some(watcher),
                    Err(err) => {
                        tracing::warn!(error = %err, "file change watcher unavailable");
                        None
                    }
                };
                self.rebuild_text_view(&shared);
                self.attach_document(&shared);
                let text_available = self
                    .session
                    .read(|doc| doc.text_available)
                    .unwrap_or(false);
                self.session.layout = if text_available {
                    ViewLayout::Text
                } else {
                    ViewLayout::Hex
                };
                self.hit_cursor = NO_HIT;
                self.clear_result_selection();
                let (kind, charset, confidence) = self
                    .session
                    .read(|doc| (doc.kind, doc.encoding.charset, doc.confidence))
                    .unwrap_or((rnotepad_core::document::DocumentKind::LargeReadOnly, Charset::Utf8, 0.0));
                tracing::info!(
                    path = %path.display(),
                    kind = ?kind,
                    charset = charset.display_name(),
                    confidence,
                    "document opened"
                );
                self.record_recent(&path);
                self.status_message = if kind.is_editable() {
                    format!("Opened {}", path.display())
                } else {
                    format!("Opened {} (read-only)", path.display())
                };
                self.refresh_title();
                self.layout();
                self.update_status();
                self.focus_active_view();
            }
            Err(err) => {
                tracing::error!(path = %path.display(), error = %err, "open failed");
                self.show_message(MB_ICONERROR, "Open failed", &format!("{err}"));
            }
        }
    }

    /// Handles a `WM_COPYDATA` open request sent by a second launch.
    ///
    /// Returns `true` when this window took the request, which tells the sender
    /// to exit instead of creating another window.  A request that names the
    /// open file activates and reloads this window; a blank request is accepted
    /// only by an untouched untitled buffer, which then loads the file.
    fn on_open_handoff(&mut self, lparam: LPARAM) -> bool {
        let Some((requested, accepts_blank)) = handoff_request(lparam) else {
            return false;
        };
        if accepts_blank {
            if !self.is_blank_for_handoff() {
                return false;
            }
            self.bring_to_front();
            self.pending_open = Some(requested);
            // Deferred for the same reason as the reload: the sender must not
            // wait for a large file to be read inside SendMessageTimeout.
            if let Err(err) = unsafe {
                PostMessageW(Some(self.hwnd), WM_APP_OPEN_PENDING, WPARAM(0), LPARAM(0))
            } {
                tracing::warn!(error = %err, "scheduling the handed-over file failed");
                self.pending_open = None;
            }
            return true;
        }
        let Some(current) = self.document_path() else {
            return false;
        };
        if !same_file(&current, &requested) {
            return false;
        }
        self.bring_to_front();
        if !self.is_dirty() {
            // Deferred so the sender's SendMessageTimeout never waits for a
            // large file to be read again.
            if let Err(err) = unsafe {
                PostMessageW(Some(self.hwnd), WM_APP_HANDOFF_RELOAD, WPARAM(0), LPARAM(0))
            } {
                tracing::warn!(error = %err, "scheduling the reload after a hand-off failed");
            }
        }
        true
    }

    /// `true` when this window is an untouched untitled buffer.
    ///
    /// Only such a window may take over a file opened from outside the app;
    /// any path, unsaved edit or typed content belongs to the user.
    fn is_blank_for_handoff(&self) -> bool {
        if self.document_path().is_some() || self.is_dirty() {
            return false;
        }
        match self.text.as_ref() {
            Some(TextHandle::Scintilla(control)) => {
                control.length() == 0 || control.get_text().trim().is_empty()
            }
            // A window without a Scintilla buffer holds nothing to preserve.
            _ => true,
        }
    }

    /// Loads the file a second launch handed to this blank window.
    fn open_pending_document(&mut self) {
        let Some(path) = self.pending_open.take() else {
            return;
        };
        self.open_document(path);
    }

    /// Loads the disk revision requested by a second launch.
    ///
    /// Runs asynchronously so the activating process can exit immediately.
    fn reload_after_handoff(&mut self) {
        if self.is_dirty() || !self.file_changed_on_disk() {
            return;
        }
        match self.reload_document() {
            Ok(()) => {
                self.clear_external_change();
                self.status_message = "Reloaded from disk".to_owned();
            }
            Err(err) => {
                tracing::warn!(error = %err, "reloading after a second launch failed");
                self.status_message = format!("Reload failed: {err}");
            }
        }
        self.update_status();
    }

    /// Restores a minimized window, lays the panes out again and brings it to
    /// the foreground.
    ///
    /// The hand-off runs while the app is borrowed, so the `WM_SIZE` sent by
    /// `SW_RESTORE` is dropped by the re-entrancy guard.  Without an explicit
    /// layout the panes would keep the zero size they had while minimized,
    /// leaving the restored frame blank until the next resize.  The child
    /// views repaint through their own window procedures, whereas the frame's
    /// own `WM_PAINT` is dropped by the same guard and runs after returning.
    fn bring_to_front(&mut self) {
        let minimized = unsafe { IsIconic(self.hwnd) }.as_bool();
        if minimized {
            unsafe {
                let _ = ShowWindow(self.hwnd, SW_RESTORE);
            }
            self.layout();
            unsafe {
                let _ = RedrawWindow(
                    Some(self.hwnd),
                    None,
                    None,
                    RDW_INVALIDATE | RDW_ALLCHILDREN | RDW_FRAME | RDW_ERASE | RDW_UPDATENOW,
                );
            }
        }
        unsafe {
            let _ = SetForegroundWindow(self.hwnd);
        }
        self.focus_search_or_view();
    }

    /// Brings the window forward before a modal dialog is shown.
    ///
    /// Commands such as Close from the taskbar menu run while the window may be
    /// minimized or inactive.  Windows denies `SetForegroundWindow` to a process
    /// that does not own the foreground input; attaching to the foreground
    /// thread's input queue lifts that restriction for the call, and the
    /// attachment is released so normal input routing resumes.  The panes are
    /// laid out explicitly because the `WM_SIZE` sent by the restore is dropped
    /// by the re-entrancy guard while the app is borrowed for the prompt.
    fn activate_for_dialog(&mut self) {
        if unsafe { IsIconic(self.hwnd) }.as_bool() {
            unsafe {
                let _ = ShowWindow(self.hwnd, SW_RESTORE);
            }
            self.layout();
            // Repaint the restored frame and its panes right away.  The frame's
            // own WM_PAINT is dropped by the re-entrancy guard, but the child
            // views paint through their own window procedures.
            unsafe {
                let _ = RedrawWindow(
                    Some(self.hwnd),
                    None,
                    None,
                    RDW_INVALIDATE | RDW_ALLCHILDREN | RDW_FRAME | RDW_ERASE | RDW_UPDATENOW,
                );
            }
        }
        // SAFETY: foreground queries only inspect window state.
        unsafe {
            let foreground_thread = GetWindowThreadProcessId(GetForegroundWindow(), None);
            let current_thread = GetCurrentThreadId();
            let attached = foreground_thread != 0
                && foreground_thread != current_thread
                && AttachThreadInput(current_thread, foreground_thread, true).as_bool();
            let _ = BringWindowToTop(self.hwnd);
            let _ = SetForegroundWindow(self.hwnd);
            if attached {
                let _ = AttachThreadInput(current_thread, foreground_thread, false);
            }
        }
    }

    /// Shows a modal message box that stays reachable in every window state.
    ///
    /// The `WH_CBT` hook is installed only for the duration of the call, so it
    /// cannot affect any other dialog of the process.
    fn show_prompt(
        &self,
        message: &str,
        caption: &str,
        style: MESSAGEBOX_STYLE,
    ) -> MESSAGEBOX_RESULT {
        // SAFETY: the hook lives on this thread and is removed before returning.
        unsafe {
            let hook = SetWindowsHookExW(WH_CBT, Some(prompt_visibility_hook), None, GetCurrentThreadId())
                .ok();
            let answer = MessageBoxW(
                Some(self.hwnd),
                PCWSTR(to_wide(message).as_ptr()),
                PCWSTR(to_wide(caption).as_ptr()),
                style,
            );
            if let Some(hook) = hook {
                let _ = UnhookWindowsHookEx(hook);
            }
            answer
        }
    }

    /// Shows the file chooser after activating this window.
    fn choose_file(&mut self, save: bool, initial: Option<&Path>) -> Option<PathBuf> {
        self.activate_for_dialog();
        pick_file(self.hwnd, save, initial)
    }

    /// Opens the recent-file entry selected from the File menu.
    ///
    /// Menu rows follow [`RecentFiles::menu_entries`], where pinned files come
    /// first, so the command id is an index into that order.
    fn open_recent(&mut self, command: u32) {
        let index = (command - ID_FILE_RECENT_FIRST) as usize;
        let path = self
            .recent
            .menu_entries()
            .get(index)
            .map(|entry| entry.path.clone());
        match path {
            Some(path) => self.open_document(path),
            None => {
                self.status_message = "The recent-file entry is no longer available".to_owned();
                self.update_status();
            }
        }
    }

    /// Pins or unpins the current document in the taskbar jump list.
    fn toggle_pin_current(&mut self) {
        let Some(path) = self.document_path() else {
            self.status_message = "Open a file before pinning it".to_owned();
            self.update_status();
            return;
        };
        let pinned = if self.recent.is_pinned(&path) {
            self.recent.unpin(&path);
            false
        } else {
            self.recent.pin(&path);
            true
        };
        // The check mark on the recent rows and on the pin command follows the
        // new state, so both are rebuilt from the model.
        self.refresh_menu();
        self.refresh_jump_list();
        self.status_message = if pinned {
            format!("Pinned {} to the taskbar list", path.display())
        } else {
            format!("Unpinned {} from the taskbar list", path.display())
        };
        self.update_status();
    }

    /// Path of the open document; `None` while the buffer is untitled.
    fn document_path(&self) -> Option<PathBuf> {
        self.session.read(|doc| doc.path.clone()).flatten()
    }

    /// Republishes the taskbar jump list after the recent or pinned lists change.
    fn refresh_jump_list(&self) {
        if let Err(err) = jumplist::update(self.recent.pinned_paths(), self.recent.paths()) {
            tracing::warn!(error = %err, "jump list update failed");
        }
    }

    /// Records an opened path and refreshes the menu when the list changed.
    fn record_recent(&mut self, path: &Path) {
        if self.recent.record(path) {
            self.refresh_menu();
            self.refresh_jump_list();
        }
    }

    /// Rebuilds the whole menu so File > Recent Files matches [`RecentFiles`].
    fn refresh_menu(&mut self) {
        let menu = match build_menu(&self.recent) {
            Ok(menu) => menu,
            Err(err) => {
                tracing::warn!(error = %err, "menu rebuild failed");
                return;
            }
        };
        let previous = unsafe { GetMenu(self.hwnd) };
        if unsafe { SetMenu(self.hwnd, Some(menu)) }.is_err() {
            unsafe {
                let _ = DestroyMenu(menu);
            }
            tracing::warn!("menu installation failed");
            return;
        }
        unsafe {
            let _ = DrawMenuBar(self.hwnd);
        }
        if !previous.0.is_null() {
            unsafe {
                let _ = DestroyMenu(previous);
            }
        }
        self.sync_command_state();
    }

    fn close_document(&mut self) {
        if !self.confirm_transition() {
            return;
        }
        self.cancel_search();
        self.watcher = None;
        self.reset_external_change();
        self.text = None;
        self.text_data = None;
        self.hex = None;
        self.editing = false;
        self.follow_tail = false;
        self.session.close();
        self.reset_results_table();
        self.hit_cursor = NO_HIT;
        self.clear_result_selection();
        if let Some(list) = self.results_list {
            unsafe {
                SendMessageW(list, LVM_SETITEMCOUNT, Some(WPARAM(0)), Some(LPARAM(0)));
            }
        }
        // A window without a document has no editor and most commands stay
        // disabled; closing the last document therefore opens a blank one so
        // the app remains immediately usable.
        if !self.session.has_document() {
            self.new_document();
        }
        self.status_message = "Document closed".to_owned();
        self.refresh_title();
        self.layout();
        self.update_status();
    }

    fn save(&mut self, target: Option<PathBuf>) -> SaveOutcome {
        self.save_with(target, false)
    }

    /// Saves the buffer.
    ///
    /// A disk copy that changed after the document was loaded is never
    /// replaced silently: the user is asked first, so keeping local edits is
    /// always an explicit decision.
    fn save_with(
        &mut self,
        target: Option<PathBuf>,
        allow_external_overwrite: bool,
    ) -> SaveOutcome {
        self.cancel_search();
        let text = match &self.text {
            Some(TextHandle::Scintilla(control)) => Some(control.get_text()),
            _ => None,
        };
        let Some(text) = text else {
            self.status_message = "Editing requires the Scintilla text view".to_owned();
            self.update_status();
            return SaveOutcome::Failed;
        };
        let current = self.session.read(|doc| doc.path.clone()).flatten();
        let previous_path = current.clone();
        let path = match target.or(current) {
            Some(path) => path,
            None => match self.choose_file(true, None) {
                Some(path) => path,
                None => return SaveOutcome::Cancelled,
            },
        };
        let Some(shared) = self.session.doc.clone() else {
            self.status_message = "No document".to_owned();
            self.update_status();
            return SaveOutcome::Failed;
        };
        let mut allowed = allow_external_overwrite;
        let result = loop {
            let request = SaveRequest {
                text: &text,
                target: Some(&path),
                backup: false,
                allow_external_overwrite: allowed,
            };
            let outcome = {
                let mut guard = shared
                    .write()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                save_document(&mut guard, &request).map(|()| {
                    guard.write_policy.eol.resolve(guard.eol.dominant)
                })
            };
            match outcome {
                Err(SaveError::ExternalModified) if !allowed => {
                    if !self.confirm_external_overwrite() {
                        self.status_message =
                            "Save cancelled: the file changed on disk".to_owned();
                        self.update_status();
                        return SaveOutcome::Cancelled;
                    }
                    allowed = true;
                }
                other => break other,
            }
        };
        match result {
            Ok(eol) => {
                if let Some(TextHandle::Scintilla(control)) = &self.text {
                    control.set_eol(eol);
                    control.mark_saved();
                }
                // Save As moves the document to a new path, so external
                // changes must be watched there instead of the old file.
                if previous_path.as_deref() != Some(path.as_path()) {
                    self.watcher = match ChangeWatcher::new(&path) {
                        Ok(watcher) => Some(watcher),
                        Err(err) => {
                            tracing::warn!(error = %err, "file change watcher unavailable");
                            None
                        }
                    };
                }
                self.record_recent(&path);
                // The file on disk now matches the editor again.
                self.clear_external_change();
                self.status_message = format!("Saved {}", path.display());
                self.refresh_title();
                self.update_status();
                SaveOutcome::Saved
            }
            Err(err) => {
                self.show_message(MB_ICONERROR, "Save failed", &describe_save_error(&err));
                self.update_status();
                SaveOutcome::Failed
            }
        }
    }

    fn save_as(&mut self) {
        let initial = self.session.read(|doc| doc.path.clone()).flatten();
        if let Some(path) = self.choose_file(true, initial.as_deref()) {
            let _ = self.save(Some(path));
        }
    }

    fn set_layout(&mut self, layout: ViewLayout) {
        if layout != ViewLayout::Hex {
            let text_available = self
                .session
                .read(|doc| doc.text_available)
                .unwrap_or(true);
            if !text_available {
                self.set_layout(ViewLayout::Hex);
                return;
            }
        }
        self.cancel_search();
        let view = if layout == ViewLayout::Hex {
            ViewMode::Hex
        } else {
            ViewMode::Text
        };
        self.session.write(|doc| doc.view = view);
        self.session.layout = layout;
        if layout == ViewLayout::TextAndResults {
            let _ = self.ensure_results_list();
        }
        self.layout();
        self.update_status();
    }

    fn toggle_editing(&mut self) {
        let enabled = !self.editing;
        let available = if let Some(TextHandle::Scintilla(control)) = &self.text {
            control.set_read_only(!enabled);
            if enabled {
                control.focus();
            }
            true
        } else {
            false
        };
        if !available {
            self.status_message = "Editing is available only in the Scintilla text view".to_owned();
            self.update_status();
            return;
        }
        self.editing = enabled;
        self.status_message = if enabled {
            "Editing enabled".to_owned()
        } else {
            "Read-only".to_owned()
        };
        self.update_status();
    }

    fn reinterpret(&mut self, charset: Charset) {
        self.cancel_search();
        let Some(shared) = self.session.doc.clone() else {
            return;
        };
        let result = {
            let mut guard = shared
                .write()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            guard.reinterpret(charset)
        };
        match result {
            Ok(()) => {
                self.rebuild_text_view(&shared);
                self.attach_document(&shared);
                let view = self
                    .session
                    .read(|doc| doc.view)
                    .unwrap_or(ViewMode::Text);
                if view == ViewMode::Hex {
                    self.session.layout = ViewLayout::Hex;
                }
                if let Some(view) = &self.hex {
                    view.refresh_scroll();
                    view.invalidate();
                }
                self.status_message = format!("Encoding: {}", charset.display_name());
                self.layout();
            }
            Err(err) => {
                self.show_message(MB_ICONERROR, "Reinterpret failed", &format!("{err}"));
            }
        }
        self.update_status();
    }

    /// `true` when the active document accepts byte-changing commands.
    ///
    /// This is the second line of defence required by the specification: the
    /// menus grey out unavailable items, but a stale menu or an accelerator
    /// must not be able to modify a read-only or hex document.  "Enable
    /// Editing" is part of that contract, so a document the user switched to
    /// read-only rejects Format, EOL, BOM and encoding changes as well.
    fn writable_text(&self) -> bool {
        let state = self
            .session
            .read(|doc| (doc.kind, doc.view, doc.text_available))
            .unwrap_or((
                rnotepad_core::document::DocumentKind::LargeReadOnly,
                ViewMode::Hex,
                false,
            ));
        let (kind, view, text_available) = state;
        kind.is_editable()
            && self.editing
            && view == ViewMode::Text
            && text_available
            && matches!(self.text, Some(TextHandle::Scintilla(_)))
    }

    /// Detected configuration format of the current buffer.
    ///
    /// Detection uses the leading marker and the file extension, so malformed
    /// documents keep their menu entries instead of losing them to validation.
    fn detected_format(&self, text: &str) -> Option<FormatKind> {
        FormatKind::detect(self.document_path().as_deref(), text)
    }

    /// Command ids of format, minify and validate for one format.
    fn format_command_ids(kind: FormatKind) -> (u32, u32, u32) {
        match kind {
            FormatKind::Json => (ID_FORMAT_JSON, ID_FORMAT_MINIFY, ID_FORMAT_DIAGNOSTIC),
            FormatKind::Xml => (
                ID_FORMAT_XML,
                ID_FORMAT_XML_MINIFY,
                ID_FORMAT_XML_DIAGNOSTIC,
            ),
        }
    }

    fn write_blocked(&mut self, operation: &str) {
        tracing::warn!(operation, "write command rejected: document is read-only or in hex mode");
        self.status_message = format!("{operation}: {MSG_WRITE_BLOCKED}");
        self.update_status();
    }

    /// Applies one Text Tools transform to the selection or the whole buffer.
    ///
    /// A non-empty selection is transformed in place and stays selected; with
    /// no selection the whole buffer is rewritten and the caret returns to its
    /// line and column.  Both paths run inside one undo group, so a
    /// line-oriented command behaves like a single edit.
    fn apply_text_transform(&mut self, transform: TextTransform) {
        let label = transform.label();
        if !self.writable_text() {
            self.write_blocked(label);
            return;
        }
        let Some(TextHandle::Scintilla(control)) = self.text.as_ref() else {
            self.status_message = format!("{label}: {MSG_WRITE_BLOCKED}");
            self.update_status();
            return;
        };
        let (start, end) = control.selection();
        let whole_document = start == end;
        let input = if whole_document {
            control.get_text()
        } else {
            control.text_range(start, end)
        };
        let output = transform.apply(&input, control.tab_width());
        if output == input {
            self.status_message = format!("{label}: no changes");
            self.update_status();
            return;
        }
        if whole_document {
            let caret = control.line_column(control.current_position());
            control.replace_all_with_undo(&output);
            control.restore_line_column(caret.0, caret.1);
        } else {
            control.replace_range_with_undo(start, end, &output);
            control.set_selection(start, start + output.len());
        }
        self.mark_buffer_dirty();
        self.status_message = format!("{label}: applied");
        self.update_status();
    }

    /// Applies one Codec command to the whole buffer.
    ///
    /// Encode and decode replace the buffer in one undoable edit; validation
    /// never writes.  A failure leaves the buffer untouched and points at the
    /// offending byte through the status bar and the editor selection.
    fn apply_codec(&mut self, codec: Codec, action: CodecAction) {
        let label = codec.label(action);
        if action != CodecAction::Validate && !self.writable_text() {
            self.write_blocked(label);
            return;
        }
        let Some(text) = self.scintilla_text() else {
            self.status_message = format!("{label}: requires the Scintilla text view");
            self.update_status();
            return;
        };
        if text.is_empty() {
            self.status_message = format!("{label}: buffer is empty");
            self.update_status();
            return;
        }
        let display_name = codec.display_name();
        match action {
            CodecAction::Encode => {
                let output = codec.encode(&text);
                if output == text {
                    self.status_message = format!("{label}: no changes");
                    self.update_status();
                    return;
                }
                self.replace_buffer_with_codec_output(&output);
                self.status_message = format!("{display_name} encoded");
            }
            CodecAction::Decode => match codec.decode(&text) {
                Ok(output) => {
                    self.replace_buffer_with_codec_output(&output);
                    self.status_message = format!("{display_name} decoded");
                }
                Err(error) => {
                    self.report_codec_error(label, codec, &error, &text);
                    return;
                }
            },
            CodecAction::Validate => match codec.validate(&text) {
                Ok(length) => {
                    self.clear_problems();
                    self.status_message = format!("{label}: valid ({length} bytes decoded)");
                }
                Err(error) => {
                    self.report_codec_error(label, codec, &error, &text);
                    return;
                }
            },
        }
        self.update_status();
    }

    /// Writes codec output back as a single undoable edit.
    fn replace_buffer_with_codec_output(&mut self, output: &str) {
        let Some(TextHandle::Scintilla(control)) = &self.text else {
            return;
        };
        control.replace_all_with_undo(output);
        self.mark_buffer_dirty();
        self.clear_problems();
    }

    /// Reports a failed codec operation and selects the offending character.
    fn report_codec_error(&mut self, label: &str, codec: Codec, error: &CodecError, text: &str) {
        tracing::warn!(
            codec = codec.display_name(),
            error = %error,
            "codec command failed"
        );
        let mut message = format!("{label} failed: {error}");
        if let Some(offset) = error.source_offset() {
            if let Some(TextHandle::Scintilla(control)) = &self.text {
                let (line, column) = control.line_column(offset);
                message = format!("{message} (line {line}, column {column})");
                // Selecting inside a multi-byte character would split it, so
                // the whole character at the reported offset is highlighted.
                let length = text
                    .get(offset..)
                    .and_then(|rest| rest.chars().next())
                    .map_or(1, char::len_utf8);
                let end = offset.saturating_add(length).min(control.length());
                control.goto_position(offset);
                control.set_selection(offset, end);
                control.focus();
            }
        }
        self.status_message = message;
        self.update_status();
    }

    fn set_bom(&mut self, policy: BomPolicy) {
        if !self.writable_text() {
            self.write_blocked("BOM");
            return;
        }
        self.cancel_search();
        self.session.write(|doc| {
            doc.write_policy.bom = policy;
            doc.mark_dirty();
        });
        self.status_message = "BOM policy updated".to_owned();
        self.update_status();
    }

    /// Changes the write policy without touching the buffer.
    fn set_eol_policy(&mut self, policy: EolWritePolicy) {
        self.session.write(|doc| doc.write_policy.eol = policy);
        self.status_message = format!("EOL policy: {}", policy.display_name());
        self.update_status();
    }

    fn set_eol(&mut self, kind: EolKind) {
        if !self.writable_text() {
            self.write_blocked("EOL conversion");
            return;
        }
        let converted = if let Some(TextHandle::Scintilla(control)) = &self.text {
            control.convert_eols(kind);
            true
        } else {
            false
        };
        if !converted {
            self.write_blocked("EOL conversion");
            return;
        }
        self.cancel_search();
        let policy = match kind {
            EolKind::CrLf => EolWritePolicy::CrLf,
            EolKind::Lf => EolWritePolicy::Lf,
            EolKind::Cr => EolWritePolicy::Cr,
        };
        self.session.write(|doc| {
            doc.write_policy.eol = policy;
            doc.mark_dirty();
        });
        self.status_message = format!("EOL: {}", kind.display_name());
        self.update_status();
    }

    /// Switches the written charset without changing the current buffer.
    ///
    /// The buffer stays UTF-8; the conversion is applied when the document is
    /// saved.  Characters that cannot be mapped are rejected up front so a
    /// save can never silently lose data.
    fn convert_to(&mut self, charset: Charset) {
        if !self.writable_text() {
            self.write_blocked("Convert encoding");
            return;
        }
        let Some(text) = self
            .text
            .as_ref()
            .and_then(|handle| match handle {
                TextHandle::Scintilla(control) => Some(control.get_text()),
                TextHandle::Large(_) => None,
            })
        else {
            self.write_blocked("Convert encoding");
            return;
        };
        let unmappable = precheck_unmappable(&text, charset);
        if !unmappable.is_empty() {
            tracing::warn!(
                charset = charset.display_name(),
                count = unmappable.len(),
                "conversion rejected: unmappable characters"
            );
            self.show_message(
                MB_ICONERROR,
                "Cannot convert",
                &format!(
                    "{} characters cannot be encoded as {}. The document was not changed.",
                    unmappable.len(),
                    charset.display_name()
                ),
            );
            self.status_message = "Conversion rejected".to_owned();
            self.update_status();
            return;
        }
        self.cancel_search();
        self.session.write(|doc| {
            doc.write_policy.charset = charset;
            doc.mark_dirty();
        });
        self.status_message = format!("Will save as {} (on save)", charset.display_name());
        self.update_status();
    }

    /// Runs a modal popup menu and returns the chosen command id.
    ///
    /// `TrackPopupMenuEx` returns the command id because `TPM_RETURNCMD` is
    /// set; `0` means the menu was cancelled.  The menu is owned locally and
    /// destroyed on every path.
    fn track_menu(&mut self, menu: HMENU) -> u32 {
        let mut point = POINT::default();
        if unsafe { GetCursorPos(&mut point) }.is_err() {
            unsafe {
                let _ = DestroyMenu(menu);
            }
            return 0;
        }
        let flags = (TPM_RETURNCMD | TPM_LEFTALIGN).0;
        // A popup menu must belong to the foreground window, otherwise it can
        // open behind another window or stay up when the user clicks away.
        unsafe {
            let _ = SetForegroundWindow(self.hwnd);
        }
        let chosen = unsafe { TrackPopupMenuEx(menu, flags, point.x, point.y, self.hwnd, None) };
        unsafe {
            let _ = DestroyMenu(menu);
            // Standard workaround: the posted null message lets the menu finish
            // dismissing and returns activation to this window.
            let _ = PostMessageW(Some(self.hwnd), WM_NULL, WPARAM(0), LPARAM(0));
        }
        chosen.0 as u32
    }

    /// Shows the editor context menu at the cursor.
    ///
    /// Configuration entries are only added for a detected JSON or XML buffer,
    /// so the menu never offers a format-specific action that would fail
    /// straight away.
    fn show_editor_context_menu(&mut self) {
        let writable = self.writable_text();
        let Some(TextHandle::Scintilla(control)) = &self.text else {
            return;
        };
        let (start, end) = control.selection();
        let has_selection = start < end;
        let can_undo = control.can_undo();
        let can_redo = control.can_redo();
        let detected = self.detected_format(&control.get_text());
        // Edit commands dispatch by keyboard focus, so the editor must own it
        // before the menu opens.
        control.focus();
        let Some(menu) = create_menu_or_report() else {
            return;
        };
        // SAFETY: the menu is owned locally and destroyed by track_menu.
        unsafe {
            append(menu, MF_STRING, ID_EDIT_UNDO, "Undo");
            append(menu, MF_STRING, ID_EDIT_REDO, "Redo");
            append(menu, MF_SEPARATOR, 0, "");
            append(menu, MF_STRING, ID_EDIT_CUT, "Cut");
            append(menu, MF_STRING, ID_EDIT_COPY, "Copy");
            append(menu, MF_STRING, ID_EDIT_PASTE, "Paste");
            append(menu, MF_STRING, ID_EDIT_DELETE, "Delete");
            append(menu, MF_SEPARATOR, 0, "");
            append(menu, MF_STRING, ID_EDIT_SELECT_ALL, "Select All");
            if let Some(kind) = detected {
                let (format, minify, validate) = Self::format_command_ids(kind);
                let name = kind.display_name();
                append(menu, MF_SEPARATOR, 0, "");
                append(menu, MF_STRING, format, &format!("Format {name} Config"));
                append(menu, MF_STRING, minify, &format!("Minify {name} Config"));
                append(menu, MF_STRING, validate, &format!("Validate {name} Config"));
                set_menu_enabled(menu, format, writable);
                set_menu_enabled(menu, minify, writable);
            }
        }
        set_menu_enabled(menu, ID_EDIT_UNDO, can_undo);
        set_menu_enabled(menu, ID_EDIT_REDO, can_redo);
        set_menu_enabled(menu, ID_EDIT_CUT, writable && has_selection);
        set_menu_enabled(menu, ID_EDIT_COPY, has_selection);
        set_menu_enabled(menu, ID_EDIT_PASTE, writable);
        set_menu_enabled(menu, ID_EDIT_DELETE, writable && has_selection);
        let chosen = self.track_menu(menu);
        if chosen != 0 {
            self.command(chosen);
        }
    }

    /// Formats or minifies the buffer with `provider`.
    ///
    /// The document is only replaced when the provider succeeds; failures are
    /// reported in the problems panel and leave the buffer untouched.  The
    /// replacement is one undoable edit, so Ctrl+Z restores the original text.
    fn apply_format(&mut self, provider: &dyn FormatProvider, minify: bool) {
        let label = provider.kind().display_name();
        if !self.writable_text() {
            let operation = if minify { "Minify" } else { "Format" };
            self.write_blocked(&format!("{operation} {label}"));
            return;
        }
        let Some(text) = self.scintilla_text() else {
            self.status_message = "Formatting requires the Scintilla text view".to_owned();
            self.update_status();
            return;
        };
        if !self.format_type_matches(provider.kind(), &text) {
            return;
        }
        let result = if minify {
            provider.minify(&text)
        } else {
            provider.format(
                &text,
                &FormatOptions {
                    indent: CONFIG_INDENT,
                    lenient: false,
                },
            )
        };
        match result {
            Ok(output) => {
                if let Some(TextHandle::Scintilla(control)) = &self.text {
                    control.replace_all_with_undo(&output.text);
                }
                self.mark_buffer_dirty();
                self.clear_problems();
                self.status_message = if minify {
                    format!("{label} config minified")
                } else {
                    format!("{label} config formatted")
                };
            }
            Err(diagnostics) => self.show_diagnostics(&diagnostics),
        }
        self.update_status();
    }

    /// Validates the buffer with `provider` and reports the first problem.
    fn validate_with(&mut self, provider: &dyn FormatProvider) {
        let label = provider.kind().display_name();
        let Some(text) = self.scintilla_text() else {
            self.status_message = "Validation requires the Scintilla text view".to_owned();
            self.update_status();
            return;
        };
        if !self.format_type_matches(provider.kind(), &text) {
            return;
        }
        match provider.validate(&text) {
            Ok(()) => {
                self.clear_problems();
                self.status_message = format!("{label} config is valid");
            }
            Err(diagnostics) => self.show_diagnostics(&diagnostics),
        }
        self.update_status();
    }

    /// Copy of the Scintilla buffer, or `None` for the other text views.
    fn scintilla_text(&self) -> Option<String> {
        match &self.text {
            Some(TextHandle::Scintilla(control)) => Some(control.get_text()),
            Some(TextHandle::Large(_)) | None => None,
        }
    }

    /// Rejects a command when the buffer is recognisably another format.
    ///
    /// An unrecognised buffer is allowed through so validation can report the
    /// actual syntax problem instead of a generic type mismatch.
    fn format_type_matches(&mut self, expected: FormatKind, text: &str) -> bool {
        let Some(detected) = self.detected_format(text) else {
            return true;
        };
        if detected == expected {
            return true;
        }
        tracing::warn!(
            expected = expected.display_name(),
            detected = detected.display_name(),
            "format command rejected: document type mismatch"
        );
        self.status_message = format!(
            "Not a {} document (detected {})",
            expected.display_name(),
            detected.display_name()
        );
        self.update_status();
        false
    }

    /// Shows format diagnostics in the shared panel and jumps to the first one.
    ///
    /// The original buffer is never modified here; the panel only reports the
    /// problems found before formatting is applied.
    fn show_diagnostics(&mut self, diagnostics: &[Diagnostic]) {
        let Some(first) = diagnostics.first().cloned() else {
            self.status_message = "No diagnostics".to_owned();
            return;
        };
        self.problems = diagnostics.to_vec();
        if let Some(list) = self.ensure_results_list() {
            self.configure_results_columns(list, ResultsMode::Problems);
            self.results_mode = ResultsMode::Problems;
        }
        self.refresh_results_count();
        self.session.layout = ViewLayout::TextAndResults;
        self.layout();
        self.navigate_to_problem(&first);
    }

    /// Selects the span of one diagnostic and reports its location.
    fn navigate_to_problem(&mut self, problem: &Diagnostic) {
        if let Some(TextHandle::Scintilla(control)) = &self.text {
            let start = problem.span.start.0;
            control.goto_position(start);
            control.set_selection(start, problem.span.end.0);
            control.focus();
        }
        self.status_message = format!(
            "Ln {}, Col {}: {}",
            problem.line_col.0, problem.line_col.1, problem.message
        );
        self.update_status();
    }

    /// Shows the results context menu for a hit row, a group header or the
    /// empty area below the rows.
    fn show_results_context_menu(&mut self, index: Option<usize>) {
        let Some(menu) = create_menu_or_report() else {
            return;
        };
        if self.results_mode == ResultsMode::Problems {
            // SAFETY: the popup menu is owned locally and destroyed by track_menu.
            unsafe {
                append(menu, MF_STRING, ID_RESULTS_CLOSE, "Close");
            }
            if self.track_menu(menu) == ID_RESULTS_CLOSE {
                self.close_results_panel();
            }
            return;
        }
        let row = index.and_then(|index| self.session.results.row(index));
        let group = match row {
            Some(ResultRow::Group { group }) => Some(group),
            _ => None,
        };
        let hit = match row {
            Some(ResultRow::Hit { group, hit }) => self.session.results.hit(group, hit).copied(),
            _ => None,
        };
        let hit_position = match row {
            Some(ResultRow::Hit { group, hit }) => Some((group, hit)),
            _ => None,
        };
        let has_groups = !self.session.results.is_empty();
        // SAFETY: the popup menu is owned locally and every handle stays live
        // for the duration of the menu.
        unsafe {
            if hit.is_some() {
                append(menu, MF_STRING, ID_RESULTS_SHOW_TEXT, "Show in Text");
                append(menu, MF_SEPARATOR, 0, "");
            }
            if let Some(group) = group.and_then(|group| self.session.results.group(group)) {
                let label = if group.is_expanded() {
                    "Collapse"
                } else {
                    "Expand"
                };
                append(menu, MF_STRING, ID_RESULTS_TOGGLE_GROUP, label);
            }
            if has_groups {
                append(menu, MF_STRING, ID_RESULTS_EXPAND_ALL, "Expand All");
                append(menu, MF_STRING, ID_RESULTS_COLLAPSE_ALL, "Collapse All");
                append(menu, MF_SEPARATOR, 0, "");
            }
            if group.is_some() {
                append(menu, MF_STRING, ID_RESULTS_REMOVE_GROUP, "Remove This Result");
            }
            if has_groups {
                append(menu, MF_STRING, ID_RESULTS_REMOVE_ALL, "Remove All");
            }
        }
        if !has_groups {
            // Nothing to act on: drop the empty menu instead of showing it.
            unsafe {
                let _ = DestroyMenu(menu);
            }
            return;
        }
        match self.track_menu(menu) {
            ID_RESULTS_SHOW_TEXT => {
                let (Some(hit), Some((group, hit_index))) = (hit, hit_position) else {
                    return;
                };
                if self.session.layout == ViewLayout::Hex {
                    self.set_layout(ViewLayout::Text);
                }
                self.hit_cursor = hit_index.saturating_add(1);
                self.select_result_hit(group, hit_index);
                self.navigate_to(&hit, true);
                // The menu action keeps the pattern field ready for the next
                // keystroke, as before navigation stopped owning focus.
                if self.find_bar_visible() {
                    self.focus_search_input();
                }
            }
            ID_RESULTS_TOGGLE_GROUP => {
                if let Some(group) = group {
                    self.session.results.toggle_group(group);
                    self.after_results_change();
                }
            }
            ID_RESULTS_EXPAND_ALL => {
                self.session.results.set_all_expanded(true);
                self.after_results_change();
            }
            ID_RESULTS_COLLAPSE_ALL => {
                self.session.results.set_all_expanded(false);
                self.after_results_change();
            }
            ID_RESULTS_REMOVE_GROUP => {
                if let Some(group) = group {
                    // Removing the group a running job feeds would leave the
                    // worker writing into a table the user just discarded.
                    if Some(group) == self.session.results.newest_index()
                        && self.session.results.has_running()
                    {
                        self.cancel_search();
                    }
                    self.session.results.remove_group(group);
                    self.hit_cursor = NO_HIT;
                    self.clear_result_selection();
                    self.apply_search_highlights();
                    self.after_results_change();
                }
            }
            ID_RESULTS_REMOVE_ALL => {
                self.cancel_search();
                self.session.results.clear();
                self.hit_cursor = NO_HIT;
                self.clear_result_selection();
                self.clear_search_highlights();
                self.after_results_change();
            }
            _ => {}
        }
    }

    /// Closes the results panel and returns to the plain text layout.
    ///
    /// Collected groups are kept, so reopening the panel through View > Results
    /// shows them again; Remove All drops them.
    fn close_results_panel(&mut self) {
        if self.float_frame.is_some() {
            self.dock_results();
        }
        if self.session.layout == ViewLayout::TextAndResults {
            self.set_layout(ViewLayout::Text);
        }
        self.status_message = "Results panel closed".to_owned();
        self.update_status();
    }

    fn mark_buffer_dirty(&mut self) {
        // Collected results stay visible across edits; only the offsets of the
        // edited lines may drift, which the user accepted in exchange for
        // keeping several searches to compare.
        self.session.write(|document| {
            rnotepad_core::document::Document::mark_dirty(document);
        });
    }

    /// Removes search highlights from every view without touching the hits.
    fn clear_search_highlights(&mut self) {
        if let Some(data) = &self.text_data {
            data.borrow_mut().highlights.clear();
        }
        if let Some(view) = &self.hex {
            view.data().borrow_mut().highlights.clear();
            view.invalidate();
        }
        if let Some(TextHandle::Scintilla(control)) = &self.text {
            control.clear_highlights();
        }
    }

    /// Selected text that may seed the find field, with the range it came from.
    ///
    /// Only the first non-blank line is used: the find field is a single-line
    /// edit control, while a whole-line selection includes the line break at
    /// its end, which would never match as a literal pattern.
    fn selection_for_find(&self) -> Option<((usize, usize), String)> {
        let (range, text) = match &self.text {
            Some(TextHandle::Scintilla(control)) => {
                let (start, end) = control.selection();
                if start >= end {
                    return None;
                }
                ((start, end), control.text_range(start, end))
            }
            Some(TextHandle::Large(_)) => {
                let selection = self
                    .text_data
                    .as_ref()
                    .and_then(|data| data.try_borrow().ok().and_then(|view| view.sel.clone()))?;
                let start = usize::try_from(selection.start).ok()?;
                let end = usize::try_from(selection.end).ok()?;
                let text = self.render_text_selection(&selection);
                ((start, end), text)
            }
            None => return None,
        };
        let pattern = text.lines().map(str::trim).find(|line| !line.is_empty())?;
        Some((range, pattern.to_owned()))
    }

    /// Seeds the find field with the current selection when it is usable.
    ///
    /// The field is only left untouched when the selection has not changed
    /// since the previous seed and already holds a pattern, so a repeated
    /// Ctrl+F keeps freshly typed text while any new selection still seeds.
    fn prefill_find_pattern(&mut self) {
        let Some((range, pattern)) = self.selection_for_find() else {
            return;
        };
        let Some(bar) = self.find.as_ref() else {
            return;
        };
        let already_seeded = self.last_find_seed == Some(range)
            && read_edit(bar.edit).is_some_and(|text| !text.is_empty());
        if already_seeded {
            return;
        }
        self.last_find_seed = Some(range);
        set_text(bar.edit, &pattern);
        // Selecting the seeded text lets the user either type a fresh pattern
        // or press Enter immediately to search for it.
        unsafe {
            let _ = SendMessageW(bar.input, EM_SETSEL, Some(WPARAM(0)), Some(LPARAM(-1)));
        }
    }

    /// Adds a pattern to the persistent recent-search list.
    fn remember_search(&mut self, pattern: &str) {
        if self.history.record_search(pattern) {
            self.refresh_find_history();
        }
    }

    /// Adds a replacement to the persistent recent-replacement list.
    fn remember_replacement(&mut self, replacement: &str) {
        if self.history.record_replace(replacement) {
            self.refresh_replace_history();
        }
    }

    /// Rebuilds the pattern dropdown from the persisted history.
    fn refresh_find_history(&mut self) {
        let Some(bar) = self.find.as_ref() else {
            return;
        };
        fill_history_combo(bar.edit, bar.input, self.history.search_patterns());
    }

    /// Rebuilds the replacement dropdown from the persisted history.
    fn refresh_replace_history(&mut self) {
        let Some(bar) = self.find.as_ref() else {
            return;
        };
        fill_history_combo(bar.replace, bar.replace_input, self.history.replace_patterns());
    }

    fn find_pattern(&self) -> Option<String> {
        let bar = self.find.as_ref()?;
        let pattern = read_edit(bar.edit)?;
        if pattern.is_empty() {
            None
        } else {
            Some(pattern)
        }
    }

    fn find_replacement(&self) -> String {
        self.find
            .as_ref()
            .and_then(|bar| read_edit(bar.replace))
            .unwrap_or_default()
    }

    fn find_case_sensitive(&self) -> bool {
        let Some(bar) = self.find.as_ref() else {
            return false;
        };
        let state = unsafe { SendMessageW(bar.case, BM_GETCHECK, None, None) };
        state.0 == BST_CHECKED.0 as isize
    }

    /// `true` when Find All parses the pattern as an expression.
    fn find_expression_enabled(&self) -> bool {
        let Some(bar) = self.find.as_ref() else {
            return false;
        };
        let state = unsafe { SendMessageW(bar.expression, BM_GETCHECK, None, None) };
        state.0 == BST_CHECKED.0 as isize
    }

    /// `true` when matches must span whole words only.
    fn find_whole_word_enabled(&self) -> bool {
        let Some(bar) = self.find.as_ref() else {
            return false;
        };
        let state = unsafe { SendMessageW(bar.whole_word, BM_GETCHECK, None, None) };
        state.0 == BST_CHECKED.0 as isize
    }

    /// `true` when Find Next may continue from the other end of the buffer.
    fn find_wrap_enabled(&self) -> bool {
        let Some(bar) = self.find.as_ref() else {
            return false;
        };
        let state = unsafe { SendMessageW(bar.wrap, BM_GETCHECK, None, None) };
        state.0 == BST_CHECKED.0 as isize
    }

    /// `true` while the find bar is shown, which is the search state.
    fn find_bar_visible(&self) -> bool {
        self.find.as_ref().is_some_and(|bar| bar.visible)
    }

    /// Moves keyboard focus into the pattern field when the find bar is shown.
    ///
    /// Returns `false` and leaves focus untouched while the bar is hidden, so
    /// callers can fall back to the active view.
    fn focus_search_input(&self) -> bool {
        match self.find.as_ref() {
            Some(bar) if bar.visible => {
                let focused = unsafe { GetFocus() };
                if focused == bar.input || focused == bar.edit {
                    return true;
                }
                // Handing focus to the combo makes it reset the edit selection
                // to the start, so the caret is saved here and restored once
                // focus arrived.  Every search runs through this path, which
                // would otherwise drag the caret back on each Next / Previous.
                let caret = edit_selection(bar.input);
                let _ = unsafe { SetFocus(Some(bar.edit)) };
                set_edit_selection(bar.input, caret);
                true
            }
            _ => false,
        }
    }

    /// Returns focus to the search field or, without a search, to the view.
    fn focus_search_or_view(&self) {
        if !self.focus_search_input() {
            self.focus_active_view();
        }
    }

    /// Returns focus to the find bar after one of its controls was clicked.
    ///
    /// Buttons and check boxes take keyboard focus when clicked; without this
    /// the next keystroke would stop editing the search pattern.  The
    /// replacement field keeps focus because typing there is part of the same
    /// workflow.
    fn restore_search_focus(&self, command: u32) {
        let from_find_bar = matches!(
            command,
            ID_FIND_NEXT_BUTTON
                | ID_FIND_PREV_BUTTON
                | ID_FIND_ALL_BUTTON
                | ID_FIND_REPLACE_ONE
                | ID_FIND_REPLACE_BUTTON
                | ID_FIND_CANCEL
                | ID_FIND_CASE
                | ID_FIND_WRAP
                | ID_FIND_WHOLE_WORD
                | ID_FIND_EXPRESSION
                | ID_EDIT_FIND_NEXT
                | ID_EDIT_FIND_PREV
                | ID_EDIT_FIND_ALL
        );
        if !from_find_bar {
            return;
        }
        let focus = unsafe { GetFocus() };
        let replacement_focused = self
            .find
            .as_ref()
            .is_some_and(|bar| focus == bar.replace || focus == bar.replace_input);
        if !replacement_focused {
            self.focus_search_input();
        }
    }

    fn toggle_find_bar(&mut self, show: bool) {
        let Some(bar) = self.find.as_mut() else {
            return;
        };
        bar.visible = show;
        show_bar(bar, show);
        show_window(bar.cancel, show && self.job.is_some());
        if show {
            unsafe {
                let _ = SetFocus(Some(bar.edit));
            }
        } else {
            // Returning to the editor keeps typing seamless after Escape or
            // the close button.
            self.focus_active_view();
        }
        // The bar reserves space above the status bar, so the panes must be
        // re-laid out whenever it appears or disappears.
        self.layout();
    }

    /// Hides the find bar and the results panel it drove.
    ///
    /// The collected groups are kept, so View > Results shows them again.
    fn close_find_bar(&mut self) {
        self.toggle_find_bar(false);
        if self.session.layout == ViewLayout::TextAndResults || self.float_frame.is_some() {
            self.close_results_panel();
        }
    }

    /// Shows the find bar, seeding the pattern field from the selection.
    fn open_find(&mut self) {
        self.prefill_find_pattern();
        self.toggle_find_bar(true);
    }

    /// Shows the find bar and puts the caret in the replacement field.
    fn open_replace(&mut self) {
        self.prefill_find_pattern();
        self.toggle_find_bar(true);
        if let Some(bar) = self.find.as_ref() {
            unsafe {
                let _ = SetFocus(Some(bar.replace));
            }
        }
    }

    fn find_next(&mut self) {
        self.find_step(true);
    }

    fn find_previous(&mut self) {
        self.find_step(false);
    }

    /// Walks one match forward or backward.
    ///
    /// Both directions share the pattern checks, the expression handling and
    /// the status reporting; only the starting edge and the search call differ.
    fn find_step(&mut self, forward: bool) {
        let Some(pattern) = self.find_pattern() else {
            self.toggle_find_bar(true);
            self.status_message = "Enter a search pattern".to_owned();
            self.update_status();
            return;
        };
        // Expressions describe lines, not findable spans, so next-step
        // navigation walks the collected hits instead of the editor buffer.
        if self.find_expression_enabled() {
            self.remember_search(&pattern);
            let current = self
                .session
                .results
                .newest()
                .is_some_and(|group| group.query() == pattern.as_str() && group.is_complete());
            if current && self.session.results.hit_count() > 0 {
                if forward {
                    self.jump_to_next_hit();
                } else {
                    self.jump_to_previous_hit();
                }
            } else {
                self.start_find_all();
            }
            return;
        }
        let case = self.find_case_sensitive();
        let whole_word = self.find_whole_word_enabled();
        let wrap = self.find_wrap_enabled();
        self.remember_search(&pattern);
        let found = if let Some(TextHandle::Scintilla(control)) = &self.text {
            let (start, end) = control.selection();
            let from = if forward { end } else { start };
            let hit = if forward {
                control.find(&pattern, case, whole_word, false, from, wrap)
            } else {
                control.find_previous(&pattern, case, whole_word, false, from, wrap)
            };
            if let Some((start, stop)) = hit {
                control.set_selection(start, stop);
                // In search state the next keystroke belongs to the pattern.
                if !self.find_bar_visible() {
                    control.focus();
                }
            }
            hit
        } else {
            None
        };
        match found {
            Some((start, stop)) => {
                self.status_message = format!(
                    "Match at bytes {start}..{stop} ({} occurrences in the panel)",
                    self.session.results.hit_count()
                );
            }
            None => {
                if self.text.is_some() {
                    self.status_message = format!("No match for \"{pattern}\"");
                } else if self.session.results.hit_count() > 0 {
                    if forward {
                        self.jump_to_next_hit();
                    } else {
                        self.jump_to_previous_hit();
                    }
                    return;
                } else {
                    self.start_find_all();
                    return;
                }
            }
        }
        self.update_status();
    }

    /// Rewrites the shared document from the editor buffer.
    ///
    /// Search and result previews read the shared document, which otherwise
    /// only changes when the file is saved.  The editor text excludes the BOM
    /// and keeps its own EOLs, so the rebuilt byte stream stays aligned with
    /// the caret offsets the editor reports.  Returns `false` when the buffer
    /// cannot be encoded, so the caller can stop instead of searching stale
    /// bytes.
    fn sync_document_from_editor(&mut self) -> bool {
        let Some(TextHandle::Scintilla(control)) = &self.text else {
            return true;
        };
        let text = control.get_text();
        let Some(shared) = self.session.doc.clone() else {
            return true;
        };
        let encoded = {
            let mut guard = shared
                .write()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if !guard.kind.is_editable() {
                return true;
            }
            let charset = guard.encoding.charset;
            let bom = guard.encoding.bom;
            let encoded = encode(&text, charset);
            match encoded {
                Ok(body) => {
                    let bom_len = bom.len() as usize;
                    let mut bytes = Vec::with_capacity(bom_len + body.len());
                    // The document's interpretation layers skip the BOM, so
                    // the rebuilt stream has to carry the same prefix.
                    bytes.extend_from_slice(bom.bytes());
                    bytes.extend_from_slice(&body);
                    guard.replace_content(bytes, bom_len as u64);
                    Ok(())
                }
                Err(unmappable) => Err((charset, unmappable.len())),
            }
        };
        match encoded {
            Ok(()) => true,
            Err((charset, count)) => {
                self.status_message = format!(
                    "Search needs an encodable buffer: {count} character(s) cannot be encoded as {}",
                    charset.display_name()
                );
                self.update_status();
                false
            }
        }
    }

    fn start_find_all(&mut self) {
        let Some(pattern) = self.find_pattern() else {
            self.toggle_find_bar(true);
            self.status_message = "Enter a search pattern".to_owned();
            self.update_status();
            return;
        };
        // Compile before touching the running job or the document so a syntax
        // error leaves the current result set intact.
        let case = self.find_case_sensitive();
        let whole_word = self.find_whole_word_enabled();
        let query = if self.find_expression_enabled() {
            match CompiledQuery::parse_with_options(&pattern, case, whole_word) {
                Ok(query) => query,
                Err(err) => {
                    self.status_message = format!("Invalid search expression: {err}");
                    self.update_status();
                    return;
                }
            }
        } else {
            CompiledQuery::term(SearchQuery {
                pattern: pattern.clone(),
                mode: SearchMode::Literal,
                case_sensitive: case,
                whole_word,
            })
        };
        // Stop any job still holding the document before it is rewritten.
        self.cancel_search();
        // The search reads the shared document, which only changes on save;
        // without this refresh Find All would answer for the bytes that were
        // loaded rather than the text the user sees.
        if !self.sync_document_from_editor() {
            return;
        }
        let Some(shared) = self.session.doc.clone() else {
            return;
        };
        self.remember_search(&pattern);
        let (doc_id, revision) = {
            let guard = shared
                .read()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            (guard.id, guard.revision)
        };
        self.problems.clear();
        // A cancelled job leaves its unfinished group behind; drop it so the
        // panel never keeps a header that will not receive more hits.
        self.session.results.remove_incomplete();
        // Fold the older groups so the fresh result set owns the panel instead
        // of competing with already expanded hit lists.
        self.session.results.set_all_expanded(false);
        self.session
            .results
            .start_group(pattern.clone(), doc_id, revision);
        self.hit_cursor = NO_HIT;
        self.active_hit = None;
        self.set_results_mode(ResultsMode::Hits);
        self.refresh_results_count();
        self.job = Some(SearchJob::spawn(shared, query));
        self.session.layout = ViewLayout::TextAndResults;
        self.status_message = format!("Searching \"{pattern}\"...");
        if let Some(bar) = self.find.as_ref() {
            show_window(bar.cancel, bar.visible);
        }
        self.layout();
        // New groups are appended below the existing ones, so scroll to the
        // header of the group that just started.
        self.reveal_newest_group();
        self.update_status();
        // Find All leaves the button with focus after a click; the pattern
        // field must keep receiving the keystrokes that refine the search.
        self.focus_search_input();
    }

    fn cancel_search(&mut self) {
        if let Some(job) = self.job.take() {
            job.cancel();
            if let Some(bar) = self.find.as_ref() {
                show_window(bar.cancel, false);
            }
        }
    }

    fn cancel_search_from_ui(&mut self) {
        if self.job.is_some() {
            self.cancel_search();
            self.session.results.finish_newest();
            self.status_message = "Search cancelled".to_owned();
            self.after_results_change();
        }
    }

    /// Toggles the large-view tail lock.
    fn toggle_follow_tail(&mut self) {
        self.follow_tail = !self.follow_tail;
        if self.follow_tail {
            self.scroll_large_to_end();
            self.status_message = "Follow Tail enabled".to_owned();
        } else {
            self.status_message = "Follow Tail disabled".to_owned();
        }
        self.update_status();
    }

    /// Pins the large text view to the last page.
    ///
    /// The line index may still be partial; `line_of` forces it to scan up to
    /// the last byte, after which the scrollbar range is exact.
    fn scroll_large_to_end(&mut self) {
        let end = self.session.read(|doc| doc.raw.len()).unwrap_or(0);
        self.session
            .read(|doc| doc.line_index.line_of(RawByteOffset(end)));
        let Some(TextHandle::Large(view)) = &self.text else {
            return;
        };
        view.refresh_scroll();
        view.scroll_to_end();
        view.invalidate();
    }

    /// Enables or disables the optional file log from the Help menu.
    fn toggle_logging(&mut self) {
        if crate::logging_enabled() {
            crate::disable_logging();
            self.status_message = "Logging disabled".to_owned();
        } else {
            match crate::enable_logging() {
                Ok(()) => {
                    self.status_message =
                        "Logging enabled: logs/rnotepad.<date>.log".to_owned();
                    tracing::info!("file logging enabled");
                }
                Err(err) => {
                    self.status_message = format!("Logging unavailable: {err}");
                    self.show_message(MB_ICONERROR, "Logging", &err);
                }
            }
        }
        self.update_status();
    }

    /// Docks a floating results panel or detaches the docked one.
    fn toggle_results_float(&mut self) {
        if self.float_frame.is_some() {
            self.dock_results();
        } else {
            self.float_results();
        }
        self.update_status();
    }

    /// Reparents the results list into an owned tool window.
    fn float_results(&mut self) {
        if self.session.layout != ViewLayout::TextAndResults {
            self.set_layout(ViewLayout::TextAndResults);
        }
        if self.float_frame.is_some() {
            return;
        }
        let Some(list) = self.ensure_results_list() else {
            return;
        };
        let instance = match unsafe { GetModuleHandleW(None) } {
            Ok(module) => module,
            Err(err) => {
                self.status_message = format!("GetModuleHandleW failed: {err}");
                return;
            }
        };
        let style = WS_POPUP | WS_CAPTION | WS_SYSMENU | WS_THICKFRAME | WS_VISIBLE;
        let class = to_wide(FLOAT_CLASS_NAME);
        let title = to_wide(FLOAT_TITLE);
        // SAFETY: the frame class is registered once per process; the owner
        // keeps it above the main window and off the taskbar.
        let frame = unsafe {
            CreateWindowExW(
                WS_EX_TOOLWINDOW,
                PCWSTR(class.as_ptr()),
                PCWSTR(title.as_ptr()),
                style,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                FLOAT_FRAME_WIDTH,
                FLOAT_FRAME_HEIGHT,
                Some(self.hwnd),
                None,
                Some(HINSTANCE(instance.0)),
                None,
            )
        };
        let frame = match frame {
            Ok(frame) => frame,
            Err(err) => {
                tracing::warn!(error = %err, "floating results frame creation failed");
                self.status_message = format!("Floating panel failed: {err}");
                return;
            }
        };
        let _ = unsafe { SetParent(list, Some(frame)) };
        show_window(list, true);
        self.float_frame = Some(frame);
        self.resize_float_results();
        self.layout();
        self.status_message = "Results panel floating".to_owned();
    }

    /// Returns the floating results list to the main window.
    fn dock_results(&mut self) {
        let Some(frame) = self.float_frame.take() else {
            return;
        };
        if let Some(list) = self.results_list {
            let _ = unsafe { SetParent(list, Some(self.hwnd)) };
        }
        unsafe {
            let _ = DestroyWindow(frame);
        }
        self.layout();
        self.status_message = "Results panel docked".to_owned();
    }

    /// Fits the docked list to the floating frame's client area.
    fn resize_float_results(&mut self) {
        let (Some(frame), Some(list)) = (self.float_frame, self.results_list) else {
            return;
        };
        let mut client = RECT::default();
        if unsafe { GetClientRect(frame, &mut client) }.is_err() {
            return;
        }
        move_control(list, 0, 0, client.right, client.bottom);
        self.fit_results_last_column(self.results_mode);
    }

    fn poll_job(&mut self) {
        let (events, finished) = match self.job.as_mut() {
            Some(job) => (job.drain(), job.is_finished()),
            None => return,
        };
        let mut changed = false;
        let mut done = finished;
        for event in events {
            match event {
                rnotepad_core::search::TaskEvent::Progress(done_bytes, total) => {
                    self.status_message = format!("Searching… {done_bytes}/{total} bytes");
                }
                rnotepad_core::search::TaskEvent::Hits(hits) => {
                    self.session.results.push_hits(&hits);
                    changed = true;
                }
                rnotepad_core::search::TaskEvent::Done => {
                    self.session.results.finish_newest();
                    self.status_message =
                        format!("{} matches", self.session.results.hit_count());
                    done = true;
                }
                rnotepad_core::search::TaskEvent::Failed(message) => {
                    self.session.results.finish_newest();
                    self.status_message = format!("Search failed: {message}");
                    done = true;
                }
            }
        }
        if changed {
            self.refresh_results_count();
            self.apply_search_highlights();
        }
        if done {
            self.refresh_results_count();
            self.job = None;
            if let Some(bar) = self.find.as_ref() {
                show_window(bar.cancel, false);
            }
            // The count updates keep the scroll offset, so the header that was
            // revealed when the search started is still in place; re-scrolling
            // here would only yank the view after the rows are final.
        }
        if changed || done {
            self.update_status();
        }
    }

    fn refresh_results_count(&mut self) {
        if let Some(list) = self.results_list {
            let len = self.visible_row_count();
            // Hits are appended while a search streams, so the item count grows
            // every poll.  Without LVSICF_NOSCROLL the control repositions its
            // scroll offset on each change, which makes the rows (and the group
            // header in particular) jump around while results arrive.
            unsafe {
                SendMessageW(
                    list,
                    LVM_SETITEMCOUNT,
                    Some(WPARAM(len)),
                    Some(LPARAM(LVSICF_NOSCROLL as isize)),
                );
            }
        }
        self.apply_result_selection();
    }

    /// Marks `hit` as the row the user is viewing.
    fn select_result_hit(&mut self, group: usize, hit: usize) {
        self.active_hit = Some((group, hit));
        self.apply_result_selection();
    }

    /// Forgets the viewed hit and clears the list selection.
    fn clear_result_selection(&mut self) {
        self.active_hit = None;
        self.apply_result_selection();
    }

    /// Mirrors [`App::active_hit`] into the results list.
    ///
    /// The owner-data list drops item state when its row count changes, so the
    /// selection is re-applied after every rebuild as well as after a click or
    /// a navigation command.  `LVS_SINGLESEL` makes a new selection replace
    /// the previous one, so only the "selection went away" case needs an
    /// explicit reset.
    fn apply_result_selection(&mut self) {
        let Some(list) = self.results_list else {
            return;
        };
        let target = match self.results_mode {
            ResultsMode::Hits => self
                .active_hit
                .and_then(|(group, hit)| self.session.results.row_of_hit(group, hit)),
            ResultsMode::Problems => None,
        };
        if target.is_none() && self.applied_row.is_none() {
            return;
        }
        if target.is_none() {
            if let Some(previous) = self.applied_row {
                let mut cleared = LVITEMW {
                    stateMask: RESULT_ITEM_SELECTED,
                    ..Default::default()
                };
                unsafe {
                    SendMessageW(
                        list,
                        LVM_SETITEMSTATE,
                        Some(WPARAM(previous)),
                        Some(LPARAM(&mut cleared as *mut LVITEMW as isize)),
                    );
                }
            }
        }
        if let Some(row) = target {
            let mut item = LVITEMW {
                state: RESULT_ITEM_SELECTED,
                stateMask: RESULT_ITEM_SELECTED,
                ..Default::default()
            };
            unsafe {
                SendMessageW(
                    list,
                    LVM_SETITEMSTATE,
                    Some(WPARAM(row)),
                    Some(LPARAM(&mut item as *mut LVITEMW as isize)),
                );
                if self.applied_row != Some(row) {
                    SendMessageW(list, LVM_ENSUREVISIBLE, Some(WPARAM(row)), Some(LPARAM(0)));
                }
            }
        }
        if target != self.applied_row {
            self.applied_row = target;
            self.repaint_results();
        }
    }

    /// `true` when `row` is the hit the user is currently viewing.
    fn is_active_result_row(&self, row: usize) -> bool {
        let Some((group, hit)) = self.active_hit else {
            return false;
        };
        matches!(
            self.session.results.row(row),
            Some(ResultRow::Hit {
                group: row_group,
                hit: row_hit,
            }) if row_group == group && row_hit == hit
        )
    }

    /// Scrolls the header of the newest group into view.
    ///
    /// Groups are appended below the existing rows, so without this the search
    /// that just started would sit below the visible part of the list.
    fn reveal_newest_group(&mut self) {
        let header_row = self.session.results.newest_header_row();
        let (Some(list), Some(row)) = (self.results_list, header_row) else {
            return;
        };
        // SAFETY: the message only scrolls this app's own list view.
        unsafe {
            SendMessageW(list, LVM_ENSUREVISIBLE, Some(WPARAM(row)), Some(LPARAM(0)));
        }
    }

    fn apply_search_highlights(&mut self) {
        let ranges: Vec<std::ops::Range<u64>> = self
            .session
            .results
            .active_hits()
            .iter()
            .map(|hit| hit.raw_offset..hit.raw_offset.saturating_add(u64::from(hit.match_len)))
            .collect();
        if let Some(data) = &self.text_data {
            data.borrow_mut().highlights = ranges.clone();
        }
        if let Some(view) = &self.hex {
            view.data().borrow_mut().highlights = ranges;
            view.invalidate();
        }
        if let Some(TextHandle::Scintilla(control)) = &self.text {
            let shared = self.session.doc.clone();
            if let Some(shared) = shared {
                let guard = shared
                    .read()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                let positions: Vec<(usize, usize)> = self
                    .session
                    .results
                    .active_hits()
                    .iter()
                    .take(MAX_SCI_HIGHLIGHTS)
                    .filter_map(|hit| {
                        let start = guard
                            .coord
                            .raw_to_utf8(RawByteOffset(hit.raw_offset))?;
                        let end = guard.coord.raw_to_utf8(RawByteOffset(
                            hit.raw_offset.saturating_add(u64::from(hit.match_len)),
                        ))?;
                        Some((start.0, end.0))
                    })
                    .collect();
                control.clear_highlights();
                control.highlight_ranges(&positions);
            }
        }
    }

    fn jump_to_next_hit(&mut self) {
        self.jump_to_hit(true);
    }

    fn jump_to_previous_hit(&mut self) {
        self.jump_to_hit(false);
    }

    /// Moves to the next or previous collected hit.
    ///
    /// `hit_cursor` points one past the hit being viewed, so stepping back two
    /// reaches the previous one; without a viewed hit, Previous starts at the
    /// last one.
    fn jump_to_hit(&mut self, forward: bool) {
        let target = {
            let hits = self.session.results.active_hits();
            let len = hits.len();
            if len == 0 {
                if self.session.results.hit_count() == 0 {
                    self.start_find_all();
                }
                return;
            }
            let index = if forward {
                self.hit_cursor % len
            } else {
                match self.active_hit {
                    Some((group, hit))
                        if Some(group) == self.session.results.newest_index() =>
                    {
                        (hit + len - 1) % len
                    }
                    _ => len - 1,
                }
            };
            self.hit_cursor = (index + 1) % len;
            hits.get(index).copied().map(|hit| (hit, index))
        };
        if let Some((hit, index)) = target {
            // Keep the list selection on the hit being viewed so Next / F3
            // always shows which row the text came from.
            if let Some(group) = self.session.results.newest_index() {
                self.select_result_hit(group, index);
            }
            self.navigate_to(&hit, true);
            // Next / F3 hands typing back to the pattern field, so the next
            // keystroke refines the search instead of editing the match.
            if self.find_bar_visible() {
                self.focus_search_input();
            }
        }
    }

    /// Moves the active view to one hit.
    ///
    /// `select_match` selects the whole match (Find Next, context-menu jumps,
    /// double-clicking a results row); when false the caret is parked at the
    /// hit start instead.
    fn navigate_to(&mut self, hit: &MatchHit, select_match: bool) {
        let Some(shared) = self.session.doc.clone() else {
            return;
        };
        let search_state = self.find_bar_visible();
        let guard = shared
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let line_no = hit.line_no;
        let length = u64::from(hit.match_len);
        let raw = hit.raw_offset;
        if matches!(self.session.layout, ViewLayout::TextAndResults)
            || matches!(self.session.layout, ViewLayout::Text)
        {
            if let Some(TextHandle::Scintilla(control)) = &self.text {
                let start = guard.coord.raw_to_utf8(RawByteOffset(raw));
                let end = guard
                    .coord
                    .raw_to_utf8(RawByteOffset(raw.saturating_add(length)));
                if let (Some(start), Some(end)) = (start, end) {
                    let stop = if select_match { end.0 } else { start.0 };
                    control.set_selection(start.0, stop);
                    // In search state the pattern field keeps focus so the
                    // next keystroke refines the search instead of editing.
                    if !search_state {
                        control.focus();
                    }
                } else {
                    control.scroll_to_line(line_no);
                }
            }
            if let Some(data) = &self.text_data {
                let mut view = data.borrow_mut();
                view.first_line = line_no.saturating_sub(3);
                view.sel = Some(raw..raw.saturating_add(length));
            }
        }
        if matches!(self.session.layout, ViewLayout::TextAndHex) {
            if let Some(TextHandle::Scintilla(control)) = &self.text {
                control.scroll_to_line(line_no);
            }
            if let Some(data) = &self.text_data {
                let mut view = data.borrow_mut();
                view.first_line = line_no.saturating_sub(3);
                view.sel = Some(raw..raw.saturating_add(length));
            }
        }
        if let Some(view) = &self.hex {
            let data = view.data();
            let mut state = data.borrow_mut();
            state.first_row = raw / HEX_BYTES_PER_ROW;
            state.sel = Some(raw..raw.saturating_add(length));
            drop(state);
            view.refresh_scroll();
            view.invalidate();
        }
        drop(guard);
        self.status_message = format!(
            "Ln {}, Col {} · 0x{:08X}",
            line_no.saturating_add(1),
            hit.col.saturating_add(1),
            raw
        );
        self.update_status();
    }

    /// Mirrors a selection made in one view into the other view.
    ///
    /// Text selections move the hex viewport; hex selections move the text
    /// selection or, for the self-drawn text view, its first visible line.
    fn on_view_sync(&mut self, tag: usize) {
        if self.syncing {
            return;
        }
        let selection = match tag {
            VIEW_TAG_TEXT => self
                .text_data
                .as_ref()
                .and_then(|data| data.try_borrow().ok().and_then(|view| view.sel.clone())),
            VIEW_TAG_HEX => self
                .hex
                .as_ref()
                .and_then(|view| view.data().try_borrow().ok().and_then(|state| state.sel.clone())),
            _ => None,
        };
        let Some(selection) = selection else {
            return;
        };
        let mapped = self
            .session
            .read(|doc| {
                let start = doc.coord.raw_to_utf8(RawByteOffset(selection.start))?;
                let end = doc.coord.raw_to_utf8(RawByteOffset(selection.end))?;
                let line = doc.line_index.line_of(RawByteOffset(selection.start));
                Some((start.0, end.0, line))
            })
            .flatten();
        let Some((start, end, line)) = mapped else {
            return;
        };
        if tag == VIEW_TAG_HEX {
            if let Some(TextHandle::Scintilla(control)) = &self.text {
                if control.selection() != (start, end) {
                    self.syncing = true;
                    control.set_selection(start, end);
                    self.syncing = false;
                }
                self.last_text_selection = Some((start, end));
            } else if let Some(TextHandle::Large(view)) = &self.text {
                if let Some(line) = line {
                    view.reveal_line(line);
                    view.refresh_scroll();
                    view.invalidate();
                }
            }
            return;
        }
        if let Some(hex) = &self.hex {
            let row = selection.start / HEX_BYTES_PER_ROW;
            {
                let data = hex.data();
                let mut state = data.borrow_mut();
                state.sel = Some(selection.clone());
            }
            hex.reveal_row(row);
            hex.refresh_scroll();
            hex.invalidate();
        }
    }

    /// Mirrors the Scintilla caret or selection into the hex view.
    fn sync_hex_from_text(&mut self) {
        if self.syncing {
            return;
        }
        let Some(hex) = &self.hex else {
            return;
        };
        let Some(TextHandle::Scintilla(control)) = &self.text else {
            return;
        };
        let (start, end) = control.selection();
        // `SCN_UPDATEUI` is also sent after a repaint that only scrolled the
        // text pane.  Without this check the hex viewport would jump to the
        // caret and the byte selection would be replaced.
        if self.last_text_selection == Some((start, end)) {
            return;
        }
        self.last_text_selection = Some((start, end));
        let (start, end) = if start == end {
            let caret = control.current_position();
            (caret, caret.saturating_add(1))
        } else {
            (start, end)
        };
        let mapped = self
            .session
            .read(|doc| {
                let start = doc.coord.utf8_to_raw(Utf8Pos(start))?;
                let end = doc.coord.utf8_to_raw(Utf8Pos(end))?;
                Some((start.0, end.0))
            })
            .flatten();
        let Some((start, end)) = mapped else {
            return;
        };
        if start >= end {
            return;
        }
        let row = start / HEX_BYTES_PER_ROW;
        {
            let data = hex.data();
            let mut state = data.borrow_mut();
            state.sel = Some(start..end);
        }
        hex.reveal_row(row);
        hex.refresh_scroll();
        hex.invalidate();
    }

    /// The find-bar edit control that owns keyboard focus, if any.
    ///
    /// Ctrl+C is a window-level accelerator, so the copy handler must consult
    /// the focused control instead of assuming the editor always owns keys.
    fn focused_find_edit(&self) -> Option<HWND> {
        let focus = unsafe { GetFocus() };
        let bar = self.find.as_ref()?;
        // Both combos forward focus to their embedded edit child.
        if focus == bar.input || focus == bar.edit {
            Some(bar.input)
        } else if focus == bar.replace_input || focus == bar.replace {
            Some(bar.replace_input)
        } else {
            None
        }
    }

    /// Copies the selection of the focused control.
    fn copy_selection(&mut self) {
        // The find fields are ordinary edit controls and copy their own
        // selection when the accelerator fires while they own focus.
        if let Some(edit) = self.focused_find_edit() {
            // SAFETY: the edit control is alive and handles WM_COPY itself.
            unsafe {
                let _ = SendMessageW(edit, WM_COPY, None, None);
            }
            return;
        }
        let focus = unsafe { GetFocus() };
        if let Some(hex) = &self.hex {
            if focus == hex.hwnd() {
                let selection = hex
                    .data()
                    .try_borrow()
                    .ok()
                    .and_then(|state| state.sel.clone());
                if let Some(selection) = selection {
                    let text = self.render_hex_selection(&selection);
                    self.set_clipboard(&text);
                }
                return;
            }
        }
        if let Some(TextHandle::Large(view)) = &self.text {
            if focus == view.hwnd() {
                let selection = self
                    .text_data
                    .as_ref()
                    .and_then(|data| data.try_borrow().ok().and_then(|state| state.sel.clone()));
                if let Some(selection) = selection {
                    let text = self.render_text_selection(&selection);
                    self.set_clipboard(&text);
                }
                return;
            }
        }
        if let Some(TextHandle::Scintilla(control)) = &self.text {
            let (start, end) = control.selection();
            if start >= end {
                // Never fail silently: an empty selection would otherwise look
                // like the clipboard shortcut did nothing.
                self.status_message = "Nothing selected to copy".to_owned();
                self.update_status();
                return;
            }
            // SAFETY: the control is alive and handles WM_COPY itself.
            unsafe {
                let _ = SendMessageW(control.hwnd(), WM_COPY, None, None);
            }
            self.status_message = "Copied selection".to_owned();
            self.update_status();
        }
    }

    fn render_hex_selection(&self, selection: &std::ops::Range<u64>) -> String {
        let bytes = self
            .session
            .read(|doc| {
                doc.raw
                    .slice(selection.start..selection.end)
                    .map(<[u8]>::to_vec)
            })
            .flatten()
            .unwrap_or_default();
        let mut text = String::with_capacity(bytes.len() * HEX_COPY_BYTES_PER_ITEM);
        for (index, byte) in bytes.iter().enumerate() {
            if index > 0 {
                text.push(' ');
            }
            text.push_str(&format!("{byte:02X}"));
        }
        text
    }

    fn render_text_selection(&self, selection: &std::ops::Range<u64>) -> String {
        let span = self
            .session
            .read(|doc| {
                doc.raw
                    .slice(selection.start..selection.end)
                    .map(|raw| (raw.to_vec(), doc.encoding.charset))
            })
            .flatten();
        let Some((raw, charset)) = span else {
            return String::new();
        };
        decode(&raw, charset, 0).text
    }

    fn set_clipboard(&mut self, text: &str) {
        match write_clipboard(text) {
            Ok(()) => {
                self.status_message = format!("Copied {} character(s)", text.chars().count());
            }
            Err(err) => {
                tracing::warn!(error = %err, "clipboard write failed");
                self.status_message = format!("Copy failed: {err}");
            }
        }
        self.update_status();
    }

    fn replace_one(&mut self) {
        if !self.editing {
            self.status_message = "Enable editing before replacing".to_owned();
            self.update_status();
            return;
        }
        let Some(pattern) = self.find_pattern() else {
            self.status_message = "Enter a search pattern".to_owned();
            self.update_status();
            return;
        };
        if self.find_expression_enabled() {
            self.status_message =
                "Replace is unavailable in expression mode; clear Expr to replace".to_owned();
            self.update_status();
            return;
        }
        let replacement = self.find_replacement();
        self.remember_replacement(&replacement);
        let case = self.find_case_sensitive();
        let whole_word = self.find_whole_word_enabled();
        let wrap = self.find_wrap_enabled();
        let Some(TextHandle::Scintilla(control)) = &self.text else {
            self.status_message = "Replace needs the Scintilla text view".to_owned();
            self.update_status();
            return;
        };
        let (start, end) = control.selection();
        // Replace the current match when the selection already is one; otherwise
        // advance to the next match, which matches Find Next semantics.  With
        // whole-word matching a selection may be a mere substring, so the
        // editor verifies the boundaries instead of comparing the texts.
        let target = if whole_word {
            control.find(&pattern, case, true, false, start, wrap)
        } else if start < end && text_matches(&control.text_range(start, end), &pattern, case) {
            Some((start, end))
        } else {
            control.find(&pattern, case, false, false, end, wrap)
        };
        let Some((start, end)) = target else {
            self.status_message = format!("No match for \"{pattern}\"");
            self.update_status();
            return;
        };
        control.set_selection(start, end);
        control.replace_selection(&replacement);
        control.focus();
        // Continue after the inserted text so a replacement that contains the
        // pattern cannot be matched again by the same click.  Selecting the next
        // hit mirrors Find Next, letting the user repeat Replace to walk through
        // the document.
        let resume_at = start.saturating_add(replacement.len());
        let next = control.find(&pattern, case, whole_word, false, resume_at, wrap);
        if let Some((next_start, next_end)) = next {
            control.set_selection(next_start, next_end);
        }
        // The editor borrow ends here, so the buffer can be marked dirty.
        self.mark_buffer_dirty();
        self.status_message = match next {
            Some((next_start, next_end)) => format!(
                "Replaced 1 occurrence at bytes {start}..{end}; next match at bytes {next_start}..{next_end}"
            ),
            None => format!("Replaced 1 occurrence at bytes {start}..{end}; no further match"),
        };
        self.update_status();
    }

    fn replace_all(&mut self) {
        if !self.editing {
            self.status_message = "Enable editing before replacing".to_owned();
            self.update_status();
            return;
        }
        let Some(pattern) = self.find_pattern() else {
            self.status_message = "Enter a search pattern".to_owned();
            self.update_status();
            return;
        };
        if self.find_expression_enabled() {
            self.status_message =
                "Replace is unavailable in expression mode; clear Expr to replace".to_owned();
            self.update_status();
            return;
        }
        let replacement = self.find_replacement();
        self.remember_replacement(&replacement);
        let case = self.find_case_sensitive();
        let whole_word = self.find_whole_word_enabled();
        let count = match &self.text {
            Some(TextHandle::Scintilla(control)) => {
                replace_all_literal(control, &pattern, &replacement, case, whole_word)
            }
            _ => 0,
        };
        if count > 0 {
            self.mark_buffer_dirty();
            self.status_message = format!("Replaced {count} occurrence(s)");
        } else {
            self.status_message = format!("No match for \"{pattern}\"");
        }
        self.update_status();
    }

    /// Reports external file changes without touching the document.
    ///
    /// Reloading is always an explicit user decision (`File > Reload`), so the
    /// timer only maintains the change indicator and a status hint.
    fn poll_watcher(&mut self) {
        let changed = match &self.watcher {
            Some(watcher) => watcher.take_change(),
            None => return,
        };
        if !changed {
            return;
        }
        // A burst of notifications for a file that already matches the loaded
        // revision must not rebuild the indicator on every timer tick.
        if !self.file_changed_on_disk() {
            self.clear_external_change();
            return;
        }
        let Some(state) = self.disk_state() else {
            return;
        };
        // One external save may deliver several notifications; only a new
        // revision updates the indicator and the hint.
        if self.external_change && self.reported_disk_state == Some(state) {
            return;
        }
        self.mark_external_change(state);
        self.status_message = EXTERNAL_CHANGE_HINT.to_owned();
        self.update_status();
    }

    /// Records that the disk copy is newer and shows the title indicator.
    fn mark_external_change(&mut self, state: DiskState) {
        self.reported_disk_state = Some(state);
        if !self.external_change {
            self.external_change = true;
            self.refresh_title();
        }
    }

    /// Drops the pending indicator and every recorded disk snapshot.
    fn clear_external_change(&mut self) {
        if !self.external_change && self.reported_disk_state.is_none() {
            return;
        }
        self.reset_external_change();
        self.refresh_title();
    }

    /// Clears the pending indicator without touching the window title, for
    /// callers that replace the whole document and refresh the title anyway.
    fn reset_external_change(&mut self) {
        self.external_change = false;
        self.reported_disk_state = None;
    }

    /// Current size and modification time of the backing file.
    fn disk_state(&self) -> Option<DiskState> {
        let path = self.session.read(|doc| doc.path.clone()).flatten()?;
        Some(match std::fs::metadata(&path) {
            Ok(metadata) => DiskState::Readable {
                size: metadata.len(),
                mtime: metadata.modified().ok(),
            },
            // A missing or unreadable file should reach the reload error path.
            Err(_) => DiskState::Unreadable,
        })
    }

    /// Explicit File > Reload command.
    ///
    /// Unsaved edits are confirmed first, so the command can never discard
    /// them silently; a document without a backing file has nothing to reload.
    fn reload_from_disk(&mut self) {
        let has_path = self
            .session
            .read(|doc| doc.path.is_some())
            .unwrap_or(false);
        if !has_path {
            self.status_message = "Nothing to reload: the document has no file on disk".to_owned();
            self.update_status();
            return;
        }
        if !self.confirm_transition() {
            return;
        }
        match self.reload_document() {
            Ok(()) => {
                self.clear_external_change();
                self.status_message = "Reloaded from disk".to_owned();
            }
            Err(err) => self.status_message = format!("Reload failed: {err}"),
        }
        self.update_status();
    }

    /// File > Open Containing Folder.
    ///
    /// Explorer is started with `/select` so the folder opens with the
    /// document highlighted.  A document that has never been saved has no
    /// folder, so the command reports that instead of silently doing nothing.
    fn open_containing_folder(&mut self) {
        let path = self.session.read(|doc| doc.path.clone()).flatten();
        let Some(path) = path else {
            self.status_message =
                "Nothing to reveal: the document has no file on disk".to_owned();
            self.update_status();
            return;
        };
        // `raw_arg` passes the switch and the path as one literal argument;
        // the path is quoted for Explorer's own command-line parser because it
        // may contain spaces.
        let mut argument = OsString::from("/select,\"");
        argument.push(path.as_os_str());
        argument.push("\"");
        match Command::new("explorer.exe").raw_arg(argument).spawn() {
            Ok(_) => self.status_message = "Opened containing folder".to_owned(),
            Err(err) => {
                tracing::error!(
                    path = %path.display(),
                    error = %err,
                    "opening the containing folder failed"
                );
                self.status_message = format!("Cannot open the containing folder: {err}");
            }
        }
        self.update_status();
    }

    /// Reloads the document from disk and refreshes the attached views.
    ///
    /// Returns a user-facing error description; the caller owns the status
    /// message because the reason for reloading differs (timer vs. command).
    fn reload_document(&mut self) -> Result<(), String> {
        self.cancel_search();
        let Some(shared) = self.session.doc.clone() else {
            return Err("No document".to_owned());
        };
        let previous = self
            .session
            .read(|doc| (doc.kind, doc.text_available))
            .unwrap_or((DocumentKind::LargeReadOnly, false));
        {
            let mut guard = shared
                .write()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            guard.reload().map_err(|err| err.to_string())?;
        }
        let current = self
            .session
            .read(|doc| (doc.kind, doc.text_available))
            .unwrap_or(previous);
        if current == previous {
            // Reloading a live log must not recreate the view; that flashes
            // the pane and drops the scroll position.
            self.refresh_text_view();
        } else {
            self.rebuild_text_view(&shared);
            self.attach_document(&shared);
            self.layout();
        }
        if let Some(view) = &self.hex {
            view.refresh_scroll();
            view.invalidate();
        }
        if self.follow_tail {
            self.scroll_large_to_end();
        }
        Ok(())
    }


    /// `true` when the file on disk differs from the opened revision.
    fn file_changed_on_disk(&self) -> bool {
        let Some(path) = self.session.read(|doc| doc.path.clone()).flatten() else {
            return true;
        };
        let (opened_size, opened_mtime) = self
            .session
            .read(|doc| (doc.opened_size, doc.opened_mtime))
            .unwrap_or((0, None));
        match std::fs::metadata(&path) {
            Ok(metadata) => {
                metadata.len() != opened_size || metadata.modified().ok() != opened_mtime
            }
            // A missing or unreadable file should reach the reload error path.
            Err(_) => true,
        }
    }

    /// Refreshes an existing text view after the document changed in place.
    fn refresh_text_view(&mut self) {
        match &self.text {
            Some(TextHandle::Large(view)) => {
                view.refresh_scroll();
                view.invalidate();
            }
            Some(TextHandle::Scintilla(control)) => {
                let text = self.session.read(|doc| doc.decoded_text()).flatten();
                if let Some(text) = text {
                    control.set_text(&text);
                    // Replacing the buffer marks the control modified; the
                    // reload just confirmed it matches the file again.
                    control.mark_saved();
                }
            }
            None => {}
        }
    }

    fn is_dirty(&self) -> bool {
        let doc_dirty = self.session.read(|doc| doc.dirty).unwrap_or(false);
        let buffer_dirty = match &self.text {
            Some(TextHandle::Scintilla(control)) => control.is_modified(),
            _ => false,
        };
        doc_dirty || buffer_dirty
    }

    /// Prompts to save unsaved changes before the document is replaced.
    ///
    /// Returns `true` when the caller may continue: nothing was dirty, the
    /// save succeeded, or the user chose to discard.  `false` means the user
    /// cancelled or the save failed, so the requested operation must be
    /// abandoned and the current document kept as-is.
    fn confirm_transition(&mut self) -> bool {
        if !self.session.has_document() || !self.is_dirty() {
            return true;
        }
        let name = self.document_name();
        let message = format!("Save changes to {name}?");
        self.activate_for_dialog();
        let answer = self.show_prompt(&message, "RNotepad", MB_YESNOCANCEL | MB_ICONWARNING);
        match answer {
            IDYES => matches!(self.save(None), SaveOutcome::Saved),
            IDNO => true,
            // Cancel keeps the document untouched and aborts the transition.
            _ => false,
        }
    }

    /// Confirms leaving the application.
    ///
    /// Only unsaved edits need a prompt: exiting without them leaves the disk
    /// copy untouched, so a newer disk revision is not a reason to interrupt
    /// the user.  When local edits do exist, a newer disk revision must be
    /// surfaced as well, because saving would otherwise overwrite it silently.
    fn confirm_exit(&mut self) -> bool {
        if !self.session.has_document() || !self.is_dirty() {
            return true;
        }
        let external = self.external_change_pending();
        if !external {
            return self.confirm_transition();
        }
        // A watcher notification may still be queued when the window closes,
        // so the title indicator is refreshed from the metadata comparison
        // before the user decides.
        if !self.external_change {
            if let Some(state) = self.disk_state() {
                self.mark_external_change(state);
            }
            self.status_message = EXTERNAL_CHANGE_HINT.to_owned();
            self.update_status();
        }
        self.confirm_exit_both()
    }

    /// `true` when the editable document has a newer revision on disk.
    fn external_change_pending(&self) -> bool {
        let editable = self
            .session
            .read(|doc| doc.kind.is_editable() && doc.path.is_some())
            .unwrap_or(false);
        editable && (self.external_change || self.file_changed_on_disk())
    }

    /// Exit prompt when both sides changed, so saving cannot overwrite the
    /// disk copy without the user knowing.
    fn confirm_exit_both(&mut self) -> bool {
        let name = self.document_name();
        let message = format!(
            "{name} has unsaved edits and has also changed on disk since it was opened.\n\n\
             Yes: save the editor contents and exit (overwrites the disk copy)\n\
             No: exit and discard the unsaved edits (the disk copy is kept)\n\
             Cancel: stay open (use File > Reload to load the disk copy)"
        );
        self.activate_for_dialog();
        let answer = self.show_prompt(
            &message,
            EXIT_CAPTION,
            MB_YESNOCANCEL | MB_ICONWARNING | MB_DEFBUTTON3,
        );
        match answer {
            // The prompt names the overwrite explicitly, so the save may pass
            // the external-change guard it would otherwise trip again.
            IDYES => matches!(self.save_with(None, true), SaveOutcome::Saved),
            IDNO => true,
            _ => false,
        }
    }

    /// Asks whether the editor contents may replace a newer disk copy.
    fn confirm_external_overwrite(&mut self) -> bool {
        let name = self.document_name();
        let message = format!(
            "{name} has changed on disk since it was opened.\n\n\
             Overwrite the disk file with the editor contents?"
        );
        self.activate_for_dialog();
        self.show_prompt(&message, EXTERNAL_CHANGE_CAPTION, MB_YESNO | MB_ICONWARNING) == IDYES
    }

    fn caret_state(&self) -> (Option<(u32, u32)>, Option<u64>, Option<u64>) {
        let Some(shared) = &self.session.doc else {
            return (None, None, None);
        };
        let guard = shared
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if guard.view == ViewMode::Hex {
            let first_row = self
                .hex
                .as_ref()
                .map(|view| view.data().borrow().first_row)
                .unwrap_or(0);
            let raw = first_row.saturating_mul(HEX_BYTES_PER_ROW);
            let position = guard
                .coord
                .raw_to_view(RawByteOffset(raw))
                .map(|view| (view.line.saturating_add(1), view.col.saturating_add(1)));
            return (position, None, Some(raw));
        }
        match &self.text {
            Some(TextHandle::Scintilla(control)) => {
                let position = control.current_position();
                let raw = guard.coord.utf8_to_raw(Utf8Pos(position));
                let (start, end) = control.selection();
                let selection = if start < end {
                    let start = guard.coord.utf8_to_raw(Utf8Pos(start));
                    let end = guard.coord.utf8_to_raw(Utf8Pos(end));
                    start.zip(end).map(|(start, end)| end.0.saturating_sub(start.0))
                } else {
                    None
                };
                let line_col = Some(control.line_column(position));
                (line_col, selection, raw.map(|raw| raw.0))
            }
            Some(TextHandle::Large(_)) => {
                let first_line = self
                    .text_data
                    .as_ref()
                    .map(|data| data.borrow().first_line)
                    .unwrap_or(0);
                let start = guard.line_index.line_start(first_line);
                let raw = start.map(|offset| offset.0);
                let line_col = start
                    .and_then(|offset| guard.coord.raw_to_view(offset))
                    .map(|view| (view.line.saturating_add(1), view.col.saturating_add(1)));
                (line_col, None, raw)
            }
            None => (None, None, None),
        }
    }

    fn compute_status_fields(&mut self) -> [String; STATUS_FIELD_COUNT] {
        let Some(shared) = &self.session.doc else {
            self.status_message.clear();
            return std::array::from_fn(|_| String::new());
        };
        let (position, selection, offset) = self.caret_state();
        let dirty = self.is_dirty();
        let view = if self.session.layout == ViewLayout::Hex {
            ViewMode::Hex
        } else {
            ViewMode::Text
        };
        let progress = if self.status_message.is_empty() {
            None
        } else {
            Some(self.status_message.clone())
        };
        let guard = shared
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let info = StatusInfo {
            doc: &guard,
            view,
            dirty,
            editing: self.editing,
            position,
            selection_bytes: selection,
            offset,
            progress,
            external_change: self.external_change,
        };
        let mut fields = statusbar::fields(&info);
        let results = &self.session.results;
        if results.hit_count() > 0 {
            let count = results.hit_count();
            let label = if results.has_running() {
                format!("{count} matches (searching…)")
            } else {
                format!("{count} matches")
            };
            fields[statusbar::FIELD_PROGRESS] = label;
        }
        fields
    }

    /// Greys out menu commands that the current document cannot run.
    ///
    /// Menu state is advisory; [`App::writable_text`] remains the authoritative
    /// check when a command actually runs.
    fn sync_command_state(&self) {
        let menu = unsafe { GetMenu(self.hwnd) };
        if menu.0.is_null() {
            return;
        }
        let has_doc = self.session.has_document();
        let has_path = self
            .session
            .read(|doc| doc.path.is_some())
            .unwrap_or(false);
        let (editable, text_available) = self
            .session
            .read(|doc| (doc.kind.is_editable(), doc.text_available))
            .unwrap_or((false, false));
        let writable = self.writable_text();
        let scintilla = matches!(self.text, Some(TextHandle::Scintilla(_)));
        let set = |id: u32, enabled: bool| {
            let flags = MF_BYCOMMAND | if enabled { MF_ENABLED } else { MF_GRAYED };
            // SAFETY: the menu belongs to this window and is live.
            unsafe {
                let _ = EnableMenuItem(menu, id, flags);
            }
        };

        set(ID_FILE_SAVE, editable);
        set(ID_FILE_SAVE_AS, editable);
        set(ID_FILE_RELOAD, has_path);
        set(ID_FILE_OPEN_FOLDER, has_path);
        set(ID_FILE_CLOSE, has_doc);
        set(ID_FILE_RECENT_PIN, has_path);
        set(ID_EDIT_UNDO, scintilla);
        set(ID_EDIT_REDO, scintilla);
        set(ID_EDIT_CUT, scintilla);
        set(ID_EDIT_COPY, scintilla);
        set(ID_EDIT_PASTE, scintilla);
        set(ID_EDIT_TOGGLE, has_doc);
        set(ID_VIEW_TEXT, has_doc && text_available);
        set(ID_VIEW_HEX, has_doc);
        set(ID_VIEW_SPLIT, has_doc && text_available);
        set(ID_VIEW_RESULTS, has_doc);
        set(ID_VIEW_FOLLOW_TAIL, has_doc && matches!(self.text, Some(TextHandle::Large(_))));
        set(ID_VIEW_RESULTS_FLOAT, has_doc);
        set(ID_VIEW_WORD_WRAP, scintilla);
        set(ID_FIND_CANCEL, self.job.is_some());
        set(ID_EOL_PRESERVE, has_doc);
        set(ID_EOL_CRLF, writable);
        set(ID_EOL_LF, writable);
        set(ID_EOL_CR, writable);
        set(ID_BOM_KEEP, writable);
        set(ID_BOM_ADD, writable);
        set(ID_BOM_STRIP, writable);
        set(ID_FORMAT_JSON, writable);
        set(ID_FORMAT_MINIFY, writable);
        set(ID_FORMAT_XML, writable);
        set(ID_FORMAT_XML_MINIFY, writable);
        for (id, _) in CHARSET_MENU_ITEMS {
            set(id, has_doc);
        }
        for (id, _) in CONVERT_MENU_ITEMS {
            set(id, writable);
        }
        for transform in TextTransform::ALL {
            set(text_tool_command(transform), writable);
        }
        for codec in Codec::ALL {
            for action in CodecAction::ALL {
                let enabled = match action {
                    CodecAction::Encode | CodecAction::Decode => writable,
                    CodecAction::Validate => scintilla,
                };
                set(codec_command(codec, action), enabled);
            }
        }

        let follow_flags = MF_BYCOMMAND
            | if self.follow_tail {
                MF_CHECKED
            } else {
                MF_UNCHECKED
            };
        let float_flags = MF_BYCOMMAND
            | if self.float_frame.is_some() {
                MF_CHECKED
            } else {
                MF_UNCHECKED
            };
        let wrap_flags = MF_BYCOMMAND
            | if self.word_wrap {
                MF_CHECKED
            } else {
                MF_UNCHECKED
            };
        let logging_flags = MF_BYCOMMAND
            | if crate::logging_enabled() {
                MF_CHECKED
            } else {
                MF_UNCHECKED
            };
        let editing_flags = MF_BYCOMMAND
            | if self.editing {
                MF_CHECKED
            } else {
                MF_UNCHECKED
            };
        let pin_flags = MF_BYCOMMAND
            | if self
                .document_path()
                .is_some_and(|path| self.recent.is_pinned(&path))
            {
                MF_CHECKED
            } else {
                MF_UNCHECKED
            };
        // Selecting the encoding and EOL menus marks the option in effect,
        // so the user does not have to infer it from the status bar.
        let (current_charset, current_eol) = self
            .session
            .read(|doc| (doc.encoding.charset, doc.eol.dominant))
            .unwrap_or((Charset::Utf8, EolKind::CrLf));
        // SAFETY: live menu owned by this window.
        unsafe {
            let _ = CheckMenuItem(menu, ID_VIEW_FOLLOW_TAIL, follow_flags.0);
            let _ = CheckMenuItem(menu, ID_VIEW_RESULTS_FLOAT, float_flags.0);
            let _ = CheckMenuItem(menu, ID_VIEW_WORD_WRAP, wrap_flags.0);
            let _ = CheckMenuItem(menu, ID_HELP_ENABLE_LOG, logging_flags.0);
            let _ = CheckMenuItem(menu, ID_EDIT_TOGGLE, editing_flags.0);
            let _ = CheckMenuItem(menu, ID_FILE_RECENT_PIN, pin_flags.0);
            for (id, _) in CHARSET_MENU_ITEMS {
                let checked = has_doc && charset_for(id) == Some(current_charset);
                let flags = MF_BYCOMMAND | if checked { MF_CHECKED } else { MF_UNCHECKED };
                let _ = CheckMenuItem(menu, id, flags.0);
            }
            for (id, kind, _) in EOL_MENU_ITEMS {
                let checked = has_doc && kind == current_eol;
                let flags = MF_BYCOMMAND | if checked { MF_CHECKED } else { MF_UNCHECKED };
                let _ = CheckMenuItem(menu, id, flags.0);
            }
        }
    }

    fn update_status(&mut self) {
        // Local edits start and stop without a document transition, so the
        // title marker must follow the change state on every refresh.
        let state = self.change_state();
        if state != self.change_state {
            self.change_state = state;
            self.refresh_title();
        }
        let fields = self.compute_status_fields();
        if self.status.is_some() {
            for (index, text) in fields.iter().enumerate() {
                if self.fields_snapshot[index] != *text {
                    self.set_status_part(index, text);
                }
            }
        }
        self.fields_snapshot = fields;
        self.sync_command_state();
    }

    fn paint_frame(&self) {
        unsafe {
            let _ = InvalidateRect(Some(self.hwnd), None, false);
        }
    }

    fn paint(&mut self) {
        // SAFETY: standard BeginPaint / EndPaint pairing.
        unsafe {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(self.hwnd, &mut ps);
            if !hdc.is_invalid() {
                let mut client = RECT::default();
                if GetClientRect(self.hwnd, &mut client).is_ok() {
                    let find_height = self.find_bar_height();
                    let body = RECT {
                        left: 0,
                        top: 0,
                        right: client.right,
                        bottom: (client.bottom - self.status_height() - find_height).max(0),
                    };
                    let body_brush = CreateSolidBrush(BODY_BACKGROUND);
                    FillRect(hdc, &body, body_brush);
                    let _ = DeleteObject(HGDIOBJ(body_brush.0));

                    // The divider sits in the gap the panes leave for it.
                    let divider = if self.session.has_document() {
                        let half = SPLIT_GAP / 2;
                        match self.session.layout {
                            ViewLayout::TextAndHex => {
                                let split = self.split_x(client.right);
                                Some(RECT {
                                    left: split - half,
                                    top: body.top,
                                    right: split + half,
                                    bottom: body.bottom,
                                })
                            }
                            ViewLayout::TextAndResults if self.float_frame.is_none() => {
                                let split = self.results_split_y(body.bottom);
                                Some(RECT {
                                    left: body.left,
                                    top: split - half,
                                    right: body.right,
                                    bottom: split + half,
                                })
                            }
                            _ => None,
                        }
                    } else {
                        None
                    };
                    if let Some(divider) = divider {
                        let split_brush = CreateSolidBrush(SPLITTER_COLOR);
                        FillRect(hdc, &divider, split_brush);
                        let _ = DeleteObject(HGDIOBJ(split_brush.0));
                    }

                    let find_brush = CreateSolidBrush(FIND_BAR_BACKGROUND);
                    if let Some(bar) = self.find.as_ref() {
                        if bar.visible {
                            let bar_rect = RECT {
                                left: 0,
                                top: body.bottom,
                                right: client.right,
                                bottom: (body.bottom + FIND_BAR_HEIGHT).min(client.bottom),
                            };
                            FillRect(hdc, &bar_rect, find_brush);
                            // The option frame sits below the check boxes in the
                            // z-order, so drawing it here keeps the controls on
                            // top and avoids a separate container window.
                            let options = find_options_rect(client.right, body.bottom);
                            let border = CreateSolidBrush(FIND_OPTIONS_BORDER);
                            FrameRect(hdc, &options, border);
                            let _ = DeleteObject(HGDIOBJ(border.0));
                        }
                    }
                    let _ = DeleteObject(HGDIOBJ(find_brush.0));
                }
                let _ = EndPaint(self.hwnd, &ps);
            }
        }
    }

    fn command(&mut self, id: u32) {
        match id {
            ID_FILE_NEW => self.new_document(),
            ID_FILE_OPEN => {
                if let Some(path) = self.choose_file(false, None) {
                    self.open_document(path);
                }
            }
            ID_FILE_SAVE => {
                self.save(None);
            }
            ID_FILE_SAVE_AS => self.save_as(),
            ID_FILE_RELOAD => self.reload_from_disk(),
            ID_FILE_OPEN_FOLDER => self.open_containing_folder(),
            ID_FILE_CLOSE => self.close_document(),
            ID_FILE_EXIT => unsafe {
                let _ = PostMessageW(Some(self.hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
            },
            ID_EDIT_UNDO => self.edit_command(rnotepad_win::sci_consts::SCI_UNDO),
            ID_EDIT_REDO => self.edit_command(rnotepad_win::sci_consts::SCI_REDO),
            ID_EDIT_CUT => self.edit_command(WM_CUT),
            ID_EDIT_COPY => self.copy_selection(),
            ID_EDIT_PASTE => self.edit_command(WM_PASTE),
            ID_EDIT_TOGGLE => self.toggle_editing(),
            ID_EDIT_FIND => self.open_find(),
            ID_EDIT_REPLACE => self.open_replace(),
            ID_EDIT_FIND_NEXT => self.find_next(),
            ID_EDIT_FIND_PREV => self.find_previous(),
            ID_EDIT_FIND_ALL => self.start_find_all(),
            ID_EDIT_SELECT_ALL => self.edit_command(rnotepad_win::sci_consts::SCI_SELECTALL),
            ID_EDIT_DELETE => self.edit_command(rnotepad_win::sci_consts::SCI_CLEAR),
            ID_EDIT_CONTEXT_MENU => self.show_editor_context_menu(),
            ID_VIEW_TEXT => self.set_layout(ViewLayout::Text),
            ID_VIEW_HEX => self.set_layout(ViewLayout::Hex),
            ID_VIEW_SPLIT => self.set_layout(ViewLayout::TextAndHex),
            ID_VIEW_RESULTS => self.set_layout(ViewLayout::TextAndResults),
            ID_VIEW_FOLLOW_TAIL => self.toggle_follow_tail(),
            ID_VIEW_RESULTS_FLOAT => self.toggle_results_float(),
            ID_VIEW_WORD_WRAP => self.toggle_word_wrap(),
            ID_VIEW_FONT_INCREASE => {
                self.set_font_points(self.font_points.saturating_add(FONT_STEP_POINTS));
            }
            ID_VIEW_FONT_DECREASE => {
                self.set_font_points(self.font_points.saturating_sub(FONT_STEP_POINTS));
            }
            ID_VIEW_FONT_RESET => self.set_font_points(DEFAULT_FONT_POINTS),
            ID_HELP_ENABLE_LOG => self.toggle_logging(),
            ID_EOL_LF => self.set_eol(EolKind::Lf),
            ID_EOL_CRLF => self.set_eol(EolKind::CrLf),
            ID_EOL_CR => self.set_eol(EolKind::Cr),
            ID_EOL_PRESERVE => self.set_eol_policy(EolWritePolicy::Preserve),
            ID_BOM_KEEP => self.set_bom(BomPolicy::Keep),
            ID_BOM_ADD => self.set_bom(BomPolicy::Add),
            ID_BOM_STRIP => self.set_bom(BomPolicy::Strip),
            ID_FORMAT_JSON => self.apply_format(&JsonFormatProvider, false),
            ID_FORMAT_MINIFY => self.apply_format(&JsonFormatProvider, true),
            ID_FORMAT_DIAGNOSTIC => self.validate_with(&JsonFormatProvider),
            ID_FORMAT_XML => self.apply_format(&XmlConfigProvider, false),
            ID_FORMAT_XML_MINIFY => self.apply_format(&XmlConfigProvider, true),
            ID_FORMAT_XML_DIAGNOSTIC => self.validate_with(&XmlConfigProvider),
            ID_HELP_USAGE => self.show_usage(),
            ID_HELP_ABOUT => {
                let text = format!(
                    "RNotepad {APP_VERSION}\n\n\
                     A fast, low-memory text and log viewer.\n\
                     Text view uses Scintilla {SCINTILLA_VERSION}; large files are memory mapped.\n\n\
                     Licensed under GPL-3.0-only.\n\
                     Scintilla is distributed under the HPND."
                );
                self.show_message(MB_ICONINFORMATION, "About RNotepad", &text);
            }
            ID_FIND_NEXT_BUTTON => self.find_next(),
            ID_FIND_PREV_BUTTON => self.find_previous(),
            ID_FIND_ALL_BUTTON => self.start_find_all(),
            ID_FIND_REPLACE_ONE => self.replace_one(),
            ID_FIND_REPLACE_BUTTON => self.replace_all(),
            ID_FIND_CLOSE => self.close_find_bar(),
            ID_FIND_CANCEL => self.cancel_search_from_ui(),
            ID_FILE_RECENT_PIN => self.toggle_pin_current(),
            other => {
                if (ID_FILE_RECENT_FIRST..=ID_FILE_RECENT_LAST).contains(&other) {
                    self.open_recent(other);
                } else if let Some(transform) = text_transform_for(other) {
                    self.apply_text_transform(transform);
                } else if let Some((codec, action)) = codec_action_for(other) {
                    self.apply_codec(codec, action);
                } else if let Some(charset) = charset_for(other) {
                    self.reinterpret(charset);
                } else if let Some(charset) = convert_charset_for(other) {
                    self.convert_to(charset);
                }
            }
        }
    }

    fn edit_command(&mut self, message: u32) {
        // Cut and paste must act on the control that owns focus; the find
        // fields are ordinary edit controls.  Scintilla-only messages such as
        // undo and redo keep going to the editor.
        if matches!(message, WM_CUT | WM_PASTE) {
            if let Some(edit) = self.focused_find_edit() {
                // SAFETY: the edit control is alive and handles these messages.
                unsafe {
                    let _ = SendMessageW(edit, message, None, None);
                }
                return;
            }
        }
        if let Some(TextHandle::Scintilla(control)) = &self.text {
            control.send(message, 0, 0);
        }
    }

    /// Dispatches one `WM_NOTIFY`.
    ///
    /// The return value carries the custom-draw decision back to the list view.
    fn on_notify(&mut self, lparam: LPARAM) -> LRESULT {
        let header = lparam.0 as *const NMHDR;
        if header.is_null() {
            return LRESULT(0);
        }
        // SAFETY: WM_NOTIFY always carries a valid NMHDR header.
        let header = unsafe { &*header };
        let scintilla = match &self.text {
            Some(TextHandle::Scintilla(control)) => Some(control.hwnd()),
            _ => None,
        };
        if let Some(scintilla) = scintilla {
            if header.hwndFrom == scintilla {
                match header.code {
                    SCN_CHARADDED_CODE => {
                        // Keep the indentation of the line above when the user
                        // presses Enter, matching config-file editing habits.
                        if self.editing && is_newline_char_added(lparam.0) {
                            if let Some(TextHandle::Scintilla(control)) = &self.text {
                                // A rectangular block holds one range per line;
                                // indenting only the main line would break the
                                // column being edited.
                                if control.selection_count() <= 1 {
                                    control.apply_previous_indent();
                                }
                            }
                        }
                        return LRESULT(0);
                    }
                    SCN_UPDATEUI_CODE => {
                        self.sync_hex_from_text();
                        return LRESULT(0);
                    }
                    SCN_ZOOM_CODE => {
                        self.apply_text_zoom();
                        return LRESULT(0);
                    }
                    _ => {}
                }
            }
        }
        if header.code == NM_CUSTOMDRAW && Some(header.hwndFrom) == self.results_list {
            return self.on_results_custom_draw(lparam);
        }
        if header.code == LVN_GETDISPINFOW {
            // SAFETY: the control sent LVN_GETDISPINFOW, which carries an
            // NMLVDISPINFOW structure.
            let info = lparam.0 as *mut NMLVDISPINFOW;
            if info.is_null() {
                return LRESULT(0);
            }
            let index = unsafe { (*info).item.iItem };
            let sub = unsafe { (*info).item.iSubItem };
            // Owner-data value handed back to notifications; the custom-draw
            // handler falls back to it when the control does not pass a row
            // index in dwItemSpec.
            unsafe {
                (*info).item.lParam = LPARAM(index as isize);
            }
            let row_index = usize::try_from(index).unwrap_or(usize::MAX);
            let text = match self.results_mode {
                ResultsMode::Hits => match self.session.results.row(row_index) {
                    // Group headers are styled by the custom-draw handler.  The
                    // control still asks for their text, and returning it here
                    // keeps the header readable even if custom drawing is not
                    // delivered for this control instance.
                    Some(ResultRow::Group { group }) => self
                        .session
                        .results
                        .group(group)
                        .map(|group| match sub {
                            0 => group_arrow(group).to_string(),
                            1 => String::new(),
                            _ => format!("{}  ({} matches)", group.query(), group.len()),
                        })
                        .unwrap_or_default(),
                    Some(ResultRow::Hit { group, hit }) if sub == 0 => self
                        .session
                        .results
                        .hit(group, hit)
                        .map(|hit| hit.line_no.saturating_add(1).to_string())
                        .unwrap_or_default(),
                    Some(ResultRow::Hit { group, hit }) if sub == 1 => self
                        .session
                        .results
                        .hit(group, hit)
                        .map(|hit| hit.col.saturating_add(1).to_string())
                        .unwrap_or_default(),
                    Some(ResultRow::Hit { .. }) => self.hit_preview_text(row_index),
                    None => String::new(),
                },
                ResultsMode::Problems => self
                    .problems
                    .get(row_index)
                    .map(|problem| match sub {
                        0 => format!("{}", problem.line_col.0),
                        1 => format!("{}", problem.line_col.1),
                        _ => match &problem.hint {
                            Some(hint) => format!("{} — {hint}", problem.message),
                            None => problem.message.clone(),
                        },
                    })
                    .unwrap_or_default(),
            };
            self.disp_text = to_wide(&text);
            let value = self.disp_text.as_mut_ptr();
            unsafe {
                (*info).item.pszText = PWSTR(value);
                (*info).item.cchTextMax = self.disp_text.len() as i32;
            }
        } else if header.code == LVN_ITEMACTIVATE {
            // SAFETY: the control sent LVN_ITEMACTIVATE with an NMLISTVIEW.
            let info = lparam.0 as *mut NMLISTVIEW;
            if info.is_null() {
                return LRESULT(0);
            }
            let index = unsafe { (*info).iItem };
            if let Ok(index) = usize::try_from(index) {
                match self.results_mode {
                    ResultsMode::Hits => {
                        // Group headers only toggle; hits open the match.
                        if let Some(ResultRow::Hit {
                            group: group_index,
                            hit: hit_index,
                        }) = self.session.results.row(index)
                        {
                            if let Some(hit) =
                                self.session.results.hit(group_index, hit_index).copied()
                            {
                                self.hit_cursor = hit_index.saturating_add(1);
                                self.select_result_hit(group_index, hit_index);
                                // A double-click returns focus to the text view
                                // and selects the whole match for editing.
                                self.navigate_to(&hit, true);
                            }
                        }
                    }
                    ResultsMode::Problems => {
                        if let Some(problem) = self.problems.get(index).cloned() {
                            self.navigate_to_problem(&problem);
                        }
                    }
                }
            }
        } else if header.code == NM_CLICK {
            // SAFETY: list views send NM_CLICK with an NMLISTVIEW-compatible
            // structure; clicking a group header folds or unfolds it.
            let info = lparam.0 as *mut NMLISTVIEW;
            if info.is_null() {
                return LRESULT(0);
            }
            if self.results_mode == ResultsMode::Hits {
                if let Ok(index) = usize::try_from(unsafe { (*info).iItem }) {
                    match self.session.results.row(index) {
                        Some(ResultRow::Group { group }) => {
                            self.session.results.toggle_group(group);
                            self.after_results_change();
                        }
                        // A single click marks the viewed hit without moving
                        // the caret; the double-click opens it.
                        Some(ResultRow::Hit { group, hit }) => {
                            self.select_result_hit(group, hit);
                        }
                        None => {}
                    }
                }
            }
        } else if header.code == NM_RCLICK {
            // SAFETY: list views send NM_RCLICK with an NMLISTVIEW-compatible
            // structure; the first fields match NMITEMACTIVATE.
            let info = lparam.0 as *mut NMLISTVIEW;
            if info.is_null() {
                return LRESULT(0);
            }
            if let Ok(index) = usize::try_from(unsafe { (*info).iItem }) {
                self.show_results_context_menu(Some(index));
            } else {
                // Right-clicking the empty area still offers the bulk commands.
                self.show_results_context_menu(None);
            }
        }
        LRESULT(0)
    }

    /// Paints collapsible group headers in the results list.
    ///
    /// A `LVS_OWNERDATA` report list cannot host native groups and has no
    /// per-row colour, so the header row is drawn here: the control is asked to
    /// skip its default drawing and the full row width is painted instead.
    fn on_results_custom_draw(&mut self, lparam: LPARAM) -> LRESULT {
        let info = lparam.0 as *mut NMLVCUSTOMDRAW;
        if info.is_null() {
            return LRESULT(CDRF_DODEFAULT as isize);
        }
        let stage = unsafe { (*info).nmcd.dwDrawStage };
        if stage == CDDS_PREPAINT {
            return LRESULT(CDRF_NOTIFYITEMDRAW as isize);
        }
        if stage != CDDS_ITEMPREPAINT || self.results_mode != ResultsMode::Hits {
            return LRESULT(CDRF_DODEFAULT as isize);
        }
        let mut row = unsafe { (*info).nmcd.dwItemSpec };
        let row_count = self.session.results.row_count();
        if row >= row_count {
            // An owner-data list view may pass the item lParam rather than the
            // index here; LVN_GETDISPINFO stores the index there so both
            // interpretations resolve to the same row.
            let param = unsafe { (*info).nmcd.lItemlParam.0 } as usize;
            if param < row_count {
                row = param;
            }
        }
        let Some(result_row) = self.session.results.row(row) else {
            return LRESULT(CDRF_DODEFAULT as isize);
        };
        let group = match result_row {
            ResultRow::Group { group } => group,
            ResultRow::Hit { .. } => {
                // Hits keep the default drawing, but the viewed one gets a
                // fixed background: the list usually does not own focus while
                // the search field does, so the inactive selection colour
                // alone would be hard to spot.
                if !self.is_active_result_row(row) {
                    return LRESULT(CDRF_DODEFAULT as isize);
                }
                unsafe {
                    (*info).clrText = COLORREF(GetSysColor(COLOR_BTNTEXT));
                    (*info).clrTextBk = ACTIVE_RESULT_BACKGROUND;
                }
                return LRESULT(CDRF_NEWFONT as isize);
            }
        };
        let Some(model_group) = self.session.results.group(group) else {
            return LRESULT(CDRF_DODEFAULT as isize);
        };
        let label = group_header_label(model_group);
        let font = self.results_header_font();
        let hdc = unsafe { (*info).nmcd.hdc };
        let client = self.results_client_rect();
        // The rectangle reported at the item stage is not reliably filled in
        // for report list views, so ask the control for the row bounds.
        let mut row_rect = self
            .results_row_rect(row)
            .unwrap_or(unsafe { (*info).nmcd.rc });
        if row_rect.right <= row_rect.left || row_rect.bottom <= row_rect.top {
            return LRESULT(CDRF_DODEFAULT as isize);
        }
        // Widen the header so it spans every column of the row.
        row_rect.left = client.left;
        row_rect.right = client.right;
        // SAFETY: `hdc` belongs to the control's paint cycle; the saved state
        // restores clip, font and colours afterwards.
        unsafe {
            let saved = SaveDC(hdc);
            let _ = SelectClipRgn(hdc, None);
            let _ =
                IntersectClipRect(hdc, client.left, client.top, client.right, client.bottom);
            let brush = CreateSolidBrush(COLORREF(GetSysColor(COLOR_BTNFACE)));
            FillRect(hdc, &row_rect, brush);
            let _ = DeleteObject(HGDIOBJ(brush.0));
            if let Some(font) = font {
                SelectObject(hdc, HGDIOBJ(font.0));
            }
            let _ = SetBkMode(hdc, TRANSPARENT);
            let _ = SetTextColor(hdc, COLORREF(GetSysColor(COLOR_BTNTEXT)));
            let mut text_rect = RECT {
                left: row_rect.left + RESULT_HEADER_INDENT,
                right: (row_rect.right - RESULT_HEADER_INDENT).max(row_rect.left),
                ..row_rect
            };
            let mut wide = to_wide(&label);
            let flags = DRAW_TEXT_FORMAT(
                DT_SINGLELINE.0
                    | DT_VCENTER.0
                    | DT_LEFT.0
                    | DT_NOPREFIX.0
                    | DT_END_ELLIPSIS.0,
            );
            DrawTextW(hdc, &mut wide, &mut text_rect, flags);
            let _ = RestoreDC(hdc, saved);
        }
        LRESULT(CDRF_SKIPDEFAULT as isize)
    }

    fn show_message(&mut self, icon: MESSAGEBOX_STYLE, caption: &str, text: &str) {
        self.activate_for_dialog();
        let _ = self.show_prompt(text, caption, MB_OK | icon);
    }

    /// Opens the usage guide in a read-only window.
    ///
    /// Reusing one window keeps the open document untouched and avoids
    /// stacking duplicate help frames; a second request raises the existing
    /// window instead of creating another one.
    fn show_usage(&mut self) {
        if let Some(window) = self.usage_window {
            if unsafe { IsWindow(Some(window)) }.as_bool() {
                unsafe {
                    if IsIconic(window).as_bool() {
                        let _ = ShowWindow(window, SW_RESTORE);
                    }
                    let _ = SetForegroundWindow(window);
                }
                return;
            }
            // The window disappeared without delivering its closed message.
            self.usage_window = None;
        }
        let instance = match unsafe { GetModuleHandleW(None) } {
            Ok(module) => module,
            Err(err) => {
                tracing::warn!(error = %err, "GetModuleHandleW failed for the usage window");
                self.status_message = format!("Quick Usage failed: {err}");
                self.update_status();
                return;
            }
        };
        let class = to_wide(USAGE_CLASS_NAME);
        let title = to_wide(USAGE_CAPTION);
        let style = WINDOW_STYLE(
            WS_POPUP.0 | WS_CAPTION.0 | WS_SYSMENU.0 | WS_THICKFRAME.0 | WS_VISIBLE.0,
        );
        // SAFETY: the class is registered once at startup; the owner keeps the
        // frame above the main window and off the taskbar.
        let created = unsafe {
            CreateWindowExW(
                WS_EX_TOOLWINDOW,
                PCWSTR(class.as_ptr()),
                PCWSTR(title.as_ptr()),
                style,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                USAGE_WINDOW_WIDTH,
                USAGE_WINDOW_HEIGHT,
                Some(self.hwnd),
                None,
                Some(HINSTANCE(instance.0)),
                None,
            )
        };
        match created {
            Ok(window) => self.usage_window = Some(window),
            Err(err) => {
                tracing::warn!(error = %err, "usage window creation failed");
                self.status_message = format!("Quick Usage failed: {err}");
                self.update_status();
            }
        }
    }

    fn shutdown(&mut self) {
        // Capture the final window placement and typography before the window
        // handle becomes invalid.
        self.persist_settings();
        self.cancel_search();
        unsafe {
            let _ = KillTimer(Some(self.hwnd), TIMER_REFRESH);
        }
        // Flush buffered records before the process exits.
        crate::shutdown_logging();
        self.watcher = None;
        self.text = None;
        self.text_data = None;
        self.hex = None;
        if let Some(window) = self.usage_window.take() {
            // Owned windows die with their owner, but destroying the help
            // frame here keeps the teardown order explicit.
            unsafe {
                let _ = DestroyWindow(window);
            }
        }
        if let Some(frame) = self.float_frame.take() {
            // The list is a child of the frame, so destroying the frame
            // releases both windows.
            unsafe {
                let _ = DestroyWindow(frame);
            }
            self.results_list = None;
            self.applied_row = None;
        }
        if let Some(list) = self.results_list.take() {
            unsafe {
                let _ = DestroyWindow(list);
            }
            self.applied_row = None;
        }
        if let Some(font) = self.status_font.take() {
            unsafe {
                let _ = DeleteObject(HGDIOBJ(font.0));
            }
        }
        if let Some(font) = self.results_header_font.take() {
            unsafe {
                let _ = DeleteObject(HGDIOBJ(font.0));
            }
        }
        // Icon handles live until the window is destroyed because the window
        // class still references them.
        self.session.close();
    }
}

/// Editable combo box with a drop list and a scrollbar for long histories.
const FIND_PATTERN_STYLE: WINDOW_STYLE = WINDOW_STYLE(
    WS_CHILD.0
        | WS_VISIBLE.0
        | WS_TABSTOP.0
        | WS_BORDER.0
        | WS_VSCROLL.0
        | CBS_DROPDOWN as u32
        | CBS_AUTOHSCROLL as u32,
);
const PUSH_BUTTON_STYLE: WINDOW_STYLE =
    WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | WS_TABSTOP.0 | BS_PUSHBUTTON as u32);
const CHECKBOX_STYLE: WINDOW_STYLE =
    WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | WS_TABSTOP.0 | BS_AUTOCHECKBOX as u32);
const LIST_VIEW_STYLE: WINDOW_STYLE =
    WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | WS_BORDER.0 | LVS_REPORT | LVS_OWNERDATA | LVS_SINGLESEL);

fn convert_charset_for(id: u32) -> Option<Charset> {
    match id {
        ID_CONVERT_UTF8 => Some(Charset::Utf8),
        ID_CONVERT_UTF16LE => Some(Charset::Utf16Le),
        ID_CONVERT_UTF16BE => Some(Charset::Utf16Be),
        ID_CONVERT_GBK => Some(Charset::Gbk),
        ID_CONVERT_GB18030 => Some(Charset::Gb18030),
        ID_CONVERT_BIG5 => Some(Charset::Big5),
        ID_CONVERT_SHIFT_JIS => Some(Charset::ShiftJis),
        ID_CONVERT_WINDOWS_1252 => Some(Charset::Windows1252),
        ID_CONVERT_LATIN1 => Some(Charset::Latin1),
        _ => None,
    }
}

fn charset_for(id: u32) -> Option<Charset> {
    match id {
        ID_ENC_UTF8 => Some(Charset::Utf8),
        ID_ENC_UTF16LE => Some(Charset::Utf16Le),
        ID_ENC_UTF16BE => Some(Charset::Utf16Be),
        ID_ENC_GBK => Some(Charset::Gbk),
        ID_ENC_GB18030 => Some(Charset::Gb18030),
        ID_ENC_BIG5 => Some(Charset::Big5),
        ID_ENC_SHIFT_JIS => Some(Charset::ShiftJis),
        ID_ENC_WINDOWS_1252 => Some(Charset::Windows1252),
        ID_ENC_LATIN1 => Some(Charset::Latin1),
        _ => None,
    }
}

fn text_matches(selected: &str, pattern: &str, case_sensitive: bool) -> bool {
    if case_sensitive {
        selected == pattern
    } else {
        selected.eq_ignore_ascii_case(pattern)
    }
}

fn replace_all_literal(
    control: &Scintilla,
    pattern: &str,
    replacement: &str,
    case_sensitive: bool,
    whole_word: bool,
) -> usize {
    let mut count = 0;
    let mut position = 0;
    while let Some((start, end)) =
        control.find(pattern, case_sensitive, whole_word, false, position, false)
    {
        control.set_selection(start, end);
        control.replace_selection(replacement);
        position = start.saturating_add(replacement.len());
        count += 1;
        if count >= MAX_REPLACEMENTS {
            break;
        }
    }
    count
}

fn describe_save_error(err: &SaveError) -> String {
    match err {
        SaveError::NotEditable => "The document is read-only".to_owned(),
        SaveError::HexView => "Switch to the Text view before saving".to_owned(),
        SaveError::NoPath => "The document has no target path".to_owned(),
        SaveError::ExternalModified => {
            "The file changed on disk; reopen it or save with a new name".to_owned()
        }
        SaveError::Unmappable { count } => {
            format!("{count} characters cannot be encoded with the current charset")
        }
        other => format!("{other}"),
    }
}

fn create_child(
    parent: HWND,
    class: PCWSTR,
    style: WINDOW_STYLE,
    id: u32,
) -> Result<HWND, String> {
    let instance = unsafe { GetModuleHandleW(None) }.map_err(|err| err.to_string())?;
    // SAFETY: the parent is live and the control id fits in the menu handle
    // slot used by child controls.
    unsafe {
        CreateWindowExW(
            Default::default(),
            class,
            w!(""),
            style,
            0,
            0,
            1,
            1,
            Some(parent),
            Some(HMENU(id as usize as *mut std::ffi::c_void)),
            Some(HINSTANCE(instance.0)),
            None,
        )
    }
    .map_err(|err| err.to_string())
}

/// Builds the preview shown in the Text column for one search hit.
///
/// `budget` is the number of characters whose glyphs fit in the column.  The
/// leading context takes a third of it, so the reader sees what precedes the
/// match, while the remainder keeps the match and its tail visible without a
/// horizontal scrollbar.  Only bytes around the hit are read, keeping
/// owner-data painting cheap even for very long lines.
fn line_preview(document: &Document, hit: &MatchHit, budget: usize) -> String {
    if document.id != hit.doc_id {
        return String::new();
    }
    let Some(line_range) = document.line_index.line_range(hit.line_no) else {
        return String::new();
    };
    let match_start = hit.raw_offset;
    if match_start < line_range.start || match_start > line_range.end {
        return String::new();
    }
    let match_end = match_start
        .saturating_add(u64::from(hit.match_len))
        .min(line_range.end);
    let prefix_start = document
        .coord
        .char_boundary(RawByteOffset(
            match_start.saturating_sub(RESULT_PREVIEW_PREFIX_BYTES),
        ))
        .0
        .max(line_range.start);
    let suffix_end = match_end
        .saturating_add(RESULT_PREVIEW_SUFFIX_BYTES)
        .min(line_range.end);

    let prefix = decode_span(document, prefix_start..match_start);
    let mut body = decode_span(document, match_start..suffix_end);
    if suffix_end < line_range.end {
        // A bounded window may end inside a character; drop the artifact.
        let len = body.trim_end_matches('\u{FFFD}').len();
        body.truncate(len);
    }
    let body = body.trim_end_matches(|ch| ch == '\r' || ch == '\n');

    let lead_target = (budget / RESULT_PREVIEW_LEAD_DIVISOR)
        .clamp(RESULT_PREVIEW_LEAD_MIN_CHARS, RESULT_PREVIEW_LEAD_MAX_CHARS);
    let lead_chars = lead_target.min(budget.saturating_sub(RESULT_PREVIEW_MATCH_RESERVE_CHARS));
    let prefix_chars = prefix.chars().count();
    let lead_taken = prefix_chars.min(lead_chars);
    let lead: String = prefix
        .chars()
        .skip(prefix_chars.saturating_sub(lead_taken))
        .collect();
    let available = budget.saturating_sub(lead_taken);
    let body_chars = body.chars().count();
    let taken: String = body.chars().take(available).collect();

    let mut preview = String::new();
    if prefix_start > line_range.start || prefix_chars > lead_taken {
        preview.push(RESULT_PREVIEW_ELLIPSIS);
    }
    preview.push_str(&lead);
    preview.push_str(&taken);
    if body_chars > available || suffix_end < line_range.end {
        preview.push(RESULT_PREVIEW_ELLIPSIS);
    }
    preview
}

/// Fold arrow shown in a group header.
fn group_arrow(group: &ResultGroup) -> char {
    if group.is_expanded() {
        RESULT_HEADER_EXPANDED_GLYPH
    } else {
        RESULT_HEADER_COLLAPSED_GLYPH
    }
}

/// Header text of one result group: fold arrow, pattern and hit count.
fn group_header_label(group: &ResultGroup) -> String {
    let glyph = group_arrow(group);
    let plural = if group.len() == 1 { "" } else { "es" };
    if group.is_complete() {
        format!("{glyph}  {}   ({} match{plural})", group.query(), group.len())
    } else {
        format!(
            "{glyph}  {}   ({} match{plural}, searching…)",
            group.query(),
            group.len()
        )
    }
}

/// Selects the list-view font into `hdc`.
///
/// Returns the replaced object so the caller can restore it before releasing
/// the device context.
///
/// # Safety
///
/// `hdc` must be a valid device context acquired from `GetDC`.
unsafe fn select_list_font(hdc: HDC, list: HWND) -> HGDIOBJ {
    let font = SendMessageW(list, WM_GETFONT, None, None);
    if font.0 != 0 {
        SelectObject(hdc, HGDIOBJ(font.0 as *mut core::ffi::c_void))
    } else {
        SelectObject(hdc, GetStockObject(DEFAULT_GUI_FONT))
    }
}

/// Pixel width of `text` in the list-view font.
///
/// Returns `0` when the width cannot be measured, which callers treat as
/// "fits" so a failed measurement never hides the text.
fn measure_list_text_width(list: HWND, text: &str) -> i32 {
    if text.is_empty() {
        return 0;
    }
    // SAFETY: `list` is a live window; the font and device context are
    // restored before the context is released.
    unsafe {
        let hdc = GetDC(Some(list));
        if hdc.is_invalid() {
            return 0;
        }
        let previous = select_list_font(hdc, list);
        let wide = to_wide(text);
        let mut extent = SIZE::default();
        let measured = GetTextExtentPoint32W(hdc, &wide, &mut extent).as_bool();
        if !previous.0.is_null() {
            SelectObject(hdc, previous);
        }
        ReleaseDC(Some(list), hdc);
        if measured {
            extent.cx
        } else {
            0
        }
    }
}

/// Average advance width of the list-view font, in physical pixels.
///
/// Returns `0` when the device context cannot be queried, so callers fall back
/// to a character budget instead of dividing by zero.
fn measure_list_char_width(list: HWND) -> i32 {
    let width = measure_list_text_width(list, RESULT_MEASURE_SAMPLE);
    if width <= 0 {
        return 0;
    }
    (width / RESULT_MEASURE_SAMPLE.chars().count().max(1) as i32).max(1)
}

/// Decodes a raw byte span with the document charset.
fn decode_span(document: &Document, range: std::ops::Range<u64>) -> String {
    document
        .raw
        .slice(range)
        .map(|bytes| decode(bytes, document.encoding.charset, 0).text)
        .unwrap_or_default()
}

/// Queues at most one results repaint when a display request is dropped.
///
/// Owner-data list views ask for cell text synchronously while painting.  A
/// paint started from inside [`with_app`] (focus changes on navigation) is
/// re-entrant, so the request is discarded and the control keeps the blank
/// cell.  Re-posting a paint request once per cycle lets the list ask again
/// outside the guard and restore the text.
fn request_results_repaint(hwnd: HWND, lparam: LPARAM) {
    let header = lparam.0 as *const NMHDR;
    if header.is_null() {
        return;
    }
    // SAFETY: the sender passes a live NMHDR for the duration of the message.
    if unsafe { (*header).code } != LVN_GETDISPINFOW {
        return;
    }
    if REPAINT_POSTED.with(Cell::get) {
        return;
    }
    REPAINT_POSTED.with(|flag| flag.set(true));
    // SAFETY: posting to the live top-level window satisfies the message loop.
    if unsafe { PostMessageW(Some(hwnd), WM_APP_RESULTS_REPAINT, WPARAM(0), LPARAM(0)) }.is_err() {
        // A failed post must not keep the flag latched.
        REPAINT_POSTED.with(|flag| flag.set(false));
    }
}

fn show_window(hwnd: HWND, visible: bool) {
    unsafe {
        let _ = ShowWindow(hwnd, if visible { SW_SHOW } else { SW_HIDE });
    }
}

fn move_control(hwnd: HWND, x: i32, y: i32, width: i32, height: i32) {
    unsafe {
        let _ = MoveWindow(hwnd, x, y, width.max(0), height.max(0), true);
    }
}

/// Bounds of the frame that groups the option check boxes.
///
/// The frame spans both find-bar rows and keeps the same right margin as the
/// controls; `paint` draws it so the four options read as one setting group.
fn find_options_rect(width: i32, bar_top: i32) -> RECT {
    let left = (width - FIND_ROW_GAP - FIND_OPTIONS_WIDTH).max(0);
    RECT {
        left,
        top: bar_top + FIND_OPTIONS_INSET,
        right: left + FIND_OPTIONS_WIDTH,
        bottom: bar_top + FIND_BAR_HEIGHT - FIND_OPTIONS_INSET,
    }
}

fn show_bar(bar: &FindBar, visible: bool) {
    for hwnd in [
        bar.edit,
        bar.replace,
        bar.next,
        bar.all,
        bar.replace_one,
        bar.replace_all,
        bar.case,
        bar.wrap,
        bar.whole_word,
        bar.expression,
        bar.close,
        bar.cancel,
    ] {
        show_window(hwnd, visible);
    }
}

/// Rebuilds an editable combo box from a history list.
///
/// `CB_RESETCONTENT` also empties the edit field of an editable combo, so the
/// text currently in the field is saved and restored; a search must never lose
/// what the user typed unless the user deletes it.  The caret and selection are
/// carried over for the same reason: rebuilding the list happens while a search
/// runs, and repositioning the caret there would move it on every new pattern.
fn fill_history_combo(combo: HWND, input: HWND, patterns: &[String]) {
    let current = read_edit(combo).unwrap_or_default();
    let selection = edit_selection(input);
    unsafe {
        let _ = SendMessageW(combo, CB_RESETCONTENT, None, None);
        for pattern in patterns.iter().take(SEARCH_HISTORY_LIMIT) {
            let wide = to_wide(pattern);
            let _ = SendMessageW(
                combo,
                CB_ADDSTRING,
                None,
                Some(LPARAM(wide.as_ptr() as isize)),
            );
        }
        if !current.is_empty() {
            // WM_SETTEXT fills the embedded edit without touching the list.
            let wide = to_wide(&current);
            let _ = SendMessageW(combo, WM_SETTEXT, None, Some(LPARAM(wide.as_ptr() as isize)));
            set_edit_selection(input, selection);
        }
    }
}

/// Reads the caret and selection of an edit control.
fn edit_selection(hwnd: HWND) -> (usize, usize) {
    let mut start: u32 = 0;
    let mut end: u32 = 0;
    // SAFETY: both out parameters are live stack variables.
    unsafe {
        let _ = SendMessageW(
            hwnd,
            EM_GETSEL,
            Some(WPARAM(&mut start as *mut u32 as usize)),
            Some(LPARAM(&mut end as *mut u32 as isize)),
        );
    }
    (start as usize, end as usize)
}

/// Applies a caret and selection to an edit control, clamped to its text.
fn set_edit_selection(hwnd: HWND, selection: (usize, usize)) {
    let length = usize::try_from(unsafe { GetWindowTextLengthW(hwnd) }).unwrap_or(0);
    let start = selection.0.min(length);
    let end = selection.1.min(length);
    // SAFETY: the edit control is alive and only reads the two positions.
    unsafe {
        let _ = SendMessageW(hwnd, EM_SETSEL, Some(WPARAM(start)), Some(LPARAM(end as isize)));
    }
}

fn read_edit(hwnd: HWND) -> Option<String> {
    let length = unsafe { GetWindowTextLengthW(hwnd) };
    if length <= 0 {
        return Some(String::new());
    }
    let mut buffer = vec![0u16; usize::try_from(length).ok()? + 1];
    let read = unsafe { GetWindowTextW(hwnd, &mut buffer) };
    buffer.truncate(usize::try_from(read).unwrap_or(0));
    Some(String::from_utf16_lossy(&buffer))
}

fn set_text(hwnd: HWND, text: &str) {
    unsafe {
        let _ = SetWindowTextW(hwnd, PCWSTR(to_wide(text).as_ptr()));
    }
}

/// Returns the edit control embedded in an editable combo box.
fn combo_edit_handle(combo: HWND) -> Option<HWND> {
    let mut info = COMBOBOXINFO {
        cbSize: u32::try_from(size_of::<COMBOBOXINFO>()).ok()?,
        ..Default::default()
    };
    let _ = unsafe { GetComboBoxInfo(combo, &mut info) };
    (!info.hwndItem.is_invalid()).then_some(info.hwndItem)
}

fn to_wide(text: &str) -> Vec<u16> {
    let mut wide: Vec<u16> = text.encode_utf16().collect();
    wide.push(0);
    wide
}

/// Replaces the clipboard contents with `text`.
///
/// The buffer is allocated with `GMEM_MOVEABLE` as required by the clipboard
/// API; the system takes ownership of the handle once `SetClipboardData`
/// succeeds, and it is freed when the call fails.
fn write_clipboard(text: &str) -> Result<(), String> {
    let wide = to_wide(text);
    let bytes = wide.len() * size_of::<u16>();
    // SAFETY: the clipboard and the global heap are process-wide resources.
    unsafe {
        let handle = GlobalAlloc(GMEM_MOVEABLE, bytes).map_err(|err| err.to_string())?;
        let pointer = GlobalLock(handle);
        if pointer.is_null() {
            let _ = GlobalFree(Some(handle));
            return Err("GlobalLock failed".to_owned());
        }
        std::ptr::copy_nonoverlapping(wide.as_ptr(), pointer as *mut u16, wide.len());
        let _ = GlobalUnlock(handle);
        if let Err(err) = OpenClipboard(None) {
            // Ownership never transferred, so the block must be released.
            let _ = GlobalFree(Some(handle));
            return Err(err.to_string());
        }
        if let Err(err) = EmptyClipboard() {
            let _ = CloseClipboard();
            let _ = GlobalFree(Some(handle));
            return Err(err.to_string());
        }
        let copied = SetClipboardData(u32::from(CF_UNICODETEXT.0), Some(HANDLE(handle.0)));
        let _ = CloseClipboard();
        if copied.is_err() {
            let _ = GlobalFree(Some(handle));
        }
        copied.map_err(|err| err.to_string())?;
    }
    Ok(())
}

/// Registers the tool window that hosts a floating results list.
fn register_float_class(instance: HINSTANCE) -> Result<(), String> {
    let class = to_wide(FLOAT_CLASS_NAME);
    // SAFETY: registered once per process with a valid wndproc.
    unsafe {
        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(float_frame_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: instance,
            hIcon: Default::default(),
            hCursor: LoadCursorW(None, IDC_ARROW).map_err(|err| err.to_string())?,
            hbrBackground: HBRUSH(GetStockObject(WHITE_BRUSH).0),
            lpszMenuName: w!(""),
            lpszClassName: PCWSTR(class.as_ptr()),
        };
        if RegisterClassW(&wc) == 0 {
            return Err("RegisterClassW(float frame) failed".to_owned());
        }
    }
    Ok(())
}

/// Frame procedure for the floating results panel.
///
/// Closing the frame asks the owner to dock the list again; resizing forwards
/// the client size so the list keeps filling the frame.
unsafe extern "system" fn float_frame_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_CLOSE => {
            if let Ok(owner) = unsafe { GetParent(hwnd) } {
                unsafe {
                    let _ = PostMessageW(
                        Some(owner),
                        WM_COMMAND,
                        WPARAM(ID_VIEW_RESULTS_FLOAT as usize),
                        LPARAM(0),
                    );
                }
            }
            LRESULT(0)
        }
        WM_SIZE => {
            if let Ok(owner) = unsafe { GetParent(hwnd) } {
                unsafe {
                    let _ = PostMessageW(Some(owner), WM_APP_FLOAT_RESIZE, WPARAM(0), LPARAM(0));
                }
            }
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, message, wparam, lparam) },
    }
}

/// Registers the read-only window used by Help > Quick Usage.
fn register_usage_class(instance: HINSTANCE) -> Result<(), String> {
    let class = to_wide(USAGE_CLASS_NAME);
    // SAFETY: the class is registered once per process with a valid wndproc.
    unsafe {
        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(usage_window_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: instance,
            hIcon: Default::default(),
            hCursor: LoadCursorW(None, IDC_ARROW).map_err(|err| err.to_string())?,
            hbrBackground: HBRUSH(GetStockObject(WHITE_BRUSH).0),
            lpszMenuName: w!(""),
            lpszClassName: PCWSTR(class.as_ptr()),
        };
        if RegisterClassW(&wc) == 0 {
            return Err("RegisterClassW(usage window) failed".to_owned());
        }
    }
    Ok(())
}

/// Creates the monospaced font used by the usage text.
fn usage_font(dpi: u32) -> Option<HFONT> {
    let height = -((USAGE_FONT_POINTS * dpi as i32) / POINTS_PER_INCH).max(1);
    let face = to_wide(USAGE_FONT_FACE);
    // SAFETY: CreateFontW only reads the face string, which outlives the call.
    let font = unsafe {
        CreateFontW(
            height,
            0,
            0,
            0,
            FW_NORMAL.0 as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            CLEARTYPE_QUALITY,
            (FIXED_PITCH.0 as u32) | (FF_MODERN.0 as u32),
            PCWSTR(face.as_ptr()),
        )
    };
    if font.is_invalid() {
        tracing::warn!("CreateFontW returned an invalid HFONT for the usage window");
        return None;
    }
    Some(font)
}

/// Fits the read-only text to the usage window's client area.
fn layout_usage_text(window: HWND) {
    let Ok(edit) = (unsafe { GetDlgItem(Some(window), USAGE_EDIT_ID as i32) }) else {
        return;
    };
    let mut client = RECT::default();
    if unsafe { GetClientRect(window, &mut client) }.is_err() {
        return;
    }
    let width = client.right - USAGE_TEXT_MARGIN * 2;
    let height = client.bottom - USAGE_TEXT_MARGIN * 2;
    move_control(edit, USAGE_TEXT_MARGIN, USAGE_TEXT_MARGIN, width, height);
}

/// Window procedure of the read-only usage window.
///
/// The text is an ordinary multiline edit control, so scrolling, wrapping,
/// selection and Ctrl+C work without custom painting.
unsafe extern "system" fn usage_window_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_CREATE => {
            let dpi = unsafe { GetDpiForWindow(hwnd) };
            let style = WINDOW_STYLE(
                WS_CHILD.0
                    | WS_VISIBLE.0
                    | WS_VSCROLL.0
                    | ES_MULTILINE as u32
                    | ES_READONLY as u32
                    | ES_AUTOVSCROLL as u32,
            );
            let edit = match create_child(hwnd, w!("EDIT"), style, USAGE_EDIT_ID) {
                Ok(edit) => edit,
                Err(err) => {
                    tracing::error!(error = %err, "usage text creation failed");
                    return LRESULT(-1);
                }
            };
            if let Some(font) = usage_font(dpi) {
                // The window owns the font and deletes it in WM_NCDESTROY.
                unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, font.0 as isize) };
                unsafe {
                    let _ = SendMessageW(
                        edit,
                        WM_SETFONT,
                        Some(WPARAM(font.0 as usize)),
                        Some(LPARAM(1)),
                    );
                }
            }
            let text = usage_text();
            unsafe {
                let _ = SetWindowTextW(edit, PCWSTR(to_wide(&text).as_ptr()));
            }
            layout_usage_text(hwnd);
            unsafe {
                let _ = SetFocus(Some(edit));
            }
            LRESULT(0)
        }
        WM_SIZE => {
            layout_usage_text(hwnd);
            LRESULT(0)
        }
        WM_CLOSE => {
            unsafe {
                let _ = DestroyWindow(hwnd);
            }
            LRESULT(0)
        }
        WM_NCDESTROY => {
            let font = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) };
            if font != 0 {
                unsafe {
                    SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                    let _ = DeleteObject(HGDIOBJ(font as *mut std::ffi::c_void));
                }
            }
            if let Ok(owner) = unsafe { GetParent(hwnd) } {
                unsafe {
                    let _ = PostMessageW(Some(owner), WM_APP_USAGE_CLOSED, WPARAM(0), LPARAM(0));
                }
            }
            unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
        }
        _ => unsafe { DefWindowProcW(hwnd, message, wparam, lparam) },
    }
}

fn register_class(instance: HINSTANCE, icons: Option<&WindowIcons>) -> Result<(), String> {
    let large = icons.map(|icons| icons.large()).unwrap_or_default();
    let small = icons.map(|icons| icons.small()).unwrap_or_default();
    // The class name is shared with the launch hand-off lookup, so it lives in
    // one constant instead of being repeated at the call sites.
    let class_name = to_wide(MAIN_CLASS_NAME);
    // SAFETY: the class is registered once per process with a valid wndproc.
    unsafe {
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(wndproc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: instance,
            hIcon: large,
            hCursor: LoadCursorW(None, IDC_ARROW).map_err(|err| err.to_string())?,
            hbrBackground: HBRUSH(GetStockObject(WHITE_BRUSH).0),
            lpszMenuName: w!(""),
            lpszClassName: PCWSTR(class_name.as_ptr()),
            hIconSm: small,
        };
        if RegisterClassExW(&wc) == 0 {
            return Err("RegisterClassExW failed".to_owned());
        }
    }
    Ok(())
}

fn build_menu(recent: &RecentFiles) -> Result<HMENU, String> {
    // SAFETY: menu handles are created and owned by this window.
    unsafe {
        let menu = CreateMenu().map_err(|err| err.to_string())?;
        let file = CreatePopupMenu().map_err(|err| err.to_string())?;
        append(file, MF_STRING, ID_FILE_NEW, "New\tCtrl+N");
        append(file, MF_STRING, ID_FILE_OPEN, "Open...\tCtrl+O");
        append(file, MF_SEPARATOR, 0, "");
        let recent_menu = CreatePopupMenu().map_err(|err| err.to_string())?;
        let entries = recent.menu_entries();
        if entries.is_empty() {
            append(recent_menu, MF_STRING | MF_GRAYED, 0, "(no recent files)");
        } else {
            for (index, entry) in entries.iter().take(RECENT_LIMIT).enumerate() {
                let label = format!("{}. {}", index + 1, entry.path.display());
                let id = ID_FILE_RECENT_FIRST + index as u32;
                let flags = if entry.pinned {
                    MF_STRING | MF_CHECKED
                } else {
                    MF_STRING
                };
                append(recent_menu, flags, id, &label);
            }
        }
        menu_popup(file, recent_menu, "Recent Files");
        append(file, MF_STRING, ID_FILE_RECENT_PIN, "Pin Current File to Taskbar List");
        append(file, MF_SEPARATOR, 0, "");
        append(file, MF_STRING, ID_FILE_SAVE, "Save\tCtrl+S");
        append(file, MF_STRING, ID_FILE_SAVE_AS, "Save As...");
        append(file, MF_STRING, ID_FILE_RELOAD, "Reload\tCtrl+R");
        append(file, MF_STRING, ID_FILE_OPEN_FOLDER, "Open Containing Folder");
        append(file, MF_SEPARATOR, 0, "");
        append(file, MF_STRING, ID_FILE_CLOSE, "Close");
        append(file, MF_SEPARATOR, 0, "");
        append(file, MF_STRING, ID_FILE_EXIT, "Exit");
        menu_popup(menu, file, "File");

        let edit = CreatePopupMenu().map_err(|err| err.to_string())?;
        append(edit, MF_STRING, ID_EDIT_UNDO, "Undo\tCtrl+Z");
        append(edit, MF_STRING, ID_EDIT_REDO, "Redo\tCtrl+Y");
        append(edit, MF_SEPARATOR, 0, "");
        append(edit, MF_STRING, ID_EDIT_CUT, "Cut\tCtrl+X");
        append(edit, MF_STRING, ID_EDIT_COPY, "Copy\tCtrl+C");
        append(edit, MF_STRING, ID_EDIT_PASTE, "Paste\tCtrl+V");
        append(edit, MF_SEPARATOR, 0, "");
        append(edit, MF_STRING, ID_EDIT_TOGGLE, "Enable Editing");
        append(edit, MF_SEPARATOR, 0, "");
        append(edit, MF_STRING, ID_EDIT_FIND, "Find\tCtrl+F");
        append(edit, MF_STRING, ID_EDIT_REPLACE, "Replace\tCtrl+H");
        append(edit, MF_STRING, ID_EDIT_FIND_NEXT, "Find Next\tF3");
        append(edit, MF_STRING, ID_EDIT_FIND_PREV, "Find Previous\tShift+F3");
        append(edit, MF_STRING, ID_EDIT_FIND_ALL, "Find All");
        append(edit, MF_STRING, ID_FIND_CANCEL, "Cancel Search");
        menu_popup(menu, edit, "Edit");

        let view = CreatePopupMenu().map_err(|err| err.to_string())?;
        append(view, MF_STRING, ID_VIEW_TEXT, "Text");
        append(view, MF_STRING, ID_VIEW_HEX, "Hex");
        append(view, MF_STRING, ID_VIEW_SPLIT, "Text + Hex");
        append(view, MF_STRING, ID_VIEW_RESULTS, "Text + Results");
        append(view, MF_SEPARATOR, 0, "");
        append(view, MF_STRING, ID_VIEW_WORD_WRAP, "Word Wrap");
        append(view, MF_SEPARATOR, 0, "");
        append(view, MF_STRING, ID_VIEW_FONT_INCREASE, "Increase Font Size");
        append(view, MF_STRING, ID_VIEW_FONT_DECREASE, "Decrease Font Size");
        append(view, MF_STRING, ID_VIEW_FONT_RESET, "Reset Font Size");
        append(view, MF_SEPARATOR, 0, "");
        append(view, MF_STRING, ID_VIEW_FOLLOW_TAIL, "Follow Tail");
        append(view, MF_STRING, ID_VIEW_RESULTS_FLOAT, "Float Results Panel");
        menu_popup(menu, view, "View");

        let Some(tools) = build_text_tools_menu() else {
            return Err("Tools menu unavailable".to_owned());
        };
        menu_popup(menu, tools, "Tools");

        let encoding = CreatePopupMenu().map_err(|err| err.to_string())?;
        for (id, label) in CHARSET_MENU_ITEMS {
            append(encoding, MF_STRING, id, label);
        }
        append(encoding, MF_SEPARATOR, 0, "");
        append(encoding, MF_STRING, ID_BOM_KEEP, "Keep BOM");
        append(encoding, MF_STRING, ID_BOM_ADD, "Add BOM");
        append(encoding, MF_STRING, ID_BOM_STRIP, "Strip BOM");
        menu_popup(menu, encoding, "Encoding");

        let eol = CreatePopupMenu().map_err(|err| err.to_string())?;
        for (id, _, label) in EOL_MENU_ITEMS {
            append(eol, MF_STRING, id, label);
        }
        menu_popup(menu, eol, "EOL");

        let config = CreatePopupMenu().map_err(|err| err.to_string())?;
        append(config, MF_STRING, ID_FORMAT_JSON, "Format JSON Config");
        append(config, MF_STRING, ID_FORMAT_MINIFY, "Minify JSON Config");
        append(config, MF_STRING, ID_FORMAT_DIAGNOSTIC, "Validate JSON Config");
        append(config, MF_SEPARATOR, 0, "");
        append(config, MF_STRING, ID_FORMAT_XML, "Format XML Config");
        append(config, MF_STRING, ID_FORMAT_XML_MINIFY, "Minify XML Config");
        append(
            config,
            MF_STRING,
            ID_FORMAT_XML_DIAGNOSTIC,
            "Validate XML Config",
        );
        menu_popup(menu, config, "Format");

        let codec_menu = CreatePopupMenu().map_err(|err| err.to_string())?;
        for (index, codec) in Codec::ALL.into_iter().enumerate() {
            if index > 0 {
                append(codec_menu, MF_SEPARATOR, 0, "");
            }
            for action in CodecAction::ALL {
                append(
                    codec_menu,
                    MF_STRING,
                    codec_command(codec, action),
                    codec.label(action),
                );
            }
        }
        menu_popup(menu, codec_menu, "Codec");

        let help = CreatePopupMenu().map_err(|err| err.to_string())?;
        append(help, MF_STRING, ID_HELP_ENABLE_LOG, "Enable Logging");
        append(help, MF_SEPARATOR, 0, "");
        append(help, MF_STRING, ID_HELP_USAGE, "Quick Usage");
        append(help, MF_STRING, ID_HELP_ABOUT, "About RNotepad");
        menu_popup(menu, help, "Help");
        Ok(menu)
    }
}

/// Creates a popup menu, returning `None` when the system refuses.
fn create_menu_or_report() -> Option<HMENU> {
    match unsafe { CreatePopupMenu() } {
        Ok(menu) => Some(menu),
        Err(err) => {
            tracing::warn!(error = %err, "CreatePopupMenu failed");
            None
        }
    }
}

/// Creates the top-level Tools menu holding every text transform.
fn build_text_tools_menu() -> Option<HMENU> {
    let menu = create_menu_or_report()?;
    for transform in TextTransform::ALL {
        unsafe {
            append(menu, MF_STRING, text_tool_command(transform), transform.label());
        }
    }
    Some(menu)
}

/// Text Tools entry for a command id, if the id belongs to that menu.
fn text_transform_for(command: u32) -> Option<TextTransform> {
    TextTransform::ALL
        .into_iter()
        .find(|transform| text_tool_command(*transform) == command)
}

unsafe fn append(menu: HMENU, flags: MENU_ITEM_FLAGS, id: u32, text: &str) {
    let wide = to_wide(text);
    let _ = unsafe { AppendMenuW(menu, flags, id as usize, PCWSTR(wide.as_ptr())) };
}

/// Enables or greys out one menu entry by command id.
fn set_menu_enabled(menu: HMENU, id: u32, enabled: bool) {
    let flags = MF_BYCOMMAND | if enabled { MF_ENABLED } else { MF_GRAYED };
    // SAFETY: the menu handle is alive until track_menu destroys it.
    let _ = unsafe { EnableMenuItem(menu, id, flags) };
}

/// Routes editor right-clicks to the app-owned context menu.
///
/// Scintilla would otherwise show its built-in popup, which cannot host
/// application commands such as JSON formatting.
unsafe extern "system" fn editor_context_proc(
    hwnd: HWND,
    message: u32,
    _wparam: WPARAM,
    _lparam: LPARAM,
    _subclass: usize,
    _refdata: usize,
) -> LRESULT {
    if message == WM_CONTEXTMENU {
        let root = unsafe { GetAncestor(hwnd, GA_ROOT) };
        if !root.is_invalid() {
            unsafe {
                let _ = PostMessageW(
                    Some(root),
                    WM_COMMAND,
                    WPARAM(ID_EDIT_CONTEXT_MENU as usize),
                    LPARAM(0),
                );
            }
            return LRESULT(0);
        }
    }
    // SAFETY: forwarding to the original window procedure.
    unsafe { DefSubclassProc(hwnd, message, _wparam, _lparam) }
}

unsafe fn menu_popup(parent: HMENU, popup: HMENU, title: &str) {
    let wide = to_wide(title);
    let _ = unsafe {
        AppendMenuW(
            parent,
            MF_POPUP,
            popup.0 as usize,
            PCWSTR(wide.as_ptr()),
        )
    };
}

fn pick_file(hwnd: HWND, save: bool, initial: Option<&Path>) -> Option<PathBuf> {
    let mut buffer = vec![0u16; FILE_BUFFER_LEN];
    if let Some(path) = initial {
        if let Some(name) = path.file_name() {
            let wide = to_wide(&name.to_string_lossy());
            let length = wide.len().min(buffer.len());
            buffer[..length].copy_from_slice(&wide[..length]);
        }
    }
    let filter = to_wide(FILE_FILTER);
    let title = to_wide(if save { SAVE_TITLE } else { OPEN_TITLE });
    // Save As appends this extension when the typed name has none, reusing the
    // extension of the file being edited whenever possible.
    let default_ext = to_wide(if save {
        initial
            .and_then(Path::extension)
            .and_then(|ext| ext.to_str())
            .unwrap_or(SAVE_DEFAULT_EXTENSION)
    } else {
        ""
    });
    let directory = initial
        .and_then(Path::parent)
        .map(|path| to_wide(&path.to_string_lossy()));
    // OFN_NOCHANGEDIR keeps the process working directory stable, which
    // matters for relative paths used elsewhere in the process.
    let mut flags = OFN_EXPLORER | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR;
    flags = if save {
        flags | OFN_OVERWRITEPROMPT
    } else {
        flags | OFN_FILEMUSTEXIST
    };
    let mut options = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: hwnd,
        lpstrFilter: PCWSTR(filter.as_ptr()),
        lpstrFile: PWSTR(buffer.as_mut_ptr()),
        nMaxFile: buffer.len() as u32,
        lpstrInitialDir: directory
            .as_ref()
            .map_or(PCWSTR::null(), |wide| PCWSTR(wide.as_ptr())),
        lpstrTitle: PCWSTR(title.as_ptr()),
        lpstrDefExt: if save {
            PCWSTR(default_ext.as_ptr())
        } else {
            PCWSTR::null()
        },
        Flags: flags,
        ..Default::default()
    };
    let accepted = unsafe {
        if save {
            GetSaveFileNameW(&mut options)
        } else {
            GetOpenFileNameW(&mut options)
        }
    };
    if !accepted.as_bool() {
        return None;
    }
    let end = buffer
        .iter()
        .position(|value| *value == 0)
        .unwrap_or(buffer.len());
    if end == 0 {
        return None;
    }
    Some(PathBuf::from(OsString::from_wide(&buffer[..end])))
}

unsafe extern "system" fn find_edit_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _subclass: usize,
    refdata: usize,
) -> LRESULT {
    let replacement_field = _subclass == SUBCLASS_REPLACE_EDIT;
    // A combo box selects its whole text when the embedded edit is
    // double-clicked; replaying that click as a single one only moves the
    // caret, so a double-click never replaces the pattern by accident.  The
    // replacement field keeps the real double-click so a word can still be
    // picked out with the mouse after a single click selected everything.
    if message == WM_LBUTTONDBLCLK {
        let forwarded = if replacement_field {
            WM_LBUTTONDBLCLK
        } else {
            WM_LBUTTONDOWN
        };
        // SAFETY: forwarding to the original window procedure.
        return unsafe { DefSubclassProc(hwnd, forwarded, wparam, lparam) };
    }
    // Ctrl+A arrives as a control character, which a plain edit ignores.
    if message == WM_CHAR && wparam.0 == CHAR_CTRL_A {
        // SAFETY: `hwnd` is the live edit control being subclassed.
        unsafe {
            let _ = SendMessageW(hwnd, EM_SETSEL, Some(WPARAM(0)), Some(LPARAM(-1)));
        }
        return LRESULT(0);
    }
    // The first click into either field selects the whole text, so typing
    // starts a fresh pattern or replacement.  Once the field holds focus, every
    // later click only moves the caret to the clicked position, which is the
    // only way to place the caret inside existing text with the mouse.
    if message == WM_LBUTTONDOWN && unsafe { GetFocus() } != hwnd {
        // SAFETY: `hwnd` is the live edit control being subclassed.
        unsafe {
            let _ = SetFocus(Some(hwnd));
            let _ = SendMessageW(hwnd, EM_SETSEL, Some(WPARAM(0)), Some(LPARAM(-1)));
        }
        return LRESULT(0);
    }
    // The combo box resets the edit selection to the start while the control
    // loses focus, and every find-bar button click takes focus away from the
    // pattern field.  Saving the caret before the default handling and putting
    // it back keeps Next / Previous from dragging it to the start each time.
    if message == WM_KILLFOCUS {
        let caret = edit_selection(hwnd);
        // SAFETY: forwarding to the original window procedure.
        let result = unsafe { DefSubclassProc(hwnd, message, wparam, lparam) };
        set_edit_selection(hwnd, caret);
        return result;
    }
    // An edit control selects its whole content when it gains focus, which
    // flashes when a results double-click hands focus back.  Keep the caret
    // and selection the field had instead.
    if message == WM_SETFOCUS {
        let mut start: u32 = 0;
        let mut end: u32 = 0;
        // SAFETY: both out parameters are live stack variables.
        unsafe {
            let _ = SendMessageW(
                hwnd,
                EM_GETSEL,
                Some(WPARAM(&mut start as *mut u32 as usize)),
                Some(LPARAM(&mut end as *mut u32 as isize)),
            );
        }
        // SAFETY: forwarding to the original window procedure.
        let result = unsafe { DefSubclassProc(hwnd, message, wparam, lparam) };
        // Re-applying the saved range removes the selection the default
        // handling just made, before anything is painted.
        unsafe {
            let _ = SendMessageW(
                hwnd,
                EM_SETSEL,
                Some(WPARAM(start as usize)),
                Some(LPARAM(end as isize)),
            );
        }
        return result;
    }
    if message == WM_KEYDOWN {
        let key = wparam.0 as u32;
        // `refdata` carries the command Enter should run for this field.
        let command = if key == VK_RETURN.0 as u32 {
            // Shift+Enter walks backwards from the pattern field; the
            // replacement field keeps its own Enter command.
            let shift = unsafe { GetKeyState(i32::from(VK_SHIFT.0)) } < 0;
            if shift && refdata == ID_FIND_NEXT_BUTTON as usize {
                Some(ID_EDIT_FIND_PREV as usize)
            } else {
                Some(refdata)
            }
        } else if key == VK_ESCAPE.0 as u32 {
            Some(ID_FIND_CLOSE as usize)
        } else {
            None
        };
        if let Some(command) = command {
            // The pattern field is the embedded edit of a combo box, so the
            // owning window is the top-level window, not the direct parent.
            let root = unsafe { GetAncestor(hwnd, GA_ROOT) };
            if !root.is_invalid() {
                unsafe {
                    let _ = PostMessageW(
                        Some(root),
                        WM_COMMAND,
                        WPARAM(command),
                        LPARAM(0),
                    );
                }
                return LRESULT(0);
            }
        }
    }
    // SAFETY: forwarding to the original window procedure.
    unsafe { DefSubclassProc(hwnd, message, wparam, lparam) }
}

unsafe extern "system" fn wndproc(hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match message {
        WM_NCCREATE => {
            // SAFETY: WM_NCCREATE always carries a CREATESTRUCTW pointer.
            let create = unsafe { &*(lparam.0 as *const CREATESTRUCTW) };
            let pointer = create.lpCreateParams as *mut App;
            if !pointer.is_null() {
                // SAFETY: the pointer was produced by Box::into_raw in run().
                unsafe {
                    SetWindowLongPtrW(hwnd, GWLP_USERDATA, pointer as isize);
                    (*pointer).hwnd = hwnd;
                }
            }
            LRESULT(1)
        }
        WM_NCDESTROY => {
            // SAFETY: reclaims the box stored at creation; the App was already
            // emptied by WM_DESTROY.
            let pointer = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *mut App;
            if !pointer.is_null() {
                unsafe {
                    SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                    drop(Box::from_raw(pointer));
                }
            }
            unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
        }
        WM_SIZE => {
            with_app(hwnd, |app| app.layout());
            LRESULT(0)
        }
        WM_PAINT => {
            with_app(hwnd, |app| app.paint());
            LRESULT(0)
        }
        WM_SETCURSOR => {
            let hit_test = (lparam.0 & 0xFFFF) as u32;
            let resizing = with_app_result(hwnd, |app| app.splitter_cursor());
            if hit_test == HTCLIENT && resizing == Some(true) {
                LRESULT(1)
            } else {
                unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
            }
        }
        WM_SETFOCUS => {
            // The frame is activated (taskbar click, Alt+Tab, dialog closed)
            // with the frame itself owning focus.  Hand it to the find bar
            // when it is open, otherwise to the editor so select-all, copy and
            // paste target the document without an extra click.
            with_app(hwnd, |app| app.focus_search_or_view());
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let handled = with_app_result(hwnd, |app| {
                app.begin_split_drag(lparam_x(lparam), lparam_y(lparam))
            });
            if handled == Some(true) {
                LRESULT(0)
            } else {
                unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
            }
        }
        WM_MOUSEMOVE => {
            let handled = with_app_result(hwnd, |app| {
                app.drag_split(lparam_x(lparam), lparam_y(lparam))
            });
            if handled == Some(true) {
                LRESULT(0)
            } else {
                unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
            }
        }
        WM_LBUTTONUP => {
            let handled = with_app_result(hwnd, |app| app.end_split_drag());
            if handled == Some(true) {
                LRESULT(0)
            } else {
                unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
            }
        }
        WM_CAPTURECHANGED => {
            with_app(hwnd, |app| app.split_axis = None);
            LRESULT(0)
        }
        WM_TIMER => {
            with_app(hwnd, |app| {
                app.poll_job();
                app.poll_watcher();
                app.update_status();
            });
            LRESULT(0)
        }
        WM_APP_FLOAT_RESIZE => {
            with_app(hwnd, App::resize_float_results);
            LRESULT(0)
        }
        WM_APP_RESULTS_REPAINT => {
            REPAINT_POSTED.with(|flag| flag.set(false));
            with_app(hwnd, App::repaint_results);
            LRESULT(0)
        }
        WM_ACTIVATE => {
            let state = (wparam.0 & 0xFFFF) as u32;
            if state != WA_INACTIVE {
                // Switching back while the find bar is open keeps typing in
                // the search pattern; otherwise the editor takes focus so
                // keyboard shortcuts act on the document.
                with_app(hwnd, |app| {
                    app.focus_search_or_view();
                });
            }
            unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
        }
        WM_COMMAND => {
            let id = (wparam.0 as u32) & 0xFFFF;
            with_app(hwnd, |app| {
                app.command(id);
                // A clicked find-bar control takes focus; hand typing back to
                // the pattern field.
                app.restore_search_focus(id);
            });
            LRESULT(0)
        }
        WM_COPYDATA => {
            let accepted = with_app_result(hwnd, |app| app.on_open_handoff(lparam));
            if accepted.unwrap_or(false) {
                LRESULT(1)
            } else {
                LRESULT(0)
            }
        }
        WM_APP_HANDOFF_RELOAD => {
            with_app(hwnd, App::reload_after_handoff);
            LRESULT(0)
        }
        WM_APP_OPEN_PENDING => {
            with_app(hwnd, App::open_pending_document);
            LRESULT(0)
        }
        WM_APP_USAGE_CLOSED => {
            with_app(hwnd, |app| app.usage_window = None);
            LRESULT(0)
        }
        WM_NOTIFY => {
            if IN_APP.with(Cell::get) {
                request_results_repaint(hwnd, lparam);
            }
            let code = lparam;
            with_app_result(hwnd, |app| app.on_notify(code)).unwrap_or(LRESULT(0))
        }
        WM_APP_VIEW_SYNC => {
            let tag = wparam.0;
            with_app(hwnd, |app| app.on_view_sync(tag));
            LRESULT(0)
        }
        WM_APP_VIEW_COPY => {
            with_app(hwnd, |app| app.copy_selection());
            LRESULT(0)
        }
        WM_DROPFILES => {
            let path = unsafe { dropped_path(HDROP(wparam.0 as *mut std::ffi::c_void)) };
            with_app(hwnd, |app| match path {
                Some(path) => app.open_document(path),
                None => {
                    app.status_message = "The dropped item contains no file path".to_owned();
                    app.update_status();
                }
            });
            LRESULT(0)
        }
        WM_CLOSE => {
            let proceed = with_app_result(hwnd, |app| app.confirm_exit());
            if matches!(proceed, Some(true)) {
                unsafe {
                    let _ = DestroyWindow(hwnd);
                }
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            with_app(hwnd, |app| app.shutdown());
            unsafe { PostQuitMessage(0) };
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, message, wparam, lparam) },
    }
}

/// Kind of open request offered to an existing window.
#[derive(Clone, Copy, PartialEq, Eq)]
enum HandoffMode {
    /// Only a window that already owns the file accepts.
    ExistingFile,
    /// Only an untouched untitled window accepts and then loads the file.
    BlankWindow,
}

impl HandoffMode {
    /// `dwData` tag that tells the receiver which request this is.
    fn magic(self) -> usize {
        match self {
            Self::ExistingFile => HANDOFF_MAGIC,
            Self::BlankWindow => HANDOFF_MAGIC_BLANK,
        }
    }
}

/// State of one launch-hand-off search over the top-level windows.
struct HandoffSearch {
    /// File requested by the new process.
    path: PathBuf,
    /// Request kind the enumerated windows are asked to accept.
    mode: HandoffMode,
    /// Window that acknowledged the request, if any.
    accepted: Option<HWND>,
}

/// Asks an existing window to take over the file opened by a second launch.
///
/// A window that already owns the file is preferred, so no duplicate view
/// appears; otherwise a blank window is reused instead of opening another one.
/// Returns `true` when an instance accepted, in which case the caller must exit.
fn hand_off_to_open_instance(path: &Path) -> bool {
    // The receiver is not the foreground process; this launched process grants
    // it permission to bring itself to the front.
    unsafe {
        let _ = AllowSetForegroundWindow(ASFW_ANY);
    }
    [HandoffMode::ExistingFile, HandoffMode::BlankWindow]
        .into_iter()
        .any(|mode| offer_handoff(path, mode))
}

/// Runs one enumeration pass for `mode`.
fn offer_handoff(path: &Path, mode: HandoffMode) -> bool {
    let mut search = HandoffSearch {
        path: path.to_path_buf(),
        mode,
        accepted: None,
    };
    // SAFETY: `search` outlives the enumeration and the callback only receives
    // this pointer.
    unsafe {
        if let Err(err) = EnumWindows(
            Some(handoff_window_proc),
            LPARAM(&mut search as *mut HandoffSearch as isize),
        ) {
            tracing::warn!(error = %err, "enumerating open RNotepad windows failed");
        }
    }
    search.accepted.is_some()
}

/// Offers the requested path to one top-level window.
///
/// The return value controls `EnumWindows`: `false` stops it once a window
/// accepted the request.
unsafe extern "system" fn handoff_window_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
    // SAFETY: lparam points at the HandoffSearch owned by the enumeration
    // caller, which keeps it alive for the duration of EnumWindows.
    let search = unsafe { &mut *(lparam.0 as *mut HandoffSearch) };
    if search.accepted.is_some() {
        return BOOL(0);
    }
    let mut class = [0u16; CLASS_NAME_CAPACITY];
    let length = unsafe { GetClassNameW(hwnd, &mut class) };
    if length <= 0 {
        return BOOL(1);
    }
    let class = String::from_utf16_lossy(&class[..length as usize]);
    if class != MAIN_CLASS_NAME {
        return BOOL(1);
    }
    let mut wide: Vec<u16> = search.path.as_os_str().encode_wide().collect();
    wide.push(0);
    let bytes = wide.len().saturating_mul(size_of::<u16>());
    let data = COPYDATASTRUCT {
        dwData: search.mode.magic(),
        cbData: u32::try_from(bytes).unwrap_or(u32::MAX),
        lpData: wide.as_ptr() as *mut std::ffi::c_void,
    };
    let mut answer = 0usize;
    let sent = unsafe {
        SendMessageTimeoutW(
            hwnd,
            WM_COPYDATA,
            WPARAM(0),
            LPARAM(&data as *const COPYDATASTRUCT as isize),
            SMTO_ABORTIFHUNG,
            HANDOFF_TIMEOUT_MS,
            Some(&mut answer),
        )
    };
    if sent.0 != 0 && answer != 0 {
        search.accepted = Some(hwnd);
        return BOOL(0);
    }
    BOOL(1)
}

/// Reads the open request carried by a `WM_COPYDATA` message.
///
/// Returns the requested path and whether a blank window may take it.  Any
/// other tag is rejected, so unrelated data streams cannot trigger an open.
fn handoff_request(lparam: LPARAM) -> Option<(PathBuf, bool)> {
    let info = lparam.0 as *const COPYDATASTRUCT;
    if info.is_null() {
        return None;
    }
    // SAFETY: a WM_COPYDATA message always carries a valid COPYDATASTRUCT.
    let info = unsafe { &*info };
    let accepts_blank = match info.dwData {
        HANDOFF_MAGIC => false,
        HANDOFF_MAGIC_BLANK => true,
        _ => return None,
    };
    if info.lpData.is_null() || info.cbData == 0 {
        return None;
    }
    let count = info.cbData as usize / size_of::<u16>();
    if count == 0 {
        return None;
    }
    // SAFETY: the system marshalled cbData bytes into this process for the
    // duration of the message.
    let wide = unsafe { std::slice::from_raw_parts(info.lpData as *const u16, count) };
    let end = wide.iter().position(|value| *value == 0).unwrap_or(wide.len());
    if end == 0 {
        return None;
    }
    Some((PathBuf::from(OsString::from_wide(&wide[..end])), accepts_blank))
}

/// `true` when both paths name the same file.
///
/// A second launch may spell the path differently (case, `..`, short names),
/// so both sides are canonicalised before the comparison.
fn same_file(left: &Path, right: &Path) -> bool {
    if left == right {
        return true;
    }
    let (Ok(left), Ok(right)) = (std::fs::canonicalize(left), std::fs::canonicalize(right)) else {
        return false;
    };
    left.to_string_lossy().to_lowercase() == right.to_string_lossy().to_lowercase()
}

/// Reads the first path from a shell drop and releases the drop handle.
///
/// The editor is single-document, so additional files are reported and skipped.
unsafe fn dropped_path(hdrop: HDROP) -> Option<PathBuf> {
    let count = unsafe { DragQueryFileW(hdrop, u32::MAX, None) };
    if count == 0 {
        unsafe { DragFinish(hdrop) };
        return None;
    }
    if count > 1 {
        tracing::warn!(count, "multiple files dropped; opening the first one");
    }
    let length = unsafe { DragQueryFileW(hdrop, 0, None) } as usize;
    let mut buffer = vec![0u16; length.saturating_add(1)];
    let read = unsafe { DragQueryFileW(hdrop, 0, Some(buffer.as_mut_slice())) } as usize;
    unsafe { DragFinish(hdrop) };
    if read == 0 {
        return None;
    }
    buffer.truncate(read);
    Some(PathBuf::from(OsString::from_wide(&buffer)))
}

/// Signed x coordinate of a client-area mouse message.
fn lparam_x(lparam: LPARAM) -> i32 {
    (lparam.0 & 0xFFFF) as i16 as i32
}

/// Signed y coordinate of a client-area mouse message.
fn lparam_y(lparam: LPARAM) -> i32 {
    ((lparam.0 >> 16) & 0xFFFF) as i16 as i32
}

fn with_app_result<R>(hwnd: HWND, visit: impl FnOnce(&mut App) -> R) -> Option<R> {
    if IN_APP.with(Cell::get) {
        return None;
    }
    // SAFETY: same invariants as with_app.
    let pointer = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *mut App;
    if pointer.is_null() {
        return None;
    }
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            IN_APP.with(|flag| flag.set(false));
        }
    }
    IN_APP.with(|flag| flag.set(true));
    let _reset = Reset;
    // SAFETY: exclusive access is guaranteed by the guard.
    Some(visit(unsafe { &mut *pointer }))
}

/// Resolves the window rectangle for startup.
///
/// A saved placement is used only while at least [`MIN_VISIBLE_EDGE`] pixels of
/// it remain inside a monitor's work area; otherwise the window is centred on
/// the primary monitor so a monitor that was unplugged cannot hide it.
fn initial_window_rect(settings: &Settings) -> (RECT, bool) {
    if let Some(placement) = settings.placement {
        let rect = placement.rect();
        if window_placement_visible(&rect) {
            return (rect, placement.maximized);
        }
        tracing::info!("saved window placement is off-screen; centring");
    }
    (centered_window_rect(), false)
}

/// Returns `true` when enough of `rect` overlaps a monitor work area to be
/// reachable with the mouse.
fn window_placement_visible(rect: &RECT) -> bool {
    // SAFETY: `rect` is a valid input rectangle.
    let monitor = unsafe { MonitorFromRect(rect, MONITOR_DEFAULTTONULL) };
    if monitor.0.is_null() {
        return false;
    }
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: `monitor` came from MonitorFromRect and `info` is a valid out
    // parameter with the required `cbSize`.
    if !unsafe { GetMonitorInfoW(monitor, &mut info) }.as_bool() {
        return false;
    }
    let work = info.rcWork;
    let visible_width = rect.right.min(work.right) - rect.left.max(work.left);
    let visible_height = rect.bottom.min(work.bottom) - rect.top.max(work.top);
    visible_width >= MIN_VISIBLE_EDGE && visible_height >= MIN_VISIBLE_EDGE
}

/// Centres a default-sized window inside the primary monitor work area.
fn centered_window_rect() -> RECT {
    // SAFETY: `MonitorFromPoint` and `GetMonitorInfoW` only read system state.
    let work_area = unsafe {
        let monitor = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if monitor.0.is_null() || !GetMonitorInfoW(monitor, &mut info).as_bool() {
            RECT {
                left: 0,
                top: 0,
                right: GetSystemMetrics(SM_CXSCREEN),
                bottom: GetSystemMetrics(SM_CYSCREEN),
            }
        } else {
            info.rcWork
        }
    };
    let available_width = (work_area.right - work_area.left).max(1);
    let available_height = (work_area.bottom - work_area.top).max(1);
    let width = WINDOW_WIDTH.min(available_width);
    let height = WINDOW_HEIGHT.min(available_height);
    let left = work_area.left + (available_width - width) / 2;
    let top = work_area.top + (available_height - height) / 2;
    RECT {
        left,
        top,
        right: left + width,
        bottom: top + height,
    }
}

/// Entry point invoked by the crate's binary target.
///
/// # Errors
///
/// Returns the first fatal initialisation error, such as a failed window class
/// registration or window creation.
pub fn run() -> Result<(), String> {
    // A second launch with a file argument must first ask an instance that
    // already owns that file to come forward instead of opening a new window.
    let initial_path = std::env::args_os().nth(1).map(PathBuf::from);
    if let Some(path) = initial_path.as_ref() {
        if hand_off_to_open_instance(path) {
            tracing::info!(
                path = %path.display(),
                "open request handed to an existing window"
            );
            return Ok(());
        }
    }
    // SAFETY: initialising common controls multiple times is allowed.
    unsafe {
        let controls = INITCOMMONCONTROLSEX {
            dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_LISTVIEW_CLASSES | ICC_BAR_CLASSES | ICC_WIN95_CLASSES,
        };
        let _ = InitCommonControlsEx(&controls);
    }
    let instance = unsafe { GetModuleHandleW(None) }.map_err(|err| err.to_string())?;
    // Icons must exist before class registration so the title bar, taskbar and
    // Alt+Tab pick them up from the window class as well.
    let icons = match WindowIcons::load() {
        Ok(icons) => {
            tracing::info!("application icons loaded");
            Some(icons)
        }
        Err(err) => {
            tracing::warn!(error = %err, "application icons unavailable");
            None
        }
    };
    register_class(HINSTANCE(instance.0), icons.as_ref())?;
    register_float_class(HINSTANCE(instance.0))?;
    register_usage_class(HINSTANCE(instance.0))?;
    // The taskbar identity must exist before the window is created, and COM
    // must be initialised before any shell interface is created.
    if let Err(err) = jumplist::initialise() {
        tracing::warn!(error = %err, "taskbar jump list unavailable");
    }
    let recent = RecentFiles::load();
    if let Err(err) = jumplist::update(recent.pinned_paths(), recent.paths()) {
        tracing::warn!(error = %err, "jump list update failed");
    }
    let menu = build_menu(&recent)?;
    let settings = Settings::load();
    let (bounds, restore_maximized) = initial_window_rect(&settings);
    let mut app = Box::<App>::default();
    app.icons = icons;
    app.recent = recent;
    app.history = SearchHistory::load();
    app.font_points = settings.font_points;
    app.word_wrap = settings.word_wrap;
    app.settings = settings;
    let app = Box::into_raw(app);
    let class_name = to_wide(MAIN_CLASS_NAME);
    // SAFETY: the pointer is handed to the window; WM_NCCREATE stores it and
    // WM_NCDESTROY reclaims it.
    let hwnd = unsafe {
        CreateWindowExW(
            WS_EX_APPWINDOW | WS_EX_CLIENTEDGE,
            PCWSTR(class_name.as_ptr()),
            w!("RNotepad"),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            bounds.left,
            bounds.top,
            bounds.right - bounds.left,
            bounds.bottom - bounds.top,
            None,
            Some(menu),
            Some(HINSTANCE(instance.0)),
            Some(app as *const std::ffi::c_void),
        )
    };
    let hwnd = match hwnd {
        Ok(hwnd) => hwnd,
        Err(err) => {
            // SAFETY: the window never took ownership.
            drop(unsafe { Box::from_raw(app) });
            return Err(format!("CreateWindowExW failed: {err}"));
        }
    };
    // Accept shell file drops on the frame; child views fall back to it.
    unsafe {
        DragAcceptFiles(hwnd, true);
    }
    with_app(hwnd, App::initialise);
    with_app(hwnd, |app| {
        if let Some(path) = initial_path {
            app.open_document(path);
        } else {
            app.refresh_title();
        }
    });
    unsafe {
        let command = if restore_maximized {
            SW_SHOWMAXIMIZED
        } else {
            SW_SHOW
        };
        let _ = ShowWindow(hwnd, command);
        let _ = windows::Win32::Graphics::Gdi::UpdateWindow(hwnd);
    }
    // The window owns focus right after being shown, so hand it to the editor.
    with_app(hwnd, |app| app.focus_active_view());
    let accelerators = unsafe { CreateAcceleratorTableW(&ACCELERATORS) }
        .map_err(|err| err.to_string())?;
    let mut message = MSG::default();
    loop {
        // SAFETY: standard message loop; `message` is a valid out parameter.
        let result = unsafe { GetMessageW(&mut message, None, 0, 0) };
        if !result.as_bool() {
            break;
        }
        let translated = unsafe { TranslateAcceleratorW(hwnd, accelerators, &message) };
        if translated == 0 {
            unsafe {
                let _ = TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
    }
    Ok(())
}
