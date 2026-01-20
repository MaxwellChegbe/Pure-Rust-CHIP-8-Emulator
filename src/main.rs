use std::fs::File;
use std::io::Read;

// The standard CHIP-8 Fontset
const FONTSET: [u8; 80] = [
    0xF0, 0x90, 0x90, 0x90, 0xF0, // 0
    0x20, 0x60, 0x20, 0x20, 0x70, // 1
    0xF0, 0x10, 0xF0, 0x80, 0xF0, // 2
    0xF0, 0x10, 0xF0, 0x10, 0xF0, // 3
    0x90, 0x90, 0xF0, 0x10, 0x10, // 4
    0xF0, 0x80, 0xF0, 0x10, 0xF0, // 5
    0xF0, 0x80, 0xF0, 0x90, 0xF0, // 6
    0xF0, 0x10, 0x20, 0x40, 0x40, // 7
    0xF0, 0x90, 0xF0, 0x90, 0xF0, // 8
    0xF0, 0x90, 0xF0, 0x10, 0xF0, // 9
    0xF0, 0x90, 0xF0, 0x90, 0x90, // A
    0xE0, 0x90, 0xE0, 0x90, 0xE0, // B
    0xF0, 0x80, 0x80, 0x80, 0xF0, // C
    0xE0, 0x90, 0x90, 0x90, 0xE0, // D
    0xF0, 0x80, 0xF0, 0x80, 0xF0, // E
    0xF0, 0x80, 0xF0, 0x80, 0x80  // F
];

pub struct Cpu {
    registers: [u8; 16],
    memory: [u8; 4096],
    index_register: u16,
    pc: u16,
    stack: [u16; 16],
    sp: usize,
    delay_timer: u8,
    sound_timer: u8,
    display: [bool; 64 * 32],
}

impl Cpu {
    pub fn new() -> Self {
        let mut cpu = Self {
            registers: [0; 16],
            memory: [0; 4096],
            index_register: 0,
            pc: 0x200,
            stack: [0; 16],
            sp: 0,
            delay_timer: 0,
            sound_timer: 0,
            display: [false; 64 * 32],
        };
        cpu.memory[..80].copy_from_slice(&FONTSET);
        cpu
    }

    pub fn load_rom(&mut self, path: &str) {
        let mut file = File::open(path).expect("ROM not found");
        let mut buffer = Vec::new();
        file.read_to_end(&mut buffer).expect("Read failed");
        for (i, &byte) in buffer.iter().enumerate() {
            self.memory[0x200 + i] = byte;
        }
    }

    fn fetch(&mut self) -> u16 {
        let high = self.memory[self.pc as usize] as u16;
        let low = self.memory[(self.pc + 1) as usize] as u16;
        let opcode = (high << 8) | low;
        self.pc += 2;
        opcode
    }

    fn execute(&mut self, opcode: u16) {
        let n1 = ((opcode & 0xF000) >> 12) as u8;
        let n2 = ((opcode & 0x0F00) >> 8) as u8;
        let n3 = ((opcode & 0x00F0) >> 4) as u8;
        let n4 = (opcode & 0x000F) as u8;
        let x = n2 as usize;
        let y = n3 as usize;
        let nn = (opcode & 0x00FF) as u8;
        let nnn = opcode & 0x0FFF;

        match (n1, n2, n3, n4) {
            (0, 0, 0xE, 0) => self.display.fill(false), // CLS
            (0, 0, 0xE, 0xE) => { // RET
                self.sp -= 1;
                self.pc = self.stack[self.sp];
            }
            (1, _, _, _) => self.pc = nnn, // JMP
            (2, _, _, _) => { // CALL
                self.stack[self.sp] = self.pc;
                self.sp += 1;
                self.pc = nnn;
            }
            (3, _, _, _) => if self.registers[x] == nn { self.pc += 2 },
            (4, _, _, _) => if self.registers[x] != nn { self.pc += 2 },
            (6, _, _, _) => self.registers[x] = nn,
            (7, _, _, _) => self.registers[x] = self.registers[x].wrapping_add(nn),
            (8, _, _, mode) => {
                let vx = self.registers[x];
                let vy = self.registers[y];
                match mode {
                    0 => self.registers[x] = vy,
                    1 => self.registers[x] |= vy,
                    2 => self.registers[x] &= vy,
                    3 => self.registers[x] ^= vy,
                    4 => {
                        let (sum, carry) = vx.overflowing_add(vy);
                        self.registers[x] = sum;
                        self.registers[0xF] = if carry { 1 } else { 0 };
                    }
                    5 => {
                        let (res, borrow) = vx.overflowing_sub(vy);
                        self.registers[x] = res;
                        self.registers[0xF] = if borrow { 0 } else { 1 };
                    }
                    _ => {}
                }
            }
            (0xA, _, _, _) => self.index_register = nnn,
            (0xD, _, _, n) => self.draw(x, y, n),
            (0xF, _, 0, 0x7) => self.registers[x] = self.delay_timer,
            (0xF, _, 1, 0x5) => self.delay_timer = self.registers[x],
            (0xF, _, 1, 0x8) => self.sound_timer = self.registers[x],
            (0xF, _, 1, 0xE) => self.index_register = self.index_register.wrapping_add(self.registers[x] as u16),
            (0xF, _, 2, 0x9) => self.index_register = (self.registers[x] as u16) * 5, // Font address
            (0xF, _, 3, 0x3) => { // BCD (Binary Coded Decimal)
                self.memory[self.index_register as usize] = self.registers[x] / 100;
                self.memory[(self.index_register + 1) as usize] = (self.registers[x] / 10) % 10;
                self.memory[(self.index_register + 2) as usize] = self.registers[x] % 10;
            }
            (0xF, _, 5, 0x5) => { // Store registers V0..VX in memory
                for i in 0..=x {
                    self.memory[(self.index_register + i as u16) as usize] = self.registers[i];
                }
            }
            (0xF, _, 6, 0x5) => { // Load registers V0..VX from memory
                for i in 0..=x {
                    self.registers[i] = self.memory[(self.index_register + i as u16) as usize];
                }
            }
            _ => (),
        }
    }

    fn draw(&mut self, x_idx: usize, y_idx: usize, height: u8) {
        let x_start = self.registers[x_idx] as usize % 64;
        let y_start = self.registers[y_idx] as usize % 32;
        self.registers[0xF] = 0;

        for row in 0..height {
            let sprite_byte = self.memory[(self.index_register + row as u16) as usize];
            for col in 0..8 {
                if (sprite_byte & (0x80 >> col)) != 0 {
                    let d_idx = ((x_start + col) % 64) + (((y_start + row as usize) % 32) * 64);
                    if self.display[d_idx] { self.registers[0xF] = 1; }
                    self.display[d_idx] ^= true;
                }
            }
        }
    }

    pub fn tick(&mut self) {
        if self.delay_timer > 0 { self.delay_timer -= 1; }
        if self.sound_timer > 0 { self.sound_timer -= 1; }
    }

    pub fn render(&self) {
        print!("\x1B[2J\x1B[1;1H"); // Clear screen
        for y in 0..32 {
            for x in 0..64 {
                print!("{}", if self.display[x + y * 64] { "█" } else { " " });
            }
            println!();
        }
    }
}

fn main() {
    let mut cpu = Cpu::new();

    // MANUALLY putting a small program into memory
    // This draws a "0" at coordinates (10, 10)
    cpu.memory[0x200] = 0x60; cpu.memory[0x201] = 0x0A; // V0 = 10
    cpu.memory[0x202] = 0x61; cpu.memory[0x203] = 0x0A; // V1 = 10
    cpu.memory[0x204] = 0xA0; cpu.memory[0x205] = 0x00; // I = 0 (Start of Fontset)
    cpu.memory[0x206] = 0xD0; cpu.memory[0x207] = 0x15; // Draw V0, V1, 5 bytes high

    // The Emulation Loop
    for _ in 0..4 { // Run exactly 4 instructions
        let op = cpu.fetch();
        cpu.execute(op);
    }

    cpu.render(); // 
    println!("Successfully drew a font character from virtual memory!");
}

# [cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_id_vx_byte() {
        let mut cpu = Cpu::new();
        cpu.execute(0x6055);
        assert_eq!(cpu.registers[0], 0x55);
    }

    #[test]
    fn test_add_vx_vy_with_carry() {
        let mut cpu = Cpu::new();
        cpu.registers[0] = 0xFE;
        cpu.registers[1] = 0x03;

        cpu.execute(0x8014);
        assert_eq!(cpu.registers[0], 0x01);
        assert_eq!(cpu.registers[0xF], 1);
    }
    #[test]
    fn test_jmp_nnn() {
        let mut cpu = Cpu::new();
        cpu.execute(0x1ABC);
        assert_eq!(cpu.pc, 0x0ABC);
    }
}