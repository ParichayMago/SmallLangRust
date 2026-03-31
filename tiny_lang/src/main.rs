mod ast;
mod lexer;
mod parser;
mod tokens;

use lexer::Lexer;
use tokens::Token;

use parser::Parser;

fn main() {
    let source = "x=10+5*2
y=(10+5)*2  
print(x)";

    let mut lexer = Lexer::new(&source);
    let mut tokens= Vec::new();

    loop {
        let tok = lexer.next_token();
        tokens.push(tok.clone());

        if matches!(tok, crate::Token::Eof) {
            break;
        }
    }

    let mut parser = Parser::new(tokens);
    let program = parser.parse_program();

    println!("Source: {}", source);
    println!("AST: {:#?}", program)
}
