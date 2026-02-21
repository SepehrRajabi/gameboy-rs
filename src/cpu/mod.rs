use crate::cpu::{
    instructions::{Decoded, Instruction, JumpCondition, R8},
    registers::Registers,
};
use crate::memory::MemoryBus;

mod instructions;
mod registers;

pub struct Cpu {
    registers: Registers,
    bus: MemoryBus,
}

impl Cpu {
    fn execute(&mut self, instruction: Instruction) -> u16 {
        match instruction {
            // --- Control ---
            Instruction::Nop => self.registers.pc,

            Instruction::Halt => {
                // TODO: set halted flag, CPU stops until interrupt
                self.registers.pc
            }

            Instruction::Stop => {
                // TODO: set stopped flag
                self.registers.pc
            }

            Instruction::Di => {
                // TODO: self.ime = false;
                self.registers.pc
            }

            Instruction::Ei => {
                // TODO: self.ime = true;
                self.registers.pc
            }

            // --- 8-bit Loads ---
            Instruction::Ld(dst, src) => {
                let value = self.read_r8_or_hladdr(src);
                match dst {
                    R8::HLAddr => {
                        let addr = self.registers.get_hl();
                        self.bus.write_byte(addr, value);
                    }
                    _ => self.registers.set_r8(dst, value),
                }
                self.registers.pc
            }

            Instruction::LdImm(dst, value) => {
                match dst {
                    R8::HLAddr => {
                        let addr = self.registers.get_hl();
                        self.bus.write_byte(addr, value);
                    }
                    _ => self.registers.set_r8(dst, value),
                }
                self.registers.pc
            }

            Instruction::LdH(offset) => {
                // LDH A, (0xFF00+n) - read from I/O port
                let addr = 0xFF00 | (offset as u16);
                self.registers.a = self.bus.read_byte(addr);
                self.registers.pc
            }

            // --- 16-bit Loads ---
            Instruction::LdR16(reg, value) => {
                self.registers.set_r16(reg, value);
                self.registers.pc
            }

            Instruction::Push(reg) => {
                let value = self.registers.get_r16_stk(reg);
                self.push_stack(value);
                self.registers.pc
            }

            Instruction::Pop(reg) => {
                let value = self.pop_stack();
                self.registers.set_r16_stk(reg, value);
                self.registers.pc
            }

            // --- Jumps ---
            Instruction::Jp(cond, addr) => {
                if addr == u16::MAX && cond == JumpCondition::Always {
                    // JP (HL) - jump to address in HL register (0xE9)
                    self.registers.get_hl()
                } else if self.check_condition(cond) {
                    addr
                } else {
                    self.registers.pc
                }
            }

            Instruction::Jr(cond, offset) => {
                if self.check_condition(cond) {
                    // offset is relative to current PC (which points to instruction after JR)
                    self.registers.pc.wrapping_add(offset as u16)
                } else {
                    self.registers.pc
                }
            }

            Instruction::Call(cond, addr) => {
                if self.check_condition(cond) {
                    self.push_stack(self.registers.pc);
                    addr
                } else {
                    self.registers.pc
                }
            }

            Instruction::Ret(cond) => {
                if self.check_condition(cond) {
                    self.pop_stack()
                } else {
                    self.registers.pc
                }
            }

            Instruction::Rst(addr) => {
                self.push_stack(self.registers.pc);
                addr as u16
            }

            // --- 8-bit ALU ---
            Instruction::Add(src) => {
                // dst is always A on the Game Boy
                let value = self.read_r8_or_hladdr(src);
                self.registers.a = self.add(value);
                self.registers.pc
            }

            Instruction::Adc(src) => {
                let value = self.read_r8_or_hladdr(src);
                self.registers.a = self.adc(value);
                self.registers.pc
            }

            Instruction::Sub(src) => {
                let value = self.read_r8_or_hladdr(src);
                self.registers.a = self.sub(value);
                self.registers.pc
            }

            Instruction::Sbc(src) => {
                let value = self.read_r8_or_hladdr(src);
                self.registers.a = self.sbc(value);
                self.registers.pc
            }

            Instruction::And(src) => {
                let value = self.read_r8_or_hladdr(src);
                self.registers.a = self.and(value);
                self.registers.pc
            }

            Instruction::Or(src) => {
                let value = self.read_r8_or_hladdr(src);
                self.registers.a = self.or(value);
                self.registers.pc
            }

            Instruction::Xor(src) => {
                let value = self.read_r8_or_hladdr(src);
                self.registers.a = self.xor(value);
                self.registers.pc
            }

            Instruction::Cp(src) => {
                // Like SUB but result is discarded, only flags matter
                let value = self.read_r8_or_hladdr(src);
                self.sub(value); // flags are set, result thrown away
                self.registers.pc
            }

            Instruction::Inc(r) => {
                let value = self.read_r8_or_hladdr(r);
                let result = self.inc(value);
                self.write_r8_or_hladdr(r, result);
                self.registers.pc
            }

            Instruction::Dec(r) => {
                let value = self.read_r8_or_hladdr(r);
                let result = self.dec(value);
                self.write_r8_or_hladdr(r, result);
                self.registers.pc
            }

            // --- CB Prefix: Bit Ops ---
            Instruction::Rlc(r) => {
                let value = self.read_r8_or_hladdr(r);
                let result = self.rlc(value);
                self.write_r8_or_hladdr(r, result);
                self.registers.pc
            }

            Instruction::Rrc(r) => {
                let value = self.read_r8_or_hladdr(r);
                let result = self.rrc(value);
                self.write_r8_or_hladdr(r, result);
                self.registers.pc
            }

            Instruction::Rl(r) => {
                let value = self.read_r8_or_hladdr(r);
                let result = self.rl(value);
                self.write_r8_or_hladdr(r, result);
                self.registers.pc
            }

            Instruction::Rr(r) => {
                let value = self.read_r8_or_hladdr(r);
                let result = self.rr(value);
                self.write_r8_or_hladdr(r, result);
                self.registers.pc
            }

            Instruction::Sla(r) => {
                let value = self.read_r8_or_hladdr(r);
                let result = self.sla(value);
                self.write_r8_or_hladdr(r, result);
                self.registers.pc
            }

            Instruction::Sra(r) => {
                let value = self.read_r8_or_hladdr(r);
                let result = self.sra(value);
                self.write_r8_or_hladdr(r, result);
                self.registers.pc
            }

            Instruction::Swap(r) => {
                let value = self.read_r8_or_hladdr(r);
                let result = self.swap(value);
                self.write_r8_or_hladdr(r, result);
                self.registers.pc
            }

            Instruction::Srl(r) => {
                let value = self.read_r8_or_hladdr(r);
                let result = self.srl(value);
                self.write_r8_or_hladdr(r, result);
                self.registers.pc
            }

            Instruction::Bit(bit, r) => {
                let value = self.read_r8_or_hladdr(r);
                self.registers.f.zero = (value >> bit) & 1 == 0;
                self.registers.f.subtract = false;
                self.registers.f.half_carry = true;
                // carry is not affected
                self.registers.pc
            }

            Instruction::Res(bit, r) => {
                let value = self.read_r8_or_hladdr(r);
                self.write_r8_or_hladdr(r, value & !(1 << bit));
                self.registers.pc
            }

            Instruction::Set(bit, r) => {
                let value = self.read_r8_or_hladdr(r);
                self.write_r8_or_hladdr(r, value | (1 << bit));
                self.registers.pc
            }
        }
    }

    fn read_next_byte(&mut self) -> u8 {
        let byte = self.bus.read_byte(self.registers.pc);
        self.registers.pc = self.registers.pc.wrapping_add(1);
        byte
    }

    fn read_next_word(&mut self) -> u16 {
        let low = self.bus.read_byte(self.registers.pc) as u16;
        self.registers.pc = self.registers.pc.wrapping_add(1);

        let high = self.bus.read_byte(self.registers.pc) as u16;
        self.registers.pc = self.registers.pc.wrapping_add(1);

        (high << 8) | low
    }

    pub fn step(&mut self) {
        let instruction_byte = self.bus.read_byte(self.registers.pc);
        self.registers.pc += 1;

        let decoded = Instruction::from_byte(instruction_byte).unwrap();
        let instruction = match decoded {
            Decoded::Complete(inst) => inst,
            Decoded::NeedsU8(f) => f(self.read_next_byte()),
            // Decoded::NeedsI8(f) => f(self.read_next_byte() as i8),
            Decoded::NeedsU16(f) => f(self.read_next_word()),
            Decoded::PrefixCB => {
                let cb_byte = self.bus.read_byte(self.registers.pc);
                self.registers.pc += 1;
                Instruction::from_byte_cb(cb_byte).unwrap()
            }
        };

        let next_pc = self.execute(instruction);
        self.registers.pc = next_pc;
    }

    fn check_condition(&self, cond: JumpCondition) -> bool {
        match cond {
            JumpCondition::Always => true,
            JumpCondition::Zero => self.registers.f.zero,
            JumpCondition::NotZero => !self.registers.f.zero,
            JumpCondition::Carry => self.registers.f.carry,
            JumpCondition::NotCarry => !self.registers.f.carry,
        }
    }

    fn push_stack(&mut self, value: u16) {
        self.registers.sp = self.registers.sp.wrapping_sub(1);
        self.bus.write_byte(self.registers.sp, (value >> 8) as u8);
        self.registers.sp = self.registers.sp.wrapping_sub(1);
        self.bus.write_byte(self.registers.sp, (value & 0xFF) as u8);
    }

    fn pop_stack(&mut self) -> u16 {
        self.read_next_word()
    }

    fn read_r8_or_hladdr(&self, r: R8) -> u8 {
        match r {
            R8::HLAddr => self.bus.read_byte(self.registers.get_hl()),
            _ => self.registers.get_r8(r),
        }
    }

    fn write_r8_or_hladdr(&mut self, r: R8, value: u8) {
        match r {
            R8::HLAddr => self.bus.write_byte(self.registers.get_hl(), value),
            _ => self.registers.set_r8(r, value),
        }
    }

    fn adc(&mut self, value: u8) -> u8 {
        let carry = self.registers.f.carry as u8;
        let (r1, o1) = self.registers.a.overflowing_add(value);
        let (r2, o2) = r1.overflowing_add(carry);
        self.registers.f.zero = r2 == 0;
        self.registers.f.subtract = false;
        self.registers.f.carry = o1 || o2;
        self.registers.f.half_carry = (self.registers.a & 0xF) + (value & 0xF) + carry > 0xF;
        r2
    }

    fn sub(&mut self, value: u8) -> u8 {
        let (new_value, did_overflow) = self.registers.a.overflowing_sub(value);
        self.registers.f.zero = new_value == 0;
        self.registers.f.subtract = true;
        self.registers.f.carry = did_overflow;
        self.registers.f.half_carry = (self.registers.a & 0xF) < (value & 0xF);
        new_value
    }

    fn sbc(&mut self, value: u8) -> u8 {
        let carry = self.registers.f.carry as u8;
        let (r1, o1) = self.registers.a.overflowing_sub(value);
        let (r2, o2) = r1.overflowing_sub(carry);
        self.registers.f.zero = r2 == 0;
        self.registers.f.subtract = true;
        self.registers.f.carry = o1 || o2;
        self.registers.f.half_carry = (self.registers.a & 0xF) < (value & 0xF) + carry;
        r2
    }

    fn and(&mut self, value: u8) -> u8 {
        let result = self.registers.a & value;
        self.registers.f.zero = result == 0;
        self.registers.f.subtract = false;
        self.registers.f.carry = false;
        self.registers.f.half_carry = true;
        result
    }

    fn or(&mut self, value: u8) -> u8 {
        let result = self.registers.a | value;
        self.registers.f.zero = result == 0;
        self.registers.f.subtract = false;
        self.registers.f.carry = false;
        self.registers.f.half_carry = false;
        result
    }

    fn xor(&mut self, value: u8) -> u8 {
        let result = self.registers.a ^ value;
        self.registers.f.zero = result == 0;
        self.registers.f.subtract = false;
        self.registers.f.carry = false;
        self.registers.f.half_carry = false;
        result
    }

    fn inc(&mut self, value: u8) -> u8 {
        let result = value.wrapping_add(1);
        self.registers.f.zero = result == 0;
        self.registers.f.subtract = false;
        self.registers.f.half_carry = (value & 0xF) == 0xF;
        // carry is NOT affected by inc
        result
    }

    fn dec(&mut self, value: u8) -> u8 {
        let result = value.wrapping_sub(1);
        self.registers.f.zero = result == 0;
        self.registers.f.subtract = true;
        self.registers.f.half_carry = (value & 0xF) == 0x0;
        // carry is NOT affected by dec
        result
    }

    fn rlc(&mut self, value: u8) -> u8 {
        let new_carry = (value >> 7) & 1;
        let result = (value << 1) | new_carry;
        self.registers.f.zero = result == 0;
        self.registers.f.subtract = false;
        self.registers.f.half_carry = false;
        self.registers.f.carry = new_carry != 0;
        result
    }

    fn rrc(&mut self, value: u8) -> u8 {
        let new_carry = value & 1;
        let result = (value >> 1) | (new_carry << 7);
        self.registers.f.zero = result == 0;
        self.registers.f.subtract = false;
        self.registers.f.half_carry = false;
        self.registers.f.carry = new_carry != 0;
        result
    }

    fn rl(&mut self, value: u8) -> u8 {
        let old_carry = self.registers.f.carry as u8;
        let new_carry = (value >> 7) & 1;
        let result = (value << 1) | old_carry;
        self.registers.f.zero = result == 0;
        self.registers.f.subtract = false;
        self.registers.f.half_carry = false;
        self.registers.f.carry = new_carry != 0;
        result
    }

    fn rr(&mut self, value: u8) -> u8 {
        let old_carry = self.registers.f.carry as u8;
        let new_carry = value & 1;
        let result = (value >> 1) | (old_carry << 7);
        self.registers.f.zero = result == 0;
        self.registers.f.subtract = false;
        self.registers.f.half_carry = false;
        self.registers.f.carry = new_carry != 0;
        result
    }

    fn sla(&mut self, value: u8) -> u8 {
        let new_carry = (value >> 7) & 1;
        let result = value << 1;
        self.registers.f.zero = result == 0;
        self.registers.f.subtract = false;
        self.registers.f.half_carry = false;
        self.registers.f.carry = new_carry != 0;
        result
    }

    fn sra(&mut self, value: u8) -> u8 {
        // arithmetic: bit 7 is preserved (sign extension)
        let new_carry = value & 1;
        let result = (value >> 1) | (value & 0x80);
        self.registers.f.zero = result == 0;
        self.registers.f.subtract = false;
        self.registers.f.half_carry = false;
        self.registers.f.carry = new_carry != 0;
        result
    }

    fn swap(&mut self, value: u8) -> u8 {
        let result = (value << 4) | (value >> 4);
        self.registers.f.zero = result == 0;
        self.registers.f.subtract = false;
        self.registers.f.half_carry = false;
        self.registers.f.carry = false;
        result
    }

    fn srl(&mut self, value: u8) -> u8 {
        // logical: bit 7 becomes 0
        let new_carry = value & 1;
        let result = value >> 1;
        self.registers.f.zero = result == 0;
        self.registers.f.subtract = false;
        self.registers.f.half_carry = false;
        self.registers.f.carry = new_carry != 0;
        result
    }

    fn add(&mut self, value: u8) -> u8 {
        let (new_value, did_overflow) = self.registers.a.overflowing_add(value);
        self.registers.f.zero = new_value == 0;
        self.registers.f.subtract = false;
        self.registers.f.carry = did_overflow;
        // Half Carry is set if adding the lower nibbles of the value and register A
        // together result in a value bigger than 0xF. If the result is larger than 0xF
        // than the addition caused a carry from the lower nibble to the upper nibble.
        self.registers.f.half_carry = (self.registers.a & 0xF) + (value & 0xF) > 0xF;
        new_value
    }
}
