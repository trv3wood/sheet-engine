/*!
 * # Excel 基本公式解析器
 * [darker112/Table-qt](https://gitee.com/darker112/table-qt) 的Rust插件，用于解析Excel基本公式。
 */
use crate::ffi::Sheet;
use std::{
    os::raw::{c_char, c_void},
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
include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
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
        let parse_result = || -> Result<CString, (ErrorKind, CString)> {
            // 安全转换 C 字符串（带错误处理）
            let input_str = unsafe { CStr::from_ptr(formula) }.to_str().map_err(|e| {
                (
                    ErrorKind::Utf8Error,
                    CString::new(format!("UTF-8 Error: {}", e)).unwrap(),
                )
            })?;
            // 业务逻辑解析
            let ast = PARSER.parse(&input_str[1..]).map_err(|e| {
                (
                    ErrorKind::ParseError,
                    CString::new(format!("Parse Error: {:?}", e)).unwrap(),
                )
            })?;
            #[cfg(debug_assertions)]
            eprintln!("{} -> Parsed AST: {:?}", input_str, ast);
            // 执行评估（假设 eval 返回 Result 类型）
            let sheet = Sheet::new(model_ptr);
            let eval_result = ast.eval(&sheet);
            match eval_result {
                Ok(eval) => Ok(CString::new(eval.to_string()).unwrap()),
                Err(e) => Err((ErrorKind::EvalError, CString::new(e).unwrap())),
            }
        };
        // 处理业务逻辑结果
        match parse_result() {
            Ok(success_str) => {
                unsafe { *status = true };
                Ok(success_str)
            }
            Err(error_str) => {
                unsafe { *status = false };
                #[cfg(debug_assertions)]
                dbg!(&error_str);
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
                    let (kind, error_str) = error_str;
                    if !error_message.is_null() {
                        unsafe { *error_message = error_str.into_raw() };
                    }
                    match kind {
                        ErrorKind::ParseError => CString::new("#NAME?").unwrap().into_raw(),
                        ErrorKind::EvalError => CString::new("#VALUE!").unwrap().into_raw(),
                        ErrorKind::Utf8Error => CString::new("#UTF8_ERROR!").unwrap().into_raw() 
                    }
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
            CString::new("#ERROR!").unwrap().into_raw()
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

#[derive(Debug)]
enum ErrorKind {
    ParseError,
    EvalError,
    Utf8Error,
}
