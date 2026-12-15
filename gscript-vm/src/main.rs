use gscript_vm::chunk::*;
use gscript_vm::vm::*;
use gscript_vm::compiler::*;
use gscript_syntax::lexer::*;
use gscript_syntax::error::*;
use gscript_syntax::parser::*;
use std::rc::Rc;
use std::cell::RefCell;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    
    if args.len() != 3 {
        GError::command_line(1, "Expected 2 command line arguments: \n'gscript [filename]'");
        std::process::exit(1);
    }
    if args[1] != "gscript" {
        GError::command_line(2, "No support for commands other than 'gscript' has been implemented");
        std::process::exit(1);
    }
    let filename = args[2].clone();
    let errorstack = Rc::new(RefCell::new(ErrorStack::new()));
    let mut lexer = Lexer::new(format!("entry/{}", filename).as_str(), Rc::clone(&errorstack));
    lexer.lex();

    let mut parser = Parser::new(&lexer.tokens, Rc::clone(&errorstack));
    let ast_compound = parser.parse_compound().unwrap();

    let compiler = Compiler::new(errorstack);

    let compiled_chunk = compiler.compile(&ast_compound);

    let mut virtual_machine = VM::new();

    //DEBUG FLAG
    virtual_machine.debug = true;

    match compiled_chunk {
        Some(compiled_chunk) => {
            virtual_machine.interpret_result(&compiled_chunk);
        },
        None => {
            println!("error while trying to compile chunk.");
        }
    }

    // let mut chunk = Chunk::new();

    // chunk.write_c(OpCode::OP_CONSTANT as u8, 1);
    // let const_i = chunk.write_vp(1.2).unwrap_or(0);
    // chunk.write_c(const_i, 1);

    // chunk.write_c(OpCode::OP_NEGATE as u8, 1);

    // chunk.write_c(OpCode::OP_CONSTANT as u8, 1);
    // let const_i = chunk.write_vp(3.0).unwrap_or(0);
    // chunk.write_c(const_i, 1);

    // chunk.write_c(OpCode::OP_ADD as u8, 1);

    // chunk.write_c(OpCode::OP_RETURN as u8, 1);

    //chunk.print_disassembled("test chunk");

    //virtual_machine.interpret_result(&chunk);

}
