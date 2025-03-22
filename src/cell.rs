use crate::ffi::Sheet;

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
    /// 返回范围的最大值
    /// Returns the maximum value of the range
    /// ## 用例
    /// ```rust
    /// let cell1 = Cell { col: 0, row: 0 };
    /// let cell2 = Cell { col: 1, row: 1 };
    /// let ptr = /* sheet ptr */;
    /// let sheet: Sheet = Sheet::new(ptr);
    /// assert_eq!(cell1.range_max(&cell2, &sheet), 0.0);
    pub fn range_max(&self, other: &Self, sheet: &Sheet) -> f64 {
        let mut max = std::f64::NEG_INFINITY;
        let end_row = other.row.min(sheet.row_count - 1);
        let end_col = other.col.min(sheet.col_count - 1);
        for row in self.row..=end_row {
            for col in self.col..=end_col {
                max = max.max(sheet.model_get_data(row, col));
            }
        }
        max
    }
    /// 返回范围的最小值
    ///
    /// Returns the minimum value of the range
    pub fn range_min(&self, other: &Self, sheet: &Sheet) -> f64 {
        let mut min = std::f64::INFINITY;
        let end_row = other.row.min(sheet.row_count - 1);
        let end_col = other.col.min(sheet.col_count - 1);
        for row in self.row..=end_row {
            for col in self.col..=end_col {
                min = min.min(sheet.model_get_data(row, col));
            }
        }
        min
    }
    /// 如果范围中的任何单元格包含非零值，则返回 `true`。
    ///
    /// Returns `true` if any cell in the range contains a non-zero value.
    pub fn range_any(&self, other: &Self, sheet: &Sheet) -> bool {
        for row in self.row..=other.row.min(sheet.row_count - 1) {
            for col in self.col..=other.col.min(sheet.col_count - 1) {
                if sheet.model_get_data(row, col) != 0.0 {
                    return true;
                }
            }
        }
        false
    }
    /// 如果范围中的所有单元格都包含非零值，则返回 `true`。
    ///
    /// Returns `true` if all cells in the range contain a non-zero value.
    pub fn range_all(&self, other: &Self, sheet: &Sheet) -> bool {
        for row in self.row..=other.row.min(sheet.row_count - 1) {
            for col in self.col..=other.col.min(sheet.col_count - 1) {
                if sheet.model_get_data(row, col) == 0.0 {
                    return false;
                }
            }
        }
        true
    }
    /// 返回范围的和
    ///
    /// Returns the sum of the range
    pub fn range_sum(&self, other: &Self, sheet: &Sheet) -> f64 {
        let mut sum = 0.0;
        for row in self.row..=other.row.min(sheet.row_count - 1) {
            for col in self.col..=other.col.min(sheet.col_count - 1) {
                sum += sheet.model_get_data(row, col);
            }
        }
        sum
    }
}

#[derive(Debug, PartialEq)]
pub enum CellRange {
    RowRange(usize, usize),
    ColRange(usize, usize),
    Range(Cell, Cell),
}

impl CellRange {
    pub fn start(&self) -> Cell {
        match self {
            Self::RowRange(start, _) => Cell::new(*start, 0),
            Self::ColRange(_, start) => Cell::new(0, *start),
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
    pub fn max(&self, sheet: &Sheet) -> f64 {
        match self {
            Self::RowRange(start, end) => {
                let beg_cell = Cell::new(*start, 0);
                let end_cell = Cell::new(*end, sheet.col_count - 1);
                beg_cell.range_max(&end_cell, sheet)
            }
            Self::ColRange(start, end) => {
                let beg_cell = Cell::new(0, *start);
                let end_cell = Cell::new(sheet.row_count - 1, *end);
                beg_cell.range_max(&end_cell, sheet)
            }
            Self::Range(start, end) => start.range_max(end, sheet),
        }
    }
    pub fn min(&self, sheet: &Sheet) -> f64 {
        match self {
            Self::RowRange(start, end) => {
                let beg_cell = Cell::new(*start, 0);
                let end_cell = Cell::new(*end, sheet.col_count - 1);
                beg_cell.range_min(&end_cell, sheet)
            }
            Self::ColRange(start, end) => {
                let beg_cell = Cell::new(0, *start);
                let end_cell = Cell::new(sheet.row_count - 1, *end);
                beg_cell.range_min(&end_cell, sheet)
            }
            Self::Range(start, end) => start.range_min(end, sheet),
        }
    }
    pub fn any(&self, sheet: &Sheet) -> bool {
        match self {
            Self::RowRange(start, end) => {
                let beg_cell = Cell::new(*start, 0);
                let end_cell = Cell::new(*end, sheet.col_count - 1);
                beg_cell.range_any(&end_cell, sheet)
            }
            Self::ColRange(start, end) => {
                let beg_cell = Cell::new(0, *start);
                let end_cell = Cell::new(sheet.row_count - 1, *end);
                beg_cell.range_any(&end_cell, sheet)
            }
            Self::Range(start, end) => start.range_any(end, sheet),
        }
    }
    pub fn all(&self, sheet: &Sheet) -> bool {
        match self {
            Self::RowRange(start, end) => {
                let beg_cell = Cell::new(*start, 0);
                let end_cell = Cell::new(*end, sheet.col_count - 1);
                beg_cell.range_all(&end_cell, sheet)
            }
            Self::ColRange(start, end) => {
                let beg_cell = Cell::new(0, *start);
                let end_cell = Cell::new(sheet.row_count - 1, *end);
                beg_cell.range_all(&end_cell, sheet)
            }
            Self::Range(start, end) => start.range_all(end, sheet),
        }
    }
    pub fn sum(&self, sheet: &Sheet) -> f64 {
        match self {
            Self::RowRange(start, end) => {
                let beg_cell = Cell::new(*start, 0);
                let end_cell = Cell::new(*end, sheet.col_count - 1);
                beg_cell.range_sum(&end_cell, sheet)
            }
            Self::ColRange(start, end) => {
                let beg_cell = Cell::new(0, *start);
                let end_cell = Cell::new(sheet.row_count - 1, *end);
                beg_cell.range_sum(&end_cell, sheet)
            }
            Self::Range(start, end) => start.range_sum(end, sheet),
        }
    }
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
    use crate::{ast::Formula, formula};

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
        _cell1: (usize, usize),
        _cell2: (usize, usize),
        parser: &formula::ExprParser,
    ) {
        assert!(parser.parse(s).is_ok(),);
    }
    #[test]
    fn parse_function_call() {
        let parser = formula::ExprParser::new();
        assert!(parser.parse("SUM(A1:B2)").is_ok());
        assert!(parser.parse("SUM(A1:AA100)").is_ok());
        assert!(parser
            .parse("SUM(A1:AA100, (114.514+19.19810) * 212, 2 + 3)")
            .is_ok());
    }

    #[test]
    fn cell_range_construct() {
        assert_eq!(CellRange::row_range("1:2"), CellRange::RowRange(0, 1));
        assert_eq!(CellRange::col_range("A:B"), CellRange::ColRange(0, 1));
        assert_eq!(CellRange::col_range("A:AA"), CellRange::ColRange(0, 26));
    }
}
