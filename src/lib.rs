/*!
 * # Excel 基本公式解析器
 * [darker112/Table-qt](https://gitee.com/darker112/table-qt) 的Rust插件，用于解析Excel基本公式。
 */
use crate::ffi::Sheet;
use std::{
    ffi::c_uint,
    os::raw::{c_char, c_double, c_void},
    panic, ptr,
};

use lalrpop_util::lalrpop_mod;
use lazy_static::lazy_static;
lalrpop_mod!(formula);
pub mod ast;
mod cell;
mod evaluate;
mod ffi;
mod operation;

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
    pub fn model_row_count(model_ptr: *const c_void) -> c_uint;
    pub fn model_col_count(model_ptr: *const c_void) -> c_uint;
}

/// 解析公式并使用提供的模型对其进行评估。
///
/// # 参数
///
/// * `model_ptr` - 指向模型数据的指针。
/// * `formula` - 包含要解析的公式的C风格字符串。
/// * `status` - 一个可变的布尔指针，如果解析和评估成功，则设置为`true`，如果失败，则设置为`false`。
/// * `error_message` - 一个可变的C风格字符串指针，如果解析或评估失败，则设置为错误消息。
///
/// # 返回值
///
/// 公式评估的结果作为`*mut c_char`返回。如果解析或评估失败，则返回 `"0"`。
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
/// * `error_message` - A mutable pointer to a C-style string that will be set to an error message if parsing or evaluation fails.
///
/// # Returns
///
/// The result of the formula evaluation as a `*mut c_char`. Returns `"0"` if parsing or evaluation fails.
///
/// # Safety
///
/// This function is marked as `extern "C"` and interacts with C-style strings and pointers, so it is inherently unsafe. The caller must ensure that the pointers provided are valid and that the `formula` string is null-terminated.
use std::ffi::{CStr, CString};

/// 解析公式并使用提供的模型对其进行评估。
/// 该函数是 C++ 调用 Rust 的入口点。
/// # 参数
/// * `model_ptr` - 指向模型数据的指针。
/// * `formula` - 包含要解析的公式的 C 风格字符串。
/// * `status` - 一个可变的布尔指针，如果解析和评估成功，则设置为 `true`，如果失败，则设置为 `false`。
/// * `error_message` - 一个可变的 C 风格字符串指针，如果解析或评估失败，则设置为错误消息。
#[no_mangle]
pub extern "C" fn rust_parse_data_entry_point(
    model_ptr: *const c_void,
    formula: *const c_char,
    status: *mut bool,
    error_message: *mut *mut c_char,
) -> *mut c_char {
    // 防御性编程：验证必须的非空指针
    if status.is_null() || formula.is_null() {
        return ptr::null_mut();
    }
    // 捕获 Rust panic 防止传播到 C++
    let result = panic::catch_unwind(|| {
        // 包装所有可能失败的操作
        let parse_result = || -> Result<CString, CString> {
            // 安全转换 C 字符串（带错误处理）
            let input_str = unsafe { CStr::from_ptr(formula) }
                .to_str()
                .map_err(|e| CString::new(format!("UTF-8 Error: {}", e)).unwrap())?;
            // 业务逻辑解析
            let ast = PARSER
                .parse(&input_str[1..])
                .map_err(|e| CString::new(format!("Parse Error: {:?}", e)).unwrap())?;
            // 执行评估（假设 eval 返回 Result 类型）
            let sheet = Sheet::new(model_ptr);
            let eval_result = ast.eval(&sheet);
            Ok(CString::new(eval_result.to_string()).unwrap())
        };
        // 处理业务逻辑结果
        match parse_result() {
            Ok(success_str) => {
                unsafe { *status = true };
                Ok(success_str)
            }
            Err(error_str) => {
                unsafe { *status = false };
                Err(error_str)
            }
        }
    });
    // 统一处理最终结果
    match result {
        Ok(inner_result) => {
            match inner_result {
                Ok(success_str) => {
                    // 清空错误信息字段（如果调用方提供指针）
                    if !error_message.is_null() {
                        unsafe { *error_message = ptr::null_mut() };
                    }
                    success_str.into_raw()
                }
                Err(error_str) => {
                    // 传递错误信息（带指针有效性检查）
                    if !error_message.is_null() {
                        unsafe { *error_message = error_str.into_raw() };
                    }
                    // 返回安全默认值（需要 C++ 侧处理）
                    CString::new("0").unwrap().into_raw()
                }
            }
        }
        Err(e) => {
            // 处理 panic 情况
            unsafe { *status = false };
            let panic_msg = CString::new(format!("Rust Panic Occurred {:?}", e)).unwrap();
            if !error_message.is_null() {
                unsafe { *error_message = panic_msg.into_raw() };
            }
            CString::new("0").unwrap().into_raw()
        }
    }
}

/// 提供给C++释放字符串内存的接口
#[no_mangle]
pub extern "C" fn rust_free_string(ptr: *mut c_char) {
    if !ptr.is_null() {
        let _ = unsafe { CString::from_raw(ptr) }; // 手动释放内存
    }
}
