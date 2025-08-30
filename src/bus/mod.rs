mod ram;

pub use ram::*;

use crate::{apu::Apu, ppu::Ppu};

pub trait Bus {
    fn read(&self, addr: u16) -> u8;
    fn write(&mut self, addr: u16, byte: u8);
}

pub trait Device {
    fn read(&self, addr: u16) -> u8;
    fn write(&mut self, addr: u16, byte: u8);
    fn accepts(&self, addr: u16) -> bool;

    #[inline(always)]
    fn sanitize_addr(&self, addr: u16) -> u16 {
        addr
    }
}

pub struct BusImpl {
    pub ram: Ram,
    pub ppu: Ppu,
    pub apu: Apu,
}

impl Bus for BusImpl {
    #[inline(always)]
    fn read(&self, addr: u16) -> u8 {
        match addr {
            x if self.ram.accepts(x) => self.ram.read(x),
            x if self.ppu.accepts(x) => self.ppu.read(x),
            x if self.apu.accepts(x) => self.apu.read(x),
            _ => todo!(),
        }
    }

    #[inline(always)]
    fn write(&mut self, addr: u16, byte: u8) {
        match addr {
            x if self.ram.accepts(x) => self.ram.write(x, byte),
            x if self.ppu.accepts(x) => self.ppu.write(x, byte),
            x if self.apu.accepts(x) => self.apu.write(x, byte),
            _ => todo!(),
        }
    }
}
