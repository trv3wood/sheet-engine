use std::{
    ops::{Add, Div, Mul, Neg, Sub},
    os::raw::c_void,
};
fn get_cell_data(sheet: *const c_void, cell: &Cell) -> f64 {
    unsafe { crate::model_get_data(sheet, cell.row as i32, cell.col as i32) }
}
fn model_get_data(sheet: *const c_void, row: usize, col: usize) -> f64 {
    unsafe { crate::model_get_data(sheet, row as i32, col as i32) }
}
/// 表示公式的抽象语法树
#[derive(Debug, PartialEq)]
pub enum Formula {
    /// 数字
    Number(f64),
    /// 单元格引用
    CellRef(Cell),
    /// 单元格范围
    Range(Cell, Cell),
    /// 函数调用
    Func(String, Vec<Formula>),
    /// 二元操作符
    BinOp(BinaryOp),
    /// 一元操作符
    UnaryOp(Op, Box<Formula>),
}

impl Add for Eval {
    type Output = Eval;

    fn add(self, rhs: Eval) -> Eval {
        match (&self, &rhs) {
            (Eval::ErrMsg(s1), Eval::ErrMsg(s2)) => Eval::ErrMsg(format!("{}{}", s1, s2)),
            (Eval::ErrMsg(s), _) => Eval::ErrMsg(s.to_string()),
            (_, Eval::ErrMsg(s)) => Eval::ErrMsg(s.to_string()),
            _ => Eval::Number(&self.to_f64() + rhs.to_f64()),
        }
    }
}

impl Sub for Eval {
    type Output = Eval;

    fn sub(self, rhs: Eval) -> Eval {
        match (&self, &rhs) {
            (Eval::ErrMsg(s1), Eval::ErrMsg(s2)) => Eval::ErrMsg(format!("{}{}", s1, s2)),
            (Eval::ErrMsg(s), _) => Eval::ErrMsg(s.to_string()),
            (_, Eval::ErrMsg(s)) => Eval::ErrMsg(s.to_string()),
            _ => Eval::Number(&self.to_f64() - rhs.to_f64()),
        }
    }
}

impl Mul for Eval {
    type Output = Eval;

    fn mul(self, rhs: Eval) -> Eval {
        match (&self, &rhs) {
            (Eval::ErrMsg(s1), Eval::ErrMsg(s2)) => Eval::ErrMsg(format!("{}{}", s1, s2)),
            (Eval::ErrMsg(s), _) => Eval::ErrMsg(s.to_string()),
            (_, Eval::ErrMsg(s)) => Eval::ErrMsg(s.to_string()),
            _ => Eval::Number(&self.to_f64() * rhs.to_f64()),
        }
    }
}

impl Div for Eval {
    type Output = Eval;

    fn div(self, rhs: Eval) -> Eval {
        match (&self, &rhs) {
            (Eval::ErrMsg(s1), Eval::ErrMsg(s2)) => Eval::ErrMsg(format!("{}{}", s1, s2)),
            (Eval::ErrMsg(s), _) => Eval::ErrMsg(s.to_string()),
            (_, Eval::ErrMsg(s)) => Eval::ErrMsg(s.to_string()),
            _ => Eval::Number(&self.to_f64() / rhs.to_f64()),
        }
    }
}

impl Neg for Eval {
    type Output = Eval;

    fn neg(self) -> Eval {
        match self {
            Eval::Number(n) => Eval::Number(-n),
            Eval::Integer(n) => Eval::Integer(-n),
            Eval::Boolean(b) => Eval::Boolean(!b),
            _ => return self,
        }
    }
}
/// 评估的结果
///
/// Evaluation result
#[derive(Debug)]
pub enum Eval {
    Boolean(bool),
    Number(f64),
    ErrMsg(String),
    Integer(i32),
}
impl Eval {
    pub fn to_f64(&self) -> f64 {
        match self {
            Eval::Number(n) => *n,
            Eval::Integer(n) => *n as f64,
            Eval::Boolean(b) => *b as i32 as f64,
            _ => 0.0,
        }
    }
    pub fn to_bool(&self) -> bool {
        match self {
            Eval::Boolean(b) => *b,
            Eval::Number(n) => *n != 0.0,
            Eval::Integer(n) => *n != 0,
            _ => false,
        }
    }
    pub fn to_string(&self) -> String {
        match self {
            Eval::ErrMsg(s) => s.to_string(),
            Eval::Boolean(b) => b.to_string(),
            Eval::Integer(n) => n.to_string(),
            Eval::Number(n) => n.to_string(),
        }
    }
    pub fn to_integer(&self) -> i32 {
        match self {
            Eval::Integer(n) => *n,
            Eval::Number(n) => *n as i32,
            Eval::Boolean(b) => *b as i32,
            _ => 0,
        }
    }
}
impl Formula {
    ///   创建一个新的 `Formula`，表示从 `cell1` 到 `cell2` 的单元格范围。
    ///
    /// Creates a new `Formula` representing a range of cells from `cell1` to `cell2`.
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

    fn count(args: &Vec<Formula>) -> Eval {
        let v = args.iter().fold(0, |acc, x| {
            if let Formula::Range(beg, end) = x {
                acc + (beg.range_size(end))
            } else {
                acc + 1
            }
        });
        Eval::Integer(v as i32)
    }

    fn sum(args: &Vec<Formula>, sheet: *const c_void) -> Eval {
        Eval::Number(args.iter().map(|arg| arg.eval(sheet).to_f64()).sum())
    }

    fn max(args: &Vec<Formula>, sheet: *const c_void) -> Eval {
        Eval::Number(
            args.iter()
                .map(|arg| {
                    if let Formula::Range(beg, end) = arg {
                        beg.range_max(end, sheet)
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

    fn min(args: &Vec<Formula>, sheet: *const c_void) -> Eval {
        Eval::Number(
            args.iter()
                .map(|arg| {
                    if let Formula::Range(beg, end) = arg {
                        beg.range_min(end, sheet)
                    } else {
                        arg.eval(sheet).to_f64()
                    }
                })
                .fold(std::f64::INFINITY, |acc, x| if x < acc { x } else { acc }),
        )
    }

    fn any(args: &Vec<Formula>, sheet: *const c_void) -> Eval {
        Eval::Boolean(args.iter().any(|arg| {
            if let Formula::Range(beg, end) = arg {
                beg.range_any(end, sheet)
            } else {
                arg.eval(sheet).to_bool()
            }
        }))
    }

    fn all(args: &Vec<Formula>, sheet: *const c_void) -> Eval {
        Eval::Boolean(args.iter().all(|arg| {
            if let Formula::Range(beg, end) = arg {
                beg.range_all(end, sheet)
            } else {
                arg.eval(sheet).to_bool()
            }
        }))
    }

    ///  递归评估此公式并返回结果。
    ///  
    ///  evaluate this formula recursively and return the result.
    pub fn eval(&self, sheet: *const c_void) -> Eval {
        match self {
            Formula::Number(n) => Eval::Number(*n),
            Formula::CellRef(cell) => {
                let v = get_cell_data(sheet, cell);
                Eval::Number(v)
            }
            Formula::Range(cell1, cell2) => {
                let mut sum = 0.0;
                if cell1.col > cell2.col || cell1.row > cell2.row {
                    return Eval::ErrMsg("Invalid range".to_string());
                }
                for row in cell1.row..=cell2.row {
                    for col in cell1.col..=cell2.col {
                        sum += model_get_data(sheet, row, col);
                    }
                }
                Eval::Number(sum)
            }
            Formula::Func(name, args) => {
                dbg!(name, args);

                match name.as_str() {
                    "SUM" => Self::sum(args, sheet),
                    "COUNT" => Self::count(args),
                    "AVG" => Self::sum(args, sheet) / Self::count(args),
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

/// 单元格的引用
#[derive(Debug, PartialEq)]
pub struct Cell {
    pub col: usize,
    pub row: usize,
}
impl Cell {
    /// 从给定的单元格字符串创建一个新的 `Cell`。
    /// # 用例
    /// ```rust
    /// let cell = Cell::from("A1");
    /// assert_eq!(cell, Cell { col: 0, row: 0 });
    /// ```
    pub fn from(cell: &str) -> Self {
        let first_digit = cell.find(|c: char| c.is_ascii_digit()).unwrap();
        let (excel_col, row) = cell.split_at(first_digit);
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
    /// 返回范围的大小
    ///
    /// Returns the size of the range
    /// ## 用例
    /// ```rust
    /// let cell1 = Cell { col: 0, row: 0 };
    /// let cell2 = Cell { col: 1, row: 1 };
    /// assert_eq!(cell1.range_size(&cell2), 4);
    /// ```
    pub fn range_size(&self, other: &Self) -> usize {
        (other.col - self.col + 1) * (other.row - self.row + 1)
    }
    /// 返回范围的最大值
    /// Returns the maximum value of the range
    /// ## 用例
    /// ```rust
    /// let cell1 = Cell { col: 0, row: 0 };
    /// let cell2 = Cell { col: 1, row: 1 };
    /// let sheet: *const c_void = /* sheet ptr */;
    /// assert_eq!(cell1.range_max(&cell2, sheet), 0.0);
    pub fn range_max(&self, other: &Self, sheet: *const c_void) -> f64 {
        let mut max = std::f64::NEG_INFINITY;
        for row in self.row..=other.row {
            for col in self.col..=other.col {
                max = max.max(model_get_data(sheet, row, col));
            }
        }
        max
    }
    /// 返回范围的最小值
    ///
    /// Returns the minimum value of the range
    pub fn range_min(&self, other: &Self, sheet: *const c_void) -> f64 {
        let mut min = std::f64::INFINITY;
        for row in self.row..=other.row {
            for col in self.col..=other.col {
                min = min.min(model_get_data(sheet, row, col));
            }
        }
        min
    }
    /// 如果范围中的任何单元格包含非零值，则返回 `true`。
    ///
    /// Returns `true` if any cell in the range contains a non-zero value.
    pub fn range_any(&self, other: &Self, sheet: *const c_void) -> bool {
        for row in self.row..=other.row {
            for col in self.col..=other.col {
                if model_get_data(sheet, row, col) != 0.0 {
                    return true;
                }
            }
        }
        false
    }
    /// 如果范围中的所有单元格都包含非零值，则返回 `true`。
    ///
    /// Returns `true` if all cells in the range contain a non-zero value.
    pub fn range_all(&self, other: &Self, sheet: *const c_void) -> bool {
        for row in self.row..=other.row {
            for col in self.col..=other.col {
                if model_get_data(sheet, row, col) == 0.0 {
                    return false;
                }
            }
        }
        true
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
