use crate::Chunk;
use crate::OpCode;
use std::rc::Rc;
use std::cell::RefCell;
use gscript_syntax::error::ErrorStack;
use gscript_syntax::ast::ASTNode;
use gscript_syntax::ast::AST;
use gscript_syntax::error::GError;
use gscript_syntax::error::ETypes;
use gscript_syntax::parsing::token::TokenType;

pub struct Compiler {
    chunk: Chunk,
    errorstack: Rc<RefCell<ErrorStack>>
}


impl Compiler {
    //temporarily not linking the errorstack
    pub fn new_empty() -> Self {
        Self { chunk: Chunk::new(), errorstack: Rc::new(RefCell::new(ErrorStack::new()))}
    }
    pub fn new(e: Rc<RefCell<ErrorStack>>) -> Self {
        Self { chunk: Chunk::new(), errorstack: e}
    }
    pub fn compile(mut self, root: &ASTNode) -> Option<Chunk> {
        let err_len_before = self.errorstack.borrow().errors.len();
        self.compile_node(root);
        self.emit_opcode(OpCode::OP_RETURN, root);
        if self.errorstack.borrow().errors.len() > err_len_before {
            None
        } else {
            Some(self.chunk)
        }
    }
    fn compile_node(&mut self, node: &ASTNode) {
        match &node.kind {
            AST::COMPOUND {compound_value} => {
                for s in compound_value {
                    if let AST::NOOP | AST::EOF = s.kind { continue; }
                    self.compile_node(s);
                }
            },
            AST::INT {int_value} => {
                self.emit_constant(*int_value as f32, node);
            },
            AST::FLOAT { float_value } => {
                self.emit_constant(*float_value, node);
            },
            AST::UNOP{ op, body} => {
                self.compile_node(body);
                match op {
                    TokenType::MIN => {
                        self.emit_opcode(OpCode::OP_NEGATE, node);
                    },
                    _ => {
                        self.err(node,"'!' not yet implemented");
                    }
                }
            },
            AST::BINOP{left, op, right} => {
                self.compile_node(left);
                self.compile_node(right);
                let o_code = match op {
                    TokenType::PLS => OpCode::OP_ADD,
                    TokenType::MIN => OpCode::OP_SUBTRACT,
                    TokenType::MUL => OpCode::OP_MULTIPLY,
                    TokenType::DIV => OpCode::OP_DIVIDE,
                    _ => {
                        self.err(node, "Binary operand not yet supported by compiler.");
                        OpCode::OP_RETURN
                    }
                };
                self.emit_opcode(o_code, node);
            }
            AST::NOOP => {
                self.err(node, "Expected an expression but recieved 'no operation'");
            },
            _ => { 
                self.err(node, "Unsupported node type");
            }
        }
    }
    fn emit_byte(&mut self, b: u8, node: &ASTNode) {
        self.chunk.write_c(b, node.einfo.line)
    }
    fn emit_opcode(&mut self, op: OpCode, node: &ASTNode) {
        self.emit_byte(op as u8, node);
    }
    fn emit_constant(&mut self, value: f32, node: &ASTNode) {
        if let Some(vp_top_i) = self.make_constant(value) {
            //emits opcode for constant and index of that
            //constant within the value pool
            //the actual value placement happens with
            //self.make_constant(value) written above
            self.emit_opcode(OpCode::OP_CONSTANT, node);
            self.emit_byte(vp_top_i, node);
        } else {
            self.err(node, "Too many constants in one chunk.");
        }
    }
    fn make_constant(&mut self, value: f32) -> Option<u8> {
        self.chunk.write_vp(value)
    }
    fn err(&mut self, node: &ASTNode, msg: &str) {
        self.errorstack.borrow_mut().errors.push(
            GError::new_from_tok(ETypes::SyntaxError, msg, node.einfo.clone()));
    }
}