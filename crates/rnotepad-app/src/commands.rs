//! Menu and control identifiers.
//!
//! Every identifier has a descriptive name; the window procedure matches on
//! these constants instead of magic numbers.

/// Create an empty document.
pub const ID_FILE_NEW: u32 = 1000;
/// Open a file.
pub const ID_FILE_OPEN: u32 = 1001;
/// Save the current document.
pub const ID_FILE_SAVE: u32 = 1002;
/// Save the current document under a new path.
pub const ID_FILE_SAVE_AS: u32 = 1003;
/// Reload the current document from disk.
pub const ID_FILE_RELOAD: u32 = 1005;
/// Reveal the current document in Explorer.
pub const ID_FILE_OPEN_FOLDER: u32 = 1006;
/// Close the current document.
pub const ID_FILE_CLOSE: u32 = 1004;
/// Exit the application.
pub const ID_FILE_EXIT: u32 = 1009;

/// Undo.
pub const ID_EDIT_UNDO: u32 = 1101;
/// Redo.
pub const ID_EDIT_REDO: u32 = 1102;
/// Cut.
pub const ID_EDIT_CUT: u32 = 1103;
/// Copy.
pub const ID_EDIT_COPY: u32 = 1104;
/// Paste.
pub const ID_EDIT_PASTE: u32 = 1105;
/// Toggle the editable buffer.
pub const ID_EDIT_TOGGLE: u32 = 1106;
/// Show the find bar.
pub const ID_EDIT_FIND: u32 = 1107;
/// Show the find bar with the focus on the replacement field.
pub const ID_EDIT_REPLACE: u32 = 1110;
/// Find the next match (F3).
pub const ID_EDIT_FIND_NEXT: u32 = 1108;
/// Find every match.
pub const ID_EDIT_FIND_ALL: u32 = 1109;
/// Select the whole buffer from the editor context menu.
pub const ID_EDIT_SELECT_ALL: u32 = 1111;
/// Remove the selection without copying it.
pub const ID_EDIT_DELETE: u32 = 1112;
/// Open the editor context menu, posted by the editor subclass.
pub const ID_EDIT_CONTEXT_MENU: u32 = 1113;
/// Find the previous match (Shift+F3).
pub const ID_EDIT_FIND_PREV: u32 = 1114;

/// Remove lines that contain only whitespace.
pub const ID_TEXT_TOOLS_REMOVE_BLANK_LINES: u32 = 1120;
/// Remove leading spaces and tabs from every line.
pub const ID_TEXT_TOOLS_TRIM_LEADING: u32 = 1121;
/// Remove trailing spaces and tabs from every line.
pub const ID_TEXT_TOOLS_TRIM_TRAILING: u32 = 1122;
/// Replace tabs with spaces up to the next tab stop.
pub const ID_TEXT_TOOLS_TABS_TO_SPACES: u32 = 1123;
/// Replace leading spaces with tabs.
pub const ID_TEXT_TOOLS_SPACES_TO_TABS: u32 = 1124;

/// Text view.
pub const ID_VIEW_TEXT: u32 = 1201;
/// Hex view.
pub const ID_VIEW_HEX: u32 = 1202;
/// Text and hex side by side.
pub const ID_VIEW_SPLIT: u32 = 1203;
/// Results panel.
pub const ID_VIEW_RESULTS: u32 = 1204;
/// Keep the large text view pinned to the last line.
pub const ID_VIEW_FOLLOW_TAIL: u32 = 1205;
/// Detach the results panel into a floating frame.
pub const ID_VIEW_RESULTS_FLOAT: u32 = 1206;
/// Toggle soft word wrap in the text view.
pub const ID_VIEW_WORD_WRAP: u32 = 1207;
/// Increase the editor font size.
pub const ID_VIEW_FONT_INCREASE: u32 = 1208;
/// Decrease the editor font size.
pub const ID_VIEW_FONT_DECREASE: u32 = 1209;
/// Restore the default editor font size.
pub const ID_VIEW_FONT_RESET: u32 = 1210;

/// Reinterpret as UTF-8.
pub const ID_ENC_UTF8: u32 = 1301;
/// Reinterpret as UTF-16 LE.
pub const ID_ENC_UTF16LE: u32 = 1302;
/// Reinterpret as UTF-16 BE.
pub const ID_ENC_UTF16BE: u32 = 1303;
/// Reinterpret as GBK.
pub const ID_ENC_GBK: u32 = 1304;
/// Reinterpret as GB18030.
pub const ID_ENC_GB18030: u32 = 1305;
/// Reinterpret as Big5.
pub const ID_ENC_BIG5: u32 = 1306;
/// Reinterpret as Shift-JIS.
pub const ID_ENC_SHIFT_JIS: u32 = 1307;
/// Reinterpret as Windows-1252.
pub const ID_ENC_WINDOWS_1252: u32 = 1308;
/// Reinterpret as Latin-1.
pub const ID_ENC_LATIN1: u32 = 1309;

/// Line feed only.
pub const ID_EOL_LF: u32 = 1401;
/// Carriage return plus line feed.
pub const ID_EOL_CRLF: u32 = 1402;
/// Carriage return only.
pub const ID_EOL_CR: u32 = 1403;
/// Keep line endings unchanged (write policy only).
pub const ID_EOL_PRESERVE: u32 = 1404;

/// Convert the saved bytes to UTF-8.
pub const ID_CONVERT_UTF8: u32 = 1801;
/// Convert the saved bytes to UTF-16 LE.
pub const ID_CONVERT_UTF16LE: u32 = 1802;
/// Convert the saved bytes to UTF-16 BE.
pub const ID_CONVERT_UTF16BE: u32 = 1803;
/// Convert the saved bytes to GBK.
pub const ID_CONVERT_GBK: u32 = 1804;
/// Convert the saved bytes to GB18030.
pub const ID_CONVERT_GB18030: u32 = 1805;
/// Convert the saved bytes to Big5.
pub const ID_CONVERT_BIG5: u32 = 1806;
/// Convert the saved bytes to Shift-JIS.
pub const ID_CONVERT_SHIFT_JIS: u32 = 1807;
/// Convert the saved bytes to Windows-1252.
pub const ID_CONVERT_WINDOWS_1252: u32 = 1808;
/// Convert the saved bytes to Latin-1.
pub const ID_CONVERT_LATIN1: u32 = 1809;

/// Keep the detected BOM.
pub const ID_BOM_KEEP: u32 = 1501;
/// Write a BOM.
pub const ID_BOM_ADD: u32 = 1502;
/// Do not write a BOM.
pub const ID_BOM_STRIP: u32 = 1503;

/// Format JSON with indentation.
pub const ID_FORMAT_JSON: u32 = 1601;
/// Minify JSON.
pub const ID_FORMAT_MINIFY: u32 = 1602;
/// Validate JSON and jump to the first problem.
pub const ID_FORMAT_DIAGNOSTIC: u32 = 1603;
/// Format an XML configuration file.
pub const ID_FORMAT_XML: u32 = 1604;
/// Minify an XML configuration file.
pub const ID_FORMAT_XML_MINIFY: u32 = 1605;
/// Validate an XML configuration file.
pub const ID_FORMAT_XML_DIAGNOSTIC: u32 = 1606;

/// Encode the buffer as Base64.
pub const ID_CODEC_BASE64_ENCODE: u32 = 1650;
/// Decode the buffer from Base64.
pub const ID_CODEC_BASE64_DECODE: u32 = 1651;
/// Check that the buffer is complete Base64.
pub const ID_CODEC_BASE64_VALIDATE: u32 = 1652;
/// Encode the buffer as URL-safe Base64 without padding.
pub const ID_CODEC_BASE64_URL_ENCODE: u32 = 1653;
/// Decode the buffer from URL-safe Base64.
pub const ID_CODEC_BASE64_URL_DECODE: u32 = 1654;
/// Check that the buffer is complete URL-safe Base64.
pub const ID_CODEC_BASE64_URL_VALIDATE: u32 = 1655;
/// Percent-encode the buffer as UTF-8.
pub const ID_CODEC_URL_ENCODE: u32 = 1656;
/// Percent-decode the buffer.
pub const ID_CODEC_URL_DECODE: u32 = 1657;
/// Check that every percent escape in the buffer is complete.
pub const ID_CODEC_URL_VALIDATE: u32 = 1658;

/// Show the about box.
pub const ID_HELP_ABOUT: u32 = 1701;
/// Enable or disable file logging.
pub const ID_HELP_ENABLE_LOG: u32 = 1702;
/// Show the quick usage guide.
pub const ID_HELP_USAGE: u32 = 1703;

/// First command id reserved for recent-file entries.
pub const ID_FILE_RECENT_FIRST: u32 = 1901;
/// Last command id reserved for recent-file entries.
pub const ID_FILE_RECENT_LAST: u32 = 1910;
/// Pins or unpins the current file in the taskbar jump list.
pub const ID_FILE_RECENT_PIN: u32 = 1911;

/// Find text editor.
pub const ID_FIND_EDIT: u32 = 2001;
/// Case-sensitive checkbox.
pub const ID_FIND_CASE: u32 = 2002;
/// Find-next button.
pub const ID_FIND_NEXT_BUTTON: u32 = 2003;
/// Find-all button.
pub const ID_FIND_ALL_BUTTON: u32 = 2004;
/// Close the find bar.
pub const ID_FIND_CLOSE: u32 = 2005;
/// Replace-all button.
pub const ID_FIND_REPLACE_BUTTON: u32 = 2006;
/// Replacement text editor.
pub const ID_FIND_REPLACE_EDIT: u32 = 2007;
/// Cancels the running background search.
pub const ID_FIND_CANCEL: u32 = 2008;
/// Replaces the current match.
pub const ID_FIND_REPLACE_ONE: u32 = 2009;
/// Wrap-around search checkbox.
pub const ID_FIND_WRAP: u32 = 2010;
/// Expression search checkbox.
pub const ID_FIND_EXPRESSION: u32 = 2011;
/// Whole-word checkbox.
pub const ID_FIND_WHOLE_WORD: u32 = 2012;
/// Find-previous button.
pub const ID_FIND_PREV_BUTTON: u32 = 2013;

/// Height of the status strip.
pub const STATUS_HEIGHT: i32 = 24;
/// Height of the two-row find bar.
pub const FIND_BAR_HEIGHT: i32 = 64;
/// Height of one find-bar row.
pub const FIND_ROW_HEIGHT: i32 = 26;
/// Gap between find-bar rows.
pub const FIND_ROW_GAP: i32 = 4;
/// Gap between split panes.
pub const SPLIT_GAP: i32 = 4;
/// Timer used for status refresh and background task polling.
pub const TIMER_REFRESH: usize = 1;
/// Refresh interval in milliseconds.
pub const TIMER_INTERVAL_MS: u32 = 250;
/// Ratio of the text pane in split layouts.
pub const TEXT_SPLIT_RATIO: f32 = 0.62;
/// Number of status fields.
pub const STATUS_FIELD_COUNT: usize = 8;
/// Bytes shown on one hex row.
pub const HEX_BYTES_PER_ROW: u64 = 16;
/// Width of the find-bar cancel button.
pub const FIND_CANCEL_WIDTH: i32 = 64;
/// Width of a regular find-bar action button.
pub const FIND_BUTTON_WIDTH: i32 = 80;
/// Width of the case-sensitive checkbox.
pub const FIND_CASE_WIDTH: i32 = 56;
/// Width of the wrap-around checkbox.
pub const FIND_WRAP_WIDTH: i32 = 56;
/// Width of the expression-search checkbox.
pub const FIND_EXPRESSION_WIDTH: i32 = 52;
/// Width of the whole-word checkbox.
pub const FIND_WHOLE_WORD_WIDTH: i32 = 56;
/// Height of one row in the pattern dropdown list.
pub const FIND_DROPDOWN_ROW_HEIGHT: i32 = 20;
/// Rows the pattern dropdown shows before it scrolls.
pub const FIND_DROPDOWN_ROWS: i32 = 8;
/// Height passed to the pattern combo box: the closed field plus the drop
/// list, which is capped so a long history never covers the whole screen.
pub const FIND_DROPDOWN_HEIGHT: i32 =
    FIND_ROW_HEIGHT + FIND_DROPDOWN_ROWS * FIND_DROPDOWN_ROW_HEIGHT;
/// Width of the find-bar close button.
pub const FIND_CLOSE_WIDTH: i32 = 28;
/// Horizontal padding between the option frame border and its check boxes.
pub const FIND_OPTIONS_PADDING: i32 = 8;
/// Horizontal gap between the two option columns.
pub const FIND_OPTIONS_GAP: i32 = 8;
/// Vertical inset of the option frame inside the find bar.
pub const FIND_OPTIONS_INSET: i32 = 2;
/// Width of the frame that groups the find-bar option check boxes.
///
/// The first column holds Case and Expr, the second Word and Wrap, so the
/// frame is as wide as the wider entry of each column plus the padding.
pub const FIND_OPTIONS_WIDTH: i32 =
    FIND_OPTIONS_PADDING * 2 + FIND_OPTIONS_GAP + FIND_CASE_WIDTH + FIND_WRAP_WIDTH;
/// Default size of the floating results frame.
pub const FLOAT_FRAME_WIDTH: i32 = 480;
/// Default height of the floating results frame.
pub const FLOAT_FRAME_HEIGHT: i32 = 360;
