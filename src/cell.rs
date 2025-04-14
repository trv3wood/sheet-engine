use std::f64;

use crate::{cond::Condition, ffi::Sheet, operation::FormulaErr};

/// 单元格的引用
#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Cell {
    pub row: usize,
    pub col: usize,
}
impl Cell {
    pub fn new(row: usize, col: usize) -> Self {
        Cell { row, col }
    }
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
    pub fn excel_column_to_index(column: &str) -> usize {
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
    pub fn sumif(&self, other: &Self, sheet: &Sheet, cond: &Condition) -> Result<f64, FormulaErr> {
        sheet.try_filter_and_fold(self, other, sheet, cond, 0.0, |sum, f| sum + f)
    }

    pub fn countif(
        &self,
        other: &Self,
        sheet: &Sheet,
        cond: &Condition,
    ) -> Result<usize, FormulaErr> {
        sheet.try_filter_and_fold(self, other, sheet, cond, 0, |count, _| count + 1)
    }

    /// 返回范围的最大值
    /// Returns the maximum value of the range
    /// ## 用例
    /// ```rust
    /// let cell1 = Cell { col: 0, row: 0 };
    /// let cell2 = Cell { col: 1, row: 1 };
    /// let ptr = /* sheet ptr */;
    /// let sheet: Sheet = Sheet::new(ptr);
    /// assert_eq!(cell1.max(&cell2, &sheet), 0.0);
    pub fn max(&self, other: &Self, sheet: &Sheet) -> Result<f64, FormulaErr> {
        sheet.fold_range_f64(self, other, f64::NEG_INFINITY, |acc, f| acc.max(*f))
    }
    /// 返回范围的最小值
    ///
    /// Returns the minimum value of the range
    pub fn min(&self, other: &Self, sheet: &Sheet) -> Result<f64, FormulaErr> {
        sheet.fold_range_f64(self, other, f64::INFINITY, |acc, f| acc.min(*f))
    }
    /// 如果范围中的任何单元格包含非零值，则返回 `true`。
    ///
    /// Returns `true` if any cell in the range contains a non-zero value.
    pub fn any(&self, other: &Self, sheet: &Sheet) -> bool {
        for row in self.row..=other.row.min(sheet.row_count - 1) {
            for col in self.col..=other.col.min(sheet.col_count - 1) {
                if sheet.dataf64(row, col) != 0.0 {
                    return true;
                }
            }
        }
        false
    }
    /// 如果范围中的所有单元格都包含非零值，则返回 `true`。
    ///
    /// Returns `true` if all cells in the range contain a non-zero value.
    pub fn all(&self, other: &Self, sheet: &Sheet) -> bool {
        for row in self.row..=other.row.min(sheet.row_count - 1) {
            for col in self.col..=other.col.min(sheet.col_count - 1) {
                if sheet.dataf64(row, col) == 0.0 {
                    return false;
                }
            }
        }
        true
    }
    /// 返回范围的和
    ///
    /// Returns the sum of the range
    pub fn sum(&self, other: &Self, sheet: &Sheet) -> Result<f64, FormulaErr> {
        sheet.fold_range_f64(self, other, 0.0, |acc, f: &f64| acc + f)
    }
    /// 返回范围的连接字符串
    ///
    /// Returns the concatenated string of the range
    pub fn join(
        &self,
        other: &Self,
        sheet: &Sheet,
        delimiter: &str,
        ignore_empty: bool,
    ) -> Result<String, FormulaErr> {
        sheet.try_fold(self, other, String::new(), |result, s: String| {
            if !(ignore_empty && s.is_empty()) {
                result.push_str(&s);
                result.push_str(delimiter);
            }
        })
    }
}
macro_rules! generate_range_method {
    ($method:ident -> $ret:ty, $($param:ident: $ty:ty),*) => {
        pub fn $method(&self, sheet: &Sheet, $($param: $ty),*) -> $ret {
            match self {
                Self::RowRange(start, end) => {
                    let beg_cell = Cell::new(*start, 0);
                    let end_cell = Cell::new(*end, sheet.col_count - 1);
                    beg_cell.$method(&end_cell, sheet, $($param),*)
                }
                Self::ColRange(start, end) => {
                    let beg_cell = Cell::new(0, *start);
                    let end_cell = Cell::new(sheet.row_count - 1, *end);
                    beg_cell.$method(&end_cell, sheet, $($param),*)
                }
                Self::Range(start, end) => {
                    start.$method(end, sheet, $($param),*)
                }
            }
        }
    };
}
impl std::fmt::Display for Cell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.row, self.col)
    }
}

/// 单元格范围
#[derive(Debug, PartialEq, Clone)]
pub enum CellRange {
    /// 行范围 eg. `1:2`
    RowRange(usize, usize),
    /// 列范围 eg. `A:B`
    ColRange(usize, usize),
    /// 单元格范围 eg. `A1:B2`
    Range(Cell, Cell),
}

impl CellRange {
    pub fn start(&self) -> Cell {
        match self {
            Self::RowRange(start, _) => Cell::new(*start, 0),
            Self::ColRange(start, _) => Cell::new(0, *start),
            Self::Range(start, _) => *start,
        }
    }
    pub fn end(&self, sheet: &Sheet) -> Cell {
        match self {
            Self::RowRange(_, end) => Cell::new(*end, sheet.col_count - 1),
            Self::ColRange(_, end) => Cell::new(sheet.row_count - 1, *end),
            Self::Range(_, end) => *end,
        }
    }
    pub fn col_range(cols: &str) -> Self {
        let (start_col, end_col) = cols
            .split_once(":")
            .expect("Invalid col range format. Expected `A:B`");
        Self::ColRange(
            Cell::excel_column_to_index(start_col),
            Cell::excel_column_to_index(end_col),
        )
    }
    pub fn row_range(rows: &str) -> Self {
        let (start_row, end_row) = rows
            .split_once(":")
            .expect("Invalid row range format. Expected `1:2`");
        Self::RowRange(
            start_row.parse::<usize>().unwrap() - 1,
            end_row.parse::<usize>().unwrap() - 1,
        )
    }
    generate_range_method!(max -> Result<f64, FormulaErr>, );
    generate_range_method!(min -> Result<f64, FormulaErr>, );
    generate_range_method!(any -> bool, );
    generate_range_method!(all -> bool, );
    generate_range_method!(sum -> Result<f64, FormulaErr>, );
    generate_range_method!(join -> Result<String, FormulaErr>, delimiter: &str, ignore_empty: bool);
    generate_range_method!(countif -> Result<usize, FormulaErr>, cond: &Condition);
    generate_range_method!(sumif-> Result<f64, FormulaErr>, cond: &Condition);
    pub fn count(&self, sheet: &Sheet) -> usize {
        match self {
            Self::RowRange(start, end) => (end - start + 1) * sheet.col_count,
            Self::ColRange(start, end) => (end - start + 1) * sheet.row_count,
            Self::Range(start, end) => start.range_size(end),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{ast::Formula, evaluate::Eval, formula, visitor, PARSER};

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
        _parse_cellref("A1", 0, 0, &PARSER);
        _parse_cellref("B2", 1, 1, &PARSER);
        _parse_cellref("AA1", 26, 0, &PARSER);
        _parse_cellref("AA100", 26, 99, &PARSER);
    }
    fn _parse_cellref(s: &str, col: usize, row: usize, parser: &formula::ExprParser) {
        assert_eq!(
            parser.parse(s).unwrap(),
            Formula::CellRef(Cell { col, row })
        );
    }

    #[test]
    fn parse_expr() {
        _parse_expr("1", Eval::Integer(1), &PARSER);
        _parse_expr("1.0", Eval::Float(1.0), &PARSER);
        _parse_expr("(11 + 22) * 3", Eval::Integer(99), &PARSER);
        _parse_expr("114.514 + 1919", Eval::Float(114.514 + 1919.0), &PARSER);
        _parse_expr(
            "(114.514 + 1919^3) / (2e-3 * 3 + 114.514 + 1919 + 3)",
            Eval::Float((114.514 + 1919.0_f64.powi(3)) / (2e-3 * 3.0 + 114.514 + 1919.0 + 3.0)),
            &PARSER,
        );
    }
    fn _parse_expr(s: &str, expected: Eval, parser: &formula::ExprParser) {
        let ast = parser.parse(s).map_err(|f| dbg!(f));
        assert!(ast.is_ok());
        let sheet = unsafe { Sheet::test_instance() };
        let mut visitor = visitor::EvalVisitor::new(sheet);
        assert_eq!(ast.unwrap().accept(&mut visitor).unwrap(), expected);
    }

    #[test]
    fn parse_range() {
        _parse_range("A1:B2", (0, 0), (1, 1), &PARSER);
        _parse_range("A1:AA100", (0, 0), (26, 99), &PARSER);
        _parse_range("AA100:AA100", (26, 99), (26, 99), &PARSER);
        _parse_range("B2:A4", (1, 1), (0, 3), &PARSER);
    }

    fn _parse_range(
        s: &str,
        _cell1: (usize, usize),
        _cell2: (usize, usize),
        parser: &formula::ExprParser,
    ) {
        assert!(parser.parse(s).is_ok(),);
    }
    use crate::operation::*;
    #[test]
    fn parse_function_call() {
        assert_eq!(
            PARSER.parse("COUNT(A1:AA26463677)").unwrap(),
            Formula::Func(
                Names::COUNT,
                vec![Formula::RangeRef(CellRange::Range(
                    Cell::new(0, 0),
                    Cell::new(26463676, 26)
                ))]
            )
        );
        assert_eq!(
            PARSER.parse("SUM(A1:AA100)").unwrap(),
            Formula::Func(
                Names::SUM,
                vec![Formula::RangeRef(CellRange::Range(
                    Cell::new(0, 0),
                    Cell::new(99, 26)
                ))]
            )
        );
        assert_eq!(
            format!(
                "{:?}",
                PARSER.parse("SUM(A1:AA100, (114.514+19.19810) * 212, 2 + 3)")
            ),
            r#"Ok(Func(SUM, [RangeRef(Range(Cell { row: 0, col: 0 }, Cell { row: 99, col: 26 })), BinOp(Mul, BinOp(Add, Float(114.514), Float(19.1981)), Integer(212)), BinOp(Add, Integer(2), Integer(3))]))"#
        );
        let complex_expr = r#"TEXTJOIN(" ", true, "complex_expr", ROUND(SUM(A1:B2), 2) + MAX(A1:B2) * MIN(A1:B2))"#;
        assert_eq!(
            format!("{:?}", PARSER.parse(complex_expr)),
            "Ok(Func(TEXTJOIN, [Text(\"\\\" \\\"\"), Bool(true), Text(\"\\\"complex_expr\\\"\"), BinOp(Add, Func(ROUND, [Func(SUM, [RangeRef(Range(Cell { row: 0, col: 0 }, Cell { row: 1, col: 1 }))]), Integer(2)]), BinOp(Mul, Func(MAX, [RangeRef(Range(Cell { row: 0, col: 0 }, Cell { row: 1, col: 1 }))]), Func(MIN, [RangeRef(Range(Cell { row: 0, col: 0 }, Cell { row: 1, col: 1 }))])))]))"
        );
    }

    #[test]
    fn cell_range_construct() {
        assert_eq!(CellRange::row_range("1:2"), CellRange::RowRange(0, 1));
        assert_eq!(CellRange::col_range("A:B"), CellRange::ColRange(0, 1));
        assert_eq!(CellRange::col_range("A:AA"), CellRange::ColRange(0, 26));
    }
}
