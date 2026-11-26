use super::Chunk;
use super::OpCode;
use std::ops::{Add, Sub, Mul, Div};

pub struct VM {
    pc: u8,
    pub debug: bool,
    value_stack: Vec<f32>
}

pub enum InterpretResult {
    OK, 
    //COMPILE_ERROR,
    //RUNTIME_ERROR
}

impl VM {
    pub fn new() -> Self {
        Self {
            pc: 0,
            debug: false,
            value_stack: Vec::new()
        }
    }
    fn bin_op(&mut self, f: fn(f32, f32) -> f32) {
        let b = self.value_stack.pop().unwrap();
        let a = self.value_stack.pop().unwrap();
        self.value_stack.push(f(a,b));
    }
    pub fn interpret_result<'a>(&mut self, chunk: &'a Chunk) -> InterpretResult {
        self.pc = 0;
        self.run(chunk)
    }
    pub fn run<'a>(&mut self, chunk: &'a Chunk) -> InterpretResult {
        if self.debug {
                chunk.print_disassembled("debug");
        }
        loop {
            let curr_byte = chunk.byte_at(self.pc);
            self.pc = self.pc + 1;
                match OpCode::try_from(curr_byte).unwrap() {
                OpCode::OP_RETURN => {
                    let res = self.value_stack.pop().unwrap();
                    println!("{res}");
                    return InterpretResult::OK;
                },
                OpCode::OP_CONSTANT => {
                    let value = chunk.val_at(chunk.byte_at(self.pc));
                    self.pc = self.pc + 1;
                    self.value_stack.push(value);
                },
                OpCode::OP_NEGATE => {
                    let v = -self.value_stack.pop().unwrap();
                    self.value_stack.push(v);
                },
                OpCode::OP_NEGATE => {
                    let v = -self.value_stack.pop().unwrap();
                    self.value_stack.push(v);
                },
                OpCode::OP_ADD => self.bin_op(f32::add),
                OpCode::OP_SUBTRACT => self.bin_op(f32::sub),
                OpCode::OP_MULTIPLY => self.bin_op(f32::mul),
                OpCode::OP_DIVIDE => self.bin_op(f32::div),
            }
        }
    }
}