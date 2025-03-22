use std::os::raw::c_void;

use crate::cell::Cell;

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
    pub fn model_get_data(&self, row: usize, col: usize) -> f64 {
        unsafe { crate::model_get_data(self.ptr, row as i32, col as i32) }
    }
}
