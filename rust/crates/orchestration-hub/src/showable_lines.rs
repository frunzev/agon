use orchestration_core::secret_hiding::hide_secrets;

use crate::json_terminal_codes::strip_terminal_codes_in_json;

pub(crate) fn make_line_showable(line: &str) -> String {
    hide_secrets(&strip_terminal_codes_in_json(line))
}
