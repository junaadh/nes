use super::{Cpu, op_handlers::*};
use crate::{bus::Bus, cpu::Register};
use std::mem::MaybeUninit;

pub type OpFn<B> = fn(&mut Cpu, &mut B);
pub type OpLookUp<B> = [Instruction<B>; 256];

#[derive(Debug)]
pub enum Operand {
    /// No operand (implicit instructions like RTS, CLC)
    /// `AddressingMode::Imp`
    None,
    /// Use the accumulator register
    /// `AddressingMode::Acc`
    Acc(u8),
    /// Immediate literal (next byte)
    /// `AddressingMode::Imm`
    Immediate(u8),
    /// A decoded memory address
    /// `AddressingMode::Zp`, `AddressingMode::ZpX`, `AddressingMode::ZpY`, `AddressingMode::Abs`
    /// `AddressingMode::Ind`, `AddressingMode::IndX`, `AddressingMode::Rel`
    Addr(u16),
    /// A decoded memory address with possible page crossing (for timing)
    /// `AddressingMode::AbsX`, `AddressingMode::AbsY`, `AddressingMode::IndY`
    AddrCross(u16, bool),
}

impl Operand {
    #[inline(always)]
    pub(super) fn write_operand<B: Bus>(
        &self,
        cpu: &mut Cpu,
        bus: &mut B,
        value: u8,
    ) {
        match self {
            Self::Acc(_) => cpu[Register::A] = value,
            Self::Addr(addr) | Self::AddrCross(addr, _) => {
                bus.write(*addr, value);
            }
            _ => unsafe { std::hint::unreachable_unchecked() },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Eq)]
#[repr(u8)]
pub enum AddressingMode {
    /// ## Implicit
    /// - Instructions like RTS or CLC have no address operand
    /// - the destination of results are implied.
    Imp,
    /// ## Accumulator
    /// - Many instructions can operate on the accumulator, e.g. LSR A.
    /// - Some assemblers will treat no operand as an implicit A where applicable.
    Acc,
    /// ## Immediate
    /// - Uses the 8-bit operand itself as the value for the operation
    /// - rather than fetching a value from a memory address.
    Imm,
    /// ## Zero Page
    /// - Fetches the value from an 8-bit address on the zero page.
    Zp,
    /// ## Zero Page X indexed
    /// - val = PEEK((arg + X) % 256)
    ZpX,
    /// ## Zero Page Y indexed
    /// - val = PEEK((arg + Y) % 256)
    ZpY,
    /// ## Absolute
    /// - Fetches the value from a 16-bit address anywhere in memory.
    Abs,
    /// ## Absolute X indexed
    /// - val = PEEK(arg + X)
    AbsX,
    /// ## Absolute Y indexed
    /// - val = PEEK(arg + Y)
    AbsY,
    /// ## Indirect
    /// - The JMP instruction has a special indirect addressing mode
    /// - can jump to the address stored in a 16-bit pointer anywhere in memory.
    Ind,
    /// ## Indirect X indexed
    /// - val = PEEK(PEEK((arg + X) % 256) + PEEK((arg + X + 1) % 256) * 256
    IndX,
    /// ## Indirect Y indexed
    /// - val = PEEK(PEEK((arg + Y) % 256) + PEEK((arg + Y + 1) % 256) * 256
    IndY,
    /// ## Relative
    /// - Branch instructions (e.g. BEQ, BCS) have a relative addressing mode
    /// - specifies an 8-bit signed offset relative to the current PC.
    Rel,
}

impl AddressingMode {
    pub const IMP: u8 = 0x0;
    pub const ACC: u8 = 0x1;
    pub const IMM: u8 = 0x2;
    pub const ZP: u8 = 0x3;
    pub const ZPX: u8 = 0x4;
    pub const ZPY: u8 = 0x5;
    pub const ABS: u8 = 0x6;
    pub const ABSX: u8 = 0x7;
    pub const ABSY: u8 = 0x8;
    pub const IND: u8 = 0x9;
    pub const INDX: u8 = 0xa;
    pub const INDY: u8 = 0xb;
    pub const REL: u8 = 0xc;

    /// # Safety
    ///
    /// constant function run to convert as u8 back to Self
    /// hack untill #95175 is stabalized
    #[inline(always)]
    pub(super) const unsafe fn from_u8_unchecked(value: u8) -> AddressingMode {
        unsafe { std::mem::transmute::<u8, Self>(value) }
    }

    /// Base cycles for each addressing mode
    /// 2 => `Self::Imp | Self::Acc | Self::Imm | Self::Rel`
    /// 3 => `Self::Zp`
    /// 4 => `Self::ZpX | Self::ZpY | Self::Abs | Self::AbsX | Self::AbsY`
    /// 5 => `Self::Ind | Self::IndY`
    /// 6 => `Self::IndX`
    pub(super) const fn base_cycles(&self) -> i64 {
        match self {
            Self::Imp | Self::Acc | Self::Imm | Self::Rel => 2,
            Self::Zp => 3,
            Self::ZpX | Self::ZpY | Self::Abs | Self::AbsX | Self::AbsY => 4,
            Self::Ind | Self::IndY => 5,
            Self::IndX => 6,
        }
    }

    // const fn can_page_cross(&self) -> bool {
    //     matches!(self, Self::AbsX | Self::AbsY | Self::IndY | Self::Rel)
    // }

    #[inline(always)]
    pub(super) fn decode_operand<B: Bus>(
        &self,
        cpu: &mut Cpu,
        bus: &mut B,
    ) -> Operand {
        match *self {
            // Implicit / accumulator mode – no operand
            AddressingMode::Imp => Operand::None,
            AddressingMode::Acc => Operand::Acc(cpu.a),

            // Immediate mode – operand is the next byte
            AddressingMode::Imm => {
                let value = bus.read(cpu.pc);
                cpu.pc = cpu.pc.wrapping_add(1);
                Operand::Immediate(value)
            }

            // Zero Page
            AddressingMode::Zp => {
                let addr = bus.read(cpu.pc) as u16;
                cpu.pc = cpu.pc.wrapping_add(1);
                Operand::Addr(addr)
            }

            // Zero Page,X
            AddressingMode::ZpX => {
                let base = bus.read(cpu.pc);
                cpu.pc = cpu.pc.wrapping_add(1);
                Operand::Addr(base.wrapping_add(cpu.x) as u16)
            }

            // Zero Page,Y
            AddressingMode::ZpY => {
                let base = bus.read(cpu.pc);
                cpu.pc = cpu.pc.wrapping_add(1);
                Operand::Addr(base.wrapping_add(cpu.y) as u16)
            }

            // Absolute
            AddressingMode::Abs => {
                let lo = bus.read(cpu.pc) as u16;
                let hi = bus.read(cpu.pc.wrapping_add(1)) as u16;
                cpu.pc = cpu.pc.wrapping_add(2);
                Operand::Addr((hi << 8) | lo)
            }

            // Absolute,X
            AddressingMode::AbsX => {
                let lo = bus.read(cpu.pc) as u16;
                let hi = bus.read(cpu.pc.wrapping_add(1)) as u16;
                let base = (hi << 8) | lo;
                let addr = base.wrapping_add(cpu.x as u16);
                cpu.pc = cpu.pc.wrapping_add(2);
                let cross = (base & 0xff00) != (addr & 0xff00);
                Operand::AddrCross(addr, cross)
            }

            // Absolute,Y
            AddressingMode::AbsY => {
                let lo = bus.read(cpu.pc) as u16;
                let hi = bus.read(cpu.pc.wrapping_add(1)) as u16;
                let base = (hi << 8) | lo;
                let addr = base.wrapping_add(cpu.y as u16);
                cpu.pc = cpu.pc.wrapping_add(2);
                let cross = (base & 0xff00) != (addr & 0xff00);
                Operand::AddrCross(addr, cross)
            }

            // Indirect (used only for JMP)
            AddressingMode::Ind => {
                let ptr_lo = bus.read(cpu.pc) as u16;
                let ptr_hi = bus.read(cpu.pc.wrapping_add(1)) as u16;
                cpu.pc = cpu.pc.wrapping_add(2);
                let ptr = (ptr_hi << 8) | ptr_lo;
                // 6502 JMP bug: if low byte is 0xFF, wrap around page
                let lo = bus.read(ptr);
                let hi = bus.read((ptr & 0xFF00) | ((ptr + 1) & 0x00FF));
                Operand::Addr((hi as u16) << 8 | (lo as u16))
            }

            // Indexed indirect (Indirect,X)
            AddressingMode::IndX => {
                let zp = bus.read(cpu.pc);
                cpu.pc = cpu.pc.wrapping_add(1);
                let ptr = zp.wrapping_add(cpu.x);
                let lo = bus.read(ptr as u16);
                let hi = bus.read(ptr.wrapping_add(1) as u16);
                Operand::Addr(((hi as u16) << 8) | (lo as u16))
            }

            // Indexed indirect (Indirect),Y
            AddressingMode::IndY => {
                let zp = bus.read(cpu.pc);
                cpu.pc = cpu.pc.wrapping_add(1);
                let lo = bus.read(zp as u16);
                let hi = bus.read(zp.wrapping_add(1) as u16);
                let base = ((hi as u16) << 8) | (lo as u16);
                let addr = base.wrapping_add(cpu.y as u16);
                let cross = (base & 0xff00) != (addr & 0xff00);
                Operand::AddrCross(addr, cross)
            }

            // Relative (for branches)
            AddressingMode::Rel => {
                let offset = bus.read(cpu.pc) as i8;
                cpu.pc = cpu.pc.wrapping_add(1);
                let target = cpu.pc.wrapping_add(offset as u16);
                Operand::Addr(target)
            }
        }
    }
}

macro_rules! table {
    ($table: expr, $bus: ident,
        $( op!($func: ident, $($opcode: expr, $mode: ident),+ $(,)? ); )*
    ) => {
        $(
            $(
                $table[$opcode] = Instruction { name: stringify!($func), exec: $func::<$bus, { AddressingMode::$mode }> };
            )*
        )*
    };
}

pub struct Instruction<B: Bus> {
    pub name: &'static str,
    pub exec: OpFn<B>,
}

impl<B: Bus> Instruction<B> {
    const fn nop() -> Self {
        Self {
            name: "nop",
            exec: nop::<B, { AddressingMode::IMP }>,
        }
    }
}

pub const fn make_op_lookup<B: Bus>() -> OpLookUp<B> {
    let mut table: OpLookUp<B> = unsafe {
        let mut table_inner: [MaybeUninit<Instruction<B>>; 256] =
            MaybeUninit::uninit().assume_init();

        let mut i = 0;
        while i < 256 {
            table_inner[i].as_mut_ptr().write(Instruction::nop());
            i += 1;
        }

        std::mem::transmute(table_inner)
    };

    table! (
        table, B,


        op!(
            adc,
            0x69, IMM,
            0x65, ZP,
            0x75, ZPX,
            0x6D, ABS,
            0x7D, ABSX,
            0x79, ABSY,
            0x61, INDX,
            0x71, INDY
        );
        op!(
            and,
            0x29, IMM,
            0x25, ZP,
            0x35, ZPX,
            0x2D, ABS,
            0x3D, ABSX,
            0x39, ABSY,
            0x21, INDX,
            0x31, INDY
        );
        op!(
            asl,
            0x0a, ACC,
            0x06, ZP,
            0x16, ZPX,
            0x0e, ABS,
            0x1e, ABSX
        );

        op!(bcc, 0x90, REL);
        op!(bcs, 0xb0, REL);
        op!(beq, 0xf0, REL);
        op!(bit, 0x24, ZP, 0x2c, ABS);
        op!(bmi, 0x30, REL);
        op!(bne, 0xd0, REL);
        op!(bpl, 0x10, REL);
        op!(brk, 0x00, IMP);
        op!(bvc, 0x50, REL);
        op!(bvs, 0x70, REL);
        op!(clc, 0x18, IMP);
        op!(cld, 0xd8, IMP);
        op!(cli, 0x58, IMP);
        op!(clv, 0xb8, IMP);

        op!(
            cmp,
            0xc9, IMM,
            0xc5, ZP,
            0xd5, ZPX,
            0xcd, ABS,
            0xdd, ABSX,
            0xd9, ABSY,
            0xc1, INDX,
            0xd1, INDY
        );

        op!(
            cpx,
            0xe0, IMM,
            0xe4, ZP,
            0xec, ABS
        );

        op!(
            cpy,
            0xc0, IMM,
            0xc4, ZP,
            0xcc, ABS
        );

        op!(
            dec,
            0xc6, ZP,
            0xd6, ZPX,
            0xce, ABS,
            0xde, ABSX
        );

        op!(dex, 0xca, IMP);
        op!(dey, 0x88, IMP);

        op!(
            eor,
            0x49, IMM,
            0x45, ZP,
            0x55, ZPX,
            0x4d, ABS,
            0x5d, ABSX,
            0x59, ABSY,
            0x41, INDX,
            0x51, INDY
        );

        op!(
            inc,
            0xe6, ZP,
            0xf6, ZPX,
            0xee, ABS,
            0xfe, ABSX
        );

        op!(inx, 0xe8, IMP);
        op!(iny, 0xc8, IMP);
        op!(jmp, 0x4c, ABS, 0x6c, IND);
        op!(jsr, 0x20, ABS);

        op!(
            lda,
            0xa9, IMM,
            0xa5, ZP,
            0xb5, ZPX,
            0xad, ABS,
            0xbd, ABSX,
            0xb9, ABSY,
            0xa1, INDX,
            0xb1, INDY
        );

        op!(
            ldx,
            0xa2, IMM,
            0xa6, ZP,
            0xb6, ZPY,
            0xae, ABS,
            0xbe, ABSY
        );

        op!(
            ldy,
            0xa0, IMM,
            0xa4, ZP,
            0xb4, ZPX,
            0xac, ABS,
            0xbc, ABSX
        );

        op!(
            lsr,
            0x4a, ACC,
            0x46, ZP,
            0x56, ZPX,
            0x4e, ABS,
            0x5e, ABSX
        );

        op!(nop, 0xea, IMP);

        op!(
            ora,
            0x09, IMM,
            0x05, ZP,
            0x15, ZPX,
            0x0d, ABS,
            0x1d, ABSX,
            0x19, ABSY,
            0x01, INDX,
            0x11, INDY
        );

        op!(pha, 0x48, IMP);
        op!(php, 0x08, IMP);
        op!(pla, 0x68, IMP);
        op!(plp, 0x28, IMP);

        op!(
            rol,
            0x2a, ACC,
            0x26, ZP,
            0x36, ZPX,
            0x2e, ABS,
            0x3e, ABSX
        );

        op!(
            ror,
            0x6a, ACC,
            0x66, ZP,
            0x76, ZPX,
            0x6e, ABS,
            0x7e, ABSX
        );

        op!(rti, 0x40, IMP);
        op!(rts, 0x60, IMP);

        op!(
            sbc,
            0xe9, IMM,
            0xe5, ZP,
            0xf5, ZPX,
            0xed, ABS,
            0xfd, ABSX,
            0xf9, ABSY,
            0xe1, INDX,
            0xf1, INDY
        );

        op!(sec, 0x38, IMP);
        op!(sed, 0xf8, IMP);
        op!(sei, 0x78, IMP);

        op!(
            sta,
            0x85, ZP,
            0x95, ZPX,
            0x8d, ABS,
            0x9d, ABSX,
            0x99, ABSY,
            0x81, INDX,
            0x91, INDY
        );

        op!(
            stx,
            0x86, ZP,
            0x96, ZPY,
            0x8e, ABS
        );

        op!(
            sty,
            0x84, ZP,
            0x94, ZPX,
            0x8c, ABS
        );

        op!(tax, 0xaa, IMP);
        op!(tay, 0xa8, IMP);
        op!(tsx, 0xba, IMP);
        op!(txa, 0x8a, IMP);
        op!(txs, 0x9a, IMP);
        op!(tya, 0x98, IMP);
    );

    table
}
