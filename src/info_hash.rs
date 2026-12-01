use crate::*;

// ——— Info Hash ——————————————————————————————————————————————————————————————————————————————————————————————————————

pub fn get_info_hash(data: &[u8]) -> [u8; 20] {
    let (start, end) = find_offsets(data, &mut 0);
    if (start, end) == (0, 0) { panic!("Info key not found"); }
    Sha1::digest(&data[start..end]).into()
}

fn find_offsets(data: &[u8], i: &mut usize) -> (usize, usize) {
    match data[*i] as char {
        'i' => {
            let raw: String = data.iter()
                .skip(*i+1)
                .map(|&b| b as char)
                .take_while(|&b| b != 'e')
                .collect();

            *i += raw.len() + 2;
        },
        '0'..='9' => {
            let raw: String = data.iter()
                .skip(*i)
                .map(|&b| b as char)
                .take_while(|&b| b != ':')
                .collect();

            let length = raw.parse::<usize>().unwrap();
            *i += raw.len() + 1 + length;
        },
        'l' => {
            *i += 1;
            while data[*i] as char != 'e' { find_offsets(data, i); }
            *i += 1;
        },
        'd' => {
            *i += 1;

            while data[*i] as char != 'e' {
                let BencodeValue::Bytes(key) = parse(data, i) else { panic!("Dict malformed"); };
                let start = *i;
                find_offsets(data, i);
                if String::from_utf8(key).unwrap() == "info" { return (start, *i); }
            }

            *i += 1;
        },
        _ => panic!("Unknown tag - error parsing torrent file {}", data[*i] as char)
    }

    (0, 0)
}

