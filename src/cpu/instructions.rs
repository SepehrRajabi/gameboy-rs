#[derive(Debug, PartialEq, Eq)]
pub enum JumpCondition {
    Always,
    Zero,
    NotZero,
    Carry,
    NotCarry,
}

#[derive(Clone, Copy)]
pub enum R8 {
    A,
    B,
    C,
    D,
    E,
    H,
    L,
    HLAddr,
}
pub enum R16 {
    AF,
    BC,
    DE,
    HL,
    SP,
}

pub enum Instruction {
    // --- Control / System ---
    Nop,
    Stop,
    Halt,
    Di, // Disable Interrupts
    Ei, // Enable Interrupts

    // --- Jumps / Calls ---
    Jp(JumpCondition, u16), // Jump to address
    Jr(JumpCondition, i8),  // Jump relative
    Call(JumpCondition, u16),
    Ret(JumpCondition),
    Rst(u8), // Restart (Call to 0x00, 0x08, etc.)

    // --- 8-bit Loads ---
    Ld(R8, R8),    // Generic: LD B, C
    LdImm(R8, u8), // LD r, n (immediate value)
    LdH(u8),       // LDH A, (n) -- Specific I/O load

    // --- 16-bit Loads ---
    LdR16(R16, u16), // LD BC, d16
    Push(R16),
    Pop(R16),

    // --- 8-bit ALU (Math) ---
    Add(R8),
    Adc(R8),
    Sub(R8),
    Sbc(R8),
    And(R8),
    Or(R8),
    Xor(R8),
    Cp(R8), // Compare (Subtract but don't save)
    Inc(R8),
    Dec(R8),

    // --- CB Prefix (Bit Ops) ---
    // These take a register index
    Rlc(R8),
    Rrc(R8),
    Rl(R8),
    Rr(R8),
    Sla(R8),
    Sra(R8),
    Swap(R8),
    Srl(R8),
    Bit(u8, R8), // Test bit u8
    Res(u8, R8), // Reset bit u8
    Set(u8, R8), // Set bit u8
}

pub enum Decoded {
    // The instruction is complete (e.g. NOP, INC B)
    Complete(Instruction),

    // The instruction needs 1 byte (e.g. LD A, 5)
    NeedsU8(fn(u8) -> Instruction),

    // The instruction needs 1 signed byte (e.g. Jr -2)
    // NeedsI8(fn(i8) -> Instruction),

    // The instruction needs 2 bytes (e.g. JP 0x1234)
    NeedsU16(fn(u16) -> Instruction),

    // CB prefix, need to call from_byte_cb with next byte
    PrefixCB,
}

impl Instruction {
    pub fn from_byte(byte: u8) -> Option<Decoded> {
        match byte {
            // --- Control ---
            0x00 => Some(Decoded::Complete(Instruction::Nop)), // NOP
            0x10 => Some(Decoded::Complete(Instruction::Stop)), // STOP
            0x76 => Some(Decoded::Complete(Instruction::Halt)), // HALT
            0xF3 => Some(Decoded::Complete(Instruction::Di)),  // DI (Disable Interrupts)
            0xFB => Some(Decoded::Complete(Instruction::Ei)),  // EI (Enable Interrupts)

            // --- Jumps ---
            0xC3 => Some(Decoded::NeedsU16(|nn| {
                Instruction::Jp(JumpCondition::Always, nn) // JP nn
            })),
            0xC2 => Some(Decoded::NeedsU16(|nn| {
                Instruction::Jp(JumpCondition::NotZero, nn) // JP NZ, nn
            })),
            0xCA => Some(Decoded::NeedsU16(|nn| {
                Instruction::Jp(JumpCondition::Zero, nn) // JP Z, nn
            })),
            0xD2 => Some(Decoded::NeedsU16(|nn| {
                Instruction::Jp(JumpCondition::NotCarry, nn) // JP NC, nn
            })),
            0xDA => Some(Decoded::NeedsU16(|nn| {
                Instruction::Jp(JumpCondition::Carry, nn) // JP C, nn
            })),
            0xE9 => Some(Decoded::Complete(Instruction::Jp(
                JumpCondition::Always,
                u16::MAX,
            ))), // JP (HL) - address comes from HL register, handled in execution

            0x18 => Some(Decoded::NeedsU8(|n| {
                Instruction::Jr(JumpCondition::Always, n as i8) // JR n
            })),
            0x20 => Some(Decoded::NeedsU8(|n| {
                Instruction::Jr(JumpCondition::NotZero, n as i8) // JR NZ, n
            })),
            0x28 => Some(Decoded::NeedsU8(|n| {
                Instruction::Jr(JumpCondition::Zero, n as i8) // JR Z, n
            })),
            0x30 => Some(Decoded::NeedsU8(|n| {
                Instruction::Jr(JumpCondition::NotCarry, n as i8) // JR NC, n
            })),
            0x38 => Some(Decoded::NeedsU8(|n| {
                Instruction::Jr(JumpCondition::Carry, n as i8) // JR C, n
            })),

            // --- Calls ---
            0xCD => Some(Decoded::NeedsU16(|nn| {
                Instruction::Call(JumpCondition::Always, nn) // CALL nn
            })),
            0xC4 => Some(Decoded::NeedsU16(|nn| {
                Instruction::Call(JumpCondition::NotZero, nn) // CALL NZ, nn
            })),
            0xCC => Some(Decoded::NeedsU16(|nn| {
                Instruction::Call(JumpCondition::Zero, nn) // CALL Z, nn
            })),
            0xD4 => Some(Decoded::NeedsU16(|nn| {
                Instruction::Call(JumpCondition::NotCarry, nn) // CALL NC, nn
            })),
            0xDC => Some(Decoded::NeedsU16(|nn| {
                Instruction::Call(JumpCondition::Carry, nn) // CALL C, nn
            })),

            // --- Returns ---
            0xC9 => Some(Decoded::Complete(Instruction::Ret(JumpCondition::Always))), // RET
            0xC0 => Some(Decoded::Complete(Instruction::Ret(JumpCondition::NotZero))), // RET NZ
            0xC8 => Some(Decoded::Complete(Instruction::Ret(JumpCondition::Zero))),   // RET Z
            0xD0 => Some(Decoded::Complete(Instruction::Ret(JumpCondition::NotCarry))), // RET NC
            0xD8 => Some(Decoded::Complete(Instruction::Ret(JumpCondition::Carry))),  // RET C

            // --- Restarts ---
            0xC7 => Some(Decoded::Complete(Instruction::Rst(0x00))), // RST 0x00
            0xCF => Some(Decoded::Complete(Instruction::Rst(0x08))), // RST 0x08
            0xD7 => Some(Decoded::Complete(Instruction::Rst(0x10))), // RST 0x10
            0xDF => Some(Decoded::Complete(Instruction::Rst(0x18))), // RST 0x18
            0xE7 => Some(Decoded::Complete(Instruction::Rst(0x20))), // RST 0x20
            0xEF => Some(Decoded::Complete(Instruction::Rst(0x28))), // RST 0x28
            0xF7 => Some(Decoded::Complete(Instruction::Rst(0x30))), // RST 0x30
            0xFF => Some(Decoded::Complete(Instruction::Rst(0x38))), // RST 0x38

            // --- 8-bit Loads: LD r, n ---
            0x06 => Some(Decoded::NeedsU8(|n| Instruction::LdImm(R8::B, n))), // LD B, n
            0x0E => Some(Decoded::NeedsU8(|n| Instruction::LdImm(R8::C, n))), // LD C, n
            0x16 => Some(Decoded::NeedsU8(|n| Instruction::LdImm(R8::D, n))), // LD D, n
            0x1E => Some(Decoded::NeedsU8(|n| Instruction::LdImm(R8::E, n))), // LD E, n
            0x26 => Some(Decoded::NeedsU8(|n| Instruction::LdImm(R8::H, n))), // LD H, n
            0x2E => Some(Decoded::NeedsU8(|n| Instruction::LdImm(R8::L, n))), // LD L, n
            0x3E => Some(Decoded::NeedsU8(|n| Instruction::LdImm(R8::A, n))), // LD A, n
            0x36 => Some(Decoded::NeedsU8(|n| Instruction::LdImm(R8::HLAddr, n))), // LD (HL), n

            // --- 8-bit Loads: LD r, r (0x40 - 0x7F, excluding 0x76) ---
            0x40 => Some(Decoded::Complete(Instruction::Ld(R8::B, R8::B))), // LD B, B
            0x41 => Some(Decoded::Complete(Instruction::Ld(R8::B, R8::C))), // LD B, C
            0x42 => Some(Decoded::Complete(Instruction::Ld(R8::B, R8::D))), // LD B, D
            0x43 => Some(Decoded::Complete(Instruction::Ld(R8::B, R8::E))), // LD B, E
            0x44 => Some(Decoded::Complete(Instruction::Ld(R8::B, R8::H))), // LD B, H
            0x45 => Some(Decoded::Complete(Instruction::Ld(R8::B, R8::L))), // LD B, L
            0x46 => Some(Decoded::Complete(Instruction::Ld(R8::B, R8::HLAddr))), // LD B, (HL)
            0x47 => Some(Decoded::Complete(Instruction::Ld(R8::B, R8::A))), // LD B, A
            0x48 => Some(Decoded::Complete(Instruction::Ld(R8::C, R8::B))), // LD C, B
            0x49 => Some(Decoded::Complete(Instruction::Ld(R8::C, R8::C))), // LD C, C
            0x4A => Some(Decoded::Complete(Instruction::Ld(R8::C, R8::D))), // LD C, D
            0x4B => Some(Decoded::Complete(Instruction::Ld(R8::C, R8::E))), // LD C, E
            0x4C => Some(Decoded::Complete(Instruction::Ld(R8::C, R8::H))), // LD C, H
            0x4D => Some(Decoded::Complete(Instruction::Ld(R8::C, R8::L))), // LD C, L
            0x4E => Some(Decoded::Complete(Instruction::Ld(R8::C, R8::HLAddr))), // LD C, (HL)
            0x4F => Some(Decoded::Complete(Instruction::Ld(R8::C, R8::A))), // LD C, A
            0x50 => Some(Decoded::Complete(Instruction::Ld(R8::D, R8::B))), // LD D, B
            0x51 => Some(Decoded::Complete(Instruction::Ld(R8::D, R8::C))), // LD D, C
            0x52 => Some(Decoded::Complete(Instruction::Ld(R8::D, R8::D))), // LD D, D
            0x53 => Some(Decoded::Complete(Instruction::Ld(R8::D, R8::E))), // LD D, E
            0x54 => Some(Decoded::Complete(Instruction::Ld(R8::D, R8::H))), // LD D, H
            0x55 => Some(Decoded::Complete(Instruction::Ld(R8::D, R8::L))), // LD D, L
            0x56 => Some(Decoded::Complete(Instruction::Ld(R8::D, R8::HLAddr))), // LD D, (HL)
            0x57 => Some(Decoded::Complete(Instruction::Ld(R8::D, R8::A))), // LD D, A
            0x58 => Some(Decoded::Complete(Instruction::Ld(R8::E, R8::B))), // LD E, B
            0x59 => Some(Decoded::Complete(Instruction::Ld(R8::E, R8::C))), // LD E, C
            0x5A => Some(Decoded::Complete(Instruction::Ld(R8::E, R8::D))), // LD E, D
            0x5B => Some(Decoded::Complete(Instruction::Ld(R8::E, R8::E))), // LD E, E
            0x5C => Some(Decoded::Complete(Instruction::Ld(R8::E, R8::H))), // LD E, H
            0x5D => Some(Decoded::Complete(Instruction::Ld(R8::E, R8::L))), // LD E, L
            0x5E => Some(Decoded::Complete(Instruction::Ld(R8::E, R8::HLAddr))), // LD E, (HL)
            0x5F => Some(Decoded::Complete(Instruction::Ld(R8::E, R8::A))), // LD E, A
            0x60 => Some(Decoded::Complete(Instruction::Ld(R8::H, R8::B))), // LD H, B
            0x61 => Some(Decoded::Complete(Instruction::Ld(R8::H, R8::C))), // LD H, C
            0x62 => Some(Decoded::Complete(Instruction::Ld(R8::H, R8::D))), // LD H, D
            0x63 => Some(Decoded::Complete(Instruction::Ld(R8::H, R8::E))), // LD H, E
            0x64 => Some(Decoded::Complete(Instruction::Ld(R8::H, R8::H))), // LD H, H
            0x65 => Some(Decoded::Complete(Instruction::Ld(R8::H, R8::L))), // LD H, L
            0x66 => Some(Decoded::Complete(Instruction::Ld(R8::H, R8::HLAddr))), // LD H, (HL)
            0x67 => Some(Decoded::Complete(Instruction::Ld(R8::H, R8::A))), // LD H, A
            0x68 => Some(Decoded::Complete(Instruction::Ld(R8::L, R8::B))), // LD L, B
            0x69 => Some(Decoded::Complete(Instruction::Ld(R8::L, R8::C))), // LD L, C
            0x6A => Some(Decoded::Complete(Instruction::Ld(R8::L, R8::D))), // LD L, D
            0x6B => Some(Decoded::Complete(Instruction::Ld(R8::L, R8::E))), // LD L, E
            0x6C => Some(Decoded::Complete(Instruction::Ld(R8::L, R8::H))), // LD L, H
            0x6D => Some(Decoded::Complete(Instruction::Ld(R8::L, R8::L))), // LD L, L
            0x6E => Some(Decoded::Complete(Instruction::Ld(R8::L, R8::HLAddr))), // LD L, (HL)
            0x6F => Some(Decoded::Complete(Instruction::Ld(R8::L, R8::A))), // LD L, A
            0x70 => Some(Decoded::Complete(Instruction::Ld(R8::HLAddr, R8::B))), // LD (HL), B
            0x71 => Some(Decoded::Complete(Instruction::Ld(R8::HLAddr, R8::C))), // LD (HL), C
            0x72 => Some(Decoded::Complete(Instruction::Ld(R8::HLAddr, R8::D))), // LD (HL), D
            0x73 => Some(Decoded::Complete(Instruction::Ld(R8::HLAddr, R8::E))), // LD (HL), E
            0x74 => Some(Decoded::Complete(Instruction::Ld(R8::HLAddr, R8::H))), // LD (HL), H
            0x75 => Some(Decoded::Complete(Instruction::Ld(R8::HLAddr, R8::L))), // LD (HL), L
            // 0x76 => HALT (already handled above)
            0x77 => Some(Decoded::Complete(Instruction::Ld(R8::HLAddr, R8::A))), // LD (HL), A
            0x78 => Some(Decoded::Complete(Instruction::Ld(R8::A, R8::B))),      // LD A, B
            0x79 => Some(Decoded::Complete(Instruction::Ld(R8::A, R8::C))),      // LD A, C
            0x7A => Some(Decoded::Complete(Instruction::Ld(R8::A, R8::D))),      // LD A, D
            0x7B => Some(Decoded::Complete(Instruction::Ld(R8::A, R8::E))),      // LD A, E
            0x7C => Some(Decoded::Complete(Instruction::Ld(R8::A, R8::H))),      // LD A, H
            0x7D => Some(Decoded::Complete(Instruction::Ld(R8::A, R8::L))),      // LD A, L
            0x7E => Some(Decoded::Complete(Instruction::Ld(R8::A, R8::HLAddr))), // LD A, (HL)
            0x7F => Some(Decoded::Complete(Instruction::Ld(R8::A, R8::A))),      // LD A, A

            // --- 16-bit Loads ---
            0x01 => Some(Decoded::NeedsU16(|nn| Instruction::LdR16(R16::BC, nn))), // LD BC, nn
            0x11 => Some(Decoded::NeedsU16(|nn| Instruction::LdR16(R16::DE, nn))), // LD DE, nn
            0x21 => Some(Decoded::NeedsU16(|nn| Instruction::LdR16(R16::HL, nn))), // LD HL, nn
            0x31 => Some(Decoded::NeedsU16(|nn| Instruction::LdR16(R16::SP, nn))), // LD SP, nn

            // --- Push / Pop ---
            0xC5 => Some(Decoded::Complete(Instruction::Push(R16::BC))), // PUSH BC
            0xD5 => Some(Decoded::Complete(Instruction::Push(R16::DE))), // PUSH DE
            0xE5 => Some(Decoded::Complete(Instruction::Push(R16::HL))), // PUSH HL
            0xF5 => Some(Decoded::Complete(Instruction::Push(R16::AF))), // PUSH AF
            0xC1 => Some(Decoded::Complete(Instruction::Pop(R16::BC))),  // POP BC
            0xD1 => Some(Decoded::Complete(Instruction::Pop(R16::DE))),  // POP DE
            0xE1 => Some(Decoded::Complete(Instruction::Pop(R16::HL))),  // POP HL
            0xF1 => Some(Decoded::Complete(Instruction::Pop(R16::AF))),  // POP AF

            // --- LDH ---
            0xE0 => Some(Decoded::NeedsU8(|n| Instruction::LdH(n))), // LDH (0xFF00+n), A
            0xF0 => Some(Decoded::NeedsU8(|n| Instruction::LdH(n))), // LDH A, (0xFF00+n)

            // --- 8-bit ALU ---
            0x80 => Some(Decoded::Complete(Instruction::Add(R8::B))), // ADD A, B
            0x81 => Some(Decoded::Complete(Instruction::Add(R8::C))), // ADD A, C
            0x82 => Some(Decoded::Complete(Instruction::Add(R8::D))), // ADD A, D
            0x83 => Some(Decoded::Complete(Instruction::Add(R8::E))), // ADD A, E
            0x84 => Some(Decoded::Complete(Instruction::Add(R8::H))), // ADD A, H
            0x85 => Some(Decoded::Complete(Instruction::Add(R8::L))), // ADD A, L
            0x86 => Some(Decoded::Complete(Instruction::Add(R8::HLAddr))), // ADD A, (HL)
            0x87 => Some(Decoded::Complete(Instruction::Add(R8::A))), // ADD A, A
            0x88 => Some(Decoded::Complete(Instruction::Adc(R8::B))), // ADC A, B
            0x89 => Some(Decoded::Complete(Instruction::Adc(R8::C))), // ADC A, C
            0x8A => Some(Decoded::Complete(Instruction::Adc(R8::D))), // ADC A, D
            0x8B => Some(Decoded::Complete(Instruction::Adc(R8::E))), // ADC A, E
            0x8C => Some(Decoded::Complete(Instruction::Adc(R8::H))), // ADC A, H
            0x8D => Some(Decoded::Complete(Instruction::Adc(R8::L))), // ADC A, L
            0x8E => Some(Decoded::Complete(Instruction::Adc(R8::HLAddr))), // ADC A, (HL)
            0x8F => Some(Decoded::Complete(Instruction::Adc(R8::A))), // ADC A, A
            0x90 => Some(Decoded::Complete(Instruction::Sub(R8::B))), // SUB B
            0x91 => Some(Decoded::Complete(Instruction::Sub(R8::C))), // SUB C
            0x92 => Some(Decoded::Complete(Instruction::Sub(R8::D))), // SUB D
            0x93 => Some(Decoded::Complete(Instruction::Sub(R8::E))), // SUB E
            0x94 => Some(Decoded::Complete(Instruction::Sub(R8::H))), // SUB H
            0x95 => Some(Decoded::Complete(Instruction::Sub(R8::L))), // SUB L
            0x96 => Some(Decoded::Complete(Instruction::Sub(R8::HLAddr))), // SUB (HL)
            0x97 => Some(Decoded::Complete(Instruction::Sub(R8::A))), // SUB A
            0x98 => Some(Decoded::Complete(Instruction::Sbc(R8::B))), // SBC A, B
            0x99 => Some(Decoded::Complete(Instruction::Sbc(R8::C))), // SBC A, C
            0x9A => Some(Decoded::Complete(Instruction::Sbc(R8::D))), // SBC A, D
            0x9B => Some(Decoded::Complete(Instruction::Sbc(R8::E))), // SBC A, E
            0x9C => Some(Decoded::Complete(Instruction::Sbc(R8::H))), // SBC A, H
            0x9D => Some(Decoded::Complete(Instruction::Sbc(R8::L))), // SBC A, L
            0x9E => Some(Decoded::Complete(Instruction::Sbc(R8::HLAddr))), // SBC A, (HL)
            0x9F => Some(Decoded::Complete(Instruction::Sbc(R8::A))), // SBC A, A
            0xA0 => Some(Decoded::Complete(Instruction::And(R8::B))), // AND B
            0xA1 => Some(Decoded::Complete(Instruction::And(R8::C))), // AND C
            0xA2 => Some(Decoded::Complete(Instruction::And(R8::D))), // AND D
            0xA3 => Some(Decoded::Complete(Instruction::And(R8::E))), // AND E
            0xA4 => Some(Decoded::Complete(Instruction::And(R8::H))), // AND H
            0xA5 => Some(Decoded::Complete(Instruction::And(R8::L))), // AND L
            0xA6 => Some(Decoded::Complete(Instruction::And(R8::HLAddr))), // AND (HL)
            0xA7 => Some(Decoded::Complete(Instruction::And(R8::A))), // AND A
            0xA8 => Some(Decoded::Complete(Instruction::Xor(R8::B))), // XOR B
            0xA9 => Some(Decoded::Complete(Instruction::Xor(R8::C))), // XOR C
            0xAA => Some(Decoded::Complete(Instruction::Xor(R8::D))), // XOR D
            0xAB => Some(Decoded::Complete(Instruction::Xor(R8::E))), // XOR E
            0xAC => Some(Decoded::Complete(Instruction::Xor(R8::H))), // XOR H
            0xAD => Some(Decoded::Complete(Instruction::Xor(R8::L))), // XOR L
            0xAE => Some(Decoded::Complete(Instruction::Xor(R8::HLAddr))), // XOR (HL)
            0xAF => Some(Decoded::Complete(Instruction::Xor(R8::A))), // XOR A
            0xB0 => Some(Decoded::Complete(Instruction::Or(R8::B))),  // OR B
            0xB1 => Some(Decoded::Complete(Instruction::Or(R8::C))),  // OR C
            0xB2 => Some(Decoded::Complete(Instruction::Or(R8::D))),  // OR D
            0xB3 => Some(Decoded::Complete(Instruction::Or(R8::E))),  // OR E
            0xB4 => Some(Decoded::Complete(Instruction::Or(R8::H))),  // OR H
            0xB5 => Some(Decoded::Complete(Instruction::Or(R8::L))),  // OR L
            0xB6 => Some(Decoded::Complete(Instruction::Or(R8::HLAddr))), // OR (HL)
            0xB7 => Some(Decoded::Complete(Instruction::Or(R8::A))),  // OR A
            0xB8 => Some(Decoded::Complete(Instruction::Cp(R8::B))),  // CP B
            0xB9 => Some(Decoded::Complete(Instruction::Cp(R8::C))),  // CP C
            0xBA => Some(Decoded::Complete(Instruction::Cp(R8::D))),  // CP D
            0xBB => Some(Decoded::Complete(Instruction::Cp(R8::E))),  // CP E
            0xBC => Some(Decoded::Complete(Instruction::Cp(R8::H))),  // CP H
            0xBD => Some(Decoded::Complete(Instruction::Cp(R8::L))),  // CP L
            0xBE => Some(Decoded::Complete(Instruction::Cp(R8::HLAddr))), // CP (HL)
            0xBF => Some(Decoded::Complete(Instruction::Cp(R8::A))),  // CP A

            // --- INC / DEC ---
            0x04 => Some(Decoded::Complete(Instruction::Inc(R8::B))), // INC B
            0x0C => Some(Decoded::Complete(Instruction::Inc(R8::C))), // INC C
            0x14 => Some(Decoded::Complete(Instruction::Inc(R8::D))), // INC D
            0x1C => Some(Decoded::Complete(Instruction::Inc(R8::E))), // INC E
            0x24 => Some(Decoded::Complete(Instruction::Inc(R8::H))), // INC H
            0x2C => Some(Decoded::Complete(Instruction::Inc(R8::L))), // INC L
            0x34 => Some(Decoded::Complete(Instruction::Inc(R8::HLAddr))), // INC (HL)
            0x3C => Some(Decoded::Complete(Instruction::Inc(R8::A))), // INC A
            0x05 => Some(Decoded::Complete(Instruction::Dec(R8::B))), // DEC B
            0x0D => Some(Decoded::Complete(Instruction::Dec(R8::C))), // DEC C
            0x15 => Some(Decoded::Complete(Instruction::Dec(R8::D))), // DEC D
            0x1D => Some(Decoded::Complete(Instruction::Dec(R8::E))), // DEC E
            0x25 => Some(Decoded::Complete(Instruction::Dec(R8::H))), // DEC H
            0x2D => Some(Decoded::Complete(Instruction::Dec(R8::L))), // DEC L
            0x35 => Some(Decoded::Complete(Instruction::Dec(R8::HLAddr))), // DEC (HL)
            0x3D => Some(Decoded::Complete(Instruction::Dec(R8::A))), // DEC A

            // --- CB Prefix ---
            0xCB => Some(Decoded::PrefixCB), // CB prefix (bit operations)

            _ => None,
        }
    }

    pub fn from_byte_cb(byte: u8) -> Option<Instruction> {
        let reg = |bits: u8| match bits {
            0 => R8::B,
            1 => R8::C,
            2 => R8::D,
            3 => R8::E,
            4 => R8::H,
            5 => R8::L,
            6 => R8::HLAddr,
            7 => R8::A,
            _ => unreachable!(),
        };

        let x = (byte >> 6) & 0x03;
        let y = (byte >> 3) & 0x07;
        let z = byte & 0x07;

        match (x, y, z) {
            // x=0: Rotate/Shift operations
            (0, 0, z) => Some(Instruction::Rlc(reg(z))), // RLC r (rotate left circular)
            (0, 1, z) => Some(Instruction::Rrc(reg(z))), // RRC r (rotate right circular)
            (0, 2, z) => Some(Instruction::Rl(reg(z))),  // RL r (rotate left through carry)
            (0, 3, z) => Some(Instruction::Rr(reg(z))),  // RR r (rotate right through carry)
            (0, 4, z) => Some(Instruction::Sla(reg(z))), // SLA r (shift left arithmetic)
            (0, 5, z) => Some(Instruction::Sra(reg(z))), // SRA r (shift right arithmetic)
            (0, 6, z) => Some(Instruction::Swap(reg(z))), // SWAP r (swap nibbles)
            (0, 7, z) => Some(Instruction::Srl(reg(z))), // SRL r (shift right logical)
            // x=1: BIT operations (test bit y in register z)
            (1, y, z) => Some(Instruction::Bit(y, reg(z))), // BIT y, r
            // x=2: RES operations (reset bit y in register z)
            (2, y, z) => Some(Instruction::Res(y, reg(z))), // RES y, r
            // x=3: SET operations (set bit y in register z)
            (3, y, z) => Some(Instruction::Set(y, reg(z))), // SET y, r
            _ => None,
        }
    }
}
