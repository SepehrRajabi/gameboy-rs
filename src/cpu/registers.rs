use crate::cpu::instructions::{R8, R16};

pub struct Registers {
    // Individual 8-bit registers
    pub a: u8,
    pub b: u8,
    pub c: u8,
    pub d: u8,
    pub e: u8,
    pub f: FlagsRegister, // Flags register
    // Bit 7: "zero"
    // Bit 6: "subtraction"
    // Bit 5: "half carry"
    // Bit 4: "carry"
    pub h: u8,
    pub l: u8,

    // 16-bit registers
    pub sp: u16, // Stack Pointer
    pub pc: u16, // Program Counter
}

impl Registers {
    pub fn get_r8(&self, register: R8) -> u8 {
        match register {
            R8::A => self.a,
            R8::B => self.b,
            R8::C => self.c,
            R8::D => self.d,
            R8::E => self.e,
            R8::H => self.h,
            R8::L => self.l,
            _ => unreachable!(),
        }
    }

    pub fn set_r8(&mut self, register: R8, value: u8) {
        match register {
            R8::A => self.a = value,
            R8::B => self.b = value,
            R8::C => self.c = value,
            R8::D => self.d = value,
            R8::E => self.e = value,
            R8::H => self.h = value,
            R8::L => self.l = value,
            _ => unreachable!(),
        }
    }

    pub fn get_r16(&self, register: R16) -> u16 {
        match register {
            R16::AF => self.get_af(),
            R16::BC => self.get_bc(),
            R16::DE => self.get_de(),
            R16::HL => self.get_hl(),
            R16::SP => self.get_sp(),
        }
    }

    pub fn set_r16(&mut self, register: R16, value: u16) {
        match register {
            R16::AF => self.set_af(value),
            R16::BC => self.set_bc(value),
            R16::DE => self.set_de(value),
            R16::HL => self.set_hl(value),
            R16::SP => self.sp = value,
        }
    }

    pub fn get_r16_stk(&self, register: R16) -> u16 {
        match register {
            R16::AF => self.get_af(),
            R16::BC => self.get_bc(),
            R16::DE => self.get_de(),
            R16::HL => self.get_hl(),
            R16::SP => self.get_sp(),
        }
    }

    pub fn set_r16_stk(&mut self, register: R16, value: u16) {
        match register {
            R16::AF => self.set_af(value),
            R16::BC => self.set_bc(value),
            R16::DE => self.set_de(value),
            R16::HL => self.set_hl(value),
            R16::SP => self.sp = value,
        }
    }

    pub fn get_af(&self) -> u16 {
        (self.a as u16) << 8 | (u8::from(self.f) as u16)
    }

    pub fn set_af(&mut self, value: u16) {
        self.a = (value >> 8) as u8;
        // 1. Cast to u8
        // 2. Mask lower nibble (Hardware quirk: F lower bits are always 0)
        // 3. Convert u8 -> FlagsRegister
        self.f = FlagsRegister::from((value as u8) & 0xF0);
    }

    pub fn get_bc(&self) -> u16 {
        (self.b as u16) << 8 | self.c as u16
    }

    pub fn set_bc(&mut self, value: u16) {
        self.b = (value >> 8) as u8;
        self.c = value as u8;
    }

    pub fn get_de(&self) -> u16 {
        (self.d as u16) << 8 | self.e as u16
    }

    pub fn set_de(&mut self, value: u16) {
        self.d = (value >> 8) as u8;
        self.e = value as u8;
    }

    pub fn get_hl(&self) -> u16 {
        (self.h as u16) << 8 | self.l as u16
    }

    pub fn set_hl(&mut self, value: u16) {
        self.h = (value >> 8) as u8;
        self.l = value as u8;
    }

    pub fn get_sp(&self) -> u16 {
        self.sp
    }
}

#[derive(Copy, Clone, Debug)]
pub struct FlagsRegister {
    // upper nibble
    pub zero: bool,
    pub subtract: bool,
    pub half_carry: bool,
    pub carry: bool,
}

const ZERO_FLAG_BYTE_POSITION: u8 = 7;
const SUBTRACT_FLAG_BYTE_POSITION: u8 = 6;
const HALF_CARRY_FLAG_BYTE_POSITION: u8 = 5;
const CARRY_FLAG_BYTE_POSITION: u8 = 4;

impl From<FlagsRegister> for u8 {
    fn from(flag: FlagsRegister) -> Self {
        (flag.zero as u8) << ZERO_FLAG_BYTE_POSITION
            | (flag.subtract as u8) << SUBTRACT_FLAG_BYTE_POSITION
            | (flag.half_carry as u8) << HALF_CARRY_FLAG_BYTE_POSITION
            | (flag.carry as u8) << CARRY_FLAG_BYTE_POSITION
    }
}

impl From<u8> for FlagsRegister {
    fn from(byte: u8) -> Self {
        FlagsRegister {
            zero: (byte >> ZERO_FLAG_BYTE_POSITION) & 0b1 == 1,
            subtract: (byte >> SUBTRACT_FLAG_BYTE_POSITION) & 0b1 == 1,
            half_carry: (byte >> HALF_CARRY_FLAG_BYTE_POSITION) & 0b1 == 1,
            carry: (byte >> CARRY_FLAG_BYTE_POSITION) & 0b1 == 1,
        }
    }
}
