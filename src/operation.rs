/// 运算符
///
/// Operator
#[derive(Debug, PartialEq, Clone)]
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
    Join,
}

#[derive(Debug, PartialEq, FnCall, Clone)]
pub enum Names {
    SUM,
    COUNT,
    AVG,
    MAX,
    MIN,
    AND,
    OR,
    IF,
    ROUND,
    VLOOKUP,
    TEXTJOIN,
    TODAY,
    NOW,
    COUNTIF,
    SUMIF,
}

use std::fmt::Display;

use formula_macros::{FnCall, Short};
use lalrpop_util::ParseError;

use crate::cell::Cell;

#[derive(Debug, Short)]
pub enum FormulaErr {
    Utf8Error(String),
    ParseError(String),
    TypeError(String),
    ValueError(String),
    NameError(String),
    IndexError(Cell),
    ArgError(String),
    OverflowError,
    UnknownError(String),
}
impl<L, T> From<ParseError<L, T, FormulaErr>> for FormulaErr
where
    L: std::fmt::Debug + std::fmt::Display,
    T: std::fmt::Debug + std::fmt::Display,
{
    fn from(value: ParseError<L, T, FormulaErr>) -> Self {
        match value {
            ParseError::User { error } => error,
            _ => FormulaErr::ParseError(value.to_string()),
        }
    }
}
impl Display for FormulaErr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FormulaErr::Utf8Error(s) => write!(f, "UTF-8 Error: {}", s),
            FormulaErr::ParseError(s) => write!(f, "Parse Error: {}", s),
            FormulaErr::TypeError(s) => write!(f, "Type Error: {}", s),
            FormulaErr::ValueError(s) => write!(f, "Value Error: {}", s),
            FormulaErr::NameError(s) => write!(f, "Name Error: {}", s),
            FormulaErr::IndexError(s) => write!(f, "Index Error: {}", s),
            FormulaErr::ArgError(s) => write!(f, "Argument Error: {}", s),
            FormulaErr::OverflowError => write!(f, "Overflow Error"),
            FormulaErr::UnknownError(s) => write!(f, "Unknown Error: {}", s),
        }
    }
}
impl std::error::Error for FormulaErr {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        None
    }
    fn cause(&self) -> Option<&dyn std::error::Error> {
        None
    }
    fn description(&self) -> &str {
        match self {
            FormulaErr::Utf8Error(s) => s,
            FormulaErr::ParseError(s) => s,
            FormulaErr::TypeError(s) => s,
            FormulaErr::ValueError(s) => s,
            FormulaErr::NameError(s) => s,
            FormulaErr::IndexError(_) => "Index Error",
            FormulaErr::ArgError(s) => s,
            FormulaErr::OverflowError => "Overflow Error",
            FormulaErr::UnknownError(s) => s,
        }
    }
}
