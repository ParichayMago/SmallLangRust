#[derive(Debug, PartialEq, Clone)]
pub enum Token {
    // single charater tokens
    Plus,
    Minus,
    Star,
    Slash,
    Equal,

    // params
    LeftParam,
    RightParam,

    Number(u32),
    Identifier(String),

    // keyword
    Print,

    // Special
    Eof,
}
