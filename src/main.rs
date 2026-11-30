use bittorrent::*;

// ——— Main ———————————————————————————————————————————————————————————————————————————————————————————————————————————

#[derive(Debug)]
enum BencodeValue {
    Int(i64),
    String(Vec<u8>),
    List(Vec<BencodeValue>),
    Dict(BTreeMap<Vec<u8>, BencodeValue>),
}

fn main() {
    let data: Vec<u8> = std::fs::read("example.torrent").unwrap();

    let data = "20:asdlkfjasdlfjsadlkfj".as_bytes();
    let mut i = 0;
    parse(&data, &mut i);
    println!("{}", data[i] as char);

}

fn parse(data: &[u8], i: &mut usize) -> BencodeValue {
    match data[*i] as char {
        'i' => {
            let raw: String = data.iter()
                .skip(*i+1)
                .map(|&b| b as char)
                .take_while(|&b| b != 'e')
                .collect();

            let value = raw.parse::<i64>().unwrap();

            *i += (if value == 0 { 1 } else { (value.abs() as f64).log10().floor() as usize + 1 }) + 2;
            BencodeValue::Int(value)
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
            BencodeValue::String(value)
        },
        'l' => {
            let mut list: Vec<BencodeValue> = Vec::new();

            // while *i 

            todo!();
        }
        _ => panic!("Error parsing torrent file")
    }
}

