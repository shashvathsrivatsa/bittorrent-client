use bittorrent::*;

// ——— Main ———————————————————————————————————————————————————————————————————————————————————————————————————————————

fn main() {
    let data: Vec<u8> = std::fs::read("example.torrent").unwrap();

    let parsed = parse(&data, &mut 0);
    println!("{}", parsed);

    // let hash = info_hash(&data);
    // println!("{}", hash.iter().map(|b| format!("{:02x}", b)).collect::<String>());

}

