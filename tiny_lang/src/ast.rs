#[derive(Debug)]
pub enum Expr {
    Number(u32),
    Variable(String),

    Binary {
        left: Box<Expr>,
        op: BinaryOp,
        right: Box<Expr>,
    },
}
#[derive(Debug)]
pub enum BinaryOp {
    ADD,
    SUB,
    MUL,
    DIV,
}

#[derive(Debug)]
pub enum Stmt {
    Assign { name: String, value: Expr },
    Print { expr: Expr },
}
