pub use antcore_macros::{
    log_debug as debug,
    log_error as error,
    log_info as info,
    log_trace as trace,
    log_warn as warn
};
use chrono::Local;


const RESET: &str = "\x1b[0m";
const BOLD: &str = "\x1b[1m";

const BLACK: &str = "\x1b[90m";
const BLUE: &str = "\x1b[94m";
const GREEN: &str = "\x1b[92m";
const PURPLE: &str = "\x1b[95m";
const RED: &str = "\x1b[91m";
const YELLOW: &str = "\x1b[93m";

#[must_use]
pub fn log_base(level: &'static str) -> String {
    format!(
        "{RESET}{BOLD}[{RESET}{PURPLE}{timestamp}{RESET} {level_color}{BOLD}{level}{RESET}{BOLD}]{RESET}",
        timestamp = Local::now().format("%Y-%m-%d %H:%M:%S%.3f"),
        level_color = match level {
            "ERROR" => RED,
            "WARN " => YELLOW,
            "INFO " => BLUE,
            "DEBUG" => GREEN,
            "TRACE" => BLACK,
            _ => ""
        }
    )
}
