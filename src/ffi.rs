use std::{ffi::CString, os::raw::c_void};

use crate::{
    ast::EvalResult, cell::Cell, cond::Condition, evaluate::Eval, operation::FormulaErr,
    visitor::ConditionVisitor, PRIMETIVE_PARSER,
};

pub struct Sheet {
    ptr: *const c_void,
    pub row_count: usize,
    pub col_count: usize,
}

impl Sheet {
    pub fn new(ptr: *const c_void) -> Self {
        let row_count = unsafe { crate::model_row_count(ptr) };
        let col_count = unsafe { crate::model_col_count(ptr) };
        Self {
            ptr,
            row_count: row_count as usize,
            col_count: col_count as usize,
        }
    }
    pub fn data(&self, row: usize, col: usize) -> EvalResult {
        let data_str = self.datastr(row, col)?;
        let parse_result = PRIMETIVE_PARSER.parse(&data_str);
        if let Err(_) = parse_result {
            if data_str.is_empty() {
                Ok(Eval::Empty)
            } else {
                Ok(Eval::Text(data_str))
            }
        } else {
            Ok(parse_result.unwrap())
        }
    }
    pub fn datacell(&self, cell: &Cell) -> EvalResult {
        self.data(cell.row, cell.col)
    }
    pub fn dataf64(&self, row: usize, col: usize) -> f64 {
        unsafe { crate::model_get_data(self.ptr, row as i32, col as i32) }
    }
    pub fn datastr(&self, row: usize, col: usize) -> Result<String, FormulaErr> {
        self.check_idx(&Cell { row, col })?;
        let c_str_ptr = unsafe { crate::model_get_string(self.ptr, row as i32, col as i32) };
        let c_str = unsafe { std::ffi::CStr::from_ptr(c_str_ptr) };
        let string = c_str.to_string_lossy().into_owned();
        unsafe { crate::free_char_ptr(c_str_ptr) };
        Ok(string)
    }
    pub fn vlookup(&self, key: String, start: Cell, end: Cell, index: i32, exact: bool) -> String {
        let c_str = unsafe {
            crate::vlookup(
                self.ptr,
                CString::new(key).unwrap().into_raw(),
                index,
                start.row as i32,
                start.col as i32,
                end.row as i32,
                end.col as i32,
                exact,
            )
        };
        let string = unsafe { std::ffi::CStr::from_ptr(c_str) }
            .to_str()
            .unwrap()
            .to_string();
        unsafe { crate::free_char_ptr(c_str) };
        string
    }
    pub fn fold_range_f64<T, F>(
        &self,
        start: &Cell,
        end: &Cell,
        init: T,
        mut f: F,
    ) -> Result<T, FormulaErr>
    where
        Self: Sized,
        F: FnMut(T, &f64) -> T,
    {
        let mut result = init;
        self.check_idx(start)?;
        self.check_idx(end)?;
        for row in start.row..=end.row {
            for col in start.col..=end.col {
                result = f(result, &self.dataf64(row, col));
            }
        }
        Ok(result)
    }
    pub fn try_fold<T, F, B>(
        &self,
        start: &Cell,
        end: &Cell,
        init: T,
        mut f: F,
    ) -> Result<T, FormulaErr>
    where
        Self: Sized,
        F: FnMut(&mut T, B),
        B: From<Eval>,
    {
        let mut result = init;
        self.check_idx(start)?;
        self.check_idx(end)?;
        for row in start.row..=end.row {
            for col in start.col..=end.col {
                let data = self.data(row, col)?;
                f(&mut result, data.into());
            }
        }
        Ok(result)
    }
    fn check_idx(&self, idx: &Cell) -> Result<(), FormulaErr> {
        if idx.row < self.row_count && idx.col < self.col_count {
            Ok(())
        } else {
            Err(FormulaErr::IndexError(*idx))
        }
    }
    /// 通用的筛选和折叠函数
    pub fn try_filter_and_fold<T, F>(
        &self,
        start: &Cell,
        end: &Cell,
        sheet: &Sheet,
        cond: &Condition,
        init: T,
        op: F,
    ) -> Result<T, FormulaErr>
    where
        F: Fn(T, f64) -> T,
    {
        let mut result = init;
        self.check_idx(start)?;
        self.check_idx(end)?;
        let mut visitor = ConditionVisitor::new(sheet);
        for row in start.row..=end.row {
            for col in start.col..=end.col {
                let data_to_cmp = sheet.data(row, col)?;
                if data_to_cmp.is_empty() {
                    continue;
                }
                visitor.data_to_cmp = data_to_cmp;
                if cond.accept(&mut visitor)? {
                    result = op(result, sheet.dataf64(row, col));
                }
            }
        }
        Ok(result)
    }
    #[cfg(test)]
    pub unsafe fn test_instance() -> Self {
        Self {
            ptr: std::ptr::null(),
            row_count: 0,
            col_count: 0,
        }
    }
}
