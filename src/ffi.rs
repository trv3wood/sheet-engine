use std::{ffi::CString, os::raw::c_void};

use crate::{cell::Cell, evaluate::Eval, PRIMETIVE_PARSER};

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
    pub fn get_cell_data(&self, cell: &Cell) -> f64 {
        unsafe { crate::model_get_data(self.ptr, cell.row as i32, cell.col as i32) }
    }
    pub fn get_cell_string(&self, cell: &Cell) -> String {
        self.datastr(cell.row, cell.col)
    }
    pub fn data(&self, row: usize, col: usize) -> Eval {
        let data_str = self.datastr(row, col);
        let parse_result = PRIMETIVE_PARSER.parse(&data_str);
        if let Err(_) = parse_result {
            if data_str.is_empty() {
                Eval::Empty
            } else {
                Eval::Text(data_str)
            }
        } else {
            parse_result.unwrap()
        }
    }
    pub fn datacell(&self, cell: &Cell) -> Eval {
        self.data(cell.row, cell.col)
    }
    pub fn dataf64(&self, row: usize, col: usize) -> f64 {
        unsafe { crate::model_get_data(self.ptr, row as i32, col as i32) }
    }
    pub fn datastr(&self, row: usize, col: usize) -> String {
        let c_str_ptr = unsafe { crate::model_get_string(self.ptr, row as i32, col as i32) };
        let c_str = unsafe { std::ffi::CStr::from_ptr(c_str_ptr) };
        let string = c_str.to_string_lossy().into_owned();
        unsafe { crate::free_char_ptr(c_str_ptr) };
        string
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
    #[cfg(test)]
    pub unsafe fn test_instance() -> Self {
        Self {
            ptr: std::ptr::null(),
            row_count: 0,
            col_count: 0,
        }
    }
}
