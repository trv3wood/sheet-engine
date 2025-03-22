use std::ops::{Add, Div, Mul, Neg, Sub};

/// 评估的结果
///
/// Evaluation result
#[derive(Debug)]
pub enum Eval {
    Boolean(bool),
    Number(f64),
    ErrMsg(String),
    Integer(i32),
    Text(String),
}
impl Eval {
    pub fn to_f64(&self) -> f64 {
        match self {
            Eval::Number(n) => *n,
            Eval::Integer(n) => *n as f64,
            Eval::Boolean(b) => *b as i32 as f64,
            _ => 0.0,
        }
    }
    pub fn to_bool(&self) -> bool {
        match self {
            Eval::Boolean(b) => *b,
            Eval::Number(n) => *n != 0.0,
            Eval::Integer(n) => *n != 0,
            _ => false,
        }
    }
    pub fn to_string(&self) -> String {
        match self {
            Eval::ErrMsg(s) => s.to_string(),
            Eval::Boolean(b) => b.to_string(),
            Eval::Integer(n) => n.to_string(),
            Eval::Number(n) => n.to_string(),
            Eval::Text(s) => s.to_string(),
        }
    }
    pub fn to_integer(&self) -> i32 {
        match self {
            Eval::Integer(n) => *n,
            Eval::Number(n) => *n as i32,
            Eval::Boolean(b) => *b as i32,
            _ => 0,
        }
    }
}
impl Add for Eval {
    type Output = Eval;

    fn add(self, rhs: Eval) -> Eval {
        match (&self, &rhs) {
            (Eval::ErrMsg(s1), Eval::ErrMsg(s2)) => Eval::ErrMsg(format!("{}{}", s1, s2)),
            (Eval::ErrMsg(s), _) => Eval::ErrMsg(s.to_string()),
            (_, Eval::ErrMsg(s)) => Eval::ErrMsg(s.to_string()),
            _ => Eval::Number(&self.to_f64() + rhs.to_f64()),
        }
    }
}

impl Sub for Eval {
    type Output = Eval;

    fn sub(self, rhs: Eval) -> Eval {
        match (&self, &rhs) {
            (Eval::ErrMsg(s1), Eval::ErrMsg(s2)) => Eval::ErrMsg(format!("{}{}", s1, s2)),
            (Eval::ErrMsg(s), _) => Eval::ErrMsg(s.to_string()),
            (_, Eval::ErrMsg(s)) => Eval::ErrMsg(s.to_string()),
            _ => Eval::Number(&self.to_f64() - rhs.to_f64()),
        }
    }
}

impl Mul for Eval {
    type Output = Eval;

    fn mul(self, rhs: Eval) -> Eval {
        match (&self, &rhs) {
            (Eval::ErrMsg(s1), Eval::ErrMsg(s2)) => Eval::ErrMsg(format!("{}{}", s1, s2)),
            (Eval::ErrMsg(s), _) => Eval::ErrMsg(s.to_string()),
            (_, Eval::ErrMsg(s)) => Eval::ErrMsg(s.to_string()),
            _ => Eval::Number(&self.to_f64() * rhs.to_f64()),
        }
    }
}

impl Div for Eval {
    type Output = Eval;

    fn div(self, rhs: Eval) -> Eval {
        match (&self, &rhs) {
            (Eval::ErrMsg(s1), Eval::ErrMsg(s2)) => Eval::ErrMsg(format!("{}{}", s1, s2)),
            (Eval::ErrMsg(s), _) => Eval::ErrMsg(s.to_string()),
            (_, Eval::ErrMsg(s)) => Eval::ErrMsg(s.to_string()),
            _ => Eval::Number(&self.to_f64() / rhs.to_f64()),
        }
    }
}

impl Neg for Eval {
    type Output = Eval;

    fn neg(self) -> Eval {
        match self {
            Eval::Number(n) => Eval::Number(-n),
            Eval::Integer(n) => Eval::Integer(-n),
            Eval::Boolean(b) => Eval::Boolean(!b),
            _ => return self,
        }
    }
}
