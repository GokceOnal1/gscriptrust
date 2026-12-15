use std::fmt::Display;
use super::value_pool::*;
use num_enum::TryFromPrimitive;

#[repr(u8)]
#[allow(non_camel_case_types)]
#[derive(Clone, Debug, TryFromPrimitive)]
pub enum OpCode {
    OP_RETURN,
    OP_CONSTANT,
    OP_NEGATE,
    OP_ADD,
    OP_SUBTRACT,
    OP_MULTIPLY,
    OP_DIVIDE
}

impl Display for OpCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self {
            OpCode::OP_RETURN => write!(f, "OP_RETURN"),
            OpCode::OP_CONSTANT => write!(f, "OP_CONSTANT"),
            OpCode::OP_NEGATE => write!(f, "OP_NEGATE"),
            OpCode::OP_ADD => write!(f, "OP_ADD"),
            OpCode::OP_SUBTRACT => write!(f, "OP_SUBTRACT"),
            OpCode::OP_MULTIPLY => write!(f, "OP_MULTIPLY"),
            OpCode::OP_DIVIDE => write!(f, "OP_DIVIDE")
        }
    }
}

#[derive(Default)]
pub struct Chunk {
    chunk_vec: Vec<u8>,
    values: ValuePool,
    lines_vec: Vec<usize>
}
impl Chunk {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn byte_at(&self, i: usize) -> u8 {
        *self.chunk_vec.get(i as usize).unwrap()
    }
    pub fn val_at(&self, i: u8) -> f32 {
        self.values.value_at(i as usize)
    } 
    //implement run-length encoding for line number tracking in the future
    pub fn write_c(&mut self, x: u8, line: usize) {
        self.chunk_vec.push(x);
        self.lines_vec.push(line);
    }
    pub fn write_vp(&mut self, v: f32) -> Option<u8> {
        self.values.write_value(v);
        self.values.top_index()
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
        if offset > 0 && self.lines_vec.get(offset).unwrap() == self.lines_vec.get(offset-1).unwrap() {
            print!("   |  ");
        } else {
            print!("{:04}  ", self.lines_vec.get(offset).unwrap());
        }
        match OpCode::try_from(*self.chunk_vec.get(offset).unwrap()) {
            Ok(OpCode::OP_RETURN) => {
                println!("{}", OpCode::OP_RETURN);
                offset + 1
            },
            Ok(OpCode::OP_CONSTANT) => {
                let c = *self.chunk_vec.get(offset+1).unwrap();
                print!("{}      {:04} -> ", OpCode::OP_CONSTANT, c);
                self.values.print_value_at(c.try_into().unwrap());
                println!();
                offset + 2
            },
            Ok(OpCode::OP_NEGATE) => {
                println!("{}", OpCode::OP_NEGATE);
                offset + 1
            },
            Ok(OpCode::OP_ADD) => {
                println!("{}", OpCode::OP_ADD);
                offset + 1
            },
            Ok(OpCode::OP_SUBTRACT) => {
                println!("{}", OpCode::OP_SUBTRACT);
                offset + 1
            },
            Ok(OpCode::OP_MULTIPLY) => {
                println!("{}", OpCode::OP_MULTIPLY);
                offset + 1
            },
            Ok(OpCode::OP_DIVIDE) => {
                println!("{}", OpCode::OP_DIVIDE);
                offset + 1
            },
            Err(_) => 1
        }
    }
}