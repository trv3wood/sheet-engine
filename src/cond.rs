use regex::Regex;

use crate::{
    cell::Cell,
    evaluate::{Eval, Evaluate},
    ffi::Sheet,
    operation::{FormulaErr, Op},
};

#[derive(Debug)]
pub enum Condition {
    ValEq(Eval),
    CellEq(Cell),
    Predicate(Op, Eval),
    PredCell(Op, Cell),
    Reg(Regex),
}
impl Evaluate<(&Eval, &Sheet)> for Condition {
    type Output = Result<bool, FormulaErr>;
    fn eval(&self, datamodel: (&Eval, &Sheet)) -> Self::Output {
        let (data_to_cmp, sheet) = datamodel;
        dbg!(data_to_cmp);
        match self {
            Condition::ValEq(v) => Ok(data_to_cmp == v),
            Condition::CellEq(cell) => Ok(sheet.datacell(cell) == *data_to_cmp),
            Condition::Predicate(op, v) => {
                let ret = match op {
                    Op::Eq => data_to_cmp == v,
                    Op::Ne => data_to_cmp != v,
                    Op::Gt => data_to_cmp > v,
                    Op::Ge => data_to_cmp >= v,
                    Op::Lt => data_to_cmp < v,
                    Op::Le => data_to_cmp <= v,
                    _ => unreachable!(),
                };
                Ok(ret)
            }
            Condition::PredCell(op, cell) => {
                let ret = match op {
                    Op::Eq => *data_to_cmp == sheet.datacell(cell),
                    Op::Ne => *data_to_cmp != sheet.datacell(cell),
                    Op::Gt => *data_to_cmp > sheet.datacell(cell),
                    Op::Ge => *data_to_cmp >= sheet.datacell(cell),
                    Op::Lt => *data_to_cmp < sheet.datacell(cell),
                    Op::Le => *data_to_cmp <= sheet.datacell(cell),
                    _ => unreachable!(),
                };
                Ok(ret)
            }
            Condition::Reg(reg) => Ok(reg.is_match(&data_to_cmp.to_string())),
        }
    }
}
impl Condition {
    pub fn regex(s: &str) -> Result<Self, FormulaErr> {
        let reg = regex::Regex::new(&s)
            .map_err(|_| FormulaErr::ParseError("invalid regex".to_string()))?;
        Ok(Condition::Reg(reg))
    }
}
