use gscript_vm::chunk::*;
use gscript_vm::vm::*;

fn main() {

    let mut virtual_machine = VM::new();

    //DEBUG FLAG
    virtual_machine.debug = true;

    let mut chunk = Chunk::new();

    chunk.write_c(OpCode::OP_CONSTANT as u8, 1);
    let const_i = chunk.write_vp(1.2);
    chunk.write_c(const_i, 1);

    chunk.write_c(OpCode::OP_NEGATE as u8, 1);

    chunk.write_c(OpCode::OP_CONSTANT as u8, 1);
    let const_i = chunk.write_vp(3.0);
    chunk.write_c(const_i, 1);

    chunk.write_c(OpCode::OP_ADD as u8, 1);

    chunk.write_c(OpCode::OP_RETURN as u8, 1);

    //chunk.print_disassembled("test chunk");

    virtual_machine.interpret_result(&chunk);

}
