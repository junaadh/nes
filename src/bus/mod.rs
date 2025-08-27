pub trait Bus {
    fn read(&self, addr: u16) -> u8;
    fn write(&mut self, addr: u16, byte: u8);
}

pub struct BusImpl {}

impl Bus for BusImpl {
    fn read(&self, addr: u16) -> u8 {
        let _ = addr;
        0
    }

    fn write(&mut self, addr: u16, byte: u8) {
        let _ = addr;
        let _ = byte;
    }
}
