#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub enum Register {
    A,
    X,
    Y,
    SP,
}

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default)]
pub struct Status(u8);

impl Status {
    pub const CARRY: u8 = 0x1;
    pub const ZERO: u8 = 0x1 << 1;
    pub const INTERRUPT_DISABLE: u8 = 0x1 << 2;
    pub const DECIMAL: u8 = 0x1 << 3;
    pub const BREAK: u8 = 0x1 << 4;
    pub const UNUSED: u8 = 0x1 << 5;
    pub const OVERFLOW: u8 = 0x1 << 6;
    pub const NEGATIVE: u8 = 0x1 << 7;

    pub const CZVN_MASK: u8 =
        Self::CARRY | Self::ZERO | Self::OVERFLOW | Self::NEGATIVE;

    pub fn new() -> Self {
        Status(0)
    }

    pub fn from_bits_truncate(bits: u8) -> Self {
        Status(bits & 0xff)
    }

    #[inline(always)]
    pub fn set(&mut self, flag: u8, value: bool) {
        if value {
            self.0 |= flag;
        } else {
            self.0 &= !flag;
        }
    }

    #[inline(always)]
    pub fn is_set(&self, flag: u8) -> bool {
        self.0 & flag != 0
    }

    #[inline(always)]
    pub fn insert(&mut self, flag: u8) {
        self.0 |= flag;
    }

    #[inline(always)]
    pub fn remove(&mut self, flag: u8) {
        self.0 &= !flag;
    }

    #[inline(always)]
    pub fn toggle(&mut self, flag: u8) {
        self.0 ^= flag;
    }

    #[inline(always)]
    pub fn bits(&self) -> u8 {
        self.0
    }
}
