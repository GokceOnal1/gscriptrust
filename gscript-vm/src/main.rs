use gscript_vm::chunk::*;

fn main() {
    let mut chunk = Chunk::new();
    chunk.write(OpCode::OP_RETURN as u8);
    chunk.print_disassembled("test chunk");
}
