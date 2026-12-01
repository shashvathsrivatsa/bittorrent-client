use crate::*;

// ——— Value ——————————————————————————————————————————————————————————————————————————————————————————————————————————

#[derive(Debug, Clone)]
pub enum BencodeValue {
    Int(i64),
    Bytes(Vec<u8>),
    List(Vec<BencodeValue>),
    Dict(BTreeMap<Vec<u8>, BencodeValue>),
}

impl fmt::Display for BencodeValue {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            BencodeValue::Int(n) => write!(f, "{}", n),
            BencodeValue::Bytes(b) => match std::str::from_utf8(b) {
                Ok(s) => write!(f, "\"{}\"", s),
                Err(_) => write!(f, "\"<binary {} bytes>\"", b.len()),
            },
            BencodeValue::List(list) => {
                write!(f, "[")?;
                for (idx, v) in list.iter().enumerate() {
                    if idx > 0 { write!(f, ", ")?; }
                    write!(f, "{}", v)?;
                }
                write!(f, "]")
            },
            BencodeValue::Dict(dict) => {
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

