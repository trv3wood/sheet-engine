use std::os::raw::{c_char, c_double, c_void};

use lalrpop_util::lalrpop_mod;
use lazy_static::lazy_static;
lalrpop_mod!(pub formula);
mod ast;

lazy_static! {
    static ref PARSER: formula::ExprParser = formula::ExprParser::new();
}

#[link(name = "modelwrapper", kind = "dylib")] // 链接到 C++ 编译的库
extern "C" {
    pub fn model_get_data(model_ptr: *const c_void, row: i32, col: i32) -> c_double;
}

#[no_mangle]
pub extern "C" fn rust_parse_data_entry_point(
    model_ptr: *const c_void,
    formula: *const c_char,
    status: *mut bool,
) -> c_double {
    let c_str = unsafe { std::ffi::CStr::from_ptr(formula) };
    // dbg!(formula_row, formula_col, c_str, unsafe {
    //     model_get_data(model_ptr, formula_col, formula_row)
    // });
    let s = c_str.to_str().unwrap();
    match PARSER.parse(&s[1..]) {
        Ok(ast) => {
            dbg!(&ast);
            unsafe {
                *status = true;
                return ast.eval(model_ptr);
            }
        }
        Err(e) => {
            eprintln!("Error: {:?}", e);
            unsafe {
                *status = false;
            };
        }
    }
    return 0.0;
}
