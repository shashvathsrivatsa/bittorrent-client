use crate::*;

// ——— Value ——————————————————————————————————————————————————————————————————————————————————————————————————————————

#[derive(Debug)]
pub enum Value {
    Int(i64),
    Bytes(Vec<u8>),
    List(Vec<Value>),
    Dict(BTreeMap<Vec<u8>, Value>),
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Value::Int(n) => write!(f, "{}", n),
            Value::Bytes(b) => match std::str::from_utf8(b) {
                Ok(s) => write!(f, "\"{}\"", s),
                Err(_) => write!(f, "\"<binary {} bytes>\"", b.len()),
            },
            Value::List(list) => {
                write!(f, "[")?;
                for (idx, v) in list.iter().enumerate() {
                    if idx > 0 { write!(f, ", ")?; }
                    write!(f, "{}", v)?;
                }
                write!(f, "]")
            },
            Value::Dict(dict) => {
                write!(f, "{{")?;
                for (idx, (k, v)) in dict.iter().enumerate() {
                    if idx > 0 { write!(f, ", ")?; }
                    let key = std::str::from_utf8(k).unwrap_or("?");
                    write!(f, "\"{}\": {}", key, v)?;
                }
                write!(f, "}}")
            },
        }
    }
}

