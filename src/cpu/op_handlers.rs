use crate::{
    bus::Bus,
    cpu::{AddressingMode, Cpu, Operand, Status},
};

#[inline(always)]
pub(super) fn adc<B: Bus, const MODE: u8>(cpu: &mut Cpu, bus: &mut B) {
    let mode = unsafe { AddressingMode::from_u8_unchecked(MODE) };

    let operand = match mode.decode_operand(cpu, bus) {
        Operand::Immediate(val) => val,
        Operand::Addr(addr) => bus.read(addr),
        Operand::AddrCross(addr, crossed) => {
            *cpu.cycle += crossed as i64;
            bus.read(addr)
        }
        _ => unsafe { std::hint::unreachable_unchecked() },
    };

    let old_val = cpu.a;
    let carry = cpu.status.is_set(Status::CARRY) as u16;

    let wide = old_val as u16 + operand as u16 + carry;
    let new_val = wide as u8;

    cpu.a = new_val;

    let mut flag = 0;

    flag |= (wide > 0xff) as u8 * Status::CARRY;

    flag |= (new_val == 0) as u8 * Status::ZERO;

    flag |= new_val & 0x80;

    flag |= (((old_val ^ new_val) & (operand ^ new_val) & 0x80) != 0) as u8
        * Status::OVERFLOW;

    cpu.status.remove(Status::CZVN_MASK);
    cpu.status.insert(flag);

    *cpu.cycle += mode.base_cycles();
}

#[inline(always)]
pub(super) fn and<B: Bus, const MODE: u8>(cpu: &mut Cpu, bus: &mut B) {
    let mode = unsafe { AddressingMode::from_u8_unchecked(MODE) };

    let operand = match mode.decode_operand(cpu, bus) {
        Operand::Immediate(imm) => imm,
        Operand::Addr(addr) => bus.read(addr),
        Operand::AddrCross(addr, crossed) => {
            *cpu.cycle += crossed as i64;
            bus.read(addr)
        }
        _ => unsafe { std::hint::unreachable_unchecked() },
    };

    let resultt = cpu.a & operand;
    cpu.a = resultt;

    let mut flag = 0;
    flag |= (resultt == 0) as u8 * Status::ZERO;
    flag |= resultt & 0x80;

    cpu.status.remove(Status::ZERO | Status::NEGATIVE);
    cpu.status.insert(flag);

    *cpu.cycle += mode.base_cycles();
}

#[inline(always)]
pub(super) fn asl<B: Bus, const MODE: u8>(cpu: &mut Cpu, bus: &mut B) {
    let mode = unsafe { AddressingMode::from_u8_unchecked(MODE) };

    let op = mode.decode_operand(cpu, bus);
    let operand = match op {
        Operand::Acc(acc) => acc,
        Operand::Addr(addr) => bus.read(addr),
        Operand::AddrCross(addr, _) => bus.read(addr),
        _ => unsafe { std::hint::unreachable_unchecked() },
    };

    let result = operand.wrapping_shl(1);
    op.write_operand(cpu, bus, result);

    let mut flag = 0;
    flag |= ((operand & 0x80) != 0) as u8 * Status::CARRY;
    flag |= (result == 0) as u8 * Status::ZERO;
    flag |= result & 0x80;

    cpu.status
        .remove(Status::CARRY | Status::ZERO | Status::NEGATIVE);
    cpu.status.insert(flag);

    *cpu.cycle += match mode {
        AddressingMode::Acc => 2,
        AddressingMode::Zp => 5,
        AddressingMode::ZpX => 6,
        AddressingMode::Abs => 6,
        AddressingMode::AbsX => 7,
        _ => unsafe { std::hint::unreachable_unchecked() },
    };
}

#[inline(always)]
pub(super) fn bcc<B: Bus, const MODE: u8>(cpu: &mut Cpu, bus: &mut B) {
    let mode = unsafe { AddressingMode::from_u8_unchecked(MODE) };

    let target = match mode.decode_operand(cpu, bus) {
        Operand::Addr(addr) => addr,
        _ => unsafe { std::hint::unreachable_unchecked() },
    };

    if !cpu.status.is_set(Status::CARRY) {
        let page_cross = (cpu.pc & 0xff00) != (target & 0xff00);
        cpu.pc = target;
        *cpu.cycle += 1 + page_cross as i64;
    }

    *cpu.cycle += mode.base_cycles();
}

#[inline(always)]
pub(super) fn bcs<B: Bus, const MODE: u8>(cpu: &mut Cpu, bus: &mut B) {
    let mode = unsafe { AddressingMode::from_u8_unchecked(MODE) };

    let target = match mode.decode_operand(cpu, bus) {
        Operand::Addr(addr) => addr,
        _ => unsafe { std::hint::unreachable_unchecked() },
    };

    if cpu.status.is_set(Status::CARRY) {
        let page_cross = (cpu.pc & 0xff00) != (target & 0xff00);
        cpu.pc = target;
        *cpu.cycle += 1 + page_cross as i64;
    }

    *cpu.cycle += mode.base_cycles();
}

#[inline(always)]
pub(super) fn beq<B: Bus, const MODE: u8>(cpu: &mut Cpu, bus: &mut B) {
    let mode = unsafe { AddressingMode::from_u8_unchecked(MODE) };

    let target = match mode.decode_operand(cpu, bus) {
        Operand::Addr(addr) => addr,
        _ => unsafe { std::hint::unreachable_unchecked() },
    };

    if cpu.status.is_set(Status::ZERO) {
        let page_cross = (cpu.pc & 0xff00) != (target & 0xff00);
        cpu.pc = target;
        *cpu.cycle += 1 + page_cross as i64;
    }

    *cpu.cycle += mode.base_cycles();
}

#[inline(always)]
pub(super) fn bit<B: Bus, const MODE: u8>(cpu: &mut Cpu, bus: &mut B) {
    let mode = unsafe { AddressingMode::from_u8_unchecked(MODE) };

    let op = match mode.decode_operand(cpu, bus) {
        Operand::Addr(addr) => bus.read(addr),
        _ => unsafe { std::hint::unreachable_unchecked() },
    };

    let result = cpu.a & op;

    let mut flags = 0;
    flags |= (result == 0) as u8 * Status::ZERO;
    flags |= ((op & 0x20) != 0) as u8 * Status::OVERFLOW;
    flags |= ((op & 0x80) != 0) as u8 * Status::NEGATIVE;

    cpu.status
        .remove(Status::ZERO | Status::OVERFLOW | Status::NEGATIVE);
    cpu.status.insert(flags);

    *cpu.cycle += mode.base_cycles();
}

#[inline(always)]
pub(super) fn bmi<B: Bus, const MODE: u8>(cpu: &mut Cpu, bus: &mut B) {
    let mode = unsafe { AddressingMode::from_u8_unchecked(MODE) };

    let target = match mode.decode_operand(cpu, bus) {
        Operand::Addr(addr) => addr,
        _ => unsafe { std::hint::unreachable_unchecked() },
    };

    if cpu.status.is_set(Status::NEGATIVE) {
        let page_cross = (cpu.pc & 0xff00) != (target & 0xff00);
        cpu.pc = target;
        *cpu.cycle += 1 + page_cross as i64;
    }

    *cpu.cycle += mode.base_cycles();
}

#[inline(always)]
pub(super) fn bne<B: Bus, const MODE: u8>(cpu: &mut Cpu, bus: &mut B) {
    let mode = unsafe { AddressingMode::from_u8_unchecked(MODE) };

    let target = match mode.decode_operand(cpu, bus) {
        Operand::Addr(addr) => addr,
        _ => unsafe { std::hint::unreachable_unchecked() },
    };

    if !cpu.status.is_set(Status::ZERO) {
        let page_cross = (cpu.pc & 0xff00) != (target & 0xff00);
        cpu.pc = target;
        *cpu.cycle += 1 + page_cross as i64;
    }

    *cpu.cycle += mode.base_cycles();
}

#[inline(always)]
pub(super) fn bpl<B: Bus, const MODE: u8>(cpu: &mut Cpu, bus: &mut B) {
    let mode = unsafe { AddressingMode::from_u8_unchecked(MODE) };

    let target = match mode.decode_operand(cpu, bus) {
        Operand::Addr(addr) => addr,
        _ => unsafe { std::hint::unreachable_unchecked() },
    };

    if !cpu.status.is_set(Status::NEGATIVE) {
        let page_cross = (cpu.pc & 0xff00) != (target & 0xff00);
        cpu.pc = target;
        *cpu.cycle += 1 + page_cross as i64;
    }

    *cpu.cycle += mode.base_cycles();
}

#[inline(always)]
pub(super) fn brk<B: Bus, const MODE: u8>(cpu: &mut Cpu, bus: &mut B) {
    let pc = cpu.pc.wrapping_add(1);

    // push pc
    cpu.push(bus, ((pc >> 8) & 0xff) as u8);
    cpu.push(bus, (pc & 0xff) as u8);

    // push flags
    cpu.push(bus, cpu.status.bits() | Status::BREAK);
    cpu.status.insert(Status::INTERRUPT_DISABLE);

    let lo = bus.read(0xfffe) as u16;
    let hi = bus.read(0xffff) as u16;
    cpu.pc = (hi << 8) | lo;

    *cpu.cycle += 7;
}

#[inline(always)]
pub(super) fn bvc<B: Bus, const MODE: u8>(cpu: &mut Cpu, bus: &mut B) {
    let mode = unsafe { AddressingMode::from_u8_unchecked(MODE) };

    let target = match mode.decode_operand(cpu, bus) {
        Operand::Addr(addr) => addr,
        _ => unsafe { std::hint::unreachable_unchecked() },
    };

    if !cpu.status.is_set(Status::OVERFLOW) {
        let page_cross = (cpu.pc & 0xff00) != (target & 0xff00);
        cpu.pc = target;
        *cpu.cycle += 1 + page_cross as i64;
    }

    *cpu.cycle += mode.base_cycles();
}

#[inline(always)]
pub(super) fn bvs<B: Bus, const MODE: u8>(cpu: &mut Cpu, bus: &mut B) {
    let mode = unsafe { AddressingMode::from_u8_unchecked(MODE) };

    let target = match mode.decode_operand(cpu, bus) {
        Operand::Addr(addr) => addr,
        _ => unsafe { std::hint::unreachable_unchecked() },
    };

    if cpu.status.is_set(Status::OVERFLOW) {
        let page_cross = (cpu.pc & 0xff00) != (target & 0xff00);
        cpu.pc = target;
        *cpu.cycle += 1 + page_cross as i64;
    }

    *cpu.cycle += mode.base_cycles();
}

#[inline(always)]
pub(super) fn clc<B: Bus, const MODE: u8>(cpu: &mut Cpu, _: &mut B) {
    let mode = unsafe { AddressingMode::from_u8_unchecked(MODE) };

    cpu.status.set(Status::CARRY, false);

    *cpu.cycle += mode.base_cycles();
}

#[inline(always)]
pub(super) fn cld<B: Bus, const MODE: u8>(cpu: &mut Cpu, _: &mut B) {
    let mode = unsafe { AddressingMode::from_u8_unchecked(MODE) };

    cpu.status.set(Status::DECIMAL, false);

    *cpu.cycle += mode.base_cycles();
}

#[inline(always)]
pub(super) fn cli<B: Bus, const MODE: u8>(cpu: &mut Cpu, _: &mut B) {
    let mode = unsafe { AddressingMode::from_u8_unchecked(MODE) };

    cpu.status.set(Status::INTERRUPT_DISABLE, false);

    *cpu.cycle += mode.base_cycles();
}

#[inline(always)]
pub(super) fn clv<B: Bus, const MODE: u8>(cpu: &mut Cpu, _: &mut B) {
    let mode = unsafe { AddressingMode::from_u8_unchecked(MODE) };

    cpu.status.set(Status::OVERFLOW, false);

    *cpu.cycle += mode.base_cycles();
}

#[inline(always)]
pub(super) fn cmp<B: Bus, const MODE: u8>(cpu: &mut Cpu, bus: &mut B) {
    let mode = unsafe { AddressingMode::from_u8_unchecked(MODE) };

    let op = match mode.decode_operand(cpu, bus) {
        Operand::Immediate(imm) => imm,
        Operand::Addr(addr) => bus.read(addr),
        Operand::AddrCross(addr, crossed) => {
            *cpu.cycle += crossed as i64;
            bus.read(addr)
        }
        _ => unsafe { std::hint::unreachable_unchecked() },
    };

    let a = cpu.a;
    let result = a.wrapping_sub(op);

    let mut flags = 0;
    flags |= (a >= op) as u8 * Status::CARRY;
    flags |= (a == op) as u8 * Status::ZERO;
    flags |= (result & 0x80 != 0) as u8 * Status::NEGATIVE;

    cpu.status
        .remove(Status::CARRY | Status::ZERO | Status::NEGATIVE);
    cpu.status.insert(flags);

    *cpu.cycle += mode.base_cycles();
}

#[inline(always)]
pub(super) fn cpx<B: Bus, const MODE: u8>(cpu: &mut Cpu, bus: &mut B) {
    let mode = unsafe { AddressingMode::from_u8_unchecked(MODE) };

    let op = match mode.decode_operand(cpu, bus) {
        Operand::Immediate(imm) => imm,
        Operand::Addr(addr) => bus.read(addr),
        _ => unsafe { std::hint::unreachable_unchecked() },
    };

    let x = cpu.x;
    let result = x.wrapping_sub(op);

    let mut flags = 0;
    flags |= (x >= op) as u8 * Status::CARRY;
    flags |= (x == op) as u8 * Status::ZERO;
    flags |= (result & 0x80 != 0) as u8 * Status::NEGATIVE;

    cpu.status
        .remove(Status::CARRY | Status::ZERO | Status::NEGATIVE);
    cpu.status.insert(flags);

    *cpu.cycle += mode.base_cycles();
}

#[inline(always)]
pub(super) fn cpy<B: Bus, const MODE: u8>(cpu: &mut Cpu, bus: &mut B) {
    let mode = unsafe { AddressingMode::from_u8_unchecked(MODE) };

    let op = match mode.decode_operand(cpu, bus) {
        Operand::Immediate(imm) => imm,
        Operand::Addr(addr) => bus.read(addr),
        _ => unsafe { std::hint::unreachable_unchecked() },
    };

    let y = cpu.y;
    let result = y.wrapping_sub(op);

    let mut flags = 0;
    flags |= (y >= op) as u8 * Status::CARRY;
    flags |= (y == op) as u8 * Status::ZERO;
    flags |= (result & 0x80 != 0) as u8 * Status::NEGATIVE;

    cpu.status
        .remove(Status::CARRY | Status::ZERO | Status::NEGATIVE);
    cpu.status.insert(flags);

    *cpu.cycle += mode.base_cycles();
}

#[inline(always)]
pub(super) fn dec<B: Bus, const MODE: u8>(cpu: &mut Cpu, bus: &mut B) {
    let mode = unsafe { AddressingMode::from_u8_unchecked(MODE) };

    let op = mode.decode_operand(cpu, bus);
    let operand = match op {
        Operand::Addr(addr) | Operand::AddrCross(addr, _) => bus.read(addr),
        _ => unsafe { std::hint::unreachable_unchecked() },
    };

    let result = operand.wrapping_sub(1);

    op.write_operand(cpu, bus, result);

    let mut flags = 0;
    flags |= (result == 0) as u8 * Status::ZERO;
    flags |= (result & 0x80 != 0) as u8 * Status::NEGATIVE;

    cpu.status.remove(Status::ZERO | Status::NEGATIVE);
    cpu.status.insert(flags);

    *cpu.cycle += match mode {
        AddressingMode::Zp => 5,
        AddressingMode::ZpX => 6,
        AddressingMode::Abs => 6,
        AddressingMode::AbsX => 7,
        _ => unsafe { std::hint::unreachable_unchecked() },
    };
}

#[inline(always)]
pub(super) fn dex<B: Bus, const MODE: u8>(cpu: &mut Cpu, _: &mut B) {
    let mode = unsafe { AddressingMode::from_u8_unchecked(MODE) };

    cpu.x -= 1;
    let result = cpu.x;

    let mut flags = 0;
    flags |= (result == 0) as u8 * Status::CARRY;
    flags |= (result & 0x80 != 0) as u8 * Status::NEGATIVE;

    cpu.status.remove(Status::ZERO | Status::NEGATIVE);
    cpu.status.insert(flags);

    *cpu.cycle += mode.base_cycles();
}

#[inline(always)]
pub(super) fn dey<B: Bus, const MODE: u8>(cpu: &mut Cpu, _: &mut B) {
    let mode = unsafe { AddressingMode::from_u8_unchecked(MODE) };

    cpu.y -= 1;
    let result = cpu.y;

    let mut flags = 0;
    flags |= (result == 0) as u8 * Status::CARRY;
    flags |= (result & 0x80 != 0) as u8 * Status::NEGATIVE;

    cpu.status.remove(Status::ZERO | Status::NEGATIVE);
    cpu.status.insert(flags);

    *cpu.cycle += mode.base_cycles();
}

#[inline(always)]
pub(super) fn eor<B: Bus, const MODE: u8>(cpu: &mut Cpu, bus: &mut B) {
    let mode = unsafe { AddressingMode::from_u8_unchecked(MODE) };

    let operand = match mode.decode_operand(cpu, bus) {
        Operand::Immediate(imm) => imm,
        Operand::Addr(addr) => bus.read(addr),
        Operand::AddrCross(addr, crossed) => {
            *cpu.cycle += crossed as i64;
            bus.read(addr)
        }
        _ => unsafe { std::hint::unreachable_unchecked() },
    };

    cpu.a ^= operand;
    let result = cpu.a;

    let mut flag = 0;
    flag |= (result == 0) as u8 * Status::ZERO;
    flag |= (result & 0x80 != 0) as u8 * Status::NEGATIVE;

    cpu.status.remove(Status::ZERO | Status::NEGATIVE);
    cpu.status.insert(flag);

    *cpu.cycle += mode.base_cycles();
}

#[inline(always)]
pub(super) fn inc<B: Bus, const MODE: u8>(cpu: &mut Cpu, bus: &mut B) {
    let mode = unsafe { AddressingMode::from_u8_unchecked(MODE) };

    let op = mode.decode_operand(cpu, bus);
    let operand = match op {
        Operand::Addr(addr) | Operand::AddrCross(addr, _) => bus.read(addr),
        _ => unsafe { std::hint::unreachable_unchecked() },
    };

    let result = operand.wrapping_add(1);

    op.write_operand(cpu, bus, result);
    let mut flags = 0;
    flags |= (result == 0) as u8 * Status::ZERO;
    flags |= (result & 0x80 != 0) as u8 * Status::NEGATIVE;

    cpu.status.remove(Status::ZERO | Status::NEGATIVE);
    cpu.status.insert(flags);

    *cpu.cycle += match mode {
        AddressingMode::Zp => 5,
        AddressingMode::ZpX => 6,
        AddressingMode::Abs => 6,
        AddressingMode::AbsX => 7,
        _ => unsafe { std::hint::unreachable_unchecked() },
    };
}

#[inline(always)]
pub(super) fn inx<B: Bus, const MODE: u8>(cpu: &mut Cpu, _: &mut B) {
    let mode = unsafe { AddressingMode::from_u8_unchecked(MODE) };

    cpu.x = cpu.x.wrapping_add(1);
    let result = cpu.x;

    let mut flags = 0;
    flags |= (result == 0) as u8 * Status::ZERO;
    flags |= (result & 0x80 != 0) as u8 * Status::NEGATIVE;

    cpu.status.remove(Status::ZERO | Status::NEGATIVE);
    cpu.status.insert(flags);

    *cpu.cycle += mode.base_cycles();
}

#[inline(always)]
pub(super) fn iny<B: Bus, const MODE: u8>(cpu: &mut Cpu, _: &mut B) {
    let mode = unsafe { AddressingMode::from_u8_unchecked(MODE) };

    cpu.y = cpu.y.wrapping_add(1);
    let result = cpu.y;

    let mut flags = 0;
    flags |= (result == 0) as u8 * Status::ZERO;
    flags |= (result & 0x80 != 0) as u8 * Status::NEGATIVE;

    cpu.status.remove(Status::ZERO | Status::NEGATIVE);
    cpu.status.insert(flags);

    *cpu.cycle += mode.base_cycles();
}

#[inline(always)]
pub(super) fn jmp<B: Bus, const MODE: u8>(cpu: &mut Cpu, bus: &mut B) {
    let mode = unsafe { AddressingMode::from_u8_unchecked(MODE) };

    let operand = match mode.decode_operand(cpu, bus) {
        Operand::Addr(addr) => addr,
        _ => unsafe { std::hint::unreachable_unchecked() },
    };

    cpu.pc = operand;

    *cpu.cycle += match mode {
        AddressingMode::Abs => 3,
        AddressingMode::Ind => 5,
        _ => unsafe { std::hint::unreachable_unchecked() },
    };
}

#[inline(always)]
pub(super) fn jsr<B: Bus, const MODE: u8>(cpu: &mut Cpu, bus: &mut B) {
    let mode = unsafe { AddressingMode::from_u8_unchecked(MODE) };

    let operand = match mode.decode_operand(cpu, bus) {
        Operand::Addr(addr) => addr,
        _ => unsafe { std::hint::unreachable_unchecked() },
    };

    let pc = cpu.pc;
    cpu.push(bus, ((pc - 1) >> 8) as u8);
    cpu.push(bus, (pc - 1) as u8);
    cpu.pc = operand;

    *cpu.cycle += match mode {
        AddressingMode::Abs => 6,
        _ => unsafe { std::hint::unreachable_unchecked() },
    };
}

#[inline(always)]
pub(super) fn lda<B: Bus, const MODE: u8>(cpu: &mut Cpu, bus: &mut B) {
    let mode = unsafe { AddressingMode::from_u8_unchecked(MODE) };
    println!("{mode:?}");

    let operand = match mode.decode_operand(cpu, bus) {
        Operand::Addr(addr) => bus.read(addr),
        Operand::AddrCross(addr, crossed) => {
            *cpu.cycle += crossed as i64;
            bus.read(addr)
        }
        Operand::Immediate(imm) => imm,
        _ => unsafe { std::hint::unreachable_unchecked() },
    };

    cpu.a = operand;

    let mut flag = 0;
    flag |= (operand == 0) as u8 * Status::ZERO;
    flag |= (operand & 0x80 != 0) as u8 * Status::NEGATIVE;

    cpu.status.remove(Status::ZERO | Status::NEGATIVE);
    cpu.status.insert(flag);

    *cpu.cycle += mode.base_cycles();
}

#[inline(always)]
pub(super) fn ldx<B: Bus, const MODE: u8>(cpu: &mut Cpu, bus: &mut B) {
    let mode = unsafe { AddressingMode::from_u8_unchecked(MODE) };

    let operand = match mode.decode_operand(cpu, bus) {
        Operand::Addr(addr) => bus.read(addr),
        Operand::AddrCross(addr, crossed) => {
            *cpu.cycle += crossed as i64;
            bus.read(addr)
        }
        Operand::Immediate(imm) => imm,
        _ => unsafe { std::hint::unreachable_unchecked() },
    };

    cpu.x = operand;

    let mut flag = 0;
    flag |= (operand == 0) as u8 * Status::ZERO;
    flag |= (operand & 0x80 != 0) as u8 * Status::NEGATIVE;

    cpu.status.remove(Status::ZERO | Status::NEGATIVE);
    cpu.status.insert(flag);

    *cpu.cycle += mode.base_cycles();
}

#[inline(always)]
pub(super) fn ldy<B: Bus, const MODE: u8>(cpu: &mut Cpu, bus: &mut B) {
    let mode = unsafe { AddressingMode::from_u8_unchecked(MODE) };

    let operand = match mode.decode_operand(cpu, bus) {
        Operand::Addr(addr) => bus.read(addr),
        Operand::AddrCross(addr, crossed) => {
            *cpu.cycle += crossed as i64;
            bus.read(addr)
        }
        Operand::Immediate(imm) => imm,
        _ => unsafe { std::hint::unreachable_unchecked() },
    };

    cpu.y = operand;

    let mut flag = 0;
    flag |= (operand == 0) as u8 * Status::ZERO;
    flag |= (operand & 0x80 != 0) as u8 * Status::NEGATIVE;

    cpu.status.remove(Status::ZERO | Status::NEGATIVE);
    cpu.status.insert(flag);

    *cpu.cycle += mode.base_cycles();
}

#[inline(always)]
pub(super) fn lsr<B: Bus, const MODE: u8>(cpu: &mut Cpu, bus: &mut B) {
    let mode = unsafe { AddressingMode::from_u8_unchecked(MODE) };
    let op = mode.decode_operand(cpu, bus);
    let operand = match op {
        Operand::Acc(acc) => acc,
        Operand::Addr(addr) => bus.read(addr),
        Operand::AddrCross(addr, _) => bus.read(addr),
        _ => unsafe { std::hint::unreachable_unchecked() },
    };

    let result = operand.wrapping_shr(1);
    op.write_operand(cpu, bus, result);

    let mut flag = 0;
    flag |= (operand & 0x01 != 0) as u8 * Status::CARRY;
    flag |= (result == 0) as u8 * Status::ZERO;
    flag |= result & 0x80;

    cpu.status
        .remove(Status::CARRY | Status::ZERO | Status::NEGATIVE);
    cpu.status.insert(flag);

    *cpu.cycle += match mode {
        AddressingMode::Acc => 2,
        AddressingMode::Zp => 5,
        AddressingMode::ZpX => 6,
        AddressingMode::Abs => 6,
        AddressingMode::AbsX => 7,
        _ => unsafe { std::hint::unreachable_unchecked() },
    };
}

#[inline(always)]
pub(super) fn nop<B: Bus, const MODE: u8>(cpu: &mut Cpu, _: &mut B) {
    let mode = unsafe { AddressingMode::from_u8_unchecked(MODE) };
    *cpu.cycle += mode.base_cycles();
}

#[inline(always)]
pub(super) fn ora<B: Bus, const MODE: u8>(cpu: &mut Cpu, bus: &mut B) {
    let mode = unsafe { AddressingMode::from_u8_unchecked(MODE) };
    let op = mode.decode_operand(cpu, bus);
    let operand = match op {
        Operand::Immediate(imm) => imm,
        Operand::Addr(addr) => bus.read(addr),
        Operand::AddrCross(addr, crossed) => {
            *cpu.cycle += crossed as i64;
            bus.read(addr)
        }
        _ => unsafe { std::hint::unreachable_unchecked() },
    };

    let result = cpu.a | operand;
    cpu.a = result;

    let mut flag = 0;
    flag |= (result == 0) as u8 * Status::ZERO;
    flag |= result & 0x80;

    cpu.status.remove(Status::ZERO | Status::NEGATIVE);
    cpu.status.insert(flag);

    *cpu.cycle += mode.base_cycles();
}

#[inline(always)]
pub(super) fn pha<B: Bus, const MODE: u8>(cpu: &mut Cpu, bus: &mut B) {
    cpu.push(bus, cpu.a);
    *cpu.cycle += 3;
}

#[inline(always)]
pub(super) fn php<B: Bus, const MODE: u8>(cpu: &mut Cpu, bus: &mut B) {
    cpu.push(bus, cpu.status.bits() | Status::BREAK);
    *cpu.cycle += 3;
}

#[inline(always)]
pub(super) fn pla<B: Bus, const MODE: u8>(cpu: &mut Cpu, bus: &mut B) {
    cpu.a = cpu.pop(bus);

    let mut flag = 0;
    flag |= (cpu.a == 0) as u8 * Status::ZERO;
    flag |= (cpu.a & 0x80 != 0) as u8 * Status::NEGATIVE;

    cpu.status.remove(Status::ZERO | Status::NEGATIVE);
    cpu.status.insert(flag);

    *cpu.cycle += 4;
}

#[inline(always)]
pub(super) fn plp<B: Bus, const MODE: u8>(cpu: &mut Cpu, bus: &mut B) {
    let status = cpu.pop(bus);
    cpu.status =
        Status::from_bits_truncate((status & !Status::BREAK) | Status::UNUSED);
    *cpu.cycle += 4;
}

#[inline(always)]
pub(super) fn rol<B: Bus, const MODE: u8>(cpu: &mut Cpu, bus: &mut B) {
    let mode = unsafe { AddressingMode::from_u8_unchecked(MODE) };
    let op = mode.decode_operand(cpu, bus);
    let operand = match op {
        Operand::Acc(acc) => acc,
        Operand::Addr(addr) => bus.read(addr),
        Operand::AddrCross(addr, _) => bus.read(addr),
        _ => unsafe { std::hint::unreachable_unchecked() },
    };

    let carry = cpu.status.is_set(Status::CARRY) as u8;
    let result = (operand << 1) | carry;
    op.write_operand(cpu, bus, result);

    let mut flag = 0;
    flag |= (operand & 0x80 != 0) as u8 * Status::CARRY;
    flag |= (result == 0) as u8 * Status::ZERO;
    flag |= result & 0x80;

    cpu.status
        .remove(Status::CARRY | Status::ZERO | Status::NEGATIVE);
    cpu.status.insert(flag);

    *cpu.cycle += match mode {
        AddressingMode::Acc => 2,
        AddressingMode::Zp => 5,
        AddressingMode::ZpX => 6,
        AddressingMode::Abs => 6,
        AddressingMode::AbsX => 7,
        _ => unsafe { std::hint::unreachable_unchecked() },
    };
}

#[inline(always)]
pub(super) fn ror<B: Bus, const MODE: u8>(cpu: &mut Cpu, bus: &mut B) {
    let mode = unsafe { AddressingMode::from_u8_unchecked(MODE) };
    let op = mode.decode_operand(cpu, bus);
    let operand = match op {
        Operand::Acc(acc) => acc,
        Operand::Addr(addr) => bus.read(addr),
        Operand::AddrCross(addr, _) => bus.read(addr),
        _ => unsafe { std::hint::unreachable_unchecked() },
    };

    let carry = cpu.status.is_set(Status::CARRY) as u8;
    let result = (operand >> 1) | (carry << 7);
    op.write_operand(cpu, bus, result);

    let mut flag = 0;
    flag |= (operand & 0x01 != 0) as u8 * Status::CARRY;
    flag |= (result == 0) as u8 * Status::ZERO;
    flag |= result & 0x80;

    cpu.status
        .remove(Status::CARRY | Status::ZERO | Status::NEGATIVE);
    cpu.status.insert(flag);

    *cpu.cycle += match mode {
        AddressingMode::Acc => 2,
        AddressingMode::Zp => 5,
        AddressingMode::ZpX => 6,
        AddressingMode::Abs => 6,
        AddressingMode::AbsX => 7,
        _ => unsafe { std::hint::unreachable_unchecked() },
    };
}

#[inline(always)]
pub(super) fn rti<B: Bus, const MODE: u8>(cpu: &mut Cpu, bus: &mut B) {
    let status = cpu.pop(bus);
    cpu.status =
        Status::from_bits_truncate((status & !Status::BREAK) | Status::UNUSED);
    let lo = cpu.pop(bus) as u16;
    let hi = cpu.pop(bus) as u16;
    cpu.pc = (hi << 8) | lo;

    *cpu.cycle += 6;
}

#[inline(always)]
pub(super) fn rts<B: Bus, const MODE: u8>(cpu: &mut Cpu, bus: &mut B) {
    let lo = cpu.pop(bus) as u16;
    let hi = cpu.pop(bus) as u16;
    cpu.pc = ((hi << 8) | lo) + 1;

    *cpu.cycle += 6;
}

#[inline(always)]
pub(super) fn sbc<B: Bus, const MODE: u8>(cpu: &mut Cpu, bus: &mut B) {
    let mode = unsafe { AddressingMode::from_u8_unchecked(MODE) };
    let op = mode.decode_operand(cpu, bus);
    let operand = match op {
        Operand::Immediate(imm) => imm,
        Operand::Addr(addr) => bus.read(addr),
        Operand::AddrCross(addr, crossed) => {
            *cpu.cycle += crossed as i64;
            bus.read(addr)
        }
        _ => unsafe { std::hint::unreachable_unchecked() },
    } ^ 0xff;

    let carry = cpu.status.is_set(Status::CARRY) as u16;
    let result16 = cpu.a as u16 + operand as u16 + carry;
    let result = result16 as u8;
    cpu.a = result;

    let mut flag = 0;
    flag |= (result16 > 0xff) as u8 * Status::CARRY;
    flag |= (result == 0) as u8 * Status::ZERO;
    flag |= result & 0x80;
    flag |= (((cpu.a ^ result) & (operand ^ result) & 0x80) != 0) as u8
        * Status::OVERFLOW;

    cpu.status.remove(Status::CZVN_MASK);
    cpu.status.insert(flag);

    *cpu.cycle += mode.base_cycles();
}

#[inline(always)]
pub(super) fn sec<B: Bus, const MODE: u8>(cpu: &mut Cpu, _: &mut B) {
    cpu.status.insert(Status::CARRY);

    *cpu.cycle += 2;
}

#[inline(always)]
pub(super) fn sed<B: Bus, const MODE: u8>(cpu: &mut Cpu, _: &mut B) {
    cpu.status.insert(Status::DECIMAL);

    *cpu.cycle += 2;
}

#[inline(always)]
pub(super) fn sei<B: Bus, const MODE: u8>(cpu: &mut Cpu, _: &mut B) {
    cpu.status.insert(Status::INTERRUPT_DISABLE);

    *cpu.cycle += 2;
}

#[inline(always)]
pub(super) fn sta<B: Bus, const MODE: u8>(cpu: &mut Cpu, bus: &mut B) {
    let mode = unsafe { AddressingMode::from_u8_unchecked(MODE) };
    let op = mode.decode_operand(cpu, bus);
    match op {
        Operand::Addr(addr) => bus.write(addr, cpu.a),
        Operand::AddrCross(addr, _) => bus.write(addr, cpu.a),
        _ => unsafe { std::hint::unreachable_unchecked() },
    }

    *cpu.cycle += match mode {
        AddressingMode::Zp => 3,
        AddressingMode::ZpX => 4,
        AddressingMode::Abs => 4,
        AddressingMode::AbsX => 5,
        AddressingMode::AbsY => 5,
        AddressingMode::IndX => 6,
        AddressingMode::IndY => 6,
        _ => unsafe { std::hint::unreachable_unchecked() },
    };
}

#[inline(always)]
pub(super) fn stx<B: Bus, const MODE: u8>(cpu: &mut Cpu, bus: &mut B) {
    let mode = unsafe { AddressingMode::from_u8_unchecked(MODE) };
    let op = mode.decode_operand(cpu, bus);
    match op {
        Operand::Addr(addr) => bus.write(addr, cpu.x),
        Operand::AddrCross(addr, _) => bus.write(addr, cpu.x),
        _ => unsafe { std::hint::unreachable_unchecked() },
    }

    *cpu.cycle += match mode {
        AddressingMode::Zp => 3,
        AddressingMode::ZpY => 4,
        AddressingMode::Abs => 4,
        _ => unsafe { std::hint::unreachable_unchecked() },
    };
}

#[inline(always)]
pub(super) fn sty<B: Bus, const MODE: u8>(cpu: &mut Cpu, bus: &mut B) {
    let mode = unsafe { AddressingMode::from_u8_unchecked(MODE) };
    let op = mode.decode_operand(cpu, bus);
    match op {
        Operand::Addr(addr) => bus.write(addr, cpu.y),
        Operand::AddrCross(addr, _) => bus.write(addr, cpu.y),
        _ => unsafe { std::hint::unreachable_unchecked() },
    }

    *cpu.cycle += match mode {
        AddressingMode::Zp => 3,
        AddressingMode::ZpY => 4,
        AddressingMode::Abs => 4,
        _ => unsafe { std::hint::unreachable_unchecked() },
    };
}

#[inline(always)]
pub(super) fn tax<B: Bus, const MODE: u8>(cpu: &mut Cpu, _: &mut B) {
    cpu.x = cpu.a;

    let mut flag = 0;
    flag |= (cpu.x == 0) as u8 * Status::ZERO;
    flag |= (cpu.x & 0x80 != 0) as u8 * Status::NEGATIVE;

    cpu.status.remove(Status::ZERO | Status::NEGATIVE);
    cpu.status.insert(flag);

    *cpu.cycle += 2;
}

#[inline(always)]
pub(super) fn tay<B: Bus, const MODE: u8>(cpu: &mut Cpu, _: &mut B) {
    cpu.y = cpu.a;

    let mut flag = 0;
    flag |= (cpu.y == 0) as u8 * Status::ZERO;
    flag |= (cpu.y & 0x80 != 0) as u8 * Status::NEGATIVE;

    cpu.status.remove(Status::ZERO | Status::NEGATIVE);
    cpu.status.insert(flag);

    *cpu.cycle += 2;
}

#[inline(always)]
pub(super) fn tsx<B: Bus, const MODE: u8>(cpu: &mut Cpu, _: &mut B) {
    cpu.x = cpu.sp;

    let mut flag = 0;
    flag |= (cpu.x == 0) as u8 * Status::ZERO;
    flag |= (cpu.x & 0x80 != 0) as u8 * Status::NEGATIVE;

    cpu.status.remove(Status::ZERO | Status::NEGATIVE);
    cpu.status.insert(flag);

    *cpu.cycle += 2;
}

#[inline(always)]
pub(super) fn txa<B: Bus, const MODE: u8>(cpu: &mut Cpu, _: &mut B) {
    cpu.a = cpu.x;

    let mut flag = 0;
    flag |= (cpu.a == 0) as u8 * Status::ZERO;
    flag |= (cpu.a & 0x80 != 0) as u8 * Status::NEGATIVE;

    cpu.status.remove(Status::ZERO | Status::NEGATIVE);
    cpu.status.insert(flag);

    *cpu.cycle += 2;
}

#[inline(always)]
pub(super) fn txs<B: Bus, const MODE: u8>(cpu: &mut Cpu, _: &mut B) {
    cpu.sp = cpu.x;

    let mut flag = 0;
    flag |= (cpu.sp == 0) as u8 * Status::ZERO;
    flag |= (cpu.sp & 0x80 != 0) as u8 * Status::NEGATIVE;

    cpu.status.remove(Status::ZERO | Status::NEGATIVE);
    cpu.status.insert(flag);

    *cpu.cycle += 2;
}

#[inline(always)]
pub(super) fn tya<B: Bus, const MODE: u8>(cpu: &mut Cpu, _: &mut B) {
    cpu.a = cpu.y;

    let mut flag = 0;
    flag |= (cpu.a == 0) as u8 * Status::ZERO;
    flag |= (cpu.a & 0x80 != 0) as u8 * Status::NEGATIVE;

    cpu.status.remove(Status::ZERO | Status::NEGATIVE);
    cpu.status.insert(flag);

    *cpu.cycle += 2;
}
