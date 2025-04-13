use regex::Regex;

use crate::{
    cell::Cell,
    evaluate::Eval,
    operation::{FormulaErr, Op},
    visitor::{ConditionVisit, ConditionVisitor},
};

#[derive(Debug)]
pub enum Condition {
    ValEq(Eval),
    CellEq(Cell),
    Predicate(Op, Eval),
    PredCell(Op, Cell),
    Reg(Regex),
}
impl Condition {
    pub fn regex(s: &str) -> Result<Self, FormulaErr> {
        let reg = regex::Regex::new(&s)
            .map_err(|_| FormulaErr::ParseError("invalid regex".to_string()))?;
        Ok(Condition::Reg(reg))
    }
    pub fn accept(&self, visitor: &mut ConditionVisitor) -> Result<bool, FormulaErr> {
        match self {
            Condition::CellEq(cell) => visitor.visit_cellref(cell),
            Condition::ValEq(v) => visitor.visit_variant(v),
            Condition::Predicate(op, v) => visitor.visit_pred(op, v),
            Condition::PredCell(op, cell) => visitor.visit_pred_cell(op, cell),
            Condition::Reg(r) => visitor.visit_regex(r),
        }
    }
}
