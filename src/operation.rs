use crate::ast::Formula;

/// 二元操作符
///
/// Binary operator
#[derive(Debug, PartialEq)]
pub struct BinaryOp {
    /// 操作符
    pub op: Op,
    /// 左操作数
    pub lhs: Box<Formula>,
    /// 右操作数
    pub rhs: Box<Formula>,
}
impl BinaryOp {
    pub fn new(op: Op, lhs: Box<Formula>, rhs: Box<Formula>) -> Self {
        Self { op, lhs, rhs }
    }
}

/// 运算符
///
/// Operator
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
    Eq,
    Ne,
    Gt,
    Ge,
    Lt,
    Le,
    And,
    Or,
    Neg,
    Perc,
}
