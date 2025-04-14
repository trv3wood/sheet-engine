use crate::evaluate::Eval;
use crate::visitor::EvalVisitor;
use crate::{
    cell::{Cell, CellRange},
    operation::{FormulaErr, Names, Op},
    visitor::FormulaVisitor,
};
/// 表示公式的抽象法树
#[derive(Debug, PartialEq, Clone)]
pub enum Formula {
    Bool(bool),
    /// 浮点数
    Float(f64),
    /// 整数
    Integer(i32),
    /// 单元格引用
    CellRef(Cell),
    /// 单元格范围
    RangeRef(CellRange),
    /// 函数调用
    Func(Names, Vec<Formula>),
    /// 二元操作符
    BinOp(Op, Box<Formula>, Box<Formula>),
    /// 一元操作符
    UnaryOp(Op, Box<Formula>),
    /// 文本
    Text(String),
    /// 正则表达式
    Regex(String),
}
pub type EvalResult = std::result::Result<Eval, FormulaErr>;
impl Formula {
    ///   创建一个新的 `Formula`，表示对指定列和行的单个单元格的引用。
    ///
    /// Creates a new `Formula` representing a reference to a single cell at the specified column and row.
    pub fn cell(col: usize, row: usize) -> Self {
        Formula::CellRef(Cell { col, row })
    }

    ///   创建一个新的 `Formula`，表示两个公式之间的二元操作。
    ///
    /// Creates a new `Formula` representing a binary operation between two formulas.
    pub fn binary_op(op: Op, lhs: Box<Formula>, rhs: Box<Formula>) -> Self {
        Formula::BinOp(op, lhs, rhs)
    }

    pub fn accept(&self, visitor: &mut EvalVisitor) -> EvalResult {
        match self {
            Formula::Bool(b) => visitor.visit_bool(*b),
            Formula::Float(f) => visitor.visit_float(*f),
            Formula::Integer(i) => visitor.visit_integer(*i),
            Formula::BinOp(op, left, right) => {
                visitor.visit_bin_op(op, left.as_ref(), right.as_ref())
            }
            Formula::UnaryOp(op, expr) => visitor.visit_unary_op(op, expr.as_ref()),
            Formula::CellRef(cell) => visitor.visit_cellref(cell),
            Formula::RangeRef(range) => visitor.visit_rangeref(range),
            Formula::Func(ident, args) => visitor.visit_func(ident, args),
            Formula::Text(s) => visitor.visit_str(s),
            Formula::Regex(s) => visitor.visit_regex(s)
        }
    }
}

impl<'a> TryFrom<&'a Formula> for &'a CellRange {
    type Error = FormulaErr;
    fn try_from(value: &'a Formula) -> Result<Self, Self::Error> {
        if let Formula::RangeRef(range) = value {
            Ok(range)
        } else {
            return Err(FormulaErr::TypeError(format!("{:?} is not a range", value)));
        }
    }
}

mod tests {
    #[allow(unused)]
    use super::*;
    #[allow(unused)]
    macro_rules! test_join {
        ($lhs:literal, $rhs:literal) => {
            let formula = crate::PARSER
                .parse(&format!("{} & {}", $lhs, $rhs))
                .unwrap();
            let mut visitor =
                crate::visitor::EvalVisitor::new(unsafe { crate::Sheet::test_instance() });
            let result = formula.accept(&mut visitor).unwrap();
            assert_eq!(
                result.to_string(),
                format!("{}{}", $lhs.trim_matches('\"'), $rhs.trim_matches('\"'))
            );
        };
    }
    #[test]
    fn test_join() {
        test_join!("\"aaa\"", "\"bbb\"");
        test_join!(r#""你""#, "\"好\"");
        test_join!("\"一\"", "34");
        test_join!("34", "34");
        test_join!("34", "\"aaa\"");
    }

    #[allow(unused)]
    macro_rules! test_or {
        ($lhs:expr, $rhs:expr, $expected: expr) => {
            let formula = crate::PARSER
                .parse(&format!("{} || {}", $lhs, $rhs))
                .unwrap();
            let mut visitor =
                crate::visitor::EvalVisitor::new(unsafe { crate::Sheet::test_instance() });
            let result = formula.accept(&mut visitor).unwrap();
            assert_eq!(result.to_bool(), $expected);
        };
    }
    #[test]
    fn test_or() {
        test_or!(true, true, true);
        test_or!(true, false, true);
        test_or!(false, true, true);
        test_or!(false, false, false);
        test_or!(true, 1, true);
        test_or!(1 > 2, 324.2 > 32523.2, false);
    }
}
