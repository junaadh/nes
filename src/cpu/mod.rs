mod cycles;
pub(super) mod op_handlers;
mod opcodes;
mod registers;

use std::ops::{Index, IndexMut};

pub use cycles::*;
pub use opcodes::*;
pub use registers::*;

use crate::bus::Bus;

pub struct Cpu {
    a: u8,
    x: u8,
    y: u8,
    sp: u8,
    pub status: Status,
    pub pc: u16,
    pub cycle: NesCycle,

    /// level triggered
    pub irq_line: bool,
    /// edge-triggered
    pub(crate) nmi_pending: bool,
}

impl Cpu {
    pub const STACK_OFFSET: u16 = 0x0100;

    #[inline(always)]
    fn stack_addr(&self) -> u16 {
        Self::STACK_OFFSET | self.sp as u16
    }

    #[inline(always)]
    pub fn push<B: Bus>(&mut self, bus: &mut B, byte: u8) {
        bus.write(self.stack_addr(), byte);
        self.sp = self.sp.wrapping_sub(1);
    }

    #[inline(always)]
    pub fn pop<B: Bus>(&mut self, bus: &mut B) -> u8 {
        self.sp = self.sp.wrapping_add(1);
        bus.read(self.stack_addr())
    }

    pub fn step<B: Bus>(&mut self, bus: &mut B, opcodes: &OpLookUp<B>) {
        if self.nmi_pending {
            self.handle_interrupt(bus, Interrupt::Nmi);
            self.nmi_pending = false;
            return;
        }

        if self.irq_line && !self.status.is_set(Status::INTERRUPT_DISABLE) {
            self.handle_interrupt(bus, Interrupt::Irq);
            return;
        }

        let opcode = bus.read(self.pc);
        self.pc = self.pc.wrapping_add(1);

        let instr = &opcodes[opcode as usize];

        (instr.exec)(self, bus);
    }

    fn handle_interrupt<B: Bus>(&mut self, bus: &mut B, kind: Interrupt) {
        let pc = self.pc;
        self.push(bus, ((pc >> 8) & 0xff) as u8);
        self.push(bus, (pc & 0xff) as u8);

        let mut status = self.status.bits();
        status = (status | 1 << 5) & !(1 << 4);
        self.push(bus, status);

        self.status.set(Status::INTERRUPT_DISABLE, true);
        let addr = match kind {
            Interrupt::Nmi => 0xfffa,
            Interrupt::Irq => 0xfffe,
        };
        let lo = bus.read(addr) as u16;
        let hi = bus.read(addr + 1) as u16;
        self.pc = (hi << 8) | lo;

        *self.cycle += 7;
    }
}

enum Interrupt {
    Nmi,
    Irq,
}

impl Index<registers::Register> for Cpu {
    type Output = u8;

    #[inline(always)]
    fn index(&self, index: registers::Register) -> &Self::Output {
        match index {
            Register::A => &self.a,
            Register::X => &self.x,
            Register::Y => &self.y,
            Register::SP => &self.sp,
        }
    }
}

impl IndexMut<registers::Register> for Cpu {
    #[inline(always)]
    fn index_mut(&mut self, index: registers::Register) -> &mut Self::Output {
        match index {
            Register::A => &mut self.a,
            Register::X => &mut self.x,
            Register::Y => &mut self.y,
            Register::SP => &mut self.sp,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::opcodes::make_op_lookup;
    use super::*;

    /// Simple 64KB mock bus
    struct MockBus {
        mem: [u8; 0x10000],
    }

    impl MockBus {
        fn new() -> Self {
            Self { mem: [0; 0x10000] }
        }
    }

    impl Bus for MockBus {
        fn read(&self, addr: u16) -> u8 {
            self.mem[addr as usize]
        }

        fn write(&mut self, addr: u16, byte: u8) {
            self.mem[addr as usize] = byte;
        }
    }

    #[test]
    fn test_lda_immediate() {
        let mut bus = MockBus::new();
        let opcodes = make_op_lookup::<MockBus>();

        // Load instruction LDA #$42 at 0x8000
        bus.mem[0x8000] = 0xA9; // LDA immediate opcode
        bus.mem[0x8001] = 0x42; // value

        let mut cpu = Cpu {
            a: 0,
            x: 0,
            y: 0,
            sp: 0xFD,
            status: Status::default(),
            pc: 0x8000,
            cycle: NesCycle::default(),
            irq_line: false,
            nmi_pending: false,
        };

        cpu.step(&mut bus, &opcodes);

        assert_eq!(cpu.a, 0x42);
        // points to right after
        assert_eq!(cpu.pc, 0x8002);
        assert!(!cpu.status.is_set(Status::ZERO));
        assert!(!cpu.status.is_set(Status::NEGATIVE));
    }

    #[test]
    fn test_stack_push_pop() {
        let mut bus = MockBus::new();
        let mut cpu = Cpu {
            a: 0,
            x: 0,
            y: 0,
            sp: 0xFF,
            status: Status::default(),
            pc: 0,
            cycle: NesCycle::default(),
            irq_line: false,
            nmi_pending: false,
        };

        cpu.push(&mut bus, 0xAB);
        assert_eq!(bus.read(0x01FF), 0xAB);
        assert_eq!(cpu.sp, 0xFE);

        let val = cpu.pop(&mut bus);
        assert_eq!(val, 0xAB);
        assert_eq!(cpu.sp, 0xFF);
    }

    #[test]
    fn test_irq_pending() {
        let mut bus = MockBus::new();
        let opcodes = make_op_lookup::<MockBus>();

        let mut cpu = Cpu {
            a: 0,
            x: 0,
            y: 0,
            sp: 0xFD,
            status: Status::default(),
            pc: 0x1234,
            cycle: NesCycle::default(),
            irq_line: true,
            nmi_pending: false,
        };

        // IRQ should trigger because I flag not set
        cpu.step(&mut bus, &opcodes);
        assert!(cpu.status.is_set(Status::INTERRUPT_DISABLE));
        let irq_vec =
            ((bus.read(0xFFFE + 1) as u16) << 8) | bus.read(0xFFFE) as u16;
        assert_eq!(cpu.pc, irq_vec);
    }
}
