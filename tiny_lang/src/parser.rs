use crate::ast::{BinaryOp, Expr, Stmt};
use crate::Token;

pub struct Parser {
    tokens: Vec<Token>,
    position: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            position: 0,
        }
    }

    pub fn peek(&self) -> &Token {
        self.tokens.get(self.position).unwrap()
    }

    pub fn advance(&mut self) -> &Token {
        let current_pos = self.position;
        self.position += 1;
        &self.tokens[current_pos]
    }

    fn parse_factor(&mut self) -> Expr {
        match self.advance() {
            Token::Number(n) => Expr::Number(*n),
            Token::Identifier(name) => Expr::Variable(name.clone()),
            Token::LeftParam => {
                let expr = self.parse_expression();
                self.advance();
                expr
            }
            _ => panic!(
                "unexpected token in factor: {:?}",
                self.tokens.get(self.position - 1)
            ),
        }
    }

    fn parse_terms(&mut self) -> Expr {
        let mut expr = self.parse_factor();

        loop {
            let op = match self.peek() {
                Token::Star => BinaryOp::MUL,
                Token::Slash => BinaryOp::DIV,
                _ => break,
            };

            self.advance();
            let right = self.parse_factor();

            expr = Expr::Binary {
                left: Box::new(expr),
                op,
                right: Box::new(right),
            }
        }
        expr
    }

    fn parse_expression(&mut self) -> Expr {
        let mut expr = self.parse_terms();

        loop {
            let op = match self.peek() {
                Token::Plus => BinaryOp::ADD,
                Token::Minus => BinaryOp::SUB,
                _ => break,
            };

            self.advance();

            let right = self.parse_terms();

            expr = Expr::Binary {
                left: Box::new(expr),
                op,
                right: Box::new(right),
            };
        }
        expr
    }

    fn parse_statment(&mut self) -> Stmt {
        match self.peek() {
            Token::Print => {
                self.advance(); // consume 'print'

                // Expect '('
                if !matches!(self.peek(), Token::LeftParam) {
                    panic!("Expected '(' after print");
                }
                self.advance(); // consume '('

                let expr = self.parse_expression();

                // Expect ')'
                if !matches!(self.peek(), Token::RightParam) {
                    panic!("Expected ')' after print expression");
                }
                self.advance(); // consume ')'

                Stmt::Print { expr }
            }

            Token::Identifier(str) => {
                let name = str.clone();
                self.advance(); // consume identifier

                // Expect '='
                if !matches!(self.peek(), Token::Equal) {
                    panic!("Expected '=' after identifier");
                }
                self.advance(); // consume '='

                let value = self.parse_expression();

                Stmt::Assign { name, value }
            }

            _ => panic!("Syntax Error: unexpected token {:?}", self.peek()),
        }
    }

    pub fn parse_program(&mut self) -> Vec<Stmt> {
        let mut statments = Vec::new();

        while !matches!(self.peek(), Token::Eof) {
            statments.push(self.parse_statment());
        }

        statments
    }
}
