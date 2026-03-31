use crate::tokens::Token;

pub struct Lexer {
    input: Vec<char>,
    position: usize,
}

impl Lexer {
    pub fn new(input: &str) -> Self {
        Self {
            input: input.chars().collect(),
            position: 0,
        }
    }

    // peek fn allows to take a look at the charater without owning it.
    fn peek(&self) -> Option<char> {
        self.input.get(self.position).copied()
    }

    // here we are mutaiting the position value of Lexer; Moving one step ahead.
    fn advance(&mut self) {
        self.position += 1
    }

    pub fn next_token(&mut self) -> Token {
        while let Some(c) = self.peek() {
            if c.is_whitespace() {
                self.advance();
            } else {
                break;
            }
        }
        match self.peek() {
            Some('+') => {
                self.advance();
                Token::Plus
            }
            Some('-') => {
                self.advance();
                Token::Minus
            }
            Some('*') => {
                self.advance();
                Token::Star
            }
            Some('/') => {
                self.advance();
                Token::Slash
            }
            Some('=') => {
                self.advance();
                Token::Equal
            }

            Some('(') => {
                self.advance();
                Token::LeftParam
            }

            Some(')') => {
                self.advance();
                Token::RightParam
            }

            Some(c) if c.is_ascii_digit() => self.read_number(),
            Some(c) if c.is_alphabetic() => self.read_chars(),

            Some(_) => {
                panic!("unknown character!!") // Added ! here
            }
            None => Token::Eof,
        }
    }

    fn read_number(&mut self) -> Token {
        let mut num: String = String::new();
        while let Some(c) = self.peek() {
            if c.is_ascii_digit() {
                num.push(c);
                self.advance();
            } else {
                break;
            }
        }
        Token::Number(num.parse().unwrap())
    }

    fn read_chars(&mut self) -> Token {
        let mut str = String::new();
        while let Some(c) = self.peek() {
            if c.is_alphabetic() {
                str.push(c);
                self.advance();
            } else {
                break;
            }
        }
        if str == "print" {
            Token::Print
        } else {
            Token::Identifier(str)
        }
    }
}
