// use time::{OffsetDateTime, UtcDateTime};

use regex::Regex;
use time::{OffsetDateTime, UtcDateTime};

use crate::{
    ast::{EvalResult, Formula},
    cell::{Cell, CellRange},
    evaluate::Eval,
    ffi::Sheet,
    operation::{FormulaErr, Names, Op},
    CONDITION_PARSER,
};

#[allow(unused)]
pub trait FormulaVisitor<T> {
    type AstNode;
    fn visit_bool(&mut self, b: bool) -> T;

    fn visit_float(&mut self, f: f64) -> T;

    fn visit_integer(&mut self, i: i32) -> T;

    fn visit_bin_op(&mut self, op: &Op, left: &Self::AstNode, right: &Self::AstNode) -> T;

    fn visit_unary_op(&mut self, op: &Op, expr: &Self::AstNode) -> T;

    fn visit_cellref(&mut self, cell: &Cell) -> T;

    fn visit_rangeref(&mut self, cell: &CellRange) -> T;

    fn visit_func(&mut self, ident: &Names, args: &Vec<Self::AstNode>) -> T;

    fn visit_str(&mut self, s: &str) -> T;
    
    fn visit_regex(&mut self, r: &str) -> T;
}

pub struct EvalVisitor {
    sheet: Sheet,
    actions: Vec<Names>,
}
impl EvalVisitor {
    pub fn new(sheet: Sheet) -> Self {
        Self {
            sheet,
            actions: Vec::new(),
        }
    }
    pub fn count_handle(&mut self, args: &Vec<Formula>) -> Result<i32, FormulaErr> {
        args.iter()
            .try_fold(0, |acc, arg| Ok(acc + arg.accept(self)?.to_integer()))
    }
    pub fn sum_handle(&mut self, args: &Vec<Formula>) -> Result<f64, FormulaErr> {
        args.iter()
            .try_fold(0.0, |acc, arg| Ok(acc + arg.accept(self)?.to_f64()))
    }
    pub fn max_handle(&mut self, args: &Vec<Formula>) -> Result<f64, FormulaErr> {
        args.iter().try_fold(
            std::f64::NEG_INFINITY,
            |acc, arg| -> Result<f64, FormulaErr> {
                let item = arg.accept(self)?.to_f64();
                Ok(acc.max(item))
            },
        )
    }
    pub fn min_handle(&mut self, args: &Vec<Formula>) -> Result<f64, FormulaErr> {
        args.iter().try_fold(
            std::f64::INFINITY,
            |acc, arg| -> Result<f64, FormulaErr> {
                let item = arg.accept(self)?.to_f64();
                Ok(acc.min(item))
            },
        )
    }
    pub fn if_handle(&mut self, args: &Vec<Formula>) -> EvalResult {
        if args.len() != 3 {
            return Err(FormulaErr::ArgError(
                "IF function takes exactly 3 arguments".to_string(),
            ));
        }
        let cond: bool = args[0].accept(self)?.try_into()?;
        if cond {
            args[1].accept(self)
        } else {
            args[2].accept(self)
        }
    }
    pub fn all_handle(&mut self, args: &Vec<Formula>) -> Result<bool, FormulaErr> {
        for arg in args {
            if !arg.accept(self)?.to_bool() {
                return Ok(false);
            }
        }
        Ok(true)
    }
    pub fn any_handle(&mut self, args: &Vec<Formula>) -> Result<bool, FormulaErr> {
        for arg in args {
            if arg.accept(self)?.to_bool() {
                return Ok(true);
            }
        }
        Ok(false)
    }
    pub fn round_handle(&mut self, args: &Vec<Formula>) -> Result<f64, FormulaErr> {
        if args.len() != 2 {
            return Err(FormulaErr::ArgError(
                "ROUND function takes exactly 2 arguments".to_string(),
            ));
        }
        let val = args[0].accept(self)?.to_f64();
        let scale = 10.0_f64.powi(args[1].accept(self)?.try_into()?);
        Ok((val * scale).round() / scale)
    }
    pub fn vlookup(&mut self, args: &Vec<Formula>) -> EvalResult {
        if args.len() != 3 && args.len() != 4 {
            return Err(FormulaErr::ArgError(
                "VLOOKUP function takes exactly 3 arguments".to_string(),
            ));
        }
        let key = args[0].accept(self)?.to_string();
        let range: &CellRange = (&args[1]).try_into()?;
        let index: i32 = args[2].accept(self)?.try_into()?;
        let exact = if args.len() == 4 {
            args[3].accept(self)?.try_into()?
        } else {
            false
        };
        Ok(Eval::Text(self.sheet.vlookup(
            key,
            range.start(),
            range.end(&self.sheet),
            index,
            exact,
        )))
    }
    pub fn textjoin(&mut self, args: &Vec<Formula>) -> EvalResult {
        if args.len() < 3 {
            return Err(FormulaErr::ArgError(
                "TEXTJOIN function takes at least 3 arguments".to_string(),
            ));
        }
        let delimiter: String = args[0].accept(self)?.try_into_string()?;
        let ignore_empty: bool = args[1].accept(self)?.try_into()?;
        let mut evaluated = String::new();
        for arg in args.iter().skip(2) {
            if let Formula::RangeRef(range) = arg {
                evaluated.push_str(&range.join(&self.sheet, delimiter.as_str(), ignore_empty)?);
            } else {
                evaluated.push_str(&arg.accept(self)?.to_string());
                evaluated.push_str(delimiter.as_str());
            }
        }
        evaluated.pop();
        Ok(Eval::Text(evaluated))
    }
    pub fn countif(&mut self, args: &Vec<Formula>) -> EvalResult {
        if args.len() != 2 {
            return Err(FormulaErr::ArgError(
                "COUNTIF fuction takes 2 arguments".into(),
            ));
        }
        let (area, cond) = (&args[0], &args[1].accept(self)?);
        let cond = CONDITION_PARSER
            .parse(&cond.to_string())
            .map_err(|e| FormulaErr::from(e))?;
        dbg!(&cond);
        let area: &CellRange = area.try_into()?;
        area.countif(&self.sheet, &cond)
            .map(|i| Eval::Integer(i as i32))
    }
    pub fn sumif(&mut self, args: &Vec<Formula>) -> EvalResult {
        if args.len() != 2 {
            return Err(FormulaErr::ArgError(
                "SUMIF function takes 2 arguments".to_string(),
            ));
        }
        let (area, cond) = (&args[0], &args[1].accept(self)?);
        dbg!(cond);
        let cond = CONDITION_PARSER
            .parse(&cond.to_string())
            .map_err(|e| FormulaErr::from(e))?;
        let area: &CellRange = area.try_into()?;
        area.sumif(&self.sheet, &cond).map(|f| Eval::Float(f))
    }
}

impl FormulaVisitor<EvalResult> for EvalVisitor {
    type AstNode = Formula;
    fn visit_bin_op(&mut self, op: &Op, lhs: &Formula, rhs: &Formula) -> EvalResult {
        let lhs = lhs.accept(self)?;
        let rhs = rhs.accept(self)?;
        match op {
            Op::Add => Ok(lhs + rhs),
            Op::Sub => Ok(lhs - rhs),
            Op::Mul => Ok(lhs * rhs),
            Op::Div => Ok(lhs / rhs),
            Op::Pow => Ok(Eval::Float(lhs.to_f64().powf(rhs.to_f64()))),
            Op::Eq => Ok(Eval::Boolean(lhs == rhs)),
            Op::Ne => Ok(Eval::Boolean(lhs != rhs)),
            Op::Gt => Ok(Eval::Boolean(lhs > rhs)),
            Op::Ge => Ok(Eval::Boolean(lhs >= rhs)),
            Op::Lt => Ok(Eval::Boolean(lhs < rhs)),
            Op::Le => Ok(Eval::Boolean(lhs <= rhs)),
            Op::And => Ok(Eval::Boolean(lhs.to_bool() && rhs.to_bool())),
            Op::Or => Ok(Eval::Boolean(lhs.to_bool() || rhs.to_bool())),
            Op::Join => {
                let lhs = lhs.to_string();
                let rhs = rhs.to_string();
                Ok(Eval::Text(format!("{}{}", lhs, rhs)))
            }
            _ => unreachable!(),
        }
    }

    fn visit_bool(&mut self, b: bool) -> EvalResult {
        match self.actions.last() {
            Some(Names::COUNT) => Ok(Eval::Integer(1)),
            _ => Ok(Eval::Boolean(b)),
        }
    }
    fn visit_cellref(&mut self, cell: &Cell) -> EvalResult {
        match self.actions.last() {
            Some(Names::COUNT) => Ok(Eval::Integer(1)),
            _ => Ok(self.sheet.datacell(cell)?),
        }
    }
    fn visit_float(&mut self, f: f64) -> EvalResult {
        match self.actions.last() {
            Some(Names::COUNT) => Ok(Eval::Integer(1)),
            _ => Ok(Eval::Float(f)),
        }
    }
    fn visit_func(&mut self, ident: &Names, args: &Vec<Formula>) -> EvalResult {
        self.actions.push(ident.clone());
        let ret = match ident {
            Names::COUNT => self.count_handle(args).map(Eval::Integer),
            Names::SUM => self.sum_handle(args).map(Eval::Float),
            Names::MAX => self.max_handle(args).map(Eval::Float),
            Names::MIN => self.min_handle(args).map(Eval::Float),
            Names::IF => self.if_handle(args),
            Names::AND => self.all_handle(args).map(Eval::Boolean),
            Names::OR => self.any_handle(args).map(Eval::Boolean),
            Names::ROUND => self.round_handle(args).map(Eval::Float),
            Names::VLOOKUP => self.vlookup(args),
            Names::TEXTJOIN => self.textjoin(args),
            Names::COUNTIF => self.countif(args),
            Names::SUMIF => self.sumif(args),
            Names::AVG => {
                let sum_handle = self.sum_handle(args);
                self.actions.push(Names::COUNT);
                let count_handle = self.count_handle(args)?;
                self.actions.pop();
                Ok(Eval::Float(sum_handle? / count_handle as f64))
            }
            Names::TODAY => Ok(Eval::Date(UtcDateTime::now().date())),
            Names::NOW => Ok(Eval::Time(
                OffsetDateTime::now_local().unwrap_or(OffsetDateTime::now_utc()),
            )),
        };
        self.actions.pop();
        ret
    }
    fn visit_integer(&mut self, i: i32) -> EvalResult {
        match self.actions.last() {
            Some(Names::COUNT) => Ok(Eval::Integer(1)),
            _ => Ok(Eval::Integer(i)),
        }
    }
    fn visit_rangeref(&mut self, range: &CellRange) -> EvalResult {
        match self.actions.last() {
            Some(action) => match action {
                Names::COUNT => Ok(Eval::Integer(range.count(&self.sheet) as i32)),
                Names::SUM | Names::AVG => range.sum(&self.sheet).map(Eval::Float),
                Names::MAX => range.max(&self.sheet).map(Eval::Float),
                Names::MIN => range.min(&self.sheet).map(Eval::Float),
                Names::AND => Ok(Eval::Boolean(range.all(&self.sheet))),
                Names::OR => Ok(Eval::Boolean(range.any(&self.sheet))),
                _ => Ok(Eval::Empty)
            },
            None => Ok(Eval::Empty),
        }
    }
    fn visit_str(&mut self, s: &str) -> EvalResult {
        match self.actions.last() {
            Some(Names::COUNT) => Ok(Eval::Integer(1)),
            _ => Ok(Eval::Text(s.trim_matches('"').to_string())),
        }
    }
    fn visit_regex(&mut self, r: &str) -> EvalResult {
        match self.actions.last() {
            Some(Names::COUNT) => Ok(Eval::Integer(1)),
            _ => Ok(Eval::Text(r.to_string()))
        }
    }
    fn visit_unary_op(&mut self, op: &Op, expr: &Formula) -> EvalResult {
        let expr = expr.accept(self)?;
        match op {
            Op::Neg => Ok(-expr),
            Op::Perc => Ok(Eval::Float(expr.to_f64() / 100.0)),
            _ => unreachable!(),
        }
    }
}

pub struct ConditionVisitor<'a> {
    sheet: &'a Sheet,
    pub data_to_cmp: Eval,
}
impl<'a> ConditionVisitor<'a> {
    pub fn new(sheet: &'a Sheet) -> Self {
        Self {
            sheet,
            data_to_cmp: Eval::Empty,
        }
    }
}

impl<'a> ConditionVisit<Result<bool, FormulaErr>> for ConditionVisitor<'a> {
    fn visit_cellref(&mut self, c: &Cell) -> Result<bool, FormulaErr> {
        Ok(self.data_to_cmp == self.sheet.datacell(c)?)
    }
    fn visit_regex(&mut self, r: &Regex) -> Result<bool, FormulaErr> {
        Ok(r.is_match(&self.data_to_cmp.to_string()))
    }
    fn visit_variant(&mut self, v: &Eval) -> Result<bool, FormulaErr> {
        Ok(self.data_to_cmp == *v)
    }
    fn visit_pred(&mut self, op: &Op, v: &Eval) -> Result<bool, FormulaErr> {
        let ret = match op {
            Op::Eq => self.data_to_cmp == *v,
            Op::Ne => self.data_to_cmp != *v,
            Op::Gt => self.data_to_cmp > *v,
            Op::Ge => self.data_to_cmp >= *v,
            Op::Lt => self.data_to_cmp < *v,
            Op::Le => self.data_to_cmp <= *v,
            _ => unreachable!(),
        };
        Ok(ret)
    }
    fn visit_pred_cell(&mut self, op: &Op, c: &Cell) -> Result<bool, FormulaErr> {
        let cell_data = self.sheet.datacell(c);
        self.visit_pred(op, &cell_data?)
    }
}

pub trait ConditionVisit<T> {
    fn visit_regex(&mut self, r: &Regex) -> T;
    fn visit_variant(&mut self, v: &Eval) -> T;
    fn visit_cellref(&mut self, c: &Cell) -> T;
    fn visit_pred(&mut self, op: &Op, v: &Eval) -> T;
    fn visit_pred_cell(&mut self, op: &Op, v: &Cell) -> T;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PARSER;
    #[test]
    fn visit_count() {
        let ast = PARSER.parse("COUNT(A3:AA45346)").unwrap();
        let mut visitor = EvalVisitor::new(unsafe { Sheet::test_instance() });
        let r = ast.accept(&mut visitor);
        dbg!(&r);
        assert!(r.is_ok())
    }
}
