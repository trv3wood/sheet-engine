use std::ops::{Add, Div, Mul, Neg, Sub};

use time::{Date, Duration, OffsetDateTime};

use crate::operation::FormulaErr;

macro_rules! generate_binop_method {
    ($method:ident, $op:tt, $($extra:tt)*) => {
        type Output = Eval;
        fn $method(self, rhs: Eval) -> Eval {
            match (&self, &rhs) {
                (Eval::Integer(l), Eval::Integer(r)) => Eval::Integer(l $op r),
                (Eval::Integer(l), Eval::Float(r)) => Eval::Float(*l as f64 $op *r),
                (Eval::Float(l), Eval::Integer(r)) => Eval::Float(*l $op *r as f64),
                (Eval::Float(l), Eval::Float(r)) => Eval::Float(l $op r),
                $($extra)*
                _ => Eval::Empty,
            }
        }
    };
}

/// 评估的结果
///
/// Evaluation result
#[derive(Debug)]
pub enum Eval {
    Boolean(bool),
    Float(f64),
    Integer(i32),
    Text(String),
    Date(Date),
    Time(OffsetDateTime),
    Empty,
}
impl PartialEq for Eval {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Eval::Integer(l), Eval::Integer(r)) => l == r,
            (Eval::Integer(l), Eval::Float(r)) => *l as f64 == *r,
            (Eval::Float(l), Eval::Integer(r)) => *l == *r as f64,
            (Eval::Text(s0), Eval::Text(s1)) => s0 == s1,
            (Eval::Float(l), Eval::Float(r)) => l == r,
            _ => false,
        }
    }
}
impl PartialOrd for Eval {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        match (self, other) {
            (Eval::Integer(l), Eval::Integer(r)) => i32::partial_cmp(l, r),
            (Eval::Integer(l), Eval::Float(r)) => f64::partial_cmp(&(*l as f64), r),
            (Eval::Float(l), Eval::Integer(r)) => f64::partial_cmp(l, &(*r as f64)),
            (Eval::Float(l), Eval::Float(r)) => f64::partial_cmp(l, r),
            (Eval::Text(s0), Eval::Text(s1)) => String::partial_cmp(s0, s1),
            _ => None,
        }
    }
}
impl TryInto<bool> for Eval {
    type Error = FormulaErr;
    fn try_into(self) -> Result<bool, Self::Error> {
        match self {
            Eval::Boolean(b) => Ok(b),
            _ => Err(FormulaErr::TypeError(format!(
                "Cannot convert {:?} to boolean",
                self
            ))),
        }
    }
}
impl TryFrom<Eval> for i32 {
    type Error = FormulaErr;
    fn try_from(value: Eval) -> Result<Self, Self::Error> {
        match value {
            Eval::Integer(n) => Ok(n),
            _ => Err(FormulaErr::TypeError(format!(
                "Cannot convert {:?} to integer",
                value
            ))),
        }
    }
}
impl From<Eval> for String {
    fn from(value: Eval) -> Self {
        value.to_string()
    }
}
impl From<Eval> for f64 {
    fn from(value: Eval) -> Self {
        value.to_f64()
    }
}
impl ToString for Eval {
    fn to_string(&self) -> String {
        match self {
            Eval::Boolean(b) => b.to_string(),
            Eval::Integer(n) => n.to_string(),
            Eval::Float(n) => n.to_string(),
            Eval::Text(s) => s.to_string(),
            Eval::Date(d) => d.to_string(),
            Eval::Time(t) => {
                let format = time::format_description::parse(
                    "[year]-[month]-[day] [hour]:[minute]:[second]",
                )
                .unwrap();
                t.format(&format).unwrap()
            }
            Eval::Empty => String::new(),
        }
    }
}
impl Eval {
    pub fn to_f64(&self) -> f64 {
        match self {
            Eval::Float(n) => *n,
            Eval::Integer(n) => *n as f64,
            _ => f64::NAN,
        }
    }
    pub fn to_bool(&self) -> bool {
        match self {
            Eval::Boolean(b) => *b,
            Eval::Float(n) => *n != 0.0,
            Eval::Integer(n) => *n != 0,
            _ => false,
        }
    }
    pub fn to_integer(&self) -> i32 {
        match self {
            Eval::Integer(n) => *n,
            Eval::Float(n) => *n as i32,
            _ => 0,
        }
    }
    pub fn is_empty(&self) -> bool {
        return Eval::Empty == *self;
    }
    pub fn try_into_string(self) -> Result<String, FormulaErr> {
        match self {
            Eval::Text(s) => Ok(s),
            _ => Err(FormulaErr::TypeError(format!("{:?} is not a string", self))),
        }
    }
}
impl Add for Eval {
    generate_binop_method!(add, +,
        (Eval::Date(d1), Eval::Integer(d2)) => Eval::Date(*d1 + Duration::days(*d2 as i64)),
        (Eval::Integer(d1), Eval::Date(d2)) => Eval::Date(*d2 + Duration::days(*d1 as i64)),
        (Eval::Time(t1), Eval::Integer(t2)) => {
            Eval::Time(*t1 + Duration::seconds((*t2 * 86_400) as i64))
        }
        (Eval::Time(t1), Eval::Float(t2)) => {
            Eval::Time(*t1 + Duration::seconds((t2 * 86_400.0) as i64))
        }
    );
}

impl Sub for Eval {
    generate_binop_method!(sub, -, (Eval::Date(d1), Eval::Integer(d2)) => Eval::Date(*d1 - Duration::days(*d2 as i64)),
    (Eval::Integer(d1), Eval::Date(d2)) => Eval::Date(*d2 - Duration::days(*d1 as i64)),
    (Eval::Time(t1), Eval::Integer(t2)) => {
        Eval::Time(*t1 - Duration::seconds((*t2 * 86_400) as i64))
    }
    (Eval::Time(t1), Eval::Float(t2)) => {
        Eval::Time(*t1 - Duration::seconds((t2 * 86_400.0) as i64))
    });
}

impl Mul for Eval {
    generate_binop_method!(mul, *,);
}

impl Div for Eval {
    type Output = Eval;
    fn div(self, rhs: Self) -> Self::Output {
        Eval::Float(self.to_f64() / rhs.to_f64())
    }
}

impl Neg for Eval {
    type Output = Eval;

    fn neg(self) -> Eval {
        match self {
            Eval::Float(n) => Eval::Float(-n),
            Eval::Integer(n) => Eval::Integer(-n),
            Eval::Boolean(b) => Eval::Boolean(!b),
            _ => return self,
        }
    }
}
