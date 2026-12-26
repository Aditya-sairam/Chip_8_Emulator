// CHIP-8 warm-up: hex, bits, and u8/u16 in Rust
//
// How to use:
//   1. Put this file in a Cargo project as src/lib.rs (or run: rustc --test warmup.rs && ./warmup)
//   2. Replace each `todo!()` with your own implementation.
//   3. Run `cargo test` and work until everything is green.
//
// Rules: no AI for the answers. Docs (doc.rust-lang.org/std) and the compiler are fine.
// Useful search terms: "rust wrapping_add", "overflowing_add", "u8 shifts", "u16 from u8".
// Budget: about 1 hour. Spend at most 30 min stuck on any one exercise.

// ---------- 1. Nibbles ----------
// A nibble is 4 bits (one hex digit). 0xA2 -> high nibble 0xA, low nibble 0x2.


pub fn high_nibble(byte: u8) -> u8 {
    byte >> 4
}

pub fn low_nibble(byte: u8) -> u8 {
    byte & 0b0000_1111
}

// ---------- 2. Splitting an opcode ----------
// A CHIP-8 opcode is 16 bits: 0xA2F0 -> (0xA, 0x2, 0xF, 0x0).
// Hint: you may reuse your functions above, or do it with shifts and masks directly.

pub fn split_nibbles(op: u16) -> (u8, u8, u8, u8) {
    let first_nibble = (op >> 12) as u8;
   
    let second_nibble = ((op & 0b0000_1111_0000_0000) >> 8) as u8;
    let third_nibble = ((op & 0b0000_0000_1111_0000) >> 4) as u8;
    let fourth_nibble = (op & 0b0000_0000_0000_1111) as u8;
    (first_nibble,second_nibble,third_nibble,fourth_nibble)

}

// ---------- 3. Fields inside an opcode ----------
// nnn = the lowest 12 bits.   0xA2F0 -> 0x2F0
// kk  = the lowest 8 bits.    0xA2F0 -> 0xF0

pub fn nnn(op: u16) -> u16 {
    (op << 4) >> 4
}

pub fn kk(op: u16) -> u8 {
    ((op << 8) >> 8) as u8
}

// ---------- 4. Fetching ----------
// Instructions are stored as 2 bytes, big-endian (high byte first).
// Read the 2 bytes at `pc` and `pc + 1` and combine them into one u16.
// [0x12, 0x34] -> 0x1234

pub fn fetch(memory: &[u8], pc: usize) -> u16 {
    let _res:u16 =  0;
  
    let high_nibbles = (memory[pc] as u16) << 8;
    let low_nibbles = ((memory[pc+1] as u16) << 8) >> 8;
    high_nibbles | low_nibbles
    
}

// ---------- 5. Add with carry ----------
// Add two u8s, wrapping around on overflow.
// Return (result, flag) where flag is 1 if the addition overflowed, otherwise 0.
// (In CHIP-8 that flag goes into register VF.)
// 200 + 100 = 300, which wraps to 44, flag 1.

pub fn add_with_carry(a: u8, b: u8) -> (u8, u8) {
    let (val,res) = a.overflowing_add(b);
    
    if res {
        (val,1)
    } else{
        (val,0)
    }
    
}

// ---------- 6. Subtract with "not borrow" ----------
// Compute a - b, wrapping. In CHIP-8 the flag is 1 if a >= b (no borrow), otherwise 0.
// 5 - 3 = (2, 1)
// 3 - 5 = (254, 0)
// 5 - 5 = (0, 1)

pub fn sub_with_flag(a: u8, b: u8) -> (u8, u8) {
    let compliment = !b + 0b0000_0001;
    let (val,flag) = a.overflowing_add(compliment);
    if flag {
        (val,1)
    } else{
        (val,0)
    }
    
}


fn helper_bit_spliter(res:&mut u16) -> Vec<u32>{
    let mut res_vec:Vec<u32> = vec![];
    while *res > 0 {
        let  mut temp = 1_u16;
        while temp*2 <= *res {
            temp *= 2;
        }
        println!("The temp value is, {}",temp);
        println!("The res value is {}",res);
        *res -= temp;
        res_vec.push(temp.ilog2());
    }
    res_vec
}
// ---------- 7. Reading a bit (for sprites) ----------
// Sprites are rows of bytes where each bit is a pixel. Bit index 0 is the LEFTMOST pixel,
// which is the MOST significant bit.
// get_bit(0b1010_0000, 0) -> true, index 1 -> false, index 2 -> true

pub fn get_bit(byte: u8, index: u8) -> bool {
    // let mut res_vec = vec![];
    let mut res = byte as u16;
    let res_vec = helper_bit_spliter(&mut res);
    for ele in res_vec.iter(){
        let temp = 7-ele;
        if temp as u8 == index{
           return true; 
        }
    }
    false
    
}

// ---------- 8. Shifts that report the lost bit ----------
// shift_right: returns (byte >> 1, the bit that fell off the right end)
// shift_left:  returns (byte << 1 as u8, the bit that fell off the left end)
// Careful about what happens when `<<` pushes bits out of a u8.

pub fn shift_right(byte: u8) -> (u8, u8) {
    let res = byte >> 1;
    if byte.is_multiple_of(2){
        return (res,0);
    }
    (res,1)
}

pub fn shift_left(byte: u8) -> (u8, u8) {
    let checker = 7;
    let checker= checker as u32;
    let checker = &checker;
    let mut temp = byte as u16;
    let res = byte << 1;
    let res_vec = helper_bit_spliter(&mut temp);
    if res_vec.contains(checker) {
        (res,1)
    } else{
        (res,0)
    }
}

// ---------- 9. A mini decoder ----------
// Return a short name for an opcode, using `match` on its pieces.
//   0x00E0 -> "clear"
//   0x1nnn -> "jump"
//   0x6xkk -> "set"
//   0x7xkk -> "add"
//   0xAnnn -> "set index"
//   anything else -> "unknown"
// Hint: match on the tuple from split_nibbles, or on (op & 0xF000).

pub fn describe(op: u16) -> &'static str {
    let tup = split_nibbles(op);
    match tup {
        (0,0,14,0) =>{
            "clear"
        },
        (1,_,_,_) =>{
            "jump"
        },
        (6,_,_,_) =>{
            "set"
        },
        (7,_,_,_) =>{
            "add"
        },
        (10,_,_,_)=>{
            "set index"
        },
        _ =>{
            "unknown"
        }
    }
    
}

// ---------- 10. A tiny machine (the boss fight) ----------
// Build a mini version of what you'll write on Friday.
//   - memory: 4096 bytes, all zero
//   - registers: 16 u8 values (V0..VF), all zero
//   - copy `program` into memory starting at address 0x200
//   - pc starts at 0x200
//   - loop while pc is inside the program: fetch an opcode, advance pc by 2, then run it
//   - support only:
//       6xkk  -> Vx = kk
//       7xkk  -> Vx = Vx + kk  (wrapping, and does NOT touch VF)
//   - for any other opcode, panic!("unknown opcode")
//   - return the registers when done
// x is the second nibble of the opcode.

pub fn run(program: &[u8]) -> [u8; 16] {
    let mut res :[u8;16] = [0;16];
    let mut combined = vec![];
    for(index,_) in program.iter().enumerate().step_by(2) {
        let coerce = u16::from_be_bytes([program[index],program[index+1]]);
        combined.push(coerce);
    }
    for op in combined.iter() {
        let(nibble1,nibble2,nibble3,nibble4) = split_nibbles(*op);
        match nibble1 {
            6 => {
                res[nibble2 as usize] =  (nibble3 << 4) | (nibble4 & 0x0F);
            }
            7 =>{
                let (temp,_) = add_with_carry(res[nibble2 as usize],(nibble3 << 4) | (nibble4 & 0x0F));
                res[nibble2 as usize] = temp;
            },
            _ => {
                panic!("unknown code");
            }
        }
    }
  
    res
    
}

// ======================= TESTS (don't edit) =======================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn t01_nibbles() {
        assert_eq!(high_nibble(0xA2), 0xA);
        assert_eq!(low_nibble(0xA2), 0x2);
        assert_eq!(high_nibble(0x0F), 0x0);
        assert_eq!(low_nibble(0xFF), 0xF);
    }

    #[test]
    fn t02_split() {
        assert_eq!(split_nibbles(0xA2F0), (0xA, 0x2, 0xF, 0x0));
        assert_eq!(split_nibbles(0x00E0), (0x0, 0x0, 0xE, 0x0));
        assert_eq!(split_nibbles(0xFFFF), (0xF, 0xF, 0xF, 0xF));
    }

    #[test]
    fn t03_fields() {
        assert_eq!(nnn(0xA2F0), 0x2F0);
        assert_eq!(kk(0xA2F0), 0xF0);
        assert_eq!(nnn(0x1ABC), 0xABC);
        assert_eq!(kk(0x6A05), 0x05);
    }

    #[test]
    fn t04_fetch() {
        let mem = [0x12, 0x34, 0x56];
        assert_eq!(fetch(&mem, 0), 0x1234);
        assert_eq!(fetch(&mem, 1), 0x3456);
    }

    #[test]
    fn t05_add_carry() {
        assert_eq!(add_with_carry(200, 100), (44, 1));
        assert_eq!(add_with_carry(1, 2), (3, 0));
        assert_eq!(add_with_carry(255, 1), (0, 1));
        assert_eq!(add_with_carry(255, 0), (255, 0));
    }

    #[test]
    fn t06_sub_flag() {
        assert_eq!(sub_with_flag(5, 3), (2, 1));
        assert_eq!(sub_with_flag(3, 5), (254, 0));
        assert_eq!(sub_with_flag(5, 5), (0, 1));
    }

    #[test]
    fn t07_get_bit() {
        assert_eq!(get_bit(0b1010_0000, 0), true);
        assert_eq!(get_bit(0b1010_0000, 1), false);
        assert_eq!(get_bit(0b1010_0000, 2), true);
        assert_eq!(get_bit(0b1010_0000, 7), false);
        assert_eq!(get_bit(0b0000_0001, 7), true);
    }

    #[test]
    fn t08_shifts() {
        assert_eq!(shift_right(0b0000_0101), (0b0000_0010, 1));
        assert_eq!(shift_right(0b0000_0100), (0b0000_0010, 0));
        assert_eq!(shift_left(0b1000_0001), (0b0000_0010, 1));
        assert_eq!(shift_left(0b0100_0001), (0b1000_0010, 0));
    }

    #[test]
    fn t09_describe() {
        assert_eq!(describe(0x00E0), "clear");
        assert_eq!(describe(0x1234), "jump");
        assert_eq!(describe(0x6A05), "set");
        assert_eq!(describe(0x7A05), "add");
        assert_eq!(describe(0xA2F0), "set index");
        assert_eq!(describe(0x8001), "unknown");
    }

    #[test]
    fn t10_run() {
        // V0 = 5; V1 = 10; V0 += 3; V1 += 255 (wraps)
        let program = [0x60, 0x05, 0x61, 0x0A, 0x70, 0x03, 0x71, 0xFF];
        let regs = run(&program);
        assert_eq!(regs[0], 8);
        assert_eq!(regs[1], 9);
        assert_eq!(regs[0xF], 0); // 7xkk must not touch VF
        assert_eq!(regs[2], 0);
    }

    #[test]
    #[should_panic]
    fn t10_run_unknown_panics() {
        run(&[0xFF, 0xFF]);
    }
}

