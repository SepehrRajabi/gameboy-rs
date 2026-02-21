pub struct MemoryBus {
    memory: [u8; 0x10000],
}

impl MemoryBus {
    pub fn read_byte(&self, address: u16) -> u8 {
        self.memory[address as usize]
    }

    pub fn write_byte(&mut self, address: u16, value: u8) {
        match address {
            // ROM Bank 0 - read only, writes are MBC commands
            0x0000..=0x7FFF => {
                // TODO: forward to MBC (memory bank controller)
                // e.g. self.mbc.write(address, value)
            }

            // VRAM
            0x8000..=0x9FFF => {
                // TODO: block writes during certain PPU modes
                self.memory[address as usize] = value;
            }

            // External (cartridge) RAM
            0xA000..=0xBFFF => {
                // TODO: forward to MBC
                self.memory[address as usize] = value;
            }

            // Work RAM
            0xC000..=0xDFFF => {
                self.memory[address as usize] = value;
            }

            // Echo RAM - mirrors 0xC000..=0xDDFF
            0xE000..=0xFDFF => {
                self.memory[address as usize] = value;
                self.memory[address as usize - 0x2000] = value; // keep mirror in sync
            }

            // OAM (sprite attribute table)
            0xFE00..=0xFE9F => {
                // TODO: block writes during certain PPU modes
                self.memory[address as usize] = value;
            }

            // Not usable
            0xFEA0..=0xFEFF => {
                // writes here are ignored on real hardware
            }

            // I/O Registers
            0xFF00..=0xFF7F => {
                match address {
                    0xFF00 => { /* Joypad */ }
                    0xFF01 => { /* Serial transfer data */ }
                    0xFF02 => { /* Serial transfer control */ }
                    0xFF04 => {
                        // Writing anything to DIV resets it to 0
                        self.memory[0xFF04] = 0;
                    }
                    0xFF05 => {
                        /* TIMA - timer counter */
                        self.memory[address as usize] = value;
                    }
                    0xFF06 => {
                        /* TMA  - timer modulo  */
                        self.memory[address as usize] = value;
                    }
                    0xFF07 => {
                        /* TAC  - timer control  */
                        self.memory[address as usize] = value;
                    }
                    0xFF0F => {
                        /* IF   - interrupt flag  */
                        self.memory[address as usize] = value;
                    }
                    0xFF40 => {
                        /* LCDC - LCD control     */
                        self.memory[address as usize] = value;
                    }
                    0xFF41 => {
                        /* STAT - LCD status      */
                        self.memory[address as usize] = value;
                    }
                    0xFF42 => {
                        /* SCY  - scroll Y        */
                        self.memory[address as usize] = value;
                    }
                    0xFF43 => {
                        /* SCX  - scroll X        */
                        self.memory[address as usize] = value;
                    }
                    0xFF44 => {
                        // LY is read only, writes are ignored
                    }
                    0xFF45 => {
                        /* LYC  - LY compare      */
                        self.memory[address as usize] = value;
                    }
                    0xFF46 => {
                        // DMA transfer - copies 160 bytes to OAM
                        // TODO: implement proper timing, for now do it instantly
                        let src_base = (value as u16) << 8;
                        for i in 0..0xA0u16 {
                            let byte = self.memory[(src_base + i) as usize];
                            self.memory[0xFE00 + i as usize] = byte;
                        }
                    }
                    0xFF47 => {
                        /* BGP  - BG palette data  */
                        self.memory[address as usize] = value;
                    }
                    0xFF48 => {
                        /* OBP0 - OBJ palette 0   */
                        self.memory[address as usize] = value;
                    }
                    0xFF49 => {
                        /* OBP1 - OBJ palette 1   */
                        self.memory[address as usize] = value;
                    }
                    0xFF4A => {
                        /* WY   - window Y         */
                        self.memory[address as usize] = value;
                    }
                    0xFF4B => {
                        /* WX   - window X         */
                        self.memory[address as usize] = value;
                    }
                    _ => {
                        self.memory[address as usize] = value;
                    }
                }
            }

            // High RAM (HRAM)
            0xFF80..=0xFFFE => {
                self.memory[address as usize] = value;
            }

            // IE - interrupt enable register
            0xFFFF => {
                self.memory[address as usize] = value;
            }
        }
    }
}
