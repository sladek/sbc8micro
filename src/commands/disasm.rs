use crate::commands::{MIN_DISASM_RANGE, memory::Memory};
use crate::ui::app::{App, AppState};
use std::fs::File;
use std::io::Write;

pub struct Disasm;

impl Disasm {
    pub fn disasm(app: &mut App, command: Vec<&str>) -> Result<AppState, String> {
        app.is_cpu_set()?; // Check if cpu is defined
        let start_address: u16;
        let end_address: u16;
        let mut file: Option<File> = None;
        match command.len() {
            1 => {
                start_address = app.disasm.get_start_address();
                end_address = if start_address as usize + app.disasm.get_range() as usize
                    > u16::MAX as usize
                {
                    u16::MAX
                } else {
                    start_address + app.disasm.get_range() - 1
                };
            }
            2 => {
                start_address = Memory::from_hex_string(command[1].to_string())?;
                end_address =
                    if start_address as u32 + app.disasm.get_range() as u32 > u16::MAX.into() {
                        u16::MAX
                    } else {
                        start_address + app.disasm.get_range() - 1
                    };
            }
            3 => {
                // Save values from command line so they can be used later
                start_address = Memory::from_hex_string(command[1].to_string())?;
                end_address = Memory::from_hex_string(command[2].to_string())?;
                if start_address > end_address {
                    app.messages
                        .push("ERROR - End address must be bigger than start address.".to_string());
                    return Ok(AppState::Home);
                }
                app.disasm.set_start_address(start_address);
                app.disasm.set_range(end_address - start_address + 1);
            }
            4 => {
                // Save values from command line so they can be used later
                start_address = Memory::from_hex_string(command[1].to_string())?;
                end_address = Memory::from_hex_string(command[2].to_string())?;
                match File::create(command[3]) {
                    Ok(f) => {
                        file = Some(f);
                    }
                    Err(err) => {
                        return Err(format!("ERROR - {:?}", err.to_string()));
                    }
                };
                if start_address > end_address {
                    app.messages
                        .push("ERROR - End address must be bigger than start address.".to_string());
                    return Ok(AppState::Home);
                }
                app.disasm.set_start_address(start_address);
                app.disasm.set_range(end_address - start_address + 1);
            }
            _ => {
                return Err(
                    "ERROR - Invalid number of parameters. Usage: disasm <start address> <end address> [file name]"
                        .to_string(),
                );
            }
        }
        if let Some(cpu) = &mut app.cpu_ui {
            let (next, disasm) = cpu.disasm(start_address, end_address);
            app.disasm.set_start_address(next);
            app.messages.append(&mut disasm.clone());
            if let Some(mut file) = file {
                for mut string in disasm.clone() {
                    string.push('\n');
                    if let Err(err) = file.write_all(string.as_bytes()) {
                        app.messages
                            .append(&mut vec![format!("ERROR - {:?}", err.to_string())]);
                    };
                }
            }
        }
        Ok(AppState::Home)
    }
    /// Set memory range for dissasembler
    ///
    /// Usage:
    ///   disasm_range 127
    ///   disasm_range 0ffh
    ///   dr $ff
    ///   dr 0xff
    pub fn disasm_range(app: &mut App, command: Vec<&str>) -> Result<AppState, String> {
        match command.len() {
            1 => {
                let range = app.disasm.get_range();
                app.messages
                    .push(format!("Disasembler range: {:04x}H [{range}]", range));
            }
            2 => {
                let range = Memory::from_hex_string(command[1].to_string())?;
                if range < MIN_DISASM_RANGE {
                    return Err(format!(
                        "ERROR - Minimum allowed disassembler range is {MIN_DISASM_RANGE}"
                    ));
                }
                //range cannot increase end address beyond max memory size
                app.disasm.set_range(range);
            }
            _ => {
                app.messages
                    .push("ERROR - Wrong number of parameters.".to_string());
                app.messages
                    .push("  Usage: set dsasm_range <size>.".to_string());
                return Ok(AppState::Home);
            }
        }
        Ok(AppState::Home)
    }
}
