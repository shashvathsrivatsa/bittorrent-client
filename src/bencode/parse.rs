use crate::*;

// ——— Parse ——————————————————————————————————————————————————————————————————————————————————————————————————————————

pub fn parse(data: &[u8], i: &mut usize) -> Value {
    match data[*i] as char {
        'i' => {
            let raw: String = data.iter()
                .skip(*i+1)
                .map(|&b| b as char)
                .take_while(|&b| b != 'e')
                .collect();

            let value = raw.parse::<i64>().unwrap();

            *i += (if value == 0 { 1 } else { (value.abs() as f64).log10().floor() as usize + 1 }) + 2;
            Value::Int(value)
        },
        '0'..='9' => {
            let raw: String = data.iter()
                .skip(*i)
                .map(|&b| b as char)
                .take_while(|&b| b != ':')
                .collect();

            let length = raw.parse::<usize>().unwrap();

            let value: Vec<u8> = data.iter()
                .skip(*i + raw.len() + 1)
                .take(length)
                .copied().collect();

            *i += raw.len() + 1 + length;
            Value::Bytes(value)
        },
        'l' => {
            let mut list: Vec<Value> = Vec::new();
            *i += 1;

            while data[*i] as char != 'e' {
                list.push(parse(data, i));
            }

            *i += 1;
            Value::List(list)
        },
        'd' => {
            let mut dict: BTreeMap<Vec<u8>, Value> = BTreeMap::new();
            *i += 1;

            while data[*i] as char != 'e' {
                let Value::Bytes(key) = parse(data, i) else { panic!("Dict malformed"); };
                let value = parse(data, i);
                dict.insert(key, value);
            }

            *i += 1;
            Value::Dict(dict)
        },
        _ => panic!("Unknown tag - error parsing torrent file {}", data[*i] as char)
    }
}


