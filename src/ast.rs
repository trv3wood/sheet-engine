use time::{OffsetDateTime, UtcDateTime};

pub use crate::{
    cell::{Cell, CellRange},
    operation::{BinaryOp, Op},
};
use crate::{evaluate::Eval, ffi::Sheet};
/// 表示公式的抽象语法树
#[derive(Debug, PartialEq)]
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
    Func(String, Vec<Formula>),
    /// 二元操作符
    BinOp(BinaryOp),
    /// 一元操作符
    UnaryOp(Op, Box<Formula>),
    /// 文本
    Text(String),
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
        Eval::Float(args.iter().map(|arg| arg.eval(sheet).to_f64()).sum())
    }

    fn max(args: &Vec<Formula>, sheet: &Sheet) -> Eval {
        Eval::Float(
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
        Eval::Float(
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

    fn compute_if_statement(sheet: &Sheet, args: &Vec<Formula>) -> Eval {
        if args.len() != 3 {
            return Eval::ErrMsg("IF function takes exactly 3 arguments".to_string());
        }
        let cond = match args[0].eval(sheet).try_into() {
            Ok(b) => b,
            Err(e) => return e,
        };
        if cond {
            args[1].eval(sheet)
        } else {
            args[2].eval(sheet)
        }
    }

    fn round(sheet: &Sheet, args: &Vec<Formula>) -> Eval {
        if args.len() != 2 {
            return Eval::ErrMsg("ROUND function takes exactly 2 arguments".to_string());
        }
        let val = args[0].eval(sheet).to_f64();
        let scale = 10.0_f64.powi(args[1].eval(sheet).to_integer());
        Eval::Float((val * scale).round() / scale)
    }

    fn vlookup(sheet: &Sheet, args: &Vec<Formula>) -> Eval {
        if args.len() != 3 && args.len() != 4 {
            return Eval::ErrMsg("VLOOKUP function takes exactly 3 arguments".to_string());
        }
        let key = args[0].eval(sheet).to_string();
        let range = if let Formula::RangeRef(range) = &args[1] {
            range
        } else {
            return Eval::ErrMsg("VLOOKUP second argument must be a range".to_string());
        };
        let index = args[2].eval(sheet).to_integer();
        let exact = if args.len() == 4 {
            match args[3].eval(sheet).try_into() {
                Ok(b) => b,
                Err(e) => return e,
            }
        } else {
            false
        };
        Eval::Text(sheet.vlookup(key, range.start(), range.end(sheet), index, exact))
    }
    fn textjoin(sheet: &Sheet, args: &Vec<Formula>) -> Eval {
        if args.len() < 3 {
            return Eval::ErrMsg("TEXTJOIN function takes at least 3 arguments".to_string());
        }
        let delimiter: String = match args[0].eval(sheet).try_into() {
            Ok(s) => s,
            Err(e) => return e,
        };
        let ignore_empty = match args[1].eval(sheet).try_into() {
            Ok(b) => b,
            Err(e) => return e,
        };
        let mut evaluated = String::new();
        for arg in args.iter().skip(2) {
            if let Formula::RangeRef(range) = arg {
                evaluated.push_str(&range.join(sheet, delimiter.as_str(), ignore_empty));
            } else {
                evaluated.push_str(&arg.eval(sheet).to_string());
                evaluated.push_str(delimiter.as_str());
            }
        }
        evaluated.pop();
        Eval::Text(evaluated)
    }

    ///  递归评估此公式并返回结果。
    ///  
    ///  evaluate this formula recursively and return the result.
    pub fn eval(&self, sheet: &Sheet) -> Eval {
        match self {
            Formula::Bool(b) => Eval::Boolean(*b),
            Formula::Float(n) => Eval::Float(*n),
            Formula::Integer(n) => Eval::Integer(*n),
            Formula::CellRef(cell) => Eval::Float(sheet.get_cell_data(cell)),
            Formula::RangeRef(range) => Eval::Float(range.sum(sheet)),
            Formula::Text(s) => Eval::Text(s.to_string()),
            Formula::Func(name, args) => match name.as_str() {
                "SUM" => Self::sum(args, sheet),
                "COUNT" => Self::count(args, sheet),
                "AVG" => Self::sum(args, sheet) / Self::count(args, sheet),
                "MAX" => Self::max(args, sheet),
                "MIN" => Self::min(args, sheet),
                "AND" => Self::all(args, sheet),
                "OR" => Self::any(args, sheet),
                "IF" => Self::compute_if_statement(sheet, args),
                "ROUND" => Self::round(sheet, args),
                "VLOOKUP" => Self::vlookup(sheet, args),
                "TEXTJOIN" => Self::textjoin(sheet, args),
                "TODAY" => Eval::Date(UtcDateTime::now().date()),
                "NOW" => {
                    Eval::Time(OffsetDateTime::now_local().unwrap_or(OffsetDateTime::now_utc()))
                }
                _ => Eval::ErrMsg(format!("Unknown function: {}", name)),
            },
            Formula::BinOp(op) => match op.op {
                Op::Add => op.lhs.eval(sheet) + op.rhs.eval(sheet),
                Op::Sub => op.lhs.eval(sheet) - op.rhs.eval(sheet),
                Op::Mul => op.lhs.eval(sheet) * op.rhs.eval(sheet),
                Op::Div => op.lhs.eval(sheet) / op.rhs.eval(sheet),
                Op::Pow => Eval::Float(
                    op.lhs
                        .eval(sheet)
                        .to_f64()
                        .powf(op.rhs.eval(sheet).to_f64()),
                ),
                Op::Eq => Eval::Boolean(op.lhs.eval(sheet).to_f64() == op.rhs.eval(sheet).to_f64()),
                Op::Ne => Eval::Boolean(op.lhs.eval(sheet).to_f64() != op.rhs.eval(sheet).to_f64()),
                Op::Gt => Eval::Boolean(op.lhs.eval(sheet).to_f64() > op.rhs.eval(sheet).to_f64()),
                Op::Ge => Eval::Boolean(op.lhs.eval(sheet).to_f64() >= op.rhs.eval(sheet).to_f64()),
                Op::Lt => Eval::Boolean(op.lhs.eval(sheet).to_f64() < op.rhs.eval(sheet).to_f64()),
                Op::Le => Eval::Boolean(op.lhs.eval(sheet).to_f64() <= op.rhs.eval(sheet).to_f64()),
                Op::And => {
                    Eval::Boolean(op.lhs.eval(sheet).to_bool() && op.rhs.eval(sheet).to_bool())
                }
                Op::Or => {
                    Eval::Boolean(op.lhs.eval(sheet).to_bool() || op.rhs.eval(sheet).to_bool())
                }
                Op::Neg => -op.lhs.eval(sheet),
                _ => unreachable!(),
            },
            Formula::UnaryOp(op, expr) => match op {
                Op::Neg => -expr.eval(sheet),
                Op::Perc => Eval::Float(expr.eval(sheet).to_f64() / 100.0),
                _ => unreachable!(),
            },
        }
    }
}
