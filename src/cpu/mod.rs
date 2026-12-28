//! Provides a code for specific CPU
use crate::bootloader::Bootloader;
use crate::io::memory;
use crate::memory::Memory;
use std::cell::RefCell;
use std::cell::RefMut;
use std::rc::Rc;

pub mod i8080;
pub mod i8080_tests;
pub mod mos6502;
pub mod mos6502_tests;

#[derive(PartialEq, Clone)]
pub enum Cpu {
    None,
    I8080,
    Mos6502,
}

pub trait CpuUi {
    fn memory_dump(&mut self, start: u16, end: u16) -> Vec<String>;
    //    fn get_memory(&mut self) -> &mut Memory;
    fn get_memory(&mut self) -> RefMut<'_, Memory>;
    fn get_memory_ref(&mut self) -> Rc<RefCell<Memory>>;
    fn get_io_memory(&mut self) -> Option<&mut memory::IoMemory>;
    fn get_pc(&mut self) -> u16;
    fn set_pc(&mut self, pc: u16);
    fn io_read(&mut self, _address: u8) -> u8 {
        0xff
    }
    fn io_write(&mut self, _address: u8, _data: u8) {}

    fn disasm(&mut self, start: u16, end: u16) -> (u16, Vec<String>);
    fn print_disasm(&mut self, start: u16, end: u16) {
        let (_, hex_dump) = self.disasm(start, end);
        for line in hex_dump {
            println!("{line}");
        }
    }
    fn show_registers(&mut self) -> Vec<String>;
    fn set_register_by_name(&mut self, reg: &str, value: u16) -> Result<(), String>;
    fn get_register_by_name(&mut self, reg: &str) -> Result<String, String>;
    fn get_breakpoints(&self) -> Result<Vec<u16>, String>;
    fn set_breakpoints(&mut self, address: u16) -> Result<(), String>;
    fn clear_breakpoints(&mut self) -> Result<(), String>;
    fn get_cpu_name(&self) -> Option<&str>;
    fn one_step(&mut self) -> Option<String>;
    fn get_debug_flag(&self) -> bool;
    ///
    /// Sets debug flag
    ///
    /// If debug flag is set to true, then when stepping through instructions
    /// also mnemonic code of instruction is printed, which is very convenient
    /// during debugging of the programm
    ///
    fn set_debug_flag(&mut self, debug: bool);
    /// Reset CPU
    ///
    /// Resets cpu and, by default, starts execution at address of 0x000
    /// It can be used to load a bootloader and start its execution
    /// Check the built it bootloader for CP/M 2.2 operating system
    fn reset(&mut self) -> Result<(), String> {
        self.set_pc(0x0000);
        loop {
            self.one_step();
        }
    }
    /// Set bootloader
    ///
    /// Sets bootloader parameters
    fn set_bootloader(&mut self, bootloader: Bootloader);
    /// Get bootloader
    ///
    /// Gets bootloader parameters
    fn get_bootloader(&mut self) -> Option<Bootloader>;
    fn get_hlt(&self) -> u8;
    fn set_hlt(&mut self, hlt: u8);
    fn run(&mut self, pc: u16) -> Result<String, String>;
    fn get_empty_cycles(&self) -> u8;
    fn set_empty_cycles(&mut self, ec: u8);
    fn get_ctrl_c_pressed(&mut self) -> bool;
    fn set_ctrl_c_pressed(&mut self, pressed: bool);
}

pub enum Reg {
    R8(u8),
    R16(u16),
}
