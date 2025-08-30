use std::ops::{Deref, DerefMut};

use crate::bus::Device;

pub const RAM_SIZE: u16 = 0x800;

#[derive(Debug, Clone)]
#[repr(transparent)]
pub struct Ram([u8; RAM_SIZE as usize]);

impl Device for Ram {
    #[inline(always)]
    fn read(&self, addr: u16) -> u8 {
        self[self.sanitize_addr(addr) as usize]
    }

    #[inline(always)]
    fn write(&mut self, addr: u16, byte: u8) {
        let sanitize_addr = self.sanitize_addr(addr) as usize;
        self[sanitize_addr] = byte;
    }

    #[inline(always)]
    fn accepts(&self, addr: u16) -> bool {
        // ram of nes mirrors first 0x800 untill 0x1fff
        // so any number in the range is accepted we just & 0x07ff
        addr < 0x2000
    }

    #[inline(always)]
    fn sanitize_addr(&self, addr: u16) -> u16 {
        addr & 0x07ff
    }
}

impl Deref for Ram {
    type Target = [u8];

    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for Ram {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
