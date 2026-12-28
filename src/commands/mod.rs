//! Command processor

use crate::ui::app::AppState;
pub mod bootloader;
pub mod breakpoints;
pub mod command;
pub mod conf_switch;
pub mod cpu;
pub mod dev;
pub mod directory;
pub mod disasm;
pub mod fdcdd;
pub mod fdcsd;
pub mod fdhdc;
pub mod help;
pub mod hex_bin;
pub mod ihex;
pub mod imd2raw;
pub mod io;
pub mod load;
pub mod memory;
pub mod opcodes;
pub mod raw2dsk;
pub mod rdr_pun;
pub mod registers;
pub mod script;
pub mod serial;

pub const CPU_LIST: &str = "i8080 | 8080 | mos6502 | 6502";
pub const MIN_MEMORY_RANGE: u16 = 1;
pub const MIN_DISASM_RANGE: u16 = 1;
pub const DEFAULT_DISASM_RANGE: u16 = 10;
pub const MIN_OUTPUT_HISTORY_LENGTH: u16 = 64;
pub const MIN_COMMAND_HISTORY_LENGTH: u16 = 5;

/// Error helper function. Just returns an error for non defined cpu.
pub fn cpu_not_set_error() -> std::result::Result<AppState, String> {
    Err(format!(
        "ERROR - Cpu is not defined. Use cpu <{CPU_LIST}> to set cpu."
    ))
}
