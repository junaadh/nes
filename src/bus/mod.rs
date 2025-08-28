mod ram;

pub use ram::*;

pub trait Bus {
    fn read(&self, addr: u16) -> u8;
    fn write(&mut self, addr: u16, byte: u8);
}

pub trait Device {
    fn read(&self, addr: u16) -> u8;
    fn write(&mut self, addr: u16, byte: u8);
    fn accepts(&self, addr: u16) -> bool;
}

pub struct BusImpl {
    pub ram: Ram,
}

impl Bus for BusImpl {
    #[inline(always)]
    fn read(&self, addr: u16) -> u8 {
        match addr {
            x if self.ram.accepts(x) => self.ram.read(x),
            _ => todo!(),
        }
    }

    #[inline(always)]
    fn write(&mut self, addr: u16, byte: u8) {
        match addr {
            x if self.ram.accepts(x) => self.ram.write(x, byte),
            _ => todo!(),
        }
    }
}
