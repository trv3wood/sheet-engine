pub use crate::{
    cell::{Cell, CellRange},
    operation::{BinaryOp, Op},
};
use crate::{evaluate::Eval, ffi::Sheet};
// 表示公式的抽象语法树
#[derive(Debug, PartialEq)]
pub enum Formula {
    /// 数字
    Number(f64),
    /// 单元格引用
    CellRef(Cell),
    /// 单元格范围
    RangeRef(CellRange),
    /// 函数调用
    Func(String, Vec<Formula>),
    /// 二元操作符
    BinOp(BinaryOp),
    /// 一元操作符
    UnaryOp(Op, Box<Formula>),
}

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
        Formula::BinOp(BinaryOp::new(op, lhs, rhs))
    }

    fn count(args: &Vec<Formula>, sheet: &Sheet) -> Eval {
        let v = args.iter().fold(0, |acc, x| {
            if let Formula::RangeRef(range) = x {
                acc + range.count(sheet)
            } else {
                acc + 1
            }
        });
        Eval::Integer(v as i32)
    }

    fn sum(args: &Vec<Formula>, sheet: &Sheet) -> Eval {
        Eval::Number(args.iter().map(|arg| arg.eval(sheet).to_f64()).sum())
    }

    fn max(args: &Vec<Formula>, sheet: &Sheet) -> Eval {
        Eval::Number(
            args.iter()
                .map(|arg| {
                    if let Formula::RangeRef(range) = arg {
                        range.max(sheet)
                    } else {
                        arg.eval(sheet).to_f64()
                    }
                })
                .fold(
                    std::f64::NEG_INFINITY,
                    |acc, x| if x > acc { x } else { acc },
                ),
        )
    }

    fn min(args: &Vec<Formula>, sheet: &Sheet) -> Eval {
        Eval::Number(
            args.iter()
                .map(|arg| {
                    if let Formula::RangeRef(range) = arg {
                        range.min(sheet)
                    } else {
                        arg.eval(sheet).to_f64()
                    }
                })
                .fold(std::f64::INFINITY, |acc, x| if x < acc { x } else { acc }),
        )
    }

    fn any(args: &Vec<Formula>, sheet: &Sheet) -> Eval {
        Eval::Boolean(args.iter().any(|arg| {
            if let Formula::RangeRef(range) = arg {
                range.any(sheet)
            } else {
                arg.eval(sheet).to_bool()
            }
        }))
    }

    fn all(args: &Vec<Formula>, sheet: &Sheet) -> Eval {
        Eval::Boolean(args.iter().all(|arg| {
            if let Formula::RangeRef(range) = arg {
                range.all(sheet)
            } else {
                arg.eval(sheet).to_bool()
            }
        }))
    }

    ///  递归评估此公式并返回结果。
    ///  
    ///  evaluate this formula recursively and return the result.
    pub fn eval(&self, sheet: &Sheet) -> Eval {
        match self {
            Formula::Number(n) => Eval::Number(*n),
            Formula::CellRef(cell) => Eval::Number(sheet.get_cell_data(cell)),
            Formula::RangeRef(range) => Eval::Number(range.sum(sheet)),
            Formula::Func(name, args) => {
                dbg!(name, args);

                match name.as_str() {
                    "SUM" => Self::sum(args, sheet),
                    "COUNT" => Self::count(args, sheet),
                    "AVG" => Self::sum(args, sheet) / Self::count(args, sheet),
                    "MAX" => Self::max(args, sheet),
                    "MIN" => Self::min(args, sheet),
                    "AND" => Self::all(args, sheet),
                    "OR" => Self::any(args, sheet),
                    _ => Eval::ErrMsg(format!("Unknown function: {}", name)),
                }
            }
            Formula::BinOp(op) => {
                // dbg!(op);
                match op.op {
                    Op::Add => op.lhs.eval(sheet) + op.rhs.eval(sheet),
                    Op::Sub => op.lhs.eval(sheet) - op.rhs.eval(sheet),
                    Op::Mul => op.lhs.eval(sheet) * op.rhs.eval(sheet),
                    Op::Div => op.lhs.eval(sheet) / op.rhs.eval(sheet),
                    Op::Pow => Eval::Number(
                        op.lhs
                            .eval(sheet)
                            .to_f64()
                            .powf(op.rhs.eval(sheet).to_f64()),
                    ),
                    Op::Eq => {
                        Eval::Boolean(op.lhs.eval(sheet).to_f64() == op.rhs.eval(sheet).to_f64())
                    }
                    Op::Ne => {
                        Eval::Boolean(op.lhs.eval(sheet).to_f64() != op.rhs.eval(sheet).to_f64())
                    }
                    Op::Gt => {
                        Eval::Boolean(op.lhs.eval(sheet).to_f64() > op.rhs.eval(sheet).to_f64())
                    }
                    Op::Ge => {
                        Eval::Boolean(op.lhs.eval(sheet).to_f64() >= op.rhs.eval(sheet).to_f64())
                    }
                    Op::Lt => {
                        Eval::Boolean(op.lhs.eval(sheet).to_f64() < op.rhs.eval(sheet).to_f64())
                    }
                    Op::Le => {
                        Eval::Boolean(op.lhs.eval(sheet).to_f64() <= op.rhs.eval(sheet).to_f64())
                    }
                    Op::And => {
                        Eval::Boolean(op.lhs.eval(sheet).to_bool() && op.rhs.eval(sheet).to_bool())
                    }
                    Op::Or => {
                        Eval::Boolean(op.lhs.eval(sheet).to_bool() || op.rhs.eval(sheet).to_bool())
                    }
                    Op::Neg => -op.lhs.eval(sheet),
                    _ => unreachable!(),
                }
            }
            Formula::UnaryOp(op, expr) => match op {
                Op::Neg => -expr.eval(sheet),
                Op::Perc => Eval::Number(expr.eval(sheet).to_f64() / 100.0),
                _ => unreachable!(),
            },
        }
    }
}
