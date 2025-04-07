use time::{OffsetDateTime, UtcDateTime};

pub use crate::{
    cell::{Cell, CellRange},
    operation::Op,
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
    BinOp(Op, Box<Formula>, Box<Formula>),
    /// 一元操作符
    UnaryOp(Op, Box<Formula>),
    /// 文本
    Text(String),
}
type EvalResult = std::result::Result<Eval, String>;
macro_rules! formula_method {
    ($method:ident -> $ret:ty, $convert:ident) => {
        fn $method(&self, sheet: &Sheet) -> Result<$ret, String> {
            match self {
                Formula::RangeRef(range) => Ok(range.$method(sheet)),
                _ => Ok(self.eval(sheet)?.$convert()),
            }
        }
    };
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
        Formula::BinOp(op, lhs, rhs)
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

    formula_method!(sum -> f64, to_f64);
    fn sum_handle(args: &Vec<Formula>, sheet: &Sheet) -> EvalResult {
        args.iter()
            .try_fold(0.0, |acc, arg| -> Result<f64, String> {
                Ok(acc + arg.sum(sheet)?)
            })
            .map(Eval::Float)
    }

    formula_method!(max -> f64, to_f64);
    fn max_handle(args: &Vec<Formula>, sheet: &Sheet) -> EvalResult {
        args.iter()
            .try_fold(std::f64::NEG_INFINITY, |acc, arg| -> Result<f64, String> {
                let item = arg.max(sheet)?;
                Ok(if acc < item { item } else { acc })
            })
            .map(Eval::Float)
    }

    formula_method!(min -> f64, to_f64);
    fn min_handle(args: &Vec<Formula>, sheet: &Sheet) -> EvalResult {
        args.iter()
            .try_fold(std::f64::INFINITY, |acc, arg| -> Result<f64, String> {
                let item = arg.min(sheet)?;
                Ok(if acc > item { item } else { acc })
            })
            .map(Eval::Float)
    }

    formula_method!(any -> bool, to_bool);
    fn any_hanlde(args: &Vec<Formula>, sheet: &Sheet) -> EvalResult {
        for arg in args.iter() {
            if arg.any(sheet)? {
                return Ok(Eval::Boolean(true));
            }
        }
        Ok(Eval::Boolean(false))
    }

    formula_method!(all -> bool, to_bool);
    fn all_handle(args: &Vec<Formula>, sheet: &Sheet) -> EvalResult {
        for arg in args.iter() {
            if !arg.all(sheet)? {
                return Ok(Eval::Boolean(false));
            }
        }
        Ok(Eval::Boolean(true))
    }

    fn if_handle(sheet: &Sheet, args: &Vec<Formula>) -> EvalResult {
        if args.len() != 3 {
            return Err("IF function takes exactly 3 arguments".to_string());
        }
        let cond: bool = args[0].eval(sheet)?.try_into()?;
        if cond {
            args[1].eval(sheet)
        } else {
            args[2].eval(sheet)
        }
    }

    fn round(sheet: &Sheet, args: &Vec<Formula>) -> EvalResult {
        if args.len() != 2 {
            return Err("ROUND function takes exactly 2 arguments".to_string());
        }
        let val = args[0].eval(sheet)?.to_f64();
        let scale = 10.0_f64.powi(args[1].eval(sheet)?.to_integer());
        Ok(Eval::Float((val * scale).round() / scale))
    }

    fn vlookup(sheet: &Sheet, args: &Vec<Formula>) -> EvalResult {
        if args.len() != 3 && args.len() != 4 {
            return Err("VLOOKUP function takes exactly 3 arguments".to_string());
        }
        let key = args[0].eval(sheet)?.to_string();
        let range = if let Formula::RangeRef(range) = &args[1] {
            range
        } else {
            return Err("VLOOKUP second argument must be a range".to_string());
        };
        let index = args[2].eval(sheet)?.to_integer();
        let exact = if args.len() == 4 {
            args[3].eval(sheet)?.try_into()?
        } else {
            false
        };
        Ok(Eval::Text(sheet.vlookup(
            key,
            range.start(),
            range.end(sheet),
            index,
            exact,
        )))
    }
    fn textjoin(sheet: &Sheet, args: &Vec<Formula>) -> EvalResult {
        if args.len() < 3 {
            return Err("TEXTJOIN function takes at least 3 arguments".to_string());
        }
        let delimiter: String = args[0].eval(sheet)?.try_into()?;
        let ignore_empty = args[1].eval(sheet)?.try_into()?;
        let mut evaluated = String::new();
        for arg in args.iter().skip(2) {
            if let Formula::RangeRef(range) = arg {
                evaluated.push_str(&range.join(sheet, delimiter.as_str(), ignore_empty));
            } else {
                evaluated.push_str(&arg.eval(sheet)?.to_string());
                evaluated.push_str(delimiter.as_str());
            }
        }
        evaluated.pop();
        Ok(Eval::Text(evaluated))
    }

    ///  递归评估此公式并返回结果。
    ///  
    ///  evaluate this formula recursively and return the result.
    pub fn eval(&self, sheet: &Sheet) -> EvalResult {
        match self {
            Formula::Bool(b) => Ok(Eval::Boolean(*b)),
            Formula::Float(n) => Ok(Eval::Float(*n)),
            Formula::Integer(n) => Ok(Eval::Integer(*n)),
            Formula::CellRef(cell) => Ok(Eval::Float(sheet.get_cell_data(cell))),
            Formula::RangeRef(range) => Ok(Eval::Float(range.sum(sheet))),
            Formula::Text(s) => Ok(Eval::Text(s.to_string())),
            Formula::Func(name, args) => match name.as_str() {
                "SUM" => Self::sum_handle(args, sheet),
                "COUNT" => Ok(Self::count(args, sheet)),
                "AVG" => Ok(Self::sum_handle(args, sheet)? / Self::count(args, sheet)),
                "MAX" => Self::max_handle(args, sheet),
                "MIN" => Self::min_handle(args, sheet),
                "AND" => Self::all_handle(args, sheet),
                "OR" => Self::any_hanlde(args, sheet),
                "IF" => Self::if_handle(sheet, args),
                "ROUND" => Self::round(sheet, args),
                "VLOOKUP" => Self::vlookup(sheet, args),
                "TEXTJOIN" => Self::textjoin(sheet, args),
                "TODAY" => Ok(Eval::Date(UtcDateTime::now().date())),
                "NOW" => Ok(Eval::Time(
                    OffsetDateTime::now_local().unwrap_or(OffsetDateTime::now_utc()),
                )),
                _ => Err(format!("Unknown function: {}", name)),
            },
            Formula::BinOp(op, lhs, rhs) => match op {
                Op::Add => Ok(lhs.eval(sheet)? + rhs.eval(sheet)?),
                Op::Sub => Ok(lhs.eval(sheet)? - rhs.eval(sheet)?),
                Op::Mul => Ok(lhs.eval(sheet)? * rhs.eval(sheet)?),
                Op::Div => Ok(lhs.eval(sheet)? / rhs.eval(sheet)?),
                Op::Pow => Ok(Eval::Float(
                    lhs.eval(sheet)?.to_f64().powf(rhs.eval(sheet)?.to_f64()),
                )),
                Op::Eq => Ok(Eval::Boolean(lhs.eval(sheet)? == rhs.eval(sheet)?)),
                Op::Ne => Ok(Eval::Boolean(lhs.eval(sheet)? != rhs.eval(sheet)?)),
                Op::Gt => Ok(Eval::Boolean(lhs.eval(sheet)? > rhs.eval(sheet)?)),
                Op::Ge => Ok(Eval::Boolean(lhs.eval(sheet)? >= rhs.eval(sheet)?)),
                Op::Lt => Ok(Eval::Boolean(lhs.eval(sheet)? < rhs.eval(sheet)?)),
                Op::Le => Ok(Eval::Boolean(lhs.eval(sheet)? <= rhs.eval(sheet)?)),
                Op::And => Ok(Eval::Boolean(
                    lhs.eval(sheet)?.to_bool() && rhs.eval(sheet)?.to_bool(),
                )),
                Op::Or => Ok(Eval::Boolean(
                    lhs.eval(sheet)?.to_bool() || rhs.eval(sheet)?.to_bool(),
                )),
                Op::Join => {
                    let lhs = lhs.eval(sheet)?.to_string();
                    let rhs = rhs.eval(sheet)?.to_string();
                    Ok(Eval::Text(format!("{}{}", lhs, rhs)))
                }
                _ => unreachable!(),
            },
            Formula::UnaryOp(op, expr) => match op {
                Op::Neg => Ok(-expr.eval(sheet)?),
                Op::Perc => Ok(Eval::Float(expr.eval(sheet)?.to_f64() / 100.0)),
                _ => unreachable!(),
            },
        }
    }
}

mod tests {
    #[allow(unused)]
    macro_rules! test_join {
        ($lhs:literal, $rhs:literal) => {
            let formula = crate::PARSER
                .parse(&format!("{} & {}", $lhs, $rhs))
                .unwrap();
            let result = formula
                .eval(unsafe { &crate::Sheet::test_instance() })
                .unwrap();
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
            let result = formula
                .eval(unsafe { &crate::Sheet::test_instance() })
                .unwrap();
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
