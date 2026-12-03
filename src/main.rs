use std::env;
use std::fs;

pub struct UXNMemory {
    pub ram: [u8; 65536],
    pub working_stack: Stack,
    pub return_stack: Stack,
    pub devices: [u8; 256],
}

impl UXNMemory {
    pub fn opcode_inc(&mut self, opcode: u8) {
        match opcode {
            0x01 => {
                self.working_stack.data[self.working_stack.pointer] += 1;
            }
            0x21 => {
                let incremented_value = self.working_stack.pop_short() + 1;
                self.working_stack.push_short(incremented_value);
            }
            _ => println!("Invalid INC opcode"),
        }
    }

    pub fn opcode_pop(&mut self, opcode: u8) {
        match opcode {
            0x02 => {
                self.working_stack.pop();
            }
            0x22 => {
                self.working_stack.pop_short();
            }
            _ => println!("Invalid POP opcode"),
        }
    }

    pub fn opcode_nip(&mut self, opcode: u8) {
        match opcode {
            0x03 => {
                let top_of_stack = self.working_stack.data[self.working_stack.pointer];
                self.working_stack.pop();
                self.working_stack.data[self.working_stack.pointer] = top_of_stack;
            }
            _ => println!("Invalid NIP opcdoe"),
        }
    }

    pub fn opcode_swp(&mut self, opcode: u8) {
        match opcode {
            0x04 => {
                let top_of_stack = self.working_stack.data[self.working_stack.pointer];
                let second_to_top = self.working_stack.get_decremented_sp_value(1);
                self.working_stack.data[self.working_stack.pointer] =
                    self.working_stack.data[second_to_top];
                self.working_stack.data[second_to_top] = top_of_stack;
            }
            _ => println!("Invalid SWP opcode"),
        }
    }

    pub fn opcode_rot(&mut self, opcode: u8) {
        match opcode {
            0x05 => {
                let top_of_stack: [u8; 3] = [
                    self.working_stack.pop(),
                    self.working_stack.pop(),
                    self.working_stack.pop(),
                ];
                let rotate_stack: [u8; 3] = [top_of_stack[1], top_of_stack[0], top_of_stack[2]];

                for byte in 0..3 {
                    self.working_stack.push(rotate_stack[byte]);
                }
            }
            _ => println!("Invalid ROT opcode"),
        }
    }

    pub fn opcode_dup(&mut self, opcode: u8) {
        match opcode {
            0x06 => {
                self.working_stack
                    .push(self.working_stack.data[self.working_stack.pointer]);
            }
            _ => println!("Invalid DUP opcode"),
        }
    }

    pub fn opcode_ovr(&mut self, opcode: u8) {
        match opcode {
            0x07 => {
                self.working_stack
                    .push(self.working_stack.data[self.working_stack.get_decremented_sp_value(1)]);
            }
            _ => println!("Invalid OVR opcode"),
        }
    }

    pub fn opcode_equ(&mut self, opcode: u8) {
        match opcode {
            0x08 => {
                let bytes_are_equal: bool = self.working_stack.data
                    [self.working_stack.get_decremented_sp_value(1)]
                    == self.working_stack.data[self.working_stack.pointer];
                self.working_stack.pop_short();

                if bytes_are_equal {
                    self.working_stack.push(0x01);
                } else {
                    self.working_stack.push(0x00);
                }
            }
            _ => println!("Invalid EQU opcode"),
        }
    }

    pub fn opcode_neq(&mut self, opcode: u8) {
        match opcode {
            0x09 => {
                let bytes_are_equal: bool = self.working_stack.data
                    [self.working_stack.get_decremented_sp_value(1)]
                    == self.working_stack.data[self.working_stack.pointer];
                self.working_stack.pop_short();
                if bytes_are_equal {
                    self.working_stack.push(0x00);
                } else {
                    self.working_stack.push(0x01);
                }
            }
            _ => println!("Invalid NEQ opcode"),
        }
    }

    pub fn opcode_gth(&mut self, opcode: u8) {
        match opcode {
            0x0A => {
                let byte_is_greater = self.working_stack.data
                    [self.working_stack.get_decremented_sp_value(1)]
                    > self.working_stack.data[self.working_stack.pointer];
                self.working_stack.pop_short();

                if byte_is_greater {
                    self.working_stack.push(0x01);
                } else {
                    self.working_stack.push(0x00);
                }
            }
            0x8A => {
                if self.working_stack.data[self.working_stack.get_decremented_sp_value(1)]
                    > self.working_stack.data[self.working_stack.pointer]
                {
                    self.working_stack.push(0x01);
                } else {
                    self.working_stack.push(0x00);
                }
            }
            _ => println!("Invalid GTH opcode"),
        }
    }

    pub fn opcode_lth(&mut self, opcode: u8) {
        match opcode {
            0x0B => {
                let byte_is_greater = self.working_stack.data
                    [self.working_stack.get_decremented_sp_value(1)]
                    > self.working_stack.data[self.working_stack.pointer];
                self.working_stack.pop_short();

                if byte_is_greater {
                    self.working_stack.push(0x00);
                } else {
                    self.working_stack.push(0x01);
                }
            }
            _ => println!("Invalid GTH opcode"),
        }
    }

    pub fn opcode_jmp(&mut self, opcode: u8) -> usize {
        match opcode {
            0x6C => {
                let new_pc_address_offset = self.return_stack.pop_short();
                (new_pc_address_offset + 0x0100) as usize
            }
            _ => {
                println!("Invalid JMP opcode");
                0
            }
        }
    }

    pub fn opcode_jcn(&mut self, program_counter: usize, opcode: u8) -> usize {
        match opcode {
            0x0D => {
                let distance_to_move = self.working_stack.pop_short() >> 8;
                if distance_to_move != 0 {
                    (program_counter as i8 + distance_to_move as i8) as usize
                } else {
                    program_counter
                }
            }
            _ => {
                println!("Invalid JCN opcode");
                0
            }
        }
    }

    pub fn opcode_jsr(&mut self, program_counter: usize, opcode: u8) -> i16 {
        match opcode {
            0x2E => {
                self.return_stack.push_short(program_counter as u16);
                self.working_stack.pop_short() as i16 - 1
            }
            _ => {
                println!("Invalid JSR opcode");
                0
            }
        }
    }

    pub fn opcode_sth(&mut self, opcode: u8) {
        match opcode {
            0x0F => {
                let top_of_stack = self.working_stack.pop();
                self.return_stack.push(top_of_stack);
            }
            _ => println!("Invalid STH opcode"),
        }
    }

    pub fn opcode_ldz(&mut self, opcode: u8) {
        match opcode {
            0x10 => {
                let load_value_from_ram = self.ram[self.working_stack.pop() as usize];
                self.working_stack.push(load_value_from_ram);
            }
            0x30 => {
                let address = self.working_stack.pop() as usize;
                self.working_stack.push(self.ram[address + 1]);
                self.working_stack.push(self.ram[address]);
            }
            _ => println!("Invalid LDZ opcode"),
        }
    }

    pub fn opcode_deo(&mut self, opcode: u8) {
        match opcode & !0x1F {
            0 => {
                let console_command = self.working_stack.pop();
                if console_command == 0x18 {
                    print!("{}", self.working_stack.pop() as char);
                } else {
                    println!("Unknown console command");
                }
            }
            2kr => {
                let console_command = self.return_stack.data[self.return_stack.pointer];
                if console_command == 0x18 {
                    print!(
                        "{:?}",
                        self.return_stack.data[self.return_stack.get_decremented_sp_value(1)]
                            as char
                    );
                } else {
                    println!("Unknown console command");
                }
            }
            _ => println!("Invalid DEO opcode"),
        }
    }

    pub fn opcode_add(&mut self, opcode: u8) {
        match opcode {
            0x18 => {
                let sum_of_top = self.working_stack.pop() + self.working_stack.pop();
                self.working_stack.push(sum_of_top);
            }
            _ => println!("Invalid ADD opcode"),
        }
    }

    pub fn opcode_sub(&mut self, opcode: u8) {
        match opcode {
            0x19 => {
                let top_of_stack: [u8; 2] = self.working_stack.pop_short().to_be_bytes();
                self.working_stack
                    .push((top_of_stack[0] as i8 - top_of_stack[1] as i8) as u8);
            }
            _ => println!("Invalid SUB opcode"),
        }
    }

    pub fn opcode_mul(&mut self, opcode: u8) {
        match opcode {
            0x1A => {
                let top_of_stack: [u8; 2] = self.working_stack.pop_short().to_be_bytes();
                self.working_stack
                    .push((top_of_stack[0] as i8 * top_of_stack[1] as i8) as u8);

                println!("MUL")
            }
            _ => println!("Invalid MUL opcode"),
        }
    }

    pub fn opcode_div(&mut self, opcode: u8) {
        match opcode {
            0x1B => {
                if self.working_stack.data[self.working_stack.pointer] == 0 {
                    self.working_stack.pop_short();
                    self.working_stack.push(0);
                } else {
                    let top_of_stack: [u8; 2] = self.working_stack.pop_short().to_be_bytes();
                    println!("{} {}", top_of_stack[0], top_of_stack[1]);
                    self.working_stack
                        .push((top_of_stack[0] as i8 / top_of_stack[1] as i8) as u8);
                }
            }
            _ => println!("Invalid DIV opcode"),
        }
    }

    pub fn opcode_and(&mut self, opcode: u8) {
        match opcode {
            0x1C => {
                let top_of_stack: [u8; 2] = self.working_stack.pop_short().to_be_bytes();
                self.working_stack.push(top_of_stack[0] & top_of_stack[1]);
            }
            _ => println!("Invalid AND opcode"),
        }
    }

    pub fn opcode_or(&mut self, opcode: u8) {
        match opcode {
            0x1D => {
                let top_of_stack: [u8; 2] = self.working_stack.pop_short().to_be_bytes();
                self.working_stack.push(top_of_stack[0] | top_of_stack[1]);
            }
            _ => println!("Invalid OR opcode"),
        }
    }

    pub fn opcode_eor(&mut self, opcode: u8) {
        match opcode {
            0x1E => {
                let top_of_stack: [u8; 2] = self.working_stack.pop_short().to_be_bytes();
                self.working_stack.push(top_of_stack[0] ^ top_of_stack[1]);
            }
            _ => println!("Invalid EOR opcode"),
        }
    }

    pub fn opcode_sft(&mut self, opcode: u8) {
        match opcode {
            0x1F => {
                let top_of_stack = self.working_stack.pop();
                let bits_to_shift_right = top_of_stack & 0x0F;
                let bits_to_shift_left = top_of_stack >> 4;

                self.working_stack.data[self.working_stack.pointer] =
                    (self.working_stack.data[self.working_stack.pointer] >> bits_to_shift_right)
                        << bits_to_shift_left;
            }
            _ => println!("Invalid SFT opcode"),
        }
    }

    pub fn opcode_jump(&mut self, program_counter: usize, opcode: u8) -> i16 {
        match opcode {
            0x20 => {
                let top_of_stack = self.working_stack.pop();
                if top_of_stack != 0 {
                    let distance_to_move = (self.ram[program_counter + 1] as i16) << 8
                        | self.ram[program_counter + 2] as i16;
                    distance_to_move + 2
                } else {
                    2
                }
            }
            0x40 => {
                let distance_to_move: i16 = (self.ram[program_counter + 1] as i16) << 8
                    | self.ram[program_counter + 2] as i16;
                distance_to_move + 2
            }
            0x60 => {
                self.return_stack
                    .push((program_counter as u16 - 0x0100) as u8 + 2);
                let distance_to_move = (self.ram[program_counter + 1] as i16) << 8
                    | self.ram[program_counter + 2] as i16;
                distance_to_move + 2
            }
            0x80 => {
                self.working_stack.push(self.ram[program_counter + 1]);
                1
            }
            0xA0 => {
                self.working_stack.push(self.ram[program_counter + 1]);
                self.working_stack.push(self.ram[program_counter + 2]);
                2
            }
            _ => {
                println!("Invalid jump opcode");
                0
            }
        }
    }

    pub fn opcode_stz(&mut self, opcode: u8) {
        match opcode {
            0x11 => {
                let address_in_ram = self.working_stack.pop() as usize;
                self.ram[address_in_ram] = self.working_stack.pop();
            }
            0x31 => {
                let address_in_ram = self.working_stack.pop() as usize;
                self.ram[address_in_ram] = self.working_stack.pop();
                self.ram[address_in_ram + 1] = self.working_stack.pop();
            }
            _ => println!("Invalid STZ opcode"),
        }
    }

    pub fn opcode_sta(&mut self, opcode: u8) {
        match opcode {
            0x75 => {
                let address = self.return_stack.pop_short();
                self.ram[address as usize] = self.return_stack.pop();
                self.ram[(address + 1) as usize] = self.return_stack.pop();
            }
            _ => println!("Invalid STA opcode"),
        }
    }

    pub fn opcode_lda(&mut self, opcode: u8) {
        match opcode {
            0x94 => {
                let address = self.working_stack.data[self.working_stack.pointer];
                let value_at_address = self.ram[0x0100 + address as usize];
                self.working_stack.push(value_at_address);
            }
            _ => println!("Invalid STA opcode"),
        }
    }
}

#[derive(Clone, Copy)]
pub struct Stack {
    pub data: [u8; 256],
    pub pointer: usize,
}

impl Stack {
    pub fn push(&mut self, byte: u8) {
        if self.pointer == self.data.len() - 1 {
            self.pointer = 0;
        } else {
            self.pointer += 1;
        }
        self.data[self.pointer] = byte;
    }

    pub fn push_short(&mut self, push_amount: u16) {
        self.push((push_amount >> 8) as u8);
        self.push((push_amount & !0xFF00) as u8);
    }

    pub fn pop(&mut self) -> u8 {
        let top_of_stack: u8 = self.data[self.pointer];
        self.data[self.pointer] = 0;

        if self.pointer == 0 {
            self.pointer = self.data.len() - 1;
        } else {
            self.pointer -= 1;
        }

        top_of_stack
    }

    pub fn pop_short(&mut self) -> u16 {
        self.pop() as u16 | (self.pop() as u16) << 8
    }

    // need peek --> data access not priv

    // stack_pointer_wrapping_sub --> from Mr. Rust
    // pointer would be u8
    pub fn get_decremented_sp_value(&self, subtract_value: usize) -> usize {
        if self.pointer == 0 {
            self.data.len() - subtract_value
        } else {
            self.pointer - subtract_value
        }
    }
}

fn initiate_memory() -> UXNMemory {
    let stack: Stack = Stack {
        data: [0; 256],
        pointer: 255,
    };

    UXNMemory {
        ram: [0; 65536],
        working_stack: stack,
        return_stack: stack,
        devices: [0; 256],
    }
}

fn get_rom_contents(file_path: &String) -> Vec<u8> {
    let contents = fs::read(file_path).expect("Can't find the ROM");

    contents
}

fn load_rom_into_ram(memory: &mut UXNMemory, rom: Vec<u8>) {
    assert!((memory.ram.len() - 0x0100) > rom.len(), "ROM too thic");

    for (index, byte) in rom.iter().enumerate() {
        memory.ram[0x0100 + index] = *byte;
    }
}

fn evaluate_byte(memory: &mut UXNMemory) {
    // pc should be in UXNMemory
    let mut pc: usize = 0x0100;

    loop {
        let byte_in_ram = memory.ram[pc];

        if byte_in_ram == 0 {
            break;
        }

        // see uxntal opcode reference
        let opcode_table_row_odd = (byte_in_ram >> 4) % 2;
        let opcode_table_column = byte_in_ram & !0xF0; 
        if opcode_table_row_odd == 0 {
            match opcode_table_column {
                0x00 => pc = (pc as i16 + memory.opcode_jump(pc, byte_in_ram)) as usize,
                0x01 => memory.opcode_inc(byte_in_ram),
                0x02 => memory.opcode_pop(byte_in_ram),
                0x03 => memory.opcode_nip(byte_in_ram),
                0x04 => memory.opcode_swp(byte_in_ram),
                0x05 => memory.opcode_rot(byte_in_ram),
                0x06 => memory.opcode_dup(byte_in_ram),
                0x07 => memory.opcode_ovr(byte_in_ram),
                0x08 => memory.opcode_equ(byte_in_ram),
                0x09 => memory.opcode_neq(byte_in_ram),
                0x0A => memory.opcode_gth(byte_in_ram),
                0x0B => memory.opcode_lth(byte_in_ram),
                0x0C => pc = memory.opcode_jmp(byte_in_ram),
                0x0D => pc = memory.opcode_jcn(pc, byte_in_ram),
                0x0E => pc = memory.opcode_jsr(pc, byte_in_ram) as usize,
                0x0F => memory.opcode_sth(byte_in_ram),
                _ => println!("Unknown opcode: {:x}", byte_in_ram),
            }
        } else {
            match opcode_table_column {
                0x00 => memory.opcode_ldz(byte_in_ram),
                0x01 => memory.opcode_stz(byte_in_ram),
                // 0x02 => memory.opcode_ldr(byte_in_ram),
                // 0x03 => memory.opcode_str(byte_in_ram),
                0x04 => memory.opcode_lda(byte_in_ram),
                0x05 => memory.opcode_sta(byte_in_ram),
                // 0x06 => memory.opcode_dei(byte_in_ram),
                0x07 => {
                    memory.opcode_deo(byte_in_ram);
                }
                0x08 => memory.opcode_add(byte_in_ram),
                0x09 => memory.opcode_sub(byte_in_ram),
                0x0A => memory.opcode_mul(byte_in_ram),
                0x0B => memory.opcode_div(byte_in_ram),
                0x0C => memory.opcode_and(byte_in_ram),
                0x0D => memory.opcode_or(byte_in_ram),
                0x0E => memory.opcode_eor(byte_in_ram),
                0x0F => memory.opcode_sft(byte_in_ram),
                _ => println!("Unknown opcode: {:x}", byte_in_ram),
            }
        }

        // on read pop always, push back if need --> to top of loop
        pc += 1;
        // println!("{:x}", byte_in_ram);
        // for byte in 0..8 {
        //     print!("{:x} ", memory.working_stack.data[byte]);
        // }
        // println!("");
        // println!("");
    }
}

fn main() {
    // During boot, the stacks, device and addresable memories are zeroed
    let mut uxn_memory: UXNMemory = initiate_memory();

    let args: Vec<String> = env::args().collect();
    let file_path = &args[1];
    let rom_bytes = get_rom_contents(&file_path);

    load_rom_into_ram(&mut uxn_memory, rom_bytes);
    evaluate_byte(&mut uxn_memory);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uxn_memory_init() {
        let uxn_memory: UXNMemory = initiate_memory();

        assert!(uxn_memory.ram == [0; 65536] && uxn_memory.working_stack.data == [0; 256]);
    }

    #[test]
    fn data_loaded_to_correct_location() {
        let mut uxn_memory: UXNMemory = initiate_memory();
        let rom_bytes = vec![
            0xa0, 0x01, 0x12, 0x94, 0x06, 0x20, 0x00, 0x03, 0x02, 0x22, 0x00, 0x80, 0x18, 0x17,
            0x21, 0x40, 0xff, 0xf1, 0x48, 0x65, 0x6c, 0x6c, 0x6f, 0x20, 0x57, 0x6f, 0x72, 0x6c,
            0x64, 0x21, 0x00,
        ];
        let len_of_rom = rom_bytes.len();
        let copy = rom_bytes.clone();
        load_rom_into_ram(&mut uxn_memory, rom_bytes);

        assert!(uxn_memory.ram[0x0100..(0x0100 + len_of_rom)] == copy);
    }

    #[test]
    fn stack_push() {
        let mut uxn_memory: UXNMemory = initiate_memory();
        let mut test_slice: [u8; 256] = [0; 256];

        for iter in 0..5 {
            uxn_memory.working_stack.push(0x00 + iter);
            test_slice[iter as usize] = 0x00 + iter;
        }

        assert_eq!(uxn_memory.working_stack.data, test_slice);
    }

    #[test]
    fn stack_push_overflow() {
        let mut uxn_memory: UXNMemory = initiate_memory();
        let mut test_slice: [u8; 256] = [0; 256];

        for iter in 0..256 as u16 {
            uxn_memory.working_stack.push(0x00 + iter as u8);
            test_slice[iter as usize] = 0x00 + iter as u8;
        }

        uxn_memory.working_stack.push(0xFF);
        test_slice[0] = 0xFF;

        assert_eq!(uxn_memory.working_stack.data, test_slice);
    }

    #[test]
    fn stack_pop() {
        let mut uxn_memory: UXNMemory = initiate_memory();
        let mut test_slice: [u8; 256] = [0; 256];

        for iter in 0..5 {
            uxn_memory.working_stack.push(0x00 + iter);
            test_slice[iter as usize] = 0x00 + iter;
        }

        uxn_memory.working_stack.pop();
        test_slice[4] = 0;

        assert_eq!(uxn_memory.working_stack.data, test_slice);
    }

    #[test]
    fn stack_pop_underflow() {
        let mut uxn_memory: UXNMemory = initiate_memory();
        let mut test_slice: [u8; 256] = [0; 256];

        for iter in 0..256 as i16 {
            uxn_memory.working_stack.push(0x00 + iter as u8);
        }

        for _iter in 0..257 {
            uxn_memory.working_stack.pop();
        }

        uxn_memory.working_stack.push(0xFF);
        test_slice[255] = 0xFF;

        assert_eq!(uxn_memory.working_stack.data, test_slice);
    }

    #[test]
    fn opcode_inc() {
        let mut uxn_memory: UXNMemory = initiate_memory();
        let mut test_slice: [u8; 256] = [0; 256];

        uxn_memory.working_stack.push(0x01);

        uxn_memory.ram[0x0100] = 0x01;
        test_slice[0] = 0x02;

        evaluate_byte(&mut uxn_memory);

        assert_eq!(uxn_memory.working_stack.data, test_slice);
    }

    #[test]
    fn opcode_nip() {
        let mut uxn_memory: UXNMemory = initiate_memory();
        let mut test_slice: [u8; 256] = [0; 256];

        uxn_memory.working_stack.push(0x0b);
        uxn_memory.working_stack.push(0x0a);

        uxn_memory.ram[0x0100] = 0x03;
        test_slice[0] = 0x0a;

        evaluate_byte(&mut uxn_memory);

        assert_eq!(uxn_memory.working_stack.data, test_slice);
        assert_eq!(uxn_memory.working_stack.pointer, 0);
    }

    #[test]
    fn opcode_swp() {
        let mut uxn_memory: UXNMemory = initiate_memory();
        let mut test_slice: [u8; 256] = [0; 256];

        uxn_memory.working_stack.push(0x0a);
        uxn_memory.working_stack.push(0x0b);

        uxn_memory.ram[0x0100] = 0x04;
        test_slice[0] = 0x0b;
        test_slice[1] = 0x0a;

        evaluate_byte(&mut uxn_memory);

        assert_eq!(uxn_memory.working_stack.data, test_slice);
        assert_eq!(uxn_memory.working_stack.pointer, 1);
    }

    #[test]
    fn opcode_rot() {
        let mut uxn_memory: UXNMemory = initiate_memory();
        let mut test_slice: [u8; 256] = [0; 256];

        uxn_memory.working_stack.push(0x12);
        uxn_memory.working_stack.push(0x34);
        uxn_memory.working_stack.push(0x56);

        uxn_memory.ram[0x0100] = 0x05;
        test_slice[0] = 0x34;
        test_slice[1] = 0x56;
        test_slice[2] = 0x12;

        evaluate_byte(&mut uxn_memory);

        assert_eq!(uxn_memory.working_stack.data, test_slice);
    }

    #[test]
    fn opcode_dup() {
        let mut uxn_memory: UXNMemory = initiate_memory();
        let mut test_slice: [u8; 256] = [0; 256];

        uxn_memory.working_stack.push(0x12);
        uxn_memory.working_stack.push(0x34);

        uxn_memory.ram[0x0100] = 0x06;
        test_slice[0] = 0x12;
        test_slice[1] = 0x34;
        test_slice[2] = 0x34;

        evaluate_byte(&mut uxn_memory);

        assert_eq!(uxn_memory.working_stack.data, test_slice);
    }

    #[test]
    fn opcode_ovr() {
        let mut uxn_memory: UXNMemory = initiate_memory();
        let mut test_slice: [u8; 256] = [0; 256];

        uxn_memory.working_stack.push(0x12);
        uxn_memory.working_stack.push(0x34);

        uxn_memory.ram[0x0100] = 0x07;
        test_slice[0] = 0x12;
        test_slice[1] = 0x34;
        test_slice[2] = 0x12;

        evaluate_byte(&mut uxn_memory);

        assert_eq!(uxn_memory.working_stack.data, test_slice);
    }

    #[test]
    fn opcode_equ_equal() {
        let mut uxn_memory: UXNMemory = initiate_memory();
        let mut test_slice: [u8; 256] = [0; 256];

        uxn_memory.working_stack.push(0x12);
        uxn_memory.working_stack.push(0x12);

        uxn_memory.ram[0x0100] = 0x08;
        test_slice[0] = 0x01;

        evaluate_byte(&mut uxn_memory);

        assert_eq!(uxn_memory.working_stack.data, test_slice);
    }

    #[test]
    fn opcode_equ_not_equal() {
        let mut uxn_memory: UXNMemory = initiate_memory();
        let mut test_slice: [u8; 256] = [0; 256];

        uxn_memory.working_stack.push(0x12);
        uxn_memory.working_stack.push(0x32);

        uxn_memory.ram[0x0100] = 0x08;

        evaluate_byte(&mut uxn_memory);

        assert_eq!(uxn_memory.working_stack.data, test_slice);
    }

    #[test]
    fn opcode_gth_greater() {
        let mut uxn_memory: UXNMemory = initiate_memory();
        let mut test_slice: [u8; 256] = [0; 256];

        uxn_memory.working_stack.push(0x34);
        uxn_memory.working_stack.push(0x12);

        uxn_memory.ram[0x0100] = 0x0A;
        test_slice[0] = 0x01;

        evaluate_byte(&mut uxn_memory);

        assert_eq!(uxn_memory.working_stack.data, test_slice);
    }

    #[test]
    fn opcode_gth_lesser() {
        let mut uxn_memory: UXNMemory = initiate_memory();
        let mut test_slice: [u8; 256] = [0; 256];

        uxn_memory.working_stack.push(0x12);
        uxn_memory.working_stack.push(0x34);

        uxn_memory.ram[0x0100] = 0x0A;
        test_slice[0] = 0x00;

        evaluate_byte(&mut uxn_memory);

        assert_eq!(uxn_memory.working_stack.data, test_slice);
    }

    #[test]
    fn opcode_add() {
        let mut uxn_memory: UXNMemory = initiate_memory();
        let mut test_slice: [u8; 256] = [0; 256];

        uxn_memory.working_stack.push(0x1a);
        uxn_memory.working_stack.push(0x2e);

        uxn_memory.ram[0x0100] = 0x18;
        test_slice[0] = 0x48;

        evaluate_byte(&mut uxn_memory);

        assert_eq!(uxn_memory.working_stack.data, test_slice);
    }

    #[test]
    fn opcode_sub() {
        let mut uxn_memory_positive: UXNMemory = initiate_memory();
        let mut uxn_memory_negative: UXNMemory = initiate_memory();
        let mut test_slice_positive: [u8; 256] = [0; 256];
        let mut test_slice_negative: [u8; 256] = [0; 256];

        uxn_memory_positive.working_stack.push(0x08);
        uxn_memory_positive.working_stack.push(0x03);
        uxn_memory_negative.working_stack.push(0x03);
        uxn_memory_negative.working_stack.push(0x08);

        uxn_memory_positive.ram[0x0100] = 0x19;
        uxn_memory_negative.ram[0x0100] = 0x19;
        test_slice_positive[0] = 0x05;
        test_slice_negative[0] = 0xfb;

        evaluate_byte(&mut uxn_memory_positive);
        evaluate_byte(&mut uxn_memory_negative);

        assert_eq!(uxn_memory_positive.working_stack.data, test_slice_positive);
        assert_eq!(uxn_memory_negative.working_stack.data, test_slice_negative);
    }

    #[test]
    fn opcode_mul() {
        let mut uxn_memory_positive: UXNMemory = initiate_memory();
        let mut uxn_memory_negative: UXNMemory = initiate_memory();
        let mut test_slice_positive: [u8; 256] = [0; 256];
        let mut test_slice_negative: [u8; 256] = [0; 256];

        uxn_memory_positive.working_stack.push(0x03);
        uxn_memory_positive.working_stack.push(0x08);
        uxn_memory_negative.working_stack.push(0xFF);
        uxn_memory_negative.working_stack.push(0x08);

        uxn_memory_positive.ram[0x0100] = 0x1A;
        uxn_memory_negative.ram[0x0100] = 0x1A;
        test_slice_positive[0] = 0x18;
        test_slice_negative[0] = 0xf8;

        evaluate_byte(&mut uxn_memory_positive);
        evaluate_byte(&mut uxn_memory_negative);

        assert_eq!(uxn_memory_positive.working_stack.data, test_slice_positive);
        assert_eq!(uxn_memory_negative.working_stack.data, test_slice_negative);
    }

    #[test]
    fn opcode_div() {
        let mut uxn_memory_positive: UXNMemory = initiate_memory();
        let mut uxn_memory_negative: UXNMemory = initiate_memory();
        let mut test_slice_positive: [u8; 256] = [0; 256];
        let mut test_slice_negative: [u8; 256] = [0; 256];

        uxn_memory_positive.working_stack.push(0x10);
        uxn_memory_positive.working_stack.push(0x02);

        uxn_memory_negative.working_stack.push(0x10);
        uxn_memory_negative.working_stack.push(0x00);

        uxn_memory_positive.ram[0x0100] = 0x1B;
        uxn_memory_negative.ram[0x0100] = 0x1B;
        test_slice_positive[0] = 0x08;
        test_slice_negative[0] = 0x00;

        evaluate_byte(&mut uxn_memory_positive);
        evaluate_byte(&mut uxn_memory_negative);

        assert_eq!(uxn_memory_positive.working_stack.data, test_slice_positive);
        // assert_eq!(uxn_memory_negative.working_stack.data, test_slice_negative);
    }

    #[test]
    fn opcode_and() {
        let mut uxn_memory: UXNMemory = initiate_memory();
        let mut test_slice: [u8; 256] = [0; 256];

        uxn_memory.working_stack.push(0xfc);
        uxn_memory.working_stack.push(0x3f);

        uxn_memory.ram[0x0100] = 0x1C;
        test_slice[0] = 0x3C;

        evaluate_byte(&mut uxn_memory);

        assert_eq!(uxn_memory.working_stack.data, test_slice);
    }

    #[test]
    fn opcode_sft() {
        let mut uxn_memory: UXNMemory = initiate_memory();
        let mut test_slice: [u8; 256] = [0; 256];

        uxn_memory.working_stack.push(0xFF);
        uxn_memory.working_stack.push(0x25);

        uxn_memory.ram[0x0100] = 0x1F;
        test_slice[0] = 0x1C;

        evaluate_byte(&mut uxn_memory);

        assert_eq!(uxn_memory.working_stack.data, test_slice);
    }

    #[test]
    fn stack_math() {
        let mut uxn_memory: UXNMemory = initiate_memory();
        let rom_bytes = vec![
            0x80, 0x0a, 0x80, 0x0b, 0x04, 0x03, 0x02, 0x80, 0x02, 0x80, 0x10, 0x18, 0x80, 0x04,
            0x80, 0x08, 0x19, 0x80, 0x08, 0x80, 0x04, 0x1a, 0x80, 0x10, 0x80, 0x02, 0x1b, 0x00,
        ];

        load_rom_into_ram(&mut uxn_memory, rom_bytes);
        evaluate_byte(&mut uxn_memory);

        assert_eq!(
            uxn_memory.working_stack.data[0..4],
            [0x12, 0xFC, 0x20, 0x08]
        );
        assert_eq!(uxn_memory.working_stack.pointer, 3);
    }

    #[test]
    fn opcode_lit() {
        let mut uxn_memory: UXNMemory = initiate_memory();
        let rom_bytes = vec![
            0x80, 0x12, 0x80, 0x12, 0x80, 0x12, 0xa0, 0x12, 0x34, 0xa0, 0x12, 0x34, 0xa0, 0x12,
            0x34, 0x80, 0x48, 0x80, 0x18, 0x17, 0xa0, 0x69, 0x18, 0x17, 0x00,
        ];

        load_rom_into_ram(&mut uxn_memory, rom_bytes);
        evaluate_byte(&mut uxn_memory);

        assert_eq!(
            uxn_memory.working_stack.data[0..9],
            [0x12, 0x12, 0x12, 0x12, 0x34, 0x12, 0x34, 0x12, 0x34]
        );
        assert_eq!(uxn_memory.working_stack.pointer, 8);
    }

    #[test]
    fn opcode_jsr_jmp() {
        let mut uxn_memory: UXNMemory = initiate_memory();
        let rom_bytes = vec![
            0x80, 0x12, 0x60, 0x00, 0x09, 0xa0, 0x01, 0x0a, 0x2e, 0x00, 0x80, 0x00, 0x04, 0x6c,
            0x06, 0x18, 0x6c, 0x00,
        ];

        load_rom_into_ram(&mut uxn_memory, rom_bytes);
        evaluate_byte(&mut uxn_memory);

        assert_eq!(uxn_memory.working_stack.data[0..2], [0x00, 0x24]);
        assert_eq!(uxn_memory.working_stack.pointer, 1);
    }

    #[test]
    fn opcode_ldz_stz() {
        let mut uxn_memory: UXNMemory = initiate_memory();
        let rom_bytes = vec![
            0x80, 0x12, 0x80, 0x00, 0x11, 0x80, 0x00, 0x10, 0xA0, 0x34, 0x56, 0x80, 0x01, 0x31,
            0x80, 0x01, 0x30, 0x00,
        ];

        load_rom_into_ram(&mut uxn_memory, rom_bytes);
        evaluate_byte(&mut uxn_memory);

        assert_eq!(uxn_memory.working_stack.data[0..3], [0x12, 0x34, 0x56]);
        assert_eq!(uxn_memory.working_stack.pointer, 2);
    }

    #[test]
    fn opcode_compare() {
        let mut uxn_memory: UXNMemory = initiate_memory();
        let rom_bytes = vec![
            0x80, 0x80, 0x80, 0x01, 0x20, 0x00, 0x01, 0x01, 0x80, 0x00, 0x20, 0x00, 0x01, 0x01,
            0x80, 0x08, 0x80, 0x04, 0x08, 0x20, 0x00, 0x01, 0x01, 0x80, 0x08, 0x80, 0x04, 0x09,
            0x20, 0x00, 0x01, 0x01, 0x80, 0x08, 0x80, 0x04, 0x0a, 0x20, 0x00, 0x01, 0x01, 0x80,
            0x08, 0x80, 0x04, 0x0b, 0x80, 0x01, 0x0d, 0x01, 0x00,
        ];

        load_rom_into_ram(&mut uxn_memory, rom_bytes);
        evaluate_byte(&mut uxn_memory);

        assert_eq!(uxn_memory.working_stack.data[0], 0x83);
        assert_eq!(uxn_memory.working_stack.pointer, 0);
    }

    #[test]
    fn loops() {
        let mut uxn_memory: UXNMemory = initiate_memory();
        let rom_bytes = vec![
            0x80, 0x08, 0x80, 0x00, 0x06, 0x60, 0x00, 0x07, 0x01, 0x8a, 0x20, 0xff, 0xf7, 0x22,
            0x00, 0x80, 0x30, 0x18, 0x80, 0x18, 0x17, 0x6c, 0x00,
        ];

        load_rom_into_ram(&mut uxn_memory, rom_bytes);
        evaluate_byte(&mut uxn_memory);

        assert_eq!(uxn_memory.working_stack.data[0], 0);
    }
}
