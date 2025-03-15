use std::os::raw::{c_double, c_void};
#[link(name = "modelwrapper", kind = "dylib")] // 链接到 C++ 编译的库
extern "C" {
    pub fn model_row_count(model_ptr: *const c_void) -> i32;
    pub fn model_get_data(model_ptr: *const c_void, row: i32, col: i32) -> c_double;
}

#[no_mangle]
pub extern "C" fn rust_parse_data_entry_point(model_ptr: *const c_void) {
    unsafe {
        let rows = model_row_count(model_ptr);
        for row in 0..rows {
            let num = model_get_data(model_ptr, row, 0);
            // 使用数据进行处理...
            dbg!(num);
        }
    }
}
