use crate::bus::Device;

pub struct Ppu {}

impl Device for Ppu {
    fn read(&self, addr: u16) -> u8 {
        println!("PPU read @0x{addr:04x}");
        0
    }

    fn write(&mut self, addr: u16, byte: u8) {
        println!("PPU write @0x{addr:04x} - 0x{byte:02x}");
    }

    fn accepts(&self, addr: u16) -> bool {
        (0x2000..=0x3fff).contains(&addr)
    }

    fn sanitize_addr(&self, addr: u16) -> u16 {
        addr & 0x7
    }
}
