use std::os::raw::{c_char, c_double, c_void};

use lalrpop_util::lalrpop_mod;
use lazy_static::lazy_static;
lalrpop_mod!(pub formula);
pub mod ast;

lazy_static! {
    static ref PARSER: formula::ExprParser = formula::ExprParser::new();
}
#[link(name = "modelwrapper", kind = "dylib")] // 链接到 C++ 编译的库
extern "C" {
    /// 从指定行和列的模型中检索数据。
    ///
    /// # 参数
    ///
    /// - `model_ptr`: 指向要从中检索数据的 C++ 类型 `DataModel: public QAbstractTableModel` 的指针。
    /// - `row`: 要检索数据的行索引。
    /// - `col`: 要检索数据的列索引。
    ///
    /// # 返回值
    ///
    /// 一个表示指定行和列数据的 `c_double`。
    ///
    /// # 安全性
    ///
    /// 此函数被标记为 `unsafe`，因为它涉及解引用原始指针。
    /// 
    /// ---
    /// 
    /// Retrieves data from a model at the specified row and column.
    ///
    /// # Parameters
    ///
    /// - `model_ptr`: A pointer to the model from which to retrieve data.
    /// - `row`: The row index of the data to retrieve.
    /// - `col`: The column index of the data to retrieve.
    ///
    /// # Returns
    ///
    /// A `c_double` representing the data at the specified row and column.
    ///
    /// # Safety
    ///
    /// This function is marked as `unsafe` because it involves dereferencing a raw pointer.
    pub fn model_get_data(model_ptr: *const c_void, row: i32, col: i32) -> c_double;
}

/// 解析公式并使用提供的模型对其进行评估。
///
/// # 参数
///
/// * `model_ptr` - 指向模型数据的指针。
/// * `formula` - 包含要解析的公式的C风格字符串。
/// * `status` - 一个可变的布尔指针，如果解析和评估成功，则设置为`true`，如果失败，则设置为`false`。
///
/// # 返回值
///
/// 公式评估的结果作为`c_double`返回。如果解析或评估失败，则返回`0.0`。
///
/// # 安全性
///
/// 此函数标记为`extern "C"`，并与C风格字符串和指针交互，因此本质上是不安全的。调用者必须确保提供的指针有效，并且`formula`字符串以空字符结尾。
///
/// ---
///
/// Parses a formula and evaluates it using the provided model.
///
/// # Arguments
///
/// * `model_ptr` - A pointer to the model data.
/// * `formula` - A C-style string containing the formula to parse.
/// * `status` - A mutable pointer to a boolean that will be set to `true` if the parsing and evaluation succeed, or `false` if they fail.
///
/// # Returns
///
/// The result of the formula evaluation as a `c_double`. If parsing or evaluation fails, returns `0.0`.
///
/// # Safety
///
/// This function is marked as `extern "C"` and interacts with C-style strings and pointers, so it is inherently unsafe. The caller must ensure that the pointers provided are valid and that the `formula` string is null-terminated.
#[no_mangle]
pub extern "C" fn rust_parse_data_entry_point(
    model_ptr: *const c_void,
    formula: *const c_char,
    status: *mut bool,
) -> c_double {
    let c_str = unsafe { std::ffi::CStr::from_ptr(formula) };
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
            eprintln!("ParseError: {:?}", e);
            unsafe {
                *status = false;
            };
        }
    }
    return 0.0;
}
