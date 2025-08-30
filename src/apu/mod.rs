use crate::bus::Device;

#[derive(Debug, Clone, Default)]
pub struct Apu {
    regs: [u8; 0x20],
}

impl Device for Apu {
    fn read(&self, addr: u16) -> u8 {
        let reg = self.sanitize_addr(addr);
        println!("APU read @0x{reg:04X} (CPU addr 0x{addr:04X})");
        self.regs[reg as usize]
    }

    fn write(&mut self, addr: u16, byte: u8) {
        let reg = self.sanitize_addr(addr);
        println!(
            "APU write @0x{reg:04X} = 0x{byte:02X} (CPU addr 0x{addr:04X})"
        );
        self.regs[reg as usize] = byte;
    }

    fn accepts(&self, addr: u16) -> bool {
        (0x4000..=0x401F).contains(&addr)
    }

    fn sanitize_addr(&self, addr: u16) -> u16 {
        // map $4000..$401F → 0..0x1F
        addr & 0x1F
    }
}
