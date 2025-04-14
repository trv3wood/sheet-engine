/*!
 * # Excel 基本公式解析器
 * [darker112/Table-qt](https://gitee.com/darker112/table-qt) 的Rust插件，用于解析Excel基本公式。
 */
use crate::ffi::Sheet;
use std::{
    collections::HashMap, os::raw::{c_char, c_void}, panic, ptr, sync::RwLock
};

use lalrpop_util::lalrpop_mod;
use lazy_static::lazy_static;
use operation::FormulaErr;
use visitor::EvalVisitor;
lalrpop_mod!(formula);
lalrpop_mod!(condition);
pub mod ast;
mod cell;
mod cond;
mod evaluate;
mod ffi;
mod operation;
mod visitor;

lazy_static! {
    static ref CONDITION_PARSER: condition::ConditionParser = condition::ConditionParser::new();
    static ref PRIMETIVE_PARSER: condition::PrimitiveTypeParser =
        condition::PrimitiveTypeParser::new();
    static ref PARSER: formula::ExprParser = formula::ExprParser::new();
    static ref PARSER_CACHE: RwLock<HashMap<String, ast::Formula>> = RwLock::new(HashMap::new());
}
include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
use std::ffi::{CStr, CString};

fn parse_formula(input_str: &str) -> Result<ast::Formula, FormulaErr> {
    // 检查缓存
    if let Some(ast) = PARSER_CACHE.read().unwrap().get(input_str) {
        #[cfg(debug_assertions)]
        eprintln!("{} -> Cached AST: {:?}", input_str, ast);

        return Ok(ast.clone());
    }
    // 解析公式
    let ast = PARSER.parse(input_str).map_err(|e| FormulaErr::from(e))?;
    // 存入缓存
    PARSER_CACHE.write().unwrap().insert(input_str.to_string(), ast.clone());
    #[cfg(debug_assertions)]
    eprintln!("{} -> Parsed AST: {:?}", input_str, ast);

    Ok(ast)
}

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
        let parse_result = || -> Result<CString, FormulaErr> {
            // 安全转换 C 字符串（带错误处理）
            let input_str = unsafe { CStr::from_ptr(formula) }
                .to_str()
                .map_err(|e| FormulaErr::Utf8Error(e.to_string()))?;
            // 业务逻辑解析
            let ast = parse_formula(&input_str[1..])?;
            // 执行评估（假设 eval 返回 Result 类型）
            let sheet = Sheet::new(model_ptr);
            let mut visitor = EvalVisitor::new(sheet);
            let eval_result = ast.accept(&mut visitor);
            match eval_result {
                Ok(eval) => Ok(CString::new(eval.to_string()).unwrap()),
                Err(e) => Err(e),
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
                Err(error) => {
                    // 传递错误信息（带指针有效性检查）
                    if !error_message.is_null() {
                        unsafe {
                            *error_message = CString::new(error.to_string()).unwrap().into_raw()
                        };
                    }
                    CString::new(error.short()).unwrap().into_raw()
                }
            }
        }
        Err(e) => {
            let e = if let Some(e) = e.downcast_ref::<FormulaErr>() {
                e
            } else {
                &FormulaErr::UnknownError(format!("Unknown error occurred: {:?}", e))
            };
            // 处理 panic 情况
            unsafe { *status = false };
            let panic_msg = CString::new(e.to_string()).unwrap();
            if !error_message.is_null() {
                unsafe { *error_message = panic_msg.into_raw() };
            }
            CString::new(e.short()).unwrap().into_raw()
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
