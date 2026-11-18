use std::fmt::Display;

use num_enum::TryFromPrimitive;

#[repr(u8)]
#[allow(non_camel_case_types)]
#[derive(Clone, Debug, TryFromPrimitive)]
pub enum OpCode {
    OP_RETURN,
}

impl Display for OpCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            &OpCode::OP_RETURN => write!(f, "OP_RETURN"),
        }
    }
}

#[derive(Default)]
pub struct Chunk {
    chunk_vec: Vec<u8>
}
impl Chunk {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn write(&mut self, x: u8) {
        self.chunk_vec.push(x);
    }
    pub fn print_disassembled(&self, name: &str) {
        println!(" -- {name} -- ");
        let mut offset = 0;
        while offset < self.chunk_vec.len() {
            offset = self.disassemble_instr(offset);
        }
    }
    fn disassemble_instr(&self, offset: usize) -> usize {
        print!(" {:04} ", offset);
        match OpCode::try_from(*self.chunk_vec.get(offset).unwrap()) {
            Ok(OpCode::OP_RETURN) => {
                println!("{:#?}", OpCode::OP_RETURN);
                offset + 1
            },
            Err(_) => 1
        }
    }
}