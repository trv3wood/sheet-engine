use std::ops::{Add, Div, Mul, Neg, Sub};

use time::{Date, Duration, OffsetDateTime};

/// 评估的结果
///
/// Evaluation result
#[derive(Debug)]
pub enum Eval {
    Boolean(bool),
    Float(f64),
    ErrMsg(String),
    Integer(i32),
    Text(String),
    Date(Date),
    Time(OffsetDateTime),
}
impl TryInto<String> for Eval {
    type Error = Eval;
    fn try_into(self) -> Result<String, Self::Error> {
        match self {
            Eval::ErrMsg(s) => Ok(s),
            Eval::Text(s) => Ok(s),
            _ => Err(Eval::ErrMsg(format!(
                "Cannot convert {:?} to string, try adding quotes",
                self
            ))),
        }
    }
}
impl TryInto<bool> for Eval {
    type Error = Eval;
    fn try_into(self) -> Result<bool, Self::Error> {
        match self {
            Eval::Boolean(b) => Ok(b),
            _ => Err(Eval::ErrMsg(format!(
                "Cannot convert {:?} to boolean",
                self
            ))),
        }
    }
}
impl ToString for Eval {
    fn to_string(&self) -> String {
        match self {
            Eval::ErrMsg(s) => s.to_string(),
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
        }
    }
}
impl Eval {
    pub fn to_f64(&self) -> f64 {
        match self {
            Eval::Float(n) => *n,
            Eval::Integer(n) => *n as f64,
            Eval::Boolean(b) => *b as i32 as f64,
            _ => 0.0,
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
            (Eval::Date(d1), Eval::Integer(d2)) => Eval::Date(*d1 + Duration::days(*d2 as i64)),
            (Eval::Integer(d1), Eval::Date(d2)) => Eval::Date(*d2 + Duration::days(*d1 as i64)),
            (Eval::Time(t1), Eval::Integer(t2)) => {
                Eval::Time(*t1 + Duration::seconds((*t2 * 86_400) as i64))
            }
            (Eval::Time(t1), Eval::Float(t2)) => {
                Eval::Time(*t1 + Duration::seconds((t2 * 86_400.0) as i64))
            }
            (Eval::Integer(l), Eval::Integer(r)) => Eval::Integer(l + r),
            _ => Eval::Float(&self.to_f64() + rhs.to_f64()),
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
            (Eval::Date(d1), Eval::Integer(d2)) => Eval::Date(*d1 - Duration::days(*d2 as i64)),
            (Eval::Integer(d1), Eval::Date(d2)) => Eval::Date(*d2 - Duration::days(*d1 as i64)),
            (Eval::Time(t1), Eval::Integer(t2)) => {
                Eval::Time(*t1 - Duration::seconds((*t2 * 86_400) as i64))
            }
            (Eval::Time(t1), Eval::Float(t2)) => {
                Eval::Time(*t1 - Duration::seconds((t2 * 86_400.0) as i64))
            }
            (Eval::Integer(l), Eval::Integer(r)) => Eval::Integer(l - r),
            _ => Eval::Float(&self.to_f64() - rhs.to_f64()),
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
            _ => Eval::Float(&self.to_f64() * rhs.to_f64()),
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
            _ => Eval::Float(&self.to_f64() / rhs.to_f64()),
        }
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
