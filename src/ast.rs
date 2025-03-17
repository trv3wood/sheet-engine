use std::os::raw::c_void;

use crate::model_get_data;

/// # An abstract syntax tree representing a formula
///
/// ## Methods
///
/// - `range(cell1: (usize, usize), cell2: (usize, usize)) -> Self`:
///
///   Creates a new `Formula` representing a range of cells from `cell1` to `cell2`.
///
/// - `cell(col: usize, row: usize) -> Self`:
///
///   Creates a new `Formula` representing a reference to a single cell at the specified column and row.
///
/// - `binary_op(op: Op, lhs: Box<Formula>, rhs: Box<Formula>) -> Self`:

///   Creates a new `Formula` representing a binary operation between two formulas.
///
/// - `count(args: &Vec<Formula>) -> f64`:

///   Counts the number of cells or ranges in the given arguments.
///
/// - `sum(args: &Vec<Formula>, sheet: *const c_void) -> f64`:

///   Sums the values of the given arguments, evaluating each formula in the context of the provided sheet.
///
/// - `eval(&self, sheet: *const c_void) -> f64`:

///   Evaluates the formula in the context recursively of the provided sheet and returns the result as a `f64`.
///
/// ## Variants
///
/// - `Formula::Number(n)`:

///   Represents a numeric constant.
///
/// - `Formula::CellRef(cell)`:

///   Represents a reference to a single cell.
///
/// - `Formula::Range(cell1, cell2)`:

///   Represents a range of cells from `cell1` to `cell2`.
///
/// - `Formula::Func(name, args)`:

///   Represents a function call with a name and arguments.
///
/// - `Formula::BinOp(op)`:

///   Represents a binary operation.
///
/// - `Formula::UnaryOp(op, expr)`:

///   Represents a unary operation.
#[derive(Debug, PartialEq)]
pub enum Formula {
    Number(f64),                 // 数字
    CellRef(Cell),               // 单元格引用
    Range(Cell, Cell),           // 单元格范围
    Func(String, Vec<Formula>),  // 函数调用
    BinOp(BinaryOp),             // 二元操作符
    UnaryOp(Op, Box<Formula>),   // 一元操作符
}
impl Formula {
    pub fn range(cell1: (usize, usize), cell2: (usize, usize)) -> Self {
        Formula::Range(
            Cell {
                col: cell1.0,
                row: cell1.1,
            },
            Cell {
                col: cell2.0,
                row: cell2.1,
            },
        )
    }
    pub fn cell(col: usize, row: usize) -> Self {
        Formula::CellRef(Cell { col, row })
    }

    pub fn binary_op(op: Op, lhs: Box<Formula>, rhs: Box<Formula>) -> Self {
        Formula::BinOp(BinaryOp::new(op, lhs, rhs))
    }

    fn count(args: &Vec<Formula>) -> f64 {
        args.iter().fold(0.0, |acc, x| {
            if let Formula::Range(beg, end) = x {
                acc + (beg.range_size(end) as f64)
            } else {
                acc + 1.0
            }
        })
    }

    fn sum(args: &Vec<Formula>, sheet: *const c_void) -> f64 {
        args.iter().map(|arg| arg.eval(sheet)).sum()
    }

    pub fn eval(&self, sheet: *const c_void) -> f64 {
        match self {
            Formula::Number(n) => *n,
            Formula::CellRef(cell) => {
                // dbg!(cell);
                unsafe { model_get_data(sheet, cell.row as i32, cell.col as i32) }
            }
            Formula::Range(cell1, cell2) => {
                // dbg!(cell1, cell2);
                let mut sum = 0.0;
                for row in cell1.row..=cell2.row {
                    for col in cell1.col..=cell2.col {
                        sum += unsafe { model_get_data(sheet, row as i32, col as i32) };
                    }
                }
                sum
            }
            Formula::Func(name, args) => {
                dbg!(name, args);

                match name.as_str() {
                    "SUM" => Self::sum(args, sheet),
                    "COUNT" => Self::count(args),
                    "AVG" => Self::sum(args, sheet) / Self::count(args),
                    _ => {
                        eprintln!("Unsupported function: {}", name);
                        0.0
                    }
                }
            }
            Formula::BinOp(op) => {
                // dbg!(op);
                match op.op {
                    Op::Add => op.lhs.eval(sheet) + op.rhs.eval(sheet),
                    Op::Sub => op.lhs.eval(sheet) - op.rhs.eval(sheet),
                    Op::Mul => op.lhs.eval(sheet) * op.rhs.eval(sheet),
                    Op::Div => op.lhs.eval(sheet) / op.rhs.eval(sheet),
                    Op::Pow => op.lhs.eval(sheet).powf(op.rhs.eval(sheet)),
                    Op::Eq => (op.lhs.eval(sheet) == op.rhs.eval(sheet)) as i32 as f64,
                    Op::Ne => (op.lhs.eval(sheet) != op.rhs.eval(sheet)) as i32 as f64,
                    Op::Gt => (op.lhs.eval(sheet) > op.rhs.eval(sheet)) as i32 as f64,
                    Op::Ge => (op.lhs.eval(sheet) >= op.rhs.eval(sheet)) as i32 as f64,
                    Op::Lt => (op.lhs.eval(sheet) < op.rhs.eval(sheet)) as i32 as f64,
                    Op::Le => (op.lhs.eval(sheet) <= op.rhs.eval(sheet)) as i32 as f64,
                    Op::And => {
                        (op.lhs.eval(sheet) != 0.0 && op.rhs.eval(sheet) != 0.0) as i32 as f64
                    }
                    Op::Or => {
                        (op.lhs.eval(sheet) != 0.0 || op.rhs.eval(sheet) != 0.0) as i32 as f64
                    }
                    Op::Neg => -op.lhs.eval(sheet),
                    _ => unreachable!(),
                }
            }
            Formula::UnaryOp(op, expr) => match op {
                Op::Neg => -expr.eval(sheet),
                Op::Perc => expr.eval(sheet) / 100.0,
                _ => unreachable!(),
            },
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct Cell {
    pub col: usize,
    pub row: usize,
}
impl Cell {
    pub fn from(cell: &str) -> Self {
        let first_digit = cell.find(|c: char| c.is_ascii_digit()).unwrap();
        let (excel_col, row) = cell.split_at(first_digit);
        // dbg!(row, excel_col);
        let col = Self::excel_column_to_index(excel_col);
        let row = row.parse::<usize>().unwrap() - 1;
        Self { col, row }
    }
    fn excel_column_to_index(column: &str) -> usize {
        column
            .chars()
            .fold(0, |acc, c| acc * 26 + c as usize - 'A' as usize + 1)
            - 1
    }
    pub fn range_size(&self, other: &Self) -> usize {
        (other.col - self.col + 1) * (other.row - self.row + 1)
    }
}

#[cfg(test)]
mod tests {
    use crate::formula;

    use super::*;
    #[test]
    fn test_cellref_construct() {
        assert_eq!(Cell::from("A1"), Cell { col: 0, row: 0 });
        assert_eq!(Cell::from("B2"), Cell { col: 1, row: 1 });
        assert_eq!(Cell::from("AA1"), Cell { col: 26, row: 0 });
        assert_eq!(Cell::from("AA100"), Cell { col: 26, row: 99 });
    }

    #[test]
    fn parse_cellref() {
        let parser = formula::ExprParser::new();
        _parse_cellref("A1", 0, 0, &parser);
        _parse_cellref("B2", 1, 1, &parser);
        _parse_cellref("AA1", 26, 0, &parser);
        _parse_cellref("AA100", 26, 99, &parser);
    }
    fn _parse_cellref(s: &str, col: usize, row: usize, parser: &formula::ExprParser) {
        assert_eq!(
            parser.parse(s).unwrap(),
            Formula::CellRef(Cell { col, row })
        );
    }

    #[test]
    fn parse_expr() {
        let parser = formula::ExprParser::new();
        _parse_expr("1", 1.0, &parser);
        _parse_expr("1.0", 1.0, &parser);
        _parse_expr("(11 + 22) * 3", 99.0, &parser);
        _parse_expr("114.514 + 1919", 114.514 + 1919.0, &parser);
        _parse_expr(
            "(114.514 + 1919^3) / (2e-3 * 3 + 114.514 + 1919 || 3)",
            (114.514 + 1919.0_f64.powi(3)) / (2e-3 * 3.0 + 114.514 + 1919.0 + 3.0),
            &parser,
        );
    }
    fn _parse_expr(s: &str, _expected: f64, parser: &formula::ExprParser) {
        let ast = parser.parse(s);
        if ast.is_err() {
            dbg!(&ast);
        }
        assert!(ast.is_ok());
    }

    #[test]
    fn parse_range() {
        let parser = formula::ExprParser::new();
        _parse_range("A1:B2", (0, 0), (1, 1), &parser);
        _parse_range("A1:AA100", (0, 0), (26, 99), &parser);
        _parse_range("AA100:AA100", (26, 99), (26, 99), &parser);
        _parse_range("B2:A4", (1, 1), (0, 3), &parser);
    }

    fn _parse_range(
        s: &str,
        cell1: (usize, usize),
        cell2: (usize, usize),
        parser: &formula::ExprParser,
    ) {
        assert_eq!(
            parser.parse(s).unwrap(),
            Formula::Range(
                Cell {
                    col: cell1.0,
                    row: cell1.1
                },
                Cell {
                    col: cell2.0,
                    row: cell2.1
                }
            )
        );
    }
    #[test]
    fn parse_function_call() {
        let parser = formula::ExprParser::new();
        _parse_function_call(
            "SUM(A1:B2)",
            "SUM",
            vec![Formula::range((0, 0), (1, 1))],
            &parser,
        );
        _parse_function_call(
            "SUM(A1:AA100)",
            "SUM",
            vec![Formula::range((0, 0), (26, 99))],
            &parser,
        );
        assert!(parser
            .parse("SUM(A1:AA100, (114.514+19.19810) * 212, 2 + 3)")
            .is_ok());
    }

    fn _parse_function_call(s: &str, name: &str, args: Vec<Formula>, parser: &formula::ExprParser) {
        assert_eq!(
            parser.parse(s).unwrap(),
            Formula::Func(name.to_string(), args)
        );
    }
}

#[derive(Debug, PartialEq)]
pub struct BinaryOp {
    pub op: Op,
    pub lhs: Box<Formula>,
    pub rhs: Box<Formula>,
}
impl BinaryOp {
    pub fn new(op: Op, lhs: Box<Formula>, rhs: Box<Formula>) -> Self {
        Self { op, lhs, rhs }
    }
}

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
